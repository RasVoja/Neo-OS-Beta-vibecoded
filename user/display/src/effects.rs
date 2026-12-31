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
//! - 428 rest of class 0 (the owner's choice, 4.12.2026, "Ostatak klase
//!   0"): rounded corners (E14, Neo Silver and Roots round, ICE and Grey
//!   Office stay square), MUI backgrounds (E18: a soft gradient behind a
//!   group of buttons, or the Pirot kilim pattern as a Custom extra),
//!   button press (E19), smooth scrolling (E20: the wheel glides a line a
//!   frame) and the screen sliding to and from the desk (E23, the depth
//!   box and Win+M on a program's screen, step 128).
//!
//! Round 44 (the end of this file) adds what the processor can draw now:
//! shadows with alpha, dim inactive, night light, zoom and the Galaksija
//! CRT. The effects that need 3D on the graphics card (Magic Lamp, wobbly
//! windows, full blur, the desk cube, moving wallpaper) wait for it.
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
pub const KILIM: u64 = 16;
/// All the extras' bits.
pub const ALL_EXTRAS: u64 = 0x1F;

static PROFILE: AtomicU64 = AtomicU64::new(CALM);
static REDUCED: AtomicBool = AtomicBool::new(false);
static EXTRAS: AtomicU64 = AtomicU64::new(0);
/// Step 922: *Animations: More* (bit 9 of Neo DOS's word). Off by
/// default: Calm keeps only motion that says where something went (a
/// window into the Bar and back, out of its icon), at most 150 ms, and
/// nothing decorative (the Meter's lightning stays still).
/// Inspired by: Neo Zen line 9 *Quiet by default*; Reduce Motion (Apple,
/// iOS 7, 2013); Dieter Rams, *Less, but better* (1980s).
static MORE: AtomicBool = AtomicBool::new(false);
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
/// (copper title bars, the kilim, corners and backgrounds with Off), so
/// every window is drawn again.
pub fn set(a0: u64, extras: u64) -> bool {
    let look = (extra(COPPER), extra(KILIM), profile() == OFF);
    let p = (a0 & 0xFF).min(CUSTOM);
    PROFILE.store(p, Ordering::Relaxed);
    REDUCED.store(a0 >> 8 & 1 != 0, Ordering::Relaxed);
    MORE.store(a0 >> 9 & 1 != 0, Ordering::Relaxed);
    EXTRAS.store(extras & ALL_EXTRAS, Ordering::Relaxed);
    if p != OFF {
        BEFORE_OFF.store(p, Ordering::Relaxed);
    }
    if p == OFF || REDUCED.load(Ordering::Relaxed) {
        stop_all();
    }
    look != (extra(COPPER), extra(KILIM), profile() == OFF)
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
        FULL => ("Puno (dublje senke, zatamnjeni prozori iza)", "Full (deeper shadows, windows behind dimmed)"),
        CUSTOM => ("Po meri", "Custom"),
        _ => ("Mirno", "Calm"),
    }
}

/// Whether things may move at all: not Off, not *reduced motion*.
pub fn motion() -> bool {
    profile() != OFF && !REDUCED.load(Ordering::Relaxed)
}

/// Calm with *Animations: Fewer* (step 922, the default).
pub fn fewer() -> bool {
    profile() == CALM && !MORE.load(Ordering::Relaxed)
}

/// Motion that is only for the eye (the Meter's lightning blinking): not
/// with Fewer.
pub fn lively() -> bool {
    motion() && !fewer()
}

/// The *more* bit for `set`, as it is now.
pub fn more_bit() -> u64 {
    (MORE.load(Ordering::Relaxed) as u64) << 9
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
        // Step 922: at most 150 ms (7 frames of about 20 ms).
        CALM if fewer() => calm.min(7),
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
        // The quarters (step 1420): top left, top right, bottom left,
        // bottom right.
        5 => Some((0, top, dw / 2, h / 2)),
        6 => Some((dw / 2, top, dw - dw / 2, h / 2)),
        7 => Some((0, top + h / 2, dw / 2, h - h / 2)),
        8 => Some((dw / 2, top + h / 2, dw - dw / 2, h - h / 2)),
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
    PRESS_LEFT.store(0, Ordering::Relaxed);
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
    let pl = PRESS_LEFT.load(Ordering::Relaxed);
    if pl > 0 {
        PRESS_LEFT.store(pl - 1, Ordering::Relaxed);
        add(pressed());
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
    if PRESS_LEFT.load(Ordering::Relaxed) > 0 {
        // Pressed in: dark above and on the left, light below and on the
        // right, the other way round from a raised button.
        let (x, y, w, h) = pressed();
        s.rect(x, y, w, 2, 0x505050);
        s.rect(x, y, 2, h, 0x505050);
        s.rect(x, y + h - 1, w, 1, 0xFFFFFF);
        s.rect(x + w - 1, y, 1, h, 0xFFFFFF);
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

// --- Rounded corners (E14) ---

/// How many pixels each corner row leaves out, from the outer row in: a
/// small arc, as Aqua's and the Neo Kit's windows.
const ROUND: [i32; 4] = [4, 2, 1, 1];
/// The pixels one window's four corners leave out.
pub const CORNER_PIXELS: usize = 32;

/// Whether windows round their corners: not with Off, and only in a look
/// that rounds (`square`: ICE and Grey Office stay square).
pub fn rounds(square: bool) -> bool {
    profile() != OFF && !square
}

/// Calls `f` with every pixel the corners of `(x, y, w, h)` leave out, in
/// the same order each time (so what was under them can be put back).
pub fn corner_cut((x, y, w, h): Rect, mut f: impl FnMut(usize, i32, i32)) {
    let mut n = 0;
    for (k, &cut) in ROUND.iter().enumerate() {
        let k = k as i32;
        for i in 0..cut {
            for (px, py) in
                [(x + i, y + k), (x + w - 1 - i, y + k), (x + i, y + h - 1 - k), (x + w - 1 - i, y + h - 1 - k)]
            {
                f(n, px, py);
                n += 1;
            }
        }
    }
}

/// Draws the arc's edge in `line`, where the cut corner meets the window.
pub fn corner_edge(s: &Screen, (x, y, w, h): Rect, line: u32) {
    for (k, &cut) in ROUND.iter().enumerate() {
        let last = if k == 0 { cut } else { (ROUND[k - 1] - 1).max(cut) };
        let k = k as i32;
        for i in cut..=last {
            s.put(x + i, y + k, line);
            s.put(x + w - 1 - i, y + k, line);
            s.put(x + i, y + h - 1 - k, line);
            s.put(x + w - 1 - i, y + h - 1 - k, line);
        }
    }
}

/// The inner edge of a window in a round look (step 696, second part): a
/// light line just inside the top and the left, a dark one inside the
/// right and the bottom, so the window reads as a soft raised panel (MUI's
/// frames, Amiga, 1993). It stays clear of the rounded corners.
pub fn inner_edge(s: &Screen, (x, y, w, h): Rect, light: u32, dark: u32) {
    let r = ROUND.len() as i32 + 1;
    if w < 2 * r + 2 || h < 2 * r + 2 {
        return;
    }
    s.rect(x + r, y + 1, w - 2 * r, 1, light);
    s.rect(x + 1, y + r, 1, h - 2 * r, light);
    s.rect(x + r, y + h - 2, w - 2 * r, 1, dark);
    s.rect(x + w - 2, y + r, 1, h - 2 * r, dark);
}

// --- MUI backgrounds (E18) ---

/// A colour made darker: `keep` thousandths of each channel.
fn shade(c: u32, keep: u32) -> u32 {
    let ch = |sh: u32| ((c >> sh & 0xFF) * keep / 1000) << sh;
    ch(16) | ch(8) | ch(0)
}

/// The background of a group of buttons (MUI, Amiga, 1993): flat with Off
/// or in a square look (`flat`), else a soft gradient from `base` down to
/// a little darker; with the Custom extra Kilim, a pattern in the manner of
/// the Pirot kilim (our own drawing of the stepped diamond, not copied
/// from any one weave).
/// `group` is the part where the buttons are: the kilim goes only there,
/// so the title and the display stay easy to read.
pub fn back(s: &Screen, (x, y, w, h): Rect, group: Rect, base: u32, flat: bool) {
    if extra(KILIM) {
        s.rect(x, y, w, h, base);
        return kilim(s, group);
    }
    if profile() == OFF || flat || h <= 0 {
        return s.rect(x, y, w, h, base);
    }
    // 1000 at the top to 870 at the bottom, in bands of two rows.
    let mut row = 0;
    while row < h {
        let keep = 1000 - 130 * row as u32 / h.max(1) as u32;
        s.rect(x, y + row, w, 2.min(h - row), shade(base, keep));
        row += 2;
    }
}

/// The kilim: on a cream ground, rows of red stepped diamonds with a dark
/// heart, a black thread between the rows (steps of two pixels, as the
/// weave goes).
fn kilim(s: &Screen, (x, y, w, h): Rect) {
    const CREAM: u32 = 0xEADCB8;
    const RED: u32 = 0xB22222;
    const DARK: u32 = 0x2A1A14;
    const CELL: i32 = 16;
    s.rect(x, y, w, h, CREAM);
    let (x0, y0, x1, y1) = s.clip();
    for py in y.max(y0)..(y + h).min(y1) {
        let ry = (py - y) % CELL;
        if ry == CELL - 1 {
            s.rect(x.max(x0), py, (x + w).min(x1) - x.max(x0), 1, DARK);
            continue;
        }
        for px in x.max(x0)..(x + w).min(x1) {
            let rx = (px - x) % CELL;
            // Steps of two: the distance from the cell's middle, rounded down.
            let d = ((rx - 7).abs() / 2) + ((ry - 7).abs() / 2);
            if d <= 1 {
                s.put(px, py, DARK);
            } else if d <= 3 {
                s.put(px, py, RED);
            }
        }
    }
}

// --- Button press (E19) ---

/// The button pressed in: its place and size, and frames left.
static PRESS_AT: AtomicU64 = AtomicU64::new(0);
static PRESS_SIZE: AtomicU64 = AtomicU64::new(0);
static PRESS_LEFT: AtomicI32 = AtomicI32::new(0);
/// About 120 ms, so the eye sees it even after a quick click.
const PRESS_FRAMES: i32 = 6;

/// A button at `r` was pressed: it shows pressed in for a moment (not with
/// Off). Returns the area to draw.
pub fn press(r: Rect) -> Option<Rect> {
    if profile() == OFF {
        return None;
    }
    let old = pressed();
    PRESS_AT.store(pack(r.0, r.1), Ordering::Relaxed);
    PRESS_SIZE.store(pack(r.2, r.3), Ordering::Relaxed);
    let was = PRESS_LEFT.swap(PRESS_FRAMES, Ordering::Relaxed);
    Some(if was > 0 { union(old, r) } else { r })
}

fn pressed() -> Rect {
    let (x, y) = unpack(PRESS_AT.load(Ordering::Relaxed));
    let (w, h) = unpack(PRESS_SIZE.load(Ordering::Relaxed));
    (x, y, w, h)
}

// --- Smooth scrolling (E20) ---

/// Lines one wheel step scrolls (the terminal's too).
pub const WHEEL_LINES: i64 = 3;

/// Lines to send this frame out of `left` still to scroll: one a frame, a
/// little more when much is waiting, so a fast wheel is not left behind.
/// With Off or *reduced motion* everything at once.
pub fn wheel_step(left: i64) -> i64 {
    if !motion() {
        return left;
    }
    let n = (left.abs() / 4).max(1).min(left.abs());
    n * left.signum()
}

// --- Round 44: effects the processor draws without a 3D driver ---
//
// The owner (25 December 2026): *"Shadows, effects and eye candy elements
// that can work without the ARC 3D driver right away, the rest as soon as
// possible."* These are the (a) parts of steps 429 to 434 (EYE-CANDY 9b):
//
// - E13 soft shadows with alpha (430a): the shadow darkens what is under
//   it, more near the window and less outward, instead of flat bands; only
//   the strip outside the window is touched, so it costs a thin L of
//   pixels. Calm a short soft one, Full a deeper and wider one.
// - E9 dim inactive (429a): with Full, the windows you are not working in
//   are a little darker.
// - E30 night light (432): warmer colours on the whole screen, three
//   strengths, off until you turn it on (`NIGHT`).
// - E29 zoom (432): a lens beside the pointer shows the place under it two
//   to eight times larger, or the whole screen does (`ZOOM`, step 1503).
// - E33 Galaksija CRT (433a): scan lines and a soft green glow on the Neo
//   DOS window only (`CRT`).
//
// Inspired by: Aqua shadows (Mac OS X, 2001), KWin Dim Inactive (KDE 4),
// f.lux (2009), Zoom in Universal Access (Mac OS X 10.2, 2002), the
// Galaksija (Voja Antonić, Yugoslavia, 1983).

/// Night light: 0 off, 1 soft, 2 warm, 3 warmest (E30).
static NIGHT: AtomicU32 = AtomicU32::new(0);
/// Zoom: 0 off, else how many times larger, in tenths (15 to 80: E29,
/// step 1503).
static ZOOM: AtomicU32 = AtomicU32::new(0);
/// The whole screen larger, not only a lens.
static WHOLE: AtomicBool = AtomicBool::new(false);
static INVERT: AtomicBool = AtomicBool::new(false);
/// The Neo DOS window as a Galaksija screen (E33).
static CRT: AtomicBool = AtomicBool::new(false);

/// What the eye effects tag (neo_rt::EYE_FX) says: `which` 1 night light,
/// 2 zoom, 3 CRT; `value` its strength (0 off). Returns true when windows
/// must be drawn again (CRT), false when only the screen copy changes.
pub fn set_eye(which: u64, value: u64) -> bool {
    match which {
        1 => NIGHT.store(value.min(3) as u32, Ordering::Relaxed),
        2 => {
            let (z, whole) = (value & 0xFF, value & 0x100 != 0);
            WHOLE.store(whole, Ordering::Relaxed);
            ZOOM.store(if z == 0 { 0 } else { z.clamp(15, 80) as u32 }, Ordering::Relaxed);
        }
        3 => {
            CRT.store(value != 0, Ordering::Relaxed);
            return true;
        }
        _ => {}
    }
    false
}

pub fn night() -> u32 {
    NIGHT.load(Ordering::Relaxed)
}
/// The magnifier (step 1503): how many times larger, in tenths (0 off),
/// and whether the whole screen is, not only a lens.
pub fn zoom() -> (i32, bool) {
    (ZOOM.load(Ordering::Relaxed) as i32, WHOLE.load(Ordering::Relaxed))
}
/// Win+plus (`more`) and Win+minus: the next size, in tenths; under the
/// smallest it is off.
pub fn zoom_step(more: bool) -> i32 {
    let now = zoom().0;
    let to = if more {
        ZOOMS.iter().copied().find(|&z| z > now).unwrap_or(now)
    } else {
        ZOOMS.iter().rev().copied().find(|&z| z < now).unwrap_or(0)
    };
    ZOOM.store(to as u32, Ordering::Relaxed);
    to
}
/// Win+Esc: no magnifier.
pub fn zoom_off() {
    ZOOM.store(0, Ordering::Relaxed);
}
const ZOOMS: [i32; 7] = [15, 20, 30, 40, 50, 60, 80];
/// The lens's colours turned over (`ZOOM INVERT`).
pub fn set_invert(on: bool) {
    INVERT.store(on, Ordering::Relaxed);
}
pub fn lens_ink(c: u32) -> u32 {
    if INVERT.load(Ordering::Relaxed) {
        c ^ 0xFF_FFFF
    } else {
        c
    }
}
pub fn crt() -> bool {
    CRT.load(Ordering::Relaxed)
}

/// What the night light keeps of red, green and blue, in 256ths.
pub fn night_rgb(level: u32) -> (u32, u32, u32) {
    [(256, 256, 256), (256, 240, 200), (256, 224, 150), (256, 208, 104)][level.min(3) as usize]
}

/// Darkens a pixel: `keep` of 256 stays.
pub fn darker(c: u32, keep: u32) -> u32 {
    let k = keep.min(256);
    ((((c >> 16) & 0xFF) * k >> 8) << 16) | ((((c >> 8) & 0xFF) * k >> 8) << 8) | ((c & 0xFF) * k >> 8)
}

/// Darkens every pixel of `rect` that is inside the clip.
pub fn shade_area(s: &Screen, area: Rect, keep: u32) {
    s.tint(area, (keep, keep, keep));
}

/// Whether the shadows darken what is under them (E13): any profile but
/// Off (Off keeps the flat bands, which cost nothing to read).
pub fn alpha_shadows() -> bool {
    profile() != OFF
}

/// Whether the windows not in front are dimmed (E9): Full only.
pub fn dim_inactive() -> bool {
    profile() == FULL
}

/// The soft shadow with alpha (E13) for the window at `(x, y, w, h)`: an L
/// right of and under it, offset (2, 3), darker near the window. Calm is
/// 5 pixels wide and light, Full 8 and deeper. Returns how far it reaches
/// right and down, so the window's area can hold it.
pub fn soft_shadow(s: &Screen, (x, y, w, h): Rect) -> (i32, i32) {
    let full = profile() == FULL;
    let (reach, depth) = if full { (8, 110) } else { (5, 80) };
    let (x0, y0, x1, y1) = s.clip();
    // The part right of the window, then the part under it.
    for yy in (y + 3).max(y0)..(y + h + reach).min(y1) {
        let dy = (yy - (y + h)).max(0);
        for xx in (x + w).max(x0)..(x + w + reach).min(x1) {
            let d = (xx - (x + w)).max(dy);
            let a = depth * (reach - d).max(0) as u32 / reach as u32;
            s.put(xx, yy, darker(s.get(xx, yy), 256 - a));
        }
    }
    for d in 0..reach {
        let a = depth * (reach - d) as u32 / reach as u32;
        shade_area(s, (x + 2, y + h + d, w - 2, 1), 256 - a);
    }
    (reach, reach)
}

/// The Galaksija look over a window's contents (E33): every other line
/// darker, the rest with a soft green glow.
pub fn crt_lines(s: &Screen, (x, y, w, h): Rect) {
    let (x0, y0, x1, y1) = s.clip();
    for yy in y.max(y0)..(y + h).min(y1) {
        let scan = (yy - y) % 2 == 1;
        for xx in x.max(x0)..(x + w).min(x1) {
            let c = s.get(xx, yy);
            let c = if scan {
                darker(c, 150)
            } else {
                let g = ((c >> 8) & 0xFF).saturating_add(14).min(0xFF);
                (c & 0xFF_00FF) | (g << 8)
            };
            s.put(xx, yy, c);
        }
    }
}

/// The zoom lens beside the pointer at `p` (E29): its place on the desk,
/// kept inside the desk.
pub fn lens_at((px, py): (i32, i32), (dw, dh): (i32, i32)) -> Rect {
    let (lw, lh) = (240, 150);
    let mut x = px + 24;
    let mut y = py + 24;
    if x + lw > dw {
        x = px - 24 - lw;
    }
    if y + lh > dh {
        y = py - 24 - lh;
    }
    (x.max(0), y.max(0), lw, lh)
}

/// The desk pixel a lens pixel shows: the place around the pointer,
/// `zoom` tenths larger. `None` on the lens's frame.
pub fn lens_source((xx, yy): (i32, i32), lens: Rect, (px, py): (i32, i32), zoom: i32) -> Option<(i32, i32)> {
    let (lx, ly, lw, lh) = lens;
    if xx == lx || yy == ly || xx == lx + lw - 1 || yy == ly + lh - 1 {
        return None;
    }
    Some((px + ((xx - lx - lw / 2) * 10).div_euclid(zoom), py + ((yy - ly - lh / 2) * 10).div_euclid(zoom)))
}
