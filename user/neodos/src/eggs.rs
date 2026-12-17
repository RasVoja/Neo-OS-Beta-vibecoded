//! Neo Zen and the eggs of two looks, first parts (steps 390, 417, 585).
//!
//! `ZEN` lists the ten lines of Neo Zen (docs/NEO-ZEN.md), `ZEN TIP` gives
//! the line of the day; the boot screen shows them as rotating tips.
//!
//! The Yugonostalgia eggs (docs/YUGONOSTALGIA.md, step 585): `GALAKSIJA`,
//! `GURAJ`, `STAFETA`, `PLAVIVOZ`, `SAMOUPRAVA <command>`. The
//! Osternostalgie eggs (docs/OSTERNOSTALGIE.md, step 417): `ROBI`, `PLAN`,
//! `MEGABIT`, `SPUTNIK`. Here they play in Neo DOS; the desk animations
//! (the car, the baton, the train, Robi walking) come with the looks.
//!
//! Inspired by: Galaksija (Voja Antonić, Yugoslavia, 1983) and its READY
//! prompt; the Yugo pushed to start; the Relay of Youth (Yugoslavia,
//! 1945-1987); the blue train; Robotron and the U61000 1-megabit chip (GDR,
//! 1988); Sputnik 1 (USSR, 1957); "The Zen of Python" (PEP 20, 2004).

use crate::tr;
use neo_rt::println;

/// The ten lines (docs/NEO-ZEN.md section 2), Serbian and English.
const ZEN: [(&str, &str); 10] = [
    (
        "Pali se za par sekundi. Ako sto čeka duže od kafe, to je greška.",
        "Start in seconds. If the desk takes longer than a cup of coffee to pour, it is a bug.",
    ),
    (
        "Malo je vrlina. Svaki megabajt mora da zasluži svoje mesto.",
        "Small is a feature. Every megabyte has to earn its place.",
    ),
    (
        "Ti si glavni. Ništa ne kreće, ne osvežava se i ne šalje bez pitanja, i sve se može vratiti.",
        "The user is in charge. Nothing starts, updates or uploads without asking, and everything can be undone.",
    ),
    (
        "Svoj računar možeš da pročitaš. Start, podešavanja i zapisi su običan tekst na običnim mestima.",
        "You can read your own computer. Start-up, settings and logs are plain text in plain places.",
    ),
    (
        "Miš i tastatura su ravnopravni. Svaka radnja ima meni, taster i Neo DOS komandu.",
        "Mouse and keyboard are equals. Every action has a menu, a key and a Neo DOS command.",
    ),
    (
        "Jedan program za posao, više u njemu. Dodaj režime i kartice, ne nov program.",
        "One program per job, more inside it. Grow modes and tabs, do not add yet another app.",
    ),
    (
        "Svaki fajl se otvara svuda. Formati su posao sistema (datatipovi), ne svakog programa.",
        "Every file opens everywhere. Formats are the system's job (datatypes), not each program's.",
    ),
    (
        "Sitnice su pažnja. Zvuk, savet, zapamćen položaj prozora: mala briga, svaki dan.",
        "Details are kindness. A sound, a tip, a remembered window position: small care, every day.",
    ),
    (
        "Tiho, dok ne pitaš. Bez guranja, bez zanovetanja, bez reklama; Dijana govori kad je pitaš.",
        "Quiet by default. No push, no nagging, no ads; Dijana speaks when asked.",
    ),
    (
        "Zabava je dozvoljena. Uskršnja jaja, retro izgledi i igre su deo sistema i mogu da se isključe.",
        "Fun is allowed. Easter eggs, retro looks and games are part of the system, and can be switched off.",
    ),
];

pub fn zen(arg: &str) {
    let day = neo_rt::clock() / 86_400;
    if arg.trim().eq_ignore_ascii_case("tip") || arg.trim().eq_ignore_ascii_case("savet") {
        let i = (day % 10) as usize;
        let (sr, en) = ZEN[i];
        println!("Neo Zen {}: {}", i + 1, tr(sr, en).as_str());
        return;
    }
    println!("{}", tr("Neo Zen: manje čekanja, više stvaranja.", "Neo Zen: less waiting, more making."));
    for (i, (sr, en)) in ZEN.iter().enumerate() {
        println!("{:2}. {}", i + 1, tr(sr, en).as_str());
    }
    println!(
        "{}",
        tr(
            "ZEN TIP daje red za danas; isti redovi se smenjuju na ekranu za pokretanje.",
            "ZEN TIP gives today's line; the same lines take turns on the boot screen."
        )
    );
}

/// The NBPOS plan as a poster (step 417's `PLAN`): the real progress of
/// the 1.0 estimate, in tenths of a percent (updated every round).
const PLAN_PERMILLE: u32 = 29;

/// The kernel's clock ticks 100 times a second.
fn pause(ms: u64) {
    neo_rt::sleep(ms / 10);
}

/// Plays egg `name`; None if there is no such egg. `SAMOUPRAVA <command>`
/// gives back the command, approved, for Neo DOS to run.
pub fn egg<'a>(name: &str, arg: &'a str) -> Option<Option<&'a str>> {
    let n = |a: &str| name.eq_ignore_ascii_case(a);
    if n("galaksija") {
        // Galaksija's READY and a line typed in from a magazine listing.
        println!("{}", tr("GALAKSIJA (Voja Antonić, 1983), 6 KB ROM", "GALAKSIJA (Voja Antonić, 1983), 6 KB ROM"));
        println!();
        println!("READY");
        for l in ["10 PRINT \"ZDRAVO, NEO!\"", "20 GOTO 10", "RUN"] {
            pause(250);
            println!("{}", l);
        }
        for _ in 0..3 {
            pause(120);
            println!("ZDRAVO, NEO!");
        }
        println!("BREAK IN 10");
        println!("READY");
        println!(
            "{}",
            tr("(Kucano iz časopisa Računari u kući, 1984.)", "(Typed in from the magazine Računari u kući, 1984.)")
        );
    } else if n("guraj") || n("push") {
        let frames = ["  _____          ", " |_Y__|_\\___     ", " '-O------O-'  brm..."];
        for l in frames {
            println!("{}", l);
        }
        pause(300);
        println!("{}", tr("...pa stane. Guraj! Jedan, dva, tri...", "...and stalls. Push! One, two, three..."));
        pause(400);
        println!(
            "{}",
            tr(
                "Upalio je! Brrrm. (Fića i Jugo su tako palili zimi.)",
                "It started! Brrrm. (Fića and Yugo started like that in winter.)"
            )
        );
    } else if n("stafeta") || n("relay") {
        let mut buf = [0u8; 4096];
        let k = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_TASKS, &mut buf).unwrap_or(0).min(buf.len());
        let text = core::str::from_utf8(&buf[..k]).unwrap_or("");
        let mut runners = 0;
        print_baton();
        for l in text.lines().filter(|l| l.contains(" program ") || l.contains(" system ")) {
            let name = l.split_whitespace().nth(1).unwrap_or("?");
            pause(150);
            println!("  -> {} {}", tr("štafeta prolazi kroz", "the baton passes"), name);
            runners += 1;
        }
        println!(
            "{} {} {}",
            tr("Štafeta mladosti je obišla", "The Relay of Youth went round"),
            runners,
            tr("programa i stigla na cilj.", "programs and reached the finish.")
        );
    } else if n("plavivoz") || n("bluetrain") {
        for i in 0..6 {
            let mut line = neo_rt::lang::Txt::new();
            for _ in 0..(6 - i) * 4 {
                line.push(" ");
            }
            line.push("[==][==][==]D");
            println!("{}", line.as_str());
            pause(120);
        }
        println!(
            "{}",
            tr(
                "Plavi voz je prošao dnom stola, kao nekad kroz celu zemlju.",
                "The blue train crossed the bottom of the desk, the way it crossed the country."
            )
        );
    } else if n("samouprava") {
        let cmd = arg.trim();
        println!("{}", tr("Radnički savet zaseda...", "The workers' council is in session..."));
        pause(300);
        println!("  o o o o o o o");
        println!(" /|\\/|\\/|\\/|\\/|\\/|\\/|\\");
        if cmd.is_empty() {
            println!(
                "{}",
                tr(
                    "Za: 7, protiv: 0. Usvojeno. (Napiši SAMOUPRAVA <komanda>.)",
                    "For: 7, against: 0. Approved. (Type SAMOUPRAVA <command>.)"
                )
            );
        } else {
            println!(
                "{} \"{}\": {}",
                tr("Predlog", "Motion"),
                cmd,
                tr("za 7, protiv 0. Usvojeno!", "for 7, against 0. Approved!")
            );
            return Some(Some(cmd));
        }
    } else if n("robi") {
        for l in ["   [o_o]", "  /|___|\\", "   d   b"] {
            println!("{}", l);
        }
        println!(
            "{}",
            tr("Drug Robi: \"Da, druže! Plan je ispunjen.\"", "Comrade Robi: \"Yes, comrade! Plan fulfilled.\"")
        );
    } else if n("plan") {
        let p = PLAN_PERMILLE;
        let mut bar = neo_rt::lang::Txt::new();
        for i in 0..50u32 {
            bar.push(if i < (p * 50).div_ceil(1000) { "#" } else { "-" });
        }
        println!("{}", tr("PETOGODIŠNJI PLAN: Neo Boing Platinum OS 1.0", "FIVE-YEAR PLAN: Neo Boing Platinum OS 1.0"));
        println!("[{}]", bar.as_str());
        println!(
            "{} {}.{}% {}",
            tr("Plan:", "Plan:"),
            p / 10,
            p % 10,
            tr("ispunjen. Ispred plana? Još ne.", "fulfilled. Ahead of plan? Not yet.")
        );
    } else if n("megabit") {
        println!("U61000: 1 Mbit DRAM");
        println!(
            "{}",
            tr(
                "Erfurt, 1988: prvi istočnonemački čip od jednog megabita. Neo DOS stane u njega osam puta... skoro.",
                "Erfurt, 1988: the first East German one-megabit chip. Neo DOS fits into it eight times... almost."
            )
        );
    } else if n("sputnik") {
        for _ in 0..3 {
            println!("      .  *  beep");
            pause(300);
        }
        println!(
            "{}",
            tr(
                "Sputnik 1 (1957) je jednom preleteo sto. Do zvezda!",
                "Sputnik 1 (1957) flew once over the desk. To the stars!"
            )
        );
    } else {
        return None;
    }
    Some(None)
}

fn print_baton() {
    println!("  ===|>");
}
