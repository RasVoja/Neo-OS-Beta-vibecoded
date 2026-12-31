//! neo-fast.library: the few pixel loops that run all day, each with a
//! plain path and, on x86_64, an SSE2 and an AVX2 path (step 1478).
//!
//! | Job | What | Who uses it |
//! | --- | --- | --- |
//! | `Fill` | one colour over a row | every window's background |
//! | `Mix` | two rows blended | the desk at 125, 150 and 175 % |
//! | `Stretch` | a row made wider | the same |
//! | `Tint` | each channel multiplied | shadows, the night light |
//! | `Keyed` | a copy that leaves holes | sprites, the 2.5D Room |
//! | `Colour` | YCbCr to RGB | JPEG photos, MJPEG film |
//!
//! Every path gives the same pixels to the last bit (the tests compare
//! them), so choosing one is only about speed. `path` answers which one a
//! job uses now; `choose` changes it (`TUNE`, step 1477). At the start it
//! is the widest one the processor has and Fortress keeps for programs
//! (XSAVE, step 502).
//!
//! The programs are built without SSE, so the code is inline assembly: the
//! compiler never keeps anything of its own in these registers.
//!
//! Inspired by: MMX (Intel, 1997), Pixman (cairo, 2007).
#![cfg_attr(not(test), no_std)]

use core::sync::atomic::{AtomicU8, Ordering};

/// How wide a job works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Path {
    /// A pixel at a time, any processor.
    Plain = 0,
    /// Four pixels at a time; every x86_64 processor has it.
    Sse2 = 1,
    /// Eight pixels at a time (Zen 2, Haswell and later).
    Avx2 = 2,
}

pub const PATHS: [Path; 3] = [Path::Plain, Path::Sse2, Path::Avx2];

impl Path {
    pub const fn name(self) -> &'static str {
        match self {
            Path::Plain => "PLAIN",
            Path::Sse2 => "SSE2",
            Path::Avx2 => "AVX2",
        }
    }
    pub const fn from(n: u8) -> Path {
        match n {
            2 => Path::Avx2,
            1 => Path::Sse2,
            _ => Path::Plain,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Fill = 0,
    Mix = 1,
    Stretch = 2,
    Tint = 3,
    Keyed = 4,
    Colour = 5,
}

pub const JOBS: [Job; 6] = [Job::Fill, Job::Mix, Job::Stretch, Job::Tint, Job::Keyed, Job::Colour];

const UNSET: u8 = 0xFF;
static CHOSEN: [AtomicU8; 6] = [const { AtomicU8::new(UNSET) }; 6];
static WIDEST: AtomicU8 = AtomicU8::new(UNSET);

/// The widest path this processor has and the system keeps registers for.
pub fn widest() -> Path {
    let w = WIDEST.load(Ordering::Relaxed);
    if w != UNSET {
        return Path::from(w);
    }
    let p = look();
    WIDEST.store(p as u8, Ordering::Relaxed);
    p
}

#[cfg(target_arch = "x86_64")]
fn look() -> Path {
    // CPUID exists on every x86_64 processor and has no effects.
    let leaf1 = core::arch::x86_64::__cpuid(1);
    let max = core::arch::x86_64::__cpuid(0).eax;
    if max < 7 || leaf1.ecx & (3 << 27) != 3 << 27 {
        return Path::Sse2; // no AVX, or XGETBV may not be used
    }
    if core::arch::x86_64::__cpuid_count(7, 0).ebx & (1 << 5) == 0 {
        return Path::Sse2;
    }
    let (lo, _hi): (u32, u32);
    // SAFETY: OSXSAVE (checked) allows XGETBV; XCR0 bits 1 and 2 say that
    // the system keeps the SSE and AVX registers of each program.
    unsafe { core::arch::asm!("xgetbv", in("ecx") 0u32, out("eax") lo, out("edx") _hi, options(nostack, nomem)) };
    if lo & 6 == 6 {
        Path::Avx2
    } else {
        Path::Sse2
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn look() -> Path {
    Path::Plain
}

/// The path `job` uses now.
pub fn path(job: Job) -> Path {
    match CHOSEN[job as usize].load(Ordering::Relaxed) {
        UNSET => widest(),
        n => Path::from(n),
    }
}

/// Chooses a job's path; `None` goes back to the widest. A path the
/// processor does not have becomes the widest it has.
pub fn choose(job: Job, p: Option<Path>) {
    CHOSEN[job as usize].store(p.map_or(UNSET, |p| p.min(widest()) as u8), Ordering::Relaxed);
}

/// All six choices in one number for a message: two bits a job plus one
/// that says it was chosen (3 = not chosen).
pub fn pack() -> u64 {
    JOBS.iter().enumerate().fold(0, |v, (k, &j)| {
        let c = CHOSEN[j as usize].load(Ordering::Relaxed);
        v | (if c == UNSET { 3 } else { c as u64 & 3 }) << (2 * k)
    })
}

/// Takes the choices `pack` made (in another program).
pub fn unpack(v: u64) {
    for (k, &j) in JOBS.iter().enumerate() {
        let n = (v >> (2 * k)) as u8 & 3;
        choose(j, (n != 3).then(|| Path::from(n)));
    }
}

// ---------------------------------------------------------------------
// The jobs. Each public function takes the path chosen; `_with` takes one
// given (measuring, tests). The SIMD loops do whole groups of pixels and
// answer how many; the plain loop does the rest.

/// `dst` in one colour.
pub fn fill(dst: &mut [u32], c: u32) {
    fill_with(path(Job::Fill), dst, c)
}

pub fn fill_with(p: Path, dst: &mut [u32], c: u32) {
    let k = simd::fill(p.min(widest()), dst, c);
    dst[k..].iter_mut().for_each(|d| *d = c);
}

/// Two colours mixed, `w` 256ths of the second; the first one's top byte.
pub const fn mix1(a: u32, b: u32, w: u32) -> u32 {
    let v = 256 - w;
    let rb = ((a & 0x00FF_00FF) * v + (b & 0x00FF_00FF) * w) >> 8 & 0x00FF_00FF;
    let g = ((a & 0x0000_FF00) * v + (b & 0x0000_FF00) * w) >> 8 & 0x0000_FF00;
    rb | g | a & 0xFF00_0000
}

/// `out[i]` = `a[i]` and `b[i]` mixed, `w` (0 to 256) 256ths of `b`.
pub fn mix(out: &mut [u32], a: &[u32], b: &[u32], w: u32) {
    mix_with(path(Job::Mix), out, a, b, w)
}

pub fn mix_with(p: Path, out: &mut [u32], a: &[u32], b: &[u32], w: u32) {
    let n = out.len().min(a.len()).min(b.len());
    let w = w.min(256);
    let k = simd::mix(p.min(widest()), &mut out[..n], &a[..n], &b[..n], w);
    for i in k..n {
        out[i] = mix1(a[i], b[i], w);
    }
}

/// One pixel of a stretched row: which two source pixels it covers and the
/// second one's share (0 to 256), kept twice for the SIMD path.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cover {
    pub a: u32,
    pub b: u32,
}

/// A row stretched: `out[i]` mixes `src[cov[i].a]` and `src[cov[i].b]` by
/// `share[i]` (in both halves of the word: `share_of`).
pub fn stretch(out: &mut [u32], src: &[u32], cov: &[Cover], share: &[u32]) {
    stretch_with(path(Job::Stretch), out, src, cov, share)
}

/// The share as `stretch` wants it.
pub const fn share_of(w: u32) -> u32 {
    w | w << 16
}

pub fn stretch_with(p: Path, out: &mut [u32], src: &[u32], cov: &[Cover], share: &[u32]) {
    let n = out.len().min(cov.len()).min(share.len());
    let last = src.len() as u32;
    // The wide path reads by index without a check, so check here once.
    if p == Path::Avx2 && widest() == Path::Avx2 && cov[..n].iter().all(|c| c.a < last && c.b < last) {
        let k = simd::stretch(&mut out[..n], src, &cov[..n], &share[..n]);
        return stretch_plain(&mut out[k..n], src, &cov[k..n], &share[k..n]);
    }
    stretch_plain(&mut out[..n], src, &cov[..n], &share[..n])
}

fn stretch_plain(out: &mut [u32], src: &[u32], cov: &[Cover], share: &[u32]) {
    let at = |i: u32| src.get(i as usize).copied().unwrap_or(0);
    for ((o, c), &w) in out.iter_mut().zip(cov).zip(share) {
        let a = at(c.a);
        *o = if w == 0 { a } else { mix1(a, at(c.b), w & 0xFFFF) };
    }
}

/// Step 1396: the source pixels an output pixel `o` covers at `sc` percent
/// (100 or more) in a line of `len`: the first, the second (the same when
/// it covers only one) and the second's share in 256ths.
pub fn cover(o: i32, sc: i32, len: i32) -> (i32, i32, u32) {
    let s0 = o * 25_600 / sc;
    let s1 = (o + 1) * 25_600 / sc;
    let a = (s0 >> 8).min(len - 1);
    let edge = (a + 1) << 8;
    if s1 <= edge || a + 1 >= len {
        return (a, a, 0);
    }
    (a, a + 1, ((s1 - edge) * 256 / (s1 - s0).max(1)) as u32)
}

/// Which source rows the two wide rows of `scaled_row` hold: none yet.
pub const NO_ROWS: [i32; 2] = [-1; 2];

/// Row `oy` of a picture made `sc` percent large (`rows` is the source's
/// height): the source rows it covers are stretched into `wide` once and
/// kept there for the next call (`held`), then mixed into `out`.
pub fn scaled_row<'a>(
    out: &mut [u32],
    wide: (&mut [u32], &mut [u32]),
    held: &mut [i32; 2],
    (oy, sc, rows): (i32, i32, i32),
    row: &dyn Fn(i32) -> &'a [u32],
    (cov, share): (&[Cover], &[u32]),
) {
    let (ya, yb, wy) = cover(oy, sc, rows);
    for y in [ya, yb] {
        if held.contains(&y) {
            continue;
        }
        // Over the row that this output row does not need.
        if held[0] == ya || held[0] == yb {
            stretch(wide.1, row(y), cov, share);
            held[1] = y;
        } else {
            stretch(wide.0, row(y), cov, share);
            held[0] = y;
        }
    }
    let (a, b) = if held[0] == ya { (wide.0, wide.1) } else { (wide.1, wide.0) };
    if ya == yb || wy == 0 {
        out.copy_from_slice(a);
    } else {
        mix(out, a, b, wy);
    }
}

/// Each channel times its 256ths (red, green, blue); the top byte is 0.
pub fn tint(px: &mut [u32], rgb: (u32, u32, u32)) {
    tint_with(path(Job::Tint), px, rgb)
}

pub fn tint_with(p: Path, px: &mut [u32], (r, g, b): (u32, u32, u32)) {
    let (r, g, b) = (r.min(256), g.min(256), b.min(256));
    let k = simd::tint(p.min(widest()), px, (r, g, b));
    for d in px[k..].iter_mut() {
        let c = *d;
        *d = ((c >> 16 & 0xFF) * r >> 8) << 16 | ((c >> 8 & 0xFF) * g >> 8) << 8 | (c & 0xFF) * b >> 8;
    }
}

/// `src` over `dst`, except where `src` is `key`.
pub fn keyed(dst: &mut [u32], src: &[u32], key: u32) {
    keyed_with(path(Job::Keyed), dst, src, key)
}

pub fn keyed_with(p: Path, dst: &mut [u32], src: &[u32], key: u32) {
    let n = dst.len().min(src.len());
    let k = simd::keyed(p.min(widest()), &mut dst[..n], &src[..n], key);
    for i in k..n {
        if src[i] != key {
            dst[i] = src[i];
        }
    }
}

/// A row from YCbCr (JPEG, full range) to RGB: `y` 0 to 255, `cb` and `cr`
/// already less 128.
pub fn colour(out: &mut [u32], y: &[i16], cb: &[i16], cr: &[i16]) {
    colour_with(path(Job::Colour), out, y, cb, cr)
}

pub fn colour_with(p: Path, out: &mut [u32], y: &[i16], cb: &[i16], cr: &[i16]) {
    let n = out.len().min(y.len()).min(cb.len()).min(cr.len());
    let k = simd::colour(p.min(widest()), &mut out[..n], &y[..n], &cb[..n], &cr[..n]);
    for i in k..n {
        let (yy, b, r) = (y[i] as i32, cb[i] as i32, cr[i] as i32);
        let red = (yy + ((91881 * r) >> 16)).clamp(0, 255) as u32;
        let green = (yy - ((22554 * b + 46802 * r) >> 16)).clamp(0, 255) as u32;
        let blue = (yy + ((116130 * b) >> 16)).clamp(0, 255) as u32;
        out[i] = red << 16 | green << 8 | blue;
    }
}

#[cfg(target_arch = "x86_64")]
mod simd;

#[cfg(not(target_arch = "x86_64"))]
mod simd {
    use super::{Cover, Path};
    pub fn fill(_: Path, _: &mut [u32], _: u32) -> usize {
        0
    }
    pub fn mix(_: Path, _: &mut [u32], _: &[u32], _: &[u32], _: u32) -> usize {
        0
    }
    pub fn stretch(_: &mut [u32], _: &[u32], _: &[Cover], _: &[u32]) -> usize {
        0
    }
    pub fn tint(_: Path, _: &mut [u32], _: (u32, u32, u32)) -> usize {
        0
    }
    pub fn keyed(_: Path, _: &mut [u32], _: &[u32], _: u32) -> usize {
        0
    }
    pub fn colour(_: Path, _: &mut [u32], _: &[i16], _: &[i16], _: &[i16]) -> usize {
        0
    }
}

#[cfg(test)]
mod tests;
