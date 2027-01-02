use crate::lobby::{CoopNetLink, MatchLaunchPayload, RoomLobbyUi};
use crate::net::PlatformWsClient;
use crate::system::BootScreen;
use funtime_common::{
    ArcadeGame, AudioEvent, ClientNetMsg, Hotkey, InputState, Mode, NavKey, PlayerAvatar,
    RoomCardInfo, SaveData, ServerNetMsg, StepOutcome, UiAction, STEP,
};
use sector_raid::{PixelRaidCartridge, SectorRaidNetState};

use super::{GameSession, SessionMode};

pub struct CoopMatchSession {
    pub cart: PixelRaidCartridge,
    pub link: CoopNetLink,
    pub room: RoomCardInfo,
    pub local_slot: u8,
    pub profile_name: String,
    pub profile_avatar: PlayerAvatar,
    pub relay_url: Option<String>,
    pub(super) peer_inputs: [InputState; 4],
    pub(super) peer_jumps: [bool; 4],
    pub(super) peer_cycles: [bool; 4],
    pub(super) local_jump_edge: bool,
    pub(super) local_cycle_edge: bool,
    pub(super) last_sent_input: InputState,
    pub(super) input_keepalive: f32,
    pub(super) pending_net_audio: Vec<AudioEvent>,
    pub(super) broadcast_tick_counter: u8,
    pub(super) input_seq: u32,
    pub(super) reconnecting: bool,
    pub(super) reconnect_t: f32,
    pub(super) reconnect_attempts: u8,
}

impl CoopMatchSession {
    pub(super) fn from_launch(payload: MatchLaunchPayload, save: &SaveData) -> Self {
        let ephem_save = SaveData {
            hi: 0,
            muted: save.muted,
            gfx: save.gfx.clone(),
            last_disc: 0,
            controls: Default::default(),
            relay_url: None,
        };
        let mut cart = PixelRaidCartridge::new(payload.seed as u64, &ephem_save);
        cart.game
            .start_coop_match(payload.seed, &payload.room.players, payload.local_slot);
        let init_audio = cart.game.take_audio_events();
        Self {
            cart,
            link: payload.link,
            room: payload.room,
            local_slot: payload.local_slot,
            profile_name: payload.profile_name,
            profile_avatar: payload.profile_avatar,
            relay_url: payload.relay_url,
            peer_inputs: [InputState::default(); 4],
            peer_jumps: [false; 4],
            peer_cycles: [false; 4],
            local_jump_edge: false,
            local_cycle_edge: false,
            last_sent_input: InputState::default(),
            input_keepalive: 0.0,
            pending_net_audio: init_audio,
            broadcast_tick_counter: 0,
            input_seq: 0,
            reconnecting: false,
            reconnect_t: 0.0,
            reconnect_attempts: 0,
        }
    }

    #[inline]
    fn broadcast_snapshot(&mut self) {
        let net = self.cart.game.export_net_state(false);
        if let Ok(json) = serde_json::to_string(&net) {
            self.link.broadcast_game_state(json);
        }
    }

    fn apply_roster_update(&mut self, room: RoomCardInfo) {
        self.room = room.clone();
        if self.local_slot == 0 {
            for slot in 1..4usize {
                let connected = room
                    .players
                    .iter()
                    .any(|p| p.slot as usize == slot && p.connected);
                if !connected {
                    self.peer_inputs[slot] = InputState::default();
                    self.peer_jumps[slot] = false;
                    self.peer_cycles[slot] = false;
                }
            }
            self.cart.game.sync_coop_roster(&room.players);
            self.broadcast_snapshot();
        }
    }
}

impl GameSession {
    pub(super) fn handle_coop_hotkey(&mut self, key: Hotkey) -> bool {
        let SessionMode::CoopMatch(coop) = &mut self.mode else {
            return false;
        };
        let mut out = StepOutcome::default();
        let handled = match key {
            Hotkey::EjectDisc => {
                self.return_coop_to_lobby_or_exit();
                return true;
            }
            Hotkey::CycleWeapon => {
                coop.local_cycle_edge = true;
                true
            }
            Hotkey::ToggleMute | Hotkey::ToggleGfx => coop.cart.on_hotkey(key, &mut out),
            Hotkey::BackOrPause | Hotkey::Restart => {
                if coop.local_slot == 0 || coop.cart.gfx_open() {
                    let h = coop.cart.on_hotkey(key, &mut out);
                    if h && coop.local_slot == 0 {
                        coop.broadcast_snapshot();
                    }
                    h
                } else if key == Hotkey::BackOrPause {
                    coop.cart.on_hotkey(Hotkey::ToggleGfx, &mut out)
                } else {
                    false
                }
            }
        };
        out.updated_hi = None;
        self.apply_outcome(out);
        handled
    }

    pub(super) fn handle_coop_nav(&mut self, nav: NavKey) -> bool {
        let SessionMode::CoopMatch(coop) = &mut self.mode else {
            return false;
        };
        let mut out = StepOutcome::default();
        let handled = if coop.local_slot == 0 || coop.cart.gfx_open() {
            let h = coop.cart.on_nav(nav, &mut out);
            if h && coop.local_slot == 0 {
                coop.broadcast_snapshot();
            }
            h
        } else {
            false
        };
        out.updated_hi = None;
        self.apply_outcome(out);
        handled
    }

    pub(super) fn handle_coop_action(&mut self, action: UiAction) -> bool {
        if action == UiAction::OpenControls {
            self.open_controls();
            return true;
        }
        if action == UiAction::EjectDisc {
            self.return_coop_to_lobby_or_exit();
            return true;
        }
        let SessionMode::CoopMatch(coop) = &mut self.mode else {
            return false;
        };
        if action == UiAction::CycleWeapon {
            coop.local_cycle_edge = true;
            return true;
        }
        let mut out = StepOutcome::default();
        let allowed_for_client = matches!(
            action,
            UiAction::ToggleMute
                | UiAction::OpenGfx
                | UiAction::CloseGfx
                | UiAction::Preset(_)
                | UiAction::CycleGfxRow(_)
        );
        let handled = if coop.local_slot == 0 || allowed_for_client {
            let h = coop.cart.on_ui_action(action, &mut out);
            if h && coop.local_slot == 0 {
                coop.broadcast_snapshot();
            }
            h
        } else {
            false
        };
        out.updated_hi = None;
        self.apply_outcome(out);
        handled
    }

    pub(super) fn return_coop_to_lobby_or_exit(&mut self) {
        let old = std::mem::replace(&mut self.mode, SessionMode::Boot(BootScreen::new()));
        let SessionMode::CoopMatch(mut coop) = old else {
            self.mode = old;
            return;
        };
        if coop.local_slot == 0 {
            let _ = coop.link.send_lobby_or_input(ClientNetMsg::ReturnToLobby);
            coop.room.in_game = false;
            for p in &mut coop.room.players {
                p.ready = false;
            }
            self.audio_queue.push(AudioEvent::StopMusic);
            self.mode = SessionMode::RoomLobby(Box::new(RoomLobbyUi::resume_from_match(
                coop.link,
                coop.room,
                0,
                coop.profile_name,
                coop.profile_avatar,
                coop.relay_url,
                self.seed,
                self.show_touch,
            )));
            return;
        }
        let _ = coop.link.send_lobby_or_input(ClientNetMsg::LeaveRoom);
        self.open_coop_rooms();
    }

    pub(super) fn step_coop_match(&mut self, dt: f32) -> Option<(RoomCardInfo, bool)> {
        let mut exit_to_lobby: Option<(RoomCardInfo, bool)> = None;
        let SessionMode::CoopMatch(coop) = &mut self.mode else {
            return None;
        };
        coop.cart.set_perf_tier(&self.perf);
        let is_host = coop.local_slot == 0;

        let mut lost_link = false;
        let mut roster_updates: Vec<RoomCardInfo> = Vec::new();

        match &mut coop.link {
            #[cfg(not(target_arch = "wasm32"))]
            CoopNetLink::DirectHost(host) => {
                for ev in host.drain_inbound() {
                    match ev {
                        crate::net::HostInbound::PeerInput {
                            slot,
                            input,
                            jump_pressed,
                            cycle_weapon,
                        } => {
                            let s = slot as usize;
                            if s > 0 && s < 4 {
                                coop.peer_inputs[s] = input;
                                coop.peer_jumps[s] |= jump_pressed;
                                coop.peer_cycles[s] |= cycle_weapon;
                            }
                        }
                        crate::net::HostInbound::ServerEvent(srv) => match srv {
                            ServerNetMsg::RoomUpdate { room } => roster_updates.push(room),
                            ServerNetMsg::BackToLobby { room } => exit_to_lobby = Some((room, true)),
                            ServerNetMsg::RoomClosed { .. } => {
                                exit_to_lobby = Some((coop.room.clone(), false));
                            }
                            _ => {}
                        },
                    }
                }
            }
            CoopNetLink::WsClient {
                client,
                is_relay_host,
                room_code,
                endpoint,
            } => {
                if coop.reconnecting {
                    coop.reconnect_t -= dt;
                    if coop.reconnect_t <= 0.0 {
                        if coop.reconnect_attempts >= 4 {
                            exit_to_lobby = Some((coop.room.clone(), false));
                        } else {
                            coop.reconnect_attempts += 1;
                            coop.reconnect_t = 1.25;
                            let target_ep = endpoint.clone();
                            let code = if room_code.is_empty() {
                                coop.room.code.clone()
                            } else {
                                room_code.clone()
                            };
                            if !*is_relay_host {
                                if let Ok(mut nc) = PlatformWsClient::connect(
                                    &target_ep,
                                    self.seed.wrapping_add(coop.reconnect_attempts as u64),
                                ) {
                                    if nc
                                        .send_client(&ClientNetMsg::JoinRoom {
                                            code,
                                            name: coop.profile_name.clone(),
                                            avatar: coop.profile_avatar,
                                        })
                                        .is_ok()
                                    {
                                        *client = nc;
                                        coop.reconnecting = false;
                                        coop.reconnect_attempts = 0;
                                    }
                                }
                            } else {
                                exit_to_lobby = Some((coop.room.clone(), false));
                            }
                        }
                    }
                } else {
                    match client.poll() {
                        Ok(msgs) => {
                            for m in msgs {
                                match m {
                                    ServerNetMsg::Welcome { your_slot, room } => {
                                        coop.local_slot = your_slot;
                                        coop.room = room;
                                    }
                                    ServerNetMsg::GameStateJson { json } if !is_host => {
                                        if let Ok(net) = serde_json::from_str::<SectorRaidNetState>(&json) {
                                            let evs = coop.cart.game.apply_net_state(net, coop.local_slot);
                                            self.audio_queue.extend(evs);
                                        }
                                    }
                                    ServerNetMsg::RelayPeerMsg { from_slot, inner } if is_host => {
                                        if let ClientNetMsg::PlayerInput {
                                            input,
                                            jump_pressed,
                                            cycle_weapon,
                                            ..
                                        } = inner
                                        {
                                            let s = from_slot as usize;
                                            if s > 0 && s < 4 {
                                                coop.peer_inputs[s] = input;
                                                coop.peer_jumps[s] |= jump_pressed;
                                                coop.peer_cycles[s] |= cycle_weapon;
                                            }
                                        }
                                    }
                                    ServerNetMsg::RoomUpdate { room } => roster_updates.push(room),
                                    ServerNetMsg::BackToLobby { room } => exit_to_lobby = Some((room, true)),
                                    ServerNetMsg::RoomClosed { .. } => {
                                        exit_to_lobby = Some((coop.room.clone(), false));
                                    }
                                    _ => {}
                                }
                            }
                        }
                        Err(_) => {
                            lost_link = true;
                        }
                    }
                }
            }
        }

        if lost_link && exit_to_lobby.is_none() {
            if is_host {
                exit_to_lobby = Some((coop.room.clone(), false));
            } else {
                coop.reconnecting = true;
                coop.reconnect_t = 0.35;
                coop.reconnect_attempts = 0;
            }
        }

        for room in roster_updates {
            coop.apply_roster_update(room);
        }

        if !is_host {
            self.acc += dt;
            while self.acc >= STEP {
                coop.cart.game.step_client_interpolation(STEP);
                self.acc -= STEP;
            }
            if !coop.reconnecting {
                coop.input_keepalive += dt;
                if self.input != coop.last_sent_input
                    || coop.local_jump_edge
                    || coop.local_cycle_edge
                    || coop.input_keepalive >= 0.05
                {
                    coop.input_seq = coop.input_seq.wrapping_add(1);
                    let _ = coop.link.send_lobby_or_input(ClientNetMsg::PlayerInput {
                        seq: coop.input_seq,
                        input: self.input,
                        jump_pressed: coop.local_jump_edge,
                        cycle_weapon: coop.local_cycle_edge,
                    });
                    coop.last_sent_input = self.input;
                    coop.local_jump_edge = false;
                    coop.local_cycle_edge = false;
                    coop.input_keepalive = 0.0;
                }
            }
        } else if coop.cart.is_playing() || !matches!(coop.cart.game.mode, Mode::Paused) {
            self.acc += dt;
            let mut guard = 0;
            let prev_mode = coop.cart.game.mode;
            let prev_stage = coop.cart.game.stage;
            while self.acc >= STEP && guard < 5 {
                coop.peer_inputs[0] = self.input;
                coop.peer_jumps[0] |= coop.local_jump_edge;
                coop.peer_cycles[0] |= coop.local_cycle_edge;
                coop.local_jump_edge = false;
                coop.local_cycle_edge = false;

                coop.cart.game.tick_coop(
                    STEP,
                    &coop.peer_inputs,
                    &coop.peer_jumps,
                    &coop.peer_cycles,
                );
                coop.peer_jumps = [false; 4];
                coop.peer_cycles = [false; 4];

                let ev = coop.cart.game.take_audio_events();
                self.audio_queue.extend(ev.iter().copied());
                coop.pending_net_audio.extend(ev);
                self.acc -= STEP;
                guard += 1;
            }
            if guard >= 5 {
                self.acc = 0.0;
            }

            // 20 Hz steady broadcast (+ immediate flush on audio/mode/stage changes) keeps low-end mobile/WASM smooth.
            coop.broadcast_tick_counter = coop.broadcast_tick_counter.saturating_add(1);
            let urgent = !coop.pending_net_audio.is_empty()
                || coop.cart.game.mode != prev_mode
                || coop.cart.game.stage != prev_stage;
            if coop.room.player_count() > 1 && (urgent || coop.broadcast_tick_counter >= 3) {
                coop.broadcast_tick_counter = 0;
                let mut net = coop.cart.game.export_net_state(false);
                net.audio_events = std::mem::take(&mut coop.pending_net_audio);
                if let Ok(json) = serde_json::to_string(&net) {
                    coop.link.broadcast_game_state(json);
                }
            } else if coop.room.player_count() <= 1 {
                coop.pending_net_audio.clear();
            }
        }

        exit_to_lobby
    }

    pub(super) fn finalize_coop_exit(&mut self, room: RoomCardInfo, stay_in_room: bool) {
        let old = std::mem::replace(&mut self.mode, SessionMode::Boot(BootScreen::new()));
        if let SessionMode::CoopMatch(coop) = old {
            self.audio_queue.push(AudioEvent::StopMusic);
            if stay_in_room {
                self.mode = SessionMode::RoomLobby(Box::new(RoomLobbyUi::resume_from_match(
                    coop.link,
                    room,
                    coop.local_slot,
                    coop.profile_name,
                    coop.profile_avatar,
                    coop.relay_url,
                    self.seed,
                    self.show_touch,
                )));
            } else {
                self.open_coop_rooms();
                if let Some(lobby) = self.room_lobby_mut() {
                    lobby.status = "ROOM CONNECTION LOST — ENTER CODE TO REJOIN".into();
                    lobby.is_error = true;
                }
            }
        }
    }
}
