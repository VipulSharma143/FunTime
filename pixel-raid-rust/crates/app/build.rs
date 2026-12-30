use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(path) = env::var("PATH") {
        for dir in env::split_paths(&path) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits) {
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path().join("x64").join("rc.exe"))
            .filter(|p| p.is_file())
            .collect();
        versions.sort();
        if let Some(newest) = versions.pop() {
            return Some(newest);
        }
    }
    None
}

fn parse_ver_quad(ver: &str) -> (u16, u16, u16, u16) {
    let mut parts = ver.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    (major, minor, patch, 0)
}

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/icons/funtime.ico");
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico_path = manifest_dir
        .join("..")
        .join("..")
        .join("packaging")
        .join("icons")
        .join("funtime.ico");
    if !ico_path.is_file() {
        println!(
            "cargo:warning=Funtime icon not found at {}, skipping Windows resource embedding.",
            ico_path.display()
        );
        return;
    }

    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=Windows SDK rc.exe not found; skipping icon/VERSIONINFO resource.");
        return;
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_file = out_dir.join("funtime.rc");
    let res_file = out_dir.join("funtime.res");

    let ver_str = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.1".to_string());
    let (maj, min, pat, bld) = parse_ver_quad(&ver_str);
    let ico_escaped = ico_path.to_string_lossy().replace('\\', "/");

    let rc_content = format!(
        "1 ICON \"{ico}\"\n\
         1 VERSIONINFO\n\
         FILEVERSION {maj},{min},{pat},{bld}\n\
         PRODUCTVERSION {maj},{min},{pat},{bld}\n\
         FILEFLAGSMASK 0x3fL\n\
         FILEFLAGS 0x0L\n\
         FILEOS 0x40004L\n\
         FILETYPE 0x1L\n\
         FILESUBTYPE 0x0L\n\
         BEGIN\n\
           BLOCK \"StringFileInfo\"\n\
           BEGIN\n\
             BLOCK \"040904b0\"\n\
             BEGIN\n\
               VALUE \"CompanyName\", \"Funtime\\0\"\n\
               VALUE \"FileDescription\", \"Funtime\\0\"\n\
               VALUE \"FileVersion\", \"{ver_str}\\0\"\n\
               VALUE \"InternalName\", \"Funtime\\0\"\n\
               VALUE \"OriginalFilename\", \"Funtime.exe\\0\"\n\
               VALUE \"ProductName\", \"Funtime\\0\"\n\
               VALUE \"ProductVersion\", \"{ver_str}\\0\"\n\
             END\n\
           END\n\
           BLOCK \"VarFileInfo\"\n\
           BEGIN\n\
             VALUE \"Translation\", 0x409, 1200\n\
           END\n\
         END\n",
        ico = ico_escaped
    );

    fs::write(&rc_file, rc_content).expect("write funtime.rc");
    let status = Command::new(&rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(&rc_file)
        .status();

    match status {
        Ok(st) if st.success() => {
            println!(
                "cargo:rustc-link-arg-bin=pixel-raid-app={}",
                res_file.display()
            );
        }
        Ok(st) => {
            println!("cargo:warning=rc.exe exited with status {st}; skipping Windows resource.");
        }
        Err(e) => {
            println!("cargo:warning=Failed to run rc.exe ({e}); skipping Windows resource.");
        }
    }
}
