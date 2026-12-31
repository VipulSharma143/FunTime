pub mod catalog;
pub mod session;
pub mod system;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub use catalog::{create_disc, DiscEntry, GAME_CATALOG};
pub use funtime_common::synth;
pub use funtime_common::*;
pub use sector_raid::{self, Game, SoftwareRenderer};
pub use astro_viper::{self, AstroViperCartridge};
pub use funtime_utilities::{
    apply_emissive_bloom, lerp_rgb, lerp_u8, rng, unpack, BloomBuffer, FrameBuffer, SpritePixels,
};
pub use session::{load_save, store_save, store_save_full, GameSession, GFX_ROW_COUNT};

#[cfg(test)]
mod tests {
    use super::*;
    use funtime_common::synth::SoundBank;
    use funtime_common::{Hotkey, InputState, Mode, NavKey, Preset, STEP, VIEW_H, VIEW_W};

    #[test]
    fn test_synth_wavs_valid() {
        let bank = SoundBank::generate();
        assert_eq!(bank.wavs.len(), 24);
        for (_id, wav) in &bank.wavs {
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
        }
    }

    #[test]
    fn test_in_game_changelog_matches_app_version() {
        let menu = system::ChangelogMenu::new();
        assert!(!menu.entries.is_empty());
        assert_eq!(menu.entries[0].version, APP_VERSION);

        let mut session = GameSession::from_save(123, SaveData::default(), false);
        session.skip_boot();
        assert!(session.in_cd_player());
        let _ = session.render_frame();
        let notes_btn = session
            .buttons
            .iter()
            .find(|b| b.action == UiAction::OpenChangelog)
            .expect("NOTES button present on CD deck")
            .clone();
        assert!(session.click_virtual(notes_btn.x as f32 + 4.0, notes_btn.y as f32 + 4.0));
        let cl_frame = session.render_frame();
        assert_eq!(cl_frame.len(), VIEW_W * VIEW_H * 4);
        assert!(session.on_nav(NavKey::Down));
        assert!(session.on_nav(NavKey::Right));
        assert!(session.on_hotkey(Hotkey::BackOrPause));
    }

    #[test]
    fn test_renderer_all_themes_and_modes() {
        let mut renderer = SoftwareRenderer::new(true);
        let mut gfx = GfxSettings::default();
        for stage in 1..=6 {
            let mut g = Game::new(999 + stage as u64, 1500, false);
            if stage > 1 {
                g.start_game();
                g.stage = stage;
                g.load_stage(stage);
                g.mode = Mode::Playing;
                g.tick(STEP);
            }
            let hud = g.hud_state();
            let snap = g.render_snapshot();
            renderer.render(&snap, &hud, &gfx, g.stage_summary.as_ref());
            let frame = renderer.frame();
            assert_eq!(frame.len(), VIEW_W * VIEW_H * 4);
            assert!(frame.iter().any(|&b| b != 0));
            assert!(!renderer.buttons.is_empty());
        }
        renderer.gfx_open = true;
        let g = Game::new(777, 0, false);
        let hud = g.hud_state();
        let snap = g.render_snapshot();
        renderer.render(&snap, &hud, &gfx, None);
        assert!(renderer.buttons.len() >= 15);
        gfx.apply_preset(Preset::Cinematic);
        renderer.render(&snap, &hud, &gfx, None);
    }

    #[test]
    fn test_session_lifecycle_and_controls_isolation() {
        let mut session = GameSession::from_save(42, SaveData::default(), false);
        assert!(session.in_boot());
        let boot_frame = session.render_frame();
        assert_eq!(boot_frame.len(), VIEW_W * VIEW_H * 4);
        assert!(!session.buttons.is_empty());

        for _ in 0..45 {
            let _ = session.step_simulation(0.06);
        }
        assert!(session.in_cd_player());
        assert_eq!(session.selected_disc(), 0);
        let cd_frame = session.render_frame();
        assert_eq!(cd_frame.len(), VIEW_W * VIEW_H * 4);

        // Switch to Disc 02 (Astro Viper), launch via confirm
        assert!(session.on_nav(NavKey::Right));
        assert_eq!(session.selected_disc(), 1);
        assert!(session.on_nav(NavKey::Confirm));
        for _ in 0..10 {
            let _ = session.step_simulation(0.05);
        }
        assert!(!session.in_cd_player());
        assert!(!session.is_playing());
        assert!(session.on_nav(NavKey::Confirm));
        assert!(session.is_playing());

        session.input = InputState {
            right: true,
            fire: true,
            ..Default::default()
        };
        for _ in 0..20 {
            let _ = session.step_simulation(STEP);
            let f = session.render_frame();
            assert_eq!(f.len(), VIEW_W * VIEW_H * 4);
        }

        // Eject back to CD Player and switch to Disc 01 (Sector Raid)
        assert!(session.on_hotkey(Hotkey::EjectDisc));
        assert!(session.in_cd_player());
        assert!(session.on_nav(NavKey::Left));
        assert_eq!(session.selected_disc(), 0);
        session.launch_disc(0);
        assert!(session.on_nav(NavKey::Confirm));
        assert!(session.is_playing());

        session.input = InputState {
            right: true,
            ..Default::default()
        };
        for _ in 0..20 {
            let _ = session.step_simulation(STEP);
            let f = session.render_frame();
            assert_eq!(f.len(), VIEW_W * VIEW_H * 4);
        }

        assert!(session.on_hotkey(Hotkey::ToggleGfx));
        assert!(session.is_gfx_open());
        assert!(!session.is_playing());
        assert!(session.on_nav(NavKey::Down));
        assert!(session.on_nav(NavKey::Confirm));
        assert!(session.on_hotkey(Hotkey::BackOrPause));
        assert!(!session.is_gfx_open());
    }
}
