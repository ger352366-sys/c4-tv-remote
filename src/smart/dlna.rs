#![allow(dead_code)]
use super::ws::http_request;
use crate::ir::database::RemoteKey;

/// Universal DLNA/UPnP MediaRenderer SOAP fallback (works on most Smart TVs & Android boxes)
pub fn send_dlna_key(
    host: &str,
    port: u16,
    render_ctrl_path: &str,
    av_ctrl_path: &str,
    vol_level: &mut i32,
    muted: &mut bool,
    key: RemoteKey,
) -> Result<(), String> {
    match key {
        RemoteKey::VolUp | RemoteKey::VolDown => {
            *vol_level = (*vol_level + if key == RemoteKey::VolUp { 4 } else { -4 }).clamp(0, 100);
            let body = format!(
                r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetVolume xmlns:u="urn:schemas-upnp-org:service:RenderingControl:1"><InstanceID>0</InstanceID><Channel>Master</Channel><DesiredVolume>{}</DesiredVolume></u:SetVolume></s:Body></s:Envelope>"#,
                *vol_level
            );
            let path = if render_ctrl_path.is_empty() { "/upnp/control/RenderingControl1" } else { render_ctrl_path };
            http_request(
                host,
                port,
                "POST",
                path,
                &[
                    ("Content-Type", "text/xml; charset=\"utf-8\""),
                    ("SOAPACTION", "\"urn:schemas-upnp-org:service:RenderingControl:1#SetVolume\""),
                ],
                body.as_bytes(),
                false,
                1400,
            )?;
            Ok(())
        }
        RemoteKey::Mute => {
            *muted = !*muted;
            let body = format!(
                r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetMute xmlns:u="urn:schemas-upnp-org:service:RenderingControl:1"><InstanceID>0</InstanceID><Channel>Master</Channel><DesiredMute>{}</DesiredMute></u:SetMute></s:Body></s:Envelope>"#,
                if *muted { 1 } else { 0 }
            );
            let path = if render_ctrl_path.is_empty() { "/upnp/control/RenderingControl1" } else { render_ctrl_path };
            http_request(
                host,
                port,
                "POST",
                path,
                &[
                    ("Content-Type", "text/xml; charset=\"utf-8\""),
                    ("SOAPACTION", "\"urn:schemas-upnp-org:service:RenderingControl:1#SetMute\""),
                ],
                body.as_bytes(),
                false,
                1400,
            )?;
            Ok(())
        }
        RemoteKey::Play | RemoteKey::Pause | RemoteKey::PlayPause | RemoteKey::Stop | RemoteKey::Next | RemoteKey::Prev => {
            let action = match key {
                RemoteKey::Play | RemoteKey::PlayPause => "Play",
                RemoteKey::Pause => "Pause",
                RemoteKey::Stop => "Stop",
                RemoteKey::Next => "Next",
                _ => "Previous",
            };
            let extra = if action == "Play" { "<Speed>1</Speed>" } else { "" };
            let body = format!(
                r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:{0} xmlns:u="urn:schemas-upnp-org:service:AVTransport:1"><InstanceID>0</InstanceID>{1}</u:{0}></s:Body></s:Envelope>"#,
                action, extra
            );
            let soap_act = format!("\"urn:schemas-upnp-org:service:AVTransport:1#{}\"", action);
            let path = if av_ctrl_path.is_empty() { "/upnp/control/AVTransport1" } else { av_ctrl_path };
            http_request(
                host,
                port,
                "POST",
                path,
                &[
                    ("Content-Type", "text/xml; charset=\"utf-8\""),
                    ("SOAPACTION", &soap_act),
                ],
                body.as_bytes(),
                false,
                1400,
            )?;
            Ok(())
        }
        _ => Err("DLNA chỉ hỗ trợ Âm lượng / Tắt tiếng / Phát Media".to_string()),
    }
}
