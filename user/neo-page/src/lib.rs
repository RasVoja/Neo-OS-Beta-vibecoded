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

pub mod edit;
mod html;
mod html_out;
mod lay;
mod md;
#[cfg(test)]
mod tests;

pub use html_out::{escape, to_html};
pub use lay::{caret, caret_and_height, height, hit, lay, left, right, up_down, Caret, Placed, Row};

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
}

/// The marks and tags that change a look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Bold,
    Italic,
    Code,
    Strike,
    Link,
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
            Mark::Other => false,
        }
    }
    pub fn set(&mut self, m: Mark, on: bool) {
        match m {
            Mark::Bold => self.bold = on,
            Mark::Italic => self.italic = on,
            Mark::Code => self.code = on,
            Mark::Strike => self.strike = on,
            Mark::Link => self.link = on,
            Mark::Other => {}
        }
    }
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
    fn look(self) -> Look {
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

/// The block the place `at` is in: the last one that begins before it.
pub fn block_at(text: &str, kind: Kind, at: usize) -> Block {
    let mut found: Option<Block> = None;
    blocks(text, kind, &mut |b| {
        let begins = if b.what.is_object() { b.outer.0 } else { b.inner.0 };
        if found.is_none() || begins <= at {
            found = Some(*b);
        }
    });
    found.unwrap_or(Block { what: What::Empty, outer: (0, 0), inner: (0, 0) })
}

/// The look of what is typed at `at`: that of the letter before it.
pub fn look_at(text: &str, kind: Kind, at: usize) -> Look {
    let b = block_at(text, kind, at);
    let mut look = b.what.look();
    let mut open = look;
    tokens(text, kind, &b, &mut |t| match t {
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
    look
}

/// The address of the link around `at`.
pub fn address(text: &str, kind: Kind, at: usize) -> Option<&str> {
    let b = block_at(text, kind, at);
    let (mut open, mut found) = (None, None);
    tokens(text, kind, &b, &mut |t| match t {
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
