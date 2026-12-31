//! Changes on the page, written into the text in its own marks.

use crate::lay::{places, snap};
use crate::{block_at, blocks, look_at, tokens, Block, Kind, Look, Mark, Token, What};

/// The text being changed: its bytes, how many, and the cursor.
pub struct Text<'a> {
    pub b: &'a mut [u8],
    pub n: usize,
    pub at: usize,
    pub kind: Kind,
}

/// Whether a block is of the kind `like`, whatever its number.
pub fn alike(what: What, like: What) -> bool {
    match (what, like) {
        (What::Item { number: x, tick: t, .. }, What::Item { number: y, tick: u, .. }) => {
            (x > 0) == (y > 0) && (t > 0) == (u > 0)
        }
        (x, y) => x == y,
    }
}

/// The marks open at a place, the outermost first: (mark, tag, its length).
#[derive(Clone, Copy)]
struct Stack {
    m: [(Mark, usize, usize); 8],
    n: usize,
}

impl Stack {
    fn new() -> Stack {
        Stack { m: [(Mark::Other, 0, 0); 8], n: 0 }
    }
    fn open(&mut self, m: Mark, a: usize, n: usize) {
        if self.n < 8 {
            self.m[self.n] = (m, a, n);
            self.n += 1;
        }
    }
    fn close(&mut self, m: Mark) {
        if let Some(k) = self.m[..self.n].iter().rposition(|x| x.0 == m) {
            self.m.copy_within(k + 1..self.n, k);
            self.n -= 1;
        }
    }
}

/// A piece of new text, 512 bytes at most.
pub(crate) struct Bit {
    b: [u8; 512],
    n: usize,
}

impl Bit {
    pub(crate) fn new() -> Bit {
        Bit { b: [0; 512], n: 0 }
    }
    pub(crate) fn s(&mut self, s: &[u8]) -> &mut Bit {
        if self.n + s.len() <= self.b.len() {
            self.b[self.n..self.n + s.len()].copy_from_slice(s);
            self.n += s.len();
        }
        self
    }
    pub(crate) fn done(&self) -> &[u8] {
        &self.b[..self.n]
    }
}

fn open_mark(kind: Kind, m: Mark) -> &'static [u8] {
    match (kind, m) {
        (Kind::Md, Mark::Bold) => b"**",
        (Kind::Md, Mark::Italic) => b"*",
        (Kind::Md, Mark::Code) => b"`",
        (Kind::Md, Mark::Strike) => b"~~",
        (Kind::Html, Mark::Bold) => b"<strong>",
        (Kind::Html, Mark::Italic) => b"<em>",
        (Kind::Html, Mark::Code) => b"<code>",
        (Kind::Html, Mark::Strike) => b"<s>",
        _ => b"",
    }
}

fn close_mark(kind: Kind, m: Mark) -> &'static [u8] {
    match (kind, m) {
        (Kind::Md, _) => open_mark(kind, m),
        (Kind::Html, Mark::Bold) => b"</strong>",
        (Kind::Html, Mark::Italic) => b"</em>",
        (Kind::Html, Mark::Code) => b"</code>",
        (Kind::Html, Mark::Strike) => b"</s>",
        _ => b"",
    }
}

impl Text<'_> {
    pub fn text(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }

    /// Puts `with` in the place of `a..e`; the cursor keeps its letter.
    pub fn replace(&mut self, a: usize, e: usize, with: &[u8]) -> bool {
        let (a, e) = (a.min(self.n), e.clamp(a.min(self.n), self.n));
        if self.n - (e - a) + with.len() > self.b.len() {
            return false;
        }
        self.b.copy_within(e..self.n, a + with.len());
        self.b[a..a + with.len()].copy_from_slice(with);
        self.n = self.n - (e - a) + with.len();
        if self.at >= e {
            self.at = self.at - (e - a) + with.len();
        } else if self.at > a {
            self.at = a;
        }
        true
    }

    fn insert(&mut self, s: &[u8]) -> bool {
        let at = self.at;
        let ok = self.replace(at, at, s);
        if ok {
            self.at = at + s.len();
        }
        ok
    }

    pub fn block(&self) -> Block {
        block_at(self.text(), self.kind, self.at)
    }

    /// The marks open at `at` in its block (those before it).
    fn stack(&self, at: usize) -> Stack {
        let b = block_at(self.text(), self.kind, at);
        let mut s = Stack::new();
        tokens(self.text(), self.kind, &b, &mut |t| match t {
            Token::Open(m, a, n) if a + n <= at => s.open(m, a, n),
            Token::Close(m, a, n) if a + n <= at => s.close(m),
            _ => {}
        });
        s
    }

    /// What closes (inside out) the marks of `s` other than `but`.
    fn closes(&self, s: &Stack, but: Option<Mark>, out: &mut Bit) {
        for &(m, a, _) in s.m[..s.n].iter().rev() {
            if Some(m) == but {
                continue;
            }
            if self.kind == Kind::Html {
                // The end tag has the start tag's name: </b> for <b>.
                let name = self.b[a + 1..self.n].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
                out.s(b"</").s(&self.b[a + 1..a + 1 + name]).s(b">");
            } else if matches!(m, Mark::Link | Mark::Span) {
                // `](address)` or `]{size=14}`
                let mut end = (0, 0);
                let mut inside = 0;
                let b = block_at(self.text(), self.kind, a);
                tokens(self.text(), self.kind, &b, &mut |t| match t {
                    Token::Open(k, c, _) if k == m && c > a => inside += 1,
                    Token::Close(k, c, n) if k == m && c > a && end == (0, 0) => {
                        if inside == 0 {
                            end = (c, n);
                        }
                        inside -= 1;
                    }
                    _ => {}
                });
                out.s(&self.b[end.0..end.0 + end.1]);
            } else {
                out.s(close_mark(self.kind, m));
            }
        }
    }

    fn opens(&self, s: &Stack, but: Option<Mark>, out: &mut Bit) {
        for &(m, a, n) in &s.m[..s.n] {
            if Some(m) != but {
                out.s(&self.b[a..a + n]);
            }
        }
    }

    /// Between a mark and a letter the cursor may stand on either side;
    /// anywhere else it goes to the place it is drawn at.
    fn steady(&mut self) {
        self.at = self.at.min(self.n);
        let b = self.block();
        let mut good = b.what.is_object() || self.at == b.inner.0;
        tokens(self.text(), self.kind, &b, &mut |t| {
            let (a, n) = match t {
                Token::Letter(l) => (l.at, l.len),
                Token::Open(_, a, n) | Token::Close(_, a, n) => (a, n),
            };
            good |= self.at == a || self.at == a + n;
        });
        if !good {
            self.at = snap(self.text(), self.kind, self.at);
        }
    }

    /// Types a letter (its UTF-8 bytes) at the cursor, with the marks
    /// `pending` switches on or off.
    pub fn letter(&mut self, s: &[u8], pending: &[Mark]) -> bool {
        self.steady();
        let b = self.block();
        if b.what.is_object() {
            // Beside a picture or a box: a new paragraph.
            let after = self.at > b.outer.0;
            self.at = if after { b.outer.1 } else { self.begin(&b) };
            let (one, two): (&[u8], &[u8]) = match (self.kind, after) {
                (Kind::Md, true) => (b"\n\n", b""),
                (Kind::Md, false) => (b"", b"\n\n"),
                (Kind::Html, true) => (b"\n<p>", b"</p>"),
                (Kind::Html, false) => (b"<p>", b"</p>\n"),
            };
            self.insert(one);
            let at = self.at;
            self.insert(two);
            self.at = at;
        } else if b.what == What::Empty && self.kind == Kind::Html {
            self.insert(b"<p>");
            let at = self.at;
            self.insert(b"</p>");
            self.at = at;
        }
        let html = self.kind == Kind::Html;
        if html && self.at > 0 && self.b[self.at - 1] == b'<' {
            // A lone < with a letter after it would become a tag.
            let at = self.at;
            self.replace(at - 1, at, b"&lt;");
        }
        let look = look_at(self.text(), self.kind, self.at);
        let s: &[u8] = match s {
            b"<" if html => b"&lt;",
            b"&" if html => b"&amp;",
            // A bar would end the cell.
            b"|" if !html && matches!(b.what, What::Cell { .. }) => b"\\|",
            _ => s,
        };
        // Off inside bold: the marks from there in close, the ones that
        // stay open again, and after the letter all of them come back.
        let all = self.stack(self.at);
        let off = |m: Mark| look.has(m) && pending.contains(&m);
        let from = all.m[..all.n].iter().position(|x| off(x.0)).unwrap_or(all.n);
        let (mut was, mut stay) = (Stack::new(), Stack::new());
        for x in &all.m[from..all.n] {
            was.open(x.0, x.1, x.2);
            if !off(x.0) {
                stay.open(x.0, x.1, x.2);
            }
        }
        let (mut bit, mut back) = (Bit::new(), Bit::new());
        self.closes(&was, None, &mut bit);
        self.opens(&stay, None, &mut bit);
        for &m in pending.iter().filter(|m| !look.has(**m)) {
            bit.s(open_mark(self.kind, m));
        }
        bit.s(s);
        for &m in pending.iter().rev().filter(|m| !look.has(**m)) {
            back.s(close_mark(self.kind, m));
        }
        self.closes(&stay, None, &mut back);
        self.opens(&was, None, &mut back);
        if !self.insert(bit.done()) {
            return false;
        }
        let at = self.at;
        if back.n > 0 {
            self.insert(back.done());
            self.at = at;
            self.tidy(at);
        }
        true
    }

    /// Enter: a new paragraph, item, line of code or cell below.
    pub fn enter(&mut self) -> bool {
        self.at = snap(self.text(), self.kind, self.at.min(self.n));
        let b = self.block();
        let html = self.kind == Kind::Html;
        let empty = b.inner.0 >= b.inner.1;
        let end = !b.what.is_object() && self.at >= last_place(self, &b);
        match b.what {
            What::Code => return self.insert(b"\n"),
            What::Cell { row, col, .. } => {
                if let Some(at) = self.cell(b.outer.0, row + 1, col) {
                    self.at = at;
                    return true;
                }
                return self.add_row(&b);
            }
            What::Item { .. } if empty => return self.set_block(What::Para),
            What::Quote if empty => {
                if html {
                    return self.set_block(What::Para);
                }
                // `>` alone: the quote ends here.
                let ok = self.replace(b.outer.0, b.outer.1, b"");
                self.at = b.outer.0;
                return ok;
            }
            What::Empty => return self.insert(b"\n"),
            w if w.is_object() => {
                let after = self.at > b.outer.0;
                self.at = if after { b.outer.1 } else { self.begin(&b) };
                if html {
                    let ok = self.insert(if after { b"\n<p></p>" } else { b"<p></p>\n" });
                    self.at -= if after { 4 } else { 5 };
                    return ok;
                }
                let at = self.at;
                self.insert(b"\n\n");
                self.at = if after { at + 2 } else { at };
                self.room(self.at);
                return true;
            }
            _ => {}
        }
        // The marks that are open close here and open again below.
        let s = self.stack(self.at);
        let mut bit = Bit::new();
        let mut inside = 0;
        self.closes(&s, None, &mut bit);
        if html {
            match b.what {
                What::Item { .. } => {
                    bit.s(b"</li>\n<li>");
                }
                What::Head(h) if !end => {
                    let h = [b'0' + h];
                    bit.s(b"</h").s(&h).s(b">\n<h").s(&h).s(b">");
                }
                What::Head(h) => {
                    bit.s(b"</h").s(&[b'0' + h]).s(b">\n<p>");
                }
                _ if b.outer == b.inner => {
                    bit.s(b"<br>\n");
                }
                _ => {
                    bit.s(b"</p>\n<p>");
                }
            }
            let at = self.at;
            let head = matches!(b.what, What::Head(_)) && end;
            if head {
                // The rest of the old end tag becomes the paragraph's.
                self.opens(&s, None, &mut bit);
                let rest = b.outer.1.max(b.inner.1);
                let ok = self.replace(b.inner.1.max(at), rest, b"</p>");
                self.at = at;
                return ok && self.insert(bit.done());
            }
            self.opens(&s, None, &mut bit);
            return self.insert(bit.done());
        }
        // The new paragraph looks as this one, but does not begin a page.
        let mut same = Bit::new();
        let mut a = crate::attrs(self.text(), self.kind, &b);
        a.page = false;
        let next = matches!(b.what, What::Head(_)) || a.style == Some(crate::rich::Style::Title);
        if !a.is_empty() && !(next && end) {
            same.s(b"{");
            a.write(&mut |s| {
                same.s(s.as_bytes());
            });
            same.s(b"}\n");
        }
        match b.what {
            What::Item { depth, number, tick } => {
                bit.s(b"\n").s(same.done());
                for _ in 0..depth {
                    bit.s(b"  ");
                }
                if number > 0 {
                    digits(number + 1, &mut bit);
                    bit.s(b". ");
                } else {
                    bit.s(b"- ");
                }
                if tick > 0 {
                    bit.s(b"[ ] ");
                }
            }
            What::Quote => {
                bit.s(if same.n > 0 { b"\n\n" } else { b"\n>\n" }).s(same.done()).s(b"> ");
            }
            _ => {
                bit.s(b"\n\n").s(same.done());
                if end && b.what != What::Empty {
                    // What stands right below needs its own empty line.
                    inside = 1;
                }
            }
        }
        if !end {
            self.opens(&s, None, &mut bit);
        }
        if end {
            // After the closing marks that stand here already.
            self.at = b.inner.1.max(self.at);
            let mut plain = Bit::new();
            let marks = {
                let mut c = Bit::new();
                self.closes(&s, None, &mut c);
                c.n
            };
            plain.s(&bit.done()[marks..]);
            let ok = self.insert(plain.done());
            if inside == 1 {
                self.room(self.at);
            }
            return ok;
        }
        // A space at the break would begin the next line.
        let ok = self.insert(bit.done());
        while self.at < self.n && self.b[self.at] == b' ' {
            let at = self.at;
            self.replace(at, at + 1, b"");
        }
        ok
    }

    /// After a new empty paragraph at `at`: an empty line must follow it.
    pub(crate) fn room(&mut self, at: usize) {
        let r = &self.b[at..self.n];
        if !r.is_empty() && r != b"\n" && !r.starts_with(b"\n\n") {
            let more: &[u8] = if r.starts_with(b"\n") { b"\n" } else { b"\n\n" };
            self.replace(at, at, more);
            self.at = at;
        }
    }

    /// Backspace: the letter before the cursor; at a block's start first
    /// its bullet or heading goes, then it joins the one above.
    pub fn backspace(&mut self) -> bool {
        self.at = snap(self.text(), self.kind, self.at.min(self.n));
        let b = self.block();
        let begin = if b.what.is_object() { b.outer.0 } else { b.inner.0 };
        if self.at > begin {
            let mut from = begin;
            let mut to = self.at;
            tokens(self.text(), self.kind, &b, &mut |t| {
                if let Token::Letter(l) = t {
                    if l.at < self.at {
                        (from, to) = (l.at, l.at + l.len);
                    }
                }
            });
            if b.what.is_object() {
                return self.remove_object(&b);
            }
            let ok = self.replace(from, to, b"");
            self.at = from;
            self.tidy(from);
            return ok;
        }
        match b.what {
            What::Item { .. } | What::Head(_) | What::Quote => return self.set_block(What::Para),
            What::Cell { .. } => {
                self.at = crate::left(self.text(), self.kind, self.at);
                return true;
            }
            _ => {}
        }
        // The block above.
        let mut above: Option<Block> = None;
        blocks(self.text(), self.kind, &mut |x| {
            if x.outer.0 < b.outer.0 {
                above = Some(*x);
            }
        });
        let Some(a) = above else {
            if b.what == What::Empty
                && self.kind == Kind::Md
                && self.n > 0
                && self.b[b.outer.0.min(self.n - 1)] == b'\n'
            {
                return self.replace(b.outer.0, b.outer.0 + 1, b"");
            }
            return false;
        };
        if b.what == What::Empty {
            // One empty line less; the last one takes its divider along.
            let end = last_place(self, &a);
            if a.what == What::Empty || self.kind == Kind::Html {
                return self.replace(b.outer.0 - 1, b.outer.0, b"") && self.go(b.outer.0 - 1);
            }
            let below = self.b[b.outer.1..self.n].iter().take_while(|&&c| c == b'\n').count();
            let ok = if b.outer.1 >= self.n {
                self.replace(b.outer.0 - 1, b.outer.0, b"")
            } else {
                // `A\n\n|\n\nB` is `A\n\nB` again.
                let _ = below;
                self.replace(b.outer.0 - 1, b.outer.0 + 1, b"")
            };
            self.at = end;
            return ok;
        }
        if a.what.is_object() || matches!(a.what, What::Cell { .. }) || b.what == What::Code || a.what == What::Code {
            // Nothing to join with: the cursor goes up, and an empty
            // paragraph goes away.
            let to = last_place(self, &a);
            if b.inner.0 >= b.inner.1 && b.what == What::Para {
                self.replace(self.begin(&b), b.outer.1, b"");
            }
            return self.go(to);
        }
        if a.what == What::Empty {
            if self.kind == Kind::Md {
                return self.replace(a.outer.0, a.outer.1 + 1, b"");
            }
            return false;
        }
        let to = last_place(self, &a);
        // From the end of the words above to the start of these.
        let ok = self.replace(a.inner.1, b.inner.0, b"");
        self.at = to;
        self.tidy(to);
        ok
    }

    fn go(&mut self, at: usize) -> bool {
        self.at = at.min(self.n);
        true
    }

    fn remove_object(&mut self, b: &Block) -> bool {
        let from = self.begin(b);
        let ok = self.replace(from, b.outer.1, b"");
        self.at = snap(self.text(), self.kind, from);
        ok
    }

    /// Delete: the letter after the cursor, or the join with what is below.
    pub fn delete(&mut self) -> bool {
        let at = snap(self.text(), self.kind, self.at.min(self.n));
        let to = crate::right(self.text(), self.kind, at);
        if to == at {
            return false;
        }
        let same = block_at(self.text(), self.kind, at).outer == block_at(self.text(), self.kind, to).outer;
        self.at = to;
        if !same {
            // Bullets and headings go at once: this is one join.
            if matches!(self.block().what, What::Item { .. } | What::Head(_) | What::Quote) {
                self.set_block(What::Para);
            }
        }
        self.backspace()
    }

    /// Takes out what is marked from `s` to `e`: letters, and the ends of
    /// the blocks between; marks stay in pairs.
    pub fn delete_range(&mut self, mut s: usize, mut e: usize) -> bool {
        let first = block_at(self.text(), self.kind, s);
        let last = block_at(self.text(), self.kind, e);
        // From the end, so the places before stay true: `here` is where the
        // block at hand begins and only goes up, or the text gets shorter.
        let mut here = last.outer.0;
        loop {
            let mut b: Option<Block> = None;
            let mut up: Option<Block> = None;
            blocks(self.text(), self.kind, &mut |q| {
                if q.outer.0 <= here {
                    up = b;
                    b = Some(*q);
                }
            });
            let Some(b) = b else { break };
            here = b.outer.0;
            // The last letters side by side inside the marked part.
            let mut run: Option<(usize, usize)> = None;
            tokens(self.text(), self.kind, &b, &mut |t| {
                if let Token::Letter(l) = t {
                    if l.at >= s && l.at + l.len <= e {
                        match run {
                            Some((_, ref mut y)) if *y == l.at => *y = l.at + l.len,
                            _ => run = Some((l.at, l.at + l.len)),
                        }
                    }
                }
            });
            if let Some((x, y)) = run {
                e = e - (y - x);
                self.replace(x, y, b"");
                let from = self.begin(&b);
                if b.what.is_object() && from < b.outer.0 {
                    // A picture's width goes with it.
                    self.replace(from, b.outer.0, b"");
                    let k = b.outer.0 - from;
                    (s, e, here) = (s.min(from.max(s.saturating_sub(k))), e - k, from);
                }
                continue;
            }
            match up {
                Some(q) if q.outer.0 < here && here > s => here = q.outer.0,
                _ => break,
            }
        }
        self.at = s;
        // The blocks between are empty: the last joins the first.
        if first.outer.0 != last.outer.0 && !matches!(first.what, What::Cell { .. }) {
            for _ in 0..4096 {
                let me = block_at(self.text(), self.kind, s);
                let mut next: Option<Block> = None;
                blocks(self.text(), self.kind, &mut |q| {
                    if q.outer.0 > me.outer.0 && next.is_none() {
                        next = Some(*q);
                    }
                });
                let Some(q) = next else { break };
                // Has the last one come?
                let done = q.inner.0 < q.inner.1 || matches!(q.what, What::Cell { .. }) || q.what.is_object();
                if matches!(q.what, What::Cell { .. }) || q.what.is_object() {
                    break;
                }
                let n = self.n;
                self.replace(me.inner.1.max(s), q.inner.0, b"");
                if self.n >= n || done {
                    break;
                }
            }
        }
        self.at = s.min(self.n);
        self.tidy(self.at);
        self.at = snap(self.text(), self.kind, self.at);
        true
    }

    /// Pairs of marks with nothing in them go away around `at`.
    fn tidy(&mut self, at: usize) {
        for _ in 0..16 {
            let b = block_at(self.text(), self.kind, at.min(self.n));
            let mut open: Option<(Mark, usize, usize)> = None;
            let mut cut: Option<(usize, usize)> = None;
            tokens(self.text(), self.kind, &b, &mut |t| match t {
                Token::Open(m, a, n) => open = Some((m, a, n)),
                Token::Close(m, a, n) => {
                    if let Some((om, oa, on)) = open.take() {
                        if om == m && oa + on == a && cut.is_none() {
                            cut = Some((oa, a + n));
                        }
                    }
                }
                Token::Letter(_) => open = None,
            });
            if cut.is_none() && self.kind == Kind::Md && b.what != What::Code {
                // `****` and `[]()` are not read as marks at all.
                let t = &self.text()[b.inner.0..b.inner.1.max(b.inner.0)];
                for pair in ["****", "~~~~", "[]()", "``"] {
                    if let Some(k) = t.find(pair) {
                        // The end of one bold and the start of the next is a
                        // join; three stars more are not ours.
                        let b0 = b.inner.0 + k;
                        let more = self.b.get(b0 + pair.len()) == Some(&pair.as_bytes()[0]) && pair != "[]()";
                        if !more && cut.is_none() {
                            cut = Some((b0, b0 + pair.len()));
                        }
                    }
                }
            }
            let Some((a, e)) = cut else { return };
            self.replace(a, e, b"");
        }
    }

    /// Whether every letter from `s` to `e` has the mark.
    pub fn all(&self, m: Mark, s: usize, e: usize) -> bool {
        let (mut some, mut all) = (false, true);
        blocks(self.text(), self.kind, &mut |b| {
            if b.outer.1 < s || b.outer.0 > e {
                return;
            }
            let own = matches!(b.what, What::Head(_)) && m == Mark::Bold;
            tokens(self.text(), self.kind, b, &mut |t| {
                if let Token::Letter(l) = t {
                    if l.at >= s && l.at < e && l.ch != ' ' {
                        some = true;
                        all &= l.look.has(m) && !own;
                    }
                }
            });
        });
        some && all
    }

    /// Bold, italics, code or strike on the letters from `s` to `e`, or off
    /// when all have it. The new ends of the marked part.
    pub fn toggle(&mut self, m: Mark, s: usize, e: usize) -> (usize, usize) {
        let off = self.all(m, s, e);
        self.toggle_to(m, s, e, off)
    }

    /// The same when it is known whether the mark goes off: a long marked
    /// part is changed piece by piece.
    pub fn toggle_to(&mut self, m: Mark, s: usize, e: usize, off: bool) -> (usize, usize) {
        // How far from the text's end: what is changed is before it.
        let tail = self.n - e;
        let mut s = s;
        let mut upto = e;
        // One run at a time from the end, until none is left.
        for _ in 0..512 {
            let mut run: Option<(usize, usize)> = None;
            let mut last_end = usize::MAX;
            let bl = block_at(self.text(), self.kind, upto.max(s));
            if bl.what == What::Code || bl.what.is_object() {
                // No marks in code.
            } else {
                tokens(self.text(), self.kind, &bl, &mut |t| match t {
                    Token::Letter(l) if l.at >= s && l.at + l.len <= upto => {
                        let fits = l.look.has(m) == off || off && l.look.has(m);
                        if !fits || l.ch == OBJECT_ {
                            last_end = usize::MAX;
                            return;
                        }
                        match run {
                            Some((_, ref mut y)) if last_end == l.at => *y = l.at + l.len,
                            _ => run = Some((l.at, l.at + l.len)),
                        }
                        last_end = l.at + l.len;
                    }
                    // Taking off: one run goes over inner marks.
                    Token::Open(k, _, n) | Token::Close(k, _, n) if off && k != m => {
                        if last_end != usize::MAX {
                            last_end += n;
                        }
                    }
                    Token::Open(..) | Token::Close(..) => last_end = usize::MAX,
                    _ => {}
                });
            }
            let Some((mut a, mut b)) = run else {
                // The block above, if the marked part reaches it.
                let mut up = None;
                blocks(self.text(), self.kind, &mut |q| {
                    if q.outer.0 < bl.outer.0 && q.inner.1 >= s {
                        up = Some(q.inner.1);
                    }
                });
                match up {
                    Some(u) if u < upto || bl.outer.0 >= u => {
                        upto = u;
                        if u < s {
                            break;
                        }
                        continue;
                    }
                    _ => break,
                }
            };
            let whole = (a, b);
            if !off {
                while a < b && self.b[a] == b' ' {
                    a += 1;
                }
                while b > a && self.b[b - 1] == b' ' {
                    b -= 1;
                }
                if a < b {
                    self.replace(b, b, close_mark(self.kind, m));
                    self.replace(a, a, open_mark(self.kind, m));
                    if a <= s {
                        s = a + open_mark(self.kind, m).len();
                    }
                }
            } else {
                s = self.take_off(m, a, b, s);
            }
            if whole.0 <= s.min(whole.0) || whole.0 == 0 {
                // Nothing before it in this part.
                let more = whole.0;
                if more <= s {
                    break;
                }
            }
            upto = whole.0;
        }
        self.tidy(s);
        let end = self.n.saturating_sub(tail);
        self.tidy(end);
        let end = self.n.saturating_sub(tail);
        self.at = end;
        (s.min(end), end)
    }

    /// Takes the mark off `a..b`, which lies in one span of it.
    fn take_off(&mut self, m: Mark, a: usize, b: usize, s: usize) -> usize {
        let bl = block_at(self.text(), self.kind, a);
        // The span around: its marks, and whether letters stand between
        // them and the part.
        let (mut open, mut span) = (None, None);
        tokens(self.text(), self.kind, &bl, &mut |t| match t {
            Token::Open(k, x, n) if k == m => open = Some((x, n)),
            Token::Close(k, x, n) if k == m => {
                if let Some((o, on)) = open.take() {
                    if o < a && x >= b {
                        span = Some((o, on, x, n));
                    }
                }
            }
            _ => {}
        });
        let Some((o, on, c, cn)) = span else { return s };
        let (mut before, mut after) = (false, false);
        tokens(self.text(), self.kind, &bl, &mut |t| {
            if let Token::Letter(l) = t {
                before |= l.at > o && l.at < a;
                after |= l.at >= b && l.at < c;
            }
        });
        let (sa, sb) = (self.stack(a), self.stack(b));
        // The later end first.
        if after {
            let mut bit = Bit::new();
            self.closes(&inner_of(&sb, m), None, &mut bit);
            bit.s(&self.b[o..o + on]);
            self.opens(&inner_of(&sb, m), None, &mut bit);
            self.replace(b, b, bit.done());
        } else {
            self.replace(c, c + cn, b"");
        }
        if before {
            let mut bit = Bit::new();
            self.closes(&inner_of(&sa, m), None, &mut bit);
            bit.s(close_mark_like(self, o, m).done());
            self.opens(&inner_of(&sa, m), None, &mut bit);
            self.replace(a, a, bit.done());
            if a <= s {
                return a + bit.n;
            }
        } else {
            self.replace(o, o + on, b"");
            if o < s {
                return s - on;
            }
        }
        s
    }

    /// The word around the cursor.
    pub fn word(&self) -> Option<(usize, usize)> {
        let b = self.block();
        let at = snap(self.text(), self.kind, self.at);
        let mut run: Option<(usize, usize)> = None;
        let mut found = None;
        tokens(self.text(), self.kind, &b, &mut |t| {
            if let Token::Letter(l) = t {
                if l.ch.is_alphanumeric() {
                    let r = run.get_or_insert((l.at, l.at));
                    r.1 = l.at + l.len;
                    if r.0 < at && at < r.1 {
                        found = Some(*r);
                    } else if found.is_some_and(|f| f.0 == r.0) {
                        found = Some(*r);
                    }
                } else {
                    run = None;
                }
            }
        });
        found
    }

    /// Makes the cursor's block a paragraph, heading, item, quote or code.
    pub fn set_block(&mut self, what: What) -> bool {
        let b = self.block();
        let off = self.at.saturating_sub(b.inner.0);
        if matches!(b.what, What::Cell { .. }) || b.what.is_object() {
            return false;
        }
        if self.kind == Kind::Html {
            return self.set_block_html(&b, what, off);
        }
        // The lines of the words as one, except code.
        let mut end = b.inner.1.max(b.inner.0);
        if b.what == What::Code {
            // The fences go.
            self.replace(end, b.outer.1.max(end), b"");
            self.replace(b.outer.0, b.inner.0, b"");
            self.at = b.outer.0 + off;
            if what == What::Para {
                return true;
            }
            return self.set_block(what);
        }
        let mut at = b.inner.0 + off;
        if what != What::Code {
            let mut i = b.inner.0;
            while i < end {
                if self.b[i] == b'\n' {
                    let mut k = i + 1;
                    while k < end && matches!(self.b[k], b' ' | b'>') {
                        k += 1;
                    }
                    self.replace(i, k, b" ");
                    end -= k - i - 1;
                    at -= if at > i { (k - i - 1).min(at - i) } else { 0 };
                }
                i += 1;
            }
        }
        let mut bit = Bit::new();
        let listed = |w: What| matches!(w, What::Item { .. });
        // An item among items needs empty lines to be something else.
        let start = self.begin(&b);
        let above = start >= 2 && self.b[start - 1] == b'\n' && self.b[start - 2] != b'\n';
        if above && !(listed(what) && listed(b.what)) {
            if start < b.outer.0 {
                // Over its attributes, not between.
                self.replace(start, start, b"\n");
                let mut b = b;
                for p in [&mut b.outer.0, &mut b.outer.1, &mut b.inner.0, &mut b.inner.1] {
                    *p += 1;
                }
                self.at = b.inner.0 + off;
                return self.set_block(what);
            }
            bit.s(b"\n");
        }
        match what {
            What::Head(h) => {
                for _ in 0..h {
                    bit.s(b"#");
                }
                bit.s(b" ");
            }
            What::Item { depth, number, tick } => {
                for _ in 0..depth {
                    bit.s(b"  ");
                }
                if number > 0 {
                    digits(number, &mut bit);
                    bit.s(b". ");
                } else {
                    bit.s(b"- ");
                }
                match tick {
                    1 => bit.s(b"[ ] "),
                    2 => bit.s(b"[x] "),
                    _ => &mut bit,
                };
            }
            What::Quote => {
                bit.s(b"> ");
            }
            What::Code => {
                bit.s(b"```\n");
            }
            _ => {}
        }
        let tail = end;
        let below = self.b[tail..self.n].starts_with(b"\n")
            && self.b.get(tail + 1).is_some_and(|&c| tail + 1 < self.n && c != b'\n');
        if what == What::Code {
            self.replace(tail, tail, b"\n```");
        } else if below && !(listed(what) && listed(b.what)) {
            self.replace(tail, tail, b"\n");
        }
        let ok = self.replace(b.outer.0, b.inner.0, bit.done());
        self.at = at - b.inner.0 + b.outer.0 + bit.n;
        if ok && what == What::Para && b.inner.0 >= b.inner.1 {
            // An empty paragraph needs its empty lines to be seen.
            self.room(self.at);
        }
        ok
    }

    /// The same for every block from `s` to `e`; numbers count up. When
    /// all of them are that already, they become paragraphs again.
    pub fn set_blocks(&mut self, s: usize, e: usize, what: What) {
        let (s, e) = (snap(self.text(), self.kind, s), snap(self.text(), self.kind, e));
        let (a, z) = (block_at(self.text(), self.kind, s).outer.0, block_at(self.text(), self.kind, e).outer.0);
        // Their numbers in the text, and whether they are `what` now.
        let (mut first, mut last, mut k, mut all) = (0usize, 0usize, 0usize, true);
        let like = |x: What| alike(x, what);
        blocks(self.text(), self.kind, &mut |b| {
            if b.outer.0 == a {
                first = k;
            }
            if b.outer.0 >= a && b.outer.0 <= z {
                last = k;
                all &= like(b.what) || b.what == What::Empty && first != k;
            }
            k += 1;
        });
        self.make(first, last, a, if all { What::Para } else { what });
    }

    /// The same, but `what` stays `what` also where it is that already.
    pub fn set_blocks_to(&mut self, s: usize, e: usize, what: What) {
        let (s, e) = (snap(self.text(), self.kind, s), snap(self.text(), self.kind, e));
        let (a, z) = (block_at(self.text(), self.kind, s).outer.0, block_at(self.text(), self.kind, e).outer.0);
        let (mut first, mut last, mut k) = (0, 0, 0);
        blocks(self.text(), self.kind, &mut |b| {
            if b.outer.0 == a {
                first = k;
            }
            if b.outer.0 >= a && b.outer.0 <= z {
                last = k;
            }
            k += 1;
        });
        self.make(first, last, a, what);
    }

    /// Blocks number `first` to `last`, of which the first begins at `a`.
    fn make(&mut self, first: usize, last: usize, a: usize, what: What) {
        let mut count = 0;
        let at = self.at;
        let one = first == last;
        for k in first..=last {
            let mut b: Option<Block> = None;
            let mut before = None;
            let mut i = 0;
            blocks(self.text(), self.kind, &mut |q| {
                if i + 1 == k {
                    before = Some(q.what);
                }
                if i == k {
                    b = Some(*q);
                }
                i += 1;
            });
            let Some(b) = b else { break };
            if !one && b.what == What::Empty {
                continue;
            }
            self.at = if one { at } else { b.inner.0 };
            let mut w = what;
            if let What::Item { ref mut number, .. } = w {
                if *number > 0 {
                    if let (0, Some(What::Item { number: n, .. })) = (count, before) {
                        count = n;
                    }
                    count += 1;
                    *number = count;
                }
            }
            self.set_block(w);
        }
        if self.kind == Kind::Html {
            self.join_lists(a);
        }
    }

    /// Lists that stand side by side since a change after `from` are one.
    fn join_lists(&mut self, from: usize) {
        for tag in ["ul", "ol"] {
            let mut i = from.saturating_sub(6);
            while !self.text().is_char_boundary(i) {
                i -= 1;
            }
            let mut left = 256;
            while let Some(k) = self.text()[i..].find("</").filter(|_| left > 0) {
                left -= 1;
                let a = i + k;
                let r = &self.text()[a + 2..];
                let e = r.strip_prefix(tag).and_then(|r| r.strip_prefix('>')).and_then(|r| {
                    let r = r.trim_start();
                    let r = r.strip_prefix('<')?.strip_prefix(tag)?.strip_prefix('>')?;
                    Some(self.n - r.len())
                });
                match e {
                    Some(e) => {
                        self.replace(a, e, b"\n");
                        i = a;
                    }
                    None => i = a + 2,
                }
            }
        }
    }

    fn set_block_html(&mut self, b: &Block, what: What, off: usize) -> bool {
        let (mut open, mut close) = (Bit::new(), Bit::new());
        let was_item = matches!(b.what, What::Item { .. });
        let item = matches!(what, What::Item { .. });
        if was_item && !item {
            open.s(b"</ul>\n");
        }
        match what {
            What::Head(h) => {
                let h = [b'0' + h];
                open.s(b"<h").s(&h).s(b">");
                close.s(b"</h").s(&h).s(b">");
            }
            What::Item { number, .. } if !was_item => {
                let list: (&[u8], &[u8]) =
                    if number > 0 { (b"<ol><li>", b"</li></ol>") } else { (b"<ul><li>", b"</li></ul>") };
                open.s(list.0);
                close.s(list.1);
            }
            What::Item { .. } => return false,
            What::Quote => {
                open.s(b"<blockquote><p>");
                close.s(b"</p></blockquote>");
            }
            What::Code => {
                open.s(b"<pre>");
                close.s(b"</pre>");
            }
            _ => {
                open.s(b"<p>");
                close.s(b"</p>");
            }
        }
        if was_item && !item {
            close.s(b"\n<ul>");
        }
        let mut outer = b.outer;
        if b.what == What::Quote {
            // The tags of a quote of one paragraph go with it.
            let before = self.text()[..outer.0].trim_end();
            let after = &self.text()[outer.1..];
            let skip = after.len() - after.trim_start().len();
            if before.to_bytes_end("<blockquote>") && after.trim_start().starts_with("</blockquote>") {
                outer = (before.len() - 12, outer.1 + skip + 13);
            }
        }
        // `outer.1` may stop before an end tag that was never written.
        let ok = self.replace(b.inner.1, outer.1.max(b.inner.1), close.done())
            && self.replace(outer.0, b.inner.0, open.done());
        self.at = outer.0 + open.n + off;
        for empty in ["\n<ul></ul>", "<ul></ul>", "<ul>\n</ul>", "<ol>\n</ul>", "<ol></ul>"] {
            for _ in 0..2 {
                if let Some(k) = self.text().find(empty) {
                    self.replace(k, k + empty.len(), b"");
                }
            }
        }
        ok
    }

    /// Tab: the next cell (a new row after the last), or an item deeper;
    /// with Shift back.
    pub fn tab(&mut self, back: bool) -> bool {
        let b = self.block();
        match b.what {
            What::Cell { .. } => {
                let mut to: Option<usize> = None;
                let mut over = false;
                blocks(self.text(), self.kind, &mut |q| {
                    let cell = matches!(q.what, What::Cell { .. });
                    if back && cell && q.outer.0 < b.outer.0 {
                        to = Some(q.inner.0);
                    } else if !back && q.outer.0 > b.outer.0 && to.is_none() && !over {
                        match q.what {
                            What::Cell { row: 0, col: 0, .. } => over = true,
                            What::Cell { .. } => to = Some(q.inner.0),
                            _ => over = true,
                        }
                    }
                });
                match to {
                    Some(at) => self.go(at),
                    None if back => false,
                    None => self.add_row(&b),
                }
            }
            What::Item { depth, .. } if self.kind == Kind::Md => {
                if back {
                    depth > 0 && {
                        let at = self.at;
                        let ok = self.replace(b.outer.0, b.outer.0 + 2, b"");
                        self.at = at - 2;
                        ok
                    }
                } else {
                    depth < 5 && {
                        let at = self.at;
                        let ok = self.replace(b.outer.0, b.outer.0, b"  ");
                        self.at = at + 2;
                        ok
                    }
                }
            }
            _ => false,
        }
    }

    /// The words of the cell in `row`, `col` of the table around `near`.
    fn cell(&self, near: usize, row: u16, col: u8) -> Option<usize> {
        let mut to = None;
        let mut past = false;
        blocks(self.text(), self.kind, &mut |q| {
            if q.outer.0 <= near {
                return;
            }
            match q.what {
                What::Cell { row: 0, col: 0, .. } => past = true,
                What::Cell { row: r, col: c, .. } if !past && r == row && c == col => to = Some(q.inner.0),
                What::Cell { .. } => {}
                _ => past = true,
            }
        });
        to
    }

    /// A new row after the table's last one; the cursor in its first cell.
    fn add_row(&mut self, b: &Block) -> bool {
        let mut last = *b;
        let mut cols = 0u8;
        let mut past = false;
        blocks(self.text(), self.kind, &mut |q| match q.what {
            What::Cell { row: 0, col: 0, .. } if q.outer.0 > b.outer.0 => past = true,
            What::Cell { row: r, col, .. } if !past => {
                if q.outer.0 <= b.outer.0 && r == 0 && col == 0 {
                    cols = 0;
                }
                if r == 0 {
                    cols = cols.max(col + 1);
                }
                if q.outer.0 >= b.outer.0 {
                    last = *q;
                }
            }
            _ if q.outer.0 > b.outer.0 => past = true,
            _ => {}
        });
        let mut bit = Bit::new();
        if self.kind == Kind::Html {
            let r = &self.text()[last.outer.1..];
            let to = r.find("</tr>").map_or(last.outer.1, |k| last.outer.1 + k + 5);
            bit.s(b"\n<tr>");
            for _ in 0..cols.max(1) {
                bit.s(b"<td></td>");
            }
            bit.s(b"</tr>");
            self.at = to;
            return self.insert(bit.done()) && self.go(to + 9);
        }
        let to = last.outer.1
            + self.b[last.outer.1..self.n].iter().position(|&c| c == b'\n').unwrap_or(self.n - last.outer.1);
        bit.s(b"\n|");
        for _ in 0..cols.max(1) {
            bit.s(b"  |");
        }
        self.at = to;
        self.insert(bit.done()) && self.go(to + 3)
    }

    /// Puts in a block of its own after the cursor's: a line, a table, a
    /// picture. An empty line where the cursor stands is used up.
    fn put_block(&mut self, md: &[u8], html: &[u8]) -> usize {
        let b = self.block();
        let used = b.inner.0 >= b.inner.1 && matches!(b.what, What::Para | What::Empty);
        let html_kind = self.kind == Kind::Html;
        let mut end = b.outer.1;
        if let What::Cell { .. } = b.what {
            // After the whole table.
            let mut past = false;
            blocks(self.text(), self.kind, &mut |q| {
                if q.outer.0 >= b.outer.0 && !past {
                    match q.what {
                        What::Cell { .. } => end = q.outer.1,
                        _ => past = true,
                    }
                }
            });
            let r = &self.text()[end..];
            end += if html_kind { r.find("</table>").map_or(0, |k| k + 8) } else { r.find('\n').unwrap_or(r.len()) };
        }
        if html_kind {
            if used {
                self.replace(b.outer.0, b.outer.1, html);
                return b.outer.0;
            }
            self.replace(end, end, html);
            self.replace(end, end, b"\n");
            return end + 1;
        }
        if used {
            let at = self.begin(&b);
            self.replace(at, b.outer.1, md);
            self.room(at + md.len());
            return at;
        }
        self.replace(end, end, md);
        self.replace(end, end, b"\n\n");
        self.room(end + 2 + md.len());
        end + 2
    }

    /// A table of `rows` by `cols`, the first row its head.
    pub fn table(&mut self, rows: usize, cols: usize) -> bool {
        let (mut md, mut html) = (Bit::new(), Bit::new());
        html.s(b"<table>");
        for r in 0..rows {
            md.s(b"|");
            html.s(b"\n<tr>");
            for _ in 0..cols {
                md.s(b"  |");
                html.s(if r == 0 { b"<th></th>" } else { b"<td></td>" });
            }
            html.s(b"</tr>");
            if r == 0 {
                md.s(b"\n|");
                for _ in 0..cols {
                    md.s(b"---|");
                }
            }
            if r + 1 < rows {
                md.s(b"\n");
            }
        }
        html.s(b"\n</table>");
        let at = self.put_block(md.done(), html.done());
        self.go(at + if self.kind == Kind::Md { 2 } else { 16 })
    }

    pub fn rule(&mut self) -> bool {
        let at = self.put_block(b"---", b"<hr>");
        self.go(at + if self.kind == Kind::Md { 3 } else { 4 })
    }

    pub fn picture(&mut self, file: &str, words: &str) -> bool {
        let (mut md, mut html) = (Bit::new(), Bit::new());
        md.s(b"![").s(words.as_bytes()).s(b"](").s(file.as_bytes()).s(b")");
        html.s(b"<img src=\"").s(file.as_bytes()).s(b"\" alt=\"").s(words.as_bytes()).s(b"\">");
        let at = self.put_block(md.done(), html.done());
        self.go(at + if self.kind == Kind::Md { md.n } else { html.n })
    }

    /// A link to `address` on `s..e` (in one block), or with the address
    /// as its words. On a link already: its address changes, and an empty
    /// one takes the link off.
    pub fn link(&mut self, s: usize, e: usize, address: &str) -> bool {
        let b = block_at(self.text(), self.kind, s);
        let (mut open, mut on) = (None, None);
        tokens(self.text(), self.kind, &b, &mut |t| match t {
            Token::Open(Mark::Link, a, n) => open = Some((a, n)),
            Token::Close(Mark::Link, a, n) => {
                if let Some((o, k)) = open.take() {
                    if o <= s && s <= a + n {
                        on = Some((o, k, a, n));
                    }
                }
            }
            _ => {}
        });
        let html = self.kind == Kind::Html;
        let (mut first, mut last) = (Bit::new(), Bit::new());
        if html {
            first.s(b"<a href=\"").s(address.as_bytes()).s(b"\">");
            last.s(b"</a>");
        } else {
            first.s(b"[");
            last.s(b"](").s(address.as_bytes()).s(b")");
        }
        if let Some((o, k, a, n)) = on {
            if address.is_empty() {
                return self.replace(a, a + n, b"") && self.replace(o, o + k, b"");
            }
            return self.replace(a, a + n, last.done()) && self.replace(o, o + k, first.done());
        }
        if address.is_empty() {
            return false;
        }
        let e = e.min(b.inner.1.max(s));
        if s >= e {
            first.s(address.as_bytes()).s(last.done());
            self.at = s;
            return self.insert(first.done());
        }
        let ok = self.replace(e, e, last.done()) && self.replace(s, s, first.done());
        self.at = e + first.n + last.n;
        ok
    }
}

const OBJECT_: char = crate::OBJECT;

/// The marks opened inside the innermost `m`.
fn inner_of(s: &Stack, m: Mark) -> Stack {
    let mut r = Stack::new();
    if let Some(k) = s.m[..s.n].iter().rposition(|x| x.0 == m) {
        for x in &s.m[k + 1..s.n] {
            r.open(x.0, x.1, x.2);
        }
    }
    r
}

/// The end for the mark that begins at `o`, spelt as it was: `__`, `</b>`.
fn close_mark_like(t: &Text, o: usize, m: Mark) -> Bit {
    let mut bit = Bit::new();
    if t.kind == Kind::Html {
        let name = t.b[o + 1..t.n].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
        bit.s(b"</").s(&t.b[o + 1..o + 1 + name]).s(b">");
    } else {
        let n = close_mark(Kind::Md, m).len();
        bit.s(&t.b[o..o + n]);
    }
    bit
}

fn digits(n: u16, out: &mut Bit) {
    let mut d = [0u8; 5];
    let mut k = 5;
    let mut n = n;
    loop {
        k -= 1;
        d[k] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    out.s(&d[k..]);
}

/// The last place of a block.
fn last_place(t: &Text, b: &Block) -> usize {
    let mut at = if b.what.is_object() { b.outer.0 } else { b.inner.0 };
    tokens(t.text(), t.kind, b, &mut |k| {
        if let Token::Letter(l) = k {
            at = l.at + l.len;
        }
    });
    at
}

trait EndsWith {
    fn to_bytes_end(&self, s: &str) -> bool;
}
impl EndsWith for &str {
    fn to_bytes_end(&self, s: &str) -> bool {
        self.len() >= s.len() && self.as_bytes()[self.len() - s.len()..].eq_ignore_ascii_case(s.as_bytes())
    }
}

/// The look the next letter gets, for the lit buttons.
pub fn look_here(t: &Text) -> Look {
    look_at(t.text(), t.kind, t.at)
}

/// Every place, for tests and for the window's own moves.
pub fn all_places(text: &str, kind: Kind, f: &mut dyn FnMut(usize)) {
    places(text, kind, f)
}
