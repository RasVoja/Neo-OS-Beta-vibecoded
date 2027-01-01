//! Old documents (step 1668): QL Quill `_doc`, WordStar 3 to 7, IFF FTXT,
//! ProWrite, the words of Wordworth and Final Writer, and texts with the
//! printer's codes in them or in YUSCII. Each is read into Quill's
//! Markdown with its bold, italic and underlined words, its headings, its
//! headers and footers; what is left out is counted. None is written.
//!
//! The kinds, from their public descriptions: the WordStar 7 file format
//! (MicroPro/WordStar, 1991), the IFF WORD form (New Horizons, 1988) and
//! IFF FTXT (Electronic Arts, 1985), ESC/P (Epson, 1980s).
//!
//! Inspired by: those programs: Quill (Psion, 1984), WordStar (MicroPro,
//! 1978), ProWrite (1987), Wordworth (Digita, 1991); YUSCII (1980s).

use crate::common;
use crate::filter::{Job, Losses, Lost};
use crate::mdout::{Look, MdOut, Para};
use crate::Error;
use neo_locale::charset::{decode_byte, rank, Charset};
use neo_page::rich::{Align, Attrs, Paper};

const BOLD: u8 = 1;
const ITALIC: u8 = 2;
const UNDER: u8 = 4;
const STRIKE: u8 = 8;
const SUPER: u8 = 16;
const SUB: u8 = 32;
/// The printer's wide letters: a title.
const WIDE: u8 = 64;

/// The paragraph being gathered; whole at its end, so what is a heading
/// is known before it is written.
struct Flow<'a, 'd> {
    /// None on the first time through, which only looks at the letters.
    m: Option<MdOut<'a, 'd>>,
    text: &'a mut [u8],
    n: usize,
    runs: [(u32, u8); 300],
    nr: usize,
    bits: u8,
    /// The set of the plain letters, and of those past ASCII.
    set: Charset,
    high: Charset,
    align: Align,
    /// Empty lines since the last paragraph.
    empty: u32,
    heads: u32,
    /// A heading of this level, whatever it looks like.
    level: u8,
    page: bool,
    seen: usize,
}

impl<'a> Flow<'a, '_> {
    fn new(text: &'a mut [u8], set: Charset, high: Charset) -> Self {
        Flow {
            m: None,
            text,
            n: 0,
            runs: [(0, 0); 300],
            nr: 0,
            bits: 0,
            set,
            high,
            align: Align::Left,
            empty: 0,
            heads: 0,
            level: 0,
            page: false,
            seen: 0,
        }
    }

    fn put(&mut self, c: char) {
        if c < ' ' && !matches!(c, '\t' | '\n') {
            return;
        }
        if self.nr == 0 || self.runs[self.nr - 1].1 != self.bits {
            if self.nr == self.runs.len() {
                // A paragraph of confetti: its rest looks like its end.
                self.nr -= 1;
            }
            self.runs[self.nr] = (self.n as u32, self.bits);
            self.nr += 1;
        }
        if self.n + 4 <= self.text.len() {
            self.n += c.encode_utf8(&mut self.text[self.n..]).len();
        }
    }

    /// A letter as the file has it.
    fn byte(&mut self, b: u8) {
        self.put(decode_byte(if b < 0x80 { self.set } else { self.high }, b));
    }

    fn last(&self) -> Option<u8> {
        self.n.checked_sub(1).map(|k| self.text[k])
    }

    fn space(&mut self) {
        if self.n > 0 && !matches!(self.last(), Some(b' ' | b'\n')) {
            self.put(' ');
        }
    }

    /// Whether the whole paragraph is a title: short, in bold or wide
    /// letters, not a sentence.
    fn heading(&self, t: &str) -> bool {
        let t = t.trim();
        let strong = self.runs[..self.nr].iter().enumerate().all(|(k, (from, bits))| {
            let to = self.runs[..self.nr].get(k + 1).map_or(self.n, |r| r.0 as usize);
            bits & (BOLD | WIDE) != 0
                || core::str::from_utf8(&self.text[*from as usize..to]).is_ok_and(|s| s.trim().is_empty())
        });
        strong
            && !t.contains('\n')
            && t.chars().count() <= 70
            && t.chars().any(char::is_alphabetic)
            && !t.ends_with(['.', ',', ';', ':'])
    }

    fn par(&mut self) {
        let (n, nr) = (core::mem::take(&mut self.n), core::mem::take(&mut self.nr));
        let level = core::mem::take(&mut self.level);
        self.seen += n;
        let text = core::str::from_utf8(&self.text[..n]).unwrap_or("");
        if text.trim().is_empty() {
            self.empty += 1;
            return;
        }
        (self.n, self.nr) = (n, nr);
        let text = core::str::from_utf8(&self.text[..n]).unwrap_or("");
        let head = level > 0 || self.heading(text);
        (self.n, self.nr) = (0, 0);
        // One empty line is how they kept paragraphs apart.
        let empty = core::mem::take(&mut self.empty).saturating_sub(1);
        let page = core::mem::take(&mut self.page);
        let align = core::mem::replace(&mut self.align, Align::Left);
        let first = self.heads == 0;
        self.heads += head as u32;
        let Some(m) = self.m.as_mut() else { return };
        for _ in 0..empty.min(5) {
            m.start(Para::Plain);
            m.end();
        }
        let list = ["- ", "* ", "• ", "o "].iter().find(|b| text.trim_start().starts_with(**b));
        m.start(match (head, list) {
            (true, _) if level > 0 => Para::Heading(level),
            (true, _) => Para::Heading(if first { 1 } else { 2 }),
            (_, Some(_)) => Para::Item { numbered: false, level: 0, no: 0 },
            _ => Para::Plain,
        });
        // A tab at the start moves the first line in.
        let first = (!head && align == Align::Left && text.trim_start_matches(' ').starts_with('\t')).then_some(720);
        m.attrs = Attrs { page, align: (align != Align::Left).then_some(align), first, ..Attrs::default() };
        let mut skip = match (head, list) {
            (false, Some(_)) => text.len() - text.trim_start().len() + text.trim_start().find(' ').unwrap_or(0) + 1,
            _ => text.len() - text.trim_start().len(),
        };
        for (k, (from, bits)) in self.runs[..nr].iter().enumerate() {
            let to = self.runs[..nr].get(k + 1).map_or(n, |r| r.0 as usize);
            let from = (*from as usize).max(skip);
            if from >= to {
                continue;
            }
            skip = 0;
            let rich = Attrs {
                under: (bits & UNDER != 0 && !head).then_some(true),
                raise: if bits & SUPER != 0 {
                    Some(1)
                } else if bits & SUB != 0 {
                    Some(-1)
                } else {
                    None
                },
                ..Attrs::default()
            };
            let look = Look {
                bold: bits & (BOLD | WIDE) != 0 && !head,
                italic: bits & ITALIC != 0,
                strike: bits & STRIKE != 0,
                code: false,
                rich,
            };
            for (i, line) in text[from..to].split('\n').enumerate() {
                if i > 0 {
                    m.line_break();
                }
                for (i, part) in line.split('\t').enumerate() {
                    if i > 0 {
                        m.tab();
                    }
                    m.text(part, look);
                }
            }
        }
        m.end();
    }
}

/// What the first time through finds: a header and a footer.
struct Ends {
    b: [[u8; 200]; 2],
    n: [usize; 2],
}

impl Ends {
    fn new() -> Ends {
        Ends { b: [[0; 200]; 2], n: [0; 2] }
    }
    fn put(&mut self, k: usize, c: char) {
        let n = &mut self.n[k];
        if *n + 4 <= 200 && !c.is_control() && !matches!(c, '{' | '}' | '|') {
            *n += c.encode_utf8(&mut self.b[k][*n..]).len();
        }
    }
    fn word(&mut self, k: usize, w: &str) {
        if self.n[k] + w.len() <= 200 {
            self.b[k][self.n[k]..self.n[k] + w.len()].copy_from_slice(w.as_bytes());
            self.n[k] += w.len();
        }
    }
    fn get(&self, k: usize) -> &str {
        core::str::from_utf8(&self.b[k][..self.n[k]]).unwrap_or("").trim()
    }
}

type Walk = fn(&[u8], &mut Flow, &mut Ends, &mut Losses);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Ql,
    Star,
    Ftxt,
    ProWrite,
    Words,
    Codes,
}

/// The kind by its first bytes and by what is in it.
fn kind(d: &[u8], name: &str) -> Option<(Kind, &'static str)> {
    let end = name.rsplit_once(['.', '_']).map_or("", |x| x.1);
    let is = |l: &[&str]| l.iter().any(|e| end.eq_ignore_ascii_case(e));
    if d.get(2..10) == Some(b"vrm1qdf0") {
        return Some((Kind::Ql, "QL Quill"));
    }
    if d.starts_with(b"FORM") {
        return Some(match d.get(8..12)? {
            b"FTXT" => (Kind::Ftxt, "IFF FTXT"),
            b"WORD" => (Kind::ProWrite, "ProWrite"),
            b"WOWO" => (Kind::Words, "Wordworth"),
            b"SWRT" => (Kind::Words, "Final Writer"),
            _ => return None,
        });
    }
    if d.len() > 130 && d[0] == 0x1D && d[3] == 0 {
        return Some((Kind::Star, if d[4] >= 0x60 { "WordStar 6/7" } else { "WordStar 5" }));
    }
    // A Word, a ZIP or a program is none of these.
    let look = &d[..d.len().min(4096)];
    if look.contains(&0) || d.starts_with(b"PK") || d.starts_with(b"{\\rtf") {
        return None;
    }
    let soft = look.windows(2).filter(|w| *w == [0x8D, 0x0A]).count();
    let dots = look.split(|b| *b == b'\n').filter(|l| dot(l).is_some()).count();
    let toggles = look.iter().filter(|b| matches!(b, 0x02 | 0x13 | 0x14 | 0x16 | 0x18 | 0x19)).count();
    if soft > 0 || (is(&["ws", "ws3", "ws4", "wst", "doc"]) && dots + toggles > 0) || (dots > 1 && toggles > 1) {
        return Some((Kind::Star, "WordStar"));
    }
    (has_codes(look) || is_yuscii(look)).then_some((Kind::Codes, "text"))
}

/// Codes for a printer, or letters printed twice.
fn has_codes(d: &[u8]) -> bool {
    d.windows(2).any(|w| w[0] == 0x1B && matches!(w[1], b'E' | b'G' | b'4' | b'-' | b'S' | b'W' | b'@'))
        || d.windows(3).filter(|w| w[1] == 8 && (w[0] == w[2] || w[0] == b'_')).count() > 1
}

/// YUSCII beyond doubt, with a line under a title.
fn is_yuscii(d: &[u8]) -> bool {
    yuscii(d).is_some() && d.split(|b| *b == b'\n').any(|l| rule(l).is_some())
}

/// A text that Quill should open through this filter although its name
/// says only *text*.
pub fn wants(d: &[u8]) -> bool {
    kind(d, "").is_some()
}

fn yuscii(d: &[u8]) -> Option<Charset> {
    rank(d)[0].filter(|g| g.sure >= 60 && matches!(g.set, Charset::Yuscii | Charset::YusciiCyr)).map(|g| g.set)
}

pub fn read(j: &mut Job) -> Result<usize, Error> {
    let d = j.data;
    let (kind, was) = kind(d, j.name).ok_or(Error::NotMine)?;
    j.was = was;
    let (walk, high): (Walk, _) = match kind {
        Kind::Ql => (ql, Charset::Cp1252),
        Kind::Star => (star, Charset::Cp852),
        Kind::Ftxt => (ftxt, Charset::Cp1252),
        Kind::ProWrite => (prowrite, Charset::Cp1252),
        Kind::Words => (words, Charset::Cp1252),
        Kind::Codes => (codes, Charset::Cp852),
    };
    let (text, seven) = j.room.split_at_mut(j.room.len() / 2);
    // The letters' set is told by the plain ones.
    let mut n = 0;
    for &b in d.iter().filter(|b| matches!(**b, 0x20..=0x7E | b'\n') || (kind == Kind::Star && **b >= 0xA1)) {
        if n == seven.len().min(64 << 10) {
            break;
        }
        seven[n] = b & 0x7F;
        n += 1;
    }
    let plain = match kind {
        Kind::Ql => None,
        _ => yuscii(&seven[..n]),
    };
    let high = match (kind, rank(d)[0]) {
        (Kind::Codes, Some(g)) if g.sure >= 40 => g.set,
        _ => high,
    };
    let mut ends = Ends::new();
    let mut lost = Losses::default();
    let set = plain.unwrap_or(Charset::Cp1252);
    {
        let mut f = Flow::new(text, set, high);
        walk(d, &mut f, &mut ends, &mut lost);
        f.par();
        if f.seen == 0 {
            return Err(Error::Damaged);
        }
    }
    j.losses = lost;
    let mut m = MdOut::new(j.out);
    let paper = Paper { header: ends.get(0), footer: ends.get(1), ..Paper::default() };
    common::front(&mut m.o, &paper, None);
    let mut f = Flow::new(text, set, high);
    f.m = Some(m);
    walk(d, &mut f, &mut Ends::new(), &mut Losses::default());
    f.par();
    f.m.map_or(Err(Error::Damaged), MdOut::finish)
}

// --------------------------------------------------------------- QL Quill

/// The QL's own letters from 0x80.
const QL: [char; 64] = [
    'ä', 'ã', 'å', 'é', 'ö', 'õ', 'ø', 'ü', 'ç', 'ñ', 'æ', 'œ', 'á', 'à', 'â', 'ë', 'è', 'ê', 'ï', 'í', 'ì', 'î', 'ó',
    'ò', 'ô', 'ú', 'ù', 'û', 'ß', '¢', '¥', '`', 'Ä', 'Ã', 'Å', 'É', 'Ö', 'Õ', 'Ø', 'Ü', 'Ç', 'Ñ', 'Æ', 'Œ', 'α', 'δ',
    'θ', 'λ', 'μ', 'π', 'φ', '¡', '¿', '§', '¤', '«', '»', '°', '÷', '←', '→', '↑', '↓', '·',
];

/// Twenty bytes at the start, then the text: paragraphs ended by 0, the
/// header and the footer first. After it come tables Quill made for
/// itself.
fn ql(d: &[u8], f: &mut Flow, ends: &mut Ends, _: &mut Losses) {
    let four = |k: usize| d.get(k..k + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let two = |k: usize| d.get(k..k + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]) as usize);
    let (text, tables) = (four(10), two(14) + two(16) + two(18));
    // The length is counted with the first twenty bytes or without them.
    let end = if text + tables == d.len() { text } else { text.saturating_add(20) };
    let text = d.get(20..end.min(d.len())).unwrap_or(&[]);
    let mut k = 0;
    for b in text {
        match b {
            0 if k < 2 => k += 1,
            0 => f.par(),
            14 => break,
            12 => {
                f.par();
                f.page = true;
            }
            15 => f.bits ^= BOLD,
            16 => f.bits ^= UNDER,
            17 => f.bits ^= SUB,
            18 => f.bits ^= SUPER,
            30 => {}
            _ => {
                let c = match b {
                    b'`' => '£',
                    0x7F => '©',
                    0x80..=0xBF => QL[(b - 0x80) as usize],
                    b => *b as char,
                };
                if k < 2 {
                    ends.put(k, c);
                } else {
                    f.put(c);
                }
            }
        }
    }
    for k in 0..2 {
        // `none` in the header is how Quill says there is none.
        if ends.get(k).eq_ignore_ascii_case("none") {
            ends.n[k] = 0;
        }
        if let Some(at) = ends.get(k).find("nnn") {
            let mut t = [0u8; 200];
            let s = ends.get(k);
            let (a, z) = (&s[..at], &s[at + 3..]);
            let n = (a.len() + 6 + z.len()).min(200);
            t[..a.len()].copy_from_slice(a.as_bytes());
            t[a.len()..a.len() + 6].copy_from_slice(b"{page}");
            t[a.len() + 6..n].copy_from_slice(&z.as_bytes()[..n - a.len() - 6]);
            (ends.b[k], ends.n[k]) = (t, n);
        }
    }
}

// --------------------------------------------------------------- WordStar

/// A dot command: its two letters and the rest of the line.
fn dot(l: &[u8]) -> Option<([u8; 2], &[u8])> {
    let c = [l.get(1)?.to_ascii_lowercase(), l.get(2)?.to_ascii_lowercase()];
    (l[0] == b'.' && c[0].is_ascii_lowercase() && c[1].is_ascii_alphanumeric()).then(|| (c, &l[3..]))
}

fn star(d: &[u8], f: &mut Flow, ends: &mut Ends, lost: &mut Losses) {
    let mut i = 0;
    let (mut begin, mut lead, mut fonts) = (true, 0usize, false);
    while i < d.len() {
        let b = d[i];
        if begin && b == b'.' {
            let end = d[i..].iter().position(|c| *c == 0x0D || *c == 0x0A).map_or(d.len(), |e| i + e);
            if let Some((c, rest)) = dot(&d[i..end]) {
                match &c {
                    b"pa" => {
                        f.par();
                        f.page = true;
                    }
                    b"he" | b"h1" | b"fo" | b"f1" => {
                        let k = (c[0] == b'f') as usize;
                        ends.n[k] = 0;
                        for &c in rest {
                            match c & 0x7F {
                                b'#' => ends.word(k, "{page}"),
                                c => ends.put(k, decode_byte(f.set, c)),
                            }
                        }
                    }
                    b"co" if rest.iter().any(|c| matches!(c, b'2'..=b'9')) => lost.add(Lost::Columns),
                    _ => {}
                }
                i = end;
                while i < d.len() && matches!(d[i], 0x0D | 0x0A | 0x8D) {
                    i += 1;
                    if d[i - 1] == 0x0A {
                        break;
                    }
                }
                continue;
            }
        }
        i += 1;
        let line = begin;
        begin = false;
        match b {
            0x1D => {
                let n = u16::from_le_bytes([d.get(i).copied().unwrap_or(0), d.get(i + 1).copied().unwrap_or(0)]);
                match d.get(i + 2) {
                    Some(3 | 4) => lost.add(Lost::Notes),
                    Some(5 | 6) => lost.add(Lost::Comments),
                    Some(9) => f.put('\t'),
                    Some(0x10) => lost.add(Lost::Pictures),
                    Some(0x0F) => lost.add(Lost::Codes),
                    Some(2 | 0x15) if !core::mem::replace(&mut fonts, true) => lost.add(Lost::Fonts),
                    _ => {}
                }
                i += n as usize + 2;
                begin = line;
            }
            0x1B => {
                if let Some(c) = d.get(i) {
                    f.byte(*c);
                }
                i += 2;
            }
            0x0D => {
                i += (d.get(i) == Some(&0x0A)) as usize;
                // In the middle: as far from the left as from the right.
                let wide = f.text[..f.n].iter().filter(|c| **c & 0xC0 != 0x80).count();
                if lead >= 8 && wide < 50 && (2 * lead + wide).abs_diff(65) <= 6 {
                    f.align = Align::Center;
                }
                f.par();
                (begin, lead) = (true, 0);
            }
            0x8D => {
                i += (d.get(i) == Some(&0x0A)) as usize;
                f.space();
                begin = true;
            }
            0x0A => {}
            0x0C => {
                f.par();
                f.page = true;
                begin = true;
            }
            0x1A => break,
            0x1F => {
                // A word cut at the line's end goes together again.
                if d.get(i) == Some(&0x8D) {
                    i += 2;
                    begin = true;
                } else {
                    f.put('-');
                }
            }
            0x02 | 0x04 => f.bits ^= BOLD,
            0x13 => f.bits ^= UNDER,
            0x14 => f.bits ^= SUPER,
            0x16 => f.bits ^= SUB,
            0x18 => f.bits ^= STRIKE,
            0x19 => f.bits ^= ITALIC,
            0x09 => f.put('\t'),
            0x0F => f.put('\u{A0}'),
            0x05 | 0x11 | 0x12 | 0x17 => lost.add(Lost::Codes),
            0x00..=0x1E => {}
            b' ' | 0xA0 if f.n == 0 => lead += 1,
            0xA0 => f.space(),
            b' ' => f.put(' '),
            // The last letter of a word had its top bit set.
            _ => f.byte(b & 0x7F),
        }
        if line && b != 0x0D && b != 0x8D && f.n == 0 && b == b' ' {
            begin = false;
        }
    }
}

// -------------------------------------------------------------------- IFF

/// The pieces of a FORM: their names and contents.
fn chunks(d: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut at = 12;
    core::iter::from_fn(move || {
        let h = d.get(at..at + 8)?;
        let n = u32::from_be_bytes([h[4], h[5], h[6], h[7]]) as usize;
        let to = (at + 8).saturating_add(n).min(d.len());
        let body = &d[at + 8..to];
        at = to + (n & 1);
        Some((&h[..4], body))
    })
}

fn ftxt(d: &[u8], f: &mut Flow, _: &mut Ends, lost: &mut Losses) {
    for (name, c) in chunks(d) {
        if name == b"FONS" {
            lost.add(Lost::Fonts);
        }
        if name != b"CHRS" {
            continue;
        }
        let mut i = 0;
        while i < c.len() {
            let b = c[i];
            i += 1;
            if b == 0x9B || (b == 0x1B && c.get(i) == Some(&b'[')) {
                i += (b == 0x1B) as usize;
                let a = i;
                while c.get(i).is_some_and(|b| !(0x40..0x7F).contains(b)) {
                    i += 1;
                }
                if c.get(i) == Some(&b'm') {
                    for n in c[a..i].split(|b| *b == b';') {
                        match n {
                            b"" | b"0" => f.bits = 0,
                            b"1" => f.bits |= BOLD,
                            b"3" => f.bits |= ITALIC,
                            b"4" => f.bits |= UNDER,
                            b"22" => f.bits &= !BOLD,
                            b"23" => f.bits &= !ITALIC,
                            b"24" => f.bits &= !UNDER,
                            _ => {}
                        }
                    }
                }
                i += 1;
                continue;
            }
            match b {
                b'\n' => f.par(),
                0x0C => {
                    f.par();
                    f.page = true;
                }
                _ => f.byte(b),
            }
        }
    }
}

fn prowrite(d: &[u8], f: &mut Flow, ends: &mut Ends, lost: &mut Losses) {
    let bits = |style: u8, misc: u8| {
        [(1, UNDER), (2, BOLD), (4, ITALIC)].iter().filter(|s| style & s.0 != 0).map(|s| s.1).sum::<u8>()
            | [0, SUPER, SUB][(misc as usize).min(3) % 3]
    };
    // Where the text goes: the document, the header or the footer.
    let mut place = 2;
    let (mut base, mut align) = (0u8, Align::Left);
    let mut all = chunks(d).peekable();
    while let Some((name, c)) = all.next() {
        match name {
            b"FONT" if lost.0[Lost::Fonts as usize] == 0 => lost.add(Lost::Fonts),
            b"DOC " => place = 2,
            b"HEAD" => place = 0,
            b"FOOT" => place = 1,
            b"PCTS" => place = 3,
            b"PINF" => lost.add(Lost::Pictures),
            b"PAGE" => f.page = true,
            b"PARA" if c.len() >= 11 => {
                align = [Align::Left, Align::Center, Align::Right, Align::Justify][c[7] as usize & 3];
                base = bits(c[9], c[10]);
            }
            b"TEXT" => {
                let changes = match all.peek() {
                    Some((n, c)) if *n == b"FSCC" => c,
                    _ => &[][..],
                };
                let mut next = changes.chunks_exact(8);
                let mut change = next.next();
                f.bits = base;
                for (k, &b) in c.iter().enumerate() {
                    while let Some(x) = change.filter(|x| u16::from_be_bytes([x[0], x[1]]) as usize <= k) {
                        f.bits = bits(x[3], x[4]);
                        change = next.next();
                    }
                    match (place, b) {
                        (0 | 1, 0x80) => ends.word(place, "{page}"),
                        (0 | 1, _) => ends.put(place, decode_byte(Charset::Cp1252, b)),
                        (2, _) => f.byte(b),
                        _ => {}
                    }
                }
                if place == 2 {
                    f.align = align;
                    if c.is_empty() {
                        f.empty += 1;
                    }
                    f.par();
                }
            }
            _ => {}
        }
    }
}

/// Wordworth and Final Writer do not say how their files are made: the
/// words are taken from the parts that are text, and nothing else.
fn words(d: &[u8], f: &mut Flow, _: &mut Ends, lost: &mut Losses) {
    lost.add(Lost::Look);
    let named = |n: &[u8]| n.starts_with(b"TEX") || n.starts_with(b"TXT") || n == b"CHRS";
    let any = chunks(d).any(|(n, c)| named(n) && like_text(c));
    for (n, c) in chunks(d) {
        if if any { named(n) } else { c.len() >= 12 } && like_text(c) {
            for b in c {
                match b {
                    b'\n' | b'\r' | 0 => f.par(),
                    _ => f.byte(*b),
                }
            }
            f.par();
        }
    }
}

fn like_text(c: &[u8]) -> bool {
    let good = c.iter().filter(|b| matches!(b, 0x20..=0x7E | 0xA0..=0xFF | b'\n' | b'\t')).count();
    let letters = c.iter().filter(|b| b.is_ascii_alphabetic() || **b == b' ').count();
    !c.is_empty() && good * 100 >= c.len() * 95 && letters * 100 >= c.len() * 60
}

// ------------------------------------------------- texts with codes in them

/// A line of `=` or `-` under a title: its level.
fn rule(l: &[u8]) -> Option<u8> {
    let l = l.strip_suffix(b"\r").unwrap_or(l);
    let n = l.iter().position(|b| *b != b' ')?;
    let c = l[n];
    (matches!(c, b'=' | b'-' | b'*') && l.len() - n >= 3 && l[n..].iter().all(|b| *b == c)).then_some(if c == b'-' {
        2
    } else {
        1
    })
}

fn codes(d: &[u8], f: &mut Flow, _: &mut Ends, lost: &mut Losses) {
    let mut lines = d.split(|b| *b == b'\n').peekable();
    let mut drawn = false;
    while let Some(l) = lines.next() {
        let l = l.strip_suffix(b"\r").unwrap_or(l);
        let before = f.n;
        let mut i = 0;
        let mut indent = true;
        while i < l.len() {
            let b = l[i];
            i += 1;
            match b {
                0x1B => {
                    let (c, a) = (l.get(i).copied().unwrap_or(0), l.get(i + 1).copied().unwrap_or(0) & 0x0F);
                    i += 1;
                    let on = |f: &mut Flow, bit: u8, on: bool| f.bits = f.bits & !bit | if on { bit } else { 0 };
                    match c {
                        b'E' | b'G' => on(f, BOLD, true),
                        b'F' | b'H' => on(f, BOLD, false),
                        b'4' => on(f, ITALIC, true),
                        b'5' => on(f, ITALIC, false),
                        b'T' => on(f, SUPER | SUB, false),
                        b'-' | b'W' | b'S' => {
                            i += 1;
                            match c {
                                b'-' => on(f, UNDER, a == 1),
                                b'W' => on(f, WIDE, a == 1),
                                _ => on(f, if a == 1 { SUB } else { SUPER }, true),
                            }
                        }
                        b'@' => f.bits = 0,
                        b'3' | b'A' | b'J' | b'C' | b'N' | b'Q' | b'l' | b'R' | b'x' | b'p' | b'k' | b't' | b's'
                        | b'U' | b'a' | b'!' | b'r' => {
                            i += 1;
                            lost.add(Lost::Codes);
                        }
                        _ => lost.add(Lost::Codes),
                    }
                }
                0x0E => f.bits |= WIDE,
                0x14 => f.bits &= !WIDE,
                0x0C => {
                    f.par();
                    f.page = true;
                }
                // The same letter twice is bold, a line under it a line.
                _ if l.get(i) == Some(&8) && i + 1 < l.len() => {
                    let (c, was) = (l[i + 1], f.bits);
                    let (c, bit) = if b == b'_' {
                        (c, UNDER)
                    } else if c == b'_' {
                        (b, UNDER)
                    } else {
                        (c, BOLD)
                    };
                    i += 2;
                    // And once more, for a darker one.
                    while l.get(i) == Some(&8) && i + 1 < l.len() {
                        i += 2;
                    }
                    f.bits |= bit;
                    f.byte(c);
                    f.bits = was;
                    indent = false;
                }
                b' ' if indent => {}
                0..=0x1F if b != b'\t' => {}
                _ => {
                    f.byte(b);
                    indent = false;
                }
            }
        }
        // Wide letters end with their line.
        if l.contains(&0x0E) {
            f.bits &= !WIDE;
        }
        let wide = f.n - before.min(f.n);
        let next = lines.peek().copied();
        if f.n == 0 || wide == 0 {
            f.par();
            continue;
        }
        if let Some(level) = next.and_then(rule).filter(|_| before == 0 && !drawn) {
            f.level = level;
            f.par();
            lines.next();
            continue;
        }
        drawn = false;
        // A full line goes on in the next one.
        let next = next.map(|l| l.strip_suffix(b"\r").unwrap_or(l)).unwrap_or(b"");
        if next.iter().all(|b| *b == b' ') {
            continue;
        }
        if wide >= 50 && !next.starts_with(b"  ") && !next.starts_with(b"- ") {
            f.space();
        } else if wide >= 50 || next.starts_with(b"- ") {
            f.par();
            // They stand right under each other.
            f.empty = 1;
        } else {
            f.put('\n');
        }
    }
}
