//! Quill's side panel (step 1676): *Text*, *Paragraph*, *Page* and *Styles*
//! beside the page. What is changed there shows on the page at once.
//!
//! End user: *View › Panel*, then click. The page moves over to make room.
//! Power user: `QUILL PANEL ON|OFF|LEFT|RIGHT|PIN|SLIDE`, `ENVARC:quillside`,
//! F6 twice and the arrows, Tab for the next part.
//!
//! Everything ends in `quilldo::panel`, as the lists and forms do, so undo
//! and macros know it too.
//!
//! Inspired by: the inspector of Apple Pages (2005), LibreOffice's Sidebar
//! (FLOSS, 2013).

use crate::quilldo::{self, Marked};
use crate::quilldress::{Panel, What, PALETTE};
use crate::quillpage::{Env, Page};
use crate::quillpaper::Set;
use crate::quillstyle::{NAMES, SETS};
use crate::quillwin::{h, w, Doc, LH};
use crate::shellbar::{face, mix, tint, Tint};
use crate::{quillkeys, quillwrite, tr, Txt};
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};
use neo_gfx::Event;
use neo_gfx::{label_width, Canvas};
use neo_page::rich::{Align, STYLES};
use neo_page::{What as Is, COLOR};
use neo_rt::println;

pub const WIDE: i32 = 240;
const PARTS: [(&str, &str); 4] = [("Tekst", "Text"), ("Pasus", "Paragraph"), ("Strana", "Page"), ("Stilovi", "Styles")];
const HEAD: i32 = 26;
const ROW: i32 = 25;

/// The part that is open.
static PART: AtomicU8 = AtomicU8::new(0);

fn has(word: &str) -> bool {
    crate::looks::now_text(b"quillside").split_whitespace().any(|w| w.eq_ignore_ascii_case(word))
}

pub fn on() -> bool {
    has("on") && !quillwrite::on()
}

/// For Prefs: 0 off, 1 right, 2 left; 4 when it lies over the page.
pub fn bits() -> u64 {
    let side = match (has("on"), has("left")) {
        (false, _) => 0,
        (_, false) => 1,
        _ => 2,
    };
    side | (has("slide") as u64) << 2
}

fn keep(on: bool, left: bool, slide: bool) {
    let mut t = Txt::new();
    t.push(if on { "on" } else { "off" });
    t.push(if left { " left" } else { " right" });
    t.push(if slide { " slide" } else { "" });
    crate::looks::keep("quillside", t.as_str());
}

pub fn toggle() {
    keep(!has("on"), has("left"), has("slide"));
}

/// The page's part of the window: where it begins and how wide it is.
pub fn room() -> (i32, i32) {
    let (x, wide) = if !on() || has("slide") {
        (0, w())
    } else if has("left") {
        (WIDE, w() - WIDE)
    } else {
        (0, w() - WIDE)
    };
    // The navigation (step 1679) stands at the other side.
    let (nav, right) = crate::quillnav::takes();
    (if right { x } else { x + nav }, wide - nav)
}

pub fn at_left() -> bool {
    on() && has("left")
}

type Rect = (i32, i32, i32, i32);

fn place() -> Rect {
    let y = crate::quilltabs::high();
    let x = if has("left") { 0 } else { w() - WIDE };
    (x, y, WIDE, h() - LH - 6 - crate::quillcodes::tall() - y)
}

pub fn over(x: i32, y: i32) -> bool {
    on() && neo_ui::shell::within(place(), x, y)
}

#[derive(Clone, Copy, PartialEq)]
enum Ctl {
    Part(u8),
    Close,
    /// An action of `quillkeys`.
    Act(&'static str),
    Size(bool),
    Colour(u8),
    Marker(u8),
    /// A number of the paragraph's or the page's form, less or more.
    Step(bool, u8, bool),
    /// A choice of a form: the field and its value.
    Pick(bool, u8, u8),
    Style(u8),
}

const MOST: usize = 72;

/// What stands on the panel now, in the order the keys walk it.
struct List {
    c: [(Rect, Ctl); MOST],
    n: usize,
}

impl List {
    fn add(&mut self, r: Rect, c: Ctl) {
        if self.n < MOST {
            self.c[self.n] = (r, c);
            self.n += 1;
        }
    }
    fn all(&self) -> &[(Rect, Ctl)] {
        &self.c[..self.n]
    }
    fn at(&self, x: i32, y: i32) -> Option<Ctl> {
        self.all().iter().find(|c| neo_ui::shell::within(c.0, x, y)).map(|c| c.1)
    }
}

/// The marker's colours: the palette's two light rows.
const LIGHT: usize = 24;

fn list() -> List {
    let (x0, y0, _, high) = place();
    let mut l = List { c: [((0, 0, 0, 0), Ctl::Close); MOST], n: 0 };
    let mut x = x0 + 4;
    for (k, p) in PARTS.iter().enumerate() {
        let wide = label_width(tr(p.0, p.1).as_str()) + 10;
        l.add((x, y0 + 2, wide, HEAD - 4), Ctl::Part(k as u8));
        x += wide;
    }
    l.add((x0 + WIDE - 20, y0 + 3, 18, 18), Ctl::Close);
    let (x, mut y) = (x0 + 10, y0 + HEAD + 6);
    let in_row = |l: &mut List, y: i32, acts: &[&'static str]| {
        for (k, a) in acts.iter().enumerate() {
            l.add((x + k as i32 * 31, y, 27, 22), Ctl::Act(a));
        }
    };
    let steps = |l: &mut List, y: &mut i32, page: bool, from: u8, to: u8| {
        for k in from..to {
            l.add((x0 + WIDE - 100, *y, 20, 20), Ctl::Step(page, k, false));
            l.add((x0 + WIDE - 28, *y, 20, 20), Ctl::Step(page, k, true));
            *y += ROW;
        }
    };
    match PART.load(Relaxed) {
        0 => {
            l.add((x, y, WIDE - 20, 22), Ctl::Act("font"));
            l.add((x0 + WIDE - 100, y + 26, 20, 20), Ctl::Size(false));
            l.add((x0 + WIDE - 28, y + 26, 20, 20), Ctl::Size(true));
            in_row(&mut l, y + 51, &["bold", "italics", "underline", "strike", "super", "sub", "plain"]);
            y += 92;
            for k in 0..PALETTE.len() as i32 {
                l.add((x + k % 8 * 27, y + k / 8 * 17, 25, 15), Ctl::Colour(k as u8));
            }
            y += 5 * 17 + 18;
            for k in 0..16 {
                l.add((x + k % 8 * 27, y + k / 8 * 17, 25, 15), Ctl::Marker(k as u8));
            }
            l.add((x0 + WIDE - 60, y - 18, 50, 16), Ctl::Marker(255));
        }
        1 => {
            in_row(&mut l, y, &["left", "centre", "right", "justify"]);
            l.add((x + 155, y, 27, 22), Ctl::Act("bullets"));
            l.add((x + 186, y, 27, 22), Ctl::Act("numbers"));
            y += 30;
            steps(&mut l, &mut y, false, 1, 7);
            l.add((x, y, WIDE - 20, 22), Ctl::Act("newpage"));
        }
        2 => {
            (0..3).for_each(|k| l.add((x + k * 73, y, 71, 22), Ctl::Pick(true, 0, k as u8)));
            y += ROW;
            (0..2).for_each(|k| l.add((x + k * 110, y, 108, 22), Ctl::Pick(true, 1, k as u8)));
            y += ROW + 2;
            steps(&mut l, &mut y, true, 2, 6);
            l.add((x, y + 2, WIDE - 20, 22), Ctl::Act("page"));
        }
        _ => {
            let n = NAMES.len() + SETS.len();
            let tall = ((y0 + high - y - 8) / (NAMES.len() as i32 + 3)).clamp(18, 26);
            for k in 0..n {
                let r = if k < NAMES.len() {
                    (x - 4, y + k as i32 * tall, WIDE - 12, tall)
                } else {
                    // The whole document's sets, two in a row.
                    let j = (k - NAMES.len()) as i32;
                    (x - 4 + j % 2 * 114, y + 6 + (NAMES.len() as i32 + j / 2) * tall, 114, tall)
                };
                l.add(r, Ctl::Style(k as u8));
            }
        }
    }
    l
}

pub enum Out {
    /// Not for the panel.
    No,
    Stay,
    Keys(&'static [u8]),
    /// As if this list or form had been closed with a choice.
    Do(Panel, Option<u32>),
}

/// The keys on the panel.
pub struct Side {
    at: Option<usize>,
    esc: u8,
}

impl Side {
    pub const NEW: Side = Side { at: None, esc: 0 };

    pub fn focus(&mut self, on: bool) {
        self.at = on.then_some(PART.load(Relaxed) as usize);
        self.esc = 0;
    }

    pub fn focused(&self) -> bool {
        self.at.is_some() && on()
    }

    /// Esc alone: back to the text.
    pub fn escape(&mut self) -> bool {
        core::mem::take(&mut self.esc) == 1 && self.at.take().is_some()
    }

    pub fn event(&mut self, e: &Event, page: &Page, doc: &Doc, env: Env, sel: Marked) -> Out {
        match *e {
            Event::Click { x, y, buttons } if over(x, y) => {
                self.at = None;
                match list().at(x, y).filter(|_| buttons & 2 == 0) {
                    Some(c) => self.press(c, page, doc, env, sel),
                    None => Out::Stay,
                }
            }
            Event::Click { .. } => {
                self.at = None;
                Out::No
            }
            Event::Key(b) if self.focused() => {
                let l = list();
                let at = self.at.unwrap_or(0).min(l.n - 1);
                match (core::mem::take(&mut self.esc), b) {
                    (0, 0x1B) => self.esc = 1,
                    (1, b'[') => self.esc = 2,
                    (1, b'O') => self.esc = 3,
                    (3, b'U') => self.at = None,
                    (2, b'C') => self.at = Some((at + 1) % l.n),
                    (2, b'D') => self.at = Some((at + l.n - 1) % l.n),
                    (2, k @ (b'A' | b'B')) => {
                        // The nearest one above or below.
                        let mid = |r: Rect| (r.0 + r.2 / 2, r.1 + r.3 / 2);
                        let (x, y) = mid(l.c[at].0);
                        let way = if k == b'A' { -1 } else { 1 };
                        let far = |r: Rect| {
                            let (a, b) = mid(r);
                            ((b - y) * way, (a - x).abs())
                        };
                        let near = (0..l.n).filter(|k| far(l.c[*k].0).0 > 6).min_by_key(|k| {
                            let (dy, dx) = far(l.c[*k].0);
                            dy * 8 + dx
                        });
                        self.at = near.or(Some(at));
                    }
                    (0, b'\t') => {
                        let next = (PART.load(Relaxed) + 1) % 4;
                        PART.store(next, Relaxed);
                        self.at = Some(next as usize);
                    }
                    (0, b'\r' | b'\n' | b' ') => return self.press(l.c[at].1, page, doc, env, sel),
                    _ => {}
                }
                Out::Stay
            }
            _ => Out::No,
        }
    }

    fn press(&mut self, c: Ctl, page: &Page, doc: &Doc, env: Env, sel: Marked) -> Out {
        let form = |on_page: bool| {
            let key = if on_page { b'l' } else { b'k' };
            quilldo::open(page, doc, env, key, sel)
        };
        let pick = |what: What, k: u32| Out::Do(Panel::new(what, 0), Some(k));
        let shade = |k: u8, from: usize| PALETTE.get(k as usize + from).copied().unwrap_or(neo_page::NONE);
        match c {
            Ctl::Part(k) => PART.store(k, Relaxed),
            Ctl::Close => {
                self.at = None;
                toggle();
            }
            Ctl::Act(a) => return Out::Keys(quillkeys::action(a)),
            Ctl::Size(more) => return Out::Keys(quillkeys::action(if more { "larger" } else { "smaller" })),
            Ctl::Colour(k) => return pick(What::Colour, shade(k, 0)),
            Ctl::Marker(255) => return pick(What::Marker, neo_page::NONE),
            Ctl::Marker(k) => return pick(What::Marker, shade(k, LIGHT)),
            Ctl::Style(k) => return pick(What::Styles, k as u32),
            Ctl::Step(on_page, k, more) => {
                if let Some(mut p) = form(on_page) {
                    p.sel = k as usize;
                    p.change(more);
                    return Out::Do(p, None);
                }
            }
            Ctl::Pick(on_page, k, v) => {
                if let Some(mut p) = form(on_page) {
                    p.field[k as usize].v = v as i32;
                    return Out::Do(p, None);
                }
            }
        }
        Out::Stay
    }

    pub fn draw(&self, c: &Canvas, page: &Page, doc: &Doc, s: &Set, env: Env) {
        let t = tint();
        let (x0, y0, wide, high) = place();
        c.set_clip((x0, y0, wide, high));
        c.rect(x0, y0, wide, high, t.room);
        c.rect(x0, y0, wide, HEAD - 2, t.row);
        c.rect(x0, y0 + HEAD - 2, wide, 1, t.line);
        c.rect(if has("left") { x0 + wide - 1 } else { x0 }, y0, 1, high, t.line);
        let l = list();
        let now = PART.load(Relaxed);
        let block = page.block(doc);
        let (font, half, look) = page.face_at(doc, s);
        let style = neo_page::style_of(s.t, s.kind, &block);
        let own = neo_page::attrs(s.t, s.kind, &block);
        let align = own.align.or(s.sheet.get(style).align).unwrap_or(Align::Left);
        let values = match now {
            1 => quilldo::open(page, doc, env, b'k', None),
            2 => quilldo::open(page, doc, env, b'l', None),
            _ => None,
        };
        let lit = |a: &str| match a {
            "bold" => page.lit(&look, 0) && !matches!(block.what, Is::Head(_)),
            "italics" => page.lit(&look, 1),
            "strike" => page.lit(&look, 2),
            "underline" => look.under,
            "super" => look.raise > 0,
            "sub" => look.raise < 0,
            "left" => align == Align::Left,
            "centre" => align == Align::Center,
            "right" => align == Align::Right,
            "justify" => align == Align::Justify,
            "bullets" => matches!(block.what, Is::Item { number: 0, tick: 0, .. }),
            "numbers" => matches!(block.what, Is::Item { number: 1.., .. }),
            _ => false,
        };
        if now == 0 {
            let (y, of) = (y0 + HEAD + 6, x0 + 10);
            c.label(of, y + 28, tr("Veličina", "Size").as_str(), t.ink);
            c.label(of, y + 75, tr("Boja slova", "Colour").as_str(), t.muted);
            c.label(of, y + 178, tr("Marker", "Marker").as_str(), t.muted);
            let mut n = Txt::new();
            neo_page::rich::hundredths(half as i32 * 50, &mut |s| n.push(s));
            middle(c, (x0 + WIDE - 80, y + 26, 52, 20), n.as_str(), t.ink);
        }
        for (k, (r, ctl)) in l.all().iter().enumerate() {
            let (x, y, w, h) = *r;
            match *ctl {
                Ctl::Part(p) => {
                    let names = PARTS[p as usize];
                    c.label(x + 5, y + 1, tr(names.0, names.1).as_str(), if p == now { t.accent } else { t.ink });
                    if p == now {
                        c.rect(x + 4, y + h - 2, w - 8, 2, t.accent);
                    }
                }
                Ctl::Close => {
                    c.line(x + 5, y + 5, x + 12, y + 12, 2, t.muted);
                    c.line(x + 12, y + 5, x + 5, y + 12, 2, t.muted);
                }
                Ctl::Act("font") => {
                    button(c, *r, &t, false);
                    c.label(x + 6, y + 3, font.as_str(), t.ink);
                    (0..4).for_each(|i| c.rect(x + w - 14 + i, y + 9 + i, 8 - 2 * i, 1, t.muted));
                }
                Ctl::Act(a @ ("newpage" | "page")) => {
                    button(c, *r, &t, a == "newpage" && own.page);
                    let words = if a == "page" {
                        tr("Zaglavlje i podnožje…", "Header and footer…")
                    } else {
                        tr("Počinje novu stranu", "Starts a new page")
                    };
                    middle(c, *r, words.as_str(), t.ink);
                }
                Ctl::Act(a) => {
                    button(c, *r, &t, lit(a));
                    face(c, a, (x + 4, y + 1), &t);
                }
                Ctl::Size(more) => sign(c, *r, &t, more),
                Ctl::Step(_, f, more) => {
                    sign(c, *r, &t, more);
                    if let Some(p) = values.as_ref().filter(|_| !more) {
                        let name = p.field[f as usize].name;
                        c.label(x0 + 10, y + 2, tr(name.0, name.1).as_str(), t.ink);
                        middle(c, (x + 20, y, 52, h), p.value(f as usize).as_str(), t.ink);
                    }
                }
                Ctl::Pick(_, f, v) => {
                    let Some(p) = values.as_ref() else { continue };
                    let mut q = p.field[f as usize];
                    button(c, *r, &t, q.v == v as i32);
                    q.v = v as i32;
                    middle(c, *r, q.word().as_str(), t.ink);
                }
                Ctl::Colour(p) => swatch(c, *r, &t, PALETTE[p as usize], look.color),
                Ctl::Marker(255) => middle(c, *r, tr("bez", "none").as_str(), t.accent),
                Ctl::Marker(p) => swatch(c, *r, &t, PALETTE[p as usize + LIGHT], look.mark),
                Ctl::Style(p) => {
                    let mut q = Panel::new(What::Styles, 0);
                    q.sel = usize::MAX;
                    if STYLES.get(p as usize) == Some(&style) {
                        c.rect(x, y, w, h, mix(t.accent, t.room, 4));
                    }
                    if p as usize == NAMES.len() {
                        c.rect(x0 + 8, y - 4, wide - 16, 1, t.line);
                    }
                    match SETS.get((p as usize).wrapping_sub(NAMES.len())) {
                        Some(set) => {
                            c.label(x + 10, y + (h - 16) / 2, tr(set.0, set.1).as_str(), t.ink);
                        }
                        None => q.row(c, s, p as usize, *r),
                    }
                }
            }
            if self.at == Some(k) {
                c.frame(x - 1, y - 1, w + 2, h + 2, t.accent);
            }
        }
        c.clear_clip();
    }
}

fn middle(c: &Canvas, (x, y, w, h): Rect, words: &str, ink: u32) {
    c.label(x + (w - label_width(words)) / 2, y + (h - 16) / 2, words, ink);
}

fn button(c: &Canvas, (x, y, w, h): Rect, t: &Tint, on: bool) {
    c.rect(x, y, w, h, if on { mix(t.accent, t.room, 4) } else { 0xFFFFFF });
    c.frame(x, y, w, h, if on { t.accent } else { t.line });
}

fn sign(c: &Canvas, r: Rect, t: &Tint, more: bool) {
    button(c, r, t, false);
    let (x, y) = (r.0 + r.2 / 2, r.1 + r.3 / 2);
    c.rect(x - 4, y - 1, 8, 2, t.ink);
    if more {
        c.rect(x - 1, y - 4, 2, 8, t.ink);
    }
}

fn swatch(c: &Canvas, (x, y, w, h): Rect, t: &Tint, v: u32, now: u32) {
    c.paint(x, y, w, h, v);
    c.frame(x, y, w, h, t.line);
    if now & COLOR != 0 && now & 0xFFFFFF == v {
        c.frame(x - 1, y - 1, w + 2, h + 2, t.accent);
        c.frame(x, y, w, h, t.accent);
    }
}

/// `QUILL PANEL ON|OFF|LEFT|RIGHT|PIN|SLIDE`.
pub fn dos(rest: &str) {
    for word in rest.split_whitespace() {
        let is = |l: &[&str]| l.iter().any(|x| word.eq_ignore_ascii_case(x));
        let (open, left, slide) = (has("on"), has("left"), has("slide"));
        if is(&["on", "da"]) {
            keep(true, left, slide);
        } else if is(&["off", "ne"]) {
            keep(false, left, slide);
        } else if is(&["left", "levo"]) {
            keep(true, true, slide);
        } else if is(&["right", "desno"]) {
            keep(true, false, slide);
        } else if is(&["pin", "pored"]) {
            keep(open, left, false);
        } else if is(&["slide", "preko"]) {
            keep(open, left, true);
        } else {
            println!("QUILL PANEL ON|OFF|LEFT|RIGHT|PIN|SLIDE");
            crate::scripts::set_rc(10);
            return;
        }
    }
    let side = match bits() & 3 {
        0 => tr("zatvoren", "closed"),
        1 => tr("desno", "at the right"),
        _ => tr("levo", "at the left"),
    };
    let how = if has("slide") { tr("preko strane", "over the page") } else { tr("pored strane", "beside the page") };
    println!("{} {}, {}", tr("Panel Pera:", "Quill's panel:"), side, how);
}
