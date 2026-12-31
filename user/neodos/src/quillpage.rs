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

use crate::quillwin::{Doc, ACCENT, BAR, H, INK, LH, MUTED, SELECT, TB, W};
use crate::tr;
use neo_gfx::{Canvas, Pen};
use neo_page::edit::Text;
use neo_page::{Block, Caret, Kind, Letter, Look, Mark, What};
use neo_rt::lang::Txt;
use neo_rt::println;

/// The height of the style strip, under the buttons.
pub const SB: i32 = 24;
/// The part of the window the sheet is seen in.
const TOP: i32 = TB + SB;
const SEEN: i32 = H - LH - 6 - TOP;
/// The sheet and the text on it.
const SHEET: (i32, i32) = (28, W - 56);
const X0: i32 = 52;
const WIDE: i32 = W - 104;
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
}

pub struct Page {
    /// Shown as printed; false: the marks.
    pub on: bool,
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
    field: [u8; 120],
    field_n: usize,
}

const MARKS: [Mark; 4] = [Mark::Bold, Mark::Italic, Mark::Code, Mark::Strike];

fn width(l: &Letter) -> i32 {
    if l.ch == neo_page::OBJECT {
        48
    } else {
        l.look.size.max(16) as i32 / 2
    }
}

fn view<'a>(doc: &'a Doc) -> &'a str {
    core::str::from_utf8(&doc.b[..doc.n]).unwrap_or("")
}

/// Runs an edit of the library on Quill's document.
fn edit<R>(doc: &mut Doc, kind: Kind, f: impl FnOnce(&mut Text) -> R) -> R {
    let mut t = Text { b: &mut *doc.b, n: doc.n, at: doc.at.min(doc.n), kind };
    let r = f(&mut t);
    (doc.n, doc.at) = (t.n, t.at);
    doc.changed = true;
    r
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

pub fn style_hit(x: i32) -> Option<&'static [u8]> {
    (0..STYLES.len())
        .find(|&k| {
            let (bx, bw) = style_at(k);
            x >= bx && x < bx + bw
        })
        .map(|k| STYLES[k].2)
}

impl Page {
    pub fn new(kind: Kind, on: bool) -> Page {
        Page {
            on,
            kind,
            top: 0,
            follow: true,
            want: None,
            pending: 0,
            strip: None,
            ask: None,
            field: [0; 120],
            field_n: 0,
        }
    }

    fn caret(&self, doc: &Doc) -> Caret {
        neo_page::caret(view(doc), self.kind, WIDE, &width, doc.at)
    }

    /// F5: the other view; the cursor keeps its place.
    pub fn switch(&mut self) {
        self.on = !self.on;
        self.moved();
    }

    /// The cursor moved by itself: what waited for the next letter goes.
    pub fn moved(&mut self) {
        self.want = None;
        self.pending = 0;
        self.follow = true;
    }

    /// The place under a click.
    pub fn hit(&self, doc: &Doc, x: i32, y: i32) -> usize {
        neo_page::hit(view(doc), self.kind, WIDE, &width, x - X0, y - TOP - MARGIN + self.top)
    }

    /// A click on a box of a to-do list ticks it. True when it was one.
    pub fn tick(&self, doc: &mut Doc, at: usize, x: i32) -> bool {
        let b = neo_page::block_at(view(doc), self.kind, at);
        let What::Item { depth, tick, .. } = b.what else { return false };
        let left = X0 + 24 + 24 * depth as i32;
        if tick == 0 || !(left - 22..left - 2).contains(&x) || b.inner.0 < 4 {
            return false;
        }
        doc.b[b.inner.0 - 3] = if tick == 1 { b'x' } else { b' ' };
        doc.changed = true;
        true
    }

    /// The wheel: `rows` up (positive) or down.
    pub fn wheel(&mut self, rows: i32) {
        self.top -= rows * 20;
        self.follow = false;
    }

    /// The arrows, Home and End (`A` to `F`, `H`), and Page Up and Down
    /// (`5`, `6`).
    pub fn arrow(&mut self, doc: &mut Doc, key: u8, ctrl: bool) {
        let (t, k) = (view(doc), self.kind);
        let c = self.caret(doc);
        let x = self.want.unwrap_or(c.x);
        let step = |at: usize, on: bool| if on { neo_page::right(t, k, at) } else { neo_page::left(t, k, at) };
        let at = match key {
            b'A' | b'B' => neo_page::up_down(t, k, WIDE, &width, doc.at, x, key == b'A'),
            b'5' | b'6' => {
                let far = if key == b'5' { 40 - SEEN } else { SEEN - 40 };
                self.top += far;
                neo_page::hit(t, k, WIDE, &width, x, c.y + far)
            }
            b'H' => neo_page::hit(t, k, WIDE, &width, -4000, c.y + 1),
            b'F' => neo_page::hit(t, k, WIDE, &width, 4000, c.y + 1),
            _ => {
                let on = key == b'C';
                let mut at = step(doc.at, on);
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
                at
            }
        };
        doc.at = at;
        self.moved();
        if matches!(key, b'A' | b'B' | b'5' | b'6') {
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
        edit(doc, self.kind, |t| t.letter(s, &on[..n]));
        self.moved();
    }

    pub fn enter(&mut self, doc: &mut Doc) {
        edit(doc, self.kind, |t| t.enter());
        self.moved();
    }

    pub fn backspace(&mut self, doc: &mut Doc) {
        edit(doc, self.kind, |t| t.backspace());
        self.moved();
    }

    pub fn delete(&mut self, doc: &mut Doc) {
        edit(doc, self.kind, |t| t.delete());
        self.moved();
    }

    pub fn delete_range(&mut self, doc: &mut Doc, s: usize, e: usize) {
        edit(doc, self.kind, |t| t.delete_range(s, e));
        self.moved();
    }

    /// Tab: the next cell or a deeper item, else four spaces.
    pub fn tab(&mut self, doc: &mut Doc, back: bool) {
        let done = edit(doc, self.kind, |t| t.tab(back));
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
        neo_page::block_at(view(doc), self.kind, doc.at)
    }

    /// The first and last place of the text, for *Select all*.
    pub fn all(&self, doc: &Doc) -> (usize, usize) {
        let (t, k) = (view(doc), self.kind);
        (neo_page::hit(t, k, WIDE, &width, -4000, -4000), neo_page::hit(t, k, WIDE, &width, 4000, 1 << 28))
    }

    /// Bold, italics, code or strike: on the marked letters, on the word
    /// at the cursor in the marks view, else for the next letter.
    pub fn mark(&mut self, doc: &mut Doc, m: Mark, sel: Option<(usize, usize)>) {
        if matches!(self.block(doc).what, What::Code) {
            return;
        }
        let word = if self.on { None } else { edit(doc, self.kind, |t| t.word()) };
        match sel.or(word) {
            Some((s, e)) => {
                edit(doc, self.kind, |t| t.toggle(m, s, e));
                self.moved();
            }
            None => {
                let i = MARKS.iter().position(|&x| x == m).unwrap_or(0);
                self.pending ^= 1 << i;
            }
        }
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
                edit(doc, self.kind, |t| t.table(3, 3));
                return self.moved();
            }
            b'o' => {
                edit(doc, self.kind, |t| t.rule());
                return self.moved();
            }
            _ => return,
        };
        let (s, e) = sel.unwrap_or((doc.at, doc.at));
        edit(doc, self.kind, |t| t.set_blocks(s, e, what));
        self.moved();
    }

    /// Asks for a link's address (the one there now is in the box) or a
    /// picture's file.
    pub fn ask(&mut self, doc: &Doc, what: Ask) {
        self.ask = Some(what);
        let now = if what == Ask::Link { neo_page::address(view(doc), self.kind, doc.at) } else { None };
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
                let word = edit(doc, self.kind, |t| t.word());
                let (s, e) = sel.or(word).unwrap_or((doc.at, doc.at));
                edit(doc, self.kind, |t| t.link(s, e, text));
            }
            Ask::Picture if !text.is_empty() => {
                let name = text.rsplit(['/', ':']).next().unwrap_or(text);
                let words = name.rsplit_once('.').map_or(name, |x| x.0);
                edit(doc, self.kind, |t| t.picture(text, words));
            }
            Ask::Picture => {}
        }
        self.moved();
    }

    /// The strip under the buttons; what is on at the cursor is lit.
    pub fn draw_strip(&self, c: &Canvas, doc: &Doc) {
        c.rect(0, TB, W, SB, BAR);
        c.rect(0, TOP - 1, W, 1, 0xC8C4BA);
        let what = self.block(doc).what;
        let look = neo_page::look_at(view(doc), self.kind, doc.at);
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
        let n = STYLES.len();
        if let Some(k) = self.strip {
            self.strip = Some(if on { (k + 1) % n } else { (k + n - 1) % n });
        }
    }

    pub fn strip_press(&self) -> &'static [u8] {
        self.strip.map_or(b"", |k| STYLES[k].2)
    }

    /// The sheet with the text. `folder` is the document's, for pictures.
    pub fn draw(&mut self, c: &Canvas, doc: &Doc, sel: Option<(usize, usize)>, shell: &crate::Shell, folder: &str) {
        let (text, kind) = (view(doc), self.kind);
        let (cur, tall) = neo_page::caret_and_height(text, kind, WIDE, &width, doc.at);
        if self.follow {
            // The cursor's row stays on the screen, a row from its edge.
            if cur.y + MARGIN - 8 < self.top {
                self.top = cur.y + MARGIN - 8;
            }
            if cur.y + cur.h + MARGIN + 8 > self.top + SEEN {
                self.top = cur.y + cur.h + MARGIN + 8 - SEEN;
            }
        }
        self.top = self.top.clamp(0, (tall + 2 * MARGIN - SEEN).max(0));
        c.set_clip((0, TOP, W, SEEN));
        c.rect(0, TOP, W, SEEN, DESK);
        let bottom = (TOP + tall + 2 * MARGIN - self.top).max(TOP + SEEN);
        c.rect(SHEET.0 + SHEET.1, TOP, 3, bottom - TOP, 0xB4B0A6);
        c.rect(SHEET.0, TOP, SHEET.1, bottom - TOP, PAPER);
        c.frame(SHEET.0, TOP - 1 - self.top, SHEET.1, bottom - TOP + self.top + 2, LINE);
        let y0 = TOP + MARGIN - self.top;
        neo_page::lay(text, kind, WIDE, &width, &mut |r| {
            let y = r.y + y0;
            let (ax, ay, aw, ah) = r.around;
            if ay + y0 + ah < TOP - 8 || ay + y0 > TOP + SEEN + 8 {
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
                    c.rect(X0, y - up, WIDE, r.h + up + down, GREY);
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
        neo_page::address(view(doc), self.kind, doc.at).filter(|_| self.on)
    }

    /// The box over the status line.
    pub fn draw_ask(&self, c: &Canvas) {
        let Some(what) = self.ask else { return };
        let y = H - LH - 6;
        c.rect(0, y, W, LH + 6, 0xFFF4C8);
        let head = match what {
            Ask::Link => tr("Adresa linka: ", "Link address: "),
            Ask::Picture => tr("Fajl slike: ", "Picture file: "),
        };
        let x = c.text(8, y + 3, head.as_str(), 1, INK);
        // The end of a long address is what is being typed.
        let t = self.asked();
        let skip = t.chars().count().saturating_sub(28);
        let from = t.char_indices().nth(skip).map_or(t.len(), |k| k.0);
        let x = c.text(x, y + 3, &t[from..], 1, INK);
        c.rect(x, y + 3, 2, LH, ACCENT);
        let hint = tr("Enter stavlja · Esc odustaje", "Enter puts in · Esc cancels");
        c.text(W - 40 - hint.as_str().chars().count() as i32 * 8, y + 3, hint.as_str(), 1, MUTED);
    }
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
    let tall = neo_page::lay(text, kind, WIDE, &width, &mut |_| rows += 1);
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
