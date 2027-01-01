//! Quill *as printed* (step 1433): the document on a sheet of paper in
//! Quill's window. Bold is bold, italics lean, headings are bigger; lists,
//! quotes, tables and pictures look as on paper, and all of it is changed
//! right there. The file stays plain Markdown or HTML: `neo-page.library`
//! lays it out and edits it, this file draws it and has the style strip.
//!
//! End user: the strip under the buttons (Text, H1 to H3, B, I, S, lists,
//! quote, code, table, picture, line). Power user: F5 shows the marks,
//! F6 walks the strip with the arrows, `QUILL OPEN <file> MARKS`,
//! `MENU SET QUILLVIEW OFF`.
//!
//! Inspired by: WordPerfect's Reveal Codes (1980s), Final Writer (Amiga,
//! 1993), Dreamweaver's design view (1997), Typora (2016).

use crate::quillbig::{Near, SLICE};
use crate::quillcodes::Reveal;
use crate::quillpaper::{Place, Set};
use crate::quillwin::{h, w, Doc, ACCENT, BAR, INK, LH, MUTED, SELECT, TB};
use crate::tr;
use crate::Shell;
use neo_gfx::{Canvas, Pen};
use neo_page::edit::Text;
use neo_page::rich::Attrs;
use neo_page::sheet;
use neo_page::{Block, Caret, Kind, Letter, Look, Mark, What};
use neo_rt::lang::Txt;
use neo_rt::println;

/// The height of the style strip, under the buttons.
pub const SB: i32 = 24;
/// The part of the window the sheet is seen in.
const TOP: i32 = TB + SB;
fn seen() -> i32 {
    h() - LH - 6 - TOP - crate::quillcodes::tall()
}
/// The sheet and the text on it.
fn sheet_at() -> (i32, i32) {
    (28, w() - 56)
}
const X0: i32 = 52;
fn wide() -> i32 {
    w() - 104
}
/// White above the first row and below the last.
const MARGIN: i32 = 22;

const DESK: u32 = 0xCFCCC4;
const PAPER: u32 = 0xFFFFFF;
const GREY: u32 = 0xE9E7E2;
const LINE: u32 = 0xB8B4AA;

/// What the box in the status line asks for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Link,
    Picture,
    /// The words under a picture.
    Words,
}

/// What Quill's window knows besides the text: the shell for files and
/// the document's folder, for its pictures.
#[derive(Clone, Copy)]
pub struct Env<'a> {
    pub shell: &'a Shell,
    pub folder: &'a str,
}

/// Font, size, colour and the rest, for the marked words or the next
/// letter (step 1602).
#[derive(Clone, Copy, Default)]
pub struct Dress {
    pub font: Option<Txt>,
    pub size: Option<u16>,
    pub color: Option<u32>,
    pub mark: Option<u32>,
    pub under: Option<bool>,
    pub raise: Option<i8>,
}

impl Dress {
    fn attrs(&self) -> Attrs<'_> {
        Attrs {
            font: self.font.as_ref().map(|f| f.as_str()),
            size: self.size,
            color: self.color,
            mark: self.mark,
            under: self.under,
            raise: self.raise,
            ..Attrs::default()
        }
    }
    fn over(self, top: Dress) -> Dress {
        Dress {
            font: top.font.or(self.font),
            size: top.size.or(self.size),
            color: top.color.or(self.color),
            mark: top.mark.or(self.mark),
            under: top.under.or(self.under),
            raise: top.raise.or(self.raise),
        }
    }
}

pub struct Page {
    /// Shown as printed; false: the marks.
    pub on: bool,
    /// On sheets of paper with real fonts (step 1601), else the draft.
    pub sheets: bool,
    /// The fonts are there.
    pub fonts: bool,
    pub place: Place,
    /// Font, size and colour for the next letter.
    pub wait: Option<Dress>,
    pub kind: Kind,
    /// How many pixels of the sheet are above the window's top.
    top: i32,
    /// The view goes after the cursor (not after the wheel).
    pub follow: bool,
    /// The column Up and Down keep.
    want: Option<i32>,
    /// Styles switched for the next letter: bits as in `MARKS`.
    pending: u8,
    /// F6: the strip's button the arrows are on.
    pub strip: Option<usize>,
    pub ask: Option<Ask>,
    /// The strip of codes under it (step 1661).
    pub codes: Reveal,
    field: [u8; 120],
    field_n: usize,
}

const MARKS: [Mark; 4] = [Mark::Bold, Mark::Italic, Mark::Code, Mark::Strike];

fn width(l: &Letter) -> i32 {
    if l.ch == neo_page::OBJECT {
        48
    } else if l.ch == '\t' {
        // The tab stops are the page view's; here a step.
        32
    } else {
        l.look.size.max(16) as i32 / 2
    }
}

fn view<'a>(doc: &'a Doc) -> &'a str {
    doc.text()
}

/// Runs an edit of the library on the part of Quill's document around the
/// cursor and `s..e` (step 1660): `f` gets that part and where it begins.
/// It works on a copy, and what differs after it is one change of the
/// document, so undo knows it and a form closed with nothing new in it
/// changes nothing.
fn edit<R>(doc: &mut Doc, kind: Kind, (s, e): (usize, usize), f: impl FnOnce(&mut Text, usize) -> R) -> R {
    let big = doc.big;
    let at = doc.at.min(doc.n);
    let (a, z) = big.parts.borrow().around(doc.text(), s.min(at), e.max(at));
    let mut work = big.work.borrow_mut();
    let n = z - a;
    work[..n].copy_from_slice(&doc.b[a..z]);
    let mut t = Text { b: &mut work[..], n, at: at - a, kind };
    let r = f(&mut t, a);
    let (new, to) = (t.n, a + t.at.min(t.n));
    let old = &doc.b[a..z];
    let head = old.iter().zip(&work[..new]).take_while(|x| x.0 == x.1).count();
    let tail = old[head..].iter().rev().zip(work[head..new].iter().rev()).take_while(|x| x.0 == x.1).count();
    if head + tail < n.max(new) {
        doc.splice(a + head, z - tail, &work[head..new - tail]);
    }
    doc.at = to.min(doc.n);
    doc.log_cursor();
    r
}

/// The same around the cursor alone.
fn here<R>(doc: &mut Doc, kind: Kind, f: impl FnOnce(&mut Text) -> R) -> R {
    edit(doc, kind, (doc.at, doc.at), |t, _| f(t))
}

/// A marked part longer than this is changed piece by piece, from its end:
/// the library looks at every block of what it is given many times.
const PIECE: usize = 4 << 10;

/// Runs `f` on each piece of the marked part, the last one first; `s` may
/// move with the last call's answer. The new ends.
fn pieces(
    doc: &mut Doc,
    kind: Kind,
    (s, e): (usize, usize),
    f: &mut dyn FnMut(&mut Text, usize, usize) -> Option<(usize, usize)>,
) -> Option<(usize, usize)> {
    let mut done: Option<(usize, usize)> = None;
    let mut to = e;
    let mut tail = 0;
    loop {
        let from = if to - s <= PIECE || kind == Kind::Html {
            s
        } else {
            let parts = doc.big.parts.borrow();
            let k = parts.get(parts.of(to - PIECE)).0;
            if k > s {
                k
            } else {
                s
            }
        };
        // The empty lines between two pieces belong to neither.
        let end = if done.is_some() { from + doc.text()[from..to].trim_end_matches('\n').len() } else { to };
        if from > s || done.is_some() {
            doc.at = from;
        }
        let r = edit(doc, kind, (from, end), |t, a| f(t, from - a, end - a).map(|(x, y)| (x + a, y + a)));
        if let Some((x, y)) = r {
            if done.is_none() {
                tail = doc.n - y;
            }
            done = Some((x, y));
        }
        if from <= s {
            break;
        }
        to = from;
    }
    done.map(|(x, _)| (x, doc.n - tail))
}

/// The strip's buttons: SR and EN words and the keys each types.
const STYLES: [(&str, &str, &[u8]); 17] = [
    ("Tekst", "Text", b"\x1bOa"),
    ("H1", "H1", b"\x1bOb"),
    ("H2", "H2", b"\x1bOc"),
    ("H3", "H3", b"\x1bOd"),
    ("B", "B", b"\x02"),
    ("I", "I", b"\x1bOe"),
    ("S", "S", b"\x1bOf"),
    ("<>", "<>", b"\x1bOg"),
    ("·", "·", b"\x1bOh"),
    ("1.", "1.", b"\x1bOi"),
    ("[x]", "[x]", b"\x1bOj"),
    ("„”", "„”", b"\x1bOk"),
    ("{}", "{}", b"\x1bOl"),
    ("Tabela", "Table", b"\x1bOm"),
    ("Slika", "Picture", b"\x1bOn"),
    ("—", "—", b"\x1bOo"),
    ("Oznake", "Marks", b"\x1bOT"),
];

fn style_at(k: usize) -> (i32, i32) {
    let mut x = 6;
    for (i, s) in STYLES.iter().enumerate() {
        let w = tr(s.0, s.1).as_str().chars().count() as i32 * 8 + 11;
        if i == k {
            return (x, w);
        }
        x += w + if matches!(i, 3 | 7 | 12 | 15) { 9 } else { 2 };
    }
    (x, 0)
}

pub fn style_hit(x: i32, paged: bool) -> Option<&'static [u8]> {
    if paged {
        return crate::quillstrip::hit(x).map(|k| crate::quillstrip::ALL[k].keys);
    }
    (0..STYLES.len())
        .find(|&k| {
            let (bx, bw) = style_at(k);
            x >= bx && x < bx + bw
        })
        .map(|k| STYLES[k].2)
}

impl Page {
    pub fn new(kind: Kind, on: bool, sheets: bool, fonts: bool) -> Page {
        Page {
            on,
            sheets,
            fonts,
            place: Place::new(),
            wait: None,
            kind,
            top: 0,
            follow: true,
            want: None,
            pending: 0,
            strip: None,
            ask: None,
            codes: Reveal::new(),
            field: [0; 120],
            field_n: 0,
        }
    }

    fn caret(&self, doc: &Doc) -> Caret {
        neo_page::caret_on(&|f| self.rows(doc, Near::At(doc.at), f), doc.at).0
    }

    /// The draft's rows around a place; the height of the whole.
    fn rows(&self, doc: &Doc, near: Near, f: &mut dyn FnMut(&neo_page::Row)) -> i32 {
        doc.big.draft_near(view(doc), wide(), &width, near, f)
    }

    /// Lays out more of what is not on the screen while nobody types;
    /// true when the last of it was just done and the window should say
    /// how many pages there are.
    pub fn go(&self, doc: &Doc, e: Env) -> bool {
        if !self.on {
            return false;
        }
        if self.paged() {
            let s = Set::of(doc, self.kind, e.shell, e.folder);
            let before = doc.big.paged.borrow().all();
            return !before && !s.go(SLICE);
        }
        let before = doc.big.draft.borrow().all();
        !before && !doc.big.draft_go(view(doc), wide(), &width)
    }

    /// The page view with real fonts is on the screen.
    pub fn paged(&self) -> bool {
        self.on && self.sheets && self.fonts
    }

    /// F5: the next view (page, draft, marks); the cursor keeps its place.
    pub fn switch(&mut self) {
        (self.on, self.sheets) = match (self.on, self.sheets && self.fonts) {
            (true, true) => (true, false),
            (true, false) => (false, false),
            _ => (true, self.fonts),
        };
        self.moved();
    }

    /// The cursor moved by itself: what waited for the next letter goes.
    pub fn moved(&mut self) {
        self.want = None;
        self.pending = 0;
        self.wait = None;
        self.follow = true;
    }

    /// The place under a click.
    pub fn hit(&self, doc: &Doc, e: Env, x: i32, y: i32) -> usize {
        if self.paged() {
            let s = Set::of(doc, self.kind, e.shell, e.folder);
            let (x, y) = self.place.there(&s.paper, x, y);
            return s.hit(x, y);
        }
        self.at_xy(doc, x - X0, y - TOP - MARGIN + self.top)
    }

    fn at_xy(&self, doc: &Doc, x: i32, y: i32) -> usize {
        neo_page::hit_on(&|f| self.rows(doc, Near::Y(y, y), f), x, y)
    }

    /// A click on a box of a to-do list ticks it. True when it was one.
    pub fn tick(&self, doc: &mut Doc, e: Env, at: usize, x: i32) -> bool {
        let b = doc.big.block(view(doc), at);
        let What::Item { depth, tick, .. } = b.what else { return false };
        let on = if self.paged() {
            let s = Set::of(doc, self.kind, e.shell, e.folder);
            let far = s.caret(b.inner.0).0.x - self.place.there(&s.paper, x, 0).0;
            (40..420).contains(&far)
        } else {
            let left = X0 + 24 + 24 * depth as i32;
            (left - 22..left - 2).contains(&x)
        };
        if tick == 0 || !on || b.inner.0 < 4 {
            return false;
        }
        doc.step();
        doc.splice(b.inner.0 - 3, b.inner.0 - 2, if tick == 1 { b"x" } else { b" " })
    }

    /// The wheel: `rows` up (positive) or down.
    pub fn wheel(&mut self, rows: i32) {
        self.top -= rows * 20;
        self.place.wheel(rows);
        self.follow = false;
    }

    /// The arrows, Home and End (`A` to `F`, `h()`), and Page Up and Down
    /// (`5`, `6`).
    pub fn arrow(&mut self, doc: &mut Doc, e: Env, key: u8, ctrl: bool) {
        if self.paged() && !matches!(key, b'C' | b'D') {
            return self.arrow_page(doc, e, key);
        }
        let k = self.kind;
        // Left and right: the parts around the cursor are enough.
        let (a, z) = doc.big.parts.borrow().around(view(doc), doc.at, doc.at);
        let t = &view(doc)[a..z];
        let c = if matches!(key, b'C' | b'D') { Caret::default() } else { self.caret(doc) };
        let x = self.want.unwrap_or(c.x);
        let step = |at: usize, on: bool| if on { neo_page::right(t, k, at) } else { neo_page::left(t, k, at) };
        let at = match key {
            b'A' | b'B' => neo_page::up_down_on(&|f| self.rows(doc, Near::At(doc.at), f), doc.at, x, key == b'A'),
            b'5' | b'6' => {
                let far = if key == b'5' { 40 - seen() } else { seen() - 40 };
                self.top += far;
                self.at_xy(doc, x, c.y + far)
            }
            b'H' => self.at_xy(doc, -4000, c.y + 1),
            b'F' => self.at_xy(doc, 4000, c.y + 1),
            _ => {
                let on = key == b'C';
                let mut at = step(doc.at.clamp(a, z) - a, on);
                // By words: past this one, or to its start.
                loop {
                    let near = if on { t[..at].chars().next_back() } else { t[at..].chars().next() };
                    let far = if on { t[at..].chars().next() } else { t[..at].chars().next_back() };
                    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
                    let next = step(at, on);
                    if !ctrl || next == at || (word(near) && !word(far)) {
                        break;
                    }
                    at = next;
                }
                at + a
            }
        };
        doc.at = at;
        self.moved();
        if matches!(key, b'A' | b'B' | b'5' | b'6') {
            self.want = Some(x);
        }
    }

    fn arrow_page(&mut self, doc: &mut Doc, e: Env, key: u8) {
        let s = Set::of(doc, self.kind, e.shell, e.folder);
        let lay = |f: &mut dyn FnMut(&sheet::Line)| s.near(Near::At(doc.at), f);
        let c = s.caret(doc.at).0;
        let x = self.want.unwrap_or(c.x);
        let far = self.place.seen_twips();
        let at = match key {
            b'A' | b'B' => sheet::up_down(&lay, doc.at, x, key == b'A'),
            b'5' => s.hit(x, c.y - far),
            b'6' => s.hit(x, c.y + far),
            _ => sheet::home_end(&lay, doc.at, key == b'F'),
        };
        doc.at = at;
        self.moved();
        if !matches!(key, b'H' | b'F') {
            self.want = Some(x);
        }
    }

    /// Types a letter, with the styles that wait for it.
    pub fn letter(&mut self, doc: &mut Doc, s: &[u8]) {
        let mut on = [Mark::Other; 4];
        let mut n = 0;
        for (i, &m) in MARKS.iter().enumerate() {
            if self.pending >> i & 1 != 0 {
                on[n] = m;
                n += 1;
            }
        }
        let wait = self.wait;
        here(doc, self.kind, |t| {
            t.letter(s, &on[..n]);
            if let Some(d) = wait {
                let at = t.at;
                if let Some((_, e)) = t.restyle(at.saturating_sub(s.len()), at, &d.attrs(), false) {
                    t.at = e;
                }
            }
        });
        self.moved();
    }

    pub fn enter(&mut self, doc: &mut Doc) {
        here(doc, self.kind, |t| t.enter());
        self.moved();
    }

    pub fn backspace(&mut self, doc: &mut Doc) {
        here(doc, self.kind, |t| t.backspace());
        self.moved();
    }

    pub fn delete(&mut self, doc: &mut Doc) {
        here(doc, self.kind, |t| t.delete());
        self.moved();
    }

    pub fn delete_range(&mut self, doc: &mut Doc, s: usize, e: usize) {
        let (mut s, mut e) = (s.min(e), e.max(s));
        if e - s > PIECE && self.kind == Kind::Md {
            // Whole parts in the middle go at once.
            let (a, z) = {
                let p = doc.big.parts.borrow();
                (p.get(p.of(s) + 2).0, p.get(p.of(e).saturating_sub(1)).0)
            };
            if a > s && z > a {
                doc.at = s;
                doc.splice(a, z, b"");
                e -= z - a;
            }
        }
        doc.at = doc.at.clamp(s, e);
        (s, e) = (s.min(doc.n), e.min(doc.n));
        edit(doc, self.kind, (s, e), |t, a| t.delete_range(s - a, e - a));
        self.moved();
    }

    /// Tab: the next cell or a deeper item, else four spaces.
    pub fn tab(&mut self, doc: &mut Doc, back: bool) {
        let done = here(doc, self.kind, |t| t.tab(back));
        if !done && !back && !matches!(self.block(doc).what, What::Cell { .. } | What::Item { .. }) {
            for _ in 0..4 {
                self.letter(doc, b" ");
            }
        }
        self.moved();
    }

    /// Pasted text: Quill's own marks as they are; other text into a web
    /// page letter by letter, so its lines become paragraphs.
    pub fn paste(&mut self, doc: &mut Doc, text: &str) {
        if self.kind == Kind::Md || text.contains("</") {
            doc.at = doc.at.min(doc.n);
            doc.insert(text.as_bytes());
        } else {
            for ch in text.chars() {
                match ch {
                    '\n' => self.enter(doc),
                    '\r' => {}
                    _ => self.letter(doc, ch.encode_utf8(&mut [0; 4]).as_bytes()),
                }
            }
        }
        self.moved();
    }

    pub fn block(&self, doc: &Doc) -> Block {
        doc.big.block(view(doc), doc.at)
    }

    /// The first and last place of the text, for *Select all*.
    pub fn all(&self, doc: &Doc) -> (usize, usize) {
        let (t, k) = (view(doc), self.kind);
        let first = doc.big.block(t, 0);
        let (a, z) = doc.big.parts.borrow().around(t, doc.n, doc.n);
        let from = if first.what.is_object() { first.outer.0 } else { first.inner.0 };
        (from, a + neo_page::snap(&t[a..z], k, z - a))
    }

    /// The word around the cursor.
    pub fn word(&self, doc: &mut Doc) -> Option<(usize, usize)> {
        edit(doc, self.kind, (doc.at, doc.at), |t, a| t.word().map(|(s, e)| (s + a, e + a)))
    }

    /// Bold, italics, code or strike: on the marked letters, on the word
    /// at the cursor in the marks view, else for the next letter.
    pub fn mark(&mut self, doc: &mut Doc, m: Mark, sel: Option<(usize, usize)>) {
        if matches!(self.block(doc).what, What::Code) {
            return;
        }
        let word = if self.on { None } else { self.word(doc) };
        match sel.or(word) {
            Some((s, e)) => {
                let off = all_have(doc, self.kind, m, s, e);
                let kind = self.kind;
                if let Some((_, e)) = pieces(doc, kind, (s, e), &mut |t, s, e| Some(t.toggle_to(m, s, e, off))) {
                    doc.at = e;
                }
                self.moved();
            }
            None => {
                let i = MARKS.iter().position(|&x| x == m).unwrap_or(0);
                self.pending ^= 1 << i;
            }
        }
    }

    /// Font, size, colour and so on: on the marked words, else on the
    /// next letter typed. The new ends of the marked part.
    pub fn dress(
        &mut self,
        doc: &mut Doc,
        d: Dress,
        clear: bool,
        sel: Option<(usize, usize)>,
    ) -> Option<(usize, usize)> {
        let Some((s, e)) = sel else {
            self.wait = if clear { None } else { Some(self.wait.unwrap_or_default().over(d)) };
            return None;
        };
        let set = d.attrs();
        let r = pieces(doc, self.kind, (s, e), &mut |t, s, e| t.restyle(s, e, &set, clear));
        if let Some((_, e)) = r {
            doc.at = e;
        }
        self.moved();
        r
    }

    /// The letters of a place get just this look (the brush, step 1681).
    pub fn repaint(
        &mut self,
        doc: &mut Doc,
        d: &Dress,
        marks: &[bool; 4],
        part: (usize, usize),
    ) -> Option<(usize, usize)> {
        let (set, kind) = (d.attrs(), self.kind);
        let mut r = pieces(doc, kind, part, &mut |t, s, e| t.restyle(s, e, &set, true))?;
        for (m, on) in MARKS.iter().zip(marks) {
            if *on && !all_have(doc, kind, *m, r.0, r.1) {
                r = pieces(doc, kind, r, &mut |t, s, e| Some(t.toggle_to(*m, s, e, false))).unwrap_or(r);
            }
        }
        self.moved();
        Some(r)
    }

    /// Changes the attributes of the paragraphs marked, or of this one.
    pub fn block_attrs(&mut self, doc: &mut Doc, sel: Option<(usize, usize)>, f: &dyn Fn(&mut Attrs)) -> bool {
        let (s, e) = sel.unwrap_or((doc.at, doc.at));
        let mut ok = true;
        pieces(doc, self.kind, (s.min(e), e.max(s)), &mut |t, s, e| {
            ok &= t.set_attrs(s, e, f);
            Some((s, e))
        });
        self.moved();
        ok
    }

    /// Another of the library's edits, around the cursor.
    pub fn change<R>(&mut self, doc: &mut Doc, f: impl FnOnce(&mut Text) -> R) -> R {
        let r = here(doc, self.kind, f);
        self.moved();
        r
    }

    /// The document's own settings, which stand at its start.
    pub fn settings<R>(&mut self, doc: &mut Doc, f: impl FnOnce(&mut Text) -> R) -> R {
        let (at, was) = (doc.at, doc.n);
        doc.at = 0;
        let r = here(doc, self.kind, f);
        // The cursor keeps its letter.
        doc.at = (at + doc.n).saturating_sub(was).max(neo_page::rich::front(view(doc)).1);
        self.moved();
        r
    }

    /// A style of the gallery on the marked paragraphs, or on this one.
    pub fn set_style(&mut self, doc: &mut Doc, (s, e): (usize, usize), st: neo_page::rich::Style) {
        pieces(doc, self.kind, (s, e), &mut |t, s, e| {
            t.set_style(s, e, st);
            Some((s, e))
        });
        self.moved();
    }

    /// The letter's font, size and look at the cursor, with what waits.
    pub fn face_at(&self, doc: &Doc, s: &Set) -> (Txt, u16, Look) {
        let t = view(doc);
        let b = self.block(doc);
        let look = neo_page::look_in(t, self.kind, &b, doc.at);
        let own = neo_page::attrs(t, self.kind, &b);
        let a = s.sheet.get(neo_page::style_of(t, self.kind, &b)).over(&own);
        let normal = s.sheet.get(neo_page::rich::Style::Normal);
        let mut font = Txt::new();
        let named = look.font_name(t);
        font.push(if named.is_empty() { a.font.or(normal.font).unwrap_or("") } else { named });
        let mut half = if look.half > 0 { look.half } else { a.size.or(normal.size).unwrap_or(24) };
        let mut look = look;
        if let Some(w) = self.wait {
            font = w.font.unwrap_or(font);
            half = w.size.unwrap_or(half);
            look.under = w.under.unwrap_or(look.under);
            look.raise = w.raise.unwrap_or(look.raise);
            look.color = w.color.map_or(look.color, |c| c | neo_page::COLOR);
            look.mark = w.mark.map_or(look.mark, |c| c | neo_page::COLOR);
        }
        (font, half, look)
    }

    /// What of `MARKS` is on at the cursor or waits for the next letter.
    pub fn lit(&self, look: &Look, i: usize) -> bool {
        look.has(MARKS[i]) != (self.pending >> i & 1 != 0)
    }

    /// A style button: what `ESC O a` to `ESC O o` do. True when the text
    /// may have changed.
    pub fn style(&mut self, doc: &mut Doc, key: u8, sel: Option<(usize, usize)>) {
        let item = |number, tick| What::Item { depth: 0, number, tick };
        let what = match key {
            b'a' => What::Para,
            b'b' => What::Head(1),
            b'c' => What::Head(2),
            b'd' => What::Head(3),
            b'h' => item(0, 0),
            b'i' => item(1, 0),
            b'j' => item(0, 1),
            b'k' => What::Quote,
            b'l' => What::Code,
            b'e' => return self.mark(doc, Mark::Italic, sel),
            b'f' => return self.mark(doc, Mark::Strike, sel),
            b'g' => return self.mark(doc, Mark::Code, sel),
            b'm' => {
                here(doc, self.kind, |t| t.table(3, 3));
                return self.moved();
            }
            b'o' => {
                here(doc, self.kind, |t| t.rule());
                return self.moved();
            }
            _ => return,
        };
        let (s, e) = sel.unwrap_or((doc.at, doc.at));
        // Marked paragraphs that are it already become words again.
        let what = if all_are(doc, s, e, what) { What::Para } else { what };
        self.blocks(doc, (s, e), what);
        self.moved();
    }

    /// Makes every marked block `what`; numbers go on, so from the first
    /// piece to the last.
    pub fn blocks(&mut self, doc: &mut Doc, (s, e): (usize, usize), what: What) {
        let (mut from, mut left) = (s, doc.n - e);
        loop {
            let e = doc.n - left;
            let to = if e - from <= PIECE || self.kind == Kind::Html {
                e
            } else {
                let p = doc.big.parts.borrow();
                p.get(p.of(from + PIECE)).0
            };
            let end = if to < e { from + doc.text()[from..to].trim_end_matches('\n').len() } else { to };
            let after = doc.n - to;
            if from != s {
                doc.at = from;
            }
            edit(doc, self.kind, (from, end), |t, a| t.set_blocks_to(from - a, end - a, what));
            if to >= e {
                break;
            }
            from = doc.n - after;
            left = left.min(doc.n);
        }
    }

    /// Asks for a link's address (the one there now is in the box) or a
    /// picture's file.
    pub fn ask(&mut self, doc: &Doc, what: Ask) {
        self.ask = Some(what);
        let now = match what {
            Ask::Link => neo_page::address_in(view(doc), self.kind, &self.block(doc), doc.at),
            Ask::Words => {
                let b = self.block(doc);
                (b.what == What::Picture).then(|| neo_page::picture(view(doc), self.kind, &b).1)
            }
            Ask::Picture => None,
        };
        let now = now.unwrap_or("").as_bytes();
        self.field_n = now.len().min(self.field.len());
        self.field[..self.field_n].copy_from_slice(&now[..self.field_n]);
    }

    fn asked(&self) -> &str {
        core::str::from_utf8(&self.field[..self.field_n]).unwrap_or("").trim()
    }

    /// A key while the box is open; true when Enter closed it and the text
    /// is to be changed with `answer`.
    pub fn ask_key(&mut self, b: u8) -> bool {
        match b {
            b'\r' | b'\n' => return true,
            0x08 | 0x7F => {
                while self.field_n > 0 {
                    self.field_n -= 1;
                    if self.field[self.field_n] & 0xC0 != 0x80 {
                        break;
                    }
                }
            }
            0x15 => self.field_n = 0,
            0x16 => {
                let t = crate::clip::get();
                for c in t.bytes().take_while(|&c| c >= 0x20) {
                    self.ask_key(c);
                }
            }
            // Signs that would end the address in the text stay out.
            b'"' | b'<' | b'>' | b'(' | b')' => {}
            c if c >= 0x20 && self.field_n < self.field.len() => {
                self.field[self.field_n] = c;
                self.field_n += 1;
            }
            _ => {}
        }
        false
    }

    pub fn answer(&mut self, doc: &mut Doc, sel: Option<(usize, usize)>) {
        let Some(what) = self.ask.take() else { return };
        let field = self.field;
        let n = self.field_n;
        let text = core::str::from_utf8(&field[..n]).unwrap_or("").trim();
        match what {
            Ask::Link => {
                let word = self.word(doc);
                let (s, e) = sel.or(word).unwrap_or((doc.at, doc.at));
                edit(doc, self.kind, (s, e), |t, a| t.link(s - a, e - a, text));
            }
            Ask::Picture if !text.is_empty() => {
                let name = text.rsplit(['/', ':']).next().unwrap_or(text);
                let words = name.rsplit_once('.').map_or(name, |x| x.0);
                here(doc, self.kind, |t| t.picture(text, words));
            }
            Ask::Picture => {}
            Ask::Words => {
                let b = self.block(doc);
                if b.what == What::Picture && self.kind == Kind::Md {
                    // `![words](file)`: the words are written again.
                    let (_, old) = neo_page::picture(view(doc), self.kind, &b);
                    let n = old.len();
                    let at = b.outer.0 + 2;
                    doc.splice(at, at + n, text.as_bytes());
                    doc.at = b.outer.0;
                }
            }
        }
        self.moved();
    }

    /// The strip under the buttons; what is on at the cursor is lit.
    pub fn draw_strip(&self, c: &Canvas, doc: &Doc, e: Env) {
        if self.paged() {
            match crate::quilltabs::mode() {
                0 => return crate::quilltabs::draw(self, c, doc, &Set::of(doc, self.kind, e.shell, e.folder)),
                1 => {}
                _ => return,
            }
            return crate::quillstrip::draw(self, c, doc, &Set::of(doc, self.kind, e.shell, e.folder));
        }
        c.rect(0, TB, w(), SB, BAR);
        c.rect(0, TOP - 1, w(), 1, 0xC8C4BA);
        let what = self.block(doc).what;
        let look = neo_page::look_in(view(doc), self.kind, &self.block(doc), doc.at);
        let has = |i: usize| look.has(MARKS[i]) != (self.pending >> i & 1 != 0);
        for (k, s) in STYLES.iter().enumerate() {
            let lit = match k {
                0 => matches!(what, What::Para | What::Empty),
                1..=3 => what == What::Head(k as u8),
                4 => has(0) && !matches!(what, What::Head(_)),
                5 => has(1),
                6 => has(3),
                7 => has(2) && what != What::Code,
                8 => matches!(what, What::Item { number: 0, tick: 0, .. }),
                9 => matches!(what, What::Item { number: 1.., .. }),
                10 => matches!(what, What::Item { tick: 1.., .. }),
                11 => what == What::Quote,
                12 => what == What::Code,
                13 => matches!(what, What::Cell { .. }),
                16 => !self.on,
                _ => false,
            };
            let (x, w) = style_at(k);
            let y = TB + 2;
            c.rect(x, y, w, SB - 6, if lit { ACCENT } else { 0xF4F2EC });
            c.frame(x, y, w, SB - 6, if self.strip == Some(k) { INK } else { LINE });
            if self.strip == Some(k) {
                c.frame(x + 1, y + 1, w - 2, SB - 8, INK);
            }
            let ink = if lit { 0xFFFFFF } else { INK };
            // B is heavy, I leans and S is struck, as what they do.
            let pen = Pen { size: 16, bold: k == 4, italic: k == 5 };
            let mut at = x + 6;
            for ch in tr(s.0, s.1).as_str().chars() {
                at = c.glyph(at, y + 1, ch, pen, ink);
            }
            if k == 6 {
                c.rect(x + 4, y + 9, w - 8, 1, ink);
            }
        }
    }

    /// F6 and the arrows on the strip; the keys to type when one is
    /// pressed.
    pub fn strip_key(&mut self, on: bool) {
        let n = match (self.paged(), crate::quilltabs::on()) {
            (true, true) => crate::quilltabs::count(),
            (true, false) => crate::quillstrip::ALL.len(),
            _ => STYLES.len(),
        };
        if let Some(k) = self.strip {
            self.strip = Some(if on { (k + 1) % n } else { (k + n - 1) % n });
        }
    }

    pub fn strip_press(&self) -> &'static [u8] {
        let paged = self.paged();
        self.strip.map_or(b"", |k| if paged { crate::quillstrip::ALL[k].keys } else { STYLES[k].2 })
    }

    /// The sheet with the text. `folder` is the document's, for pictures.
    pub fn draw(&mut self, c: &Canvas, doc: &Doc, sel: Option<(usize, usize)>, e: Env) {
        if self.paged() {
            let s = Set::of(doc, self.kind, e.shell, e.folder);
            let follow = self.follow;
            return self.place.draw(c, &s, doc, sel, follow);
        }
        let (shell, folder) = (e.shell, e.folder);
        let (text, kind) = (view(doc), self.kind);
        let _ = kind;
        let (cur, tall) = neo_page::caret_on(&|f| self.rows(doc, Near::At(doc.at), f), doc.at);
        if self.follow {
            // The cursor's row stays on the screen, a row from its edge.
            if cur.y + MARGIN - 8 < self.top {
                self.top = cur.y + MARGIN - 8;
            }
            if cur.y + cur.h + MARGIN + 8 > self.top + seen() {
                self.top = cur.y + cur.h + MARGIN + 8 - seen();
            }
        }
        self.top = self.top.clamp(0, (tall + 2 * MARGIN - seen()).max(0));
        c.set_clip((0, TOP, w(), seen()));
        c.rect(0, TOP, w(), seen(), DESK);
        let bottom = (TOP + tall + 2 * MARGIN - self.top).max(TOP + seen());
        c.rect(sheet_at().0 + sheet_at().1, TOP, 3, bottom - TOP, 0xB4B0A6);
        c.rect(sheet_at().0, TOP, sheet_at().1, bottom - TOP, PAPER);
        c.frame(sheet_at().0, TOP - 1 - self.top, sheet_at().1, bottom - TOP + self.top + 2, LINE);
        let y0 = TOP + MARGIN - self.top;
        self.rows(doc, Near::Y(self.top - MARGIN - 8, self.top + seen() + 8), &mut |r| {
            let y = r.y + y0;
            let (ax, ay, aw, ah) = r.around;
            if ay + y0 + ah < TOP - 8 || ay + y0 > TOP + seen() + 8 {
                return;
            }
            let x = r.x + X0;
            match r.block.what {
                What::Item { number, tick, .. } if r.first => {
                    if tick > 0 {
                        c.rect(x - 20, y + 3, 13, 13, PAPER);
                        c.frame(x - 20, y + 3, 13, 13, INK);
                        if tick == 2 {
                            c.line(x - 17, y + 9, x - 14, y + 12, 2, ACCENT);
                            c.line(x - 14, y + 12, x - 10, y + 5, 2, ACCENT);
                        }
                    } else if number > 0 {
                        let mut t = Txt::new();
                        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}.", number));
                        c.text(x - 4 - t.as_str().len() as i32 * 8, y + 2, t.as_str(), 1, INK);
                    } else {
                        c.disc(x - 12, y + 10, 2, INK);
                    }
                }
                What::Quote => c.rect(X0 + 4, y - 1, 3, r.h + 2, LINE),
                What::Code => {
                    let (up, down) = (if r.first { 6 } else { 0 }, if r.last { 6 } else { 0 });
                    c.rect(X0, y - up, wide(), r.h + up + down, GREY);
                }
                What::Cell { head, .. } if r.first => {
                    c.rect(ax + X0, ay + y0, aw + 1, ah + 1, if head { GREY } else { PAPER });
                    c.frame(ax + X0, ay + y0, aw + 1, ah + 1, LINE);
                }
                _ => {}
            }
            let marked = |l: &Letter| sel.is_some_and(|(s, e)| l.at >= s && l.at < e);
            if r.block.what.is_object() {
                let on = r.letters.first().is_some_and(|p| marked(&p.l));
                self.object(c, text, &r.block, (x, y, r.w, r.h), on, shell, folder);
                return;
            }
            for p in r.letters {
                let px = p.x + X0;
                let l = &p.l;
                if marked(l) {
                    c.rect(px, y, p.w.max(3), r.h, SELECT);
                } else if l.look.code && r.block.what != What::Code {
                    c.rect(px, y + 1, p.w, r.h - 2, GREY);
                }
            }
            for p in r.letters {
                self.one(c, p.x + X0, y, r.h, &p.l, r.block.what);
            }
            if !matches!(r.block.what, What::Code) {
                mistakes(c, r, y);
            }
        });
        // The cursor: a thin bar as high as its letters.
        let y = cur.y + y0;
        c.rect(cur.x + X0 - 1, y + 1, 2, cur.h - 2, ACCENT);
        c.clear_clip();
    }

    fn one(&self, c: &Canvas, x: i32, y: i32, h: i32, l: &Letter, what: What) {
        let Look { bold, italic, link, strike, note, .. } = l.look;
        let size = l.look.size.max(16) as i32;
        if l.ch == '\t' {
            return;
        }
        if l.ch == neo_page::OBJECT {
            // A picture inside a line of text.
            c.rect(x + 2, y + 2, 44, h - 4, GREY);
            c.frame(x + 2, y + 2, 44, h - 4, LINE);
            c.text(x + 8, y + 2, tr("slika", "image").as_str().get(..4).unwrap_or(""), 1, MUTED);
            return;
        }
        let ink = if link || note {
            ACCENT
        } else if what == What::Quote {
            0x4A4A4A
        } else {
            INK
        };
        let ty = if note { y - 2 } else { y + (h - size) / 2 };
        c.glyph(x, ty, l.ch, Pen { size, bold, italic }, ink);
        if link {
            c.rect(x, ty + size - 1, size / 2, 1, ink);
        }
        if strike {
            c.rect(x, ty + size / 2 + 1, size / 2, 1, ink);
        }
    }

    /// A line, a picture or the grey box around HTML Quill does not know.
    #[allow(clippy::too_many_arguments)]
    fn object(
        &self,
        c: &Canvas,
        text: &str,
        b: &Block,
        (x, y, w, h): (i32, i32, i32, i32),
        on: bool,
        shell: &crate::Shell,
        folder: &str,
    ) {
        if on {
            c.rect(x, y, w, h, SELECT);
        }
        match b.what {
            What::Rule => c.rect(x, y + h / 2, w, 1, MUTED),
            What::Picture => {
                let (file, words) = neo_page::picture(text, self.kind, b);
                let mut path = Txt::new();
                if !file.contains(':') {
                    path.push(if folder.is_empty() { "DH0:" } else { folder });
                }
                path.push(file);
                let t = shell.picture(path.as_str());
                let (tw, th) = t.map_or((160, 60), |t| (t.w as i32, t.h as i32));
                let (px, py) = (x + (w - tw) / 2, y + (h - 24 - th) / 2);
                match t {
                    Some(t) => {
                        for yy in 0..th {
                            for xx in 0..tw {
                                c.put(px + xx, py + yy, t.px[yy as usize * neo_gfx::thumb::SIDE + xx as usize]);
                            }
                        }
                    }
                    None => {
                        c.rect(px, py, tw, th, GREY);
                        middle(c, x, w, py + th / 2 - 8, tr("(nema slike)", "(no picture)").as_str(), MUTED);
                    }
                }
                c.frame(px - 1, py - 1, tw + 2, th + 2, LINE);
                middle(c, x, w, y + h - 20, if words.is_empty() { file } else { words }, MUTED);
            }
            _ => {
                c.rect(x, y, w, h, GREY);
                c.frame(x, y, w, h, LINE);
                let first = text[b.outer.0..b.outer.1].lines().next().unwrap_or("");
                let cut = first.char_indices().nth(((w - 16) / 8) as usize).map_or(first.len(), |k| k.0);
                c.text(x + 8, y + 4, &first[..cut], 1, MUTED);
            }
        }
    }

    /// The status line's middle: where the link at the cursor goes.
    pub fn address<'a>(&self, doc: &'a Doc) -> Option<&'a str> {
        self.on.then(|| neo_page::address_in(view(doc), self.kind, &self.block(doc), doc.at)).flatten()
    }

    /// The box over the status line.
    pub fn draw_ask(&self, c: &Canvas) {
        let Some(what) = self.ask else { return };
        let y = h() - LH - 6;
        c.rect(0, y, w(), LH + 6, 0xFFF4C8);
        let head = match what {
            Ask::Link => tr("Adresa linka: ", "Link address: "),
            Ask::Picture => tr("Fajl slike: ", "Picture file: "),
            Ask::Words => tr("Potpis slike: ", "Words under it: "),
        };
        let x = c.label(8, y + 3, head.as_str(), INK);
        // The end of a long address is what is being typed.
        let t = self.asked();
        let skip = t.chars().count().saturating_sub(28);
        let from = t.char_indices().nth(skip).map_or(t.len(), |k| k.0);
        let x = c.label(x, y + 3, &t[from..], INK);
        c.rect(x, y + 3, 2, LH, ACCENT);
        let hint = tr("Enter stavlja · Esc odustaje", "Enter puts in · Esc cancels");
        c.label(w() - 40 - neo_gfx::label_width(hint.as_str()), y + 3, hint.as_str(), MUTED);
    }
}

/// Whether every letter from `s` to `e` has the mark (the whole part is
/// read once, whatever its length).
fn all_have(doc: &Doc, kind: Kind, m: Mark, s: usize, e: usize) -> bool {
    let (mut some, mut all) = (false, true);
    let t = view(doc);
    doc.big.parts.borrow().blocks(t, s, e, &mut |b| {
        if b.outer.1 < s || b.outer.0 > e || !all {
            return;
        }
        let own = matches!(b.what, What::Head(_)) && m == Mark::Bold;
        neo_page::letters(t, kind, b, &mut |l| {
            if l.at >= s && l.at < e && l.ch != ' ' {
                some = true;
                all &= l.look.has(m) && !own;
            }
        });
    });
    some && all
}

/// Whether every marked block is `what` already.
fn all_are(doc: &Doc, s: usize, e: usize, what: What) -> bool {
    let t = view(doc);
    let (a, z) = (doc.big.block(t, s).outer.0, doc.big.block(t, e).outer.0);
    let mut all = true;
    doc.big.parts.borrow().blocks(t, a, z, &mut |b| {
        if b.outer.0 >= a && b.outer.0 <= z {
            all &= neo_page::edit::alike(b.what, what) || b.what == What::Empty && b.outer.0 != a;
        }
    });
    all
}

/// `QUILL PRINTED <file>` (SR `PERO ODSTAMPANO`): what is on the printed page and
/// how high it is, and what Quill keeps in a grey box as it is.
pub fn describe(file: &str, text: &str, kind: Kind) {
    let (mut heads, mut paras, mut items, mut tables, mut pictures, mut boxes) = (0, 0, 0, 0, 0, 0);
    neo_page::blocks(text, kind, &mut |b| match b.what {
        What::Head(_) => heads += 1,
        What::Item { .. } => items += 1,
        What::Cell { row: 0, col: 0, .. } => tables += 1,
        What::Picture => pictures += 1,
        What::Box => boxes += 1,
        What::Para | What::Quote | What::Code => paras += 1,
        _ => {}
    });
    let mut rows = 0;
    let tall = neo_page::lay(text, kind, wide(), &width, &mut |_| rows += 1);
    println!("{} {}", tr("Kao odštampano:", "As printed:"), file);
    println!(
        "  {} {}, {} {}, {} {}, {} {}, {} {}",
        tr("naslova", "headings"),
        heads,
        tr("pasusa", "paragraphs"),
        paras,
        tr("stavki", "items"),
        items,
        tr("tabela", "tables"),
        tables,
        tr("slika", "pictures"),
        pictures
    );
    println!("  {} {}, {} {} {}", tr("redova", "rows"), rows, tr("visina", "height"), tall, tr("tačaka", "pixels"));
    if boxes > 0 {
        println!(
            "  {} {}",
            boxes,
            tr(
                "delova Pero ne poznaje: ostaju kakvi jesu, u sivom okviru.",
                "parts Quill does not know: they stay as they are, in a grey box."
            )
        );
    }
}

fn middle(c: &Canvas, x: i32, w: i32, y: i32, t: &str, ink: u32) {
    let cut = t.char_indices().nth((w / 8) as usize).map_or(t.len(), |k| k.0);
    c.text(x + (w - t[..cut].chars().count() as i32 * 8) / 2, y, &t[..cut], 1, ink);
}

/// Red dots under the words of a row the spelling check knows as wrong.
fn mistakes(c: &Canvas, r: &neo_page::Row, y: i32) {
    let mut word = [0u8; 64];
    let mut k = 0;
    while k < r.letters.len() {
        let from = k;
        let mut n = 0;
        while let Some(p) = r.letters.get(k).filter(|p| p.l.ch.is_alphabetic()) {
            if n + 4 <= word.len() {
                n += p.l.ch.encode_utf8(&mut word[n..]).len();
            }
            k += 1;
        }
        if k > from && crate::spell::wrong(core::str::from_utf8(&word[..n]).unwrap_or("")).is_some() {
            let (mut x, to) = (r.letters[from].x, r.letters[k - 1].x + r.letters[k - 1].w);
            while x < to {
                c.rect(x + X0, y + r.h - 2, 2, 1, crate::quillwin::MISTAKE);
                x += 3;
            }
        }
        k += 1;
    }
}
