use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Separated user-space directory layout for Funtime binaries, caches, config, saves, and logs.
#[derive(Debug, Clone)]
pub struct AppDirs {
    pub bin_dir: PathBuf,
    pub app_dir: PathBuf,
    pub cache_downloads_dir: PathBuf,
    pub tmp_dir: PathBuf,
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub applications_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstallState {
    pub installed_version: String,
    pub asset_filename: String,
    pub sha256: String,
    pub os: String,
    pub arch: String,
    pub install_method: String,
}

impl AppDirs {
    pub fn resolve() -> Result<Self, String> {
        #[cfg(target_os = "windows")]
        {
            let local = std::env::var("LOCALAPPDATA")
                .map(PathBuf::from)
                .map_err(|_| "LOCALAPPDATA environment variable is not set.".to_string())?;
            let roaming = std::env::var("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|_| local.clone());
            let base = local.join("Funtime");
            let roaming_cfg = roaming.join("Funtime").join("config");
            return Ok(Self {
                bin_dir: base.join("bin"),
                app_dir: base.join("app"),
                cache_downloads_dir: base.join("cache").join("downloads"),
                tmp_dir: base.join("cache").join("tmp"),
                config_dir: roaming_cfg,
                data_dir: base.join("data"),
                logs_dir: base.join("logs"),
                applications_dir: None,
            });
        }

        #[cfg(target_os = "macos")]
        {
            let home = std::env::var("HOME")
                .map(PathBuf::from)
                .map_err(|_| "HOME environment variable is not set.".to_string())?;
            let app_support = home.join("Library").join("Application Support").join("Funtime");
            return Ok(Self {
                bin_dir: home.join(".local").join("bin"),
                app_dir: app_support.join("app"),
                cache_downloads_dir: home.join("Library").join("Caches").join("Funtime").join("downloads"),
                tmp_dir: home.join("Library").join("Caches").join("Funtime").join("tmp"),
                config_dir: app_support.join("config"),
                data_dir: app_support.join("data"),
                logs_dir: home.join("Library").join("Logs").join("Funtime"),
                applications_dir: Some(home.join("Applications")),
            });
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            let home = std::env::var("HOME")
                .map(PathBuf::from)
                .map_err(|_| "HOME environment variable is not set.".to_string())?;
            let data_root = non_empty_env("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local").join("share"));
            let cache_root = non_empty_env("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache"));
            let config_root = non_empty_env("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
            let state_root = non_empty_env("XDG_STATE_HOME").unwrap_or_else(|| home.join(".local").join("state"));
            let bin_root = non_empty_env("XDG_BIN_HOME").unwrap_or_else(|| home.join(".local").join("bin"));

            return Ok(Self {
                bin_dir: bin_root,
                app_dir: data_root.join("funtime").join("app"),
                cache_downloads_dir: cache_root.join("funtime").join("downloads"),
                tmp_dir: cache_root.join("funtime").join("tmp"),
                config_dir: config_root.join("funtime"),
                data_dir: data_root.join("funtime").join("data"),
                logs_dir: state_root.join("funtime").join("logs"),
                applications_dir: Some(data_root.join("applications")),
            });
        }
    }

    pub fn install_meta_path(&self) -> PathBuf {
        self.config_dir.join("install-state.json")
    }

    pub fn load_install_state(&self) -> Option<InstallState> {
        let txt = fs::read_to_string(self.install_meta_path()).ok()?;
        serde_json::from_str(&txt).ok()
    }

    pub fn save_install_state(&self, state: &InstallState) -> Result<(), String> {
        fs::create_dir_all(&self.config_dir)
            .map_err(|e| format!("Failed creating config dir: {e}"))?;
        let json = serde_json::to_string_pretty(state)
            .map_err(|e| format!("Failed serializing install state: {e}"))?;
        fs::write(self.install_meta_path(), json)
            .map_err(|e| format!("Failed writing install state: {e}"))
    }

    pub fn ensure_runtime_dirs(&self) -> Result<(), String> {
        for dir in [
            &self.bin_dir,
            &self.app_dir,
            &self.cache_downloads_dir,
            &self.tmp_dir,
            &self.config_dir,
            &self.data_dir,
            &self.logs_dir,
        ] {
            fs::create_dir_all(dir)
                .map_err(|e| format!("Failed creating directory {}: {e}", dir.display()))?;
        }
        Ok(())
    }

    pub fn cleanup_old_downloads(&self, keep_filename: Option<&str>) {
        let Ok(entries) = fs::read_dir(&self.cache_downloads_dir) else {
            return;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let name = entry.file_name();
                if keep_filename != Some(name.to_string_lossy().as_ref()) {
                    let _ = fs::remove_file(p);
                }
            }
        }
    }

    pub fn clean_tmp(&self) {
        if self.tmp_dir.exists() {
            let _ = fs::remove_dir_all(&self.tmp_dir);
        }
        let _ = fs::create_dir_all(&self.tmp_dir);
    }

    pub fn append_log(&self, message: &str) {
        let _ = fs::create_dir_all(&self.logs_dir);
        let log_file = self.logs_dir.join("funtime.log");
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_file) {
            let _ = writeln!(f, "[{ts}] {message}");
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn non_empty_env(name: &str) -> Option<PathBuf> {
    std::env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

pub fn remove_file_if_exists(p: &Path) -> std::io::Result<()> {
    if p.exists() {
        fs::remove_file(p)?;
    }
    Ok(())
}
