//! Neo awards in Neo DOS (step 1379, docs/ACHIEVEMENTS.md): `TROPHY`,
//! SR `ODLICJA`, on neo-trophy.library.
//!
//! Every award is an icon, a name and one short line that Dijana says.
//! What you earned is one text file, `DH0:trophies/earned.txt` (TROPHIES:
//! until the assign is written), so every backup carries it; your own
//! awards for your own Neo BASIC games are lines in
//! `DH0:trophies/own.txt`.
//!
//! - `TROPHY` / `TROPHY LIST`: what you earned (new ones marked), the
//!   count per tier, and what is still to earn with its hint (a secret
//!   one is a question mark).
//! - `TROPHY SAY <id>`: Dijana says the award's line on the desk.
//! - `TROPHY MODE OFF|QUIET|FULL` (SR `ISKLJUCENO|TIHO|PUNO`): the one
//!   switch; Quiet (the default) shows a card at most once an hour, Full
//!   every time; in Focus or *Do not disturb* the card waits.
//! - `TROPHY UNLOCK <id>`: one of your own awards (a built-in one is only
//!   earned in its game, never typed).
//! - `TROPHY EXPORT [TO] <file>`, `TROPHY IMPORT <file>`: moved to another
//!   PC or a reinstalled Neo; what comes in is marked *brought*.
//! - `TROPHY CHECK <file>`: whether a file of own awards is right.
//! - `TROPHY OPTIONS`: Prefs › User and profiles on the desk.
//!
//! Neo BASIC: `TROPHY UNLOCK "moja.prva"`, `TROPHY LIST`.
//!
//! Inspired by: Xbox 360 achievements (Microsoft, 2005), PlayStation
//! trophies (Sony, 2008), Steam achievements (Valve, 2007), Workbench's
//! plain text prefs files (AmigaOS 2.0, 1990).

use crate::{local_time, setenv, tr, var_text, Shell, Txt, DH0, VOLUMES};
use neo_rt::println;
use neo_trophy::{Card, Ledger, Mode, Tier, DAY_ONE};

const FILE: &str = "trophies/earned.txt";
const OWN: &str = "trophies/own.txt";
const SIZE: usize = 8 * 1024;
static mut BUF: [u8; SIZE] = [0; SIZE];
static mut OWN_BUF: [u8; SIZE] = [0; SIZE];
static mut LEDGER: Ledger = Ledger::new();
/// When the last card was shown (seconds since 1970), for the hour rule.
static mut LAST_CARD: u64 = 0;

fn ledger() -> &'static mut Ledger {
    // Only the one thread of Neo DOS uses it.
    unsafe { &mut *core::ptr::addr_of_mut!(LEDGER) }
}

fn read_into(dir: neo_rt::Handle, path: &str, buf: &'static mut [u8; SIZE]) -> &'static str {
    let mut n = 0;
    if let Ok(h) = neo_rt::open(dir, path) {
        while n < SIZE {
            match neo_rt::read(h, &mut buf[n..], n as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        let _ = neo_rt::close(h);
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// The ledger from the disk, fresh.
fn load() -> &'static mut Ledger {
    let text = read_into(VOLUMES[DH0].1, FILE, unsafe { &mut *core::ptr::addr_of_mut!(BUF) });
    *ledger() = Ledger::parse(text);
    ledger()
}

fn own_file() -> &'static str {
    read_into(VOLUMES[DH0].1, OWN, unsafe { &mut *core::ptr::addr_of_mut!(OWN_BUF) })
}

fn save() -> bool {
    let mut out = [0u8; SIZE + 64];
    out[..FILE.len()].copy_from_slice(FILE.as_bytes());
    let n = ledger().write(&mut out[FILE.len()..]);
    match neo_rt::put(VOLUMES[DH0].1, &out[..FILE.len() + n], FILE.len()) {
        Ok(_) => true,
        Err(e) => {
            Shell::say_write_error("DH0:trophies/earned.txt", e);
            false
        }
    }
}

/// The switch, from ENVARC:trophymode (Quiet when not set).
pub fn mode() -> Mode {
    var_text("trophymode").and_then(Mode::parse).unwrap_or(Mode::Quiet)
}

/// Tells the desk the switch (from SETENV, so at start too).
pub fn apply_env(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("trophymode") {
        let m = Mode::parse(text).unwrap_or(Mode::Quiet);
        neo_rt::tell_desk(neo_rt::TROPHY, 0, m.number());
    }
}

fn tier_of(id: &str) -> Tier {
    match neo_trophy::find(id) {
        Some((_, a)) => a.tier,
        None => neo_trophy::own_in(own_file(), id).map_or(Tier::Bronze, |o| o.tier),
    }
}

/// Gives an award earned in a game or a program: kept, then its card
/// (or it waits). True when it was new.
pub fn give(id: &str) -> bool {
    let m = mode();
    if m == Mode::Off {
        return false;
    }
    let l = load();
    let now = neo_rt::clock();
    if !l.earn(id, now) {
        return false;
    }
    let held = crate::puma::quiet() || crate::modes::focus_on();
    let last = unsafe { LAST_CARD };
    let card = neo_trophy::card(m, last, now, held);
    if card == Card::Show {
        l.seen(id);
        unsafe { LAST_CARD = now };
    }
    save();
    say_earned(id, card);
    if card == Card::Show {
        match neo_trophy::find(id) {
            Some((k, _)) => {
                neo_rt::tell_desk(neo_rt::TROPHY, 1, k as u64);
            }
            None => {
                if let Some(o) = neo_trophy::own_in(own_file(), id) {
                    let mut t = Txt::new();
                    t.push(tr(o.name.0, o.name.1).as_str());
                    t.push(": ");
                    t.push(tr(o.line.0, o.line.1).as_str());
                    neo_rt::notify(t.as_str(), 1);
                }
            }
        }
        if m == Mode::Full {
            crate::soundfont::moment("done");
        }
    }
    // Champion of Day One comes by itself when the rest is in.
    if ledger().champion_due() {
        give(DAY_ONE[neo_trophy::CHAMPION].id);
    }
    true
}

fn say_earned(id: &str, card: Card) {
    let (name, line, tier) = match neo_trophy::find(id) {
        Some((_, a)) => (a.name, a.line, a.tier),
        None => match neo_trophy::own_in(own_file(), id) {
            // Own texts are not 'static: say them here.
            Some(o) => {
                println!(
                    "{} {} ({}): {}",
                    tr("Odličje:", "Award:"),
                    tr(o.name.0, o.name.1),
                    tr(o.tier.name().0, o.tier.name().1),
                    tr(o.line.0, o.line.1)
                );
                return;
            }
            None => ((id, id), ("", ""), Tier::Bronze),
        },
    };
    println!(
        "{} {} ({}): {}",
        tr("Odličje:", "Award:"),
        tr(name.0, name.1),
        tr(tier.name().0, tier.name().1),
        tr(line.0, line.1)
    );
    if card == Card::Wait {
        println!(
            "{}",
            tr(
                "  (kartica čeka: Fokus, Ne uznemiravaj ili je jedna već bila u ovom satu; TROPHY je pokazuje)",
                "  (its card waits: Focus, Do not disturb or one was shown this hour; TROPHY shows it)"
            )
        );
    }
}

fn date(at: u64) -> Txt {
    let (y, m, d, _, _, _) = crate::from_unix(local_time(at));
    let mut t = Txt::new();
    let mut b = [0u8; 20];
    t.push(neo_trophy::fmt_u64(d, &mut b));
    t.push(".");
    t.push(neo_trophy::fmt_u64(m, &mut b));
    t.push(".");
    t.push(neo_trophy::fmt_u64(y, &mut b));
    t.push(".");
    t
}

fn list() {
    let l = load();
    let own = own_file();
    let tiers = l.per_tier(tier_of);
    println!(
        "{} {}: {} {}, {} {}, {} {}, {} {}  ({}: {})",
        tr("Neo odličja", "Neo awards"),
        tr("(TROPHY MODE)", "(TROPHY MODE)"),
        tiers[0],
        tr("bronza", "bronze"),
        tiers[1],
        tr("srebro", "silver"),
        tiers[2],
        tr("zlato", "gold"),
        tiers[3],
        tr("platina", "platinum"),
        tr("prekidač", "switch"),
        tr(mode().name().0, mode().name().1)
    );
    println!("{}", tr("Arena 22: Prvi dan", "Arena 22: Day One"));
    for a in DAY_ONE.iter() {
        match l.get(a.id) {
            Some(e) => println!(
                "  [{}] {} ({}, {}, {}){}  {}",
                mark(a.tier),
                tr(a.name.0, a.name.1),
                date(e.at),
                if e.brought {
                    tr("doneto sa drugog računara", "brought from another PC")
                } else {
                    tr("zarađeno ovde", "earned here")
                },
                a.id,
                if e.new { tr(" NOVO", " NEW") } else { tr("", "") },
                tr(a.line.0, a.line.1)
            ),
            None if a.hidden => println!("  [ ? ] {}", tr("Tajna. Istražuj dalje.", "A secret, keep exploring.")),
            None => println!(
                "  [ . ] {} ({})  {}",
                tr(a.name.0, a.name.1),
                tr(a.tier.name().0, a.tier.name().1),
                tr(a.hint.0, a.hint.1)
            ),
        }
    }
    let mut any_own = false;
    for o in own.lines().filter_map(|x| neo_trophy::parse_own(x).ok()) {
        if !any_own {
            println!("{}", tr("Tvoja odličja (DH0:trophies/own.txt)", "Your own awards (DH0:trophies/own.txt)"));
            any_own = true;
        }
        match l.get(o.id) {
            Some(e) => println!(
                "  [{}] {} ({}, {})  {}",
                mark(o.tier),
                tr(o.name.0, o.name.1),
                date(e.at),
                o.id,
                tr(o.line.0, o.line.1)
            ),
            None => println!("  [ . ] {} ({})  {}", tr(o.name.0, o.name.1), o.id, tr(o.hint.0, o.hint.1)),
        }
    }
    if l.new_count() > 0 {
        l.mark_seen();
        save();
    }
}

fn mark(t: Tier) -> &'static str {
    match t {
        Tier::Bronze => "B",
        Tier::Silver => "S",
        Tier::Gold => "Z",
        Tier::Platinum => "P",
    }
}

fn read_file(shell: &Shell, file: &str) -> Option<&'static str> {
    let (v, path) = shell.resolve(file)?;
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(OWN_BUF) };
    let mut n = 0;
    let h = neo_rt::open(VOLUMES[v].1, path).ok()?;
    while n < SIZE {
        match neo_rt::read(h, &mut buf[n..], n as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => n += k,
        }
    }
    let _ = neo_rt::close(h);
    core::str::from_utf8(&buf[..n]).ok()
}

/// TROPHY [LIST | SAY id | MODE m | UNLOCK id | EXPORT [TO] file |
/// IMPORT file | CHECK file | OPTIONS].
pub fn command(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg, ""));
    let is = |en: &str, sr: &str| first.eq_ignore_ascii_case(en) || first.eq_ignore_ascii_case(sr);
    if arg.is_empty() || is("list", "lista") || is("show", "prikazi") {
        list();
        if is("show", "prikazi") {
            // The cabinet's window comes with step 1380; Dijana says the
            // newest award's line now.
            if let Some(k) = load().entries().iter().rev().find_map(|e| neo_trophy::find(e.id()).map(|(k, _)| k)) {
                neo_rt::tell_desk(neo_rt::TROPHY, 2, k as u64);
            }
        }
        return;
    }
    if is("say", "reci") {
        match neo_trophy::find(rest) {
            Some((k, a)) if load().has(a.id) || !a.hidden => {
                println!("Dijana: {}", tr(a.line.0, a.line.1));
                neo_rt::tell_desk(neo_rt::TROPHY, 2, k as u64);
            }
            Some(_) => println!("Dijana: {}", tr("Tajna. Istražuj dalje.", "A secret, keep exploring.")),
            None => println!("TROPHY SAY <id>  (TROPHY LIST {})", tr("ih nabraja", "lists them")),
        }
        return;
    }
    if is("mode", "rezim") {
        let Some(m) = Mode::parse(rest) else {
            println!("TROPHY MODE OFF|QUIET|FULL  ({}: ISKLJUCENO|TIHO|PUNO)", tr("srpski", "Serbian"));
            return;
        };
        let mut line = Txt::new();
        line.push("save trophymode ");
        line.push(m.word());
        setenv(line.as_str());
        println!(
            "{} {}",
            tr("Odličja:", "Awards:"),
            match m {
                Mode::Off =>
                    tr("isključena, ništa se ne čuva i ništa se ne pokazuje.", "off, nothing is kept or shown."),
                Mode::Quiet => tr(
                    "tiho, kartica najviše jednom na sat, bez zvuka.",
                    "quiet, a card at most once an hour, no sound."
                ),
                Mode::Full =>
                    tr("puno, kartica za svako odličje, sa zvukom.", "full, a card for every award, with its sound."),
            }
        );
        return;
    }
    if is("unlock", "otkljucaj") || is("give", "daj") {
        let id = rest.trim_matches('"');
        if neo_trophy::find(id).is_some() {
            println!(
                "{}",
                tr("Ovo odličje se zaslužuje u igri, ne kuca se.", "This award is earned in its game, not typed.")
            );
            return;
        }
        if neo_trophy::own_in(own_file(), id).is_none() {
            println!(
                "{} {} {}",
                tr("Nema odličja", "No award"),
                id,
                tr(
                    "u DH0:trophies/own.txt (TROPHY CHECK proverava fajl).",
                    "in DH0:trophies/own.txt (TROPHY CHECK checks the file)."
                )
            );
            return;
        }
        if mode() == Mode::Off {
            println!(
                "{}",
                tr(
                    "Odličja su isključena (TROPHY MODE QUIET ih uključuje).",
                    "Awards are off (TROPHY MODE QUIET switches them on)."
                )
            );
            return;
        }
        if !give(id) {
            println!(
                "{}",
                tr("Već ga imaš: ništa se ne dobija dvaput.", "You already have it: nothing is earned twice.")
            );
        }
        return;
    }
    if is("export", "izvezi") {
        let file = rest.strip_prefix("TO ").or_else(|| rest.strip_prefix("to ")).unwrap_or(rest).trim();
        let Some((v, path)) = shell.resolve(file).filter(|_| !file.is_empty()) else {
            println!("TROPHY EXPORT [TO] <{}>", tr("fajl", "file"));
            return;
        };
        let l = load();
        let mut out = [0u8; SIZE + 128];
        let name = path.len().min(100);
        out[..name].copy_from_slice(&path.as_bytes()[..name]);
        let n = l.write(&mut out[name..]);
        match neo_rt::put(VOLUMES[v].1, &out[..name + n], name) {
            Ok(_) => println!(
                "{} {} {} {} ({})",
                tr("Odličja", "Awards"),
                l.len(),
                tr("upisana u", "written to"),
                file,
                tr("na drugom računaru: TROPHY IMPORT", "on another PC: TROPHY IMPORT")
            ),
            Err(e) => Shell::say_write_error(file, e),
        }
        return;
    }
    if is("import", "uvezi") {
        let Some(text) = read_file(shell, rest) else {
            println!("TROPHY IMPORT <{}>: {}", tr("fajl", "file"), tr("nema takvog fajla", "no such file"));
            return;
        };
        // Copied: the own file's buffer is read again below.
        let mut copy = [0u8; SIZE];
        let k = text.len().min(SIZE);
        copy[..k].copy_from_slice(&text.as_bytes()[..k]);
        let text = core::str::from_utf8(&copy[..k]).unwrap_or("");
        let l = load();
        let r = l.import(text);
        if r.added > 0 {
            save();
        }
        println!(
            "{} {}, {} {}, {} {}",
            tr("Doneto:", "Brought:"),
            r.added,
            tr("već ovde:", "already here:"),
            r.already,
            tr("loših redova:", "bad lines:"),
            r.bad
        );
        return;
    }
    if is("check", "proveri") {
        let Some(text) = read_file(shell, rest) else {
            println!("TROPHY CHECK <{}>", tr("fajl", "file"));
            return;
        };
        let (mut good, mut bad) = (0, 0);
        for (i, line) in text.lines().enumerate() {
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            match neo_trophy::parse_own(t) {
                Ok(_) => good += 1,
                Err(why) => {
                    bad += 1;
                    println!("  {} {}: {:?}", tr("red", "line"), i + 1, why);
                }
            }
        }
        println!("{} {}, {} {}", tr("Dobrih:", "Good:"), good, tr("loših:", "bad:"), bad);
        println!("  award <id> <bronze|silver|gold|platinum> [icon] | ime | name | rečenica | line [| savet | hint]");
        return;
    }
    if is("options", "opcije") {
        // Prefs › User and profiles (hub 7 of the window, 1 + 6).
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 0, 7);
        println!(
            "{}",
            tr(
                "Podešavanja › Korisnik i profili › Odličja su na stolu.",
                "Prefs › User and profiles › Awards is on the desk."
            )
        );
        return;
    }
    println!("TROPHY [LIST | SAY <id> | MODE OFF|QUIET|FULL | UNLOCK <id> | EXPORT [TO] <file> | IMPORT <file> | CHECK <file> | OPTIONS]");
}
