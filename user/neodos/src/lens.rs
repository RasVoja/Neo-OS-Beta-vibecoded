//! The way to a webcam (step 738): its sizes, start and stop, and the
//! newest picture as pixels. Snaps, `CAMERA TEST` and later programs use
//! it; the kernel stops the camera three seconds after the last picture
//! was asked for.

use crate::KEYBOARD;
use neo_rt::{hardware, HW_CAMERA};

/// A size the camera offers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    pub n: usize,
    pub w: usize,
    pub h: usize,
    pub mjpeg: bool,
    pub fps: u32,
}

/// The newest picture: what it is and how many bytes of the room it took.
#[derive(Clone, Copy)]
pub struct Shot {
    pub seq: u32,
    pub w: usize,
    pub h: usize,
    pub mjpeg: bool,
    pub len: usize,
}

fn ask<'a>(words: &str, buf: &'a mut [u8]) -> &'a str {
    let n = words.len().min(buf.len() - 1);
    buf[..n].copy_from_slice(&words.as_bytes()[..n]);
    buf[n] = 0;
    let got = hardware(KEYBOARD, HW_CAMERA, buf).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..got]).unwrap_or("")
}

/// Calls `each` for every line of the kernel's list: a camera's name, or
/// one of its sizes.
pub fn list(mut each: impl FnMut(Result<Mode, &str>)) {
    let mut buf = [0u8; 4096];
    for l in ask("list", &mut buf).lines() {
        if let Some(name) = l.strip_prefix("camera ") {
            each(Err(name));
            continue;
        }
        let mut w = l.split_whitespace();
        let mode = (|| {
            let n = w.next()?.parse().ok()?;
            let (x, y) = w.next()?.split_once('x')?;
            let mjpeg = w.next()? == "mjpeg";
            Some(Mode { n, w: x.parse().ok()?, h: y.parse().ok()?, mjpeg, fps: w.next()?.parse().ok()? })
        })();
        if let Some(m) = mode {
            each(Ok(m));
        }
    }
}

/// The size nearest to `w` x `h` that comes at 10 or more a second (MJPEG
/// before YUY2 of the same size), of the first camera.
pub fn best(w: usize, h: usize) -> Option<Mode> {
    let mut found: Option<Mode> = None;
    let far = |m: &Mode| (m.w.abs_diff(w) + m.h.abs_diff(h)) * 4 + (m.fps < 10) as usize * 100_000 + !m.mjpeg as usize;
    let mut cams = 0;
    list(|l| match l {
        Err(_) => cams += 1,
        Ok(m) if cams == 1 && found.is_none_or(|f| far(&m) < far(&f)) => found = Some(m),
        _ => {}
    });
    found
}

/// Starts the camera; the kernel's words when it cannot.
pub fn start(m: Mode, buf: &mut [u8; 160]) -> Result<(), &str> {
    let mut t = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("start {}", m.n));
    let said = ask(t.as_str(), buf);
    if said.starts_with("ok") {
        Ok(())
    } else {
        Err(said.strip_prefix("error ").unwrap_or(said))
    }
}

pub fn stop() {
    ask("stop", &mut [0u8; 160]);
}

/// The newest picture into `room`, when there is one that was not taken
/// yet. Err: the camera stopped (pulled out).
pub fn take(room: &mut [u8]) -> Result<Option<Shot>, ()> {
    let mut buf = [0u8; 160];
    let said = ask("take", &mut buf);
    if said == "off" {
        return Err(());
    }
    let mut w = said.split_whitespace();
    let shot = (|| {
        Some(Shot {
            seq: w.next()?.parse().ok()?,
            w: w.next()?.parse().ok()?,
            h: w.next()?.parse().ok()?,
            mjpeg: w.next()? == "mjpeg",
            len: w.next()?.parse().ok()?,
        })
    })();
    let Some(s) = shot.filter(|s| s.len <= room.len()) else { return Ok(None) };
    let mut at = 0;
    while at < s.len {
        let mut t = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("read {}\0", at));
        // The room is at least as long as the words, or the picture ends.
        let mut last = [0u8; 160];
        let end = (at + 65_536).min(s.len);
        let to = if end - at < 160 { &mut last[..] } else { &mut room[at..end] };
        to[..t.as_str().len()].copy_from_slice(t.as_str().as_bytes());
        let n = hardware(KEYBOARD, HW_CAMERA, to).unwrap_or(0);
        if n == 0 {
            return Ok(None);
        }
        if end - at < 160 {
            room[at..end].copy_from_slice(&last[..end - at]);
        }
        at += n;
    }
    Ok(Some(s))
}

/// The picture's pixels, 0xRRGGBB, into `px` (w x h); false when it is
/// damaged.
pub fn pixels(s: &Shot, raw: &[u8], px: &mut [u32], band: &mut [u32]) -> bool {
    if px.len() < s.w * s.h {
        return false;
    }
    if s.mjpeg {
        return neo_jpeg::decode(&raw[..s.len], band, |y, n, b| {
            px[y * s.w..(y + n) * s.w].copy_from_slice(&b[..n * s.w]);
        })
        .is_ok_and(|i| (i.width, i.height) == (s.w, s.h));
    }
    for (o, y) in px[..s.w * s.h].chunks_exact_mut(2).zip(raw[..s.len].chunks_exact(4)) {
        let (cb, cr) = (y[1] as i32 - 128, y[3] as i32 - 128);
        for (o, l) in o.iter_mut().zip([y[0], y[2]]) {
            let l = (l as i32 - 16) * 298;
            let c = |v: i32| ((l + v + 128) >> 8).clamp(0, 255) as u32;
            *o = c(409 * cr) << 16 | c(-100 * cb - 208 * cr) << 8 | c(516 * cb);
        }
    }
    true
}
