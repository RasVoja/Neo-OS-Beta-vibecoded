//! The Markdown side: a byte writer, a Markdown writer that opens and
//! closes `**`, `*` and `` ` `` only when the look changes, and a reader
//! of the Markdown that Quill writes (blocks and inline marks).

/// Writes into a caller's buffer; `full` once something did not fit.
pub struct Out<'a> {
    pub b: &'a mut [u8],
    pub n: usize,
    pub full: bool,
}

impl<'a> Out<'a> {
    pub fn new(b: &'a mut [u8]) -> Self {
        Out { b, n: 0, full: false }
    }
    pub fn s(&mut self, t: &str) {
        self.bytes(t.as_bytes());
    }
    pub fn bytes(&mut self, t: &[u8]) {
        match self.b.get_mut(self.n..self.n + t.len()) {
            Some(d) => {
                d.copy_from_slice(t);
                self.n += t.len();
            }
            None => self.full = true,
        }
    }
    /// Text with `< > & "` made safe for XML.
    pub fn esc(&mut self, t: &str) {
        let mut from = 0;
        for (i, c) in t.char_indices() {
            let r = match c {
                '<' => "&lt;",
                '>' => "&gt;",
                '&' => "&amp;",
                '"' => "&quot;",
                _ => continue,
            };
            self.s(&t[from..i]);
            self.s(r);
            from = i + 1;
        }
        self.s(&t[from..]);
    }
    pub fn num(&mut self, v: usize) {
        let mut d = [0u8; 20];
        let mut i = d.len();
        let mut v = v;
        loop {
            i -= 1;
            d[i] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.bytes(&d[i..]);
    }
    pub fn last(&self) -> Option<u8> {
        self.n.checked_sub(1).map(|i| self.b[i])
    }
}

/// How a piece of text looks.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Look {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
}

/// What kind of paragraph is being written to Markdown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Para {
    Plain,
    Heading(u8),
    Quote,
    /// A list item: numbered or not, its level from 0, its number.
    Item {
        numbered: bool,
        level: u8,
        no: u32,
    },
    /// A table cell: the column from 0 (row and cells written around it).
    Cell,
}

/// Builds Markdown paragraph by paragraph. The prefix (`# `, `- `, `> `)
/// waits for the first letter, so empty paragraphs leave nothing.
pub struct MdOut<'a> {
    pub o: Out<'a>,
    para: Para,
    started: bool,
    prev: Option<Para>,
    look: Look,
    /// Inside a link: the target, written at its end.
    pub lost: u32,
    /// Table rows written so far in this table (the line under the first).
    pub rows: u32,
    cols: u32,
    cell_col: u32,
    row_open: bool,
    /// Spaces and tabs waiting for the next letters.
    ws_b: [u8; 64],
    ws: usize,
    /// The kind of the list at the top level, while in a list.
    top: Option<bool>,
}

impl<'a> MdOut<'a> {
    pub fn new(b: &'a mut [u8]) -> Self {
        MdOut {
            o: Out::new(b),
            para: Para::Plain,
            started: false,
            prev: None,
            look: Look::default(),
            lost: 0,
            rows: 0,
            cols: 0,
            cell_col: 0,
            row_open: false,
            ws_b: [0; 64],
            ws: 0,
            top: None,
        }
    }

    pub fn start(&mut self, p: Para) {
        if self.started {
            self.end();
        }
        self.para = p;
        self.started = false;
    }

    fn prefix(&mut self) {
        if self.started {
            return;
        }
        self.started = true;
        if let Para::Cell = self.para {
            if !self.row_open {
                self.sep_before(Para::Cell);
                self.o.s("|");
                self.row_open = true;
                self.cell_col = 0;
            }
            self.o.s(" ");
            return;
        }
        self.sep_before(self.para);
        self.top = match self.para {
            Para::Item { numbered, level: 0, .. } => Some(numbered),
            Para::Item { .. } => self.top,
            _ => None,
        };
        match self.para {
            Para::Plain | Para::Cell => {}
            Para::Heading(l) => {
                for _ in 0..l.clamp(1, 6) {
                    self.o.s("#");
                }
                self.o.s(" ");
            }
            Para::Quote => self.o.s("> "),
            Para::Item { numbered, level, no } => {
                for _ in 0..level.min(8) {
                    self.o.s("  ");
                }
                if numbered {
                    self.o.num(no as usize);
                    self.o.s(". ");
                } else {
                    self.o.s("- ");
                }
            }
        }
    }

    fn sep_before(&mut self, p: Para) {
        let Some(prev) = self.prev else { return };
        // Items of one list stay together; a bullet list and a numbered
        // one side by side get a blank line, as two lists.
        let tight = match (prev, p) {
            (Para::Item { .. }, Para::Item { numbered, level, .. }) => level > 0 || self.top == Some(numbered),
            (Para::Cell, Para::Cell) => true,
            _ => false,
        };
        self.o.s(if tight { "\n" } else { "\n\n" });
    }

    /// Ends the paragraph (closes marks). In a cell, the cell stays open
    /// until `cell_end`.
    pub fn end(&mut self) {
        self.set_look(Look::default());
        self.ws = 0;
        if self.started && self.para != Para::Cell {
            self.prev = Some(self.para);
        }
        self.started = false;
    }

    /// Ends a table cell: ` |`.
    pub fn cell_end(&mut self) {
        self.set_look(Look::default());
        self.ws = 0;
        if !self.row_open {
            // An empty first cell still makes a row.
            self.para = Para::Cell;
            self.prefix();
        }
        while self.o.n > 0 && self.o.last() == Some(b' ') {
            self.o.n -= 1;
        }
        self.o.s(if self.o.last() == Some(b'|') { "  |" } else { " |" });
        self.started = false;
        self.cell_col += 1;
        self.para = Para::Cell;
    }

    /// Ends a table row; under the first row the `|---|` line.
    pub fn row_end(&mut self) {
        if !self.row_open {
            return;
        }
        self.row_open = false;
        self.prev = Some(Para::Cell);
        if self.rows == 0 {
            self.cols = self.cell_col.max(1);
            self.o.s("\n|");
            for _ in 0..self.cols {
                self.o.s("---|");
            }
        }
        self.rows += 1;
    }

    pub fn table_end(&mut self) {
        self.row_end();
        self.rows = 0;
        self.prev = Some(Para::Plain);
        self.para = Para::Plain;
    }

    pub fn in_cell(&self) -> bool {
        self.para == Para::Cell
    }

    fn set_look(&mut self, l: Look) {
        let was = self.look;
        if was == l {
            return;
        }
        // Close in the reverse order of opening (code, italic, bold).
        let closing = |on: bool, now: bool| on && !now;
        let code_change = was.code != l.code;
        if was.code && (code_change || closing(was.italic, l.italic) || closing(was.bold, l.bold)) {
            self.o.s("`");
            self.look.code = false;
        }
        if was.italic && (was.italic != l.italic || closing(was.bold, l.bold)) {
            self.o.s("*");
            self.look.italic = false;
        }
        if was.bold && !l.bold {
            self.o.s("**");
            self.look.bold = false;
        }
        if l.bold && !self.look.bold {
            self.o.s("**");
        }
        if l.italic && !self.look.italic {
            self.o.s("*");
        }
        if l.code && !self.look.code {
            self.o.s("`");
        }
        self.look = l;
    }

    /// Text in the paragraph, with its look. Line ends become spaces
    /// except where `line_break` is called. White space waits until the
    /// next letters, so marks close before it (`**word** next`, never
    /// `**word **next`).
    pub fn text(&mut self, t: &str, l: Look) {
        if t.is_empty() {
            return;
        }
        let body = t.trim_matches(|c: char| c.is_whitespace());
        let lead = &t[..t.len() - t.trim_start_matches(|c: char| c.is_whitespace()).len()];
        if body.is_empty() {
            if self.started || self.para == Para::Cell {
                self.wait(t);
            }
            return;
        }
        self.prefix();
        self.wait(lead);
        if self.ws > 0 {
            // Close what goes off before the spaces, open what comes after.
            let keep = Look {
                bold: self.look.bold && l.bold,
                italic: self.look.italic && l.italic,
                code: self.look.code && l.code,
            };
            self.set_look(keep);
            self.flush_ws();
        }
        self.set_look(l);
        self.plain(body);
        let trail = &t[lead.len() + body.len()..];
        self.wait(trail);
    }

    fn wait(&mut self, t: &str) {
        for c in t.chars() {
            if self.ws < self.ws_b.len() {
                self.ws_b[self.ws] = if c == '\t' { b'\t' } else { b' ' };
                self.ws += 1;
            }
        }
    }

    fn flush_ws(&mut self) {
        let (b, n) = (self.ws_b, self.ws);
        self.ws = 0;
        for &c in &b[..n] {
            self.o.bytes(&[c]);
        }
    }

    fn plain(&mut self, t: &str) {
        for c in t.chars() {
            let mut b = [0u8; 4];
            let s = match c {
                '\n' | '\r' => " ",
                '|' if self.para == Para::Cell => "\\|",
                _ => c.encode_utf8(&mut b),
            };
            self.o.s(s);
        }
    }

    /// A line break inside the paragraph (Word's Shift+Enter).
    pub fn line_break(&mut self) {
        if !self.started {
            return;
        }
        let l = self.look;
        self.set_look(Look::default());
        self.ws = 0;
        if self.para == Para::Cell {
            self.o.s(" ");
        } else {
            self.o.s("\n");
            if self.para == Para::Quote {
                self.o.s("> ");
            }
        }
        self.set_look(l);
    }

    pub fn tab(&mut self) {
        if self.started {
            self.wait("\t");
        }
    }

    /// Starts and ends a link: `[` ... `](target)`.
    pub fn link_start(&mut self) {
        self.prefix();
        self.set_look(Look::default());
        self.flush_ws();
        self.o.s("[");
    }
    pub fn link_end(&mut self, target: &str) {
        self.set_look(Look::default());
        self.ws = 0;
        self.o.s("](");
        crate::xml::decode(target, |p| self.o.s(p));
        self.o.s(")");
    }

    /// Ends the document; returns the bytes written.
    pub fn finish(mut self) -> Result<usize, crate::Error> {
        if self.row_open {
            self.table_end();
        }
        self.end();
        if self.o.n > 0 && self.o.last() != Some(b'\n') {
            self.o.s("\n");
        }
        if self.o.full {
            return Err(crate::Error::TooBig);
        }
        Ok(self.o.n)
    }
}

// ------------------------------------------------------------ reading Markdown

/// One block of Quill's Markdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block<'a> {
    Heading(u8, &'a str),
    /// Lines of one paragraph (each line ends with a line break but the last).
    Para(&'a str),
    /// Lines of a quote, each still with its `>`.
    Quote(&'a str),
    Item {
        numbered: bool,
        level: u8,
        text: &'a str,
    },
    /// One line of a fenced code block.
    Code(&'a str),
    /// The rows of a table, `|` lines (the `|---|` line still among them).
    Table(&'a str),
    Rule,
}

pub struct Blocks<'a> {
    s: &'a str,
    pos: usize,
    fence: bool,
}

pub fn blocks(s: &str) -> Blocks<'_> {
    Blocks { s, pos: 0, fence: false }
}

fn item(line: &str) -> Option<(bool, u8, &str)> {
    let lead = line.len() - line.trim_start_matches([' ', '\t']).len();
    let t = &line[lead..];
    let level = (lead / 2).min(8) as u8;
    for m in ["- ", "* ", "+ "] {
        if let Some(r) = t.strip_prefix(m) {
            return Some((false, level, r));
        }
    }
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits) {
        let r = &t[digits..];
        if let Some(r) = r.strip_prefix(". ").or_else(|| r.strip_prefix(") ")) {
            return Some((true, level, r));
        }
    }
    None
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let l = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&l) && line.as_bytes().get(l) == Some(&b' ') {
        return Some((l as u8, line[l + 1..].trim()));
    }
    None
}

fn is_rule(t: &str) -> bool {
    let t = t.trim();
    t.len() >= 3 && (t.bytes().all(|b| b == b'-') || t.bytes().all(|b| b == b'*') || t.bytes().all(|b| b == b'_'))
}

impl<'a> Blocks<'a> {
    fn line(&self, at: usize) -> (&'a str, usize) {
        let r = &self.s[at..];
        match r.find('\n') {
            Some(e) => (r[..e].trim_end_matches('\r'), at + e + 1),
            None => (r.trim_end_matches('\r'), self.s.len()),
        }
    }
}

impl<'a> Iterator for Blocks<'a> {
    type Item = Block<'a>;
    fn next(&mut self) -> Option<Block<'a>> {
        loop {
            if self.pos >= self.s.len() {
                return None;
            }
            let start = self.pos;
            let (line, next) = self.line(start);
            self.pos = next;
            if line.trim_start().starts_with("```") {
                self.fence = !self.fence;
                continue;
            }
            if self.fence {
                return Some(Block::Code(line));
            }
            let t = line.trim_end();
            if t.trim().is_empty() {
                continue;
            }
            if let Some((l, h)) = heading(t) {
                return Some(Block::Heading(l, h));
            }
            if is_rule(t) {
                return Some(Block::Rule);
            }
            if let Some((numbered, level, text)) = item(t) {
                return Some(Block::Item { numbered, level, text: text.trim() });
            }
            // A run of lines of the same kind.
            let kind = if t.starts_with('>') {
                1
            } else if t.trim_start().starts_with('|') {
                2
            } else {
                0
            };
            let mut end = start + line.len();
            loop {
                if self.pos >= self.s.len() {
                    break;
                }
                let (l2, n2) = self.line(self.pos);
                let t2 = l2.trim_end();
                let same = match kind {
                    1 => t2.starts_with('>'),
                    2 => t2.trim_start().starts_with('|'),
                    _ => {
                        !t2.trim().is_empty()
                            && heading(t2).is_none()
                            && item(t2).is_none()
                            && !is_rule(t2)
                            && !t2.starts_with('>')
                            && !t2.trim_start().starts_with('|')
                            && !t2.trim_start().starts_with("```")
                    }
                };
                if !same {
                    break;
                }
                end = self.pos + l2.len();
                self.pos = n2;
            }
            let body = self.s[start..end].trim_end_matches(['\r', '\n']);
            return Some(match kind {
                1 => Block::Quote(body),
                2 => Block::Table(body),
                _ => Block::Para(body),
            });
        }
    }
}

/// One piece of inline Markdown: text with its look and maybe a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seg<'a> {
    pub text: &'a str,
    pub look: Look,
    pub link: Option<&'a str>,
}

/// Calls `f` with the pieces of one line: `**bold**`, `*italic*` or
/// `_italic_`, `` `code` ``, `[text](link)`, `\*` for a plain star.
pub fn inline<'a>(s: &'a str, f: &mut dyn FnMut(Seg<'a>)) {
    let mut look = Look::default();
    let mut rest = s;
    let mut run = 0usize; // bytes of plain text gathered at the start of `rest`
    let flush = |rest: &'a str, run: usize, look: Look, f: &mut dyn FnMut(Seg<'a>)| {
        if run > 0 {
            f(Seg { text: &rest[..run], look, link: None });
        }
    };
    while run < rest.len() {
        let r = &rest[run..];
        let c = r.chars().next().unwrap_or(' ');
        if look.code {
            if c == '`' {
                flush(rest, run, look, f);
                look.code = false;
                rest = &r[1..];
                run = 0;
            } else {
                run += c.len_utf8();
            }
            continue;
        }
        if c == '\\' && r.len() > 1 && r.as_bytes()[1].is_ascii_punctuation() {
            flush(rest, run, look, f);
            f(Seg { text: &r[1..2], look, link: None });
            rest = &r[2..];
            run = 0;
            continue;
        }
        if r.starts_with("**") || r.starts_with("__") {
            flush(rest, run, look, f);
            look.bold = !look.bold;
            rest = &r[2..];
            run = 0;
            continue;
        }
        let word_inside = |r: &str| {
            // `_` inside a word (snake_case) is a letter, not a mark.
            let before = rest[..run].chars().last();
            let after = r[1..].chars().next();
            c == '_' && before.is_some_and(char::is_alphanumeric) && after.is_some_and(char::is_alphanumeric)
        };
        if (c == '*' || c == '_') && !word_inside(r) {
            flush(rest, run, look, f);
            look.italic = !look.italic;
            rest = &r[1..];
            run = 0;
            continue;
        }
        if c == '`' {
            flush(rest, run, look, f);
            look.code = true;
            rest = &r[1..];
            run = 0;
            continue;
        }
        if c == '[' {
            if let Some((text, after)) = r[1..].split_once("](").filter(|(t, _)| !t.contains(']')) {
                if let Some((link, tail)) = after.split_once(')') {
                    flush(rest, run, look, f);
                    f(Seg { text, look, link: Some(link.trim()) });
                    rest = tail;
                    run = 0;
                    continue;
                }
            }
        }
        run += c.len_utf8();
    }
    flush(rest, run, look, f);
}

/// The cells of one table line `| a | b |`.
pub fn cells(line: &str) -> Cells<'_> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = if t.ends_with('|') && !t.ends_with("\\|") { &t[..t.len() - 1] } else { t };
    Cells { rest: Some(t) }
}

/// The cells of a table line; `\|` stays inside its cell.
pub struct Cells<'a> {
    rest: Option<&'a str>,
}

impl<'a> Iterator for Cells<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let r = self.rest?;
        let b = r.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'\\' {
                i += 2;
                continue;
            }
            if b[i] == b'|' {
                self.rest = Some(&r[i + 1..]);
                return Some(r[..i].trim());
            }
            i += 1;
        }
        self.rest = None;
        Some(r.trim())
    }
}

/// True for the `|---|:--:|` line under a table's first row.
pub fn is_table_rule(line: &str) -> bool {
    let mut any = false;
    for c in cells(line) {
        if c.is_empty() || !c.bytes().all(|b| matches!(b, b'-' | b':' | b' ')) {
            return false;
        }
        any = true;
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::vec::Vec;

    #[test]
    fn blocks_of_quill_markdown() {
        let md = "# Naslov\n\nPrvi red\ndrugi red\n\n- a\n  - b\n1. c\n\n> citat\n> dva\n\n| x | y |\n|---|---|\n| 1 | 2 |\n\n```\nkod\n```\n---\n";
        let v: Vec<Block> = blocks(md).collect();
        assert_eq!(v[0], Block::Heading(1, "Naslov"));
        assert_eq!(v[1], Block::Para("Prvi red\ndrugi red"));
        assert_eq!(v[2], Block::Item { numbered: false, level: 0, text: "a" });
        assert_eq!(v[3], Block::Item { numbered: false, level: 1, text: "b" });
        assert_eq!(v[4], Block::Item { numbered: true, level: 0, text: "c" });
        assert_eq!(v[5], Block::Quote("> citat\n> dva"));
        assert_eq!(v[6], Block::Table("| x | y |\n|---|---|\n| 1 | 2 |"));
        assert_eq!(v[7], Block::Code("kod"));
        assert_eq!(v[8], Block::Rule);
        assert_eq!(v.len(), 9);
    }

    #[test]
    fn table_cells() {
        let v: Vec<&str> = cells("| a | b\\|c |  |").collect();
        assert_eq!(v, ["a", "b\\|c", ""]);
        assert!(is_table_rule("|---|:-:|"));
        assert!(!is_table_rule("| a |"));
    }

    #[test]
    fn inline_marks() {
        let mut v = Vec::new();
        inline("a **b *c*** `d*` [e](http://x) snake_case", &mut |s| v.push(s));
        let t: Vec<(&str, bool, bool, bool, Option<&str>)> =
            v.iter().map(|s| (s.text, s.look.bold, s.look.italic, s.look.code, s.link)).collect();
        assert_eq!(
            t,
            [
                ("a ", false, false, false, None),
                ("b ", true, false, false, None),
                ("c", true, true, false, None),
                (" ", false, false, false, None),
                ("d*", false, false, true, None),
                (" ", false, false, false, None),
                ("e", false, false, false, Some("http://x")),
                (" snake_case", false, false, false, None),
            ]
        );
    }

    #[test]
    fn md_out_marks_and_lists() {
        let mut buf = [0u8; 256];
        let mut m = MdOut::new(&mut buf);
        m.start(Para::Heading(2));
        m.text("Naslov", Look::default());
        m.start(Para::Plain);
        m.text("", Look::default());
        m.start(Para::Plain);
        let b = Look { bold: true, ..Look::default() };
        m.text("Ovo je ", Look::default());
        m.text("deb", b);
        m.text("elo ", b);
        m.text("i ", Look::default());
        m.text("kurziv", Look { italic: true, ..Look::default() });
        m.start(Para::Item { numbered: false, level: 0, no: 1 });
        m.text("jedan", Look::default());
        m.start(Para::Item { numbered: true, level: 1, no: 1 });
        m.text("dva", Look::default());
        let n = m.finish().unwrap();
        assert_eq!(
            core::str::from_utf8(&buf[..n]).unwrap(),
            "## Naslov\n\nOvo je **debelo** i *kurziv*\n\n- jedan\n  1. dva\n"
        );
    }
}
