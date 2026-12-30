pub mod arcade;
pub mod atmosphere;
pub mod constants;
pub mod controls;
pub mod engine;
pub mod font;
pub mod games;
pub mod level;
pub mod renderer;
pub mod rng;
pub mod session;
pub mod sprites;
pub mod synth;
pub mod system;
pub mod types;

pub use arcade::{ArcadeGame, DiscInfo, Hotkey, NavKey};
pub use constants::{STEP, VIEW_H, VIEW_W};
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub use controls::*;
pub use engine::Game;
pub use games::{DiscEntry, GAME_CATALOG};
pub use renderer::{HitButton, SoftwareRenderer, UiAction};
pub use session::{load_save, store_save, store_save_full, GameSession, SaveData, GFX_ROW_COUNT};
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::SoundBank;

    #[test]
    fn test_synth_wavs_valid() {
        let bank = SoundBank::generate();
        assert_eq!(bank.wavs.len(), 19);
        for (_id, wav) in &bank.wavs {
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
        }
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
    fn test_session_lifecycle_and_backdrop_scroll() {
        let mut session = GameSession::from_save(42, SaveData::default(), false);
        assert!(session.in_boot());
        let boot_frame = session.render_frame();
        assert_eq!(boot_frame.len(), VIEW_W * VIEW_H * 4);
        assert!(!session.buttons.is_empty());

        // Advance past boot duration -> lands automatically in CD Player deck
        for _ in 0..45 {
            let _ = session.step_simulation(0.06);
        }
        assert!(session.in_cd_player());
        assert_eq!(session.selected_disc(), 0);
        let cd_frame = session.render_frame();
        assert_eq!(cd_frame.len(), VIEW_W * VIEW_H * 4);

        // Cycle to Disc 02 (ASTRO VIPER), launch via confirm + spin-up timer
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

        session.input = InputState { right: true, fire: true, ..Default::default() };
        for _ in 0..20 {
            let _ = session.step_simulation(STEP);
            let f = session.render_frame();
            assert_eq!(f.len(), VIEW_W * VIEW_H * 4);
        }

        // Eject back to CD Player and switch to Disc 01 (PIXEL RAID)
        assert!(session.on_hotkey(Hotkey::EjectDisc));
        assert!(session.in_cd_player());
        assert!(session.on_nav(NavKey::Left));
        assert_eq!(session.selected_disc(), 0);
        session.launch_disc(0);
        assert!(session.on_nav(NavKey::Confirm));
        assert!(session.is_playing());

        session.input = InputState { right: true, ..Default::default() };
        for _ in 0..20 {
            let _ = session.step_simulation(STEP);
            let f = session.render_frame();
            assert_eq!(f.len(), VIEW_W * VIEW_H * 4);
        }

        // Test GFX menu inside PIXEL RAID cartridge
        assert!(session.on_hotkey(Hotkey::ToggleGfx));
        assert!(session.is_gfx_open());
        assert!(!session.is_playing());
        assert!(session.on_nav(NavKey::Down));
        assert!(session.on_nav(NavKey::Confirm));
        assert!(session.on_hotkey(Hotkey::BackOrPause));
        assert!(!session.is_gfx_open());
    }
}
