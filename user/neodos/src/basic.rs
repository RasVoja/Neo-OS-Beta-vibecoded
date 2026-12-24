//! `BASIC` (step 865): Neo BASIC from neo-basic.library inside Neo DOS.
//! `BASIC <file>` runs a program file, `BASIC <statements>` runs one line
//! (`BASIC FOR I=1 TO 3: PRINT I: NEXT`). `DOS "…"` in a program runs a
//! Neo DOS command, `LUX "…"` a program's action: the same library gives
//! any Neo program its macros.
//!
//! Inspired by: ARexx in every Amiga program (1987), VBA (Microsoft,
//! 1993), SuperBASIC (Sinclair QL, 1984).

use crate::{command, tr, History, Shell};
use neo_rt::{print, println};

struct DosHost<'a> {
    shell: &'a mut Shell,
    hist: &'a History,
    depth: u8,
}

impl neo_basic::Host for DosHost<'_> {
    fn print(&mut self, text: &str) {
        print!("{}", text);
    }

    fn dos(&mut self, cmd: &str) -> i64 {
        let mut copy = [0u8; 120];
        let k = cmd.len().min(120);
        copy[..k].copy_from_slice(&cmd.as_bytes()[..k]);
        let cmd = core::str::from_utf8(&copy[..k]).unwrap_or("");
        command(self.shell, self.hist, cmd, self.depth + 1).unwrap_or(0)
    }

    fn lux(&mut self, words: &str) -> i64 {
        crate::libapis::lux(self.shell, self.hist, words);
        0
    }

    /// BEEP (step 264): a soft square tone through kernel call 40 (24 kHz
    /// mono, HD Audio or USB sound).
    fn beep(&mut self, ms: i64, hz: i64) {
        crate::access::caption("Zvuk: BASIC BEEP", "Sound: BASIC BEEP");
        let clip = unsafe { &mut *core::ptr::addr_of_mut!(TONE) };
        let n = (24 * ms as usize).min(clip.len() / 2);
        let half = (12_000 / hz.max(1)) as usize;
        for k in 0..n {
            // Square wave at a quarter of full scale, with 5 ms edges.
            let edge = (k.min(n - k) as i32 * 4000 / 120).min(4000) as i16;
            let v: i16 = if (k / half.max(1)) % 2 == 0 { edge } else { -edge };
            clip[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
        }
        let _ = neo_rt::hardware(crate::KEYBOARD, 40, &mut clip[..2 * n]);
    }

    /// OPEN #n (step 260): a channel is a 4 KB buffer; a read loads the
    /// file, a write keeps it until CLOSE.
    fn open(&mut self, ch: usize, path: &str, mode: u8) -> bool {
        let c = unsafe { &mut (*core::ptr::addr_of_mut!(CHAN))[ch % CH] };
        c.len = 0;
        c.at = 0;
        c.mode = mode;
        let k = path.len().min(c.path.len());
        c.path[..k].copy_from_slice(&path.as_bytes()[..k]);
        c.plen = k;
        if mode != 1 {
            match self.shell.read_all(path, &mut c.buf) {
                Some(n) => c.len = n,
                None if mode == 2 => {}
                None => return false,
            }
        } else if self.shell.resolve(path).is_none() {
            return false;
        }
        c.open = true;
        true
    }

    fn write(&mut self, ch: usize, text: &str) -> bool {
        let c = unsafe { &mut (*core::ptr::addr_of_mut!(CHAN))[ch % CH] };
        if !c.open || c.mode == 0 {
            return false;
        }
        let k = text.len().min(c.buf.len() - c.len);
        c.buf[c.len..c.len + k].copy_from_slice(&text.as_bytes()[..k]);
        c.len += k;
        k == text.len()
    }

    fn read_line(&mut self, ch: usize, buf: &mut [u8]) -> Option<usize> {
        let c = unsafe { &mut (*core::ptr::addr_of_mut!(CHAN))[ch % CH] };
        if !c.open || c.at >= c.len {
            return None;
        }
        let rest = &c.buf[c.at..c.len];
        let line = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
        c.at += line + 1;
        let mut n = line.min(buf.len());
        if n > 0 && rest[n - 1] == b'\r' {
            n -= 1;
        }
        buf[..n].copy_from_slice(&rest[..n]);
        Some(n)
    }

    fn close(&mut self, ch: usize) {
        let c = unsafe { &mut (*core::ptr::addr_of_mut!(CHAN))[ch % CH] };
        if c.open && c.mode != 0 {
            let path = core::str::from_utf8(&c.path[..c.plen]).unwrap_or("");
            self.shell.put(path, &c.buf[..c.len]);
        }
        c.open = false;
    }
}

/// BEEP's tone: one second at 24 kHz.
static mut TONE: [u8; 48_000] = [0; 48_000];

/// Channels #1 to #8 share four buffers (#n and #n+4 are one: a program
/// keeps at most four open at once).
const CH: usize = 4;
struct Chan {
    open: bool,
    mode: u8,
    path: [u8; 80],
    plen: usize,
    buf: [u8; 4096],
    len: usize,
    at: usize,
}
const NO_CHAN: Chan = Chan { open: false, mode: 0, path: [0; 80], plen: 0, buf: [0; 4096], len: 0, at: 0 };
static mut CHAN: [Chan; CH] = [NO_CHAN; CH];

static mut PROGRAM: [u8; 8192] = [0; 8192];

pub fn basic(shell: &mut Shell, hist: &History, arg: &str, depth: u8) {
    let arg = arg.trim();
    if arg.is_empty() {
        println!(
            "{}",
            tr(
                "Neo BASIC (neo-basic.library): BASIC <fajl> pušta program, BASIC <naredbe> jedan red. Primer: BASIC FOR I=1 TO 3: PRINT I: NEXT",
                "Neo BASIC (neo-basic.library): BASIC <file> runs a program, BASIC <statements> one line. Example: BASIC FOR I=1 TO 3: PRINT I: NEXT"
            )
        );
        return;
    }
    // RENUM <file> [start] [step] (step 265): the program numbered anew.
    let mut words = arg.split_whitespace();
    let first_word = words.next().unwrap_or("");
    if first_word.eq_ignore_ascii_case("renum") {
        renum(shell, words.next().unwrap_or(""), words.next(), words.next());
        return;
    }
    // SHOW <file> [EN|SR|CIR] (step 815): the keywords in one language.
    if first_word.eq_ignore_ascii_case("show") || first_word.eq_ignore_ascii_case("prikazi") {
        show(shell, words.next().unwrap_or(""), words.next());
        return;
    }
    // A file when the word names one, otherwise the line itself.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(PROGRAM) };
    let first = arg.split(' ').next().unwrap_or("");
    let mut text = arg;
    if !first.contains('"') {
        if let Some((v, path)) = shell.resolve(first) {
            let n = crate::envver::read_small(crate::VOLUMES[v].1, path, buf);
            if n > 0 {
                text = core::str::from_utf8(&buf[..n]).unwrap_or("");
            }
        }
    }
    let mut copy = [0u8; 160];
    if core::ptr::eq(text, arg) {
        // Keep the line apart from the shell's own buffer.
        let k = arg.len().min(copy.len());
        copy[..k].copy_from_slice(&arg.as_bytes()[..k]);
        text = core::str::from_utf8(&copy[..k]).unwrap_or("");
    }
    // Step 815: a program written with Serbian keywords runs as well.
    let english = unsafe { &mut *core::ptr::addr_of_mut!(ENGLISH) };
    if neo_basic::is_serbian(text) {
        if let Ok(n) = neo_basic::keywords(text, neo_basic::Words::English, english) {
            text = core::str::from_utf8(&english[..n]).unwrap_or(text);
        }
    }
    let mut b = match neo_basic::Basic::new(text) {
        Ok(b) => b,
        Err(e) => {
            println!("Neo BASIC: {} ({} {})", tr(e.serbian(), e.what), tr("red", "line"), e.line);
            return;
        }
    };
    let mut host = DosHost { shell, hist, depth };
    if let Err(e) = b.run(&mut host) {
        println!();
        println!("Neo BASIC: {} ({} {})", tr(e.serbian(), e.what), tr("red", "line"), e.line);
    }
}

/// BASIC RENUM <file> [start] [step] (step 265): line numbers anew, the
/// jumps changed with them; the old program stays as <file>.old.
fn renum(shell: &mut Shell, file: &str, start: Option<&str>, step: Option<&str>) {
    if file.is_empty() {
        println!("BASIC RENUM <file> [start] [step]  (10 10)");
        return;
    }
    let start = start.and_then(|v| v.parse().ok()).unwrap_or(10u32);
    let step = step.and_then(|v| v.parse().ok()).unwrap_or(10u32).max(1);
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(PROGRAM) };
    let Some(n) = shell.read_all(file, buf) else {
        crate::no_file(file);
        return;
    };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(RENUM_OUT) };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    match neo_basic::renum(text, start, step, out) {
        Ok(m) => {
            let mut old = crate::Txt::new();
            old.push(file);
            old.push(".old");
            shell.put(old.as_str(), &buf[..n]);
            if shell.put(file, &out[..m]) {
                let lines = out[..m].iter().filter(|&&b| b == b'\n').count();
                println!(
                    "{} {} ({} {}, {} {}; {} {}.old)",
                    tr("Prenumerisano:", "Renumbered:"),
                    file,
                    lines,
                    tr("redova", "lines"),
                    start,
                    step,
                    tr("staro je u", "the old one is"),
                    file
                );
            }
        }
        Err(e) => println!("BASIC RENUM: {}", e),
    }
}

static mut RENUM_OUT: [u8; 8192] = [0; 8192];

/// The program with English keywords, when it was written in Serbian.
static mut ENGLISH: [u8; 8192] = [0; 8192];

/// Which language BASIC SHOW uses when none is named: ENVARC:basickw
/// (LANG KEYWORDS SR|EN|CIR).
fn chosen_words(word: Option<&str>) -> neo_basic::Words {
    let w = word.unwrap_or_else(|| crate::looks::now_text(b"basickw"));
    if w.eq_ignore_ascii_case("sr") || w.eq_ignore_ascii_case("lat") {
        neo_basic::Words::Latin
    } else if w.eq_ignore_ascii_case("cir") || w.eq_ignore_ascii_case("cyr") || w.eq_ignore_ascii_case("ćir") {
        neo_basic::Words::Cyrillic
    } else {
        neo_basic::Words::English
    }
}

/// BASIC SHOW <file> [EN|SR|CIR] (step 815): the program is kept in one
/// form and shown in the language picked; the file does not change.
fn show(shell: &mut Shell, file: &str, word: Option<&str>) {
    if file.is_empty() {
        println!("BASIC SHOW <{}> [EN|SR|CIR]   LANG KEYWORDS EN|SR|CIR", tr("fajl", "file"));
        return;
    }
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(PROGRAM) };
    let Some(n) = shell.read_all(file, buf) else {
        crate::no_file(file);
        return;
    };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(RENUM_OUT) };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    match neo_basic::keywords(text, chosen_words(word), out) {
        Ok(k) => println!("{}", core::str::from_utf8(&out[..k]).unwrap_or("").trim_end()),
        Err(e) => println!("BASIC SHOW: {}", e),
    }
}

/// LANG KEYWORDS EN|SR|CIR (step 815): the language BASIC SHOW uses.
pub fn lang_keywords(arg: &str) {
    let w = arg.trim();
    let value = match chosen_words(Some(w)) {
        neo_basic::Words::Latin => "sr",
        neo_basic::Words::Cyrillic => "cir",
        neo_basic::Words::English if w.eq_ignore_ascii_case("en") => "en",
        _ => {
            println!(
                "LANG KEYWORDS EN|SR|CIR  ({} {})",
                tr("sada", "now"),
                match crate::looks::now_text(b"basickw") {
                    "" => "en",
                    t => t,
                }
            );
            return;
        }
    };
    crate::looks::keep("basickw", value);
    println!(
        "{} {}",
        tr("Reči Neo BASIC-a za prikaz:", "Neo BASIC keywords shown in:"),
        match value {
            "sr" => tr("srpski, latinica", "Serbian, Latin"),
            "cir" => tr("srpski, ćirilica", "Serbian, Cyrillic"),
            _ => tr("engleski", "English"),
        }
    );
}
