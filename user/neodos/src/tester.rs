//! The tester's desk (step 691): what a tester needs, in readable text.
//!
//! - `TESTER`: this build (ISO step and commit, as VER), where the test
//!   tasks are, and the GitHub address for reports.
//! - `TESTER TASKS`: the current ISO's list (BOOT:tools/tester/tasks-sr.txt
//!   or tasks-en.txt), each with its mark.
//! - `TESTER PASS <n>`, `TESTER FAIL <n> [note]`, `TESTER SKIP <n>`: marks a
//!   task; the marks are kept in DH0:tester/marks.
//! - `TESTER EXPORT`: the list with the marks as one Markdown file,
//!   DH0:tester/results.md (or USB0: when a stick is there), no Word needed.
//! - `TESTER NOTE <n> <text>` (and a note after PASS, FAIL or SKIP): what
//!   you saw, kept in tester/notes beside the marks (step 691, second part).
//! - `TESTER GO [n]` (SR `TESTER KRENI`): the tasks one by one: read it,
//!   press P, F (N), S or Enter, type a comment; at the end the results go
//!   to the stick by themselves.
//! - `TESTER EXPORT` writes tester-results.txt (plain text, opens on any
//!   phone or PC) and tester-results.md, on the stick when one is in.
//! - `TESTER REPORT <text>`: one bug report file with the build, the marks
//!   and the end of the boot log, on the stick or DH0:.
//!
//! The window on the desk with the same buttons comes with the Neo Kit
//! window (steps 617 to 619); the QR code with it.
//!
//! Inspired by: Ubuntu Apport (Linux, 2007), Feedback Hub (Windows, 2015)
//! and the Grim Reaper report (AmigaOS 4, 2006).

use crate::{tr, writable, DH0, KEYBOARD, VOLUMES};
use neo_rt::println;

const GITHUB: &str = "https://github.com/RasVoja/Neo-OS-Beta-vibecoded/issues";
const MARKS: &str = "tester/marks";
const NOTES: &str = "tester/notes";
const NOTES_LEN: usize = 64 * 1024;
static mut NOTE_BUF: [u8; NOTES_LEN] = [0; NOTES_LEN];
static mut NOTE_OUT: [u8; NOTES_LEN] = [0; NOTES_LEN];
/// Marks kept for this many tasks: the whole Word list of untested tasks
/// (633 at S-174) comes into Neo from the 5 % ISO on (the owner, 24
/// December 2026), with the same numbers as in Word.
const MOST: usize = 1024;
const TEXT_LEN: usize = 256 * 1024;
static mut TASKS: [u8; TEXT_LEN] = [0; TEXT_LEN];
/// The list with marks and notes, as written out (TXT, MD).
const SHEET_LEN: usize = TEXT_LEN + TEXT_LEN / 2 + NOTES_LEN;
static mut SHEET: [u8; SHEET_LEN] = [0; SHEET_LEN];
static mut OUT: [u8; SHEET_LEN + 64] = [0; SHEET_LEN + 64];
static mut GO_COPY: [u8; TEXT_LEN] = [0; TEXT_LEN];

/// The task list of this ISO, in the user's language.
fn tasks() -> &'static str {
    let sr = crate::dos_lang() >= 2;
    // Safe: only the one thread of Neo DOS uses the buffers.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
    // BOOT: holds them packed (raw deflate, round 19); GO_COPY is free here.
    let packed = if sr { "tools/tester/tasks-sr.z" } else { "tools/tester/tasks-en.z" };
    let tmp = unsafe { &mut *core::ptr::addr_of_mut!(GO_COPY) };
    let k = crate::envver::read_small(VOLUMES[0].1, packed, tmp);
    if k > 0 && k < tmp.len() {
        if let Ok(n) = neo_zip::inflate::inflate(&tmp[..k], buf) {
            return core::str::from_utf8(&buf[..n]).unwrap_or("");
        }
    }
    let path = if sr { "tools/tester/tasks-sr.txt" } else { "tools/tester/tasks-en.txt" };
    let n = crate::envver::read_small(VOLUMES[0].1, path, buf);
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// Task lines: "<n> | <try> | <expect>"; lines starting with # are the
/// title.
fn task_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().filter_map(|l| {
        let (n, rest) = l.split_once('|')?;
        Some((n.trim().parse::<usize>().ok()?, rest.trim()))
    })
}

/// Where marks and notes are kept: DH0: (an installed Neo), else the
/// stick (a Neo started from the stick keeps them there).
fn store() -> Option<neo_rt::Handle> {
    if writable(VOLUMES[DH0].1) {
        Some(VOLUMES[DH0].1)
    } else if writable(VOLUMES[4].1) {
        Some(VOLUMES[4].1)
    } else {
        None
    }
}

/// The notes file: "<n>|<text>" lines.
fn notes() -> &'static str {
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(NOTE_BUF) };
    let n = store().map_or(0, |d| crate::envver::read_small(d, NOTES, buf));
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn note_of(all: &str, n: usize) -> &str {
    all.lines()
        .filter_map(|l| l.split_once('|'))
        .find(|(k, _)| k.trim().parse::<usize>().ok() == Some(n))
        .map_or("", |(_, t)| t)
}

fn set_note(n: usize, text: &str) {
    let Some(dir) = store() else { return };
    let old = notes();
    // Safe: only the one thread of Neo DOS uses the buffer.
    let out = unsafe { &mut *core::ptr::addr_of_mut!(NOTE_OUT) };
    let mut k = 0;
    let mut add = |b: &[u8], k: &mut usize| {
        let m = b.len().min(NOTES_LEN - *k);
        out[*k..*k + m].copy_from_slice(&b[..m]);
        *k += m;
    };
    for l in old.lines() {
        let own = l.split_once('|').is_some_and(|(x, _)| x.trim().parse::<usize>().ok() == Some(n));
        if !own && !l.is_empty() {
            add(l.as_bytes(), &mut k);
            add(b"\n", &mut k);
        }
    }
    let text = text.trim();
    if !text.is_empty() {
        let mut num = [0u8; 8];
        let mut w = Buf { out: &mut num, n: 0 };
        let _ = core::fmt::Write::write_fmt(&mut w, format_args!("{}|", n));
        let used = w.n;
        add(&num[..used], &mut k);
        add(text.replace_bars().as_bytes(), &mut k);
        add(b"\n", &mut k);
    }
    if put(dir, NOTES, &out[..k]) && !text.is_empty() {
        println!("{} {}: {}", tr("Komentar uz", "Note for"), n, text);
    }
}

trait Bars {
    fn replace_bars(&self) -> &str;
}
impl Bars for str {
    /// A note is one line; a `|` in it would split the table.
    fn replace_bars(&self) -> &str {
        self.split('|').next().unwrap_or("")
    }
}

fn marks() -> [u8; MOST] {
    let mut m = [b' '; MOST];
    let mut buf = [0u8; MOST];
    let n = store().map_or(0, |d| crate::envver::read_small(d, MARKS, &mut buf));
    m[..n].copy_from_slice(&buf[..n]);
    m
}

fn mark_word(m: u8) -> crate::Txt {
    match m {
        b'P' => tr("Prošlo", "Passed"),
        b'F' => tr("Nije prošlo", "Failed"),
        b'S' => tr("Preskočeno", "Skipped"),
        _ => tr("-", "-"),
    }
}

fn build_line() -> [u8; 160] {
    let mut out = [0u8; 160];
    let mut buf = [0u8; 512];
    if let Ok(n) = neo_rt::hardware(KEYBOARD, neo_rt::HW_VERSION, &mut buf) {
        let first = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("").lines().next().unwrap_or("");
        let k = first.len().min(out.len());
        out[..k].copy_from_slice(&first.as_bytes()[..k]);
    }
    out
}

fn text_of(b: &[u8]) -> &str {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    core::str::from_utf8(&b[..end]).unwrap_or("")
}

/// Where the files go: the first stick when there is one, else DH0:.
fn target() -> Option<(neo_rt::Handle, &'static str)> {
    if writable(VOLUMES[4].1) {
        Some((VOLUMES[4].1, "USB0:"))
    } else if writable(VOLUMES[DH0].1) {
        Some((VOLUMES[DH0].1, "DH0:"))
    } else {
        None
    }
}

fn put(dir: neo_rt::Handle, name: &str, body: &[u8]) -> bool {
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    if name.len() + body.len() > out.len() {
        return false;
    }
    out[..name.len()].copy_from_slice(name.as_bytes());
    out[name.len()..name.len() + body.len()].copy_from_slice(body);
    neo_rt::put(dir, &out[..name.len() + body.len()], name.len()).is_ok()
}

fn set_mark(n: usize, m: u8) {
    if n == 0 || n > MOST {
        println!("TESTER: 1..{}", MOST);
        return;
    }
    let Some(dir) = store() else {
        println!(
            "{}",
            tr(
                "TESTER: nema diska ni stika za oznake (DH0:, USB0:).",
                "TESTER: no disk or stick for the marks (DH0:, USB0:)."
            )
        );
        return;
    };
    let mut all = marks();
    all[n - 1] = m;
    let len = all.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
    if put(dir, MARKS, &all[..len]) {
        println!("{} {}: {}", tr("Zadatak", "Task"), n, mark_word(m));
    }
}

struct Buf<'a> {
    out: &'a mut [u8],
    n: usize,
}

impl core::fmt::Write for Buf<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let b = s.as_bytes();
        if self.n + b.len() > self.out.len() {
            return Err(core::fmt::Error);
        }
        self.out[self.n..self.n + b.len()].copy_from_slice(b);
        self.n += b.len();
        Ok(())
    }
}

/// The list with the marks as Markdown, into `out`; returns its length.
fn markdown(out: &mut [u8], note: &str) -> usize {
    use core::fmt::Write;
    let text = tasks();
    let m = marks();
    let build = build_line();
    let mut w = Buf { out, n: 0 };
    let title = text.lines().find(|l| l.starts_with('#')).unwrap_or("# Neo Boing Platinum OS");
    let _ = writeln!(w, "{}\n\n{}\n", title, text_of(&build));
    if !note.is_empty() {
        let _ = writeln!(w, "{}: {}\n", tr("Prijava", "Report"), note);
    }
    let all_notes = notes();
    let _ = writeln!(
        w,
        "| # | {} | {} | {} | {} |\n|---|---|---|---|---|",
        tr("Probaj", "Try"),
        tr("Očekuj", "Expect"),
        tr("Oznaka", "Mark"),
        tr("Komentar", "Note")
    );
    for (n, rest) in task_lines(text) {
        let (try_, expect) = rest.split_once('|').unwrap_or((rest, ""));
        let mark = if n >= 1 && n <= MOST { m[n - 1] } else { b' ' };
        let _ = writeln!(
            w,
            "| {} | {} | {} | {} | {} |",
            n,
            try_.trim(),
            expect.trim(),
            mark_word(mark),
            note_of(all_notes, n)
        );
    }
    w.n
}

/// The same as plain text (any phone or PC opens it).
fn plain(out: &mut [u8]) -> usize {
    use core::fmt::Write;
    let text = tasks();
    let m = marks();
    let build = build_line();
    let all_notes = notes();
    let mut w = Buf { out, n: 0 };
    let title = text.lines().find(|l| l.starts_with('#')).unwrap_or("# Neo Boing Platinum OS");
    let _ = write!(w, "{}\n{}\n\n", title.trim_start_matches('#').trim(), text_of(&build));
    let (mut p, mut f, mut s, mut open) = (0, 0, 0, 0);
    for (n, rest) in task_lines(text) {
        let (try_, expect) = rest.split_once('|').unwrap_or((rest, ""));
        let mark = if n >= 1 && n <= MOST { m[n - 1] } else { b' ' };
        match mark {
            b'P' => p += 1,
            b'F' => f += 1,
            b'S' => s += 1,
            _ => open += 1,
        }
        let _ = write!(
            w,
            "{}. [{}] {}\n   {}: {}\n",
            n,
            mark_word(mark),
            try_.trim(),
            tr("Očekuj", "Expect"),
            expect.trim()
        );
        let note = note_of(all_notes, n);
        if !note.is_empty() {
            let _ = write!(w, "   {}: {}\n", tr("Komentar", "Note"), note);
        }
    }
    let _ = write!(
        w,
        "\n{}: {} {}, {} {}, {} {}, {} {}\n",
        tr("Ukupno", "Total"),
        p,
        tr("prošlo", "passed"),
        f,
        tr("nije prošlo", "failed"),
        s,
        tr("preskočeno", "skipped"),
        open,
        tr("otvoreno", "open")
    );
    w.n
}

/// Writes tester-results.txt and .md to the stick (or DH0:).
fn export() {
    let Some((dir, vol)) = target() else {
        println!("{}", tr("TESTER: nema stika ni diska za upis.", "TESTER: no stick or disk to write to."));
        return;
    };
    // Safe: only the one thread of Neo DOS uses the buffer.
    let sheet = unsafe { &mut *core::ptr::addr_of_mut!(SHEET) };
    for (name, md) in [("tester-results.txt", false), ("tester-results.md", true)] {
        let n = if md { markdown(sheet, "") } else { plain(sheet) };
        if put(dir, name, &sheet[..n]) {
            println!("{} {}{} ({} B)", tr("Upisano", "Written to"), vol, name, n);
        } else {
            println!("{} {}{}", tr("TESTER: upis nije uspeo:", "TESTER: could not write"), vol, name);
        }
    }
}

/// TESTER GO [n]: the tasks one at a time, a key and a comment each.
fn go(from: usize) {
    let text = tasks();
    // Copy: tasks() and notes() share buffers with what is written.
    // Safe: only the one thread of Neo DOS uses the buffer.
    let copy = unsafe { &mut *core::ptr::addr_of_mut!(GO_COPY) };
    let k = text.len().min(copy.len());
    copy[..k].copy_from_slice(&text.as_bytes()[..k]);
    let text = core::str::from_utf8(&copy[..k]).unwrap_or("");
    let total = task_lines(text).count();
    if total == 0 {
        println!("{}", tr("Na ovom ISO-u nema liste zadataka.", "This ISO has no task list."));
        return;
    }
    println!(
        "{}",
        tr(
            "Zadatak po zadatak: P prošlo, N nije, S preskoči, Enter sledeći, K kraj. Posle oznake upiši komentar (Enter: bez).",
            "One task at a time: P passed, F failed, S skip, Enter next, Q quit. After a mark type a comment (Enter: none)."
        )
    );
    for (n, rest) in task_lines(text) {
        let m = marks();
        let mark = if n >= 1 && n <= MOST { m[n - 1] } else { b' ' };
        if n < from || (from == 0 && mark != b' ') {
            continue;
        }
        let (try_, expect) = rest.split_once('|').unwrap_or((rest, ""));
        println!("");
        println!("{} {}/{}  [{}]", tr("Zadatak", "Task"), n, total, mark_word(mark));
        println!("  {}: {}", tr("Probaj", "Try"), try_.trim());
        println!("  {}: {}", tr("Očekuj", "Expect"), expect.trim());
        let mut line = [0u8; crate::LINE_MAX];
        let Some(key) = crate::morphos::ask_line(&mut line) else { break };
        let key = key.trim().chars().next().map(|c| c.to_ascii_lowercase());
        let m = match key {
            None => continue,
            Some('q') | Some('k') => break,
            Some('p') => b'P',
            Some('f') | Some('n') => b'F',
            Some('s') => b'S',
            Some(_) => continue,
        };
        set_mark(n, m);
        println!("{}", tr("Komentar (Enter: bez):", "Comment (Enter: none):"));
        let mut line = [0u8; crate::LINE_MAX];
        if let Some(c) = crate::morphos::ask_line(&mut line) {
            let mut keep = [0u8; crate::LINE_MAX];
            let c = c.trim();
            keep[..c.len()].copy_from_slice(c.as_bytes());
            set_note(n, core::str::from_utf8(&keep[..c.len()]).unwrap_or(""));
        }
    }
    println!("");
    export();
}

/// TESTER [TASKS | PASS n | FAIL n | SKIP n | EXPORT | REPORT text].
pub fn command(arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').unwrap_or((arg, ""));
    let num = || rest.split_whitespace().next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(0);
    let mut low = [0u8; 16];
    match crate::lower(first, &mut low) {
        "" => {
            println!("{}", tr("Testerski sto", "Tester's desk"));
            println!("  {}", text_of(&build_line()));
            let n = task_lines(tasks()).count();
            println!("  {}: {} (TESTER TASKS)", tr("Test zadaci ovog ISO-a", "This ISO's test tasks"), n);
            println!(
                "  {}",
                tr(
                    "TESTER KRENI: zadatak po zadatak sa komentarom. TESTER PASS|FAIL|SKIP <n> [komentar], TESTER EXPORT piše TXT i MD na stik, TESTER REPORT <tekst> piše prijavu greške.",
                    "TESTER GO: task by task with a comment. TESTER PASS|FAIL|SKIP <n> [note], TESTER EXPORT writes TXT and MD to the stick, TESTER REPORT <text> writes a bug report."
                )
            );
            println!("  GitHub: {}", GITHUB);
        }
        "tasks" | "list" | "zadaci" => {
            let text = tasks();
            if let Some(t) = text.lines().find(|l| l.starts_with('#')) {
                println!("{}", t.trim_start_matches('#').trim());
            }
            // The whole Word list is 600 tasks and more: a page of 20 at
            // a time (TESTER TASKS <n> from task n, TESTER TASKS ALL).
            let m = marks();
            let word = rest.split_whitespace().next().unwrap_or("");
            let all = word.eq_ignore_ascii_case("all") || word.eq_ignore_ascii_case("sve");
            let from = num().max(1);
            let (mut shown, mut total, mut open, mut last) = (0, 0, 0, 0);
            for (n, rest) in task_lines(text) {
                let mark = if n >= 1 && n <= MOST { m[n - 1] } else { b' ' };
                total += 1;
                if mark == b' ' {
                    open += 1;
                }
                if n >= from && (all || shown < 20) {
                    println!("{:>3}. [{}] {}", n, mark_word(mark), rest);
                    shown += 1;
                    last = n;
                }
            }
            if total == 0 {
                println!("{}", tr("Na ovom ISO-u nema liste zadataka.", "This ISO has no task list."));
            } else {
                println!("{} {}, {} {}.", tr("Zadataka:", "Tasks:"), total, tr("otvoreno", "open"), open);
                if !all && last < total {
                    println!(
                        "{} {} {}",
                        tr("Dalje: TESTER TASKS", "More: TESTER TASKS"),
                        last + 1,
                        tr("(ili TESTER TASKS ALL)", "(or TESTER TASKS ALL)")
                    );
                }
            }
        }
        "pass" | "proslo" | "prošlo" | "fail" | "nije" | "skip" | "preskoci" | "preskoči" => {
            let m = match first.as_bytes()[0].to_ascii_lowercase() {
                b'p' if !first.eq_ignore_ascii_case("preskoci") && !first.eq_ignore_ascii_case("preskoči") => b'P',
                b'f' | b'n' => b'F',
                _ => b'S',
            };
            set_mark(num(), m);
            // The rest after the number is the note.
            let note = rest.trim().split_once(' ').map_or("", |(_, t)| t.trim());
            if !note.is_empty() {
                set_note(num(), note);
            }
        }
        "note" | "komentar" => {
            let note = rest.trim().split_once(' ').map_or("", |(_, t)| t.trim());
            if num() == 0 || note.is_empty() {
                println!("TESTER NOTE <n> <{}>", tr("tekst", "text"));
            } else {
                set_note(num(), note);
            }
        }
        "go" | "kreni" => go(num()),
        "export" | "izvoz" => export(),
        "report" | "prijava" => {
            let report = true;
            let Some((dir, vol)) = target() else {
                println!("{}", tr("TESTER: nema stika ni diska za upis.", "TESTER: no stick or disk to write to."));
                return;
            };
            // Safe: only the one thread of Neo DOS uses the buffer.
            let tmp = unsafe { &mut *core::ptr::addr_of_mut!(SHEET) };
            let mut n = markdown(tmp, if report { rest } else { "" });
            if report {
                // The end of the boot log, for the developers: read in
                // chunks, the last 4 KiB kept.
                let mut lb = [0u8; 4096];
                let mut chunk = [0u8; 1024];
                let (mut offset, mut kept) = (0u64, 0usize);
                while let Ok(k) = neo_rt::read_log(KEYBOARD, &mut chunk, offset) {
                    if k == 0 {
                        break;
                    }
                    let k = k.min(chunk.len());
                    offset += k as u64;
                    if kept + k > lb.len() {
                        let drop = kept + k - lb.len();
                        lb.copy_within(drop..kept, 0);
                        kept -= drop;
                    }
                    lb[kept..kept + k].copy_from_slice(&chunk[..k]);
                    kept += k;
                }
                // Step 1178: the hits this session (RAM:hits.log, HITS).
                let mut hits = neo_rt::lang::Txt::new();
                let _ = core::fmt::Write::write_fmt(
                    &mut hits,
                    format_args!("\n## Hits this session: {} (HITS, RAM:hits.log)\n", crate::steady::hit_count()),
                );
                // Step 1178: zero hits is a pass rule, and the heap walls.
                let (walls, broken) = crate::keeper::bedem_state();
                let _ = core::fmt::Write::write_fmt(
                    &mut hits,
                    format_args!(
                        "Zero hits rule: {}\nHeap walls (Bedem): {}, {} written over\n",
                        if crate::steady::hit_count() == 0 { "pass" } else { "fail (or LAWBREAKER on purpose)" },
                        if walls { "on" } else { "off" },
                        broken
                    ),
                );
                let take = hits.as_str().len().min(tmp.len() - n);
                tmp[n..n + take].copy_from_slice(&hits.as_str().as_bytes()[..take]);
                n += take;
                let head = b"\n## Boot log (end)\n\n```\n";
                for part in [&head[..], &lb[..kept], b"\n```\n"] {
                    let take = part.len().min(tmp.len() - n);
                    tmp[n..n + take].copy_from_slice(&part[..take]);
                    n += take;
                }
            }
            let name = if report { "neo-bug-report.md" } else { "tester-results.md" };
            if put(dir, name, &tmp[..n]) {
                println!("{} {}{} ({} B)", tr("Upisano", "Written to"), vol, name, n);
                if report {
                    println!("{} {}", tr("Pošalji ga na", "Send it to"), GITHUB);
                }
            } else {
                println!("{} {}{}", tr("TESTER: upis nije uspeo:", "TESTER: could not write"), vol, name);
            }
        }
        _ => println!(
            "TESTER [GO [n] | TASKS | PASS|FAIL|SKIP <n> [note] | NOTE <n> <text> | EXPORT | REPORT <{}>]",
            tr("tekst", "text")
        ),
    }
}
