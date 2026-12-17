//! neo-locale.library (alias locale.library): Serbian Latin, Serbian
//! Cyrillic and English for every Neo program (step 863, docs/WIZARDS.md).
//!
//! - **Plural forms**: Serbian has three (1 fajl, 2 fajla, 5 fajlova; 21
//!   fajl, 12 fajlova), English two.
//! - **Grammatical cases** of program names and nouns that end in a
//!   consonant or in -a (NeoFilm, NeoFilma, NeoFilmu...; Dijana, Dijane,
//!   Dijani...), so a sentence can say *u NeoFilmu* without a table per
//!   word.
//! - **Dates** the way each language writes them: *17. decembar 2026.*,
//!   *17. децембар 2026.*, *17 December 2026*, with the day of the week.
//! - **Catalogs**: `key = Serbian | English` lines, looked up by key, the
//!   Cyrillic made from the Latin by the caller's transliteration.
//!
//! Library-shaped (option C): a static crate now, `LIBS:neo-locale.library`
//! after Genode. No state, no memory allocator. The Language SDK (1.1)
//! sits on it.
//!
//! Inspired by: locale.library and catalogs (AmigaOS 2.1, 1992), gettext
//! plural forms (GNU, 1995), CLDR (Unicode, 2003).

#![cfg_attr(not(test), no_std)]

pub mod charset;

pub const NAME: &str = "neo-locale.library";
pub const ALIAS: &str = "locale.library";
pub const VERSION: &str = "0.1";

/// Which plural form a number takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plural {
    One,
    Few,
    Many,
}

/// The Serbian plural form of `n` (also Croatian, Bosnian, Montenegrin).
pub fn plural_sr(n: u64) -> Plural {
    let (d, h) = (n % 10, n % 100);
    if d == 1 && h != 11 {
        Plural::One
    } else if (2..=4).contains(&d) && !(12..=14).contains(&h) {
        Plural::Few
    } else {
        Plural::Many
    }
}

/// The English plural form of `n`.
pub fn plural_en(n: u64) -> Plural {
    if n == 1 {
        Plural::One
    } else {
        Plural::Many
    }
}

/// The word for `n` in Serbian: `pick_sr(5, "fajl", "fajla", "fajlova")`.
pub fn pick_sr<'a>(n: u64, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match plural_sr(n) {
        Plural::One => one,
        Plural::Few => few,
        Plural::Many => many,
    }
}

/// The seven Serbian cases.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Vocative,
    Instrumental,
    Locative,
}

impl Case {
    pub const ALL: [Case; 7] = [
        Case::Nominative,
        Case::Genitive,
        Case::Dative,
        Case::Accusative,
        Case::Vocative,
        Case::Instrumental,
        Case::Locative,
    ];

    /// The case's name and its question, in Serbian.
    pub fn name_sr(self) -> (&'static str, &'static str) {
        match self {
            Case::Nominative => ("nominativ", "ko, šta"),
            Case::Genitive => ("genitiv", "od koga, od čega"),
            Case::Dative => ("dativ", "kome, čemu"),
            Case::Accusative => ("akuzativ", "koga, šta"),
            Case::Vocative => ("vokativ", "hej"),
            Case::Instrumental => ("instrumental", "s kim, s čim"),
            Case::Locative => ("lokativ", "o kome, o čemu"),
        }
    }
}

/// A word in a case, built in `out`; returns it. Rules for the common
/// shapes: a masculine thing ending in a consonant (NeoFilm, Quill,
/// Gramofon: *things*, so the accusative equals the nominative), and a
/// feminine word ending in -a (Dijana, Traka). Other words come back as
/// they are. Latin letters in, Latin out.
pub fn case<'o>(word: &str, c: Case, out: &'o mut [u8; 64]) -> &'o str {
    let mut w = Out { out, n: 0 };
    let last = word.chars().last().unwrap_or(' ');
    let vowel = "aeiouAEIOU".contains(last);
    if let Some(stem) = word.strip_suffix('a').filter(|s| !s.is_empty()) {
        // Feminine -a: Dijana, Dijane, Dijani, Dijanu, Dijana, Dijanom, Dijani.
        let end = match c {
            Case::Nominative | Case::Vocative => "a",
            Case::Genitive => "e",
            Case::Dative | Case::Locative => "i",
            Case::Accusative => "u",
            Case::Instrumental => "om",
        };
        w.push(stem);
        w.push(end);
    } else if !vowel && last.is_alphabetic() {
        // Masculine consonant: NeoFilm, NeoFilma, NeoFilmu, NeoFilm,
        // NeoFilme, NeoFilmom (after a soft consonant -em), NeoFilmu.
        let soft = matches!(last, 'j' | 'č' | 'ć' | 'š' | 'ž' | 'đ') || word.ends_with("lj") || word.ends_with("nj");
        let end = match c {
            Case::Nominative | Case::Accusative => "",
            Case::Genitive => "a",
            Case::Dative | Case::Locative => "u",
            Case::Vocative => "e",
            Case::Instrumental if soft => "em",
            Case::Instrumental => "om",
        };
        w.push(word);
        w.push(end);
    } else {
        w.push(word);
    }
    let n = w.n;
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

const MONTHS_SR: [&str; 12] = [
    "januar",
    "februar",
    "mart",
    "april",
    "maj",
    "jun",
    "jul",
    "avgust",
    "septembar",
    "oktobar",
    "novembar",
    "decembar",
];
const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS_SR: [&str; 7] = ["ponedeljak", "utorak", "sreda", "četvrtak", "petak", "subota", "nedelja"];
const DAYS_EN: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// The day of the week of a date, 0 Monday (Zeller's rule, Gregorian).
pub fn weekday(year: u64, month: u64, day: u64) -> usize {
    let (y, m) = if month < 3 { (year - 1, month + 12) } else { (year, month) };
    let k = y % 100;
    let j = y / 100;
    let h = (day + 13 * (m + 1) / 5 + k + k / 4 + j / 4 + 5 * j) % 7;
    // h: 0 Saturday, 1 Sunday, 2 Monday...
    ((h + 5) % 7) as usize
}

/// A date in words: `serbian` true for *četvrtak, 17. decembar 2026.*,
/// false for *Thursday, 17 December 2026*.
pub fn date<'o>(year: u64, month: u64, day: u64, serbian: bool, out: &'o mut [u8; 64]) -> &'o str {
    let mut w = Out { out, n: 0 };
    let m = (month.clamp(1, 12) - 1) as usize;
    let wd = weekday(year, month, day);
    let mut num = [0u8; 20];
    if serbian {
        w.push(DAYS_SR[wd]);
        w.push(", ");
        w.push(dec(day, &mut num));
        w.push(". ");
        w.push(MONTHS_SR[m]);
        w.push(" ");
        w.push(dec(year, &mut num));
        w.push(".");
    } else {
        w.push(DAYS_EN[wd]);
        w.push(", ");
        w.push(dec(day, &mut num));
        w.push(" ");
        w.push(MONTHS_EN[m]);
        w.push(" ");
        w.push(dec(year, &mut num));
    }
    let n = w.n;
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

fn dec(mut v: u64, buf: &mut [u8; 20]) -> &str {
    let mut i = 20;
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

/// Looks a key up in a catalog (`key = Serbian | English` lines; `#`
/// comments): (Serbian, English).
pub fn lookup<'c>(catalog: &'c str, key: &str) -> Option<(&'c str, &'c str)> {
    catalog.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        if l.trim_start().starts_with('#') || !k.trim().eq_ignore_ascii_case(key) {
            return None;
        }
        let (sr, en) = v.split_once('|').unwrap_or((v, v));
        Some((sr.trim(), en.trim()))
    })
}

struct Out<'b> {
    out: &'b mut [u8],
    n: usize,
}

impl Out<'_> {
    fn push(&mut self, s: &str) {
        let room = self.out.len() - self.n;
        let mut k = s.len().min(room);
        while k > 0 && !s.is_char_boundary(k) {
            k -= 1;
        }
        self.out[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
    }
}
