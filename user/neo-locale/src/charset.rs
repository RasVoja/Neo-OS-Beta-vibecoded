//! Character sets for CHARSETCONVERT (step 248): old Serbian and
//! Yugoslav texts in Windows, DOS, ISO and YUSCII code pages to UTF-8 and
//! back. Single-byte tables map 0x80 to 0xFF; 0x00 to 0x7F is ASCII
//! (YUSCII changes ten ASCII signs into letters).
//!
//! Inspired by: CharsetConvert (MorphOS 3, 2010s), iconv (Unix, 1990s),
//! YUSCII (JUS I.B1.002, Yugoslavia, 1980s).

/// A character set Neo can read and write.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Charset {
    Utf8,
    Cp1250,
    Cp1251,
    Iso8859_2,
    Iso8859_5,
    Cp852,
    Cp855,
    /// YUSCII Latin (7-bit, JUS I.B1.002).
    Yuscii,
    /// YUSCII Cyrillic (7-bit, JUS I.B1.003).
    YusciiCyr,
    /// The Mac's Central European (no đ in it) and Cyrillic sets.
    MacCe,
    MacCyr,
    /// Windows' West European set; Neo meets it as a wrong reading.
    Cp1252,
}

/// Every set, UTF-8 first.
pub const SETS: [Charset; 12] = [
    Charset::Utf8,
    Charset::Cp1250,
    Charset::Cp1251,
    Charset::Iso8859_2,
    Charset::Iso8859_5,
    Charset::Cp852,
    Charset::Cp855,
    Charset::MacCe,
    Charset::MacCyr,
    Charset::Yuscii,
    Charset::YusciiCyr,
    Charset::Cp1252,
];

/// Names, as typed, for every set.
pub const NAMES: [(&str, Charset); 22] = [
    ("utf8", Charset::Utf8),
    ("utf-8", Charset::Utf8),
    ("cp1250", Charset::Cp1250),
    ("windows-1250", Charset::Cp1250),
    ("cp1251", Charset::Cp1251),
    ("windows-1251", Charset::Cp1251),
    ("iso-8859-2", Charset::Iso8859_2),
    ("latin2", Charset::Iso8859_2),
    ("iso-8859-5", Charset::Iso8859_5),
    ("cp852", Charset::Cp852),
    ("dos-latin2", Charset::Cp852),
    ("cp855", Charset::Cp855),
    ("dos-cyrillic", Charset::Cp855),
    ("yuscii", Charset::Yuscii),
    ("yu", Charset::Yuscii),
    ("jus", Charset::Yuscii),
    ("yuscii-cyr", Charset::YusciiCyr),
    ("yuscii-cir", Charset::YusciiCyr),
    ("macce", Charset::MacCe),
    ("mac-latin2", Charset::MacCe),
    ("maccyrillic", Charset::MacCyr),
    ("cp1252", Charset::Cp1252),
];

/// The set a name stands for (case and `_` do not matter).
pub fn by_name(name: &str) -> Option<Charset> {
    let mut b = [0u8; 16];
    if name.len() > b.len() {
        return None;
    }
    for (i, c) in name.bytes().enumerate() {
        b[i] = if c == b'_' { b'-' } else { c.to_ascii_lowercase() };
    }
    let n = core::str::from_utf8(&b[..name.len()]).ok()?;
    NAMES.iter().find(|(k, _)| *k == n).map(|(_, c)| *c)
}

/// The name Neo shows for a set.
pub fn name(c: Charset) -> &'static str {
    match c {
        Charset::Utf8 => "UTF-8",
        Charset::Cp1250 => "CP1250 (Windows Latin 2)",
        Charset::Cp1251 => "CP1251 (Windows Cyrillic)",
        Charset::Iso8859_2 => "ISO-8859-2 (Latin 2)",
        Charset::Iso8859_5 => "ISO-8859-5 (Cyrillic)",
        Charset::Cp852 => "CP852 (DOS Latin 2)",
        Charset::Cp855 => "CP855 (DOS Cyrillic)",
        Charset::Yuscii => "YUSCII (7-bit)",
        Charset::YusciiCyr => "YUSCII Cyrillic (7-bit)",
        Charset::MacCe => "Mac Central European",
        Charset::MacCyr => "Mac Cyrillic",
        Charset::Cp1252 => "CP1252 (Windows West)",
    }
}

/// YUSCII: the ten ASCII signs that are letters.
const YU: [(u8, char); 10] = [
    (b'@', 'Ž'),
    (b'[', 'Š'),
    (b'\\', 'Đ'),
    (b']', 'Ć'),
    (b'^', 'Č'),
    (b'`', 'ž'),
    (b'{', 'š'),
    (b'|', 'đ'),
    (b'}', 'ć'),
    (b'~', 'č'),
];

/// YUSCII Cyrillic: the letters of the places 0x40 to 0x5E; 0x60 to 0x7E
/// are the same letters, small.
const YU_CYR: [char; 31] = [
    'Ж', 'А', 'Б', 'Ц', 'Д', 'Е', 'Ф', 'Г', 'Х', 'И', 'Ј', 'К', 'Л', 'М', 'Н', 'О', 'П', 'Љ', 'Р', 'С', 'Т', 'У', 'В',
    'Њ', 'Џ', 'Ѕ', 'З', 'Ш', 'Ђ', 'Ћ', 'Ч',
];

/// A Cyrillic capital as its small letter.
fn cyr_small(c: char) -> char {
    let u = c as u32;
    let small = match u {
        0x400..=0x40F => u + 0x50,
        0x410..=0x42F => u + 0x20,
        _ => u,
    };
    char::from_u32(small).unwrap_or(c)
}

fn table(c: Charset) -> Option<&'static [u16; 128]> {
    match c {
        Charset::Cp1250 => Some(&CP1250),
        Charset::Cp1251 => Some(&CP1251),
        Charset::Iso8859_2 => Some(&ISO8859_2),
        Charset::Iso8859_5 => Some(&ISO8859_5),
        Charset::Cp852 => Some(&CP852),
        Charset::Cp855 => Some(&CP855),
        Charset::MacCe => Some(&MACCE),
        Charset::MacCyr => Some(&MACCYR),
        Charset::Cp1252 => Some(&CP1252),
        _ => None,
    }
}

/// One byte of a single-byte set as a character.
pub fn decode_byte(c: Charset, b: u8) -> char {
    if c == Charset::Yuscii {
        return YU.iter().find(|(k, _)| *k == b).map(|(_, ch)| *ch).unwrap_or(b as char);
    }
    if c == Charset::YusciiCyr {
        return match YU_CYR.get((b & 0x1F) as usize) {
            Some(&big) if (0x40..0x60).contains(&b) => big,
            Some(&big) if (0x60..0x80).contains(&b) => cyr_small(big),
            _ => b as char,
        };
    }
    if b < 0x80 {
        return b as char;
    }
    table(c).and_then(|t| char::from_u32(t[(b - 0x80) as usize] as u32)).unwrap_or('\u{FFFD}')
}

/// A character as one byte of a single-byte set, if it has one.
fn encode_char(c: Charset, ch: char) -> Option<u8> {
    if c == Charset::Yuscii {
        if let Some((b, _)) = YU.iter().find(|(_, k)| *k == ch) {
            return Some(*b);
        }
        // The ASCII signs YUSCII took are gone.
        let a = ch as u32;
        return (a < 0x80 && !YU.iter().any(|(b, _)| *b as u32 == a)).then_some(a as u8);
    }
    if c == Charset::YusciiCyr {
        if let Some(i) = YU_CYR.iter().position(|&k| k == ch || cyr_small(k) == ch) {
            return Some(0x40 + i as u8 + if YU_CYR[i] == ch { 0 } else { 0x20 });
        }
        // The Latin letters are gone.
        let a = ch as u32;
        return (a < 0x40 || a == 0x5F || a == 0x7F).then_some(a as u8);
    }
    let u = ch as u32;
    if u < 0x80 {
        return Some(u as u8);
    }
    table(c)?.iter().position(|v| *v as u32 == u).map(|i| (i + 0x80) as u8)
}

/// What a conversion did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Done {
    /// Bytes read and written.
    pub read: usize,
    pub written: usize,
    /// Characters the target set has no place for (written as `?`).
    pub lost: usize,
    /// Whether `out` was too small (the rest was left out).
    pub cut: bool,
}

/// Converts `input` from one set to another into `out`.
pub fn convert(from: Charset, to: Charset, input: &[u8], out: &mut [u8]) -> Done {
    let mut d = Done { read: 0, written: 0, lost: 0, cut: false };
    let mut i = 0;
    while i < input.len() {
        // Read one character.
        let (ch, len) = if from == Charset::Utf8 { utf8_char(&input[i..]) } else { (decode_byte(from, input[i]), 1) };
        // Write it.
        let mut buf = [0u8; 4];
        let bytes: &[u8] = if to == Charset::Utf8 {
            ch.encode_utf8(&mut buf).as_bytes()
        } else {
            match encode_char(to, ch) {
                Some(b) => {
                    buf[0] = b;
                    &buf[..1]
                }
                None => {
                    d.lost += 1;
                    buf[0] = b'?';
                    &buf[..1]
                }
            }
        };
        if d.written + bytes.len() > out.len() {
            d.cut = true;
            break;
        }
        out[d.written..d.written + bytes.len()].copy_from_slice(bytes);
        d.written += bytes.len();
        i += len;
        d.read = i;
    }
    d
}

/// The first UTF-8 character of `b` and its length (a broken byte is
/// U+FFFD, length 1).
fn utf8_char(b: &[u8]) -> (char, usize) {
    let len = match b[0] {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => return ('\u{FFFD}', 1),
    };
    match b.get(..len).and_then(|s| core::str::from_utf8(s).ok()).and_then(|s| s.chars().next()) {
        Some(c) => (c, len),
        None => ('\u{FFFD}', 1),
    }
}

/// How well one character past ASCII fits a Serbian text at its place:
/// `before` and `after` are its neighbours.
fn fits(ch: char, before: char, after: char) -> i32 {
    let letter = |c: char| c.is_alphabetic();
    let cyr = |c: char| ('\u{400}'..='\u{45F}').contains(&c);
    let latin = |c: char| letter(c) && !cyr(c);
    let u = ch as u32;
    if cyr(ch) {
        // Both scripts in one word: not Serbian.
        if latin(before) || latin(after) {
            return -8;
        }
        // A capital after a small letter.
        if (0x400..0x430).contains(&u) && (0x430..0x460).contains(&(before as u32)) {
            return -8;
        }
        return match ch {
            'щ' | 'ъ' | 'ы' | 'ь' | 'э' | 'ю' | 'я' | 'й' | 'ё' => 2,
            'Щ' | 'Ъ' | 'Ы' | 'Ь' | 'Э' | 'Ю' | 'Я' | 'Й' | 'Ё' => 0,
            'а'..='я' | 'ђ' | 'ј' | 'љ' | 'њ' | 'ћ' | 'џ' => 10,
            'А'..='Я' | 'Ђ' | 'Ј' | 'Љ' | 'Њ' | 'Ћ' | 'Џ' => 7,
            _ => -4,
        };
    }
    match ch {
        'č' | 'ć' | 'š' | 'ž' | 'đ' => 10,
        'Č' | 'Ć' | 'Š' | 'Ž' | 'Đ' if before.is_lowercase() => -8,
        'Č' | 'Ć' | 'Š' | 'Ž' | 'Đ' => 8,
        'á' | 'é' | 'í' | 'ó' | 'ö' | 'ü' | 'ä' | 'ř' | 'ě' | 'ł' | 'ő' | 'ű' => 1,
        '„' | '“' | '”' | '’' | '‘' | '–' | '—' | '…' | '«' | '»' | '°' | '€' | '§' | '\u{A0}' => {
            // Quotes and dashes stand beside a word, not inside it.
            if letter(before) && letter(after) {
                -3
            } else {
                4
            }
        }
        // Frames of a DOS table go together.
        '\u{2500}'..='\u{25FF}' if !letter(before) && !letter(after) => 2,
        '\u{2500}'..='\u{25FF}' => -10,
        '\u{80}'..='\u{9F}' | '\u{FFFD}' => -12,
        _ if letter(ch) => -3,
        _ if letter(before) && letter(after) => -6,
        _ => -1,
    }
}

/// A set and how sure it is, 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guess {
    pub set: Charset,
    pub sure: u8,
}

/// How well a text reads in a set, and its bytes past ASCII.
fn reads(c: Charset, text: &[u8]) -> (i32, i32) {
    let (mut score, mut n, mut before) = (0, 0, ' ');
    for (i, &b) in text.iter().enumerate() {
        let ch = decode_byte(c, b);
        if b >= 0x80 {
            let after = text.get(i + 1).map_or(' ', |&b| decode_byte(c, b));
            score += fits(ch, before, after);
            n += 1;
        }
        before = ch;
    }
    (score, n)
}

/// The name of a file in an old ZIP as UTF-8 into `out`: Windows and DOS
/// packed names in the DOS set, so CP852 comes first when it reads well.
pub fn zip_name<'a>(raw: &[u8], out: &'a mut [u8]) -> Option<&'a str> {
    let set = if core::str::from_utf8(raw).is_ok() {
        Charset::Utf8
    } else {
        let (score, n) = reads(Charset::Cp852, raw);
        if score >= 7 * n {
            Charset::Cp852
        } else {
            guess(raw)?
        }
    };
    let d = convert(set, Charset::Utf8, raw, out);
    if d.cut {
        return None;
    }
    core::str::from_utf8(&out[..d.written]).ok()
}

/// Markdown with links, boxes or attributes: there `[ ] { }` are marks and
/// not Š, Ć, š, ć (found in step 1661).
fn marked(text: &[u8]) -> bool {
    text.split(|b| *b == b'\n').any(|l| {
        let has = |w: &[u8]| l.windows(w.len()).any(|x| x == w);
        let open = l.iter().position(|b| *b == b'{');
        let close = l.iter().rposition(|b| *b == b'}');
        has(b"](")
            || has(b"]{")
            || has(b"- [ ] ")
            || has(b"- [x] ")
            || matches!((open, close), (Some(a), Some(z)) if a < z && (l[a + 1] == b'.' || l[a..z].contains(&b'=')))
    })
}

/// The sets a text may be in, the best first (step 1578). None for plain
/// ASCII; UTF-8 only when it reads as UTF-8.
pub fn rank(text: &[u8]) -> [Option<Guess>; 3] {
    let one = |set, sure| [Some(Guess { set, sure }), None, None];
    if text.iter().all(|b| *b < 0x80) {
        let (mut yu, mut foreign) = (0, 0);
        for w in text.windows(3) {
            let sign = |b: u8| YU.iter().any(|(k, _)| *k == b);
            let inside = |b: u8| b.is_ascii_alphabetic() || sign(b);
            if inside(w[0]) && inside(w[2]) && sign(w[1]) {
                yu += 1;
            }
            // Serbian Latin has no q, w and x; in the Cyrillic set they
            // are љ, њ, џ.
            if w.iter().any(|b| matches!(b | 0x20, b'q' | b'w' | b'x')) {
                foreign += 1;
            }
        }
        if yu == 0 || marked(text) {
            return [None; 3];
        }
        let (a, b) = (Charset::Yuscii, Charset::YusciiCyr);
        let (a, b) = if foreign > 0 { (b, a) } else { (a, b) };
        let sure = (50 + 10 * yu).min(90) as u8;
        return [Some(Guess { set: a, sure }), Some(Guess { set: b, sure: 100 - sure }), None];
    }
    // A text cut in the middle of a letter is still UTF-8.
    match core::str::from_utf8(text) {
        Ok(_) => return one(Charset::Utf8, 100),
        Err(e) if e.error_len().is_none() && text[..e.valid_up_to()].iter().any(|b| *b >= 0x80) => {
            return one(Charset::Utf8, 95);
        }
        _ => {}
    }
    let mut all = [(i32::MIN, Charset::Utf8); 8];
    let sets = SETS.iter().filter(|c| table(**c).is_some() && **c != Charset::Cp1252);
    let mut seen = 1;
    for (slot, &c) in all.iter_mut().zip(sets) {
        let (score, n) = reads(c, text);
        (*slot, seen) = ((score, c), n.max(1));
    }
    // Equal ones stay in the order of `SETS`: Windows before the others.
    all.sort_unstable_by_key(|x| (core::cmp::Reverse(x.0), SETS.iter().position(|c| *c == x.1)));
    let share = |s: i32| (s.saturating_mul(10) / seen).clamp(0, 100);
    // A set that reads every letter the same casts no doubt.
    let same = |c: Charset| text.iter().all(|&b| decode_byte(c, b) == decode_byte(all[0].1, b));
    let rival = all[1..].iter().find(|x| !same(x.1)).map_or(0, |x| share(x.0));
    let gap = share(all[0].0) - rival;
    core::array::from_fn(|k| {
        let own = share(all[k].0);
        // Two that read alike share the doubt.
        let sure = if k == 0 { own.min(55 + gap) } else { own.min(50) - gap.max(0) / 2 };
        Some(Guess { set: all[k].1, sure: sure.clamp(1, 99) as u8 })
    })
}

/// The best guess at a text's set (`rank`).
pub fn guess(text: &[u8]) -> Option<Charset> {
    rank(text)[0].map(|g| g.set)
}

/// Text that is UTF-8 but was read wrongly once: `Å¡` for š, `Ð‰` for Љ, `è`
/// for č (step 1578). Writes it as it should be; None when it is right.
pub fn mend(text: &[u8], out: &mut [u8]) -> Option<usize> {
    let words = core::str::from_utf8(text).ok()?;
    if words.is_ascii() {
        return None;
    }
    // UTF-8 taken for a Windows set and written as UTF-8 again: every
    // character is one byte of the first UTF-8.
    for via in [Charset::Cp1252, Charset::Cp1250, Charset::Cp1251] {
        let mut n = 0;
        let mut good = true;
        for ch in words.chars() {
            // A place the set leaves empty came through as its number.
            let b = encode_char(via, ch).or(((ch as u32) < 0x100).then_some(ch as u32 as u8));
            match (b, out.get_mut(n)) {
                (Some(b), Some(o)) => (*o, n) = (b, n + 1),
                _ => {
                    good = false;
                    break;
                }
            }
        }
        if good && !out[..n].is_ascii() && core::str::from_utf8(&out[..n]).is_ok() {
            return Some(n);
        }
    }
    // CP1250 or ISO-8859-2 taken for West European: è, æ and the like, two
    // kinds of them at least, and none of the right ones.
    const WEST: [(char, char); 10] = [
        ('è', 'č'),
        ('æ', 'ć'),
        ('ð', 'đ'),
        ('¹', 'š'),
        ('¾', 'ž'),
        ('È', 'Č'),
        ('Æ', 'Ć'),
        ('Ð', 'Đ'),
        ('©', 'Š'),
        ('®', 'Ž'),
    ];
    let mut kinds = 0u32;
    let mut before = ' ';
    let mut chars = words.chars().peekable();
    while let Some(ch) = chars.next() {
        if "čćđČĆĐ".contains(ch) {
            return None;
        }
        let next = chars.peek().copied().unwrap_or(' ');
        if let Some(k) = WEST.iter().position(|w| w.0 == ch) {
            if before.is_alphabetic() || next.is_alphabetic() {
                kinds |= 1 << (k % 5);
            }
        }
        before = ch;
    }
    if kinds.count_ones() < 2 {
        return None;
    }
    let mut n = 0;
    for ch in words.chars() {
        let ch = WEST.iter().find(|w| w.0 == ch).map_or(ch, |w| w.1);
        ch.encode_utf8(out.get_mut(n..n + ch.len_utf8())?);
        n += ch.len_utf8();
    }
    Some(n)
}

/// Any old text as right UTF-8, for every import: None when it is right
/// already. The set is what it was (UTF-8: read wrongly once).
pub fn to_utf8(text: &[u8], out: &mut [u8]) -> Option<(usize, Guess)> {
    let g = rank(text)[0]?;
    if g.set == Charset::Utf8 {
        return mend(text, out).map(|n| (n, g));
    }
    let d = convert(g.set, Charset::Utf8, text, out);
    (!d.cut).then_some((d.written, g))
}

/// cp1250 bytes 0x80 to 0xFF (generated from Python's codec tables).
const CP1250: [u16; 128] = [
    0x20AC, 0xFFFD, 0x201A, 0xFFFD, 0x201E, 0x2026, 0x2020, 0x2021, 0xFFFD, 0x2030, 0x0160, 0x2039, 0x015A, 0x0164,
    0x017D, 0x0179, 0xFFFD, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0xFFFD, 0x2122, 0x0161, 0x203A,
    0x015B, 0x0165, 0x017E, 0x017A, 0x00A0, 0x02C7, 0x02D8, 0x0141, 0x00A4, 0x0104, 0x00A6, 0x00A7, 0x00A8, 0x00A9,
    0x015E, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x017B, 0x00B0, 0x00B1, 0x02DB, 0x0142, 0x00B4, 0x00B5, 0x00B6, 0x00B7,
    0x00B8, 0x0105, 0x015F, 0x00BB, 0x013D, 0x02DD, 0x013E, 0x017C, 0x0154, 0x00C1, 0x00C2, 0x0102, 0x00C4, 0x0139,
    0x0106, 0x00C7, 0x010C, 0x00C9, 0x0118, 0x00CB, 0x011A, 0x00CD, 0x00CE, 0x010E, 0x0110, 0x0143, 0x0147, 0x00D3,
    0x00D4, 0x0150, 0x00D6, 0x00D7, 0x0158, 0x016E, 0x00DA, 0x0170, 0x00DC, 0x00DD, 0x0162, 0x00DF, 0x0155, 0x00E1,
    0x00E2, 0x0103, 0x00E4, 0x013A, 0x0107, 0x00E7, 0x010D, 0x00E9, 0x0119, 0x00EB, 0x011B, 0x00ED, 0x00EE, 0x010F,
    0x0111, 0x0144, 0x0148, 0x00F3, 0x00F4, 0x0151, 0x00F6, 0x00F7, 0x0159, 0x016F, 0x00FA, 0x0171, 0x00FC, 0x00FD,
    0x0163, 0x02D9,
];

/// cp1251 bytes 0x80 to 0xFF (generated from Python's codec tables).
const CP1251: [u16; 128] = [
    0x0402, 0x0403, 0x201A, 0x0453, 0x201E, 0x2026, 0x2020, 0x2021, 0x20AC, 0x2030, 0x0409, 0x2039, 0x040A, 0x040C,
    0x040B, 0x040F, 0x0452, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0xFFFD, 0x2122, 0x0459, 0x203A,
    0x045A, 0x045C, 0x045B, 0x045F, 0x00A0, 0x040E, 0x045E, 0x0408, 0x00A4, 0x0490, 0x00A6, 0x00A7, 0x0401, 0x00A9,
    0x0404, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x0407, 0x00B0, 0x00B1, 0x0406, 0x0456, 0x0491, 0x00B5, 0x00B6, 0x00B7,
    0x0451, 0x2116, 0x0454, 0x00BB, 0x0458, 0x0405, 0x0455, 0x0457, 0x0410, 0x0411, 0x0412, 0x0413, 0x0414, 0x0415,
    0x0416, 0x0417, 0x0418, 0x0419, 0x041A, 0x041B, 0x041C, 0x041D, 0x041E, 0x041F, 0x0420, 0x0421, 0x0422, 0x0423,
    0x0424, 0x0425, 0x0426, 0x0427, 0x0428, 0x0429, 0x042A, 0x042B, 0x042C, 0x042D, 0x042E, 0x042F, 0x0430, 0x0431,
    0x0432, 0x0433, 0x0434, 0x0435, 0x0436, 0x0437, 0x0438, 0x0439, 0x043A, 0x043B, 0x043C, 0x043D, 0x043E, 0x043F,
    0x0440, 0x0441, 0x0442, 0x0443, 0x0444, 0x0445, 0x0446, 0x0447, 0x0448, 0x0449, 0x044A, 0x044B, 0x044C, 0x044D,
    0x044E, 0x044F,
];

/// iso8859_2 bytes 0x80 to 0xFF (generated from Python's codec tables).
const ISO8859_2: [u16; 128] = [
    0x0080, 0x0081, 0x0082, 0x0083, 0x0084, 0x0085, 0x0086, 0x0087, 0x0088, 0x0089, 0x008A, 0x008B, 0x008C, 0x008D,
    0x008E, 0x008F, 0x0090, 0x0091, 0x0092, 0x0093, 0x0094, 0x0095, 0x0096, 0x0097, 0x0098, 0x0099, 0x009A, 0x009B,
    0x009C, 0x009D, 0x009E, 0x009F, 0x00A0, 0x0104, 0x02D8, 0x0141, 0x00A4, 0x013D, 0x015A, 0x00A7, 0x00A8, 0x0160,
    0x015E, 0x0164, 0x0179, 0x00AD, 0x017D, 0x017B, 0x00B0, 0x0105, 0x02DB, 0x0142, 0x00B4, 0x013E, 0x015B, 0x02C7,
    0x00B8, 0x0161, 0x015F, 0x0165, 0x017A, 0x02DD, 0x017E, 0x017C, 0x0154, 0x00C1, 0x00C2, 0x0102, 0x00C4, 0x0139,
    0x0106, 0x00C7, 0x010C, 0x00C9, 0x0118, 0x00CB, 0x011A, 0x00CD, 0x00CE, 0x010E, 0x0110, 0x0143, 0x0147, 0x00D3,
    0x00D4, 0x0150, 0x00D6, 0x00D7, 0x0158, 0x016E, 0x00DA, 0x0170, 0x00DC, 0x00DD, 0x0162, 0x00DF, 0x0155, 0x00E1,
    0x00E2, 0x0103, 0x00E4, 0x013A, 0x0107, 0x00E7, 0x010D, 0x00E9, 0x0119, 0x00EB, 0x011B, 0x00ED, 0x00EE, 0x010F,
    0x0111, 0x0144, 0x0148, 0x00F3, 0x00F4, 0x0151, 0x00F6, 0x00F7, 0x0159, 0x016F, 0x00FA, 0x0171, 0x00FC, 0x00FD,
    0x0163, 0x02D9,
];

/// iso8859_5 bytes 0x80 to 0xFF (generated from Python's codec tables).
const ISO8859_5: [u16; 128] = [
    0x0080, 0x0081, 0x0082, 0x0083, 0x0084, 0x0085, 0x0086, 0x0087, 0x0088, 0x0089, 0x008A, 0x008B, 0x008C, 0x008D,
    0x008E, 0x008F, 0x0090, 0x0091, 0x0092, 0x0093, 0x0094, 0x0095, 0x0096, 0x0097, 0x0098, 0x0099, 0x009A, 0x009B,
    0x009C, 0x009D, 0x009E, 0x009F, 0x00A0, 0x0401, 0x0402, 0x0403, 0x0404, 0x0405, 0x0406, 0x0407, 0x0408, 0x0409,
    0x040A, 0x040B, 0x040C, 0x00AD, 0x040E, 0x040F, 0x0410, 0x0411, 0x0412, 0x0413, 0x0414, 0x0415, 0x0416, 0x0417,
    0x0418, 0x0419, 0x041A, 0x041B, 0x041C, 0x041D, 0x041E, 0x041F, 0x0420, 0x0421, 0x0422, 0x0423, 0x0424, 0x0425,
    0x0426, 0x0427, 0x0428, 0x0429, 0x042A, 0x042B, 0x042C, 0x042D, 0x042E, 0x042F, 0x0430, 0x0431, 0x0432, 0x0433,
    0x0434, 0x0435, 0x0436, 0x0437, 0x0438, 0x0439, 0x043A, 0x043B, 0x043C, 0x043D, 0x043E, 0x043F, 0x0440, 0x0441,
    0x0442, 0x0443, 0x0444, 0x0445, 0x0446, 0x0447, 0x0448, 0x0449, 0x044A, 0x044B, 0x044C, 0x044D, 0x044E, 0x044F,
    0x2116, 0x0451, 0x0452, 0x0453, 0x0454, 0x0455, 0x0456, 0x0457, 0x0458, 0x0459, 0x045A, 0x045B, 0x045C, 0x00A7,
    0x045E, 0x045F,
];

/// cp852 bytes 0x80 to 0xFF (generated from Python's codec tables).
const CP852: [u16; 128] = [
    0x00C7, 0x00FC, 0x00E9, 0x00E2, 0x00E4, 0x016F, 0x0107, 0x00E7, 0x0142, 0x00EB, 0x0150, 0x0151, 0x00EE, 0x0179,
    0x00C4, 0x0106, 0x00C9, 0x0139, 0x013A, 0x00F4, 0x00F6, 0x013D, 0x013E, 0x015A, 0x015B, 0x00D6, 0x00DC, 0x0164,
    0x0165, 0x0141, 0x00D7, 0x010D, 0x00E1, 0x00ED, 0x00F3, 0x00FA, 0x0104, 0x0105, 0x017D, 0x017E, 0x0118, 0x0119,
    0x00AC, 0x017A, 0x010C, 0x015F, 0x00AB, 0x00BB, 0x2591, 0x2592, 0x2593, 0x2502, 0x2524, 0x00C1, 0x00C2, 0x011A,
    0x015E, 0x2563, 0x2551, 0x2557, 0x255D, 0x017B, 0x017C, 0x2510, 0x2514, 0x2534, 0x252C, 0x251C, 0x2500, 0x253C,
    0x0102, 0x0103, 0x255A, 0x2554, 0x2569, 0x2566, 0x2560, 0x2550, 0x256C, 0x00A4, 0x0111, 0x0110, 0x010E, 0x00CB,
    0x010F, 0x0147, 0x00CD, 0x00CE, 0x011B, 0x2518, 0x250C, 0x2588, 0x2584, 0x0162, 0x016E, 0x2580, 0x00D3, 0x00DF,
    0x00D4, 0x0143, 0x0144, 0x0148, 0x0160, 0x0161, 0x0154, 0x00DA, 0x0155, 0x0170, 0x00FD, 0x00DD, 0x0163, 0x00B4,
    0x00AD, 0x02DD, 0x02DB, 0x02C7, 0x02D8, 0x00A7, 0x00F7, 0x00B8, 0x00B0, 0x00A8, 0x02D9, 0x0171, 0x0158, 0x0159,
    0x25A0, 0x00A0,
];

/// cp855 bytes 0x80 to 0xFF (generated from Python's codec tables).
const CP855: [u16; 128] = [
    0x0452, 0x0402, 0x0453, 0x0403, 0x0451, 0x0401, 0x0454, 0x0404, 0x0455, 0x0405, 0x0456, 0x0406, 0x0457, 0x0407,
    0x0458, 0x0408, 0x0459, 0x0409, 0x045A, 0x040A, 0x045B, 0x040B, 0x045C, 0x040C, 0x045E, 0x040E, 0x045F, 0x040F,
    0x044E, 0x042E, 0x044A, 0x042A, 0x0430, 0x0410, 0x0431, 0x0411, 0x0446, 0x0426, 0x0434, 0x0414, 0x0435, 0x0415,
    0x0444, 0x0424, 0x0433, 0x0413, 0x00AB, 0x00BB, 0x2591, 0x2592, 0x2593, 0x2502, 0x2524, 0x0445, 0x0425, 0x0438,
    0x0418, 0x2563, 0x2551, 0x2557, 0x255D, 0x0439, 0x0419, 0x2510, 0x2514, 0x2534, 0x252C, 0x251C, 0x2500, 0x253C,
    0x043A, 0x041A, 0x255A, 0x2554, 0x2569, 0x2566, 0x2560, 0x2550, 0x256C, 0x00A4, 0x043B, 0x041B, 0x043C, 0x041C,
    0x043D, 0x041D, 0x043E, 0x041E, 0x043F, 0x2518, 0x250C, 0x2588, 0x2584, 0x041F, 0x044F, 0x2580, 0x042F, 0x0440,
    0x0420, 0x0441, 0x0421, 0x0442, 0x0422, 0x0443, 0x0423, 0x0436, 0x0416, 0x0432, 0x0412, 0x044C, 0x042C, 0x2116,
    0x00AD, 0x044B, 0x042B, 0x0437, 0x0417, 0x0448, 0x0428, 0x044D, 0x042D, 0x0449, 0x0429, 0x0447, 0x0427, 0x00A7,
    0x25A0, 0x00A0,
];

/// mac_latin2 bytes 0x80 to 0xFF (generated from Python's codec tables).
const MACCE: [u16; 128] = [
    0x00C4, 0x0100, 0x0101, 0x00C9, 0x0104, 0x00D6, 0x00DC, 0x00E1, 0x0105, 0x010C, 0x00E4, 0x010D, 0x0106, 0x0107,
    0x00E9, 0x0179, 0x017A, 0x010E, 0x00ED, 0x010F, 0x0112, 0x0113, 0x0116, 0x00F3, 0x0117, 0x00F4, 0x00F6, 0x00F5,
    0x00FA, 0x011A, 0x011B, 0x00FC, 0x2020, 0x00B0, 0x0118, 0x00A3, 0x00A7, 0x2022, 0x00B6, 0x00DF, 0x00AE, 0x00A9,
    0x2122, 0x0119, 0x00A8, 0x2260, 0x0123, 0x012E, 0x012F, 0x012A, 0x2264, 0x2265, 0x012B, 0x0136, 0x2202, 0x2211,
    0x0142, 0x013B, 0x013C, 0x013D, 0x013E, 0x0139, 0x013A, 0x0145, 0x0146, 0x0143, 0x00AC, 0x221A, 0x0144, 0x0147,
    0x2206, 0x00AB, 0x00BB, 0x2026, 0x00A0, 0x0148, 0x0150, 0x00D5, 0x0151, 0x014C, 0x2013, 0x2014, 0x201C, 0x201D,
    0x2018, 0x2019, 0x00F7, 0x25CA, 0x014D, 0x0154, 0x0155, 0x0158, 0x2039, 0x203A, 0x0159, 0x0156, 0x0157, 0x0160,
    0x201A, 0x201E, 0x0161, 0x015A, 0x015B, 0x00C1, 0x0164, 0x0165, 0x00CD, 0x017D, 0x017E, 0x016A, 0x00D3, 0x00D4,
    0x016B, 0x016E, 0x00DA, 0x016F, 0x0170, 0x0171, 0x0172, 0x0173, 0x00DD, 0x00FD, 0x0137, 0x017B, 0x0141, 0x017C,
    0x0122, 0x02C7,
];

/// mac_cyrillic bytes 0x80 to 0xFF (generated from Python's codec tables).
const MACCYR: [u16; 128] = [
    0x0410, 0x0411, 0x0412, 0x0413, 0x0414, 0x0415, 0x0416, 0x0417, 0x0418, 0x0419, 0x041A, 0x041B, 0x041C, 0x041D,
    0x041E, 0x041F, 0x0420, 0x0421, 0x0422, 0x0423, 0x0424, 0x0425, 0x0426, 0x0427, 0x0428, 0x0429, 0x042A, 0x042B,
    0x042C, 0x042D, 0x042E, 0x042F, 0x2020, 0x00B0, 0x0490, 0x00A3, 0x00A7, 0x2022, 0x00B6, 0x0406, 0x00AE, 0x00A9,
    0x2122, 0x0402, 0x0452, 0x2260, 0x0403, 0x0453, 0x221E, 0x00B1, 0x2264, 0x2265, 0x0456, 0x00B5, 0x0491, 0x0408,
    0x0404, 0x0454, 0x0407, 0x0457, 0x0409, 0x0459, 0x040A, 0x045A, 0x0458, 0x0405, 0x00AC, 0x221A, 0x0192, 0x2248,
    0x2206, 0x00AB, 0x00BB, 0x2026, 0x00A0, 0x040B, 0x045B, 0x040C, 0x045C, 0x0455, 0x2013, 0x2014, 0x201C, 0x201D,
    0x2018, 0x2019, 0x00F7, 0x201E, 0x040E, 0x045E, 0x040F, 0x045F, 0x2116, 0x0401, 0x0451, 0x044F, 0x0430, 0x0431,
    0x0432, 0x0433, 0x0434, 0x0435, 0x0436, 0x0437, 0x0438, 0x0439, 0x043A, 0x043B, 0x043C, 0x043D, 0x043E, 0x043F,
    0x0440, 0x0441, 0x0442, 0x0443, 0x0444, 0x0445, 0x0446, 0x0447, 0x0448, 0x0449, 0x044A, 0x044B, 0x044C, 0x044D,
    0x044E, 0x20AC,
];

/// cp1252 bytes 0x80 to 0xFF (generated from Python's codec tables).
const CP1252: [u16; 128] = [
    0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x008D,
    0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A,
    0x0153, 0x009D, 0x017E, 0x0178, 0x00A0, 0x00A1, 0x00A2, 0x00A3, 0x00A4, 0x00A5, 0x00A6, 0x00A7, 0x00A8, 0x00A9,
    0x00AA, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x00AF, 0x00B0, 0x00B1, 0x00B2, 0x00B3, 0x00B4, 0x00B5, 0x00B6, 0x00B7,
    0x00B8, 0x00B9, 0x00BA, 0x00BB, 0x00BC, 0x00BD, 0x00BE, 0x00BF, 0x00C0, 0x00C1, 0x00C2, 0x00C3, 0x00C4, 0x00C5,
    0x00C6, 0x00C7, 0x00C8, 0x00C9, 0x00CA, 0x00CB, 0x00CC, 0x00CD, 0x00CE, 0x00CF, 0x00D0, 0x00D1, 0x00D2, 0x00D3,
    0x00D4, 0x00D5, 0x00D6, 0x00D7, 0x00D8, 0x00D9, 0x00DA, 0x00DB, 0x00DC, 0x00DD, 0x00DE, 0x00DF, 0x00E0, 0x00E1,
    0x00E2, 0x00E3, 0x00E4, 0x00E5, 0x00E6, 0x00E7, 0x00E8, 0x00E9, 0x00EA, 0x00EB, 0x00EC, 0x00ED, 0x00EE, 0x00EF,
    0x00F0, 0x00F1, 0x00F2, 0x00F3, 0x00F4, 0x00F5, 0x00F6, 0x00F7, 0x00F8, 0x00F9, 0x00FA, 0x00FB, 0x00FC, 0x00FD,
    0x00FE, 0x00FF,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn conv(from: Charset, to: Charset, input: &[u8]) -> ([u8; 64], usize, usize) {
        let mut out = [0u8; 64];
        let d = convert(from, to, input, &mut out);
        (out, d.written, d.lost)
    }

    #[test]
    fn serbian_latin_round_trips() {
        let text = "Čačak, Šabac, Žabalj, Đakovica, Ćuprija".as_bytes();
        for c in [Charset::Cp1250, Charset::Iso8859_2, Charset::Cp852, Charset::Yuscii] {
            let (mid, n, lost) = conv(Charset::Utf8, c, text);
            assert_eq!(lost, 0, "{:?}", c);
            let (back, m, _) = conv(c, Charset::Utf8, &mid[..n]);
            assert_eq!(&back[..m], text, "{:?}", c);
        }
    }

    #[test]
    fn serbian_cyrillic_round_trips() {
        let text = "Ђорђе Љубић Његош Ћирилица Џеп".as_bytes();
        for c in [Charset::Cp1251, Charset::Iso8859_5, Charset::Cp855] {
            let (mid, n, lost) = conv(Charset::Utf8, c, text);
            assert_eq!(lost, 0, "{:?}", c);
            let (back, m, _) = conv(c, Charset::Utf8, &mid[..n]);
            assert_eq!(&back[..m], text, "{:?}", c);
        }
    }

    #[test]
    fn guesses() {
        let (w, n, _) = conv(Charset::Utf8, Charset::Cp1251, "Љубав и ђак".as_bytes());
        assert_eq!(guess(&w[..n]), Some(Charset::Cp1251));
        assert_eq!(guess("čaša".as_bytes()), Some(Charset::Utf8));
        assert_eq!(guess(b"^a{a"), Some(Charset::Yuscii));
        assert_eq!(guess(b"plain"), None);
        // Markdown's own marks are no letters.
        for t in ["a [new **word** x]{color=#c00000} y", "a [link](x.md)", "{.center}\nq", "- [x] w[i]", "{after=6pt}"]
        {
            assert_eq!(guess(t.as_bytes()), None, "{t}");
        }
        assert_eq!(guess(b"{e}er"), Some(Charset::Yuscii));
        // CP1250 and ISO-8859-2 read it the same.
        assert!(rank(b"Gde je moja ku\xE6a?")[0].is_some_and(|g| g.sure >= 60));
        assert_eq!(guess(b"qubav i wegova ku}a"), Some(Charset::YusciiCyr));
        assert_eq!(by_name("Windows_1250"), Some(Charset::Cp1250));
    }

    /// Every set, on ordinary sentences.
    #[test]
    fn guesses_every_set() {
        extern crate std;
        let latin = "Đorđe je rođen u Čačku; šta će žaba u čaši? Živeo Šabac, šećer i kuća.";
        let mac = "Šta će žaba u čaši? Živeo Šabac, šećer i kuća.";
        let cyr = "Ђорђе је рођен у Чачку; шта ће жаба у чаши? Живео Шабац, шећер и кућа. Њива, џак и Љиг.";
        let short = ["Kuća", "Škola", "čaša", "Ljubičica i žaba", "Pesma o đaku"];
        use Charset::*;
        let mut out = [0u8; 400];
        let all: [(&[&str], &[Charset]); 5] = [
            (&[latin], &[Cp1250, Iso8859_2, Cp852, Yuscii]),
            (&[cyr], &[Cp1251, Iso8859_5, Cp855, MacCyr, YusciiCyr]),
            (&[mac], &[MacCe]),
            (&short, &[Cp1250]),
            // One capital alone reads as another letter elsewhere (Š as ć).
            (&["Kuća", "čaša", "Ljubičica i žaba", "Pesma o đaku"], &[Cp852]),
        ];
        for (texts, sets) in all {
            for t in texts {
                for &c in sets {
                    let d = convert(Utf8, c, t.as_bytes(), &mut out);
                    let raw = out[..d.written].to_vec();
                    let (n, _) = to_utf8(&raw, &mut out).unwrap();
                    assert_eq!(core::str::from_utf8(&out[..n]), Ok(*t), "{c:?} {:?}", rank(&raw));
                }
            }
        }
    }

    #[test]
    fn names_in_old_zips() {
        let mut raw = [0u8; 60];
        for (name, set) in [
            ("Škola/čas 1.txt", Charset::Cp852),
            ("Žurka.jpg", Charset::Cp852),
            ("Ћирилица/шта.txt", Charset::Cp855),
            ("Љубав.txt", Charset::Cp1251),
            ("Kuća.txt", Charset::Utf8),
        ] {
            let d = convert(Charset::Utf8, set, name.as_bytes(), &mut raw);
            assert_eq!(zip_name(&raw[..d.written], &mut [0u8; 90]), Some(name), "{set:?}");
        }
    }

    #[test]
    fn mends_what_was_read_wrongly() {
        let mut out = [0u8; 200];
        for (bad, good) in [
            ("Å¡ta Ä‡e Å¾aba", "šta će žaba"),
            ("Ĺˇta Ä‡e Ĺľaba", "šta će žaba"),
            ("Ð‰ÑƒÐ±Ð°Ð² Ñ’Ð°Ðº", "Љубав ђак"),
            ("Kuæa i è¹æ", "Kuća i čšć"),
        ] {
            let n = mend(bad.as_bytes(), &mut out).unwrap_or(0);
            assert_eq!(core::str::from_utf8(&out[..n]), Ok(good));
        }
        for right in ["Kuća i žaba", "Très bien, voilà", "Љубав", "© 2026 Neo", "smørrebrød på æbler", "50 m²"]
        {
            assert_eq!(mend(right.as_bytes(), &mut out), None, "{right}");
        }
    }

    #[test]
    fn lost_and_cut() {
        let (_, _, lost) = conv(Charset::Utf8, Charset::Cp1250, "ж".as_bytes());
        assert_eq!(lost, 1);
        let mut out = [0u8; 2];
        let d = convert(Charset::Utf8, Charset::Utf8, "čć".as_bytes(), &mut out);
        assert!(d.cut);
        assert_eq!(d.written, 2);
    }

    /// Generalka (step 765): any bytes in any set never panic.
    #[test]
    fn fuzz_never_panics() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let sets = [
            Charset::Utf8,
            Charset::Cp1250,
            Charset::Cp1251,
            Charset::Iso8859_2,
            Charset::Iso8859_5,
            Charset::Cp852,
            Charset::Cp855,
            Charset::Yuscii,
        ];
        let mut out = [0u8; 300];
        for _ in 0..20_000 {
            let mut input = [0u8; 100];
            let n = (next() % 100) as usize;
            input[..n].iter_mut().for_each(|b| *b = next() as u8);
            let (from, to) = (sets[next() as usize % 8], sets[next() as usize % 8]);
            let d = convert(from, to, &input[..n], &mut out[..(next() % 300) as usize]);
            assert!(d.read <= n);
            let _ = to_utf8(&input[..n], &mut out);
        }
    }
}
