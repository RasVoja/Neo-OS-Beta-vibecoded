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
const MOST: usize = 64;
const TEXT_LEN: usize = 32 * 1024;
static mut TASKS: [u8; TEXT_LEN] = [0; TEXT_LEN];
static mut OUT: [u8; TEXT_LEN + 4096] = [0; TEXT_LEN + 4096];

/// The task list of this ISO, in the user's language.
fn tasks() -> &'static str {
    let path = if crate::dos_lang() >= 2 { "tools/tester/tasks-sr.txt" } else { "tools/tester/tasks-en.txt" };
    // Safe: only the one thread of Neo DOS uses the buffer.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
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

fn marks() -> [u8; MOST] {
    let mut m = [b' '; MOST];
    let mut buf = [0u8; MOST];
    let n = crate::envver::read_small(VOLUMES[DH0].1, MARKS, &mut buf);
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
    if !writable(VOLUMES[DH0].1) {
        println!("{}", tr("TESTER: nema diska za oznake (DH0:).", "TESTER: no disk for the marks (DH0:)."));
        return;
    }
    let mut all = marks();
    all[n - 1] = m;
    let len = all.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
    if put(VOLUMES[DH0].1, MARKS, &all[..len]) {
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
    let _ = writeln!(
        w,
        "| # | {} | {} | {} |\n|---|---|---|---|",
        tr("Probaj", "Try"),
        tr("Očekuj", "Expect"),
        tr("Oznaka", "Mark")
    );
    for (n, rest) in task_lines(text) {
        let (try_, expect) = rest.split_once('|').unwrap_or((rest, ""));
        let mark = if n >= 1 && n <= MOST { m[n - 1] } else { b' ' };
        let _ = writeln!(w, "| {} | {} | {} | {} |", n, try_.trim(), expect.trim(), mark_word(mark));
    }
    w.n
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
                    "TESTER PASS|FAIL|SKIP <n> označava, TESTER EXPORT piše Markdown, TESTER REPORT <tekst> piše prijavu greške.",
                    "TESTER PASS|FAIL|SKIP <n> marks, TESTER EXPORT writes Markdown, TESTER REPORT <text> writes a bug report."
                )
            );
            println!("  GitHub: {}", GITHUB);
        }
        "tasks" | "list" | "zadaci" => {
            let text = tasks();
            if let Some(t) = text.lines().find(|l| l.starts_with('#')) {
                println!("{}", t.trim_start_matches('#').trim());
            }
            let m = marks();
            let mut any = false;
            for (n, rest) in task_lines(text) {
                let mark = if n >= 1 && n <= MOST { m[n - 1] } else { b' ' };
                println!("{:>3}. [{}] {}", n, mark_word(mark), rest);
                any = true;
            }
            if !any {
                println!("{}", tr("Na ovom ISO-u nema liste zadataka.", "This ISO has no task list."));
            }
        }
        "pass" | "proslo" | "prošlo" => set_mark(num(), b'P'),
        "fail" | "nije" => set_mark(num(), b'F'),
        "skip" | "preskoci" | "preskoči" => set_mark(num(), b'S'),
        "export" | "izvoz" | "report" | "prijava" => {
            let report = !first.eq_ignore_ascii_case("export") && !first.eq_ignore_ascii_case("izvoz");
            let Some((dir, vol)) = target() else {
                println!("{}", tr("TESTER: nema stika ni diska za upis.", "TESTER: no stick or disk to write to."));
                return;
            };
            let body = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
            // The list is read into TASKS again by markdown(): build in a copy.
            let mut tmp = [0u8; 16 * 1024];
            let mut n = markdown(&mut tmp, if report { rest } else { "" });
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
                let head = b"\n## Boot log (end)\n\n```\n";
                for part in [&head[..], &lb[..kept], b"\n```\n"] {
                    let take = part.len().min(tmp.len() - n);
                    tmp[n..n + take].copy_from_slice(&part[..take]);
                    n += take;
                }
            }
            body[..n].copy_from_slice(&tmp[..n]);
            let name = if report { "neo-bug-report.md" } else { "tester-results.md" };
            if put(dir, name, &body[..n]) {
                println!("{} {}{} ({} B)", tr("Upisano", "Written to"), vol, name, n);
                if report {
                    println!("{} {}", tr("Pošalji ga na", "Send it to"), GITHUB);
                }
            } else {
                println!("{} {}{}", tr("TESTER: upis nije uspeo:", "TESTER: could not write"), vol, name);
            }
        }
        _ => println!("TESTER [TASKS | PASS <n> | FAIL <n> | SKIP <n> | EXPORT | REPORT <{}>]", tr("tekst", "text")),
    }
}
