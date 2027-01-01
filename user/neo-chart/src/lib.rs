//! neo-chart.library (step 1689): a few numbers as a pie, bars, columns or
//! lines, for Quill, Neo DOS, Neo BASIC and every program that has a table.
//!
//! A chart is its text: the kind, the title and a small table. The same
//! text makes the picture on the screen, a PNG (which carries the text in
//! itself, so it can be changed later) and an SVG. All in integers.
//!
//! Inspired by: Psion Easel (Sinclair QL, 1984), Harvard Graphics (1986).
#![no_std]

#[cfg(test)]
mod tests;

mod draw;
pub mod fill;
pub mod png;
pub mod svg;

pub use draw::{draw, palette, Pen, Side};

pub const NAME: &str = "neo-chart.library";
pub const VERSION: &str = "0.1";

/// Rows and columns of numbers a chart can have.
pub const ROWS: usize = 24;
pub const COLS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    Pie,
    /// Lying down, for long names.
    Bar,
    #[default]
    Column,
    Line,
}

pub const KINDS: [(Kind, &str, &str, &str); 4] = [
    (Kind::Pie, "pie", "Pita", "Pie"),
    (Kind::Bar, "bar", "Trake", "Bars"),
    (Kind::Column, "column", "Stubovi", "Columns"),
    (Kind::Line, "line", "Linija", "Line"),
];

impl Kind {
    pub fn word(self) -> &'static str {
        KINDS.iter().find(|k| k.0 == self).map_or("column", |k| k.1)
    }
    /// The kind by its word, English or Serbian.
    pub fn of(w: &str) -> Option<Kind> {
        KINDS.iter().find(|k| [k.1, k.2, k.3].iter().any(|n| n.eq_ignore_ascii_case(w))).map(|k| k.0)
    }
}

/// A row: its name and numbers in hundredths (`None`: an empty cell).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row<'a> {
    pub name: &'a str,
    pub v: [Option<i64>; COLS],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Chart<'a> {
    pub kind: Kind,
    pub title: &'a str,
    /// What the columns of numbers are called.
    pub heads: [&'a str; COLS],
    pub cols: usize,
    pub rows: [Row<'a>; ROWS],
    pub n: usize,
}

/// A number with a point or a comma, in hundredths. Spaces inside and a
/// `%` or a currency after it are left out.
pub fn number(t: &str) -> Option<i64> {
    let t = t.trim().trim_end_matches(|c: char| c == '%' || c.is_alphabetic() || c == '€' || c == '$').trim();
    let (minus, t) = match t.strip_prefix(['-', '−']) {
        Some(r) => (true, r),
        None => (false, t),
    };
    if !t.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    // The last sign is the decimal one; `1.200` and `1,200` are 1200.
    let marks = t.bytes().filter(|b| matches!(b, b'.' | b',')).count();
    let point = t.rfind(['.', ',']).filter(|p| {
        let other = t[..*p].bytes().any(|b| matches!(b, b'.' | b',') && b != t.as_bytes()[*p]);
        other || marks == 1 && t.len() - p != 4
    });
    let (mut v, mut after) = (0i64, None);
    for (k, c) in t.char_indices() {
        match c {
            _ if Some(k) == point => after = Some(0),
            '0'..='9' => {
                if let Some(n) = after.as_mut() {
                    *n += 1;
                    if *n > 2 {
                        continue;
                    }
                }
                v = v.checked_mul(10)?.checked_add(c as i64 - 48)?;
            }
            '.' | ',' | ' ' | '\u{A0}' => {}
            _ => return None,
        }
    }
    for _ in after.unwrap_or(0).min(2)..2 {
        v = v.checked_mul(10)?;
    }
    (v < 1 << 50).then_some(if minus { -v } else { v })
}

/// The cells of a line, `"…"` taken off.
fn cells(line: &str, by: char) -> impl Iterator<Item = &str> {
    let mut rest = Some(line);
    core::iter::from_fn(move || {
        let t = rest?;
        let t = t.trim_start_matches(' ');
        if let Some((c, after)) = t.strip_prefix('"').and_then(|q| q.split_once('"')) {
            rest = after.split_once(by).map(|x| x.1);
            return Some(c);
        }
        let (c, after) = t.split_once(by).map_or((t, None), |x| (x.0, Some(x.1)));
        rest = after;
        Some(c.trim())
    })
}

impl<'a> Chart<'a> {
    /// A chart's own text or a CSV table. `chart pie` and `title …` may
    /// stand before the rows; names of columns are known by not being
    /// numbers.
    pub fn parse(t: &'a str) -> Chart<'a> {
        let mut c = Chart::default();
        let by = [';', '\t'].into_iter().find(|s| t.contains(*s)).unwrap_or(',');
        let mut first = true;
        for l in t.trim_start_matches('\u{FEFF}').lines().filter(|l| !l.trim().is_empty()) {
            if first && c.n == 0 {
                if let Some(k) = l.strip_prefix("chart ").and_then(|w| Kind::of(w.trim())) {
                    c.kind = k;
                    continue;
                }
                if let Some(w) = l.strip_prefix("title ") {
                    c.title = w.trim();
                    continue;
                }
            }
            let mut row = Row::default();
            let (mut any, mut words) = (false, [""; COLS]);
            for (k, w) in cells(l, by).enumerate().take(COLS + 1) {
                if k == 0 {
                    row.name = w;
                    continue;
                }
                words[k - 1] = w;
                row.v[k - 1] = number(w);
                any |= row.v[k - 1].is_some();
                if !w.is_empty() {
                    c.cols = c.cols.max(k);
                }
            }
            if core::mem::take(&mut first) && !any {
                c.heads = words;
                continue;
            }
            if c.n < ROWS && (any || !row.name.is_empty()) {
                c.rows[c.n] = row;
                c.n += 1;
            }
        }
        c
    }

    /// The text `parse` reads.
    pub fn write(&self, out: &mut dyn FnMut(&str)) {
        ["chart ", self.kind.word(), "\n"].iter().for_each(|t| out(t));
        if !self.title.is_empty() {
            ["title ", self.title, "\n"].iter().for_each(|t| out(t));
        }
        // A first row with no number yet would be taken for the heads.
        let bare = self.n > 0 && self.rows[0].v.iter().all(Option::is_none);
        if bare || self.heads.iter().any(|h| !h.is_empty()) {
            if self.cols == 0 {
                out(";");
            }
            self.heads[..self.cols].iter().for_each(|h| [";", h].iter().for_each(|t| out(t)));
            out("\n");
        }
        for r in self.list() {
            out(r.name);
            for v in &r.v[..self.cols.max(1)] {
                out(";");
                if let Some(v) = v {
                    say(*v, '.', false, out);
                }
            }
            out("\n");
        }
    }

    pub fn list(&self) -> &[Row<'a>] {
        &self.rows[..self.n]
    }

    /// Whether there is anything to draw.
    pub fn any(&self) -> bool {
        let good = |v: &Option<i64>| v.is_some_and(|v| self.kind != Kind::Pie || v > 0);
        self.list().iter().any(|r| r.v[..if self.kind == Kind::Pie { 1 } else { COLS }].iter().any(good))
    }
}

/// Hundredths as people write them, with groups of three when asked.
pub fn say(v: i64, point: char, groups: bool, out: &mut dyn FnMut(&str)) {
    if v < 0 {
        out("-");
    }
    let u = v.unsigned_abs();
    let (whole, part) = (u / 100, u % 100);
    let mut d = [0u8; 20];
    let mut n = 0;
    let mut w = whole;
    while w > 0 || n == 0 {
        d[n] = b'0' + (w % 10) as u8;
        w /= 10;
        n += 1;
    }
    let mut b = [0u8; 4];
    for k in (0..n).rev() {
        out((d[k] as char).encode_utf8(&mut b));
        if groups && k > 0 && k % 3 == 0 {
            out(if point == ',' { "." } else { "," });
        }
    }
    if part > 0 {
        out(point.encode_utf8(&mut b));
        out(((b'0' + (part / 10) as u8) as char).encode_utf8(&mut b));
        if part % 10 > 0 {
            out(((b'0' + (part % 10) as u8) as char).encode_utf8(&mut b));
        }
    }
}
