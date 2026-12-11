//! Neo Kit gadgets (step 222): a list viewer with columns and tabs.
//!
//! The list viewer never holds the rows. A `Source` says how many rows
//! there are and fills in one cell when it is shown, so 100 000 rows cost
//! no more to draw than twenty. Sorting moves only row numbers, in an
//! `order` slice the program owns (4 bytes a row; no heap). A click on a
//! column's title sorts by it, a second click turns the order round;
//! typing letters finds the next row whose name starts with them.
//!
//! Tabs are a row of named cards over a page; a click picks one.
//!
//! Inspired by MUI's Listview and Register classes (Amiga, Stefan Stuntz,
//! 1993-1997), the BeOS BColumnListView (1998) and the Mac OS List Manager
//! (1984).

use crate::{Canvas, Rect};

/// One column: its title in Serbian and English, width in pixels, and
/// whether its cells keep to the right (numbers).
#[derive(Clone, Copy)]
pub struct Column {
    pub sr: &'static str,
    pub en: &'static str,
    pub width: i32,
    pub right: bool,
}

/// Where the rows come from.
pub trait Source {
    fn rows(&self) -> usize;
    fn columns(&self) -> &[Column];
    /// Writes row `row`'s text in column `col` into `out`; returns its length.
    fn cell(&self, row: usize, col: usize, out: &mut [u8]) -> usize;
    /// A number that sorts the column the way its text should sort.
    fn key(&self, row: usize, col: usize) -> u64;
}

/// The colours a list is drawn in (the look's palette).
#[derive(Clone, Copy)]
pub struct Look {
    pub page: u32,
    pub ink: u32,
    pub muted: u32,
    pub line: u32,
    pub accent: u32,
    pub header: u32,
    pub selected_ink: u32,
}

pub const ROW_H: i32 = 18;
pub const HEADER_H: i32 = 20;
pub const BAR_W: i32 = 14;
pub const TAB_H: i32 = 20;

/// Keys that move through the list.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nav {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

/// What a click hit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Header(usize),
    /// A row, as its place in the shown order.
    Row(usize),
    Up,
    Down,
    PageUp,
    PageDown,
}

/// A list viewer's state: the first row shown, the chosen row (both as
/// places in the shown order), the sort column and direction, and the
/// letters typed so far to find a row.
#[derive(Clone, Copy)]
pub struct ListView {
    pub top: usize,
    pub selected: Option<usize>,
    pub sort: Option<(usize, bool)>,
    find: [u8; 24],
    find_len: usize,
}

impl Default for ListView {
    fn default() -> Self {
        ListView::new()
    }
}

/// Puts the rows in their own order: 0, 1, 2 ...
pub fn reset_order(order: &mut [u32]) {
    for (i, o) in order.iter_mut().enumerate() {
        *o = i as u32;
    }
}

/// Sorts `order` by column `col` (`desc` turns it round); rows with the
/// same key keep their own order.
pub fn sort<S: Source + ?Sized>(src: &S, order: &mut [u32], col: usize, desc: bool) {
    order.sort_unstable_by(|&a, &b| {
        let (ka, kb) = (src.key(a as usize, col), src.key(b as usize, col));
        let by_key = if desc { kb.cmp(&ka) } else { ka.cmp(&kb) };
        by_key.then(a.cmp(&b))
    });
}

fn lower(b: u8) -> u8 {
    b.to_ascii_lowercase()
}

impl ListView {
    pub const fn new() -> ListView {
        ListView { top: 0, selected: None, sort: None, find: [0; 24], find_len: 0 }
    }

    /// How many rows fit in a list `h` pixels high.
    pub fn visible(h: i32) -> usize {
        ((h - HEADER_H) / ROW_H).max(1) as usize
    }

    fn clamp(&mut self, rows: usize, visible: usize) {
        self.top = self.top.min(rows.saturating_sub(visible));
        if let Some(s) = self.selected {
            self.selected = (rows > 0).then(|| s.min(rows - 1));
        }
    }

    /// Scrolls so that the chosen row shows.
    pub fn show_selected(&mut self, rows: usize, visible: usize) {
        if let Some(s) = self.selected {
            if s < self.top {
                self.top = s;
            } else if s >= self.top + visible {
                self.top = s + 1 - visible;
            }
        }
        self.clamp(rows, visible);
    }

    /// Scrolls by `lines` rows (positive goes down the list).
    pub fn scroll(&mut self, lines: i64, rows: usize, visible: usize) {
        self.top = (self.top as i64 + lines).max(0) as usize;
        self.clamp(rows, visible);
    }

    /// Moves the chosen row with a key.
    pub fn nav(&mut self, n: Nav, rows: usize, visible: usize) {
        if rows == 0 {
            return;
        }
        let last = rows - 1;
        let s = self.selected.unwrap_or(self.top);
        let page = visible.saturating_sub(1).max(1);
        self.selected = Some(match n {
            Nav::Up => s.saturating_sub(1),
            Nav::Down if self.selected.is_none() => s,
            Nav::Down => (s + 1).min(last),
            Nav::PageUp => s.saturating_sub(page),
            Nav::PageDown => (s + page).min(last),
            Nav::Home => 0,
            Nav::End => last,
        });
        self.find_len = 0;
        self.show_selected(rows, visible);
    }

    /// Sorts by column `col`: a new column sorts up, the same one again
    /// turns round. The chosen row stays chosen.
    pub fn sort_by<S: Source + ?Sized>(&mut self, src: &S, order: &mut [u32], col: usize, visible: usize) {
        let desc = matches!(self.sort, Some((c, false)) if c == col);
        let chosen = self.selected.map(|s| order[s]);
        sort(src, order, col, desc);
        self.sort = Some((col, desc));
        self.selected = chosen.and_then(|row| order.iter().position(|&r| r == row));
        self.top = 0;
        self.show_selected(order.len(), visible);
    }

    /// Forgets the letters typed (after a pause, or Esc).
    pub fn forget_find(&mut self) {
        self.find_len = 0;
    }

    /// The letters typed so far.
    pub fn finding(&self) -> &str {
        core::str::from_utf8(&self.find[..self.find_len]).unwrap_or("")
    }

    /// A letter typed: finds the next row (from the chosen one) whose text
    /// in column `col` starts with all the letters typed, and chooses it.
    pub fn type_letter<S: Source + ?Sized>(
        &mut self,
        src: &S,
        order: &[u32],
        col: usize,
        letter: u8,
        visible: usize,
    ) -> Option<usize> {
        if self.find_len < self.find.len() {
            self.find[self.find_len] = letter;
            self.find_len += 1;
        }
        let (buf, n) = (self.find, self.find_len);
        let found = find_from(src, order, col, &buf[..n], self.selected.unwrap_or(0))?;
        self.selected = Some(found);
        self.show_selected(order.len(), visible);
        Some(found)
    }

    /// What a click at `(px, py)` hits in a list drawn in `r`.
    pub fn hit<S: Source + ?Sized>(&self, src: &S, r: Rect, rows: usize, (px, py): (i32, i32)) -> Option<Hit> {
        let (x, y, w, h) = r;
        if px < x || py < y || px >= x + w || py >= y + h {
            return None;
        }
        let visible = ListView::visible(h);
        if px >= x + w - BAR_W {
            if py < y + HEADER_H + BAR_W {
                return Some(Hit::Up);
            }
            if py >= y + h - BAR_W {
                return Some(Hit::Down);
            }
            let (ty, th) = thumb(r, self.top, rows, visible);
            return Some(if py < ty {
                Hit::PageUp
            } else if py >= ty + th {
                Hit::PageDown
            } else {
                return None;
            });
        }
        if py < y + HEADER_H {
            let mut cx = x;
            for (k, c) in src.columns().iter().enumerate() {
                if px < cx + c.width {
                    return Some(Hit::Header(k));
                }
                cx += c.width;
            }
            return None;
        }
        let k = self.top + ((py - y - HEADER_H) / ROW_H) as usize;
        (k < rows).then_some(Hit::Row(k))
    }

    /// Does what a click did; returns true when the list must be drawn again.
    pub fn press<S: Source + ?Sized>(&mut self, src: &S, order: &mut [u32], hit: Hit, visible: usize) -> bool {
        let rows = order.len();
        match hit {
            Hit::Header(c) => self.sort_by(src, order, c, visible),
            Hit::Row(k) => {
                self.selected = Some(k);
                self.find_len = 0;
            }
            Hit::Up => self.scroll(-1, rows, visible),
            Hit::Down => self.scroll(1, rows, visible),
            Hit::PageUp => self.scroll(-(visible as i64 - 1).max(1), rows, visible),
            Hit::PageDown => self.scroll((visible as i64 - 1).max(1), rows, visible),
        }
        true
    }

    /// Draws the list in `r`: the column titles (the sort column with its
    /// arrow), the rows that show (the chosen one lit), and the scroll bar.
    pub fn draw<S: Source + ?Sized>(&self, c: &Canvas, r: Rect, src: &S, order: &[u32], look: &Look, en: bool) {
        let (x, y, w, h) = r;
        let rows = order.len().min(src.rows());
        let visible = ListView::visible(h);
        let was = c.clip();
        let inner = (x, y, w - BAR_W, h);
        c.rect(x, y, w, h, look.page);
        c.set_clip(inner);
        c.rect(x, y, w - BAR_W, HEADER_H, look.header);
        let mut cx = x;
        for (k, col) in src.columns().iter().enumerate() {
            let title = if en { col.en } else { col.sr };
            c.text(cx + 6, y + 2, title, 1, look.ink);
            if let Some((_, desc)) = self.sort.filter(|s| s.0 == k) {
                let ax = cx + col.width - 14;
                for i in 0..4 {
                    let (yy, half) = if desc { (y + 7 + i, 3 - i) } else { (y + 10 - i, 3 - i) };
                    c.rect(ax + 3 - half, yy, 2 * half + 1, 1, look.accent);
                }
            }
            cx += col.width;
            c.rect(cx - 1, y + 2, 1, HEADER_H - 4, look.line);
        }
        c.rect(x, y + HEADER_H - 1, w - BAR_W, 1, look.line);
        let mut buf = [0u8; 64];
        for v in 0..visible {
            let k = self.top + v;
            if k >= rows {
                break;
            }
            let ry = y + HEADER_H + v as i32 * ROW_H;
            let chosen = self.selected == Some(k);
            if chosen {
                c.rect(x, ry, w - BAR_W, ROW_H, look.accent);
            }
            let ink = if chosen { look.selected_ink } else { look.ink };
            let mut cx = x;
            for (col, column) in src.columns().iter().enumerate() {
                let n = src.cell(order[k] as usize, col, &mut buf).min(buf.len());
                let text = core::str::from_utf8(&buf[..n]).unwrap_or("?");
                let fit = ((column.width - 12) / 8).max(0) as usize;
                let text = text.char_indices().nth(fit).map_or(text, |(i, _)| &text[..i]);
                let tx = if column.right { cx + column.width - 6 - 8 * text.chars().count() as i32 } else { cx + 6 };
                c.set_clip((inner.0.max(cx), y, (column.width - 2).min(x + w - BAR_W - cx).max(0), h));
                c.text(tx, ry + 1, text, 1, if col == 0 && !chosen { look.muted } else { ink });
                c.set_clip(inner);
                cx += column.width;
            }
        }
        c.set_clip((was.0, was.1, was.2 - was.0, was.3 - was.1));
        // The scroll bar: arrows at both ends, the thumb as large as the
        // part of the list that shows (never under 12 pixels).
        let bx = x + w - BAR_W;
        c.rect(bx, y, BAR_W, h, look.header);
        c.rect(bx, y, 1, h, look.line);
        arrow(c, bx + 3, y + HEADER_H + 4, false, look.ink);
        arrow(c, bx + 3, y + h - BAR_W + 4, true, look.ink);
        let (ty, th) = thumb(r, self.top, rows, visible);
        c.rect(bx + 2, ty, BAR_W - 4, th, look.muted);
        c.frame(x, y, w, h, look.line);
    }
}

/// A small arrow up or down, 9 x 5 pixels.
fn arrow(c: &Canvas, x: i32, y: i32, down: bool, colour: u32) {
    for i in 0..5 {
        let (yy, half) = if down { (y + i, 4 - i) } else { (y + 4 - i, 4 - i) };
        c.rect(x + 4 - half, yy, 2 * half + 1, 1, colour);
    }
}

/// The scroll bar's thumb: top and height.
fn thumb((_, y, _, h): Rect, top: usize, rows: usize, visible: usize) -> (i32, i32) {
    let (t0, track) = (y + HEADER_H + BAR_W, (h - HEADER_H - 2 * BAR_W).max(1));
    if rows <= visible {
        return (t0, track);
    }
    let th = ((track as i64 * visible as i64 / rows as i64) as i32).clamp(12.min(track), track);
    let room = (track - th).max(0) as i64;
    let ty = t0 + (room * top as i64 / (rows - visible) as i64) as i32;
    (ty, th)
}

/// The next place in `order` at or after `from` (going round) whose text
/// in column `col` starts with `prefix` (letters of any case).
pub fn find_from<S: Source + ?Sized>(src: &S, order: &[u32], col: usize, prefix: &[u8], from: usize) -> Option<usize> {
    let rows = order.len();
    let mut buf = [0u8; 64];
    for i in 0..rows {
        let k = (from + i) % rows;
        let n = src.cell(order[k] as usize, col, &mut buf);
        if n >= prefix.len() && buf[..prefix.len()].iter().zip(prefix).all(|(a, b)| lower(*a) == lower(*b)) {
            return Some(k);
        }
    }
    None
}

/// Draws tabs from `(x, y)`: each one its label's width, the active one
/// joined to the page under it. Returns where they end.
pub fn tabs(c: &Canvas, x: i32, y: i32, labels: &[&str], active: usize, look: &Look) -> i32 {
    let mut tx = x;
    for (k, label) in labels.iter().enumerate() {
        let w = tab_w(label);
        let on = k == active;
        let top = if on { y } else { y + 3 };
        c.rect(tx, top, w, y + TAB_H - top, if on { look.page } else { look.header });
        c.frame(tx, top, w, y + TAB_H - top + 1, look.line);
        if on {
            c.rect(tx + 1, y + TAB_H, w - 2, 1, look.page);
            c.rect(tx, y, w, 2, look.accent);
        }
        c.text(tx + 10, top + 2, label, 1, if on { look.ink } else { look.muted });
        tx += w + 2;
    }
    tx
}

fn tab_w(label: &str) -> i32 {
    label.chars().count() as i32 * 8 + 20
}

/// The tab under `(px, py)`, for tabs drawn at `(x, y)`.
pub fn tab_at(x: i32, y: i32, labels: &[&str], (px, py): (i32, i32)) -> Option<usize> {
    if py < y || py >= y + TAB_H {
        return None;
    }
    let mut tx = x;
    for (k, label) in labels.iter().enumerate() {
        let w = tab_w(label);
        if (tx..tx + w).contains(&px) {
            return Some(k);
        }
        tx += w + 2;
    }
    None
}

/// The demonstration list: 100 000 made-up people (number, name, town,
/// size), each made from its number when it is shown, so it costs no
/// memory beyond the 400 KB of its order.
pub struct Demo;

pub const DEMO_ROWS: usize = 100_000;

/// Names and towns in their sort order, so the sort keys are the indexes.
const FIRST: [&str; 16] = [
    "Ana", "Bojan", "Dragana", "Đorđe", "Jelena", "Lazar", "Marija", "Milica", "Miloš", "Nikola", "Petar", "Sanja",
    "Stefan", "Tijana", "Vesna", "Vojin",
];
const LAST: [&str; 16] = [
    "Đukić",
    "Ilić",
    "Jovanović",
    "Kostić",
    "Lukić",
    "Marković",
    "Mitić",
    "Nikolić",
    "Pavlović",
    "Petrović",
    "Popović",
    "Simić",
    "Stanković",
    "Tasić",
    "Todorović",
    "Živković",
];
const TOWNS: [&str; 16] = [
    "Beograd",
    "Bor",
    "Čačak",
    "Kragujevac",
    "Kraljevo",
    "Leskovac",
    "Niš",
    "Novi Sad",
    "Pančevo",
    "Pirot",
    "Sombor",
    "Subotica",
    "Šabac",
    "Užice",
    "Valjevo",
    "Zrenjanin",
];
const DEMO_COLUMNS: [Column; 4] = [
    Column { sr: "Br.", en: "No.", width: 72, right: true },
    Column { sr: "Ime", en: "Name", width: 168, right: false },
    Column { sr: "Grad", en: "Town", width: 104, right: false },
    Column { sr: "KB", en: "KB", width: 72, right: true },
];

/// The made-up values of row `i` (a fixed mix of its number).
fn mix(i: usize) -> u64 {
    let mut h = (i as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

/// Writes `n` in decimal into `out`; returns the length.
pub fn decimal(mut n: u64, out: &mut [u8]) -> usize {
    let mut digits = [0u8; 20];
    let mut k = 0;
    loop {
        digits[k] = b'0' + (n % 10) as u8;
        k += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let k = k.min(out.len());
    for i in 0..k {
        out[i] = digits[k - 1 - i];
    }
    k
}

fn put(out: &mut [u8], at: usize, s: &str) -> usize {
    let n = s.len().min(out.len().saturating_sub(at));
    out[at..at + n].copy_from_slice(&s.as_bytes()[..n]);
    at + n
}

impl Demo {
    fn parts(row: usize) -> (usize, usize, usize, u64) {
        let h = mix(row);
        ((h & 15) as usize, (h >> 4 & 15) as usize, (h >> 8 & 15) as usize, (h >> 16) % 100_000)
    }
}

impl Source for Demo {
    fn rows(&self) -> usize {
        DEMO_ROWS
    }

    fn columns(&self) -> &[Column] {
        &DEMO_COLUMNS
    }

    fn cell(&self, row: usize, col: usize, out: &mut [u8]) -> usize {
        let (f, l, t, kb) = Demo::parts(row);
        match col {
            0 => decimal(row as u64 + 1, out),
            1 => {
                let at = put(out, 0, FIRST[f]);
                let at = put(out, at, " ");
                put(out, at, LAST[l])
            }
            2 => put(out, 0, TOWNS[t]),
            _ => decimal(kb, out),
        }
    }

    fn key(&self, row: usize, col: usize) -> u64 {
        let (f, l, t, kb) = Demo::parts(row);
        match col {
            0 => row as u64,
            1 => (f * 16 + l) as u64,
            2 => t as u64,
            _ => kb,
        }
    }
}
