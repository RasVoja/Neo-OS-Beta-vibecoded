//! Big documents (step 1660): the text in parts, so that a change, the
//! cursor and the screen cost the same in 300 pages as in one.
//!
//! - `Parts` knows where the text can be cut: before a block, about every
//!   kilobyte. A change reads only the blocks around it again.
//! - `Laid` keeps how far the pages are at the start of each part. After a
//!   change the parts are laid out from there on, only as far as needed,
//!   and stop as soon as everything below fits as it was; a page more or
//!   less just moves the numbers of the ones below.
//! - `Log` keeps every change as the piece taken out and the piece put in,
//!   so undo and redo need no copies of the text.
//!
//! The memory for all of it comes from the program.
//!
//! Inspired by: the piece table (J Strother Moore for the Bravo editor,
//! Xerox PARC, 1974), Word's background repagination (1991).

use crate::{blocks_in, Kind};

/// A part has this many bytes at least when it is made.
pub const LEAST: usize = 1024;

/// How many places `Parts` needs for `bytes` of text.
pub const fn room(bytes: usize) -> usize {
    2 * (bytes / LEAST + 64)
}

/// The parts of a text: where each begins.
pub struct Parts<'m> {
    /// The first half is the list, the second for work.
    at: &'m mut [u32],
    n: usize,
    len: usize,
    kind: Kind,
}

/// Parts `from..was` gave place to `from..now`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Change {
    pub from: usize,
    pub was: usize,
    pub now: usize,
}

impl<'m> Parts<'m> {
    pub fn new(room: &'m mut [u32]) -> Parts<'m> {
        let p = Parts { at: room, n: 1, len: 0, kind: Kind::Md };
        p.at[0] = 0;
        p
    }

    /// Cuts a whole text.
    pub fn cut(&mut self, t: &str, kind: Kind) {
        (self.kind, self.n, self.len) = (kind, 1, t.len());
        self.at[0] = 0;
        if kind == Kind::Html {
            // Tags open and close far apart: one part.
            return;
        }
        let most = self.at.len() / 2;
        let (at, n) = (&mut self.at, &mut self.n);
        crate::md::blocks_from(
            t,
            0,
            &mut |x| {
                if x - at[*n - 1] as usize >= LEAST && *n < most {
                    at[*n] = x as u32;
                    *n += 1;
                }
                false
            },
            &mut |_| {},
        );
    }

    pub fn count(&self) -> usize {
        self.n
    }

    /// Part `k`: from where to where.
    pub fn get(&self, k: usize) -> (usize, usize) {
        let k = k.min(self.n - 1);
        (self.at[k] as usize, if k + 1 < self.n { self.at[k + 1] as usize } else { self.len })
    }

    /// The part the place `at` is in.
    pub fn of(&self, at: usize) -> usize {
        self.at[..self.n].partition_point(|x| *x as usize <= at).max(1) - 1
    }

    /// The parts around `s..e`, one more on each side: enough of the text
    /// for a change there. Empty lines at the end stay out, so its last
    /// block ends as it does in the whole.
    pub fn around(&self, t: &str, s: usize, e: usize) -> (usize, usize) {
        let from = self.get(self.of(s.min(e)).saturating_sub(1)).0;
        let k = self.of(e.max(s)) + 2;
        if k >= self.n {
            return (from, self.len);
        }
        let to = self.at[k] as usize;
        (from, t[..to].trim_end_matches('\n').len().max(from))
    }

    /// The parts a place's block and its neighbours are in.
    pub fn near(&self, at: usize) -> (usize, usize) {
        let k = self.of(at);
        (self.get(k.saturating_sub(1)).0, self.get(k + 1).1)
    }

    /// `t` had `old` bytes at `a`, now it has `new` there.
    pub fn changed(&mut self, t: &str, a: usize, old: usize, new: usize) -> Change {
        self.len = t.len();
        if self.kind == Kind::Html {
            return Change { from: 0, was: 1, now: 1 };
        }
        // What is two parts up cannot see the change: a block ends by the
        // first two lines after it.
        let from = if t.starts_with("---") { 0 } else { self.of(a).saturating_sub(2) };
        let half = self.at.len() / 2;
        let (list, work) = self.at.split_at_mut(half);
        let count = self.n;
        let mut j = from + 1;
        let mut n = 0;
        let mut last = list[from] as usize;
        let mut met = false;
        crate::md::blocks_from(
            t,
            last,
            &mut |x| {
                // The old places: as they were before the change, moved
                // after it, gone inside.
                while j < count {
                    let p = list[j] as usize;
                    let now = if p <= a { p } else { (p + new).saturating_sub(old) };
                    if p > a && p < a + old || now < x {
                        j += 1;
                        continue;
                    }
                    if now == x {
                        if p > a {
                            met = true;
                            return true;
                        }
                        j += 1;
                        if n < work.len() {
                            work[n] = x as u32;
                            n += 1;
                        }
                        last = x;
                        return false;
                    }
                    break;
                }
                if x - last >= LEAST && n < work.len() {
                    work[n] = x as u32;
                    n += 1;
                    last = x;
                }
                false
            },
            &mut |_| {},
        );
        let was = if met { j } else { count };
        let now = from + 1 + n;
        let tail = count - was;
        if now + tail > half {
            // Many small parts have come together: cut afresh.
            self.cut(t, self.kind);
            return Change { from: 0, was: count, now: self.n };
        }
        for p in list[was..count].iter_mut() {
            *p = (*p as usize + new - old) as u32;
        }
        list.copy_within(was..count, now);
        list[from + 1..now].copy_from_slice(&work[..n]);
        self.n = now + tail;
        // The part before the first new place holds other words too.
        Change { from, was, now }
    }

    /// The block at `at`, by the parts around it alone.
    pub fn block(&self, t: &str, at: usize) -> crate::Block {
        crate::block_in(t, self.kind, self.near(at), at)
    }

    /// Calls `f` with the blocks of the parts that `s..=e` touches.
    pub fn blocks(&self, t: &str, s: usize, e: usize, f: &mut dyn FnMut(&crate::Block)) {
        blocks_in(t, self.kind, (self.get(self.of(s)).0, self.get(self.of(e)).1), f);
    }
}

/// Where a block begins with the line of attributes over it; a cell's is
/// its table's.
pub fn begins(t: &str, kind: Kind, b: &crate::Block) -> usize {
    if kind == Kind::Html {
        return b.outer.0;
    }
    let cell = matches!(b.what, crate::What::Cell { .. });
    let at = if cell { crate::md::table_start(t, b.outer.0) } else { b.outer.0 };
    crate::md::attrs_over(t, at).unwrap_or(at)
}

/// How far a layout is where a part begins.
pub trait State: Copy + PartialEq {
    /// The same but for pages or height moved by so much.
    fn moved(&self, other: &Self) -> Option<i32>;
    fn shift(&mut self, by: i32);
}

impl State for crate::sheet::State {
    fn moved(&self, other: &Self) -> Option<i32> {
        let mut a = *self;
        a.page = other.page;
        (a == *other).then_some(other.page - self.page)
    }
    fn shift(&mut self, by: i32) {
        self.page += by;
    }
}

impl State for crate::lay::State {
    fn moved(&self, other: &Self) -> Option<i32> {
        (self.before == other.before).then_some(other.y - self.y)
    }
    fn shift(&mut self, by: i32) {
        self.y += by;
    }
}

/// What a part has: words, characters with and without spaces,
/// paragraphs.
pub type Tally = [u32; 4];

/// One part's entry in `Laid`.
#[derive(Clone, Copy)]
pub struct Entry<S> {
    /// Where its layout begins.
    pub st: S,
    pub tally: Tally,
    /// The next entry's `st` follows from this one's.
    good: bool,
}

/// A layout of all parts, done as far as it was asked for.
pub struct Laid<'m, S> {
    e: &'m mut [Entry<S>],
    n: usize,
    /// Parts laid out from the start without a gap.
    done: usize,
}

impl<'m, S: State> Laid<'m, S> {
    /// `room` has one entry more than there are ever parts.
    pub fn new(room: &'m mut [core::mem::MaybeUninit<Entry<S>>], first: S) -> Laid<'m, S> {
        let empty = Entry { st: first, tally: [0; 4], good: false };
        for r in room.iter_mut() {
            r.write(empty);
        }
        // Safe: every entry has just been written.
        let e = unsafe { &mut *(room as *mut [core::mem::MaybeUninit<Entry<S>>] as *mut [Entry<S>]) };
        Laid { e, n: 1, done: 0 }
    }

    /// Everything again, for `n` parts.
    pub fn reset(&mut self, first: S, n: usize) {
        (self.n, self.done) = (n.min(self.e.len() - 1), 0);
        for e in self.e[..=self.n].iter_mut() {
            *e = Entry { st: first, tally: [0; 4], good: false };
        }
    }

    pub fn changed(&mut self, c: Change) {
        let tail = self.n + 1 - c.was;
        if c.now + tail > self.e.len() {
            return;
        }
        let first = self.e[c.from];
        self.e.copy_within(c.was..self.n + 1, c.now);
        self.n = c.now + tail - 1;
        for e in self.e[c.from..c.now].iter_mut().skip(1) {
            *e = first;
            e.good = false;
        }
        self.e[c.from].good = false;
        self.done = self.done.min(c.from);
    }

    /// Lays out until the first `upto` parts are done, `most` new ones at
    /// the most; true when there is nothing left at all.
    pub fn go(&mut self, upto: usize, most: usize, one: &mut dyn FnMut(usize, &mut S) -> Tally) -> bool {
        let mut left = most;
        while self.done < self.n && self.done < upto {
            let k = self.done;
            if !self.e[k].good {
                if left == 0 {
                    return false;
                }
                left -= 1;
                let mut st = self.e[k].st;
                self.e[k].tally = one(k, &mut st);
                let old = self.e[k + 1].st;
                if old != st {
                    match old.moved(&st).filter(|_| self.e[k + 1].good) {
                        // All that follows moves with it.
                        Some(by) => {
                            for q in k + 1..=self.n {
                                self.e[q].st.shift(by);
                                if !self.e[q].good {
                                    break;
                                }
                            }
                        }
                        None => {
                            self.e[k + 1].st = st;
                            self.e[k + 1].good = false;
                        }
                    }
                }
                self.e[k].good = true;
            }
            self.done += 1;
        }
        self.done >= self.n
    }

    pub fn done(&self) -> usize {
        self.done
    }
    pub fn all(&self) -> bool {
        self.done >= self.n
    }
    /// The state where part `k` begins (`count()`: the end).
    pub fn at(&self, k: usize) -> S {
        self.e[k.min(self.n)].st
    }
    pub fn count(&self) -> usize {
        self.n
    }

    /// Among the parts done, the last one for which `before` holds.
    pub fn last(&self, before: &dyn Fn(&S) -> bool) -> usize {
        self.e[..self.done.max(1)].iter().rposition(|e| before(&e.st)).unwrap_or(0)
    }

    pub fn tally(&self) -> Tally {
        let mut t = [0; 4];
        for e in &self.e[..self.n] {
            (0..4).for_each(|k| t[k] += e.tally[k]);
        }
        t
    }
}

/// Counts words as the letters of a layout come, row by row.
#[derive(Default)]
pub struct Counter {
    pub t: Tally,
    block: usize,
    word: bool,
    some: bool,
}

impl Counter {
    pub fn new() -> Counter {
        Counter { block: usize::MAX, ..Counter::default() }
    }
    /// A letter of the block that begins at `block`.
    pub fn letter(&mut self, block: usize, ch: char) {
        if block != self.block {
            (self.block, self.word, self.some) = (block, false, false);
        }
        if ch == crate::OBJECT {
            return;
        }
        let gap = ch.is_whitespace();
        self.t[0] += (!gap && !self.word) as u32;
        self.word = !gap;
        self.t[1] += (ch != '\n') as u32;
        self.t[2] += !gap as u32;
        if !gap && !self.some {
            self.some = true;
            self.t[3] += 1;
        }
    }
}

// ------------------------------------------------------- undo and redo

const HEAD: usize = 24;

/// Every change of the text, one after the other, in one piece of memory:
/// a head, the bytes that went, the bytes that came, the head again.
pub struct Log<'m> {
    b: &'m mut [u8],
    /// Where the changes made (and not undone) end, and where the undone
    /// ones do.
    now: usize,
    end: usize,
    /// The next change begins a step.
    step: bool,
}

#[derive(Clone, Copy)]
struct Head {
    at: usize,
    old: usize,
    new: usize,
    /// The cursor before and after.
    from: usize,
    to: usize,
    step: bool,
}

/// What undo or redo asks for: in the place of `was` bytes at `at` comes
/// `with`; the cursor goes to `cursor`.
pub struct Swap<'l> {
    pub at: usize,
    pub was: usize,
    pub with: &'l [u8],
    pub cursor: usize,
}

impl<'m> Log<'m> {
    pub fn new(b: &'m mut [u8]) -> Log<'m> {
        Log { b, now: 0, end: 0, step: true }
    }
    pub fn clear(&mut self) {
        (self.now, self.end, self.step) = (0, 0, true);
    }
    /// What comes next is a step of its own.
    pub fn step(&mut self) {
        self.step = true;
    }
    pub fn steps_back(&self) -> bool {
        self.now > 0
    }
    pub fn used(&self) -> usize {
        self.end
    }

    fn put_head(&mut self, p: usize, h: &Head) {
        let v = [h.at, h.old, h.new, h.from, h.to, h.step as usize];
        for (k, x) in v.into_iter().enumerate() {
            self.b[p + 4 * k..p + 4 * k + 4].copy_from_slice(&(x as u32).to_le_bytes());
        }
    }
    fn head(&self, p: usize) -> Head {
        let v = |k: usize| {
            let p = p + 4 * k;
            u32::from_le_bytes([self.b[p], self.b[p + 1], self.b[p + 2], self.b[p + 3]]) as usize
        };
        Head { at: v(0), old: v(1), new: v(2), from: v(3), to: v(4), step: v(5) != 0 }
    }

    /// A change: at `at`, `old` went and `new` came; the cursor was at
    /// `from`. False when there is no room even without the steps before:
    /// then nothing before it can be undone.
    pub fn add(&mut self, at: usize, old: &[u8], new: &[u8], from: usize) -> bool {
        self.end = self.now;
        // A letter after a letter in one step goes on in the same entry.
        if !self.step && old.is_empty() && self.now >= 2 * HEAD {
            let tail = self.now - HEAD;
            let mut h = self.head(tail);
            if h.at + h.new == at && self.now + new.len() <= self.b.len() {
                self.b[tail..tail + new.len()].copy_from_slice(new);
                h.new += new.len();
                h.to = at + new.len();
                let p = tail + new.len();
                self.put_head(p, &h);
                self.put_head(p + HEAD - 2 * HEAD - h.old - h.new, &h);
                self.now = p + HEAD;
                self.end = self.now;
                return true;
            }
        }
        let need = 2 * HEAD + old.len() + new.len();
        if need > self.b.len() {
            self.clear();
            return false;
        }
        if self.now + need > self.b.len() {
            // The oldest steps go, a quarter of the room at once.
            let least = (self.now + need - self.b.len()).max(self.b.len() / 4);
            let mut p = 0;
            while p < self.now && (p < least || !self.head(p).step) {
                let h = self.head(p);
                p += 2 * HEAD + h.old + h.new;
            }
            self.b.copy_within(p..self.now, 0);
            self.now -= p;
        }
        let h = Head {
            at,
            old: old.len(),
            new: new.len(),
            from,
            to: at + new.len(),
            step: core::mem::take(&mut self.step) || self.now == 0,
        };
        let p = self.now;
        self.put_head(p, &h);
        self.b[p + HEAD..p + HEAD + h.old].copy_from_slice(old);
        self.b[p + HEAD + h.old..p + HEAD + h.old + h.new].copy_from_slice(new);
        self.put_head(p + HEAD + h.old + h.new, &h);
        self.now += need;
        self.end = self.now;
        true
    }

    /// The next changes go after the ones that can be done again, so that
    /// neither those nor the ones before are lost when they are taken back
    /// (a look that is only tried, step 1681). `None` without `room` bytes.
    pub fn aside(&mut self, room: usize) -> Option<(usize, usize)> {
        if self.b.len() - self.end < room {
            return None;
        }
        let was = (self.now, self.end);
        (self.now, self.step) = (self.end, true);
        Some(was)
    }
    /// Takes back every change since `aside`.
    pub fn aside_back(&mut self, was: (usize, usize), f: &mut dyn FnMut(&Swap)) {
        while self.now > was.1 && self.back(f) {}
        (self.now, self.end) = was;
        self.step = true;
    }

    /// The cursor after the last change, when it is not at its end.
    pub fn cursor(&mut self, to: usize) {
        if self.now == 0 || self.end != self.now {
            return;
        }
        let tail = self.now - HEAD;
        let mut h = self.head(tail);
        h.to = to;
        self.put_head(tail, &h);
        self.put_head(tail - h.old - h.new - HEAD, &h);
    }

    /// Takes the last step back; `f` does each change on the text.
    pub fn back(&mut self, f: &mut dyn FnMut(&Swap)) -> bool {
        let any = self.now > 0;
        while self.now > 0 {
            let h = self.head(self.now - HEAD);
            let p = self.now - 2 * HEAD - h.old - h.new;
            f(&Swap { at: h.at, was: h.new, with: &self.b[p + HEAD..p + HEAD + h.old], cursor: h.from });
            self.now = p;
            if h.step {
                break;
            }
        }
        self.step = true;
        any
    }

    pub fn again(&mut self, f: &mut dyn FnMut(&Swap)) -> bool {
        let any = self.now < self.end;
        while self.now < self.end {
            let h = self.head(self.now);
            let p = self.now + HEAD + h.old;
            f(&Swap { at: h.at, was: h.old, with: &self.b[p..p + h.new], cursor: h.to });
            self.now = p + h.new + HEAD;
            if self.now >= self.end || self.head(self.now).step {
                break;
            }
        }
        self.step = true;
        any
    }
}
