use std::collections::HashMap;
use std::io;
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use funtime_common::{ClientNetMsg, RoomCardInfo, ServerNetMsg};

use super::room_core::RoomLobbyCore;
use super::ws_rfc6455::{PendingHandshake, PendingHandshakeStep, WsConn};

struct RelayPeer {
    conn: WsConn,
    membership: Option<(String, u8)>, // (room_code, slot)
}

struct RelayRoom {
    core: RoomLobbyCore,
    slots: HashMap<u8, usize>, // slot -> peer_id
}

/// Pure in-memory ephemeral multi-room WebSocket Relay (zero files, zero database).
pub struct RelayHandle {
    pub port: u16,
    stop_tx: Sender<()>,
    join: Option<JoinHandle<()>>,
}

impl RelayHandle {
    pub fn start_background(bind_addr: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(bind_addr)?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let (stop_tx, stop_rx) = mpsc::channel();
        let join = thread::Builder::new()
            .name("funtime-relay".into())
            .spawn(move || run_relay_loop(listener, Some(stop_rx)))
            .map_err(|e| io::Error::other(e.to_string()))?;
        Ok(Self {
            port,
            stop_tx,
            join: Some(join),
        })
    }
}

impl Drop for RelayHandle {
    fn drop(&mut self) {
        let _ = self.stop_tx.send(());
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

/// Runs a standalone ephemeral WebSocket Room Relay on `0.0.0.0:<port>` (blocking until interrupted).
pub fn run_relay_server(port: u16) -> io::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    listener.set_nonblocking(true)?;
    let actual_port = listener.local_addr()?.port();
    println!(
        "Funtime Ephemeral Relay listening on ws://0.0.0.0:{actual_port} (RAM-only rooms, /health & /room.json ready)"
    );
    run_relay_loop(listener, None);
    Ok(())
}

fn send_msg(conn: &mut WsConn, msg: &ServerNetMsg) {
    if let Ok(txt) = serde_json::to_string(msg) {
        conn.queue_text(&txt, false);
        let _ = conn.flush();
    }
}

fn broadcast_room(room: &RelayRoom, peers: &mut HashMap<usize, RelayPeer>, msg: &ServerNetMsg) {
    let Ok(txt) = serde_json::to_string(msg) else {
        return;
    };
    for &peer_id in room.slots.values() {
        if let Some(p) = peers.get_mut(&peer_id) {
            p.conn.queue_text(&txt, false);
            let _ = p.conn.flush();
        }
    }
}

fn remove_from_room(
    peer_id: usize,
    code: &str,
    slot: u8,
    rooms: &mut HashMap<String, RelayRoom>,
    peers: &mut HashMap<usize, RelayPeer>,
) {
    let close_room = slot == 0;
    if close_room {
        if let Some(room) = rooms.remove(code) {
            let close = ServerNetMsg::RoomClosed {
                reason: "HOST DISCONNECTED".into(),
            };
            for (&_s, &pid) in &room.slots {
                if pid != peer_id {
                    if let Some(p) = peers.get_mut(&pid) {
                        p.membership = None;
                        send_msg(&mut p.conn, &close);
                    }
                }
            }
        }
        return;
    }

    if let Some(room) = rooms.get_mut(code) {
        room.slots.remove(&slot);
        if room.core.remove_player(slot) {
            let upd = ServerNetMsg::RoomUpdate {
                room: room.core.info.clone(),
            };
            broadcast_room(room, peers, &upd);
        }
    }
}

fn collect_joinable_rooms(rooms: &HashMap<String, RelayRoom>) -> Vec<RoomCardInfo> {
    rooms
        .values()
        .filter(|r| r.core.info.has_open_slot())
        .map(|r| r.core.info.clone())
        .collect()
}

fn run_relay_loop(listener: TcpListener, stop_rx: Option<Receiver<()>>) {
    let mut peers: HashMap<usize, RelayPeer> = HashMap::new();
    let mut pending: Vec<PendingHandshake> = Vec::new();
    let mut rooms: HashMap<String, RelayRoom> = HashMap::new();
    let mut next_peer_id: usize = 1;
    let mut seed: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x41F0_9E21);

    loop {
        if let Some(ref rx) = stop_rx {
            if rx.try_recv().is_ok() {
                return;
            }
        }

        // Accept pending sockets non-blockingly
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    if pending.len() < 128 {
                        if let Ok(p) = PendingHandshake::new(stream) {
                            pending.push(p);
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        if !pending.is_empty() {
            let list = collect_joinable_rooms(&rooms);
            let list_json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
            let mut idx = 0;
            while idx < pending.len() {
                match pending[idx].poll(Some(&list_json)) {
                    Ok(PendingHandshakeStep::InProgress) => {
                        idx += 1;
                    }
                    Ok(PendingHandshakeStep::WebSocket(conn)) => {
                        pending.swap_remove(idx);
                        let id = next_peer_id;
                        next_peer_id += 1;
                        peers.insert(
                            id,
                            RelayPeer {
                                conn,
                                membership: None,
                            },
                        );
                    }
                    Ok(PendingHandshakeStep::Done) | Err(_) => {
                        pending.swap_remove(idx);
                    }
                }
            }
        }

        let peer_ids: Vec<usize> = peers.keys().copied().collect();
        let mut disconnected: Vec<(usize, Option<(String, u8)>)> = Vec::new();

        for pid in peer_ids {
            let raw_msgs = {
                let Some(peer) = peers.get_mut(&pid) else {
                    continue;
                };
                if peer.conn.maybe_keepalive(false).is_err() {
                    disconnected.push((pid, peer.membership.clone()));
                    continue;
                }
                match peer.conn.poll_messages(true) {
                    Ok(m) => m,
                    Err(_) => {
                        disconnected.push((pid, peer.membership.clone()));
                        continue;
                    }
                }
            };

            for raw in raw_msgs {
                // Relay also forwards host envelope messages tagged ServerNetMsg::RelayHostSend
                if let Ok(ServerNetMsg::RelayHostSend {
                    code,
                    to_slot,
                    payload,
                }) = serde_json::from_str::<ServerNetMsg>(&raw)
                {
                    let clean_code = funtime_common::sanitize_room_code(&code);
                    if let Some(room) = rooms.get(&clean_code) {
                        if room.slots.get(&0).copied() == Some(pid) {
                            match to_slot {
                                Some(target_slot) => {
                                    if let Some(&target_pid) = room.slots.get(&target_slot) {
                                        if let Some(p) = peers.get_mut(&target_pid) {
                                            send_msg(&mut p.conn, &payload);
                                        }
                                    }
                                }
                                None => {
                                    for (&slot, &target_pid) in &room.slots {
                                        if slot != 0 {
                                            if let Some(p) = peers.get_mut(&target_pid) {
                                                send_msg(&mut p.conn, &payload);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    continue;
                }

                let Ok(cmsg) = serde_json::from_str::<ClientNetMsg>(&raw) else {
                    continue;
                };
                match cmsg {
                    ClientNetMsg::ListRooms => {
                        let list = collect_joinable_rooms(&rooms);
                        if let Some(p) = peers.get_mut(&pid) {
                            send_msg(&mut p.conn, &ServerNetMsg::RoomList { rooms: list });
                        }
                    }
                    ClientNetMsg::Ping(seq) => {
                        if let Some(p) = peers.get_mut(&pid) {
                            send_msg(&mut p.conn, &ServerNetMsg::Pong(seq));
                        }
                    }
                    ClientNetMsg::CreateRelayRoom {
                        game_id,
                        name,
                        avatar,
                    } => {
                        if let Some((old_code, old_slot)) =
                            peers.get_mut(&pid).and_then(|p| p.membership.take())
                        {
                            remove_from_room(pid, &old_code, old_slot, &mut rooms, &mut peers);
                        }
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(pid as u64);
                        let temp_map: HashMap<String, RoomLobbyCore> = HashMap::new();
                        let mut code = RoomLobbyCore::unique_code(seed, &temp_map);
                        while rooms.contains_key(&code) {
                            seed = seed.wrapping_add(1337);
                            code = funtime_common::generate_room_code(seed);
                        }
                        let core = RoomLobbyCore::new(
                            code.clone(),
                            game_id,
                            name,
                            avatar,
                            "RELAY".into(),
                            seed,
                        );
                        let welcome = ServerNetMsg::Welcome {
                            your_slot: 0,
                            room: core.info.clone(),
                        };
                        let mut slots = HashMap::new();
                        slots.insert(0, pid);
                        rooms.insert(code.clone(), RelayRoom { core, slots });
                        if let Some(p) = peers.get_mut(&pid) {
                            p.membership = Some((code, 0));
                            send_msg(&mut p.conn, &welcome);
                        }
                    }
                    ClientNetMsg::JoinRoom { code, name, avatar } => {
                        if let Some((old_code, old_slot)) =
                            peers.get_mut(&pid).and_then(|p| p.membership.take())
                        {
                            remove_from_room(pid, &old_code, old_slot, &mut rooms, &mut peers);
                        }
                        let clean = funtime_common::sanitize_room_code(&code);
                        let room_opt = if clean.is_empty() && rooms.len() == 1 {
                            rooms.values_mut().next()
                        } else {
                            rooms.get_mut(&clean)
                        };
                        if let Some(room) = room_opt {
                            let actual_code = room.core.info.code.clone();
                            match room.core.join_player(&actual_code, &name, avatar) {
                                Ok((slot, in_game)) => {
                                    room.slots.insert(slot, pid);
                                    let welcome = ServerNetMsg::Welcome {
                                        your_slot: slot,
                                        room: room.core.info.clone(),
                                    };
                                    let upd = ServerNetMsg::RoomUpdate {
                                        room: room.core.info.clone(),
                                    };
                                    let seed = room.core.active_match_seed();
                                    if let Some(p) = peers.get_mut(&pid) {
                                        p.membership = Some((actual_code, slot));
                                        send_msg(&mut p.conn, &welcome);
                                        if in_game {
                                            send_msg(
                                                &mut p.conn,
                                                &ServerNetMsg::MatchStarted {
                                                    room: room.core.info.clone(),
                                                    seed,
                                                },
                                            );
                                        }
                                    }
                                    broadcast_room(room, &mut peers, &upd);
                                }
                                Err(err) => {
                                    if let Some(p) = peers.get_mut(&pid) {
                                        send_msg(
                                            &mut p.conn,
                                            &ServerNetMsg::Notice { text: err.into() },
                                        );
                                    }
                                }
                            }
                        } else if let Some(p) = peers.get_mut(&pid) {
                            send_msg(
                                &mut p.conn,
                                &ServerNetMsg::Notice {
                                    text: "ROOM NOT FOUND".into(),
                                },
                            );
                        }
                    }
                    ClientNetMsg::LeaveRoom => {
                        if let Some((code, slot)) =
                            peers.get_mut(&pid).and_then(|p| p.membership.take())
                        {
                            remove_from_room(pid, &code, slot, &mut rooms, &mut peers);
                        }
                    }
                    other => {
                        let Some((code, slot)) =
                            peers.get(&pid).and_then(|p| p.membership.clone())
                        else {
                            continue;
                        };
                        let Some(room) = rooms.get_mut(&code) else {
                            continue;
                        };
                        if matches!(other, ClientNetMsg::PlayerInput { .. }) {
                            if slot > 0 {
                                if let Some(&host_pid) = room.slots.get(&0) {
                                    if let Some(hp) = peers.get_mut(&host_pid) {
                                        send_msg(
                                            &mut hp.conn,
                                            &ServerNetMsg::RelayPeerMsg {
                                                from_slot: slot,
                                                inner: other,
                                            },
                                        );
                                    }
                                }
                            }
                        } else {
                            match room.core.handle_lobby_msg(slot, &other) {
                                Ok(Some(srv_msg)) => {
                                    broadcast_room(room, &mut peers, &srv_msg);
                                }
                                Ok(None) => {}
                                Err(err) => {
                                    if let Some(p) = peers.get_mut(&pid) {
                                        send_msg(
                                            &mut p.conn,
                                            &ServerNetMsg::Notice { text: err.into() },
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        for (pid, membership) in disconnected {
            peers.remove(&pid);
            if let Some((code, slot)) = membership {
                remove_from_room(pid, &code, slot, &mut rooms, &mut peers);
            }
        }

        let any_active = rooms.values().any(|r| r.core.info.in_game);
        let sleep_ms = if any_active { 4 } else { 12 };
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}
