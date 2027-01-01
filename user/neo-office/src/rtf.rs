//! Rich Text Format (step 1667), the first add-on: what WordPad, TextEdit,
//! Word since 1987 and LibreOffice write as `.rtf`. Read into Quill's
//! Markdown and written from it, with fonts, colours, paragraphs, styles,
//! lists, tables, links, pictures, the paper, headers and footers.
//!
//! Inspired by: Rich Text Format (Microsoft, 1987), unrtf (GNU, 2001).

use crate::common::{self, less, whole, Cell, Form, Para as P, Picture, Run, Sink};
use crate::docx::style_for;
use crate::filter::{Job, Lost, PicFiles};
use crate::mdout::{Look, MdOut, Out, Para};
use crate::Error;
use neo_locale::charset::{decode_byte, Charset};
use neo_page::rich::{self, Align, Attrs, Border, Paper, Sheet, Stop, Style, Tabs, COLS, STOPS, STYLES};

// ------------------------------------------------------------ the parts

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tok<'d> {
    Open,
    Close,
    /// `\word12`: its letters and its number.
    Word(&'d str, Option<i32>),
    /// `\*`, `\~`, `\-`.
    Sign(u8),
    /// `\'e8`.
    Hex(u8),
    Text(&'d [u8]),
    /// `\bin`: bytes as they are.
    Bytes(&'d [u8]),
}

struct Toks<'d> {
    d: &'d [u8],
    at: usize,
}

impl<'d> Iterator for Toks<'d> {
    type Item = Tok<'d>;
    fn next(&mut self) -> Option<Tok<'d>> {
        let d = self.d;
        loop {
            let c = *d.get(self.at)?;
            self.at += 1;
            match c {
                b'{' => return Some(Tok::Open),
                b'}' => return Some(Tok::Close),
                b'\r' | b'\n' | 0 => continue,
                b'\\' => {}
                _ => {
                    let a = self.at - 1;
                    while self.at < d.len() && !matches!(d[self.at], b'{' | b'}' | b'\\' | b'\r' | b'\n' | 0) {
                        self.at += 1;
                    }
                    return Some(Tok::Text(&d[a..self.at]));
                }
            }
            let c = *d.get(self.at)?;
            if !c.is_ascii_alphabetic() {
                self.at += 1;
                if c == b'\'' {
                    let h = d.get(self.at..self.at + 2)?;
                    self.at += 2;
                    return Some(Tok::Hex(nibble(h[0])? << 4 | nibble(h[1])?));
                }
                // A line end after the stroke is a paragraph's end.
                return Some(if matches!(c, b'\r' | b'\n') { Tok::Word("par", None) } else { Tok::Sign(c) });
            }
            let a = self.at;
            while d.get(self.at).is_some_and(u8::is_ascii_alphabetic) {
                self.at += 1;
            }
            let word = core::str::from_utf8(&d[a..self.at]).unwrap_or("");
            let a = self.at;
            if d.get(a) == Some(&b'-') && d.get(a + 1).is_some_and(u8::is_ascii_digit) {
                self.at += 1;
            }
            while d.get(self.at).is_some_and(u8::is_ascii_digit) {
                self.at += 1;
            }
            let n = core::str::from_utf8(&d[a..self.at]).ok().and_then(|t| t.parse::<i64>().ok());
            let n = n.map(|n| n.clamp(i32::MIN as i64, i32::MAX as i64) as i32);
            if d.get(self.at) == Some(&b' ') {
                self.at += 1;
            }
            if word == "bin" {
                let n = n.unwrap_or(0).max(0) as usize;
                let b = &d[self.at..self.at.saturating_add(n).min(d.len())];
                self.at += b.len();
                return Some(Tok::Bytes(b));
            }
            return Some(Tok::Word(word, n));
        }
    }
}

fn nibble(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|d| d as u8)
}

fn page(n: i32) -> Option<Charset> {
    Some(match n {
        1250 => Charset::Cp1250,
        1251 => Charset::Cp1251,
        852 => Charset::Cp852,
        855 => Charset::Cp855,
        10029 => Charset::MacCe,
        10007 => Charset::MacCyr,
        28592 => Charset::Iso8859_2,
        28595 => Charset::Iso8859_5,
        1252 | 0 => Charset::Cp1252,
        _ => return None,
    })
}

const FONTS: usize = 96;
const COLORS: usize = 128;
const SHEET: usize = 96;
const LISTS: usize = 48;

/// The letters' look, as it stands.
#[derive(Clone, Copy, Debug)]
struct Ch {
    bold: bool,
    italic: bool,
    under: bool,
    strike: bool,
    hidden: bool,
    raise: i8,
    font: i32,
    size: u16,
    color: u8,
    mark: u8,
}

/// The paragraph's.
#[derive(Clone, Copy, Debug, Default)]
struct Pa {
    align: u8,
    left: i32,
    first: i32,
    right: i32,
    before: i32,
    after: i32,
    line: i32,
    mult: bool,
    style: i32,
    list: i32,
    level: u8,
    /// Word 6 lists: 1 bullets, 2 numbers.
    old: u8,
    cell: bool,
    page: bool,
    outline: Option<u8>,
    tabs: Tabs,
    stop: Stop,
}

#[derive(Clone, Copy)]
struct Entry<'d> {
    no: i32,
    kind: u8,
    a: Attrs<'d>,
}

/// What stands before the text.
struct Tables<'d> {
    fonts: [(i32, &'d str, Option<Charset>); FONTS],
    nfonts: usize,
    colors: [u32; COLORS],
    ncolors: usize,
    sheet: [Entry<'d>; SHEET],
    nsheet: usize,
    /// A list's number and, bit by bit, its numbered levels.
    lists: [(i32, u16); LISTS],
    nlists: usize,
    overs: [(i32, i32); LISTS],
    novers: usize,
    paper: Paper<'d>,
    set: Charset,
    first_font: i32,
    /// The font and size the text begins in.
    begins: Option<(i32, u16)>,
    /// How many paragraphs each style has: the plain one is what most are.
    used: [u16; SHEET],
}

impl<'d> Tables<'d> {
    fn font(&self, no: i32) -> Option<&(i32, &'d str, Option<Charset>)> {
        self.fonts[..self.nfonts].iter().find(|f| f.0 == no)
    }
    fn set_of(&self, no: i32) -> Charset {
        self.font(no).and_then(|f| f.2).unwrap_or(self.set)
    }
    fn plain(&self) -> Ch {
        Ch {
            bold: false,
            italic: false,
            under: false,
            strike: false,
            hidden: false,
            raise: 0,
            font: self.first_font,
            size: 24,
            color: 0,
            mark: 0,
        }
    }
    fn color(&self, k: u8) -> Option<u32> {
        (k > 0).then(|| self.colors[..self.ncolors].get(k as usize).copied()).flatten()
    }
    fn numbered(&self, list: i32, level: u8) -> bool {
        let id = self.overs[..self.novers].iter().find(|o| o.1 == list).map_or(list, |o| o.0);
        self.lists[..self.nlists].iter().find(|l| l.0 == id).is_some_and(|l| l.1 >> level.min(8) & 1 == 1)
    }
    fn kind(&self, style: i32) -> Option<&Entry<'d>> {
        self.sheet[..self.nsheet].iter().find(|s| s.no == style)
    }
    /// What the letters say.
    fn letters(&self, c: &Ch) -> Attrs<'d> {
        Attrs {
            font: self.font(c.font).map(|f| f.1).filter(|f| !f.is_empty()),
            size: Some(c.size),
            color: Some(self.color(c.color).unwrap_or(0)),
            mark: self.color(c.mark),
            bold: Some(c.bold),
            italic: Some(c.italic),
            under: c.under.then_some(true),
            raise: (c.raise != 0).then_some(c.raise),
            ..Attrs::default()
        }
    }
}

fn short(v: i32) -> i16 {
    v.clamp(-30000, 30000) as i16
}

impl Pa {
    fn attrs(&self) -> Attrs<'static> {
        let line = match (self.mult, self.line) {
            (true, l @ 1..) => (l * 100 / 240).clamp(50, 500) as u16,
            _ => 100,
        };
        Attrs {
            align: Some([Align::Left, Align::Center, Align::Right, Align::Justify][self.align as usize & 3]),
            line: Some(line),
            before: Some(short(self.before)),
            after: Some(short(self.after)),
            first: Some(short(self.first)),
            left: Some(short(self.left)),
            right: Some(short(self.right)),
            tabs: (self.tabs.n > 0).then_some(self.tabs),
            ..Attrs::default()
        }
    }

    fn word(&mut self, w: &str, n: Option<i32>) -> bool {
        let v = n.unwrap_or(0);
        match w {
            "pard" => *self = Pa::default(),
            "ql" => self.align = 0,
            "qc" => self.align = 1,
            "qr" => self.align = 2,
            "qj" => self.align = 3,
            "li" | "lin" => self.left = v,
            "ri" | "rin" => self.right = v,
            "fi" => self.first = v,
            "sb" => self.before = v,
            "sa" => self.after = v,
            "sl" => self.line = v,
            "slmult" => self.mult = v == 1,
            "s" => self.style = v,
            "ls" => self.list = v,
            "ilvl" => self.level = v.clamp(0, 8) as u8,
            "intbl" => self.cell = true,
            "pagebb" => self.page = v != 0 || n.is_none(),
            "outlinelevel" => self.outline = Some(v.clamp(0, 9) as u8),
            "tqc" => self.stop = Stop::Center,
            "tqr" | "tqdec" => self.stop = Stop::Right,
            "tx" => {
                let stop = core::mem::take(&mut self.stop);
                if (self.tabs.n as usize) < STOPS {
                    self.tabs.toggle(short(v), stop);
                }
            }
            _ => return false,
        }
        true
    }
}

impl Ch {
    fn word(&mut self, w: &str, n: Option<i32>, plain: Ch) -> bool {
        let on = n != Some(0);
        let v = n.unwrap_or(0);
        match w {
            "plain" => *self = plain,
            "b" => self.bold = on,
            "i" => self.italic = on,
            "ul" | "uld" | "uldb" | "ulw" | "ulwave" | "ulth" | "uldash" => self.under = on,
            "ulnone" => self.under = false,
            "strike" | "striked" => self.strike = on,
            "v" => self.hidden = on,
            "super" => self.raise = on as i8,
            "sub" => self.raise = -(on as i8),
            "nosupersub" => self.raise = 0,
            "up" => self.raise = (v > 0) as i8,
            "dn" => self.raise = -((v > 0) as i8),
            "f" => self.font = v,
            "fs" => self.size = v.clamp(2, 1600) as u16,
            "cf" => self.color = v.clamp(0, 255) as u8,
            "highlight" | "chcbpat" | "cb" => self.mark = v.clamp(0, 255) as u8,
            _ => return false,
        }
        true
    }
}

/// A style's kind by its name, as `docx` has them.
fn kind_of(name: &str) -> u8 {
    let n = name.trim();
    let is = |t: &str| n.eq_ignore_ascii_case(t);
    if n.len() == 9 && n.is_char_boundary(8) && n[..8].eq_ignore_ascii_case("heading ") {
        return match n.as_bytes()[8] {
            c @ b'1'..=b'6' => c - b'0',
            _ => 6,
        };
    }
    if is("Title") {
        8
    } else if is("Quote") || is("Intense Quote") || is("Quotations") || is("Block Text") {
        7
    } else if is("caption") {
        9
    } else if is("Source Code") || is("HTML Preformatted") || is("Preformatted Text") || is("Plain Text") {
        10
    } else if is("Quill Note") {
        11
    } else if is("Body Text") || is("Text Body") {
        12
    } else {
        0
    }
}

/// The special letters that words stand for.
fn sign(w: &str) -> Option<char> {
    Some(match w {
        "emdash" => '—',
        "endash" => '–',
        "lquote" => '‘',
        "rquote" => '’',
        "ldblquote" => '“',
        "rdblquote" => '”',
        "bullet" => '•',
        "emspace" | "enspace" | "qmspace" => ' ',
        _ => return None,
    })
}

/// Groups that stand beside the text, never in it.
fn aside(w: &str) -> bool {
    matches!(
        w,
        "fonttbl"
            | "colortbl"
            | "stylesheet"
            | "info"
            | "listtext"
            | "pntext"
            | "nonshppict"
            | "header"
            | "headerl"
            | "headerr"
            | "headerf"
            | "footer"
            | "footerl"
            | "footerr"
            | "footerf"
            | "tc"
            | "xe"
            | "rxe"
            | "bkmkstart"
            | "bkmkend"
            | "template"
            | "filetbl"
            | "revtbl"
            | "pntxta"
            | "pntxtb"
            | "pnseclvl"
            | "ftnsep"
            | "ftnsepc"
            | "ftncn"
            | "aftnsep"
            | "aftnsepc"
            | "aftncn"
            | "themedata"
            | "datastore"
            | "latentstyles"
    )
}

fn tables<'d>(d: &'d [u8], hb: &'d mut [u8], fb: &'d mut [u8]) -> Tables<'d> {
    let mut t = Tables {
        fonts: [(0, "", None); FONTS],
        nfonts: 0,
        colors: [0; COLORS],
        ncolors: 0,
        sheet: [Entry { no: 0, kind: 0, a: Attrs::default() }; SHEET],
        nsheet: 0,
        lists: [(0, 0); LISTS],
        nlists: 0,
        overs: [(0, 0); LISTS],
        novers: 0,
        // Word's own paper when nothing is said.
        paper: Paper { w: 12240, h: 15840, top: 1440, right: 1800, bottom: 1440, left: 1800, ..Paper::default() },
        set: Charset::Cp1252,
        first_font: 0,
        begins: None,
        used: [0; SHEET],
    };
    #[derive(Clone, Copy, PartialEq)]
    enum In {
        Text,
        Fonts,
        Colors,
        Styles,
        Lists,
        Overs,
        Header,
        Footer,
        Skip,
    }
    let mut inside = In::Text;
    // The group it began in, and how deep we are.
    let (mut from, mut deep) = (0u32, 0u32);
    let mut first = false;
    let mut rgb = [0u8; 3];
    let (mut ch, mut pa) = (t.plain(), Pa::default());
    let (mut ch_was, mut depth_was) = (ch, 0u32);
    let (mut name, mut name_n, mut no) = ([0u8; 48], 0usize, 0i32);
    let (mut levels, mut level, mut list) = (0u16, 0u32, 0i32);
    let (mut ho, mut fo) = (Out::new(hb), Out::new(fb));
    let mut field_skip = 0u32;
    let mut text_seen = false;
    let mut landscape = false;
    for k in (Toks { d, at: 0 }) {
        match k {
            Tok::Open => {
                deep += 1;
                first = true;
                if inside == In::Styles && deep == from + 1 {
                    (ch, pa, name_n, no) = (t.plain(), Pa::default(), 0, 0);
                }
                if inside == In::Lists && deep == from + 1 {
                    (levels, level, list) = (0, 0, 0);
                }
                continue;
            }
            Tok::Close => {
                if inside == In::Styles && deep == from + 1 && t.nsheet < SHEET {
                    let n = core::str::from_utf8(&name[..name_n]).unwrap_or("").trim_end_matches(';');
                    let a = t.letters(&ch).over(&pa.attrs());
                    t.sheet[t.nsheet] = Entry { no, kind: kind_of(n.split(',').next().unwrap_or("")), a };
                    t.nsheet += 1;
                }
                if inside == In::Lists && deep == from + 1 && t.nlists < LISTS {
                    t.lists[t.nlists] = (list, levels);
                    t.nlists += 1;
                }
                if field_skip == deep {
                    field_skip = 0;
                }
                if depth_was == deep {
                    (ch, depth_was) = (ch_was, 0);
                }
                deep = deep.saturating_sub(1);
                if inside != In::Text && deep < from {
                    inside = In::Text;
                }
                first = false;
                continue;
            }
            Tok::Sign(b'*') => continue,
            _ => {}
        }
        let head = core::mem::take(&mut first);
        if let (In::Text, true, Tok::Word(w, _)) = (inside, head, k) {
            inside = match w {
                "fonttbl" => In::Fonts,
                "colortbl" => In::Colors,
                "stylesheet" => In::Styles,
                "listtable" => In::Lists,
                "listoverridetable" => In::Overs,
                "header" | "headerr" if ho.n == 0 => In::Header,
                "footer" | "footerr" if fo.n == 0 => In::Footer,
                "pict" | "object" | "footnote" | "annotation" | "shp" | "fldinst" | "generator" => In::Skip,
                w if aside(w) => In::Skip,
                _ => In::Text,
            };
            if inside != In::Text {
                from = deep;
                continue;
            }
        }
        match inside {
            In::Skip => {}
            In::Fonts => match k {
                Tok::Word("f", Some(n)) if t.nfonts < FONTS => {
                    t.fonts[t.nfonts] = (n, "", None);
                    t.nfonts += 1;
                }
                Tok::Word("fcharset", Some(n)) if t.nfonts > 0 => {
                    t.fonts[t.nfonts - 1].2 = match n {
                        238 => Some(Charset::Cp1250),
                        204 => Some(Charset::Cp1251),
                        77 => None,
                        _ => None,
                    }
                }
                Tok::Word("cpg", Some(n)) if t.nfonts > 0 => t.fonts[t.nfonts - 1].2 = page(n),
                Tok::Text(x) if t.nfonts > 0 && t.fonts[t.nfonts - 1].1.is_empty() => {
                    let x = x.split(|c| *c == b';').next().unwrap_or(x);
                    let name = core::str::from_utf8(x).unwrap_or("").trim();
                    // `Arial CE` is Arial.
                    let name = name.strip_suffix(" CE").or_else(|| name.strip_suffix(" Cyr")).unwrap_or(name);
                    t.fonts[t.nfonts - 1].1 = common::font_name(name).unwrap_or("");
                }
                _ => {}
            },
            In::Colors => match k {
                Tok::Word("red", Some(n)) => rgb[0] = n as u8,
                Tok::Word("green", Some(n)) => rgb[1] = n as u8,
                Tok::Word("blue", Some(n)) => rgb[2] = n as u8,
                Tok::Text(x) => {
                    for _ in x.iter().filter(|c| **c == b';') {
                        if t.ncolors < COLORS {
                            t.colors[t.ncolors] = (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32;
                            t.ncolors += 1;
                        }
                        rgb = [0; 3];
                    }
                }
                _ => {}
            },
            In::Styles => match k {
                Tok::Word("s", Some(n)) => no = n,
                Tok::Word("cs" | "ts", Some(n)) => no = -1 - n,
                Tok::Word(w, n) => {
                    let _ = pa.word(w, n) || ch.word(w, n, t.plain());
                }
                Tok::Text(x) if deep == from + 1 => {
                    for c in x.iter().filter(|c| c.is_ascii()) {
                        if name_n < name.len() {
                            name[name_n] = *c;
                            name_n += 1;
                        }
                    }
                }
                _ => {}
            },
            In::Lists => match k {
                Tok::Word("levelnfc" | "levelnfcn", Some(n)) => {
                    let l = level.saturating_sub(1).min(8);
                    levels = levels & !(1 << l) | ((n != 23 && n != 255) as u16) << l;
                }
                Tok::Word("listlevel", _) => level += 1,
                Tok::Word("listid", Some(n)) => list = n,
                _ => {}
            },
            In::Overs => match k {
                Tok::Word("listid", Some(n)) => list = n,
                Tok::Word("ls", Some(n)) if t.novers < LISTS => {
                    t.overs[t.novers] = (list, n);
                    t.novers += 1;
                }
                _ => {}
            },
            In::Header | In::Footer => {
                let set = t.set_of(ch.font);
                let o = if inside == In::Header { &mut ho } else { &mut fo };
                let mut put = |c: char| {
                    if !matches!(c, '\n' | '{' | '}') {
                        o.s(c.encode_utf8(&mut [0; 4]));
                    }
                };
                match k {
                    Tok::Word("fldinst", _) => field_skip = deep,
                    Tok::Word("fldrslt", _) => field_skip = deep,
                    Tok::Text(x) if field_skip > 0 => {
                        let x = core::str::from_utf8(x).unwrap_or("").trim();
                        if x.starts_with("PAGE") {
                            o.s("{page}");
                        } else if x.starts_with("NUMPAGES") {
                            o.s("{pages}");
                        }
                    }
                    _ if field_skip > 0 => {}
                    Tok::Word("chpgn", _) => o.s("{page}"),
                    Tok::Word("tab", _) => o.s(" | "),
                    Tok::Word("f", Some(n)) => ch.font = n,
                    Tok::Word("u", Some(n)) => {
                        put(char::from_u32((n & 0xFFFF) as u32).unwrap_or('?'));
                        // The letter for old programs comes next.
                        ch_was = ch;
                        depth_was = 0;
                        ch.hidden = true;
                    }
                    Tok::Word(w, _) => {
                        if let Some(c) = sign(w) {
                            put(c);
                        }
                    }
                    Tok::Hex(b) => {
                        if !core::mem::take(&mut ch.hidden) {
                            put(decode_byte(set, b));
                        }
                    }
                    Tok::Text(x) => {
                        let skip = core::mem::take(&mut ch.hidden) as usize;
                        x.iter().skip(skip).for_each(|b| put(decode_byte(set, *b)));
                    }
                    _ => {}
                }
            }
            In::Text => match k {
                Tok::Word("ansicpg", Some(n)) => t.set = page(n).unwrap_or(t.set),
                Tok::Word("mac", _) => t.set = Charset::MacCe,
                Tok::Word("pc" | "pca", _) => t.set = Charset::Cp852,
                Tok::Word("deff", Some(n)) => {
                    t.first_font = n;
                    ch.font = n;
                }
                Tok::Word("paperw", Some(n)) => t.paper.w = n.clamp(2000, 40000),
                Tok::Word("paperh", Some(n)) => t.paper.h = n.clamp(2000, 40000),
                Tok::Word("margl" | "marglsxn", Some(n)) => t.paper.left = n.clamp(0, 9000),
                Tok::Word("margr" | "margrsxn", Some(n)) => t.paper.right = n.clamp(0, 9000),
                Tok::Word("margt" | "margtsxn", Some(n)) => t.paper.top = n.abs().min(9000),
                Tok::Word("margb" | "margbsxn", Some(n)) => t.paper.bottom = n.abs().min(9000),
                Tok::Word("landscape" | "lndscpsxn", _) => landscape = true,
                Tok::Word("titlepg", _) => t.paper.first = true,
                Tok::Word("par", _) if !pa.cell && pa.list == 0 => {
                    if let Some(k) = t.sheet[..t.nsheet].iter().position(|s| s.no == pa.style) {
                        t.used[k] = t.used[k].saturating_add(1);
                    }
                }
                Tok::Word(w, n) => {
                    let _ = pa.word(w, n) || ch.word(w, n, t.plain());
                }
                Tok::Text(x) if !text_seen && !x.iter().all(|c| *c == b' ') => {
                    text_seen = true;
                    t.begins = Some((ch.font, ch.size));
                }
                _ => {}
            },
        }
    }
    if landscape && t.paper.w < t.paper.h {
        (t.paper.w, t.paper.h) = (t.paper.h, t.paper.w);
    }
    let tidy = |o: Out<'d>| -> &'d str {
        let n = o.n;
        let b: &'d [u8] = o.b;
        let s = core::str::from_utf8(&b[..n]).unwrap_or("").trim();
        let s = s.strip_prefix('|').map_or(s, |r| if r.contains('|') { s } else { r.trim() });
        if s.chars().all(|c| c == '|' || c == ' ') {
            ""
        } else {
            s
        }
    };
    (t.paper.header, t.paper.footer) = (tidy(ho), tidy(fo));
    t
}

// ------------------------------------------------------------ reading

#[derive(Clone, Copy, PartialEq, Debug)]
enum Dest {
    Text,
    Skip,
    Field,
    Pict,
    /// The name of a picture's property, and what it is.
    PropName,
    PropValue,
    /// Word 6's list settings.
    Pn,
}

#[derive(Clone, Copy)]
struct Group {
    ch: Ch,
    dest: Dest,
    uc: u8,
    link: bool,
}

const DEEP: usize = 64;

/// A cell as its row says it.
#[derive(Clone, Copy, Default)]
struct Col {
    x: i32,
    left: bool,
    up: bool,
}

struct Body<'d, 'a, 'j> {
    t: &'j Tables<'d>,
    sheet: [Option<Attrs<'d>>; 8],
    own: Sheet<'d>,
    m: MdOut<'a, 'd>,
    ch: Ch,
    pa: Pa,
    /// The paragraph, the cell or the line of it has begun.
    begun: bool,
    base: Attrs<'d>,
    code: bool,
    buf: [u8; 256],
    n: usize,
    counters: [u32; 9],
    counter: i32,
    /// The rows: what the next cells are, which one this is.
    cols: [Col; 16],
    ncols: usize,
    next: Col,
    bordered: bool,
    at: usize,
    table: bool,
    in_link: bool,
    /// The last picture had words, so a caption under it is dropped.
    words: bool,
    drop: bool,
    /// The right ends of the first row's cells.
    grid: [i32; 16],
    light: bool,
}

impl<'d> Body<'d, '_, '_> {
    fn look(&self) -> Look<'d> {
        let a = self.t.letters(&self.ch);
        let code = self.code || a.font.is_some_and(common::mono);
        let mut a = a;
        if code {
            a.font = None;
        }
        let b = &self.base;
        let b = Attrs { bold: b.bold.or(Some(false)), italic: b.italic.or(Some(false)), ..*b };
        let mut r = less(a, &b).of_letters();
        let head = self.pa.cell && self.m.rows == 0;
        let bold = a.bold == Some(true) && b.bold != Some(true) && !head;
        let italic = a.italic == Some(true) && b.italic != Some(true);
        r.bold = r.bold.filter(|b| !*b && !head);
        r.italic = r.italic.filter(|b| !*b);
        if self.in_link {
            (r.under, r.color) = (None, None);
        }
        Look { bold, italic, strike: self.ch.strike, code, rich: r }
    }

    fn flush(&mut self) {
        if self.n == 0 {
            return;
        }
        self.begin();
        let l = self.look();
        let (b, n) = (self.buf, core::mem::take(&mut self.n));
        if self.drop {
            return;
        }
        self.m.text(core::str::from_utf8(&b[..n]).unwrap_or(""), l);
    }

    fn put(&mut self, c: char) {
        if self.ch.hidden || (c < ' ' && c != '\t') {
            return;
        }
        if self.n + 4 > self.buf.len() {
            self.flush();
        }
        self.n += c.encode_utf8(&mut self.buf[self.n..]).len();
    }

    /// A style as the document has it, or as Quill does.
    fn style(&self, st: Style) -> Attrs<'d> {
        let k = STYLES.iter().position(|s| *s == st).unwrap_or(0);
        self.sheet[k].unwrap_or_else(|| whole(&self.own, st))
    }

    fn begin(&mut self) {
        if self.begun {
            return;
        }
        self.begun = true;
        if self.pa.cell {
            self.table = true;
            self.m.start(Para::Cell);
            if self.m.rows == 0 && self.m.column() == 0 {
                self.m.attrs = self.grid();
            }
            self.base = self.style(Style::Normal);
            self.code = false;
            return;
        }
        if core::mem::take(&mut self.table) {
            self.m.table_end();
        }
        let e = self.t.kind(self.pa.style).copied();
        let mut kind = e.map_or(0, |e| e.kind);
        if let (0, Some(l @ 0..=5)) = (kind, self.pa.outline) {
            kind = l + 1;
        }
        if kind == 9 {
            // The picture above has these words already.
            self.drop = core::mem::take(&mut self.words);
            if self.drop {
                return;
            }
            kind = 0;
        }
        self.words = false;
        let st = style_for(kind);
        self.base = self.style(st);
        self.code = kind == 10;
        let item = (self.pa.list > 0 || self.pa.old > 0) && !matches!(kind, 1..=8);
        let para = if item {
            let l = self.pa.level as usize;
            let number = if self.pa.list > 0 { self.t.numbered(self.pa.list, self.pa.level) } else { self.pa.old == 2 };
            let list = if self.pa.list > 0 { self.pa.list } else { -1 - self.pa.old as i32 };
            if self.counter != list {
                (self.counters, self.counter) = ([0; 9], list);
            }
            self.counters[l] += 1;
            self.counters[l + 1..].fill(0);
            Para::Item { numbered: number, level: l as u8, no: self.counters[l] }
        } else {
            match kind {
                1..=6 => Para::Heading(kind),
                7 => Para::Quote,
                10 => Para::Code,
                _ => Para::Plain,
            }
        };
        self.m.start(para);
        let mut a = less(self.pa.attrs(), &self.base);
        a.page = self.pa.page;
        a.style = match kind {
            8 => Some(Style::Title),
            11 => Some(Style::Note),
            _ => None,
        };
        if item {
            (a.first, a.left, a.tabs, a.before, a.after) = (None, None, None, None, None);
        }
        self.m.attrs = if para == Para::Code { Attrs::default() } else { a };
    }

    /// The table's columns, when they are not all of one width.
    fn grid(&self) -> Attrs<'d> {
        let mut a = Attrs::default();
        let (mut lo, mut hi, mut was) = (i32::MAX, 0, 0);
        for (k, c) in self.cols[..self.ncols.min(COLS)].iter().enumerate() {
            let w = (c.x - was).clamp(100, 30000);
            was = c.x;
            (lo, hi) = (lo.min(w), hi.max(w));
            a.cols[k] = w as i16;
            a.ncols = k as u8 + 1;
        }
        if hi - lo < 40 && (was - self.t.paper.wide()).abs() < 400 || a.ncols == 0 {
            (a.cols, a.ncols) = ([0; COLS], 0);
        }
        if !self.bordered {
            a.border = Some(Border::None);
        } else if self.light {
            a.border = Some(Border::Light);
        }
        a
    }

    fn par(&mut self) {
        self.flush();
        if self.pa.cell {
            // Paragraphs in one cell: a space between them.
            self.m.text(" ", Look::default());
            return;
        }
        self.begin();
        if !core::mem::take(&mut self.drop) {
            self.m.end();
        }
        self.begun = false;
        // A page break belongs to one paragraph.
        self.pa.page = false;
    }

    fn cell(&mut self) {
        self.pa.cell = true;
        let c = self.cols.get(self.at).copied().unwrap_or_default();
        if c.left {
            // Part of the one at its left.
            (self.n, self.begun) = (0, false);
            self.m.cell_wide(1);
            self.at += 1;
            return;
        }
        self.begin();
        self.flush();
        let k = self.m.column();
        if self.m.rows == 0 && k < COLS {
            self.m.align[k] = match self.pa.align {
                1 => 1,
                2 => 2,
                _ => 0,
            };
        }
        if c.up {
            self.m.up();
        }
        self.m.cell_end();
        if self.m.rows == 0 {
            self.grid.iter_mut().skip(self.at).for_each(|g| *g = if c.x > 0 { c.x } else { i32::MAX });
        } else if self.at < self.ncols {
            // As many of the first row's columns as it covers.
            let from = if self.at > 0 { self.cols[self.at - 1].x } else { i32::MIN };
            let over = self.grid.iter().enumerate().filter(|(k, g)| {
                (*k == 0 || self.grid[k - 1] != **g) && **g > from.saturating_add(30) && **g < c.x - 30
            });
            self.m.cell_wide(over.count());
        }
        self.begun = false;
        self.at += 1;
    }

    fn row(&mut self) {
        (self.n, self.begun) = (0, false);
        self.m.row_end();
        self.at = 0;
    }
}

/// Reads an RTF; the text's length.
pub fn read(j: &mut Job) -> Result<usize, Error> {
    let d = j.data;
    let start = d.iter().position(|c| !c.is_ascii_whitespace()).unwrap_or(0);
    if !d[start..].starts_with(b"{\\rtf") {
        return Err(Error::NotMine);
    }
    j.was = "RTF";
    let (hb, rest) = j.room.split_at_mut(512);
    let t = tables(d, hb, &mut rest[..512]);
    let own = common::sheet("");
    let mut sheet: [Option<Attrs>; 8] = [None; 8];
    // The plain text is what most of it is: *Normal*, or *Body Text*.
    let plain = (0..t.nsheet).filter(|k| t.sheet[*k].no >= 0 && matches!(t.sheet[*k].kind, 0 | 12));
    let plain = plain.max_by_key(|k| (t.used[*k], t.sheet[*k].no == 0)).map_or(0, |k| t.sheet[k].no);
    for e in &t.sheet[..t.nsheet] {
        let normal = e.no == plain;
        if (normal || matches!(e.kind, 1..=3 | 7 | 8 | 10 | 11)) && e.no >= 0 {
            let st = style_for(if normal { 0 } else { e.kind });
            let slot = &mut sheet[STYLES.iter().position(|s| *s == st).unwrap_or(0)];
            if slot.is_none() {
                let mut a = e.a;
                if a.font.is_none() || a.font.is_some_and(common::mono) || st == Style::Code {
                    a.font = whole(&own, st).font;
                }
                *slot = Some(a);
            }
        }
    }
    if let (0, Some((font, size))) = (t.nsheet, t.begins) {
        // No styles at all (WordPad): plain is what the text begins in.
        let a = t.letters(&Ch { font, size, ..t.plain() }).over(&Pa::default().attrs());
        sheet[0] = Some(Attrs { font: a.font.filter(|f| !common::mono(f)).or(whole(&own, Style::Normal).font), ..a });
    }
    let mut m = MdOut::new(j.out);
    common::front(&mut m.o, &t.paper, Some(&sheet));
    let mut b = Body {
        t: &t,
        sheet,
        own,
        m,
        ch: t.plain(),
        pa: Pa::default(),
        begun: false,
        base: Attrs::default(),
        code: false,
        buf: [0; 256],
        n: 0,
        counters: [0; 9],
        counter: 0,
        cols: [Col::default(); 16],
        ncols: 0,
        next: Col::default(),
        bordered: false,
        at: 0,
        table: false,
        in_link: false,
        words: false,
        drop: false,
        grid: [0; 16],
        light: false,
    };
    let mut groups = [Group { ch: b.ch, dest: Dest::Text, uc: 1, link: false }; DEEP];
    let (mut deep, mut over) = (0usize, 0u32);
    let (mut dest, mut uc, mut link) = (Dest::Text, 1u8, false);
    let (mut first, mut star) = (false, false);
    // Letters for programs without Unicode, still to pass over.
    let mut pass = 0u8;
    let mut pair = 0u32;
    let (mut field, mut field_n) = ([0u8; 400], 0usize);
    let mut target = [0u8; 400];
    let mut target_n = 0usize;
    // A picture: its kind, size on paper, where it is kept.
    let (mut pic, mut goal, mut pic_at) = (0u8, (0i32, 0i32), None::<(usize, [u8; 16], usize)>);
    let (mut scale, mut half, mut fits) = (100i32, None::<u8>, true);
    let mut pics = 0usize;
    let (mut alt, mut alt_n, mut alt_on) = ([0u8; 200], 0usize, false);
    let mut cols = 1i32;
    // A shape: how deep it began, its width, whether a picture was in it.
    let mut shape: Option<(usize, i32, bool)> = None;
    for k in (Toks { d, at: 0 }) {
        match k {
            Tok::Open => {
                pass = 0;
                if deep < DEEP && over == 0 {
                    b.flush();
                    groups[deep] = Group { ch: b.ch, dest, uc, link };
                    deep += 1;
                    (link, first, star) = (false, true, false);
                } else {
                    over += 1;
                }
                continue;
            }
            Tok::Close => {
                pass = 0;
                if over > 0 {
                    over -= 1;
                    continue;
                }
                b.flush();
                if deep == 0 {
                    break;
                }
                if let Some((_, _, pic)) = shape.filter(|s| s.0 == deep) {
                    shape = None;
                    if !pic {
                        j.losses.add(Lost::Frames);
                    }
                }
                deep -= 1;
                let g = groups[deep];
                if dest == Dest::Pict && g.dest != Dest::Pict {
                    match pic_at.take() {
                        Some((at, name, n)) => {
                            j.pics.end(at, fits);
                            if fits {
                                let mut w = Attrs::default();
                                if let Some((_, wide, done)) = shape.as_mut() {
                                    *done = true;
                                    w.width = (*wide > 100).then_some(short(*wide));
                                } else if goal.0 > 0 {
                                    w.width = Some(short(goal.0 * scale.clamp(1, 1000) / 100));
                                }
                                b.begin();
                                w.align = b.m.attrs.align.filter(|a| *a != Align::Center);
                                let words = core::str::from_utf8(&alt[..alt_n]).unwrap_or("");
                                b.words = !words.is_empty();
                                b.m.picture(j.dir, core::str::from_utf8(&name[..n]).unwrap_or(""), words, &w);
                            } else {
                                j.losses.add(Lost::Pictures);
                            }
                        }
                        None => j.losses.add(Lost::Pictures),
                    }
                }
                if dest == Dest::Field && g.dest != Dest::Field {
                    let inst = core::str::from_utf8(&field[..field_n]).unwrap_or("").trim();
                    target_n = 0;
                    if let Some(r) = inst.strip_prefix("HYPERLINK") {
                        let r = r.trim();
                        // `\l` is a place in this document.
                        let u = r.split('"').nth(1).unwrap_or_else(|| r.split(' ').next().unwrap_or(""));
                        if !r.starts_with("\\l") {
                            target[..u.len()].copy_from_slice(u.as_bytes());
                            target_n = u.len();
                        }
                    }
                }
                if link {
                    b.in_link = false;
                    b.m.link_end(core::str::from_utf8(&target[..target_n]).unwrap_or(""));
                    target_n = 0;
                }
                (b.ch, dest, uc, link) = (g.ch, g.dest, g.uc, g.link);
                first = false;
                continue;
            }
            _ => {}
        }
        if over > 0 {
            continue;
        }
        let head = core::mem::take(&mut first);
        if k == Tok::Sign(b'*') {
            (star, first) = (true, true);
            continue;
        }
        if let (true, Tok::Word(w, _)) = (head, k) {
            let was = dest;
            match w {
                // A picture that stands beside the text is in a shape.
                "pict" if was == Dest::Skip && shape.is_some_and(|s| !s.2) => {
                    (dest, pic, goal, scale, half, fits) = (Dest::Pict, 0, (0, 0), 100, None, true);
                    alt_n = 0;
                }
                _ if was == Dest::Skip => {}
                "fldinst" => (dest, field_n) = (Dest::Field, 0),
                "fldrslt" if target_n > 0 && !b.in_link => {
                    b.begin();
                    b.m.link_start();
                    (b.in_link, link) = (true, true);
                }
                "pict" => {
                    (dest, pic, goal, scale, half, fits) = (Dest::Pict, 0, (0, 0), 100, None, true);
                    alt_n = 0;
                }
                "shppict" | "fldrslt" | "result" | "picprop" | "shpinst" => {
                    if w == "shpinst" {
                        dest = Dest::Skip;
                    }
                }
                "sp" => {}
                "sn" => dest = Dest::PropName,
                "sv" => dest = Dest::PropValue,
                "pn" => dest = Dest::Pn,
                "footnote" => {
                    j.losses.add(Lost::Notes);
                    dest = Dest::Skip;
                }
                "annotation" => {
                    j.losses.add(Lost::Comments);
                    dest = Dest::Skip;
                }
                "shp" => {
                    shape = Some((deep, 0, false));
                    dest = Dest::Skip;
                }
                "do" => {
                    j.losses.add(Lost::Frames);
                    dest = Dest::Skip;
                }
                "object" => j.losses.add(Lost::Objects),
                "nonesttables" => dest = Dest::Skip,
                "nesttableprops" => dest = Dest::Skip,
                w if star || aside(w) => dest = Dest::Skip,
                _ => {}
            }
        }
        star = false;
        match dest {
            Dest::Skip => {
                if let (Some(s), Tok::Word(w @ ("shpleft" | "shpright"), Some(n))) = (shape.as_mut(), k) {
                    s.1 += if w == "shpleft" { -n } else { n };
                }
                continue;
            }
            Dest::Field => {
                let mut add = |x: &[u8]| {
                    for c in x {
                        if field_n < field.len() && c.is_ascii() {
                            field[field_n] = *c;
                            field_n += 1;
                        }
                    }
                };
                match k {
                    Tok::Text(x) => add(x),
                    Tok::Sign(c) => add(&[c]),
                    _ => {}
                }
                continue;
            }
            Dest::PropName => {
                if let Tok::Text(x) = k {
                    alt_on = x == b"wzDescription";
                }
                continue;
            }
            Dest::PropValue => {
                if alt_on && !matches!(k, Tok::Word("sv", _)) {
                    let mut add = |c: char| {
                        if alt_n + 4 <= alt.len() && !c.is_control() {
                            alt_n += c.encode_utf8(&mut alt[alt_n..]).len();
                        }
                    };
                    match k {
                        Tok::Word("u", Some(n)) => {
                            add(char::from_u32((n & 0xFFFF) as u32).unwrap_or('?'));
                            pass = uc;
                        }
                        Tok::Text(x) => {
                            let p = core::mem::take(&mut pass) as usize;
                            x.iter().skip(p).for_each(|c| add(decode_byte(t.set, *c)));
                        }
                        Tok::Hex(c) if pass == 0 => add(decode_byte(t.set, c)),
                        _ => pass = pass.saturating_sub(1),
                    }
                }
                continue;
            }
            Dest::Pn => {
                match k {
                    Tok::Word("pnlvlblt", _) => b.pa.old = 1,
                    Tok::Word("pnlvlbody" | "pndec" | "pnlvl", _) => b.pa.old = 2,
                    _ => {}
                }
                continue;
            }
            Dest::Pict => {
                let mut start = |b: &mut Body, pics: &mut usize, fits: &mut bool| {
                    if pic_at.is_none() && pic > 0 && *fits {
                        *pics += 1;
                        let mut name = [0u8; 16];
                        let mut o = Out::new(&mut name);
                        o.s("image");
                        o.num(*pics);
                        o.s(if pic == 1 { ".png" } else { ".jpg" });
                        let n = o.n;
                        match j.pics.begin(core::str::from_utf8(&name[..n]).unwrap_or(""), (0, 0)) {
                            Some(at) if !j.dir.is_empty() => pic_at = Some((at, name, n)),
                            _ => *fits = false,
                        }
                        let _ = b;
                    }
                    pic_at.is_some()
                };
                match k {
                    Tok::Word("pngblip", _) => pic = 1,
                    Tok::Word("jpegblip", _) => pic = 2,
                    Tok::Word("picwgoal", Some(n)) => goal.0 = n,
                    Tok::Word("pichgoal", Some(n)) => goal.1 = n,
                    Tok::Word("picscalex", Some(n)) => scale = n,
                    Tok::Text(x) if start(&mut b, &mut pics, &mut fits) => {
                        for c in x.iter().filter_map(|c| nibble(*c)) {
                            match half.take() {
                                Some(h) => fits &= j.pics.byte(h << 4 | c),
                                None => half = Some(c),
                            }
                        }
                    }
                    Tok::Bytes(x) if start(&mut b, &mut pics, &mut fits) => {
                        x.iter().for_each(|c| fits &= j.pics.byte(*c));
                    }
                    _ => {}
                }
                continue;
            }
            Dest::Text => {}
        }
        let set = t.set_of(b.ch.font);
        match k {
            Tok::Text(x) => {
                for c in x {
                    if pass > 0 {
                        pass -= 1;
                    } else {
                        b.put(decode_byte(set, *c));
                    }
                }
            }
            Tok::Hex(c) => {
                if pass > 0 {
                    pass -= 1;
                } else if matches!(c, 0xA0) {
                    b.put('\u{A0}');
                } else {
                    b.put(decode_byte(set, c));
                }
            }
            Tok::Sign(c) => match c {
                b'~' => b.put('\u{A0}'),
                b'_' => b.put('-'),
                b'-' => {}
                b'\\' | b'{' | b'}' => b.put(c as char),
                _ => {}
            },
            Tok::Word("u", Some(n)) => {
                let v = (n & 0xFFFF) as u32;
                match v {
                    0xD800..=0xDBFF => pair = v,
                    0xDC00..=0xDFFF if pair > 0 => {
                        let c = 0x10000 + ((core::mem::take(&mut pair) - 0xD800) << 10) + (v - 0xDC00);
                        b.put(char::from_u32(c).unwrap_or('\u{FFFD}'));
                    }
                    // Symbol's bullets and the like.
                    0xF000..=0xF0FF => b.put('•'),
                    _ => b.put(char::from_u32(v).unwrap_or('\u{FFFD}')),
                }
                pass = uc;
            }
            Tok::Word("uc", n) => uc = n.unwrap_or(1).clamp(0, 9) as u8,
            Tok::Word("par", _) => b.par(),
            Tok::Word("sect", _) => {
                b.par();
                b.m.break_page = true;
            }
            Tok::Word("page", _) => {
                b.flush();
                if b.begun && !b.pa.cell {
                    b.par();
                }
                b.m.break_page = true;
            }
            Tok::Word("line" | "lbr", _) => {
                b.flush();
                b.begin();
                b.m.line_break();
            }
            Tok::Word("tab", _) => {
                b.flush();
                b.begin();
                b.m.tab();
            }
            Tok::Word("cell", _) => b.cell(),
            Tok::Word("row", _) => b.row(),
            Tok::Word("nestcell" | "nestrow", _) => b.par(),
            Tok::Word("trowd", _) => {
                // The row may say itself once more at its end.
                (b.ncols, b.next, b.bordered, b.light) = (0, Col::default(), false, false);
            }
            Tok::Word("clmrg", _) => b.next.left = true,
            Tok::Word("clvmrg", _) => b.next.up = true,
            Tok::Word("cellx", Some(x)) => {
                if b.ncols < b.cols.len() {
                    b.cols[b.ncols] = Col { x, ..core::mem::take(&mut b.next) };
                    b.ncols += 1;
                }
            }
            Tok::Word("brdrcf", Some(n)) => b.light = t.color(n.clamp(0, 255) as u8) == Some(0xD0D0D0),
            Tok::Word("cols", Some(n)) if n > 1 && cols == 1 => {
                cols = n;
                j.losses.add(Lost::Columns);
            }
            Tok::Word("deleted", n) if n != Some(0) => {
                j.losses.add(Lost::Changes);
                b.flush();
                b.ch.hidden = true;
            }
            Tok::Word(w, n) => {
                if w.starts_with("clbrdr") || w.starts_with("trbrdr") {
                    b.bordered = true;
                    continue;
                }
                if let Some(c) = sign(w) {
                    b.put(c);
                    continue;
                }
                let mut c = b.ch;
                if c.word(w, n, t.plain()) {
                    b.flush();
                    b.ch = c;
                } else {
                    b.pa.word(w, n);
                }
            }
            _ => {}
        }
    }
    b.flush();
    if b.begun && !b.pa.cell {
        b.m.end();
    }
    if b.table {
        b.m.table_end();
    }
    b.m.finish()
}

// ------------------------------------------------------------ writing

/// `\name12`.
fn word(o: &mut Out, name: &str, v: i32) {
    o.s("\\");
    o.s(name);
    if v < 0 {
        o.s("-");
    }
    o.num(v.unsigned_abs() as usize);
}

fn text(o: &mut Out, t: &str) {
    for c in t.chars() {
        match c {
            '\\' | '{' | '}' => o.bytes(&[b'\\', c as u8]),
            '\u{A0}' => o.s("\\~"),
            '\n' => o.s("\\line "),
            '\t' => o.s("\\tab "),
            ' '..='~' => o.bytes(&[c as u8]),
            _ => {
                for u in c.encode_utf16(&mut [0; 2]) {
                    word(o, "u", *u as i16 as i32);
                    o.s("\\'3f");
                }
            }
        }
    }
}

/// The fonts and colours the document uses, in the order met.
struct Used<'t> {
    fonts: [&'t str; 64],
    nf: usize,
    colors: [u32; 128],
    nc: usize,
}

impl<'t> Used<'t> {
    fn font(&mut self, f: &'t str) -> i32 {
        if let Some(k) = self.fonts[..self.nf].iter().position(|x| *x == f) {
            return k as i32;
        }
        if self.nf == self.fonts.len() {
            return 0;
        }
        self.fonts[self.nf] = f;
        self.nf += 1;
        self.nf as i32 - 1
    }
    /// From 1: 0 is the colour the reader's program writes in.
    fn color(&mut self, c: u32) -> i32 {
        if let Some(k) = self.colors[..self.nc].iter().position(|x| *x == c) {
            return k as i32 + 1;
        }
        if self.nc == self.colors.len() {
            return 0;
        }
        self.colors[self.nc] = c;
        self.nc += 1;
        self.nc as i32
    }

    fn letters(&mut self, o: &mut Out, a: &Attrs<'t>, strike: bool, code: bool) {
        if code {
            let f = self.font("Courier New");
            word(o, "f", f);
        } else if let Some(f) = a.font {
            let f = self.font(f);
            word(o, "f", f);
        }
        if let Some(s) = a.size {
            word(o, "fs", s as i32);
        }
        if let Some(c) = a.color {
            let c = if c == 0 { 0 } else { self.color(c) };
            word(o, "cf", c);
        }
        if let Some(c) = a.mark {
            let c = self.color(c);
            word(o, "highlight", c);
            word(o, "chcbpat", c);
        }
        for (v, name) in [(a.bold, "\\b"), (a.italic, "\\i"), (a.under, "\\ul")] {
            if let Some(v) = v {
                o.s(name);
                o.s(if v { "" } else { "0" });
            }
        }
        if strike {
            o.s("\\strike");
        }
        match a.raise {
            Some(1) => o.s("\\super"),
            Some(-1) => o.s("\\sub"),
            _ => {}
        }
        o.s(" ");
    }
}

fn para_words(o: &mut Out, a: &Attrs) {
    o.s(match a.align {
        Some(Align::Center) => "\\qc",
        Some(Align::Right) => "\\qr",
        Some(Align::Justify) => "\\qj",
        _ => "\\ql",
    });
    for (v, n) in [(a.left, "li"), (a.right, "ri"), (a.first, "fi"), (a.before, "sb"), (a.after, "sa")] {
        if let Some(v) = v.filter(|v| *v != 0) {
            word(o, n, v as i32);
        }
    }
    if let Some(l) = a.line.filter(|l| *l != 100) {
        word(o, "sl", l as i32 * 240 / 100);
        o.s("\\slmult1");
    }
    if let Some(t) = a.tabs {
        for (x, s) in t.list() {
            o.s(match s {
                Stop::Left => "",
                Stop::Center => "\\tqc",
                Stop::Right => "\\tqr",
            });
            word(o, "tx", *x as i32);
        }
    }
    if a.page {
        o.s("\\pagebb");
    }
}

/// Word's style numbers and names.
const NAMES: [(&str, Style); 13] = [
    ("Normal", Style::Normal),
    ("heading 1", Style::Head1),
    ("heading 2", Style::Head2),
    ("heading 3", Style::Head3),
    ("heading 4", Style::Head3),
    ("heading 5", Style::Head3),
    ("heading 6", Style::Head3),
    ("Title", Style::Title),
    ("Quote", Style::Quote),
    ("Quill Note", Style::Note),
    ("Source Code", Style::Code),
    ("caption", Style::Normal),
    ("List Paragraph", Style::Normal),
];

struct Doc<'t, 'a, 'o> {
    o: &'o mut Out<'a>,
    used: &'o mut Used<'t>,
    sheet: &'o Sheet<'t>,
    files: &'o PicFiles<'o>,
    cols: [i32; 12],
    n: usize,
    /// Where the row began, its cells: the last column and the merging.
    row: usize,
    cells: [(u8, u8); 12],
    ncells: usize,
    col: usize,
    align: Align,
    border: Option<Border>,
    head: bool,
}

impl<'t> Doc<'t, '_, '_> {
    fn open(&mut self, r: &Run<'t>) -> bool {
        let mut a = r.rich;
        if r.bold {
            a.bold = Some(true);
        }
        if self.head && a.bold != Some(false) {
            a.bold = Some(true);
        }
        if r.italic {
            a.italic = Some(true);
        }
        let any = !a.is_empty() || r.strike || r.code;
        if any {
            self.o.s("{");
            self.used.letters(self.o, &a, r.strike, r.code);
        }
        any
    }
}

impl<'t> Sink<'t> for Doc<'t, '_, '_> {
    fn para(&mut self, p: &P<'t>) {
        let (k, st) = match p.form {
            Form::Head(h) => (h.clamp(1, 6) as usize, NAMES[h.clamp(1, 6) as usize].1),
            Form::Item { .. } => (12, Style::Normal),
            Form::Code => (10, Style::Code),
            Form::Caption => (11, Style::Normal),
            Form::Body => match p.style {
                Style::Title => (7, Style::Title),
                Style::Quote => (8, Style::Quote),
                Style::Note => (9, Style::Note),
                _ => (0, Style::Normal),
            },
            _ => (0, Style::Normal),
        };
        self.head = matches!(p.form, Form::Cell { head: true });
        self.o.s("\\pard\\plain");
        word(self.o, "s", k as i32);
        let mut a = if p.form == Form::Code { whole(self.sheet, st) } else { whole(self.sheet, st).over(&p.a) };
        match p.form {
            Form::Cell { .. } => {
                self.o.s("\\intbl");
                a = Attrs { align: Some(self.align), before: None, after: None, first: None, ..a };
            }
            Form::Item { numbered, depth, .. } => {
                word(self.o, "ls", 1 + numbered as i32);
                word(self.o, "ilvl", depth.min(8) as i32);
                let at = 720 + 360 * depth.min(8) as i16;
                (a.left, a.first) = (Some(at), Some(-360));
            }
            Form::Head(h) => word(self.o, "outlinelevel", h.clamp(1, 6) as i32 - 1),
            Form::Rule => self.o.s("\\brdrb\\brdrs\\brdrw10"),
            Form::Caption => (a.italic, a.size, a.align) = (Some(true), Some(20), Some(Align::Center)),
            _ => {}
        }
        para_words(self.o, &a);
        a.bold = a.bold.filter(|b| *b);
        a.italic = a.italic.filter(|b| *b);
        self.used.letters(self.o, &a, false, p.form == Form::Code);
        if let Form::Item { numbered, number, tick, .. } = p.form {
            self.o.s("{\\listtext\\pard\\plain ");
            if numbered {
                self.o.num(number as usize);
                self.o.s(".");
            } else {
                text(self.o, "•");
            }
            self.o.s("\\tab}");
            if tick > 0 {
                text(self.o, if tick == 2 { "☑ " } else { "☐ " });
            }
        }
    }
    fn run(&mut self, t: &str, r: &Run<'t>) {
        if let Some(target) = r.link {
            self.o.s("{\\field{\\*\\fldinst{HYPERLINK \"");
            text(self.o, target);
            self.o.s("\"}}{\\fldrslt{");
            let c = self.used.color(0x2F6FD0);
            word(self.o, "cf", c);
            self.o.s("\\ul ");
        }
        let any = self.open(r);
        text(self.o, t);
        if any {
            self.o.s("}");
        }
        if r.link.is_some() {
            self.o.s("}}}");
        }
    }
    fn tab(&mut self, r: &Run<'t>) {
        let any = self.open(r);
        self.o.s(if any { "\\tab}" } else { "\\tab " });
    }
    fn line_break(&mut self) {
        self.o.s("\\line ");
    }
    fn end(&mut self, p: &P<'t>) {
        if !matches!(p.form, Form::Cell { .. }) {
            self.o.s("\\par\n");
        }
        self.head = false;
    }
    fn picture(&mut self, p: &Picture<'t>) {
        let kind = match p.file.rsplit_once('.').map_or("", |x| x.1) {
            e if e.eq_ignore_ascii_case("png") => "\\pngblip",
            e if e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg") => "\\jpegblip",
            _ => "",
        };
        let Some(pic) = self.files.get(p.file).filter(|f| !f.data.is_empty() && !kind.is_empty()) else {
            let words = if p.words.is_empty() { p.file } else { p.words };
            if p.inside || p.words.is_empty() {
                self.run(words, &Run::default());
            }
            return;
        };
        self.o.s("{\\pict");
        if !p.words.is_empty() {
            self.o.s("{\\*\\picprop{\\sp{\\sn wzDescription}{\\sv ");
            text(self.o, p.words);
            self.o.s("}}}");
        }
        self.o.s(kind);
        word(self.o, "picw", pic.size.0 as i32);
        word(self.o, "pich", pic.size.1 as i32);
        word(self.o, "picwgoal", p.w);
        word(self.o, "pichgoal", p.h);
        for (k, b) in pic.data.iter().enumerate() {
            if k % 64 == 0 {
                self.o.s("\n");
            }
            let h = |n: u8| b"0123456789abcdef"[n as usize & 15];
            self.o.bytes(&[h(b >> 4), h(*b)]);
        }
        self.o.s("}");
    }
    fn table(&mut self, a: &Attrs<'t>, cols: &[i32]) {
        self.cols[..cols.len()].copy_from_slice(cols);
        self.n = cols.len();
        self.border = a.border;
    }
    fn row(&mut self) {
        (self.row, self.ncells, self.col) = (self.o.n, 0, 0);
    }
    fn cell(&mut self, c: Cell) {
        let (wide, up, more) = match c {
            Cell::Own(w, h, al) => {
                self.align = al;
                (w, 0, h > 1)
            }
            Cell::Up => (1, 2, false),
            Cell::Left => return self.col += 1,
        };
        if self.ncells < 12 {
            self.cells[self.ncells] = ((self.col + wide).min(self.n) as u8, if more { 1 } else { up });
            self.ncells += 1;
        }
        self.col += 1;
        if c == Cell::Up {
            self.o.s("\\pard\\plain\\intbl ");
        }
    }
    fn cell_end(&mut self, c: Cell) {
        if c != Cell::Left {
            self.o.s("\\cell\n");
        }
        self.align = Align::Left;
    }
    fn row_end(&mut self) {
        // What the row is stands before it, and is known only now.
        let mut b = [0u8; 2600];
        let mut d = Out::new(&mut b);
        d.s("\\trowd\\trgaph108\\trleft0");
        for (end, merge) in &self.cells[..self.ncells] {
            match merge {
                1 => d.s("\\clvmgf"),
                2 => d.s("\\clvmrg"),
                _ => {}
            }
            if self.border != Some(Border::None) {
                for s in ["t", "l", "b", "r"] {
                    d.s("\\clbrdr");
                    d.s(s);
                    d.s("\\brdrs\\brdrw10");
                    if self.border == Some(Border::Light) {
                        let c = self.used.color(0xD0D0D0);
                        word(&mut d, "brdrcf", c);
                    }
                }
            }
            word(&mut d, "cellx", self.cols[..*end as usize].iter().sum());
        }
        d.s("\n");
        let (n, full) = (d.n, d.full);
        let (o, from) = (&mut *self.o, self.row);
        let to = o.n;
        if full || o.full || to + n > o.b.len() {
            o.full = true;
            return;
        }
        o.b.copy_within(from..to, from + n);
        o.b[from..from + n].copy_from_slice(&b[..n]);
        o.n += n;
        o.s("\\row\n");
    }
    fn table_end(&mut self, last: bool) {
        if last {
            self.o.s("\\pard\\plain\\par\n");
        }
    }
}

/// Writes Markdown as RTF; the file's length.
pub fn write(src: &str, files: &PicFiles, room: &mut [u8], out: &mut [u8]) -> Result<usize, Error> {
    let paper = rich::paper(src);
    let sheet = common::sheet(src);
    let title = common::title(src);
    let mut used = Used { fonts: [""; 64], nf: 0, colors: [0; 128], nc: 0 };
    if let Some(f) = whole(&sheet, Style::Normal).font {
        used.font(f);
    }
    // The styles and the text first: what they use stands before them.
    let mut b = Out::new(room);
    b.s("{\\stylesheet\n");
    for (k, (name, st)) in NAMES.into_iter().enumerate() {
        b.s("{");
        word(&mut b, "s", k as i32);
        let mut a = whole(&sheet, st);
        if k == 11 {
            (a.italic, a.size, a.align) = (Some(true), Some(20), Some(Align::Center));
        }
        para_words(&mut b, &a);
        if (1..7).contains(&k) {
            word(&mut b, "outlinelevel", k as i32 - 1);
        }
        if k > 0 {
            b.s("\\sbasedon0");
        }
        a.bold = a.bold.filter(|b| *b);
        a.italic = a.italic.filter(|b| *b);
        used.letters(&mut b, &a, false, st == Style::Code);
        b.s(name);
        b.s(";}\n");
    }
    b.s("}\n");
    for (tag, what) in [("{\\header", paper.header), ("{\\footer", paper.footer)] {
        if what.is_empty() {
            continue;
        }
        b.s(tag);
        b.s("\\pard\\plain\\tqc");
        word(&mut b, "tx", paper.wide() / 2);
        b.s("\\tqr");
        word(&mut b, "tx", paper.wide());
        b.s("\\f0\\fs20 ");
        for (k, part) in common::three(what).iter().enumerate() {
            if k > 0 {
                b.s("\\tab ");
            }
            common::fields(part, title, &mut |s, f| match f {
                0 => text(&mut b, s),
                1 => b.s("{\\field{\\*\\fldinst PAGE}{\\fldrslt 1}}"),
                _ => b.s("{\\field{\\*\\fldinst NUMPAGES}{\\fldrslt 1}}"),
            });
        }
        b.s("\\par}\n");
    }
    let mut d = Doc {
        o: &mut b,
        used: &mut used,
        sheet: &sheet,
        files,
        cols: [0; 12],
        n: 0,
        row: 0,
        cells: [(0, 0); 12],
        ncells: 0,
        col: 0,
        align: Align::Left,
        border: None,
        head: false,
    };
    common::walk(src, &paper, files, &mut d);
    b.s("}\n");
    let mut o = Out::new(out);
    o.s("{\\rtf1\\ansi\\ansicpg1250\\uc1\\deff0\\deflang9242\n{\\fonttbl");
    for (k, f) in used.fonts[..used.nf].iter().enumerate() {
        o.s("{");
        word(&mut o, "f", k as i32);
        o.s("\\fnil\\fcharset238 ");
        text(&mut o, f);
        o.s(";}");
    }
    o.s("}\n{\\colortbl;");
    for c in &used.colors[..used.nc] {
        for (n, s) in [("red", 16), ("green", 8), ("blue", 0)] {
            word(&mut o, n, (c >> s & 255) as i32);
        }
        o.s(";");
    }
    o.s("}\n{\\*\\listtable");
    for (id, bullet) in [(1, true), (2, false)] {
        o.s("{\\list");
        word(&mut o, "listtemplateid", id);
        for l in 0..9 {
            o.s("{\\listlevel");
            word(&mut o, "levelnfc", if bullet { 23 } else { [0, 4, 2][l as usize % 3] });
            o.s("\\leveljc0\\levelfollow0\\levelstartat1{\\leveltext");
            if bullet {
                o.s("\\'01\\u8226?;}{\\levelnumbers;}");
            } else {
                o.s("\\'02\\'0");
                o.num(l as usize);
                o.s(".;}{\\levelnumbers\\'01;}");
            }
            word(&mut o, "li", 720 + 360 * l);
            o.s("\\fi-360}");
        }
        word(&mut o, "listid", id);
        o.s("}");
    }
    o.s("}\n{\\*\\listoverridetable");
    for id in 1..3 {
        o.s("{\\listoverride");
        word(&mut o, "listid", id);
        o.s("\\listoverridecount0");
        word(&mut o, "ls", id);
        o.s("}");
    }
    o.s("}\n");
    for (n, v) in [
        ("paperw", paper.w),
        ("paperh", paper.h),
        ("margl", paper.left),
        ("margr", paper.right),
        ("margt", paper.top),
        ("margb", paper.bottom),
    ] {
        word(&mut o, n, v);
    }
    if paper.landscape() {
        o.s("\\landscape");
    }
    if paper.first {
        o.s("\\titlepg");
    }
    o.s("\n");
    let (n, full) = (b.n, b.full);
    o.bytes(&b.b[..n]);
    if full || o.full {
        return Err(Error::TooBig);
    }
    Ok(o.n)
}
