#![allow(dead_code)]
use super::crypto::{json_escape, url_encode};
use super::ws::http_request;
use crate::ir::database::RemoteKey;

pub fn send_roku_key(host: &str, key: RemoteKey) -> Result<(), String> {
    match key {
        RemoteKey::LaunchYoutube => {
            let _ = http_request(host, 8060, "POST", "/launch/837", &[], &[], false, 1500)?;
            return Ok(());
        }
        RemoteKey::LaunchNetflix => {
            let _ = http_request(host, 8060, "POST", "/launch/12", &[], &[], false, 1500)?;
            return Ok(());
        }
        RemoteKey::LaunchPrime => {
            let _ = http_request(host, 8060, "POST", "/launch/13", &[], &[], false, 1500)?;
            return Ok(());
        }
        RemoteKey::LaunchSpotify => {
            let _ = http_request(host, 8060, "POST", "/launch/22297", &[], &[], false, 1500)?;
            return Ok(());
        }
        _ => {}
    }

    let k = match key {
        RemoteKey::Power => "Power",
        RemoteKey::PowerOn => "PowerOn",
        RemoteKey::PowerOff => "PowerOff",
        RemoteKey::Mute => "VolumeMute",
        RemoteKey::VolUp => "VolumeUp",
        RemoteKey::VolDown => "VolumeDown",
        RemoteKey::ChUp => "ChannelUp",
        RemoteKey::ChDown => "ChannelDown",
        RemoteKey::Up => "Up",
        RemoteKey::Down => "Down",
        RemoteKey::Left => "Left",
        RemoteKey::Right => "Right",
        RemoteKey::Ok => "Select",
        RemoteKey::Back => "Back",
        RemoteKey::Home => "Home",
        RemoteKey::Menu | RemoteKey::Settings => "Info",
        RemoteKey::Info => "Info",
        RemoteKey::Play | RemoteKey::Pause | RemoteKey::PlayPause => "Play",
        RemoteKey::Rewind => "Rev",
        RemoteKey::FastForward => "Fwd",
        RemoteKey::Hdmi1 => "InputHDMI1",
        RemoteKey::Hdmi2 => "InputHDMI2",
        RemoteKey::Hdmi3 => "InputHDMI3",
        RemoteKey::Av => "InputAV1",
        RemoteKey::Source => "InputTuner",
        _ => "Select",
    };
    http_request(host, 8060, "POST", &format!("/keypress/{}", k), &[], &[], false, 1500)?;
    Ok(())
}

pub fn send_roku_text(host: &str, text: &str) -> Result<(), String> {
    for ch in text.chars() {
        let enc = url_encode(&ch.to_string());
        let path = format!("/keypress/Lit_{}", enc);
        http_request(host, 8060, "POST", &path, &[], &[], false, 1000)?;
    }
    Ok(())
}

pub fn send_philips_key(host: &str, key: RemoteKey, use_tls: bool) -> Result<(), String> {
    let k = match key {
        RemoteKey::Power | RemoteKey::PowerOff | RemoteKey::PowerOn => "Standby",
        RemoteKey::Mute => "Mute",
        RemoteKey::VolUp => "VolumeUp",
        RemoteKey::VolDown => "VolumeDown",
        RemoteKey::ChUp => "ChannelStepUp",
        RemoteKey::ChDown => "ChannelStepDown",
        RemoteKey::Up => "CursorUp",
        RemoteKey::Down => "CursorDown",
        RemoteKey::Left => "CursorLeft",
        RemoteKey::Right => "CursorRight",
        RemoteKey::Ok => "Confirm",
        RemoteKey::Back => "Back",
        RemoteKey::Home => "Home",
        RemoteKey::Menu | RemoteKey::Settings => "Options",
        RemoteKey::Source => "Source",
        RemoteKey::Info => "Info",
        RemoteKey::Exit => "Exit",
        RemoteKey::Play => "Play",
        RemoteKey::Pause | RemoteKey::PlayPause => "Pause",
        RemoteKey::Stop => "Stop",
        RemoteKey::Rewind => "Rewind",
        RemoteKey::FastForward => "FastForward",
        RemoteKey::Num0 => "Digit0",
        RemoteKey::Num1 => "Digit1",
        RemoteKey::Num2 => "Digit2",
        RemoteKey::Num3 => "Digit3",
        RemoteKey::Num4 => "Digit4",
        RemoteKey::Num5 => "Digit5",
        RemoteKey::Num6 => "Digit6",
        RemoteKey::Num7 => "Digit7",
        RemoteKey::Num8 => "Digit8",
        RemoteKey::Num9 => "Digit9",
        RemoteKey::Red => "RedColour",
        RemoteKey::Green => "GreenColour",
        RemoteKey::Yellow => "YellowColour",
        RemoteKey::Blue => "BlueColour",
        _ => "Confirm",
    };
    let port = if use_tls { 1926 } else { 1925 };
    let body = format!(r#"{{"key":"{}"}}"#, json_escape(k));
    let _ = http_request(
        host,
        port,
        "POST",
        "/6/input/key",
        &[("Content-Type", "application/json")],
        body.as_bytes(),
        use_tls,
        1500,
    )?;
    Ok(())
}
