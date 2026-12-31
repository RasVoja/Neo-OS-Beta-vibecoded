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

use crate::quillpage::{Ask, Page};
use crate::{tr, Shell};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::{Canvas, Event, Window};
use neo_rt::println;

pub const W: i32 = 640;
pub const H: i32 = 400;
const CW: i32 = 8;
pub const LH: i32 = 16;
/// Letters on a line (a longer line wraps).
const COLS: usize = ((W - 16) / CW) as usize;
/// Lines of text in the window, above the status line.
fn shown() -> usize {
    ((H - y0() - 4 - LH - 6) / LH) as usize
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

/// Fits the buffer Neo DOS writes a file from in one go.
const MAX: usize = 46 * 1024;
static mut TEXT: [u8; MAX] = [0; MAX];

/// The document being written: its bytes, the cursor (a byte offset on a
/// letter's start) and whether it changed since it was saved.
pub struct Doc<'a> {
    pub b: &'a mut [u8],
    pub n: usize,
    pub at: usize,
    pub changed: bool,
}

impl Doc<'_> {
    pub fn text(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    /// Puts bytes in at the cursor.
    pub fn insert(&mut self, s: &[u8]) {
        if self.n + s.len() > self.b.len() {
            return;
        }
        self.b.copy_within(self.at..self.n, self.at + s.len());
        self.b[self.at..self.at + s.len()].copy_from_slice(s);
        self.n += s.len();
        self.at += s.len();
        self.changed = true;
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
        self.b.copy_within(e..self.n, s);
        self.n -= e - s;
        self.at = s;
        self.changed = true;
    }
    pub fn backspace(&mut self) {
        if self.at == 0 {
            return;
        }
        let p = self.prev();
        self.b.copy_within(self.at..self.n, p);
        self.n -= self.at - p;
        self.at = p;
        self.changed = true;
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

/// The selection from the anchor to the cursor, in order, if not empty.
fn range(anchor: Option<usize>, at: usize) -> Option<(usize, usize)> {
    let a = anchor?;
    (a != at).then(|| (a.min(at), a.max(at)))
}

/// A short word for the status line, in the system's language.
fn tr_static(sr: &'static str, en: &'static str) -> &'static str {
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

const STEPS: usize = 6;
static mut UNDO_BUF: [[u8; MAX]; STEPS] = [[0; MAX]; STEPS];

/// Undo and redo: whole copies of the document in a ring of six, so each
/// step back is exact (the documents in the window are small).
struct Undo {
    len: [usize; STEPS],
    at: [usize; STEPS],
    /// Copies kept, and how many of them are ahead of now (for redo).
    kept: usize,
    ahead: usize,
    head: usize,
}

impl Undo {
    fn new() -> Self {
        Undo { len: [0; STEPS], at: [0; STEPS], kept: 0, ahead: 0, head: 0 }
    }
    fn slot(i: usize) -> &'static mut [u8; MAX] {
        // Safe: one Quill window at a time uses the ring.
        unsafe { &mut (*core::ptr::addr_of_mut!(UNDO_BUF))[i] }
    }
    fn store(&mut self, i: usize, doc: &Doc) {
        Self::slot(i)[..doc.n].copy_from_slice(&doc.b[..doc.n]);
        self.len[i] = doc.n;
        self.at[i] = doc.at;
    }
    /// Keeps the document as it is before an edit.
    fn push(&mut self, doc: &Doc) {
        self.store(self.head, doc);
        self.head = (self.head + 1) % STEPS;
        self.kept = (self.kept + 1 - self.ahead).min(STEPS);
        self.ahead = 0;
    }
    fn back(&mut self, doc: &mut Doc) -> bool {
        if self.kept <= self.ahead {
            return false;
        }
        // The document and the copy before the last edit change places,
        // so the copy now holds what redo brings back.
        let prev = (self.head + STEPS - 1) % STEPS;
        self.swap(prev, doc);
        self.head = prev;
        self.ahead += 1;
        true
    }
    fn again(&mut self, doc: &mut Doc) -> bool {
        if self.ahead == 0 {
            return false;
        }
        self.swap(self.head, doc);
        self.head = (self.head + 1) % STEPS;
        self.ahead -= 1;
        true
    }
    /// The document and copy `i` change places.
    fn swap(&mut self, i: usize, doc: &mut Doc) {
        let (n, at) = (self.len[i], self.at[i]);
        let slot = Self::slot(i);
        let m = n.max(doc.n);
        for k in 0..m {
            core::mem::swap(&mut slot[k], &mut doc.b[k]);
        }
        self.len[i] = doc.n;
        self.at[i] = doc.at;
        doc.n = n;
        doc.at = at.min(n);
        doc.changed = true;
    }
}

/// What the window shows besides the text.
struct View<'a> {
    sel: Option<(usize, usize)>,
    find: Option<&'a str>,
    /// The *Replace with* text and whether typing goes there.
    repl: Option<(&'a str, bool)>,
    note: &'a str,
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
                while x < x0 + col * CW && x < W - 8 {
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

/// Step 1412: whether the word at the cursor has the red dots (F7 can fix it).
fn mistake_at_cursor(doc: &Doc) -> bool {
    let (s, e) = word_at_cursor(doc);
    s < e && crate::spell::wrong(&doc.text()[s..e]).is_some()
}

/// Step 1412: Quill's right-click menu, built for the place clicked: Cut
/// and Copy only with a selection, *Fix this word* only on a word with red
/// dots. Each entry does what its key does, so the menu also teaches the
/// keys; the second list is the keys each entry types.
fn menu(sel: bool, mistake: bool, page: &Page) -> ([Entry<'static>; 18], [&'static [u8]; 18]) {
    let t = tr_static;
    let styled = STRIP.load(Relaxed);
    (
        [
            Entry::new(t("Ispravi ovu reč", "Fix this word"), "F7").when(mistake).then_line(),
            Entry::new(t("Iseci", "Cut"), "Ctrl+X").when(sel),
            Entry::new(t("Kopiraj", "Copy"), "Ctrl+C").when(sel),
            Entry::new(t("Nalepi", "Paste"), "Ctrl+V"),
            Entry::new(t("Izaberi sve", "Select all"), "Ctrl+A").then_line(),
            Entry::new(t("Podebljano", "Bold"), "Ctrl+B"),
            Entry::new(t("Kurziv", "Italics"), "Ctrl+I").when(styled),
            Entry::new(t("Link", "Link"), "Ctrl+K"),
            Entry::new(t("Tabela", "Table"), "").when(styled),
            Entry::new(t("Znak…", "Symbol…"), "Ctrl+P"),
            Entry::new(t("Fusnota", "Footnote"), "Ctrl+N"),
            Entry::new(t("Sadržaj", "Contents"), "Ctrl+T").then_line(),
            Entry::new(t("Nađi…", "Find…"), "Ctrl+F"),
            Entry::new(t("Vrati", "Undo"), "Ctrl+U").then_line(),
            Entry::new(
                if page.on { t("Pokaži oznake", "Show the marks") } else { t("Kao odštampano", "As printed") },
                "F5",
            )
            .when(styled),
            // Step 1428: key sentences, dates, related texts beside it.
            Entry::new(t("Pomoć uz ovaj tekst…", "Help with this text…"), "F8").then_line(),
            Entry::new(t("Pomoć", "Help"), "F1"),
            // Step 762: Prefs › Language and keyboard (spelling, keys).
            Entry::new(t("Podešavanja ovog programa", "Settings of this program"), "Win+,"),
        ],
        [
            b"\x1bOV", b"\x18", b"\x03", b"\x16", b"\x01", b"\x02", b"\x1bOe", b"\x0b", b"\x1bOm", b"\x10", b"\x0e",
            b"\x14", b"\x06", b"\x15", b"\x1bOT", b"\x1bOW", b"\x1bOP", b"\0\x03",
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
    let (x, y, w) = (60, 60, W - 120);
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
    c.rect(0, 0, W, H, PAGE);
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
        // Each line takes one row or more (it wraps at COLS letters).
        let letters = line.chars().count();
        let rows = letters.div_ceil(COLS).max(1);
        if k == cursor_line {
            let r = row + cursor_col / COLS;
            if r >= top && r < top + shown() {
                cursor_xy = (8 + (cursor_col % COLS) as i32 * CW, y0() + (r - top) as i32 * LH);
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
                    let cut = body.char_indices().nth(COLS / 2).map_or(body.len(), |x| x.0);
                    c.text(x0, row_y - 4, &body[..cut], 1, colour);
                    c.rect(x0, row_y + LH - 2, (body[..cut].chars().count() as i32 * CW).min(W - 16), 1, colour);
                } else {
                    let mut x = x0;
                    md_inline(body, |part, strong| {
                        if x < W - 8 {
                            x = c.text(x, row_y, part, 1, if strong { ACCENT } else { colour });
                        }
                    });
                }
            } else {
                // As it is: wrapped at COLS letters.
                let mut y = row_y;
                let mut rest = line;
                let mut off = line_off;
                loop {
                    let cut = rest.char_indices().nth(COLS).map_or(rest.len(), |x| x.0);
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
fn draw_frame(c: &Canvas, doc: &Doc, name: &str, mode: &str, printed: Option<&str>, view: &View) {
    draw_buttons(c, doc.changed);
    // The status line; in the printed view the link's address in it.
    let y = H - LH - 6;
    c.rect(0, y, W, LH + 6, BAR);
    let changed = if doc.changed { tr("  (izmenjeno)", "  (changed)") } else { neo_rt::lang::Txt::new() };
    let mut s = neo_rt::lang::Txt::new();
    let _ = if let Some(to) = printed {
        core::fmt::Write::write_fmt(
            &mut s,
            format_args!(
                "{}  {}  {}  {} {}{}   {}",
                name,
                mode,
                tr("kao odštampano", "as printed").as_str(),
                tr("reči", "words").as_str(),
                doc.words(),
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
    let cut = line.char_indices().nth(COLS).map_or(line.len(), |x| x.0);
    c.text(8, y + 3, &line[..cut], 1, MUTED);
    if let Some(f) = view.find {
        // The find line over the status line.
        c.rect(0, y, W, LH + 6, 0xFFF4C8);
        let mut t = neo_rt::lang::Txt::new();
        t.push(tr("Traži: ", "Find: ").as_str());
        t.push(f);
        let mut x = c.text(8, y + 3, t.as_str(), 1, INK);
        let in_repl = view.repl.is_some_and(|r| r.1);
        if !in_repl {
            c.rect(x, y + 3, 2, LH, ACCENT);
        }
        if let Some((r, _)) = view.repl {
            let mut t = neo_rt::lang::Txt::new();
            t.push(tr("  Zameni sa: ", "  Replace with: ").as_str());
            t.push(r);
            x = c.text(x, y + 3, t.as_str(), 1, INK);
            if in_repl {
                c.rect(x, y + 3, 2, LH, ACCENT);
            }
        }
        let hint = if in_repl {
            tr("Enter zameni · Ctrl+A sve", "Enter replace · Ctrl+A all")
        } else {
            tr("Enter sledeće · Tab zameni", "Enter next · Tab replace")
        };
        c.text(W - 40 - hint.as_str().chars().count() as i32 * CW, y + 3, hint.as_str(), 1, MUTED);
    }
    if !view.note.is_empty() {
        let w = view.note.chars().count() as i32 * CW + 12;
        c.rect(W - w - 8, y - LH - 6, w, LH + 4, 0xFFF4C8);
        c.text(W - w - 2, y - LH - 4, view.note, 1, INK);
    }
}

/// F1 in Quill's window (step 733): the keys, in a box over the text; any
/// key closes it. The whole chapter is in the manual (step 734).
fn draw_help(c: &Canvas) {
    let lines: [(&str, &str); 18] = [
        ("Pero: pomoć (F1)", "Quill: help (F1)"),
        (
            "Piši kao na papiru; Enter je nov pasus. F5: oznake i nazad.",
            "Write as on paper; Enter starts a paragraph. F5: the marks and back.",
        ),
        (
            "Traka stilova: Tekst, H1-H3, B, I, S, liste, tabela; F6 i strelice.",
            "The style strip: Text, H1-H3, B, I, S, lists, table; F6 and the arrows.",
        ),
        (
            "Ctrl+S čuva; Esc čuva i zatvara; F3 otvori, F4 kao.",
            "Ctrl+S saves; Esc saves and closes; F3 open, F4 save as.",
        ),
        ("Shift+strelice označavaju; Ctrl+A sve; Ctrl+C, X, V.", "Shift+arrows select; Ctrl+A all; Ctrl+C, X, V."),
        ("Ctrl+U poništi, Ctrl+R vrati.", "Ctrl+U undoes, Ctrl+R redoes."),
        ("Ctrl+F traži, Ctrl+G sledeće; Tab: zameni sa.", "Ctrl+F finds, Ctrl+G the next; Tab: replace with."),
        (
            "Ctrl+strelice: po rečima; klik: kursor; desni klik: meni.",
            "Ctrl+arrows: by words; a click: the cursor; a right click: the menu.",
        ),
        ("Ctrl+E izvoz (PDF, EPUB, HTML); Ctrl+O naslovi.", "Ctrl+E export (PDF, EPUB, HTML); Ctrl+O headings."),
        ("Ctrl+B jako, Ctrl+I kurziv, Ctrl+K link.", "Ctrl+B bold, Ctrl+I italics, Ctrl+K link."),
        ("Crveno tačkasto: greška; F7 je ispravlja.", "Red dots: a mistake; F7 fixes it."),
        (
            "Ctrl+T sadržaj, Ctrl+N fusnota, Ctrl+P znakovi („ ” – …).",
            "Ctrl+T contents, Ctrl+N footnote, Ctrl+P symbols („ ” – …).",
        ),
        (
            "Markdown: # naslov, - stavka, **jako**, [tekst](adresa).",
            "Markdown: # heading, - item, **bold**, [text](address).",
        ),
        (
            "U tabeli Tab ide u sledeće polje, a iz poslednjeg pravi red.",
            "In a table Tab goes to the next cell, and from the last makes a row.",
        ),
        ("Ispod: QUILL EXPORT … HTML|EPUB|PDF u Neo DOS-u.", "Underneath: QUILL EXPORT … HTML|EPUB|PDF in Neo DOS."),
        (
            "Priručnik: F2 ili PRIRUCNIK PERO; lekcija: Pomoć › Lekcije.",
            "The manual: F2 or MANUAL QUILL; lesson: Help › Lessons.",
        ),
        (
            "F8: ključne rečenice, datumi i srodni tekstovi, bez modela.",
            "F8: key sentences, dates and related texts, without a model.",
        ),
        ("Bilo koji taster zatvara ovo.", "Any key closes this."),
    ];
    let (x, y, w, h) = (40, 40, W - 80, 24 + lines.len() as i32 * LH);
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
    let mut h = HeadList { list: [(0, ""); 16], n: 0 };
    let mut off = 0;
    for line in doc.text().split('\n') {
        if line.starts_with('#') && h.n < 16 {
            h.list[h.n] = (off, line);
            h.n += 1;
        }
        off += line.len() + 1;
    }
    h
}

struct HeadList<'a> {
    list: [(usize, &'a str); 16],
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
    let (x, y, w) = (80, 40, W - 160);
    let h = 32 + heads.len() as i32 * LH;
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
    for k in 0..heads.len() {
        let (_, t) = heads.list[k];
        let level = t.bytes().take_while(|&b| b == b'#').count();
        let yy = y + 24 + k as i32 * LH;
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
    c.rect(0, 0, W, TB, BAR);
    c.rect(0, TB - 1, W, 1, 0xC8C4BA);
    for (k, b) in BUTTONS.iter().enumerate() {
        let (x, w) = button_at(k);
        // Save is lit while there is something to save.
        let lit = k == 1 && changed;
        c.rect(x, 3, w, TB - 7, if lit { ACCENT } else { 0xF4F2EC });
        c.frame(x, 3, w, TB - 7, 0xB8B4AA);
        let word = tr(b.0, b.1);
        c.text(x + 6, 4, word.as_str(), 1, if lit { 0xFFFFFF } else { INK });
    }
}

/// Open and Save as (F3 and F4): the files of the document's folder to
/// pick from, or a name to type.
struct FilePick {
    names: [[u8; 48]; 16],
    lens: [usize; 16],
    n: usize,
    sel: usize,
    /// Save as: the name typed so far.
    saving: bool,
    field: [u8; 48],
    field_n: usize,
}

/// The folder part of `file`: up to and with its last `/` or `:`.
fn folder_of(file: &str) -> &str {
    match file.rfind(['/', ':']) {
        Some(i) => &file[..=i],
        None => "",
    }
}

impl FilePick {
    fn new(saving: bool) -> Self {
        FilePick { names: [[0; 48]; 16], lens: [0; 16], n: 0, sel: 0, saving, field: [0; 48], field_n: 0 }
    }

    /// The documents Quill writes: .md, .txt and .html, in the folder.
    fn fill(&mut self, shell: &Shell, folder: &str) {
        let folder = if folder.is_empty() { "DH0:" } else { folder };
        let mut found = |name: &str| {
            let low = |e: &str| name.len() > e.len() && name[name.len() - e.len()..].eq_ignore_ascii_case(e);
            if self.n < 16
                && name.len() <= 48
                && (low(".md") || low(".txt") || low(".html") || low(".docx") || low(".odt"))
            {
                self.names[self.n][..name.len()].copy_from_slice(name.as_bytes());
                self.lens[self.n] = name.len();
                self.n += 1;
            }
        };
        crate::bridges::each_file(shell, folder, &mut found);
    }

    fn name(&self, k: usize) -> &str {
        core::str::from_utf8(&self.names[k][..self.lens[k]]).unwrap_or("?")
    }

    fn draw(&self, c: &Canvas, folder: &str) {
        let rows = if self.saving { 2 } else { self.n.max(1) as i32 };
        let (x, y, w, h) = (100, 50, W - 200, (rows + 2) * LH + 24);
        c.rect(x + 4, y + 4, w, h, 0xC8C6C0);
        c.rect(x, y, w, h, 0xFFFFFF);
        c.frame(x, y, w, h, ACCENT);
        let mut head = neo_rt::lang::Txt::new();
        head.push(if self.saving {
            tr_static("Sačuvaj kao, u ", "Save as, in ")
        } else {
            tr_static("Otvori iz ", "Open from ")
        });
        head.push(if folder.is_empty() { "DH0:" } else { folder });
        c.text(x + 12, y + 8, head.as_str(), 1, ACCENT);
        if self.saving {
            let typed = core::str::from_utf8(&self.field[..self.field_n]).unwrap_or("");
            c.rect(x + 12, y + 8 + LH + 4, w - 24, LH + 4, 0xF4F2EC);
            let end = c.text(x + 16, y + 8 + LH + 6, typed, 1, INK);
            c.rect(end, y + 8 + LH + 6, 2, LH, ACCENT);
        } else if self.n == 0 {
            c.text(
                x + 12,
                y + 8 + LH + 4,
                tr("Ovde nema dokumenata (.md, .txt, .html).", "No documents here (.md, .txt, .html).").as_str(),
                1,
                MUTED,
            );
        } else {
            for k in 0..self.n {
                let ry = y + 8 + LH + 4 + k as i32 * LH;
                if k == self.sel {
                    c.rect(x + 8, ry, w - 16, LH, SELECT);
                }
                c.text(x + 12, ry, self.name(k), 1, INK);
            }
        }
        let hint = if self.saving {
            tr("Enter sačuvaj (bez tačke dobija .md) · Esc odustani", "Enter save (no dot gets .md) · Esc cancel")
        } else {
            tr(
                "Klik ili Enter otvara · strelice biraju · Esc odustani",
                "Click or Enter opens · arrows choose · Esc cancel",
            )
        };
        c.text(x + 12, y + h - LH - 6, hint.as_str(), 1, MUTED);
    }

    /// The row clicked at `y`, if it is one of the files.
    fn row_at(&self, y: i32) -> Option<usize> {
        let k = (y - (50 + 8 + LH + 4)).div_euclid(LH);
        (!self.saving && k >= 0 && (k as usize) < self.n).then_some(k as usize)
    }
}

/// Ctrl+E: which export.
fn draw_export(c: &Canvas) {
    let (x, y, w, h) = (120, 120, W - 240, 4 * LH + 24);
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
    c.text(x + 12, y + 10 + LH, tr("P  PDF za štampu (A4)", "P  PDF to print (A4)").as_str(), 1, INK);
    c.text(x + 12, y + 10 + 2 * LH, tr("E  EPUB e-knjiga", "E  EPUB e-book").as_str(), 1, INK);
    c.text(
        x + 12,
        y + 10 + 3 * LH,
        tr("H  HTML veb strana   ·   Esc odustani", "H  HTML web page   ·   Esc cancel").as_str(),
        1,
        INK,
    );
}

/// The row the cursor is on, counting wrapped rows, so the view can follow.
fn cursor_row(doc: &Doc) -> usize {
    let text = doc.text();
    let cl = doc.line_no() - 1;
    let rows: usize = text.split('\n').take(cl).map(|l| l.chars().count().div_ceil(COLS).max(1)).sum();
    rows + doc.column() / COLS
}

/// The byte under a click: `row` counts wrapped rows from the top of the
/// document, `col` letters from the left.
fn offset_at(doc: &Doc, row: usize, col: usize) -> usize {
    let mut r = 0usize;
    let mut off = 0usize;
    for line in doc.text().split('\n') {
        let letters = line.chars().count();
        let rows = letters.div_ceil(COLS).max(1);
        if row < r + rows {
            let k = ((row - r) * COLS + col).min(letters);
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
    let mut count = 0;
    let mut k = 0;
    while k + what.len() <= doc.n {
        if doc.b[k..k + what.len()].eq_ignore_ascii_case(what) {
            doc.delete(k, k + what.len());
            doc.at = k;
            doc.insert(with);
            k += with.len();
            count += 1;
        } else {
            k += 1;
        }
    }
    count
}

/// `QUILL OPEN <file>` (SR `PERO OTVORI`): the document in Quill's window.
pub fn open(shell: &mut Shell, file: &str, printed: Option<bool>) {
    crate::drawer::close_window();
    let Ok(win) = Window::open("Quill", W, H) else {
        println!("{}", tr("PERO OTVORI treba radni sto.", "QUILL OPEN needs the desk."));
        return;
    };
    // Open and Save as (round 56) go on in the same window with another file.
    let mut now = neo_rt::lang::Txt::new();
    now.push(file);
    loop {
        let this = now;
        match open_in(shell, &win, this.as_str(), printed) {
            Some(next) => now = next,
            None => break,
        }
    }
    let _ = win.close();
}

/// Quill's window on `file`; Some(other file) when Open or Save as moved
/// to another one (this one is saved first).
fn open_in(shell: &mut Shell, win: &Window, file: &str, printed: Option<bool>) -> Option<neo_rt::lang::Txt> {
    // Safe: Neo DOS runs one command at a time; only Quill's window uses it.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    // Step 766: a Word or LibreOffice document opens as Markdown.
    let office = crate::office::kind(file);
    let n = if office.is_some() {
        match crate::office::read_md(shell, file, &mut buf[..]) {
            Some(n) => n,
            // A new name, or a file Quill cannot read: start empty, but never
            // write over a file that is there and could not be read.
            None if shell.open(file).is_some() => return None,
            None => 0,
        }
    } else {
        shell.read_all(file, &mut buf[..]).unwrap_or(0)
    };
    // Step 1418: unsaved text kept beside the file comes back first.
    let keep = crate::session::keep_name(file);
    let (n, kept) = match shell.read_all(keep.as_str(), &mut buf[..]) {
        Some(k) if k > 0 => (k, true),
        // No kept copy: the buffer still holds the file.
        _ => (n, false),
    };
    let at = crate::session::cursor(shell, file).unwrap_or(0).min(n);
    let mut doc = Doc { b: &mut buf[..], n, at, changed: kept };
    crate::session::opened(shell, file, at);
    let lower_md = office.is_some() || (file.len() > 3 && file[file.len() - 3..].eq_ignore_ascii_case(".md"));
    let is_html = file.len() >= 5 && file[file.len() - 5..].eq_ignore_ascii_case(".html");
    let mode = if office == Some(neo_office::Kind::Docx) {
        "Markdown · DOCX"
    } else if office == Some(neo_office::Kind::Odt) {
        "Markdown · ODT"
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
    let mut page = Page::new(kind, styled && printed.unwrap_or_else(crate::menus::quill_printed));
    if page.on {
        page.draw(&win.canvas, &doc, None, shell, folder);
    } else {
        draw(&win.canvas, &doc, lower_md, top, &View { sel: None, find: None, repl: None, note: "" });
    }
    if styled {
        page.draw_strip(&win.canvas, &doc);
    }
    let first = View { sel: None, find: None, repl: None, note: "" };
    draw_frame(&win.canvas, &doc, name, mode, page.on.then_some(""), &first);
    let _ = win.drawn();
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
    let mut undo = Undo::new();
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
    // Round 46 (step 760): the symbol picker (Ctrl+P).
    let mut picking = false;
    // Step 1412: the right-click menu, shared with the other windows.
    let mut ctx = crate::ctxrun::Ctx::new();
    let mut note: &str = "";
    // Round 56: Open (F3) and Save as (F4), with the mouse or the keys.
    let mut pick: Option<FilePick> = None;
    let mut next: Option<neo_rt::lang::Txt> = None;
    'run: loop {
        let mut redraw = false;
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
        while let Some(e) = ctx.next(win) {
            if matches!(e, Event::Look) {
                redraw = true;
                continue;
            }
            if let Some(p) = pick.as_mut() {
                // The file box takes every key and click while it is open.
                let mut chosen: Option<neo_rt::lang::Txt> = None;
                match e {
                    Event::Quit => break 'run,
                    Event::Key(0x1B) if esc == 0 => esc = 1,
                    Event::Key(b'[') if esc == 1 => esc = 2,
                    Event::Key(k @ (b'A' | b'B')) if esc == 2 => {
                        if p.n > 0 {
                            p.sel = if k == b'A' { (p.sel + p.n - 1) % p.n } else { (p.sel + 1) % p.n };
                        }
                        esc = 0;
                    }
                    Event::Key(b'\r' | b'\n') => {
                        esc = 0;
                        let mut t = neo_rt::lang::Txt::new();
                        t.push(if folder.is_empty() { "DH0:" } else { folder });
                        if p.saving {
                            let typed = core::str::from_utf8(&p.field[..p.field_n]).unwrap_or("").trim();
                            if !typed.is_empty() {
                                t.push(typed);
                                if !typed.contains('.') {
                                    t.push(".md");
                                }
                                chosen = Some(t);
                            }
                        } else if p.n > 0 {
                            t.push(p.name(p.sel));
                            chosen = Some(t);
                        }
                    }
                    Event::Key(8 | 0x7F) if p.saving => {
                        while p.field_n > 0 {
                            p.field_n -= 1;
                            // A whole UTF-8 letter goes.
                            if p.field[p.field_n] & 0xC0 != 0x80 {
                                break;
                            }
                        }
                    }
                    Event::Key(b) if p.saving && esc == 0 && b >= 0x20 && b != b'/' && b != b':' => {
                        if p.field_n < p.field.len() {
                            p.field[p.field_n] = b;
                            p.field_n += 1;
                        }
                    }
                    Event::Click { y, .. } => {
                        if let Some(k) = p.row_at(y) {
                            let mut t = neo_rt::lang::Txt::new();
                            t.push(if folder.is_empty() { "DH0:" } else { folder });
                            t.push(p.name(k));
                            chosen = Some(t);
                        }
                    }
                    _ => esc = 0,
                }
                if let Some(t) = chosen {
                    let saving = p.saving;
                    pick = None;
                    if saving {
                        // Save as: the text goes to the new name, the old file stays as it was.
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
                    } else if t.as_str() != file {
                        next = Some(t);
                        break 'run;
                    }
                }
                redraw = true;
                continue;
            }
            if ctx.at.is_some() {
                let (entries, keys) = menu(range(anchor, doc.at).is_some(), mistake_at_cursor(&doc), &page);
                if ctx.take(&e, &entries, &keys) {
                    redraw = true;
                    continue;
                }
            }
            match e {
                Event::Quit => break 'run,
                Event::Key(b) => {
                    redraw = true;
                    typed_since = true;
                    page.follow = true;
                    if esc == 0 {
                        note = "";
                        count_note = neo_rt::lang::Txt::new();
                    }
                    let shift = neo_gfx::modifiers() & neo_keys::SHIFT != 0;
                    if exporting && esc == 0 {
                        exporting = false;
                        let kind = match b | 0x20 {
                            b'p' => Some("PDF"),
                            b'e' => Some("EPUB"),
                            b'h' => Some("HTML"),
                            _ => None,
                        };
                        if let Some(k) = kind {
                            if doc.changed {
                                save(shell, file, &mut doc);
                            }
                            let mut cmd = neo_rt::lang::Txt::new();
                            cmd.push("export ");
                            cmd.push(file);
                            cmd.push(" ");
                            cmd.push(k);
                            crate::quill::command(shell, cmd.as_str());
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
                            (0, b' ') => manual = Some(top + crate::manview::page(H)),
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
                            undo.push(&doc);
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
                                            undo.push(&doc);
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
                                undo.push(&doc);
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
                            undo.push(&doc);
                            let sel = range(anchor, doc.at);
                            page.answer(&mut doc, sel);
                            anchor = None;
                            last_kind = 0;
                        }
                        continue;
                    }
                    if page.strip.is_some() && esc == 0 && b != 0x1B {
                        // F6: Enter or Space presses the strip's button.
                        if matches!(b, b'\r' | b'\n' | b' ') {
                            ctx.feed(page.strip_press());
                        }
                        page.strip = None;
                        continue;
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
                        (3, b'P') => help = !help,
                        (3, b'Q') => manual = Some(0),
                        (3, b'R') | (3, b'S') => {
                            // F3 Open, F4 Save as (round 56).
                            let mut p = FilePick::new(b == b'S');
                            if b == b'R' {
                                p.fill(shell, folder);
                            } else {
                                let base = name.rsplit_once('.').map_or(name, |x| x.0);
                                let mut t = neo_rt::lang::Txt::new();
                                t.push(base);
                                t.push(tr_static("-kopija", "-copy"));
                                let n = t.as_str().len().min(48);
                                p.field[..n].copy_from_slice(&t.as_str().as_bytes()[..n]);
                                p.field_n = n;
                            }
                            pick = Some(p);
                            help = false;
                        }
                        (3, b'T') if styled => {
                            // F5: as printed, or the marks.
                            page.switch();
                            anchor = None;
                            last_kind = 0;
                            note = if page.on {
                                tr_static("Kao odštampano (F5: oznake).", "As printed (F5: marks).")
                            } else {
                                tr_static("Oznake (F5: kao odštampano).", "Marks (F5: as printed).")
                            };
                        }
                        (3, b'W') => {
                            if !crate::assist::beside(shell, file, &doc.b[..doc.n]) {
                                note = tr_static("Kartica nije otvorena.", "The card did not open.");
                            }
                        }
                        (3, b'U') if styled => page.strip = if page.strip.is_some() { None } else { Some(0) },
                        (3, b'n') if styled => page.ask(&doc, Ask::Picture),
                        (3, k @ b'a'..=b'o') if styled => {
                            // The style strip (step 1433), in both views.
                            undo.push(&doc);
                            let sel = range(anchor, doc.at);
                            page.style(&mut doc, k, sel);
                            anchor = None;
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
                                undo.push(&doc);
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
                                page.arrow(&mut doc, b'0' + esc - 10, false);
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
                        (2, k @ (b'A' | b'B' | b'C' | b'D' | b'H' | b'F')) => {
                            if shift {
                                anchor.get_or_insert(doc.at);
                            } else {
                                anchor = None;
                            }
                            let ctrl = neo_gfx::modifiers() & neo_keys::CTRL != 0;
                            match k {
                                _ if page.on => page.arrow(&mut doc, k, ctrl),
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
                            crate::clip::set(&doc.b[s0..e0]);
                            if b == 0x18 && e0 > s0 {
                                undo.push(&doc);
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
                            undo.push(&doc);
                            let text = crate::clip::get();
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
                            note = if undo.back(&mut doc) {
                                tr_static("Poništeno.", "Undone.")
                            } else {
                                tr_static("Nema više za poništavanje.", "Nothing more to undo.")
                            };
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, 0x12) => {
                            note = if undo.again(&mut doc) {
                                tr_static("Vraćeno.", "Redone.")
                            } else {
                                tr_static("Nema za vraćanje.", "Nothing to redo.")
                            };
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, 0x06) => {
                            finding = true;
                            note = "";
                        }
                        (_, 0x05) => exporting = true,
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
                            undo.push(&doc);
                            let sel = range(anchor, doc.at);
                            page.mark(&mut doc, neo_page::Mark::Bold, sel);
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, b'\t') if styled && neo_gfx::modifiers() & neo_keys::CTRL != 0 => {
                            // Ctrl+I comes as Tab with Ctrl held.
                            undo.push(&doc);
                            let sel = range(anchor, doc.at);
                            page.mark(&mut doc, neo_page::Mark::Italic, sel);
                            anchor = None;
                            last_kind = 0;
                        }
                        (_, 0x02 | 0x0B) => {
                            // Ctrl+B: **bold**; Ctrl+K: [link](address).
                            undo.push(&doc);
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
                                undo.push(&doc);
                                let mut toc = [0u8; 2048];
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
                            undo.push(&doc);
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
                                undo.push(&doc);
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
                        }
                        _ => {}
                    }
                    esc = 0;
                }
                Event::Click { x, y, .. } if y < TB => {
                    // A button on the strip types its keys (round 56).
                    if let Some(k) = button_hit(x) {
                        ctx.feed(BUTTONS[k].2);
                    }
                    help = false;
                    redraw = true;
                }
                Event::Click { x, y, .. } if styled && y < y0() - 4 => {
                    // The style strip (step 1433).
                    if let Some(keys) = crate::quillpage::style_hit(x) {
                        ctx.feed(keys);
                    }
                    page.ask = None;
                    help = false;
                    redraw = true;
                }
                Event::Click { x, y, buttons } if buttons & 2 != 0 => {
                    // Step 1412: a right click opens the menu there; the
                    // cursor goes to the word clicked, unless it is inside
                    // the selection (then Cut and Copy work on it).
                    if y < H - LH - 6 {
                        let row = top + ((y - y0()).max(0) / LH) as usize;
                        let col = ((x - 8).max(0) / CW) as usize;
                        let at = if page.on { page.hit(&doc, x, y) } else { offset_at(&doc, row, col) };
                        if !range(anchor, doc.at).is_some_and(|(s0, e0)| (s0..e0).contains(&at)) {
                            anchor = None;
                            doc.at = at;
                        }
                    }
                    let (entries, _) = menu(range(anchor, doc.at).is_some(), mistake_at_cursor(&doc), &page);
                    ctx.open((x, y), &entries, (W, H));
                    help = false;
                    picking = false;
                    redraw = true;
                }
                Event::Click { x, y, .. } if y < H - LH - 6 => {
                    // A click puts the cursor there; with Shift it marks up to it.
                    let row = top + ((y - y0()).max(0) / LH) as usize;
                    let col = ((x - 8).max(0) / CW) as usize;
                    let shift = neo_gfx::modifiers() & neo_keys::SHIFT != 0;
                    if shift {
                        anchor.get_or_insert(doc.at);
                    } else {
                        anchor = None;
                    }
                    doc.at = if page.on { page.hit(&doc, x, y) } else { offset_at(&doc, row, col) };
                    if page.on {
                        page.moved();
                        let at = doc.at;
                        if !shift && page.tick(&mut doc, at, x) {
                            typed_since = true;
                        }
                    }
                    last_kind = 0;
                    note = "";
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
        if ctx.settle() {
            redraw = true;
        }
        if esc == 1 && pick.is_some() {
            pick = None;
            esc = 0;
            redraw = true;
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
        if esc == 1 && (page.ask.is_some() || page.strip.is_some()) {
            page.ask = None;
            page.strip = None;
            esc = 0;
            redraw = true;
        }
        if esc == 1 {
            if finding {
                // Esc leaves the find line, not the window.
                finding = false;
                esc = 0;
                redraw = true;
            } else {
                break;
            }
        }
        if redraw {
            let r = cursor_row(&doc);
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
            if page.on {
                page.draw(&win.canvas, &doc, view.sel, shell, folder);
            } else {
                draw(&win.canvas, &doc, lower_md, top, &view);
            }
            if styled {
                page.draw_strip(&win.canvas, &doc);
            }
            let to = page.address(&doc).unwrap_or("");
            draw_frame(&win.canvas, &doc, name, mode, page.on.then_some(to), &view);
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
            if let Some(p) = pick.as_ref() {
                p.draw(&win.canvas, folder);
            }
            if ctx.at.is_some() {
                let (entries, _) = menu(range(anchor, doc.at).is_some(), mistake_at_cursor(&doc), &page);
                ctx.draw(win, &entries, &MENU_COLORS);
            }
            if let Some(top) = manual {
                let col = (BAR, PAGE, ACCENT, INK, MUTED);
                manual = Some(crate::manview::draw(&win.canvas, W, H, &crate::quillhelp::CHAPTER, top, col));
            }
            let _ = win.drawn();
        }
        if typed_since && doc.changed && neo_rt::clock() >= kept_at + 5 {
            crate::session::keep(shell, file, &doc.b[..doc.n]);
            crate::session::opened(shell, file, doc.at);
            kept_at = neo_rt::clock();
            typed_since = false;
        }
        neo_rt::sleep(1);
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
    println!("{} {} {}", tr("Pero je zatvoren;", "Quill is closed;"), doc.words(), tr("reči.", "words."));
    None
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
