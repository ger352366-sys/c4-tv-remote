#![allow(dead_code)]
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use super::protocols::IrFrame;
use crate::smart::crypto::aes128_cbc_encrypt;

/// Broadlink RM initial AES-128 key & IV (before auth handshake)
const BROADLINK_INIT_KEY: [u8; 16] = [
    0x09, 0x76, 0x28, 0x34, 0x3f, 0xe9, 0x9e, 0x23,
    0x76, 0x5c, 0x15, 0x13, 0xac, 0xcf, 0x8b, 0x02,
];
const BROADLINK_INIT_IV: [u8; 16] = [
    0x56, 0x2e, 0x17, 0x99, 0x6d, 0x09, 0x3d, 0x28,
    0xdd, 0xb3, 0xba, 0x69, 0x5a, 0x2e, 0x6f, 0x58,
];

#[derive(Clone, Debug)]
pub struct BroadlinkDevice {
    pub ip: String,
    pub mac: [u8; 6],
    pub dev_type: u16,
    pub id: [u8; 4],
    pub key: [u8; 16],
    pub count: u16,
}

/// Encode `IrFrame` microsecond pulses into Broadlink RM `0x26` pulse payload.
/// Tick unit = 2^-15 s * (269/8192) -> ~32.84us per tick (standard `us * 269 / 8192`).
pub fn encode_broadlink_ir(frame: &IrFrame, repeat: u8) -> Vec<u8> {
    let mut pulse_bytes = Vec::with_capacity(frame.pulses_us.len() * 2 + 4);
    for &us in &frame.pulses_us {
        let ticks = ((us.max(0) as u64 * 269) / 8192).max(1) as u32;
        if ticks > 0xFF {
            pulse_bytes.push(0x00);
            pulse_bytes.push(((ticks >> 8) & 0xFF) as u8);
            pulse_bytes.push((ticks & 0xFF) as u8);
        } else {
            pulse_bytes.push(ticks as u8);
        }
    }
    // End terminator for Broadlink RM
    pulse_bytes.push(0x0d);
    pulse_bytes.push(0x05);

    let len = pulse_bytes.len() as u16;
    let mut out = Vec::with_capacity(6 + pulse_bytes.len() + 16);
    out.push(0x26); // IR type
    out.push(repeat);
    out.push((len & 0xFF) as u8);
    out.push((len >> 8) as u8);
    out.extend_from_slice(&pulse_bytes);
    // Pad to 16-byte AES block boundary
    while out.len() % 16 != 0 {
        out.push(0);
    }
    out
}

fn broadlink_checksum(pkt: &[u8]) -> u16 {
    let mut sum: u32 = 0xBEAF;
    for &b in pkt {
        sum = (sum + b as u32) & 0xFFFF;
    }
    sum as u16
}

pub fn discover_broadlink(timeout_ms: u64) -> Vec<BroadlinkDevice> {
    let mut found = Vec::new();
    let sock = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return found,
    };
    let _ = sock.set_broadcast(true);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(250)));

    let mut pkt = [0u8; 0x30];
    // Local IP placeholder + port + timezone
    pkt[0x26] = 0x06;
    let csum = broadlink_checksum(&pkt);
    pkt[0x20] = (csum & 0xFF) as u8;
    pkt[0x21] = (csum >> 8) as u8;

    let _ = sock.send_to(&pkt, "255.255.255.255:80");

    let start = std::time::Instant::now();
    let mut buf = [0u8; 256];
    while start.elapsed() < Duration::from_millis(timeout_ms) {
        match sock.recv_from(&mut buf) {
            Ok((n, SocketAddr::V4(addr))) if n >= 0x40 => {
                let dev_type = u16::from_le_bytes([buf[0x34], buf[0x35]]);
                let mut mac = [0u8; 6];
                for i in 0..6 {
                    mac[i] = buf[0x3A + (5 - i)];
                }
                let ip = addr.ip().to_string();
                if !found.iter().any(|d: &BroadlinkDevice| d.ip == ip) {
                    found.push(BroadlinkDevice {
                        ip,
                        mac,
                        dev_type,
                        id: [0; 4],
                        key: BROADLINK_INIT_KEY,
                        count: 1,
                    });
                }
            }
            _ => break,
        }
    }
    found
}

fn build_packet(dev: &mut BroadlinkDevice, cmd: u8, payload: &[u8]) -> Vec<u8> {
    dev.count = dev.count.wrapping_add(1);
    let mut hdr = vec![0u8; 0x38];
    hdr[0..8].copy_from_slice(&[0x5a, 0xa5, 0xaa, 0x55, 0x5a, 0xa5, 0xaa, 0x55]);
    hdr[0x24] = (dev.dev_type & 0xFF) as u8;
    hdr[0x25] = (dev.dev_type >> 8) as u8;
    hdr[0x26] = cmd;
    hdr[0x28] = (dev.count & 0xFF) as u8;
    hdr[0x29] = (dev.count >> 8) as u8;
    for i in 0..6 {
        hdr[0x2A + i] = dev.mac[5 - i];
    }
    hdr[0x30..0x34].copy_from_slice(&dev.id);

    let p_csum = broadlink_checksum(payload);
    hdr[0x34] = (p_csum & 0xFF) as u8;
    hdr[0x35] = (p_csum >> 8) as u8;

    let enc = aes128_cbc_encrypt(&dev.key, &BROADLINK_INIT_IV, payload);
    hdr.extend_from_slice(&enc);

    let csum = broadlink_checksum(&hdr);
    hdr[0x20] = (csum & 0xFF) as u8;
    hdr[0x21] = (csum >> 8) as u8;
    hdr
}

pub fn send_ir_over_broadlink(dev: &mut BroadlinkDevice, frame: &IrFrame) -> Result<(), String> {
    let mut inner = vec![0x02, 0x00, 0x00, 0x00];
    inner.extend_from_slice(&encode_broadlink_ir(frame, 0));
    let pkt = build_packet(dev, 0x6a, &inner);
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(Duration::from_millis(400))).ok();
    sock.send_to(&pkt, format!("{}:80", dev.ip)).map_err(|e| e.to_string())?;
    Ok(())
}
