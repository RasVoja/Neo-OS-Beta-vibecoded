//! Quill and big documents (step 1660): the text being written, up to
//! 4 MB of it (some 1 300 pages), its parts, its pages laid out as far as
//! they are needed, and every change for undo. `neo-page.library` does the
//! work (`big`), this file has the memory and asks for the parts the
//! window shows.
//!
//! End user: a book opens at once and writes as a note does. Power user:
//! `QUILL STATS <file>` says how big it is and how long each part of the
//! work took; the same in Quill under *Counting* (the numbers below).
//!
//! Inspired by: Quill on the Sinclair QL (Psion, 1984), which kept its
//! document on the microdrive and only the page at hand in 128 KB;
//! AbiWord (1998).

use crate::quillpics::Moment;
use core::cell::{Cell, RefCell};
use core::mem::MaybeUninit;
use neo_page::big::{self, Entry, Laid, Log, Parts, Tally};
use neo_page::{sheet, Kind};

/// The most text one document has.
pub const MAX: usize = 4 << 20;
/// Work beside the text: restyled words stand after it for a moment.
pub const WORK: usize = MAX + (64 << 10);
const LOG: usize = 2 * MAX + (256 << 10);
const PARTS: usize = big::room(MAX);

/// Words are counted part by part too; there is nothing to carry over.
#[derive(Clone, Copy, PartialEq)]
pub struct Nothing;

impl big::State for Nothing {
    fn moved(&self, _: &Self) -> Option<i32> {
        Some(0)
    }
    fn shift(&mut self, _: i32) {}
}

pub struct Big {
    pub parts: RefCell<Parts<'static>>,
    pub log: RefCell<Log<'static>>,
    pub work: RefCell<&'static mut [u8]>,
    pub paged: RefCell<Laid<'static, sheet::State>>,
    pub draft: RefCell<Laid<'static, neo_page::State>>,
    words: RefCell<Laid<'static, Nothing>>,
    /// What the pages were laid out with; another paper or style begins
    /// from the start.
    pub paged_for: Cell<u64>,
    pub draft_for: Cell<u64>,
    /// Pages and height the last time all of it was laid out.
    pub pages: Cell<i32>,
    /// Counts the changes: what is drawn from the text knows its age.
    pub rev: Cell<u32>,
    pub tall: Cell<i32>,
    pub kind: Kind,
    styled: bool,
    /// How long opening took, in milliseconds.
    pub opened: Cell<u32>,
    /// Goes last: everything above stands in it.
    _mem: Moment,
}

/// The first `n` of `m`, for good as far as Rust knows; `Big` holds the
/// memory longer than what stands in it.
fn take<T>(m: &mut &'static mut [u8], n: usize) -> &'static mut [T] {
    let all = core::mem::take(m);
    let (a, b) = all.split_at_mut((n * size_of::<T>()).next_multiple_of(64));
    *m = b;
    // Safe: plain numbers (or `MaybeUninit`), and the memory begins on a
    // page, so every piece on 64 bytes.
    unsafe { core::slice::from_raw_parts_mut(a.as_mut_ptr().cast(), n) }
}

type Room<S> = MaybeUninit<Entry<S>>;

impl Big {
    pub fn new(t: &str, kind: Kind, styled: bool) -> Option<Big> {
        let entries = PARTS / 2 + 1;
        let bytes = PARTS * 4
            + entries
                * (size_of::<Room<sheet::State>>() + size_of::<Room<neo_page::State>>() + size_of::<Room<Nothing>>())
            + WORK
            + LOG
            + 4096;
        let mut mem = Moment::new(bytes)?;
        // Safe: `mem` moves into `Big` (its pages do not) and is dropped last.
        let mut m: &'static mut [u8] = unsafe { core::slice::from_raw_parts_mut(mem.as_mut_ptr(), mem.len()) };
        let paper = neo_page::rich::paper(t);
        let mut parts = Parts::new(take(&mut m, PARTS));
        parts.cut(t, kind);
        let n = parts.count();
        let first = sheet::State::new(&paper);
        let mut paged = Laid::new(take(&mut m, entries), first);
        paged.reset(first, n);
        let mut draft = Laid::new(take(&mut m, entries), neo_page::State::default());
        draft.reset(neo_page::State::default(), n);
        let mut words = Laid::new(take(&mut m, entries), Nothing);
        words.reset(Nothing, n);
        let work = take(&mut m, WORK);
        Some(Big {
            parts: RefCell::new(parts),
            log: RefCell::new(Log::new(take(&mut m, LOG))),
            work: RefCell::new(work),
            paged: RefCell::new(paged),
            draft: RefCell::new(draft),
            words: RefCell::new(words),
            paged_for: Cell::new(0),
            draft_for: Cell::new(0),
            pages: Cell::new(1),
            rev: Cell::new(1),
            tall: Cell::new(0),
            kind,
            styled,
            opened: Cell::new(0),
            _mem: mem,
        })
    }

    /// `t` had `old` bytes at `a`, now `new` stand there.
    pub fn changed(&self, t: &str, a: usize, old: usize, new: usize) {
        self.rev.set(self.rev.get() + 1);
        let c = self.parts.borrow_mut().changed(t, a, old, new);
        self.paged.borrow_mut().changed(c);
        self.draft.borrow_mut().changed(c);
        self.words.borrow_mut().changed(c);
    }

    /// Words, characters with and without spaces, paragraphs.
    pub fn tally(&self, t: &str) -> Tally {
        let parts = self.parts.borrow();
        let mut words = self.words.borrow_mut();
        words.go(usize::MAX, usize::MAX, &mut |k, _| {
            let (a, e) = parts.get(k);
            let n = if self.styled {
                crate::quilldo::count_in(t, self.kind, (a, e), None)
            } else {
                crate::quilldo::count(&t[a..e], false, None)
            };
            [n[1], n[2], n[3], n[4]]
        });
        words.tally()
    }

    /// The block at `at`.
    pub fn block(&self, t: &str, at: usize) -> neo_page::Block {
        self.parts.borrow().block(t, at)
    }

    /// Lays out the draft's parts from the one `at` is in (or `y`) and one
    /// more on each side; the height of all.
    pub fn draft_near(
        &self,
        t: &str,
        page: i32,
        width: &dyn Fn(&neo_page::Letter) -> i32,
        near: Near,
        f: &mut dyn FnMut(&neo_page::Row),
    ) -> i32 {
        let parts = self.parts.borrow();
        let mut laid = self.draft.borrow_mut();
        if self.draft_for.replace(page as u64 + 1) != page as u64 + 1 {
            laid.reset(neo_page::State::default(), parts.count());
        }
        let mut one = |k: usize, st: &mut neo_page::State| {
            neo_page::lay_in(t, self.kind, parts.get(k), st, page, width, &mut |_| {});
            [0; 4]
        };
        let (from, to) = match near {
            Near::At(at) => {
                let k = parts.of(at);
                laid.go(k + 2, usize::MAX, &mut one);
                (k.saturating_sub(1), k + 2)
            }
            Near::Y(y0, y1) => {
                while !laid.all() && laid.at(laid.done()).y <= y1 {
                    let k = laid.done() + 1;
                    laid.go(k, usize::MAX, &mut one);
                }
                (laid.last(&|s| s.y <= y0).saturating_sub(1), laid.last(&|s| s.y <= y1) + 2)
            }
        };
        let to = to.min(parts.count());
        let all = laid.all().then(|| laid.at(laid.count()).y);
        let sofar = laid.at(laid.done()).y;
        let mut st = laid.at(from);
        drop(laid);
        for k in from..to {
            neo_page::lay_in(t, self.kind, parts.get(k), &mut st, page, width, f);
        }
        if let Some(y) = all {
            self.tall.set(y);
        }
        all.unwrap_or(self.tall.get().max(sofar + 400))
    }

    /// Goes on with what is not laid out yet, a little at a time; true
    /// while there is more.
    pub fn draft_go(&self, t: &str, page: i32, width: &dyn Fn(&neo_page::Letter) -> i32) -> bool {
        let parts = self.parts.borrow();
        !self.draft.borrow_mut().go(usize::MAX, SLICE, &mut |k, st| {
            neo_page::lay_in(t, self.kind, parts.get(k), st, page, width, &mut |_| {});
            [0; 4]
        })
    }
}

/// The book `QUILL STATS` measures when no file is named: some 300 pages,
/// the same every time.
const BOOK: usize = 900 << 10;
const WORDS: &str = "The river was quiet and the boats came slowly home while evening light fell over \
the old bridge and behind it the town began to sing; reka je bila mirna, a čamci su se vraćali kući ";

fn book(to: &mut [u8]) -> usize {
    let mut n = 0;
    let mut put = |s: &str| {
        to[n..n + s.len()].copy_from_slice(s.as_bytes());
        n += s.len();
        n
    };
    let mut k = 0usize;
    while put("") < BOOK {
        if k % 40 == 0 {
            put("## ");
        }
        let most = if k % 40 == 0 { 4 } else { 60 + k % 50 };
        for j in 0..most {
            let w = WORDS.split_whitespace().nth((k * 7 + j * 3) % 36).unwrap_or("");
            put(if j == 9 { "**" } else { "" });
            put(w);
            put(if j == 9 { "**" } else { "" });
            put(" ");
        }
        put("\n\n");
        k += 1;
    }
    n
}

/// How big a document is and how long each part of the work took.
#[derive(Default)]
pub struct Stats {
    /// Bytes of text, parts, pages, words, letters, paragraphs.
    pub text: usize,
    pub parts: usize,
    pub pages: i32,
    pub n: [u32; 4],
    /// Milliseconds: read, cut into parts, the first page, the words, and
    /// the rest of the pages (that one is done while nobody types).
    pub ms: [u32; 5],
}

impl Stats {
    /// What opening takes: everything but the rest of the pages.
    pub fn open(&self) -> u32 {
        self.ms[..4].iter().sum()
    }
}

/// Opens `file` as Quill's window does, without the window; the book above
/// when there is no file.
pub fn stats(shell: &crate::Shell, file: Option<&str>) -> Option<Stats> {
    let mut s = Stats::default();
    let mut mem = Moment::new(MAX)?;
    let mut then = crate::ticks();
    let mut lap = |ms: &mut u32| {
        let now = crate::ticks();
        *ms = ((now.0 - then.0) * 1000 / now.1) as u32;
        then = now;
    };
    if !crate::quillfont::ready(shell) {
        return None;
    }
    let n = match file {
        Some(f) => crate::quillcmd::read(shell, f, &mut mem)?,
        None => book(&mut mem),
    };
    lap(&mut s.ms[0]);
    if file.is_none() {
        // Making the book is not reading it.
        s.ms[0] = 0;
    }
    let t = core::str::from_utf8(&mem[..n]).ok()?;
    let kind = file.map_or(Kind::Md, crate::quillcmd::kind_of);
    let big = Big::new(t, kind, true)?;
    (s.text, s.parts) = (n, big.parts.borrow().count());
    lap(&mut s.ms[1]);
    let set = crate::quillpaper::Set::over(t, &big, kind, shell, file.map_or("", crate::quillcmd::folder));
    set.near(Near::At(0), &mut |_| {});
    lap(&mut s.ms[2]);
    s.n = big.tally(t);
    lap(&mut s.ms[3]);
    s.pages = set.pages();
    lap(&mut s.ms[4]);
    drop(set);
    crate::quillpics::forget();
    crate::quillfont::closed();
    Some(s)
}

/// Parts laid out in one go while nobody types.
pub const SLICE: usize = 48;

/// Which part of the document is asked for.
#[derive(Clone, Copy)]
pub enum Near {
    /// Around this place in the text.
    At(usize),
    /// Between these heights.
    Y(i32, i32),
}
