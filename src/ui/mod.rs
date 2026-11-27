#![allow(dead_code)]
pub mod atlas;
pub mod render;

use std::time::Instant;

use atlas::AtlasManager;
use crate::gles3::GlRenderer;
use crate::ir::database::{RemoteKey, IR_PROFILES};
use crate::ir::IrEngine;
use crate::jni;
use crate::math::{Color, Rect, Spring, Vec2};
use crate::smart::discovery::{DiscoveredTv, SmartKind};
use crate::smart::{SmartController, WorkerMsg};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tab {
    Remote = 0,
    Numpad = 1,
    Apps = 2,
    Devices = 3,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ControlMode {
    WifiSmart,
    IrBlaster,
}

#[derive(Clone, Debug)]
pub enum Action {
    SwitchTab(Tab),
    TogglePadMode,
    SwitchControlMode(ControlMode),
    SendKey(RemoteKey),
    ScanLan,
    OpenAutoMatch,
    WizardTestPower,
    WizardNextBrand,
    WizardSaveBrand,
    WizardClose,
    OpenKeyboard,
    OpenManualIp,
    ConnectSmartTv(usize),
    WakeSmartTv(usize),
    SelectIrProfile(usize),
}

#[derive(Clone)]
pub struct HitTarget {
    pub id: u32,
    pub rect: Rect,
    pub action: Action,
    pub is_round: bool,
}

#[derive(Clone, Debug)]
pub struct Ripple {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub max_age: f32,
    pub max_r: f32,
    pub color: Color,
}

#[derive(Clone, Debug)]
pub struct TrailDot {
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

pub struct UiState {
    pub width: f32,
    pub height: f32,
    pub density: f32,
    pub top_inset: f32,
    pub bottom_inset: f32,

    pub active_tab: Tab,
    pub tab_spring: Spring,
    pub pad_is_touchpad: bool,
    pub pad_spring: Spring,
    pub control_mode: ControlMode,
    pub accent_mix_spring: Spring, // 0.0 = Wi-Fi Cyan, 1.0 = IR Amber

    pub vol_level: f32,
    pub vol_spring: Spring,
    pub wave_energy: f32,
    pub wave_bars: [f32; 16],

    pub wizard_open: bool,
    pub wizard_idx: usize,
    pub wizard_spring: Spring,

    pub scroll_y: f32,
    pub scroll_vel: f32,
    pub scroll_max: f32,
    pub scroll_area: Rect,

    pub toast_text: String,
    pub toast_timer: f32,

    pub time_sec: f32,
    pub last_instant: Instant,

    // Touch tracking
    pub pointer_down: bool,
    pub pointer_pos: Vec2,
    pub pointer_start: Vec2,
    pub pointer_last: Vec2,
    pub touch_glow: f32,
    pub active_hit_id: Option<u32>,
    pub active_hit_scale: Spring,
    pub dragging_scroll: bool,
    pub dragging_touchpad: bool,
    pub touchpad_rect: Rect,
    pub touchpad_accum_dx: f32,
    pub touchpad_accum_dy: f32,
    pub touchpad_moved: bool,
    pub pointer_count: i32,
    pub two_finger_tapped: bool,

    pub hits: Vec<HitTarget>,
    pub ripples: Vec<Ripple>,
    pub trail: Vec<TrailDot>,

    pub ir: IrEngine,
    pub smart: SmartController,
    pub atlas: AtlasManager,
}

impl UiState {
    pub fn new(save_dir: String) -> Self {
        let ir = IrEngine::new();
        let smart = SmartController::spawn(save_dir);
        Self {
            width: 1080.0,
            height: 2400.0,
            density: 3.0,
            top_inset: 96.0,
            bottom_inset: 72.0,
            active_tab: Tab::Remote,
            tab_spring: Spring::new(0.0, 420.0, 30.0),
            pad_is_touchpad: false,
            pad_spring: Spring::new(0.0, 460.0, 32.0),
            control_mode: ControlMode::IrBlaster,
            accent_mix_spring: Spring::new(1.0, 260.0, 24.0),
            vol_level: 0.42,
            vol_spring: Spring::new(0.42, 340.0, 26.0),
            wave_energy: 0.0,
            wave_bars: [0.15; 16],
            wizard_open: false,
            wizard_idx: 0,
            wizard_spring: Spring::new(0.0, 400.0, 28.0),
            scroll_y: 0.0,
            scroll_vel: 0.0,
            scroll_max: 0.0,
            scroll_area: Rect::ZERO,
            toast_text: String::new(),
            toast_timer: 0.0,
            time_sec: 0.0,
            last_instant: Instant::now(),
            pointer_down: false,
            pointer_pos: Vec2::ZERO,
            pointer_start: Vec2::ZERO,
            pointer_last: Vec2::ZERO,
            touch_glow: 0.0,
            active_hit_id: None,
            active_hit_scale: Spring::new(1.0, 620.0, 32.0),
            dragging_scroll: false,
            dragging_touchpad: false,
            touchpad_rect: Rect::ZERO,
            touchpad_accum_dx: 0.0,
            touchpad_accum_dy: 0.0,
            touchpad_moved: false,
            pointer_count: 0,
            two_finger_tapped: false,
            hits: Vec::with_capacity(64),
            ripples: Vec::with_capacity(16),
            trail: Vec::with_capacity(24),
            ir,
            smart,
            atlas: AtlasManager::new(),
        }
    }

    #[inline]
    pub fn dp(&self, v: f32) -> f32 {
        v * self.density
    }

    pub fn accent_color(&self) -> Color {
        let wifi = Color::hex(0xFF00E5FF);
        let ir = Color::hex(0xFFFF9F1C);
        wifi.lerp(ir, self.accent_mix_spring.value)
    }

    pub fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast_text = msg.into();
        self.toast_timer = 2.8;
    }

    pub fn spawn_ripple(&mut self, x: f32, y: f32, max_r: f32, color: Color) {
        self.ripples.push(Ripple {
            x,
            y,
            age: 0.0,
            max_age: 0.42,
            max_r,
            color,
        });
    }

    pub fn trigger_key(&mut self, key: RemoteKey) {
        if key == RemoteKey::OpenKeyboard {
            jni::haptic(0);
            jni::open_dialog(0);
            return;
        }
        jni::haptic(if key == RemoteKey::Power || key == RemoteKey::Ok { 1 } else { 0 });

        match key {
            RemoteKey::VolUp => {
                self.vol_level = (self.vol_level + 0.06).min(1.0);
                self.vol_spring.set_target(self.vol_level);
            }
            RemoteKey::VolDown => {
                self.vol_level = (self.vol_level - 0.06).max(0.0);
                self.vol_spring.set_target(self.vol_level);
            }
            _ => {}
        }

        self.wave_energy = 1.0;

        // Route command based on active control mode
        let use_smart = self.control_mode == ControlMode::WifiSmart
            && self
                .smart
                .snapshot
                .lock()
                .map(|s| s.active_tv.is_some())
                .unwrap_or(false);

        if use_smart {
            self.smart.send(WorkerMsg::SendKey(key));
        } else if self.control_mode == ControlMode::WifiSmart && !self.ir.has_hw_ir {
            self.active_tab = Tab::Devices;
            self.tab_spring.set_target(3.0);
            self.show_toast("Chọn TV Wi-Fi trong danh sách để kết nối");
        } else if let Some(frame) = self.ir.synthesize(key) {
            if self.ir.has_hw_ir {
                jni::transmit_ir(frame.freq_hz as i32, &frame.pulses_us);
            } else {
                // Also try Broadlink RM Wi-Fi IR Bridge if available
                self.smart.send(WorkerMsg::SendBroadlinkIr(frame));
            }
        } else {
            self.show_toast(format!(
                "Profile {} không có phím {}",
                self.ir.active_profile().brand,
                key.label_vi()
            ));
        }
    }

    pub fn execute_action(&mut self, action: Action, cx: f32, cy: f32) {
        let acc = self.accent_color();
        self.spawn_ripple(cx, cy, self.dp(54.0), acc);

        match action {
            Action::SwitchTab(tab) => {
                jni::haptic(0);
                self.active_tab = tab;
                self.tab_spring.set_target(tab as i32 as f32);
                self.scroll_y = 0.0;
                self.scroll_vel = 0.0;
                if tab == Tab::Devices {
                    let empty = self
                        .smart
                        .snapshot
                        .lock()
                        .map(|s| s.discovered.is_empty() && !s.scanning)
                        .unwrap_or(false);
                    if empty {
                        self.smart.send(WorkerMsg::ScanLan);
                    }
                }
            }
            Action::TogglePadMode => {
                jni::haptic(0);
                self.pad_is_touchpad = !self.pad_is_touchpad;
                self.pad_spring.set_target(if self.pad_is_touchpad { 1.0 } else { 0.0 });
            }
            Action::SwitchControlMode(m) => {
                jni::haptic(0);
                if m == ControlMode::WifiSmart {
                    let has_tv = self
                        .smart
                        .snapshot
                        .lock()
                        .map(|s| s.active_tv.is_some())
                        .unwrap_or(false);
                    if !has_tv {
                        self.active_tab = Tab::Devices;
                        self.tab_spring.set_target(3.0);
                        self.smart.send(WorkerMsg::ScanLan);
                        self.show_toast("Chọn Smart TV để điều khiển qua Wi-Fi");
                        return;
                    }
                }
                self.control_mode = m;
                self.accent_mix_spring
                    .set_target(if m == ControlMode::IrBlaster { 1.0 } else { 0.0 });
            }
            Action::SendKey(k) => self.trigger_key(k),
            Action::ScanLan => {
                jni::haptic(1);
                self.smart.send(WorkerMsg::ScanLan);
                self.show_toast("Đang quét Smart TV & Broadlink trên LAN...");
            }
            Action::OpenAutoMatch => {
                jni::haptic(0);
                self.wizard_idx = self.ir.active_profile_idx;
                self.wizard_open = true;
                self.wizard_spring.set_target(1.0);
            }
            Action::WizardTestPower => {
                jni::haptic(1);
                self.wave_energy = 1.0;
                if let Some(frame) = self.ir.synthesize_profile_power(self.wizard_idx) {
                    if self.ir.has_hw_ir {
                        jni::transmit_ir(frame.freq_hz as i32, &frame.pulses_us);
                    } else {
                        self.smart.send(WorkerMsg::SendBroadlinkIr(frame));
                    }
                    self.show_toast(format!("Đã bắn mã Nguồn: {}", self.ir.active_profile().brand));
                }
            }
            Action::WizardNextBrand => {
                jni::haptic(0);
                self.wizard_idx = (self.wizard_idx + 1) % IR_PROFILES.len();
                self.ir.select_profile_idx(self.wizard_idx);
            }
            Action::WizardSaveBrand => {
                jni::haptic(1);
                self.ir.select_profile_idx(self.wizard_idx);
                self.control_mode = ControlMode::IrBlaster;
                self.accent_mix_spring.set_target(1.0);
                self.wizard_open = false;
                self.wizard_spring.set_target(0.0);
                self.active_tab = Tab::Remote;
                self.tab_spring.set_target(0.0);
                self.show_toast(format!("Đã lưu TV IR: {}", self.ir.active_profile().brand));
            }
            Action::WizardClose => {
                jni::haptic(0);
                self.wizard_open = false;
                self.wizard_spring.set_target(0.0);
            }
            Action::OpenKeyboard => {
                jni::haptic(0);
                jni::open_dialog(0);
            }
            Action::OpenManualIp => {
                jni::haptic(0);
                jni::open_dialog(2);
            }
            Action::ConnectSmartTv(idx) => {
                jni::haptic(1);
                let tv_opt = self
                    .smart
                    .snapshot
                    .lock()
                    .ok()
                    .and_then(|s| s.discovered.get(idx).cloned());
                if let Some(tv) = tv_opt {
                    self.control_mode = ControlMode::WifiSmart;
                    self.accent_mix_spring.set_target(0.0);
                    self.smart.send(WorkerMsg::Connect(tv));
                }
            }
            Action::WakeSmartTv(idx) => {
                jni::haptic(1);
                let tv_opt = self
                    .smart
                    .snapshot
                    .lock()
                    .ok()
                    .and_then(|s| s.discovered.get(idx).cloned());
                if let Some(tv) = tv_opt {
                    if !tv.mac.is_empty() {
                        self.smart.send(WorkerMsg::WakeOnLan(tv.mac, tv.ip));
                    } else {
                        self.show_toast("TV chưa cung cấp địa chỉ MAC cho WoL");
                    }
                }
            }
            Action::SelectIrProfile(idx) => {
                jni::haptic(1);
                self.ir.select_profile_idx(idx);
                self.control_mode = ControlMode::IrBlaster;
                self.accent_mix_spring.set_target(1.0);
                self.show_toast(format!(
                    "Đã chọn IR: {} ({})",
                    self.ir.active_profile().brand,
                    self.ir.active_profile().default_protocol.display_name()
                ));
            }
        }
    }

    pub fn add_manual_tv(&mut self, ip: String, kind_idx: i32, name: String) {
        let kind = match kind_idx {
            0 => SmartKind::LgWebOs,
            1 => SmartKind::SamsungTizen,
            2 => SmartKind::AndroidTv,
            3 => SmartKind::Vidaa,
            4 => SmartKind::SonyBravia,
            5 => SmartKind::Roku,
            6 => SmartKind::Philips,
            _ => SmartKind::Dlna,
        };
        let port = match kind {
            SmartKind::LgWebOs => 3000,
            SmartKind::SamsungTizen => 8002,
            SmartKind::AndroidTv => 6466,
            SmartKind::Vidaa => 36669,
            SmartKind::SonyBravia => 80,
            SmartKind::Roku => 8060,
            SmartKind::Philips => 1925,
            SmartKind::Dlna => 80,
        };
        let use_tls = kind == SmartKind::SamsungTizen
            || kind == SmartKind::AndroidTv
            || kind == SmartKind::Vidaa;
        let tv = DiscoveredTv {
            name: if name.trim().is_empty() {
                format!("{} ({})", kind.label(), ip)
            } else {
                name
            },
            ip,
            port,
            kind,
            mac: String::new(),
            model: kind.label().to_string(),
            token: String::new(),
            psk: String::new(),
            dlna_render_path: String::new(),
            dlna_av_path: String::new(),
            use_tls,
        };
        if let Ok(mut s) = self.smart.snapshot.lock() {
            s.discovered.insert(0, tv.clone());
        }
        self.control_mode = ControlMode::WifiSmart;
        self.accent_mix_spring.set_target(0.0);
        self.smart.send(WorkerMsg::Connect(tv));
    }

    pub fn on_touch(&mut self, action: i32, x: f32, y: f32, pointer_count: i32) {
        // action: 0=DOWN, 1=UP, 2=MOVE, 3=CANCEL, 5=POINTER_DOWN
        self.pointer_count = pointer_count;
        self.pointer_pos = Vec2::new(x, y);

        match action {
            0 => {
                self.pointer_down = true;
                self.pointer_start = Vec2::new(x, y);
                self.pointer_last = Vec2::new(x, y);
                self.touch_glow = 1.0;
                self.dragging_scroll = false;
                self.dragging_touchpad = false;
                self.touchpad_accum_dx = 0.0;
                self.touchpad_accum_dy = 0.0;
                self.touchpad_moved = false;
                self.two_finger_tapped = false;

                if self.active_tab == Tab::Remote
                    && self.pad_is_touchpad
                    && !self.wizard_open
                    && self.touchpad_rect.contains(x, y)
                {
                    self.dragging_touchpad = true;
                    self.trail.push(TrailDot { x, y, age: 0.0 });
                } else {
                    self.active_hit_id = self.hit_test(x, y).map(|h| h.id);
                    if self.active_hit_id.is_some() {
                        self.active_hit_scale.set_target(0.92);
                        jni::haptic(0);
                    }
                }
            }
            5 => {
                if pointer_count >= 2 && self.dragging_touchpad {
                    self.two_finger_tapped = true;
                }
            }
            2 => {
                self.touch_glow = 1.0;
                let dx = x - self.pointer_last.x;
                let dy = y - self.pointer_last.y;
                self.pointer_last = Vec2::new(x, y);

                if self.dragging_touchpad {
                    self.trail.push(TrailDot { x, y, age: 0.0 });
                    if self.trail.len() > 20 {
                        self.trail.remove(0);
                    }
                    let dist = self.pointer_start.dist(Vec2::new(x, y));
                    if dist > self.dp(10.0) {
                        self.touchpad_moved = true;
                    }
                    let is_pointer_tv = self.control_mode == ControlMode::WifiSmart
                        && self
                            .smart
                            .snapshot
                            .lock()
                            .ok()
                            .and_then(|s| s.active_tv.as_ref().map(|t| t.kind == SmartKind::LgWebOs || t.kind == SmartKind::SamsungTizen))
                            .unwrap_or(false);

                    if is_pointer_tv {
                        // Smooth scaled pointer delta
                        let sens = 1.45 / self.density.max(1.0);
                        self.smart
                            .send(WorkerMsg::TouchDelta(dx * sens, dy * sens));
                    } else {
                        // Swipe-to-Dpad gesture accumulator (works on ALL IR TVs + Android TV + Roku!)
                        self.touchpad_accum_dx += dx;
                        self.touchpad_accum_dy += dy;
                        let step = self.dp(36.0);
                        if self.touchpad_accum_dx.abs() >= step {
                            let k = if self.touchpad_accum_dx > 0.0 {
                                RemoteKey::Right
                            } else {
                                RemoteKey::Left
                            };
                            self.touchpad_accum_dx = 0.0;
                            self.trigger_key(k);
                        } else if self.touchpad_accum_dy.abs() >= step {
                            let k = if self.touchpad_accum_dy > 0.0 {
                                RemoteKey::Down
                            } else {
                                RemoteKey::Up
                            };
                            self.touchpad_accum_dy = 0.0;
                            self.trigger_key(k);
                        }
                    }
                } else if self.active_tab == Tab::Devices
                    && !self.wizard_open
                    && self.scroll_area.contains(x, y)
                {
                    if self.pointer_start.dist(Vec2::new(x, y)) > self.dp(8.0) {
                        self.dragging_scroll = true;
                        self.active_hit_id = None;
                        self.active_hit_scale.set_target(1.0);
                    }
                    if self.dragging_scroll {
                        self.scroll_y = (self.scroll_y - dy).clamp(0.0, self.scroll_max);
                        self.scroll_vel = -dy * 24.0;
                    }
                }
            }
            1 | 3 => {
                self.pointer_down = false;
                self.active_hit_scale.set_target(1.0);

                if action == 1 {
                    if self.dragging_touchpad {
                        if self.two_finger_tapped {
                            self.spawn_ripple(x, y, self.dp(46.0), Color::hex(0xFFFB7185));
                            self.trigger_key(RemoteKey::Back);
                        } else if !self.touchpad_moved {
                            self.spawn_ripple(x, y, self.dp(50.0), self.accent_color());
                            let use_smart_click = self.control_mode == ControlMode::WifiSmart
                                && self
                                    .smart
                                    .snapshot
                                    .lock()
                                    .map(|s| s.active_tv.is_some())
                                    .unwrap_or(false);
                            if use_smart_click {
                                jni::haptic(1);
                                self.smart.send(WorkerMsg::TouchClick);
                            } else {
                                self.trigger_key(RemoteKey::Ok);
                            }
                        }
                    } else if !self.dragging_scroll {
                        if let Some(hit) = self.hit_test(x, y) {
                            if Some(hit.id) == self.active_hit_id || self.pointer_start.dist(Vec2::new(x, y)) < self.dp(18.0) {
                                let cx = hit.rect.cx();
                                let cy = hit.rect.cy();
                                self.execute_action(hit.action, cx, cy);
                            }
                        }
                    }
                }
                self.active_hit_id = None;
                self.dragging_touchpad = false;
                self.dragging_scroll = false;
            }
            _ => {}
        }
    }

    fn hit_test(&self, x: f32, y: f32) -> Option<HitTarget> {
        // Iterate in reverse so topmost overlays/modals win hit tests
        for h in self.hits.iter().rev() {
            if h.is_round {
                let r = h.rect.w.min(h.rect.h) * 0.5;
                let dx = x - h.rect.cx();
                let dy = y - h.rect.cy();
                if dx * dx + dy * dy <= r * r {
                    return Some(h.clone());
                }
            } else if h.rect.contains(x, y) {
                return Some(h.clone());
            }
        }
        None
    }

    pub fn step_and_draw(&mut self, renderer: &mut GlRenderer) -> bool {
        let now = Instant::now();
        let dt = (now - self.last_instant).as_secs_f32().clamp(0.001, 0.05);
        self.last_instant = now;
        self.time_sec += dt;

        // Pull pending background messages/toasts/PIN prompt
        let mut need_pin_prompt = false;
        let mut is_scanning = false;
        if let Ok(mut s) = self.smart.snapshot.lock() {
            if let Some(t) = s.last_toast.take() {
                self.toast_text = t;
                self.toast_timer = 2.8;
            }
            if s.need_pin {
                s.need_pin = false;
                need_pin_prompt = true;
            }
            is_scanning = s.scanning;
        }
        if need_pin_prompt {
            jni::open_dialog(1);
        }

        let mut anim = false;
        anim |= self.tab_spring.step(dt);
        anim |= self.pad_spring.step(dt);
        anim |= self.accent_mix_spring.step(dt);
        anim |= self.vol_spring.step(dt);
        anim |= self.wizard_spring.step(dt);
        anim |= self.active_hit_scale.step(dt);

        if !self.pointer_down && self.touch_glow > 0.001 {
            self.touch_glow = (self.touch_glow - dt * 2.4).max(0.0);
            anim = true;
        } else if self.pointer_down {
            anim = true;
        }

        if self.wave_energy > 0.002 {
            self.wave_energy = (self.wave_energy - dt * 2.2).max(0.0);
            for (i, b) in self.wave_bars.iter_mut().enumerate() {
                let ph = self.time_sec * 18.0 + i as f32 * 0.65;
                let target = 0.14 + self.wave_energy * (0.45 + 0.45 * ph.sin().abs());
                *b += (target - *b) * (dt * 20.0).min(1.0);
            }
            anim = true;
        } else {
            for b in &mut self.wave_bars {
                *b += (0.12 - *b) * (dt * 10.0).min(1.0);
            }
        }

        if !self.dragging_scroll && self.scroll_vel.abs() > 2.0 {
            self.scroll_y = (self.scroll_y + self.scroll_vel * dt).clamp(0.0, self.scroll_max);
            self.scroll_vel *= (-dt * 8.5).exp();
            anim = true;
        }

        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - dt).max(0.0);
            anim = true;
        }

        self.ripples.retain_mut(|rp| {
            rp.age += dt;
            rp.age < rp.max_age
        });
        if !self.ripples.is_empty() {
            anim = true;
        }

        self.trail.retain_mut(|t| {
            t.age += dt;
            t.age < 0.35
        });
        if !self.trail.is_empty() {
            anim = true;
        }

        if is_scanning {
            anim = true;
        }

        // Gentle breathing ambient aura keeps frame alive smoothly or settles when idle
        render::draw_ui(self, renderer);
        anim
    }
}
