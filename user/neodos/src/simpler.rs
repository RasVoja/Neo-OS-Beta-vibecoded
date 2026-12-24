//! Round 19: one switch for a simple Neo, and titles in Serbian
//! (24 December 2026).
//!
//! Easy on top, power underneath, as in rounds 14 to 18.
//!
//! - `SIMPLE ON|OFF` (SR `JEDNOSTAVNO`, step 1118, first part): one switch
//!   for the whole system. On, it turns *Expert* off, puts the effects on
//!   *Calm* and makes plain `HELP` the short list of twelve; off, it puts
//!   back what was there before. `SIMPLE <program> ON|OFF` remembers it
//!   per program (`ENVARC:simple_<program>`), for the Simple look of
//!   `neo-ui.library` when the programs read it. Inspired by: Premiere
//!   Elements' Quick view (Adobe, 2010s), KDE Plasma's simple settings
//!   (2020s), the Puma Phone (2010).
//! - `VIDEO TITLES` and `VIDEO TITLE <kind> <text>` (SR `VIDEO NASLOVI`,
//!   step 1096, first part): the Serbian title pack: Slava, Wedding,
//!   Graduation, School show and a news title in the style of the 1980s
//!   evening news. A title is written as an `.ass` subtitle file in
//!   `DH0:Videos/titles/`, which FFmpeg, mpv and Shotcut (NeoFilm, 1092)
//!   burn in or show. Inspired by: the Amiga's Video Toaster CG (NewTek,
//!   1990), the opening titles of TV Dnevnik (RTB, 1980s), Windows Movie
//!   Maker's titles (2000).

use crate::looks::{keep, now_text};
use crate::{tr, Shell, Txt};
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

// -------------------------------------------------------------- SIMPLE

pub fn simple_on() -> bool {
    now_text(b"simple").eq_ignore_ascii_case("on")
}

const ON: &[&str] = &["on", "uklj", "uključi", "ukljuci", "da"];
const OFF: &[&str] = &["off", "isklj", "isključi", "iskljuci", "ne"];

pub fn simple(arg: &str) {
    let (w, rest) = first(arg);
    // SIMPLE <program> ON|OFF: per program, remembered.
    if !w.is_empty() && !word_is(w, ON) && !word_is(w, OFF) {
        let prog = w;
        // ENVARC: names have up to 16 letters, digits or _.
        let mut key = line_of(&["simple_"]);
        for c in prog.chars().filter(|c| c.is_ascii_alphanumeric()).take(9) {
            let mut b = [0u8; 4];
            key.push(c.to_ascii_lowercase().encode_utf8(&mut b));
        }
        if word_is(rest, ON) || word_is(rest, OFF) {
            keep(key.as_str(), if word_is(rest, ON) { "on" } else { "off" });
        }
        let now = now_text(key.as_str().as_bytes());
        let on = if now.is_empty() { simple_on() } else { now.eq_ignore_ascii_case("on") };
        println!(
            "{} {}: {}{}",
            tr("Jednostavno za", "Simple for"),
            prog,
            if on { tr("uključeno", "on") } else { tr("isključeno", "off") },
            if now.is_empty() { tr(" (kao ceo sistem)", " (as the whole system)") } else { Txt::new() }
        );
        return;
    }
    if word_is(w, ON) && !simple_on() {
        // What was there before, for SIMPLE OFF.
        let expert = now_text(b"expert");
        let fx = now_text(b"effects");
        keep("simplebefore", line_of(&[if expert.is_empty() { "off" } else { expert }, ","]).as_str());
        keep("simplefx", if fx.is_empty() { "calm" } else { fx.split(' ').next().unwrap_or("calm") });
        keep("expert", "off");
        crate::effects_to("calm");
        keep("simple", "on");
    } else if word_is(w, OFF) && simple_on() {
        let before = now_text(b"simplebefore");
        let expert = before.split(',').next().unwrap_or("off");
        keep("expert", if expert.is_empty() { "off" } else { expert });
        let fx = now_text(b"simplefx");
        crate::effects_to(if fx.is_empty() { "calm" } else { fx });
        keep("simple", "off");
    }
    let on = simple_on();
    println!("{} {}", tr("Jednostavno:", "Simple:"), if on { tr("uključeno", "on") } else { tr("isključeno", "off") });
    if on {
        println!(
            "{}",
            tr(
                "Stručno je isključeno, efekti su mirni, HELP daje kratak spisak (HELP FULL: sve).",
                "Expert is off, the effects are calm, HELP gives the short list (HELP FULL: all)."
            )
        );
    }
    println!(
        "{}",
        tr(
            "SIMPLE ON|OFF za ceo sistem; SIMPLE <program> ON|OFF za jedan program. Ispod: EXPERT, EFFECTS, EASIER.",
            "SIMPLE ON|OFF for the whole system; SIMPLE <program> ON|OFF for one program. Underneath: EXPERT, EFFECTS, EASIER."
        )
    );
}

// -------------------------------------------------------------- TITLES

/// (kind, SR name, EN name, line 2 SR, line 2 EN, style: font, size,
/// colour as ASS &HBBGGRR, outline, place 2 = bottom, 5 = middle, 8 = top).
const TITLES: [(&str, &str, &str, &str, &str, &str, u32, &str, u32, u32); 5] = [
    (
        "slava",
        "Slava",
        "Slava (family saint's day)",
        "Srećna slava!",
        "A happy slava!",
        "DejaVu Serif",
        64,
        "&H0030B0E0",
        3,
        5,
    ),
    (
        "vencanje",
        "Venčanje",
        "Wedding",
        "Živeli mladenci!",
        "To the newlyweds!",
        "DejaVu Serif",
        60,
        "&H00FFFFFF",
        2,
        2,
    ),
    ("matura", "Matura", "Graduation", "Generacija", "Class of", "DejaVu Sans", 58, "&H0000D7FF", 3, 8),
    ("priredba", "Školska priredba", "School show", "Priredba", "The show", "DejaVu Sans", 56, "&H00FFC000", 3, 8),
    (
        "dnevnik",
        "Dnevnik 80-ih",
        "1980s evening news",
        "Dnevnik",
        "The news",
        "DejaVu Sans Mono",
        52,
        "&H00FFFFFF",
        0,
        2,
    ),
];

fn kind_of(w: &str) -> Option<usize> {
    let w = if w.eq_ignore_ascii_case("venčanje") || w.eq_ignore_ascii_case("wedding") {
        "vencanje"
    } else if w.eq_ignore_ascii_case("graduation") {
        "matura"
    } else if w.eq_ignore_ascii_case("school") || w.eq_ignore_ascii_case("show") {
        "priredba"
    } else if w.eq_ignore_ascii_case("news") {
        "dnevnik"
    } else {
        w
    };
    TITLES.iter().position(|t| t.0.eq_ignore_ascii_case(w))
}

/// File name from the text: letters and digits, the rest as one dash.
fn slug(kind: &str, text: &str) -> Txt {
    let mut t = line_of(&["DH0:Videos/titles/", kind, "-"]);
    let mut dash = false;
    let mut n = 0;
    for c in text.chars() {
        let c = match c {
            'č' | 'ć' | 'Č' | 'Ć' => 'c',
            'š' | 'Š' => 's',
            'ž' | 'Ž' => 'z',
            'đ' | 'Đ' => 'd',
            c => c.to_ascii_lowercase(),
        };
        if c.is_ascii_alphanumeric() {
            let mut b = [0u8; 4];
            t.push(c.encode_utf8(&mut b));
            dash = false;
            n += 1;
        } else if !dash && n > 0 {
            t.push("-");
            dash = true;
        }
        if n >= 24 {
            break;
        }
    }
    if n == 0 {
        t.push("naslov");
    }
    t.push(".ass");
    t
}

static mut OUT: [u8; 2048] = [0; 2048];

pub fn titles(shell: &mut Shell, arg: &str) {
    let (w, rest) = first(arg);
    let Some(k) = kind_of(w) else {
        println!(
            "{}",
            tr("Srpski naslovi (VIDEO TITLE <vrsta> <tekst>):", "Serbian titles (VIDEO TITLE <kind> <text>):")
        );
        for t in TITLES.iter() {
            println!("  {:<10} {:<28} {}", t.0, tr(t.1, t.2).as_str(), tr(t.3, t.4));
        }
        println!(
            "{}",
            tr(
                "Naslov je .ass fajl u DH0:Videos/titles/; NeoFilm, FFmpeg i mpv ga prikazuju ili upisuju u video.",
                "A title is an .ass file in DH0:Videos/titles/; NeoFilm, FFmpeg and mpv show it or burn it in."
            )
        );
        return;
    };
    let t = TITLES[k];
    let text = if rest.is_empty() { tr(t.3, t.4) } else { line_of(&[rest]) };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    let mut n = 0;
    let mut put = |s: &str| {
        let m = s.len().min(out.len() - n);
        out[n..n + m].copy_from_slice(&s.as_bytes()[..m]);
        n += m;
    };
    let mut d = [0u8; 20];
    put("[Script Info]\nTitle: Neo ");
    put(t.1);
    put("\nScriptType: v4.00+\nPlayResX: 1920\nPlayResY: 1080\n\n[V4+ Styles]\n");
    put("Format: Name, Fontname, Fontsize, PrimaryColour, OutlineColour, BackColour, Bold, Outline, Shadow, Alignment, MarginV\n");
    put("Style: Neo,");
    put(t.5);
    put(",");
    put(crate::bridges::num(t.6 as u64, &mut d));
    put(",");
    put(t.7);
    // The 1980s news title: plain white, no outline; the others: a dark outline.
    put(if t.0 == "dnevnik" { ",&H00803000,&H00803000,1,0,0," } else { ",&H00202020,&H80000000,1," });
    if t.0 != "dnevnik" {
        put(crate::bridges::num(t.8 as u64, &mut d));
        put(",2,");
    }
    put(crate::bridges::num(t.9 as u64, &mut d));
    put(",80\n\n[Events]\nFormat: Layer, Start, End, Style, Text\n");
    // Five seconds, faded in and out, from the start of the clip.
    put("Dialogue: 0,0:00:00.00,0:00:05.00,Neo,{\\fad(400,400)}");
    put(text.as_str());
    put("\n");
    let path = slug(t.0, text.as_str());
    if shell.put_quiet(path.as_str(), &out[..n]) {
        println!("{} {} ({})", tr("Naslov:", "Title:"), path.as_str(), tr(t.1, t.2));
        println!(
            "{}",
            tr(
                "Probaj: mpv video.mp4 --sub-file=<naslov>; upis u video: ffmpeg -i video.mp4 -vf ass=<naslov> novi.mp4",
                "Try: mpv video.mp4 --sub-file=<title>; burn in: ffmpeg -i video.mp4 -vf ass=<title> new.mp4"
            )
        );
    } else {
        println!("{} {}", tr("Ne mogu da zapišem", "Cannot write"), path.as_str());
    }
}
