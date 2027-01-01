use funtime_common::{ClientNetMsg, ServerNetMsg};

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::*;
    use std::io::Read;
    use std::net::{TcpStream, UdpSocket};
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::{Duration, Instant};

    use funtime_common::{LanBeaconPacket, RoomCardInfo, DEFAULT_RELAY_PORT, LAN_DISCOVERY_PORT};

    use super::super::ws_rfc6455::{connect_ws_client, WsConn};

    pub struct NativeWsClient {
        conn: WsConn,
    }

    impl NativeWsClient {
        pub fn connect(url: &str, seed: u64) -> Result<Self, String> {
            let stream = connect_ws_client(url, Duration::from_millis(1600), seed)?;
            Ok(Self {
                conn: WsConn::new(stream, true),
            })
        }

        pub fn send_client(&mut self, msg: &ClientNetMsg) -> Result<(), String> {
            let txt = serde_json::to_string(msg).map_err(|e| e.to_string())?;
            self.conn.queue_text(&txt, true);
            self.conn.flush().map_err(|e| format!("{e:?}"))
        }

        pub fn send_server_envelope(&mut self, msg: &ServerNetMsg) -> Result<(), String> {
            let txt = serde_json::to_string(msg).map_err(|e| e.to_string())?;
            self.conn.queue_text(&txt, true);
            self.conn.flush().map_err(|e| format!("{e:?}"))
        }

        pub fn poll(&mut self) -> Result<Vec<ServerNetMsg>, String> {
            let frames = self.conn.poll_messages(false).map_err(|e| format!("{e:?}"))?;
            let mut out = Vec::with_capacity(frames.len());
            for f in frames {
                if let Ok(msg) = serde_json::from_str::<ServerNetMsg>(&f) {
                    out.push(msg);
                }
            }
            Ok(out)
        }
    }

#[cfg(not(target_arch = "wasm32"))]
    pub fn scan_rooms_sync_for_code(code: &str, relay_url: Option<&str>) -> Option<RoomCardInfo> {
        let target_code = funtime_common::sanitize_room_code(code);
        if target_code.is_empty() {
            return None;
        }

        // 1. Instant loopback probe (0-10ms on same device)
        for port in DEFAULT_RELAY_PORT..=(DEFAULT_RELAY_PORT + 10) {
            let ep = format!("ws://127.0.0.1:{port}");
            if let Some(rooms) = probe_http_rooms("127.0.0.1", port) {
                for mut r in rooms {
                    if r.code == target_code {
                        r.endpoint = ep;
                        return Some(r);
                    }
                }
            }
        }

        // 2. Quick LAN UDP beacon listen (~220ms max, returns early when target code matches)
        if let Ok(sock) = UdpSocket::bind(("0.0.0.0", LAN_DISCOVERY_PORT)) {
            let _ = sock.set_read_timeout(Some(Duration::from_millis(120)));
            let mut buf = [0u8; 2048];
            let start = Instant::now();
            while start.elapsed() < Duration::from_millis(240) {
                match sock.recv(&mut buf) {
                    Ok(n) => {
                        if let Ok(pkt) = serde_json::from_slice::<LanBeaconPacket>(&buf[..n]) {
                            if pkt.magic == LanBeaconPacket::MAGIC && pkt.room.code == target_code {
                                return Some(pkt.room);
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
        }

        // 3. Configured online relay lookup (if any)
        if let Some(url) = relay_url {
            let trimmed = url.trim();
            if !trimmed.is_empty() {
                if let Ok(mut client) = NativeWsClient::connect(trimmed, 0x7E4A) {
                    let _ = client.send_client(&ClientNetMsg::ListRooms);
                    let start = Instant::now();
                    while start.elapsed() < Duration::from_millis(320) {
                        if let Ok(msgs) = client.poll() {
                            for m in msgs {
                                if let ServerNetMsg::RoomList { rooms } = m {
                                    if let Some(mut r) = rooms.into_iter().find(|r| r.code == target_code) {
                                        r.endpoint = trimmed.to_string();
                                        return Some(r);
                                    }
                                    return None;
                                }
                            }
                        }
                        thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        }

        None
    }

    pub fn scan_rooms_async(relay_url: Option<String>) -> Receiver<Vec<RoomCardInfo>> {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut found: Vec<RoomCardInfo> = Vec::new();
            let mut seen_codes: Vec<String> = Vec::new();
            let mut push_unique = |mut r: RoomCardInfo, fallback_ep: &str| {
                if r.endpoint.is_empty() || r.endpoint == "RELAY" {
                    r.endpoint = fallback_ep.to_string();
                }
                if !seen_codes.contains(&r.code) {
                    seen_codes.push(r.code.clone());
                    found.push(r);
                }
            };

            // 1. Fast HTTP `/room.json` probe across localhost ports 7788..=7798
            for port in DEFAULT_RELAY_PORT..=(DEFAULT_RELAY_PORT + 10) {
                let ep = format!("ws://127.0.0.1:{port}");
                if let Some(rooms) = probe_http_rooms("127.0.0.1", port) {
                    for mut r in rooms {
                        r.endpoint = ep.clone();
                        push_unique(r, &ep);
                    }
                }
            }

            // 2. If relay URL configured, query relay `ListRooms`
            if let Some(url) = relay_url {
                let trimmed = url.trim().to_string();
                if !trimmed.is_empty() {
                    if let Ok(mut client) = NativeWsClient::connect(&trimmed, 0x51A7) {
                        let _ = client.send_client(&ClientNetMsg::ListRooms);
                        let start = Instant::now();
                        while start.elapsed() < Duration::from_millis(260) {
                            if let Ok(msgs) = client.poll() {
                                for m in msgs {
                                    if let ServerNetMsg::RoomList { rooms } = m {
                                        for r in rooms {
                                            push_unique(r, &trimmed);
                                        }
                                        let _ = tx.send(found);
                                        return;
                                    }
                                }
                            }
                            thread::sleep(Duration::from_millis(12));
                        }
                    }
                }
            }

            // 3. Brief non-blocking UDP LAN beacon listen (`7789`) if port is free on this host
            if let Ok(sock) = UdpSocket::bind(("0.0.0.0", LAN_DISCOVERY_PORT)) {
                let _ = sock.set_read_timeout(Some(Duration::from_millis(180)));
                let mut buf = [0u8; 2048];
                let start = Instant::now();
                while start.elapsed() < Duration::from_millis(240) {
                    match sock.recv(&mut buf) {
                        Ok(n) => {
                            if let Ok(pkt) = serde_json::from_slice::<LanBeaconPacket>(&buf[..n]) {
                                if pkt.magic == LanBeaconPacket::MAGIC {
                                    let ep = pkt.room.endpoint.clone();
                                    push_unique(pkt.room, &ep);
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
            }

            let _ = tx.send(found);
        });
        rx
    }

    fn probe_http_rooms(host: &str, port: u16) -> Option<Vec<RoomCardInfo>> {
        let addr: std::net::SocketAddr = format!("{host}:{port}").parse().ok()?;
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(65)).ok()?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(120)));
        use std::io::Write;
        stream
            .write_all(b"GET /room.json HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .ok()?;
        let mut raw = Vec::new();
        let _ = stream.read_to_end(&mut raw);
        let text = String::from_utf8_lossy(&raw);
        let (_, body) = text.split_once("\r\n\r\n")?;
        let trimmed = body.trim();
        if trimmed.starts_with('[') {
            serde_json::from_str::<Vec<RoomCardInfo>>(trimmed).ok()
        } else if trimmed.starts_with('{') {
            serde_json::from_str::<RoomCardInfo>(trimmed).ok().map(|r| vec![r])
        } else {
            None
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::*;

    extern "C" {
        fn funtime_ws_connect(ptr: *const u8, len: usize) -> i32;
        fn funtime_ws_state() -> i32;
        fn funtime_ws_send(ptr: *const u8, len: usize) -> i32;
        fn funtime_ws_pop_len() -> i32;
        fn funtime_ws_pop_copy(ptr: *mut u8, cap: usize) -> i32;
        fn funtime_ws_close();
    }

    pub struct WasmWsClient {
        pending: Vec<String>,
        sent_hello: bool,
    }

    impl WasmWsClient {
        pub fn connect(url: &str, _seed: u64) -> Result<Self, String> {
            let bytes = url.trim().as_bytes();
            let rc = unsafe { funtime_ws_connect(bytes.as_ptr(), bytes.len()) };
            if rc < 0 {
                return Err("WEB SOCKET CONNECT FAILED".into());
            }
            Ok(Self {
                pending: Vec::new(),
                sent_hello: false,
            })
        }

        fn flush_pending(&mut self) {
            let state = unsafe { funtime_ws_state() };
            if state == 1 {
                self.sent_hello = true;
                for msg in self.pending.drain(..) {
                    let b = msg.as_bytes();
                    unsafe {
                        funtime_ws_send(b.as_ptr(), b.len());
                    }
                }
            }
        }

        pub fn send_client(&mut self, msg: &ClientNetMsg) -> Result<(), String> {
            let txt = serde_json::to_string(msg).map_err(|e| e.to_string())?;
            let state = unsafe { funtime_ws_state() };
            if state == 1 {
                let b = txt.as_bytes();
                unsafe {
                    funtime_ws_send(b.as_ptr(), b.len());
                }
                Ok(())
            } else if state == 0 {
                self.pending.push(txt);
                Ok(())
            } else {
                Err("WEBSOCKET DISCONNECTED".into())
            }
        }

        pub fn send_server_envelope(&mut self, msg: &ServerNetMsg) -> Result<(), String> {
            let txt = serde_json::to_string(msg).map_err(|e| e.to_string())?;
            let state = unsafe { funtime_ws_state() };
            if state == 1 {
                let b = txt.as_bytes();
                unsafe {
                    funtime_ws_send(b.as_ptr(), b.len());
                }
                Ok(())
            } else if state == 0 {
                self.pending.push(txt);
                Ok(())
            } else {
                Err("WEBSOCKET DISCONNECTED".into())
            }
        }

        pub fn poll(&mut self) -> Result<Vec<ServerNetMsg>, String> {
            let state = unsafe { funtime_ws_state() };
            if state == 2 || state < 0 {
                return Err("WEBSOCKET CLOSED OR FAILED".into());
            }
            if state == 1 && !self.pending.is_empty() {
                self.flush_pending();
            }
            let mut out = Vec::new();
            loop {
                let len = unsafe { funtime_ws_pop_len() };
                if len <= 0 {
                    break;
                }
                let mut buf = vec![0u8; len as usize];
                let copied = unsafe { funtime_ws_pop_copy(buf.as_mut_ptr(), buf.len()) };
                if copied > 0 {
                    buf.truncate(copied as usize);
                    if let Ok(txt) = String::from_utf8(buf) {
                        if let Ok(msg) = serde_json::from_str::<ServerNetMsg>(&txt) {
                            out.push(msg);
                        }
                    }
                }
            }
            Ok(out)
        }
    }

    impl Drop for WasmWsClient {
        fn drop(&mut self) {
            unsafe {
                funtime_ws_close();
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub type PlatformWsClient = platform::NativeWsClient;
#[cfg(target_arch = "wasm32")]
pub type PlatformWsClient = platform::WasmWsClient;

#[cfg(not(target_arch = "wasm32"))]
pub use platform::{scan_rooms_async, scan_rooms_sync_for_code};

#[cfg(not(target_arch = "wasm32"))]
pub use super::room_host::{detect_local_ipv4, DirectHostHandle, HostInbound};
