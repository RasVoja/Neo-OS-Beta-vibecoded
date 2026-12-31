//! Pictures on Quill's page (step 1607): JPEG, PNG and QOI files beside
//! the document, read once, made as large as the screen can use and kept
//! while Quill is open.
//!
//! End user: the picture is on the page as it will be on paper. Power
//! user: pictures of a Word or LibreOffice document are in the drawer
//! `<name>.files/` beside it, as ordinary files.
//!
//! Inspired by: Amiga picture.datatype (1992), Final Writer's frames (1993).

use crate::Shell;
use neo_gfx::Canvas;
use neo_rt::lang::Txt;

/// The longest side kept, enough for the screen and for 150 dpi in print.
const SIDE: usize = 1000;
const MOST: usize = 12;
/// Decoded pictures kept at once.
const HELD: usize = 4;
const MAX_FILE: u64 = 16 << 20;

#[derive(Clone, Copy)]
struct Pic {
    path: Txt,
    /// 0: cannot be read.
    size: (usize, usize),
    px: Option<(*mut u32, usize, usize)>,
    /// When it was last wanted.
    used: u32,
}

static mut PICS: [Option<Pic>; MOST] = [None; MOST];
static mut CLOCK: u32 = 0;

fn pics() -> &'static mut [Option<Pic>; MOST] {
    // Safe: Neo DOS runs one command at a time, and only Quill uses it.
    unsafe { &mut *core::ptr::addr_of_mut!(PICS) }
}

/// Memory for a moment: given back when dropped.
pub struct Moment(&'static mut [u8]);

impl Moment {
    pub fn new(bytes: usize) -> Option<Moment> {
        let pages = bytes.max(1).div_ceil(4096) as u64;
        let h = neo_rt::share(pages).ok()?;
        let p = neo_rt::map_device(h).ok();
        let _ = neo_rt::close(h);
        // Safe: just mapped, `pages` long; unmapped only in `drop`.
        Some(Moment(unsafe { core::slice::from_raw_parts_mut(p?, pages as usize * 4096) }))
    }
}

impl core::ops::Deref for Moment {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.0
    }
}

impl core::ops::DerefMut for Moment {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.0
    }
}

impl Drop for Moment {
    fn drop(&mut self) {
        let _ = neo_rt::unmap(self.0.as_ptr());
    }
}

/// The whole file, and how long it is.
pub fn file(shell: &Shell, path: &str) -> Option<(Moment, usize)> {
    file_to(shell, path, MAX_FILE)
}

/// The same, up to `most` bytes.
pub fn file_to(shell: &Shell, path: &str, most: u64) -> Option<(Moment, usize)> {
    let h = shell.open(path)?;
    let n = crate::close_after(h, neo_rt::file_size(h).unwrap_or(0));
    if n == 0 || n > most {
        return None;
    }
    let mut m = Moment::new(n as usize + 1)?;
    let n = shell.read_all(path, &mut m)?;
    Some((m, n))
}

pub fn dims(d: &[u8]) -> Option<(usize, usize)> {
    if let Ok(i) = neo_png::info(d) {
        return Some((i.width, i.height));
    }
    if d.starts_with(b"qoif") && d.len() > 14 {
        let n = |k: usize| u32::from_be_bytes([d[k], d[k + 1], d[k + 2], d[k + 3]]) as usize;
        return (n(4) > 0 && n(8) > 0 && n(4) < 1 << 15 && n(8) < 1 << 15).then(|| (n(4), n(8)));
    }
    neo_jpeg::info(d).ok().map(|i| (i.width, i.height))
}

fn at(shell: &Shell, path: &str) -> &'static mut Pic {
    let p = pics();
    // Safe: see `pics`.
    let now = unsafe {
        CLOCK = CLOCK.wrapping_add(1);
        CLOCK
    };
    let k = match p.iter().position(|x| x.as_ref().is_some_and(|x| x.path.as_str() == path)) {
        Some(k) => k,
        None => {
            let k = p
                .iter()
                .position(|x| x.is_none())
                .unwrap_or_else(|| (0..MOST).min_by_key(|&k| p[k].as_ref().map_or(0, |x| x.used)).unwrap_or(0));
            if let Some(old) = p[k].as_mut() {
                free(old);
            }
            let mut name = Txt::new();
            name.push(path);
            let size = file(shell, path).and_then(|(d, n)| dims(&d[..n])).unwrap_or((0, 0));
            p[k] = Some(Pic { path: name, size, px: None, used: now });
            k
        }
    };
    let x = p[k].get_or_insert(Pic { path: Txt::new(), size: (0, 0), px: None, used: 0 });
    x.used = now;
    x
}

fn free(p: &mut Pic) {
    if let Some((px, ..)) = p.px.take() {
        let _ = neo_rt::unmap(px as *const u8);
    }
}

/// Lets all of them go: Quill closes, or a picture's file changed.
pub fn forget() {
    pics().iter_mut().flatten().for_each(free);
    *pics() = [None; MOST];
}

/// A picture's width and height in its own pixels.
pub fn size(shell: &Shell, path: &str) -> Option<(usize, usize)> {
    Some(at(shell, path).size).filter(|s| s.0 > 0)
}

/// Sums for making a picture smaller, a row of the small one at a time.
struct Shrink<'a> {
    from: (usize, usize),
    to: (usize, usize),
    out: &'a mut [u32],
    sums: &'a mut [[u32; 4]],
    y: usize,
}

impl Shrink<'_> {
    fn row(&mut self, y: usize, px: &[u32]) {
        let ty = y * self.to.1 / self.from.1;
        if ty != self.y {
            self.flush();
            self.y = ty;
        }
        for (x, p) in px.iter().take(self.from.0).enumerate() {
            let s = &mut self.sums[x * self.to.0 / self.from.0];
            s[0] += p >> 16 & 255;
            s[1] += p >> 8 & 255;
            s[2] += p & 255;
            s[3] += 1;
        }
    }
    fn flush(&mut self) {
        let w = self.to.0;
        let row = &mut self.out[self.y * w..][..w];
        for (o, s) in row.iter_mut().zip(self.sums.iter_mut()) {
            let n = s[3].max(1);
            *o = (s[0] / n) << 16 | (s[1] / n) << 8 | s[2] / n;
            *s = [0; 4];
        }
    }
}

/// Its pixels, at most `SIDE` on the longer side, and their size.
pub fn pixels(shell: &Shell, path: &str) -> Option<(&'static [u32], usize, usize)> {
    let p = at(shell, path);
    if p.size.0 == 0 {
        return None;
    }
    if p.px.is_none() {
        let me = p.used;
        while pics().iter().flatten().filter(|x| x.px.is_some()).count() >= HELD {
            if let Some(old) =
                pics().iter_mut().flatten().filter(|x| x.px.is_some() && x.used != me).min_by_key(|x| x.used)
            {
                free(old);
            }
        }
        let p = at(shell, path);
        p.px = read(shell, path, p.size);
        if p.px.is_none() {
            // Not a picture Quill can draw: its size stays known.
            return None;
        }
    }
    let (px, w, h) = at(shell, path).px?;
    // Safe: `read` mapped w * h pixels; `forget` and `free` run between
    // drawings, never while a picture is being drawn.
    Some((unsafe { core::slice::from_raw_parts(px, w * h) }, w, h))
}

fn read(shell: &Shell, path: &str, size: (usize, usize)) -> Option<(*mut u32, usize, usize)> {
    let (d, n) = file(shell, path)?;
    let (px, w, h, handle) = shrunk(&d[..n], size, SIDE)?;
    let _ = neo_rt::close(handle);
    Some((px, w, h))
}

/// A picture that can be given away: its pixels and the handle that shares
/// them; both go when it is dropped.
pub struct Sized {
    at: *mut u32,
    pub w: usize,
    pub h: usize,
    pub handle: neo_rt::Handle,
}

impl Sized {
    pub fn px(&self) -> &[u32] {
        // Safe: `shrunk` mapped w * h pixels; unmapped only in `drop`.
        unsafe { core::slice::from_raw_parts(self.at, self.w * self.h) }
    }
}

impl Drop for Sized {
    fn drop(&mut self) {
        let _ = neo_rt::unmap(self.at as *const u8);
        let _ = neo_rt::close(self.handle);
    }
}

/// The picture in `path`, at most `side` dots wide and high.
pub fn sized(shell: &Shell, path: &str, side: usize) -> Option<Sized> {
    let (d, n) = file(shell, path)?;
    let (at, w, h, handle) = shrunk(&d[..n], dims(&d[..n])?, side)?;
    Some(Sized { at, w, h, handle })
}

fn shrunk(d: &[u8], (w, h): (usize, usize), side: usize) -> Option<(*mut u32, usize, usize, neo_rt::Handle)> {
    let n = d.len();
    let long = w.max(h);
    let to = if long <= side { (w, h) } else { ((w * side / long).max(1), (h * side / long).max(1)) };
    let pages = (to.0 * to.1 * 4).div_ceil(4096) as u64;
    let handle = neo_rt::share(pages).ok()?;
    let Ok(px) = neo_rt::map_device(handle) else {
        let _ = neo_rt::close(handle);
        return None;
    };
    let px = px as *mut u32;
    // Safe: just mapped, zeroed, long enough and page aligned.
    let out = unsafe { core::slice::from_raw_parts_mut(px, to.0 * to.1) };
    out.fill(0xE9E7E2);
    let mut sums = Moment::new(to.0 * 16)?;
    let mut row = Moment::new(w * 16 * 4)?;
    // Safe: both page aligned and zeroed.
    let (sums, row) = unsafe {
        (
            core::slice::from_raw_parts_mut(sums.as_mut_ptr() as *mut [u32; 4], to.0),
            core::slice::from_raw_parts_mut(row.as_mut_ptr() as *mut u32, w * 16),
        )
    };
    let mut s = Shrink { from: (w, h), to, out, sums, y: 0 };
    let good = if let Ok(i) = neo_png::info(d) {
        let mut room = Moment::new(i.need(n))?;
        neo_png::decode(d, &mut room, row, &mut |y, r| s.row(y, r)).is_ok()
    } else if d.starts_with(b"qoif") {
        qoi(d, w, h, row, &mut |y, r| s.row(y, r));
        true
    } else {
        neo_jpeg::decode(d, row, |y0, rows, px| (0..rows).for_each(|r| s.row(y0 + r, &px[r * w..(r + 1) * w]))).is_ok()
    };
    s.flush();
    if !good {
        let _ = neo_rt::unmap(px as *const u8);
        let _ = neo_rt::close(handle);
        return None;
    }
    Some((px, to.0, to.1, handle))
}

/// QOI (Dominic Szablewski, 2021), row by row.
fn qoi(d: &[u8], w: usize, h: usize, row: &mut [u32], f: &mut dyn FnMut(usize, &[u32])) {
    let mut seen = [[0u8; 4]; 64];
    let mut p = [0u8, 0, 0, 255];
    let (mut at, mut run) = (14, 0);
    let byte = |k: usize| d.get(k).copied().unwrap_or(0);
    for y in 0..h {
        if at >= d.len() {
            return;
        }
        for x in row[..w].iter_mut() {
            if run > 0 {
                run -= 1;
            } else {
                let b = byte(at);
                at += 1;
                match (b, b >> 6) {
                    (0xFE, _) => {
                        p = [byte(at), byte(at + 1), byte(at + 2), p[3]];
                        at += 3;
                    }
                    (0xFF, _) => {
                        p = [byte(at), byte(at + 1), byte(at + 2), byte(at + 3)];
                        at += 4;
                    }
                    (_, 0) => p = seen[b as usize],
                    (_, 1) => {
                        for (k, s) in [4u8, 2, 0].iter().enumerate() {
                            p[k] = p[k].wrapping_add(b >> s & 3).wrapping_sub(2);
                        }
                    }
                    (_, 2) => {
                        let g = (b & 63).wrapping_sub(32);
                        let c = byte(at);
                        at += 1;
                        p[0] = p[0].wrapping_add(g).wrapping_add(c >> 4).wrapping_sub(8);
                        p[1] = p[1].wrapping_add(g);
                        p[2] = p[2].wrapping_add(g).wrapping_add(c & 15).wrapping_sub(8);
                    }
                    _ => run = (b & 63) as usize,
                }
                let k = p[0] as usize * 3 + p[1] as usize * 5 + p[2] as usize * 7 + p[3] as usize * 11;
                seen[k % 64] = p;
            }
            *x = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32;
        }
        f(y, &row[..w]);
    }
}

/// Draws it into a box, each dot the mean of what it covers (or of its
/// four neighbours when it is made larger).
pub fn draw(c: &Canvas, shell: &Shell, path: &str, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
    let Some((px, pw, ph)) = pixels(shell, path) else { return false };
    let (x0, y0, x1, y1) = c.clip();
    if w <= 0 || h <= 0 {
        return true;
    }
    let at = |sx: i32, sy: i32| px[(sy.clamp(0, ph as i32 - 1) as usize) * pw + sx.clamp(0, pw as i32 - 1) as usize];
    for yy in y.max(y0)..(y + h).min(y1) {
        // 1/256 of the picture's dot under the middle of this one.
        let fy = ((2 * (yy - y) as i64 + 1) * ph as i64 * 128 / h as i64) as i32 - 128;
        for xx in x.max(x0)..(x + w).min(x1) {
            let fx = ((2 * (xx - x) as i64 + 1) * pw as i64 * 128 / w as i64) as i32 - 128;
            let (sx, sy, ax, ay) = (fx >> 8, fy >> 8, (fx & 255) as u32, (fy & 255) as u32);
            let (a, b, d, e) = (at(sx, sy), at(sx + 1, sy), at(sx, sy + 1), at(sx + 1, sy + 1));
            let mix = |s: u32| {
                let v = |p: u32| p >> s & 255;
                let top = v(a) * (256 - ax) + v(b) * ax;
                let low = v(d) * (256 - ax) + v(e) * ax;
                (top * (256 - ay) + low * ay) >> 16
            };
            c.put(xx, yy, mix(16) << 16 | mix(8) << 8 | mix(0));
        }
    }
    true
}
