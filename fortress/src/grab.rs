//! Screen grab and the screen recorder (steps 520 to 522).
//!
//! `GRAB` in Neo DOS takes one picture of the whole screen; `RECORD` takes
//! a picture a few times a second, in a kernel thread, while you work on
//! the desk. Every picture is a QOI file (the "Quite OK Image" format,
//! 2021: lossless, simple, and fast enough to write in the kernel), in
//! `TEMP:` (`RAM:t/`) or, with `DH0`, on the disk (`DH0:t/`). Names:
//! `t/grab-NNN.qoi` and `t/rec-NN-FFFF.qoi` (take, frame). A computer with
//! ffmpeg turns the frames into an MP4 (`scripts/rec-to-video.sh`).
//!
//! Only the console's program (Neo DOS) may ask: the screen can show
//! private things, so a program needs the console handle, as for
//! `hardware`. Lock will ask the user later (docs/SCREEN-RECORDER.md).
//!
//! Inspired by: the QOI format (Dominic Szablewski, 2021), Grabbit
//! (Amiga, 1987) and the screen recording in Steam Deck and macOS
//! (Shift-Cmd-5, 2018).

use crate::{diskfs, display, memvol, sched};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Where a picture goes: `TEMP:` in memory, or the disk.
pub const TO_TEMP: u64 = 0;
pub const TO_DISK: u64 = 1;
/// `USB0:t/`, the first USB stick (step 527).
pub const TO_USB: u64 = 2;

/// Most frames in one take, and the frame rates a take may have.
pub const MAX_FRAMES: u64 = 1800;
pub const MAX_FPS: u64 = 10;
pub const MAX_SECONDS: u64 = 600;

static RUNNING: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static FRAMES: AtomicU64 = AtomicU64::new(0);
static TAKE: AtomicU64 = AtomicU64::new(0);
static GRABS: AtomicU64 = AtomicU64::new(0);
/// fps | seconds << 8 | where << 24 for the running take.
static PLAN: AtomicU64 = AtomicU64::new(0);
/// Timer ticks when the take started and when its last picture was taken.
static STARTED: AtomicU64 = AtomicU64::new(0);
static LAST: AtomicU64 = AtomicU64::new(0);
/// Why the last take ended: 0 done or stopped, 1 the volume was full, 2 no screen.
static ENDED: AtomicU64 = AtomicU64::new(0);

/// Encodes `w` x `h` pixels (0xRRGGBB from `px(x, y)`) as a QOI picture.
pub fn qoi(w: u32, h: u32, mut px: impl FnMut(u32, u32) -> u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(64 * 1024);
    out.extend_from_slice(b"qoif");
    out.extend_from_slice(&w.to_be_bytes());
    out.extend_from_slice(&h.to_be_bytes());
    out.extend_from_slice(&[3, 0]);
    let mut index = [0u32; 64];
    let mut prev: u32 = 0;
    let mut run: u8 = 0;
    for y in 0..h {
        for x in 0..w {
            let p = px(x, y) & 0xFF_FFFF;
            if p == prev {
                run += 1;
                if run == 62 {
                    out.push(0xC0 | (run - 1));
                    run = 0;
                }
                continue;
            }
            if run > 0 {
                out.push(0xC0 | (run - 1));
                run = 0;
            }
            let (r, g, b) = ((p >> 16) as u8, (p >> 8) as u8, p as u8);
            let hash = (r as usize * 3 + g as usize * 5 + b as usize * 7 + 255 * 11) % 64;
            if index[hash] == p | 0xFF00_0000 {
                out.push(hash as u8);
            } else {
                index[hash] = p | 0xFF00_0000;
                let (pr, pg, pb) = ((prev >> 16) as u8, (prev >> 8) as u8, prev as u8);
                let dr = r.wrapping_sub(pr) as i8;
                let dg = g.wrapping_sub(pg) as i8;
                let db = b.wrapping_sub(pb) as i8;
                let (dr_dg, db_dg) = (dr.wrapping_sub(dg), db.wrapping_sub(dg));
                if (-2..=1).contains(&dr) && (-2..=1).contains(&dg) && (-2..=1).contains(&db) {
                    out.push(0x40 | ((dr + 2) as u8) << 4 | ((dg + 2) as u8) << 2 | (db + 2) as u8);
                } else if (-32..=31).contains(&dg) && (-8..=7).contains(&dr_dg) && (-8..=7).contains(&db_dg) {
                    out.push(0x80 | (dg + 32) as u8);
                    out.push(((dr_dg + 8) as u8) << 4 | (db_dg + 8) as u8);
                } else {
                    out.extend_from_slice(&[0xFE, r, g, b]);
                }
            }
            prev = p;
        }
    }
    if run > 0 {
        out.push(0xC0 | (run - 1));
    }
    out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
    out
}

/// Decodes a QOI picture made by `qoi` (3 channels): width, height, pixels.
/// Used by the self-test, to check every pixel came back.
#[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
pub fn unqoi(data: &[u8]) -> Option<(u32, u32, Vec<u32>)> {
    if data.len() < 22 || &data[..4] != b"qoif" {
        return None;
    }
    let w = u32::from_be_bytes(data[4..8].try_into().ok()?);
    let h = u32::from_be_bytes(data[8..12].try_into().ok()?);
    let n = (w as usize).checked_mul(h as usize)?;
    let mut px = Vec::with_capacity(n);
    let mut index = [0u32; 64];
    let (mut r, mut g, mut b) = (0u8, 0u8, 0u8);
    let mut at = 14;
    let end = data.len() - 8;
    while px.len() < n && at < end {
        let op = data[at];
        at += 1;
        let mut run = 1;
        match op {
            0xFE => {
                (r, g, b) = (data[at], data[at + 1], data[at + 2]);
                at += 3;
            }
            _ if op >> 6 == 0 => {
                let p = index[op as usize];
                (r, g, b) = ((p >> 16) as u8, (p >> 8) as u8, p as u8);
            }
            _ if op >> 6 == 1 => {
                r = r.wrapping_add((op >> 4 & 3).wrapping_sub(2));
                g = g.wrapping_add((op >> 2 & 3).wrapping_sub(2));
                b = b.wrapping_add((op & 3).wrapping_sub(2));
            }
            _ if op >> 6 == 2 => {
                let dg = (op & 0x3F).wrapping_sub(32);
                let next = data[at];
                at += 1;
                g = g.wrapping_add(dg);
                r = r.wrapping_add(dg.wrapping_add(next >> 4).wrapping_sub(8));
                b = b.wrapping_add(dg.wrapping_add(next & 0xF).wrapping_sub(8));
            }
            _ => run = (op & 0x3F) as usize + 1,
        }
        let p = (r as u32) << 16 | (g as u32) << 8 | b as u32;
        index[(r as usize * 3 + g as usize * 5 + b as usize * 7 + 255 * 11) % 64] = p;
        for _ in 0..run.min(n - px.len()) {
            px.push(p);
        }
    }
    (px.len() == n).then_some((w, h, px))
}

/// Where pictures are read from: an address, width, height and bytes
/// from one line to the next.
struct Source {
    at: u64,
    w: u64,
    h: u64,
    pitch: u64,
    /// The display service's back buffer (true), or the framebuffer.
    back: bool,
}

/// The display service's back buffer when it runs (plain RAM: fast), or
/// else the whole framebuffer. Reading video memory back is slow on real
/// cards: on the test PC (3 December 2026) one 1920 x 1080 picture took
/// about a second, so `RECORD 10 10` gave 10 pictures instead of 100.
fn source() -> Option<Source> {
    if let Some((at, w, h)) = display::back() {
        return Some(Source { at, w, h, pitch: w * 4, back: true });
    }
    let fb = display::view(display::find()?);
    let (w, h, pitch) = display::mode();
    Some(Source { at: fb, w, h, pitch, back: false })
}

impl Source {
    fn pixel(&self, x: u32, y: u32) -> u32 {
        // Inside the buffer, which is mapped whole.
        unsafe { ((self.at + y as u64 * self.pitch + 4 * x as u64) as *const u32).read_volatile() & 0xFF_FFFF }
    }
}

/// The arrow laid on pictures from the back buffer (the display service
/// draws its arrow only on the screen): 0 outside, 1 its black edge, 2
/// its white inside. The tip is at (0, 0).
fn arrow(dx: i64, dy: i64) -> u8 {
    if !(0..17).contains(&dy) || dx < 0 {
        return 0;
    }
    let edge = dy * 2 / 3;
    if dx > edge {
        0
    } else if dx == 0 || dx == edge || dy == 16 {
        1
    } else {
        2
    }
}

/// One picture of the screen as QOI: the desk with the pointer's arrow
/// (from the back buffer), or the whole framebuffer.
fn picture() -> Option<Vec<u8>> {
    let src = source()?;
    let (px, py, _) = if src.back { crate::pointer::position() } else { (-100, -100, 0) };
    Some(qoi(src.w as u32, src.h as u32, |x, y| match arrow(x as i64 - px, y as i64 - py) {
        1 => 0x000000,
        2 => 0xFFFFFF,
        _ => src.pixel(x, y),
    }))
}

fn store(to: u64, name: &str, data: &[u8]) -> Result<(), &'static str> {
    if to == TO_DISK {
        diskfs::write_file(name, data)
    } else if to == TO_USB {
        crate::mounts::write_file(0, name, data)
    } else {
        memvol::write_file(memvol::RAM, name, data)
    }
}

/// `t/grab-NNN.qoi`, `t/rec-NN-FFFF.qoi`.
fn number(out: &mut Vec<u8>, n: u64, digits: u32) {
    for d in (0..digits).rev() {
        out.push(b'0' + (n / 10u64.pow(d) % 10) as u8);
    }
}

fn grab_name(n: u64) -> Vec<u8> {
    let mut s = Vec::from(&b"t/grab-"[..]);
    number(&mut s, n, 3);
    s.extend_from_slice(b".qoi");
    s
}

fn frame_name(take: u64, frame: u64) -> Vec<u8> {
    let mut s = Vec::from(&b"t/rec-"[..]);
    number(&mut s, take, 2);
    s.push(b'-');
    number(&mut s, frame, 4);
    s.extend_from_slice(b".qoi");
    s
}

/// One picture as a 24-bit BMP (Windows, phones and every PC open it).
fn bmp_picture() -> Option<Vec<u8>> {
    let src = source()?;
    let (w, h) = (src.w as u32, src.h as u32);
    let row = (w * 3).div_ceil(4) * 4;
    let size = 54 + row * h;
    let mut out = Vec::with_capacity(size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(row * h).to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    let (px, py, _) = if src.back { crate::pointer::position() } else { (-100, -100, 0) };
    for y in (0..h).rev() {
        for x in 0..w {
            let c = match arrow(x as i64 - px, y as i64 - py) {
                1 => 0x000000,
                2 => 0xFFFFFF,
                _ => src.pixel(x, y),
            };
            out.extend_from_slice(&[c as u8, (c >> 8) as u8, (c >> 16) as u8]);
        }
        out.resize(out.len() + (row - w * 3) as usize, 0);
    }
    Some(out)
}

/// Where Win+Shift+P and GRAB go when no place is named: 0 TEMP:, 1 DH0:,
/// 2 USB0:, 3 the first that can be written of USB0:, DH0:, TEMP:
/// (`GRAB TO`, kept in ENVARC:grabto).
pub static DEFAULT_TO: AtomicU64 = AtomicU64::new(3);

fn usb_ok() -> bool {
    matches!(crate::mounts::status(0), Ok((true, _)))
}

/// The place for a picture taken with no place named.
pub fn auto_place() -> u64 {
    match DEFAULT_TO.load(Ordering::Relaxed) {
        TO_USB if usb_ok() => TO_USB,
        TO_DISK if crate::virtio_blk::writable() => TO_DISK,
        TO_TEMP => TO_TEMP,
        _ if usb_ok() => TO_USB,
        _ if crate::virtio_blk::writable() => TO_DISK,
        _ => TO_TEMP,
    }
}

/// Takes one picture as `t/grab-NNN.bmp`; returns NNN.
pub fn grab_bmp(to: u64) -> Result<u64, &'static str> {
    let data = bmp_picture().ok_or("no screen")?;
    let n = GRABS.fetch_add(1, Ordering::Relaxed) % 1000 + 1;
    let mut name = grab_name(n);
    let len = name.len();
    name[len - 3..].copy_from_slice(b"bmp");
    store(to, core::str::from_utf8(&name).unwrap_or("t/grab.bmp"), &data)?;
    Ok(n)
}

/// Win+Shift+P (a picture, BMP) and Win+Shift+R (a 60 s take, or its end):
/// the desk keys of the screen recorder, run in their own thread so the
/// keyboard never waits. The desk's Dijana says where it went.
pub fn key(record: bool) {
    KEY_RECORD.store(record, Ordering::Relaxed);
    sched::spawn("grab key", key_job);
}

static KEY_RECORD: AtomicBool = AtomicBool::new(false);
/// Taken from the desk's menu: wait for the menu to close first, so it is
/// not in the picture (the owner, 24 December 2026).
static KEY_WAIT: AtomicBool = AtomicBool::new(false);

/// Neo menu › Screen picture › Take a picture now / Record video: the
/// same as Win+Shift+P or Win+Shift+R, a quarter second later.
pub fn from_menu(record: bool) {
    KEY_WAIT.store(true, Ordering::Relaxed);
    key(record);
}

/// What the desk is told (code 0x1B): bits 0-1 the place, 2-3 what
/// (0 picture, 1 take started, 2 take ended, 3 failed), 8.. the number.
pub const GRAB_CODE: u64 = 0x1B;

fn key_job() {
    if KEY_WAIT.swap(false, Ordering::Relaxed) {
        sched::sleep(25);
    }
    let to = auto_place();
    let (what, n) = if KEY_RECORD.load(Ordering::Relaxed) {
        if RUNNING.load(Ordering::Relaxed) {
            (2, stop())
        } else {
            match start(5, 60, to) {
                Ok(t) => (1, t),
                Err(_) => (3, 0),
            }
        }
    } else {
        match grab_bmp(to) {
            Ok(n) => (0, n),
            Err(_) => (3, 0),
        }
    };
    crate::kprintln!(
        "Screen grab key: {} ({}, number {}).",
        ["picture", "take started", "take ended", "failed"][what as usize],
        ["TEMP:", "DH0:t/", "USB0:t/"][to as usize % 3],
        n
    );
    crate::input::desk_message(GRAB_CODE, to | what << 2 | n << 8);
}

/// Takes one picture into `t/grab-NNN.qoi`; returns NNN.
pub fn grab(to: u64) -> Result<u64, &'static str> {
    let data = picture().ok_or("no screen")?;
    let n = GRABS.fetch_add(1, Ordering::Relaxed) % 1000 + 1;
    let name = grab_name(n);
    store(to, core::str::from_utf8(&name).unwrap_or("t/grab.qoi"), &data)?;
    Ok(n)
}

/// Starts a take of `seconds` at `fps` pictures a second in its own
/// thread; returns the take's number.
pub fn start(fps: u64, seconds: u64, to: u64) -> Result<u64, &'static str> {
    if display::find().is_none() {
        return Err("no screen");
    }
    if RUNNING.swap(true, Ordering::AcqRel) {
        return Err("busy");
    }
    let fps = fps.clamp(1, MAX_FPS);
    let seconds = seconds.clamp(1, MAX_SECONDS);
    let take = TAKE.fetch_add(1, Ordering::Relaxed) % 99 + 1;
    STOP.store(false, Ordering::Relaxed);
    FRAMES.store(0, Ordering::Relaxed);
    ENDED.store(0, Ordering::Relaxed);
    PLAN.store(fps | seconds << 8 | to << 24, Ordering::Relaxed);
    sched::spawn("recorder", recorder);
    Ok(take)
}

/// Asks the take to end after the picture it is on; returns the frames so far.
pub fn stop() -> u64 {
    STOP.store(true, Ordering::Relaxed);
    FRAMES.load(Ordering::Relaxed)
}

/// frames | take << 32 | fps << 40 | why it ended << 48 | running << 63.
pub fn status() -> u64 {
    let plan = PLAN.load(Ordering::Relaxed);
    FRAMES.load(Ordering::Relaxed)
        | (TAKE.load(Ordering::Relaxed).max(1) - 1) % 99 + 1 << 32
        | (plan & 0xFF) << 40
        | ENDED.load(Ordering::Relaxed) << 48
        | (RUNNING.load(Ordering::Relaxed) as u64) << 63
}

/// Milliseconds from the take's start to its last picture, so RECORD can
/// say how many pictures a second the computer really took.
pub fn elapsed() -> u64 {
    let (a, b) = (STARTED.load(Ordering::Relaxed), LAST.load(Ordering::Relaxed));
    b.saturating_sub(a) * 1000 / crate::arch::HZ as u64
}

/// The recorder thread: a picture every 1/fps second, by the timer, for
/// `seconds` of time. A computer slower than `fps` skips the pictures it
/// is late for, so the take still lasts as long as asked (it used to take
/// fps x seconds pictures however long that took).
fn recorder() {
    let plan = PLAN.load(Ordering::Relaxed);
    let (fps, seconds, to) = (plan & 0xFF, plan >> 8 & 0xFFFF, plan >> 24 & 3);
    let take = (TAKE.load(Ordering::Relaxed) - 1) % 99 + 1;
    let hz = crate::arch::HZ as u64;
    let start = sched::TICKS.load(Ordering::Relaxed);
    let end = start + seconds * hz;
    STARTED.store(start, Ordering::Relaxed);
    LAST.store(start, Ordering::Relaxed);
    let mut frame = 0;
    // The picture due now: the n-th is due at start + n/fps seconds.
    let mut slot = 0;
    while frame < MAX_FRAMES && !STOP.load(Ordering::Relaxed) {
        let Some(data) = picture() else {
            ENDED.store(2, Ordering::Relaxed);
            break;
        };
        frame += 1;
        let name = frame_name(take, frame);
        if store(to, core::str::from_utf8(&name).unwrap_or("t/rec.qoi"), &data).is_err() {
            ENDED.store(1, Ordering::Relaxed);
            break;
        }
        FRAMES.store(frame, Ordering::Relaxed);
        let now = sched::TICKS.load(Ordering::Relaxed);
        LAST.store(now, Ordering::Relaxed);
        // The next slot that is still ahead; slots a slow picture used up
        // are skipped.
        slot += 1;
        while start + slot * hz / fps <= now && slot < fps * seconds {
            slot += 1;
        }
        let due = start + slot * hz / fps;
        if slot >= fps * seconds || due >= end {
            break;
        }
        sched::sleep(due - now);
    }
    RUNNING.store(false, Ordering::Release);
}

/// Self-test: a picture with every kind of QOI step comes back the same,
/// and a picture of the real screen (when there is one) decodes to it.
#[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
pub fn self_test() -> (bool, alloc::string::String) {
    let pattern = |x: u32, y: u32| match (x + y * 7) % 5 {
        0 => 0x102030,
        1 => 0x112131,
        2 => (x * 37 % 256) << 16 | (y * 91 % 256) << 8 | (x ^ y) % 256,
        _ => 0xF4EFE6,
    };
    let (w, h) = (97, 13);
    let data = qoi(w, h, pattern);
    let back = unqoi(&data);
    let mut ok = back.as_ref().is_some_and(|(bw, bh, px)| {
        *bw == w && *bh == h && (0..h).all(|y| (0..w).all(|x| px[(y * w + x) as usize] == pattern(x, y)))
    });
    let mut screen = alloc::string::String::from("no screen");
    if let (Some(src), Some(pic)) = (source(), picture()) {
        let (sw, sh) = (src.w, src.h);
        let (px, py, _) = if src.back { crate::pointer::position() } else { (-100, -100, 0) };
        let same = unqoi(&pic).is_some_and(|(bw, bh, px_)| {
            bw as u64 == sw
                && bh as u64 == sh
                && (0..sh as u32).step_by(7).all(|y| {
                    (0..sw as u32).step_by(5).all(|x| {
                        arrow(x as i64 - px, y as i64 - py) != 0
                            || px_[(y as u64 * sw + x as u64) as usize] == src.pixel(x, y)
                    })
                })
        });
        ok &= same;
        screen = alloc::format!(
            "the {}x{} {} in {} KiB{}",
            sw,
            sh,
            if src.back { "desk (back buffer)" } else { "screen" },
            pic.len() / 1024,
            if same { "" } else { ", NOT the same" }
        );
    }
    (ok, alloc::format!("{} bytes for 97x13, back the same: {}; {}", data.len(), ok, screen))
}
