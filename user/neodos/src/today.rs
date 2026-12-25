//! Step 1425 first part: `TODAY` (SR `DANAS`). One view of the day: the
//! date and holiday, today's tasks (pinned ones on top), and the recent
//! work CONTINUE remembers. A task can carry its files (`TODAY ADD call the
//! bank WITH DH0:racun.pdf`), so `TODAY OPEN 1` opens them all.
//!
//! End user: *what do I do today?* in one place.
//! Power user: tasks are plain lines in DH0:system/today.list, one per
//! task: `-` open, `*` pinned, `x` done, then the text, then `|` and the
//! files. Neo's own notes in DH0:system/ are skipped by SEARCH.
//!
//! Inspired by: Microsoft To Do's *My Day* (2017), GNOME's recent files
//! (2011), the Newton's *Assist* (Apple, 1993).

use crate::{tr, Shell, Txt};
use neo_rt::println;

const LIST: &str = "DH0:system/today.list";
/// At most this many tasks are kept.
const MOST: usize = 24;

struct Task {
    flag: u8,
    line: [u8; 160],
    len: usize,
}

impl Task {
    fn text(&self) -> &str {
        let all = core::str::from_utf8(&self.line[..self.len]).unwrap_or("");
        all.split_once(" | ").map_or(all, |(t, _)| t)
    }

    fn files(&self) -> &str {
        let all = core::str::from_utf8(&self.line[..self.len]).unwrap_or("");
        all.split_once(" | ").map_or("", |(_, f)| f)
    }
}

const EMPTY: Task = Task { flag: b'-', line: [0; 160], len: 0 };
static mut TASKS: [Task; MOST] = [EMPTY; MOST];

fn tasks() -> &'static mut [Task; MOST] {
    // Safe: only the one thread of Neo DOS uses it, one command at a time.
    unsafe { &mut *core::ptr::addr_of_mut!(TASKS) }
}

fn load(shell: &Shell) -> usize {
    let mut b = [0u8; 4096];
    let n = shell.read_all(LIST, &mut b).unwrap_or(0);
    let t = tasks();
    let mut k = 0;
    for l in core::str::from_utf8(&b[..n]).unwrap_or("").lines() {
        let l = l.trim_end();
        if k >= MOST || l.len() < 3 {
            continue;
        }
        let flag = l.as_bytes()[0];
        if !matches!(flag, b'-' | b'*' | b'x') {
            continue;
        }
        let rest = l[1..].trim_start().as_bytes();
        let len = rest.len().min(160);
        t[k].flag = flag;
        t[k].line[..len].copy_from_slice(&rest[..len]);
        t[k].len = len;
        k += 1;
    }
    k
}

fn save(shell: &Shell, n: usize) {
    let mut out = [0u8; 4096];
    let mut len = 0;
    for t in &tasks()[..n] {
        if len + t.len + 3 > out.len() {
            break;
        }
        out[len] = t.flag;
        out[len + 1] = b' ';
        out[len + 2..len + 2 + t.len].copy_from_slice(&t.line[..t.len]);
        len += t.len + 2;
        out[len] = b'\n';
        len += 1;
    }
    shell.put_quiet(LIST, &out[..len]);
}

/// The shown order: pinned, then open, then done; numbers follow it.
fn order(n: usize) -> ([usize; MOST], usize) {
    let mut o = [0usize; MOST];
    let mut k = 0;
    for want in [b'*', b'-', b'x'] {
        for (i, t) in tasks()[..n].iter().enumerate() {
            if t.flag == want {
                o[k] = i;
                k += 1;
            }
        }
    }
    (o, k)
}

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

/// The task behind the shown number `arg`.
fn pick(n: usize, arg: &str) -> Option<usize> {
    let k: usize = arg.trim().parse().ok()?;
    let (o, len) = order(n);
    (k >= 1 && k <= len).then(|| o[k - 1]).or_else(|| {
        println!("{} {} (TODAY {})", tr("Nema zadatka", "No task"), k, tr("ih nabraja", "lists them").as_str());
        None
    })
}

/// TODAY [ADD|DONE|PIN|UNPIN|WITH|OPEN|CLEAR]. Returns the commands to run
/// (one per line) for OPEN.
pub fn command(shell: &Shell, arg: &str) -> Option<Txt> {
    let a = arg.trim();
    let (first, rest) = a.split_once(' ').map_or((a, ""), |(x, y)| (x, y.trim()));
    let mut n = load(shell);
    if word_is(first, &["add", "dodaj"]) {
        if rest.is_empty() {
            println!("TODAY ADD <{}> [WITH <{}> ...]", tr("zadatak", "task").as_str(), tr("fajl", "file").as_str());
            return None;
        }
        if n >= MOST {
            println!(
                "{}",
                tr("Lista je puna; TODAY CLEAR briše gotove.", "The list is full; TODAY CLEAR drops the done ones.")
            );
            return None;
        }
        // "WITH" / "SA" brings the files.
        let (text, files) = split_with(rest);
        let mut line = Txt::new();
        line.push(text);
        if !files.is_empty() {
            line.push(" | ");
            line.push(files);
        }
        let b = line.as_str().as_bytes();
        let len = b.len().min(160);
        let t = &mut tasks()[n];
        t.flag = b'-';
        t.line[..len].copy_from_slice(&b[..len]);
        t.len = len;
        n += 1;
        save(shell, n);
        println!("{} {}", tr("Dodato za danas:", "Added for today:").as_str(), text);
        return None;
    }
    let flag = if word_is(first, &["done", "gotovo", "uradjeno", "urađeno"]) {
        Some(b'x')
    } else if word_is(first, &["pin", "zakaci", "zakači"]) {
        Some(b'*')
    } else if word_is(first, &["unpin", "otkaci", "otkači", "again", "ponovo"]) {
        Some(b'-')
    } else {
        None
    };
    if let Some(f) = flag {
        let i = pick(n, rest)?;
        tasks()[i].flag = f;
        save(shell, n);
        let said = match f {
            b'x' => tr("Gotovo:", "Done:"),
            b'*' => tr("Zakačeno na vrh:", "Pinned on top:"),
            _ => tr("Opet otvoreno:", "Open again:"),
        };
        println!("{} {}", said.as_str(), tasks()[i].text());
        return None;
    }
    if word_is(first, &["with", "sa", "uz"]) {
        let (num, file) = rest.split_once(' ').map_or((rest, ""), |(x, y)| (x, y.trim()));
        if file.is_empty() {
            println!("TODAY WITH <{}> <{}>", tr("broj", "number").as_str(), tr("fajl", "file").as_str());
            return None;
        }
        let i = pick(n, num)?;
        let t = &mut tasks()[i];
        let add: &[u8] = if t.files().is_empty() { b" | " } else { b" " };
        let need = add.len() + file.len();
        if t.len + need > 160 {
            println!("{}", tr("Zadatak već nosi dovoljno fajlova.", "The task already carries enough files."));
            return None;
        }
        t.line[t.len..t.len + add.len()].copy_from_slice(add);
        t.len += add.len();
        t.line[t.len..t.len + file.len()].copy_from_slice(file.as_bytes());
        t.len += file.len();
        save(shell, n);
        println!("{} {}", tr("Uz zadatak:", "With the task:").as_str(), file);
        return None;
    }
    if word_is(first, &["open", "otvori"]) {
        let i = pick(n, rest)?;
        let files = tasks()[i].files();
        if files.is_empty() {
            println!(
                "{}",
                tr(
                    "Ovaj zadatak ne nosi fajlove (TODAY WITH <broj> <fajl>).",
                    "This task carries no files (TODAY WITH <number> <file>)."
                )
            );
            return None;
        }
        let mut lines = Txt::new();
        for f in files.split_whitespace() {
            lines.push("open ");
            lines.push(f);
            lines.push("\n");
        }
        return Some(lines);
    }
    if word_is(first, &["clear", "ocisti", "očisti"]) {
        let mut k = 0;
        for i in 0..n {
            if tasks()[i].flag != b'x' {
                let (a, b) = (k, i);
                if a != b {
                    let (lo, hi) = tasks().split_at_mut(b);
                    lo[a].flag = hi[0].flag;
                    lo[a].line = hi[0].line;
                    lo[a].len = hi[0].len;
                }
                k += 1;
            }
        }
        save(shell, k);
        println!("{} {}", tr("Gotovi zadaci sklonjeni:", "Done tasks put away:").as_str(), n - k);
        return None;
    }
    if !first.is_empty() {
        println!("TODAY [ADD <task> [WITH <file>]|DONE <n>|PIN <n>|UNPIN <n>|WITH <n> <file>|OPEN <n>|CLEAR]");
        println!(
            "DANAS [DODAJ <zadatak> [SA <fajl>]|GOTOVO <n>|ZAKAČI <n>|OTKAČI <n>|SA <n> <fajl>|OTVORI <n>|OČISTI]"
        );
        return None;
    }
    show(shell, n);
    None
}

/// "call the bank WITH a.pdf b.txt": the text and the files.
fn split_with(s: &str) -> (&str, &str) {
    for w in [" with ", " WITH ", " With ", " sa ", " SA ", " Sa ", " uz ", " UZ "] {
        if let Some((t, f)) = s.split_once(w) {
            return (t.trim(), f.trim());
        }
    }
    (s, "")
}

fn show(shell: &Shell, n: usize) {
    crate::calendar::today_line();
    println!();
    println!("{}", tr("Zadaci za danas:", "Today's tasks:").as_str());
    let (o, len) = order(n);
    if len == 0 {
        println!("  {}", tr("(nijedan; TODAY ADD <zadatak> dodaje)", "(none; TODAY ADD <task> adds one)").as_str());
    }
    for (k, &i) in o[..len].iter().enumerate() {
        let t = &tasks()[i];
        let mark = match t.flag {
            b'*' => "[*]",
            b'x' => "[x]",
            _ => "[ ]",
        };
        if t.files().is_empty() {
            println!("  {:>2}. {} {}", k + 1, mark, t.text());
        } else {
            println!("  {:>2}. {} {}   ({} {})", k + 1, mark, t.text(), tr("uz", "with").as_str(), t.files());
        }
    }
    println!();
    println!("{}", tr("Skorašnji rad (CONTINUE <n> nastavlja):", "Recent work (CONTINUE <n> goes on):").as_str());
    let mut b = [0u8; 2048];
    let m = shell.read_all(crate::everyday::RECENT_FILE, &mut b).unwrap_or(0);
    let mut any = false;
    for (i, l) in core::str::from_utf8(&b[..m]).unwrap_or("").lines().filter(|l| !l.is_empty()).take(5).enumerate() {
        println!("  {:>2}. {}", i + 1, l);
        any = true;
    }
    if !any {
        println!("  {}", tr("(još ništa)", "(nothing yet)").as_str());
    }
}
