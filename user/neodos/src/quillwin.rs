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

use crate::{tr, Shell};
use neo_gfx::{Canvas, Event, Window};
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const CW: i32 = 8;
const LH: i32 = 16;
/// Letters on a line (a longer line wraps).
const COLS: usize = ((W - 16) / CW) as usize;
/// Lines of text in the window, above the status line.
const SHOWN: usize = ((H - 8 - LH - 6) / LH) as usize;

const PAGE: u32 = 0xFBFAF6;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x7A7A7A;
const ACCENT: u32 = 0x2F6FD0;
const BAR: u32 = 0xE4E2DC;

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

fn draw(c: &Canvas, doc: &Doc, md: bool, top: usize, name: &str, mode: &str) {
    c.rect(0, 0, W, H, PAGE);
    let text = doc.text();
    let cursor_line = doc.line_no() - 1;
    let cursor_col = doc.column();
    let mut row = 0usize;
    let mut cursor_xy = (8, 4);
    for (k, line) in text.split('\n').enumerate() {
        // Each line takes one row or more (it wraps at COLS letters).
        let letters = line.chars().count();
        let rows = letters.div_ceil(COLS).max(1);
        if k == cursor_line {
            let r = row + cursor_col / COLS;
            if r >= top && r < top + SHOWN {
                cursor_xy = (8 + (cursor_col % COLS) as i32 * CW, 4 + (r - top) as i32 * LH);
            }
        }
        if row + rows > top && row < top + SHOWN {
            let y0 = 4 + row as i32 * LH - top as i32 * LH;
            if md && k != cursor_line {
                let (style, body) = md_line(line);
                let (colour, x0, scale) = match style {
                    1 => (ACCENT, 8, 2),
                    2 => (ACCENT, 8, 1),
                    3 => {
                        c.disc(12, y0 + 8, 2, INK);
                        (INK, 24, 1)
                    }
                    4 => {
                        c.rect(8, y0, 2, LH, MUTED);
                        (MUTED, 16, 1)
                    }
                    _ => (INK, 8, 1),
                };
                if scale == 2 {
                    // A heading: in the accent and underlined, so it stands out.
                    let cut = body.char_indices().nth(COLS / 2).map_or(body.len(), |x| x.0);
                    c.text(x0, y0 - 4, &body[..cut], 1, colour);
                    c.rect(x0, y0 + LH - 2, (body[..cut].chars().count() as i32 * CW).min(W - 16), 1, colour);
                } else {
                    let mut x = x0;
                    md_inline(body, |part, strong| {
                        if x < W - 8 {
                            x = c.text(x, y0, part, 1, if strong { ACCENT } else { colour });
                        }
                    });
                }
            } else {
                // As it is: wrapped at COLS letters.
                let mut y = y0;
                let mut rest = line;
                loop {
                    let cut = rest.char_indices().nth(COLS).map_or(rest.len(), |x| x.0);
                    if y >= 4 && y < 4 + SHOWN as i32 * LH {
                        c.text(8, y, &rest[..cut], 1, INK);
                    }
                    rest = &rest[cut..];
                    y += LH;
                    if rest.is_empty() {
                        break;
                    }
                }
            }
        }
        row += rows;
    }
    // The cursor: a thin bar before the letter.
    c.rect(cursor_xy.0, cursor_xy.1, 2, LH, ACCENT);
    // The status line.
    let y = H - LH - 6;
    c.rect(0, y, W, LH + 6, BAR);
    let changed = if doc.changed { tr("  (izmenjeno)", "  (changed)") } else { neo_rt::lang::Txt::new() };
    let mut s = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(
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
    );
    c.text(8, y + 3, s.as_str(), 1, MUTED);
}

/// F1 in Quill's window (step 733): the keys, in a box over the text; any
/// key closes it. The whole chapter is in the manual (step 734).
fn draw_help(c: &Canvas) {
    let lines: [(&str, &str); 9] = [
        ("Pero: pomoć (F1)", "Quill: help (F1)"),
        ("Piši; Enter je nov red, Tab četiri razmaka.", "Type; Enter starts a line, Tab is four spaces."),
        ("Strelice, Home, End: kursor.", "Arrows, Home, End: the cursor."),
        ("Ctrl+S čuva; Esc čuva i zatvara.", "Ctrl+S saves; Esc saves and closes."),
        (
            "Markdown: # naslov, - stavka, **jako**, [tekst](adresa).",
            "Markdown: # heading, - item, **bold**, [text](address).",
        ),
        ("Oznake se vide samo u redu sa kursorom.", "The marks show only on the cursor's line."),
        ("Ispod: QUILL EXPORT … HTML|EPUB|PDF u Neo DOS-u.", "Underneath: QUILL EXPORT … HTML|EPUB|PDF in Neo DOS."),
        ("Priručnik: PRIRUCNIK PERO; lekcija: UCI PERO.", "The manual: MANUAL QUILL; a lesson: LEARN QUILL."),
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

/// The row the cursor is on, counting wrapped rows, so the view can follow.
fn cursor_row(doc: &Doc) -> usize {
    let text = doc.text();
    let cl = doc.line_no() - 1;
    let rows: usize = text.split('\n').take(cl).map(|l| l.chars().count().div_ceil(COLS).max(1)).sum();
    rows + doc.column() / COLS
}

/// `QUILL OPEN <file>` (SR `PERO OTVORI`): the document in Quill's window.
pub fn open(shell: &mut Shell, file: &str) {
    // Safe: Neo DOS runs one command at a time; only Quill's window uses it.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let n = shell.read_all(file, &mut buf[..]).unwrap_or(0);
    let mut doc = Doc { b: &mut buf[..], n, at: 0, changed: false };
    let lower_md = file.len() > 3 && file[file.len() - 3..].eq_ignore_ascii_case(".md");
    let is_html = file.len() >= 5 && file[file.len() - 5..].eq_ignore_ascii_case(".html");
    let mode = if lower_md {
        "Markdown"
    } else if is_html {
        "HTML"
    } else if crate::dos_lang() >= 2 {
        "Tekst"
    } else {
        "Text"
    };
    crate::drawer::close_window();
    let Ok(win) = Window::open("Quill", W, H) else {
        println!("{}", tr("PERO OTVORI treba radni sto.", "QUILL OPEN needs the desk."));
        return;
    };
    let name = file.rsplit([':', '/']).next().unwrap_or(file);
    let mut top = 0usize;
    draw(&win.canvas, &doc, lower_md, top, name, mode);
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
    let mut esc = 0u8;
    let mut help = false;
    let mut utf = [0u8; 4];
    let mut have = 0usize;
    'run: loop {
        let mut redraw = false;
        while let Ok(Some(e)) = win.poll() {
            match e {
                Event::Quit => break 'run,
                Event::Key(b) => {
                    redraw = true;
                    match (esc, b) {
                        (1, b'[') => {
                            esc = 2;
                            continue;
                        }
                        (1, b'O') => {
                            esc = 3;
                            continue;
                        }
                        (3, b'P') => help = !help,
                        (3, _) => {}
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
                        (4 | 5, _) => {}
                        _ if help => help = false,
                        (2, b'A') => doc.vertical(true),
                        (2, b'B') => doc.vertical(false),
                        (2, b'C') => doc.right(),
                        (2, b'D') => doc.left(),
                        (2, b'H') => doc.home(),
                        (2, b'F') => doc.end(),
                        (2, _) => {}
                        (_, 0x1B) => {
                            esc = 1;
                            continue;
                        }
                        (1, _) => break 'run,
                        (_, 0x13) => {
                            if save(shell, file, &mut doc) {
                                println!("{} {}", tr("Sačuvano:", "Saved:"), file);
                            }
                        }
                        (_, 0x08 | 0x7F) => doc.backspace(),
                        (_, b'\r' | b'\n') => doc.insert(b"\n"),
                        (_, b'\t') => doc.insert(b"    "),
                        (_, c) if c >= 0x80 => {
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
                                doc.insert(&utf[..have]);
                                have = 0;
                            }
                        }
                        (_, c) if c >= 0x20 => doc.insert(&[c]),
                        _ => {}
                    }
                    esc = 0;
                }
                Event::Wheel(s) | Event::WheelLines(s) => {
                    top = if s > 0 { top.saturating_sub(s as usize) } else { top + (-s) as usize };
                    redraw = true;
                }
                _ => {}
            }
        }
        if esc == 1 {
            break;
        }
        if redraw {
            let r = cursor_row(&doc);
            if r < top {
                top = r;
            } else if r >= top + SHOWN {
                top = r + 1 - SHOWN;
            }
            draw(&win.canvas, &doc, lower_md, top, name, mode);
            if help {
                draw_help(&win.canvas);
            }
            let _ = win.drawn();
        }
        neo_rt::sleep(1);
    }
    let _ = win.close();
    if doc.changed && save(shell, file, &mut doc) {
        println!("{} {}", tr("Sačuvano:", "Saved:"), file);
    }
    println!("{} {} {}", tr("Pero je zatvoren;", "Quill is closed;"), doc.words(), tr("reči.", "words."));
}

fn save(shell: &Shell, file: &str, doc: &mut Doc) -> bool {
    let ok = shell.put_quiet(file, &doc.b[..doc.n]);
    if ok {
        doc.changed = false;
    } else {
        println!("{} {}", tr("Nije sačuvano:", "Not saved:"), file);
    }
    ok
}
