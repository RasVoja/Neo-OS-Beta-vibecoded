//! Eye candy, the first part (steps 425 to 428, docs/EYE-CANDY.md): the
//! effect engine, the profiles Off / Calm / Full / Custom, the graphics
//! class, and the effects the processor draws on today's framebuffer
//! (class 0), so Neo Zen stays: only what you touched moves, nothing waits
//! for an effect, *reduced motion* wins, Off is really off.
//!
//! - 425 engine: an easing curve for every movement, the time limits
//!   (Calm 200 ms, Full 350 ms), *reduced motion*, a cost per effect.
//! - 426 profiles: `SETENV SAVE effects calm` (Neo DOS `EFFECTS`), the
//!   View pull-down and the Neo menu, Win+E all off and back.
//! - 427 class: 0 today (no graphics driver yet, the processor draws);
//!   Neo DOS `EFFECTS` names the card and the class it gets with its driver.
//! - 428 class 0 subset: close shrink (E2) and the slide into the Bar (E3)
//!   with the easing, snap preview (E10: drag a window to the left or right
//!   edge, or the top), pointer finder (E27: shake the mouse, rings show
//!   where it is); and the Custom extras that cost little: click ripple
//!   (E28), copper title bars (E34), Boing idle (E35, our own ball), Dijana
//!   reacts (E36).
//!
//! The effects that need a graphics driver (fade, blur, shadows with alpha,
//! overview, wobbly windows, steps 429 to 434) wait for Neo RTG on the GPU
//! (steps 333 and on).
//! Inspired by: KWin effects (KDE 4.0, 2008), MUI (Amiga, 1993), Aero Snap
//! (Windows 7, 2009), the Copper (Amiga, 1985), the Boing Ball (Amiga, 1984).

use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use neo_gfx::Canvas as Screen;

type Rect = (i32, i32, i32, i32);

pub const OFF: u64 = 0;
pub const CALM: u64 = 1;
pub const FULL: u64 = 2;
pub const CUSTOM: u64 = 3;

/// Custom extras, one bit each (Neo DOS sends the same bits).
pub const RIPPLE: u64 = 1;
pub const COPPER: u64 = 2;
pub const BOING: u64 = 4;
pub const DIJANA: u64 = 8;

static PROFILE: AtomicU64 = AtomicU64::new(CALM);
static REDUCED: AtomicBool = AtomicBool::new(false);
static EXTRAS: AtomicU64 = AtomicU64::new(0);
/// The profile before Win+E switched everything off.
static BEFORE_OFF: AtomicU64 = AtomicU64::new(CALM);

/// The graphics class the desk draws with (step 427): 0, the processor on
/// the boot framebuffer, until a graphics driver comes (Neo RTG).
pub fn class() -> u64 {
    0
}

pub fn profile() -> u64 {
    PROFILE.load(Ordering::Relaxed)
}

/// Sets the profile, *reduced motion* (bit 8 of `a0`) and the extras, as
/// Neo DOS sends them. Full is not offered on class 0 (Calm is the top
/// there), so it draws as Calm. Returns true if the look of windows changed
/// (copper title bars), so every window is drawn again.
pub fn set(a0: u64, extras: u64) -> bool {
    let copper = extra(COPPER);
    let p = (a0 & 0xFF).min(CUSTOM);
    PROFILE.store(p, Ordering::Relaxed);
    REDUCED.store(a0 >> 8 & 1 != 0, Ordering::Relaxed);
    EXTRAS.store(extras & 0xF, Ordering::Relaxed);
    if p != OFF {
        BEFORE_OFF.store(p, Ordering::Relaxed);
    }
    if p == OFF || REDUCED.load(Ordering::Relaxed) {
        stop_all();
    }
    copper != extra(COPPER)
}

/// Win+E: everything off, and back to the profile it had. Returns the new
/// profile.
pub fn toggle() -> u64 {
    let now = if profile() == OFF { BEFORE_OFF.load(Ordering::Relaxed) } else { OFF };
    if now == OFF {
        BEFORE_OFF.store(profile(), Ordering::Relaxed);
        stop_all();
    }
    PROFILE.store(now, Ordering::Relaxed);
    now
}

/// The next profile, for the menu item: Off, Calm, Full, Custom, Off.
pub fn next() -> u64 {
    (profile() + 1) % 4
}

/// The extras now on, and *reduced motion* as bit 8, for `set`.
pub fn extras() -> u64 {
    EXTRAS.load(Ordering::Relaxed)
}
pub fn reduced_bit() -> u64 {
    (REDUCED.load(Ordering::Relaxed) as u64) << 8
}

/// The word Neo DOS's `EFFECTS` takes for a profile.
pub fn word(p: u64) -> &'static str {
    ["off", "calm", "full", "custom"][(p % 4) as usize]
}

/// The profile's names, Serbian and English.
pub fn name(p: u64) -> (&'static str, &'static str) {
    match p {
        OFF => ("Isključeno", "Off"),
        FULL => ("Puno (na klasi 0 kao Mirno)", "Full (Calm on class 0)"),
        CUSTOM => ("Po meri", "Custom"),
        _ => ("Mirno", "Calm"),
    }
}

/// Whether things may move at all: not Off, not *reduced motion*.
pub fn motion() -> bool {
    profile() != OFF && !REDUCED.load(Ordering::Relaxed)
}

/// A Custom extra is on (only in the Custom profile, rule Z2).
pub fn extra(bit: u64) -> bool {
    profile() == CUSTOM && EXTRAS.load(Ordering::Relaxed) & bit != 0 && !REDUCED.load(Ordering::Relaxed)
}

/// Frames a movement takes, from its Calm length (about 20 ms a frame):
/// one with Off or *reduced motion* (it is just done), Calm and Custom as
/// given (at most 10 frames, 200 ms), Full half again (at most 17, 350 ms;
/// on class 0 it is Calm).
pub fn frames(calm: i32) -> i32 {
    if !motion() {
        return 1;
    }
    match profile() {
        FULL if class() > 0 => (calm * 3 / 2).min(17),
        _ => calm.min(10),
    }
}

/// Ease out (cubic): how far a movement is, in thousandths, after `t` of
/// `n` frames: quick at the start, soft at the end, so the hand feels the
/// answer at once (rule Z1).
pub fn ease(t: i32, n: i32) -> i32 {
    if n <= 0 || t >= n {
        return 1000;
    }
    let x = 1000 - 1000 * t.max(0) / n;
    1000 - x * x / 1000 * x / 1000
}

// --- Snap preview (E10) ---

/// Where a dragged window would land: 0 nowhere, 1 left half, 2 right
/// half, 3 the whole desk.
static SNAP: AtomicU64 = AtomicU64::new(0);

/// The pointer at `p` while dragging a window: the side it would snap to.
/// Returns the areas to draw again when it changed.
pub fn snap_at(p: (i32, i32), (dw, dh, top): (i32, i32, i32)) -> Option<Rect> {
    let side = if profile() == OFF {
        0
    } else if p.0 <= 1 {
        1
    } else if p.0 >= dw - 2 {
        2
    } else if p.1 <= top + 1 {
        3
    } else {
        0
    };
    let old = SNAP.swap(side, Ordering::Relaxed);
    if old == side {
        return None;
    }
    let area = |s| snap_rect(s, (dw, dh, top)).unwrap_or((0, 0, 0, 0));
    Some(union(area(old), area(side)))
}

/// The snap the drag ended on, cleared.
pub fn take_snap() -> u64 {
    SNAP.swap(0, Ordering::Relaxed)
}

/// The place a snap gives: the window's outer rectangle.
pub fn snap_rect(side: u64, (dw, dh, top): (i32, i32, i32)) -> Option<Rect> {
    let h = dh - 41 - top - 2;
    match side {
        1 => Some((0, top, dw / 2, h)),
        2 => Some((dw / 2, top, dw - dw / 2, h)),
        3 => Some((0, top, dw, h)),
        _ => None,
    }
}

// --- Pointer finder (E27), click ripple (E28), Boing idle (E35) ---

/// Shake: the pointer's last x, its direction (-1, 0, 1), turns counted
/// and the tick of the last turn.
static SHAKE_X: AtomicI32 = AtomicI32::new(0);
static SHAKE_DIR: AtomicI32 = AtomicI32::new(0);
static SHAKE_TURNS: AtomicU32 = AtomicU32::new(0);
static SHAKE_TICK: AtomicU32 = AtomicU32::new(0);
/// Frames left of the finder rings (0: none).
static FINDER: AtomicI32 = AtomicI32::new(0);
const FINDER_FRAMES: i32 = 25;
/// The ripple: where, and frames left.
static RIPPLE_AT: AtomicU64 = AtomicU64::new(0);
static RIPPLE_LEFT: AtomicI32 = AtomicI32::new(0);
const RIPPLE_FRAMES: i32 = 8;
/// The pointer, for the rings.
static POINTER: AtomicU64 = AtomicU64::new(0);
/// Quiet milliseconds, and the Boing ball's place and speed (x, y in 1/16
/// pixels).
static QUIET_MS: AtomicU32 = AtomicU32::new(0);
static BALL: AtomicU64 = AtomicU64::new(0);
static BALL_V: AtomicU64 = AtomicU64::new(0);
static BALL_ON: AtomicBool = AtomicBool::new(false);
static BALL_SPIN: AtomicU32 = AtomicU32::new(0);
const QUIET_FOR_BALL_MS: u32 = 60_000;
const BALL_R: i32 = 14;

fn pack(x: i32, y: i32) -> u64 {
    (x as u32 as u64) << 32 | y as u32 as u64
}
fn unpack(v: u64) -> (i32, i32) {
    ((v >> 32) as u32 as i32, v as u32 as i32)
}

fn union(a: Rect, b: Rect) -> Rect {
    if a.2 <= 0 || a.3 <= 0 {
        return b;
    }
    if b.2 <= 0 || b.3 <= 0 {
        return a;
    }
    let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
    let (x1, y1) = ((a.0 + a.2).max(b.0 + b.2), (a.1 + a.3).max(b.1 + b.3));
    (x0, y0, x1 - x0, y1 - y0)
}

fn stop_all() {
    FINDER.store(0, Ordering::Relaxed);
    RIPPLE_LEFT.store(0, Ordering::Relaxed);
    BALL_ON.store(false, Ordering::Relaxed);
}

/// The ball's corner: the top right of the desk, under the menu bar.
fn ball_box(dw: i32, top: i32) -> Rect {
    (dw - 220, top + 10, 200, 120)
}

/// The pointer moved to `p` (with `now` the clock in ticks, `click` a new
/// press). Returns an area to draw again (the ball going away).
pub fn pointer(p: (i32, i32), now: u32, click: bool, (dw, top): (i32, i32)) -> Option<Rect> {
    let old = unpack(POINTER.swap(pack(p.0, p.1), Ordering::Relaxed));
    QUIET_MS.store(0, Ordering::Relaxed);
    let mut dirty = None;
    if BALL_ON.swap(false, Ordering::Relaxed) {
        // Stops on the first touch.
        dirty = Some(ball_box(dw, top));
    }
    if click && extra(RIPPLE) {
        RIPPLE_AT.store(pack(p.0, p.1), Ordering::Relaxed);
        RIPPLE_LEFT.store(RIPPLE_FRAMES, Ordering::Relaxed);
    }
    // Shake: four quick turns of direction, each a real move, within a
    // second (Calm, class 0; not with reduced motion).
    if motion() {
        let dx = p.0 - SHAKE_X.swap(p.0, Ordering::Relaxed);
        let dir = dx.signum();
        if dx.abs() >= 12 && dir != 0 {
            let was = SHAKE_DIR.swap(dir, Ordering::Relaxed);
            if was != 0 && was != dir {
                let last = SHAKE_TICK.swap(now, Ordering::Relaxed);
                let turns = if now.wrapping_sub(last) <= 30 { SHAKE_TURNS.load(Ordering::Relaxed) + 1 } else { 1 };
                SHAKE_TURNS.store(turns, Ordering::Relaxed);
                if turns >= 4 {
                    SHAKE_TURNS.store(0, Ordering::Relaxed);
                    FINDER.store(FINDER_FRAMES, Ordering::Relaxed);
                }
            }
        }
    }
    if FINDER.load(Ordering::Relaxed) > 0 {
        dirty = Some(union(dirty.unwrap_or((0, 0, 0, 0)), union(finder_box(old), finder_box(p))));
    }
    dirty
}

/// A key was typed: the desk is in use.
pub fn touched(dw: i32, top: i32) -> Option<Rect> {
    QUIET_MS.store(0, Ordering::Relaxed);
    BALL_ON.swap(false, Ordering::Relaxed).then(|| ball_box(dw, top))
}

fn finder_box((x, y): (i32, i32)) -> Rect {
    (x - 90, y - 90, 180, 180)
}

/// Time passes (`ms`): the rings shrink, the ripple grows, the ball
/// bounces. Returns the area to draw again.
pub fn tick(ms: u32, (dw, top): (i32, i32)) -> Option<Rect> {
    let mut dirty: Option<Rect> = None;
    let mut add = |r: Rect| dirty = Some(dirty.map_or(r, |d| union(d, r)));
    let p = unpack(POINTER.load(Ordering::Relaxed));
    let f = FINDER.load(Ordering::Relaxed);
    if f > 0 {
        FINDER.store(f - 1, Ordering::Relaxed);
        add(finder_box(p));
    }
    let r = RIPPLE_LEFT.load(Ordering::Relaxed);
    if r > 0 {
        RIPPLE_LEFT.store(r - 1, Ordering::Relaxed);
        let (x, y) = unpack(RIPPLE_AT.load(Ordering::Relaxed));
        add((x - 40, y - 40, 80, 80));
    }
    let quiet = QUIET_MS.load(Ordering::Relaxed).saturating_add(ms);
    QUIET_MS.store(quiet, Ordering::Relaxed);
    if extra(BOING) {
        let (bx, by, bw, bh) = ball_box(dw, top);
        if !BALL_ON.load(Ordering::Relaxed) && quiet >= QUIET_FOR_BALL_MS {
            BALL_ON.store(true, Ordering::Relaxed);
            BALL.store(pack(bx * 16 + BALL_R * 16, by * 16 + BALL_R * 16), Ordering::Relaxed);
            BALL_V.store(pack(28, 0), Ordering::Relaxed);
        }
        if BALL_ON.load(Ordering::Relaxed) {
            let (mut x, mut y) = unpack(BALL.load(Ordering::Relaxed));
            let (mut vx, mut vy) = unpack(BALL_V.load(Ordering::Relaxed));
            // A little gravity, a floor and two walls.
            vy += 6;
            x += vx;
            y += vy;
            let (left, right) = ((bx + BALL_R) * 16, (bx + bw - BALL_R) * 16);
            let floor = (by + bh - BALL_R - 6) * 16;
            if x < left || x > right {
                vx = -vx;
                x = x.clamp(left, right);
            }
            if y > floor {
                y = floor;
                vy = -vy.abs().min(150);
            }
            BALL.store(pack(x, y), Ordering::Relaxed);
            BALL_V.store(pack(vx, vy), Ordering::Relaxed);
            BALL_SPIN.fetch_add(1, Ordering::Relaxed);
            add((bx, by, bw, bh));
        }
    } else if BALL_ON.swap(false, Ordering::Relaxed) {
        add(ball_box(dw, top));
    }
    dirty
}

/// Draws what is on now, over the desk: the snap preview, the ripple, the
/// finder rings and the Boing ball. `accent` and `ink` are the look's.
pub fn overlay(s: &Screen, (dw, dh, top): (i32, i32, i32), accent: u32, ink: u32) {
    if let Some((x, y, w, h)) = snap_rect(SNAP.load(Ordering::Relaxed), (dw, dh, top)) {
        for k in 0..3 {
            s.frame(x + 4 + k, y + 4 + k, w - 8 - 2 * k, h - 8 - 2 * k, accent);
        }
    }
    let r = RIPPLE_LEFT.load(Ordering::Relaxed);
    if r > 0 {
        let (x, y) = unpack(RIPPLE_AT.load(Ordering::Relaxed));
        let grown = RIPPLE_FRAMES - r;
        s.ring(x, y, 6 + grown * 4, accent);
        if grown > 2 {
            s.ring(x, y, 2 + grown * 3, accent);
        }
    }
    let f = FINDER.load(Ordering::Relaxed);
    if f > 0 {
        let (x, y) = unpack(POINTER.load(Ordering::Relaxed));
        // Rings that close in on the pointer, as the one that finds it.
        let r = 12 + f * 3;
        s.ring(x, y, r, accent);
        s.ring(x, y, r - 1, accent);
        s.ring(x, y, r / 2 + 8, ink);
    }
    if BALL_ON.load(Ordering::Relaxed) {
        let (x, y) = unpack(BALL.load(Ordering::Relaxed));
        let (cx, cy) = (x / 16, y / 16);
        let (bx, by, _, bh) = ball_box(dw, top);
        let _ = bx;
        // Its shadow on the floor, then the checked ball (our own drawing).
        let floor = by + bh - 4;
        for dx in -BALL_R..=BALL_R {
            s.put(cx + dx + 6, floor, 0x404040);
        }
        let spin = (BALL_SPIN.load(Ordering::Relaxed) % 12) as i32;
        for dy in -BALL_R..=BALL_R {
            for dx in -BALL_R..=BALL_R {
                if dx * dx + dy * dy > BALL_R * BALL_R {
                    continue;
                }
                let check = ((dx + BALL_R + spin) / 6 + (dy + BALL_R) / 6) & 1 == 0;
                s.put(cx + dx, cy + dy, if check { 0xD01818 } else { 0xF4F4F4 });
            }
        }
    }
}

/// Copper title bars (E34): thin colour bands across a title bar, as an
/// Amiga copper list made them; drawn before the title's words.
pub fn copper(s: &Screen, (x, y, w, h): Rect) {
    if !extra(COPPER) {
        return;
    }
    const BANDS: [u32; 6] = [0x2040C0, 0x6030B0, 0xA03090, 0xD05060, 0xF08030, 0xF0C040];
    let mut k = 0;
    let mut row = y + 2;
    while row < y + h - 2 {
        s.rect(x + 2, row, w - 4, 1, BANDS[k % BANDS.len()]);
        k += 1;
        row += 3;
    }
}
