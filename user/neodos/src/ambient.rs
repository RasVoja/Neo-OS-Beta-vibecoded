//! `AMBIENT` / `AMBIJENT` (step 1471): a quiet bed of sound while you
//! work, and the state of the system as sound. Both are off until you
//! turn them on.
//!
//! - `AMBIENT`: what plays now and the choices.
//! - `AMBIENT RAIN|SEA|CAFE|KAFANA|RADIO` (SR `KISA|MORE|KAFE|KAFANA|
//!   RADIO`), `LOOK` (SR `IZGLED`) the one that goes with the look, `OFF`
//!   (SR `ISKLJUCENO`), `TOGGLE` (SR `PROMENI`) the last one on and off.
//!   Kept in `ENVARC:ambient`.
//! - `AMBIENT VOLUME <0-100>` (SR `GLASNOCA`): `ENVARC:ambientvolume`.
//! - `AMBIENT STATE ON|OFF|TEST` (SR `STANJE`): copying many files is a
//!   tone that rises to the end, a nearly full disk a low one. Kept in
//!   `ENVARC:statesound`.
//!
//! It is quiet by itself in Quiet, in Focus, and in the Silent and Meeting
//! sound profiles, and comes back after them. Fortress makes the sound
//! (`neo-sound.library`, `hardware` call 54): on USB sound it lies under
//! the music, on the sound chip it plays while nothing else does.
//!
//! Inspired by: Calm Technology (Mark Weiser and John Seely Brown, Xerox
//! PARC, 1995), environments records (Irv Teibel, 1969), the Amiga's disk
//! click as a sign of work (Commodore, 1985).

use crate::looks::now_text;
use crate::{setenv, tr, var_text, Txt, KEYBOARD};
use neo_rt::println;
use neo_sound::bed::{bed_number, bed_of_look, BEDS};

pub fn volume() -> u8 {
    var_text("ambientvolume").and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(30).min(100)
}

/// The bed that is chosen, whether or not something keeps it quiet.
fn chosen() -> Option<usize> {
    let t = var_text("ambient")?.trim();
    if t.eq_ignore_ascii_case("look") {
        let look = var_text("look").unwrap_or("");
        return Some(bed_of_look(look.split_whitespace().next().unwrap_or("")));
    }
    bed_number(t)
}

/// What keeps the desk quiet now, if anything.
fn hushed() -> Option<Txt> {
    let quiet = now_text(b"quietbefore");
    if !quiet.is_empty() && quiet != "none" || crate::puma::quiet() {
        return Some(tr("Tišina je uključena", "Quiet is on"));
    }
    if crate::modes::focus_on() {
        return Some(tr("Fokus je uključen", "Focus is on"));
    }
    let profile = now_text(b"soundprofile").split(' ').next().unwrap_or("");
    if ["silent", "meeting"].iter().any(|p| profile.eq_ignore_ascii_case(p)) {
        return Some(tr("zvučni profil je Tiho ili Sastanak", "the sound profile is Silent or Meeting"));
    }
    None
}

fn state_on() -> bool {
    var_text("statesound").is_some_and(|t| t.trim().eq_ignore_ascii_case("on"))
}

/// Tells Fortress what to play and the desk what Prefs shows; from SETENV,
/// so at start and after every change of the profiles too.
pub fn apply_env(name: &str, _text: &str) {
    let ours = ["ambient", "ambientvolume", "statesound", "look", "quietbefore", "dnd", "focus", "soundprofile"];
    if ours.iter().any(|n| name.eq_ignore_ascii_case(n)) {
        apply();
    }
}

/// What Fortress was told last: 0 nothing yet or off, else the bed's
/// number from 1 and its volume from bit 8.
static LAST: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

fn apply() {
    let bed = chosen();
    let look = var_text("ambient").is_some_and(|t| t.trim().eq_ignore_ascii_case("look"));
    let shown = match bed {
        None => 0,
        Some(_) if look => BEDS.len() + 1,
        Some(k) => k + 1,
    };
    neo_rt::tell_desk(neo_rt::LOOK_FX, 21, shown as u64 | (volume() as u64) << 8 | (state_on() as u64) << 16);
    let bed = bed.filter(|_| hushed().is_none());
    // Only when it changes; and nothing at all until it is first used.
    let now = bed.map_or(0, |k| k as u32 + 1 | (volume() as u32) << 8);
    if LAST.swap(now, core::sync::atomic::Ordering::Relaxed) == now {
        return;
    }
    let mut line = Txt::new();
    match bed {
        Some(k) => {
            let mut d = [0u8; 20];
            line.push(BEDS[k].0);
            line.push(" ");
            line.push(crate::bridges::num(volume() as u64, &mut d));
        }
        None => line.push("off"),
    }
    let mut buf = [0u8; 160];
    let b = line.as_str().as_bytes();
    buf[..b.len()].copy_from_slice(b);
    let _ = neo_rt::hardware(KEYBOARD, neo_rt::HW_AMBIENT, &mut buf);
}

fn show() {
    match chosen() {
        None => println!("{}", tr("Ambijentalni zvuk: isključen.", "Ambient sound: off.")),
        Some(k) => {
            println!(
                "{} {}, {} {} %",
                tr("Ambijentalni zvuk:", "Ambient sound:"),
                tr(BEDS[k].2, BEDS[k].3),
                tr("glasnoća", "volume"),
                volume()
            );
            if let Some(why) = hushed() {
                println!("  {}: {}", tr("sada ćuti", "quiet for now"), why.as_str());
            } else {
                let mut buf = [0u8; 160];
                let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_AMBIENT, &mut buf).unwrap_or(0).min(buf.len());
                let said = core::str::from_utf8(&buf[..n]).unwrap_or("");
                if said.contains("no sound card") {
                    println!("  {}", tr("nema zvučne karte (SOUND kaže zašto)", "no sound card (SOUND tells why)"));
                } else if said.contains("sound chip") {
                    println!("  {}", tr("svira kad ništa drugo ne svira", "plays while nothing else plays"));
                } else if said.contains("USB") {
                    println!("  {}", tr("ispod muzike, na USB zvuku", "under the music, on USB sound"));
                }
            }
        }
    }
    println!(
        "{} {}",
        tr("Stanje kao zvuk:", "State as sound:"),
        if state_on() { tr("uključeno", "on") } else { tr("isključeno", "off") }
    );
    println!("AMBIENT RAIN|SEA|CAFE|KAFANA|RADIO|LOOK|OFF, VOLUME 0-100, STATE ON|OFF|TEST");
}

fn keep(name: &str, value: &str) {
    let mut line = Txt::new();
    for p in ["save ", name, " ", value] {
        line.push(p);
    }
    setenv(line.as_str());
}

pub fn command(arg: &str) {
    let (first, rest) = arg.trim().split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg.trim(), ""));
    let is = |words: &[&str]| words.iter().any(|w| first.eq_ignore_ascii_case(w));
    if first.is_empty() {
        return show();
    }
    if is(&["volume", "glasnoca", "glasnoća"]) {
        let Ok(v) = rest.trim_end_matches('%').trim().parse::<u64>() else {
            return println!("AMBIENT VOLUME 0-100");
        };
        let mut d = [0u8; 20];
        keep("ambientvolume", crate::bridges::num(v.min(100), &mut d));
        return show();
    }
    if is(&["state", "stanje"]) {
        if ["test", "proba"].iter().any(|w| rest.eq_ignore_ascii_case(w)) {
            for k in 1..=8 {
                tone(progress_hz(k, 8), 110);
                neo_rt::sleep(25);
            }
            tone(FULL_HZ, 500);
            return println!(
                "{}",
                tr(
                    "Osam tonova naviše: kopiranje do kraja. Dubok ton: disk je skoro pun.",
                    "Eight tones going up: copying to the end. The low one: the disk is nearly full."
                )
            );
        }
        let on = ["on", "da", "uklj"].iter().any(|w| rest.eq_ignore_ascii_case(w));
        if !on && !["off", "ne", "isklj"].iter().any(|w| rest.eq_ignore_ascii_case(w)) {
            return println!("AMBIENT STATE ON|OFF|TEST");
        }
        keep("statesound", if on { "on" } else { "off" });
        return show();
    }
    if is(&["off", "isklj", "iskljuceno", "isključeno"]) {
        if let Some(t) = var_text("ambient").map(str::trim).filter(|t| !t.eq_ignore_ascii_case("off")) {
            let mut last = Txt::new();
            last.push(t);
            keep("ambientlast", last.as_str());
        }
        keep("ambient", "off");
        return show();
    }
    if is(&["toggle", "promeni", "on", "uklj"]) {
        if chosen().is_some() && is(&["toggle", "promeni"]) {
            return command("off");
        }
        let mut last = Txt::new();
        last.push(var_text("ambientlast").map(str::trim).filter(|t| !t.is_empty()).unwrap_or("rain"));
        return command(last.as_str());
    }
    if is(&["look", "izgled"]) {
        keep("ambient", "look");
        return show();
    }
    let Some(k) = bed_number(first) else {
        println!("{} {}", tr("Nema takvog ambijenta:", "No ambient sound called"), first);
        return println!("AMBIENT RAIN|SEA|CAFE|KAFANA|RADIO|LOOK|OFF");
    };
    keep("ambient", BEDS[k].0);
    show();
}

// ------------------------------------------------------ state as sound

/// A nearly full disk.
const FULL_HZ: u32 = 98;
/// Less than this free is nearly full.
const NEARLY_FULL: u64 = 64 << 20;

/// The tone for `done` of `total`: from 220 Hz, an octave and a half up,
/// in steps of a pentatonic scale.
fn progress_hz(done: u64, total: u64) -> u32 {
    const UP: [u32; 8] = [220, 262, 294, 330, 392, 440, 523, 587];
    UP[(done * 8 / total.max(1)).clamp(1, 8) as usize - 1]
}

static mut TONE: [i16; neo_sound::MAX_SAMPLES] = [0; neo_sound::MAX_SAMPLES];

fn tone(hz: u32, ms: u32) {
    // One thread; the buffer lives for one call.
    let b = unsafe { &mut *core::ptr::addr_of_mut!(TONE) };
    let n = neo_sound::render(neo_sound::Voice::Sine, 2, &[(hz, ms)], b).min(neo_sound::RATE);
    neo_sound::level(&mut b[..n], volume().max(20));
    let _ = neo_rt::play_moment(KEYBOARD, &mut b[..n]);
}

/// Copying many files: a soft tone each time an eighth more is done.
pub struct Rising {
    said: u64,
}

impl Rising {
    pub fn new() -> Rising {
        Rising { said: 0 }
    }

    pub fn at(&mut self, done: u64, total: u64) {
        let step = done * 8 / total.max(1);
        if total < 4 || step <= self.said || !state_on() || hushed().is_some() {
            return;
        }
        self.said = step;
        tone(progress_hz(done, total), 110);
    }
}

/// After writing to a disk: a low tone and a line when it is nearly full.
pub fn disk_state(name: &str, volume: neo_rt::Handle) {
    if !state_on() || ["RAM", "RAD"].contains(&name) {
        return;
    }
    let Ok((true, free)) = neo_rt::volume_status(volume) else { return };
    if free >= NEARLY_FULL {
        return;
    }
    if hushed().is_none() {
        tone(FULL_HZ, 500);
    }
    println!(
        "{} {}: {} MiB {}",
        tr("Disk je skoro pun:", "The disk is nearly full:"),
        name,
        free >> 20,
        tr("slobodno", "free")
    );
}
