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

/// One picture of the whole screen (all of it, not only the desk), as QOI.
fn picture() -> Option<Vec<u8>> {
    let fb = display::view(display::find()?);
    let (w, h, pitch) = display::mode();
    Some(qoi(w as u32, h as u32, |x, y| {
        // Inside the screen's memory, which `view` mapped whole.
        unsafe { ((fb + y as u64 * pitch + 4 * x as u64) as *const u32).read_volatile() }
    }))
}

fn store(to: u64, name: &str, data: &[u8]) -> Result<(), &'static str> {
    if to == TO_DISK {
        diskfs::write_file(name, data)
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

/// The recorder thread: a picture every 1/fps second, by the timer.
fn recorder() {
    let plan = PLAN.load(Ordering::Relaxed);
    let (fps, seconds, to) = (plan & 0xFF, plan >> 8 & 0xFFFF, plan >> 24 & 1);
    let take = (TAKE.load(Ordering::Relaxed) - 1) % 99 + 1;
    let frames = (fps * seconds).min(MAX_FRAMES);
    let hz = crate::arch::HZ as u64;
    let start = sched::TICKS.load(Ordering::Relaxed);
    STARTED.store(start, Ordering::Relaxed);
    LAST.store(start, Ordering::Relaxed);
    for frame in 1..=frames {
        if STOP.load(Ordering::Relaxed) {
            break;
        }
        let Some(data) = picture() else {
            ENDED.store(2, Ordering::Relaxed);
            break;
        };
        let name = frame_name(take, frame);
        if store(to, core::str::from_utf8(&name).unwrap_or("t/rec.qoi"), &data).is_err() {
            ENDED.store(1, Ordering::Relaxed);
            break;
        }
        FRAMES.store(frame, Ordering::Relaxed);
        LAST.store(sched::TICKS.load(Ordering::Relaxed), Ordering::Relaxed);
        // The next picture is due at start + frame/fps seconds; a slow one
        // is not caught up, the take is simply a little shorter in frames.
        let due = start + frame * hz / fps;
        let now = sched::TICKS.load(Ordering::Relaxed);
        if due > now {
            sched::sleep(due - now);
        }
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
    if let (Some(fb), Some(pic)) = (display::find(), picture()) {
        let fb = display::view(fb);
        let (sw, sh, pitch) = display::mode();
        let same = unqoi(&pic).is_some_and(|(bw, bh, px)| {
            bw as u64 == sw
                && bh as u64 == sh
                && (0..sh).step_by(7).all(|y| {
                    (0..sw).step_by(5).all(|x| {
                        let p = unsafe { ((fb + y * pitch + 4 * x) as *const u32).read_volatile() } & 0xFF_FFFF;
                        px[(y * sw + x) as usize] == p
                    })
                })
        });
        ok &= same;
        screen = alloc::format!(
            "the {}x{} screen in {} KiB{}",
            sw,
            sh,
            pic.len() / 1024,
            if same { "" } else { ", NOT the same" }
        );
    }
    (ok, alloc::format!("{} bytes for 97x13, back the same: {}; {}", data.len(), ok, screen))
}
