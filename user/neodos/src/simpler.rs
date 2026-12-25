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
pub(crate) const TITLES: [(&str, &str, &str, &str, &str, &str, u32, &str, u32, u32); 6] = [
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
    // Step 1096: the Yugo VHS look, yellow letters and PLAY in the corner
    // as on a home video recorder of the 1980s.
    ("vhs", "Yugo VHS", "Yugo VHS", "Leto 1987.", "Summer 1987", "DejaVu Sans Mono", 54, "&H0000E8FF", 2, 1),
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
    } else if w.eq_ignore_ascii_case("yugo") || w.eq_ignore_ascii_case("video") {
        "vhs"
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

/// Writes a title of kind `k` (TITLES) to DH0:Videos/titles/ and gives
/// its path; `cyr` writes the text in Cyrillic (step 1096).
pub(crate) fn make_title(shell: &Shell, k: usize, text: &str, cyr: bool) -> Option<Txt> {
    let t = TITLES[k];
    let mut text = if text.trim().is_empty() { tr(t.3, t.4) } else { line_of(&[text.trim()]) };
    let latin = line_of(&[text.as_str()]);
    if cyr {
        let mut buf = [0u8; 200];
        let n = crate::clip::to_cyrillic(text.as_str(), &mut buf);
        if let Ok(c) = core::str::from_utf8(&buf[..n]) {
            text = line_of(&[c]);
        }
    }
    // Safe: one command at a time; the buffer is the titles' while it runs.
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
    if t.0 == "vhs" {
        // The recorder's PLAY in the top left corner, no fade.
        put("Dialogue: 0,0:00:00.00,0:00:05.00,Neo,{\\an7}PLAY \u{25B6}\n");
        put("Dialogue: 0,0:00:00.00,0:00:05.00,Neo,");
    } else {
        // Five seconds, faded in and out, from the start of the clip.
        put("Dialogue: 0,0:00:00.00,0:00:05.00,Neo,{\\fad(400,400)}");
    }
    put(text.as_str());
    put("\n");
    // The name comes from the Latin text, cir- first for the Cyrillic one.
    let base = line_of(&[if cyr { "cir " } else { "" }, latin.as_str()]);
    let path = slug(t.0, base.as_str());
    shell.put_quiet(path.as_str(), &out[..n]).then_some(path)
}

pub fn titles(shell: &mut Shell, arg: &str) {
    let (w, rest) = first(arg);
    let Some(k) = kind_of(w) else {
        println!(
            "{}",
            tr(
                "Srpski naslovi (VIDEO TITLE <vrsta> [CIR] <tekst>):",
                "Serbian titles (VIDEO TITLE <kind> [CIR] <text>):"
            )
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
    // VIDEO TITLE <kind> CIR <text>: the text in Cyrillic (step 1096).
    let (cyr, rest) = match first(rest) {
        (c, r) if c.eq_ignore_ascii_case("cir") || c.eq_ignore_ascii_case("cyr") => (true, r),
        _ => (false, rest),
    };
    if let Some(path) = make_title(shell, k, rest, cyr) {
        println!("{} {} ({})", tr("Naslov:", "Title:"), path.as_str(), tr(t.1, t.2));
        println!(
            "{}",
            tr(
                "Probaj: mpv video.mp4 --sub-file=<naslov>; upis u video: ffmpeg -i video.mp4 -vf ass=<naslov> novi.mp4",
                "Try: mpv video.mp4 --sub-file=<title>; burn in: ffmpeg -i video.mp4 -vf ass=<title> new.mp4"
            )
        );
    } else {
        println!(
            "{}",
            tr("Ne mogu da zapišem naslov u DH0:Videos/titles/", "Cannot write the title to DH0:Videos/titles/")
        );
    }
}

// ------------------------------------------------- TIMER and STOPWATCH

/// Seconds from "5", "5m", "90s", "1:30" or "1h".
fn seconds_of(w: &str) -> Option<u64> {
    let w = w.trim();
    if let Some((m, s)) = w.split_once(':') {
        return Some(m.parse::<u64>().ok()? * 60 + s.parse::<u64>().ok()?);
    }
    let (num, unit) = w.split_at(w.find(|c: char| !c.is_ascii_digit()).unwrap_or(w.len()));
    let n = num.parse::<u64>().ok()?;
    match unit {
        "" | "m" | "min" => Some(n * 60),
        "s" | "sek" | "sec" => Some(n),
        "h" | "č" | "c" => Some(n * 3600),
        _ => None,
    }
}

/// TIMER <minutes|m:ss|90s|1h> | OFF (SR `TAJMER`, step 996, first part):
/// the desk keeps the time, so Neo DOS can be closed or busy; when it is
/// up a notification comes and Dijana says so.
/// Inspired by: the Puma Phone's stopwatch and timer (2010), the kitchen
/// timer gadget of Windows Vista's sidebar (2007).
pub fn timer(arg: &str) {
    let w = arg.trim();
    if word_is(w, &["off", "stop", "stani", "isklj"]) {
        neo_rt::tell_desk(neo_rt::DESK_MORE, 9, 0);
        keep("timerend", "none");
        println!("{}", tr("Tajmer je zaustavljen.", "The timer is stopped."));
        return;
    }
    let Some(secs) = seconds_of(w).filter(|&s| (1..=86_400).contains(&s)) else {
        let end = now_text(b"timerend").parse::<u64>().unwrap_or(0);
        let now = neo_rt::clock();
        if end > now {
            println!("{} {}:{:02}", tr("Tajmer: ostalo", "Timer: left"), (end - now) / 60, (end - now) % 60);
        }
        println!(
            "{}",
            tr(
                "TIMER <minuta|m:ss|90s|1h> ili TIMER OFF; STOPWATCH START|LAP|STOP štoperica.",
                "TIMER <minutes|m:ss|90s|1h> or TIMER OFF; STOPWATCH START|LAP|STOP a stopwatch."
            )
        );
        return;
    };
    neo_rt::tell_desk(neo_rt::DESK_MORE, 9, secs);
    let mut d = [0u8; 20];
    keep("timerend", crate::bridges::num(neo_rt::clock() + secs, &mut d));
    println!(
        "{} {}:{:02}. {}",
        tr("Tajmer:", "Timer:"),
        secs / 60,
        secs % 60,
        tr("Obaveštenje stiže i kad je Neo DOS zatvoren.", "The notification comes even with Neo DOS closed.")
    );
}

/// STOPWATCH START|LAP|STOP (SR `STOPERICA`, step 996, first part), in
/// tenths of a second from the processor's clock.
pub fn stopwatch(arg: &str) {
    use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static START: AtomicU64 = AtomicU64::new(0);
    static LAST: AtomicU64 = AtomicU64::new(0);
    static LAP: AtomicU64 = AtomicU64::new(0);
    let (t, hz) = crate::ticks();
    let tenths = |a: u64| t.saturating_sub(a) * 10 / hz.max(1);
    let show = |x: u64| {
        let mut out = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut out, format_args!("{}:{:02}.{}", x / 600, x / 10 % 60, x % 10));
        out
    };
    let w = arg.trim();
    let start = START.load(Relaxed);
    if word_is(w, &["start", "kreni"]) || (w.is_empty() && start == 0) {
        START.store(t.max(1), Relaxed);
        LAST.store(t.max(1), Relaxed);
        LAP.store(0, Relaxed);
        println!(
            "{}",
            tr(
                "Štoperica radi. STOPWATCH LAP krug, STOPWATCH STOP kraj.",
                "The stopwatch runs. STOPWATCH LAP a lap, STOPWATCH STOP the end."
            )
        );
    } else if start == 0 {
        println!("STOPWATCH START|LAP|STOP");
    } else if word_is(w, &["lap", "krug"]) {
        let n = LAP.fetch_add(1, Relaxed) + 1;
        let lap = tenths(LAST.swap(t, Relaxed));
        println!(
            "{} {}: {} ({} {})",
            tr("Krug", "Lap"),
            n,
            show(lap).as_str(),
            tr("ukupno", "total"),
            show(tenths(start)).as_str()
        );
    } else if word_is(w, &["stop", "stani"]) {
        println!("{} {}", tr("Štoperica:", "Stopwatch:"), show(tenths(start)).as_str());
        START.store(0, Relaxed);
    } else {
        println!("{} {}", tr("Štoperica radi:", "The stopwatch runs:"), show(tenths(start)).as_str());
    }
}

// -------------------------------------------------------------- LAYOUT

/// LAYOUT CLASSIC|WINDOWS (SR `RASPORED KLASICNI|WINDOWS`, step 1357,
/// first part): where things are, apart from the look (how they are
/// drawn). *Classic Neo*: the menu bar on top, the Neo menu, the Bar.
/// *Windows layout*: no menu bar on top, the Bar at the bottom with the
/// Neo button on its left as the start button, the Win key opens the Neo
/// menu and Alt+F4 closes the window in front (Alt+F4 works in both).
/// No restart. Inspired by: Zorin OS layouts (Zorin Group, 2009 on),
/// AnduinOS 2.0 (2026), the classic Mac OS menu bar (Apple, 1984).
pub fn layout(arg: &str) {
    let w = arg.trim();
    let windows = word_is(w, &["windows", "win"]);
    let classic = word_is(w, &["classic", "klasicni", "klasični", "neo"]);
    if windows || classic {
        keep("layout", if windows { "windows" } else { "classic" });
        crate::setenv(if windows { "save menubar off" } else { "save menubar on" });
    }
    let now = now_text(b"layout");
    let is_windows = now.eq_ignore_ascii_case("windows");
    println!(
        "{} {}",
        tr("Raspored:", "Layout:"),
        if is_windows { tr("Windows", "Windows") } else { tr("klasični Neo", "Classic Neo") }
    );
    println!(
        "{}",
        if is_windows {
            tr(
                "Bez trake menija gore; Neo dugme levo na Traci je start, Win taster otvara Neo meni, Alt+F4 zatvara prozor.",
                "No menu bar on top; the Neo button on the left of the Bar is the start, the Win key opens the Neo menu, Alt+F4 closes a window.",
            )
        } else {
            tr(
                "Traka menija gore, Neo meni i Traka dole; Alt+F4 i ovde zatvara prozor.",
                "The menu bar on top, the Neo menu and the Bar below; Alt+F4 closes a window here too.",
            )
        }
    );
    println!(
        "{}",
        tr(
            "LAYOUT CLASSIC|WINDOWS; izgled (LOOK) ide uz oba rasporeda.",
            "LAYOUT CLASSIC|WINDOWS; any look (LOOK) goes with either layout."
        )
    );
}
