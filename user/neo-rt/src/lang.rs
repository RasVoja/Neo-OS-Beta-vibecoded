//! Serbian Latin to Cyrillic, shared by the desk and Neo DOS (steps 372
//! and 373). Serbian writes the same words in both scripts, letter for
//! letter (lj, nj and dž are one letter each), so the Cyrillic is made from
//! the Latin. Words that are not Serbian stay as they are: commands and
//! names in capitals (DOS, ICE, HELP), words with q, w, x or y, numbers,
//! keys (Win+L) and files.

/// A short text, built in place (the desk has no heap for words).
#[derive(Clone, Copy)]
pub struct Txt {
    buf: [u8; 240],
    len: usize,
}

impl Txt {
    pub const fn new() -> Self {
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

impl core::fmt::Write for Txt {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.push(s);
        Ok(())
    }
}

impl core::fmt::Display for Txt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.write_str(self.as_str())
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

/// Keys keep the names printed on them (Home, Esc), in every script.
const KEYS: [&str; 11] = ["Alt", "Ctrl", "Delete", "End", "Enter", "Esc", "Home", "Shift", "Tab", "Win", "Backspace"];

fn keep_latin(w: &str) -> bool {
    let caps = w.chars().filter(|c| c.is_ascii_uppercase()).count();
    let bare = w.trim_end_matches([' ', '.', ',', '!', '?', ':', ';', ')']);
    caps >= 2
        || w.chars().any(|c| matches!(c.to_ascii_lowercase(), 'q' | 'w' | 'x' | 'y') || c.is_ascii_digit())
        || w.contains(['+', '/', '_', '\\', '@', '*', '|', '$'])
        || bare.contains('.')
        || KEYS.contains(&bare.trim_start_matches('('))
        // One capital letter alone is a key to press (A, N) or a name (T:);
        // "E," starting a sentence is Serbian.
        || matches!(w.trim_end().as_bytes(), [b'A'..=b'Z'] | [b'A'..=b'Z', b':'])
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
