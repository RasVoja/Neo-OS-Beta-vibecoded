//! A chart in a minute (step 1689): a small table, a picture that changes
//! while it is typed, and the chart is in the document. `CHART` /
//! `GRAFIKON` is the same window alone, and with `TO` no window at all.
//!
//! The chart is a PNG in `<name>.files/` beside the document that carries
//! its own numbers, so the page, PDF, Word and LibreOffice show it as any
//! picture, and two clicks on it open the table again.
//!
//! End user: Insert, *Chart*. Power user: `CHART costs.csv PIE TO
//! costs.svg`, and `CHART PIE "Rent",60,"Food",25` from Neo BASIC too.
//!
//! Inspired by: Psion Easel (Sinclair QL, 1984), the charts of Final
//! Calc and TurboCalc (Amiga, 1990s), Microsoft Graph (1991).

use crate::ctxrun::{row, Ctx, Row};
use crate::quillpics::Moment;
use crate::{quillfont, tr, Shell, Txt};
use core::fmt::Write;
use neo_chart::{png, Chart, Kind, Pen, Side, COLS, KINDS, ROWS};
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_page::sheet::Face;
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xF4F2EC;
const PAPER: u32 = 0xFFFFFF;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x5C5C5C;
const LINE: u32 = 0xC8C4BA;
/// The preview.
const VX: i32 = 8;
const VY: i32 = 70;
const VW: i32 = 300;
const VH: i32 = 188;
/// The table: left, top, the names' and the numbers' width, a row.
const TX: i32 = 318;
const TY: i32 = 70;
const NW: i32 = 114;
const CW: i32 = 50;
const RH: i32 = 20;
const SHOWN: usize = 14;
/// The picture in the file.
const PW: usize = 1200;
const PH: usize = 750;

/// The lesson beside the window (LEARN CHART).
pub const LESSON: [(&str, &str); 3] = [
    (
        "Ukucaj Stan, Enter, 300, Enter, pa Hrana 250 i Računi 120. Slika levo raste dok kucaš.",
        "Type Rent, Enter, 300, Enter, then Food 250 and Bills 120. The picture at the left grows as you type.",
    ),
    (
        "Klikni gore Pita, pa Trake i Linija. Brojevi ostaju isti, menja se samo crtež. U Naslov upiši Moj mesec.",
        "Click Pie on top, then Bars and Line. The numbers stay, only the drawing changes. In Title write My month.",
    ),
    (
        "Gotovo: izaberi gde se čuva. U Peru isto radi Umetanje, Grafikon, a dva klika na njega opet otvaraju ovu tabelu.",
        "Done: choose where it is kept. In Quill, Insert and Chart do the same, and two clicks on it open this table again.",
    ),
];

/// The table as it is typed: row 0 has the columns' names.
struct Sheet {
    cell: [[[u8; 40]; COLS + 1]; ROWS + 1],
    title: [u8; 80],
    kind: Kind,
}

static mut SHEET: Sheet = Sheet { cell: [[[0; 40]; COLS + 1]; ROWS + 1], title: [0; 80], kind: Kind::Column };

fn words(b: &[u8]) -> &str {
    let n = b.iter().position(|c| *c == 0).unwrap_or(b.len());
    core::str::from_utf8(&b[..n]).unwrap_or("")
}

/// A field set to `t`, as much as fits whole letters.
fn set(b: &mut [u8], t: &str) {
    b.fill(0);
    let mut n = t.len().min(b.len());
    while !t.is_char_boundary(n) {
        n -= 1;
    }
    b[..n].copy_from_slice(&t.as_bytes()[..n]);
}

impl Sheet {
    fn take(&mut self, t: &str) {
        let c = Chart::parse(t);
        self.kind = c.kind;
        set(&mut self.title, c.title);
        self.cell = [[[0; 40]; COLS + 1]; ROWS + 1];
        for (k, head) in c.heads.iter().enumerate() {
            set(&mut self.cell[0][k + 1], head);
        }
        for (row, r) in self.cell[1..].iter_mut().zip(c.list()) {
            set(&mut row[0], r.name);
            for (to, v) in row[1..].iter_mut().zip(r.v) {
                let mut t = Txt::new();
                if let Some(v) = v {
                    neo_chart::say(v, point(), false, &mut |x| t.push(x));
                }
                set(to, t.as_str());
            }
        }
    }

    fn used(&self, r: usize) -> bool {
        self.cell[r].iter().any(|c| c[0] != 0)
    }

    /// Columns of numbers with something in them, at least one.
    fn cols(&self) -> usize {
        (1..=COLS).rev().find(|c| self.cell.iter().any(|r| r[*c][0] != 0)).unwrap_or(1)
    }

    /// The chart as text, in `to`.
    fn write<'a>(&self, to: &'a mut [u8]) -> &'a str {
        let mut n = 0;
        let mut put = |t: &str| {
            if let Some(x) = to.get_mut(n..n + t.len()) {
                x.copy_from_slice(t.as_bytes());
                n += t.len();
            }
        };
        ["chart ", self.kind.word(), "\ntitle ", words(&self.title), "\n"].iter().for_each(|t| put(t));
        let cols = self.cols();
        for (r, row) in self.cell.iter().enumerate() {
            if r > 0 && !self.used(r) {
                continue;
            }
            for (k, c) in row[..=cols].iter().enumerate() {
                if k > 0 {
                    put(";");
                }
                if r > 0 || k > 0 {
                    put(words(c));
                }
            }
            put("\n");
        }
        core::str::from_utf8(&to[..n]).unwrap_or("")
    }
}

/// The decimal sign of the language.
fn point() -> char {
    if crate::dos_lang() >= 2 {
        ','
    } else {
        '.'
    }
}

fn colours() -> [u32; 10] {
    neo_chart::palette(crate::shellbar::tint().accent)
}

/// A chart drawn in memory.
struct Paper {
    m: Moment,
    w: i32,
    h: i32,
}

fn face(bold: bool) -> Face {
    let mut f = Face::default();
    f.bold = bold;
    // Without serifs: small numbers read better.
    f.font = quillfont::names().iter().position(|n| n.as_str() == "Noto Sans").unwrap_or(0) as u8;
    f
}

impl Paper {
    fn new(w: i32, h: i32) -> Option<Paper> {
        Some(Paper { m: Moment::new((w * h * 4) as usize)?, w, h })
    }
    fn px(&mut self) -> &mut [u32] {
        // Safe: whole pages of our own memory, w * h pixels at least.
        unsafe { core::slice::from_raw_parts_mut(self.m.as_mut_ptr() as *mut u32, (self.w * self.h) as usize) }
    }
}

impl Pen for Paper {
    fn area(&mut self, at: &[(i32, i32)], colour: u32) {
        let size = (self.w, self.h);
        neo_chart::fill::area(self.px(), size, at, colour);
    }
    fn text(&mut self, t: &str, (x, y): (i32, i32), side: Side, size: i32, bold: bool, colour: u32) {
        let f = face(bold);
        let x = match side {
            Side::Left => x,
            Side::Middle => x - quillfont::width(&f, t, size) / 2,
            Side::Right => x - quillfont::width(&f, t, size),
        };
        let (w, h) = (self.w, self.h);
        // Safe: the same pixels, for this one line of words.
        let c = unsafe { Canvas::new(self.px().as_mut_ptr(), w, h) };
        quillfont::text(&c, &f, x, y, t, size, colour);
    }
    fn wide(&self, t: &str, size: i32) -> i32 {
        quillfont::width(&face(false), t, size)
    }
}

/// Writes the chart `t` as `path`, SVG or PNG by its ending.
fn save(shell: &Shell, t: &str, path: &str) -> Option<()> {
    let c = Chart::parse(t);
    if !c.any() {
        return None;
    }
    if path.len() > 4 && path.as_bytes()[path.len() - 4..].eq_ignore_ascii_case(b".svg") {
        let mut m = Moment::new(128 << 10)?;
        let (mut n, mut whole) = (0, true);
        neo_chart::svg::write(
            &c,
            (960, 600),
            &colours(),
            point(),
            &|t, n| quillfont::width(&face(false), t, n),
            &mut |x| match m.get_mut(n..n + x.len()) {
                Some(to) => {
                    to.copy_from_slice(x.as_bytes());
                    n += x.len();
                }
                None => whole = false,
            },
        );
        return (whole && shell.put(path, &m[..n])).then_some(());
    }
    let mut p = Paper::new(PW as i32, PH as i32)?;
    neo_chart::draw(&c, (PW as i32, PH as i32), &colours(), point(), &mut p);
    let mut work = Moment::new(png::room(PW, PH))?;
    let mut out = Moment::new(2 << 20)?;
    let n = png::write(p.px(), (PW, PH), t, &mut work, &mut out)?;
    shell.put(path, &out[..n]).then_some(())
}

static MENU: [Row; 9] = [
    row("Pita", "Pie", ("Ctrl+G", "Ctrl+G"), b"\x07p"),
    row("Trake", "Bars", ("", ""), b"\x07t"),
    row("Stubovi", "Columns", ("", ""), b"\x07s"),
    row("Linija", "Line", ("", ""), b"\x07l").under(),
    row("Novi red ispod", "New row below", ("Ctrl+N", "Ctrl+N"), b"\x0e"),
    row("Obriši red", "Delete the row", ("Ctrl+D", "Ctrl+D"), b"\x04"),
    row("Nalepi tabelu", "Paste a table", ("Ctrl+V", "Ctrl+V"), b"\x16").under(),
    row("Gotovo", "Done", ("Ctrl+S", "Ctrl+S"), b"\x13"),
    row("Odustani", "Cancel", ("Esc", "Esc"), b"\x1b"),
];

/// Where the keys go: -2 the kinds, -1 the title, 0 and up the table's
/// rows, then the two buttons.
#[derive(Clone, Copy, PartialEq)]
struct At(i32, usize);

const BUTTONS: i32 = ROWS as i32 + 1;

fn kind_at(k: usize) -> (i32, i32, i32, i32) {
    (8 + k as i32 * 98, 8, 92, 24)
}

fn button_at(k: usize) -> (i32, i32, i32, i32) {
    (W - 276 + k as i32 * 120, H - 32, 112, 24)
}

fn cell_at(r: usize, c: usize, top: usize) -> (i32, i32, i32, i32) {
    let x = if c == 0 { TX } else { TX + NW + (c as i32 - 1) * CW };
    // The columns' names stay on top.
    let y = if r == 0 { TY } else { TY + (r - top) as i32 * RH };
    (x, y, if c == 0 { NW } else { CW }, RH)
}

fn within((x, y, w, h): (i32, i32, i32, i32), p: (i32, i32)) -> bool {
    (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1)
}

/// The words of a field, its end when they are longer.
fn field(c: &Canvas, r: (i32, i32, i32, i32), t: &str, on: bool, ink: u32, accent: u32) {
    let (x, y, w, h) = r;
    let wide = neo_gfx::label_width(t);
    c.set_clip((x + 2, y + 1, w - 4, h - 2));
    let end = c.label((x + 4).min(x + w - 6 - wide), y + 3, t, ink);
    if on {
        c.rect(end + 1, y + 3, 2, h - 6, accent);
    }
    c.clear_clip();
}

fn button(c: &Canvas, (x, y, w, h): (i32, i32, i32, i32), t: &str, lit: bool, on: bool, accent: u32) {
    c.rect(x, y, w, h, if lit { accent } else { PAPER });
    c.frame(x, y, w, h, if on { INK } else { LINE });
    if on {
        c.frame(x + 1, y + 1, w - 2, h - 2, INK);
    }
    let light = neo_look::contrast::luminance(accent) > 4_500;
    let ink = if lit && !light { PAPER } else { INK };
    c.label(x + (w - neo_gfx::label_width(t)) / 2, y + 4, t, ink);
}

fn paint(c: &Canvas, s: &Sheet, at: At, top: usize, view: &mut Option<Paper>, said: &Txt) {
    let accent = crate::shellbar::tint().accent;
    c.rect(0, 0, W, H, BACK);
    for (k, (kind, _, sr, en)) in KINDS.iter().enumerate() {
        button(c, kind_at(k), tr(sr, en).as_str(), *kind == s.kind, at.0 == -2 && *kind == s.kind, accent);
    }
    let t = tr("Naslov", "Title");
    c.label(8, 43, t.as_str(), MUTED);
    let r = (64, 40, W - 72, 22);
    c.rect(r.0, r.1, r.2, r.3, PAPER);
    c.frame(r.0, r.1, r.2, r.3, if at.0 == -1 { accent } else { LINE });
    field(c, r, words(&s.title), at.0 == -1, INK, accent);
    // The picture as it will be.
    if let Some(p) = view {
        let (w, h) = (p.w, p.h);
        for (k, v) in p.px().iter().enumerate() {
            c.put(VX + k as i32 % w, VY + k as i32 / w, *v);
        }
        c.frame(VX - 1, VY - 1, w + 2, h + 2, LINE);
    }
    let lines = [
        ("Enter: sledeće polje, Ctrl+S: gotovo.", "Enter: the next cell, Ctrl+S: done."),
        ("Ctrl+V lepi tabelu (CSV, Excel, Calc).", "Ctrl+V pastes a table (CSV, Excel, Calc)."),
        ("Pita uzima prvu kolonu brojeva.", "A pie takes the first column of numbers."),
    ];
    let n = if s.kind == Kind::Pie { 3 } else { 2 };
    for (k, l) in lines[..n].iter().enumerate() {
        c.label(VX, VY + VH + 10 + k as i32 * 20, tr(l.0, l.1).as_str(), MUTED);
    }
    c.label(VX, H - 28, neo_gfx::text_fit(said.as_str(), 1, W - 296), 0xB3261E);
    // The table.
    let wide = NW + COLS as i32 * CW;
    c.rect(TX, TY, wide, SHOWN as i32 * RH, PAPER);
    c.rect(TX, TY, wide, RH, 0xE4E8EE);
    for i in 0..SHOWN {
        let r = if i == 0 { 0 } else { top + i };
        for k in 0..=COLS {
            let b = cell_at(r, k, top);
            let here = at == At(r as i32, k);
            let t = words(&s.cell[r][k]);
            if r == 0 && !here && t.is_empty() {
                let mut h = tr(if k == 0 { "Ime" } else { "Broj" }, if k == 0 { "Name" } else { "No." });
                if k > 0 {
                    let _ = write!(h, " {k}");
                }
                field(c, b, h.as_str(), false, 0x8A8A8A, accent);
            } else {
                // Words where a number should be are red.
                let bad = r > 0 && k > 0 && !t.is_empty() && neo_chart::number(t).is_none();
                field(c, b, t, here, if bad { 0xB3261E } else { INK }, accent);
            }
            c.rect(b.0 + b.2 - 1, b.1, 1, RH, LINE);
            c.rect(b.0, b.1 + RH - 1, b.2, 1, LINE);
            if here {
                c.frame(b.0 - 1, b.1 - 1, b.2 + 1, RH + 1, accent);
            }
        }
    }
    c.frame(TX, TY, wide, SHOWN as i32 * RH, LINE);
    for k in 0..2 {
        let t = if k == 0 { tr("Odustani", "Cancel") } else { tr("Gotovo", "Done") };
        button(c, button_at(k), t.as_str(), k == 1, at == At(BUTTONS, k), accent);
    }
}

/// The next place for Enter: along the row, then the next one; after an
/// empty row the button.
fn on_from(s: &Sheet, at: At) -> At {
    match at.0 {
        -2 => At(-1, 0),
        -1 => At(1, 0),
        r if (0..BUTTONS).contains(&r) => {
            if r > 0 && at.1 == 0 && !s.used(r as usize) {
                At(BUTTONS, 1)
            } else if at.1 < s.cols() {
                At(r, at.1 + 1)
            } else {
                At(r + 1, usize::from(r + 1 == BUTTONS))
            }
        }
        _ => at,
    }
}

/// The table and the picture in `win`, until they are done: the chart's
/// text in `to`, or nothing when it was left.
fn edit<'a>(win: &Window, from: &str, to: &'a mut [u8]) -> Option<&'a str> {
    // Safe: Neo DOS has one window of this at a time, in one thread.
    let s = unsafe { &mut *core::ptr::addr_of_mut!(SHEET) };
    s.take(from);
    let mut view = Paper::new(VW, VH);
    let mut ctx = Ctx::with_help("chart", (W, H));
    let mut at = if s.used(1) { At(1, 1) } else { At(1, 0) };
    let (mut top, mut esc, mut parm) = (0usize, 0u8, 0u8);
    let (mut redraw, mut fresh, mut changed, mut leave) = (true, true, false, false);
    let mut said = Txt::new();
    loop {
        while let Some(ev) = ctx.next(win) {
            redraw = true;
            if ctx.table(&ev, (W, H), |_, _| (&MENU, !0)) {
                continue;
            }
            let mut done = false;
            match ev {
                Event::Quit => return None,
                Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                    let p = (x, y);
                    if let Some(k) = (0..KINDS.len()).find(|k| within(kind_at(*k), p)) {
                        s.kind = KINDS[k].0;
                        (fresh, changed) = (true, true);
                    } else if within((64, 40, W - 72, 22), p) {
                        at = At(-1, 0);
                    } else if let Some(k) = (0..2).find(|k| within(button_at(*k), p)) {
                        if k == 0 {
                            return None;
                        }
                        done = true;
                    } else {
                        for i in 0..SHOWN {
                            let r = if i == 0 { 0 } else { top + i };
                            if let Some(k) = (0..=COLS).find(|k| within(cell_at(r, *k, top), p)) {
                                at = At(r as i32, k);
                            }
                        }
                    }
                }
                Event::Wheel(n) | Event::WheelLines(n) => {
                    let to = top as i32 - n.signum() as i32 * 3;
                    top = to.clamp(0, (ROWS + 1 - SHOWN) as i32) as usize;
                }
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[' | b'O') if esc == 1 => (esc, parm) = (2, 0),
                Event::Key(k @ b'0'..=b'9') if esc == 2 => parm = k,
                Event::Key(k) if esc == 2 => {
                    esc = 0;
                    let last = BUTTONS;
                    let k0 = k;
                    match (k, parm) {
                        (b'A', _) => at = At((at.0 - 1).max(-2), if at.0 <= 0 || at.0 == last { 0 } else { at.1 }),
                        (b'B', _) => {
                            let r = (at.0 + 1).min(last);
                            at = At(
                                r,
                                if r == last {
                                    1
                                } else if at.0 < 0 {
                                    0
                                } else {
                                    at.1
                                },
                            );
                        }
                        (b'C' | b'D', _) if at.0 == -2 => {
                            let k = KINDS.iter().position(|x| x.0 == s.kind).unwrap_or(0);
                            s.kind = KINDS[(k + if k0 == b'C' { 1 } else { KINDS.len() - 1 }) % KINDS.len()].0;
                            (fresh, changed) = (true, true);
                        }
                        (b'C', _) if at.0 >= 0 => at.1 = (at.1 + 1).min(if at.0 == last { 1 } else { COLS }),
                        (b'D', _) => at.1 = at.1.saturating_sub(1),
                        (b'H', _) => at.1 = 0,
                        (b'Z', _) => {
                            at = match at {
                                At(-2, _) => at,
                                At(r, 0) if r <= 0 => At(r - 1, 0),
                                At(r, 0) => At(r - 1, if r == last { 0 } else { s.cols() }),
                                At(r, c) => At(r, c - 1),
                            }
                        }
                        (b'~', b'3') => {
                            clear(s, at);
                            (fresh, changed) = (true, true);
                        }
                        (b'~', b'5') if at.0 > 0 => at.0 = (at.0 - SHOWN as i32 + 1).max(1),
                        (b'~', b'6') if at.0 >= 0 => at.0 = (at.0 + SHOWN as i32 - 1).min(ROWS as i32),
                        _ => {}
                    }
                }
                // Ctrl+G, then the kind.
                Event::Key(0x07) => esc = 3,
                Event::Key(k) if esc == 3 => {
                    esc = 0;
                    let k = match k | 32 {
                        b'p' => 0,
                        b't' | b'b' => 1,
                        b's' | b'c' => 2,
                        b'l' => 3,
                        _ => continue,
                    };
                    s.kind = KINDS[k].0;
                    (fresh, changed) = (true, true);
                }
                Event::Key(b) => {
                    esc = 0;
                    (said, leave) = (Txt::new(), false);
                    match b {
                        b'\r' | b'\n' if at == At(BUTTONS, 0) => return None,
                        b'\r' | b'\n' if at == At(BUTTONS, 1) => done = true,
                        0x13 => done = true,
                        b'\r' | b'\n' | b'\t' => at = on_from(s, at),
                        0x0E | 0x04 if (1..BUTTONS).contains(&at.0) => {
                            let r = at.0 as usize;
                            if b == 0x04 {
                                s.cell.copy_within(r + 1.., r);
                                s.cell[ROWS] = [[0; 40]; COLS + 1];
                            } else if s.used(ROWS) || r == ROWS {
                                said = tr("Više od 24 reda ne staje.", "No room for more than 24 rows.");
                            } else {
                                s.cell.copy_within(r + 1..ROWS, r + 2);
                                s.cell[r + 1] = [[0; 40]; COLS + 1];
                                at = At(at.0 + 1, 0);
                            }
                            (fresh, changed) = (true, true);
                        }
                        0x16 => {
                            let t = crate::clip::get();
                            let one = at.0 == -1 || !t.contains(['\n', ';', '\t']);
                            if one {
                                let line = t.lines().next().unwrap_or("");
                                line.bytes().for_each(|b| typed(s, at, b));
                            } else {
                                let mut m = Moment::new(t.len() + 1024);
                                if let Some(m) = m.as_mut() {
                                    let n = plain(t, m);
                                    let (kind, title) = (s.kind, s.title);
                                    s.take(core::str::from_utf8(&m[..n]).unwrap_or(""));
                                    (s.kind, s.title) = (kind, title);
                                }
                            }
                            (fresh, changed) = (true, true);
                        }
                        b' ' if at.0 == -2 => {
                            let k = KINDS.iter().position(|x| x.0 == s.kind).unwrap_or(0);
                            s.kind = KINDS[(k + 1) % KINDS.len()].0;
                            (fresh, changed) = (true, true);
                        }
                        8 | 0x7F | 32..=0xFF => {
                            typed(s, at, b);
                            (fresh, changed) = (true, true);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            if (1..BUTTONS).contains(&at.0) && !matches!(ev, Event::Wheel(_) | Event::WheelLines(_)) {
                let r = at.0 as usize;
                top = top.min(r - 1).max((r + 1).saturating_sub(SHOWN));
            }
            if done {
                let mut b = [0u8; 8192];
                if Chart::parse(s.write(&mut b)).any() {
                    return Some(s.write(to));
                }
                said = tr("Upiši bar jedan broj pored imena.", "Type at least one number beside a name.");
                if s.kind == Kind::Pie {
                    said = tr("Za pitu treba bar jedan broj veći od nule.", "A pie needs a number above zero.");
                }
            }
        }
        redraw |= ctx.settle();
        if esc == 1 {
            esc = 0;
            if !changed || leave {
                return None;
            }
            leave = true;
            said = tr("Još jednom Esc: izlaz bez grafikona.", "Esc once more: leave without the chart.");
            redraw = true;
        }
        if core::mem::take(&mut fresh) {
            if let Some(p) = view.as_mut() {
                let mut b = [0u8; 8192];
                let c = Chart::parse(s.write(&mut b));
                neo_chart::draw(&c, (VW, VH), &colours(), point(), p);
            }
        }
        if core::mem::take(&mut redraw) {
            paint(&win.canvas, s, at, top, &mut view, &said);
            let accent = crate::shellbar::tint().accent;
            ctx.paint(win, &Colors { page: PAPER, ink: INK, muted: MUTED, accent, line: LINE });
            let _ = win.drawn();
        }
        neo_rt::sleep(3);
    }
}

fn clear(s: &mut Sheet, at: At) {
    match at.0 {
        -1 => s.title.fill(0),
        r if (0..BUTTONS).contains(&r) => s.cell[r as usize][at.1].fill(0),
        _ => {}
    }
}

/// One byte of a letter goes to the field's end, or the last letter goes.
fn typed(s: &mut Sheet, at: At, b: u8) {
    let f: &mut [u8] = match at.0 {
        -1 => &mut s.title,
        r if (0..BUTTONS).contains(&r) => &mut s.cell[r as usize][at.1],
        _ => return,
    };
    let mut n = f.iter().position(|c| *c == 0).unwrap_or(f.len());
    if b == 8 || b == 0x7F {
        while n > 0 {
            n -= 1;
            let c = core::mem::take(&mut f[n]);
            if c & 0xC0 != 0x80 {
                break;
            }
        }
        return;
    }
    // A letter goes in whole or not at all.
    let need = match b {
        0xF0.. => 4,
        0xE0.. => 3,
        0xC0.. => 2,
        _ => 1,
    };
    let half = b & 0xC0 == 0x80 && (n == 0 || f[n - 1] < 0x80);
    if b >= 32 && b != b';' && !half && n + need <= f.len() {
        f[n] = b;
    }
}

/// A Markdown table as `;` rows, other text as it is; how long it is.
fn plain(t: &str, to: &mut [u8]) -> usize {
    let mut n = 0;
    let mut put = |t: &str| {
        if let Some(x) = to.get_mut(n..n + t.len()) {
            x.copy_from_slice(t.as_bytes());
            n += t.len();
        }
    };
    for l in t.lines() {
        let Some(l) = l.trim().strip_prefix('|') else {
            put(l);
            put("\n");
            continue;
        };
        if l.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) {
            continue;
        }
        let l = l.trim_end().trim_end_matches('|');
        for (k, c) in l.split('|').enumerate() {
            if k > 0 {
                put(";");
            }
            c.trim().split(['*', '`', ';']).for_each(&mut put);
        }
        put("\n");
    }
    n
}

/// From Quill: a new chart, or the one in `old` (a picture's file) again.
/// The file and the title; nothing when it was left or `old` is no chart.
pub struct Made {
    pub file: Txt,
    pub title: Txt,
}

/// Whether this picture carries its numbers.
pub fn is_chart(shell: &Shell, path: &str) -> bool {
    crate::quillpics::file(shell, path).is_some_and(|(d, n)| png::text(&d[..n]).is_some())
}

/// `marked` is a table in the text to begin with. `Err`: why not, in words.
pub fn in_quill(
    shell: &Shell,
    win: &Window,
    document: &str,
    marked: &str,
    old: Option<&str>,
) -> Result<Option<Made>, &'static str> {
    let word = crate::quillwin::tr_static;
    let no_room = word("Nema memorije.", "No memory.");
    let folder = crate::quillcmd::folder(document);
    let mut first = Moment::new(marked.len() + 1024).ok_or(no_room)?;
    let mut n = plain(marked, &mut first);
    let mut file = Txt::new();
    if let Some(old) = old {
        file.push(old);
        let path = quillfont::beside(folder, old);
        let (d, len) = crate::quillpics::file(shell, path.as_str()).ok_or(no_room)?;
        let t = png::text(&d[..len]).ok_or(word("Ova slika nije Neo grafikon.", "This picture is not a Neo chart."))?;
        first = Moment::new(t.len()).ok_or(no_room)?;
        n = t.len();
        first[..n].copy_from_slice(t.as_bytes());
    }
    let mut out = Moment::new(8192).ok_or(no_room)?;
    let Some(t) = edit(win, core::str::from_utf8(&first[..n]).unwrap_or(""), &mut out) else { return Ok(None) };
    if old.is_none() {
        let dir = crate::office::pictures_dir(shell, document);
        for k in 1..1000 {
            file = Txt::new();
            let _ = write!(file, "{}/{}-{k}.png", dir.as_str(), word("grafikon", "chart"));
            let there = shell.open(quillfont::beside(folder, file.as_str()).as_str());
            match there {
                Some(h) => drop(neo_rt::close(h)),
                None => break,
            }
        }
    }
    save(shell, t, quillfont::beside(folder, file.as_str()).as_str())
        .ok_or(word("Grafikon nije snimljen (to mesto se ne piše).", "The chart was not saved (read-only place)."))?;
    // The picture kept from before is not this one any more.
    crate::quillpics::forget();
    let mut title = Txt::new();
    Chart::parse(t).title.split(['[', ']', '\\']).for_each(|x| title.push(x));
    Ok(Some(Made { file, title }))
}

fn picture_name(f: &str) -> bool {
    f.rsplit_once('.').is_some_and(|x| x.1.eq_ignore_ascii_case("png") || x.1.eq_ignore_ascii_case("svg"))
}

/// The next word, with the quotes taken off, and whether it had them.
pub fn word<'a>(rest: &mut &'a str) -> Option<(&'a str, bool)> {
    let t = rest.trim_start_matches([' ', ',']);
    if t.is_empty() {
        return None;
    }
    if let Some((w, after)) = t.strip_prefix('"').and_then(|q| q.split_once('"')) {
        *rest = after;
        return Some((w, true));
    }
    let n = t.find([' ', ',']).unwrap_or(t.len());
    *rest = &t[n..];
    Some((&t[..n], false))
}

/// CHART [<table.csv>|<chart.png>|<name>,<number>…] [PIE|BAR|COLUMN|LINE]
/// [TITLE "…"] [TO <file.svg|file.png>] (SR `GRAFIKON`, `NASLOV`, `U`).
pub fn command(shell: &Shell, arg: &str) {
    let Some(mut made) = Moment::new(70 << 10) else { return };
    let mut n = 0;
    let (mut kind, mut title, mut to, mut from) = (None, "", "", "");
    let mut rest = arg;
    let mut name: Option<&str> = None;
    while let Some((w, quoted)) = word(&mut rest) {
        let is = |a: &str, b: &str| !quoted && (w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b));
        if is("title", "naslov") {
            title = word(&mut rest).map_or("", |x| x.0);
        } else if is("to", "u") {
            to = word(&mut rest).map_or("", |x| x.0);
        } else if let Some(k) = Kind::of(w).filter(|_| !quoted && name.is_none() && kind.is_none()) {
            kind = Some(k);
        } else if let Some(a) = name.filter(|_| neo_chart::number(w).is_some()) {
            name = None;
            for t in [a, ";", w, "\n"] {
                if let Some(x) = made.get_mut(n..n + t.len()) {
                    x.copy_from_slice(t.as_bytes());
                    n += t.len();
                }
            }
        } else if name.is_none() && from.is_empty() && n == 0 && w.contains('.') {
            from = w;
        } else if name.is_none() {
            name = Some(w);
        } else {
            return println!("CHART: {}: {}", w, tr("to nije broj.", "that is not a number."));
        }
    }
    if let Some(w) = name {
        return println!("CHART: {}: {}", w, tr("nema broja.", "has no number."));
    }
    let mut same = false;
    if !from.is_empty() {
        let Some((d, len)) = crate::quillpics::file_to(shell, from, 64 << 10) else {
            return crate::no_file(from);
        };
        let d = &d[..len];
        same = d.starts_with(b"\x89PNG");
        let t = if same { png::text(d) } else { core::str::from_utf8(d).ok() };
        let Some(t) = t else {
            return println!("CHART: {}: {}", from, tr("nema brojeva u njemu.", "has no numbers in it."));
        };
        n = plain(t, &mut made);
    }
    let text = core::str::from_utf8(&made[..n]).unwrap_or("");
    let mut c = Chart::parse(text);
    c.kind = kind.unwrap_or(c.kind);
    if !title.is_empty() {
        c.title = title;
    }
    let Some(mut whole) = Moment::new(8192) else { return };
    let mut len = 0;
    c.write(&mut |t| {
        if let Some(x) = whole.get_mut(len..len + t.len()) {
            x.copy_from_slice(t.as_bytes());
            len += t.len();
        }
    });
    let t = core::str::from_utf8(&whole[..len]).unwrap_or("");
    if !quillfont::ready(shell) {
        return println!("{}", tr("CHART: fontova nema na BOOT:.", "CHART: the fonts are not on BOOT:."));
    }
    if !to.is_empty() {
        if !c.any() {
            println!("{}", tr("CHART: nema nijednog broja za crtež.", "CHART: there is no number to draw."));
        } else if save(shell, t, to).is_some() {
            let (k, n) = (KINDS.iter().find(|k| k.0 == c.kind).unwrap_or(&KINDS[2]), c.n);
            println!("{}: {}, {}: {}.", to, tr(k.2, k.3).as_str(), tr("redova", "rows").as_str(), n);
        } else {
            println!("{}: {}", to, tr("nije snimljen.", "was not written."));
        }
        return quillfont::closed();
    }
    crate::drawer::close_window();
    let Ok(win) = Window::open(if crate::dos_lang() >= 2 { "Grafikon" } else { "Chart" }, W, H) else {
        quillfont::closed();
        return println!(
            "{}",
            tr("CHART: bez stola reci i TO <fajl.svg>.", "CHART: with no desk say TO <file.svg> too.")
        );
    };
    let mut out = Moment::new(8192);
    if let Some(t) = out.as_mut().and_then(|o| edit(&win, t, o)) {
        let file = if same {
            let mut f = Txt::new();
            f.push(from);
            Some(f)
        } else {
            let ask = crate::pickfile::Ask {
                title: ("Sačuvaj grafikon (.png ili .svg)", "Save the chart (.png or .svg)"),
                button: ("Sačuvaj", "Save"),
                kinds: picture_name,
                name: Some(crate::quillwin::tr_static("grafikon.png", "chart.png")),
            };
            crate::pickfile::choose(shell, &win, "DH0:Documents/", &ask, (0, 0))
        };
        if let Some(f) = file {
            let ok = save(shell, t, f.as_str()).is_some();
            println!(
                "{}: {}",
                f.as_str(),
                if ok { tr("snimljen.", "written.") } else { tr("nije snimljen.", "was not written.") }
            );
        }
    }
    let _ = win.close();
    quillfont::closed();
}
