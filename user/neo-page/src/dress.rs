//! Fonts, colours and paragraphs written into the text (steps 1600, 1602,
//! 1603, 1605, 1606, 1608): spans, the attribute line over a block, the
//! document's settings and the table's rows and columns.

use crate::edit::{Bit, Text};
use crate::rich::{self, Attrs, Style};
use crate::{attrs, blocks, md, tokens, Block, Kind, Mark, Token, What};

/// The marks a letter stands in, the outermost first.
#[derive(Clone, Copy, PartialEq, Default)]
struct Coat<'a> {
    rich: Attrs<'a>,
    /// Where the link's `[` is, and its `](address)`.
    link: Option<(usize, usize, usize)>,
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
}

struct Pen<'b> {
    b: &'b mut [u8],
    n: usize,
    full: bool,
}

impl Pen<'_> {
    fn s(&mut self, s: &[u8]) {
        match self.b.get_mut(self.n..self.n + s.len()) {
            Some(d) => {
                d.copy_from_slice(s);
                self.n += s.len();
            }
            None => self.full = true,
        }
    }

    /// From one coat to another with as few marks as can be.
    fn change<'a>(&mut self, t: &'a str, was: &Coat<'a>, now: &Coat<'a>) {
        let same = [
            was.rich == now.rich,
            was.link == now.link,
            was.bold == now.bold,
            was.italic == now.italic,
            was.strike == now.strike,
            was.code == now.code,
        ];
        let Some(level) = same.iter().position(|s| !s) else { return };
        let on = |c: &Coat| [!c.rich.is_empty(), c.link.is_some(), c.bold, c.italic, c.strike, c.code].map(|x| x as u8);
        let marks: [&[u8]; 6] = [b"", b"", b"**", b"*", b"~~", b"`"];
        for k in (level..6).rev().filter(|&k| on(was)[k] > 0) {
            match k {
                0 => {
                    self.s(b"]{");
                    was.rich.write(&mut |s| self.s(s.as_bytes()));
                    self.s(b"}");
                }
                1 => {
                    let (_, a, n) = was.link.unwrap_or_default();
                    self.s(&t.as_bytes()[a..a + n]);
                }
                _ => self.s(marks[k]),
            }
        }
        for k in (level..6).filter(|&k| on(now)[k] > 0) {
            self.s(if k < 2 { b"[" } else { marks[k] });
        }
    }
}

impl Text<'_> {
    /// Where the block with its attribute line begins.
    pub(crate) fn begin(&self, b: &Block) -> usize {
        if self.kind == Kind::Md {
            md::attrs_over(self.text(), b.outer.0).unwrap_or(b.outer.0)
        } else {
            b.outer.0
        }
    }

    /// The font, size, colour and the rest of `set` on the letters from
    /// `s` to `e`; `clear` takes all of it off first, bold and italics
    /// too. The new ends of that part, `None` when there is no room.
    pub fn restyle(&mut self, s: usize, e: usize, set: &Attrs, clear: bool) -> Option<(usize, usize)> {
        if self.kind != Kind::Md || s >= e {
            return None;
        }
        let (mut s, mut e) = (s, e);
        // From the last block to the first, so the places before stay true.
        let mut before = usize::MAX;
        loop {
            let mut b: Option<Block> = None;
            blocks(self.text(), self.kind, &mut |q| {
                if q.outer.0 < before && q.inner.0 < e && q.inner.1 > s && !q.what.is_object() && q.what != What::Code {
                    b = Some(*q);
                }
            });
            let Some(b) = b else { break };
            before = b.outer.0;
            let (ns, ne) = self.redress(&b, (s, e), set, clear)?;
            if s >= b.inner.0 {
                s = ns;
            }
            e = if e <= b.inner.1 { ne } else { (e + ne).saturating_sub(b.inner.1) };
        }
        Some((s, e))
    }

    /// One block's words written again. `ne` is the place of `e`, or how
    /// far the block's end moved to when `e` is past it.
    fn redress(&mut self, b: &Block, (s, e): (usize, usize), set: &Attrs, clear: bool) -> Option<(usize, usize)> {
        let (n, at) = (self.n, self.at);
        let base = b.what;
        let (head, tail) = self.b.split_at_mut(n);
        let t = core::str::from_utf8(head).unwrap_or("");
        let mut pen = Pen { b: tail, n: 0, full: false };
        let mut was = Coat::default();
        let mut marks = Coat::default();
        let (mut ns, mut ne, mut nat) = (None, None, None);
        tokens(t, Kind::Md, b, &mut |k| match k {
            Token::Open(m, a, _) | Token::Close(m, a, _) => {
                let on = matches!(k, Token::Open(..));
                match m {
                    Mark::Bold => marks.bold = on,
                    Mark::Italic => marks.italic = on,
                    Mark::Strike => marks.strike = on,
                    Mark::Code => marks.code = on,
                    Mark::Link if on => {
                        let mut end = None;
                        tokens(t, Kind::Md, b, &mut |x| {
                            if let Token::Close(Mark::Link, c, n) = x {
                                if c > a && end.is_none() {
                                    end = Some((a, c, n));
                                }
                            }
                        });
                        marks.link = end;
                    }
                    Mark::Link => marks.link = None,
                    _ => {}
                }
            }
            Token::Letter(l) => {
                let own = base.look();
                let mut now = Coat { rich: l.look.rich(t), ..marks };
                now.bold |= l.look.bold && !own.bold;
                now.italic |= l.look.italic && !own.italic;
                if own.bold && !l.look.bold {
                    now.rich.bold = Some(false);
                }
                if l.at >= s && l.at < e {
                    if clear {
                        now = Coat { link: now.link, ..Coat::default() };
                    }
                    // What the pen takes off is not written: `mark` 0 and so
                    // on are never said as a colour of their own.
                    let mut r = now.rich.over(set);
                    r.raise = r.raise.filter(|x| *x != 0);
                    r.under = r.under.filter(|x| *x);
                    if let Some(x) = set.bold {
                        now.bold = x && !own.bold;
                        r.bold = (!x && own.bold).then_some(false);
                    }
                    if let Some(x) = set.italic {
                        now.italic = x;
                        r.italic = None;
                    }
                    r.mark = r.mark.filter(|x| *x != NONE);
                    r.color = r.color.filter(|x| *x != NONE);
                    now.rich = r;
                }
                if l.ch == ' ' {
                    // A mark never opens before a space.
                    now.bold &= was.bold;
                    now.italic &= was.italic;
                    now.strike &= was.strike;
                }
                pen.change(t, &was, &now);
                was = now;
                if ns.is_none() && l.at >= s {
                    ns = Some(pen.n);
                }
                pen.s(&t.as_bytes()[l.at..l.at + l.len]);
                if l.at + l.len <= e {
                    ne = Some(pen.n);
                }
                if l.at + l.len <= at {
                    nat = Some(pen.n);
                }
            }
        });
        pen.change(t, &was, &Coat::default());
        if pen.full {
            return None;
        }
        let m = pen.n;
        let (a, z) = b.inner;
        // `new` stands after the text: turned into its place, and the old
        // words taken out.
        self.b[a..n + m].rotate_right(m);
        self.b.copy_within(z + m..n + m, a + m);
        self.n = n - (z - a) + m;
        let after = a + m;
        self.at = if at > z {
            at - z + after
        } else if at < a {
            at
        } else {
            a + nat.unwrap_or(0)
        };
        let e2 = if e <= z { a + ne.unwrap_or(0) } else { after };
        Some((a + ns.unwrap_or(0), e2))
    }

    /// Changes the attributes of every block from `s` to `e`.
    pub fn set_attrs(&mut self, s: usize, e: usize, f: &dyn Fn(&mut Attrs)) -> bool {
        if self.kind != Kind::Md {
            return false;
        }
        let here = crate::block_at(self.text(), self.kind, s);
        // A cell in the middle of a table: the table's own line.
        let first = if matches!(here.what, What::Cell { .. }) {
            md::table_start(self.text(), here.outer.0)
        } else {
            here.outer.0
        };
        let mut before = usize::MAX;
        let mut ok = true;
        loop {
            let mut b: Option<Block> = None;
            blocks(self.text(), self.kind, &mut |q| {
                let once = !matches!(q.what, What::Cell { row, col, .. } if row > 0 || col > 0);
                if q.outer.0 < before && q.outer.0 >= first && q.outer.0 <= e.max(first) && once {
                    b = Some(*q);
                }
            });
            let Some(b) = b else { break };
            before = b.outer.0;
            ok &= self.write_attrs(&b, f);
        }
        ok
    }

    pub(crate) fn write_attrs(&mut self, b: &Block, f: &dyn Fn(&mut Attrs)) -> bool {
        let line =
            if matches!(b.what, What::Cell { .. }) { md::table_start(self.text(), b.outer.0) } else { b.outer.0 };
        let from = md::attrs_over(self.text(), line).unwrap_or(line);
        let mut bit = Bit::new();
        let mut a = attrs(self.text(), self.kind, b);
        f(&mut a);
        if !a.is_empty() {
            bit.s(b"{");
            a.write(&mut |s| {
                bit.s(s.as_bytes());
            });
            bit.s(b"}\n");
        }
        let at = self.at;
        let ok = self.replace(from, line, bit.done());
        self.at = if at >= line { at - (line - from) + bit.done().len() } else { at };
        // A paragraph with nothing in it yet needs an empty line below.
        if ok && b.inner.0 >= b.inner.1 && matches!(b.what, What::Para | What::Empty) && !bit.done().is_empty() {
            let keep = self.at;
            self.room(from + bit.done().len());
            self.at = keep;
        }
        ok
    }

    /// A style of the gallery on every block from `s` to `e`.
    pub fn set_style(&mut self, s: usize, e: usize, st: Style) {
        let what = match st {
            Style::Head1 => What::Head(1),
            Style::Head2 => What::Head(2),
            Style::Head3 => What::Head(3),
            Style::Quote => What::Quote,
            Style::Code => What::Code,
            _ => What::Para,
        };
        let b = crate::block_at(self.text(), self.kind, s);
        let e = e.max(s);
        if self.style_at(s) == st && b.what != What::Para {
            return;
        }
        // `set_blocks` turns a heading that is one already into words.
        let mut same = true;
        let (first, tail) = (b.outer.0, self.n - e.min(self.n));
        blocks(self.text(), self.kind, &mut |q| {
            if q.outer.0 >= first && q.outer.0 <= e && (q.what != What::Empty || q.outer.0 == first) {
                same &= q.what == what;
            }
        });
        if !same {
            self.set_blocks_to(s, e, what);
        }
        let named = matches!(st, Style::Title | Style::Note).then_some(st);
        let e = self.n.saturating_sub(tail).max(first);
        self.set_attrs(first.min(e), e, &|a| {
            a.style = named;
            // The style's own look comes back.
            (a.align, a.before, a.after, a.line) = (None, None, None, None);
        });
    }

    /// The style of the block at `at`.
    pub fn style_at(&self, at: usize) -> Style {
        let b = crate::block_at(self.text(), self.kind, at);
        style_of(self.text(), self.kind, &b)
    }

    /// Writes `key: value` in the document's settings; an empty value
    /// takes the line out, and the last one the settings.
    pub fn set_setting(&mut self, key: &str, value: &str) -> bool {
        if self.kind != Kind::Md {
            return false;
        }
        let (body, end) = rich::front(self.text());
        let has = end > 0;
        let mut line = None;
        let mut a = 4;
        let mut lines = 0;
        for l in body.split_inclusive('\n') {
            lines += 1;
            if l.split_once(':').is_some_and(|k| k.0.eq_ignore_ascii_case(key)) {
                line = Some((a, a + l.len()));
            }
            a += l.len();
        }
        let at = self.at;
        let was = self.n;
        let mut bit = Bit::new();
        if !value.is_empty() {
            bit.s(key.as_bytes()).s(b": ").s(value.as_bytes()).s(b"\n");
        }
        let ok = match line {
            Some((x, y)) if value.is_empty() && lines == 1 => {
                let _ = (x, y);
                let rest = self.b[end..self.n].iter().take_while(|c| **c == b'\n').count();
                self.replace(0, end + rest, b"")
            }
            Some((x, y)) => self.replace(x, y, bit.done()),
            None if value.is_empty() => return true,
            None if has => self.replace(a, a, bit.done()),
            None => {
                let mut all = Bit::new();
                all.s(b"---\n").s(bit.done()).s(b"---\n\n");
                self.replace(0, 0, all.done())
            }
        };
        self.at = if at >= end { (at + self.n).saturating_sub(was) } else { at }.max(rich::front(self.text()).1);
        ok
    }

    /// The table around the cursor: its lines and the cell's row and
    /// column.
    fn table_here(&self) -> Option<(usize, usize, u16, u8)> {
        let b = self.block();
        let What::Cell { row, col, .. } = b.what else { return None };
        if self.kind != Kind::Md {
            return None;
        }
        let a = md::table_start(self.text(), b.outer.0);
        let mut e = a;
        while e < self.n && self.text()[e..].trim_start_matches(' ').starts_with('|') {
            e = self.text()[e..].find('\n').map_or(self.n, |k| e + k + 1);
        }
        Some((a, e, row, col))
    }

    /// A line of the table: 0 its head, 1 the `|---|` line, then the rest.
    fn table_line(&self, a: usize, k: usize) -> Option<(usize, usize)> {
        let mut at = a;
        for _ in 0..k {
            at += self.text()[at..].find('\n')? + 1;
        }
        let l = &self.text()[at..];
        l.trim_start_matches(' ').starts_with('|').then(|| (at, at + l.find('\n').unwrap_or(l.len())))
    }

    /// A new row under the cursor's (or over it).
    pub fn row_add(&mut self, over: bool) -> bool {
        let Some((a, _, row, col)) = self.table_here() else { return false };
        // The head is the first row: nothing goes over it.
        let k = if row == 0 { 1 } else { row as usize + 1 - over as usize };
        let cols = self.columns(a);
        let Some((_, end)) = self.table_line(a, k) else { return false };
        let mut bit = Bit::new();
        bit.s(b"\n|");
        for _ in 0..cols {
            bit.s(b"  |");
        }
        let ok = self.replace(end, end, bit.done());
        self.at = end + 1 + 2 + 3 * col as usize;
        ok
    }

    fn columns(&self, a: usize) -> usize {
        self.table_line(a, 1).map_or(1, |(x, y)| self.text()[x..y].trim().bytes().filter(|c| *c == b'|').count() - 1)
    }

    pub fn row_delete(&mut self) -> bool {
        let Some((a, e, row, col)) = self.table_here() else { return false };
        if row == 0 {
            // With the head goes the table.
            return self.table_delete(a, e);
        }
        let Some((x, y)) = self.table_line(a, row as usize + 1) else { return false };
        let ok = self.replace(x - 1, y, b"");
        // The row over it, in the same column.
        let up = self.table_line(a, if row == 1 { 0 } else { row as usize });
        self.at = up.and_then(|l| self.cell_in(l, col as usize)).map_or(a, |c| c.0) + 2;
        self.at = crate::lay::snap(self.text(), self.kind, self.at);
        ok
    }

    fn table_delete(&mut self, a: usize, e: usize) -> bool {
        let from = md::attrs_over(self.text(), a).unwrap_or(a);
        let ok = self.replace(from, e, b"");
        self.at = crate::lay::snap(self.text(), self.kind, from);
        ok
    }

    pub fn table_remove(&mut self) -> bool {
        self.table_here().is_some_and(|(a, e, ..)| self.table_delete(a, e))
    }

    /// Where cell `col` of the line `x..y` begins (its `|`), and where the
    /// next one does.
    fn cell_in(&self, (x, y): (usize, usize), col: usize) -> Option<(usize, usize)> {
        let mut k = 0;
        let mut from = None;
        let mut i = x;
        while i < y {
            match self.b[i] {
                b'\\' => i += 1,
                b'|' => {
                    if let Some(f) = from {
                        return Some((f, i));
                    }
                    if k == col {
                        from = Some(i);
                    }
                    k += 1;
                }
                _ => {}
            }
            i += 1;
        }
        None
    }

    /// A new column at the right of the cursor's, or this one away.
    pub fn column(&mut self, add: bool) -> bool {
        let Some((a, e, row, col)) = self.table_here() else { return false };
        let cols = self.columns(a);
        if add && cols >= 12 {
            return false;
        }
        if !add && cols == 1 {
            return self.table_delete(a, e);
        }
        let mut k = 0;
        while let Some(l) = self.table_line(a, k) {
            if let Some((x, y)) = self.cell_in(l, col as usize) {
                if add {
                    self.replace(y, y, if k == 1 { b"|---" } else { b"|  " });
                } else {
                    self.replace(x, y, b"");
                }
            }
            k += 1;
        }
        // The widths no longer fit.
        let b = Block { what: What::Cell { row: 0, col: 0, head: true }, outer: (a + 1, a + 1), inner: (a + 1, a + 1) };
        let was = self.n;
        self.write_attrs(&b, &|t| t.ncols = 0);
        let a = (a + self.n).saturating_sub(was);
        let line = if row == 0 { 0 } else { row as usize + 1 };
        let to = if add { col as usize + 1 } else { (col as usize).min(cols - 2) };
        if let Some((x, _)) = self.table_line(a, line).and_then(|l| self.cell_in(l, to)) {
            self.at = crate::lay::snap(self.text(), self.kind, x + 2);
        }
        true
    }

    /// The cell with the one at its right as one, or apart again.
    pub fn merge(&mut self) -> bool {
        let Some((a, _, row, col)) = self.table_here() else { return false };
        let Some(l) = self.table_line(a, if row == 0 { 0 } else { row as usize + 1 }) else { return false };
        let Some((_, end)) = self.cell_in(l, col as usize) else { return false };
        if self.b.get(end + 1) == Some(&b'|') {
            // `a ||`: the empty one gets its place back.
            return self.replace(end + 1, end + 1, b"  ");
        }
        let Some((x, y)) = self.cell_in(l, col as usize + 1) else { return false };
        // The words of both, then the bars together.
        let mut words = Bit::new();
        let t = self.text()[x + 1..y].trim();
        if !t.is_empty() {
            words.s(b" ").s(t.as_bytes());
        }
        let at = self.at;
        let ok = self.replace(x, y + 1, b"||");
        let end = self.b[..x].iter().rposition(|c| *c != b' ').map_or(x, |k| k + 1).max(1);
        let ok = ok && self.replace(end, end, words.done());
        self.at = at;
        ok
    }

    /// The cell with the one under it, or apart again.
    pub fn merge_down(&mut self) -> bool {
        let Some((a, _, row, col)) = self.table_here() else { return false };
        let k = if row == 0 { 2 } else { row as usize + 2 };
        let Some((x, y)) = self.table_line(a, k).and_then(|l| self.cell_in(l, col as usize)) else { return false };
        let at = self.at;
        let ok = if self.text()[x + 1..y].trim() == "^^" {
            self.replace(x + 1, y, b"  ")
        } else {
            // Its words come up.
            let mut words = Bit::new();
            words.s(self.text()[x + 1..y].trim().as_bytes());
            let ok = self.replace(x + 1, y, b" ^^ ");
            let end = self.block().inner.1;
            if !words.done().is_empty() {
                self.replace(end, end, b" ");
                self.replace(end + 1, end + 1, words.done());
            }
            ok
        };
        self.at = at;
        ok
    }
}

/// Given for a colour or a highlight: take it off.
pub const NONE: u32 = 0xFF00_0000;

pub fn style_of(text: &str, kind: Kind, b: &Block) -> Style {
    match b.what {
        What::Head(1) => Style::Head1,
        What::Head(2) => Style::Head2,
        What::Head(_) => Style::Head3,
        What::Quote => Style::Quote,
        What::Code => Style::Code,
        _ => attrs(text, kind, b).style.unwrap_or(Style::Normal),
    }
}
