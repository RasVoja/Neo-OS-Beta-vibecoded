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

    fn sound(&mut self, word: &str, out: &mut [u8]) -> usize {
        let mut t = neo_rt::lang::Txt::new();
        crate::hifi::basic(word, &mut t);
        let n = t.as_str().len().min(out.len());
        out[..n].copy_from_slice(&t.as_str().as_bytes()[..n]);
        n
    }
    fn synonyms(&mut self, word: &str, out: &mut [u8]) -> usize {
        crate::quillphrase::basic(self.shell, word, out)
    }
    fn lux(&mut self, words: &str) -> i64 {
        crate::libapis::lux(self.shell, self.hist, words);
        0
    }

    /// Step 1327: NEWOBJECT and the rest on neo-ui.library's objects, the
    /// same ones `UI` shows.
    fn ui(&mut self, op: u8, n: [i64; 4], words: &str) -> i64 {
        crate::ui::call(op, n, words)
    }

    /// Step 260: files through the shell's volumes (BOOT:, DH0:, RAM:...).
    fn file_read(&mut self, path: &str, offset: u64, buf: &mut [u8]) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        let Ok(f) = neo_rt::open(crate::VOLUMES[v].1, rel) else { return neo_basic::FILE_NOT_FOUND };
        let r = neo_rt::read(f, buf, offset).map_or(neo_basic::FILE_DENIED, |k| k as i64);
        crate::close_after(f, r)
    }

    fn file_size(&mut self, path: &str) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        let Ok(f) = neo_rt::open(crate::VOLUMES[v].1, rel) else { return neo_basic::FILE_NOT_FOUND };
        let r = neo_rt::file_size(f).map_or(neo_basic::FILE_DENIED, |k| k as i64);
        crate::close_after(f, r)
    }

    /// The disk writes whole files, so adding reads the file first: a
    /// channel's file can grow to about 8 KiB.
    fn file_write(&mut self, path: &str, data: &[u8], append: bool) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        let dir = crate::VOLUMES[v].1;
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(FILE) };
        let name = rel.len();
        if name + data.len() > buf.len() {
            return neo_basic::FILE_FULL;
        }
        buf[..name].copy_from_slice(rel.as_bytes());
        let mut n = name;
        if append {
            n += crate::envver::read_small(dir, rel, &mut buf[name..]);
        }
        if n + data.len() > buf.len() {
            return neo_basic::FILE_FULL;
        }
        buf[n..n + data.len()].copy_from_slice(data);
        n += data.len();
        neo_rt::put(dir, &buf[..n], name).map_or(neo_basic::FILE_DENIED, |_| 0)
    }

    fn file_delete(&mut self, path: &str) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        neo_rt::remove(crate::VOLUMES[v].1, rel).map_or(neo_basic::FILE_NOT_FOUND, |_| 0)
    }

    /// Step 260 (B19, B24): the volume's file list, for OPEN_DIR and the
    /// W... commands.
    fn file_list(&mut self, volume: &str, index: u64, buf: &mut [u8]) -> i64 {
        let Some((v, _)) = self.shell.resolve(volume) else { return -1 };
        neo_rt::list(crate::VOLUMES[v].1, index, buf).map_or(-1, |n| n.min(buf.len()) as i64)
    }

    /// Step 260 (B21): FUPDT, when the file was written.
    fn file_time(&mut self, path: &str) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return -1 };
        neo_rt::file_time(crate::VOLUMES[v].1, rel).map_or(-1, |t| t as i64)
    }

    /// Step 260: INPUT reads a line from the keyboard, as ASK does.
    fn read_line(&mut self, buf: &mut [u8]) -> i64 {
        let mut line = [0u8; crate::LINE_MAX];
        let mut h = crate::History {
            lines: [[0; crate::LINE_MAX]; crate::HISTORY],
            lens: [0; crate::HISTORY],
            count: 0,
            next: 0,
            loaded: 0,
        };
        let got = crate::read_line(crate::keys(), &mut line, &mut h).unwrap_or("");
        let k = got.len().min(buf.len());
        buf[..k].copy_from_slice(&got.as_bytes()[..k]);
        k as i64
    }

    /// Step 261: the wall clock in the zone set with TZ (UTC without one).
    fn now(&mut self) -> u64 {
        let utc = neo_rt::clock();
        let off = crate::nettools::offset(utc).map_or(0, |o| o.0);
        utc.saturating_add_signed(off)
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
}

/// BEEP's tone: one second at 24 kHz.
static mut TONE: [u8; 48_000] = [0; 48_000];

static mut PROGRAM: [u8; 8192] = [0; 8192];
/// Step 260: a channel's file while PRINT # adds to it (name, then contents).
static mut FILE: [u8; 8192] = [0; 8192];

pub fn basic(shell: &mut Shell, hist: &History, arg: &str, depth: u8) {
    let arg = arg.trim();
    if arg.is_empty() {
        println!(
            "{}",
            tr(
                "Neo BASIC (neo-basic.library): BASIC <fajl> pušta program, BASIC <naredbe> jedan red, BASIC LIST <fajl> ga pokazuje. Primer: BASIC FOR I=1 TO 3: PRINT I: NEXT",
                "Neo BASIC (neo-basic.library): BASIC <file> runs a program, BASIC <statements> one line, BASIC LIST <file> shows it. Example: BASIC FOR I=1 TO 3: PRINT I: NEXT"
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
    // Step 258 (B10): BASIC LIST <file> shows the program with its
    // keywords written out, the letters you may type in capitals.
    if let Some(file) = arg.get(..5).filter(|w| w.eq_ignore_ascii_case("list ")).map(|_| arg[5..].trim()) {
        let n = shell.resolve(file).map_or(0, |(v, path)| crate::envver::read_small(crate::VOLUMES[v].1, path, buf));
        if n == 0 {
            println!("{}: {}", file, tr("nema tog fajla", "no such file"));
            return;
        }
        let mut out = [0u8; 256];
        for line in core::str::from_utf8(&buf[..n]).unwrap_or("").lines() {
            println!("{}", neo_basic::show_keywords(line, &mut out));
        }
        return;
    }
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
    // Step 258: one Neo BASIC at a time (its machine and buffers are
    // static); BASIC from inside a BASIC program's DOS "…" is refused.
    if unsafe { BUSY } {
        println!("{}", tr("Neo BASIC već radi.", "Neo BASIC is already running."));
        return;
    }
    let copy = unsafe { &mut *core::ptr::addr_of_mut!(LINE) };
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
    // Both buffers are static, so the program text lives as long as needed.
    let text: &'static str = unsafe { &*(text as *const str) };
    // Safe: BUSY keeps anyone else out of the one machine.
    let b = machine();
    if let Err(e) = b.load(text) {
        println!("Neo BASIC: {} ({} {})", tr(e.serbian(), e.what), tr("red", "line"), e.line);
        return;
    }
    unsafe { BUSY = true };
    // Step 261: PRINT_USING and FDEC$ write 1.234,50 in Serbian, DATE$
    // and DAY$ give Serbian words.
    b.serbian(crate::dos_lang() >= 2);
    let mut host = DosHost { shell, hist, depth };
    let r = b.run(&mut host);
    unsafe { BUSY = false };
    let last = unsafe { &mut *core::ptr::addr_of_mut!(LAST) };
    last.what = None;
    if let Err(e) = r {
        println!();
        println!(
            "Neo BASIC: {} ({} {}). {}",
            tr(e.serbian(), e.what),
            tr("red", "line"),
            e.line,
            tr("HELP kaže više.", "HELP tells more.")
        );
        // Step 259 (B18): kept for HELP.
        last.what = Some(e);
        last.at = (0, 0);
        last.n = 0;
        if let Some((number, text, from, len)) = b.failed_at() {
            let k = text.len().min(last.text.len());
            let k = (0..=k).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(0);
            last.text[..k].copy_from_slice(&text.as_bytes()[..k]);
            last.n = k;
            last.number = number;
            last.at = (from, len);
        }
    }
}

/// Step 259 (B18): the last BASIC error, for HELP.
struct Last {
    what: Option<neo_basic::Error>,
    number: u32,
    text: [u8; 160],
    n: usize,
    at: (usize, usize),
}
static mut LAST: Last = Last { what: None, number: 0, text: [0; 160], n: 0, at: (0, 0) };

/// Step 259 (B18): HELP right after a BASIC program stopped with an
/// error: the line with the failing part marked, what went wrong in plain
/// words, and Dijana's tip. False when there is no such error (HELP then
/// lists the commands as always). Shown once.
pub fn help_after_error() -> bool {
    let last = unsafe { &mut *core::ptr::addr_of_mut!(LAST) };
    let Some(e) = last.what.take() else { return false };
    let sr = crate::dos_lang() >= 2;
    println!("Neo BASIC: {} ({} {})", if sr { e.serbian() } else { e.what }, tr("red", "line"), e.line);
    let text = core::str::from_utf8(&last.text[..last.n]).unwrap_or("");
    if !text.is_empty() {
        let mut lead = [0u8; 12];
        let mut k = 0;
        if last.number > 0 {
            let mut n = last.number;
            let mut d = [0u8; 10];
            let mut m = 0;
            while n > 0 || m == 0 {
                d[m] = b'0' + (n % 10) as u8;
                n /= 10;
                m += 1;
            }
            while m > 0 && k < lead.len() - 1 {
                m -= 1;
                lead[k] = d[m];
                k += 1;
            }
            lead[k] = b' ';
            k += 1;
        }
        let lead = core::str::from_utf8(&lead[..k]).unwrap_or("");
        println!("  {}{}", lead, text);
        let (from, len) = last.at;
        let mut mark = [b' '; 200];
        let start = 2 + lead.len() + from;
        let stop = (start + len).min(mark.len());
        mark[start.min(stop)..stop].fill(b'^');
        println!("{}", core::str::from_utf8(&mark[..stop]).unwrap_or(""));
    }
    println!("{}", e.explain(sr));
    neo_rt::dijana_tip(neo_rt::TIP_PROGRAM_FAILED);
    true
}

/// Step 258: the Neo BASIC machine lives here, not on the stack, which
/// is left for procedures calling procedures (programs have 64 KiB).
/// The interpreter, made on first use: as an uninitialised static it lies
/// in .bss, not 57 KB of .data in BOOT: (Zen check, round 19).
static mut MACHINE: core::mem::MaybeUninit<neo_basic::Basic<'static>> = core::mem::MaybeUninit::uninit();
static mut MACHINE_MADE: bool = false;

/// Never inlined: the 57 KB it makes the machine in would otherwise stay on
/// the stack for as long as the program runs, and a deep command (a PDF, a
/// long document) had no room left.
#[inline(never)]
fn machine() -> &'static mut neo_basic::Basic<'static> {
    // Safe: Neo DOS runs one command at a time; the value is written once
    // before the first reference to it is made.
    unsafe {
        let m = &mut *core::ptr::addr_of_mut!(MACHINE);
        if !MACHINE_MADE {
            m.write(neo_basic::Basic::empty());
            MACHINE_MADE = true;
        }
        m.assume_init_mut()
    }
}
static mut BUSY: bool = false;
/// A one-line program, apart from the shell's own line.
static mut LINE: [u8; 160] = [0; 160];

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
