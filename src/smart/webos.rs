#![allow(dead_code)]
use super::crypto::{json_escape, json_find_str};
use super::ws::{WsClient, WsFrame};
use crate::ir::database::RemoteKey;

pub struct WebOsClient {
    host: String,
    main_ws: Option<WsClient>,
    ptr_ws: Option<WsClient>,
    client_key: String,
    use_tls: bool,
    msg_id: u64,
    muted: bool,
}

impl WebOsClient {
    pub fn new(host: &str, client_key: &str, use_tls: bool) -> Self {
        Self {
            host: host.to_string(),
            main_ws: None,
            ptr_ws: None,
            client_key: client_key.to_string(),
            use_tls,
            msg_id: 1,
            muted: false,
        }
    }

    pub fn client_key(&self) -> &str {
        &self.client_key
    }

    pub fn connect(&mut self) -> Result<bool, String> {
        let port = if self.use_tls { 3001 } else { 3000 };
        let mut ws = match WsClient::connect(&self.host, port, "/", self.use_tls, 2200) {
            Ok(w) => w,
            Err(e) => {
                // Fallback plain <-> tls
                let alt_tls = !self.use_tls;
                let alt_port = if alt_tls { 3001 } else { 3000 };
                let w = WsClient::connect(&self.host, alt_port, "/", alt_tls, 2200)
                    .map_err(|_| e)?;
                self.use_tls = alt_tls;
                w
            }
        };

        let reg_payload = format!(
            r#"{{"id":"reg_0","type":"register","payload":{{"forcePairing":false,"pairingType":"PROMPT","client-key":"{}","manifest":{{"manifestVersion":1,"appVersion":"1.0","permissions":["LAUNCH","LAUNCH_WEBAPP","APP_TO_APP","CLOSE","TEST_OPEN","TEST_PROTECTED","CONTROL_AUDIO","CONTROL_DISPLAY","CONTROL_INPUT_JOYSTICK","CONTROL_INPUT_MEDIA_RECORDING","CONTROL_INPUT_MEDIA_PLAYBACK","CONTROL_INPUT_TV","CONTROL_POWER","CONTROL_INPUT_TEXT","CONTROL_MOUSE_AND_KEYBOARD","READ_INSTALLED_APPS","READ_LGE_SDX","READ_NOTIFICATIONS","SEARCH","WRITE_SETTINGS","WRITE_NOTIFICATION_ALERT","CONTROL_POWER","READ_CURRENT_CHANNEL","READ_RUNNING_APPS","READ_UPDATE_INFO","UPDATE_FROM_REMOTE_APP","READ_LGE_TV_INPUT_EVENTS","READ_TV_CURRENT_TIME"]}}}}}}"#,
            json_escape(&self.client_key)
        );
        ws.send_text(&reg_payload)?;
        ws.set_read_timeout_ms(2000);

        let mut registered = false;
        let mut need_prompt = false;
        for _ in 0..8 {
            match ws.recv_frame() {
                Ok(WsFrame::Text(txt)) => {
                    if txt.contains("\"registered\"") {
                        if let Some(k) = json_find_str(&txt, "client-key") {
                            self.client_key = k;
                        }
                        registered = true;
                        break;
                    } else if txt.contains("\"PROMPT\"") || txt.contains("pairingType") {
                        need_prompt = true;
                    } else if txt.contains("\"error\"") {
                        return Err("webOS từ chối ghép nối".to_string());
                    }
                }
                Ok(WsFrame::Ping(p)) => {
                    let _ = ws.send_pong(&p);
                }
                Ok(WsFrame::Close) => break,
                _ => break,
            }
        }
        ws.set_read_timeout_ms(120);
        self.main_ws = Some(ws);
        if registered {
            let _ = self.ensure_pointer_socket();
        }
        Ok(registered || need_prompt)
    }

    fn next_id(&mut self) -> String {
        self.msg_id += 1;
        format!("c4_{}", self.msg_id)
    }

    fn send_ssap(&mut self, uri: &str, payload_json: &str) -> Result<(), String> {
        if self.main_ws.is_none() {
            self.connect()?;
        }
        let id = self.next_id();
        let msg = if payload_json.is_empty() {
            format!(r#"{{"id":"{}","type":"request","uri":"{}"}}"#, id, uri)
        } else {
            format!(
                r#"{{"id":"{}","type":"request","uri":"{}","payload":{}}}"#,
                id, uri, payload_json
            )
        };
        if let Some(ws) = &mut self.main_ws {
            if ws.send_text(&msg).is_err() {
                self.main_ws = None;
                self.connect()?;
                if let Some(ws2) = &mut self.main_ws {
                    ws2.send_text(&msg)?;
                }
            }
        }
        Ok(())
    }

    fn ensure_pointer_socket(&mut self) -> Result<(), String> {
        if self.ptr_ws.is_some() {
            return Ok(());
        }
        self.send_ssap("ssap://com.webos.service.networkinput/getPointerInputSocket", "")?;
        if let Some(ws) = &mut self.main_ws {
            ws.set_read_timeout_ms(1200);
            for _ in 0..5 {
                if let Ok(WsFrame::Text(txt)) = ws.recv_frame() {
                    if let Some(sock_path) = json_find_str(&txt, "socketPath") {
                        // socketPath is like "ws://192.168.1.10:3000/resources/.../netinput.pointer.sock"
                        if let Some(idx) = sock_path.find("/resources/") {
                            let path = &sock_path[idx..];
                            let use_tls = sock_path.starts_with("wss://");
                            let port = if use_tls { 3001 } else { 3000 };
                            if let Ok(pws) = WsClient::connect(&self.host, port, path, use_tls, 1500) {
                                self.ptr_ws = Some(pws);
                                break;
                            }
                        }
                    }
                }
            }
            ws.set_read_timeout_ms(120);
        }
        Ok(())
    }

    fn send_pointer_cmd(&mut self, cmd: &str) -> Result<(), String> {
        self.ensure_pointer_socket()?;
        if let Some(pws) = &mut self.ptr_ws {
            if pws.send_text(cmd).is_err() {
                self.ptr_ws = None;
                self.ensure_pointer_socket()?;
                if let Some(pws2) = &mut self.ptr_ws {
                    pws2.send_text(cmd)?;
                }
            }
            Ok(())
        } else {
            Err("Không mở được pointer socket".to_string())
        }
    }

    pub fn send_touch_delta(&mut self, dx: f32, dy: f32) -> Result<(), String> {
        let cmd = format!("type:move\ndx:{}\ndy:{}\ndown:0\n\n", dx.round() as i32, dy.round() as i32);
        self.send_pointer_cmd(&cmd)
    }

    pub fn send_touch_click(&mut self) -> Result<(), String> {
        self.send_pointer_cmd("type:click\n\n")
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        let payload = format!(r#"{{"text":"{}","replace":0}}"#, json_escape(text));
        self.send_ssap("ssap://com.webos.service.ime/insertText", &payload)?;
        self.send_ssap("ssap://com.webos.service.ime/sendEnterKey", "")
    }

    pub fn send_key(&mut self, key: RemoteKey) -> Result<(), String> {
        match key {
            RemoteKey::Power | RemoteKey::PowerOff => self.send_ssap("ssap://system/turnOff", ""),
            RemoteKey::VolUp => self.send_ssap("ssap://audio/volumeUp", ""),
            RemoteKey::VolDown => self.send_ssap("ssap://audio/volumeDown", ""),
            RemoteKey::Mute => {
                self.muted = !self.muted;
                self.send_ssap("ssap://audio/setMute", &format!(r#"{{"mute":{}}}"#, self.muted))
            }
            RemoteKey::ChUp => self.send_ssap("ssap://tv/channelUp", ""),
            RemoteKey::ChDown => self.send_ssap("ssap://tv/channelDown", ""),
            RemoteKey::Play => self.send_ssap("ssap://media.controls/play", ""),
            RemoteKey::Pause | RemoteKey::PlayPause => self.send_ssap("ssap://media.controls/pause", ""),
            RemoteKey::Stop => self.send_ssap("ssap://media.controls/stop", ""),
            RemoteKey::Rewind => self.send_ssap("ssap://media.controls/rewind", ""),
            RemoteKey::FastForward => self.send_ssap("ssap://media.controls/fastForward", ""),
            RemoteKey::LaunchYoutube => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"youtube.leanback.v4"}"#),
            RemoteKey::LaunchNetflix => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"netflix"}"#),
            RemoteKey::LaunchPrime => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"amazon"}"#),
            RemoteKey::LaunchBrowser => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"com.webos.app.browser"}"#),
            RemoteKey::LaunchSpotify => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"spotify-beehive"}"#),
            RemoteKey::Hdmi1 => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"com.webos.app.hdmi1"}"#),
            RemoteKey::Hdmi2 => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"com.webos.app.hdmi2"}"#),
            RemoteKey::Hdmi3 => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"com.webos.app.hdmi3"}"#),
            RemoteKey::Settings => self.send_ssap("ssap://system.launcher/launch", r#"{"id":"com.palm.app.settings"}"#),
            _ => {
                let btn = match key {
                    RemoteKey::Up => "UP",
                    RemoteKey::Down => "DOWN",
                    RemoteKey::Left => "LEFT",
                    RemoteKey::Right => "RIGHT",
                    RemoteKey::Ok => "ENTER",
                    RemoteKey::Back => "BACK",
                    RemoteKey::Home => "HOME",
                    RemoteKey::Menu => "MENU",
                    RemoteKey::Info => "INFO",
                    RemoteKey::Exit => "EXIT",
                    RemoteKey::Source => "INPUT_HUB",
                    RemoteKey::Num0 => "0",
                    RemoteKey::Num1 => "1",
                    RemoteKey::Num2 => "2",
                    RemoteKey::Num3 => "3",
                    RemoteKey::Num4 => "4",
                    RemoteKey::Num5 => "5",
                    RemoteKey::Num6 => "6",
                    RemoteKey::Num7 => "7",
                    RemoteKey::Num8 => "8",
                    RemoteKey::Num9 => "9",
                    RemoteKey::Red => "RED",
                    RemoteKey::Green => "GREEN",
                    RemoteKey::Yellow => "YELLOW",
                    RemoteKey::Blue => "BLUE",
                    _ => "ENTER",
                };
                self.send_pointer_cmd(&format!("type:button\nname:{}\n\n", btn))
            }
        }
    }
}
