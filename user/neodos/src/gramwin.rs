//! Gramophone's own window (steps 310 and 311, first part; round 43):
//! Disc mode, the Neo CD player. A spinning disc on the left with the
//! track's number on its label, the tracks of a folder on the right
//! (`DH0:Music/` when none is given, or a folder on a stick, `USB0:`), a
//! progress bar and big buttons below.
//!
//! - `GRAMOPHONE [<folder>]` (SR `GRAMOFON`), or Neo menu › Programs ›
//!   Gramophone. Up and down choose, Enter plays the chosen track, Space
//!   pauses and goes on, N and P the next and previous track, the left
//!   and right arrows go back and forward 5 seconds, S stops. F1 the
//!   keys, F2 the manual, Esc keeps the place and closes.
//! - The music streams from the file a quarter of a second at a time, a
//!   little ahead of the clock, so a pause stops it at once; after the
//!   last track it stops. The place (folder, track, second) is kept in
//!   ENVARC:gramplace, so a long mix or a book goes on where it stopped
//!   (step 1239).
//! - The skin follows `GRAMOPHONE SKIN` (steps 312, 328, 441): Platinum,
//!   CDTV, CD32, 3DO and wood each get their colours; *look* takes the
//!   Platinum colours.
//!
//! End user: put music in DH0:Music/, open Gramophone, press Enter. Power
//! user: WAV of any rate, 8 to 32 bits, mono or stereo, is mixed to the
//! 24 kHz the sound card call takes (neo-wave.library); FLAC, MP3, Ogg
//! and the CD drive come with the Linux box and the disc driver.
//!
//! Inspired by: the 3DO CD Player (The 3DO Company, 1993), the Amiga
//! CDTV player (Commodore, 1991), the CD32 player (Commodore, 1993),
//! Winamp (Nullsoft, 1997).

use crate::{tr, Shell, KEYBOARD};
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::{Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const LH: i32 = 16;
const MAX: usize = 40;
const PATH: usize = 64;

/// The colours of a skin: back, panel, disc, label, ink, muted, accent.
#[derive(Clone, Copy)]
struct Skin {
    back: u32,
    panel: u32,
    disc: u32,
    label: u32,
    ink: u32,
    muted: u32,
    accent: u32,
}

const PLATINUM: Skin = Skin {
    back: 0xD8DADE,
    panel: 0xEEF0F3,
    disc: 0xB8BCC4,
    label: 0x2F6FD0,
    ink: 0x1E1E1E,
    muted: 0x6A6E76,
    accent: 0x2F6FD0,
};
const CDTV: Skin = Skin {
    back: 0x2A2A2E,
    panel: 0x3A3A40,
    disc: 0xA8A8B0,
    label: 0xC8C8D0,
    ink: 0xF0F0F0,
    muted: 0xA0A0A8,
    accent: 0xE04040,
};
const CD32: Skin = Skin {
    back: 0x10204A,
    panel: 0x1A2E66,
    disc: 0x6A8AD8,
    label: 0xF0C020,
    ink: 0xF0F4FF,
    muted: 0x9AAAD8,
    accent: 0xF0C020,
};
const THREEDO: Skin = Skin {
    back: 0x101010,
    panel: 0x1C1C1C,
    disc: 0x8A7A40,
    label: 0xD8B040,
    ink: 0xF2E6C0,
    muted: 0xA89870,
    accent: 0xD8B040,
};
const WOOD: Skin = Skin {
    back: 0x6A4426,
    panel: 0x7E5432,
    disc: 0x161616,
    label: 0xC83C2C,
    ink: 0xFBEBD0,
    muted: 0xD8B890,
    accent: 0xF0C878,
};

fn skin() -> &'static Skin {
    match crate::var_text("gramskin").unwrap_or("look").trim() {
        s if s.eq_ignore_ascii_case("cdtv") => &CDTV,
        s if s.eq_ignore_ascii_case("cd32") => &CD32,
        s if s.eq_ignore_ascii_case("3do") => &THREEDO,
        s if s.eq_ignore_ascii_case("wood") => &WOOD,
        _ => &PLATINUM,
    }
}

/// One track: its path and length.
#[derive(Clone, Copy)]
struct Track {
    path: [u8; PATH],
    n: usize,
    ms: u64,
}

impl Track {
    const NONE: Track = Track { path: [0; PATH], n: 0, ms: 0 };
    fn path(&self) -> &str {
        core::str::from_utf8(&self.path[..self.n]).unwrap_or("")
    }
    fn name(&self) -> &str {
        let p = self.path();
        let p = p.rsplit_once('/').map_or(p, |x| x.1);
        let p = p.rsplit_once(':').map_or(p, |x| x.1);
        p.rsplit_once('.').map_or(p, |x| x.0)
    }
}

static mut TRACKS: [Track; MAX] = [Track::NONE; MAX];

/// The WAV files of `folder`, sorted by name, with their lengths.
fn fill(shell: &Shell, folder: &str, tracks: &mut [Track; MAX]) -> usize {
    let Some((v, pre)) = shell.resolve(folder) else { return 0 };
    let (vol, dir) = crate::VOLUMES[v];
    let mut name = [0u8; 100];
    let (mut i, mut n) = (0u64, 0usize);
    while let Ok(k) = neo_rt::list(dir, i, &mut name) {
        i += 1;
        let f = core::str::from_utf8(&name[..k.min(name.len())]).unwrap_or("");
        let inside = f.len() > pre.len() && f.is_char_boundary(pre.len()) && f[..pre.len()].eq_ignore_ascii_case(pre);
        if !inside || f[pre.len()..].contains('/') {
            continue;
        }
        let wav = f.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case("wav"));
        let len = vol.len() + 1 + f.len();
        if wav && n < MAX && len <= PATH {
            let mut t = Track::NONE;
            t.path[..vol.len()].copy_from_slice(vol.as_bytes());
            t.path[vol.len()] = b':';
            t.path[vol.len() + 1..len].copy_from_slice(f.as_bytes());
            t.n = len;
            tracks[n] = t;
            n += 1;
        }
    }
    tracks[..n].sort_unstable_by(|a, b| a.path().cmp(b.path()));
    for t in tracks[..n].iter_mut() {
        t.ms = format_of(shell, t.path()).map_or(0, |(f, h)| {
            let _ = neo_rt::close(h);
            f.ms()
        });
    }
    n
}

/// A WAV file's format and its file handle (open).
fn format_of(shell: &Shell, path: &str) -> Option<(neo_wave::Format, neo_rt::Handle)> {
    let (v, p) = shell.resolve(path)?;
    let f = neo_rt::open(crate::VOLUMES[v].1, p).ok()?;
    let mut head = [0u8; 4096];
    let got = neo_rt::read(f, &mut head, 0).unwrap_or(0);
    match neo_wave::parse(&head[..got], usize::MAX / 2) {
        Ok(fm) => Some((fm, f)),
        Err(_) => {
            let _ = neo_rt::close(f);
            None
        }
    }
}

fn now_ms() -> u64 {
    neo_rt::stats().map_or(0, |s| s.ticks * 1000 / s.hz.max(1))
}

/// What plays: the file, where in it, the clock it keeps.
struct Player {
    file: Option<neo_rt::Handle>,
    format: Option<neo_wave::Format>,
    reader: Option<neo_wave::Reader>,
    /// The next byte to read, from the file's start.
    off: usize,
    /// Milliseconds sent to the sound card, from the track's start.
    fed: u64,
    /// The clock when the track (at `base` ms) started or went on.
    start: u64,
    base: u64,
    playing: bool,
    /// The card took the sound (false: no card, the clock still runs).
    heard: bool,
    /// The loudest sample of the last quarter second, 0 to 100, for the
    /// VU meter (step 996).
    level: u32,
    /// The card answers only once the piece has played (HDA): the window
    /// then sleeps less between pieces.
    waits: bool,
}

impl Player {
    const fn new() -> Player {
        Player {
            file: None,
            format: None,
            reader: None,
            off: 0,
            fed: 0,
            start: 0,
            base: 0,
            playing: false,
            heard: true,
            level: 0,
            waits: false,
        }
    }

    fn stop(&mut self) {
        if let Some(f) = self.file.take() {
            let _ = neo_rt::close(f);
        }
        self.format = None;
        self.reader = None;
        self.playing = false;
    }

    /// Where the track is, in milliseconds.
    fn at(&self) -> u64 {
        if self.playing {
            self.base + now_ms().saturating_sub(self.start)
        } else {
            self.base
        }
    }

    /// Opens `t` at `ms` and plays from there.
    fn open(&mut self, shell: &Shell, t: &Track, ms: u64) -> bool {
        self.stop();
        let Some((fm, f)) = format_of(shell, t.path()) else { return false };
        let fb = fm.frame_bytes().max(1);
        let frames = (ms * fm.rate as u64 / 1000) as usize;
        self.off = fm.data + (frames * fb).min(fm.data_len - fm.data_len % fb);
        self.file = Some(f);
        self.format = Some(fm);
        self.reader = Some(neo_wave::Reader::new(fm));
        self.base = ms;
        self.fed = ms;
        self.start = now_ms();
        self.playing = true;
        true
    }

    fn pause(&mut self) {
        if self.playing {
            self.base = self.at();
            self.playing = false;
        }
    }

    fn go_on(&mut self, shell: &Shell, t: &Track) {
        // The card may still hold what was sent ahead: start again from
        // the clock's place, so nothing is heard twice or lost.
        let at = self.base;
        if self.format.is_some() {
            self.open(shell, t, at);
        }
    }

    /// Sends the next quarter seconds while the card is less than 0.6 s
    /// ahead of the clock. Returns false at the end of the file.
    fn feed(&mut self) -> bool {
        let (Some(f), Some(fm)) = (self.file, self.format) else { return false };
        let end = fm.data + fm.data_len;
        // Safe: one command at a time; the buffers are the window's.
        let (raw, pcm, bytes) = unsafe {
            (
                &mut *core::ptr::addr_of_mut!(RAW),
                &mut *core::ptr::addr_of_mut!(PCM),
                &mut *core::ptr::addr_of_mut!(BYTES),
            )
        };
        while self.playing && self.fed < self.at() + 600 {
            if self.off >= end {
                return self.fed > self.at();
            }
            let fb = fm.frame_bytes().max(1);
            let want = (end - self.off).min(raw.len() - raw.len() % fb);
            let got = neo_rt::read(f, &mut raw[..want], self.off as u64).unwrap_or(0);
            if got == 0 {
                self.off = end;
                continue;
            }
            let Some(r) = self.reader.as_mut() else { return false };
            let (used, n) = r.push(&raw[..got], &mut pcm[..]);
            self.off += used.max(fb);
            for (k, v) in pcm[..n].iter().enumerate() {
                bytes[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
            }
            let asked = now_ms();
            let got = neo_rt::hardware(KEYBOARD, 40, &mut bytes[..2 * n]).unwrap_or(0);
            self.heard = bytes[..got.min(6)].starts_with(b"Played");
            let peak = pcm[..n].iter().map(|v| v.unsigned_abs() as u32).max().unwrap_or(0);
            self.level = peak * 100 / 32768;
            self.fed += neo_wave::ms(n);
            // The sound chip (HDA) plays a clip to its end before it
            // answers, so the card is never ahead of the clock: one piece
            // per round, then the window reads its keys and draws again
            // (the fix for a Gramophone that stood at 0:00 with a card).
            self.waits = now_ms().saturating_sub(asked) >= neo_wave::ms(n) / 2;
            if self.waits {
                break;
            }
        }
        true
    }
}

/// A quarter second: 6 000 samples at 24 kHz; the raw bytes for up to
/// 48 kHz stereo 32-bit.
static mut PCM: [i16; 6000] = [0; 6000];
static mut BYTES: [u8; 12000] = [0; 12000];
static mut RAW: [u8; 8192] = [0; 8192];

// --------------------------------------------------------------- drawing

fn isqrt(v: i32) -> i32 {
    let mut r = 0;
    while (r + 1) * (r + 1) <= v {
        r += 1;
    }
    r
}

fn disc(c: &Canvas, cx: i32, cy: i32, r: i32, colour: u32) {
    for dy in -r..=r {
        let w = isqrt(r * r - dy * dy);
        c.rect(cx - w, cy + dy, 2 * w + 1, 1, colour);
    }
}

/// Sixteen directions around the clock, in hundredths.
const DIRS: [(i32, i32); 16] = [
    (0, -100),
    (38, -92),
    (71, -71),
    (92, -38),
    (100, 0),
    (92, 38),
    (71, 71),
    (38, 92),
    (0, 100),
    (-38, 92),
    (-71, 71),
    (-92, 38),
    (-100, 0),
    (-92, -38),
    (-71, -71),
    (-38, -92),
];

fn clock(ms: u64, out: &mut Txt) {
    let s = ms / 1000;
    let _ = core::fmt::Write::write_fmt(out, format_args!("{}:{:02}", s / 60, s % 60));
}

struct View<'a> {
    tracks: &'a [Track],
    chosen: usize,
    playing_index: Option<usize>,
    at: u64,
    playing: bool,
    heard: bool,
    level: u32,
    turn: usize,
    folder: &'a str,
    note: &'a str,
    help: bool,
}

const LIST_X: i32 = 300;
/// The progress bar's width: room is left for the flip cards (step 996).
const BAR_W: i32 = W - 32 - 112;
const VU_X: i32 = 588;
const VU_Y: i32 = 366;

/// Sine of `deg` degrees times 1000, a table every 6 degrees.
fn sin1000(deg: i32) -> i32 {
    const T: [i32; 16] = [0, 105, 208, 309, 407, 500, 588, 669, 743, 809, 866, 914, 951, 978, 995, 1000];
    let d = deg.rem_euclid(360);
    let q = |a: i32| T[(a / 6) as usize];
    match d {
        0..=90 => q(d),
        91..=180 => q(180 - d),
        181..=270 => -q(d - 180),
        _ => -q(360 - d),
    }
}

/// The time as two flip cards, minutes and seconds, with the hinge line
/// across (step 996, the analogue gadgets of Neo Kit).
fn flip_cards(c: &Canvas, s: &Skin, ms: u64) {
    let sec = ms / 1000;
    let (x, y) = (W - 16 - 100, BAR_Y - 8);
    for (k, v) in [(sec / 60).min(99), sec % 60].iter().enumerate() {
        let cx = x + k as i32 * 52;
        c.rect(cx, y, 48, 30, s.ink);
        let mut d = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut d, format_args!("{:02}", v));
        c.text(cx + 8, y + 7, d.as_str(), 2, s.panel);
        c.rect(cx, y + 15, 48, 1, s.muted);
    }
}

/// A half dial with a needle (step 996): `value` of 100, the last fifth in
/// the accent colour, as on a 1980s hi-fi deck.
fn vu(c: &Canvas, s: &Skin, (cx, cy): (i32, i32), r: i32, value: u32) {
    c.rect(cx - r - 4, cy - r - 4, 2 * r + 8, r + 10, s.panel);
    c.frame(cx - r - 4, cy - r - 4, 2 * r + 8, r + 10, s.muted);
    for i in 0..=10 {
        let deg = 180 - i * 18;
        let (ox, oy) = (sin1000(deg + 90), sin1000(deg));
        let len = if i % 5 == 0 { 6 } else { 3 };
        let ink = if i >= 8 { s.accent } else { s.ink };
        c.line(cx + r * ox / 1000, cy - r * oy / 1000, cx + (r - len) * ox / 1000, cy - (r - len) * oy / 1000, 1, ink);
    }
    let deg = 180 - (value.min(100) as i32 * 180 / 100);
    let (ox, oy) = (sin1000(deg + 90), sin1000(deg));
    c.line(cx, cy, cx + (r - 4) * ox / 1000, cy - (r - 4) * oy / 1000, 2, if value >= 80 { s.accent } else { s.ink });
    c.text(cx - 8, cy - r + 9, "VU", 1, s.muted);
}
const BAR_Y: i32 = 300;
const BTN_Y: i32 = 330;
const BTN_H: i32 = 26;

/// The buttons: (x, width, label, key).
fn buttons(playing: bool) -> [(i32, i32, Pair, u8); 5] {
    [
        (16, 90, ("|< P pret.", "|< P prev"), b'p'),
        (112, 120, if playing { ("|| Razmak", "|| Space") } else { (">  Razmak", ">  Space") }, b' '),
        (238, 90, ("N sled. >|", "N next >|"), b'n'),
        (334, 80, ("[] S stop", "[] S stop"), b's'),
        (420, 120, ("Enter pusti", "Enter play"), b'\r'),
    ]
}

/// Step 1412: Gramophone's right-click menu, for the place clicked: on
/// a track of the list it plays that track; the keys each entry types.
fn menu(playing: bool, tracks: bool) -> ([Entry<'static>; 9], [&'static [u8]; 9]) {
    let t = |sr: &'static str, en: &'static str| -> &'static str {
        if crate::dos_lang() >= 2 {
            sr
        } else {
            en
        }
    };
    (
        [
            Entry::new(t("Pusti izabranu", "Play the chosen one"), "Enter").when(tracks),
            Entry::new(if playing { t("Pauza", "Pause") } else { t("Nastavi", "Go on") }, "Space").when(tracks),
            Entry::new(t("Sledeća", "Next"), "N").when(tracks),
            Entry::new(t("Prethodna", "Previous"), "P").when(tracks),
            Entry::new(t("Stop", "Stop"), "S").then_line(),
            Entry::new(t("5 sekundi napred", "5 seconds forward"), t("Desno", "Right")).when(playing),
            Entry::new(t("Tasteri", "The keys"), "F1"),
            Entry::new(t("Priručnik", "The manual"), "F2").then_line(),
            // Step 762: Prefs › Sound.
            Entry::new(t("Podešavanja ovog programa", "Settings of this program"), "Win+,"),
        ],
        [b"\r", b" ", b"n", b"p", b"s", b"\x1b[C", b"\x1bOP", b"\x1bOQ", b"\0\x01"],
    )
}

fn button_at(playing: bool, x: i32, y: i32) -> Option<u8> {
    if !(BTN_Y..BTN_Y + BTN_H).contains(&y) {
        return None;
    }
    buttons(playing).iter().find(|b| (b.0..b.0 + b.1).contains(&x)).map(|b| b.3)
}

type Pair = (&'static str, &'static str);

fn draw(c: &Canvas, v: &View, s: &Skin) {
    c.rect(0, 0, W, H, s.back);
    // The title strip.
    let mut top = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut top,
        format_args!("{} · {}", tr("Gramofon · Disk", "Gramophone · Disc").as_str(), v.folder),
    );
    c.text(10, 6, top.as_str(), 1, s.accent);
    // The disc: grooves, the label, the hole, a mark that turns.
    let (cx, cy, r) = (150, 160, 118);
    disc(c, cx + 4, cy + 4, r, 0x000000);
    disc(c, cx, cy, r, s.disc);
    for k in 1..6 {
        let rr = r - k * 12;
        disc(c, cx, cy, rr, if k % 2 == 0 { s.disc } else { s.disc ^ 0x101010 });
    }
    disc(c, cx, cy, 40, s.label);
    disc(c, cx, cy, 6, s.back);
    if v.playing || v.playing_index.is_some() {
        let (dx, dy) = DIRS[v.turn % 16];
        c.line(cx + dx * 14 / 100, cy + dy * 14 / 100, cx + dx * 38 / 100, cy + dy * 38 / 100, 2, s.ink);
    }
    let mut num = Txt::new();
    match v.playing_index {
        Some(i) => {
            let _ = core::fmt::Write::write_fmt(&mut num, format_args!("{:02}", i + 1));
        }
        None => num.push("--"),
    }
    c.text(cx - 8, cy + 14, num.as_str(), 1, s.back);
    // The tracks.
    c.rect(LIST_X - 8, 26, W - LIST_X, 262, s.panel);
    c.text(LIST_X, 32, tr("Pesme", "Tracks").as_str(), 1, s.accent);
    if v.tracks.is_empty() {
        c.text(LIST_X, 56, tr("Nema WAV fajlova u", "No WAV files in").as_str(), 1, s.muted);
        c.text(LIST_X, 72, v.folder, 1, s.muted);
        c.text(LIST_X, 96, tr("Stavi muziku u DH0:Music/", "Put music in DH0:Music/").as_str(), 1, s.muted);
    }
    let rows = 14usize;
    let first = v.chosen.saturating_sub(rows - 1);
    for (k, t) in v.tracks.iter().enumerate().skip(first).take(rows) {
        let y = 52 + (k - first) as i32 * LH;
        if k == v.chosen {
            c.rect(LIST_X - 4, y - 1, W - LIST_X - 8, LH, s.accent);
        }
        let ink = if k == v.chosen { s.panel } else { s.ink };
        let mut line = Txt::new();
        let mark = if Some(k) == v.playing_index { ">" } else { " " };
        let name = t.name();
        let short = &name[..name.char_indices().nth(24).map_or(name.len(), |x| x.0)];
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{}{:2} {}", mark, k + 1, short));
        c.text(LIST_X, y, line.as_str(), 1, ink);
        let mut len = Txt::new();
        clock(t.ms, &mut len);
        c.text(W - 16 - len.as_str().len() as i32 * 8, y, len.as_str(), 1, ink);
    }
    // The progress bar and the time.
    let total = v.playing_index.and_then(|i| v.tracks.get(i)).map_or(0, |t| t.ms);
    c.rect(16, BAR_Y, BAR_W, 10, s.panel);
    c.frame(16, BAR_Y, BAR_W, 10, s.muted);
    if let Some(w) = (v.at.min(total) * (BAR_W as u64 - 2)).checked_div(total) {
        let w = w as i32;
        c.rect(17, BAR_Y + 1, w, 8, s.accent);
    }
    let mut t = Txt::new();
    clock(v.at, &mut t);
    t.push(" / ");
    clock(total, &mut t);
    c.text(16, BAR_Y + 14, t.as_str(), 1, s.ink);
    if !v.heard && v.playing {
        c.text(
            200,
            BAR_Y + 14,
            tr("bez zvučne karte: vreme ide, zvuka nema", "no sound card: the time runs, no sound").as_str(),
            1,
            s.muted,
        );
    }
    // Step 996: the time on flip cards and a VU meter with a needle.
    flip_cards(c, s, v.at);
    vu(c, s, (VU_X, VU_Y), 30, if v.playing { v.level } else { 0 });
    // The buttons.
    for (x, w, label, _) in buttons(v.playing).iter() {
        c.rect(*x, BTN_Y, *w, BTN_H, s.panel);
        c.frame(*x, BTN_Y, *w, BTN_H, s.muted);
        c.text(x + 8, BTN_Y + 5, tr(label.0, label.1).as_str(), 1, s.ink);
    }
    c.text(16, H - 20, v.note, 1, s.muted);
    if v.help {
        draw_help(c, s);
    }
}

fn draw_help(c: &Canvas, s: &Skin) {
    let lines: [Pair; 10] = [
        ("Gramofon: pomoć (F1)", "Gramophone: help (F1)"),
        ("Gore, dole biraju pesmu; Enter je pušta.", "Up, down choose a track; Enter plays it."),
        ("Razmak: pauza i dalje.", "Space: pause and go on."),
        ("N sledeća, P prethodna, S stop.", "N the next, P the previous, S stop."),
        ("Levo, desno: 5 sekundi nazad i napred.", "Left, right: 5 seconds back and forward."),
        (
            "Dugmad dole rade isto; klik bira pesmu, desni klik: meni.",
            "The buttons below do the same; a click chooses, a right click: the menu.",
        ),
        ("Esc pamti mesto i zatvara; sledeći put ide odatle.", "Esc keeps the place and closes; next time it goes on."),
        ("Ispod: GRAMOPHONE <fascikla>, GRAMOPHONE SKIN.", "Underneath: GRAMOPHONE <folder>, GRAMOPHONE SKIN."),
        ("Priručnik: F2 ili PRIRUCNIK GRAMOFON.", "The manual: F2 or MANUAL GRAMOPHONE."),
        ("Bilo koji taster zatvara ovo.", "Any key closes this."),
    ];
    let (x, y, w, h) = (60, 50, W - 120, 24 + lines.len() as i32 * LH);
    c.rect(x + 4, y + 4, w, h, 0x000000);
    c.rect(x, y, w, h, s.panel);
    c.frame(x, y, w, h, s.accent);
    for (k, (sr, en)) in lines.iter().enumerate() {
        c.text(x + 12, y + 12 + k as i32 * LH, tr(sr, en).as_str(), 1, if k == 0 { s.accent } else { s.ink });
    }
}

// --------------------------------------------------------------- the window

/// `GRAMOPHONE [<folder>]` and `GRAMOPHONE HELP`; `GRAMOPHONE SKIN` stays
/// with the looks.
pub fn gramophone(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    let first = arg.split_whitespace().next().unwrap_or("");
    if first.eq_ignore_ascii_case("skin") || first.eq_ignore_ascii_case("koza") {
        crate::looks::gramophone(arg);
        return;
    }
    if first.eq_ignore_ascii_case("help") || first == "?" {
        println!(
            "{}",
            tr(
                "GRAMOFON [<fascikla>]: Gramofon u prozoru, režim Disk (DH0:Music/ kad nema fascikle). GRAMOFON SKIN <ime>. F1 i F2 u prozoru.",
                "GRAMOPHONE [<folder>]: Gramophone in a window, Disc mode (DH0:Music/ when no folder is given). GRAMOPHONE SKIN <name>. F1 and F2 in the window."
            )
        );
        return;
    }
    // The folder: the one given, else the kept place's, else DH0:Music/.
    let kept = crate::var_text("gramplace").unwrap_or("");
    let mut kept_parts = kept.split('|');
    let (kf, ki, kms) = (kept_parts.next().unwrap_or(""), kept_parts.next(), kept_parts.next());
    let mut folder = Txt::new();
    let given = if arg.is_empty() {
        if kf.is_empty() {
            "DH0:Music/"
        } else {
            kf
        }
    } else {
        arg
    };
    folder.push(given);
    if !folder.as_str().ends_with('/') && !folder.as_str().ends_with(':') {
        folder.push("/");
    }
    let tracks_all = unsafe { &mut *core::ptr::addr_of_mut!(TRACKS) };
    let n = fill(shell, folder.as_str(), tracks_all);
    let tracks = &tracks_all[..n];
    crate::drawer::close_window();
    let Ok(win) = Window::open("Gramofon", W, H) else {
        println!("{}", tr("GRAMOFON treba radni sto.", "GRAMOPHONE needs the desk."));
        return;
    };
    println!("{} {} ({} {}).", tr("Gramofon:", "Gramophone:"), folder.as_str(), n, tr("pesama", "tracks").as_str());
    let s = skin();
    let same = kf.eq_ignore_ascii_case(folder.as_str());
    let mut chosen =
        if same { ki.and_then(|k| k.parse::<usize>().ok()).unwrap_or(0).min(n.saturating_sub(1)) } else { 0 };
    let mut resume_ms = if same { kms.and_then(|m| m.parse::<u64>().ok()).unwrap_or(0) } else { 0 };
    let mut player = Player::new();
    let mut playing_index: Option<usize> = None;
    let mut note = Txt::new();
    if resume_ms > 0 {
        let mut t = Txt::new();
        clock(resume_ms, &mut t);
        let _ = core::fmt::Write::write_fmt(
            &mut note,
            format_args!(
                "{} {} {}",
                tr("Enter nastavlja pesmu", "Enter goes on with track").as_str(),
                chosen + 1,
                tr("od", "at").as_str()
            ),
        );
        note.push(" ");
        note.push(t.as_str());
    } else {
        note.push(tr("F1: tasteri. F2: priručnik.", "F1: the keys. F2: the manual.").as_str());
    }
    let mut help = false;
    let mut manual: Option<usize> = None;
    let mut esc = 0u8;
    let mut turn = 0usize;
    let mut last_turn = now_ms();
    let show =
        |chosen, playing_index, player: &Player, turn, note: &str, help, manual: Option<usize>| -> Option<usize> {
            let v = View {
                tracks,
                chosen,
                playing_index,
                at: player.at(),
                playing: player.playing,
                heard: player.heard,
                level: player.level,
                turn,
                folder: folder.as_str(),
                note,
                help,
            };
            draw(&win.canvas, &v, s);
            let m = manual.map(|top| {
                crate::manview::draw(&win.canvas, W, H, &CHAPTER, top, (s.back, s.panel, s.accent, s.ink, s.muted))
            });
            let _ = win.drawn();
            m
        };
    show(chosen, playing_index, &player, turn, note.as_str(), help, manual);
    let mut ctx = crate::ctxrun::Ctx::new();
    let colors = Colors { page: s.panel, ink: s.ink, muted: s.muted, accent: s.accent, line: s.muted };
    'run: loop {
        let mut redraw = false;
        while let Some(e) = ctx.next(&win) {
            let (entries, keys) = menu(player.playing, n > 0);
            if ctx.take(&e, &entries, &keys) {
                redraw = true;
                continue;
            }
            let b = match e {
                Event::Key(b) => b,
                Event::Quit => break 'run,
                Event::Click { x, y, buttons } if buttons & 2 != 0 && !help && manual.is_none() => {
                    // Step 1412: a right click on a track chooses it, then the menu.
                    if x >= LIST_X - 8 && (52..52 + 14 * LH).contains(&y) {
                        let k = chosen.saturating_sub(13) + ((y - 52) / LH) as usize;
                        if k < n {
                            chosen = k;
                        }
                    }
                    ctx.open((x, y), &entries, (W, H));
                    redraw = true;
                    continue;
                }
                Event::Click { x, y, buttons } if !help && manual.is_none() => {
                    redraw = true;
                    if let Some(k) = button_at(player.playing, x, y) {
                        if buttons & 1 == 0 {
                            continue;
                        }
                        k
                    } else {
                        if x >= LIST_X - 8 && (52..52 + 14 * LH).contains(&y) {
                            let first = chosen.saturating_sub(13);
                            let k = first + ((y - 52) / LH) as usize;
                            if k < n {
                                chosen = k;
                            }
                        }
                        continue;
                    }
                }
                _ => continue,
            };
            redraw = true;
            // 4 and 5: the rest of a key's sequence after the help closed.
            if esc >= 4 {
                let more = esc == 4 && (b == b'[' || b == b'O');
                let last = esc == 5;
                esc = if more { 5 } else { 0 };
                if more || last {
                    continue;
                }
            }
            if help {
                // Any key closes the help, and only the help.
                help = false;
                if b == 0x1B {
                    esc = 4;
                }
                continue;
            }
            if let Some(top) = manual {
                match (esc, b) {
                    (0, 0x1B) => esc = 1,
                    (1, b'[') => esc = 2,
                    (1, b'O') => esc = 3,
                    (2, b'A') => {
                        manual = Some(top.saturating_sub(1));
                        esc = 0;
                    }
                    (2, b'B') => {
                        manual = Some(top + 1);
                        esc = 0;
                    }
                    (3, b'Q') => {
                        manual = None;
                        esc = 0;
                    }
                    (0, b' ') => manual = Some(top + crate::manview::page(H)),
                    _ => esc = 0,
                }
                continue;
            }
            match (esc, b) {
                (0, 0x1B) => {
                    esc = 1;
                    continue;
                }
                (1, b'[') => {
                    esc = 2;
                    continue;
                }
                (1, b'O') => {
                    esc = 3;
                    continue;
                }
                (3, b'P') => help = true,
                (3, b'Q') => manual = Some(0),
                (2, b'A') => chosen = chosen.saturating_sub(1),
                (2, b'B') => chosen = (chosen + 1).min(n.saturating_sub(1)),
                (2, k @ (b'C' | b'D')) => {
                    if let Some(i) = playing_index {
                        let at = player.at();
                        let to = if k == b'C' { (at + 5000).min(tracks[i].ms) } else { at.saturating_sub(5000) };
                        let was = player.playing;
                        player.open(shell, &tracks[i], to);
                        if !was {
                            player.pause();
                        }
                    }
                }
                (1, _) => break 'run,
                (_, b'\r' | b'\n') if n > 0 => {
                    let from = if resume_ms > 0 && chosen == ki.and_then(|k| k.parse().ok()).unwrap_or(usize::MAX) {
                        resume_ms
                    } else {
                        0
                    };
                    resume_ms = 0;
                    note = Txt::new();
                    if player.open(shell, &tracks[chosen], from) {
                        playing_index = Some(chosen);
                        note.push(tr("Svira:", "Playing:").as_str());
                        note.push(" ");
                        note.push(tracks[chosen].name());
                    } else {
                        note.push(tr("Ovaj WAV ne mogu da pročitam.", "This WAV cannot be read.").as_str());
                    }
                }
                (_, b' ') => match playing_index {
                    Some(_) if player.playing => player.pause(),
                    Some(i) => player.go_on(shell, &tracks[i]),
                    None if n > 0 && player.open(shell, &tracks[chosen], 0) => playing_index = Some(chosen),
                    None => {}
                },
                (_, b'n' | b'N') if n > 0 => {
                    let i = playing_index.map_or(chosen, |i| (i + 1) % n);
                    chosen = i;
                    if player.open(shell, &tracks[i], 0) {
                        playing_index = Some(i);
                    }
                }
                (_, b'p' | b'P') if n > 0 => {
                    let i = playing_index.map_or(chosen, |i| (i + n - 1) % n);
                    chosen = i;
                    if player.open(shell, &tracks[i], 0) {
                        playing_index = Some(i);
                    }
                }
                (_, b's' | b'S') => {
                    player.stop();
                    player.base = 0;
                    playing_index = None;
                }
                _ => {}
            }
            esc = 0;
        }
        if esc >= 4 {
            esc = 0;
        }
        if esc == 1 {
            if manual.is_some() {
                manual = None;
                esc = 0;
                redraw = true;
            } else {
                break;
            }
        }
        if player.playing {
            if !player.feed() || player.at() >= playing_index.map_or(0, |i| tracks[i].ms) {
                // The end of the track: the next one, or stop after the last.
                match playing_index {
                    Some(i) if i + 1 < n => {
                        chosen = i + 1;
                        if player.open(shell, &tracks[i + 1], 0) {
                            playing_index = Some(i + 1);
                        }
                    }
                    _ => {
                        player.stop();
                        player.base = 0;
                        playing_index = None;
                        note = Txt::new();
                        note.push(tr("Kraj diska.", "The end of the disc.").as_str());
                        // Drawn at once, not only at the next key (round 72).
                        redraw = true;
                    }
                }
            }
            if now_ms() - last_turn >= 120 {
                turn += 1;
                last_turn = now_ms();
                redraw = true;
            }
        }
        if ctx.settle() {
            redraw = true;
        }
        if redraw {
            if let Some(m) = show(chosen, playing_index, &player, turn, note.as_str(), help, manual) {
                manual = Some(m);
            }
            if ctx.at.is_some() {
                ctx.draw(&win, &menu(player.playing, n > 0).0, &colors);
                let _ = win.drawn();
            }
        }
        neo_rt::sleep(if player.playing && !player.waits {
            5
        } else if player.playing {
            0
        } else {
            2
        });
    }
    // Keep the place: folder, track, second.
    let at = player.at();
    let idx = playing_index.unwrap_or(chosen);
    player.stop();
    let _ = win.close();
    let mut line = Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save gramplace {}|{}|{}", folder.as_str(), idx, at));
    crate::setenv(line.as_str());
    println!(
        "{} {} {}",
        tr("Gramofon je zatvoren; mesto je pesma", "Gramophone is closed; the place is track"),
        idx + 1,
        tr("(čuva se).", "(kept).").as_str()
    );
}

// --------------------------------------------------------------- manual, lesson

const MANUAL: [Pair; 9] = [
    ("Gramofon pušta muziku; režim Disk je CD plejer na stolu: disk koji se vrti, spisak pesama, dugmad.", "Gramophone plays music; Disc mode is the CD player on the desk: a spinning disc, the list of tracks, buttons."),
    ("Otvaranje: Neo meni › Programi › Gramofon, ili GRAMOFON [<fascikla>]. Bez fascikle uzima DH0:Music/ ili fasciklu gde si stao.", "Opening: Neo menu › Programs › Gramophone, or GRAMOPHONE [<folder>]. Without a folder it takes DH0:Music/ or the folder where you stopped."),
    ("Pesme su WAV fajlovi fascikle, po imenu; levo je disk sa brojem pesme, desno spisak sa dužinama.", "The tracks are the folder's WAV files, by name; on the left the disc with the track's number, on the right the list with lengths."),
    ("Gore i dole biraju, Enter pušta; Razmak pauzira i nastavlja; N i P sledeća i prethodna; S stop.", "Up and down choose, Enter plays; Space pauses and goes on; N and P the next and previous; S stops."),
    ("Levo i desno: 5 sekundi nazad i napred. Posle poslednje pesme disk staje.", "Left and right: 5 seconds back and forward. After the last track the disc stops."),
    ("Miš: klik na pesmu je bira; dugmad dole rade isto što i tasteri.", "The mouse: a click on a track chooses it; the buttons below do what the keys do."),
    ("Esc pamti fasciklu, pesmu i sekund; sledeći put Enter nastavlja odatle (knjige, duži miksevi).", "Esc keeps the folder, the track and the second; next time Enter goes on from there (books, long mixes)."),
    ("Koža: GRAMOFON SKIN PLATINUM, CDTV, CD32, 3DO ili WOOD menja boje.", "The skin: GRAMOPHONE SKIN PLATINUM, CDTV, CD32, 3DO or WOOD changes the colours."),
    ("Ispod: WAV bilo koje brzine i 8 do 32 bita meša se u 24 kHz za zvučnu kartu (neo-wave.library); FLAC, MP3, Ogg i CD dolaze sa Linux kutijom.", "Underneath: WAV of any rate and 8 to 32 bits is mixed to 24 kHz for the sound card (neo-wave.library); FLAC, MP3, Ogg and the CD come with the Linux box."),
];

pub(crate) const LESSON: [Pair; 4] = [
    ("1/4: Otkucaj SAMPLES MAKE: u SAMPLES: nastaju zvuci; kopiraj dva u DH0:Music/ (COPY SAMPLES:kick.wav DH0:Music/).", "1/4: Type SAMPLES MAKE: sounds appear in SAMPLES:; copy two to DH0:Music/ (COPY SAMPLES:kick.wav DH0:Music/)."),
    ("2/4: Otvori Gramofon (GRAMOFON). Strelicom izaberi pesmu i pritisni Enter: disk se vrti.", "2/4: Open Gramophone (GRAMOPHONE). Choose a track with the arrow and press Enter: the disc turns."),
    ("3/4: Razmak pauzira; opet Razmak nastavlja. N ide na sledeću.", "3/4: Space pauses; Space again goes on. N goes to the next."),
    ("4/4: Esc zatvara i pamti mesto. Otvori opet: Enter nastavlja tamo gde si stao.", "4/4: Esc closes and keeps the place. Open it again: Enter goes on where you stopped."),
];

pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("Gramofon · priručnik (F2)", "Gramophone · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &MANUAL),
        (("Lekcija: prvi disk", "Lesson: a first disc"), &LESSON),
    ],
};

pub fn manual() {
    println!("{}", tr("Gramofon · priručnik", "Gramophone · manual"));
    for (k, p) in MANUAL.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(p.0, p.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Lekcija: UCI GRAMOFON. Pomoć: F1 u prozoru, HELP GRAMOPHONE.",
            "A lesson: LEARN GRAMOPHONE. Help: F1 in the window, HELP GRAMOPHONE."
        )
    );
}

pub fn learn() {
    println!("{}", tr("Lekcija: prvi disk.", "Lesson: a first disc."));
    for p in LESSON.iter() {
        println!("  {}", tr(p.0, p.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Ispod haube: mesto je u ENVARC:gramplace (fascikla|pesma|ms); TYPE ENVARC:gramplace ga pokazuje.",
            "Under the hood: the place is in ENVARC:gramplace (folder|track|ms); TYPE ENVARC:gramplace shows it."
        )
    );
}
