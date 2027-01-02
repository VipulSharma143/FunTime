pub mod render;
pub mod state;

use funtime_common::{
    sanitize_player_name, ClientNetMsg, PlayerAvatar, RoomCardInfo, ServerNetMsg,
};

use crate::net::{configured_relay_url, normalize_relay_url, PlatformWsClient};
#[cfg(not(target_arch = "wasm32"))]
use crate::net::DirectHostHandle;

pub const ACT_BACK: u8 = 1;
pub const ACT_AVATAR_PREV: u8 = 2;
pub const ACT_AVATAR_NEXT: u8 = 3;
pub const ACT_FOCUS_NAME: u8 = 4;
pub const ACT_FOCUS_CODE: u8 = 5;
pub const ACT_FOCUS_RELAY: u8 = 6;
pub const ACT_CLEAR_RELAY: u8 = 7;
pub const ACT_CREATE_ROOM: u8 = 8;
pub const ACT_JOIN_CODE: u8 = 9;
pub const ACT_SCAN: u8 = 10;
pub const ACT_TOGGLE_READY: u8 = 11;
pub const ACT_START_MATCH: u8 = 12;
pub const ACT_TOGGLE_KEYPAD: u8 = 13;
pub const ACT_KEY_BACK: u8 = 14;
pub const ACT_KEY_DONE: u8 = 15;
pub const ACT_COPY_CARD: u8 = 16;
pub const ACT_PASTE_CODE: u8 = 17;
pub const ACT_CARD_BASE: u8 = 20; // 20..=23
pub const ACT_CHAR_BASE: u8 = 40; // 40..=89

pub(super) const KEYPAD_CHARS: &[char] = &[
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O',
    'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1', '2', '3',
    '4', '5', '6', '7', '8', '9', '-', '_', '.', ':', '@', '/', ' ',
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFieldFocus {
    Name,
    RoomCode,
    RelayUrl,
}

/// Active transport backing either the Lobby Room Card or the live Co-op Match (in-memory only).
pub enum CoopNetLink {
    #[cfg(not(target_arch = "wasm32"))]
    DirectHost(DirectHostHandle),
    WsClient {
        client: PlatformWsClient,
        is_relay_host: bool,
        room_code: String,
        endpoint: String,
    },
}

impl CoopNetLink {
    pub fn send_lobby_or_input(&mut self, msg: ClientNetMsg) -> Result<(), String> {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            CoopNetLink::DirectHost(h) => {
                h.send_action(msg);
                Ok(())
            }
            CoopNetLink::WsClient { client, .. } => client.send_client(&msg),
        }
    }

    pub fn broadcast_game_state(&mut self, json: String) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            CoopNetLink::DirectHost(h) => h.broadcast_state(json),
            CoopNetLink::WsClient {
                client,
                is_relay_host,
                room_code,
                ..
            } if *is_relay_host => {
                let env = ServerNetMsg::RelayHostSend {
                    code: room_code.clone(),
                    to_slot: None,
                    payload: Box::new(ServerNetMsg::GameStateJson { json }),
                };
                let _ = client.send_server_envelope(&env);
            }
            CoopNetLink::WsClient { .. } => {}
        }
    }

    #[allow(irrefutable_let_patterns)]
    pub(super) fn set_room_code(&mut self, code: &str) {
        if let CoopNetLink::WsClient { room_code, .. } = self {
            *room_code = code.to_string();
        }
    }

    pub fn endpoint_str(&self) -> Option<&str> {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            CoopNetLink::DirectHost(h) => Some(h.endpoint.as_str()),
            CoopNetLink::WsClient { endpoint, .. } => Some(endpoint.as_str()),
        }
    }
}

pub struct MatchLaunchPayload {
    pub link: CoopNetLink,
    pub room: RoomCardInfo,
    pub local_slot: u8,
    pub seed: u32,
    pub profile_name: String,
    pub profile_avatar: PlayerAvatar,
    pub relay_url: Option<String>,
}

pub enum RoomLobbyOutcome {
    None,
    CloseToDeck,
    LaunchMatch(MatchLaunchPayload),
}

pub(super) struct ActiveRoomState {
    pub(super) link: CoopNetLink,
    pub(super) room: RoomCardInfo,
    pub(super) local_slot: u8,
    pub(super) wait_welcome_t: f32,
}

/// Interactive zero-persistence Room Card Browser & 2-4 Player Co-op Lobby UI.
pub struct RoomLobbyUi {
    pub time: f32,
    pub player_name: String,
    pub avatar: PlayerAvatar,
    pub join_code: String,
    pub relay_input: String,
    pub focus: Option<TextFieldFocus>,
    pub show_keypad: bool,
    pub discovered: Vec<RoomCardInfo>,
    pub status: String,
    pub is_error: bool,
    pub(super) relay_url: Option<String>,
    pub(super) active: Option<ActiveRoomState>,
    pub(super) seed: u64,
    pub(super) pending_clipboard_copy: Option<String>,
    pub(super) pending_clipboard_paste: bool,
    pub(super) pending_relay_save: Option<Option<String>>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) scan_rx: Option<std::sync::mpsc::Receiver<Vec<RoomCardInfo>>>,
    #[cfg(target_arch = "wasm32")]
    pub(super) scan_client: Option<PlatformWsClient>,
}

impl RoomLobbyUi {
    pub fn new_with_saved_relay(seed: u64, show_touch: bool, saved_relay: Option<&str>) -> Self {
        #[allow(unused_mut)]
        let mut relay_raw = saved_relay
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        #[cfg(target_arch = "wasm32")]
        if relay_raw.is_none() {
            relay_raw = crate::net::web_get_config("relay");
        }

        let relay_url = relay_raw
            .as_deref()
            .and_then(|s| normalize_relay_url(s, cfg!(target_arch = "wasm32")))
            .or_else(configured_relay_url);

        let relay_input = relay_url.clone().unwrap_or_default();

        #[allow(unused_mut)]
        let mut join_code = String::new();
        #[cfg(target_arch = "wasm32")]
        if let Some(pre_room) = crate::net::web_get_config("room") {
            join_code = pre_room;
        }

        let mut s = Self {
            time: 0.0,
            player_name: sanitize_player_name("HERO", 0),
            avatar: PlayerAvatar::from_index((seed as usize) % PlayerAvatar::ALL.len()),
            join_code,
            relay_input,
            focus: None,
            show_keypad: show_touch,
            discovered: Vec::new(),
            status: "PICK NAME & AVATAR · CREATE ROOM OR ENTER ROOM CARD".into(),
            is_error: false,
            relay_url,
            active: None,
            seed,
            pending_clipboard_copy: None,
            pending_clipboard_paste: false,
            pending_relay_save: None,
            #[cfg(not(target_arch = "wasm32"))]
            scan_rx: None,
            #[cfg(target_arch = "wasm32")]
            scan_client: None,
        };
        s.trigger_scan();
        s
    }

    pub fn new(seed: u64, show_touch: bool) -> Self {
        Self::new_with_saved_relay(seed, show_touch, None)
    }

    /// Re-enters Room Card Lobby cleanly after returning from a finished co-op match.
    pub fn resume_from_match(
        link: CoopNetLink,
        room: RoomCardInfo,
        local_slot: u8,
        name: String,
        avatar: PlayerAvatar,
        relay_url: Option<String>,
        seed: u64,
        show_touch: bool,
    ) -> Self {
        let resolved_relay = relay_url.or_else(configured_relay_url);
        let relay_input = resolved_relay.clone().unwrap_or_default();
        Self {
            time: 0.0,
            player_name: name,
            avatar,
            join_code: room.code.clone(),
            relay_input,
            focus: None,
            show_keypad: show_touch,
            discovered: Vec::new(),
            status: "RETURNED TO ROOM · READY UP FOR NEXT MISSION".into(),
            is_error: false,
            relay_url: resolved_relay,
            active: Some(ActiveRoomState {
                link,
                room,
                local_slot,
                wait_welcome_t: 0.0,
            }),
            seed,
            pending_clipboard_copy: None,
            pending_clipboard_paste: false,
            pending_relay_save: None,
            #[cfg(not(target_arch = "wasm32"))]
            scan_rx: None,
            #[cfg(target_arch = "wasm32")]
            scan_client: None,
        }
    }

    #[inline]
    pub fn in_room(&self) -> bool {
        self.active.is_some()
    }

    #[inline]
    pub fn is_text_input_active(&self) -> bool {
        self.focus.is_some()
    }

    pub fn active_room(&self) -> Option<&RoomCardInfo> {
        self.active.as_ref().map(|a| &a.room)
    }

    pub fn local_slot(&self) -> Option<u8> {
        self.active.as_ref().map(|a| a.local_slot)
    }

    pub fn active_relay_url(&self) -> Option<&str> {
        self.relay_url.as_deref()
    }

    pub fn blur_focus(&mut self) {
        if self.focus == Some(TextFieldFocus::RelayUrl) {
            self.apply_relay_input();
        }
        self.focus = None;
    }

    pub(super) fn apply_relay_input(&mut self) {
        let trimmed = self.relay_input.trim();
        if trimmed.is_empty() {
            self.relay_url = configured_relay_url();
            self.pending_relay_save = Some(None);
            #[cfg(target_arch = "wasm32")]
            crate::net::web_set_config("relay", "");
            self.status = if self.relay_url.is_some() {
                "USING BUILT-IN ONLINE RELAY".into()
            } else {
                "AUTO LAN + UPNP INTERNET MODE".into()
            };
            self.is_error = false;
            self.trigger_scan();
            return;
        }
        if let Some(norm) = normalize_relay_url(trimmed, cfg!(target_arch = "wasm32")) {
            self.relay_url = Some(norm.clone());
            self.relay_input = norm.clone();
            self.pending_relay_save = Some(Some(norm.clone()));
            #[cfg(target_arch = "wasm32")]
            crate::net::web_set_config("relay", &norm);
            self.status = format!("RELAY SET: {norm}");
            self.is_error = false;
            self.trigger_scan();
        } else {
            self.status = "INVALID RELAY URL".into();
            self.is_error = true;
        }
    }
}
