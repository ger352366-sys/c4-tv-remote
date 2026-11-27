#![allow(dead_code)]
use super::ws::TransportStream;
use crate::ir::database::RemoteKey;
use crate::jni;

fn push_varint(buf: &mut Vec<u8>, mut val: u64) {
    loop {
        let mut b = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 {
            b |= 0x80;
        }
        buf.push(b);
        if val == 0 {
            break;
        }
    }
}

fn push_field_varint(buf: &mut Vec<u8>, field: u32, val: u64) {
    push_varint(buf, ((field as u64) << 3) | 0);
    push_varint(buf, val);
}

fn push_field_bytes(buf: &mut Vec<u8>, field: u32, data: &[u8]) {
    push_varint(buf, ((field as u64) << 3) | 2);
    push_varint(buf, data.len() as u64);
    buf.extend_from_slice(data);
}

fn send_framed_proto(stream: &mut TransportStream, msg: &[u8]) -> Result<(), String> {
    let mut pkt = Vec::with_capacity(msg.len() + 5);
    push_varint(&mut pkt, msg.len() as u64);
    pkt.extend_from_slice(msg);
    stream.write_all(&pkt)
}

fn recv_framed_proto(stream: &mut TransportStream) -> Result<Vec<u8>, String> {
    let mut len: usize = 0;
    let mut shift = 0u32;
    let mut b = [0u8; 1];
    for _ in 0..5 {
        stream.read_exact(&mut b)?;
        len |= ((b[0] & 0x7F) as usize) << shift;
        if (b[0] & 0x80) == 0 {
            break;
        }
        shift += 7;
    }
    if len == 0 || len > 1024 * 64 {
        return Err("Độ dài gói Protobuf không hợp lệ".to_string());
    }
    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf)?;
    Ok(buf)
}

/// Parse top-level protobuf fields briefly to extract ping val1 (field 8 -> sub-field 1) or status (field 2)
fn read_varint(data: &[u8], idx: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    let mut sh = 0u32;
    while *idx < data.len() {
        let b = data[*idx];
        *idx += 1;
        v |= ((b & 0x7F) as u64) << sh;
        if (b & 0x80) == 0 {
            return Some(v);
        }
        sh += 7;
        if sh > 63 {
            return None;
        }
    }
    None
}

fn extract_ping_val1(msg: &[u8]) -> Option<u64> {
    let mut i = 0;
    while i < msg.len() {
        let tag = read_varint(msg, &mut i)?;
        let field = (tag >> 3) as u32;
        let wire = (tag & 7) as u8;
        match wire {
            0 => { let _ = read_varint(msg, &mut i)?; }
            2 => {
                let len = read_varint(msg, &mut i)? as usize;
                let end = i.saturating_add(len).min(msg.len());
                if field == 8 {
                    let sub = &msg[i..end];
                    let mut j = 0;
                    while j < sub.len() {
                        let st = read_varint(sub, &mut j)?;
                        if (st >> 3) == 1 && (st & 7) == 0 {
                            return read_varint(sub, &mut j);
                        } else if (st & 7) == 0 {
                            let _ = read_varint(sub, &mut j)?;
                        } else {
                            break;
                        }
                    }
                    return Some(0);
                }
                i = end;
            }
            _ => break,
        }
    }
    None
}

pub struct AndroidTvClient {
    host: String,
    cmd_stream: Option<TransportStream>,
    pair_handle: Option<i64>,
}

impl AndroidTvClient {
    pub fn new(host: &str) -> Self {
        Self {
            host: host.to_string(),
            cmd_stream: None,
            pair_handle: None,
        }
    }

    pub fn connect(&mut self) -> Result<bool, String> {
        let mut s = TransportStream::connect_tls(&self.host, 6466, 2200)?;
        s.set_read_timeout_ms(1600);

        // Must receive RemoteConfigure from TV; if unpaired, TV closes TLS with CERTIFICATE_UNKNOWN here
        let first = recv_framed_proto(&mut s)?;
        if first.is_empty() {
            return Err("TV chưa ghép nối chứng chỉ".to_string());
        }

        // Reply RemoteConfigure (field 1)
        let mut dev_info = Vec::new();
        push_field_bytes(&mut dev_info, 1, b"C4 Phone");
        push_field_bytes(&mut dev_info, 2, b"C4");
        push_field_varint(&mut dev_info, 3, 1);
        push_field_bytes(&mut dev_info, 4, b"1");
        push_field_bytes(&mut dev_info, 5, b"com.c4.tvremote");
        push_field_bytes(&mut dev_info, 6, b"1.0.0");

        let mut cfg = Vec::new();
        push_field_varint(&mut cfg, 1, 622);
        push_field_bytes(&mut cfg, 2, &dev_info);

        let mut msg1 = Vec::new();
        push_field_bytes(&mut msg1, 1, &cfg);
        send_framed_proto(&mut s, &msg1)?;

        // Read TV RemoteSetActive / RemoteStart before replying RemoteSetActive
        let _ = recv_framed_proto(&mut s)?;

        let mut active = Vec::new();
        push_field_varint(&mut active, 1, 622);
        let mut msg2 = Vec::new();
        push_field_bytes(&mut msg2, 2, &active);
        send_framed_proto(&mut s, &msg2)?;

        s.set_read_timeout_ms(40);
        self.cmd_stream = Some(s);
        Ok(true)
    }

    fn drain_keepalive(&mut self) {
        if let Some(s) = &mut self.cmd_stream {
            s.set_read_timeout_ms(8);
            for _ in 0..4 {
                match recv_framed_proto(s) {
                    Ok(frame) => {
                        if let Some(val1) = extract_ping_val1(&frame) {
                            let mut pr = Vec::new();
                            push_field_varint(&mut pr, 1, val1);
                            let mut msg = Vec::new();
                            push_field_bytes(&mut msg, 9, &pr);
                            let _ = send_framed_proto(s, &msg);
                        }
                    }
                    Err(_) => break,
                }
            }
            s.set_read_timeout_ms(120);
        }
    }

    /// Start pairing on TLS port 6467; TV displays 6-hex-char PIN
    pub fn start_pairing(&mut self) -> Result<(), String> {
        if let Some(old_h) = self.pair_handle.take() {
            jni::tls_close(old_h);
        }
        let h = jni::tls_connect(&self.host, 6467, 2500);
        if h <= 0 {
            return Err("Không mở được cổng ghép nối Android TV (6467)".to_string());
        }
        let mut s = TransportStream::Tls(h);
        s.set_read_timeout_ms(2200);

        // 1. PairingRequest
        let mut preq = Vec::new();
        push_field_bytes(&mut preq, 1, b"com.c4.tvremote");
        push_field_bytes(&mut preq, 2, b"C4 TV Remote");
        let mut m1 = Vec::new();
        push_field_varint(&mut m1, 1, 2);
        push_field_varint(&mut m1, 2, 200);
        push_field_bytes(&mut m1, 10, &preq);
        send_framed_proto(&mut s, &m1)?;
        let _ = recv_framed_proto(&mut s)?;

        // 2. PairingOption
        let mut enc = Vec::new();
        push_field_varint(&mut enc, 1, 3); // HEXADECIMAL
        push_field_varint(&mut enc, 2, 6);
        let mut popt = Vec::new();
        push_field_bytes(&mut popt, 1, &enc);
        push_field_varint(&mut popt, 3, 1); // ROLE_TYPE_INPUT
        let mut m2 = Vec::new();
        push_field_varint(&mut m2, 1, 2);
        push_field_varint(&mut m2, 2, 200);
        push_field_bytes(&mut m2, 20, &popt);
        send_framed_proto(&mut s, &m2)?;
        let _ = recv_framed_proto(&mut s)?;

        // 3. PairingConfiguration -> TV pops up 6-char hex PIN
        let mut pcfg = Vec::new();
        push_field_bytes(&mut pcfg, 1, &enc);
        push_field_varint(&mut pcfg, 2, 1);
        let mut m3 = Vec::new();
        push_field_varint(&mut m3, 1, 2);
        push_field_varint(&mut m3, 2, 200);
        push_field_bytes(&mut m3, 30, &pcfg);
        send_framed_proto(&mut s, &m3)?;
        let _ = recv_framed_proto(&mut s)?;

        std::mem::forget(s);
        self.pair_handle = Some(h);
        Ok(())
    }

    pub fn submit_pairing_pin(&mut self, pin_hex: &str) -> Result<(), String> {
        let h = self.pair_handle.take().ok_or("Chưa khởi tạo phiên ghép nối")?;
        let mut s = TransportStream::Tls(h);
        s.set_read_timeout_ms(2500);
        let secret = jni::compute_atv_secret(h, pin_hex)
            .ok_or("Mã PIN không khớp hoặc sai định dạng hex")?;

        let mut psec = Vec::new();
        push_field_bytes(&mut psec, 1, &secret);
        let mut m4 = Vec::new();
        push_field_varint(&mut m4, 1, 2);
        push_field_varint(&mut m4, 2, 200);
        push_field_bytes(&mut m4, 40, &psec);
        send_framed_proto(&mut s, &m4)?;
        let resp = recv_framed_proto(&mut s)?;
        if resp.is_empty() {
            return Err("TV từ chối mã PIN ghép nối".to_string());
        }
        drop(s);
        self.connect()?;
        Ok(())
    }

    pub fn send_key(&mut self, key: RemoteKey) -> Result<(), String> {
        if let Some(url) = match key {
            RemoteKey::LaunchYoutube => Some("https://www.youtube.com"),
            RemoteKey::LaunchNetflix => Some("https://www.netflix.com"),
            RemoteKey::LaunchPrime => Some("https://app.primevideo.com"),
            RemoteKey::LaunchSpotify => Some("spotify:"),
            _ => None,
        } {
            return self.launch_deep_link(url);
        }

        let kc = android_keycode(key);
        if self.cmd_stream.is_none() {
            if self.connect().is_err() {
                if send_adb_keyevent(&self.host, kc).is_ok() {
                    return Ok(());
                }
                return Err("NEEDS_PAIR".to_string());
            }
        }

        self.drain_keepalive();

        let mut ki = Vec::new();
        push_field_varint(&mut ki, 1, kc as u64);
        push_field_varint(&mut ki, 2, 3); // SHORT = 3
        let mut msg = Vec::new();
        push_field_bytes(&mut msg, 10, &ki);

        if let Some(s) = &mut self.cmd_stream {
            if send_framed_proto(s, &msg).is_err() {
                self.cmd_stream = None;
                if self.connect().is_ok() {
                    if let Some(s2) = &mut self.cmd_stream {
                        return send_framed_proto(s2, &msg);
                    }
                }
                if send_adb_keyevent(&self.host, kc).is_ok() {
                    return Ok(());
                }
                return Err("NEEDS_PAIR".to_string());
            }
            Ok(())
        } else {
            Err("NEEDS_PAIR".to_string())
        }
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        if self.cmd_stream.is_none() && self.connect().is_err() {
            return send_adb_text(&self.host, text);
        }
        self.drain_keepalive();
        // RemoteImeBatchEdit (field 21): edit_info(3) -> RemoteEditInfo { insert(1)=1, text_field_status(2) { value(2)=text } }
        let mut tfs = Vec::new();
        push_field_bytes(&mut tfs, 2, text.as_bytes());
        push_field_varint(&mut tfs, 3, text.len() as u64);
        push_field_varint(&mut tfs, 4, text.len() as u64);

        let mut edit = Vec::new();
        push_field_varint(&mut edit, 1, 1);
        push_field_bytes(&mut edit, 2, &tfs);

        let mut batch = Vec::new();
        push_field_varint(&mut batch, 1, 0);
        push_field_varint(&mut batch, 2, 0);
        push_field_bytes(&mut batch, 3, &edit);

        let mut msg = Vec::new();
        push_field_bytes(&mut msg, 21, &batch);
        if let Some(s) = &mut self.cmd_stream {
            if send_framed_proto(s, &msg).is_ok() {
                return Ok(());
            }
        }
        send_adb_text(&self.host, text)
    }

    fn launch_deep_link(&mut self, url: &str) -> Result<(), String> {
        if self.cmd_stream.is_none() {
            self.connect()?;
        }
        self.drain_keepalive();
        let mut link = Vec::new();
        push_field_bytes(&mut link, 1, url.as_bytes());
        let mut msg = Vec::new();
        push_field_bytes(&mut msg, 90, &link);
        if let Some(s) = &mut self.cmd_stream {
            send_framed_proto(s, &msg)?;
        }
        Ok(())
    }
}

pub fn android_keycode(key: RemoteKey) -> u32 {
    match key {
        RemoteKey::Power | RemoteKey::PowerOff | RemoteKey::PowerOn => 26,
        RemoteKey::Mute => 164,
        RemoteKey::VolUp => 24,
        RemoteKey::VolDown => 25,
        RemoteKey::ChUp => 166,
        RemoteKey::ChDown => 167,
        RemoteKey::Up => 19,
        RemoteKey::Down => 20,
        RemoteKey::Left => 21,
        RemoteKey::Right => 22,
        RemoteKey::Ok => 23,
        RemoteKey::Back => 4,
        RemoteKey::Home => 3,
        RemoteKey::Menu => 82,
        RemoteKey::Settings => 176,
        RemoteKey::Source => 178,
        RemoteKey::Info => 165,
        RemoteKey::Exit => 4,
        RemoteKey::Play => 126,
        RemoteKey::Pause => 127,
        RemoteKey::PlayPause => 85,
        RemoteKey::Stop => 86,
        RemoteKey::Rewind => 89,
        RemoteKey::FastForward => 90,
        RemoteKey::Next => 87,
        RemoteKey::Prev => 88,
        RemoteKey::Num0 => 7,
        RemoteKey::Num1 => 8,
        RemoteKey::Num2 => 9,
        RemoteKey::Num3 => 10,
        RemoteKey::Num4 => 11,
        RemoteKey::Num5 => 12,
        RemoteKey::Num6 => 13,
        RemoteKey::Num7 => 14,
        RemoteKey::Num8 => 15,
        RemoteKey::Num9 => 16,
        RemoteKey::Red => 183,
        RemoteKey::Green => 184,
        RemoteKey::Yellow => 185,
        RemoteKey::Blue => 186,
        RemoteKey::Hdmi1 => 243,
        RemoteKey::Hdmi2 => 244,
        RemoteKey::Hdmi3 => 245,
        RemoteKey::Av => 178,
        _ => 23,
    }
}

fn adb_packet(cmd: u32, arg0: u32, arg1: u32, data: &[u8]) -> Vec<u8> {
    let mut sum: u32 = 0;
    for &b in data {
        sum = sum.wrapping_add(b as u32);
    }
    let mut out = Vec::with_capacity(24 + data.len());
    out.extend_from_slice(&cmd.to_le_bytes());
    out.extend_from_slice(&arg0.to_le_bytes());
    out.extend_from_slice(&arg1.to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&sum.to_le_bytes());
    out.extend_from_slice(&(cmd ^ 0xFFFFFFFF).to_le_bytes());
    out.extend_from_slice(data);
    out
}

fn send_adb_shell(host: &str, shell_cmd: &str) -> Result<(), String> {
    let mut s = TransportStream::connect_plain(host, 5555, 1200)?;
    s.set_read_timeout_ms(1000);
    let banner = b"host::c4remote\0";
    s.write_all(&adb_packet(0x4e584e43, 0x01000000, 4096, banner))?;
    let mut hdr = [0u8; 24];
    s.read_exact(&mut hdr)?;
    let cmd = u32::from_le_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]);
    let dlen = u32::from_le_bytes([hdr[12], hdr[13], hdr[14], hdr[15]]) as usize;
    if dlen > 0 && dlen < 16384 {
        let mut sink = vec![0u8; dlen];
        let _ = s.read_exact(&mut sink);
    }
    if cmd != 0x4e584e43 {
        return Err("Android TV chưa ghép nối PIN (6467) và chưa bật ADB".to_string());
    }
    let dest = format!("shell:{}\0", shell_cmd);
    s.write_all(&adb_packet(0x4e45504f, 1, 0, dest.as_bytes()))?;
    let _ = s.read(&mut hdr);
    Ok(())
}

pub fn send_adb_keyevent(host: &str, keycode: u32) -> Result<(), String> {
    send_adb_shell(host, &format!("input keyevent {}", keycode))
}

pub fn send_adb_text(host: &str, text: &str) -> Result<(), String> {
    let safe: String = text
        .chars()
        .map(|c| if c == ' ' { '%' } else { c })
        .collect();
    send_adb_shell(host, &format!("input text '{}'", safe.replace('\'', "")))
}
