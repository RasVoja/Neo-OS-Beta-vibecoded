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
}

/// Names, as typed, for every set.
pub const NAMES: [(&str, Charset); 16] = [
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

fn table(c: Charset) -> Option<&'static [u16; 128]> {
    match c {
        Charset::Cp1250 => Some(&CP1250),
        Charset::Cp1251 => Some(&CP1251),
        Charset::Iso8859_2 => Some(&ISO8859_2),
        Charset::Iso8859_5 => Some(&ISO8859_5),
        Charset::Cp852 => Some(&CP852),
        Charset::Cp855 => Some(&CP855),
        _ => None,
    }
}

/// One byte of a single-byte set as a character.
fn decode_byte(c: Charset, b: u8) -> char {
    if c == Charset::Yuscii {
        return YU.iter().find(|(k, _)| *k == b).map(|(_, ch)| *ch).unwrap_or(b as char);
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

/// A guess at a text's set: UTF-8 if it reads as UTF-8 with a letter past
/// ASCII; else the single-byte set whose decoding gives the most Serbian
/// letters (č ć š ž đ, or Cyrillic); YUSCII if all is 7-bit with its signs
/// between letters. None for plain ASCII.
pub fn guess(text: &[u8]) -> Option<Charset> {
    if text.iter().all(|b| *b < 0x80) {
        let yu = text
            .windows(3)
            .filter(|w| w[0].is_ascii_alphabetic() && YU.iter().any(|(k, _)| *k == w[1]) && w[2].is_ascii_alphabetic())
            .count();
        return (yu > 0).then_some(Charset::Yuscii);
    }
    if core::str::from_utf8(text).is_ok() {
        return Some(Charset::Utf8);
    }
    let mut best = (0usize, Charset::Cp1250);
    for c in [Charset::Cp1250, Charset::Cp1251, Charset::Iso8859_2, Charset::Iso8859_5, Charset::Cp852, Charset::Cp855]
    {
        let mut score = 0;
        for &b in text.iter().filter(|b| **b >= 0x80) {
            let ch = decode_byte(c, b);
            if "čćšžđČĆŠŽĐ".contains(ch)
                || ('а'..='я').contains(&ch)
                || ('А'..='Я').contains(&ch)
                || "ђјљњћџЂЈЉЊЋЏ".contains(ch)
            {
                score += 1;
            }
        }
        if score > best.0 {
            best = (score, c);
        }
    }
    Some(best.1)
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
        assert_eq!(by_name("Windows_1250"), Some(Charset::Cp1250));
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
            let _ = guess(&input[..n]);
        }
    }
}
