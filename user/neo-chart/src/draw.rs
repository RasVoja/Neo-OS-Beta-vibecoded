//! Where everything in a chart goes. Shapes in 1/16 of a pixel, words in
//! pixels; who draws them is the `Pen`.

use crate::{say, Chart, Kind, COLS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Middle,
    Right,
}

pub trait Pen {
    /// A filled shape, its corners in 1/16 of a pixel.
    fn area(&mut self, at: &[(i32, i32)], colour: u32);
    /// Words that stand on `y` and begin, have their middle or end at `x`.
    fn text(&mut self, t: &str, at: (i32, i32), side: Side, size: i32, bold: bool, colour: u32);
    fn wide(&self, t: &str, size: i32) -> i32;
}

const INK: u32 = 0x202020;
const SOFT: u32 = 0x5C5C5C;
const GRID: u32 = 0xDCDCDC;
const PAGE: u32 = 0xFFFFFF;

/// The first is the look's own; the next five differ in lightness too, so
/// people who see red and green alike tell them apart (after Okabe and
/// Ito, 2008).
pub fn palette(accent: u32) -> [u32; 10] {
    [accent & 0xFFFFFF, 0xE69F00, 0x6FC9A8, 0xA83222, 0xA4C8F0, 0x595959, 0xE6D75A, 0xC97FB0, 0x125A46, 0xB0A090]
}

/// The sine of a degree in 1/65536.
const SINE: [i32; 91] = {
    let mut t = [0i32; 91];
    let mut k = 0;
    while k <= 90 {
        let x = k as f64 * core::f64::consts::PI / 180.0;
        let (mut term, mut sum, mut n) = (x, x, 1.0);
        while n < 12.0 {
            term *= -x * x / ((2.0 * n) * (2.0 * n + 1.0));
            sum += term;
            n += 1.0;
        }
        t[k] = (sum * 65536.0 + 0.5) as i32;
        k += 1;
    }
    t
};

/// The sine of an angle in 1/100 of a degree.
fn sine(a: i32) -> i32 {
    let a = a.rem_euclid(36000);
    let (minus, a) = (a >= 18000, a % 18000);
    let a = if a > 9000 { 18000 - a } else { a };
    let (d, f) = ((a / 100) as usize, a % 100);
    let v = SINE[d] + (SINE[(d + 1).min(90)] - SINE[d]) * f / 100;
    if minus {
        -v
    } else {
        v
    }
}

/// A number as words, kept on the stack.
struct Say([u8; 48], usize);

impl Say {
    fn of(v: i64, point: char) -> Say {
        let mut s = Say([0; 48], 0);
        say(v, point, true, &mut |t| s.push(t));
        s
    }
    fn push(&mut self, t: &str) {
        if let Some(to) = self.0.get_mut(self.1..self.1 + t.len()) {
            to.copy_from_slice(t.as_bytes());
            self.1 += t.len();
        }
    }
    fn get(&self) -> &str {
        core::str::from_utf8(&self.0[..self.1]).unwrap_or("")
    }
}

/// As much of a name as fits, with `…` when some is cut.
fn named(p: &mut dyn Pen, t: &str, room: i32, at: (i32, i32), side: Side, size: i32, colour: u32) {
    if p.wide(t, size) <= room {
        return p.text(t, at, side, size, false, colour);
    }
    let mut b = [0u8; 160];
    let mut n = 0;
    for c in t.chars() {
        let l = c.len_utf8();
        if n + l + 3 > b.len() {
            break;
        }
        c.encode_utf8(&mut b[n..]);
        "…".bytes().enumerate().for_each(|(k, x)| b[n + l + k] = x);
        if p.wide(core::str::from_utf8(&b[..n + l + 3]).unwrap_or(""), size) > room {
            break;
        }
        n += l;
    }
    "…".bytes().enumerate().for_each(|(k, x)| b[n + k] = x);
    p.text(core::str::from_utf8(&b[..n + 3]).unwrap_or("…"), at, side, size, false, colour);
}

fn slab(p: &mut dyn Pen, x: i32, y: i32, w: i32, h: i32, colour: u32) {
    let (x0, y0, x1, y1) = (x * 16, y * 16, (x + w) * 16, (y + h) * 16);
    p.area(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], colour);
}

/// A root in whole numbers.
fn root(v: i64) -> i64 {
    let mut x = v.max(1);
    loop {
        let y = (x + v / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// A straight piece of a line, `thick` in 1/16 of a pixel.
fn piece(p: &mut dyn Pen, a: (i32, i32), b: (i32, i32), thick: i32, colour: u32) {
    let (dx, dy) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    let long = root(dx * dx + dy * dy).max(1);
    let (nx, ny) = ((-dy * thick as i64 / 2 / long) as i32, (dx * thick as i64 / 2 / long) as i32);
    p.area(&[(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)], colour);
}

fn dot(p: &mut dyn Pen, (x, y): (i32, i32), r: i32, colour: u32) {
    let mut at = [(0, 0); 24];
    for (k, a) in at.iter_mut().enumerate() {
        let d = k as i32 * 1500;
        *a = (x + (sine(d + 9000) * r >> 16), y + (sine(d) * r >> 16));
    }
    p.area(&at, colour);
}

/// The least and greatest mark of the scale and the step between marks.
fn scale(lo: i64, hi: i64) -> (i64, i64, i64) {
    let (lo, hi) = (lo.min(0), hi.max(0).max(lo + 1));
    let raw = ((hi - lo) / 5).max(1);
    let mut ten = 1i64;
    while ten * 10 <= raw {
        ten *= 10;
    }
    let step = [1, 2, 5, 10].iter().map(|k| k * ten).find(|s| *s >= raw).unwrap_or(ten * 10);
    (lo.div_euclid(step) * step, (hi + step - 1).div_euclid(step) * step, step)
}

/// Draws the chart on `w` x `h` pixels; `point` is the decimal sign.
pub fn draw(c: &Chart, (w, h): (i32, i32), colours: &[u32], point: char, p: &mut dyn Pen) {
    slab(p, 0, 0, w, h, PAGE);
    let size = (h / 22).max(9);
    let edge = size;
    let mut top = edge;
    if !c.title.is_empty() {
        let big = size * 3 / 2;
        // A long title is smaller, never cut first.
        let fit = (big * (w - 2 * edge) / p.wide(c.title, big).max(1)).clamp(size, big);
        p.text(c.title, (w / 2, top + big * 9 / 10), Side::Middle, fit, true, INK);
        top += big + size;
    }
    if !c.any() {
        return;
    }
    let colour = |k: usize| colours.get(k % colours.len().max(1)).copied().unwrap_or(0);
    if c.kind == Kind::Pie {
        return pie(c, (w, h), top, size, &colour, point, p);
    }
    // Names of the columns, when there is more than one or it has a name.
    let cols = c.cols.clamp(1, COLS);
    if c.heads.iter().any(|h| !h.is_empty()) {
        let wide: i32 = c.heads[..cols].iter().map(|h| p.wide(h, size) + size * 5 / 2).sum();
        let mut x = ((w - wide) / 2).max(edge);
        for (k, head) in c.heads[..cols].iter().enumerate() {
            slab(p, x, top, size, size, colour(k));
            p.text(head, (x + size * 3 / 2, top + size * 9 / 10), Side::Left, size, false, INK);
            x += p.wide(head, size) + size * 5 / 2;
        }
        top += size * 2;
    }
    let all = || c.list().iter().flat_map(|r| r.v[..cols].iter().flatten().copied());
    let (lo, hi, step) = scale(all().min().unwrap_or(0), all().max().unwrap_or(0));
    let marks = || (0..).map(move |k| lo + k * step).take_while(move |v| *v <= hi);
    let n = c.n as i32;
    let few = n * cols as i32 <= 16;
    if c.kind == Kind::Bar {
        let names = c.list().iter().map(|r| p.wide(r.name, size)).max().unwrap_or(0).min(w / 3);
        let last = p.wide(Say::of(hi, point).get(), size);
        let (x0, x1, y1) = (edge + names + size / 2, w - edge - last, h - edge - size * 3 / 2);
        let at = |v: i64| x0 + ((v - lo) * (x1 - x0) as i64 / (hi - lo)) as i32;
        for v in marks() {
            slab(p, at(v), top, 1, y1 - top, if v == 0 { SOFT } else { GRID });
            p.text(Say::of(v, point).get(), (at(v), y1 + size * 5 / 4), Side::Middle, size * 9 / 10, false, SOFT);
        }
        let band = (y1 - top) / n;
        let thick = (band * 7 / 10 / cols as i32).clamp(1, size * 4);
        for (k, r) in c.list().iter().enumerate() {
            let mid = top + band * k as i32 + band / 2;
            named(p, r.name, names, (x0 - size / 2, mid + size / 3), Side::Right, size, INK);
            for (j, v) in r.v[..cols].iter().enumerate() {
                let Some(v) = *v else { continue };
                let y = mid - thick * cols as i32 / 2 + thick * j as i32;
                let (a, b) = (at(v.min(0)), at(v.max(0)));
                slab(p, a, y, (b - a).max(1), (thick - 1).max(1), colour(j));
                if few && thick >= size {
                    let (x, side) = if v < 0 { (a - size / 3, Side::Right) } else { (b + size / 3, Side::Left) };
                    p.text(Say::of(v, point).get(), (x, y + thick / 2 + size / 3), side, size * 9 / 10, false, INK);
                }
            }
        }
        return;
    }
    let side = marks().map(|v| p.wide(Say::of(v, point).get(), size * 9 / 10)).max().unwrap_or(0);
    let (x0, x1, y1) = (edge + side + size / 2, w - edge, h - edge - size * 3 / 2);
    top += size / 2;
    let at = |v: i64| y1 - ((v - lo) * (y1 - top) as i64 / (hi - lo)) as i32;
    for v in marks() {
        slab(p, x0, at(v), x1 - x0, 1, if v == 0 { SOFT } else { GRID });
        let say = Say::of(v, point);
        p.text(say.get(), (x0 - size / 2, at(v) + size / 3), Side::Right, size * 9 / 10, false, SOFT);
    }
    let band = (x1 - x0) / n;
    let middle = |k: usize| x0 + band * k as i32 + band / 2;
    // Every name, or every second, third… when they would touch.
    let widest = c.list().iter().map(|r| p.wide(r.name, size)).max().unwrap_or(0).min(size * 7);
    let skip = ((widest + size / 2) / band.max(1) + 1).min(n) as usize;
    for (k, r) in c.list().iter().enumerate().filter(|r| r.0 % skip == 0) {
        let room = band * skip as i32 - size / 3;
        named(p, r.name, room, (middle(k), y1 + size * 5 / 4), Side::Middle, size, INK);
    }
    let thick = (band * 7 / 10 / cols as i32).clamp(1, size * 5);
    for j in 0..cols {
        let mut before: Option<(i32, i32)> = None;
        for (k, r) in c.list().iter().enumerate() {
            let Some(v) = r.v[j] else {
                before = None;
                continue;
            };
            let say = Say::of(v, point);
            if c.kind == Kind::Line {
                let here = (middle(k) * 16, at(v) * 16);
                let falls = before.is_some_and(|b| b.1 < here.1);
                if let Some(b) = before {
                    piece(p, b, here, (size * 16 / 5).max(24), colour(j));
                }
                dot(p, here, (size * 16 / 4).max(32), colour(j));
                before = Some(here);
                if few && cols == 1 {
                    let y = if falls { at(v) + size * 3 / 2 } else { at(v) - size * 2 / 3 };
                    p.text(say.get(), (middle(k), y), Side::Middle, size * 9 / 10, false, INK);
                }
                continue;
            }
            let x = middle(k) - thick * cols as i32 / 2 + thick * j as i32;
            let (a, b) = (at(v.max(0)), at(v.min(0)));
            slab(p, x, a, (thick - 1).max(1), (b - a).max(1), colour(j));
            if few && p.wide(say.get(), size * 9 / 10) <= thick * 5 / 4 + size / 2 {
                let y = if v < 0 { b + size } else { a - size / 3 };
                p.text(say.get(), (x + thick / 2, y), Side::Middle, size * 9 / 10, false, INK);
            }
        }
    }
}

fn pie(
    c: &Chart,
    (w, h): (i32, i32),
    top: i32,
    size: i32,
    colour: &dyn Fn(usize) -> u32,
    point: char,
    p: &mut dyn Pen,
) {
    let parts = || c.list().iter().enumerate().filter_map(|(k, r)| r.v[0].filter(|v| *v > 0).map(|v| (k, r, v)));
    let sum: i64 = parts().map(|x| x.2).sum();
    // The words beside it need their room first; the circle keeps a fifth.
    let words =
        parts().map(|(_, r, v)| p.wide(r.name, size) + p.wide(Say::of(v, point).get(), size)).max().unwrap_or(0);
    let room = (w - words - size * 8 - p.wide("  (100 %)", size)) / 2;
    let r = ((h - top - size) / 2).min(w * 11 / 40).min(room.max(w / 5));
    let (cx, cy) = (size * 2 + r, top + (h - top - size) / 2);
    let (x, y) = (cx * 16, cy * 16);
    let edge = |a: i32, r: i32| {
        (x + ((sine(a) as i64 * r as i64) >> 16) as i32, y - ((sine(a + 9000) as i64 * r as i64) >> 16) as i32)
    };
    let mut done = 0i64;
    for (k, _, v) in parts() {
        let (a, b) = ((done * 36000 / sum) as i32, ((done + v) * 36000 / sum) as i32);
        done += v;
        // In pieces under half a turn, a corner every two degrees.
        let mut from = a;
        while from < b {
            let to = b.min(from + 9000);
            let mut at = [(x, y); 60];
            let mut n = 1;
            // Over the piece before it, so no seam shows.
            let mut d = if from > a { from - 200 } else { from };
            while d < to {
                at[n] = edge(d, r * 16);
                n += 1;
                d += 200;
            }
            at[n] = edge(to, r * 16);
            p.area(&at[..n + 1], colour(k));
            from = to;
        }
    }
    // White between the parts.
    if parts().count() > 1 {
        done = 0;
        for (_, _, v) in parts() {
            piece(p, (x, y), edge((done * 36000 / sum) as i32, r * 16 + 16), 32, PAGE);
            done += v;
        }
    }
    // What each colour is, how much and how many of a hundred.
    let n = parts().count() as i32;
    let left = cx + r + size * 2;
    let step = ((h - top - size) / n.max(1)).min(size * 2);
    let size = size.min(step * 9 / 10).max(8);
    let mut y = cy - step * n / 2;
    for (k, r, v) in parts() {
        slab(p, left, y + (step - size) / 2, size, size, colour(k));
        let mut say = Say::of(v, point);
        say.push("  (");
        let hundredths = (v * 1000 / sum + 5) / 10 * 100;
        say_into(&mut say, hundredths, point);
        say.push(" %)");
        let room = p.wide(say.get(), size);
        let line = y + step / 2 + size / 3;
        named(p, r.name, w - left - size * 5 / 2 - room - size, (left + size * 3 / 2, line), Side::Left, size, INK);
        p.text(say.get(), (w - size, line), Side::Right, size, false, SOFT);
        y += step;
    }
}

fn say_into(s: &mut Say, v: i64, point: char) {
    say(v, point, false, &mut |t| s.push(t));
}
