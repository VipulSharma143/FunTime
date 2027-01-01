pub mod client;
pub mod room_core;

#[cfg(not(target_arch = "wasm32"))]
pub mod relay;
#[cfg(not(target_arch = "wasm32"))]
pub mod room_host;
#[cfg(not(target_arch = "wasm32"))]
pub mod ws_rfc6455;

pub use client::PlatformWsClient;
pub use room_core::RoomLobbyCore;

#[cfg(not(target_arch = "wasm32"))]
pub use client::{scan_rooms_async, scan_rooms_sync_for_code};
#[cfg(not(target_arch = "wasm32"))]
pub use relay::{run_relay_server, RelayHandle};
#[cfg(not(target_arch = "wasm32"))]
pub use room_host::{detect_local_ipv4, DirectHostHandle, HostInbound};

/// Resolves an optional online WebSocket relay URL from `FUNTIME_RELAY_URL` (runtime env or build-time `vars.FUNTIME_RELAY_URL`).
pub fn configured_relay_url() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(rt) = std::env::var("FUNTIME_RELAY_URL") {
        if let Some(norm) = normalize_relay_url(&rt, false) {
            return Some(norm);
        }
    }
    if let Some(ct) = option_env!("FUNTIME_RELAY_URL") {
        return normalize_relay_url(ct, cfg!(target_arch = "wasm32"));
    }
    None
}

/// Normalizes a configured relay URL across browser (`wss://443`) and native/Android (`ws://7788`).
pub fn normalize_relay_url(raw: &str, is_wasm: bool) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    if is_wasm {
        if trimmed.starts_with("wss://") || trimmed.starts_with("ws://") {
            Some(trimmed.to_string())
        } else {
            Some(format!("wss://{trimmed}"))
        }
    } else if let Some(host_rest) = trimmed.strip_prefix("wss://") {
        let host = host_rest.split('/').next().unwrap_or(host_rest);
        if host.contains(':') {
            Some(format!("ws://{host}"))
        } else {
            Some(format!("ws://{host}:{}", funtime_common::DEFAULT_RELAY_PORT))
        }
    } else if trimmed.starts_with("ws://") {
        Some(trimmed.to_string())
    } else if trimmed.contains(':') {
        Some(format!("ws://{trimmed}"))
    } else {
        Some(format!("ws://{trimmed}:{}", funtime_common::DEFAULT_RELAY_PORT))
    }
}

#[cfg(all(test, not(any(target_arch = "wasm32", target_os = "android"))))]
mod tests {
    use super::*;
    use funtime_common::{ClientNetMsg, InputState, PlayerAvatar, ServerNetMsg};
    use std::time::{Duration, Instant};

    fn poll_until<F, T>(client: &mut PlatformWsClient, mut pred: F) -> T
    where
        F: FnMut(&ServerNetMsg) -> Option<T>,
    {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            if let Ok(msgs) = client.poll() {
                for m in msgs {
                    if let Some(res) = pred(&m) {
                        return res;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(8));
        }
        panic!("timed out waiting for expected WebSocket message");
    }

    #[test]
    fn direct_host_4p_room_card_avatar_name_and_ready_gate_over_real_websockets() {
        let (host, init_room) = DirectHostHandle::start(
            "pixel-raid".into(),
            "alpha".into(),
            PlayerAvatar::Striker,
            777,
        )
        .expect("start host");
        assert_eq!(init_room.players.len(), 1);
        let code = host.code.clone();
        let url = format!("ws://127.0.0.1:{}", host.port);

        // Players 2, 3, 4 join via real RFC 6455 WebSockets on localhost
        let mut c2 = PlatformWsClient::connect(&url, 2).expect("c2 connect");
        c2.send_client(&ClientNetMsg::JoinRoom {
            code: code.clone(),
            name: "bravo".into(),
            avatar: PlayerAvatar::Cobalt,
        })
        .unwrap();
        let slot2 = poll_until(&mut c2, |m| match m {
            ServerNetMsg::Welcome { your_slot, .. } => Some(*your_slot),
            _ => None,
        });
        assert_eq!(slot2, 1);

        let mut c3 = PlatformWsClient::connect(&url, 3).expect("c3 connect");
        c3.send_client(&ClientNetMsg::JoinRoom {
            code: code.clone(),
            name: "charlie".into(),
            avatar: PlayerAvatar::Viper,
        })
        .unwrap();
        let slot3 = poll_until(&mut c3, |m| match m {
            ServerNetMsg::Welcome { your_slot, .. } => Some(*your_slot),
            _ => None,
        });
        assert_eq!(slot3, 2);

        let mut c4 = PlatformWsClient::connect(&url, 4).expect("c4 connect");
        c4.send_client(&ClientNetMsg::JoinRoom {
            code: code.clone(),
            name: "delta".into(),
            avatar: PlayerAvatar::Blaze,
        })
        .unwrap();
        let slot4 = poll_until(&mut c4, |m| match m {
            ServerNetMsg::Welcome { your_slot, .. } => Some(*your_slot),
            _ => None,
        });
        assert_eq!(slot4, 3);

        // Wait until all players have the updated 4-player room card
        let r_on_c2 = poll_until(&mut c2, |m| match m {
            ServerNetMsg::RoomUpdate { room } if room.players.len() == 4 => Some(room.clone()),
            _ => None,
        });
        assert_eq!(r_on_c2.players[1].avatar, PlayerAvatar::Cobalt);
        assert_eq!(r_on_c2.players[2].name, "CHARLIE");
        assert_eq!(r_on_c2.players[3].avatar, PlayerAvatar::Blaze);

        // Host attempts to start before everyone is Ready -> MUST be rejected
        host.send_action(ClientNetMsg::StartMatch);
        std::thread::sleep(Duration::from_millis(60));
        let inbound = host.drain_inbound();
        assert!(inbound.iter().any(|e| matches!(
            e,
            HostInbound::ServerEvent(ServerNetMsg::Notice { text }) if text.contains("READY")
        )));

        // Host + Clients 2,3,4 toggle Ready
        host.send_action(ClientNetMsg::SetReady { ready: true });
        c2.send_client(&ClientNetMsg::SetReady { ready: true }).unwrap();
        c3.send_client(&ClientNetMsg::SetReady { ready: true }).unwrap();
        c4.send_client(&ClientNetMsg::SetReady { ready: true }).unwrap();

        let _all_ready = poll_until(&mut c2, |m| match m {
            ServerNetMsg::RoomUpdate { room } if room.can_start() => Some(room.clone()),
            _ => None,
        });

        // Host starts mission -> MatchStarted arrives on all clients
        host.send_action(ClientNetMsg::StartMatch);
        let started_room = poll_until(&mut c4, |m| match m {
            ServerNetMsg::MatchStarted { room, .. } => Some(room.clone()),
            _ => None,
        });
        assert!(started_room.in_game);
        assert_eq!(started_room.players.len(), 4);

        // Client 2 sends live input and Host receives it + broadcasts state back
        c2.send_client(&ClientNetMsg::PlayerInput {
            seq: 1,
            input: InputState {
                right: true,
                fire: true,
                ..Default::default()
            },
            jump_pressed: true,
            cycle_weapon: false,
        })
        .unwrap();
        std::thread::sleep(Duration::from_millis(40));
        let host_in = host.drain_inbound();
        assert!(host_in.iter().any(|ev| matches!(
            ev,
            HostInbound::PeerInput { slot: 1, jump_pressed: true, .. }
        )));

        host.broadcast_state("{\"tick\":1}".into());
        let state_json = poll_until(&mut c3, |m| match m {
            ServerNetMsg::GameStateJson { json } => Some(json.clone()),
            _ => None,
        });
        assert_eq!(state_json, "{\"tick\":1}");
    }

    #[test]
    fn ephemeral_relay_supports_room_creation_joining_ready_gate_and_forwarding() {
        let relay = RelayHandle::start_background("127.0.0.1:0").expect("start relay");
        let url = format!("ws://127.0.0.1:{}", relay.port);

        let mut host = PlatformWsClient::connect(&url, 11).unwrap();
        host.send_client(&ClientNetMsg::CreateRelayRoom {
            game_id: "pixel-raid".into(),
            name: "vega".into(),
            avatar: PlayerAvatar::Solar,
        })
        .unwrap();
        let code = poll_until(&mut host, |m| match m {
            ServerNetMsg::Welcome { your_slot: 0, room } => Some(room.code.clone()),
            _ => None,
        });

        let mut p2 = PlatformWsClient::connect(&url, 22).unwrap();
        p2.send_client(&ClientNetMsg::ListRooms).unwrap();
        let listed = poll_until(&mut p2, |m| match m {
            ServerNetMsg::RoomList { rooms } => Some(rooms.clone()),
            _ => None,
        });
        assert!(listed.iter().any(|r| r.code == code));

        p2.send_client(&ClientNetMsg::JoinRoom {
            code: code.clone(),
            name: "nova".into(),
            avatar: PlayerAvatar::Phantom,
        })
        .unwrap();
        let _ = poll_until(&mut p2, |m| match m {
            ServerNetMsg::Welcome { your_slot: 1, .. } => Some(()),
            _ => None,
        });

        host.send_client(&ClientNetMsg::SetReady { ready: true }).unwrap();
        p2.send_client(&ClientNetMsg::SetReady { ready: true }).unwrap();
        let _ = poll_until(&mut host, |m| match m {
            ServerNetMsg::RoomUpdate { room } if room.can_start() => Some(()),
            _ => None,
        });

        host.send_client(&ClientNetMsg::StartMatch).unwrap();
        let _ = poll_until(&mut p2, |m| match m {
            ServerNetMsg::MatchStarted { .. } => Some(()),
            _ => None,
        });
        p2.send_client(&ClientNetMsg::PlayerInput {
            seq: 9,
            input: InputState { left: true, ..Default::default() },
            jump_pressed: false,
            cycle_weapon: false,
        })
        .unwrap();
        let forwarded_slot = poll_until(&mut host, |m| match m {
            ServerNetMsg::RelayPeerMsg { from_slot, .. } => Some(*from_slot),
            _ => None,
        });
        assert_eq!(forwarded_slot, 1);

        // Health endpoint responds 200 OK for cloud PaaS readiness probes (Render / Fly)
        use std::io::{Read, Write};
        let mut h = std::net::TcpStream::connect(("127.0.0.1", relay.port)).unwrap();
        h.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
        let mut resp = String::new();
        let _ = h.read_to_string(&mut resp);
        assert!(resp.contains("200 OK") && resp.ends_with("ok"));
    }
}
