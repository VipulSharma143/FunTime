use funtime_common::{GfxSettings, SaveData};

#[cfg(not(target_arch = "wasm32"))]
fn save_path() -> Option<std::path::PathBuf> {
    if let Ok(custom) = std::env::var("FUNTIME_DATA_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Some(std::path::PathBuf::from(trimmed).join("save.json"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return Some(
                std::path::PathBuf::from(local)
                    .join("Funtime")
                    .join("data")
                    .join("save.json"),
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("Funtime")
                    .join("data")
                    .join("save.json"),
            );
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return Some(
                    std::path::PathBuf::from(xdg)
                        .join("funtime")
                        .join("data")
                        .join("save.json"),
                );
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("funtime")
                    .join("data")
                    .join("save.json"),
            );
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn legacy_save_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return Some(
                std::path::PathBuf::from(local)
                    .join("PixelRaid")
                    .join("save.json"),
            );
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("pixel-raid")
                    .join("save.json"),
            );
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_save_from_paths(
    primary: Option<&std::path::Path>,
    legacy: Option<&std::path::Path>,
) -> SaveData {
    if let Some(p) = primary {
        if let Ok(txt) = std::fs::read_to_string(p) {
            if let Ok(s) = serde_json::from_str::<SaveData>(&txt) {
                return s;
            }
        }
    }
    if let Some(lp) = legacy {
        if let Ok(txt) = std::fs::read_to_string(lp) {
            if let Ok(s) = serde_json::from_str::<SaveData>(&txt) {
                if let Some(p) = primary {
                    if let Some(parent) = p.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::write(p, &txt);
                }
                return s;
            }
        }
    }
    SaveData::default()
}

pub fn load_save() -> SaveData {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let primary = save_path();
        let legacy = legacy_save_path();
        return load_save_from_paths(primary.as_deref(), legacy.as_deref());
    }
    #[cfg(target_arch = "wasm32")]
    SaveData::default()
}

pub fn store_save(hi: i32, muted: bool, gfx: &GfxSettings) {
    let mut existing = load_save();
    existing.hi = hi;
    existing.muted = muted;
    existing.gfx = gfx.clone();
    store_save_full(&existing);
}

pub fn store_save_full(data: &SaveData) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(p) = save_path() {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(txt) = serde_json::to_string_pretty(data) {
                let _ = std::fs::write(p, txt);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = data;
    }
}

#[cfg(all(test, not(any(target_arch = "wasm32", target_os = "android"))))]
mod tests {
    use super::*;
    use funtime_common::ControlKey;
    use std::collections::BTreeMap;

    #[test]
    fn controls_persist_independently_per_game() {
        let mut save = SaveData::default();
        save.controls_for_disc_mut("pixel-raid").keys.fire = ControlKey::F;
        save.controls_for_disc_mut("pixel-raid").touch.swap_left_right_sides();

        let pr = save.controls_for_disc("pixel-raid");
        let av = save.controls_for_disc("astro-viper");
        assert_eq!(pr.keys.fire, ControlKey::F);
        assert_eq!(av.keys.fire, ControlKey::J);
        assert!(pr.touch.stick.x > 300.0);
        assert!(av.touch.stick.x < 120.0);

        let json = serde_json::to_string(&save).unwrap();
        let reloaded: SaveData = serde_json::from_str(&json).unwrap();
        assert_eq!(reloaded.controls_for_disc("pixel-raid"), pr);
        assert_eq!(reloaded.controls_for_disc("astro-viper"), av);
    }

    #[test]
    fn load_save_migrates_legacy_without_overwriting_primary() {
        let base = std::env::temp_dir().join(format!("funtime-save-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let legacy_dir = base.join("legacy");
        let primary_dir = base.join("Funtime").join("data");
        std::fs::create_dir_all(&legacy_dir).unwrap();

        let legacy_file = legacy_dir.join("save.json");
        let primary_file = primary_dir.join("save.json");

        let old = SaveData {
            hi: 9900,
            muted: true,
            gfx: GfxSettings::default(),
            last_disc: 1,
            controls: BTreeMap::new(),
            relay_url: None,
        };
        std::fs::write(&legacy_file, serde_json::to_string(&old).unwrap()).unwrap();

        let loaded = load_save_from_paths(Some(&primary_file), Some(&legacy_file));
        assert_eq!(loaded.hi, 9900);
        assert!(loaded.muted);
        assert_eq!(loaded.last_disc, 1);
        assert!(primary_file.exists());

        let newer = SaveData {
            hi: 15400,
            muted: false,
            gfx: GfxSettings::default(),
            last_disc: 0,
            controls: BTreeMap::new(),
            relay_url: None,
        };
        std::fs::write(&primary_file, serde_json::to_string(&newer).unwrap()).unwrap();
        let reloaded = load_save_from_paths(Some(&primary_file), Some(&legacy_file));
        assert_eq!(reloaded.hi, 15400);
        assert!(!reloaded.muted);

        let _ = std::fs::remove_dir_all(&base);
    }
}
