//! Markdown: its blocks and the letters inside them.

use crate::rich::{self, Attrs};
use crate::{entity, Block, Letter, Look, Mark, Token, What, OBJECT};

/// The line that starts at `a`: its end, without the line break.
fn line_end(t: &str, a: usize) -> usize {
    t[a..].find('\n').map_or(t.len(), |k| a + k)
}

fn blank(t: &str, a: usize, e: usize) -> bool {
    t[a..e].trim().is_empty()
}

/// `|---|:--:|`
fn is_table_rule(l: &str) -> bool {
    let l = l.trim();
    l.contains('-') && l.contains('|') && l.bytes().all(|c| matches!(c, b'|' | b'-' | b':' | b' '))
}

fn is_rule(l: &str) -> bool {
    let l = l.trim();
    let c = l.bytes().next().unwrap_or(0);
    matches!(c, b'-' | b'*' | b'_')
        && l.bytes().filter(|&b| b == c).count() >= 3
        && l.bytes().all(|b| b == c || b == b' ')
}

/// A line of attributes for the block under it: `{.center line=1.5}`.
pub(crate) fn attr_line(l: &str) -> Option<Attrs<'_>> {
    Attrs::parse(l.trim_end().strip_prefix('{')?.strip_suffix('}')?)
}

/// The line over the one at `at`, when it holds attributes: where it
/// begins.
pub(crate) fn attrs_over(t: &str, at: usize) -> Option<usize> {
    let up = t.get(..at)?.strip_suffix('\n')?;
    let from = up.rfind('\n').map_or(0, |k| k + 1);
    attr_line(&up[from..]).map(|_| from)
}

/// The marks at the start of a line: what it begins and where its words are
/// (from the line's start). `None`: the line has no marks of its own.
pub(crate) fn start(l: &str) -> Option<(What, usize)> {
    let pad = l.len() - l.trim_start_matches(' ').len();
    let t = &l[pad..];
    let hashes = t.bytes().take_while(|&c| c == b'#').count();
    if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') {
        return Some((What::Head(hashes as u8), pad + hashes + 1));
    }
    if t == "#" || t == "##" || t == "###" {
        return None;
    }
    if is_rule(t) {
        return Some((What::Rule, 0));
    }
    if let Some(r) = t.strip_prefix('>') {
        return Some((What::Quote, pad + 1 + r.starts_with(' ') as usize));
    }
    let depth = (pad / 2).min(5) as u8;
    if t.starts_with("- ") || t.starts_with("* ") || t.starts_with("+ ") {
        for (tick, box_) in [(1, "[ ] "), (2, "[x] "), (2, "[X] ")] {
            if t[2..].starts_with(box_) {
                return Some((What::Item { depth, number: 0, tick }, pad + 6));
            }
        }
        return Some((What::Item { depth, number: 0, tick: 0 }, pad + 2));
    }
    let digits = t.bytes().take_while(|c| c.is_ascii_digit()).count();
    if (1..=4).contains(&digits) && (t[digits..].starts_with(". ") || t[digits..].starts_with(") ")) {
        let number = t[..digits].parse().unwrap_or(1u16).max(1);
        return Some((What::Item { depth, number, tick: 0 }, pad + digits + 2));
    }
    None
}

/// A picture alone on its line.
fn is_picture(l: &str) -> bool {
    let l = l.trim();
    l.starts_with("![") && l.ends_with(')') && l.find("](").is_some_and(|k| !l[k..l.len() - 1].contains(')'))
}

/// Whether the line `a..e` begins something, so a paragraph stops before it.
fn begins(t: &str, a: usize, e: usize) -> bool {
    let l = &t[a..e];
    let s = l.trim_start();
    start(l).is_some()
        || s.starts_with("```")
        || is_picture(l)
        || s.starts_with("<!--")
        || e < t.len() && attr_line(l).is_some()
        || s.starts_with('|') && e < t.len() && is_table_rule(&t[e + 1..line_end(t, e + 1)])
}

pub(crate) fn blocks(t: &str, f: &mut dyn FnMut(&Block)) {
    blocks_from(t, 0, &mut |_| false, f);
}

/// The blocks from the part that begins at `from` on. `stop` is asked
/// before each block that a part may begin with, and true ends it there.
pub(crate) fn blocks_from(t: &str, from: usize, stop: &mut dyn FnMut(usize) -> bool, f: &mut dyn FnMut(&Block)) {
    let mut a = if from == 0 { rich::front(t).1 } else { from };
    let mut first = true;
    loop {
        // The empty lines before the next block: one divides, the ones
        // over it were left on purpose.
        let mut empty = 0;
        let from = a;
        let mut over = false;
        while blank(t, a, line_end(t, a)) {
            empty += 1;
            let e = line_end(t, a);
            if e == t.len() {
                over = true;
                break;
            }
            a = e + 1;
        }
        if empty > 0 {
            let show = !first as usize..if over { empty } else { empty - 1 };
            let mut p = from;
            for k in 0..empty {
                let e = line_end(t, p);
                if show.contains(&k) {
                    f(&Block { what: What::Empty, outer: (p, e), inner: (p, e) });
                }
                p = e + 1;
            }
        }
        if over {
            return;
        }
        // `---` at a part's start would read as the document's settings.
        if !first && !t[a..].starts_with("---") && stop(a) {
            return;
        }
        first = false;
        a = block(t, a, f);
        if a > t.len() {
            return;
        }
    }
}

/// Reads one block from the line at `a`; where the next line begins (past
/// the end when there is none).
fn block(t: &str, a: usize, f: &mut dyn FnMut(&Block)) -> usize {
    let e = line_end(t, a);
    let l = &t[a..e];
    let s = l.trim_start_matches(' ');
    let mut end = e;
    if e < t.len() && attr_line(l).is_some() {
        let ne = line_end(t, e + 1);
        if blank(t, e + 1, ne) {
            // Set, and nothing written yet.
            f(&Block { what: What::Para, outer: (e + 1, ne), inner: (e + 1, e + 1) });
            return ne + 1;
        }
        return block(t, e + 1, f);
    }
    let next = |end: &mut usize, go: &dyn Fn(usize, usize) -> bool| {
        while *end < t.len() {
            let (na, ne) = (*end + 1, line_end(t, *end + 1));
            if !go(na, ne) {
                break;
            }
            *end = ne;
        }
    };
    if s.starts_with("```") {
        let inside = (e + 1).min(t.len());
        let mut p = inside;
        while p < t.len() && !t[p..line_end(t, p)].trim_start().starts_with("```") {
            p = line_end(t, p) + 1;
        }
        let p = p.min(t.len());
        end = line_end(t, p);
        let stop = if p > inside && t.as_bytes()[p - 1] == b'\n' { p - 1 } else { p };
        f(&Block { what: What::Code, outer: (a, end), inner: (inside, stop.max(inside)) });
        return end + 1;
    }
    if s.starts_with("<!--") || s.starts_with("<") && s[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/')
    {
        // HTML in Markdown stays as it is, up to the next empty line.
        next(&mut end, &|na, ne| !blank(t, na, ne));
        f(&Block { what: What::Box, outer: (a, end), inner: (a, end) });
        return end + 1;
    }
    if is_picture(l) {
        f(&Block { what: What::Picture, outer: (a, e), inner: (a, e) });
        return e + 1;
    }
    if s.starts_with('|') && begins(t, a, e) {
        let rule = line_end(t, e + 1);
        cells(t, a, e, 0, f);
        end = rule;
        let mut row = 1;
        while end < t.len() && t[end + 1..].trim_start_matches(' ').starts_with('|') {
            let ne = line_end(t, end + 1);
            cells(t, end + 1, ne, row, f);
            row += 1;
            end = ne;
        }
        return end + 1;
    }
    let (what, words) = start(l).unwrap_or((What::Para, l.len() - s.len()));
    let words = words.min(l.len());
    match what {
        What::Rule => {
            f(&Block { what, outer: (a, e), inner: (a, e) });
            return e + 1;
        }
        What::Head(_) => {
            // A space at the end is one that was just typed.
            f(&Block { what, outer: (a, e), inner: (a + words, e) });
            return e + 1;
        }
        // A quote's empty line divides its paragraphs.
        What::Quote if l[words..].trim().is_empty() => {
            f(&Block { what, outer: (a, e), inner: (a + words, a + words) });
            return e + 1;
        }
        What::Quote => next(&mut end, &|na, ne| {
            start(&t[na..ne]).is_some_and(|(w, k)| w == What::Quote && !t[na + k..ne].trim().is_empty())
        }),
        _ => next(&mut end, &|na, ne| !blank(t, na, ne) && !begins(t, na, ne)),
    }
    let stop = end.max(a + words);
    // Spaces at the end count: they are what was just typed.
    f(&Block { what, outer: (a, end), inner: (a + words, stop) });
    end + 1
}

/// The cells of the table line `a..e`.
fn cells(t: &str, a: usize, e: usize, row: u16, f: &mut dyn FnMut(&Block)) {
    let b = t.as_bytes();
    let mut p = a + (t[a..e].len() - t[a..e].trim_start().len()) + 1;
    let mut col = 0;
    while p <= e && col < 12 {
        let mut q = p;
        while q < e && b[q] != b'|' {
            q += 1 + (b[q] == b'\\' && q + 1 < e) as usize;
        }
        if q >= e && blank(t, p.min(e), e) {
            break;
        }
        let inside = &t[p..q];
        // `||` goes on from the cell at its left, `^^` from the one above.
        if inside.is_empty() && col > 0 || inside.trim() == "^^" && row > 0 {
            col += 1;
            p = q + 1;
            continue;
        }
        let lead = inside.starts_with(' ') as usize;
        // One space on each side belongs to the bar.
        let to = if inside.len() > lead && inside.ends_with(' ') { q - 1 } else { q };
        let words = if inside.trim().is_empty() { (p + lead, p + lead) } else { (p + lead, to) };
        f(&Block { what: What::Cell { row, col, head: row == 0 }, outer: (p, q), inner: words });
        col += 1;
        p = q + 1;
    }
}

/// Where the closing mark `m` of a pair opened before `i` stands.
fn closing(b: &[u8], mut i: usize, m: &[u8]) -> Option<usize> {
    let c = m[0];
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            b'`' if c != b'`' => {
                i = b[i + 1..].iter().position(|&x| x == b'`').map_or(i + 1, |k| i + k + 2);
            }
            x if x == c => {
                let run = b[i..].iter().take_while(|&&x| x == c).count();
                let fits = match m.len() {
                    1 if c != b'`' => run % 2 == 1,
                    k => run >= k,
                };
                if fits {
                    return Some(i);
                }
                i += run;
            }
            _ => i += 1,
        }
    }
    None
}

/// The `]` that closes the `[` at `i`.
fn bracket(b: &[u8], mut i: usize) -> Option<usize> {
    let mut deep = 0;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            b'`' => i = b[i + 1..].iter().position(|&x| x == b'`').map_or(i, |k| i + k + 1),
            b'[' => deep += 1,
            b']' => {
                deep -= 1;
                if deep == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// `[words]{font="PT Serif"}` at `i`: where its `]` is, its end and what
/// it says.
fn span(t: &str, i: usize, end: usize) -> Option<(usize, usize, Attrs<'_>)> {
    let k = bracket(&t.as_bytes()[..end], i)?;
    let r = t.get(k + 1..end)?.strip_prefix('{')?;
    // A brace inside a font's name does not end it.
    let mut quoted = false;
    let n = r.bytes().position(|c| {
        quoted ^= c == b'"';
        c == b'}' && !quoted
    })?;
    Some((k, k + 1 + 1 + n + 1, Attrs::parse(&r[..n])?))
}

/// The letters of a block and its marks.
pub(crate) fn tokens(t: &str, bl: &Block, base: Look, f: &mut dyn FnMut(Token)) {
    let (mut i, end) = bl.inner;
    let b = &t.as_bytes()[..end];
    let mut look = base;
    // Bold and italics can close only with what opened them.
    let (mut bold, mut italic) = (0u8, 0u8);
    let mut link_ends = usize::MAX;
    // The spans open now: where each ends and the look outside it.
    let mut spans = [(0usize, 0usize, base); 4];
    let mut deep = 0usize;
    while i < end {
        let c = b[i];
        let one = |at: usize, len: usize, ch: char, look: Look| Token::Letter(Letter { at, len, ch, look });
        if bl.what == What::Code {
            let ch = t[i..].chars().next().unwrap_or(' ');
            f(one(i, ch.len_utf8(), ch, look));
            i += ch.len_utf8();
            continue;
        }
        if deep > 0 && i == spans[deep - 1].0 {
            deep -= 1;
            let (_, to, was) = spans[deep];
            f(Token::Close(Mark::Span, i, to - i));
            look =
                Look { bold: look.bold, italic: look.italic, strike: look.strike, link: look.link, code: false, ..was };
            i = to;
            continue;
        }
        if look.code && !base.code {
            if c == b'`' {
                f(Token::Close(Mark::Code, i, 1));
                look.code = false;
                i += 1;
                continue;
            }
        } else {
            let two = b.get(i + 1) == Some(&c);
            match c {
                b'\\' if b.get(i + 1).is_some_and(|x| x.is_ascii_punctuation()) => {
                    f(one(i, 2, b[i + 1] as char, look));
                    i += 2;
                    continue;
                }
                b'`' if closing(b, i + 1, b"`").is_some() => {
                    f(Token::Open(Mark::Code, i, 1));
                    look.code = true;
                    i += 1;
                    continue;
                }
                b'*' | b'_' if two && bold == c => {
                    f(Token::Close(Mark::Bold, i, 2));
                    (bold, look.bold) = (0, base.bold);
                    i += 2;
                    continue;
                }
                b'*' | b'_' if two && bold == 0 && closing(b, i + 2, &[c, c]).is_some_and(|k| k > i + 2) => {
                    f(Token::Open(Mark::Bold, i, 2));
                    (bold, look.bold) = (c, true);
                    i += 2;
                    continue;
                }
                b'*' | b'_' if italic == c && (c == b'*' || !b.get(i + 1).is_some_and(u8::is_ascii_alphanumeric)) => {
                    f(Token::Close(Mark::Italic, i, 1));
                    (italic, look.italic) = (0, false);
                    i += 1;
                    continue;
                }
                b'*' | b'_'
                    if italic == 0
                        && b.get(i + 1).is_some_and(|x| !x.is_ascii_whitespace() && *x != c)
                        && (c == b'*' || i == bl.inner.0 || !b[i - 1].is_ascii_alphanumeric())
                        && closing(b, i + 1, &[c]).is_some_and(|k| k > i + 1) =>
                {
                    f(Token::Open(Mark::Italic, i, 1));
                    (italic, look.italic) = (c, true);
                    i += 1;
                    continue;
                }
                b'~' if two && look.strike => {
                    f(Token::Close(Mark::Strike, i, 2));
                    look.strike = false;
                    i += 2;
                    continue;
                }
                b'~' if two && closing(b, i + 2, b"~~").is_some_and(|k| k > i + 2) => {
                    f(Token::Open(Mark::Strike, i, 2));
                    look.strike = true;
                    i += 2;
                    continue;
                }
                b'[' if deep < 4 && span(t, i, end).is_some() => {
                    let Some((k, to, a)) = span(t, i, end) else { continue };
                    f(Token::Open(Mark::Span, i, 1));
                    spans[deep] = (k, to, look);
                    deep += 1;
                    look.wear(&a, t);
                    i += 1;
                    continue;
                }
                b'!' | b'[' if link_ends == usize::MAX => {
                    let open = i + (c == b'!') as usize;
                    let parts = (b.get(open) == Some(&b'['))
                        .then(|| {
                            let k = open + t[open..end].find(']')?;
                            let to =
                                (b.get(k + 1) == Some(&b'(')).then(|| t[k..end].find(')').map(|e| k + e)).flatten();
                            Some((k, to))
                        })
                        .flatten();
                    match parts {
                        Some((_, Some(to))) if c == b'!' => {
                            f(one(i, to + 1 - i, OBJECT, look));
                            i = to + 1;
                            continue;
                        }
                        Some((k, Some(_))) if c == b'[' => {
                            f(Token::Open(Mark::Link, i, 1));
                            look.link = true;
                            link_ends = k;
                            i += 1;
                            continue;
                        }
                        Some((k, None)) if c == b'[' && b.get(i + 1) == Some(&b'^') && k > i + 2 => {
                            // [^2]: the whole mark is the footnote's number.
                            let ch = b[i + 2] as char;
                            f(one(i, k + 1 - i, ch, Look { note: true, ..look }));
                            i = k + 1;
                            continue;
                        }
                        _ => {}
                    }
                }
                b']' if i == link_ends => {
                    let to = t[i..end].find(')').map_or(end, |e| i + e + 1);
                    f(Token::Close(Mark::Link, i, to - i));
                    look.link = false;
                    link_ends = usize::MAX;
                    i = to;
                    continue;
                }
                b'<' if t[i..end].get(..4).is_some_and(|x| x.eq_ignore_ascii_case("<br>")) => {
                    f(one(i, 4, '\n', look));
                    i += 4;
                    continue;
                }
                b'&' => {
                    if let Some((ch, n)) = entity(&t[i..end]) {
                        f(one(i, n, ch, look));
                        i += n;
                        continue;
                    }
                }
                _ => {}
            }
        }
        // Two spaces at a line's end make a real new line; they are part
        // of it.
        let pad = b[i..].iter().take_while(|&&x| x == b' ').count();
        let hard = pad >= 2 && b.get(i + pad) == Some(&b'\n');
        if c == b'\n' || hard {
            // A line that goes on: one space, with the marks of the next
            // line's start.
            let from = i;
            i += if hard { pad } else { 0 };
            let e = line_end(t, i + 1).min(end);
            let l = &t[i + 1..e];
            let skip = match (bl.what, start(l)) {
                (What::Quote, Some((What::Quote, k))) => k,
                _ => l.len() - l.trim_start().len(),
            };
            i += 1 + skip;
            f(one(from, i - from, if hard { '\n' } else { ' ' }, look));
            continue;
        }
        let ch = t[i..].chars().next().unwrap_or(' ');
        f(one(i, ch.len_utf8(), ch, look));
        i += ch.len_utf8();
    }
}

/// Where the table around `at` begins (its first `|` line).
pub(crate) fn table_start(t: &str, at: usize) -> usize {
    let mut a = t[..at].rfind('\n').map_or(0, |k| k + 1);
    while a > 0 {
        let up = t[..a - 1].rfind('\n').map_or(0, |k| k + 1);
        if !t[up..a].trim_start_matches(' ').starts_with('|') {
            break;
        }
        a = up;
    }
    a
}
