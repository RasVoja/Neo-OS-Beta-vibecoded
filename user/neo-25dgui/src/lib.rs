//! neo-25dgui.library (alias 25dgui.library): the 2.5D drawing path
//! (step 796, docs/TASK-3D.md and docs/DESK-25D.md; moved into 1.0 by the
//! owner on 24 December 2026).
//!
//! What it holds, all in software (GPU class 0, any PC Neo runs on):
//!
//! - **`Iso`**, the isometric grid: a point of the world (`x`, `y` on the
//!   floor, `z` up, in units) to the screen and back, the tile under the
//!   mouse;
//! - **`Depth`**, the depth sort: far things first, insertion sort, since
//!   the list is nearly in order from the last frame;
//! - **`Picks`**, click on an object: every drawn thing leaves its box,
//!   the last one drawn under the mouse wins (it is in front);
//! - **`Dirty`**, dirty rectangles: only the parts that changed are drawn
//!   again; when there are too many, they become one;
//! - **`Sprite`**, impostors: a thing drawn once into a small picture and
//!   then only copied (`Paint::blit`), the way Filmation games kept their
//!   sprites;
//! - **`Terrain`**, Voxel Space: a height map drawn column by column from
//!   the front to the back, for hills behind a scene.
//!
//! Everything draws through `Paint`, so a window, the desk and a test that
//! only counts use the same code. No allocation, no floating point in the
//! drawing, the same picture on every computer.
//!
//! Library-shaped (option C): a static crate now, `LIBS:neo-25dgui.library`
//! after Genode. Arena 22: Day One (step 1378) is its first user.
//!
//! Inspired by: Filmation (Ultimate Play the Game, ZX Spectrum, 1984),
//! Populous (Bullfrog, Amiga, 1989), Voxel Space (NovaLogic, Comanche, DOS,
//! 1992), dirty rectangles (the Amiga's layers.library, 1985).

#![no_std]

pub const VERSION: &str = "0.1";

/// What draws: a window's canvas, the desk, a test that counts.
pub trait Paint {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32);
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32);
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u32);
    /// Text in 8 x 16 letters (`scale` 1) or bigger; returns its width.
    fn text(&mut self, x: i32, y: i32, s: &str, scale: i32, c: u32) -> i32;
    /// Copies a `w` x `h` picture; colour `CLEAR` is not drawn. A painter
    /// that can copy memory does it faster; this one draws runs.
    fn blit(&mut self, x: i32, y: i32, w: i32, h: i32, px: &[u32]) {
        for r in 0..h {
            let row = &px[(r * w) as usize..((r + 1) * w) as usize];
            let mut c0 = 0;
            while c0 < w {
                let c = row[c0 as usize];
                let mut c1 = c0 + 1;
                while c1 < w && row[c1 as usize] == c {
                    c1 += 1;
                }
                if c != CLEAR {
                    self.rect(x + c0, y + r, c1 - c0, 1, c);
                }
                c0 = c1;
            }
        }
    }
}

/// The colour that a sprite leaves see-through.
pub const CLEAR: u32 = 0xFF00_FF00;

// ---------------------------------------------------------------------
// The isometric grid.

/// An isometric grid: `t` units a tile, a tile `2 * hw` x `2 * hh` pixels
/// on the screen, the world's (0, 0) at `(ox, oy)`; `zs` pixels up for a
/// tile's worth of height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Iso {
    pub t: i32,
    pub hw: i32,
    pub hh: i32,
    pub ox: i32,
    pub oy: i32,
    pub zs: i32,
}

impl Iso {
    /// The usual 2 : 1 grid (Filmation, Populous).
    pub const fn new(t: i32, hw: i32, ox: i32, oy: i32) -> Iso {
        Iso { t, hw, hh: hw / 2, ox, oy, zs: hw }
    }

    /// A point on the floor to the screen.
    pub const fn at(&self, x: i32, y: i32) -> (i32, i32) {
        (self.ox + (x - y) * self.hw / self.t, self.oy + (x + y) * self.hh / self.t)
    }

    /// A point `z` units above the floor.
    pub const fn at3(&self, x: i32, y: i32, z: i32) -> (i32, i32) {
        let (sx, sy) = self.at(x, y);
        (sx, sy - z * self.zs / self.t)
    }

    /// The point of the floor under a screen point (the inverse of `at`).
    pub fn floor_at(&self, sx: i32, sy: i32) -> (i32, i32) {
        let a = (sx - self.ox) * self.t / self.hw; // x - y
        let b = (sy - self.oy) * self.t / self.hh; // x + y
        ((a + b).div_euclid(2), (b - a).div_euclid(2))
    }

    /// The tile under a screen point, if it is on a `cols` x `rows` grid.
    pub fn tile_at(&self, sx: i32, sy: i32, cols: i32, rows: i32) -> Option<(i32, i32)> {
        let (x, y) = self.floor_at(sx, sy);
        let (c, r) = (x.div_euclid(self.t), y.div_euclid(self.t));
        (c >= 0 && r >= 0 && c < cols && r < rows).then_some((c, r))
    }

    /// The depth key of a point: bigger is nearer, drawn later.
    pub const fn depth(x: i32, y: i32, z: i32) -> i32 {
        x + y + z / 4
    }

    /// The tile `(c, r)` filled as a diamond of rows.
    pub fn tile(&self, p: &mut dyn Paint, c: i32, r: i32, colour: u32) {
        let (cx, cy) = self.at(c * self.t + self.t / 2, r * self.t + self.t / 2);
        diamond(p, cx, cy, self.hw, self.hh, colour);
    }

    /// A box standing on the floor at `(x, y)`, `w` across, `h` high (in
    /// units): the top lit, the left side in half light, the right side
    /// in shadow, like Populous' blocks.
    pub fn block(&self, p: &mut dyn Paint, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (cx, cy) = self.at(x, y);
        let px = w * self.hw / self.t / 2;
        let py = w * self.hh / self.t / 2;
        let up = h * self.zs / self.t;
        let px = px.max(1);
        // Two sides, column by column: the left one from the left corner
        // down to the front corner, the right one back up to the right.
        for k in 0..px {
            let d = k * py / px;
            p.rect(cx - px + k, cy + d - up, 1, up, shade(c, 1));
            p.rect(cx + k, cy + py - d - up, 1, up, shade(c, 2));
        }
        diamond(p, cx, cy - up, px, py.max(1), c);
    }
}

/// A diamond of rows centred on `(cx, cy)`, `hw` and `hh` half sizes.
pub fn diamond(p: &mut dyn Paint, cx: i32, cy: i32, hw: i32, hh: i32, c: u32) {
    let hh = hh.max(1);
    for r in 0..hh {
        let w = (r + 1) * hw / hh;
        p.rect(cx - w, cy - hh + r, 2 * w, 1, c);
        p.rect(cx - w, cy + hh - 1 - r, 2 * w, 1, c);
    }
}

/// A colour darker by `k` quarters off (1 a little, 4 black).
pub const fn shade(c: u32, k: u32) -> u32 {
    let k = if k > 4 { 4 } else { k };
    let f = 4 - k;
    let r = (c >> 16 & 0xFF) * f / 4 + (c >> 16 & 0xFF) * k / 16;
    let g = (c >> 8 & 0xFF) * f / 4 + (c >> 8 & 0xFF) * k / 16;
    let b = (c & 0xFF) * f / 4 + (c & 0xFF) * k / 16;
    r << 16 | g << 8 | b
}

// ---------------------------------------------------------------------
// The depth sort.

/// Up to `N` things to draw, each a depth key and what it is.
pub struct Depth<T: Copy, const N: usize> {
    list: [(i32, T); N],
    n: usize,
}

impl<T: Copy, const N: usize> Depth<T, N> {
    pub fn new(fill: T) -> Self {
        Depth { list: [(0, fill); N], n: 0 }
    }
    /// Adds a thing; false when the list is full (it is not drawn).
    pub fn add(&mut self, key: i32, t: T) -> bool {
        if self.n == N {
            return false;
        }
        self.list[self.n] = (key, t);
        self.n += 1;
        true
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
    /// Far first. Stable: things at the same depth keep the order they
    /// were added in. Returns how many swaps it took (the speed test).
    pub fn sort(&mut self) -> usize {
        let mut swaps = 0;
        for i in 1..self.n {
            let mut j = i;
            while j > 0 && self.list[j - 1].0 > self.list[j].0 {
                self.list.swap(j - 1, j);
                j -= 1;
                swaps += 1;
            }
        }
        swaps
    }
    /// The things in drawing order (after `sort`).
    pub fn items(&self) -> impl Iterator<Item = T> + '_ {
        self.list[..self.n].iter().map(|&(_, t)| t)
    }
}

// ---------------------------------------------------------------------
// Click on an object.

/// A box on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    pub const fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub const fn area(&self) -> i32 {
        self.w * self.h
    }
    pub fn union(&self, o: &Rect) -> Rect {
        let x = self.x.min(o.x);
        let y = self.y.min(o.y);
        Rect { x, y, w: (self.x + self.w).max(o.x + o.w) - x, h: (self.y + self.h).max(o.y + o.h) - y }
    }
    pub const fn touches(&self, o: &Rect) -> bool {
        self.x <= o.x + o.w && o.x <= self.x + self.w && self.y <= o.y + o.h && o.y <= self.y + self.h
    }
}

/// The boxes of what was drawn, in drawing order, with an id each.
pub struct Picks<const N: usize> {
    boxes: [(Rect, u32); N],
    n: usize,
}

impl<const N: usize> Default for Picks<N> {
    fn default() -> Self {
        Picks { boxes: [(Rect::default(), 0); N], n: 0 }
    }
}

impl<const N: usize> Picks<N> {
    pub fn clear(&mut self) {
        self.n = 0;
    }
    pub fn add(&mut self, r: Rect, id: u32) {
        if self.n < N {
            self.boxes[self.n] = (r, id);
            self.n += 1;
        }
    }
    /// The thing in front under `(x, y)`: the last drawn there.
    pub fn at(&self, x: i32, y: i32) -> Option<u32> {
        self.boxes[..self.n].iter().rev().find(|(r, _)| r.has(x, y)).map(|&(_, id)| id)
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
}

// ---------------------------------------------------------------------
// Dirty rectangles.

/// The parts of the screen to draw again, up to `N` boxes; more than that
/// and they are joined into one.
pub struct Dirty<const N: usize> {
    boxes: [Rect; N],
    n: usize,
    /// The whole screen must be drawn.
    pub all: bool,
}

impl<const N: usize> Default for Dirty<N> {
    fn default() -> Self {
        Dirty { boxes: [Rect::default(); N], n: 0, all: true }
    }
}

impl<const N: usize> Dirty<N> {
    pub fn clear(&mut self) {
        self.n = 0;
        self.all = false;
    }
    /// Marks a box; one that touches another is joined to it.
    pub fn add(&mut self, r: Rect) {
        if self.all || r.w <= 0 || r.h <= 0 {
            return;
        }
        let mut r = r;
        let mut k = 0;
        while k < self.n {
            if self.boxes[k].touches(&r) {
                r = r.union(&self.boxes[k]);
                self.n -= 1;
                self.boxes[k] = self.boxes[self.n];
                k = 0;
            } else {
                k += 1;
            }
        }
        if self.n == N {
            let mut u = r;
            for b in &self.boxes[..self.n] {
                u = u.union(b);
            }
            self.boxes[0] = u;
            self.n = 1;
        } else {
            self.boxes[self.n] = r;
            self.n += 1;
        }
    }
    pub fn boxes(&self) -> &[Rect] {
        &self.boxes[..self.n]
    }
    /// The pixels to draw again (`w * h` when `all`).
    pub fn area(&self, w: i32, h: i32) -> i32 {
        if self.all {
            w * h
        } else {
            self.boxes().iter().map(|b| b.area()).sum()
        }
    }
}

// ---------------------------------------------------------------------
// Sprites kept as impostors.

/// A picture of `W` x `H` pixels, drawn once through `Paint` and then
/// only copied.
pub struct Sprite<const W: usize, const H: usize> {
    pub px: [[u32; W]; H],
    pub ready: bool,
}

impl<const W: usize, const H: usize> Default for Sprite<W, H> {
    fn default() -> Self {
        Sprite { px: [[CLEAR; W]; H], ready: false }
    }
}

impl<const W: usize, const H: usize> Sprite<W, H> {
    /// Draws into the sprite with `art` (from its top left corner).
    pub fn make(&mut self, art: impl FnOnce(&mut dyn Paint)) {
        for row in self.px.iter_mut() {
            row.fill(CLEAR);
        }
        let mut pen = SpritePen { px: &mut self.px };
        art(&mut pen);
        self.ready = true;
    }
    /// Copies the sprite with its top left corner at `(x, y)`.
    pub fn show(&self, p: &mut dyn Paint, x: i32, y: i32) {
        p.blit(x, y, W as i32, H as i32, self.px.as_flattened());
    }
}

struct SpritePen<'a, const W: usize, const H: usize> {
    px: &'a mut [[u32; W]; H],
}

impl<const W: usize, const H: usize> Paint for SpritePen<'_, W, H> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + w).min(W as i32), (y + h).min(H as i32));
        for yy in y0..y1 {
            for xx in x0..x1 {
                self.px[yy as usize][xx as usize] = c;
            }
        }
    }
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        for dy in -r..=r {
            let mut w = 0;
            while (w + 1) * (w + 1) + dy * dy <= r * r {
                w += 1;
            }
            self.rect(cx - w, cy + dy, 2 * w + 1, 1, c);
        }
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u32) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for k in 0..=n {
            let x = x0 + (x1 - x0) * k / n;
            let y = y0 + (y1 - y0) * k / n;
            self.rect(x - thick / 2, y - thick / 2, thick.max(1), thick.max(1), c);
        }
    }
    fn text(&mut self, _x: i32, _y: i32, s: &str, scale: i32, _c: u32) -> i32 {
        s.chars().count() as i32 * 8 * scale
    }
}

// ---------------------------------------------------------------------
// Voxel Space terrain.

/// A height map of `S` x `S` points (`S` a power of two), heights 0 to
/// 255, made from a seed (the same hills on every computer).
pub struct Terrain<const S: usize> {
    pub h: [[u8; S]; S],
}

impl<const S: usize> Terrain<S> {
    /// Soft hills: random corners, then midpoints with less noise at each
    /// level (diamond-square, Fournier, Fussell and Carpenter, 1982).
    pub fn hills(seed: u32, rough: i32) -> Self {
        let mut t = Terrain { h: [[0; S]; S] };
        let mut grid = [[0i32; S]; S];
        let mut rng = seed | 1;
        let mut rand = |amp: i32| -> i32 {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            if amp <= 0 {
                0
            } else {
                (rng % (2 * amp as u32 + 1)) as i32 - amp
            }
        };
        let mut step = S;
        let mut amp = rough.max(1);
        while step > 1 {
            let half = step / 2;
            let mut y = 0;
            while y < S {
                let mut x = 0;
                while x < S {
                    let a = grid[y][x];
                    let b = grid[y][(x + step) % S];
                    let c = grid[(y + step) % S][x];
                    let d = grid[(y + step) % S][(x + step) % S];
                    grid[y + half][x + half] = (a + b + c + d) / 4 + rand(amp);
                    grid[y][x + half] = (a + b) / 2 + rand(amp / 2);
                    grid[y + half][x] = (a + c) / 2 + rand(amp / 2);
                    x += step;
                }
                y += step;
            }
            step = half;
            amp = amp * 5 / 8;
        }
        let (lo, hi) = grid.iter().flatten().fold((i32::MAX, i32::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        for (row, g) in t.h.iter_mut().zip(grid.iter()) {
            for (o, &v) in row.iter_mut().zip(g.iter()) {
                *o = ((v - lo) * 255 / (hi - lo).max(1)) as u8;
            }
        }
        t
    }

    pub fn height(&self, x: i32, y: i32) -> u8 {
        self.h[y.rem_euclid(S as i32) as usize][x.rem_euclid(S as i32) as usize]
    }

    /// Draws the hills Voxel Space style into `(x0, y0, w, h)`: the camera
    /// at `(cx, cy)` looks along +y at height `eye`, `far` rows deep,
    /// heights times `scale`, in `cols` columns across (fewer is faster);
    /// colours from low to high in `ramp`. Each column keeps the highest
    /// point drawn so far, so the near hill hides the far one. Returns how
    /// many bars it drew.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        p: &mut dyn Paint,
        (x0, y0, w, h): (i32, i32, i32, i32),
        (cx, cy): (i32, i32),
        eye: i32,
        far: i32,
        scale: i32,
        cols: i32,
        ramp: &[u32],
    ) -> usize {
        let mut top = [h; 1024];
        let cols = cols.clamp(1, 1024).min(w.max(1));
        let mut drawn = 0;
        let mut z = 1;
        while z < far {
            // Wider steps far away (the original's level of detail).
            let span = z; // half the width the row covers, in map points
            for col in 0..cols {
                let mx = cx - span + 2 * span * col / cols;
                let hv = self.height(mx, cy + z) as i32;
                let sy = (eye - hv) * scale / z + h / 3;
                let sy = sy.clamp(0, h);
                let t = &mut top[col as usize];
                if sy < *t {
                    let c = ramp[(hv as usize * ramp.len() / 256).min(ramp.len() - 1)];
                    let (a, b) = (x0 + col * w / cols, x0 + (col + 1) * w / cols);
                    p.rect(a, y0 + sy, b - a, *t - sy, c);
                    *t = sy;
                    drawn += 1;
                }
            }
            z += 1 + z / 16;
        }
        drawn
    }
}

// ---------------------------------------------------------------------
// The SIMD path (step 1255, first part).

/// Which SIMD the processor has and the system turned on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Simd {
    /// Plain code, a pixel at a time.
    None,
    /// SSE2: four pixels at a time (every x86_64 processor has it).
    Sse2,
    /// AVX2 is in the processor but the system has not turned it on yet
    /// (the extended registers need XSAVE, step 502): SSE2 is used.
    Sse2Avx2Off,
    /// AVX2 in the processor and turned on.
    Avx2,
    /// ARM's NEON (a stub until ARM is tested).
    Neon,
}

impl Simd {
    pub const fn name(self) -> &'static str {
        match self {
            Simd::None => "none",
            Simd::Sse2 => "SSE2",
            Simd::Sse2Avx2Off => "SSE2 (AVX2 off)",
            Simd::Avx2 => "AVX2",
            Simd::Neon => "NEON",
        }
    }
}

/// The SIMD level, from CPUID (and XGETBV for AVX2's registers).
#[cfg(target_arch = "x86_64")]
pub fn simd() -> Simd {
    // CPUID exists on every x86_64 processor and has no effects.
    let leaf1 = core::arch::x86_64::__cpuid(1);
    let max = core::arch::x86_64::__cpuid(0).eax;
    let avx2 = max >= 7 && core::arch::x86_64::__cpuid_count(7, 0).ebx & (1 << 5) != 0;
    let osxsave = leaf1.ecx & (1 << 27) != 0;
    if !avx2 {
        return Simd::Sse2;
    }
    if !osxsave {
        return Simd::Sse2Avx2Off;
    }
    // SAFETY: OSXSAVE says XGETBV may be used; XCR0 bits 1 and 2 are the
    // SSE and AVX register states the system saves.
    let xcr0 = unsafe { core::arch::x86_64::_xgetbv(0) };
    if xcr0 & 0b110 == 0b110 {
        Simd::Avx2
    } else {
        Simd::Sse2Avx2Off
    }
}

#[cfg(target_arch = "aarch64")]
pub fn simd() -> Simd {
    Simd::Neon
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub fn simd() -> Simd {
    Simd::None
}

/// Copies `src` over `dst`, leaving `dst` where `src` is `CLEAR`: the
/// sprite copy. Four pixels at a time with SSE2.
pub fn blit_keyed(dst: &mut [u32], src: &[u32]) {
    let n = dst.len().min(src.len());
    #[cfg(target_arch = "x86_64")]
    let mut k = {
        let chunks = n / 4;
        if chunks > 0 {
            // SAFETY: SSE2 is part of every x86_64 processor and Fortress
            // keeps each program's SSE registers (step 1255). The loop reads
            // and writes `chunks * 4` pixels, inside both slices. The code is
            // built without SSE, so nothing else lives in xmm0 to xmm3.
            unsafe {
                core::arch::asm!(
                    "movd xmm3, {key:e}",
                    "pshufd xmm3, xmm3, 0",
                    "2:",
                    "movdqu xmm0, [{s}]",
                    "movdqu xmm1, [{d}]",
                    "movdqa xmm2, xmm0",
                    "pcmpeqd xmm2, xmm3",
                    "pand xmm1, xmm2",
                    "pandn xmm2, xmm0",
                    "por xmm1, xmm2",
                    "movdqu [{d}], xmm1",
                    "add {s}, 16",
                    "add {d}, 16",
                    "dec {c}",
                    "jnz 2b",
                    key = in(reg) CLEAR,
                    s = inout(reg) src.as_ptr() => _,
                    d = inout(reg) dst.as_mut_ptr() => _,
                    c = inout(reg) chunks => _,
                    options(nostack),
                );
            }
        }
        chunks * 4
    };
    #[cfg(not(target_arch = "x86_64"))]
    let mut k = 0;
    while k < n {
        if src[k] != CLEAR {
            dst[k] = src[k];
        }
        k += 1;
    }
}

/// The same copy a pixel at a time (to compare and to test against).
pub fn blit_keyed_plain(dst: &mut [u32], src: &[u32]) {
    for (d, &s) in dst.iter_mut().zip(src) {
        if s != CLEAR {
            *d = s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Count {
        rects: usize,
        area: i64,
    }
    impl Paint for Count {
        fn rect(&mut self, _: i32, _: i32, w: i32, h: i32, _: u32) {
            self.rects += 1;
            self.area += (w.max(0) * h.max(0)) as i64;
        }
        fn disc(&mut self, _: i32, _: i32, _: i32, _: u32) {}
        fn line(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32) {}
        fn text(&mut self, _: i32, _: i32, s: &str, _: i32, _: u32) -> i32 {
            s.len() as i32 * 8
        }
    }

    #[test]
    fn the_floor_point_under_the_mouse_comes_back() {
        let g = Iso::new(256, 20, 320, 150);
        for (x, y) in [(0, 0), (256, 512), (1000, 300), (3000, 2000)] {
            let (sx, sy) = g.at(x, y);
            let (bx, by) = g.floor_at(sx, sy);
            assert!((bx - x).abs() <= 26 && (by - y).abs() <= 26, "{x},{y} -> {bx},{by}");
        }
        let (sx, sy) = g.at(3 * 256 + 128, 2 * 256 + 128);
        assert_eq!(g.tile_at(sx, sy, 14, 10), Some((3, 2)));
        assert_eq!(g.tile_at(0, 0, 14, 10), None);
        assert_eq!(g.at3(0, 0, 256), (320, 130));
    }

    #[test]
    fn depth_sort_is_far_first_and_stable() {
        let mut d: Depth<u8, 8> = Depth::new(0);
        for (k, t) in [(30, 1), (10, 2), (30, 3), (20, 4)] {
            assert!(d.add(k, t));
        }
        d.sort();
        let order: [u8; 4] = {
            let mut o = [0; 4];
            for (i, t) in d.items().enumerate() {
                o[i] = t;
            }
            o
        };
        assert_eq!(order, [2, 4, 1, 3]);
        for _ in 0..4 {
            d.add(0, 9);
        }
        assert!(!d.add(0, 9), "full");
    }

    #[test]
    fn the_front_object_is_picked() {
        let mut p: Picks<4> = Picks::default();
        p.add(Rect::new(0, 0, 50, 50), 1);
        p.add(Rect::new(20, 20, 50, 50), 2);
        assert_eq!(p.at(30, 30), Some(2));
        assert_eq!(p.at(5, 5), Some(1));
        assert_eq!(p.at(90, 90), None);
    }

    #[test]
    fn dirty_boxes_join_and_fall_back_to_one() {
        let mut d: Dirty<3> = Dirty::default();
        assert!(d.all);
        d.clear();
        d.add(Rect::new(0, 0, 10, 10));
        d.add(Rect::new(5, 5, 10, 10));
        assert_eq!(d.boxes(), &[Rect::new(0, 0, 15, 15)]);
        d.add(Rect::new(100, 100, 4, 4));
        d.add(Rect::new(200, 0, 4, 4));
        d.add(Rect::new(300, 300, 4, 4));
        assert_eq!(d.boxes().len(), 1, "joined into one");
        assert!(d.area(640, 400) < 640 * 400);
    }

    #[test]
    fn a_sprite_is_drawn_once_and_copied() {
        let mut s: Sprite<8, 8> = Sprite::default();
        s.make(|p| p.rect(2, 2, 4, 4, 0x123456));
        assert!(s.ready);
        assert_eq!(s.px[3][3], 0x123456);
        assert_eq!(s.px[0][0], CLEAR);
        let mut c = Count { rects: 0, area: 0 };
        s.show(&mut c, 10, 10);
        assert_eq!(c.area, 16, "only the drawn pixels are copied");
    }

    #[test]
    fn voxel_hills_are_the_same_every_time_and_near_hides_far() {
        let a: Terrain<64> = Terrain::hills(22, 90);
        let b: Terrain<64> = Terrain::hills(22, 90);
        assert!(a.h == b.h);
        let (lo, hi) = a.h.iter().flatten().fold((255u8, 0u8), |(l, h), &v| (l.min(v), h.max(v)));
        assert_eq!((lo, hi), (0, 255));
        let mut c = Count { rects: 0, area: 0 };
        let cols = a.draw(&mut c, (0, 0, 320, 60), (0, 0), 300, 80, 12, 160, &[1, 2, 3]);
        assert!(cols > 0);
        assert!(c.area <= 320 * 60, "never more than every pixel once");
    }

    #[test]
    fn blocks_and_tiles_draw() {
        let g = Iso::new(256, 20, 320, 150);
        let mut c = Count { rects: 0, area: 0 };
        g.tile(&mut c, 0, 0, 1);
        g.block(&mut c, 512, 512, 256, 256, 0x808080);
        assert!(c.rects > 20);
        assert_eq!(shade(0xFFFFFF, 0), 0xFFFFFF);
        assert!(shade(0xFFFFFF, 2) < 0xFFFFFF);
    }
    #[test]
    fn keyed_copy_with_simd_matches_the_plain_one() {
        let src: [u32; 11] = [1, CLEAR, 3, 4, CLEAR, CLEAR, 7, 8, 9, CLEAR, 11];
        let mut a = [0xAAu32; 11];
        let mut b = [0xAAu32; 11];
        blit_keyed(&mut a, &src);
        blit_keyed_plain(&mut b, &src);
        assert_eq!(a, b);
        assert_eq!(a[1], 0xAA);
        assert_eq!(a[10], 11);
        assert_ne!(simd(), Simd::None);
    }
}
