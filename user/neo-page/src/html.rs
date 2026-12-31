//! HTML: its blocks and the letters inside them. A reader for pages people
//! write, not a browser: styles and scripts are kept and not run.

use crate::{entity, Block, Letter, Look, Mark, Token, What, OBJECT};

/// A tag at `i` (on a `<`): its name, whether it closes, and its end.
fn tag(t: &str, i: usize) -> Option<(&str, bool, usize)> {
    let r = &t[i + 1..];
    if r.starts_with("!--") {
        let end = r.find("-->").map_or(t.len(), |k| i + 1 + k + 3);
        return Some(("!--", false, end));
    }
    let close = r.starts_with('/');
    let r2 = &r[close as usize..];
    let n = r2.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'!').count();
    if n == 0 {
        return None;
    }
    // The end, past a > inside quotes.
    let mut quote = 0u8;
    let mut end = t.len();
    for (k, c) in t.bytes().enumerate().skip(i + 1) {
        match c {
            b'"' | b'\'' if quote == 0 => quote = c,
            _ if c == quote => quote = 0,
            b'>' if quote == 0 => {
                end = k + 1;
                break;
            }
            _ => {}
        }
    }
    Some((&r2[..n], close, end))
}

/// `href` of `<a href="…">`.
pub(crate) fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let b = tag.as_bytes();
    let mut i = 0;
    while i + name.len() < b.len() {
        if b[i].is_ascii_whitespace()
            && b[i + 1..].len() > name.len()
            && b[i + 1..i + 1 + name.len()].eq_ignore_ascii_case(name.as_bytes())
        {
            let r = tag[i + 1 + name.len()..].trim_start();
            if let Some(v) = r.strip_prefix('=') {
                let v = v.trim_start();
                return match v.chars().next() {
                    Some(q @ ('"' | '\'')) => v[1..].split(q).next(),
                    _ => v.split([' ', '>']).next(),
                };
            }
        }
        i += 1;
    }
    None
}

/// Where the words of the page begin: after `<body>`, or at the start.
pub(crate) fn body(t: &str) -> usize {
    let mut i = 0;
    let mut after = 0;
    while let Some(k) = t[i..].find('<') {
        i += k;
        let Some((name, close, end)) = tag(t, i) else {
            i += 1;
            continue;
        };
        if name.eq_ignore_ascii_case("body") && !close {
            return end;
        }
        if name.eq_ignore_ascii_case("head") && close || name.eq_ignore_ascii_case("!doctype") {
            after = end;
        }
        i = end;
    }
    after
}

/// The mark an inline tag makes; `None` for a tag that starts a block.
fn inline(name: &str) -> Option<Mark> {
    let is = |l: &[&str]| l.iter().any(|w| name.eq_ignore_ascii_case(w));
    if is(&["b", "strong"]) {
        Some(Mark::Bold)
    } else if is(&["i", "em", "cite", "var"]) {
        Some(Mark::Italic)
    } else if is(&["code", "kbd", "samp", "tt"]) {
        Some(Mark::Code)
    } else if is(&["s", "del", "strike"]) {
        Some(Mark::Strike)
    } else if is(&["a"]) {
        Some(Mark::Link)
    } else if is(&["span", "u", "small", "sub", "sup", "font", "big", "abbr", "mark", "q", "time", "label", "ins"]) {
        Some(Mark::Other)
    } else {
        None
    }
}

/// Tags whose inside is not text for the page: one grey box to their end.
const BOXES: [&str; 14] = [
    "script", "style", "svg", "video", "audio", "iframe", "object", "form", "canvas", "math", "select", "textarea",
    "noscript", "template",
];

pub(crate) fn blocks(t: &str, f: &mut dyn FnMut(&Block)) {
    let b = t.as_bytes();
    let mut i = body(t);
    // The open block: what, where its tag begins and its words begin.
    let mut open: Option<(What, usize, usize, bool)> = None;
    // Lists: 0 bullets, else the next number. Quotes, and a table's place.
    let mut lists = [0u16; 6];
    let mut deep = 0usize;
    let mut quotes = 0u32;
    let mut row: Option<(u16, u8)> = None;
    let flush = |open: &mut Option<(What, usize, usize, bool)>, at: usize, past: usize, f: &mut dyn FnMut(&Block)| {
        let Some((what, outer, inner, tagged)) = open.take() else { return };
        if what == What::Code {
            let from = inner + t[inner..at].starts_with('\n') as usize;
            let to = from + t[from..at].strip_suffix('\n').unwrap_or(&t[from..at]).len();
            return f(&Block { what, outer: (outer, past), inner: (from, to) });
        }
        let words = &t[inner..at];
        let lead = words.len() - words.trim_start().len();
        if words.trim().is_empty() {
            // `<p></p>` is a place to write; loose space is not.
            if tagged {
                f(&Block { what, outer: (outer, past), inner: (inner, inner) });
            }
            return;
        }
        let from = inner + lead;
        // A space at the end is one that was just typed, unless the text
        // goes to a new line there.
        let end = from + t[from..at].trim_end().len();
        let to = t[end..at].find(['\n', '\r']).map_or(at, |k| end + k);
        let outer = if tagged { (outer, past) } else { (from, to) };
        f(&Block { what, outer, inner: (from, to) });
    };
    while i < t.len() {
        if b[i] != b'<' {
            if open.is_none() && !b[i].is_ascii_whitespace() {
                let what = if quotes > 0 { What::Quote } else { What::Para };
                open = Some((what, i, i, false));
            }
            i += 1;
            continue;
        }
        let Some((name, close, end)) = tag(t, i) else {
            if open.is_none() {
                open = Some((What::Para, i, i, false));
            }
            i += 1;
            continue;
        };
        let is = |l: &[&str]| l.iter().any(|w| name.eq_ignore_ascii_case(w));
        if open.is_some_and(|o| o.0 == What::Code) && !(close && is(&["pre"])) {
            i = end;
            continue;
        }
        if inline(name).is_some() || is(&["br"]) || is(&["img"]) && open.is_some() {
            if open.is_none() && !close {
                open = Some((if quotes > 0 { What::Quote } else { What::Para }, i, i, false));
            }
            i = end;
            continue;
        }
        if name == "!--" || is(&BOXES) && !close {
            flush(&mut open, i, i, f);
            let mut past = end;
            if name != "!--" && !t[i..end].ends_with("/>") {
                let mut j = end;
                past = t.len();
                while let Some(k) = t[j..].find("</") {
                    j += k;
                    match tag(t, j) {
                        Some((n, true, e)) if n.eq_ignore_ascii_case(name) => {
                            past = e;
                            break;
                        }
                        Some((_, _, e)) => j = e,
                        None => j += 2,
                    }
                }
            }
            f(&Block { what: What::Box, outer: (i, past), inner: (i, past) });
            i = past;
            continue;
        }
        let head = (name.len() == 2 && (b'1'..=b'6').contains(&name.as_bytes()[1]))
            .then(|| name.as_bytes()[1] - b'0')
            .filter(|_| name.as_bytes()[0].eq_ignore_ascii_case(&b'h'));
        if close {
            // The words end here; the block takes its own end tag.
            let mine = head.is_some() || is(&["p", "li", "pre", "td", "th", "dd", "dt", "figcaption", "caption"]);
            flush(&mut open, i, if mine { end } else { i }, f);
            if is(&["ul", "ol"]) {
                deep = deep.saturating_sub(1);
            } else if is(&["blockquote"]) {
                quotes = quotes.saturating_sub(1);
            } else if is(&["table"]) {
                row = None;
            } else if is(&["body", "html"]) {
                break;
            }
            i = end;
            continue;
        }
        flush(&mut open, i, i, f);
        if let Some(h) = head {
            open = Some((What::Head(h), i, end, true));
        } else if is(&["p", "dd", "dt", "figcaption", "caption"]) {
            open = Some((if quotes > 0 { What::Quote } else { What::Para }, i, end, true));
        } else if is(&["pre"]) {
            open = Some((What::Code, i, end, true));
        } else if is(&["ul", "ol"]) {
            deep = (deep + 1).min(lists.len());
            lists[deep - 1] = is(&["ol"]) as u16;
        } else if is(&["li"]) {
            let d = deep.max(1) - 1;
            let number = if deep == 0 { 0 } else { lists[d] };
            if number > 0 {
                lists[d] += 1;
            }
            open = Some((What::Item { depth: d as u8, number, tick: 0 }, i, end, true));
        } else if is(&["blockquote"]) {
            quotes += 1;
        } else if is(&["table"]) {
            row = Some((0, 0));
        } else if is(&["tr"]) {
            row = Some(row.map_or((0, 0), |(r, c)| if c > 0 { (r + 1, 0) } else { (r, 0) }));
        } else if is(&["td", "th"]) {
            let (r, c) = row.unwrap_or((0, 0));
            open = Some((What::Cell { row: r, col: c.min(11), head: is(&["th"]) }, i, end, true));
            row = Some((r, c + 1));
        } else if is(&["hr"]) {
            f(&Block { what: What::Rule, outer: (i, end), inner: (i, end) });
        } else if is(&["img"]) {
            f(&Block { what: What::Picture, outer: (i, end), inner: (i, end) });
        }
        // div, section, tbody and the rest only divide.
        i = end;
    }
    flush(&mut open, i, i, f);
}

pub(crate) fn tokens(t: &str, bl: &Block, base: Look, f: &mut dyn FnMut(Token)) {
    let (mut i, end) = bl.inner;
    let b = &t.as_bytes()[..end];
    let mut look = base;
    // How many tags of each kind are open: `<b><strong>` needs both ends.
    let mut open = [0u8; 6];
    let slot = |m: Mark| match m {
        Mark::Bold => 0,
        Mark::Italic => 1,
        Mark::Code => 2,
        Mark::Strike => 3,
        Mark::Link => 4,
        Mark::Span | Mark::Other => 5,
    };
    let pre = bl.what == What::Code;
    while i < end {
        let one = |at: usize, len: usize, ch: char, look: Look| Token::Letter(Letter { at, len, ch, look });
        if b[i] == b'<' {
            if let Some((name, close, e)) = tag(t, i) {
                let e = e.min(end);
                if let Some(m) = inline(name) {
                    let n = &mut open[slot(m)];
                    if close {
                        *n = n.saturating_sub(1);
                        look.set(m, *n > 0 || base.has(m));
                        f(Token::Close(m, i, e - i));
                    } else {
                        *n += 1;
                        look.set(m, true);
                        f(Token::Open(m, i, e - i));
                    }
                } else if name.eq_ignore_ascii_case("br") {
                    f(one(i, e - i, '\n', look));
                } else if name.eq_ignore_ascii_case("img") {
                    f(one(i, e - i, OBJECT, look));
                }
                i = e;
                continue;
            }
        }
        if b[i] == b'&' {
            if let Some((ch, n)) = entity(&t[i..end]) {
                f(one(i, n, ch, look));
                i += n;
                continue;
            }
        }
        if b[i].is_ascii_whitespace() && !pre {
            // Any run of spaces and line breaks is one space.
            let n = b[i..].iter().take_while(|c| c.is_ascii_whitespace()).count();
            f(one(i, n, ' ', look));
            i += n;
            continue;
        }
        let ch = t[i..].chars().next().unwrap_or(' ');
        f(one(i, ch.len_utf8(), ch, look));
        i += ch.len_utf8();
    }
}
