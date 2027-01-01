//! Round 14: every day made easier (24 December 2026).
//!
//! Each command has the easy layer on top and the power one under it
//! (the owner's rule *easy on top, power underneath*).
//!
//! - `EASIER 1..5` (SR `LAKSE`, step 1224, first part): one slider for text
//!   size and contrast. Power: `ACCESS TEXT`, `SCALE`, `CONTRAST` one by one.
//!   Inspired by: the Windows 11 *Text size* slider (2021), macOS *Larger
//!   Text* (2018).
//! - `QUIET ON|OFF` (SR `TISINA`, step 1225, first part): sounds, motion and
//!   notifications quiet in one switch, everything put back after. Power:
//!   `SOUNDSET`, `ACCESS MOTION`, `FOCUS` alone. Inspired by: the
//!   Do Not Disturb switch (iOS 6, 2012), Amiga's *Quiet* startup (1985).
//! - `LOOK TRY <look>`, `LOOK KEEP`, `LOOK BACK` (SR `PROBAJ`, `ZADRZI`,
//!   `VRATI`, step 1229, first part): a look shown before it is kept; a
//!   restart without KEEP brings the old one back. Inspired by: the
//!   *Apply* and *Cancel* pair of the Windows 95 Display panel (1995).
//! - `CONTINUE [n]` (SR `NASTAVI`, step 1233, first part): the last files
//!   you worked on, from TYPE, SHEET, TABLE, TALAS OPEN, VIDEO INFO, GPX,
//!   BASIC and OPEN; `CONTINUE 2` opens the second again.
//!   Inspired by: the Recent Items menu (Mac OS 7.5, 1994), Jump Lists
//!   (Windows 7, 2009).
//! - `SENDTO <file> [SHELF|USB|DH0|LETTER|MAIL <address>|PHONE|PRINTER]` (SR
//!   `POSALJIU`, step 1234, first part): one *Send to…* for a file.
//!   Inspired by: Send To (Windows 95, 1995), the Share sheet (iOS 8, 2014).
//! - `ACTIONS <pattern> [n]` (SR `RADNJE`, step 1235, first part): quick
//!   actions for the chosen files, by their type. Inspired by: Quick
//!   Actions (macOS Mojave Finder, 2018), Amiga Opus button banks (1990).
//! - `PHOTOS IMPORT [<folder>]` (SR `SLIKE UVEZI`, step 1240, first part):
//!   new photos from a phone, camera or card (USB0:DCIM/) into
//!   `DH0:Photos/<year-month>/`, the ones already there skipped.
//!   Inspired by: Image Capture (Mac OS X 10.1, 2001), Shotwell (2009).
//! - `SUBTITLES <video>` (SR `TITLOVI`, step 1241, first part): subtitles in
//!   the same folder found by name, with their language and a first look.
//!   Inspired by: VLC (2001), MPC-HC (2006).
//! - `ATTR <file> key=value`, `QUERY key=value` (SR `OSOBINE`, `UPIT`,
//!   step 1059, first part): files carry attributes, a query finds them.
//!   Inspired by: BeOS BFS attributes and queries (1997).
//! - `OPEN <file>` and `OPENWITH <.ext> <command>` (SR `OTVORI`,
//!   `OTVORISA`, step 1061, first part): each file type names its program;
//!   your own choice wins. Inspired by: AmigaOS DefIcons (1993), the BeOS
//!   preferred application (1997).
//!
//! History kept across restarts and Ctrl+R (step 1243) live in main.rs;
//! the Meter's click (1242) in the display; DRIVERS MAP (1266) in
//! install.rs; SPEED HISTORY (1205) in usable.rs; CLIPS PLAIN (1237) in
//! clip.rs.

use crate::looks::{keep, now_text};
use crate::{tr, Shell, Txt, VOLUMES};
use neo_rt::println;

fn first(arg: &str) -> (&str, &str) {
    let a = arg.trim();
    a.split_once(' ').map(|(x, y)| (x, y.trim())).unwrap_or((a, ""))
}

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

fn ext_of(file: &str) -> &str {
    let name = file.rsplit(['/', ':']).next().unwrap_or(file);
    match name.rsplit_once('.') {
        Some((_, e)) => e,
        None => "",
    }
}

fn line_of(parts: &[&str]) -> Txt {
    let mut t = Txt::new();
    for p in parts {
        t.push(p);
    }
    t
}

static mut BIG: [u8; 16384] = [0; 16384];

fn big() -> &'static mut [u8; 16384] {
    // Safe: only the one thread of Neo DOS uses it, one command at a time.
    unsafe { &mut *core::ptr::addr_of_mut!(BIG) }
}

// -------------------------------------------------------------- EASIER

/// Five steps: (text size, scale, high contrast, the large profile).
const EASIER: [(u64, u64, bool, bool); 5] = [
    (1, 100, false, false),
    (2, 100, false, false),
    (2, 125, false, false),
    (3, 150, true, false),
    (3, 200, true, true),
];

pub fn easier(arg: &str) {
    let mut a = arg.trim();
    // Step 1500: one switch in the Quick panel, 4 of 5 and back.
    if a.eq_ignore_ascii_case("toggle") {
        a = if matches!(now_text(b"easier"), "" | "1") { "4" } else { "1" };
    }
    let Some(k) = a.parse::<usize>().ok().filter(|k| (1..=5).contains(k)) else {
        let now = now_text(b"easier");
        println!(
            "{} {}",
            tr("Lakše za čitanje, sada:", "Easier to read, now:"),
            if now.is_empty() { "1" } else { now }
        );
        println!(
            "{}",
            tr(
                "EASIER 1..5: 1 obično, 5 najkrupnije i najjači kontrast. Ispod: ACCESS TEXT, SCALE, CONTRAST.",
                "EASIER 1..5: 1 normal, 5 the largest with the strongest contrast. Underneath: ACCESS TEXT, SCALE, CONTRAST."
            )
        );
        return;
    };
    let (text, scale, contrast, large) = EASIER[k - 1];
    let mut d = [0u8; 20];
    if !large {
        crate::access::access("large off");
    }
    crate::access::access(line_of(&["text ", crate::bridges::num(text, &mut d)]).as_str());
    let mut d = [0u8; 20];
    crate::access::access(line_of(&["scale ", crate::bridges::num(scale, &mut d)]).as_str());
    crate::access::access(if contrast { "contrast on" } else { "contrast off" });
    if large {
        crate::access::access("large on");
    }
    let mut d = [0u8; 20];
    keep("easier", crate::bridges::num(k as u64, &mut d));
    println!("{} {}/5", tr("Lakše za čitanje:", "Easier to read:"), k);
}

// --------------------------------------------------------------- QUIET

pub fn quiet(arg: &str) {
    let (w, _) = first(arg);
    let before = now_text(b"quietbefore");
    let before = if before == "none" { "" } else { before };
    if word_is(w, &["on", "uklj"]) {
        if before.is_empty() {
            // What was there, to put back: the Focus and the motion.
            let focus = now_text(b"focus");
            let effects = now_text(b"effects");
            let reduced = effects.split_whitespace().any(|w| w.eq_ignore_ascii_case("reduced"));
            let line = line_of(&[
                if focus.is_empty() { "off" } else { focus.split(' ').next().unwrap_or("off") },
                if reduced { " still" } else { " moving" },
            ]);
            keep("quietbefore", line.as_str());
        }
        crate::soundset::command("off");
        crate::access::access("motion off");
        crate::modes::focus("custom");
        println!(
            "{}",
            tr(
                "Tišina: bez zvukova, bez kretanja, obaveštenja čekaju. QUIET OFF vraća sve kako je bilo.",
                "Quiet: no sounds, no motion, notifications wait. QUIET OFF puts everything back."
            )
        );
        return;
    }
    if word_is(w, &["off", "isklj"]) {
        let (focus, motion) = before.split_once(' ').unwrap_or(("off", "moving"));
        crate::soundset::command("auto");
        if motion == "moving" {
            crate::access::access("motion on");
        }
        crate::modes::focus(if focus.is_empty() { "off" } else { focus });
        keep("quietbefore", "none");
        println!("{}", tr("Tišina isključena: sve je vraćeno.", "Quiet off: everything is back."));
        return;
    }
    println!(
        "{} {}",
        tr("Tišina:", "Quiet:"),
        if before.is_empty() { tr("isključena", "off") } else { tr("uključena", "on") }
    );
    println!(
        "{}",
        tr(
            "QUIET ON|OFF: zvuci, kretanje i obaveštenja jednim prekidačem. Ispod: SOUNDSET, ACCESS MOTION, FOCUS.",
            "QUIET ON|OFF: sounds, motion and notifications in one switch. Underneath: SOUNDSET, ACCESS MOTION, FOCUS."
        )
    );
}

// ------------------------------------------------------------ LOOK TRY

/// LOOK TRY|KEEP|BACK; `arg` starts with that word.
pub fn look_try(arg: &str) {
    let (w, rest) = first(arg);
    let before = now_text(b"looktry");
    if word_is(w, &["try", "probaj"]) {
        if rest.is_empty() {
            println!("LOOK TRY <{}>", tr("izgled", "look"));
            return;
        }
        if neo_look::LOOKS.iter().all(|l| !l.word.eq_ignore_ascii_case(rest)) {
            println!("{} \"{}\": LOOK LIST", tr("Nema izgleda", "No look"), rest);
            return;
        }
        if before.is_empty() {
            let now = now_text(b"look");
            let now = if now.is_empty() { "silver" } else { now };
            crate::set_var(line_of(&["looktry ", now]).as_str());
        }
        crate::setenv(line_of(&["look ", rest]).as_str());
        println!(
            "{}",
            tr(
                "Probaš izgled. LOOK KEEP ga zadržava, LOOK BACK vraća stari (i restart bez KEEP vraća stari).",
                "Trying the look. LOOK KEEP keeps it, LOOK BACK brings the old one (a restart without KEEP does too)."
            )
        );
        return;
    }
    if before.is_empty() {
        println!("{}", tr("Ne probaš nijedan izgled (LOOK TRY <izgled>).", "No look on trial (LOOK TRY <look>)."));
        return;
    }
    if word_is(w, &["keep", "zadrzi", "zadrži"]) {
        let now = now_text(b"look");
        crate::setenv(line_of(&["save look ", now]).as_str());
        println!("{} {}", tr("Zadržan izgled:", "Kept the look:"), now);
    } else {
        let mut old = [0u8; 32];
        let n = before.len().min(32);
        old[..n].copy_from_slice(&before.as_bytes()[..n]);
        let old = core::str::from_utf8(&old[..n]).unwrap_or("silver");
        crate::setenv(line_of(&["look ", old]).as_str());
        println!("{} {}", tr("Vraćen izgled:", "Back to the look:"), old);
    }
    crate::set_var("looktry");
}

// ------------------------------------------------------------ CONTINUE

pub(crate) const RECENT_FILE: &str = "DH0:system/recent.list";
/// The commands whose file is remembered.
const REMEMBERED: [&str; 14] = [
    "type", "sheet", "tablica", "table", "talas", "wave", "video", "gpx", "basic", "open", "otvori", "quill", "pero",
    "fonts",
];

/// Called before a command runs: keeps its file in the recent list.
pub fn touched(shell: &Shell, cmd: &str, arg: &str) {
    if !REMEMBERED.iter().any(|c| cmd.eq_ignore_ascii_case(c)) {
        return;
    }
    // The file is the first word that looks like one (TALAS OPEN x.wav).
    let Some(file) = arg.split_whitespace().find(|w| w.contains('.') && !w.starts_with('"')) else { return };
    if shell.open(file).map(neo_rt::close).is_none() {
        return;
    }
    let b = big();
    let n = shell.read_all(RECENT_FILE, b).unwrap_or(0);
    let mut out = [0u8; 2048];
    let mut len = 0;
    let mut push = |s: &[u8]| {
        let k = s.len().min(out.len() - len);
        out[len..len + k].copy_from_slice(&s[..k]);
        len += k;
    };
    // The newest first, the same file only once, ten at most.
    let mut line = Txt::new();
    line.push(cmd);
    line.push(" ");
    line.push(arg.trim());
    push(line.as_str().as_bytes());
    push(b"\n");
    let mut kept = 1;
    for l in core::str::from_utf8(&b[..n]).unwrap_or("").lines() {
        if kept >= 10 || l.is_empty() || l.split_whitespace().any(|w| w.eq_ignore_ascii_case(file)) {
            continue;
        }
        push(l.as_bytes());
        push(b"\n");
        kept += 1;
    }
    shell.put_quiet(RECENT_FILE, &out[..len]);
}

/// CONTINUE [n]: returns the command to run again, if one was picked.
pub fn continue_work(shell: &Shell, arg: &str) -> Option<Txt> {
    let b = big();
    let n = shell.read_all(RECENT_FILE, b).unwrap_or(0);
    let text = core::str::from_utf8(&b[..n]).unwrap_or("");
    if let Ok(k) = arg.trim().parse::<usize>() {
        return match text.lines().filter(|l| !l.is_empty()).nth(k.saturating_sub(1)) {
            Some(l) => Some(line_of(&[l])),
            None => {
                println!("{} {}", tr("Nema reda", "No line"), k);
                None
            }
        };
    }
    if text.trim().is_empty() {
        println!("{}", tr("Još nema skorašnjeg rada.", "No recent work yet."));
        return None;
    }
    println!("{}", tr("Nastavi gde si stao (CONTINUE <n>):", "Continue where you stopped (CONTINUE <n>):"));
    for (i, l) in text.lines().filter(|l| !l.is_empty()).enumerate() {
        println!("  {:>2}. {}", i + 1, l);
    }
    None
}

// -------------------------------------------------------------- SENDTO

/// SENDTO <file> <where>: returns the command that does it.
pub fn sendto(shell: &Shell, arg: &str) -> Option<Txt> {
    let (file, rest) = first(arg);
    let (place, more) = first(rest);
    if file.is_empty() || shell.open(file).map(neo_rt::close).is_none() {
        println!(
            "SENDTO <{}> SHELF|USB|DH0|LETTER|MAIL <{}>|PHONE|PRINTER",
            tr("fajl", "file"),
            tr("adresa", "address")
        );
        return None;
    }
    let base = file.rsplit(['/', ':']).next().unwrap_or(file);
    let line = if word_is(place, &["shelf", "polica"]) {
        line_of(&["shelf add ", file])
    } else if word_is(place, &["usb", "usb0", "usb0:"]) {
        line_of(&["copy ", file, " USB0:", base])
    } else if word_is(place, &["dh0", "dh0:", "disk"]) {
        line_of(&["copy ", file, " DH0:", base])
    } else if word_is(place, &["letter", "pismo"]) {
        line_of(&["quill letter ", file])
    } else if word_is(place, &["mail", "posta", "pošta"]) && !more.is_empty() {
        line_of(&["quill mail ", file, " to ", more])
    } else if word_is(place, &["phone", "bluetooth", "telefon"]) {
        // Step 628: over Bluetooth, to the paired telephone.
        line_of(&["bluetooth send ", file])
    } else if word_is(place, &["printer", "stampac", "štampač"]) {
        line_of(&["print ", file])
    } else {
        println!("{} {}:", tr("Pošalji", "Send"), file);
        println!("  SHELF    {}", tr("na Policu", "to the Shelf"));
        println!("  USB      {}", tr("na stik USB0:", "to the stick USB0:"));
        println!("  DH0      {}", tr("na disk DH0:", "to the disk DH0:"));
        if word_is(ext_of(file), &["md", "txt"]) {
            println!("  LETTER   {}", tr("kao službeni dopis", "as an official letter"));
        }
        println!("  MAIL <{}>  {}", tr("adresa", "address"), tr(".eml za poštu", "an .eml for mail"));
        println!("  PHONE    {}", tr("na telefon, preko Bluetooth-a", "to the telephone, over Bluetooth"));
        println!("  PRINTER  {}", tr("na štampač", "to the printer"));
        return None;
    };
    Some(line)
}

// ------------------------------------------------------------- ACTIONS

fn kind(file: &str) -> usize {
    let e = ext_of(file);
    if word_is(e, &["jpg", "jpeg", "png", "bmp", "gif", "iff"]) {
        0
    } else if word_is(e, &["txt", "md"]) {
        1
    } else if word_is(e, &["csv", "tsv", "xlsx"]) {
        2
    } else if word_is(e, &["wav", "mod", "mp3", "ogg", "oga", "opus", "flac"]) {
        3
    } else {
        4
    }
}

/// The actions per kind: (SR, EN, command with % for the file or the
/// pattern, once for all files or once for each).
const ACTIONS: [&[(&str, &str, &str, bool)]; 5] = [
    &[
        ("Jedan ZIP za poštu", "One ZIP for mail", "pack RAM:pictures.zip %", true),
        ("Na Policu", "To the Shelf", "shelf add %", false),
    ],
    &[
        ("U ćirilicu", "To Cyrillic", "convert % to cyr", false),
        ("U latinicu", "To Latin", "convert % to lat", false),
        ("Provera pravopisa", "Spelling check", "spell %", false),
    ],
    &[("Kao tabela", "As a table", "table %", false), ("U TSV", "To TSV", "convert % to tsv", false)],
    &[("Podaci o zvuku", "About the sound", "talas open %", false)],
    &[
        ("Jedan ZIP", "One ZIP", "pack RAM:files.zip %", true),
        ("Na Policu", "To the Shelf", "shelf add %", false),
        ("SHA-256", "SHA-256", "hash %", false),
    ],
];

/// ACTIONS <pattern> [n]: lists the actions, or queues action n.
pub fn actions(shell: &Shell, arg: &str) -> usize {
    let (pattern, rest) = first(arg);
    if pattern.is_empty() {
        println!("ACTIONS <{}> [n]", tr("obrazac", "pattern"));
        return 0;
    }
    let (folder, pat) = match pattern.rfind(['/', ':']) {
        Some(i) => (&pattern[..=i], &pattern[i + 1..]),
        None => ("", pattern),
    };
    let mut files = [[0u8; 100]; 16];
    let mut lens = [0usize; 16];
    let mut count = 0;
    let mut kinds = [0usize; 5];
    crate::bridges::each_file(shell, if folder.is_empty() { "" } else { folder }, &mut |name| {
        if crate::wild_match(pat.as_bytes(), name.as_bytes()) && count < 16 {
            let mut full = Txt::new();
            full.push(folder);
            full.push(name);
            let k = full.as_str().len().min(100);
            files[count][..k].copy_from_slice(&full.as_str().as_bytes()[..k]);
            lens[count] = k;
            kinds[kind(name)] += 1;
            count += 1;
        }
    });
    if count == 0 {
        println!("{} {}", tr("Nijedan fajl za", "No file for"), pattern);
        return 0;
    }
    // The kind most of the files are; mixed files get the general actions.
    let k = (0..5).max_by_key(|&k| kinds[k]).unwrap_or(4);
    let k = if kinds[k] == count { k } else { 4 };
    let list = ACTIONS[k];
    let Ok(pick) = rest.parse::<usize>() else {
        println!("{} {} ({}):", count, tr("fajlova", "files"), pattern);
        for (i, a) in list.iter().enumerate() {
            println!("  {}. {}", i + 1, tr(a.0, a.1));
        }
        println!("ACTIONS {} <n>", pattern);
        return 0;
    };
    let Some(a) = list.get(pick.wrapping_sub(1)) else {
        println!("{} {}", tr("Nema radnje", "No action"), pick);
        return 0;
    };
    let mut queued = 0;
    let (before, after) = a.2.split_once('%').unwrap_or((a.2, ""));
    if a.3 {
        crate::bridges::queue(line_of(&[before, pattern, after]).as_str());
        queued += 1;
    } else {
        for i in 0..count {
            let f = core::str::from_utf8(&files[i][..lens[i]]).unwrap_or("");
            crate::bridges::queue(line_of(&[before, f, after]).as_str());
            queued += 1;
        }
    }
    queued
}

// -------------------------------------------------------------- PHOTOS

fn is_photo(name: &str) -> bool {
    word_is(ext_of(name), &["jpg", "jpeg", "png", "heic", "dng", "mp4", "mov"])
}

pub fn photos(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    if !word_is(w, &["import", "uvezi"]) {
        println!(
            "{}",
            tr(
                "SLIKE UVEZI [<fascikla>]: nove slike sa telefona, foto-aparata ili kartice (USB0:DCIM/) u DH0:Photos/<godina-mesec>/.",
                "PHOTOS IMPORT [<folder>]: new photos from a phone, camera or card (USB0:DCIM/) into DH0:Photos/<year-month>/."
            )
        );
        return;
    }
    let from = if rest.is_empty() { "USB0:DCIM/" } else { rest };
    let Some((v, path)) = shell.resolve(from) else {
        println!("{} {}", from, tr("nije priključen", "is not plugged in"));
        return;
    };
    let dir = VOLUMES[v].1;
    let (mut name, mut index) = ([0u8; 160], 0);
    let (mut new, mut had, mut seen) = (0, 0, 0);
    while let Ok(n) = neo_rt::list(dir, index, &mut name) {
        index += 1;
        let Ok(full) = core::str::from_utf8(&name[..n.min(160)]) else { continue };
        let Some(rel) = full.strip_prefix(path) else { continue };
        if rel.is_empty() || !is_photo(rel) {
            continue;
        }
        seen += 1;
        let base = rel.rsplit('/').next().unwrap_or(rel);
        let t = neo_rt::file_time(dir, full).unwrap_or(0);
        let (y, mo, _, _, _, _) = crate::from_unix(if t > 0 { t } else { neo_rt::clock() });
        let mut to = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut to, format_args!("DH0:Photos/{:04}-{:02}/{}", y, mo, base));
        let mut src = Txt::new();
        src.push(VOLUMES[v].0);
        src.push(":");
        src.push(full);
        if shell.open(to.as_str()).map(neo_rt::close).is_some() {
            had += 1;
        } else if shell.copy_quiet(src.as_str(), to.as_str(), true) {
            new += 1;
            println!("  {}", to);
        }
        if index > 5000 {
            break;
        }
    }
    println!(
        "{}: {} {}, {} {}, {} {}.",
        tr("Uvoz slika", "Photo import"),
        new,
        tr("novih", "new"),
        had,
        tr("već uvezenih", "already imported"),
        seen,
        tr("ukupno", "in all")
    );
}

// ----------------------------------------------------------- SUBTITLES

const SUB_EXT: [&str; 4] = ["srt", "vtt", "ass", "sub"];

pub fn subtitles(shell: &Shell, arg: &str) {
    let file = arg.trim();
    if file.is_empty() {
        println!("SUBTITLES <{}>", tr("video", "video"));
        return;
    }
    if word_is(ext_of(file), &SUB_EXT) {
        let b = big();
        let Some(n) = shell.read_all(file, b) else {
            crate::no_file(file);
            return;
        };
        let text = core::str::from_utf8(&b[..n]).unwrap_or("");
        let cues = text.lines().filter(|l| l.contains("-->")).count();
        println!("{}: {} {}", file, cues, tr("titlova", "cues"));
        for l in text
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.contains("-->"))
            .filter(|l| l.parse::<u32>().is_err())
            .take(3)
        {
            println!("  {}", l.trim());
        }
        return;
    }
    let (folder, name) = match file.rfind(['/', ':']) {
        Some(i) => (&file[..=i], &file[i + 1..]),
        None => ("", file),
    };
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    let mut found = 0;
    crate::bridges::each_file(shell, folder, &mut |f| {
        let fstem = f.rsplit_once('.').map_or(f, |(s, _)| s);
        if word_is(ext_of(f), &SUB_EXT)
            && (fstem.eq_ignore_ascii_case(stem)
                || fstem.len() > stem.len() && fstem[..stem.len()].eq_ignore_ascii_case(stem))
        {
            let lang = fstem.get(stem.len()..).unwrap_or("").trim_start_matches(['.', '_', '-']);
            let shown = if lang.is_empty() {
                tr("bez oznake jezika", "no language mark")
            } else if word_is(lang, &["sr", "srp", "scc"]) {
                tr("srpski", "Serbian")
            } else if word_is(lang, &["hr", "bs"]) {
                tr("hrvatski ili bosanski", "Croatian or Bosnian")
            } else if word_is(lang, &["en", "eng"]) {
                tr("engleski", "English")
            } else {
                line_of(&[lang])
            };
            println!("  {}{}  ({})", folder, f, shown);
            found += 1;
        }
    });
    if found == 0 {
        println!(
            "{}",
            tr(
                "Nema titlova pored videa (isto ime, .srt, .vtt, .ass ili .sub).",
                "No subtitles beside the video (the same name, .srt, .vtt, .ass or .sub)."
            )
        );
    } else {
        println!(
            "{} {}",
            found,
            tr("titlova; SUBTITLES <fajl.srt> ih pokazuje.", "subtitles; SUBTITLES <file.srt> shows one.")
        );
    }
}

// ---------------------------------------------------------- ATTR, QUERY

const ATTR_FILE: &str = "DH0:system/attrs.list";

/// ATTR <file> [key=value ...] [DEL key]
pub fn attr(shell: &Shell, arg: &str) {
    let (file, rest) = first(arg);
    if file.is_empty() {
        println!(
            "ATTR <{}> [{}=<{}> ...] [DEL <{}>]",
            tr("fajl", "file"),
            tr("ključ", "key"),
            tr("vrednost", "value"),
            tr("ključ", "key")
        );
        return;
    }
    let b = big();
    let n = shell.read_all(ATTR_FILE, b).unwrap_or(0);
    let text = core::str::from_utf8(&b[..n]).unwrap_or("");
    let mine = text.lines().find(|l| l.split('\t').next().is_some_and(|f| f.eq_ignore_ascii_case(file))).unwrap_or("");
    if rest.is_empty() {
        let mut any = false;
        for kv in mine.split('\t').skip(1) {
            println!("  {}", kv);
            any = true;
        }
        if !any {
            println!("{} {}", file, tr("nema osobina", "has no attributes"));
        }
        return;
    }
    // The new line for this file: old pairs, changed, deleted, added.
    let mut line = Txt::new();
    line.push(file);
    let (del, sets) = match rest.split_once(' ') {
        Some((d, k)) if word_is(d, &["del", "obrisi"]) => (Some(k.trim()), ""),
        _ => (None, rest),
    };
    for kv in mine.split('\t').skip(1) {
        let key = kv.split('=').next().unwrap_or("");
        let replaced =
            sets.split_whitespace().any(|s| s.split('=').next().is_some_and(|k| k.eq_ignore_ascii_case(key)));
        if del.is_some_and(|d| d.eq_ignore_ascii_case(key)) || replaced {
            continue;
        }
        line.push("\t");
        line.push(kv);
    }
    for s in sets.split_whitespace().filter(|s| s.contains('=')) {
        line.push("\t");
        line.push(s);
    }
    let mut out = [0u8; 8192];
    let mut len = 0;
    let mut push = |s: &[u8]| {
        let k = s.len().min(out.len() - len);
        out[len..len + k].copy_from_slice(&s[..k]);
        len += k;
    };
    for l in
        text.lines().filter(|l| !l.is_empty() && !l.split('\t').next().is_some_and(|f| f.eq_ignore_ascii_case(file)))
    {
        push(l.as_bytes());
        push(b"\n");
    }
    if line.as_str().contains('\t') {
        push(line.as_str().as_bytes());
        push(b"\n");
    }
    if shell.put(ATTR_FILE, &out[..len]) {
        println!("{} {}", tr("Osobine sačuvane za", "Attributes kept for"), file);
    }
}

/// QUERY key=value | key: the files with that attribute.
pub fn query(shell: &Shell, arg: &str) {
    let q = arg.trim();
    if q.is_empty() {
        println!("QUERY <{}>=<{}> | <{}>", tr("ključ", "key"), tr("vrednost", "value"), tr("ključ", "key"));
        return;
    }
    let (key, value) = q.split_once('=').map_or((q, None), |(k, v)| (k, Some(v)));
    let b = big();
    let n = shell.read_all(ATTR_FILE, b).unwrap_or(0);
    let mut hits = 0;
    for l in core::str::from_utf8(&b[..n]).unwrap_or("").lines() {
        let mut parts = l.split('\t');
        let file = parts.next().unwrap_or("");
        for kv in parts {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            let fits = k.eq_ignore_ascii_case(key)
                && value.is_none_or(|want| {
                    let (h, n) = (v.as_bytes(), want.as_bytes());
                    h.len() >= n.len() && h.windows(n.len().max(1)).any(|w| w.eq_ignore_ascii_case(n))
                });
            if fits {
                println!("  {:<32} {}", file, kv);
                hits += 1;
                break;
            }
        }
    }
    println!("{} {}", hits, tr("fajlova", "files"));
}

// ---------------------------------------------------- OPEN, OPENWITH

/// Each type's program: extension, the command (the file goes after).
const OPEN_WITH: [(&str, &str); 35] = [
    ("txt", "type"),
    ("md", "type"),
    // Step 766: Word and LibreOffice documents open in Quill's window.
    ("docx", "quill open"),
    ("odt", "quill open"),
    // Steps 1667 and 1668: formats that are add-ons, old documents.
    ("doc", "quill open"),
    ("rtf", "quill open"),
    ("ws", "quill open"),
    ("ws3", "quill open"),
    ("ws4", "quill open"),
    ("wst", "quill open"),
    ("ftxt", "quill open"),
    ("fw", "quill open"),
    ("csv", "table"),
    ("tsv", "table"),
    ("xlsx", "sheet"),
    ("wav", "talas open"),
    // Step 1531: music plays in the Hi Fi Sound Box.
    ("mp3", "soundbox"),
    ("flac", "soundbox"),
    ("ogg", "soundbox"),
    ("oga", "soundbox"),
    ("opus", "soundbox"),
    ("mp4", "video info"),
    ("mkv", "video info"),
    ("mov", "video info"),
    ("webm", "video info"),
    ("gpx", "gpx"),
    ("zip", "zip list"),
    ("bas", "basic"),
    ("ttf", "fonts view"),
    ("otf", "fonts"),
    ("mod", "tracker"),
    ("srt", "subtitles"),
    ("eml", "type"),
    ("rom", "modcheck"),
    ("timetrip", "restore"),
];

fn own_choice(ext: &str) -> Option<&'static str> {
    // ENVARC:openwith holds "ext=command;ext=command".
    now_text(b"openwith").split(';').find_map(|p| {
        let (e, c) = p.split_once('=')?;
        e.eq_ignore_ascii_case(ext).then_some(c)
    })
}

/// OPEN <file>: the command that opens it, by its type.
pub fn open_file(shell: &Shell, file: &str) -> Option<Txt> {
    let file = file.trim();
    if file.is_empty() {
        return None;
    }
    if shell.open(file).map(neo_rt::close).is_none() {
        println!("{} {}", tr("Nema fajla", "There is no file"), file);
        return None;
    }
    let ext = ext_of(file);
    let cmd = own_choice(ext).or_else(|| OPEN_WITH.iter().find(|o| o.0.eq_ignore_ascii_case(ext)).map(|o| o.1));
    // A format of your own, or one told by what stands in the file.
    let cmd = match cmd {
        None | Some("type") if crate::office::known(shell, file).is_some() => Some("quill open"),
        c => c,
    };
    match cmd {
        // Quill takes a name with spaces in quotes.
        Some(c) if c.starts_with("quill") && file.contains(' ') => Some(line_of(&[c, " \"", file, "\""])),
        Some(c) => Some(line_of(&[c, " ", file])),
        None => {
            println!(
                "{} .{}; DATATYPE {} {}",
                tr("Nema programa za", "No program for"),
                ext,
                file,
                tr(
                    "kaže šta je, OPENWITH .ext <naredba> bira program.",
                    "says what it is, OPENWITH .ext <command> picks one."
                )
            );
            None
        }
    }
}

/// OPENWITH [LIST] | <.ext> <command> | <.ext> DEFAULT
pub fn openwith(arg: &str) {
    let (e, rest) = first(arg);
    let ext = e.trim_start_matches('.');
    if ext.is_empty() || word_is(e, &["list", "lista"]) {
        println!(
            "{}",
            tr("Koji program otvara koji fajl (OPEN <fajl>):", "Which program opens which file (OPEN <file>):")
        );
        for (x, c) in OPEN_WITH.iter() {
            match own_choice(x) {
                Some(mine) => println!("  .{:<9} {}  ({} {})", x, mine, tr("umesto", "instead of"), c),
                None => println!("  .{:<9} {}", x, c),
            }
        }
        for p in now_text(b"openwith").split(';').filter(|p| !p.is_empty()) {
            if let Some((x, c)) = p.split_once('=') {
                if !OPEN_WITH.iter().any(|o| o.0.eq_ignore_ascii_case(x)) {
                    println!("  .{:<9} {}  ({})", x, c, tr("tvoj izbor", "your choice"));
                }
            }
        }
        println!("OPENWITH .<ext> <{}> | .<ext> DEFAULT", tr("naredba", "command"));
        return;
    }
    if rest.is_empty() {
        println!("OPENWITH .{} <{}>", ext, tr("naredba", "command"));
        return;
    }
    let mut kept = Txt::new();
    for p in now_text(b"openwith").split(';').filter(|p| !p.is_empty()) {
        if p.split('=').next().is_some_and(|x| x.eq_ignore_ascii_case(ext)) {
            continue;
        }
        kept.push(p);
        kept.push(";");
    }
    if !word_is(rest, &["default", "obicno"]) {
        kept.push(ext);
        kept.push("=");
        let mut c = [0u8; 4];
        for ch in rest.chars() {
            kept.push(ch.to_ascii_lowercase().encode_utf8(&mut c));
        }
        kept.push(";");
    }
    keep("openwith", if kept.as_str().is_empty() { "none" } else { kept.as_str() });
}
