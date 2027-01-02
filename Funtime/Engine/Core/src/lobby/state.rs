use funtime_common::{
    sanitize_player_name, sanitize_room_code, ClientNetMsg, RoomCardInfo, ServerNetMsg,
    MAX_PLAYER_NAME_LEN,
};

use super::{
    ActiveRoomState, CoopNetLink, MatchLaunchPayload, RoomLobbyOutcome, RoomLobbyUi,
    TextFieldFocus, ACT_AVATAR_NEXT, ACT_AVATAR_PREV, ACT_BACK, ACT_CARD_BASE, ACT_CHAR_BASE,
    ACT_CREATE_ROOM, ACT_FOCUS_CODE, ACT_FOCUS_NAME, ACT_JOIN_CODE, ACT_KEY_BACK, ACT_KEY_CLEAR,
    ACT_KEY_DONE, ACT_SCAN, ACT_START_MATCH, ACT_TOGGLE_KEYPAD, ACT_TOGGLE_READY, KEYPAD_CHARS,
};
use crate::net::PlatformWsClient;
#[cfg(not(target_arch = "wasm32"))]
use crate::net::{find_room_by_code_async, scan_rooms_async, DirectHostHandle, HostInbound};

const ROOM_CODE_LEN: usize = 4;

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
                if self.join_code.len() < ROOM_CODE_LEN && ch.is_ascii_alphanumeric() {
                    self.join_code.push(ch.to_ascii_uppercase());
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
        }
    }

    pub fn clear_focused(&mut self) {
        match self.focus {
            Some(TextFieldFocus::Name) => {
                self.player_name.clear();
                self.sync_live_profile();
            }
            Some(TextFieldFocus::RoomCode) => {
                self.join_code.clear();
            }
            None => {}
        }
    }

    pub fn apply_pasted_text(&mut self, raw: &str) {
        let clean = raw.trim();
        if clean.is_empty() {
            return;
        }
        match self.focus {
            Some(TextFieldFocus::Name) => {
                self.player_name = sanitize_player_name(clean, 0);
                self.sync_live_profile();
            }
            Some(TextFieldFocus::RoomCode) | None => {
                self.join_code = sanitize_room_code(clean).chars().take(ROOM_CODE_LEN).collect();
            }
        }
    }

    pub fn take_clipboard_copy(&mut self) -> Option<String> {
        None
    }

    pub fn take_clipboard_paste_request(&mut self) -> bool {
        false
    }

    pub fn take_relay_save(&mut self) -> Option<Option<String>> {
        None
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
            self.status = "SEARCHING FOR ROOM CARDS...".into();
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
                        self.status = "SEARCHING FOR ROOM CARDS...".into();
                        self.is_error = false;
                    }
                    Err(_) => {
                        self.status = "COULD NOT REACH ONLINE ROOM SERVER".into();
                        self.is_error = true;
                    }
                }
            } else {
                self.status = "ENTER 4-LETTER ROOM CODE OR CREATE A ROOM".into();
                self.is_error = false;
            }
        }
    }

    /// Creates a 4-letter Room Card via online relay (when configured) or instant local/Wi-Fi DirectHost.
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
                    self.status = "CREATING ROOM CARD...".into();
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
                    self.status = format!("ROOM {} READY — SHARE THIS 4-LETTER CODE", room.code);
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
            self.status = "ONLINE ROOM SERVER NOT CONNECTED IN THIS WEB BUILD".into();
            self.is_error = true;
        }
    }

    /// Non-blocking join using ONLY the 4-letter Room Code across discovered cards, Wi-Fi/LAN, and Relay.
    pub fn join_by_code(&mut self, code_raw: &str) {
        let clean_code: String = sanitize_room_code(code_raw)
            .chars()
            .take(ROOM_CODE_LEN)
            .collect();
        if clean_code.len() < ROOM_CODE_LEN {
            self.status = "ENTER ALL 4 LETTERS OF THE ROOM CODE".into();
            self.is_error = true;
            return;
        }

        self.join_code = clean_code.clone();
        self.focus = None;

        if let Some(card) = self.discovered.iter().find(|r| r.code == clean_code).cloned() {
            let ep = if card.endpoint.trim().is_empty() || card.endpoint == "RELAY" {
                card.best_share_endpoint().to_string()
            } else {
                card.endpoint.clone()
            };
            self.join_room(&ep, &clean_code);
            return;
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.pending_join_rx = Some((
                clean_code.clone(),
                find_room_by_code_async(clean_code.clone(), self.relay_url.clone()),
            ));
            self.status = format!("FINDING ROOM {}...", clean_code);
            self.is_error = false;
        }

        #[cfg(target_arch = "wasm32")]
        {
            if let Some(url) = self.relay_url.clone() {
                self.join_room(&url, &clean_code);
            } else {
                self.status = format!("ROOM '{}' NOT FOUND", clean_code);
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
                self.status = format!("JOINING ROOM {}...", placeholder.code);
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
            Err(_) => {
                self.status = format!("COULD NOT CONNECT TO ROOM {}", clean_code);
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
            self.status = "CONNECTING TO ROOM...".into();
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
        {
            if let Some(ref rx) = self.scan_rx {
                if let Ok(list) = rx.try_recv() {
                    self.discovered = list;
                    if self.discovered.is_empty() && !self.in_room() && !self.is_error && self.pending_join_rx.is_none() {
                        self.status = "CREATE ROOM OR ENTER 4-LETTER ROOM CODE".into();
                    } else if !self.discovered.is_empty() && !self.in_room() && self.pending_join_rx.is_none() {
                        self.status = format!(
                            "FOUND {} ROOM CARD(S) — TAP ONE TO JOIN!",
                            self.discovered.len()
                        );
                    }
                    self.scan_rx = None;
                }
            }

            let mut resolved_join: Option<(String, Option<RoomCardInfo>)> = None;
            if let Some((ref target_code, ref rx)) = self.pending_join_rx {
                if let Ok(found) = rx.try_recv() {
                    resolved_join = Some((target_code.clone(), found));
                }
            }
            if let Some((code, found)) = resolved_join {
                self.pending_join_rx = None;
                if let Some(card) = found {
                    let ep = if card.endpoint.trim().is_empty() || card.endpoint == "RELAY" {
                        card.best_share_endpoint().to_string()
                    } else {
                        card.endpoint.clone()
                    };
                    self.join_room(&ep, &code);
                } else if let Some(url) = self.relay_url.clone() {
                    self.join_room(&url, &code);
                } else {
                    self.status = format!("ROOM '{}' NOT FOUND ON SAME WI-FI", code);
                    self.is_error = true;
                }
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
                                    "CREATE ROOM OR ENTER 4-LETTER ROOM CODE".into()
                                } else {
                                    format!("FOUND {} ROOM CARD(S)!", self.discovered.len())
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
                        disconnect_reason = Some("COULD NOT JOIN ROOM — CHECK CODE".into());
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
                        self.status = format!("ROOM {} — WAIT FOR PLAYERS & CLICK READY", room.code);
                        self.is_error = false;
                    }
                    ServerNetMsg::RoomUpdate { room } => {
                        act.room = room;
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
                if self.focus.is_some() {
                    self.blur_focus();
                    return RoomLobbyOutcome::None;
                }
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
            ACT_CREATE_ROOM => self.create_room(),
            ACT_JOIN_CODE => {
                let code = self.join_code.clone();
                self.join_by_code(&code);
            }
            ACT_SCAN => self.trigger_scan(),
            ACT_TOGGLE_READY => self.toggle_ready(),
            ACT_START_MATCH => self.try_start_match(),
            ACT_TOGGLE_KEYPAD => self.show_keypad = !self.show_keypad,
            ACT_KEY_BACK => self.backspace(),
            ACT_KEY_CLEAR => self.clear_focused(),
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
