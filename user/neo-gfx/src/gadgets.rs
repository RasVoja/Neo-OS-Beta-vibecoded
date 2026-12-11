//! Neo Kit gadgets, step 223: the ToolBar, the ProgressBar, the PieChart
//! and bar charts, for every Neo program (docs/LOOK-AND-KIT.md, K1 and K2).
//!
//! - **ToolBar**: a row of buttons, each a short label (an icon of step 225
//!   can stand before it), with a gap for a separator; a click gives the
//!   button's number, a pressed button is drawn sunk, a disabled one muted.
//! - **ProgressBar**: a share of a whole, or *unknown time* (a block that
//!   walks along), drawn in the look's accent with its percentage. The
//!   themed styles of step 436 build on it.
//! - **PieChart** and **bar chart**: values with colours, for the Meter,
//!   SysInfo, disk use and BENCH. The pie is filled by angle, a pixel at a
//!   time, with whole numbers only (no floating point in the kit).
//!
//! Inspired by: MUI's Toolbar and Gauge classes (Amiga, 1993 to 1997),
//! the Workbench 3.0 progress gauge (1992), the Amiga Pie chart of
//! DiskSalv and SysInfo (1990s), BeOS BStatusBar (1998).

use crate::kit::Look;
use crate::{Canvas, Rect};

/// One ToolBar button: its label (Serbian, English), or a separator when
/// both are empty.
#[derive(Clone, Copy)]
pub struct Tool {
    pub sr: &'static str,
    pub en: &'static str,
    pub enabled: bool,
}

pub const TOOL_H: i32 = 22;

fn tool_w(t: &Tool, en: bool) -> i32 {
    if t.sr.is_empty() && t.en.is_empty() {
        return 8;
    }
    let label = if en { t.en } else { t.sr };
    label.chars().count() as i32 * 8 + 16
}

/// Draws a ToolBar from `(x, y)`; `pressed` is sunk. Returns where it ends.
pub fn toolbar(c: &Canvas, x: i32, y: i32, tools: &[Tool], pressed: Option<usize>, look: &Look, en: bool) -> i32 {
    let mut tx = x;
    for (k, t) in tools.iter().enumerate() {
        let w = tool_w(t, en);
        if t.sr.is_empty() && t.en.is_empty() {
            c.rect(tx + 3, y + 3, 1, TOOL_H - 6, look.line);
            tx += w;
            continue;
        }
        let sunk = pressed == Some(k);
        c.rect(tx, y, w, TOOL_H, if sunk { look.line } else { look.header });
        // Raised: light top and left, dark bottom and right; sunk the other way.
        let (hi, lo) = if sunk { (look.muted, look.page) } else { (look.page, look.muted) };
        c.rect(tx, y, w, 1, hi);
        c.rect(tx, y, 1, TOOL_H, hi);
        c.rect(tx, y + TOOL_H - 1, w, 1, lo);
        c.rect(tx + w - 1, y, 1, TOOL_H, lo);
        let ink = if !t.enabled { look.line } else { look.ink };
        let label = if en { t.en } else { t.sr };
        c.text(tx + 8 + sunk as i32, y + 3 + sunk as i32, label, 1, ink);
        tx += w + 2;
    }
    tx
}

/// The ToolBar button under `(px, py)`, for a bar drawn at `(x, y)`;
/// separators and disabled buttons give nothing.
pub fn tool_at(x: i32, y: i32, tools: &[Tool], en: bool, (px, py): (i32, i32)) -> Option<usize> {
    if py < y || py >= y + TOOL_H {
        return None;
    }
    let mut tx = x;
    for (k, t) in tools.iter().enumerate() {
        let w = tool_w(t, en);
        let sep = t.sr.is_empty() && t.en.is_empty();
        if (tx..tx + w).contains(&px) {
            return (!sep && t.enabled).then_some(k);
        }
        tx += if sep { w } else { w + 2 };
    }
    None
}

/// How full a bar of `w` pixels is for `done` of `total` (0 to w).
pub fn filled(w: i32, done: u64, total: u64) -> i32 {
    if total == 0 || w <= 0 {
        return 0;
    }
    ((done.min(total) as u128 * w as u128) / total as u128) as i32
}

/// Draws a ProgressBar in `r`: `done` of `total`, with the percentage in
/// the middle. With `total` 0 the time is unknown and `phase` (any
/// counter, a tick a frame) walks a block along; with `reduced_motion`
/// the block stands still in the middle.
pub fn progress(c: &Canvas, (x, y, w, h): Rect, done: u64, total: u64, phase: u64, reduced_motion: bool, look: &Look) {
    c.rect(x, y, w, h, look.page);
    c.frame(x, y, w, h, look.line);
    let (ix, iy, iw, ih) = (x + 2, y + 2, w - 4, h - 4);
    if iw <= 0 || ih <= 0 {
        return;
    }
    if total == 0 {
        let bw = (iw / 4).max(8).min(iw);
        let span = (iw - bw).max(1) as u64;
        let at = if reduced_motion {
            (iw - bw) / 2
        } else {
            // There and back again.
            let p = phase % (2 * span);
            (if p < span { p } else { 2 * span - p }) as i32
        };
        c.rect(ix + at, iy, bw, ih, look.accent);
        return;
    }
    let f = filled(iw, done, total);
    c.rect(ix, iy, f, ih, look.accent);
    let pct = (done.min(total) * 100 / total) as u32;
    let mut buf = [0u8; 5];
    let n = crate::kit::decimal(pct as u64, &mut buf[..3]);
    buf[n] = b'%';
    let text = core::str::from_utf8(&buf[..n + 1]).unwrap_or("");
    let tw = text.len() as i32 * 8;
    let tx = x + (w - tw) / 2;
    let ty = y + (h - 16) / 2;
    if h >= 16 {
        // Ink on the empty part, the page's colour on the full part.
        c.set_clip((ix, iy, f, ih));
        c.text(tx, ty, text, 1, look.selected_ink);
        c.set_clip((ix + f, iy, iw - f, ih));
        c.text(tx, ty, text, 1, look.ink);
        c.clear_clip();
    }
}

/// One slice or bar: a value and its colour.
#[derive(Clone, Copy)]
pub struct Part {
    pub value: u64,
    pub colour: u32,
}

/// The angle of a point from the centre, in 1/65536 of a turn, clockwise
/// from twelve o'clock, with whole numbers (an octant and a ratio).
pub fn turn_of(dx: i32, dy: i32) -> u32 {
    if dx == 0 && dy == 0 {
        return 0;
    }
    // Screen y grows down; clockwise from up.
    let (x, y) = (dx as i64, -dy as i64);
    let (ax, ay) = (x.abs(), y.abs());
    // An approximation of atan(min/max)/(pi/4) in 0..8192 (an eighth),
    // within about a degree: t*(1 + 0.2732*(1 - t)) after Rajan et al.
    let (small, big) = if ax < ay { (ax, ay) } else { (ay, ax) };
    let t = (small << 16) / big; // 0..65536
    let a = (t * (65_536 + (17_903 * (65_536 - t) >> 16)) >> 16) >> 3; // 0..8192
    let a = a as u32;
    // From the octant to the whole turn, clockwise from up.
    let q = if ax < ay { a } else { 16_384 - a }; // angle from up toward the side, in the first quadrant
    match (x >= 0, y >= 0) {
        (true, true) => q,
        (true, false) => 32_768 - q,
        (false, false) => 32_768 + q,
        (false, true) => 65_536 - q,
    }
    .min(65_535)
}

/// Draws a PieChart: centre `(cx, cy)`, radius `r`, slices clockwise from
/// twelve o'clock in `parts`' order. Returns how many pixels each slice
/// got (up to 8 slices), for tests and for labels.
pub fn pie(c: &Canvas, cx: i32, cy: i32, r: i32, parts: &[Part], look: &Look) -> [u32; 8] {
    let mut counts = [0u32; 8];
    let total: u64 = parts.iter().map(|p| p.value).sum();
    if total == 0 || r <= 0 {
        c.ring(cx, cy, r.max(1), look.line);
        return counts;
    }
    // Each slice's end, in 1/65536 of a turn.
    let mut ends = [0u32; 8];
    let mut sum = 0u64;
    for (k, p) in parts.iter().take(8).enumerate() {
        sum += p.value;
        ends[k] = ((sum * 65_536) / total).min(65_536) as u32;
    }
    let n = parts.len().min(8);
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy > r * r {
                continue;
            }
            let a = turn_of(dx, dy);
            let k = ends[..n].iter().position(|&e| a < e).unwrap_or(n - 1);
            c.put(cx + dx, cy + dy, parts[k].colour);
            counts[k] += 1;
        }
    }
    c.ring(cx, cy, r, look.line);
    counts
}

/// Draws a bar chart in `r`: one bar a part, side by side, the tallest
/// filling the height, with a base line. Returns the tallest bar's height.
pub fn bars(c: &Canvas, (x, y, w, h): Rect, parts: &[Part], look: &Look) -> i32 {
    c.rect(x, y, w, h, look.page);
    c.rect(x, y + h - 1, w, 1, look.line);
    let n = parts.len() as i32;
    if n == 0 {
        return 0;
    }
    let max = parts.iter().map(|p| p.value).max().unwrap_or(0).max(1);
    let slot = w / n;
    let bw = (slot * 3 / 4).max(1);
    let mut tallest = 0;
    for (k, p) in parts.iter().enumerate() {
        let bh = ((p.value as u128 * (h - 2) as u128) / max as u128) as i32;
        let bx = x + k as i32 * slot + (slot - bw) / 2;
        c.rect(bx, y + h - 1 - bh, bw, bh, p.colour);
        tallest = tallest.max(bh);
    }
    tallest
}

/// The demo ToolBar of the Neo Kit page (Help › Neo Kit).
pub const DEMO_TOOLS: [Tool; 6] = [
    Tool { sr: "Novo", en: "New", enabled: true },
    Tool { sr: "Otvori", en: "Open", enabled: true },
    Tool { sr: "Sačuvaj", en: "Save", enabled: true },
    Tool { sr: "", en: "", enabled: true },
    Tool { sr: "Štampaj", en: "Print", enabled: false },
    Tool { sr: "Pomoć", en: "Help", enabled: true },
];
