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
use neo_wave::marks::Marks;
use neo_wave::{Curve, Drum, RATE};

/// 20 seconds at 24 kHz.
const MAX: usize = 20 * RATE as usize;
static mut WORK: [i16; MAX] = [0; MAX];
static mut UNDO: [i16; MAX] = [0; MAX];
/// A whole file for SAVE: its name, the header and the samples.
static mut OUT: [u8; 2 * MAX + 2000] = [0; 2 * MAX + 2000];
/// What hardware call 40 gets: one second of samples.
static mut CLIP: [u8; 2 * RATE as usize] = [0; 2 * RATE as usize];
static mut LEN: usize = 0;
/// How long the kept sound is; `NO_UNDO` when there is none.
static mut UNDO_LEN: usize = NO_UNDO;
static mut UNDO_MARKS: Marks = Marks::new();
/// BATCH works quietly: no INFO line, no undo per file.
static mut QUIET: bool = false;

fn quiet() -> bool {
    unsafe { QUIET }
}
const NO_UNDO: usize = usize::MAX;
static mut NAME: [u8; 48] = [0; 48];
static mut NAME_LEN: usize = 0;

/// Markers and regions of the open sound (step 867, kept in the WAV's
/// `cue ` and `adtl` chunks).
static mut MARKS: Marks = Marks::new();
/// Live preview (step 867): `TALAS TRY` works on a copy of at most five
/// seconds, plays it and leaves the sound as it was.
const PREVIEW_MAX: usize = 5 * RATE as usize;
static mut PREVIEW: [i16; PREVIEW_MAX] = [0; PREVIEW_MAX];
static mut PREVIEW_LEN: usize = 0;
static mut IN_PREVIEW: bool = false;
/// The last `TALAS TRY` effect and where it was heard, for APPLY and BYPASS.
static mut TRIED: [u8; 80] = [0; 80];
static mut TRIED_LEN: usize = 0;
static mut TRIED_SPAN: (usize, usize) = (0, 0);

fn preview() -> bool {
    unsafe { IN_PREVIEW }
}

fn marks() -> &'static mut Marks {
    unsafe { &mut *core::ptr::addr_of_mut!(MARKS) }
}

/// The samples being worked on: the sound, or the preview copy.
fn work() -> &'static mut [i16] {
    if preview() {
        unsafe { &mut *core::ptr::addr_of_mut!(PREVIEW) }
    } else {
        unsafe { &mut *core::ptr::addr_of_mut!(WORK) }
    }
}

fn len() -> usize {
    if preview() {
        unsafe { PREVIEW_LEN }
    } else {
        unsafe { LEN }
    }
}

fn set_len(n: usize) {
    if preview() {
        unsafe { PREVIEW_LEN = n.min(PREVIEW_MAX) }
    } else {
        unsafe { LEN = n.min(MAX) }
    }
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
    if preview() || quiet() {
        return;
    }
    let u = unsafe { &mut *core::ptr::addr_of_mut!(UNDO) };
    let n = len();
    u[..n].copy_from_slice(&work()[..n]);
    unsafe {
        UNDO_LEN = n;
        UNDO_MARKS = MARKS;
    }
}

fn ms_arg(w: Option<&str>) -> Option<u64> {
    let w = w?.trim_end_matches("ms");
    if let Some(s) = w.strip_suffix('s') {
        return s.parse::<u64>().ok().map(|v| v * 1000);
    }
    w.parse().ok()
}

/// A place: milliseconds (`1500`, `2s`) or the name of a marker (a
/// region's start; `name.end` its end).
fn place(w: &str) -> Option<usize> {
    if let Some(ms) = ms_arg(Some(w)) {
        return Some(neo_wave::snap(&work()[..len()], neo_wave::at(ms)));
    }
    let (name, end) = match w.strip_suffix(".end").or(w.strip_suffix(".kraj")) {
        Some(n) => (n, true),
        None => (w, false),
    };
    let m = marks().find(name)?;
    Some(if end { m.end() } else { m.at } as usize)
}

/// `a b` in milliseconds or marker names, as samples snapped to zero
/// crossings; a region's name alone is its stretch; nothing is the whole
/// sound.
fn span(words: &mut core::str::SplitWhitespace) -> Option<(usize, usize)> {
    let total = len();
    match (words.next(), words.next()) {
        (None, _) => Some((0, total)),
        (Some(r), None) => {
            let m = marks().find(r).filter(|m| m.is_region())?;
            Some((m.at as usize, (m.end() as usize).min(total)))
        }
        (Some(a), Some(b)) => {
            let (a, b) = (place(a)?, place(b)?);
            (a < b).then_some((a, b.min(total)))
        }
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
                    "TALAS OPEN <fajl> | NEW <ms> | VIEW [od do] | PLAY [od do] | CUT od do | KEEP od do | SILENCE od do | FADE IN|OUT <ms> [LINEAR|LOG|S] | GAIN <%> | NORMALIZE | REVERSE | ECHO <ms> <%> | TRIM | UNDO | SAVE <fajl> | MARK <ime> <mesto> | REGION <ime> od do | MARKS | UNMARK <ime>|ALL | SPLIT <fascikla/> | TRY <efekat> [AT od do] | BYPASS | APPLY | BATCH <šablon> <efekat>  (vreme u ms, 2s ili ime markera)",
                    "TALAS OPEN <file> | NEW <ms> | VIEW [from to] | PLAY [from to] | CUT from to | KEEP from to | SILENCE from to | FADE IN|OUT <ms> [LINEAR|LOG|S] | GAIN <%> | NORMALIZE | REVERSE | ECHO <ms> <%> | TRIM | UNDO | SAVE <file> | MARK <name> <place> | REGION <name> from to | MARKS | UNMARK <name>|ALL | SPLIT <folder/> | TRY <effect> [AT from to] | BYPASS | APPLY | BATCH <pattern> <effect>  (times in ms, 2s or a marker's name)"
                )
            );
        }
        return;
    }
    // The work on a whole sound happens in the room Edit of the Sound Box
    // (step 1743); these words open it there.
    if ["edit", "uredi", "window", "prozor", "bed", "podloga", "history", "istorija", "punch", "chains", "zbirke"]
        .iter()
        .any(|w| is(w))
    {
        let rest = arg[first.len()..].trim();
        let mut t = crate::Txt::new();
        t.push(match () {
            _ if is("bed") || is("podloga") => "bed ",
            _ if is("history") || is("istorija") => "history",
            _ if is("punch") => "punch",
            _ if is("chains") || is("zbirke") => "chains",
            _ if rest.is_empty() => "",
            _ => "open ",
        });
        if t.as_str().ends_with(' ') {
            t.push(rest);
        }
        return crate::boxwin::open(shell, crate::boxwin::Room::Edit, t.as_str().trim());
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
        marks().clear();
        set_name("new.wav");
        info();
        return;
    }
    if is("save") || is("sacuvaj") || is("snimi") {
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
                unsafe { MARKS = UNDO_MARKS };
                println!("TALAS: {}", tr("vraćeno jedan korak.", "one step undone."));
                info();
            }
            None => println!("TALAS: {}", tr("nema šta da se vrati.", "nothing to undo.")),
        }
        return;
    }
    if is("batch") || is("serija") {
        batch(shell, arg[first.len()..].trim());
        return;
    }
    if is("marks") || is("markeri") || is("regions") || is("regioni") {
        list_marks();
        return;
    }
    if !need_sound() {
        return;
    }
    if is("mark") || is("marker") {
        let (Some(name), Some(w)) = (words.next(), words.next()) else { return bad() };
        let Some(at) = place(w) else { return bad() };
        said_mark(marks().add(name, at as u32, 0, len() as u32), name, tr("marker", "marker"));
        return;
    }
    if is("region") {
        let Some(name) = words.next() else { return bad() };
        let (Some(a), Some(b)) = (words.next().and_then(place), words.next().and_then(place)) else { return bad() };
        if a >= b {
            return bad();
        }
        said_mark(marks().add(name, a as u32, (b - a) as u32, len() as u32), name, tr("region", "region"));
        return;
    }
    if is("unmark") || is("obrisi") || is("obriši") {
        let w = words.next().unwrap_or("");
        if w.eq_ignore_ascii_case("all") || w.eq_ignore_ascii_case("sve") {
            marks().clear();
            println!("TALAS: {}", tr("svi markeri i regioni obrisani.", "all markers and regions removed."));
        } else if marks().remove(w) {
            println!("TALAS: {} {}", w, tr("obrisan.", "removed."));
        } else {
            println!("TALAS: {} {}", w, tr("nije marker (TALAS MARKS).", "is not a marker (TALAS MARKS)."));
        }
        return;
    }
    if is("split") || is("razdvoji") {
        split(shell, words.next().unwrap_or(""));
        return;
    }
    if is("try") || is("probaj") {
        try_effect(shell, arg[first.len()..].trim());
        return;
    }
    if is("bypass") || is("bez") {
        let (a, b) = unsafe { TRIED_SPAN };
        if unsafe { TRIED_LEN } == 0 || b > len() {
            println!("TALAS: {}", tr("prvo TALAS TRY <efekat>.", "first TALAS TRY <effect>."));
            return;
        }
        println!("{} {}-{} ms", tr("Bez efekta:", "Bypass:"), neo_wave::ms(a), neo_wave::ms(b));
        play(a, b);
        return;
    }
    if is("apply") || is("primeni") {
        let n = unsafe { core::mem::replace(&mut *core::ptr::addr_of_mut!(TRIED_LEN), 0) };
        if n == 0 {
            println!("TALAS: {}", tr("prvo TALAS TRY <efekat>.", "first TALAS TRY <effect>."));
            return;
        }
        let mut line = [0u8; 80];
        line[..n].copy_from_slice(unsafe { &(&*core::ptr::addr_of!(TRIED))[..n] });
        let line = core::str::from_utf8(&line[..n]).unwrap_or("");
        println!("{} {}", tr("Primenjujem na ceo zvuk:", "Applying to the whole sound:"), line);
        talas(shell, line);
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
        if !preview() {
            marks().cut(a as u32, b as u32);
        }
        ("isečeno", "cut")
    } else if is("keep") || is("zadrzi") || is("zadrži") {
        let Some((a, b)) = span(&mut words) else { return bad() };
        keep_undo();
        set_len(neo_wave::keep(work(), n, a, b));
        if !preview() {
            marks().keep(a as u32, b as u32);
        }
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
        if !quiet() {
            println!("TALAS: {} {} %", tr("pojačanje", "gain"), p);
        }
        ("normalizovano na -0,3 dB", "normalised to -0.3 dB")
    } else if is("reverse") || is("unazad") {
        keep_undo();
        neo_wave::reverse(&mut work()[..n]);
        if !preview() {
            marks().reverse(n as u32);
        }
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
        if !preview() {
            marks().keep(a as u32, b as u32);
        }
        ("tišina na krajevima skinuta", "silence at the ends trimmed")
    } else {
        return bad();
    };
    if !quiet() {
        println!("TALAS: {}.", tr(done.0, done.1));
    }
    info();
}

fn bad() {
    println!("TALAS: {}", tr("ne razumem. TALAS pokazuje komande.", "I do not understand. TALAS shows the commands."));
}

/// Name, length, peak and loudness.
pub fn info() {
    if preview() || quiet() {
        return;
    }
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
/// The tempo the last RITAM or KISELINA was made at (step 610), else 120.
static TEMPO: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(120);

/// Whether the last PLAY reached the sound card (PLAY <folder> stops
/// and keeps its place when not).
static PLAYED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub fn played() -> bool {
    PLAYED.load(core::sync::atomic::Ordering::Relaxed)
}

fn play(a: usize, b: usize) {
    // Step 159: the sound in words, when ACCESS CAPTIONS is on.
    crate::access::caption("Zvuk: Talas svira snimak", "Sound: Wave plays the recording");
    // Step 610: the animated corner dances to it: a0 3 is "music", a1 the
    // beat in milliseconds (the tempo RITAM or KISELINA used, else 120 a
    // minute) in the low 16 bits and how long it plays above them.
    let beat = 60_000 / TEMPO.load(core::sync::atomic::Ordering::Relaxed).clamp(40, 300) as u64;
    let ms = (b.saturating_sub(a) as u64) * 1000 / RATE as u64;
    neo_rt::tell_desk(neo_rt::ANIM, 3, beat | ms << 16);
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
    PLAYED.store(said.starts_with("Played") || at >= b, core::sync::atomic::Ordering::Relaxed);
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
    // Markers and regions: after the data (as Wave and most editors
    // write them), else before it.
    let mut tail = [0u8; 4096];
    let after = (format.data + format.data_len + (format.data_len & 1)) as u64;
    let t = neo_rt::read(f, &mut tail, after).unwrap_or(0);
    let _ = neo_rt::close(f);
    set_len(n);
    set_name(file);
    marks().read(&tail[..t], RATE, format.rate, n as u32);
    if marks().is_empty() && format.data > 20 {
        marks().read(&head[12..(format.data - 8).min(got)], RATE, format.rate, n as u32);
    }
    if quiet() {
        return;
    }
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
                "Ovde staje 20 sekundi; ceo zvuk: TALAS UREDI <fajl>.",
                "Here 20 seconds fit; the whole sound: TALAS EDIT <file>."
            )
        );
    }
    if !marks().is_empty() {
        println!("{} {}", marks().len(), tr("markera i regiona (TALAS MARKS).", "markers and regions (TALAS MARKS)."));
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
    let extra = marks().chunks_len();
    out[at..at + 44].copy_from_slice(&neo_wave::marks::header_with(s.len(), extra));
    at += 44;
    for v in s {
        out[at..at + 2].copy_from_slice(&v.to_le_bytes());
        at += 2;
    }
    at += marks().chunks(&mut out[at..]);
    match neo_rt::put(crate::VOLUMES[v].1, &out[..at], path.len()) {
        Ok(_) if quiet() => {}
        Ok(_) => {
            set_name(file);
            println!("{} {} ({} {}).", tr("Sačuvano:", "Saved:"), file, at - path.len(), tr("bajtova", "bytes"));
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
    TEMPO.store(tempo, core::sync::atomic::Ordering::Relaxed);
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
    TEMPO.store(tempo, core::sync::atomic::Ordering::Relaxed);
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

fn said_mark(r: Result<(), neo_wave::marks::MarkProblem>, name: &str, what: crate::Txt) {
    match r {
        Ok(()) => {
            let m = marks().find(name).copied().unwrap_or(neo_wave::marks::Mark::EMPTY);
            if m.is_region() {
                println!(
                    "TALAS: {} {} {}-{} ms.",
                    what,
                    name,
                    neo_wave::ms(m.at as usize),
                    neo_wave::ms(m.end() as usize)
                );
            } else {
                println!("TALAS: {} {} {} {} ms.", what, name, tr("na", "at"), neo_wave::ms(m.at as usize));
            }
        }
        Err(p) => {
            let (sr, en) = p.text();
            println!("TALAS: {}: {}.", name, tr(sr, en));
        }
    }
}

/// `TALAS MARKS`: the list, as Sound Forge's regions list.
fn list_marks() {
    if marks().is_empty() {
        println!(
            "{}",
            tr(
                "Talas: nema markera. TALAS MARK <ime> <mesto>, TALAS REGION <ime> od do.",
                "Wave: no markers. TALAS MARK <name> <place>, TALAS REGION <name> from to."
            )
        );
        return;
    }
    println!("{}", tr("Markeri i regioni:", "Markers and regions:"));
    for m in marks().iter() {
        let (a, b) = (neo_wave::ms(m.at as usize), neo_wave::ms(m.end() as usize));
        if m.is_region() {
            println!("  {:<17} {} {:>6}-{} ms ({} ms)", m.name(), tr("region", "region"), a, b, b - a);
        } else {
            println!("  {:<17} {} {:>6} ms", m.name(), tr("marker", "marker"), a);
        }
    }
}

/// Joins pieces into a path in `buf`.
fn join<'a>(buf: &'a mut [u8], parts: &[&str]) -> Option<&'a str> {
    let mut at = 0;
    for p in parts {
        if at + p.len() > buf.len() {
            return None;
        }
        buf[at..at + p.len()].copy_from_slice(p.as_bytes());
        at += p.len();
    }
    core::str::from_utf8(&buf[..at]).ok()
}

/// `TALAS SPLIT <folder/>`: each region saved as its own file (WaveLab's
/// *Save each region*, a long recording cut into tracks).
fn split(shell: &Shell, folder: &str) {
    let folder = if folder.is_empty() { "DH0:regions/" } else { folder };
    if !folder.ends_with('/') && !folder.ends_with(':') {
        println!("TALAS SPLIT <{}/>", tr("fascikla", "folder"));
        return;
    }
    let count = marks().iter().filter(|m| m.is_region()).count();
    if count == 0 {
        println!(
            "TALAS: {}",
            tr("nema regiona (TALAS REGION <ime> od do).", "no regions (TALAS REGION <name> from to).")
        );
        return;
    }
    // Each region becomes the open sound for a moment (kept for UNDO).
    keep_undo();
    let all = *marks();
    let n = len();
    let mut saved = 0;
    for m in all.iter().filter(|m| m.is_region()) {
        let u = unsafe { &*core::ptr::addr_of!(UNDO) };
        let (a, b) = (m.at as usize, (m.end() as usize).min(n));
        work()[..b - a].copy_from_slice(&u[a..b]);
        set_len(b - a);
        marks().clear();
        let mut p = [0u8; 120];
        let Some(path) = join(&mut p, &[folder, m.name(), ".wav"]) else { continue };
        unsafe { QUIET = true };
        save(shell, path);
        unsafe { QUIET = false };
        println!("  {} ({} ms)", path, neo_wave::ms(b - a));
        saved += 1;
    }
    // The whole sound back, as it was.
    let u = unsafe { &*core::ptr::addr_of!(UNDO) };
    work()[..n].copy_from_slice(&u[..n]);
    set_len(n);
    unsafe { MARKS = all };
    println!("TALAS: {} {} {}.", tr("sačuvano regiona:", "regions saved:"), saved, folder);
}

/// The effects a preview and a batch may use (they keep the length, or
/// only trim it).
const EFFECTS: [&str; 16] = [
    "gain",
    "jacina",
    "jačina",
    "normalize",
    "normalizuj",
    "fade",
    "echo",
    "eho",
    "reverse",
    "unazad",
    "silence",
    "tisina",
    "tišina",
    "trim",
    "skrati",
    "keep",
];

fn is_effect(w: &str) -> bool {
    EFFECTS.iter().any(|e| e.eq_ignore_ascii_case(w))
}

/// `TALAS TRY <effect> [AT from to | AT <region>]` (live preview, after
/// Sound Forge): the effect on a copy of at most 5 seconds, played at
/// once; the sound is not changed. APPLY keeps it, BYPASS plays the same
/// part without it.
fn try_effect(shell: &mut Shell, rest: &str) {
    let (effect, at) = match rest.find(" at ").or(rest.find(" AT ")).or(rest.find(" na ")).or(rest.find(" NA ")) {
        Some(k) => (rest[..k].trim(), rest[k + 4..].trim()),
        None => (rest, ""),
    };
    let first = effect.split_whitespace().next().unwrap_or("");
    if !is_effect(first) || first.eq_ignore_ascii_case("trim") || first.eq_ignore_ascii_case("keep") {
        println!(
            "TALAS TRY GAIN|NORMALIZE|FADE|ECHO|REVERSE|SILENCE ... [AT {}]",
            tr("od do | region", "from to | region")
        );
        return;
    }
    let mut words = at.split_whitespace();
    let Some((a, b)) = span(&mut words) else { return bad() };
    let b = b.min(a + PREVIEW_MAX);
    if effect.len() > 80 {
        return bad();
    }
    unsafe {
        let t = &mut *core::ptr::addr_of_mut!(TRIED);
        t[..effect.len()].copy_from_slice(effect.as_bytes());
        TRIED_LEN = effect.len();
        TRIED_SPAN = (a, b);
        let p = &mut *core::ptr::addr_of_mut!(PREVIEW);
        p[..b - a].copy_from_slice(&(&*core::ptr::addr_of!(WORK))[a..b]);
        PREVIEW_LEN = b - a;
        IN_PREVIEW = true;
    }
    println!(
        "{} {} ({}-{} ms):",
        tr("Pregled, ništa nije promenjeno:", "Preview, nothing changed:"),
        effect,
        neo_wave::ms(a),
        neo_wave::ms(b)
    );
    // The talas() of the effect, on the copy.
    talas(shell, effect);
    let n = len();
    let pk = neo_wave::db_tenths(neo_wave::peak(&work()[..n]) as f32);
    play(0, n);
    unsafe { IN_PREVIEW = false };
    println!(
        "{} {}{}.{} dB. {}",
        tr("Vrh posle efekta", "Peak after the effect"),
        if pk < 0 { "-" } else { "" },
        pk.unsigned_abs() / 10,
        pk.unsigned_abs() % 10,
        tr(
            "TALAS APPLY ga primenjuje, TALAS BYPASS pušta isti deo bez njega.",
            "TALAS APPLY applies it, TALAS BYPASS plays the same part without it."
        )
    );
}

/// `TALAS BATCH <pattern> <effect...>` (after Sound Forge's Batch
/// Converter): the effect on every WAV the pattern finds, each saved in a
/// `talas/` folder next to it, with a progress bar. The open sound is set
/// aside: TALAS UNDO brings it back.
fn batch(shell: &mut Shell, rest: &str) {
    let (pattern, effect) = rest.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((rest, ""));
    let first = effect.split_whitespace().next().unwrap_or("");
    if pattern.is_empty() || !is_effect(first) {
        println!(
            "TALAS BATCH <{}> GAIN|NORMALIZE|FADE|ECHO|REVERSE|TRIM ...",
            tr("šablon, npr. DH0:samples/#?.wav", "pattern, e.g. DH0:samples/#?.wav")
        );
        return;
    }
    let Some((v, pat)) = shell.resolve(pattern) else {
        println!("TALAS: {} {}", pattern, tr("nema takvog diska.", "no such volume."));
        return;
    };
    let dir = crate::VOLUMES[v].1;
    let vol = crate::VOLUMES[v].0;
    // First count, for the bar.
    let mut name = [0u8; 100];
    let mut total = 0;
    let mut i = 0;
    while let Ok(k) = neo_rt::list(dir, i, &mut name) {
        i += 1;
        let f = core::str::from_utf8(&name[..k.min(name.len())]).unwrap_or("");
        if crate::wild_match(pat.as_bytes(), f.as_bytes()) && !f.contains("talas/") {
            total += 1;
        }
    }
    if total == 0 {
        println!("TALAS BATCH: {} {}", pattern, tr("ne nalazi nijedan fajl.", "finds no file."));
        return;
    }
    if len() > 0 {
        keep_undo();
        println!(
            "{}",
            tr(
                "Otvoreni zvuk je sklonjen; TALAS UNDO ga vraća.",
                "The open sound is set aside; TALAS UNDO brings it back."
            )
        );
    }
    let start = neo_rt::clock();
    let (mut done, mut failed) = (0, 0);
    i = 0;
    while let Ok(k) = neo_rt::list(dir, i, &mut name) {
        i += 1;
        let mut copy = [0u8; 100];
        let k = k.min(name.len());
        copy[..k].copy_from_slice(&name[..k]);
        let f = core::str::from_utf8(&copy[..k]).unwrap_or("");
        if !crate::wild_match(pat.as_bytes(), f.as_bytes()) || f.contains("talas/") {
            continue;
        }
        let (folder, base) = match f.rfind('/') {
            Some(s) => (&f[..s + 1], &f[s + 1..]),
            None => ("", f),
        };
        let mut src = [0u8; 120];
        let mut dst = [0u8; 120];
        let (Some(src), Some(dst)) =
            (join(&mut src, &[vol, ":", f]), join(&mut dst, &[vol, ":", folder, "talas/", base]))
        else {
            continue;
        };
        unsafe { QUIET = true };
        set_len(0);
        open(shell, src);
        let ok = len() > 0;
        if ok {
            talas(shell, effect);
            save(shell, dst);
        }
        unsafe { QUIET = false };
        if ok {
            done += 1;
        } else {
            failed += 1;
        }
        let n = done + failed;
        let fill = n * 20 / total;
        print!("  [");
        for c in 0..20 {
            print!("{}", if c < fill { "#" } else { "." });
        }
        println!("] {}/{} {}{}", n, total, base, if ok { "" } else { " (nije WAV / not a WAV)" });
    }
    set_len(0);
    marks().clear();
    let folder = &pat[..pat.rfind('/').map(|k| k + 1).unwrap_or(0)];
    println!(
        "TALAS BATCH: {} {}, {} {}, {} s. {} {}:{}talas/",
        done,
        tr("gotovo", "done"),
        failed,
        tr("preskočeno", "skipped"),
        neo_rt::clock().saturating_sub(start),
        tr("Novi fajlovi su u", "The new files are in"),
        vol,
        folder,
    );
}

/// The tracker's own short tune, when no file is given (step 254).
const TRACKER_DEMO: &str = "C-4 C-2 kh\n--- --- h\nE-4 --- sh\n--- C-2 h\nG-4 --- kh\n--- G-1 h\nE-4 --- sh\n--- --- h\nA-4 A-1 kh\n--- --- h\nG-4 --- sh\n--- A-1 h\nE-4 --- kh\nD-4 G-1 h\nC-4 --- sh\n--- --- o";

/// `TRACKER [<file.trk>|DEMO] [TEMPO=n] [PLAY]` (SR `TREKER`, step 254,
/// first part): Gramophone's Production mode as a tracker. One row a
/// step, three columns: lead note, bass note, drums (`C-4 C-2 ks`). The
/// result is the open sound, as with RITAM and KISELINA.
/// Inspired by: Ultimate Soundtracker (Karsten Obarski, Amiga, 1987),
/// ProTracker (Amiga, 1990), OctaMED (Amiga, 1990s).
pub fn tracker(shell: &Shell, arg: &str) {
    let arg = arg.trim();
    let file = arg
        .split_whitespace()
        .find(|w| !w.contains('=') && !["play", "pusti", "demo"].iter().any(|k| w.eq_ignore_ascii_case(k)));
    let mut buf = [0u8; 4096];
    let text = match file {
        Some(f) => match shell.read_all(f, &mut buf) {
            Some(n) => core::str::from_utf8(&buf[..n]).unwrap_or(""),
            None => {
                println!("TRACKER: {} {}", f, tr("nije nađen.", "not found."));
                return;
            }
        },
        None => TRACKER_DEMO,
    };
    let tempo = key(arg, "tempo").and_then(|t| t.parse().ok()).unwrap_or(120u32).clamp(40, 300);
    TEMPO.store(tempo, core::sync::atomic::Ordering::Relaxed);
    let step = neo_wave::step_len(tempo);
    let rows = text.lines().filter_map(neo_wave::tracker_row).count();
    if rows == 0 {
        println!("{}", tr("TRACKER: nema redova (C-4 C-2 ks).", "TRACKER: no rows (C-4 C-2 ks)."));
        return;
    }
    let total = (rows * step).min(MAX);
    keep_undo();
    neo_wave::silence(work(), 0, total);
    let mut bad = 0;
    for (k, (lead, bass, drums)) in text.lines().filter_map(neo_wave::tracker_row).enumerate() {
        let at = k * step;
        if at + step > MAX {
            break;
        }
        let s = &mut work()[..total];
        for (n, low) in [(lead, false), (bass, true)] {
            let name = neo_wave::row_note(&n);
            if name.is_empty() {
                continue;
            }
            match neo_wave::note_hz(name) {
                Some(_) if low => {
                    neo_wave::bassline(s, at, name, "", "", tempo);
                }
                Some(hz) => neo_wave::lead_note(s, at, step, hz),
                None => bad += 1,
            }
        }
        for (i, d) in Drum::ALL.iter().enumerate() {
            if drums & (1 << i) != 0 {
                neo_wave::hit(s, at, *d, false);
            }
        }
    }
    set_len(total);
    set_name("treker.wav");
    println!(
        "{}: {} {}, {} BPM, {} ms.",
        tr("Treker", "Tracker"),
        rows,
        tr("redova", "rows"),
        tempo,
        neo_wave::ms(total)
    );
    if bad > 0 {
        println!("{} {}", bad, tr("nota nije pročitano (C-4, D#2).", "notes not read (C-4, D#2)."));
    }
    info();
    if arg.split_whitespace().any(|w| w.eq_ignore_ascii_case("play") || w.eq_ignore_ascii_case("pusti")) {
        play(0, len());
    }
}
