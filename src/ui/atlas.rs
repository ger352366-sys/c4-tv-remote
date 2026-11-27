#![allow(dead_code)]
use crate::gles3::GlRenderer;
use crate::jni;
use crate::math::{Color, Rect};

#[derive(Copy, Clone, Debug)]
pub struct AtlasEntry {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub w: f32,
    pub h: f32,
}

#[repr(usize)]
#[derive(Copy, Clone, Debug)]
pub enum Sprite {
    IconPower = 0,
    IconMute = 1,
    IconHome = 2,
    IconBack = 3,
    IconMenu = 4,
    IconSource = 5,
    IconWifi = 6,
    IconIr = 7,
    IconRadar = 8,
    IconTouchpad = 9,
    IconDpad = 10,
    IconKeyboard = 11,
    IconNumpad = 12,
    IconApps = 13,
    IconDevices = 14,
    IconRemoteTab = 15,
    IconPlay = 16,
    IconPause = 17,
    IconStop = 18,
    IconRew = 19,
    IconFf = 20,
    IconPlus = 21,
    IconMinus = 22,
    IconChevUp = 23,
    IconChevDown = 24,
    IconChevLeft = 25,
    IconChevRight = 26,
    IconInfo = 27,
    IconExit = 28,
    IconSettings = 29,
    IconTv = 30,
    IconCheck = 31,
    IconClear = 32,
    IconMagic = 33,

    LblTabRemote = 100,
    LblTabNumpad = 101,
    LblTabApps = 102,
    LblTabDevices = 103,
    LblOk = 104,
    LblVol = 105,
    LblCh = 106,
    LblBack = 107,
    LblHome = 108,
    LblMenu = 109,
    LblSource = 110,
    LblDpad = 111,
    LblTouchpad = 112,
    LblKeyboard = 113,
    LblMute = 114,
    LblSettings = 115,
    LblInfo = 116,
    LblExit = 117,
    LblScanWifi = 118,
    LblScanning = 119,
    LblAutoMatch = 120,
    LblManualIp = 121,
    LblSecSmart = 122,
    LblSecIr = 123,
    LblTouchHint1 = 124,
    LblTouchHint2 = 125,
    LblSecApps = 126,
    LblSecMedia = 127,
    LblSecInputs = 128,
    LblSecColors = 129,
    LblYoutube = 130,
    LblNetflix = 131,
    LblPrime = 132,
    LblBrowser = 133,
    LblSpotify = 134,
    LblTypeOnTv = 135,
    LblClear = 136,
    LblConnect = 137,
    LblWol = 138,
    LblTestPower = 139,
    LblIrWorks = 140,
    LblIrNext = 141,
    LblCancel = 142,
    LblDigit0 = 143,
    LblDigit1 = 144,
    LblDigit2 = 145,
    LblDigit3 = 146,
    LblDigit4 = 147,
    LblDigit5 = 148,
    LblDigit6 = 149,
    LblDigit7 = 150,
    LblDigit8 = 151,
    LblDigit9 = 152,
    LblHdmi1 = 153,
    LblHdmi2 = 154,
    LblHdmi3 = 155,
    LblAv = 156,
    LblModeIr = 157,
    LblModeWifi = 158,
    LblActive = 159,
}

pub const DYN_COLS: usize = 2;
pub const DYN_ROWS: usize = 32;
pub const DYN_SLOTS: usize = DYN_COLS * DYN_ROWS; // 64 slots
pub const DYN_TEX_W: f32 = 2048.0;
pub const DYN_TEX_H: f32 = 2048.0;
pub const DYN_SLOT_W: f32 = 1024.0;
pub const DYN_SLOT_H: f32 = 64.0;

#[derive(Clone, Default)]
struct DynSlot {
    text: String,
    px_size_q: i32,
    bold: bool,
    w_px: f32,
    h_px: f32,
    last_used: u64,
}

pub struct AtlasManager {
    entries: [Option<AtlasEntry>; 200],
    dyn_slots: Vec<DynSlot>,
    frame_tick: u64,
}

impl AtlasManager {
    pub fn new() -> Self {
        Self {
            entries: [None; 200],
            dyn_slots: vec![DynSlot::default(); DYN_SLOTS],
            frame_tick: 1,
        }
    }

    pub fn clear_dynamic(&mut self) {
        for s in &mut self.dyn_slots {
            s.text.clear();
            s.last_used = 0;
        }
    }

    pub fn register_entry(&mut self, id: usize, u0: f32, v0: f32, u1: f32, v1: f32, w: f32, h: f32) {
        if id < self.entries.len() {
            self.entries[id] = Some(AtlasEntry { u0, v0, u1, v1, w, h });
        }
    }

    pub fn next_frame(&mut self) {
        self.frame_tick = self.frame_tick.wrapping_add(1);
    }

    pub fn draw_sprite_centered(&self, r: &mut GlRenderer, id: Sprite, cx: f32, cy: f32, scale: f32, tint: Color) {
        if let Some(e) = self.entries.get(id as usize).and_then(|x| *x) {
            let w = e.w * scale;
            let h = e.h * scale;
            r.push_sprite(
                Rect::new(cx - w * 0.5, cy - h * 0.5, w, h),
                [e.u0, e.v0, e.u1, e.v1],
                tint,
                false,
            );
        }
    }

    pub fn draw_sprite_left(&self, r: &mut GlRenderer, id: Sprite, x: f32, cy: f32, scale: f32, tint: Color) {
        if let Some(e) = self.entries.get(id as usize).and_then(|x| *x) {
            let w = e.w * scale;
            let h = e.h * scale;
            r.push_sprite(
                Rect::new(x, cy - h * 0.5, w, h),
                [e.u0, e.v0, e.u1, e.v1],
                tint,
                false,
            );
        }
    }

    pub fn draw_sprite_in_box(&self, r: &mut GlRenderer, id: Sprite, box_size: f32, cx: f32, cy: f32, tint: Color) {
        if let Some(e) = self.entries.get(id as usize).and_then(|x| *x) {
            let s = (box_size / e.w.max(e.h).max(1.0)).min(1.5);
            let w = e.w * s;
            let h = e.h * s;
            r.push_sprite(
                Rect::new(cx - w * 0.5, cy - h * 0.5, w, h),
                [e.u0, e.v0, e.u1, e.v1],
                tint,
                false,
            );
        }
    }

    pub fn draw_dyn_text(
        &mut self,
        r: &mut GlRenderer,
        text: &str,
        x: f32,
        cy: f32,
        px_size: f32,
        bold: bool,
        center_x: bool,
        max_w: f32,
        tint: Color,
    ) {
        if text.is_empty() {
            return;
        }
        let px_clamped = px_size.clamp(14.0, 46.0);
        let q = px_clamped.round() as i32;

        let mut hit_idx = None;
        for (i, s) in self.dyn_slots.iter().enumerate() {
            if s.px_size_q == q && s.bold == bold && s.text == text {
                hit_idx = Some(i);
                break;
            }
        }

        let idx = if let Some(i) = hit_idx {
            i
        } else {
            // Find LRU slot
            let mut oldest_i = 0usize;
            let mut oldest_tick = u64::MAX;
            for (i, s) in self.dyn_slots.iter().enumerate() {
                if s.text.is_empty() {
                    oldest_i = i;
                    break;
                }
                if s.last_used < oldest_tick {
                    oldest_tick = s.last_used;
                    oldest_i = i;
                }
            }
            let (rw, rh) = jni::raster_text_slot(oldest_i as i32, text, px_clamped, bold);
            let slot = &mut self.dyn_slots[oldest_i];
            slot.text.clear();
            slot.text.push_str(text);
            slot.px_size_q = q;
            slot.bold = bold;
            slot.w_px = rw.max(1) as f32;
            slot.h_px = rh.max(1) as f32;
            oldest_i
        };

        self.dyn_slots[idx].last_used = self.frame_tick;
        let s = &self.dyn_slots[idx];
        let col = idx % DYN_COLS;
        let row = idx / DYN_COLS;
        let slot_x = col as f32 * DYN_SLOT_W;
        let slot_y = row as f32 * DYN_SLOT_H;

        let u0 = slot_x / DYN_TEX_W;
        let v0 = slot_y / DYN_TEX_H;
        let draw_w_px = s.w_px.min(DYN_SLOT_W - 4.0);
        let u1 = (slot_x + draw_w_px) / DYN_TEX_W;
        let v1 = (slot_y + s.h_px) / DYN_TEX_H;

        let scale = if max_w > 1.0 && draw_w_px > max_w {
            max_w / draw_w_px
        } else {
            1.0
        };
        let dw = draw_w_px * scale;
        let dh = s.h_px * scale;
        let dx = if center_x { x - dw * 0.5 } else { x };
        let dy = cy - dh * 0.5;
        r.push_sprite(Rect::new(dx, dy, dw, dh), [u0, v0, u1, v1], tint, true);
    }
}
