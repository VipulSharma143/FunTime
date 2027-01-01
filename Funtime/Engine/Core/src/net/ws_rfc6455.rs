use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// Pure-Rust FIPS 180-4 SHA-1 used exclusively for RFC 6455 `Sec-WebSocket-Accept` computation.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            let j = i * 4;
            w[i] = u32::from_be_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn compute_ws_accept(key: &str) -> String {
    let mut combined = Vec::with_capacity(key.len() + WS_GUID.len());
    combined.extend_from_slice(key.trim().as_bytes());
    combined.extend_from_slice(WS_GUID.as_bytes());
    base64_encode(&sha1(&combined))
}

pub enum HandshakeResult {
    WebSocket,
    HttpJsonRoomProbe,
}

/// Performs server-side HTTP -> RFC 6455 WebSocket upgrade, or detects `GET /room.json` probes.
pub fn server_handshake(stream: &mut TcpStream, room_json_provider: Option<&str>) -> io::Result<HandshakeResult> {
    stream.set_nonblocking(false)?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));

    let mut req = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    while req.len() < 8192 {
        match stream.read(&mut byte) {
            Ok(0) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "eof")),
            Ok(_) => {
                req.push(byte[0]);
                if req.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
            Err(e) => return Err(e),
        }
    }

    let req_str = String::from_utf8_lossy(&req);
    let first_line = req_str.lines().next().unwrap_or("");
    if first_line.starts_with("GET /room.json") || first_line.starts_with("GET /rooms.json") {
        let body = room_json_provider.unwrap_or("[]");
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(resp.as_bytes())?;
        let _ = stream.flush();
        return Ok(HandshakeResult::HttpJsonRoomProbe);
    }

    let is_ws_upgrade = req_str.lines().skip(1).any(|l| {
        l.split_once(':')
            .is_some_and(|(k, v)| k.trim().eq_ignore_ascii_case("upgrade") && v.to_ascii_lowercase().contains("websocket"))
    });
    if !is_ws_upgrade && (first_line.starts_with("GET / ") || first_line.starts_with("GET /health")) {
        let resp = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
        stream.write_all(resp.as_bytes())?;
        let _ = stream.flush();
        return Ok(HandshakeResult::HttpJsonRoomProbe);
    }

    let mut key: Option<String> = None;
    for line in req_str.lines().skip(1) {
        if let Some((name, val)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("sec-websocket-key") {
                key = Some(val.trim().to_string());
                break;
            }
        }
    }
    let Some(ws_key) = key else {
        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
        return Err(io::Error::new(io::ErrorKind::InvalidData, "missing Sec-WebSocket-Key"));
    };

    let accept = compute_ws_accept(&ws_key);
    let resp = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    stream.write_all(resp.as_bytes())?;
    stream.flush()?;
    stream.set_nonblocking(true)?;
    let _ = stream.set_nodelay(true);
    Ok(HandshakeResult::WebSocket)
}

/// Parses `ws://host:port[/path]` or `host:port` into `(host_port, host_header, path)`.
pub fn parse_ws_url(url: &str) -> Result<(String, String, String), String> {
    let trimmed = url.trim();
    if trimmed.starts_with("wss://") {
        return Err("WSS:// TLS REQUIRES WEB BROWSER EDITION; USE WS:// ON NATIVE LAN/RELAY".into());
    }
    let rest = trimmed.strip_prefix("ws://").unwrap_or(trimmed);
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let hp = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:7788")
    };
    Ok((hp.clone(), hp, path.to_string()))
}

pub fn connect_ws_client(url: &str, timeout: Duration, nonce_seed: u64) -> Result<TcpStream, String> {
    let (host_port, host_hdr, path) = parse_ws_url(url)?;
    let addrs: Vec<SocketAddr> = host_port
        .to_socket_addrs()
        .map_err(|e| format!("DNS/ADDR ERROR: {e}"))?
        .collect();
    let addr = *addrs.first().ok_or_else(|| "NO RESOLVED ADDRESS".to_string())?;
    let mut stream = TcpStream::connect_timeout(&addr, timeout)
        .map_err(|e| format!("CONNECT FAILED ({host_port}): {e}"))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let mut nonce = [0u8; 16];
    let mut s = nonce_seed ^ 0xA5A5_5A5A_1234_9876;
    for b in &mut nonce {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        *b = (s >> 40) as u8;
    }
    let key = base64_encode(&nonce);
    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host_hdr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("HANDSHAKE SEND FAILED: {e}"))?;

    let mut resp = Vec::with_capacity(512);
    let mut byte = [0u8; 1];
    while resp.len() < 4096 {
        match stream.read(&mut byte) {
            Ok(0) => return Err("SERVER CLOSED HANDSHAKE".into()),
            Ok(_) => {
                resp.push(byte[0]);
                if resp.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
            Err(e) => return Err(format!("HANDSHAKE RECV FAILED: {e}")),
        }
    }
    let text = String::from_utf8_lossy(&resp);
    let first = text.lines().next().unwrap_or("");
    if !first.contains("101") {
        return Err(format!("WS UPGRADE REJECTED: {first}"));
    }
    stream
        .set_nonblocking(true)
        .map_err(|e| format!("NONBLOCKING FAILED: {e}"))?;
    let _ = stream.set_nodelay(true);
    Ok(stream)
}

#[derive(Debug, PartialEq, Eq)]
pub enum WsStreamErr {
    Closed,
    Io(String),
}

/// Non-blocking RFC 6455 frame buffer handling partial reads & partial writes safely.
pub struct WsConn {
    stream: TcpStream,
    read_buf: Vec<u8>,
    write_buf: Vec<u8>,
    mask_state: u32,
}

impl WsConn {
    pub fn new(stream: TcpStream, mask_client: bool) -> Self {
        Self {
            stream,
            read_buf: Vec::with_capacity(4096),
            write_buf: Vec::with_capacity(4096),
            mask_state: if mask_client { 0x51A7_E1D9 } else { 0 },
        }
    }

    pub fn queue_text(&mut self, text: &str, masked: bool) {
        self.queue_frame(0x1, text.as_bytes(), masked);
    }

    fn queue_frame(&mut self, opcode: u8, payload: &[u8], masked: bool) {
        let len = payload.len();
        self.write_buf.push(0x80 | (opcode & 0x0F));
        let mask_bit = if masked { 0x80 } else { 0x00 };
        if len < 126 {
            self.write_buf.push(mask_bit | (len as u8));
        } else if len <= 65535 {
            self.write_buf.push(mask_bit | 126);
            self.write_buf.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            self.write_buf.push(mask_bit | 127);
            self.write_buf.extend_from_slice(&(len as u64).to_be_bytes());
        }
        if masked {
            self.mask_state = self.mask_state.wrapping_mul(1664525).wrapping_add(1013904223);
            let mask = self.mask_state.to_be_bytes();
            self.write_buf.extend_from_slice(&mask);
            for (i, &b) in payload.iter().enumerate() {
                self.write_buf.push(b ^ mask[i & 3]);
            }
        } else {
            self.write_buf.extend_from_slice(payload);
        }
    }

    pub fn flush(&mut self) -> Result<(), WsStreamErr> {
        while !self.write_buf.is_empty() {
            match self.stream.write(&self.write_buf) {
                Ok(0) => return Err(WsStreamErr::Closed),
                Ok(n) => {
                    self.write_buf.drain(0..n);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(WsStreamErr::Io(e.to_string())),
            }
        }
        Ok(())
    }

    pub fn poll_messages(&mut self, server_side_reply_unmasked: bool) -> Result<Vec<String>, WsStreamErr> {
        let mut tmp = [0u8; 4096];
        loop {
            match self.stream.read(&mut tmp) {
                Ok(0) => return Err(WsStreamErr::Closed),
                Ok(n) => {
                    self.read_buf.extend_from_slice(&tmp[..n]);
                    if self.read_buf.len() > 2 * 1024 * 1024 {
                        return Err(WsStreamErr::Io("WS FRAME BUFFER OVERFLOW".into()));
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(WsStreamErr::Io(e.to_string())),
            }
        }

        let mut out = Vec::new();
        loop {
            if self.read_buf.len() < 2 {
                break;
            }
            let b0 = self.read_buf[0];
            let b1 = self.read_buf[1];
            let opcode = b0 & 0x0F;
            let masked = (b1 & 0x80) != 0;
            let mut idx = 2usize;
            let len_code = (b1 & 0x7F) as usize;
            let payload_len = if len_code < 126 {
                len_code
            } else if len_code == 126 {
                if self.read_buf.len() < 4 {
                    break;
                }
                idx = 4;
                u16::from_be_bytes([self.read_buf[2], self.read_buf[3]]) as usize
            } else {
                if self.read_buf.len() < 10 {
                    break;
                }
                idx = 10;
                u64::from_be_bytes([
                    self.read_buf[2], self.read_buf[3], self.read_buf[4], self.read_buf[5],
                    self.read_buf[6], self.read_buf[7], self.read_buf[8], self.read_buf[9],
                ]) as usize
            };

            let mask_len = if masked { 4 } else { 0 };
            let total_len = idx + mask_len + payload_len;
            if self.read_buf.len() < total_len {
                break;
            }

            let mut payload = self.read_buf[idx + mask_len..total_len].to_vec();
            if masked {
                let mask = [
                    self.read_buf[idx],
                    self.read_buf[idx + 1],
                    self.read_buf[idx + 2],
                    self.read_buf[idx + 3],
                ];
                for (i, b) in payload.iter_mut().enumerate() {
                    *b ^= mask[i & 3];
                }
            }
            self.read_buf.drain(0..total_len);

            match opcode {
                0x8 => return Err(WsStreamErr::Closed),
                0x9 => {
                    // Auto-respond PONG
                    self.queue_frame(0xA, &payload, !server_side_reply_unmasked);
                }
                0xA => {}
                0x1 | 0x2 | 0x0 => {
                    if let Ok(s) = String::from_utf8(payload) {
                        out.push(s);
                    }
                }
                _ => {}
            }
        }
        self.flush()?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6455_accept_vector_matches_spec() {
        assert_eq!(
            compute_ws_accept("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }
}
