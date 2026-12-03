//! The desk's language (step 372): both (Serbian and English side by
//! side, as before), English, Serbian in Latin, or Serbian in Cyrillic.
//!
//! Every word on the desk is written as a pair, Serbian (Latin) and
//! English. Cyrillic is not a third copy: it is made from the Latin by
//! transliteration, letter for letter, as Serbian allows (lj, nj and dž are
//! one letter each). Words that are not Serbian stay as they are: commands
//! and names in capitals (DOS, ICE, HELP), words with q, w, x or y,
//! numbers, keys (Win+L) and files.
//!
//! The language is chosen by a click on the Bar's time, in the Neo menu,
//! or with `SETENV SAVE lang en|sr|cyr|both` in Neo DOS, which keeps it.
//! Inspired by: Locale (AmigaOS 2.1, 1992), the language switch next to the
//! clock (Windows 2000), Serbian's two scripts on equal terms.

use core::sync::atomic::{AtomicU64, Ordering};
use neo_gfx::Canvas as Screen;

pub const BOTH: u64 = 0;
pub const EN: u64 = 1;
pub const SR: u64 = 2;
pub const CYR: u64 = 3;
pub const LANGS: u64 = 4;

static LANG: AtomicU64 = AtomicU64::new(BOTH);

pub fn get() -> u64 {
    LANG.load(Ordering::Relaxed)
}

pub fn set(lang: u64) {
    LANG.store(if lang < LANGS { lang } else { BOTH }, Ordering::Relaxed);
}

pub fn next() -> u64 {
    (get() + 1) % LANGS
}

/// The word Neo DOS keeps in ENVARC:lang.
pub fn word(lang: u64) -> &'static str {
    ["both", "en", "sr", "cyr"][(lang % LANGS) as usize]
}

/// The language's name, as the Neo menu and Dijana say it (in Latin; the
/// Cyrillic one is transliterated when it is drawn).
pub fn name(lang: u64) -> (&'static str, &'static str) {
    [
        ("srpski i engleski", "Serbian and English"),
        ("engleski", "English"),
        ("srpski, latinica", "Serbian, Latin"),
        ("srpski, ćirilica", "Serbian, Cyrillic"),
    ][(lang % LANGS) as usize]
}

/// Short name for the Neo menu item.
pub fn short(lang: u64) -> &'static str {
    ["SR · EN", "EN", "SR", "СР"][(lang % LANGS) as usize]
}

/// A short text, built in place (the desk has no heap for words).
pub struct Txt {
    buf: [u8; 240],
    len: usize,
}

impl Txt {
    pub fn new() -> Self {
        Txt { buf: [0; 240], len: 0 }
    }
    pub fn push(&mut self, s: &str) {
        let n = s.len().min(self.buf.len() - self.len);
        // Never cut a letter in two.
        let mut n = n;
        while n > 0 && !s.is_char_boundary(n) {
            n -= 1;
        }
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
    }
    fn push_char(&mut self, c: char) {
        let mut b = [0u8; 4];
        self.push(c.encode_utf8(&mut b));
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

/// Serbian Latin to Cyrillic, word by word (see the top of this file).
pub fn cyr(latin: &str) -> Txt {
    let mut out = Txt::new();
    let mut rest = latin;
    while !rest.is_empty() {
        let end = rest.find(' ').map_or(rest.len(), |i| i + 1);
        let (w, more) = rest.split_at(end);
        if keep_latin(w) {
            out.push(w);
        } else {
            word_to_cyr(w, &mut out);
        }
        rest = more;
    }
    out
}

fn keep_latin(w: &str) -> bool {
    let caps = w.chars().filter(|c| c.is_ascii_uppercase()).count();
    caps >= 2
        || w.chars().any(|c| matches!(c.to_ascii_lowercase(), 'q' | 'w' | 'x' | 'y') || c.is_ascii_digit())
        || w.contains(['+', '/', '_', '\\', '@'])
        || w.trim_end_matches([' ', '.', ',', '!', '?', ':', ';', ')']).contains('.')
}

fn word_to_cyr(w: &str, out: &mut Txt) {
    let chars: [char; 64] = {
        let mut a = ['\0'; 64];
        for (i, c) in w.chars().take(64).enumerate() {
            a[i] = c;
        }
        a
    };
    let n = w.chars().count().min(64);
    let mut i = 0;
    while i < n {
        let (c, d) = (chars[i], if i + 1 < n { chars[i + 1] } else { '\0' });
        let pair = match (c, d.to_ascii_lowercase()) {
            ('l', 'j') => Some('љ'),
            ('L', 'j') => Some('Љ'),
            ('n', 'j') => Some('њ'),
            ('N', 'j') => Some('Њ'),
            ('d', 'ž') => Some('џ'),
            ('D', 'ž') => Some('Џ'),
            _ => None,
        };
        // "DŽ" and "LJ" in capitals: the second letter is a capital too.
        let pair = pair.or(match (c, d) {
            ('D', 'Ž') => Some('Џ'),
            _ => None,
        });
        if let Some(p) = pair {
            out.push_char(p);
            i += 2;
            continue;
        }
        out.push_char(letter(c));
        i += 1;
    }
}

fn letter(c: char) -> char {
    const MAP: [(char, char); 27] = [
        ('a', 'а'),
        ('b', 'б'),
        ('c', 'ц'),
        ('č', 'ч'),
        ('ć', 'ћ'),
        ('d', 'д'),
        ('đ', 'ђ'),
        ('e', 'е'),
        ('f', 'ф'),
        ('g', 'г'),
        ('h', 'х'),
        ('i', 'и'),
        ('j', 'ј'),
        ('k', 'к'),
        ('l', 'л'),
        ('m', 'м'),
        ('n', 'н'),
        ('o', 'о'),
        ('p', 'п'),
        ('r', 'р'),
        ('s', 'с'),
        ('š', 'ш'),
        ('t', 'т'),
        ('u', 'у'),
        ('v', 'в'),
        ('z', 'з'),
        ('ž', 'ж'),
    ];
    let lower = match c {
        'Č' => 'č',
        'Ć' => 'ć',
        'Đ' => 'đ',
        'Š' => 'š',
        'Ž' => 'ž',
        _ => c.to_ascii_lowercase(),
    };
    let Some(&(_, cy)) = MAP.iter().find(|(l, _)| *l == lower) else { return c };
    if lower == c {
        cy
    } else {
        upper(cy)
    }
}

fn upper(c: char) -> char {
    // Cyrillic capitals: а-я are 0x20 below, the Serbian letters ђ ј љ њ ћ
    // џ (and ѕ) 0x50 below.
    let u = c as u32;
    let cap = match u {
        0x430..=0x44F => u - 0x20,
        0x450..=0x45F => u - 0x50,
        _ => u,
    };
    char::from_u32(cap).unwrap_or(c)
}

/// The words of a pair in the language now: "sr · en" for both.
pub fn pick(sr: &str, en: &str) -> Txt {
    let mut t = Txt::new();
    match get() {
        EN => t.push(en),
        SR => t.push(sr),
        CYR => return cyr(sr),
        _ => {
            t.push(sr);
            t.push(" · ");
            t.push(en);
        }
    }
    t
}

/// For short names with room for one word (the Bar, a tile): Serbian in
/// BOTH, as before.
pub fn pick_one(sr: &str, en: &str) -> Txt {
    if get() == BOTH {
        let mut t = Txt::new();
        t.push(sr);
        t
    } else {
        pick(sr, en)
    }
}

/// A text written "sr · en" (window titles, tile names): split at its
/// first " · " and picked. Text without one is shown as it is.
pub fn pick_joined(text: &str) -> Txt {
    match text.split_once(" · ") {
        Some((sr, en)) if get() != BOTH => pick(sr, en),
        _ => {
            let mut t = Txt::new();
            t.push(text);
            t
        }
    }
}

/// One side of a pair, for places that draw it themselves (Dijana's two
/// lines, the tour's two blocks): None in BOTH.
pub fn one(sr: &str, en: &str) -> Option<Txt> {
    (get() != BOTH).then(|| pick(sr, en))
}

/// Draws a pair: in both languages the Serbian in `ink` and " · English"
/// in `muted`; otherwise the one language in `ink`. Returns the x after it.
pub fn draw(s: &Screen, x: i32, y: i32, (sr, en): (&str, &str), ink: u32, muted: u32) -> i32 {
    if get() == BOTH {
        let after = s.text(x, y, sr, 1, ink);
        let after = s.text(after, y, " · ", 1, muted);
        s.text(after, y, en, 1, muted)
    } else {
        s.text(x, y, pick(sr, en).as_str(), 1, ink)
    }
}
