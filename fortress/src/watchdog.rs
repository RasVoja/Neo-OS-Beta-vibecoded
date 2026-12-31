//! The freeze finder (S-184 test: "the system still freezes after a
//! while, how do we find the cause?").
//!
//! Two watchmen, both always on and both cheap:
//!
//! 1. **A lock that never comes free.** Every kernel lock (`sync.rs`)
//!    remembers where it was taken (file and line). A processor that
//!    waits for one much longer than any real use takes (a few seconds
//!    of spinning) has found a deadlock: the whole PC stops, the
//!    mouse too, since interrupts are off while a lock is held. The
//!    waiter writes both places (where it waits, where the lock was taken)
//!    to the serial port and in a red box at the top of the screen,
//!    without the heap and without another lock.
//! 2. **A desk that stops drawing.** The display service beats once a
//!    second (HW 59 "beat"). When ten seconds pass with no beat, the timer
//!    writes down which threads used the processor in that time and in what
//!    state the desk is (waiting for something, or busy in a loop), the
//!    free memory, and shows the same box. When the desk beats again the
//!    record stays, marked "came back after n s".
//!
//! 3. **A desk that ends** (round 101): the display service is started
//!    again by its keeper (display.rs); one that stopped drawing is ended
//!    first. The programs and what is written in them stay.
//!
//! `HANGS` (*ZASTOJ*) in Neo DOS shows the last record; the boot log
//! (`BOOTLOG`) has it too. A photo of the red box is enough to find the
//! line of code. Inspired by: the Linux kernel's lockdep and soft-lockup
//! watchdog (2006, 2008), the Amiga's Enforcer reports (1992).

use core::fmt::Write;
use core::panic::Location;
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

/// Spins a lock may wait before it counts as stuck (a few seconds; real
/// use is microseconds). Programs run on the first processor only and a
/// held lock keeps interrupts off, so a wait there is a deadlock for sure;
/// across processors (kernel jobs) it would be a lock held for seconds.
static STUCK_SPINS: AtomicU64 = AtomicU64::new(1 << 28);
/// The spins a lock waits before it counts as stuck.
#[inline]
pub fn stuck_spins() -> u64 {
    STUCK_SPINS.load(Ordering::Relaxed)
}
/// Fewer spins for the boot test under QEMU without hardware help.
pub fn test_spins() {
    STUCK_SPINS.store(1 << 20, Ordering::Relaxed);
}
/// Seconds without a beat from the desk before it counts as frozen.
const DESK_QUIET_SECS: u64 = 10;
/// Threads remembered at each beat.
const MAX_THREADS: usize = 24;

/// Text without the heap: a fixed buffer, cut when full.
pub struct Line<const N: usize> {
    buf: [u8; N],
    n: usize,
}

impl<const N: usize> Line<N> {
    pub const fn new() -> Self {
        Line { buf: [0; N], n: 0 }
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.n]).unwrap_or("")
    }
}

impl<const N: usize> Write for Line<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &b in s.as_bytes() {
            if self.n < N {
                self.buf[self.n] = b;
                self.n += 1;
            }
        }
        Ok(())
    }
}

/// The last record, as text (written once per event, read by HANGS).
static mut RECORD: Line<1024> = Line::new();
/// 0 nothing yet, 1 a record is being written, 2 ready.
static RECORD_STATE: AtomicUsize = AtomicUsize::new(0);
static LOCK_REPORTED: AtomicBool = AtomicBool::new(false);

static DESK_BEAT: AtomicU64 = AtomicU64::new(0);
/// The tick the desk went quiet at, while it is quiet (0 otherwise).
static DESK_QUIET_FROM: AtomicU64 = AtomicU64::new(0);
/// The threads' ticks at the last beat (id, ticks).
static mut AT_BEAT: [(u64, u64); MAX_THREADS] = [(0, 0); MAX_THREADS];
static AT_BEAT_N: AtomicUsize = AtomicUsize::new(0);

fn uptime_secs() -> u64 {
    crate::sched::TICKS.load(Ordering::Relaxed) / crate::arch::HZ as u64
}

/// Writes `lines` to the serial port and into the box on the screen.
/// `raw`: straight to the port, no lock (the console's lock may be the
/// stuck one); otherwise through the boot log, so BOOTLOG keeps it.
fn shout(lines: &[&str], raw: bool) {
    for l in lines {
        if raw {
            for &b in l.as_bytes() {
                crate::arch::putc(b);
            }
            crate::arch::putc(b'\r');
            crate::arch::putc(b'\n');
        } else {
            crate::kprintln!("hangs: {}", l);
        }
    }
    crate::fbcon::banner(lines);
}

/// Keeps `lines` as the record HANGS shows.
fn keep(lines: &[&str]) {
    if RECORD_STATE.swap(1, Ordering::Acquire) == 1 {
        return;
    }
    // Only one writer: the state is 1 while it writes.
    let r = unsafe { &mut *core::ptr::addr_of_mut!(RECORD) };
    *r = Line::new();
    for l in lines {
        let _ = writeln!(r, "{}", l);
    }
    RECORD_STATE.store(2, Ordering::Release);
}

/// A lock waited for too long (sync.rs): where it waits, where it was taken.
#[cold]
pub fn lock_stuck(waits_at: &'static Location<'static>, taken_at: Option<&'static Location<'static>>) {
    if LOCK_REPORTED.swap(true, Ordering::Relaxed) {
        return;
    }
    let mut a: Line<120> = Line::new();
    let mut b: Line<120> = Line::new();
    let mut c: Line<120> = Line::new();
    let _ = write!(a, "Waits at:  {}:{}", waits_at.file(), waits_at.line());
    match taken_at {
        Some(t) => {
            let _ = write!(b, "Taken at:  {}:{} (never let go)", t.file(), t.line());
        }
        None => {
            let _ = write!(b, "Taken at:  (not known)");
        }
    }
    let _ = write!(c, "Up {} s, processor {}.", uptime_secs(), crate::arch::cpu());
    let lines = [
        "FREEZE: a kernel lock is never let go (deadlock).",
        a.as_str(),
        b.as_str(),
        c.as_str(),
        "Take a photo of this box, then press Reset. HANGS shows it if Neo goes on.",
    ];
    shout(&lines, true);
    keep(&lines);
}

/// HW 59 "beat": the desk drew a frame (about once a second).
pub fn desk_beat() {
    let now = crate::sched::TICKS.load(Ordering::Relaxed);
    let was_quiet = DESK_QUIET_FROM.swap(0, Ordering::Relaxed);
    DESK_BEAT.store(now, Ordering::Relaxed);
    if was_quiet != 0 && RECORD_STATE.load(Ordering::Acquire) == 2 {
        // The desk came back: say so under the record.
        if RECORD_STATE.compare_exchange(2, 1, Ordering::Acquire, Ordering::Relaxed).is_ok() {
            let r = unsafe { &mut *core::ptr::addr_of_mut!(RECORD) };
            let _ = writeln!(r, "The desk came back after {} s.", (now - was_quiet) / crate::arch::HZ as u64);
            RECORD_STATE.store(2, Ordering::Release);
        }
    }
    let mut list = [(0u64, "", 0u64, ""); MAX_THREADS];
    if let Some(n) = crate::sched::snapshot(&mut list) {
        // Only the desk's thread beats, one call at a time.
        let at = unsafe { &mut *core::ptr::addr_of_mut!(AT_BEAT) };
        for (k, t) in list[..n].iter().enumerate() {
            at[k] = (t.0, t.2);
        }
        AT_BEAT_N.store(n, Ordering::Relaxed);
    }
}

/// What the display service printed last ("panic: ..."): its last words,
/// for the record.
static LAST_WORDS: crate::sync::SpinLock<Line<200>> = crate::sync::SpinLock::new(Line::new());

/// The display service prints `text` (syscall.rs).
pub fn desk_says(text: &[u8]) {
    let mut w = LAST_WORDS.lock();
    if text.starts_with(b"panic: ") {
        *w = Line::new();
    }
    if text.starts_with(b"panic: ") || !w.as_str().is_empty() {
        let _ = w.write_str(core::str::from_utf8(text).unwrap_or("?").trim_end_matches('\n'));
    }
}

/// The desk ended and starts again, for the `n`th time (display.rs).
pub fn desk_back(n: usize) {
    let hz = crate::arch::HZ as u64;
    let now = crate::sched::TICKS.load(Ordering::Relaxed);
    let stuck = DESK_QUIET_FROM.swap(0, Ordering::Relaxed) != 0;
    DESK_BEAT.store(0, Ordering::Relaxed);
    let words = core::mem::replace(&mut *LAST_WORDS.lock(), Line::new());
    let mut a: Line<260> = Line::new();
    let _ = match (stuck, words.as_str()) {
        (true, _) => write!(a, "Why: it did not draw for {} seconds, so it was ended.", DESK_QUIET_SECS),
        (_, "") => write!(a, "Why: not known; GURU in Neo DOS may say more."),
        (_, w) => write!(a, "Why: {}", w),
    };
    let mut b: Line<120> = Line::new();
    let _ = write!(b, "Up {} s, comeback {} since the start.", now / hz, n);
    let lines = ["The desk stopped and was started again; the programs went on.", a.as_str(), b.as_str()];
    for l in lines {
        crate::kprintln!("hangs: {}", l);
    }
    keep(&lines);
}

/// The desk cannot be kept running: say so on the screen.
pub fn desk_lost() {
    DESK_BEAT.store(0, Ordering::Relaxed);
    shout(
        &[
            "The desk stopped again and again; it is not started any more.",
            "Neo DOS goes on: HANGS says why, Shift+Alt+Alt starts Neo again.",
        ],
        false,
    );
}

/// The desk ends on purpose (shut down, restart): no beats are awaited
/// until it beats again.
pub fn desk_stopped() {
    DESK_BEAT.store(0, Ordering::Relaxed);
}

/// Once a second from the timer: has the desk gone quiet?
pub fn each_second(now: u64) {
    let beat = DESK_BEAT.load(Ordering::Relaxed);
    let hz = crate::arch::HZ as u64;
    if beat == 0 || now.saturating_sub(beat) < DESK_QUIET_SECS * hz || DESK_QUIET_FROM.load(Ordering::Relaxed) != 0 {
        return;
    }
    DESK_QUIET_FROM.store(beat, Ordering::Relaxed);
    let mut list = [(0u64, "", 0u64, ""); MAX_THREADS];
    let Some(n) = crate::sched::snapshot(&mut list) else { return };
    // Who used the processor since the last beat, the busiest first.
    let at = unsafe { &*core::ptr::addr_of!(AT_BEAT) };
    let before = &at[..AT_BEAT_N.load(Ordering::Relaxed)];
    let mut used = [(0u64, 0usize); MAX_THREADS];
    for (k, t) in list[..n].iter().enumerate() {
        let was = before.iter().find(|b| b.0 == t.0).map_or(0, |b| b.1);
        used[k] = (t.2.saturating_sub(was), k);
    }
    used[..n].sort_unstable_by_key(|u| core::cmp::Reverse(u.0));
    let window = now.saturating_sub(beat).max(1);
    let mut busy: Line<160> = Line::new();
    let _ = write!(busy, "Busiest since:");
    for &(t, k) in used[..n.min(3)].iter() {
        let _ = write!(busy, " {} {} %", list[k].1, t * 100 / window);
    }
    let mut desk: Line<120> = Line::new();
    match list[..n].iter().find(|t| t.1 == crate::display::NAME) {
        Some(t) => {
            let _ = write!(desk, "The desk (display) is {}.", t.3);
        }
        None => {
            let _ = write!(desk, "The desk (display) has ended.");
        }
    }
    let mut mem: Line<120> = Line::new();
    let _ = write!(
        mem,
        "Up {} s, last beat at {} s, free memory {} MB.",
        now / hz,
        beat / hz,
        (crate::mem::frame::free_frames() * 4096) >> 20
    );
    let lines = [
        "FREEZE: the desk has not drawn for 10 seconds.",
        desk.as_str(),
        busy.as_str(),
        mem.as_str(),
        "Take a photo of this box. HANGS in Neo DOS shows it again.",
    ];
    shout(&lines, false);
    keep(&lines);
    // The keeper (display.rs) starts it again once it has ended.
    crate::sched::end_stuck(crate::display::NAME);
}

/// HANGS (HW 56): the last record, or that there was none.
pub fn text() -> alloc::string::String {
    if RECORD_STATE.load(Ordering::Acquire) != 2 {
        return alloc::string::String::from("none\n");
    }
    // Ready (2): nobody writes it now.
    let r = unsafe { &*core::ptr::addr_of!(RECORD) };
    alloc::string::String::from(r.as_str())
}
