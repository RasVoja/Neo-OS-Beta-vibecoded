//! Sound coming in (step 889, first part): what Sonic Catcher records.
//!
//! One recording at a time, 16-bit stereo, from a jack of the HD Audio
//! card (its own ring in memory, written by the card and read here by the
//! card's position) or from a USB card or microphone (`usbaudio` brings
//! the packets, they wait in `CAME`). A program asks through `hardware`
//! call 56 (`neo_rt::HW_SOUND_IN` says how); only Neo DOS may, and nothing
//! listens until it does. A recording nobody reads for three seconds stops
//! by itself, so a closed program never leaves a microphone on.
//!
//! Inspired by: AudioMaster and the Amiga samplers on the parallel port
//! (1987), the Sound Blaster's DMA recording (1989), AHI's recording
//! (1996).

use crate::sync::SpinLock;
use crate::{hda, usbaudio};
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};

/// 0 nothing, 1 HD Audio, 2 USB.
static ON: AtomicU32 = AtomicU32::new(0);
/// The HD Audio stream's registers.
static SD: AtomicUsize = AtomicUsize::new(0);
/// When a program last read (timer ticks, 10 ms).
static READ: AtomicU64 = AtomicU64::new(0);
/// Frames that came and nobody took in time.
static LOST: AtomicU32 = AtomicU32::new(0);
/// The HD Audio ring's address and where reading goes on.
static RING: SpinLock<(u64, usize)> = SpinLock::new((0, 0));
/// USB samples that wait, two seconds at most.
static CAME: SpinLock<VecDeque<[i16; 2]>> = SpinLock::new(VecDeque::new());
const WAIT: usize = 96_000;
/// Ticks after which an unread recording stops, and the ring's length in
/// ticks, a little less (1.36 s).
const FORGOTTEN: u64 = 300;
const AROUND: u64 = 130;

fn now() -> u64 {
    crate::sched::TICKS.load(Ordering::Relaxed)
}

/// Called by the timer: a recording nobody reads stops.
pub fn tick(now: u64) {
    if ON.load(Ordering::Relaxed) != 0 && now.saturating_sub(READ.load(Ordering::Relaxed)) > FORGOTTEN {
        halt();
    }
}

/// Stops what records (no locks, so the timer may).
fn halt() {
    match ON.swap(0, Ordering::AcqRel) {
        1 => hda::stop_input(SD.load(Ordering::Relaxed)),
        2 => usbaudio::stop_recording(),
        _ => {}
    }
}

/// The USB device was pulled out.
pub fn gone() {
    let _ = ON.compare_exchange(2, 0, Ordering::AcqRel, Ordering::Relaxed);
}

/// Samples of a USB input.
pub fn came(alt: &usbaudio::Alt, bytes: &[u8]) {
    let mut q = CAME.lock();
    for f in bytes.chunks_exact(alt.channels as usize * alt.subslot as usize) {
        if q.len() < WAIT {
            q.push_back(usbaudio::frame16(alt, f));
        } else {
            LOST.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// The inputs, a line each: `<n> mic|line|digital|other back|front|usb|-
/// in|out|- <port>`.
fn list() -> String {
    use core::fmt::Write;
    let mut t = String::new();
    let mut n = 0;
    for (mic, place, seen) in hda::inputs() {
        let _ = writeln!(
            t,
            "{} {} {} {} hda",
            n,
            if mic { "mic" } else { "line" },
            match place {
                1 => "back",
                2 => "front",
                _ => "-",
            },
            match seen {
                Some(true) => "in",
                Some(false) => "out",
                None => "-",
            }
        );
        n += 1;
    }
    for (kind, port, card) in usbaudio::inputs() {
        let what = match kind {
            0x0200..=0x02FF | 0x0400..=0x04FF => "mic",
            0x0601 | 0x0603 => "line",
            0x0602 | 0x0605..=0x0607 => "digital",
            _ => "other",
        };
        let _ = writeln!(t, "{} {} {} - usb {}", n, what, if card { "card" } else { "usb" }, port);
        n += 1;
    }
    t
}

/// SOUND's line about the inputs.
pub fn listing() -> String {
    match list().lines().count() {
        0 => String::new(),
        n => alloc::format!("Sound in: {} (CATCH LIST names them, step 889).\n", n),
    }
}

fn start(k: usize) -> Result<u32, &'static str> {
    if ON.load(Ordering::Acquire) != 0 {
        if now().saturating_sub(READ.load(Ordering::Relaxed)) < 50 {
            return Err("a recording is going on already");
        }
        halt();
    }
    LOST.store(0, Ordering::Relaxed);
    CAME.lock().clear();
    READ.store(now(), Ordering::Relaxed);
    let own = hda::inputs().len();
    if k < own {
        let (sd, ring) = hda::start_input(k)?;
        SD.store(sd, Ordering::Relaxed);
        // A converter that just woke up clicks: its first 60 ms are left out.
        crate::sched::sleep(6);
        *RING.lock() = (ring, hda::input_at(sd) & !3);
        READ.store(now(), Ordering::Relaxed);
        ON.store(1, Ordering::Release);
        return Ok(48_000);
    }
    let rate = usbaudio::record(k - own)?;
    crate::sched::sleep(6);
    CAME.lock().clear();
    READ.store(now(), Ordering::Relaxed);
    ON.store(2, Ordering::Release);
    Ok(rate)
}

/// What came since the last time, whole frames only.
fn read(b: &mut [u8]) -> usize {
    let t = now();
    let before = READ.swap(t, Ordering::Relaxed);
    let room = b.len() & !3;
    match ON.load(Ordering::Acquire) {
        1 => {
            let mut g = RING.lock();
            let at = hda::input_at(SD.load(Ordering::Relaxed)) & !3;
            if t.saturating_sub(before) >= AROUND {
                // The card went all the way round: what is there is mixed
                // old and new, so listening goes on from now.
                LOST.fetch_add((t - before) as u32 * 480, Ordering::Relaxed);
                g.1 = at;
                return 0;
            }
            let have = (at + hda::IN_BYTES - g.1) % hda::IN_BYTES;
            let n = have.min(room);
            for (k, out) in b[..n].iter_mut().enumerate() {
                *out = unsafe { ((g.0 as usize + (g.1 + k) % hda::IN_BYTES) as *const u8).read_volatile() };
            }
            g.1 = (g.1 + n) % hda::IN_BYTES;
            // What did not fit stays in the ring; the clock of `AROUND`
            // counts from this read, so a small buffer must be read often.
            n
        }
        2 => {
            let mut q = CAME.lock();
            let n = q.len().min(room / 4);
            for (f, out) in q.drain(..n).zip(b.chunks_exact_mut(4)) {
                out[..2].copy_from_slice(&f[0].to_le_bytes());
                out[2..].copy_from_slice(&f[1].to_le_bytes());
            }
            4 * n
        }
        _ => 0,
    }
}

/// `hardware` call 56; the length of the answer in `b`.
pub fn call(b: &mut [u8]) -> usize {
    let end = b.iter().take(32).position(|&c| c == 0).unwrap_or(b.len().min(32));
    let mut words = [0u8; 32];
    words[..end].copy_from_slice(&b[..end]);
    let ask = core::str::from_utf8(&words[..end]).unwrap_or("");
    let said: String = match ask {
        "read" => return read(b),
        "list" => list(),
        "stop" => {
            halt();
            String::from("ok")
        }
        "lost" => alloc::format!(
            "{} {}",
            LOST.load(Ordering::Relaxed),
            match ON.load(Ordering::Relaxed) {
                0 => "off",
                2 if usbaudio::record_stalled(now()) => "quiet",
                _ => "on",
            }
        ),
        _ => match ask.strip_prefix("start ").and_then(|n| n.trim().parse::<usize>().ok()) {
            Some(k) => match start(k) {
                Ok(rate) => alloc::format!("ok {}", rate),
                Err(e) => alloc::format!("error {}", e),
            },
            None => String::from("error words: list, start <n>, read, lost, stop"),
        },
    };
    let bytes: Vec<u8> = said.into_bytes();
    let n = bytes.len().min(b.len());
    b[..n].copy_from_slice(&bytes[..n]);
    n
}
