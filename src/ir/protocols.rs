#![allow(dead_code)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IrProtocol {
    Nec,         // 38 kHz, standard 8-bit addr + inv_addr + 8-bit cmd + inv_cmd (or 16-bit ext)
    NecExt,      // 38 kHz, 16-bit addr + 16-bit cmd (explicit 32-bit raw LSB-first)
    Samsung32,   // 38 kHz, 4500/4500 leader, 32-bit LSB-first (or MSB per byte)
    SonySirc12,  // 40 kHz, 2400us leader, 12-bit LSB-first, 3x repeat @ 45ms
    SonySirc15,  // 40 kHz, 2400us leader, 15-bit LSB-first, 3x repeat @ 45ms
    SonySirc20,  // 40 kHz, 2400us leader, 20-bit LSB-first, 3x repeat @ 45ms
    Panasonic,   // 37 kHz, Kaseikyo 48-bit (vendor 0x2002 + device + cmd)
    Rc5,         // 36 kHz, Philips Manchester bi-phase (14 bits with toggle bit)
    Rc6,         // 36 kHz, Philips RC-6 Mode 0 (20 bits with toggle bit)
    Sharp15,     // 38 kHz, 15-bit + inverted frame
    Jvc16,       // 38 kHz, 16-bit LSB-first
}

impl IrProtocol {
    pub fn display_name(self) -> &'static str {
        match self {
            IrProtocol::Nec => "NEC 38kHz",
            IrProtocol::NecExt => "NEC-Ext 38kHz",
            IrProtocol::Samsung32 => "Samsung32 38kHz",
            IrProtocol::SonySirc12 => "Sony SIRC-12 40kHz",
            IrProtocol::SonySirc15 => "Sony SIRC-15 40kHz",
            IrProtocol::SonySirc20 => "Sony SIRC-20 40kHz",
            IrProtocol::Panasonic => "Kaseikyo 37kHz",
            IrProtocol::Rc5 => "Philips RC-5 36kHz",
            IrProtocol::Rc6 => "Philips RC-6 36kHz",
            IrProtocol::Sharp15 => "Sharp-15 38kHz",
            IrProtocol::Jvc16 => "JVC-16 38kHz",
        }
    }

    pub fn carrier_hz(self) -> u32 {
        match self {
            IrProtocol::SonySirc12 | IrProtocol::SonySirc15 | IrProtocol::SonySirc20 => 40_000,
            IrProtocol::Panasonic => 37_000,
            IrProtocol::Rc5 | IrProtocol::Rc6 => 36_000,
            _ => 38_000,
        }
    }
}

#[derive(Clone, Debug)]
pub struct IrFrame {
    pub freq_hz: u32,
    /// Alternating microsecond durations: [mark, space, mark, space, ..., mark]
    pub pulses_us: Vec<i32>,
}

/// Synthesize microsecond mark/space timings for Android ConsumerIrManager::transmit.
/// `code` encoding conventions:
/// - NEC/NECExt/Samsung32: 32-bit word stored in standard hex MSB-first notation (e.g. 0x20DF10EF for LG Power)
/// - Sony SIRC: (address << 7) | command, or raw bitfield LSB-first
/// - Panasonic: 48-bit Kaseikyo frame packed in u64 (vendor 0x0220 / 0x2002 + bytes)
/// - RC5: (address << 6) | command (toggle bit injected automatically)
/// - RC6: (address << 8) | command (Mode 0, toggle bit injected automatically)
/// - Sharp15: (address << 8) | command
/// - JVC16: (address << 8) | command
pub fn encode_ir(protocol: IrProtocol, code: u64, toggle_bit: bool) -> IrFrame {
    let freq_hz = protocol.carrier_hz();
    let mut pulses = Vec::with_capacity(140);

    match protocol {
        IrProtocol::Nec | IrProtocol::NecExt => {
            // Standard 32-bit NEC MSB-first representation (e.g. 0x20DF10EF)
            pulses.push(9000);
            pulses.push(4500);
            let word = code as u32;
            for i in (0..32).rev() {
                pulses.push(562);
                if ((word >> i) & 1) != 0 {
                    pulses.push(1688);
                } else {
                    pulses.push(562);
                }
            }
            pulses.push(562);
        }
        IrProtocol::Samsung32 => {
            // Samsung32: 4500us mark, 4500us space, 32-bit MSB-first hex (e.g. 0xE0E040BF)
            pulses.push(4500);
            pulses.push(4500);
            let word = code as u32;
            for i in (0..32).rev() {
                pulses.push(560);
                if ((word >> i) & 1) != 0 {
                    pulses.push(1690);
                } else {
                    pulses.push(560);
                }
            }
            pulses.push(560);
        }
        IrProtocol::SonySirc12 | IrProtocol::SonySirc15 | IrProtocol::SonySirc20 => {
            let bits = match protocol {
                IrProtocol::SonySirc12 => 12,
                IrProtocol::SonySirc15 => 15,
                _ => 20,
            };
            // Sony TVs expect at least 3 consecutive frames spaced at 45ms frame period
            for rep in 0..3 {
                let mut frame_us: i32 = 0;
                pulses.push(2400);
                pulses.push(600);
                frame_us += 3000;
                for i in 0..bits {
                    let bit = (code >> i) & 1;
                    let mark = if bit != 0 { 1200 } else { 600 };
                    pulses.push(mark);
                    frame_us += mark;
                    if i + 1 < bits {
                        pulses.push(600);
                        frame_us += 600;
                    }
                }
                if rep < 2 {
                    let gap = (45_000 - frame_us).max(10_000);
                    pulses.push(gap);
                }
            }
        }
        IrProtocol::Panasonic => {
            // Kaseikyo 48-bit (LSB-first per byte or packed 48 bits MSB-first)
            pulses.push(3480);
            pulses.push(1740);
            for i in (0..48).rev() {
                pulses.push(435);
                if ((code >> i) & 1) != 0 {
                    pulses.push(1305);
                } else {
                    pulses.push(435);
                }
            }
            pulses.push(435);
        }
        IrProtocol::Rc5 => {
            // RC-5: 14 bits: S1(1), S2(1, inverted bit6 of cmd), Toggle(1), Addr(5), Cmd(6)
            let cmd = (code & 0x7F) as u16;
            let addr = ((code >> 7) & 0x1F) as u16;
            let s2 = if (cmd & 0x40) != 0 { 0 } else { 1 };
            let tog = if toggle_bit { 1u16 } else { 0u16 };
            let frame: u16 = (1 << 13) | (s2 << 12) | (tog << 11) | (addr << 6) | (cmd & 0x3F);
            // Manchester encoding: 1 = space(889) then mark(889); 0 = mark(889) then space(889)
            let mut half_bits = Vec::with_capacity(28);
            for i in (0..14).rev() {
                let b = ((frame >> i) & 1) != 0;
                if b {
                    half_bits.push(false);
                    half_bits.push(true);
                } else {
                    half_bits.push(true);
                    half_bits.push(false);
                }
            }
            // Trim leading space (idle low) so sequence starts with mark
            let start = half_bits.iter().position(|&m| m).unwrap_or(0);
            let mut cur_mark = true;
            let mut run = 0i32;
            for &m in &half_bits[start..] {
                if m == cur_mark {
                    run += 889;
                } else {
                    pulses.push(run);
                    cur_mark = m;
                    run = 889;
                }
            }
            if run > 0 && cur_mark {
                pulses.push(run);
            }
        }
        IrProtocol::Rc6 => {
            // RC-6 Mode 0: Leader (2666 mark, 889 space), Start bit (1), Mode (000), Trailer (toggle, 2T), 16-bit payload
            let mut half_bits: Vec<(bool, i32)> = Vec::with_capacity(64);
            let push_manchester = |out: &mut Vec<(bool, i32)>, one: bool, unit: i32| {
                if one {
                    out.push((true, unit));
                    out.push((false, unit));
                } else {
                    out.push((false, unit));
                    out.push((true, unit));
                }
            };
            half_bits.push((true, 2666));
            half_bits.push((false, 889));
            push_manchester(&mut half_bits, true, 444); // Start = 1
            for _ in 0..3 {
                push_manchester(&mut half_bits, false, 444); // Mode = 000
            }
            push_manchester(&mut half_bits, toggle_bit, 889); // Double-width trailer bit
            let payload = code as u16;
            for i in (0..16).rev() {
                push_manchester(&mut half_bits, ((payload >> i) & 1) != 0, 444);
            }
            // Coalesce adjacent identical states
            for (m, dur) in half_bits {
                if pulses.is_empty() {
                    if m {
                        pulses.push(dur);
                    }
                } else {
                    let last_is_mark = pulses.len() % 2 == 1;
                    if m == last_is_mark {
                        if let Some(last) = pulses.last_mut() {
                            *last += dur;
                        }
                    } else {
                        pulses.push(dur);
                    }
                }
            }
            if pulses.len() % 2 == 0 {
                pulses.pop();
            }
        }
        IrProtocol::Sharp15 => {
            // 15-bit LSB-first, 2 frames with upper 10 bits inverted on 2nd frame
            let f1 = (code & 0x7FFF) as u16;
            let f2 = f1 ^ 0x7FE0; // invert command + expansion + check bits
            for (idx, f) in [f1, f2].iter().enumerate() {
                for i in 0..15 {
                    pulses.push(320);
                    if ((f >> i) & 1) != 0 {
                        pulses.push(1680);
                    } else {
                        pulses.push(680);
                    }
                }
                pulses.push(320);
                if idx == 0 {
                    pulses.push(40_000);
                }
            }
        }
        IrProtocol::Jvc16 => {
            // 16-bit JVC: 8400/4200 leader + 16 bits LSB-first
            pulses.push(8400);
            pulses.push(4200);
            let word = code as u16;
            for i in 0..16 {
                pulses.push(525);
                if ((word >> i) & 1) != 0 {
                    pulses.push(1575);
                } else {
                    pulses.push(525);
                }
            }
            pulses.push(525);
        }
    }

    // ConsumerIrManager requires odd-length array (starts & ends with mark)
    if pulses.len() % 2 == 0 && !pulses.is_empty() {
        pulses.pop();
    }
    IrFrame { freq_hz, pulses_us: pulses }
}

/// Helper to pack standard 8-bit NEC address and 8-bit command into 32-bit NEC word
pub const fn nec_std(addr: u8, cmd: u8) -> u64 {
    let a = addr.reverse_bits() as u64;
    let na = (!addr).reverse_bits() as u64;
    let c = cmd.reverse_bits() as u64;
    let nc = (!cmd).reverse_bits() as u64;
    (a << 24) | (na << 16) | (c << 8) | nc
}

/// Helper to pack Samsung32 address + command into 32-bit Samsung word
pub const fn samsung_std(addr: u8, cmd: u8) -> u64 {
    let a = addr.reverse_bits() as u64;
    let c = cmd.reverse_bits() as u64;
    let nc = (!cmd).reverse_bits() as u64;
    (a << 24) | (a << 16) | (c << 8) | nc
}

/// Helper for Sony SIRC (12-bit: 7-bit cmd, 5-bit addr)
pub const fn sony_sirc(addr: u16, cmd: u8) -> u64 {
    ((addr as u64) << 7) | ((cmd as u64) & 0x7F)
}

/// Helper for RC5 / RC6
pub const fn rc5_code(addr: u8, cmd: u8) -> u64 {
    ((addr as u64 & 0x1F) << 7) | (cmd as u64 & 0x7F)
}

pub const fn rc6_code(addr: u8, cmd: u8) -> u64 {
    ((addr as u64) << 8) | (cmd as u64)
}
