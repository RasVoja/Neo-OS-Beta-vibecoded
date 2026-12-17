//! File notes and character sets (steps 764 and 248, docs/MORPHOS.md M13
//! and docs/NEO-DOS.md).
//!
//! - 764: `FILENOTE <file> "<note>"` puts a note on a file, `FILENOTE
//!   <file>` shows it, `FILENOTE <file> ""` takes it away, `FILENOTE LIST`
//!   lists them, `FILENOTE FIND <word>` finds files by their notes; `DIR`
//!   shows a file's note under it (`: note`, as AmigaDOS LIST does). The
//!   notes are kept in `DH0:filenotes` (one line per file: `VOLUME:path`,
//!   a tab, the note) until diskfs gets extended attributes.
//! - 248: `CHARSETCONVERT <from|AUTO> <to> <file> [<new file>]` turns old
//!   texts in CP1250, CP1251, ISO-8859-2/5, CP852, CP855 or YUSCII into
//!   UTF-8 and back (neo-locale.library's charset part), `CHARSETCONVERT
//!   GUESS <file>` says which set a file looks like, `CHARSETCONVERT LIST`
//!   the sets.
//!
//! Inspired by: FILENOTE and the comment of a file (AmigaDOS, 1985),
//! Ambient's Comment column (MorphOS), CharsetConvert (MorphOS), iconv
//! (Unix).

use crate::{tr, Shell, DH0, VOLUMES};
use neo_locale::charset::{self, Charset};
use neo_rt::println;

const FILE: &str = "filenotes";
const SIZE: usize = 16 * 1024;
static mut NOTES: [u8; SIZE] = [0; SIZE];
static mut LEN: usize = 0;

fn notes() -> &'static [u8] {
    unsafe { &(&*core::ptr::addr_of!(NOTES))[..LEN] }
}

/// Reads DH0:filenotes into memory (DIR and FILENOTE call it).
pub fn load() {
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(NOTES) };
    let mut n = 0;
    if let Ok(h) = neo_rt::open(VOLUMES[DH0].1, FILE) {
        while n < SIZE {
            match neo_rt::read(h, &mut buf[n..], n as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        let _ = neo_rt::close(h);
    }
    unsafe { LEN = n };
}

/// The key of a file: `VOLUME:path`.
fn key<'a>(v: usize, path: &str, out: &'a mut [u8; 140]) -> &'a [u8] {
    let vol = VOLUMES[v].0.as_bytes();
    let mut n = 0;
    for &b in vol.iter().chain(b":".iter()).chain(path.as_bytes()) {
        if n < out.len() {
            out[n] = b;
            n += 1;
        }
    }
    &out[..n]
}

/// The note of a file, if it has one.
pub fn note(v: usize, path: &str) -> Option<&'static str> {
    let mut k = [0u8; 140];
    let k = key(v, path, &mut k);
    notes().split(|b| *b == b'\n').find_map(|line| {
        let tab = line.iter().position(|b| *b == b'\t')?;
        line[..tab].eq_ignore_ascii_case(k).then(|| core::str::from_utf8(&line[tab + 1..]).ok()).flatten()
    })
}

/// Writes the notes without `skip_key`'s line, plus `add` if given.
fn save(skip_key: &[u8], add: Option<(&[u8], &str)>) -> bool {
    let mut out = [0u8; SIZE + 300];
    let mut n = FILE.len();
    out[..n].copy_from_slice(FILE.as_bytes());
    for line in notes().split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
        let tab = line.iter().position(|b| *b == b'\t').unwrap_or(line.len());
        if line[..tab].eq_ignore_ascii_case(skip_key) {
            continue;
        }
        if n + line.len() + 1 > out.len() {
            break;
        }
        out[n..n + line.len()].copy_from_slice(line);
        out[n + line.len()] = b'\n';
        n += line.len() + 1;
    }
    if let Some((k, text)) = add {
        if n + k.len() + text.len() + 2 > SIZE + FILE.len() {
            println!("FILENOTE: {}", tr("beleške su pune (16 KB).", "the notes are full (16 KB)."));
            return false;
        }
        for part in [k, b"\t", text.as_bytes(), b"\n"] {
            out[n..n + part.len()].copy_from_slice(part);
            n += part.len();
        }
    }
    match neo_rt::put(VOLUMES[DH0].1, &out[..n], FILE.len()) {
        Ok(_) => {
            load();
            true
        }
        Err(e) => {
            Shell::say_write_error("DH0:filenotes", e);
            false
        }
    }
}

/// FILENOTE <file> ["<note>"] | LIST | FIND <word>.
pub fn filenote(shell: &Shell, arg: &str) {
    load();
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg, ""));
    if first.is_empty() {
        println!(
            "FILENOTE <{}> [\"<{}>\"] | LIST | FIND <{}>",
            tr("fajl", "file"),
            tr("beleška", "note"),
            tr("reč", "word")
        );
        return;
    }
    if first.eq_ignore_ascii_case("list") || first.eq_ignore_ascii_case("find") {
        let word = if first.eq_ignore_ascii_case("find") { rest } else { "" };
        let mut count = 0;
        for line in notes().split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
            let text = core::str::from_utf8(line).unwrap_or("");
            let (file, note) = text.split_once('\t').unwrap_or((text, ""));
            if !word.is_empty() && !contains_folded(note, word) && !contains_folded(file, word) {
                continue;
            }
            println!("  {:<28} : {}", file, note);
            count += 1;
        }
        println!("{} {}", count, tr("beležaka.", "notes."));
        return;
    }
    let Some((v, path)) = shell.resolve(first) else {
        println!("{}: no such volume", first);
        return;
    };
    let exists = neo_rt::open(VOLUMES[v].1, path).map(|h| neo_rt::close(h)).is_ok();
    if !exists {
        crate::no_file(first);
        return;
    }
    let mut k = [0u8; 140];
    let k = key(v, path, &mut k);
    if rest.is_empty() {
        match note(v, path) {
            Some(n) => println!("{} : {}", first, n),
            None => println!("{}: {}", first, tr("nema belešku.", "has no note.")),
        }
        return;
    }
    let text = rest.trim_matches('"');
    if text.contains('\t') || text.contains('\n') || text.len() > 80 {
        println!("FILENOTE: {}", tr("beleška je jedan red do 80 znakova.", "a note is one line of 80 signs at most."));
        return;
    }
    if text.is_empty() {
        if save(k, None) {
            println!("{}: {}", first, tr("beleška uklonjena.", "note taken away."));
        }
    } else if save(k, Some((k, text))) {
        println!("{} : {}", first, text);
    }
}

/// Whether `text` holds `word`, without minding case (ASCII).
fn contains_folded(text: &str, word: &str) -> bool {
    let (t, w) = (text.as_bytes(), word.as_bytes());
    !w.is_empty() && t.windows(w.len()).any(|x| x.eq_ignore_ascii_case(w))
}

// ---- 248: CHARSETCONVERT ----------------------------------------------

const BIG: usize = 256 * 1024;
static mut IN: [u8; BIG] = [0; BIG];
static mut OUT: [u8; BIG * 3 + 64] = [0; BIG * 3 + 64];

/// CHARSETCONVERT <from|AUTO> <to> <file> [<new file>] | GUESS <file> | LIST.
pub fn charsetconvert(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace().filter(|x| !x.eq_ignore_ascii_case("from") && !x.eq_ignore_ascii_case("to"));
    let first = w.next().unwrap_or("");
    if first.is_empty() || first.eq_ignore_ascii_case("list") {
        println!(
            "CHARSETCONVERT <{}|AUTO> <{}> <{}> [<{}>] | GUESS <{}>",
            tr("iz", "from"),
            tr("u", "to"),
            tr("fajl", "file"),
            tr("novi fajl", "new file"),
            tr("fajl", "file")
        );
        for c in [
            Charset::Utf8,
            Charset::Cp1250,
            Charset::Cp1251,
            Charset::Iso8859_2,
            Charset::Iso8859_5,
            Charset::Cp852,
            Charset::Cp855,
            Charset::Yuscii,
        ] {
            let names = charset::NAMES.iter().filter(|(_, k)| *k == c).map(|(n, _)| *n);
            let mut line = [0u8; 60];
            let mut n = 0;
            for name in names {
                for &b in name.as_bytes().iter().chain(b" ".iter()) {
                    if n < line.len() {
                        line[n] = b;
                        n += 1;
                    }
                }
            }
            println!("  {:<28} {}", charset::name(c), core::str::from_utf8(&line[..n]).unwrap_or(""));
        }
        return;
    }
    let read = |file: &str| -> Option<&'static [u8]> {
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(IN) };
        let n = shell.read_all(file, buf);
        if n.is_none() {
            crate::no_file(file);
        }
        n.map(|n| &buf[..n])
    };
    if first.eq_ignore_ascii_case("guess") {
        let Some(file) = w.next() else { return };
        let Some(text) = read(file) else { return };
        match charset::guess(text) {
            Some(c) => println!("{}: {} {}", file, tr("izgleda kao", "looks like"), charset::name(c)),
            None => {
                println!("{}: {}", file, tr("samo ASCII, isto u svakom skupu.", "plain ASCII, the same in every set."))
            }
        }
        return;
    }
    let (Some(to), Some(file)) = (w.next(), w.next()) else {
        println!(
            "CHARSETCONVERT <{}|AUTO> <{}> <{}> [<{}>]",
            tr("iz", "from"),
            tr("u", "to"),
            tr("fajl", "file"),
            tr("novi fajl", "new file")
        );
        return;
    };
    let target = w.next();
    let Some(to) = charset::by_name(to) else {
        println!("CHARSETCONVERT: {} {} (CHARSETCONVERT LIST)", to, tr("nije poznat skup", "is not a set Neo knows"));
        return;
    };
    let Some(text) = read(file) else { return };
    let from = if first.eq_ignore_ascii_case("auto") {
        let g = charset::guess(text).unwrap_or(Charset::Utf8);
        println!("{}: {} {}", file, tr("izgleda kao", "looks like"), charset::name(g));
        g
    } else {
        match charset::by_name(first) {
            Some(c) => c,
            None => {
                println!(
                    "CHARSETCONVERT: {} {} (CHARSETCONVERT LIST)",
                    first,
                    tr("nije poznat skup", "is not a set Neo knows")
                );
                return;
            }
        }
    };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    let start = match target {
        Some(t) => match shell.resolve(t) {
            Some((_, p)) => {
                out[..p.len()].copy_from_slice(p.as_bytes());
                p.len()
            }
            None => {
                println!("{}: no such volume", t);
                return;
            }
        },
        None => 0,
    };
    let d = charset::convert(from, to, text, &mut out[start..]);
    match target {
        None => {
            // On the screen: only UTF-8 shows right.
            if to != Charset::Utf8 {
                println!(
                    "CHARSETCONVERT: {}",
                    tr(
                        "na ekran samo u UTF-8; daj ime novog fajla.",
                        "to the screen only as UTF-8; give a new file's name."
                    )
                );
                return;
            }
            let shown = &out[..d.written];
            crate::print_text(shown.strip_suffix(b"\n").unwrap_or(shown), false);
            println!("");
        }
        Some(t) => {
            let (v, _) = shell.resolve(t).unwrap_or((DH0, ""));
            match neo_rt::put(VOLUMES[v].1, &out[..start + d.written], start) {
                Ok(_) => println!(
                    "{} {} {} -> {}: {} {}, {} {}",
                    tr("Pretvoreno", "Converted"),
                    file,
                    charset::name(from),
                    charset::name(to),
                    d.written,
                    tr("bajtova", "bytes"),
                    d.lost,
                    tr("znakova bez mesta (?)", "signs with no place (?)")
                ),
                Err(e) => Shell::say_write_error(t, e),
            }
        }
    }
    if d.cut {
        println!(
            "CHARSETCONVERT: {}",
            tr("fajl je predug; pretvoren je početak.", "the file is too long; its start was converted.")
        );
    }
}
