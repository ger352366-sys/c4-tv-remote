#![allow(dead_code)]
use super::ws::http_request;
use crate::ir::database::RemoteKey;

/// Sony Bravia IP Control (IRCC-IP SOAP + JSON-RPC audio/app)
pub fn send_sony_key(host: &str, psk: &str, key: RemoteKey) -> Result<(), String> {
    if key == RemoteKey::VolUp || key == RemoteKey::VolDown || key == RemoteKey::Mute {
        let body = match key {
            RemoteKey::VolUp => r#"{"method":"setAudioVolume","id":1,"params":[{"volume":"+1","target":"speaker"}],"version":"1.0"}"#,
            RemoteKey::VolDown => r#"{"method":"setAudioVolume","id":1,"params":[{"volume":"-1","target":"speaker"}],"version":"1.0"}"#,
            _ => r#"{"method":"setAudioMute","id":1,"params":[{"status":true}],"version":"1.0"}"#,
        };
        let mut hdrs = vec![("Content-Type", "application/json")];
        if !psk.is_empty() {
            hdrs.push(("X-Auth-PSK", psk));
        }
        if let Ok((st, _)) = http_request(host, 80, "POST", "/sony/audio", &hdrs, body.as_bytes(), false, 1500) {
            if st >= 200 && st < 300 {
                return Ok(());
            }
        }
    }

    // Standard Sony Bravia IRCC-IP codes
    let ircc = match key {
        RemoteKey::Power => "AAAAAQAAAAEAAAAVAw==",
        RemoteKey::PowerOff => "AAAAAQAAAAEAAAAvAw==",
        RemoteKey::PowerOn => "AAAAAQAAAAEAAAAuAw==",
        RemoteKey::Mute => "AAAAAQAAAAEAAAAUAw==",
        RemoteKey::VolUp => "AAAAAQAAAAEAAAASAw==",
        RemoteKey::VolDown => "AAAAAQAAAAEAAAATAw==",
        RemoteKey::ChUp => "AAAAAQAAAAEAAAAQAw==",
        RemoteKey::ChDown => "AAAAAQAAAAEAAAARAw==",
        RemoteKey::Up => "AAAAAQAAAAEAAAB0Aw==",
        RemoteKey::Down => "AAAAAQAAAAEAAAB1Aw==",
        RemoteKey::Left => "AAAAAQAAAAEAAAA0Aw==",
        RemoteKey::Right => "AAAAAQAAAAEAAAAzAw==",
        RemoteKey::Ok => "AAAAAQAAAAEAAABlAw==",
        RemoteKey::Back => "AAAAAgAAAJcAAAAjAw==",
        RemoteKey::Home => "AAAAAQAAAAEAAABgAw==",
        RemoteKey::Menu | RemoteKey::Settings => "AAAAAgAAAJcAAAA2Aw==",
        RemoteKey::Source => "AAAAAQAAAAEAAAAlAw==",
        RemoteKey::Info => "AAAAAQAAAAEAAAA6Aw==",
        RemoteKey::Exit => "AAAAAQAAAAEAAABjAw==",
        RemoteKey::Play => "AAAAAgAAAJcAAAAaAw==",
        RemoteKey::Pause | RemoteKey::PlayPause => "AAAAAgAAAJcAAAAZAw==",
        RemoteKey::Stop => "AAAAAgAAAJcAAAAYAw==",
        RemoteKey::Rewind => "AAAAAgAAAJcAAAAbAw==",
        RemoteKey::FastForward => "AAAAAgAAAJcAAAAcAw==",
        RemoteKey::Num0 => "AAAAAQAAAAEAAAAJAw==",
        RemoteKey::Num1 => "AAAAAQAAAAEAAAAAAw==",
        RemoteKey::Num2 => "AAAAAQAAAAEAAAABAw==",
        RemoteKey::Num3 => "AAAAAQAAAAEAAAACAw==",
        RemoteKey::Num4 => "AAAAAQAAAAEAAAADAw==",
        RemoteKey::Num5 => "AAAAAQAAAAEAAAAEAw==",
        RemoteKey::Num6 => "AAAAAQAAAAEAAAAFAw==",
        RemoteKey::Num7 => "AAAAAQAAAAEAAAAGAw==",
        RemoteKey::Num8 => "AAAAAQAAAAEAAAAHAw==",
        RemoteKey::Num9 => "AAAAAQAAAAEAAAAIAw==",
        RemoteKey::Red => "AAAAAgAAAJcAAAAlAw==",
        RemoteKey::Green => "AAAAAgAAAJcAAAAmAw==",
        RemoteKey::Yellow => "AAAAAgAAAJcAAAAnAw==",
        RemoteKey::Blue => "AAAAAgAAAJcAAAAkAw==",
        RemoteKey::Hdmi1 => "AAAAAgAAABoAAABaAw==",
        RemoteKey::Hdmi2 => "AAAAAgAAABoAAABbAw==",
        RemoteKey::Hdmi3 => "AAAAAgAAABoAAABcAw==",
        RemoteKey::LaunchNetflix => "AAAAAgAAABoAAAB8Aw==",
        RemoteKey::LaunchYoutube => "AAAAAgAAAMQAAABHAw==",
        _ => "AAAAAQAAAAEAAABlAw==",
    };

    let soap = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:X_SendIRCC xmlns:u="urn:schemas-sony-com:service:IRCC:1"><IRCCCode>{}</IRCCCode></u:X_SendIRCC></s:Body></s:Envelope>"#,
        ircc
    );
    let mut hdrs = vec![
        ("Content-Type", "text/xml; charset=UTF-8"),
        ("SOAPACTION", "\"urn:schemas-sony-com:service:IRCC:1#X_SendIRCC\""),
    ];
    if !psk.is_empty() {
        hdrs.push(("X-Auth-PSK", psk));
    }
    let (st, _) = http_request(host, 80, "POST", "/sony/IRCC", &hdrs, soap.as_bytes(), false, 1500)?;
    if st == 403 {
        return Err("Sony TV cần mã Pre-Shared Key (X-Auth-PSK) trong Cài đặt TV".to_string());
    }
    Ok(())
}
