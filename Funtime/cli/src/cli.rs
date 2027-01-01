use std::cmp::Ordering;
use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::archive::{extract_tar_gz_safe, extract_zip_safe};
use crate::manifest::{
    compare_semver, detect_host_platform, select_update_asset, ReleaseAsset, ReleaseManifest,
};
use crate::net::{download_and_verify_asset, fetch_latest_manifest};
use crate::paths::{remove_file_if_exists, AppDirs, InstallState};

pub fn print_help() {
    println!(
        "Funtime v{}\n\n\
         USAGE:\n  \
           funtime                   Launch Funtime desktop application\n  \
           funtime launch            Launch Funtime desktop application\n  \
           funtime --terminal        Play Funtime inside this terminal (24-bit RGB)\n  \
           funtime --web             Serve & open the WebAssembly build in browser\n  \
           funtime relay [--port N]  Start an ephemeral RAM-only multiplayer room relay\n  \
           funtime --no-audio        Combine with --terminal to mute audio\n  \
           funtime check-update      Check GitHub Releases for a newer version\n  \
           funtime update [--force]  Download, verify & install the latest release\n  \
           funtime version           Display installed version and user directories\n  \
           funtime uninstall [--purge-data]\n                            \
                                     Uninstall Funtime (preserves saves unless --purge-data)\n  \
           funtime help              Show this help\n",
        env!("CARGO_PKG_VERSION")
    );
}

pub fn cleanup_stale_windows_old_binaries(dirs: &AppDirs) {
    #[cfg(target_os = "windows")]
    {
        for dir in [&dirs.bin_dir, &dirs.app_dir] {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(parent) = exe.parent() {
                    let _ = remove_file_if_exists(&parent.join("funtime.exe.old"));
                }
            }
            let _ = remove_file_if_exists(&dir.join("funtime.exe.old"));
            let _ = remove_file_if_exists(&dir.join("pixel-raid.exe.old"));
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = dirs;
}

pub fn find_gui_binary(dirs: &AppDirs) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    let names: &[&str] = if cfg!(windows) {
        &["Funtime.exe", "pixel-raid-app.exe"]
    } else if cfg!(target_os = "macos") {
        &["Funtime", "funtime-gui", "pixel-raid-app"]
    } else {
        &["funtime-gui", "Funtime", "pixel-raid-app"]
    };

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in names {
                candidates.push(dir.join(name));
            }
            if let Some(parent_dir) = dir.parent() {
                for name in names {
                    candidates.push(parent_dir.join(name));
                }
            }
            candidates.push(dir.join("../app/Funtime"));
            candidates.push(dir.join("../app/Funtime.exe"));
            candidates.push(dir.join("../lib/funtime/funtime-gui"));
        }
    }

    for name in names {
        candidates.push(dirs.app_dir.join(name));
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(apps) = &dirs.applications_dir {
            candidates.push(apps.join("Funtime.app/Contents/MacOS/Funtime"));
        }
        candidates.push(PathBuf::from("/Applications/Funtime.app/Contents/MacOS/Funtime"));
    }

    #[cfg(target_os = "linux")]
    {
        candidates.push(PathBuf::from("/usr/lib/funtime/funtime-gui"));
        candidates.push(dirs.app_dir.join("Funtime.AppImage"));
    }

    candidates.into_iter().find(|p| p.is_file())
}

pub fn find_web_dir(dirs: &AppDirs) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("web"));
        candidates.push(cwd.join("Funtime").join("web"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("web"));
            candidates.push(dir.join("../web"));
            candidates.push(dir.join("../share/funtime/web"));
            candidates.push(dir.join("../../web"));
        }
    }
    candidates.push(dirs.app_dir.join("web"));
    candidates.push(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../web")));
    candidates
        .into_iter()
        .find(|p| p.join("index.html").is_file() && p.join("pixel_raid_app.wasm").is_file())
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
}

pub fn serve_web(web_dir: &Path) -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:4173")
        .or_else(|_| TcpListener::bind("127.0.0.1:0"))?;
    let addr = listener.local_addr()?;
    let url = format!("http://127.0.0.1:{}", addr.port());
    println!("Funtime WebAssembly server listening at {url}");
    println!("Press Ctrl+C to stop.");
    open_browser(&url);

    for stream in listener.incoming().flatten() {
        let dir = web_dir.to_path_buf();
        std::thread::spawn(move || {
            let mut s = stream;
            let mut buf = [0u8; 2048];
            let Ok(n) = s.read(&mut buf) else {
                return;
            };
            let req = String::from_utf8_lossy(&buf[..n]);
            let path = req
                .lines()
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .unwrap_or("/");
            let clean = path.split('?').next().unwrap_or("/");
            let rel = if clean == "/" {
                "index.html"
            } else {
                clean.trim_start_matches('/')
            };
            if rel.contains("..") {
                let _ = s.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                return;
            }
            let file_path = dir.join(rel);
            match fs::read(&file_path) {
                Ok(bytes) => {
                    let mime = if rel.ends_with(".wasm") {
                        "application/wasm"
                    } else if rel.ends_with(".js") {
                        "application/javascript; charset=utf-8"
                    } else if rel.ends_with(".html") {
                        "text/html; charset=utf-8"
                    } else if rel.ends_with(".png") {
                        "image/png"
                    } else {
                        "application/octet-stream"
                    };
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\n\r\n",
                        bytes.len()
                    );
                    let _ = s.write_all(header.as_bytes());
                    let _ = s.write_all(&bytes);
                }
                Err(_) => {
                    let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                }
            }
        });
    }
    Ok(())
}

pub fn cmd_version(dirs: &AppDirs) {
    println!("Funtime v{}", env!("CARGO_PKG_VERSION"));
    if let Some(state) = dirs.load_install_state() {
        println!("Installed version: v{} ({}/{})", state.installed_version, state.os, state.arch);
        println!("Install method:    {}", state.install_method);
    }
    println!("App directory:     {}", dirs.app_dir.display());
    println!("Data directory:    {}", dirs.data_dir.display());
    println!("Cache directory:   {}", dirs.cache_downloads_dir.display());
    println!("Logs directory:    {}", dirs.logs_dir.display());
}

fn current_installed_version(dirs: &AppDirs) -> String {
    dirs.load_install_state()
        .map(|s| s.installed_version)
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
}

pub fn cmd_check_update(dirs: &AppDirs) -> Result<(), String> {
    dirs.ensure_runtime_dirs()?;
    let (os, arch) = detect_host_platform()?;
    let manifest = fetch_latest_manifest(&dirs.tmp_dir)?;
    let asset = select_update_asset(&manifest, os, arch)?;
    let current = current_installed_version(dirs);

    println!("Current version: v{current}");
    println!("Latest release:  {} ({})", manifest.tag, manifest.release_date);
    println!("Package ({os}/{arch}): {}", asset.filename);

    match compare_semver(&current, &manifest.version) {
        Some(Ordering::Less) => {
            println!("Update available: v{current} -> v{}", manifest.version);
            println!("Run `funtime update` to download, verify SHA-256, and update safely.");
        }
        Some(Ordering::Equal) => {
            println!("Funtime is up to date.");
        }
        Some(Ordering::Greater) => {
            println!("Local version v{current} is newer than published release v{}.", manifest.version);
        }
        None => {
            println!("Could not compare semantic versions (local={current}, remote={}).", manifest.version);
        }
    }
    Ok(())
}

pub fn cmd_update(dirs: &AppDirs, force: bool) -> Result<(), String> {
    dirs.ensure_runtime_dirs()?;
    let (os, arch) = detect_host_platform()?;
    let current = current_installed_version(dirs);

    #[cfg(target_os = "linux")]
    if Path::new("/var/lib/dpkg/info/funtime.list").exists() {
        return Err(
            "Funtime appears to be installed via Debian package (.deb). Download the latest .deb from GitHub Releases and install with `sudo apt install ./Funtime-Linux-x64.deb`."
                .into(),
        );
    }

    println!("Checking Funtime releases for {os}/{arch}...");
    let manifest: ReleaseManifest = fetch_latest_manifest(&dirs.tmp_dir)?;
    let asset: &ReleaseAsset = select_update_asset(&manifest, os, arch)?;

    if !force && compare_semver(&current, &manifest.version) != Some(Ordering::Less) {
        println!("Funtime v{current} is already up to date (latest: {}).", manifest.tag);
        return Ok(());
    }

    let pkg_dest = dirs.cache_downloads_dir.join(&asset.filename);
    println!("Downloading {}...", asset.filename);
    download_and_verify_asset(&asset.url, &asset.sha256, &pkg_dest)?;
    println!("Verified installer integrity.");

    dirs.clean_tmp();
    match asset.format.as_str() {
        "installer-exe" => {
            install_from_windows_setup(dirs, &pkg_dest, &manifest, asset)?;
        }
        "appimage" => {
            install_from_appimage(dirs, &pkg_dest, &manifest, asset)?;
        }
        "dmg" => {
            install_from_macos_dmg(dirs, &pkg_dest, &manifest, asset)?;
        }
        _ => {
            let stage_dir = dirs.tmp_dir.join("stage");
            if asset.filename.ends_with(".zip") {
                extract_zip_safe(&pkg_dest, &stage_dir)?;
            } else if asset.filename.ends_with(".tar.gz") || asset.filename.ends_with(".tgz") {
                extract_tar_gz_safe(&pkg_dest, &stage_dir)?;
            } else {
                return Err(format!("Unsupported package format: {}", asset.filename));
            }
            install_staged_files(dirs, &stage_dir, &manifest, asset)?;
        }
    }

    dirs.cleanup_old_downloads(Some(&asset.filename));
    dirs.clean_tmp();
    dirs.append_log(&format!(
        "Updated Funtime from v{current} to v{} via {}",
        manifest.version, asset.filename
    ));
    println!(
        "Funtime updated to v{} (user save data in {} preserved).",
        manifest.version,
        dirs.data_dir.display()
    );
    Ok(())
}

fn install_from_windows_setup(
    dirs: &AppDirs,
    setup_exe: &Path,
    manifest: &ReleaseManifest,
    asset: &ReleaseAsset,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // Rename currently-running funtime.exe -> .old so Inno Setup can replace it cleanly
        let mut renamed_self: Option<(PathBuf, PathBuf)> = None;
        if let Ok(cur) = std::env::current_exe() {
            let old = cur.with_extension("exe.old");
            let _ = fs::remove_file(&old);
            if fs::rename(&cur, &old).is_ok() {
                renamed_self = Some((cur, old));
            }
        }

        let status = Command::new(setup_exe)
            .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"])
            .status()
            .map_err(|e| format!("Failed launching installer {}: {e}", setup_exe.display()))?;

        if !status.success() {
            if let Some((cur, old)) = renamed_self {
                if !cur.exists() && old.exists() {
                    let _ = fs::rename(old, cur);
                }
            }
            return Err(format!(
                "Setup installer exited with code {status}. Close any open Funtime window and retry `funtime update`."
            ));
        }

        dirs.save_install_state(&InstallState {
            installed_version: manifest.version.clone(),
            asset_filename: asset.filename.clone(),
            sha256: asset.sha256.clone(),
            os: asset.os.clone(),
            arch: asset.arch.clone(),
            install_method: "windows-setup".to_string(),
        })?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (dirs, setup_exe, manifest, asset);
        Err("Windows setup installer can only run on Windows.".into())
    }
}

fn install_from_appimage(
    dirs: &AppDirs,
    appimage_path: &Path,
    manifest: &ReleaseManifest,
    asset: &ReleaseAsset,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::PermissionsExt;
        let stage_dir = dirs.tmp_dir.join("appimage-stage");
        fs::create_dir_all(&stage_dir)
            .map_err(|e| format!("Failed creating staging dir: {e}"))?;
        let runner = stage_dir.join("Funtime.AppImage");
        fs::copy(appimage_path, &runner)
            .map_err(|e| format!("Failed staging AppImage: {e}"))?;
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("Failed marking AppImage executable: {e}"))?;

        let status = Command::new(&runner)
            .arg("--appimage-extract")
            .current_dir(&stage_dir)
            .status()
            .map_err(|e| format!("Failed extracting AppImage: {e}"))?;
        if !status.success() {
            return Err(format!("AppImage extraction failed with status {status}"));
        }

        let extracted = stage_dir.join("squashfs-root");
        let gui_src = extracted.join("usr/bin/funtime-gui");
        let cli_src = extracted.join("usr/bin/funtime");
        if !gui_src.is_file() || !cli_src.is_file() {
            return Err("Extracted AppImage did not contain expected Funtime binaries.".into());
        }
        replace_running_safe(&gui_src, &dirs.app_dir.join("funtime-gui"))?;
        replace_running_safe(&cli_src, &dirs.bin_dir.join("funtime"))?;

        let web_src = extracted.join("usr/share/funtime/web");
        if web_src.is_dir() {
            let web_dst = dirs.app_dir.join("web");
            if web_dst.exists() {
                let _ = fs::remove_dir_all(&web_dst);
            }
            copy_dir_recursive(&web_src, &web_dst)?;
        }

        dirs.save_install_state(&InstallState {
            installed_version: manifest.version.clone(),
            asset_filename: asset.filename.clone(),
            sha256: asset.sha256.clone(),
            os: asset.os.clone(),
            arch: asset.arch.clone(),
            install_method: "linux-appimage".to_string(),
        })?;
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (dirs, appimage_path, manifest, asset);
        Err("Linux AppImage can only be installed on Linux.".into())
    }
}

fn install_from_macos_dmg(
    dirs: &AppDirs,
    dmg_path: &Path,
    manifest: &ReleaseManifest,
    asset: &ReleaseAsset,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let mnt_dir = dirs.tmp_dir.join("dmg-mount");
        fs::create_dir_all(&mnt_dir)
            .map_err(|e| format!("Failed creating DMG mount dir: {e}"))?;
        let attach = Command::new("hdiutil")
            .args(["attach"])
            .arg(dmg_path)
            .args(["-nobrowse", "-readonly", "-mountpoint"])
            .arg(&mnt_dir)
            .output()
            .map_err(|e| format!("Failed running hdiutil attach: {e}"))?;
        if !attach.status.success() {
            return Err(format!(
                "hdiutil attach failed: {}",
                String::from_utf8_lossy(&attach.stderr)
            ));
        }

        let copy_res = (|| -> Result<(), String> {
            let src_app = mnt_dir.join("Funtime.app");
            if !src_app.is_dir() {
                return Err("DMG did not contain Funtime.app.".into());
            }
            if let Some(apps_dir) = &dirs.applications_dir {
                let dst_app = apps_dir.join("Funtime.app");
                if dst_app.exists() {
                    let _ = fs::remove_dir_all(&dst_app);
                }
                copy_dir_recursive(&src_app, &dst_app)?;
            }
            let backup_app = dirs.app_dir.join("Funtime.app");
            if backup_app.exists() {
                let _ = fs::remove_dir_all(&backup_app);
            }
            copy_dir_recursive(&src_app, &backup_app)?;

            let cli_src = src_app.join("Contents/MacOS/funtime");
            if cli_src.is_file() {
                replace_running_safe(&cli_src, &dirs.bin_dir.join("funtime"))?;
            }
            Ok(())
        })();

        let _ = Command::new("hdiutil").args(["detach"]).arg(&mnt_dir).arg("-force").status();
        copy_res?;

        dirs.save_install_state(&InstallState {
            installed_version: manifest.version.clone(),
            asset_filename: asset.filename.clone(),
            sha256: asset.sha256.clone(),
            os: asset.os.clone(),
            arch: asset.arch.clone(),
            install_method: "macos-dmg".to_string(),
        })?;
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (dirs, dmg_path, manifest, asset);
        Err("macOS DMG can only be installed on macOS.".into())
    }
}

fn find_staged_root(stage_dir: &Path) -> PathBuf {
    let entries: Vec<_> = fs::read_dir(stage_dir)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    if entries.len() == 1 && entries[0].path().is_dir() && entries[0].file_name() != "Funtime.app" {
        return entries[0].path();
    }
    stage_dir.to_path_buf()
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst)
        .map_err(|e| format!("Failed creating {}: {e}", dst.display()))?;
    for entry in fs::read_dir(src).map_err(|e| format!("Failed reading {}: {e}", src.display()))? {
        let entry = entry.map_err(|e| format!("Dir walk error: {e}"))?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            if let Err(e) = fs::copy(&from, &to) {
                return Err(format!(
                    "Could not replace {} ({e}). Close Funtime if it is currently running and retry `funtime update`.",
                    to.display()
                ));
            }
            preserve_exec_bit(&from, &to);
        }
    }
    Ok(())
}

#[cfg(unix)]
fn preserve_exec_bit(from: &Path, to: &Path) {
    if let Ok(meta) = fs::metadata(from) {
        let _ = fs::set_permissions(to, meta.permissions());
    }
}

#[cfg(not(unix))]
fn preserve_exec_bit(_from: &Path, _to: &Path) {}

fn install_staged_files(
    dirs: &AppDirs,
    stage_dir: &Path,
    manifest: &ReleaseManifest,
    asset: &ReleaseAsset,
) -> Result<(), String> {
    let src_root = find_staged_root(stage_dir);

    // Replace files cleanly while keeping data_dir untouched
    for entry in fs::read_dir(&src_root).map_err(|e| format!("Staged root missing: {e}"))? {
        let entry = entry.map_err(|e| format!("Staged entry error: {e}"))?;
        let from = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if name_str == "funtime" || name_str == "funtime.exe" {
            let cli_dest = dirs.bin_dir.join(&name);
            replace_running_safe(&from, &cli_dest)?;
            let app_cli_copy = dirs.app_dir.join(&name);
            if app_cli_copy != cli_dest {
                let _ = replace_running_safe(&from, &app_cli_copy);
            }
        } else if name_str == "Funtime.app" {
            if let Some(apps_dir) = &dirs.applications_dir {
                let target_app = apps_dir.join("Funtime.app");
                if target_app.exists() {
                    let _ = fs::remove_dir_all(&target_app);
                }
                copy_dir_recursive(&from, &target_app)?;
            }
            let backup_app = dirs.app_dir.join("Funtime.app");
            if backup_app.exists() {
                let _ = fs::remove_dir_all(&backup_app);
            }
            copy_dir_recursive(&from, &backup_app)?;
        } else if name_str == "bin" && from.is_dir() {
            for bentry in fs::read_dir(&from).map_err(|e| format!("Failed reading staged bin dir: {e}"))? {
                let bentry = bentry.map_err(|e| format!("Staged bin entry error: {e}"))?;
                let bfrom = bentry.path();
                if bfrom.is_file() {
                    let bdest = dirs.bin_dir.join(bentry.file_name());
                    replace_running_safe(&bfrom, &bdest)?;
                }
            }
        } else if from.is_dir() {
            copy_dir_recursive(&from, &dirs.app_dir.join(&name))?;
        } else {
            let dest = dirs.app_dir.join(&name);
            replace_running_safe(&from, &dest)?;
        }
    }

    dirs.save_install_state(&InstallState {
        installed_version: manifest.version.clone(),
        asset_filename: asset.filename.clone(),
        sha256: asset.sha256.clone(),
        os: asset.os.clone(),
        arch: asset.arch.clone(),
        install_method: "portable-cli".to_string(),
    })?;
    Ok(())
}

fn replace_running_safe(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    #[cfg(target_os = "windows")]
    if dst.exists() {
        let old = dst.with_extension("exe.old");
        let _ = fs::remove_file(&old);
        if fs::rename(dst, &old).is_err() {
            return Err(format!(
                "Cannot overwrite {} because it is in use. Close Funtime and re-run `funtime update`.",
                dst.display()
            ));
        }
    }
    fs::copy(src, dst).map_err(|e| {
        format!(
            "Could not write {} ({e}). Close any running Funtime instance and try again.",
            dst.display()
        )
    })?;
    preserve_exec_bit(src, dst);
    Ok(())
}

pub fn cmd_uninstall(dirs: &AppDirs, purge_data: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let inno_unins = dirs.app_dir.join("unins000.exe");
        if inno_unins.is_file() {
            println!("Running Funtime uninstaller...");
            let status = Command::new(&inno_unins)
                .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"])
                .status();
            if let Ok(st) = status {
                if !st.success() {
                    eprintln!("Warning: unins000.exe exited with {st}; continuing file cleanup.");
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    if Path::new("/var/lib/dpkg/info/funtime.list").exists() {
        println!("System package detected (dpkg). Remove the Debian package with:");
        if purge_data {
            println!("  sudo apt remove funtime");
        } else {
            println!("  sudo apt remove funtime");
            println!("Your user save data in {} will be preserved.", dirs.data_dir.display());
            return Ok(());
        }
    }

    for dir in [&dirs.app_dir, &dirs.cache_downloads_dir, &dirs.tmp_dir, &dirs.logs_dir] {
        if dir.exists() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    if let Some(_apps_dir) = &dirs.applications_dir {
        #[cfg(target_os = "macos")]
        {
            let bundle = _apps_dir.join("Funtime.app");
            if bundle.exists() {
                let _ = fs::remove_dir_all(&bundle);
            }
        }
        #[cfg(target_os = "linux")]
        {
            let _ = remove_file_if_exists(&_apps_dir.join("funtime.desktop"));
        }
    }

    if !purge_data {
        let _ = remove_file_if_exists(&dirs.install_meta_path());
    } else {
        if dirs.data_dir.exists() {
            let _ = fs::remove_dir_all(&dirs.data_dir);
        }
        if dirs.config_dir.exists() {
            let _ = fs::remove_dir_all(&dirs.config_dir);
        }
    }

    let cli_bin = if cfg!(windows) {
        dirs.bin_dir.join("funtime.exe")
    } else {
        dirs.bin_dir.join("funtime")
    };
    if cli_bin.exists() {
        if fs::remove_file(&cli_bin).is_err() {
            #[cfg(target_os = "windows")]
            {
                let old = cli_bin.with_extension("exe.old");
                let _ = fs::remove_file(&old);
                if fs::rename(&cli_bin, &old).is_ok() {
                    let old_s = old.to_string_lossy().replace('"', "");
                    let _ = Command::new("cmd")
                        .args(["/C", &format!("ping -n 2 127.0.0.1 >nul & del /F /Q \"{old_s}\"")])
                        .spawn();
                }
            }
        }
    }

    println!("Funtime application files and caches removed.");
    if purge_data {
        println!("User data and configuration deleted (--purge-data).");
    } else {
        println!(
            "User save data preserved in {}. Re-run with `--purge-data` to delete saves too.",
            dirs.data_dir.display()
        );
    }
    Ok(())
}
