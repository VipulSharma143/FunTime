use serde::{Deserialize, Serialize};

use super::avatar::PlayerAvatar;
use crate::types::{GfxSettings, InputState};

pub const MIN_ROOM_PLAYERS: usize = 2;
pub const MAX_ROOM_PLAYERS: usize = 4;
pub const MAX_PLAYER_NAME_LEN: usize = 10;
pub const DEFAULT_RELAY_PORT: u16 = 7788;
pub const LAN_DISCOVERY_PORT: u16 = 7789;

pub fn sanitize_player_name(raw: &str, fallback_slot: u8) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '_' || *c == '-')
        .take(MAX_PLAYER_NAME_LEN)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let trimmed = cleaned.trim().to_string();
    if trimmed.is_empty() {
        format!("PLAYER {}", fallback_slot + 1)
    } else {
        trimmed
    }
}

pub fn sanitize_room_code(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(6)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub fn generate_room_code(seed: u64) -> String {
    const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    let mut s = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut out = String::with_capacity(4);
    for _ in 0..4 {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let idx = ((s >> 32) as usize) % ALPHABET.len();
        out.push(ALPHABET[idx] as char);
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomPlayerMeta {
    pub slot: u8,
    pub name: String,
    pub avatar: PlayerAvatar,
    pub ready: bool,
    pub is_host: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomCardInfo {
    pub code: String,
    pub game_id: String,
    pub host_name: String,
    pub endpoint: String,
    #[serde(default)]
    pub public_endpoint: Option<String>,
    pub max_players: u8,
    pub in_game: bool,
    pub players: Vec<RoomPlayerMeta>,
}

impl RoomCardInfo {
    pub fn player_count(&self) -> usize {
        self.players.iter().filter(|p| p.connected).count()
    }

    pub fn ready_count(&self) -> usize {
        self.players.iter().filter(|p| p.connected && p.ready).count()
    }

    pub fn is_full(&self) -> bool {
        self.player_count() >= (self.max_players as usize).min(MAX_ROOM_PLAYERS)
    }

    pub fn has_open_slot(&self) -> bool {
        !self.is_full()
    }

    pub fn best_share_endpoint(&self) -> &str {
        self.public_endpoint
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.endpoint)
    }

    pub fn can_start(&self) -> bool {
        let count = self.player_count();
        !self.in_game
            && count >= MIN_ROOM_PLAYERS
            && count <= MAX_ROOM_PLAYERS
            && self.players.iter().filter(|p| p.connected).all(|p| p.ready)
    }

    pub fn start_block_reason(&self) -> &'static str {
        let count = self.player_count();
        if self.in_game {
            "MATCH IN PROGRESS"
        } else if count < MIN_ROOM_PLAYERS {
            "NEED 2-4 PLAYERS TO START"
        } else if self.ready_count() < count {
            "WAITING FOR ALL PLAYERS READY"
        } else {
            "ALL PLAYERS READY!"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientNetMsg {
    ListRooms,
    CreateRelayRoom {
        game_id: String,
        name: String,
        avatar: PlayerAvatar,
    },
    JoinRoom {
        code: String,
        name: String,
        avatar: PlayerAvatar,
    },
    UpdateProfile {
        name: String,
        avatar: PlayerAvatar,
    },
    SetReady {
        ready: bool,
    },
    StartMatch,
    PlayerInput {
        seq: u32,
        input: InputState,
        jump_pressed: bool,
        cycle_weapon: bool,
    },
    ReturnToLobby,
    LeaveRoom,
    Ping(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerNetMsg {
    RoomList {
        rooms: Vec<RoomCardInfo>,
    },
    Welcome {
        your_slot: u8,
        room: RoomCardInfo,
    },
    RoomUpdate {
        room: RoomCardInfo,
    },
    MatchStarted {
        room: RoomCardInfo,
        seed: u32,
    },
    GameStateJson {
        json: String,
    },
    BackToLobby {
        room: RoomCardInfo,
    },
    Notice {
        text: String,
    },
    RoomClosed {
        reason: String,
    },
    Pong(u32),
    RelayPeerMsg {
        from_slot: u8,
        inner: ClientNetMsg,
    },
    RelayHostSend {
        code: String,
        to_slot: Option<u8>,
        payload: Box<ServerNetMsg>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanBeaconPacket {
    pub magic: String,
    pub room: RoomCardInfo,
}

impl LanBeaconPacket {
    pub const MAGIC: &'static str = "FUNTIME_ROOM_V1";
}

#[derive(Debug, Clone)]
pub struct EphemeralMatchConfig {
    pub room: RoomCardInfo,
    pub local_slot: u8,
    pub seed: u32,
    pub gfx: GfxSettings,
    pub muted: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(slot: u8, name: &str, avatar: PlayerAvatar, ready: bool, is_host: bool) -> RoomPlayerMeta {
        RoomPlayerMeta {
            slot,
            name: name.to_string(),
            avatar,
            ready,
            is_host,
            connected: true,
        }
    }

    #[test]
    fn room_card_enforces_2_to_4_players_and_all_ready_gate() {
        let mut room = RoomCardInfo {
            code: "K7M2".into(),
            game_id: "pixel-raid".into(),
            host_name: "ALICE".into(),
            endpoint: "ws://127.0.0.1:7788".into(),
            public_endpoint: None,
            max_players: 4,
            in_game: false,
            players: vec![meta(0, "ALICE", PlayerAvatar::Striker, true, true)],
        };
        assert!(!room.can_start());
        assert_eq!(room.start_block_reason(), "NEED 2-4 PLAYERS TO START");

        room.players.push(meta(1, "BOB", PlayerAvatar::Cobalt, false, false));
        assert!(!room.can_start());
        assert_eq!(room.start_block_reason(), "WAITING FOR ALL PLAYERS READY");

        room.players[1].ready = true;
        assert!(room.can_start());

        room.players.push(meta(2, "CAROL", PlayerAvatar::Viper, false, false));
        assert!(!room.can_start());
        room.players[2].ready = true;
        assert!(room.can_start());

        room.players.push(meta(3, "DAVE", PlayerAvatar::Blaze, false, false));
        assert!(room.is_full());
        assert!(!room.can_start());
        room.players[3].ready = true;
        assert!(room.can_start());
    }

    #[test]
    fn avatar_palette_remaps_cleanly_and_preserves_outlines() {
        let outline = [0x17, 0x11, 0x1F, 0xFF];
        let bandana = [232, 69, 60, 255];
        for av in PlayerAvatar::ALL {
            assert_eq!(av.remap_hero_rgba(outline), outline);
            let remapped = av.remap_hero_rgba(bandana);
            if av == PlayerAvatar::Striker {
                assert_eq!(remapped, bandana);
            } else {
                assert_ne!(remapped, bandana);
            }
        }
    }
}
