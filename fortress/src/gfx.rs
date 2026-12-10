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
    pub modes: Vec<Mode>,
}

/// The modes always offered, whatever the monitor says (step 334).
pub const FALLBACKS: [(u32, u32); 3] = [(800, 600), (1024, 768), (1920, 1080)];

/// Reads the EDID: QEMU's standard VGA (1234:1111) keeps it at the start
/// of its register block (BAR 2).
fn read_edid() -> Option<[u8; 256]> {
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
            }
            at += len + 1;
        }
    }
    m.modes.sort_by(|a, b| (b.w * b.h, b.hz).cmp(&(a.w * a.h, a.hz)));
    m.modes.dedup_by(|a, b| a.w == b.w && a.h == b.h && a.hz == b.hz);
    m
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
        }
        None => {
            let _ = writeln!(t, "Monitor: EDID not read yet (over the cable it needs the native driver, step 336).");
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
