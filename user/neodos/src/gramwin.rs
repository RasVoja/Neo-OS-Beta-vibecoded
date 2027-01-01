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
//! - WAV, FLAC, MP3, Ogg Vorbis and Opus (`deck.rs`, step 1531).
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

use crate::boxwin::Room;
use crate::deck::{self, Kind, Tape};
use crate::hifi::{self, Out};
use crate::{tr, Shell};
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::{Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const LH: i32 = 16;
const MAX: usize = 400;
const PATH: usize = crate::radio::URL;

/// The colours of a skin: back, panel, disc, label, ink, muted, accent;
/// `hifi` draws the front of a hi-fi deck instead of the disc.
#[derive(Clone, Copy)]
struct Skin {
    back: u32,
    panel: u32,
    disc: u32,
    label: u32,
    ink: u32,
    muted: u32,
    accent: u32,
    hifi: bool,
}

const PLATINUM: Skin = Skin {
    back: 0xD8DADE,
    panel: 0xEEF0F3,
    disc: 0xB8BCC4,
    label: 0x2F6FD0,
    ink: 0x1E1E1E,
    muted: 0x6A6E76,
    accent: 0x2F6FD0,
    hifi: false,
};
const CDTV: Skin = Skin {
    back: 0x2A2A2E,
    panel: 0x3A3A40,
    disc: 0xA8A8B0,
    label: 0xC8C8D0,
    ink: 0xF0F0F0,
    muted: 0xA0A0A8,
    accent: 0xE04040,
    hifi: false,
};
const CD32: Skin = Skin {
    back: 0x10204A,
    panel: 0x1A2E66,
    disc: 0x6A8AD8,
    label: 0xF0C020,
    ink: 0xF0F4FF,
    muted: 0x9AAAD8,
    accent: 0xF0C020,
    hifi: false,
};
const THREEDO: Skin = Skin {
    back: 0x101010,
    panel: 0x1C1C1C,
    disc: 0x8A7A40,
    label: 0xD8B040,
    ink: 0xF2E6C0,
    muted: 0xA89870,
    accent: 0xD8B040,
    hifi: false,
};
const WOOD: Skin = Skin {
    back: 0x6A4426,
    panel: 0x7E5432,
    disc: 0x161616,
    label: 0xC83C2C,
    ink: 0xFBEBD0,
    muted: 0xD8B890,
    accent: 0xF0C878,
    hifi: false,
};

/// The Hi-Fi line (owner, 2026-12-27): a black and silver deck front
/// with an amber display, the default in every look but Roots, which
/// keeps the turntable. Drawn by us, no maker's design.
/// Inspired by: 1980s hi-fi stacks (Technics, Sony, Gorenje's own Hi-Fi
/// line from Velenje), Winamp's classic skin (1997).
const HIFI: Skin = Skin {
    back: 0x15171B,
    panel: 0x24272D,
    disc: 0xB8BCC4,
    label: 0xF0A030,
    ink: 0xE8EAEE,
    muted: 0x8A9099,
    accent: 0xF0A030,
    hifi: true,
};

fn skin() -> &'static Skin {
    match crate::var_text("gramskin").unwrap_or("look").trim() {
        s if s.eq_ignore_ascii_case("cdtv") => &CDTV,
        s if s.eq_ignore_ascii_case("cd32") => &CD32,
        s if s.eq_ignore_ascii_case("3do") => &THREEDO,
        s if s.eq_ignore_ascii_case("wood") => &WOOD,
        s if s.eq_ignore_ascii_case("platinum") => &PLATINUM,
        s if s.eq_ignore_ascii_case("hifi") => &HIFI,
        // Follows the look: the turntable only in Roots, Hi-Fi elsewhere.
        _ if crate::var_text("look").is_some_and(|l| l.trim().eq_ignore_ascii_case("roots")) => &WOOD,
        _ => &HIFI,
    }
}

/// What the left side shows (`V` in the window, ENVARC:gramvis): 0 the
/// disc (the display on Hi-Fi), 1 the spectrum, 2 the wave (scope).
fn vis_mode() -> u8 {
    match crate::var_text("gramvis").unwrap_or("").trim() {
        "spectrum" => 1,
        "scope" => 2,
        _ => 0,
    }
}

/// One track: its path, its length and what it is.
#[derive(Clone, Copy)]
pub(crate) struct Track {
    path: [u8; PATH],
    n: usize,
    pub(crate) ms: u64,
    kind: Kind,
    /// Step 1531: a track of a FLAC file's cue sheet: its number (0: the
    /// whole file) and where in the file it starts.
    cue: u8,
    from: u64,
    /// A radio station (step 1346): `path` is its address, `ms` 0.
    pub(crate) radio: bool,
    title: [u8; crate::radio::NAME],
    tn: usize,
}

impl Track {
    pub(crate) const NONE: Track = Track {
        path: [0; PATH],
        n: 0,
        ms: 0,
        kind: Kind::Wav,
        cue: 0,
        from: 0,
        radio: false,
        title: [0; crate::radio::NAME],
        tn: 0,
    };
    pub(crate) fn path(&self) -> &str {
        core::str::from_utf8(&self.path[..self.n]).unwrap_or("")
    }
    pub(crate) fn name(&self) -> &str {
        if self.tn > 0 || self.radio {
            return core::str::from_utf8(&self.title[..self.tn]).unwrap_or("Radio");
        }
        let p = self.path();
        let p = p.rsplit_once('/').map_or(p, |x| x.1);
        let p = p.rsplit_once(':').map_or(p, |x| x.1);
        p.rsplit_once('.').map_or(p, |x| x.0)
    }
}

/// What plays, in every room of the Sound Box (step 1741): the songs in a
/// row, which one, and the player.
pub(crate) struct Deck {
    pub player: Player,
    pub index: Option<usize>,
    pub n: usize,
    pub folder: Txt,
    pub list: [Track; MAX],
}
static mut DECK: Deck = Deck { player: Player::new(), index: None, n: 0, folder: Txt::new(), list: [Track::NONE; MAX] };

pub(crate) fn deck() -> &'static mut Deck {
    // Safe: one window at a time, and nothing here runs beside itself.
    unsafe { &mut *core::ptr::addr_of_mut!(DECK) }
}

impl Deck {
    pub fn now(&self) -> Option<&Track> {
        self.index.and_then(|i| self.list[..self.n].get(i))
    }

    /// Plays song `k` of the row from `ms`.
    pub fn start(&mut self, k: usize, ms: u64) -> bool {
        self.index = None;
        if k >= self.n || !self.player.open(&self.list[k], ms) {
            return false;
        }
        self.index = Some(k);
        tell_name(self.list[k].name());
        true
    }

    /// Play or pause.
    pub fn toggle(&mut self) {
        match self.index {
            Some(_) if self.player.playing => self.player.pause(),
            Some(i) => self.player.go_on(&self.list[i]),
            None => {
                self.start(0, 0);
            }
        }
    }

    /// The song after this one (`by` 1) or before it (-1).
    pub fn step(&mut self, by: i32) {
        if self.n > 0 {
            let k = self.index.map_or(0, |i| (i as i32 + by).rem_euclid(self.n as i32));
            self.start(k as usize, 0);
        }
    }

    pub fn stop(&mut self) {
        self.player.stop();
        self.player.base = 0;
        self.index = None;
    }

    /// To `ms` of the song, still or playing as it was.
    pub fn seek(&mut self, ms: u64) {
        if let Some(i) = self.index.filter(|&i| !self.list[i].radio) {
            let was = self.player.playing;
            self.player.open(&self.list[i], ms.min(self.list[i].ms));
            if !was {
                self.player.pause();
            }
        }
    }

    /// Feeds the card; after the end the next song starts. True when the
    /// song changed.
    pub fn turn(&mut self) -> bool {
        if !self.player.playing {
            return false;
        }
        let more = self.player.feed();
        let Some(t) = self.now() else { return false };
        if t.radio {
            if !more {
                self.stop();
            }
            return !more;
        }
        if more && self.player.at() < t.ms {
            return false;
        }
        match self.index {
            Some(i) if i + 1 < self.n => {
                self.start(i + 1, 0);
            }
            _ => self.stop(),
        }
        true
    }
}

/// The stations as tracks.
fn fill_radio(shell: &Shell, tracks: &mut [Track; MAX]) -> usize {
    let mut n = 0;
    crate::radio::stations(shell, |name, url| {
        if n < MAX {
            tracks[n] = station(name, url);
            n += 1;
        }
    });
    n
}

fn station(name: &str, url: &str) -> Track {
    let mut t = Track { radio: true, kind: Kind::Mp3, ..Track::NONE };
    t.n = url.len().min(PATH);
    t.path[..t.n].copy_from_slice(&url.as_bytes()[..t.n]);
    let mut k = name.len().min(t.title.len());
    while !name.is_char_boundary(k) {
        k -= 1;
    }
    t.title[..k].copy_from_slice(&name.as_bytes()[..k]);
    t.tn = k;
    t
}

/// The music files of `folder`, sorted by name, with their lengths; a FLAC
/// file with a cue sheet is all of its tracks.
fn fill(shell: &Shell, folder: &str, tracks: &mut [Track; MAX]) -> usize {
    if folder == crate::radio::PLACE {
        return fill_radio(shell, tracks);
    }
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
        let Some(kind) = deck::kind_of(f) else { continue };
        let len = vol.len() + 1 + f.len();
        if n < MAX && len <= PATH {
            let mut t = Track::NONE;
            t.path[..vol.len()].copy_from_slice(vol.as_bytes());
            t.path[vol.len()] = b':';
            t.path[vol.len() + 1..len].copy_from_slice(f.as_bytes());
            t.n = len;
            t.kind = kind;
            tracks[n] = t;
            n += 1;
        }
    }
    tracks[..n].sort_unstable_by(|a, b| a.path().cmp(b.path()));
    let mut k = 0;
    while k < n {
        n += measure(tracks, k, n);
        // Past the file's own tracks.
        let path = tracks[k];
        while k < n && tracks[k].path() == path.path() {
            k += 1;
        }
    }
    n
}

/// The length of track `k` of `n`, and what its file really is; a cue
/// sheet's tracks take its place. How many more tracks there are.
fn measure(tracks: &mut [Track; MAX], k: usize, n: usize) -> usize {
    let file = tracks[k];
    match file.kind {
        Kind::Mp3 => {
            tracks[k].ms = mp3_of(file.path()).map_or(0, |(m, h)| {
                let _ = neo_rt::close(h);
                m.ms
            })
        }
        Kind::Wav => {
            tracks[k].ms = format_of(file.path()).map_or(0, |(f, h)| {
                let _ = neo_rt::close(h);
                f.ms()
            })
        }
        _ => {
            let Some(f) = handle_of(file.path()) else { return 0 };
            let mut cues = [(0u8, 0u64); 99];
            let mut m = 0;
            let found = deck::look(file.kind, f, |number, at| {
                if m < cues.len() {
                    cues[m] = (number, at);
                    m += 1;
                }
            });
            let _ = neo_rt::close(f);
            let Some((kind, i)) = found else { return 0 };
            (tracks[k].kind, tracks[k].ms) = (kind, i.ms());
            let m = m.min(MAX - n + 1);
            if m < 2 {
                return 0;
            }
            tracks.copy_within(k + 1..n, k + m);
            let ms = |at: u64| at * 1000 / i.rate.max(1) as u64;
            for (j, &(number, at)) in cues[..m].iter().enumerate() {
                let to = if j + 1 < m { ms(cues[j + 1].1) } else { i.ms() };
                let mut t = Track { kind, cue: number, from: ms(at), ms: to.saturating_sub(ms(at)), ..file };
                let mut title = Txt::new();
                let _ = core::fmt::Write::write_fmt(&mut title, format_args!("{:02} {}", number, file.name()));
                let b = title.as_str().as_bytes();
                let mut c = b.len().min(t.title.len());
                while !title.as_str().is_char_boundary(c) {
                    c -= 1;
                }
                t.title[..c].copy_from_slice(&b[..c]);
                t.tn = c;
                tracks[k + j] = t;
            }
            return m - 1;
        }
    }
    0
}

/// A track's path has its disk in front, so nobody's folder matters: the
/// next track can start while another room is shown (step 1741).
pub(crate) fn handle_of(path: &str) -> Option<neo_rt::Handle> {
    let (vol, p) = path.split_once(':')?;
    let v = crate::VOLUMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(vol)).or_else(|| crate::by_label(vol))?;
    crate::present(crate::VOLUMES[v].1).then(|| neo_rt::open(crate::VOLUMES[v].1, p).ok()).flatten()
}

/// An MP3 file's start (rate, length, where the frames begin) and its
/// file handle (open).
pub(crate) fn mp3_of(path: &str) -> Option<(neo_wave::mp3::Head, neo_rt::Handle)> {
    let f = handle_of(path)?;
    let len = neo_rt::file_size(f).unwrap_or(0) as usize;
    let mut head = [0u8; 4096];
    let got = neo_rt::read(f, &mut head, 0).unwrap_or(0);
    // A big ID3 tag (a cover picture): the frames start after it.
    let tag = neo_wave::mp3::id3_len(&head[..got]);
    let from = if tag + 64 > got { tag } else { 0 };
    let got = if from > 0 { neo_rt::read(f, &mut head, from as u64).unwrap_or(0) } else { got };
    let mut tail = [0u8; 128];
    let t = if len >= 128 { neo_rt::read(f, &mut tail, (len - 128) as u64).unwrap_or(0) } else { 0 };
    match neo_wave::mp3::probe(&head[..got], len.saturating_sub(from), &tail[..t]) {
        Some(mut m) => {
            m.start += from;
            Some((m, f))
        }
        None => {
            let _ = neo_rt::close(f);
            None
        }
    }
}

/// A WAV file's format and its file handle (open).
pub(crate) fn format_of(path: &str) -> Option<(neo_wave::Format, neo_rt::Handle)> {
    let f = handle_of(path)?;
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

pub fn now_ms() -> u64 {
    neo_rt::stats().map_or(0, |s| s.ticks * 1000 / s.hz.max(1))
}

/// What plays: the file, where in it, the clock it keeps.
pub(crate) struct Player {
    file: Option<neo_rt::Handle>,
    format: Option<neo_wave::Format>,
    /// An MP3 track: its start, the file's end (its frames go through
    /// the MP3 stream).
    mp3: Option<neo_wave::mp3::Head>,
    /// A FLAC, Vorbis or Opus file (step 1531).
    tape: Option<Tape>,
    /// A radio station (step 1346), and why the last one did not play.
    radio: Option<crate::radio::Tuned>,
    why: Option<Txt>,
    /// The next byte to read, from the file's start.
    off: usize,
    /// Milliseconds sent to the sound card, from the track's start.
    fed: u64,
    /// The clock when the track (at `base` ms) started or went on.
    start: u64,
    pub(crate) base: u64,
    pub(crate) playing: bool,
    /// The card took the sound (false: no card, the clock still runs).
    pub(crate) heard: bool,
    /// The way to the card (step 1530), with the levels of both sides.
    pub(crate) out: Out,
}

/// The music's own volume (step 1347, `+` and `-`, the wheel over the mini
/// player), ENVARC:soundboxvolume; other sounds keep theirs.
static VOLUME: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(100);
pub(crate) fn volume() -> u32 {
    VOLUME.load(core::sync::atomic::Ordering::Relaxed)
}

/// Tells the desk's mini player the track's name.
fn tell_name(name: &str) {
    let b = name.as_bytes();
    for k in 0..b.len().div_ceil(7).clamp(1, 8) {
        let mut piece = [0u8; 8];
        let part = &b[(7 * k).min(b.len())..(7 * k + 7).min(b.len())];
        piece[..part.len()].copy_from_slice(part);
        piece[7] = k as u8;
        neo_rt::tell_desk(neo_rt::LOOK_FX, 23, u64::from_le_bytes(piece));
    }
}

/// Tells it what plays now: the bars of what is heard.
pub(crate) fn tell_state(player: &Player) {
    let mut bars = [0u8; 8];
    if player.playing {
        let b = bands(hifi::heard(player.at()));
        for (k, v) in bars.iter_mut().enumerate() {
            *v = (b[2 * k].max(b[2 * k + 1]) * 15 / 100) as u8;
        }
    }
    neo_rt::tell_desk(neo_rt::LOOK_FX, 22, neo_rt::mini_state(player.playing, &bars));
}

/// SETENV: `barmini on|off`, at start too.
pub fn apply_env(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("barmini") {
        neo_rt::tell_desk(neo_rt::LOOK_FX, 24, !text.trim().eq_ignore_ascii_case("off") as u64);
    }
}

/// `SOUNDBOX MINI [ON|OFF]`.
pub(crate) fn mini(arg: &str) {
    let off = crate::var_text("barmini").is_some_and(|t| t.trim().eq_ignore_ascii_case("off"));
    let is = |w: &[&str]| w.iter().any(|w| arg.eq_ignore_ascii_case(w));
    let on = match () {
        _ if is(&["on", "da", "uklj"]) => true,
        _ if is(&["off", "ne", "isklj"]) => false,
        _ if is(&["toggle", "promeni"]) => off,
        _ => {
            println!(
                "{} {}. SOUNDBOX MINI ON|OFF",
                tr("Mini plejer na Traci:", "Mini player on the Bar:"),
                if off { tr("isključen", "off") } else { tr("uključen", "on") }
            );
            return;
        }
    };
    crate::looks::keep("barmini", if on { "on" } else { "off" });
    println!(
        "{} {}.",
        tr("Mini plejer na Traci:", "Mini player on the Bar:"),
        if on { tr("uključen", "on") } else { tr("isključen", "off") }
    );
}

impl Player {
    const fn new() -> Player {
        Player {
            file: None,
            format: None,
            mp3: None,
            tape: None,
            radio: None,
            why: None,
            off: 0,
            fed: 0,
            start: 0,
            base: 0,
            playing: false,
            heard: true,
            out: Out::new(),
        }
    }

    /// Why the last station did not play, once.
    pub(crate) fn why(&mut self) -> Option<Txt> {
        self.why.take()
    }
    /// The song a station says it plays.
    pub(crate) fn station(&self) -> Option<Txt> {
        self.radio.as_ref().map(|r| {
            let mut t = Txt::new();
            t.push(r.title.as_str());
            t
        })
    }

    pub(crate) fn stop(&mut self) {
        if let Some(f) = self.file.take() {
            let _ = neo_rt::close(f);
        }
        self.format = None;
        self.mp3 = None;
        self.tape = None;
        self.radio = None;
        self.playing = false;
        self.out.clear();
    }

    /// Where the track is, in milliseconds.
    pub(crate) fn at(&self) -> u64 {
        if self.playing {
            self.base + now_ms().saturating_sub(self.start)
        } else {
            self.base
        }
    }

    /// Opens `t` at `ms` and plays from there.
    pub(crate) fn open(&mut self, t: &Track, ms: u64) -> bool {
        self.stop();
        take_turn();
        if t.radio {
            match crate::radio::Tuned::tune(t.path()) {
                Ok(r) => {
                    // Safe: one command at a time; the stream is the window's.
                    unsafe { (*core::ptr::addr_of_mut!(MP3)).reset() };
                    self.radio = Some(r);
                    self.base = 0;
                    self.fed = 0;
                    self.start = now_ms();
                    self.playing = true;
                    return true;
                }
                Err(why) => {
                    self.why = Some(why);
                    return false;
                }
            }
        }
        if !matches!(t.kind, Kind::Wav | Kind::Mp3) {
            let Some(f) = handle_of(t.path()) else { return false };
            let most = if t.cue > 0 { t.ms.saturating_sub(ms).max(1) } else { 0 };
            let Some(tape) = Tape::open(t.kind, f, t.from + ms, most) else {
                let _ = neo_rt::close(f);
                return false;
            };
            self.file = Some(f);
            self.tape = Some(tape);
            (self.base, self.fed, self.start, self.playing) = (ms, ms, now_ms(), true);
            return true;
        }
        if t.kind == Kind::Mp3 {
            let Some((m, f)) = mp3_of(t.path()) else { return false };
            // Safe: one command at a time; the stream is the window's.
            unsafe { (*core::ptr::addr_of_mut!(MP3)).reset() };
            self.off = m.offset_at(ms);
            self.file = Some(f);
            self.mp3 = Some(m);
            self.base = ms;
            self.fed = ms;
            self.start = now_ms();
            self.playing = true;
            return true;
        }
        let Some((fm, f)) = format_of(t.path()) else { return false };
        let fb = fm.frame_bytes().max(1);
        let frames = (ms * fm.rate as u64 / 1000) as usize;
        self.off = fm.data + (frames * fb).min(fm.data_len - fm.data_len % fb);
        self.file = Some(f);
        self.format = Some(fm);
        self.base = ms;
        self.fed = ms;
        self.start = now_ms();
        self.playing = true;
        true
    }

    pub(crate) fn pause(&mut self) {
        if self.playing {
            self.base = self.at();
            self.playing = false;
            self.out.clear();
        }
    }

    pub(crate) fn go_on(&mut self, t: &Track) {
        if t.radio {
            // A station goes on with what it sends now.
            self.open(t, 0);
            return;
        }
        // The card may still hold what was sent ahead: start again from
        // the clock's place, so nothing is heard twice or lost.
        let at = self.base;
        if self.format.is_some() || self.mp3.is_some() || self.tape.is_some() {
            self.open(t, at);
        }
    }

    /// Keeps up to 0.6 s with the card. Returns false at the end of the
    /// file (or of a station).
    fn feed(&mut self) -> bool {
        if let Some(r) = self.radio.as_mut() {
            r.fill();
            // About a second is gathered before the first sound and after
            // a pause of the network: the clock stands still meanwhile.
            let (few, over) = (r.waiting().len() < 16_000, r.ended());
            if self.fed <= self.at() && self.out.empty() {
                self.base = self.fed;
                self.start = now_ms();
                if few && !over {
                    self.out.levels = [0; 2];
                    return true;
                }
            }
        }
        while self.playing && self.fed < self.at() + 600 {
            if self.out.empty() {
                match self.piece() {
                    Some(0) => return true,
                    Some(_) => {}
                    None => return self.fed > self.at(),
                }
            }
            self.fed += self.out.send();
            self.heard = self.out.card.there;
            if self.heard {
                // The clock follows the card: what went, less what waits.
                let at = self.fed.saturating_sub(self.out.card.waits as u64);
                if at.abs_diff(self.at()) > 40 {
                    self.base = at;
                    self.start = now_ms();
                }
                if !self.out.empty() {
                    break;
                }
            }
        }
        true
    }

    /// Decodes the next piece into `out`: its frames, 0 when the network
    /// is behind, None at the end.
    fn piece(&mut self) -> Option<usize> {
        // Safe: one command at a time; the buffers are the window's.
        let (raw, st) = unsafe { (&mut *core::ptr::addr_of_mut!(RAW), &mut *core::ptr::addr_of_mut!(MP3)) };
        let room = hifi::room();
        if let Some(r) = self.radio.as_mut() {
            loop {
                let (used, n) = st.frames(&r.waiting()[..r.waiting().len().min(16384)], room, r.ended());
                r.used(used);
                if n > 0 {
                    self.out.load(n, st.rate(), 16, volume(), self.fed);
                    return Some(n);
                }
                if used == 0 || r.waiting().is_empty() {
                    return if r.ended() { None } else { Some(0) };
                }
            }
        }
        let f = self.file?;
        if let Some(t) = self.tape.as_mut() {
            let n = t.frames(f, room);
            if n == 0 {
                return None;
            }
            self.out.load(n, t.info.rate, t.info.bits, volume(), self.fed);
            return Some(n);
        }
        if let Some(m) = self.mp3 {
            let end = m.start + m.len;
            while self.off < end {
                let want = (end - self.off).min(raw.len());
                let got = neo_rt::read(f, &mut raw[..want], self.off as u64).unwrap_or(0);
                if got == 0 {
                    break;
                }
                let (used, n) = st.frames(&raw[..got], room, self.off + got >= end);
                self.off += if used == 0 && n == 0 { got } else { used };
                if n > 0 {
                    self.out.load(n, st.rate(), 16, volume(), self.fed);
                    return Some(n);
                }
            }
            return None;
        }
        let fm = self.format?;
        let fb = fm.frame_bytes().max(1);
        let want = (fm.data + fm.data_len).saturating_sub(self.off).min(raw.len() / fb * fb);
        let got = neo_rt::read(f, &mut raw[..want], self.off as u64).unwrap_or(0);
        let (used, n) = neo_wave::full::wav(&fm, &raw[..got], room);
        if n == 0 {
            return None;
        }
        self.off += used;
        self.out.load(n, fm.rate, fm.bits as u32, volume(), self.fed);
        Some(n)
    }
}

/// The MP3 decoder and 16 KiB of the file (a frame is trusted once the
/// next one is seen).
static mut MP3: neo_wave::mp3::Stream = neo_wave::mp3::Stream::new();
static mut RAW: [u8; 16384] = [0; 16384];

pub(crate) fn mp3_stream() -> &'static mut neo_wave::mp3::Stream {
    // Safe: one command at a time; whoever used it last has the turn.
    unsafe { &mut *core::ptr::addr_of_mut!(MP3) }
}

/// Who uses the decoders now: each new user takes the next number.
static TURN: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
pub(crate) fn turns() -> u32 {
    TURN.load(core::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn take_turn() -> u32 {
    TURN.fetch_add(1, core::sync::atomic::Ordering::Relaxed) + 1
}

/// Sixteen bands from 60 Hz to 9.6 kHz (Goertzel, 2 cos(2 pi f / 24 kHz)
/// in 1/16384), each 0 to 100.
pub(crate) fn bands(w: &[i16]) -> [u32; 16] {
    const C: [i64; 16] = [
        32764, 32760, 32752, 32737, 32707, 32649, 32534, 32308, 31865, 30999, 29319, 26099, 20091, 9474, -7184, -26510,
    ];
    let mut out = [0u32; 16];
    for (b, &c) in C.iter().enumerate() {
        let (mut s1, mut s2) = (0i64, 0i64);
        for &x in w {
            let s0 = x as i64 + ((c * s1) >> 14) - s2;
            s2 = s1;
            s1 = s0;
        }
        let p = (s1 * s1 + s2 * s2 - ((c * s1) >> 14) * s2).max(0) as u64;
        // About 3 dB a step of the log: quiet music still moves.
        let lg = 64 - p.leading_zeros();
        out[b] = (lg.saturating_sub(22) * 100 / 22).min(100);
    }
    out
}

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
    levels: [u32; 2],
    /// The file's rate and what the card plays (step 1530).
    sound: &'a str,
    turn: usize,
    folder: &'a str,
    note: &'a str,
    help: bool,
    /// The left side: 0 the disc (Hi-Fi: the display), 1 spectrum, 2 wave.
    vis: u8,
    /// The folder chooser, when open.
    pick: Option<&'a Picker>,
}

/// The folder chooser (owner, 2026-12-27: "gde je selektor fajlova?"):
/// O or the Folder button. The first row plays the folder shown; then up
/// a level, the disks, and the folders inside, each with its count of
/// music files. Enter opens a folder or plays the first row; Backspace
/// goes up; Esc closes the chooser only.
/// Inspired by: the ASL file requester (AmigaOS 2.0, 1990), Winamp's
/// "Add folder" (1997).
struct Picker {
    at: Txt,
    rows: [([u8; PATH], usize, u16); PICK_MAX],
    n: usize,
    chosen: usize,
}

const PICK_MAX: usize = 24;
/// The rows' kinds (the third field): 0xFFFF play this, 0xFFFE up, 0xFFFD a disk.
const ROW_PLAY: u16 = 0xFFFF;
const ROW_UP: u16 = 0xFFFE;
const ROW_DISK: u16 = 0xFFFD;
/// The radio (step 1346).
const ROW_RADIO: u16 = 0xFFFC;

impl Picker {
    fn row_text(&self, k: usize) -> &str {
        let (b, n, _) = &self.rows[k];
        core::str::from_utf8(&b[..*n]).unwrap_or("")
    }

    fn push(&mut self, text: &str, kind: u16) {
        if self.n < PICK_MAX && text.len() <= PATH {
            let mut b = [0u8; PATH];
            b[..text.len()].copy_from_slice(text.as_bytes());
            self.rows[self.n] = (b, text.len(), kind);
            self.n += 1;
        }
    }

    /// The rows for folder `at` ("DH0:Music/").
    fn open(shell: &Shell, at: &str) -> Picker {
        let mut p = Picker { at: Txt::new(), rows: [([0; PATH], 0, 0); PICK_MAX], n: 0, chosen: 0 };
        p.at.push(at);
        p.push(at, ROW_PLAY);
        let colon = at.find(':').map_or(0, |i| i + 1);
        if at.len() > colon {
            p.push("..", ROW_UP);
        }
        p.push(crate::radio::PLACE, ROW_RADIO);
        for (vol, _) in crate::VOLUMES.iter() {
            if *vol != "BOOT" {
                let mut d = Txt::new();
                d.push(vol);
                d.push(":");
                p.push(d.as_str(), ROW_DISK);
            }
        }
        // The folders inside, from the flat list of the volume's files.
        if let Some((v, pre)) = shell.resolve(at) {
            let dir = crate::VOLUMES[v].1;
            let mut name = [0u8; 100];
            let mut i = 0u64;
            while let Ok(k) = neo_rt::list(dir, i, &mut name) {
                i += 1;
                let f = core::str::from_utf8(&name[..k.min(name.len())]).unwrap_or("");
                let inside =
                    f.len() > pre.len() && f.is_char_boundary(pre.len()) && f[..pre.len()].eq_ignore_ascii_case(pre);
                if !inside {
                    continue;
                }
                let rest = &f[pre.len()..];
                let music = deck::kind_of(rest).is_some();
                let Some((sub, _)) = rest.split_once('/') else { continue };
                let mut full = Txt::new();
                full.push(at);
                full.push(sub);
                full.push("/");
                match (0..p.n).find(|&r| p.row_text(r).eq_ignore_ascii_case(full.as_str())) {
                    Some(r) if music => p.rows[r].2 += 1,
                    Some(_) => {}
                    None => p.push(full.as_str(), u16::from(music)),
                }
            }
        }
        p
    }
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
fn menu(playing: bool, tracks: bool) -> ([Entry<'static>; 13], [&'static [u8]; 13]) {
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
            Entry::new(t("Sledeća koža", "The next skin"), "K"),
            Entry::new(t("Kvalitet: pun, štednja, tačan", "Quality: full, saving, exact"), "Q"),
            Entry::new(t("Mini plejer na Traci (uklj/isklj)", "Mini player on the Bar (on/off)"), "M"),
            Entry::new(t("Radio stanice (opet R: novi spisak)", "Radio stations (R again: a new list)"), "R")
                .then_line(),
            Entry::new(t("Tasteri", "The keys"), "F1"),
            Entry::new(t("Priručnik", "The manual"), "F2").then_line(),
            // Step 762: Prefs › Sound.
            Entry::new(t("Podešavanja ovog programa", "Settings of this program"), "Win+,"),
        ],
        [b"\r", b" ", b"n", b"p", b"s", b"\x1b[C", b"k", b"q", b"m", b"r", b"\x1bOP", b"\x1bOQ", b"\0\x01"],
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
        format_args!("{} · {}", tr("Hi Fi Sound Box · Disk", "Hi Fi Sound Box · Disc").as_str(), v.folder),
    );
    c.text(10, 6, top.as_str(), 1, s.accent);
    if s.hifi {
        hifi_front(c, v, s);
    } else if v.vis != 0 {
        c.rect(14, 30, 272, 256, s.panel);
        c.frame(14, 30, 272, 256, s.muted);
        visualiser(c, s, v, (22, 40, 256, 236));
    } else {
        disc_side(c, v, s);
    }
    list_side(c, v, s);
}

/// The disc skins' left side: the disc that turns, the track's number.
fn disc_side(c: &Canvas, v: &View, s: &Skin) {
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
}

/// The Hi-Fi front: an amber display with the track, the time and what
/// plays, two level bars, and the visualiser in its own window below.
fn hifi_front(c: &Canvas, v: &View, s: &Skin) {
    // The brushed front: silver lines on black.
    c.rect(10, 26, 282, 262, 0x2C3036);
    for k in 0..13 {
        c.rect(10, 30 + k * 20, 282, 1, 0x343940);
    }
    c.frame(10, 26, 282, 262, 0x5A6068);
    // The display.
    c.rect(20, 34, 262, 72, 0x0C0D0F);
    c.frame(20, 34, 262, 72, 0x5A6068);
    let mut num = Txt::new();
    match v.playing_index {
        Some(i) => {
            let _ = core::fmt::Write::write_fmt(&mut num, format_args!("{:02}", i + 1));
        }
        None => num.push("--"),
    }
    c.text(30, 44, num.as_str(), 3, s.accent);
    let mut t = Txt::new();
    clock(v.at, &mut t);
    c.text(120, 44, t.as_str(), 3, s.accent);
    let kind = v.playing_index.and_then(|i| v.tracks.get(i)).map(|t| if t.radio { "RADIO" } else { t.kind.name() });
    let state = if v.playing {
        tr("SVIRA", "PLAY")
    } else if v.playing_index.is_some() {
        tr("PAUZA", "PAUSE")
    } else {
        tr("STOP", "STOP")
    };
    let mut line = Txt::new();
    line.push(state.as_str());
    if let Some(k) = kind {
        line.push("  ");
        line.push(k);
    }
    // The file's own rate stands first on the line under the bar.
    if let Some(k) = v.sound.find(',').filter(|_| crate::dos_lang() < 2).or_else(|| v.sound.find(" kHz").map(|k| k + 4))
    {
        line.push("  ");
        line.push(&v.sound[..k]);
    }
    c.text(30, 88, line.as_str(), 1, mix(s.accent, 0x0C0D0F));
    // Two level bars, left and right, as on a cassette deck.
    for (k, name) in ["L", "R"].iter().enumerate() {
        let y = 114 + k as i32 * 12;
        c.text(20, y, name, 1, s.muted);
        let lit = if v.playing { v.levels[k].min(100) as i32 * 24 / 100 } else { 0 };
        for b in 0..24 {
            let ink = if b >= lit {
                0x30343A
            } else if b >= 20 {
                0xE04030
            } else if b >= 16 {
                s.accent
            } else {
                0x50D060
            };
            c.rect(34 + b * 10, y + 1, 8, 8, ink);
        }
    }
    // The visualiser window.
    c.rect(20, 142, 262, 138, 0x0C0D0F);
    c.frame(20, 142, 262, 138, 0x5A6068);
    visualiser(c, s, v, (26, 148, 250, 126));
}

/// Halfway between two colours.
fn mix(a: u32, b: u32) -> u32 {
    let h = |sh: u32| (((a >> sh & 0xFF) + (b >> sh & 0xFF)) / 2) << sh;
    h(16) | h(8) | h(0)
}

/// The visualiser (owner, 2026-12-27): the spectrum (sixteen bands with
/// falling tops) or the wave as an oscilloscope, of what is heard now.
/// V switches: disc or display, spectrum, wave.
/// Inspired by: Winamp's spectrum and oscilloscope (1997), the analyser
/// of 1980s hi-fi stacks.
fn visualiser(c: &Canvas, s: &Skin, v: &View, (x, y, w, h): (i32, i32, i32, i32)) {
    let win = if v.playing { hifi::heard(v.at) } else { &[] };
    let scope = v.vis == 2;
    if scope {
        c.rect(x, y + h / 2, w, 1, s.muted);
        if win.len() >= 2 {
            let mut prev = (x, y + h / 2);
            for k in 0..w {
                let sm = win[(k as usize * win.len() / w as usize).min(win.len() - 1)] as i32;
                let py = y + h / 2 - sm * (h / 2 - 2) / 32768;
                c.line(prev.0, prev.1, x + k, py, 1, s.accent);
                prev = (x + k, py);
            }
        }
        return;
    }
    let b = if win.len() >= 64 { bands(win) } else { [0; 16] };
    let bw = w / 16;
    for (k, &l) in b.iter().enumerate() {
        let bh = l as i32 * (h - 4) / 100;
        let bx = x + k as i32 * bw;
        // Segments, green to amber to red, as the LED analysers.
        let mut yy = y + h - 2;
        let seg = 6;
        let mut filled = 0;
        while filled + seg <= bh {
            let part = filled * 100 / (h - 4).max(1);
            let ink = if part >= 80 {
                0xE04030
            } else if part >= 55 {
                s.accent
            } else {
                0x50D060
            };
            c.rect(bx + 1, yy - seg + 2, bw - 3, seg - 2, ink);
            yy -= seg;
            filled += seg;
        }
    }
    if !v.playing {
        c.text(x + w / 2 - 40, y + h / 2 - 4, tr("tišina", "silence").as_str(), 1, s.muted);
    }
}

/// The list side: the tracks, the Folder button, the bar, the buttons.
fn list_side(c: &Canvas, v: &View, s: &Skin) {
    // The tracks.
    c.rect(LIST_X - 8, 26, W - LIST_X, 262, s.panel);
    let radio = v.folder == crate::radio::PLACE;
    let head = if radio { tr("Radio stanice", "Radio stations") } else { tr("Pesme", "Tracks") };
    c.text(LIST_X, 32, head.as_str(), 1, s.accent);
    if v.tracks.is_empty() && radio {
        c.text(LIST_X, 56, tr("Još nema stanica.", "No stations yet.").as_str(), 1, s.muted);
        c.text(LIST_X, 72, tr("RADIO LIST srb u Neo DOS-u", "RADIO LIST srb in Neo DOS").as_str(), 1, s.muted);
        c.text(LIST_X, 88, tr("traži srpske stanice", "looks for Serbian ones").as_str(), 1, s.muted);
    } else if v.tracks.is_empty() {
        c.text(LIST_X, 56, tr("Nema muzike u", "No music in").as_str(), 1, s.muted);
        c.text(LIST_X, 72, v.folder, 1, s.muted);
        c.text(LIST_X, 96, tr("Stavi muziku u DH0:Music/", "Put music in DH0:Music/").as_str(), 1, s.muted);
        c.text(LIST_X, 112, tr("ili O: izaberi fasciklu", "or O: choose a folder").as_str(), 1, s.muted);
    }
    // The Folder button (O), top right of the list.
    let (fx, fy, fw, fh) = FOLDER_BTN;
    c.rect(fx, fy, fw, fh, s.back);
    c.frame(fx, fy, fw, fh, s.muted);
    c.text(fx + 6, fy + 3, tr("O fascikla…", "O folder…").as_str(), 1, s.ink);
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
        if t.radio {
            len.push(tr("uživo", "live").as_str());
        } else {
            clock(t.ms, &mut len);
        }
        c.text(W - 16 - len.as_str().chars().count() as i32 * 8, y, len.as_str(), 1, ink);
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
    if v.playing_index.and_then(|i| v.tracks.get(i)).is_some_and(|t| t.radio) {
        t.push(tr("uživo", "live").as_str());
    } else {
        clock(total, &mut t);
    }
    c.text(16, BAR_Y + 14, t.as_str(), 1, s.ink);
    c.text(150, BAR_Y + 14, v.sound, 1, s.muted);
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
    vu(c, s, (VU_X, VU_Y), 30, if v.playing { v.levels[0].max(v.levels[1]) } else { 0 });
    // The buttons.
    for (x, w, label, _) in buttons(v.playing).iter() {
        c.rect(*x, BTN_Y, *w, BTN_H, s.panel);
        c.frame(*x, BTN_Y, *w, BTN_H, s.muted);
        c.text(x + 8, BTN_Y + 5, tr(label.0, label.1).as_str(), 1, s.ink);
    }
    c.text(16, H - 20, v.note, 1, s.muted);
    if let Some(p) = v.pick {
        draw_pick(c, s, p);
    }
    if v.help {
        draw_help(c, s);
    }
}

/// The Folder button: x, y, width, height.
const FOLDER_BTN: (i32, i32, i32, i32) = (W - 112, 28, 100, 18);

fn draw_pick(c: &Canvas, s: &Skin, p: &Picker) {
    let (x, y, w) = (40, 30, W - 80);
    let h = 34 + PICK_ROWS as i32 * LH;
    c.rect(x + 4, y + 4, w, h, 0x000000);
    c.rect(x, y, w, h, s.panel);
    c.frame(x, y, w, h, s.accent);
    c.text(x + 10, y + 6, tr("Izaberi fasciklu sa muzikom", "Choose a folder of music").as_str(), 1, s.accent);
    let first = p.chosen.saturating_sub(PICK_ROWS - 1);
    for k in first..(first + PICK_ROWS).min(p.n) {
        let ry = y + 26 + (k - first) as i32 * LH;
        if k == p.chosen {
            c.rect(x + 6, ry - 1, w - 12, LH, s.accent);
        }
        let ink = if k == p.chosen { s.panel } else { s.ink };
        let (_, _, kind) = p.rows[k];
        let mut line = Txt::new();
        match kind {
            ROW_PLAY => {
                line.push(tr("> Pusti ovu: ", "> Play this one: ").as_str());
                line.push(p.row_text(k));
            }
            ROW_UP => line.push(tr(".. (gore)", ".. (up)").as_str()),
            ROW_DISK => {
                line.push(tr("disk ", "disk ").as_str());
                line.push(p.row_text(k));
            }
            n => {
                line.push(p.row_text(k));
                if n > 0 {
                    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("  ({})", n));
                }
            }
        }
        c.text(x + 12, ry, line.as_str(), 1, ink);
    }
    c.text(
        x + 10,
        y + h - 14,
        tr("Enter otvara, Backspace gore, Esc zatvara", "Enter opens, Backspace up, Esc closes").as_str(),
        1,
        s.muted,
    );
}

const PICK_ROWS: usize = 18;

fn draw_help(c: &Canvas, s: &Skin) {
    let lines: [Pair; 13] = [
        ("Hi Fi Sound Box: pomoć (F1)", "Hi Fi Sound Box: help (F1)"),
        ("Gore, dole biraju pesmu; Enter je pušta.", "Up, down choose a track; Enter plays it."),
        ("Razmak: pauza i dalje.", "Space: pause and go on."),
        ("N sledeća, P prethodna, S stop.", "N the next, P the previous, S stop."),
        ("Levo, desno: 5 sekundi nazad i napred.", "Left, right: 5 seconds back and forward."),
        (
            "Dugmad dole rade isto; klik bira, desni klik: meni.",
            "The buttons do the same; a click chooses, right click: menu.",
        ),
        ("Esc pamti mesto i zatvara; sledeći put ide odatle.", "Esc keeps the place and closes; next time it goes on."),
        (
            "O: druga fascikla (birač). V: disk, spektar ili talas.",
            "O: another folder (the chooser). V: disc, spectrum or wave.",
        ),
        (
            "+ i -: jačina. K: druga koža. M: mini plejer na Traci.",
            "+ and -: volume. K: another skin. M: mini player on the Bar.",
        ),
        (
            "Q: kvalitet zvuka (pun, štednja, tačan bit po bit).",
            "Q: the sound's quality (full, saving, exact bit for bit).",
        ),
        (
            "R: radio, prvo srpske stanice; opet R: novi spisak.",
            "R: the radio, Serbian stations first; R again: a new list.",
        ),
        ("Priručnik: F2 ili PRIRUCNIK SOUNDBOX.", "The manual: F2 or MANUAL SOUNDBOX."),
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

/// `SOUNDBOX [<folder>]` and its words; `SOUNDBOX SKIN` stays with the
/// looks.
pub fn gramophone(shell: &mut Shell, arg: &str) {
    if crate::boxwin::inside() {
        return crate::boxwin::go(Room::Listen, arg);
    }
    if !words(shell, arg) {
        crate::boxwin::around(shell, Room::Listen, |s| listen(s, arg, None));
    }
}

/// Opens the Sound Box on `folder` and plays track `k`, or `address`, a
/// station that is in no list (step 1346).
pub fn play(shell: &mut Shell, folder: &str, address: Option<&str>, k: usize) {
    crate::boxwin::around(shell, Room::Listen, |s| listen(s, folder, Some((address, k))));
}

/// The room *Listen*: the modern face or the retro one, whose window opens
/// again as long as another folder is chosen.
pub(crate) fn listen(shell: &mut Shell, arg: &str, start: Option<(Option<&str>, usize)>) {
    if crate::boxwin::inside() && !crate::boxwin::retro() {
        return crate::boxlisten::run(shell, arg, start);
    }
    let arg = if matches!(arg, "start" | "find" | "scan") { "" } else { arg };
    let mut to = once(shell, arg, start);
    while let Some(t) = to {
        to = once(shell, t.as_str(), None);
    }
}

/// The words that need no window; false when `arg` is none of them.
fn words(shell: &mut Shell, arg: &str) -> bool {
    let arg = arg.trim();
    if crate::boxwin::command(shell, arg) {
        return true;
    }
    let first = arg.split_whitespace().next().unwrap_or("");
    if first.eq_ignore_ascii_case("skin") || first.eq_ignore_ascii_case("koza") {
        crate::looks::gramophone(arg);
        return true;
    }
    if first.eq_ignore_ascii_case("quality") || first.eq_ignore_ascii_case("kvalitet") {
        hifi::command(arg.split_whitespace().nth(1).unwrap_or(""));
        return true;
    }
    if first.eq_ignore_ascii_case("mini") {
        mini(arg.split_whitespace().nth(1).unwrap_or(""));
        return true;
    }
    if first.eq_ignore_ascii_case("help") || first == "?" {
        println!(
            "{}",
            tr(
                "SOUNDBOX [<fascikla> | <pesma>]: Hi Fi Sound Box u prozoru, režim Disk (DH0:Music/ kad nema fascikle): WAV, FLAC, MP3, OGG, Opus. SOUNDBOX SKIN <ime>. SOUNDBOX MINI ON|OFF: mini plejer na Traci. SOUNDBOX QUALITY FULL|SAVE|EXACT: kvalitet zvuka. F1 i F2 u prozoru.",
                "SOUNDBOX [<folder> | <song>]: Hi Fi Sound Box in a window, Disc mode (DH0:Music/ when no folder is given): WAV, FLAC, MP3, OGG, Opus. SOUNDBOX SKIN <name>. SOUNDBOX MINI ON|OFF: the mini player on the Bar. SOUNDBOX QUALITY FULL|SAVE|EXACT: the sound's quality. F1 and F2 in the window."
            )
        );
        return true;
    }
    false
}

/// What is to be shown and played: a folder's songs are in the deck.
pub(crate) struct Loaded {
    pub chosen: usize,
    /// Where the kept place was: the song and its millisecond, 0 none.
    pub resume: u64,
    /// The song starts at once.
    pub begin: bool,
}

/// Puts the songs `arg` means (a folder, a file, the radio, nothing: the
/// kept place) into the deck; None when there is no such file.
pub(crate) fn load(shell: &mut Shell, arg: &str, start: Option<(Option<&str>, usize)>) -> Option<Loaded> {
    let arg = arg.trim();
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
    // Step 1531: one file: its folder, and the file plays at once.
    let mut file = Txt::new();
    if deck::kind_of(given).is_some() {
        let whole = given.trim_matches('"');
        match shell.resolve(whole).filter(|&(v, p)| neo_rt::open(crate::VOLUMES[v].1, p).map(neo_rt::close).is_ok()) {
            Some((v, p)) => {
                file.push(crate::VOLUMES[v].0);
                file.push(":");
                file.push(p);
                folder = parent(file.as_str());
            }
            None => {
                println!("{} {}", tr("Nema fajla", "There is no file"), whole);
                return None;
            }
        }
    }
    if given.eq_ignore_ascii_case("radio") || given.eq_ignore_ascii_case(crate::radio::PLACE) {
        folder = Txt::new();
        folder.push(crate::radio::PLACE);
        if start.is_none() {
            crate::radio::first_time(shell);
        }
    }
    if !folder.as_str().ends_with('/') && !folder.as_str().ends_with(':') {
        folder.push("/");
    }
    let d = deck();
    // Music that plays goes on when its own folder is shown again.
    let goes = start.is_none()
        && file.as_str().is_empty()
        && d.index.is_some()
        && (arg.is_empty() || same_place(d, folder.as_str()));
    if goes {
        folder = d.folder;
    }
    let tracks_all = &mut d.list;
    let mut n = if goes { d.n } else { fill(shell, folder.as_str(), tracks_all) };
    if let Some((Some(address), _)) = start {
        // It stands first, the others after it.
        tracks_all.copy_within(..MAX - 1, 1);
        tracks_all[0] = station(address, address);
        n = (n + 1).min(MAX);
    }
    d.n = n;
    d.folder = folder;
    if !goes {
        d.player.stop();
        d.player.base = 0;
        d.index = None;
    }
    let same = !goes && kf.eq_ignore_ascii_case(folder.as_str());
    let (mut chosen, mut resume) = (d.index.unwrap_or(0), 0);
    if same {
        chosen = ki.and_then(|k| k.parse::<usize>().ok()).unwrap_or(0).min(n.saturating_sub(1));
        resume = kms.and_then(|m| m.parse::<u64>().ok()).unwrap_or(0);
    }
    if let Some((_, k)) = start {
        (chosen, resume) = (k.min(n.saturating_sub(1)), 0);
    }
    let one = d.list[..n].iter().position(|t| !t.radio && t.path().eq_ignore_ascii_case(file.as_str()));
    if let Some(k) = one {
        (chosen, resume) = (k, 0);
    }
    let kept_volume = crate::var_text("soundboxvolume").and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(100);
    VOLUME.store(kept_volume.min(100), core::sync::atomic::Ordering::Relaxed);
    Some(Loaded { chosen, resume, begin: (start.is_some() || one.is_some()) && n > 0 })
}

pub(crate) fn opened_line() {
    let d = deck();
    println!("Hi Fi Sound Box: {} ({} {}).", d.folder.as_str(), d.n, tr("pesama", "tracks").as_str());
}

/// The window closes: the place is kept and the music stops, or it goes on
/// in another room.
pub(crate) fn leave(idx: usize) {
    let d = deck();
    let at = d.player.at();
    let mut line = Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save gramplace {}|{}|{}", d.folder.as_str(), idx, at));
    if line.as_str().len() <= 64 + 15 {
        crate::setenv(line.as_str());
    }
    if crate::boxwin::goes_on() {
        return;
    }
    closed();
    println!(
        "{} {} {}",
        tr("Hi Fi Sound Box je zatvoren; mesto je pesma", "Hi Fi Sound Box is closed; the place is track"),
        idx + 1,
        tr("(čuva se).", "(kept).").as_str()
    );
}

/// The music ends with the window; its volume is kept.
pub(crate) fn closed() {
    deck().stop();
    neo_rt::tell_desk(neo_rt::LOOK_FX, 22, 0);
    let was = crate::var_text("soundboxvolume").and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(100);
    if volume() != was {
        let mut d = [0u8; 20];
        crate::looks::keep("soundboxvolume", crate::bridges::num(volume() as u64, &mut d));
    }
}

pub(crate) fn set_volume(v: u32) {
    VOLUME.store(v.min(100), core::sync::atomic::Ordering::Relaxed);
}

/// One folder in the retro face; the answer is the one chosen next.
fn once(shell: &mut Shell, arg: &str, start: Option<(Option<&str>, usize)>) -> Option<Txt> {
    let l = load(shell, arg, start)?;
    let (mut chosen, kept_at, mut resume_ms) = (l.chosen, l.chosen, l.resume);
    let Ok(win) = Window::open("SoundBox", W, H) else {
        println!("{}", tr("SOUNDBOX treba radni sto.", "SOUNDBOX needs the desk."));
        return None;
    };
    opened_line();
    let d = deck();
    let (n, folder) = (d.n, d.folder);
    let tracks = &d.list[..n];
    let player = &mut d.player;
    let playing_index = &mut d.index;
    let skin_now = core::cell::Cell::new(skin());
    let mut named: Option<usize> = Some(usize::MAX);
    let mut song = Txt::new();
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
    let show = |chosen,
                playing_index: Option<usize>,
                player: &Player,
                turn,
                note: &str,
                help,
                manual: Option<usize>,
                ui: (u8, Option<&Picker>)|
     -> Option<usize> {
        let sound = if playing_index.is_some() && player.heard { player.out.line() } else { Txt::new() };
        let v = View {
            tracks,
            chosen,
            playing_index,
            at: player.at(),
            playing: player.playing,
            heard: player.heard,
            levels: player.out.levels,
            sound: sound.as_str(),
            turn,
            folder: folder.as_str(),
            note,
            help,
            vis: ui.0,
            pick: ui.1,
        };
        let s = skin_now.get();
        draw(&win.canvas, &v, s);
        let m = manual.map(|top| {
            crate::manview::draw(&win.canvas, W, H, &CHAPTER, top, (s.back, s.panel, s.accent, s.ink, s.muted))
        });
        let _ = win.drawn();
        m
    };
    let mut vis = vis_mode();
    let mut pick: Option<Picker> = None;
    // A folder chosen in the chooser: the window opens again on it.
    let mut reopen: Option<Txt> = None;
    show(chosen, *playing_index, player, turn, note.as_str(), help, manual, (vis, None));
    tell_state(player);
    let mut ctx = crate::ctxrun::Ctx::new();
    let mut begin = l.begin;
    'run: loop {
        let mut redraw = false;
        if core::mem::take(&mut begin) && player.open(&tracks[chosen], 0) {
            *playing_index = Some(chosen);
            redraw = true;
        }
        while let Some(e) = ctx.next(&win) {
            if matches!(e, Event::Look) {
                redraw = true;
                continue;
            }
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
                Event::Click { x, y, buttons } if pick.is_some() && buttons & 1 != 0 => {
                    // A click on a row of the chooser: as Enter on it;
                    // outside the chooser it closes.
                    redraw = true;
                    let Some(p) = pick.as_mut() else { continue };
                    let first = p.chosen.saturating_sub(PICK_ROWS - 1);
                    let inside = (40..W - 40).contains(&x) && (56..56 + PICK_ROWS as i32 * LH).contains(&y);
                    if !inside {
                        pick = None;
                        continue;
                    }
                    let k = first + ((y - 56) / LH) as usize;
                    if k < p.n {
                        p.chosen = k;
                        b'\r'
                    } else {
                        continue;
                    }
                }
                Event::Click { x, y, buttons }
                    if !help && manual.is_none() && buttons & 1 != 0 && {
                        let (fx, fy, fw, fh) = FOLDER_BTN;
                        (fx..fx + fw).contains(&x) && (fy..fy + fh).contains(&y)
                    } =>
                {
                    b'o'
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
            if let Some(p) = pick.as_mut() {
                match (esc, b) {
                    (0, 0x1B) => esc = 1,
                    (1, b'[') => esc = 2,
                    (1, b'O') => esc = 3,
                    (2, b'A') => {
                        p.chosen = p.chosen.saturating_sub(1);
                        esc = 0;
                    }
                    (2, b'B') => {
                        p.chosen = (p.chosen + 1).min(p.n.saturating_sub(1));
                        esc = 0;
                    }
                    (0, 0x08 | 0x7F) => {
                        let up = parent(p.at.as_str());
                        *p = Picker::open(shell, up.as_str());
                    }
                    (0, b'\r' | b'\n') => {
                        let (_, _, kind) = p.rows[p.chosen];
                        let row = p.row_text(p.chosen);
                        let mut to = Txt::new();
                        if kind == ROW_PLAY || kind == ROW_RADIO {
                            to.push(row);
                            reopen = Some(to);
                            break 'run;
                        }
                        if kind == ROW_UP {
                            to = parent(p.at.as_str());
                        } else {
                            to.push(row);
                        }
                        *p = Picker::open(shell, to.as_str());
                    }
                    _ => esc = 0,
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
                    if let Some(i) = *playing_index {
                        let at = player.at();
                        let to = if k == b'C' { (at + 5000).min(tracks[i].ms) } else { at.saturating_sub(5000) };
                        let was = player.playing;
                        player.open(&tracks[i], to);
                        if !was {
                            player.pause();
                        }
                    }
                }
                (1, _) => break 'run,
                (_, b'\r' | b'\n') if n > 0 => {
                    let from = if resume_ms > 0 && chosen == kept_at { resume_ms } else { 0 };
                    resume_ms = 0;
                    note = Txt::new();
                    if player.open(&tracks[chosen], from) {
                        *playing_index = Some(chosen);
                        note.push(tr("Svira:", "Playing:").as_str());
                        note.push(" ");
                        note.push(tracks[chosen].name());
                    } else {
                        *playing_index = None;
                        if !tracks[chosen].radio {
                            note.push(tr("Ovu pesmu ne mogu da pročitam.", "This track cannot be read.").as_str());
                        }
                    }
                }
                (_, b' ') => match *playing_index {
                    Some(_) if player.playing => player.pause(),
                    Some(i) => player.go_on(&tracks[i]),
                    None if n > 0 && player.open(&tracks[chosen], 0) => *playing_index = Some(chosen),
                    None => {}
                },
                (_, b'n' | b'N') if n > 0 => {
                    let i = playing_index.map_or(chosen, |i| (i + 1) % n);
                    chosen = i;
                    if player.open(&tracks[i], 0) {
                        *playing_index = Some(i);
                    }
                }
                (_, b'p' | b'P') if n > 0 => {
                    let i = playing_index.map_or(chosen, |i| (i + n - 1) % n);
                    chosen = i;
                    if player.open(&tracks[i], 0) {
                        *playing_index = Some(i);
                    }
                }
                (_, b's' | b'S') => {
                    player.stop();
                    player.base = 0;
                    *playing_index = None;
                }
                // Step 1347: the volume, the skin, the mini player.
                (_, k @ (b'+' | b'=' | b'-')) => {
                    let v = if k == b'-' { volume().saturating_sub(5) } else { (volume() + 5).min(100) };
                    VOLUME.store(v, core::sync::atomic::Ordering::Relaxed);
                    note = Txt::new();
                    let _ = core::fmt::Write::write_fmt(
                        &mut note,
                        format_args!("{} {} %", tr("Jačina muzike:", "Music volume:").as_str(), v),
                    );
                }
                (_, b'k' | b'K') => {
                    let (word, name) = crate::looks::next_skin();
                    crate::looks::keep("gramskin", word);
                    skin_now.set(skin());
                    note = Txt::new();
                    note.push(tr("Koža:", "Skin:").as_str());
                    note.push(" ");
                    note.push(tr(name.0, name.1).as_str());
                }
                // Step 1530: the quality, from the place where it plays.
                (_, b'q' | b'Q') => {
                    let q = (hifi::quality() + 1) % 3;
                    hifi::choose(q);
                    note = Txt::new();
                    note.push(tr("Kvalitet:", "Quality:").as_str());
                    note.push(" ");
                    note.push(hifi::name(q).as_str());
                }
                (_, b'm' | b'M') => {
                    let off = crate::var_text("barmini").is_some_and(|t| t.trim().eq_ignore_ascii_case("off"));
                    crate::looks::keep("barmini", if off { "on" } else { "off" });
                    note = Txt::new();
                    note.push(
                        if off {
                            tr("Mini plejer je na Traci.", "The mini player is on the Bar.")
                        } else {
                            tr(
                                "Mini plejer je sklonjen sa Trake (M ga vraća).",
                                "The mini player left the Bar (M brings it back).",
                            )
                        }
                        .as_str(),
                    );
                }
                (_, b'r' | b'R') => {
                    // Step 1346: the radio; in it, the list anew.
                    let mut to = Txt::new();
                    to.push(crate::radio::PLACE);
                    if folder.as_str() == crate::radio::PLACE {
                        player.stop();
                        crate::radio::again(shell);
                    }
                    reopen = Some(to);
                    break 'run;
                }
                (_, b'o' | b'O') => pick = Some(Picker::open(shell, folder.as_str())),
                (_, b'v' | b'V') => {
                    vis = (vis + 1) % 3;
                    let word = ["disc", "spectrum", "scope"][vis as usize];
                    crate::looks::keep("gramvis", word);
                    note = Txt::new();
                    note.push(tr("Prikaz:", "View:").as_str());
                    note.push(" ");
                    note.push(
                        tr(
                            ["disk ili displej", "spektar", "talas"][vis as usize],
                            ["disc or display", "spectrum", "wave"][vis as usize],
                        )
                        .as_str(),
                    );
                }
                _ => {}
            }
            esc = 0;
        }
        if esc >= 4 {
            esc = 0;
        }
        if esc == 1 && pick.is_some() {
            pick = None;
            esc = 0;
            redraw = true;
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
            let more = player.feed();
            if playing_index.is_some_and(|i| tracks[i].radio) {
                if !more {
                    player.stop();
                    *playing_index = None;
                    note = Txt::new();
                    note.push(
                        tr("Stanica je stala; Enter je zove opet.", "The station stopped; Enter calls it again.")
                            .as_str(),
                    );
                    redraw = true;
                }
            } else if !more || player.at() >= playing_index.map_or(0, |i| tracks[i].ms) {
                // The end of the track: the next one, or stop after the last.
                match *playing_index {
                    Some(i) if i + 1 < n => {
                        chosen = i + 1;
                        if player.open(&tracks[i + 1], 0) {
                            *playing_index = Some(i + 1);
                        }
                    }
                    _ => {
                        player.stop();
                        player.base = 0;
                        *playing_index = None;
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
        if let Some(why) = player.why.take() {
            note = Txt::new();
            note.push("Radio: ");
            note.push(why.as_str());
            redraw = true;
        }
        // The song's name, as the station says it, in the window and on
        // the Bar.
        if let Some(r) = player.radio.as_ref().filter(|r| !r.title.as_str().is_empty()) {
            if r.title.as_str() != song.as_str() {
                song = Txt::new();
                song.push(r.title.as_str());
                note = Txt::new();
                note.push(song.as_str());
                let mut both = Txt::new();
                let own = r.name.as_str();
                both.push(if own.is_empty() { tracks[playing_index.unwrap_or(chosen)].name() } else { own });
                both.push(": ");
                both.push(song.as_str());
                named = *playing_index;
                tell_name(both.as_str());
                redraw = true;
            }
        } else if !song.as_str().is_empty() {
            song = Txt::new();
        }
        if redraw {
            if named != playing_index.or(Some(chosen)) {
                named = playing_index.or(Some(chosen));
                if let Some(t) = playing_index.and_then(|i| tracks.get(i)).filter(|_| player.playing) {
                    // The next track started by itself: the line says so too.
                    note = Txt::new();
                    note.push(tr("Svira:", "Playing:").as_str());
                    note.push(" ");
                    note.push(t.name());
                }
                tell_name(tracks.get(named.unwrap_or(0)).map_or("", |t| t.name()));
            }
            tell_state(player);
            if let Some(m) =
                show(chosen, *playing_index, player, turn, note.as_str(), help, manual, (vis, pick.as_ref()))
            {
                manual = Some(m);
            }
            if ctx.at.is_some() {
                let s = skin_now.get();
                let colors = Colors { page: s.panel, ink: s.ink, muted: s.muted, accent: s.accent, line: s.muted };
                ctx.draw(&win, &menu(player.playing, n > 0).0, &colors);
                let _ = win.drawn();
            }
        }
        neo_rt::sleep(if player.playing { 5 } else { 2 });
    }
    let idx = playing_index.unwrap_or(chosen);
    let _ = win.close();
    if reopen.is_some() {
        player.stop();
        *playing_index = None;
        return reopen;
    }
    leave(idx);
    None
}

/// Songs of the library as the row that plays (step 1742).
pub(crate) fn row_of<'a>(songs: impl Iterator<Item = &'a crate::boxlib::Song>) {
    let d = deck();
    d.stop();
    d.n = 0;
    d.folder = Txt::new();
    d.folder.push("DH0:Music/");
    for s in songs.take(MAX) {
        let mut t = Track { radio: false, ms: s.ms as u64, ..station(s.name(), s.path()) };
        t.kind = deck::kind_of(s.path()).unwrap_or(Kind::Wav);
        // An .ogg may be Opus: its own start says.
        if t.kind == Kind::Vorbis {
            if let Some(h) = handle_of(s.path()) {
                if let Some((k, _)) = deck::look(t.kind, h, |_, _| {}) {
                    t.kind = k;
                }
                let _ = neo_rt::close(h);
            }
        }
        d.list[d.n] = t;
        d.n += 1;
    }
}

/// The radio's stations as the row; how many.
pub(crate) fn row_of_radio(shell: &Shell) {
    let d = deck();
    d.stop();
    d.n = fill_radio(shell, &mut d.list);
    d.folder = Txt::new();
    d.folder.push(crate::radio::PLACE);
}

fn same_place(d: &Deck, folder: &str) -> bool {
    d.folder.as_str().eq_ignore_ascii_case(folder)
}

/// The folder above `at` ("DH0:Music/Rock/" -> "DH0:Music/"; a disk stays).
fn parent(at: &str) -> Txt {
    let colon = at.find(':').map_or(0, |i| i + 1);
    let body = at[colon..].trim_end_matches('/');
    let keep = body.rfind('/').map_or(0, |i| i + 1);
    let mut t = Txt::new();
    t.push(&at[..colon]);
    t.push(&body[..keep]);
    t
}

// --------------------------------------------------------------- manual, lesson

const MANUAL: [Pair; 22] = [
    // Steps 1739 to 1752: the window with five rooms.
    ("Prozor ima pet soba, levo: Slušaj, Uredi, Pravi, Snimaj, Zvuci (Alt+1 do Alt+5). Dole je uvek isti red: pusti, pauza, prethodna, sledeća, mesto u pesmi, jačina. Gore su radni prostor (Alt+W: Lako, Podkast, Muzika…), polje Reci mu (Alt+Q: otkucaj tiše, šum, spoji…) i dugme za retro lice.", "The window has five rooms, on the left: Listen, Edit, Make, Record, Sounds (Alt+1 to Alt+5). Below is always the same row: play, pause, previous, next, the place in the song, the volume. Above are the workspace (Alt+W: Simple, Podcast, Music…), the field Tell it (Alt+Q: type quieter, noise, join…) and the button of the retro face."),
    ("Slušaj: Početak ima recepte i ono što si skoro uređivao; Pesme, Albumi (omoti), Izvođači, Žanrovi, Fascikle i Radio prikazuju muziku sa svih diskova. / traži dok kucaš, bez brige o kvačicama i ćirilici (djordje nalazi Đorđe i Ђорђе). Desni klik na pesmu ima još; E ili prevlačenje na Uredi je otvara za sečenje.", "Listen: Start has the recipes and what you edited lately; Songs, Albums (covers), Artists, Genres, Folders and Radio show the music of every disk. / searches while you type, with no care for accents or Cyrillic (djordje finds Đorđe and Ђорђе). A right click on a song has more; E, or a drag onto Edit, opens it to be cut."),
    ("Uredi: otvara ceo zvuk, i dva sata, WAV, FLAC, MP3, OGG ili Opus. Pritisni na talas i povuci da izabereš; Ctrl+X, Ctrl+C, Ctrl+V, Del; Ctrl+U poništava bez ograničenja, a Istorija vraća na bilo koji korak. Točkić približava, Shift i točkić pomera. Original se ne menja: Ctrl+S piše novi WAV, a Rezovi pamti samo spisak (.talas).", "Edit: opens a whole sound, two hours too, WAV, FLAC, MP3, OGG or Opus. Press on the wave and drag to choose; Ctrl+X, Ctrl+C, Ctrl+V, Del; Ctrl+U undoes without a limit, and History goes back to any step. The wheel comes closer, Shift and the wheel moves. The original is never changed: Ctrl+S writes a new WAV, and Keep cuts keeps only the list (.talas)."),
    ("Efekti sa strane se čuju odmah: klikni Manje šuma trake, pomeri klizač, uporedi sa Bez njega, pa Primeni. Podkast i Radio dovode jačinu na -16 i -23 LUFS. Podloga stavlja muziku ispod glasa, koja se sama stišava kad glas govori. Podeli nađe pesme na kaseti po tišini, Posebno ih snima svaku u svoj fajl.", "The effects at the side are heard at once: click Less tape hiss, move the knob, compare with Without, then Apply. Podcast and Radio bring the loudness to -16 and -23 LUFS. Music bed puts music under the voice, which gives way by itself when the voice speaks. Split finds the songs of a cassette by the silence, Each alone saves each in its own file."),
    ("Snimi opet (kartica Uredi): izaberi pogrešan deo; Neo pusti tri sekunde pre njega, pa snima sa mikrofona tačno preko tog dela. Poništi vraća staro.", "Punch in (the Edit tab): choose the bad piece; Neo plays the three seconds before it, then records from the microphone exactly over it. Undo brings the old one back."),
    ("Svoj recept: tekst u DH0:Recipes/, po jedna komanda u redu (open DH0:Music/glas.wav, fx hiss 40, podcast, save); pojavi se na Početku. SOUNDBOX DO <reči> kaže kako se koja komanda zove.", "Your own recipe: a text in DH0:Recipes/, one command a line (open DH0:Music/voice.wav, fx hiss 40, podcast, save); it shows on Start. SOUNDBOX DO <words> says what each command is called."),
    ("Ispod: SOUNDBOX ROOM EDIT, EDIT <fajl>, FIND <reč>, SCAN, START ON|OFF, WORKSPACE PODCAST, SIZE 1280 800, DENSITY COMPACT, FACE MODERN|RETRO|LOOK, ROOMS OFF (svaka soba svoj prozor, kao ranije); TALAS UREDI, PODLOGA i PUNCH vode u sobu Uredi. U Podešavanjima: Zvuk.", "Below: SOUNDBOX ROOM EDIT, EDIT <file>, FIND <word>, SCAN, START ON|OFF, WORKSPACE PODCAST, SIZE 1280 800, DENSITY COMPACT, FACE MODERN|RETRO|LOOK, ROOMS OFF (each room its own window, as before); TALAS EDIT, BED and PUNCH lead to the room Edit. In Settings: Sound."),
    ("Retro lice (dugme gore ili SOUNDBOX FACE RETRO) i režim Disk: CD plejer na stolu: disk koji se vrti, spisak pesama, dugmad.", "The retro face (the button above or SOUNDBOX FACE RETRO) and Disc mode: the CD player on the desk: a spinning disc, the list of tracks, buttons."),
    ("Otvaranje: Neo meni › Programi › Hi Fi Sound Box, ili SOUNDBOX [<fascikla> ili <pesma>], ili dupli klik na pesmu. Bez fascikle uzima DH0:Music/ ili fasciklu gde si stao.", "Opening: Neo menu › Programs › Hi Fi Sound Box, or SOUNDBOX [<folder> or <song>], or a double click on a song. Without a folder it takes DH0:Music/ or the folder where you stopped."),
    ("Pesme su muzika iz fascikle, po imenu: WAV, FLAC, MP3, OGG (Vorbis) i Opus; ceo disk u jednom FLAC fajlu sa cue spiskom unutra pokazuje svoje pesme; levo je displej Hi-Fi linije (u izgledu Korenje gramofon sa pločom), desno spisak sa dužinama.", "The tracks are the folder's music, by name: WAV, FLAC, MP3, OGG (Vorbis) and Opus; a whole disc in one FLAC file with its cue sheet inside shows its tracks; on the left the Hi-Fi line's display (in the Roots look the turntable), on the right the list with lengths."),
    ("Druga fascikla: O ili dugme O fascikla… otvara birač: diskovi (DH0:, USB0:…), fascikle sa brojem pesama, Enter otvara, prvi red pušta.", "Another folder: O or the O folder… button opens the chooser: the disks (DH0:, USB0:…), folders with their number of tracks, Enter opens, the first row plays."),
    ("V menja levu stranu: disk ili displej, spektar (16 traka) ili talas (osciloskop); pamti se.", "V changes the left side: disc or display, spectrum (16 bands) or wave (oscilloscope); it is kept."),
    ("Gore i dole biraju, Enter pušta; Razmak pauzira i nastavlja; N i P sledeća i prethodna; S stop.", "Up and down choose, Enter plays; Space pauses and goes on; N and P the next and previous; S stops."),
    ("Levo i desno: 5 sekundi nazad i napred. Posle poslednje pesme disk staje.", "Left and right: 5 seconds back and forward. After the last track the disc stops."),
    ("Miš: klik na pesmu je bira; dugmad dole rade isto što i tasteri.", "The mouse: a click on a track chooses it; the buttons below do what the keys do."),
    ("Esc pamti fasciklu, pesmu i sekund; sledeći put Enter nastavlja odatle (knjige, duži miksevi).", "Esc keeps the folder, the track and the second; next time Enter goes on from there (books, long mixes)."),
    ("Koža: SOUNDBOX SKIN HIFI, WOOD (gramofon), PLATINUM, CDTV, CD32 ili 3DO; LOOK prati izgled.", "The skin: SOUNDBOX SKIN HIFI, WOOD (turntable), PLATINUM, CDTV, CD32 or 3DO; LOOK follows the look."),
    ("Mini plejer na Traci: dok je Hi Fi Sound Box otvoren, i kad je prozor na Traci. Prethodna, pauza, sledeća, stubići zvuka i ime pesme; točkić menja jačinu muzike, klik na ime otvara prozor, desni klik menja kožu. SOUNDBOX MINI ON|OFF, M u prozoru, Podešavanja › Meniji.", "The mini player on the Bar: while Hi Fi Sound Box is open, also with its window on the Bar. Previous, pause, next, the sound as bars and the track's name; the wheel sets the music's volume, a click on the name opens the window, a right click changes the skin. SOUNDBOX MINI ON|OFF, M in the window, Prefs › Menus."),
    ("Radio: taster R, Programi › Hi Fi Sound Box › Radio, ili RADIO. Prvi put Neo pita otvoreni katalog radio-browser.info za srpske stanice (šalje samo zemlju ili reč koju tražiš) i spisak čuva u DH0:radio/. Enter pušta; ime pesme je dole i na Traci. Opet R: novi spisak.", "The radio: the R key, Programs › Hi Fi Sound Box › Radio, or RADIO. The first time Neo asks the open directory radio-browser.info for Serbian stations (it sends only the country or the word you look for) and keeps the list in DH0:radio/. Enter plays; the song's name is below and on the Bar. R again: a new list."),
    ("Još stanica: RADIO LIST bih, RADIO GENRE narodna, RADIO FIND <reč>; svoja stanica: RADIO ADD http://… <ime> (DH0:radio/mine.m3u). Sviraju MP3 stanice preko http; https i AAC Neo još ne ume i kaže to. Radio se ne snima.", "More stations: RADIO LIST bih, RADIO GENRE jazz, RADIO FIND <word>; your own: RADIO ADD http://… <name> (DH0:radio/mine.m3u). MP3 stations over http play; https and AAC Neo cannot do yet, and says so. The radio is not recorded."),
    ("Kvalitet (Q, ili Podešavanja › Zvuk): Pun svira stereo kao u fajlu, 44,1 do 96 kHz i do 24 bita; kad kartica nema tu brzinu, Neo je menja i to piše ispod trake (44,1 kHz; kartica svira 48 kHz). Štednja: 24 kHz mono, za stare računare. Tačan: bit po bit, bez jačine u programu i bez zvukova stola. SOUNDBOX QUALITY FULL|SAVE|EXACT.", "Quality (Q, or Prefs › Sound): Full plays in stereo as in the file, 44.1 to 96 kHz and up to 24 bits; when the card does not have that rate, Neo changes it and says so under the bar (44.1 kHz; the card plays 48 kHz). Saving: 24 kHz mono, for old PCs. Exact: bit for bit, no volume in software and no desk sounds. SOUNDBOX QUALITY FULL|SAVE|EXACT."),
    ("Ispod: WAV bilo koje brzine i 8 do 32 bita, FLAC do 32 bita, MP3 (MPEG-1 i 2, Layer III, CBR i VBR), Vorbis i Opus idu u red za muziku u jezgru (poziv 60), a kartica ih uzima bez prekida; brzinu menja filter od 32 tačke (neo-sound.library); FLAC i Vorbis dekoderi su Neo kod, MP3 je nanomp3 (port minimp3-a), Opus je opuscule (port libopus-a). U Neo BASIC-u SOUND$(\"rate\") kaže brzinu kartice.", "Underneath: WAV of any rate and 8 to 32 bits, FLAC up to 32 bits, MP3 (MPEG-1 and 2, Layer III, CBR and VBR), Vorbis and Opus go to the kernel's music queue (call 60) and the card takes them without a gap; a 32-point filter changes the rate (neo-sound.library); the FLAC and Vorbis decoders are Neo's own code, MP3 is nanomp3 (a port of minimp3), Opus is opuscule (a port of libopus). In Neo BASIC SOUND$(\"rate\") tells the card's rate."),
];

pub(crate) const LESSON: [Pair; 4] = [
    ("1/4: Otkucaj SAMPLES MAKE: u SAMPLES: nastaju zvuci; kopiraj dva u DH0:Music/ (COPY SAMPLES:kick.wav DH0:Music/).", "1/4: Type SAMPLES MAKE: sounds appear in SAMPLES:; copy two to DH0:Music/ (COPY SAMPLES:kick.wav DH0:Music/)."),
    ("2/4: Otvori Hi Fi Sound Box (SOUNDBOX). Strelicom izaberi pesmu i pritisni Enter: disk se vrti.", "2/4: Open Hi Fi Sound Box (SOUNDBOX). Choose a track with the arrow and press Enter: the disc turns."),
    ("3/4: Razmak pauzira; opet Razmak nastavlja. N ide na sledeću.", "3/4: Space pauses; Space again goes on. N goes to the next."),
    ("4/4: Esc zatvara i pamti mesto. Otvori opet: Enter nastavlja tamo gde si stao.", "4/4: Esc closes and keeps the place. Open it again: Enter goes on where you stopped."),
];

pub(crate) const RADIO_LESSON: [Pair; 4] = [
    (
        "1/4: Proveri mrežu: NET. Pa otkucaj RADIO, ili Programi › Hi Fi Sound Box › Radio.",
        "1/4: Check the network: NET. Then type RADIO, or Programs › Hi Fi Sound Box › Radio.",
    ),
    (
        "2/4: Izaberi stanicu strelicom i pritisni Enter. Pesma piše dole, uživo umesto dužine.",
        "2/4: Choose a station with the arrow and press Enter. The song is written below, live in place of the length.",
    ),
    (
        "3/4: Klikni ime na Traci: prozor nestaje, radio svira dalje. Točkić menja jačinu.",
        "3/4: Click the name on the Bar: the window goes, the radio plays on. The wheel sets the volume.",
    ),
    (
        "4/4: Nađi još: RADIO FIND <reč>, pa RADIO PLAY 1. Svoju dodaj sa RADIO ADD http://… <ime>.",
        "4/4: Find more: RADIO FIND <word>, then RADIO PLAY 1. Add your own with RADIO ADD http://… <name>.",
    ),
];

pub(crate) const EDIT_LESSON: [Pair; 4] = [
    (
        "1/4: SOUNDBOX START, pa recept Podkast: glas i muzika. Izaberi snimak glasa, pa muziku za podlogu.",
        "1/4: SOUNDBOX START, then the recipe A podcast: voice and music. Choose the voice, then the music under it.",
    ),
    (
        "2/4: Razmak pušta. Povuci mišem preko greške i pritisni Del; Ctrl+U vraća.",
        "2/4: Space plays. Drag over a mistake and press Del; Ctrl+U brings it back.",
    ),
    (
        "3/4: Sa desne strane klikni Manje šuma trake, slušaj, pomeri klizač, pa Primeni.",
        "3/4: On the right click Less tape hiss, listen, move the knob, then Apply.",
    ),
    (
        "4/4: Kartica Efekti, Podkast: jačina je kao u drugim emisijama. Ctrl+S čuva novi WAV.",
        "4/4: The tab Effects, Podcast: the loudness is that of other shows. Ctrl+S saves a new WAV.",
    ),
];

pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("Hi Fi Sound Box · priručnik (F2)", "Hi Fi Sound Box · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &MANUAL),
        (("Lekcija: prvi disk", "Lesson: a first disc"), &LESSON),
        (("Lekcija: radio", "Lesson: the radio"), &RADIO_LESSON),
        (("Lekcija: moja emisija", "Lesson: my own show"), &EDIT_LESSON),
    ],
};

pub fn manual() {
    println!("{}", tr("Hi Fi Sound Box · priručnik", "Hi Fi Sound Box · manual"));
    for (k, p) in MANUAL.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(p.0, p.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Lekcija: UCI SOUNDBOX. Pomoć: F1 u prozoru, HELP SOUNDBOX.",
            "A lesson: LEARN SOUNDBOX. Help: F1 in the window, HELP SOUNDBOX."
        )
    );
}

pub fn learn() {
    println!("{}", tr("Lekcija: prvi disk.", "Lesson: a first disc."));
    for p in LESSON.iter().chain(&RADIO_LESSON).chain(&EDIT_LESSON) {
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
