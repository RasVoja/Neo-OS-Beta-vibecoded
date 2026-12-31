//! neo-3dgui.library (alias 3dgui.library), the first software part (step
//! 1630, the start of 799, docs/ACHIEVEMENTS.md section 11.2): 3D scenes of
//! filled, flat polygons, drawn by the processor.
//!
//! - an `Eye`: a place, a heading, a view on the screen;
//! - polygons cut at the near plane and filled by rows (`Eye::poly`);
//! - solids: boxes turned and tipped any way, eight-sided gems, balls as
//!   discs; the sides turned away are left out, each side gets its light
//!   from the sun, and far things sink into haze;
//! - `Depth3`: far solids first (each solid is convex, so whole solids can
//!   be sorted, as the flat-shaded games did).
//!
//! Whole numbers only: Neo's programs run without the FPU's help, and the
//! same scene gives the same picture on every PC. The map: x goes east, y
//! south, z up; heading 0 looks east and grows to the right, `TURN` steps
//! a full turn. A length of 256 is a tile of the arena, about two metres.
//!
//! Drawing goes through `neo_25dgui::Paint`, so a window, a counter or a
//! test's picture can be under it, and later the graphics card (steps 1255
//! to 1257). Library-shaped (option C): a static crate, no state, no
//! memory allocator.
//!
//! Inspired by: Elite (BBC Micro, 1984), Starglider 2 (Argonaut, Amiga,
//! 1988), Trex Warrior (Thalion, Amiga, 1991), miniGL (3dfx, 1996).

#![cfg_attr(not(test), no_std)]

pub use neo_25dgui::Paint;

pub const NAME: &str = "neo-3dgui.library";
pub const ALIAS: &str = "3dgui.library";
pub const VERSION: &str = "0.1";

/// Steps of a full turn.
pub const TURN: i32 = 4096;
/// `sin` and `cos` are in units of this.
pub const ONE: i32 = 1 << 14;

/// A quarter of the sine, by its series in whole numbers.
const QUARTER: [i16; 1025] = {
    let mut t = [0i16; 1025];
    let mut i = 0;
    while i <= 1024 {
        // pi / 2 in 1 / 2^28 parts, times i / 1024.
        let x = 421_657_428i64 * i as i64 / 1024;
        let q = (x * x) >> 28;
        let one = 1i64 << 28;
        let mut s = one - q / 110;
        s = one - ((q * s) >> 28) / 72;
        s = one - ((q * s) >> 28) / 42;
        s = one - ((q * s) >> 28) / 20;
        s = one - ((q * s) >> 28) / 6;
        t[i] = ((((x * s) >> 28) + (1 << 13)) >> 14) as i16;
        i += 1;
    }
    t
};

pub fn sin(a: i32) -> i32 {
    let a = a & (TURN - 1);
    let (half, k) = (a >> 11, (a & 2047) as usize);
    let v = QUARTER[if k <= 1024 { k } else { 2048 - k }] as i32;
    if half == 0 {
        v
    } else {
        -v
    }
}
pub fn cos(a: i32) -> i32 {
    sin(a + 1024)
}

/// The heading of (x, y), 0 .. TURN - 1 (within a sixth of a degree).
pub fn heading(x: i32, y: i32) -> i32 {
    let (ax, ay) = (x.unsigned_abs() as i64, y.unsigned_abs() as i64);
    if ax == 0 && ay == 0 {
        return 0;
    }
    let (lo, hi) = if ax < ay { (ax, ay) } else { (ay, ax) };
    // atan(t) = 512 t + 178 t (1 - t) of these steps.
    let t = lo * 16384 / hi;
    let eighth = ((512 * t + (178 * t >> 14) * (16384 - t)) >> 14) as i32;
    let first = if ax >= ay { eighth } else { 1024 - eighth };
    let a = match (x < 0, y < 0) {
        (false, false) => first,
        (true, false) => 2048 - first,
        (true, true) => 2048 + first,
        (false, true) => 4096 - first,
    };
    a & (TURN - 1)
}

/// From heading `a` to `b` the short way, -2048 .. 2047.
pub fn turn_to(a: i32, b: i32) -> i32 {
    ((b - a + 2048) & (TURN - 1)) - 2048
}

/// The colour `c` with `light` 0 to 256 of its brightness.
pub fn lit(c: u32, light: i32) -> u32 {
    let l = light.clamp(0, 256) as u32;
    ((c & 0xFF00FF) * l >> 8 & 0xFF00FF) | ((c & 0x00FF00) * l >> 8 & 0x00FF00)
}

/// `a` with `t` / 256 of `b`.
pub fn mix(a: u32, b: u32, t: i32) -> u32 {
    let t = t.clamp(0, 256) as u32;
    let rb = ((a & 0xFF00FF) * (256 - t) + (b & 0xFF00FF) * t) >> 8 & 0xFF00FF;
    let g = ((a & 0x00FF00) * (256 - t) + (b & 0x00FF00) * t) >> 8 & 0x00FF00;
    rb | g
}

pub type P3 = [i32; 3];

/// Places seen from the eye are 16 times finer than the map's.
const FINE: i32 = 4;
const NEAR: i32 = 24 << FINE;
/// The most corners a polygon may have.
pub const CORNERS: usize = 8;
/// The most rows a view may have.
const ROWS: usize = 1200;

/// Where the scene is seen from, and where on the screen it goes.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub at: P3,
    pub heading: i32,
    /// x, y, w, h on the screen.
    pub view: (i32, i32, i32, i32),
    /// The row of the horizon.
    pub horizon: i32,
    /// Pixels a thing one unit wide has at one unit away (the lens).
    pub focal: i32,
    /// Where the sun is, a direction of length `ONE`.
    pub sun: P3,
    /// Far things take this colour, wholly at `far`.
    pub haze: u32,
    pub far: i32,
}

/// The sides a box is drawn with: the top, and the light of the rest.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub at: P3,
    /// Half its size along its own axes.
    pub half: P3,
    pub heading: i32,
    /// Tipped over its own side axis (a fallen lamp, a tumbling piece).
    pub tip: i32,
    pub colour: u32,
}

impl Eye {
    /// `p` as (right, up, ahead), in the finer units.
    pub fn see(&self, p: P3) -> P3 {
        let (s, c) = (sin(self.heading), cos(self.heading));
        let (dx, dy) = (p[0] - self.at[0], p[1] - self.at[1]);
        [(dy * c - dx * s) >> (14 - FINE), (p[2] - self.at[2]) << FINE, (dx * c + dy * s) >> (14 - FINE)]
    }

    /// How far ahead `p` is, in the map's units.
    pub fn ahead(&self, p: P3) -> i32 {
        self.see(p)[2] >> FINE
    }

    /// Where `p` is on the screen and how large a unit is there (in
    /// 1 / 256 pixels), if it is ahead.
    pub fn project(&self, p: P3) -> Option<(i32, i32, i32)> {
        let v = self.see(p);
        if v[2] < NEAR {
            return None;
        }
        let (x, y) = self.flat(v);
        Some((x >> 8, y >> 8, ((self.focal as i64) << (8 + FINE)) as i32 / v[2]))
    }

    /// A seen point (ahead of NEAR) on the screen, in 1 / 256 pixels.
    fn flat(&self, v: P3) -> (i32, i32) {
        let f = self.focal as i64 * 256;
        let lim = |n: i64| n.clamp(-(1 << 29), 1 << 29) as i32;
        let (x, _, w, _) = self.view;
        (
            lim(v[0] as i64 * f / v[2] as i64) + (x + w / 2) * 256,
            self.horizon * 256 - lim(v[1] as i64 * f / v[2] as i64),
        )
    }

    /// `c` in the haze of `ahead`.
    pub fn hazed(&self, c: u32, ahead: i32) -> u32 {
        if self.far <= 0 {
            return c;
        }
        mix(c, self.haze, (ahead.max(0) as i64 * 200 / self.far as i64).min(200) as i32)
    }

    /// A flat polygon, its corners in order (any winding), in one colour.
    pub fn poly(&self, p: &mut dyn Paint, corners: &[P3], c: u32) {
        let mut seen = [[0i32; 3]; CORNERS];
        let n = corners.len().min(CORNERS);
        for (s, &q) in seen.iter_mut().zip(corners) {
            *s = self.see(q);
        }
        // What lies nearer than NEAR is cut off.
        let mut out = [(0i32, 0i32); CORNERS + 1];
        let mut m = 0;
        for i in 0..n {
            let (a, b) = (seen[i], seen[(i + 1) % n]);
            if a[2] >= NEAR {
                out[m] = self.flat(a);
                m += 1;
            }
            if (a[2] >= NEAR) != (b[2] >= NEAR) && m <= CORNERS {
                let t = |k: usize| {
                    (a[k] as i64 + (b[k] as i64 - a[k] as i64) * (NEAR - a[2]) as i64 / (b[2] - a[2]) as i64) as i32
                };
                out[m] = self.flat([t(0), t(1), NEAR]);
                m += 1;
            }
            if m > CORNERS {
                break;
            }
        }
        if m >= 3 {
            fill(p, self.view, &out[..m], c);
        }
    }

    /// A line of the scene (a rail, a tracer), `thick` units wide.
    pub fn line(&self, p: &mut dyn Paint, a: P3, b: P3, thick: i32, c: u32) {
        let (mut a, mut b) = (self.see(a), self.see(b));
        if a[2] < b[2] {
            core::mem::swap(&mut a, &mut b);
        }
        if a[2] < NEAR {
            return;
        }
        if b[2] < NEAR {
            for k in 0..2 {
                b[k] = (a[k] as i64 + (b[k] as i64 - a[k] as i64) * (a[2] - NEAR) as i64 / (a[2] - b[2]) as i64) as i32;
            }
            b[2] = NEAR;
        }
        let wide = |v: P3| ((thick << FINE) as i64 * self.focal as i64 * 128 / v[2] as i64) as i32;
        let ((ax, ay), (bx, by)) = (self.flat(a), self.flat(b));
        let (wa, wb) = (wide(a).max(128), wide(b).max(128));
        // A strip across the way the line goes on the screen.
        if (bx - ax).abs() > (by - ay).abs() {
            fill(p, self.view, &[(ax, ay - wa), (bx, by - wb), (bx, by + wb), (ax, ay + wa)], c);
        } else {
            fill(p, self.view, &[(ax - wa, ay), (bx - wb, by), (bx + wb, by), (ax + wa, ay)], c);
        }
    }

    /// A ball, as a disc with a lighter spot toward the sun.
    pub fn ball(&self, p: &mut dyn Paint, at: P3, r: i32, c: u32) {
        let Some((x, y, k)) = self.project(at) else { return };
        let r = (r as i64 * k as i64 >> 8).clamp(1, 400) as i32;
        let (vx, vy, vw, vh) = self.view;
        if x + r < vx || x - r >= vx + vw || y + r < vy || y - r >= vy + vh {
            return;
        }
        let c = self.hazed(c, self.ahead(at));
        p.disc(x, y, r, lit(c, 190));
        if r >= 3 {
            let s = turn_to(self.heading, heading(self.sun[0], self.sun[1]));
            let dx = if (0..2048).contains(&s) { r / 4 } else { -r / 4 };
            p.disc(x + dx, y - r / 5, r * 7 / 10, c);
        }
    }

    /// A box turned by its heading and tipped over.
    pub fn solid(&self, p: &mut dyn Paint, s: &Solid) {
        let (sh, ch, st, ct) = (sin(s.heading), cos(s.heading), sin(s.tip), cos(s.tip));
        // Its own axes: ahead, to the side, up.
        let axes: [P3; 3] = [[ch * ct / ONE, sh * ct / ONE, -st], [-sh, ch, 0], [ch * st / ONE, sh * st / ONE, ct]];
        let away = self.ahead(s.at);
        let to_eye = [self.at[0] - s.at[0], self.at[1] - s.at[1], self.at[2] - s.at[2]];
        for k in 0..3 {
            let n = axes[k];
            let side = dot(n, to_eye) / ONE as i64;
            if side.abs() <= s.half[k] as i64 {
                continue;
            }
            let sign = if side > 0 { 1 } else { -1 };
            let light = 150 + sign * (dot(n, self.sun) / ONE as i64) as i32 * 106 / ONE;
            let (u, v) = ((k + 1) % 3, (k + 2) % 3);
            let corner = |a: i32, b: i32| {
                let mut q = s.at;
                for (i, q) in q.iter_mut().enumerate() {
                    *q += (n[i] * s.half[k] * sign + axes[u][i] * s.half[u] * a + axes[v][i] * s.half[v] * b) / ONE;
                }
                q
            };
            let c = self.hazed(lit(s.colour, light), away);
            self.poly(p, &[corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)], c);
        }
    }

    /// A patch on the side of a box (a window, a rib, a stripe): the side
    /// out along axis `k` (0 ahead, 1 the side, 2 the top), `sign` 1 or -1;
    /// the patch in sixteenths of the other two halves. Draws nothing when
    /// that side is turned away, so call it right after `solid`.
    pub fn decal(
        &self,
        p: &mut dyn Paint,
        s: &Solid,
        (k, sign): (usize, i32),
        (u0, v0, u1, v1): (i32, i32, i32, i32),
        c: u32,
    ) {
        let axes = axes(s.heading, s.tip);
        let n = axes[k];
        let to_eye = [self.at[0] - s.at[0], self.at[1] - s.at[1], self.at[2] - s.at[2]];
        if dot(n, to_eye) / ONE as i64 * sign as i64 <= s.half[k] as i64 {
            return;
        }
        // Its own axes in the order ahead, side, up without `k`.
        let (u, v) = [(1, 2), (0, 2), (0, 1)][k];
        let corner = |a: i32, b: i32| {
            let mut q = s.at;
            for (i, q) in q.iter_mut().enumerate() {
                *q +=
                    (n[i] * s.half[k] * sign + axes[u][i] / 16 * s.half[u] * a + axes[v][i] / 16 * s.half[v] * b) / ONE;
            }
            q
        };
        self.poly(
            p,
            &[corner(u0, v0), corner(u1, v0), corner(u1, v1), corner(u0, v1)],
            self.hazed(c, self.ahead(s.at)),
        );
    }

    /// A flat eight-cornered patch on the floor (a shadow, a mark).
    pub fn patch(&self, p: &mut dyn Paint, at: P3, r: i32, c: u32) {
        let mut q = [at; 8];
        for (k, q) in q.iter_mut().enumerate() {
            let a = 256 + k as i32 * 512;
            q[0] += cos(a) * r / ONE;
            q[1] += sin(a) * r / ONE;
        }
        self.poly(p, &q, c);
    }

    /// An eight-sided gem, `r` wide and `h` high from its middle.
    pub fn gem(&self, p: &mut dyn Paint, at: P3, (r, h): (i32, i32), turn: i32, c: u32) {
        let away = self.ahead(at);
        let ring = |k: i32| [at[0] + cos(turn + k * 1024) * r / ONE, at[1] + sin(turn + k * 1024) * r / ONE, at[2]];
        for up in [-1, 1] {
            let tip = [at[0], at[1], at[2] + up * h];
            for k in 0..4 {
                // The side between two corners of the ring.
                let a = turn + k * 1024 + 512;
                let (nx, ny) = (cos(a), sin(a));
                // Its slope: out by h, up by r * cos 45.
                let (out, rise) = (h, up * r * 181 / 256);
                let face = [at[0] + nx * r / ONE / 2, at[1] + ny * r / ONE / 2, at[2] + up * h / 3];
                let eye = [self.at[0] - face[0], self.at[1] - face[1], self.at[2] - face[2]];
                let see = (nx as i64 * eye[0] as i64 + ny as i64 * eye[1] as i64) / ONE as i64 * out as i64
                    + eye[2] as i64 * rise as i64;
                if see <= 0 {
                    continue;
                }
                let len = isqrt((out * out + rise * rise) as u32).max(1) as i32;
                let flat = ((nx as i64 * self.sun[0] as i64 + ny as i64 * self.sun[1] as i64) / ONE as i64) as i32;
                let light = 150 + (flat * out / len + self.sun[2] * rise / len) * 106 / ONE;
                self.poly(p, &[ring(k), ring(k + 1), tip], self.hazed(lit(c, light), away));
            }
        }
    }
}

/// A solid's own axes: ahead, to the side, up.
pub fn axes(heading: i32, tip: i32) -> [P3; 3] {
    let (sh, ch, st, ct) = (sin(heading), cos(heading), sin(tip), cos(tip));
    [[ch * ct / ONE, sh * ct / ONE, -st], [-sh, ch, 0], [ch * st / ONE, sh * st / ONE, ct]]
}

fn dot(a: P3, b: P3) -> i64 {
    a[0] as i64 * b[0] as i64 + a[1] as i64 * b[1] as i64 + a[2] as i64 * b[2] as i64
}

pub fn isqrt(v: u32) -> u32 {
    let mut r = 0u32;
    let mut bit = 1u32 << 30;
    let mut v = v;
    while bit > v {
        bit >>= 2;
    }
    while bit != 0 {
        if v >= r + bit {
            v -= r + bit;
            r = (r >> 1) + bit;
        } else {
            r >>= 1;
        }
        bit >>= 2;
    }
    r
}

/// Fills a convex polygon, its corners in 1 / 256 pixels, inside `view`.
/// Rows with the same ends go out as one rectangle.
pub fn fill(p: &mut dyn Paint, view: (i32, i32, i32, i32), at: &[(i32, i32)], c: u32) {
    let (vx, vy, vw, vh) = view;
    let vh = vh.min(ROWS as i32);
    let (mut top, mut bottom) = (i32::MAX, i32::MIN);
    for &(_, y) in at {
        top = top.min(y);
        bottom = bottom.max(y);
    }
    // A row is in when its middle is.
    let y0 = ((top + 127) >> 8).max(vy);
    let y1 = ((bottom + 127) >> 8).min(vy + vh);
    if y0 >= y1 {
        return;
    }
    let mut left = [i32::MAX; ROWS];
    let mut right = [i32::MIN; ROWS];
    for i in 0..at.len() {
        let (mut a, mut b) = (at[i], at[(i + 1) % at.len()]);
        if a.1 > b.1 {
            core::mem::swap(&mut a, &mut b);
        }
        let (from, to) = (((a.1 + 127) >> 8).max(y0), ((b.1 + 127) >> 8).min(y1));
        if from >= to {
            continue;
        }
        let step = ((b.0 as i64 - a.0 as i64) << 16) / (b.1 - a.1) as i64;
        let mut x = ((a.0 as i64) << 16) + step * ((from << 8) + 128 - a.1) as i64;
        for y in from..to {
            let k = (y - y0) as usize;
            let v = (x >> 16) as i32;
            left[k] = left[k].min(v);
            right[k] = right[k].max(v);
            x += step << 8;
        }
    }
    let ends = |k: usize| (((left[k] + 127) >> 8).max(vx), ((right[k] + 127) >> 8).min(vx + vw));
    let n = (y1 - y0) as usize;
    let mut k = 0;
    while k < n {
        let (a, b) = ends(k);
        let mut e = k + 1;
        while e < n && ends(e) == (a, b) {
            e += 1;
        }
        if left[k] != i32::MAX && a < b {
            p.rect(a, y0 + k as i32, b - a, (e - k) as i32, c);
        }
        k = e;
    }
}

/// Things to draw, the far ones first; `N` at most.
pub struct Depth3<T: Copy, const N: usize> {
    list: [(i32, T); N],
    n: usize,
}
impl<T: Copy, const N: usize> Depth3<T, N> {
    pub fn new(fill: T) -> Self {
        Depth3 { list: [(0, fill); N], n: 0 }
    }
    pub fn add(&mut self, ahead: i32, t: T) {
        if self.n < N {
            self.list[self.n] = (ahead, t);
            self.n += 1;
        }
    }
    pub fn sort(&mut self) {
        self.list[..self.n].sort_unstable_by(|a, b| b.0.cmp(&a.0));
    }
    pub fn items(&self) -> impl Iterator<Item = T> + '_ {
        self.list[..self.n].iter().map(|x| x.1)
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small picture to draw into.
    struct Pic {
        px: Vec<u32>,
    }
    const W: i32 = 200;
    const H: i32 = 120;
    impl Pic {
        fn new() -> Pic {
            Pic { px: vec![0; (W * H) as usize] }
        }
        fn at(&self, x: i32, y: i32) -> u32 {
            self.px[(y * W + x) as usize]
        }
        fn count(&self, c: u32) -> usize {
            self.px.iter().filter(|&&p| p == c).count()
        }
    }
    impl Paint for Pic {
        fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
            assert!(x >= 0 && y >= 0 && x + w <= W && y + h <= H, "outside the view: {x} {y} {w} {h}");
            for yy in y..y + h {
                for xx in x..x + w {
                    self.px[(yy * W + xx) as usize] = c;
                }
            }
        }
        fn disc(&mut self, _: i32, _: i32, _: i32, _: u32) {}
        fn line(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32) {}
        fn text(&mut self, _: i32, _: i32, _: &str, _: i32, _: u32) -> i32 {
            0
        }
    }

    fn eye() -> Eye {
        Eye {
            at: [0, 0, 100],
            heading: 0,
            view: (0, 0, W, H),
            horizon: H / 2,
            focal: 100,
            sun: [0, 0, ONE],
            haze: 0,
            far: 0,
        }
    }

    #[test]
    fn sine_and_heading() {
        for a in 0..TURN {
            let f = (a as f64 / TURN as f64 * std::f64::consts::TAU).sin() * ONE as f64;
            assert!((sin(a) as f64 - f).abs() < 2.0, "{a}: {} {f}", sin(a));
            assert!(turn_to(a, heading(cos(a), sin(a))).abs() <= 3, "{a} {}", heading(cos(a), sin(a)));
        }
        assert_eq!((turn_to(10, 4090), turn_to(4090, 10), turn_to(0, 1024)), (-16, 16, 1024));
    }

    #[test]
    fn a_wall_is_where_it_should_be() {
        // 1000 ahead, 200 wide, from z 0 to 200, the eye at its middle.
        let mut p = Pic::new();
        eye().poly(&mut p, &[[1000, -100, 0], [1000, 100, 0], [1000, 100, 200], [1000, -100, 200]], 7);
        // 100 / 1000 * 100 = 10 pixels each way.
        assert_eq!(p.count(7), 400);
        assert_eq!((p.at(90, 50), p.at(109, 69), p.at(89, 60), p.at(100, 49)), (7, 7, 0, 0));
        // To the right on the map (south) is to the right on the screen.
        let mut p = Pic::new();
        eye().poly(&mut p, &[[1000, 300, 90], [1000, 400, 90], [1000, 400, 110], [1000, 300, 110]], 7);
        assert_eq!((p.at(135, 60), p.at(65, 60)), (7, 0));
    }

    #[test]
    fn near_things_are_cut_not_turned_over() {
        // A floor from behind the eye to far ahead fills below the horizon.
        let mut p = Pic::new();
        let e = eye();
        e.poly(&mut p, &[[-500, -9000, 0], [9000, -9000, 0], [9000, 9000, 0], [-500, 9000, 0]], 5);
        assert_eq!((p.at(100, 100), p.at(100, 119), p.at(100, 58)), (5, 5, 0));
        // All behind: nothing.
        let mut p = Pic::new();
        e.poly(&mut p, &[[-500, -10, 0], [-400, 10, 0], [-400, 0, 90]], 5);
        assert_eq!(p.count(5), 0);
    }

    #[test]
    fn a_box_shows_only_what_faces_you() {
        let mut p = Pic::new();
        let mut e = eye();
        e.at[2] = 300;
        let s = Solid { at: [800, 0, 100], half: [100, 100, 100], heading: 0, tip: 0, colour: 0x808080 };
        e.solid(&mut p, &s);
        let mut seen: Vec<u32> = p.px.iter().copied().filter(|&c| c != 0).collect();
        seen.sort();
        seen.dedup();
        // The top (lit) and the front.
        assert_eq!(seen, vec![lit(0x808080, 150), lit(0x808080, 256)]);
        // Turned on every side and tipped, it never draws outside.
        for a in (0..TURN).step_by(97) {
            e.solid(&mut p, &Solid { heading: a, tip: a * 3, at: [60 + a / 40, 40, 200], ..s });
            e.gem(&mut p, [200, a / 20, 250], (90, 120), a, 0xFF8800);
            e.line(&mut p, [-100, a, 0], [900, -a, 300], 6, 0x00FF00);
        }
    }

    #[test]
    fn far_first() {
        let mut d: Depth3<u8, 4> = Depth3::new(0);
        for (z, t) in [(5, 1), (90, 2), (40, 3), (41, 4), (1, 5)] {
            d.add(z, t);
        }
        d.sort();
        assert_eq!(d.items().collect::<Vec<_>>(), [2, 4, 3, 1]);
        assert_eq!((d.len(), d.is_empty()), (4, false));
    }

    #[test]
    fn colours() {
        assert_eq!((lit(0xFF8040, 256), lit(0xFF8040, 128), lit(0xFFFFFF, -9)), (0xFF8040, 0x7F4020, 0));
        assert_eq!((mix(0x000000, 0xFFFFFF, 256), mix(0x102030, 0, 0)), (0xFFFFFF, 0x102030));
    }
}
