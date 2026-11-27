#![allow(dead_code)]
use super::atlas::Sprite;
use super::{Action, ControlMode, HitTarget, Tab, UiState};
use crate::gles3::GlRenderer;
use crate::ir::database::{RemoteKey, IR_PROFILES};
use crate::math::{Color, Rect};

fn push_btn(
    ui: &mut UiState,
    r: &mut GlRenderer,
    id: u32,
    rect: Rect,
    radius: f32,
    is_round: bool,
    fill: Color,
    border: Color,
    glow: f32,
    action: Action,
) -> Rect {
    let pressed = ui.active_hit_id == Some(id);
    let sc = if pressed { ui.active_hit_scale.value } else { 1.0 };
    let w = rect.w * sc;
    let h = rect.h * sc;
    let draw_r = Rect::new(rect.cx() - w * 0.5, rect.cy() - h * 0.5, w, h);
    let f = if pressed { fill.brighten(0.08) } else { fill };
    let b = if pressed { border.brighten(0.16) } else { border };
    let g = if pressed { glow.max(0.75) } else { glow };

    r.push_glass_box(draw_r, radius * sc, ui.dp(1.1), g, f, b);
    ui.hits.push(HitTarget { id, rect, action, is_round });
    draw_r
}

pub fn draw_ui(ui: &mut UiState, r: &mut GlRenderer) {
    ui.hits.clear();
    ui.atlas.next_frame();

    let acc = ui.accent_color();
    let tx = if ui.pointer_down { ui.pointer_pos.x } else { ui.width * 0.5 };
    let ty = if ui.pointer_down { ui.pointer_pos.y } else { ui.height * 0.42 };
    r.begin_frame(ui.time_sec, acc, tx, ty, ui.touch_glow);

    let pad = ui.dp(16.0);
    let content_w = ui.width - pad * 2.0;

    // 1. Header Bar
    let hdr_y = ui.top_inset + ui.dp(8.0);
    let hdr_h = ui.dp(56.0);
    draw_header(ui, r, Rect::new(pad, hdr_y, content_w, hdr_h), acc);

    // 2. Bottom Floating Glass Dock
    let dock_h = ui.dp(62.0);
    let dock_y = ui.height - ui.bottom_inset - dock_h - ui.dp(10.0);
    draw_bottom_dock(ui, r, Rect::new(pad, dock_y, content_w, dock_h), acc);

    // 3. Active Tab Body
    let body_top = hdr_y + hdr_h + ui.dp(12.0);
    let body_bot = dock_y - ui.dp(12.0);
    let body = Rect::new(pad, body_top, content_w, (body_bot - body_top).max(ui.dp(200.0)));

    match ui.active_tab {
        Tab::Remote => draw_tab_remote(ui, r, body, acc),
        Tab::Numpad => draw_tab_numpad(ui, r, body, acc),
        Tab::Apps => draw_tab_apps(ui, r, body, acc),
        Tab::Devices => draw_tab_devices(ui, r, body, acc),
    }

    // 4. Universal IR Auto-Match Wizard Modal
    if ui.wizard_open || ui.wizard_spring.value > 0.02 {
        draw_wizard_modal(ui, r, acc);
    }

    // 5. Shockwave Ripples
    for rp in &ui.ripples {
        let t = (rp.age / rp.max_age).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t).powi(3);
        let rad = ui.dp(10.0) + rp.max_r * ease;
        let alpha = (1.0 - t) * 0.55;
        r.push_ripple(rp.x, rp.y, rad, ui.dp(2.5), rp.color.with_alpha(alpha));
    }

    // 6. Floating Toast Pill
    if ui.toast_timer > 0.0 && !ui.toast_text.is_empty() {
        let a = (ui.toast_timer * 2.5).min(1.0);
        let tw = (content_w * 0.88).min(ui.dp(320.0));
        let th = ui.dp(38.0);
        let tr = Rect::new((ui.width - tw) * 0.5, hdr_y + hdr_h + ui.dp(10.0), tw, th);
        r.push_glass_box(
            tr,
            th * 0.5,
            ui.dp(1.2),
            0.35 * a,
            Color::hex(0xEB0D1322).with_alpha(a),
            acc.with_alpha(0.65 * a),
        );
        let txt = ui.toast_text.clone();
        ui.atlas.draw_dyn_text(
            r,
            &txt,
            tr.cx(),
            tr.cy(),
            ui.dp(12.5),
            true,
            true,
            tw - ui.dp(24.0),
            Color::WHITE.with_alpha(a),
        );
    }

    r.end_frame();
}

fn draw_header(ui: &mut UiState, r: &mut GlRenderer, rect: Rect, acc: Color) {
    let pwr_w = ui.dp(54.0);
    let mode_w = ui.dp(74.0);
    let gap = ui.dp(8.0);
    let dev_w = (rect.w - pwr_w - mode_w - gap * 2.0).max(ui.dp(120.0));

    let dev_rect = Rect::new(rect.x, rect.y, dev_w, rect.h);
    let mode_rect = Rect::new(dev_rect.x + dev_w + gap, rect.y, mode_w, rect.h);
    let pwr_rect = Rect::new(mode_rect.x + mode_w + gap, rect.y, pwr_w, rect.h);

    let glass_fill = Color::hex(0xD8101624);
    let glass_border = Color::hex(0x2EFFFFFF);

    // Device Info Pill (tap opens Devices tab)
    let dr = push_btn(
        ui,
        r,
        10,
        dev_rect,
        ui.dp(18.0),
        false,
        glass_fill,
        glass_border,
        0.0,
        Action::SwitchTab(Tab::Devices),
    );

    let (tv_name, tv_sub, led_col) = {
        let snap = ui.smart.snapshot.lock().ok();
        if ui.control_mode == ControlMode::WifiSmart {
            if let Some(ref s) = snap {
                if let Some(ref tv) = s.active_tv {
                    let col = if s.connected {
                        Color::hex(0xFF10B981)
                    } else {
                        Color::hex(0xFF00E5FF)
                    };
                    (
                        tv.name.clone(),
                        format!("{} • {}", tv.kind.label(), tv.ip),
                        col,
                    )
                } else {
                    (
                        "Chọn Smart TV".to_string(),
                        format!("LAN: {}", s.local_ip),
                        Color::hex(0xFF00E5FF),
                    )
                }
            } else {
                ("Smart TV Wi-Fi".to_string(), "Đang chờ...".to_string(), Color::hex(0xFF00E5FF))
            }
        } else {
            let prof = ui.ir.active_profile();
            let sub = if ui.ir.last_hex_code.is_empty() {
                prof.default_protocol.display_name().to_string()
            } else {
                format!("{} • {}", prof.brand, ui.ir.last_hex_code)
            };
            (format!("{} (IR)", prof.brand), sub, Color::hex(0xFFFF9F1C))
        }
    };

    // Status LED dot with soft pulse
    let pulse = 0.65 + 0.35 * (ui.time_sec * 3.0).sin();
    let led_x = dr.x + ui.dp(14.0);
    let led_y = dr.cy();
    r.push_glass_box(
        Rect::new(led_x, led_y - ui.dp(4.5), ui.dp(9.0), ui.dp(9.0)),
        ui.dp(4.5),
        0.0,
        0.9 * pulse,
        led_col,
        led_col,
    );

    let tx_x = led_x + ui.dp(16.0);
    let max_tw = dr.w - ui.dp(40.0);
    ui.atlas.draw_dyn_text(
        r,
        &tv_name,
        tx_x,
        dr.y + dr.h * 0.34,
        ui.dp(14.5),
        true,
        false,
        max_tw,
        Color::WHITE,
    );
    ui.atlas.draw_dyn_text(
        r,
        &tv_sub,
        tx_x,
        dr.y + dr.h * 0.70,
        ui.dp(11.0),
        false,
        false,
        max_tw,
        Color::hex(0xFF94A3B8),
    );

    // Signal Mode Switch Pill (IR <-> Wi-Fi)
    let target_mode = if ui.control_mode == ControlMode::IrBlaster {
        ControlMode::WifiSmart
    } else {
        ControlMode::IrBlaster
    };
    let mr = push_btn(
        ui,
        r,
        11,
        mode_rect,
        ui.dp(18.0),
        false,
        glass_fill,
        acc.with_alpha(0.55),
        0.22,
        Action::SwitchControlMode(target_mode),
    );
    let mode_icon = if ui.control_mode == ControlMode::IrBlaster {
        Sprite::IconIr
    } else {
        Sprite::IconWifi
    };
    let mode_lbl = if ui.control_mode == ControlMode::IrBlaster {
        Sprite::LblModeIr
    } else {
        Sprite::LblModeWifi
    };
    ui.atlas.draw_sprite_in_box(r, mode_icon, ui.dp(20.0), mr.cx(), mr.y + mr.h * 0.36, acc);
    ui.atlas.draw_sprite_centered(r, mode_lbl, mr.cx(), mr.y + mr.h * 0.74, 0.75, Color::hex(0xFFE2E8F0));

    // Power Button
    let pr = push_btn(
        ui,
        r,
        12,
        pwr_rect,
        ui.dp(18.0),
        false,
        Color::hex(0xE82A0E17),
        Color::hex(0xCCFF3B5C),
        0.55,
        Action::SendKey(RemoteKey::Power),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconPower, ui.dp(24.0), pr.cx(), pr.cy(), Color::hex(0xFFFF4D6D));
}

fn draw_bottom_dock(ui: &mut UiState, r: &mut GlRenderer, rect: Rect, acc: Color) {
    r.push_glass_box(
        rect,
        ui.dp(24.0),
        ui.dp(1.2),
        0.08,
        Color::hex(0xE40B101B),
        Color::hex(0x28FFFFFF),
    );

    let tab_w = rect.w / 4.0;
    let ind_pad = ui.dp(5.0);
    let ind_x = rect.x + ui.tab_spring.value * tab_w + ind_pad;
    let ind_rect = Rect::new(ind_x, rect.y + ind_pad, tab_w - ind_pad * 2.0, rect.h - ind_pad * 2.0);
    r.push_glass_box(
        ind_rect,
        ui.dp(19.0),
        ui.dp(1.0),
        0.38,
        acc.with_alpha(0.18),
        acc.with_alpha(0.65),
    );

    let items = [
        (Tab::Remote, Sprite::IconRemoteTab, Sprite::LblTabRemote, 20),
        (Tab::Numpad, Sprite::IconNumpad, Sprite::LblTabNumpad, 21),
        (Tab::Apps, Sprite::IconApps, Sprite::LblTabApps, 22),
        (Tab::Devices, Sprite::IconDevices, Sprite::LblTabDevices, 23),
    ];

    for (i, (tab, icon, lbl, id)) in items.iter().enumerate() {
        let tr = Rect::new(rect.x + i as f32 * tab_w, rect.y, tab_w, rect.h);
        let active = ui.active_tab == *tab;
        let col = if active { acc } else { Color::hex(0xFF7C8CA3) };
        let txt_col = if active { Color::WHITE } else { Color::hex(0xFF7C8CA3) };
        ui.atlas.draw_sprite_in_box(r, *icon, ui.dp(21.0), tr.cx(), tr.y + tr.h * 0.38, col);
        ui.atlas.draw_sprite_centered(r, *lbl, tr.cx(), tr.y + tr.h * 0.74, 0.72, txt_col);
        ui.hits.push(HitTarget {
            id: *id,
            rect: tr,
            action: Action::SwitchTab(*tab),
            is_round: false,
        });
    }
}

fn draw_tab_remote(ui: &mut UiState, r: &mut GlRenderer, body: Rect, acc: Color) {
    let gap = ui.dp(10.0);
    let strip_h = ui.dp(38.0);

    // Top Quick Strip: [D-Pad | Touchpad]  +  [Mute]  +  [Keyboard]
    let seg_w = body.w * 0.50;
    let seg_rect = Rect::new(body.x, body.y, seg_w, strip_h);
    r.push_glass_box(
        seg_rect,
        strip_h * 0.5,
        ui.dp(1.0),
        0.0,
        Color::hex(0xC80D1320),
        Color::hex(0x22FFFFFF),
    );
    let half_w = seg_w * 0.5;
    let slider_x = seg_rect.x + ui.pad_spring.value * half_w + ui.dp(3.0);
    r.push_glass_box(
        Rect::new(slider_x, seg_rect.y + ui.dp(3.0), half_w - ui.dp(6.0), strip_h - ui.dp(6.0)),
        (strip_h - ui.dp(6.0)) * 0.5,
        ui.dp(1.0),
        0.28,
        acc.with_alpha(0.22),
        acc.with_alpha(0.75),
    );
    ui.atlas.draw_sprite_centered(
        r,
        Sprite::LblDpad,
        seg_rect.x + half_w * 0.5,
        seg_rect.cy(),
        0.82,
        if !ui.pad_is_touchpad { Color::WHITE } else { Color::hex(0xFF7C8CA3) },
    );
    ui.atlas.draw_sprite_centered(
        r,
        Sprite::LblTouchpad,
        seg_rect.x + half_w * 1.5,
        seg_rect.cy(),
        0.82,
        if ui.pad_is_touchpad { Color::WHITE } else { Color::hex(0xFF7C8CA3) },
    );
    ui.hits.push(HitTarget {
        id: 100,
        rect: seg_rect,
        action: Action::TogglePadMode,
        is_round: false,
    });

    let right_w = (body.w - seg_w - gap * 2.0) * 0.5;
    let mute_r = push_btn(
        ui,
        r,
        101,
        Rect::new(seg_rect.x + seg_w + gap, body.y, right_w, strip_h),
        strip_h * 0.5,
        false,
        Color::hex(0xCC111827),
        Color::hex(0x28FFFFFF),
        0.0,
        Action::SendKey(RemoteKey::Mute),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconMute, ui.dp(18.0), mute_r.cx(), mute_r.cy(), Color::hex(0xFFFB7185));

    let kb_r = push_btn(
        ui,
        r,
        102,
        Rect::new(seg_rect.x + seg_w + gap * 2.0 + right_w, body.y, right_w, strip_h),
        strip_h * 0.5,
        false,
        Color::hex(0xCC111827),
        Color::hex(0x28FFFFFF),
        0.0,
        Action::OpenKeyboard,
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconKeyboard, ui.dp(19.0), kb_r.cx(), kb_r.cy(), acc);

    // Centerpiece: D-Pad Ring OR Precision Touchpad
    let avail = body.h - strip_h - gap;
    let hero_h = (avail * 0.54).clamp(ui.dp(196.0), ui.dp(300.0));
    let hero_y = body.y + strip_h + gap;
    let hero_rect = Rect::new(body.x, hero_y, body.w, hero_h);

    if ui.pad_is_touchpad {
        draw_touchpad_hero(ui, r, hero_rect, acc);
    } else {
        draw_dpad_hero(ui, r, hero_rect, acc);
    }

    // Lower Control Deck: [Vol Rocker] [Media + Info + Signal Wave] [Ch Rocker]
    let lower_y = hero_y + hero_h + gap;
    let lower_h = (body.y + body.h - lower_y).max(ui.dp(140.0));
    draw_lower_deck(ui, r, Rect::new(body.x, lower_y, body.w, lower_h), acc);
}

fn draw_dpad_hero(ui: &mut UiState, r: &mut GlRenderer, area: Rect, acc: Color) {
    let ring_d = (area.h - ui.dp(6.0)).min(area.w * 0.66).min(ui.dp(248.0));
    let cx = area.cx();
    let cy = area.cy();
    let ring_rect = Rect::new(cx - ring_d * 0.5, cy - ring_d * 0.5, ring_d, ring_d);

    // Outer recessed circular bezel
    r.push_glass_box(
        ring_rect,
        ring_d * 0.5,
        ui.dp(1.4),
        0.18,
        Color::hex(0xDD0D1322),
        Color::hex(0x32FFFFFF),
    );
    // Subtle inner groove ring
    let inner_d = ring_d * 0.88;
    r.push_glass_box(
        Rect::new(cx - inner_d * 0.5, cy - inner_d * 0.5, inner_d, inner_d),
        inner_d * 0.5,
        ui.dp(0.8),
        0.0,
        Color::hex(0xFF0A0F1B),
        acc.with_alpha(0.20),
    );

    // 4 Cardinal Direction Buttons inside ring
    let btn_sz = ring_d * 0.28;
    let offset = ring_d * 0.34;
    let dirs = [
        (110, cx, cy - offset, Sprite::IconChevUp, RemoteKey::Up),
        (111, cx, cy + offset, Sprite::IconChevDown, RemoteKey::Down),
        (112, cx - offset, cy, Sprite::IconChevLeft, RemoteKey::Left),
        (113, cx + offset, cy, Sprite::IconChevRight, RemoteKey::Right),
    ];
    for (id, bx, by, icon, key) in dirs {
        let br = Rect::new(bx - btn_sz * 0.5, by - btn_sz * 0.5, btn_sz, btn_sz);
        let pressed = ui.active_hit_id == Some(id);
        let dr = push_btn(
            ui,
            r,
            id,
            br,
            btn_sz * 0.5,
            true,
            if pressed { acc.with_alpha(0.24) } else { Color::TRANSPARENT },
            if pressed { acc.with_alpha(0.65) } else { Color::TRANSPARENT },
            if pressed { 0.5 } else { 0.0 },
            Action::SendKey(key),
        );
        ui.atlas.draw_sprite_in_box(
            r,
            icon,
            ui.dp(24.0),
            dr.cx(),
            dr.cy(),
            if pressed { acc } else { Color::hex(0xFFE2E8F0) },
        );
    }

    // Center Luminous OK Orb
    let ok_d = ring_d * 0.36;
    let ok_rect = Rect::new(cx - ok_d * 0.5, cy - ok_d * 0.5, ok_d, ok_d);
    let ok_dr = push_btn(
        ui,
        r,
        114,
        ok_rect,
        ok_d * 0.5,
        true,
        acc.with_alpha(0.18),
        acc.with_alpha(0.85),
        0.48,
        Action::SendKey(RemoteKey::Ok),
    );
    ui.atlas.draw_sprite_centered(r, Sprite::LblOk, ok_dr.cx(), ok_dr.cy(), 1.0, Color::WHITE);

    // 4 Corner Floating Action Pills outside ring
    let cw = ((area.w - ring_d) * 0.5 - ui.dp(10.0)).clamp(ui.dp(46.0), ui.dp(74.0));
    let ch = ui.dp(48.0);
    let lx = area.x;
    let rx = area.x + area.w - cw;
    let ty = area.y + ui.dp(4.0);
    let by = area.y + area.h - ch - ui.dp(4.0);

    let corners = [
        (115, Rect::new(lx, ty, cw, ch), Sprite::IconBack, RemoteKey::Back, Color::hex(0xFFE2E8F0)),
        (116, Rect::new(rx, ty, cw, ch), Sprite::IconHome, RemoteKey::Home, acc),
        (117, Rect::new(lx, by, cw, ch), Sprite::IconMenu, RemoteKey::Menu, Color::hex(0xFFE2E8F0)),
        (118, Rect::new(rx, by, cw, ch), Sprite::IconSource, RemoteKey::Source, Color::hex(0xFF38BDF8)),
    ];
    for (id, cr, icon, key, col) in corners {
        let dr = push_btn(
            ui,
            r,
            id,
            cr,
            ui.dp(16.0),
            false,
            Color::hex(0xD4111827),
            Color::hex(0x28FFFFFF),
            0.0,
            Action::SendKey(key),
        );
        ui.atlas.draw_sprite_in_box(r, icon, ui.dp(20.0), dr.cx(), dr.cy(), col);
    }
}

fn draw_touchpad_hero(ui: &mut UiState, r: &mut GlRenderer, area: Rect, acc: Color) {
    let nav_h = ui.dp(46.0);
    let gap = ui.dp(10.0);
    let pad_rect = Rect::new(area.x, area.y, area.w, (area.h - nav_h - gap).max(ui.dp(130.0)));
    ui.touchpad_rect = pad_rect;

    r.push_glass_box(
        pad_rect,
        ui.dp(22.0),
        ui.dp(1.3),
        if ui.dragging_touchpad { 0.45 } else { 0.14 },
        Color::hex(0xDF0B101C),
        acc.with_alpha(if ui.dragging_touchpad { 0.72 } else { 0.34 }),
    );

    // Subtle micro-dot surface matrix inside touchpad
    let cols = 7;
    let rows = 4;
    for gy in 0..rows {
        for gx in 0..cols {
            let px = pad_rect.x + pad_rect.w * ((gx + 1) as f32 / (cols + 1) as f32);
            let py = pad_rect.y + pad_rect.h * ((gy + 1) as f32 / (rows + 1) as f32);
            let d = if ui.dragging_touchpad {
                ((px - ui.pointer_pos.x).powi(2) + (py - ui.pointer_pos.y).powi(2)).sqrt()
            } else {
                9999.0
            };
            let glow = (1.0 - d / ui.dp(95.0)).clamp(0.0, 1.0);
            let dot_sz = ui.dp(2.6 + glow * 2.2);
            let dot_col = Color::hex(0xFF475569).lerp(acc, glow).with_alpha(0.28 + glow * 0.65);
            r.push_glass_box(
                Rect::new(px - dot_sz * 0.5, py - dot_sz * 0.5, dot_sz, dot_sz),
                dot_sz * 0.5,
                0.0,
                0.0,
                dot_col,
                Color::TRANSPARENT,
            );
        }
    }

    // Finger trail glowing ribbon
    for dot in &ui.trail {
        let life = (1.0 - dot.age / 0.35).clamp(0.0, 1.0);
        let sz = ui.dp(8.0 + life * 16.0);
        r.push_glass_box(
            Rect::new(dot.x - sz * 0.5, dot.y - sz * 0.5, sz, sz),
            sz * 0.5,
            0.0,
            0.8 * life,
            acc.with_alpha(0.35 * life),
            acc.with_alpha(0.5 * life),
        );
    }

    ui.atlas.draw_sprite_in_box(
        r,
        Sprite::IconTouchpad,
        ui.dp(34.0),
        pad_rect.cx(),
        pad_rect.cy() - ui.dp(14.0),
        acc.with_alpha(0.42),
    );
    ui.atlas.draw_sprite_centered(
        r,
        Sprite::LblTouchHint1,
        pad_rect.cx(),
        pad_rect.cy() + ui.dp(16.0),
        0.82,
        Color::hex(0xFF94A3B8),
    );
    ui.atlas.draw_sprite_centered(
        r,
        Sprite::LblTouchHint2,
        pad_rect.cx(),
        pad_rect.cy() + ui.dp(34.0),
        0.74,
        Color::hex(0xFF64748B),
    );

    // Bottom 4-button Nav Bar below touchpad
    let nav_y = pad_rect.y + pad_rect.h + gap;
    let bw = (area.w - gap * 3.0) / 4.0;
    let navs = [
        (120, Sprite::IconBack, RemoteKey::Back, Color::hex(0xFFE2E8F0)),
        (121, Sprite::IconHome, RemoteKey::Home, acc),
        (122, Sprite::IconMenu, RemoteKey::Menu, Color::hex(0xFFE2E8F0)),
        (123, Sprite::IconSource, RemoteKey::Source, Color::hex(0xFF38BDF8)),
    ];
    for (i, (id, icon, key, col)) in navs.iter().enumerate() {
        let nr = push_btn(
            ui,
            r,
            *id,
            Rect::new(area.x + i as f32 * (bw + gap), nav_y, bw, nav_h),
            ui.dp(15.0),
            false,
            Color::hex(0xD4111827),
            Color::hex(0x28FFFFFF),
            0.0,
            Action::SendKey(*key),
        );
        ui.atlas.draw_sprite_in_box(r, *icon, ui.dp(20.0), nr.cx(), nr.cy(), *col);
    }
}

fn draw_lower_deck(ui: &mut UiState, r: &mut GlRenderer, area: Rect, acc: Color) {
    let col_w = (area.w * 0.22).clamp(ui.dp(66.0), ui.dp(82.0));
    let gap = ui.dp(12.0);
    let mid_w = (area.w - col_w * 2.0 - gap * 2.0).max(ui.dp(100.0));

    // Left Volume Capsule Rocker
    let vol_r = Rect::new(area.x, area.y, col_w, area.h);
    r.push_glass_box(
        vol_r,
        ui.dp(24.0),
        ui.dp(1.2),
        0.08,
        Color::hex(0xDC0E1422),
        Color::hex(0x2AFFFFFF),
    );
    let half_h = vol_r.h * 0.5;
    let v_plus = push_btn(
        ui,
        r,
        130,
        Rect::new(vol_r.x + ui.dp(4.0), vol_r.y + ui.dp(4.0), col_w - ui.dp(8.0), half_h - ui.dp(14.0)),
        ui.dp(20.0),
        false,
        Color::TRANSPARENT,
        Color::TRANSPARENT,
        0.0,
        Action::SendKey(RemoteKey::VolUp),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconPlus, ui.dp(22.0), v_plus.cx(), v_plus.cy(), Color::WHITE);

    let v_minus = push_btn(
        ui,
        r,
        131,
        Rect::new(vol_r.x + ui.dp(4.0), vol_r.y + half_h + ui.dp(10.0), col_w - ui.dp(8.0), half_h - ui.dp(14.0)),
        ui.dp(20.0),
        false,
        Color::TRANSPARENT,
        Color::TRANSPARENT,
        0.0,
        Action::SendKey(RemoteKey::VolDown),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconMinus, ui.dp(22.0), v_minus.cx(), v_minus.cy(), Color::WHITE);

    // Center Vol label + glowing bar
    ui.atlas.draw_sprite_centered(r, Sprite::LblVol, vol_r.cx(), vol_r.cy() - ui.dp(5.0), 0.72, Color::hex(0xFF94A3B8));
    let bar_w = col_w * 0.52;
    let bar_x = vol_r.cx() - bar_w * 0.5;
    let bar_y = vol_r.cy() + ui.dp(5.0);
    r.push_glass_box(Rect::new(bar_x, bar_y, bar_w, ui.dp(4.0)), ui.dp(2.0), 0.0, 0.0, Color::hex(0xFF1E293B), Color::TRANSPARENT);
    r.push_glass_box(
        Rect::new(bar_x, bar_y, bar_w * ui.vol_spring.value.clamp(0.05, 1.0), ui.dp(4.0)),
        ui.dp(2.0),
        0.0,
        0.55,
        acc,
        acc,
    );

    // Right Channel Capsule Rocker
    let ch_r = Rect::new(area.x + area.w - col_w, area.y, col_w, area.h);
    r.push_glass_box(
        ch_r,
        ui.dp(24.0),
        ui.dp(1.2),
        0.08,
        Color::hex(0xDC0E1422),
        Color::hex(0x2AFFFFFF),
    );
    let c_up = push_btn(
        ui,
        r,
        132,
        Rect::new(ch_r.x + ui.dp(4.0), ch_r.y + ui.dp(4.0), col_w - ui.dp(8.0), half_h - ui.dp(14.0)),
        ui.dp(20.0),
        false,
        Color::TRANSPARENT,
        Color::TRANSPARENT,
        0.0,
        Action::SendKey(RemoteKey::ChUp),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconChevUp, ui.dp(22.0), c_up.cx(), c_up.cy(), Color::WHITE);

    let c_dn = push_btn(
        ui,
        r,
        133,
        Rect::new(ch_r.x + ui.dp(4.0), ch_r.y + half_h + ui.dp(10.0), col_w - ui.dp(8.0), half_h - ui.dp(14.0)),
        ui.dp(20.0),
        false,
        Color::TRANSPARENT,
        Color::TRANSPARENT,
        0.0,
        Action::SendKey(RemoteKey::ChDown),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconChevDown, ui.dp(22.0), c_dn.cx(), c_dn.cy(), Color::WHITE);
    ui.atlas.draw_sprite_centered(r, Sprite::LblCh, ch_r.cx(), ch_r.cy(), 0.78, Color::hex(0xFF94A3B8));

    // Middle Column: Media Transport + Info/Exit + Live IR/Signal Pulse Visualizer
    let mid_x = area.x + col_w + gap;
    let row_gap = ui.dp(8.0);
    let row_h = ((area.h - row_gap * 2.0) / 3.0).clamp(ui.dp(38.0), ui.dp(56.0));

    // Row 1: Rew / PlayPause / FF
    let m_bw = (mid_w - ui.dp(12.0)) / 3.0;
    let media = [
        (134, Sprite::IconRew, RemoteKey::Rewind, Color::hex(0xFFE2E8F0)),
        (135, Sprite::IconPlay, RemoteKey::PlayPause, acc),
        (136, Sprite::IconFf, RemoteKey::FastForward, Color::hex(0xFFE2E8F0)),
    ];
    for (i, (id, icon, key, col)) in media.iter().enumerate() {
        let mr = push_btn(
            ui,
            r,
            *id,
            Rect::new(mid_x + i as f32 * (m_bw + ui.dp(6.0)), area.y, m_bw, row_h),
            ui.dp(16.0),
            false,
            Color::hex(0xD4111827),
            Color::hex(0x28FFFFFF),
            0.0,
            Action::SendKey(*key),
        );
        ui.atlas.draw_sprite_in_box(r, *icon, ui.dp(19.0), mr.cx(), mr.cy(), *col);
    }

    // Row 2: Info + Exit
    let half_mid = (mid_w - ui.dp(8.0)) * 0.5;
    let r2y = area.y + row_h + row_gap;
    let info_r = push_btn(
        ui,
        r,
        137,
        Rect::new(mid_x, r2y, half_mid, row_h),
        ui.dp(16.0),
        false,
        Color::hex(0xD4111827),
        Color::hex(0x24FFFFFF),
        0.0,
        Action::SendKey(RemoteKey::Info),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconInfo, ui.dp(15.0), info_r.x + ui.dp(15.0), info_r.cy(), Color::hex(0xFF94A3B8));
    ui.atlas.draw_sprite_left(r, Sprite::LblInfo, info_r.x + ui.dp(25.0), info_r.cy(), 0.68, Color::hex(0xFFE2E8F0));

    let exit_r = push_btn(
        ui,
        r,
        138,
        Rect::new(mid_x + half_mid + ui.dp(8.0), r2y, half_mid, row_h),
        ui.dp(16.0),
        false,
        Color::hex(0xD4111827),
        Color::hex(0x24FFFFFF),
        0.0,
        Action::SendKey(RemoteKey::Exit),
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconExit, ui.dp(15.0), exit_r.x + ui.dp(15.0), exit_r.cy(), Color::hex(0xFFFB7185));
    ui.atlas.draw_sprite_left(r, Sprite::LblExit, exit_r.x + ui.dp(26.0), exit_r.cy(), 0.72, Color::hex(0xFFE2E8F0));

    // Row 3: Live IR/Signal Pulse Spectrum Visualizer
    let r3y = r2y + row_h + row_gap;
    let wave_h = (area.y + area.h - r3y).max(ui.dp(34.0));
    let wave_r = Rect::new(mid_x, r3y, mid_w, wave_h);
    r.push_glass_box(
        wave_r,
        ui.dp(16.0),
        ui.dp(1.0),
        ui.wave_energy * 0.45,
        Color::hex(0xC80A0F1A),
        acc.with_alpha(0.25 + ui.wave_energy * 0.5),
    );
    let bars = ui.wave_bars.len();
    let bw = (mid_w - ui.dp(26.0)) / bars as f32;
    for i in 0..bars {
        let lvl = ui.wave_bars[i];
        let bh = (wave_h - ui.dp(14.0)) * lvl;
        let bx = wave_r.x + ui.dp(13.0) + i as f32 * bw + bw * 0.22;
        let by = wave_r.cy() - bh * 0.5;
        r.push_glass_box(
            Rect::new(bx, by, (bw * 0.56).max(ui.dp(2.0)), bh.max(ui.dp(3.0))),
            ui.dp(1.5),
            0.0,
            ui.wave_energy * 0.4,
            acc.with_alpha(0.35 + lvl * 0.65),
            Color::TRANSPARENT,
        );
    }
}

fn draw_tab_numpad(ui: &mut UiState, r: &mut GlRenderer, body: Rect, acc: Color) {
    let gap = ui.dp(10.0);
    let mut y = body.y;

    // 1. Quick HDMI / Input Sources
    ui.atlas.draw_sprite_left(r, Sprite::LblSecInputs, body.x + ui.dp(4.0), y + ui.dp(10.0), 0.78, Color::hex(0xFF94A3B8));
    y += ui.dp(24.0);

    let iw = (body.w - gap * 3.0) / 4.0;
    let ih = ui.dp(42.0);
    let inputs = [
        (200, Sprite::LblHdmi1, RemoteKey::Hdmi1),
        (201, Sprite::LblHdmi2, RemoteKey::Hdmi2),
        (202, Sprite::LblHdmi3, RemoteKey::Hdmi3),
        (203, Sprite::LblAv, RemoteKey::Av),
    ];
    for (i, (id, lbl, key)) in inputs.iter().enumerate() {
        let ir = push_btn(
            ui,
            r,
            *id,
            Rect::new(body.x + i as f32 * (iw + gap), y, iw, ih),
            ui.dp(14.0),
            false,
            Color::hex(0xD4111827),
            acc.with_alpha(0.34),
            0.08,
            Action::SendKey(*key),
        );
        ui.atlas.draw_sprite_centered(r, *lbl, ir.cx(), ir.cy(), 0.85, Color::WHITE);
    }
    y += ih + ui.dp(16.0);

    // 2. 4x3 Numeric Keypad
    let color_sec_h = ui.dp(72.0);
    let grid_h = (body.y + body.h - y - color_sec_h).max(ui.dp(200.0));
    let kw = (body.w - gap * 2.0) / 3.0;
    let kh = ((grid_h - gap * 3.0) / 4.0).min(ui.dp(72.0));

    let cells: [(u32, Sprite, RemoteKey); 12] = [
        (211, Sprite::LblDigit1, RemoteKey::Num1),
        (212, Sprite::LblDigit2, RemoteKey::Num2),
        (213, Sprite::LblDigit3, RemoteKey::Num3),
        (214, Sprite::LblDigit4, RemoteKey::Num4),
        (215, Sprite::LblDigit5, RemoteKey::Num5),
        (216, Sprite::LblDigit6, RemoteKey::Num6),
        (217, Sprite::LblDigit7, RemoteKey::Num7),
        (218, Sprite::LblDigit8, RemoteKey::Num8),
        (219, Sprite::LblDigit9, RemoteKey::Num9),
        (220, Sprite::LblInfo, RemoteKey::Info),
        (221, Sprite::LblDigit0, RemoteKey::Num0),
        (222, Sprite::LblBack, RemoteKey::Back),
    ];
    for (idx, (id, lbl, key)) in cells.iter().enumerate() {
        let row = idx / 3;
        let col = idx % 3;
        let kr = push_btn(
            ui,
            r,
            *id,
            Rect::new(body.x + col as f32 * (kw + gap), y + row as f32 * (kh + gap), kw, kh),
            ui.dp(18.0),
            false,
            Color::hex(0xDC101624),
            Color::hex(0x28FFFFFF),
            0.05,
            Action::SendKey(*key),
        );
        let is_sub = idx == 9 || idx == 11;
        ui.atlas.draw_sprite_centered(
            r,
            *lbl,
            kr.cx(),
            kr.cy(),
            if is_sub { 0.85 } else { 1.05 },
            if is_sub { acc } else { Color::WHITE },
        );
    }

    // 3. 4 Authentic Color Keys (Red / Green / Yellow / Blue)
    let cy = y + 4.0 * (kh + gap) + ui.dp(6.0);
    ui.atlas.draw_sprite_left(r, Sprite::LblSecColors, body.x + ui.dp(4.0), cy + ui.dp(8.0), 0.78, Color::hex(0xFF94A3B8));
    let cky = cy + ui.dp(22.0);
    let ckw = (body.w - gap * 3.0) / 4.0;
    let ckh = ui.dp(38.0);
    let colors = [
        (230, Color::hex(0xFFEF4444), RemoteKey::Red),
        (231, Color::hex(0xFF22C55E), RemoteKey::Green),
        (232, Color::hex(0xFFEAB308), RemoteKey::Yellow),
        (233, Color::hex(0xFF3B82F6), RemoteKey::Blue),
    ];
    for (i, (id, col, key)) in colors.iter().enumerate() {
        let cr = push_btn(
            ui,
            r,
            *id,
            Rect::new(body.x + i as f32 * (ckw + gap), cky, ckw, ckh),
            ckh * 0.5,
            false,
            col.with_alpha(0.24),
            col.with_alpha(0.85),
            0.25,
            Action::SendKey(*key),
        );
        r.push_glass_box(
            Rect::new(cr.cx() - ui.dp(12.0), cr.cy() - ui.dp(4.0), ui.dp(24.0), ui.dp(8.0)),
            ui.dp(4.0),
            0.0,
            0.6,
            *col,
            *col,
        );
    }
}

fn draw_tab_apps(ui: &mut UiState, r: &mut GlRenderer, body: Rect, acc: Color) {
    let gap = ui.dp(12.0);
    let mut y = body.y;

    ui.atlas.draw_sprite_left(r, Sprite::LblSecApps, body.x + ui.dp(4.0), y + ui.dp(10.0), 0.80, Color::hex(0xFF94A3B8));
    y += ui.dp(24.0);

    let cw = (body.w - gap) * 0.5;
    let ch = ((body.h * 0.48 - ui.dp(24.0)) / 3.0).clamp(ui.dp(56.0), ui.dp(84.0));

    let apps: [(u32, Sprite, Color, RemoteKey); 6] = [
        (300, Sprite::LblYoutube, Color::hex(0xFFFF2D55), RemoteKey::LaunchYoutube),
        (301, Sprite::LblNetflix, Color::hex(0xFFE50914), RemoteKey::LaunchNetflix),
        (302, Sprite::LblPrime, Color::hex(0xFF00A8E1), RemoteKey::LaunchPrime),
        (303, Sprite::LblSpotify, Color::hex(0xFF1DB954), RemoteKey::LaunchSpotify),
        (304, Sprite::LblBrowser, Color::hex(0xFF00E5FF), RemoteKey::LaunchBrowser),
        (305, Sprite::LblSettings, Color::hex(0xFF8B5CF6), RemoteKey::Settings),
    ];

    for (i, (id, lbl, brand_col, key)) in apps.iter().enumerate() {
        let row = i / 2;
        let col = i % 2;
        let ar = push_btn(
            ui,
            r,
            *id,
            Rect::new(body.x + col as f32 * (cw + gap), y + row as f32 * (ch + gap), cw, ch),
            ui.dp(20.0),
            false,
            Color::hex(0xDC101624),
            brand_col.with_alpha(0.45),
            0.16,
            Action::SendKey(*key),
        );
        // Brand accent orb on left
        r.push_glass_box(
            Rect::new(ar.x + ui.dp(14.0), ar.cy() - ui.dp(14.0), ui.dp(28.0), ui.dp(28.0)),
            ui.dp(9.0),
            ui.dp(1.0),
            0.38,
            brand_col.with_alpha(0.24),
            brand_col.with_alpha(0.9),
        );
        ui.atlas.draw_sprite_in_box(
            r,
            if i == 5 { Sprite::IconSettings } else { Sprite::IconPlay },
            ui.dp(15.0),
            ar.x + ui.dp(28.0),
            ar.cy(),
            *brand_col,
        );
        ui.atlas.draw_sprite_centered(
            r,
            *lbl,
            ar.x + ui.dp(50.0) + (ar.w - ui.dp(58.0)) * 0.5,
            ar.cy(),
            0.92,
            Color::WHITE,
        );
    }

    y += 3.0 * (ch + gap) + ui.dp(8.0);

    // Media Deck
    ui.atlas.draw_sprite_left(r, Sprite::LblSecMedia, body.x + ui.dp(4.0), y + ui.dp(10.0), 0.80, Color::hex(0xFF94A3B8));
    y += ui.dp(24.0);

    let mbw = (body.w - gap * 4.0) / 5.0;
    let mbh = ui.dp(54.0);
    let transp = [
        (310, Sprite::IconRew, RemoteKey::Rewind, Color::hex(0xFFE2E8F0)),
        (311, Sprite::IconPlay, RemoteKey::Play, Color::hex(0xFF10B981)),
        (312, Sprite::IconPause, RemoteKey::Pause, acc),
        (313, Sprite::IconStop, RemoteKey::Stop, Color::hex(0xFFFB7185)),
        (314, Sprite::IconFf, RemoteKey::FastForward, Color::hex(0xFFE2E8F0)),
    ];
    for (i, (id, icon, key, col)) in transp.iter().enumerate() {
        let mr = push_btn(
            ui,
            r,
            *id,
            Rect::new(body.x + i as f32 * (mbw + gap), y, mbw, mbh),
            ui.dp(16.0),
            false,
            Color::hex(0xDC101624),
            Color::hex(0x28FFFFFF),
            0.0,
            Action::SendKey(*key),
        );
        ui.atlas.draw_sprite_in_box(r, *icon, ui.dp(20.0), mr.cx(), mr.cy(), *col);
    }

    y += mbh + ui.dp(16.0);

    // Big Keyboard Input Bar for Smart TV Search
    let kbh = ui.dp(56.0);
    let kbr = push_btn(
        ui,
        r,
        320,
        Rect::new(body.x, y, body.w, kbh),
        ui.dp(18.0),
        false,
        acc.with_alpha(0.14),
        acc.with_alpha(0.65),
        0.24,
        Action::OpenKeyboard,
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconKeyboard, ui.dp(22.0), kbr.x + ui.dp(28.0), kbr.cy(), acc);
    ui.atlas.draw_sprite_centered(r, Sprite::LblTypeOnTv, kbr.cx() + ui.dp(10.0), kbr.cy(), 0.96, Color::WHITE);
}

fn draw_tab_devices(ui: &mut UiState, r: &mut GlRenderer, body: Rect, _acc: Color) {
    let gap = ui.dp(10.0);
    let mut y = body.y;

    // Top Action Pills: [Quét TV Wi-Fi] | [Dò mã TV thường] | [IP]
    let btn_h = ui.dp(46.0);
    let w_scan = body.w * 0.36;
    let w_auto = body.w * 0.38;
    let w_ip = (body.w - w_scan - w_auto - gap * 2.0).max(ui.dp(60.0));

    let scanning = ui.smart.snapshot.lock().map(|s| s.scanning).unwrap_or(false);

    let sr = push_btn(
        ui,
        r,
        400,
        Rect::new(body.x, y, w_scan, btn_h),
        ui.dp(15.0),
        false,
        Color::hex(0xFF00E5FF).with_alpha(0.16),
        Color::hex(0xFF00E5FF).with_alpha(0.75),
        if scanning { 0.6 } else { 0.2 },
        Action::ScanLan,
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconRadar, ui.dp(18.0), sr.x + ui.dp(18.0), sr.cy(), Color::hex(0xFF00E5FF));
    ui.atlas.draw_sprite_centered(
        r,
        if scanning { Sprite::LblScanning } else { Sprite::LblScanWifi },
        sr.cx() + ui.dp(10.0),
        sr.cy(),
        0.82,
        Color::WHITE,
    );

    let ar = push_btn(
        ui,
        r,
        401,
        Rect::new(body.x + w_scan + gap, y, w_auto, btn_h),
        ui.dp(15.0),
        false,
        Color::hex(0xFFFF9F1C).with_alpha(0.16),
        Color::hex(0xFFFF9F1C).with_alpha(0.75),
        0.2,
        Action::OpenAutoMatch,
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconMagic, ui.dp(18.0), ar.x + ui.dp(18.0), ar.cy(), Color::hex(0xFFFF9F1C));
    ui.atlas.draw_sprite_centered(r, Sprite::LblAutoMatch, ar.cx() + ui.dp(10.0), ar.cy(), 0.80, Color::WHITE);

    let ir_btn = push_btn(
        ui,
        r,
        402,
        Rect::new(body.x + w_scan + w_auto + gap * 2.0, y, w_ip, btn_h),
        ui.dp(15.0),
        false,
        Color::hex(0xD8111827),
        Color::hex(0x32FFFFFF),
        0.0,
        Action::OpenManualIp,
    );
    ui.atlas.draw_dyn_text(r, "+ IP", ir_btn.cx(), ir_btn.cy(), ui.dp(13.0), true, true, w_ip - ui.dp(8.0), Color::WHITE);

    y += btn_h + ui.dp(10.0);

    // Hardware & Network Diagnostic Bar
    let diag_h = ui.dp(34.0);
    let diag_r = Rect::new(body.x, y, body.w, diag_h);
    r.push_glass_box(diag_r, ui.dp(12.0), ui.dp(1.0), 0.0, Color::hex(0xB80B101C), Color::hex(0x1EFFFFFF));
    let (local_ip, bl_cnt, discovered, active_ip) = {
        let s = ui.smart.snapshot.lock().unwrap();
        (
            s.local_ip.clone(),
            s.broadlink_count,
            s.discovered.clone(),
            s.active_tv.as_ref().map(|t| t.ip.clone()).unwrap_or_default(),
        )
    };
    let hw_txt = if ui.ir.has_hw_ir {
        format!("IR tích hợp: Sẵn sàng • Wi-Fi: {}", local_ip)
    } else if bl_cnt > 0 {
        format!("Broadlink IR: {} thiết bị • Wi-Fi: {}", bl_cnt, local_ip)
    } else {
        format!("Không có mắt IR • Dùng Wi-Fi / Broadlink ({})", local_ip)
    };
    ui.atlas.draw_dyn_text(
        r,
        &hw_txt,
        diag_r.cx(),
        diag_r.cy(),
        ui.dp(11.5),
        false,
        true,
        diag_r.w - ui.dp(20.0),
        if ui.ir.has_hw_ir { Color::hex(0xFF10B981) } else { Color::hex(0xFF94A3B8) },
    );

    y += diag_h + ui.dp(10.0);

    // Scrollable Device + IR Profile Viewport
    let scroll_rect = Rect::new(body.x, y, body.w, (body.y + body.h - y).max(ui.dp(100.0)));
    ui.scroll_area = scroll_rect;
    r.set_scissor(Some(scroll_rect));

    let mut cy = scroll_rect.y - ui.scroll_y;
    let card_h = ui.dp(66.0);
    let card_gap = ui.dp(8.0);

    // Section 1: Smart TVs on LAN
    ui.atlas.draw_sprite_left(r, Sprite::LblSecSmart, scroll_rect.x + ui.dp(4.0), cy + ui.dp(10.0), 0.78, Color::hex(0xFF00E5FF));
    cy += ui.dp(24.0);

    if scanning {
        let rad_box = Rect::new(scroll_rect.x, cy, scroll_rect.w, ui.dp(56.0));
        r.push_glass_box(rad_box, ui.dp(16.0), ui.dp(1.0), 0.12, Color::hex(0xCC0D1322), Color::hex(0x4400E5FF));
        let pulse_r = ((ui.time_sec * 1.4).fract()) * ui.dp(22.0);
        r.push_ripple(rad_box.x + ui.dp(28.0), rad_box.cy(), pulse_r, ui.dp(2.0), Color::hex(0xFF00E5FF).with_alpha(0.7));
        ui.atlas.draw_dyn_text(
            r,
            "Đang dò SSDP & quét cổng Smart TV trên LAN...",
            rad_box.x + ui.dp(54.0),
            rad_box.cy(),
            ui.dp(12.5),
            false,
            false,
            rad_box.w - ui.dp(70.0),
            Color::WHITE,
        );
        cy += ui.dp(64.0);
    }

    if discovered.is_empty() && !scanning {
        let empty_r = Rect::new(scroll_rect.x, cy, scroll_rect.w, ui.dp(56.0));
        r.push_glass_box(empty_r, ui.dp(16.0), ui.dp(1.0), 0.0, Color::hex(0xB80E1422), Color::hex(0x1EFFFFFF));
        ui.atlas.draw_dyn_text(
            r,
            "Chưa thấy Smart TV — bấm Quét TV Wi-Fi hoặc + IP",
            empty_r.cx(),
            empty_r.cy(),
            ui.dp(12.5),
            false,
            true,
            empty_r.w - ui.dp(20.0),
            Color::hex(0xFF94A3B8),
        );
        cy += ui.dp(64.0);
    }

    for (idx, tv) in discovered.iter().enumerate() {
        let card = Rect::new(scroll_rect.x, cy, scroll_rect.w, card_h);
        if card.y + card.h >= scroll_rect.y && card.y <= scroll_rect.y + scroll_rect.h {
            let is_sel = ui.control_mode == ControlMode::WifiSmart && active_ip == tv.ip;
            r.push_glass_box(
                card,
                ui.dp(18.0),
                ui.dp(1.1),
                if is_sel { 0.35 } else { 0.0 },
                Color::hex(0xDC101624),
                if is_sel { Color::hex(0xFF00E5FF) } else { Color::hex(0x28FFFFFF) },
            );
            ui.atlas.draw_sprite_in_box(
                r,
                Sprite::IconTv,
                ui.dp(24.0),
                card.x + ui.dp(24.0),
                card.cy(),
                if is_sel { Color::hex(0xFF00E5FF) } else { Color::hex(0xFF94A3B8) },
            );
            let has_mac = !tv.mac.is_empty();
            let txt_x = card.x + ui.dp(46.0);
            let txt_w = card.w - ui.dp(if has_mac { 228.0 } else { 150.0 });
            ui.atlas.draw_dyn_text(r, &tv.name, txt_x, card.y + card.h * 0.34, ui.dp(14.0), true, false, txt_w, Color::WHITE);
            let sub = format!("{} • {}:{}", tv.kind.label(), tv.ip, tv.port);
            ui.atlas.draw_dyn_text(r, &sub, txt_x, card.y + card.h * 0.68, ui.dp(11.0), false, false, txt_w, Color::hex(0xFF94A3B8));

            let btn_w = ui.dp(82.0);
            let btn_h = ui.dp(34.0);
            if has_mac {
                let wol_w = ui.dp(68.0);
                let wr = push_btn(
                    ui,
                    r,
                    550 + idx as u32,
                    Rect::new(card.x + card.w - btn_w - wol_w - ui.dp(18.0), card.cy() - btn_h * 0.5, wol_w, btn_h),
                    ui.dp(12.0),
                    false,
                    Color::hex(0xFF8B5CF6).with_alpha(0.18),
                    Color::hex(0xFF8B5CF6),
                    0.08,
                    Action::WakeSmartTv(idx),
                );
                ui.atlas.draw_sprite_centered(r, Sprite::LblWol, wr.cx(), wr.cy(), 0.74, Color::WHITE);
            }
            let cr = push_btn(
                ui,
                r,
                500 + idx as u32,
                Rect::new(card.x + card.w - btn_w - ui.dp(12.0), card.cy() - btn_h * 0.5, btn_w, btn_h),
                ui.dp(12.0),
                false,
                if is_sel { Color::hex(0xFF10B981).with_alpha(0.24) } else { Color::hex(0xFF00E5FF).with_alpha(0.18) },
                if is_sel { Color::hex(0xFF10B981) } else { Color::hex(0xFF00E5FF) },
                0.15,
                Action::ConnectSmartTv(idx),
            );
            ui.atlas.draw_sprite_centered(
                r,
                if is_sel { Sprite::LblActive } else { Sprite::LblConnect },
                cr.cx(),
                cr.cy(),
                0.78,
                Color::WHITE,
            );
        }
        cy += card_h + card_gap;
    }

    // Section 2: Regular & Legacy TVs (IR Database)
    cy += ui.dp(8.0);
    ui.atlas.draw_sprite_left(r, Sprite::LblSecIr, scroll_rect.x + ui.dp(4.0), cy + ui.dp(10.0), 0.78, Color::hex(0xFFFF9F1C));
    cy += ui.dp(24.0);

    for (idx, prof) in IR_PROFILES.iter().enumerate() {
        let card = Rect::new(scroll_rect.x, cy, scroll_rect.w, card_h);
        if card.y + card.h >= scroll_rect.y && card.y <= scroll_rect.y + scroll_rect.h {
            let is_sel = ui.control_mode == ControlMode::IrBlaster && ui.ir.active_profile_idx == idx;
            let dr = push_btn(
                ui,
                r,
                600 + idx as u32,
                card,
                ui.dp(18.0),
                false,
                Color::hex(0xDC101624),
                if is_sel { Color::hex(0xFFFF9F1C) } else { Color::hex(0x26FFFFFF) },
                if is_sel { 0.30 } else { 0.0 },
                Action::SelectIrProfile(idx),
            );
            ui.atlas.draw_sprite_in_box(
                r,
                if is_sel { Sprite::IconCheck } else { Sprite::IconIr },
                ui.dp(22.0),
                dr.x + ui.dp(24.0),
                dr.cy(),
                if is_sel { Color::hex(0xFFFF9F1C) } else { Color::hex(0xFF94A3B8) },
            );
            let txt_x = dr.x + ui.dp(46.0);
            let txt_w = dr.w - ui.dp(64.0);
            ui.atlas.draw_dyn_text(r, prof.brand, txt_x, dr.y + dr.h * 0.34, ui.dp(14.5), true, false, txt_w, Color::WHITE);
            let sub = format!("{} • {}", prof.default_protocol.display_name(), prof.model_hint);
            ui.atlas.draw_dyn_text(r, &sub, txt_x, dr.y + dr.h * 0.68, ui.dp(11.0), false, false, txt_w, Color::hex(0xFF94A3B8));
        }
        cy += card_h + card_gap;
    }

    let total_h = (cy + ui.scroll_y) - scroll_rect.y;
    ui.scroll_max = (total_h - scroll_rect.h).max(0.0);
    r.set_scissor(None);
}

fn draw_wizard_modal(ui: &mut UiState, r: &mut GlRenderer, _acc: Color) {
    let alpha = ui.wizard_spring.value.clamp(0.0, 1.0);
    r.push_glass_box(
        Rect::new(0.0, 0.0, ui.width, ui.height),
        0.0,
        0.0,
        0.0,
        Color::hex(0xB803050A).with_alpha(alpha),
        Color::TRANSPARENT,
    );
    if !ui.wizard_open {
        return;
    }

    let mw = (ui.width - ui.dp(40.0)).min(ui.dp(360.0));
    let mh = ui.dp(310.0);
    let modal = Rect::new((ui.width - mw) * 0.5, (ui.height - mh) * 0.5, mw, mh);
    r.push_glass_box(
        modal,
        ui.dp(26.0),
        ui.dp(1.4),
        0.45,
        Color::hex(0xF4101626),
        Color::hex(0xAAFF9F1C),
    );

    let prof = &IR_PROFILES[ui.wizard_idx % IR_PROFILES.len()];
    let title = format!("Dò mã TV ({}/{})", ui.wizard_idx + 1, IR_PROFILES.len());
    ui.atlas.draw_dyn_text(r, &title, modal.cx(), modal.y + ui.dp(30.0), ui.dp(17.0), true, true, mw - ui.dp(32.0), Color::WHITE);
    ui.atlas.draw_dyn_text(r, prof.brand, modal.cx(), modal.y + ui.dp(62.0), ui.dp(20.0), true, true, mw - ui.dp(32.0), Color::hex(0xFFFF9F1C));
    ui.atlas.draw_dyn_text(
        r,
        prof.default_protocol.display_name(),
        modal.cx(),
        modal.y + ui.dp(88.0),
        ui.dp(12.0),
        false,
        true,
        mw - ui.dp(32.0),
        Color::hex(0xFF94A3B8),
    );

    // Big Power Test Button
    let p_btn = push_btn(
        ui,
        r,
        700,
        Rect::new(modal.cx() - ui.dp(82.0), modal.y + ui.dp(112.0), ui.dp(164.0), ui.dp(54.0)),
        ui.dp(27.0),
        false,
        Color::hex(0xFFFF3B5C).with_alpha(0.24),
        Color::hex(0xFFFF3B5C),
        0.5,
        Action::WizardTestPower,
    );
    ui.atlas.draw_sprite_in_box(r, Sprite::IconPower, ui.dp(22.0), p_btn.x + ui.dp(28.0), p_btn.cy(), Color::hex(0xFFFF4D6D));
    ui.atlas.draw_sprite_centered(r, Sprite::LblTestPower, p_btn.cx() + ui.dp(12.0), p_btn.cy(), 0.92, Color::WHITE);

    // Save Button
    let s_btn = push_btn(
        ui,
        r,
        701,
        Rect::new(modal.x + ui.dp(20.0), modal.y + ui.dp(184.0), mw - ui.dp(40.0), ui.dp(46.0)),
        ui.dp(16.0),
        false,
        Color::hex(0xFF10B981).with_alpha(0.22),
        Color::hex(0xFF10B981),
        0.3,
        Action::WizardSaveBrand,
    );
    ui.atlas.draw_sprite_centered(r, Sprite::LblIrWorks, s_btn.cx(), s_btn.cy(), 0.90, Color::WHITE);

    // Bottom row: Next Brand | Cancel
    let bw = (mw - ui.dp(50.0)) * 0.5;
    let by = modal.y + ui.dp(244.0);
    let n_btn = push_btn(
        ui,
        r,
        702,
        Rect::new(modal.x + ui.dp(20.0), by, bw, ui.dp(44.0)),
        ui.dp(14.0),
        false,
        Color::hex(0xFF00E5FF).with_alpha(0.16),
        Color::hex(0xFF00E5FF).with_alpha(0.8),
        0.0,
        Action::WizardNextBrand,
    );
    ui.atlas.draw_sprite_centered(r, Sprite::LblIrNext, n_btn.cx(), n_btn.cy(), 0.84, Color::WHITE);

    let c_btn = push_btn(
        ui,
        r,
        703,
        Rect::new(modal.x + ui.dp(30.0) + bw, by, bw, ui.dp(44.0)),
        ui.dp(14.0),
        false,
        Color::hex(0xD41E293B),
        Color::hex(0x32FFFFFF),
        0.0,
        Action::WizardClose,
    );
    ui.atlas.draw_sprite_centered(r, Sprite::LblCancel, c_btn.cx(), c_btn.cy(), 0.86, Color::hex(0xFFCBD5E1));
}
