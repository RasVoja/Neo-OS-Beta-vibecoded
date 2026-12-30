//! Round 45: ideas from GEOS, coded early (docs/GEOS-PROPOSAL.md, steps
//! 1066, 1067 and 1070; they are 1.1 steps and do not count toward 1.0).
//!
//! - 1066 `CLIPS ALBUM` (SR `ISECCI ALBUM`): scrap albums. Named albums of
//!   text clips that survive a restart, leafed through page by page:
//!   `CLIPS ALBUM ADD <album> [text]` keeps the clipboard (or the text) as a
//!   new page, `CLIPS ALBUM <album> [page]` shows a page, `CLIPS ALBUM PICK
//!   <album> <page>` puts it back into the clipboard, `CLIPS ALBUM DEL
//!   <album> <page>` takes it out. All albums live in one plain file,
//!   `DH0:system/albums.list`, one page per line (`album<Tab>text`, a new
//!   line inside a page written as `\n`). Pictures come later.
//! - 1067 `ACCESSORY` (SR `POMOCNI`): the desk accessories, the same short
//!   list from every program: Calculator, Notes, Clock, Calendar, Clips,
//!   Albums and Prefs. `ACCESSORY <name> [...]` opens one; on the desk the
//!   list is Neo menu › Tools › Desk accessories.
//! - 1070 `LEVEL USER BEGINNER|INTERMEDIATE|ADVANCED` (SR `NIVO KORISNIK
//!   POCETNIK|SREDNJI|NAPREDNI`): one level for the whole system. Beginner
//!   turns the expert rows off and puts NeoFilm on its guided level;
//!   Advanced turns them on and puts NeoFilm on its full level;
//!   Intermediate is the usual. Kept in ENVARC:userlevel. (`LEVEL` alone
//!   is still this computer's level, steps 401 to 408.)
//!
//! End user: one word or one menu item each. Power user: the album file is
//! plain text to read, search or back up, and the level is three settings
//! (`expert`, `filmlevel`, `userlevel`) that can also be set one by one.
//!
//! Inspired by: Photo Manager and Text Manager (Berkeley Softworks, GEOS,
//! Commodore 64, 1986), the GEOS desk accessories (1986) and the Apple
//! menu's desk accessories (Macintosh, 1984), the user levels of GeoWorks
//! Ensemble 2.0 (GeoWorks, PC, 1993, to be checked).

use crate::{tr, Shell};
use neo_rt::lang::Txt;
use neo_rt::println;

const ALBUMS: &str = "DH0:system/albums.list";
const ALBUM_LEN: usize = 32 * 1024;
static mut ALBUM_BUF: [u8; ALBUM_LEN] = [0; ALBUM_LEN];
static mut OUT_BUF: [u8; ALBUM_LEN] = [0; ALBUM_LEN];

fn first(arg: &str) -> (&str, &str) {
    let arg = arg.trim();
    match arg.find(char::is_whitespace) {
        Some(i) => (&arg[..i], arg[i..].trim()),
        None => (arg, ""),
    }
}

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

/// The album file as text (empty when there is none yet).
fn load(shell: &Shell) -> &'static str {
    // Safe: the one buffer of this module, used by one command at a time.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(ALBUM_BUF) };
    let n = shell.read_all(ALBUMS, &mut buf[..]).unwrap_or(0);
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// The pages of one album, in order.
fn pages<'a>(all: &'a str, album: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    all.lines().filter_map(move |l| {
        let (a, text) = l.split_once('\t')?;
        a.eq_ignore_ascii_case(album).then_some(text)
    })
}

/// One page as it was: `\n` back to a new line.
fn unescape(text: &str, out: &mut [u8]) -> usize {
    let b = text.as_bytes();
    let (mut i, mut n) = (0, 0);
    while i < b.len() && n < out.len() {
        if b[i] == b'\\' && i + 1 < b.len() && b[i + 1] == b'n' {
            out[n] = b'\n';
            i += 2;
        } else {
            out[n] = b[i];
            i += 1;
        }
        n += 1;
    }
    n
}

fn put(out: &mut [u8], n: &mut usize, b: &[u8]) {
    let m = b.len().min(out.len().saturating_sub(*n));
    out[*n..*n + m].copy_from_slice(&b[..m]);
    *n += m;
}

fn usage() {
    println!(
        "{}",
        tr(
            "ISECCI ALBUM [<album> [strana] | ADD <album> [tekst] | PICK <album> <strana> | DEL <album> <strana>]",
            "CLIPS ALBUM [<album> [page] | ADD <album> [text] | PICK <album> <page> | DEL <album> <page>]"
        )
    );
}

/// CLIPS ALBUM (step 1066).
pub fn album(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    let all = load(shell);
    if w.is_empty() || word_is(w, &["list", "spisak"]) {
        let mut names: [&str; 32] = [""; 32];
        let mut count = [0usize; 32];
        let mut k = 0;
        for l in all.lines() {
            let Some((a, _)) = l.split_once('\t') else { continue };
            match names[..k].iter().position(|n| n.eq_ignore_ascii_case(a)) {
                Some(i) => count[i] += 1,
                None if k < names.len() => {
                    names[k] = a;
                    count[k] = 1;
                    k += 1;
                }
                None => {}
            }
        }
        if k == 0 {
            println!(
                "{}",
                tr(
                    "Albuma još nema. ISECCI ALBUM ADD Recepti čuva isečak iz ostave kao prvu stranu albuma Recepti.",
                    "No albums yet. CLIPS ALBUM ADD Recipes keeps the clipboard as the first page of the album Recipes."
                )
            );
            return;
        }
        println!("{}", tr("Albumi isečaka:", "Scrap albums:"));
        for i in 0..k {
            println!("  {:<24} {} {}", names[i], count[i], tr("str.", "pages"));
        }
        println!(
            "{}",
            tr(
                "ISECCI ALBUM <album> lista stranu po stranu. Ispod haube: DH0:system/albums.list, običan tekst.",
                "CLIPS ALBUM <album> leafs through it page by page. Under the hood: DH0:system/albums.list, plain text."
            )
        );
        return;
    }
    if word_is(w, &["add", "dodaj"]) {
        let (name, text) = first(rest);
        if name.is_empty() || name.contains('\t') {
            usage();
            return;
        }
        let clip = if text.is_empty() { crate::clip::get() } else { text };
        if clip.trim().is_empty() {
            println!(
                "{}",
                tr("Ostava je prazna: prvo nešto kopiraj.", "The clipboard is empty: copy something first.")
            );
            return;
        }
        // Safe: the second buffer of this module.
        let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT_BUF) };
        let mut n = 0;
        put(out, &mut n, all.as_bytes());
        if n > 0 && out[n - 1] != b'\n' {
            put(out, &mut n, b"\n");
        }
        put(out, &mut n, name.as_bytes());
        put(out, &mut n, b"\t");
        for c in clip.trim_end().bytes() {
            match c {
                b'\n' => put(out, &mut n, b"\\n"),
                b'\r' => {}
                b'\t' => put(out, &mut n, b" "),
                _ => put(out, &mut n, &[c]),
            }
        }
        put(out, &mut n, b"\n");
        if n >= out.len() || !shell.put_quiet(ALBUMS, &out[..n]) {
            println!(
                "{}",
                tr(
                    "Album nije snimljen (DH0: je pun ili samo za čitanje).",
                    "The album was not saved (DH0: is full or read-only)."
                )
            );
            return;
        }
        let total = pages(core::str::from_utf8(&out[..n]).unwrap_or(""), name).count();
        println!("{} {} {} {}.", tr("Album", "Album"), name, tr("sada ima strana:", "now has pages:"), total);
        return;
    }
    if word_is(w, &["pick", "uzmi", "del", "obrisi", "obriši"]) {
        let (name, page) = first(rest);
        let Ok(p) = page.trim().parse::<usize>() else {
            usage();
            return;
        };
        let Some(text) = pages(all, name).nth(p.wrapping_sub(1)) else {
            println!("{}", tr("Nema te strane u albumu.", "No such page in the album."));
            return;
        };
        if word_is(w, &["pick", "uzmi"]) {
            let mut t = [0u8; 8192];
            let k = unescape(text, &mut t);
            crate::clip::set(&t[..k]);
            println!(
                "{} {} {} {}",
                tr("Strana", "Page"),
                p,
                tr("je u ostavi (Ctrl+V je kuca), iz albuma", "is in the clipboard (Ctrl+V types it), from the album"),
                name
            );
            return;
        }
        // DEL: every line but that page.
        let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT_BUF) };
        let (mut n, mut seen) = (0, 0);
        for l in all.lines() {
            let mine = l.split_once('\t').is_some_and(|(a, _)| a.eq_ignore_ascii_case(name));
            if mine {
                seen += 1;
                if seen == p {
                    continue;
                }
            }
            let b = l.as_bytes();
            if n + b.len() + 1 > out.len() {
                break;
            }
            out[n..n + b.len()].copy_from_slice(b);
            out[n + b.len()] = b'\n';
            n += b.len() + 1;
        }
        if shell.put_quiet(ALBUMS, &out[..n]) {
            println!("{} {} {} {}.", tr("Strana", "Page"), p, tr("je izvađena iz albuma", "is out of the album"), name);
        } else {
            println!("{}", tr("Album nije snimljen.", "The album was not saved."));
        }
        return;
    }
    // CLIPS ALBUM <album> [page]: leaf through.
    let total = pages(all, w).count();
    if total == 0 {
        println!("{} {}", tr("Nema albuma", "No album"), w);
        usage();
        return;
    }
    let p = rest.trim().parse::<usize>().unwrap_or(1).clamp(1, total);
    let text = pages(all, w).nth(p - 1).unwrap_or("");
    let mut t = [0u8; 8192];
    let k = unescape(text, &mut t);
    println!("{} · {} {}/{}", w, tr("strana", "page"), p, total);
    println!("{}", core::str::from_utf8(&t[..k]).unwrap_or(""));
    if p < total {
        println!("{} {} {}", tr("Sledeća: ISECCI ALBUM", "Next: CLIPS ALBUM"), w, p + 1);
    }
}

/// The desk accessories (step 1067): the name, the SR name and the command
/// each one runs.
const ACCESSORIES: [(&str, &str, &str, &str, &str); 7] = [
    ("calculator", "kalkulator", "calc", "Kalkulator (i pločica na stolu)", "Calculator (and the tile on the desk)"),
    ("notes", "beleske", "note list", "Beleške (Win+D)", "Notes (Win+D)"),
    ("clock", "sat", "clock", "Sat (brojčanik ili kartice)", "Clock (dial or flip cards)"),
    ("calendar", "kalendar", "cal", "Kalendar meseca", "The month's calendar"),
    ("clips", "isecci", "clips", "Isečci (istorija ostave)", "Clips (the clipboard's history)"),
    ("albums", "albumi", "clips album", "Albumi isečaka", "Scrap albums"),
    ("prefs", "podesavanja", "prefs", "Podešavanja", "Prefs"),
];

static mut ACC_LINE: [u8; 240] = [0; 240];

/// ACCESSORY [<name> [...]] (step 1067). Returns the command to run when
/// one was named.
pub fn accessory(arg: &str) -> Option<&'static str> {
    let (w, rest) = first(arg);
    if w.is_empty() {
        println!(
            "{}",
            tr("Pomoćni programi (isti iz svakog programa):", "Desk accessories (the same from every program):")
        );
        for (en, sr, cmd, sr_t, en_t) in ACCESSORIES {
            println!(
                "  {:<12} {:<38} {}",
                if crate::dos_lang() >= 2 { sr } else { en },
                tr(sr_t, en_t).as_str(),
                upper(cmd).as_str()
            );
        }
        println!(
            "{}",
            tr(
                "POMOCNI <ime> otvara jedan. Na stolu: Neo meni › Alati › Pomoćni programi.",
                "ACCESSORY <name> opens one. On the desk: Neo menu › Tools › Desk accessories."
            )
        );
        return None;
    }
    let Some(a) = ACCESSORIES.iter().find(|a| word_is(w, &[a.0, a.1])) else {
        println!("{} {}", tr("Nema pomoćnog programa", "No desk accessory called"), w);
        return None;
    };
    // Safe: one line, built and run right away by the one shell.
    let line = unsafe { &mut *core::ptr::addr_of_mut!(ACC_LINE) };
    let mut n = 0;
    for part in [a.2, if rest.is_empty() { "" } else { " " }, rest] {
        let b = part.as_bytes();
        let m = b.len().min(line.len() - n);
        line[n..n + m].copy_from_slice(&b[..m]);
        n += m;
    }
    core::str::from_utf8(&line[..n]).ok()
}

fn upper(s: &str) -> Txt {
    let mut t = Txt::new();
    let mut b = [0u8; 4];
    for c in s.chars() {
        t.push(c.to_ascii_uppercase().encode_utf8(&mut b));
    }
    t
}

/// The user level (step 1070): 0 beginner, 1 intermediate, 2 advanced.
pub fn user_level_now() -> usize {
    match crate::var_text("userlevel").map(str::trim) {
        Some(t) if word_is(t, &["beginner", "pocetnik"]) => 0,
        Some(t) if word_is(t, &["advanced", "napredni"]) => 2,
        _ => 1,
    }
}

const LEVELS: [(&str, &str, &str, &str); 3] = [
    ("beginner", "pocetnik", "Početnik", "Beginner"),
    ("intermediate", "srednji", "Srednji", "Intermediate"),
    ("advanced", "napredni", "Napredni", "Advanced"),
];

/// LEVEL USER [BEGINNER|INTERMEDIATE|ADVANCED] (step 1070).
pub fn user_level(arg: &str) -> Option<&'static str> {
    let w = arg.trim();
    if !w.is_empty() {
        let w2 = if word_is(w, &["početnik"]) { "pocetnik" } else { w };
        let Some(i) = LEVELS.iter().position(|l| word_is(w2, &[l.0, l.1])) else {
            println!("{}", tr("NIVO KORISNIK POCETNIK|SREDNJI|NAPREDNI", "LEVEL USER BEGINNER|INTERMEDIATE|ADVANCED"));
            return None;
        };
        let mut line = Txt::new();
        line.push("save userlevel ");
        line.push(LEVELS[i].0);
        crate::setenv(line.as_str());
        match i {
            0 => {
                crate::setenv("save expert off");
                crate::setenv("save filmlevel guided");
            }
            2 => {
                crate::setenv("save expert on");
                crate::setenv("save filmlevel full");
            }
            _ => {
                crate::setenv("save expert off");
                crate::setenv("save filmlevel quick");
            }
        }
    }
    let i = user_level_now();
    println!("{} {}", tr("Tvoj nivo:", "Your level:"), tr(LEVELS[i].2, LEVELS[i].3).as_str());
    let (sr, en) = match i {
        0 => (
            "Kratka pomoć, bez stručnih redova, NeoFilm vodi korak po korak.",
            "Short help, no expert rows, NeoFilm guides you step by step.",
        ),
        2 => (
            "Stručni redovi u PREFS i menijima, NeoFilm sa svim trakama.",
            "Expert rows in PREFS and the menus, NeoFilm with every track.",
        ),
        _ => (
            "Obično: sve osnovno, stručno jedan klik dublje.",
            "Usual: everything basic, expert things one click deeper.",
        ),
    };
    println!("{}", tr(sr, en));
    if w.is_empty() {
        println!(
            "{}",
            tr(
                "NIVO KORISNIK POCETNIK|SREDNJI|NAPREDNI. Ispod haube: ENVARC userlevel, expert i filmlevel.",
                "LEVEL USER BEGINNER|INTERMEDIATE|ADVANCED. Under the hood: ENVARC userlevel, expert and filmlevel."
            )
        );
    }
    // A beginner sees the twelve commands to start with right away.
    (!w.is_empty() && i == 0).then_some("help short")
}

// ------------------------------------------------------------ MERGE (1068)

/// The table for MERGE: the header and the rows, read once.
fn table<'a>(text: &'a str) -> (&'a str, impl Iterator<Item = &'a str> + 'a) {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let head = lines.next().unwrap_or("");
    (head, lines)
}

/// The column named one of `names` (any case), if the table has it.
fn column(head: &[&str], names: &[&str]) -> Option<usize> {
    head.iter().position(|h| word_is(h.trim(), names))
}

/// The template with every {Column} filled from one row.
fn fill(template: &str, head: &[&str], row: &[&str], out: &mut [u8]) -> usize {
    let mut n = 0;
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        put(out, &mut n, &rest.as_bytes()[..i]);
        let after = &rest[i + 1..];
        match after.find('}') {
            Some(j) if j <= 40 => {
                let name = &after[..j];
                match column(head, &[name.trim()]) {
                    Some(c) => put(out, &mut n, row.get(c).copied().unwrap_or("").trim().as_bytes()),
                    None => {
                        put(out, &mut n, b"{");
                        put(out, &mut n, name.as_bytes());
                        put(out, &mut n, b"}");
                    }
                }
                rest = &after[j + 1..];
            }
            _ => {
                put(out, &mut n, b"{");
                rest = after;
            }
        }
    }
    put(out, &mut n, rest.as_bytes());
    n
}

static mut TEMPLATE_BUF: [u8; 16 * 1024] = [0; 16 * 1024];

/// MERGE <template> WITH <table.csv> [PRETEND] and MERGE LABELS
/// <table.csv> [TO <file>] (step 1068, GEOS G3, the text part).
pub fn merge(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    if w.is_empty() {
        println!(
            "{}",
            tr(
                "MERGE <šablon> WITH <tabela.csv> [PRETEND] piše jedno pismo po redu tabele ({Kolona} se menja); MERGE LABELS <tabela.csv> [TO <fajl>] nalepnice po redu Pošte Srbije.",
                "MERGE <template> WITH <table.csv> [PRETEND] writes one letter per row of the table ({Column} is replaced); MERGE LABELS <table.csv> [TO <file>] labels in the Post of Serbia's order."
            )
        );
        return;
    }
    let labels = word_is(w, &["labels", "nalepnice"]);
    let (tpl_name, table_name, target, pretend) = if labels {
        let (t, r) = first(rest);
        let (kw, to) = first(r);
        let to = if word_is(kw, &["to", "u"]) && !to.is_empty() { to } else { "RAM:labels.txt" };
        ("", t, to, false)
    } else {
        let (kw, r) = first(rest);
        if !word_is(kw, &["with", "sa"]) {
            println!("{}", tr("MERGE <šablon> WITH <tabela.csv>", "MERGE <template> WITH <table.csv>"));
            return;
        }
        let (t, r) = first(r);
        (w, t, "", word_is(r, &["pretend", "proba"]))
    };
    // The table goes into the album buffer, the template into its own.
    let tbuf = unsafe { &mut *core::ptr::addr_of_mut!(ALBUM_BUF) };
    let Some(k) = shell.read_all(table_name, &mut tbuf[..]) else {
        println!("{} {}", tr("Nema tabele", "No table"), table_name);
        return;
    };
    let text = core::str::from_utf8(&tbuf[..k]).unwrap_or("");
    let (head_line, rows) = table(text);
    let mut head = [""; 16];
    let cols = crate::bridges::fields(head_line, &mut head);
    if cols == 0 {
        println!("{}", tr("Tabela nema zaglavlje.", "The table has no header row."));
        return;
    }
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT_BUF) };
    if labels {
        // Post of Serbia's order: the name, the street and number, the
        // postcode with the place, then the country when there is one.
        let pick = |names: &[&str]| column(&head[..cols], names);
        let name = pick(&["name", "ime", "ime i prezime", "naziv"]);
        let surname = pick(&["surname", "prezime"]);
        let street = pick(&["street", "address", "ulica", "adresa"]);
        let post = pick(&["postcode", "zip", "postanski broj", "poštanski broj", "pb"]);
        let place = pick(&["city", "place", "town", "mesto", "grad"]);
        let country = pick(&["country", "drzava", "država"]);
        let mut n = 0;
        let mut count = 0;
        for r in rows {
            let mut f = [""; 16];
            let c = crate::bridges::fields(r, &mut f);
            let cell = |i: Option<usize>| i.filter(|&i| i < c).map_or("", |i| f[i].trim());
            let lines =
                [(cell(name), cell(surname)), (cell(street), ""), (cell(post), cell(place)), (cell(country), "")];
            for (a, b) in lines {
                if a.is_empty() && b.is_empty() {
                    continue;
                }
                put(out, &mut n, a.as_bytes());
                if !a.is_empty() && !b.is_empty() {
                    put(out, &mut n, b" ");
                }
                put(out, &mut n, b.as_bytes());
                put(out, &mut n, b"\n");
            }
            put(out, &mut n, b"\n");
            count += 1;
        }
        if shell.put(target, &out[..n]) {
            println!("{} {} {}", count, tr("nalepnica u", "labels in"), target);
        }
        return;
    }
    let tb = unsafe { &mut *core::ptr::addr_of_mut!(TEMPLATE_BUF) };
    let Some(tk) = shell.read_all(tpl_name, &mut tb[..]) else {
        println!("{} {}", tr("Nema šablona", "No template"), tpl_name);
        return;
    };
    let template = core::str::from_utf8(&tb[..tk]).unwrap_or("");
    let (base, ext) = match tpl_name.rfind('.') {
        Some(i) if !tpl_name[i..].contains('/') => (&tpl_name[..i], &tpl_name[i..]),
        _ => (tpl_name, ""),
    };
    let mut count = 0;
    for r in rows {
        let mut f = [""; 16];
        let c = crate::bridges::fields(r, &mut f);
        count += 1;
        let n = fill(template, &head[..cols], &f[..c], &mut out[..]);
        let mut file = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut file, format_args!("{}-{}{}", base, count, ext));
        if pretend {
            if count == 1 {
                println!(
                    "{} {}:",
                    tr("Prvo pismo, bez pisanja, bi bilo", "The first letter, nothing written, would be"),
                    file.as_str()
                );
                println!("{}", core::str::from_utf8(&out[..n]).unwrap_or(""));
            }
        } else if !shell.put_quiet(file.as_str(), &out[..n]) {
            println!("{} {}", tr("Nije snimljeno:", "Not saved:"), file.as_str());
            return;
        }
    }
    if pretend {
        println!(
            "{} {}",
            count,
            tr(
                "pisama bi bilo napisano (PRETEND: ništa nije snimljeno).",
                "letters would be written (PRETEND: nothing saved)."
            )
        );
    } else {
        println!(
            "{} {} {}-1{} … {}-{}{}",
            count,
            tr("pisama napisano:", "letters written:"),
            base,
            ext,
            base,
            count,
            ext
        );
    }
}
