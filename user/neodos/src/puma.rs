//! Simple, quick things in the Puma Phone way, first parts of steps 991,
//! 993 and 996 (docs/ROADMAP-1.0.md and docs/PUMA-UI-PROPOSAL.md; step 992
//! is `PREFS HERE`, step 998 the Starke look).
//!
//! - 991 `QUICK` (SR `BRZO`), the Quick panel: Wi-Fi, Bluetooth, sound and
//!   mute, Do not disturb, the look, the language, Cyrillic or Latin, the
//!   effects and one energy line. On the desk it is the small button left
//!   of the temperature on the Bar, and Win+A; a click on the clock still
//!   says the date. `QUICK <item>` switches one (`QUICK mute`, `QUICK dnd
//!   on`), Neo BASIC through `DOS "QUICK mute"`.
//! - 993 `DESK PAGES 3|1` and `DESKPAGE 1|2|3`: the desk as three pages
//!   *Work · Favourites · Play*, Favourites in the middle and the start
//!   lands there; a strip at the top names them, a click turns the page.
//!   The pages' own windows and shelves come with steps 994 and 999.
//! - 996 `CLOCK ANALOG|DIGITAL` (the Clock tile's dial or a flip counter)
//!   and `METER GAUGES ON|OFF` (the processor as a dial in Meter): the
//!   first analogue gadgets of Neo Kit.
//!
//! Inspired by: the Puma Phone status tab, its three pages, stopwatch and
//! compass (Sagem and Puma, 2010); Android quick settings (Google, 2012);
//! 1980s hi-fi VU meters and flip clocks.

use crate::{setenv, tr, var_value, Txt};
use neo_rt::println;

fn var(name: &str) -> &'static str {
    var_value(name.as_bytes()).and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("")
}

fn on(name: &[u8]) -> bool {
    let v = var_value(name).and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("");
    ["on", "da", "yes", "1"].iter().any(|w| v.eq_ignore_ascii_case(w))
}

/// Do not disturb (step 991): NOTIFY keeps quiet while it is on.
pub fn quiet() -> bool {
    on(b"dnd")
}

fn save(name: &str, value: &str) {
    let mut line = Txt::new();
    line.push("save ");
    line.push(name);
    line.push(" ");
    line.push(value);
    setenv(line.as_str());
}

fn flip(name: &str, how: &str) {
    let now = on(name.as_bytes());
    let want = if how.eq_ignore_ascii_case("on") || how.eq_ignore_ascii_case("da") {
        true
    } else if how.eq_ignore_ascii_case("off") || how.eq_ignore_ascii_case("ne") {
        false
    } else {
        !now
    };
    save(name, if want { "on" } else { "off" });
}

fn yes(b: bool) -> Txt {
    if b {
        tr("uključeno", "on")
    } else {
        tr("isključeno", "off")
    }
}

/// QUICK [<item> [ON|OFF]].
pub fn quick(arg: &str) {
    let mut w = arg.split_whitespace();
    let item = w.next().unwrap_or("");
    let how = w.next().unwrap_or("");
    let is = |names: &[&str]| names.iter().any(|n| item.eq_ignore_ascii_case(n));
    if is(&["wifi", "wi-fi"]) {
        flip("wifi", how);
    } else if is(&["bluetooth", "bt"]) {
        let now = crate::bluetooth::is_on();
        if now.is_none() {
            println!("{}", tr("Nema Bluetooth adaptera na USB-u.", "No Bluetooth adapter on USB."));
            return;
        }
        let on = if how.is_empty() { now == Some(false) } else { how.eq_ignore_ascii_case("on") };
        crate::bluetooth::switch(on);
        println!("Bluetooth: {}", yes(on));
        return;
    } else if is(&["mute", "tiho", "zvuk", "sound"]) {
        flip("mute", how);
        // The sounds Neo DOS plays itself (the frula, the chime) keep quiet.
        save("zvuk", if on(b"mute") { "off" } else { "on" });
    } else if is(&["privacy", "privatnost"]) {
        // Step 1314: the privacy switch (PRIVACY ON|OFF).
        flip("privacy", how);
    } else if is(&["dnd", "neuznemiravaj", "quiet"]) {
        flip("dnd", how);
    } else if is(&["look", "izgled"]) {
        let now = neo_look::by_word(var("look")).map_or(0, |l| l.number);
        let i = neo_look::LOOKS.iter().position(|l| l.number == now).unwrap_or(0);
        save("look", neo_look::LOOKS[(i + 1) % neo_look::LOOKS.len()].word);
    } else if is(&["lang", "jezik", "language"]) {
        save("lang", if crate::dos_lang() >= 2 { "en" } else { "sr" });
    } else if is(&["script", "pismo", "cyr", "lat"]) {
        save("kbd", if var("kbd").eq_ignore_ascii_case("cyr") { "sr" } else { "cyr" });
    } else if is(&["effects", "efekti"]) {
        save("effects", if var("effects").starts_with("off") { "calm" } else { "off" });
    } else if !item.is_empty() {
        println!("QUICK [WIFI|BLUETOOTH|MUTE|DND|LOOK|LANG|SCRIPT|EFFECTS] [ON|OFF]  (BRZO)");
        return;
    }
    if !item.is_empty() {
        return;
    }
    println!("{}", tr("Brzi panel (Win+A):", "Quick panel (Win+A):"));
    let wifi = if var("wifi").is_empty() { true } else { on(b"wifi") };
    println!("  Wi-Fi             {}", yes(wifi));
    let blue = crate::bluetooth::is_on();
    println!("  Bluetooth         {}", blue.map_or(tr("nema adaptera", "no adapter"), yes));
    println!(
        "  {:<17} {}",
        tr("Zvuk", "Sound").as_str(),
        if on(b"mute") { tr("utišan", "muted") } else { tr("pušten", "on") }
    );
    println!("  {:<17} {}", tr("Ne uznemiravaj", "Do not disturb").as_str(), yes(quiet()));
    // Step 1389: where the sound goes (SOUND OUT).
    println!(
        "  {:<17} {}",
        tr("Izlaz zvuka", "Sound output").as_str(),
        match var("soundout") {
            _ if crate::soundcards::on_headphones() => tr("Bluetooth slušalice", "Bluetooth headphones"),
            w if w.eq_ignore_ascii_case("hdmi") => tr("HDMI (monitor)", "HDMI (the monitor)"),
            w if w.eq_ignore_ascii_case("line") => tr("zvučnici (pozadi)", "speakers (back)"),
            w if w.eq_ignore_ascii_case("front") => tr("slušalice (napred)", "headphones (front)"),
            _ => tr("sam bira", "by itself"),
        }
    );
    println!(
        "  {:<17} {}",
        tr("Izgled", "Look").as_str(),
        neo_look::by_word(var("look")).map_or("Neo Silver", |l| l.name)
    );
    println!("  {:<17} {}", tr("Jezik", "Language").as_str(), if crate::dos_lang() >= 2 { "SR" } else { "EN" });
    println!(
        "  {:<17} {}",
        tr("Pismo", "Script").as_str(),
        if var("kbd").eq_ignore_ascii_case("cyr") { tr("ćirilica", "Cyrillic") } else { tr("latinica", "Latin") }
    );
    let fx = var("effects");
    println!("  {:<17} {}", tr("Efekti", "Effects").as_str(), if fx.is_empty() { "calm" } else { fx });
    println!("  {:<17} ENERGY", tr("Energija", "Energy").as_str());
    let _ = neo_rt::tell_desk(neo_rt::QUICK_PANEL, 1, 0);
}

/// The page shown now and how many there are, for the desk.
fn pages() -> (u64, u64) {
    let n = if var("deskpages") == "3" { 3 } else { 1 };
    let p = var("deskpage").parse::<u64>().ok().filter(|p| (1..=3).contains(p)).unwrap_or(2);
    (n, p - 1)
}

/// Sends the pages to the desk (at start too, from SETENV).
pub fn tell_pages() {
    let (n, p) = pages();
    let _ = neo_rt::tell_desk(neo_rt::DESK_PAGES, n, p);
}

const PAGE_NAMES: [(&str, &str); 3] = [("Rad", "Work"), ("Omiljeno", "Favourites"), ("Igra", "Play")];

/// DESK [PAGES 3|1 | ICONS ON|OFF].
pub fn desk(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    // Step 1411: the disks and the Bin as icons on the desk.
    if first.eq_ignore_ascii_case("icons") || first.eq_ignore_ascii_case("ikone") {
        let on = match w.next() {
            Some(v) if v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("da") => true,
            Some(v) if v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("ne") => false,
            _ => {
                println!("DESK ICONS ON|OFF  (SR STO IKONE DA|NE)");
                return;
            }
        };
        crate::menus::command(if on { "set deskicons on" } else { "set deskicons off" });
        println!(
            "{}",
            if on {
                tr(
                    "Na stolu: DH0:, RAM: i Kanta (dupli klik otvara).",
                    "On the desk: DH0:, RAM: and the Bin (a double click opens).",
                )
            } else {
                tr("Sto bez ikona diskova i Kante.", "The desk without disk and Bin icons.")
            }
        );
        return;
    }
    if first.eq_ignore_ascii_case("pages") || first.eq_ignore_ascii_case("strane") {
        match w.next() {
            Some("3") => {
                save("deskpages", "3");
                save("deskpage", "2");
            }
            Some("1") => save("deskpages", "1"),
            _ => {
                println!("DESK PAGES 3|1");
                return;
            }
        }
    } else if !first.is_empty() {
        println!("DESK PAGES 3|1  (DESKPAGE 1|2|3)");
        return;
    }
    let (n, p) = pages();
    if n == 1 {
        println!(
            "{}",
            tr(
                "Radna površina: jedna strana (DESK PAGES 3: Rad · Omiljeno · Igra).",
                "The desk: one page (DESK PAGES 3: Work · Favourites · Play)."
            )
        );
    } else {
        let (sr, en) = PAGE_NAMES[p as usize];
        println!(
            "{} {} ({}/3). {}",
            tr("Radna površina, strana:", "The desk, page:"),
            tr(sr, en),
            p + 1,
            tr("DESKPAGE 1|2|3 ili klik na traku gore.", "DESKPAGE 1|2|3 or a click on the strip at the top.")
        );
    }
}

/// DESKPAGE 1|2|3.
pub fn deskpage(arg: &str) {
    match arg.trim() {
        n @ ("1" | "2" | "3") => {
            if pages().0 == 1 {
                save("deskpages", "3");
            }
            save("deskpage", n);
            desk("");
        }
        _ => println!("DESKPAGE 1|2|3  ({})", tr("Rad, Omiljeno, Igra", "Work, Favourites, Play")),
    }
}

/// The Clock and Meter faces for the desk: bit 0 the flip counter, bit 1
/// the dial in Meter.
pub fn tell_faces() {
    let digital = var("clockface").eq_ignore_ascii_case("digital");
    // Step 1563: the time on the Bar in twelve hours.
    let _ = neo_rt::tell_desk(neo_rt::MENU_PREFS, 24, (var("clockhours") == "12") as u64);
    let _ = neo_rt::tell_desk(neo_rt::CLOCK_FACE, digital as u64 | (on(b"metergauge") as u64) << 1, 0);
}

/// CLOCK [ANALOG | DIGITAL].
pub fn clock(arg: &str) {
    let a = arg.trim();
    if ["analog", "analogue", "analogni", "kazaljke"].iter().any(|w| a.eq_ignore_ascii_case(w)) {
        save("clockface", "analog");
    } else if ["digital", "digitalni", "flip", "brojevi"].iter().any(|w| a.eq_ignore_ascii_case(w)) {
        save("clockface", "digital");
    } else if a == "12" || a == "24" {
        save("clockhours", a);
        println!("{} {}", tr("Sat na Traci, sati:", "The Bar's clock, hours:"), a);
        return;
    } else if !a.is_empty() {
        println!("CLOCK ANALOG|DIGITAL|12|24  (SAT)");
        return;
    }
    let digital = var("clockface").eq_ignore_ascii_case("digital");
    println!(
        "{} {}",
        tr("Sat na pločici:", "The Clock tile:"),
        if digital { tr("brojevi na preklop", "a flip counter") } else { tr("kazaljke", "a dial with hands") }
    );
}

/// METER [GAUGES ON|OFF].
pub fn meter(arg: &str) {
    let mut w = arg.split_whitespace();
    match (w.next(), w.next()) {
        (Some(g), how) if g.eq_ignore_ascii_case("gauges") || g.eq_ignore_ascii_case("merila") => {
            flip("metergauge", how.unwrap_or(""))
        }
        (None, _) => {}
        _ => {
            println!("METER GAUGES ON|OFF");
            return;
        }
    }
    println!("{} {}", tr("Merač, procesor kao kazaljka:", "Meter, the processor as a dial:"), yes(on(b"metergauge")));
}
