//! `ARENA22` (step 1378, docs/ACHIEVEMENTS.md section 6): Arena 22: Day
//! One, the first Neo game, seen from the cockpit (step 1631).
//!
//! - `ARENA22`: the game in its window (Programs › Games and awards ›
//!   Arena 22: Day One). Game mode comes on by itself with GAMEMODE
//!   AUTO; when the day ends the awards it earned are given (`TROPHY`).
//! - `ARENA22 BENCH`: the speed test: the demo drawn 300 times in its
//!   window as fast as it goes; frames a second, the first frame's time
//!   and the most objects drawn.
//! - `ARENA22 SIM [seconds]`: the demo played without a screen (90 s of
//!   game time by default): drones down, objects broken, the most things
//!   moving at once, and how long it took.
//! - `ARENA22 CONTROLS BOTH | MOUSE | KEYS` (SR `UPRAVLJANJE OBA | MIS |
//!   TASTERI`), `ARENA22 MOUSE SLOW | NORMAL | FAST | INVERT ON|OFF` (SR
//!   `MIS SPORO | NORMALNO | BRZO | OBRNUTO DA|NE`), `ARENA22 PHYSICS
//!   SIMPLE | FULL` (SR `FIZIKA PROSTA | PUNA`): steps 1632 and 1633, kept
//!   in `ENVARC:arena22`; K and F in the game change them too.
//! - `ARENA22 UPGRADE [ONE | SAME | ALL]` (SR `NADOGRADNJA [JEDNA | ISTE |
//!   SVE]`, step 1644): the twelve upgrades, and whether the game offers
//!   three drawn ones, always the same three, or all of them.
//! - `ARENA22 DROIDS [FEW | USUAL | MANY | <name> ON|OFF]` (SR `DROIDI
//!   [MALO | OBICNO | MNOGO | <ime> DA|NE]`, step 1639): the seven kinds,
//!   how many come and which of them.
//! - `ARENA22 WEAPON [CHANGE WHEEL|NUMBERS|BOTH | ORDER NUMBER|REACH | SWAP
//!   ON|OFF | RIGHT <name>]` (SR `ORUZJE [TOCAK|BROJEVI ...]`, step 1640):
//!   the five weapons, how you change them and what the right button does.
//! - `ARENA22 BREAKS [OBJECTS | SOME | ALL | REPAIR ON|OFF]` (SR `RUSENJE
//!   [PREDMETI | DELIMICNO | SVE | POPRAVKA DA|NE]`, step 1641): what
//!   falls down, and whether the crew mends it between the rounds.
//! - `ARENA22 PHYSICS WRECKS | SLIDE ON|OFF` (SR `FIZIKA OLUPINE |
//!   KLIZANJE DA|NE`, step 1642).
//! - `ARENA22 OPTIONS` (SR `OPCIJE`): how it is set, and where in Prefs.
//! - `ARENA22 AWARDS`: the ten awards of Day One (as `TROPHY LIST`).
//!
//! Neo BASIC: `ARENA22`, `ARENA22 BENCH`.

use crate::{tr, Shell, RAM, VOLUMES};
use neo_arena22::{Foe, Options};
use neo_rt::println;

fn options() -> Options {
    crate::var_text("arena22").map_or(Options::NEW, Options::parse)
}

fn keep(o: Options) {
    let mut line = crate::Txt::new();
    line.push("save arena22 ");
    o.line(&mut |w| line.push(w));
    crate::setenv(line.as_str());
}

/// Tells the desk (from SETENV, so at start too): Prefs shows it.
pub fn apply_env(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("arena22") {
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 20, Options::parse(text).number());
    }
}

fn show_options() {
    let o = options();
    let t = |(sr, en): (&'static str, &'static str)| tr(sr, en);
    println!(
        "Arena 22: {} {}, {} {}{}, {} {}, {} {}. {}",
        tr("upravljanje", "controls"),
        t(o.controls_name()),
        tr("miš", "mouse"),
        t(o.speed_name()),
        if o.invert { tr(", obrnut", ", inverted") } else { tr("", "") },
        tr("fizika", "physics"),
        t(o.physics_name()),
        tr("nadogradnja", "upgrades"),
        t(o.offer_name()),
        tr("Isto u Podešavanja › Uređaji.", "The same in Prefs › Devices.")
    );
}

/// CONTROLS, MOUSE and PHYSICS; false when `first` is none of them.
fn set_option(first: &str, rest: &str) -> bool {
    let any = |names: &[&str]| names.iter().any(|n| first.eq_ignore_ascii_case(n));
    let (w, more) = rest.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((rest, ""));
    let one = |names: &[&str]| names.iter().any(|n| w.eq_ignore_ascii_case(n));
    let mut o = options();
    if any(&["upgrade", "upgrades", "nadogradnja", "nadogradnje"]) {
        if rest.is_empty() {
            show_upgrades();
            return true;
        }
        if one(&["one", "jedna", "same", "iste", "all", "sve"]) && o.word(w) {
            keep(o);
            show_options();
        } else {
            usage();
        }
        return true;
    }
    if any(&["droids", "droidi"]) {
        let on = ["on", "da"].iter().any(|n| more.eq_ignore_ascii_case(n));
        let off = ["off", "ne"].iter().any(|n| more.eq_ignore_ascii_case(n));
        if one(&["few", "malo", "usual", "obicno", "obično", "many", "mnogo"]) {
            o.word(w);
        } else if let Some(f) = Foe::parse(w).filter(|_| on || off) {
            if !o.let_come(f, on) {
                println!(
                    "{}",
                    tr("Neko mora da dođe: ovo je poslednja vrsta.", "Somebody has to come: this is the last kind.")
                );
                return true;
            }
        } else if !rest.is_empty() {
            usage();
            return true;
        }
        if !rest.is_empty() {
            keep(o);
        }
        show_droids(o);
        return true;
    }
    if any(&["weapon", "weapons", "oruzje", "oružje"]) {
        const RIGHT: [[&str; 3]; 5] = [
            ["gun", "top", "top"],
            ["wave", "talas", "talas"],
            ["scatter", "sacmara", "sačmara"],
            ["rockets", "rakete", "rakete"],
            ["beam", "zrak", "zrak"],
        ];
        let is = |names: &[&str]| names.iter().any(|n| more.eq_ignore_ascii_case(n));
        let ok = if one(&["change", "menjanje"]) {
            o.by = if is(&["wheel", "tocak", "točak"]) {
                1
            } else if is(&["numbers", "brojevi"]) {
                2
            } else {
                0
            };
            o.by != 0 || is(&["both", "oba"])
        } else if one(&["order", "red"]) {
            o.order = u8::from(is(&["reach", "domet"]));
            o.order != 0 || is(&["number", "broj"])
        } else if one(&["swap", "zamena"]) {
            o.swap = is(&["on", "da"]);
            o.swap || is(&["off", "ne"])
        } else if one(&["right", "desni"]) {
            let k = RIGHT.iter().position(|n| is(n));
            o.right = k.unwrap_or(0) as u8;
            k.is_some()
        } else {
            rest.is_empty()
        };
        if !ok {
            usage();
            return true;
        }
        if !rest.is_empty() {
            keep(o);
        }
        show_weapons(o);
        return true;
    }
    if any(&["breaks", "destruction", "rusenje", "rušenje"]) {
        let on = ["on", "da"].iter().any(|n| more.eq_ignore_ascii_case(n));
        let off = ["off", "ne"].iter().any(|n| more.eq_ignore_ascii_case(n));
        if one(&["objects", "predmeti"]) {
            o.breaks = 0;
        } else if one(&["some", "delimicno", "delimično"]) {
            o.breaks = 1;
        } else if one(&["all", "sve"]) {
            o.breaks = 2;
        } else if one(&["repair", "popravka"]) && (on || off) {
            o.repair = on;
        } else if !rest.is_empty() {
            usage();
            return true;
        }
        if !rest.is_empty() {
            keep(o);
        }
        show_breaks(o);
        return true;
    }
    if any(&["physics", "fizika"]) && one(&["wrecks", "olupine", "slide", "klizanje"]) {
        let on = ["on", "da"].iter().any(|n| more.eq_ignore_ascii_case(n));
        if !on && !["off", "ne"].iter().any(|n| more.eq_ignore_ascii_case(n)) {
            usage();
            return true;
        }
        if one(&["wrecks", "olupine"]) {
            o.wrecks = on;
        } else {
            o.slide = on;
        }
        keep(o);
        show_breaks(o);
        return true;
    }
    let ok = if any(&["controls", "upravljanje"]) {
        one(&["both", "oba", "mouse", "mis", "miš", "keys", "tasteri"]) && o.word(w)
    } else if any(&["physics", "fizika"]) {
        one(&["simple", "prosta", "full", "puna"]) && o.word(w)
    } else if any(&["mouse", "mis", "miš"]) {
        if one(&["invert", "obrnuto"]) {
            let on = ["on", "da", ""].iter().any(|n| more.eq_ignore_ascii_case(n));
            let off = ["off", "ne"].iter().any(|n| more.eq_ignore_ascii_case(n));
            o.invert = on;
            on || off
        } else {
            one(&["slow", "sporo", "normal", "normalno", "fast", "brzo"]) && o.word(w)
        }
    } else {
        return false;
    };
    if ok {
        keep(o);
        show_options();
    } else {
        usage();
    }
    true
}

/// The twelve upgrades, what each does and changes.
fn show_upgrades() {
    let sr = tr("sr", "en").as_str() == "sr";
    let g = neo_arena22::Game::new(1, sr);
    println!("{}", tr("Nadogradnje između rundi:", "The upgrades between rounds:"));
    for (k, text) in neo_arena22::boosts::TEXT.iter().enumerate() {
        let (a, b, unit, tenths) = g.change(k);
        let mut n = crate::Txt::new();
        for (i, v) in [a, b].into_iter().enumerate() {
            if i == 1 {
                n.push(" -> ");
            }
            let _ = if tenths {
                core::fmt::Write::write_fmt(&mut n, format_args!("{}{}{}", v / 10, if sr { ',' } else { '.' }, v % 10))
            } else {
                core::fmt::Write::write_fmt(&mut n, format_args!("{}", v))
            };
        }
        if k == neo_arena22::boosts::WAVE {
            n = tr("novo oružje", "a new weapon");
        } else {
            n.push(" ");
            n.push(g.t(unit));
        }
        println!("  {:<16} {} ({})", g.t(text[0]), g.t(text[1]), n.as_str());
    }
    let offer = options().offer_name();
    println!(
        "{} {}. ARENA22 {}",
        tr("Sada:", "Now:"),
        tr(offer.0, offer.1),
        tr("NADOGRADNJA JEDNA | ISTE | SVE", "UPGRADE ONE | SAME | ALL")
    );
}

/// The seven kinds, and how many come.
fn show_droids(o: Options) {
    let t = |(sr, en): (&'static str, &'static str)| tr(sr, en);
    println!("{} {}.", tr("Droidi u Areni 22, koliko:", "The droids of Arena 22, how many:"), t(o.amount_name()));
    for f in Foe::ALL {
        let on = o.comes(f);
        println!("  {} {:<10} {}", if on { "[x]" } else { "[ ]" }, t(f.name()).as_str(), t(f.card()));
    }
}

/// The five weapons, and how they change hands.
fn show_weapons(o: Options) {
    use neo_arena22::arms::{ARMS, TEXT};
    let t = |(sr, en): (&'static str, &'static str)| tr(sr, en);
    println!("{}", tr("Oružje u Areni 22:", "The weapons of Arena 22:"));
    for (k, text) in TEXT.iter().enumerate() {
        println!("  {} {:<16} {}", k + 1, t(text[0]).as_str(), t(text[1]));
    }
    println!(
        "{} {}, {} {}. {} {}. {} {}.",
        tr("Menja se:", "Changed by:"),
        t(o.by_name()),
        tr("red", "order"),
        t(o.order_name()),
        tr("Desni taster:", "Right button:"),
        t(TEXT[o.right as usize % ARMS][0]),
        tr("Prazno se samo zameni:", "An empty one gives way by itself:"),
        if o.swap { tr("da", "yes") } else { tr("ne", "no") }
    );
}

/// What falls down, and what the full physics does with it.
fn show_breaks(o: Options) {
    let t = |(sr, en): (&'static str, &'static str)| tr(sr, en);
    let yes = |b: bool| if b { tr("da", "yes") } else { tr("ne", "no") };
    println!(
        "{} {}. {} {}.",
        tr("U Areni 22 se ruši:", "What breaks in Arena 22:"),
        t(o.breaks_name()),
        tr("Popravka između rundi:", "Mended between the rounds:"),
        yes(o.repair)
    );
    println!(
        "{} {}, {} {}, {} {}.",
        tr("Fizika:", "Physics:"),
        t(o.physics_name()),
        tr("olupine ostaju:", "wrecks stay:"),
        yes(o.wrecks),
        tr("proklizavanje:", "fast turns slide:"),
        yes(o.slide)
    );
    if !o.full {
        println!(
            "{}",
            tr(
                "Olupine i proklizavanje rade uz punu fiziku: ARENA22 FIZIKA PUNA.",
                "Wrecks and sliding need the full physics: ARENA22 PHYSICS FULL."
            )
        );
    }
}

fn usage() {
    println!(
        "ARENA22 {}",
        tr(
            "DROIDI [MALO|OBICNO|MNOGO|ime DA|NE] | ORUZJE [MENJANJE TOCAK|BROJEVI|OBA|RED BROJ|DOMET|ZAMENA DA|NE|DESNI ime]",
            "DROIDS [FEW|USUAL|MANY|name ON|OFF] | WEAPON [CHANGE WHEEL|NUMBERS|BOTH|ORDER NUMBER|REACH|SWAP ON|OFF|RIGHT name]"
        )
    );
    println!(
        "ARENA22 {}",
        tr(
            "RUSENJE [PREDMETI|DELIMICNO|SVE|POPRAVKA DA|NE] | FIZIKA OLUPINE|KLIZANJE DA|NE",
            "BREAKS [OBJECTS|SOME|ALL|REPAIR ON|OFF] | PHYSICS WRECKS|SLIDE ON|OFF"
        )
    );
    println!(
        "ARENA22 [PLAY | BENCH | SIM [{}] | AWARDS | OPTIONS | {}]",
        tr("sekunde", "seconds"),
        tr(
            "UPRAVLJANJE OBA|MIS|TASTERI | MIS SPORO|NORMALNO|BRZO|OBRNUTO DA|NE | FIZIKA PROSTA|PUNA | NADOGRADNJA JEDNA|ISTE|SVE",
            "CONTROLS BOTH|MOUSE|KEYS | MOUSE SLOW|NORMAL|FAST|INVERT ON|OFF | PHYSICS SIMPLE|FULL | UPGRADE ONE|SAME|ALL"
        )
    );
}

fn write_cfg(bench: bool) -> bool {
    let sr = tr("sr", "en").as_str() == "sr";
    let mut t = crate::Txt::new();
    t.push("arena22.cfg");
    t.push(if sr { "lang sr\n" } else { "lang en\n" });
    t.push(if bench { "mode bench\n" } else { "mode play\n" });
    // Steps 1632 and 1633: the mouse, the keys, the physics.
    t.push("opts ");
    options().line(&mut |w| t.push(w));
    t.push("\n");
    // Step 1644: what each robot had the last time.
    if let Some(b) = crate::var_text("arena22build") {
        t.push("builds ");
        t.push(b);
        t.push("\n");
    }
    // Step 797: where the game's sound goes and how loud (GAMESOUND).
    crate::gamesound::cfg_lines(&mut t);
    // Step 1468: the sound font the game plays its moments in.
    crate::soundfont::for_programs().line(&mut |s| t.push(s));
    neo_rt::put(VOLUMES[RAM].1, t.as_str().as_bytes(), "arena22.cfg".len()).is_ok()
}

/// Starts the game's program with RAM: as its handle 0; its exit code.
fn start(shell: &mut Shell) -> Option<i64> {
    let Some(f) = shell.find_program("arena22") else {
        println!("ARENA22: {}", tr("nema programa C:arena22.", "the program C:arena22 is missing."));
        return None;
    };
    let game = crate::modes::game_before("arena22");
    let r = match neo_rt::spawn(f, VOLUMES[RAM].1) {
        Ok(id) => neo_rt::wait(id).ok(),
        Err(e) => {
            println!("ARENA22: {} ({:?})", tr("ne može da počne", "cannot start"), e);
            None
        }
    };
    crate::modes::game_after(game);
    crate::close_after(f, r)
}

fn read_out(buf: &mut [u8; 420]) -> &str {
    let mut n = 0;
    if let Ok(h) = neo_rt::open(VOLUMES[RAM].1, "arena22.out") {
        n = neo_rt::read(h, buf, 0).unwrap_or(0);
        let _ = neo_rt::close(h);
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn value(text: &str, key: &str) -> u64 {
    text.lines()
        .filter_map(|l| l.split_once(' '))
        .find(|(k, _)| *k == key)
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0)
}

pub fn command(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg, ""));
    let is = |en: &str, sr: &str| first.eq_ignore_ascii_case(en) || first.eq_ignore_ascii_case(sr);
    if is("sim", "sim") {
        let secs = rest.parse::<u64>().unwrap_or(90).clamp(1, 600);
        let (t0, hz) = crate::ticks();
        let r = neo_arena22::simulate(22, secs * neo_arena22::HZ as u64);
        let (t1, _) = crate::ticks();
        let ms = t1.saturating_sub(t0) * 1000 / hz.max(1);
        println!(
            "Arena 22 SIM: {} s {} {} ms. {} {}, {} {}, {} {}, {} {}.",
            secs,
            tr("igre bez ekrana za", "of game without a screen in"),
            ms,
            tr("dronova oboreno", "drones down"),
            r.drones_down,
            tr("predmeta srušeno", "objects broken"),
            r.props_broken,
            tr("najviše u pokretu", "most moving at once"),
            r.most_moving,
            tr("najviše nacrtano", "most drawn"),
            r.most_drawn
        );
        return;
    }
    if is("bench", "brzina") {
        if !write_cfg(true) {
            println!("ARENA22 BENCH: {}", tr("RAM: nije za upis.", "RAM: cannot be written."));
            return;
        }
        let Some(frames) = start(shell) else { return };
        let mut buf = [0u8; 420];
        let out = read_out(&mut buf);
        let total = value(out, "total_ms").max(1);
        if frames <= 0 || out.is_empty() {
            println!("ARENA22 BENCH: {} ({})", tr("prozor nije otvoren, nema stola", "no window, no desk"), frames);
            return;
        }
        println!(
            "Arena 22 BENCH: {} {} {} ms ({} {}), {} {} ms, {} {}.",
            value(out, "frames"),
            tr("slika za", "frames in"),
            total,
            value(out, "frames") * 1000 / total,
            tr("slika u sekundi", "frames a second"),
            tr("prva slika", "first frame"),
            value(out, "first_ms"),
            tr("najviše objekata", "most objects"),
            value(out, "objects")
        );
        println!(
            "  {} {} ms ({} {}, neo-3dsound).",
            tr("Zvuk: 10 miksova 24 zvuka odjednom za", "Sound: 10 mixes of 24 sounds at once in"),
            value(out, "mix10_ms"),
            value(out, "mix_frames"),
            tr("okvira po miksu", "frames a mix")
        );
        println!(
            "  {}",
            tr(
                "Put crtanja: procesor (CPU). OpenGL i Vulkan putevi dolaze sa koracima 1255 do 1257.",
                "Drawing path: the CPU. The OpenGL and Vulkan paths come with steps 1255 to 1257."
            )
        );
        return;
    }
    if is("awards", "odlicja") {
        crate::trophy::command(shell, "list");
        return;
    }
    if is("options", "opcije") {
        show_options();
        return;
    }
    if set_option(first, rest) {
        return;
    }
    if !arg.is_empty() && !is("play", "igraj") {
        usage();
        return;
    }
    if !write_cfg(false) {
        println!("ARENA22: {}", tr("RAM: nije za upis.", "RAM: cannot be written."));
        return;
    }
    println!(
        "{}",
        tr(
            "Arena 22: Prvi dan. W A S D vozi, miš ili strelice okreću, levi taster miša ili Space puca, desni ili X talas, točkić ili 1 do 5 oružje, H savet, K upravljanje, F fizika, M zvuk, C zvuk na ekranu, Esc pauza.",
            "Arena 22: Day One. W A S D drives, the mouse or the arrows turn, the left button or Space fires, the right one or X the wave, the wheel or 1 to 5 the weapon, H a hint, K controls, F physics, M sound, C sound on screen, Esc pauses."
        )
    );
    // An old answer is not this day's.
    let _ = neo_rt::put(VOLUMES[RAM].1, b"arena22.out\n", "arena22.out".len());
    let Some(code) = start(shell) else { return };
    // What was changed while playing is kept.
    let mut buf = [0u8; 420];
    let out = read_out(&mut buf);
    if value(out, "metres") > 0 {
        println!(
            "{} {} {}, {} {}, {} m {}, {} {}.",
            tr("Dan:", "The day:"),
            value(out, "points"),
            tr("poena", "points"),
            value(out, "down"),
            tr("droida oboreno", "droids down"),
            value(out, "metres"),
            tr("pređeno", "driven"),
            value(out, "shots"),
            tr("hitaca", "shots")
        );
        if value(out, "typed") > 0 {
            println!(
                "{}",
                tr(
                    "Sto nije dao tastere na držanje: brojala su se otkucana slova.",
                    "The desk did not hand over the keys: typed letters were counted."
                )
            );
        }
    }
    if let Some(o) = out.lines().find_map(|l| l.strip_prefix("opts ")) {
        keep(Options::parse(o));
    }
    if let Some(c) = out.lines().find_map(|l| l.strip_prefix("captions ")) {
        crate::gamesound::keep_captions(c == "on");
    }
    if let Some(b) = out.lines().find_map(|l| l.strip_prefix("builds ")) {
        let mut line = crate::Txt::new();
        line.push("save arena22build ");
        line.push(b);
        crate::setenv(line.as_str());
    }
    if code < 0 {
        println!("ARENA22: {} {}", tr("završen sa", "ended with"), code);
        return;
    }
    let mut new = 0;
    for (k, a) in neo_trophy::DAY_ONE.iter().enumerate() {
        if code >> k & 1 != 0 && crate::trophy::give(a.id) {
            new += 1;
        }
    }
    if code >> 16 & 1 != 0 {
        println!("{} {}", tr("Prvi dan je završen. Novih odličja:", "Day One is done. New awards:"), new);
    } else if new > 0 {
        println!("{} {}", tr("Novih odličja:", "New awards:"), new);
    }
}
