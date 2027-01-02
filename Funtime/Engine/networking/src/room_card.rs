use funtime_common::{sanitize_room_code, RoomCardInfo, DEFAULT_RELAY_PORT};

/// Parsed destination when a player enters a Room Code, portable Room Card, or URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoomJoinTarget {
    /// Short 4-to-6 character code (resolved via localhost, LAN UDP, or configured Relay).
    CodeOnly { code: String },
    /// Code + explicit host/endpoint (`K7M2@203.0.113.5:7788`, `FT-K7M2@ws://host:7788`, etc.).
    CodeAtEndpoint { code: String, endpoint: String },
    /// Direct server/host endpoint without code (`ws://...`, `203.0.113.5:7788`).
    DirectEndpoint { endpoint: String },
}

/// Resolves an optional online WebSocket relay URL from env (`FUNTIME_WS_RELAY_URL`, `FUNTIME_RELAY_URL`)
/// or build-time `vars.FUNTIME_RELAY_URL`.
pub fn configured_relay_url() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(rt) = std::env::var("FUNTIME_WS_RELAY_URL") {
            if let Some(norm) = normalize_relay_url(&rt, false) {
                return Some(norm);
            }
        }
        if let Ok(rt) = std::env::var("FUNTIME_RELAY_URL") {
            if let Some(norm) = normalize_relay_url(&rt, false) {
                return Some(norm);
            }
        }
        if let Some(ct) = option_env!("FUNTIME_WS_RELAY_URL") {
            if let Some(norm) = normalize_relay_url(ct, false) {
                return Some(norm);
            }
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
        } else if let Some(rest) = trimmed.strip_prefix("https://") {
            Some(format!("wss://{rest}"))
        } else if let Some(rest) = trimmed.strip_prefix("http://") {
            Some(format!("ws://{rest}"))
        } else {
            Some(format!("wss://{trimmed}"))
        }
    } else if let Some(host_rest) = trimmed
        .strip_prefix("wss://")
        .or_else(|| trimmed.strip_prefix("https://"))
    {
        let host = host_rest.split('/').next().unwrap_or(host_rest);
        let host = host.strip_suffix(":443").unwrap_or(host);
        if host.contains(':') {
            Some(format!("ws://{host}"))
        } else {
            Some(format!("ws://{host}:{DEFAULT_RELAY_PORT}"))
        }
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        let host = rest.split('/').next().unwrap_or(rest);
        if host.contains(':') {
            Some(format!("ws://{host}"))
        } else {
            Some(format!("ws://{host}:{DEFAULT_RELAY_PORT}"))
        }
    } else if trimmed.starts_with("ws://") {
        let rest = trimmed.strip_prefix("ws://").unwrap_or(trimmed);
        let (hp, path) = match rest.find('/') {
            Some(idx) => (&rest[..idx], &rest[idx..]),
            None => (rest, ""),
        };
        if hp.contains(':') {
            Some(format!("ws://{hp}{path}"))
        } else {
            Some(format!("ws://{hp}:{DEFAULT_RELAY_PORT}{path}"))
        }
    } else if trimmed.contains(':') {
        Some(format!("ws://{trimmed}"))
    } else {
        Some(format!("ws://{trimmed}:{DEFAULT_RELAY_PORT}"))
    }
}

/// Parses a Room Code, portable Room Card (`K7M2@ip:port`, `FT-K7M2@ws://...`), or URL.
pub fn parse_room_target(raw: &str, is_wasm: bool) -> Option<RoomJoinTarget> {
    let mut text = raw.trim();
    if text.is_empty() {
        return None;
    }
    // Strip friendly share prefixes like "FT-" or "FUNTIME:"
    if let Some(rest) = text
        .strip_prefix("FUNTIME:")
        .or_else(|| text.strip_prefix("funtime:"))
        .or_else(|| text.strip_prefix("FT-"))
        .or_else(|| text.strip_prefix("ft-"))
    {
        text = rest.trim();
    }

    if let Some((left, right)) = text.split_once('@') {
        let code = sanitize_room_code(left);
        if let Some(ep) = normalize_relay_url(right, is_wasm) {
            if !code.is_empty() {
                return Some(RoomJoinTarget::CodeAtEndpoint { code, endpoint: ep });
            }
            return Some(RoomJoinTarget::DirectEndpoint { endpoint: ep });
        }
    }

    if text.contains("://") || text.contains('.') || text.contains(':') {
        if let Some(ep) = normalize_relay_url(text, is_wasm) {
            return Some(RoomJoinTarget::DirectEndpoint { endpoint: ep });
        }
    }

    let code = sanitize_room_code(text);
    if code.is_empty() {
        None
    } else {
        Some(RoomJoinTarget::CodeOnly { code })
    }
}

/// Formats a compact, shareable Room Card string that works from anywhere.
/// - On the built-in relay (`RELAY` / matching relay), sharing the 4-letter `code` suffices.
/// - On Direct Internet (UPnP/STUN) or custom server, includes `CODE@host:port` so any friend anywhere can paste & join.
pub fn format_room_card_share(room: &RoomCardInfo, configured_relay: Option<&str>) -> String {
    if let Some(pub_ep) = room.public_endpoint.as_deref() {
        let clean = strip_ws_scheme(pub_ep);
        if !clean.is_empty() {
            return format!("{}@{}", room.code, clean);
        }
    }
    if room.endpoint == "RELAY" || configured_relay.is_some_and(|r| r == room.endpoint) {
        return room.code.clone();
    }
    let clean = strip_ws_scheme(&room.endpoint);
    if clean.is_empty() || clean.starts_with("127.0.0.1") {
        room.code.clone()
    } else {
        format!("{}@{}", room.code, clean)
    }
}

fn strip_ws_scheme(ep: &str) -> &str {
    ep.trim()
        .strip_prefix("ws://")
        .or_else(|| ep.trim().strip_prefix("wss://"))
        .unwrap_or(ep.trim())
        .trim_end_matches('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_codes_portable_cards_and_direct_urls() {
        assert_eq!(
            parse_room_target("k7m2", false),
            Some(RoomJoinTarget::CodeOnly {
                code: "K7M2".into()
            })
        );
        assert_eq!(
            parse_room_target("FT-k7m2@203.0.113.5:7788", false),
            Some(RoomJoinTarget::CodeAtEndpoint {
                code: "K7M2".into(),
                endpoint: "ws://203.0.113.5:7788".into(),
            })
        );
        assert_eq!(
            parse_room_target("K7M2@wss://relay.example.com", false),
            Some(RoomJoinTarget::CodeAtEndpoint {
                code: "K7M2".into(),
                endpoint: "ws://relay.example.com:7788".into(),
            })
        );
        assert_eq!(
            parse_room_target("K7M2@wss://relay.example.com", true),
            Some(RoomJoinTarget::CodeAtEndpoint {
                code: "K7M2".into(),
                endpoint: "wss://relay.example.com".into(),
            })
        );
        assert_eq!(
            parse_room_target("wss://funtime-relay.fly.dev:443", false),
            Some(RoomJoinTarget::DirectEndpoint {
                endpoint: "ws://funtime-relay.fly.dev:7788".into(),
            })
        );
    }
}
