//! The menus' own settings (steps 1375 to 1377, the owner, 24 December
//! 2026: the menus were "nepregledne i bez jasnog grupisanja"; the
//! grouping he confirmed is docs/MENU-GROUPING.md).
//!
//! On the desk the menus Neo, View, Programs and Help keep a few items on
//! top and the rest in groups that open to the side; rare items are
//! expert items. Each menu ends with *More options…*, the Prefs window on
//! its Menus icon. Here the same settings, kept in ENVARC::
//!
//! - `MENU` (SR `MENI`): the settings now and the groups by number.
//! - `MENU SET FLAT ON|OFF`: groups in place, as headings, not submenus.
//! - `MENU SET EXPERT ON|OFF`: the expert items shown.
//! - `MENU SET NAMES ON|OFF`: command names in brackets, "(PART)".
//! - `MENU SET KEYS ON|OFF`: shortcuts in brackets, "(Win+U)".
//! - `MENU SET HOVER ON|OFF`: a submenu opens when the pointer comes over.
//! - `MENU SET FAVS 0..5`: favourites at the top of a menu.
//! - `MENU HIDE <n>` / `MENU SHOW <n>`: a group out of its menu, or back
//!   (`MENU SET HIDE <mask>` sets them all).
//! - `MENU OPTIONS`: the Prefs window on the Menus icon.
//!
//! Neo BASIC: `DOS "MENU SET FLAT ON"`.
//!
//! Inspired by: MagicMenu's preferences (Amiga, 1993), the Workbench
//! submenus (Amiga, 1985), KDE's "Configure…" in every menu (1998).

use crate::{setenv, tr, var_value, Txt};
use neo_rt::println;

/// The settings: the words (English, Serbian), the ENV: name, the desk's
/// key (MENU_PREFS a0), whether it is a number, its default.
const KEYS: [(&str, &str, &str, u64, bool, u64); 14] = [
    ("flat", "ravno", "menuflat", 1, false, 0),
    ("expert", "strucno", "menuexpert", 2, false, 0),
    ("names", "imena", "menunames", 3, false, 0),
    ("keys", "precice", "menukeys", 4, false, 1),
    ("hover", "prelet", "menuhover", 5, false, 0),
    ("favs", "omiljeno", "menufavs", 6, true, 3),
    ("hide", "sakrij", "menuhide", 7, true, 0),
    // Step 1419: a look shows when pointed at.
    ("preview", "pregled", "lookpreview", 9, false, 1),
    // Step 1413: a long press on the empty desk opens its menu.
    ("hold", "drzi", "longpress", 10, false, 1),
    // Step 1418: a window opens where it was last put.
    ("places", "mesta", "winplaces", 11, false, 1),
    // Step 1411: the disks and the Bin on the desk.
    ("deskicons", "ikone", "deskicons", 12, false, 1),
    // Step 430a: how much of the desk shows through the Bar and the menu
    // bar, 0 to 80 per cent.
    ("translucent", "providno", "bartranslucent", 13, true, 0),
    // Step 696 (the rest): rounded menus in the looks that round.
    ("round", "oblo", "menuround", 14, false, 1),
    // Step 1433: Quill opens as printed (on) or with the marks (off).
    ("quillview", "peroprikaz", "quillview", 16, false, 1),
];

/// The groups, in the desk's order (`MGROUPS`), with their menu.
const GROUPS: [(&str, &str, &str); 23] = [
    ("Neo", "Računar", "Computer"),
    ("Neo", "Diskovi", "Disks"),
    ("Neo", "Mreža", "Network"),
    ("Neo", "Popravi i proveri", "Fix and check"),
    ("Neo", "Instalacija i osvežavanje", "Install and update"),
    ("Neo", "Pokretanje računara", "Starting the PC"),
    ("Neo", "Alati", "Tools"),
    ("Prikaz|View", "Izgled", "Look"),
    ("Prikaz|View", "Radna površina", "Desk"),
    ("Prikaz|View", "Pokret i zvuk", "Motion and sound"),
    ("Prikaz|View", "Ekran", "Screen"),
    ("Prikaz|View", "Jezik i pismo", "Language and script"),
    ("Prikaz|View", "Za stare izglede", "Retro touches"),
    ("Programi|Programs", "Hi Fi Sound Box", "Hi Fi Sound Box"),
    ("Programi|Programs", "Pisanje i brojevi", "Writing and numbers"),
    ("Programi|Programs", "Slike i znanje", "Pictures and knowledge"),
    ("Programi|Programs", "Uređaji", "Devices"),
    ("Pomoć|Help", "Pomoć", "Help"),
    ("Pomoć|Help", "Učenje", "Learning"),
    ("Pomoć|Help", "Kad nešto ne radi", "When something goes wrong"),
    ("Pomoć|Help", "O…", "About…"),
    // Step 1378 and 1379, in Programs.
    ("Programi|Programs", "Igre i odličja", "Games and awards"),
    // Round 60 (step 691): Help › Testing.
    ("Pomoć|Help", "Testiranje", "Testing"),
];

/// The words that turn a switch on; the last two are Quill's view.
const ON: [&str; 11] = ["on", "da", "yes", "1", "uklj", "printed", "wysiwyg", "page", "stranica", "draft", "nacrt"];

/// Steps 1433 and 1601: the view Quill opens documents in.
pub fn quill_view() -> crate::quillwin::Show {
    use crate::quillwin::Show;
    let t = text_of("quillview").trim();
    if value(13) == 0 {
        Show::Marks
    } else if ["draft", "nacrt"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
        Show::Draft
    } else {
        Show::Page
    }
}

fn text_of(env: &str) -> &'static str {
    var_value(env.as_bytes()).and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("")
}

/// A setting's value now: 1 or 0 for a switch, the number otherwise.
fn value(k: usize) -> u64 {
    let (_, _, env, _, number, default) = KEYS[k];
    let t = text_of(env).trim();
    if t.is_empty() {
        return default;
    }
    if number {
        t.parse().unwrap_or(default)
    } else {
        ON.iter().any(|w| t.eq_ignore_ascii_case(w)) as u64
    }
}

/// Tells the desk one setting (from SETENV, so at start too).
pub fn apply_env(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("buttonset") {
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 17, crate::ui::button_choice() as u64);
    }
    // Step 1500: where Prefs' slider stands.
    if name.eq_ignore_ascii_case("easier") {
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 19, text.trim().parse().unwrap_or(1));
    }
    if let Some(k) = KEYS.iter().position(|key| name.eq_ignore_ascii_case(key.2)) {
        let _ = text;
        neo_rt::tell_desk(neo_rt::MENU_PREFS, KEYS[k].3, value(k));
    }
}

fn save(env: &str, v: &str) {
    let mut line = Txt::new();
    line.push("save ");
    line.push(env);
    line.push(" ");
    line.push(v);
    setenv(line.as_str());
}

fn key(word: &str) -> Option<usize> {
    KEYS.iter().position(|k| word.eq_ignore_ascii_case(k.0) || word.eq_ignore_ascii_case(k.1))
}

/// MENU [SET <key> <value> | HIDE <n> | SHOW <n> | OPTIONS].
pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    if is("options", "opcije") {
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 0, 9);
        println!("{}", tr("Podešavanja › Meniji su na stolu.", "Prefs › Menus is on the desk."));
        return;
    }
    if is("set", "postavi") {
        let (Some(k), Some(v)) = (w.next().and_then(key), w.next()) else {
            println!(
                "MENU SET FLAT|EXPERT|NAMES|KEYS|HOVER|PREVIEW|HOLD|PLACES|DESKICONS|ROUND ON|OFF, MENU SET QUILLVIEW PAGE|DRAFT|OFF, MENU SET FAVS 0..5, MENU SET TRANSLUCENT 0..80, MENU SET HIDE <mask>"
            );
            return;
        };
        let (_, _, env, _, number, _) = KEYS[k];
        if number {
            let Ok(n) = v.parse::<u64>() else {
                println!("MENU SET FAVS 0..5 | MENU SET HIDE <{}>", tr("maska", "mask"));
                return;
            };
            let n = if k == 5 {
                n.min(5)
            } else if KEYS[k].3 == 13 {
                n.min(80)
            } else {
                n
            };
            let mut b = [0u8; 20];
            save(env, fmt(n, &mut b));
        } else {
            let on = ON.iter().any(|x| v.eq_ignore_ascii_case(x));
            // Step 1601: Quill's three views have names of their own.
            let draft = env == "quillview" && ["draft", "nacrt"].iter().any(|x| v.eq_ignore_ascii_case(x));
            save(
                env,
                if draft {
                    "draft"
                } else if on {
                    "on"
                } else {
                    "off"
                },
            );
        }
        show();
        return;
    }
    if is("hide", "sakrij") || is("show", "prikazi") {
        let hide = is("hide", "sakrij");
        let Some(n) = w.next().and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=GROUPS.len()).contains(n)) else {
            println!("MENU HIDE|SHOW <1..{}>  (MENU {})", GROUPS.len(), tr("ih nabraja", "lists them"));
            return;
        };
        let mask = value(6);
        let mask = if hide { mask | 1 << (n - 1) } else { mask & !(1 << (n - 1)) };
        let mut b = [0u8; 20];
        save("menuhide", fmt(mask, &mut b));
        show();
        return;
    }
    if !first.is_empty() {
        println!("MENU [SET <...> | HIDE <n> | SHOW <n> | OPTIONS]");
        return;
    }
    show();
}

fn show() {
    let on = |k: usize| if value(k) != 0 { tr("uključeno", "on") } else { tr("isključeno", "off") };
    println!("{}", tr("Meniji (Više opcija… u svakom meniju):", "Menus (More options… in every menu):"));
    println!(
        "  {} {}",
        tr("Raspored:", "Layout:"),
        if value(0) != 0 {
            tr("ravna lista (FLAT ON)", "flat list (FLAT ON)")
        } else {
            tr("grupe (FLAT OFF)", "groups (FLAT OFF)")
        }
    );
    println!("  {} {}", tr("Stručne stavke (EXPERT):", "Expert items (EXPERT):"), on(1));
    println!("  {} {}", tr("Imena komandi (NAMES):", "Command names (NAMES):"), on(2));
    println!("  {} {}", tr("Prečice (KEYS):", "Shortcuts (KEYS):"), on(3));
    println!(
        "  {} {}",
        tr("Podmeni se otvara (HOVER):", "A submenu opens (HOVER):"),
        if value(4) != 0 { tr("preletom", "on hover") } else { tr("klikom", "on click") }
    );
    println!("  {} {}", tr("Omiljeno na vrhu (FAVS):", "Favourites on top (FAVS):"), value(5));
    println!("  {} {}", tr("Izgled se vidi kad pokažeš (PREVIEW):", "A look shows when pointed at (PREVIEW):"), on(7));
    println!("  {} {}", tr("Dugo držanje = desni klik (HOLD):", "Long press = right click (HOLD):"), on(8));
    println!("  {} {}", tr("Prozor se otvara gde je bio (PLACES):", "A window opens where it was (PLACES):"), on(9));
    println!("  {} {}", tr("Zaobljeni meniji (ROUND):", "Rounded menus (ROUND):"), on(12));
    println!("  {} {}", tr("Pero kao odštampano (QUILLVIEW):", "Quill as printed (QUILLVIEW):"), {
        use crate::quillwin::Show;
        match quill_view() {
            Show::Page => tr("uključeno, stranica (PAGE)", "on, the page (PAGE)"),
            Show::Draft => tr("uključeno, nacrt (DRAFT)", "on, the draft (DRAFT)"),
            Show::Marks => tr("isključeno", "off"),
        }
    });
    let mask = value(6);
    println!("{}", tr("Grupe (MENU HIDE|SHOW <broj>):", "Groups (MENU HIDE|SHOW <number>):"));
    for (i, (menu, sr, en)) in GROUPS.iter().enumerate() {
        println!(
            "  {:>2}. {} › {}{}",
            i + 1,
            {
                let (sr, en) = menu.split_once('|').unwrap_or((menu, menu));
                tr(sr, en)
            },
            tr(sr, en),
            if mask >> i & 1 != 0 { tr("  (sakrivena)", "  (hidden)") } else { tr("", "") }
        );
    }
}

fn fmt(v: u64, buf: &mut [u8; 20]) -> &str {
    let mut n = v;
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 || i == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

/// `MENUS LEARN ON|OFF`, `MENUS RESET` (SR `MENIJI UCI DA|NE`, `MENIJI
/// ISPOCETKA`; step 1414): menus that learn, without hiding. The items
/// used most go to the top under *Favourites · sorted for you*, and every
/// item also stays in its usual place below; *Usual order* in the menu
/// turns the learning off in one click. ON keeps the favourites you had
/// (3 if none), OFF is `MENU SET FAVS 0`, RESET forgets what was counted.
/// Inspired by: the adaptive menus of Office 2000 (Microsoft, 1999),
/// turned round: nothing is ever hidden.
pub fn learn(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let second = w.next().unwrap_or("");
    let is = |x: &str, names: &[&str]| names.iter().any(|n| x.eq_ignore_ascii_case(n));
    if is(first, &["reset", "ispocetka", "ispočetka"]) {
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 8, 0);
        println!(
            "{}",
            tr(
                "Meniji su zaboravili šta si koristio; omiljeno se puni iznova.",
                "The menus forgot what you used; the favourites fill up again."
            )
        );
        return;
    }
    if is(first, &["learn", "uci", "uči"]) {
        let on = if is(second, &["on", "da", "yes", "1"]) {
            true
        } else if is(second, &["off", "ne", "no", "0"]) {
            false
        } else {
            println!("MENUS LEARN ON|OFF  (MENIJI UCI DA|NE)");
            return;
        };
        let favs = if on { ["3", "1", "2", "3", "4", "5"][value(5).min(5) as usize] } else { "0" };
        save("menufavs", favs);
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 6, favs.parse().unwrap_or(0));
        if on {
            println!(
                "{} {}",
                tr(
                    "Meniji uče: najkorišćenije stavke na vrhu, mesta:",
                    "The menus learn: the items used most on top, places:"
                ),
                favs
            );
        } else {
            println!(
                "{}",
                tr(
                    "Meniji su uobičajenim redom; MENIJI UCI DA vraća učenje.",
                    "The menus are in the usual order; MENUS LEARN ON brings the learning back."
                )
            );
        }
        return;
    }
    let favs = value(5);
    if favs > 0 {
        println!("{} {}", tr("Meniji uče: da, mesta na vrhu:", "The menus learn: yes, places on top:"), favs);
    } else {
        println!("{}", tr("Meniji uče: ne (uobičajen red).", "The menus learn: no (usual order)."));
    }
    println!("MENUS LEARN ON|OFF | MENUS RESET");
}

/// WINDOW SNAP <place> and WINDOW LAYOUT <kind> (step 1420): the same as
/// Win+arrows, for scripts and for people who would rather type. The
/// window in front moves; a layout takes the windows in front.
///
/// Inspired by: Aero Snap (Windows 7, Microsoft, 2009) and Snap Layouts
/// (Windows 11, 2021).
pub fn window(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let second = w.next().unwrap_or("");
    let is = |x: &str, names: &[&str]| names.iter().any(|n| x.eq_ignore_ascii_case(n));
    let places: [(&[&str], u64, &str, &str); 8] = [
        (&["left", "levo", "lijevo"], 1, "leva polovina", "the left half"),
        (&["right", "desno"], 2, "desna polovina", "the right half"),
        (&["full", "max", "ceo", "cijeli", "ceo-ekran"], 3, "ceo sto", "the whole desk"),
        (&["back", "nazad", "vrati"], 4, "nazad gde je bio", "back where it was"),
        (&["topleft", "gore-levo", "gorelevo"], 5, "gornja leva četvrtina", "the top left quarter"),
        (&["topright", "gore-desno", "goredesno"], 6, "gornja desna četvrtina", "the top right quarter"),
        (&["bottomleft", "dole-levo", "dolelevo"], 7, "donja leva četvrtina", "the bottom left quarter"),
        (&["bottomright", "dole-desno", "doledesno"], 8, "donja desna četvrtina", "the bottom right quarter"),
    ];
    let layouts: [(&[&str], u64, &str, &str); 4] = [
        (&["two", "dva", "2"], 10, "dva prozora jedan pored drugog", "two windows side by side"),
        (&["three", "tri", "3"], 11, "tri kolone", "three columns"),
        (&["big", "veliki", "glavni"], 12, "jedan veliki i dva mala", "one large and two small"),
        (&["four", "cetiri", "četiri", "4"], 13, "četiri četvrtine", "four quarters"),
    ];
    if is(first, &["places", "mesta", "mesto"]) {
        // Step 1418: WINDOW PLACES ON|OFF|FORGET.
        if is(second, &["forget", "zaboravi"]) {
            neo_rt::tell_desk(neo_rt::MENU_PREFS, 11, 2);
            println!("{}", tr("Mesta prozora su zaboravljena.", "Window places are forgotten."));
        } else if is(second, &["on", "off", "da", "ne"]) {
            let on = is(second, &["on", "da"]);
            command(if on { "set places on" } else { "set places off" });
        } else {
            println!(
                "{}",
                tr(
                    "WINDOW PLACES ON|OFF|FORGET: prozor se otvara gde si ga poslednji put stavio.",
                    "WINDOW PLACES ON|OFF|FORGET: a window opens where you last put it."
                )
            );
        }
        return;
    }
    let pick: Option<(u64, &str, &str)> = if is(first, &["all", "svi", "sve"]) {
        // Step 1421: every window at a glance, as Win+Tab.
        if is(second, &["off", "ne", "close", "zatvori"]) {
            Some((21, "pregled zatvoren", "the view is closed"))
        } else {
            Some((
                20,
                "svi prozori odjednom (klik dovodi napred)",
                "all windows at a glance (a click brings one forward)",
            ))
        }
    } else if is(first, &["snap", "pribij", "uz"]) {
        places.iter().find(|p| is(second, p.0)).map(|p| (p.1, p.2, p.3))
    } else if is(first, &["layout", "raspored"]) {
        layouts.iter().find(|p| is(second, p.0)).map(|p| (p.1, p.2, p.3))
    } else {
        None
    };
    match pick {
        Some((what, sr, en)) => {
            neo_rt::tell_desk(neo_rt::SNAP, what, 0);
            println!("{} {}", tr("Prozor:", "Window:"), tr(sr, en).as_str());
        }
        None => {
            println!(
                "WINDOW SNAP LEFT|RIGHT|FULL|BACK|TOPLEFT|TOPRIGHT|BOTTOMLEFT|BOTTOMRIGHT\n\
                 WINDOW LAYOUT TWO|THREE|BIG|FOUR\n\
                 WINDOWS ALL [OFF]"
            );
            println!(
                "{}",
                tr(
                    "Isto sa tastature: Win+strelice (polovine, ceo sto, četvrtine kad pritisneš gore ili dole na polovini).",
                    "The same from the keyboard: Win+arrows (halves, the whole desk, quarters with up or down on a half)."
                )
            );
        }
    }
}
