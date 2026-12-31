//! NeoFilm's own window (steps 1092 and 1093, first part of the Neo GUI;
//! the NeoFilm part of 728): a small cutting room on the desk.
//!
//! - `FILM [<name>]` (SR `FILM`), also Programs › NeoFilm: the window, in
//!   the dark *Editing Room* look. On the left the bin: the videos of
//!   `DH0:Videos/`, the music of `DH0:Music/` (WAV) and the titles of
//!   `DH0:Videos/titles/` (made by `VIDEO TITLE`). In the middle the
//!   viewer: the clip under the playhead, its time, and a title on it
//!   when one is there. Below the timeline: the video track, the title
//!   track and the music track.
//! - Enter puts the chosen clip of the bin on its track (a title at the
//!   playhead, four seconds). Tab goes between the bin and the timeline.
//!   On the timeline the arrows move the playhead by a second (Shift: ten)
//!   and choose the track; S cuts the clip under the playhead in two, Del
//!   takes it out and closes the gap; Space plays the playhead.
//! - Ctrl+U undoes, Ctrl+R redoes (no keys on Z or Y). Ctrl+S keeps the
//!   project in `DH0:Videos/<name>.neofilm`; Ctrl+E also writes
//!   `<name>.mlt` for Shotcut and `melt`, with the titles joined in
//!   `<name>.ass`. F1 shows the keys. Esc keeps and closes.
//! - `FILM LOOK SIMPLE ON|OFF` (1093): the dark look or the desk's colours;
//!   `FILM LEVEL QUICK|FULL`: Quick shows one video and one music track,
//!   Full the title track too; Guided (1094) opens a guide picker (G):
//!   cut the boring part, add a title, music under speech, each step
//!   checked on the timeline. M lowers the music under the speech
//!   (-12 dB, an MLT volume filter in the export).
//! - `FILM ENGINE [AUTO|CPU|GPU]` (1097): decoding, processing, display
//!   and encoding by the graphics card (Intel oneVPL, AMD VA-API, NVIDIA
//!   NVENC) or the processor; Ctrl+E also writes `<name>.render.sh`, a
//!   `melt` line with the right AV1 encoder.
//!
//! The picture itself comes with the video engine (1097): until then the
//! viewer shows the clip's card. End user: put clips in a row, cut, add a
//! title and music, export. Power user: the project is a text file of
//! lines `V|A <file> <in ms> <out ms>` and `T <file> <at ms> <length ms>`,
//! and the export is plain MLT XML.
//!
//! Inspired by: Premiere Elements' Quick view (Adobe, 2004), Shotcut
//! (Meltytech, 2011), the MLT framework (2004), Scala MM (Amiga, 1990s).

use crate::{tr, Shell};
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::{Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const LH: i32 = 16;

/// The bin holds this many clips; the timeline as many pieces.
const BIN: usize = 40;
const PIECES: usize = 48;
const NAME: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Track {
    Video,
    Title,
    Music,
}

impl Track {
    fn of(b: u8) -> Option<Track> {
        match b {
            b'V' => Some(Track::Video),
            b'T' => Some(Track::Title),
            b'A' => Some(Track::Music),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct Clip {
    track: Track,
    path: [u8; NAME],
    n: usize,
    /// The whole clip, ms (a title: four seconds).
    ms: u32,
    /// A title's first line, shown on the viewer.
    label: [u8; 48],
    ln: usize,
}

impl Clip {
    const NONE: Clip = Clip { track: Track::Video, path: [0; NAME], n: 0, ms: 0, label: [0; 48], ln: 0 };
    fn path(&self) -> &str {
        core::str::from_utf8(&self.path[..self.n]).unwrap_or("?")
    }
    fn name(&self) -> &str {
        let p = self.path();
        p.rsplit([':', '/']).next().unwrap_or(p)
    }
}

/// A piece on the timeline: `clip` from the bin, its part `inn..out` (ms
/// of the clip); a title also has its place `at` on the timeline.
#[derive(Clone, Copy)]
struct Piece {
    track: Track,
    clip: u8,
    inn: u32,
    out: u32,
    at: u32,
}

impl Piece {
    const NONE: Piece = Piece { track: Track::Video, clip: 0, inn: 0, out: 0, at: 0 };
    fn len(&self) -> u32 {
        self.out.saturating_sub(self.inn)
    }
}

#[derive(Clone, Copy)]
struct Cut {
    p: [Piece; PIECES],
    n: usize,
}

impl Cut {
    const fn new() -> Cut {
        Cut { p: [Piece::NONE; PIECES], n: 0 }
    }

    /// Where piece `k` starts on the timeline: video and music pieces
    /// follow one another; a title has its own place.
    fn start(&self, k: usize) -> u32 {
        let t = self.p[k].track;
        if t == Track::Title {
            return self.p[k].at;
        }
        self.p[..k].iter().filter(|q| q.track == t).map(|q| q.len()).sum()
    }

    fn track_len(&self, t: Track) -> u32 {
        (0..self.n).filter(|&k| self.p[k].track == t).map(|k| self.start(k) + self.p[k].len()).max().unwrap_or(0)
    }

    fn length(&self) -> u32 {
        self.track_len(Track::Video).max(self.track_len(Track::Music)).max(self.track_len(Track::Title))
    }

    /// The piece of track `t` under the time `ms`.
    fn under(&self, t: Track, ms: u32) -> Option<usize> {
        (0..self.n).find(|&k| self.p[k].track == t && ms >= self.start(k) && ms < self.start(k) + self.p[k].len())
    }

    fn push(&mut self, piece: Piece) -> bool {
        if self.n == PIECES {
            return false;
        }
        self.p[self.n] = piece;
        self.n += 1;
        true
    }

    /// Cuts the piece of track `t` under `ms` in two.
    fn split(&mut self, t: Track, ms: u32) -> bool {
        let Some(k) = self.under(t, ms) else { return false };
        let off = ms - self.start(k);
        if off < 100 || off + 100 > self.p[k].len() || self.n == PIECES {
            return false;
        }
        let mut second = self.p[k];
        second.inn += off;
        second.at += off;
        self.p[k].out = self.p[k].inn + off;
        self.p.copy_within(k + 1..self.n, k + 2);
        self.p[k + 1] = second;
        self.n += 1;
        true
    }

    /// Takes out the piece of track `t` under `ms`; the gap closes.
    fn remove(&mut self, t: Track, ms: u32) -> bool {
        let Some(k) = self.under(t, ms) else { return false };
        self.p.copy_within(k + 1..self.n, k);
        self.n -= 1;
        true
    }
}

static mut BIN_CLIPS: [Clip; BIN] = [Clip::NONE; BIN];
static mut UNDO: [Cut; 8] = [Cut::new(); 8];

/// Whole copies of the timeline: Ctrl+U goes back, Ctrl+R forward.
struct Undo {
    n: usize,
    at: usize,
}

impl Undo {
    fn ring() -> &'static mut [Cut; 8] {
        // Safe: one command at a time; only NeoFilm's window uses it.
        unsafe { &mut *core::ptr::addr_of_mut!(UNDO) }
    }
    /// Keeps `c` before a change.
    fn keep(&mut self, c: &Cut) {
        let r = Undo::ring();
        if self.at == r.len() {
            r.copy_within(1.., 0);
            self.at -= 1;
        }
        r[self.at] = *c;
        self.at += 1;
        self.n = self.at;
    }
    fn back(&mut self, c: &mut Cut) -> bool {
        if self.at == 0 {
            return false;
        }
        let r = Undo::ring();
        if self.at == self.n && self.n < r.len() {
            // The state now, so that Ctrl+R can come back to it.
            r[self.n] = *c;
        }
        self.at -= 1;
        core::mem::swap(&mut r[self.at], c);
        true
    }
    fn again(&mut self, c: &mut Cut) -> bool {
        if self.at >= self.n {
            return false;
        }
        let r = Undo::ring();
        core::mem::swap(&mut r[self.at], c);
        self.at += 1;
        true
    }
}

fn ends_ci(s: &str, e: &str) -> bool {
    s.len() >= e.len() && s[s.len() - e.len()..].eq_ignore_ascii_case(e)
}

fn is_video(name: &str) -> bool {
    [".mp4", ".mov", ".mkv", ".webm", ".avi"].iter().any(|e| ends_ci(name, e))
}

/// A WAV file's length in ms, from its `fmt ` and `data` parts.
fn wav_ms(shell: &Shell, file: &str) -> u32 {
    let mut b = [0u8; 512];
    let Some(f) = shell.open(file) else { return 0 };
    let got = neo_rt::read(f, &mut b, 0).unwrap_or(0).min(b.len());
    let _ = neo_rt::close(f);
    if got < 44 || &b[..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return 0;
    }
    let le = |k: usize| u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
    let (mut at, mut rate, mut data) = (12usize, 0u32, 0u32);
    while at + 8 <= got {
        let size = le(at + 4);
        if &b[at..at + 4] == b"fmt " && at + 20 <= got {
            rate = le(at + 16);
        } else if &b[at..at + 4] == b"data" {
            data = size;
            break;
        }
        at += 8 + size as usize + (size as usize & 1);
    }
    if rate == 0 {
        0
    } else {
        (data as u64 * 1000 / rate as u64) as u32
    }
}

/// Fills the bin from the three places; returns how many clips.
fn fill_bin(shell: &Shell, bin: &mut [Clip; BIN]) -> usize {
    let mut n = 0;
    for (place, track) in
        [("DH0:Videos/", Track::Video), ("DH0:Videos/titles/", Track::Title), ("DH0:Music/", Track::Music)]
    {
        let Some((dir, prefix)) = shell.place_dir(place) else { continue };
        let mut name = [0u8; 100];
        let mut index = 0;
        while let Ok(got) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            if n == BIN {
                break;
            }
            let full = core::str::from_utf8(&name[..got.min(name.len())]).unwrap_or("");
            let Some(rest) = full.strip_prefix(prefix) else { continue };
            if rest.is_empty() || rest.contains('/') {
                continue;
            }
            let fits = match track {
                Track::Video => is_video(rest),
                Track::Title => ends_ci(rest, ".ass"),
                Track::Music => ends_ci(rest, ".wav"),
            };
            if !fits {
                continue;
            }
            let Some(c) = clip_at(shell, place, rest, track) else { continue };
            bin[n] = c;
            n += 1;
        }
    }
    n
}

/// One clip of the bin from its place and name.
fn clip_at(shell: &Shell, place: &str, rest: &str, track: Track) -> Option<Clip> {
    if place.len() + rest.len() > NAME {
        return None;
    }
    {
        {
            let mut c = Clip { track, ..Clip::NONE };
            c.path[..place.len()].copy_from_slice(place.as_bytes());
            c.path[place.len()..place.len() + rest.len()].copy_from_slice(rest.as_bytes());
            c.n = place.len() + rest.len();
            c.ms = match track {
                Track::Video => crate::modes::video_length(shell, c.path()).map_or(0, |v| v.1 as u32),
                Track::Title => 4000,
                Track::Music => wav_ms(shell, c.path()),
            };
            if track == Track::Title {
                let mut label = [0u8; 48];
                c.ln = title_text(shell, c.path(), &mut label);
                c.label = label;
            }
            if c.ms == 0 {
                // A length we cannot read: ten seconds, cut it to fit.
                c.ms = 10_000;
            }
            Some(c)
        }
    }
}

/// The video engine for this PC (step 1097): (where, decoding,
/// encoding, the codec of the export, melt's encoder), from the graphics
/// card and `FILM ENGINE AUTO|CPU|GPU` (ENVARC:filmengine).
pub fn engine() -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    let pick = crate::var_text("filmengine").unwrap_or("AUTO").trim();
    let (id, card, _) = crate::effects_card();
    let cpu = ("CPU", "FFmpeg", "SVT-AV1", "AV1", "libsvtav1");
    if pick.eq_ignore_ascii_case("cpu") {
        return cpu;
    }
    match id >> 16 {
        0x8086 => (card, "oneVPL / VA-API", "oneVPL (QSV)", "AV1", "av1_qsv"),
        0x1002 => ("AMD Radeon", "VA-API", "AMF / VA-API", "AV1", "av1_vaapi"),
        0x10DE => ("NVIDIA", "NVDEC", "NVENC", "AV1", "av1_nvenc"),
        _ => cpu,
    }
}

/// The processor for the export (steps 658 and 659, NeoFilm's part):
/// (cores, threads the export gets, AVX2, AVX-512). One core stays for
/// the desk, so it never stutters while a film is made.
fn cpu_power() -> (u64, u64, bool, bool) {
    let mut buf = [0u8; 4096];
    let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_CPU, &mut buf).unwrap_or(0).min(buf.len());
    let t = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let cores: u64 = t.split_whitespace().next().and_then(|w| w.parse().ok()).unwrap_or(1).max(1);
    let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_PROFILE, &mut buf).unwrap_or(0).min(buf.len());
    let t = core::str::from_utf8(&buf[..n]).unwrap_or("");
    (cores, (cores - 1).max(1), t.contains("AVX2 yes"), t.contains("AVX-512F yes"))
}

/// `FILM ENGINE [AUTO|CPU|GPU]` (step 1097): the engine layer by layer.
fn film_engine(arg: &str) {
    let a = arg.trim();
    if ["auto", "cpu", "gpu"].iter().any(|w| a.eq_ignore_ascii_case(w)) {
        let mut line = Txt::new();
        line.push("save filmengine ");
        line.push(if a.eq_ignore_ascii_case("cpu") { "CPU" } else { "AUTO" });
        crate::setenv(line.as_str());
    } else if !a.is_empty() {
        println!("FILM ENGINE [AUTO | CPU | GPU]");
        return;
    }
    let (place, dec, enc, codec, _) = engine();
    let rows: [(&str, &str, &str); 4] = [
        ("Dekodiranje", "Decoding", dec),
        ("Obrada (10 bita)", "Processing (10-bit)", if place == "CPU" { "CPU" } else { "GPU" }),
        ("Prikaz", "Display", "OpenGL (Vulkan posle 1256) / OpenGL (Vulkan after 1256)"),
        ("Kodiranje", "Encoding", enc),
    ];
    println!("{} {}", tr("NeoFilm video motor:", "NeoFilm video engine:"), place);
    for (sr, en, v) in rows.iter() {
        let v = if v.contains(" / ") {
            let (a, b) = v.split_once(" / ").unwrap_or((v, v));
            if crate::dos_lang() >= 2 {
                a
            } else {
                b
            }
        } else {
            v
        };
        println!("  {:<22} {}", tr(sr, en).as_str(), v);
    }
    let (cores, threads, avx2, avx512) = cpu_power();
    let yes = |b: bool| if b { tr("da", "yes") } else { tr("ne", "no") };
    println!(
        "{} {} {}, {} {} {}; AVX2 {}, AVX-512 {}",
        tr("Procesor:", "Processor:"),
        cores,
        tr("jezgara", "cores").as_str(),
        tr("izvoz dobija", "the export gets").as_str(),
        threads,
        tr("(jedno ostaje stolu)", "(one stays for the desk)").as_str(),
        yes(avx2).as_str(),
        yes(avx512).as_str()
    );
    println!("{} {} {}, {}", tr("Izvoz:", "Export:"), tr("na", "on").as_str(), place, codec);
    println!(
        "{}",
        tr(
            "Sliku i izvoz radi Linux kutija (Shotcut, melt); FILM ENGINE CPU bira procesor, AUTO karticu kad je ima.",
            "The Linux box makes the picture and the export (Shotcut, melt); FILM ENGINE CPU picks the processor, AUTO the card when there is one."
        )
    );
}

/// `FILM LOOK SIMPLE` and `FILM LEVEL` from ENVARC.
fn simple_look() -> bool {
    !crate::var_text("filmlook").is_some_and(|t| t.trim().eq_ignore_ascii_case("plain"))
}

fn quick_level() -> bool {
    crate::var_text("filmlevel").is_none_or(|t| t.trim().eq_ignore_ascii_case("quick"))
}

/// `FILM LEVEL GUIDED` (step 1094): the full tracks and a guide strip.
fn guided_level() -> bool {
    crate::var_text("filmlevel").is_some_and(|t| t.trim().eq_ignore_ascii_case("guided"))
}

struct Look {
    back: u32,
    panel: u32,
    ink: u32,
    muted: u32,
    accent: u32,
    video: u32,
    title: u32,
    music: u32,
}

const DARK: Look = Look {
    back: 0x1C1E22,
    panel: 0x2A2D33,
    ink: 0xE8E6E0,
    muted: 0x8C9098,
    accent: 0xE0A040,
    video: 0x3C6EB4,
    title: 0xB05AA0,
    music: 0x3C9C64,
};

const PLAIN: Look = Look {
    back: 0xF2F0EA,
    panel: 0xE4E2DC,
    ink: 0x1E1E1E,
    muted: 0x7A7A7A,
    accent: 0x2F6FD0,
    video: 0x6E9AD8,
    title: 0xC890C0,
    music: 0x78C090,
};

fn clock(ms: u32, out: &mut Txt) {
    let s = ms / 1000;
    let _ = core::fmt::Write::write_fmt(out, format_args!("{}:{:02}.{}", s / 60, s % 60, ms % 1000 / 100));
}

/// Everything the window shows.
struct View<'a> {
    bin: &'a [Clip],
    chosen: usize,
    in_bin: bool,
    cut: &'a Cut,
    head: u32,
    track: Track,
    quick: bool,
    name: &'a str,
    note: &'a str,
    help: bool,
    /// The guide's line (step 1094), when a guide runs.
    guide: &'a str,
    /// The guide picker is open.
    picking: bool,
    /// The music is lowered under the video (ducking).
    duck: bool,
    /// The engine's place for the title strip (step 1097).
    engine: &'a str,
    /// The title maker (step 1096): the kind, the text, Cyrillic.
    maker: Option<(Option<usize>, &'a str, bool)>,
}

const BIN_W: i32 = 196;
const VIEW_Y: i32 = 22;
const VIEW_H: i32 = 210;
const TL_Y: i32 = 258;

/// The tracks shown. The Quick level shows V and A, and T as well once a
/// title is on the timeline (round 72: a title added from the bin was on
/// the cut but on no track).
fn tracks(quick: bool, cut: &Cut) -> &'static [Track] {
    if quick && cut.track_len(Track::Title) == 0 {
        &[Track::Video, Track::Music]
    } else {
        &[Track::Video, Track::Title, Track::Music]
    }
}

fn draw(c: &Canvas, v: &View, look: &Look) {
    c.rect(0, 0, W, H, look.back);
    // The title strip.
    let mut top = Txt::new();
    let level = if v.quick {
        tr("Brzo", "Quick")
    } else if guided_level() {
        tr("Vođeno", "Guided")
    } else {
        tr("Puno", "Full")
    };
    let _ = core::fmt::Write::write_fmt(&mut top, format_args!("NeoFilm · {} · {}", v.name, level.as_str()));
    c.text(8, 3, top.as_str(), 1, look.accent);
    let mut eng = Txt::new();
    eng.push(tr("motor: ", "engine: ").as_str());
    eng.push(v.engine);
    c.text(W - 8 - eng.as_str().chars().count() as i32 * 8, 3, eng.as_str(), 1, look.muted);
    // The bin.
    c.rect(4, VIEW_Y, BIN_W, VIEW_H, look.panel);
    c.text(10, VIEW_Y + 4, tr("Klipovi", "Clips").as_str(), 1, if v.in_bin { look.accent } else { look.muted });
    let rows = ((VIEW_H - 26) / LH) as usize;
    let first = v.chosen.saturating_sub(rows - 1);
    if v.bin.is_empty() {
        c.text(10, VIEW_Y + 26, tr("Prazno: DH0:Videos/,", "Empty: DH0:Videos/,").as_str(), 1, look.muted);
        c.text(10, VIEW_Y + 42, "DH0:Music/ (WAV),", 1, look.muted);
        c.text(10, VIEW_Y + 58, "DH0:Videos/titles/", 1, look.muted);
    }
    for (k, clip) in v.bin.iter().enumerate().skip(first).take(rows) {
        let y = VIEW_Y + 24 + (k - first) as i32 * LH;
        if k == v.chosen {
            c.rect(6, y - 1, BIN_W - 4, LH, if v.in_bin { look.accent } else { look.muted });
        }
        let ink = if k == v.chosen { look.back } else { look.ink };
        let colour = match clip.track {
            Track::Video => look.video,
            Track::Title => look.title,
            Track::Music => look.music,
        };
        c.rect(10, y + 3, 8, 8, colour);
        let name: &str = clip.name();
        let short = &name[..name.char_indices().nth(13).map_or(name.len(), |x| x.0)];
        c.text(22, y, short, 1, ink);
        let mut t = Txt::new();
        clock(clip.ms, &mut t);
        c.text(BIN_W - 8 - t.as_str().len() as i32 * 8, y, t.as_str(), 1, ink);
    }
    // The viewer: a 16:9 frame with the clip's card and a title on it.
    let (fx, fy, fw, fh) = (BIN_W + 24, VIEW_Y + 6, 384, 198);
    c.rect(fx, fy, fw, fh, 0x000000);
    c.frame(fx - 1, fy - 1, fw + 2, fh + 2, look.muted);
    let mut t = Txt::new();
    clock(v.head, &mut t);
    t.push(" / ");
    clock(v.cut.length(), &mut t);
    c.text(fx + 8, fy + fh - 20, t.as_str(), 1, 0xE8E6E0);
    match v.cut.under(Track::Video, v.head) {
        Some(k) => {
            let p = &v.cut.p[k];
            let clip = &v.bin[p.clip as usize];
            c.text(fx + 16, fy + 16, clip.name(), 1, 0xE8E6E0);
            let mut s = Txt::new();
            let _ = core::fmt::Write::write_fmt(&mut s, format_args!("{} ", tr("u klipu", "in the clip").as_str()));
            clock(p.inn + v.head - v.cut.start(k), &mut s);
            c.text(fx + 16, fy + 34, s.as_str(), 1, 0x8C9098);
            c.text(fx + 16, fy + 52, tr("Slika dolazi sa", "The picture comes with").as_str(), 1, 0x8C9098);
            c.text(fx + 16, fy + 68, tr("video motorom (1097).", "the video engine (1097).").as_str(), 1, 0x8C9098);
        }
        None => {
            c.text(fx + 16, fy + 16, tr("Ovde nema videa.", "No video here.").as_str(), 1, 0x8C9098);
        }
    }
    {
        if let Some(k) = v.cut.under(Track::Title, v.head) {
            let clip = &v.bin[v.cut.p[k].clip as usize];
            let s = core::str::from_utf8(&clip.label[..clip.ln]).unwrap_or("");
            let x = fx + (fw - s.chars().count() as i32 * 16) / 2;
            c.text(x.max(fx + 4), fy + fh - 60, s, 2, 0xFFFFFF);
        }
    }
    // Keys.
    if v.guide.is_empty() {
        // Step 1093: the big buttons strip, the keys written on them.
        for (x, w, label, _) in buttons(v.in_bin) {
            c.rect(x, BTN_Y, w, BTN_H, look.panel);
            c.frame(x, BTN_Y, w, BTN_H, look.muted);
            c.text(x + 6, BTN_Y + 2, label.as_str(), 1, look.ink);
        }
    } else {
        c.rect(0, VIEW_Y + VIEW_H + 2, W, 20, look.accent);
        c.text(8, VIEW_Y + VIEW_H + 5, v.guide, 1, look.back);
    }
    // The timeline: a ruler in seconds, the tracks, the playhead.
    let length = v.cut.length().max(20_000) + 2000;
    let px = |ms: u32| 40 + (ms as u64 * (W as u64 - 48) / length as u64) as i32;
    c.rect(0, TL_Y - 4, W, H - TL_Y - 16, look.panel);
    let step = if length > 120_000 {
        10_000
    } else if length > 40_000 {
        5000
    } else {
        1000
    };
    let mut s = 0;
    while s <= length {
        let x = px(s);
        c.rect(x, TL_Y, 1, if s % (step * 5) == 0 { 8 } else { 4 }, look.muted);
        if s % (step * 5) == 0 {
            let mut t = Txt::new();
            let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}s", s / 1000));
            c.text(x + 2, TL_Y - 2, t.as_str(), 1, look.muted);
        }
        s += step;
    }
    for (row, t) in tracks(v.quick, &v.cut).iter().enumerate() {
        let y = TL_Y + 16 + row as i32 * 30;
        let label = match t {
            Track::Video => "V",
            Track::Title => "T",
            Track::Music if v.duck => "A-",
            Track::Music => "A",
        };
        let chosen = !v.in_bin && *t == v.track;
        c.text(10, y + 5, label, 1, if chosen { look.accent } else { look.muted });
        c.rect(36, y, W - 40, 24, look.back);
        let colour = match t {
            Track::Video => look.video,
            Track::Title => look.title,
            Track::Music => look.music,
        };
        for k in 0..v.cut.n {
            let p = &v.cut.p[k];
            if p.track != *t {
                continue;
            }
            let (x0, x1) = (px(v.cut.start(k)), px(v.cut.start(k) + p.len()));
            c.rect(x0 + 1, y + 2, (x1 - x0 - 2).max(2), 20, colour);
            let name = v.bin[p.clip as usize].name();
            let fit = ((x1 - x0 - 6) / 8).max(0) as usize;
            let short = &name[..name.char_indices().nth(fit).map_or(name.len(), |x| x.0)];
            c.text(x0 + 4, y + 4, short, 1, 0xFFFFFF);
        }
        if chosen {
            c.frame(36, y, W - 40, 24, look.accent);
        }
    }
    let hx = px(v.head);
    c.rect(hx, TL_Y + 10, 2, tracks(v.quick, &v.cut).len() as i32 * 30 + 8, 0xE04040);
    // The note line.
    c.rect(0, H - 18, W, 18, look.panel);
    c.text(8, H - 17, v.note, 1, look.ink);
    if v.help {
        draw_help(c, look);
    }
    if v.picking {
        draw_guides(c, look);
    }
    if let Some(m) = v.maker {
        draw_maker(c, look, m);
    }
}

/// The title maker (T, step 1096): six kinds, then the text.
fn draw_maker(c: &Canvas, look: &Look, m: (Option<usize>, &str, bool)) {
    let titles = &crate::simpler::TITLES;
    let (x, y, w, h) = (100, 50, W - 200, 32 + (titles.len() as i32 + 4) * LH);
    c.rect(x + 4, y + 4, w, h, 0x000000);
    c.rect(x, y, w, h, look.panel);
    c.frame(x, y, w, h, look.accent);
    c.text(x + 12, y + 10, tr("Novi naslov: izaberi 1 do 6", "A new title: choose 1 to 6").as_str(), 1, look.accent);
    for (k, t) in titles.iter().enumerate() {
        let mut line = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{}  {}", k + 1, tr(t.1, t.2).as_str()));
        let ink = if m.0 == Some(k) { look.accent } else { look.ink };
        c.text(x + 20, y + 14 + (k as i32 + 1) * LH, line.as_str(), 1, ink);
    }
    let yy = y + 18 + (titles.len() as i32 + 1) * LH;
    if let Some(k) = m.0 {
        c.rect(x + 12, yy - 2, w - 24, LH + 2, look.back);
        let mut line = Txt::new();
        line.push(if m.1.is_empty() { tr(titles[k].3, titles[k].4) } else { tr(m.1, m.1) }.as_str());
        line.push("_");
        c.text(x + 16, yy, line.as_str(), 1, if m.1.is_empty() { look.muted } else { look.ink });
        let hint = if m.2 {
            tr(
                "Ćirilica. Tab: latinica. Enter: na traku. Esc: ne.",
                "Cyrillic. Tab: Latin. Enter: on the track. Esc: no.",
            )
        } else {
            tr("Tab: ćirilica. Enter: na traku. Esc: ne.", "Tab: Cyrillic. Enter: on the track. Esc: no.")
        };
        c.text(x + 12, yy + LH + 4, hint.as_str(), 1, look.muted);
    } else {
        c.text(x + 12, yy, tr("Esc: ne.", "Esc: no.").as_str(), 1, look.muted);
    }
}

// ------------------------------------------------------------ buttons (1093)

const BTN_Y: i32 = VIEW_Y + VIEW_H + 2;
const BTN_H: i32 = 19;

/// The buttons under the viewer: (x, width, label, the key it presses).
fn buttons(in_bin: bool) -> impl Iterator<Item = (i32, i32, Txt, u8)> {
    const BIN_KEYS: [(&str, &str, u8); 4] = [
        ("Enter na traku", "Enter to the track", b'\r'),
        ("Tab traka", "Tab the timeline", b'\t'),
        ("T naslov", "T title", b't'),
        ("G vodič", "G guide", b'g'),
    ];
    const CUT_KEYS: [(&str, &str, u8); 6] = [
        ("S seci", "S cut", b's'),
        ("Del izbaci", "Del take out", 0x7F),
        ("Razmak pusti", "Space play", b' '),
        ("T naslov", "T title", b't'),
        ("G vodič", "G guide", b'g'),
        ("Ctrl+E izvoz", "Ctrl+E export", 0x05),
    ];
    let keys: &'static [(&str, &str, u8)] = if in_bin { &BIN_KEYS } else { &CUT_KEYS };
    let mut x = 8;
    keys.iter().map(move |(sr, en, key)| {
        let label = tr(sr, en);
        let w = label.as_str().chars().count() as i32 * 8 + 12;
        let at = x;
        x += w + 6;
        (at, w, label, *key)
    })
}

/// Step 1412: NeoFilm's right-click menu, for the place clicked: on a
/// clip of the bin it offers putting it on the track; on the timeline
/// cutting, taking out and playing at the place clicked. The second list
/// is the keys each entry types (the same as the buttons and keys).
fn menu(in_bin: bool, have_clips: bool, quick: bool) -> ([Entry<'static>; 12], [&'static [u8]; 12]) {
    let t = |sr: &'static str, en: &'static str| -> &'static str {
        if crate::dos_lang() >= 2 {
            sr
        } else {
            en
        }
    };
    if in_bin {
        (
            [
                Entry::new(t("Na traku", "To the track"), "Enter").when(have_clips),
                Entry::new(t("Naslov…", "Title…"), "T").when(!quick),
                Entry::new(t("Vodič…", "Guide…"), "G"),
                Entry::new(t("Na vremensku liniju", "To the timeline"), "Tab").then_line(),
                Entry::new(t("Vrati", "Undo"), "Ctrl+U"),
                Entry::new(t("Ponovi", "Redo"), "Ctrl+R"),
                Entry::new(t("Sačuvaj", "Save"), "Ctrl+S"),
                Entry::new(t("Izvezi", "Export"), "Ctrl+E").then_line(),
                Entry::new(t("Tasteri", "The keys"), "F1"),
                Entry::new(t("Priručnik", "The manual"), "F2"),
                // Step 762: Prefs › Screen and power.
                Entry::new(t("Podešavanja ovog programa", "Settings of this program"), "Win+,"),
                Entry::new(t("Zatvori", "Close"), "Esc"),
            ],
            [
                b"\r",
                b"t",
                b"g",
                b"\t",
                b"\x15",
                b"\x12",
                b"\x13",
                b"\x05",
                b"\x1bOP",
                b"\x1bOQ",
                b"\0\x04",
                b"\x1b\x1b",
            ],
        )
    } else {
        (
            [
                Entry::new(t("Seci ovde", "Cut here"), "S"),
                Entry::new(t("Izbaci deo", "Take out the part"), "Del"),
                Entry::new(t("Pusti / stani", "Play / stop"), t("Razmak", "Space")),
                Entry::new(t("Naslov…", "Title…"), "T").when(!quick),
                Entry::new(t("Tiša muzika ispod glasa", "Music under the voice"), "M").then_line(),
                Entry::new(t("Vrati", "Undo"), "Ctrl+U"),
                Entry::new(t("Sačuvaj", "Save"), "Ctrl+S"),
                Entry::new(t("Izvezi", "Export"), "Ctrl+E"),
                Entry::new(t("U korpu sa snimcima", "To the bin"), "Tab").then_line(),
                Entry::new(t("Tasteri", "The keys"), "F1"),
                Entry::new(t("Priručnik", "The manual"), "F2"),
                Entry::new(t("Podešavanja ovog programa", "Settings of this program"), "Win+,"),
            ],
            [b"s", b"\x7f", b" ", b"t", b"m", b"\x15", b"\x13", b"\x05", b"\t", b"\x1bOP", b"\x1bOQ", b"\0\x04"],
        )
    }
}

/// The key of the button under a click, if any.
fn button_at(in_bin: bool, x: i32, y: i32) -> Option<u8> {
    if !(BTN_Y..BTN_Y + BTN_H).contains(&y) {
        return None;
    }
    buttons(in_bin).find(|(bx, w, _, _)| (*bx..bx + w).contains(&x)).map(|b| b.3)
}

// ------------------------------------------------------------ guides (1094)

/// The three guides of 1.0: a name and the steps, each step checked on
/// the timeline.
const GUIDES: [(Pair, &[Pair]); 3] = [
    (
        ("Iseci dosadni deo", "Cut the boring part"),
        &[
            (
                "1/4 Stavi video na traku: Enter na video u klipovima.",
                "1/4 Put a video on the track: Enter on a video in the clips.",
            ),
            (
                "2/4 Tab, strelicama na početak dosadnog dela, pa S.",
                "2/4 Tab, arrows to where the boring part starts, then S.",
            ),
            ("3/4 Strelicama na kraj dosadnog dela, pa S.", "3/4 Arrows to where the boring part ends, then S."),
            ("4/4 Levom strelicom nazad u dosadni deo, pa Del.", "4/4 Left arrow back into the boring part, then Del."),
        ],
    ),
    (
        ("Dodaj naslov", "Add a title"),
        &[
            (
                "1/3 Tab na traku, strelicama gde naslov počinje, pa Tab.",
                "1/3 Tab to the timeline, arrows to where the title starts, then Tab.",
            ),
            ("2/3 Izaberi naslov u klipovima i pritisni Enter.", "2/3 Choose a title in the clips and press Enter."),
            ("3/3 Tab, Razmak: pogledaj naslov na slici.", "3/3 Tab, Space: watch the title on the picture."),
        ],
    ),
    (
        ("Muzika ispod govora", "Music under speech"),
        &[
            ("1/3 Stavi video na traku V: Enter na video.", "1/3 Put a video on track V: Enter on a video."),
            (
                "2/3 Stavi muziku (WAV) na traku A: Enter na muziku.",
                "2/3 Put music (WAV) on track A: Enter on the music.",
            ),
            ("3/3 Pritisni M: muzika se stišava ispod govora.", "3/3 Press M: the music goes quiet under the speech."),
        ],
    ),
];

/// What the guide watches: pieces on V, T and A, the music lowered,
/// played. A step is done when its check holds against the counts kept
/// when the step began.
#[derive(Clone, Copy, Default)]
struct Watch {
    v: usize,
    t: usize,
    a: usize,
    duck: bool,
    played: bool,
    head: u32,
}

impl Watch {
    fn of(cut: &Cut, duck: bool, played: bool, head: u32) -> Watch {
        let count = |t| cut.p[..cut.n].iter().filter(|p| p.track == t).count();
        Watch { v: count(Track::Video), t: count(Track::Title), a: count(Track::Music), duck, played, head }
    }
}

fn step_done(guide: usize, step: usize, at: &Watch, now: &Watch) -> bool {
    match (guide, step) {
        (0, 0) | (2, 0) => now.v > 0,
        (0, 1) | (0, 2) => now.v > at.v,
        (0, 3) => now.v < at.v,
        (1, 0) => now.head != at.head,
        (1, 1) => now.t > at.t,
        (1, 2) => now.played,
        (2, 1) => now.a > 0,
        (2, 2) => now.duck,
        _ => false,
    }
}

fn draw_guides(c: &Canvas, look: &Look) {
    let (x, y, w, h) = (120, 70, W - 240, 24 + 5 * LH);
    c.rect(x + 4, y + 4, w, h, 0x000000);
    c.rect(x, y, w, h, look.panel);
    c.frame(x, y, w, h, look.accent);
    c.text(x + 12, y + 10, tr("Vodič: izaberi 1, 2 ili 3", "Guide: choose 1, 2 or 3").as_str(), 1, look.accent);
    for (k, (name, _)) in GUIDES.iter().enumerate() {
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}  {}", k + 1, tr(name.0, name.1).as_str()));
        c.text(x + 20, y + 14 + (k as i32 + 1) * LH, t.as_str(), 1, look.ink);
    }
    c.text(x + 12, y + 14 + 4 * LH, tr("Drugi taster zatvara.", "Any other key closes.").as_str(), 1, look.muted);
}

/// The first line of a title file's text, without the ASS marks.
fn title_text(shell: &Shell, file: &str, out: &mut [u8; 48]) -> usize {
    // Safe: one command at a time; the buffer is NeoFilm's while it runs.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let shell_n = shell.read_all(file, &mut buf[..]).unwrap_or(0);
    let text = core::str::from_utf8(&buf[..shell_n]).unwrap_or("");
    let Some(line) = text.lines().find(|l| l.starts_with("Dialogue:")) else { return 0 };
    // The text is after the ninth comma in the standard events, after
    // the fourth in Neo's short `Layer, Start, End, Style, Text`.
    let commas = if text.contains("Format: Layer, Start, End, Style, Text") { 4 } else { 9 };
    let mut rest = line;
    for _ in 0..commas {
        rest = rest.split_once(',').map_or("", |x| x.1);
    }
    let mut n = 0;
    let mut skip = false;
    let mut chars = rest.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '{' => skip = true,
            '}' => skip = false,
            '\\' if !skip => {
                // \N is a new line: the first line is enough here.
                if matches!(chars.peek(), Some('N' | 'n')) {
                    break;
                }
            }
            _ if !skip => {
                let mut b = [0u8; 4];
                let s = ch.encode_utf8(&mut b);
                if n + s.len() > out.len() {
                    break;
                }
                out[n..n + s.len()].copy_from_slice(s.as_bytes());
                n += s.len();
            }
            _ => {}
        }
    }
    n
}

static mut TEXT: [u8; 4096] = [0; 4096];

fn draw_help(c: &Canvas, look: &Look) {
    let lines: [(&str, &str); 18] = [
        ("NeoFilm: pomoć (F1)", "NeoFilm: help (F1)"),
        (
            "Levo klipovi, u sredini prikaz, dole vremenska traka.",
            "Clips on the left, the viewer in the middle, the timeline below.",
        ),
        ("Tab: klipovi ili vremenska traka.", "Tab: the clips or the timeline."),
        ("Klipovi: strelice biraju, Enter stavlja na traku.", "Clips: arrows choose, Enter puts it on its track."),
        ("Naslov ide na mesto glave, četiri sekunde.", "A title goes where the playhead is, four seconds."),
        (
            "Traka: levo, desno sekunda; Shift deset; Home, End.",
            "Timeline: left, right a second; Shift ten; Home, End.",
        ),
        (
            "Gore, dole biraju traku (V video, T naslovi, A muzika).",
            "Up, down choose the track (V video, T titles, A music).",
        ),
        ("S seče klip pod glavom; Del ga izbacuje.", "S cuts the clip under the playhead; Del takes it out."),
        ("Razmak pušta i zaustavlja glavu.", "Space plays and stops the playhead."),
        ("Ctrl+U poništi, Ctrl+R vrati.", "Ctrl+U undoes, Ctrl+R redoes."),
        (
            "G vodič korak po korak; M stišava muziku ispod govora.",
            "G a guide step by step; M lowers the music under speech.",
        ),
        (
            "T novi naslov (6 vrsta, Tab ćirilica); miš bira klip i mesto.",
            "T a new title (6 kinds, Tab Cyrillic); the mouse picks clip and place.",
        ),
        (
            "Dugmad rade isto mišem; desni klik: meni za to mesto.",
            "The buttons do the same; a right click: the menu for that place.",
        ),
        (
            "Ctrl+S čuva; Ctrl+E izvoz za Shotcut (.mlt); Esc čuva i zatvara.",
            "Ctrl+S keeps; Ctrl+E export for Shotcut (.mlt); Esc keeps and closes.",
        ),
        (
            "Ispod: FILM LOOK SIMPLE ON|OFF, FILM LEVEL QUICK|FULL|GUIDED.",
            "Underneath: FILM LOOK SIMPLE ON|OFF, FILM LEVEL QUICK|FULL|GUIDED.",
        ),
        ("FILM ENGINE: ko dekodira i kodira (kartica ili CPU).", "FILM ENGINE: who decodes and encodes (card or CPU)."),
        (
            "Priručnik: F2 ili PRIRUCNIK FILM; lekcija: Pomoć › Lekcije.",
            "The manual: F2 or MANUAL FILM; lesson: Help › Lessons.",
        ),
        ("Bilo koji taster zatvara ovo.", "Any key closes this."),
    ];
    let (x, y, w, h) = (36, 30, W - 72, 24 + lines.len() as i32 * LH);
    c.rect(x + 4, y + 4, w, h, 0x000000);
    c.rect(x, y, w, h, look.panel);
    c.frame(x, y, w, h, look.accent);
    for (k, (sr, en)) in lines.iter().enumerate() {
        c.text(x + 12, y + 12 + k as i32 * LH, tr(sr, en).as_str(), 1, if k == 0 { look.accent } else { look.ink });
    }
}

// ------------------------------------------------------------ files

static mut OUT: [u8; 16 * 1024] = [0; 16 * 1024];

struct Out {
    n: usize,
}

impl Out {
    fn buf() -> &'static mut [u8; 16 * 1024] {
        // Safe: one command at a time; only NeoFilm writes it.
        unsafe { &mut *core::ptr::addr_of_mut!(OUT) }
    }
    fn put(&mut self, s: &str) {
        let b = Out::buf();
        let m = s.len().min(b.len() - self.n);
        b[self.n..self.n + m].copy_from_slice(&s.as_bytes()[..m]);
        self.n += m;
    }
    fn num(&mut self, v: u32) {
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}", v));
        self.put(t.as_str());
    }
    fn bytes(&self) -> &'static [u8] {
        &Out::buf()[..self.n]
    }
}

fn project_file(name: &str, ext: &str, out: &mut Txt) {
    out.push("DH0:Videos/");
    out.push(name);
    out.push(ext);
}

/// The project as text: `# NeoFilm 1`, then one line a piece.
fn save(shell: &Shell, name: &str, bin: &[Clip], cut: &Cut, duck: bool) -> bool {
    let mut o = Out { n: 0 };
    o.put("# NeoFilm 1\n");
    if duck {
        // Step 1094: the music is lowered under the speech.
        o.put("duck on\n");
    }
    for p in cut.p[..cut.n].iter() {
        o.put(match p.track {
            Track::Video => "V ",
            Track::Title => "T ",
            Track::Music => "A ",
        });
        o.put(bin[p.clip as usize].path());
        o.put(" ");
        if p.track == Track::Title {
            o.num(p.at);
            o.put(" ");
            o.num(p.len());
        } else {
            o.num(p.inn);
            o.put(" ");
            o.num(p.out);
        }
        o.put("\n");
    }
    let mut f = Txt::new();
    project_file(name, ".neofilm", &mut f);
    shell.put_quiet(f.as_str(), o.bytes())
}

/// Reads a project back; clips that are not in the bin are left out.
fn load(shell: &Shell, name: &str, bin: &[Clip], cut: &mut Cut) -> (usize, bool) {
    let mut f = Txt::new();
    project_file(name, ".neofilm", &mut f);
    // Safe: one command at a time; the buffer is NeoFilm's while it runs.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let n = shell.read_all(f.as_str(), &mut buf[..]).unwrap_or(0);
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut missing = 0;
    let mut duck = false;
    for line in text.lines() {
        if line.trim() == "duck on" {
            duck = true;
            continue;
        }
        let mut w = line.split_whitespace();
        let (Some(t), Some(path), Some(a), Some(b)) = (w.next(), w.next(), w.next(), w.next()) else { continue };
        let Some(track) = t.bytes().next().and_then(Track::of) else { continue };
        let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) else { continue };
        let Some(k) = bin.iter().position(|c| c.path().eq_ignore_ascii_case(path)) else {
            missing += 1;
            continue;
        };
        let piece = if track == Track::Title {
            Piece { track, clip: k as u8, inn: 0, out: b, at: a }
        } else {
            Piece { track, clip: k as u8, inn: a, out: b, at: 0 }
        };
        cut.push(piece);
    }
    (missing, duck)
}

/// A path for MLT: the project is in DH0:Videos/, so a clip there is its
/// name and a clip elsewhere on DH0: is `../` and its path.
fn mlt_path(o: &mut Out, path: &str) {
    if let Some(rest) = path.strip_prefix("DH0:Videos/") {
        o.put(rest);
    } else if let Some(rest) = path.strip_prefix("DH0:") {
        o.put("../");
        o.put(rest);
    } else {
        o.put(path);
    }
}

fn mlt_time(o: &mut Out, ms: u32) {
    let s = ms / 1000;
    let mut t = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!("{:02}:{:02}:{:02}.{:03}", s / 3600, s / 60 % 60, s % 60, ms % 1000),
    );
    o.put(t.as_str());
}

fn ass_time(o: &mut Out, ms: u32) {
    let s = ms / 1000;
    let mut t = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!("{}:{:02}:{:02}.{:02}", s / 3600, s / 60 % 60, s % 60, ms % 1000 / 10),
    );
    o.put(t.as_str());
}

/// Ctrl+E: `<name>.ass` (the titles at their places) and `<name>.mlt`.
fn export(shell: &Shell, name: &str, bin: &[Clip], cut: &Cut, duck: bool) -> bool {
    let titles: usize = cut.p[..cut.n].iter().filter(|p| p.track == Track::Title).count();
    if titles > 0 {
        let mut o = Out { n: 0 };
        let mut head_done = false;
        for p in cut.p[..cut.n].iter().filter(|p| p.track == Track::Title) {
            // Safe: one command at a time; NeoFilm's buffer.
            let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
            let n = shell.read_all(bin[p.clip as usize].path(), &mut buf[..]).unwrap_or(0);
            let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("Dialogue:") {
                    // Layer, then Start and End: those two get the place.
                    let mut parts = rest.splitn(4, ',');
                    let layer = parts.next().unwrap_or(" 0");
                    let _ = (parts.next(), parts.next());
                    o.put("Dialogue:");
                    o.put(layer);
                    o.put(",");
                    ass_time(&mut o, p.at);
                    o.put(",");
                    ass_time(&mut o, p.at + p.len());
                    o.put(",");
                    o.put(parts.next().unwrap_or(""));
                    o.put("\n");
                } else if !head_done {
                    o.put(line);
                    o.put("\n");
                }
            }
            head_done = true;
        }
        let mut f = Txt::new();
        project_file(name, ".ass", &mut f);
        if !shell.put_quiet(f.as_str(), o.bytes()) {
            return false;
        }
    }
    let mut o = Out { n: 0 };
    o.put("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- NeoFilm (Neo Boing Platinum OS): opens in Shotcut and melt. -->\n");
    o.put("<mlt LC_NUMERIC=\"C\" version=\"7.0.0\" title=\"");
    o.put(name);
    o.put("\" producer=\"main_bin\">\n");
    o.put(" <profile description=\"HD 1080p 25 fps\" width=\"1920\" height=\"1080\" progressive=\"1\" sample_aspect_num=\"1\" sample_aspect_den=\"1\" display_aspect_num=\"16\" display_aspect_den=\"9\" frame_rate_num=\"25\" frame_rate_den=\"1\" colorspace=\"709\"/>\n");
    for (k, p) in cut.p[..cut.n].iter().enumerate() {
        if p.track == Track::Title {
            continue;
        }
        o.put(" <producer id=\"p");
        o.num(k as u32);
        o.put("\"><property name=\"resource\">");
        mlt_path(&mut o, bin[p.clip as usize].path());
        o.put("</property></producer>\n");
    }
    for (id, t) in [("video", Track::Video), ("music", Track::Music)] {
        o.put(" <playlist id=\"");
        o.put(id);
        o.put("\">\n");
        for (k, p) in cut.p[..cut.n].iter().enumerate() {
            if p.track != t {
                continue;
            }
            o.put("  <entry producer=\"p");
            o.num(k as u32);
            o.put("\" in=\"");
            mlt_time(&mut o, p.inn);
            o.put("\" out=\"");
            mlt_time(&mut o, p.out.saturating_sub(40));
            o.put("\"/>\n");
        }
        if t == Track::Music && duck {
            // Step 1094: -12 dB, so the speech stays on top.
            o.put("  <filter><property name=\"mlt_service\">volume</property><property name=\"gain\">0.25</property></filter>\n");
        }
        o.put(" </playlist>\n");
    }
    o.put(" <tractor id=\"tractor0\">\n  <track producer=\"video\"/>\n  <track producer=\"music\" hide=\"video\"/>\n");
    o.put("  <transition><property name=\"mlt_service\">mix</property><property name=\"a_track\">0</property><property name=\"b_track\">1</property><property name=\"always_active\">1</property><property name=\"sum\">1</property></transition>\n");
    if titles > 0 {
        o.put("  <filter><property name=\"mlt_service\">avfilter.subtitles</property><property name=\"av.filename\">");
        o.put(name);
        o.put(".ass</property></filter>\n");
    }
    o.put(" </tractor>\n</mlt>\n");
    let mut f = Txt::new();
    project_file(name, ".mlt", &mut f);
    if !shell.put_quiet(f.as_str(), o.bytes()) {
        return false;
    }
    // Step 1097: the render line for the Linux box, on this PC's engine.
    let (place, _, _, _, vcodec) = engine();
    let mut o = Out { n: 0 };
    o.put("#!/bin/sh\n# NeoFilm: renders ");
    o.put(name);
    o.put(".mlt on ");
    o.put(place);
    o.put(" (FILM ENGINE CPU for the processor).\ncd \"$(dirname \"$0\")\"\nmelt ");
    o.put(name);
    o.put(".mlt -consumer avformat:");
    o.put(name);
    o.put(".mp4 vcodec=");
    o.put(vcodec);
    o.put(" acodec=libopus");
    // Steps 658 and 659: all cores but one, and the processor's vectors.
    let (_, threads, avx2, avx512) = cpu_power();
    o.put(" real_time=-");
    o.num(threads as u32);
    o.put("\n# ");
    o.num(threads as u32);
    o.put(" threads; one core stays for the desk.");
    if vcodec == "libsvtav1" {
        o.put(if avx512 {
            " SVT-AV1 takes its AVX-512 paths here."
        } else if avx2 {
            " SVT-AV1 takes its AVX2 paths here."
        } else {
            " SVT-AV1 runs its plain paths here."
        });
    }
    o.put("\n");
    let mut f = Txt::new();
    project_file(name, ".render.sh", &mut f);
    shell.put_quiet(f.as_str(), o.bytes())
}

// ------------------------------------------------------------ the window

/// `FILM [<name>]`, `FILM LOOK SIMPLE ON|OFF`, `FILM LEVEL QUICK|FULL`.
pub fn film(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    if first.eq_ignore_ascii_case("help") || first == "?" {
        println!(
            "{}",
            tr(
                "FILM [<ime>]: NeoFilm u prozoru (projekat DH0:Videos/<ime>.neofilm). FILM LOOK SIMPLE ON|OFF, FILM LEVEL QUICK|FULL|GUIDED, FILM ENGINE [AUTO|CPU]. F1 u prozoru.",
                "FILM [<name>]: NeoFilm in a window (project DH0:Videos/<name>.neofilm). FILM LOOK SIMPLE ON|OFF, FILM LEVEL QUICK|FULL|GUIDED, FILM ENGINE [AUTO|CPU]. F1 in the window."
            )
        );
        return;
    }
    if first.eq_ignore_ascii_case("look") || first.eq_ignore_ascii_case("izgled") {
        let rest: Txt = {
            let mut t = Txt::new();
            for x in w {
                t.push(x);
                t.push(" ");
            }
            t
        };
        let r = rest.as_str().trim();
        let plain = r.eq_ignore_ascii_case("simple off") || r.eq_ignore_ascii_case("jednostavno iskljuceno");
        let simple = r.eq_ignore_ascii_case("simple on") || r.eq_ignore_ascii_case("jednostavno ukljuceno");
        if plain || simple {
            crate::setenv(if plain { "save filmlook plain" } else { "save filmlook simple" });
        }
        println!(
            "{} {}",
            tr("NeoFilm izgled:", "NeoFilm look:"),
            if simple_look() {
                tr("jednostavan, taman (Montažna soba)", "simple, dark (the Editing Room)")
            } else {
                tr("običan, boje stola", "plain, the desk's colours")
            }
            .as_str()
        );
        return;
    }
    if first.eq_ignore_ascii_case("engine") || first.eq_ignore_ascii_case("motor") {
        film_engine(w.next().unwrap_or(""));
        return;
    }
    if first.eq_ignore_ascii_case("level") || first.eq_ignore_ascii_case("nivo") {
        match w.next() {
            Some(x) if x.eq_ignore_ascii_case("quick") || x.eq_ignore_ascii_case("brzo") => {
                crate::setenv("save filmlevel quick")
            }
            Some(x) if x.eq_ignore_ascii_case("full") || x.eq_ignore_ascii_case("puno") => {
                crate::setenv("save filmlevel full")
            }
            Some(x) if x.eq_ignore_ascii_case("guided") || x.eq_ignore_ascii_case("vodjeno") => {
                crate::setenv("save filmlevel guided")
            }
            _ => {}
        }
        println!(
            "{} {}",
            tr("NeoFilm nivo:", "NeoFilm level:"),
            if guided_level() {
                tr("Vođeno (vodič korak po korak, G bira)", "Guided (a guide step by step, G chooses)")
            } else if quick_level() {
                tr("Brzo (video i muzika)", "Quick (video and music)")
            } else {
                tr("Puno (video, naslovi, muzika)", "Full (video, titles, music)")
            }
            .as_str()
        );
        return;
    }
    let name = if first.is_empty() { "film" } else { first.trim_end_matches(".neofilm") };
    if name.contains([':', '/']) || name.len() > 24 {
        println!("{}", tr("Ime projekta: do 24 slova, bez : i /.", "A project's name: up to 24 letters, no : or /."));
        return;
    }
    // Safe: one command at a time; only NeoFilm's window uses the bin.
    let bin_all = unsafe { &mut *core::ptr::addr_of_mut!(BIN_CLIPS) };
    let mut n_bin = fill_bin(shell, bin_all);
    let bin = &bin_all[..n_bin];
    let mut cut = Cut::new();
    let (missing, mut duck) = load(shell, name, bin, &mut cut);
    crate::drawer::close_window();
    let Ok(win) = Window::open("NeoFilm", W, H) else {
        println!("{}", tr("FILM treba radni sto.", "FILM needs the desk."));
        return;
    };
    println!(
        "{} {} ({} {}, {} {}).",
        tr("NeoFilm:", "NeoFilm:"),
        name,
        n_bin,
        tr("klipova", "clips").as_str(),
        cut.n,
        tr("delova na traci", "pieces on the timeline").as_str()
    );
    if missing > 0 {
        println!(
            "{} {}",
            missing,
            tr("delova projekta nema u klipovima.", "pieces of the project are not among the clips.")
        );
    }
    let look = if simple_look() { &DARK } else { &PLAIN };
    let quick = quick_level();
    let guided = guided_level();
    let (place, _, _, codec, _) = engine();
    let mut place_line = Txt::new();
    place_line.push(place);
    place_line.push(", ");
    place_line.push(codec);
    let mut chosen = 0usize;
    // Step 1094: the guide that runs, its step, the counts when the step
    // began; the picker opens by itself on the Guided level.
    let mut guide: Option<(usize, usize)> = None;
    let mut at = Watch::default();
    let mut picking = guided;
    let mut played = false;

    let mut in_bin = cut.n == 0;
    let mut head = 0u32;
    let mut track = Track::Video;
    let mut undo = Undo { n: 0, at: 0 };
    let mut note: Txt = Txt::new();
    note.push(tr("F1: tasteri.", "F1: the keys.").as_str());
    let mut help = false;
    let mut playing = false;
    let mut changed = false;
    let mut esc = 0u8;
    let mut swallow = false;
    let show = |bin: &[Clip],
                cut: &Cut,
                chosen,
                in_bin,
                head,
                track,
                note: &str,
                help,
                g: Option<(usize, usize)>,
                picking,
                duck,
                maker: Option<(Option<usize>, &str, bool)>| {
        let line = g.and_then(|(k, st)| GUIDES[k].1.get(st)).map(|p| tr(p.0, p.1));
        let line_s = line.as_ref().map_or("", |t| t.as_str());
        let v = View {
            bin,
            chosen,
            in_bin,
            cut,
            head,
            track,
            quick,
            name,
            note,
            help,
            guide: line_s,
            picking,
            duck,
            engine: place_line.as_str(),
            maker,
        };
        draw(&win.canvas, &v, look);
        let _ = win.drawn();
    };
    // Step 1096: the title maker (T): the kind, the text, Cyrillic or not.
    let mut maker: Option<(Option<usize>, [u8; 60], usize, bool)> = None;
    // Round 42: the manual over the window (F2), from wrapped line `top`.
    let mut manual: Option<usize> = None;
    let mut new_clip: Option<Clip> = None;
    show(bin, &cut, chosen, in_bin, head, track, note.as_str(), help, guide, picking, duck, None);
    let mut ctx = crate::ctxrun::Ctx::new();
    let mut menu_at: Option<(i32, i32)> = None;
    let colors = Colors { page: look.panel, ink: look.ink, muted: look.muted, accent: look.accent, line: look.muted };
    'run: loop {
        let mut redraw = false;
        let bin = &bin_all[..n_bin];
        while let Some(e) = ctx.next(&win) {
            if matches!(e, Event::Look) {
                redraw = true;
                continue;
            }
            let (entries, keys) = menu(in_bin, !bin.is_empty(), quick);
            if ctx.take(&e, &entries, &keys) {
                redraw = true;
                continue;
            }
            // Step 1412: a right click first chooses the place, as a left
            // click does, then the menu opens there.
            if let Event::Click { x, y, buttons } = e {
                if buttons & 2 != 0 && maker.is_none() && !help && !picking && guide.is_none() {
                    menu_at = Some((x, y));
                }
            }
            let b = match e {
                Event::Key(b) => b,
                Event::Quit => break 'run,
                Event::Click { x, y, buttons }
                    if maker.is_none() && !help && !picking && guide.is_none() && button_at(in_bin, x, y).is_some() =>
                {
                    // A button presses its key, once, on the press.
                    if buttons & 1 == 0 {
                        continue;
                    }
                    button_at(in_bin, x, y).unwrap_or(0)
                }
                Event::Click { x, y, .. } if maker.is_none() && !help && !picking => {
                    // The mouse (round 40): a clip in the bin, or a place on a track.
                    redraw = true;
                    let rows = ((VIEW_H - 26) / LH) as usize;
                    let first = chosen.saturating_sub(rows - 1);
                    if x < BIN_W + 4 && y >= VIEW_Y + 23 && y < VIEW_Y + VIEW_H {
                        let k = first + ((y - VIEW_Y - 23) / LH) as usize;
                        in_bin = true;
                        if k < bin.len() {
                            chosen = k;
                        }
                    } else if y >= TL_Y + 8 && x >= 36 {
                        // The ruler's lower half counts as the first track.
                        let ts = tracks(quick, &cut);
                        let row = ((y - TL_Y - 16).max(0) / 30) as usize;
                        if let Some(t) = ts.get(row) {
                            track = *t;
                            in_bin = false;
                            let length = cut.length().max(20_000) + 2000;
                            let ms = ((x - 40).max(0) as u64 * length as u64 / (W as u64 - 48)) as u32;
                            head = ms.min(cut.length().max(20_000));
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            redraw = true;
            if let Some((kind, mut text, mut n, mut cyr)) = maker {
                match (kind, b) {
                    (_, 0x1B) => {
                        maker = None;
                        continue;
                    }
                    (None, b'1'..=b'6') => maker = Some((Some((b - b'1') as usize), text, n, cyr)),
                    (None, _) => {}
                    (Some(_), b'\t') => {
                        cyr = !cyr;
                        maker = Some((kind, text, n, cyr));
                    }
                    (Some(_), 0x7F | 0x08) => {
                        // Back over one letter, whole (UTF-8).
                        while n > 0 {
                            n -= 1;
                            if text[n] & 0xC0 != 0x80 {
                                break;
                            }
                        }
                        maker = Some((kind, text, n, cyr));
                    }
                    (Some(k), b'\r' | b'\n') => {
                        let typed = core::str::from_utf8(&text[..n]).unwrap_or("");
                        maker = None;
                        note = Txt::new();
                        let made = crate::simpler::make_title(shell, k, typed, cyr);
                        let clip = made.as_ref().and_then(|p| {
                            let rest = p.as_str().strip_prefix("DH0:Videos/titles/")?;
                            clip_at(shell, "DH0:Videos/titles/", rest, Track::Title)
                        });
                        match clip {
                            Some(c) => {
                                // The same title again keeps its place in the bin.
                                let at = bin.iter().position(|o| o.path() == c.path());
                                let index = at.unwrap_or(n_bin);
                                if at.is_none() && n_bin == BIN {
                                    note.push(tr("Klipova je previše (40).", "Too many clips (40).").as_str());
                                    continue;
                                }
                                undo.keep(&cut);
                                let piece =
                                    Piece { track: Track::Title, clip: index as u8, inn: 0, out: c.ms, at: head };
                                if cut.push(piece) {
                                    changed = true;
                                    note.push(tr("Naslov na traci:", "A title on the track:").as_str());
                                    note.push(" ");
                                    note.push(c.name());
                                }
                                if at.is_none() {
                                    new_clip = Some(c);
                                    // The bin grows after this round of keys.
                                    break;
                                }
                            }
                            None => note.push(tr("Naslov nije zapisan.", "The title was not written.").as_str()),
                        }
                    }
                    (Some(_), 0x20..=0x7E | 0x80..=0xFF) if n < text.len() => {
                        text[n] = b;
                        n += 1;
                        maker = Some((kind, text, n, cyr));
                    }
                    _ => {}
                }
                continue;
            }
            if help {
                help = false;
                if b != 0x1B {
                    continue;
                }
                // An Esc that only closes the help, unless F1 follows.
                swallow = true;
            }
            if let Some(top) = manual {
                // The manual takes the keys: arrows, Space, F2 or Esc.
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
                swallow = esc == 1;
                continue;
            }
            if picking {
                picking = false;
                if (b'1'..=b'3').contains(&b) {
                    guide = Some(((b - b'1') as usize, 0));
                    played = false;
                    at = Watch::of(&cut, duck, played, head);
                    note = Txt::new();
                    note.push(tr("Vodič:", "Guide:").as_str());
                    note.push(" ");
                    let n = GUIDES[(b - b'1') as usize].0;
                    note.push(tr(n.0, n.1).as_str());
                    continue;
                }
                if b != 0x1B {
                    continue;
                }
                swallow = true;
            }
            let shift = neo_gfx::modifiers() & neo_keys::SHIFT != 0;
            let step = if shift { 10_000 } else { 1000 };
            // ESC [ A..D, H, F (arrows, Home, End); ESC O P (F1).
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
                (3, b'P') => {
                    help = true;
                }
                (3, b'Q') => manual = Some(0),
                (2, k) => {
                    let ts = tracks(quick, &cut);
                    let ti = ts.iter().position(|t| *t == track).unwrap_or(0);
                    match (in_bin, k) {
                        (true, b'A') => chosen = chosen.saturating_sub(1),
                        (true, b'B') => chosen = (chosen + 1).min(bin.len().saturating_sub(1)),
                        (false, b'A') => track = ts[ti.saturating_sub(1)],
                        (false, b'B') => track = ts[(ti + 1).min(ts.len() - 1)],
                        // A title may go past the last video, up to the ruler (20 s).
                        (false, b'C') => head = (head + step).min(cut.length().max(20_000)),
                        (false, b'D') => head = head.saturating_sub(step),
                        (false, b'H') => head = 0,
                        (false, b'F') => head = cut.length(),
                        _ => {}
                    }
                }
                (1, _) => break 'run,
                (_, b'\t') => in_bin = !in_bin,
                (_, b'\r' | b'\n') if in_bin && !bin.is_empty() => {
                    let clip = &bin[chosen];
                    undo.keep(&cut);
                    let piece = match clip.track {
                        Track::Title => {
                            Piece { track: Track::Title, clip: chosen as u8, inn: 0, out: clip.ms, at: head }
                        }
                        t => Piece { track: t, clip: chosen as u8, inn: 0, out: clip.ms, at: 0 },
                    };
                    note = Txt::new();
                    if cut.push(piece) {
                        changed = true;
                        note.push(tr("Na traci:", "On the track:").as_str());
                        note.push(" ");
                        note.push(clip.name());
                    } else {
                        note.push(tr("Traka je puna (48 delova).", "The timeline is full (48 pieces).").as_str());
                    }
                }
                (_, b's' | b'S') if !in_bin => {
                    let before = cut;
                    note = Txt::new();
                    if cut.split(track, head) {
                        undo.keep(&before);
                        changed = true;
                        note.push(tr("Isečeno na glavi.", "Cut at the playhead.").as_str());
                    } else {
                        note.push(tr("Ovde nema šta da se seče.", "Nothing to cut here.").as_str());
                    }
                }
                (_, 0x7F | 0x08) if !in_bin => {
                    let before = cut;
                    note = Txt::new();
                    if cut.remove(track, head) {
                        undo.keep(&before);
                        changed = true;
                        note.push(tr("Izbačeno; praznina je zatvorena.", "Taken out; the gap is closed.").as_str());
                    }
                    head = head.min(cut.length());
                }
                (_, b'g' | b'G') => picking = true,
                (_, b't' | b'T') if !quick => maker = Some((None, [0; 60], 0, false)),
                (_, b'm' | b'M') => {
                    duck = !duck;
                    changed = true;
                    note = Txt::new();
                    note.push(
                        if duck {
                            tr(
                                "Muzika je tiša ispod govora (-12 dB).",
                                "The music is quieter under the speech (-12 dB).",
                            )
                        } else {
                            tr("Muzika je opet puna.", "The music is full again.")
                        }
                        .as_str(),
                    );
                }
                (_, b' ') if !in_bin => {
                    played = true;
                    playing = !playing;
                    if head >= cut.length() {
                        head = 0;
                    }
                }
                // Ctrl+U, Ctrl+R: no keys on Z or Y.
                (_, 0x15) => {
                    if undo.back(&mut cut) {
                        changed = true;
                        head = head.min(cut.length());
                    }
                }
                (_, 0x12) => {
                    if undo.again(&mut cut) {
                        changed = true;
                    }
                }
                (_, 0x13) => {
                    note = Txt::new();
                    if save(shell, name, bin, &cut, duck) {
                        changed = false;
                        note.push(tr("Sačuvano: DH0:Videos/", "Kept: DH0:Videos/").as_str());
                        note.push(name);
                        note.push(".neofilm");
                    } else {
                        note.push(tr("Nije sačuvano.", "Not kept.").as_str());
                    }
                }
                (_, 0x05) => {
                    note = Txt::new();
                    if save(shell, name, bin, &cut, duck) && export(shell, name, bin, &cut, duck) {
                        changed = false;
                        note.push(tr("Izvezeno: DH0:Videos/", "Exported: DH0:Videos/").as_str());
                        note.push(name);
                        note.push(".mlt (Shotcut, melt)");
                    } else {
                        note.push(tr("Izvoz nije uspeo.", "The export did not work.").as_str());
                    }
                }
                _ => {}
            }
            esc = 0;
            swallow = false;
            if let Some((k, st)) = guide {
                let now = Watch::of(&cut, duck, played, head);
                if step_done(k, st, &at, &now) {
                    at = now;
                    played = false;
                    if st + 1 < GUIDES[k].1.len() {
                        guide = Some((k, st + 1));
                    } else {
                        guide = None;
                        note = Txt::new();
                        note.push(
                            tr("Vodič je gotov. Bravo! G za sledeći.", "The guide is done. Well done! G for the next.")
                                .as_str(),
                        );
                    }
                }
            }
        }
        if esc == 1 && manual.is_some() {
            // A lone Esc closes only the manual.
            manual = None;
            esc = 0;
            swallow = false;
            redraw = true;
        } else if esc == 1 && swallow {
            esc = 0;
            swallow = false;
        } else if esc == 1 {
            // A lone Esc: keep and close.
            break;
        }
        if playing {
            head += 100;
            if head >= cut.length() {
                head = cut.length();
                playing = false;
            }
            redraw = true;
        }
        if let Some(c) = new_clip.take() {
            bin_all[n_bin] = c;
            n_bin += 1;
            chosen = n_bin - 1;
        }
        let bin = &bin_all[..n_bin];
        if let Some(p) = menu_at.take() {
            ctx.open(p, &menu(in_bin, !bin.is_empty(), quick).0, (W, H));
            redraw = true;
        }
        if ctx.settle() {
            redraw = true;
        }
        if redraw {
            let shown = maker.as_ref().map(|(k, t, n, c)| (*k, core::str::from_utf8(&t[..*n]).unwrap_or(""), *c));
            show(bin, &cut, chosen, in_bin, head, track, note.as_str(), help, guide, picking, duck, shown);
            if let Some(top) = manual {
                let col = (look.back, look.panel, look.accent, look.ink, look.muted);
                manual = Some(crate::manview::draw(&win.canvas, W, H, &CHAPTER, top, col));
                let _ = win.drawn();
            }
            if ctx.at.is_some() {
                ctx.draw(&win, &menu(in_bin, !bin.is_empty(), quick).0, &colors);
                let _ = win.drawn();
            }
        }
        neo_rt::sleep(if playing { 10 } else { 1 });
    }
    let _ = win.close();
    let bin = &bin_all[..n_bin];
    if changed && save(shell, name, bin, &cut, duck) {
        println!("{} DH0:Videos/{}.neofilm", tr("Sačuvano:", "Kept:"), name);
    }
    println!("{} {} {}", tr("NeoFilm je zatvoren;", "NeoFilm is closed;"), cut.n, tr("delova.", "pieces.").as_str());
}

// ------------------------------------------------------------ manual, lesson

type Pair = (&'static str, &'static str);

const MANUAL: [Pair; 17] = [
    ("NeoFilm je mala montažna soba: klipovi u nizu, rez, naslov, muzika, izvoz.", "NeoFilm is a small cutting room: clips in a row, a cut, a title, music, an export."),
    ("Otvaranje: Neo meni › Programi › NeoFilm, ili FILM [<ime>].", "Opening: Neo menu › Programs › NeoFilm, or FILM [<name>]."),
    ("Klipovi dolaze iz DH0:Videos/ (video), DH0:Music/ (WAV) i DH0:Videos/titles/ (naslovi iz VIDEO TITLE).", "Clips come from DH0:Videos/ (video), DH0:Music/ (WAV) and DH0:Videos/titles/ (titles from VIDEO TITLE)."),
    ("Enter stavlja klip na njegovu traku: video na V, muziku na A, naslov na T, tamo gde je glava.", "Enter puts a clip on its track: video on V, music on A, a title on T, where the playhead is."),
    ("Tab vodi na vremensku traku; strelice pomeraju glavu i biraju traku.", "Tab goes to the timeline; arrows move the playhead and choose the track."),
    ("S seče klip pod glavom u dva dela; Del izbacuje deo i zatvara prazninu.", "S cuts the clip under the playhead in two; Del takes the piece out and closes the gap."),
    ("Ctrl+U poništava, Ctrl+R vraća; Ctrl+S čuva projekat u DH0:Videos/<ime>.neofilm.", "Ctrl+U undoes, Ctrl+R redoes; Ctrl+S keeps the project in DH0:Videos/<name>.neofilm."),
    ("Ctrl+E piše <ime>.mlt za Shotcut i melt, a naslove spaja u <ime>.ass.", "Ctrl+E writes <name>.mlt for Shotcut and melt, and joins the titles in <name>.ass."),
    ("Prikaz pokazuje karticu klipa i naslov; sliku pravi Linux kutija (Shotcut, melt).", "The viewer shows the clip's card and the title; the Linux box makes the picture (Shotcut, melt)."),
    ("Vodič (G, ili FILM LEVEL GUIDED): Iseci dosadni deo, Dodaj naslov, Muzika ispod govora; traka gore kaže sledeći korak i sama proverava.", "The guide (G, or FILM LEVEL GUIDED): Cut the boring part, Add a title, Music under speech; the strip on top says the next step and checks it by itself."),
    ("T pravi novi naslov: izaberi vrstu 1 do 6 (Slava, Venčanje, Matura, Priredba, Dnevnik 80-ih, Yugo VHS), otkucaj tekst, Tab za ćirilicu, Enter ga stavlja na traku T tamo gde je glava.", "T makes a new title: choose the kind 1 to 6 (Slava, Wedding, Graduation, School show, 1980s news, Yugo VHS), type the text, Tab for Cyrillic, Enter puts it on track T where the playhead is."),
    ("Dugmad ispod prikaza nose ime tastera (S seci, Del izbaci, Razmak pusti, T naslov, G vodič, Ctrl+E izvoz); klik na dugme pritiska taj taster.", "The buttons under the viewer carry the key's name (S cut, Del take out, Space play, T title, G guide, Ctrl+E export); a click on one presses that key."),
    ("Miš: klik na klip ga bira; klik na traku bira traku i stavlja glavu na to mesto.", "The mouse: a click on a clip chooses it; a click on a track chooses the track and puts the playhead there."),
    ("Desni klik (ili taster Menu, Shift+F10) otvara meni za mesto klika: na klipu Na traku, Naslov, Vodič; na traci Seci ovde, Izbaci deo, Pusti, Izvezi.", "A right click (or the Menu key, Shift+F10) opens the menu for the place clicked: on a clip To the track, Title, Guide; on the timeline Cut here, Take out the part, Play, Export."),
    ("M stišava muziku ispod govora (-12 dB); traka A tada piše A-, a izvoz dobija filter jačine.", "M lowers the music under the speech (-12 dB); track A then reads A-, and the export gets a volume filter."),
    ("FILM ENGINE pokazuje ko dekodira, obrađuje i kodira: Intel (oneVPL), AMD (VA-API), NVIDIA (NVENC) ili CPU; Ctrl+E piše i <ime>.render.sh za melt.", "FILM ENGINE shows who decodes, processes and encodes: Intel (oneVPL), AMD (VA-API), NVIDIA (NVENC) or the CPU; Ctrl+E also writes <name>.render.sh for melt."),
    ("Ispod: FILM LOOK SIMPLE ON|OFF (taman ili boje stola), FILM LEVEL QUICK|FULL|GUIDED (bez trake naslova, sa njom, sa vodičem), FILM ENGINE CPU|AUTO.", "Underneath: FILM LOOK SIMPLE ON|OFF (dark or the desk's colours), FILM LEVEL QUICK|FULL|GUIDED (without the title track, with it, with a guide), FILM ENGINE CPU|AUTO."),
];

pub(crate) const LESSON: [Pair; 5] = [
    ("1/5: Otkucaj VIDEO TITLE SLAVA Srećna slava, pa FILM prvi. Levo su klipovi.", "1/5: Type VIDEO TITLE SLAVA Happy slava, then FILM first. The clips are on the left."),
    ("2/5: Izaberi video i pritisni Enter; isto za muziku (WAV). Tab vodi na traku.", "2/5: Choose a video and press Enter; the same for music (WAV). Tab goes to the timeline."),
    ("3/5: Desnom strelicom idi na peti sekund i pritisni S: klip je isečen. Del izbacuje deo pod glavom.", "3/5: Go to the fifth second with the right arrow and press S: the clip is cut. Del takes out the piece under the playhead."),
    ("4/5: Pritisni G i izaberi 3: vodič te vodi do muzike ispod govora (M).", "4/5: Press G and choose 3: the guide leads you to music under speech (M)."),
    ("5/5: Ctrl+E: u DH0:Videos/ su prvi.mlt i prvi.render.sh; Shotcut ili melt prave film.", "5/5: Ctrl+E: DH0:Videos/ has first.mlt and first.render.sh; Shotcut or melt makes the film."),
];

/// The chapter for the manual inside the window (F2, round 42).
pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("NeoFilm · priručnik (F2)", "NeoFilm · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &MANUAL),
        (("Lekcija: prvi film za tri minuta", "Lesson: a first film in three minutes"), &LESSON),
    ],
};

pub fn manual() {
    println!("{}", tr("NeoFilm · priručnik", "NeoFilm · manual"));
    for (k, p) in MANUAL.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(p.0, p.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Lekcija: UCI FILM. Pomoć: F1 u prozoru, HELP FILM.",
            "A lesson: LEARN FILM. Help: F1 in the window, HELP FILM."
        )
    );
}

pub fn learn() {
    println!("{}", tr("Lekcija: prvi film za tri minuta.", "Lesson: a first film in three minutes."));
    let steps = &LESSON;
    for s in steps.iter() {
        println!("  {}", tr(s.0, s.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Ispod haube: projekat je tekst (TYPE DH0:Videos/prvi.neofilm), izvoz je MLT XML; FILM ENGINE kaže ko kodira, a FILM ENGINE CPU bira procesor.",
            "Under the hood: the project is text (TYPE DH0:Videos/first.neofilm), the export is MLT XML; FILM ENGINE says who encodes, and FILM ENGINE CPU picks the processor."
        )
    );
}
