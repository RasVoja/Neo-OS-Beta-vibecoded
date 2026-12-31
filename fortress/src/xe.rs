//! `GFX FLIP` (step 1260, first part): a try of picture flips on an Intel
//! Arc card, about five seconds, that puts everything back by itself.
//!
//! The checks, the second picture and the flips are in `neo-xe`; here are
//! the card's registers, its memory and what is drawn: the desk with a
//! white bar that runs across it. First two seconds the bar is drawn in the
//! picture that is on the screen (it may tear, as all drawing does today),
//! then three seconds in the hidden one, shown by a flip.
//!
//! The answer is for Neo DOS, a record a line:
//!   card <words why not>
//!   refused <words>
//!   screen <pipe> <w> <h> <stride> <surf> <vram>
//!   direct <bars> <frames> <us>
//!   flips <n> <frames> <us> <longest wait, us>
//!   stuck <n>
//!   back yes|no
//!   buffers <pointer from> <to> <plane from> <to>

use alloc::string::String;
use core::fmt::Write;
use neo_xe::{Card, Pair, Screen};

/// The card: its registers and the table 8 MiB into them.
struct Regs(usize);

impl Card for Regs {
    fn rd(&self, off: usize) -> u32 {
        // SAFETY: BAR 0 of an Arc card is 16 MiB, mapped whole (checked in
        // `test`); every place used is below 8 MiB.
        unsafe { core::ptr::read_volatile((self.0 + off) as *const u32) }
    }
    fn wr(&mut self, off: usize, v: u32) {
        // The picture's last dots leave the processor before the card is told.
        unsafe {
            core::arch::asm!("sfence", options(nostack, preserves_flags));
            core::ptr::write_volatile((self.0 + off) as *mut u32, v)
        }
    }
    fn entry(&self, k: usize) -> u64 {
        // SAFETY: the table's 1 M entries fill the second 8 MiB.
        unsafe { core::ptr::read_volatile((self.0 + neo_xe::TABLE + 8 * (k & 0xF_FFFF)) as *const u64) }
    }
    fn set_entry(&mut self, k: usize, v: u64) {
        unsafe { core::ptr::write_volatile((self.0 + neo_xe::TABLE + 8 * (k & 0xF_FFFF)) as *mut u64, v) }
    }
    fn now(&self) -> u64 {
        crate::iostat::now()
    }
    fn pause(&mut self) {
        crate::arch::delay_us(20);
    }
}

/// Mapped once, however many times the try is made: (place, mapped at).
static MAPPED: crate::sync::SpinLock<[(u64, u64); 3]> = crate::sync::SpinLock::new([(0, 0); 3]);

fn mapped(k: usize, addr: u64, size: u64, picture: bool) -> Option<u64> {
    let mut m = MAPPED.lock();
    if m[k].1 == 0 || m[k].0 != addr {
        // Pictures are written in bursts, registers one by one.
        let at = if picture {
            crate::arch::paging::map_device_wc(addr, size)
        } else {
            crate::arch::paging::map_device(addr, size)
        };
        m[k] = (addr, at.ok()?);
    }
    Some(m[k].1)
}

/// The bar's width in dots.
const BAR: u64 = 64;

/// Draws in the picture mapped at `to`: the desk's columns `from` to
/// `from + BAR` again, then the bar at `x`.
fn bar(to: u64, desk: (u64, u64, u64), from: Option<u64>, x: Option<u64>) {
    let (back, w, h) = desk;
    let (mw, mh, pitch) = crate::display::mode();
    let (ox, oy) = ((mw - w) / 2, (mh - h) / 2);
    for y in 0..h {
        let row = to + (oy + y) * pitch + 4 * ox;
        // SAFETY: inside the picture (`desk` is not larger than the mode)
        // and the desk's own buffer.
        unsafe {
            if let Some(f) = from {
                for k in (f..(f + BAR).min(w)).step_by(2) {
                    let two = ((back + 4 * (y * w + k)) as *const u64).read_volatile();
                    ((row + 4 * k) as *mut u64).write_volatile(two);
                }
            }
            if let Some(x) = x {
                for k in (x..(x + BAR).min(w)).step_by(2) {
                    ((row + 4 * k) as *mut u64).write_volatile(0x00FF_FFFF_00FF_FFFF);
                }
            }
        }
    }
}

pub fn test() -> String {
    let mut t = String::new();
    let Some((f, bars)) = crate::pci::video_card() else {
        t.push_str("card none\n");
        return t;
    };
    let (Some(regs), Some(memory)) = (bars[0], bars[2]) else {
        t.push_str("card other\n");
        return t;
    };
    let fb = crate::display::find().unwrap_or(0);
    // Battlemage: what the owner's PC has, and what this was written for.
    if f.id & 0xFFFF != 0x8086 || f.id >> 24 != 0xE2 || regs.size < 16 << 20 {
        t.push_str("card other\n");
        return t;
    }
    if fb < memory.addr || fb >= memory.addr + memory.size {
        t.push_str("refused the screen is not in the card's memory\n");
        return t;
    }
    let (Some(desk), Some(at)) = (crate::display::back(), mapped(0, regs.addr, 16 << 20, false)) else {
        t.push_str("refused no desk on the screen\n");
        return t;
    };
    let mut card = Regs(at as usize);
    let (_, _, pitch) = crate::display::mode();
    let found = Screen::read(&card, fb - memory.addr, pitch as u32).and_then(|s| Ok((s, s.room(&card, memory.size)?)));
    let (screen, room) = match found {
        Ok(x) => x,
        Err(e) => {
            let _ = writeln!(t, "refused {} ({:?})", e.text(), e);
            return t;
        }
    };
    let _ = writeln!(
        t,
        "screen {} {} {} {} {:#x} {:#x}",
        (b'A' + screen.pipe as u8) as char,
        screen.w,
        screen.h,
        screen.stride,
        screen.surf,
        screen.vram
    );
    let [cur, plane] = neo_xe::buffers(&card, screen.pipe);
    let _ = writeln!(t, "buffers {} {} {} {}", cur.0, cur.1, plane.0, plane.1);
    let len = screen.pages as u64 * 4096;
    let maps = (mapped(1, fb, len, true), mapped(2, memory.addr + room.vram, len, true));
    let (Some(first), Some(second)) = maps else {
        t.push_str("refused the two pictures could not be mapped\n");
        return t;
    };
    // Two seconds in the picture on the screen.
    let places = desk.1 - BAR;
    let place = |k: u64| (k * 12 % places) & !1;
    let (from, frames) = (card.now(), screen.frames(&card));
    let mut n = 0;
    let mut was = None;
    while card.now() - from < 2_000_000 {
        // One bar a frame, whenever: as the desk draws today.
        let frame = screen.frames(&card);
        bar(first, desk, was, Some(place(n)));
        was = Some(place(n));
        n += 1;
        while screen.frames(&card) == frame && card.now() - from < 2_000_000 {
            card.pause();
        }
    }
    bar(first, desk, was, None);
    let shown = screen.frames(&card).wrapping_sub(frames);
    let _ = writeln!(t, "direct {} {} {}", n, shown, card.now() - from);
    // The hidden picture begins as the desk is.
    let (mw, mh, _) = crate::display::mode();
    let (ox, oy) = ((mw - desk.1) / 2, (mh - desk.2) / 2);
    for k in 0..len / 8 {
        unsafe { ((second + 8 * k) as *mut u64).write_volatile(0) };
    }
    for y in 0..desk.2 {
        let row = second + (oy + y) * pitch + 4 * ox;
        for k in (0..desk.1 & !1).step_by(2) {
            // SAFETY: as in `bar`.
            unsafe {
                let two = ((desk.0 + 4 * (y * desk.1 + k)) as *const u64).read_volatile();
                ((row + 4 * k) as *mut u64).write_volatile(two);
            }
        }
    }
    let mut kept = alloc::vec![0u64; screen.pages];
    let mut pair = match Pair::open(&mut card, screen, room, &mut kept) {
        Ok(p) => p,
        Err(e) => {
            let _ = writeln!(t, "refused {} ({:?})", e.text(), e);
            return t;
        }
    };
    // Said before the card is written, so a photo shows how far it got.
    crate::kprintln!("GFX FLIP: the second picture is at {:#x}, flips start now.", room.surf);
    let (from, frames) = (card.now(), screen.frames(&card));
    let mut on = [None, None];
    let (mut n, mut longest, mut stuck) = (0u64, 0, false);
    while card.now() - from < 3_000_000 {
        let hidden = !pair.second as usize;
        bar([first, second][hidden], desk, on[hidden], Some(place(n)));
        on[hidden] = Some(place(n));
        match pair.flip(&mut card) {
            Ok(us) => longest = longest.max(us),
            Err(_) => {
                stuck = true;
                break;
            }
        }
        n += 1;
    }
    let (took, shown) = (card.now() - from, screen.frames(&card).wrapping_sub(frames));
    bar(first, desk, on[0], None);
    let back = pair.close(&mut card).is_ok();
    let _ = writeln!(t, "{} {} {} {} {}", if stuck { "stuck" } else { "flips" }, n, shown, took, longest);
    let _ = writeln!(t, "back {}", if back { "yes" } else { "no" });
    crate::kprintln!("GFX FLIP: {} flips in {} frames, back: {}.", n, shown, back);
    t
}
