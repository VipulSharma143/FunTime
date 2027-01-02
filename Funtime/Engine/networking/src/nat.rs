use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use funtime_common::LAN_DISCOVERY_PORT;

#[derive(Debug, Clone)]
pub struct UpnpLease {
    pub host_port: String,
    pub control_path: String,
    pub service_type: String,
    pub external_port: u16,
    pub external_ip: Ipv4Addr,
}

impl UpnpLease {
    pub fn unmap(&self) {
        let body = format!(
            "<?xml version=\"1.0\"?>\
             <s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" \
             s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
             <s:Body><u:DeletePortMapping xmlns:u=\"{}\">\
             <NewRemoteHost></NewRemoteHost>\
             <NewExternalPort>{}</NewExternalPort>\
             <NewProtocol>TCP</NewProtocol>\
             </u:DeletePortMapping></s:Body></s:Envelope>",
            self.service_type, self.external_port
        );
        let _ = soap_post(
            &self.host_port,
            &self.control_path,
            &format!("{}#DeletePortMapping", self.service_type),
            &body,
        );
    }
}

#[derive(Debug, Clone)]
pub struct NatProbeResult {
    pub public_ip: Option<Ipv4Addr>,
    pub upnp_lease: Option<UpnpLease>,
}

/// Detects the preferred local LAN IPv4 address (skipping loopback/link-local when possible).
pub fn detect_local_ipv4() -> Option<Ipv4Addr> {
    detect_all_local_ipv4s().into_iter().next()
}

/// Detects active local IPv4 addresses across Wi-Fi, hotspot, Ethernet, and default routes.
pub fn detect_all_local_ipv4s() -> Vec<Ipv4Addr> {
    let mut found: Vec<Ipv4Addr> = Vec::new();
    for target in [
        "192.0.2.1:80",
        "8.8.8.8:80",
        "192.168.1.1:80",
        "192.168.0.1:80",
        "192.168.43.1:80",  // Android hotspot
        "192.168.137.1:80", // Windows Mobile Hotspot
        "172.20.10.1:80",   // iOS hotspot
        "10.0.0.1:80",
    ] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(target).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    if let IpAddr::V4(v4) = addr.ip() {
                        if !v4.is_loopback()
                            && !v4.is_unspecified()
                            && !v4.is_link_local()
                            && !found.contains(&v4)
                        {
                            found.push(v4);
                        }
                    }
                }
            }
        }
    }
    found.sort_by_key(|ip| if ip.is_private() { 0 } else { 1 });
    found
}

/// Returns UDP broadcast targets covering global broadcast, local `/24` directed broadcast, and loopback.
pub fn lan_broadcast_addrs(local_ip: Option<Ipv4Addr>) -> Vec<SocketAddr> {
    let slice: Vec<Ipv4Addr> = local_ip.into_iter().collect();
    lan_broadcast_addrs_all(&slice)
}

/// Returns UDP broadcast targets for all local IPv4 interfaces plus `255.255.255.255` and `127.0.0.1`.
pub fn lan_broadcast_addrs_all(local_ips: &[Ipv4Addr]) -> Vec<SocketAddr> {
    let mut out = vec![
        SocketAddr::from(([255, 255, 255, 255], LAN_DISCOVERY_PORT)),
        SocketAddr::from(([127, 0, 0, 1], LAN_DISCOVERY_PORT)),
    ];
    for ip in local_ips {
        let o = ip.octets();
        let directed = SocketAddr::from(([o[0], o[1], o[2], 255], LAN_DISCOVERY_PORT));
        if !out.contains(&directed) {
            out.push(directed);
        }
    }
    out
}

/// Spawns a non-blocking background NAT/UPnP + STUN probe so room hosting starts instantaneously
/// and upgrades the Room Card to a public Internet endpoint whenever possible.
pub fn probe_and_map_nat_async(local_ip: Option<Ipv4Addr>, port: u16) -> Receiver<NatProbeResult> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("funtime-nat-probe".into())
        .spawn(move || {
            let mut upnp_lease = None;
            let mut public_ip = None;
            if let Some(ip) = local_ip {
                if let Some(lease) = try_upnp_map_port(ip, port) {
                    public_ip = Some(lease.external_ip);
                    upnp_lease = Some(lease);
                }
            }
            if public_ip.is_none() {
                public_ip = query_stun_public_ipv4();
            }
            let _ = tx.send(NatProbeResult {
                public_ip,
                upnp_lease,
            });
        })
        .ok();
    rx
}

/// Pure-Rust RFC 5389 STUN Binding Request over UDP to discover public IPv4.
pub fn query_stun_public_ipv4() -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = sock.set_read_timeout(Some(Duration::from_millis(550)));
    let txn_id = [0x46, 0x55, 0x4E, 0x54, 0x49, 0x4D, 0x45, 0x31, 0x32, 0x33, 0x34, 0x35];
    let req = build_stun_binding_request(txn_id);

    for server in ["stun.l.google.com:19302", "stun.cloudflare.com:3478"] {
        let Ok(mut addrs) = server.to_socket_addrs() else {
            continue;
        };
        let Some(addr) = addrs.find(|a| a.is_ipv4()) else {
            continue;
        };
        if sock.send_to(&req, addr).is_err() {
            continue;
        }
        let mut buf = [0u8; 512];
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            if let Some(ip) = parse_stun_binding_response(&buf[..n], txn_id) {
                return Some(ip);
            }
        }
    }
    None
}

pub(crate) fn build_stun_binding_request(txn_id: [u8; 12]) -> [u8; 20] {
    let mut pkt = [0u8; 20];
    pkt[0..2].copy_from_slice(&0x0001u16.to_be_bytes()); // Binding Request
    pkt[2..4].copy_from_slice(&0x0000u16.to_be_bytes()); // Length 0
    pkt[4..8].copy_from_slice(&0x2112_A442u32.to_be_bytes()); // Magic cookie
    pkt[8..20].copy_from_slice(&txn_id);
    pkt
}

pub(crate) fn parse_stun_binding_response(pkt: &[u8], expected_txn: [u8; 12]) -> Option<Ipv4Addr> {
    if pkt.len() < 20 {
        return None;
    }
    let msg_type = u16::from_be_bytes([pkt[0], pkt[1]]);
    let msg_len = u16::from_be_bytes([pkt[2], pkt[3]]) as usize;
    let cookie = u32::from_be_bytes([pkt[4], pkt[5], pkt[6], pkt[7]]);
    if msg_type != 0x0101 || cookie != 0x2112_A442 || pkt[8..20] != expected_txn {
        return None;
    }
    let end = (20 + msg_len).min(pkt.len());
    let mut idx = 20usize;
    let mut mapped_fallback: Option<Ipv4Addr> = None;

    while idx + 4 <= end {
        let attr_type = u16::from_be_bytes([pkt[idx], pkt[idx + 1]]);
        let attr_len = u16::from_be_bytes([pkt[idx + 2], pkt[idx + 3]]) as usize;
        idx += 4;
        if idx + attr_len > end {
            break;
        }
        let val = &pkt[idx..idx + attr_len];
        if attr_type == 0x0020 && attr_len >= 8 && val[1] == 0x01 {
            // XOR-MAPPED-ADDRESS IPv4
            let raw_ip = u32::from_be_bytes([val[4], val[5], val[6], val[7]]);
            let ip = Ipv4Addr::from(raw_ip ^ 0x2112_A442);
            if !ip.is_private() && !ip.is_loopback() && !ip.is_unspecified() {
                return Some(ip);
            }
        } else if attr_type == 0x0001 && attr_len >= 8 && val[1] == 0x01 {
            // MAPPED-ADDRESS IPv4
            let ip = Ipv4Addr::new(val[4], val[5], val[6], val[7]);
            if !ip.is_private() && !ip.is_loopback() && !ip.is_unspecified() {
                mapped_fallback = Some(ip);
            }
        }
        let padded = (attr_len + 3) & !3;
        idx += padded;
    }
    mapped_fallback
}

fn try_upnp_map_port(local_ip: Ipv4Addr, port: u16) -> Option<UpnpLease> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = sock.set_read_timeout(Some(Duration::from_millis(650)));

    for st in [
        "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
        "urn:schemas-upnp-org:device:InternetGatewayDevice:2",
        "urn:schemas-upnp-org:service:WANIPConnection:1",
    ] {
        let msearch = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {st}\r\n\r\n"
        );
        if sock
            .send_to(msearch.as_bytes(), "239.255.255.250:1900")
            .is_err()
        {
            continue;
        }
        let mut buf = [0u8; 2048];
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            let resp = String::from_utf8_lossy(&buf[..n]);
            if let Some(loc) = extract_header_value(&resp, "location") {
                if let Some((host_port, desc_path)) = parse_http_url(&loc) {
                    if let Some(xml) = http_get(&host_port, &desc_path) {
                        if let Some((ctrl_host, ctrl_path, service_type)) =
                            parse_igd_control_url(&xml, &host_port)
                        {
                            let ext_ip = soap_get_external_ip(&ctrl_host, &ctrl_path, &service_type)?;
                            if !ext_ip.is_private() && !ext_ip.is_loopback() && !ext_ip.is_unspecified() {
                                if soap_add_port_mapping(
                                    &ctrl_host,
                                    &ctrl_path,
                                    &service_type,
                                    local_ip,
                                    port,
                                ) {
                                    return Some(UpnpLease {
                                        host_port: ctrl_host,
                                        control_path: ctrl_path,
                                        service_type,
                                        external_port: port,
                                        external_ip: ext_ip,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn extract_header_value(http: &str, name: &str) -> Option<String> {
    for line in http.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case(name) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn parse_http_url(url: &str) -> Option<(String, String)> {
    let rest = url.trim().strip_prefix("http://")?;
    let (hp, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let hp = if hp.contains(':') {
        hp.to_string()
    } else {
        format!("{hp}:80")
    };
    Some((hp, path.to_string()))
}

fn http_get(host_port: &str, path: &str) -> Option<String> {
    let addr: SocketAddr = host_port.to_socket_addrs().ok()?.next()?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(700)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(700)));
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let txt = String::from_utf8_lossy(&raw);
    txt.split_once("\r\n\r\n").map(|(_, b)| b.to_string())
}

fn soap_post(host_port: &str, path: &str, soap_action: &str, body: &str) -> Option<String> {
    let addr: SocketAddr = host_port.to_socket_addrs().ok()?.next()?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(700)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(900)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(700)));
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {host_port}\r\nContent-Type: text/xml; charset=\"utf-8\"\r\nSOAPACTION: \"{soap_action}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let txt = String::from_utf8_lossy(&raw);
    let first = txt.lines().next().unwrap_or("");
    if first.contains("200") {
        txt.split_once("\r\n\r\n").map(|(_, b)| b.to_string())
    } else {
        None
    }
}

pub(crate) fn parse_igd_control_url(xml: &str, fallback_host_port: &str) -> Option<(String, String, String)> {
    let mut base_host = fallback_host_port.to_string();
    if let Some(ub) = extract_xml_tag(xml, "URLBase") {
        if let Some((hp, _)) = parse_http_url(&ub) {
            base_host = hp;
        }
    }
    for svc_type in [
        "urn:schemas-upnp-org:service:WANIPConnection:1",
        "urn:schemas-upnp-org:service:WANIPConnection:2",
        "urn:schemas-upnp-org:service:WANPPPConnection:1",
    ] {
        if let Some(pos) = xml.find(svc_type) {
            let tail = &xml[pos..];
            let block_end = tail.find("</service>").unwrap_or(tail.len());
            let svc_block = &tail[..block_end];
            if let Some(ctrl) = extract_xml_tag(svc_block, "controlURL") {
                if let Some((hp, path)) = parse_http_url(&ctrl) {
                    return Some((hp, path, svc_type.to_string()));
                }
                let path = if ctrl.starts_with('/') {
                    ctrl
                } else {
                    format!("/{ctrl}")
                };
                return Some((base_host, path, svc_type.to_string()));
            }
        }
    }
    None
}

fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].trim().to_string())
}

fn soap_get_external_ip(host_port: &str, ctrl_path: &str, svc_type: &str) -> Option<Ipv4Addr> {
    let body = format!(
        "<?xml version=\"1.0\"?>\
         <s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" \
         s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
         <s:Body><u:GetExternalIPAddress xmlns:u=\"{svc_type}\"/></s:Body></s:Envelope>"
    );
    let resp = soap_post(host_port, ctrl_path, &format!("{svc_type}#GetExternalIPAddress"), &body)?;
    let ip_str = extract_xml_tag(&resp, "NewExternalIPAddress")?;
    ip_str.parse::<Ipv4Addr>().ok()
}

fn soap_add_port_mapping(
    host_port: &str,
    ctrl_path: &str,
    svc_type: &str,
    local_ip: Ipv4Addr,
    port: u16,
) -> bool {
    let body = format!(
        "<?xml version=\"1.0\"?>\
         <s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" \
         s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
         <s:Body><u:AddPortMapping xmlns:u=\"{svc_type}\">\
         <NewRemoteHost></NewRemoteHost>\
         <NewExternalPort>{port}</NewExternalPort>\
         <NewProtocol>TCP</NewProtocol>\
         <NewInternalPort>{port}</NewInternalPort>\
         <NewInternalClient>{local_ip}</NewInternalClient>\
         <NewEnabled>1</NewEnabled>\
         <NewPortMappingDescription>Funtime Co-op</NewPortMappingDescription>\
         <NewLeaseDuration>3600</NewLeaseDuration>\
         </u:AddPortMapping></s:Body></s:Envelope>"
    );
    soap_post(host_port, ctrl_path, &format!("{svc_type}#AddPortMapping"), &body).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stun_xor_mapped_ipv4_response() {
        let txn = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let mut resp = Vec::new();
        resp.extend_from_slice(&0x0101u16.to_be_bytes());
        resp.extend_from_slice(&12u16.to_be_bytes());
        resp.extend_from_slice(&0x2112_A442u32.to_be_bytes());
        resp.extend_from_slice(&txn);
        // XOR-MAPPED-ADDRESS (0x0020, len 8)
        resp.extend_from_slice(&0x0020u16.to_be_bytes());
        resp.extend_from_slice(&8u16.to_be_bytes());
        resp.extend_from_slice(&[0x00, 0x01, 0x12, 0x34]);
        let public = u32::from_be_bytes([203, 0, 113, 42]) ^ 0x2112_A442;
        resp.extend_from_slice(&public.to_be_bytes());
        assert_eq!(
            parse_stun_binding_response(&resp, txn),
            Some(Ipv4Addr::new(203, 0, 113, 42))
        );
    }

    #[test]
    fn parses_upnp_igd_service_descriptor() {
        let xml = r#"<root><URLBase>http://192.168.1.1:5000/</URLBase><serviceList>
          <service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType>
          <controlURL>/ctl/IPConn</controlURL></service></serviceList></root>"#;
        let parsed = parse_igd_control_url(xml, "192.168.1.1:5000").unwrap();
        assert_eq!(parsed.0, "192.168.1.1:5000");
        assert_eq!(parsed.1, "/ctl/IPConn");
    }
}
