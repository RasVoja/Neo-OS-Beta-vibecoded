//! TREASURY / RIZNICA (step 879, first part): the Treasury as a shelf.
//! Every group of programs (the same groups as INSTALL GROUPS, step 878)
//! stands on the shelf as *Installed* or *Add*; ADD and REMOVE are one
//! word each and are kept in `ENVARC:shelf`. A pack without the internet
//! (`TREASURY PACK USB0:<name>.tar`, a tar with `SHA256SUMS`) is opened
//! and every file checked before anything is put in. The downloads in the
//! background with the look's progress bar come with the network packages.
//!
//! Inspired by: the Steam library (Valve, 2003), Aminet and its CDs
//! (Amiga, 1992), the Debian CD sets (1990s).

use crate::groups::{chosen, is_in, GROUPS};
use crate::{setenv, tr, var_text, Shell};
use neo_rt::println;

fn shelf() -> &'static str {
    var_text("shelf").unwrap_or("").trim_matches('"')
}

/// Is group `k` on the shelf as installed? The shelf's own list wins;
/// without one, what the Installer chose.
fn installed(k: usize) -> bool {
    let word = GROUPS[k].0;
    let s = shelf();
    if s.is_empty() || s == "-" {
        return is_in(chosen(), k);
    }
    s.split(',').any(|w| w == word)
}

fn save(list: &[bool; 8]) {
    let mut t = neo_rt::lang::Txt::new();
    t.push("save shelf ");
    let mut any = false;
    for (k, &on) in list.iter().enumerate() {
        if on {
            if any {
                t.push(",");
            }
            t.push(GROUPS[k].0);
            any = true;
        }
    }
    if !any {
        t.push("-");
    }
    setenv(t.as_str());
}

fn find(word: &str) -> Option<usize> {
    GROUPS.iter().position(|g| {
        g.0.eq_ignore_ascii_case(word) || g.1.eq_ignore_ascii_case(word) || g.2.eq_ignore_ascii_case(word)
    })
}

pub fn command(shell: &Shell, arg: &str) {
    let (op, rest) = arg.trim().split_once(' ').map_or((arg.trim(), ""), |(a, b)| (a, b.trim()));
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    if op.is_empty() || is("list", "spisak") {
        println!("{}", tr("Riznica, polica:", "The Treasury, the shelf:"));
        for (k, g) in GROUPS.iter().enumerate() {
            let state = if installed(k) { tr("Instalirano", "Installed") } else { tr("Dodaj", "Add") };
            println!("  [{}] {} ({} MB): {}", state.as_str(), tr(g.1, g.2).as_str(), g.3, tr(g.5, g.6).as_str());
        }
        println!(
            "{}",
            tr(
                "RIZNICA ADD|REMOVE <grupa>, RIZNICA PACK <fajl.tar> paket sa USB-a bez interneta.",
                "TREASURY ADD|REMOVE <group>, TREASURY PACK <file.tar> a pack from USB with no internet."
            )
        );
        return;
    }
    if is("reach", "doseg") {
        // Step 1193: what a group can reach, in plain words.
        return crate::modes::reach(rest);
    }
    if is("pack", "paket") {
        return pack(shell, rest);
    }
    let Some(k) = find(rest) else {
        println!("{} {}", tr("Nema takve grupe:", "No such group:"), rest);
        return;
    };
    let mut list = [false; 8];
    for (i, v) in list.iter_mut().enumerate() {
        *v = installed(i);
    }
    let name = tr(GROUPS[k].1, GROUPS[k].2);
    if is("add", "dodaj") {
        list[k] = true;
        save(&list);
        println!(
            "{} {} {}",
            name.as_str(),
            tr("je na polici kao Instalirano.", "is on the shelf as Installed."),
            tr(
                "Preuzimanje u pozadini dolazi sa mrežnim paketima; do tada PACK sa USB-a.",
                "Downloading in the background comes with the network packages; until then PACK from USB."
            )
        );
    } else if is("remove", "ukloni") {
        if k == 0 {
            println!(
                "{}",
                tr("Osnovno ostaje: bez njega Neo ne radi.", "Basics stay: Neo does not work without them.")
            );
            return;
        }
        list[k] = false;
        save(&list);
        println!("{} {}", name.as_str(), tr("je sklonjen sa police, čisto.", "is taken off the shelf, cleanly."));
    } else {
        println!("TREASURY [LIST | ADD <group> | REMOVE <group> | PACK <file.tar>]");
    }
}

/// A pack: a ustar file with SHA256SUMS; every file is checked.
fn pack(shell: &Shell, name: &str) {
    let Some(buf) = crate::printing::block(1, 4 << 20) else {
        println!("{}", tr("Nema memorije.", "No memory."));
        return;
    };
    let Some(n) = shell.read_all(name, buf) else {
        crate::no_file(name);
        return;
    };
    let tar = &buf[..n];
    // (name, data) of each file.
    let mut files: [(&[u8], &[u8]); 64] = [(&[], &[]); 64];
    let mut count = 0;
    let mut at = 0;
    while at + 512 <= tar.len() && tar[at] != 0 && count < files.len() {
        let h = &tar[at..at + 512];
        let fname = &h[..h[..100].iter().position(|&b| b == 0).unwrap_or(100)];
        let size_txt = core::str::from_utf8(&h[124..136]).unwrap_or("").trim_matches(|c: char| c == '\0' || c == ' ');
        let size = usize::from_str_radix(size_txt, 8).unwrap_or(0);
        let start = at + 512;
        if start + size > tar.len() {
            println!("TREASURY: {} {}", name, tr("je presečen.", "is cut short."));
            return;
        }
        if h[156] == b'0' || h[156] == 0 {
            files[count] = (fname, &tar[start..start + size]);
            count += 1;
        }
        at = start + size.div_ceil(512) * 512;
    }
    let Some(sums) = files[..count].iter().find(|f| f.0 == b"SHA256SUMS").map(|f| f.1) else {
        println!(
            "TREASURY: {} {}",
            name,
            tr("nema SHA256SUMS: nije paket Riznice.", "has no SHA256SUMS: not a Treasury pack.")
        );
        return;
    };
    let sums = core::str::from_utf8(sums).unwrap_or("");
    let (mut good, mut bad) = (0, 0);
    for (fname, data) in files[..count].iter().filter(|f| f.0 != b"SHA256SUMS") {
        let fname = core::str::from_utf8(fname).unwrap_or("?");
        let want = sums.lines().find_map(|l| {
            let (sum, file) = l.split_once("  ")?;
            (file.trim() == fname).then_some(sum.trim())
        });
        let mut h = neo_disc::sha256::Sha256::new();
        h.update(data);
        let hex = neo_disc::sha256::hex(&h.finish());
        let ok = want.is_some_and(|w| w.as_bytes().eq_ignore_ascii_case(&hex));
        println!("  {} {:>8} {}", if ok { tr("u redu", "ok") } else { tr("LOŠE", "BAD") }.as_str(), data.len(), fname);
        if ok {
            good += 1;
        } else {
            bad += 1;
        }
    }
    if bad == 0 && good > 0 {
        println!(
            "{} {} {}",
            tr("Paket je ceo:", "The pack is whole:"),
            good,
            tr("fajlova, svaki se slaže sa SHA-256.", "files, each matches its SHA-256.")
        );
    } else {
        println!(
            "{} {} {}",
            tr("Paket nije ceo:", "The pack is not whole:"),
            bad,
            tr("fajlova ne valja; ništa se ne stavlja na policu.", "files are wrong; nothing goes on the shelf.")
        );
    }
}
