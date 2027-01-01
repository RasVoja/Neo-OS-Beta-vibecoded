//! `neo-page.library` (step 1433): a Markdown or HTML text laid out as a
//! printed page, and edited there. The text stays the only truth: every
//! letter on the page knows the bytes it stands for, so a click, the
//! cursor and each change go straight to the file's own words, and what
//! this library does not know is shown as a grey box and never touched.
//!
//! - `blocks` finds headings, paragraphs, lists, quotes, code, tables,
//!   pictures and lines; `letters` the letters inside one, with bold,
//!   italics, code and links and without the marks.
//! - `lay` breaks them into rows for a page of a width; `caret`, `hit`,
//!   `up_down`, `left` and `right` move on it.
//! - `edit` changes the text: typing, Enter, Backspace, bold, headings,
//!   lists, links and tables, in Markdown marks or HTML tags.
//!
//! - `to_html` writes the same page as XHTML (`QUILL EXPORT`).
//!
//! No memory of its own, no I/O; the host tests run it on a PC.
//!
//! Inspired by: WordPerfect's Reveal Codes (1980s), Final Writer (Amiga,
//! 1993), Dreamweaver's design view (1997), Typora (2016).
#![cfg_attr(not(test), no_std)]

pub mod big;
#[cfg(test)]
mod big_tests;
pub mod codes;
mod dress;
#[cfg(test)]
mod dress_tests;
pub mod edit;
mod html;
mod html_out;
mod lay;
mod md;
pub mod outline;
pub mod quick;
pub mod rich;
pub mod sheet;
#[cfg(test)]
mod sheet_tests;
pub mod synonym;
#[cfg(test)]
mod tests;

pub use dress::{style_of, NONE};
pub use html_out::{escape, to_html};
pub use lay::{
    caret, caret_and_height, caret_on, height, hit, hit_on, lay, lay_in, left, right, snap, up_down, up_down_on, Caret,
    Layout, Placed, Row, State,
};

pub const VERSION: &str = "0.1";

/// What the text is written in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Md,
    Html,
}

/// How a letter looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Look {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub link: bool,
    pub strike: bool,
    /// A footnote's number.
    pub note: bool,
    /// The height in pixels: 16, 20, 24 or 32.
    pub size: u8,
    /// From a span's attributes (step 1602): underlined, 1 superscript or
    /// -1 subscript, half points (0: the style's), `COLOR | rgb` (0: the
    /// style's), the highlight the same way, and where the font's name
    /// stands in the text.
    pub under: bool,
    pub raise: i8,
    pub half: u16,
    pub color: u32,
    pub mark: u32,
    pub font: (u32, u8),
}

/// Set in `Look::color` and `Look::mark` when there is one.
pub const COLOR: u32 = 1 << 24;

/// The marks and tags that change a look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Bold,
    Italic,
    Code,
    Strike,
    Link,
    /// `[words]{size=14}`: fonts, sizes and colours.
    Span,
    /// A tag that is kept and changes nothing (`span`).
    Other,
}

impl Look {
    pub fn has(&self, m: Mark) -> bool {
        match m {
            Mark::Bold => self.bold,
            Mark::Italic => self.italic,
            Mark::Code => self.code,
            Mark::Strike => self.strike,
            Mark::Link => self.link,
            Mark::Span | Mark::Other => false,
        }
    }
    pub fn set(&mut self, m: Mark, on: bool) {
        match m {
            Mark::Bold => self.bold = on,
            Mark::Italic => self.italic = on,
            Mark::Code => self.code = on,
            Mark::Strike => self.strike = on,
            Mark::Link => self.link = on,
            Mark::Span | Mark::Other => {}
        }
    }
}

impl Look {
    /// Puts a span's attributes on; the font as its place in `t`.
    pub(crate) fn wear(&mut self, a: &rich::Attrs, t: &str) {
        self.bold = a.bold.unwrap_or(self.bold);
        self.italic = a.italic.unwrap_or(self.italic);
        self.under = a.under.unwrap_or(self.under);
        self.raise = a.raise.unwrap_or(self.raise);
        self.half = a.size.unwrap_or(self.half);
        self.color = a.color.map_or(self.color, |c| COLOR | c);
        self.mark = a.mark.map_or(self.mark, |c| COLOR | c);
        if let Some(f) = a.font {
            let at = (f.as_ptr() as usize).wrapping_sub(t.as_ptr() as usize);
            if at < t.len() {
                self.font = (at as u32, f.len() as u8);
            }
        }
    }
    /// The name of the font a span gave, "" for the style's.
    pub fn font_name<'a>(&self, t: &'a str) -> &'a str {
        t.get(self.font.0 as usize..self.font.0 as usize + self.font.1 as usize).unwrap_or("")
    }
    /// What the letter's span says, to write it again.
    pub fn rich<'a>(&self, t: &'a str) -> rich::Attrs<'a> {
        rich::Attrs {
            font: Some(self.font_name(t)).filter(|f| !f.is_empty()),
            size: Some(self.half).filter(|h| *h > 0),
            color: (self.color & COLOR != 0).then_some(self.color & 0xFFFFFF),
            mark: (self.mark & COLOR != 0).then_some(self.mark & 0xFFFFFF),
            under: self.under.then_some(true),
            raise: Some(self.raise).filter(|r| *r != 0),
            ..rich::Attrs::default()
        }
    }
}

/// The attributes of a block, from the line over it; a cell has its
/// table's.
pub fn attrs<'a>(text: &'a str, kind: Kind, b: &Block) -> rich::Attrs<'a> {
    if kind != Kind::Md {
        return rich::Attrs::default();
    }
    let at = if matches!(b.what, What::Cell { .. }) { md::table_start(text, b.outer.0) } else { b.outer.0 };
    match md::attrs_over(text, at) {
        Some(a) => md::attr_line(&text[a..at - 1]).unwrap_or_default(),
        None => rich::Attrs::default(),
    }
}

/// How many columns and rows a Markdown table's cell covers: `a ||` goes
/// on over the next one, `^^` under it goes on from above.
pub fn cell_span(text: &str, b: &Block) -> (u8, u16) {
    let What::Cell { row, col, .. } = b.what else { return (1, 1) };
    let t = text.as_bytes();
    let more = t.get(b.outer.1 + 1..).map_or(0, |r| r.iter().take_while(|c| **c == b'|').count());
    // The lines under this one, over the `|---|` of a head.
    let mut down = 1u16;
    let mut at = b.outer.1;
    let mut skip = row == 0;
    while let Some(k) = text[at..].find('\n') {
        at += k + 1;
        let l = text[at..].split('\n').next().unwrap_or("");
        if !l.trim_start().starts_with('|') {
            break;
        }
        if core::mem::take(&mut skip) {
            continue;
        }
        if l.trim().split('|').nth(col as usize + 1).map(str::trim) != Some("^^") {
            break;
        }
        down += 1;
    }
    (1 + more.min(11) as u8, down)
}

/// A picture, a line or a grey box: one letter that covers all its bytes.
pub const OBJECT: char = '\u{FFFC}';

/// A letter on the page and the bytes it stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Letter {
    pub at: usize,
    pub len: usize,
    pub ch: char,
    pub look: Look,
}

/// What `tokens` finds, in the order of the text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Token {
    Letter(Letter),
    Open(Mark, usize, usize),
    Close(Mark, usize, usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Para,
    Head(u8),
    /// A list item: how deep, its number (0: a bullet), 1 an empty and 2
    /// a ticked box.
    Item {
        depth: u8,
        number: u16,
        tick: u8,
    },
    Quote,
    Code,
    /// A table's cell; `head` cells are bold.
    Cell {
        row: u16,
        col: u8,
        head: bool,
    },
    Rule,
    Picture,
    /// HTML this library does not know, or a comment.
    Box,
    /// A line left empty on purpose.
    Empty,
}

impl What {
    /// One object, not letters.
    pub fn is_object(self) -> bool {
        matches!(self, What::Rule | What::Picture | What::Box)
    }
    pub fn size(self) -> u8 {
        match self {
            What::Head(1) => 32,
            What::Head(2) => 24,
            What::Head(3) => 20,
            _ => 16,
        }
    }
    pub(crate) fn look(self) -> Look {
        Look {
            bold: matches!(self, What::Head(_) | What::Cell { head: true, .. }),
            code: self == What::Code,
            size: self.size(),
            ..Look::default()
        }
    }
}

/// A block: its bytes with marks (`outer`) and those of its words (`inner`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    pub what: What,
    pub outer: (usize, usize),
    pub inner: (usize, usize),
}

/// Every block of `text`, in order; there is always at least one.
pub fn blocks(text: &str, kind: Kind, f: &mut dyn FnMut(&Block)) {
    let mut any = false;
    let mut g = |b: &Block| {
        any = true;
        f(b);
    };
    match kind {
        Kind::Md => md::blocks(text, &mut g),
        Kind::Html => html::blocks(text, &mut g),
    }
    if !any {
        // Only a head, or nothing at all: a place to write.
        let at = if kind == Kind::Html { html::body(text) } else { text.len() };
        f(&Block { what: What::Empty, outer: (at, at), inner: (at, at) });
    }
}

/// The letters and marks of a block.
pub fn tokens(text: &str, kind: Kind, b: &Block, f: &mut dyn FnMut(Token)) {
    let look = b.what.look();
    if b.what == What::Empty {
        return;
    }
    if b.what.is_object() {
        return f(Token::Letter(Letter { at: b.outer.0, len: b.outer.1 - b.outer.0, ch: OBJECT, look }));
    }
    match kind {
        Kind::Md => md::tokens(text, b, look, f),
        Kind::Html => html::tokens(text, b, look, f),
    }
}

/// Only the letters of a block.
pub fn letters(text: &str, kind: Kind, b: &Block, f: &mut dyn FnMut(&Letter)) {
    tokens(text, kind, b, &mut |t| {
        if let Token::Letter(l) = t {
            f(&l);
        }
    });
}

/// The blocks of one part of a document (`big::Parts`): from `a` to `e`.
pub fn blocks_in(text: &str, kind: Kind, (a, e): (usize, usize), f: &mut dyn FnMut(&Block)) {
    if a == 0 && e >= text.len() || kind == Kind::Html {
        return blocks(text, kind, f);
    }
    md::blocks_from(text, a, &mut |x| x >= e, f);
}

/// The block the place `at` is in: the last one that begins before it.
pub fn block_at(text: &str, kind: Kind, at: usize) -> Block {
    block_in(text, kind, (0, text.len()), at)
}

/// The same, looked for only in the part `r` of the text.
pub fn block_in(text: &str, kind: Kind, r: (usize, usize), at: usize) -> Block {
    let mut found: Option<Block> = None;
    blocks_in(text, kind, r, &mut |b| {
        let begins = if b.what.is_object() { b.outer.0 } else { b.inner.0 };
        if found.is_none() || begins <= at {
            found = Some(*b);
        }
    });
    found.unwrap_or(Block { what: What::Empty, outer: (0, 0), inner: (0, 0) })
}

/// The look of what is typed at `at`: that of the letter before it.
pub fn look_at(text: &str, kind: Kind, at: usize) -> Look {
    look_in(text, kind, &block_at(text, kind, at), at)
}

/// The same when the block around it is known.
pub fn look_in(text: &str, kind: Kind, b: &Block, at: usize) -> Look {
    let mut look = b.what.look();
    let mut open = look;
    tokens(text, kind, b, &mut |t| match t {
        Token::Open(m, a, n) if a + n <= at => open.set(m, true),
        Token::Close(m, a, n) if a + n <= at => open.set(m, false),
        Token::Letter(l) if l.at < at => look = l.look,
        _ => {}
    });
    look.bold = open.bold;
    look.italic = open.italic;
    look.code = open.code;
    look.link = open.link;
    look.strike = open.strike;
    if kind == Kind::Md {
        // The span the place is in, not only the letter before it.
        let mut deep = [Look::default(); 5];
        let mut n = 0;
        let mut starts = None;
        tokens(text, kind, b, &mut |t| match t {
            Token::Open(Mark::Span, a, k) if a + k <= at && n < 4 => {
                n += 1;
                starts = Some(n);
            }
            Token::Close(Mark::Span, a, k) if a + k <= at && n > 0 => {
                n -= 1;
                starts = None;
            }
            Token::Letter(l) if starts.is_some() || l.at < at => {
                if let Some(k) = starts.take() {
                    deep[k] = l.look;
                } else if n == 0 {
                    deep[0] = l.look;
                }
            }
            _ => {}
        });
        let d = if n == 0 { Look::default() } else { deep[n] };
        (look.under, look.raise, look.half, look.color, look.mark, look.font) =
            (d.under, d.raise, d.half, d.color, d.mark, d.font);
    }
    look
}

/// The address of the link around `at`.
pub fn address(text: &str, kind: Kind, at: usize) -> Option<&str> {
    address_in(text, kind, &block_at(text, kind, at), at)
}

/// The same when the block around it is known.
pub fn address_in<'a>(text: &'a str, kind: Kind, b: &Block, at: usize) -> Option<&'a str> {
    let (mut open, mut found) = (None, None);
    tokens(text, kind, b, &mut |t| match t {
        Token::Open(Mark::Link, a, n) => open = Some((a, n)),
        Token::Close(Mark::Link, a, n) => {
            if let Some((o, on)) = open.take() {
                if o <= at && at <= a + n {
                    found = Some((o, on, a, n));
                }
            }
        }
        _ => {}
    });
    let (o, on, a, n) = found?;
    match kind {
        Kind::Md => text.get(a + 2..a + n - 1),
        Kind::Html => html::attribute(&text[o..o + on], "href"),
    }
}

/// A picture's file and its words: `![words](file)` or `<img src alt>`.
pub fn picture<'a>(text: &'a str, kind: Kind, b: &Block) -> (&'a str, &'a str) {
    let t = text[b.outer.0..b.outer.1].trim();
    match kind {
        Kind::Md => t
            .strip_prefix("![")
            .and_then(|t| t.split_once("]("))
            .map_or(("", t), |(alt, r)| (r.strip_suffix(')').unwrap_or(r), alt)),
        Kind::Html => (html::attribute(t, "src").unwrap_or(""), html::attribute(t, "alt").unwrap_or("")),
    }
}

/// `&amp;` and friends at the start of `t`: the letter and its length.
fn entity(t: &str) -> Option<(char, usize)> {
    let end = t.bytes().take(12).position(|c| c == b';')?;
    let name = &t[1..end];
    let ch = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "hellip" => '…',
        "ndash" => '–',
        "mdash" => '—',
        "copy" => '©',
        "euro" => '€',
        _ => {
            let n = name.strip_prefix('#')?;
            let n = match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok()?,
                None => n.parse().ok()?,
            };
            char::from_u32(n).filter(|c| !c.is_control())?
        }
    };
    Some((ch, end + 1))
}
