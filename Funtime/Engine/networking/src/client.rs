use funtime_common::{ClientNetMsg, ServerNetMsg};

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::*;
    use std::io::Read;
    use std::net::{Ipv4Addr, TcpStream, UdpSocket};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    use funtime_common::{LanBeaconPacket, RoomCardInfo, DEFAULT_RELAY_PORT, LAN_DISCOVERY_PORT};

    use super::super::nat::detect_all_local_ipv4s;
    use super::super::ws_rfc6455::{connect_ws_client, WsConn};

    pub struct NativeWsClient {
        conn: WsConn,
    }

    impl NativeWsClient {
        pub fn connect(url: &str, seed: u64) -> Result<Self, String> {
            let stream = connect_ws_client(url, Duration::from_millis(3200), seed)?;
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
            let _ = self.conn.maybe_keepalive(true);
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

    pub fn find_room_by_code_async(code: String, relay_url: Option<String>) -> Receiver<Option<RoomCardInfo>> {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let found = scan_rooms_sync_for_code(&code, relay_url.as_deref());
            let _ = tx.send(found);
        });
        rx
    }

    pub fn scan_rooms_sync_for_code(code: &str, relay_url: Option<&str>) -> Option<RoomCardInfo> {
        let target_code = funtime_common::sanitize_room_code(code);
        if target_code.is_empty() {
            return None;
        }

        // Phase 1: Parallel loopback probe (127.0.0.1:7788..=7798).
        // Finishes in ~1-5ms both when a local host matches and when all ports are closed,
        // avoiding unnecessary /24 LAN TCP sweeps or UDP port conflicts for same-machine hosts.
        {
            let (ltx, lrx) = mpsc::channel::<Option<RoomCardInfo>>();
            for port in DEFAULT_RELAY_PORT..=(DEFAULT_RELAY_PORT + 10) {
                let ltx_p = ltx.clone();
                let code_p = target_code.clone();
                thread::spawn(move || {
                    let ep = format!("ws://127.0.0.1:{port}");
                    if let Some(rooms) = probe_http_rooms_with_timeout("127.0.0.1", port, 200, 350)
                    {
                        for mut r in rooms {
                            if r.code == code_p {
                                r.endpoint = ep;
                                let _ = ltx_p.send(Some(r));
                                return;
                            }
                        }
                    }
                    let _ = ltx_p.send(None);
                });
            }
            drop(ltx);
            let deadline = Instant::now() + Duration::from_millis(450);
            for _ in 0..11 {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    break;
                }
                match lrx.recv_timeout(remaining) {
                    Ok(Some(room)) => return Some(room),
                    Ok(None) => continue,
                    Err(_) => break,
                }
            }
        }

        // Phase 2: Parallel discovery across LAN UDP beacon, /24 LAN TCP sweep, and Relay.
        // Note: `stop` is only set by this coordinator AFTER receiving `Some(room)`,
        // eliminating worker-vs-aggregator races.
        let (hit_tx, hit_rx) = mpsc::channel::<Option<RoomCardInfo>>();
        let stop = Arc::new(AtomicBool::new(false));
        let mut workers = 0usize;

        // 2a. LAN UDP beacon listener (480ms window catches 250ms beacons reliably)
        workers += 1;
        {
            let tx = hit_tx.clone();
            let code_c = target_code.clone();
            let stop_c = stop.clone();
            thread::spawn(move || {
                if let Ok(sock) = UdpSocket::bind(("0.0.0.0", LAN_DISCOVERY_PORT)) {
                    let _ = sock.set_read_timeout(Some(Duration::from_millis(120)));
                    let mut buf = [0u8; 2048];
                    let start = Instant::now();
                    while start.elapsed() < Duration::from_millis(520)
                        && !stop_c.load(Ordering::Relaxed)
                    {
                        match sock.recv(&mut buf) {
                            Ok(n) => {
                                if let Ok(pkt) = serde_json::from_slice::<LanBeaconPacket>(&buf[..n])
                                {
                                    if pkt.magic == LanBeaconPacket::MAGIC
                                        && pkt.room.code == code_c
                                    {
                                        let _ = tx.send(Some(pkt.room));
                                        return;
                                    }
                                }
                            }
                            Err(e)
                                if matches!(
                                    e.kind(),
                                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                                ) => {}
                            Err(_) => break,
                        }
                    }
                }
                let _ = tx.send(None);
            });
        }

        // 2b. Fast LAN /24 TCP `/room.json` sweep (works even when router/hotspot blocks UDP broadcasts!)
        workers += 1;
        {
            let tx = hit_tx.clone();
            let code_c = target_code.clone();
            let stop_c = stop.clone();
            thread::spawn(move || {
                let res = scan_lan_subnets_for_code(Some(&code_c), &stop_c)
                    .into_iter()
                    .next();
                let _ = tx.send(res);
            });
        }

        // 2c. Configured online relay lookup (if any)
        if let Some(url) = relay_url
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
        {
            workers += 1;
            let tx = hit_tx.clone();
            let code_c = target_code.clone();
            let stop_c = stop.clone();
            thread::spawn(move || {
                if let Ok(mut client) = NativeWsClient::connect(&url, 0x7E4A) {
                    let _ = client.send_client(&ClientNetMsg::ListRooms);
                    let start = Instant::now();
                    while start.elapsed() < Duration::from_millis(1800)
                        && !stop_c.load(Ordering::Relaxed)
                    {
                        if let Ok(msgs) = client.poll() {
                            for m in msgs {
                                if let ServerNetMsg::RoomList { rooms } = m {
                                    if let Some(mut r) = rooms.into_iter().find(|r| r.code == code_c)
                                    {
                                        r.endpoint = url;
                                        let _ = tx.send(Some(r));
                                        return;
                                    }
                                    let _ = tx.send(None);
                                    return;
                                }
                            }
                        }
                        thread::sleep(Duration::from_millis(15));
                    }
                }
                let _ = tx.send(None);
            });
        }

        drop(hit_tx);
        let deadline = Instant::now() + Duration::from_millis(2400);
        for _ in 0..workers {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match hit_rx.recv_timeout(remaining) {
                Ok(Some(room)) => {
                    stop.store(true, Ordering::Relaxed);
                    return Some(room);
                }
                Ok(None) => continue,
                Err(_) => break,
            }
        }
        stop.store(true, Ordering::Relaxed);
        None
    }

    pub fn scan_rooms_async(relay_url: Option<String>) -> Receiver<Vec<RoomCardInfo>> {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let (part_tx, part_rx) = mpsc::channel::<Vec<RoomCardInfo>>();
            let mut expected = 3usize;

            // Worker A: Localhost HTTP `/room.json` (parallel across ports 7788..=7798)
            let ptx_a = part_tx.clone();
            thread::spawn(move || {
                let (ltx, lrx) = mpsc::channel();
                for port in DEFAULT_RELAY_PORT..=(DEFAULT_RELAY_PORT + 10) {
                    let ltx_p = ltx.clone();
                    thread::spawn(move || {
                        let ep = format!("ws://127.0.0.1:{port}");
                        let mut found = Vec::new();
                        if let Some(rooms) = probe_http_rooms("127.0.0.1", port) {
                            for mut r in rooms {
                                r.endpoint = ep.clone();
                                found.push(r);
                            }
                        }
                        let _ = ltx_p.send(found);
                    });
                }
                drop(ltx);
                let mut local = Vec::new();
                for _ in 0..11 {
                    if let Ok(mut batch) = lrx.recv_timeout(Duration::from_millis(120)) {
                        local.append(&mut batch);
                    }
                }
                let _ = ptx_a.send(local);
            });

            // Worker B: LAN UDP beacon listen (`7789`, 520ms window catches 250ms beacons)
            let ptx_b = part_tx.clone();
            thread::spawn(move || {
                let mut lan = Vec::new();
                if let Ok(sock) = UdpSocket::bind(("0.0.0.0", LAN_DISCOVERY_PORT)) {
                    let _ = sock.set_read_timeout(Some(Duration::from_millis(120)));
                    let mut buf = [0u8; 2048];
                    let start = Instant::now();
                    while start.elapsed() < Duration::from_millis(520) {
                        match sock.recv(&mut buf) {
                            Ok(n) => {
                                if let Ok(pkt) = serde_json::from_slice::<LanBeaconPacket>(&buf[..n]) {
                                    if pkt.magic == LanBeaconPacket::MAGIC {
                                        lan.push(pkt.room);
                                    }
                                }
                            }
                            Err(e)
                                if matches!(
                                    e.kind(),
                                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                                ) => {}
                            Err(_) => break,
                        }
                    }
                }
                let _ = ptx_b.send(lan);
            });

            // Worker C: Fast LAN /24 TCP `/room.json` sweep (catches Wi-Fi/hotspot rooms even if UDP blocked)
            let ptx_c = part_tx.clone();
            thread::spawn(move || {
                let stop = Arc::new(AtomicBool::new(false));
                let tcp_lan = scan_lan_subnets_for_code(None, &stop);
                let _ = ptx_c.send(tcp_lan);
            });

            // Worker D: Online Relay `ListRooms` (up to 2.2s for real internet RTT)
            if let Some(url) = relay_url.filter(|u| !u.trim().is_empty()) {
                expected += 1;
                let ptx_d = part_tx.clone();
                thread::spawn(move || {
                    let trimmed = url.trim().to_string();
                    let mut online = Vec::new();
                    if let Ok(mut client) = NativeWsClient::connect(&trimmed, 0x51A7) {
                        let _ = client.send_client(&ClientNetMsg::ListRooms);
                        let start = Instant::now();
                        while start.elapsed() < Duration::from_millis(2200) {
                            if let Ok(msgs) = client.poll() {
                                for m in msgs {
                                    if let ServerNetMsg::RoomList { rooms } = m {
                                        for mut r in rooms {
                                            if r.endpoint.is_empty() || r.endpoint == "RELAY" {
                                                r.endpoint = trimmed.clone();
                                            }
                                            online.push(r);
                                        }
                                        let _ = ptx_d.send(online);
                                        return;
                                    }
                                }
                            }
                            thread::sleep(Duration::from_millis(15));
                        }
                    }
                    let _ = ptx_d.send(online);
                });
            }

            drop(part_tx);
            let mut found: Vec<RoomCardInfo> = Vec::new();
            let mut seen_codes: Vec<String> = Vec::new();
            for _ in 0..expected {
                if let Ok(batch) = part_rx.recv_timeout(Duration::from_millis(3200)) {
                    for r in batch {
                        if !seen_codes.contains(&r.code) {
                            seen_codes.push(r.code.clone());
                            found.push(r);
                        }
                    }
                }
            }
            let _ = tx.send(found);
        });
        rx
    }

    fn scan_lan_subnets_for_code(target_code: Option<&str>, stop: &Arc<AtomicBool>) -> Vec<RoomCardInfo> {
        let local_ips: Vec<Ipv4Addr> = detect_all_local_ipv4s()
            .into_iter()
            .filter(|ip| ip.is_private())
            .take(2)
            .collect();
        if local_ips.is_empty() {
            return Vec::new();
        }
        let mut hosts: Vec<Ipv4Addr> = Vec::new();
        for self_ip in local_ips {
            let o = self_ip.octets();
            for last in 1..=254u8 {
                if last == o[3] {
                    continue;
                }
                let cand = Ipv4Addr::new(o[0], o[1], o[2], last);
                if !hosts.contains(&cand) {
                    hosts.push(cand);
                }
            }
        }
        let chunk_count = 32usize.min(hosts.len().max(1));
        let chunk_size = hosts.len().div_ceil(chunk_count);
        let (tx, rx) = mpsc::channel();
        let local_found = Arc::new(AtomicBool::new(false));

        for chunk in hosts.chunks(chunk_size) {
            if stop.load(Ordering::Relaxed) || local_found.load(Ordering::Relaxed) {
                break;
            }
            let ips = chunk.to_vec();
            let tx_c = tx.clone();
            let code_opt = target_code.map(str::to_string);
            let global_stop = Arc::clone(stop);
            let found_flag = Arc::clone(&local_found);
            thread::spawn(move || {
                let mut found = Vec::new();
                for ip in ips {
                    if global_stop.load(Ordering::Relaxed) || found_flag.load(Ordering::Relaxed) {
                        break;
                    }
                    let ip_s = ip.to_string();
                    if let Some(rooms) = probe_http_rooms(&ip_s, DEFAULT_RELAY_PORT) {
                        let ep = format!("ws://{ip_s}:{DEFAULT_RELAY_PORT}");
                        for mut r in rooms {
                            r.endpoint = ep.clone();
                            let matches = code_opt.as_deref().is_none_or(|c| r.code == c);
                            if matches {
                                found.push(r);
                            }
                        }
                        if code_opt.is_some() && !found.is_empty() {
                            found_flag.store(true, Ordering::Relaxed);
                            break;
                        }
                    }
                }
                let _ = tx_c.send(found);
            });
        }
        drop(tx);

        let mut out = Vec::new();
        for batch in rx {
            for r in batch {
                out.push(r);
                if target_code.is_some() {
                    return out;
                }
            }
        }
        out
    }

    fn probe_http_rooms(host: &str, port: u16) -> Option<Vec<RoomCardInfo>> {
        probe_http_rooms_with_timeout(host, port, 65, 160)
    }

    fn probe_http_rooms_with_timeout(
        host: &str,
        port: u16,
        connect_ms: u64,
        read_ms: u64,
    ) -> Option<Vec<RoomCardInfo>> {
        let addr: std::net::SocketAddr = format!("{host}:{port}").parse().ok()?;
        let mut stream =
            TcpStream::connect_timeout(&addr, Duration::from_millis(connect_ms)).ok()?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(read_ms)));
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
        fn funtime_ws_state(id: i32) -> i32;
        fn funtime_ws_send(id: i32, ptr: *const u8, len: usize) -> i32;
        fn funtime_ws_pop_len(id: i32) -> i32;
        fn funtime_ws_pop_copy(id: i32, ptr: *mut u8, cap: usize) -> i32;
        fn funtime_ws_close(id: i32);
        fn funtime_web_get_config(key_ptr: *const u8, key_len: usize, out_ptr: *mut u8, out_cap: usize) -> i32;
        fn funtime_web_set_config(key_ptr: *const u8, key_len: usize, val_ptr: *const u8, val_len: usize);
    }

    pub fn web_get_config(key: &str) -> Option<String> {
        let mut buf = [0u8; 512];
        let kb = key.as_bytes();
        let n = unsafe { funtime_web_get_config(kb.as_ptr(), kb.len(), buf.as_mut_ptr(), buf.len()) };
        if n > 0 {
            String::from_utf8(buf[..n as usize].to_vec()).ok().filter(|s| !s.trim().is_empty())
        } else {
            None
        }
    }

    pub fn web_set_config(key: &str, val: &str) {
        let kb = key.as_bytes();
        let vb = val.as_bytes();
        unsafe {
            funtime_web_set_config(kb.as_ptr(), kb.len(), vb.as_ptr(), vb.len());
        }
    }

    pub struct WasmWsClient {
        conn_id: i32,
        pending: Vec<String>,
    }

    impl WasmWsClient {
        pub fn connect(url: &str, _seed: u64) -> Result<Self, String> {
            let bytes = url.trim().as_bytes();
            let conn_id = unsafe { funtime_ws_connect(bytes.as_ptr(), bytes.len()) };
            if conn_id <= 0 {
                return Err("WEB SOCKET CONNECT FAILED".into());
            }
            Ok(Self {
                conn_id,
                pending: Vec::new(),
            })
        }

        fn flush_pending(&mut self) {
            let state = unsafe { funtime_ws_state(self.conn_id) };
            if state == 1 {
                for msg in self.pending.drain(..) {
                    let b = msg.as_bytes();
                    unsafe {
                        funtime_ws_send(self.conn_id, b.as_ptr(), b.len());
                    }
                }
            }
        }

        pub fn send_client(&mut self, msg: &ClientNetMsg) -> Result<(), String> {
            let txt = serde_json::to_string(msg).map_err(|e| e.to_string())?;
            let state = unsafe { funtime_ws_state(self.conn_id) };
            if state == 1 {
                let b = txt.as_bytes();
                unsafe {
                    funtime_ws_send(self.conn_id, b.as_ptr(), b.len());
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
            let state = unsafe { funtime_ws_state(self.conn_id) };
            if state == 1 {
                let b = txt.as_bytes();
                unsafe {
                    funtime_ws_send(self.conn_id, b.as_ptr(), b.len());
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
            let state = unsafe { funtime_ws_state(self.conn_id) };
            if state == 2 || state < 0 {
                return Err("WEBSOCKET CLOSED OR FAILED".into());
            }
            if state == 1 && !self.pending.is_empty() {
                self.flush_pending();
            }
            let mut out = Vec::new();
            loop {
                let len = unsafe { funtime_ws_pop_len(self.conn_id) };
                if len <= 0 {
                    break;
                }
                let mut buf = vec![0u8; len as usize];
                let copied = unsafe { funtime_ws_pop_copy(self.conn_id, buf.as_mut_ptr(), buf.len()) };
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
            if self.conn_id > 0 {
                unsafe {
                    funtime_ws_close(self.conn_id);
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub type PlatformWsClient = platform::NativeWsClient;
#[cfg(target_arch = "wasm32")]
pub type PlatformWsClient = platform::WasmWsClient;

#[cfg(not(target_arch = "wasm32"))]
pub use platform::{find_room_by_code_async, scan_rooms_async, scan_rooms_sync_for_code};

#[cfg(target_arch = "wasm32")]
pub use platform::{web_get_config, web_set_config};
