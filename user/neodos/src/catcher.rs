//! `CATCH`, the Sonic Catcher (step 889, first part): records a microphone
//! or a line in to WAV in `DH0:Music/`.
//!
//! - `CATCH` (SR `UHVATI`): the window, with meters, the wave and the takes.
//! - `CATCH LIST` (SR `SPISAK`): the inputs; `CATCH FROM <n>` (SR `SA`)
//!   chooses one.
//! - `CATCH TEST [<seconds>]` (SR `PROBA`): listens and shows how loud it
//!   is; keeps nothing.
//! - `CATCH TO <name> [<seconds>]` (SR `U`): records without the window.
//! - `CATCH QUALITY VOICE|MUSIC` (SR `KVALITET GLAS|MUZIKA`): 24 kHz mono
//!   or 48 kHz stereo; `CATCH GAIN 1..8` (SR `POJACANJE`), `CATCH WAIT
//!   ON|OFF` (SR `CEKAJ`): a recording begins with the first sound.
//!
//! A file on DH0: holds 4 MB, so a long recording goes on in `name_2`,
//! `name_3`… without a gap: the sound card's own ring waits while a file is
//! written. Neo listens only while this window is open or a command
//! records, and a recording nobody reads stops in the kernel by itself.
//!
//! Inspired by: AudioMaster and Aegis Sonix with a sampler on the
//! parallel port (Amiga, 1987), the Sound Recorder (Windows, 1990), the
//! cassette decks of the eighties.

use crate::production::{exists, no_disk, write, Big, NAME};
use crate::{tr, Shell, Txt, KEYBOARD, VOLUMES};
use core::fmt::Write;
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::{Canvas, Event, Window};
use neo_rt::println;

const FOLDER: &str = "DH0:Music/";
/// The sound of one file, at most (a file on DH0: holds 4 MB).
const PART: usize = 4 * 1024 * 1024 - 4096;
const HEAD: usize = NAME + 44;
const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
const PICK: u32 = 0xC8DAEE;
const LINE: u32 = 0xD4D8DC;
const RED: u32 = 0xC03028;
const GREEN: u32 = 0x2E8B57;
const AMBER: u32 = 0xE08020;
const DARK: u32 = 0x20262C;

/// What the sound card answers with.
static mut IN: [u8; 65536] = [0; 65536];

fn ask(word: &str) -> &'static [u8] {
    let b = unsafe { &mut *core::ptr::addr_of_mut!(IN) };
    b[..word.len()].copy_from_slice(word.as_bytes());
    b[word.len()] = 0;
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_SOUND_IN, b).unwrap_or(0).min(b.len());
    &b[..n]
}

fn ask_text(word: &str) -> &'static str {
    core::str::from_utf8(ask(word)).unwrap_or("")
}

// ----------------------------------------------------------------- the choice

/// ENVARC:catcher: the input, `voice` or `music`, the gain, waiting.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Choice {
    input: usize,
    pub(crate) music: bool,
    gain: i32,
    wait: bool,
}

impl Choice {
    pub(crate) fn read() -> Choice {
        let mut w = crate::var_text("catcher").unwrap_or("").split_whitespace();
        let mut next = || w.next().unwrap_or("");
        Choice {
            // With nothing chosen: the first microphone.
            input: next().parse().unwrap_or_else(|_| best_input()),
            music: next() != "voice",
            gain: next().parse().unwrap_or(1).clamp(1, 8),
            wait: next() == "wait",
        }
    }

    fn save(&self) {
        let mut t = Txt::new();
        let _ = write!(
            t,
            "save catcher {} {} {} {}",
            self.input,
            if self.music { "music" } else { "voice" },
            self.gain,
            if self.wait { "wait" } else { "now" }
        );
        crate::setenv(t.as_str());
    }
}

/// The input's line without its number, by number.
fn input_line(n: usize) -> Option<Txt> {
    ask_text("list").lines().nth(n).map(|l| {
        let mut t = Txt::new();
        t.push(l.split_once(' ').map_or("", |x| x.1));
        t
    })
}

fn inputs() -> usize {
    ask_text("list").lines().count()
}

/// The first microphone with something plugged in, else the first
/// microphone, else the first input.
fn best_input() -> usize {
    let list = ask_text("list");
    let find = |f: &dyn Fn(&str) -> bool| list.lines().position(f);
    find(&|l| l.contains(" mic ") && l.contains(" in ")).or_else(|| find(&|l| l.contains(" mic "))).unwrap_or(0)
}

/// `Microphone, front, plugged in` from the kernel's words.
fn input_name(n: usize) -> Txt {
    let Some(line) = input_line(n) else { return tr("nema ulaza", "no input") };
    let mut w = line.as_str().split_whitespace();
    let (kind, place, seen, how, port) = (
        w.next().unwrap_or(""),
        w.next().unwrap_or(""),
        w.next().unwrap_or(""),
        w.next().unwrap_or(""),
        w.next().unwrap_or(""),
    );
    let mut t = match kind {
        "mic" => tr("Mikrofon", "Microphone"),
        "line" => tr("Linijski ulaz", "Line in"),
        "digital" => tr("Digitalni ulaz", "Digital in"),
        _ => tr("Ulaz", "Input"),
    };
    let more = match (place, how) {
        ("back", _) => tr(" pozadi", ", back"),
        ("front", _) => tr(" napred", ", front"),
        ("card", _) => tr(" zvučne karte", " of the sound card"),
        (_, "usb") => tr(" na USB-u", " on USB"),
        _ => Txt::new(),
    };
    t.push(more.as_str());
    if place == "usb" {
        let _ = write!(t, " {}", port);
    }
    match seen {
        "in" => t.push(tr(", uključen", ", plugged in").as_str()),
        "out" => t.push(tr(", ništa nije uključeno", ", nothing plugged in").as_str()),
        _ => {}
    }
    t
}

// --------------------------------------------------------------- the recording

/// What the kernel said, in the user's words.
fn trouble(e: &str) -> Txt {
    let e = e.strip_prefix("error ").unwrap_or(e);
    if crate::dos_lang() < 2 {
        let mut t = Txt::new();
        t.push(e);
        return t;
    }
    let mut t = Txt::new();
    t.push(match e {
        "no such input" => "tog ulaza nema (UHVATI SPISAK)",
        "a recording is going on already" => "snimanje već traje u drugom prozoru",
        "the sound card is busy playing" => "zvučna karta upravo svira",
        "the USB device did not answer" => "USB uređaj nije odgovorio",
        "the USB controller refused the input's endpoint" => "USB kontroler nije primio ulaz",
        _ => e,
    });
    t
}

/// A recording on its way: what came is turned into the file's form.
pub(crate) struct Tape {
    /// The card's rate, and whether anything listens.
    pub(crate) rate: u32,
    on: bool,
    music: bool,
    gain: i32,
    /// Voice: the frame that waits for its pair.
    half: Option<i32>,
    /// The loudest left and right since the last look, and samples cut off
    /// at the top.
    pub(crate) peak: [i32; 2],
    cut: u32,
}

impl Tape {
    pub(crate) fn start(c: &Choice) -> Result<Tape, Txt> {
        let mut w = Txt::new();
        let _ = write!(w, "start {}", c.input);
        let said = ask_text(w.as_str());
        match said.strip_prefix("ok ").and_then(|r| r.trim().parse().ok()) {
            Some(rate) => Ok(Tape { rate, on: true, music: c.music, gain: c.gain, half: None, peak: [0; 2], cut: 0 }),
            None => Err(trouble(said)),
        }
    }

    /// Takes what came; each sample of the file goes to `out`. Returns how
    /// many frames came.
    pub(crate) fn pull(&mut self, mut out: impl FnMut(i16)) -> usize {
        if !self.on {
            return 0;
        }
        let b = ask("read");
        for f in b.chunks_exact(4) {
            let mut v = [i16::from_le_bytes([f[0], f[1]]) as i32, i16::from_le_bytes([f[2], f[3]]) as i32];
            for (x, p) in v.iter_mut().zip(self.peak.iter_mut()) {
                *x *= self.gain;
                if x.abs() > 32767 {
                    self.cut += 1;
                    *x = (*x).clamp(-32767, 32767);
                }
                *p = (*p).max(x.abs());
            }
            if self.music {
                out(v[0] as i16);
                out(v[1] as i16);
            } else {
                // Two frames of 48 kHz are one of 24 kHz.
                let one = v[0] + v[1];
                match self.half.take() {
                    Some(a) => out(((a + one) / 4) as i16),
                    None => self.half = Some(one),
                }
            }
        }
        b.len() / 4
    }

    pub(crate) fn stop(&mut self) {
        if core::mem::take(&mut self.on) {
            ask("stop");
        }
    }

    /// Bytes a second of the file.
    fn a_second(&self) -> usize {
        if self.music {
            self.rate as usize * 4
        } else {
            self.rate as usize
        }
    }

    pub(crate) fn head(&self, bytes: usize) -> [u8; 44] {
        let mut h = neo_wave::header(bytes / 2);
        let (channels, rate) = if self.music { (2u32, self.rate) } else { (1, self.rate / 2) };
        h[22] = channels as u8;
        h[24..28].copy_from_slice(&rate.to_le_bytes());
        h[28..32].copy_from_slice(&(rate * 2 * channels).to_le_bytes());
        h[32] = 2 * channels as u8;
        h
    }
}

impl Drop for Tape {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Frames the card had and nobody took in time.
fn lost() -> u32 {
    ask_text("lost").split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// The file being filled: the name without `.wav`, the part, the bytes.
struct Reel {
    big: Big,
    n: usize,
    base: Txt,
    part: usize,
    /// Bytes in the parts written before this one.
    before: usize,
}

/// The name of part `k`: `take-01.wav`, `take-01_2.wav`…
fn part_name(base: &str, k: usize) -> Txt {
    let mut t = Txt::new();
    t.push(base);
    if k > 1 {
        let _ = write!(t, "_{}", k);
    }
    t.push(".wav");
    t
}

impl Reel {
    fn new(base: Txt) -> Option<Reel> {
        Some(Reel { big: Big::new(HEAD + PART)?, n: 0, base, part: 1, before: 0 })
    }

    fn push(&mut self, v: i16) {
        // `flush` runs long before this, but a full reel never spills.
        if self.n + 2 <= PART {
            self.big.0[HEAD + self.n..HEAD + self.n + 2].copy_from_slice(&v.to_le_bytes());
            self.n += 2;
        }
    }

    /// Writes what is there as one file.
    fn write(&mut self, shell: &Shell, tape: &Tape) -> bool {
        if self.n == 0 {
            return true;
        }
        self.big.0[NAME..HEAD].copy_from_slice(&tape.head(self.n));
        let n = self.n;
        write(shell, part_name(self.base.as_str(), self.part).as_str(), &mut self.big, 44 + n)
    }

    /// A full part goes to the disk and the next one begins. A read brings
    /// at most 64 KB, so the last whole one always has room.
    fn turn(&mut self, shell: &Shell, tape: &Tape) -> bool {
        if self.n + 65_536 <= PART {
            return true;
        }
        let ok = self.write(shell, tape);
        self.before += self.n;
        self.n = 0;
        self.part += 1;
        ok
    }

    fn ms(&self, tape: &Tape) -> u64 {
        (self.before + self.n) as u64 * 1000 / tape.a_second().max(1) as u64
    }
}

/// The disk took no more: how many parts stand on it. `turn` and the
/// callers have counted the part that failed.
fn full_disk(r: &Reel) -> Txt {
    if r.part <= 2 {
        return no_disk();
    }
    let mut t = tr("Disk je pun. Sačuvano delova: ", "The disk is full. Parts kept: ");
    let _ = write!(t, "{} ({})", r.part - 2, part_name(r.base.as_str(), 1));
    t
}

/// Loudness on the meters, 0 to 100: 60 dB, 6 dB for each doubling.
pub(crate) fn meter(peak: i32) -> i32 {
    if peak < 33 {
        return 0;
    }
    let e = 31 - (peak as u32).leading_zeros() as i32;
    let part = ((peak << 8) >> e) - 256;
    ((e * 256 + part - 5 * 256) * 100 / 2560).clamp(0, 100)
}

/// About how many dB under full: `-12`.
fn db(peak: i32) -> i32 {
    meter(peak) * 6 / 10 - 60
}

/// The next free take: DH0:Music/take-01, without the ending.
fn fresh(shell: &Shell) -> Txt {
    let mut t = Txt::new();
    for k in 1..1000 {
        t = Txt::new();
        let _ = write!(t, "{}{}{:02}", FOLDER, tr("snimak-", "take-").as_str(), k);
        if !exists(shell, part_name(t.as_str(), 1).as_str()) {
            break;
        }
    }
    t
}

pub(crate) fn privacy() -> bool {
    crate::steady::privacy_blocks("CATCH")
}

pub fn command(shell: &mut Shell, arg: &str) {
    let (word, rest) = arg.trim().split_once(' ').map_or((arg.trim(), ""), |(a, b)| (a, b.trim()));
    let is = |list: &[&str]| list.iter().any(|w| w.eq_ignore_ascii_case(word));
    let mut c = Choice::read();
    if word.is_empty() || is(&["open", "otvori"]) {
        if !privacy() {
            window(shell);
        }
        return;
    }
    if is(&["list", "spisak", "lista"]) {
        return list(&c);
    }
    if is(&["test", "proba"]) {
        if !privacy() {
            test(&c, rest.parse().unwrap_or(3).clamp(1, 60));
        }
        return;
    }
    if is(&["to", "u"]) && !rest.is_empty() {
        if !privacy() {
            let mut w = rest.split_whitespace();
            let name = w.next().unwrap_or("");
            record(shell, &c, name, w.next().and_then(|s| s.parse().ok()).unwrap_or(10).clamp(1, 3600));
        }
        return;
    }
    let was = c;
    let value = |list: &[&str]| list.iter().any(|w| w.eq_ignore_ascii_case(rest));
    let good = if is(&["from", "sa"]) {
        match rest.parse::<usize>() {
            Ok(n) if (1..=inputs()).contains(&n) => {
                c.input = n - 1;
                true
            }
            _ => false,
        }
    } else if is(&["quality", "kvalitet"]) && value(&["voice", "glas"]) {
        c.music = false;
        true
    } else if is(&["quality", "kvalitet"]) && value(&["music", "muzika"]) {
        c.music = true;
        true
    } else if is(&["gain", "pojacanje", "pojačanje"]) && rest.parse().is_ok_and(|n: i32| (1..=8).contains(&n)) {
        c.gain = rest.parse().unwrap_or(1);
        true
    } else if is(&["wait", "cekaj", "čekaj"]) && value(&["on", "off", "da", "ne"]) {
        c.wait = value(&["on", "da"]);
        true
    } else {
        false
    };
    if !good {
        println!(
            "{}",
            tr(
                "UHVATI | SPISAK | SA <broj> | PROBA [s] | U <ime> [s] | KVALITET GLAS|MUZIKA | POJACANJE 1-8 | CEKAJ DA|NE",
                "CATCH | LIST | FROM <n> | TEST [s] | TO <name> [s] | QUALITY VOICE|MUSIC | GAIN 1-8 | WAIT ON|OFF",
            )
        );
        return;
    }
    if c != was {
        c.save();
    }
    println!("CATCH: {}, {}", input_name(c.input), form(&c));
}

/// `48 kHz stereo, gain x2, waits for sound`.
fn form(c: &Choice) -> Txt {
    let mut t = if c.music { tr("48 kHz stereo", "48 kHz stereo") } else { tr("24 kHz mono", "24 kHz mono") };
    let _ = write!(t, ", {} x{}", tr("pojačanje", "gain").as_str(), c.gain);
    if c.wait {
        t.push(tr(", čeka zvuk", ", waits for sound").as_str());
    }
    t
}

fn list(c: &Choice) {
    let n = inputs();
    if n == 0 {
        println!(
            "{}",
            tr(
                "Nijedan ulaz: priključi mikrofon (SOUND i USB pokazuju kartice).",
                "No input: plug in a microphone (SOUND and USB show the cards)."
            )
        );
        return;
    }
    for k in 0..n {
        println!("{} {}  {}", if k == c.input { ">" } else { " " }, k + 1, input_name(k));
    }
    println!("{}", form(c));
}

/// Listens for `seconds` and shows how loud it is; nothing is kept.
fn test(c: &Choice, seconds: u64) {
    println!("CATCH TEST: {}", input_name(c.input));
    let mut t = match Tape::start(c) {
        Ok(t) => t,
        Err(e) => return println!("CATCH: {}.", e),
    };
    let from = crate::gramwin::now_ms();
    let (mut shown, mut frames, mut top) = (0, 0, 0);
    while crate::gramwin::now_ms() - from < seconds * 1000 {
        frames += t.pull(|_| {});
        neo_rt::sleep(5);
        let s = (crate::gramwin::now_ms() - from) / 1000;
        if s > shown {
            shown = s;
            let p = t.peak[0].max(t.peak[1]);
            t.peak = [0; 2];
            top = top.max(p);
            let mut bar = Txt::new();
            for k in 0..25 {
                bar.push(if k < meter(p) / 4 { "#" } else { "." });
            }
            println!("  {} {:3} dB", bar, db(p));
        }
    }
    t.stop();
    println!("CATCH: {} ms, {} {}", frames as u64 * 1000 / t.rate as u64, tr("izgubljeno", "lost"), lost());
    println!("{}", advice(top, t.cut));
}

/// What the loudness means for the one who records.
fn advice(top: i32, cut: u32) -> Txt {
    if cut > 0 {
        tr("Preglasno: smanji pojačanje ili se odmakni.", "Too loud: lower the gain or move back.")
    } else if top < 40 {
        tr(
            "Tišina: proveri kabl i ulaz (UHVATI SPISAK, UHVATI SA <broj>).",
            "Silence: check the cable and the input (CATCH LIST, CATCH FROM <n>).",
        )
    } else if meter(top) < 60 {
        tr(
            "Tiho: pojačaj (UHVATI POJACANJE 4) ili priđi bliže.",
            "Quiet: raise the gain (CATCH GAIN 4) or come closer.",
        )
    } else {
        tr("Dobro je.", "It is good.")
    }
}

/// Loud enough to begin when waiting for sound (about -34 dB).
const HEARD: i32 = 650;

/// Records without the window.
fn record(shell: &Shell, c: &Choice, name: &str, seconds: u64) {
    let mut base = Txt::new();
    if !name.contains([':', '/']) {
        base.push(FOLDER);
    }
    let bare = name.strip_suffix(".wav").or_else(|| name.strip_suffix(".WAV")).unwrap_or(name);
    base.push(bare);
    if exists(shell, part_name(base.as_str(), 1).as_str()) {
        return println!(
            "CATCH: {} {}",
            part_name(base.as_str(), 1),
            tr("već postoji; daj drugo ime.", "is there already; give another name.")
        );
    }
    let Some(mut r) = Reel::new(base) else { return println!("CATCH: {}", tr("nema memorije.", "no memory.")) };
    let mut t = match Tape::start(c) {
        Ok(t) => t,
        Err(e) => return println!("CATCH: {}.", e),
    };
    println!("CATCH: {}, {}, {} s", input_name(c.input), form(c), seconds);
    let want = seconds * t.a_second() as u64;
    let give_up = crate::gramwin::now_ms() + seconds * 1000 + if c.wait { 60_000 } else { 3_000 };
    let mut waiting = c.wait;
    let mut top = 0;
    while ((r.before + r.n) as u64) < want && crate::gramwin::now_ms() < give_up {
        let left = (want - (r.before + r.n) as u64) as usize;
        let had = r.n;
        t.pull(|v| {
            if r.n - had < left {
                r.push(v)
            }
        });
        let p = core::mem::take(&mut t.peak);
        top = top.max(p[0]).max(p[1]);
        if waiting {
            waiting = p[0].max(p[1]) < HEARD;
            if waiting {
                keep_end(&mut r, t.a_second() / 2);
            }
        }
        if !r.turn(shell, &t) {
            return println!("{}", full_disk(&r));
        }
        neo_rt::sleep(5);
    }
    t.stop();
    let gone = lost();
    if waiting || r.before + r.n == 0 {
        return println!(
            "CATCH: {}",
            tr("ništa se nije čulo, ništa nije sačuvano.", "nothing was heard, nothing was kept.")
        );
    }
    if !r.write(shell, &t) {
        r.part += 1;
        return println!("{}", full_disk(&r));
    }
    let parts = r.part - (r.n == 0) as usize;
    println!(
        "CATCH: {} ({} ms, {} {}, {} {})",
        part_name(r.base.as_str(), 1),
        r.ms(&t),
        tr("delova", "parts"),
        parts,
        tr("izgubljeno", "lost"),
        gone
    );
    println!("{}", advice(top, t.cut));
}

/// While waiting for the first sound only the last half second stays.
fn keep_end(r: &mut Reel, keep: usize) {
    let keep = keep & !3;
    if r.n > 4 * keep {
        let from = HEAD + r.n - keep;
        r.big.0.copy_within(from..from + keep, HEAD);
        r.n = keep;
    }
}

// ------------------------------------------------------------------ the window

/// What the window does now.
#[derive(Clone, Copy, PartialEq)]
enum Does {
    Listens,
    Waits,
    Records,
    Plays,
}

const COLS: usize = 304;
const LIST: usize = 6;
const TAKES: usize = 60;

/// A take's small wave: its columns, seconds, and whether it was looked at
/// (0 not yet, 1 yes, 2 not a WAV we read).
#[derive(Clone, Copy)]
struct Lane {
    wave: [u8; LANE],
    seconds: u16,
    seen: u8,
}
const LANE: usize = 128;
static mut LANES: [Lane; TAKES] = [Lane { wave: [0; LANE], seconds: 0, seen: 0 }; TAKES];

fn lanes() -> &'static mut [Lane; TAKES] {
    unsafe { &mut *core::ptr::addr_of_mut!(LANES) }
}

/// Looks at take `k`: a little of each place is enough for the picture, so
/// the whole file is not read.
fn look(shell: &Shell, k: usize) {
    let l = &mut lanes()[k];
    l.seen = 2;
    let mut path = Txt::new();
    path.push(FOLDER);
    path.push(take(k));
    let Some(h) = shell.resolve(path.as_str()).and_then(|(v, p)| neo_rt::open(VOLUMES[v].1, p).ok()) else { return };
    let size = neo_rt::file_size(h).unwrap_or(0) as usize;
    let mut b = [0u8; 1024];
    let n = neo_rt::read(h, &mut b, 0).unwrap_or(0);
    if let Ok(f) = neo_wave::parse(&b[..n], size) {
        let step = f.frame_bytes().max(1);
        let frames = f.data_len.min(size.saturating_sub(f.data)) / step;
        l.seconds = (frames / (f.rate as usize).max(1)).min(u16::MAX as usize) as u16;
        if f.bits == 16 && frames > 0 {
            for (x, w) in l.wave.iter_mut().enumerate() {
                let at = f.data + frames * x / LANE * step;
                let n = neo_rt::read(h, &mut b, at as u64).unwrap_or(0);
                let top = b[..n].chunks_exact(2).map(|v| (i16::from_le_bytes([v[0], v[1]]) as i32).abs()).max();
                *w = meter(top.unwrap_or(0)) as u8;
            }
            l.seen = 1;
        }
    }
    let _ = neo_rt::close(h);
}

/// The takes: every WAV in DH0:Music/, the last name first.
static mut NAMES: [([u8; 48], u8); TAKES] = [([0; 48], 0); TAKES];

fn names() -> &'static mut [([u8; 48], u8); TAKES] {
    unsafe { &mut *core::ptr::addr_of_mut!(NAMES) }
}

fn take(k: usize) -> &'static str {
    let (b, n) = &names()[k];
    core::str::from_utf8(&b[..*n as usize]).unwrap_or("")
}

fn find_takes(shell: &Shell) -> usize {
    let Some((v, _)) = shell.resolve(FOLDER) else { return 0 };
    lanes().iter_mut().for_each(|l| l.seen = 0);
    let (mut i, mut n) = (0, 0);
    let mut name = [0u8; 100];
    while let Ok(k) = neo_rt::list(VOLUMES[v].1, i, &mut name) {
        i += 1;
        let f = core::str::from_utf8(&name[..k.min(name.len())]).unwrap_or("");
        let Some(f) = f.strip_prefix("Music/") else { continue };
        let wav = f.len() > 4 && f.as_bytes()[f.len() - 4..].eq_ignore_ascii_case(b".wav");
        if wav && !f.contains('/') && f.len() <= 48 && n < TAKES {
            names()[n].0[..f.len()].copy_from_slice(f.as_bytes());
            names()[n].1 = f.len() as u8;
            n += 1;
        }
    }
    // Takes first (their names have a number at the end), the newest on top.
    let ours = |f: &str| f.starts_with("take-") || f.starts_with("snimak-");
    names()[..n].sort_unstable_by(|a, b| {
        let t = |x: &([u8; 48], u8)| (ours(core::str::from_utf8(&x.0[..x.1 as usize]).unwrap_or("")), x.0);
        t(b).cmp(&t(a))
    });
    n
}

struct Win {
    c: Choice,
    does: Does,
    tape: Option<Tape>,
    reel: Option<Reel>,
    /// The wave's columns (0 to 100), the newest at `col`.
    wave: [u8; COLS],
    col: usize,
    /// Frames since the last column, and its loudest.
    since: usize,
    loud: i32,
    /// The meters, falling slowly, and the highest mark.
    bars: [i32; 2],
    marks: [i32; 2],
    cut: bool,
    takes: usize,
    sel: usize,
    /// Playing: the whole file, where, until where, bytes a frame.
    play: Option<Playing>,
    said: Txt,
    input: Txt,
    help: bool,
    manual: Option<usize>,
    /// The input goes to the speakers too: what waits for it.
    hears: bool,
    out: crate::hifi::Out,
    wait_n: usize,
}

/// What the input sends to the headphones next.
static mut WAITS: [neo_wave::full::Frame; 4096] = [[0; 2]; 4096];

fn waits_len() -> usize {
    4096
}

struct Playing {
    big: Big,
    format: neo_wave::Format,
    at: usize,
    start: u64,
    fed: u64,
}

const BY: i32 = 344;
const BUTTONS: [((&str, &str), u8, i32); 7] = [
    (("R Snimaj", "R Record"), b'r', 88),
    (("Razmak Pusti", "Space Play"), b' ', 104),
    (("W Čekaj zvuk", "W Wait for sound"), b'w', 136),
    (("L Glasnije", "L Louder"), b'l', 88),
    (("E Uredi", "E Edit"), b'e', 72),
    (("X Obriši", "X Delete"), b'x', 80),
    (("Esc", "Esc"), 0x1B, 40),
];

fn button_x(k: usize) -> i32 {
    8 + BUTTONS[..k].iter().map(|b| b.2 + 2).sum::<i32>()
}

impl Win {
    fn say(&mut self, sr: &str, en: &str) {
        self.said = tr(sr, en);
    }

    /// Listens with the choice as it is; what was recording has ended.
    fn listen(&mut self) {
        self.tape = None;
        self.does = Does::Listens;
        self.input = input_name(self.c.input);
        match Tape::start(&self.c) {
            Ok(t) => self.tape = Some(t),
            Err(e) => self.said = e,
        }
    }

    fn rec(&mut self, shell: &Shell) {
        match self.does {
            Does::Records | Does::Waits => return self.end(shell),
            Does::Plays => self.quiet(),
            Does::Listens => {}
        }
        if self.tape.is_none() {
            self.listen();
        }
        if self.tape.is_none() {
            return;
        }
        let base = fresh(shell);
        let Some(r) = Reel::new(base) else { return self.say("Nema memorije.", "No memory.") };
        self.reel = Some(r);
        self.cut = false;
        // What came before the button is not part of it.
        if let Some(t) = self.tape.as_mut() {
            t.pull(|_| {});
            (t.half, t.cut) = (None, 0);
        }
        self.does = if self.c.wait { Does::Waits } else { Does::Records };
        self.said = Txt::new();
    }

    /// The recording ends and is written.
    fn end(&mut self, shell: &Shell) {
        self.pull(shell);
        let kept = self.does == Does::Records;
        self.does = Does::Listens;
        let Some(mut r) = self.reel.take() else { return };
        let Some(t) = self.tape.as_ref() else { return };
        if !kept || r.before + r.n == 0 {
            return self.say("Nije sačuvano: nije bilo zvuka.", "Not kept: there was no sound.");
        }
        if !r.write(shell, t) {
            r.part += 1;
            self.said = full_disk(&r);
            self.takes = find_takes(shell);
            return;
        }
        let ms = r.ms(t);
        let gone = lost();
        self.said = tr("Sačuvano: ", "Kept: ");
        let _ = write!(self.said, "{} ({}:{:02})", part_name(r.base.as_str(), 1), ms / 60_000, ms / 1000 % 60);
        if gone > 0 {
            let _ = write!(self.said, " · {} {}", tr("izgubljeno frejmova:", "frames lost:").as_str(), gone);
        }
        self.takes = find_takes(shell);
        let first = part_name(r.base.as_str(), 1);
        self.sel = (0..self.takes).find(|&k| first.as_str().strip_prefix(FOLDER) == Some(take(k))).unwrap_or(0);
    }

    /// Takes what came from the card; true when the picture changed.
    fn pull(&mut self, shell: &Shell) -> bool {
        let Some(t) = self.tape.as_mut() else { return false };
        let keep = matches!(self.does, Does::Records | Does::Waits);
        let mut none = None;
        let r = if keep { &mut self.reel } else { &mut none };
        let (hears, sides) = (self.hears, 1 + t.music as usize);
        let waits = unsafe { &mut *core::ptr::addr_of_mut!(WAITS) };
        let (mut n, mut side) = (self.wait_n, 0);
        let frames = t.pull(|v| {
            if let Some(r) = r.as_mut() {
                r.push(v);
            }
            if hears && n < waits.len() {
                // One side goes to both.
                waits[n][side] = (v as i32) << 16;
                if sides == 1 {
                    waits[n][1] = (v as i32) << 16;
                }
                side = (side + 1) % sides;
                n += (side == 0) as usize;
            }
        });
        self.wait_n = n;
        let rate = if t.music { t.rate } else { t.rate / 2 };
        if frames == 0 {
            return false;
        }
        let p = core::mem::take(&mut t.peak);
        for k in 0..2 {
            let m = meter(p[k]);
            self.bars[k] = m.max(self.bars[k] - 6);
            self.marks[k] = m.max(self.marks[k] - 1);
        }
        self.cut |= core::mem::take(&mut t.cut) > 0;
        self.since += frames;
        self.loud = self.loud.max(p[0]).max(p[1]);
        // A column for each 50 ms.
        while self.since >= t.rate as usize / 20 {
            self.since -= t.rate as usize / 20;
            self.col = (self.col + 1) % COLS;
            self.wave[self.col] = meter(self.loud) as u8;
        }
        self.loud = 0;
        let mut full = None;
        if let Some(r) = self.reel.as_mut() {
            if self.does == Does::Waits {
                if p[0].max(p[1]) >= HEARD {
                    self.does = Does::Records;
                } else {
                    keep_end(r, t.a_second() / 2);
                }
            }
            if !r.turn(shell, t) {
                full = Some(full_disk(r));
            }
        }
        if let Some(said) = full {
            self.reel = None;
            self.does = Does::Listens;
            self.said = said;
            self.takes = find_takes(shell);
        }
        self.monitor(rate);
        true
    }

    /// Sends the input on to the headphones, a few hundredths of a second
    /// late; when the card falls behind, what is old is left out.
    fn monitor(&mut self, rate: u32) {
        if !self.hears {
            return;
        }
        if !self.out.empty() {
            self.out.send();
        }
        if self.out.empty() && self.wait_n >= rate as usize / 100 {
            let waits = unsafe { &*core::ptr::addr_of!(WAITS) };
            let room = crate::hifi::room();
            let n = self.wait_n.min(room.len());
            if self.out.card.waits < 80 {
                room[..n].copy_from_slice(&waits[self.wait_n - n..self.wait_n]);
                self.out.load(n, rate, 16, crate::gramwin::volume(), 0);
                self.out.send();
            } else {
                self.out.card = crate::hifi::ask();
            }
            self.wait_n = 0;
        } else if self.wait_n == waits_len() {
            self.wait_n = 0;
        }
    }

    fn hears(&mut self, on: bool) {
        (self.hears, self.wait_n) = (on, 0);
        self.out.clear();
    }

    fn quiet(&mut self) {
        self.play = None;
        if self.does == Does::Plays {
            self.listen();
        }
    }

    /// Plays the chosen take; the microphone rests meanwhile.
    fn hear(&mut self, shell: &Shell) {
        if self.hears {
            self.hears(false);
        }
        if self.does == Does::Plays {
            return self.quiet();
        }
        if self.takes == 0 {
            return self.say("Još nema snimaka.", "There are no takes yet.");
        }
        match load(shell, take(self.sel)) {
            Some((big, format)) => {
                self.tape = None;
                let at = format.data;
                self.play = Some(Playing { big, format, at, start: crate::gramwin::now_ms(), fed: 0 });
                self.does = Does::Plays;
                self.said = Txt::new();
            }
            None => self.say("Ovaj WAV ne mogu da pustim.", "This WAV cannot be played."),
        }
    }

    /// Sends the sound a little ahead of the clock (24 kHz mono, as the
    /// sound card's call takes it).
    fn feed(&mut self) {
        let Some(p) = self.play.as_mut() else { return };
        let now = crate::gramwin::now_ms();
        let f = p.format;
        let step = f.frame_bytes();
        let end = (f.data + f.data_len).min(p.big.0.len());
        if p.at + step > end {
            if p.fed <= now.saturating_sub(p.start) {
                self.quiet();
            }
            return;
        }
        if p.fed > now.saturating_sub(p.start) + 300 {
            return;
        }
        let mut out = [0u8; 4800];
        let mut n = 0;
        let mut peak = 0;
        let from = (p.at - f.data) / step;
        while n < 2400 {
            // The frames that make one sample of 24 kHz, averaged.
            let a = from + n * f.rate as usize / 24_000;
            let b = (from + (n + 1) * f.rate as usize / 24_000).max(a + 1);
            if f.data + b * step > end {
                break;
            }
            let mut sum = 0i64;
            for x in p.big.0[f.data + a * step..f.data + b * step].chunks_exact(2) {
                sum += i16::from_le_bytes([x[0], x[1]]) as i64;
            }
            let v = (sum / ((b - a) as i64 * f.channels as i64)) as i16;
            peak = peak.max((v as i32).abs());
            out[2 * n..2 * n + 2].copy_from_slice(&v.to_le_bytes());
            n += 1;
        }
        if n == 0 {
            p.at = end;
            return;
        }
        p.at = f.data + (from + (n * f.rate as usize).div_ceil(24_000)) * step;
        let got = neo_rt::hardware(KEYBOARD, 40, &mut out[..2 * n]).unwrap_or(0);
        let heard = out[..got.min(6)].starts_with(b"Played");
        p.fed += n as u64 / 24;
        let at = crate::gramwin::now_ms().saturating_sub(p.start);
        if at > p.fed {
            p.start += at - p.fed;
        }
        self.bars = [meter(peak); 2];
        self.col = (self.col + 1) % COLS;
        self.wave[self.col] = meter(peak) as u8;
        if !heard {
            self.quiet();
            self.say("Nema zvučne karte za puštanje (SOUND).", "No sound card to play on (SOUND).");
        }
    }

    /// The chosen take as loud as it can be without cutting.
    fn louder(&mut self, shell: &Shell) {
        if matches!(self.does, Does::Records | Does::Waits) || self.takes == 0 {
            return;
        }
        self.quiet();
        let name = take(self.sel);
        let Some((mut big, f)) = load(shell, name) else {
            return self.say("Ovaj WAV ne mogu da promenim.", "This WAV cannot be changed.");
        };
        let end = (f.data + f.data_len).min(big.0.len());
        let body = f.data..end;
        let top = big.0[body.clone()]
            .chunks_exact(2)
            .map(|x| (i16::from_le_bytes([x[0], x[1]]) as i32).abs())
            .max()
            .unwrap_or(0);
        let by = 30_000 * 256 / top.max(1);
        if top < 40 || by < 280 {
            return if top < 40 {
                self.say("U snimku je tišina.", "The take is silent.")
            } else {
                self.say("Već je glasno.", "It is loud already.")
            };
        }
        for x in big.0[body].chunks_exact_mut(2) {
            let v = (i16::from_le_bytes([x[0], x[1]]) as i32 * by / 256).clamp(-32767, 32767) as i16;
            x.copy_from_slice(&v.to_le_bytes());
        }
        // A new file beside it: the first take stays as it was.
        let mut path = Txt::new();
        path.push(FOLDER);
        let stem = name.get(..name.len() - 4).unwrap_or(name);
        path.push(stem);
        path.push(tr("-glasno.wav", "-loud.wav").as_str());
        // `load` left the file's bytes at NAME.
        if write(shell, path.as_str(), &mut big, end - NAME) {
            self.said = tr("Glasniji snimak: ", "The louder take: ");
            let _ = write!(self.said, "{} (x{}.{})", path, by / 256, by % 256 * 10 / 256);
            self.takes = find_takes(shell);
            self.sel = (0..self.takes).find(|&k| path.as_str().strip_prefix(FOLDER) == Some(take(k))).unwrap_or(0);
        } else {
            self.said = no_disk();
        }
    }

    /// Changes the choice; listening goes on with the new one.
    fn change(&mut self, f: impl FnOnce(&mut Choice)) {
        if matches!(self.does, Does::Records | Does::Waits) {
            return self.say("Prvo zaustavi snimanje (R).", "Stop the recording first (R).");
        }
        self.quiet();
        let was = self.c;
        f(&mut self.c);
        self.c.save();
        if was.input != self.c.input || self.tape.is_none() {
            self.listen();
        } else if let Some(t) = self.tape.as_mut() {
            (t.music, t.gain, t.half) = (self.c.music, self.c.gain, None);
        }
        self.cut = false;
        self.said = Txt::new();
    }
}

/// A whole WAV in memory, its bytes from `NAME` on (so it can be written
/// back); 16-bit PCM only.
fn load(shell: &Shell, name: &str) -> Option<(Big, neo_wave::Format)> {
    let mut path = Txt::new();
    path.push(FOLDER);
    path.push(name);
    let (v, p) = shell.resolve(path.as_str())?;
    let h = neo_rt::open(VOLUMES[v].1, p).ok()?;
    let size = neo_rt::file_size(h).unwrap_or(0) as usize;
    let Some(big) = Big::new(NAME + size.min(HEAD + PART)) else {
        let _ = neo_rt::close(h);
        return None;
    };
    let mut n = 0;
    while n < size {
        let to = (NAME + n + 65_536).min(big.0.len());
        match neo_rt::read(h, &mut big.0[NAME + n..to], n as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => n += k,
        }
    }
    let _ = neo_rt::close(h);
    let mut f = neo_wave::parse(&big.0[NAME..NAME + n.min(4096)], n).ok()?;
    if f.bits != 16 || f.channels == 0 || f.rate < 8_000 {
        return None;
    }
    f.data += NAME;
    f.data_len = f.data_len.min((NAME + n).saturating_sub(f.data));
    Some((big, f))
}

const IX: i32 = 8;
const IW: i32 = 284;
/// *H: hear the input*.
const HX: i32 = 295;
const HW: i32 = 106;
const QX: i32 = 404;
const QW: i32 = 132;
const GX: i32 = 540;
const GW: i32 = 92;

fn draw(c: &Canvas, e: &Win) {
    c.rect(0, 0, W, H, BACK);
    c.text(
        8,
        6,
        tr("Sonic Catcher · snimanje u DH0:Music/", "Sonic Catcher · records to DH0:Music/").as_str(),
        1,
        ACCENT,
    );
    let chip = |x: i32, w: i32, text: &str| {
        c.rect(x, 24, w, 20, PANEL);
        c.frame(x, 24, w, 20, ACCENT);
        c.text(x + 5, 27, text, 1, INK);
    };
    let mut t = tr("I Ulaz: ", "I Input: ");
    t.push(e.input.as_str());
    let t = crate::boxwin::short(t.as_str(), IW - 10);
    chip(IX, IW, t.as_str());
    if e.hears {
        c.rect(HX - 2, 22, HW + 4, 24, GREEN);
    }
    chip(HX, HW, tr("H Slušalice", "H Headphones").as_str());
    chip(QX, QW, if e.c.music { "K 48 kHz stereo" } else { "K 24 kHz mono" });
    let mut t = Txt::new();
    let _ = write!(t, "+ - x{}", e.c.gain);
    chip(GX, GW, t.as_str());
    // The meters: green, amber above -12 dB, red above -3.
    for k in 0..2 {
        let y = 54 + 18 * k as i32;
        c.text(8, y - 1, if k == 0 { "L" } else { "R" }, 1, INK);
        c.rect(24, y, 560, 13, DARK);
        for s in 0..56 {
            let at = s * 100 / 56;
            if at < e.bars[k] {
                let col = if at >= 95 {
                    RED
                } else if at >= 80 {
                    AMBER
                } else {
                    GREEN
                };
                c.rect(25 + s * 10, y + 2, 8, 9, col);
            }
        }
        if e.marks[k] > 0 {
            c.rect(24 + e.marks[k] * 556 / 100, y + 1, 2, 11, PANEL);
        }
    }
    c.rect(590, 54, 42, 31, if e.cut { RED } else { LINE });
    c.text(595, 61, tr("PREK", "CLIP").as_str(), 1, if e.cut { PANEL } else { MUTED });
    // The wave, the newest on the right.
    c.rect(8, 94, 624, 76, DARK);
    let rec = e.does == Does::Records;
    for k in 0..COLS {
        let v = e.wave[(e.col + 1 + k) % COLS] as i32;
        let h = (v * v / 100 * 34 / 100).max(if v > 0 { 1 } else { 0 });
        c.rect(16 + k as i32 * 2, 132 - h, 2, 2 * h + 1, if rec { 0xE86A5C } else { 0x6FB0E0 });
    }
    // What happens, and the time.
    let (state, col) = match e.does {
        Does::Records => (tr("SNIMA", "RECORDING"), RED),
        Does::Waits => (tr("Čeka prvi zvuk", "Waits for the first sound"), AMBER),
        Does::Plays => (tr("Pušta snimak", "Plays the take"), ACCENT),
        Does::Listens if e.tape.is_some() => {
            (tr("Sluša; ništa se ne čuva dok ne pritisneš R", "Listens; nothing is kept until you press R"), GREEN)
        }
        Does::Listens => (tr("Ne sluša", "Does not listen"), MUTED),
    };
    c.rect(12, 182, 14, 14, col);
    c.text(34, 181, state.as_str(), 1, INK);
    let ms = match (&e.reel, &e.tape, &e.play) {
        (Some(r), Some(t), _) => r.ms(t),
        (_, _, Some(p)) => p.fed.min(crate::gramwin::now_ms().saturating_sub(p.start)),
        _ => 0,
    };
    let mut t = Txt::new();
    let _ = write!(t, "{}:{:02}.{}", ms / 60_000, ms / 1000 % 60, ms / 100 % 10);
    c.text(W - 8 - 16 * t.as_str().len() as i32, 176, t.as_str(), 2, if rec { RED } else { INK });
    if let Some(r) = &e.reel {
        let name = part_name(r.base.as_str(), r.part);
        c.text(34, 200, name.as_str(), 1, MUTED);
    }
    // The takes.
    c.rect(8, 220, 624, 19 + LIST as i32 * 16, PANEL);
    c.frame(8, 220, 624, 19 + LIST as i32 * 16, LINE);
    let mut t = tr("Snimci i drugi WAV", "Takes and other WAVs");
    let _ = write!(t, " ({})", e.takes);
    c.text(14, 221, t.as_str(), 1, ACCENT);
    let first = e.sel.saturating_sub(LIST - 1);
    for (row, k) in (first..e.takes.min(first + LIST)).enumerate() {
        let y = 239 + row as i32 * 16;
        if k == e.sel {
            c.rect(10, y - 1, 620, 16, PICK);
        }
        c.text(16, y, take(k), 1, INK);
        // Each take is a lane: how long it is, and its small wave.
        let l = &lanes()[k];
        if l.seen > 0 {
            let mut t = Txt::new();
            let _ = write!(t, "{}:{:02}", l.seconds / 60, l.seconds % 60);
            c.text(352 - 8 * t.as_str().len() as i32, y, t.as_str(), 1, MUTED);
        }
        if l.seen == 1 {
            c.rect(366, y - 1, 2 * LANE as i32 + 4, 15, if k == e.sel { PANEL } else { LINE });
            for (x, v) in l.wave.iter().enumerate() {
                let h = *v as i32 * *v as i32 / 100 * 7 / 100;
                c.rect(368 + 2 * x as i32, y + 6 - h, 2, 2 * h + 1, if k == e.sel { ACCENT } else { MUTED });
            }
        }
    }
    let busy = matches!(e.does, Does::Records | Does::Waits);
    for (k, ((sr, en), key, w)) in BUTTONS.iter().enumerate() {
        let x = button_x(k);
        let word = match (key, e.does) {
            (b'r', _) if busy => tr("R Stani", "R Stop"),
            (b' ', Does::Plays) => tr("Razmak Stani", "Space Stop"),
            _ => tr(sr, en),
        };
        let lit = *key == b'r' && busy || *key == b' ' && e.does == Does::Plays || *key == b'w' && e.c.wait;
        let off = matches!(key, b' ' | b'l' | b'e' | b'x') && (busy || e.takes == 0) || *key == b'w' && busy;
        c.rect(x, BY, *w, 22, if lit { PICK } else { PANEL });
        c.frame(x, BY, *w, 22, if *key == b'r' { RED } else { ACCENT });
        c.text(x + 6, BY + 4, word.as_str(), 1, if off { MUTED } else { INK });
    }
    if e.said.as_str().is_empty() {
        let foot = tr(
            "I ulaz · K kvalitet · + - pojačanje · strelice: snimak · F1 F2 pomoć",
            "I input · K quality · + - gain · arrows: the take · F1 F2 help",
        );
        c.text(8, H - 22, foot.as_str(), 1, MUTED);
    } else {
        c.text(8, H - 22, e.said.as_str(), 1, INK);
    }
}

type Pair = (&'static str, &'static str);

const HELP: [Pair; 13] = [
    ("Sonic Catcher: snimi glas, gitaru, ploču", "Sonic Catcher: record a voice, a guitar, a record"),
    (
        "Prozor sluša da bi video jačinu. Čuva se tek kad pritisneš R.",
        "The window listens to show the level. Only R keeps the sound.",
    ),
    ("R počinje i završava snimak; Razmak pušta izabrani.", "R starts and ends a take; Space plays the chosen one."),
    (
        "I bira ulaz (mikrofon, linijski, USB), K kvalitet:",
        "I chooses the input (microphone, line, USB), K the quality:",
    ),
    ("  48 kHz stereo za muziku, 24 kHz mono za govor.", "  48 kHz stereo for music, 24 kHz mono for speech."),
    (
        "+ i - pojačanje. Najglasnije neka bude žuto, ne crveno.",
        "+ and - the gain. The loudest should be amber, not red.",
    ),
    ("PREK svetli kad je zvuk presečen: smanji pojačanje.", "CLIP lights when the sound was cut: lower the gain."),
    ("H: čuješ ulaz dok snimaš. Samo sa slušalicama.", "H: you hear the input while recording. Headphones only."),
    ("W: snimak počinje sam, od prvog zvuka.", "W: the take begins by itself, with the first sound."),
    (
        "L pravi glasniju kopiju, E otvara ceo snimak za sečenje.",
        "L makes a louder copy, E opens the whole take to cut.",
    ),
    (
        "X briše snimak; ide u Kantu, RESTORE ga vraća.",
        "X deletes the take; it goes to the Bin, RESTORE brings it back.",
    ),
    (
        "Esc zatvara i prestaje da sluša. Isto: UHVATI U ime 10.",
        "Esc closes and stops listening. The same: CATCH TO name 10.",
    ),
    ("F2: priručnik. Bilo koji taster zatvara pomoć.", "F2: the manual. Any key closes the help."),
];

fn menu(e: &Win) -> ([Entry<'static>; 11], [&'static [u8]; 11]) {
    let serbian = crate::dos_lang() >= 2;
    let w = |a: &'static str, b: &'static str| if serbian { a } else { b };
    let busy = matches!(e.does, Does::Records | Does::Waits);
    let some = !busy && e.takes > 0;
    (
        [
            Entry::new(if busy { w("Završi snimak", "End the take") } else { w("Snimaj", "Record") }, "R"),
            Entry::new(
                if e.does == Does::Plays { w("Stani", "Stop") } else { w("Pusti snimak", "Play the take") },
                w("Razmak", "Space"),
            )
            .when(some)
            .then_line(),
            Entry::new(w("Sledeći ulaz", "Next input"), "I").when(!busy),
            Entry::new(w("Kvalitet: glas ili muzika", "Quality: voice or music"), "K").when(!busy),
            Entry::new(w("Čuj ulaz (slušalice)", "Hear the input (headphones)"), "H").when(e.does != Does::Plays),
            Entry::new(w("Počni od prvog zvuka", "Begin with the first sound"), "W").when(!busy).then_line(),
            Entry::new(w("Glasnija kopija", "A louder copy"), "L").when(some),
            Entry::new(w("Uredi", "Edit"), "E").when(some),
            Entry::new(w("Pusti u Sound Box-u", "Play in the Sound Box"), "B").when(!busy),
            Entry::new(w("Obriši", "Delete"), "X").when(some).then_line(),
            Entry::new(w("Podešavanja zvuka", "Sound settings"), "Win+,"),
        ],
        [b"r", b" ", b"i", b"k", b"h", b"w", b"l", b"e", b"b", b"x", &[0, 1]],
    )
}

/// What the window leaves to do once it is closed.
enum Then {
    Nothing,
    Edit(Txt),
    Box,
}

fn window(shell: &mut Shell) {
    crate::boxwin::around(shell, crate::boxwin::Room::Record, window_in);
}

fn window_in(shell: &mut Shell) {
    crate::drawer::close_window();
    let Ok(win) = Window::open("Catcher", W, H) else {
        println!(
            "{}",
            tr(
                "Prozor treba radni sto; bez njega: UHVATI U ime 10.",
                "The window needs the desk; without it: CATCH TO name 10."
            )
        );
        return;
    };
    println!("Sonic Catcher: {}", FOLDER);
    let c = Choice::read();
    let mut e = Win {
        c,
        does: Does::Listens,
        tape: None,
        reel: None,
        wave: [0; COLS],
        col: 0,
        since: 0,
        loud: 0,
        bars: [0; 2],
        marks: [0; 2],
        cut: false,
        takes: find_takes(shell),
        sel: 0,
        play: None,
        said: Txt::new(),
        input: Txt::new(),
        help: false,
        manual: None,
        hears: false,
        out: crate::hifi::Out::new(),
        wait_n: 0,
    };
    if inputs() == 0 {
        e.input = input_name(0);
        e.say("Nijedan ulaz: priključi mikrofon, pa pritisni I.", "No input: plug in a microphone, then press I.");
    } else {
        if e.c.input >= inputs() {
            e.c.input = best_input();
        }
        e.listen();
    }
    let mut then = Then::Nothing;
    let mut ctx = crate::ctxrun::Ctx::new();
    let mut esc = 0u8;
    let mut redraw = true;
    let mut drawn = 0;
    'run: loop {
        while let Some(ev) = ctx.next(&win) {
            let (entries, keys) = menu(&e);
            redraw = true;
            if ctx.take(&ev, &entries, &keys) {
                continue;
            }
            let over = e.help || e.manual.is_some();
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
                    let dy = match k {
                        b'A' => -1,
                        b'B' => 1,
                        _ => 0,
                    };
                    if f && k == b'Q' {
                        e.manual = if e.manual.is_some() { None } else { Some(0) };
                    } else if let Some(top) = e.manual {
                        e.manual = Some((top as i32 + dy).max(0) as usize);
                    } else if f && k == b'P' {
                        e.help = !e.help;
                    } else if e.help {
                        e.help = false;
                    } else if dy != 0 && e.takes > 0 {
                        e.sel = (e.sel as i32 + dy).clamp(0, e.takes as i32 - 1) as usize;
                    }
                }
                Event::Key(b' ') if e.manual.is_some() => e.manual = e.manual.map(|t| t + crate::manview::page(H)),
                Event::Key(k) => {
                    esc = 0;
                    if over {
                        (e.manual, e.help) = (None, false);
                    } else {
                        do_key = Some(k);
                    }
                }
                Event::Wheel(by) if e.manual.is_some() => {
                    e.manual = e.manual.map(|t| (t as i64 - by * 3).max(0) as usize);
                }
                Event::Wheel(by) if !over && e.takes > 0 => {
                    e.sel = (e.sel as i64 - by.signum()).clamp(0, e.takes as i64 - 1) as usize;
                }
                Event::Click { .. } if over => (e.manual, e.help) = (None, false),
                Event::Click { x, y, buttons } => {
                    let right = buttons & 2 != 0;
                    let first = e.sel.saturating_sub(LIST - 1);
                    let row = (y - 239).div_euclid(16);
                    if (239..239 + LIST as i32 * 16).contains(&y) && first + (row as usize) < e.takes {
                        e.sel = first + row as usize;
                    } else if right || buttons & 1 == 0 {
                    } else if (24..44).contains(&y) {
                        do_key = if (IX..IX + IW).contains(&x) {
                            Some(b'i')
                        } else if (HX..HX + HW).contains(&x) {
                            Some(b'h')
                        } else if (QX..QX + QW).contains(&x) {
                            Some(b'k')
                        } else if x >= GX {
                            Some(if x < GX + GW / 2 { b'+' } else { b'-' })
                        } else {
                            None
                        };
                    } else if (BY..BY + 22).contains(&y) {
                        do_key = (0..BUTTONS.len())
                            .find(|&k| (button_x(k)..button_x(k) + BUTTONS[k].2).contains(&x))
                            .map(|k| BUTTONS[k].1);
                    }
                    if right {
                        ctx.open((x, y), &menu(&e).0, (W, H));
                    }
                }
                _ => {}
            }
            let Some(k) = do_key else { continue };
            let busy = matches!(e.does, Does::Records | Does::Waits);
            match k.to_ascii_lowercase() {
                0x1B => break 'run,
                b'r' => e.rec(shell),
                b' ' if !busy => e.hear(shell),
                b'i' => {
                    let n = inputs().max(1);
                    e.change(|c| c.input = (c.input + 1) % n);
                }
                b'k' => e.change(|c| c.music = !c.music),
                b'w' => e.change(|c| c.wait = !c.wait),
                b'h' if e.does != Does::Plays => {
                    let on = !e.hears;
                    e.hears(on);
                    if on {
                        e.say(
                            "Čuješ ulaz: samo sa slušalicama, zvučnici bi zapištali.",
                            "You hear the input: headphones only, speakers would howl.",
                        );
                    } else {
                        e.said = Txt::new();
                    }
                }
                b'+' | b'=' => e.change(|c| c.gain = (c.gain + 1).min(8)),
                b'-' => e.change(|c| c.gain = (c.gain - 1).max(1)),
                b'l' => e.louder(shell),
                b'e' if !busy && e.takes > 0 => {
                    let mut t = Txt::new();
                    let _ = write!(t, "open {}{}", FOLDER, take(e.sel));
                    then = Then::Edit(t);
                    break 'run;
                }
                b'b' if !busy => {
                    then = Then::Box;
                    break 'run;
                }
                b'x' if !busy && e.takes > 0 => {
                    e.quiet();
                    let mut t = Txt::new();
                    let _ = write!(t, "{}{}", FOLDER, take(e.sel));
                    shell.delete(t.as_str());
                    e.takes = find_takes(shell);
                    e.sel = e.sel.min(e.takes.saturating_sub(1));
                    e.said = tr("Obrisano: ", "Deleted: ");
                    e.said.push(t.as_str());
                }
                _ => {}
            }
        }
        if ctx.settle() {
            redraw = true;
        }
        if esc == 1 {
            esc = 0;
            redraw = true;
            if e.manual.is_some() || e.help {
                (e.manual, e.help) = (None, false);
            } else {
                break 'run;
            }
        }
        let lively = e.pull(shell);
        if e.does == Does::Plays {
            e.feed();
        }
        // A take that is seen and not looked at yet: one at a time.
        if !matches!(e.does, Does::Records | Does::Waits) {
            let first = e.sel.saturating_sub(LIST - 1);
            if let Some(k) = (first..e.takes.min(first + LIST)).find(|&k| lanes()[k].seen == 0) {
                look(shell, k);
                redraw = true;
            }
        }
        // The meters move 20 times a second, not more.
        let now = crate::gramwin::now_ms();
        redraw |= (lively || e.does == Does::Plays) && now >= drawn + 50;
        if core::mem::take(&mut redraw) {
            drawn = now;
            draw(&win.canvas, &e);
            if e.help {
                let c = &win.canvas;
                c.rect(40, 40, W - 80, H - 100, PANEL);
                c.frame(40, 40, W - 80, H - 100, ACCENT);
                for (k, (sr, en)) in HELP.iter().enumerate() {
                    c.text(52, 48 + k as i32 * 22, tr(sr, en).as_str(), 1, if k == 0 { ACCENT } else { INK });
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
        neo_rt::sleep(2);
    }
    // A take that is still running is kept, not lost.
    if matches!(e.does, Does::Records | Does::Waits) {
        e.end(shell);
        println!("{}", e.said);
    }
    if e.hears {
        e.hears(false);
    }
    drop(e);
    let _ = win.close();
    match then {
        Then::Nothing => {}
        Then::Edit(t) if crate::boxwin::inside() => crate::boxwin::go(crate::boxwin::Room::Edit, t.as_str()),
        Then::Edit(t) => crate::boxwin::open(shell, crate::boxwin::Room::Edit, t.as_str()),
        Then::Box => crate::gramwin::gramophone(shell, FOLDER),
    }
}

// --------------------------------------------------------------- manual, lesson

const MANUAL: [Pair; 10] = [
    ("Slušalice: H pušta ulaz u kartu dok slušaš i snimaš, sa malim kašnjenjem. Samo sa slušalicama: zvučnici bi se čuli u mikrofonu i zapištali. Svaki snimak u spisku ima svoj mali talas i dužinu.", "Headphones: H sends the input to the sound card while you listen and record, a little late. With headphones only: the microphone would hear the speakers and howl. Each take in the list has its own small wave and length."),
    ("Sonic Catcher je deo Hi Fi Sound Box-a za snimanje: glas, instrument, gramofon ili kasetofon. Otvaranje: Neo meni › Programi › Hi Fi Sound Box › Snimi zvuk, ili UHVATI.", "Sonic Catcher is the recording part of Hi Fi Sound Box: a voice, an instrument, a turntable or a tape deck. Opening: Neo menu › Programs › Hi Fi Sound Box › Record sound, or CATCH."),
    ("Privatnost: Neo sluša samo dok je ovaj prozor otvoren ili dok komanda snima, a čuva tek posle R. PRIVACY ON to sasvim zabranjuje. Snimanje koje niko ne čita samo se gasi posle tri sekunde.", "Privacy: Neo listens only while this window is open or a command records, and keeps only after R. PRIVACY ON forbids it altogether. A recording nobody reads stops by itself after three seconds."),
    ("Ulazi: I ide redom kroz mikrofone i linijske ulaze zvučne karte i USB mikrofone (i mikrofon veb kamere). Linijski (plavi) je za kasetofon, sintisajzer i pojačalo; mikrofon (roze) za mikrofon.", "Inputs: I goes through the microphones and line inputs of the sound card and USB microphones (a webcam's too). Line in (blue) is for a tape deck, a synthesiser and an amplifier; the microphone jack (pink) for a microphone."),
    ("Jačina: govori kao što ćeš snimati i gledaj merače. Najglasnije mesto neka dođe do žutog; ako PREK zasvetli, smanji pojačanje (-). Pojačanje ide od 1 do 8 puta.", "Level: speak as you will in the recording and watch the meters. The loudest place should reach amber; if CLIP lights, lower the gain (-). The gain goes from 1 to 8 times."),
    ("Kvalitet: K menja 48 kHz stereo (muzika, 11 MB u minutu) i 24 kHz mono (govor, 3 MB u minutu), sve u 16 bita.", "Quality: K changes between 48 kHz stereo (music, 11 MB a minute) and 24 kHz mono (speech, 3 MB a minute), both in 16 bits."),
    ("Dugi snimci: snimak se piše u delovima od 4 MB, pa se posle 21 sekunde muzike ili 87 sekundi govora nastavlja u ime_2, ime_3, bez rupe. Hi Fi Sound Box ih pušta redom, a soba Uredi ih otvara kao jedan zvuk.", "Long takes: a take is written in parts of 4 MB, so after 21 seconds of music or 87 of speech the take goes on in name_2, name_3, without a gap. Hi Fi Sound Box plays them in order, and the room Edit opens them as one sound."),
    ("Posle snimanja: Razmak pušta, L pravi glasniju kopiju (original ostaje), E otvara ceo snimak u sobi Uredi (i ako ima više delova) za sečenje i efekte, B otvara Hi Fi Sound Box, X briše (u Kantu; RESTORE vraća).", "After recording: Space plays, L makes a louder copy (the first stays), E opens the whole take in the Edit room (all its parts) for cutting and effects, B the Hi Fi Sound Box, X deletes (to the Bin; RESTORE brings it back)."),
    ("Bez prozora: UHVATI SPISAK, UHVATI SA 2, UHVATI PROBA 5, UHVATI U intervju 60, UHVATI CEKAJ DA (snimak počinje od prvog zvuka). Isto iz Neo BASIC-a: CATCH \"TO intervju 60\".", "Without the window: CATCH LIST, CATCH FROM 2, CATCH TEST 5, CATCH TO interview 60, CATCH WAIT ON (a take begins with the first sound). The same from Neo BASIC: CATCH \"TO interview 60\"."),
    ("Još nema: više traka odjednom, snimanja uz pesmu, biranja najboljih delova i traka u Produkciji.", "Not yet: several tracks at once, recording along with a song, choosing the best parts, and takes as tracks in Production."),
];

pub(crate) const LESSON: [Pair; 5] = [
    (
        "1/5: Priključi mikrofon i otkucaj UHVATI. Pričaj: zeleni merači skaču.",
        "1/5: Plug in a microphone and type CATCH. Talk: the green meters jump.",
    ),
    (
        "2/5: Ako stoje, pritisni I za drugi ulaz. Ako su niski, pritisni + dvaput.",
        "2/5: If they stand still, press I for another input. If they are low, press + twice.",
    ),
    ("3/5: Pritisni R, reci dan i svoje ime, pa opet R.", "3/5: Press R, say the day and your name, then R again."),
    (
        "4/5: Razmak: čuješ snimak. L pravi glasniju kopiju, original ostaje.",
        "4/5: Space: you hear the take. L makes a louder copy, the first stays.",
    ),
    (
        "5/5: E otvara snimak u Talasu da odsečeš tišinu; Esc zatvara i prestaje da sluša.",
        "5/5: E opens the take in Wave to cut the silence; Esc closes and stops listening.",
    ),
];

pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("Sonic Catcher · priručnik (F2)", "Sonic Catcher · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &MANUAL),
        (("Lekcija: moj prvi snimak", "Lesson: my first recording"), &LESSON),
    ],
};

pub fn manual() {
    println!("{}", tr("Sonic Catcher · priručnik", "Sonic Catcher · manual"));
    for (k, p) in MANUAL.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(p.0, p.1).as_str());
    }
    println!("{}", tr("Lekcija: UCI CATCHER.", "A lesson: LEARN CATCHER."));
}

pub fn learn() {
    println!("{}", tr("Lekcija: moj prvi snimak.", "Lesson: my first recording."));
    for p in &LESSON {
        println!("  {}", tr(p.0, p.1).as_str());
    }
}
