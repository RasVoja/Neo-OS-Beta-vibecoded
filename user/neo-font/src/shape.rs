//! Letters side by side (step 1687): pairs that stand closer (kerning),
//! letters that grow together (fi, fl) and the shapes of a language, so
//! the Serbian italic г д п т are Serbian ones. Read from the font's own
//! GPOS and GSUB tables (and from the old `kern`), nothing is allocated.
//!
//! Only what Latin and Cyrillic need: single, ligature and pair lookups.
//! Rules that look at the letters around (chained context) are left out.
//!
//! Inspired by: OpenType (Microsoft and Adobe, 1996), HarfBuzz (2006).

use crate::{be16, be32, Font};

/// A feature's tables: where each is, and the lookup it belongs to.
#[derive(Clone, Copy)]
struct Parts {
    at: [(u32, u16); 24],
    n: usize,
}

const NONE: Parts = Parts { at: [(0, 0); 24], n: 0 };

#[derive(Clone, Copy)]
pub struct Shaper<'a> {
    gsub: &'a [u8],
    gpos: &'a [u8],
    old: &'a [u8],
    kern: Parts,
    grow: Parts,
    serbian: Parts,
}

/// The place two bytes at `at` point to, from `from`.
fn off(b: &[u8], from: usize, at: usize) -> Option<usize> {
    be16(b, at).map(|o| from + o as usize)
}

/// Where a letter is in a coverage table.
fn covered(b: &[u8], at: usize, g: u16) -> Option<usize> {
    let n = be16(b, at + 2)? as usize;
    let (mut lo, mut hi) = (0, n);
    let ranges = be16(b, at)? == 2;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let r = at + 4 + mid * if ranges { 6 } else { 2 };
        let (a, z) = (be16(b, r)?, if ranges { be16(b, r + 2)? } else { be16(b, r)? });
        if g < a {
            hi = mid;
        } else if g > z {
            lo = mid + 1;
        } else {
            return Some(if ranges { be16(b, r + 4)? as usize + (g - a) as usize } else { mid });
        }
    }
    None
}

/// A letter's class; 0 for all that are not named.
fn class(b: &[u8], at: usize, g: u16) -> Option<usize> {
    if be16(b, at)? == 1 {
        let k = (g as usize).checked_sub(be16(b, at + 2)? as usize);
        let n = be16(b, at + 4)? as usize;
        return Some(k.filter(|k| *k < n).and_then(|k| be16(b, at + 6 + 2 * k)).unwrap_or(0) as usize);
    }
    let (mut lo, mut hi) = (0, be16(b, at + 2)? as usize);
    while lo < hi {
        let mid = (lo + hi) / 2;
        let r = at + 4 + 6 * mid;
        if g < be16(b, r)? {
            hi = mid;
        } else if g > be16(b, r + 2)? {
            lo = mid + 1;
        } else {
            return Some(be16(b, r + 4)? as usize);
        }
    }
    Some(0)
}

impl Parts {
    /// The tables of `feature` for these scripts (`None`: any language, or
    /// only the one named), of lookups of this kind.
    fn find(b: &[u8], feature: &[u8; 4], scripts: &[&[u8; 4]], lang: Option<&[u8; 4]>, kind: u16, ext: u16) -> Parts {
        let mut p = NONE;
        let _ = p.fill(b, feature, scripts, lang, kind, ext);
        p
    }

    fn fill(
        &mut self,
        b: &[u8],
        feature: &[u8; 4],
        scripts: &[&[u8; 4]],
        lang: Option<&[u8; 4]>,
        kind: u16,
        ext: u16,
    ) -> Option<()> {
        let (list, features) = (off(b, 0, 4)?, off(b, 0, 6)?);
        for k in 0..be16(b, list)? as usize {
            let r = list + 2 + 6 * k;
            if !scripts.iter().any(|s| b.get(r..r + 4) == Some(&s[..])) {
                continue;
            }
            let script = off(b, list, r + 4)?;
            let mut at = (lang.is_none() && be16(b, script)? != 0).then(|| off(b, script, script)).flatten();
            for l in 0..be16(b, script + 2)? as usize {
                let r = script + 4 + 6 * l;
                if lang.is_some_and(|w| b.get(r..r + 4) == Some(&w[..])) {
                    at = off(b, script, r + 4);
                }
            }
            let Some(at) = at else { continue };
            for i in 0..be16(b, at + 4)? as usize {
                let r = features + 2 + 6 * be16(b, at + 6 + 2 * i)? as usize;
                if b.get(r..r + 4) == Some(&feature[..]) {
                    self.lookups(b, off(b, features, r + 4)?, kind, ext);
                }
            }
        }
        Some(())
    }

    fn lookups(&mut self, b: &[u8], feature: usize, kind: u16, ext: u16) -> Option<()> {
        let list = off(b, 0, 8)?;
        for i in 0..be16(b, feature + 2)? as usize {
            let id = be16(b, feature + 4 + 2 * i)?;
            if self.at[..self.n].iter().any(|p| p.1 == id) {
                continue;
            }
            let look = off(b, list, list + 2 + 2 * id as usize)?;
            let is = be16(b, look)?;
            for s in 0..be16(b, look + 4)? as usize {
                let mut at = off(b, look, look + 6 + 2 * s)?;
                let mut real = is;
                if is == ext {
                    real = be16(b, at + 2)?;
                    at += be32(b, at + 4)? as usize;
                }
                if real == kind && self.n < self.at.len() {
                    self.at[self.n] = (at as u32, id);
                    self.n += 1;
                }
            }
        }
        Some(())
    }

    fn all(&self) -> &[(u32, u16)] {
        &self.at[..self.n]
    }
}

/// The next letter's distance in a record of a pair.
fn value(b: &[u8], at: usize, format: u16) -> i32 {
    if format & 4 == 0 {
        return 0;
    }
    be16(b, at + 2 * (format & 3).count_ones() as usize).unwrap_or(0) as i16 as i32
}

impl<'a> Shaper<'a> {
    pub fn new(font: &Font<'a>) -> Shaper<'a> {
        let gsub = font.table(b"GSUB").unwrap_or(&[]);
        let gpos = font.table(b"GPOS").unwrap_or(&[]);
        // A font for code keeps every sign apart.
        let code = font.table(b"post").and_then(|p| be32(p, 12)).is_some_and(|v| v != 0);
        let any: [&[u8; 4]; 3] = [b"latn", b"cyrl", b"DFLT"];
        let kern = if code { NONE } else { Parts::find(gpos, b"kern", &any, None, 2, 9) };
        Shaper {
            gsub,
            gpos,
            old: if kern.n > 0 || code { &[] } else { font.table(b"kern").unwrap_or(&[]) },
            kern,
            grow: if code { NONE } else { Parts::find(gsub, b"liga", &any, None, 4, 7) },
            serbian: Parts::find(gsub, b"locl", &[b"cyrl"], Some(b"SRB "), 1, 7),
        }
    }

    /// Whether the font says anything about letters side by side.
    pub fn has(&self) -> (bool, bool, bool) {
        (self.kern.n > 0 || !self.old.is_empty(), self.grow.n > 0, self.serbian.n > 0)
    }

    /// The Serbian shape of a Cyrillic letter, or the letter.
    pub fn serbian(&self, g: u16) -> u16 {
        let b = self.gsub;
        for (at, _) in self.serbian.all() {
            let at = *at as usize;
            let to = || {
                let k = covered(b, off(b, at, at + 2)?, g)?;
                match be16(b, at)? {
                    1 => Some(g.wrapping_add(be16(b, at + 4)?)),
                    _ => be16(b, at + 6 + 2 * k),
                }
            };
            if let Some(n) = to() {
                return n;
            }
        }
        g
    }

    /// The letter that `g` begin with when grown together, and how many.
    pub fn grown(&self, g: &[u16]) -> Option<(u16, usize)> {
        let b = self.gsub;
        for (at, _) in self.grow.all() {
            let at = *at as usize;
            let Some(k) = covered(b, off(b, at, at + 2)?, *g.first()?) else { continue };
            let set = off(b, at, at + 6 + 2 * k)?;
            for i in 0..be16(b, set)? as usize {
                let l = off(b, set, set + 2 + 2 * i)?;
                let n = be16(b, l + 2)? as usize;
                if (2..=g.len()).contains(&n) && (1..n).all(|j| be16(b, l + 2 + 2 * j) == Some(g[j])) {
                    return Some((be16(b, l)?, n));
                }
            }
        }
        None
    }

    /// How much further the letter after `a` stands when it is `z`, in
    /// font units: mostly less than nothing.
    pub fn pair(&self, a: u16, z: u16) -> i32 {
        if self.kern.n == 0 {
            return self.old_pair(a, z).unwrap_or(0);
        }
        let (mut sum, mut done) = (0, u16::MAX);
        for (at, id) in self.kern.all() {
            if *id == done {
                continue;
            }
            if let Some(v) = self.pair_in(*at as usize, a, z) {
                (sum, done) = (sum + v, *id);
            }
        }
        sum
    }

    fn pair_in(&self, at: usize, a: u16, z: u16) -> Option<i32> {
        let b = self.gpos;
        let k = covered(b, off(b, at, at + 2)?, a)?;
        let (f1, f2) = (be16(b, at + 4)?, be16(b, at + 6)?);
        let size = 2 * (f1.count_ones() + f2.count_ones()) as usize;
        if be16(b, at)? == 1 {
            let set = off(b, at, at + 10 + 2 * k)?;
            let (mut lo, mut hi) = (0, be16(b, set)? as usize);
            while lo < hi {
                let mid = (lo + hi) / 2;
                let r = set + 2 + mid * (2 + size);
                match be16(b, r)?.cmp(&z) {
                    core::cmp::Ordering::Less => lo = mid + 1,
                    core::cmp::Ordering::Greater => hi = mid,
                    core::cmp::Ordering::Equal => return Some(value(b, r + 2, f1)),
                }
            }
            return None;
        }
        let (c1, c2) = (class(b, off(b, at, at + 8)?, a)?, class(b, off(b, at, at + 10)?, z)?);
        let (n1, n2) = (be16(b, at + 12)? as usize, be16(b, at + 14)? as usize);
        (c1 < n1 && c2 < n2).then(|| value(b, at + 16 + size * (c1 * n2 + c2), f1))
    }

    /// The pairs of a font from before 1996.
    fn old_pair(&self, a: u16, z: u16) -> Option<i32> {
        let b = self.old;
        if be16(b, 0)? != 0 || be16(b, 2)? == 0 || be16(b, 8)? >> 8 != 0 {
            return None;
        }
        let want = (a as u32) << 16 | z as u32;
        let (mut lo, mut hi) = (0, be16(b, 10)? as usize);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let r = 18 + 6 * mid;
            match be32(b, r)?.cmp(&want) {
                core::cmp::Ordering::Less => lo = mid + 1,
                core::cmp::Ordering::Greater => hi = mid,
                core::cmp::Ordering::Equal => return be16(b, r + 4).map(|v| v as i16 as i32),
            }
        }
        None
    }
}
