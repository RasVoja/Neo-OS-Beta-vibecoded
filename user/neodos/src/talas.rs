//! `TALAS` / `WAVE` (step 867, first part): the core of Wave, Gramophone's
//! Edit mode, in Neo DOS over `neo-wave.library`. One sound is open at a
//! time, kept as 16-bit mono at 24 kHz (20 seconds at most for now):
//! open a WAV, look at it, cut, fade, normalise, echo, undo, play it
//! through hardware call 40 and save it. `RITAM` (Ritam 8) and `KISELINA`
//! (Kiselina 3) make beats and bass lines into it (step 871); `SAMPLES`
//! writes and opens the CC0 sounds of `SAMPLES:` (step 872).
//!
//! The Audacity engine and the Gramophone window come with the Linux box;
//! the commands stay the same, so scripts and Neo BASIC keep working.
//!
//! Inspired by: Audacity (2000), Sound Forge (Sonic Foundry, 1993), Cool
//! Edit (Syntrillium, 1996), AudioMaster (Aegis, Amiga, 1987); the drum
//! machines and bass synths of 1980 and 1981; Freesound (2005) for the
//! idea of a pack with credits.

use crate::{tr, Shell, KEYBOARD};
use neo_rt::{print, println};
use neo_wave::{Curve, Drum, RATE};

/// 20 seconds at 24 kHz.
const MAX: usize = 20 * RATE as usize;
static mut WORK: [i16; MAX] = [0; MAX];
static mut UNDO: [i16; MAX] = [0; MAX];
/// A whole file for SAVE: its name, the header and the samples.
static mut OUT: [u8; 2 * MAX + 200] = [0; 2 * MAX + 200];
/// What hardware call 40 gets: one second of samples.
static mut CLIP: [u8; 2 * RATE as usize] = [0; 2 * RATE as usize];
static mut LEN: usize = 0;
/// How long the kept sound is; `NO_UNDO` when there is none.
static mut UNDO_LEN: usize = NO_UNDO;
const NO_UNDO: usize = usize::MAX;
static mut NAME: [u8; 48] = [0; 48];
static mut NAME_LEN: usize = 0;

fn work() -> &'static mut [i16; MAX] {
    unsafe { &mut *core::ptr::addr_of_mut!(WORK) }
}

fn len() -> usize {
    unsafe { LEN }
}

fn set_len(n: usize) {
    unsafe { LEN = n.min(MAX) }
}

fn name() -> &'static str {
    let b = unsafe { &*core::ptr::addr_of!(NAME) };
    core::str::from_utf8(&b[..unsafe { NAME_LEN }]).unwrap_or("")
}

fn set_name(n: &str) {
    let b = unsafe { &mut *core::ptr::addr_of_mut!(NAME) };
    let mut k = n.len().min(b.len());
    while !n.is_char_boundary(k) {
        k -= 1;
    }
    b[..k].copy_from_slice(&n.as_bytes()[..k]);
    unsafe { NAME_LEN = k };
}

/// Keeps the sound as it is, for UNDO (one step back, as Cool Edit's
/// first versions).
fn keep_undo() {
    let u = unsafe { &mut *core::ptr::addr_of_mut!(UNDO) };
    let n = len();
    u[..n].copy_from_slice(&work()[..n]);
    unsafe { UNDO_LEN = n };
}

fn ms_arg(w: Option<&str>) -> Option<u64> {
    let w = w?.trim_end_matches("ms");
    if let Some(s) = w.strip_suffix('s') {
        return s.parse::<u64>().ok().map(|v| v * 1000);
    }
    w.parse().ok()
}

/// `a b` in milliseconds, as samples snapped to zero crossings; the
/// whole sound when none are given.
fn span(words: &mut core::str::SplitWhitespace) -> Option<(usize, usize)> {
    let s = &work()[..len()];
    match (words.next(), words.next()) {
        (None, _) => Some((0, s.len())),
        (Some(a), Some(b)) => {
            let (a, b) = (ms_arg(Some(a))?, ms_arg(Some(b))?);
            let (a, b) = (neo_wave::snap(s, neo_wave::at(a)), neo_wave::snap(s, neo_wave::at(b)));
            (a < b).then_some((a, b.min(s.len())))
        }
        _ => None,
    }
}

fn need_sound() -> bool {
    if len() == 0 {
        println!(
            "TALAS: {}",
            tr(
                "nema zvuka. TALAS OPEN <fajl.wav>, TALAS NEW <ms>, RITAM, KISELINA ili SAMPLES <ime>.",
                "no sound. TALAS OPEN <file.wav>, TALAS NEW <ms>, RITAM, KISELINA or SAMPLES <name>."
            )
        );
        return false;
    }
    true
}

pub fn talas(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    let mut words = arg.split_whitespace();
    let first = words.next().unwrap_or("");
    let is = |w: &str| first.eq_ignore_ascii_case(w);
    if first.is_empty() || is("info") {
        info();
        if first.is_empty() {
            println!(
                "{}",
                tr(
                    "TALAS OPEN <fajl> | NEW <ms> | VIEW [od do] | PLAY [od do] | CUT od do | KEEP od do | SILENCE od do | FADE IN|OUT <ms> [LINEAR|LOG|S] | GAIN <%> | NORMALIZE | REVERSE | ECHO <ms> <%> | TRIM | UNDO | SAVE <fajl>  (vreme u ms ili 2s)",
                    "TALAS OPEN <file> | NEW <ms> | VIEW [from to] | PLAY [from to] | CUT from to | KEEP from to | SILENCE from to | FADE IN|OUT <ms> [LINEAR|LOG|S] | GAIN <%> | NORMALIZE | REVERSE | ECHO <ms> <%> | TRIM | UNDO | SAVE <file>  (times in ms or 2s)"
                )
            );
        }
        return;
    }
    if is("open") || is("otvori") {
        open(shell, words.next().unwrap_or(""));
        return;
    }
    if is("new") || is("novi") {
        let n = neo_wave::at(ms_arg(words.next()).unwrap_or(1000)).min(MAX);
        keep_undo();
        neo_wave::silence(work(), 0, n);
        set_len(n);
        set_name("new.wav");
        info();
        return;
    }
    if is("save") || is("snimi") {
        save(shell, words.next().unwrap_or(""));
        return;
    }
    if is("undo") || is("vrati") {
        let kept = unsafe { core::mem::replace(&mut *core::ptr::addr_of_mut!(UNDO_LEN), NO_UNDO) };
        match (kept != NO_UNDO).then_some(kept) {
            Some(n) => {
                let u = unsafe { &*core::ptr::addr_of!(UNDO) };
                work()[..n].copy_from_slice(&u[..n]);
                set_len(n);
                println!("TALAS: {}", tr("vraćeno jedan korak.", "one step undone."));
                info();
            }
            None => println!("TALAS: {}", tr("nema šta da se vrati.", "nothing to undo.")),
        }
        return;
    }
    if !need_sound() {
        return;
    }
    if is("view") || is("pogled") {
        let Some((a, b)) = span(&mut words) else { return bad() };
        view(a, b);
        return;
    }
    if is("play") || is("pusti") {
        let Some((a, b)) = span(&mut words) else { return bad() };
        play(a, b);
        return;
    }
    let n = len();
    let done: (&str, &str) = if is("cut") || is("iseci") {
        let Some((a, b)) = span(&mut words) else { return bad() };
        keep_undo();
        set_len(neo_wave::cut(work(), n, a, b));
        ("isečeno", "cut")
    } else if is("keep") || is("zadrzi") || is("zadrži") {
        let Some((a, b)) = span(&mut words) else { return bad() };
        keep_undo();
        set_len(neo_wave::keep(work(), n, a, b));
        ("zadržan deo", "kept the part")
    } else if is("silence") || is("tisina") || is("tišina") {
        let Some((a, b)) = span(&mut words) else { return bad() };
        keep_undo();
        neo_wave::silence(&mut work()[..n], a, b);
        ("utišano", "silenced")
    } else if is("fade") {
        let way = words.next().unwrap_or("");
        let out = way.eq_ignore_ascii_case("out") || way.eq_ignore_ascii_case("utisaj");
        let Some(ms) = ms_arg(words.next()) else { return bad() };
        let curve = words.next().and_then(Curve::parse).unwrap_or(Curve::Linear);
        let k = neo_wave::at(ms).min(n);
        keep_undo();
        if out {
            neo_wave::fade(&mut work()[..n], n - k, n, true, curve);
        } else {
            neo_wave::fade(&mut work()[..n], 0, k, false, curve);
        }
        if out {
            ("utišavanje na kraju", "faded out")
        } else {
            ("pojačavanje na početku", "faded in")
        }
    } else if is("gain") || is("jacina") || is("jačina") {
        let Some(p) = words.next().and_then(|w| w.trim_end_matches('%').parse::<u32>().ok()) else { return bad() };
        keep_undo();
        neo_wave::gain(&mut work()[..n], p.min(1000));
        ("jačina promenjena", "gain changed")
    } else if is("normalize") || is("normalizuj") {
        keep_undo();
        let p = neo_wave::normalize(&mut work()[..n]);
        println!("TALAS: {} {} %", tr("pojačanje", "gain"), p);
        ("normalizovano na -0,3 dB", "normalised to -0.3 dB")
    } else if is("reverse") || is("unazad") {
        keep_undo();
        neo_wave::reverse(&mut work()[..n]);
        ("okrenuto unazad", "reversed")
    } else if is("echo") || is("eho") {
        let Some(ms) = ms_arg(words.next()) else { return bad() };
        let p = words.next().and_then(|w| w.trim_end_matches('%').parse::<u32>().ok()).unwrap_or(40);
        keep_undo();
        neo_wave::echo(&mut work()[..n], neo_wave::at(ms), p.min(95));
        ("eho dodat", "echo added")
    } else if is("trim") || is("skrati") {
        let (a, b) = neo_wave::sound_span(&work()[..n], 300);
        keep_undo();
        set_len(neo_wave::keep(work(), n, a, b));
        ("tišina na krajevima skinuta", "silence at the ends trimmed")
    } else {
        return bad();
    };
    println!("TALAS: {}.", tr(done.0, done.1));
    info();
}

fn bad() {
    println!("TALAS: {}", tr("ne razumem. TALAS pokazuje komande.", "I do not understand. TALAS shows the commands."));
}

/// Name, length, peak and loudness.
pub fn info() {
    if len() == 0 {
        println!("{}", tr("Talas: nema otvorenog zvuka.", "Wave: no sound open."));
        return;
    }
    let s = &work()[..len()];
    let pk = neo_wave::db_tenths(neo_wave::peak(s) as f32);
    let rms = neo_wave::db_tenths(neo_wave::rms(s));
    let ms = neo_wave::ms(s.len());
    let undo = if unsafe { UNDO_LEN != NO_UNDO } { tr(", UNDO moguć", ", UNDO possible") } else { tr("", "") };
    println!(
        "{} {}: {}.{:03} s, 24 kHz mono, {} {}{}.{} dB, {} {}{}.{} dB{}",
        tr("Talas", "Wave"),
        name(),
        ms / 1000,
        ms % 1000,
        tr("vrh", "peak"),
        if pk < 0 { "-" } else { "" },
        pk.unsigned_abs() / 10,
        pk.unsigned_abs() % 10,
        tr("glasnoća (RMS)", "loudness (RMS)"),
        if rms < 0 { "-" } else { "" },
        rms.unsigned_abs() / 10,
        rms.unsigned_abs() % 10,
        undo
    );
}

/// The wave in 9 rows of text, 64 columns (the window comes with the
/// Gramophone's Edit mode).
fn view(a: usize, b: usize) {
    let s = &work()[a..b];
    let mut cols = [(0i16, 0i16); 64];
    neo_wave::peaks(s, &mut cols);
    for row in 0..9i32 {
        // Row 0 is the top (+32767), row 4 zero, row 8 the bottom.
        let hi = 32768 - row * 8192 + 4096;
        let lo = hi - 8192;
        print!("  |");
        for &(mn, mx) in cols.iter() {
            let (mn, mx) = (mn as i32, mx as i32);
            let on = mx >= lo && mn < hi;
            print!(
                "{}",
                if on {
                    "#"
                } else if row == 4 {
                    "-"
                } else {
                    " "
                }
            );
        }
        println!("|");
    }
    let (ma, mb) = (neo_wave::ms(a), neo_wave::ms(b));
    println!("  {} ms{:>56}{} ms", ma, "", mb);
}

/// Plays `a..b`, one second a call.
fn play(a: usize, b: usize) {
    let s = &work()[..len()];
    let clip = unsafe { &mut *core::ptr::addr_of_mut!(CLIP) };
    let mut at = a;
    let mut last = [0u8; 100];
    let mut last_n = 0;
    while at < b {
        let n = (b - at).min(RATE as usize);
        for (k, v) in s[at..at + n].iter().enumerate() {
            clip[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
        }
        let got = match neo_rt::hardware(KEYBOARD, 40, &mut clip[..2 * n]) {
            Ok(g) => g.min(2 * n).min(last.len()),
            Err(e) => {
                println!("TALAS PLAY: {:?}", e);
                0
            }
        };
        last[..got].copy_from_slice(&clip[..got]);
        last_n = got;
        let said = core::str::from_utf8(&last[..last_n]).unwrap_or("");
        if !said.starts_with("Played") {
            break;
        }
        at += n;
    }
    let said = core::str::from_utf8(&last[..last_n]).unwrap_or("").trim_end();
    if said.starts_with("Played") || at >= b {
        println!("{} {} ms.", tr("Talas pustio:", "Wave played:"), neo_wave::ms(at - a));
    } else if said.starts_with("Sound: nothing") {
        println!(
            "{}",
            tr("Zvuk: nema na čemu da se pusti (SOUND kaže zašto).", "Sound: nothing to play on (SOUND tells why).")
        );
    } else {
        println!("{}", said);
    }
}

fn open(shell: &Shell, file: &str) {
    let Some((v, path)) = shell.resolve(file).filter(|_| !file.is_empty()) else {
        println!("TALAS OPEN <{}>", tr("fajl.wav", "file.wav"));
        return;
    };
    let Ok(f) = neo_rt::open(crate::VOLUMES[v].1, path) else {
        println!("TALAS: {} {}", file, tr("ne postoji.", "does not exist."));
        return;
    };
    let mut head = [0u8; 4096];
    let got = neo_rt::read(f, &mut head, 0).unwrap_or(0);
    let format = match neo_wave::parse(&head[..got], usize::MAX / 2) {
        Ok(fm) => fm,
        Err(p) => {
            let _ = neo_rt::close(f);
            let (sr, en) = p.text();
            println!("TALAS: {}: {}.", file, tr(sr, en));
            return;
        }
    };
    keep_undo();
    let mut r = neo_wave::Reader::new(format);
    let mut chunk = [0u8; 16384];
    let (mut off, mut n, mut left) = (format.data as u64, 0usize, format.data_len);
    let mut full = false;
    while left > 0 {
        let want = left.min(chunk.len() - chunk.len() % format.frame_bytes());
        let k = match neo_rt::read(f, &mut chunk[..want], off) {
            Ok(0) | Err(_) => break,
            Ok(k) => k,
        };
        let k = k - k % format.frame_bytes();
        let (used, wrote) = r.push(&chunk[..k], &mut work()[n..]);
        n += wrote;
        if used < k || n >= MAX {
            full = true;
            break;
        }
        off += k as u64;
        left -= k;
    }
    let _ = neo_rt::close(f);
    set_len(n);
    set_name(file);
    println!(
        "{} {}: {} kHz, {} {}, {} {}.",
        tr("Otvoren", "Opened"),
        file,
        format.rate as f32 / 1000.0,
        format.bits,
        tr("bita", "bits"),
        format.channels,
        tr("kanala", "channels")
    );
    if full {
        println!(
            "{}",
            tr(
                "Talas za sada drži 20 sekundi; ostatak nije učitan.",
                "Wave holds 20 seconds for now; the rest was not read."
            )
        );
    }
    info();
}

fn save(shell: &Shell, file: &str) {
    if !need_sound() {
        return;
    }
    let Some((v, path)) = shell.resolve(file).filter(|_| !file.is_empty()) else {
        println!("TALAS SAVE <{}>", tr("fajl.wav", "file.wav"));
        return;
    };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    if path.len() > 150 {
        return bad();
    }
    out[..path.len()].copy_from_slice(path.as_bytes());
    let mut at = path.len();
    let s = &work()[..len()];
    out[at..at + 44].copy_from_slice(&neo_wave::header(s.len()));
    at += 44;
    for v in s {
        out[at..at + 2].copy_from_slice(&v.to_le_bytes());
        at += 2;
    }
    match neo_rt::put(crate::VOLUMES[v].1, &out[..at], path.len()) {
        Ok(_) => {
            set_name(file);
            println!("{} {} ({} {}).", tr("Snimljeno:", "Saved:"), file, at - path.len(), tr("bajtova", "bytes"));
        }
        Err(e) => Shell::say_write_error(path, e),
    }
}

/// Words like `TEMPO=120`.
fn key<'a>(arg: &'a str, k: &str) -> Option<&'a str> {
    arg.split_whitespace().find_map(|w| {
        let (a, b) = w.split_once('=')?;
        a.eq_ignore_ascii_case(k).then_some(b)
    })
}

/// `RITAM [TEMPO=n] [BARS=n] kick=x...x... snare=....x... ...` (step 871,
/// working name Ritam 8): the voices' patterns, `x` a hit, `X` accent.
/// With no patterns, a basic beat. The result is the open sound.
pub fn ritam(arg: &str) {
    let arg = arg.trim();
    if arg == "?" {
        println!("RITAM [TEMPO=<bpm>] [BARS=<n>] <{}>=<x.X> ... [PLAY]", tr("glas", "voice"));
        for d in Drum::ALL {
            let (w, sr, en) = d.names();
            println!("  {:<6} {}", w, tr(sr, en));
        }
        return;
    }
    let tempo = key(arg, "tempo").and_then(|t| t.parse().ok()).unwrap_or(120u32).clamp(40, 300);
    let bars = key(arg, "bars").or(key(arg, "takta")).and_then(|t| t.parse().ok()).unwrap_or(2usize).clamp(1, 8);
    let mut voices: [(Option<Drum>, &str); 8] = [(None, ""); 8];
    let mut nv = 0;
    for w in arg.split_whitespace() {
        if let Some((a, b)) = w.split_once('=') {
            if let Some(d) = Drum::parse(a) {
                if nv < voices.len() {
                    voices[nv] = (Some(d), b);
                    nv += 1;
                }
            }
        }
    }
    if nv == 0 {
        voices[0] = (Some(Drum::Kick), "X.......X.x.....");
        voices[1] = (Some(Drum::Snare), "....X.......X...");
        voices[2] = (Some(Drum::HatClosed), "x.x.x.x.x.x.x.x.");
        nv = 3;
    }
    let steps = voices[..nv].iter().map(|v| v.1.len()).max().unwrap_or(16).max(1);
    let one = neo_wave::step_len(tempo) * steps;
    let total = (one * bars).min(MAX);
    keep_undo();
    neo_wave::silence(work(), 0, total);
    let mut b = 0;
    while b < bars && (b + 1) * one <= MAX {
        for (d, p) in voices[..nv].iter() {
            if let Some(d) = d {
                neo_wave::pattern(&mut work()[..total], b * one, *d, p, tempo);
            }
        }
        b += 1;
    }
    set_len(total);
    set_name("ritam8.wav");
    println!(
        "Ritam 8: {} BPM, {} × {} {}, {} {}.",
        tempo,
        b,
        steps,
        tr("koraka", "steps"),
        tr("glasova:", "voices:"),
        nv
    );
    info();
    if arg.split_whitespace().any(|w| w.eq_ignore_ascii_case("play") || w.eq_ignore_ascii_case("pusti")) {
        play(0, len());
    }
}

/// `KISELINA C2 C2 C3 - D#2 ... [ACCENT=x...] [SLIDE=..x.] [TEMPO=n]`
/// (step 871, working name Kiselina 3).
pub fn kiselina(arg: &str) {
    let arg = arg.trim();
    let tempo = key(arg, "tempo").and_then(|t| t.parse().ok()).unwrap_or(125u32).clamp(40, 300);
    let accent = key(arg, "accent").or(key(arg, "akcenat")).unwrap_or("");
    let slide = key(arg, "slide").or(key(arg, "klizanje")).unwrap_or("");
    let mut notes = [0u8; 200];
    let mut n = 0;
    for w in arg.split_whitespace() {
        if w.contains('=') || w.eq_ignore_ascii_case("play") || w.eq_ignore_ascii_case("pusti") {
            continue;
        }
        if w != "-" && neo_wave::note_hz(w).is_none() {
            println!("KISELINA: {} {}", w, tr("nije nota (C2, D#2, Eb1 ili -).", "is not a note (C2, D#2, Eb1 or -)."));
            return;
        }
        if n + w.len() + 1 < notes.len() {
            notes[n..n + w.len()].copy_from_slice(w.as_bytes());
            notes[n + w.len()] = b' ';
            n += w.len() + 1;
        }
    }
    let line = if n == 0 {
        "C2 C2 C3 C2 - C2 D#2 C2 G1 G1 - C2 C3 - A#1 C2"
    } else {
        core::str::from_utf8(&notes[..n]).unwrap_or("")
    };
    let accent = if n == 0 && accent.is_empty() { "x...x...x.....x." } else { accent };
    let slide = if n == 0 && slide.is_empty() { "..x.......x....." } else { slide };
    let count = line.split_whitespace().count();
    let total = (neo_wave::step_len(tempo) * count).min(MAX);
    keep_undo();
    neo_wave::silence(work(), 0, total);
    neo_wave::bassline(&mut work()[..total], 0, line, accent, slide, tempo);
    set_len(total);
    set_name("kiselina3.wav");
    println!("Kiselina 3: {} {}, {} BPM.", count, tr("koraka", "steps"), tempo);
    info();
    if arg.split_whitespace().any(|w| w.eq_ignore_ascii_case("play") || w.eq_ignore_ascii_case("pusti")) {
        play(0, len());
    }
}

/// Where `SAMPLES:` points.
const PACK_DIR: &str = "samples/";

/// `SAMPLES LIST | MAKE | <name>` (step 872).
pub fn samples(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    if arg.is_empty() || arg.eq_ignore_ascii_case("list") || arg.eq_ignore_ascii_case("lista") {
        println!("{}", tr("SAMPLES: (DH0:samples/), CC0, napravio Neo:", "SAMPLES: (DH0:samples/), CC0, made by Neo:"));
        for (f, sr, en) in neo_wave::PACK {
            println!("  {:<22} {}", f, tr(sr, en));
        }
        println!(
            "{}",
            tr(
                "SAMPLES MAKE ih piše na disk, SAMPLES <ime> otvara jedan u Talasu.",
                "SAMPLES MAKE writes them to the disk, SAMPLES <name> opens one in Wave."
            )
        );
        return;
    }
    if arg.eq_ignore_ascii_case("make") || arg.eq_ignore_ascii_case("napravi") {
        let disk = crate::VOLUMES[crate::DH0].1;
        let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
        let mut made = 0;
        for (k, (f, _, _)) in neo_wave::PACK.iter().enumerate() {
            let n = neo_wave::make_pack(k, work());
            let mut at = 0;
            for part in [PACK_DIR, f] {
                out[at..at + part.len()].copy_from_slice(part.as_bytes());
                at += part.len();
            }
            let name_len = at;
            out[at..at + 44].copy_from_slice(&neo_wave::header(n));
            at += 44;
            for v in &work()[..n] {
                out[at..at + 2].copy_from_slice(&v.to_le_bytes());
                at += 2;
            }
            match neo_rt::put(disk, &out[..at], name_len) {
                Ok(_) => made += 1,
                Err(e) => {
                    Shell::say_write_error("samples/", e);
                    set_len(0);
                    return;
                }
            }
        }
        let credits = "samples/CREDITS.txt\
Neo SAMPLES: pack (step 872)\n\
Every sound here was made by neo-wave.library's synths (Ritam 8, Kiselina 3) from nothing: no recordings, no samples of other machines.\n\
License: CC0 1.0 (public domain). Use them anywhere, no credit needed.\n\
Inspired by: the drum machines and bass synths of 1980 and 1981; Freesound (Music Technology Group, 2005); the Amiga ST-01 sample disks.\n\
Sounds recorded by people (CC0 or CC-BY, with their names) come later, each with its line here.\n";
        let _ = neo_rt::put(disk, credits.as_bytes(), "samples/CREDITS.txt".len());
        set_len(0);
        unsafe { UNDO_LEN = NO_UNDO };
        println!(
            "{} {} {} DH0:samples/ (SAMPLES:), {}.",
            tr("Napravljeno", "Made"),
            made,
            tr("zvukova u", "sounds in"),
            tr("plus CREDITS.txt", "plus CREDITS.txt")
        );
        return;
    }
    // A name from the pack: open the file, or make it if it is not there.
    let want = arg.trim_end_matches(".wav");
    let Some(k) = neo_wave::PACK.iter().position(|(f, _, _)| f.trim_end_matches(".wav").eq_ignore_ascii_case(want))
    else {
        println!("SAMPLES: {} {}", arg, tr("nije u paketu (SAMPLES LIST).", "is not in the pack (SAMPLES LIST)."));
        return;
    };
    let mut p = [0u8; 64];
    let f = neo_wave::PACK[k].0;
    let full = "DH0:".len() + PACK_DIR.len() + f.len();
    p[..4].copy_from_slice(b"DH0:");
    p[4..4 + PACK_DIR.len()].copy_from_slice(PACK_DIR.as_bytes());
    p[4 + PACK_DIR.len()..full].copy_from_slice(f.as_bytes());
    let path = core::str::from_utf8(&p[..full]).unwrap_or("");
    if neo_rt::open(crate::VOLUMES[crate::DH0].1, &path[4..]).map(|h| neo_rt::close(h)).is_ok() {
        open(shell, path);
    } else {
        keep_undo();
        let n = neo_wave::make_pack(k, work());
        set_len(n);
        set_name(f);
        info();
    }
}
