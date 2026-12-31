//! Round 15: safe to try, easy to fix (24 December 2026).
//!
//! Easy on top, power underneath, as in round 14.
//!
//! - `ANYWHERE PACK|INFO|RUN`, `LOOK INSIDE` (SR `SVUDA`, `POGLEDAJ
//!   UNUTRA`, step 976, first part): a `.neoapp` package is a ZIP with a
//!   `manifest.txt` and the source always inside. Inspired by: RISC OS
//!   application folders `!Run` (1988), Tao VP (1998), HyperCard stacks
//!   (Apple, 1987).
//! - `EXPERT ON|OFF` (SR `STRUCNO`, steps 1230 and 1217, first parts): one
//!   switch; with it off HELP SHORT is the start, PREFS shows the simple
//!   rows; with it on PREFS also shows the advanced ones. Inspired by: the
//!   *Show advanced settings* switches of GNOME Tweaks (2011) and Firefox
//!   `about:config` (2004).
//! - `FIXIT` (SR `POPRAVI`, step 1212, first part): one command checks the
//!   system and the disk, looks at the last stop and the restore point,
//!   and says in one line what it found. Inspired by: Windows Startup
//!   Repair (Vista, 2007), Apple First Aid (Mac OS, 1987).
//! - `MEMGUARD [ON|OFF|<percent>]` (SR `CUVARMEMORIJE`, step 1302, first
//!   part): a calm card when free memory runs low, never a killed program.
//!   Inspired by: Android's onTrimMemory (2011), Amiga low-memory handlers
//!   (AddMemHandler, AmigaOS 3.0, 1992).
//! - `HITS [CLEAR]` (SR `POGOCI`, step 1177, first part): every program
//!   Fortress stopped goes to `RAM:hits.log` and counts once; TESTER REPORT
//!   names the count (1178). `LAWBREAKER` (SR `PREKRSILAC`, 1175) runs the
//!   known bad program and checks that it was caught. Inspired by: Enforcer
//!   and LawBreaker (Michael Sinz, Amiga, 1992 to 2001).
//! - `PRIVACY ON|OFF` (SR `PRIVATNOST`, step 1314, first part): no camera,
//!   no screen pictures or recordings from Neo DOS while it is on.
//!   Inspired by: the hardware kill switches of the Librem 5 (2019), the
//!   iOS camera and microphone dots (2020).
//! - `LOOK PICK [1|2|3]` (SR `IZGLED BIRAJ`, step 1211, first part): three
//!   looks to pick from, Neo, Classic and Simple; Theme Central underneath.
//!   Inspired by: the Windows 95 Display Properties *Appearance* schemes.
//! - `BACKUP STATUS` (step 1214, first part): when the last backup was.
//! - `KEYS` alone (SR `TASTERI`, step 1244, first part): the keys of the
//!   desk and of Neo DOS in one table. Inspired by: KDE's Shortcuts
//!   overlay (2018), macOS CheatSheet (2013).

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

fn line_of(parts: &[&str]) -> Txt {
    let mut t = Txt::new();
    for p in parts {
        t.push(p);
    }
    t
}

static mut IN: [u8; 65536] = [0; 65536];
static mut OUT: [u8; 65536] = [0; 65536];

fn bufs() -> (&'static mut [u8; 65536], &'static mut [u8; 65536]) {
    // Safe: only the one thread of Neo DOS uses them, one command at a time.
    unsafe { (&mut *core::ptr::addr_of_mut!(IN), &mut *core::ptr::addr_of_mut!(OUT)) }
}

/// Step 1226, first part: one way to show waiting in Neo DOS, a bar of
/// twenty marks with the percent and what is being done.
pub fn progress(done: usize, total: usize, what: &str) {
    let total = total.max(1);
    let filled = (done * 20 / total).min(20);
    let mut bar = Txt::new();
    for i in 0..20 {
        bar.push(if i < filled { "#" } else { "-" });
    }
    println!("[{}] {:>3} %  {}", bar, done * 100 / total, what);
}

// ------------------------------------------------------------ ANYWHERE

const MANIFEST: &str = "manifest.txt";

fn manifest_value<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim())).unwrap_or("")
}

/// ANYWHERE PACK|INFO|RUN; returns a command to run (RUN).
pub fn anywhere(shell: &Shell, arg: &str) -> Option<Txt> {
    let (w, rest) = first(arg);
    if word_is(w, &["pack", "spakuj"]) {
        pack(shell, rest);
        return None;
    }
    if word_is(w, &["info", "inside", "unutra"]) {
        inside(shell, rest);
        return None;
    }
    if word_is(w, &["run", "pokreni"]) {
        return run(shell, rest);
    }
    println!(
        "{}",
        tr(
            "SVUDA PACK <fascikla/> <ime.neoapp> | INFO <ime.neoapp> | RUN <ime.neoapp>; POGLEDAJ UNUTRA <ime.neoapp>",
            "ANYWHERE PACK <folder/> <name.neoapp> | INFO <name.neoapp> | RUN <name.neoapp>; LOOK INSIDE <name.neoapp>"
        )
    );
    None
}

fn pack(shell: &Shell, rest: &str) {
    let (folder, file) = first(rest);
    if folder.is_empty() || !file.ends_with(".neoapp") {
        println!("ANYWHERE PACK <{}/> <{}.neoapp>", tr("fascikla", "folder"), tr("ime", "name"));
        return;
    }
    let folder_slash =
        if folder.ends_with('/') || folder.ends_with(':') { line_of(&[folder]) } else { line_of(&[folder, "/"]) };
    let mut names = [[0u8; 64]; 24];
    let mut lens = [0usize; 24];
    let mut count = 0;
    let mut main = Txt::new();
    crate::bridges::each_file(shell, folder_slash.as_str(), &mut |n| {
        if count < 24 && n.len() <= 64 && n != MANIFEST {
            names[count][..n.len()].copy_from_slice(n.as_bytes());
            lens[count] = n.len();
            if main.as_str().is_empty() && n.ends_with(".bas") {
                main.push(n);
            }
            count += 1;
        }
    });
    if count == 0 {
        println!("{} {}", tr("Prazna fascikla:", "An empty folder:"), folder_slash);
        return;
    }
    let (inbuf, out) = bufs();
    let mut z = neo_zip::Writer::new(&mut out[..]);
    let (y, mo, d, h, mi, s) = crate::from_unix(neo_rt::clock());
    let date = (((y.saturating_sub(1980)) << 9) | (mo << 5) | d) as u16;
    let time = ((h << 11) | (mi << 5) | (s / 2)) as u16;
    let base = file.rsplit([':', '/']).next().unwrap_or(file).trim_end_matches(".neoapp");
    let mut m = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut m,
        format_args!(
            "name={}\nmain={}\nversion=1\nmade={:04}-{:02}-{:02}\nsource=inside\n",
            base,
            main.as_str(),
            y,
            mo,
            d
        ),
    );
    if z.add(MANIFEST, m.as_str().as_bytes(), date, time).is_err() {
        println!("{}", tr("Paket je prevelik.", "The package is too big."));
        return;
    }
    for i in 0..count {
        let n = core::str::from_utf8(&names[i][..lens[i]]).unwrap_or("");
        let path = line_of(&[folder_slash.as_str(), n]);
        let got = shell.read_all(path.as_str(), &mut inbuf[..]).unwrap_or(0);
        if z.add_packed(n, &inbuf[..got], date, time).is_err() {
            println!("{} {}", tr("Ne staje u paket:", "Does not fit in the package:"), n);
            return;
        }
        progress(i + 1, count, n);
    }
    let Ok(len) = z.finish() else {
        println!("{}", tr("Paket je prevelik.", "The package is too big."));
        return;
    };
    if shell.put(file, &out[..len]) {
        println!(
            "{} {}: {} {}, {} {}",
            tr("Napravljen paket", "Made the package"),
            file,
            count,
            tr("fajlova", "files"),
            tr("glavni:", "main:"),
            if main.as_str().is_empty() { "-" } else { main.as_str() }
        );
    }
}

/// LOOK INSIDE (ANYWHERE INFO): the manifest and every file in it.
pub fn inside(shell: &Shell, file: &str) {
    let (inbuf, out) = bufs();
    let Some(n) = shell.read_all(file.trim(), &mut inbuf[..]) else {
        crate::no_file(file.trim());
        return;
    };
    let Ok(a) = neo_zip::Archive::open(&inbuf[..n]) else {
        println!("{}: {}", file.trim(), tr("nije Neo paket (ZIP)", "is not a Neo package (ZIP)"));
        return;
    };
    if let Some(e) = a.find(MANIFEST) {
        let k = a.unpack(&e, &mut out[..]).unwrap_or(0);
        let text = core::str::from_utf8(&out[..k]).unwrap_or("");
        println!(
            "{} {}  ({} {}, {} {})",
            tr("Paket", "Package"),
            manifest_value(text, "name"),
            tr("glavni", "main"),
            Some(manifest_value(text, "main")).filter(|m| !m.is_empty()).unwrap_or("-"),
            tr("napravljen", "made"),
            manifest_value(text, "made")
        );
    } else {
        println!("{}", tr("Nema manifest.txt: običan ZIP.", "No manifest.txt: a plain ZIP."));
    }
    for e in a.entries() {
        let name = core::str::from_utf8(e.name).unwrap_or("?");
        let source = name.ends_with(".bas") || name.ends_with(".txt") || name.ends_with(".md");
        println!(
            "  {:<28} {:>7} B  {}",
            name,
            e.size,
            if source { tr("izvorni kod, čita se", "source, readable") } else { Txt::new() }
        );
    }
}

fn run(shell: &Shell, file: &str) -> Option<Txt> {
    let (inbuf, out) = bufs();
    let Some(n) = shell.read_all(file.trim(), &mut inbuf[..]) else {
        crate::no_file(file.trim());
        return None;
    };
    let a = neo_zip::Archive::open(&inbuf[..n]).ok()?;
    let e = a.find(MANIFEST)?;
    let k = a.unpack(&e, &mut out[..]).ok()?;
    let mut main = Txt::new();
    main.push(manifest_value(core::str::from_utf8(&out[..k]).unwrap_or(""), "main"));
    if main.as_str().is_empty() {
        println!("{}", tr("Paket nema glavni program (main=).", "The package has no main program (main=)."));
        return None;
    }
    let e = a.find(main.as_str())?;
    let k = a.unpack(&e, &mut out[..]).ok()?;
    let to = line_of(&["RAM:", main.as_str()]);
    if !shell.put(to.as_str(), &out[..k]) {
        return None;
    }
    Some(line_of(&["basic ", to.as_str()]))
}

// -------------------------------------------------------------- EXPERT

pub fn expert_on() -> bool {
    now_text(b"expert").eq_ignore_ascii_case("on")
}

pub fn expert(arg: &str) {
    let (w, rest) = first(arg);
    if word_is(w, &["on", "off"]) && !rest.is_empty() {
        // Step 1223: per program, remembered; the profile switch stays.
        let on = w.eq_ignore_ascii_case("on");
        let key = line_of(&["expert", rest.split_whitespace().next().unwrap_or("")]);
        keep(key.as_str(), if on { "on" } else { "off" });
        println!(
            "{} {}: {}",
            tr("Stručno za", "Expert for"),
            rest,
            if on { tr("uključeno", "on") } else { tr("isključeno", "off") }
        );
        return;
    }
    if word_is(w, &["on", "off"]) {
        keep("expert", if w.eq_ignore_ascii_case("on") { "on" } else { "off" });
    }
    println!(
        "{} {}",
        tr("Stručno:", "Expert:"),
        if expert_on() { tr("uključeno", "on") } else { tr("isključeno", "off") }
    );
    println!(
        "{}",
        tr(
            "EXPERT ON|OFF: uključeno, PREFS pokazuje i napredne redove, HELP je pun spisak. Dečja soba ostaje jednostavna.",
            "EXPERT ON|OFF: on, PREFS shows the advanced rows too and HELP is the full list. The Kids' Room stays simple."
        )
    );
}

/// HELP SHORT: the twelve commands to start with.
pub fn help_short() {
    const SHORT: [(&str, &str, &str, &str); 12] = [
        ("DIR", "DIR", "šta je u fascikli", "what is in a folder"),
        ("TYPE <fajl>", "TYPE <file>", "pokazuje tekst", "shows a text"),
        ("COPY a b", "COPY a b", "kopira", "copies"),
        ("DELETE <fajl>", "DELETE <file>", "u Kantu (RESTORE vraća)", "to the Bin (RESTORE brings back)"),
        ("FIND ALL <reč>", "FIND ALL <word>", "jedna pretraga", "one search"),
        ("OPEN <fajl>", "OPEN <file>", "otvara pravim programom", "opens with its program"),
        ("CONTINUE", "CONTINUE", "skorašnji rad", "recent work"),
        ("UNDO", "UNDO", "poništava (Win+U)", "takes back (Win+U)"),
        ("WHATNOW", "WHATNOW", "šta posle greške", "what after an error"),
        ("PREFS", "PREFS", "podešavanja", "settings"),
        ("FIXIT", "FIXIT", "popravi računar", "fix my computer"),
        ("HELP FULL", "HELP FULL", "sve naredbe", "all commands"),
    ];
    println!("{}", tr("Za početak (HELP FULL: sve):", "To start with (HELP FULL: all):"));
    for (sc, ec, sr, en) in SHORT.iter() {
        // The word in <> follows the language too.
        println!("  {:<16} {}", tr(sc, ec).as_str(), tr(sr, en));
    }
}

// --------------------------------------------------------------- FIXIT

/// FIXIT: queues the checks and says what each looks at.
pub fn fixit(shell: &Shell) {
    println!(
        "{}",
        tr(
            "Popravi računar: proveravam sistem, disk i poslednje zaustavljanje.",
            "Fix my computer: checking the system, the disk and the last stop."
        )
    );
    crate::bridges::queue("syscheck");
    crate::bridges::queue("fscheck");
    let guru = now_text(b"lastguru");
    let restore = shell.open("DH0:restore/when").map(neo_rt::close).is_some();
    let hits = hit_count();
    let mut line = Txt::new();
    if guru.is_empty() && hits == 0 {
        line.push(tr("Nijedan program nije zaustavljen.", "No program was stopped.").as_str());
    } else {
        line.push(tr("Poslednje zaustavljanje:", "The last stop:").as_str());
        line.push(" ");
        line.push(if guru.is_empty() { "-" } else { guru });
        line.push(tr(" (GURU pokazuje detalje).", " (GURU shows the details).").as_str());
    }
    println!("  {}", line);
    println!(
        "  {}",
        if restore {
            tr(
                "Tačka povratka postoji: RESTOREPOINT BACK vraća podešavanja od pre osvežavanja.",
                "A restore point is there: RESTOREPOINT BACK brings the settings from before the update.",
            )
        } else {
            tr("Tačke povratka još nema (pravi je INSTALL UPDATE).", "No restore point yet (INSTALL UPDATE makes one).")
        }
    );
    println!(
        "  {}",
        tr(
            "Ispod: SYSCHECK, FSCHECK, GURU, RESTOREPOINT, ENVARC VERSIONS, BOOTLOG.",
            "Underneath: SYSCHECK, FSCHECK, GURU, RESTOREPOINT, ENVARC VERSIONS, BOOTLOG."
        )
    );
}

// ------------------------------------------------------------ MEMGUARD

static LAST_CARD: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

fn guard_level() -> u64 {
    let v = now_text(b"memguard");
    if v.eq_ignore_ascii_case("off") {
        return 0;
    }
    v.parse::<u64>().unwrap_or(10).clamp(1, 50)
}

/// Called before each typed command: the calm card, at most every 10
/// minutes.
pub fn memguard_tick() {
    let level = guard_level();
    let Ok(st) = neo_rt::stats() else { return };
    if level == 0 || st.ram_frames == 0 {
        return;
    }
    let free = st.free_frames * 100 / st.ram_frames;
    let now = neo_rt::clock();
    if free >= level || now < LAST_CARD.load(core::sync::atomic::Ordering::Relaxed) + 600 {
        return;
    }
    LAST_CARD.store(now, core::sync::atomic::Ordering::Relaxed);
    println!(
        "{} {} % {}",
        tr("Memorija je pri kraju: slobodno je", "Memory is low:"),
        free,
        tr(
            "ostalo. Zatvori program koji ti ne treba (TASKS); tvoj rad se čuva, ništa se ne gasi samo.",
            "free. Close a program you do not need (TASKS); your work is kept, nothing is closed by itself."
        )
    ); // Step 1302: the same calm note on the Bar, for when Neo DOS is behind.
    let note = crate::keeper::fmt_pub(format_args!(
        "{} {} %",
        tr("Memorija je pri kraju: slobodno", "Memory is low: free"),
        free
    ));
    let _ = neo_rt::notify(note.as_str(), 1);
}

pub fn memguard(arg: &str) {
    let (w, _) = first(arg);
    if word_is(w, &["off", "isklj"]) {
        keep("memguard", "off");
    } else if word_is(w, &["on", "uklj"]) {
        keep("memguard", "10");
    } else if let Ok(p) = w.parse::<u64>() {
        let mut d = [0u8; 20];
        keep("memguard", crate::bridges::num(p.clamp(1, 50), &mut d));
    }
    let level = guard_level();
    let free =
        neo_rt::stats().map(|s| if s.ram_frames == 0 { 0 } else { s.free_frames * 100 / s.ram_frames }).unwrap_or(0);
    if level == 0 {
        println!("{} {} %.", tr("Čuvar memorije je isključen. Slobodno:", "The memory guard is off. Free:"), free);
    } else {
        println!(
            "{} {} %; {} {} %.",
            tr("Čuvar memorije javlja ispod", "The memory guard speaks below"),
            level,
            tr("slobodno je sada", "free now"),
            free
        );
    }
    println!("MEMGUARD ON|OFF|<1..50>");
}

// ---------------------------------------------------------------- HITS

const HITS_FILE: &str = "RAM:hits.log";
static HITS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

pub fn hit_count() -> u64 {
    HITS.load(core::sync::atomic::Ordering::Relaxed)
}

/// Step 1177: a program Fortress stopped, written to RAM:hits.log; the
/// same program and Guru number twice in a row counts once.
pub fn hit(shell: &Shell) {
    let mut buf = [0u8; 512];
    let Ok(n) = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_LAST_STOP, &mut buf) else { return };
    let report = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
    let name = crate::report_field(report, "name");
    let guru = crate::report_field(report, "guru");
    let (inbuf, out) = bufs();
    let old = shell.read_all(HITS_FILE, &mut inbuf[..4096]).unwrap_or(0);
    let text = core::str::from_utf8(&inbuf[..old]).unwrap_or("");
    // Step 1173: the line follows ENFORCER's options.
    let mut line = crate::keeper::hit_line(report);
    // The same hit counts once: the same program and Guru number as the
    // last line (the time in front left out).
    let tail = |l: &str| -> bool {
        let key = line_of(&[name, " #", guru]);
        l.contains(key.as_str())
    };
    let same = text.lines().last().is_some_and(tail);
    if same {
        return;
    }
    crate::keeper::say_hit(line.as_str());
    line.push("\n");
    HITS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    out[..old].copy_from_slice(&inbuf[..old]);
    let l = line.as_str().as_bytes();
    out[old..old + l.len()].copy_from_slice(l);
    shell.put_quiet(HITS_FILE, &out[..old + l.len()]);
    // Step 1177: also on the disk, so the hits outlive a restart.
    let k = shell.read_all("DH0:system/hits.log", &mut inbuf[..8192]).unwrap_or(0).min(7000);
    let keep_from = if k + l.len() > 7000 { k + l.len() - 7000 } else { 0 };
    let mut n = 0;
    for b in inbuf[keep_from..k].iter().chain(l.iter()) {
        out[n] = *b;
        n += 1;
    }
    shell.put_quiet("DH0:system/hits.log", &out[..n]);
}

pub fn hits(shell: &Shell, arg: &str) {
    if word_is(arg.trim(), &["clear", "obrisi"]) {
        shell.put_quiet(HITS_FILE, b"");
        HITS.store(0, core::sync::atomic::Ordering::Relaxed);
        println!("{}", tr("Pogoci obrisani.", "Hits cleared."));
        return;
    }
    let (inbuf, _) = bufs();
    let n = shell.read_all(HITS_FILE, &mut inbuf[..4096]).unwrap_or(0);
    let text = core::str::from_utf8(&inbuf[..n]).unwrap_or("");
    println!("{} {} (RAM:hits.log):", tr("Pogoci u ovom radu:", "Hits this session:"), hit_count());
    for l in text.lines().filter(|l| !l.is_empty()) {
        println!("  {}", l);
    }
}

/// LAWBREAKER: the program that reads kernel memory on purpose.
pub fn lawbreaker() -> Txt {
    println!(
        "{}",
        tr(
            "Prekršilac: pokrećem program koji namerno čita memoriju jezgra; Tvrđava mora da ga zaustavi, i samo njega.",
            "LawBreaker: running the program that reads kernel memory on purpose; Fortress must stop it, and only it."
        )
    );
    crate::bridges::queue("hits");
    line_of(&["run crash"])
}

// ------------------------------------------------------------- PRIVACY

pub fn privacy_on() -> bool {
    now_text(b"privacy").eq_ignore_ascii_case("on")
}

/// True (and says why) when PRIVACY keeps `what` from running.
pub fn privacy_blocks(what: &str) -> bool {
    if !privacy_on() {
        return false;
    }
    println!(
        "{} {}: PRIVACY OFF {}",
        what,
        tr("je isključeno prekidačem za privatnost", "is off by the privacy switch"),
        tr("ga vraća.", "brings it back.")
    );
    true
}

pub fn privacy(arg: &str) {
    let (w, _) = first(arg);
    if word_is(w, &["on", "off"]) {
        keep("privacy", if w.eq_ignore_ascii_case("on") { "on" } else { "off" });
    }
    println!(
        "{} {}",
        tr("Privatnost:", "Privacy:"),
        if privacy_on() {
            tr(
                "uključena: bez kamere, mikrofona, slika i snimaka ekrana iz Neo DOS-a",
                "on: no camera, microphone, screen pictures or recordings from Neo DOS",
            )
        } else {
            tr("isključena", "off")
        }
    );
    println!(
        "{}",
        tr("PRIVACY ON|OFF. Lokacija dolazi sa svojim drajverom.", "PRIVACY ON|OFF. Location comes with its driver.")
    );
}

// ------------------------------------------------------------ LOOK PICK

const PICKS: [(&str, &str, &str, &str, &str); 3] = [
    ("silver", "Neo", "Neo", "Neo Silver: srebrni sto, Dijana", "Neo Silver: the silver desk, Dijana"),
    (
        "workbench",
        "Klasičan",
        "Classic",
        "Workbench: siva i plava, kao Amiga",
        "Workbench: grey and blue, like the Amiga",
    ),
    ("starke", "Jednostavan", "Simple", "Starke: jedna jaka boja, ravno", "Starke: one strong colour, flat"),
];

pub fn look_pick(arg: &str) {
    let (w, _) = first(arg);
    if let Some(k) = w.parse::<usize>().ok().filter(|k| (1..=3).contains(k)) {
        let p = PICKS[k - 1];
        crate::setenv(line_of(&["save look ", p.0]).as_str());
        return;
    }
    println!("{}", tr("Izaberi izgled (LOOK PICK 1|2|3):", "Pick a look (LOOK PICK 1|2|3):"));
    for (i, p) in PICKS.iter().enumerate() {
        println!("  {}. {:<12} {}", i + 1, tr(p.1, p.2).as_str(), tr(p.3, p.4));
    }
    println!(
        "{}",
        tr(
            "Ispod: LOOK TRY, THEME CENTRAL, LOOK PHOTO <slika.jpg>, LOOK FOR <program>.",
            "Underneath: LOOK TRY, THEME CENTRAL, LOOK PHOTO <picture.jpg>, LOOK FOR <program>."
        )
    );
}

// ------------------------------------------------------- BACKUP STATUS

/// Step 1214: at the start, one line when the newest backup is a week
/// old or more (none at all says nothing: STARTER and PREFS offer it).
pub fn backup_remind() {
    if now_text(b"backupremind").eq_ignore_ascii_case("off") {
        return;
    }
    let (t, name) = newest_backup();
    let now = neo_rt::clock();
    if t == 0 || now < t + 7 * 86400 {
        return;
    }
    println!(
        "{} {} {} ({}). BACKUP DH0: {}",
        tr("Poslednja rezervna kopija je od pre", "The last backup is"),
        (now - t) / 86400,
        tr("dana", "days old"),
        name.as_str(),
        tr(
            "pravi novu; SETENV SAVE backupremind off utišava ovo.",
            "makes a new one; SETENV SAVE backupremind off quiets this."
        )
    );
}

fn newest_backup() -> (u64, Txt) {
    let mut best: (u64, Txt) = (0, Txt::new());
    for v in 0..VOLUMES.len() {
        let (vol, dir) = VOLUMES[v];
        let (mut name, mut index) = ([0u8; 100], 0);
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            let Ok(f) = core::str::from_utf8(&name[..n.min(100)]) else { continue };
            if f.ends_with(".timetrip") {
                let t = neo_rt::file_time(dir, f).unwrap_or(0);
                if t >= best.0 {
                    best = (t, line_of(&[vol, ":", f]));
                }
            }
            if index > 4000 {
                break;
            }
        }
    }
    best
}

pub fn backup_status(shell: &Shell) {
    let mut best: (u64, Txt) = (0, Txt::new());
    for v in 0..VOLUMES.len() {
        let (vol, dir) = VOLUMES[v];
        let (mut name, mut index) = ([0u8; 100], 0);
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            let Ok(f) = core::str::from_utf8(&name[..n.min(100)]) else { continue };
            if f.ends_with(".timetrip") {
                let t = neo_rt::file_time(dir, f).unwrap_or(0);
                if t >= best.0 {
                    best = (t, line_of(&[vol, ":", f]));
                }
            }
            if index > 4000 {
                break;
            }
        }
    }
    let _ = shell;
    if best.1.as_str().is_empty() {
        println!(
            "{}",
            tr(
                "Rezervna kopija: još nijedna. BACKUP DH0: pravi prvu (na stik: BACKUP DH0: TO USB0:).",
                "Backup: none yet. BACKUP DH0: makes the first (to a stick: BACKUP DH0: TO USB0:)."
            )
        );
        return;
    }
    let (y, mo, d, h, mi, _) = crate::from_unix(crate::local_time(best.0));
    println!(
        "{} {:04}-{:02}-{:02} {:02}:{:02} ({})",
        tr("Rezervna kopija: poslednja", "Backup: the last at"),
        y,
        mo,
        d,
        h,
        mi,
        best.1
    );
}

// ---------------------------------------------------------------- KEYS

pub fn keys_here() {
    const KEYS: [(&str, &str, &str); 15] = [
        ("Win", "Neo meni", "the Neo menu"),
        ("Win+Space", "jedna pretraga", "one search"),
        ("Win+U, Win+R", "poništi, ponovi", "undo, redo"),
        ("Win+A", "Brzi panel", "the Quick panel"),
        ("Win+L", "sledeći izgled", "the next look"),
        ("Win+Shift+L", "zaključaj", "lock"),
        ("Win+Shift+P / R", "slika / snimak ekrana", "screen picture / recording"),
        ("Win+Shift+C", "kamera (Snaps)", "the camera (Snaps)"),
        ("Win+E", "efekti", "effects"),
        ("Win+D", "beleška u Hvataču snova", "a note for DreamCatcher"),
        ("Alt+Shift", "raspored tastature", "keyboard layout"),
        ("Ctrl+R", "traži po istoriji (Neo DOS)", "search the history (Neo DOS)"),
        ("Tab", "dopunjuje naredbu", "completes a command"),
        ("Ctrl+X, Ctrl+U", "briše red", "clears the line"),
        ("F1", "pomoć za ovaj program", "help for this program"),
    ];
    println!("{}", tr("Tasteri (KEYS FROM <sistem> za pridošlice):", "Keys (KEYS FROM <system> for newcomers):"));
    for (k, sr, en) in KEYS.iter() {
        println!("  {:<18} {}", k, tr(sr, en));
    }
}
