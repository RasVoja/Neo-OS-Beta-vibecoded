//! Round 13: modes, finding, keeping safe and media.
//!
//! - `FOCUS` (SR `FOKUS`, step 1185, first part): Work, Study, Sleep,
//!   Reading or your own; notifications wait, an allow list lets names
//!   through, the same note twice in 15 minutes rings.
//!   Inspired by: OpenHarmony intelligentScene (2026), HarmonyOS Do Not
//!   Disturb (2021), macOS Focus (2021).
//! - `GAMEMODE` (SR `IGRA`, step 1187, first part): effects off, Focus
//!   *Game*, everything put back after; `GAMEMODE AUTO` does it for the
//!   games by themselves. Inspired by: Feral GameMode (Linux, 2018), the
//!   HarmonyOS NEXT game mode (2025), Windows Game Mode (2017).
//! - `SOUNDPROFILE` (SR `ZVUKPROFIL`, step 1301, first part): Normal,
//!   Silent, Meeting, Outdoor, Offline, each with *until…*.
//!   Inspired by: Nokia profiles (Series 40, 1999), the timed profiles of
//!   Symbian (2000s).
//! - `INSTEAD` (SR `UMESTO`, step 1195): the Neo program for a Windows one.
//!   Inspired by: Wild OS *Swap from Windows* (2026), AlternativeTo (2009).
//! - `TREASURY REACH <group>` (SR `RIZNICA DOSEG`, step 1193): what a
//!   group can reach, in plain words, with its trust colour (359).
//!   Inspired by: the Wild OS store (2026), Flathub permissions (2018).
//! - Restore point (step 1194): INSTALL UPDATE keeps the settings first;
//!   `RESTOREPOINT BACK` puts them back, the next start says so once.
//!   Inspired by: System Restore (Windows ME, 2000), Wild OS updates (2026).
//! - `BOOKMARKS IMPORT|LIST|FIND|WHERE` (SR `OBELEZIVACI`, steps 1114 and
//!   1115, first parts): from any browser's HTML export and from the
//!   Chromium family's `Bookmarks` file. Inspired by: the Netscape
//!   bookmark file (1990s), Firefox and Chrome import (2000s).
//! - `CPU FIT` (step 337, first part): which Neo build fits this processor.
//!   Inspired by: the x86-64 micro-architecture levels (2020), Debian's
//!   baseline builds.
//! - `VAULT LOCK|OPEN|STATUS` (SR `TREZOR`, step 257, first part): a folder
//!   locked with a passphrase and a recovery key, ChaCha20.
//!   Inspired by: fscrypt (Linux, 2015), FileVault (Mac OS X 10.3, 2003).
//! - `VIDEO INFO|ENGINE|PRESETS` (steps 286, 287, 289, first parts): what is
//!   in an MP4, MOV, MKV, WebM or AVI, which engine would play it, the
//!   three export presets. Inspired by: ffprobe (2007), MediaInfo (2002).
//! - `CONVERT <file> TO <kind>` (SR `PRETVORI`, step 290, first part).
//!   Inspired by: XnConvert (2010s), the Amiga datatypes (1992).
//! - `AMIGA ROMS [<volume:>]` (step 220, first part): finds Kickstart ROMs.
//!   Inspired by: Amiga Forever (Cloanto, 1997), WinUAE's ROM scan.
//! - `PATHBAR <path>` (SR `PUTANJA`, step 216, first part): the breadcrumb
//!   with the neighbours of each part. Inspired by: the Windows Vista
//!   breadcrumb bar (2007), Nautilus path bar (2000s).
//! - `ONEJOB ON|OFF` (SR `JEDANPOSAO`, step 995, first part): one large
//!   heading, one main action, for the wizards. Inspired by: the Puma Phone
//!   (2010), Windows 8 *one thing at a time* screens.
//!
//! End user: one word turns a mode on, OFF turns it off. Power user: the
//! allow list, the *until* times, the files behind each (all in ENVARC:).

use crate::looks::{keep, now_text};
use crate::{tr, Shell, VOLUMES};
use neo_rt::{print, println};

fn first(arg: &str) -> (&str, &str) {
    let a = arg.trim();
    a.split_once(' ').map(|(x, y)| (x, y.trim())).unwrap_or((a, ""))
}

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

fn contains_ci(hay: &str, needle: &str) -> bool {
    let (h, n) = (hay.as_bytes(), needle.as_bytes());
    !n.is_empty() && h.len() >= n.len() && h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

/// The local time (the TZ zone if set, else UTC) in seconds.
fn local_now() -> u64 {
    let now = neo_rt::clock();
    match crate::nettools::offset(now) {
        Some((off, _)) => (now as i64 + off) as u64,
        None => now,
    }
}

// --------------------------------------------------------------- FOCUS

const FOCUS: [(&str, &str, &str, &str); 6] = [
    ("work", "rad", "Rad", "Work"),
    ("study", "ucenje", "Učenje", "Study"),
    ("sleep", "san", "San", "Sleep"),
    ("reading", "citanje", "Čitanje", "Reading"),
    ("custom", "svoj", "Svoj", "Custom"),
    ("game", "igra", "Igra", "Game"),
];

fn focus_now() -> Option<usize> {
    let v = now_text(b"focus");
    FOCUS.iter().position(|f| v.eq_ignore_ascii_case(f.0))
}

/// Whether a Focus mode is on (an award's card waits then, step 1379).
pub fn focus_on() -> bool {
    focus_now().is_some()
}

static mut HELD: [[u8; 80]; 8] = [[0; 80]; 8];
static mut HELD_LEN: [usize; 8] = [0; 8];
static mut HELD_N: usize = 0;
static mut LAST_HELD: ([u8; 80], usize, u64) = ([0; 80], 0, 0);

/// NOTIFY asks first: true when Focus holds this note back. A name on
/// the allow list (`FOCUS ALLOW Calendar,Mama`) at the start of the text
/// goes through; the same text again within 15 minutes rings.
pub fn hold_notify(arg: &str) -> bool {
    let Some(_) = focus_now() else { return false };
    let text = arg.trim();
    let allow = now_text(b"focusallow");
    if allow.split(',').map(|a| a.trim()).any(|a| !a.is_empty() && a != "none" && contains_ci(text, a)) {
        return false;
    }
    let now = neo_rt::clock();
    let last = unsafe { &mut *core::ptr::addr_of_mut!(LAST_HELD) };
    let n = text.len().min(80);
    if last.1 == n && last.0[..n] == text.as_bytes()[..n] && now.saturating_sub(last.2) <= 15 * 60 {
        println!(
            "{}",
            tr(
                "Fokus: ista poruka drugi put za 15 minuta, pa zvoni.",
                "Focus: the same note twice in 15 minutes, so it rings."
            )
        );
        last.1 = 0;
        return false;
    }
    last.0[..n].copy_from_slice(&text.as_bytes()[..n]);
    last.1 = n;
    last.2 = now;
    let k = unsafe { HELD_N };
    if k < 8 {
        unsafe {
            (&mut *core::ptr::addr_of_mut!(HELD))[k][..n].copy_from_slice(&text.as_bytes()[..n]);
            (&mut *core::ptr::addr_of_mut!(HELD_LEN))[k] = n;
            HELD_N = k + 1;
        }
    }
    println!(
        "{}",
        tr("Fokus: obaveštenje čeka (FOCUS OFF ih pokazuje).", "Focus: the notification waits (FOCUS OFF shows them).")
    );
    true
}

fn show_held() {
    let n = unsafe { HELD_N };
    if n == 0 {
        return;
    }
    println!("{} {}:", tr("Čekalo je obaveštenja:", "Notifications that waited:"), n);
    for k in 0..n {
        let t = unsafe { &(&*core::ptr::addr_of!(HELD))[k][..(&*core::ptr::addr_of!(HELD_LEN))[k]] };
        println!("  {}", core::str::from_utf8(t).unwrap_or(""));
    }
    unsafe { HELD_N = 0 };
}

pub fn focus(arg: &str) {
    let (w, rest) = first(arg);
    if w.is_empty() {
        match focus_now() {
            Some(k) => println!("{} {}", tr("Fokus:", "Focus:"), tr(FOCUS[k].2, FOCUS[k].3)),
            None => println!("{}", tr("Fokus: isključen.", "Focus: off.")),
        }
        let allow = now_text(b"focusallow");
        if !allow.is_empty() && allow != "none" {
            println!("  {} {}", tr("Mogu da prođu:", "May come through:"), allow);
        }
        println!(
            "FOCUS WORK|STUDY|SLEEP|READING|CUSTOM|OFF, FOCUS ALLOW <{}>",
            tr("imena, zarezom", "names, with commas")
        );
        return;
    }
    if word_is(w, &["off", "iskljuci", "isključi"]) {
        keep("focus", "off");
        println!("{}", tr("Fokus isključen.", "Focus off."));
        show_held();
        return;
    }
    if word_is(w, &["allow", "dozvoli"]) {
        let list = rest.trim_matches('"');
        keep("focusallow", if list.is_empty() { "none" } else { list });
        println!("{} {}", tr("Mogu da prođu:", "May come through:"), if list.is_empty() { "-" } else { list });
        return;
    }
    match FOCUS.iter().position(|f| word_is(w, &[f.0, f.1])) {
        Some(k) => {
            keep("focus", FOCUS[k].0);
            println!(
                "{} {}. {}",
                tr("Fokus:", "Focus:"),
                tr(FOCUS[k].2, FOCUS[k].3),
                tr("Obaveštenja čekaju; FOCUS OFF.", "Notifications wait; FOCUS OFF.")
            );
        }
        None => println!("FOCUS WORK|STUDY|SLEEP|READING|CUSTOM|OFF"),
    }
}

// ----------------------------------------------------------- GAMEMODE

/// The programs that are games (the Games shelf, Arkada, Steam).
const GAMES: [&str; 9] = ["arkada", "arcade", "igre", "games", "steam", "boing", "zmija", "tetris", "arena22"];

fn game_on(quiet: bool) {
    if now_text(b"gm_before").is_empty() || now_text(b"gm_before") == "none" {
        let fx = now_text(b"effects");
        keep("gm_before", if fx.is_empty() { "calm" } else { fx });
        let f = now_text(b"focus");
        keep("gm_focus", if f.is_empty() { "off" } else { f });
    }
    crate::setenv("effects off");
    keep("focus", "game");
    if !quiet {
        println!(
            "{}",
            tr(
                "Igra: efekti isključeni, obaveštenja čekaju. GAMEMODE OFF vraća sve kako je bilo.",
                "Game mode: effects off, notifications wait. GAMEMODE OFF puts everything back."
            )
        );
    }
}

fn game_off(quiet: bool) {
    let before = now_text(b"gm_before");
    if before.is_empty() || before == "none" {
        if !quiet {
            println!("{}", tr("Igra nije bila uključena.", "Game mode was not on."));
        }
        return;
    }
    let mut line = crate::Txt::new();
    line.push("effects ");
    line.push(before);
    crate::setenv(line.as_str());
    let f = now_text(b"gm_focus");
    keep("focus", if f.is_empty() { "off" } else { f });
    keep("gm_before", "none");
    if !quiet {
        println!(
            "{}",
            tr("Igra isključena: efekti i fokus su kao pre.", "Game mode off: effects and focus as before.")
        );
    }
    show_held();
}

/// Before a program starts: GAMEMODE AUTO turns it on for a game.
pub fn game_before(name: &str) -> bool {
    let auto = now_text(b"gamemode").eq_ignore_ascii_case("auto");
    let base = name.rsplit([':', '/']).next().unwrap_or(name);
    if auto && GAMES.iter().any(|g| base.eq_ignore_ascii_case(g)) {
        println!("{}", tr("Igra se uključila sama (GAMEMODE AUTO).", "Game mode came on by itself (GAMEMODE AUTO)."));
        game_on(true);
        return true;
    }
    false
}

pub fn game_after(started: bool) {
    if started {
        game_off(true);
        println!("{}", tr("Igra gotova: sve je vraćeno.", "Game over: everything is back."));
    }
}

pub fn gamemode(arg: &str) {
    let (w, _) = first(arg);
    if word_is(w, &["on", "da"]) {
        game_on(false);
    } else if word_is(w, &["off", "ne"]) {
        game_off(false);
    } else if word_is(w, &["auto", "sama"]) {
        keep("gamemode", "auto");
        println!(
            "{}",
            tr(
                "Igra se uključuje sama za Arkadu, Igre i Steam.",
                "Game mode comes on by itself for Arkada, Games and Steam."
            )
        );
    } else if word_is(w, &["manual", "rucno", "ručno"]) {
        keep("gamemode", "manual");
        println!("{}", tr("Igra samo na GAMEMODE ON.", "Game mode only with GAMEMODE ON."));
    } else {
        let on = !(now_text(b"gm_before").is_empty() || now_text(b"gm_before") == "none");
        println!(
            "{} {} ({})",
            tr("Igra:", "Game mode:"),
            if on { tr("uključena", "on") } else { tr("isključena", "off") },
            if now_text(b"gamemode").eq_ignore_ascii_case("auto") { "AUTO" } else { "MANUAL" }
        );
        println!("GAMEMODE ON|OFF|AUTO|MANUAL");
        println!(
            "{}",
            tr(
                "Kasnije uz drajvere: procesor na Performanse, gornja klasa grafike, poslovi u pozadini pauzirani, Win taster zaključan.",
                "Later, with the drivers: processor on Performance, top graphics class, background jobs paused, Win key locked."
            )
        );
    }
}

// ------------------------------------------------------- SOUNDPROFILE

const PROFILES: [(&str, &str, &str, &str); 5] = [
    ("normal", "obicno", "Obično", "Normal"),
    ("silent", "tiho", "Tiho", "Silent"),
    ("meeting", "sastanak", "Sastanak", "Meeting"),
    ("outdoor", "napolju", "Napolju", "Outdoor"),
    ("offline", "bezmreze", "Bez mreže", "Offline"),
];

/// `UNTIL 14:00`, `1H`, `30M` or `TOMORROW` to a time (local seconds).
fn until(words: &str) -> Option<u64> {
    let now = local_now();
    let w = words.split_whitespace().find(|w| !word_is(w, &["until", "do"]))?;
    if word_is(w, &["tomorrow", "sutra"]) {
        return Some((now / 86_400 + 1) * 86_400 + 7 * 3600);
    }
    if let Some((h, m)) = w.split_once(':') {
        let (h, m): (u64, u64) = (h.parse().ok()?, m.parse().ok()?);
        if h > 23 || m > 59 {
            return None;
        }
        let mut t = now / 86_400 * 86_400 + h * 3600 + m * 60;
        if t <= now {
            t += 86_400;
        }
        return Some(t);
    }
    let lower = w.as_bytes();
    let (num, unit) = lower.split_at(lower.len().saturating_sub(1));
    let n: u64 = core::str::from_utf8(num).ok()?.parse().ok()?;
    match unit.first()?.to_ascii_lowercase() {
        b'h' | b's' => Some(now + n.min(48) * 3600),
        b'm' => Some(now + n.min(2880) * 60),
        _ => None,
    }
}

fn put_profile(k: usize) {
    match k {
        1 | 2 => crate::soundset::command("off"),
        _ => crate::soundset::command("auto"),
    }
    if k == 4 {
        crate::offline::command("on");
    }
}

/// Goes back to Normal when the time of a profile is over; called before
/// each command.
pub fn tick() {
    let v = now_text(b"soundprofile");
    let Some((name, t)) = v.split_once(' ') else { return };
    let Ok(t) = t.parse::<u64>() else { return };
    if t == 0 || local_now() < t {
        return;
    }
    if name.eq_ignore_ascii_case("offline") {
        crate::offline::command("off");
    }
    keep("soundprofile", "normal 0");
    put_profile(0);
    println!(
        "{}",
        tr("Zvučni profil: vreme je isteklo, opet Obično.", "Sound profile: the time is over, Normal again.")
    );
}

pub fn soundprofile(arg: &str) {
    let (w, rest) = first(arg);
    if let Some(k) = PROFILES.iter().position(|p| word_is(w, &[p.0, p.1])) {
        let end = if rest.is_empty() { Some(0) } else { until(rest) };
        let Some(end) = end else {
            println!("SOUNDPROFILE <{}> [UNTIL 14:00 | 1H | 30M | TOMORROW]", tr("profil", "profile"));
            return;
        };
        let mut d = [0u8; 20];
        let mut line = crate::Txt::new();
        line.push(PROFILES[k].0);
        line.push(" ");
        line.push(crate::bridges::num(end, &mut d));
        keep("soundprofile", line.as_str());
        put_profile(k);
        print!("{} {}", tr("Zvučni profil:", "Sound profile:"), tr(PROFILES[k].2, PROFILES[k].3));
        if end > 0 {
            let (_, _, _, h, mi, _) = crate::from_unix(end);
            print!(" {} {:02}:{:02}", tr("do", "until"), h, mi);
        }
        println!();
        if k == 3 {
            println!(
                "{}",
                tr(
                    "Napolju: glasnije i duže zvono kad stigne mešač zvuka.",
                    "Outdoor: louder, longer ring once the mixer comes."
                )
            );
        }
        return;
    }
    let v = now_text(b"soundprofile");
    let name = v.split(' ').next().unwrap_or("normal");
    let k = PROFILES.iter().position(|p| name.eq_ignore_ascii_case(p.0)).unwrap_or(0);
    println!("{} {}", tr("Zvučni profil:", "Sound profile:"), tr(PROFILES[k].2, PROFILES[k].3));
    println!("SOUNDPROFILE NORMAL|SILENT|MEETING|OUTDOOR|OFFLINE [UNTIL 14:00 | 1H | TOMORROW]");
}

// ------------------------------------------------------------ INSTEAD

const INSTEAD: [(&str, &str, &str); 22] = [
    ("word", "Quill (Pero)", "QUILL"),
    ("excel", "Sheet (Tablica)", "SHEET"),
    ("powerpoint", "Quill › Slides; LibreOffice Impress", "TREASURY ADD office"),
    ("outlook", "Letter (Pismo) + Calendar", "CALENDAR"),
    ("notepad", "Quill, Neo DOS ED", "ED"),
    ("paint", "NeoPhoto", "TREASURY ADD creative"),
    ("photoshop", "NeoPhoto, GIMP", "TREASURY ADD creative"),
    ("illustrator", "Inkscape", "TREASURY ADD creative"),
    ("premiere", "NeoFilm (Shotcut)", "TREASURY ADD creative"),
    ("audacity", "Hi Fi Sound Box › Wave (Talas)", "WAVE"),
    ("winamp", "Hi Fi Sound Box", "SOUNDBOX"),
    ("vlc", "Hi Fi Sound Box, NeoFilm", "SOUNDBOX"),
    ("explorer", "Cabinet Pro", "DIR"),
    ("cmd", "Neo DOS", "HELP"),
    ("powershell", "Neo DOS scripts, Neo BASIC", "BASIC"),
    ("taskmgr", "Caretaker (Domar)", "TASKS"),
    ("chrome", "Voyager (Putnik)", "VOYAGER"),
    ("edge", "Voyager (Putnik)", "VOYAGER"),
    ("7zip", "Cabinet › Pack into ZIP, ZIP", "ZIP"),
    ("onenote", "Notes (Beleške)", "NOTES"),
    ("calculator", "Calculator", "CALC"),
    ("snippingtool", "Win+Shift+P, GRAB", "GRAB"),
];

pub fn instead(arg: &str) {
    let w = arg.trim().trim_end_matches(".exe");
    if w.is_empty() {
        println!(
            "{}",
            tr("Umesto Windows programa (UMESTO <program>):", "Instead of a Windows program (INSTEAD <program>):")
        );
        for (win, neo, _) in INSTEAD {
            println!("  {:<13} -> {}", win, neo);
        }
        return;
    }
    let mut any = false;
    for (win, neo, cmd) in INSTEAD {
        if contains_ci(win, w) || contains_ci(w, win) {
            println!("{} -> {} ({} {})", win, neo, tr("probaj:", "try:"), cmd);
            any = true;
        }
    }
    if !any {
        println!(
            "{}",
            tr(
                "Nemam taj program na spisku; Linux kutija pokreće mnoge, a Riznica ima ostale.",
                "That program is not on the list; the Linux box runs many, and the Treasury has the rest."
            )
        );
    }
}

// ------------------------------------------------------ TREASURY REACH

/// Group word, files, network, camera and microphone, trust colour.
const REACH: [(&str, &str, &str, bool, bool, u8); 8] = [
    ("basics", "tvoji dokumenti", "your documents", false, false, 0),
    ("office", "dokumenti koje otvoriš", "the documents you open", false, false, 1),
    ("classroom", "folder razreda", "the class folder", true, true, 1),
    ("creative", "slike, video i zvuk koje otvoriš", "pictures, video and sound you open", false, true, 1),
    ("games", "samo svoj folder sa snimcima", "only its own save folder", true, false, 1),
    ("retro", "folder sa ROM-ovima i disketama", "the ROM and disk folder", false, false, 1),
    ("music", "muzika i semplovi", "music and samples", false, true, 1),
    ("develop", "folderi projekata", "the project folders", true, false, 2),
];

pub fn reach(arg: &str) {
    let w = arg.trim();
    let show = |r: &(&str, &str, &str, bool, bool, u8)| {
        let colour = match r.5 {
            0 => tr("zelena: Neo-ov", "green: Neo's own"),
            1 => tr("žuta: poznat otvoren kod", "yellow: known open source"),
            _ => tr("narandžasta: alatke koje mogu sve što ti dozvoliš", "orange: tools that can do what you allow"),
        };
        println!("{} ({}):", r.0, colour);
        println!("  {} {}", tr("Fajlovi:", "Files:"), tr(r.1, r.2));
        println!(
            "  {} {}",
            tr("Mreža:", "Network:"),
            if r.3 { tr("da, kad je pitaš", "yes, when you let it") } else { tr("ne", "no") }
        );
        println!(
            "  {} {}",
            tr("Kamera i mikrofon:", "Camera and microphone:"),
            if r.4 { tr("samo uz tvoje dugme", "only with your button") } else { tr("ne", "no") }
        );
    };
    match REACH.iter().find(|r| r.0.eq_ignore_ascii_case(w)) {
        Some(r) => show(r),
        None => {
            println!(
                "{}",
                tr(
                    "Šta svaka grupa može da dohvati (RIZNICA DOSEG <grupa>):",
                    "What each group can reach (TREASURY REACH <group>):"
                )
            );
            for r in REACH.iter() {
                show(r);
            }
        }
    }
}

// ------------------------------------------------------- restore point

const POINT: &str = "DH0:restore/";

/// INSTALL UPDATE calls this first (step 1194): the settings in ENVARC:
/// are copied to `DH0:restore/`, with the date, and the next start says
/// how to go back.
pub fn restore_point(shell: &Shell) {
    let mut n = 0;
    let mut names = [[0u8; 40]; 64];
    let mut lens = [0usize; 64];
    crate::bridges::each_file(shell, "DH0:envarc/", &mut |f| {
        if n < 64 && f.len() <= 40 {
            names[n][..f.len()].copy_from_slice(f.as_bytes());
            lens[n] = f.len();
            n += 1;
        }
    });
    let mut copied = 0;
    for k in 0..n {
        let f = core::str::from_utf8(&names[k][..lens[k]]).unwrap_or("");
        let mut from = crate::Txt::new();
        from.push("DH0:envarc/");
        from.push(f);
        let mut to = crate::Txt::new();
        to.push(POINT);
        to.push(f);
        if shell.copy_quiet(from.as_str(), to.as_str(), true) {
            copied += 1;
        }
    }
    let (y, mo, d, h, mi, _) = crate::from_unix(local_now());
    let mut when = crate::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut when, format_args!("{:04}-{:02}-{:02} {:02}:{:02}\n", y, mo, d, h, mi));
    let mut path = crate::Txt::new();
    path.push(POINT);
    path.push("when");
    let _ = shell.put(path.as_str(), when.as_str().as_bytes());
    keep("restorenote", "pending");
    println!(
        "{} {} {} ({})",
        tr("Tačka povratka:", "Restore point:"),
        copied,
        tr("podešavanja sačuvano", "settings kept"),
        tr("RESTOREPOINT BACK ih vraća", "RESTOREPOINT BACK puts them back")
    );
}

/// At start: once after an update, how to go back.
pub fn start_note() {
    if now_text(b"restorenote") == "pending" {
        keep("restorenote", "seen");
        println!(
            "{}",
            tr(
                "Neo je osvežen. Ako nešto ne valja: RESTOREPOINT BACK vraća podešavanja od pre osvežavanja.",
                "Neo was updated. If something is wrong: RESTOREPOINT BACK puts back the settings from before."
            )
        );
    }
}

pub fn restorepoint(shell: &Shell, arg: &str) {
    let (w, _) = first(arg);
    let mut buf = [0u8; 40];
    let mut path = crate::Txt::new();
    path.push(POINT);
    path.push("when");
    let when = shell.read_all(path.as_str(), &mut buf).map(|n| core::str::from_utf8(&buf[..n]).unwrap_or("").trim());
    let Some(when) = when.filter(|w| !w.is_empty()) else {
        println!(
            "{}",
            tr(
                "Nema tačke povratka; INSTALL UPDATE je pravi sam.",
                "No restore point; INSTALL UPDATE makes one by itself."
            )
        );
        return;
    };
    if word_is(w, &["back", "vrati"]) {
        let mut n = 0;
        let mut names = [[0u8; 40]; 64];
        let mut lens = [0usize; 64];
        crate::bridges::each_file(shell, POINT, &mut |f| {
            if n < 64 && f.len() <= 40 && f != "when" {
                names[n][..f.len()].copy_from_slice(f.as_bytes());
                lens[n] = f.len();
                n += 1;
            }
        });
        let mut back = 0;
        for k in 0..n {
            let f = core::str::from_utf8(&names[k][..lens[k]]).unwrap_or("");
            let mut from = crate::Txt::new();
            from.push(POINT);
            from.push(f);
            let mut to = crate::Txt::new();
            to.push("DH0:envarc/");
            to.push(f);
            if shell.copy_quiet(from.as_str(), to.as_str(), true) {
                back += 1;
            }
        }
        println!(
            "{} {} ({} {}). {}",
            tr("Vraćeno podešavanja:", "Settings put back:"),
            back,
            tr("od", "from"),
            when,
            tr("Važe od sledećeg starta.", "They count from the next start.")
        );
        return;
    }
    println!("{} {}. RESTOREPOINT BACK", tr("Tačka povratka od", "Restore point from"), when);
}

// ---------------------------------------------------------- BOOKMARKS

const MARKS: &str = "DH0:bookmarks.list";

static mut BIG: [u8; 65536] = [0; 65536];

fn big() -> &'static mut [u8; 65536] {
    unsafe { &mut *core::ptr::addr_of_mut!(BIG) }
}

/// The text of `"key": "…"` from `at` (the key with its colon, so a
/// value that reads like a key is not taken).
fn json_str<'a>(t: &'a str, key: &str, from: usize) -> Option<(&'a str, usize)> {
    let mut pat = [0u8; 24];
    let n = key.len() + 3;
    if n > 24 {
        return None;
    }
    pat[0] = b'"';
    pat[1..=key.len()].copy_from_slice(key.as_bytes());
    pat[n - 2] = b'"';
    pat[n - 1] = b':';
    let pat = core::str::from_utf8(&pat[..n]).ok()?;
    let at = from + t.get(from..)?.find(pat)?;
    let rest = &t[at + n..];
    let q = rest.find('"')?;
    let body = &rest[q + 1..];
    let end = body.find('"')?;
    Some((&body[..end], at + n + q + 1 + end + 1))
}

/// Netscape bookmark HTML (`<A HREF="url" ...>title</A>`) or Chromium
/// JSON (`"name": …, "type": "url", "url": …`), one `title\turl` line each.
pub fn parse_marks(t: &str, found: &mut dyn FnMut(&str, &str)) -> usize {
    let mut n = 0;
    if t.trim_start().starts_with('{') {
        let mut at = 0;
        while let Some((url, after)) = json_str(t, "url", at) {
            // The name comes before "url" in Chromium files; take the last
            // "name" between the previous entry and this one.
            let mut name = "";
            let mut p = at;
            while let Some((nm, a)) = json_str(t, "name", p) {
                if a > after {
                    break;
                }
                name = nm;
                p = a;
            }
            if url.starts_with("http") {
                found(name, url);
                n += 1;
            }
            at = after;
        }
        return n;
    }
    let mut rest = t;
    while let Some(k) = rest.find("HREF=\"").or_else(|| rest.find("href=\"")) {
        let after = &rest[k + 6..];
        let Some(e) = after.find('"') else { break };
        let url = &after[..e];
        let tail = &after[e..];
        let title = tail.find('>').and_then(|g| {
            let s = &tail[g + 1..];
            s.find('<').map(|l| s[..l].trim())
        });
        found(title.unwrap_or(""), url);
        n += 1;
        rest = &after[e..];
    }
    n
}

pub fn bookmarks(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    let mut list = [0u8; 8192];
    let have = shell.read_all(MARKS, &mut list).unwrap_or(0);
    let text = core::str::from_utf8(&list[..have]).unwrap_or("");
    if word_is(w, &["import", "uvezi"]) {
        let file = rest.trim_matches('"');
        let Some(n) = (!file.is_empty()).then(|| shell.read_all(file, big())).flatten() else {
            println!("BOOKMARKS IMPORT <bookmarks.html | Bookmarks>");
            return;
        };
        let src = core::str::from_utf8(&big()[..n]).unwrap_or("");
        let mut out = [0u8; 8192];
        let mut m = 0;
        let mut add = |s: &str| {
            let b = s.as_bytes();
            if m + b.len() <= out.len() {
                out[m..m + b.len()].copy_from_slice(b);
                m += b.len();
            }
        };
        add(text);
        let mut new = 0;
        let mut same = 0;
        parse_marks(src, &mut |title, url| {
            if text.lines().any(|l| l.ends_with(url)) {
                same += 1;
                return;
            }
            add(if title.is_empty() { url } else { title });
            add("\t");
            add(url);
            add("\n");
            new += 1;
        });
        if shell.put(MARKS, &out[..m]) {
            println!(
                "{} {} ({} {}).",
                tr("Uvezeno obeleživača:", "Bookmarks imported:"),
                new,
                same,
                tr("već postoji", "already there")
            );
        }
        return;
    }
    if word_is(w, &["find", "nadji", "nađi"]) {
        for l in text.lines().filter(|l| contains_ci(l, rest)) {
            println!("  {}", l.replace_tab());
        }
        return;
    }
    if word_is(w, &["where", "gde"]) {
        println!(
            "{}",
            tr(
                "Gde su obeleživači na Windows particiji (MOUNT je otvara):",
                "Where the bookmarks are on the Windows partition (MOUNT opens it):"
            )
        );
        println!("  Chrome:  Users/<{}>/AppData/Local/Google/Chrome/User Data/Default/Bookmarks", tr("ime", "name"));
        println!("  Edge:    Users/<{}>/AppData/Local/Microsoft/Edge/User Data/Default/Bookmarks", tr("ime", "name"));
        println!("  Vivaldi: Users/<{}>/AppData/Local/Vivaldi/User Data/Default/Bookmarks", tr("ime", "name"));
        println!(
            "  Brave:   Users/<{}>/AppData/Local/BraveSoftware/Brave-Browser/User Data/Default/Bookmarks",
            tr("ime", "name")
        );
        println!(
            "  Firefox: {}",
            tr(
                "places.sqlite dolazi kasnije; do tada Firefox › Obeleživači › Izvezi u HTML.",
                "places.sqlite comes later; until then Firefox › Bookmarks › Export to HTML."
            )
        );
        return;
    }
    let n = text.lines().count();
    println!("{} {}", tr("Obeleživača:", "Bookmarks:"), n);
    for l in text.lines().take(20) {
        println!("  {}", l.replace_tab());
    }
    println!("BOOKMARKS IMPORT <{}> | FIND <{}> | WHERE", tr("fajl", "file"), tr("reč", "word"));
}

/// A tab shown as ` · `, without a heap.
trait ReplaceTab {
    fn replace_tab(&self) -> crate::Txt;
}
impl ReplaceTab for str {
    fn replace_tab(&self) -> crate::Txt {
        let mut t = crate::Txt::new();
        for (k, part) in self.split('\t').enumerate() {
            if k > 0 {
                t.push(" · ");
            }
            t.push(part);
        }
        t
    }
}

// ------------------------------------------------------------ CPU FIT

pub fn cpu_fit() {
    let mut buf = [0u8; 8192];
    let Ok(n) = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_PROFILE, &mut buf) else {
        println!("{}", tr("CPU FIT: procesor ne kaže svoj nivo.", "CPU FIT: the processor does not tell its level."));
        return;
    };
    let t = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
    let level = t.find("x86-64-v").and_then(|k| t.as_bytes().get(k + 8)).map(|c| c - b'0');
    let ssse3 = contains_ci(t, "ssse3");
    match level {
        Some(l) => {
            println!("{} x86-64-v{}", tr("Procesor:", "Processor:"), l);
            let (sr, en) = match l {
                0 | 1 if ssse3 => (
                    "Za ovaj računar: Neo izdanje „Core 2\" (osnovni nivo, SSSE3 za crtanje i zvuk).",
                    "For this PC: the Neo \"Core 2\" build (the baseline, SSSE3 for drawing and sound).",
                ),
                0 | 1 => (
                    "Za ovaj računar: osnovno Neo izdanje (x86-64-v1), bez ičega novijeg.",
                    "For this PC: the baseline Neo build (x86-64-v1), nothing newer.",
                ),
                2 => (
                    "Za ovaj računar: osnovno izdanje uz SSE4 puteve (x86-64-v2).",
                    "For this PC: the baseline build with the SSE4 paths (x86-64-v2).",
                ),
                _ => (
                    "Za ovaj računar: glavno Neo izdanje (x86-64-v3, AVX2), kao za Zen 2 i Intel 10. generacije.",
                    "For this PC: the main Neo build (x86-64-v3, AVX2), as for Zen 2 and 10th gen Intel.",
                ),
            };
            println!("{}", tr(sr, en));
        }
        None => println!(
            "{}",
            tr(
                "ARM: izdanje za Raspberry Pi 5 (AArch64); starije ploče dobijaju svoje izdanje kasnije.",
                "ARM: the Raspberry Pi 5 build (AArch64); older boards get their own build later."
            )
        ),
    }
    println!(
        "{}",
        tr(
            "Na 32-bitnom računaru Neo ne kreće; to se kaže pošteno, pre instalacije.",
            "On a 32-bit PC Neo does not start; that is said plainly, before installing."
        )
    );
}

// -------------------------------------------------------------- VAULT

const MAGIC: &[u8; 8] = b"NEOVLT1\n";
/// Header: magic, salt 16, nonce 12, key under the passphrase 32, key
/// under the recovery key 32, check 8 = 108 bytes.
const HEAD: usize = 108;

fn derive(secret: &str, salt: &[u8]) -> [u8; 32] {
    let mut h = neo_disc::sha256::Sha256::new();
    h.update(salt);
    h.update(secret.as_bytes());
    let mut d = h.finish();
    // Slow on purpose: 20 000 rounds.
    for _ in 0..20_000 {
        let mut h = neo_disc::sha256::Sha256::new();
        h.update(&d);
        h.update(salt);
        d = h.finish();
    }
    d
}

fn check_of(key: &[u8; 32]) -> [u8; 8] {
    let mut h = neo_disc::sha256::Sha256::new();
    h.update(b"neo vault check");
    h.update(key);
    let d = h.finish();
    let mut c = [0u8; 8];
    c.copy_from_slice(&d[..8]);
    c
}

/// 32 bytes from the clock, the timer and the stack's place, hashed.
fn fresh(tag: &[u8]) -> [u8; 32] {
    let mut h = neo_disc::sha256::Sha256::new();
    let (t, hz) = crate::ticks();
    let place = &t as *const u64 as u64;
    for v in [neo_rt::clock(), t, hz, place] {
        h.update(&v.to_le_bytes());
    }
    h.update(tag);
    h.finish()
}

fn xor32(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    let mut o = [0u8; 32];
    for i in 0..32 {
        o[i] = a[i] ^ b[i];
    }
    o
}

fn locked_name(out: &mut crate::Txt, folder: &str, f: &str) {
    out.push(folder);
    out.push(f);
}

pub fn vault(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    let (folder, secret) = first(rest);
    let folder_ok = folder.ends_with('/') || folder.ends_with(':');
    if !word_is(w, &["lock", "zakljucaj", "zaključaj", "open", "otvori", "status", "stanje"]) || !folder_ok {
        println!(
            "VAULT LOCK <{}/> <{}> | OPEN <{}/> <{}> | STATUS <{}/>",
            tr("folder", "folder"),
            tr("lozinka", "passphrase"),
            tr("folder", "folder"),
            tr("lozinka ili ključ za oporavak", "passphrase or recovery key"),
            tr("folder", "folder")
        );
        println!(
            "{}",
            tr(
                "Folder se piše sa / na kraju, na primer DH0:privatno/.",
                "Write the folder with / at the end, for example DH0:private/."
            )
        );
        return;
    }
    let mut names = [[0u8; 64]; 32];
    let mut lens = [0usize; 32];
    let mut n = 0;
    crate::bridges::each_file(shell, folder, &mut |f| {
        if n < 32 && f.len() <= 64 {
            names[n][..f.len()].copy_from_slice(f.as_bytes());
            lens[n] = f.len();
            n += 1;
        }
    });
    let name = |k: usize| core::str::from_utf8(&names[k][..lens[k]]).unwrap_or("");
    let locked = (0..n).filter(|&k| name(k).ends_with(".locked")).count();
    if word_is(w, &["status", "stanje"]) {
        println!(
            "{} {}: {} {}, {} {}",
            tr("Trezor", "Vault"),
            folder,
            locked,
            tr("zaključano", "locked"),
            n - locked,
            tr("otvoreno", "open")
        );
        return;
    }
    if secret.len() < 8 {
        println!("{}", tr("Lozinka ima bar 8 slova.", "The passphrase has at least 8 letters."));
        return;
    }
    let Some((v, path)) = shell.resolve(folder) else { return };
    let dir = VOLUMES[v].1;
    if word_is(w, &["lock", "zakljucaj", "zaključaj"]) {
        let key = fresh(b"key");
        let recovery = fresh(b"recovery");
        let salt_full = fresh(b"salt");
        let salt = &salt_full[..16];
        let k_pass = derive(secret, salt);
        let mut rhex = [0u8; 64];
        rhex.copy_from_slice(&neo_disc::sha256::hex(&recovery));
        let rtext = core::str::from_utf8(&rhex[..32]).unwrap_or("");
        let k_rec = derive(rtext, salt);
        let mut done = 0;
        let mut big_files = 0;
        for k in 0..n {
            let f = name(k);
            if f.ends_with(".locked") {
                continue;
            }
            let mut full = crate::Txt::new();
            locked_name(&mut full, folder, f);
            let buf = big();
            let Some(len) = shell.read_all(full.as_str(), &mut buf[HEAD..]) else { continue };
            if HEAD + len >= buf.len() {
                big_files += 1;
                continue;
            }
            let nonce_full = fresh(f.as_bytes());
            let mut nonce = [0u8; 12];
            nonce.copy_from_slice(&nonce_full[..12]);
            neo_disc::chacha20::apply(&key, 1, &nonce, &mut buf[HEAD..HEAD + len]);
            buf[..8].copy_from_slice(MAGIC);
            buf[8..24].copy_from_slice(salt);
            buf[24..36].copy_from_slice(&nonce);
            buf[36..68].copy_from_slice(&xor32(&key, &k_pass));
            buf[68..100].copy_from_slice(&xor32(&key, &k_rec));
            buf[100..108].copy_from_slice(&check_of(&key));
            let mut out = crate::Txt::new();
            locked_name(&mut out, folder, f);
            out.push(".locked");
            if shell.put(out.as_str(), &buf[..HEAD + len]) {
                let mut plain = crate::Txt::new();
                plain.push(path);
                plain.push(f);
                let _ = neo_rt::remove(dir, plain.as_str());
                done += 1;
            }
        }
        println!("{} {} {}.", tr("Zaključano fajlova:", "Files locked:"), done, tr("(ChaCha20)", "(ChaCha20)"));
        if big_files > 0 {
            println!(
                "{} {}",
                big_files,
                tr(
                    "fajlova je veće od 64 KB: ostaju otvoreni za sada.",
                    "files are over 64 KB: they stay open for now."
                )
            );
        }
        if done > 0 {
            println!(
                "{} {}",
                tr(
                    "Ključ za oporavak (zapiši ga, Neo ga ne čuva):",
                    "Recovery key (write it down, Neo does not keep it):"
                ),
                rtext
            );
        }
        return;
    }
    // OPEN: the passphrase or the recovery key.
    let mut opened = 0;
    let mut wrong = 0;
    for k in 0..n {
        let f = name(k);
        let Some(plain_name) = f.strip_suffix(".locked") else { continue };
        let mut full = crate::Txt::new();
        locked_name(&mut full, folder, f);
        let buf = big();
        let Some(len) = shell.read_all(full.as_str(), buf) else { continue };
        if len < HEAD || &buf[..8] != MAGIC {
            continue;
        }
        let salt = &buf[8..24];
        let mut nonce = [0u8; 12];
        nonce.copy_from_slice(&buf[24..36]);
        let d = derive(secret, salt);
        let mut slot = [0u8; 32];
        let mut key = None;
        for at in [36usize, 68] {
            slot.copy_from_slice(&buf[at..at + 32]);
            let cand = xor32(&slot, &d);
            if check_of(&cand) == buf[100..108] {
                key = Some(cand);
                break;
            }
        }
        let Some(key) = key else {
            wrong += 1;
            continue;
        };
        neo_disc::chacha20::apply(&key, 1, &nonce, &mut buf[HEAD..len]);
        let mut out = crate::Txt::new();
        locked_name(&mut out, folder, plain_name);
        if shell.put(out.as_str(), &buf[HEAD..len]) {
            let mut lk = crate::Txt::new();
            lk.push(path);
            lk.push(f);
            let _ = neo_rt::remove(dir, lk.as_str());
            opened += 1;
        }
    }
    println!("{} {}", tr("Otvoreno fajlova:", "Files opened:"), opened);
    if wrong > 0 {
        println!("{} {}", wrong, tr("fajlova ne prima tu lozinku.", "files do not take that passphrase."));
    }
}

// -------------------------------------------------------------- VIDEO

struct Video {
    kind: &'static str,
    ms: u64,
    w: u32,
    h: u32,
    codecs: [[u8; 16]; 4],
    nc: usize,
}

impl Video {
    fn codec(&mut self, c: &[u8]) {
        if self.nc < 4 {
            let n = c.len().min(16);
            self.codecs[self.nc][..n].copy_from_slice(&c[..n]);
            self.nc += 1;
        }
    }
}

fn be32(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map_or(0, |x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]))
}

fn le32(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]))
}

/// The MP4 and MOV boxes in `b` (moov, trak, mdia, minf, stbl descend).
fn mp4_walk(b: &[u8], v: &mut Video, depth: u8) {
    let mut at = 0;
    while at + 8 <= b.len() && depth < 8 {
        let size = be32(b, at) as usize;
        let kind = &b[at + 4..at + 8];
        let size = if size == 0 { b.len() - at } else { size };
        if size < 8 {
            break;
        }
        let end = (at + size).min(b.len());
        let body = &b[at + 8..end];
        match kind {
            b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" => mp4_walk(body, v, depth + 1),
            b"mvhd" => {
                let (scale, dur) = if body.first() == Some(&1) {
                    let d = body
                        .get(24..32)
                        .map_or(0, |x| u64::from_be_bytes([x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]]));
                    (be32(body, 20), d)
                } else {
                    (be32(body, 12), be32(body, 16) as u64)
                };
                if scale > 0 {
                    v.ms = dur * 1000 / scale as u64;
                }
            }
            b"tkhd" if body.len() >= 8 => {
                let w = be32(body, body.len() - 8) >> 16;
                let h = be32(body, body.len() - 4) >> 16;
                if w > 0 && h > 0 {
                    v.w = w;
                    v.h = h;
                }
            }
            b"stsd" if body.len() >= 16 => v.codec(&body[12..16]),
            _ => {}
        }
        at += size;
    }
}

/// An EBML number: (value, its length); `mask` keeps the length bits for
/// IDs and drops them for sizes.
fn vint(b: &[u8], at: usize, keep: bool) -> Option<(u64, usize)> {
    let first = *b.get(at)?;
    let len = first.leading_zeros() as usize + 1;
    if len > 8 || at + len > b.len() {
        return None;
    }
    let mut v = if keep { first as u64 } else { (first as u64) & (0xFF >> len) };
    for i in 1..len {
        v = v << 8 | b[at + i] as u64;
    }
    Some((v, len))
}

fn mkv_walk(b: &[u8], v: &mut Video, scale: &mut u64, dur: &mut f64, depth: u8) {
    let mut at = 0;
    while at < b.len() && depth < 6 {
        let Some((id, il)) = vint(b, at, true) else { break };
        let Some((size, sl)) = vint(b, at + il, false) else { break };
        let start = at + il + sl;
        let unknown = size == (1u64 << (7 * sl)) - 1;
        let end = if unknown { b.len() } else { (start + size as usize).min(b.len()) };
        let body = &b[start.min(b.len())..end];
        match id {
            0x1853_8067 | 0x1549_A966 | 0x1654_AE6B | 0xAE | 0xE0 => mkv_walk(body, v, scale, dur, depth + 1),
            0x2A_D7B1 => *scale = body.iter().fold(0u64, |a, &x| a << 8 | x as u64),
            0x4489 if body.len() == 8 => *dur = f64::from_bits(u64::from_be_bytes(body.try_into().unwrap_or([0; 8]))),
            0x4489 if body.len() == 4 => {
                *dur = f32::from_bits(u32::from_be_bytes(body.try_into().unwrap_or([0; 4]))) as f64
            }
            0x86 => v.codec(body),
            0xB0 => v.w = body.iter().fold(0u32, |a, &x| a << 8 | x as u32),
            0xBA => v.h = body.iter().fold(0u32, |a, &x| a << 8 | x as u32),
            0x1F43_B675 => break,
            _ => {}
        }
        at = end;
    }
}

/// A video file's container, length in ms, width and height (NeoFilm's
/// bin, step 1092); None when it cannot be read or is not a video.
pub fn video_length(shell: &Shell, file: &str) -> Option<(&'static str, u64, u32, u32)> {
    let v = probe(shell, file)?;
    (v.kind != "?").then_some((v.kind, v.ms, v.w, v.h))
}

fn probe(shell: &Shell, file: &str) -> Option<Video> {
    let f = shell.open(file)?;
    let size = neo_rt::file_size(f).unwrap_or(0);
    let b = big();
    let mut got = neo_rt::read(f, b, 0).unwrap_or(0).min(b.len());
    let mut v = Video { kind: "?", ms: 0, w: 0, h: 0, codecs: [[0; 16]; 4], nc: 0 };
    if got >= 12 && &b[4..8] == b"ftyp" {
        v.kind = if &b[8..10] == b"qt" { "MOV" } else { "MP4" };
        // The moov box may be at the end: walk the top boxes by their sizes.
        let mut at = 0u64;
        while at + 8 <= size {
            let mut head = [0u8; 16];
            let _ = neo_rt::read(f, &mut head, at);
            let s = be32(&head, 0) as u64;
            if &head[4..8] == b"moov" {
                got = neo_rt::read(f, b, at).unwrap_or(0).min(b.len());
                mp4_walk(&b[..got], &mut v, 0);
                break;
            }
            if s < 8 {
                break;
            }
            at += s;
        }
    } else if got >= 4 && b[..4] == [0x1A, 0x45, 0xDF, 0xA3] {
        v.kind =
            if contains_ci(core::str::from_utf8(&b[..64.min(got)]).unwrap_or("webm"), "webm") { "WebM" } else { "MKV" };
        let (mut scale, mut dur) = (1_000_000u64, 0f64);
        mkv_walk(&b[..got], &mut v, &mut scale, &mut dur, 0);
        v.ms = (dur * scale as f64 / 1_000_000.0) as u64;
    } else if got >= 64 && &b[..4] == b"RIFF" && &b[8..12] == b"AVI " {
        v.kind = "AVI";
        if let Some(k) = b[..got].windows(4).position(|w| w == b"avih") {
            let us = le32(b, k + 8) as u64;
            let frames = le32(b, k + 24) as u64;
            v.ms = us * frames / 1000;
            v.w = le32(b, k + 40);
            v.h = le32(b, k + 44);
        }
        if let Some(k) = b[..got].windows(4).position(|w| w == b"strf") {
            if let Some(c) = b.get(k + 24..k + 28) {
                let mut cc = [0u8; 4];
                cc.copy_from_slice(c);
                v.codec(&cc);
            }
        }
    }
    let _ = neo_rt::close(f);
    Some(v)
}

fn video_info(shell: &Shell, file: &str) {
    let Some(v) = probe(shell, file) else {
        crate::no_file(file);
        return;
    };
    let size = shell.open(file).map_or(0, |f| {
        let s = neo_rt::file_size(f).unwrap_or(0);
        let _ = neo_rt::close(f);
        s
    });
    if v.kind == "?" {
        println!("{}: {}", file, tr("nije MP4, MOV, MKV, WebM ni AVI.", "is not MP4, MOV, MKV, WebM or AVI."));
        return;
    }
    println!("{}: {} ({} KB)", file, v.kind, size / 1024);
    let s = v.ms / 1000;
    println!("  {} {}:{:02}:{:02}", tr("Trajanje:", "Length:"), s / 3600, s / 60 % 60, s % 60);
    if v.w > 0 {
        println!("  {} {} x {}", tr("Slika:", "Picture:"), v.w, v.h);
    }
    for c in v.codecs.iter().take(v.nc) {
        let n = c.iter().position(|&x| x == 0).unwrap_or(16);
        println!("  {} {}", tr("Kodek:", "Codec:"), core::str::from_utf8(&c[..n]).unwrap_or("?"));
    }
}

fn video_engine() {
    let (id, name, _) = crate::effects_card();
    let vendor = id >> 16;
    let (engine, sr, en) = match vendor {
        0x8086 => ("oneVPL / VA-API", "Intel: dekodira i kodira grafika", "Intel: the graphics decodes and encodes"),
        0x1002 => ("VA-API (radeonsi)", "AMD: dekodira i kodira grafika", "AMD: the graphics decodes and encodes"),
        0x10DE => ("NVDEC / NVENC", "NVIDIA: dekodira i kodira grafika", "NVIDIA: the graphics decodes and encodes"),
        _ => ("FFmpeg", "procesor radi sve", "the processor does it all"),
    };
    println!("{} {} {:04x}:{:04x}", tr("Kartica:", "Card:"), name, vendor, id & 0xFFFF);
    println!("{} {} ({})", tr("Video motor:", "Video engine:"), engine, tr(sr, en));
    println!(
        "{}",
        tr(
            "Do drajvera za grafiku (koraci 333-336) i Linux kutije sve radi procesor; motor se tada bira sam.",
            "Until the graphics drivers (steps 333-336) and the Linux box the processor does it; the engine is then chosen by itself."
        )
    );
}

pub fn video(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    if word_is(w, &["info", "o"]) && !rest.is_empty() {
        video_info(shell, rest);
    } else if word_is(w, &["engine", "motor"]) {
        video_engine();
    } else if word_is(w, &["presets", "izvoz"]) {
        println!("{}", tr("Tri izvoza NeoFilm-a (korak 289):", "NeoFilm's three exports (step 289):"));
        println!("  Master   FFV1 + FLAC, MKV  {}", tr("(za čuvanje, bez gubitka)", "(to keep, lossless)"));
        println!("  Proxy    ProRes / DNxHR    {}", tr("(za lako sečenje)", "(for easy cutting)"));
        println!("  Deliver  AV1 + Opus, MP4   {}", tr("(za slanje i web)", "(to send and for the web)"));
    } else {
        println!("VIDEO INFO <{}> | ENGINE | PRESETS", tr("fajl", "file"));
    }
}

// ------------------------------------------------------------ CONVERT

fn with_ext(out: &mut crate::Txt, file: &str, ext: &str) {
    let base = file.rsplit_once('.').map_or(file, |(b, e)| if e.contains('/') { file } else { b });
    out.push(base);
    out.push(".");
    out.push(ext);
}

pub fn convert(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace().filter(|x| !word_is(x, &["to", "u"]));
    let (file, kind) = (w.next(), w.next());
    if let (Some(file), None) = (file, kind) {
        // Step 1338, first part: *Convert to…*, the targets for this file.
        let ext = file.rsplit_once('.').map_or("", |(_, e)| e);
        let list: &[(&str, &str, &str)] = if word_is(ext, &["txt", "md"]) {
            &[
                ("CYR", "ćirilica", "Cyrillic"),
                ("LAT", "latinica", "Latin"),
                ("TXT", "bez Markdown-a", "without Markdown"),
                ("HTML", "veb strana", "a web page"),
                ("DOCX", "Word dokument", "a Word document"),
                ("ODT", "LibreOffice dokument", "a LibreOffice document"),
            ]
        } else if word_is(ext, &["docx", "odt"]) {
            // Step 766: through Quill's own neo-office.library.
            &[
                ("MD", "Markdown za Pero", "Markdown for Quill"),
                ("TXT", "običan tekst", "plain text"),
                ("HTML", "veb strana", "a web page"),
                ("DOCX", "Word dokument", "a Word document"),
                ("ODT", "LibreOffice dokument", "a LibreOffice document"),
                ("CYR", "ćirilica", "Cyrillic"),
                ("LAT", "latinica", "Latin"),
            ]
        } else if word_is(ext, &["csv"]) {
            &[("TSV", "tabovi", "tabs"), ("CYR", "ćirilica", "Cyrillic"), ("LAT", "latinica", "Latin")]
        } else if word_is(ext, &["tsv"]) {
            &[("CSV", "zarezi", "commas")]
        } else {
            &[]
        };
        if list.is_empty() {
            println!(
                "{} .{}; {}",
                tr("Još nema pretvaranja za", "No conversion yet for"),
                ext,
                tr("PDF i ostalo stiže sa LibreOffice-om (1338).", "PDF and the rest come with LibreOffice (1338).")
            );
        } else {
            println!("{} {}:", tr("Pretvori", "Convert"), file);
            for (k, sr, en) in list.iter() {
                println!("  CONVERT {} TO {:<4} {}", file, k, tr(sr, en));
            }
        }
        return;
    }
    let (Some(file), Some(kind)) = (file, kind) else {
        println!("CONVERT <{}> TO CYR|LAT|TSV|CSV|TXT|HTML|MD|DOCX|ODT|RTF", tr("fajl", "file"));
        println!(
            "{}",
            tr(
                "Slike i zvuk: TALAS SAVE, GRAB; video kroz NeoFilm u Linux kutiji.",
                "Pictures and sound: WAVE SAVE, GRAB; video through NeoFilm in the Linux box."
            )
        );
        return;
    };
    // Step 766: a DOCX or ODT is Markdown from here on.
    let office = crate::office::known(shell, file).is_some();
    let n = if office {
        let Some(n) = crate::office::read_md(shell, file, big()) else { return };
        n
    } else {
        let Some(n) = shell.read_all(file, big()) else {
            crate::no_file(file);
            return;
        };
        n
    };
    let src = core::str::from_utf8(&big()[..n]).unwrap_or("");
    if word_is(kind, &["docx", "odt", "word", "libreoffice", "rtf"]) {
        let ext = match () {
            _ if word_is(kind, &["odt", "libreoffice"]) => "odt",
            _ if word_is(kind, &["rtf"]) => "rtf",
            _ => "docx",
        };
        let mut name = crate::Txt::new();
        with_ext(&mut name, file, ext);
        if name.as_str().eq_ignore_ascii_case(file) {
            println!("CONVERT: {} {}", file, tr("je već te vrste.", "is that kind already."));
            return;
        }
        if crate::office::write_md(shell, name.as_str(), src.as_bytes()) {
            println!("{} {}", tr("Pretvoreno:", "Converted:"), name.as_str());
            let mut note = crate::Txt::new();
            note.push(tr("Pretvoreno: ", "Converted: ").as_str());
            note.push(name.as_str());
            let _ = neo_rt::notify(note.as_str(), 1);
        }
        return;
    }
    static mut OUT: [u8; 98304] = [0; 98304];
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    let mut name = crate::Txt::new();
    let m = if word_is(kind, &["cyr", "cir", "cirilica", "ćirilica"]) {
        with_ext(&mut name, file, "cir.txt");
        crate::clip::to_cyrillic(src, out)
    } else if word_is(kind, &["lat", "latinica"]) {
        with_ext(&mut name, file, "lat.txt");
        crate::clip::to_latin(src, out)
    } else if word_is(kind, &["tsv", "csv"]) {
        let to_tsv = word_is(kind, &["tsv"]);
        with_ext(&mut name, file, if to_tsv { "tsv" } else { "csv" });
        let (from, to) = if to_tsv { (*b";,", b'\t') } else { (*b"\t\t", b';') };
        let mut k = 0;
        for &c in src.as_bytes() {
            if k < out.len() {
                out[k] = if c == from[0] || c == from[1] { to } else { c };
                k += 1;
            }
        }
        k
    } else if word_is(kind, &["html", "web"]) {
        // Step 1338: Markdown to one HTML page (headings, lists, quotes,
        // paragraphs, bold, italic, code and links), UTF-8 kept.
        with_ext(&mut name, file, "html");
        md_to_html(src, out)
    } else if word_is(kind, &["md", "markdown"]) && office {
        with_ext(&mut name, file, "md");
        let m = src.len().min(out.len());
        out[..m].copy_from_slice(&src.as_bytes()[..m]);
        m
    } else if word_is(kind, &["txt", "tekst"]) {
        // Markdown to plain text: marks off, words stay.
        with_ext(&mut name, file, "txt");
        let mut k = 0;
        for line in src.lines() {
            let l = line.trim_start_matches(['#', '>', ' ']).trim_start_matches("- ");
            for &c in l.as_bytes() {
                if !matches!(c, b'*' | b'`' | b'_') && k < out.len() {
                    out[k] = c;
                    k += 1;
                }
            }
            if k < out.len() {
                out[k] = b'\n';
                k += 1;
            }
        }
        k
    } else {
        println!(
            "CONVERT: {} {}",
            kind,
            tr(
                "nije vrsta koju znam (CYR, LAT, TSV, CSV, TXT, HTML, MD, DOCX, ODT).",
                "is not a kind I know (CYR, LAT, TSV, CSV, TXT, HTML, MD, DOCX, ODT)."
            )
        );
        return;
    };
    if shell.put(name.as_str(), &out[..m]) {
        println!("{} {}", tr("Pretvoreno:", "Converted:"), name.as_str());
        let mut note = crate::Txt::new();
        note.push(tr("Pretvoreno: ", "Converted: ").as_str());
        note.push(name.as_str());
        let _ = neo_rt::notify(note.as_str(), 1);
    }
}

/// Markdown to HTML for CONVERT TO HTML; returns the bytes written.
fn md_to_html(src: &str, out: &mut [u8]) -> usize {
    struct W<'a> {
        b: &'a mut [u8],
        n: usize,
    }
    impl W<'_> {
        fn s(&mut self, t: &str) {
            for &c in t.as_bytes() {
                if self.n < self.b.len() {
                    self.b[self.n] = c;
                    self.n += 1;
                }
            }
        }
        /// Inline marks: **bold**, *italic*, `code`, [text](link).
        fn inline(&mut self, t: &str) {
            let (mut bold, mut em, mut code) = (false, false, false);
            let mut rest = t;
            while let Some(c) = rest.chars().next() {
                if code && c != '`' {
                    self.esc(c);
                    rest = &rest[c.len_utf8()..];
                    continue;
                }
                if let Some(r) = rest.strip_prefix("**") {
                    self.s(if bold { "</strong>" } else { "<strong>" });
                    bold = !bold;
                    rest = r;
                } else if c == '*' || c == '_' {
                    self.s(if em { "</em>" } else { "<em>" });
                    em = !em;
                    rest = &rest[1..];
                } else if c == '`' {
                    self.s(if code { "</code>" } else { "<code>" });
                    code = !code;
                    rest = &rest[1..];
                } else if let Some((text, after)) =
                    rest.strip_prefix('[').and_then(|r| r.split_once("](")).filter(|(t, _)| !t.contains(']'))
                {
                    let (link, tail) = after.split_once(')').unwrap_or((after, ""));
                    self.s("<a href=\"");
                    link.chars().for_each(|c| self.esc(c));
                    self.s("\">");
                    text.chars().for_each(|c| self.esc(c));
                    self.s("</a>");
                    rest = tail;
                } else {
                    self.esc(c);
                    rest = &rest[c.len_utf8()..];
                }
            }
            for (on, close) in [(code, "</code>"), (em, "</em>"), (bold, "</strong>")] {
                if on {
                    self.s(close);
                }
            }
        }
        fn esc(&mut self, c: char) {
            match c {
                '<' => self.s("&lt;"),
                '>' => self.s("&gt;"),
                '&' => self.s("&amp;"),
                '"' => self.s("&quot;"),
                _ => {
                    let mut b = [0u8; 4];
                    self.s(c.encode_utf8(&mut b));
                }
            }
        }
    }
    let mut w = W { b: out, n: 0 };
    let title = src.lines().find_map(|l| l.strip_prefix("# ")).unwrap_or("Neo");
    w.s("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>");
    title.chars().for_each(|c| w.esc(c));
    w.s("</title></head>\n<body>\n");
    let (mut list, mut para) = (false, false);
    for line in src.lines() {
        let t = line.trim_end();
        let item = t.strip_prefix("- ").or_else(|| t.strip_prefix("* "));
        if list && item.is_none() {
            w.s("</ul>\n");
            list = false;
        }
        let level = t.bytes().take_while(|&b| b == b'#').count();
        if t.is_empty() || (1..=6).contains(&level) || item.is_some() || t.starts_with('>') {
            if para {
                w.s("</p>\n");
                para = false;
            }
        }
        if t.is_empty() {
            continue;
        }
        if (1..=6).contains(&level) && t.as_bytes().get(level) == Some(&b' ') {
            let h = [b'0' + level as u8];
            let h = core::str::from_utf8(&h).unwrap_or("1");
            w.s("<h");
            w.s(h);
            w.s(">");
            w.inline(t[level + 1..].trim());
            w.s("</h");
            w.s(h);
            w.s(">\n");
        } else if let Some(i) = item {
            if !list {
                w.s("<ul>\n");
                list = true;
            }
            w.s("<li>");
            w.inline(i);
            w.s("</li>\n");
        } else if let Some(q) = t.strip_prefix('>') {
            w.s("<blockquote>");
            w.inline(q.trim());
            w.s("</blockquote>\n");
        } else {
            if !para {
                w.s("<p>");
                para = true;
            } else {
                w.s("\n");
            }
            w.inline(t);
        }
    }
    if para {
        w.s("</p>\n");
    }
    if list {
        w.s("</ul>\n");
    }
    w.s("</body></html>\n");
    w.n
}

// ---------------------------------------------------------- AMIGA ROMS

pub fn amiga(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    if !word_is(w, &["roms", "rom"]) {
        println!("AMIGA ROMS [{}:]", tr("disk", "volume"));
        return;
    }
    let vols: &[&str] =
        if rest.is_empty() { &["DH0:", "USB0:", "USB1:", "DH1:"] } else { core::slice::from_ref(&rest) };
    let mut found = 0;
    for vol in vols {
        let mut names = [[0u8; 64]; 32];
        let mut lens = [0usize; 32];
        let mut n = 0;
        crate::bridges::each_file(shell, vol, &mut |f| {
            let l = f.as_bytes();
            let rom = l.len() > 4 && (l[l.len() - 4..].eq_ignore_ascii_case(b".rom") || contains_ci(f, "kick"));
            if rom && n < 32 && f.len() <= 64 {
                names[n][..f.len()].copy_from_slice(l);
                lens[n] = f.len();
                n += 1;
            }
        });
        for k in 0..n {
            let f = core::str::from_utf8(&names[k][..lens[k]]).unwrap_or("");
            let mut full = crate::Txt::new();
            full.push(vol);
            full.push(f);
            let Some(h) = shell.open(full.as_str()) else { continue };
            let size = neo_rt::file_size(h).unwrap_or(0);
            let mut head = [0u8; 16];
            let _ = neo_rt::read(h, &mut head, 0);
            let _ = neo_rt::close(h);
            let magic = u16::from_be_bytes([head[0], head[1]]);
            let (ver, rev) = (u16::from_be_bytes([head[12], head[13]]), u16::from_be_bytes([head[14], head[15]]));
            let what = if &head[..11] == b"AMIROMTYPE1" {
                tr("šifrovan (Amiga Forever, treba rom.key)", "encrypted (Amiga Forever, needs rom.key)")
            } else if magic == 0x1111 || magic == 0x1114 {
                match ver {
                    33 => tr("Kickstart 1.2", "Kickstart 1.2"),
                    34 => tr("Kickstart 1.3", "Kickstart 1.3"),
                    37 => tr("Kickstart 2.04", "Kickstart 2.04"),
                    39 => tr("Kickstart 3.0", "Kickstart 3.0"),
                    40 => tr("Kickstart 3.1", "Kickstart 3.1"),
                    45..=47 => tr("Kickstart 3.1.4 / 3.2", "Kickstart 3.1.4 / 3.2"),
                    _ => tr("Kickstart ili AROS ROM", "Kickstart or AROS ROM"),
                }
            } else {
                tr("ne liči na Kickstart", "does not look like a Kickstart")
            };
            println!("  {} ({} KB): {} ({}.{})", full.as_str(), size / 1024, what, ver, rev);
            found += 1;
        }
    }
    if found == 0 {
        println!(
            "{}",
            tr(
                "Nema Kickstart ROM-ova. AROS ROM je slobodan i stiže iz Riznice (grupa retro); Amiga Forever ima prave.",
                "No Kickstart ROMs. The AROS ROM is free and comes from the Treasury (group retro); Amiga Forever has the real ones."
            )
        );
    }
}

// ------------------------------------------------------------- PATHBAR

pub fn pathbar(shell: &Shell, arg: &str) {
    let p = arg.trim();
    if p.is_empty() || !p.contains(':') {
        println!("PATHBAR <{}:{}/{}>", tr("disk", "volume"), tr("folder", "folder"), tr("fajl", "file"));
        return;
    }
    let (vol, path) = p.split_once(':').unwrap_or((p, ""));
    print!("{}:", vol);
    for part in path.split('/').filter(|s| !s.is_empty()) {
        print!(" › {}", part);
    }
    println!();
    // The neighbours of each part: the other files and folders beside it.
    let Some((v, _)) = shell.resolve(p) else { return };
    let dir = VOLUMES[v].1;
    let mut here = crate::Txt::new();
    for part in path.split('/').filter(|s| !s.is_empty()) {
        let mut line = crate::Txt::new();
        let mut shown = 0;
        let mut name = [0u8; 100];
        let mut index = 0;
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            let f = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
            let Some(rest) = f.strip_prefix(here.as_str()) else { continue };
            let seg = rest.split('/').next().unwrap_or("");
            let folder = rest.len() > seg.len();
            if seg.is_empty() || seg == part || shown >= 8 {
                continue;
            }
            // A folder shows once, with a slash.
            let mut tag = crate::Txt::new();
            tag.push(seg);
            if folder {
                tag.push("/");
            }
            let already = line.as_str().split(", ").any(|x| x == tag.as_str());
            if !already {
                if shown > 0 {
                    line.push(", ");
                }
                line.push(tag.as_str());
                shown += 1;
            }
        }
        if shown > 0 {
            println!("  {} {}: {}", tr("pored", "beside"), part, line.as_str());
        }
        here.push(part);
        here.push("/");
    }
}

// -------------------------------------------------------------- ONEJOB

pub fn onejob_on() -> bool {
    now_text(b"onejob") == "on"
}

/// A wizard's heading: in One job, large and alone in a frame.
pub fn heading(text: &str) {
    if !onejob_on() {
        println!("{}", text);
        return;
    }
    let n = text.chars().count() + 4;
    print!("+");
    for _ in 0..n {
        print!("=");
    }
    println!("+");
    println!("|  {}  |", text);
    print!("+");
    for _ in 0..n {
        print!("=");
    }
    println!("+");
}

pub fn onejob(arg: &str) {
    let (w, _) = first(arg);
    if word_is(w, &["on", "off"]) {
        let on = w.eq_ignore_ascii_case("on");
        keep("onejob", if on { "on" } else { "off" });
        println!(
            "{} {}",
            tr("Jedan posao:", "One job:"),
            if on {
                tr("uključen (krupan naslov, jedno glavno dugme)", "on (one large heading, one main button)")
            } else {
                tr("isključen", "off")
            }
        );
        return;
    }
    heading(tr("Jedan posao", "One job").as_str());
    println!("{} {}", tr("Sada:", "Now:"), if onejob_on() { "on" } else { "off" });
    println!("ONEJOB ON|OFF");
}
