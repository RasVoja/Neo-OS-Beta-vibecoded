//! Production (steps 885, 886 and 888, first parts; round 91): Hi Fi
//! Sound Box's music making. A song has up to 16 tracks (drums, bass, melody,
//! chords); each has patterns of one bar, A to P, and an order of patterns
//! over up to 64 bars. The window has three views: the notes of a pattern
//! (steps for drums, a piano roll for the rest), the song's arrangement
//! with the automation of loudness, and the mixer.
//!
//! - `PRODUCTION [<file>]` (SR `PRODUKCIJA`) opens the window; `NEW <name>
//!   [120] [7/8] [D hijaz]`, `DEMO`, `LIST`, `SHOW <file>`, `PLAY <file>`,
//!   `SET <file> <change>`, `EXPORT <file> WAV|STEMS|MIDI|ALL`, `IMPORT
//!   <file.mid>`.
//! - A song is a text file (`.neosong`, `neo-studio.library`), so a power
//!   user edits it in Quill, compares it or writes it from a script.
//! - It plays as it is changed: the next step already has the new note.
//!
//! End user: `PRODUCTION DEMO`, Space, then click in the squares. Power
//! user: sevenths and ninths of the kolo and the čoček with their groups,
//! the hijaz scale, a WAV of every track and MIDI for any other program.
//!
//! Not here yet: audio clips, LV2, CLAP and VST3 (they need the Linux
//! box), DAWproject, MOD import, recording (889).
//!
//! Inspired by: FL Studio's steps and piano roll (Image-Line, 1997), LMMS
//! (2004), the pattern order of trackers (Ultimate Soundtracker, Amiga,
//! 1987).

use crate::gramwin::now_ms;
use crate::{present, tr, Shell, Txt, KEYBOARD, VOLUMES};
use core::fmt::Write;
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::{Canvas, Event, Window};
use neo_rt::println;
use neo_studio::render::{Play, Render};
use neo_studio::*;

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
const PICK: u32 = 0xC8DAEE;
const LINE: u32 = 0xD4D8DC;
const BEAT: u32 = 0x98A4B0;
const PLAYS: u32 = 0xE08020;
/// The colours of the tracks; the names stand beside them everywhere.
const COLOURS: [u32; 8] = [0xB85C38, 0x2F6FB0, 0x2E8B57, 0x7A5AA8, 0xA8842A, 0x2A8C96, 0xA84A78, 0x6A7A3A];
fn colour(t: usize) -> u32 {
    COLOURS[t % COLOURS.len()]
}

/// *Bass*, or *Track 7*.
fn track_name(t: usize) -> Txt {
    match TRACK_NAMES.get(t) {
        Some(n) => tr(n.0, n.1),
        None => {
            let mut l = tr("Traka ", "Track ");
            let _ = write!(l, "{}", t + 1);
            l
        }
    }
}
const RATE: u32 = 24_000;
const FOLDER: &str = "DH0:Music/";
/// The work that was not saved, kept when the window closes.
const KEPT: &str = "DH0:Music/unsaved.neosong";
/// A file on DH0: holds 4 MB: 40 seconds of stereo in a part.
const PART: usize = 40 * RATE as usize;

// One command at a time, on Neo DOS's one thread: the statics are its own.
static mut SONG: Song = Song::BLANK;
/// A second song: stems, a note to hear, a new pattern to compare.
static mut OTHER: Song = Song::BLANK;
static mut RENDER: Render = Render::NEW;
static mut SHEET: midi::Sheet = midi::Sheet::NEW;
static mut BACKS: [Back; UNDO] = [Back::NEW; UNDO];
const UNDO: usize = 30;

/// A step back: the song's head and the one track a change touches.
#[derive(Clone, Copy)]
struct Back {
    head: [u8; 6],
    tempo: u16,
    track: u8,
    old: Track,
}

impl Back {
    const NEW: Back = Back {
        head: [0; 6],
        tempo: 0,
        track: 0,
        old: Track { volume: 0, tone: 0, order: [0; BARS], points: [0; BARS], ..Track::NEW },
    };

    fn take(&mut self, s: &Song, track: usize) {
        self.head = [s.meter, s.root, s.scale, s.swing, s.master, s.count];
        (self.tempo, self.track) = (s.tempo, track as u8);
        self.old.clone_from(&s.tracks[track]);
    }
    fn give(&self, s: &mut Song) -> usize {
        [s.meter, s.root, s.scale, s.swing, s.master, s.count] = self.head;
        s.tempo = self.tempo;
        let t = self.track as usize % TRACKS;
        s.tracks[t].clone_from(&self.old);
        t
    }
}

fn song() -> &'static mut Song {
    unsafe { &mut *core::ptr::addr_of_mut!(SONG) }
}
fn other() -> &'static mut Song {
    unsafe { &mut *core::ptr::addr_of_mut!(OTHER) }
}
fn render() -> &'static mut Render {
    unsafe { &mut *core::ptr::addr_of_mut!(RENDER) }
}

/// Memory for a whole file, given back when it is dropped.
pub(crate) struct Big(pub(crate) &'static mut [u8]);

impl Big {
    pub(crate) fn new(bytes: usize) -> Option<Big> {
        let pages = bytes.div_ceil(4096);
        let h = neo_rt::share(pages as u64).ok()?;
        let p = neo_rt::map_device(h);
        let _ = neo_rt::close(h);
        Some(Big(unsafe { core::slice::from_raw_parts_mut(p.ok()?, pages * 4096) }))
    }
}

impl Drop for Big {
    fn drop(&mut self) {
        let _ = neo_rt::unmap(self.0.as_ptr());
    }
}

// ------------------------------------------------------------------- files

/// `kolo` is DH0:Music/kolo.neosong; a path or an ending of its own stays.
fn full(name: &str, ending: &str) -> Txt {
    let mut t = Txt::new();
    if !name.contains([':', '/']) {
        t.push(FOLDER);
    }
    t.push(name);
    let file = name.rsplit([':', '/']).next().unwrap_or(name);
    if !file.contains('.') {
        t.push(ending);
    }
    t
}

/// The path without its ending.
fn stem(path: &str) -> &str {
    let file = path.rfind([':', '/']).map_or(0, |i| i + 1);
    path[file..].rfind('.').map_or(path, |i| &path[..file + i])
}

fn is_midi(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case("mid") || e.eq_ignore_ascii_case("midi"))
}

/// Writes a file; the data stands in `b` from `NAME` on, `n` bytes.
pub(crate) const NAME: usize = 240;
pub(crate) fn write(shell: &Shell, path: &str, b: &mut Big, n: usize) -> bool {
    let Some((v, p)) = shell.resolve(path) else { return false };
    let from = NAME - p.len().min(NAME);
    b.0[from..NAME].copy_from_slice(&p.as_bytes()[..NAME - from]);
    neo_rt::put(VOLUMES[v].1, &b.0[from..NAME + n], NAME - from).is_ok()
}

fn save(shell: &Shell, path: &str, s: &Song) -> bool {
    let Some(mut b) = Big::new(256 * 1024) else { return false };
    text::write(s, &mut b.0[NAME..]).is_some_and(|n| write(shell, path, &mut b, n))
}

/// Reads a song or a MIDI file into `s`; what to say about it.
fn load(shell: &Shell, path: &str, s: &mut Song) -> Result<Txt, Txt> {
    let bad = |sr: &str, en: &str| {
        let mut t = tr(sr, en);
        t.push(" ");
        t.push(path);
        t
    };
    let f = shell
        .resolve(path)
        .and_then(|(v, p)| neo_rt::open(VOLUMES[v].1, p).ok())
        .ok_or_else(|| bad("Nema fajla", "There is no file"))?;
    let size = neo_rt::file_size(f).unwrap_or(0) as usize;
    let room = Big::new(size.clamp(1, 1 << 20));
    let mut n = 0;
    let Some(b) = room.filter(|b| size <= b.0.len()) else {
        let _ = neo_rt::close(f);
        return Err(bad("Prevelik fajl (najviše 1 MB):", "The file is too big (1 MB at most):"));
    };
    while n < size {
        match neo_rt::read(f, &mut b.0[n..size], n as u64) {
            Ok(k) if k > 0 => n += k,
            _ => break,
        }
    }
    let _ = neo_rt::close(f);
    if is_midi(path) {
        let sheet = unsafe { &mut *core::ptr::addr_of_mut!(SHEET) };
        let took = midi::read(&b.0[..n], s, sheet).ok_or_else(|| bad("Ovo nije MIDI fajl:", "Not a MIDI file:"))?;
        let mut t = Txt::new();
        let _ = write!(t, "{} {}", tr("Uzeto nota:", "Notes taken:").as_str(), took.notes);
        if took.left > 0 {
            let _ = write!(t, "; {} {}", tr("nije stalo:", "did not fit:").as_str(), took.left);
        }
        return Ok(t);
    }
    let words = core::str::from_utf8(&b.0[..n]).map_err(|_| bad("Ovo nije pesma:", "Not a song:"))?;
    match text::read(words, s) {
        Ok(()) => Ok(bad("Otvorena:", "Opened:")),
        Err(0) => Err(bad("Ovo nije pesma:", "Not a song:")),
        Err(l) => {
            let mut t = Txt::new();
            let _ = write!(t, "{} {}: {}", tr("Ne razumem red", "I do not understand line").as_str(), l, path);
            Err(t)
        }
    }
}

/// The songs and MIDI files of DH0:Music/, RAM: and a stick.
fn files(f: &mut impl FnMut(&str)) {
    let mut name = [0u8; 100];
    for vol in VOLUMES.iter().filter(|v| ["DH0", "RAM", "USB0"].contains(&v.0) && present(v.1)) {
        let mut i = 0;
        while let Ok(k) = neo_rt::list(vol.1, i, &mut name) {
            i += 1;
            let Ok(s) = core::str::from_utf8(&name[..k.min(name.len())]) else { continue };
            let ending = s.rsplit_once('.').map_or("", |(_, e)| e);
            let ours = ending.eq_ignore_ascii_case("neosong") || is_midi(s);
            if k <= name.len() && ours && (vol.0 != "DH0" || s.starts_with("Music/")) {
                let mut t = Txt::new();
                let _ = write!(t, "{}:{}", vol.0, s);
                f(t.as_str());
            }
        }
    }
}

/// A name nobody has: DH0:Music/song-1.neosong.
fn fresh_name(shell: &Shell) -> Txt {
    let mut t = Txt::new();
    for k in 1..1000 {
        t = Txt::new();
        let _ = write!(t, "{}{}{}.neosong", FOLDER, tr("pesma-", "song-").as_str(), k);
        if !exists(shell, t.as_str()) {
            break;
        }
    }
    t
}

// ------------------------------------------------------------------ export

/// The head of a stereo WAV of `frames` frames.
fn wav_head(frames: usize) -> [u8; 44] {
    let mut h = neo_wave::header(frames * 2);
    h[22] = 2;
    h[28..32].copy_from_slice(&(RATE * 4).to_le_bytes());
    h[32] = 4;
    h
}

/// `s` as WAV, in parts of 40 seconds; the files written, None when a
/// write failed.
fn wav(shell: &Shell, base: &str, s: &Song, say: &mut dyn FnMut(&str)) -> Option<usize> {
    let mut b = Big::new(NAME + 44 + PART * 4)?;
    let r = render();
    r.start(Play::Song(0), RATE);
    let mut piece = [[0i16; 2]; 512];
    let mut parts = 0;
    let more = s.ms() as usize * RATE as usize / 1000 > PART - 2 * RATE as usize;
    loop {
        let mut n = 0;
        while n < PART {
            let want = piece.len().min(PART - n);
            let got = r.make(s, &mut piece[..want]);
            for (k, [l, rr]) in piece[..got].iter().enumerate() {
                let at = NAME + 44 + 4 * (n + k);
                b.0[at..at + 2].copy_from_slice(&l.to_le_bytes());
                b.0[at + 2..at + 4].copy_from_slice(&rr.to_le_bytes());
            }
            n += got;
            if got < want {
                break;
            }
        }
        if n == 0 {
            return Some(parts);
        }
        parts += 1;
        b.0[NAME..NAME + 44].copy_from_slice(&wav_head(n));
        let mut path = Txt::new();
        path.push(base);
        if more {
            let _ = write!(path, "-{}", parts);
        }
        path.push(".wav");
        if !write(shell, path.as_str(), &mut b, 44 + 4 * n) {
            return None;
        }
        say(path.as_str());
        if n < PART {
            return Some(parts);
        }
    }
}

const STEMS: [Pair; MAIN] = [("bubnjevi", "drums"), ("bas", "bass"), ("melodija", "melody"), ("akordi", "chords")];

/// What `EXPORT` writes; false when something could not be written.
fn export(shell: &Shell, path: &str, s: &Song, what: &str, say: &mut dyn FnMut(&str)) -> bool {
    let base = stem(path);
    let all = what == "all";
    let mut ok = true;
    // The small one first; a full disk stops the rest.
    if all || what == "midi" {
        let mut name = Txt::new();
        name.push(base);
        name.push(".mid");
        let done = Big::new(1 << 20).is_some_and(|mut b| {
            midi::write(s, &mut b.0[NAME..]).is_some_and(|n| write(shell, name.as_str(), &mut b, n))
        });
        if done {
            say(name.as_str());
        }
        ok &= done;
    }
    if ok && (all || what == "wav") {
        ok &= wav(shell, base, s, say).is_some();
    }
    if ok && (all || what == "stems") {
        for t in 0..s.count() {
            if s.tracks[t].order.iter().all(|&p| p == NONE) || !ok {
                continue;
            }
            let o = other();
            o.clone_from(s);
            for (k, tr) in o.tracks.iter_mut().enumerate() {
                (tr.solo, tr.mute) = (false, k != t);
            }
            let mut name = Txt::new();
            let _ = match STEMS.get(t) {
                Some(n) => write!(name, "{}-{}", base, tr(n.0, n.1).as_str()),
                None => write!(name, "{}-{}{}", base, tr("traka", "track").as_str(), t + 1),
            };
            ok &= wav(shell, name.as_str(), o, say).is_some();
        }
    }
    ok
}

// ---------------------------------------------------------------- commands

pub(crate) fn no_disk() -> Txt {
    tr(
        "Nije sve upisano: disk je pun ili ga nema (INFO pokazuje mesto).",
        "Not everything was written: the disk is full or missing (INFO shows the room).",
    )
}

/// PRODUCTION / PRODUKCIJA.
pub fn command(shell: &mut Shell, arg: &str) {
    let (word, rest) = arg.split_once(' ').map_or((arg, ""), |(a, b)| (a, b.trim()));
    let is = |list: &[&str]| list.iter().any(|w| w.eq_ignore_ascii_case(word));
    let s = song();
    if is(&["new", "nova", "novo"]) {
        s.reset();
        let mut words = rest.split_whitespace();
        let name = words.next().map_or_else(|| fresh_name(shell), |w| full(w, ".neosong"));
        let mut key = Txt::new();
        for w in words {
            let mut l = Txt::new();
            let kind = if w.contains('/') {
                "meter"
            } else if w.starts_with(|c: char| c.is_ascii_digit()) {
                "tempo"
            } else {
                key.push(if key.as_str().is_empty() { "key " } else { " " });
                key.push(w);
                continue;
            };
            let _ = write!(l, "{} {}", kind, w);
            if !text::set(l.as_str(), s) {
                return println!("PRODUCTION NEW <name> [120] [7/8] [D hijaz]: ? {}", w);
            }
        }
        if !key.as_str().is_empty() && !text::set(key.as_str(), s) {
            return println!("PRODUCTION NEW <name> [120] [7/8] [D hijaz]: ? {}", &key.as_str()[4..]);
        }
        if !save(shell, name.as_str(), s) {
            return println!("{}", no_disk());
        }
        println!("{} {}", tr("Nova pesma:", "New song:"), name);
    } else if is(&["demo"]) {
        s.demo();
        let name = full("cocek", ".neosong");
        // A demo of yours that was changed stays as it is.
        let dirty = !exists(shell, name.as_str()) && !save(shell, name.as_str(), s);
        let mut said = Txt::new();
        said.push(tr("Čoček u 9/8, hidžaz od D. Razmak pušta.", "A čoček in 9/8, D hijaz. Space plays.").as_str());
        window(shell, name, dirty, said, false);
    } else if is(&["list", "lista"]) {
        let mut n = 0;
        files(&mut |f| {
            println!("  {}", f);
            n += 1;
        });
        if n == 0 {
            println!(
                "{}",
                tr("Još nema pesama; PRODUKCIJA DEMO pravi prvu.", "No songs yet; PRODUCTION DEMO makes one.")
            );
        }
    } else if is(&["show", "prikazi", "prikaži"]) && !rest.is_empty() {
        match load(shell, full(rest, ".neosong").as_str(), s) {
            Ok(_) => show(s),
            Err(t) => println!("{}", t),
        }
    } else if is(&["set", "postavi"]) && rest.contains(' ') {
        let (name, change) = rest.split_once(' ').unwrap_or((rest, ""));
        let name = full(name, ".neosong");
        let mut small = Txt::new();
        for c in change.trim().chars() {
            let _ = small.write_char(c.to_ascii_lowercase());
        }
        match load(shell, name.as_str(), s) {
            Ok(_) if is_midi(name.as_str()) => println!("PRODUCTION IMPORT {}", name),
            Ok(_) if !text::set(small.as_str(), s) => {
                println!("{} {}", tr("Ne razumem:", "I do not understand:"), change);
                println!("  PRODUCTION SET <file> tempo 150 | meter 7/8 | key D hijaz | swing 30");
                println!("  PRODUCTION SET <file> bass volume=70 pan=-20 echo=30 tone=60 mute");
                println!("  PRODUCTION SET <file> melody pattern A 0:4:62:100 4:4:63:100");
                println!("  PRODUCTION SET <file> melody order AABA | points 0=20 4=100");
            }
            Ok(_) if save(shell, name.as_str(), s) => println!("{} {}", tr("Upisano u", "Written to"), name),
            Ok(_) => println!("{}", no_disk()),
            Err(t) => println!("{}", t),
        }
    } else if is(&["export", "izvezi"]) && !rest.is_empty() {
        let (name, what) = rest.rsplit_once(' ').unwrap_or((rest, "wav"));
        let what = match () {
            _ if what.eq_ignore_ascii_case("stems") || what.eq_ignore_ascii_case("trake") => "stems",
            _ if what.eq_ignore_ascii_case("midi") => "midi",
            _ if what.eq_ignore_ascii_case("all") || what.eq_ignore_ascii_case("sve") => "all",
            _ if what.eq_ignore_ascii_case("wav") => "wav",
            _ => return println!("PRODUCTION EXPORT <file> WAV|STEMS|MIDI|ALL"),
        };
        let name = full(name, ".neosong");
        match load(shell, name.as_str(), s) {
            Ok(_) if s.bars() == 0 => println!("{}", tr("Pesma je prazna.", "The song is empty.")),
            Ok(_) => {
                let from = now_ms();
                if export(shell, name.as_str(), s, what, &mut |f| println!("  {}", f)) {
                    let took = now_ms() - from;
                    println!(
                        "{} {}.{} s {} {}.{} s.",
                        tr("Gotovo:", "Done:"),
                        s.ms() / 1000,
                        s.ms() / 100 % 10,
                        tr("muzike za", "of music in"),
                        took / 1000,
                        took / 100 % 10
                    );
                } else {
                    println!("{}", no_disk());
                }
            }
            Err(t) => println!("{}", t),
        }
    } else if is(&["import", "uvezi"]) && !rest.is_empty() {
        let from = full(rest, ".mid");
        s.reset();
        match load(shell, from.as_str(), s) {
            Ok(said) => {
                println!("{}", said);
                let to = opened(shell, from.as_str());
                if save(shell, to.as_str(), s) {
                    println!("{} {}", tr("Pesma je", "The song is"), to);
                } else {
                    println!("{}", no_disk());
                }
            }
            Err(t) => println!("{}", t),
        }
    } else if is(&["help", "pomoc", "pomoć", "?"]) || is(&["show", "set", "export", "import"]) {
        println!("PRODUCTION [<file>] | NEW <name> [120] [7/8] [D hijaz] | DEMO | LIST | SHOW <file>");
        println!("PRODUCTION PLAY <file> | SET <file> <change> | EXPORT <file> WAV|STEMS|MIDI|ALL | IMPORT <file.mid>");
    } else {
        let play = is(&["play", "pusti"]);
        let name = if play { rest } else { arg };
        if name.is_empty() {
            return again(shell, play);
        }
        let name = full(name, ".neosong");
        match load(shell, name.as_str(), s) {
            Ok(said) => window(shell, opened(shell, name.as_str()), is_midi(name.as_str()), said, play),
            Err(t) => println!("{}", t),
        }
    }
}

/// Where a song opened from `path` is kept. An imported MIDI file becomes a
/// song beside it, under a name nobody has: `tune`, `tune-2`...
fn opened(shell: &Shell, path: &str) -> Txt {
    let mut t = Txt::new();
    if !is_midi(path) {
        t.push(path);
        return t;
    }
    for k in 1..100 {
        t = Txt::new();
        t.push(stem(path));
        if k > 1 {
            let _ = write!(t, "-{}", k);
        }
        t.push(".neosong");
        if !exists(shell, t.as_str()) {
            break;
        }
    }
    t
}

pub(crate) fn exists(shell: &Shell, path: &str) -> bool {
    let h = shell.resolve(path).and_then(|(v, p)| neo_rt::open(VOLUMES[v].1, p).ok());
    h.inspect(|&h| {
        let _ = neo_rt::close(h);
    })
    .is_some()
}

/// Without a name: the last song, with its changes even if they were not
/// saved; the first time an empty one.
fn again(shell: &mut Shell, play: bool) {
    let s = song();
    let kept = Kept::read();
    let from = if kept.dirty { KEPT } else { kept.path.as_str() };
    if !from.is_empty() && load(shell, from, s).is_ok() {
        let said = if kept.dirty {
            tr("Ovde si stao; S čuva izmene.", "This is where you stopped; S saves the changes.")
        } else {
            tr("Ovde si stao.", "This is where you stopped.")
        };
        return window(shell, kept.path, kept.dirty, said, play);
    }
    s.reset();
    let said = tr(
        "Prazna pesma: klikni kvadratiće, Razmak pušta. PRODUKCIJA DEMO ima gotovu.",
        "An empty song: click the squares, Space plays. PRODUCTION DEMO has a ready one.",
    );
    window(shell, fresh_name(shell), false, said, false);
}

/// ENVARC:production: the song's file and whether its last changes stand
/// in unsaved.neosong.
struct Kept {
    path: Txt,
    dirty: bool,
}

impl Kept {
    fn read() -> Kept {
        let v = crate::var_text("production").unwrap_or("").trim();
        let (p, d) = v.split_once('|').unwrap_or((v, "0"));
        let mut path = Txt::new();
        path.push(p);
        Kept { path, dirty: d == "1" }
    }
}

fn show(s: &Song) {
    println!(
        "  {} BPM, {}, {} {}, {} {}, {}:{:02}",
        s.tempo,
        METERS[s.meter as usize].name,
        KEYS[s.root as usize],
        tr(SCALES[s.scale as usize].1 .0, SCALES[s.scale as usize].1 .1),
        s.bars(),
        tr("taktova", "bars"),
        s.ms() / 60_000,
        s.ms() / 1000 % 60
    );
    for (t, k) in s.tracks.iter().zip(0..s.count()) {
        let mut order = Txt::new();
        for &p in &t.order[..s.bars().min(BARS)] {
            let _ = order.write_char(if p == NONE { '-' } else { (b'A' + p) as char });
        }
        println!(
            "  {:9} {:12} {:3} % {} {}",
            track_name(k).as_str(),
            short(tr(SOUNDS[t.sound as usize].1 .0, SOUNDS[t.sound as usize].1 .1).as_str()),
            t.volume,
            order,
            if t.mute { "(M)" } else { "" }
        );
    }
}

// ------------------------------------------------------------------ window

#[derive(Clone, Copy, PartialEq)]
enum View {
    Notes,
    Song,
    Mixer,
}

struct Ed {
    view: View,
    /// The song's tracks, for the menu.
    count: usize,
    track: usize,
    /// The pattern being worked on, for each track.
    pattern: [u8; TRACKS],
    step: i32,
    /// The key under the cursor, for drums a voice.
    key: [u8; TRACKS],
    len: u8,
    vel: u8,
    bar: usize,
    knob: usize,
    dirty: bool,
    path: Txt,
    said: Txt,
    help: bool,
    manual: Option<usize>,
    files: Option<(usize, usize)>,
    /// How many songs stand in BACKS, and where the next one goes.
    undo: (usize, usize),
    // Playing: since when, how much was sent, and whether there is a card.
    playing: bool,
    start: u64,
    fed: u64,
    heard: bool,
    waits: bool,
    levels: [u8; TRACKS],
    now: Option<(usize, u8)>,
}

/// The rows a piano roll shows, and the size of its squares.
const ROWS: i32 = 24;
const RX: i32 = 100;
const RY: i32 = 52;
const RH: i32 = 288;
/// The buttons at the bottom.
const BY: i32 = 346;
const BUTTONS: [(Pair, u8, i32); 9] = [
    (("Pusti", "Play"), b' ', 70),
    (("Traka", "Track"), b'\t', 60),
    (("Patern", "Pattern"), b'n', 72),
    (("Zvuk", "Sound"), b'i', 56),
    (("Poništi", "Undo"), b'u', 72),
    (("Otvori", "Open"), b'o', 62),
    (("Sačuvaj", "Save"), b's', 72),
    (("Izvezi", "Export"), b'e', 66),
    (("Pomoć", "Help"), b'?', 60),
];
/// The words at the top that a click changes: the tabs and the song's.
const TOPS: [(i32, i32, u8); 7] = [
    (8, 70, b'1'),
    (82, 70, b'2'),
    (156, 70, b'3'),
    (238, 82, b't'),
    (324, 58, b'm'),
    (386, 146, b'k'),
    (536, 94, b'g'),
];
const KNOBS: [Pair; 4] = [("Jačina", "Volume"), ("Mesto", "Place"), ("Odjek", "Echo"), ("Ton", "Tone")];
/// A mixer strip's width, and where its knobs start.
fn strip_w(s: &Song) -> i32 {
    624 / s.count() as i32
}
/// Where a strip's sliders start and how long they are; with many tracks
/// the strips are narrow and the words short.
fn bar_x(sw: i32) -> i32 {
    if sw > 100 {
        10
    } else {
        4
    }
}
fn bar_w(sw: i32) -> i32 {
    sw - 6 - 2 * bar_x(sw)
}
const KY: i32 = 112;
const KH: i32 = 44;

fn button_x(k: usize) -> i32 {
    8 + BUTTONS[..k].iter().map(|b| b.2 + 4).sum::<i32>()
}

fn top_key(e: &Ed) -> i32 {
    // The cursor's key stays inside; the middle is kept in steps of a row.
    let k = e.key[e.track] as i32;
    let low = [0, 28, 55, 48].get(e.track).copied().unwrap_or(48);
    let top = low + ROWS - 1;
    if k > top {
        k
    } else if k < low {
        k + ROWS - 1
    } else {
        top
    }
}

fn steps_w(s: &Song) -> i32 {
    (W - RX - 10) / s.steps() as i32
}

/// True on the first step of a group (2+2+3).
fn beat(s: &Song, step: i32) -> bool {
    let mut at = 0;
    for &g in METERS[s.meter as usize].groups {
        if at == step {
            return true;
        }
        at += g as i32;
    }
    false
}

/// A name without its explanation: *hijaz (Phrygian dominant)*.
fn short(name: &str) -> &str {
    name.split(" (").next().unwrap_or(name)
}

fn mix(a: u32, b: u32, part: u32) -> u32 {
    let one = |sh: u32| (((a >> sh & 255) * (100 - part) + (b >> sh & 255) * part) / 100) << sh;
    one(16) | one(8) | one(0)
}

impl Ed {
    fn say(&mut self, sr: &str, en: &str) {
        self.said = tr(sr, en);
    }

    fn p(&self) -> u8 {
        self.pattern[self.track]
    }

    /// Before a change: the song as it was, for U.
    fn keep(&mut self, s: &Song) {
        let (n, at) = self.undo;
        unsafe { (&mut (*core::ptr::addr_of_mut!(BACKS)))[at].take(s, self.track) };
        self.undo = ((n + 1).min(UNDO), (at + 1) % UNDO);
        self.dirty = true;
        self.said = Txt::new();
    }

    /// What Space plays in this view.
    fn wanted(&self) -> Play {
        match self.view {
            View::Notes => Play::Loop { bar: self.bar, track: self.track, pattern: self.p() },
            _ => Play::Song(self.bar),
        }
    }

    fn play(&mut self, s: &Song) {
        if self.playing {
            self.playing = false;
            self.now = None;
            return;
        }
        if self.view != View::Notes && self.bar >= s.bars() {
            self.bar = 0;
            if s.bars() == 0 {
                return self.say(
                    "Pesma je prazna: u pogledu 2 Enter stavlja patern u takt.",
                    "The song is empty: in view 2 Enter puts a pattern in a bar.",
                );
            }
        }
        render().start(self.wanted(), RATE);
        (self.playing, self.start, self.fed) = (true, now_ms(), 0);
    }

    /// Sends sound a little ahead of the clock.
    fn feed(&mut self, s: &Song) {
        let mut frames = [[0i16; 2]; 2400];
        let mut bytes = [0u8; 4800];
        let r = render();
        while self.playing && self.fed < now_ms() - self.start + 300 {
            let n = r.make(s, &mut frames);
            for (k, [a, b]) in frames[..n].iter().enumerate() {
                let v = ((*a as i32 + *b as i32) / 2) as i16;
                bytes[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
            }
            if n == 0 {
                if self.fed <= now_ms() - self.start {
                    self.playing = false;
                    self.now = None;
                }
                return;
            }
            let asked = now_ms();
            let got = neo_rt::hardware(KEYBOARD, 40, &mut bytes[..2 * n]).unwrap_or(0);
            self.heard = bytes[..got.min(6)].starts_with(b"Played");
            self.levels = r.levels();
            self.fed += n as u64 / 24;
            // Too slow or a card that plays to the end before it answers:
            // the clock waits for the sound, never the other way round.
            let at = now_ms() - self.start;
            if at > self.fed {
                self.start += at - self.fed;
            }
            self.waits = now_ms() - asked >= n as u64 / 48;
            if self.waits {
                break;
            }
        }
    }

    /// One note at once, when nothing else plays.
    fn hear(&mut self, s: &Song) {
        if self.playing {
            return;
        }
        let o = other();
        o.reset();
        o.count = TRACKS as u8;
        o.master = s.master;
        o.tracks[self.track].sound = s.tracks[self.track].sound;
        o.tracks[self.track].order[0] = 0;
        o.tracks[self.track].patterns[0].put(Note { at: 0, len: 2, key: self.key[self.track], vel: self.vel });
        render().start(Play::Song(0), RATE);
        let mut frames = [[0i16; 2]; 2400];
        let mut bytes = [0u8; 4800 * 3];
        let mut n = 0;
        while n < 7200 {
            let got = render().make(o, &mut frames);
            for (k, f) in frames[..got].iter().enumerate() {
                bytes[2 * (n + k)..2 * (n + k) + 2].copy_from_slice(&f[0].to_le_bytes());
            }
            n += got;
            if got < frames.len() {
                break;
            }
        }
        let _ = neo_rt::hardware(KEYBOARD, 40, &mut bytes[..2 * n]);
    }

    /// Puts or takes away the note under the cursor.
    fn toggle(&mut self, s: &mut Song) {
        let (at, key) = (self.step as u8, self.key[self.track]);
        let p = self.p() as usize;
        self.keep(s);
        let len = if s.drums(self.track) { 1 } else { self.len };
        let pat = &mut s.tracks[self.track].patterns[p];
        if let Some(k) = pat.find(at, key) {
            pat.remove(k);
        } else if pat.put(Note { at, len, key, vel: self.vel }) {
            // A pattern in no bar yet stands in the first free one, so the
            // song is heard at once.
            let t = &mut s.tracks[self.track];
            if t.order.iter().all(|&o| o == NONE) {
                t.order[0] = p as u8;
            }
            self.hear(s);
        } else {
            self.say("Patern je pun (48 nota).", "The pattern is full (48 notes).");
        }
    }

    /// The keys that change the pattern, for all of its notes or the one
    /// under the cursor.
    fn change_note(&mut self, s: &mut Song, longer: i32, louder: i32) {
        let p = self.p() as usize;
        let pat = &s.tracks[self.track].patterns[p];
        if let Some(k) = pat.find(self.step as u8, self.key[self.track]) {
            let n = pat.notes()[k];
            (self.len, self.vel) = (n.len, n.vel);
            self.keep(s);
        }
        self.len = (self.len as i32 + longer).clamp(1, s.steps() as i32) as u8;
        self.vel = (self.vel as i32 + louder).clamp(10, 127) as u8;
        let (len, vel) = (self.len, self.vel);
        let one = s.drums(self.track);
        let pat = &mut s.tracks[self.track].patterns[p];
        if let Some(k) = pat.find(self.step as u8, self.key[self.track]) {
            let n = pat.notes()[k];
            pat.remove(k);
            pat.put(Note { len: if one { 1 } else { len }, vel, ..n });
            if louder != 0 {
                self.hear(s);
            }
        }
        self.said = Txt::new();
        let _ = write!(
            self.said,
            "{} {}, {} {}",
            tr("Dužina", "Length").as_str(),
            len,
            tr("jačina", "loudness").as_str(),
            vel
        );
    }

    /// An arrow: columns to the right, rows down.
    fn arrow(&mut self, s: &mut Song, dx: i32, dy: i32) {
        match self.view {
            View::Notes => {
                self.step = (self.step + dx).rem_euclid(s.steps() as i32);
                let k = self.key[self.track] as i32;
                self.key[self.track] = if s.drums(self.track) {
                    (k + dy).rem_euclid(DRUM_NAMES.len() as i32) as u8
                } else {
                    // The next key of the scale.
                    let mut k = k - dy;
                    while dy != 0 && (12..=108).contains(&k) && !s.fits(k as u8) {
                        k -= dy;
                    }
                    k.clamp(12, 108) as u8
                };
            }
            View::Song => {
                self.bar = (self.bar as i32 + dx).clamp(0, BARS as i32 - 1) as usize;
                self.track = (self.track as i32 + dy).rem_euclid(s.count() as i32) as usize;
            }
            View::Mixer => {
                self.track = (self.track as i32 + dx).rem_euclid(s.count() as i32) as usize;
                self.knob = (self.knob as i32 + dy).rem_euclid(KNOBS.len() as i32) as usize;
            }
        }
    }

    fn turn(&mut self, s: &mut Song, by: i32) {
        let old = knob(&s.tracks[self.track], self.knob);
        self.set_knob(s, self.knob, old + by);
    }

    fn set_knob(&mut self, s: &mut Song, k: usize, v: i32) {
        self.knob = k;
        self.keep(s);
        let t = &mut s.tracks[self.track];
        match k {
            0 => t.volume = v.clamp(0, 100) as u8,
            1 => t.pan = v.clamp(-50, 50) as i8,
            2 => t.echo = v.clamp(0, 100) as u8,
            _ => t.tone = v.clamp(0, 100) as u8,
        }
    }

    /// One of the letters, or its button; true when it was one.
    fn act(&mut self, shell: &Shell, s: &mut Song, k: u8) {
        let steps = s.steps() as i32;
        match k {
            b'1' => self.view = View::Notes,
            b'2' => self.view = View::Song,
            b'3' => self.view = View::Mixer,
            b' ' => self.play(s),
            b'\t' => self.track = (self.track + 1) % s.count(),
            b'?' => self.help = true,
            b'\r' | b'\n' => match self.view {
                View::Notes => self.toggle(s),
                View::Song => {
                    self.keep(s);
                    let p = self.p();
                    let o = &mut s.tracks[self.track].order[self.bar];
                    *o = if *o == p { NONE } else { p };
                }
                View::Mixer => {
                    self.keep(s);
                    s.tracks[self.track].mute ^= true;
                }
            },
            b'+' | b'=' | b'-' if self.view == View::Mixer => self.turn(s, if k == b'-' { -5 } else { 5 }),
            b'+' | b'=' | b'-' => self.change_note(s, 0, if k == b'-' { -10 } else { 10 }),
            b',' => self.change_note(s, -1, 0),
            b'.' => self.change_note(s, 1, 0),
            b'n' | b'b' => {
                let by = if k == b'n' { 1 } else { PATTERNS as u8 - 1 };
                self.pattern[self.track] = (self.p() + by) % PATTERNS as u8;
            }
            b'd' => {
                // The next empty pattern becomes a copy, to vary it.
                let t = &s.tracks[self.track];
                match t.patterns.iter().position(|p| p.notes().is_empty()) {
                    Some(to) => {
                        self.keep(s);
                        let t = &mut s.tracks[self.track];
                        t.patterns[to] = t.patterns[self.p() as usize];
                        self.pattern[self.track] = to as u8;
                        self.say("Kopija paterna: menjaj je slobodno.", "A copy of the pattern: change it freely.");
                    }
                    None => self.say("Svih 16 paterna je zauzeto.", "All 16 patterns are in use."),
                }
            }
            b'x' => {
                self.keep(s);
                let p = self.p() as usize;
                s.tracks[self.track].patterns[p].clear();
            }
            b'i' if self.track == DRUMS => self.say(
                "Bubnjevi imaju Ritam 8; ostale trake 7 zvukova.",
                "The drums have Ritam 8; the other tracks 7 sounds.",
            ),
            b'i' => {
                self.keep(s);
                // A track past the fourth may be a second drum machine, as
                // long as it has no notes that would change their meaning.
                let t = &mut s.tracks[self.track];
                let empty = self.track >= MAIN && t.patterns.iter().all(|p| p.notes().is_empty());
                let (was, n) = (t.sound, SOUNDS.len() as u8);
                t.sound = match (empty, was) {
                    (true, _) => (was + 1) % n,
                    (false, 0) => 0,
                    _ => was % (n - 1) + 1,
                };
                if (was == 0) != (t.sound == 0) {
                    self.key[self.track] = if t.sound == 0 { 0 } else { s.snap(62) };
                }
                let (sr, en) = SOUNDS[s.tracks[self.track].sound as usize].1;
                self.say(sr, en);
                self.hear(s);
            }
            b't' | b'T' => {
                self.keep(s);
                s.tempo = (s.tempo as i32 + if k == b't' { 5 } else { -5 }).clamp(40, 300) as u16;
            }
            b'm' => {
                self.keep(s);
                s.meter = (s.meter + 1) % METERS.len() as u8;
                self.step = self.step.min(s.steps() as i32 - 1);
            }
            b'k' => {
                self.keep(s);
                s.root = (s.root + 1) % 12;
            }
            b'l' => {
                self.keep(s);
                s.scale = (s.scale + 1) % SCALES.len() as u8;
            }
            b'g' => {
                self.keep(s);
                s.swing = if s.swing >= 60 { 0 } else { s.swing + 10 };
            }
            b'v' => {
                // The bar's loudness: a line goes from point to point.
                self.keep(s);
                let p = &mut s.tracks[self.track].points[self.bar];
                *p = match *p {
                    NONE => 100,
                    100 => 60,
                    60 => 25,
                    25 => 0,
                    _ => NONE,
                };
            }
            b'a' if s.count() < TRACKS => {
                self.keep(s);
                self.track = s.count();
                s.count = self.track as u8 + 1;
                let drums = s.drums(self.track);
                self.key[self.track] = if drums { 0 } else { s.snap(62) };
                self.say("Nova traka; I bira njen zvuk.", "A new track; I chooses its sound.");
            }
            b'a' => self.say("Pesma ima svih 16 traka.", "The song has all 16 tracks."),
            b'j' if s.count() > MAIN => {
                // The last one, emptied: U brings it back with its notes.
                let last = s.count() - 1;
                let was = core::mem::replace(&mut self.track, last);
                self.keep(s);
                let sound = s.tracks[last].sound;
                s.tracks[last].clone_from(&Track::NEW);
                s.tracks[last].sound = sound;
                s.count = last as u8;
                self.track = was.min(last - 1);
                self.say("Poslednja traka je sklonjena; U je vraća.", "The last track is gone; U brings it back.");
            }
            b'j' => self.say("Prve četiri trake ostaju.", "The first four tracks stay."),
            b'q' => {
                self.keep(s);
                s.tracks[self.track].mute ^= true;
            }
            b'w' => {
                self.keep(s);
                s.tracks[self.track].solo ^= true;
            }
            b'u' if self.undo.0 > 0 => {
                let at = (self.undo.1 + UNDO - 1) % UNDO;
                self.track = unsafe { (&(*core::ptr::addr_of!(BACKS)))[at].give(s) }.min(s.count() - 1);
                self.undo = (self.undo.0 - 1, at);
                self.dirty = true;
                self.step = self.step.min(steps.min(s.steps() as i32) - 1);
                self.say("Poništeno.", "Undone.");
            }
            b'u' => self.say("Nema šta da se poništi.", "There is nothing to undo."),
            b'o' => {
                let mut n = 0;
                files(&mut |_| n += 1);
                if n > 0 {
                    self.files = Some((0, n));
                } else {
                    self.say("Još nema sačuvanih pesama ni MIDI fajlova.", "No saved songs or MIDI files yet.");
                }
            }
            b's' => {
                if save(shell, self.path.as_str(), s) {
                    self.dirty = false;
                    self.said = tr("Sačuvano:", "Saved:");
                    self.said.push(" ");
                    self.said.push(self.path.as_str());
                } else {
                    self.said = no_disk();
                }
            }
            _ => {}
        }
        if self.playing {
            let now = self.wanted();
            if matches!(now, Play::Loop { .. }) && matches!(k, b'n' | b'b' | b'd' | b'\t') {
                render().change(now);
            }
        }
    }

    /// The export with its progress in the window.
    fn export(&mut self, shell: &Shell, s: &Song, win: &Window) {
        self.playing = false;
        self.now = None;
        if s.bars() == 0 {
            return self.say("Pesma je prazna.", "The song is empty.");
        }
        self.say("Izvozim WAV, trake i MIDI…", "Exporting WAV, the tracks and MIDI…");
        draw(&win.canvas, s, self);
        let _ = win.drawn();
        let mut n = 0;
        let mut path = Txt::new();
        path.push(self.path.as_str());
        let ok = export(shell, path.as_str(), s, "all", &mut |f| {
            n += 1;
            win.canvas.rect(8, H - 24, W - 16, 18, BACK);
            win.canvas.text(8, H - 22, f, 1, INK);
            let _ = win.drawn();
        });
        if ok {
            self.said = Txt::new();
            let _ = write!(
                self.said,
                "{} {} {} {}",
                tr("Gotovo:", "Done:").as_str(),
                n,
                tr("fajlova uz", "files beside").as_str(),
                self.path.as_str()
            );
        } else {
            self.said = no_disk();
        }
    }

    /// A click in the picture. `right` only moves the cursor there.
    fn click(&mut self, shell: &Shell, s: &mut Song, (x, y): (i32, i32), right: bool) -> Option<u8> {
        if y < 48 {
            return TOPS.iter().find(|t| (t.0..t.0 + t.1).contains(&x)).map(|t| t.2).filter(|_| !right);
        }
        if y >= BY {
            let k = (0..BUTTONS.len()).find(|&k| (button_x(k)..button_x(k) + BUTTONS[k].2).contains(&x))?;
            return Some(BUTTONS[k].1).filter(|_| y < BY + 22 && !right);
        }
        match self.view {
            View::Notes => {
                let row = (y - RY) / if s.drums(self.track) { RH / 8 } else { RH / ROWS };
                let rows = if s.drums(self.track) { 8 } else { ROWS };
                if y < RY || row >= rows {
                    return None;
                }
                let key = if s.drums(self.track) { row } else { top_key(self) - row };
                self.key[self.track] = key.clamp(0, 108) as u8;
                let step = (x - RX).div_euclid(steps_w(s));
                if !(0..s.steps() as i32).contains(&step) {
                    // A click on a key's name plays it.
                    self.hear(s);
                    return None;
                }
                // Inside a long note: its start.
                let pat = &s.tracks[self.track].patterns[self.p() as usize];
                self.step = pat
                    .notes()
                    .iter()
                    .find(|n| n.key as i32 == key && (n.at as i32..(n.at + n.len) as i32).contains(&step))
                    .map_or(step, |n| n.at as i32);
                if !right {
                    self.act(shell, s, b'\r');
                }
            }
            View::Song => {
                let (bar, row) = ((x - SX).div_euclid(CELL), (y - SY).div_euclid(row_h(s)));
                if !(0..s.count() as i32).contains(&row) {
                    let more = (322..344).contains(&y) && !right;
                    return [b'a', b'j']
                        .into_iter()
                        .zip(MORE)
                        .find(|(_, x0)| more && (*x0..x0 + 92).contains(&x))
                        .map(|b| b.0);
                }
                self.track = row as usize;
                if (0..SHOWN as i32).contains(&bar) {
                    self.bar = first_bar(self) + bar as usize;
                    if !right {
                        // The lower part of a square is its loudness.
                        let (h, two) = (row_h(s), s.count() <= 8);
                        let low = two && (y - SY) - row * h >= h * 3 / 5;
                        self.act(shell, s, if low { b'v' } else { b'\r' });
                    }
                }
            }
            View::Mixer => {
                let sw = strip_w(s);
                let t = (x - 8).div_euclid(sw);
                if !(0..s.count() as i32).contains(&t) {
                    return None;
                }
                self.track = t as usize;
                let (x, k) = (x - 8 - t * sw, (y - KY).div_euclid(KH));
                if right {
                    return None;
                }
                if (0..KNOBS.len() as i32).contains(&k) {
                    let part = ((x - bar_x(sw)) * 100 / bar_w(sw)).clamp(0, 100);
                    // The middle holds the pan, so it is easy to find again.
                    let v = if k == 1 { part - 50 } else { part };
                    self.set_knob(s, k as usize, if k == 1 && v.abs() < 5 { 0 } else { v });
                } else if (290..316).contains(&y) {
                    return Some(if x < sw / 2 { b'q' } else { b'w' });
                } else if (70..KY).contains(&y) {
                    return Some(b'i');
                }
            }
        }
        None
    }
}

fn knob(t: &Track, k: usize) -> i32 {
    match k {
        0 => t.volume as i32,
        1 => t.pan as i32,
        2 => t.echo as i32,
        _ => t.tone as i32,
    }
}

// The arrangement: bars across, tracks down.
const SHOWN: usize = 16;
const SX: i32 = 86;
const CELL: i32 = 33;
const SY: i32 = 76;
const ROW: i32 = 62;
/// *+ Track* and *- Track* under the arrangement.
const MORE: [i32; 2] = [440, 538];

fn row_h(s: &Song) -> i32 {
    4 * ROW / s.count() as i32
}

fn first_bar(e: &Ed) -> usize {
    e.bar / 8 * 8 - if e.bar >= BARS - 8 { 8 } else { 0 }
}

fn draw(c: &Canvas, s: &Song, e: &Ed) {
    c.rect(0, 0, W, H, BACK);
    let mut t = tr("Produkcija · ", "Production · ");
    t.push(e.path.as_str());
    t.push(if e.dirty { " *" } else { "" });
    c.text(8, 6, t.as_str(), 1, ACCENT);
    let mut info = [Txt::new(), Txt::new(), Txt::new(), Txt::new(), Txt::new(), Txt::new(), Txt::new()];
    info[0] = tr("1 Note", "1 Notes");
    info[1] = tr("2 Pesma", "2 Song");
    info[2] = tr("3 Mikser", "3 Mixer");
    let _ = write!(info[3], "T {} BPM", s.tempo);
    let _ = write!(info[4], "M {}", METERS[s.meter as usize].name);
    let scale = SCALES[s.scale as usize].1;
    let _ = write!(info[5], "K {} L {}", KEYS[s.root as usize], short(tr(scale.0, scale.1).as_str()));
    let _ = write!(info[6], "G {} {}", tr("sving", "swing").as_str(), s.swing);
    for (k, (x, w, _)) in TOPS.iter().enumerate() {
        let on = k == e.view as usize;
        c.rect(*x, 24, *w, 20, if on { ACCENT } else { PANEL });
        c.frame(*x, 24, *w, 20, ACCENT);
        c.text(x + 5, 27, info[k].as_str(), 1, if on { PANEL } else { INK });
    }
    match e.view {
        View::Notes => draw_notes(c, s, e),
        View::Song => draw_song(c, s, e),
        View::Mixer => draw_mixer(c, s, e),
    }
    for (k, ((sr, en), _, w)) in BUTTONS.iter().enumerate() {
        let x = button_x(k);
        let word = if k == 0 && e.playing { tr("Stani", "Stop") } else { tr(sr, en) };
        let off = k == 4 && e.undo.0 == 0 || k == 3 && e.track == DRUMS;
        c.rect(x, BY, *w, 22, if k == 0 && e.playing { PICK } else { PANEL });
        c.frame(x, BY, *w, 22, ACCENT);
        c.text(x + 6, BY + 4, word.as_str(), 1, if off { MUTED } else { INK });
    }
    if e.playing && !e.heard {
        c.text(
            8,
            H - 22,
            tr("Nema zvučne karte: pesma ide bez zvuka (SOUND).", "No sound card: the song runs silently (SOUND).")
                .as_str(),
            1,
            INK,
        );
    } else if e.said.as_str().is_empty() {
        let foot = match e.view {
            View::Notes => tr(
                "Klik ili Enter: nota · , . dužina · + - jačina · N patern · D kopija",
                "Click or Enter: a note · , . length · + - loudness · N pattern · D copy",
            ),
            View::Song => tr(
                "Klik ili Enter: patern u takt · V jačina takta · N drugi patern",
                "Click or Enter: the pattern in a bar · V the bar's loudness · N another",
            ),
            View::Mixer => tr(
                "Klik na klizač ili + - · strelice biraju · Q bez trake · W samo ona",
                "Click a slider or + - · the arrows choose · Q mute · W solo",
            ),
        };
        c.text(8, H - 22, foot.as_str(), 1, MUTED);
    } else {
        c.text(8, H - 22, e.said.as_str(), 1, INK);
    }
}

fn track_line(s: &Song, e: &Ed, t: usize) -> Txt {
    let tk = &s.tracks[t];
    let mut l = track_name(t);
    let _ = write!(l, " {} · ", (b'A' + e.pattern[t]) as char);
    let sound = SOUNDS[tk.sound as usize].1;
    l.push(tr(sound.0, sound.1).as_str());
    l
}

fn draw_notes(c: &Canvas, s: &Song, e: &Ed) {
    let (steps, sw) = (s.steps() as i32, steps_w(s));
    let drums = s.drums(e.track);
    let (rows, rh) = if drums { (8, RH / 8) } else { (ROWS, RH / ROWS) };
    let top = top_key(e);
    let colour = colour(e.track);
    for r in 0..rows {
        let y = RY + r * rh;
        let key = (top - r).max(0) as u8;
        let cursor = if drums { r } else { top - r } == e.key[e.track] as i32;
        let fits = drums || s.fits(key);
        c.rect(RX, y, steps * sw, rh, if fits { PANEL } else { mix(PANEL, MUTED, 14) });
        c.rect(8, y, RX - 10, rh - 1, if cursor { PICK } else { PANEL });
        let mut b = [0u8; 5];
        if drums {
            c.text(12, y + rh / 2 - 8, tr(DRUM_NAMES[r as usize].0, DRUM_NAMES[r as usize].1).as_str(), 1, INK);
        } else if cursor || key as i32 % 12 == s.root as i32 {
            // A row is 12 high and a letter 16: the names of the root keys
            // and the cursor's stand, over their neighbours' empty ends.
            c.text(12, y - 2, key_name(key, &mut b), 1, if cursor { ACCENT } else { INK });
        }
        c.rect(RX, y, steps * sw, 1, LINE);
    }
    for k in 0..=steps {
        c.rect(RX + k * sw, RY, if beat(s, k) { 2 } else { 1 }, rows * rh, if beat(s, k) { BEAT } else { LINE });
    }
    if let Some((_, at)) = e.now {
        c.rect(RX + at as i32 * sw + 2, RY, sw - 3, rows * rh, mix(PANEL, PLAYS, 25));
    }
    let pat = &s.tracks[e.track].patterns[e.p() as usize];
    for n in pat.notes() {
        let r = if drums { n.key as i32 } else { top - n.key as i32 };
        if !(0..rows).contains(&r) {
            continue;
        }
        let len = (n.len as i32).min(steps - n.at as i32).max(1);
        let (x, y) = (RX + n.at as i32 * sw, RY + r * rh);
        c.rect(x + 2, y + 1, len * sw - 3, rh - 2, mix(PANEL, colour, 30 + n.vel as u32 * 70 / 127));
        c.frame(x + 2, y + 1, len * sw - 3, rh - 2, colour);
    }
    let r = if drums { e.key[e.track] as i32 } else { top - e.key[e.track] as i32 };
    let (x, y) = (RX + e.step * sw, RY + r * rh);
    c.frame(x, y - 1, sw + 1, rh + 2, INK);
    c.frame(x + 1, y, sw - 1, rh, INK);
    let l = track_line(s, e, e.track);
    let wide = l.as_str().chars().count() as i32 * 8 + 12;
    c.rect(W - 8 - wide, 3, wide, 19, PANEL);
    c.rect(W - 8 - wide, 3, 5, 19, colour);
    c.text(W - wide, 5, l.as_str(), 1, INK);
}

fn draw_song(c: &Canvas, s: &Song, e: &Ed) {
    let first = first_bar(e);
    for b in 0..SHOWN {
        let mut t = Txt::new();
        let _ = write!(t, "{}", first + b + 1);
        let now = e.now.is_some_and(|n| n.0 == first + b);
        c.text(SX + b as i32 * CELL + 6, SY - 18, t.as_str(), 1, if now { PLAYS } else { MUTED });
    }
    let row = row_h(s);
    // Of each row: the letter above, the loudness below; in low ones
    // together. The gap is thinner too.
    let gap = if row > 30 { 6 } else { 2 };
    let (h, rise) = (row - gap, if row > 40 { 18 } else { (row - gap) / 2 });
    for (t, tk) in s.tracks.iter().enumerate().take(s.count()) {
        let y = SY + t as i32 * row;
        let on = t == e.track;
        c.rect(8, y, SX - 12, h, if on { PICK } else { PANEL });
        c.rect(8, y, 4, h, colour(t));
        let top = if row > 30 { 4 } else { (h - 16) / 2 };
        let quiet = !s.heard(t);
        let name = track_name(t);
        c.text(16, y + top, name.as_str(), 1, if quiet && row <= 56 { MUTED } else { INK });
        if row > 40 {
            let mut p = Txt::new();
            let _ = write!(p, "{} {}", tr("pat.", "pat.").as_str(), (b'A' + e.pattern[t]) as char);
            c.text(16, y + 20, p.as_str(), 1, MUTED);
        }
        if quiet && row > 56 {
            c.text(16, y + 36, tr("tiho", "quiet").as_str(), 1, MUTED);
        }
        for b in 0..SHOWN {
            let bar = first + b;
            let x = SX + b as i32 * CELL;
            let p = tk.order[bar];
            let fill = if p == NONE { PANEL } else { mix(PANEL, colour(t), 35) };
            c.rect(x, y, CELL - 3, h, fill);
            // The loudness line, dots where the points are.
            for k in 0..CELL - 3 {
                let v = tk.drive(bar, k as f32 / CELL as f32);
                let ly = y + h - 3 - (v * rise as f32) as i32;
                c.rect(x + k, ly, 1, 2, colour(t));
            }
            if p != NONE {
                let b = [b'A' + p];
                c.text(x + 11, y + top, core::str::from_utf8(&b).unwrap_or(""), 1, INK);
            }
            if tk.points[bar] != NONE {
                c.disc(x + 3, y + h - 2 - tk.points[bar] as i32 * rise / 100, 3, INK);
            }
            if on && bar == e.bar {
                c.frame(x - 1, y - 1, CELL - 1, h + 2, INK);
                c.frame(x, y, CELL - 3, h, INK);
            }
        }
    }
    if let Some((bar, at)) = e.now.filter(|n| (first..first + SHOWN).contains(&n.0)) {
        let x = SX + (bar - first) as i32 * CELL + at as i32 * (CELL - 3) / s.steps() as i32;
        c.rect(x, SY - 2, 2, 4 * ROW, PLAYS);
    }
    let mut t = Txt::new();
    let _ = write!(
        t,
        "{} {}, {}:{:02} · {} {}",
        s.bars(),
        tr("taktova", "bars").as_str(),
        s.ms() / 60_000,
        s.ms() / 1000 % 60,
        tr("od takta", "from bar").as_str(),
        e.bar + 1
    );
    c.text(SX, 326, t.as_str(), 1, INK);
    let can = [s.count() < TRACKS, s.count() > MAIN];
    for ((x, word), can) in MORE.iter().zip([tr("A + Traka", "A + Track"), tr("J - Traka", "J - Track")]).zip(can) {
        c.rect(*x, 322, 92, 20, PANEL);
        c.frame(*x, 322, 92, 20, LINE);
        c.text(x + 8, 324, word.as_str(), 1, if can { INK } else { MUTED });
    }
}

fn draw_mixer(c: &Canvas, s: &Song, e: &Ed) {
    let sw = strip_w(s);
    let (wide, bx) = (sw > 100, bar_x(sw));
    let w = bar_w(sw);
    // What fits in a narrow strip, with an edge.
    let letters = ((sw - 10) / 8).max(1) as usize;
    for (t, tk) in s.tracks.iter().enumerate().take(s.count()) {
        let x = 8 + t as i32 * sw;
        c.rect(x, 52, sw - 6, 286, PANEL);
        c.frame(x, 52, sw - 6, 286, if t == e.track { ACCENT } else { LINE });
        c.rect(x, 52, sw - 6, 4, colour(t));
        let name = track_name(t);
        let mut slim = Txt::new();
        match TRACK_NAMES.get(t) {
            Some(_) => slim.push(name.as_str()),
            None => drop(write!(slim, "{}", t + 1)),
        }
        c.text(x + bx, 60, cut(if wide { name.as_str() } else { slim.as_str() }, letters), 1, INK);
        let sound = SOUNDS[tk.sound as usize].1;
        c.text(x + bx, 80, cut(tr(sound.0, sound.1).as_str(), letters), 1, MUTED);
        for (k, (sr, en)) in KNOBS.iter().enumerate() {
            let y = KY + k as i32 * KH;
            let v = knob(tk, k);
            let on = t == e.track && k == e.knob;
            let mut l = tr(sr, en);
            if !wide {
                // J80 M-20 O30 T100: the foot has the whole word.
                let first = cut(tr(sr, en).as_str(), 1).as_bytes().first().copied().unwrap_or(b' ');
                l = Txt::new();
                let _ = write!(l, "{}{}", first as char, if k == 1 { v * 2 } else { v });
            } else if k == 1 && v != 0 {
                let _ = write!(l, " {} {}", if v < 0 { tr("L", "L") } else { tr("D", "R") }.as_str(), v.abs() * 2);
            } else if k == 1 {
                l.push(tr(" sredina", " middle").as_str());
            } else {
                let _ = write!(l, " {}", v);
            }
            c.text(x + bx, y, l.as_str(), 1, if on { ACCENT } else { INK });
            let part = if k == 1 { v + 50 } else { v };
            c.rect(x + bx, y + 22, w, 4, LINE);
            if k == 1 {
                c.rect(x + bx + w / 2, y + 18, 1, 12, BEAT);
            } else {
                c.rect(x + bx, y + 22, w * part / 100, 4, colour(t));
            }
            c.rect(x + bx - 4 + w * part / 100, y + 17, 8, 14, if on { ACCENT } else { MUTED });
        }
        let each = (sw - 10) / 2;
        for (k, (word, on)) in [(tr("Q tiho", "Q mute"), tk.mute), (tr("W solo", "W solo"), tk.solo)].iter().enumerate()
        {
            let bx = x + 2 + k as i32 * each;
            c.rect(bx, 290, each - 2, 22, if *on { PLAYS } else { BACK });
            c.frame(bx, 290, each - 2, 22, MUTED);
            let n = ((each - 6) / 8).max(1) as usize;
            c.text(bx + 4, 294, cut(word.as_str(), if n >= 6 { 6 } else { 1 }), 1, INK);
        }
        let v = if e.playing { e.levels[t] as i32 } else { 0 };
        c.rect(x + bx, 322, w, 6, LINE);
        c.rect(x + bx, 322, (w) * v.min(100) / 100, 6, if v > 90 { PLAYS } else { colour(t) });
    }
}

/// The first `n` letters.
fn cut(t: &str, n: usize) -> &str {
    t.char_indices().nth(n).map_or(t, |(at, _)| &t[..at])
}

fn draw_files(c: &Canvas, sel: usize, n: usize) {
    c.rect(60, 30, W - 120, H - 70, PANEL);
    c.frame(60, 30, W - 120, H - 70, ACCENT);
    let title = tr("Pesme i MIDI fajlovi (Enter otvara, Esc nazad)", "Songs and MIDI files (Enter opens, Esc back)");
    c.text(72, 38, title.as_str(), 1, ACCENT);
    let first = sel.saturating_sub(16);
    let mut k = 0;
    files(&mut |f| {
        if (first..first + 17).contains(&k) {
            let y = 60 + (k - first) as i32 * 16;
            if k == sel {
                c.rect(68, y - 1, W - 136, 16, PICK);
            }
            c.text(72, y, f, 1, INK);
        }
        k += 1;
    });
    let mut t = Txt::new();
    let _ = write!(t, "{} / {}", sel + 1, n);
    c.text(W - 140, 38, t.as_str(), 1, MUTED);
}

type Pair = (&'static str, &'static str);

const HELP: [Pair; 16] = [
    ("Produkcija: pravi svoju muziku", "Production: make your own music"),
    (
        "Razmak pušta i staje. U Notama se patern vrti u krug.",
        "Space plays and stops. In Notes the pattern goes round.",
    ),
    ("1 note, 2 pesma, 3 mikser. Tab: sledeća traka.", "1 the notes, 2 the song, 3 the mixer. Tab: the next track."),
    ("Note: klik ili Enter stavlja notu, opet je skida.", "Notes: a click or Enter puts a note, again takes it away."),
    (
        ", i . dužina note, + i - jačina, strelice idu po lestvici.",
        ", and . a note's length, + and - loudness, arrows the scale.",
    ),
    (
        "N i B sledeći i prethodni patern (A do P), D kopija, X prazan.",
        "N and B next and previous pattern (A to P), D copy, X empty.",
    ),
    (
        "Pesma: Enter stavlja patern u takt; V jačina od takta.",
        "Song: Enter puts the pattern in a bar; V its loudness.",
    ),
    (
        "Mikser: jačina, levo-desno, odjek, ton; Q tiho, W samo ona.",
        "Mixer: volume, left-right, echo, tone; Q mute, W solo.",
    ),
    (
        "I zvuk, A nova traka (do 16), J skida. T tempo, M takt, G sving.",
        "I sound, A new track (to 16), J off. T tempo, M meter, G swing.",
    ),
    (
        "K osnovni ton, L lestvica (hidžaz i druge); siva polja su van nje.",
        "K the root, L the scale (hijaz and more); grey is outside it.",
    ),
    ("U poništava (30 koraka). S čuva, O otvara i MIDI.", "U undoes (30 steps). S saves, O opens, MIDI too."),
    (
        "E izvozi: WAV, svaku traku posebno i MIDI, pored pesme.",
        "E exports: WAV, every track on its own and MIDI, by the song.",
    ),
    ("Esc zatvara; i nesačuvano te čeka sledeći put.", "Esc closes; even what you did not save waits for you."),
    (
        "Isto bez prozora: PRODUKCIJA NEW, SET, EXPORT, IMPORT.",
        "The same without a window: PRODUCTION NEW, SET, EXPORT, IMPORT.",
    ),
    ("Neo BASIC: PRODUCTION \"PLAY cocek\".", "Neo BASIC: PRODUCTION \"PLAY cocek\"."),
    ("F2: priručnik. Bilo koji taster zatvara pomoć.", "F2: the manual. Any key closes the help."),
];

fn menu(e: &Ed) -> ([Entry<'static>; 14], [&'static [u8]; 14]) {
    let serbian = crate::dos_lang() >= 2;
    let w = |a: &'static str, b: &'static str| if serbian { a } else { b };
    let put = match e.view {
        View::Notes => w("Stavi ili skini notu", "Put or take the note"),
        View::Song => w("Patern u takt", "The pattern in the bar"),
        View::Mixer => w("Traka tiho", "Mute the track"),
    };
    (
        [
            Entry::new(if e.playing { w("Stani", "Stop") } else { w("Pusti", "Play") }, w("Razmak", "Space")),
            Entry::new(put, "Enter").then_line(),
            Entry::new(w("Sledeći patern", "Next pattern"), "N"),
            Entry::new(w("Kopija paterna", "Copy of the pattern"), "D"),
            Entry::new(w("Isprazni patern", "Empty the pattern"), "X"),
            Entry::new(w("Zvuk trake", "The track's sound"), "I").when(e.track != DRUMS),
            Entry::new(w("Nova traka", "New track"), "A").when(e.count < TRACKS),
            Entry::new(w("Skloni poslednju traku", "Take the last track off"), "J").when(e.count > MAIN),
            Entry::new(w("Jačina takta", "The bar's loudness"), "V").when(e.view == View::Song).then_line(),
            Entry::new(w("Poništi", "Undo"), "U").when(e.undo.0 > 0),
            Entry::new(w("Otvori pesmu ili MIDI", "Open a song or MIDI"), "O"),
            Entry::new(w("Sačuvaj", "Save"), "S"),
            Entry::new(w("Izvezi WAV, trake, MIDI", "Export WAV, tracks, MIDI"), "E").then_line(),
            Entry::new(w("Podešavanja zvuka", "Sound settings"), "Win+,"),
        ],
        [b" ", b"\r", b"n", b"d", b"x", b"i", b"a", b"j", b"v", b"u", b"o", b"s", b"e", SETTINGS],
    )
}
/// Prefs › Sound.
const SETTINGS: &[u8] = &[0, 1];

fn window(shell: &mut Shell, path: Txt, dirty: bool, said: Txt, play: bool) {
    let room = crate::boxwin::Room::Make;
    crate::boxwin::around(shell, room, |s| window_in(s, path, dirty, said, play));
}

fn window_in(shell: &mut Shell, path: Txt, dirty: bool, said: Txt, play: bool) {
    let s = song();
    crate::drawer::close_window();
    let Ok(win) = Window::open("NeoMusic", W, H) else {
        println!("{}", said);
        show(s);
        println!("{}", tr("Prozor treba radni sto.", "The window needs the desk."));
        return;
    };
    println!("{} {}", tr("Produkcija:", "Production:"), path);
    let mut e = Ed {
        view: if play { View::Song } else { View::Notes },
        count: s.count(),
        track: DRUMS,
        pattern: [0; TRACKS],
        step: 0,
        key: core::array::from_fn(|t| if s.drums(t) { 0 } else { s.snap(if t == BASS { 38 } else { 62 }) }),
        len: 2,
        vel: 100,
        bar: 0,
        knob: 0,
        dirty,
        path,
        said,
        help: false,
        manual: None,
        files: None,
        undo: (0, 0),
        playing: false,
        start: 0,
        fed: 0,
        heard: true,
        waits: false,
        levels: [0; TRACKS],
        now: None,
    };
    if play {
        e.play(s);
    }
    let mut ctx = crate::ctxrun::Ctx::new();
    let mut esc = 0u8;
    let mut redraw = true;
    'run: loop {
        e.count = s.count();
        while let Some(ev) = ctx.next(&win) {
            let (entries, keys) = menu(&e);
            redraw = true;
            if ctx.take(&ev, &entries, &keys) {
                continue;
            }
            let over = e.help || e.manual.is_some() || e.files.is_some();
            let mut do_key = None;
            match ev {
                Event::Quit => break 'run,
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(b'O') if esc == 1 => esc = 3,
                Event::Key(b'0'..=b'9' | b';') if esc == 2 => {}
                Event::Key(k) if esc >= 2 => {
                    let f = esc == 3;
                    esc = 0;
                    let (dx, dy) = match k {
                        b'A' => (0, -1),
                        b'B' => (0, 1),
                        b'C' => (1, 0),
                        b'D' => (-1, 0),
                        _ => (0, 0),
                    };
                    if f && k == b'Q' {
                        e.manual = if e.manual.is_some() { None } else { Some(0) };
                    } else if let Some(top) = e.manual {
                        e.manual = Some((top as i32 + dy).max(0) as usize);
                    } else if f && k == b'P' {
                        e.help = !e.help;
                    } else if e.help {
                        e.help = false;
                    } else if let Some((sel, n)) = e.files {
                        e.files = Some(((sel as i32 + dy).clamp(0, n as i32 - 1) as usize, n));
                    } else if (dx, dy) != (0, 0) {
                        e.said = Txt::new();
                        e.arrow(s, dx, dy);
                    }
                }
                Event::Key(b' ') if e.manual.is_some() => e.manual = e.manual.map(|t| t + crate::manview::page(H)),
                Event::Key(k) => {
                    esc = 0;
                    if e.manual.is_some() || e.help {
                        (e.manual, e.help) = (None, false);
                    } else if e.files.is_none() || k == b'\r' {
                        do_key = Some(k);
                    }
                }
                Event::Wheel(by) if e.manual.is_some() => {
                    e.manual = e.manual.map(|t| (t as i64 - by * 3).max(0) as usize);
                }
                Event::Wheel(by) if !over => {
                    let by = by.signum() as i32;
                    match e.view {
                        View::Mixer => e.turn(s, 5 * by),
                        View::Song => e.arrow(s, -by, 0),
                        View::Notes => e.arrow(s, 0, -by),
                    }
                }
                Event::Click { y, buttons, .. } if e.files.is_some() && buttons & 1 != 0 => {
                    let (sel, n) = e.files.unwrap_or((0, 0));
                    let k = sel.saturating_sub(16) as i32 + (y - 60).div_euclid(16);
                    if y >= 60 && k < n as i32 && y < 60 + 17 * 16 {
                        e.files = Some((k as usize, n));
                        do_key = Some(b'\r');
                    } else {
                        e.files = None;
                    }
                }
                Event::Click { .. } if over => (e.manual, e.help, e.files) = (None, false, None),
                Event::Click { x, y, buttons } => {
                    let right = buttons & 2 != 0;
                    e.said = Txt::new();
                    do_key = e.click(shell, s, (x, y), right);
                    if right {
                        ctx.open((x, y), &menu(&e).0, (W, H));
                    }
                }
                _ => {}
            }
            let Some(k) = do_key else { continue };
            // Capitals are the letters; only Shift+T is a key of its own.
            let k = if k == b'T' { k } else { k.to_ascii_lowercase() };
            if let Some((sel, _)) = e.files.take() {
                let mut name = Txt::new();
                let mut n = 0;
                files(&mut |f| {
                    if n == sel {
                        name.push(f);
                    }
                    n += 1;
                });
                // The song on the table waits in the second one.
                other().clone_from(s);
                e.playing = false;
                e.now = None;
                match load(shell, name.as_str(), s) {
                    Ok(t) => {
                        e.said = t;
                        e.path = opened(shell, name.as_str());
                        e.dirty = is_midi(name.as_str());
                        (e.undo, e.bar, e.step) = ((0, 0), 0, 0);
                        (e.pattern, e.track) = ([0; TRACKS], DRUMS);
                        e.key =
                            core::array::from_fn(
                                |t| if s.drums(t) { 0 } else { s.snap(if t == BASS { 38 } else { 62 }) },
                            );
                    }
                    Err(t) => {
                        s.clone_from(other());
                        e.said = t;
                    }
                }
            } else if k == b'e' {
                e.export(shell, s, &win);
            } else {
                e.act(shell, s, k);
            }
        }
        if ctx.settle() {
            redraw = true;
        }
        if esc == 1 {
            // Esc on its own: back, and then out.
            esc = 0;
            redraw = true;
            if e.manual.is_some() || e.help || e.files.is_some() {
                (e.manual, e.help, e.files) = (None, false, None);
            } else {
                break 'run;
            }
        }
        if e.playing {
            e.feed(s);
            let now = Some(render().place_at(s, now_ms().saturating_sub(e.start).min(e.fed))).filter(|_| e.playing);
            if now != e.now {
                e.now = now;
                redraw = true;
            }
        }
        if core::mem::take(&mut redraw) {
            draw(&win.canvas, s, &e);
            if let Some((sel, n)) = e.files {
                draw_files(&win.canvas, sel, n);
            }
            if e.help {
                let c = &win.canvas;
                c.rect(40, 16, W - 80, H - 36, PANEL);
                c.frame(40, 16, W - 80, H - 36, ACCENT);
                for (k, (sr, en)) in HELP.iter().enumerate() {
                    c.text(52, 26 + k as i32 * 21, tr(sr, en).as_str(), 1, if k == 0 { ACCENT } else { INK });
                }
            }
            if let Some(top) = e.manual {
                let col = (BACK, PANEL, ACCENT, INK, MUTED);
                e.manual = Some(crate::manview::draw(&win.canvas, W, H, &CHAPTER, top, col));
            }
            if ctx.at.is_some() {
                let col = Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: LINE };
                ctx.draw(&win, &menu(&e).0, &col);
            }
            let _ = win.drawn();
        }
        neo_rt::sleep(if e.playing && e.waits { 0 } else { 2 });
    }
    let _ = win.close();
    // Nothing is lost: what was not saved waits beside the song.
    let kept = e.dirty && save(shell, KEPT, s);
    let mut line = Txt::new();
    let _ = write!(line, "save production {}|{}", e.path.as_str(), kept as u8);
    crate::setenv(line.as_str());
    if kept {
        println!(
            "{}",
            tr(
                "Produkcija zatvorena; izmene te čekaju (PRODUKCIJA, pa S čuva).",
                "Production closed; the changes wait for you (PRODUCTION, then S saves)."
            )
        );
    } else if e.dirty {
        println!("{}", no_disk());
    }
}

// --------------------------------------------------------------- manual, lesson

const MANUAL: [Pair; 11] = [
    ("Produkcija je deo Hi Fi Sound Box-a u kom praviš muziku. Pesma počinje sa četiri trake: bubnjevi, bas, melodija i akordi; A dodaje novu (do 16), J skida poslednju.", "Production is the part of Hi Fi Sound Box where you make music. A song begins with four tracks: drums, bass, melody and chords; A adds one (up to 16), J takes the last one off."),
    ("Otvaranje: Neo meni › Programi › Hi Fi Sound Box › Napravi muziku, ili PRODUKCIJA. PRODUKCIJA DEMO otvara gotov čoček u 9/8 da ga menjaš.", "Opening: Neo menu › Programs › Hi Fi Sound Box › Make music, or PRODUCTION. PRODUCTION DEMO opens a ready čoček in 9/8 to change."),
    ("Note (1): jedan takt, zove se patern (A do P). Bubnjevi su kvadratići; ostale trake su klavir na boku: gore je više, levo je ranije. Tamnija nota je jača.", "Notes (1): one bar, called a pattern (A to P). Drums are squares; the other tracks a piano on its side: up is higher, left is earlier. A darker note is louder."),
    ("Dok svira, menjaj: novo se čuje posle pola sekunde. D pravi kopiju paterna za varijaciju.", "Change it while it plays: the new is heard within half a second. D makes a copy of the pattern for a variation."),
    ("Pesma (2): taktovi sleva nadesno, najviše 64. Klik stavlja izabrani patern u takt, opet ga skida. Pri dnu polja je jačina: V je menja, a linija ide od tačke do tačke (automatizacija).", "Song (2): bars from left to right, 64 at most. A click puts the chosen pattern in a bar, again takes it out. At the bottom of a square is the loudness: V changes it, and the line goes from point to point (automation)."),
    ("Mikser (3): jačina, mesto levo-desno, odjek i ton svake trake; Q je utiša, W pušta samo nju. Prozor svira mono; WAV je stereo.", "Mixer (3): volume, place left-right, echo and tone of each track; Q mutes it, W plays only it. The window plays in mono; the WAV is stereo."),
    ("Taktovi: 4/4, 2/4, 3/4, 7/8 (2+2+3), 9/8 (2+2+2+3) i 11/8. Deblja linija je početak grupe. Lestvice: dur, mol, hidžaz, ciganski mol i druge.", "Meters: 4/4, 2/4, 3/4, 7/8 (2+2+3), 9/8 (2+2+2+3) and 11/8. A thicker line starts a group. Scales: major, minor, hijaz, gypsy minor and more."),
    ("Pesma je tekst (.neosong) u DH0:Music/: može i u Peru. Bez prozora: PRODUKCIJA SET kolo tempo 150, SET kolo tracks 8, SET kolo t5 tambura, ili SET kolo bass pattern A 0:4:40:100 (korak:dužina:ton:jačina).", "A song is text (.neosong) in DH0:Music/: Quill opens it too. Without the window: PRODUCTION SET kolo tempo 150, SET kolo tracks 8, SET kolo t5 tambura, or SET kolo bass pattern A 0:4:40:100 (step:length:key:loudness)."),
    ("Napolje: E, ili PRODUKCIJA EXPORT kolo WAV, STEMS (svaka traka posebno), MIDI ili ALL. WAV je stereo, 24 kHz, 16 bita; duže pesme su u delovima od 40 sekundi, jer fajl na DH0: ima najviše 4 MB.", "Out: E, or PRODUCTION EXPORT kolo WAV, STEMS (each track on its own), MIDI or ALL. The WAV is stereo, 24 kHz, 16 bits; longer songs come in parts of 40 seconds, as a file on DH0: holds 4 MB."),
    ("Unutra: MIDI fajl (O, ili PRODUKCIJA IMPORT ime.mid). Bubnjevi, najniži deo kao bas, akordi i melodija se nađu sami; note idu na najbližu šesnaestinu, a koliko ih nije stalo piše.", "In: a MIDI file (O, or PRODUCTION IMPORT name.mid). The drums, the lowest part as bass, the chords and the melody are found by themselves; notes go to the nearest sixteenth, and it says how many did not fit."),
    ("Još nema: snimanja, audio klipova, dodataka (LV2, CLAP, VST3 čekaju Linux kutiju) i DAWproject fajlova.", "Not yet: recording, audio clips, plug-ins (LV2, CLAP and VST3 wait for the Linux box) and DAWproject files."),
];

pub(crate) const LESSON: [Pair; 5] = [
    (
        "1/5: Otkucaj PRODUKCIJA DEMO i pritisni Razmak: bubnjevi čočeka idu u krug.",
        "1/5: Type PRODUCTION DEMO and press Space: the čoček's drums go round.",
    ),
    (
        "2/5: Dok svira, klikni prazan kvadratić u redu Zvono, pa ga klikni opet.",
        "2/5: While it plays, click an empty square in the Bell row, then click it again.",
    ),
    (
        "3/5: Tab dvaput: melodija. Klikni jednu notu da nestane, pa klikni red iznad.",
        "3/5: Tab twice: the melody. Click a note to take it away, then click the row above.",
    ),
    (
        "4/5: Pritisni 2 i Razmak dvaput: cela pesma. U 3 povuci basu jačinu dole.",
        "4/5: Press 2 and Space twice: the whole song. In 3 turn the bass down.",
    ),
    (
        "5/5: S čuva, E pravi WAV i MIDI. Hi Fi Sound Box ga pušta iz DH0:Music/.",
        "5/5: S saves, E makes WAV and MIDI. Hi Fi Sound Box plays it from DH0:Music/.",
    ),
];

pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("Produkcija · priručnik (F2)", "Production · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &MANUAL),
        (("Lekcija: moj prvi čoček", "Lesson: my first čoček"), &LESSON),
    ],
};

pub fn manual() {
    println!("{}", tr("Produkcija · priručnik", "Production · manual"));
    for (k, p) in MANUAL.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(p.0, p.1).as_str());
    }
    println!("{}", tr("Lekcija: UCI PRODUKCIJA.", "A lesson: LEARN PRODUCTION."));
}

pub fn learn() {
    println!("{}", tr("Lekcija: moj prvi čoček.", "Lesson: my first čoček."));
    for p in &LESSON {
        println!("  {}", tr(p.0, p.1).as_str());
    }
}
