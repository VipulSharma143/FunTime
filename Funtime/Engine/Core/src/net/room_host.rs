use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, TcpListener, UdpSocket};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use funtime_common::{
    generate_room_code, ClientNetMsg, LanBeaconPacket, PlayerAvatar, RoomCardInfo, ServerNetMsg,
    DEFAULT_RELAY_PORT, LAN_DISCOVERY_PORT, MAX_ROOM_PLAYERS,
};

use super::room_core::RoomLobbyCore;
use super::ws_rfc6455::{server_handshake, HandshakeResult, WsConn};

#[derive(Debug)]
pub enum HostInbound {
    ServerEvent(ServerNetMsg),
    PeerInput {
        slot: u8,
        input: funtime_common::InputState,
        jump_pressed: bool,
        cycle_weapon: bool,
    },
}

#[derive(Debug)]
pub enum HostCommand {
    LocalHostAction(ClientNetMsg),
    BroadcastStateJson(String),
    Shutdown,
}

/// Authoritative in-memory LAN/Localhost WebSocket host handle (zero persistence).
pub struct DirectHostHandle {
    pub code: String,
    pub endpoint: String,
    pub port: u16,
    cmd_tx: Sender<HostCommand>,
    inbound_rx: Receiver<HostInbound>,
    join: Option<JoinHandle<()>>,
}

impl DirectHostHandle {
    pub fn start(
        game_id: String,
        host_name: String,
        host_avatar: PlayerAvatar,
        seed: u64,
    ) -> Result<(Self, RoomCardInfo), String> {
        let mut listener: Option<TcpListener> = None;
        for port in DEFAULT_RELAY_PORT..=(DEFAULT_RELAY_PORT + 10) {
            if let Ok(l) = TcpListener::bind(("0.0.0.0", port)) {
                listener = Some(l);
                break;
            }
        }
        let listener = match listener {
            Some(l) => l,
            None => TcpListener::bind("0.0.0.0:0").map_err(|e| format!("HOST BIND FAILED: {e}"))?,
        };
        listener
            .set_nonblocking(true)
            .map_err(|e| format!("HOST NONBLOCK FAILED: {e}"))?;
        let port = listener
            .local_addr()
            .map_err(|e| format!("HOST ADDR ERROR: {e}"))?
            .port();
        let ip = detect_local_ipv4().unwrap_or(Ipv4Addr::LOCALHOST);
        let endpoint = format!("ws://{ip}:{port}");
        let code = generate_room_code(seed ^ ((port as u64) << 16));

        let core = RoomLobbyCore::new(
            code.clone(),
            game_id,
            host_name,
            host_avatar,
            endpoint.clone(),
            seed,
        );
        let initial_room = core.info.clone();

        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (in_tx, in_rx) = mpsc::channel();

        let code_clone = code.clone();
        let join = thread::Builder::new()
            .name("funtime-room-host".into())
            .spawn(move || {
                run_direct_host_loop(listener, core, cmd_rx, in_tx, port);
            })
            .map_err(|e| format!("HOST THREAD FAILED: {e}"))?;

        Ok((
            Self {
                code: code_clone,
                endpoint,
                port,
                cmd_tx,
                inbound_rx: in_rx,
                join: Some(join),
            },
            initial_room,
        ))
    }

    pub fn send_action(&self, msg: ClientNetMsg) {
        let _ = self.cmd_tx.send(HostCommand::LocalHostAction(msg));
    }

    pub fn broadcast_state(&self, json: String) {
        let _ = self.cmd_tx.send(HostCommand::BroadcastStateJson(json));
    }

    pub fn drain_inbound(&self) -> Vec<HostInbound> {
        let mut out = Vec::new();
        while let Ok(item) = self.inbound_rx.try_recv() {
            out.push(item);
        }
        out
    }
}

impl Drop for DirectHostHandle {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(HostCommand::Shutdown);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

pub fn detect_local_ipv4() -> Option<Ipv4Addr> {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("192.0.2.1:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                if let IpAddr::V4(v4) = addr.ip() {
                    if !v4.is_loopback() && !v4.is_unspecified() {
                        return Some(v4);
                    }
                }
            }
        }
    }
    None
}

struct PeerConn {
    conn: WsConn,
    slot: Option<u8>,
}

fn send_ws_msg(conn: &mut WsConn, msg: &ServerNetMsg) {
    if let Ok(txt) = serde_json::to_string(msg) {
        conn.queue_text(&txt, false);
        let _ = conn.flush();
    }
}

fn run_direct_host_loop(
    listener: TcpListener,
    mut core: RoomLobbyCore,
    cmd_rx: Receiver<HostCommand>,
    in_tx: Sender<HostInbound>,
    _port: u16,
) {
    let mut peers: HashMap<usize, PeerConn> = HashMap::new();
    let mut next_peer_id: usize = 1;
    let room_json_cache = Arc::new(Mutex::new(
        serde_json::to_string(&core.info).unwrap_or_else(|_| "{}".into()),
    ));
    let mut last_beacon = Instant::now() - Duration::from_secs(2);
    let udp_beacon = UdpSocket::bind("0.0.0.0:0").ok();
    if let Some(ref s) = udp_beacon {
        let _ = s.set_broadcast(true);
    }

    loop {
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                HostCommand::Shutdown => {
                    let close = ServerNetMsg::RoomClosed {
                        reason: "HOST CLOSED ROOM".into(),
                    };
                    for peer in peers.values_mut() {
                        send_ws_msg(&mut peer.conn, &close);
                    }
                    return;
                }
                HostCommand::BroadcastStateJson(json) => {
                    if let Ok(txt) = serde_json::to_string(&ServerNetMsg::GameStateJson { json }) {
                        for peer in peers.values_mut() {
                            if peer.slot.is_some() {
                                peer.conn.queue_text(&txt, false);
                                let _ = peer.conn.flush();
                            }
                        }
                    }
                }
                HostCommand::LocalHostAction(action) => {
                    match core.handle_lobby_msg(0, &action) {
                        Ok(Some(msg)) => {
                            *room_json_cache.lock().unwrap() =
                                serde_json::to_string(&core.info).unwrap_or_else(|_| "{}".into());
                            for peer in peers.values_mut() {
                                if peer.slot.is_some() {
                                    send_ws_msg(&mut peer.conn, &msg);
                                }
                            }
                            let _ = in_tx.send(HostInbound::ServerEvent(msg));
                        }
                        Ok(None) => {}
                        Err(err) => {
                            let _ = in_tx.send(HostInbound::ServerEvent(ServerNetMsg::Notice {
                                text: err.into(),
                            }));
                        }
                    }
                }
            }
        }

        // Accept pending TCP connections quickly
        loop {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let snapshot_json = room_json_cache.lock().unwrap().clone();
                    match server_handshake(&mut stream, Some(&snapshot_json)) {
                        Ok(HandshakeResult::WebSocket) => {
                            let id = next_peer_id;
                            next_peer_id += 1;
                            peers.insert(
                                id,
                                PeerConn {
                                    conn: WsConn::new(stream, false),
                                    slot: None,
                                },
                            );
                        }
                        Ok(HandshakeResult::HttpJsonRoomProbe) | Err(_) => {}
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        // Poll connected peers
        let peer_ids: Vec<usize> = peers.keys().copied().collect();
        let mut to_remove: Vec<(usize, Option<u8>)> = Vec::new();
        let mut room_dirty = false;

        for id in peer_ids {
            let msgs = {
                let Some(peer) = peers.get_mut(&id) else {
                    continue;
                };
                match peer.conn.poll_messages(true) {
                    Ok(m) => m,
                    Err(_) => {
                        to_remove.push((id, peer.slot));
                        continue;
                    }
                }
            };

            for raw in msgs {
                let Ok(cmsg) = serde_json::from_str::<ClientNetMsg>(&raw) else {
                    continue;
                };
                match cmsg {
                    ClientNetMsg::JoinRoom { code, name, avatar } => {
                        if peers.get(&id).is_some_and(|p| p.slot.is_some()) {
                            continue;
                        }
                        match core.join_player(&code, &name, avatar) {
                            Ok(slot) => {
                                if let Some(peer) = peers.get_mut(&id) {
                                    peer.slot = Some(slot);
                                    send_ws_msg(
                                        &mut peer.conn,
                                        &ServerNetMsg::Welcome {
                                            your_slot: slot,
                                            room: core.info.clone(),
                                        },
                                    );
                                }
                                room_dirty = true;
                            }
                            Err(err) => {
                                if let Some(peer) = peers.get_mut(&id) {
                                    send_ws_msg(
                                        &mut peer.conn,
                                        &ServerNetMsg::Notice { text: err.into() },
                                    );
                                }
                            }
                        }
                    }
                    ClientNetMsg::LeaveRoom => {
                        let slot = peers.get(&id).and_then(|p| p.slot);
                        to_remove.push((id, slot));
                        break;
                    }
                    ClientNetMsg::Ping(seq) => {
                        if let Some(peer) = peers.get_mut(&id) {
                            send_ws_msg(&mut peer.conn, &ServerNetMsg::Pong(seq));
                        }
                    }
                    ClientNetMsg::PlayerInput {
                        input,
                        jump_pressed,
                        cycle_weapon,
                        ..
                    } => {
                        if let Some(slot) = peers.get(&id).and_then(|p| p.slot) {
                            if slot > 0 && (slot as usize) < MAX_ROOM_PLAYERS {
                                let _ = in_tx.send(HostInbound::PeerInput {
                                    slot,
                                    input,
                                    jump_pressed,
                                    cycle_weapon,
                                });
                            }
                        }
                    }
                    other => {
                        if let Some(slot) = peers.get(&id).and_then(|p| p.slot) {
                            match core.handle_lobby_msg(slot, &other) {
                                Ok(Some(ServerNetMsg::RoomUpdate { .. })) => {
                                    room_dirty = true;
                                }
                                Ok(Some(msg)) => {
                                    for p in peers.values_mut() {
                                        if p.slot.is_some() {
                                            send_ws_msg(&mut p.conn, &msg);
                                        }
                                    }
                                    let _ = in_tx.send(HostInbound::ServerEvent(msg));
                                }
                                Ok(None) => {}
                                Err(err) => {
                                    if let Some(p) = peers.get_mut(&id) {
                                        send_ws_msg(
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

        for (id, slot) in to_remove {
            peers.remove(&id);
            if let Some(s) = slot {
                if core.remove_player(s) {
                    room_dirty = true;
                }
            }
        }

        if room_dirty {
            *room_json_cache.lock().unwrap() =
                serde_json::to_string(&core.info).unwrap_or_else(|_| "{}".into());
            let upd = ServerNetMsg::RoomUpdate {
                room: core.info.clone(),
            };
            for peer in peers.values_mut() {
                if peer.slot.is_some() {
                    send_ws_msg(&mut peer.conn, &upd);
                }
            }
            let _ = in_tx.send(HostInbound::ServerEvent(upd));
        }

        // Broadcast ephemeral LAN Room Card beacon once per second while waiting in lobby
        if !core.info.in_game && last_beacon.elapsed() >= Duration::from_secs(1) {
            last_beacon = Instant::now();
            if let Some(ref sock) = udp_beacon {
                let pkt = LanBeaconPacket {
                    magic: LanBeaconPacket::MAGIC.into(),
                    room: core.info.clone(),
                };
                if let Ok(bytes) = serde_json::to_vec(&pkt) {
                    let _ = sock.send_to(&bytes, ("255.255.255.255", LAN_DISCOVERY_PORT));
                    let _ = sock.send_to(&bytes, ("127.0.0.1", LAN_DISCOVERY_PORT));
                }
            }
        }

        let sleep_ms = if core.info.in_game && !peers.is_empty() { 5 } else { 14 };
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}
