pub mod render;
pub mod state;

use funtime_common::{
    sanitize_player_name, ClientNetMsg, PlayerAvatar, RoomCardInfo, ServerNetMsg,
    DEFAULT_RELAY_PORT,
};

use crate::net::PlatformWsClient;
#[cfg(not(target_arch = "wasm32"))]
use crate::net::DirectHostHandle;

pub const ACT_BACK: u8 = 1;
pub const ACT_AVATAR_PREV: u8 = 2;
pub const ACT_AVATAR_NEXT: u8 = 3;
pub const ACT_FOCUS_NAME: u8 = 4;
pub const ACT_FOCUS_CODE: u8 = 5;
pub const ACT_FOCUS_SERVER: u8 = 6;
pub const ACT_TOGGLE_MODE: u8 = 7;
pub const ACT_CREATE_ROOM: u8 = 8;
pub const ACT_JOIN_CODE: u8 = 9;
pub const ACT_SCAN: u8 = 10;
pub const ACT_TOGGLE_READY: u8 = 11;
pub const ACT_START_MATCH: u8 = 12;
pub const ACT_TOGGLE_KEYPAD: u8 = 13;
pub const ACT_KEY_BACK: u8 = 14;
pub const ACT_KEY_DONE: u8 = 15;
pub const ACT_CARD_BASE: u8 = 20; // 20..=23
pub const ACT_CHAR_BASE: u8 = 40; // 40..=85

pub(super) const KEYPAD_CHARS: &[char] = &[
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M',
    'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', ':', '-', '/',
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFieldFocus {
    Name,
    RoomCode,
    ServerAddr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetMode {
    LanDirect,
    RelayServer,
}

/// Active transport backing either the Lobby Room Card or the live Co-op Match (in-memory only).
pub enum CoopNetLink {
    #[cfg(not(target_arch = "wasm32"))]
    DirectHost(DirectHostHandle),
    WsClient {
        client: PlatformWsClient,
        is_relay_host: bool,
        room_code: String,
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
}

pub struct MatchLaunchPayload {
    pub link: CoopNetLink,
    pub room: RoomCardInfo,
    pub local_slot: u8,
    pub seed: u32,
    pub profile_name: String,
    pub profile_avatar: PlayerAvatar,
    pub server_addr: String,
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
}

/// Interactive zero-persistence Room Card Browser & 2-4 Player Co-op Lobby UI.
pub struct RoomLobbyUi {
    pub time: f32,
    pub player_name: String,
    pub avatar: PlayerAvatar,
    pub join_code: String,
    pub server_addr: String,
    pub net_mode: NetMode,
    pub focus: Option<TextFieldFocus>,
    pub show_keypad: bool,
    pub discovered: Vec<RoomCardInfo>,
    pub status: String,
    pub is_error: bool,
    pub(super) active: Option<ActiveRoomState>,
    pub(super) seed: u64,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) scan_rx: Option<std::sync::mpsc::Receiver<Vec<RoomCardInfo>>>,
}

impl RoomLobbyUi {
    pub fn new(seed: u64, show_touch: bool) -> Self {
        let mut s = Self {
            time: 0.0,
            player_name: sanitize_player_name("HERO", 0),
            avatar: PlayerAvatar::from_index((seed as usize) % PlayerAvatar::ALL.len()),
            join_code: String::new(),
            server_addr: format!("ws://127.0.0.1:{DEFAULT_RELAY_PORT}"),
            net_mode: if cfg!(target_arch = "wasm32") {
                NetMode::RelayServer
            } else {
                NetMode::LanDirect
            },
            focus: None,
            show_keypad: show_touch,
            discovered: Vec::new(),
            status: "CHOOSE NAME & AVATAR · CREATE OR JOIN A ROOM (NO SAVE)".into(),
            is_error: false,
            active: None,
            seed,
            #[cfg(not(target_arch = "wasm32"))]
            scan_rx: None,
        };
        s.trigger_scan();
        s
    }

    /// Re-enters Room Card Lobby cleanly after returning from a finished co-op match.
    pub fn resume_from_match(
        link: CoopNetLink,
        room: RoomCardInfo,
        local_slot: u8,
        name: String,
        avatar: PlayerAvatar,
        server_addr: String,
        seed: u64,
        show_touch: bool,
    ) -> Self {
        let net_mode = match &link {
            #[cfg(not(target_arch = "wasm32"))]
            CoopNetLink::DirectHost(_) => NetMode::LanDirect,
            CoopNetLink::WsClient { .. } => NetMode::RelayServer,
        };
        Self {
            time: 0.0,
            player_name: name,
            avatar,
            join_code: room.code.clone(),
            server_addr,
            net_mode,
            focus: None,
            show_keypad: show_touch,
            discovered: Vec::new(),
            status: "RETURNED TO ROOM · READY UP FOR NEXT MISSION".into(),
            is_error: false,
            active: Some(ActiveRoomState {
                link,
                room,
                local_slot,
            }),
            seed,
            #[cfg(not(target_arch = "wasm32"))]
            scan_rx: None,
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

    pub fn blur_focus(&mut self) {
        self.focus = None;
    }
}
