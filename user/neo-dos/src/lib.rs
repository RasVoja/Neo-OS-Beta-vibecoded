//! neo-dos.library (alias dos.library): what every Neo program needs to
//! read a command line the Neo DOS way (step 859, docs/WIZARDS.md).
//!
//! - **Template arguments** (`ReadArgs`): a program says what it takes in
//!   one line, `NAME/A,LEVEL/K,PRETEND=PROBA/S,COUNT/N,FILES/M`, and gets
//!   the words sorted out, with the same errors in every program.
//!   `/A` always needed, `/K` only with its keyword (`LEVEL=x` or
//!   `LEVEL x`), `/S` a switch, `/N` a number, `/M` the rest of the words;
//!   `=` gives a second name (Serbian). `COMMAND ?` shows the template.
//! - **Patterns**: `#?` any letters, `?` one letter, `#x` any number of x,
//!   `(a|b)` either, `~` not; `*` as on other systems. Capital and small
//!   letters are the same.
//! - **Paths**: the volume, the folder and the file part of a name.
//! - **Errors**: one text per error, in Serbian and English, numbered as
//!   in AmigaDOS where it had the same one.
//!
//! Library-shaped (option C): a static crate now, `LIBS:neo-dos.library`
//! after Genode. No memory allocator, no state.
//!
//! Inspired by: dos.library (AmigaOS 1.0, 1985), `ReadArgs()` and
//! `MatchPattern()` (AmigaOS 2.0, 1990), `Fault()` (AmigaOS 2.0, 1990).

#![cfg_attr(not(test), no_std)]

pub const NAME: &str = "neo-dos.library";
pub const ALIAS: &str = "dos.library";
pub const VERSION: &str = "0.1";

/// The errors every program says the same way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    /// 116: a /A argument is missing.
    Required,
    /// 118: more words than the template takes.
    TooMany,
    /// 115: a /N argument is not a number.
    BadNumber,
    /// 114: a /K keyword with nothing after it.
    NoValue,
    /// 205: no such file or folder.
    NotFound,
    /// 120: the line is too long.
    TooLong,
}

impl Fault {
    /// The AmigaDOS number of the same error.
    pub fn number(self) -> u32 {
        match self {
            Fault::Required => 116,
            Fault::TooMany => 118,
            Fault::BadNumber => 115,
            Fault::NoValue => 114,
            Fault::NotFound => 205,
            Fault::TooLong => 120,
        }
    }

    /// What to say: (Serbian, English).
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            Fault::Required => ("nedostaje obavezan argument", "required argument missing"),
            Fault::TooMany => ("previše argumenata", "too many arguments"),
            Fault::BadNumber => ("to nije broj", "not a number"),
            Fault::NoValue => ("posle ključne reči nema vrednosti", "keyword needs a value"),
            Fault::NotFound => ("nema takvog fajla ili fascikle", "object not found"),
            Fault::TooLong => ("predugačak red", "line too long"),
        }
    }
}

/// How many arguments a template may have.
pub const MAX: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Plain,
    Key,
    Switch,
    Number,
    Multi,
}

#[derive(Clone, Copy, Debug)]
struct Item<'t> {
    names: &'t str,
    kind: Kind,
    required: bool,
}

fn item(spec: &str) -> Item<'_> {
    let mut parts = spec.split('/');
    let names = parts.next().unwrap_or("").trim();
    let mut it = Item { names, kind: Kind::Plain, required: false };
    for f in parts {
        match f.trim().to_ascii_uppercase_byte() {
            b'A' => it.required = true,
            b'K' => it.kind = Kind::Key,
            b'S' => it.kind = Kind::Switch,
            b'N' => it.kind = Kind::Number,
            b'M' => it.kind = Kind::Multi,
            _ => {}
        }
    }
    it
}

trait FirstByte {
    fn to_ascii_uppercase_byte(&self) -> u8;
}

impl FirstByte for str {
    fn to_ascii_uppercase_byte(&self) -> u8 {
        self.bytes().next().unwrap_or(0).to_ascii_uppercase()
    }
}

impl Item<'_> {
    fn named(&self, word: &str) -> bool {
        self.names.split('=').any(|n| n.eq_ignore_ascii_case(word))
    }
}

/// The answers of `read_args`: one per template item.
#[derive(Clone, Copy, Debug)]
pub struct Args<'l, 't> {
    template: &'t str,
    values: [Option<&'l str>; MAX],
    count: usize,
}

impl<'l, 't> Args<'l, 't> {
    fn index(&self, name: &str) -> Option<usize> {
        self.template.split(',').take(self.count).position(|s| item(s).named(name))
    }

    /// The text given for `name` (any of its names), if any.
    pub fn get(&self, name: &str) -> Option<&'l str> {
        self.index(name).and_then(|i| self.values[i])
    }

    /// Whether a /S switch was given.
    pub fn switch(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// A /N number.
    pub fn number(&self, name: &str) -> Option<u64> {
        self.get(name).and_then(|v| v.parse().ok())
    }
}

/// An error with the template item it is about.
#[derive(Clone, Copy, Debug)]
pub struct Error<'t> {
    pub fault: Fault,
    /// The argument's name (empty when not about one).
    pub name: &'t str,
}

/// Sorts out `line` by `template` (`ReadArgs`).
pub fn read_args<'l, 't>(template: &'t str, line: &'l str) -> Result<Args<'l, 't>, Error<'t>> {
    let items = || template.split(',').map(item).take(MAX);
    let count = items().count();
    let mut a = Args { template, values: [None; MAX], count };
    let mut rest = line.trim();
    while !rest.is_empty() {
        // One word (quotes keep spaces in it).
        let (word, after) = next_word(rest);
        rest = after;
        // KEY=value or KEY value for keywords, KEY for switches.
        let (key, inline) = match word.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (word, None),
        };
        if let Some(i) = items().position(|it| it.kind != Kind::Plain && it.kind != Kind::Multi && it.named(key)) {
            let it = items().nth(i).unwrap_or(Item { names: "", kind: Kind::Plain, required: false });
            if it.kind == Kind::Switch {
                a.values[i] = Some(key);
                continue;
            }
            let value = match inline {
                Some(v) if !v.is_empty() => v,
                _ => {
                    let (v, after) = next_word(rest);
                    if v.is_empty() {
                        return Err(Error { fault: Fault::NoValue, name: it.name_static(template, i) });
                    }
                    rest = after;
                    v
                }
            };
            a.values[i] = Some(value.trim_matches('"'));
            continue;
        }
        // A plain word: the first free plain (or number, or multi) item.
        match items()
            .enumerate()
            .position(|(i, it)| a.values[i].is_none() && matches!(it.kind, Kind::Plain | Kind::Number | Kind::Multi))
        {
            Some(i) => {
                let it = items().nth(i).unwrap_or(Item { names: "", kind: Kind::Plain, required: false });
                if it.kind == Kind::Multi {
                    // The rest of the line, from this word on.
                    let start = word.as_ptr() as usize - line.as_ptr() as usize;
                    let all = line.get(start..).unwrap_or("").trim();
                    a.values[i] = Some(all);
                    rest = "";
                } else {
                    a.values[i] = Some(word.trim_matches('"'));
                }
            }
            None => return Err(Error { fault: Fault::TooMany, name: "" }),
        }
    }
    for (i, it) in items().enumerate() {
        if it.required && a.values[i].is_none() {
            return Err(Error { fault: Fault::Required, name: name_at(template, i) });
        }
        if it.kind == Kind::Number && a.values[i].is_some_and(|v| v.parse::<u64>().is_err()) {
            return Err(Error { fault: Fault::BadNumber, name: name_at(template, i) });
        }
    }
    Ok(a)
}

fn name_at(template: &str, i: usize) -> &str {
    template.split(',').nth(i).and_then(|s| s.split('/').next()).and_then(|n| n.split('=').next()).unwrap_or("").trim()
}

impl Item<'_> {
    fn name_static<'t>(&self, template: &'t str, i: usize) -> &'t str {
        name_at(template, i)
    }
}

/// The next word of a line and what is after it; a word in quotes keeps
/// its spaces.
pub fn next_word(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    let mut quoted = false;
    for (i, c) in s.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ' ' if !quoted => return (&s[..i], s[i..].trim_start()),
            _ => {}
        }
    }
    (s, "")
}

/// Whether `name` fits the pattern (`MatchPattern`, case ignored).
pub fn matches(pattern: &str, name: &str) -> bool {
    if let Some(p) = pattern.strip_prefix('~') {
        return !matches(p, name);
    }
    m(pattern.as_bytes(), name.as_bytes())
}

fn m(p: &[u8], n: &[u8]) -> bool {
    match p.split_first() {
        None => n.is_empty(),
        Some((b'*', rest)) => (0..=n.len()).any(|i| m(rest, &n[i..])),
        Some((b'#', rest)) => {
            // #x: any number of x (x a letter, ? or a group).
            let (one, after) = unit(rest);
            let mut at = 0usize;
            loop {
                if m(after, &n[at..]) {
                    return true;
                }
                match (1..=n.len() - at).find(|&k| m(one, &n[at..at + k])) {
                    Some(k) => at += k,
                    None => return false,
                }
            }
        }
        Some((b'?', rest)) => {
            // One letter, also a whole UTF-8 one.
            let k = char_len(n);
            k > 0 && m(rest, &n[k..])
        }
        Some((b'(', _)) => {
            let (group, after) = unit(p);
            let inner = &group[1..group.len().saturating_sub(1).max(1)];
            inner.split(|&b| b == b'|').any(|alt| (0..=n.len()).any(|k| m(alt, &n[..k]) && m(after, &n[k..])))
        }
        Some((b'[', _)) => {
            // A class (step 245): [abc], [a-z], [~0-9] for "not".
            let (class, after) = unit(p);
            let k = char_len(n);
            k > 0 && in_class(&class[1..class.len().saturating_sub(1).max(1)], &n[..k]) && m(after, &n[k..])
        }
        // `%` is nothing (AmigaDOS), `'` takes the next letter as it is.
        Some((b'%', rest)) => m(rest, n),
        Some((b'\'', rest)) if !rest.is_empty() => {
            n.first().is_some_and(|c| c.eq_ignore_ascii_case(&rest[0])) && m(&rest[1..], &n[1..])
        }
        Some((&b, rest)) => n.first().is_some_and(|c| c.eq_ignore_ascii_case(&b)) && m(rest, &n[1..]),
    }
}

/// Whether one letter is in a class's inside (`abc`, `a-z`, `~0-9`).
fn in_class(class: &[u8], letter: &[u8]) -> bool {
    let (not, class) = match class.split_first() {
        Some((b'~', rest)) => (true, rest),
        _ => (false, class),
    };
    let c = if letter.len() == 1 { letter[0].to_ascii_lowercase() } else { 0 };
    let mut hit = false;
    let mut i = 0;
    while i < class.len() {
        if i + 2 < class.len() && class[i + 1] == b'-' {
            let (a, b) = (class[i].to_ascii_lowercase(), class[i + 2].to_ascii_lowercase());
            hit |= c != 0 && a <= c && c <= b;
            i += 3;
        } else {
            hit |= c != 0 && class[i].to_ascii_lowercase() == c;
            i += 1;
        }
    }
    hit != not
}

/// The length of the first UTF-8 letter of `n` (0 when empty).
fn char_len(n: &[u8]) -> usize {
    let len = match n.first() {
        None => return 0,
        Some(&b) if b >= 0xF0 => 4,
        Some(&b) if b >= 0xE0 => 3,
        Some(&b) if b >= 0xC0 => 2,
        _ => 1,
    };
    len.min(n.len())
}

/// The first unit of a pattern: a group `( … )`, `?`, or one byte; and
/// what follows it.
fn unit(p: &[u8]) -> (&[u8], &[u8]) {
    if p.first() == Some(&b'(') {
        let mut depth = 0;
        for (i, &b) in p.iter().enumerate() {
            match b {
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return (&p[..=i], &p[i + 1..]);
                    }
                }
                _ => {}
            }
        }
        return (p, &[]);
    }
    if p.first() == Some(&b'[') {
        if let Some(e) = p.iter().position(|&b| b == b']') {
            return (&p[..=e], &p[e + 1..]);
        }
    }
    let len = if p.first() == Some(&b'\'') { 2 } else { 1 }.min(p.len());
    (&p[..len], &p[len..])
}

/// Whether a word has pattern letters in it.
pub fn is_pattern(word: &str) -> bool {
    word.contains(['#', '?', '*', '(', '~', '['])
}

/// The volume of a name (`DH0` of `DH0:guides/x`), if it has one.
pub fn volume(path: &str) -> Option<&str> {
    path.split_once(':').map(|(v, _)| v)
}

/// The file part (`FilePart`): `x.guide` of `DH0:guides/x.guide`.
pub fn file_part(path: &str) -> &str {
    let after = path.rsplit_once(':').map_or(path, |(_, p)| p);
    after.rsplit_once('/').map_or(after, |(_, f)| f)
}

/// The folder part (`PathPart`): `DH0:guides/` of `DH0:guides/x.guide`.
pub fn path_part(path: &str) -> &str {
    &path[..path.len() - file_part(path).len()]
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn patterns() {
        assert!(matches("#?.wav", "Pesma.WAV"));
        assert!(matches("~(#?.info)", "pesma.wav"));
        assert!(!matches("~(#?.info)", "disk.info"));
        assert!(matches("[a-c]#?", "beat.wav"));
        assert!(!matches("[~a-c]#?", "beat.wav"));
        assert!(matches("r(i|a)tam8-#[a-z].wav", "ritam8-kick.wav"));
        assert!(matches("a'?b", "a?b"));
        assert!(!matches("a'?b", "axb"));
        assert!(matches("x%y", "xy"));
        assert!(matches("*.wav", "a.wav"));
        assert!(matches("#[0-9]", "2026"));
        assert!(!matches("#[0-9]", "20x6"));
    }
}
