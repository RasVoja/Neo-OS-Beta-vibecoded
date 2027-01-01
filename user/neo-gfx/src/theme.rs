//! The theme file, step 224 (docs/LOOK-AND-KIT.md, K7): one small JSON
//! file sets every colour of a look, the border and the bevel, and is
//! applied live to the desk and to every Neo Kit gadget.
//!
//! ```json
//! { "name": "Neo Silver", "page": "#FFFFFF", "ink": "#1B2125",
//!   "accent": "#0D6F78", "border": 1, "bevel": false }
//! ```
//!
//! Keys a file leaves out keep the value of the look it starts from, so a
//! theme can be two lines long. Unknown keys are kept out and counted, not
//! an error, so a theme from a newer Neo still loads. Only what a theme
//! needs of JSON is read (an object of strings, numbers and true/false),
//! in a few hundred bytes of code; GTK and Qt themes are generated from the
//! same keys later (step 224, part 2).
//!
//! Inspired by: MUI's preferences (Amiga, 1993) and MUI 4's live update
//! (2005), the Workbench Palette and Font prefs (1985 to 1992), GTK themes
//! and freedesktop colour schemes (2000s), VS Code colour themes (2015).

/// The colour keys, in the order of their numbers (THEME_COLOUR messages).
pub const COLOUR_KEYS: [&str; 13] = [
    "wall_top",
    "wall_bottom",
    "window",
    "page",
    "ink",
    "muted",
    "line",
    "accent",
    "amber",
    "tile",
    "bar",
    "title",
    "title_ink",
];

/// A theme: its name, 13 colours (0xRRGGBB), border width and bevel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub name: [u8; 32],
    pub name_len: usize,
    pub colours: [u32; 13],
    pub border: i32,
    pub bevel: bool,
    /// The look's fonts (step 1684), as MENU_PREFS 27 tells them: each the
    /// desk's own (15) until the file names one.
    pub fonts: u64,
}

/// The fonts' keys, where each stands in `fonts` and its list.
type FontKey = (&'static str, u32, &'static [(&'static str, &'static str)]);
const FONT_KEYS: [FontKey; 3] = [
    ("font.system", 0, &crate::smooth::FONTS),
    ("font.icons", 8, &crate::smooth::FONTS),
    ("font.dos", 16, &crate::smooth::CELLS),
];
pub const NO_FONTS: u64 = 0xF_0F0F;

impl Theme {
    pub const fn new(colours: [u32; 13], border: i32, bevel: bool) -> Theme {
        Theme { name: [0; 32], name_len: 0, colours, border, bevel, fonts: NO_FONTS }
    }

    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("")
    }

    pub fn set_name(&mut self, s: &str) {
        let mut n = s.len().min(self.name.len());
        while !s.is_char_boundary(n) {
            n -= 1;
        }
        self.name[..n].copy_from_slice(&s.as_bytes()[..n]);
        self.name_len = n;
    }

    pub fn colour(&self, key: &str) -> Option<u32> {
        COLOUR_KEYS.iter().position(|k| *k == key).map(|i| self.colours[i])
    }
}

/// What reading a theme file found.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Read {
    /// Keys that set something.
    pub set: usize,
    /// Keys Neo does not know (kept out).
    pub unknown: usize,
}

/// Why a theme file could not be read: the byte where it went wrong.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bad(pub usize);

struct P<'a> {
    s: &'a [u8],
    at: usize,
}

impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.at < self.s.len() && matches!(self.s[self.at], b' ' | b'\t' | b'\r' | b'\n') {
            self.at += 1;
        }
    }
    fn eat(&mut self, b: u8) -> bool {
        self.ws();
        if self.s.get(self.at) == Some(&b) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> Result<&'a str, Bad> {
        if !self.eat(b'"') {
            return Err(Bad(self.at));
        }
        let start = self.at;
        while self.at < self.s.len() && self.s[self.at] != b'"' {
            if self.s[self.at] == b'\\' {
                // Escapes are not needed in a theme; refuse them plainly.
                return Err(Bad(self.at));
            }
            self.at += 1;
        }
        let end = self.at;
        if !self.eat(b'"') {
            return Err(Bad(self.at));
        }
        core::str::from_utf8(&self.s[start..end]).map_err(|_| Bad(start))
    }
}

/// Reads `#RRGGBB` (or `RRGGBB`).
pub fn parse_colour(s: &str) -> Option<u32> {
    let h = s.strip_prefix('#').unwrap_or(s);
    if h.len() != 6 {
        return None;
    }
    u32::from_str_radix(h, 16).ok()
}

/// A value: a string, a whole number, or true/false.
enum Value<'a> {
    Text(&'a str),
    Number(i64),
    Bool(bool),
}

fn value<'a>(p: &mut P<'a>) -> Result<Value<'a>, Bad> {
    p.ws();
    match p.s.get(p.at) {
        Some(b'"') => p.string().map(Value::Text),
        Some(b't') if p.s[p.at..].starts_with(b"true") => {
            p.at += 4;
            Ok(Value::Bool(true))
        }
        Some(b'f') if p.s[p.at..].starts_with(b"false") => {
            p.at += 5;
            Ok(Value::Bool(false))
        }
        Some(b'-' | b'0'..=b'9') => {
            let neg = p.s[p.at] == b'-';
            if neg {
                p.at += 1;
            }
            let start = p.at;
            let mut v: i64 = 0;
            while let Some(d @ b'0'..=b'9') = p.s.get(p.at).copied() {
                v = v.saturating_mul(10).saturating_add((d - b'0') as i64);
                p.at += 1;
            }
            if p.at == start {
                return Err(Bad(p.at));
            }
            Ok(Value::Number(if neg { -v } else { v }))
        }
        _ => Err(Bad(p.at)),
    }
}

/// Reads a theme file over `theme` (keys it lacks stay as they are).
pub fn read(text: &[u8], theme: &mut Theme) -> Result<Read, Bad> {
    let mut p = P { s: text, at: 0 };
    let mut r = Read::default();
    if !p.eat(b'{') {
        return Err(Bad(p.at));
    }
    if p.eat(b'}') {
        return Ok(r);
    }
    loop {
        let key = p.string()?;
        if !p.eat(b':') {
            return Err(Bad(p.at));
        }
        p.ws();
        let at = p.at;
        let v = value(&mut p)?;
        let known = match (key, v) {
            ("name", Value::Text(t)) => {
                theme.set_name(t);
                true
            }
            ("border", Value::Number(n)) if (0..=8).contains(&n) => {
                theme.border = n as i32;
                true
            }
            ("bevel", Value::Bool(b)) => {
                theme.bevel = b;
                true
            }
            (k, Value::Text(t)) if FONT_KEYS.iter().any(|f| f.0 == k) => {
                let (_, at_bit, list) = FONT_KEYS[FONT_KEYS.iter().position(|f| f.0 == k).unwrap_or(0)];
                let (font, size) = crate::smooth::parse_in(list, t).ok_or(Bad(at))?;
                theme.fonts = theme.fonts & !(0xFF << at_bit) | (font | (size as u64) << 4) << at_bit;
                true
            }
            (k, Value::Text(t)) if COLOUR_KEYS.contains(&k) => {
                let i = COLOUR_KEYS.iter().position(|c| *c == k).unwrap_or(0);
                theme.colours[i] = parse_colour(t).ok_or(Bad(at))?;
                true
            }
            (k, _) if k == "name" || k == "border" || k == "bevel" || COLOUR_KEYS.contains(&k) => {
                return Err(Bad(at));
            }
            _ => false,
        };
        if known {
            r.set += 1;
        } else {
            r.unknown += 1;
        }
        if p.eat(b',') {
            continue;
        }
        if p.eat(b'}') {
            return Ok(r);
        }
        return Err(Bad(p.at));
    }
}

/// Writes `theme` as a theme file into `out`; returns the length (the
/// text is cut if `out` is too small; 700 bytes always do).
pub fn write(theme: &Theme, out: &mut [u8]) -> usize {
    struct W<'a> {
        out: &'a mut [u8],
        n: usize,
    }
    impl W<'_> {
        fn s(&mut self, s: &str) {
            for b in s.bytes() {
                if self.n < self.out.len() {
                    self.out[self.n] = b;
                    self.n += 1;
                }
            }
        }
        fn hex(&mut self, v: u32) {
            const H: &[u8; 16] = b"0123456789ABCDEF";
            self.s("\"#");
            for k in (0..6).rev() {
                let d = H[(v >> (4 * k) & 15) as usize];
                self.s(core::str::from_utf8(&[d]).unwrap_or("0"));
            }
            self.s("\"");
        }
    }
    let mut w = W { out, n: 0 };
    w.s("{\n  \"name\": \"");
    w.s(theme.name());
    w.s("\",\n");
    for (k, key) in COLOUR_KEYS.iter().enumerate() {
        w.s("  \"");
        w.s(key);
        w.s("\": ");
        w.hex(theme.colours[k]);
        w.s(",\n");
    }
    w.s("  \"border\": ");
    let mut d = [0u8; 4];
    let n = crate::kit::decimal(theme.border.max(0) as u64, &mut d);
    w.s(core::str::from_utf8(&d[..n]).unwrap_or("1"));
    w.s(",\n  \"bevel\": ");
    w.s(if theme.bevel { "true" } else { "false" });
    for (key, at, list) in FONT_KEYS {
        let v = theme.fonts >> at & 0xFF;
        if let Some(f) = list.get((v & 15) as usize) {
            w.s(",\n  \"");
            w.s(key);
            w.s("\": \"");
            w.s(f.0);
            if v >> 4 > 0 {
                w.s(" ");
                let n = crate::kit::decimal(v >> 4, &mut d);
                w.s(core::str::from_utf8(&d[..n]).unwrap_or("10"));
            }
            w.s("\"");
        }
    }
    w.s("\n}\n");
    w.n
}
