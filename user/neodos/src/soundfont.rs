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

/// How a note sounds.
#[derive(Clone, Copy, PartialEq)]
pub enum Voice {
    Sine,
    Square,
    Triangle,
}

/// A moment: its word, names, group and shape. The shape is notes as
/// (scale step from the font's root, length in eighths); `REST` a rest.
pub struct Moment {
    pub word: &'static str,
    pub sr: &'static str,
    pub en: &'static str,
    pub group: usize,
    pub about: (&'static str, &'static str),
    shape: &'static [(i8, u8)],
}

const REST: i8 = i8::MIN;

pub const GROUPS: [(&str, &str); 7] = [
    ("sistem", "system"),
    ("prozori", "windows"),
    ("fajlovi", "files"),
    ("poruke", "messages"),
    ("unos", "input"),
    ("vreme", "time"),
    ("uređaji", "devices"),
];

macro_rules! m {
    ($w:expr, $sr:expr, $en:expr, $g:expr, $asr:expr, $aen:expr, $s:expr) => {
        Moment { word: $w, sr: $sr, en: $en, group: $g, about: ($asr, $aen), shape: $s }
    };
}

/// The 40 moments (step 1467). A font may fill only some.
pub const MOMENTS: [Moment; 40] = [
    m!("start", "Početak", "Start", 0, "sistem je spreman", "the system is ready", &[(0, 2), (2, 2), (4, 2), (7, 4)]),
    m!("shutdown", "Gašenje", "Shut down", 0, "laku noć", "good night", &[(7, 2), (4, 2), (2, 2), (0, 4)]),
    m!("login", "Prijava", "Log in", 0, "dobrodošao nazad", "welcome back", &[(2, 2), (4, 3)]),
    m!("lock", "Zaključavanje", "Lock", 0, "ekran je zaključan", "the screen is locked", &[(4, 1), (0, 2)]),
    m!("unlock", "Otključavanje", "Unlock", 0, "ekran je otključan", "the screen is open", &[(0, 1), (4, 2)]),
    m!("wake", "Buđenje", "Wake", 0, "posle spavanja", "after sleep", &[(0, 1), (2, 1), (4, 2)]),
    m!("open", "Otvaranje", "Open", 1, "prozor se otvara", "a window opens", &[(4, 1), (6, 2)]),
    m!("close", "Zatvaranje", "Close", 1, "prozor se zatvara", "a window closes", &[(6, 1), (4, 2)]),
    m!("minimize", "Spuštanje", "Minimise", 1, "prozor ide na Traku", "a window goes to the Bar", &[(4, 1), (1, 2)]),
    m!("restore", "Vraćanje", "Restore", 1, "prozor se vraća", "a window comes back", &[(1, 1), (4, 2)]),
    m!("snap", "Uz ivicu", "Snap", 1, "prozor legne uz ivicu", "a window snaps to an edge", &[(7, 1)]),
    m!("switch", "Promena", "Switch", 1, "drugi prozor napred", "another window in front", &[(5, 1), (5, 1)]),
    m!("menu", "Meni", "Menu", 1, "meni se otvara", "a menu opens", &[(9, 1)]),
    m!("copy", "Kopija", "Copy", 2, "kopiranje gotovo", "a copy is done", &[(2, 1), (4, 1), (2, 1)]),
    m!("move", "Premeštanje", "Move", 2, "fajl je premešten", "a file moved", &[(4, 1), (2, 1)]),
    m!("bin", "U kantu", "To the Bin", 2, "fajl ide u kantu", "a file goes to the Bin", &[(2, 1), (-1, 2)]),
    m!(
        "emptybin",
        "Prazna kanta",
        "Empty Bin",
        2,
        "kanta je ispražnjena",
        "the Bin is emptied",
        &[(2, 1), (0, 1), (-3, 3)]
    ),
    m!("save", "Čuvanje", "Save", 2, "sačuvano", "saved", &[(0, 1), (4, 2)]),
    m!("rename", "Novo ime", "Rename", 2, "fajl ima novo ime", "a file has a new name", &[(3, 1), (4, 1)]),
    m!("newfolder", "Nova fioka", "New drawer", 2, "nova fioka", "a new drawer", &[(0, 1), (2, 1), (4, 1)]),
    m!("info", "Obaveštenje", "Info", 3, "nešto za znanje", "something to know", &[(4, 2)]),
    m!(
        "attention",
        "Pažnja",
        "Attention",
        3,
        "nešto čeka tebe",
        "something waits for you",
        &[(7, 1), (REST, 1), (7, 1)]
    ),
    m!("error", "Greška", "Error", 3, "nešto nije uspelo", "something went wrong", &[(-3, 3), (REST, 1), (-4, 4)]),
    m!("done", "Gotovo", "Done", 3, "posao je gotov", "a job is done", &[(0, 2), (2, 2), (4, 4)]),
    m!("mail", "Pošta", "Mail", 3, "stiglo je pismo", "a letter came", &[(7, 2), (REST, 1), (7, 2), (9, 3)]),
    m!("chat", "Poruka", "Chat", 3, "nova poruka", "a new message", &[(4, 1), (7, 2)]),
    m!("question", "Pitanje", "Question", 3, "Neo te nešto pita", "Neo asks you something", &[(2, 2), (5, 3)]),
    m!("notify", "Napomena", "Notify", 3, "nova napomena na stolu", "a new note on the desk", &[(9, 1), (7, 2)]),
    m!("key", "Taster", "Key", 4, "kucanje (tiho)", "typing (soft)", &[(14, 1)]),
    m!("click", "Klik", "Click", 4, "klik mišem", "a mouse click", &[(11, 1)]),
    m!("drag", "Vučenje", "Drag", 4, "počinje vučenje", "a drag starts", &[(4, 1), (5, 1)]),
    m!("drop", "Spuštanje", "Drop", 4, "nešto je spušteno", "something is dropped", &[(5, 1), (0, 2)]),
    m!("scrollend", "Kraj liste", "End of list", 4, "lista je na kraju", "the list is at its end", &[(0, 1)]),
    m!(
        "edge",
        "Ivica",
        "Edge",
        4,
        "klizač je na ivici (dodir zvukom)",
        "a slider is at its edge (a touch by sound)",
        &[(14, 1)]
    ),
    m!("timer", "Tajmer", "Timer", 5, "tajmer je istekao", "the timer ran out", &[(7, 1), (4, 1), (7, 1), (4, 1)]),
    m!("alarm", "Alarm", "Alarm", 5, "vreme je", "it is time", &[(7, 2), (9, 2), (7, 2), (9, 2)]),
    m!("chime", "Sat", "Hour chime", 5, "pun sat", "the full hour", &[(4, 3), (0, 5)]),
    m!(
        "plug",
        "Priključeno",
        "Plugged in",
        6,
        "uređaj je priključen",
        "a device is plugged in",
        &[(0, 1), (4, 1), (7, 2)]
    ),
    m!("unplug", "Izvučeno", "Pulled out", 6, "uređaj je izvučen", "a device is pulled out", &[(7, 1), (4, 1), (0, 2)]),
    m!("battery", "Baterija", "Battery", 6, "baterija je slaba", "the battery is low", &[(2, 2), (0, 2), (-3, 4)]),
];

/// A font made here: its voice, how fast a note falls (0 holds, 3
/// quick), its root in hertz, its scale and the length of an eighth in
/// ms; `legacy` is the SOUNDSET set whose six moments it keeps.
pub struct Font {
    pub word: &'static str,
    pub sr: &'static str,
    pub en: &'static str,
    voice: Voice,
    fall: u32,
    root: u32,
    scale: &'static [u32; 7],
    eighth: u32,
    legacy: Option<usize>,
}

const MAJOR: [u32; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR: [u32; 7] = [0, 2, 3, 5, 7, 8, 10];
const DORIAN: [u32; 7] = [0, 2, 3, 5, 7, 9, 10];
const MIXO: [u32; 7] = [0, 2, 4, 5, 7, 9, 10];
/// The scale of Serbian and Balkan songs (a raised third over a low second).
const BALKAN: [u32; 7] = [0, 1, 4, 5, 7, 8, 10];
const LYDIAN: [u32; 7] = [0, 2, 4, 6, 7, 9, 11];

macro_rules! f {
    ($w:expr, $sr:expr, $en:expr, $v:ident, $fall:expr, $root:expr, $sc:expr, $e:expr, $l:expr) => {
        Font {
            word: $w,
            sr: $sr,
            en: $en,
            voice: Voice::$v,
            fall: $fall,
            root: $root,
            scale: &$sc,
            eighth: $e,
            legacy: $l,
        }
    };
}

/// The 33 fonts, by the look's number (step 1469 first part).
pub const FONTS: [Font; 33] = [
    f!("silver", "Neo srebro: tiho zvonce", "Neo Silver: a soft chime", Sine, 2, 659, MAJOR, 60, Some(0)),
    f!("ql", "ICE: bipovi QL-a", "ICE: the QL's beeps", Square, 0, 1000, MAJOR, 45, Some(1)),
    f!("roots", "Roots: marimba", "Roots: marimba", Sine, 3, 392, MIXO, 70, Some(2)),
    f!("ice8", "ICE 8: oštri bipovi", "ICE 8: sharp beeps", Square, 0, 1200, MAJOR, 40, None),
    f!("office", "Siva kancelarija: tihi klik", "Grey Office: a quiet click", Triangle, 2, 523, MAJOR, 50, None),
    f!("cleargrey", "Čisto sivo: jedan ton", "Clear Grey: one tone", Sine, 2, 587, MAJOR, 55, None),
    f!("frula", "Ja volim Srbiju: frula", "Ja volim Srbiju: the frula", Sine, 1, 587, BALKAN, 70, Some(3)),
    f!("contrast", "Visok kontrast: jasni tonovi", "High contrast: clear tones", Square, 0, 880, MAJOR, 70, None),
    f!("ambient", "Ambient: meki talas", "Ambient: a soft wave", Sine, 1, 440, LYDIAN, 90, None),
    f!("glow", "AmigaOS 4: staklena zvona", "AmigaOS 4: glass bells", Sine, 3, 784, LYDIAN, 55, None),
    f!("chip", "Workbench: čip melodije", "Workbench: chip tunes", Square, 1, 523, MAJOR, 40, Some(4)),
    f!("aros", "AROS: plavi čip", "AROS: a blue chip", Square, 2, 494, DORIAN, 45, None),
    f!("gold", "Zlatni ormar: mesing", "Gold Cabinet: brass", Triangle, 1, 330, MAJOR, 80, None),
    f!("geos", "GEOS: jedan bip", "GEOS: one beep", Square, 0, 1047, MAJOR, 50, None),
    f!("spectrum", "Spectrum: zvučnik ZX-a", "Spectrum: the ZX's speaker", Square, 0, 880, MIXO, 35, None),
    f!("symbos", "SymbOS: CPC tonovi", "SymbOS: CPC tones", Square, 1, 698, MAJOR, 45, None),
    f!("office2000", "Kancelarija 2000: meki gong", "Grey Office 2000: a soft gong", Triangle, 2, 440, MAJOR, 70, None),
    f!("glass", "Staklo: čaše", "Glass: glasses", Sine, 3, 1175, LYDIAN, 50, None),
    f!("retrowindow", "Retro prozor: PC zvučnik", "Retro Window: the PC speaker", Square, 0, 784, MAJOR, 45, None),
    f!("softdock", "Meki dok: kapi", "Soft Dock: drops", Sine, 3, 880, MAJOR, 50, None),
    f!("frost", "Inje: kristali", "Frost: crystals", Sine, 3, 1319, LYDIAN, 45, None),
    f!("gem", "GEM: Atari bip", "GEM: the Atari beep", Square, 0, 659, MAJOR, 50, None),
    f!("mint", "MiNT: čip u boji", "MiNT: chip in colour", Square, 1, 587, MIXO, 45, None),
    f!("brass", "Štamparija: duboki rog", "Press Desk: a low horn", Triangle, 0, 147, MAJOR, 90, Some(5)),
    f!("lilac", "Lila blok: muzička kutija", "Lilac Pad: a music box", Sine, 3, 1047, MAJOR, 55, None),
    f!("turbo", "Turbo crni: motor", "Turbo Black: an engine", Square, 1, 196, MINOR, 50, None),
    f!("nightcat", "Noćna mačka: noćni bas", "Night Cat: a night bass", Triangle, 1, 220, MINOR, 60, None),
    f!("starke", "Jaka boja: jedan udarac", "One strong colour: one strike", Triangle, 2, 392, MINOR, 60, None),
    f!("brightpane", "Svetlo okno: tiho zvonce", "Bright Pane: a light bell", Sine, 2, 988, MAJOR, 50, None),
    f!("firstdesk", "Prvi sto: prvi bip", "First Desk: the first beep", Square, 0, 1000, MAJOR, 50, None),
    f!("candy", "Ratluk: šećerna zvona", "Candy: sugar bells", Sine, 3, 1047, MAJOR, 50, None),
    f!("neon", "Noćni neon: sintisajzer", "Night Neon: a synth", Square, 2, 440, MINOR, 55, None),
    f!("kids", "Dečji meki: ksilofon", "Kids Soft: a xylophone", Sine, 3, 784, MAJOR, 60, None),
];

/// The six moments SOUNDSET has, in its order.
const LEGACY: [&str; 6] = ["start", "open", "close", "error", "mail", "done"];

/// The ratio of each semitone, in thousandths.
const SEMI: [u32; 12] = [1000, 1059, 1122, 1189, 1260, 1335, 1414, 1498, 1587, 1682, 1782, 1888];

fn hz_of(font: &Font, step: i8) -> u32 {
    let s = step as i32;
    let oct = s.div_euclid(7);
    let semi = font.scale[s.rem_euclid(7) as usize];
    let mut hz = font.root * SEMI[semi as usize] / 1000;
    if oct >= 0 {
        hz <<= oct.min(3);
    } else {
        hz >>= (-oct).min(3);
    }
    hz
}

/// A moment's notes in a font: (hertz, ms), into `out`; how many.
fn notes(font: &Font, m: &Moment, out: &mut [(u32, u32); 8]) -> usize {
    let mut n = 0;
    for &(step, len) in m.shape.iter().take(8) {
        out[n] = (if step == REST { 0 } else { hz_of(font, step) }, font.eighth * len as u32);
        n += 1;
    }
    n
}

pub fn moment_number(w: &str) -> Option<usize> {
    MOMENTS
        .iter()
        .position(|m| m.word.eq_ignore_ascii_case(w) || m.en.eq_ignore_ascii_case(w) || m.sr.eq_ignore_ascii_case(w))
}

fn font_number(w: &str) -> Option<usize> {
    FONTS.iter().position(|f| f.word.eq_ignore_ascii_case(w))
}

fn look_number() -> usize {
    (var_text("look").map_or(0, neo_look::number) as usize).min(FONTS.len() - 1)
}

/// Which font: a made one, or one of yours in SOUNDS:.
enum Which {
    Made(usize),
    File,
}

/// The font chosen now (ENVARC:soundfont); None when unset (SOUNDSET's
/// six moments only, as before).
fn chosen() -> Option<Which> {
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
static mut CLIP: [u8; 2 * 24 * 1200] = [0; 2 * 24 * 1200];

fn render(voice: Voice, fall: u32, notes: &[(u32, u32)]) -> usize {
    // One thread of Neo DOS uses the clip.
    let clip = unsafe { &mut *core::ptr::addr_of_mut!(CLIP) };
    let mut at = 0usize;
    for &(hz, ms) in notes {
        let n = (24 * ms as usize).min(clip.len() / 2 - at);
        for k in 0..n {
            let v = if hz == 0 {
                0
            } else {
                let p = ((k as u64 * hz as u64 * 1000 / 24_000) % 1000) as u32;
                let wave = match voice {
                    Voice::Sine => crate::soundset::sine(p),
                    Voice::Square => {
                        if p < 500 {
                            700
                        } else {
                            -700
                        }
                    }
                    Voice::Triangle => {
                        if p < 500 {
                            p as i32 * 4 - 1000
                        } else {
                            3000 - p as i32 * 4
                        }
                    }
                };
                let edge = (k.min(n - k) as i32 * 1000 / 120).min(1000);
                let left = 1000 - (k as i32 * 1000 / n.max(1) as i32) * fall as i32 / 4;
                wave * 6 * edge / 1000 * left / 1000
            };
            let v = v.clamp(-8000, 8000) as i16;
            clip[2 * (at + k)..2 * (at + k) + 2].copy_from_slice(&v.to_le_bytes());
        }
        at += n;
    }
    2 * at
}

fn out(bytes: usize) {
    let clip = unsafe { &mut *core::ptr::addr_of_mut!(CLIP) };
    let _ = neo_rt::hardware(crate::KEYBOARD, 40, &mut clip[..bytes]);
}

/// Plays moment `m` in made font `f`; the six SOUNDSET moments of a font
/// with a legacy set sound as they always did.
fn play_made(f: usize, m: usize) {
    let font = &FONTS[f];
    if let (Some(set), Some(k)) = (font.legacy, LEGACY.iter().position(|w| *w == MOMENTS[m].word)) {
        crate::soundset::play_legacy(set, k);
        return;
    }
    let mut ns = [(0u32, 0u32); 8];
    let n = notes(font, &MOMENTS[m], &mut ns);
    crate::access::caption("Zvuk: zvučni font", "Sound: a sound font");
    out(render(font.voice, font.fall, &ns[..n]));
}

// ------------------------------------------------- fonts of your own

/// Reads `SOUNDS:<name>.neosound/<file>` (DH0:sounds/) into `buf`.
fn read_font_file(name: &str, file: &str, buf: &mut [u8]) -> Option<usize> {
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
fn font_txt(name: &str) -> Option<&'static str> {
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let n = read_font_file(name, "font.txt", buf)?;
    core::str::from_utf8(&buf[..n]).ok()
}

/// A key's value in font.txt.
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case(key))
        .map(|(_, v)| v.trim())
}

/// Plays a moment from font.txt; false when the file has no line for it
/// (or the line cannot be played), so the base font answers.
fn play_file(name: &str, text: &str, m: usize) -> bool {
    let Some(line) = value(text, MOMENTS[m].word) else { return false };
    if let Some(rest) = line.strip_prefix("synth") {
        let mut ns = [(0u32, 0u32); 16];
        let mut n = 0;
        for part in rest.split_whitespace().take(16) {
            let Some((h, ms)) = part.split_once(':') else { continue };
            let (Ok(h), Ok(ms)) = (h.parse::<u32>(), ms.parse::<u32>()) else { continue };
            ns[n] = (h.min(8000), ms.min(1000));
            n += 1;
        }
        let voice = match value(text, "voice").unwrap_or("sine") {
            v if v.eq_ignore_ascii_case("square") => Voice::Square,
            v if v.eq_ignore_ascii_case("triangle") => Voice::Triangle,
            _ => Voice::Sine,
        };
        crate::access::caption("Zvuk: zvučni font", "Sound: a sound font");
        out(render(voice, 2, &ns[..n]));
        return n > 0;
    }
    play_wav(name, line)
}

/// A WAV beside font.txt: 24 kHz, mono, 16-bit PCM; the data is played
/// as it is (up to 1.2 s).
fn play_wav(name: &str, file: &str) -> bool {
    let clip = unsafe { &mut *core::ptr::addr_of_mut!(CLIP) };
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
    crate::access::caption("Zvuk: zvučni font", "Sound: a sound font");
    out(len & !1);
    true
}

/// The font in use answers moment `m`: yours from SOUNDS: (or its base,
/// or Neo Silver), or a made one.
fn play_in(which: Which, m: usize) {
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
    if !sound_on() {
        return;
    }
    let Some(m) = moment_number(word) else { return };
    match chosen() {
        Some(which) => play_in(which, m),
        None => {
            if LEGACY.contains(&MOMENTS[m].word) {
                crate::soundset::moment(word);
            }
        }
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

fn use_font(word: &str) {
    let w = word.trim();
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
    let (Some(from), false) = (from, n.is_empty() || !n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')) else {
        println!("SOUNDFONT MAKE <{}> [FROM <font>]", tr("ime", "name"));
        return;
    };
    let font = &FONTS[from];
    static mut OUT: [u8; 6144] = [0; 6144];
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    struct W<'a> {
        buf: &'a mut [u8],
        len: usize,
    }
    impl W<'_> {
        fn put(&mut self, s: &str) {
            let b = s.as_bytes();
            let k = b.len().min(self.buf.len() - self.len);
            self.buf[self.len..self.len + k].copy_from_slice(&b[..k]);
            self.len += k;
        }
    }
    let mut o = W { buf, len: 0 };
    let mut put = |s: &str| o.put(s);
    put("sounds/");
    put(n);
    put(".neosound/font.txt");
    drop(put);
    let name_len = o.len;
    let mut put = |s: &str| o.put(s);
    put("# Neo sound font (step 1466). One line per moment: synth hertz:ms ... or a WAV beside this file.\n");
    put("name=");
    put(n);
    put("\nauthor=\nlicence=CC0\nbase=");
    put(font.word);
    put("\nvoice=");
    put(match font.voice {
        Voice::Sine => "sine",
        Voice::Square => "square",
        Voice::Triangle => "triangle",
    });
    put("\n");
    for m in MOMENTS.iter() {
        let mut ns = [(0u32, 0u32); 8];
        let k = notes(font, m, &mut ns);
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}=synth", m.word));
        for (h, ms) in &ns[..k] {
            let _ = core::fmt::Write::write_fmt(&mut t, format_args!(" {}:{}", h, ms));
        }
        t.push("\n");
        put(t.as_str());
    }
    drop(put);
    match neo_rt::put(VOLUMES[crate::DH0].1, &o.buf[..o.len], name_len) {
        Ok(_) => println!(
            "{} SOUNDS:{}.neosound/font.txt ({} {}); SOUNDFONT USE {}",
            tr("Napravljeno:", "Made:"),
            n,
            tr("od", "from"),
            name_of(font).as_str(),
            n
        ),
        Err(_) => println!(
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
    let clip = unsafe { &mut *core::ptr::addr_of_mut!(CLIP) };
    // 12 ms: a 2.4 kHz tick that dies away at once.
    let n = 24 * 12;
    for k in 0..n {
        let p = ((k as u64 * 2400 * 1000 / 24_000) % 1000) as u32;
        let left = (n - k) as i32 * 1000 / n as i32;
        let v = (crate::soundset::sine(p) * 5 * left / 1000 * left / 1000).clamp(-6000, 6000) as i16;
        clip[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
    }
    out(2 * n);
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

/// SOUNDFONT (SR ZVUCNIFONT, step 1466).
pub fn command(_shell: &Shell, arg: &str) {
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
    } else if is("clicks") || is("klikovi") {
        clicks(rest);
    } else {
        list();
    }
}
