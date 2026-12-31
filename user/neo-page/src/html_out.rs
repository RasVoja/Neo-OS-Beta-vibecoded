//! The page as a web page: Markdown to XHTML, by the same blocks and
//! letters the window shows, so the export is what was on the screen.

use crate::{blocks, picture, tokens, Kind, Letter, Mark, Token, What, OBJECT};

type Out<'a> = &'a mut dyn FnMut(&str);

pub fn escape(t: &str, out: Out) {
    for c in t.chars() {
        one(c, out);
    }
}

fn one(c: char, out: Out) {
    match c {
        '&' => out("&amp;"),
        '<' => out("&lt;"),
        '>' => out("&gt;"),
        '"' => out("&quot;"),
        c => out(c.encode_utf8(&mut [0; 4])),
    }
}

fn number(n: u16, out: Out) {
    let mut div = 10000;
    while div > 1 && n / div == 0 {
        div /= 10;
    }
    while div > 0 {
        one((b'0' + (n / div % 10) as u8) as char, out);
        div /= 10;
    }
}

/// `![words](file)` as a picture, or only its words when the page cannot
/// carry files along (`pictures` false: an e-book).
fn image(file: &str, words: &str, pictures: bool, out: Out) {
    if !pictures {
        return escape(if words.is_empty() { file } else { words }, out);
    }
    out("<img src=\"");
    escape(file, out);
    out("\" alt=\"");
    escape(words, out);
    out("\" />");
}

fn closes(open: &mut [bool; 7], k: usize, out: Out) {
    if core::mem::take(&mut open[k]) {
        out("</li>\n");
    }
}

/// The body of an XHTML page from Markdown.
pub fn to_html(md: &str, pictures: bool, out: Out) {
    // The open lists (true: numbered), which have an item open, and what
    // else is open.
    let mut lists = [false; 7];
    let mut items = [false; 7];
    let mut deep = 0usize;
    let (mut table, mut quote) = (false, false);
    blocks(md, Kind::Md, &mut |b| {
        let item = match b.what {
            What::Item { depth, number, .. } => Some((depth as usize, number)),
            _ => None,
        };
        let keep = item.map_or(0, |(d, _)| d + 1);
        while deep > keep || deep > 0 && deep == keep && lists[deep - 1] != item.is_some_and(|i| i.1 > 0) {
            closes(&mut items, deep - 1, out);
            out(if lists[deep - 1] { "</ol>\n" } else { "</ul>\n" });
            deep -= 1;
        }
        let cell = matches!(b.what, What::Cell { .. });
        if table && (!cell || matches!(b.what, What::Cell { row: 0, col: 0, .. })) {
            out("</tr>\n</table>\n");
            table = false;
        }
        if quote && b.what != What::Quote {
            out("</blockquote>\n");
            quote = false;
        }
        let (open, close) = match b.what {
            What::Empty => return,
            What::Rule => return out("<hr />\n"),
            What::Box if pictures => {
                out(&md[b.outer.0..b.outer.1]);
                return out("\n");
            }
            What::Box => return,
            What::Picture => {
                let (file, words) = picture(md, Kind::Md, b);
                out("<p>");
                image(file, words, pictures, out);
                return out("</p>\n");
            }
            What::Head(1) => ("<h1>", "</h1>\n"),
            What::Head(2) => ("<h2>", "</h2>\n"),
            What::Head(3) => ("<h3>", "</h3>\n"),
            What::Head(_) => ("<h4>", "</h4>\n"),
            What::Para => ("<p>", "</p>\n"),
            What::Code => ("<pre>", "\n</pre>\n"),
            What::Quote => {
                if !quote {
                    out("<blockquote>\n");
                    quote = true;
                }
                ("<p>", "</p>\n")
            }
            What::Cell { col, head, .. } => {
                if col == 0 {
                    out(if table { "</tr>\n<tr>" } else { "<table>\n<tr>" });
                    table = true;
                }
                if head {
                    ("<th>", "</th>")
                } else {
                    ("<td>", "</td>")
                }
            }
            What::Item { number: n, tick, .. } => {
                if deep > 0 {
                    if deep == keep {
                        closes(&mut items, deep - 1, out);
                    } else {
                        out("\n");
                    }
                }
                // A list deeper by two or more opens only one: the page has
                // no items for the levels between.
                if deep < keep {
                    lists[deep] = n > 0;
                    if n > 1 {
                        out("<ol start=\"");
                        number(n, out);
                        out("\">\n");
                    } else {
                        out(if n > 0 { "<ol>\n" } else { "<ul>\n" });
                    }
                    deep += 1;
                }
                items[deep - 1] = true;
                match tick {
                    1 => ("<li><input type=\"checkbox\" disabled=\"disabled\" /> ", ""),
                    2 => ("<li><input type=\"checkbox\" disabled=\"disabled\" checked=\"checked\" /> ", ""),
                    _ => ("<li>", ""),
                }
            }
        };
        out(open);
        letters(md, b, pictures, out);
        out(close);
    });
    while deep > 0 {
        closes(&mut items, deep - 1, out);
        out(if lists[deep - 1] { "</ol>\n" } else { "</ul>\n" });
        deep -= 1;
    }
    if table {
        out("</tr>\n</table>\n");
    }
    if quote {
        out("</blockquote>\n");
    }
}

fn letters(md: &str, b: &crate::Block, pictures: bool, out: Out) {
    // Marks may close in another order than they opened (`**a *b** c*`);
    // tags may not, so the inner ones close first and open again.
    let mut open: [Option<(Mark, usize)>; 8] = [None; 8];
    let mut n = 0;
    let tag = |m: Mark, at: usize, out: Out| match m {
        Mark::Bold => out("<strong>"),
        Mark::Italic => out("<em>"),
        Mark::Code => out("<code>"),
        Mark::Strike => out("<del>"),
        Mark::Link => {
            out("<a href=\"");
            escape(crate::address(md, Kind::Md, at + 1).unwrap_or(""), out);
            out("\">");
        }
        Mark::Other => {}
    };
    let end = |m: Mark, out: Out| {
        out(match m {
            Mark::Bold => "</strong>",
            Mark::Italic => "</em>",
            Mark::Code => "</code>",
            Mark::Strike => "</del>",
            Mark::Link => "</a>",
            Mark::Other => "",
        })
    };
    tokens(md, Kind::Md, b, &mut |t| match t {
        Token::Open(m, at, _) if n < open.len() => {
            tag(m, at, out);
            open[n] = Some((m, at));
            n += 1;
        }
        Token::Open(..) => {}
        Token::Close(m, ..) => {
            let Some(k) = open[..n].iter().rposition(|x| x.is_some_and(|x| x.0 == m)) else { return };
            for x in open[k..n].iter().rev().flatten() {
                end(x.0, out);
            }
            open.copy_within(k + 1..n, k);
            n -= 1;
            for x in open[k..n].iter().flatten() {
                tag(x.0, x.1, out);
            }
        }
        Token::Letter(Letter { ch: OBJECT, at, len, .. }) => {
            let whole = crate::Block { what: What::Picture, outer: (at, at + len), inner: (at, at + len) };
            let (file, words) = picture(md, Kind::Md, &whole);
            image(file, words, pictures, out);
        }
        Token::Letter(l) if l.look.note => {
            out("<sup>");
            one(l.ch, out);
            out("</sup>");
        }
        Token::Letter(l) if l.ch == '\n' && b.what != What::Code => out("<br />\n"),
        Token::Letter(l) => one(l.ch, out),
    });
    for x in open[..n].iter().rev().flatten() {
        end(x.0, out);
    }
}
