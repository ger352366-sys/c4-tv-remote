use crate::ir::broadlink::encode_broadlink_ir;
use crate::ir::database::{RemoteKey, IR_PROFILES};
use crate::ir::protocols::{encode_ir, nec_std, rc5_code, samsung_std, sony_sirc, IrProtocol};
use crate::math::Spring;
use crate::smart::android_tv::android_keycode;
use crate::smart::crypto::{aes128_cbc_encrypt, base64_encode, json_find_str, sha1, xml_tag_value};
use crate::smart::discovery::discover_all;
use crate::smart::wol::{build_magic_packet, parse_mac};

#[test]
fn test_ir_protocols_synthesis() {
    let nec = encode_ir(IrProtocol::Nec, 0x20DF10EF, false);
    assert_eq!(nec.freq_hz, 38_000);
    assert_eq!(nec.pulses_us[0], 9000);
    assert_eq!(nec.pulses_us[1], 4500);
    assert_eq!(nec.pulses_us.len(), 67); // 2 leader + 32*2 data + 1 stop

    let sam = encode_ir(IrProtocol::Samsung32, samsung_std(0x07, 0x02), false);
    assert_eq!(sam.freq_hz, 38_000);
    assert_eq!(sam.pulses_us[0], 4500);
    assert_eq!(sam.pulses_us[1], 4500);
    assert_eq!(sam.pulses_us.len(), 67);

    let sony = encode_ir(IrProtocol::SonySirc12, sony_sirc(1, 0x15), false);
    assert_eq!(sony.freq_hz, 40_000);
    assert_eq!(sony.pulses_us[0], 2400);
    assert_eq!(sony.pulses_us.len() % 2, 1);

    let rc5_a = encode_ir(IrProtocol::Rc5, rc5_code(0, 0x0C), false);
    let rc5_b = encode_ir(IrProtocol::Rc5, rc5_code(0, 0x0C), true);
    assert_eq!(rc5_a.freq_hz, 36_000);
    assert_ne!(rc5_a.pulses_us, rc5_b.pulses_us);

    let pana = encode_ir(IrProtocol::Panasonic, 0x40040100BCBD, false);
    assert_eq!(pana.freq_hz, 37_000);
    assert_eq!(pana.pulses_us.len(), 99); // 2 leader + 48*2 + 1 stop

    let rc6 = encode_ir(IrProtocol::Rc6, 0x000C, true);
    assert_eq!(rc6.freq_hz, 36_000);
    assert_eq!(rc6.pulses_us.len() % 2, 1);

    assert_eq!(nec_std(0x04, 0x08), 0x20DF10EF);
}

#[test]
fn test_ir_database_coverage() {
    assert!(IR_PROFILES.len() >= 18);
    for prof in IR_PROFILES {
        assert!(prof.lookup(RemoteKey::Power).is_some(), "{} missing Power", prof.brand);
        assert!(prof.lookup(RemoteKey::VolUp).is_some(), "{} missing VolUp", prof.brand);
        assert!(prof.lookup(RemoteKey::VolDown).is_some(), "{} missing VolDown", prof.brand);
        assert!(prof.lookup(RemoteKey::Mute).is_some(), "{} missing Mute", prof.brand);
    }
}

#[test]
fn test_crypto_rfc6455_and_aes() {
    // RFC 3174 SHA-1("abc")
    let d = sha1(b"abc");
    let hex: String = d.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(hex, "a9993e364706816aba3e25717850c26c9cd0d89d");

    // RFC 6455 Sec-WebSocket-Accept vector
    let accept = base64_encode(&sha1(b"dGhlIHNhbXBsZSBub25jZQ==258EAFA5-E914-47DA-95CA-C5AB0DC85B11"));
    assert_eq!(accept, "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");

    // NIST FIPS 197 AES-128 ECB (single block via CBC with zero IV)
    let key = [0x00,0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x0e,0x0f];
    let pt = [0x00,0x11,0x22,0x33,0x44,0x55,0x66,0x77,0x88,0x99,0xaa,0xbb,0xcc,0xdd,0xee,0xff];
    let ct = aes128_cbc_encrypt(&key, &[0u8; 16], &pt);
    assert_eq!(
        ct,
        [0x69,0xc4,0xe0,0xd8,0x6a,0x7b,0x04,0x30,0xd8,0xcd,0xb7,0x80,0x70,0xb4,0xc5,0x5a]
    );

    assert_eq!(
        json_find_str(r#"{"type":"registered","payload":{"client-key":"abc123"}}"#, "client-key"),
        Some("abc123".to_string())
    );
    assert_eq!(
        xml_tag_value("<root><friendlyName>LG OLED C3</friendlyName></root>", "friendlyName"),
        Some("LG OLED C3".to_string())
    );
}

#[test]
fn test_wol_and_broadlink() {
    let mac = parse_mac("AA:BB:CC:DD:EE:FF").unwrap();
    let pkt = build_magic_packet(mac);
    assert_eq!(pkt.len(), 102);
    assert_eq!(&pkt[0..6], &[0xFF; 6]);
    assert_eq!(&pkt[96..102], &mac);

    let frame = encode_ir(IrProtocol::Nec, 0x20DF10EF, false);
    let bl = encode_broadlink_ir(&frame, 0);
    assert_eq!(bl[0], 0x26);
    assert_eq!(bl.len() % 16, 0);
}

#[test]
fn test_spring_convergence() {
    let mut s = Spring::new(0.0, 420.0, 28.0);
    s.set_target(3.0);
    for _ in 0..180 {
        s.step(1.0 / 120.0);
    }
    assert!((s.value - 3.0).abs() < 0.01);
}

#[test]
fn test_toshiba_profiles_and_keycodes() {
    let toshiba = IR_PROFILES.iter().find(|p| p.id == "toshiba_ir").unwrap();
    let toshiba_oem = IR_PROFILES.iter().find(|p| p.id == "toshiba_oem_ir").unwrap();
    assert_eq!(toshiba.lookup(RemoteKey::Power).unwrap().1, 0x02FD48B7);
    assert_eq!(toshiba_oem.lookup(RemoteKey::Power).unwrap().1, 0x027D48B7);
    assert_eq!(android_keycode(RemoteKey::Power), 26);
    assert_eq!(android_keycode(RemoteKey::VolUp), 24);
    assert_eq!(android_keycode(RemoteKey::Home), 3);
}

#[test]
#[ignore]
fn test_live_lan_discovery() {
    let (tvs, _) = discover_all(None);
    for tv in &tvs {
        println!("FOUND_TV: {} | {:?} | {}:{}", tv.name, tv.kind, tv.ip, tv.port);
    }
    assert!(!tvs.is_empty(), "No Smart TV discovered on LAN");
}
