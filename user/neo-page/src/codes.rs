//! Show codes (step 1661): what makes the letters of a block look as they
//! do, each one by itself and where it stands: the style, the paragraph's
//! attributes, bold, a font. A code taken away takes its look with it, and
//! the words stay.
//!
//! Inspired by: Reveal Codes in WordPerfect (1980s; Alt+F3 in 5.1, 1989).

use crate::edit::Text;
use crate::{block_at, md, rich, tokens, Block, Kind, Letter, Mark, Token, What};

/// What a code is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tag {
    /// A heading, an item, a quote, code, a table's cell.
    Style(What),
    /// A picture, a line, a grey box.
    Object(What),
    /// One attribute of the paragraph, as `.center` or `after=12pt`.
    Para,
    /// One attribute of some letters, as `size=16`; true where they begin.
    Span(bool),
    /// Bold, italics, code, struck, a link; true where they begin.
    Mark(Mark, bool),
}

/// A code and the bytes it stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Code {
    pub tag: Tag,
    /// Where it stands among the letters.
    pub at: usize,
    /// Its own words in the text: the attribute, or the mark.
    pub own: (usize, usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bit {
    Code(Code),
    Letter(Letter),
}

/// The words between `{` at `a` and the `}` before `e`.
fn each(t: &str, a: usize, e: usize, f: &mut dyn FnMut((usize, usize))) {
    let Some(s) = t.get(a + 1..e).and_then(|s| s.trim_end().strip_suffix('}')) else { return };
    rich::words(s, &mut |w| {
        let at = a + 1 + (w.as_ptr() as usize - s.as_ptr() as usize);
        f((at, at + w.len()));
        true
    });
}

/// The other end of the mark at `at`: both, the first one first.
pub fn pair(t: &str, kind: Kind, b: &Block, at: usize) -> Option<((usize, usize), (usize, usize))> {
    let mut open = [(Mark::Other, 0usize, 0usize); 16];
    let mut n = 0;
    let mut found = None;
    tokens(t, kind, b, &mut |k| match k {
        Token::Open(m, a, l) if n < 16 => {
            open[n] = (m, a, l);
            n += 1;
        }
        Token::Close(m, a, l) => {
            // The last one of its kind: marks may cross.
            if let Some(k) = open[..n].iter().rposition(|o| o.0 == m) {
                let o = open[k];
                open.copy_within(k + 1..n, k);
                n -= 1;
                if o.1 == at || a == at {
                    found = Some(((o.1, o.1 + o.2), (a, a + l)));
                }
            }
        }
        _ => {}
    });
    found
}

/// The codes and letters of a block, in the order they stand.
pub fn codes(t: &str, kind: Kind, b: &Block, f: &mut dyn FnMut(Bit)) {
    let first = !matches!(b.what, What::Cell { row, col, .. } if row > 0 || col > 0);
    let top = if matches!(b.what, What::Cell { .. }) { md::table_start(t, b.outer.0) } else { b.outer.0 };
    if let Some(a) = Some(top).filter(|_| kind == Kind::Md && first).and_then(|k| md::attrs_over(t, k)) {
        each(t, a, top - 1, &mut |own| f(Bit::Code(Code { tag: Tag::Para, at: b.inner.0, own })));
    }
    if b.what.is_object() {
        return f(Bit::Code(Code { tag: Tag::Object(b.what), at: b.outer.0, own: b.outer }));
    }
    if !matches!(b.what, What::Para | What::Empty) {
        let own = (b.outer.0, b.inner.0.max(b.outer.0));
        f(Bit::Code(Code { tag: Tag::Style(b.what), at: b.inner.0, own }));
    }
    tokens(t, kind, b, &mut |k| match k {
        Token::Letter(l) => f(Bit::Letter(l)),
        Token::Open(Mark::Other, ..) | Token::Close(Mark::Other, ..) => {}
        Token::Open(Mark::Span, a, n) => {
            if let Some((_, (z, e))) = pair(t, kind, b, a) {
                each(t, z + 1, e, &mut |own| f(Bit::Code(Code { tag: Tag::Span(true), at: a + n, own })));
            }
        }
        Token::Close(Mark::Span, a, n) => {
            each(t, a + 1, a + n, &mut |own| f(Bit::Code(Code { tag: Tag::Span(false), at: a, own })));
        }
        Token::Open(m, a, n) => f(Bit::Code(Code { tag: Tag::Mark(m, true), at: a + n, own: (a, a + n) })),
        Token::Close(m, a, n) => f(Bit::Code(Code { tag: Tag::Mark(m, false), at: a, own: (a, a + n) })),
    });
}

/// The letters a code holds; for a style or a paragraph all of them.
pub fn covers(t: &str, kind: Kind, b: &Block, c: &Code) -> (usize, usize) {
    match c.tag {
        Tag::Mark(..) => pair(t, kind, b, c.own.0).map(|(o, z)| (o.1, z.0)),
        Tag::Span(_) => span_of(t, kind, b, c).map(|(o, z)| (o.1, z.0)),
        Tag::Object(_) => Some(b.outer),
        _ => None,
    }
    .unwrap_or(b.inner)
}

/// The `[` and the `]{…}` an attribute of letters stands in.
fn span_of(t: &str, kind: Kind, b: &Block, c: &Code) -> Option<((usize, usize), (usize, usize))> {
    let mut found = None;
    tokens(t, kind, b, &mut |k| {
        if let Token::Close(Mark::Span, a, n) = k {
            if a < c.own.0 && c.own.1 < a + n {
                found = Some(a);
            }
        }
    });
    pair(t, kind, b, found?)
}

impl Text<'_> {
    /// Takes away the code whose own words begin at `at` in the cursor's
    /// block. False when there is none, or it cannot go by itself (a cell).
    pub fn uncode(&mut self, at: usize, own: Tag) -> bool {
        let kind = self.kind;
        let b = block_at(self.text(), kind, self.at);
        let mut found = None;
        codes(self.text(), kind, &b, &mut |x| match x {
            Bit::Code(c) if c.own.0 == at && core::mem::discriminant(&c.tag) == core::mem::discriminant(&own) => {
                found = Some(c)
            }
            _ => {}
        });
        let Some(c) = found else { return false };
        match c.tag {
            Tag::Style(What::Cell { .. }) => false,
            Tag::Style(_) => self.set_block(What::Para),
            Tag::Object(_) => self.delete_range(b.outer.0, b.outer.1),
            Tag::Mark(..) => match pair(self.text(), kind, &b, at) {
                Some((o, z)) => self.replace(z.0, z.1, b"") && self.replace(o.0, o.1, b""),
                None => false,
            },
            Tag::Para => {
                let t = self.text();
                let from = t[..at].rfind('{').unwrap_or(at);
                let line = t[from..].find('\n').map_or(t.len(), |k| from + k + 1);
                if t[from..line].trim() == &t[from..=c.own.1] {
                    // The only one: the line goes.
                    if from + 1 == at {
                        return self.replace(from, line, b"");
                    }
                }
                self.unword(c.own)
            }
            Tag::Span(_) => {
                let Some((o, z)) = span_of(self.text(), kind, &b, &c) else { return false };
                if z.0 + 2 == at && z.1 == c.own.1 + 1 {
                    return self.replace(z.0, z.1, b"") && self.replace(o.0, o.1, b"");
                }
                self.unword(c.own)
            }
        }
    }

    /// One word of `{…}` out, with the space beside it.
    fn unword(&mut self, (a, e): (usize, usize)) -> bool {
        let b = self.text().as_bytes();
        let (a, e) = if b.get(e) == Some(&b' ') { (a, e + 1) } else { (a - (b[a - 1] == b' ') as usize, e) };
        self.replace(a, e, b"")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(t: &str, kind: Kind) -> String {
        let mut o = String::new();
        crate::blocks(t, kind, &mut |b| {
            codes(t, kind, b, &mut |x| match x {
                Bit::Letter(l) => o.push(l.ch),
                Bit::Code(c) => {
                    let w = match c.tag {
                        Tag::Style(w) | Tag::Object(w) => format!("{w:?}"),
                        Tag::Mark(m, on) => format!("{}{m:?}", if on { "" } else { "/" }),
                        Tag::Para => t[c.own.0..c.own.1].into(),
                        Tag::Span(on) => format!("{}{}", if on { "" } else { "/" }, &t[c.own.0..c.own.1]),
                    };
                    o.push_str(&format!("[{w}]"));
                }
            });
            o.push('|');
        });
        o
    }

    const T: &str = "{.center after=12pt}\n# Na*slov*\n\nA [cr **deb** x]{color=#c00000 .u} [v](x.md)\n\n- st\n";

    #[test]
    fn every_code_stands_where_it_works() {
        assert_eq!(
            show(T, Kind::Md),
            "[.center][after=12pt][Head(1)]Na[Italic]slov[/Italic]|\
             A [color=#c00000][.u]cr [Bold]deb[/Bold] x[/color=#c00000][/.u] [Link]v[/Link]|\
             [Item { depth: 0, number: 0, tick: 0 }]st|"
        );
        assert_eq!(show("<h2>a<b>c</b></h2>", Kind::Html), "[Head(2)]a[Bold]c[/Bold]|");
    }

    /// Takes away every code by itself: the words stay, that code goes.
    #[test]
    fn a_code_taken_away_leaves_the_words() {
        for (t, kind) in [(T, Kind::Md), ("<p>x <b>y <i>z</i></b></p><h1>q</h1>", Kind::Html)] {
            let words = |t: &str| {
                let mut o = String::new();
                crate::blocks(t, kind, &mut |b| crate::letters(t, kind, b, &mut |l| o.push(l.ch)));
                o
            };
            let count = |t: &str| show(t, kind).matches('[').count();
            let mut all = vec![];
            crate::blocks(t, kind, &mut |b| {
                codes(t, kind, b, &mut |x| {
                    if let Bit::Code(c) = x {
                        all.push((b.inner.0, c));
                    }
                })
            });
            for (at, c) in all {
                let mut m = vec![0u8; 4096];
                m[..t.len()].copy_from_slice(t.as_bytes());
                let mut x = Text { b: &mut m, n: t.len(), at, kind };
                assert!(x.uncode(c.own.0, c.tag), "{c:?}");
                let gone = if matches!(c.tag, Tag::Mark(..) | Tag::Span(_)) { 2 } else { 1 };
                assert_eq!(words(x.text()), words(t), "{c:?}: {}", x.text());
                assert_eq!(count(x.text()), count(t) - gone, "{c:?}: {}", x.text());
            }
        }
    }
}
