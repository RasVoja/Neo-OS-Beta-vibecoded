//! The right-click menu inside a program's window (step 1412): one look
//! and one way of working for every Neo program, so Quill, NeoFilm,
//! Gramophone and the Room all show the same soft, rounded menu, with
//! only the entries that fit the place that was clicked.
//!
//! The program builds its entries each time (a word with a red dot gets
//! *Fix this word*, a selection gets *Cut* and *Copy*), opens the menu at
//! the click with [`place`], draws it with [`draw`] after its own
//! picture, and asks [`hit`] or [`step`] which entry the mouse or the
//! arrow keys are on. Entries that do not fit are shown greyed, never
//! hidden, so the menu keeps its shape and the hands learn it.
//!
//! Inspired by: the right mouse button menus of the Amiga Workbench
//! (Commodore, 1985), the context menu of Windows 95 (Microsoft, 1995),
//! and the rounded menus of the soft look (step 696).

use crate::Canvas;

/// One entry: its words (already in the user's language), the key that
/// does the same (shown at the right, may be empty), whether it can be
/// picked here, and whether a thin line follows it.
#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub label: &'a str,
    pub key: &'a str,
    pub on: bool,
    pub line: bool,
}

impl<'a> Entry<'a> {
    pub const fn new(label: &'a str, key: &'a str) -> Self {
        Entry { label, key, on: true, line: false }
    }
    /// Greyed when `on` is false.
    pub const fn when(mut self, on: bool) -> Self {
        self.on = on;
        self
    }
    /// A thin line under it, between groups.
    pub const fn then_line(mut self) -> Self {
        self.line = true;
        self
    }
}

/// The colours of the program's look.
#[derive(Clone, Copy)]
pub struct Colors {
    pub page: u32,
    pub ink: u32,
    pub muted: u32,
    pub accent: u32,
    pub line: u32,
}

/// One row's height, the space a line takes, the corner radius.
pub const ROW: i32 = 20;
const GAP: i32 = 7;
const RADIUS: i32 = 6;
const PAD: i32 = 10;

fn chars(s: &str) -> i32 {
    s.chars().count() as i32
}

/// The menu's width and height.
pub fn size(entries: &[Entry]) -> (i32, i32) {
    let label = entries.iter().map(|e| chars(e.label)).max().unwrap_or(0);
    let key = entries.iter().map(|e| chars(e.key)).max().unwrap_or(0);
    let w = PAD * 2 + 8 * label + if key > 0 { 24 + 8 * key } else { 0 };
    let h = 6 + entries.iter().map(|e| ROW + if e.line { GAP } else { 0 }).sum::<i32>();
    (w.max(120), h)
}

/// Where the menu goes for a click at `at` in a window `win` big: at the
/// pointer, moved in so all of it shows.
pub fn place(at: (i32, i32), entries: &[Entry], win: (i32, i32)) -> (i32, i32) {
    let (w, h) = size(entries);
    let x = if at.0 + w + 4 > win.0 { (at.0 - w).max(2) } else { at.0 };
    let y = if at.1 + h + 4 > win.1 { (win.1 - h - 4).max(2) } else { at.1 };
    (x, y)
}

/// The top of entry `k`, from the menu's top.
fn row_top(entries: &[Entry], k: usize) -> i32 {
    3 + entries[..k].iter().map(|e| ROW + if e.line { GAP } else { 0 }).sum::<i32>()
}

/// A filled rectangle with round corners.
fn rounded(c: &Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, col: u32) {
    c.rect(x + r, y, w - 2 * r, h, col);
    c.rect(x, y + r, r, h - 2 * r, col);
    c.rect(x + w - r, y + r, r, h - 2 * r, col);
    for (cx, cy) in [(x + r, y + r), (x + w - r - 1, y + r), (x + r, y + h - r - 1), (x + w - r - 1, y + h - r - 1)] {
        c.disc(cx, cy, r, col);
    }
}

/// Half as bright: the soft shadow under the menu, drawn over what is
/// there (E13 without the 3D driver).
fn darken(c: &Canvas, x: i32, y: i32, w: i32, h: i32) {
    for py in y..y + h {
        for px in x..x + w {
            let p = c.get(px, py);
            c.put(px, py, (p >> 1) & 0x7F7F7F);
        }
    }
}

/// Draws the menu at `at` (from [`place`]), `hover` lit.
pub fn draw(c: &Canvas, at: (i32, i32), entries: &[Entry], hover: Option<usize>, col: &Colors) {
    let (x, y) = at;
    let (w, h) = size(entries);
    darken(c, x + 4, y + h, w - 4, 3);
    darken(c, x + w, y + 4, 3, h - 1);
    rounded(c, x, y, w, h, RADIUS, col.line);
    rounded(c, x + 1, y + 1, w - 2, h - 2, RADIUS - 1, col.page);
    for (k, e) in entries.iter().enumerate() {
        let ry = y + row_top(entries, k);
        let lit = hover == Some(k) && e.on;
        if lit {
            rounded(c, x + 4, ry, w - 8, ROW, 4, col.accent);
        }
        let ink = if lit {
            col.page
        } else if e.on {
            col.ink
        } else {
            col.muted
        };
        c.label(x + PAD, ry + 2, e.label, ink);
        if !e.key.is_empty() {
            let kx = x + w - PAD - crate::label_width(e.key);
            c.label(kx, ry + 2, e.key, if lit { col.page } else { col.muted });
        }
        if e.line {
            c.rect(x + 8, ry + ROW + GAP / 2, w - 16, 1, col.line);
        }
    }
}

/// The menu's area, to draw again or to tell a click outside it.
pub fn area(at: (i32, i32), entries: &[Entry]) -> (i32, i32, i32, i32) {
    let (w, h) = size(entries);
    (at.0, at.1, w + 3, h + 3)
}

/// The entry under `p`, if it can be picked.
pub fn hit(at: (i32, i32), entries: &[Entry], p: (i32, i32)) -> Option<usize> {
    let (w, _) = size(entries);
    if p.0 < at.0 || p.0 >= at.0 + w {
        return None;
    }
    (0..entries.len()).find(|&k| {
        let ry = at.1 + row_top(entries, k);
        entries[k].on && (ry..ry + ROW).contains(&p.1)
    })
}

/// True when `p` is inside the menu (a click there that is on no entry
/// keeps it open).
pub fn inside(at: (i32, i32), entries: &[Entry], p: (i32, i32)) -> bool {
    let (w, h) = size(entries);
    (at.0..at.0 + w).contains(&p.0) && (at.1..at.1 + h).contains(&p.1)
}

/// The next entry that can be picked, down or up, from `hover` (the
/// arrow keys); wraps round.
pub fn step(hover: Option<usize>, entries: &[Entry], down: bool) -> Option<usize> {
    let n = entries.len();
    if n == 0 || !entries.iter().any(|e| e.on) {
        return None;
    }
    let mut k = hover.unwrap_or(if down { n - 1 } else { 0 });
    for _ in 0..n {
        k = if down { (k + 1) % n } else { (k + n - 1) % n };
        if entries[k].on {
            return Some(k);
        }
    }
    hover
}
