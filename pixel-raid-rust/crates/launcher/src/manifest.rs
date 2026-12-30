use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

pub const REPO_OWNER: &str = "VipulSharma143";
pub const REPO_NAME: &str = "FunTime";
pub const LATEST_MANIFEST_URL: &str =
    "https://github.com/VipulSharma143/FunTime/releases/latest/download/manifest.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseManifest {
    pub product: String,
    pub version: String,
    pub tag: String,
    pub release_date: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub os: String,
    pub arch: String,
    pub format: String,
    pub filename: String,
    pub url: String,
    pub sha256: String,
    pub min_os: String,
    pub dependencies: String,
}

pub fn detect_host_platform() -> Result<(&'static str, &'static str), String> {
    let os = match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        "linux" => "linux",
        other => {
            return Err(format!(
                "Unsupported operating system '{other}'. Funtime supports Windows, macOS, Linux, and Android."
            ))
        }
    };
    let arch = match (os, std::env::consts::ARCH) {
        ("windows", "x86_64") => "x64",
        ("macos", "aarch64") => "arm64",
        ("macos", "x86_64") => "x64",
        ("linux", "x86_64") => "x64",
        (_, other_arch) => {
            return Err(format!(
                "Unsupported CPU architecture '{other_arch}' on '{os}'. No precompiled binary is published for this target."
            ))
        }
    };
    Ok((os, arch))
}

pub fn is_trusted_release_url(url: &str) -> bool {
    let expected_prefix = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/download/");
    url.starts_with(&expected_prefix) && !url.contains("..")
}

pub fn select_portable_asset<'a>(
    manifest: &'a ReleaseManifest,
    os: &str,
    arch: &str,
) -> Result<&'a ReleaseAsset, String> {
    let wanted_format = if os == "windows" {
        "portable-zip"
    } else {
        "portable-tar-gz"
    };
    let asset = manifest
        .assets
        .iter()
        .find(|a| a.os == os && a.arch == arch && a.format == wanted_format)
        .ok_or_else(|| {
            format!(
                "Release {} does not contain a validated '{wanted_format}' package for {os}/{arch}.",
                manifest.tag
            )
        })?;

    if !is_trusted_release_url(&asset.url) {
        return Err(format!(
            "Refusing untrusted download URL in manifest: {}",
            asset.url
        ));
    }
    if asset.sha256.len() != 64 || !asset.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!(
            "Invalid SHA-256 digest in release manifest for {}.",
            asset.filename
        ));
    }
    Ok(asset)
}

pub fn compare_semver(a: &str, b: &str) -> Option<Ordering> {
    fn parse(v: &str) -> Option<(u64, u64, u64)> {
        let clean = v.trim().trim_start_matches(['v', 'V']);
        let core = clean.split(['-', '+']).next()?;
        let mut it = core.split('.');
        let maj = it.next()?.parse().ok()?;
        let min = it.next()?.parse().ok()?;
        let pat = it.next()?.parse().ok()?;
        if it.next().is_some() {
            return None;
        }
        Some((maj, min, pat))
    }
    Some(parse(a)?.cmp(&parse(b)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_ordering() {
        assert_eq!(compare_semver("0.0.1", "v0.0.2"), Some(Ordering::Less));
        assert_eq!(compare_semver("0.0.2", "0.0.2"), Some(Ordering::Equal));
        assert_eq!(compare_semver("v0.1.0", "0.0.99"), Some(Ordering::Greater));
    }

    #[test]
    fn rejects_untrusted_asset_url() {
        let m = ReleaseManifest {
            product: "Funtime".into(),
            version: "0.0.2".into(),
            tag: "v0.0.2".into(),
            release_date: "2026-12-30".into(),
            assets: vec![ReleaseAsset {
                os: "linux".into(),
                arch: "x64".into(),
                format: "portable-tar-gz".into(),
                filename: "Funtime-Linux-x64-Portable.tar.gz".into(),
                url: "https://evil.example.com/Funtime.tar.gz".into(),
                sha256: "a".repeat(64),
                min_os: "Ubuntu 22.04".into(),
                dependencies: "libasound2".into(),
            }],
        };
        assert!(select_portable_asset(&m, "linux", "x64").is_err());
    }
}
