//! Quill's window (steps 194 and 195, the window part; SR *Pero*): `QUILL
//! OPEN <file>` (SR `PERO OTVORI`) opens the document in a window of its
//! own on the desk, built on the base for windows (617 to 619).
//!
//! - Typing goes where the cursor is (Serbian letters too, as UTF-8);
//!   Enter starts a new line, Backspace takes the letter before the
//!   cursor, the arrows, Home and End move.
//! - In Markdown the marks show only on the cursor's line (step 195): the
//!   other lines are shown formatted, headings in the accent and underlined,
//!   list items with a bullet, `**bold**` and `[links](...)` without their
//!   marks. Text and HTML documents are shown as they are.
//! - Step 1433: Markdown and HTML open *as printed* (`quillpage`); F5
//!   switches to the marks and back, the style strip works in both.
//! - The bottom line says the mode, the line and the words; Ctrl+S saves;
//!   Esc (or the close box) saves what changed and closes, so nothing is
//!   lost (as QUILL WRITE, step 1232).
//! - F1 shows the keys (step 733); `MANUAL QUILL` is the chapter of the
//!   manual (steps 734, 735).
//!
//! End user: a writing window. Power user: the same file, its mode from
//! its name, EXPORT from Neo DOS afterwards.
//!
//! Inspired by: Typora's live Markdown (2016), Bear's hidden marks (2016),
//! the Amiga's Ed and CygnusEd (1987), Mac Write (1984).

use crate::quillbig::{Big, MAX};
use crate::quillbrush::{self, Brush, Preview};
use crate::quillcodes::Reveal;
use crate::quilldress::{self, Answer, Panel};
use crate::quillfix::Fixer;
use crate::quillkeys::{Did, Keys};
use crate::quillmacro::{self, Ear, Macros};
use crate::quillmini::Mini;
use crate::quillnav::{self, Nav};
use crate::quillpage::{Ask, Env, Page};
use crate::quillpaper::Set;
use crate::quillphrase::{self, Got, Picker};
use crate::quillpics::Moment;
use crate::quillsheet::Pull;
use crate::quillside::{self, Out, Side};
use crate::quillstart::{self, Chosen};
use crate::quillstyle::{self, Hold};
use crate::quilltabs;
use crate::quilltell::{self, Said, Tell};
use crate::quillwrite;
use crate::{tr, Shell};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::{Canvas, Event, Window};
use neo_page::big::Swap;
use neo_rt::println;

const CW: i32 = 8;
pub const LH: i32 = 16;
/// The window's inside: 640x400 when it opens, as large as it is pulled
/// after that (step 1601).
static SIZE: AtomicU32 = AtomicU32::new(LEAST);
const LEAST: u32 = 640 << 16 | 400;
const LARGEST: (i32, i32) = (1920, 1056);
pub fn w() -> i32 {
    (SIZE.load(Relaxed) >> 16) as i32
}
pub fn h() -> i32 {
    (SIZE.load(Relaxed) & 0xFFFF) as i32
}
fn resized(w: i32, h: i32) {
    SIZE.store((w.clamp(640, LARGEST.0) as u32) << 16 | h.clamp(400, LARGEST.1) as u32, Relaxed);
}
/// Boxes 640 wide stand in the middle of a wider window.
fn mid() -> i32 {
    (w() - 640) / 2
}
/// Letters on a line (a longer line wraps).
fn cols() -> usize {
    ((w() - 16) / CW) as usize
}
/// Lines of text in the window, above the status line.
fn shown() -> usize {
    ((h() - y0() - 4 - LH - 6 - crate::quillcodes::tall()) / LH) as usize
}
/// The button strip on top (round 56, the owner: Quill usable without
/// shortcuts): its height, and where the text starts below it.
pub const TB: i32 = 24;
fn y0() -> i32 {
    TB + 4 + if STRIP.load(Relaxed) { crate::quillpage::SB } else { 0 }
}
/// Whether the document has the style strip (Markdown and HTML do).
static STRIP: AtomicBool = AtomicBool::new(false);

const PAGE: u32 = 0xFBFAF6;
pub const INK: u32 = 0x1E1E1E;
pub const MUTED: u32 = 0x7A7A7A;
pub const ACCENT: u32 = 0x2F6FD0;
pub const BAR: u32 = 0xE4E2DC;
pub const SELECT: u32 = 0xBFD4F2;
/// The red of a spelling mistake (step 759).
pub const MISTAKE: u32 = 0xD03030;

/// The document being written: its bytes, the cursor (a byte offset on a
/// letter's start) and whether it changed since it was saved.
pub struct Doc<'a> {
    pub b: &'a mut [u8],
    pub n: usize,
    pub at: usize,
    pub changed: bool,
    /// Its parts, pages and changes (step 1660).
    pub big: &'a Big,
    /// The bytes are whole letters of UTF-8.
    whole: bool,
    /// Something did not fit any more.
    pub full: bool,
    /// Where the cursor was when the step began: undo puts it back there.
    from: Option<usize>,
}

/// The document before a look was tried on it.
pub struct Aside {
    log: (usize, usize),
    at: usize,
    changed: bool,
    from: Option<usize>,
}
/// Bytes of changes a tried look needs free.
const ROOM: usize = 512 << 10;

impl Doc<'_> {
    pub fn text(&self) -> &str {
        if !self.whole {
            return "";
        }
        // Safe: checked when the file was read, and `splice` checks what
        // each change puts in and where.
        unsafe { core::str::from_utf8_unchecked(&self.b[..self.n]) }
    }

    /// The one way the text changes: `with` in the place of `s..e`. The
    /// cursor stays where it is. False when it does not fit.
    pub fn splice(&mut self, s: usize, e: usize, with: &[u8]) -> bool {
        let (s, e) = (s.min(self.n), e.min(self.n).max(s.min(self.n)));
        if s == e && with.is_empty() {
            return true;
        }
        if self.n - (e - s) + with.len() > self.b.len() {
            self.full = true;
            return false;
        }
        let from = self.from.take().unwrap_or(self.at);
        self.big.log.borrow_mut().add(s, &self.b[s..e], with, from);
        self.put(s, e, with);
        true
    }

    fn put(&mut self, s: usize, e: usize, with: &[u8]) {
        let begins = |b: &[u8], n: usize, k: usize| k >= n || b[k] & 0xC0 != 0x80;
        let good = self.whole && begins(self.b, self.n, s) && begins(self.b, self.n, e);
        self.b.copy_within(e..self.n, s + with.len());
        self.b[s..s + with.len()].copy_from_slice(with);
        self.n = self.n - (e - s) + with.len();
        self.whole =
            if good { core::str::from_utf8(with).is_ok() } else { core::str::from_utf8(&self.b[..self.n]).is_ok() };
        self.at = self.at.min(self.n);
        self.changed = true;
        self.big.changed(self.text(), s, e - s, if self.whole { with.len() } else { 0 });
    }

    /// What is changed from here on is a step of its own for undo.
    pub fn step(&mut self) {
        self.from = Some(self.at);
        self.big.log.borrow_mut().step();
    }
    pub fn log_cursor(&self) {
        self.big.log.borrow_mut().cursor(self.at);
    }
    fn undo(&mut self, again: bool) -> bool {
        let big = self.big;
        let mut log = big.log.borrow_mut();
        let mut one = |s: &Swap| {
            self.put(s.at, s.at + s.was, s.with);
            self.at = s.cursor.min(self.n);
        };
        if again {
            log.again(&mut one)
        } else {
            log.back(&mut one)
        }
    }

    /// What comes next is only tried (step 1681); `put_back` ends it.
    pub fn aside(&mut self) -> Option<Aside> {
        let log = self.big.log.borrow_mut().aside(ROOM)?;
        let from = self.from.take();
        Some(Aside { log, at: self.at, changed: self.changed, from })
    }
    pub fn put_back(&mut self, a: Aside) {
        let big = self.big;
        big.log.borrow_mut().aside_back(a.log, &mut |s: &Swap| self.put(s.at, s.at + s.was, s.with));
        (self.at, self.changed, self.from) = (a.at.min(self.n), a.changed, a.from);
    }

    /// Puts bytes in at the cursor.
    pub fn insert(&mut self, s: &[u8]) {
        let at = self.at;
        if self.splice(at, at, s) {
            self.at = at + s.len();
        }
    }
    /// The start of the letter before the cursor.
    fn prev(&self) -> usize {
        let mut i = self.at.saturating_sub(1);
        while i > 0 && self.b[i] & 0xC0 == 0x80 {
            i -= 1;
        }
        i
    }
    fn next(&self) -> usize {
        let mut i = (self.at + 1).min(self.n);
        while i < self.n && self.b[i] & 0xC0 == 0x80 {
            i += 1;
        }
        i
    }
    /// Takes out the bytes from `s` to `e`; the cursor goes to `s`.
    pub fn delete(&mut self, s: usize, e: usize) {
        let (s, e) = (s.min(self.n), e.min(self.n));
        if e <= s {
            return;
        }
        self.splice(s, e, b"");
        self.at = s;
    }
    pub fn backspace(&mut self) {
        if self.at == 0 {
            return;
        }
        self.delete(self.prev(), self.at);
    }
    /// Ctrl+Left: to the start of this word or the one before.
    pub fn word_left(&mut self) {
        while self.at > 0 && self.b[self.at - 1] == b' ' {
            self.at -= 1;
        }
        while self.at > 0 && !matches!(self.b[self.at - 1], b' ' | b'\n') {
            self.at -= 1;
        }
    }
    /// Ctrl+Right: past this word and the spaces after it.
    pub fn word_right(&mut self) {
        while self.at < self.n && !matches!(self.b[self.at], b' ' | b'\n') {
            self.at += 1;
        }
        while self.at < self.n && self.b[self.at] == b' ' {
            self.at += 1;
        }
    }
    pub fn left(&mut self) {
        self.at = self.prev();
    }
    pub fn right(&mut self) {
        self.at = self.next();
    }
    fn line_start(&self, at: usize) -> usize {
        self.b[..at].iter().rposition(|&c| c == b'\n').map_or(0, |i| i + 1)
    }
    fn line_end(&self, at: usize) -> usize {
        self.b[at..self.n].iter().position(|&c| c == b'\n').map_or(self.n, |i| at + i)
    }
    pub fn home(&mut self) {
        self.at = self.line_start(self.at);
    }
    pub fn end(&mut self) {
        self.at = self.line_end(self.at);
    }
    /// The cursor's column in letters.
    fn column(&self) -> usize {
        let s = self.line_start(self.at);
        core::str::from_utf8(&self.b[s..self.at]).map_or(0, |t| t.chars().count())
    }
    /// Moves to the same column on the line above (`up`) or below.
    pub fn vertical(&mut self, up: bool) {
        let col = self.column();
        let s = self.line_start(self.at);
        let target = if up {
            if s == 0 {
                return;
            }
            self.line_start(s - 1)
        } else {
            let e = self.line_end(self.at);
            if e >= self.n {
                return;
            }
            e + 1
        };
        let e = self.line_end(target);
        let line = core::str::from_utf8(&self.b[target..e]).unwrap_or("");
        let off = line.char_indices().nth(col).map_or(line.len(), |c| c.0);
        self.at = target + off;
    }
    /// The cursor's line number, from 1.
    pub fn line_no(&self) -> usize {
        self.b[..self.at].iter().filter(|&&c| c == b'\n').count() + 1
    }
    pub fn words(&self) -> usize {
        self.text().split_whitespace().count()
    }
}

/// The system's clipboard has 32 KB; what is longer Quill keeps itself, so
/// a chapter can go to another place, or to the next document opened.
static mut LONG: Option<(Moment, usize)> = None;

fn long_clip() -> &'static mut Option<(Moment, usize)> {
    // Safe: only Quill's window uses it, in the one thread of Neo DOS.
    unsafe { &mut *core::ptr::addr_of_mut!(LONG) }
}

fn keep_clip(t: &[u8]) {
    *long_clip() = None;
    if crate::clip::set(t) < t.len() {
        if let Some(mut m) = Moment::new(t.len()) {
            m[..t.len()].copy_from_slice(t);
            *long_clip() = Some((m, t.len()));
        }
    }
}

/// What the clipboard has, all of it when it is Quill's own.
fn clip_text() -> &'static str {
    let short = crate::clip::get();
    match long_clip() {
        Some((m, n)) if !short.is_empty() && m.starts_with(short.as_bytes()) => {
            core::str::from_utf8(&m[..*n]).unwrap_or(short)
        }
        _ => short,
    }
}

/// The selection from the anchor to the cursor, in order, if not empty.
fn range(anchor: Option<usize>, at: usize) -> Option<(usize, usize)> {
    let a = anchor?;
    (a != at).then(|| (a.min(at), a.max(at)))
}

/// A short word for the status line, in the system's language.
pub fn tr_static(sr: &'static str, en: &'static str) -> &'static str {
    if crate::dos_lang() >= 2 {
        sr
    } else {
        en
    }
}

/// Finds `what` after the cursor (from the top again at the end) and
/// selects it; says what happened.
fn find_next(doc: &mut Doc, what: &[u8], anchor: &mut Option<usize>) -> &'static str {
    if what.is_empty() {
        return tr_static("Ctrl+F: šta da tražim?", "Ctrl+F: what to find?");
    }
    let hay = &doc.b[..doc.n];
    let from = (doc.at + 1).min(doc.n);
    let hit = |start: usize, end: usize| {
        hay[start..end].windows(what.len()).position(|w| w.eq_ignore_ascii_case(what)).map(|k| k + start)
    };
    let found = if what.len() <= doc.n {
        hit(from, doc.n).or_else(|| hit(0, (from + what.len() - 1).min(doc.n)))
    } else {
        None
    };
    match found {
        Some(k) => {
            *anchor = Some(k);
            doc.at = k + what.len();
            tr_static("Nađeno (Ctrl+G sledeće).", "Found (Ctrl+G the next).")
        }
        None => tr_static("Nema toga u tekstu.", "Not in the text."),
    }
}

/// After a mark is put on or taken off, the words stay marked: what is
/// after them did not change, so their end is as far from the text's end.
fn still(doc: &mut Doc, sel: Option<(usize, usize)>, was: usize) -> Option<usize> {
    let (s, e) = sel?;
    let e = (doc.n + e).checked_sub(was)?;
    let t = doc.text();
    if e <= s || !t.is_char_boundary(s) || !t.is_char_boundary(e) {
        return None;
    }
    doc.at = e;
    Some(s)
}

/// What the window shows besides the text.
struct View<'a> {
    sel: Option<(usize, usize)>,
    find: Option<&'a str>,
    /// The *Replace with* text and whether typing goes there.
    repl: Option<(&'a str, bool)>,
    note: &'a str,
}

impl View<'_> {
    const EMPTY: View<'static> = View { sel: None, find: None, repl: None, note: "" };
}

/// How a Markdown line is shown when the cursor is not on it (step 195):
/// its style (0 plain, 1 heading, 2 sub-heading, 3 list item, 4 quote)
/// and its text without the marks at the start.
pub fn md_line(line: &str) -> (u8, &str) {
    let t = line.trim_start();
    if let Some(r) = t.strip_prefix("# ") {
        (1, r)
    } else if let Some(r) = t.strip_prefix("## ").or_else(|| t.strip_prefix("### ")) {
        (2, r)
    } else if let Some(r) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
        (3, r)
    } else if let Some(r) = t.strip_prefix("> ") {
        (4, r)
    } else {
        (0, line)
    }
}

/// A line's words without `**`, `*`, `` ` `` and with `[text](address)`
/// as its text only; the parts that were links or bold are marked so they
/// can be drawn in the accent.
pub fn md_inline(s: &str, mut f: impl FnMut(&str, bool)) {
    let mut rest = s;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("**") {
            let (inner, after) = r.split_once("**").unwrap_or((r, ""));
            f(inner, true);
            rest = after;
        } else if rest.starts_with('[') {
            let close = rest.find("](").and_then(|k| rest[k..].find(')').map(|e| (k, k + e)));
            match close {
                Some((k, e)) => {
                    f(&rest[1..k], true);
                    rest = &rest[e + 1..];
                }
                None => {
                    f("[", false);
                    rest = &rest[1..];
                }
            }
        } else {
            // Skip at least one whole letter (Serbian letters are two bytes).
            let first = rest.chars().next().map_or(1, char::len_utf8);
            let stop = rest[first..].find(['*', '[', '`']).map_or(rest.len(), |k| k + first);
            let part = &rest[..stop];
            f(part.trim_matches('`').trim_matches('*'), false);
            rest = &rest[stop..];
        }
    }
}

/// Step 759: a red dotted line under every word the spelling check knows
/// as wrong, in a piece of text drawn from x0 at row y.
fn underline_mistakes(c: &Canvas, x0: i32, y: i32, text: &str) {
    let mut col = 0i32;
    let mut word_start: Option<(i32, usize)> = None;
    let end_word = |start: Option<(i32, usize)>, upto: usize, col: i32| {
        if let Some((sc, sb)) = start {
            if crate::spell::wrong(&text[sb..upto]).is_some() {
                let mut x = x0 + sc * CW;
                while x < x0 + col * CW && x < w() - 8 {
                    c.rect(x, y + LH - 2, 2, 1, MISTAKE);
                    x += 3;
                }
            }
        }
    };
    for (bi, ch) in text.char_indices() {
        if ch.is_alphabetic() {
            if word_start.is_none() {
                word_start = Some((col, bi));
            }
        } else {
            end_word(word_start.take(), bi, col);
        }
        col += 1;
    }
    end_word(word_start, text.len(), col);
}

/// The word around the cursor, as byte offsets (empty when none).
fn word_at_cursor(doc: &Doc) -> (usize, usize) {
    let t = doc.text();
    let at = doc.at.min(t.len());
    let s = t[..at].char_indices().rev().take_while(|(_, c)| c.is_alphabetic()).last().map_or(at, |(i, _)| i);
    let e = t[at..].char_indices().find(|(_, c)| !c.is_alphabetic()).map_or(t.len(), |(i, _)| at + i);
    (s, e.max(s))
}

/// Step 1664: whether there is a word the English thesaurus may know.
fn english_at_cursor(doc: &Doc) -> bool {
    let (s, e) = word_at_cursor(doc);
    e > s + 1 && doc.text()[s..e].is_ascii()
}

/// Step 1664: `;;name`, ended by `c` (not in the text yet when it is
/// Enter): the phrase goes in its place, as a step of its own.
fn phrase_typed(doc: &mut Doc, page: &mut Page, shell: &Shell, c: char) -> bool {
    let (from, long) = (page.block(doc).inner.0.min(doc.at), if c == '\n' { 0 } else { c.len_utf8() });
    let end = doc.at.saturating_sub(long).max(from);
    let Some((a, name)) = quillphrase::called(&doc.text()[from..end]) else { return false };
    let mut b = [0u8; quillphrase::MAX + 64];
    let Some(t) = quillphrase::text(shell, name, &mut b) else { return false };
    doc.step();
    doc.delete(from + a, end);
    page.paste(doc, t);
    doc.at = (doc.at + long).min(doc.n);
    doc.step();
    true
}

/// Runs a macro's program; what it asked for is done next.
fn play(shell: &mut Shell, name: &str) -> &'static str {
    if quillmacro::records() {
        return tr_static("Prvo završi snimanje (F9 pa 8).", "End the recording first (F9 then 8).");
    }
    if quillmacro::run(shell, name) {
        ""
    } else {
        tr_static("Tog makroa nema.", "There is no such macro.")
    }
}

/// Step 1665: the writing mode, and how the window was before it.
struct Writing {
    before: Option<(bool, bool, crate::quillpaper::Zoom)>,
    /// Focus was off, so it goes off again.
    focus: bool,
    /// Words of today before this document, and its words then.
    today: u32,
    start: u32,
}

impl Writing {
    fn words(&self, now: u32) -> u32 {
        self.today + now.saturating_sub(self.start)
    }

    fn begin(&mut self, win: &Window, page: &mut Page, now: u32) {
        self.before = Some((page.on, page.sheets, page.place.zoom));
        (page.on, page.sheets) = (true, true);
        page.place.zoom = match w().max(1000) {
            1700.. => crate::quillpaper::Zoom::Percent(150),
            1300.. => crate::quillpaper::Zoom::Percent(125),
            _ => crate::quillpaper::Zoom::Percent(100),
        };
        page.codes.focus = false;
        page.moved();
        (self.today, self.start) = (quillwrite::before(), now);
        quillwrite::set(true);
        self.focus = !crate::modes::focus_on();
        if self.focus {
            crate::setenv("focus work");
        }
        let _ = win.full(true);
    }

    /// The window is as it was; what Focus held back is shown.
    fn end(&mut self, win: &Window, page: &mut Page, now: u32) {
        let Some((on, sheets, zoom)) = self.before.take() else { return };
        (page.on, page.sheets, page.place.zoom) = (on, sheets, zoom);
        page.moved();
        quillwrite::keep_today(self.words(now));
        quillwrite::set(false);
        if core::mem::take(&mut self.focus) {
            crate::modes::focus("off");
        }
        let _ = win.full(false);
    }
}

/// Step 1412: whether the word at the cursor has the red dots (F7 can fix it).
fn mistake_at_cursor(doc: &Doc) -> bool {
    let (s, e) = word_at_cursor(doc);
    s < e && crate::spell::wrong(&doc.text()[s..e]).is_some()
}

/// Step 1412: Quill's right-click menu, built for the place clicked: Cut
/// and Copy only with a selection, *Fix this word* only on a word with red
/// dots. Each entry does what its key does, so the menu also teaches the
/// keys; the second list is the keys each entry types.
fn menu(sel: bool, mistake: bool, page: &Page, doc: &Doc) -> ([Entry<'static>; 17], [&'static [u8]; 17]) {
    let t = tr_static;
    let styled = STRIP.load(Relaxed);
    let on_picture = page.on && page.block(doc).what == neo_page::What::Picture;
    (
        [
            // Step 1664: on a word without a mistake, its synonyms.
            if mistake {
                Entry::new(t("Ispravi ovu reč", "Fix this word"), "F7").then_line()
            } else {
                Entry::new(t("Sinonimi (engleski)…", "Synonyms…"), "").when(english_at_cursor(doc)).then_line()
            },
            Entry::new(t("Iseci", "Cut"), "Ctrl+X").when(sel),
            Entry::new(t("Kopiraj", "Copy"), "Ctrl+C").when(sel),
            Entry::new(t("Nalepi", "Paste"), "Ctrl+V"),
            Entry::new(t("Izaberi sve", "Select all"), "Ctrl+A").then_line(),
            Entry::new(t("Podebljano", "Bold"), "Ctrl+B"),
            Entry::new(t("Kurziv", "Italics"), "Ctrl+I").when(styled),
            Entry::new(t("Link", "Link"), "Ctrl+K"),
            Entry::new(if on_picture { t("Slika…", "Picture…") } else { t("Tabela…", "Table…") }, "").when(styled),
            // Step 1662: symbols, footnotes, contents, find, keys and the
            // rest, one letter each; with them here the menu was taller
            // than the smallest window.
            Entry::new(t("Sve komande…", "All commands…"), "F9").then_line(),
            Entry::new(t("Vrati", "Undo"), "Ctrl+U").then_line(),
            Entry::new(
                if page.paged() {
                    t("Nacrt (jedan font)", "Draft (one font)")
                } else if page.on {
                    t("Pokaži oznake", "Show the marks")
                } else {
                    t("Prikaz stranice", "Page view")
                },
                "F5",
            )
            .when(styled),
            // Step 1661: the codes in a strip under the page.
            Entry::new(
                if page.codes.open {
                    t("Sakrij oznake ispod strane", "Hide the codes")
                } else {
                    t("Prikaži oznake ispod strane", "Show codes")
                },
                "Alt+F3",
            )
            .when(styled),
            // Step 1428: key sentences, dates, related texts beside it.
            Entry::new(t("Pomoć uz ovaj tekst…", "Help with this text…"), "F8").then_line(),
            // Step 1660: pages, words, size, how long opening took.
            Entry::new(t("Svojstva…", "Properties…"), "").when(styled),
            Entry::new(t("Pomoć", "Help"), "F1"),
            // Step 762: Prefs › Language and keyboard (spelling, keys).
            Entry::new(t("Podešavanja ovog programa", "Settings of this program"), "Win+,"),
        ],
        [
            if mistake { b"\x1bOV" } else { b"\x1b{S" },
            b"\x18",
            b"\x03",
            b"\x16",
            b"\x01",
            b"\x02",
            b"\x1bOe",
            b"\x0b",
            if on_picture { b"\x1b{p" } else { b"\x1b{m" },
            b"\x1bOX",
            b"\x15",
            b"\x1bOT",
            b"\x1b{K",
            b"\x1bOW",
            b"\x1b{o",
            b"\x1bOP",
            b"\0\x03",
        ],
    )
}

/// The right-click menu's colours: Quill's own.
const MENU_COLORS: Colors = Colors { page: PAGE, ink: INK, muted: MUTED, accent: ACCENT, line: 0xC8C4BA };

/// F7 (step 759): the word at the cursor, if the check knows it as wrong,
/// becomes the right one. True when it changed.
fn fix_word_at_cursor(doc: &mut Doc) -> bool {
    let t = doc.text();
    let at = doc.at.min(t.len());
    let s = t[..at].char_indices().rev().take_while(|(_, c)| c.is_alphabetic()).last().map_or(at, |(i, _)| i);
    let e = t[at..].char_indices().find(|(_, c)| !c.is_alphabetic()).map_or(t.len(), |(i, _)| at + i);
    if s >= e {
        return false;
    }
    let Some(right) = crate::spell::wrong(&t[s..e]) else { return false };
    let upper = t[s..e].chars().next().is_some_and(|c| c.is_uppercase());
    doc.delete(s, e);
    let mut buf = [0u8; 64];
    let mut n = 0;
    for (k, ch) in right.chars().enumerate() {
        let ch = if k == 0 && upper { ch.to_uppercase().next().unwrap_or(ch) } else { ch };
        let mut b = [0u8; 4];
        let enc = ch.encode_utf8(&mut b).as_bytes();
        if n + enc.len() > buf.len() {
            break;
        }
        buf[n..n + enc.len()].copy_from_slice(enc);
        n += enc.len();
    }
    doc.insert(&buf[..n]);
    true
}

/// Step 760: the symbols of the picker (Ctrl+P), with their keys 1 to 0.
const SYMBOLS: [(&str, &str, &str); 10] = [
    ("„", "otvoreni navodnik", "opening quote"),
    ("”", "zatvoreni navodnik", "closing quote"),
    ("–", "crtica", "en dash"),
    ("—", "duga crta", "em dash"),
    ("…", "tri tačke", "ellipsis"),
    ("€", "evro", "euro"),
    ("№", "broj", "number sign"),
    ("°", "stepen", "degree"),
    ("×", "puta", "times"),
    ("©", "autorsko pravo", "copyright"),
];

/// Ctrl+T (step 760): a table of contents from the headings, as
/// Markdown links, into `out`; how many bytes.
fn contents(doc: &Doc, out: &mut [u8]) -> usize {
    let mut n = 0;
    let mut add = |b: &[u8], n: &mut usize| {
        let k = b.len().min(out.len().saturating_sub(*n));
        out[*n..*n + k].copy_from_slice(&b[..k]);
        *n += k;
    };
    add(tr_static("## Sadržaj\n\n", "## Contents\n\n").as_bytes(), &mut n);
    let heads = headings(doc);
    for i in 0..heads.len() {
        let (_, line) = heads.list[i];
        let level = line.bytes().take_while(|&c| c == b'#').count();
        let title = line.trim_start_matches('#').trim();
        if title.is_empty() || title == "Sadržaj" || title == "Contents" {
            continue;
        }
        for _ in 1..level {
            add(b"  ", &mut n);
        }
        add(b"- [", &mut n);
        add(title.as_bytes(), &mut n);
        add(b"](#", &mut n);
        for ch in title.chars() {
            if ch.is_alphanumeric() {
                let mut b = [0u8; 4];
                for l in ch.to_lowercase() {
                    add(l.encode_utf8(&mut b).as_bytes(), &mut n);
                }
            } else if ch == ' ' || ch == '-' {
                add(b"-", &mut n);
            }
        }
        add(b")\n", &mut n);
    }
    add(b"\n", &mut n);
    n
}

/// Ctrl+N (step 760): the next free footnote number in the text.
fn next_footnote(doc: &Doc) -> usize {
    let t = doc.text();
    let mut most = 0;
    let mut rest = t;
    while let Some(i) = rest.find("[^") {
        rest = &rest[i + 2..];
        let k = rest.bytes().take_while(u8::is_ascii_digit).count();
        if let Ok(v) = rest[..k].parse::<usize>() {
            most = most.max(v);
        }
    }
    most + 1
}

fn draw_symbols(c: &Canvas) {
    let (x, y, w) = (60 + mid(), 60, 640 - 120);
    let h = 24 + (SYMBOLS.len() as i32 + 1) * LH;
    c.rect(x + 4, y + 4, w, h, 0xC8C6C0);
    c.rect(x, y, w, h, 0xFFFFFF);
    c.frame(x, y, w, h, ACCENT);
    c.text(
        x + 12,
        y + 10,
        tr_static("Znakovi: taster 1 do 0, Esc zatvara", "Symbols: key 1 to 0, Esc closes"),
        1,
        ACCENT,
    );
    for (k, (sym, sr, en)) in SYMBOLS.iter().enumerate() {
        let mut t = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}   {}   {}", (k + 1) % 10, sym, tr_static(sr, en)));
        c.text(x + 12, y + 10 + (k as i32 + 1) * LH, t.as_str(), 1, INK);
    }
}

fn draw(c: &Canvas, doc: &Doc, md: bool, top: usize, view: &View) {
    c.rect(0, 0, w(), h(), PAGE);
    // With a selection every line is shown as it is, so the marked letters
    // stay where they are typed.
    let md = md && view.sel.is_none();
    let mut line_off = 0usize;
    let text = doc.text();
    let cursor_line = doc.line_no() - 1;
    let cursor_col = doc.column();
    let mut row = 0usize;
    let mut cursor_xy = (8, y0());
    for (k, line) in text.split('\n').enumerate() {
        // Each line takes one row or more (it wraps at the edge).
        let letters = line.chars().count();
        let rows = letters.div_ceil(cols()).max(1);
        if k == cursor_line {
            let r = row + cursor_col / cols();
            if r >= top && r < top + shown() {
                cursor_xy = (8 + (cursor_col % cols()) as i32 * CW, y0() + (r - top) as i32 * LH);
            }
        }
        if row + rows > top && row < top + shown() {
            let row_y = y0() + row as i32 * LH - top as i32 * LH;
            if md && k != cursor_line {
                let (style, body) = md_line(line);
                let (colour, x0, scale) = match style {
                    1 => (ACCENT, 8, 2),
                    2 => (ACCENT, 8, 1),
                    3 => {
                        c.disc(12, row_y + 8, 2, INK);
                        (INK, 24, 1)
                    }
                    4 => {
                        c.rect(8, row_y, 2, LH, MUTED);
                        (MUTED, 16, 1)
                    }
                    _ => (INK, 8, 1),
                };
                if style == 0 && !body.contains('*') {
                    underline_mistakes(c, 8, row_y, body);
                }
                if scale == 2 {
                    // A heading: in the accent and underlined, so it stands out.
                    let cut = body.char_indices().nth(cols() / 2).map_or(body.len(), |x| x.0);
                    c.text(x0, row_y - 4, &body[..cut], 1, colour);
                    c.rect(x0, row_y + LH - 2, (body[..cut].chars().count() as i32 * CW).min(w() - 16), 1, colour);
                } else {
                    let mut x = x0;
                    md_inline(body, |part, strong| {
                        if x < w() - 8 {
                            x = c.text(x, row_y, part, 1, if strong { ACCENT } else { colour });
                        }
                    });
                }
            } else {
                // As it is: wrapped at the edge.
                let mut y = row_y;
                let mut rest = line;
                let mut off = line_off;
                loop {
                    let cut = rest.char_indices().nth(cols()).map_or(rest.len(), |x| x.0);
                    if y >= y0() && y < y0() + shown() as i32 * LH {
                        if let Some((s0, e0)) = view.sel {
                            for (k, (bi, _)) in rest[..cut].char_indices().enumerate() {
                                if off + bi >= s0 && off + bi < e0 {
                                    c.rect(8 + k as i32 * CW, y, CW, LH, SELECT);
                                }
                            }
                        }
                        c.text(8, y, &rest[..cut], 1, INK);
                        underline_mistakes(c, 8, y, &rest[..cut]);
                    }
                    off += cut;
                    rest = &rest[cut..];
                    y += LH;
                    if rest.is_empty() {
                        break;
                    }
                }
            }
        }
        row += rows;
        line_off += line.len() + 1;
    }
    // The cursor: a thin bar before the letter.
    c.rect(cursor_xy.0, cursor_xy.1, 2, LH, ACCENT);
}

/// What is around the text in both views: the buttons, the status line,
/// the find line and the note.
#[allow(clippy::too_many_arguments)]
fn draw_frame(
    c: &Canvas,
    doc: &Doc,
    name: &str,
    mode: &str,
    printed: Option<&str>,
    view: &View,
    page: &Page,
    (words, marked): (usize, usize),
) {
    if !page.paged() || crate::quilltabs::mode() == 1 {
        draw_buttons(c, doc.changed);
    }
    // The status line; in the printed view the link's address in it.
    let y = h() - LH - 6;
    c.rect(0, y, w(), LH + 6, BAR);
    let changed = if doc.changed { tr("  (izmenjeno)", "  (changed)") } else { neo_rt::lang::Txt::new() };
    let mut s = neo_rt::lang::Txt::new();
    let mut count = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut count, format_args!("{} {}", tr("reči", "words").as_str(), words));
    if marked > 0 {
        let _ = core::fmt::Write::write_fmt(
            &mut count,
            format_args!(" ({} {})", tr("označeno", "marked").as_str(), marked),
        );
    }
    let _ = if let Some(to) = printed.filter(|_| page.paged()) {
        // The page view (steps 1601 and 1610): the page, words and zoom.
        let mut z = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut z, format_args!("{} %", page.place.z));
        let x = c.label(w() - 104, y + 3, z.as_str(), INK);
        (0..4).for_each(|r| c.rect(x + 6 + r, y + 9 + r, 7 - 2 * r, 1, INK));
        crate::quillsheet::draw_slider(c, page.place.z);
        c.set_clip((0, y, crate::quillsheet::words_end(), LH + 6));
        core::fmt::Write::write_fmt(
            &mut s,
            format_args!(
                "{} {} {} {}   {}   {}{}   {}",
                tr("Strana", "Page").as_str(),
                page.place.page + 1,
                tr("od", "of").as_str(),
                page.place.pages,
                count.as_str(),
                name,
                changed.as_str(),
                if to.is_empty() { mode } else { to }
            ),
        )
    } else if let Some(to) = printed {
        core::fmt::Write::write_fmt(
            &mut s,
            format_args!(
                "{}  {}  {}  {}{}   {}",
                name,
                mode,
                tr("nacrt", "draft").as_str(),
                count.as_str(),
                changed.as_str(),
                if to.is_empty() { "F5  Ctrl+S  Esc" } else { to }
            ),
        )
    } else {
        core::fmt::Write::write_fmt(
            &mut s,
            format_args!(
                "{}  {}  {} {}  {} {}{}   Ctrl+S  Esc",
                name,
                mode,
                tr("red", "line").as_str(),
                doc.line_no(),
                tr("reči", "words").as_str(),
                doc.words(),
                changed.as_str()
            ),
        )
    };
    let line = s.as_str();
    let cut = line.char_indices().nth(cols()).map_or(line.len(), |x| x.0);
    c.label(8, y + 3, &line[..cut], MUTED);
    c.clear_clip();
    if let Some(f) = view.find {
        // The find line over the status line.
        c.rect(0, y, w(), LH + 6, 0xFFF4C8);
        let mut t = neo_rt::lang::Txt::new();
        t.push(tr("Traži: ", "Find: ").as_str());
        t.push(f);
        let mut x = c.label(8, y + 3, t.as_str(), INK);
        let in_repl = view.repl.is_some_and(|r| r.1);
        if !in_repl {
            c.rect(x, y + 3, 2, LH, ACCENT);
        }
        if let Some((r, _)) = view.repl {
            let mut t = neo_rt::lang::Txt::new();
            t.push(tr("  Zameni sa: ", "  Replace with: ").as_str());
            t.push(r);
            x = c.label(x, y + 3, t.as_str(), INK);
            if in_repl {
                c.rect(x, y + 3, 2, LH, ACCENT);
            }
        }
        let hint = if in_repl {
            tr("Enter zameni · Ctrl+A sve", "Enter replace · Ctrl+A all")
        } else {
            tr("Enter sledeće · Tab zameni", "Enter next · Tab replace")
        };
        c.label(w() - 40 - neo_gfx::label_width(hint.as_str()), y + 3, hint.as_str(), MUTED);
    }
    if !view.note.is_empty() {
        let long = neo_gfx::label_width(view.note) + 12;
        c.rect(w() - long - 8, y - LH - 6, long, LH + 4, 0xFFF4C8);
        c.label(w() - long - 2, y - LH - 4, view.note, INK);
    }
}

/// F1 in Quill's window (step 733): the keys, in a box over the text; any
/// key closes it. The whole chapter is in the manual (step 734).
fn draw_help(c: &Canvas) {
    let lines: [(&str, &str); 20] = [
        ("Pero: pomoć (F1)", "Quill: help (F1)"),
        (
            "Piši kao na papiru; Enter je nov pasus. F5: stranica, nacrt, oznake.",
            "Write as on paper; Enter is a new paragraph. F5: page, draft, marks.",
        ),
        (
            "Početak: stil, font, veličina, B I U, boja, marker, poravnanje, liste,",
            "Home: style, font, size, B I U, colour, marker, alignment, lists,",
        ),
        (
            "kartice Umetanje, Strana, Pregled, Prikaz; F6 i strelice bez miša.",
            "the tabs Insert, Page, Review, View; F6 and arrows: no mouse.",
        ),
        (
            "Lenjir: vuci uvlake i margine, klik stavlja tabulator.",
            "The ruler: pull indents and margins, a click sets a tab.",
        ),
        (
            "Slika: vuci ugao. Tabela: vuci crtu; Tab je sledeće polje.",
            "A picture: pull a corner. A table: pull a line; Tab is the next cell.",
        ),
        (
            "Dupli klik: reč; na zaglavlju: Strana. Ctrl+točkić: uvećanje.",
            "Double click: a word; on the header: Page. Ctrl+wheel: zoom.",
        ),
        (
            "Ctrl+S čuva; Esc čuva i zatvara; F3 otvori, F4 kao.",
            "Ctrl+S saves; Esc saves and closes; F3 open, F4 save as.",
        ),
        (
            "Beleška sa fontovima i bojama čuva se kao .odt, .docx ostaje .docx.",
            "A note with fonts and colours is kept as .odt, a .docx stays a .docx.",
        ),
        (
            "Alt+F3: oznake ispod strane; strelicom na oznaku, Del ili Enter.",
            "Alt+F3: codes under the page; arrow to a code, Del or Enter.",
        ),
        ("Shift+strelice označavaju; Ctrl+A sve; Ctrl+C, X, V.", "Shift+arrows select; Ctrl+A all; Ctrl+C, X, V."),
        (
            "F9: sve komande po slovu; tamo je i izbor tastera (Word, WordPerfect…).",
            "F9: every command by a letter; the choice of keys too (Word, WordPerfect…).",
        ),
        (
            "Ctrl+U poništi, Ctrl+R vrati; Ctrl+F traži, G sledeće, Tab: zameni sa.",
            "Ctrl+U undoes, Ctrl+R redoes; Ctrl+F finds, G the next, Tab: replace.",
        ),
        ("Ctrl+E izvoz i štampa; Ctrl+O naslovi.", "Ctrl+E export and print; Ctrl+O headings."),
        ("Ctrl+B jako, Ctrl+I kurziv, Ctrl+K link.", "Ctrl+B bold, Ctrl+I italics, Ctrl+K link."),
        (
            "Ctrl+T sadržaj, Ctrl+N fusnota, Ctrl+P znakovi („ ” – …).",
            "Ctrl+T contents, Ctrl+N footnote, Ctrl+P symbols („ ” – …).",
        ),
        (
            "Crveno tačkasto: greška, F7 je ispravlja; F8: ključne rečenice.",
            "Red dots: a mistake, F7 fixes it; F8: key sentences.",
        ),
        (
            "Ispod: QUILL FONT, STYLE, PAGE, PRINT … u Neo DOS-u (HELP QUILL).",
            "Underneath: QUILL FONT, STYLE, PAGE, PRINT … in Neo DOS (HELP QUILL).",
        ),
        (
            "Priručnik: F2 ili PRIRUCNIK PERO; lekcija: Pomoć › Lekcije.",
            "The manual: F2 or MANUAL QUILL; lesson: Help › Lessons.",
        ),
        ("Bilo koji taster zatvara ovo.", "Any key closes this."),
    ];
    let (x, y, w, h) = (12 + mid(), 40, 640 - 24, 24 + lines.len() as i32 * LH);
    c.rect(x + 4, y + 4, w, h, 0xC8C6C0);
    c.rect(x, y, w, h, 0xFFFFFF);
    c.frame(x, y, w, h, ACCENT);
    for (k, (sr, en)) in lines.iter().enumerate() {
        let t = tr(sr, en);
        c.text(x + 12, y + 12 + k as i32 * LH, t.as_str(), 1, if k == 0 { ACCENT } else { INK });
    }
}

/// The headings of a Markdown document: where each starts and its text.
fn headings<'a>(doc: &'a Doc) -> HeadList<'a> {
    let mut h = HeadList { list: [(0, ""); HEADS], n: 0 };
    let mut off = 0;
    for line in doc.text().split('\n') {
        if line.starts_with('#') && h.n < HEADS {
            h.list[h.n] = (off, line);
            h.n += 1;
        }
        off += line.len() + 1;
    }
    h
}

/// The most headings the list and the contents have.
const HEADS: usize = 400;

struct HeadList<'a> {
    list: [(usize, &'a str); HEADS],
    n: usize,
}

impl<'a> HeadList<'a> {
    fn len(&self) -> usize {
        self.n
    }
    fn is_empty(&self) -> bool {
        self.n == 0
    }
    fn get(&self, i: usize) -> Option<&(usize, &'a str)> {
        self.list[..self.n].get(i)
    }
}

/// Ctrl+O: the headings in a box; arrows choose, Enter goes there.
fn draw_outline(c: &Canvas, doc: &Doc, sel: usize) {
    let heads = headings(doc);
    let (x, y, w) = (80 + mid(), 40, 640 - 160);
    // As many as fit; the chosen one stays inside.
    let rows = (((h() - 100) / LH) as usize).min(heads.len());
    let from = (sel + 1).saturating_sub(rows).min(heads.len() - rows);
    let h = 32 + rows as i32 * LH;
    c.rect(x + 4, y + 4, w, h, 0xC8C6C0);
    c.rect(x, y, w, h, 0xFFFFFF);
    c.frame(x, y, w, h, ACCENT);
    c.text(
        x + 12,
        y + 8,
        tr("Naslovi (Enter ide tamo, Esc nazad)", "Headings (Enter goes there, Esc back)").as_str(),
        1,
        ACCENT,
    );
    for k in from..from + rows {
        let (_, t) = heads.list[k];
        let level = t.bytes().take_while(|&b| b == b'#').count();
        let yy = y + 24 + (k - from) as i32 * LH;
        if k == sel {
            c.rect(x + 4, yy, w - 8, LH, SELECT);
        }
        let shown = t.trim_start_matches('#').trim();
        let cut = shown.char_indices().nth(56).map_or(shown.len(), |x| x.0);
        c.text(x + 12 + (level as i32 - 1) * 2 * CW, yy, &shown[..cut], 1, INK);
    }
}

/// The buttons on top: SR and EN words, and the keys each one types, so a
/// button does exactly what its key does (as the right-click menu).
const BUTTONS: [(&str, &str, &[u8]); 11] = [
    ("Otvori", "Open", b"\x1bOR"),
    ("Sačuvaj", "Save", b"\x13"),
    ("Kao…", "As…", b"\x1bOS"),
    ("B", "B", b"\x02"),
    ("Link", "Link", b"\x0b"),
    ("Znak", "Symbol", b"\x10"),
    ("Nađi", "Find", b"\x06"),
    ("Izvoz", "Export", b"\x05"),
    ("Vrati", "Undo", b"\x15"),
    ("Ponovi", "Redo", b"\x12"),
    ("?", "?", b"\x1bOP"),
];

/// Where button `k` is: x and width. A thin gap after Save as, Symbol,
/// Export and Redo groups them.
fn button_at(k: usize) -> (i32, i32) {
    let mut x = 6;
    for (i, b) in BUTTONS.iter().enumerate() {
        let word = tr(b.0, b.1);
        let w = word.as_str().chars().count() as i32 * CW + 12;
        if i == k {
            return (x, w);
        }
        x += w + if matches!(i, 2 | 5 | 7 | 9) { 12 } else { 4 };
    }
    (x, 0)
}

/// The button under `x` on the strip, if any.
fn button_hit(x: i32) -> Option<usize> {
    (0..BUTTONS.len()).find(|&k| {
        let (bx, bw) = button_at(k);
        x >= bx && x < bx + bw
    })
}

fn draw_buttons(c: &Canvas, changed: bool) {
    c.rect(0, 0, w(), TB, BAR);
    c.rect(0, TB - 1, w(), 1, 0xC8C4BA);
    for (k, b) in BUTTONS.iter().enumerate() {
        let (x, w) = button_at(k);
        // Save is lit while there is something to save.
        let lit = k == 1 && changed;
        c.rect(x, 3, w, TB - 7, if lit { ACCENT } else { 0xF4F2EC });
        c.frame(x, 3, w, TB - 7, 0xB8B4AA);
        let word = tr(b.0, b.1);
        let wide = neo_gfx::label_width(word.as_str());
        c.label(x + (w - wide) / 2, 4, word.as_str(), if lit { 0xFFFFFF } else { INK });
    }
}

/// The folder part of `file`: up to and with its last `/` or `:`.
fn folder_of(file: &str) -> &str {
    match file.rfind(['/', ':']) {
        Some(i) => &file[..=i],
        None => "",
    }
}

/// The kinds Quill opens, with those its add-ons read; a .doc of Word 97
/// is shown too, so Quill can say what to do with it.
pub fn opens(name: &str) -> bool {
    let end = name.rsplit_once('.').map_or("", |x| x.1);
    ["md", "txt", "html", "htm", "doc"].iter().any(|e| end.eq_ignore_ascii_case(e))
        || crate::office::kind(name).is_some()
}

/// Open (F3): the file requester, on any disk; it starts in the
/// document's folder.
fn ask_open(shell: &Shell, win: &Window, folder: &str) -> Option<neo_rt::lang::Txt> {
    let ask = crate::pickfile::Ask {
        title: ("Otvori dokument", "Open a document"),
        button: ("Otvori", "Open"),
        kinds: opens,
        name: None,
    };
    crate::pickfile::choose(shell, win, folder, &ask, (mid(), 0))
}

/// Save as (F4): the same requester with a name to type.
fn ask_save(shell: &Shell, win: &Window, folder: &str, name: &str, rich: bool) -> Option<neo_rt::lang::Txt> {
    let ask = crate::pickfile::Ask {
        title: ("Sačuvaj kao", "Save as"),
        button: ("Sačuvaj", "Save"),
        kinds: opens,
        name: Some(name),
    };
    let mut t = crate::pickfile::choose(shell, win, folder, &ask, (mid(), 0))?;
    if !t.as_str()[folder_of(t.as_str()).len()..].contains('.') {
        t.push(if rich { ".odt" } else { ".md" });
    }
    Some(t)
}

/// A document that cannot be opened says so in the window (it closed
/// without a word before, S-188), with a way to another one.
fn cannot(shell: &Shell, win: &Window, file: &str) -> Option<neo_rt::lang::Txt> {
    let why = crate::office::why_not();
    let end = file.rsplit_once('.').map_or("", |x| x.1);
    let old = end.eq_ignore_ascii_case("doc");
    let (first, second) = if old {
        (
            tr(
                "Ovo je .doc iz Word-a 97 do 2003, Pero ga još ne čita.",
                "This is a .doc of Word 97 to 2003; Quill cannot read it yet.",
            ),
            tr(
                "U Word-u ili LibreOffice-u: Sačuvaj kao .docx, pa ga otvori ovde.",
                "In Word or LibreOffice: Save as .docx, then open it here.",
            ),
        )
    } else {
        (why, tr("Fajl nije menjan.", "The file was not changed."))
    };
    let mut wait = true;
    loop {
        if core::mem::take(&mut wait) {
            let c = &win.canvas;
            c.rect(0, 0, w(), h(), 0xF4F2EC);
            let (x, y) = (24 + mid(), 90);
            c.rect(x, y, 592, 190, 0xFFFFFF);
            c.frame(x, y, 592, 190, ACCENT);
            c.text(
                x + 16,
                y + 16,
                tr("Pero ne može da otvori ovaj dokument", "Quill cannot open this document").as_str(),
                1,
                ACCENT,
            );
            let short = |s: &str| s.char_indices().nth(69).map_or(s.len(), |x| x.0);
            c.text(x + 16, y + 48, &file[..short(file)], 1, INK);
            c.text(x + 16, y + 80, &first.as_str()[..short(first.as_str())], 1, INK);
            c.text(x + 16, y + 104, &second.as_str()[..short(second.as_str())], 1, INK);
            let t = tr("Enter ili klik: izaberi drugi · Esc: zatvori", "Enter or a click: choose another · Esc: close");
            c.text(x + 16, y + 152, t.as_str(), 1, MUTED);
            let _ = win.drawn_at(w(), h());
        }
        while let Ok(Some(e)) = win.poll() {
            match e {
                Event::Quit | Event::Key(0x1B) => return None,
                Event::Key(b'\r' | b'\n') | Event::Click { .. } => match ask_open(shell, win, folder_of(file)) {
                    Some(t) => return Some(t),
                    None => wait = true,
                },
                Event::Resize(a, b) => {
                    resized(a, b);
                    wait = true;
                }
                Event::Look => wait = true,
                _ => {}
            }
        }
        neo_rt::sleep(3);
    }
}

/// Ctrl+E: the exports and print, each with its key; a click does the same.
const EXPORTS: [(&str, &str, &[u8]); 7] = [
    ("P  PDF, sa svojim fontovima", "P  PDF, with its fonts in it", b"p"),
    ("W  Word (DOCX)", "W  Word (DOCX)", b"w"),
    ("O  LibreOffice (ODT)", "O  LibreOffice (ODT)", b"o"),
    ("E  EPUB e-knjiga", "E  EPUB e-book", b"e"),
    ("H  HTML veb strana", "H  HTML web page", b"h"),
    ("S  Štampa sa pregledom…", "S  Print, with a preview…", b"s"),
    ("Esc  odustani", "Esc  cancel", b"-"),
];

fn export_box() -> (i32, i32, i32, i32) {
    (120 + mid(), 120, 640 - 240, (EXPORTS.len() as i32 + 1) * (LH + 2) + 22)
}

fn draw_export(c: &Canvas) {
    let (x, y, w, h) = export_box();
    c.rect(x + 4, y + 4, w, h, 0xC8C6C0);
    c.rect(x, y, w, h, 0xFFFFFF);
    c.frame(x, y, w, h, ACCENT);
    c.text(
        x + 12,
        y + 10,
        tr("Izvezi (čuva pa pravi pored fajla):", "Export (saves, then makes it beside the file):").as_str(),
        1,
        ACCENT,
    );
    for (k, e) in EXPORTS.iter().enumerate() {
        c.text(x + 12, y + 14 + (k as i32 + 1) * (LH + 2), tr(e.0, e.1).as_str(), 1, INK);
    }
}

/// The key of the row under a click in that box; a click beside it closes.
fn export_hit(px: i32, py: i32) -> &'static [u8] {
    let (x, y, w, h) = export_box();
    let row = (py - y - 14).div_euclid(LH + 2) - 1;
    if px < x || px >= x + w || py < y || py >= y + h {
        return b"-";
    }
    EXPORTS.get(row.max(-1) as usize).map_or(b"", |e| e.2)
}

/// The row the cursor is on, counting wrapped rows, so the view can follow.
fn cursor_row(doc: &Doc) -> usize {
    let text = doc.text();
    let cl = doc.line_no() - 1;
    let rows: usize = text.split('\n').take(cl).map(|l| l.chars().count().div_ceil(cols()).max(1)).sum();
    rows + doc.column() / cols()
}

/// The byte under a click: `row` counts wrapped rows from the top of the
/// document, `col` letters from the left.
fn offset_at(doc: &Doc, row: usize, col: usize) -> usize {
    let mut r = 0usize;
    let mut off = 0usize;
    for line in doc.text().split('\n') {
        let letters = line.chars().count();
        let rows = letters.div_ceil(cols()).max(1);
        if row < r + rows {
            let k = ((row - r) * cols() + col).min(letters);
            return off + line.char_indices().nth(k).map_or(line.len(), |x| x.0);
        }
        r += rows;
        off += line.len() + 1;
    }
    doc.n
}

/// Replaces every `what` (Latin letters in any case) with `with`; gives
/// how many.
fn replace_all(doc: &mut Doc, what: &[u8], with: &[u8]) -> usize {
    if what.is_empty() {
        return 0;
    }
    // The part from the first to the last of them is written again once.
    let big = doc.big;
    let mut work = big.work.borrow_mut();
    let (mut count, mut n) = (0, 0);
    let (mut first, mut last) = (0, 0);
    let mut k = 0;
    while k + what.len() <= doc.n {
        if !doc.b[k..k + what.len()].eq_ignore_ascii_case(what) {
            k += 1;
            continue;
        }
        if count == 0 {
            (first, last) = (k, k);
        }
        let between = k - last;
        if n + between + with.len() > work.len() {
            doc.full = true;
            return 0;
        }
        work[n..n + between].copy_from_slice(&doc.b[last..k]);
        n += between;
        work[n..n + with.len()].copy_from_slice(with);
        n += with.len();
        k += what.len();
        last = k;
        count += 1;
    }
    if count == 0 || !doc.splice(first, last, &work[..n]) {
        return 0;
    }
    doc.at = first + n;
    count
}

/// `QUILL OPEN <file>` (SR `PERO OTVORI`): the document in Quill's window.
pub fn open(shell: &mut Shell, file: &str, show: Option<Show>) {
    begin(shell, file, show, crate::quillstart::wanted());
}

/// `QUILL START`: the start screen, also when it is off.
pub fn start(shell: &mut Shell) {
    begin(shell, "", None, true);
}

fn begin(shell: &mut Shell, file: &str, show: Option<Show>, first: bool) {
    if quillmacro::runs() {
        println!("{}", tr("Makro već ima prozor Pera.", "The macro already has Quill's window."));
        return;
    }
    crate::drawer::close_window();
    let Ok(win) = Window::open_sized("Quill", 640, 400, LARGEST.0, LARGEST.1) else {
        println!("{}", tr("PERO OTVORI treba radni sto.", "QUILL OPEN needs the desk."));
        return;
    };
    SIZE.store(LEAST, Relaxed);
    // The real fonts (step 1602); without them the draft.
    let fonts = crate::quillfont::ready(shell);
    // Open and Save as (round 56) go on in the same window with another file.
    let mut now = neo_rt::lang::Txt::new();
    now.push(file);
    if file.is_empty() {
        // QUILL OPEN alone, the menu's Open: which one?
        let first = first && fonts;
        loop {
            let how = if first { quillstart::run(shell, &win, (w(), h()), "") } else { Chosen::Open };
            let file = match how {
                Chosen::File(t) => Some(t),
                Chosen::Open => ask_open(shell, &win, "DH0:Documents/"),
                Chosen::Close => None,
            };
            if let Some(t) = file {
                now = t;
                break;
            }
            // From the requester back to the pictures.
            if !(first && matches!(how, Chosen::Open)) {
                crate::quillfont::closed();
                let _ = win.close();
                return;
            }
        }
    }
    loop {
        let this = now;
        match open_in(shell, &win, this.as_str(), show, fonts) {
            Some(next) => now = next,
            None => break,
        }
    }
    crate::quillpics::forget();
    crate::quillfont::closed();
    let _ = win.close();
}

/// The views (step 1601): paper with real fonts, the draft of step 1433
/// with one font, and the marks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Show {
    Page,
    Draft,
    Marks,
}

/// A text in an old set (step 1578) opens right: what Quill saves is UTF-8.
fn old_letters(buf: &mut [u8], n: usize, file: &str) -> usize {
    if n == buf.len() {
        return n;
    }
    let Some(out) = crate::production::Big::new(3 * n + 16) else { return n };
    match neo_locale::charset::to_utf8(&buf[..n], out.0) {
        Some((m, g)) if m <= buf.len() && g.sure >= 60 => {
            buf[..m].copy_from_slice(&out.0[..m]);
            println!(
                "{} {}: {} ({}). {}",
                tr("Pero:", "Quill:"),
                file,
                tr("staro pismo pročitano kako treba", "the old letters read as they should"),
                neo_locale::charset::name(g.set),
                tr("Ctrl+S ga čuva kao UTF-8.", "Ctrl+S keeps it as UTF-8.")
            );
            m
        }
        _ => n,
    }
}

/// Quill's window on `file`; Some(other file) when Open or Save as moved
/// to another one (this one is saved first).
fn open_in(shell: &mut Shell, win: &Window, file: &str, show: Option<Show>, fonts: bool) -> Option<neo_rt::lang::Txt> {
    let began = crate::ticks();
    crate::quillstart::opened(shell, file);
    let Some(mut mem) = Moment::new(MAX) else { return cannot(shell, win, file) };
    let buf: &mut [u8] = &mut mem[..MAX];
    // Step 766: a Word or LibreOffice document opens as Markdown.
    // Step 1668: an old document is read here and goes on as an ODT.
    let old = file;
    let on = crate::office::goes_on(shell, old);
    let file = on.as_ref().map_or(old, |t| t.as_str());
    let office = crate::office::kind(file);
    let end = file.rsplit_once('.').map_or("", |x| x.1);
    if end.eq_ignore_ascii_case("doc") && shell.open(file).map(neo_rt::close).is_some() {
        return cannot(shell, win, file);
    }
    // More than fits is not opened at all: saving would lose the rest.
    let long = |f: &str| shell.open(f).map_or(0, |h| crate::close_after(h, neo_rt::file_size(h).unwrap_or(0)));
    if office.is_none() && long(file) >= MAX as u64 {
        crate::office::too_big();
        return cannot(shell, win, file);
    }
    let n = if office.is_some() {
        match crate::office::read_md(shell, old, &mut buf[..]) {
            Some(n) => n,
            None if on.is_some() => return cannot(shell, win, old),
            // A new name, or a file Quill cannot read: start empty, but never
            // write over a file that is there and could not be read.
            None if shell.open(file).map(neo_rt::close).is_some() => return cannot(shell, win, file),
            None => 0,
        }
    } else {
        let n = shell.read_all(file, &mut buf[..]).unwrap_or(0);
        old_letters(buf, n, file)
    };
    // Step 1418: unsaved text kept beside the file comes back first.
    let keep = crate::session::keep_name(file);
    let (n, kept) = match shell.read_all(keep.as_str(), &mut buf[..]) {
        Some(k) if k > 0 => (k, true),
        // No kept copy: the buffer still holds the file.
        _ => (n, false),
    };
    let mut at = crate::session::cursor(shell, file).unwrap_or(0).min(n);
    while at > 0 && at < n && buf[at] & 0xC0 == 0x80 {
        at -= 1;
    }
    crate::session::opened(shell, file, at);
    let lower_md = office.is_some() || (file.len() > 3 && file[file.len() - 3..].eq_ignore_ascii_case(".md"));
    let is_html = file.len() >= 5 && file[file.len() - 5..].eq_ignore_ascii_case(".html");
    let mode = if office == Some(crate::office::Kind::Docx) {
        "Markdown · DOCX"
    } else if office == Some(crate::office::Kind::Odt) {
        "Markdown · ODT"
    } else if let Some(crate::office::Kind::Add(k)) = office {
        crate::formats::title(k)
    } else if lower_md {
        "Markdown"
    } else if is_html {
        "HTML"
    } else if crate::dos_lang() >= 2 {
        "Tekst"
    } else {
        "Text"
    };
    let name = file.rsplit([':', '/']).next().unwrap_or(file);
    let mut top = 0usize;
    // Step 1433: as printed, unless the command or the setting says marks.
    let folder = folder_of(file);
    let styled = lower_md || is_html;
    STRIP.store(styled, Relaxed);
    let kind = if is_html { neo_page::Kind::Html } else { neo_page::Kind::Md };
    let whole = core::str::from_utf8(&buf[..n]).is_ok();
    let Some(big) = Big::new(core::str::from_utf8(&buf[..n]).unwrap_or(""), kind, styled) else {
        return cannot(shell, win, file);
    };
    let mut doc = Doc { b: buf, n, at, changed: kept, big: &big, whole, full: false, from: None };
    let show = show.unwrap_or_else(crate::menus::quill_view);
    let mut page = Page::new(kind, styled && show != Show::Marks, show == Show::Page, fonts);
    win.want_release();
    let words = big.tally(doc.text())[0] as usize;
    draw_all(shell, win, &mut page, &doc, (name, mode, folder), lower_md, top, &View::EMPTY, (words, 0));
    let _ = win.drawn_at(w(), h());
    let now = crate::ticks();
    big.opened.set(((now.0 - began.0) * 1000 / now.1) as u32);
    println!(
        "{} {} ({}): {}",
        tr("Pero:", "Quill:"),
        file,
        mode,
        tr(
            "piši u prozoru; Ctrl+S čuva, Esc čuva i zatvara.",
            "write in the window; Ctrl+S saves, Esc saves and closes."
        )
    );
    if kept {
        println!(
            "{} {}",
            tr("Vraćen tekst koji nije bio sačuvan (iz", "Brought back text that was not saved (from"),
            tr(
                "kopije pored fajla). Ctrl+S ga upisuje u fajl.",
                "the copy beside the file). Ctrl+S writes it to the file."
            )
        );
    }
    // Step 1418: the unsaved text is kept beside the file every 5 seconds.
    let mut kept_at = neo_rt::clock();
    let mut typed_since = false;
    let mut esc = 0u8;
    let mut help = false;
    // Round 42: the manual over the window (F2), from wrapped line `top`.
    let mut manual: Option<usize> = None;
    let mut utf = [0u8; 4];
    let mut have = 0usize;
    // Round 32: selection (Shift with the arrows, Ctrl+A), the clipboard
    // (Ctrl+C, Ctrl+X, Ctrl+V), undo and redo (Ctrl+U, Ctrl+R: no keys on
    // Z or Y, they change place between keyboards), find (Ctrl+F, Ctrl+G).
    let mut anchor: Option<usize> = None;
    let mut last_kind = 0u8;
    let mut find = [0u8; 48];
    let mut find_n = 0usize;
    let mut finding = false;
    // Replace (round 33): Tab in the find line goes to *Replace with*.
    let mut repl = [0u8; 48];
    let mut repl_n = 0usize;
    let mut in_repl = false;
    let mut count_note = neo_rt::lang::Txt::new();
    // Round 34: export from the window (Ctrl+E), the outline of headings
    // (Ctrl+O), bold and link marks (Ctrl+B, Ctrl+K).
    let mut exporting = false;
    let mut outline: Option<usize> = None;
    let mut side = Side::NEW;
    let mut nav = Nav::NEW;
    let mut mini = Mini::NEW;
    let mut sliding = false;
    crate::quillsheet::fresh();
    // Round 46 (step 760): the symbol picker (Ctrl+P).
    let mut picking = false;
    // Step 1412: the right-click menu, shared with the other windows.
    let mut ctx = crate::ctxrun::Ctx::new();
    // What the old document was and what was left out of it.
    let was = match &on {
        Some(_) => {
            let mut t = crate::formats::said();
            t.push(
                tr("; original ostaje kakav je, ovo je novi ODT", "; the original stays, this is a new ODT").as_str(),
            );
            t
        }
        None => crate::Txt::new(),
    };
    let mut note: &str = was.as_str();
    let mut next: Option<neo_rt::lang::Txt> = None;
    // Steps 1602 to 1611: the lists and forms of the page view, what the
    // mouse pulls, the click before (for a double one), what Counting says.
    let mut panel: Option<Panel> = None;
    let mut drag: Option<Drag> = None;
    // Step 1681: a look being tried, and the brush.
    let mut preview = Preview::new();
    let mut brush = Brush::default();
    let mut follows = false;
    // Step 1682: the field where Quill is told what to do.
    let mut told: Option<Tell> = None;
    let mut tapped = (0u64, 0i32, 0i32);
    // Step 1662: the command line and the key sets.
    let mut keys = Keys::new(shell);
    // Step 1663: quick correct.
    let mut fixer = Fixer::new(shell);
    // Step 1664: the phrases, or the synonyms beside what was clicked.
    let mut picker: Option<Picker> = None;
    let mut near: Option<(i32, i32)> = None;
    // Step 1661: Enter on a code; it is done when the events are read.
    let mut change_code = false;
    // Whether the document came with fonts and colours (step 1600): a note
    // that gets them here is saved as ODT, and that is said once.
    let came = !lower_md || office.is_some() || crate::quillcmd::formatted(doc.text());
    // Step 1665: the writing mode, now or when F11 asks for it.
    let mut quiet = Writing { before: None, focus: false, today: 0, start: 0 };
    if quillwrite::begins() {
        ctx.feed(b"\x1bOZ");
    }
    let waits = quilltell::waits();
    if !waits.is_empty() {
        ctx.feed(waits);
    }
    // Step 1666: macros, recorded from the keys that reach the text and
    // played a step a turn.
    let mut macros = Macros::new(shell);
    let mut ear = Ear::new();
    // The first picture comes before the loop and without the note.
    let mut again = keys.asks || !note.is_empty();
    'run: loop {
        let mut redraw = core::mem::take(&mut again);
        // Step 1428: a click in the card beside the text.
        match crate::assist::wanted() {
            Some(crate::assist::Want::Go((a, b))) if b <= doc.n => {
                (anchor, doc.at) = (Some(a), b);
                page.follow = true;
                redraw = true;
            }
            Some(crate::assist::Want::Open(t)) if t.as_str() != file => {
                next = Some(t);
                break 'run;
            }
            Some(crate::assist::Want::Again) => {
                crate::assist::beside(shell, file, &doc.b[..doc.n]);
            }
            _ => {}
        }
        let mut lent = 0u64;
        match quillmacro::next() {
            Some(quillmacro::Step::Keys(b, n, held)) => {
                lent = held as u64;
                ctx.feed(&b[..n]);
            }
            Some(quillmacro::Step::List(c, word, say)) => {
                let sel = range(anchor, doc.at);
                let p = crate::quilldo::open(&page, &doc, Env { shell: &*shell, folder }, c, sel);
                panel = p.and_then(|mut p| quillmacro::set(&mut p, &word, &say).then_some(p));
                if panel.is_some() {
                    ctx.feed(b"\r");
                } else {
                    quillmacro::stop();
                    count_note = neo_rt::lang::Txt::new();
                    note = tr_static("Makro je stao: toga ovde nema.", "The macro stopped: that is not here.");
                    redraw = true;
                }
            }
            Some(quillmacro::Step::Phrase(name)) => {
                picker = Picker::on(shell, name.as_str());
                if picker.is_some() {
                    ctx.feed(b"\r");
                }
            }
            Some(quillmacro::Step::Open(t)) if t.as_str() != file => {
                next = Some(t);
                break 'run;
            }
            _ => {}
        }
        while let Some(e) = ctx.next(win) {
            if let Some(t) = told.as_mut() {
                redraw = true;
                match t.event(&e) {
                    _ if matches!(e, Event::Quit) => break 'run,
                    Said::Stay => {}
                    Said::Close => told = None,
                    Said::Keys(b, n) => {
                        ctx.feed(&b[..n]);
                        told = None;
                    }
                    Said::Run(t) => {
                        let (a, b) = t.as_str().split_once(' ').unwrap_or((t.as_str(), ""));
                        crate::quillcmd::command(shell, a, b);
                        keys = Keys::new(shell);
                        page.moved();
                        told = None;
                    }
                }
                continue;
            }
            if let Event::Move { x, y } = e {
                // Step 1681: the row under the pointer is tried on.
                redraw |= panel.as_mut().is_some_and(|p| p.hover(x, y));
                continue;
            }
            redraw |= preview.off(&mut page, &mut doc, &mut anchor);
            if matches!(e, Event::Look) {
                redraw = true;
                continue;
            }
            if let Event::Resize(nw, nh) = e {
                resized(nw, nh);
                let c = &win.canvas;
                c.rect(0, 0, c.w, c.h, PAGE);
                redraw = true;
                continue;
            }
            if keys.open() {
                // Step 1662: the command line or the *Keys* window.
                let did = match e {
                    Event::Quit => break 'run,
                    Event::Key(b) => keys.key(shell, b),
                    Event::Click { x, y, .. } => keys.click(x, y),
                    Event::Wheel(s) | Event::WheelLines(s) => {
                        keys.wheel(s as i32);
                        Did::Draw
                    }
                    _ => Did::Draw,
                };
                if let Did::Type(b) = did {
                    ctx.feed(b);
                }
                redraw = true;
                continue;
            }
            if macros.window.is_some() {
                // Step 1666: the list of macros.
                let did = match e {
                    Event::Quit => break 'run,
                    Event::Key(b) => macros.key(shell, b),
                    Event::Click { x, y, .. } => macros.click(shell, x, y),
                    Event::Wheel(s) | Event::WheelLines(s) => {
                        macros.wheel(s as i32);
                        quillmacro::Did::Stay
                    }
                    _ => quillmacro::Did::Stay,
                };
                if let quillmacro::Did::Play(name) = did {
                    macros.window = None;
                    note = play(shell, name.as_str());
                } else if quillmacro::records() && macros.window.is_none() {
                    note = tr_static("Snimam; F9 pa 8 završava.", "Recording; F9 then 8 ends it.");
                }
                ear.forget();
                redraw = true;
                continue;
            }
            if let Some(p) = picker.as_mut() {
                // Step 1664: a list of phrases or of synonyms.
                redraw = true;
                let marked = range(anchor, doc.at).map_or("", |(s, e)| &doc.text()[s..e]);
                let got = match e {
                    Event::Quit => break 'run,
                    Event::Key(b) => p.key(shell, b, marked),
                    Event::Click { x, y, .. } => p.click(shell, x, y),
                    Event::Wheel(s) | Event::WheelLines(s) => {
                        p.wheel(shell, s as i32);
                        Got::Stay
                    }
                    _ => Got::Stay,
                };
                match got {
                    Got::Stay => continue,
                    Got::Close => {}
                    Got::Word((s, e), word) => {
                        let t = quillphrase::dressed(&doc.text()[s..e], word.as_str());
                        doc.step();
                        if doc.splice(s, e, t.as_str().as_bytes()) {
                            doc.at = s + t.as_str().len();
                        }
                        (anchor, last_kind, typed_since) = (None, 0, true);
                    }
                    Got::Phrase(name) => {
                        quillmacro::phrase(name.as_str());
                        let mut b = [0u8; quillphrase::MAX + 64];
                        if let Some(t) = quillphrase::text(shell, name.as_str(), &mut b) {
                            doc.step();
                            match range(anchor.take(), doc.at) {
                                Some((s, e)) if page.on => page.delete_range(&mut doc, s, e),
                                Some((s, e)) => doc.delete(s, e),
                                None => {}
                            }
                            if page.on {
                                page.paste(&mut doc, t);
                            } else {
                                doc.insert(t.as_bytes());
                            }
                            (last_kind, typed_since) = (0, true);
                        }
                    }
                }
                picker = None;
                continue;
            }
            if fixer.window.is_some() {
                // Step 1663: the window of quick correct.
                match e {
                    Event::Quit => break 'run,
                    Event::Key(b) => fixer.key(shell, b),
                    Event::Click { x, y, .. } => fixer.click(shell, x, y),
                    Event::Wheel(s) | Event::WheelLines(s) => fixer.wheel(s as i32),
                    _ => {}
                }
                redraw = true;
                continue;
            }
            let mut ready = None;
            // Step 1677: the small bar over what is marked.
            match e {
                Event::Click { x, y, buttons } if panel.is_none() => {
                    let keys = if buttons & 2 == 0 { mini.click(x, y) } else { None };
                    redraw |= mini.hide();
                    if let Some(k) = keys {
                        ctx.feed(k);
                        redraw = true;
                        continue;
                    }
                }
                Event::Key(_) | Event::Wheel(_) | Event::WheelLines(_) | Event::Resize(..) => redraw |= mini.hide(),
                _ => {}
            }
            let plain = panel.is_none() && ctx.at.is_none() && !keys.open() && !help && !exporting && !picking;
            if plain && page.paged() && quillnav::on() && (!finding || !matches!(e, Event::Key(_))) && manual.is_none()
            {
                // Step 1679: the headings, pages and hits beside the page.
                let env = Env { shell: &*shell, folder };
                let set = |d: &Doc, f: &mut dyn FnMut(&Set)| f(&Set::of(d, kind, env.shell, env.folder));
                match nav.event(&e, &mut doc, &page, &set, &find[..find_n]) {
                    quillnav::Out::No => {}
                    quillnav::Out::Stay => {
                        redraw = true;
                        continue;
                    }
                    quillnav::Out::Keys(k) => {
                        ctx.feed(k);
                        redraw = true;
                        continue;
                    }
                    quillnav::Out::Go(at, from) => {
                        doc.at = at.min(doc.n);
                        anchor = from;
                        page.moved();
                        (last_kind, redraw) = (0, true);
                        continue;
                    }
                    quillnav::Out::Moved(at) => {
                        doc.at = at;
                        anchor = None;
                        page.moved();
                        (last_kind, typed_since, redraw) = (0, true, true);
                        continue;
                    }
                }
            }
            if plain && page.paged() && quillside::on() && !finding && outline.is_none() && manual.is_none() {
                // Step 1676: the panel beside the page.
                let env = Env { shell: &*shell, folder };
                match side.event(&e, &page, &doc, env, range(anchor, doc.at)) {
                    Out::No => {}
                    _ if kind != neo_page::Kind::Md => {
                        note = tr_static("U HTML-u toga nema: sačuvaj kao .odt.", "Not in HTML: save as .odt.");
                        redraw = true;
                        continue;
                    }
                    Out::Stay => {
                        redraw = true;
                        continue;
                    }
                    Out::Keys(k) => {
                        ctx.feed(k);
                        redraw = true;
                        continue;
                    }
                    Out::Do(p, pick) => {
                        panel = Some(p);
                        ready = Some(pick.map_or(Answer::Form, Answer::Pick));
                    }
                }
            }
            if let Some(p) = panel.as_mut() {
                // A list or a form takes the keys and the clicks.
                redraw = true;
                let chosen = ready.is_some();
                let mut ans = ready.unwrap_or(Answer::Stay);
                match e {
                    _ if chosen => {}
                    Event::Quit => break 'run,
                    Event::Key(0x1B) if esc == 0 => esc = 1,
                    Event::Key(b'[') if esc == 1 => esc = 2,
                    Event::Key(b'O' | b'{') if esc == 1 => esc = 3,
                    Event::Key(k @ b'A'..=b'D') if esc == 2 => {
                        p.arrow(k);
                        esc = 0;
                    }
                    Event::Key(_) if esc != 0 => esc = 0,
                    Event::Key(b) => ans = p.key(b),
                    Event::Click { x, y, .. } => ans = p.click(x, y),
                    Event::Wheel(s) | Event::WheelLines(s) => p.wheel(s as i32),
                    _ => {}
                }
                let done = match ans {
                    Answer::Stay => continue,
                    Answer::Close => None,
                    Answer::Pick(k) => Some(Some(k)),
                    Answer::Form => Some(None),
                };
                let Some(p) = panel.take() else { continue };
                if done.is_none() {
                    crate::quillfont::ask("");
                }
                if let Some(k) = done {
                    if !matches!(
                        p.what,
                        quilldress::What::Zoom
                            | quilldress::What::Print
                            | quilldress::What::Templates
                            | quilldress::What::Used
                    ) && crate::quillfont::asked().as_str().is_empty()
                    {
                        doc.step();
                        typed_since = true;
                    }
                    last_kind = 0;
                    quillmacro::picked(&p, k);
                    let sel = range(anchor, doc.at);
                    let env = Env { shell: &*shell, folder };
                    match crate::quilldo::panel(&mut page, &mut doc, env, &p, k, sel) {
                        crate::quilldo::Did::Text(sel) => {
                            anchor = sel.map(|s| s.0);
                            if let Some((_, e)) = sel {
                                doc.at = e;
                            }
                        }
                        crate::quilldo::Did::Open(c) => {
                            panel = crate::quilldo::open(&page, &doc, env, c, sel);
                            continue;
                        }
                        crate::quilldo::Did::Ask(a) => page.ask(&doc, a),
                        crate::quilldo::Did::New(k) => {
                            let own = k.wrapping_sub(crate::quilltemplates::ALL.len());
                            if k < crate::quilltemplates::ALL.len() {
                                next = crate::quill::from_template(shell, k, folder);
                            } else if own < p.mine_n {
                                next = crate::quillcmd::from_mine(shell, p.mine[own].as_str(), folder, None);
                            } else {
                                count_note = crate::quillcmd::save_template(shell, file, &doc.b[..doc.n], None);
                                continue;
                            }
                            if next.is_some() {
                                break 'run;
                            }
                            note = tr_static("Fajl nije napravljen.", "The file was not made.");
                        }
                        crate::quilldo::Did::Print(from, to, job) => {
                            count_note = crate::quillcmd::from_window(shell, file, &doc.b[..doc.n], (from, to, job));
                        }
                    }
                }
                continue;
            }
            if ctx.at.is_some() {
                let (entries, keys) = menu(range(anchor, doc.at).is_some(), mistake_at_cursor(&doc), &page, &doc);
                if ctx.take(&e, &entries, &keys) {
                    redraw = true;
                    continue;
                }
            }
            match e {
                Event::Quit => break 'run,
                Event::Key(b) => {
                    redraw = true;
                    // Step 1662: a key of the chosen set, or the person's own.
                    let writing = !finding && !exporting && !picking && !help;
                    if writing && !ctx.fed && page.ask.is_none() && outline.is_none() && manual.is_none() {
                        let alt = neo_gfx::modifiers() & (neo_keys::ALT | neo_keys::CTRL) == neo_keys::ALT;
                        if esc == 0 && alt && b == 0x11 {
                            told = Some(Tell::new());
                            continue;
                        }
                        if let Some(name) = macros.of(esc, b) {
                            esc = 0;
                            ear.forget();
                            note = play(shell, name.as_str());
                            continue;
                        }
                        if let Some(k) = keys.take(esc, b) {
                            esc = 0;
                            ear.forget();
                            ctx.feed(k);
                            continue;
                        }
                    }
                    let held = if ctx.fed { lent } else { neo_gfx::modifiers() };
                    ear.hear(b, held);
                    typed_since = true;
                    page.follow = true;
                    if esc == 0 {
                        note = "";
                        count_note = neo_rt::lang::Txt::new();
                    }
                    let shift = held & neo_keys::SHIFT != 0;
                    if exporting && esc == 0 {
                        // Esc is waited for below: arrows begin with it too.
                        exporting = b == 0x1B;
                        let kind = match b | 0x20 {
                            b's' => {
                                ctx.feed(b"\x1b{q");
                                None
                            }
                            b'w' => Some("DOCX"),
                            b'o' => Some("ODT"),
                            b'p' => Some("PDF"),
                            b'e' => Some("EPUB"),
                            b'h' => Some("HTML"),
                            _ => None,
                        };
                        if let Some(k) = kind {
                            // A note with fonts goes on as an ODT, and it is
                            // that one that is exported.
                            let odt = if doc.changed && !came && crate::quillcmd::formatted(doc.text()) {
                                save_odt(shell, file, &doc)
                            } else {
                                None
                            };
                            if odt.is_some() {
                                doc.changed = false;
                            } else if doc.changed {
                                save(shell, file, &mut doc);
                            }
                            let mut cmd = neo_rt::lang::Txt::new();
                            cmd.push("export \"");
                            cmd.push(odt.as_ref().map_or(file, |t| t.as_str()));
                            cmd.push("\" ");
                            cmd.push(k);
                            crate::quill::command(shell, cmd.as_str());
                            if odt.is_some() {
                                next = odt;
                                break 'run;
                            }
                            count_note = neo_rt::lang::Txt::new();
                            count_note.push(tr_static("Izvezeno: ", "Exported: "));
                            count_note.push(k);
                            count_note.push(tr_static(" (pored fajla)", " (beside the file)"));
                        }
                        if b != 0x1B {
                            continue;
                        }
                    }
                    if let Some(top) = manual {
                        // The manual takes the keys: arrows, Space, F2; Esc after.
                        match (esc, b) {
                            (0, 0x1B) => esc = 1,
                            (1, b'[') => esc = 2,
                            (1, b'O') => esc = 3,
                            (2, b'A') => {
                                manual = Some(top.saturating_sub(1));
                                esc = 0;
                            }
                            (2, b'B') => {
                                manual = Some(top + 1);
                                esc = 0;
                            }
                            (3, b'Q') => {
                                manual = None;
                                esc = 0;
                            }
                            (0, b' ') => manual = Some(top + crate::manview::page(h())),
                            _ => esc = 0,
                        }
                        redraw = true;
                        continue;
                    }
                    if picking && esc == 0 {
                        if b == 0x1B {
                            // Esc closes the picker only (below, after the keys).
                            esc = 1;
                            continue;
                        }
                        picking = false;
                        if let Some(k) = (b as char).to_digit(10) {
                            let i = (k as usize + 9) % 10;
                            doc.step();
                            if page.on {
                                page.letter(&mut doc, SYMBOLS[i].0.as_bytes());
                            } else {
                                doc.insert(SYMBOLS[i].0.as_bytes());
                            }
                            last_kind = 0;
                        }
                        continue;
                    }
                    if let Some(sel) = outline {
                        if esc == 0 && b != 0x1B {
                            let heads = headings(&doc);
                            match b {
                                b'\r' | b'\n' => {
                                    if let Some(&(off, _)) = heads.get(sel) {
                                        doc.at = off;
                                        if page.on {
                                            // After its # signs.
                                            doc.at += doc.text()[off..].find(' ').map_or(0, |k| k + 1);
                                            page.moved();
                                        }
                                        anchor = None;
                                    }
                                    outline = None;
                                }
                                _ => outline = None,
                            }
                            continue;
                        }
                        if esc == 2 && (b == b'A' || b == b'B') {
                            let n = headings(&doc).len().max(1);
                            outline = Some(if b == b'A' { (sel + n - 1) % n } else { (sel + 1) % n });
                            esc = 0;
                            continue;
                        }
                    }
                    if finding && esc == 0 && b != 0x1B {
                        let (field, len) = if in_repl { (&mut repl, &mut repl_n) } else { (&mut find, &mut find_n) };
                        match b {
                            b'\t' => in_repl = !in_repl,
                            b'\r' | b'\n' | 0x07 => {
                                if in_repl {
                                    // Replace the found word, then find the next.
                                    if let Some((s0, e0)) = range(anchor, doc.at) {
                                        if doc.b[s0..e0].eq_ignore_ascii_case(&find[..find_n]) {
                                            doc.step();
                                            doc.delete(s0, e0);
                                            doc.insert(&repl[..repl_n]);
                                            anchor = None;
                                        }
                                    }
                                }
                                note = find_next(&mut doc, &find[..find_n], &mut anchor);
                            }
                            0x01 => {
                                // Ctrl+A in the find line: replace all.
                                doc.step();
                                let n = replace_all(&mut doc, &find[..find_n], &repl[..repl_n]);
                                anchor = None;
                                count_note = neo_rt::lang::Txt::new();
                                let _ = core::fmt::Write::write_fmt(
                                    &mut count_note,
                                    format_args!("{} {}", tr_static("Zamenjeno:", "Replaced:"), n),
                                );
                            }
                            0x08 | 0x7F => {
                                while *len > 0 {
                                    *len -= 1;
                                    if field[*len] & 0xC0 != 0x80 {
                                        break;
                                    }
                                }
                            }
                            c if c >= 0x20 && *len < field.len() => {
                                field[*len] = c;
                                *len += 1;
                            }
                            _ => {}
                        }
                        continue;
                    }
                    if page.ask.is_some() && esc == 0 && b != 0x1B {
                        // The address or file box takes the keys.
                        if page.ask_key(b) {
                            doc.step();
                            let sel = range(anchor, doc.at);
                            page.answer(&mut doc, sel);
                            anchor = None;
                            last_kind = 0;
                        }
                        continue;
                    }
                    if page.strip.is_some() && esc == 0 && b != 0x1B {
                        // F6: Enter or Space presses the strip's button.
                        let press = matches!(b, b'\r' | b'\n' | b' ');
                        if press && page.paged() && quilltabs::on() {
                            // A tab opens and the keys stay on the bar.
                            match quilltabs::enter(page.strip.unwrap_or(0)) {
                                quilltabs::Done::Type(keys) => ctx.feed(keys),
                                _ => continue,
                            }
                        } else if press {
                            ctx.feed(page.strip_press());
                        }
                        page.strip = None;
                        continue;
                    }
                    if page.codes.focus && page.on && page.strip.is_none() && !help {
                        // Step 1661: the arrows walk the codes.
                        match (esc, b) {
                            (2, b'A'..=b'D') => {
                                esc = 0;
                                anchor = None;
                                page.codes.go(&mut doc, b);
                                page.moved();
                                continue;
                            }
                            (13, b'~') | (0, 0x08 | 0x7F) => {
                                esc = 0;
                                anchor = None;
                                last_kind = 0;
                                let mut codes = core::mem::replace(&mut page.codes, Reveal::NONE);
                                note = codes.take(&mut page, &mut doc);
                                page.codes = codes;
                                continue;
                            }
                            (0, b'\r' | b'\n') => {
                                change_code = true;
                                continue;
                            }
                            (0, 0x1B) => {}
                            // Writing goes on in the text; undo and the like stay here.
                            (0, 0x20.. | b'\t') => page.codes.focus = false,
                            _ => {}
                        }
                    }
                    match (esc, b) {
                        (1, b'[') => {
                            esc = 2;
                            continue;
                        }
                        (1, b'O') => {
                            esc = 3;
                            continue;
                        }
                        (3 | 6, b'V' | b'~') => {
                            // F7 (ESC O V from the desk): fix the word at the cursor.
                            if fix_word_at_cursor(&mut doc) {
                                note = tr_static("Ispravljeno (F7).", "Fixed (F7).");
                            } else {
                                note = tr_static("Ovde nema poznate greške.", "No known mistake here.");
                            }
                        }
                        (1, b'{') => {
                            esc = 7;
                            continue;
                        }
                        (3, b'X') => keys.menu = Some(0),
                        (3, b'Z') => {
                            let now = big.tally(doc.text())[0];
                            if quiet.before.is_some() {
                                quiet.end(win, &mut page, now);
                            } else if styled && fonts {
                                quiet.begin(win, &mut page, now);
                            } else {
                                note = tr_static(
                                    "Režim pisanja je za dokumente sa stranom (.md, .odt, .docx).",
                                    "The writing mode is for documents with a page (.md, .odt, .docx).",
                                );
                            }
                        }
                        (7, b'X') => fixer.window = Some(0),
                        (7, b'C') if styled => {
                            // Step 1689: a chart, new or the one picked.
                            let sel = range(anchor, doc.at);
                            let env = Env { shell: &*shell, folder };
                            note = crate::quilldo::chart(&mut page, &mut doc, env, win, file, sel);
                            anchor = None;
                            last_kind = 0;
                            typed_since = true;
                        }
                        (7, b'Q') => told = Some(Tell::new()),
                        (7, b'B') if styled && page.paged() => {
                            // Step 1681: the brush.
                            let (say, new) = brush.press(&mut page, &mut doc, &mut anchor);
                            note = say;
                            if new {
                                (last_kind, typed_since) = (0, true);
                            }
                        }
                        (7, b'B') => {
                            note = tr_static("Četkica je u prikazu strane (F5).", "The brush is in the page view (F5).")
                        }
                        (7, b'G') if fonts => {
                            // Step 1680: the templates and recent documents.
                            match quillstart::run(shell, win, (w(), h()), folder) {
                                Chosen::File(t) if t.as_str() != file => {
                                    next = Some(t);
                                    break 'run;
                                }
                                Chosen::Open => ctx.feed(b"\x1bOR"),
                                _ => {}
                            }
                            page.moved();
                        }
                        (7, b'H') if styled && fonts => {
                            // Step 1690: the document as slides.
                            match crate::quillshow::in_quill(shell, win, doc.text(), file, doc.at) {
                                Ok(at) => doc.at = at.min(doc.text().len()),
                                Err(why) => note = why,
                            }
                            anchor = None;
                        }
                        (7, b'Y') => picker = Some(Picker::phrases(shell, range(anchor, doc.at).is_some())),
                        (7, b'S') => {
                            let part = word_at_cursor(&doc);
                            let at = near.take().unwrap_or((w() / 2 - 130, 90));
                            picker = Picker::words(shell, &doc.text()[part.0..part.1], part, at);
                            if picker.is_none() {
                                note = tr_static(
                                    "Nema sinonima za ovu reč (rečnik je engleski).",
                                    "No synonyms for this word.",
                                );
                            }
                        }
                        (7, b'M') => {
                            let said = macros.open(shell);
                            note = if said.is_empty() { note } else { said };
                        }
                        (7, b'L') => keys.window = Some((0, false)),
                        (7, b'P') => {
                            keys.switch_prompts();
                            keys.menu = Some(0);
                        }
                        (7, b'I') if styled => {
                            // Step 1676: the panel, open or closed.
                            if !page.paged() {
                                note =
                                    tr_static("Panel je u prikazu strane (F5).", "The panel is in the page view (F5).");
                            } else {
                                quillside::toggle();
                                side.focus(false);
                            }
                        }
                        (7, b'K') if styled => {
                            // The menu's entry: open, or closed.
                            if page.on && page.codes.open {
                                page.codes.close();
                            } else {
                                if !page.on {
                                    page.switch();
                                }
                                page.codes.focus = false;
                                page.codes.switch(&mut doc);
                            }
                        }
                        (7, c) if styled => {
                            // The page view's own keys (steps 1602 to 1611).
                            let sel = range(anchor, doc.at);
                            let env = Env { shell: &*shell, folder };
                            if kind != neo_page::Kind::Md
                                && !matches!(c, b'n' | b'o' | b'q' | b'r' | b's' | b't' | b'y' | b'z')
                            {
                                note = tr_static("U HTML-u toga nema: sačuvaj kao .odt.", "Not in HTML: save as .odt.");
                            } else if crate::quilldo::silent(c) {
                                doc.step();
                                last_kind = 0;
                                if let Some((s, e)) = crate::quilldo::key(&mut page, &mut doc, env, c, sel) {
                                    (anchor, doc.at) = (Some(s), e);
                                }
                            } else if matches!(c, b'r' | b's') {
                                page.place.step(c == b'r');
                            } else {
                                panel = crate::quilldo::open(&page, &doc, env, c, sel);
                                if panel.is_some() {
                                    quillmacro::opened(c);
                                }
                            }
                        }
                        (7, _) => {}
                        (3, b'P') => help = !help,
                        (3, b'Q') => manual = Some(0),
                        (3, b'R') if styled && !ctx.fed && neo_gfx::modifiers() & neo_keys::ALT != 0 => {
                            // Alt+F3 (step 1661).
                            if !page.on {
                                page.switch();
                                (page.codes.open, page.codes.focus) = (false, false);
                            }
                            page.codes.switch(&mut doc);
                            anchor = None;
                        }
                        (3, b'R') | (3, b'S') => {
                            // F3 Open, F4 Save as (rounds 56 and 107).
                            redraw = true;
                            if b == b'R' {
                                match ask_open(shell, win, folder) {
                                    Some(t) if t.as_str() != file => {
                                        next = Some(t);
                                        break 'run;
                                    }
                                    _ => {}
                                }
                            } else {
                                let base = name.rsplit_once('.').map_or(name, |x| x.0);
                                let mut t = neo_rt::lang::Txt::new();
                                t.push(base);
                                t.push(tr_static("-kopija", "-copy"));
                                let rich = crate::quillcmd::formatted(doc.text());
                                if let Some(t) = ask_save(shell, win, folder, t.as_str(), rich) {
                                    // The text goes to the new name, the old file stays as it was.
                                    if write_doc(shell, t.as_str(), &doc.b[..doc.n]) {
                                        crate::session::kept_done(shell, file);
                                        doc.changed = false;
                                        println!("{} {}", tr("Sačuvano kao:", "Saved as:"), t.as_str());
                                        next = Some(t);
                                        break 'run;
                                    }
                                    note = tr_static(
                                        "Nije sačuvano (to mesto se ne može pisati).",
                                        "Not saved (that place cannot be written).",
                                    );
                                }
                            }
                            help = false;
                        }
                        (3, b'T') if styled => {
                            // F5: as printed, or the marks.
                            page.switch();
                            anchor = None;
                            last_kind = 0;
                            note = if page.paged() {
                                tr_static("Stranica (F5: nacrt).", "Page (F5: draft).")
                            } else if page.on {
                                tr_static("Nacrt (F5: oznake).", "Draft (F5: marks).")
                            } else if page.fonts {
                                tr_static("Oznake (F5: stranica).", "Marks (F5: page).")
                            } else {
                                tr_static("Oznake (F5: nacrt).", "Marks (F5: draft).")
                            };
                        }
                        (3, b'W') => {
                            if !crate::assist::beside(shell, file, &doc.b[..doc.n]) {
                                note = tr_static("Kartica nije otvorena.", "The card did not open.");
                            }
                        }
                        (3, b'U') if styled && (!page.paged() || quilltabs::mode() < 2) => {
                            let first = if page.paged() && quilltabs::on() { quilltabs::first() } else { 0 };
                            let was = page.strip.take();
                            if was.is_none() {
                                page.strip = Some(first);
                            } else if page.paged() && quillside::on() {
                                // F6 again: on to the panel.
                                side.focus(true);
                            }
                        }
                        (3, b'n') if styled => page.ask(&doc, Ask::Picture),
                        (3, k @ b'a'..=b'o') if styled => {
                            // The style strip (step 1433), in both views.
                            doc.step();
                            let sel = range(anchor, doc.at);
                            let was = doc.n;
                            page.style(&mut doc, k, sel);
                            anchor = still(&mut doc, sel.filter(|_| matches!(k, b'e' | b'f' | b'g')), was);
                            last_kind = 0;
                        }
                        (3, _) => {}
                        // ESC [ 3 ~, 5 ~, 6 ~: Delete, Page Up, Page Down.
                        (2, k @ (b'2' | b'3' | b'5' | b'6')) => {
                            esc = 10 + k - b'0';
                            continue;
                        }
                        (13, b'~') => {
                            if last_kind != 2 || anchor.is_some() {
                                doc.step();
                            }
                            last_kind = 2;
                            match range(anchor, doc.at) {
                                Some((s0, e0)) if page.on => page.delete_range(&mut doc, s0, e0),
                                Some((s0, e0)) => doc.delete(s0, e0),
                                None if page.on => page.delete(&mut doc),
                                None => {
                                    let to = doc.next();
                                    doc.delete(doc.at, to);
                                }
                            }
                            anchor = None;
                        }
                        (15 | 16, b'~') => {
                            if shift {
                                anchor.get_or_insert(doc.at);
                            } else {
                                anchor = None;
                            }
                            if page.on {
                                page.arrow(&mut doc, Env { shell: &*shell, folder }, b'0' + esc - 10, false);
                            } else {
                                (0..shown() - 1).for_each(|_| doc.vertical(esc == 15));
                            }
                            last_kind = 0;
                        }
                        (10..=19, _) => {}
                        (2, b'1') => {
                            // ESC [ 1 1 ~ is F1 on some terminals.
                            esc = 4;
                            continue;
                        }
                        (4, b'1') => {
                            esc = 5;
                            continue;
                        }
                        (5, b'~') => help = !help,
                        (4, b'8') => {
                            // ESC [ 1 8 ~ is F7 on a terminal.
                            esc = 6;
                            continue;
                        }
                        (4 | 5 | 6, _) => {}
                        // Esc here may begin F1 again: it closes the help
                        // when nothing follows it.
                        (0, 0x1B) if help => {
                            esc = 1;
                            continue;
                        }
                        _ if help => help = false,
                        (2, k @ (b'C' | b'D')) if page.strip.is_some() => page.strip_key(k == b'C'),
                        (2, k @ (b'A' | b'B')) if page.strip.is_some() => {
                            if page.paged() && quilltabs::on() {
                                page.strip = page.strip.map(|s| quilltabs::row(s, k == b'B'));
                            }
                        }
                        (2, k @ (b'A' | b'B' | b'C' | b'D' | b'H' | b'F')) => {
                            if shift {
                                anchor.get_or_insert(doc.at);
                            } else {
                                anchor = None;
                            }
                            let ctrl = held & neo_keys::CTRL != 0;
                            match k {
                                // Ctrl+Home and Ctrl+End: the whole text.
                                b'H' | b'F' if ctrl => {
                                    let (s0, e0) = if page.on { page.all(&doc) } else { (0, doc.n) };
                                    doc.at = if k == b'H' { s0 } else { e0 };
                                    page.moved();
                                }
                                _ if page.on => page.arrow(&mut doc, Env { shell: &*shell, folder }, k, ctrl),
                                b'A' => doc.vertical(true),
                                b'B' => doc.vertical(false),
                                b'C' if ctrl => doc.word_right(),
                                b'D' if ctrl => doc.word_left(),
                                b'C' => doc.right(),
                                b'D' => doc.left(),
                                b'H' => doc.home(),
                                _ => doc.end(),
                            }
                            last_kind = 0;
                        }
                        (2, _) => {}
                        (_, 0x1B) => {
                            esc = 1;
                            continue;
                        }
                        (1, _) => break 'run,
                        (_, 0x13) if !came && crate::quillcmd::formatted(doc.text()) => {
                            // Fonts and pages do not belong in a plain note.
                            next = save_odt(shell, file, &doc);
                            if next.is_some() {
                                doc.changed = false;
                                break 'run;
                            }
                            note = tr_static("Nije sačuvano.", "Not saved.");
                        }
                        (_, 0x13) => {
                            if save(shell, file, &mut doc) {
                                println!("{} {}", tr("Sačuvano:", "Saved:"), file);
                                note = "";
                            }
                        }
                        (_, 0x01) => {
                            (anchor, doc.at) = (Some(0), doc.n);
                            if page.on {
                                let (s0, e0) = page.all(&doc);
                                (anchor, doc.at) = (Some(s0), e0);
                            }
                        }
                        (_, 0x03 | 0x18) => {
                            let (s0, e0) = range(anchor, doc.at).unwrap_or_else(|| {
                                if page.on {
                                    let b = page.block(&doc);
                                    if b.what.is_object() {
                                        b.outer
                                    } else {
                                        b.inner
                                    }
                                } else {
                                    (doc.line_start(doc.at), doc.line_end(doc.at))
                                }
                            });
                            keep_clip(&doc.b[s0..e0]);
                            if b == 0x18 && e0 > s0 {
                                doc.step();
                                if page.on {
                                    page.delete_range(&mut doc, s0, e0);
                                } else {
                                    doc.delete(s0, e0);
                                }
                                anchor = None;
                                last_kind = 3;
                            }
                            note = if b == 0x18 {
                                tr_static("Isečeno.", "Cut.")
                            } else {
                                tr_static("Kopirano.", "Copied.")
                            };
                        }
                        (_, 0x16) => {
                            doc.step();
                            let text = clip_text();
                            match range(anchor, doc.at) {
                                Some((s0, e0)) if page.on => page.delete_range(&mut doc, s0, e0),
                                Some((s0, e0)) => doc.delete(s0, e0),
                                None => {}
                            }
                            anchor = None;
                            if page.on {
                                page.paste(&mut doc, text);
                            } else {
                                doc.insert(text.as_bytes());
                            }
                            last_kind = 3;
                        }
                        (_, 0x15) => {
                            note = if doc.undo(false) {
                                tr_static("Poništeno.", "Undone.")
                            } else {
                                tr_static("Nema više za poništavanje.", "Nothing more to undo.")
                            };
                            page.moved();
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, 0x12) => {
                            note = if doc.undo(true) {
                                tr_static("Vraćeno.", "Redone.")
                            } else {
                                tr_static("Nema za vraćanje.", "Nothing to redo.")
                            };
                            page.moved();
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, 0x06) => {
                            finding = true;
                            note = "";
                        }
                        (_, 0x05) => exporting = true,
                        (_, 0x0F) if page.paged() && kind == neo_page::Kind::Md => {
                            let open = quillnav::toggle();
                            nav.focus(open, &doc);
                            page.moved();
                        }
                        (_, 0x0F) => {
                            outline = Some(0);
                            if headings(&doc).is_empty() {
                                outline = None;
                                note = tr_static(
                                    "Nema naslova (# na početku reda).",
                                    "No headings (# at the start of a line).",
                                );
                            }
                        }
                        (_, 0x0B) if page.on => page.ask(&doc, Ask::Link),
                        (_, 0x02) if page.on || is_html => {
                            doc.step();
                            let sel = range(anchor, doc.at);
                            let was = doc.n;
                            page.mark(&mut doc, neo_page::Mark::Bold, sel);
                            anchor = still(&mut doc, sel, was);
                            last_kind = 0;
                        }
                        (_, b'\t') if styled && held & neo_keys::CTRL != 0 => {
                            // Ctrl+I comes as Tab with Ctrl held.
                            doc.step();
                            let sel = range(anchor, doc.at);
                            let was = doc.n;
                            page.mark(&mut doc, neo_page::Mark::Italic, sel);
                            anchor = still(&mut doc, sel, was);
                            last_kind = 0;
                        }
                        (_, 0x02 | 0x0B) => {
                            // Ctrl+B: **bold**; Ctrl+K: [link](address).
                            doc.step();
                            let (open, close): (&[u8], &[u8]) = if b == 0x02 { (b"**", b"**") } else { (b"[", b"]()") };
                            let (s0, e0) = range(anchor, doc.at).unwrap_or((doc.at, doc.at));
                            doc.at = e0;
                            doc.insert(close);
                            doc.at = s0;
                            doc.insert(open);
                            // The cursor inside: after the bold text, or in the ().
                            doc.at = e0 + open.len() + if b == 0x02 { 0 } else { close.len() - 1 };
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, 0x07) => note = find_next(&mut doc, &find[..find_n], &mut anchor),
                        (_, 0x10) => picking = true,
                        (_, 0x14) => {
                            // Ctrl+T: the table of contents at the cursor.
                            if headings(&doc).is_empty() {
                                note = tr_static(
                                    "Nema naslova (# na početku reda).",
                                    "No headings (# at the start of a line).",
                                );
                            } else {
                                doc.step();
                                let Some(mut toc) = Moment::new(64 << 10) else { continue };
                                let k = contents(&doc, &mut toc);
                                if page.on {
                                    // A list of its own after this paragraph.
                                    doc.at = page.block(&doc).outer.1;
                                    doc.insert(b"\n\n");
                                }
                                doc.insert(&toc[..k]);
                                note = tr_static("Sadržaj je ubačen (Ctrl+T).", "Contents put in (Ctrl+T).");
                            }
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, 0x0E) => {
                            // Ctrl+N: a footnote mark here, its text at the end.
                            doc.step();
                            let n = next_footnote(&doc);
                            let mut mark = neo_rt::lang::Txt::new();
                            let _ = core::fmt::Write::write_fmt(&mut mark, format_args!("[^{}]", n));
                            doc.insert(mark.as_str().as_bytes());
                            doc.at = doc.n;
                            if !doc.text().ends_with('\n') {
                                doc.insert(b"\n");
                            }
                            if page.on && !doc.text().ends_with("\n\n") {
                                doc.insert(b"\n");
                            }
                            mark.push(": ");
                            doc.insert(b"\n");
                            doc.insert(mark.as_str().as_bytes());
                            anchor = None;
                            last_kind = 0;
                            note = tr_static("Fusnota: piši njen tekst (Ctrl+N).", "Footnote: type its text (Ctrl+N).");
                        }
                        (_, c) if c == 0x08 || c == 0x7F || c >= 0x20 || c == b'\r' || c == b'\n' || c == b'\t' => {
                            // An edit: one undo step for each run of typing
                            // or deleting, a new one after a move.
                            let kind = if c == 0x08 || c == 0x7F { 2 } else { 1 };
                            if kind != last_kind || anchor.is_some() {
                                doc.step();
                            }
                            last_kind = kind;
                            let had_sel = if let Some((s0, e0)) = range(anchor, doc.at) {
                                if page.on {
                                    page.delete_range(&mut doc, s0, e0);
                                } else {
                                    doc.delete(s0, e0);
                                }
                                true
                            } else {
                                false
                            };
                            anchor = None;
                            quillwrite::key(matches!(c, b'\r' | b'\n'));
                            // The letter that is whole now (step 1663).
                            let mut whole = (c.is_ascii_graphic() || c == b' ').then_some(c as char);
                            if page.on && matches!(c, b'\r' | b'\n') && !phrase_typed(&mut doc, &mut page, shell, '\n')
                            {
                                if let Some(t) = fixer.typed(&mut doc, &page, '\n', keys.shown("undo")) {
                                    count_note = t;
                                }
                            }
                            match c {
                                0x08 | 0x7F if !had_sel && page.on => page.backspace(&mut doc),
                                0x08 | 0x7F if !had_sel => doc.backspace(),
                                0x08 | 0x7F => {}
                                b'\r' | b'\n' if page.on => page.enter(&mut doc),
                                b'\t' if page.on => page.tab(&mut doc, shift),
                                b'\r' | b'\n' => doc.insert(b"\n"),
                                b'\t' => doc.insert(b"    "),
                                c if c >= 0x80 => {
                                    // A Serbian letter comes as two bytes of UTF-8.
                                    if c & 0xC0 != 0x80 {
                                        have = 0;
                                    }
                                    if have < 4 {
                                        utf[have] = c;
                                        have += 1;
                                    }
                                    let need = match utf[0] {
                                        0xC0..=0xDF => 2,
                                        0xE0..=0xEF => 3,
                                        0xF0..=0xF7 => 4,
                                        _ => 1,
                                    };
                                    if have == need {
                                        whole = core::str::from_utf8(&utf[..have]).ok().and_then(|t| t.chars().next());
                                        if page.on {
                                            page.letter(&mut doc, &utf[..have]);
                                        } else {
                                            doc.insert(&utf[..have]);
                                        }
                                        have = 0;
                                    }
                                }
                                c if page.on => page.letter(&mut doc, &[c]),
                                c => doc.insert(&[c]),
                            }
                            if let Some(c) = whole.filter(|_| page.on) {
                                if !c.is_alphanumeric() && phrase_typed(&mut doc, &mut page, shell, c) {
                                    last_kind = 0;
                                } else if let Some(t) = fixer.typed(&mut doc, &page, c, keys.shown("undo")) {
                                    count_note = t;
                                    last_kind = 0;
                                }
                            }
                        }
                        _ => {}
                    }
                    esc = 0;
                }
                Event::Click { x, y, .. } if exporting => ctx.feed(export_hit(x, y)),
                Event::Click { x, y, .. } if quillmacro::on_sign(x, y) => ctx.feed(b"\x1b{M"),
                Event::Click { x, y, buttons } if quillwrite::on() && buttons & 1 != 0 && y >= h() - LH - 6 => {
                    // Step 1665: the quiet row.
                    if quillwrite::click(x, quiet.words(big.tally(doc.text())[0])) {
                        ctx.feed(b"\x1bOZ");
                    }
                    redraw = true;
                }
                Event::Click { x, y, buttons }
                    if page.paged() && quilltabs::on() && y < quilltabs::high() && !quillwrite::on() =>
                {
                    // Step 1675: the tabs and their buttons.
                    match quilltabs::click(x, y, buttons) {
                        quilltabs::Done::Type(keys) => ctx.feed(keys),
                        quilltabs::Done::Say(words) => count_note = words,
                        quilltabs::Done::Nothing => {}
                    }
                    page.ask = None;
                    page.strip = None;
                    help = false;
                    redraw = true;
                }
                Event::Click { x, y, .. }
                    if y < TB && !quillwrite::on() && (!page.paged() || quilltabs::mode() == 1) =>
                {
                    // A button on the strip types its keys (round 56).
                    if let Some(k) = button_hit(x) {
                        ctx.feed(BUTTONS[k].2);
                    }
                    help = false;
                    redraw = true;
                }
                Event::Click { x, y, buttons }
                    if styled && y < y0() - 4 && !quillwrite::on() && (!page.paged() || quilltabs::mode() == 1) =>
                {
                    // The style strip (step 1433). The right button says
                    // what a button of the page view is.
                    if buttons & 2 != 0 && page.paged() {
                        if let Some(k) = crate::quillstrip::hit(x) {
                            let b = &crate::quillstrip::ALL[k];
                            note = tr_static(b.sr, b.en);
                        }
                    } else if let Some(keys) = crate::quillpage::style_hit(x, page.paged()) {
                        ctx.feed(keys);
                    }
                    page.ask = None;
                    help = false;
                    redraw = true;
                }
                Event::Click { x, y, .. } if page.paged() && y < crate::quillpaper::top(page.place.ruler) => {
                    // The ruler (step 1604): a mark is taken hold of.
                    let s = Set::of(&doc, kind, shell, folder);
                    match quillstyle::grab(&page.place, &s, doc.at, x, y - crate::quillpaper::top(false)) {
                        Hold::Unit => {
                            crate::looks::keep("quillunit", if quillstyle::inches() { "cm" } else { "inch" });
                        }
                        h if kind == neo_page::Kind::Md => drag = Some(Drag::Ruler(h, x)),
                        _ => {}
                    }
                    redraw = true;
                }
                Event::Click { x, y, .. } if keys.answer(x, y) => redraw = true,
                Event::Click { x, y, .. } if styled && y >= h() - LH - 6 => {
                    // The status bar (step 1610): the zoom, or counting.
                    if let Some(p) = crate::quillsheet::pull(x, y, false).filter(|_| page.paged()) {
                        // Step 1678: the slider; it follows when let go.
                        match p {
                            Pull::Step(more) => page.place.step(more),
                            Pull::To(z) => {
                                page.place.to(z);
                                sliding = true;
                            }
                        }
                        redraw = true;
                    } else if page.paged() && x > w() - 114 {
                        ctx.feed(b"\x1b{n");
                    } else {
                        ctx.feed(b"\x1b{o");
                    }
                }
                Event::Release { x, y } if core::mem::take(&mut sliding) => {
                    if let Some(Pull::To(z)) = crate::quillsheet::pull(x, y, true) {
                        page.place.to(z);
                    }
                    redraw = true;
                }
                Event::Release { x, y } => {
                    if let Some(d) = drag.take() {
                        let sel = range(anchor, doc.at);
                        let env = Env { shell: &*shell, folder };
                        if matches!(d, Drag::Words(..)) || d.moved(x, y) {
                            if !matches!(d, Drag::Words(..)) {
                                doc.step();
                                last_kind = 0;
                                typed_since = true;
                            }
                            let words = matches!(d, Drag::Words(..));
                            if let Some(to) = d.done(&mut page, &mut doc, env, (x, y), sel) {
                                anchor = to;
                            }
                            if words && brush.holds() && page.paged() {
                                // Step 1681: what was marked is painted.
                                brush.used(&mut page, &mut doc, &mut anchor);
                                (last_kind, typed_since) = (0, true);
                            } else if words {
                                mini.show(&page, &doc, env, range(anchor, doc.at));
                            }
                            redraw = true;
                        } else if matches!(d, Drag::Ruler(Hold::New, _)) {
                            doc.step();
                            typed_since = true;
                            d.done(&mut page, &mut doc, env, (x, y), sel);
                            redraw = true;
                        }
                    }
                }
                Event::Click { x, y, .. }
                    if crate::quillcodes::tall() > 0 && y >= h() - LH - 6 - crate::quillcodes::tall() =>
                {
                    // The codes under the page (step 1661).
                    use crate::quillcodes::Hit;
                    match page.codes.hit(&doc, x, y) {
                        Hit::Close => page.codes.close(),
                        Hit::Code(c) if page.codes.is_on(&doc, &c) => change_code = true,
                        Hit::Code(c) => {
                            page.codes.choose(&mut doc, c);
                            anchor = None;
                            page.moved();
                        }
                        Hit::At(at) => {
                            doc.at = at;
                            anchor = None;
                            page.codes.focus = false;
                            page.moved();
                        }
                        Hit::Nothing => {}
                    }
                    last_kind = 0;
                    note = "";
                    help = false;
                    redraw = true;
                }
                Event::Click { x, y, buttons } if buttons & 2 != 0 => {
                    // Step 1412: a right click opens the menu there; the
                    // cursor goes to the word clicked, unless it is inside
                    // the selection (then Cut and Copy work on it).
                    if y < h() - LH - 6 {
                        let row = top + ((y - y0()).max(0) / LH) as usize;
                        let col = ((x - 8).max(0) / CW) as usize;
                        let at = if page.on {
                            page.hit(&doc, Env { shell: &*shell, folder }, x, y)
                        } else {
                            offset_at(&doc, row, col)
                        };
                        if !range(anchor, doc.at).is_some_and(|(s0, e0)| (s0..e0).contains(&at)) {
                            anchor = None;
                            doc.at = at;
                        }
                    }
                    let (entries, _) = menu(range(anchor, doc.at).is_some(), mistake_at_cursor(&doc), &page, &doc);
                    ctx.open((x, y), &entries, (w(), h()));
                    near = Some((x, y));
                    help = false;
                    picking = false;
                    redraw = true;
                }
                Event::Click { x, y, .. } if y < h() - LH - 6 => {
                    page.codes.focus = false;
                    // A click puts the cursor there; with Shift it marks up to it.
                    let now = crate::ticks().0;
                    let twice = tapped.0 != 0
                        && now <= tapped.0 + crate::hands::double_ticks()
                        && (x - tapped.1).abs() < 4
                        && (y - tapped.2).abs() < 4;
                    tapped = if twice { (0, 0, 0) } else { (now, x, y) };
                    if page.paged() && kind == neo_page::Kind::Md {
                        let env = Env { shell: &*shell, folder };
                        if let Some(k) = crate::quilldo::margin(&page, &doc, env, x, y).filter(|_| twice) {
                            // Two clicks over or under the words: the header
                            // or the footer (step 1608).
                            panel = crate::quilldo::open(&page, &doc, env, b'l', None).map(|p| p.at(6 + k));
                            redraw = true;
                            continue;
                        }
                        if let Some(at) = twice.then(|| crate::quilldo::chart_under(&page, &doc, env, x, y)).flatten() {
                            // Two clicks on a chart: its numbers.
                            doc.at = at;
                            anchor = None;
                            ctx.feed(b"\x1b{C");
                            redraw = true;
                            continue;
                        }
                        drag = crate::quilldo::hold(&page, &doc, env, x, y);
                        if matches!(drag, Some(Drag::Column(..))) {
                            continue;
                        }
                    }
                    let row = top + ((y - y0()).max(0) / LH) as usize;
                    let col = ((x - 8).max(0) / CW) as usize;
                    let shift = neo_gfx::modifiers() & neo_keys::SHIFT != 0;
                    if shift {
                        anchor.get_or_insert(doc.at);
                    } else {
                        anchor = None;
                    }
                    doc.at = if page.on {
                        page.hit(&doc, Env { shell: &*shell, folder }, x, y)
                    } else {
                        offset_at(&doc, row, col)
                    };
                    if page.on {
                        page.moved();
                        let at = doc.at;
                        if !shift && page.tick(&mut doc, Env { shell: &*shell, folder }, at, x) {
                            typed_since = true;
                        }
                        if twice && !shift {
                            // Two clicks mark the word.
                            if let Some((s, e)) = page.change(&mut doc, |t| t.word()) {
                                (anchor, doc.at) = (Some(s), e);
                            }
                            let env = Env { shell: &*shell, folder };
                            mini.show(&page, &doc, env, range(anchor, doc.at));
                            drag = None;
                        } else if !shift && drag.is_none() {
                            drag = Some(Drag::Words(at));
                        }
                    }
                    last_kind = 0;
                    note = "";
                    redraw = true;
                }
                Event::Wheel(s) if page.paged() && neo_gfx::modifiers() & neo_keys::CTRL != 0 => {
                    // Ctrl with the wheel: the zoom (step 1601).
                    page.place.step(s > 0);
                    redraw = true;
                }
                Event::Wheel(s) | Event::WheelLines(s) if page.on => {
                    page.wheel(s as i32);
                    redraw = true;
                }
                Event::Wheel(s) | Event::WheelLines(s) => {
                    top = if s > 0 { top.saturating_sub(s as usize) } else { top + (-s) as usize };
                    redraw = true;
                }
                _ => {}
            }
        }
        if keys.open() && keys.escape() || fixer.window.is_some() && fixer.escape() {
            redraw = true;
        }
        if mini.again && panel.is_none() && page.ask.is_none() && ctx.at.is_none() {
            let env = Env { shell: &*shell, folder };
            mini.show(&page, &doc, env, range(anchor, doc.at));
            redraw = true;
        }
        if nav.escape() {
            (redraw, esc) = (true, 0);
        }
        redraw |= nav.waits(&doc);
        if side.escape() || macros.escape() {
            redraw = true;
        }
        if picker.as_mut().is_some_and(Picker::escape) {
            (picker, redraw) = (None, true);
        }
        if core::mem::take(&mut change_code) {
            let env = Env { shell: &*shell, folder };
            let mut codes = core::mem::replace(&mut page.codes, Reveal::NONE);
            match codes.change(&mut page, &mut doc, env, &mut anchor) {
                Ok(p) => panel = p,
                Err(n) => note = n,
            }
            page.codes = codes;
            last_kind = 0;
            redraw = true;
        }
        if ctx.settle() {
            redraw = true;
        }
        if esc == 1
            && (exporting
                || picking
                || finding
                || help
                || outline.is_some()
                || page.ask.is_some()
                || page.strip.is_some()
                || page.codes.focus
                || quiet.before.is_some())
        {
            ear.alone();
        }
        if esc == 1 && panel.is_some() {
            panel = None;
            esc = 0;
            redraw = true;
        }
        if esc == 1 && brush.down() {
            note = tr_static("Četkica je spuštena.", "The brush is put down.");
            (esc, redraw) = (0, true);
        }
        if esc == 1 && (exporting || picking || outline.is_some() || manual.is_some()) {
            exporting = false;
            picking = false;
            outline = None;
            manual = None;
            esc = 0;
            redraw = true;
        }
        if esc == 1 && help {
            help = false;
            esc = 0;
            redraw = true;
        }
        if esc == 1 && page.on && page.codes.focus && page.ask.is_none() && page.strip.is_none() && !finding {
            page.codes.focus = false;
            esc = 0;
            redraw = true;
        }
        if esc == 1 && (page.ask.is_some() || page.strip.is_some()) {
            page.ask = None;
            page.strip = None;
            esc = 0;
            redraw = true;
        }
        if esc == 1 {
            if !finding && quiet.before.is_some() {
                // Step 1665: out of the writing mode, not of the document.
                quiet.end(win, &mut page, big.tally(doc.text())[0]);
                esc = 0;
                redraw = true;
            } else if finding {
                // Esc leaves the find line, not the window.
                finding = false;
                esc = 0;
                redraw = true;
            } else {
                break;
            }
        }
        if told.as_mut().is_some_and(Tell::escape) {
            (told, redraw) = (None, true);
        }
        let moves = told.is_some() || panel.is_some() && quillbrush::wanted();
        if moves != follows {
            follows = moves;
            let _ = win.want_moves(moves);
        }
        match &panel {
            Some(p) => {
                let env = Env { shell: &*shell, folder };
                redraw |= preview.show(&mut page, &mut doc, env, p, &mut anchor);
            }
            None => redraw |= preview.off(&mut page, &mut doc, &mut anchor),
        }
        if redraw {
            if core::mem::take(&mut doc.full) {
                note = tr_static(
                    "Ne staje više: dokument ima do 4 MB teksta.",
                    "No more fits: a document has up to 4 MB of text.",
                );
            }
            // The marks view scrolls by rows; the others by themselves.
            let r = if page.on { top } else { cursor_row(&doc) };
            if r < top {
                top = r;
            } else if r >= top + shown() {
                top = r + 1 - shown();
            }
            let f = core::str::from_utf8(&find[..find_n]).unwrap_or("");
            let r = core::str::from_utf8(&repl[..repl_n]).unwrap_or("");
            let shown_note = if count_note.as_str().is_empty() { note } else { count_note.as_str() };
            let view = View {
                sel: range(anchor, doc.at),
                find: if finding { Some(f) } else { None },
                repl: if finding && (in_repl || repl_n > 0) { Some((r, in_repl)) } else { None },
                note: shown_note,
            };
            if quiet.before.is_some() && !page.paged() {
                // F5 asked for another view.
                let (on, sheets) = (page.on, page.sheets);
                quiet.end(win, &mut page, big.tally(doc.text())[0]);
                (page.on, page.sheets) = (on, sheets);
            }
            draw_all(
                shell,
                win,
                &mut page,
                &doc,
                (name, mode, folder),
                lower_md,
                top,
                &view,
                (big.tally(doc.text())[0] as usize, marked(&doc, view.sel)),
            );
            if page.paged() && quillnav::on() {
                let s = Set::of(&doc, kind, shell, folder);
                nav.draw(&win.canvas, &doc, &s, page.place.pages, page.place.page, &find[..find_n]);
            }
            if page.paged() && quillside::on() {
                let env = Env { shell: &*shell, folder };
                side.draw(&win.canvas, &page, &doc, &Set::of(&doc, kind, shell, folder), env);
            }
            if panel.is_none() {
                mini.draw(&win.canvas, &page, &doc, &Set::of(&doc, kind, shell, folder));
            }
            if quillwrite::on() {
                let mut t = neo_rt::lang::Txt::new();
                if let Some(f) = view.find {
                    [tr_static("Nađi: ", "Find: "), f].iter().for_each(|s| t.push(s));
                    if let Some((r, _)) = view.repl {
                        [tr_static("   zameni sa: ", "   replace with: "), r].iter().for_each(|s| t.push(s));
                    }
                } else {
                    t.push(view.note);
                }
                quillwrite::row(&win.canvas, quiet.words(big.tally(doc.text())[0]), t.as_str());
            }
            page.draw_ask(&win.canvas);
            if help {
                draw_help(&win.canvas);
            }
            if exporting {
                draw_export(&win.canvas);
            }
            if let Some(sel) = outline {
                draw_outline(&win.canvas, &doc, sel);
            }
            if picking {
                draw_symbols(&win.canvas);
            }
            if let Some(p) = panel.as_ref() {
                p.draw(&win.canvas, &Set::of(&doc, kind, shell, folder));
            }
            keys.draw(&win.canvas);
            macros.draw(&win.canvas);
            fixer.draw(&win.canvas);
            if let Some(p) = &picker {
                p.draw(&win.canvas);
            }
            if let Some(t) = &told {
                t.draw(&win.canvas, &keys);
            }
            if ctx.at.is_some() {
                let (entries, _) = menu(range(anchor, doc.at).is_some(), mistake_at_cursor(&doc), &page, &doc);
                ctx.draw(win, &entries, &MENU_COLORS);
            }
            if let Some(top) = manual {
                let col = (BAR, PAGE, ACCENT, INK, MUTED);
                manual = Some(crate::manview::draw(&win.canvas, w(), h(), &crate::quillhelp::CHAPTER, top, col));
            }
            let _ = win.drawn_at(w(), h());
        }
        if !redraw && page.go(&doc, Env { shell: &*shell, folder }) {
            // The last page is laid out: now their number is the real one.
            again = true;
        }
        // Every 5 seconds; a long book, which takes longer to write, less
        // often: 1 MB every 21.
        if typed_since && !preview.is_on() && doc.changed && neo_rt::clock() >= kept_at + 5 + (doc.n >> 16) as u64 {
            crate::session::keep(shell, file, &doc.b[..doc.n]);
            crate::session::opened(shell, file, doc.at);
            kept_at = neo_rt::clock();
            typed_since = false;
        }
        neo_rt::sleep(1);
    }
    preview.off(&mut page, &mut doc, &mut anchor);
    if follows {
        let _ = win.want_moves(false);
    }
    quiet.end(win, &mut page, big.tally(doc.text())[0]);
    if doc.changed && !came && next.is_none() && crate::quillcmd::formatted(doc.text()) {
        // Closing: the ODT beside the note, the note as it was.
        if save_odt(shell, file, &doc).is_some() {
            doc.changed = false;
            crate::session::kept_done(shell, file);
        }
    }
    if doc.changed && save(shell, file, &mut doc) {
        println!("{} {}", tr("Sačuvano:", "Saved:"), file);
    }
    if !doc.changed {
        crate::session::closed(shell, file);
    }
    if next.is_some() {
        return next;
    }
    crate::assist::alone();
    let words = big.tally(doc.text())[0];
    println!("{} {} {}", tr("Pero je zatvoren;", "Quill is closed;"), words, tr("reči.", "words."));
    None
}

/// What the mouse pulls until it lets go.
pub enum Drag {
    /// Words being marked, from this place.
    Words(usize),
    /// A mark of the ruler, from this `x`.
    Ruler(Hold, i32),
    /// A picture's corner: the block, the side it grows to (1 or -1), its
    /// width in twips and where it was taken.
    Picture(usize, i32, i32, i32),
    /// The right edge of a table's column.
    Column(usize, usize, i32),
}

impl Drag {
    fn moved(&self, x: i32, _y: i32) -> bool {
        match self {
            Drag::Words(_) => true,
            Drag::Ruler(_, from) | Drag::Picture(.., from) | Drag::Column(.., from) => (x - from).abs() > 2,
        }
    }

    /// The button let go at `at`; Some(the new other end of the marked
    /// part) when that changed.
    fn done(
        self,
        page: &mut Page,
        doc: &mut Doc,
        env: Env,
        (x, y): (i32, i32),
        sel: Option<(usize, usize)>,
    ) -> Option<Option<usize>> {
        crate::quilldo::release(page, doc, env, self, (x, y), sel)
    }
}

/// Words in the marked part.
fn marked(doc: &Doc, sel: Option<(usize, usize)>) -> usize {
    let Some((s, e)) = sel else { return 0 };
    if !STRIP.load(Relaxed) {
        return crate::quilldo::count(doc.text(), false, sel)[1] as usize;
    }
    let p = doc.big.parts.borrow();
    let part = (p.get(p.of(s)).0, p.get(p.of(e)).1);
    crate::quilldo::count_in(doc.text(), doc.big.kind, part, sel)[1] as usize
}

/// The whole window but for the boxes over it.
#[allow(clippy::too_many_arguments)]
fn draw_all(
    shell: &Shell,
    win: &Window,
    page: &mut Page,
    doc: &Doc,
    (name, mode, folder): (&str, &str, &str),
    md: bool,
    top: usize,
    view: &View,
    words: (usize, usize),
) {
    let c = &win.canvas;
    let env = Env { shell, folder };
    if quillwrite::on() {
        // Step 1665: the page alone; the quiet row comes after it.
        page.codes.fit(false);
        page.draw(c, doc, view.sel, env);
        return;
    }
    if page.on {
        page.codes.fit(true);
        page.draw(c, doc, view.sel, env);
        page.codes.draw(c, doc);
    } else {
        page.codes.fit(false);
        draw(c, doc, md, top, view);
    }
    if STRIP.load(Relaxed) {
        page.draw_strip(c, doc, env);
    }
    let to = page.address(doc).unwrap_or("");
    draw_frame(c, doc, name, mode, page.on.then_some(to), view, page, words);
}

/// Writes the text as `file`: as it is, or as DOCX or ODT by the name
/// (step 766).
fn write_doc(shell: &Shell, file: &str, text: &[u8]) -> bool {
    if crate::office::kind(file).is_some() {
        crate::office::write_md(shell, file, text)
    } else {
        shell.put_quiet(file, text)
    }
}

/// A note that got fonts, colours or a page of its own goes on as an ODT
/// beside it (the owner's choice, step 1600); the new file's name.
fn save_odt(shell: &Shell, file: &str, doc: &Doc) -> Option<neo_rt::lang::Txt> {
    for i in 1..100 {
        let mut ext = neo_rt::lang::Txt::new();
        let _ = if i == 1 {
            core::fmt::Write::write_str(&mut ext, ".odt")
        } else {
            core::fmt::Write::write_fmt(&mut ext, format_args!("-{}.odt", i))
        };
        let name = crate::quillcmd::renamed(file, ext.as_str());
        if shell.open(name.as_str()).map(|h| crate::close_after(h, ())).is_some() {
            continue;
        }
        if !crate::office::write_md(shell, name.as_str(), &doc.b[..doc.n]) {
            return None;
        }
        crate::session::kept_done(shell, file);
        println!(
            "{} {} ({})",
            tr("Sačuvano kao", "Saved as"),
            name.as_str(),
            tr(
                "fontovi i boje ne staju u .md, beleška je ostala kakva je bila",
                "fonts and colours do not fit in .md, the note stays as it was"
            )
        );
        return Some(name);
    }
    None
}

fn save(shell: &Shell, file: &str, doc: &mut Doc) -> bool {
    let ok = write_doc(shell, file, &doc.b[..doc.n]);
    if ok {
        doc.changed = false;
        crate::session::kept_done(shell, file);
    } else {
        println!("{} {}", tr("Nije sačuvano:", "Not saved:"), file);
    }
    ok
}
