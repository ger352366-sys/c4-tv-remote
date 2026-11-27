#![allow(dead_code)]
use super::crypto::{base64_encode, json_escape, json_find_str};
use super::ws::{WsClient, WsFrame};
use crate::ir::database::RemoteKey;

pub struct TizenClient {
    host: String,
    token: String,
    use_tls: bool,
    ws: Option<WsClient>,
}

impl TizenClient {
    pub fn new(host: &str, token: &str, use_tls: bool) -> Self {
        Self {
            host: host.to_string(),
            token: token.to_string(),
            use_tls,
            ws: None,
        }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn connect(&mut self) -> Result<bool, String> {
        let name_b64 = base64_encode(b"C4 TV Remote");
        let path = if self.token.is_empty() {
            format!("/api/v2/channels/samsung.remote.control?name={}", name_b64)
        } else {
            format!(
                "/api/v2/channels/samsung.remote.control?name={}&token={}",
                name_b64, self.token
            )
        };
        let port = if self.use_tls { 8002 } else { 8001 };
        let mut ws = match WsClient::connect(&self.host, port, &path, self.use_tls, 2200) {
            Ok(w) => w,
            Err(e) => {
                let alt_tls = !self.use_tls;
                let alt_port = if alt_tls { 8002 } else { 8001 };
                let w = WsClient::connect(&self.host, alt_port, &path, alt_tls, 2200)
                    .map_err(|_| e)?;
                self.use_tls = alt_tls;
                w
            }
        };

        ws.set_read_timeout_ms(1800);
        let mut ok = false;
        for _ in 0..4 {
            match ws.recv_frame() {
                Ok(WsFrame::Text(txt)) => {
                    if let Some(tok) = json_find_str(&txt, "token") {
                        self.token = tok;
                    }
                    if txt.contains("ms.channel.connect") {
                        ok = true;
                        break;
                    }
                    if txt.contains("ms.channel.unauthorized") {
                        return Err("Hãy bấm Cho phép (Allow) trên màn hình Samsung TV".to_string());
                    }
                }
                Ok(WsFrame::Ping(p)) => {
                    let _ = ws.send_pong(&p);
                }
                _ => break,
            }
        }
        ws.set_read_timeout_ms(120);
        self.ws = Some(ws);
        Ok(ok)
    }

    fn send_json(&mut self, payload: &str) -> Result<(), String> {
        if self.ws.is_none() {
            self.connect()?;
        }
        if let Some(ws) = &mut self.ws {
            if ws.send_text(payload).is_err() {
                self.ws = None;
                self.connect()?;
                if let Some(ws2) = &mut self.ws {
                    ws2.send_text(payload)?;
                }
            }
        }
        Ok(())
    }

    pub fn send_touch_delta(&mut self, dx: f32, dy: f32) -> Result<(), String> {
        let msg = format!(
            r#"{{"method":"ms.remote.control","params":{{"Cmd":"Move","Position":{{"x":{},"y":{},"Time":"{}"}},"TypeOfRemote":"ProcessMouseDevice"}}}}"#,
            dx.round() as i32,
            dy.round() as i32,
            0
        );
        self.send_json(&msg)
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        let b64 = base64_encode(text.as_bytes());
        let msg = format!(
            r#"{{"method":"ms.remote.control","params":{{"Cmd":"{}","DataOfCmd":"base64","TypeOfRemote":"SendInputString"}}}}"#,
            b64
        );
        self.send_json(&msg)
    }

    fn launch_app(&mut self, app_id: &str) -> Result<(), String> {
        let msg = format!(
            r#"{{"method":"ms.channel.emit","params":{{"event":"ed.apps.launch","to":"host","data":{{"appId":"{}","action_type":"DEEP_LINK"}}}}}}"#,
            json_escape(app_id)
        );
        self.send_json(&msg)
    }

    pub fn send_key(&mut self, key: RemoteKey) -> Result<(), String> {
        match key {
            RemoteKey::LaunchYoutube => return self.launch_app("111299001912"),
            RemoteKey::LaunchNetflix => return self.launch_app("3201907018807"),
            RemoteKey::LaunchPrime => return self.launch_app("3201512006785"),
            RemoteKey::LaunchBrowser => return self.launch_app("org.tizen.browser"),
            RemoteKey::LaunchSpotify => return self.launch_app("3201606009684"),
            _ => {}
        }

        let code = match key {
            RemoteKey::Power => "KEY_POWER",
            RemoteKey::PowerOff => "KEY_POWEROFF",
            RemoteKey::PowerOn => "KEY_POWERON",
            RemoteKey::Mute => "KEY_MUTE",
            RemoteKey::VolUp => "KEY_VOLUP",
            RemoteKey::VolDown => "KEY_VOLDOWN",
            RemoteKey::ChUp => "KEY_CHUP",
            RemoteKey::ChDown => "KEY_CHDOWN",
            RemoteKey::Up => "KEY_UP",
            RemoteKey::Down => "KEY_DOWN",
            RemoteKey::Left => "KEY_LEFT",
            RemoteKey::Right => "KEY_RIGHT",
            RemoteKey::Ok => "KEY_ENTER",
            RemoteKey::Back => "KEY_RETURN",
            RemoteKey::Home => "KEY_HOME",
            RemoteKey::Menu => "KEY_MENU",
            RemoteKey::Settings => "KEY_MENU",
            RemoteKey::Source => "KEY_SOURCE",
            RemoteKey::Info => "KEY_INFO",
            RemoteKey::Exit => "KEY_EXIT",
            RemoteKey::Play => "KEY_PLAY",
            RemoteKey::Pause => "KEY_PAUSE",
            RemoteKey::PlayPause => "KEY_PLAY_BACK",
            RemoteKey::Stop => "KEY_STOP",
            RemoteKey::Rewind => "KEY_REWIND",
            RemoteKey::FastForward => "KEY_FF",
            RemoteKey::Next => "KEY_FF_",
            RemoteKey::Prev => "KEY_REWIND_",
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
            RemoteKey::Blue => "KEY_CYAN",
            RemoteKey::Hdmi1 => "KEY_HDMI1",
            RemoteKey::Hdmi2 => "KEY_HDMI2",
            RemoteKey::Hdmi3 => "KEY_HDMI3",
            RemoteKey::Av => "KEY_AV1",
            _ => "KEY_ENTER",
        };
        let msg = format!(
            r#"{{"method":"ms.remote.control","params":{{"Cmd":"Click","DataOfCmd":"{}","Option":"false","TypeOfRemote":"SendRemoteKey"}}}}"#,
            code
        );
        self.send_json(&msg)
    }
}
