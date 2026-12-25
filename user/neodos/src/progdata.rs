//! Step 1303: every program keeps its data in its own drawer.
//!
//! `PROGDATA:` is `DH0:progdata/`; each program has a drawer there,
//! `PROGDATA:<program>/`, for its settings, caches and private files.
//!
//! - `PROGDATA`: every drawer with its files and size.
//! - `PROGDATA <program>`: the files in one drawer.
//! - `PROGDATA EXPORT <program> [TO <folder/>]`: a copy, on the stick when
//!   one is in.
//! - `PROGDATA REMOVE <program>`: everything the program left, after a
//!   yes (*Remove program* removes what it left).
//!
//! End user: *Remove program* leaves nothing behind. Power user: the
//! drawers, their size, export.
//!
//! Inspired by: PROGDIR: (AmigaOS 2.0, 1990), the app sandbox containers
//! (macOS, 2011), Flatpak's ~/.var/app (2015).

use crate::{tr, Shell, Txt, VOLUMES};
use neo_rt::println;

const ROOT: &str = "progdata/";
const MOST: usize = 48;

/// The drawers: (name, files, bytes).
fn drawers(out: &mut [(Txt, usize, u64); MOST]) -> usize {
    let dir = VOLUMES[crate::DH0].1;
    let mut count = 0;
    let mut name = [0u8; 100];
    let mut index = 0;
    while let Ok(n) = neo_rt::list(dir, index, &mut name) {
        index += 1;
        let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
        let Some(rest) = shown.strip_prefix(ROOT) else { continue };
        let Some((prog, file)) = rest.split_once('/') else { continue };
        if prog.is_empty() || file.is_empty() {
            continue;
        }
        let size = size_of(shown);
        let at = match out[..count].iter().position(|d| d.0.as_str() == prog) {
            Some(k) => k,
            None if count < MOST => {
                out[count].0.push(prog);
                count += 1;
                count - 1
            }
            None => continue,
        };
        out[at].1 += 1;
        out[at].2 += size;
    }
    count
}

fn size_of(path: &str) -> u64 {
    let dir = VOLUMES[crate::DH0].1;
    let Ok(f) = neo_rt::open(dir, path) else { return 0 };
    let n = neo_rt::file_size(f).unwrap_or(0);
    let _ = neo_rt::close(f);
    n
}

/// Each file of one drawer, as its name inside the drawer.
fn each(prog: &str, found: &mut dyn FnMut(&str, &str)) {
    let dir = VOLUMES[crate::DH0].1;
    let mut name = [0u8; 100];
    let mut index = 0;
    while let Ok(n) = neo_rt::list(dir, index, &mut name) {
        index += 1;
        let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
        let Some(rest) = shown.strip_prefix(ROOT) else { continue };
        let Some((p, file)) = rest.split_once('/') else { continue };
        if p.eq_ignore_ascii_case(prog) && !file.is_empty() {
            found(shown, file);
        }
    }
}

fn kb(bytes: u64) -> u64 {
    bytes.div_ceil(1024)
}

#[inline(never)]
pub fn command(shell: &mut Shell, arg: &str) {
    let a = arg.trim();
    let (word, rest) = a.split_once(' ').map(|(x, y)| (x, y.trim())).unwrap_or((a, ""));
    if word.is_empty() {
        list();
    } else if word.eq_ignore_ascii_case("remove") || word.eq_ignore_ascii_case("ukloni") {
        remove(shell, rest);
    } else if word.eq_ignore_ascii_case("export") || word.eq_ignore_ascii_case("izvezi") {
        export(shell, rest);
    } else {
        one(word);
    }
}

fn list() {
    let mut d: [(Txt, usize, u64); MOST] = core::array::from_fn(|_| (Txt::new(), 0, 0));
    let n = drawers(&mut d);
    println!("{}", tr("Fioke programa (PROGDATA: = DH0:progdata/):", "Program drawers (PROGDATA: = DH0:progdata/):"));
    if n == 0 {
        println!("  {}", tr("Još nijedan program nije ostavio podatke.", "No program has left data yet."));
    }
    let mut total = 0;
    for (name, files, bytes) in &d[..n] {
        println!("  {:<16}{:>4} {}  {:>6} KB", name.as_str(), files, tr("fajlova", "files"), kb(*bytes));
        total += bytes;
    }
    if n > 0 {
        println!("  {} {} KB", tr("Ukupno:", "Total:"), kb(total));
    }
    println!(
        "PROGDATA <{}> | EXPORT <{}> [TO <folder/>] | REMOVE <{}>",
        tr("program", "program"),
        tr("program", "program"),
        tr("program", "program")
    );
}

fn one(prog: &str) {
    println!("PROGDATA:{}/", prog);
    let mut count = 0;
    each(prog, &mut |path, file| {
        println!("  {:<32}{:>8} B", file, size_of(path));
        count += 1;
    });
    if count == 0 {
        println!("  {}", tr("Prazno (ili nema takve fioke).", "Empty (or no such drawer)."));
    }
}

#[inline(never)]
fn export(shell: &mut Shell, rest: &str) {
    let (prog, to) = match rest.split_once(' ') {
        Some((p, t)) => (p.trim(), t.trim().trim_start_matches("TO ").trim_start_matches("to ").trim()),
        None => (rest.trim(), ""),
    };
    if prog.is_empty() {
        println!("PROGDATA EXPORT <program> [TO <folder/>]");
        return;
    }
    let mut place = Txt::new();
    if to.is_empty() {
        let stick = crate::writable(VOLUMES[4].1);
        place.push(if stick { "USB0:" } else { "DH0:" });
        place.push("progdata-");
        place.push(prog);
        place.push("/");
    } else {
        place.push(to);
        if !to.ends_with('/') && !to.ends_with(':') {
            place.push("/");
        }
    }
    let mut copied = 0;
    let mut files: [Txt; MOST] = core::array::from_fn(|_| Txt::new());
    let mut n = 0;
    each(prog, &mut |_, file| {
        if n < MOST {
            files[n].push(file);
            n += 1;
        }
    });
    for f in &files[..n] {
        let mut from = Txt::new();
        from.push("DH0:");
        from.push(ROOT);
        from.push(prog);
        from.push("/");
        from.push(f.as_str());
        let mut dst = Txt::new();
        dst.push(place.as_str());
        dst.push(f.as_str());
        if shell.copy_quiet(from.as_str(), dst.as_str(), true) {
            copied += 1;
        }
    }
    println!("{} {} {} {}", tr("Izvezeno", "Exported"), copied, tr("fajlova u", "files to"), place.as_str());
}

/// Step 1417: no "Are you sure?". The files go to the Bin at once and
/// the answer says how to bring them back (RESTORE, or UNDO for the last).
#[inline(never)]
fn remove(shell: &mut Shell, prog: &str) {
    if prog.is_empty() {
        println!("PROGDATA REMOVE <program>");
        return;
    }
    let mut files = 0;
    let mut bytes = 0;
    each(prog, &mut |path, _| {
        files += 1;
        bytes += size_of(path);
    });
    if files == 0 {
        println!("{} PROGDATA:{}/", tr("Nema ničega u", "Nothing in"), prog);
        return;
    }
    // Each delete changes the list: look again until the drawer is empty.
    let mut gone = 0;
    for _ in 0..files {
        let mut first = Txt::new();
        each(prog, &mut |path, _| {
            if first.as_str().is_empty() {
                first.push(path);
            }
        });
        if first.as_str().is_empty() {
            break;
        }
        let mut full = Txt::new();
        full.push("DH0:");
        full.push(first.as_str());
        shell.delete(full.as_str());
        crate::usable::after_delete(shell, full.as_str());
        gone += 1;
        if gone >= files {
            break;
        }
    }
    println!(
        "{} {} {} ({} KB) {} PROGDATA:{}/ {}",
        tr("Premešteno", "Moved"),
        gone,
        tr("fajlova", "files"),
        kb(bytes),
        tr("iz", "from"),
        prog,
        tr("u Kantu.", "to the Bin.")
    );
    println!(
        "{}",
        tr(
            "Predomislio si se? UNDO vraća poslednji, BIN pokazuje sve, RESTORE <fajl> vraća jedan.",
            "Changed your mind? UNDO brings back the last one, BIN shows them all, RESTORE <file> brings one back."
        )
    );
}
