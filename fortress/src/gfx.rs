//! Neo RTG, the first steps (333 to 336, docs/GRAPHICS.md): the card
//! board, the modes and their fallbacks, the profiles' limits, and a look
//! at the Intel Xe display the firmware set up.
//!
//! - **The card board** (step 333) is one record of what the graphics card
//!   and the monitor can do: the card from the PCI bus, the mode the screen
//!   runs in now (the boot loader's, UEFI GOP or VBE), and the monitor's
//!   EDID when it can be read. Today that is QEMU's standard VGA, which
//!   shows the EDID in its register block; on a real card the EDID comes
//!   over the monitor cable (DDC), which needs the native driver.
//! - **Modes and fallbacks** (step 334): the monitor's modes from its EDID
//!   (detailed, standard and established timings) and the three that are
//!   always offered, 800 x 600, 1024 x 768 and 1920 x 1080. The boot
//!   loader is asked for 1920 x 1080 first and the others after it (GRUB's
//!   `gfxpayload`), so a monitor that refuses one still gets a picture.
//! - **The Xe display** (first slice of step 336): on an Intel Arc card the
//!   display engine's own registers are read, never written: which pipes
//!   run, their size and the plane's stride and tiling. The next part sets
//!   modes and flips pages there.
//!
//! The record's first line is for programs (`record key=value ...`); the
//! rest is for people (Neo DOS `GFX`). Inspired by: CyberGraphX (Amiga,
//! 1995), Picasso96 (Amiga, 1996), EDID (VESA, 1994), Linux DRM/KMS (2008).

use crate::pci;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// A mode: width, height, refresh (Hz, 0 when not known) and where it
/// came from.
#[derive(Clone, Copy, PartialEq)]
pub struct Mode {
    pub w: u32,
    pub h: u32,
    pub hz: u32,
    pub from: &'static str,
}

/// What the monitor says about itself (EDID 1.3 and 1.4).
#[derive(Default)]
pub struct Monitor {
    pub name: String,
    pub maker: [u8; 3],
    pub version: (u8, u8),
    /// The preferred (native) mode, from the first detailed timing.
    pub preferred: Option<(u32, u32, u32)>,
    /// The refresh range it takes, from its range limits (Hz).
    pub range: Option<(u32, u32)>,
    /// Bits per colour, from EDID 1.4's input byte (0: not said).
    pub bits: u32,
    /// An HDR static metadata block in its CTA-861 extension.
    pub hdr: bool,
    /// Its transfer functions (step 629): bit 0 SDR, 1 HDR gamma, 2 PQ
    /// (SMPTE ST 2084, HDR10), 3 HLG.
    pub hdr_eotf: u8,
    /// The brightest the monitor says it can show (nits), if it says.
    pub hdr_max_nits: u32,
    /// BT.2020 colours in its colorimetry block.
    pub bt2020: bool,
    pub modes: Vec<Mode>,
}

/// The modes always offered, whatever the monitor says (step 334).
pub const FALLBACKS: [(u32, u32); 3] = [(800, 600), (1024, 768), (1920, 1080)];

/// Reads the EDID: QEMU's standard VGA (1234:1111) keeps it at the start
/// of its register block (BAR 2).
fn read_edid() -> Option<[u8; 256]> {
    if let Some(e) = *CABLE_EDID.lock() {
        return Some(e);
    }
    let (f, bars) = pci::video_card()?;
    if f.id != 0x1111_1234 {
        return None;
    }
    let bar = bars[2]?;
    let regs = pci::map(bar).ok()?;
    let mut e = [0u8; 256];
    for (i, b) in e.iter_mut().enumerate() {
        // Mapped above, uncached; the EDID is plain bytes.
        *b = unsafe { core::ptr::read_volatile((regs + i) as *const u8) };
    }
    (e[..8] == [0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0]).then_some(e)
}

/// The EDID read over the cable by `GFX EDID` (step 336, part 2), kept
/// for `GFX` and `GFX MODES` after that.
static CABLE_EDID: crate::sync::SpinLock<Option<[u8; 256]>> = crate::sync::SpinLock::new(None);

fn edid_ok(e: &[u8]) -> bool {
    e.len() >= 128
        && e[..8] == [0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0]
        && e[..128].iter().fold(0u8, |a, &b| a.wrapping_add(b)) == 0
}

/// The Intel Arc card's registers (BAR 0) and whether it is Battlemage.
fn xe_regs() -> Option<(usize, bool)> {
    let (f, bars) = pci::video_card()?;
    let device = f.id >> 16;
    if f.id & 0xFFFF != 0x8086 || !(device >> 8 == 0x56 || device >> 8 == 0xE2) {
        return None;
    }
    let bar = bars[0]?;
    if bar.size < 0x200000 {
        return None;
    }
    Some((pci::map(bar).ok()?, device >> 8 == 0xE2))
}

/// GMBUS (the display's I2C engine, for HDMI and DVI): reads 128 bytes
/// at `offset` of the monitor's EEPROM (I2C address 0x50) on `pin`.
fn gmbus_read(regs: usize, pin: u32, offset: u8, out: &mut [u8]) -> bool {
    const GMBUS0: usize = 0xC5100;
    const GMBUS1: usize = 0xC5104;
    const GMBUS2: usize = 0xC5108;
    const GMBUS3: usize = 0xC510C;
    let rd = |o: usize| unsafe { core::ptr::read_volatile((regs + o) as *const u32) };
    let wr = |o: usize, v: u32| unsafe { core::ptr::write_volatile((regs + o) as *mut u32, v) };
    let wait = |bit: u32| {
        for _ in 0..5000 {
            let s = rd(GMBUS2);
            if s & 1 << 10 != 0 {
                return false; // no answer (slave ack timeout)
            }
            if s & bit != 0 {
                return true;
            }
            crate::arch::delay_us(10);
        }
        false
    };
    if rd(GMBUS2) == 0xFFFF_FFFF {
        return false;
    }
    // Clear a stuck transfer, pick the pin at 100 kHz.
    wr(GMBUS1, 1 << 31);
    wr(GMBUS1, 0);
    wr(GMBUS0, pin);
    let len = out.len() as u32;
    // Indexed read: index `offset`, `len` bytes, from 0x50, then wait.
    wr(GMBUS1, 1 << 30 | 1 << 25 | 2 << 25 | len << 16 | (offset as u32) << 8 | 0x50 << 1 | 1);
    let mut got = 0;
    let mut ok = true;
    while got < out.len() {
        if !wait(1 << 11) {
            ok = false;
            break;
        }
        let v = rd(GMBUS3);
        for k in 0..4 {
            if got < out.len() {
                out[got] = (v >> (8 * k)) as u8;
                got += 1;
            }
        }
    }
    if ok {
        ok = wait(1 << 14);
    }
    // Stop, let go of the pin.
    wr(GMBUS1, 1 << 30 | 4 << 25);
    for _ in 0..1000 {
        if rd(GMBUS2) & 1 << 9 == 0 {
            break;
        }
        crate::arch::delay_us(10);
    }
    wr(GMBUS1, 1 << 31);
    wr(GMBUS1, 0);
    wr(GMBUS0, 0);
    ok
}

/// One DisplayPort AUX transaction on the channel whose control register
/// is at `ctl`: sends `msg`, returns the reply bytes.
fn aux(regs: usize, ctl: usize, msg: &[u8], battlemage: bool) -> Option<Vec<u8>> {
    let rd = |o: usize| unsafe { core::ptr::read_volatile((regs + o) as *const u32) };
    let wr = |o: usize, v: u32| unsafe { core::ptr::write_volatile((regs + o) as *mut u32, v) };
    if rd(ctl) == 0xFFFF_FFFF || rd(ctl) & 1 << 31 != 0 {
        return None;
    }
    for (i, chunk) in msg.chunks(4).enumerate() {
        let mut v = 0u32;
        for (k, &b) in chunk.iter().enumerate() {
            v |= (b as u32) << (24 - 8 * k);
        }
        wr(ctl + 4 + 4 * i, v);
    }
    // Busy, done, errors cleared, the longest timeout, size, 32-pulse sync.
    let mut v = 1 << 31 | 1 << 30 | 1 << 28 | 1 << 25 | 3 << 26 | (msg.len() as u32) << 20 | 31 << 5 | 31;
    if battlemage {
        v |= 1 << 19; // ask for the AUX power (Xe LPD+)
    }
    wr(ctl, v);
    let mut s = 0;
    for _ in 0..1000 {
        s = rd(ctl);
        if s & 1 << 31 == 0 {
            break;
        }
        crate::arch::delay_us(10);
    }
    if s & (1 << 31 | 1 << 28 | 1 << 25) != 0 {
        return None;
    }
    let n = ((s >> 20) & 0x1F) as usize;
    let mut out = Vec::new();
    for i in 0..n {
        let w = rd(ctl + 4 + 4 * (i / 4));
        out.push((w >> (24 - 8 * (i % 4))) as u8);
    }
    Some(out)
}

/// The EDID over DisplayPort: I2C over AUX, 16 bytes at a time.
fn aux_edid(regs: usize, ctl: usize, battlemage: bool) -> Option<[u8; 256]> {
    // I2C write with "middle of transaction": offset 0 to address 0x50.
    let r = aux(regs, ctl, &[0x40, 0, 0x50, 0, 0], battlemage)?;
    if r.first().is_none_or(|b| b & 0xF0 != 0) {
        return None;
    }
    let mut e = [0u8; 256];
    let mut at = 0;
    while at < 256 {
        let mut tries = 0;
        let r = loop {
            let r = aux(regs, ctl, &[0x50, 0, 0x50, 15], battlemage)?;
            // Reply 0x20: defer, ask again.
            if r.first() == Some(&0) && r.len() == 17 {
                break r;
            }
            tries += 1;
            if tries > 7 {
                return None;
            }
            crate::arch::delay_us(500);
        };
        e[at..at + 16].copy_from_slice(&r[1..17]);
        at += 16;
        if at == 128 && e[126] == 0 {
            break;
        }
    }
    // End the I2C transaction.
    let _ = aux(regs, ctl, &[0x10, 0, 0x50], battlemage);
    edid_ok(&e).then_some(e)
}

/// `GFX EDID` (step 336, part 2): the monitor's EDID over the cable of an
/// Intel Arc card, through GMBUS (HDMI, DVI) or DP AUX (DisplayPort).
/// Only the I2C and AUX engines are used; the display's modes, planes
/// and pipes are not touched.
pub fn edid_over_cable() -> String {
    let mut t = String::new();
    let Some((regs, battlemage)) = xe_regs() else {
        let _ =
            writeln!(t, "GFX EDID reads over the cable of an Intel Arc card; this PC has none (or it is not set up).");
        return t;
    };
    let mut found: Option<([u8; 256], String)> = None;
    for pin in [1u32, 2, 3, 4, 9, 10, 11, 12] {
        let mut e = [0u8; 256];
        if gmbus_read(regs, pin, 0, &mut e[..128]) && edid_ok(&e) {
            if e[126] > 0 {
                let mut ext = [0u8; 128];
                if gmbus_read(regs, pin, 128, &mut ext) {
                    e[128..].copy_from_slice(&ext);
                }
            }
            found = Some((e, alloc::format!("GMBUS pin {} (HDMI or DVI)", pin)));
            break;
        }
    }
    if found.is_none() {
        let channels: &[(usize, &str)] = if battlemage {
            &[
                (0x64010, "A"),
                (0x64110, "B"),
                (0x16F210, "USB-C 1"),
                (0x16F410, "USB-C 2"),
                (0x16F610, "USB-C 3"),
                (0x16F810, "USB-C 4"),
            ]
        } else {
            &[
                (0x64010, "A"),
                (0x64110, "B"),
                (0x64210, "C"),
                (0x64310, "USB-C 1"),
                (0x64410, "USB-C 2"),
                (0x64510, "USB-C 3"),
                (0x64610, "USB-C 4"),
            ]
        };
        for &(ctl, name) in channels {
            if let Some(e) = aux_edid(regs, ctl, battlemage) {
                found = Some((e, alloc::format!("DisplayPort AUX {}", name)));
                break;
            }
        }
    }
    match found {
        Some((e, how)) => {
            *CABLE_EDID.lock() = Some(e);
            let m = parse_edid(&e);
            let name = if m.name.is_empty() { "no name" } else { m.name.as_str() };
            let _ = writeln!(t, "EDID read over {}: monitor {}, EDID {}.{}.", how, name, m.version.0, m.version.1);
            let _ =
                writeln!(t, "GFX and GFX MODES now use it; GFX PROFILE sees its refresh rates, colour depth and HDR.");
        }
        None => {
            let _ = writeln!(
                t,
                "GFX EDID: no monitor answered on GMBUS pins 1-4 and 9-12 or on the DisplayPort AUX channels. Please send a photo of this screen."
            );
        }
    }
    t
}

/// The monitor's description from an EDID block (and its extension).
pub fn parse_edid(e: &[u8; 256]) -> Monitor {
    let mut m = Monitor { version: (e[18], e[19]), ..Default::default() };
    let id = u16::from_be_bytes([e[8], e[9]]);
    m.maker = [b'@' + (id >> 10 & 31) as u8, b'@' + (id >> 5 & 31) as u8, b'@' + (id & 31) as u8];
    if e[20] & 0x80 != 0 && e[19] >= 4 {
        m.bits = match e[20] >> 4 & 7 {
            1 => 6,
            2 => 8,
            3 => 10,
            4 => 12,
            5 => 14,
            6 => 16,
            _ => 0,
        };
    }
    // Detailed timings and descriptors, four of 18 bytes from byte 54.
    for k in 0..4 {
        let d = &e[54 + 18 * k..72 + 18 * k];
        let clock = u16::from_le_bytes([d[0], d[1]]) as u32 * 10_000;
        if clock != 0 {
            let hact = d[2] as u32 | (d[4] as u32 >> 4) << 8;
            let hbl = d[3] as u32 | (d[4] as u32 & 0xF) << 8;
            let vact = d[5] as u32 | (d[7] as u32 >> 4) << 8;
            let vbl = d[6] as u32 | (d[7] as u32 & 0xF) << 8;
            let total = (hact + hbl) * (vact + vbl);
            let hz = if total == 0 { 0 } else { (clock + total / 2) / total };
            if m.preferred.is_none() {
                m.preferred = Some((hact, vact, hz));
            }
            m.modes.push(Mode { w: hact, h: vact, hz, from: "monitor, detailed" });
            continue;
        }
        match d[3] {
            0xFC => {
                let text = &d[5..18];
                let end = text.iter().position(|&b| b == b'\n').unwrap_or(text.len());
                m.name = String::from_utf8_lossy(&text[..end]).trim().into();
            }
            0xFD => m.range = Some((d[5] as u32, d[6] as u32)),
            _ => {}
        }
    }
    // Standard timings, eight of two bytes from byte 38.
    for k in 0..8 {
        let (a, b) = (e[38 + 2 * k], e[39 + 2 * k]);
        if a == 1 && b == 1 || a == 0 {
            continue;
        }
        let w = (a as u32 + 31) * 8;
        let h = match b >> 6 {
            0 if m.version.1 >= 3 => w * 10 / 16,
            0 => w,
            1 => w * 3 / 4,
            2 => w * 4 / 5,
            _ => w * 9 / 16,
        };
        m.modes.push(Mode { w, h, hz: (b & 0x3F) as u32 + 60, from: "monitor, standard" });
    }
    // Established timings (bytes 35 and 36), the ones still in use.
    const EST: [(usize, u8, u32, u32, u32); 5] = [
        (35, 0x20, 640, 480, 60),
        (35, 0x01, 800, 600, 60),
        (36, 0x08, 1024, 768, 60),
        (36, 0x02, 1024, 768, 75),
        (36, 0x01, 1280, 1024, 75),
    ];
    for (byte, bit, w, h, hz) in EST {
        if e[byte] & bit != 0 {
            m.modes.push(Mode { w, h, hz, from: "monitor, established" });
        }
    }
    // A CTA-861 extension (tag 2): an HDR static metadata data block is
    // an extended tag (7) with code 6.
    if e[126] > 0 && e[128] == 2 {
        let x = &e[128..256];
        let end = (x[2] as usize).clamp(4, 127);
        let mut at = 4;
        while at < end {
            let (tag, len) = (x[at] >> 5, (x[at] & 31) as usize);
            if tag == 7 && len >= 1 && x[at + 1] == 6 {
                m.hdr = true;
                if len >= 2 {
                    m.hdr_eotf = x[at + 2] & 0x3F;
                }
                if len >= 4 && x[at + 4] != 0 {
                    m.hdr_max_nits = luminance(x[at + 4]);
                }
            }
            // Colorimetry (extended tag 5): BT.2020 YCC or RGB.
            if tag == 7 && len >= 2 && x[at + 1] == 5 {
                m.bt2020 = x[at + 2] & 0xE0 != 0;
            }
            at += len + 1;
        }
    }
    m.modes.sort_by(|a, b| (b.w * b.h, b.hz).cmp(&(a.w * a.h, a.hz)));
    m.modes.dedup_by(|a, b| a.w == b.w && a.h == b.h && a.hz == b.hz);
    m
}

/// Step 629's self-test: a made-up EDID with a CTA-861 extension that
/// has an HDR static metadata block (PQ and HLG, coded 115 = 603 nits)
/// and a colorimetry block with BT.2020.
pub fn hdr_self_test() -> (bool, String) {
    let mut e = [0u8; 256];
    e[18] = 1;
    e[19] = 4;
    e[126] = 1;
    e[128] = 2;
    e[129] = 3;
    let blocks = [0xE6, 6, 0x0D, 0x01, 115, 90, 0, 0xE3, 5, 0xC0, 0];
    e[132..132 + blocks.len()].copy_from_slice(&blocks);
    e[130] = (4 + blocks.len()) as u8;
    let m = parse_edid(&e);
    let ok = m.hdr && m.hdr_eotf == 0x0D && m.hdr_max_nits == 603 && m.bt2020 && luminance(0) == 50;
    (
        ok,
        alloc::format!(
            "PQ {}, HLG {}, {} nits, BT.2020 {}",
            m.hdr_eotf & 4 != 0,
            m.hdr_eotf & 8 != 0,
            m.hdr_max_nits,
            m.bt2020
        ),
    )
}

/// CTA-861.3 coded luminance: 50 x 2^(cv/32) nits (step 629).
fn luminance(cv: u8) -> u32 {
    const FRAC: [u32; 32] = [
        1000, 1022, 1044, 1067, 1091, 1114, 1139, 1164, 1189, 1215, 1242, 1269, 1297, 1325, 1354, 1384, 1414, 1445,
        1477, 1509, 1542, 1576, 1610, 1646, 1682, 1719, 1756, 1795, 1834, 1874, 1915, 1957,
    ];
    50 * (1u32 << (cv / 32)) * FRAC[(cv % 32) as usize] / 1000
}

/// What the Intel Xe display engine shows (step 336, read only): for each
/// running pipe its size, the first plane's stride in bytes and tiling.
fn xe_pipes() -> Option<Vec<(char, u32, u32, u32, &'static str)>> {
    let (f, bars) = pci::video_card()?;
    let device = f.id >> 16;
    // Arc Alchemist (0x56xx) and Battlemage (0xE2xx).
    if f.id & 0xFFFF != 0x8086 || !(device >> 8 == 0x56 || device >> 8 == 0xE2) {
        return None;
    }
    let bar = bars[0]?;
    if bar.size < 0x80000 {
        return None;
    }
    let regs = pci::map(bar).ok()?;
    let rd = |off: usize| unsafe { core::ptr::read_volatile((regs + off) as *const u32) };
    let mut out = Vec::new();
    for (k, name) in ['A', 'B', 'C', 'D'].into_iter().enumerate() {
        let ctl = rd(0x70180 + 0x1000 * k);
        if ctl == 0xFFFF_FFFF || ctl & 1 << 31 == 0 {
            continue;
        }
        let size = rd(0x6001C + 0x1000 * k);
        let (w, h) = ((size >> 16 & 0x1FFF) + 1, (size & 0x1FFF) + 1);
        // The stride is in 64-byte units for linear planes.
        let stride = (rd(0x70188 + 0x1000 * k) & 0x7FF) * 64;
        let tiling = match ctl >> 10 & 7 {
            0 => "linear",
            1 => "X-tiled",
            4 => "Y-tiled",
            5 => "Yf-tiled",
            _ => "tiled",
        };
        out.push((name, w, h, stride, tiling));
    }
    Some(out)
}

/// The GPU class (0 to 3, docs/EYE-CANDY.md) the card would have with its
/// native driver, and the class used now (0: the processor draws every
/// pixel into the boot loader's framebuffer).
fn classes(id: u32, aperture: u64) -> (u32, u32) {
    let vendor = id & 0xFFFF;
    let device = id >> 16;
    let could = match vendor {
        0x8086 if device >> 8 == 0x56 || device >> 8 == 0xE2 => 3,
        0x10DE | 0x1002 if aperture >= 256 << 20 => 3,
        0x8086 | 0x10DE | 0x1002 => 2,
        0x1234 | 0x1AF4 | 0x15AD => 0,
        _ => 1,
    };
    (could, 0)
}

/// The card board (kernel call 28, `which` 15): the record line, then
/// the lines Neo DOS's `GFX` shows. With `modes`, the mode list (`GFX
/// MODES`, step 334) instead of the card's lines.
pub fn board(modes: bool) -> String {
    let mut t = String::new();
    let (w, h, pitch) = crate::display::mode();
    let fb = crate::pvh::boot_framebuffer();
    let bpp = fb.map_or(32, |f| f.bpp as u32);
    let source = if fb.is_some() { "boot loader (UEFI GOP or VBE)" } else { "Bochs display registers (QEMU)" };
    let card = pci::video_card();
    let id = card.map_or(0, |(f, _)| f.id);
    let aperture = card.map_or(0, |(_, bars)| bars.iter().flatten().map(|b| b.size).max().unwrap_or(0));
    let edid = read_edid();
    let mon = edid.as_ref().map(parse_edid);
    let xe = xe_pipes();
    let (could, now) = classes(id, aperture);
    let hz = mon.as_ref().and_then(|m| m.preferred).map_or(0, |p| p.2);
    let max_hz = mon.as_ref().and_then(|m| m.range).map_or(hz, |r| r.1 as u32);
    let bits = mon.as_ref().map_or(0, |m| m.bits);
    let _ = writeln!(
        t,
        "record id={:04x}:{:04x} w={} h={} bpp={} pitch={} aperture={} edid={} hz={} maxhz={} bits={} hdr={} native=0 xe={} class={} classnow={}",
        id & 0xFFFF,
        id >> 16,
        w,
        h,
        bpp,
        pitch,
        aperture,
        mon.is_some() as u8,
        hz,
        max_hz,
        bits,
        mon.as_ref().is_some_and(|m| m.hdr) as u8,
        xe.as_ref().map_or(0, |p| p.len()),
        could,
        now
    );
    if modes {
        let _ = writeln!(t, "Modes (step 334), the one in use marked *:");
        let mut list: Vec<Mode> = mon.as_ref().map(|m| m.modes.clone()).unwrap_or_default();
        for (fw, fh) in FALLBACKS {
            if !list.iter().any(|m| m.w == fw && m.h == fh) {
                list.push(Mode { w: fw, h: fh, hz: 0, from: "fallback, always offered" });
            }
        }
        list.sort_by(|a, b| (b.w * b.h, b.hz).cmp(&(a.w * a.h, a.hz)));
        for m in list {
            let on = m.w as u64 == w && m.h as u64 == h;
            let hz = if m.hz == 0 { String::from("   ") } else { alloc::format!("{:>3}", m.hz) };
            let _ = writeln!(t, "{} {:>4} x {:<4} {} Hz  {}", if on { '*' } else { ' ' }, m.w, m.h, hz, m.from);
        }
        if mon.is_none() {
            let _ = writeln!(
                t,
                "The monitor's own modes come with its EDID (the native driver reads it over DDC, step 336)."
            );
        }
        let _ = writeln!(
            t,
            "At start the boot loader is asked for 1920x1080, then 1024x768, 800x600, then what the card has."
        );
        return t;
    }
    match card {
        Some((f, _)) => {
            let name = pci::device_name(id & 0xFFFF, id >> 16).unwrap_or("graphics card");
            let _ = writeln!(
                t,
                "Card: {:04x}:{:04x} {} at {:02x}:{:02x}.{}, {} MiB the processor can reach.",
                id & 0xFFFF,
                id >> 16,
                name,
                f.bus,
                f.dev,
                f.func,
                aperture >> 20
            );
        }
        None => {
            let _ = writeln!(t, "Card: none on the PCI bus (the screen is the firmware's).");
        }
    }
    let _ = writeln!(t, "Screen: {} x {}, {} bits a pixel, {} bytes a line, set by the {}.", w, h, bpp, pitch, source);
    match &mon {
        Some(m) => {
            let name = if m.name.is_empty() { "no name" } else { m.name.as_str() };
            let maker = core::str::from_utf8(&m.maker).unwrap_or("?");
            let _ = write!(t, "Monitor: {} ({}), EDID {}.{}", name, maker, m.version.0, m.version.1);
            if let Some((pw, ph, phz)) = m.preferred {
                let _ = write!(t, ", native {} x {} at {} Hz", pw, ph, phz);
            }
            if let Some((lo, hi)) = m.range {
                let _ = write!(t, ", refresh {} to {} Hz", lo, hi);
            }
            if m.bits != 0 {
                let _ = write!(t, ", {} bits a colour", m.bits);
            }
            let _ = writeln!(t, "{}.", if m.hdr { ", HDR" } else { "" });
            if m.hdr {
                // Step 629: what kind of HDR, how bright, which colours.
                let mut kinds = String::new();
                for (bit, name) in [(4u8, "PQ (HDR10)"), (8, "HLG"), (2, "HDR gamma")] {
                    if m.hdr_eotf & bit != 0 {
                        if !kinds.is_empty() {
                            kinds.push_str(", ");
                        }
                        kinds.push_str(name);
                    }
                }
                let _ = write!(t, "HDR: {}", if kinds.is_empty() { "said, no transfer named" } else { kinds.as_str() });
                if m.hdr_max_nits > 0 {
                    let _ = write!(t, ", up to {} nits", m.hdr_max_nits);
                }
                let _ = writeln!(
                    t,
                    "{}; GFX PROFILE HDR turns it on once the card's own driver runs (step 629).",
                    if m.bt2020 { ", BT.2020 colours" } else { "" }
                );
            }
        }
        None => {
            let _ = writeln!(t, "Monitor: EDID not read yet (GFX EDID reads it over the cable of an Intel Arc card).");
        }
    }
    match &xe {
        Some(pipes) if pipes.is_empty() => {
            let _ = writeln!(t, "Xe display: no pipe running that the registers show.");
        }
        Some(pipes) => {
            for (name, pw, ph, stride, tiling) in pipes {
                let _ = writeln!(
                    t,
                    "Xe display: pipe {} runs {} x {}, plane 1 {} bytes a line, {} (read only).",
                    name, pw, ph, stride, tiling
                );
            }
        }
        None => {}
    }
    let _ = writeln!(
        t,
        "GPU class: {} with its own driver, {} now (the processor draws; Neo RTG's native driver is next).",
        could, now
    );
    t
}

/// A mode's timing: active, blanking start (front porch end), sync and
/// total, for both directions, and the pixel clock in kHz.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Timing {
    pub w: u32,
    pub h: u32,
    pub h_sync: (u32, u32),
    pub h_total: u32,
    pub v_sync: (u32, u32),
    pub v_total: u32,
    pub khz: u32,
}

impl Timing {
    /// The refresh in hundredths of a hertz.
    pub fn centi_hz(&self) -> u32 {
        let pixels = self.h_total as u64 * self.v_total as u64;
        if pixels == 0 {
            return 0;
        }
        (self.khz as u64 * 100_000 / pixels) as u32
    }
}

/// VESA CVT reduced blanking, version 2 (CVT 1.2, 2013): the timing a
/// modern monitor takes for `w` x `h` at `hz`. Fixed blanking of 80
/// pixels across, a vertical blank of at least 460 microseconds, the
/// clock rounded to 1 kHz (CVT v2's 0.001 MHz step).
pub fn cvt_rb2(w: u32, h: u32, hz: u32) -> Timing {
    const H_BLANK: u32 = 80;
    const H_FRONT: u32 = 8;
    const H_SYNC: u32 = 32;
    const V_FRONT_MIN: u32 = 1;
    const V_SYNC: u32 = 8;
    const V_BACK_MIN: u32 = 6;
    const MIN_VBI_US: u64 = 460;
    let h_total = w + H_BLANK;
    // The line period in nanoseconds from the frame time less the blank.
    let frame_ns = 1_000_000_000u64 / hz.max(1) as u64;
    let line_ns = (frame_ns - MIN_VBI_US * 1000) / h as u64;
    let vbi_lines = (MIN_VBI_US * 1000).div_ceil(line_ns.max(1)) as u32;
    let v_blank = vbi_lines.max(V_FRONT_MIN + V_SYNC + V_BACK_MIN);
    let v_total = h + v_blank;
    let khz = (h_total as u64 * v_total as u64 * hz as u64 / 1000) as u32;
    Timing {
        w,
        h,
        h_sync: (w + H_FRONT, w + H_FRONT + H_SYNC),
        h_total,
        v_sync: (h + V_FRONT_MIN, h + V_FRONT_MIN + V_SYNC),
        v_total,
        khz,
    }
}

/// A detailed timing descriptor of the EDID (18 bytes at `d`).
fn dtd(d: &[u8]) -> Option<Timing> {
    let khz = u16::from_le_bytes([d[0], d[1]]) as u32 * 10;
    if khz == 0 {
        return None;
    }
    let ha = d[2] as u32 | (d[4] as u32 >> 4) << 8;
    let hb = d[3] as u32 | (d[4] as u32 & 15) << 8;
    let va = d[5] as u32 | (d[7] as u32 >> 4) << 8;
    let vb = d[6] as u32 | (d[7] as u32 & 15) << 8;
    let hfp = d[8] as u32 | (d[11] as u32 >> 6) << 8;
    let hsw = d[9] as u32 | (d[11] as u32 >> 4 & 3) << 8;
    let vfp = (d[10] as u32 >> 4) | (d[11] as u32 >> 2 & 3) << 4;
    let vsw = (d[10] as u32 & 15) | (d[11] as u32 & 3) << 4;
    Some(Timing {
        w: ha,
        h: va,
        h_sync: (ha + hfp, ha + hfp + hsw),
        h_total: ha + hb,
        v_sync: (va + vfp, va + vfp + vsw),
        v_total: va + vb,
        khz,
    })
}

/// The monitor's detailed timings for `w` x `h`, from the base block and
/// a CTA-861 extension, the fastest first.
fn edid_timings(e: &[u8; 256], w: u32, h: u32) -> Vec<Timing> {
    let mut out = Vec::new();
    for k in 0..4 {
        let at = 54 + 18 * k;
        if let Some(t) = dtd(&e[at..at + 18]) {
            out.push(t);
        }
    }
    if e[126] > 0 && e[128] == 0x02 {
        let start = e[130] as usize;
        let mut at = 128 + start;
        while start >= 4 && at + 18 <= 255 {
            if let Some(t) = dtd(&e[at..at + 18]) {
                out.push(t);
            }
            at += 18;
        }
    }
    out.retain(|t| t.w == w && t.h == h);
    out.sort_by_key(|t| core::cmp::Reverse(t.centi_hz()));
    out
}

/// What the Xe display's pipe `k` runs: its transcoder's timing (the
/// clock comes from the measured refresh, as the PLL is not read yet) and
/// the frames counted in about a quarter of a second, read only.
fn xe_timing(regs: usize, k: usize) -> Option<(Timing, u32)> {
    let rd = |off: usize| unsafe { core::ptr::read_volatile((regs + off) as *const u32) };
    let ctl = rd(0x70008 + 0x1000 * k); // PIPECONF / TRANSCONF
    if ctl == 0xFFFF_FFFF || ctl & 1 << 31 == 0 {
        return None;
    }
    let pair = |off: usize| {
        let v = rd(off + 0x1000 * k);
        ((v & 0xFFFF) + 1, (v >> 16 & 0xFFFF) + 1)
    };
    let (w, h_total) = pair(0x60000);
    let (hs0, hs1) = pair(0x60008);
    let (h, v_total) = pair(0x6000C);
    let (vs0, vs1) = pair(0x60014);
    // The refresh, measured: the pipe's frame counter over ~250 ms.
    let f0 = rd(0x70040 + 0x1000 * k);
    let t0 = crate::iostat::now();
    let mut t1 = t0;
    while t1.saturating_sub(t0) < 250_000 && t0 != 0 {
        #[cfg(target_arch = "x86_64")]
        crate::arch::delay_us(1000);
        t1 = crate::iostat::now();
    }
    let frames = rd(0x70040 + 0x1000 * k).wrapping_sub(f0);
    let centi = if t1 > t0 { (frames as u64 * 100_000_000 / (t1 - t0)) as u32 } else { 0 };
    let khz = (h_total as u64 * v_total as u64 * centi as u64 / 100_000) as u32;
    Some((Timing { w, h, h_sync: (hs0, hs1), h_total, v_sync: (vs0, vs1), v_total, khz }, centi))
}

/// GFX MODE (steps 333 to 336): the mode the screen runs now, measured on
/// an Intel Arc card, and the plan for 1920 x 1080 at the monitor's
/// fastest refresh (the owner's WRX80 monitor), with the timing Neo RTG
/// would program. Writing the mode (the transcoder, the pipe, the plane
/// and the display PHY's clock) is the next part, after the WRX80 shows
/// these numbers are right.
pub fn mode_text() -> String {
    let mut t = String::new();
    let (w, h, _) = crate::display::mode();
    const WANT: (u32, u32) = (1920, 1080);
    let edid = read_edid();
    let mon = edid.as_ref().map(parse_edid);
    let _ = writeln!(t, "Mode now: {} x {} (Neo RTG, steps 333 to 336).", w, h);
    let xe = xe_regs();
    let mut now_khz = 0;
    if let Some((regs, _)) = xe {
        let mut any = false;
        for (k, name) in ['A', 'B', 'C', 'D'].into_iter().enumerate() {
            if let Some((tm, centi)) = xe_timing(regs, k) {
                any = true;
                now_khz = tm.khz;
                let _ = writeln!(
                    t,
                    "Xe pipe {}: {} x {}, total {} x {}, sync {}-{} / {}-{}, measured {}.{:02} Hz, about {}.{:03} MHz.",
                    name,
                    tm.w,
                    tm.h,
                    tm.h_total,
                    tm.v_total,
                    tm.h_sync.0,
                    tm.h_sync.1,
                    tm.v_sync.0,
                    tm.v_sync.1,
                    centi / 100,
                    centi % 100,
                    tm.khz / 1000,
                    tm.khz % 1000
                );
            }
        }
        if !any {
            let _ = writeln!(t, "Xe display: no pipe running that the registers show.");
        }
    } else {
        let _ = writeln!(t, "No Intel Arc display here: the mode is the boot loader's (or QEMU's), and stays.");
    }
    // The target: 1920 x 1080 at the fastest refresh the monitor names.
    let from_edid = edid.as_ref().map(|e| edid_timings(e, WANT.0, WANT.1)).unwrap_or_default();
    let best_hz = mon
        .as_ref()
        .map(|m| m.modes.iter().filter(|x| x.w == WANT.0 && x.h == WANT.1).map(|x| x.hz).max().unwrap_or(0))
        .unwrap_or(0);
    let plan = match from_edid.first() {
        Some(tm) if tm.centi_hz() / 100 >= best_hz => (*tm, "the monitor's own timing (EDID)"),
        _ => (cvt_rb2(WANT.0, WANT.1, if best_hz > 0 { best_hz } else { 60 }), "VESA CVT-RB v2"),
    };
    let (tm, from) = plan;
    let c = tm.centi_hz();
    let _ = writeln!(
        t,
        "Target: {} x {} at {}.{:02} Hz: total {} x {}, {}.{:03} MHz, from {}.",
        tm.w,
        tm.h,
        c / 100,
        c % 100,
        tm.h_total,
        tm.v_total,
        tm.khz / 1000,
        tm.khz % 1000,
        from
    );
    if mon.is_none() {
        let _ =
            writeln!(t, "The monitor's EDID is not read yet: GFX EDID reads it over the cable, then GFX MODE again.");
    }
    let same_size = w as u32 == WANT.0 && h as u32 == WANT.1;
    let same_clock = now_khz != 0 && now_khz.abs_diff(tm.khz) * 100 < tm.khz;
    let verdict = match (xe.is_some(), same_size, same_clock) {
        (true, true, true) => "The Arc already runs the target: Neo RTG keeps it (nothing to change).",
        (true, true, false) => "Same size, other refresh: Neo RTG keeps 1920 x 1080 now; the faster refresh needs the display PHY's clock (next part).",
        (true, false, _) => "Another size: the boot loader is asked for 1920 x 1080 first; Neo RTG's own mode setting is the next part.",
        (false, true, _) => "1920 x 1080 already (the boot loader's).",
        (false, false, _) => "The boot loader gave another size; GRUB asks for 1920 x 1080 first at the next start.",
    };
    let _ = writeln!(t, "{}", verdict);
    t
}
