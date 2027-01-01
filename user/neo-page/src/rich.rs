//! What plain Markdown cannot say, in its own words (step 1600): the
//! attributes `{.center line=1.5}` on the line above a paragraph and
//! `[word]{font="PT Serif" size=14 .u}` around letters, after Pandoc's.
//! A note without them stays plain Markdown for any other program.
//!
//! Lengths are twips (1/20 of a point, 1440 to an inch) inside and
//! `2.5cm`, `6pt` or `1in` in the text.
//!
//! Inspired by: Pandoc attributes (John MacFarlane, 2014), CSS (1996),
//! ODF and its styles (OASIS, 2005).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
}

/// Where a picture stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// In a row of its own.
    Line,
    /// Beside the text, at its left or right.
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Border {
    Full,
    Light,
    None,
}

/// The styles of the gallery (step 1605).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Normal,
    Title,
    Head1,
    Head2,
    Head3,
    Quote,
    Note,
    Code,
}

pub const STYLES: [Style; 8] =
    [Style::Normal, Style::Title, Style::Head1, Style::Head2, Style::Head3, Style::Quote, Style::Note, Style::Code];

impl Style {
    /// Its name in the document's own settings: `style.h1:`.
    pub fn key(self) -> &'static str {
        match self {
            Style::Normal => "normal",
            Style::Title => "title",
            Style::Head1 => "h1",
            Style::Head2 => "h2",
            Style::Head3 => "h3",
            Style::Quote => "quote",
            Style::Note => "note",
            Style::Code => "code",
        }
    }
    pub fn from_key(k: &str) -> Option<Style> {
        STYLES.into_iter().find(|s| s.key().eq_ignore_ascii_case(k))
    }
}

/// Where the text goes on at a tab stop.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stop {
    #[default]
    Left,
    Center,
    Right,
}

pub const STOPS: usize = 8;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tabs {
    pub at: [(i16, Stop); STOPS],
    pub n: u8,
}

impl Tabs {
    /// Puts a stop in its place; one that is there already goes away.
    pub fn toggle(&mut self, x: i16, s: Stop) {
        if let Some(k) = self.list().iter().position(|t| (t.0 - x).abs() < 60) {
            self.at.copy_within(k + 1.., k);
            self.n -= 1;
        } else if (self.n as usize) < STOPS {
            let k = self.list().iter().position(|t| t.0 > x).unwrap_or(self.n as usize);
            self.at.copy_within(k..STOPS - 1, k + 1);
            self.at[k] = (x, s);
            self.n += 1;
        }
    }
    pub fn list(&self) -> &[(i16, Stop)] {
        &self.at[..self.n as usize]
    }
}

pub const COLS: usize = 12;

/// Everything an attribute can say; `None` is "as the style has it".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Attrs<'a> {
    pub font: Option<&'a str>,
    /// Half points: 24 is 12 pt.
    pub size: Option<u16>,
    pub color: Option<u32>,
    /// The highlight.
    pub mark: Option<u32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub under: Option<bool>,
    /// 1 superscript, -1 subscript.
    pub raise: Option<i8>,
    pub align: Option<Align>,
    /// Line spacing in hundredths: 115 is 1.15.
    pub line: Option<u16>,
    pub before: Option<i16>,
    pub after: Option<i16>,
    pub first: Option<i16>,
    pub left: Option<i16>,
    pub right: Option<i16>,
    pub tabs: Option<Tabs>,
    /// A new page begins here.
    pub page: bool,
    pub style: Option<Style>,
    /// A picture's width.
    pub width: Option<i16>,
    pub side: Option<Side>,
    /// A table's columns and borders.
    pub cols: [i16; COLS],
    pub ncols: u8,
    pub border: Option<Border>,
}

/// `2.5cm`, `-1cm`, `6pt`, `1in`, `12mm` or a bare number of points.
pub fn length(s: &str) -> Option<i16> {
    let s = s.trim();
    let (s, minus) = match s.strip_prefix('-') {
        Some(r) => (r, true),
        None => (s, false),
    };
    let end = s.bytes().position(|c| !c.is_ascii_digit() && c != b'.' && c != b',').unwrap_or(s.len());
    let whole = decimal(&s[..end])? as i64;
    // The third place, as LibreOffice writes `0.499cm`.
    let third = s[..end].split_once(['.', ',']).and_then(|p| p.1.as_bytes().get(2)).map_or(0, |d| (d - b'0') as i64);
    let thousandths = whole * 10 + third;
    let twips = match s[end..].trim() {
        "cm" => (thousandths * 1440 * 10 / 254 + 50) / 100,
        "mm" => (thousandths * 1440 / 254 + 50) / 100,
        "in" => (thousandths * 1440 + 500) / 1000,
        "pt" | "" => (thousandths + 25) / 50,
        _ => return None,
    };
    let t = i16::try_from(twips).ok()?;
    Some(if minus { -t } else { t })
}

/// `1.15` as 115; a comma does too.
pub fn decimal(s: &str) -> Option<u32> {
    let mut v = 0u32;
    let mut after: Option<u32> = None;
    let mut any = false;
    for c in s.bytes() {
        match c {
            b'0'..=b'9' => {
                any = true;
                match after {
                    Some(k) if k >= 2 => continue,
                    Some(ref mut k) => *k += 1,
                    None => {}
                }
                v = v.checked_mul(10)?.checked_add((c - b'0') as u32)?;
            }
            b'.' | b',' if after.is_none() => after = Some(0),
            _ => return None,
        }
    }
    let k = after.unwrap_or(0);
    any.then_some(v.checked_mul(10u32.pow(2 - k))?)
}

/// `#c00`, `#cc0000` or one of a few names.
pub fn colour(s: &str) -> Option<u32> {
    if let Some(h) = s.strip_prefix('#') {
        let v = u32::from_str_radix(h, 16).ok()?;
        return match h.len() {
            6 => Some(v),
            3 => Some(((v >> 8 & 15) * 17) << 16 | ((v >> 4 & 15) * 17) << 8 | (v & 15) * 17),
            _ => None,
        };
    }
    const NAMES: [(&str, u32); 10] = [
        ("black", 0),
        ("white", 0xFFFFFF),
        ("red", 0xC00000),
        ("green", 0x00803C),
        ("blue", 0x1F4E9E),
        ("yellow", 0xFFF200),
        ("orange", 0xE07000),
        ("purple", 0x7030A0),
        ("grey", 0x808080),
        ("gray", 0x808080),
    ];
    NAMES.iter().find(|n| n.0.eq_ignore_ascii_case(s)).map(|n| n.1)
}

/// Splits `a "b c" d=e` at its spaces, quotes kept together.
pub(crate) fn words<'a>(s: &'a str, f: &mut dyn FnMut(&'a str) -> bool) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b' ' {
            i += 1;
            continue;
        }
        let from = i;
        let mut quoted = false;
        while i < b.len() && (quoted || b[i] != b' ') {
            quoted ^= b[i] == b'"';
            i += 1;
        }
        if quoted || !f(&s[from..i]) {
            return false;
        }
    }
    true
}

impl<'a> Attrs<'a> {
    /// What is between `{` and `}`. `None`: these are not attributes, so
    /// the text means itself.
    pub fn parse(s: &'a str) -> Option<Attrs<'a>> {
        let mut a = Attrs::default();
        let mut any = false;
        let good = words(s, &mut |w| {
            any = true;
            a.word(w).is_some()
        });
        (good && any).then_some(a)
    }

    fn word(&mut self, w: &'a str) -> Option<()> {
        if let Some(c) = w.strip_prefix('.') {
            match c {
                "left" => self.align = Some(Align::Left),
                "center" | "centre" => self.align = Some(Align::Center),
                "right" => self.align = Some(Align::Right),
                "justify" => self.align = Some(Align::Justify),
                "b" => self.bold = Some(true),
                "nob" => self.bold = Some(false),
                "i" => self.italic = Some(true),
                "noi" => self.italic = Some(false),
                "u" | "underline" => self.under = Some(true),
                "sup" => self.raise = Some(1),
                "sub" => self.raise = Some(-1),
                "newpage" => self.page = true,
                "besideleft" => self.side = Some(Side::Left),
                "besideright" => self.side = Some(Side::Right),
                "inline" => self.side = Some(Side::Line),
                "noborder" => self.border = Some(Border::None),
                "light" => self.border = Some(Border::Light),
                "border" => self.border = Some(Border::Full),
                _ => self.style = Some(Style::from_key(c)?),
            }
            return Some(());
        }
        let (k, v) = w.split_once('=')?;
        let v = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(v);
        match k {
            "font" => self.font = Some(v).filter(|v| !v.is_empty() && v.len() < 64),
            "size" => self.size = Some((decimal(v.strip_suffix("pt").unwrap_or(v))? / 50).clamp(8, 288) as u16),
            "color" => self.color = Some(colour(v)?),
            "mark" => self.mark = Some(colour(v)?),
            "line" => self.line = Some(decimal(v)?.clamp(50, 500) as u16),
            "before" => self.before = Some(length(v)?),
            "after" => self.after = Some(length(v)?),
            "first" => self.first = Some(length(v)?),
            "left" => self.left = Some(length(v)?),
            "right" => self.right = Some(length(v)?),
            "width" => self.width = Some(length(v)?),
            "tabs" => {
                let mut t = Tabs::default();
                for p in v.split(',') {
                    let (p, s) = match p.split_once(':') {
                        Some((p, "r")) => (p, Stop::Right),
                        Some((p, "c")) => (p, Stop::Center),
                        Some(_) => return None,
                        None => (p, Stop::Left),
                    };
                    if (t.n as usize) < STOPS {
                        t.at[t.n as usize] = (length(p)?, s);
                        t.n += 1;
                    }
                }
                self.tabs = Some(t);
            }
            "cols" => {
                for (k, p) in v.split(',').take(COLS).enumerate() {
                    self.cols[k] = length(p)?;
                    self.ncols = k as u8 + 1;
                }
            }
            _ => return None,
        }
        Some(())
    }

    /// These with the ones of `top` over them.
    pub fn over(mut self, top: &Attrs<'a>) -> Attrs<'a> {
        macro_rules! put {
            ($($f:ident)*) => { $( if top.$f.is_some() { self.$f = top.$f; } )* };
        }
        put!(font size color mark bold italic under raise align line before after first left right tabs style width side border);
        self.page |= top.page;
        if top.ncols > 0 {
            (self.cols, self.ncols) = (top.cols, top.ncols);
        }
        self
    }

    /// Only what letters have, or only what the paragraph has.
    pub fn of_letters(&self) -> Attrs<'a> {
        Attrs {
            font: self.font,
            size: self.size,
            color: self.color,
            mark: self.mark,
            bold: self.bold,
            italic: self.italic,
            under: self.under,
            raise: self.raise,
            ..Attrs::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Attrs::default()
    }

    /// The attributes as text, without the braces.
    pub fn write(&self, out: &mut dyn FnMut(&str)) {
        let mut first = true;
        let mut sep = |out: &mut dyn FnMut(&str)| {
            if !core::mem::take(&mut first) {
                out(" ");
            }
        };
        let mut class = |on: bool, name: &str, out: &mut dyn FnMut(&str)| {
            if on {
                sep(out);
                out(".");
                out(name);
            }
        };
        if let Some(s) = self.style {
            class(true, s.key(), out);
        }
        if let Some(a) = self.align {
            class(
                true,
                match a {
                    Align::Left => "left",
                    Align::Center => "center",
                    Align::Right => "right",
                    Align::Justify => "justify",
                },
                out,
            );
        }
        for (v, yes, no) in [(self.bold, "b", "nob"), (self.italic, "i", "noi"), (self.under, "u", "")] {
            if let Some(v) = v {
                if v || !no.is_empty() {
                    class(true, if v { yes } else { no }, out);
                }
            }
        }
        class(self.raise == Some(1), "sup", out);
        class(self.raise == Some(-1), "sub", out);
        class(self.page, "newpage", out);
        class(self.side == Some(Side::Left), "besideleft", out);
        class(self.side == Some(Side::Right), "besideright", out);
        class(self.border == Some(Border::None), "noborder", out);
        class(self.border == Some(Border::Light), "light", out);
        class(self.border == Some(Border::Full), "border", out);
        if let Some(f) = self.font {
            sep(out);
            out("font=\"");
            out(f);
            out("\"");
        }
        if let Some(s) = self.size {
            sep(out);
            out("size=");
            hundredths(s as i32 * 50, out);
        }
        for (k, c) in [("color=#", self.color), ("mark=#", self.mark)] {
            if let Some(c) = c {
                sep(out);
                out(k);
                hex(c, out);
            }
        }
        if let Some(l) = self.line {
            sep(out);
            out("line=");
            hundredths(l as i32, out);
        }
        for (k, v, cm) in [
            ("before=", self.before, false),
            ("after=", self.after, false),
            ("first=", self.first, true),
            ("left=", self.left, true),
            ("right=", self.right, true),
            ("width=", self.width, true),
        ] {
            if let Some(v) = v {
                sep(out);
                out(k);
                write_length(v, cm, out);
            }
        }
        if let Some(t) = self.tabs {
            sep(out);
            out("tabs=");
            for (k, (x, s)) in t.list().iter().enumerate() {
                if k > 0 {
                    out(",");
                }
                write_length(*x, true, out);
                out(match s {
                    Stop::Left => "",
                    Stop::Center => ":c",
                    Stop::Right => ":r",
                });
            }
        }
        if self.ncols > 0 {
            sep(out);
            out("cols=");
            for (k, x) in self.cols[..self.ncols as usize].iter().enumerate() {
                if k > 0 {
                    out(",");
                }
                write_length(*x, true, out);
            }
        }
    }
}

pub fn hex(c: u32, out: &mut dyn FnMut(&str)) {
    for k in (0..6).rev() {
        let d = (c >> (4 * k) & 15) as usize;
        out(&"0123456789abcdef"[d..d + 1]);
    }
}

pub fn write_length(v: i16, cm: bool, out: &mut dyn FnMut(&str)) {
    if cm {
        let t = v as i32;
        hundredths((t * 254 + t.signum() * 720) / 1440, out);
        out("cm");
    } else {
        hundredths(v as i32 * 5, out);
        out("pt");
    }
}

/// 115 as `1.15`, 1200 as `12`.
pub fn hundredths(v: i32, out: &mut dyn FnMut(&str)) {
    if v < 0 {
        out("-");
    }
    let v = v.unsigned_abs();
    number(v / 100, out);
    let r = v % 100;
    if r > 0 {
        out(".");
        number(r / 10, out);
        if r % 10 > 0 {
            number(r % 10, out);
        }
    }
}

pub fn number(n: u32, out: &mut dyn FnMut(&str)) {
    let mut d = [0u8; 10];
    let (mut k, mut n) = (d.len(), n);
    loop {
        k -= 1;
        d[k] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    out(core::str::from_utf8(&d[k..]).unwrap_or(""));
}

// ------------------------------------------------ the document's settings

/// The page of a document (step 1608), all in twips.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Paper<'a> {
    pub w: i32,
    pub h: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub left: i32,
    pub header: &'a str,
    pub footer: &'a str,
    /// Header and footer not on the first page.
    pub first: bool,
}

pub const SIZES: [(&str, i32, i32); 3] = [("A4", 11906, 16838), ("Letter", 12240, 15840), ("A5", 8391, 11906)];

impl Default for Paper<'_> {
    fn default() -> Self {
        Paper {
            w: SIZES[0].1,
            h: SIZES[0].2,
            top: 1417,
            right: 1417,
            bottom: 1417,
            left: 1417,
            header: "",
            footer: "",
            first: false,
        }
    }
}

impl Paper<'_> {
    pub fn landscape(&self) -> bool {
        self.w > self.h
    }
    /// The number of its size in `SIZES`.
    pub fn size(&self) -> usize {
        let short = self.w.min(self.h);
        (0..SIZES.len()).min_by_key(|&k| (SIZES[k].1 - short).abs()).unwrap_or(0)
    }
    pub fn wide(&self) -> i32 {
        (self.w - self.left - self.right).max(1440)
    }
    pub fn tall(&self) -> i32 {
        (self.h - self.top - self.bottom).max(1440)
    }
}

/// The bytes of the settings at the start of `t` (`---`, `key: value`
/// lines, `---`), 0 when there are none; and where the document begins.
pub fn front(t: &str) -> (&str, usize) {
    let Some(r) = t.strip_prefix("---\n") else { return ("", 0) };
    let mut at = 4;
    for l in r.split_inclusive('\n') {
        let line = l.trim_end_matches(['\n', '\r']);
        if line == "---" {
            return if at > 4 { (&t[4..at], (at + l.len()).min(t.len())) } else { ("", 0) };
        }
        // Only settings of a document: anything else is a rule and words.
        let key = line.split_once(':').map_or("", |k| k.0);
        if key.is_empty() || !key.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_')) {
            return ("", 0);
        }
        at += l.len();
    }
    ("", 0)
}

/// A setting's value.
pub fn setting<'a>(t: &'a str, key: &str) -> Option<&'a str> {
    front(t).0.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.eq_ignore_ascii_case(key).then(|| v.trim())
    })
}

pub fn paper(t: &str) -> Paper<'_> {
    let mut p = Paper::default();
    if let Some(v) = setting(t, "page") {
        let mut turn = false;
        for w in v.split_whitespace() {
            if let Some(s) = SIZES.iter().find(|s| s.0.eq_ignore_ascii_case(w)) {
                (p.w, p.h) = (s.1, s.2);
            }
            turn |= w.eq_ignore_ascii_case("landscape");
        }
        if turn {
            (p.w, p.h) = (p.h, p.w);
        }
    }
    if let Some(v) = setting(t, "margins") {
        let mut m = [0i32; 4];
        let mut n = 0;
        for l in v.split_whitespace().take(4).filter_map(length) {
            m[n] = (l as i32).clamp(0, 5000);
            n += 1;
        }
        // One for all, or top, right, bottom and left as in CSS.
        (p.top, p.right, p.bottom, p.left) = match n {
            0 => (p.top, p.right, p.bottom, p.left),
            1 => (m[0], m[0], m[0], m[0]),
            2 => (m[0], m[1], m[0], m[1]),
            3 => (m[0], m[1], m[2], m[1]),
            _ => (m[0], m[1], m[2], m[3]),
        };
    }
    p.header = setting(t, "header").unwrap_or("");
    p.footer = setting(t, "footer").unwrap_or("");
    p.first = setting(t, "first-page").is_some_and(|v| v.eq_ignore_ascii_case("clean"));
    p
}

/// How the styles look: the program's own set with the document's over it.
#[derive(Clone, Copy)]
pub struct Sheet<'a> {
    pub s: [Attrs<'a>; 8],
}

impl<'a> Sheet<'a> {
    pub fn get(&self, st: Style) -> &Attrs<'a> {
        &self.s[STYLES.iter().position(|s| *s == st).unwrap_or(0)]
    }
    /// The set with the document's own `style.h1:` lines over it.
    pub fn with(mut self, t: &'a str) -> Sheet<'a> {
        for l in front(t).0.lines() {
            let Some((k, v)) = l.split_once(':') else { continue };
            let Some(st) = k.strip_prefix("style.").and_then(Style::from_key) else { continue };
            if let Some(a) = Attrs::parse(v.trim()) {
                let k = STYLES.iter().position(|s| *s == st).unwrap_or(0);
                self.s[k] = self.s[k].over(&a);
            }
        }
        self
    }
}

/// The plain set, as texts so a theme or `ENVARC:quill/styles` can give
/// another in the same words.
pub const PLAIN: [&str; 8] = [
    "font=\"PT Serif\" size=12 color=#1a1a1a line=1.15 after=6pt",
    "font=\"PT Sans\" size=26 .b .center before=0pt after=12pt line=1",
    "font=\"PT Sans\" size=20 .b before=18pt after=6pt line=1",
    "font=\"PT Sans\" size=16 .b before=14pt after=4pt line=1",
    "font=\"PT Sans\" size=13 .b before=12pt after=4pt line=1",
    "size=12 .i color=#4a4a4a left=1cm right=1cm",
    "font=\"PT Sans\" size=10 color=#4a4a4a mark=#fff6d8 left=0.3cm right=0.3cm",
    "font=\"JetBrains Mono\" size=10 line=1.1 after=0pt left=0.3cm",
];

pub fn sheet<'a>(set: &[&'a str; 8]) -> Sheet<'a> {
    let mut s = Sheet { s: [Attrs::default(); 8] };
    for (k, t) in set.iter().enumerate() {
        s.s[k] = Attrs::parse(t).unwrap_or_default();
    }
    s
}

/// The fonts a document names: in its first lines and in the braces.
pub fn fonts_used<'a>(t: &'a str, f: &mut dyn FnMut(&'a str)) {
    let front = front(t).0;
    let end = front.len();
    let mut from = 0;
    while let Some(k) = t[from..].find("font") {
        let at = from + k;
        from = at + 4;
        let rest = &t[from..];
        let line = t[..at].rfind('\n').map_or(0, |n| n + 1);
        let before = &t[line..at];
        let value = if at < end && before.is_empty() {
            rest.strip_prefix(':').map(|v| v.split('\n').next().unwrap_or("").trim().trim_matches('"'))
        } else if at < end || before.rfind('{') > before.rfind('}') {
            let Some(v) = rest.strip_prefix('=') else { continue };
            Some(match v.strip_prefix('"') {
                Some(q) => q.split('"').next().unwrap_or(""),
                None => v.split([' ', '}', '\n']).next().unwrap_or(""),
            })
        } else {
            None
        };
        if let Some(v) = value.filter(|v| !v.is_empty() && v.len() <= 64) {
            f(v);
        }
    }
}

/// A line of attributes, not of words.
pub fn is_attrs(line: &str) -> bool {
    crate::md::attr_line(line).is_some()
}

/// A line of Markdown without `[words]{size=14}`: only the words, for
/// where there are no fonts (Neo DOS, plain text, mail).
pub fn words_only(line: &str, out: &mut dyn FnMut(&str)) {
    let b = line.as_bytes();
    let (mut i, mut from) = (0, 0);
    while i < b.len() {
        if b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] == b'[' {
            let mut deep = 0;
            let mut k = i;
            while k < b.len() {
                match b[k] {
                    b'\\' => k += 1,
                    b'[' => deep += 1,
                    b']' => deep -= 1,
                    _ => {}
                }
                if deep == 0 {
                    break;
                }
                k += 1;
            }
            let set = line.get(k + 1..).and_then(|r| r.strip_prefix('{')).and_then(|r| r.split_once('}'));
            if let Some((a, _)) = set.filter(|(a, _)| Attrs::parse(a).is_some_and(|a| !a.is_empty())) {
                out(&line[from..i]);
                words_only(&line[i + 1..k], out);
                i = k + 3 + a.len();
                from = i;
                continue;
            }
        }
        i += 1;
    }
    out(&line[from..]);
}

impl Attrs<'_> {
    /// The same as CSS, for a web page.
    pub fn css(&self, out: &mut dyn FnMut(&str)) {
        if let Some(a) = self.align {
            out(match a {
                Align::Left => "text-align:left;",
                Align::Center => "text-align:center;",
                Align::Right => "text-align:right;",
                Align::Justify => "text-align:justify;",
            });
        }
        if let Some(f) = self.font {
            out("font-family:'");
            f.split(['\'', '<', '&', '"', ';']).for_each(&mut *out);
            out("';");
        }
        let points = |name: &str, v: i32, out: &mut dyn FnMut(&str)| {
            out(name);
            hundredths(v, out);
            out("pt;");
        };
        if let Some(h) = self.size {
            points("font-size:", h as i32 * 50, out);
        }
        for (v, name) in [
            (self.before, "margin-top:"),
            (self.after, "margin-bottom:"),
            (self.first, "text-indent:"),
            (self.left, "margin-left:"),
            (self.right, "margin-right:"),
        ] {
            if let Some(v) = v {
                points(name, v as i32 * 5, out);
            }
        }
        if let Some(l) = self.line {
            out("line-height:");
            hundredths(l as i32 * 6 / 5, out);
            out(";");
        }
        for (c, name) in [(self.color, "color:"), (self.mark, "background:")] {
            if let Some(c) = c {
                out(name);
                out("#");
                hex(c, out);
                out(";");
            }
        }
        if self.under == Some(true) {
            out("text-decoration:underline;");
        }
        for (on, yes, no) in [
            (self.bold, "font-weight:bold;", "font-weight:normal;"),
            (self.italic, "font-style:italic;", "font-style:normal;"),
        ] {
            if let Some(on) = on {
                out(if on { yes } else { no });
            }
        }
        match self.raise {
            Some(1..) => out("vertical-align:super;font-size:70%;"),
            Some(..=-1) => out("vertical-align:sub;font-size:70%;"),
            _ => {}
        }
        if self.page {
            out("break-before:page;");
        }
    }
}
