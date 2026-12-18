//! Three Caretaker jobs in Neo DOS, first parts:
//!
//! - `TASKS GROUPS` (SR `ZADACI GRUPE`, step 273): the tasks in three
//!   groups, *System* (the services that keep the desk going), *Yours*
//!   (programs you started) and *Background* (the kernel's own workers),
//!   with the processor time of each group.
//! - `STARTUP LIST|OFF <n>|ON <n>|ADD <line>|REMOVE <n>` (step 235, the Neo
//!   Startup Editor): the lines of `DH0:s/user-startup` with numbers; OFF
//!   turns a line into a comment (`; off: `), ON brings it back.
//! - `CLEAN` (SR `CISTI`, step 255, the Caretaker's Cleaning tab): a list of
//!   what can go (TEMP:, DH0:t/, print jobs and screen grabs in RAM:),
//!   with sizes; nothing is removed until `CLEAN DO`.
//!
//! Inspired by: Executive and its task priorities (Amiga, 1990s), the
//! Startup tab of Windows' Task Manager (Windows 8, 2012), BleachBit
//! (Linux, 2008) and Disk Cleanup (Windows 98, 1998).

use crate::{close_after, tr, Shell, DH0, RAM, VOLUMES};
use neo_rt::lang::Txt;
use neo_rt::println;

pub fn tasks_groups() {
    let mut buf = [0u8; 8192];
    let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_TASKS, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    // [System, Yours, Background]: count, centiseconds, names.
    let mut count = [0u32; 3];
    let mut cs = [0u64; 3];
    let mut names = [Txt::new(), Txt::new(), Txt::new()];
    for l in text.lines() {
        let w: [&str; 6] = {
            let mut it = l.split_whitespace();
            let mut a = [""; 6];
            for x in a.iter_mut() {
                *x = it.next().unwrap_or("");
            }
            a
        };
        if w[0].parse::<u64>().is_err() {
            continue;
        }
        let g = match w[3] {
            "system" => 0,
            "program" => 1,
            "kernel" => 2,
            _ => continue,
        };
        count[g] += 1;
        let (s, c) = w[4].split_once('.').unwrap_or((w[4], "0"));
        cs[g] += s.parse::<u64>().unwrap_or(0) * 100 + c.parse::<u64>().unwrap_or(0);
        if names[g].as_str().len() < 60 && w[2] != "ended" {
            if !names[g].as_str().is_empty() {
                names[g].push(", ");
            }
            names[g].push(w[1]);
        }
    }
    let total = cs.iter().sum::<u64>().max(1);
    let heads = [
        tr("Sistem (drži sto)", "System (keeps the desk going)"),
        tr("Tvoji programi", "Yours"),
        tr("U pozadini (radnici jezgra)", "Background (the kernel's workers)"),
    ];
    for g in 0..3 {
        println!(
            "{}: {} {}, {}.{:02} s ({}%)",
            heads[g].as_str(),
            count[g],
            tr("zadataka", "tasks").as_str(),
            cs[g] / 100,
            cs[g] % 100,
            cs[g] * 100 / total
        );
        if !names[g].as_str().is_empty() {
            println!("  {}", names[g].as_str());
        }
    }
    println!(
        "{}",
        tr(
            "BREAK, PAUSE i RESUME rade samo na tvojim programima; sistem i pozadina ostaju.",
            "BREAK, PAUSE and RESUME work on your programs only; the system and background are left alone."
        )
    );
}

const USER_STARTUP: &str = "s/user-startup";
const OFF: &str = "; off: ";
/// Step 235: the seconds of each user-startup line at the last start, as
/// `<line> <milliseconds>` lines.
const TIMES: &str = "s/user-startup.times";

/// Step 235: keeps the times the start measured in DH0:s/user-startup.times.
pub fn save_startup_times() {
    let ms = crate::scripts::line_times();
    let mut buf = [0u8; TIMES.len() + 64 * 24];
    buf[..TIMES.len()].copy_from_slice(TIMES.as_bytes());
    let mut k = TIMES.len();
    for (i, &t) in ms.iter().enumerate() {
        if t == u32::MAX {
            continue;
        }
        let mut line = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{} {}\n", i + 1, t));
        let b = line.as_str().as_bytes();
        buf[k..k + b.len()].copy_from_slice(b);
        k += b.len();
    }
    let _ = neo_rt::put(crate::VOLUMES[crate::DH0].1, &buf[..k], TIMES.len());
}

/// The milliseconds of user-startup line `n` (from 1) at the last start.
fn startup_time(times: &str, n: usize) -> Option<u32> {
    times.lines().find_map(|l| {
        let (a, b) = l.split_once(' ')?;
        (a.parse::<usize>().ok()? == n).then(|| b.trim().parse().ok())?
    })
}

pub fn startup_edit(shell: &Shell, arg: &str) -> bool {
    let mut w = arg.splitn(2, ' ');
    let op = w.next().unwrap_or("");
    let rest = w.next().unwrap_or("").trim();
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    if !(is("list", "spisak")
        || is("off", "iskljuci")
        || is("on", "ukljuci")
        || is("add", "dodaj")
        || is("remove", "ukloni"))
    {
        return false;
    }
    if is("on", "ukljuci") && rest.is_empty() {
        // STARTUP ON alone is the old meaning (take STARTUP SKIP back).
        return false;
    }
    let Some(buf) = crate::printing::block(2, 64 * 1024) else {
        println!("{}", tr("Nema memorije.", "No memory."));
        return true;
    };
    let (head, body) = buf.split_at_mut(USER_STARTUP.len());
    let n = shell.read_all("dh0:s/user-startup", body).unwrap_or(0);
    let text = core::str::from_utf8(&body[..n]).unwrap_or("");
    if is("list", "spisak") {
        println!("DH0:s/user-startup:");
        if text.trim().is_empty() {
            println!("  {}", tr("(prazno; STARTUP ADD <red> dodaje red)", "(empty; STARTUP ADD <line> adds a line)"));
        }
        // Step 235: how long each line took at the last start.
        let mut tbuf = [0u8; 64 * 24];
        let tn = shell.read_all("dh0:s/user-startup.times", &mut tbuf).unwrap_or(0);
        let times = core::str::from_utf8(&tbuf[..tn]).unwrap_or("");
        for (i, l) in text.lines().enumerate() {
            let state = if l.starts_with(OFF) { tr("isključen", "off") } else { tr("", "") };
            match startup_time(times, i + 1) {
                Some(ms) => println!(
                    "  {:3} {} {}({}.{:02} s)",
                    i + 1,
                    l.strip_prefix(OFF).unwrap_or(l),
                    state.as_str(),
                    ms / 1000,
                    ms % 1000 / 10
                ),
                None => println!("  {:3} {} {}", i + 1, l.strip_prefix(OFF).unwrap_or(l), state.as_str()),
            }
        }
        println!(
            "{}",
            tr(
                "STARTUP OFF <n> isključi red, ON <n> vrati, ADD <red> doda, REMOVE <n> ukloni. Važi od sledećeg starta.",
                "STARTUP OFF <n> turns a line off, ON <n> back on, ADD <line> adds one, REMOVE <n> removes it. From the next start."
            )
        );
        return true;
    }
    // Build the new file in a second block, then write it.
    let Some(out) = crate::printing::block(3, 64 * 1024 + 64) else {
        println!("{}", tr("Nema memorije.", "No memory."));
        return true;
    };
    out[..USER_STARTUP.len()].copy_from_slice(USER_STARTUP.as_bytes());
    let mut k = USER_STARTUP.len();
    let mut put = |s: &str, k: &mut usize| -> bool {
        if *k + s.len() + 1 > out.len() {
            return false;
        }
        out[*k..*k + s.len()].copy_from_slice(s.as_bytes());
        *k += s.len();
        out[*k] = b'\n';
        *k += 1;
        true
    };
    let lines = text.lines().count();
    let which: usize = if is("add", "dodaj") { 0 } else { rest.parse().unwrap_or(0) };
    if !is("add", "dodaj") && (which == 0 || which > lines) {
        println!("STARTUP: {} 1-{}", tr("broj reda", "line number"), lines);
        return true;
    }
    let mut done = Txt::new();
    for (i, l) in text.lines().enumerate() {
        if i + 1 != which {
            put(l, &mut k);
            continue;
        }
        if is("off", "iskljuci") {
            if l.starts_with(OFF) {
                put(l, &mut k);
            } else {
                let mut t = Txt::new();
                t.push(OFF);
                t.push(l);
                put(t.as_str(), &mut k);
            }
            done.push(tr("isključen: ", "off: ").as_str());
            done.push(l.strip_prefix(OFF).unwrap_or(l));
        } else if is("on", "ukljuci") {
            put(l.strip_prefix(OFF).unwrap_or(l), &mut k);
            done.push(tr("uključen: ", "on: ").as_str());
            done.push(l.strip_prefix(OFF).unwrap_or(l));
        } else {
            done.push(tr("uklonjen: ", "removed: ").as_str());
            done.push(l);
        }
    }
    if is("add", "dodaj") {
        if rest.is_empty() {
            println!("STARTUP ADD <{}>", tr("red", "line"));
            return true;
        }
        put(rest, &mut k);
        done.push(tr("dodat: ", "added: ").as_str());
        done.push(rest);
    }
    let _ = head;
    match neo_rt::put(VOLUMES[DH0].1, &out[..k], USER_STARTUP.len()) {
        Ok(_) => println!("DH0:s/user-startup {} {}", tr("red", "line").as_str(), done.as_str()),
        Err(e) => Shell::say_write_error("DH0:s/user-startup", e),
    }
    true
}

/// What CLEAN looks at: (volume, prefix, suffix, Serbian, English).
const KINDS: [(usize, &str, &str, &str, &str); 5] = [
    (RAM, "t/", "", "TEMP: (privremeni fajlovi)", "TEMP: (temporary files)"),
    (DH0, "t/", "", "DH0:t/ (privremeni fajlovi na disku)", "DH0:t/ (temporary files on the disk)"),
    (RAM, "", ".pcl", "Poslovi za štampu u RAM: (.pcl)", "Print jobs in RAM: (.pcl)"),
    (RAM, "", ".pwg", "Poslovi za štampu u RAM: (.pwg)", "Print jobs in RAM: (.pwg)"),
    (RAM, "grab-", ".qoi", "Snimci ekrana u RAM: (grab-*.qoi)", "Screen grabs in RAM: (grab-*.qoi)"),
];

fn matches(name: &str, prefix: &str, suffix: &str) -> bool {
    name.starts_with(prefix) && (suffix.is_empty() || name.ends_with(suffix)) && !name.contains("/.")
}

pub fn clean(arg: &str) {
    let go = arg.trim().eq_ignore_ascii_case("do") || arg.trim().eq_ignore_ascii_case("ocisti");
    if !arg.trim().is_empty() && !go {
        println!("CLEAN [DO]");
        return;
    }
    let (mut all_files, mut all_bytes, mut gone) = (0usize, 0u64, 0usize);
    println!("{}", tr("Čišćenje (ništa se ne briše pre CLEAN DO):", "Cleaning (nothing is removed before CLEAN DO):"));
    for (v, prefix, suffix, sr, en) in KINDS {
        let dir = VOLUMES[v].1;
        if !crate::present(dir) {
            continue;
        }
        let (mut files, mut bytes, mut index) = (0usize, 0u64, 0);
        let mut buf = [0u8; 100];
        while let Ok(n) = neo_rt::list(dir, index, &mut buf) {
            index += 1;
            let Ok(name) = core::str::from_utf8(&buf[..n.min(buf.len())]) else { continue };
            if matches(name, prefix, suffix) {
                files += 1;
                bytes += neo_rt::open(dir, name).and_then(|f| close_after(f, neo_rt::file_size(f))).unwrap_or(0);
            }
        }
        if go && files > 0 {
            // Each delete changes the list: look again from the start.
            'again: for _ in 0..5000 {
                let mut index = 0;
                while let Ok(n) = neo_rt::list(dir, index, &mut buf) {
                    index += 1;
                    let Ok(name) = core::str::from_utf8(&buf[..n.min(buf.len())]) else { continue };
                    if matches(name, prefix, suffix) && neo_rt::remove(dir, name).is_ok() {
                        gone += 1;
                        continue 'again;
                    }
                }
                break;
            }
        }
        println!(
            "  {:<44} {:4} {}, {} KiB",
            tr(sr, en).as_str(),
            files,
            tr("fajlova", "files").as_str(),
            bytes.div_ceil(1024)
        );
        all_files += files;
        all_bytes += bytes;
    }
    if go {
        println!("{} {} {}.", tr("Obrisano:", "Removed:"), gone, tr("fajlova", "files"));
    } else {
        println!(
            "{} {} {}, {} KiB. {}",
            tr("Ukupno", "In all"),
            all_files,
            tr("fajlova", "files"),
            all_bytes.div_ceil(1024),
            tr("CLEAN DO ih briše.", "CLEAN DO removes them.")
        );
    }
}
