//! DreamCatcher Notes, step 821 (docs/BRAIN.md): the Notes widget becomes
//! DreamCatcher's Inbox. A note is one Markdown line in
//! `DH0:dreamcatcher/inbox.md`, so sync (step 823) and any editor read it:
//!
//! - `- text`: a note; `- [ ] text`: a task; `- [x] text`: a task done.
//! - `NOTE <text>` (SR `ZABELEZI`) adds a note; **Win+D** anywhere brings
//!   Neo DOS forward with `NOTE ` typed (quick capture).
//! - `NOTE LIST` (also bare `NOTE`), `NOTE TASK <n>` (a note becomes a
//!   task), `NOTE DONE <n>`, `NOTE DEL <n>`, `NOTE FIND <word>`.
//! - FIND ignores case, Serbian marks and the script: *casa* finds *čaša*
//!   and *Чаша*.
//! - `ASSIST NOTES [ADD]` (step 1428): the notes that name a date, into Today.
//!
//! Inspired by: Stickies (Apple, Mac, 1994), Google Keep (2013), Markdown
//! task lists (GitHub, 2014), Post-it notes on the Amiga Workbench (1990s).

use crate::{tr, Shell, DH0, VOLUMES};
use neo_rt::println;

const FILE: &str = "dreamcatcher/inbox.md";
const SIZE: usize = 16 * 1024;
static mut BUF: [u8; SIZE] = [0; SIZE];

fn load() -> &'static [u8] {
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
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
    &buf[..n]
}

/// The note lines (`- ...`), in order.
fn lines(all: &'static [u8]) -> impl Iterator<Item = &'static str> {
    all.split(|b| *b == b'\n').filter_map(|l| core::str::from_utf8(l).ok()).filter(|l| l.starts_with("- "))
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Note,
    Task,
    Done,
}

fn split(line: &str) -> (Kind, &str) {
    let rest = &line[2..];
    if let Some(t) = rest.strip_prefix("[ ] ") {
        (Kind::Task, t)
    } else if let Some(t) = rest.strip_prefix("[x] ").or_else(|| rest.strip_prefix("[X] ")) {
        (Kind::Done, t)
    } else {
        (Kind::Note, rest)
    }
}

fn shorten<'a>(x: (Kind, &'static str)) -> (Kind, &'a str) {
    x
}

/// Writes the inbox: a header and `lines`.
fn save<'a>(lines: impl Iterator<Item = (Kind, &'a str)>) -> bool {
    let mut out = [0u8; SIZE + 200];
    let mut n = 0;
    let mut add = |s: &[u8], n: &mut usize| -> bool {
        if *n + s.len() > out.len() - 1 {
            return false;
        }
        out[*n..*n + s.len()].copy_from_slice(s);
        *n += s.len();
        true
    };
    let mut ok = add(FILE.as_bytes(), &mut n);
    ok &= add(b"# DreamCatcher Inbox\n\n", &mut n);
    for (k, text) in lines {
        let mark: &[u8] = match k {
            Kind::Note => b"- ",
            Kind::Task => b"- [ ] ",
            Kind::Done => b"- [x] ",
        };
        ok &= add(mark, &mut n) && add(text.as_bytes(), &mut n) && add(b"\n", &mut n);
    }
    if !ok || n - FILE.len() > SIZE {
        println!("NOTE: {}", tr("Prijemno je puno (16 KB).", "the Inbox is full (16 KB)."));
        return false;
    }
    match neo_rt::put(VOLUMES[DH0].1, &out[..n], FILE.len()) {
        Ok(_) => true,
        Err(e) => {
            Shell::say_write_error("DH0:dreamcatcher/inbox.md", e);
            false
        }
    }
}

/// Lower case, Latin, without marks: what FIND compares.
fn fold(text: &str, out: &mut [u8]) -> usize {
    let mut latin = [0u8; 600];
    let k = crate::clip::to_latin(text, &mut latin);
    let mut n = 0;
    for c in core::str::from_utf8(&latin[..k]).unwrap_or("").chars().flat_map(char::to_lowercase) {
        let bytes: &[u8] = match c {
            'č' | 'ć' => b"c",
            'š' => b"s",
            'ž' => b"z",
            // Written "dj" without marks (Djordje).
            'đ' => b"dj",
            c if c.is_ascii() => &[c as u8],
            _ => continue,
        };
        for &b in bytes {
            if n < out.len() {
                out[n] = b;
                n += 1;
            }
        }
    }
    n
}

fn show(i: usize, k: Kind, text: &str) {
    let mark = match k {
        Kind::Note => "    ",
        Kind::Task => "[ ] ",
        Kind::Done => "[x] ",
    };
    println!("{:>3}. {}{}", i, mark, text);
}

/// NOTE [<text> | LIST | TASK n | DONE n | DEL n | FIND word].
pub fn command(arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg, ""));
    let is = |en: &str, sr: &str| first.eq_ignore_ascii_case(en) || first.eq_ignore_ascii_case(sr);
    let all = load();
    if arg.is_empty() || (is("list", "lista") && rest.is_empty()) {
        let mut count = 0;
        let mut open = 0;
        println!(
            "{}",
            tr(
                "DreamCatcher › Prijemno (DH0:dreamcatcher/inbox.md)",
                "DreamCatcher › Inbox (DH0:dreamcatcher/inbox.md)"
            )
        );
        for (i, line) in lines(all).enumerate() {
            let (k, text) = split(line);
            show(i + 1, k, text);
            count += 1;
            open += (k == Kind::Task) as usize;
        }
        if count == 0 {
            println!(
                "  {}",
                tr(
                    "Prazno. NOTE <tekst> ili Win+D bilo gde dodaje belešku.",
                    "Empty. NOTE <text> or Win+D anywhere adds a note."
                )
            );
        } else {
            println!("{} {}, {} {}.", count, tr("beleški", "notes"), open, tr("otvorenih zadataka", "open tasks"));
        }
        return;
    }
    let number = || rest.parse::<usize>().ok().filter(|n| *n >= 1 && *n <= lines(all).count());
    let change = |to: Option<Kind>, said: (&str, &str)| {
        let Some(n) = number() else {
            println!("NOTE {} <{}>", first, tr("broj iz NOTE LIST", "number from NOTE LIST"));
            return;
        };
        let kept = lines(all).enumerate().filter_map(|(i, l)| {
            let (k, text) = split(l);
            if i + 1 != n {
                Some((k, text))
            } else {
                to.map(|t| (t, text))
            }
        });
        if save(kept) {
            let text = split(lines(all).nth(n - 1).unwrap_or("- ")).1;
            println!("{} {}: {}", tr(said.0, said.1), n, text);
        }
    };
    if is("task", "zadatak") {
        change(Some(Kind::Task), ("Sada je zadatak", "Now a task"));
    } else if is("done", "gotovo") {
        change(Some(Kind::Done), ("Gotovo", "Done"));
    } else if is("del", "obrisi") {
        change(None, ("Obrisana", "Deleted"));
    } else if is("find", "nadji") {
        if rest.is_empty() {
            println!("NOTE FIND <{}>", tr("reč", "word"));
            return;
        }
        let mut want = [0u8; 120];
        let w = fold(rest, &mut want);
        let mut found = 0;
        for (i, line) in lines(all).enumerate() {
            let (k, text) = split(line);
            let mut f = [0u8; 600];
            let n = fold(text, &mut f);
            if w > 0 && f[..n].windows(w).any(|x| x == &want[..w]) {
                show(i + 1, k, text);
                found += 1;
            }
        }
        println!("{} {}", found, tr("nađeno (bez obzira na kvačice i pismo).", "found (marks and script ignored)."));
    } else {
        // A new note: everything typed.
        let n = lines(all).count();
        let text = arg.trim_matches('"');
        if save(lines(all).map(|l| shorten(split(l))).chain(core::iter::once((Kind::Note, text)))) {
            println!(
                "{} {} {}",
                tr("Beleška", "Note"),
                n + 1,
                tr(
                    "je u Prijemnom (NOTE TASK <broj> je pravi zadatkom).",
                    "is in the Inbox (NOTE TASK <number> makes it a task)."
                )
            );
            let mut dated = false;
            with_dates(|k, _, _| dated |= k == n + 1);
            if dated {
                println!(
                    "{}",
                    tr(
                        "U njoj je datum: POMOZI BELESKE DODAJ je stavlja u Danas.",
                        "It names a date: ASSIST NOTES ADD puts it into Today."
                    )
                );
            }
        }
    }
}

/// The open notes that name a day still to come (step 1428): calls `f`
/// with the note's number, its text and the date.
fn with_dates(mut f: impl FnMut(usize, &'static str, neo_assist::Found)) {
    let (y, m, d, _, _, _) = crate::from_unix(neo_rt::clock());
    let today = neo_assist::days(y as i64, m as i64, d as i64);
    for (i, l) in lines(load()).enumerate() {
        let (k, text) = split(l);
        let mut found = [neo_assist::Found::default(); 1];
        if k != Kind::Done && neo_assist::dates(text, today, &mut found) == 1 && found[0].day >= today {
            f(i + 1, text, found[0]);
        }
    }
}

/// The note as a task of Today: the date first, so *tomorrow* stays the
/// day it was.
fn as_task(text: &str, day: i64) -> crate::Txt {
    let (y, m, d) = neo_assist::civil(day);
    let mut t = crate::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{d}.{m}.{y}. "));
    for (k, c) in text.chars().filter(|c| *c != '|').enumerate() {
        if k == 70 {
            t.push("…");
            break;
        }
        let mut b = [0u8; 4];
        t.push(c.encode_utf8(&mut b));
    }
    t
}

/// ASSIST NOTES [ADD] (SR POMOZI BELESKE [DODAJ]): the notes with a date,
/// and into Today with them.
pub fn dated(shell: &Shell, add: bool) {
    println!("{}", tr("Beleške sa datumom koji tek dolazi:", "Notes with a date still to come:"));
    let (mut n, mut added) = (0, 0);
    with_dates(|k, text, f| {
        n += 1;
        let task = as_task(text, f.day);
        let there = crate::today::has(shell, task.as_str());
        if add && !there {
            added += crate::today::add(shell, task.as_str(), "") as usize;
        }
        println!("  {} {:>2}. {}", if there || add { "[x]" } else { "[ ]" }, k, task);
    });
    if n == 0 {
        println!("  {}", tr("nijedna.", "none."));
    } else if add {
        println!("{} {}", tr("Dodato u Danas:", "Added to Today:"), added);
    } else {
        println!(
            "{}",
            tr(
                "[x] je već u Danas; POMOZI BELESKE DODAJ stavlja sve.",
                "[x] is in Today; ASSIST NOTES ADD puts them all there."
            )
        );
    }
}

/// One line for ASSIST: how many notes name a day still to come.
pub fn dated_line() -> bool {
    let mut n = 0;
    with_dates(|_, _, _| n += 1);
    if n > 0 {
        println!("  {} {}   (ASSIST NOTES)", tr("beleške sa datumom:", "notes with a date:"), n);
    }
    n > 0
}
