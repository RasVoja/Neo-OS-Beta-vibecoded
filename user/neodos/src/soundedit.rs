//! The sound font editor (step 1470): the theme editor's Sounds page.
//! `SOUNDFONT EDIT` (SR `ZVUCNIFONT UREDI`), Prefs › Sound › *Edit the
//! sound font* or Look › *Sound font* opens a window: the 40 moments on
//! the left, the chosen one's notes as bars on the right. A click in the
//! bars makes a note higher or lower, W puts a WAV of yours in its place
//! (any rate, up to one second, turned into the font's form by
//! `neo-wave.library`), R brings the base font's sound back, S keeps it
//! all as your font in `SOUNDS:`; the made fonts never change.
//!
//! The same without a window: `SOUNDFONT SET <moment> synth 880:90 ...`,
//! `SOUNDFONT SET <moment> <file.wav>`, `RESET <moment>`, `SAVE AS
//! <name>`, and a whole font as one file: `EXPORT <name> [TO <file.zip>]`,
//! `IMPORT <file.zip>`.
//!
//! End user: click, hear it at once, S keeps it. Power user: font.txt is
//! plain text, one line a moment; the export is an ordinary ZIP.
//!
//! Inspired by: IconEdit's click-and-see (Amiga, 1985), Theme Central
//! (CTRL Computer Systems, 1996), Winamp's one-file skins (1997).

use crate::ctxrun::{row, Ctx, Row};
use crate::soundfont::{chosen, font_txt, look_number, name_ok, parse_notes, value, Which};
use crate::{setenv, tr, var_text, Shell, Txt, VOLUMES};
use neo_gfx::{Event, Window};
use neo_rt::println;
use neo_sound::{font_number, moment_number, Voice, FONTS, MOMENTS};

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
const PICK: u32 = 0xC8DAEE;
/// The moments: two columns of twenty.
const LX: i32 = 12;
const LY: i32 = 34;
const LW: i32 = 150;
const LH: i32 = 16;
/// The notes: eight bars.
const NX: i32 = 336;
const NY: i32 = 92;
const NW: i32 = 36;
/// Two pixels a semitone, five octaves from 110 Hz.
const SEMIS: i32 = 60;
const NH: i32 = 2 * SEMIS;
/// The buttons under the bars.
const BY: i32 = 262;
const BUTTONS: [(&str, &str, u8); 8] = [
    ("Pusti (P)", "Play (P)", b'p'),
    ("Nota + (N)", "Note + (N)", b'n'),
    ("Nota - (X)", "Note - (X)", b'x'),
    ("Glas (V)", "Voice (V)", b'v'),
    ("WAV (W)", "WAV (W)", b'w'),
    ("Vrati (R)", "Reset (R)", b'r'),
    ("Sačuvaj (S)", "Save (S)", b's'),
    ("Izvezi (E)", "Export (E)", b'e'),
];

#[derive(Clone, Copy)]
struct Line {
    buf: [u8; 168],
    len: usize,
}

impl Line {
    const NONE: Line = Line { buf: [0; 168], len: 0 };

    fn of(s: &str) -> Line {
        let mut l = Line::NONE;
        l.push(s);
        l
    }

    fn push(&mut self, s: &str) {
        for c in s.chars() {
            let n = c.len_utf8();
            if self.len + n > self.buf.len() {
                return;
            }
            c.encode_utf8(&mut self.buf[self.len..]);
            self.len += n;
        }
    }

    fn text(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl core::fmt::Write for Line {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.push(s);
        Ok(())
    }
}

/// The font being worked on.
struct Work {
    name: Line,
    author: Line,
    licence: Line,
    base: usize,
    voice: Voice,
    lines: [Line; MOMENTS.len()],
}

static mut WORK: Work = Work {
    name: Line::NONE,
    author: Line::NONE,
    licence: Line::NONE,
    base: 0,
    voice: Voice::Sine,
    lines: [Line::NONE; MOMENTS.len()],
};

fn work() -> &'static mut Work {
    // One command at a time, on Neo DOS's one thread.
    unsafe { &mut *core::ptr::addr_of_mut!(WORK) }
}

fn voice_word(v: Voice) -> &'static str {
    match v {
        Voice::Sine => "sine",
        Voice::Square => "square",
        Voice::Triangle => "triangle",
    }
}

/// A made font's moment as a synth line.
fn made_line(font: usize, m: usize) -> Line {
    let mut ns = [(0u32, 0u32); 8];
    let n = neo_sound::font_notes(font, m, &mut ns);
    synth(&ns[..n])
}

fn synth(ns: &[(u32, u32)]) -> Line {
    let mut l = Line::of("synth");
    for (hz, ms) in ns {
        let _ = core::fmt::Write::write_fmt(&mut l, format_args!(" {}:{}", hz, ms));
    }
    l
}

impl Work {
    fn from_made(&mut self, name: &str, font: usize) {
        self.name = Line::of(name);
        self.author = Line::NONE;
        self.licence = Line::of("CC0");
        self.base = font;
        self.voice = FONTS[font].voice;
        for m in 0..MOMENTS.len() {
            self.lines[m] = made_line(font, m);
        }
    }

    /// A font of SOUNDS:; false when there is none called `name`.
    fn from_file(&mut self, name: &str) -> bool {
        let Some(text) = font_txt(name) else { return false };
        let base = value(text, "base").and_then(font_number).unwrap_or(0);
        self.from_made(name, base);
        self.author = Line::of(value(text, "author").unwrap_or(""));
        self.licence = Line::of(value(text, "licence").unwrap_or(""));
        self.voice = crate::soundfont::voice_of(text);
        for (m, l) in self.lines.iter_mut().enumerate() {
            if let Some(v) = value(text, MOMENTS[m].word) {
                *l = Line::of(v);
            }
        }
        true
    }

    /// The font in use: yours as it is, or a made one as the start of
    /// `mine` (SR `moj`), which is never written over the made one.
    fn from_use(&mut self) {
        if let Some(Which::File) = chosen() {
            if self.from_file(var_text("soundfont").unwrap_or("").trim()) {
                return;
            }
        }
        let made = match chosen() {
            Some(Which::Made(k)) => k,
            _ => look_number(),
        };
        let mine = if crate::dos_lang() >= 2 { "moj" } else { "mine" };
        // An earlier font of yours is not lost: it is opened again.
        if !self.from_file(mine) {
            self.from_made(mine, made);
        }
    }

    /// Writes SOUNDS:<name>.neosound/font.txt.
    fn write(&self) -> bool {
        static mut OUT: [u8; 8192] = [0; 8192];
        // One command at a time.
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
        let mut n = 0;
        let mut put = |s: &str| {
            let k = s.len().min(buf.len() - n);
            buf[n..n + k].copy_from_slice(&s.as_bytes()[..k]);
            n += k;
            n
        };
        put("sounds/");
        put(self.name.text());
        let name_len = put(".neosound/font.txt");
        put("# Neo sound font (step 1466). One line per moment: synth hertz:ms ... or a WAV beside this file.\n");
        for (key, v) in [
            ("name=", self.name.text()),
            ("author=", self.author.text()),
            ("licence=", self.licence.text()),
            ("base=", FONTS[self.base].word),
            ("voice=", voice_word(self.voice)),
        ] {
            put(key);
            put(v);
            put("\n");
        }
        for (m, l) in self.lines.iter().enumerate() {
            put(MOMENTS[m].word);
            put("=");
            put(l.text());
            put("\n");
        }
        neo_rt::put(VOLUMES[crate::DH0].1, &buf[..n], name_len).is_ok()
    }

    /// Kept, and the desk hears it at once when it is the font in use.
    fn keep(&self) -> bool {
        let ok = self.write();
        if ok && var_text("soundfont").is_some_and(|t| t.trim().eq_ignore_ascii_case(self.name.text())) {
            crate::soundfont::tell_desk();
        }
        ok
    }

    fn notes(&self, m: usize, out: &mut [(u32, u32); 8]) -> Option<usize> {
        let rest = self.lines[m].text().strip_prefix("synth")?;
        let mut n = 0;
        for note in parse_notes(rest).take(8) {
            out[n] = note;
            n += 1;
        }
        Some(n)
    }

    fn play(&self, m: usize) {
        crate::soundfont::play_line(self.name.text(), self.voice, self.lines[m].text());
    }
}

/// For SOUNDFONT MAKE: a new font of yours from a made one.
pub fn write_made(name: &str, from: usize) -> bool {
    let w = work();
    w.from_made(name, from);
    w.keep()
}

fn no_disk() -> Txt {
    tr("nema diska za pisanje (DH0:)", "no disk to write to (DH0:)")
}

// ------------------------------------------------------- a WAV of yours

static mut PCM: [i16; neo_sound::RATE] = [0; neo_sound::RATE];

/// Reads a WAV of any rate, one second of it at most, into the font's
/// form and puts it beside font.txt as `<moment>.wav`.
fn take_wav(f: neo_rt::Handle, font: &str, m: usize) -> Result<usize, Txt> {
    // One command at a time, on Neo DOS's one thread.
    let (raw, pcm) = unsafe { (&mut *core::ptr::addr_of_mut!(RAW), &mut *core::ptr::addr_of_mut!(PCM)) };
    let bad = |p: neo_wave::Problem| {
        let (sr, en) = p.text();
        tr(sr, en)
    };
    let len = neo_rt::file_size(f).unwrap_or(0) as usize;
    let got = neo_rt::read(f, &mut raw[..4096], 0).unwrap_or(0);
    let format = neo_wave::parse(&raw[..got], len).map_err(bad)?;
    let mut reader = neo_wave::Reader::new(format);
    let fb = format.frame_bytes().max(1);
    let (mut off, mut n) = (format.data, 0);
    let end = format.data + format.data_len;
    while n < pcm.len() && off < end {
        let want = (end - off).min(raw.len() - raw.len() % fb);
        let got = neo_rt::read(f, &mut raw[..want], off as u64).unwrap_or(0);
        if got < fb {
            break;
        }
        let (used, k) = reader.push(&raw[..got], &mut pcm[n..]);
        off += used.max(fb);
        n += k;
    }
    // A cut end does not click: 5 ms down to nothing.
    let tail = n.min(120);
    for (k, v) in pcm[n - tail..n].iter_mut().enumerate() {
        *v = (*v as i32 * (tail - k) as i32 / tail as i32) as i16;
    }
    let mut path = Txt::new();
    for part in ["sounds/", font, ".neosound/", MOMENTS[m].word, ".wav"] {
        path.push(part);
    }
    let p = path.as_str().as_bytes();
    let all = p.len() + 44 + 2 * n;
    raw[..p.len()].copy_from_slice(p);
    raw[p.len()..p.len() + 44].copy_from_slice(&neo_wave::header(n));
    for (k, v) in pcm[..n].iter().enumerate() {
        let at = p.len() + 44 + 2 * k;
        raw[at..at + 2].copy_from_slice(&v.to_le_bytes());
    }
    match neo_rt::put(VOLUMES[crate::DH0].1, &raw[..all], p.len()) {
        Ok(_) => Ok(n),
        Err(_) => Err(no_disk()),
    }
}

/// The file's pieces, and then the finished WAV with its name.
static mut RAW: [u8; 56 * 1024] = [0; 56 * 1024];

fn wav_line(m: usize) -> Line {
    let mut l = Line::of(MOMENTS[m].word);
    l.push(".wav");
    l
}

// ----------------------------------------------------- without a window

/// SOUNDFONT SET <moment> <synth hz:ms ... | file.wav>.
pub fn set(shell: &Shell, arg: &str) {
    let (word, what) = arg.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg, ""));
    let (Some(m), false) = (moment_number(word), what.is_empty()) else {
        println!(
            "SOUNDFONT SET <{}> <synth 880:90 1109:90 ... | {}.wav>",
            tr("trenutak", "moment"),
            tr("fajl", "file")
        );
        return;
    };
    let w = work();
    w.from_use();
    if let Some(rest) = what.strip_prefix("synth").or_else(|| what.strip_prefix("SYNTH")) {
        let mut ns = [(0u32, 0u32); 8];
        let mut n = 0;
        for note in parse_notes(rest).take(8) {
            ns[n] = note;
            n += 1;
        }
        if n == 0 {
            println!("{}", tr("Nijedna nota nije hertz:ms (440:120).", "No note reads hertz:ms (440:120)."));
            return;
        }
        w.lines[m] = synth(&ns[..n]);
    } else {
        let Some(f) = shell.open(what) else { return crate::no_file(what) };
        let r = take_wav(f, w.name.text(), m);
        let _ = neo_rt::close(f);
        match r {
            Ok(n) => {
                w.lines[m] = wav_line(m);
                println!("  {}: {} ms, 24 kHz mono", what, n / 24);
            }
            Err(e) => return println!("{}: {}", what, e.as_str()),
        }
    }
    finish(w, m);
}

/// SOUNDFONT RESET <moment>: the base font's sound again.
pub fn reset(arg: &str) {
    let Some(m) = moment_number(arg.trim()) else {
        return println!("SOUNDFONT RESET <{}>", tr("trenutak", "moment"));
    };
    let w = work();
    w.from_use();
    w.lines[m] = made_line(w.base, m);
    finish(w, m);
}

fn finish(w: &Work, m: usize) {
    if !w.keep() {
        return println!("SOUNDFONT: {}", no_disk());
    }
    println!(
        "{} · {}={}  (SOUNDS:{}.neosound)",
        tr(MOMENTS[m].sr, MOMENTS[m].en).as_str(),
        MOMENTS[m].word,
        w.lines[m].text(),
        w.name.text()
    );
    w.play(m);
}

/// SOUNDFONT SAVE AS <name>: the font in use under a new name, its WAVs
/// too.
pub fn save_as(arg: &str) {
    let mut w = arg.split_whitespace();
    let mut n = w.next().unwrap_or("");
    if n.eq_ignore_ascii_case("as") || n.eq_ignore_ascii_case("kao") {
        n = w.next().unwrap_or("");
    }
    if !name_ok(n) {
        return println!("SOUNDFONT SAVE AS <{}>", tr("ime", "name"));
    }
    let f = work();
    f.from_use();
    let from = f.name;
    f.name = Line::of(n);
    if !f.write() {
        return println!("SOUNDFONT SAVE AS: {}", no_disk());
    }
    let mut wavs = 0;
    if !from.text().eq_ignore_ascii_case(n) {
        for l in f.lines.iter().filter(|l| !l.text().starts_with("synth")) {
            wavs += copy_beside(from.text(), n, l.text()) as usize;
        }
    }
    println!("{} SOUNDS:{}.neosound (WAV: {}); SOUNDFONT USE {}", tr("Sačuvano:", "Saved:"), n, wavs, n);
}

fn copy_beside(from: &str, to: &str, file: &str) -> bool {
    // One command at a time, on Neo DOS's one thread.
    let raw = unsafe { &mut *core::ptr::addr_of_mut!(RAW) };
    let mut path = Txt::new();
    for part in ["sounds/", to, ".neosound/", file] {
        path.push(part);
    }
    let p = path.as_str().as_bytes();
    raw[..p.len()].copy_from_slice(p);
    let Some(n) = crate::soundfont::read_font_file(from, file, &mut raw[p.len()..]) else { return false };
    neo_rt::put(VOLUMES[crate::DH0].1, &raw[..p.len() + n], p.len()).is_ok()
}

/// SOUNDFONT EXPORT <name> [TO <file.zip>]: the whole font as one ZIP.
pub fn export(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let n = w.next().unwrap_or("");
    if !name_ok(n) || font_txt(n).is_none() {
        return println!("SOUNDFONT EXPORT <{}> [TO <USB0:{}.neosound.zip>]", tr("tvoj font", "your font"), "moj");
    }
    let mut to = w.next().unwrap_or("");
    if to.eq_ignore_ascii_case("to") || to.eq_ignore_ascii_case("u") {
        to = w.next().unwrap_or("");
    }
    let mut line = Txt::new();
    line.push("pack ");
    if to.is_empty() || to.ends_with(':') || to.ends_with('/') {
        line.push(if to.is_empty() { "DH0:" } else { to });
        line.push(n);
        line.push(".neosound.zip");
    } else {
        line.push(to);
    }
    line.push(" DH0:sounds/");
    line.push(n);
    line.push(".neosound/");
    crate::zip::zip(shell, line.as_str());
}

/// SOUNDFONT IMPORT <file.zip>: into SOUNDS:, under the file's name.
pub fn import(shell: &Shell, arg: &str) {
    let file = arg.split_whitespace().next().unwrap_or("");
    let last = file.rsplit(['/', ':']).next().unwrap_or("");
    let n = last.split('.').next().unwrap_or("");
    let Some(data) = name_ok(n).then(|| crate::zip::load(shell, file)).flatten() else {
        return println!("SOUNDFONT IMPORT <{}.neosound.zip>", tr("ime", "name"));
    };
    // Only a sound font goes into SOUNDS:.
    if !neo_zip::Archive::open(data).is_ok_and(|a| a.find("font.txt").is_some()) {
        return println!("{}: {}", file, tr("nije zvučni font (nema font.txt)", "not a sound font (no font.txt)"));
    }
    let mut line = Txt::new();
    for part in ["unpack ", file, " TO DH0:sounds/", n, ".neosound/"] {
        line.push(part);
    }
    crate::zip::zip(shell, line.as_str());
    if font_txt(n).is_some() {
        println!("SOUNDFONT USE {}", n);
    }
}

// ----------------------------------------------------------- the window

/// The WAVs to choose from: volume and name.
struct Files {
    n: usize,
    sel: usize,
    rows: [(usize, Line); 18],
}

struct Ed {
    m: usize,
    note: usize,
    saved: bool,
    /// The line before the last change, for U.
    before: Option<(usize, Line)>,
    said: Txt,
    help: bool,
    /// The manual over the window (F2): its first line.
    manual: Option<usize>,
    files: Option<Files>,
}

fn semi_of(hz: u32) -> i32 {
    (0..=SEMIS).min_by_key(|&s| neo_sound::semitone(s as u32).abs_diff(hz)).unwrap_or(0)
}

fn button_at(k: usize) -> (i32, i32, i32, i32) {
    (NX + (k as i32 % 3) * 100, BY + (k as i32 / 3) * 26, 94, 22)
}

fn draw(win: &Window, w: &Work, e: &Ed) {
    let c = &win.canvas;
    c.rect(0, 0, W, H, BACK);
    let mut t = tr("Zvučni font: ", "Sound font: ");
    t.push(w.name.text());
    t.push(if e.saved { "" } else { " *" });
    c.text(LX, 10, t.as_str(), 1, ACCENT);
    c.rect(LX - 4, LY - 4, 2 * LW + 8, 20 * LH + 8, PANEL);
    for (k, m) in MOMENTS.iter().enumerate() {
        let (x, y) = (LX + (k as i32 / 20) * LW, LY + (k as i32 % 20) * LH);
        if k == e.m {
            c.rect(x - 2, y - 1, LW - 4, LH, PICK);
        }
        let own = w.lines[k].text() != made_line(w.base, k).text();
        c.text(x, y, tr(m.sr, m.en).as_str(), 1, if own { ACCENT } else { INK });
    }
    let m = &MOMENTS[e.m];
    c.text(NX, 34, tr(m.sr, m.en).as_str(), 1, ACCENT);
    c.text(NX, 52, tr(m.about.0, m.about.1).as_str(), 1, MUTED);
    c.rect(NX - 4, NY - 4, 8 * NW + 8, NH + 24, PANEL);
    c.frame(NX - 4, NY - 4, 8 * NW + 8, NH + 24, ACCENT);
    let mut ns = [(0u32, 0u32); 8];
    match w.notes(e.m, &mut ns) {
        Some(n) => {
            for (k, &(hz, ms)) in ns[..n].iter().enumerate() {
                let x = NX + k as i32 * NW;
                let wide = (ms as i32 * (NW - 6) / 400).clamp(6, NW - 6);
                let tall = if hz == 0 { 2 } else { 2 * semi_of(hz) + 2 };
                c.rect(x + 2, NY + NH - tall, wide, tall, if k == e.note { ACCENT } else { MUTED });
                if k == e.note {
                    c.frame(x, NY - 2, NW - 2, NH + 4, ACCENT);
                }
            }
            let mut t = Txt::new();
            if let Some(&(hz, ms)) = ns[..n].get(e.note) {
                let _ = core::fmt::Write::write_fmt(
                    &mut t,
                    format_args!(
                        "{} {}/{}: {} Hz, {} ms, {}",
                        tr("nota", "note").as_str(),
                        e.note + 1,
                        n,
                        hz,
                        ms,
                        voice_word(w.voice)
                    ),
                );
            }
            c.text(NX, NY + NH + 4, t.as_str(), 1, INK);
        }
        None => {
            c.text(NX + 8, NY + 40, tr("Tvoj snimak:", "A recording of yours:").as_str(), 1, INK);
            c.text(NX + 8, NY + 58, w.lines[e.m].text(), 1, ACCENT);
        }
    }
    c.text(
        NX,
        NY + NH + 26,
        tr("+ - ton · , . dužina · Tab nota", "+ - pitch · , . length · Tab note").as_str(),
        1,
        MUTED,
    );
    for (k, b) in BUTTONS.iter().enumerate() {
        let (x, y, bw, bh) = button_at(k);
        c.rect(x, y, bw, bh, PANEL);
        c.frame(x, y, bw, bh, ACCENT);
        c.text(x + 6, y + 4, tr(b.0, b.1).as_str(), 1, INK);
    }
    let foot = if e.said.as_str().is_empty() {
        tr(
            "Klik u stubiće menja ton · U poništava · F1 pomoć · Esc zatvara",
            "A click in the bars changes the pitch · U undoes · F1 help · Esc closes",
        )
    } else {
        let mut t = Txt::new();
        t.push(e.said.as_str());
        t
    };
    c.text(LX, H - 22, foot.as_str(), 1, INK);
    if let Some(f) = &e.files {
        c.rect(60, 30, W - 120, H - 70, PANEL);
        c.frame(60, 30, W - 120, H - 70, ACCENT);
        c.text(
            72,
            38,
            tr("Tvoji WAV fajlovi (Enter uzima, Esc nazad)", "Your WAV files (Enter takes, Esc back)").as_str(),
            1,
            ACCENT,
        );
        for (k, (v, l)) in f.rows[..f.n].iter().enumerate() {
            let y = 58 + k as i32 * LH;
            if k == f.sel {
                c.rect(68, y - 1, W - 136, LH, PICK);
            }
            let mut t = Txt::new();
            t.push(VOLUMES[*v].0);
            t.push(":");
            t.push(l.text());
            c.text(72, y, t.as_str(), 1, INK);
        }
    }
    if e.help {
        c.rect(40, 24, W - 80, H - 56, PANEL);
        c.frame(40, 24, W - 80, H - 56, ACCENT);
        for (k, (sr, en)) in HELP.iter().enumerate() {
            c.text(52, 34 + k as i32 * 20, tr(sr, en).as_str(), 1, if k == 0 { ACCENT } else { INK });
        }
    }
    let _ = win.drawn();
}

type Pair = (&'static str, &'static str);
const HELP: [Pair; 15] = [
    ("Uređivač zvučnog fonta", "The sound font editor"),
    (
        "Levo su 40 trenutaka; plavi su tvoji, crni iz polaznog fonta.",
        "Left: 40 moments; blue ones are yours, black from the base font.",
    ),
    (
        "Strelice ili klik biraju trenutak i odmah se čuje.",
        "The arrows or a click pick a moment and you hear it at once.",
    ),
    (
        "Desno su note: viši stubić je viši ton, širi je duži.",
        "Right: the notes; a taller bar is a higher tone, a wider one longer.",
    ),
    (
        "Klik u stubić menja ton. + i - pola tona, , i . dužina.",
        "A click in a bar sets the tone. + and - a semitone, , and . length.",
    ),
    ("Tab: sledeća nota. N dodaje notu, X je briše.", "Tab: the next note. N adds a note, X takes one away."),
    (
        "V: glas fonta (sine, square, triangle), za sve trenutke.",
        "V: the font's voice (sine, square, triangle), for every moment.",
    ),
    ("W: tvoj WAV umesto nota, do jedne sekunde.", "W: a WAV of yours instead of notes, one second at most."),
    ("R: zvuk polaznog fonta. U: poništi poslednju izmenu.", "R: the base font's sound. U: undo the last change."),
    (
        "S čuva u SOUNDS: i pali tvoj font; gotovi fontovi se ne menjaju.",
        "S keeps it in SOUNDS: and turns it on; made fonts never change.",
    ),
    (
        "E: ceo font kao jedan ZIP na DH0:, za drugi računar.",
        "E: the whole font as one ZIP on DH0:, for another computer.",
    ),
    (
        "Isto u Neo DOS-u: ZVUCNIFONT POSTAVI, VRATI, SACUVAJ KAO,",
        "The same in Neo DOS: SOUNDFONT SET, RESET, SAVE AS,",
    ),
    ("IZVEZI, UVEZI. Neo BASIC: ZVUK TRENUTAK \"done\".", "EXPORT, IMPORT. Neo BASIC: SOUND MOMENT \"done\"."),
    ("", ""),
    ("F2: priručnik. Bilo koji taster zatvara pomoć.", "F2: the manual. Any key closes the help."),
];

/// The WAVs on DH0:, RAM: and the first stick (not those inside fonts).
fn files() -> Files {
    let mut f = Files { n: 0, sel: 0, rows: [(0, Line::NONE); 18] };
    let mut name = [0u8; 100];
    for (v, vol) in VOLUMES.iter().enumerate() {
        if !["DH0", "RAM", "USB0"].contains(&vol.0) || !crate::present(vol.1) {
            continue;
        }
        let mut i = 0;
        while let Ok(k) = neo_rt::list(vol.1, i, &mut name) {
            i += 1;
            let Ok(s) = core::str::from_utf8(&name[..k.min(name.len())]) else { continue };
            let wav = s.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case("wav"));
            if k <= name.len() && wav && !s.contains(".neosound/") && f.n < f.rows.len() {
                f.rows[f.n] = (v, Line::of(s));
                f.n += 1;
            }
        }
    }
    f
}

impl Ed {
    fn change(&mut self, w: &mut Work, to: Line) {
        self.before = Some((self.m, w.lines[self.m]));
        w.lines[self.m] = to;
        self.saved = false;
        self.said = Txt::new();
        w.play(self.m);
    }

    fn say(&mut self, sr: &str, en: &str) {
        self.said = tr(sr, en);
    }

    fn pick(&mut self, w: &Work, m: usize) {
        self.m = m % MOMENTS.len();
        self.note = 0;
        self.said = Txt::new();
        w.play(self.m);
    }

    /// One of the letters (or its button); true when it was one.
    fn act(&mut self, shell: &Shell, w: &mut Work, k: u8) {
        let mut ns = [(0u32, 0u32); 8];
        let n = w.notes(self.m, &mut ns);
        match (k.to_ascii_lowercase(), n) {
            (b'p' | b' ', _) => w.play(self.m),
            (b'\t', Some(n)) if n > 0 => self.note = (self.note + 1) % n,
            (c @ (b'+' | b'=' | b'-' | b',' | b'.'), Some(n)) if self.note < n => {
                let (hz, ms) = ns[self.note];
                ns[self.note] = match c {
                    b'+' | b'=' => (neo_sound::semitone((semi_of(hz) + 1).min(SEMIS) as u32), ms),
                    b'-' => (neo_sound::semitone((semi_of(hz) - 1).max(0) as u32), ms),
                    b',' => (hz, ms.saturating_sub(20).max(20)),
                    _ => (hz, (ms + 20).min(400)),
                };
                self.change(w, synth(&ns[..n]));
            }
            (b'n', Some(n)) if n < 8 => {
                ns[n] = if n > 0 { ns[n - 1] } else { (659, 90) };
                self.note = n;
                self.change(w, synth(&ns[..n + 1]));
            }
            (b'n', None) => {
                self.note = 0;
                self.change(w, synth(&[(659, 90)]));
            }
            (b'x', Some(n)) if n > 1 => {
                let at = self.note.min(n - 1);
                ns.copy_within(at + 1.., at);
                self.note = at.min(n - 2);
                self.change(w, synth(&ns[..n - 1]));
            }
            (b'x', Some(_)) => self.say(
                "Poslednja nota ostaje (R vraća polazni zvuk).",
                "The last note stays (R brings the base sound back).",
            ),
            (b'v', _) => {
                w.voice = match w.voice {
                    Voice::Sine => Voice::Square,
                    Voice::Square => Voice::Triangle,
                    Voice::Triangle => Voice::Sine,
                };
                self.saved = false;
                w.play(self.m);
            }
            (b'w', _) => {
                let f = files();
                if f.n == 0 {
                    self.say("Nema WAV fajlova na DH0:, RAM: ni USB0:.", "No WAV files on DH0:, RAM: or USB0:.");
                } else {
                    self.files = Some(f);
                }
            }
            (b'r', _) => {
                self.note = 0;
                let l = made_line(w.base, self.m);
                self.change(w, l);
            }
            (b'u', _) => match self.before.take() {
                Some((m, l)) => {
                    self.m = m;
                    let now = w.lines[m];
                    w.lines[m] = l;
                    // U again brings it back.
                    self.before = Some((m, now));
                    self.saved = false;
                    w.play(m);
                }
                None => self.say("Nema šta da se poništi.", "Nothing to undo."),
            },
            (b's', _) => self.save(w),
            (b'e', _) => {
                self.save(w);
                if self.saved {
                    export(shell, w.name.text());
                    let mut t = tr("Izvezeno: DH0:", "Exported: DH0:");
                    t.push(w.name.text());
                    t.push(".neosound.zip");
                    self.said = t;
                }
            }
            _ => {}
        }
    }

    fn save(&mut self, w: &Work) {
        if !w.write() {
            self.saved = false;
            self.said = no_disk();
            return;
        }
        self.saved = true;
        // Kept and in use from now on (this also tells the desk).
        let mut line = Txt::new();
        line.push("save soundfont ");
        line.push(w.name.text());
        setenv(line.as_str());
        if var_text("soundset").is_none_or(|t| t.trim().eq_ignore_ascii_case("off")) {
            setenv("save soundset auto");
        }
        let mut t = tr("Sačuvano i u upotrebi: SOUNDS:", "Saved and in use: SOUNDS:");
        t.push(w.name.text());
        t.push(".neosound");
        self.said = t;
    }

    fn take_file(&mut self, w: &mut Work) {
        let Some(f) = self.files.take() else { return };
        let (v, l) = &f.rows[f.sel.min(f.n - 1)];
        let Ok(h) = neo_rt::open(VOLUMES[*v].1, l.text()) else {
            return self.say("Fajl ne može da se otvori.", "The file cannot be opened.");
        };
        let r = take_wav(h, w.name.text(), self.m);
        let _ = neo_rt::close(h);
        match r {
            Ok(_) => self.change(w, wav_line(self.m)),
            Err(e) => self.said = e,
        }
    }
}

const MENU: [Row; 11] = [
    row("Pusti", "Play", ("P", "P"), b"p"),
    row("Viši ton note", "Note higher", ("+", "+"), b"+"),
    row("Niži ton note", "Note lower", ("-", "-"), b"-"),
    row("Dodaj notu", "Add a note", ("N", "N"), b"n"),
    row("Izbaci notu", "Take the note out", ("X", "X"), b"x"),
    row("Glas: sinus, četvrtka, trougao", "Voice: sine, square, triangle", ("V", "V"), b"v"),
    row("Moj WAV umesto nota", "My WAV instead of notes", ("W", "W"), b"w").under(),
    row("Poništi", "Undo", ("U", "U"), b"u"),
    row("Vrati polazni zvuk", "Bring the base sound back", ("R", "R"), b"r"),
    row("Sačuvaj i uključi", "Save and use", ("S", "S"), b"s").under(),
    row("Podešavanja zvuka", "Sound settings", ("Win+,", "Win+,"), &[0, 2]),
];

/// SOUNDFONT EDIT [<moment>]: the window.
pub fn open(shell: &Shell, arg: &str) {
    crate::drawer::close_window();
    let title = if crate::dos_lang() >= 2 { "Zvuci" } else { "Sounds" };
    let Ok(win) = Window::open(title, W, H) else {
        println!(
            "{}",
            tr(
                "ZVUCNIFONT UREDI treba radni sto; u Neo DOS-u: SOUNDFONT SET <trenutak> synth 880:90.",
                "SOUNDFONT EDIT needs the desk; in Neo DOS: SOUNDFONT SET <moment> synth 880:90."
            )
        );
        return;
    };
    let w = work();
    w.from_use();
    let mut e = Ed {
        m: moment_number(arg.trim()).unwrap_or(23),
        note: 0,
        saved: true,
        before: None,
        said: Txt::new(),
        help: false,
        manual: None,
        files: None,
    };
    println!(
        "{}",
        tr(
            "Uređivač zvučnog fonta: klik na trenutak ga pušta, klik u stubiće menja ton; S čuva, Esc zatvara.",
            "Sound font editor: a click on a moment plays it, a click in the bars changes the pitch; S keeps, Esc closes."
        )
    );
    let mut esc = 0u8;
    let mut ctx = Ctx::new();
    draw(&win, w, &e);
    loop {
        let mut redraw = false;
        while let Some(ev) = ctx.next(&win) {
            redraw = true;
            if e.manual.is_none() && !e.help && e.files.is_none() {
                let took = ctx.table(&ev, (W, H), |x, y| {
                    let (col, row) = ((x - LX).div_euclid(LW), (y - LY).div_euclid(LH));
                    let slot = (x - NX).div_euclid(NW);
                    let mut ns = [(0u32, 0u32); 8];
                    if (0..2).contains(&col) && (0..20).contains(&row) {
                        e.m = (col * 20 + row) as usize;
                        e.note = 0;
                    }
                    let n = w.notes(e.m, &mut ns);
                    if (NY..NY + NH).contains(&y) && (0..n.unwrap_or(0) as i32).contains(&slot) {
                        e.note = slot as usize;
                    }
                    let mut off = 0u32;
                    if n.is_none() {
                        // A WAV has no notes to change.
                        off |= 0b10110;
                    }
                    if n == Some(8) {
                        off |= 1 << 3;
                    }
                    if n == Some(1) {
                        off |= 1 << 4;
                    }
                    if e.before.is_none() {
                        off |= 1 << 7;
                    }
                    (&MENU, !off)
                });
                if took {
                    continue;
                }
            }
            match ev {
                Event::Quit => {
                    let _ = win.close();
                    return;
                }
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(b'O') if esc == 1 => esc = 3,
                Event::Key(k) if esc >= 2 => {
                    let (f1, f2) = (esc == 3 && k == b'P', esc == 3 && k == b'Q');
                    esc = 0;
                    if f2 {
                        e.manual = if e.manual.is_some() { None } else { Some(0) };
                    } else if let Some(top) = e.manual {
                        e.manual = match k {
                            b'A' => Some(top.saturating_sub(1)),
                            b'B' => Some(top + 1),
                            _ => e.manual,
                        };
                    } else if f1 {
                        e.help = !e.help;
                    } else if let Some(f) = e.files.as_mut() {
                        match k {
                            b'A' => f.sel = f.sel.saturating_sub(1),
                            b'B' => f.sel = (f.sel + 1).min(f.n - 1),
                            _ => {}
                        }
                    } else {
                        let n = MOMENTS.len();
                        match k {
                            b'A' => e.pick(w, e.m + n - 1),
                            b'B' => e.pick(w, e.m + 1),
                            b'C' | b'D' => e.pick(w, e.m + 20),
                            _ => {}
                        }
                    }
                }
                Event::Key(b' ') if e.manual.is_some() => e.manual = e.manual.map(|t| t + crate::manview::page(H)),
                Event::Key(_) | Event::Click { .. } if e.manual.is_some() => e.manual = None,
                Event::Key(_) if e.help => e.help = false,
                Event::Key(b'\r' | b'\n') if e.files.is_some() => e.take_file(w),
                Event::Key(_) if e.files.is_some() => {}
                Event::Key(k) => {
                    esc = 0;
                    e.act(shell, w, k);
                }
                Event::Click { .. } if e.help => e.help = false,
                Event::Click { y, .. } if e.files.is_some() => {
                    let row = (y - 57).div_euclid(LH);
                    let hit = e.files.as_mut().is_some_and(|f| {
                        let ok = (0..f.n as i32).contains(&row);
                        if ok {
                            f.sel = row as usize;
                        }
                        ok
                    });
                    if hit {
                        e.take_file(w);
                    }
                }
                Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                    let (col, row) = ((x - LX).div_euclid(LW), (y - LY).div_euclid(LH));
                    let slot = (x - NX).div_euclid(NW);
                    if (0..2).contains(&col) && (0..20).contains(&row) {
                        e.pick(w, (col * 20 + row) as usize);
                    } else if (0..8).contains(&slot) && (NY..NY + NH).contains(&y) {
                        let mut ns = [(0u32, 0u32); 8];
                        if let Some(n) = w.notes(e.m, &mut ns) {
                            if (slot as usize) < n {
                                e.note = slot as usize;
                                ns[e.note].0 = neo_sound::semitone(((NY + NH - y) / 2).clamp(0, SEMIS) as u32);
                                e.change(w, synth(&ns[..n]));
                            } else {
                                // Past the last bar: a new note.
                                e.act(shell, w, b'n');
                            }
                        }
                    } else if let Some(k) = (0..BUTTONS.len()).find(|&k| {
                        let (bx, by, bw, bh) = button_at(k);
                        (bx..bx + bw).contains(&x) && (by..by + bh).contains(&y)
                    }) {
                        e.act(shell, w, BUTTONS[k].2);
                    }
                }
                _ => {}
            }
        }
        redraw |= ctx.settle();
        if esc == 1 {
            esc = 0;
            if e.manual.is_some() || e.help || e.files.is_some() {
                e.manual = None;
                e.help = false;
                e.files = None;
                redraw = true;
            } else {
                let _ = win.close();
                if !e.saved {
                    println!(
                        "{}",
                        tr(
                            "Uređivač zatvoren; izmene nisu sačuvane (S ih čuva sledeći put).",
                            "Editor closed; the changes were not kept (S keeps them next time)."
                        )
                    );
                }
                return;
            }
        }
        if redraw {
            if let Some(top) = e.manual {
                e.manual =
                    Some(crate::manview::draw(&win.canvas, W, H, &CHAPTER, top, (BACK, PANEL, ACCENT, INK, MUTED)));
                let _ = win.drawn();
                neo_rt::sleep(1);
                continue;
            }
            draw(&win, w, &e);
            if ctx.at.is_some() {
                ctx.paint(
                    &win,
                    &neo_gfx::ctxmenu::Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: 0xC4CCD4 },
                );
                let _ = win.drawn();
            }
        }
        neo_rt::sleep(1);
    }
}

// --------------------------------------------------------------- manual, lesson

const MANUAL: [Pair; 11] = [
    ("Zvučni font daje svakom trenutku sistema zvuk, kao što font slova daje svakom slovu oblik. Trenutaka je 40: otvaranje, greška, gotovo, pošta i drugi.", "A sound font gives every moment of the system a sound, the way a type font gives every letter a shape. There are 40 moments: open, error, done, mail and others."),
    ("Uključivanje: Podešavanja › Zvuk › Zvučni font › Prati izgled, ili SOUNDFONT USE AUTO. Dok ne izabereš font, sve je tiho.", "Turning it on: Prefs › Sound › Sound font › Follows the look, or SOUNDFONT USE AUTO. Until you pick a font everything is quiet."),
    ("Uređivač: Podešavanja › Zvuk › Uredi zvučni font, Izgled › Pokret i zvuk, ili ZVUCNIFONT UREDI. Levo su trenuci, desno note izabranog.", "The editor: Prefs › Sound › Edit the sound font, Look › Motion and sound, or SOUNDFONT EDIT. Moments on the left, the notes of the chosen one on the right."),
    ("Umesto nota može tvoj WAV do jedne sekunde (W). Bilo koja brzina i dubina; Neo ga pretvara u 24 kHz mono.", "Instead of notes it can be a WAV of yours, one second at most (W). Any rate and depth; Neo turns it into 24 kHz mono."),
    ("S čuva tvoj font u SOUNDS: i pali ga. Gotovi fontovi se nikad ne menjaju; R vraća zvuk polaznog fonta.", "S keeps your font in SOUNDS: and turns it on. The made fonts never change; R brings the base font's sound back."),
    ("E pravi jedan ZIP na DH0: za drugi računar; tamo ZVUCNIFONT UVEZI <fajl>.", "E makes one ZIP on DH0: for another computer; there SOUNDFONT IMPORT <file>."),
    ("Jačina: trenuci (SOUNDFONT VOLUME), glas (SPEAK VOLUME) i igre (GAMESOUND VOLUME) imaju svoju jačinu.", "Volume: moments (SOUNDFONT VOLUME), the voice (SPEAK VOLUME) and games (GAMESOUND VOLUME) each have their own."),
    ("Bez sluha ili bez zvučnika: ACCESS CAPTIONS ON piše trenutak na stolu. Bez gledanja: SOUNDFONT SAY ON ga izgovara.", "Without hearing or speakers: ACCESS CAPTIONS ON writes the moment on the desk. Without looking: SOUNDFONT SAY ON speaks it."),
    ("Klikovi koje osećaš (KLIKOVI ON): kratak mek klik na ivici klizača, pri prijanjanju prozora, na korak točkića i dug pritisak.", "Clicks you feel (CLICKS ON): a short soft click at a slider's edge, when a window snaps, on a wheel step and a long press."),
    ("Ambijentalni zvuk: Podešavanja › Zvuk, ili AMBIJENT KISA, MORE, KAFE, KAFANA, RADIO, IZGLED, ISKLJUCENO; GLASNOCA 0-100. U Fokusu, Tišini i na sastanku ćuti.", "Ambient sound: Prefs › Sound, or AMBIENT RAIN, SEA, CAFE, KAFANA, RADIO, LOOK, OFF; VOLUME 0-100. It is quiet in Focus, in Quiet and in a meeting."),
    ("Stanje kao zvuk (AMBIJENT STANJE ON): kopiranje mnogo fajlova je ton koji raste do kraja, skoro pun disk dubok ton. AMBIJENT STANJE PROBA pušta oba.", "State as sound (AMBIENT STATE ON): copying many files is a tone that rises to the end, a nearly full disk a low one. AMBIENT STATE TEST plays both."),
];

pub(crate) const LESSON: [Pair; 4] = [
    ("1/4: Otvori Podešavanja › Zvuk i kod Zvučni font izaberi Prati izgled. Otvori i zatvori Fioku: čuješ dva trenutka.", "1/4: Open Prefs › Sound and at Sound font choose Follows the look. Open and close the Drawer: you hear two moments."),
    ("2/4: Klikni Uredi zvučni font. Klikni trenutak Gotovo (done): čuješ ga, a desno su njegove note.", "2/4: Click Edit the sound font. Click the moment Done: you hear it, and its notes are on the right."),
    ("3/4: Klikni viši deo prvog stubića: ton raste. N dodaje notu, U poništava.", "3/4: Click higher in the first bar: the pitch rises. N adds a note, U undoes."),
    ("4/4: Pritisni S. Tvoj font je sačuvan i radi; vraćanje: Podešavanja › Zvuk › Prati izgled.", "4/4: Press S. Your font is saved and in use; the way back: Prefs › Sound › Follows the look."),
];

pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("Zvučni fontovi · priručnik (F2)", "Sound fonts · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &MANUAL),
        (("Lekcija: moj prvi zvuk", "Lesson: my first sound"), &LESSON),
    ],
};

/// MANUAL SOUNDFONT (SR PRIRUCNIK ZVUCNIFONT).
pub fn manual() {
    println!("{}", tr("Zvučni fontovi · priručnik", "Sound fonts · manual"));
    for (k, p) in MANUAL.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(p.0, p.1).as_str());
    }
    println!("{}", tr("Lekcija: UCI ZVUCNIFONT.", "A lesson: LEARN SOUNDFONT."));
}

/// LEARN SOUNDFONT (SR UCI ZVUCNIFONT).
pub fn learn() {
    println!("{}", tr("Lekcija: moj prvi zvuk.", "Lesson: my first sound."));
    for p in LESSON.iter() {
        println!("  {}", tr(p.0, p.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Ispod haube: ZVUCNIFONT POSTAVI done synth 880:90 1109:90; TYPE SOUNDS:moj.neosound/font.txt.",
            "Under the hood: SOUNDFONT SET done synth 880:90 1109:90; TYPE SOUNDS:mine.neosound/font.txt."
        )
    );
}
