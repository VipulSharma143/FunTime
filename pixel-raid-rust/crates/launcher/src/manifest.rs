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
                "Unsupported CPU architecture '{other_arch}' on '{os}'. No precompiled release is published for this target."
            ))
        }
    };
    Ok((os, arch))
}

pub fn is_trusted_release_url(url: &str) -> bool {
    let expected_prefix = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/download/");
    url.starts_with(&expected_prefix) && !url.contains("..")
}

pub fn select_update_asset<'a>(
    manifest: &'a ReleaseManifest,
    os: &str,
    arch: &str,
) -> Result<&'a ReleaseAsset, String> {
    let preferred_formats: &[&str] = match os {
        "windows" => &["installer-exe", "portable-zip"],
        "linux" => &["appimage", "portable-tar-gz"],
        "macos" => &["dmg", "portable-tar-gz"],
        _ => &[],
    };

    let mut chosen: Option<&ReleaseAsset> = None;
    for fmt in preferred_formats {
        if let Some(a) = manifest
            .assets
            .iter()
            .find(|a| a.os == os && a.arch == arch && a.format == *fmt)
        {
            chosen = Some(a);
            break;
        }
    }

    let asset = chosen.ok_or_else(|| {
        format!(
            "Release {} does not contain a validated installer package for {os}/{arch}.",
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
    fn prefers_native_setup_formats_and_rejects_untrusted_urls() {
        let good = ReleaseManifest {
            product: "Funtime".into(),
            version: "0.0.4".into(),
            tag: "v0.0.4".into(),
            release_date: "2026-12-30".into(),
            assets: vec![
                ReleaseAsset {
                    os: "windows".into(),
                    arch: "x64".into(),
                    format: "installer-exe".into(),
                    filename: "Funtime-Windows-x64-Setup.exe".into(),
                    url: "https://github.com/VipulSharma143/FunTime/releases/download/v0.0.4/Funtime-Windows-x64-Setup.exe".into(),
                    sha256: "b".repeat(64),
                    min_os: "Windows 10".into(),
                    dependencies: "None".into(),
                },
                ReleaseAsset {
                    os: "linux".into(),
                    arch: "x64".into(),
                    format: "appimage".into(),
                    filename: "Funtime-Linux-x64.AppImage".into(),
                    url: "https://github.com/VipulSharma143/FunTime/releases/download/v0.0.4/Funtime-Linux-x64.AppImage".into(),
                    sha256: "c".repeat(64),
                    min_os: "Ubuntu 22.04".into(),
                    dependencies: "libasound2".into(),
                },
            ],
        };
        assert_eq!(
            select_update_asset(&good, "windows", "x64").unwrap().filename,
            "Funtime-Windows-x64-Setup.exe"
        );
        assert_eq!(
            select_update_asset(&good, "linux", "x64").unwrap().filename,
            "Funtime-Linux-x64.AppImage"
        );

        let mut evil = good.clone();
        evil.assets[1].url = "https://evil.example.com/Funtime.AppImage".into();
        assert!(select_update_asset(&evil, "linux", "x64").is_err());
    }
}
