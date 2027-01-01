//! The letters of a TrueType font as pictures (step 1602): their widths,
//! their outlines, a rasteriser with 256 levels of grey, and a smaller
//! copy of the font with only the letters a PDF needs.
//!
//! All in integers: a font unit times `scale` is 1/256 of a pixel times
//! 65536. Bold and slanted letters are made from the regular ones when
//! the family has no file of its own for them.
//!
//! Inspired by: TrueType (Apple, 1991), Compugraphic fonts of AmigaOS 2.0
//! (1990), signed-area rasterising (Raph Levien's font-rs, 2015).

use crate::{be16, be32, Font};

fn i16at(b: &[u8], at: usize) -> i32 {
    be16(b, at).unwrap_or(0) as i16 as i32
}

/// The numbers and tables needed to draw, found once for each font.
#[derive(Clone, Copy)]
pub struct Face<'a> {
    pub font: Font<'a>,
    glyf: &'a [u8],
    loca: &'a [u8],
    hmtx: &'a [u8],
    long: bool,
    metrics: usize,
    /// Units in the height of the letters, and how far the font goes over
    /// and under the line.
    pub em: i32,
    pub up: i32,
    pub down: i32,
    /// How high the small letters, the capitals and `d` are.
    zones: [i32; 3],
}

/// A part of an outline, in 1/256 of a pixel; y goes up.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    Move(i32, i32),
    Line(i32, i32),
    /// Over a control point.
    Curve(i32, i32, i32, i32),
}

/// How a letter is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Cut {
    /// The size in 1/64 of a pixel.
    pub size: u32,
    pub bold: bool,
    pub slant: bool,
    /// Where in a pixel it begins: 0 to 3 quarters.
    pub part: u8,
    /// Heights moved to whole pixels: for small letters on the screen.
    pub fit: bool,
}

/// Where a picture of a letter goes: its box from the line's start.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Shape {
    pub x: i32,
    /// From the line up to its top.
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl<'a> Face<'a> {
    /// `None` when the font has no TrueType outlines (CFF, bitmaps).
    pub fn new(font: Font<'a>) -> Option<Face<'a>> {
        let head = font.table(b"head")?;
        let hhea = font.table(b"hhea")?;
        let em = be16(head, 18)? as i32;
        let (mut up, mut down) = (i16at(hhea, 4), -i16at(hhea, 6));
        if up + down < em / 2 {
            (up, down) = (em * 4 / 5, em / 5);
        }
        let mut face = Face {
            font,
            glyf: font.table(b"glyf")?,
            loca: font.table(b"loca")?,
            hmtx: font.table(b"hmtx")?,
            long: be16(head, 50)? != 0,
            metrics: (be16(hhea, 34)? as usize).max(1),
            em: em.max(16),
            up,
            down,
            zones: [0; 3],
        };
        for (k, ch) in ['x', 'H', 'd'].into_iter().enumerate() {
            face.zones[k] = face.data(font.glyph(ch)).map_or(0, |d| i16at(d, 8));
        }
        Some(face)
    }

    /// A height in font units as 1/256 of a pixel, with the line, the small
    /// letters and the capitals on whole pixels; the small rise of round
    /// letters over them is left out.
    fn fitted(&self, y: i32, num: i64) -> i32 {
        let plain = |v: i32| (v as i64 * num / self.em as i64) as i32;
        let near = self.em / 36;
        if (-near..=0).contains(&y) {
            return 0;
        }
        if y < 0 {
            return plain(y);
        }
        let (mut from, mut at) = (0, 0);
        for z in self.zones {
            if z <= from {
                continue;
            }
            let to = (plain(z) + 128) & !255;
            if (z..=z + near).contains(&y) {
                return to;
            }
            if y < z {
                return at + ((y - from) as i64 * (to - at) as i64 / (z - from) as i64) as i32;
            }
            (from, at) = (z, to);
        }
        at + plain(y - from)
    }

    /// How far the next letter is, in font units.
    pub fn advance(&self, glyph: u16) -> i32 {
        be16(self.hmtx, 4 * (glyph as usize).min(self.metrics - 1)).unwrap_or(0) as i32
    }

    fn data(&self, glyph: u16) -> Option<&'a [u8]> {
        let g = glyph as usize;
        let (a, e) = if self.long {
            (be32(self.loca, 4 * g)? as usize, be32(self.loca, 4 * g + 4)? as usize)
        } else {
            (2 * be16(self.loca, 2 * g)? as usize, 2 * be16(self.loca, 2 * g + 2)? as usize)
        };
        self.glyf.get(a..e).filter(|d| d.len() > 10)
    }

    /// The outline in font units.
    pub fn outline(&self, glyph: u16, f: &mut dyn FnMut(Part)) {
        self.walk(glyph, &|x, y| (x, y), 0, f);
    }

    fn walk(&self, glyph: u16, at: &dyn Fn(i32, i32) -> (i32, i32), deep: u8, f: &mut dyn FnMut(Part)) {
        let Some(d) = self.data(glyph) else { return };
        let n = i16at(d, 0);
        if n < 0 {
            if deep < 5 {
                self.compound(d, at, deep, f);
            }
            return;
        }
        let n = n as usize;
        let points = if n == 0 { 0 } else { be16(d, 10 + 2 * (n - 1)).unwrap_or(0) as usize + 1 };
        let skip = be16(d, 10 + 2 * n).unwrap_or(0) as usize;
        let flags = 12 + 2 * n + skip;
        // Where the x and y begin: the flags are read once for that.
        let (mut p, mut k, mut xs) = (flags, 0, 0usize);
        while k < points {
            let Some(&g) = d.get(p) else { return };
            p += 1;
            let mut many = 1;
            if g & 8 != 0 {
                many += d.get(p).copied().unwrap_or(0) as usize;
                p += 1;
            }
            xs += many.min(points - k) * if g & 2 != 0 { 1 } else { 2 * (g & 16 == 0) as usize };
            k += many;
        }
        let (mut px, mut py) = (p, p + xs);
        let (mut fp, mut many, mut flag) = (flags, 0u8, 0u8);
        let (mut x, mut y) = (0i32, 0i32);
        let mut next = || -> (i32, i32, bool) {
            if many == 0 {
                flag = d.get(fp).copied().unwrap_or(0);
                fp += 1;
                if flag & 8 != 0 {
                    many = d.get(fp).copied().unwrap_or(0);
                    fp += 1;
                }
            } else {
                many -= 1;
            }
            let step = |p: &mut usize, short: u8, same: u8| {
                if flag & short != 0 {
                    let v = d.get(*p).copied().unwrap_or(0) as i32;
                    *p += 1;
                    if flag & same != 0 {
                        v
                    } else {
                        -v
                    }
                } else if flag & same != 0 {
                    0
                } else {
                    *p += 2;
                    i16at(d, *p - 2)
                }
            };
            x += step(&mut px, 2, 16);
            y += step(&mut py, 4, 32);
            (x, y, flag & 1 != 0)
        };
        let mut first = 0;
        for c in 0..n {
            let end = be16(d, 10 + 2 * c).unwrap_or(0) as usize;
            if end < first || end >= points {
                return;
            }
            let mid = |a: (i32, i32), b: (i32, i32)| ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            // The start is a point on the line; when the first is not one,
            // it is drawn at the end.
            let mut start: Option<(i32, i32)> = None;
            let mut held: Option<(i32, i32)> = None;
            let mut lead: Option<(i32, i32)> = None;
            let put = |p: Part, f: &mut dyn FnMut(Part)| {
                f(match p {
                    Part::Move(x, y) => {
                        let (x, y) = at(x, y);
                        Part::Move(x, y)
                    }
                    Part::Line(x, y) => {
                        let (x, y) = at(x, y);
                        Part::Line(x, y)
                    }
                    Part::Curve(a, b, x, y) => {
                        let ((a, b), (x, y)) = (at(a, b), at(x, y));
                        Part::Curve(a, b, x, y)
                    }
                })
            };
            for _ in first..=end {
                let (x, y, on) = next();
                let p = (x, y);
                let Some(_) = start else {
                    if on {
                        start = Some(p);
                        put(Part::Move(x, y), f);
                    } else if let Some(l) = lead {
                        let m = mid(l, p);
                        start = Some(m);
                        put(Part::Move(m.0, m.1), f);
                        held = Some(p);
                    } else {
                        lead = Some(p);
                    }
                    continue;
                };
                match (held, on) {
                    (None, true) => put(Part::Line(x, y), f),
                    (Some(h), true) => {
                        put(Part::Curve(h.0, h.1, x, y), f);
                        held = None;
                    }
                    (None, false) => held = Some(p),
                    (Some(h), false) => {
                        let m = mid(h, p);
                        put(Part::Curve(h.0, h.1, m.0, m.1), f);
                        held = Some(p);
                    }
                }
            }
            if let Some(s) = start {
                if let Some(l) = lead {
                    if let Some(h) = held {
                        let m = mid(h, l);
                        put(Part::Curve(h.0, h.1, m.0, m.1), f);
                    }
                    held = Some(l);
                }
                match held {
                    Some(h) => put(Part::Curve(h.0, h.1, s.0, s.1), f),
                    None => put(Part::Line(s.0, s.1), f),
                }
            }
            first = end + 1;
        }
    }

    /// A letter made of others: `č` is a `c` and its mark.
    fn compound(&self, d: &[u8], at: &dyn Fn(i32, i32) -> (i32, i32), deep: u8, f: &mut dyn FnMut(Part)) {
        parts(d, &mut |glyph, m, (dx, dy)| {
            self.walk(
                glyph,
                &|x, y| at(((m[0] * x + m[2] * y) >> 14) + dx, ((m[1] * x + m[3] * y) >> 14) + dy),
                deep + 1,
                f,
            );
        });
    }

    /// The outline in 1/256 of a pixel, as `cut` says.
    fn cut(&self, glyph: u16, cut: Cut, f: &mut dyn FnMut(Part)) {
        // size/64 pixels for `em` units: 4 * size / em in 1/256.
        let (num, em) = (cut.size as i64 * 4, self.em as i64);
        let shift = cut.part as i32 * 64;
        self.walk(
            glyph,
            &|x, y| {
                let x = if cut.slant { x as i64 * 1024 + y as i64 * 213 } else { x as i64 * 1024 };
                let up = if cut.fit { self.fitted(y, num) } else { (y as i64 * num / em) as i32 };
                ((x * num / em / 1024) as i32 + shift, up)
            },
            0,
            f,
        );
    }

    /// Draws a letter into `out` (`w` by `h` of its shape, a byte each) and
    /// says where it goes. `room` is scratch of at least `(w + 2) * h`.
    /// `None`: it does not fit.
    pub fn draw(&self, glyph: u16, cut: Cut, room: &mut [i32], out: &mut [u8]) -> Option<Shape> {
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        self.cut(glyph, cut, &mut |p| {
            let mut see = |x: i32, y: i32| {
                (x0, x1) = (x0.min(x), x1.max(x));
                (y0, y1) = (y0.min(y), y1.max(y));
            };
            match p {
                Part::Move(x, y) | Part::Line(x, y) => see(x, y),
                Part::Curve(a, b, x, y) => {
                    see(a, b);
                    see(x, y);
                }
            }
        });
        if x0 > x1 {
            return Some(Shape::default());
        }
        // Bold: the letter again a little further right.
        let fat = if cut.bold { (cut.size as i32 / 8).max(110) } else { 0 };
        let (px, py) = (x0 >> 8, (y1 + 255) >> 8);
        let w = ((x1 + fat + 255) >> 8) - px + 1;
        let h = py - (y0 >> 8);
        let wide = (w + 2) as usize;
        let cells = wide * h.max(0) as usize;
        if w <= 0 || h <= 0 || cells > room.len() || (w * h) as usize > out.len() {
            return None;
        }
        let room = &mut room[..cells];
        room.fill(0);
        let mut pen = Lines { room, wide, h, x: 0, y: 0 };
        self.cut(glyph, cut, &mut |p| {
            let to = |x: i32, y: i32| (x - px * 256, py * 256 - y);
            match p {
                Part::Move(x, y) => (pen.x, pen.y) = to(x, y),
                Part::Line(x, y) => {
                    let (x, y) = to(x, y);
                    pen.line(x, y);
                }
                Part::Curve(a, b, x, y) => {
                    let ((ax, ay), (x, y)) = (to(a, b), to(x, y));
                    let (sx, sy) = (pen.x, pen.y);
                    // As many pieces as the bend needs.
                    let bend = (sx - 2 * ax + x).abs() + (sy - 2 * ay + y).abs();
                    let n = (2 + (bend as u32 / 24).isqrt() as i64).min(16);
                    for i in 1..=n {
                        let j = n - i;
                        let at = |s: i32, c: i32, e: i32| {
                            ((s as i64 * j * j + 2 * c as i64 * i * j + e as i64 * i * i) / (n * n)) as i32
                        };
                        pen.line(at(sx, ax, x), at(sy, ay, y));
                    }
                }
            }
        });
        for r in 0..h as usize {
            let row = &mut out[r * w as usize..(r + 1) * w as usize];
            let mut sum = 0i32;
            for (c, o) in row.iter_mut().enumerate() {
                sum += pen.room[r * wide + c];
                *o = ((sum.abs() + 128) >> 8).min(255) as u8;
            }
            if fat > 0 {
                fatten(row, fat);
            }
        }
        Some(Shape { x: px, y: py, w, h })
    }
}

/// Each pixel as dark as the darkest under a pen `fat` (1/256 pixel) wide.
fn fatten(row: &mut [u8], fat: i32) {
    let (whole, rest) = ((fat >> 8) as usize, fat & 255);
    for c in (0..row.len()).rev() {
        let mut v = row[c] as i32;
        for k in 1..=whole.min(c) {
            v = v.max(row[c - k] as i32);
        }
        if c > whole {
            // The edge: what the pen's last part brings, over the rest.
            let more = row[c - whole - 1] as i32 * rest / 256;
            v = v.max((v + more).min(255) * (more > 0) as i32);
        }
        row[c] = v as u8;
    }
}

/// Lines as signed areas: each pixel gets how much of it lies right of the
/// line, and a sum along the row gives the inside. 65536 is a whole pixel.
struct Lines<'b> {
    room: &'b mut [i32],
    wide: usize,
    h: i32,
    x: i32,
    y: i32,
}

impl Lines<'_> {
    fn line(&mut self, x: i32, y: i32) {
        let (sx, sy) = (self.x, self.y);
        (self.x, self.y) = (x, y);
        if sy == y {
            return;
        }
        let (dir, x0, y0, x1, y1) = if sy < y { (1, sx, sy, x, y) } else { (-1, x, y, sx, sy) };
        let at = |yy: i32| x0 as i64 + (x1 - x0) as i64 * (yy - y0) as i64 / (y1 - y0) as i64;
        let mut row = y0 >> 8;
        while row <= (y1 - 1) >> 8 {
            if row >= 0 && row < self.h {
                let (a, b) = (y0.max(row * 256), y1.min(row * 256 + 256));
                let dy = (b - a) * dir;
                let (xa, xb) = (at(a) as i32, at(b) as i32);
                self.span(row as usize, xa.min(xb).max(0), xa.max(xb).max(0), dy);
            }
            row += 1;
        }
    }

    /// `dy` of a row's height between `xa` and `xb`.
    fn span(&mut self, row: usize, xa: i32, xb: i32, dy: i32) {
        let (ca, cb) = (xa >> 8, xb >> 8);
        let base = row * self.wide;
        let last = self.wide - 2;
        let mut put = |c: i32, d: i32, mid: i32| {
            // `mid`: twice the distance of its middle from the pixel's left.
            let c = (c as usize).min(last);
            let right = d * (512 - mid) / 2;
            self.room[base + c] += right;
            self.room[base + c + 1] += d * 256 - right;
        };
        if ca == cb {
            return put(ca, dy, (xa & 255) + (xb & 255));
        }
        let whole = xb - xa;
        let mut done = 0;
        for c in ca..=cb {
            let (l, r) = (xa.max(c * 256), xb.min(c * 256 + 256));
            let upto = dy as i64 * (r - xa) as i64 / whole as i64;
            put(c, upto as i32 - done, l + r - 2 * c * 256);
            done = upto as i32;
        }
    }
}

/// The parts of a compound letter: glyph, matrix, move.
fn parts(d: &[u8], f: &mut dyn FnMut(u16, [i32; 4], (i32, i32))) {
    let mut p = 10;
    for _ in 0..16 {
        let (Some(flag), Some(glyph)) = (be16(d, p), be16(d, p + 2)) else { return };
        p += 4;
        let (dx, dy) = if flag & 1 != 0 {
            p += 4;
            (i16at(d, p - 4), i16at(d, p - 2))
        } else {
            p += 2;
            let b = |k: usize| d.get(k).copied().unwrap_or(0) as i8 as i32;
            (b(p - 2), b(p - 1))
        };
        let mut m = [1 << 14, 0, 0, 1 << 14];
        if flag & 8 != 0 {
            (m[0], m[3]) = (i16at(d, p), i16at(d, p));
            p += 2;
        } else if flag & 0x40 != 0 {
            (m[0], m[3]) = (i16at(d, p), i16at(d, p + 2));
            p += 4;
        } else if flag & 0x80 != 0 {
            m = [i16at(d, p), i16at(d, p + 2), i16at(d, p + 4), i16at(d, p + 6)];
            p += 8;
        }
        f(glyph, m, if flag & 2 != 0 { (dx, dy) } else { (0, 0) });
        if flag & 0x20 == 0 {
            return;
        }
    }
}

/// Which glyphs a document uses.
pub struct Used(pub [u32; 2048]);

impl Used {
    pub const NEW: Used = Used([0; 2048]);
    pub fn add(&mut self, g: u16) {
        self.0[g as usize / 32] |= 1 << (g % 32);
    }
    pub fn has(&self, g: u16) -> bool {
        self.0[g as usize / 32] >> (g % 32) & 1 != 0
    }
}

/// A copy of the font with only the outlines of `used` (and of the letters
/// those are made of), for a PDF; glyphs keep their numbers. How long it
/// is, `None` when it does not fit in `out`.
pub fn subset(face: &Face, used: &mut Used, out: &mut [u8]) -> Option<usize> {
    let glyphs = face.font.glyphs;
    used.add(0);
    for _ in 0..4 {
        for g in 0..glyphs {
            if let Some(d) = face.data(g).filter(|d| used.has(g) && i16at(d, 0) < 0) {
                parts(d, &mut |p, _, _| used.add(p));
            }
        }
    }
    let last = (0..glyphs).rev().find(|g| used.has(*g)).unwrap_or(0) as usize;
    const TABLES: [&[u8; 4]; 9] = [b"cvt ", b"fpgm", b"glyf", b"head", b"hhea", b"hmtx", b"loca", b"maxp", b"prep"];
    let there = |t: &&&[u8; 4]| face.font.table(t).is_some();
    let count = TABLES.iter().filter(there).count();
    let mut n = 12 + 16 * count;
    fn put(out: &mut [u8], at: usize, b: &[u8]) -> Option<()> {
        out.get_mut(at..at + b.len())?.copy_from_slice(b);
        Some(())
    }
    put(out, 0, &[0, 1, 0, 0])?;
    put(out, 4, &(count as u16).to_be_bytes())?;
    let top = 1u16 << (15 - (count as u16).leading_zeros());
    put(out, 6, &(top * 16).to_be_bytes())?;
    put(out, 8, &(top.trailing_zeros() as u16).to_be_bytes())?;
    put(out, 10, &(count as u16 * 16 - top * 16).to_be_bytes())?;
    for (k, tag) in TABLES.iter().filter(there).enumerate() {
        let from = n;
        match *tag {
            b"glyf" => {
                for g in 0..=last {
                    if let Some(d) = face.data(g as u16).filter(|_| used.has(g as u16)) {
                        put(out, n, d)?;
                        n += d.len().next_multiple_of(4);
                    }
                }
            }
            b"loca" => {
                let mut at = 0u32;
                for g in 0..=last {
                    put(out, n, &at.to_be_bytes())?;
                    n += 4;
                    if let Some(d) = face.data(g as u16).filter(|_| used.has(g as u16)) {
                        at += d.len().next_multiple_of(4) as u32;
                    }
                }
                put(out, n, &at.to_be_bytes())?;
                n += 4;
            }
            b"hmtx" => {
                for g in 0..=last {
                    put(out, n, &(face.advance(g as u16) as u16).to_be_bytes())?;
                    put(out, n + 2, &[0, 0])?;
                    n += 4;
                }
            }
            _ => {
                let d = face.font.table(tag)?;
                put(out, n, d)?;
                let many = (last as u16 + 1).to_be_bytes();
                match *tag {
                    b"head" => {
                        put(out, n + 8, &[0; 4])?;
                        put(out, n + 50, &[0, 1])?;
                    }
                    b"hhea" => put(out, n + 34, &many)?,
                    b"maxp" => put(out, n + 4, &many)?,
                    _ => {}
                }
                n += d.len();
            }
        }
        let len = n - from;
        while n % 4 != 0 {
            put(out, n, &[0])?;
            n += 1;
        }
        let sum =
            out[from..n].chunks(4).fold(0u32, |s, c| s.wrapping_add(u32::from_be_bytes([c[0], c[1], c[2], c[3]])));
        let rec = 12 + 16 * k;
        put(out, rec, *tag)?;
        put(out, rec + 4, &sum.to_be_bytes())?;
        put(out, rec + 8, &(from as u32).to_be_bytes())?;
        put(out, rec + 12, &(len as u32).to_be_bytes())?;
    }
    Some(n)
}
