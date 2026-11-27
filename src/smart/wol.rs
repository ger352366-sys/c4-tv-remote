#![allow(dead_code)]
use std::net::UdpSocket;

pub fn parse_mac(mac_str: &str) -> Option<[u8; 6]> {
    let parts: Vec<&str> = mac_str
        .trim()
        .split(|c| c == ':' || c == '-')
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() != 6 {
        return None;
    }
    let mut mac = [0u8; 6];
    for (i, p) in parts.iter().enumerate() {
        mac[i] = u8::from_str_radix(p, 16).ok()?;
    }
    Some(mac)
}

pub fn build_magic_packet(mac: [u8; 6]) -> [u8; 102] {
    let mut pkt = [0xFFu8; 102];
    for i in 0..16 {
        let off = 6 + i * 6;
        pkt[off..off + 6].copy_from_slice(&mac);
    }
    pkt
}

pub fn send_wol(mac_str: &str, device_ip: Option<&str>) -> Result<(), String> {
    let mac = parse_mac(mac_str).ok_or_else(|| "MAC không hợp lệ".to_string())?;
    let pkt = build_magic_packet(mac);
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    sock.set_broadcast(true).map_err(|e| e.to_string())?;

    let _ = sock.send_to(&pkt, "255.255.255.255:9");
    let _ = sock.send_to(&pkt, "255.255.255.255:7");
    if let Some(ip) = device_ip {
        let octets: Vec<&str> = ip.split('.').collect();
        if octets.len() == 4 {
            let bcast = format!("{}.{}.{}.255:9", octets[0], octets[1], octets[2]);
            let _ = sock.send_to(&pkt, &bcast);
        }
    }
    Ok(())
}
