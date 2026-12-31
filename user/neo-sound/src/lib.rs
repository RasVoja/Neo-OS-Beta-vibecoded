//! neo-sound.library (step 1468): one call, `play_moment`, for programs,
//! games and Neo BASIC.
//!
//! A program names what happened ("done", "error", "drop") and the sound
//! font in use answers in its own voice (steps 1466 and 1467). Nothing
//! here talks to the hardware: `play_moment` fills the program's buffer
//! with samples (24 kHz, mono, 16-bit) and the program hands them on, or
//! mixes them into its music with `mix_mono` or `mix_stereo`.
//!
//! - Quiet first: `Sound::parse("moments off")` (or no line at all) makes
//!   every moment silent, so a program need not ask.
//! - Never louder than the music: the mix brings a moment down to the
//!   peak of the music under it (and to a calm level over silence).
//! - Neo DOS tells a program the font in one line of its settings,
//!   `moments <font|off> [<volume>]` (`Sound::line` writes it).
//!
//! End user: every program and game sounds like your sound font. Power
//! user: `play_moment` in your own program, `SOUND MOMENT "done"` in Neo
//! BASIC, `SOUNDFONT MOMENT done` in scripts.
//!
//! Inspired by: AHI and datatypes (AmigaOS, 1992 and 1996), PlaySound
//! aliases (Windows 3.1, 1992), SoundPool (Android, 2008).

#![no_std]

#[cfg(test)]
extern crate std;

pub mod bed;
mod sinc;
pub mod stream;

pub const VERSION: &str = "0.1";
/// Samples a second.
pub const RATE: usize = 24_000;
/// The longest moment: 1.2 s.
pub const MAX_SAMPLES: usize = 24 * 1200;
/// Over silence a moment peaks here at most (a quarter of full scale).
pub const CALM: i32 = 8000;

/// How a note sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    pub shape: &'static [(i8, u8)],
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
    pub voice: Voice,
    pub fall: u32,
    pub root: u32,
    pub scale: &'static [u32; 7],
    pub eighth: u32,
    pub legacy: Option<usize>,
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
pub const LEGACY: [&str; 6] = ["start", "open", "close", "error", "mail", "done"];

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
pub fn notes(font: &Font, m: &Moment, out: &mut [(u32, u32); 8]) -> usize {
    let mut n = 0;
    for &(step, len) in m.shape.iter().take(8) {
        out[n] = (if step == REST { 0 } else { hz_of(font, step) }, font.eighth * len as u32);
        n += 1;
    }
    n
}

/// A set: its word, Serbian and English names, voice, and the notes of the
/// six moments in hertz and milliseconds (0 Hz is a rest).
pub struct Set {
    pub word: &'static str,
    pub sr: &'static str,
    pub en: &'static str,
    pub voice: Voice,
    /// How fast a note fades: 0 holds, 3 falls quickly (marimba).
    pub fall: u32,
    pub moments: [&'static [(u32, u32)]; 6],
}

pub const SETS: [Set; 6] = [
    Set {
        word: "silver",
        sr: "Neo srebro: tiho zvonce",
        en: "Neo Silver: a soft chime",
        voice: Voice::Sine,
        fall: 2,
        moments: [
            &[(659, 120), (880, 120), (1319, 260)],
            &[(880, 70), (1175, 90)],
            &[(1175, 70), (880, 90)],
            &[(330, 160), (0, 40), (311, 220)],
            &[(1319, 90), (0, 30), (1319, 90), (1760, 160)],
            &[(880, 90), (1109, 90), (1319, 200)],
        ],
    },
    Set {
        word: "ql",
        sr: "ICE: bipovi QL-a",
        en: "ICE: the QL's beeps",
        voice: Voice::Square,
        fall: 0,
        moments: [
            &[(1000, 80), (0, 30), (1500, 120)],
            &[(1200, 50)],
            &[(800, 50)],
            &[(200, 250)],
            &[(1500, 60), (0, 40), (1500, 60)],
            &[(1000, 60), (1500, 60), (2000, 80)],
        ],
    },
    Set {
        word: "roots",
        sr: "Roots: marimba",
        en: "Roots: marimba",
        voice: Voice::Sine,
        fall: 3,
        moments: [
            &[(392, 150), (494, 150), (587, 150), (784, 300)],
            &[(587, 110), (784, 140)],
            &[(784, 110), (587, 140)],
            &[(294, 180), (277, 260)],
            &[(784, 120), (988, 120), (784, 200)],
            &[(587, 120), (740, 120), (880, 240)],
        ],
    },
    Set {
        word: "frula",
        sr: "Ja volim Srbiju: frula",
        en: "Ja volim Srbiju: the frula",
        voice: Voice::Sine,
        fall: 1,
        moments: [
            &[(587, 160), (659, 120), (740, 120), (880, 320)],
            &[(880, 80), (988, 120)],
            &[(988, 80), (880, 120)],
            &[(440, 200), (415, 280)],
            &[(988, 100), (880, 100), (988, 180)],
            &[(740, 100), (880, 100), (1175, 260)],
        ],
    },
    Set {
        word: "chip",
        sr: "Retro: čip melodije",
        en: "Retro: chip tunes",
        voice: Voice::Square,
        fall: 1,
        moments: [
            &[(523, 70), (659, 70), (784, 70), (1047, 160)],
            &[(784, 40), (1047, 60)],
            &[(1047, 40), (784, 60)],
            &[(196, 90), (0, 30), (147, 200)],
            &[(1568, 50), (0, 20), (1568, 50), (2093, 90)],
            &[(784, 60), (988, 60), (1175, 60), (1568, 140)],
        ],
    },
    Set {
        word: "brass",
        sr: "Brass Works: duboki rog",
        en: "Brass Works: a low horn",
        voice: Voice::Triangle,
        fall: 0,
        moments: [
            &[(147, 220), (196, 220), (294, 400)],
            &[(220, 120), (294, 160)],
            &[(294, 120), (220, 160)],
            &[(98, 380)],
            &[(294, 140), (0, 40), (294, 140), (392, 240)],
            &[(196, 140), (247, 140), (294, 300)],
        ],
    },
];

/// A made font's moment as it sounds, for an editor: its notes, legacy
/// ones too.
pub fn font_notes(f: usize, m: usize, out: &mut [(u32, u32); 8]) -> usize {
    let font = &FONTS[f.min(FONTS.len() - 1)];
    let m = &MOMENTS[m.min(MOMENTS.len() - 1)];
    if let (Some(set), Some(k)) = (font.legacy, LEGACY.iter().position(|w| *w == m.word)) {
        let ns = SETS[set].moments[k];
        let n = ns.len().min(8);
        out[..n].copy_from_slice(&ns[..n]);
        return n;
    }
    notes(font, m, out)
}

/// The tone `s` semitones over 110 Hz (the A two octaves under 440).
pub fn semitone(s: u32) -> u32 {
    (110 << (s / 12).min(5)) * SEMI[(s % 12) as usize] / 1000
}

/// The moment called `w` (its word, or its name in English or Serbian).
pub fn moment_number(w: &str) -> Option<usize> {
    MOMENTS
        .iter()
        .position(|m| m.word.eq_ignore_ascii_case(w) || m.en.eq_ignore_ascii_case(w) || m.sr.eq_ignore_ascii_case(w))
}

/// The made font called `w`.
pub fn font_number(w: &str) -> Option<usize> {
    FONTS.iter().position(|f| f.word.eq_ignore_ascii_case(w))
}

/// A rough sine from a phase in thousandths of a turn (no floats needed).
pub fn sine(p: u32) -> i32 {
    // Bhaskara's approximation on a half turn, mirrored for the other half.
    let h = p % 500;
    let q = (h * (500 - h)) as i64;
    let v = 16 * q * 1000 / (1_250_000 - 4 * q).max(1);
    if p % 1000 < 500 {
        v as i32
    } else {
        -(v as i32)
    }
}

/// Notes (hertz, ms; 0 Hz a rest) as samples into `out`; how many.
pub fn render(voice: Voice, fall: u32, notes: &[(u32, u32)], out: &mut [i16]) -> usize {
    let mut at = 0usize;
    for &(hz, ms) in notes {
        let n = (24 * ms as usize).min(out.len() - at);
        for k in 0..n {
            let v = if hz == 0 {
                0
            } else {
                // Phase in thousandths of a turn.
                let p = ((k as u64 * hz as u64 * 1000 / RATE as u64) % 1000) as u32;
                let wave = match voice {
                    Voice::Sine => sine(p),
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
                // 5 ms edges, and the voice's fall over the note.
                let edge = (k.min(n - k) as i32 * 1000 / 120).min(1000);
                let left = 1000 - (k as i32 * 1000 / n.max(1) as i32) * fall as i32 / 4;
                wave * 6 * edge / 1000 * left / 1000
            };
            out[at + k] = v.clamp(-CALM, CALM) as i16;
        }
        at += n;
    }
    at
}

/// Moment `m` in made font `f`; the six SOUNDSET moments of a font with a
/// legacy set sound as they always did.
pub fn render_moment(f: usize, m: usize, out: &mut [i16]) -> usize {
    let font = &FONTS[f.min(FONTS.len() - 1)];
    let m = &MOMENTS[m.min(MOMENTS.len() - 1)];
    if let (Some(set), Some(k)) = (font.legacy, LEGACY.iter().position(|w| *w == m.word)) {
        let s = &SETS[set];
        return render(s.voice, s.fall, s.moments[k], out);
    }
    let mut ns = [(0u32, 0u32); 8];
    let n = notes(font, m, &mut ns);
    render(font.voice, font.fall, &ns[..n], out)
}

/// The click you feel (step 1473): 12 ms, a 2.4 kHz tick that dies away
/// at once. `soft` 0 is the strongest; each step takes a quarter off.
pub fn render_click(soft: u32, out: &mut [i16]) -> usize {
    let n = (24 * 12).min(out.len());
    let loud = 5 * (4 - soft.min(3)) as i32;
    for (k, o) in out[..n].iter_mut().enumerate() {
        let p = ((k as u64 * 2400 * 1000 / RATE as u64) % 1000) as u32;
        let left = (n - k) as i32 * 1000 / n as i32;
        *o = (sine(p) * loud / 4 * left / 1000 * left / 1000).clamp(-6000, 6000) as i16;
    }
    n
}

/// What a program knows about sound: the font (None: quiet) and how loud
/// its moments are, 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sound {
    pub font: Option<usize>,
    pub volume: u8,
}

impl Sound {
    pub const QUIET: Sound = Sound { font: None, volume: 100 };

    /// Reads `moments <font|off> [<volume>]`; None for any other line.
    pub fn parse(line: &str) -> Option<Sound> {
        let mut w = line.split_whitespace();
        if w.next() != Some("moments") {
            return None;
        }
        let font = w.next().and_then(font_number);
        let volume = w.next().and_then(|v| v.parse::<u8>().ok()).unwrap_or(100).min(100);
        Some(Sound { font, volume })
    }

    /// The line `parse` reads, into `put`.
    pub fn line(&self, put: &mut dyn FnMut(&str)) {
        put("moments ");
        put(self.font.map_or("off", |f| FONTS[f.min(FONTS.len() - 1)].word));
        put(" ");
        let mut d = [0u8; 3];
        let v = self.volume.min(100);
        d[0] = b'0' + v / 100;
        d[1] = b'0' + v / 10 % 10;
        d[2] = b'0' + v % 10;
        let from = if v >= 100 { 0 } else { 1 + (v < 10) as usize };
        put(core::str::from_utf8(&d[from..]).unwrap_or("0"));
        put("\n");
    }

    /// `play_moment("done")`: the samples to play, from `buf`; nothing
    /// while quiet or for a word no font knows.
    pub fn play_moment<'a>(&self, word: &str, buf: &'a mut [i16]) -> &'a [i16] {
        let (Some(f), Some(m)) = (self.font, moment_number(word)) else { return &[] };
        let n = render_moment(f, m, buf);
        level(&mut buf[..n], self.volume);
        &buf[..n]
    }
}

/// Brings samples to `volume` (0 to 100).
pub fn level(clip: &mut [i16], volume: u8) {
    if volume < 100 {
        for v in clip.iter_mut() {
            *v = (*v as i32 * volume as i32 / 100) as i16;
        }
    }
}

fn peak(s: &[i16]) -> i32 {
    s.iter().map(|v| (*v as i32).abs()).max().unwrap_or(0)
}

/// How much of a clip is kept over this music, in 1/1024: the clip never
/// peaks above the music, and over (near) silence it stays calm.
pub fn keep(music_peak: i32, clip_peak: i32) -> i32 {
    let room = if music_peak < 256 { CALM } else { music_peak };
    if clip_peak <= room {
        1024
    } else {
        room * 1024 / clip_peak
    }
}

/// Adds a mono clip to mono music; how many of the clip's samples went in
/// (the rest belongs in the next piece).
pub fn mix_mono(music: &mut [i16], clip: &[i16]) -> usize {
    let g = keep(peak(music), peak(clip));
    for (o, v) in music.iter_mut().zip(clip) {
        *o = o.saturating_add((*v as i32 * g / 1024) as i16);
    }
    music.len().min(clip.len())
}

/// Adds a mono clip to both sides of stereo music (left, right, ...); how
/// many of the clip's samples went in.
pub fn mix_stereo(music: &mut [i16], clip: &[i16]) -> usize {
    let g = keep(peak(music), peak(clip));
    for (o, v) in music.chunks_exact_mut(2).zip(clip) {
        let v = (*v as i32 * g / 1024) as i16;
        o[0] = o[0].saturating_add(v);
        o[1] = o[1].saturating_add(v);
    }
    (music.len() / 2).min(clip.len())
}

/// What the desk is told in one number: its font and volume (`Sound`) and
/// whether the clicks you feel are on (step 1473).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Desk {
    pub sound: Sound,
    pub clicks: bool,
    /// Who chose the font: 0 nobody (off), 1 the look, 2 a font of your
    /// own, 3 another made font.
    pub kind: u8,
}

impl Desk {
    pub fn pack(self) -> u64 {
        self.clicks as u64
            | (self.kind as u64 & 3) << 1
            | (self.sound.volume as u64) << 8
            | self.sound.font.map_or(0, |f| f as u64 + 1) << 16
    }

    pub fn unpack(v: u64) -> Desk {
        let font = (v >> 16 & 0xFF) as usize;
        Desk {
            sound: Sound {
                font: (1..=FONTS.len()).contains(&font).then(|| font - 1),
                volume: (v >> 8 & 0xFF).min(100) as u8,
            },
            clicks: v & 1 != 0,
            kind: (v >> 1 & 3) as u8,
        }
    }
}

/// One note of a font of your own, for the desk: moment, place (0 to 7),
/// voice, hertz and ms in one number.
pub fn pack_note(moment: usize, place: usize, voice: Voice, hz: u32, ms: u32) -> u64 {
    let v = match voice {
        Voice::Sine => 0,
        Voice::Square => 1,
        Voice::Triangle => 2,
    };
    (hz.min(8000) as u64)
        | (ms.min(1000) as u64) << 16
        | v << 32
        | (place as u64 & 7) << 40
        | (moment as u64 & 63) << 48
}

pub fn unpack_note(v: u64) -> (usize, usize, Voice, u32, u32) {
    let voice = match v >> 32 & 3 {
        1 => Voice::Square,
        2 => Voice::Triangle,
        _ => Voice::Sine,
    };
    let m = (v >> 48 & 63) as usize;
    (m.min(MOMENTS.len() - 1), (v >> 40 & 7) as usize, voice, (v & 0xFFFF) as u32, (v >> 16 & 0xFFFF) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{string::String, vec};

    #[test]
    fn sine_stays_in_range() {
        for p in 0..1000 {
            assert!(sine(p).abs() <= 1000);
        }
        assert!(sine(250) > 990);
    }

    #[test]
    fn every_moment_sounds_in_every_font() {
        let mut buf = vec![0i16; MAX_SAMPLES];
        for f in 0..FONTS.len() {
            for m in 0..MOMENTS.len() {
                let n = render_moment(f, m, &mut buf);
                assert!(n > 0, "{} {}", FONTS[f].word, MOMENTS[m].word);
                let p = peak(&buf[..n]);
                assert!((200..=CALM).contains(&p), "{} {} {p}", FONTS[f].word, MOMENTS[m].word);
            }
        }
    }

    #[test]
    fn words_are_all_different() {
        for (k, m) in MOMENTS.iter().enumerate() {
            assert_eq!(moment_number(m.word), Some(k));
        }
        for (k, f) in FONTS.iter().enumerate() {
            assert_eq!(font_number(f.word), Some(k));
        }
    }

    #[test]
    fn the_settings_line_goes_there_and_back() {
        for s in [Sound::QUIET, Sound { font: Some(6), volume: 70 }, Sound { font: Some(0), volume: 5 }] {
            let mut t = String::new();
            s.line(&mut |p| t.push_str(p));
            assert_eq!(Sound::parse(t.trim()), Some(s));
        }
        assert_eq!(Sound::parse("volume 70"), None);
    }

    #[test]
    fn quiet_is_quiet() {
        let mut buf = vec![0i16; MAX_SAMPLES];
        assert!(Sound::QUIET.play_moment("done", &mut buf).is_empty());
        let s = Sound { font: Some(0), volume: 100 };
        assert!(s.play_moment("nothing", &mut buf).is_empty());
        assert!(!s.play_moment("done", &mut buf).is_empty());
        assert!(!s.play_moment("gotovo", &mut buf).is_empty());
    }

    #[test]
    fn never_louder_than_the_music() {
        let clip = vec![8000i16; 100];
        let mut quiet_music = vec![1000i16; 200];
        assert_eq!(mix_mono(&mut quiet_music, &clip), 100);
        assert!(quiet_music[..100].iter().all(|v| (1900..=2000).contains(v)));
        assert!(quiet_music[100..].iter().all(|v| *v == 1000));
        let mut silence = vec![0i16; 60];
        assert_eq!(mix_stereo(&mut silence, &clip), 30);
        assert!(silence.iter().all(|v| *v == 8000));
        let mut loud = vec![32000i16; 100];
        mix_mono(&mut loud, &clip);
        assert!(loud.iter().all(|v| *v == i16::MAX));
    }

    #[test]
    fn the_desk_reads_what_it_is_told() {
        for font in [None, Some(0), Some(32)] {
            let d = Desk { sound: Sound { font, volume: 40 }, clicks: true, kind: 2 };
            assert_eq!(Desk::unpack(d.pack()), d);
        }
        assert_eq!(unpack_note(pack_note(39, 7, Voice::Triangle, 1319, 260)), (39, 7, Voice::Triangle, 1319, 260));
    }

    #[test]
    fn semitones_and_legacy_notes() {
        assert_eq!((semitone(0), semitone(24), semitone(60)), (110, 440, 3520));
        assert!((1..=60).all(|s| semitone(s) > semitone(s - 1)));
        let mut ns = [(0, 0); 8];
        let n = font_notes(0, moment_number("done").unwrap(), &mut ns);
        assert_eq!(&ns[..n], &[(880, 90), (1109, 90), (1319, 200)]);
    }

    #[test]
    fn a_click_is_short_and_soft() {
        let mut buf = [0i16; 600];
        let n = render_click(0, &mut buf);
        let a = peak(&buf[..n]);
        let n2 = render_click(2, &mut buf);
        assert_eq!((n, n2), (288, 288));
        assert!(peak(&buf[..n2]) < a && a <= 6000);
    }
}
