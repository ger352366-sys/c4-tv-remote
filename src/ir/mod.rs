#![allow(dead_code)]
pub mod broadlink;
pub mod database;
pub mod protocols;

use database::{find_profile, IrProfile, RemoteKey, IR_PROFILES};
use protocols::{encode_ir, IrFrame};

pub struct IrEngine {
    pub active_profile_idx: usize,
    pub toggle_bit: bool,
    pub last_frame: Option<IrFrame>,
    pub last_protocol_label: String,
    pub last_hex_code: String,
    pub has_hw_ir: bool,
    pub hw_carrier_min: i32,
    pub hw_carrier_max: i32,
    pub broadlink_devs: Vec<broadlink::BroadlinkDevice>,
    pub auto_match_idx: usize,
}

impl IrEngine {
    pub fn new() -> Self {
        Self {
            active_profile_idx: 0,
            toggle_bit: false,
            last_frame: None,
            last_protocol_label: "Samsung32 38kHz".to_string(),
            last_hex_code: String::new(),
            has_hw_ir: false,
            hw_carrier_min: 30_000,
            hw_carrier_max: 60_000,
            broadlink_devs: Vec::new(),
            auto_match_idx: 0,
        }
    }

    pub fn active_profile(&self) -> &'static IrProfile {
        &IR_PROFILES[self.active_profile_idx.min(IR_PROFILES.len() - 1)]
    }

    pub fn select_profile_by_id(&mut self, id: &str) -> bool {
        if let Some(pos) = IR_PROFILES.iter().position(|p| p.id == id) {
            self.active_profile_idx = pos;
            true
        } else {
            false
        }
    }

    pub fn select_profile_idx(&mut self, idx: usize) {
        if idx < IR_PROFILES.len() {
            self.active_profile_idx = idx;
        }
    }

    pub fn synthesize(&mut self, key: RemoteKey) -> Option<IrFrame> {
        let profile = self.active_profile();
        let (proto, code) = profile.lookup(key)?;
        self.toggle_bit = !self.toggle_bit;
        let frame = encode_ir(proto, code, self.toggle_bit);
        self.last_protocol_label = format!("{} • {} xung", proto.display_name(), frame.pulses_us.len());
        self.last_hex_code = format!("0x{:X}", code);
        self.last_frame = Some(frame.clone());
        Some(frame)
    }

    pub fn synthesize_profile_power(&mut self, idx: usize) -> Option<IrFrame> {
        self.select_profile_idx(idx);
        self.synthesize(RemoteKey::Power)
    }

    pub fn profile_by_id(&self, id: &str) -> Option<&'static IrProfile> {
        find_profile(id)
    }
}
