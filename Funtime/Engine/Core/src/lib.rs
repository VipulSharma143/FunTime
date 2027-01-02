pub mod catalog;
pub mod lobby;
pub use funtime_networking as net;
pub mod session;
pub mod system;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub use catalog::{create_disc, DiscEntry, GAME_CATALOG};
pub use funtime_common::synth;
pub use funtime_common::*;
pub use lobby::RoomLobbyUi;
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

    #[test]
    fn relay_url_normalization_maps_browser_and_native_cleanly() {
        assert_eq!(
            crate::net::normalize_relay_url("wss://funtime-relay.fly.dev", true).as_deref(),
            Some("wss://funtime-relay.fly.dev")
        );
        assert_eq!(
            crate::net::normalize_relay_url("wss://funtime-relay.fly.dev", false).as_deref(),
            Some("ws://funtime-relay.fly.dev:7788")
        );
        assert_eq!(
            crate::net::normalize_relay_url("funtime-relay.example.com", false).as_deref(),
            Some("ws://funtime-relay.example.com:7788")
        );
        assert_eq!(crate::net::normalize_relay_url("   ", false), None);
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    #[test]
    fn test_end_to_end_4p_coop_session_lobby_ready_gate_gameplay_and_no_save() {
        use crate::lobby::{
            ACT_AVATAR_NEXT, ACT_CREATE_ROOM, ACT_FOCUS_NAME, ACT_JOIN_CODE, ACT_START_MATCH,
            ACT_TOGGLE_READY,
        };
        use funtime_common::{PlayerAvatar, SaveData};

        let mut base_save = SaveData::default();
        base_save.hi = 9123;

        let mut host = GameSession::from_save(1001, base_save.clone(), false);
        host.skip_boot();
        host.open_coop_rooms();
        let _ = host.render_frame();

        // Set host name "VIPUL" via text input and choose Cobalt avatar
        let click_action = |sess: &mut GameSession, act: UiAction| {
            let _ = sess.render_frame();
            let b = sess
                .buttons
                .iter()
                .find(|btn| btn.action == act)
                .expect("expected room button present")
                .clone();
            assert!(sess.click_virtual(b.x as f32 + 2.0, b.y as f32 + 2.0));
        };

        click_action(&mut host, UiAction::RoomUiAction(ACT_FOCUS_NAME));
        assert!(host.is_text_input_active());
        for _ in 0..8 {
            host.on_text_backspace();
        }
        for ch in "VIPUL".chars() {
            host.on_text_char(ch);
        }
        host.on_nav(NavKey::Confirm); // blur
        assert!(!host.is_text_input_active());
        click_action(&mut host, UiAction::RoomUiAction(ACT_AVATAR_NEXT));
        click_action(&mut host, UiAction::RoomUiAction(ACT_CREATE_ROOM));

        // Read created room code from host (clients join using ONLY the Room Code!)
        let host_ep = host
            .room_lobby()
            .and_then(|l| l.active_room())
            .expect("host active room")
            .clone();

        // Launch 3 client GameSessions with custom names & avatars joining by Room Code ONLY
        let mut clients = Vec::new();
        for (i, (cname, steps)) in [("MAYA", 1usize), ("KAI", 2usize), ("ZOE", 3usize)]
            .into_iter()
            .enumerate()
        {
            let mut cs = GameSession::from_save(2000 + i as u64, SaveData::default(), false);
            cs.skip_boot();
            cs.open_coop_rooms();
            if let Some(lobby) = cs.room_lobby_mut() {
                lobby.player_name = cname.into();
                lobby.join_code = host_ep.code.clone();
                for _ in 0..steps {
                    lobby.avatar = lobby.avatar.next();
                }
            }
            click_action(&mut cs, UiAction::RoomUiAction(ACT_JOIN_CODE));
            clients.push(cs);
        }

        // Pump networking briefly until all 4 screens show 4 joined players + avatars + names
        for _ in 0..250 {
            let _ = host.step_simulation(STEP);
            for c in &mut clients {
                let _ = c.step_simulation(STEP);
            }
            if host
                .room_lobby()
                .and_then(|l| l.active_room())
                .is_some_and(|r| r.player_count() == 4)
                && clients.iter().all(|c| {
                    c.room_lobby()
                        .and_then(|l| l.active_room())
                        .is_some_and(|r| r.player_count() == 4)
                })
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        let c3_room = clients[2]
            .room_lobby()
            .and_then(|l| l.active_room())
            .expect("client 3 room card synced");
        assert_eq!(c3_room.player_count(), 4);
        assert!(c3_room.players.iter().any(|p| p.name == "VIPUL"));
        assert!(c3_room.players.iter().any(|p| p.name == "ZOE"));

        // Attempt Host Start before all players are Ready -> stays blocked in Room Lobby!
        click_action(&mut host, UiAction::RoomUiAction(ACT_START_MATCH));
        let _ = host.step_simulation(STEP);
        assert!(host.room_lobby().is_some(), "Game must NOT start until all players are Ready");

        // All 4 toggle Ready
        click_action(&mut host, UiAction::RoomUiAction(ACT_TOGGLE_READY));
        for c in &mut clients {
            click_action(c, UiAction::RoomUiAction(ACT_TOGGLE_READY));
        }
        for _ in 0..100 {
            let _ = host.step_simulation(STEP);
            for c in &mut clients {
                let _ = c.step_simulation(STEP);
            }
            if host
                .room_lobby()
                .and_then(|l| l.active_room())
                .is_some_and(|r| r.can_start())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        assert!(host.room_lobby().unwrap().active_room().unwrap().can_start());

        // Host starts mission -> ALL 4 GameSessions launch into Sector Raid Co-op!
        click_action(&mut host, UiAction::RoomUiAction(ACT_START_MATCH));
        for _ in 0..100 {
            let _ = host.step_simulation(STEP);
            for c in &mut clients {
                let _ = c.step_simulation(STEP);
            }
            if host.is_playing() && clients.iter().all(|c| c.is_playing()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        assert!(host.is_playing(), "Host entered live co-op gameplay");
        assert!(clients.iter().all(|c| c.is_playing()), "All 3 clients entered live co-op gameplay");

        // Simulate active co-op play & render frames across all 4 screens
        host.input = InputState { right: true, fire: true, ..Default::default() };
        clients[0].input = InputState { left: true, jump: true, ..Default::default() };
        for _ in 0..20 {
            let _ = host.step_simulation(STEP);
            for c in &mut clients {
                let _ = c.step_simulation(STEP);
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        for sess in std::iter::once(&mut host).chain(clients.iter_mut()) {
            let frame = sess.render_frame();
            assert_eq!(frame.len(), VIEW_W * VIEW_H * 4);
            assert!(frame.iter().any(|&b| b != 0));
        }
        // Multiplayer run NEVER mutates/persists hi-score!
        assert_eq!(host.save.hi, 9123);
        let _ = PlayerAvatar::Striker;
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    #[test]
    fn test_room_card_anywhere_anytime_relay_drop_in_and_disconnect_sync() {
        use crate::lobby::{ACT_CREATE_ROOM, ACT_JOIN_CODE, ACT_START_MATCH, ACT_TOGGLE_READY};
        use crate::net::RelayHandle;
        use funtime_common::SaveData;

        let relay = RelayHandle::start_background("127.0.0.1:0").expect("start relay");
        let relay_url = format!("ws://127.0.0.1:{}", relay.port);

        let click_action = |sess: &mut GameSession, act: UiAction| {
            let _ = sess.render_frame();
            let b = sess
                .buttons
                .iter()
                .find(|btn| btn.action == act)
                .expect("expected room button present")
                .clone();
            assert!(sess.click_virtual(b.x as f32 + 2.0, b.y as f32 + 2.0));
        };

        let mut host = GameSession::from_save(
            3001,
            SaveData {
                relay_url: Some(relay_url.clone()),
                ..Default::default()
            },
            false,
        );
        host.skip_boot();
        host.open_coop_rooms();
        click_action(&mut host, UiAction::RoomUiAction(ACT_CREATE_ROOM));

        for _ in 0..40 {
            let _ = host.step_simulation(STEP);
            if host
                .room_lobby()
                .and_then(|l| l.active_room())
                .is_some_and(|r| r.code != "...")
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        let code = host
            .room_lobby()
            .and_then(|l| l.active_room())
            .expect("host active room")
            .code
            .clone();
        assert_ne!(code, "...");

        // Player 2 joins with ONLY the 4-letter Room Code!
        let mut p2 = GameSession::from_save(
            3002,
            SaveData {
                relay_url: Some(relay_url.clone()),
                ..Default::default()
            },
            false,
        );
        p2.skip_boot();
        p2.open_coop_rooms();
        if let Some(lobby) = p2.room_lobby_mut() {
            lobby.player_name = "NOVA".into();
            lobby.join_code = code.clone();
        }
        click_action(&mut p2, UiAction::RoomUiAction(ACT_JOIN_CODE));

        for _ in 0..120 {
            let _ = host.step_simulation(STEP);
            let _ = p2.step_simulation(STEP);
            if host
                .room_lobby()
                .and_then(|l| l.active_room())
                .is_some_and(|r| r.player_count() == 2)
                && p2
                    .room_lobby()
                    .and_then(|l| l.active_room())
                    .is_some_and(|r| r.player_count() == 2 && r.code != "...")
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }

        click_action(&mut host, UiAction::RoomUiAction(ACT_TOGGLE_READY));
        click_action(&mut p2, UiAction::RoomUiAction(ACT_TOGGLE_READY));
        for _ in 0..40 {
            let _ = host.step_simulation(STEP);
            let _ = p2.step_simulation(STEP);
            if host
                .room_lobby()
                .and_then(|l| l.active_room())
                .is_some_and(|r| r.can_start())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }

        click_action(&mut host, UiAction::RoomUiAction(ACT_START_MATCH));
        for _ in 0..40 {
            let _ = host.step_simulation(STEP);
            let _ = p2.step_simulation(STEP);
            if host.is_playing() && p2.is_playing() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        assert!(host.is_playing() && p2.is_playing());

        // Player 3 joins ANYTIME mid-match using ONLY the 4-letter Room Code!
        let mut p3 = GameSession::from_save(
            3003,
            SaveData {
                relay_url: Some(relay_url),
                ..Default::default()
            },
            false,
        );
        p3.skip_boot();
        p3.open_coop_rooms();
        if let Some(lobby) = p3.room_lobby_mut() {
            lobby.player_name = "ORION".into();
            lobby.join_code = code;
        }
        click_action(&mut p3, UiAction::RoomUiAction(ACT_JOIN_CODE));
        for _ in 0..120 {
            let _ = host.step_simulation(STEP);
            let _ = p2.step_simulation(STEP);
            let _ = p3.step_simulation(STEP);
            if p3.is_playing() && host.coop_player_count() == 3 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        assert!(p3.is_playing(), "Late joiner entered active co-op match seamlessly");
        assert_eq!(host.coop_player_count(), 3, "Host spawned drop-in player live");

        // Player 2 leaves mid-match -> Host cleanly removes disconnected ghost from field
        assert!(p2.on_hotkey(Hotkey::EjectDisc));
        for _ in 0..40 {
            let _ = host.step_simulation(STEP);
            let _ = p3.step_simulation(STEP);
            if host.coop_player_count() == 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        assert_eq!(host.coop_player_count(), 2);
    }
}
