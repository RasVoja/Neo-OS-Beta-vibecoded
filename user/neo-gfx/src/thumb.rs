//! Thumbnails and their cache, step 302 (first slice; docs/ADVANCED.md):
//! a small picture of a big one, made while the big one is read, and kept
//! in shared memory so the desk, Cabinet and Album make each one once.
//!
//! - **Made on the way**: a QOI picture (what `GRAB` saves) is decoded a
//!   pixel at a time and each pixel is added to its square of the
//!   thumbnail at once (a box filter), so a 4K screenshot needs no 32 MB
//!   of memory, only the thumbnail's.
//! - **The cache** is one block of memory (`neo_rt::share`, so another
//!   program can map the same block): a table of keys (a hash of the
//!   file's name, its size and time) and the thumbnails of up to
//!   `SLOTS` pictures, the least recently used one given up first.
//! - The NVMe-to-graphics-memory path (peer to peer through Resizable BAR)
//!   comes with the native Xe driver (Neo RTG, steps 333 to 336).
//!
//! Inspired by: the freedesktop thumbnail cache (2002), Windows'
//! thumbs.db (1998), Amiga datatypes' preview (1992), BeOS Tracker's
//! icon cache (1998).

/// The largest side of a thumbnail (pixels).
pub const SIDE: usize = 96;
/// Thumbnails the cache keeps.
pub const SLOTS: usize = 32;
/// Bytes the cache needs: the table and the pictures.
pub const BYTES: usize = SLOTS * 32 + SLOTS * SIDE * SIDE * 4;

/// A thumbnail: its size and `SIDE * SIDE` pixels (0xRRGGBB, rows `SIDE`
/// apart; only `w` x `h` used).
pub struct Thumb {
    pub w: usize,
    pub h: usize,
    pub px: [u32; SIDE * SIDE],
}

/// Why a picture could not be read.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bad {
    NotQoi,
    Short,
}

/// The thumbnail size for a `w` x `h` picture: the longer side `SIDE`,
/// never larger than the picture.
pub fn fit(w: usize, h: usize) -> (usize, usize) {
    if w == 0 || h == 0 {
        return (0, 0);
    }
    if w <= SIDE && h <= SIDE {
        return (w, h);
    }
    if w >= h {
        (SIDE, (h * SIDE / w).max(1))
    } else {
        ((w * SIDE / h).max(1), SIDE)
    }
}

/// Makes the thumbnail of a QOI picture; returns the picture's own size.
pub fn from_qoi(data: &[u8], out: &mut Thumb) -> Result<(usize, usize), Bad> {
    if data.len() < 22 || &data[..4] != b"qoif" {
        return Err(Bad::NotQoi);
    }
    let w = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let h = u32::from_be_bytes([data[8], data[9], data[10], data[11]]) as usize;
    let (tw, th) = fit(w, h);
    if tw == 0 {
        return Err(Bad::NotQoi);
    }
    out.w = tw;
    out.h = th;
    // Sums of one band of thumbnail rows: r, g, b and how many.
    let mut sums = [[0u32; 4]; SIDE];
    let mut band = 0usize;
    let flush = |sums: &mut [[u32; 4]; SIDE], band: usize, out: &mut Thumb| {
        for (tx, s) in sums.iter_mut().enumerate().take(tw) {
            let n = s[3].max(1);
            out.px[band * SIDE + tx] = (s[0] / n) << 16 | (s[1] / n) << 8 | s[2] / n;
            *s = [0; 4];
        }
    };
    let mut index = [[0u8; 4]; 64];
    let mut px = [0u8, 0, 0, 255];
    let mut at = 14;
    let mut run = 0u32;
    let total = w * h;
    for i in 0..total {
        if run > 0 {
            run -= 1;
        } else {
            let b = *data.get(at).ok_or(Bad::Short)?;
            at += 1;
            match b {
                0xFE => {
                    px[..3].copy_from_slice(data.get(at..at + 3).ok_or(Bad::Short)?);
                    at += 3;
                }
                0xFF => {
                    px.copy_from_slice(data.get(at..at + 4).ok_or(Bad::Short)?);
                    at += 4;
                }
                _ => match b >> 6 {
                    0 => px = index[(b & 63) as usize],
                    1 => {
                        px[0] = px[0].wrapping_add((b >> 4 & 3).wrapping_sub(2));
                        px[1] = px[1].wrapping_add((b >> 2 & 3).wrapping_sub(2));
                        px[2] = px[2].wrapping_add((b & 3).wrapping_sub(2));
                    }
                    2 => {
                        let b2 = *data.get(at).ok_or(Bad::Short)?;
                        at += 1;
                        let dg = (b & 63).wrapping_sub(32);
                        px[0] = px[0].wrapping_add(dg.wrapping_sub(8).wrapping_add(b2 >> 4));
                        px[1] = px[1].wrapping_add(dg);
                        px[2] = px[2].wrapping_add(dg.wrapping_sub(8).wrapping_add(b2 & 15));
                    }
                    _ => run = (b & 63) as u32,
                },
            }
            let hash = (px[0] as usize * 3 + px[1] as usize * 5 + px[2] as usize * 7 + px[3] as usize * 11) % 64;
            index[hash] = px;
        }
        let (x, y) = (i % w, i / w);
        let ty = y * th / h;
        if ty != band {
            flush(&mut sums, band, out);
            band = ty;
        }
        let s = &mut sums[x * tw / w];
        s[0] += px[0] as u32;
        s[1] += px[1] as u32;
        s[2] += px[2] as u32;
        s[3] += 1;
    }
    flush(&mut sums, band, out);
    Ok((w, h))
}

/// The key of a picture in the cache: its name, size and time.
pub fn key(name: &str, size: u64, time: u64) -> u64 {
    // FNV-1a, then the size and time mixed in; 0 means an empty slot.
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in name.bytes() {
        h = (h ^ b.to_ascii_lowercase() as u64).wrapping_mul(0x100_0000_01B3);
    }
    h ^= size.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= time.rotate_left(29);
    h.max(1)
}

/// The cache over a block of `BYTES` bytes (zeroed at first: empty).
/// Table entry: key (8), width (2), height (2), last use (4), unused.
pub struct Cache<'a> {
    mem: &'a mut [u8],
}

impl<'a> Cache<'a> {
    pub fn new(mem: &'a mut [u8]) -> Option<Cache<'a>> {
        (mem.len() >= BYTES).then_some(Cache { mem })
    }

    fn entry(&self, i: usize) -> (u64, usize, usize, u32) {
        let e = &self.mem[i * 32..i * 32 + 32];
        let k = u64::from_le_bytes(e[..8].try_into().unwrap_or([0; 8]));
        let w = u16::from_le_bytes([e[8], e[9]]) as usize;
        let h = u16::from_le_bytes([e[10], e[11]]) as usize;
        let used = u32::from_le_bytes([e[12], e[13], e[14], e[15]]);
        (k, w, h, used)
    }

    fn set_entry(&mut self, i: usize, k: u64, w: usize, h: usize, used: u32) {
        let e = &mut self.mem[i * 32..i * 32 + 32];
        e[..8].copy_from_slice(&k.to_le_bytes());
        e[8..10].copy_from_slice(&(w as u16).to_le_bytes());
        e[10..12].copy_from_slice(&(h as u16).to_le_bytes());
        e[12..16].copy_from_slice(&used.to_le_bytes());
    }

    fn pixels(&mut self, i: usize) -> &mut [u8] {
        let at = SLOTS * 32 + i * SIDE * SIDE * 4;
        &mut self.mem[at..at + SIDE * SIDE * 4]
    }

    fn clock(&self) -> u32 {
        (0..SLOTS).map(|i| self.entry(i).3).max().unwrap_or(0).wrapping_add(1)
    }

    /// How many thumbnails it holds.
    pub fn count(&self) -> usize {
        (0..SLOTS).filter(|&i| self.entry(i).0 != 0).count()
    }

    /// Copies the thumbnail of `k` into `out`, if the cache has it.
    pub fn get(&mut self, k: u64, out: &mut Thumb) -> bool {
        let Some(i) = (0..SLOTS).find(|&i| self.entry(i).0 == k) else { return false };
        let (_, w, h, _) = self.entry(i);
        let now = self.clock();
        self.set_entry(i, k, w, h, now);
        let src = self.pixels(i);
        for (p, c) in out.px.iter_mut().zip(src.chunks_exact(4)) {
            *p = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        }
        out.w = w;
        out.h = h;
        true
    }

    /// Keeps the thumbnail of `k`, in place of the least recently used
    /// one when the cache is full.
    pub fn put(&mut self, k: u64, t: &Thumb) {
        let i = (0..SLOTS)
            .find(|&i| self.entry(i).0 == k)
            .or_else(|| (0..SLOTS).find(|&i| self.entry(i).0 == 0))
            .unwrap_or_else(|| (0..SLOTS).min_by_key(|&i| self.entry(i).3).unwrap_or(0));
        let now = self.clock();
        self.set_entry(i, k, t.w, t.h, now);
        let dst = self.pixels(i);
        for (c, p) in dst.chunks_exact_mut(4).zip(t.px.iter()) {
            c.copy_from_slice(&p.to_le_bytes());
        }
    }
}
