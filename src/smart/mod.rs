#![allow(dead_code)]
pub mod android_tv;
pub mod crypto;
pub mod discovery;
pub mod dlna;
pub mod roku;
pub mod sony;
pub mod tizen;
pub mod vidaa;
pub mod webos;
pub mod wol;
pub mod ws;

use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use android_tv::AndroidTvClient;
use discovery::{discover_all, DiscoveredTv, SmartKind};
use tizen::TizenClient;
use vidaa::VidaaClient;
use webos::WebOsClient;

use crate::ir::broadlink::{self, BroadlinkDevice};
use crate::ir::database::RemoteKey;
use crate::ir::protocols::IrFrame;

#[derive(Clone, Debug)]
pub enum WorkerMsg {
    ScanLan,
    Connect(DiscoveredTv),
    SendKey(RemoteKey),
    TouchDelta(f32, f32),
    TouchClick,
    SendText(String),
    SubmitPin(String),
    SendBroadlinkIr(IrFrame),
    WakeOnLan(String, String),
}

#[derive(Clone, Debug)]
pub struct SmartStatusSnapshot {
    pub scanning: bool,
    pub connected: bool,
    pub active_tv: Option<DiscoveredTv>,
    pub discovered: Vec<DiscoveredTv>,
    pub broadlink_count: usize,
    pub status_text: String,
    pub need_pin: bool,
    pub last_toast: Option<String>,
    pub local_ip: String,
}

impl SmartStatusSnapshot {
    pub fn new() -> Self {
        Self {
            scanning: false,
            connected: false,
            active_tv: None,
            discovered: Vec::new(),
            broadlink_count: 0,
            status_text: "Chế độ Hồng ngoại (IR)".to_string(),
            need_pin: false,
            last_toast: None,
            local_ip: discovery::local_ipv4()
                .map(|ip| ip.to_string())
                .unwrap_or_else(|| "Chưa có Wi-Fi".to_string()),
        }
    }
}

enum ActiveClient {
    None,
    Lg(WebOsClient),
    Samsung(TizenClient),
    Android(AndroidTvClient),
    Vidaa(VidaaClient),
    Stateless(DiscoveredTv, i32, bool),
}

pub struct SmartController {
    tx: mpsc::Sender<WorkerMsg>,
    pub snapshot: Arc<Mutex<SmartStatusSnapshot>>,
}

impl SmartController {
    pub fn spawn(save_dir: String) -> Self {
        let (tx, rx) = mpsc::channel::<WorkerMsg>();
        let snapshot = Arc::new(Mutex::new(SmartStatusSnapshot::new()));
        let snap_bg = Arc::clone(&snapshot);

        thread::spawn(move || {
            let mut client = ActiveClient::None;
            let mut broadlink_devs: Vec<BroadlinkDevice> = Vec::new();
            let mut saved_tokens = load_tokens(&save_dir);

            let saved_tvs = load_saved_tvs(&save_dir);
            if !saved_tvs.is_empty() {
                if let Ok(mut s) = snap_bg.lock() {
                    s.discovered = saved_tvs;
                }
            }

            while let Ok(msg) = rx.recv() {
                match msg {
                    WorkerMsg::ScanLan => {
                        let local = discovery::local_ipv4();
                        if let Ok(mut s) = snap_bg.lock() {
                            s.scanning = true;
                            s.status_text = "Đang quét mạng LAN...".to_string();
                            s.local_ip = local
                                .map(|i| i.to_string())
                                .unwrap_or_else(|| "Chưa có Wi-Fi".to_string());
                        }
                        crate::jni::request_render();
                        crate::jni::acquire_multicast_lock(true);
                        let (mut tvs, bls) = discover_all(local);
                        crate::jni::acquire_multicast_lock(false);

                        for tv in &mut tvs {
                            if let Some((tok, mac)) = saved_tokens.get(&tv.ip) {
                                if !tok.is_empty() {
                                    tv.token = tok.clone();
                                }
                                if tv.mac.is_empty() && !mac.is_empty() {
                                    tv.mac = mac.clone();
                                }
                            }
                        }
                        broadlink_devs = bls;
                        save_tvs(&save_dir, &tvs);

                        if let Ok(mut s) = snap_bg.lock() {
                            s.scanning = false;
                            s.broadlink_count = broadlink_devs.len();
                            s.discovered = tvs;
                            let n = s.discovered.len();
                            s.status_text = if n > 0 {
                                format!("Tìm thấy {} Smart TV", n)
                            } else {
                                "Không thấy Smart TV trên LAN".to_string()
                            };
                            s.last_toast = Some(if n > 0 {
                                format!("Đã tìm thấy {} TV qua Wi-Fi", n)
                            } else {
                                "Chưa thấy Smart TV — kiểm tra cùng mạng Wi-Fi".to_string()
                            });
                        }
                        crate::jni::request_render();
                    }

                    WorkerMsg::Connect(mut tv) => {
                        if let Some((tok, _)) = saved_tokens.get(&tv.ip) {
                            if tv.token.is_empty() {
                                tv.token = tok.clone();
                            }
                        }
                        if let Ok(mut s) = snap_bg.lock() {
                            s.status_text = format!("Đang kết nối {}...", tv.name);
                            s.need_pin = false;
                        }
                        crate::jni::request_render();

                        let res = match tv.kind {
                            SmartKind::LgWebOs => {
                                let mut c = WebOsClient::new(&tv.ip, &tv.token, tv.use_tls);
                                match c.connect() {
                                    Ok(_) => {
                                        if !c.client_key().is_empty() {
                                            tv.token = c.client_key().to_string();
                                            saved_tokens.insert(tv.ip.clone(), (tv.token.clone(), tv.mac.clone()));
                                            save_tokens(&save_dir, &saved_tokens);
                                        }
                                        client = ActiveClient::Lg(c);
                                        Ok("Đã kết nối LG webOS — bấm Cho phép trên TV nếu hiện".to_string())
                                    }
                                    Err(e) => Err(e),
                                }
                            }
                            SmartKind::SamsungTizen => {
                                let mut c = TizenClient::new(&tv.ip, &tv.token, tv.use_tls);
                                match c.connect() {
                                    Ok(_) => {
                                        if !c.token().is_empty() {
                                            tv.token = c.token().to_string();
                                            saved_tokens.insert(tv.ip.clone(), (tv.token.clone(), tv.mac.clone()));
                                            save_tokens(&save_dir, &saved_tokens);
                                        }
                                        client = ActiveClient::Samsung(c);
                                        Ok("Đã kết nối Samsung Tizen".to_string())
                                    }
                                    Err(e) => Err(e),
                                }
                            }
                            SmartKind::AndroidTv => {
                                let mut c = AndroidTvClient::new(&tv.ip);
                                match c.connect() {
                                    Ok(_) => {
                                        client = ActiveClient::Android(c);
                                        Ok("Đã kết nối Android / Google TV".to_string())
                                    }
                                    Err(_) => match c.start_pairing() {
                                        Ok(_) => {
                                            client = ActiveClient::Android(c);
                                            if let Ok(mut s) = snap_bg.lock() {
                                                s.need_pin = true;
                                            }
                                            Ok("Nhập mã PIN 6 ký tự trên màn hình TV".to_string())
                                        }
                                        Err(e2) => {
                                            client = ActiveClient::Android(c);
                                            Err(e2)
                                        }
                                    },
                                }
                            }
                            SmartKind::Vidaa => {
                                let mut c = VidaaClient::new(&tv.ip);
                                match c.connect() {
                                    Ok(_) => {
                                        client = ActiveClient::Vidaa(c);
                                        Ok("Đã kết nối Toshiba / Hisense VIDAA".to_string())
                                    }
                                    Err(e) => Err(e),
                                }
                            }
                            SmartKind::SonyBravia | SmartKind::Roku | SmartKind::Philips | SmartKind::Dlna => {
                                let label = tv.kind.label();
                                client = ActiveClient::Stateless(tv.clone(), 30, false);
                                Ok(format!("Đã chọn {} ({})", tv.name, label))
                            }
                        };

                        if let Ok(mut s) = snap_bg.lock() {
                            match res {
                                Ok(msg) => {
                                    s.connected = true;
                                    s.active_tv = Some(tv);
                                    s.status_text = msg.clone();
                                    s.last_toast = Some(msg);
                                }
                                Err(e) => {
                                    s.connected = false;
                                    s.active_tv = Some(tv);
                                    s.status_text = e.clone();
                                    s.last_toast = Some(e);
                                }
                            }
                        }
                        crate::jni::request_render();
                    }

                    WorkerMsg::SubmitPin(pin) => {
                        match &mut client {
                            ActiveClient::Android(c) => {
                                let res = c.submit_pairing_pin(&pin);
                                if let Ok(mut s) = snap_bg.lock() {
                                    s.need_pin = false;
                                    match res {
                                        Ok(_) => {
                                            s.connected = true;
                                            s.status_text = "Ghép nối TV thành công!".to_string();
                                            s.last_toast = Some("Ghép nối TV thành công!".to_string());
                                        }
                                        Err(e) => {
                                            s.connected = false;
                                            s.last_toast = Some(e);
                                        }
                                    }
                                }
                            }
                            ActiveClient::Vidaa(c) => {
                                let res = c.send_pin(&pin);
                                if let Ok(mut s) = snap_bg.lock() {
                                    s.need_pin = false;
                                    if let Err(e) = res {
                                        s.last_toast = Some(e);
                                    } else {
                                        s.connected = true;
                                        s.last_toast = Some("Đã gửi mã PIN VIDAA".to_string());
                                    }
                                }
                            }
                            _ => {}
                        }
                        crate::jni::request_render();
                    }

                    WorkerMsg::SendKey(key) => {
                        let mut trigger_pair = false;
                        let res = match &mut client {
                            ActiveClient::None => Err("Chưa chọn Smart TV".to_string()),
                            ActiveClient::Lg(c) => {
                                let r = c.send_key(key);
                                if !c.client_key().is_empty() {
                                    if let Ok(mut s) = snap_bg.lock() {
                                        if let Some(tv) = &mut s.active_tv {
                                            tv.token = c.client_key().to_string();
                                            saved_tokens.insert(tv.ip.clone(), (tv.token.clone(), tv.mac.clone()));
                                            save_tokens(&save_dir, &saved_tokens);
                                        }
                                    }
                                }
                                r
                            }
                            ActiveClient::Samsung(c) => c.send_key(key),
                            ActiveClient::Android(c) => match c.send_key(key) {
                                Err(ref e) if e == "NEEDS_PAIR" => {
                                    if c.start_pairing().is_ok() {
                                        trigger_pair = true;
                                        Err("TV yêu cầu ghép nối mã PIN 6 ký tự".to_string())
                                    } else {
                                        Err("Không kết nối được Android TV".to_string())
                                    }
                                }
                                other => other,
                            },
                            ActiveClient::Vidaa(c) => c.send_key(key),
                            ActiveClient::Stateless(tv, vol, muted) => match tv.kind {
                                SmartKind::Roku => roku::send_roku_key(&tv.ip, key),
                                SmartKind::Philips => roku::send_philips_key(&tv.ip, key, tv.use_tls),
                                SmartKind::SonyBravia => sony::send_sony_key(&tv.ip, &tv.psk, key),
                                SmartKind::Dlna => dlna::send_dlna_key(
                                    &tv.ip,
                                    tv.port,
                                    &tv.dlna_render_path,
                                    &tv.dlna_av_path,
                                    vol,
                                    muted,
                                    key,
                                ),
                                _ => Ok(()),
                            },
                        };
                        if trigger_pair {
                            if let Ok(mut s) = snap_bg.lock() {
                                s.need_pin = true;
                                s.connected = false;
                                s.last_toast = Some("Nhập mã PIN hiện trên màn hình TV".to_string());
                            }
                            crate::jni::request_render();
                        } else if let Err(e) = res {
                            if let Ok(mut s) = snap_bg.lock() {
                                s.last_toast = Some(e);
                            }
                            crate::jni::request_render();
                        }
                    }

                    WorkerMsg::TouchDelta(dx, dy) => {
                        let mut sum_x = dx;
                        let mut sum_y = dy;
                        while let Ok(WorkerMsg::TouchDelta(nx, ny)) = rx.try_recv() {
                            sum_x += nx;
                            sum_y += ny;
                        }
                        match &mut client {
                            ActiveClient::Lg(c) => { let _ = c.send_touch_delta(sum_x, sum_y); }
                            ActiveClient::Samsung(c) => { let _ = c.send_touch_delta(sum_x, sum_y); }
                            _ => {}
                        }
                    }

                    WorkerMsg::TouchClick => match &mut client {
                        ActiveClient::Lg(c) => { let _ = c.send_touch_click(); }
                        ActiveClient::Samsung(c) => { let _ = c.send_key(RemoteKey::Ok); }
                        ActiveClient::Android(c) => { let _ = c.send_key(RemoteKey::Ok); }
                        ActiveClient::Vidaa(c) => { let _ = c.send_key(RemoteKey::Ok); }
                        ActiveClient::Stateless(tv, _, _) => match tv.kind {
                            SmartKind::Roku => { let _ = roku::send_roku_key(&tv.ip, RemoteKey::Ok); }
                            SmartKind::Philips => { let _ = roku::send_philips_key(&tv.ip, RemoteKey::Ok, tv.use_tls); }
                            SmartKind::SonyBravia => { let _ = sony::send_sony_key(&tv.ip, &tv.psk, RemoteKey::Ok); }
                            _ => {}
                        },
                        ActiveClient::None => {}
                    },

                    WorkerMsg::SendText(txt) => {
                        let r = match &mut client {
                            ActiveClient::Lg(c) => c.send_text(&txt),
                            ActiveClient::Samsung(c) => c.send_text(&txt),
                            ActiveClient::Android(c) => c.send_text(&txt),
                            ActiveClient::Stateless(tv, _, _) if tv.kind == SmartKind::Roku => {
                                roku::send_roku_text(&tv.ip, &txt)
                            }
                            _ => Err("TV hiện tại không hỗ trợ nhập chữ qua mạng".to_string()),
                        };
                        if let Err(e) = r {
                            if let Ok(mut s) = snap_bg.lock() {
                                s.last_toast = Some(e);
                            }
                            crate::jni::request_render();
                        }
                    }

                    WorkerMsg::SendBroadlinkIr(frame) => {
                        for dev in &mut broadlink_devs {
                            let _ = broadlink::send_ir_over_broadlink(dev, &frame);
                        }
                    }

                    WorkerMsg::WakeOnLan(mac, ip) => {
                        let res = wol::send_wol(&mac, if ip.is_empty() { None } else { Some(&ip) });
                        if let Ok(mut s) = snap_bg.lock() {
                            s.last_toast = Some(match res {
                                Ok(_) => format!("Đã gửi gói Wake-on-LAN tới {}", mac),
                                Err(e) => e,
                            });
                        }
                        crate::jni::request_render();
                    }
                }
            }
        });

        Self { tx, snapshot }
    }

    pub fn send(&self, msg: WorkerMsg) {
        let _ = self.tx.send(msg);
    }

    pub fn disconnect_active(&self) {
        if let Ok(mut s) = self.snapshot.lock() {
            s.connected = false;
            s.active_tv = None;
            s.need_pin = false;
            s.status_text = "Chế độ Hồng ngoại (IR)".to_string();
        }
    }
}

fn load_tokens(dir: &str) -> std::collections::HashMap<String, (String, String)> {
    let mut map = std::collections::HashMap::new();
    if dir.is_empty() {
        return map;
    }
    if let Ok(data) = std::fs::read_to_string(format!("{}/tokens.tsv", dir)) {
        for line in data.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 3 {
                map.insert(p[0].to_string(), (p[1].to_string(), p[2].to_string()));
            }
        }
    }
    map
}

fn save_tokens(dir: &str, map: &std::collections::HashMap<String, (String, String)>) {
    if dir.is_empty() {
        return;
    }
    let mut out = String::new();
    for (ip, (tok, mac)) in map {
        out.push_str(&format!("{}\t{}\t{}\n", ip, tok, mac));
    }
    let _ = std::fs::write(format!("{}/tokens.tsv", dir), out);
}

fn load_saved_tvs(dir: &str) -> Vec<DiscoveredTv> {
    let mut list = Vec::new();
    if dir.is_empty() {
        return list;
    }
    if let Ok(data) = std::fs::read_to_string(format!("{}/tvs.tsv", dir)) {
        for line in data.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 6 {
                let kind = match p[3] {
                    "lg" => SmartKind::LgWebOs,
                    "samsung" => SmartKind::SamsungTizen,
                    "android" => SmartKind::AndroidTv,
                    "vidaa" => SmartKind::Vidaa,
                    "sony" => SmartKind::SonyBravia,
                    "roku" => SmartKind::Roku,
                    "philips" => SmartKind::Philips,
                    _ => SmartKind::Dlna,
                };
                list.push(DiscoveredTv {
                    name: p[0].to_string(),
                    ip: p[1].to_string(),
                    port: p[2].parse().unwrap_or(80),
                    kind,
                    mac: p[4].to_string(),
                    model: p[5].to_string(),
                    token: p.get(6).unwrap_or(&"").to_string(),
                    psk: p.get(7).unwrap_or(&"").to_string(),
                    dlna_render_path: String::new(),
                    dlna_av_path: String::new(),
                    use_tls: p.get(8).map(|v| *v == "1").unwrap_or(false),
                });
            }
        }
    }
    list
}

fn save_tvs(dir: &str, tvs: &[DiscoveredTv]) {
    if dir.is_empty() {
        return;
    }
    let mut out = String::new();
    for tv in tvs {
        let k = match tv.kind {
            SmartKind::LgWebOs => "lg",
            SmartKind::SamsungTizen => "samsung",
            SmartKind::AndroidTv => "android",
            SmartKind::Vidaa => "vidaa",
            SmartKind::SonyBravia => "sony",
            SmartKind::Roku => "roku",
            SmartKind::Philips => "philips",
            SmartKind::Dlna => "dlna",
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            tv.name.replace('\t', " "),
            tv.ip,
            tv.port,
            k,
            tv.mac,
            tv.model.replace('\t', " "),
            tv.token,
            tv.psk,
            if tv.use_tls { "1" } else { "0" }
        ));
    }
    let _ = std::fs::write(format!("{}/tvs.tsv", dir), out);
}
