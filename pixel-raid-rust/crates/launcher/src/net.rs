use std::fs::{self};
use std::path::Path;
use std::process::Command;

use crate::manifest::{is_trusted_release_url, ReleaseManifest, LATEST_MANIFEST_URL};
use crate::sha256::sha256_file;

fn run_curl_download(url: &str, dest: &Path) -> Result<(), String> {
    let curl_bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let status = Command::new(curl_bin)
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--retry",
            "2",
            "--retry-delay",
            "1",
            "--connect-timeout",
            "15",
            "--max-time",
            "180",
            "-A",
            concat!("Funtime/", env!("CARGO_PKG_VERSION")),
            "-o",
        ])
        .arg(dest)
        .arg(url)
        .output();

    match status {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if stderr.contains("403") || stderr.contains("429") {
                Err(format!(
                    "GitHub rate-limited the download request ({stderr}). Please retry in a minute."
                ))
            } else if stderr.contains("404") {
                Err(format!(
                    "Release asset or manifest was not found on GitHub Releases ({url}). Has a release been published yet?"
                ))
            } else {
                Err(format!("HTTPS download failed for {url}: {stderr}"))
            }
        }
        Err(e) => Err(format!("Could not invoke {curl_bin}: {e}")),
    }
}

#[cfg(target_os = "windows")]
fn run_fallback_download(url: &str, dest: &Path) -> Result<(), String> {
    let ps_cmd = format!(
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         Invoke-WebRequest -UseBasicParsing -Uri '{}' -OutFile '{}'",
        url.replace('\'', "''"),
        dest.to_string_lossy().replace('\'', "''")
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_cmd])
        .output()
        .map_err(|e| format!("Fallback PowerShell download failed to start: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!("PowerShell download failed: {stderr}"))
    }
}

#[cfg(not(target_os = "windows"))]
fn run_fallback_download(url: &str, dest: &Path) -> Result<(), String> {
    let out = Command::new("wget")
        .args(["--https-only", "-q", "-O"])
        .arg(dest)
        .arg(url)
        .output()
        .map_err(|e| format!("Neither curl nor wget could be run ({e})."))?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!("wget failed: {stderr}"))
    }
}

pub fn download_https_atomic(url: &str, dest: &Path) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err(format!("Refusing non-HTTPS URL: {url}"));
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating parent dir {}: {e}", parent.display()))?;
    }
    let part = dest.with_extension("part");
    if part.exists() {
        let _ = fs::remove_file(&part);
    }

    if let Err(primary_err) = run_curl_download(url, &part) {
        if let Err(fallback_err) = run_fallback_download(url, &part) {
            let _ = fs::remove_file(&part);
            return Err(format!("{primary_err}\nFallback also failed: {fallback_err}"));
        }
    }

    let meta = fs::metadata(&part)
        .map_err(|e| format!("Downloaded file missing at {}: {e}", part.display()))?;
    if meta.len() == 0 {
        let _ = fs::remove_file(&part);
        return Err(format!("Downloaded file from {url} was empty."));
    }

    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&part, dest)
        .map_err(|e| format!("Failed finalizing download {}: {e}", dest.display()))?;
    Ok(())
}

pub fn fetch_latest_manifest(tmp_dir: &Path) -> Result<ReleaseManifest, String> {
    let manifest_tmp = tmp_dir.join("manifest.json");
    download_https_atomic(LATEST_MANIFEST_URL, &manifest_tmp)?;
    let txt = fs::read_to_string(&manifest_tmp)
        .map_err(|e| format!("Failed reading downloaded manifest: {e}"))?;
    let _ = fs::remove_file(&manifest_tmp);
    let manifest: ReleaseManifest = serde_json::from_str(&txt)
        .map_err(|e| format!("Release manifest JSON is invalid: {e}"))?;
    if manifest.product != "Funtime" {
        return Err(format!(
            "Unexpected manifest product '{}' (expected 'Funtime').",
            manifest.product
        ));
    }
    Ok(manifest)
}

pub fn download_and_verify_asset(
    url: &str,
    expected_sha256: &str,
    cache_dest: &Path,
) -> Result<(), String> {
    if !is_trusted_release_url(url) {
        return Err(format!("Refusing untrusted download URL: {url}"));
    }
    let expected = expected_sha256.trim().to_ascii_lowercase();

    if cache_dest.is_file() {
        if let Ok(actual) = sha256_file(cache_dest) {
            if actual == expected {
                return Ok(());
            }
        }
        let _ = fs::remove_file(cache_dest);
    }

    download_https_atomic(url, cache_dest)?;
    let actual = sha256_file(cache_dest)?;
    if actual != expected {
        let _ = fs::remove_file(cache_dest);
        return Err(format!(
            "SHA-256 verification failed!\n  Expected: {expected}\n  Actual:   {actual}\nDeleted unverified download."
        ));
    }
    Ok(())
}
