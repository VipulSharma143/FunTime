use funtime_common::{
    sanitize_player_name, sanitize_room_code, ClientNetMsg, RoomCardInfo, ServerNetMsg,
    MAX_PLAYER_NAME_LEN,
};

use super::{
    ActiveRoomState, CoopNetLink, MatchLaunchPayload, NetMode, RoomLobbyOutcome, RoomLobbyUi,
    TextFieldFocus, ACT_AVATAR_NEXT, ACT_AVATAR_PREV, ACT_BACK, ACT_CARD_BASE, ACT_CHAR_BASE,
    ACT_CREATE_ROOM, ACT_FOCUS_CODE, ACT_FOCUS_NAME, ACT_FOCUS_SERVER, ACT_JOIN_CODE, ACT_KEY_BACK,
    ACT_KEY_DONE, ACT_SCAN, ACT_START_MATCH, ACT_TOGGLE_KEYPAD, ACT_TOGGLE_MODE, ACT_TOGGLE_READY,
    KEYPAD_CHARS,
};
use crate::net::PlatformWsClient;
#[cfg(not(target_arch = "wasm32"))]
use crate::net::{scan_rooms_async, DirectHostHandle, HostInbound};

impl RoomLobbyUi {
    pub fn push_char(&mut self, ch: char) {
        let Some(field) = self.focus else {
            return;
        };
        if ch.is_control() {
            return;
        }
        match field {
            TextFieldFocus::Name => {
                if self.player_name.len() < MAX_PLAYER_NAME_LEN
                    && (ch.is_ascii_alphanumeric() || ch == ' ' || ch == '_' || ch == '-')
                {
                    self.player_name.push(ch.to_ascii_uppercase());
                    self.sync_live_profile();
                }
            }
            TextFieldFocus::RoomCode => {
                if self.join_code.len() < 6 && ch.is_ascii_alphanumeric() {
                    self.join_code.push(ch.to_ascii_uppercase());
                }
            }
            TextFieldFocus::ServerAddr => {
                if self.server_addr.len() < 42 && ch.is_ascii_graphic() {
                    self.server_addr.push(ch);
                }
            }
        }
    }

    pub fn backspace(&mut self) {
        let Some(field) = self.focus else {
            return;
        };
        match field {
            TextFieldFocus::Name => {
                self.player_name.pop();
                self.sync_live_profile();
            }
            TextFieldFocus::RoomCode => {
                self.join_code.pop();
            }
            TextFieldFocus::ServerAddr => {
                self.server_addr.pop();
            }
        }
    }

    fn sync_live_profile(&mut self) {
        let name = sanitize_player_name(&self.player_name, self.local_slot().unwrap_or(0));
        let av = self.avatar;
        if let Some(act) = &mut self.active {
            let _ = act.link.send_lobby_or_input(ClientNetMsg::UpdateProfile {
                name,
                avatar: av,
            });
        }
    }

    pub fn trigger_scan(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.scan_rx = Some(scan_rooms_async(Some(self.server_addr.clone())));
            self.status = "SCANNING LAN / LOCALHOST ROOM CARDS...".into();
            self.is_error = false;
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.net_mode == NetMode::RelayServer {
                if let Ok(mut client) = PlatformWsClient::connect(&self.server_addr, self.seed) {
                    let _ = client.send_client(&ClientNetMsg::ListRooms);
                    self.status = "CLICK CREATE ROOM OR JOIN BY CODE VIA RELAY".into();
                    self.is_error = false;
                }
            }
        }
    }

    pub fn create_room(&mut self) {
        let name = sanitize_player_name(&self.player_name, 0);
        self.player_name = name.clone();
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1337);

        #[cfg(not(target_arch = "wasm32"))]
        if self.net_mode == NetMode::LanDirect {
            match DirectHostHandle::start("pixel-raid".into(), name, self.avatar, self.seed) {
                Ok((handle, room)) => {
                    self.join_code = room.code.clone();
                    self.status = format!("ROOM {} READY — SHARE {}", room.code, room.endpoint);
                    self.is_error = false;
                    self.focus = None;
                    self.active = Some(ActiveRoomState {
                        link: CoopNetLink::DirectHost(handle),
                        room,
                        local_slot: 0,
                    });
                }
                Err(e) => {
                    self.status = e;
                    self.is_error = true;
                }
            }
            return;
        }

        match PlatformWsClient::connect(&self.server_addr, self.seed) {
            Ok(mut client) => {
                let req = ClientNetMsg::CreateRelayRoom {
                    game_id: "pixel-raid".into(),
                    name: name.clone(),
                    avatar: self.avatar,
                };
                if let Err(e) = client.send_client(&req) {
                    self.status = e;
                    self.is_error = true;
                    return;
                }
                let placeholder = RoomCardInfo {
                    code: "...".into(),
                    game_id: "pixel-raid".into(),
                    host_name: name.clone(),
                    endpoint: self.server_addr.clone(),
                    max_players: 4,
                    in_game: false,
                    players: vec![funtime_common::RoomPlayerMeta {
                        slot: 0,
                        name,
                        avatar: self.avatar,
                        ready: false,
                        is_host: true,
                        connected: true,
                    }],
                };
                self.focus = None;
                self.status = "CREATING RELAY ROOM...".into();
                self.is_error = false;
                self.active = Some(ActiveRoomState {
                    link: CoopNetLink::WsClient {
                        client,
                        is_relay_host: true,
                        room_code: String::new(),
                    },
                    room: placeholder,
                    local_slot: 0,
                });
            }
            Err(e) => {
                self.status = e;
                self.is_error = true;
            }
        }
    }

    pub fn join_room(&mut self, endpoint: &str, code_raw: &str) {
        let clean_code = sanitize_room_code(code_raw);
        let name = sanitize_player_name(&self.player_name, 1);
        self.player_name = name.clone();
        self.join_code = clean_code.clone();

        let target_url = if endpoint.trim().is_empty() {
            self.server_addr.trim().to_string()
        } else {
            endpoint.trim().to_string()
        };

        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(7);
        match PlatformWsClient::connect(&target_url, self.seed) {
            Ok(mut client) => {
                let req = ClientNetMsg::JoinRoom {
                    code: clean_code.clone(),
                    name,
                    avatar: self.avatar,
                };
                if let Err(e) = client.send_client(&req) {
                    self.status = e;
                    self.is_error = true;
                    return;
                }
                let placeholder = RoomCardInfo {
                    code: if clean_code.is_empty() { "WAIT".into() } else { clean_code },
                    game_id: "pixel-raid".into(),
                    host_name: "...".into(),
                    endpoint: target_url.clone(),
                    max_players: 4,
                    in_game: false,
                    players: vec![],
                };
                self.server_addr = target_url;
                self.focus = None;
                self.status = "JOINING ROOM...".into();
                self.is_error = false;
                self.active = Some(ActiveRoomState {
                    link: CoopNetLink::WsClient {
                        client,
                        is_relay_host: false,
                        room_code: String::new(),
                    },
                    room: placeholder,
                    local_slot: 1,
                });
            }
            Err(e) => {
                self.status = e;
                self.is_error = true;
            }
        }
    }

    pub fn leave_room(&mut self) {
        if let Some(mut act) = self.active.take() {
            let _ = act.link.send_lobby_or_input(ClientNetMsg::LeaveRoom);
        }
        self.status = "LEFT ROOM (NOTHING SAVED)".into();
        self.is_error = false;
        self.trigger_scan();
    }

    pub fn toggle_ready(&mut self) {
        let Some(act) = &mut self.active else {
            return;
        };
        let cur_ready = act
            .room
            .players
            .iter()
            .find(|p| p.slot == act.local_slot)
            .is_some_and(|p| p.ready);
        let _ = act.link.send_lobby_or_input(ClientNetMsg::SetReady { ready: !cur_ready });
    }

    pub fn try_start_match(&mut self) {
        let Some(act) = &mut self.active else {
            return;
        };
        if act.local_slot != 0 {
            self.status = "ONLY HOST CAN START MATCH".into();
            self.is_error = true;
            return;
        }
        if !act.room.can_start() {
            self.status = act.room.start_block_reason().to_string();
            self.is_error = true;
            return;
        }
        let _ = act.link.send_lobby_or_input(ClientNetMsg::StartMatch);
    }

    pub fn step(&mut self, dt: f32) -> RoomLobbyOutcome {
        self.time += dt;

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref rx) = self.scan_rx {
            if let Ok(list) = rx.try_recv() {
                self.discovered = list;
                if self.discovered.is_empty() && !self.in_room() && !self.is_error {
                    self.status = "NO ACTIVE ROOM CARDS FOUND — CREATE ONE OR ENTER IP+CODE".into();
                } else if !self.discovered.is_empty() && !self.in_room() {
                    self.status = format!("FOUND {} ACTIVE ROOM CARD(S)", self.discovered.len());
                }
                self.scan_rx = None;
            }
        }

        let mut launched: Option<(RoomCardInfo, u32)> = None;
        let mut disconnect_reason: Option<String> = None;

        if let Some(act) = &mut self.active {
            let mut events: Vec<ServerNetMsg> = Vec::new();
            match &mut act.link {
                #[cfg(not(target_arch = "wasm32"))]
                CoopNetLink::DirectHost(host) => {
                    for ev in host.drain_inbound() {
                        if let HostInbound::ServerEvent(msg) = ev {
                            events.push(msg);
                        }
                    }
                }
                CoopNetLink::WsClient { client, .. } => match client.poll() {
                    Ok(msgs) => events.extend(msgs),
                    Err(e) => disconnect_reason = Some(e),
                },
            }

            for ev in events {
                match ev {
                    ServerNetMsg::Welcome { your_slot, room } => {
                        act.local_slot = your_slot;
                        act.room = room.clone();
                        act.link.set_room_code(&room.code);
                        self.join_code = room.code.clone();
                        self.status = format!("JOINED ROOM {} AS SLOT P{}", room.code, your_slot + 1);
                        self.is_error = false;
                    }
                    ServerNetMsg::RoomUpdate { room } => {
                        act.room = room;
                    }
                    ServerNetMsg::MatchStarted { room, seed } => {
                        act.room = room.clone();
                        launched = Some((room, seed));
                        break;
                    }
                    ServerNetMsg::Notice { text } => {
                        self.status = text;
                        self.is_error = true;
                        if act.room.players.is_empty() && act.local_slot != 0 {
                            disconnect_reason = Some(self.status.clone());
                        }
                    }
                    ServerNetMsg::RoomClosed { reason } => {
                        disconnect_reason = Some(reason);
                        break;
                    }
                    ServerNetMsg::RoomList { rooms } => {
                        self.discovered = rooms;
                    }
                    _ => {}
                }
            }
        }

        if let Some((room, seed)) = launched {
            let act = self.active.take().unwrap();
            return RoomLobbyOutcome::LaunchMatch(MatchLaunchPayload {
                link: act.link,
                room,
                local_slot: act.local_slot,
                seed,
                profile_name: sanitize_player_name(&self.player_name, act.local_slot),
                profile_avatar: self.avatar,
                server_addr: self.server_addr.clone(),
            });
        }

        if let Some(reason) = disconnect_reason {
            self.active = None;
            self.status = reason;
            self.is_error = true;
        }

        RoomLobbyOutcome::None
    }

    pub fn handle_action(&mut self, action: u8) -> RoomLobbyOutcome {
        match action {
            ACT_BACK => {
                if self.in_room() {
                    self.leave_room();
                    return RoomLobbyOutcome::None;
                }
                return RoomLobbyOutcome::CloseToDeck;
            }
            ACT_AVATAR_PREV => {
                self.avatar = self.avatar.prev();
                self.sync_live_profile();
            }
            ACT_AVATAR_NEXT => {
                self.avatar = self.avatar.next();
                self.sync_live_profile();
            }
            ACT_FOCUS_NAME => self.focus = Some(TextFieldFocus::Name),
            ACT_FOCUS_CODE => self.focus = Some(TextFieldFocus::RoomCode),
            ACT_FOCUS_SERVER => self.focus = Some(TextFieldFocus::ServerAddr),
            ACT_TOGGLE_MODE => {
                if !cfg!(target_arch = "wasm32") {
                    self.net_mode = match self.net_mode {
                        NetMode::LanDirect => NetMode::RelayServer,
                        NetMode::RelayServer => NetMode::LanDirect,
                    };
                    self.trigger_scan();
                }
            }
            ACT_CREATE_ROOM => self.create_room(),
            ACT_JOIN_CODE => {
                let ep = self
                    .discovered
                    .iter()
                    .find(|r| r.code == sanitize_room_code(&self.join_code))
                    .map(|r| r.endpoint.clone())
                    .unwrap_or_else(|| self.server_addr.clone());
                let code = self.join_code.clone();
                self.join_room(&ep, &code);
            }
            ACT_SCAN => self.trigger_scan(),
            ACT_TOGGLE_READY => self.toggle_ready(),
            ACT_START_MATCH => self.try_start_match(),
            ACT_TOGGLE_KEYPAD => self.show_keypad = !self.show_keypad,
            ACT_KEY_BACK => self.backspace(),
            ACT_KEY_DONE => self.focus = None,
            a if (ACT_CARD_BASE..ACT_CARD_BASE + 4).contains(&a) => {
                let idx = (a - ACT_CARD_BASE) as usize;
                if let Some(card) = self.discovered.get(idx).cloned() {
                    self.join_room(&card.endpoint, &card.code);
                }
            }
            a if (ACT_CHAR_BASE..ACT_CHAR_BASE + KEYPAD_CHARS.len() as u8).contains(&a) => {
                let idx = (a - ACT_CHAR_BASE) as usize;
                if let Some(&ch) = KEYPAD_CHARS.get(idx) {
                    if self.focus.is_none() {
                        self.focus = Some(TextFieldFocus::Name);
                    }
                    self.push_char(ch);
                }
            }
            _ => {}
        }
        RoomLobbyOutcome::None
    }
}
