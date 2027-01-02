use std::collections::HashMap;

use funtime_common::{
    generate_room_code, sanitize_player_name, sanitize_room_code, ClientNetMsg, PlayerAvatar,
    RoomCardInfo, RoomPlayerMeta, ServerNetMsg, MAX_ROOM_PLAYERS,
};

/// Ephemeral in-memory room state machine shared identically by Direct Host & Relay Server.
/// Supports lobby ready-gate AND anytime mid-match drop-in / reconnect (zero disk persistence).
pub struct RoomLobbyCore {
    pub info: RoomCardInfo,
    seed_counter: u64,
    active_seed: u32,
}

impl RoomLobbyCore {
    pub fn new(
        code: String,
        game_id: String,
        host_name: String,
        host_avatar: PlayerAvatar,
        endpoint: String,
        seed: u64,
    ) -> Self {
        let clean_name = sanitize_player_name(&host_name, 0);
        let host = RoomPlayerMeta {
            slot: 0,
            name: clean_name.clone(),
            avatar: host_avatar,
            ready: false,
            is_host: true,
            connected: true,
        };
        Self {
            info: RoomCardInfo {
                code: sanitize_room_code(&code),
                game_id,
                host_name: clean_name,
                endpoint,
                public_endpoint: None,
                max_players: MAX_ROOM_PLAYERS as u8,
                in_game: false,
                players: vec![host],
            },
            seed_counter: seed ^ 0x4C4F_4242_5930_3031,
            active_seed: ((seed >> 16) as u32).max(1),
        }
    }

    pub fn unique_code(seed: u64, existing: &HashMap<String, RoomLobbyCore>) -> String {
        for salt in 0..32u64 {
            let candidate = generate_room_code(seed.wrapping_add(salt * 7919));
            if !existing.contains_key(&candidate) {
                return candidate;
            }
        }
        format!("{:04X}", (seed & 0xFFFF) as u16)
    }

    pub fn find_free_slot(&self) -> Option<u8> {
        for s in 0..MAX_ROOM_PLAYERS as u8 {
            if !self.info.players.iter().any(|p| p.slot == s && p.connected) {
                return Some(s);
            }
        }
        None
    }

    /// Admits a player into the room both in the Lobby and mid-match (drop-in / reconnect anytime).
    pub fn join_player(
        &mut self,
        requested_code: &str,
        name: &str,
        avatar: PlayerAvatar,
    ) -> Result<(u8, bool), &'static str> {
        let clean_code = sanitize_room_code(requested_code);
        if !clean_code.is_empty() && clean_code != self.info.code {
            return Err("INVALID ROOM CODE");
        }
        let Some(slot) = self.find_free_slot() else {
            return Err("ROOM IS FULL (MAX 4 PLAYERS)");
        };
        self.info.players.retain(|p| p.slot != slot);
        let player = RoomPlayerMeta {
            slot,
            name: sanitize_player_name(name, slot),
            avatar,
            ready: self.info.in_game,
            is_host: slot == 0,
            connected: true,
        };
        self.info.players.push(player);
        self.info.players.sort_by_key(|p| p.slot);
        Ok((slot, self.info.in_game))
    }

    #[inline]
    pub fn active_match_seed(&self) -> u32 {
        self.active_seed
    }

    pub fn update_profile(&mut self, slot: u8, name: &str, avatar: PlayerAvatar) -> bool {
        let clean = sanitize_player_name(name, slot);
        if let Some(p) = self
            .info
            .players
            .iter_mut()
            .find(|p| p.slot == slot && p.connected)
        {
            let changed = p.name != clean || p.avatar != avatar;
            p.name = clean.clone();
            p.avatar = avatar;
            if p.is_host {
                self.info.host_name = clean;
            }
            changed
        } else {
            false
        }
    }

    pub fn set_ready(&mut self, slot: u8, ready: bool) -> bool {
        if self.info.in_game {
            return false;
        }
        if let Some(p) = self
            .info
            .players
            .iter_mut()
            .find(|p| p.slot == slot && p.connected)
        {
            let changed = p.ready != ready;
            p.ready = ready;
            changed
        } else {
            false
        }
    }

    pub fn try_start_match(&mut self, requester_slot: u8) -> Result<(RoomCardInfo, u32), &'static str> {
        let is_host = self
            .info
            .players
            .iter()
            .any(|p| p.slot == requester_slot && p.is_host && p.connected);
        if !is_host {
            return Err("ONLY HOST CAN START");
        }
        if !self.info.can_start() {
            return Err(self.info.start_block_reason());
        }
        self.info.in_game = true;
        self.seed_counter = self
            .seed_counter
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        let seed = ((self.seed_counter >> 32) as u32).max(1);
        self.active_seed = seed;
        Ok((self.info.clone(), seed))
    }

    pub fn remove_player(&mut self, slot: u8) -> bool {
        let before = self.info.players.len();
        self.info.players.retain(|p| p.slot != slot);
        before != self.info.players.len()
    }

    pub fn return_to_lobby(&mut self) {
        self.info.in_game = false;
        for p in &mut self.info.players {
            p.ready = false;
        }
    }

    pub fn handle_lobby_msg(
        &mut self,
        slot: u8,
        msg: &ClientNetMsg,
    ) -> Result<Option<ServerNetMsg>, &'static str> {
        match msg {
            ClientNetMsg::UpdateProfile { name, avatar } => {
                if self.update_profile(slot, name, *avatar) {
                    Ok(Some(ServerNetMsg::RoomUpdate {
                        room: self.info.clone(),
                    }))
                } else {
                    Ok(None)
                }
            }
            ClientNetMsg::SetReady { ready } => {
                if self.set_ready(slot, *ready) {
                    Ok(Some(ServerNetMsg::RoomUpdate {
                        room: self.info.clone(),
                    }))
                } else {
                    Ok(None)
                }
            }
            ClientNetMsg::StartMatch => {
                let (room, seed) = self.try_start_match(slot)?;
                Ok(Some(ServerNetMsg::MatchStarted { room, seed }))
            }
            ClientNetMsg::ReturnToLobby => {
                let is_host = self
                    .info
                    .players
                    .iter()
                    .any(|p| p.slot == slot && p.is_host && p.connected);
                if !is_host {
                    return Err("ONLY HOST CAN RETURN TO LOBBY");
                }
                self.return_to_lobby();
                Ok(Some(ServerNetMsg::BackToLobby {
                    room: self.info.clone(),
                }))
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_lobby_core_blocks_start_until_2_to_4_players_all_ready_and_allows_drop_in() {
        let mut core = RoomLobbyCore::new(
            "AB12".into(),
            "pixel-raid".into(),
            "host".into(),
            PlayerAvatar::Cobalt,
            "ws://127.0.0.1:7788".into(),
            99,
        );
        assert!(core.set_ready(0, true));
        assert_eq!(core.try_start_match(0).unwrap_err(), "NEED 2-4 PLAYERS TO START");

        let (s1, in_game1) = core.join_player("AB12", "maya", PlayerAvatar::Viper).unwrap();
        assert_eq!(s1, 1);
        assert!(!in_game1);
        assert_eq!(core.try_start_match(0).unwrap_err(), "WAITING FOR ALL PLAYERS READY");

        assert!(core.set_ready(1, true));
        let (room, seed) = core.try_start_match(0).unwrap();
        assert!(room.in_game);
        assert_ne!(seed, 0);

        // Anytime drop-in mid-match while slots < 4 works cleanly!
        let (s2, in_game2) = core.join_player("AB12", "late", PlayerAvatar::Solar).unwrap();
        assert_eq!(s2, 2);
        assert!(in_game2);

        core.return_to_lobby();
        assert!(!core.info.in_game);
        assert!(core.info.players.iter().all(|p| !p.ready));
    }

    #[test]
    fn room_lobby_core_caps_at_4_and_rejects_wrong_code() {
        let mut core = RoomLobbyCore::new(
            "ZX89".into(),
            "pixel-raid".into(),
            "p1".into(),
            PlayerAvatar::Striker,
            "ws://127.0.0.1:7788".into(),
            7,
        );
        assert_eq!(core.join_player("NOPE", "bad", PlayerAvatar::Solar).unwrap_err(), "INVALID ROOM CODE");
        assert_eq!(core.join_player("zx89", "p2", PlayerAvatar::Cobalt).unwrap().0, 1);
        assert_eq!(core.join_player("ZX89", "p3", PlayerAvatar::Viper).unwrap().0, 2);
        assert_eq!(core.join_player("ZX89", "p4", PlayerAvatar::Blaze).unwrap().0, 3);
        assert_eq!(core.join_player("ZX89", "p5", PlayerAvatar::Phantom).unwrap_err(), "ROOM IS FULL (MAX 4 PLAYERS)");
    }
}
