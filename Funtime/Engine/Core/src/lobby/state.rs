use funtime_common::{
    sanitize_player_name, sanitize_room_code, ClientNetMsg, RoomCardInfo, ServerNetMsg,
    MAX_PLAYER_NAME_LEN,
};

use super::{
    ActiveRoomState, CoopNetLink, MatchLaunchPayload, RoomLobbyOutcome, RoomLobbyUi,
    TextFieldFocus, ACT_AVATAR_NEXT, ACT_AVATAR_PREV, ACT_BACK, ACT_CARD_BASE, ACT_CHAR_BASE,
    ACT_CLEAR_RELAY, ACT_COPY_CARD, ACT_CREATE_ROOM, ACT_FOCUS_CODE, ACT_FOCUS_NAME,
    ACT_FOCUS_RELAY, ACT_JOIN_CODE, ACT_KEY_BACK, ACT_KEY_DONE, ACT_PASTE_CODE, ACT_SCAN,
    ACT_START_MATCH, ACT_TOGGLE_KEYPAD, ACT_TOGGLE_READY, KEYPAD_CHARS,
};
use crate::net::{
    format_room_card_share, parse_room_target, PlatformWsClient, RoomJoinTarget,
};
#[cfg(not(target_arch = "wasm32"))]
use crate::net::{scan_rooms_async, scan_rooms_sync_for_code, DirectHostHandle, HostInbound};

const MAX_CODE_INPUT_LEN: usize = 64;
const MAX_RELAY_INPUT_LEN: usize = 96;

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
                if self.join_code.len() < MAX_CODE_INPUT_LEN && is_endpoint_char(ch) {
                    let pushed = if ch.is_ascii_alphabetic()
                        && !self.join_code.contains("://")
                        && !self.join_code.contains('.')
                        && !self.join_code.contains('@')
                    {
                        ch.to_ascii_uppercase()
                    } else {
                        ch
                    };
                    self.join_code.push(pushed);
                }
            }
            TextFieldFocus::RelayUrl => {
                if self.relay_input.len() < MAX_RELAY_INPUT_LEN && is_endpoint_char(ch) {
                    self.relay_input.push(ch);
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
            TextFieldFocus::RelayUrl => {
                self.relay_input.pop();
            }
        }
    }

    pub fn apply_pasted_text(&mut self, raw: &str) {
        let clean: String = raw
            .trim()
            .chars()
            .filter(|&c| !c.is_control() && (self.focus == Some(TextFieldFocus::Name) || is_endpoint_char(c)))
            .collect();
        if clean.is_empty() {
            return;
        }
        match self.focus {
            Some(TextFieldFocus::Name) => {
                self.player_name = sanitize_player_name(&clean, 0);
                self.sync_live_profile();
            }
            Some(TextFieldFocus::RelayUrl) => {
                self.relay_input = clean.chars().take(MAX_RELAY_INPUT_LEN).collect();
                self.apply_relay_input();
            }
            Some(TextFieldFocus::RoomCode) | None => {
                self.join_code = clean.chars().take(MAX_CODE_INPUT_LEN).collect();
                self.status = "PASTED ROOM CARD — CLICK JOIN ▶".into();
                self.is_error = false;
            }
        }
    }

    pub fn take_clipboard_copy(&mut self) -> Option<String> {
        self.pending_clipboard_copy.take()
    }

    pub fn take_clipboard_paste_request(&mut self) -> bool {
        let v = self.pending_clipboard_paste;
        self.pending_clipboard_paste = false;
        v
    }

    pub fn take_relay_save(&mut self) -> Option<Option<String>> {
        self.pending_relay_save.take()
    }

    fn sync_live_profile(&mut self) {
        let name = sanitize_player_name(&self.player_name, self.local_slot().unwrap_or(0));
        let av = self.avatar;
        if let Some(act) = &mut self.active {
            if act.room.code == "..." {
                return;
            }
            let _ = act.link.send_lobby_or_input(ClientNetMsg::UpdateProfile {
                name,
                avatar: av,
            });
        }
    }

    pub fn trigger_scan(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.scan_rx = Some(scan_rooms_async(self.relay_url.clone()));
            self.status = "SEARCHING OPEN ROOMS (LAN + RELAY)...".into();
            self.is_error = false;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.scan_client = None;
            if let Some(url) = &self.relay_url {
                match PlatformWsClient::connect(url, self.seed) {
                    Ok(mut client) => {
                        let _ = client.send_client(&ClientNetMsg::ListRooms);
                        self.scan_client = Some(client);
                        self.status = "CHECKING ONLINE RELAY ROOMS...".into();
                        self.is_error = false;
                    }
                    Err(_) => {
                        self.status = "COULD NOT REACH RELAY — CHECK RELAY URL".into();
                        self.is_error = true;
                    }
                }
            } else {
                self.status = "SET RELAY URL OR PASTE A FRIEND'S ROOM CARD".into();
                self.is_error = false;
            }
        }
    }

    /// Creates a co-op room automatically via online Relay (if configured & reachable) or seamless Direct Internet (UPnP) + LAN host.
    pub fn create_room(&mut self) {
        let name = sanitize_player_name(&self.player_name, 0);
        self.player_name = name.clone();
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1337);

        if let Some(url) = self.relay_url.clone() {
            if let Ok(mut client) = PlatformWsClient::connect(&url, self.seed) {
                let req = ClientNetMsg::CreateRelayRoom {
                    game_id: "pixel-raid".into(),
                    name: name.clone(),
                    avatar: self.avatar,
                };
                if client.send_client(&req).is_ok() {
                    let placeholder = RoomCardInfo {
                        code: "...".into(),
                        game_id: "pixel-raid".into(),
                        host_name: name,
                        endpoint: url.clone(),
                        public_endpoint: None,
                        max_players: 4,
                        in_game: false,
                        players: vec![funtime_common::RoomPlayerMeta {
                            slot: 0,
                            name: self.player_name.clone(),
                            avatar: self.avatar,
                            ready: false,
                            is_host: true,
                            connected: true,
                        }],
                    };
                    self.focus = None;
                    self.status = "CREATING ONLINE ROOM...".into();
                    self.is_error = false;
                    self.active = Some(ActiveRoomState {
                        link: CoopNetLink::WsClient {
                            client,
                            is_relay_host: true,
                            room_code: String::new(),
                            endpoint: url,
                        },
                        room: placeholder,
                        local_slot: 0,
                        wait_welcome_t: 4.5,
                    });
                    return;
                }
            }
        }

        self.create_direct_host_room();
    }

    fn create_direct_host_room(&mut self) {
        let name = sanitize_player_name(&self.player_name, 0);
        self.player_name = name.clone();
        #[cfg(not(target_arch = "wasm32"))]
        {
            match DirectHostHandle::start("pixel-raid".into(), name, self.avatar, self.seed) {
                Ok((handle, room)) => {
                    self.join_code = room.code.clone();
                    self.status = format!(
                        "ROOM {} OPEN — CHECKING UPNP FOR ANYWHERE PLAY...",
                        room.code
                    );
                    self.is_error = false;
                    self.focus = None;
                    self.active = Some(ActiveRoomState {
                        link: CoopNetLink::DirectHost(handle),
                        room,
                        local_slot: 0,
                        wait_welcome_t: 0.0,
                    });
                }
                Err(e) => {
                    self.status = e;
                    self.is_error = true;
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            self.status = "ENTER A RELAY URL (WSS://) ABOVE TO HOST FROM BROWSER".into();
            self.is_error = true;
        }
    }

    /// Joins using a Room Code, portable Room Card (`K7M2@ip:port`), or direct URL.
    pub fn join_by_code(&mut self, code_raw: &str) {
        let is_wasm = cfg!(target_arch = "wasm32");
        let Some(target) = parse_room_target(code_raw, is_wasm) else {
            self.status = "ENTER A 4-LETTER CODE OR ROOM CARD (CODE@IP:PORT)".into();
            self.is_error = true;
            return;
        };

        match target {
            RoomJoinTarget::CodeAtEndpoint { code, endpoint } => {
                self.join_room(&endpoint, &code);
            }
            RoomJoinTarget::DirectEndpoint { endpoint } => {
                self.join_room(&endpoint, "");
            }
            RoomJoinTarget::CodeOnly { code } => {
                if let Some(card) = self.discovered.iter().find(|r| r.code == code).cloned() {
                    let ep = if card.endpoint.trim().is_empty() || card.endpoint == "RELAY" {
                        card.best_share_endpoint().to_string()
                    } else {
                        card.endpoint.clone()
                    };
                    self.join_room(&ep, &code);
                    return;
                }

                #[cfg(not(target_arch = "wasm32"))]
                if let Some(found) = scan_rooms_sync_for_code(&code, self.relay_url.as_deref()) {
                    self.join_room(&found.endpoint, &code);
                    return;
                }

                if let Some(url) = self.relay_url.clone() {
                    self.join_room(&url, &code);
                    return;
                }

                self.join_code = code.clone();
                self.status = format!(
                    "ROOM '{}' NOT FOUND ON WI-FI — USE CODE@IP:PORT OR SET RELAY",
                    code
                );
                self.is_error = true;
            }
        }
    }

    pub fn join_room(&mut self, endpoint: &str, code_raw: &str) {
        let clean_code = sanitize_room_code(code_raw);
        let ep_trim = endpoint.trim();
        if ep_trim.is_empty() || ep_trim == "RELAY" {
            if let Some(url) = self.relay_url.clone() {
                self.join_room(&url, &clean_code);
                return;
            }
            self.join_by_code(&clean_code);
            return;
        }

        let name = sanitize_player_name(&self.player_name, 1);
        self.player_name = name.clone();
        if !clean_code.is_empty() {
            self.join_code = clean_code.clone();
        }
        let target_url = ep_trim.to_string();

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
                    code: if clean_code.is_empty() {
                        "...".into()
                    } else {
                        clean_code.clone()
                    },
                    game_id: "pixel-raid".into(),
                    host_name: "...".into(),
                    endpoint: target_url.clone(),
                    public_endpoint: None,
                    max_players: 4,
                    in_game: false,
                    players: vec![],
                };
                self.focus = None;
                self.status = "JOINING ROOM...".into();
                self.is_error = false;
                self.active = Some(ActiveRoomState {
                    link: CoopNetLink::WsClient {
                        client,
                        is_relay_host: false,
                        room_code: clean_code,
                        endpoint: target_url,
                    },
                    room: placeholder,
                    local_slot: 1,
                    wait_welcome_t: 5.5,
                });
            }
            Err(err) => {
                self.status = format!("CONNECT FAILED: {}", err);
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

    pub fn copy_active_room_card(&mut self) {
        let Some(act) = &self.active else {
            return;
        };
        if act.room.code == "..." {
            self.status = "WAIT FOR ROOM CODE FIRST...".into();
            self.is_error = false;
            return;
        }
        let card = format_room_card_share(&act.room, self.relay_url.as_deref());
        self.pending_clipboard_copy = Some(card.clone());
        self.status = format!("COPIED ROOM CARD: {card}");
        self.is_error = false;
    }

    pub fn toggle_ready(&mut self) {
        let Some(act) = &mut self.active else {
            return;
        };
        if act.room.code == "..." {
            self.status = "CONNECTING TO ROOM...".into();
            return;
        }
        let cur_ready = act
            .room
            .players
            .iter()
            .find(|p| p.slot == act.local_slot)
            .is_some_and(|p| p.ready);
        let _ = act
            .link
            .send_lobby_or_input(ClientNetMsg::SetReady { ready: !cur_ready });
    }

    pub fn try_start_match(&mut self) {
        let Some(act) = &mut self.active else {
            return;
        };
        if act.room.code == "..." {
            self.status = "WAITING FOR SERVER...".into();
            return;
        }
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
                    self.status = "CREATE ROOM OR ENTER A FRIEND'S ROOM CODE / CARD".into();
                } else if !self.discovered.is_empty() && !self.in_room() {
                    self.status = format!(
                        "FOUND {} ROOM(S) — CLICK ANY CARD TO JOIN!",
                        self.discovered.len()
                    );
                }
                self.scan_rx = None;
            }
        }

        #[cfg(target_arch = "wasm32")]
        if let Some(ref mut sc) = self.scan_client {
            match sc.poll() {
                Ok(msgs) => {
                    for m in msgs {
                        if let ServerNetMsg::RoomList { mut rooms } = m {
                            let ep = self.relay_url.clone().unwrap_or_default();
                            for r in &mut rooms {
                                if r.endpoint.is_empty() || r.endpoint == "RELAY" {
                                    r.endpoint = ep.clone();
                                }
                            }
                            self.discovered = rooms;
                            if !self.in_room() {
                                self.status = if self.discovered.is_empty() {
                                    "NO OPEN ROOMS YET — CREATE ROOM OR ENTER CODE".into()
                                } else {
                                    format!("FOUND {} ONLINE ROOM(S)!", self.discovered.len())
                                };
                                self.is_error = false;
                            }
                            self.scan_client = None;
                            break;
                        }
                    }
                }
                Err(_) => {
                    self.scan_client = None;
                }
            }
        }

        let mut launched: Option<(RoomCardInfo, u32)> = None;
        let mut disconnect_reason: Option<String> = None;
        let mut fallback_direct_host = false;

        if let Some(act) = &mut self.active {
            if act.wait_welcome_t > 0.0 {
                act.wait_welcome_t -= dt;
                if act.wait_welcome_t <= 0.0 {
                    let is_host_pending = matches!(
                        act.link,
                        CoopNetLink::WsClient {
                            is_relay_host: true,
                            ..
                        }
                    );
                    if is_host_pending && !cfg!(target_arch = "wasm32") {
                        fallback_direct_host = true;
                    } else {
                        disconnect_reason = Some("SERVER TIMEOUT — CHECK RELAY / ROOM CARD".into());
                    }
                }
            }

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
                    Err(e) => {
                        let is_host_pending = act.wait_welcome_t > 0.0
                            && matches!(
                                act.link,
                                CoopNetLink::WsClient {
                                    is_relay_host: true,
                                    ..
                                }
                            );
                        if is_host_pending && !cfg!(target_arch = "wasm32") {
                            fallback_direct_host = true;
                        } else {
                            disconnect_reason = Some(e);
                        }
                    }
                },
            }

            for ev in events {
                match ev {
                    ServerNetMsg::Welcome { your_slot, room } => {
                        act.wait_welcome_t = 0.0;
                        act.local_slot = your_slot;
                        act.room = room.clone();
                        act.link.set_room_code(&room.code);
                        self.join_code = room.code.clone();
                        self.status = format!(
                            "ROOM {} — SHARE CODE/CARD & CLICK READY",
                            room.code
                        );
                        self.is_error = false;
                    }
                    ServerNetMsg::RoomUpdate { room } => {
                        let had_pub = act.room.public_endpoint.is_some();
                        let now_pub = room.public_endpoint.is_some();
                        act.room = room;
                        if !had_pub && now_pub {
                            let share = format_room_card_share(&act.room, self.relay_url.as_deref());
                            self.status = format!("INTERNET READY (UPNP) — CARD: {share}");
                            self.is_error = false;
                        }
                    }
                    ServerNetMsg::MatchStarted { room, seed } => {
                        act.wait_welcome_t = 0.0;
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

        if fallback_direct_host {
            self.active = None;
            self.create_direct_host_room();
            return RoomLobbyOutcome::None;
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
                relay_url: self.relay_url.clone(),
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
            ACT_FOCUS_RELAY => self.focus = Some(TextFieldFocus::RelayUrl),
            ACT_CLEAR_RELAY => {
                self.relay_input.clear();
                self.apply_relay_input();
                self.focus = None;
            }
            ACT_CREATE_ROOM => self.create_room(),
            ACT_JOIN_CODE => {
                let code = self.join_code.clone();
                self.join_by_code(&code);
            }
            ACT_SCAN => self.trigger_scan(),
            ACT_TOGGLE_READY => self.toggle_ready(),
            ACT_START_MATCH => self.try_start_match(),
            ACT_COPY_CARD => self.copy_active_room_card(),
            ACT_PASTE_CODE => {
                self.pending_clipboard_paste = true;
            }
            ACT_TOGGLE_KEYPAD => self.show_keypad = !self.show_keypad,
            ACT_KEY_BACK => self.backspace(),
            ACT_KEY_DONE => self.blur_focus(),
            a if (ACT_CARD_BASE..ACT_CARD_BASE + 4).contains(&a) => {
                let idx = (a - ACT_CARD_BASE) as usize;
                if let Some(card) = self.discovered.get(idx).cloned() {
                    let ep = if card.endpoint.trim().is_empty() || card.endpoint == "RELAY" {
                        card.best_share_endpoint().to_string()
                    } else {
                        card.endpoint.clone()
                    };
                    self.join_room(&ep, &card.code);
                }
            }
            a if (ACT_CHAR_BASE..ACT_CHAR_BASE + KEYPAD_CHARS.len() as u8).contains(&a) => {
                let idx = (a - ACT_CHAR_BASE) as usize;
                if let Some(&ch) = KEYPAD_CHARS.get(idx) {
                    if self.focus.is_none() {
                        self.focus = Some(TextFieldFocus::RoomCode);
                    }
                    self.push_char(ch);
                }
            }
            _ => {}
        }
        RoomLobbyOutcome::None
    }
}

#[inline]
fn is_endpoint_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '.' | ':' | '/' | '@' | '-' | '_' | '?' | '=' | '&')
}
