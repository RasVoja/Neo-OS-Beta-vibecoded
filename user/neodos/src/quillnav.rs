//! Navigation beside the page (step 1679): the document's headings, its
//! pages as small pictures, and every place a word was found.
//!
//! End user: *View › Navigation* or Ctrl+O; a click goes there. A heading
//! pulled over another moves its whole chapter before that one; the two
//! arrows under the list do the same without pulling. Power user: `QUILL
//! NAV HEADINGS|PAGES|FOUND|OFF [WIDE 220]`, `QUILL NAV <file> [MOVE 3
//! BEFORE 1|END]`, `ENVARC:quillnav`; Tab, the arrows, Enter, + and -.
//!
//! Inspired by: the outline of WordPerfect 5.1 (1989), LibreOffice's
//! Navigator (FLOSS), the navigation pane of Word 2010.

use crate::quillpage::Page;
use crate::quillpaper::{Place, Set};
use crate::quillpics::Moment;
use crate::quillwin::{h, Doc, LH};
use crate::shellbar::{mix, tint, Tint};
use crate::{quillwrite, tr, Shell, Txt};
use core::fmt::Write;
use neo_gfx::{label_width, Canvas, Event};
use neo_page::outline;
use neo_page::sheet::GAP;
use neo_rt::println;

const TABS: [(&str, &str, &str); 3] =
    [("headings", "Naslovi", "Headings"), ("pages", "Strane", "Pages"), ("found", "Nađeno", "Found")];
const WIDTHS: [i32; 3] = [220, 270, 340];
const HEAD: i32 = 26;
const ROW: i32 = 22;
/// Two rows for a place where the word was found.
const TALL: i32 = 38;
const FOOT: i32 = 30;
/// More hits than this nobody walks.
const HITS: usize = 200;

type Rect = (i32, i32, i32, i32);

fn words() -> &'static str {
    crate::looks::now_text(b"quillnav")
}

fn has(word: &str) -> bool {
    words().split_whitespace().any(|w| w.eq_ignore_ascii_case(word))
}

pub fn on() -> bool {
    TABS.iter().any(|t| has(t.0)) && !quillwrite::on()
}

fn tab() -> usize {
    TABS.iter().position(|t| has(t.0)).unwrap_or(0)
}

/// For Prefs: 0 off, then the tabs.
pub fn bits() -> u64 {
    TABS.iter().position(|t| has(t.0)).map_or(0, |k| k as u64 + 1)
}

fn kept_wide() -> i32 {
    words().split_whitespace().filter_map(|w| w.parse().ok()).next().unwrap_or(WIDTHS[0]).clamp(160, 400)
}

fn keep(tab: Option<usize>, wide: i32) {
    let mut t = Txt::new();
    let _ = write!(t, "{} {}", tab.map_or("off", |k| TABS[k].0), wide);
    crate::looks::keep("quillnav", t.as_str());
}

/// Opens it, or closes it when it is open; whether it is open now.
pub fn toggle() -> bool {
    let open = !on();
    keep(open.then_some(0), kept_wide());
    open
}

/// How much of the window it takes, and whether at the right (where the
/// side panel is not).
pub fn takes() -> (i32, bool) {
    (if on() { wide() } else { 0 }, crate::quillside::at_left())
}

/// A narrow window keeps room for the page.
fn wide() -> i32 {
    kept_wide().min(crate::quillwin::w() * 2 / 5)
}

fn place() -> Rect {
    let y = crate::quilltabs::high();
    let x = if takes().1 { crate::quillwin::w() - wide() } else { 0 };
    (x, y, wide(), h() - LH - 6 - crate::quillcodes::tall() - y)
}

pub fn over(x: i32, y: i32) -> bool {
    on() && neo_ui::shell::within(place(), x, y)
}

/// What the window does after.
pub enum Out {
    No,
    Stay,
    Keys(&'static [u8]),
    /// The cursor goes there, with what is marked from the second.
    Go(usize, Option<usize>),
    /// Chapters changed places: the cursor is there now.
    Moved(usize),
}

pub struct Nav {
    focus: bool,
    esc: u8,
    /// The last click was here: the wheel is for the list.
    wheel: bool,
    /// The first row (or row of pages) seen, and the one the keys are on.
    top: usize,
    at: usize,
    /// The heading held by the mouse, and where.
    held: Option<(usize, i32)>,
    /// The pages drawn small, what they were drawn from, and when the
    /// document last changed.
    pic: Option<Moment>,
    drawn: (u32, usize, i32, i32),
    rev: u32,
    since: u64,
}

/// What a click is on.
#[derive(Clone, Copy, PartialEq)]
enum On {
    Tab(usize),
    Wider,
    Close,
    Row(usize),
    Up,
    Down,
    Search,
}

impl Nav {
    pub const NEW: Nav = Nav {
        focus: false,
        esc: 0,
        wheel: false,
        top: 0,
        at: 0,
        held: None,
        pic: None,
        drawn: (0, 0, 0, 0),
        rev: 0,
        since: 0,
    };

    pub fn focus(&mut self, on: bool, doc: &Doc) {
        (self.focus, self.esc) = (on, 0);
        if on && tab() == 0 {
            self.at = now(doc).unwrap_or(0);
        }
    }
    pub fn focused(&self) -> bool {
        self.focus && on()
    }
    /// Esc alone: back to the text.
    pub fn escape(&mut self) -> bool {
        core::mem::take(&mut self.esc) == 1 && core::mem::take(&mut self.focus)
    }

    /// Whether the small pages wait to be drawn again.
    pub fn waits(&self, doc: &Doc) -> bool {
        on() && tab() == 1 && self.drawn.0 != doc.big.rev.get() && crate::gramwin::now_ms() > self.since + 600
    }

    fn rows(&self, doc: &Doc, find: &[u8], pages: i32) -> usize {
        match tab() {
            0 => heads(doc),
            1 => (pages.max(1) as usize).div_ceil(2),
            _ => hits(doc, find, &mut |_, _| {}),
        }
    }

    fn row_h(&self, s: &neo_page::rich::Paper) -> i32 {
        match tab() {
            0 => ROW,
            1 => small(s).1 + 22,
            _ => TALL,
        }
    }

    fn list() -> Rect {
        let (x, y, w, high) = place();
        let (top, foot) = match tab() {
            0 => (HEAD + 2, FOOT),
            1 => (HEAD + 2, 0),
            _ => (HEAD + 30, 0),
        };
        (x + 4, y + top, w - 9, (high - top - foot).max(1))
    }

    fn on(&self, x: i32, y: i32, s: &neo_page::rich::Paper) -> Option<On> {
        let r = place();
        let inside = |r: Rect| neo_ui::shell::within(r, x, y);
        for k in 0..3 {
            if inside(tab_at(k)) {
                return Some(On::Tab(k));
            }
        }
        if inside((r.0 + r.2 - 42, r.1 + 3, 20, 20)) {
            return Some(On::Wider);
        }
        if inside((r.0 + r.2 - 22, r.1 + 3, 20, 20)) {
            return Some(On::Close);
        }
        let l = Nav::list();
        if inside(l) {
            let row = self.top + ((y - l.1) / self.row_h(s)) as usize;
            return Some(On::Row(if tab() == 1 { row * 2 + ((x - l.0) * 2 / l.2).clamp(0, 1) as usize } else { row }));
        }
        match tab() {
            0 => [On::Up, On::Down].into_iter().enumerate().find(|(k, _)| inside(foot_at(*k))).map(|x| x.1),
            2 => Some(On::Search),
            _ => None,
        }
    }

    /// Goes to row `k` of the list.
    fn go(&self, k: usize, doc: &Doc, set: &Set, find: &[u8]) -> Out {
        let mut out = Out::Stay;
        match tab() {
            0 => each(doc, &mut |n, at, level, _| {
                if n == k {
                    out = Out::Go(at + level as usize + 1, None);
                }
            }),
            1 => {
                let y = k as i32 * (set.paper.h + GAP);
                let mut first = None;
                set.near(crate::quillbig::Near::Y(y, y + set.paper.h), &mut |r| {
                    if r.page as usize == k && first.is_none() {
                        first = Some(r.start);
                    }
                });
                if let Some(at) = first {
                    out = Out::Go(at, None);
                }
            }
            _ => {
                let mut n = 0;
                hits(doc, find, &mut |at, _| {
                    if n == k {
                        out = Out::Go(at + find.len(), Some(at));
                    }
                    n += 1;
                });
            }
        }
        out
    }

    /// The chapter of heading `k` goes before the one of `to`.
    fn carry(&mut self, k: usize, to: Option<usize>, doc: &mut Doc) -> Out {
        let Some(r) = outline::moved(doc.text(), k, to) else { return Out::Stay };
        let parts = outline::swapped(doc.text(), r);
        let Some(mut m) = Moment::new(parts.iter().map(|p| p.len()).sum::<usize>().max(1)) else { return Out::Stay };
        let mut n = 0;
        for p in parts {
            m[n..n + p.len()].copy_from_slice(p.as_bytes());
            n += p.len();
        }
        // Where the chapter begins after: the first piece when it went up.
        let begins = match outline::chapter(doc.text(), k) {
            Some((a, _)) if a == r.0 => r.0 + n - (r.1 - r.0),
            _ => r.0,
        };
        doc.step();
        doc.splice(r.0, r.2, &m[..n]);
        let mut at = None;
        each(doc, &mut |i, a, level, _| {
            if a >= begins && at.is_none() {
                at = Some(a + level as usize + 1);
                self.at = i;
            }
        });
        Out::Moved(at.unwrap_or(begins).min(doc.n))
    }

    /// The chapter with the next or the last one of its level.
    fn step(&mut self, k: usize, up: bool, doc: &mut Doc) -> Out {
        let (mut mine, mut before, mut after, mut past) = (0, None, None, None);
        each(doc, &mut |n, _, level, _| {
            if n == k {
                mine = level
            }
        });
        let mut closed = false;
        each(doc, &mut |n, _, level, _| {
            if n < k {
                if level == mine {
                    before = Some(n);
                } else if level < mine {
                    before = None;
                }
            } else if n > k && !closed {
                if level < mine {
                    closed = true;
                    past = past.or(Some(n));
                } else if level == mine {
                    if after.is_none() {
                        after = Some(n);
                    } else if past.is_none() {
                        past = Some(n);
                    }
                }
            }
        });
        match (up, before, after) {
            (true, Some(b), _) => self.carry(k, Some(b), doc),
            (false, _, Some(_)) => self.carry(k, past, doc),
            _ => Out::Stay,
        }
    }

    pub fn event(
        &mut self,
        e: &Event,
        doc: &mut Doc,
        page: &Page,
        set: &dyn Fn(&Doc, &mut dyn FnMut(&Set)),
        find: &[u8],
    ) -> Out {
        let mut paper = neo_page::rich::Paper::default();
        paper.h = neo_page::rich::paper(doc.text()).h;
        paper.w = neo_page::rich::paper(doc.text()).w;
        let rows = self.rows(doc, find, page.place.pages);
        let seen = (Nav::list().3 / self.row_h(&paper)).max(1) as usize;
        let go = |s: &Nav, k: usize, doc: &Doc| {
            let mut out = Out::Stay;
            set(doc, &mut |x| out = s.go(k, doc, x, find));
            out
        };
        match *e {
            Event::Click { x, y, buttons } if over(x, y) => {
                (self.focus, self.wheel) = (false, true);
                let Some(o) = self.on(x, y, &paper).filter(|_| buttons & 2 == 0) else { return Out::Stay };
                match o {
                    On::Tab(k) => {
                        keep(Some(k), kept_wide());
                        (self.top, self.at) = (0, 0);
                        if k == 2 && find.is_empty() {
                            return Out::Keys(b"\x06");
                        }
                    }
                    On::Wider => {
                        let k = WIDTHS.iter().position(|w| *w > kept_wide()).unwrap_or(0);
                        keep(Some(tab()), WIDTHS[k]);
                    }
                    On::Close => keep(None, kept_wide()),
                    On::Search => return Out::Keys(b"\x06"),
                    On::Up | On::Down => {
                        if let Some(k) = now(doc) {
                            return self.step(k, o == On::Up, doc);
                        }
                    }
                    On::Row(k) if tab() == 0 && k < rows => {
                        self.at = k;
                        self.held = Some((k, y));
                    }
                    On::Row(k) => return go(self, k, doc),
                }
                Out::Stay
            }
            Event::Click { .. } => {
                (self.focus, self.wheel) = (false, false);
                Out::No
            }
            Event::Release { x, y } if self.held.is_some() => {
                let Some((k, from)) = self.held.take() else { return Out::Stay };
                let l = Nav::list();
                if (y - from).abs() < 9 {
                    return go(self, k, doc);
                }
                if x < l.0 - 20 || x > l.0 + l.2 + 20 {
                    return Out::Stay;
                }
                // Between two rows: the nearer edge.
                let to = self.top + ((y - l.1 + ROW / 2).max(0) / ROW) as usize;
                self.carry(k, (to < rows).then_some(to), doc)
            }
            Event::Wheel(n) | Event::WheelLines(n) if self.focus || self.wheel => {
                let most = rows.saturating_sub(seen) as i64;
                self.top = (self.top as i64 - n).clamp(0, most.max(0)) as usize;
                Out::Stay
            }
            Event::Key(b) if self.focused() => {
                let count = if tab() == 1 { page.place.pages.max(1) as usize } else { rows };
                let by = if tab() == 1 { 2 } else { 1 };
                let last = count.saturating_sub(1);
                let at = self.at.min(last);
                match (core::mem::take(&mut self.esc), b) {
                    (0, 0x1B) => self.esc = 1,
                    (1, b'[') => self.esc = 2,
                    (1, b'O') => self.esc = 3,
                    (3, _) => self.focus = false,
                    (2, b'A') => self.at = at.saturating_sub(by),
                    (2, b'B') => self.at = (at + by).min(last),
                    (2, b'C') if tab() == 1 => self.at = (at + 1).min(last),
                    (2, b'D') if tab() == 1 => self.at = at.saturating_sub(1),
                    (2, b'H') => self.at = 0,
                    (2, b'F') => self.at = last,
                    (0, b'\t') => {
                        keep(Some((tab() + 1) % 3), kept_wide());
                        (self.at, self.top) = (0, 0);
                    }
                    (0, b'\r' | b'\n' | b' ') => {
                        self.focus = false;
                        return go(self, at, doc);
                    }
                    (0, b'+' | b'-') if tab() == 0 => return self.step(at, b == b'-', doc),
                    (0, 0x0F) => {
                        self.focus = false;
                        keep(None, kept_wide());
                    }
                    _ => {}
                }
                let row = self.at / by;
                self.top = self.top.min(row).max((row + 1).saturating_sub(seen));
                Out::Stay
            }
            _ => Out::No,
        }
    }

    pub fn draw(&mut self, c: &Canvas, doc: &Doc, set: &Set, pages: i32, page: i32, find: &[u8]) {
        let t = tint();
        let (x0, y0, wide, high) = place();
        c.set_clip((x0, y0, wide, high));
        c.rect(x0, y0, wide, high, t.room);
        c.rect(x0, y0, wide, HEAD - 2, t.row);
        c.rect(x0, y0 + HEAD - 2, wide, 1, t.line);
        c.rect(if takes().1 { x0 } else { x0 + wide - 1 }, y0, 1, high, t.line);
        for (k, n) in TABS.iter().enumerate() {
            let r = tab_at(k);
            let here = k == tab();
            c.label(r.0 + 4, r.1 + 1, tr(n.1, n.2).as_str(), if here { t.accent } else { t.ink });
            if here {
                c.rect(r.0 + 3, r.1 + r.3 - 2, r.2 - 6, 2, t.accent);
            }
        }
        // Wider, and close.
        let (x, y) = (x0 + wide - 42, y0 + 3);
        c.rect(x + 4, y + 9, 12, 2, t.muted);
        for (d, a) in [(4, 1), (15, -1)] {
            c.line(x + d, y + 10, x + d + 3 * a, y + 6, 1, t.muted);
            c.line(x + d, y + 10, x + d + 3 * a, y + 14, 1, t.muted);
        }
        let x = x0 + wide - 22;
        c.line(x + 5, y + 5, x + 12, y + 12, 2, t.muted);
        c.line(x + 12, y + 5, x + 5, y + 12, 2, t.muted);
        let l = Nav::list();
        match tab() {
            0 => self.headings(c, doc, l, &t),
            1 => self.pages(c, doc, set, l, (pages, page), &t),
            _ => self.found(c, doc, l, find, &t),
        }
        c.clear_clip();
    }

    fn headings(&mut self, c: &Canvas, doc: &Doc, l: Rect, t: &Tint) {
        let here = now(doc);
        let seen = (l.3 / ROW).max(1) as usize;
        let n = heads(doc);
        self.top = self.top.min(n.saturating_sub(seen));
        each(doc, &mut |k, _, level, words| {
            if k < self.top || k >= self.top + seen {
                return;
            }
            let y = l.1 + (k - self.top) as i32 * ROW;
            if here == Some(k) {
                c.rect(l.0, y, l.2, ROW, mix(t.accent, t.room, 4));
            }
            let in_ = 6 + (level as i32 - 1) * 12;
            let ink = if here == Some(k) { t.accent } else { t.ink };
            cut(c, (l.0 + in_, y + 3), l.2 - in_ - 4, words, ink);
            if self.focus && self.at == k || self.held.is_some_and(|h| h.0 == k) {
                c.frame(l.0, y, l.2, ROW, t.accent);
            }
        });
        if n == 0 {
            let t2 = tr("Nema naslova. Daj redu stil Naslov 1.", "No headings. Give a line the style Heading 1.");
            fold(c, t2.as_str(), (l.0 + 6, l.1 + 6, l.2 - 10), t.muted);
        }
        for (k, up) in [(0, true), (1, false)] {
            let r = foot_at(k);
            c.rect(r.0, r.1, r.2, r.3, 0xFFFFFF);
            c.frame(r.0, r.1, r.2, r.3, t.line);
            let (x, y) = (r.0 + 12, r.1 + r.3 / 2);
            for i in 0..5 {
                let d = if up { i } else { 4 - i };
                c.rect(x - d, y - 2 + i, 2 * d + 1, 1, t.accent);
            }
            let name = if up { tr("Gore", "Up") } else { tr("Dole", "Down") };
            c.label(x + 12, r.1 + 3, name.as_str(), if here.is_some() { t.ink } else { t.muted });
        }
    }

    fn pages(&mut self, c: &Canvas, doc: &Doc, set: &Set, l: Rect, (pages, page): (i32, i32), t: &Tint) {
        let (w, tall) = small(&set.paper);
        let row = tall + 22;
        let seen = (l.3 / row).max(1) as usize;
        self.top = self.top.min((pages.max(1) as usize).div_ceil(2).saturating_sub(seen));
        let rev = doc.big.rev.get();
        if rev != self.rev {
            (self.rev, self.since) = (rev, crate::gramwin::now_ms());
        }
        let what = (rev, self.top, w, l.3);
        let first = self.pic.is_none() || (self.drawn.1, self.drawn.2, self.drawn.3) != (what.1, what.2, what.3);
        let dots = (l.2 * l.3) as usize;
        if first || self.drawn.0 != rev && crate::gramwin::now_ms() > self.since + 600 {
            self.drawn = what;
            self.pic = Moment::new(dots * 4);
            if let Some(m) = self.pic.as_mut() {
                // Safe: page aligned, zeroed and `dots` long.
                let p = unsafe { Canvas::new(m.as_mut_ptr() as *mut u32, l.2, l.3) };
                p.rect(0, 0, l.2, l.3, t.room);
                for k in 0..(seen as i32 + 1) * 2 {
                    let n = self.top as i32 * 2 + k;
                    if n >= pages {
                        break;
                    }
                    let (x, y) = (spot(l.2, w, k % 2), k / 2 * row + 4);
                    p.clear_clip();
                    p.set_clip((x, y, w, tall));
                    p.rect(x, y, w, tall, 0xFFFFFF);
                    Place::in_box(&set.paper, w, tall).sheet(&p, set, n, pages, (x, y));
                }
                p.clear_clip();
            }
        }
        if let Some(m) = &self.pic {
            // Safe: as many dots as were drawn, `l.2` in a row.
            unsafe { c.blit(l.0, l.1, m.as_ptr() as *const u32, l.2, l.3, l.2) };
        }
        for k in 0..(seen as i32 + 1) * 2 {
            let n = self.top as i32 * 2 + k;
            if n >= pages {
                break;
            }
            let (x, y) = (l.0 + spot(l.2, w, k % 2), l.1 + k / 2 * row + 4);
            let here = n == page;
            c.frame(x - 1, y - 1, w + 2, tall + 2, if here { t.accent } else { t.line });
            if here || self.focus && self.at as i32 == n {
                c.frame(x - 2, y - 2, w + 4, tall + 4, t.accent);
            }
            let mut no = Txt::new();
            let _ = write!(no, "{}", n + 1);
            let long = label_width(no.as_str());
            c.label(x + (w - long) / 2, y + tall + 2, no.as_str(), if here { t.accent } else { t.muted });
        }
    }

    fn found(&mut self, c: &Canvas, doc: &Doc, l: Rect, find: &[u8], t: &Tint) {
        // The word, in a field that opens the search.
        let (x, y, w) = (l.0 + 2, l.1 - 26, l.2 - 4);
        c.rect(x, y, w, 21, 0xFFFFFF);
        c.frame(x, y, w, 21, t.line);
        let what = core::str::from_utf8(find).unwrap_or("");
        if what.is_empty() {
            c.label(x + 6, y + 2, tr("Nađi… (Ctrl+F)", "Find… (Ctrl+F)").as_str(), t.muted);
            return;
        }
        let seen = (l.3 / TALL).max(1) as usize;
        let text = doc.text();
        let mut k = 0;
        let n = hits(doc, find, &mut |at, line| {
            let r = k;
            k += 1;
            if r < self.top || r >= self.top + seen {
                return;
            }
            let y = l.1 + (r - self.top) as i32 * TALL;
            if doc.at == at + find.len() {
                c.rect(l.0, y, l.2, TALL, mix(t.accent, t.room, 4));
            }
            let mut no = Txt::new();
            let _ = write!(no, "{}.", r + 1);
            c.label(l.0 + 4, y + 2, no.as_str(), t.muted);
            // Some words before it, it, and the words after.
            let from = at - text[line.0..at].char_indices().rev().nth(13).map_or(at - line.0, |k| at - line.0 - k.0);
            let mut x = l.0 + 8 + label_width(no.as_str());
            let right = l.0 + l.2 - 4;
            for (p, ink) in [(&text[from..at], t.ink), (&text[at..at + find.len()], t.accent)] {
                let p = p.trim_start_matches(['#', '*', ' ', '>']);
                x += cut(c, (x, y + 2), right - x, p, ink);
            }
            let rest = text[at + find.len()..line.1].trim_end_matches(['*', '|', ' ']);
            let mut gone = fits(rest, right - x);
            if gone < rest.len() {
                gone = rest[..gone].rfind(' ').unwrap_or(0);
            }
            c.label(x, y + 2, &rest[..gone], t.ink);
            if gone < rest.len() {
                // The rest of it in a second row.
                cut(c, (l.0 + 8, y + 18), l.2 - 14, rest[gone..].trim_start(), t.ink);
            }
            c.rect(l.0 + 4, y + TALL - 1, l.2 - 8, 1, t.line);
            if self.focus && self.at == r {
                c.frame(l.0, y, l.2, TALL - 1, t.accent);
            }
        });
        self.top = self.top.min(n.saturating_sub(seen));
        let mut words = Txt::new();
        let _ = write!(words, "{}{}", n, if n == HITS { "+" } else { "" });
        let long = label_width(words.as_str());
        c.label(x + w - long - 6, y + 2, words.as_str(), t.muted);
        cut(c, (x + 6, y + 2), w - long - 18, what, t.ink);
        if n == 0 {
            c.label(l.0 + 6, l.1 + 6, tr("Nema te reči.", "Not found.").as_str(), t.muted);
        }
    }
}

fn tab_at(k: usize) -> Rect {
    let (x, y, _, _) = place();
    let long = |k: usize| label_width(tr(TABS[k].1, TABS[k].2).as_str()) + 8;
    (x + 2 + (0..k).map(long).sum::<i32>(), y + 2, long(k), HEAD - 4)
}

fn foot_at(k: usize) -> Rect {
    let (x, y, w, high) = place();
    let wide = (w - 20) / 2;
    (x + 6 + k as i32 * (wide + 6), y + high - FOOT + 4, wide, 22)
}

/// A page's small picture: two in a row.
fn small(p: &neo_page::rich::Paper) -> (i32, i32) {
    let w = (wide() - 9 - 30) / 2;
    (w, (w as i64 * p.h as i64 / p.w.max(1) as i64) as i32)
}
fn spot(all: i32, w: i32, k: i32) -> i32 {
    let gap = (all - 2 * w) / 3;
    gap + k * (w + gap)
}

fn each<'a>(doc: &'a Doc, f: &mut dyn FnMut(usize, usize, u8, &'a str)) {
    let mut n = 0;
    outline::heads(doc.text(), &mut |at, level, words| {
        f(n, at, level, words);
        n += 1;
    });
}

fn heads(doc: &Doc) -> usize {
    let mut n = 0;
    outline::heads(doc.text(), &mut |_, _, _| n += 1);
    n
}

/// The heading the cursor is under.
fn now(doc: &Doc) -> Option<usize> {
    let mut k = None;
    each(doc, &mut |n, at, _, _| {
        if at <= doc.at {
            k = Some(n);
        }
    });
    k
}

/// Every place of `what`: where, and its line; how many, up to `HITS`.
fn hits(doc: &Doc, what: &[u8], f: &mut dyn FnMut(usize, (usize, usize))) -> usize {
    let b = &doc.b[..doc.n];
    let Some(first) = what.first() else { return 0 };
    let (lo, up) = (first.to_ascii_lowercase(), first.to_ascii_uppercase());
    let (mut n, mut k) = (0, 0);
    while n < HITS && k + what.len() <= b.len() {
        if (b[k] == lo || b[k] == up) && b[k..k + what.len()].eq_ignore_ascii_case(what) {
            let s = b[..k].iter().rposition(|c| *c == b'\n').map_or(0, |x| x + 1);
            let e = b[k..].iter().position(|c| *c == b'\n').map_or(b.len(), |x| x + k);
            if doc.text().is_char_boundary(k) && doc.text().is_char_boundary(k + what.len()) && k + what.len() <= e {
                f(k, (s, e));
                n += 1;
            }
            k += what.len();
        } else {
            k += 1;
        }
    }
    n
}

/// How many bytes of `t` fit in `room`.
fn fits(t: &str, room: i32) -> usize {
    let mut long = 0;
    for (k, ch) in t.char_indices() {
        long += label_width(&t[k..k + ch.len_utf8()]);
        if long > room {
            return k;
        }
    }
    t.len()
}

/// A label no longer than `room`; how long it became.
fn cut(c: &Canvas, (x, y): (i32, i32), room: i32, t: &str, ink: u32) -> i32 {
    let n = fits(t, room);
    c.label(x, y, &t[..n], ink);
    label_width(&t[..n])
}

/// A short hint in rows.
fn fold(c: &Canvas, t: &str, (x, y, w): (i32, i32, i32), ink: u32) {
    let (mut t, mut y) = (t, y);
    while !t.is_empty() {
        let mut n = fits(t, w);
        if n < t.len() {
            n = t[..n].rfind(' ').unwrap_or(n.max(1));
        }
        c.label(x, y, &t[..n], ink);
        t = t[n..].trim_start();
        y += 18;
    }
}

/// `QUILL NAV …`.
pub fn dos(shell: &Shell, rest: &str) {
    let mut w = rest.split_whitespace().peekable();
    let Some(first) = w.next() else {
        let state = TABS.iter().find(|t| has(t.0)).map_or(tr("zatvorena", "closed"), |t| tr(t.1, t.2));
        println!("{} {}, {}", tr("Navigacija Pera:", "Quill's navigation:"), state, kept_wide());
        return;
    };
    let is = |w: &str, l: &[&str]| l.iter().any(|x| w.eq_ignore_ascii_case(x));
    let which = match first {
        x if is(x, &["headings", "naslovi", "on", "da"]) => Some(Some(0)),
        x if is(x, &["pages", "strane"]) => Some(Some(1)),
        x if is(x, &["found", "nadjeno", "nađeno"]) => Some(Some(2)),
        x if is(x, &["off", "ne"]) => Some(None),
        _ => None,
    };
    let number = |x: Option<&str>| x.and_then(|x| x.parse::<usize>().ok());
    if let Some(k) = which {
        let mut wide = kept_wide();
        if w.next().is_some_and(|x| is(x, &["wide", "sirina", "širina"])) {
            wide = number(w.next()).map_or(wide, |n| (n as i32).clamp(160, 400));
        }
        keep(k, wide);
        return dos(shell, "");
    }
    // A document: its headings, or a chapter to another place.
    if !w.next().is_some_and(|x| is(x, &["move", "pomeri"])) {
        let Some(mut m) = Moment::new(crate::quillcmd::ROOM) else { return };
        let Some(n) = crate::quillcmd::read(shell, first, &mut m) else { return };
        let mut k = 0;
        outline::heads(core::str::from_utf8(&m[..n]).unwrap_or(""), &mut |_, level, words| {
            k += 1;
            println!("{:3}  {:3$}{}", k, "", words, (level as usize - 1) * 2);
        });
        if k == 0 {
            println!("{}: {}", first, tr("nema naslova.", "no headings."));
        }
        return;
    }
    let what = number(w.next());
    w.next_if(|x| is(x, &["before", "ispred"]));
    let to = w.next();
    let end = to.is_some_and(|x| is(x, &["end", "kraj"]));
    let (Some(k), true) = (what.filter(|k| *k > 0), end || number(to).is_some_and(|n| n > 0)) else {
        println!("QUILL NAV <{}> MOVE 3 BEFORE 1|END", tr("fajl", "file"));
        return crate::scripts::set_rc(10);
    };
    let to = number(to).filter(|_| !end).map(|n| n - 1);
    let mut done = false;
    crate::quillcmd::change(shell, first, |t| {
        let text = core::str::from_utf8(&t.b[..t.n]).unwrap_or("");
        let Some(r) = outline::moved(text, k - 1, to) else { return false };
        let parts = outline::swapped(text, r);
        let Some(mut m) = Moment::new(parts.iter().map(|p| p.len()).sum::<usize>().max(1)) else { return false };
        let mut n = 0;
        for p in parts {
            m[n..n + p.len()].copy_from_slice(p.as_bytes());
            n += p.len();
        }
        done = t.replace(r.0, r.2, &m[..n]);
        done
    });
    if done {
        println!("{}: {}", first, tr("poglavlje je na novom mestu.", "the chapter is in its new place."));
    } else {
        println!(
            "{}: {}",
            first,
            tr("poglavlje je već tu, ili ga nema.", "the chapter is there already, or there is none.")
        );
        crate::scripts::set_rc(5);
    }
}
