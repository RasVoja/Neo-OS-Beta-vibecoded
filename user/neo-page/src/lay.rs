//! The page: blocks broken into rows, and the cursor on them.

use crate::{blocks, blocks_in, letters, Block, Kind, Letter, What, OBJECT};

/// A letter with its place: from the row's own left edge is not needed,
/// `x` counts from the page's.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub l: Letter,
    pub x: i32,
    pub w: i32,
}

/// A row of letters. `start` is the cursor's place before the first one.
#[derive(Clone, Copy, Debug)]
pub struct Row<'a> {
    pub block: Block,
    /// The block's number from 0, and whether this is its first and last row.
    pub index: usize,
    pub first: bool,
    pub last: bool,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub start: usize,
    /// The box around it: a table's cell or the whole width.
    pub around: (i32, i32, i32, i32),
    pub letters: &'a [Placed],
}

pub(crate) const PLAIN: crate::Look = crate::Look {
    bold: false,
    italic: false,
    code: false,
    link: false,
    strike: false,
    note: false,
    size: 0,
    under: false,
    raise: 0,
    half: 0,
    color: 0,
    mark: 0,
    font: (0, 0),
};

/// Letters in a row, at most; a longer one breaks here.
const LONG: usize = 256;
const COLS: usize = 12;
/// How high a picture is on the page.
pub const PICTURE: i32 = 132;

/// How wide a letter is.
pub type Width<'a> = &'a dyn Fn(&Letter) -> i32;

/// Breaks one block into rows of `w` pixels; the height.
fn rows(
    t: &str,
    kind: Kind,
    b: &Block,
    index: usize,
    (x, y, w): (i32, i32, i32),
    width: Width,
    f: &mut dyn FnMut(&Row),
) -> i32 {
    let line = match b.what {
        What::Head(_) => b.what.size() as i32 + 4,
        What::Picture => PICTURE,
        What::Rule => 14,
        What::Box => 24,
        _ => 20,
    };
    const NONE: Placed = Placed { l: Letter { at: 0, len: 0, ch: ' ', look: PLAIN }, x: 0, w: 0 };
    let mut row = [NONE; LONG];
    let (mut n, mut at_x, mut at_y) = (0usize, 0, y);
    // Where the row may break: letters before it, and their width.
    let mut break_at = 0usize;
    let mut first = true;
    let begin = if b.what.is_object() { b.outer.0 } else { b.inner.0 };
    let mut start = begin;
    let mut send = |ls: &[Placed], start: usize, at_y: i32, first: bool, last: bool| {
        f(&Row {
            block: *b,
            index,
            first,
            last,
            x,
            y: at_y,
            w,
            h: line,
            start,
            around: (x, at_y, w, line),
            letters: ls,
        });
    };
    letters(t, kind, b, &mut |l| {
        let wide = if l.ch == '\n' {
            0
        } else if l.ch == OBJECT {
            w
        } else {
            width(l)
        };
        // A space may hang over the edge; anything else goes down.
        while n > 0 && (at_x + wide > w && l.ch != ' ' && l.ch != '\n' || n == LONG) {
            let cut = if break_at > 0 { break_at } else { n };
            send(&row[..cut], start, at_y, first, false);
            first = false;
            start = row[cut - 1].l.at + row[cut - 1].l.len;
            row.copy_within(cut..n, 0);
            n -= cut;
            break_at = 0;
            at_y += line;
            at_x = x;
            for p in row[..n].iter_mut() {
                p.x = at_x;
                at_x += p.w;
            }
            at_x -= x;
        }
        row[n] = Placed { l: *l, x: x + at_x, w: wide };
        n += 1;
        at_x += wide;
        if l.ch == ' ' || l.ch == '-' {
            break_at = n;
        }
        if l.ch == '\n' {
            send(&row[..n], start, at_y, first, false);
            first = false;
            start = l.at + l.len;
            (n, at_x, break_at) = (0, 0, 0);
            at_y += line;
        }
    });
    send(&row[..n], start, at_y, first, true);
    at_y + line - y
}

/// The space above a block that follows `before`.
fn above(before: Option<What>, what: What) -> i32 {
    let Some(before) = before else { return 0 };
    match (before, what) {
        (What::Item { .. }, What::Item { .. }) => 2,
        (What::Cell { .. }, What::Cell { .. }) => 0,
        (What::Empty, _) | (_, What::Empty) => 0,
        (_, What::Head(1)) => 16,
        (_, What::Head(_)) => 14,
        (What::Head(_), _) => 4,
        (What::Quote, What::Quote) => 6,
        _ => 10,
    }
}

/// Lays `text` on a page `page` pixels wide; each row goes to `f` in the
/// order of the text. The whole height.
pub fn lay(text: &str, kind: Kind, page: i32, width: Width, f: &mut dyn FnMut(&Row)) -> i32 {
    let mut st = State::default();
    lay_in(text, kind, (0, text.len()), &mut st, page, width, f);
    st.y
}

/// How far down the draft is where a part of the document begins.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct State {
    pub y: i32,
    pub before: Option<What>,
}

/// Lays one part of the document out, from `st` on; `Row::index` counts
/// from the part's start.
pub fn lay_in(
    text: &str,
    kind: Kind,
    r: (usize, usize),
    st: &mut State,
    page: i32,
    width: Width,
    f: &mut dyn FnMut(&Row),
) {
    let State { mut y, mut before } = *st;
    let mut index = 0;
    // A table's columns, and the row of cells being laid.
    let mut cols = [0i32; COLS];
    let mut count = 0usize;
    let (mut row_y, mut row_h) = (0, 0);
    let mut table = (0, text.len());
    blocks_in(text, kind, r, &mut |b| {
        if let What::Cell { row, col, .. } = b.what {
            if col == 0 {
                if row == 0 {
                    y += above(before, b.what);
                    // The table starts: its columns by their longest words.
                    table = around(text, kind, b.outer.0);
                    let t = &text[table.0..table.1];
                    (cols, count) = columns(t, kind, b.outer.0 - table.0, page, width);
                } else {
                    y = row_y + row_h;
                }
                row_y = y;
                row_h = row_height(&text[table.0..table.1], kind, b.outer.0 - table.0, row, &cols, width);
            }
            let k = (col as usize).min(COLS - 1);
            if k < count {
                let x: i32 = cols[..k].iter().sum();
                rows(text, kind, b, index, (x + 6, row_y + 3, cols[k] - 12), width, &mut |r| {
                    f(&Row { around: (x, row_y, cols[k], row_h), ..*r });
                });
            }
            y = row_y + row_h;
        } else {
            y += above(before, b.what);
            let (left, right) = match b.what {
                What::Item { depth, .. } => (24 + 24 * depth as i32, 0),
                What::Quote => (18, 0),
                What::Code => (10, 10),
                _ => (0, 0),
            };
            let pad = if b.what == What::Code { 6 } else { 0 };
            y += pad;
            y += rows(text, kind, b, index, (left, y, page - left - right), width, f);
            y += pad;
        }
        before = Some(b.what);
        index += 1;
    });
    *st = State { y, before };
}

/// The part of the text that holds the table whose first cell begins at
/// `from`, so its sizes need not read the whole document.
pub(crate) fn around(t: &str, kind: Kind, from: usize) -> (usize, usize) {
    let all = (0, t.len());
    match kind {
        Kind::Md => {
            let start = t[..from].rfind('\n').map_or(0, |k| k + 1);
            let mut end = start;
            while end < t.len() && t[end..].trim_start_matches(' ').starts_with('|') {
                end = t[end..].find('\n').map_or(t.len(), |k| end + k + 1);
            }
            (start, end)
        }
        Kind::Html => {
            let start = t[..from].rfind("<table");
            let end = t[from..].find("</table>").map(|k| from + k + 8);
            match (start, end) {
                // A table inside a table: the whole text says which row.
                (Some(a), Some(e)) if !t[from..e].contains("<table") && !t[a..from].contains("</table") => (a, e),
                _ => all,
            }
        }
    }
}

/// The table that begins at `from`: how wide each column is.
fn columns(t: &str, kind: Kind, from: usize, page: i32, width: Width) -> ([i32; COLS], usize) {
    let mut cols = [0i32; COLS];
    let mut count = 0usize;
    let mut state = 0;
    blocks(t, kind, &mut |b| {
        let What::Cell { row, col, .. } = b.what else {
            state = if state == 1 { 2 } else { state };
            return;
        };
        if b.outer.0 == from {
            state = 1;
        } else if row == 0 && col == 0 && state == 1 {
            state = 2;
        }
        if state != 1 {
            return;
        }
        let k = (col as usize).min(COLS - 1);
        count = count.max(k + 1);
        let mut wide = 0;
        letters(t, kind, b, &mut |l| wide += if l.ch == OBJECT { 40 } else { width(l) });
        cols[k] = cols[k].max(wide + 14);
    });
    let all: i32 = cols[..count].iter().map(|c| (*c).max(36)).sum();
    for c in cols[..count].iter_mut() {
        *c = (*c).max(36);
        if all > page {
            *c = (*c * page / all).max(28);
        }
    }
    (cols, count)
}

/// The height of the table's row whose first cell begins at `from`.
fn row_height(t: &str, kind: Kind, from: usize, row: u16, cols: &[i32; COLS], width: Width) -> i32 {
    let mut h = 0;
    let mut on = false;
    blocks(t, kind, &mut |b| {
        let mine = matches!(b.what, What::Cell { row: r, .. } if r == row);
        on = mine && (on || b.outer.0 == from);
        if let (true, What::Cell { col, .. }) = (on, b.what) {
            let w = cols[(col as usize).min(COLS - 1)] - 12;
            h = h.max(rows(t, kind, b, 0, (0, 0, w), width, &mut |_| {}));
        }
    });
    h + 6
}

pub fn height(text: &str, kind: Kind, page: i32, width: Width) -> i32 {
    lay(text, kind, page, width, &mut |_| {})
}

/// The cursor's place on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Caret {
    /// The place in the text it is drawn at (an end of a letter).
    pub at: usize,
    pub x: i32,
    pub y: i32,
    pub h: i32,
}

/// The places of a row, in order: before its first letter and after each.
/// A new line's own end belongs to the next row.
fn stops(r: &Row, f: &mut dyn FnMut(Caret)) {
    f(Caret { at: r.start, x: r.letters.first().map_or(r.x, |p| p.x), y: r.y, h: r.h });
    for (k, p) in r.letters.iter().enumerate() {
        // The last letter of a row that goes on: its end is the start of
        // the next row.
        let last = k + 1 == r.letters.len() && !r.last;
        if !last {
            f(Caret { at: p.l.at + p.l.len, x: p.x + p.w, y: r.y, h: r.h });
        }
    }
}

/// Rows of the part of the document a question is about; back comes the
/// height.
pub type Layout<'l> = &'l dyn Fn(&mut dyn FnMut(&Row)) -> i32;

/// Where the cursor at `at` is drawn: the last place not after it.
pub fn caret(text: &str, kind: Kind, page: i32, width: Width, at: usize) -> Caret {
    caret_and_height(text, kind, page, width, at).0
}

/// The same, and the whole height.
pub fn caret_and_height(text: &str, kind: Kind, page: i32, width: Width, at: usize) -> (Caret, i32) {
    caret_on(&|f| lay(text, kind, page, width, f), at)
}

pub fn caret_on(lay: Layout, at: usize) -> (Caret, i32) {
    let mut found: Option<Caret> = None;
    let tall = lay(&mut |r| {
        stops(r, &mut |c| {
            if found.is_none() || c.at <= at {
                found = Some(c);
            }
        });
    });
    (found.unwrap_or_default(), tall)
}

/// The place in the text nearest to a click at `x`, `y`.
pub fn hit(text: &str, kind: Kind, page: i32, width: Width, x: i32, y: i32) -> usize {
    hit_on(&|f| lay(text, kind, page, width, f), x, y)
}

pub fn hit_on(lay: Layout, x: i32, y: i32) -> usize {
    let mut best = (i32::MAX, i32::MAX, 0usize);
    lay(&mut |r| {
        let (ax, ay, aw, ah) = r.around;
        let far = |v: i32, a: i32, n: i32| if v < a { a - v } else { (v - a - n + 1).max(0) };
        // The row itself first, then its cell.
        let dy = far(y, r.y, r.h) + 1000 * far(y, ay, ah);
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

/// One row up or down from the cursor at `at`, as near `x` as it goes.
pub fn up_down(text: &str, kind: Kind, page: i32, width: Width, at: usize, x: i32, up: bool) -> usize {
    up_down_on(&|f| lay(text, kind, page, width, f), at, x, up)
}

pub fn up_down_on(lay: Layout, at: usize, x: i32, up: bool) -> usize {
    let c = caret_on(lay, at).0;
    // The nearest row over or under this one, then the nearest in it.
    let mut line: Option<i32> = None;
    lay(&mut |r| {
        let good = if up { r.y + r.h <= c.y } else { r.y >= c.y + c.h };
        if good && line.is_none_or(|l| if up { r.y > l } else { r.y < l }) {
            line = Some(r.y);
        }
    });
    line.map_or(at, |y| hit_on(lay, x, y + 1))
}

/// The place before the one at `at`.
pub fn left(text: &str, kind: Kind, at: usize) -> usize {
    let mut to = None;
    places(text, kind, &mut |p| {
        if p < at {
            to = Some(p);
        }
    });
    // `at` between a mark and a letter is drawn at the place before it, so
    // one step goes over that one too.
    let drawn = snap(text, kind, at);
    if drawn == at {
        return to.unwrap_or(at);
    }
    let mut to = None;
    places(text, kind, &mut |p| {
        if p < drawn {
            to = Some(p);
        }
    });
    to.unwrap_or(drawn)
}

/// The place after the one at `at`.
pub fn right(text: &str, kind: Kind, at: usize) -> usize {
    let mut to = None;
    places(text, kind, &mut |p| {
        if p > at && to.is_none() {
            to = Some(p);
        }
    });
    to.unwrap_or(at)
}

/// The place the cursor at `at` is drawn at.
pub fn snap(text: &str, kind: Kind, at: usize) -> usize {
    let mut found = None;
    places(text, kind, &mut |p| {
        if found.is_none() || p <= at {
            found = Some(p);
        }
    });
    found.unwrap_or(at)
}

/// Every place the cursor can stand, in order.
pub fn places(text: &str, kind: Kind, f: &mut dyn FnMut(usize)) {
    blocks(text, kind, &mut |b| {
        f(if b.what.is_object() { b.outer.0 } else { b.inner.0 });
        letters(text, kind, b, &mut |l| f(l.at + l.len));
    });
}
