#![allow(dead_code)]
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::crypto::{json_find_str, xml_tag_value};
use super::ws::http_request;
use crate::ir::broadlink;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SmartKind {
    LgWebOs,
    SamsungTizen,
    AndroidTv,
    Vidaa,
    SonyBravia,
    Roku,
    Philips,
    Dlna,
}

impl SmartKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::LgWebOs => "LG webOS",
            Self::SamsungTizen => "Samsung Tizen",
            Self::AndroidTv => "Android / Google TV",
            Self::Vidaa => "Toshiba / Hisense VIDAA",
            Self::SonyBravia => "Sony Bravia IP",
            Self::Roku => "Roku TV",
            Self::Philips => "Philips Smart",
            Self::Dlna => "DLNA / UPnP",
        }
    }

    pub fn ir_fallback_id(self) -> &'static str {
        match self {
            Self::LgWebOs => "lg_ir",
            Self::SamsungTizen => "samsung_ir",
            Self::SonyBravia => "sony_ir",
            Self::Roku => "roku_ir",
            Self::Philips => "philips_rc6",
            Self::Vidaa => "toshiba_ir",
            Self::AndroidTv | Self::Dlna => "toshiba_ir",
        }
    }
}

#[derive(Clone, Debug)]
pub struct DiscoveredTv {
    pub name: String,
    pub ip: String,
    pub port: u16,
    pub kind: SmartKind,
    pub mac: String,
    pub model: String,
    pub token: String,
    pub psk: String,
    pub dlna_render_path: String,
    pub dlna_av_path: String,
    pub use_tls: bool,
}

pub fn local_ipv4() -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    match sock.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_loopback() => Some(ip),
        _ => None,
    }
}

pub fn discover_all(local_ip_hint: Option<Ipv4Addr>) -> (Vec<DiscoveredTv>, Vec<broadlink::BroadlinkDevice>) {
    let results: Arc<Mutex<BTreeMap<(String, u8), DiscoveredTv>>> =
        Arc::new(Mutex::new(BTreeMap::new()));
    let bl_out: Arc<Mutex<Vec<broadlink::BroadlinkDevice>>> = Arc::new(Mutex::new(Vec::new()));

    let res_ssdp = Arc::clone(&results);
    let t_ssdp = thread::spawn(move || {
        run_ssdp_scan(&res_ssdp);
    });

    let bl_arc = Arc::clone(&bl_out);
    let t_bl = thread::spawn(move || {
        let devs = broadlink::discover_broadlink(900);
        if let Ok(mut g) = bl_arc.lock() {
            *g = devs;
        }
    });

    let my_ip = local_ip_hint.or_else(local_ipv4);
    if let Some(ip) = my_ip {
        let oct = ip.octets();
        let prefix = format!("{}.{}.{}.", oct[0], oct[1], oct[2]);
        let my_last = oct[3];
        let hosts: Vec<u8> = (1..=254).filter(|&h| h != my_last).collect();
        let chunks = hosts.chunks(6);
        let mut handles = Vec::new();
        for ch in chunks {
            let chunk_vec = ch.to_vec();
            let pfx = prefix.clone();
            let res_p = Arc::clone(&results);
            handles.push(thread::spawn(move || {
                for host_id in chunk_vec {
                    let target = format!("{}{}", pfx, host_id);
                    probe_host_ports(&target, &res_p);
                }
            }));
        }
        for h in handles {
            let _ = h.join();
        }
    }

    let _ = t_ssdp.join();
    let _ = t_bl.join();

    let mut list: Vec<DiscoveredTv> = results
        .lock()
        .map(|m| m.values().cloned().collect())
        .unwrap_or_default();
    list.sort_by_key(|tv| kind_rank(tv.kind));
    let bl_list = bl_out.lock().map(|v| v.clone()).unwrap_or_default();
    (list, bl_list)
}

fn kind_rank(k: SmartKind) -> u8 {
    match k {
        SmartKind::LgWebOs => 1,
        SmartKind::SamsungTizen => 2,
        SmartKind::AndroidTv => 3,
        SmartKind::Vidaa => 4,
        SmartKind::SonyBravia => 5,
        SmartKind::Roku => 6,
        SmartKind::Philips => 7,
        SmartKind::Dlna => 8,
    }
}

fn is_generic_name(name: &str) -> bool {
    name.starts_with("Smart TV") || name.starts_with("Android / Google TV")
}

fn insert_tv(map: &Arc<Mutex<BTreeMap<(String, u8), DiscoveredTv>>>, tv: DiscoveredTv) {
    if let Ok(mut m) = map.lock() {
        let key = (tv.ip.clone(), kind_rank(tv.kind));
        m.entry(key)
            .and_modify(|existing| {
                if is_generic_name(&existing.name) && !is_generic_name(&tv.name) {
                    existing.name = tv.name.clone();
                }
                if existing.mac.is_empty() && !tv.mac.is_empty() {
                    existing.mac = tv.mac.clone();
                }
                if existing.model.is_empty() && !tv.model.is_empty() {
                    existing.model = tv.model.clone();
                }
            })
            .or_insert(tv);
    }
}

fn tcp_open(ip: &str, port: u16, timeout_ms: u64) -> bool {
    if let Ok(addr) = format!("{}:{}", ip, port).parse::<SocketAddr>() {
        TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms)).is_ok()
    } else {
        false
    }
}

fn fetch_cast_device_info(ip: &str) -> (Option<String>, Option<String>, Option<String>) {
    let mut name = None;
    let mut model = None;
    let mut mac = None;
    if let Ok((200, xml)) = http_request(ip, 8008, "GET", "/ssdp/device-desc.xml", &[], &[], false, 450) {
        name = xml_tag_value(&xml, "friendlyName");
        let mfg = xml_tag_value(&xml, "manufacturer").unwrap_or_default();
        let mdl = xml_tag_value(&xml, "modelName").unwrap_or_default();
        if !mfg.is_empty() || !mdl.is_empty() {
            model = Some(if !mfg.is_empty() && !mdl.is_empty() {
                format!("{} {}", mfg, mdl)
            } else {
                format!("{}{}", mfg, mdl)
            });
        }
    }
    if let Ok((200, json)) = http_request(ip, 8008, "GET", "/setup/eureka_info", &[], &[], false, 450) {
        if name.is_none() {
            name = json_find_str(&json, "name");
        }
        if let Some(m) = json_find_str(&json, "mac_address") {
            if m != "00:00:00:00:00:00" && !m.is_empty() {
                mac = Some(m);
            }
        }
        if mac.is_none() {
            if let Some(b) = json_find_str(&json, "hotspot_bssid") {
                if !b.is_empty() {
                    mac = Some(b);
                }
            }
        }
    }
    (name, model, mac)
}

fn probe_host_ports(ip: &str, out: &Arc<Mutex<BTreeMap<(String, u8), DiscoveredTv>>>) {
    if tcp_open(ip, 8001, 85) || tcp_open(ip, 8002, 75) {
        let mut name = format!("Samsung TV ({})", ip);
        let mut mac = String::new();
        let mut model = String::from("Tizen Smart TV");
        if let Ok((200, body)) = http_request(ip, 8001, "GET", "/api/v2/", &[], &[], false, 500) {
            if let Some(n) = json_find_str(&body, "name") {
                name = n;
            }
            if let Some(m) = json_find_str(&body, "wifiMac") {
                mac = m;
            }
            if let Some(md) = json_find_str(&body, "modelName") {
                model = md;
            }
        }
        insert_tv(
            out,
            DiscoveredTv {
                name,
                ip: ip.to_string(),
                port: 8002,
                kind: SmartKind::SamsungTizen,
                mac,
                model,
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: true,
            },
        );
    }

    if tcp_open(ip, 3000, 85) || tcp_open(ip, 3001, 75) {
        insert_tv(
            out,
            DiscoveredTv {
                name: format!("LG webOS TV ({})", ip),
                ip: ip.to_string(),
                port: 3000,
                kind: SmartKind::LgWebOs,
                mac: String::new(),
                model: "webOS Smart TV".to_string(),
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: false,
            },
        );
    }

    if tcp_open(ip, 6466, 90) || tcp_open(ip, 5555, 75) {
        let (cast_name, cast_model, cast_mac) = fetch_cast_device_info(ip);
        insert_tv(
            out,
            DiscoveredTv {
                name: cast_name.unwrap_or_else(|| format!("Android / Google TV ({})", ip)),
                ip: ip.to_string(),
                port: 6466,
                kind: SmartKind::AndroidTv,
                mac: cast_mac.unwrap_or_default(),
                model: cast_model.unwrap_or_else(|| "Android TV Remote v2".to_string()),
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: true,
            },
        );
    }

    if tcp_open(ip, 36669, 85) {
        insert_tv(
            out,
            DiscoveredTv {
                name: format!("Toshiba / Hisense VIDAA ({})", ip),
                ip: ip.to_string(),
                port: 36669,
                kind: SmartKind::Vidaa,
                mac: String::new(),
                model: "VIDAA RemoteNow".to_string(),
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: true,
            },
        );
    }

    if tcp_open(ip, 8060, 85) {
        let mut name = format!("Roku TV ({})", ip);
        let mut model = "Roku ECP".to_string();
        if let Ok((200, xml)) = http_request(ip, 8060, "GET", "/query/device-info", &[], &[], false, 500) {
            if let Some(n) = xml_tag_value(&xml, "friendly-device-name")
                .or_else(|| xml_tag_value(&xml, "user-device-name"))
            {
                name = n;
            }
            if let Some(m) = xml_tag_value(&xml, "model-name") {
                model = m;
            }
        }
        insert_tv(
            out,
            DiscoveredTv {
                name,
                ip: ip.to_string(),
                port: 8060,
                kind: SmartKind::Roku,
                mac: String::new(),
                model,
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: false,
            },
        );
    }

    if tcp_open(ip, 1925, 85) {
        insert_tv(
            out,
            DiscoveredTv {
                name: format!("Philips Smart TV ({})", ip),
                ip: ip.to_string(),
                port: 1925,
                kind: SmartKind::Philips,
                mac: String::new(),
                model: "JointSpace".to_string(),
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: false,
            },
        );
    }
}

fn run_ssdp_scan(out: &Arc<Mutex<BTreeMap<(String, u8), DiscoveredTv>>>) {
    let sock = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return,
    };
    let _ = sock.set_read_timeout(Some(Duration::from_millis(300)));

    let targets = [
        "ssdp:all",
        "urn:lge-com:service:webos-second-screen:1",
        "urn:samsung.com:device:RemoteControlReceiver:1",
        "urn:schemas-sony-com:service:IRCC:1",
        "urn:dial-multiscreen-org:service:dial:1",
        "roku:ecp",
        "urn:schemas-upnp-org:device:MediaRenderer:1",
    ];
    for st in targets {
        let msg = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {}\r\n\r\n",
            st
        );
        let _ = sock.send_to(msg.as_bytes(), "239.255.255.250:1900");
    }

    let start = Instant::now();
    let mut buf = [0u8; 4096];
    let mut seen_locs = Vec::new();
    while start.elapsed() < Duration::from_millis(1100) {
        match sock.recv_from(&mut buf) {
            Ok((n, SocketAddr::V4(addr))) => {
                let ip = addr.ip().to_string();
                let resp = String::from_utf8_lossy(&buf[..n]).to_string();
                let low = resp.to_ascii_lowercase();

                if let Some(loc_line) = resp
                    .lines()
                    .find(|l| l.to_ascii_lowercase().starts_with("location:"))
                {
                    let loc = loc_line[9..].trim().to_string();
                    if !seen_locs.contains(&loc) {
                        seen_locs.push(loc.clone());
                        inspect_ssdp_location(&ip, &loc, &low, out);
                    }
                } else if low.contains("webos") || low.contains("lge") {
                    insert_tv(
                        out,
                        DiscoveredTv {
                            name: format!("LG webOS ({})", ip),
                            ip,
                            port: 3000,
                            kind: SmartKind::LgWebOs,
                            mac: String::new(),
                            model: "LG webOS".to_string(),
                            token: String::new(),
                            psk: String::new(),
                            dlna_render_path: String::new(),
                            dlna_av_path: String::new(),
                            use_tls: false,
                        },
                    );
                }
            }
            _ => {
                if start.elapsed() > Duration::from_millis(450) {
                    break;
                }
            }
        }
    }
}

fn inspect_ssdp_location(
    ip: &str,
    loc_url: &str,
    ssdp_low: &str,
    out: &Arc<Mutex<BTreeMap<(String, u8), DiscoveredTv>>>,
) {
    let no_scheme = loc_url.strip_prefix("http://").unwrap_or(loc_url);
    let (host_port, path) = match no_scheme.split_once('/') {
        Some((hp, p)) => (hp, format!("/{}", p)),
        None => (no_scheme, "/".to_string()),
    };
    let port: u16 = host_port
        .split_once(':')
        .and_then(|(_, p)| p.parse().ok())
        .unwrap_or(80);

    let xml = match http_request(ip, port, "GET", &path, &[], &[], false, 600) {
        Ok((200, b)) => b,
        _ => String::new(),
    };

    let friendly = xml_tag_value(&xml, "friendlyName").unwrap_or_else(|| format!("Smart TV ({})", ip));
    let mfg = xml_tag_value(&xml, "manufacturer").unwrap_or_default();
    let model = xml_tag_value(&xml, "modelName").unwrap_or_else(|| mfg.clone());
    let low_all = format!("{} {} {}", ssdp_low, mfg.to_ascii_lowercase(), xml.to_ascii_lowercase());

    if low_all.contains("chromecast") || low_all.contains("dial:1") {
        if tcp_open(ip, 6466, 180) {
            insert_tv(
                out,
                DiscoveredTv {
                    name: friendly.clone(),
                    ip: ip.to_string(),
                    port: 6466,
                    kind: SmartKind::AndroidTv,
                    mac: String::new(),
                    model: if mfg.is_empty() { model.clone() } else { format!("{} {}", mfg, model) },
                    token: String::new(),
                    psk: String::new(),
                    dlna_render_path: String::new(),
                    dlna_av_path: String::new(),
                    use_tls: true,
                },
            );
            return;
        }
    }

    if low_all.contains("sony") && low_all.contains("ircc") {
        insert_tv(
            out,
            DiscoveredTv {
                name: friendly,
                ip: ip.to_string(),
                port: 80,
                kind: SmartKind::SonyBravia,
                mac: String::new(),
                model,
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: false,
            },
        );
    } else if low_all.contains("webos") || low_all.contains("lge") {
        insert_tv(
            out,
            DiscoveredTv {
                name: friendly,
                ip: ip.to_string(),
                port: 3000,
                kind: SmartKind::LgWebOs,
                mac: String::new(),
                model,
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: false,
            },
        );
    } else if low_all.contains("samsung") {
        insert_tv(
            out,
            DiscoveredTv {
                name: friendly,
                ip: ip.to_string(),
                port: 8002,
                kind: SmartKind::SamsungTizen,
                mac: String::new(),
                model,
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: true,
            },
        );
    } else if low_all.contains("mediarenderer") || low_all.contains("renderingcontrol") {
        insert_tv(
            out,
            DiscoveredTv {
                name: friendly,
                ip: ip.to_string(),
                port,
                kind: SmartKind::Dlna,
                mac: String::new(),
                model,
                token: String::new(),
                psk: String::new(),
                dlna_render_path: String::new(),
                dlna_av_path: String::new(),
                use_tls: false,
            },
        );
    }
}
