//! A sound as a list of its pieces (step 1749): what is cut, moved, faded
//! or made louder is only written down; the file stays as it is until the
//! user saves. So a two-hour tape opens at once and undo costs nothing.
//!
//! End user: cut, paste, fade, undo as far back as you like.
//! Power user: the list is plain text beside the file (`.talas`).
//!
//! Inspired by: the edit decision lists of Pro Tools (1991) and of film
//! cutting before it; Audacity's clips.

/// One piece: `len` frames of the file from `from`, or silence.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub from: u64,
    pub len: u64,
    pub silent: bool,
    /// Played from its end.
    pub back: bool,
    /// Loudness at its start and end, 1000 is as it is.
    pub loud: [u32; 2],
    /// Which chain of effects, 0 none.
    pub chain: u8,
}

impl Piece {
    pub const NONE: Piece = Piece { from: 0, len: 0, silent: false, back: false, loud: [1000; 2], chain: 0 };

    fn at(&self, off: u64) -> u32 {
        if self.len == 0 {
            return self.loud[0];
        }
        let (a, b) = (self.loud[0] as i64, self.loud[1] as i64);
        (a + (b - a) * off as i64 / self.len as i64) as u32
    }

    /// The part before `off` and the part from it.
    fn split(&self, off: u64) -> (Piece, Piece) {
        let (mut a, mut b) = (*self, *self);
        (a.len, b.len) = (off, self.len - off);
        if self.back {
            a.from += b.len;
        } else {
            b.from += off;
        }
        let mid = self.at(off);
        (a.loud[1], b.loud[0]) = (mid, mid);
        (a, b)
    }
}

/// The most pieces one sound has.
pub const MOST: usize = 2000;

pub struct Cuts<'a> {
    pub p: &'a mut [Piece],
    pub n: usize,
}

/// Why an edit did not happen: the list is full.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Full;

impl Cuts<'_> {
    pub fn all(&self) -> &[Piece] {
        &self.p[..self.n]
    }
    pub fn len(&self) -> u64 {
        self.all().iter().map(|p| p.len).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The whole file.
    pub fn whole(&mut self, len: u64) {
        self.p[0] = Piece { len, ..Piece::NONE };
        self.n = (len > 0) as usize;
    }

    /// Makes a border at `at`; the piece that starts there.
    fn border(&mut self, at: u64) -> Result<usize, Full> {
        let mut from = 0;
        for k in 0..self.n {
            if at <= from {
                return Ok(k);
            }
            let p = self.p[k];
            if at < from + p.len {
                if self.n == self.p.len() {
                    return Err(Full);
                }
                self.p.copy_within(k..self.n, k + 1);
                self.n += 1;
                (self.p[k], self.p[k + 1]) = p.split(at - from);
                return Ok(k + 1);
            }
            from += p.len;
        }
        Ok(self.n)
    }

    fn span(&mut self, a: u64, b: u64) -> Result<(usize, usize), Full> {
        if self.n + 2 > self.p.len() {
            return Err(Full);
        }
        let i = self.border(a)?;
        Ok((i, self.border(b.max(a))?))
    }

    /// The pieces from `a` to `b` into `to`; how many.
    pub fn copy(&mut self, a: u64, b: u64, to: &mut [Piece]) -> Result<usize, Full> {
        let (i, j) = self.span(a, b)?;
        if j - i > to.len() {
            return Err(Full);
        }
        to[..j - i].copy_from_slice(&self.p[i..j]);
        Ok(j - i)
    }

    pub fn cut(&mut self, a: u64, b: u64) -> Result<(), Full> {
        let (i, j) = self.span(a, b)?;
        self.p.copy_within(j..self.n, i);
        self.n -= j - i;
        Ok(())
    }

    /// Only from `a` to `b` stays.
    pub fn keep(&mut self, a: u64, b: u64) -> Result<(), Full> {
        let (i, j) = self.span(a, b)?;
        self.p.copy_within(i..j, 0);
        self.n = j - i;
        Ok(())
    }

    pub fn paste(&mut self, at: u64, what: &[Piece]) -> Result<(), Full> {
        if self.n + what.len() + 1 > self.p.len() {
            return Err(Full);
        }
        let i = self.border(at)?;
        self.p.copy_within(i..self.n, i + what.len());
        self.p[i..i + what.len()].copy_from_slice(what);
        self.n += what.len();
        Ok(())
    }

    /// Changes every piece from `a` to `b`; `f` gets where it starts and
    /// ends, counted from `a`.
    fn change(&mut self, a: u64, b: u64, mut f: impl FnMut(&mut Piece, u64, u64)) -> Result<(), Full> {
        let (i, j) = self.span(a, b)?;
        let mut at = 0;
        for p in &mut self.p[i..j] {
            f(p, at, at + p.len);
            at += p.len;
        }
        Ok(())
    }

    pub fn silence(&mut self, a: u64, b: u64) -> Result<(), Full> {
        self.change(a, b, |p, _, _| *p = Piece { len: p.len, silent: true, ..Piece::NONE })
    }

    /// Louder or quieter, 1000 is as it was; at most 20 times as loud.
    pub fn louder(&mut self, a: u64, b: u64, by: u32) -> Result<(), Full> {
        self.change(a, b, |p, _, _| p.loud = p.loud.map(|l| (l as u64 * by as u64 / 1000).min(20_000) as u32))
    }

    pub fn fade(&mut self, a: u64, b: u64, out: bool) -> Result<(), Full> {
        let all = b.saturating_sub(a).max(1);
        self.change(a, b, |p, s, e| {
            let at = |x: u64| {
                let up = x * 1000 / all;
                if out {
                    1000 - up
                } else {
                    up
                }
            };
            p.loud = [(p.loud[0] as u64 * at(s) / 1000) as u32, (p.loud[1] as u64 * at(e) / 1000) as u32];
        })
    }

    pub fn reverse(&mut self, a: u64, b: u64) -> Result<(), Full> {
        let (i, j) = self.span(a, b)?;
        self.p[i..j].reverse();
        for p in &mut self.p[i..j] {
            p.back = !p.back;
            p.loud.swap(0, 1);
        }
        Ok(())
    }

    /// The chain of effects from `a` to `b`, 0 takes it off.
    pub fn chain(&mut self, a: u64, b: u64, chain: u8) -> Result<(), Full> {
        self.change(a, b, |p, _, _| {
            if !p.silent {
                p.chain = chain;
            }
        })
    }

    /// The piece at `at` and how far into it.
    pub fn find(&self, at: u64) -> Option<(usize, u64)> {
        let mut from = 0;
        for (k, p) in self.all().iter().enumerate() {
            if at < from + p.len {
                return Some((k, at - from));
            }
            from += p.len;
        }
        None
    }

    /// The sound from `at` into `out` as far as one piece goes: how many
    /// frames and the piece's chain. `read` gives frames of the file.
    pub fn play(
        &self,
        at: u64,
        out: &mut [[i32; 2]],
        read: &mut dyn FnMut(u64, &mut [[i32; 2]]) -> usize,
    ) -> (usize, u8) {
        let Some((k, off)) = self.find(at) else { return (0, 0) };
        let p = &self.p[k];
        let n = (out.len() as u64).min(p.len - off) as usize;
        let out = &mut out[..n];
        let got = if p.silent {
            0
        } else if p.back {
            let from = p.from + (p.len - off - n as u64);
            let got = read(from, out);
            out[got..].fill([0; 2]);
            out.reverse();
            n
        } else {
            read(p.from + off, out)
        };
        out[got..].fill([0; 2]);
        if p.loud != [1000; 2] {
            for (i, f) in out[..got].iter_mut().enumerate() {
                let l = p.at(off + i as u64) as i64;
                *f = f.map(|v| (v as i64 * l / 1000).clamp(i32::MIN as i64, i32::MAX as i64) as i32);
            }
        }
        (n, p.chain)
    }

    /// Neighbours that are one piece of the file become one again.
    pub fn tidy(&mut self) {
        let mut to = 0;
        for k in 0..self.n {
            let p = self.p[k];
            if p.len == 0 {
                continue;
            }
            if to > 0 {
                let q = &mut self.p[to - 1];
                let flat = q.loud == p.loud && p.loud[0] == p.loud[1] && q.chain == p.chain;
                let next = if p.silent && q.silent {
                    true
                } else if p.silent || q.silent || p.back != q.back {
                    false
                } else if p.back {
                    p.from + p.len == q.from
                } else {
                    q.from + q.len == p.from
                };
                if flat && next {
                    if p.back {
                        q.from = p.from;
                    }
                    q.len += p.len;
                    continue;
                }
            }
            self.p[to] = p;
            to += 1;
        }
        self.n = to;
    }

    /// The list as text, a line a piece.
    pub fn write(&self, line: &mut dyn FnMut(core::fmt::Arguments)) {
        for p in self.all() {
            let (v, back) = (p.loud, if p.back { " back" } else { "" });
            if p.silent {
                line(format_args!("silence {}", p.len));
            } else if p.chain > 0 {
                line(format_args!("piece {} {} loud {} {} chain {}{}", p.from, p.len, v[0], v[1], p.chain, back));
            } else {
                line(format_args!("piece {} {} loud {} {}{}", p.from, p.len, v[0], v[1], back));
            }
        }
    }

    /// Takes one line of such a text; false when it is none, or reaches
    /// out of a file of `most` frames.
    pub fn read_line(&mut self, line: &str, most: u64) -> bool {
        let mut w = line.split_whitespace();
        let what = w.next().unwrap_or("");
        let num = |w: &mut core::str::SplitWhitespace| w.next().and_then(|x| x.parse::<u64>().ok());
        let mut p = Piece::NONE;
        match what {
            "silence" => {
                p.silent = true;
                p.len = num(&mut w).unwrap_or(0).min(1 << 40);
            }
            "piece" => {
                let (Some(from), Some(len)) = (num(&mut w), num(&mut w)) else { return false };
                if from.checked_add(len).is_none_or(|e| e > most) {
                    return false;
                }
                (p.from, p.len) = (from, len);
                while let Some(x) = w.next() {
                    match x {
                        "loud" => p.loud = [0; 2].map(|_| num(&mut w).unwrap_or(1000).min(20_000) as u32),
                        "chain" => p.chain = num(&mut w).unwrap_or(0) as u8,
                        "back" => p.back = true,
                        _ => return false,
                    }
                }
            }
            _ => return false,
        }
        if p.len == 0 || self.n == self.p.len() {
            return false;
        }
        self.p[self.n] = p;
        self.n += 1;
        true
    }
}

/// What was there before each edit, for undo and the History panel: whole
/// lists one after another; the oldest go when `room` is full.
pub struct History<'a> {
    pub room: &'a mut [Piece],
    /// Where each list starts, how many pieces, what was done (a number
    /// the program gives), and the mark of the effects then.
    pub steps: &'a mut [(u32, u32, u16)],
    pub n: usize,
    /// The step that is shown now.
    pub now: usize,
}

impl History<'_> {
    fn end(&self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.steps[n - 1].0 + self.steps[n - 1].1) as usize
        }
    }

    /// `c` is now so, after `what`; what was undone is forgotten.
    pub fn add(&mut self, c: &Cuts, what: u16) {
        self.n = (self.now + 1).min(self.n);
        while self.n > 1 && (self.n == self.steps.len() || self.end(self.n) + c.n > self.room.len()) {
            // The first list stays: it is the file as it was opened.
            let (from, gone) = (self.steps[1].0 as usize, self.steps[1].1);
            let end = self.end(self.n);
            self.room.copy_within(from + gone as usize..end, from);
            self.steps.copy_within(2..self.n, 1);
            self.n -= 1;
            for s in &mut self.steps[1..self.n] {
                s.0 -= gone;
            }
        }
        let at = self.end(self.n);
        if at + c.n > self.room.len() {
            return;
        }
        self.room[at..at + c.n].copy_from_slice(c.all());
        self.steps[self.n] = (at as u32, c.n as u32, what);
        self.now = self.n;
        self.n += 1;
    }

    /// Back or on to step `k`.
    pub fn go(&mut self, k: usize, c: &mut Cuts) -> bool {
        if k >= self.n {
            return false;
        }
        let (at, n) = (self.steps[k].0 as usize, self.steps[k].1 as usize);
        c.p[..n].copy_from_slice(&self.room[at..at + n]);
        c.n = n;
        self.now = k;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::{string::String, vec, vec::Vec};

    /// The file is 0, 1, 2…; what is heard, silence as -1.
    fn heard(c: &Cuts) -> Vec<i32> {
        let mut out = Vec::new();
        let mut at = 0;
        loop {
            let mut b = [[7i32; 2]; 3];
            let (n, _) = c.play(at, &mut b, &mut |from, o| {
                for (k, f) in o.iter_mut().enumerate() {
                    *f = [from as i32 + k as i32 + 1000; 2];
                }
                o.len()
            });
            if n == 0 {
                return out;
            }
            out.extend(b[..n].iter().map(|f| if f[0] == 0 { -1 } else { f[0] - 1000 }));
            at += n as u64;
        }
    }

    #[test]
    fn edits() {
        let mut p = vec![Piece::NONE; 40];
        let mut c = Cuts { p: &mut p, n: 0 };
        c.whole(10);
        c.cut(2, 5).unwrap();
        assert_eq!(heard(&c), [0, 1, 5, 6, 7, 8, 9]);
        let mut clip = [Piece::NONE; 8];
        let n = c.copy(1, 4, &mut clip).unwrap();
        c.paste(7, &clip[..n]).unwrap();
        assert_eq!(heard(&c), [0, 1, 5, 6, 7, 8, 9, 1, 5, 6]);
        c.reverse(0, 4).unwrap();
        assert_eq!(heard(&c), [6, 5, 1, 0, 7, 8, 9, 1, 5, 6]);
        c.cut(1, 2).unwrap();
        c.silence(0, 2).unwrap();
        assert_eq!(heard(&c), [-1, -1, 0, 7, 8, 9, 1, 5, 6]);
        c.keep(2, 6).unwrap();
        assert_eq!(heard(&c), [0, 7, 8, 9]);
        c.reverse(0, 4).unwrap();
        c.reverse(0, 4).unwrap();
        c.tidy();
        assert_eq!((heard(&c), c.n), (vec![0, 7, 8, 9], 2));
    }

    #[test]
    fn fades_and_text() {
        let mut p = vec![Piece::NONE; 40];
        let mut c = Cuts { p: &mut p, n: 0 };
        c.whole(100);
        c.cut(50, 60).unwrap();
        c.fade(0, 90, false).unwrap();
        c.chain(10, 20, 2).unwrap();
        assert_eq!(c.p[0].loud[0], 0);
        assert_eq!(c.p[c.n - 1].loud[1], 1000);
        let mut text = String::new();
        c.write(&mut |a| text += &std::format!("{a}\n"));
        let mut q = vec![Piece::NONE; 40];
        let mut d = Cuts { p: &mut q, n: 0 };
        for l in text.lines() {
            assert!(d.read_line(l, 100), "{l}");
        }
        assert_eq!(c.all(), d.all());
        assert!(!d.read_line("piece 50 51", 100) && !d.read_line("piece", 100) && !d.read_line("x", 100));
    }

    #[test]
    fn history_keeps_the_first() {
        let mut p = vec![Piece::NONE; 40];
        let mut c = Cuts { p: &mut p, n: 0 };
        let (mut room, mut steps) = (vec![Piece::NONE; 80], vec![(0, 0, 0); 100]);
        let mut h = History { room: &mut room, steps: &mut steps, n: 0, now: 0 };
        c.whole(1000);
        h.add(&c, 0);
        for k in 0..20 {
            c.cut(10 * k + 5, 10 * k + 6).unwrap();
            h.add(&c, 1 + k as u16);
            assert_eq!(h.now, h.n - 1);
        }
        assert_eq!(c.len(), 980);
        assert!(h.go(h.n - 2, &mut c));
        assert_eq!(c.len(), 981);
        c.cut(0, 1).unwrap();
        h.add(&c, 99);
        assert_eq!(h.steps[h.now].2, 99);
        assert!(h.go(0, &mut c));
        assert_eq!((c.len(), c.n), (1000, 1));
    }

    #[test]
    fn full_list() {
        let mut p = vec![Piece::NONE; 4];
        let mut c = Cuts { p: &mut p, n: 0 };
        c.whole(100);
        c.cut(10, 20).unwrap();
        c.cut(30, 40).unwrap();
        assert_eq!(c.cut(50, 60), Err(Full));
        assert_eq!(c.len(), 80);
    }
}
