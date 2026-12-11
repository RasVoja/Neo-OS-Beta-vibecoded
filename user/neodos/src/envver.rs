//! Ten versions of every saved setting (steps 277 and 278).
//!
//! Each time `SETENV SAVE <name> <text>` changes what `ENVARC:<name>`
//! holds, the text it held before goes into `DH0:envver/<name>`, newest
//! first, with the time it was replaced; the ten newest are kept.
//! `ENVARC VERSIONS <name>` lists them, `ENVARC RESTORE <name> <n>` puts
//! version n back (and the text it replaces becomes a version itself, so a
//! restore can be undone the same way). The versions are outside
//! `ENVARC:`, so loading settings at start never sees them, and the backup
//! (steps 361 and 362) carries them with the settings.
//!
//! Inspired by: AmigaOS `ENV:`/`ENVARC:` with *Use* and *Save* (AmigaOS 2.0,
//! 1990), VMS file versions (`FILE.TXT;3`, DEC, 1977), and Time Machine's
//! "go back" for one file (macOS 10.5, 2007).

use crate::{from_unix, setenv, tr, writable, DH0, ENVARC, VOLUMES};
use neo_rt::println;

/// Where the versions live on DH0:.
pub const DIR: &str = "envver/";
/// How many versions a setting keeps.
const KEEP: usize = 10;

/// Reads a small file into `buf`; 0 when it is not there.
pub fn read_small(disk: neo_rt::Handle, path: &str, buf: &mut [u8]) -> usize {
    let Ok(f) = neo_rt::open(disk, path) else { return 0 };
    let mut got = 0;
    while got < buf.len() {
        match neo_rt::read(f, &mut buf[got..], got as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => got += k,
        }
    }
    let _ = neo_rt::close(f);
    got
}

fn path<'a>(buf: &'a mut [u8; 64], dir: &str, name: &str) -> &'a str {
    let n = dir.len() + name.len().min(64 - dir.len());
    buf[..dir.len()].copy_from_slice(dir.as_bytes());
    buf[dir.len()..n].copy_from_slice(&name.as_bytes()[..n - dir.len()]);
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// SETENV SAVE calls this before it writes `new`: the text ENVARC: held
/// becomes the newest version.
pub fn remember(name: &str, new: &str) {
    let disk = VOLUMES[DH0].1;
    if !writable(disk) {
        return;
    }
    let mut pb = [0u8; 64];
    let mut old = [0u8; 256];
    let n = read_small(disk, path(&mut pb, ENVARC, name), &mut old);
    let old = core::str::from_utf8(&old[..n]).unwrap_or("").trim();
    if old.is_empty() || old == new.trim() {
        return;
    }
    let mut vb = [0u8; 64];
    let vpath = path(&mut vb, DIR, name);
    let mut had = [0u8; 4096];
    let k = read_small(disk, vpath, &mut had);
    // The path, then the new list: the replaced text first, then up to
    // nine older ones.
    let mut all = [0u8; 64 + 4096];
    let mut at = vpath.len();
    all[..at].copy_from_slice(vpath.as_bytes());
    let mut line = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{} {}\n", neo_rt::clock(), old));
    let l = line.as_str().as_bytes();
    all[at..at + l.len()].copy_from_slice(l);
    at += l.len();
    for prev in core::str::from_utf8(&had[..k]).unwrap_or("").lines().take(KEEP - 1) {
        if at + prev.len() + 1 > all.len() {
            break;
        }
        all[at..at + prev.len()].copy_from_slice(prev.as_bytes());
        all[at + prev.len()] = b'\n';
        at += prev.len() + 1;
    }
    let _ = neo_rt::put(disk, &all[..at], vpath.len());
}

/// The versions of `name`, newest first: (time replaced, text).
fn each<'a>(had: &'a [u8]) -> impl Iterator<Item = (u64, &'a str)> {
    core::str::from_utf8(had).unwrap_or("").lines().filter_map(|l| {
        let (t, text) = l.split_once(' ')?;
        Some((t.parse().ok()?, text))
    })
}

/// `ENVARC VERSIONS <name>` and `ENVARC RESTORE <name> <n>`; true when the
/// words were one of these.
pub fn command(arg: &str) -> bool {
    let mut w = arg.split_whitespace();
    let Some(what) = w.next() else { return false };
    let versions = what.eq_ignore_ascii_case("versions") || what.eq_ignore_ascii_case("verzije");
    let restore = what.eq_ignore_ascii_case("restore") || what.eq_ignore_ascii_case("vrati");
    if !versions && !restore {
        return false;
    }
    let Some(name) = w.next().filter(|n| crate::env_name_ok(n)) else {
        println!("ENVARC VERSIONS <name> | ENVARC RESTORE <name> <n>");
        return true;
    };
    let disk = VOLUMES[DH0].1;
    let mut vb = [0u8; 64];
    let mut had = [0u8; 4096];
    let k = read_small(disk, path(&mut vb, DIR, name), &mut had);
    let mut pb = [0u8; 64];
    let mut now = [0u8; 256];
    let c = read_small(disk, path(&mut pb, ENVARC, name), &mut now);
    let now = core::str::from_utf8(&now[..c]).unwrap_or("").trim();
    if versions {
        println!("ENVARC:{} {} {}", name, tr("sada:", "now:"), if now.is_empty() { "-" } else { now });
        let mut count = 0;
        for (i, (t, text)) in each(&had[..k]).enumerate() {
            let (y, mo, d, h, mi, _) = from_unix(t);
            println!(
                "  {:>2}. {}  ({} {:04}-{:02}-{:02} {:02}:{:02} UTC)",
                i + 1,
                text,
                tr("zamenjeno", "replaced"),
                y,
                mo,
                d,
                h,
                mi
            );
            count += 1;
        }
        if count == 0 {
            println!("  {}", tr("Nema ranijih verzija.", "No earlier versions."));
        } else {
            println!("  ENVARC RESTORE {} <1-{}>", name, count);
        }
        return true;
    }
    let n: usize = w.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let Some((_, text)) = each(&had[..k]).nth(n.wrapping_sub(1)) else {
        println!("{} ENVARC VERSIONS {}", tr("Nema te verzije:", "No such version:"), name);
        return true;
    };
    let mut line = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save {} {}", name, text));
    setenv(line.as_str());
    println!(
        "{} {} {}",
        tr("Vraćena verzija", "Version"),
        n,
        tr("(ono što je zamenjeno je sada verzija 1).", "is back (what it replaced is now version 1).")
    );
    true
}
