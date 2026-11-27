#![allow(dead_code)]
use super::ws::TransportStream;
use crate::ir::database::RemoteKey;

/// Minimal MQTT v3.1.1 client for Toshiba / Hisense VIDAA Smart TV (port 36669)
pub struct VidaaClient {
    host: String,
    stream: Option<TransportStream>,
    packet_id: u16,
}

impl VidaaClient {
    pub fn new(host: &str) -> Self {
        Self {
            host: host.to_string(),
            stream: None,
            packet_id: 1,
        }
    }

    fn mqtt_str(out: &mut Vec<u8>, s: &str) {
        let b = s.as_bytes();
        out.extend_from_slice(&(b.len() as u16).to_be_bytes());
        out.extend_from_slice(b);
    }

    fn mqtt_packet(pkt_type: u8, payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(5 + payload.len());
        out.push(pkt_type);
        let mut rem = payload.len();
        loop {
            let mut b = (rem & 0x7F) as u8;
            rem >>= 7;
            if rem > 0 {
                b |= 0x80;
            }
            out.push(b);
            if rem == 0 {
                break;
            }
        }
        out.extend_from_slice(payload);
        out
    }

    pub fn connect(&mut self) -> Result<bool, String> {
        // VIDAA TVs use MQTT over TLS (36669) or plain TCP (36669) depending on firmware
        let mut s = match TransportStream::connect_tls(&self.host, 36669, 2000) {
            Ok(t) => t,
            Err(_) => TransportStream::connect_plain(&self.host, 36669, 2000)?,
        };
        s.set_read_timeout_ms(1800);

        let mut vh = Vec::new();
        Self::mqtt_str(&mut vh, "MQTT");
        vh.push(4); // MQTT 3.1.1
        vh.push(0x02); // Clean session
        vh.extend_from_slice(&60u16.to_be_bytes()); // Keepalive 60s
        Self::mqtt_str(&mut vh, "c4_tv_remote_vidaa");

        s.write_all(&Self::mqtt_packet(0x10, &vh))?;
        let mut ack = [0u8; 4];
        s.read_exact(&mut ack)?;
        if ack[0] != 0x20 || ack[3] != 0x00 {
            return Err(format!("VIDAA MQTT từ chối kết nối (code {})", ack[3]));
        }
        s.set_read_timeout_ms(120);
        self.stream = Some(s);
        Ok(true)
    }

    fn publish(&mut self, topic: &str, payload: &str) -> Result<(), String> {
        if self.stream.is_none() {
            self.connect()?;
        }
        self.packet_id = self.packet_id.wrapping_add(1).max(1);
        let mut body = Vec::with_capacity(topic.len() + payload.len() + 8);
        Self::mqtt_str(&mut body, topic);
        body.extend_from_slice(payload.as_bytes());
        let pkt = Self::mqtt_packet(0x30, &body); // QoS 0 PUBLISH

        if let Some(s) = &mut self.stream {
            if s.write_all(&pkt).is_err() {
                self.stream = None;
                self.connect()?;
                if let Some(s2) = &mut self.stream {
                    s2.write_all(&pkt)?;
                }
            }
        }
        Ok(())
    }

    pub fn send_pin(&mut self, pin: &str) -> Result<(), String> {
        let json = format!(r#"{{"authNum":{}}}"#, pin.trim());
        self.publish("/remoteapp/tv/ui_service/c4remote/actions/authenticationcode", &json)
    }

    pub fn send_key(&mut self, key: RemoteKey) -> Result<(), String> {
        if let Some((app, url)) = match key {
            RemoteKey::LaunchYoutube => Some(("youtube", "youtube")),
            RemoteKey::LaunchNetflix => Some(("netflix", "netflix")),
            RemoteKey::LaunchPrime => Some(("amazon", "amazon")),
            _ => None,
        } {
            let payload = format!(r#"{{"appId":"{}","name":"{}","url":"{}"}}"#, app, app, url);
            return self.publish("/remoteapp/tv/ui_service/c4remote/actions/launchapp", &payload);
        }

        let k = match key {
            RemoteKey::Power | RemoteKey::PowerOff | RemoteKey::PowerOn => "KEY_POWER",
            RemoteKey::Mute => "KEY_MUTE",
            RemoteKey::VolUp => "KEY_VOLUMEUP",
            RemoteKey::VolDown => "KEY_VOLUMEDOWN",
            RemoteKey::ChUp => "KEY_CHANNELUP",
            RemoteKey::ChDown => "KEY_CHANNELDOWN",
            RemoteKey::Up => "KEY_UP",
            RemoteKey::Down => "KEY_DOWN",
            RemoteKey::Left => "KEY_LEFT",
            RemoteKey::Right => "KEY_RIGHT",
            RemoteKey::Ok => "KEY_OK",
            RemoteKey::Back => "KEY_RETURNS",
            RemoteKey::Home => "KEY_HOME",
            RemoteKey::Menu | RemoteKey::Settings => "KEY_MENU",
            RemoteKey::Source => "KEY_SOURCE",
            RemoteKey::Info => "KEY_INFO",
            RemoteKey::Exit => "KEY_EXIT",
            RemoteKey::Play => "KEY_PLAY",
            RemoteKey::Pause | RemoteKey::PlayPause => "KEY_PAUSE",
            RemoteKey::Stop => "KEY_STOP",
            RemoteKey::Rewind => "KEY_REWIND",
            RemoteKey::FastForward => "KEY_FASTFORWARD",
            RemoteKey::Num0 => "KEY_0",
            RemoteKey::Num1 => "KEY_1",
            RemoteKey::Num2 => "KEY_2",
            RemoteKey::Num3 => "KEY_3",
            RemoteKey::Num4 => "KEY_4",
            RemoteKey::Num5 => "KEY_5",
            RemoteKey::Num6 => "KEY_6",
            RemoteKey::Num7 => "KEY_7",
            RemoteKey::Num8 => "KEY_8",
            RemoteKey::Num9 => "KEY_9",
            RemoteKey::Red => "KEY_RED",
            RemoteKey::Green => "KEY_GREEN",
            RemoteKey::Yellow => "KEY_YELLOW",
            RemoteKey::Blue => "KEY_BLUE",
            _ => "KEY_OK",
        };
        self.publish("/remoteapp/tv/remote_service/c4remote/actions/sendkey", k)
    }
}
