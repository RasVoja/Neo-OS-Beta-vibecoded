//! Round 15's second parts and round 16 (24 December 2026): the
//! developer's guards and the everyday keepers.
//!
//! - `ENFORCER [ON|OFF] [TINY|SMALL|FULL] [DATESTAMP] [QUIET]` (SR
//!   `CUVAR`, step 1173, first part): how much a hit says, in
//!   RAM:hits.log, DH0:system/hits.log and on the screen. Inspired by:
//!   Enforcer V37 (Michael Sinz, Amiga, 1992 to 2001).
//! - `BEDEM` (English alias `MUNGWALL`, step 1174, first part): what the
//!   kernel heap's walls found this start (the boot menu's debug entry,
//!   `neo.mungwall`). Inspired by: Mungwall (Ewout Walraven, Amiga, 1993).
//! - `FINDHIT [LAST|<address>] [<program>]` (SR `NADJI`, step 1176, first
//!   part): an address becomes program + segment + offset, and the
//!   function when the program carries its symbols. Inspired by:
//!   SegTracker and FindHit (Michael Sinz, Amiga, 1992 to 2001).
//! - `PLAY <folder>` (SR `PUSTI`, step 1239, first part): every WAV in a
//!   folder in Wave (Talas), and the place kept, so a book goes on where
//!   it stopped. Inspired by: *Play in Winamp* (Nullsoft, 1997),
//!   audiobook bookmarks (Apple, iPod, 2003).
//! - `AUTOSAVE ON|OFF [<program>]`, `AUTOSAVE EVERY <seconds>` (step 1304,
//!   first part): keep the work by itself; Neo DOS's own state through
//!   the snapshots of 698. Inspired by: Palm OS, no Save (1996).
//! - `TOUR CARDS` (step 1204, first part): the five-card first tour,
//!   about 60 seconds, written first in Serbian. Inspired by: the
//!   Macintosh Guided Tour (1984).
//! - `LOCALECHECK [sr|en]` (step 1319, first part): strings that one
//!   language has and the other does not. Inspired by: OmegaT (2002).
//! - `DOWNLOADS [DO]` (SR `PREUZIMANJA`, step 1238, first part): the files
//!   in DH0:Downloads/ go where they belong. Inspired by: Plumber (Plan 9,
//!   Bell Labs, 1992).

use crate::looks::{keep, now_text};
use crate::{tr, Shell, Txt, VOLUMES};
use neo_rt::println;

fn first(arg: &str) -> (&str, &str) {
    let a = arg.trim();
    a.split_once(' ').map(|(x, y)| (x, y.trim())).unwrap_or((a, ""))
}

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

fn line_of(parts: &[&str]) -> Txt {
    let mut t = Txt::new();
    for p in parts {
        t.push(p);
    }
    t
}

fn fmt(args: core::fmt::Arguments) -> Txt {
    let mut t = Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut t, args);
    t
}

pub fn fmt_pub(args: core::fmt::Arguments) -> Txt {
    fmt(args)
}

// ------------------------------------------------------------ ENFORCER

/// The words of ENVARC:enforcer, "off" or "on" with options after `+`.
fn enforcer_has(word: &str) -> bool {
    now_text(b"enforcer").split('+').any(|w| w.eq_ignore_ascii_case(word))
}

pub fn enforcer_on() -> bool {
    enforcer_has("on")
}

/// The line a hit gets, following ENFORCER's options; the default (off)
/// is round 15's line: the time, the program and its Guru number.
pub fn hit_line(report: &str) -> Txt {
    let name = crate::report_field(report, "name");
    let guru = crate::report_field(report, "guru");
    let (y, mo, d, h, mi, s) = crate::from_unix(crate::local_time(neo_rt::clock()));
    let mut t = Txt::new();
    if enforcer_on() && enforcer_has("datestamp") {
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}-{:02}-{:02} ", y, mo, d));
    }
    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{:02}:{:02}:{:02} {}", h, mi, s, name));
    if !(enforcer_on() && enforcer_has("tiny")) {
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!(" #{}", guru));
    }
    if enforcer_on() && enforcer_has("full") {
        let _ = core::fmt::Write::write_fmt(
            &mut t,
            format_args!(
                " {} at {} addr {}",
                crate::report_field(report, "reason"),
                crate::report_field(report, "at"),
                crate::report_field(report, "detail")
            ),
        );
    }
    t
}

/// Says a new hit on the screen, unless ENFORCER is off or QUIET.
pub fn say_hit(line: &str) {
    if enforcer_on() && !enforcer_has("quiet") {
        println!("{} {}", tr("Čuvar, pogodak:", "Enforcer hit:"), line);
    }
}

#[inline(never)]
pub fn enforcer(arg: &str) {
    let words: [&str; 5] = ["on", "tiny", "small", "full", "datestamp"];
    let mut set = Txt::new();
    let mut any = false;
    for w in arg.split_whitespace() {
        any = true;
        let w = if word_is(w, &["uklj"]) { "on" } else { w };
        if word_is(w, &["off", "isklj"]) {
            set = line_of(&["off"]);
            break;
        }
        let known = words.iter().chain(["quiet"].iter()).find(|k| k.eq_ignore_ascii_case(w));
        let Some(k) = known else {
            println!("{}: {}", tr("Ne znam opciju", "Unknown option"), w);
            return;
        };
        if !set.as_str().is_empty() {
            set.push("+");
        }
        set.push(k);
    }
    if any {
        let mut v = set;
        if v.as_str() != "off" && !v.as_str().split('+').any(|w| w == "on") {
            v = line_of(&["on+", v.as_str()]);
        }
        keep("enforcer", v.as_str());
    }
    let off = tr("isključen (pogoci idu samo u RAM:hits.log)", "off (hits go to RAM:hits.log only)");
    println!(
        "{} {}",
        tr("Čuvar (Enforcer):", "Enforcer:"),
        if enforcer_on() { now_text(b"enforcer") } else { off.as_str() }
    );
    println!(
        "{}",
        tr(
            "ENFORCER ON [TINY|SMALL|FULL] [DATESTAMP] [QUIET] | OFF. Program koji pogreši Tvrđava i dalje zaustavlja (DEADLY uvek); ostali programi rade dalje. HITS pokazuje sve.",
            "ENFORCER ON [TINY|SMALL|FULL] [DATESTAMP] [QUIET] | OFF. Fortress still stops the program that did wrong (always DEADLY); the other programs go on. HITS shows them all."
        )
    );
}

// --------------------------------------------------------------- BEDEM

/// Goes through the kernel's log; `found` gets each line.
fn log_lines(found: &mut dyn FnMut(&str)) {
    let mut chunk = [0u8; 1024];
    let mut line = [0u8; 200];
    let (mut offset, mut n) = (0u64, 0usize);
    while let Ok(k) = neo_rt::read_log(crate::KEYBOARD, &mut chunk, offset) {
        if k == 0 {
            break;
        }
        offset += k as u64;
        for &b in &chunk[..k.min(chunk.len())] {
            if b == b'\n' {
                found(core::str::from_utf8(&line[..n]).unwrap_or(""));
                n = 0;
            } else if n < line.len() {
                line[n] = b;
                n += 1;
            }
        }
    }
}

/// (walls on, self-test line, walls broken) from the log.
pub fn bedem_state() -> (bool, usize) {
    let (mut on, mut broken) = (false, 0);
    log_lines(&mut |l| {
        if l.starts_with("Bedem (Mungwall): walls around") {
            on = true;
        } else if l.starts_with("Bedem: the wall") {
            broken += 1;
        }
    });
    (on, broken)
}

#[inline(never)]
pub fn bedem() {
    let mut any = false;
    log_lines(&mut |l| {
        if l.starts_with("Bedem") || l.starts_with("Self-test: Bedem") {
            println!("  {}", l);
            any = true;
        }
    });
    if !any {
        println!(
            "{}",
            tr(
                "Bedem (Mungwall) nije uključen u ovom startu. U meniju za start izaberi „debug (Bedem walls in the kernel heap)” (neo.mungwall): svaki blok kernel heap-a dobija zidove, a prepisan zid se javlja ovde i u BOOTLOG-u.",
                "Bedem (Mungwall) is not on for this start. In the start menu pick \"debug (Bedem walls in the kernel heap)\" (neo.mungwall): every kernel heap block gets walls, and a wall written over is said here and in BOOTLOG."
            )
        );
        return;
    }
    let (_, broken) = bedem_state();
    println!(
        "{} {}",
        broken,
        tr(
            "prepisanih zidova (u samotestu je jedan namerno).",
            "walls written over (with the self-test, one is on purpose)."
        )
    );
}

// ------------------------------------------------------------- FINDHIT

fn hex(s: &str) -> Option<u64> {
    let s = s.trim();
    let s = s.strip_prefix("0x").or_else(|| s.strip_prefix("$")).unwrap_or(s);
    u64::from_str_radix(s, 16).ok()
}

fn u16_at(b: &[u8], at: usize) -> usize {
    b.get(at..at + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize)
}
fn u32_at(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as u64)
}
fn u64_at(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 8).map_or(0, |x| u64::from_le_bytes(x.try_into().unwrap_or([0; 8])))
}

/// Where an address is in a program's ELF file: the segment's flags and
/// the offset in it, and the nearest function when there are symbols.
fn in_elf(elf: &[u8], addr: u64) -> Option<(Txt, Txt)> {
    if elf.get(..4) != Some(b"\x7fELF") || elf.get(4) != Some(&2) {
        return None;
    }
    let (phoff, phsz, phnum) = (u64_at(elf, 0x20) as usize, u16_at(elf, 0x36), u16_at(elf, 0x38));
    let mut seg = Txt::new();
    for i in 0..phnum.min(32) {
        let p = phoff + i * phsz;
        if u32_at(elf, p) != 1 {
            continue;
        }
        let (flags, vaddr, memsz) = (u32_at(elf, p + 4), u64_at(elf, p + 16), u64_at(elf, p + 40));
        if (vaddr..vaddr + memsz).contains(&addr) {
            let what = if flags & 1 != 0 {
                tr("kod", "code")
            } else if flags & 2 != 0 {
                tr("podaci", "data")
            } else {
                tr("podaci samo za čitanje", "read-only data")
            };
            seg = fmt(format_args!("{} +{:#x}", what, addr - vaddr));
        }
    }
    if seg.as_str().is_empty() {
        return None;
    }
    // The symbol table, if the program was built with it.
    let (shoff, shsz, shnum) = (u64_at(elf, 0x28) as usize, u16_at(elf, 0x3A), u16_at(elf, 0x3C));
    let mut func = Txt::new();
    let mut best = 0u64;
    for i in 0..shnum.min(64) {
        let s = shoff + i * shsz;
        if u32_at(elf, s + 4) != 2 {
            continue;
        }
        let (off, size, link, ent) =
            (u64_at(elf, s + 24) as usize, u64_at(elf, s + 32) as usize, u32_at(elf, s + 40) as usize, 24);
        let strs = shoff + link * shsz;
        let stroff = u64_at(elf, strs + 24) as usize;
        for k in 0..size / ent {
            let e = off + k * ent;
            let (name, info, value) =
                (u32_at(elf, e) as usize, elf.get(e + 4).copied().unwrap_or(0), u64_at(elf, e + 8));
            if info & 0xf == 2 && value <= addr && value > best {
                let n = elf.get(stroff + name..).unwrap_or(&[]);
                let end = n.iter().position(|&b| b == 0).unwrap_or(0).min(60);
                best = value;
                func = fmt(format_args!("{} +{:#x}", core::str::from_utf8(&n[..end]).unwrap_or("?"), addr - value));
            }
        }
    }
    Some((seg, func))
}

/// What a bare address is, by where it lies.
fn region(addr: u64) -> Txt {
    tr(
        if addr < 0x1000 {
            "prva strana: pokazivač koji nikad nije postavljen"
        } else if addr >= 0xffff_8000_0000_0000 || addr < 0x1_0000_0000 {
            "memorija kernela: nije programova"
        } else {
            "programov heap ili stek"
        },
        if addr < 0x1000 {
            "the first page: a pointer that was never set"
        } else if addr >= 0xffff_8000_0000_0000 || addr < 0x1_0000_0000 {
            "kernel memory: not the program's"
        } else {
            "the program's heap or stack"
        },
    )
}

#[inline(never)]
pub fn findhit(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    let mut report_buf = [0u8; 512];
    let report = match neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_LAST_STOP, &mut report_buf) {
        Ok(n) => core::str::from_utf8(&report_buf[..n.min(512)]).unwrap_or(""),
        Err(_) => "",
    };
    let (program, addrs): (&str, [Option<u64>; 2]) = if w.is_empty() || word_is(w, &["last", "zadnji", "poslednji"]) {
        if report.is_empty() {
            println!("{}", tr("Nijedan program nije zaustavljen u ovom startu.", "No program was stopped this start."));
            return;
        }
        (
            crate::report_field(report, "name"),
            [hex(crate::report_field(report, "at")), hex(crate::report_field(report, "detail"))],
        )
    } else {
        let Some(a) = hex(w) else {
            println!("FINDHIT [LAST | <{}> [<program>]]", tr("adresa", "address"));
            return;
        };
        (if rest.is_empty() { crate::report_field(report, "name") } else { rest }, [Some(a), None])
    };
    let path = line_of(&["BOOT:bin/", program]);
    let elf = crate::disc::big();
    let n = shell.read_all(path.as_str(), &mut elf[..]).unwrap_or(0);
    println!("{} {} ({})", tr("Program:", "Program:"), program, if n > 0 { path.as_str() } else { "?" });
    for (i, a) in addrs.iter().enumerate() {
        let Some(a) = *a else { continue };
        let label = if i == 0 { tr("mesto", "where") } else { tr("adresa", "address") };
        match in_elf(&elf[..n], a) {
            Some((seg, func)) => {
                println!("  {} {:#x}: {}", label, a, seg);
                if func.as_str().is_empty() {
                    println!(
                        "    {}",
                        tr(
                            "funkcija: program je bez simbola (napravljen sa strip); fajl i red dolaze sa neo-debug.library",
                            "function: the program carries no symbols (built with strip); the file and line come with neo-debug.library"
                        )
                    );
                } else {
                    println!("    {} {}", tr("funkcija:", "function:"), func);
                }
            }
            None => println!("  {} {:#x}: {}", label, a, region(a)),
        }
    }
}

// ---------------------------------------------------------------- PLAY

/// PLAY <folder> [FROM <n>]: plays the files in Wave one after another,
/// from the kept place on, keeping the place after each. Not inlined, so
/// its file list stays out of Neo DOS's command frame.
#[inline(never)]
pub fn play_folder(shell: &mut Shell, arg: &str) {
    // One song (step 1531): the Hi Fi Sound Box plays it.
    if crate::deck::kind_of(arg).is_some() {
        return crate::gramwin::gramophone(shell, arg);
    }
    let (folder, rest) = first(arg);
    if folder.is_empty() {
        println!("PLAY <{}/> [FROM <n>]", tr("fascikla", "folder"));
        return;
    }
    let folder =
        if folder.ends_with('/') || folder.ends_with(':') { line_of(&[folder]) } else { line_of(&[folder, "/"]) };
    let mut names: [Txt; 20] = core::array::from_fn(|_| Txt::new());
    let mut count = 0;
    let mut other = false;
    crate::bridges::each_file(shell, folder.as_str(), &mut |n| {
        other |= !n.contains('/') && crate::deck::kind_of(n).is_some();
        let wav = n.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case("wav"));
        if wav && count < names.len() && !n.contains('/') {
            names[count] = line_of(&[folder.as_str(), n]);
            count += 1;
        }
    });
    if count == 0 && other {
        // MP3, FLAC, OGG and Opus: the window has the decoders.
        return crate::gramwin::gramophone(shell, folder.as_str());
    }
    if count == 0 {
        println!("{} {}", tr("Nema muzike u", "No music in"), folder.as_str());
        return;
    }
    // Sorted by name: chapters in order.
    names[..count].sort_unstable_by(|a, b| a.as_str().cmp(b.as_str()));
    let kept = now_text(b"playplace");
    let from = if let Some(n) = rest.strip_prefix("from ").or_else(|| rest.strip_prefix("FROM ")) {
        n.trim().parse::<usize>().unwrap_or(1).max(1) - 1
    } else {
        kept.split_once('|')
            .filter(|(f, _)| f.eq_ignore_ascii_case(folder.as_str()))
            .and_then(|(_, k)| k.parse::<usize>().ok())
            .filter(|&k| k < count)
            .unwrap_or(0)
    };
    if from > 0 {
        println!("{} {} {} {}", tr("Nastavljam od", "Going on from"), from + 1, tr("od", "of"), count);
    }
    for (i, f) in names[from..count].iter().enumerate() {
        println!("{}/{}  {}", from + i + 1, count, f.as_str());
        crate::talas::talas(shell, line_of(&["open ", f.as_str()]).as_str());
        crate::talas::talas(shell, "play");
        if !crate::talas::played() {
            println!(
                "{} {}.",
                tr("PLAY je stao, mesto ostaje na fajlu", "PLAY stopped, the place stays at file"),
                from + i + 1
            );
            keep("playplace", fmt(format_args!("{}|{}", folder.as_str(), from + i)).as_str());
            return;
        }
        // The next file is where the book goes on (back to the first after
        // the last).
        keep("playplace", fmt(format_args!("{}|{}", folder.as_str(), (from + i + 1) % count)).as_str());
    }
}

// ------------------------------------------------------------ AUTOSAVE

const PROGRAMS: [&str; 6] = ["quill", "notes", "abacus", "neophoto", "album", "neodos"];

#[inline(never)]
pub fn autosave(arg: &str) -> Option<Txt> {
    let (w, rest) = first(arg);
    let mut run = None;
    if word_is(w, &["every", "svakih"]) {
        let s = rest.parse::<u64>().unwrap_or(0).clamp(10, 3600);
        keep("autosaveevery", fmt(format_args!("{}", s)).as_str());
        run = Some(fmt(format_args!("state auto {}", s.div_ceil(60))));
    } else if word_is(w, &["on", "off"]) {
        let on = w.eq_ignore_ascii_case("on");
        if rest.is_empty() {
            keep("autosave", if on { "on" } else { "off" });
            let every = now_text(b"autosaveevery").parse::<u64>().unwrap_or(300);
            run = Some(if on {
                fmt(format_args!("state auto {}", every.div_ceil(60)))
            } else {
                line_of(&["state auto off"])
            });
        } else if let Some(p) = PROGRAMS.iter().find(|p| p.eq_ignore_ascii_case(rest)) {
            keep(line_of(&["autosave", p]).as_str(), if on { "on" } else { "off" });
        } else {
            println!("{}: {}", tr("Ne znam program", "Unknown program"), rest);
            return None;
        }
    }
    let all = !now_text(b"autosave").eq_ignore_ascii_case("off");
    println!(
        "{} {}, {} {} s",
        tr("Čuvaj rad sam:", "Keep my work by itself:"),
        if all { tr("uključeno", "on") } else { tr("isključeno", "off") },
        tr("svakih", "every"),
        now_text(b"autosaveevery").parse::<u64>().unwrap_or(300)
    );
    for p in PROGRAMS.iter() {
        let mut name = [0u8; 24];
        let key = line_of(&["autosave", p]);
        name[..key.as_str().len()].copy_from_slice(key.as_str().as_bytes());
        let own = now_text(&name[..key.as_str().len()]);
        let on = if own.is_empty() { all } else { own.eq_ignore_ascii_case("on") };
        println!(
            "  {:<10} {}",
            p,
            if on { tr("sam čuva", "keeps by itself") } else { tr("pita za Save", "asks to Save") }
        );
    }
    println!(
        "{}",
        tr(
            "Neo DOS čuva svoje stanje kroz STATE AUTO; Quill, Beleške, Abakus i ostali uzimaju ovo podešavanje kad dobiju svoje prozore.",
            "Neo DOS keeps its state through STATE AUTO; Quill, Notes, Abacus and the rest take this setting when they get their windows."
        )
    );
    run
}

// ---------------------------------------------------------- TOUR CARDS

#[inline(never)]
pub fn tour_cards() {
    const CARDS: [(&str, &str, &str); 5] = [
        (
            "Dobro došli",
            "Ovo je Neo. Dijana te vodi kroz pet kartica, oko jednog minuta.",
            "This is Neo. Dijana takes you through five cards, about a minute.",
        ),
        (
            "Win taster",
            "Win otvara Neo meni; Win+Space traži bilo šta: fajl, naredbu, podešavanje.",
            "Win opens the Neo menu; Win+Space finds anything: a file, a command, a setting.",
        ),
        (
            "Traka",
            "Dole je Traka: tvoji prozori, sat, jezik. Win+A otvara Brzi panel.",
            "At the bottom is the Bar: your windows, the clock, the language. Win+A opens the Quick panel.",
        ),
        (
            "Bez straha",
            "Win+U poništava, Kanta čuva obrisano, POPRAVI proverava računar.",
            "Win+U undoes, the Bin keeps what you deleted, FIXIT checks the computer.",
        ),
        (
            "Tvoj izgled",
            "LOOK PICK nudi tri izgleda; Neo DOS ima HELP KRATKO za početak.",
            "LOOK PICK offers three looks; Neo DOS has HELP SHORT to start with.",
        ),
    ];
    let titles_en = ["Welcome", "The Win key", "The Bar", "No fear", "Your look"];
    for (i, (t, sr, en)) in CARDS.iter().enumerate() {
        println!("{}/5  {}", i + 1, tr(t, titles_en[i]));
        println!("      {}", tr(sr, en));
    }
    println!("{}", tr("TOUR otvara obilazak na radnom stolu.", "TOUR opens the tour on the desk."));
}

// --------------------------------------------------------- LOCALECHECK

/// The numbers at the start of the lines (`101 | ...`).
fn numbers(text: &str, into: &mut [bool; 1024]) -> usize {
    let mut n = 0;
    for l in text.lines() {
        if let Some(k) = l.split('|').next().and_then(|x| x.trim().parse::<usize>().ok()) {
            if k < into.len() {
                into[k] = true;
                n += 1;
            }
        }
    }
    n
}

#[inline(never)]
pub fn localecheck(shell: &Shell, arg: &str) {
    let lang = if arg.trim().is_empty() { "sr" } else { arg.trim() };
    let (a, b) = crate::disc::big().split_at_mut(1 << 20);
    let na = shell.read_all("BOOT:tools/tester/tasks-en.txt", a).unwrap_or(0);
    let nb = shell.read_all("BOOT:tools/tester/tasks-sr.txt", b).unwrap_or(0);
    let (mut en, mut sr) = ([false; 1024], [false; 1024]);
    let ce = numbers(core::str::from_utf8(&a[..na]).unwrap_or(""), &mut en);
    let cs = numbers(core::str::from_utf8(&b[..nb]).unwrap_or(""), &mut sr);
    println!("LOCALECHECK {}:", lang);
    println!("  {} EN {}, SR {}", tr("Zadaci testera:", "Tester's tasks:"), ce, cs);
    let mut missing = 0;
    for k in 0..1024 {
        let (has, other) = if word_is(lang, &["en"]) { (en[k], sr[k]) } else { (sr[k], en[k]) };
        if other && !has {
            println!("    {} {}", tr("nema zadatka", "missing task"), k);
            missing += 1;
        }
    }
    // The wizards' catalogs in DH0:catalogs/: the same keys in both.
    let mut cats = 0;
    crate::bridges::each_file(shell, "DH0:catalogs/", &mut |n| {
        if n.ends_with(".en") {
            cats += 1;
        }
    });
    println!("  {} {}", tr("Katalozi vodiča u DH0:catalogs/:", "Guide catalogs in DH0:catalogs/:"), cats);
    if missing == 0 {
        println!("  {}", tr("Ništa ne nedostaje.", "Nothing is missing."));
    } else {
        println!(
            "  {} {}",
            missing,
            tr(
                "nedostaje: pokazuje se engleski dok se ne prevede (italijanski dolazi u 1315).",
                "missing: English is shown until translated (Italian comes in 1315)."
            )
        );
    }
}

// ----------------------------------------------------------- DOWNLOADS

const PLACES: [(&str, &[&str]); 5] = [
    ("Documents/", &["pdf", "txt", "md", "doc", "docx", "odt", "csv", "xlsx", "epub"]),
    ("Pictures/", &["jpg", "jpeg", "png", "gif", "bmp", "webp", "svg"]),
    ("Music/", &["wav", "mp3", "ogg", "oga", "opus", "flac", "mod"]),
    ("Videos/", &["mp4", "mkv", "mov", "webm", "avi"]),
    ("Archives/", &["zip", "iso", "neoapp", "timetrip"]),
];

#[inline(never)]
pub fn downloads(shell: &Shell, arg: &str) {
    let go = word_is(arg.trim(), &["do", "uradi"]);
    let mut moved = 0;
    let mut seen = 0;
    let mut names: [Txt; 32] = core::array::from_fn(|_| Txt::new());
    // Downloads/ as Voyager writes it, or downloads/ typed by hand.
    let mut folder = "Downloads/";
    for f in ["Downloads/", "downloads/"] {
        crate::bridges::each_file(shell, line_of(&["DH0:", f]).as_str(), &mut |n| {
            if seen < names.len() && !n.contains('/') {
                names[seen] = line_of(&[n]);
                seen += 1;
            }
        });
        if seen > 0 {
            folder = f;
            break;
        }
    }
    if seen == 0 {
        println!(
            "{}",
            tr(
                "DH0:Downloads/ je prazna (Putnik i GET tamo ostavljaju preuzimanja).",
                "DH0:Downloads/ is empty (Voyager and GET leave downloads there)."
            )
        );
        return;
    }
    for (i, name) in names[..seen].iter().enumerate() {
        let n = name.as_str();
        if go {
            // Step 1226: one way to show waiting.
            crate::steady::progress(i + 1, seen, n);
        }
        let ext = n.rsplit_once('.').map_or("", |(_, e)| e);
        let Some((place, _)) = PLACES.iter().find(|(_, ex)| ex.iter().any(|e| e.eq_ignore_ascii_case(ext))) else {
            println!("  {:<30} {}", n, tr("ostaje (ne znam vrstu)", "stays (kind not known)"));
            continue;
        };
        let to = line_of(&["DH0:", place, n]);
        if go {
            let from = line_of(&["DH0:", folder, n]);
            if shell.copy_quiet(from.as_str(), to.as_str(), true) {
                let _ = neo_rt::remove(VOLUMES[crate::DH0].1, line_of(&[folder, n]).as_str());
                moved += 1;
            }
        }
        println!("  {:<30} -> {}", n, to.as_str());
    }
    if go {
        println!("{} {}", moved, tr("fajlova premešteno.", "files moved."));
    } else {
        println!("{}", tr("DOWNLOADS DO ih premešta.", "DOWNLOADS DO moves them."));
    }
}

/// Quick panel: QUIET as one switch.
pub fn quiet_toggle() {
    let before = now_text(b"quietbefore");
    let on = !before.is_empty() && before != "none";
    crate::everyday::quiet(if on { "off" } else { "on" });
}
