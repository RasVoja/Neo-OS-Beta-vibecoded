//! `LOOK`, `LOCALE` and `LUX` (steps 862 to 864): Neo DOS's windows on
//! neo-look.library, neo-locale.library and neo-lux.library.
//!
//! - `LOOK` every look with its resident; `LOOK <word>` its colours,
//!   progress bar, theme sounds and the effects each GPU class gets.
//! - `LOCALE` today's date in Serbian Latin, Cyrillic and English;
//!   `LOCALE PLURAL <n> [one few many]`, `LOCALE CASES <word>`,
//!   `LOCALE CATALOG <key>`.
//! - `LUX` the actions programs declare; `LUX <program>` one program's;
//!   `LUX <program> <action> [words]` does it.
//!
//! Inspired by: MUI Prefs (Amiga, 1993), locale.library (AmigaOS 2.1,
//! 1992), ARexx (Amiga, 1987), App Intents (Apple, 2022).

use crate::{command, dos_lang, from_unix, tr, var_text, History, Shell};
use neo_locale::Case;
use neo_rt::lang::cyr;
use neo_rt::println;

pub fn look(arg: &str) {
    let arg = arg.trim();
    if arg.is_empty() || arg.eq_ignore_ascii_case("list") {
        let now = var_text("look").map_or(0, neo_look::number);
        println!("{}", tr("Izgledi (neo-look.library):", "Looks (neo-look.library):"));
        for l in neo_look::LOOKS.iter() {
            println!(
                "  {:<9} {:<34} {}{}",
                l.word,
                l.name,
                l.resident,
                if l.number == now { tr("   <- sada", "   <- now") } else { crate::Txt::new() }
            );
        }
        println!(
            "{}",
            tr(
                "LOOK <reč>: boje, traka napretka, zvuci, efekti. SETENV SAVE look <reč> ga uključuje.",
                "LOOK <word>: colours, progress bar, sounds, effects. SETENV SAVE look <word> puts it on."
            )
        );
        return;
    }
    let Some(l) = neo_look::by_word(arg) else {
        println!("LOOK: {} {}", arg, tr("nije izgled (LOOK ih nabraja).", "is not a look (LOOK lists them)."));
        return;
    };
    let c = l.colours;
    let mut h = [[0u8; 7]; 4];
    let [a, b, d, e] = &mut h;
    println!("{} ({}, {} {})", l.name, l.word, tr("broj", "number"), l.number);
    println!(
        "  {} {} {} {} {} {} {} {}",
        tr("Boje: zid", "Colours: wall"),
        neo_look::hex(c.wall_top, a),
        tr("prozor", "window"),
        neo_look::hex(c.window, b),
        tr("slova", "ink"),
        neo_look::hex(c.ink, d),
        tr("naglasak", "accent"),
        neo_look::hex(c.accent, e)
    );
    println!("  {} {}", tr("Stanar:", "Resident:"), l.resident);
    println!("  {} {}", tr("Traka napretka:", "Progress bar:"), tr(l.progress.0, l.progress.1));
    println!("  {} {}", tr("Zvuci teme:", "Theme sounds:"), l.sounds);
    println!(
        "  {} 0 {}, 1 {}, 2 {}, 3 {}",
        tr("Efekti po GPU klasi:", "Effects by GPU class:"),
        neo_look::effects_for_class(0),
        neo_look::effects_for_class(1),
        neo_look::effects_for_class(2),
        neo_look::effects_for_class(3)
    );
}

/// A small catalog Neo DOS carries (the Language SDK reads `.catalog`
/// files the same way).
const CATALOG: &str = "# key = Serbian | English
ok = U redu | OK
cancel = Otkaži | Cancel
save = Sačuvaj | Save
guide = Vodič | Guide
goodbye = Laku noć | Good night
";

pub fn locale(arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map_or((arg, ""), |(a, b)| (a, b.trim()));
    if first.eq_ignore_ascii_case("plural")
        || first.eq_ignore_ascii_case("mnozina")
        || first.eq_ignore_ascii_case("množina")
    {
        let mut w = rest.split_whitespace();
        let Some(n) = w.next().and_then(|n| n.parse::<u64>().ok()) else {
            println!("LOCALE PLURAL <{}> [{}]", tr("broj", "number"), "one few many");
            return;
        };
        let (one, few, many) = (w.next().unwrap_or("fajl"), w.next().unwrap_or("fajla"), w.next().unwrap_or("fajlova"));
        let word = neo_locale::pick_sr(n, one, few, many);
        println!(
            "{} {} | {} {} | {} {}",
            n,
            word,
            n,
            cyr(word),
            n,
            if neo_locale::plural_en(n) == neo_locale::Plural::One { "file" } else { "files" }
        );
        return;
    }
    if first.eq_ignore_ascii_case("cases")
        || first.eq_ignore_ascii_case("padezi")
        || first.eq_ignore_ascii_case("padeži")
    {
        let word = if rest.is_empty() { "NeoFilm" } else { rest };
        println!("{} {}:", tr("Padeži reči", "The cases of"), word);
        for c in Case::ALL {
            let mut out = [0u8; 64];
            let f = neo_locale::case(word, c, &mut out);
            let (name, q) = c.name_sr();
            println!("  {:<13} {:<16} {:<18} {}", name, q, f, cyr(f));
        }
        return;
    }
    if first.eq_ignore_ascii_case("catalog") || first.eq_ignore_ascii_case("katalog") {
        // Step 866: `LOCALE CATALOG <guide>.<sr-Latn|sr-Cyrl|en> <key>`
        // reads a catalog WIZARD CATALOG wrote in DH0:catalogs/.
        if let Some((file, key)) = rest.split_once(' ').filter(|(f, _)| f.contains('.')) {
            let mut p = [0u8; 80];
            let mut n = 0;
            for part in [crate::guide::CATALOGS, file, ".catalog"] {
                let b = part.as_bytes();
                let take = b.len().min(p.len() - n);
                p[n..n + take].copy_from_slice(&b[..take]);
                n += take;
            }
            let path = core::str::from_utf8(&p[..n]).unwrap_or("");
            let mut buf = [0u8; 4096];
            let got = crate::envver::read_small(crate::VOLUMES[crate::DH0].1, path, &mut buf);
            let text = core::str::from_utf8(&buf[..got]).unwrap_or("");
            if got == 0 {
                println!(
                    "LOCALE CATALOG: DH0:{} {}",
                    path,
                    tr("ne postoji (WIZARD CATALOG ga pravi).", "does not exist (WIZARD CATALOG makes it).")
                );
                return;
            }
            match neo_locale::lookup(text, key.trim()) {
                Some((v, _)) => println!("{}: {}", key.trim(), v),
                None => println!("LOCALE CATALOG: {} {}", key.trim(), tr("nije u katalogu.", "is not in the catalog.")),
            }
            return;
        }
        match neo_locale::lookup(CATALOG, rest) {
            Some((sr, en)) => println!("{}: {} | {} | {}", rest, sr, cyr(sr), en),
            None => println!("LOCALE CATALOG: {} {}", rest, tr("nije u katalogu.", "is not in the catalog.")),
        }
        return;
    }
    let lang = match dos_lang() {
        2 => "sr (latinica)",
        3 => "sr (ćirilica)",
        _ => "en",
    };
    println!("{} {}", tr("Jezik (neo-locale.library):", "Language (neo-locale.library):"), lang);
    let (y, mo, d, _, _, _) = from_unix(neo_rt::clock());
    let mut a = [0u8; 64];
    let sr = neo_locale::date(y, mo, d, true, &mut a);
    println!("  {}", sr);
    println!("  {}", cyr(sr));
    let mut b = [0u8; 64];
    println!("  {}", neo_locale::date(y, mo, d, false, &mut b));
    println!(
        "{}",
        tr(
            "LOCALE PLURAL <n>, LOCALE CASES <reč>, LOCALE CATALOG <ključ>",
            "LOCALE PLURAL <n>, LOCALE CASES <word>, LOCALE CATALOG <key>"
        )
    );
}

pub fn lux(shell: &mut Shell, hist: &History, arg: &str) {
    let arg = arg.trim();
    let mut w = arg.split_whitespace();
    let (program, action) = (w.next(), w.next());
    let serbian = dos_lang() >= 2;
    let say = |x: &neo_lux::Action| {
        println!(
            "  {:<10} {:<9} {:<10} {}",
            x.program,
            x.name,
            x.params,
            if serbian { cyr_if(x.sr) } else { plain(x.en) }
        );
    };
    match (program, action) {
        (None, _) => {
            println!("{}", tr("Radnje programa (neo-lux.library):", "Program actions (neo-lux.library):"));
            neo_lux::ACTIONS.iter().for_each(say);
            println!("{}", tr("LUX <program> <radnja> [reči] je izvršava.", "LUX <program> <action> [words] does it."));
        }
        (Some(p), None) => {
            let mut any = false;
            for x in neo_lux::ACTIONS.iter().filter(|x| x.program.eq_ignore_ascii_case(p)) {
                say(x);
                any = true;
            }
            if !any {
                println!("LUX: {} {}", p, tr("nema radnji (LUX ih nabraja).", "declares no actions (LUX lists them)."));
            }
        }
        (Some(p), Some(a)) => {
            let Some(x) = neo_lux::find(p, a) else {
                println!(
                    "LUX: {} {} {}",
                    p,
                    a,
                    tr("nije radnja (LUX ih nabraja).", "is not an action (LUX lists them).")
                );
                return;
            };
            let words = arg.splitn(3, ' ').nth(2).unwrap_or("");
            let mut out = [0u8; 160];
            match neo_lux::command(x, words, &mut out) {
                Ok(n) => {
                    let cmd = core::str::from_utf8(&out[..n]).unwrap_or("");
                    println!("LUX {} {}: {}", x.program, x.name, cmd);
                    let _ = command(shell, hist, cmd, 1);
                }
                Err(_) => println!("LUX {} {}: {} ({})", x.program, x.name, tr("treba", "needs"), x.params),
            }
        }
    }
}

fn plain(s: &str) -> crate::Txt {
    let mut t = crate::Txt::new();
    t.push(s);
    t
}

fn cyr_if(s: &str) -> crate::Txt {
    if dos_lang() == 3 {
        cyr(s)
    } else {
        plain(s)
    }
}
