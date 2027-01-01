//! Sound fonts (steps 1466 to 1469 first parts, docs/SOUND-FONTS; the
//! owner, 30 December 2026: *"Give priority to sound fonts and haptic
//! sound"*). A sound font maps named moments (open, close, error, done,
//! a key, a drop…) to sounds, as a type font maps letters to shapes: a
//! program asks for a moment, the font in use answers in its own voice.
//!
//! - 40 moments in seven groups, each with a short line for authors.
//! - 33 fonts made here, one for every look (the owner's rule, Q2: every
//!   look has its sound font); the six SOUNDSET sets keep their six
//!   moments as they were, the rest of their moments are made in the same
//!   voice from each moment's shape.
//! - Fonts of your own in `SOUNDS:` (DH0:sounds/): `<name>.neosound/
//!   font.txt` with `name=`, `author=`, `licence=`, `base=<font>` and one
//!   line per moment, `done=synth 880:90 1109:90 1319:200` (hertz:ms, 0 a
//!   rest) or `done=done.wav` (24 kHz, mono, 16-bit, beside font.txt);
//!   a moment the file leaves out comes from its base font, then from
//!   Neo Silver. `SOUNDFONT MAKE <name>` writes one to start from.
//! - Quiet first: nothing sounds while ENVARC:soundset is OFF (the
//!   default, and the Quiet, Meeting and Focus profiles); `SOUNDFONT USE`
//!   turns the moments on.
//!
//! End user: Prefs › Sound › *Sound font* or Look › *Sound font follows
//! the look*. Power user: `SOUNDFONT LIST|USE|PLAY|MOMENTS|MAKE|INFO`,
//! `SOUNDFONT MOMENT <m>` from scripts and Neo BASIC (`DOS "SOUNDFONT
//! MOMENT done"`).
//!
//! Inspired by: type fonts (Mac OS, 1984), SoundFont 2 (E-mu and
//! Creative, 1996), the Windows sound schemes (1992), earcons (Blattner
//! and others, 1989), SonicFinder (William Gaver, Apple, 1989).

use crate::{setenv, tr, var_text, Shell, Txt, VOLUMES};
use neo_rt::println;
use neo_sound::{font_number, moment_number, Font, Voice, FONTS, GROUPS, LEGACY, MOMENTS};
pub(crate) fn look_number() -> usize {
    (var_text("look").map_or(0, neo_look::number) as usize).min(FONTS.len() - 1)
}

/// Which font: a made one, or one of yours in SOUNDS:.
pub(crate) enum Which {
    Made(usize),
    File,
}

/// The font chosen now (ENVARC:soundfont); None when unset (SOUNDSET's
/// six moments only, as before).
pub(crate) fn chosen() -> Option<Which> {
    let t = var_text("soundfont")?.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("off") {
        return None;
    }
    if t.eq_ignore_ascii_case("auto") {
        return Some(Which::Made(look_number()));
    }
    Some(font_number(t).map_or(Which::File, Which::Made))
}

/// Moments sound only when SOUNDSET is not OFF (quiet first).
fn sound_on() -> bool {
    var_text("soundset").is_some_and(|t| !t.trim().is_empty() && !t.trim().eq_ignore_ascii_case("off"))
}

// ------------------------------------------------------------ the sound

/// 1.2 s at 24 kHz, mono, 16-bit.
static mut CLIP: [i16; neo_sound::MAX_SAMPLES] = [0; neo_sound::MAX_SAMPLES];
/// The clip; one thread of Neo DOS uses it.
fn clip() -> &'static mut [i16; neo_sound::MAX_SAMPLES] {
    unsafe { &mut *core::ptr::addr_of_mut!(CLIP) }
}

/// The clip as the bytes the sound call takes.
fn clip_bytes() -> &'static mut [u8] {
    let c = clip();
    unsafe { core::slice::from_raw_parts_mut(c.as_mut_ptr() as *mut u8, 2 * c.len()) }
}

/// How loud the moments are (step 1474), 0 to 100; music and voice have
/// their own.
fn volume() -> u8 {
    var_text("momentvolume").and_then(|t| t.trim().parse::<u8>().ok()).unwrap_or(100).min(100)
}

/// Sends `n` samples of the clip out, over whatever plays and never
/// louder than it (kernel call 53, step 1468).
fn out(n: usize) {
    let c = &mut clip()[..n.min(neo_sound::RATE)];
    neo_sound::level(c, volume());
    let _ = neo_rt::play_moment(crate::KEYBOARD, c);
}

/// Plays moment `m` in made font `f`.
fn play_made(f: usize, m: usize) {
    out(neo_sound::render_moment(f, m, clip()));
}

/// Notes of a SOUNDSET set, as they always sounded.
pub(crate) fn play_notes(voice: Voice, fall: u32, notes: &[(u32, u32)]) {
    out(neo_sound::render(voice, fall, notes, clip()));
}

/// What a program or a game is told (step 1468): the made font it plays
/// its moments in; a font of your own gives its base font.
pub fn for_programs() -> neo_sound::Sound {
    let font = match (sound_on(), chosen()) {
        (false, _) | (_, None) => None,
        (_, Some(Which::Made(f))) => Some(f),
        (_, Some(Which::File)) => {
            let name = var_text("soundfont").unwrap_or("").trim();
            Some(font_txt(name).and_then(|t| value(t, "base")).and_then(font_number).unwrap_or(0))
        }
    };
    neo_sound::Sound { font, volume: volume() }
}

// ------------------------------------------------- fonts of your own

/// Reads `SOUNDS:<name>.neosound/<file>` (DH0:sounds/) into `buf`.
pub(crate) fn read_font_file(name: &str, file: &str, buf: &mut [u8]) -> Option<usize> {
    let mut path = Txt::new();
    path.push("sounds/");
    path.push(name);
    path.push(".neosound/");
    path.push(file);
    let f = neo_rt::open(VOLUMES[crate::DH0].1, path.as_str()).ok()?;
    let mut got = 0;
    while got < buf.len() {
        match neo_rt::read(f, &mut buf[got..], got as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => got += k,
        }
    }
    let _ = neo_rt::close(f);
    Some(got)
}

static mut TEXT: [u8; 4096] = [0; 4096];

/// font.txt of the font in use (or `name`); the text, if there is one.
pub(crate) fn font_txt(name: &str) -> Option<&'static str> {
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let n = read_font_file(name, "font.txt", buf)?;
    core::str::from_utf8(&buf[..n]).ok()
}

/// A key's value in font.txt.
pub(crate) fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case(key))
        .map(|(_, v)| v.trim())
}

/// Plays a moment from font.txt; false when the file has no line for it
/// (or the line cannot be played), so the base font answers.
fn play_file(name: &str, text: &str, m: usize) -> bool {
    value(text, MOMENTS[m].word).is_some_and(|line| play_line(name, voice_of(text), line))
}

/// Plays one line of a font: `synth 880:90 ...` in `voice`, or the WAV
/// beside its font.txt; false when it cannot be played.
pub(crate) fn play_line(name: &str, voice: Voice, line: &str) -> bool {
    if let Some(rest) = line.strip_prefix("synth") {
        let mut ns = [(0u32, 0u32); 16];
        let mut n = 0;
        for note in parse_notes(rest).take(16) {
            ns[n] = note;
            n += 1;
        }
        out(neo_sound::render(voice, 2, &ns[..n], clip()));
        return n > 0;
    }
    play_wav(name, line)
}

/// A WAV beside font.txt: 24 kHz, mono, 16-bit PCM; the data is played
/// as it is (up to 1.2 s).
fn play_wav(name: &str, file: &str) -> bool {
    let clip = clip_bytes();
    let Some(n) = read_font_file(name, file, clip) else { return false };
    let b = &clip[..n];
    let u16at = |i: usize| b.get(i..i + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as u32);
    let u32at = |i: usize| b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    if n < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return false;
    }
    // Walk the chunks: fmt must say PCM, 1 channel, 24 000 Hz, 16 bits.
    let (mut i, mut good, mut data) = (12usize, false, None);
    while i + 8 <= n {
        let size = u32at(i + 4) as usize;
        match &b[i..i + 4] {
            b"fmt " => good = u16at(i + 8) == 1 && u16at(i + 10) == 1 && u32at(i + 12) == 24_000 && u16at(i + 22) == 16,
            b"data" => {
                data = Some((i + 8, size.min(n - (i + 8))));
                break;
            }
            _ => {}
        }
        i += 8 + size + (size & 1);
    }
    let Some((from, len)) = data.filter(|_| good) else { return false };
    clip.copy_within(from..from + len, 0);
    out(len / 2);
    true
}

/// The font in use answers moment `m`: yours from SOUNDS: (or its base,
/// or Neo Silver), or a made one.
pub(crate) fn play_in(which: Which, m: usize) {
    match which {
        Which::Made(f) => play_made(f, m),
        Which::File => {
            let name = var_text("soundfont").unwrap_or("").trim();
            let base = match font_txt(name) {
                Some(text) => {
                    if play_file(name, text, m) {
                        return;
                    }
                    // The text is read again below, so take the base now.
                    value(text, "base").and_then(font_number).unwrap_or(0)
                }
                None => 0,
            };
            play_made(base, m);
        }
    }
}

// --------------------------------------------------------- the calls

/// A moment happened (step 1468): its sound in the font in use; quiet
/// while SOUNDSET is OFF. Without a font, the six SOUNDSET moments sound
/// as before and the others are quiet.
pub fn moment(word: &str) {
    let Some(m) = moment_number(word) else { return };
    // Step 1474: the words come even when the sounds are quiet.
    show_and_say(m);
    if !sound_on() {
        return;
    }
    match chosen() {
        Some(which) => play_in(which, m),
        None => {
            if LEGACY.contains(&MOMENTS[m].word) {
                crate::soundset::moment(word);
            }
        }
    }
}

/// Step 1474: with ACCESS CAPTIONS the moment stands on the desk as words
/// ("(( )) Done: a job is done"), with `SOUNDFONT SAY ON` the small voice
/// reads it, for people who cannot hear the tone or do not know it yet.
/// Inspired by: `say` (Amiga, 1985), ShowSounds (Windows 95, 1995),
/// Narrator (Windows 2000).
fn show_and_say(m: usize) {
    let m = &MOMENTS[m];
    let mut both = (Txt::new(), Txt::new());
    let _ = core::fmt::Write::write_fmt(&mut both.0, format_args!("{}: {}", m.sr, m.about.0));
    let _ = core::fmt::Write::write_fmt(&mut both.1, format_args!("{}: {}", m.en, m.about.1));
    crate::access::caption(both.0.as_str(), both.1.as_str());
    if says() {
        crate::moderns::say(tr(m.sr, m.en).as_str());
    }
}

fn says() -> bool {
    var_text("momentsay").is_some_and(|t| t.trim().eq_ignore_ascii_case("on"))
}

/// The desk's own moments and clicks follow these settings: told at every
/// start and at each change (`LOOK_FX` 19, then 20 for every note of a
/// font of your own).
pub fn apply_env(name: &str, _text: &str) {
    if ["soundfont", "soundset", "look", "clicks", "momentvolume"].iter().any(|n| name.eq_ignore_ascii_case(n)) {
        tell_desk();
    }
}

/// Tells the desk; also after a font in SOUNDS: changed.
pub fn tell_desk() {
    let clicks = var_text("clicks").is_some_and(|t| t.trim().eq_ignore_ascii_case("on"));
    let auto = var_text("soundfont").is_none_or(|t| t.trim().eq_ignore_ascii_case("auto"));
    let kind = match chosen() {
        _ if !sound_on() => 0,
        None => 0,
        Some(Which::File) => 2,
        Some(Which::Made(_)) if auto => 1,
        Some(Which::Made(_)) => 3,
    };
    neo_rt::tell_desk(neo_rt::LOOK_FX, 19, neo_sound::Desk { sound: for_programs(), clicks, kind }.pack());
    if !sound_on() || !matches!(chosen(), Some(Which::File)) {
        return;
    }
    let Some(text) = font_txt(var_text("soundfont").unwrap_or("").trim()) else { return };
    // The moments the desk plays itself (user/display/src/sound.rs).
    for w in ["open", "close", "minimize", "restore", "snap", "menu", "notify", "timer"] {
        let (Some(m), Some(line)) = (moment_number(w), value(text, w)) else { continue };
        let Some(rest) = line.strip_prefix("synth") else { continue };
        for (k, (hz, ms)) in parse_notes(rest).take(8).enumerate() {
            neo_rt::tell_desk(neo_rt::LOOK_FX, 20, neo_sound::pack_note(m, k, voice_of(text), hz, ms));
        }
    }
}

/// `1319:90 0:30 ...`: the notes of a synth line.
pub(crate) fn parse_notes(rest: &str) -> impl Iterator<Item = (u32, u32)> + '_ {
    rest.split_whitespace().filter_map(|p| {
        let (h, ms) = p.split_once(':')?;
        Some((h.parse::<u32>().ok()?.min(8000), ms.parse::<u32>().ok()?.min(1000)))
    })
}

pub(crate) fn voice_of(text: &str) -> Voice {
    match value(text, "voice").unwrap_or("sine") {
        v if v.eq_ignore_ascii_case("square") => Voice::Square,
        v if v.eq_ignore_ascii_case("triangle") => Voice::Triangle,
        _ => Voice::Sine,
    }
}

fn txt(s: &str) -> Txt {
    let mut t = Txt::new();
    t.push(s);
    t
}

fn name_of(f: &Font) -> Txt {
    tr(f.sr, f.en)
}

fn list() {
    let now = chosen();
    println!(
        "{}",
        tr(
            "Zvučni fontovi (korak 1466): svaki izgled ima svoj; 40 trenutaka, isti za sve programe.",
            "Sound fonts (step 1466): every look has its own; 40 moments, the same for every program."
        )
    );
    for (k, f) in FONTS.iter().enumerate() {
        let on = matches!(now, Some(Which::Made(n)) if n == k);
        println!("  {} {:>2} {:<11} {}", if on { '*' } else { ' ' }, k, f.word, name_of(f).as_str());
    }
    let t = var_text("soundfont").unwrap_or("");
    if matches!(now, Some(Which::File)) {
        println!("  * {} {} (SOUNDS:)", tr("tvoj font", "your font"), t.trim());
    }
    println!(
        "{} {}",
        tr("Sada:", "Now:"),
        if t.trim().is_empty() {
            tr("nema fonta (samo šest zvukova SOUNDSET-a)", "no font (SOUNDSET's six sounds only)")
        } else {
            txt(t.trim())
        }
        .as_str()
    );
    if !sound_on() {
        println!(
            "{}",
            tr(
                "Zvuci su sada tihi (SOUNDSET OFF); SOUNDFONT USE ih pali.",
                "The sounds are quiet now (SOUNDSET OFF); SOUNDFONT USE turns them on."
            )
        );
    }
    println!(
        "SOUNDFONT USE <font>|AUTO|OFF, PLAY <moment> [<font>], MOMENTS, MAKE <name> [FROM <font>], INFO <name>, CLICKS ON|OFF"
    );
    println!("  EDIT, SET <moment> <synth 880:90 ...|file.wav>, RESET <moment>, SAVE AS <name>, EXPORT <name> [TO <file.zip>], IMPORT <file.zip>, VOLUME 0-100, SAY ON|OFF");
}

fn moments_list() {
    println!("{}", tr("Trenuci (korak 1467), po grupama:", "Moments (step 1467), by group:"));
    for (g, (gsr, gen)) in GROUPS.iter().enumerate() {
        println!("  {}:", tr(gsr, gen).as_str());
        for m in MOMENTS.iter().filter(|m| m.group == g) {
            println!("    {:<10} {}", m.word, tr(m.about.0, m.about.1).as_str());
        }
    }
}

pub(crate) fn use_font(word: &str) {
    let mut w = word.trim();
    // MINE (SR MOJ): the font in use when it is yours, else the one the
    // editor saves, in either language.
    if ["mine", "moj"].iter().any(|m| w.eq_ignore_ascii_case(m)) {
        let now = if matches!(chosen(), Some(Which::File)) { var_text("soundfont").unwrap_or("").trim() } else { "" };
        match [now, "moj", "mine"].into_iter().find(|n| !n.is_empty() && font_txt(n).is_some()) {
            Some(n) => w = n,
            None => {
                println!(
                    "{}",
                    tr(
                        "Još nemaš svoj zvučni font: ZVUCNIFONT UREDI ga pravi (S čuva).",
                        "You have no sound font of your own yet: SOUNDFONT EDIT makes one (S keeps it)."
                    )
                );
                return;
            }
        }
    }
    let pick: Txt = if w.eq_ignore_ascii_case("auto") || w.eq_ignore_ascii_case("prati") {
        txt("auto")
    } else if w.eq_ignore_ascii_case("off") {
        txt("off")
    } else if let Some(k) = font_number(w) {
        txt(FONTS[k].word)
    } else if font_txt(w).is_some() {
        txt(w)
    } else {
        println!(
            "{} {} {}",
            tr("Nema zvučnog fonta", "No sound font called"),
            w,
            tr("(SOUNDFONT LIST pokazuje sve).", "(SOUNDFONT LIST shows them all).")
        );
        return;
    };
    let mut line = Txt::new();
    line.push("save soundfont ");
    line.push(pick.as_str());
    setenv(line.as_str());
    if pick.as_str() == "off" {
        println!("{}", tr("Zvučni font: nema (samo SOUNDSET).", "Sound font: none (SOUNDSET only)."));
        return;
    }
    // Quiet first: the moments come on with the font.
    if !sound_on() {
        setenv("save soundset auto");
    }
    let shown = match chosen() {
        Some(Which::Made(k)) => name_of(&FONTS[k]),
        _ => {
            let mut t = txt(tr("tvoj font ", "your font ").as_str());
            t.push(pick.as_str());
            t
        }
    };
    println!("{} {}", tr("Zvučni font:", "Sound font:"), shown.as_str());
    moment("start");
}

/// A font's folder name: letters, digits and `-`, 24 at most.
pub(crate) fn name_ok(n: &str) -> bool {
    !n.is_empty() && n.len() <= 24 && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// SOUNDFONT MAKE <name> [FROM <font>]: SOUNDS:<name>.neosound/font.txt
/// with every moment as a synth line of the font, to change by hand.
fn make(name: &str) {
    let mut w = name.split_whitespace();
    let n = w.next().unwrap_or("");
    let from = match (w.next(), w.next()) {
        (Some(k), Some(f)) if k.eq_ignore_ascii_case("from") || k.eq_ignore_ascii_case("od") => font_number(f),
        _ => match chosen() {
            Some(Which::Made(k)) => Some(k),
            _ => Some(look_number()),
        },
    };
    let (Some(from), false) = (from, !name_ok(n)) else {
        println!("SOUNDFONT MAKE <{}> [FROM <font>]", tr("ime", "name"));
        return;
    };
    match crate::soundedit::write_made(n, from) {
        true => println!(
            "{} SOUNDS:{}.neosound/font.txt ({} {}); SOUNDFONT USE {}",
            tr("Napravljeno:", "Made:"),
            n,
            tr("od", "from"),
            name_of(&FONTS[from]).as_str(),
            n
        ),
        false => println!(
            "{}",
            tr("SOUNDFONT MAKE: nema diska za pisanje (DH0:).", "SOUNDFONT MAKE: no disk to write to (DH0:).")
        ),
    }
}

fn info(name: &str) {
    let Some(text) = font_txt(name.trim()) else {
        println!("{} SOUNDS:{}.neosound/font.txt", tr("Nema fajla", "No file"), name.trim());
        return;
    };
    let filled = MOMENTS.iter().filter(|m| value(text, m.word).is_some()).count();
    println!(
        "{} {} · {} {} · {} {} · {} {}/{}",
        tr("Font:", "Font:"),
        value(text, "name").unwrap_or(name.trim()),
        tr("autor", "author"),
        value(text, "author").filter(|a| !a.is_empty()).unwrap_or("-"),
        tr("licenca", "licence"),
        value(text, "licence").filter(|a| !a.is_empty()).unwrap_or("-"),
        tr("trenutaka", "moments"),
        filled,
        MOMENTS.len()
    );
}

// ------------------------------------------------ step 1473: clicks

/// Audio haptics (step 1473 first part): a very short, soft click that
/// stands in for a touch when a list or a slider is at its edge. Off by
/// default; `CLICKS ON` (SR `KLIKOVI`), Prefs › Sound › *Clicks you feel*.
/// Inspired by: the iPod click wheel (Apple, 2001), haptic detents on
/// game pads and phones.
pub fn haptic() {
    if !var_text("clicks").is_some_and(|t| t.trim().eq_ignore_ascii_case("on")) {
        return;
    }
    out(neo_sound::render_click(0, clip()));
}

/// A key of the typewriter in Quill's writing mode (step 1665), in the
/// voice of the look's font: a tap, or the bell at the end of a row.
pub fn typewriter(line: bool) {
    if !sound_on() {
        return;
    }
    let font = match chosen() {
        Some(Which::Made(f)) => f,
        _ => 0,
    };
    let f = &neo_sound::FONTS[font.min(neo_sound::FONTS.len() - 1)];
    let bell = neo_sound::semitone(f.root + 24);
    if line {
        return out(neo_sound::render(f.voice, f.fall, &[(bell, 90)], clip()));
    }
    // No two taps quite the same.
    let low = neo_sound::semitone(f.root) + (crate::ticks().0 % 5) as u32 * 9;
    let n = neo_sound::render(f.voice, f.fall, &[(low, 22)], clip());
    let mut tap = [0i16; 24 * 12];
    let k = neo_sound::render_click(0, &mut tap);
    for (a, b) in clip()[..n].iter_mut().zip(tap[..k].iter().chain(core::iter::repeat(&0))) {
        *a = (*a / 4).saturating_add(*b);
    }
    out(n);
}

/// CLICKS [ON|OFF] (SR KLIKOVI): the clicks you feel.
pub fn clicks(arg: &str) {
    let a = arg.trim();
    if a.eq_ignore_ascii_case("on") || a.eq_ignore_ascii_case("da") {
        setenv("save clicks on");
        println!(
            "{}",
            tr(
                "Klikovi koje osećaš: uključeni (ivica liste, klizača i Fioke).",
                "Clicks you feel: on (the edge of a list, a slider and the Drawer)."
            )
        );
        haptic();
    } else if a.eq_ignore_ascii_case("off") || a.eq_ignore_ascii_case("ne") {
        setenv("save clicks off");
        println!("{}", tr("Klikovi koje osećaš: isključeni.", "Clicks you feel: off."));
    } else {
        let on = var_text("clicks").is_some_and(|t| t.trim().eq_ignore_ascii_case("on"));
        println!(
            "{} {}",
            tr("Klikovi koje osećaš:", "Clicks you feel:"),
            if on { tr("uključeni", "on") } else { tr("isključeni", "off") }.as_str()
        );
        println!("CLICKS ON|OFF");
    }
}

/// SOUNDFONT VOLUME [0-100] (step 1474): the moments' own volume, beside
/// the games' (GAMESOUND VOLUME) and the voice's (SPEAK VOLUME).
pub fn volumes(name: &str, arg: &str) {
    if let Ok(v) = arg.trim().trim_end_matches('%').parse::<u32>() {
        let mut line = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save {} {}", name, v.min(100)));
        setenv(line.as_str());
    }
    for (n, sr, en) in
        [("momentvolume", "Trenuci", "Moments"), ("voicevolume", "Glas", "Voice"), ("gamevolume", "Igre", "Games")]
    {
        let now = var_text(n).map_or(if n == "gamevolume" { "70" } else { "100" }, |t| t.trim());
        println!("  {:<10} {:>3} %{}", tr(sr, en).as_str(), now, if n == name { "  <-" } else { "" });
    }
    println!("SOUNDFONT VOLUME 0-100, SPEAK VOLUME 0-100, GAMESOUND VOLUME 0-100");
    if name == "momentvolume" {
        moment("info");
    }
}

/// SOUNDFONT SAY ON|OFF (step 1474): the small voice reads the moments.
fn say_command(arg: &str) {
    let a = arg.trim();
    if a.eq_ignore_ascii_case("on") || a.eq_ignore_ascii_case("da") {
        setenv("save momentsay on");
    } else if a.eq_ignore_ascii_case("off") || a.eq_ignore_ascii_case("ne") {
        setenv("save momentsay off");
    }
    println!(
        "{} {}",
        tr("Izgovoreni trenuci:", "Spoken moments:"),
        if says() { tr("uključeni", "on") } else { tr("isključeni", "off") }.as_str()
    );
    println!("SOUNDFONT SAY ON|OFF; ACCESS CAPTIONS ON|OFF ({})", tr("reči na stolu", "words on the desk").as_str());
}

/// SOUNDFONT (SR ZVUCNIFONT, step 1466).
pub fn command(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let rest = arg.trim()[first.len()..].trim();
    let is = |a: &str| first.eq_ignore_ascii_case(a);
    if is("use") || is("koristi") {
        use_font(rest);
    } else if is("play") || is("pusti") {
        let mut r = rest.split_whitespace();
        let Some(m) = r.next().and_then(moment_number) else {
            println!("SOUNDFONT PLAY <{}> [<font>]; SOUNDFONT MOMENTS", tr("trenutak", "moment"));
            return;
        };
        let which = match r.next() {
            Some(f) => font_number(f).map(Which::Made).unwrap_or(Which::File),
            None => chosen().unwrap_or(Which::Made(look_number())),
        };
        let shown = match which {
            Which::Made(k) => name_of(&FONTS[k]),
            Which::File => txt(var_text("soundfont").unwrap_or("").trim()),
        };
        println!("{} {} · {}", tr("Pušta:", "Playing:"), tr(MOMENTS[m].sr, MOMENTS[m].en).as_str(), shown.as_str());
        play_in(which, m);
    } else if is("moment") || is("trenutak") {
        moment(rest);
    } else if is("moments") || is("trenuci") {
        moments_list();
    } else if is("make") || is("napravi") {
        make(rest);
    } else if is("info") {
        info(rest);
    } else if is("edit") || is("uredi") {
        crate::soundedit::open(shell, rest);
    } else if is("set") || is("postavi") {
        crate::soundedit::set(shell, rest);
    } else if is("reset") || is("vrati") {
        crate::soundedit::reset(rest);
    } else if is("save") || is("sacuvaj") {
        crate::soundedit::save_as(rest);
    } else if is("export") || is("izvezi") {
        crate::soundedit::export(shell, rest);
    } else if is("import") || is("uvezi") {
        crate::soundedit::import(shell, rest);
    } else if is("volume") || is("glasnoca") {
        volumes("momentvolume", rest);
    } else if is("say") || is("izgovori") {
        say_command(rest);
    } else if is("clicks") || is("klikovi") {
        clicks(rest);
    } else {
        list();
    }
}
