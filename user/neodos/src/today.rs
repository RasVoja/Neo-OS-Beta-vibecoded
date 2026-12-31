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
//! Step 1426 first part, sorting without AI: rules you can see and switch
//! (`TODAY RULES`): a date in a task (*by 28.12.*, *tomorrow*) moves it up
//! and says *late* once it passed; a recent file whose name shares a word
//! with a task stands beside it; done tasks go to the bottom. Nothing
//! leaves the computer and no model guesses.
//!
//! Inspired by: Microsoft To Do's *My Day* (2017), GNOME's recent files
//! (2011), the Newton's *Assist* (Apple, 1993); for the rules Gmail's
//! filters (Google, 2004) and the Amiga's Reminder (1985).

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
/// With rule 1 the ones with the nearest date come first in each group.
fn order(n: usize) -> ([usize; MOST], usize) {
    let mut o = [0usize; MOST];
    let mut k = 0;
    let dated = rule_on(1);
    let today = today_days();
    for want in [b'*', b'-', b'x'] {
        let start = k;
        for (i, t) in tasks()[..n].iter().enumerate() {
            if t.flag == want {
                o[k] = i;
                k += 1;
            }
        }
        if dated && want != b'x' {
            // A few tasks: a plain insertion sort, stable.
            let key = |i: usize| deadline(tasks()[i].text(), today).unwrap_or(i64::MAX);
            for a in start + 1..k {
                let mut b = a;
                while b > start && key(o[b - 1]) > key(o[b]) {
                    o.swap(b - 1, b);
                    b -= 1;
                }
            }
        }
    }
    (o, k)
}

/// Today as days since 1970.
fn today_days() -> i64 {
    let (y, m, d, _, _, _) = crate::from_unix(neo_rt::clock());
    crate::calendar::days(y as i64, m as i64, d as i64)
}

/// The date a task names, as days since 1970: `28.12.`, `28.12.2026`,
/// `2026-12-28`, *today* / *danas*, *tomorrow* / *sutra*.
fn deadline(text: &str, today: i64) -> Option<i64> {
    // Step 1428: the library knows more ways to write a date (`5. marta`,
    // *do petka*, `March 5`); what it does not take is looked at below.
    let mut found = [neo_assist::Found::default(); 1];
    if neo_assist::dates(text, today, &mut found) == 1 {
        return Some(found[0].day);
    }
    let (ty, _, _, _, _, _) = crate::from_unix(neo_rt::clock());
    for w in text.split(|c: char| c.is_whitespace() || c == ',') {
        let lw = w.trim_end_matches(['!', '?']);
        if word_is(lw, &["today", "danas"]) {
            return Some(today);
        }
        if word_is(lw, &["tomorrow", "sutra"]) {
            return Some(today + 1);
        }
        let mut nums = [0i64; 3];
        let mut k = 0;
        let iso = lw.contains('-');
        for part in lw.split(['.', '-', '/']).filter(|p| !p.is_empty()) {
            let Ok(v) = part.parse::<i64>() else {
                k = 9;
                break;
            };
            if k < 3 {
                nums[k] = v;
            }
            k += 1;
        }
        let (y, m, d) = match (k, iso) {
            (3, true) => (nums[0], nums[1], nums[2]),
            (2, false) if lw.contains('.') => (ty as i64, nums[1], nums[0]),
            (3, false) => (nums[2], nums[1], nums[0]),
            _ => continue,
        };
        if (1..=12).contains(&m) && (1..=31).contains(&d) && (1900..=2099).contains(&y) {
            return Some(crate::calendar::days(y, m, d));
        }
    }
    None
}

/// The three rules: 1 dates move tasks up, 2 recent files that share a
/// word go beside the task, 3 done tasks go to the bottom (it hides
/// nothing, so it stays on). ENVARC:todayrules holds the ones off.
const RULES: [(&str, &str); 3] = [
    (
        "datum u zadatku ga pomera gore i kaže *kasni* kad prođe",
        "a date in a task moves it up and says *late* when it passed",
    ),
    (
        "skorašnji fajl sa istom rečju u imenu stoji pored zadatka",
        "a recent file sharing a word with the task stands beside it",
    ),
    ("gotovi zadaci idu na dno", "done tasks go to the bottom"),
];

fn rule_on(k: usize) -> bool {
    let off = crate::var_text("todayrules").unwrap_or("");
    !off.split(',').any(|w| w.trim().parse::<usize>().ok() == Some(k))
}

/// TODAY RULES [<1|2> ON|OFF].
fn rules(arg: &str) {
    let mut w = arg.split_whitespace();
    if let (Some(Ok(k)), Some(sw)) = (w.next().map(str::parse::<usize>), w.next()) {
        if !(1..=2).contains(&k) {
            println!(
                "{}",
                tr("Pravilo 3 se ne isključuje: ništa ne skriva.", "Rule 3 does not switch off: it hides nothing.")
                    .as_str()
            );
            return;
        }
        let on = word_is(sw, &["on", "da", "ukljuci", "uključi"]);
        let mut off = [false; 3];
        for (k2, o) in off.iter_mut().enumerate().skip(1) {
            *o = !rule_on(k2);
        }
        off[k] = !on;
        let mut line = Txt::new();
        line.push("save todayrules ");
        match (off[1], off[2]) {
            (true, true) => line.push("1,2"),
            (true, false) => line.push("1"),
            (false, true) => line.push("2"),
            _ => line.push("none"),
        }
        crate::setenv(line.as_str());
    }
    println!(
        "{}",
        tr(
            "Pravila za Danas (bez AI, ništa ne napušta računar):",
            "Rules for Today (no AI, nothing leaves the computer):"
        )
        .as_str()
    );
    for (i, (sr, en)) in RULES.iter().enumerate() {
        let on = i == 2 || rule_on(i + 1);
        println!("  {}. [{}] {}", i + 1, if on { "ON " } else { "OFF" }, tr(sr, en).as_str());
    }
    println!("  TODAY RULES <1|2> ON|OFF");
}

/// Is a task with this text there, done or not (step 1428)?
pub fn has(shell: &Shell, text: &str) -> bool {
    let n = load(shell);
    tasks()[..n].iter().any(|t| t.text() == text)
}

/// Adds a task with its file, without a word. False when the list is full.
pub fn add(shell: &Shell, text: &str, file: &str) -> bool {
    let n = load(shell);
    let len = text.len() + if file.is_empty() { 0 } else { 3 + file.len() };
    if n >= MOST || text.len() > 160 {
        return false;
    }
    let t = &mut tasks()[n];
    t.flag = b'-';
    t.line[..text.len()].copy_from_slice(text.as_bytes());
    t.len = text.len();
    // A long path is left out rather than the end of the task.
    if !file.is_empty() && len <= 160 && !file.contains(' ') {
        t.line[text.len()..text.len() + 3].copy_from_slice(b" | ");
        t.line[text.len() + 3..len].copy_from_slice(file.as_bytes());
        t.len = len;
    }
    save(shell, n + 1);
    true
}

/// The open task on top and how many days it still has, if it names a date.
pub fn nearest(shell: &Shell) -> Option<(Txt, Option<i64>)> {
    let n = load(shell);
    let now = today_days();
    let open = |i: &&usize| tasks()[**i].flag != b'x';
    let (o, len) = order(n);
    // The nearest date first, also before a pinned task without one.
    let dated = o[..len].iter().filter(open).filter_map(|&i| deadline(tasks()[i].text(), now).map(|d| (d, i))).min();
    let (day, i) = match dated {
        Some((d, i)) => (Some(d - now), i),
        None => (None, *o[..len].iter().find(open)?),
    };
    let mut t = Txt::new();
    t.push(tasks()[i].text());
    Some((t, day))
}

/// For LIGHTS (step 1424): the open and the done tasks.
pub fn counts(shell: &Shell) -> (usize, usize) {
    let n = load(shell);
    let done = tasks()[..n].iter().filter(|t| t.flag == b'x').count();
    (n - done, done)
}

/// Rule 2: a recent file whose name holds a word (four letters or more) of
/// the task, and that the task does not carry yet.
fn sharing<'a>(t: &Task, recent: &'a str) -> Option<&'a str> {
    for l in recent.lines() {
        let Some(file) = l.split_whitespace().find(|w| w.contains('.')) else { continue };
        if t.files().split_whitespace().any(|f| f.eq_ignore_ascii_case(file)) {
            continue;
        }
        let name = file.rsplit(['/', ':']).next().unwrap_or(file).as_bytes();
        let hit = t
            .text()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() >= 4)
            .any(|w| name.windows(w.len()).any(|x| x.eq_ignore_ascii_case(w.as_bytes())));
        if hit {
            return Some(file);
        }
    }
    None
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
    if word_is(first, &["rules", "pravila"]) {
        rules(rest);
        return None;
    }
    if !first.is_empty() {
        println!("TODAY [ADD <task> [WITH <file>]|DONE <n>|PIN <n>|UNPIN <n>|WITH <n> <file>|OPEN <n>|CLEAR|RULES]");
        println!(
            "DANAS [DODAJ <zadatak> [SA <fajl>]|GOTOVO <n>|ZAKAČI <n>|OTKAČI <n>|SA <n> <fajl>|OTVORI <n>|OČISTI|PRAVILA]"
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
    let mut b = [0u8; 2048];
    let m = shell.read_all(crate::everyday::RECENT_FILE, &mut b).unwrap_or(0);
    let recent = core::str::from_utf8(&b[..m]).unwrap_or("");
    let today = today_days();
    for (k, &i) in o[..len].iter().enumerate() {
        let t = &tasks()[i];
        let mark = match t.flag {
            b'*' => "[*]",
            b'x' => "[x]",
            _ => "[ ]",
        };
        let late = rule_on(1) && t.flag != b'x' && deadline(t.text(), today).is_some_and(|d| d < today);
        let late = if late { tr("  (kasni)", "  (late)") } else { Txt::new() };
        if t.files().is_empty() {
            println!("  {:>2}. {} {}{}", k + 1, mark, t.text(), late.as_str());
        } else {
            println!(
                "  {:>2}. {} {}{}   ({} {})",
                k + 1,
                mark,
                t.text(),
                late.as_str(),
                tr("uz", "with").as_str(),
                t.files()
            );
        }
        if rule_on(2) && t.flag != b'x' {
            if let Some(f) = sharing(t, recent) {
                println!("        {} {}   (TODAY WITH {} {})", tr("možda uz:", "maybe with:").as_str(), f, k + 1, f);
            }
        }
    }
    println!();
    println!("{}", tr("Skorašnji rad (CONTINUE <n> nastavlja):", "Recent work (CONTINUE <n> goes on):").as_str());
    let mut any = false;
    for (i, l) in recent.lines().filter(|l| !l.is_empty()).take(5).enumerate() {
        println!("  {:>2}. {}", i + 1, l);
        any = true;
    }
    if !any {
        println!("  {}", tr("(još ništa)", "(nothing yet)").as_str());
    }
    println!();
    println!("{}", tr("Menjano danas (FIND ALL new:1):", "Changed today (FIND ALL new:1):").as_str());
    crate::usable::find_all(shell, "new:1");
}
