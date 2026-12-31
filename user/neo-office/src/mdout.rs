//! The Markdown side: a byte writer and a Markdown writer that opens and
//! closes `**`, `*`, `` ` `` and `[words]{size=14}` only when the look
//! changes. Reading Markdown is `neo-page.library`'s work, so a document
//! goes out exactly as Quill shows it.

use neo_page::rich::Attrs;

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
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Look<'t> {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub rich: Attrs<'t>,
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
    /// A line of a code block.
    Code,
    /// A table cell: the column from 0 (row and cells written around it).
    Cell,
}

/// Builds Markdown paragraph by paragraph. The prefix (`# `, `- `, `> `)
/// waits for the first letter; a paragraph with none is an empty line.
pub struct MdOut<'a, 't> {
    pub o: Out<'a>,
    para: Para,
    /// The paragraph's attributes, for the line over it.
    pub attrs: Attrs<'t>,
    open: bool,
    started: bool,
    /// A box of a to-do list was just written.
    boxed: bool,
    prev: Option<Para>,
    look: Look<'t>,
    pub lost: u32,
    /// Table rows written so far in this table (the line under the first).
    pub rows: u32,
    pub cols: u32,
    cell_col: u32,
    row_open: bool,
    /// Spaces and tabs waiting for the next letters.
    ws_b: [u8; 64],
    ws: usize,
    /// The kind of the list at the top level, while in a list.
    top: Option<bool>,
    /// Empty paragraphs since the last one with words.
    empty: u32,
    /// The next words begin a page.
    pub break_page: bool,
    /// The table's `:--:` marks, by its first row.
    pub align: [u8; 12],
}

impl<'a, 't> MdOut<'a, 't> {
    pub fn new(b: &'a mut [u8]) -> Self {
        MdOut {
            o: Out::new(b),
            para: Para::Plain,
            attrs: Attrs::default(),
            open: false,
            started: false,
            boxed: false,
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
            empty: 0,
            break_page: false,
            align: [0; 12],
        }
    }

    pub fn start(&mut self, p: Para) {
        if self.started {
            self.end();
        }
        self.para = p;
        self.open = true;
        self.started = false;
        self.attrs = Attrs::default();
    }

    /// The paragraph's kind, known only after its start.
    pub fn turn(&mut self, p: Para) {
        if !self.started {
            self.para = p;
        }
    }

    fn write_attrs(&mut self) {
        if !self.attrs.is_empty() {
            self.o.s("{");
            let a = self.attrs;
            a.write(&mut |s| self.o.s(s));
            self.o.s("}\n");
        }
    }

    fn prefix(&mut self) {
        if self.started {
            return;
        }
        self.started = true;
        if let Para::Cell = self.para {
            if !self.row_open {
                self.sep_before(Para::Cell);
                if self.rows == 0 {
                    self.write_attrs();
                }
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
        if self.para == Para::Code {
            if self.prev != Some(Para::Code) {
                self.o.s("```\n");
            }
            return;
        }
        self.attrs.page |= core::mem::take(&mut self.break_page) && self.prev.is_some();
        self.write_attrs();
        match self.para {
            Para::Heading(l) => {
                for _ in 0..l.clamp(1, 6) {
                    self.o.s("#");
                }
                self.o.s(" ");
            }
            Para::Quote => self.o.s("> "),
            Para::Item { numbered, level, no } => {
                for _ in 0..level.min(5) {
                    self.o.s("  ");
                }
                if numbered {
                    self.o.num(no as usize);
                    self.o.s(". ");
                } else {
                    self.o.s("- ");
                }
            }
            _ => {}
        }
    }

    fn sep_before(&mut self, p: Para) {
        let empty = core::mem::take(&mut self.empty);
        let Some(prev) = self.prev else { return };
        if prev == Para::Code {
            if p == Para::Code {
                return self.o.s("\n");
            }
            self.o.s("\n```");
        }
        // Items of one list stay together; a bullet list and a numbered
        // one side by side get a blank line, as two lists.
        let tight = match (prev, p) {
            (Para::Item { .. }, Para::Item { numbered, level, .. }) => level > 0 || self.top == Some(numbered),
            (Para::Cell, Para::Cell) => true,
            _ => false,
        };
        self.o.s(if tight && empty == 0 { "\n" } else { "\n\n" });
        // One empty paragraph must stand between two tables: not counted.
        let empty =
            if prev == Para::Plain && self.rows == 0 && p == Para::Cell { empty.saturating_sub(1) } else { empty };
        if empty > 0 && !tight {
            for _ in 0..=empty.min(40) {
                self.o.s("\n");
            }
        }
    }

    /// Ends the paragraph (closes marks). In a cell, the cell stays open
    /// until `cell_end`.
    pub fn end(&mut self) {
        self.set_look(Look::default());
        self.ws = 0;
        if self.para != Para::Cell {
            if self.started {
                self.prev = Some(self.para);
            } else if self.open {
                if self.para == Para::Code && self.prev == Some(Para::Code) {
                    self.o.s("\n");
                } else if self.attrs.page {
                    // The page break waits for the next words.
                    self.break_page = true;
                } else {
                    self.empty += 1;
                }
            }
        }
        self.open = false;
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

    /// The cell at hand is part of the one above it.
    pub fn up(&mut self) {
        self.set_look(Look::default());
        self.ws = 0;
        self.prefix();
        self.o.s("^^");
    }

    /// The cell just ended goes on over `more` columns.
    pub fn cell_wide(&mut self, more: usize) {
        for _ in 0..more.min(11) {
            self.o.s("|");
            self.cell_col += 1;
        }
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
            for k in 0..self.cols as usize {
                self.o.s(match self.align.get(k) {
                    Some(1) => ":-:|",
                    Some(2) => "--:|",
                    _ => "---|",
                });
            }
        }
        self.rows += 1;
    }

    pub fn table_end(&mut self) {
        self.row_end();
        self.rows = 0;
        self.align = [0; 12];
        self.prev = Some(Para::Plain);
        self.para = Para::Plain;
        self.open = false;
        self.empty = 0;
    }

    pub fn in_cell(&self) -> bool {
        self.para == Para::Cell
    }

    /// The column of the cell being written.
    pub fn column(&self) -> usize {
        if self.row_open {
            self.cell_col as usize
        } else {
            0
        }
    }

    /// A picture: a paragraph of its own when nothing stands in this one.
    pub fn picture(&mut self, dir: &str, file: &str, words: &str, set: &Attrs<'t>) {
        let alone = !self.started && self.para != Para::Cell;
        if alone {
            self.para = Para::Plain;
            self.attrs =
                Attrs { page: self.attrs.page, align: set.align, side: set.side, width: set.width, ..Attrs::default() };
        }
        self.prefix();
        self.set_look(Look::default());
        self.flush_ws();
        self.o.s("![");
        crate::xml::decode(words, |p| {
            for c in p.chars().filter(|c| !matches!(c, '[' | ']' | '\n')) {
                self.o.s(c.encode_utf8(&mut [0; 4]));
            }
        });
        self.o.s("](");
        self.o.s(dir);
        self.o.s("/");
        self.o.s(file);
        self.o.s(")");
        if alone {
            // What follows in the same paragraph is another one.
            self.end();
            self.para = Para::Plain;
        }
    }

    fn set_look(&mut self, l: Look<'t>) {
        let was = self.look;
        if was == l {
            return;
        }
        let same = [
            was.rich == l.rich,
            was.bold == l.bold,
            was.italic == l.italic,
            was.strike == l.strike,
            was.code == l.code,
        ];
        let level = same.iter().position(|s| !s).unwrap_or(5);
        let on = |c: &Look| [!c.rich.is_empty(), c.bold, c.italic, c.strike, c.code];
        const MARKS: [&str; 5] = ["[", "**", "*", "~~", "`"];
        for k in (level..5).rev().filter(|&k| on(&was)[k]) {
            if k == 0 {
                self.o.s("]{");
                was.rich.write(&mut |s| self.o.s(s));
                self.o.s("}");
            } else {
                self.o.s(MARKS[k]);
            }
        }
        for k in (level..5).filter(|&k| on(&l)[k]) {
            self.o.s(MARKS[k]);
        }
        self.look = l;
    }

    /// Text in the paragraph, with its look. Line ends become spaces
    /// except where `line_break` is called. White space waits until the
    /// next letters, so marks close before it (`**word** next`, never
    /// `**word **next`).
    pub fn text(&mut self, t: &str, l: Look<'t>) {
        // One space stands after a box, whatever came with it.
        let t = if self.boxed { t.trim_start() } else { t };
        if t.is_empty() {
            return;
        }
        self.boxed = false;
        let body = t.trim_matches(|c: char| c.is_whitespace());
        let lead = &t[..t.len() - t.trim_start_matches(|c: char| c.is_whitespace()).len()];
        if self.para == Para::Code {
            self.prefix();
            return self.plain(t);
        }
        if body.is_empty() {
            if l.rich.under == Some(true) {
                // A line to sign on is spaces with a line under them.
                self.prefix();
                self.set_look(l);
                self.flush_ws();
                return self.plain(t);
            }
            if self.started || self.para == Para::Cell {
                self.wait(t);
            }
            return;
        }
        let begins = !self.started;
        if let (true, Para::Item { .. }, Some(c @ ('☐' | '☑' | '☒'))) = (begins, self.para, body.chars().next()) {
            // A to-do list is written with boxes for letters.
            self.prefix();
            self.o.s(if c == '☐' { "[ ] " } else { "[x] " });
            self.boxed = true;
            return self.text(t[lead.len() + c.len_utf8()..].trim_start(), l);
        }
        self.prefix();
        self.wait(lead);
        if self.ws > 0 {
            // Close what goes off before the spaces, open what comes after.
            let was = self.look;
            let keep = if was.rich == l.rich {
                Look {
                    bold: was.bold && l.bold,
                    italic: was.italic && l.italic,
                    strike: was.strike && l.strike,
                    code: was.code && l.code,
                    rich: l.rich,
                }
            } else {
                Look::default()
            };
            self.set_look(keep);
            self.flush_ws();
        }
        self.set_look(l);
        if begins && self.para == Para::Plain && l == Look::default() {
            // `- `, `# `, `1. ` that are words, not marks.
            let c = body.as_bytes()[0];
            let digits = body.bytes().take_while(u8::is_ascii_digit).count();
            if matches!(c, b'#' | b'-' | b'+' | b'>' | b'|' | b'{') {
                self.o.s("\\");
            } else if (1..=4).contains(&digits) && matches!(body.as_bytes().get(digits), Some(b'.' | b')')) {
                self.plain(&body[..digits]);
                self.o.s("\\");
                self.o.s(&body[digits..digits + 1]);
                self.plain(&body[digits + 1..]);
                return self.wait(&t[lead.len() + body.len()..]);
            }
        }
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
        let code = self.look.code || self.para == Para::Code;
        for c in t.chars() {
            let mut b = [0u8; 4];
            let s = match c {
                '\n' | '\r' => " ",
                '|' if self.para == Para::Cell => "\\|",
                '*' if !code => "\\*",
                '`' if !code => "\\`",
                '[' if !code => "\\[",
                '\\' if !code => "\\\\",
                '~' if !code => "\\~",
                '_' if !code && !self.o.last().is_some_and(|c| c.is_ascii_alphanumeric()) => "\\_",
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
        // The next letters open their marks again; opened here they would
        // stand empty when the look ends with the line.
        self.set_look(Look::default());
        self.ws = 0;
        match self.para {
            Para::Cell => self.o.s("<br>"),
            Para::Quote => self.o.s("  \n> "),
            Para::Heading(_) => self.o.s(" "),
            Para::Code => self.o.s("\n"),
            _ => self.o.s("  \n"),
        }
    }

    pub fn tab(&mut self) {
        if self.para == Para::Plain && !self.started {
            self.prefix();
        }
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
        if self.prev == Some(Para::Code) {
            self.o.s("\n```");
        }
        if self.o.n > 0 && self.o.last() != Some(b'\n') {
            self.o.s("\n");
        }
        if self.o.full {
            return Err(crate::Error::TooBig);
        }
        Ok(self.o.n)
    }
}
