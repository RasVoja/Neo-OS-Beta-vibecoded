//! The document on real paper (step 1601): pages of A4 or Letter with
//! margins, letters as wide as their fonts say, paragraphs with their
//! alignment, spacing, indents and tab stops (1603, 1604), styles (1605),
//! tables with merged cells (1606) and pictures with the text beside them
//! (1607). The screen, the PDF and the printer draw from the same rows.
//!
//! All in twips (1/20 of a point). Pages stand one under another with
//! `GAP` between, so a place is one `x`, `y` in the whole document.
//!
//! Inspired by: Word for Windows 2.0's page layout (1991), Final Writer
//! (Amiga, 1993), TeX's hyphenation (1983).

use crate::rich::{Align, Attrs, Border, Paper, Sheet, Side, Stop, Style, Tabs, COLS};
use crate::{
    attrs, blocks, blocks_in, cell_span, letters, md, style_of, Block, Kind, Letter, Look, What, COLOR, OBJECT,
};

/// Between two pages.
pub const GAP: i32 = 360;
/// Tab stops when a paragraph has none of its own.
const EVERY: i32 = 709;
const LONG: usize = 256;
const ROWS: usize = 200;
/// The white around a cell's words.
const PAD: i32 = 80;

/// How a letter is drawn, with the style, the paragraph and the span
/// together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Face {
    pub font: u8,
    /// Half points; smaller already when raised.
    pub half: u16,
    pub bold: bool,
    pub italic: bool,
    pub under: bool,
    pub strike: bool,
    pub raise: i8,
    pub color: u32,
    /// `COLOR | rgb`, 0: none.
    pub mark: u32,
    /// Cyrillic of another language than Serbian: its own italic letters.
    pub other: bool,
}

/// The fonts and pictures the page needs to know about.
pub trait Types {
    fn font(&self, name: &str) -> u8;
    /// How far the next letter is.
    fn wide(&self, face: &Face, ch: char) -> i32;
    /// How much further the second of two letters stands for being next to
    /// the first; mostly less than nothing (step 1687).
    fn near(&self, _face: &Face, _a: char, _z: char) -> i32 {
        0
    }
    /// Over and under the line.
    fn tall(&self, face: &Face) -> (i32, i32);
    /// A picture's width and height in pixels.
    fn picture(&self, _file: &str) -> Option<(i32, i32)> {
        None
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Put {
    pub l: Letter,
    pub x: i32,
    pub w: i32,
    pub face: Face,
}

const NOTHING: Put = Put {
    l: Letter { at: 0, len: 0, ch: ' ', look: crate::lay::PLAIN },
    x: 0,
    w: 0,
    face: Face {
        font: 0,
        half: 0,
        bold: false,
        italic: false,
        under: false,
        strike: false,
        raise: 0,
        color: 0,
        mark: 0,
        other: false,
    },
};

/// One row on the paper.
#[derive(Clone, Copy, Debug)]
pub struct Line<'a> {
    pub block: Block,
    pub style: Style,
    pub first: bool,
    pub last: bool,
    pub page: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// From `y` down to the line the letters stand on.
    pub base: i32,
    pub start: usize,
    /// The cell's box, a picture's, or the paragraph's part of the page.
    pub around: (i32, i32, i32, i32),
    /// The font of the paragraph, for its bullet or number.
    pub face: Face,
    pub border: Border,
    /// The word goes on in the next row: draw `-` at its end.
    pub hyphen: bool,
    pub letters: &'a [Put],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Total {
    pub pages: i32,
    pub rows: u32,
}

/// Where paragraphs go: the left and right edge and how they are set.
#[derive(Clone, Copy)]
struct Set {
    left: i32,
    right: i32,
    first: i32,
    align: Align,
    /// Hundredths.
    line: i32,
    tabs: Tabs,
    /// Where tab stops are counted from.
    zero: i32,
    split: bool,
}

/// How far the pages are laid out where a part of the document begins
/// (`big`): with it the next part is laid out without the ones before it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    pub page: i32,
    y: i32,
    /// A picture with text beside it: side, width, and where it ends.
    beside: Option<(Side, i32, i32)>,
    /// The space under the block before, and what it was.
    below: i32,
    before: Option<What>,
}

impl State {
    pub fn new(paper: &Paper) -> State {
        State { page: 0, y: paper.top, beside: None, below: 0, before: None }
    }
    /// Where the next row goes at the earliest, in the document's twips,
    /// and where nothing before it reaches any more.
    pub fn place(&self, paper: &Paper) -> (i32, i32) {
        let top = self.page * (paper.h + GAP);
        (top + self.y, top + self.beside.map_or(self.y, |b| b.2.max(self.y)))
    }
}

struct Flow<'p, 'a> {
    paper: &'p Paper<'a>,
    page: i32,
    /// On the page, from its top edge.
    y: i32,
    beside: Option<(Side, i32, i32)>,
}

impl Flow<'_, '_> {
    fn bottom(&self) -> i32 {
        self.paper.h - self.paper.bottom
    }
    fn next_page(&mut self) {
        self.page += 1;
        self.y = self.paper.top;
        self.beside = None;
    }
    /// Room for `h`, on this page or the next.
    fn need(&mut self, h: i32) {
        if self.y + h > self.bottom() && self.y > self.paper.top {
            self.next_page();
        }
    }
    fn at(&self) -> i32 {
        self.page * (self.paper.h + GAP) + self.y
    }
    /// What the picture beside takes at the left and right now.
    fn taken(&self) -> (i32, i32) {
        match self.beside {
            Some((s, w, to)) if self.y < to => {
                if s == Side::Left {
                    (w, 0)
                } else {
                    (0, w)
                }
            }
            _ => (0, 0),
        }
    }
}

/// The face of a style with the paragraph's own attributes over it.
fn face_of(a: &Attrs, ty: &dyn Types) -> Face {
    Face {
        font: ty.font(a.font.unwrap_or("")),
        half: a.size.unwrap_or(24),
        bold: a.bold.unwrap_or(false),
        italic: a.italic.unwrap_or(false),
        under: a.under.unwrap_or(false),
        strike: false,
        raise: a.raise.unwrap_or(0),
        color: a.color.unwrap_or(0),
        mark: 0,
        other: false,
    }
}

/// A letter's own look over the paragraph's face. `own` is what the
/// block's kind makes bold already.
fn dress(t: &str, base: &Face, own: Look, code: u8, look: &Look, ty: &dyn Types) -> Face {
    let mut f = *base;
    if own.bold && !look.bold {
        f.bold = false;
    } else if look.bold && !own.bold {
        f.bold = true;
    }
    f.italic ^= look.italic && !base.italic;
    if look.code && !own.code {
        f.font = code;
        f.half = f.half * 9 / 10;
    }
    if look.font.1 > 0 {
        f.font = ty.font(look.font_name(t));
    }
    if look.half > 0 {
        f.half = look.half;
    }
    if look.color & COLOR != 0 {
        f.color = look.color & 0xFFFFFF;
    }
    f.mark = look.mark;
    f.under |= look.under;
    f.strike |= look.strike;
    if look.link {
        f.under = true;
        if look.color & COLOR == 0 {
            f.color = 0x2F6FD0;
        }
    }
    f.raise = if look.note { 1 } else { look.raise };
    if f.raise != 0 {
        f.half = (f.half * 2 / 3).max(8);
    }
    f
}

fn vowel(c: char) -> bool {
    "aeiouаеиоу".contains(c.to_lowercase().next().unwrap_or(c))
}

/// Whether a Serbian word may break before its letter `i`, Latin or
/// Cyrillic: a new syllable begins there, two letters stay on each side,
/// and lj, nj and dž are never cut.
pub fn may_split(w: &dyn Fn(usize) -> Option<char>, i: usize) -> bool {
    let low = |k: usize| w(k).map(|c| c.to_lowercase().next().unwrap_or(c)).filter(|c| c.is_alphabetic());
    let (Some(a), Some(b), Some(c)) = (i.checked_sub(1).and_then(low), low(i), low(i + 1)) else { return false };
    if i < 2 || vowel(b) || !(0..i).any(|k| w(k).is_some_and(vowel)) {
        return false;
    }
    let pair = |a: char, b: char| matches!((a, b), ('l' | 'n', 'j') | ('d', 'ž'));
    if pair(a, b) {
        return false;
    }
    let liquid = |c: char| "rlvjрлвјљњ".contains(c);
    let hard = |c: char| "bpdtgkfhszcčćšžбпдтгкфхсзцчћшж".contains(c);
    // ljubav, sestra: the consonants before a vowel, liquids with the one
    // before them.
    let after = if pair(b, c) { low(i + 2) } else { Some(c) };
    if pair(b, c) {
        return after.is_some_and(vowel);
    }
    if vowel(c) {
        return !(liquid(b) && hard(a) && i > 2);
    }
    hard(b) && liquid(c) && low(i + 2).is_some_and(vowel)
}

fn serbian(t: &str) -> bool {
    t.chars().any(|c| "čćšžđČĆŠŽĐ".contains(c) || ('\u{400}'..'\u{460}').contains(&c))
}

/// Breaks a block's letters into rows; `put` gets each with the space it
/// needs and says where it goes: x, y, page and the width it has there.
struct Rows<'r, 'a> {
    t: &'a str,
    kind: Kind,
    b: &'r Block,
    set: Set,
    face: Face,
    code: u8,
    ty: &'r dyn Types,
}

/// What a row asks of its place.
struct Ask {
    h: i32,
}

impl Rows<'_, '_> {
    /// `room(y)`: how much the row at `y` loses at its left and right.
    /// Rows go to `out` with `y` from 0; the height of all.
    fn run(&self, flow: &mut dyn FnMut(&Ask) -> (i32, i32, i32), out: &mut dyn FnMut(&Line)) -> i32 {
        let own = self.b.what.look();
        let mut row = [NOTHING; LONG];
        let mut n = 0usize;
        let mut tall = 0;
        let mut first = true;
        let mut start = self.b.inner.0;
        let mut at_x = 0;
        let mut break_at = 0usize;
        // The tab letters after which text is pushed back, and its stop.
        let mut tab: Option<(usize, Stop)> = None;
        let wide = |first: bool| self.set.right - self.set.left - if first { self.set.first } else { 0 };
        // A probe of the first row's place gives what the picture takes.
        let probe = Ask { h: 0 };
        let mut lost = flow(&probe);
        let mut send =
            |ps: &mut [Put], start: usize, first: bool, last: bool, hyphen: bool, lost: &mut (i32, i32, i32)| {
                let (mut up, mut down) = self.ty.tall(&self.face);
                for (k, p) in ps.iter().enumerate().filter(|p| p.1.l.ch != '\n') {
                    let (u, d) = self.ty.tall(&p.face);
                    let lift = lift(&p.face);
                    // An empty paragraph has its own height, others their letters'.
                    if k == 0 {
                        (up, down) = (0, 0);
                    }
                    (up, down) = (up.max(u + lift), down.max(d - lift));
                }
                let h = (up + down) * self.set.line / 100;
                let base = up + (h - up - down) / 2;
                let place = flow(&Ask { h: h.max(1) });
                // What it lost was known before its letters were counted.
                let (l, r) = (lost.0, lost.1);
                let (x, w) = (self.set.left + l + if first { self.set.first } else { 0 }, wide(first) - l - r);
                let inked = ps.iter().rposition(|p| p.l.ch != ' ' && p.l.ch != '\n').map_or(0, |k| k + 1);
                let used: i32 =
                    ps[..inked].iter().map(|p| p.w).sum::<i32>() + if hyphen { self.dash(&ps[..inked]) } else { 0 };
                let slack = (w - used).max(0);
                let full = !last && ps.last().is_none_or(|p| p.l.ch != '\n');
                let mut at = x;
                let from = ps[..inked].iter().rposition(|p| p.l.ch == '\t').map_or(0, |k| k + 1);
                let gaps = ps[from..inked].iter().filter(|p| p.l.ch == ' ').count() as i32;
                match self.set.align {
                    Align::Center => at += slack / 2,
                    Align::Right => at += slack,
                    Align::Justify if full && gaps > 0 => {
                        let mut k = 0;
                        for p in ps[from..inked].iter_mut().filter(|p| p.l.ch == ' ') {
                            p.w += slack * (k + 1) / gaps - slack * k / gaps;
                            k += 1;
                        }
                    }
                    _ => {}
                }
                let x = if ps.is_empty() { at } else { x };
                for p in ps.iter_mut() {
                    p.x = at;
                    at += p.w;
                }
                out(&Line {
                    block: *self.b,
                    style: Style::Normal,
                    first,
                    last,
                    page: 0,
                    x,
                    y: place.2,
                    w,
                    h,
                    base,
                    start,
                    around: (self.set.left, place.2, self.set.right - self.set.left, h),
                    face: self.face,
                    border: Border::Full,
                    hyphen,
                    letters: ps,
                });
                tall += h;
                *lost = flow(&probe);
            };
        let split = self.set.split;
        letters(self.t, self.kind, self.b, &mut |l| {
            let face = dress(self.t, &self.face, own, self.code, &l.look, self.ty);
            let mut w = match l.ch {
                '\n' => 0,
                OBJECT => 720,
                '\t' => {
                    let from = self.set.left + lost.0 + if first { self.set.first } else { 0 } + at_x - self.set.zero;
                    let stop = self.set.tabs.list().iter().find(|s| s.0 as i32 > from + 20);
                    // Past its own stops, or none: every 1.25 cm.
                    let (x, s) = stop.map_or(((from / EVERY + 1) * EVERY, Stop::Left), |s| (s.0 as i32, s.1));
                    tab = (s != Stop::Left).then_some((n, s));
                    x - from
                }
                c => self.ty.wide(&face, c),
            };
            loop {
                let over = at_x + w > wide(first) - lost.0 - lost.1 && !matches!(l.ch, ' ' | '\n') && tab.is_none();
                if n == 0 || !(over || n == LONG) {
                    break;
                }
                let mut cut = if break_at > 0 { break_at } else { n };
                let mut hyphen = false;
                if split && over && l.ch.is_alphabetic() {
                    let word = |k: usize| {
                        if break_at + k == n {
                            Some(l.ch)
                        } else {
                            row[..n].get(break_at + k).map(|p| p.l.ch)
                        }
                    };
                    let room = wide(first) - lost.0 - lost.1;
                    let mut x: i32 = row[..break_at].iter().map(|p| p.w).sum();
                    for k in break_at + 1..n {
                        x += row[k - 1].w;
                        if x + self.dash(&row[..k]) <= room && may_split(&word, k - break_at) {
                            (cut, hyphen) = (k, true);
                        }
                    }
                }
                let next = row[cut - 1].l.at + row[cut - 1].l.len;
                send(&mut row[..cut], start, first, false, hyphen, &mut lost);
                first = false;
                start = next;
                row.copy_within(cut..n, 0);
                n -= cut;
                break_at = 0;
                tab = None;
                at_x = row[..n].iter().map(|p| p.w).sum();
            }
            if let Some((k, s)) = tab.filter(|t| t.0 < n && l.ch != '\n') {
                // The text goes back over the tab: all of it, or half.
                let take = if s == Stop::Right { w } else { (w + 1) / 2 }.min(row[k].w - 40).max(0);
                row[k].w -= take;
                at_x -= take;
                if row[k].w <= 40 {
                    tab = None;
                }
            }
            if l.ch == '\n' {
                w = 0;
            }
            if n > 0 && tab.is_none() && row[n - 1].face == face && joins(row[n - 1].l.ch) && joins(l.ch) {
                let k = self.ty.near(&face, row[n - 1].l.ch, l.ch);
                row[n - 1].w += k;
                at_x += k;
            }
            row[n] = Put { l: *l, x: 0, w, face };
            n += 1;
            at_x += w;
            if matches!(l.ch, ' ' | '-' | '–' | '\t') {
                break_at = n;
            }
            if l.ch == '\n' {
                send(&mut row[..n], start, first, false, false, &mut lost);
                first = false;
                start = l.at + l.len;
                (n, at_x, break_at, tab) = (0, 0, 0, None);
            }
        });
        send(&mut row[..n], start, first, true, false, &mut lost);
        tall
    }

    fn dash(&self, ps: &[Put]) -> i32 {
        self.ty.wide(ps.last().map_or(&self.face, |p| &p.face), '-')
    }
}

/// Letters that are set by pairs: no spaces, tabs or pictures.
fn joins(ch: char) -> bool {
    !matches!(ch, ' ' | '\t' | '\n' | '\u{A0}' | OBJECT)
}

/// Whether a paragraph's Cyrillic is another language's: it has a letter
/// Serbian and Macedonian do not write.
pub fn other_cyrillic(t: &str) -> bool {
    t.as_bytes().iter().any(|b| matches!(b, 0xD0..=0xD2))
        && t.chars().any(|c| matches!(c, 'й' | 'щ'..='я' | 'Й' | 'Щ'..='Я' | 'ё' | 'Ё' | 'є' | 'і' | 'ї' | 'ґ' | 'ў'))
}

/// How far a raised letter goes up (down when negative).
pub fn lift(f: &Face) -> i32 {
    match f.raise {
        1 => f.half as i32 * 5,
        -1 => -(f.half as i32) * 2,
        _ => 0,
    }
}

/// A table as it will be: where its text is, columns, rows.
#[derive(Clone, Copy)]
struct Table {
    cols: [i32; COLS],
    n: usize,
    rows: [i32; ROWS],
    align: [Align; COLS],
    border: Border,
}

/// Lays `t` out on paper; every row goes to `f` in the text's order.
pub fn lay(t: &str, kind: Kind, paper: &Paper, sheet: &Sheet, ty: &dyn Types, f: &mut dyn FnMut(&Line)) -> Total {
    let mut st = State::new(paper);
    let rows = lay_in(t, kind, (0, t.len()), &mut st, &Dressed { paper, sheet, ty }, f);
    Total { pages: st.page + 1, rows }
}

/// What a document is laid out with.
#[derive(Clone, Copy)]
pub struct Dressed<'d, 'a> {
    pub paper: &'d Paper<'a>,
    pub sheet: &'d Sheet<'a>,
    pub ty: &'d dyn Types,
}

/// Lays one part of the document out, from `st` on, which then says where
/// the next part goes; the rows it has.
pub fn lay_in(t: &str, kind: Kind, r: (usize, usize), st: &mut State, with: &Dressed, f: &mut dyn FnMut(&Line)) -> u32 {
    let Dressed { paper, sheet, ty } = *with;
    let mut flow = Flow { paper, page: st.page, y: st.y, beside: st.beside };
    let mut total = Total { pages: 1, rows: 0 };
    let code = ty.font(sheet.get(Style::Code).font.unwrap_or(""));
    let (x0, x1) = (paper.left, paper.left + paper.wide());
    let mut table: Option<Table> = None;
    let mut row_y = 0;
    let mut row_now = u16::MAX;
    let (mut below, mut before) = (st.below, st.before);
    blocks_in(t, kind, r, &mut |b| {
        let own = attrs(t, kind, b);
        let style = style_of(t, kind, b);
        let normal = *sheet.get(Style::Normal);
        let a = normal.over(sheet.get(style));
        // A style's space over it is its own, the text's is not added.
        let a = Attrs { before: sheet.get(style).before.or(normal.before), page: false, ..a };
        let a = if matches!(b.what, What::Cell { .. }) { a } else { a.over(&own) };
        let mut face = face_of(&a, ty);
        face.other = other_cyrillic(t.get(b.inner.0..b.inner.1).unwrap_or(""));
        let line = a.line.unwrap_or(115) as i32;
        let set = Set {
            left: x0,
            right: x1,
            first: 0,
            align: Align::Left,
            line,
            tabs: a.tabs.unwrap_or_default(),
            zero: x0,
            split: false,
        };
        if let What::Cell { row, col, head } = b.what {
            if row == 0 && col == 0 {
                flow.y += below;
                table = Some(measure(t, kind, b, &own, x1 - x0, &set, &face, code, ty));
                (row_y, row_now) = (flow.y, 0);
                if flow.beside.is_some_and(|s| s.2 > flow.y) {
                    flow.y = flow.beside.map_or(flow.y, |s| s.2);
                    row_y = flow.y;
                }
                flow.need(table.map_or(0, |t| t.rows[0]));
                row_y = flow.y.min(row_y.max(flow.y));
            }
            let Some(tb) = &table else { return };
            while row_now < row {
                flow.y = row_y + tb.rows[(row_now as usize).min(ROWS - 1)];
                row_now += 1;
                flow.need(tb.rows[(row_now as usize).min(ROWS - 1)]);
                row_y = flow.y;
            }
            let k = (col as usize).min(COLS - 1);
            let (span, down) = if kind == Kind::Md { cell_span(t, b) } else { (1, 1) };
            let x: i32 = x0 + tb.cols[..k].iter().sum::<i32>();
            let w: i32 = tb.cols[k..(k + span as usize).min(COLS)].iter().sum();
            let h: i32 = (0..down as usize).map(|r| tb.rows[(row as usize + r).min(ROWS - 1)]).sum();
            let top = flow.page * (paper.h + GAP) + row_y;
            let set = Set {
                left: x + PAD,
                right: x + (w - PAD).max(PAD + 200),
                align: tb.align[k],
                line: line.min(115),
                zero: x + PAD,
                ..set
            };
            let face = Face { bold: face.bold || head, ..face };
            let mut y = top + PAD / 2;
            let rows = Rows { t, kind, b, set, face, code, ty };
            let mut down = |ask: &Ask| {
                y += ask.h;
                (0, 0, y - ask.h)
            };
            rows.run(&mut down, &mut |l| {
                total.rows += 1;
                f(&Line { style, page: flow.page, around: (x, top, w, h), border: tb.border, ..*l });
            });
            flow.y = row_y + tb.rows[(row as usize).min(ROWS - 1)];
            below = 120;
            before = Some(b.what);
            return;
        }
        table = None;
        if own.page && (flow.y > paper.top || flow.page > 0 || before.is_some()) && before.is_some() {
            flow.next_page();
            below = 0;
        }
        let item = |w: What| matches!(w, What::Item { .. });
        let tight = before.is_some_and(|p| item(p) && item(b.what) || p == What::Code && b.what == What::Code);
        let (mut over, mut under) = (a.before.unwrap_or(0).max(0) as i32, a.after.unwrap_or(0).max(0) as i32);
        if b.what == What::Empty {
            (over, under) = (0, 0);
        }
        // Side by side items stay together; a page has no space at its top.
        flow.y += if tight { below.min(40) } else { below + over };
        if flow.y <= paper.top + over && before.is_some() && flow.page > 0 {
            flow.y = paper.top;
        }
        if before.is_none() {
            flow.y = paper.top;
        }
        let place = |flow: &Flow| flow.page * (paper.h + GAP) + flow.y;
        let simple =
            |flow: &Flow, h: i32, around: (i32, i32, i32, i32), total: &mut Total, f: &mut dyn FnMut(&Line)| {
                total.rows += 1;
                crate::letters(t, kind, b, &mut |l| {
                    f(&Line {
                        block: *b,
                        style,
                        first: true,
                        last: true,
                        page: flow.page,
                        x: around.0,
                        y: around.1,
                        w: around.2,
                        h,
                        base: h,
                        start: b.outer.0,
                        around,
                        face,
                        border: Border::Full,
                        hyphen: false,
                        letters: &[Put { l: *l, x: around.0, w: around.2, face }],
                    });
                });
            };
        match b.what {
            What::Picture => {
                let (file, words) = crate::picture(t, kind, b);
                let (pw, ph) = ty.picture(file).filter(|p| p.0 > 0 && p.1 > 0).unwrap_or((320, 180));
                let side = a.side.unwrap_or(Side::Line);
                let most = if side == Side::Line { x1 - x0 } else { (x1 - x0) * 2 / 3 };
                let tallest = paper.tall() - 400;
                let mut w = own.width.map_or(pw * 15, |w| w as i32).clamp(300, most);
                let mut h = (w as i64 * ph as i64 / pw as i64) as i32;
                if h > tallest {
                    (w, h) = ((w as i64 * tallest as i64 / h as i64) as i32, tallest);
                }
                let all = h.max(120) + if words.is_empty() { 0 } else { CAPTION };
                if let Some((_, _, to)) = flow.beside.filter(|s| s.2 > flow.y) {
                    flow.y = to;
                }
                flow.need(all);
                let x = match (side, own.align) {
                    (Side::Left, _) | (Side::Line, Some(Align::Left)) => x0,
                    (Side::Right, _) | (Side::Line, Some(Align::Right)) => x1 - w,
                    _ => x0 + (x1 - x0 - w) / 2,
                };
                simple(&flow, all, (x, place(&flow), w, all), &mut total, f);
                if side == Side::Line {
                    flow.y += all;
                } else {
                    flow.beside = Some((side, w + 200, flow.y + all + 60));
                    under = 0;
                }
            }
            What::Rule | What::Box => {
                let h = if b.what == What::Rule { 240 } else { 320 };
                flow.need(h);
                simple(&flow, h, (x0, place(&flow), x1 - x0, h), &mut total, f);
                flow.y += h;
            }
            _ => {
                let deep = if let What::Item { depth, .. } = b.what { 400 * (depth as i32 + 1) } else { 0 };
                let left = x0 + deep + a.left.unwrap_or(0) as i32;
                let left = left.clamp(0, x1 - 1000);
                let set = Set {
                    left,
                    right: (x1 - a.right.unwrap_or(0) as i32).clamp(left + 800, paper.w),
                    first: if item(b.what) { 0 } else { (a.first.unwrap_or(0) as i32).max(-left) },
                    align: a.align.unwrap_or(Align::Left),
                    split: a.align == Some(Align::Justify) && serbian(&t[b.inner.0..b.inner.1.max(b.inner.0)]),
                    ..set
                };
                let rows = Rows { t, kind, b, set, face, code, ty };
                // A heading stays with two rows of what follows.
                let keep = if matches!(b.what, What::Head(_)) { 700 } else { 0 };
                let flow = core::cell::RefCell::new(&mut flow);
                rows.run(
                    &mut |ask| {
                        let mut fl = flow.borrow_mut();
                        let (l, r) = fl.taken();
                        if ask.h == 0 {
                            return (l, r, 0);
                        }
                        fl.need(ask.h + keep);
                        let y = fl.at();
                        fl.y += ask.h;
                        (l, r, y)
                    },
                    &mut |l| {
                        total.rows += 1;
                        let page = flow.borrow().page;
                        f(&Line { style, page, ..*l });
                    },
                );
            }
        }
        below = under;
        before = Some(b.what);
    });
    let beside = flow.beside.filter(|b| b.2 > flow.y);
    *st = State { page: flow.page, y: flow.y, beside, below, before };
    total.rows
}

/// A picture's words under it.
pub const CAPTION: i32 = 300;

#[allow(clippy::too_many_arguments)]
fn measure(
    all: &str,
    kind: Kind,
    first: &Block,
    own: &Attrs,
    wide: i32,
    set: &Set,
    face: &Face,
    code: u8,
    ty: &dyn Types,
) -> Table {
    let (at, end) = crate::lay::around(all, kind, first.outer.0);
    let t = &all[at..end];
    let mut tb = Table {
        cols: [0; COLS],
        n: 0,
        rows: [0; ROWS],
        align: [Align::Left; COLS],
        border: own.border.unwrap_or(Border::Full),
    };
    let look = What::Cell { row: 0, col: 0, head: true }.look();
    blocks(t, kind, &mut |b| {
        let What::Cell { col, head, .. } = b.what else { return };
        let k = (col as usize).min(COLS - 1);
        let span = if kind == Kind::Md { cell_span(t, b).0 as usize } else { 1 };
        tb.n = tb.n.max((k + span).min(COLS));
        let mut w = 0;
        letters(t, kind, b, &mut |l| {
            let f =
                dress(t, &Face { bold: head, ..*face }, if head { look } else { Look::default() }, code, &l.look, ty);
            w += ty.wide(&f, if l.ch == OBJECT { 'M' } else { l.ch });
        });
        if span == 1 {
            tb.cols[k] = tb.cols[k].max(w + 2 * PAD + 40);
        }
    });
    if own.ncols > 0 {
        // The widths the table was given; new columns share what is left.
        for (k, c) in tb.cols[..tb.n].iter_mut().enumerate() {
            *c = if k < own.ncols as usize { (own.cols[k] as i32).max(300) } else { 1400 };
        }
        let sum: i32 = tb.cols[..tb.n].iter().sum();
        if sum > wide {
            for c in tb.cols[..tb.n].iter_mut() {
                *c = *c * wide / sum;
            }
        }
    } else {
        // As wide as the page, by the words in each; short ones get room.
        let floor = wide / tb.n.max(1) as i32 / 2;
        for c in tb.cols[..tb.n].iter_mut() {
            *c = (*c).clamp(floor, wide);
        }
        let sum: i32 = tb.cols[..tb.n].iter().sum::<i32>().max(1);
        let mut done = 0;
        let mut acc = 0;
        for c in tb.cols[..tb.n].iter_mut() {
            acc += *c;
            let upto = (acc as i64 * wide as i64 / sum as i64) as i32;
            *c = upto - done;
            done = upto;
        }
    }
    if let Some(r) = t.lines().nth(1).filter(|_| kind == Kind::Md) {
        for (k, c) in r.trim().trim_start_matches('|').split('|').take(COLS).enumerate() {
            let c = c.trim();
            tb.align[k] = match (c.starts_with(':'), c.len() > 1 && c.ends_with(':')) {
                (true, true) => Align::Center,
                (false, true) => Align::Right,
                _ => Align::Left,
            };
        }
    }
    // Rows as high as their highest cell; a cell over more rows makes the
    // last of them higher when it must.
    for pass in 0..2 {
        blocks(t, kind, &mut |b| {
            let What::Cell { row, col, head } = b.what else { return };
            let k = (col as usize).min(COLS - 1);
            let (span, down) = if kind == Kind::Md { cell_span(t, b) } else { (1, 1) };
            if (down > 1) != (pass == 1) || row as usize + down as usize > ROWS {
                return;
            }
            let w: i32 = tb.cols[k..(k + span as usize).min(COLS)].iter().sum();
            let set = Set { left: PAD, right: (w - PAD).max(PAD + 200), line: set.line.min(115), ..*set };
            let rows = Rows { t, kind, b, set, face: Face { bold: face.bold || head, ..*face }, code, ty };
            let h = rows.run(&mut |_| (0, 0, 0), &mut |_| {}) + PAD;
            let r = row as usize;
            let have: i32 = tb.rows[r..r + down as usize].iter().sum();
            if h > have {
                tb.rows[r + down as usize - 1] += h - have;
            }
        });
    }
    tb
}

/// The columns of the table around `at`, in twips, for dragging them.
pub fn columns(t: &str, at: usize, paper: &Paper, sheet: &Sheet, ty: &dyn Types) -> Option<([i32; COLS], usize)> {
    let start = md::table_start(t, at);
    let b = crate::block_at(t, Kind::Md, start + 2);
    let What::Cell { .. } = b.what else { return None };
    let own = attrs(t, Kind::Md, &b);
    let a = sheet.get(Style::Normal);
    let set = Set {
        left: 0,
        right: 0,
        first: 0,
        align: Align::Left,
        line: 115,
        tabs: Tabs::default(),
        zero: 0,
        split: false,
    };
    let tb = measure(t, Kind::Md, &b, &own, paper.wide(), &set, &face_of(a, ty), 0, ty);
    Some((tb.cols, tb.n))
}

// ------------------------------------------------ the cursor on the paper

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Caret {
    pub at: usize,
    pub x: i32,
    pub y: i32,
    pub h: i32,
    pub page: i32,
}

fn stops(r: &Line, f: &mut dyn FnMut(Caret)) {
    let at = |at: usize, x: i32| Caret { at, x, y: r.y, h: r.h, page: r.page };
    f(at(r.start, r.letters.first().map_or(r.x, |p| p.x)));
    for (k, p) in r.letters.iter().enumerate() {
        if k + 1 < r.letters.len() || r.last {
            f(at(p.l.at + p.l.len, p.x + p.w));
        }
    }
}

/// Rows as `lay` gives them, for any page the caller has set up.
pub type Layout<'l> = &'l dyn Fn(&mut dyn FnMut(&Line)) -> Total;

pub fn caret(lay: Layout, at: usize) -> (Caret, Total) {
    let mut found: Option<Caret> = None;
    let total = lay(&mut |r| {
        stops(r, &mut |c| {
            if found.is_none() || c.at <= at {
                found = Some(c);
            }
        })
    });
    (found.unwrap_or_default(), total)
}

pub fn hit(lay: Layout, x: i32, y: i32) -> usize {
    let mut best = (i32::MAX, i32::MAX, 0usize);
    lay(&mut |r| {
        let (ax, ay, aw, ah) = r.around;
        let far = |v: i32, a: i32, n: i32| if v < a { a - v } else { (v - a - n + 1).max(0) };
        let dy = (far(y, r.y, r.h) / 20).saturating_add(far(y, ay, ah).min(100_000) * 20);
        let dx = far(x, ax, aw);
        if (dy, dx) < (best.0, best.1) {
            let mut near = (i32::MAX, r.start);
            stops(r, &mut |c| {
                if (c.x - x).abs() < near.0 {
                    near = ((c.x - x).abs(), c.at);
                }
            });
            best = (dy, dx, near.1);
        }
    });
    best.2
}

pub fn up_down(lay: Layout, at: usize, x: i32, up: bool) -> usize {
    let c = caret(lay, at).0;
    let mut line: Option<(i32, i32)> = None;
    lay(&mut |r| {
        let good = if up { r.y + r.h <= c.y } else { r.y >= c.y + c.h };
        if good && line.is_none_or(|l| if up { r.y > l.0 } else { r.y < l.0 }) {
            line = Some((r.y, r.h));
        }
    });
    line.map_or(at, |(y, h)| hit(lay, x, y + h / 2))
}

/// The start or the end of the cursor's row.
pub fn home_end(lay: Layout, at: usize, end: bool) -> usize {
    let c = caret(lay, at).0;
    let mut to = at;
    lay(&mut |r| {
        if r.y != c.y {
            return;
        }
        let mut mine = false;
        let (mut a, mut z) = (r.start, r.start);
        stops(r, &mut |s| {
            mine |= s.at == c.at;
            a = a.min(s.at);
            z = z.max(s.at);
        });
        if mine {
            to = if end { z } else { a };
        }
    });
    to
}

/// A header or footer with `{page}`, `{pages}` and `{title}` filled in.
pub fn fill(what: &str, page: i32, pages: i32, title: &str, f: &mut dyn FnMut(&str)) {
    let mut rest = what;
    while let Some(k) = rest.find('{') {
        f(&rest[..k]);
        rest = &rest[k..];
        let word = ["{page}", "{pages}", "{title}"].into_iter().find(|w| rest.starts_with(w));
        match word {
            Some("{page}") => crate::rich::number(page as u32, f),
            Some("{pages}") => crate::rich::number(pages as u32, f),
            Some("{title}") => f(title),
            _ => {
                f("{");
                rest = &rest[1..];
                continue;
            }
        }
        rest = &rest[word.map_or(1, str::len)..];
    }
    f(rest);
}
