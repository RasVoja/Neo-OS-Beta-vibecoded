//! Step 1274: sound over HDMI from an Intel Arc B-series card (Battlemage,
//! the B580 on the WRX80 test PC).
//!
//! The card's HD Audio controller (8086:e2f7) has an HDMI codec behind it,
//! but the codec stays silent on the link until the card's display engine
//! powers its audio part. The firmware (GOP) lights the screen and leaves
//! audio off; Linux's i915/xe driver turns it on through its audio
//! component. Neo does the same few writes before the HD Audio controller
//! is set up:
//!
//! | Step | Register | What |
//! |---|---|---|
//! | 1 | DC_STATE_EN 0x45504 | display power saving states off |
//! | 2 | PWR_WELL_CTL2 0x45404 | power well 2 on (it carries audio playback) |
//! | 3 | AUD_PIN_BUF_CTL 0x48414 | the audio pin buffer on |
//! | 4 | AUD_CHICKENBIT 0x65f10 bit 15 | codec wake signal, so the codec answers |
//! | 5 | AUD_CFG 0x65000 + 0x100 * t | HDMI pixel clock of the lit mode |
//! | 6 | AUD_PIN_ELD_CP_VLD 0x650c0 | presence on each lit HDMI or DP output |
//!
//! Only cards whose display engine Neo knows (Battlemage, display 14.1)
//! are touched.
//!
//! OFF FOR NOW (owner, 2026-12-27): sound over HDMI stays off until the
//! graphics driver (steps 1260, 1267) is done, because the test PC froze
//! some time after HDMI sound was tried. The default way out is line out
//! (the speakers). `neo.hdmi=on` on the boot line turns it back on for a
//! test; nothing else touches the card's audio part or its HDMI codec.
//! Nothing here changes the picture: the pipes, planes and clocks the
//! firmware set stay as they are.
//!
//! Inspired by: Linux i915 intel_audio.c and the HDA i915 component (2014
//! onward), AmigaOS AHI's one driver per card (1996).

use crate::pci;
use alloc::string::String;
use core::fmt::Write;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicUsize, Ordering};

const DC_STATE_EN: usize = 0x45504;
const PWR_WELL_CTL1: usize = 0x45400; // the firmware's requests
const PWR_WELL_CTL2: usize = 0x45404; // the driver's requests
const FUSE_STATUS: usize = 0x42000;
const AUD_PIN_BUF_CTL: usize = 0x48414;
const AUD_CHICKENBIT: usize = 0x65f10;
const CODEC_WAKE: u32 = 1 << 15;
const AUD_PIN_ELD_CP_VLD: usize = 0x650c0;
const AUD_CFG: usize = 0x65000;
const TRANS_DDI_FUNC_CTL: usize = 0x60400;
const TRANS_HTOTAL: usize = 0x60000;
const TRANS_VTOTAL: usize = 0x6000c;
/// Power well 2's index in the PWR_WELL_CTL registers (ICL onward).
const PW_2: u32 = 1;
/// Fuse power gate 2 (ICL_PW_CTL_IDX_TO_PG(1) = 2): bit 27 - 2.
const PG2_DIST: u32 = 1 << 25;

/// Whether sound over HDMI is allowed: only with `neo.hdmi=on` on the
/// boot line, while the graphics driver is not done (owner, 2026-12-27).
static ON: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Whether HDMI sound was turned on for this boot (`neo.hdmi=on`).
pub fn allowed() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Reads the boot line's choice; HDMI sound is off unless it says on.
pub fn choose(cmdline: &str) {
    ON.store(cmdline.split_whitespace().any(|w| w == "neo.hdmi=on"), Ordering::Relaxed);
}

/// Where the card's registers are mapped (0 until `wake` found a card).
static REGS: AtomicUsize = AtomicUsize::new(0);

fn rd(regs: usize, off: usize) -> u32 {
    // SAFETY: `regs` is the mapped BAR 0 of the graphics card (16 MiB),
    // and every offset used here is a display register inside it.
    unsafe { read_volatile((regs + off) as *const u32) }
}

fn wr(regs: usize, off: usize, v: u32) {
    // SAFETY: as in `rd`.
    unsafe { write_volatile((regs + off) as *mut u32, v) }
}

fn wait(us: u64, mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..us / 10 {
        if done() {
            return true;
        }
        crate::arch::delay_us(10);
    }
    done()
}

/// Whether Neo knows this card's display engine: Intel Arc B-series
/// (Battlemage), whose device ids start with 0xE2.
pub fn known_card(id: u32) -> bool {
    id & 0xFFFF == 0x8086 && id >> 24 == 0xE2
}

/// The HDMI pixel clocks the audio part knows (kHz) and their field value
/// in AUD_CFG bits 16 to 19, as Linux's hdmi_audio_clock table.
const CLOCKS: [(u32, u32); 14] = [
    (25_175, 0),
    (25_200, 1),
    (27_000, 2),
    (27_027, 3),
    (54_000, 4),
    (54_054, 5),
    (74_176, 6),
    (74_250, 7),
    (148_352, 8),
    (148_500, 9),
    (296_703, 10),
    (297_000, 11),
    (593_407, 12),
    (594_000, 13),
];

/// The AUD_CFG pixel clock field for a mode with these totals, guessing 60
/// frames a second (what the firmware lights); 25.2 MHz (the default) when
/// no clock in the table is within half a per cent.
pub fn clock_field(htotal: u32, vtotal: u32) -> (u32, u32) {
    let khz = (htotal as u64 * vtotal as u64 * 60 / 1000) as u32;
    let near = CLOCKS.iter().min_by_key(|(c, _)| c.abs_diff(khz)).copied().unwrap_or((25_200, 1));
    if near.0.abs_diff(khz) * 200 <= near.0 {
        (near.0, near.1)
    } else {
        (25_200, 1)
    }
}

/// What one transcoder (A to D) drives: 0 HDMI, 1 DVI, 2 DP, 3 DP MST.
fn mode_name(mode: u32) -> &'static str {
    match mode {
        0 => "HDMI",
        1 => "DVI (no sound)",
        2 => "DisplayPort",
        3 => "DisplayPort MST",
        _ => "other",
    }
}

/// The lines `wake` and `state` write.
static SAID: crate::sync::SpinLock<String> = crate::sync::SpinLock::new(String::new());

/// Before the HD Audio controllers are set up: powers the audio part of a
/// known Intel card's display engine and tells it which outputs are lit.
/// Returns the boot log's lines (empty when there is no such card).
pub fn wake(cmdline: &str) -> String {
    let mut out = String::new();
    choose(cmdline);
    let Some(f) = pci::find(|f| f.class >> 16 == 0x03 && known_card(f.id)) else {
        return out;
    };
    if !allowed() {
        let _ = writeln!(out, "HDMI sound: off for now, sound goes to line out (neo.hdmi=on tries HDMI).");
        *SAID.lock() = out.clone();
        return out;
    }
    let Some(bar) = f.mem_bar(0) else {
        let _ = writeln!(out, "HDMI sound: the graphics card shows no register block.");
        return out;
    };
    // BAR 0 is 16 MiB; the display registers are in its first 2 MiB.
    let bar = pci::Bar { addr: bar.addr, size: bar.size.min(2 << 20) };
    let regs = match pci::map(bar) {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(out, "HDMI sound: the card's registers could not be mapped: {}.", e);
            return out;
        }
    };
    f.enable(0x2);
    REGS.store(regs, Ordering::Relaxed);
    // 1: no display power saving while sound plays (DC5, DC6, DC3CO).
    let dc = rd(regs, DC_STATE_EN);
    if dc & (0x3 | 1 << 30) != 0 {
        wr(regs, DC_STATE_EN, dc & !(0x3 | 1 << 30));
    }
    // 2: power well 2, unless the firmware already has it on.
    let state = 1 << (PW_2 * 2);
    let mut well = rd(regs, PWR_WELL_CTL2) & state != 0;
    if !well {
        wr(regs, PWR_WELL_CTL2, rd(regs, PWR_WELL_CTL2) | 2 << (PW_2 * 2));
        well = wait(20_000, || rd(regs, PWR_WELL_CTL2) & state != 0);
        wait(1_000, || rd(regs, FUSE_STATUS) & PG2_DIST != 0);
    }
    if !well {
        let _ = writeln!(out, "HDMI sound: the card's power well 2 did not come on; HDMI stays quiet.");
        *SAID.lock() = out.clone();
        return out;
    }
    // 3 and 4: the pin buffer, then the codec wake signal (off, on).
    wr(regs, AUD_PIN_BUF_CTL, rd(regs, AUD_PIN_BUF_CTL) | 1 << 31);
    wr(regs, AUD_CHICKENBIT, rd(regs, AUD_CHICKENBIT) & !CODEC_WAKE);
    crate::arch::delay_us(1_000);
    wr(regs, AUD_CHICKENBIT, rd(regs, AUD_CHICKENBIT) | CODEC_WAKE);
    crate::arch::delay_us(1_000);
    // 5 and 6: each lit HDMI or DP output gets its clock and presence.
    let mut lit = 0;
    for t in 0..4usize {
        let ctl = rd(regs, TRANS_DDI_FUNC_CTL + 0x1000 * t);
        if ctl & 1 << 31 == 0 {
            continue;
        }
        let mode = ctl >> 24 & 0x7;
        let name = (b'A' + t as u8) as char;
        if mode == 0 {
            let h = (rd(regs, TRANS_HTOTAL + 0x1000 * t) >> 16 & 0xFFFF) + 1;
            let v = (rd(regs, TRANS_VTOTAL + 0x1000 * t) >> 16 & 0xFFFF) + 1;
            let (khz, field) = clock_field(h, v);
            let cfg = rd(regs, AUD_CFG + 0x100 * t) & !(1 << 29 | 1 << 28 | 0xF << 16);
            wr(regs, AUD_CFG + 0x100 * t, cfg | field << 16);
            let _ = writeln!(
                out,
                "HDMI sound: output {} is {} ({}x{} totals, pixel clock {}.{:03} MHz at 60 Hz).",
                name,
                mode_name(mode),
                h,
                v,
                khz / 1000,
                khz % 1000
            );
        } else {
            let _ = writeln!(out, "HDMI sound: output {} is {}.", name, mode_name(mode));
        }
        if mode == 0 || mode == 2 {
            let shift = 4 * t as u32;
            let eld = rd(regs, AUD_PIN_ELD_CP_VLD);
            wr(regs, AUD_PIN_ELD_CP_VLD, eld | 1 << (shift + 2));
            lit += 1;
        }
    }
    let _ = writeln!(
        out,
        "HDMI sound: card {:04x}:{:04x} audio part on (power well 2, codec wake), {} output(s) with sound.",
        f.id & 0xFFFF,
        f.id >> 16,
        lit
    );
    *SAID.lock() = out.clone();
    out
}

/// After the HD Audio controllers are set up: the codec wake signal goes
/// back to the card's own logic, as Linux does after the link reset.
pub fn settle() {
    let regs = REGS.load(Ordering::Relaxed);
    if regs != 0 {
        wr(regs, AUD_CHICKENBIT, rd(regs, AUD_CHICKENBIT) & !CODEC_WAKE);
    }
}

/// For SOUND: what `wake` did at start, and the registers as they are now.
pub fn state() -> String {
    let mut out = SAID.lock().clone();
    let regs = REGS.load(Ordering::Relaxed);
    if regs != 0 {
        let _ = writeln!(
            out,
            "HDMI sound registers: wells {:#010x}/{:#010x}, pin buffer {:#010x}, presence {:#010x}, DC {:#x}.",
            rd(regs, PWR_WELL_CTL1),
            rd(regs, PWR_WELL_CTL2),
            rd(regs, AUD_PIN_BUF_CTL),
            rd(regs, AUD_PIN_ELD_CP_VLD),
            rd(regs, DC_STATE_EN)
        );
    }
    out
}

/// The boot self-test: the card ids and the clock table, with no card.
pub fn self_test() -> bool {
    known_card(0xE20B_8086)
        && !known_card(0x56A0_8086)
        && !known_card(0xE20B_1002)
        && clock_field(2200, 1125) == (148_500, 9)
        && clock_field(1650, 750) == (74_250, 7)
        && clock_field(4400, 2250) == (594_000, 13)
        && clock_field(1000, 1000) == (25_200, 1)
}
