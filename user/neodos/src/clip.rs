//! `CLIP` (SR `OSTAVA`; `KOPIRAJ` is COPY, step 814), step 771 (docs/MORPHOS.md, M20): any text can
//! be copied. The clipboard is the kernel's, shared by the whole system
//! (the terminal puts the lines picked with the mouse in it and types it
//! back with Ctrl+V). `CLIP` shows it, `CLIP <text>` puts text in it,
//! `CLIP LAST` puts the last command's whole output in it (*Copy the whole
//! message*), `CLIP LATIN` and `CLIP CYRILLIC` turn the clipboard into
//! the other Serbian script (lj, nj, dž as one letter each, words with
//! q, w, x, y or digits left as they are), `CLIP SAVE <file>` and `CLIP
//! LOAD <file>` move it to and from a file.
//!
//! Inspired by: clipboard.device (AmigaOS 1.2, 1987), MorphOS "copy any
//! text" (MorphOS 3.x, to be checked), the Serbian Latin and Cyrillic
//! transliteration (Vuk Karadžić's alphabet, 1818, and Gaj's Latin).

use crate::{no_file, tr, Shell, VOLUMES};
use neo_rt::println;

/// The last typed command's output (CLIP LAST).
static mut LAST: [u8; 8192] = [0; 8192];
static mut LAST_LEN: usize = 0;
/// The clipboard's text moving to and from the kernel.
static mut BUF: [u8; 32 * 1024] = [0; 32 * 1024];

pub fn last_buffer() -> &'static mut [u8; 8192] {
    unsafe { &mut *core::ptr::addr_of_mut!(LAST) }
}

pub fn last_done(n: usize) {
    unsafe { LAST_LEN = n.min(8192) };
}

/// The whole output of the last typed command (CLIP LAST's text).
pub fn last_text() -> &'static str {
    let (buf, n) = unsafe { (&*core::ptr::addr_of!(LAST), LAST_LEN) };
    let mut n = n.min(buf.len());
    while n > 0 && core::str::from_utf8(&buf[..n]).is_err() {
        n -= 1;
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

pub(crate) fn get() -> &'static str {
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    buf[..4].copy_from_slice(b"get\0");
    let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_CLIP, &mut buf[..]).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// Puts `text` in the clipboard; returns its length there. `text` must
/// not live in BUF.
pub(crate) fn set(text: &[u8]) -> usize {
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    let mut n = text.len().min(buf.len() - 5);
    // Never half a letter.
    while n < text.len() && n > 0 && text[n] & 0xC0 == 0x80 {
        n -= 1;
    }
    buf[..4].copy_from_slice(b"set\n");
    buf[4..4 + n].copy_from_slice(&text[..n]);
    buf[4 + n] = 0;
    neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_CLIP, &mut buf[..n + 5]).map_or(0, |_| n)
}

const LAT: [&str; 30] = [
    "a", "b", "v", "g", "d", "đ", "e", "ž", "z", "i", "j", "k", "l", "lj", "m", "n", "nj", "o", "p", "r", "s", "t",
    "ć", "u", "f", "h", "c", "č", "dž", "š",
];
const CYR: [char; 30] = [
    'а', 'б', 'в', 'г', 'д', 'ђ', 'е', 'ж', 'з', 'и', 'ј', 'к', 'л', 'љ', 'м', 'н', 'њ', 'о', 'п', 'р', 'с', 'т', 'ћ',
    'у', 'ф', 'х', 'ц', 'ч', 'џ', 'ш',
];

fn upper_lat(s: &str, out: &mut [u8], n: &mut usize, first_only: bool) {
    for (k, c) in s.chars().enumerate() {
        let u = if k == 0 || !first_only {
            match c {
                'đ' => 'Đ',
                'ž' => 'Ž',
                'ć' => 'Ć',
                'č' => 'Č',
                'š' => 'Š',
                c => c.to_ascii_uppercase(),
            }
        } else {
            c
        };
        push(out, n, u);
    }
}

fn push(out: &mut [u8], n: &mut usize, c: char) {
    let mut e = [0u8; 4];
    let b = c.encode_utf8(&mut e).as_bytes();
    if *n + b.len() <= out.len() {
        out[*n..*n + b.len()].copy_from_slice(b);
        *n += b.len();
    }
}

fn lower(c: char) -> char {
    match c {
        'Đ' => 'đ',
        'Ž' => 'ž',
        'Ć' => 'ć',
        'Č' => 'č',
        'Š' => 'š',
        c if ('А'..='Я').contains(&c) => char::from_u32(c as u32 + 32).unwrap_or(c),
        'Ђ' | 'Ј' | 'Љ' | 'Њ' | 'Ћ' | 'Џ' => char::from_u32(c as u32 + 80).unwrap_or(c),
        c => c.to_ascii_lowercase(),
    }
}

/// Cyrillic to Latin, letter by letter.
pub(crate) fn to_latin(text: &str, out: &mut [u8]) -> usize {
    let mut n = 0;
    for (i, c) in text.char_indices() {
        let l = lower(c);
        match CYR.iter().position(|&x| x == l) {
            Some(k) if l != c => {
                // A capital: the whole digraph capital when the next letter is too.
                let next_upper = text[i + c.len_utf8()..].chars().next().is_some_and(|d| d != lower(d));
                upper_lat(LAT[k], out, &mut n, !next_upper);
            }
            Some(k) => {
                for ch in LAT[k].chars() {
                    push(out, &mut n, ch);
                }
            }
            None => push(out, &mut n, c),
        }
    }
    n
}

/// Latin to Cyrillic, word by word; lj, nj and dž are one letter, words
/// with q, w, x, y or digits and addresses stay Latin.
pub(crate) fn to_cyrillic(text: &str, out: &mut [u8]) -> usize {
    let mut n = 0;
    for word in text.split_inclusive(|c: char| c.is_whitespace()) {
        let keep = word.chars().any(|c| matches!(c.to_ascii_lowercase(), 'q' | 'w' | 'x' | 'y') || c.is_ascii_digit())
            || word.contains(['/', '\\', '@', ':', '_', '.'])
                && word.trim_end().len() > 3
                && !word.trim_end().ends_with('.');
        if keep {
            for c in word.chars() {
                push(out, &mut n, c);
            }
            continue;
        }
        let mut rest = word;
        while let Some(c) = rest.chars().next() {
            let l = lower(c);
            let up = l != c;
            let two: Option<(usize, char)> = {
                let mut it = rest.chars();
                let a = it.next().map(lower);
                let b = it.next().map(lower);
                match (a, b) {
                    (Some('l'), Some('j')) => Some((2, 'љ')),
                    (Some('n'), Some('j')) => Some((2, 'њ')),
                    (Some('d'), Some('ž')) => Some((3, 'џ')),
                    _ => None,
                }
            };
            let (len, cy) = match two {
                Some((len, cy)) => (len, cy),
                None => match LAT.iter().position(|&x| x.len() <= 2 && x.chars().count() == 1 && x.starts_with(l)) {
                    Some(k) => (l.len_utf8(), CYR[k]),
                    None => (c.len_utf8(), c),
                },
            };
            let cy = if up && cy != c {
                match cy {
                    'а'..='я' => char::from_u32(cy as u32 - 32).unwrap_or(cy),
                    'ђ' | 'ј' | 'љ' | 'њ' | 'ћ' | 'џ' => char::from_u32(cy as u32 - 80).unwrap_or(cy),
                    _ => cy,
                }
            } else {
                cy
            };
            push(out, &mut n, cy);
            let step = if two.is_some() {
                // The digraph's bytes as written (Dž, DŽ or dž).
                rest.chars().take(2).map(char::len_utf8).sum()
            } else {
                len
            };
            rest = &rest[step..];
        }
    }
    n
}

pub fn command(shell: &Shell, arg: &str) {
    let mut words = arg.split_whitespace();
    let first = words.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    if first.is_empty() {
        let t = get();
        if t.is_empty() {
            println!(
                "{}",
                tr(
                    "Ostava je prazna. CLIP <tekst>, CLIP LAST (ceo izlaz poslednje naredbe) ili klik na redove u Neo DOS prozoru.",
                    "The clipboard is empty. CLIP <text>, CLIP LAST (the last command's whole output) or a click on lines in the Neo DOS window."
                )
            );
        } else {
            println!("{} ({} {}):", tr("Ostava", "Clipboard"), t.len(), tr("bajtova", "bytes"));
            println!("{}", t);
        }
        return;
    }
    if is("last", "poslednje") {
        let n = unsafe { LAST_LEN };
        let last = unsafe { &*core::ptr::addr_of!(LAST) };
        let got = set(&last[..n]);
        println!(
            "{} {} {}",
            tr("Ceo izlaz poslednje naredbe je u ostavi:", "The last command's whole output is in the clipboard:"),
            got,
            tr("bajtova (Ctrl+V u Neo DOS prozoru ga kuca).", "bytes (Ctrl+V in the Neo DOS window types it).")
        );
        return;
    }
    if is("latin", "latinica") || is("cyrillic", "cirilica") {
        let mut out = [0u8; 16 * 1024];
        let mut copy = [0u8; 8 * 1024];
        let t = get();
        let k = t.len().min(copy.len());
        copy[..k].copy_from_slice(&t.as_bytes()[..k]);
        let text = core::str::from_utf8(&copy[..k]).unwrap_or("");
        let n = if is("latin", "latinica") { to_latin(text, &mut out) } else { to_cyrillic(text, &mut out) };
        set(&out[..n]);
        println!("{}", core::str::from_utf8(&out[..n]).unwrap_or(""));
        return;
    }
    if is("save", "sacuvaj") {
        let Some(file) = words.next() else {
            println!("CLIP SAVE <file>");
            return;
        };
        let Some((v, path)) = shell.resolve(file) else {
            println!("{}: {}", file, tr("nema takvog diska.", "no such volume."));
            return;
        };
        let mut out = [0u8; 16 * 1024 + 128];
        let name_len = path.len().min(100);
        out[..name_len].copy_from_slice(&path.as_bytes()[..name_len]);
        let t = get();
        let n = t.len().min(16 * 1024);
        out[name_len..name_len + n].copy_from_slice(&t.as_bytes()[..n]);
        match neo_rt::put(VOLUMES[v].1, &out[..name_len + n], name_len) {
            Ok(_) => println!(
                "{} {} ({} {})",
                tr("Ostava upisana u", "Clipboard written to"),
                file,
                n,
                tr("bajtova", "bytes")
            ),
            Err(e) => Shell::say_write_error(path, e),
        }
        return;
    }
    if is("load", "ucitaj") {
        let Some(file) = words.next() else {
            println!("CLIP LOAD <file>");
            return;
        };
        let Some(f) = shell.open(file) else {
            no_file(file);
            return;
        };
        let mut buf = [0u8; 16 * 1024];
        let mut n = 0;
        while n < buf.len() {
            match neo_rt::read(f, &mut buf[n..], n as u64) {
                Ok(k @ 1..) => n += k,
                _ => break,
            }
        }
        let _ = neo_rt::close(f);
        let got = set(&buf[..n]);
        println!("{} {} ({} {})", tr("U ostavi je", "In the clipboard:"), file, got, tr("bajtova", "bytes"));
        return;
    }
    // CLIP <text>: the rest of the line, as typed.
    let got = set(arg.as_bytes());
    println!("{} {} {}", tr("U ostavi:", "In the clipboard:"), got, tr("bajtova", "bytes"));
}

/// `CLIPS` (SR `ISECCI`), step 218: the clipboard's history, newest first,
/// kept by the kernel (12 texts, the pinned ones stay). `CLIPS <n>` puts
/// text n back in the clipboard, `CLIPS PIN <n>` and `UNPIN <n>` pin it,
/// `CLIPS CLEAR` forgets what is not pinned.
///
/// Inspired by: Clips (MorphOS, to be checked), the Windows clipboard
/// history Win+V (Windows 10 1809, 2018), ClipX (Windows, 2000s),
/// Klipper (KDE, 1998).
/// Step 1237: the clipboard's text without its dress: HTML tags and
/// entities, Markdown stars and hashes, curly quotes, hard spaces.
pub fn plain(text: &str, out: &mut [u8]) -> usize {
    const ENTITIES: [(&str, &str); 6] =
        [("&nbsp;", " "), ("&amp;", "&"), ("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'")];
    let mut n = 0;
    let mut tag = false;
    let mut line_start = true;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if tag {
            tag = c != '>';
            continue;
        }
        if c == '&' {
            if let Some((e, r)) = ENTITIES.iter().find(|(e, _)| rest.starts_with(&e[1..])) {
                rest = &rest[e.len() - 1..];
                push_str(out, &mut n, r);
                line_start = false;
                continue;
            }
        }
        let out_c = match c {
            '<' if rest.starts_with(|x: char| x.is_ascii_alphabetic() || x == '/' || x == '!') => {
                tag = true;
                None
            }
            '*' => None,
            '#' if line_start => None,
            ' ' if line_start => None,
            '\u{a0}' => Some(' '),
            '\u{2018}' | '\u{2019}' => Some('\''),
            '\u{201c}' | '\u{201d}' | '\u{201e}' => Some('"'),
            '\u{2013}' | '\u{2014}' => Some('-'),
            _ => Some(c),
        };
        if let Some(o) = out_c {
            push(out, &mut n, o);
            line_start = o == '\n';
        }
    }
    n
}

fn push_str(out: &mut [u8], n: &mut usize, s: &str) {
    for c in s.chars() {
        push(out, n, c);
    }
}

pub fn clips(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    if first.eq_ignore_ascii_case("plain")
        || first.eq_ignore_ascii_case("obicno")
        || first.eq_ignore_ascii_case("obično")
    {
        // CLIPS PLAIN (step 1237): the clip again, as plain text.
        let mut text = [0u8; 8192];
        let got = get();
        let k = got.len().min(text.len());
        text[..k].copy_from_slice(&got.as_bytes()[..k]);
        let src = core::str::from_utf8(&text[..k]).unwrap_or("");
        let mut out = [0u8; 8192];
        let n = plain(src, &mut out);
        set(&out[..n]);
        println!(
            "{} {} {} {}",
            crate::tr("Isečak je sada običan tekst:", "The clip is plain text now:"),
            n,
            crate::tr("bajtova od", "bytes of"),
            k
        );
        return;
    }
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    let ask = |words: &str| -> &'static str {
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
        let k = words.len().min(60);
        buf[..k].copy_from_slice(&words.as_bytes()[..k]);
        buf[k] = 0;
        let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_CLIP, &mut buf[..]).unwrap_or(0).min(buf.len());
        core::str::from_utf8(&buf[..n]).unwrap_or("")
    };
    let mut line = [0u8; 40];
    let mut say = |word: &str, n: &str| -> &'static str {
        let mut k = 0;
        for part in [word, "\n", n] {
            let b = part.as_bytes();
            let m = b.len().min(line.len() - k);
            line[k..k + m].copy_from_slice(&b[..m]);
            k += m;
        }
        ask(core::str::from_utf8(&line[..k]).unwrap_or(""))
    };
    if is("pin", "zakaci") || is("unpin", "otkaci") {
        let n = w.next().unwrap_or("");
        let r = say(if is("pin", "zakaci") { "pin" } else { "unpin" }, n);
        if r.starts_with("ok") {
            let pin = is("pin", "zakaci");
            println!(
                "{} {} {}.",
                tr("Isečak", "Clip"),
                n,
                if pin { tr("zakačen", "pinned") } else { tr("otkačen", "unpinned") }.as_str()
            );
        } else {
            println!("{}", tr("Nema tog isečka.", "No such clip."));
        }
        return;
    }
    if is("clear", "ocisti") {
        say("clear", "");
        println!("{}", tr("Isečci očišćeni (zakačeni ostaju).", "Clips cleared (pinned ones stay)."));
        return;
    }
    if let Ok(n) = first.parse::<usize>() {
        let r = say("pick", first);
        if r.starts_with("ok") {
            println!(
                "{} {} {}",
                tr("Isečak", "Clip"),
                n,
                tr("je opet u ostavi (Ctrl+V ga kuca).", "is in the clipboard again (Ctrl+V types it).")
            );
        } else {
            println!("{}", tr("Nema tog isečka.", "No such clip."));
        }
        return;
    }
    if !first.is_empty() && !is("list", "spisak") {
        println!("CLIPS [<n> | PIN <n> | UNPIN <n> | CLEAR]");
        return;
    }
    let list = say("clips", "");
    if list.is_empty() {
        println!(
            "{}",
            tr(
                "Isečaka još nema: sve što ide u ostavu (CLIP, izbor mišem) ostaje ovde.",
                "No clips yet: everything put in the clipboard (CLIP, a mouse pick) is kept here."
            )
        );
        return;
    }
    println!("{}", tr("Isečci (najnoviji prvi, * zakačen):", "Clips (newest first, * pinned):"));
    for l in list.lines() {
        let mut f = l.splitn(4, ' ');
        let (Some(n), Some(pin), Some(len), text) = (f.next(), f.next(), f.next(), f.next().unwrap_or("")) else {
            continue;
        };
        println!("  {:>2}{} {:<62} {} {}", n, if pin == "1" { "*" } else { " " }, text, len, tr("B", "B"));
    }
    println!(
        "{}",
        tr(
            "CLIPS <broj> vraća isečak u ostavu; Win+V na Traci uskoro.",
            "CLIPS <n> puts a clip back; Win+V on the Bar later."
        )
    );
}
