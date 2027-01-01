//! Quill's page view (steps 1601 and 1602): the document on sheets of
//! real paper, with margins, page breaks, real fonts, headers and footers,
//! as it will be printed. Typing, clicking and selecting work right there.
//!
//! End user: what is on the screen is what comes out of the printer.
//! Power user: `QUILL OPEN <file> PAGE|DRAFT|MARKS`, `MENU SET QUILLVIEW`,
//! Ctrl with the wheel for the zoom, F5 for the next view.
//!
//! Inspired by: MacWrite (1984), Word for Windows' page layout (1989),
//! Final Writer (Amiga, 1993).

use crate::quillbig::{Big, Near};
use crate::quillfont::{self, Fonts};
use crate::quillside::room;
use crate::quillwin::{h, w, Doc, ACCENT, INK, LH, MUTED, SELECT};
use crate::{quillwrite, Shell};
use neo_gfx::{contrast, Canvas};
use neo_page::big::Laid;
use neo_page::rich::{self, Align, Border, Paper, Sheet, Style};
use neo_page::sheet::{self, Caret, Dressed, Face, Line, Total, GAP};
use neo_page::{Kind, What, COLOR};

/// The height of the ruler under the strip (step 1604).
pub const RULER: i32 = 15;
const PAPER: u32 = 0xFFFFFF;
const GREY: u32 = 0xEFEDE8;
const LINE: u32 = 0xB8B4AA;
/// Around the paper.
const ROOM: i32 = 14;
/// Between pages side by side.
const APART: i32 = 18;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    Percent(i32),
    /// The page as wide as the window.
    Width,
    Whole,
    /// Two pages beside each other.
    Pair,
}

pub const ZOOMS: [Zoom; 10] = [
    Zoom::Width,
    Zoom::Whole,
    Zoom::Pair,
    Zoom::Percent(50),
    Zoom::Percent(75),
    Zoom::Percent(100),
    Zoom::Percent(125),
    Zoom::Percent(150),
    Zoom::Percent(200),
    Zoom::Percent(300),
];

/// Where the window is over the pages.
pub struct Place {
    pub zoom: Zoom,
    pub ruler: bool,
    top: i32,
    /// `None`: the page (or its text) in the middle.
    left: Option<i32>,
    /// The scale of the last picture, in percent.
    pub z: i32,
    /// The same finer, in 1/100 of a percent (300 dots to the inch is
    /// 312.5 %).
    k: i64,
    /// Drawn for paper: no marks of the screen.
    ink: bool,
    pub page: i32,
    pub pages: i32,
    /// How many pages stand beside each other (step 1678).
    cols: i32,
}

/// Everything about the document the page needs.
pub struct Set<'a> {
    pub t: &'a str,
    pub kind: Kind,
    pub paper: Paper<'a>,
    pub sheet: Sheet<'a>,
    pub ty: Fonts<'a>,
    /// The window's document: only the parts that are asked for are laid
    /// out (step 1660).
    pub big: Option<&'a Big>,
}

impl<'a> Set<'a> {
    pub fn new(t: &'a str, kind: Kind, shell: &'a Shell, folder: &'a str) -> Set<'a> {
        Set {
            t,
            kind,
            paper: rich::paper(t),
            sheet: crate::quillstyle::sheet(t),
            ty: Fonts { shell, folder },
            big: None,
        }
    }

    /// The document in Quill's window.
    pub fn of(doc: &'a Doc, kind: Kind, shell: &'a Shell, folder: &'a str) -> Set<'a> {
        Set::over(doc.text(), doc.big, kind, shell, folder)
    }

    /// A text with its parts.
    pub fn over(t: &'a str, big: &'a Big, kind: Kind, shell: &'a Shell, folder: &'a str) -> Set<'a> {
        let mut s = Set::new(t, kind, shell, folder);
        // Another paper, margin or style: all of it again.
        let front = rich::front(s.t).0;
        let sum = front.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, c| (h ^ c as u64).wrapping_mul(0x100_0000_01B3));
        let sum = (sum ^ crate::quillstyle::usual() as u64).wrapping_mul(0x100_0000_01B3);
        let sum = (sum ^ quillfont::era() as u64).wrapping_mul(0x100_0000_01B3) | 1;
        if big.paged_for.replace(sum) != sum {
            big.paged.borrow_mut().reset(sheet::State::new(&s.paper), big.parts.borrow().count());
        }
        s.big = Some(big);
        s
    }

    fn with(&self) -> Dressed<'_, 'a> {
        Dressed { paper: &self.paper, sheet: &self.sheet, ty: &self.ty }
    }

    /// All of it, every row.
    pub fn lay(&self, f: &mut dyn FnMut(&Line)) -> Total {
        sheet::lay(self.t, self.kind, &self.paper, &self.sheet, &self.ty, f)
    }

    /// The rows around a place in the text or between two heights, with a
    /// part more on each side, and how many pages there are.
    pub fn near(&self, near: Near, f: &mut dyn FnMut(&Line)) -> Total {
        let Some(big) = self.big else { return self.lay(f) };
        let parts = big.parts.borrow();
        let mut laid = big.paged.borrow_mut();
        let mut one = |k: usize, st: &mut sheet::State| {
            sheet::lay_in(self.t, self.kind, parts.get(k), st, &self.with(), &mut |_| {});
            [0; 4]
        };
        let (from, to) = match near {
            Near::At(at) => {
                let k = parts.of(at);
                laid.go(k + 2, usize::MAX, &mut one);
                (k.saturating_sub(1), k + 2)
            }
            Near::Y(y0, y1) => {
                while !laid.all() && laid.at(laid.done()).place(&self.paper).0 <= y1 {
                    let k = laid.done() + 1;
                    laid.go(k, usize::MAX, &mut one);
                }
                let from = laid.last(&|s| s.place(&self.paper).1 <= y0);
                (from.saturating_sub(1), laid.last(&|s| s.place(&self.paper).0 <= y1) + 2)
            }
        };
        let total = Total { pages: self.known(&laid, big), rows: 0 };
        let mut st = laid.at(from);
        drop(laid);
        for k in from..to.min(parts.count()) {
            sheet::lay_in(self.t, self.kind, parts.get(k), &mut st, &self.with(), f);
        }
        total
    }

    /// Pages: counted, or as many as there were or must be by the part
    /// that is laid out.
    fn known(&self, laid: &Laid<sheet::State>, big: &Big) -> i32 {
        let sofar = laid.at(laid.done()).page + 1;
        if laid.all() {
            big.pages.set(sofar);
            return sofar;
        }
        let guess = sofar as i64 * laid.count() as i64 / laid.done().max(1) as i64;
        if big.pages.get() > 1 {
            big.pages.get().max(sofar)
        } else {
            guess as i32
        }
    }

    /// Goes on with the pages below while nobody types; true while there
    /// is more.
    pub fn go(&self, most: usize) -> bool {
        let Some(big) = self.big else { return false };
        let parts = big.parts.borrow();
        !big.paged.borrow_mut().go(usize::MAX, most, &mut |k, st| {
            sheet::lay_in(self.t, self.kind, parts.get(k), st, &self.with(), &mut |_| {});
            [0; 4]
        })
    }

    /// How many pages, counted to the end.
    pub fn pages(&self) -> i32 {
        self.go(usize::MAX);
        match self.big {
            Some(big) => self.known(&big.paged.borrow(), big),
            None => self.lay(&mut |_| {}).pages,
        }
    }

    pub fn block(&self, at: usize) -> neo_page::Block {
        self.big.map_or_else(|| neo_page::block_at(self.t, self.kind, at), |b| b.block(self.t, at))
    }

    pub fn caret(&self, at: usize) -> (Caret, Total) {
        sheet::caret(&|f| self.near(Near::At(at), f), at)
    }
    pub fn hit(&self, x: i32, y: i32) -> usize {
        sheet::hit(&|f| self.near(Near::Y(y, y), f), x, y)
    }
}

pub fn top(ruler: bool) -> i32 {
    if quillwrite::on() {
        return 0;
    }
    crate::quilltabs::high() + if ruler { RULER } else { 0 }
}

impl Place {
    pub const fn new() -> Place {
        Place {
            zoom: Zoom::Percent(100),
            ruler: true,
            top: 0,
            left: None,
            z: 100,
            k: 10_000,
            ink: false,
            page: 0,
            pages: 1,
            cols: 1,
        }
    }

    fn y0(&self) -> i32 {
        top(self.ruler)
    }

    fn seen(&self) -> i32 {
        h() - LH - 6 - self.y0() - crate::quillcodes::tall()
    }

    /// Twips to pixels at this zoom (96 dots to the inch at 100 %).
    pub fn px(&self, tw: i32) -> i32 {
        (tw as i64 * self.k / 150_000) as i32
    }

    pub fn tw(&self, px: i32) -> i32 {
        (px as i64 * 150_000 / self.k.max(1)) as i32
    }

    fn scale(&mut self, p: &Paper) {
        let wide = (room().1 - 2 * ROOM) as i64 * 1500 / p.w as i64;
        self.z = match self.zoom {
            Zoom::Percent(z) => z,
            Zoom::Width => wide as i32,
            Zoom::Pair => ((room().1 - 2 * ROOM - APART) as i64 * 1500 / (2 * p.w) as i64) as i32,
            Zoom::Whole => wide.min((self.seen() - 2 * ROOM) as i64 * 1500 / p.h as i64) as i32,
        }
        .clamp(20, 400);
        self.k = self.z as i64 * 100;
        let fit = (room().1 - 2 * ROOM + APART) / (self.px(p.w) + APART);
        self.cols = match self.zoom {
            _ if quillwrite::on() => 1,
            Zoom::Pair => 2,
            _ if crate::quillsheet::side() => fit,
            _ => 1,
        }
        .min(self.pages)
        .clamp(1, 4);
    }

    /// How far page `k` stands from where it would in one long row down.
    fn aside(&self, p: &Paper, k: i32) -> (i32, i32) {
        if self.cols == 1 {
            return (0, 0);
        }
        let row = self.px(p.h + GAP);
        (k % self.cols * (self.px(p.w) + APART), k / self.cols * row - self.px(k * (p.h + GAP)))
    }

    /// The left edge of the page the cursor is on.
    pub fn x0(&self, p: &Paper) -> i32 {
        self.edge(p) + self.aside(p, self.page).0
    }

    /// The paper's left edge in the window.
    fn edge(&self, p: &Paper) -> i32 {
        let wide = self.cols * (self.px(p.w) + APART) - APART;
        let (from, seen) = room();
        if wide + 2 * ROOM <= seen {
            return from + (seen - wide) / 2;
        }
        // Wider than the window: the words in the middle.
        let text = self.px(p.left) + (self.px(p.wide()) - seen) / 2;
        from - self.left.unwrap_or(text).clamp(-ROOM, wide + ROOM - seen)
    }

    /// The document's top in the window.
    fn yy(&self) -> i32 {
        self.y0() + ROOM - self.top
    }

    /// Where a place of the text is in the window, and how high there.
    pub fn on_screen(&self, s: &Set, at: usize) -> (i32, i32, i32) {
        let c = s.caret(at).0;
        let (dx, dy) = self.aside(&s.paper, c.page);
        (self.edge(&s.paper) + dx + self.px(c.x), self.yy() + dy + self.px(c.y), self.px(c.h).max(8))
    }

    /// A place in the window as one in the document.
    pub fn there(&self, p: &Paper, x: i32, y: i32) -> (i32, i32) {
        let (x, y) = (x - self.edge(p), y - self.yy());
        if self.cols == 1 {
            return (self.tw(x), self.tw(y));
        }
        let (wide, row) = (self.px(p.w) + APART, self.px(p.h + GAP).max(1));
        let (col, down) = ((x + APART / 2).div_euclid(wide).clamp(0, self.cols - 1), y.div_euclid(row).max(0));
        let k = down * self.cols + col;
        let last = self.pages - 1;
        if k > last {
            // Right of or under the last page: its end.
            return (self.tw(x - last % self.cols * wide), last * (p.h + GAP) + p.h);
        }
        (self.tw(x - col * wide), k * (p.h + GAP) + self.tw(y - down * row))
    }

    /// The slider's zoom; what is in the middle stays there.
    pub fn to(&mut self, next: i32) {
        let (now, mid) = (self.z, self.seen() / 2);
        self.top = ((self.top + mid) as i64 * next as i64 / now.max(1) as i64) as i32 - mid;
        self.left = None;
        self.zoom = Zoom::Percent(next);
    }

    pub fn wheel(&mut self, rows: i32) {
        self.top -= rows * 30;
    }

    /// A step of the zoom, larger or smaller.
    pub fn step(&mut self, larger: bool) {
        const AT: [i32; 11] = [25, 33, 50, 67, 75, 100, 125, 150, 200, 300, 400];
        let now = self.z;
        let next = if larger {
            AT.into_iter().find(|z| *z > now).unwrap_or(400)
        } else {
            AT.into_iter().rev().find(|z| *z < now).unwrap_or(25)
        };
        self.to(next);
    }

    /// Pages drawn elsewhere: `dpi` dots to the inch, as on paper.
    pub fn at_dpi(dpi: i32) -> Place {
        let mut p = Place::new();
        p.k = dpi as i64 * 10_000 / 96;
        p.ink = true;
        p
    }

    /// Small enough for a box `w` by `h`.
    pub fn in_box(q: &Paper, w: i32, h: i32) -> Place {
        let mut p = Place::new();
        p.k = (w as i64 * 150_000 / q.w as i64).min(h as i64 * 150_000 / q.h as i64);
        p.ink = true;
        p
    }

    /// One page with its corner at `at`, with nothing of the screen on it.
    pub fn sheet(&self, c: &Canvas, s: &Set, page: i32, pages: i32, at: (i32, i32)) {
        self.head(c, s, page, pages, titled(s), at);
        let y0 = at.1 - self.px(page * (s.paper.h + GAP));
        let (_, top, _, bottom) = c.clip();
        let (from, to) = (self.tw(top - y0) - 400, self.tw(bottom - y0) + 400);
        s.near(Near::Y(from, to), &mut |r| {
            let (_, ay, _, ah) = r.around;
            if r.page == page && (r.y + r.h >= from || ay + ah >= from) && r.y <= to {
                self.row(c, s, r, None, usize::MAX, (at.0, y0));
            }
        });
    }

    /// Puts page `k` at the window's top (Page Up and Down keep the words).
    pub fn seen_twips(&self) -> i32 {
        self.tw(self.seen() - 30)
    }

    /// Draws the pages; the cursor's place in the window comes back.
    pub fn draw(&mut self, c: &Canvas, s: &Set, doc: &Doc, sel: Option<(usize, usize)>, follow: bool) {
        if let Some(z) = crate::quillsheet::asked() {
            self.zoom = z;
        }
        let (cur, total) = s.caret(doc.at);
        (self.page, self.pages) = (cur.page, total.pages);
        self.scale(&s.paper);
        let p = &s.paper;
        let (aside, lift) = self.aside(p, cur.page);
        let all = self.px((total.pages + self.cols - 1) / self.cols * (p.h + GAP) - GAP) + 2 * ROOM;
        let (cy, ch) = (self.px(cur.y) + lift + ROOM, self.px(cur.h).max(8));
        if follow {
            if quillwrite::on() {
                // Step 1665: the line being written stays in the middle.
                self.top = cy + ch / 2 - self.seen() / 2;
            } else if cy - 12 < self.top {
                // A page's first row shows the paper's edge too.
                let edge = self.px(cur.page * (p.h + GAP)) + lift;
                self.top =
                    if cy - edge < self.seen() - 40 && cy - self.px(p.top) - ROOM - edge < 24 { edge } else { cy - 12 };
            }
            if !quillwrite::on() && cy + ch + 12 > self.top + self.seen() {
                self.top = cy + ch + 12 - self.seen();
            }
            let (cx, x0) = (self.px(cur.x) + aside, self.edge(p));
            let (from, seen) = room();
            if x0 + cx < from + 8 {
                self.left = Some(cx - 40);
            } else if x0 + cx > from + seen - 12 {
                self.left = Some(cx + 60 - seen);
            }
        }
        // In the writing mode the first and last line reach the middle too.
        let room = if quillwrite::on() { self.seen() / 2 } else { 0 };
        self.top = self.top.clamp(-room, (all - self.seen()).max(0) + room);
        let (x0, y0, seen) = (self.edge(p), self.yy(), self.seen());
        c.set_clip((0, self.y0(), w(), seen));
        c.rect(0, self.y0(), w(), seen, if quillwrite::on() { PAPER } else { crate::quillsheet::desk() });
        let (pw, ph) = (self.px(p.w), self.px(p.h));
        let title = titled(s);
        for k in 0..total.pages {
            let (dx, dy) = self.aside(p, k);
            let (x0, y) = (x0 + dx, y0 + dy + self.px(k * (p.h + GAP)));
            if quillwrite::on() || y + ph < self.y0() || y > self.y0() + seen {
                continue;
            }
            crate::quillsheet::edge(c, (x0, y, pw, ph));
            c.rect(x0, y, pw, ph, PAPER);
            self.head(c, s, k, total.pages, title, (x0, y));
        }
        let (here, mut lit) = (s.block(doc.at).inner, (i32::MAX, i32::MIN));
        let (mut from, mut to) = (self.tw(self.y0() - y0) - 400, self.tw(self.y0() + seen - y0) + 400);
        if self.cols > 1 {
            // Whole rows of pages.
            let row = p.h + GAP;
            from = (from / row).max(0) * self.cols * row - 400;
            to = (to / row + 1) * self.cols * row + 400;
        }
        let put = |k: i32| {
            let (dx, dy) = self.aside(p, k);
            (x0 + dx, y0 + dy)
        };
        s.near(Near::Y(from, to), &mut |r| {
            let (_, ay, _, ah) = r.around;
            if r.y + r.h < from && ay + ah < from || r.y > to {
                return;
            }
            self.row(c, s, r, sel, doc.at, put(r.page));
            if r.block.inner == here {
                lit = (lit.0.min(y0 + self.px(r.y) - 4), lit.1.max(y0 + self.px(r.y + r.h) + 4));
            }
        });
        if quillwrite::on() {
            quillwrite::dress(c, (0, self.y0(), w(), seen), lit);
        }
        let sheet = if quillwrite::on() { 0 } else { crate::quillsheet::paper() };
        for k in (0..total.pages).filter(|_| sheet > 0) {
            let (x, y) = (put(k).0, put(k).1 + self.px(k * (p.h + GAP)));
            let (top, low) = (y.max(self.y0()), (y + ph).min(self.y0() + seen));
            if low > top {
                quillwrite::colour(c, (x, top, pw, low - top), sheet);
            }
        }
        if quillwrite::night() || sheet == 2 {
            s.near(Near::Y(from, to), &mut |r| {
                if r.block.what == neo_page::What::Picture {
                    let (x0, y0) = put(r.page);
                    self.row(c, s, r, sel, doc.at, (x0, y0));
                    let (x, y, wide, high) = r.around;
                    let part = (x0 + self.px(x), y0 + self.px(y), self.px(wide), self.px(high));
                    c.tint(part, (170, 170, 170));
                }
            });
        }
        // The cursor: a thin bar as high as its letters.
        let y = y0 + lift + self.px(cur.y);
        let bar = if sheet == 2 { 0xF0F0F0 } else { ACCENT };
        c.paint(x0 + aside + self.px(cur.x) - 1, y, 2, ch, contrast::ink(bar));
        c.clear_clip();
        if self.ruler && !quillwrite::on() {
            crate::quillstyle::draw_ruler(c, self, s, doc);
        }
    }

    fn size(&self, f: &Face) -> u32 {
        (f.half as i64 * 10 * 64 * self.k / 150_000) as u32
    }

    /// Letters in a row, set by the caller; `x`, `y` in twips.
    fn say(&self, c: &Canvas, s: &Set, f: &Face, t: &str, (x, y): (i32, i32), at: (i32, i32)) -> i32 {
        let mut x = x;
        for ch in t.chars() {
            let x4 = at.0 * 4 + (x as i64 * 4 * self.k / 150_000) as i32;
            quillfont::letter(c, f, ch, x4, at.1 + self.px(y), self.size(f), f.color);
            x += neo_page::sheet::Types::wide(&s.ty, f, ch);
        }
        x
    }

    /// Header and footer of page `k`, whose corner is `at`.
    fn head(&self, c: &Canvas, s: &Set, k: i32, pages: i32, title: &str, at: (i32, i32)) {
        let p = &s.paper;
        if p.first && k == 0 {
            return;
        }
        headers(s, k, pages, title, &mut |f, t, x, y| {
            self.say(c, s, f, t, (x, y), at);
        });
    }

    fn row(&self, c: &Canvas, s: &Set, r: &Line, sel: Option<(usize, usize)>, at: usize, (x0, y0): (i32, i32)) {
        let (px, py) = (|x: i32| x0 + self.px(x), |y: i32| y0 + self.px(y));
        let (ax, ay, aw, ah) = r.around;
        let (left, right) = (s.paper.left, s.paper.left + s.paper.wide());
        match r.block.what {
            What::Code => c.rect(px(left), py(r.y), px(right) - px(left), py(r.y + r.h) - py(r.y), GREY),
            _ if r.style == Style::Note => {
                let mark = s.sheet.get(Style::Note).mark.unwrap_or(0xFFF6D8);
                c.rect(px(left), py(r.y), px(right) - px(left), py(r.y + r.h) - py(r.y), mark);
                c.rect(px(left), py(r.y), 3, py(r.y + r.h) - py(r.y), 0xE0B84C);
            }
            What::Quote => c.rect(px(r.x) - 9, py(r.y), 2, py(r.y + r.h) - py(r.y), LINE),
            What::Cell { head, .. } if r.first => {
                let b = (px(ax), py(ay), px(ax + aw) - px(ax) + 1, py(ay + ah) - py(ay) + 1);
                if head && r.border != Border::None {
                    c.rect(b.0, b.1, b.2, b.3, 0xEDEBE5);
                }
                match r.border {
                    Border::Full => c.frame(b.0, b.1, b.2, b.3, 0x606060),
                    Border::Light => c.frame(b.0, b.1, b.2, b.3, 0xD0D0D0),
                    _ if self.ink => {}
                    // Only on the screen, so the cells can be found.
                    _ => c.frame(b.0, b.1, b.2, b.3, 0xEFEFEF),
                }
            }
            What::Item { number, tick, .. } if r.first => {
                let base = r.y + r.base;
                let size = r.face.half as i32 * 10;
                if tick > 0 {
                    let (x, y, d) = (
                        px(r.x - 320),
                        py(base - size * 7 / 10),
                        self.px(size * 7 / 10).max(if self.ink { 2 } else { 7 }),
                    );
                    c.frame(x, y, d, d, INK);
                    if tick == 2 {
                        c.line(x + 2, y + d / 2, x + d / 2 - 1, y + d - 3, 2, ACCENT);
                        c.line(x + d / 2 - 1, y + d - 3, x + d - 2, y + 2, 2, ACCENT);
                    }
                } else {
                    let mut t = neo_rt::lang::Txt::new();
                    if number > 0 {
                        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}.", number));
                    } else {
                        t.push("•");
                    }
                    let wide: i32 = t.as_str().chars().map(|ch| sheet::Types::wide(&s.ty, &r.face, ch)).sum();
                    self.say(c, s, &r.face, t.as_str(), (r.x - 120 - wide, base), (x0, y0));
                }
            }
            _ => {}
        }
        let marked = |at: usize| sel.is_some_and(|(s, e)| at >= s && at < e);
        if r.block.what.is_object() {
            let on = r.letters.first().is_some_and(|p| marked(p.l.at))
                || r.block.what == What::Picture && (r.block.outer.0..=r.block.outer.1).contains(&at);
            return self.object(c, s, r, on, (x0, y0));
        }
        for p in r.letters {
            let (a, b) = (px(p.x), px(p.x + p.w));
            if marked(p.l.at) {
                c.rect(a, py(r.y), (b - a).max(3), py(r.y + r.h) - py(r.y), SELECT);
            } else if p.face.mark & COLOR != 0 && r.style != Style::Note {
                let (y, tall) = (py(r.y + r.base - p.face.half as i32 * 9), self.px(p.face.half as i32 * 12));
                c.paint(a, y, b - a, tall, p.face.mark & 0xFFFFFF);
            } else if p.l.look.code && r.block.what != What::Code {
                c.rect(a, py(r.y), b - a, py(r.y + r.h) - py(r.y), GREY);
            }
        }
        let base = py(r.y + r.base);
        let mut skip = 0;
        for (k, p) in r.letters.iter().enumerate() {
            let f = &p.face;
            let y = base - self.px(sheet::lift(f));
            let x4 = x0 * 4 + (p.x as i64 * 4 * self.k / 150_000) as i32;
            let (a, b) = (px(p.x), px(p.x + p.w));
            if p.l.ch == '\n' {
                continue;
            }
            if p.l.ch == neo_page::OBJECT {
                // A picture inside a line of text.
                c.rect(a + 1, y - 12, b - a - 2, 14, GREY);
                c.frame(a + 1, y - 12, b - a - 2, 14, LINE);
                continue;
            }
            // A word on a marker keeps its colour there in every contrast.
            let color = if f.mark & COLOR != 0 && contrast::mode() != 0 { 0 } else { f.color };
            if skip > 0 {
                // Drawn already, grown together with the one before it.
                skip -= 1;
            } else if let Some((face, g, n)) = quillfont::grown(f, same(&r.letters[k..])) {
                quillfont::drawn(c, f, (face, g), x4, y, self.size(f), color);
                skip = n - 1;
            } else {
                quillfont::letter(c, f, p.l.ch, x4, y, self.size(f), color);
            }
            let ink = contrast::ink(f.color);
            let thick = (self.size(f) as i32 / 64 / 14).max(1);
            if f.under {
                c.paint(a, y + thick + 1, b - a, thick, ink);
            }
            if f.strike {
                c.paint(a, y - self.px(f.half as i32 * 5 / 2), b - a, thick, ink);
            }
            if r.hyphen && k + 1 == r.letters.len() {
                self.say(c, s, f, "-", (p.x + p.w, r.y + r.base), (x0, y0));
            }
        }
        if r.block.what != What::Code && !self.ink {
            self.mistakes(c, r, (x0, base));
        }
    }

    /// Red dots under words the spelling check knows as wrong (step 759).
    fn mistakes(&self, c: &Canvas, r: &Line, (x0, base): (i32, i32)) {
        let mut word = [0u8; 64];
        let mut k = 0;
        while k < r.letters.len() {
            let (from, mut n) = (k, 0);
            while let Some(p) = r.letters.get(k).filter(|p| p.l.ch.is_alphabetic()) {
                if n + 4 <= word.len() {
                    n += p.l.ch.encode_utf8(&mut word[n..]).len();
                }
                k += 1;
            }
            if k > from && crate::spell::wrong(core::str::from_utf8(&word[..n]).unwrap_or("")).is_some() {
                let to = x0 + self.px(r.letters[k - 1].x + r.letters[k - 1].w);
                let mut x = x0 + self.px(r.letters[from].x);
                while x < to {
                    c.rect(x, base + 3, 2, 1, crate::quillwin::MISTAKE);
                    x += 3;
                }
            }
            k += 1;
        }
    }

    fn object(&self, c: &Canvas, s: &Set, r: &Line, on: bool, (x0, y0): (i32, i32)) {
        let (ax, ay, aw, ah) = r.around;
        let (x, y) = (x0 + self.px(ax), y0 + self.px(ay));
        let (wide, tall) = (x0 + self.px(ax + aw) - x, y0 + self.px(ay + ah) - y);
        if on {
            c.rect(x - 2, y - 2, wide + 4, tall + 4, SELECT);
        }
        match r.block.what {
            What::Rule => c.rect(x, y + tall / 2, wide, 1, MUTED),
            What::Picture => {
                let (file, words) = neo_page::picture(s.t, s.kind, &r.block);
                let path = quillfont::beside(s.ty.folder, file);
                let own = if words.is_empty() { tall } else { tall - self.px(sheet::CAPTION) };
                if !crate::quillpics::draw(c, s.ty.shell, path.as_str(), (x, y, wide, own)) {
                    c.rect(x, y, wide, own, GREY);
                    c.frame(x, y, wide, own, LINE);
                    let f = caption(s);
                    self.say(c, s, &f, file, (ax + 120, ay + 300), (x0, y0));
                }
                if on {
                    for (hx, hy) in [(x, y), (x + wide, y), (x, y + own), (x + wide, y + own)] {
                        c.rect(hx - 3, hy - 3, 7, 7, ACCENT);
                    }
                }
                if !words.is_empty() {
                    let f = caption(s);
                    let long: i32 = words.chars().map(|ch| sheet::Types::wide(&s.ty, &f, ch)).sum();
                    self.say(c, s, &f, words, (ax + (aw - long) / 2, ay + ah - 80), (x0, y0));
                }
            }
            _ => {
                c.rect(x, y, wide, tall, GREY);
                c.frame(x, y, wide, tall, LINE);
                let first = s.t[r.block.outer.0..r.block.outer.1].lines().next().unwrap_or("");
                let cut = first.char_indices().nth(70).map_or(first.len(), |k| k.0);
                let (cx, cy, cr, cb) = c.clip();
                let (nx, ny) = (x.max(cx), y.max(cy));
                c.set_clip((nx, ny, ((x + wide).min(cr) - nx).max(0), ((y + tall).min(cb) - ny).max(0)));
                self.say(c, s, &caption(s), &first[..cut], (ax + 120, ay + 220), (x0, y0));
                c.set_clip((cx, cy, cr - cx, cb - cy));
            }
        }
    }
}

/// The document's title, when its header or footer asks for it.
/// The letters of the first one's face, as they follow.
fn same(l: &[sheet::Put]) -> impl Iterator<Item = char> + '_ {
    l.iter().take_while(|p| p.face == l[0].face).map(|p| p.l.ch)
}

fn titled<'a>(s: &Set<'a>) -> &'a str {
    if [s.paper.header, s.paper.footer].iter().any(|h| h.contains("{title}")) {
        crate::quillstyle::title(s.t)
    } else {
        ""
    }
}

/// The face of the words under a picture.
pub fn caption(s: &Set) -> Face {
    let a = s.sheet.get(Style::Normal);
    Face {
        font: sheet::Types::font(&s.ty, a.font.unwrap_or("")),
        half: 20,
        italic: true,
        color: 0x404040,
        ..Face::default()
    }
}

/// Header and footer of page `k`: what to write, in which face, where
/// from the page's corner (twips; `y` is the line it stands on).
pub fn headers(s: &Set, k: i32, pages: i32, title: &str, f: &mut dyn FnMut(&Face, &str, i32, i32)) {
    let p = &s.paper;
    let face = Face { italic: false, color: 0x505050, ..caption(s) };
    for (what, y) in [(p.header, (p.top / 2).max(500)), (p.footer, p.h - (p.bottom / 2).max(400) + 100)] {
        if what.is_empty() {
            continue;
        }
        for (part, side) in neo_office::common::three(what).into_iter().zip([Align::Left, Align::Center, Align::Right])
        {
            let mut t = neo_rt::lang::Txt::new();
            sheet::fill(part, k + 1, pages, title, &mut |x| t.push(x));
            let long: i32 = t.as_str().chars().map(|ch| sheet::Types::wide(&s.ty, &face, ch)).sum();
            let x = match side {
                Align::Left => p.left,
                Align::Right => p.left + p.wide() - long,
                _ => p.left + (p.wide() - long) / 2,
            };
            f(&face, t.as_str(), x, y);
        }
    }
}

/// The picture under a place on the paper, with its box.
pub fn picture_at(s: &Set, x: i32, y: i32) -> Option<(usize, (i32, i32, i32, i32))> {
    let mut found = None;
    s.near(Near::Y(y - 120, y + 120), &mut |r| {
        let (ax, ay, aw, ah) = r.around;
        let near = 120;
        if r.block.what == What::Picture
            && (ax - near..ax + aw + near).contains(&x)
            && (ay - near..ay + ah + near).contains(&y)
        {
            found = Some((r.block.outer.0, r.around));
        }
    });
    found
}
