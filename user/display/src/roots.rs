//! The Roots look's own pictures (steps 382 to 384, docs/RASTA-THEME.md):
//! three backdrops, the Gramophone tile with its turntable, small icons
//! for the Neo menu, Dijana Roots and the empty slot for a guest
//! resident of our own. All drawn by us in code, from the
//! six Roots colours; no picture from a record cover.
//!
//! Inspired by: Jamaican sound system culture (1950s on), record shop
//! crates and 7-inch singles, the turntable in Winamp skins (Windows, 1997
//! on), After Dark screen savers (Mac, 1989).

use super::{mix, pal, sin1000, Rect, Screen, LOOK, ROOTS_STRIPES};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use neo_gfx::dijana_roots;

pub const RED: u32 = 0xC8102E;
pub const GOLD: u32 = 0xF2B705;
pub const GREEN: u32 = 0x1E8C3A;
pub const VINYL: u32 = 0x141414;
pub const WOOD: u32 = 0x7A4E2D;
pub const SAND: u32 = 0xF4E9D2;

/// Whether the desk shows the Roots look now.
pub fn on() -> bool {
    LOOK.load(Ordering::Relaxed) == 2
}

// ---------------------------------------------------------------- backdrops

/// The Roots backdrop on the desk: 0 Roots (Korenje), 1 Vinyl, 2 Sound
/// system. The Neo menu's *Pozadina · Backdrop* goes to the next one.
pub static BACKDROP: AtomicU64 = AtomicU64::new(0);
pub const BACKDROPS: u64 = 3;
pub const BACKDROP_NAMES: [(&str, &str); BACKDROPS as usize] =
    [("Korenje", "Roots"), ("Vinil", "Vinyl"), ("Sound system", "Sound system")];

/// The backdrop after the one shown now.
pub fn next_backdrop() -> u64 {
    (BACKDROP.load(Ordering::Relaxed) + 1) % BACKDROPS
}

/// The whole number square root (rounded down).
fn isqrt(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let (mut x, mut y) = (n, (n + 1) / 2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Paints the Roots backdrop now chosen over the whole canvas `c` (the
/// desk's wallpaper picture, made once when the look or the backdrop
/// changes, then copied).
pub fn backdrop(c: &Screen) {
    match BACKDROP.load(Ordering::Relaxed) {
        1 => vinyl(c),
        2 => sound_system(c),
        _ => roots(c),
    }
}

/// A vertical gradient through three colours, `a` at `y0`, `b` halfway,
/// `z` at `y1`.
fn sky(c: &Screen, y0: i32, y1: i32, (a, b, z): (u32, u32, u32)) {
    let half = (y0 + y1) / 2;
    for y in y0..y1 {
        let col = if y < half { mix(a, b, y - y0, half - y0) } else { mix(b, z, y - half, y1 - half) };
        c.rect(0, y, c.w, 1, col);
    }
}

/// The three thin stripes, red, gold and green, across the desk at `y`.
fn ground_stripes(c: &Screen, y: i32) {
    for (k, col) in ROOTS_STRIPES.iter().enumerate() {
        c.rect(0, y + 2 * k as i32, c.w, 2, *col);
    }
}

/// *Roots* (Korenje): a palm against a setting sun, and under the ground
/// its roots drawn as sound waves going down, three of them in red, gold
/// and green.
fn roots(c: &Screen) {
    let (w, h) = (c.w, c.h);
    let g = h * 54 / 100;
    sky(c, 0, g, (0x1A120C, 0x3A2616, 0xA8642E));
    // The sun, half set, with the gaps of an old poster.
    let (sx, sr) = (w * 68 / 100, h / 7);
    for y in g - sr..g {
        let dy = g - y;
        if dy % 12 < 2 + (sr - dy) / 12 && dy < sr * 2 / 3 {
            continue;
        }
        let half = isqrt(sr * sr - dy * dy);
        c.rect(sx - half, y, 2 * half, 1, mix(GOLD, RED, sr - dy, sr));
    }
    // The ground and its stripes.
    for y in g..h {
        c.rect(0, y, w, 1, mix(0x2A1A10, VINYL, y - g, h - g));
    }
    ground_stripes(c, g);
    // The palm's trunk, bending a little, then its fronds.
    let tx = w * 28 / 100;
    let top = g - h * 34 / 100;
    let mut prev = (tx, g);
    for k in 1..=24 {
        let y = g - (g - top) * k / 24;
        let x = tx + (h / 14) * k * k / 576;
        c.line(prev.0, prev.1, x, y, (14 - k / 3).max(5), VINYL);
        prev = (x, y);
    }
    let (fx, fy) = prev;
    // Seven fronds bending down, each with its leaflets hanging from it.
    let n = 14;
    for (deg, len) in [(12, 150), (42, 170), (74, 130), (106, 130), (138, 170), (168, 150), (196, 110)] {
        let len = len * h / 1080 * 2;
        let mut p = (fx, fy);
        for k in 1..=n {
            let q = (
                fx + len * k / n * sin1000(deg + 90) / 1000,
                fy - len * k / n * sin1000(deg) / 1000 + len * k * k / (n * n) * 45 / 100,
            );
            c.line(p.0, p.1, q.0, q.1, (5 - k / 4).max(2), VINYL);
            if k >= 2 {
                let leaf = len * (n - k + 4) / (n * 4);
                for turn in [70, -70] {
                    let a = deg + turn;
                    let tip = (q.0 + leaf * sin1000(a + 90) / 1000, q.1 - leaf * sin1000(a) / 1000 + leaf * 2 / 3);
                    c.line(q.0, q.1, tip.0, tip.1, 2, VINYL);
                }
            }
            p = q;
        }
    }
    // The roots: waves going down and out, thinner as they go.
    let deep = h - g - 48;
    for (i, &(spread, amp, col)) in
        [(-9, 14, WOOD), (-5, 20, RED), (-2, 12, WOOD), (2, 18, GOLD), (5, 12, WOOD), (9, 22, GREEN), (12, 10, WOOD)]
            .iter()
            .enumerate()
    {
        let mut prev = (tx, g + 6);
        for d in (0..deep).step_by(4) {
            let wave = amp * sin1000(d * 3 + i as i32 * 50) / 1000 * (d + 40) / (deep / 2 + 40);
            let x = tx + spread * d * w / (deep * 60).max(1) + wave;
            let thick = if col == WOOD { (7 - d * 7 / deep).max(1) } else { 2 };
            c.line(prev.0, prev.1, x, g + 6 + d, thick, col);
            prev = (x, g + 6 + d);
        }
    }
}

/// *Vinyl*: a large record with grooves and a red, gold and green label.
fn vinyl(c: &Screen) {
    let (w, h) = (c.w, c.h);
    sky(c, 0, h, (0x3A2616, 0x231710, VINYL));
    let (cx, cy, r) = (w * 60 / 100, h * 45 / 100, h.min(w) * 40 / 100);
    record(c, (cx, cy), r, 0);
    // A 7-inch single leaning on it, left.
    record(c, (w * 22 / 100, h * 62 / 100), r * 2 / 5, 30);
}

/// *Sound system*: a wall of speaker boxes at dusk, silhouettes only.
fn sound_system(c: &Screen) {
    let (w, h) = (c.w, c.h);
    let g = h * 66 / 100;
    sky(c, 0, g, (0x140E0A, 0x5A2A18, 0xE0901A));
    for y in g..h {
        c.rect(0, y, w, 1, mix(0x1E1410, VINYL, y - g, h - g));
    }
    ground_stripes(c, g);
    let b = (h / 9).max(40);
    let cols = w / b;
    let first = (w - cols * b) / 2;
    for k in 0..cols {
        // Stacks two to four boxes high, highest in the middle.
        let from_mid = (k - cols / 2).abs();
        let high = match from_mid {
            0..=1 => 4,
            2..=3 => 3,
            _ if from_mid % 2 == 0 => 2,
            _ => 1,
        };
        for j in 0..high {
            let (x, y) = (first + k * b, g + 4 - (j + 1) * b);
            c.rect(x, y, b, b + 4, VINYL);
            c.frame(x, y, b - 2, b - 2, 0x2E2620);
            let (ox, oy) = (x + b / 2 - 1, y + b / 2 - 1);
            let r = b * 36 / 100;
            for yy in -r..=r {
                for xx in -r..=r {
                    let d = xx * xx + yy * yy;
                    if d <= r * r {
                        let col = if d > (r - 3) * (r - 3) {
                            0x3A2E24
                        } else if d < (r / 4) * (r / 4) {
                            0x2E2620
                        } else {
                            0x1C1814
                        };
                        c.put(ox + xx, oy + yy, col);
                    }
                }
            }
        }
    }
}

/// A record at `(cx, cy)` with radius `r`: grooves, a fixed sheen and a
/// label in red, gold and green turned by `deg` degrees (it turns while it
/// plays). Only the pixels inside the clip are worked out.
pub fn record(c: &Screen, (cx, cy): (i32, i32), r: i32, deg: i32) {
    let label = r * 34 / 100;
    let hole = (r / 30).max(2);
    let (sn, cs) = (sin1000(deg), sin1000(deg + 90));
    let (x0, y0, x1, y1) = c.clip();
    for dy in (-r).max(y0 - cy)..=r.min(y1 - 1 - cy) {
        let row = dy * dy;
        let mut rad = isqrt(row + ((-r).max(x0 - cx)).pow(2));
        for dx in (-r).max(x0 - cx)..=r.min(x1 - 1 - cx) {
            let d = row + dx * dx;
            if d > r * r {
                continue;
            }
            // The radius, kept up along the row.
            while (rad + 1) * (rad + 1) <= d {
                rad += 1;
            }
            while rad * rad > d {
                rad -= 1;
            }
            let col = if rad < hole {
                SAND
            } else if rad < label {
                // The label: sand, three thin rings at its edge (stripes,
                // never a flag) and two printed lines that turn with it.
                let (u, v) = ((dx * cs + dy * sn) / 1000, (-dx * sn + dy * cs) / 1000);
                if rad >= label - 2 {
                    VINYL
                } else if rad >= label - 8 {
                    ROOTS_STRIPES[((label - 3 - rad) / 2).clamp(0, 2) as usize]
                } else if u > hole + 3
                    && u < label - 11
                    && (v.abs() <= 1 || (v + label / 4).abs() <= 1 && u < label / 2)
                {
                    WOOD
                } else {
                    SAND
                }
            } else if rad >= r - 2 {
                0x3A3A3A
            } else {
                // Grooves, and a light that stays where it is.
                let groove = if rad % 4 == 0 { 0x242424 } else { VINYL };
                let sheen = (dx - dy).abs() < r / 6 || (dx - dy).abs() < r / 3 && (dx + dy) % 3 == 0;
                if sheen && rad > label + 4 {
                    mix(groove, 0x5A5A5A, 1, 3)
                } else {
                    groove
                }
            };
            c.put(cx + dx, cy + dy, col);
        }
    }
}

// ------------------------------------------------------------ the Gramophone

/// The Gramophone tile (step 383): a turntable on the desk. Shown by
/// default with the Roots look and in any look from the Neo menu
/// (*Gramofon · Gramophone*). A click on the record starts or stops it (the
/// tonearm moves across or lifts), a click on 33 or 45 picks the speed.
/// It turns now without sound: sound comes with the audio driver.
pub static SHOWN: AtomicBool = AtomicBool::new(false);
pub static PLAYING: AtomicBool = AtomicBool::new(false);
pub static FAST: AtomicBool = AtomicBool::new(false);
/// Set once it has been on the desk or picked in the Neo menu: from then
/// on only the Neo menu shows or hides it.
pub static PICKED: AtomicBool = AtomicBool::new(false);
/// The label's turn in degrees and the tonearm's way across (0 at rest,
/// 100 on the record).
static ANGLE: AtomicI32 = AtomicI32::new(0);
static ARM: AtomicI32 = AtomicI32::new(0);
/// Milliseconds since it started playing, for Dijana's nod on the beat.
static PLAYED_MS: AtomicI32 = AtomicI32::new(0);

pub const GW: i32 = 192;
pub const GH: i32 = 184;
/// Under the Calculator when the desk has room there (the owner's test,
/// 3.12.2026), else at the top left; then where the mouse moved it.
pub fn at() -> Rect {
    // The Calculator's own place, not where the mouse moved it.
    let (cx, cy, cw, ch) = super::calc_at();
    let (cdx, cdy) = super::tile_off(2);
    let (cx, cy) = (cx - cdx, cy - cdy);
    let (ox, oy) = super::tile_off(3);
    let under = cy + ch + 16;
    let (x, y) = if under + GH <= super::desk_h() - 50 && cx > GW {
        (cx + cw - GW, under)
    } else {
        (100, super::desk_top() + 8)
    };
    (x + ox, y + oy, GW, GH)
}
/// What to draw again when it changes: the tile, its shadow and the
/// guest's place beside it.
pub fn area() -> Rect {
    let (x, y, w, h) = at();
    let gx = guest_x();
    (x.min(gx), y, w + 76, h + 8)
}
/// The guest's place: left of the tile when there is room (the tile is
/// at the right of a large desk), else right of it.
fn guest_x() -> i32 {
    let (x, _, w, _) = at();
    if x > 80 {
        x - 68
    } else {
        x + w + 4
    }
}
fn centre() -> (i32, i32) {
    let (x, y, _, _) = at();
    // y + 92 keeps the record inside the plinth, above the bottom row
    // (owner, 2026-12-27: the visualisation sat over the turntable).
    (x + 78, y + 92)
}

/// The Hi-Fi line on the tile (owner, 2026-12-27): every look but Roots,
/// unless a skin is chosen; skin 6 asks for it in any look.
pub fn hifi() -> bool {
    match SKIN.load(Ordering::Relaxed) {
        6 => true,
        0 => !on(),
        _ => false,
    }
}
const R: i32 = 58;
fn pivot() -> (i32, i32) {
    let (x, y, _, _) = at();
    (x + 168, y + 42)
}
fn speed_box(fast: bool) -> Rect {
    let (x, y, _, _) = at();
    (x + 8 + if fast { 30 } else { 0 }, y + GH - 24, 26, 18)
}

/// What a click at a point does on the tile, if it is on it.
pub enum Press {
    Record,
    Speed(bool),
}
pub fn press_at((px, py): (i32, i32)) -> Option<Press> {
    if !SHOWN.load(Ordering::Relaxed) {
        return None;
    }
    if hifi() {
        // The deck's front plays and stops; no record speeds on it.
        let (x, y, w, _) = at();
        return ((x + 6..x + w - 6).contains(&px) && (y + 24..y + 156).contains(&py)).then_some(Press::Record);
    }
    for fast in [false, true] {
        let (x, y, w, h) = speed_box(fast);
        if (x..x + w).contains(&px) && (y..y + h).contains(&py) {
            return Some(Press::Speed(fast));
        }
    }
    let (cx, cy) = centre();
    let (dx, dy) = (px - cx, py - cy);
    (dx * dx + dy * dy <= (R + 6) * (R + 6)).then_some(Press::Record)
}

/// Starts or stops the record; true if it plays now.
pub fn toggle() -> bool {
    let now = !PLAYING.load(Ordering::Relaxed);
    PLAYING.store(now, Ordering::Relaxed);
    PLAYED_MS.store(0, Ordering::Relaxed);
    now
}

/// Time passes (`ms`): the record turns while it plays and the tonearm
/// moves. Returns whether the tile must be drawn again.
pub fn tick(ms: i32) -> bool {
    if !SHOWN.load(Ordering::Relaxed) {
        return false;
    }
    let playing = PLAYING.load(Ordering::Relaxed);
    let arm = ARM.load(Ordering::Relaxed);
    let target = if playing { 100 } else { 0 };
    let mut changed = false;
    if arm != target {
        let step = (ms / 4).max(1);
        ARM.store(if arm < target { (arm + step).min(target) } else { (arm - step).max(target) }, Ordering::Relaxed);
        changed = true;
    }
    if playing && arm == 100 {
        let t = PLAYED_MS.fetch_add(ms, Ordering::Relaxed) + ms;
        // 33 1/3 turns a minute are 200 degrees a second, 45 are 270; a
        // new picture every 100 ms is enough.
        if t / 100 != (t - ms) / 100 {
            let per_s = if FAST.load(Ordering::Relaxed) { 270 } else { 200 };
            ANGLE.store((ANGLE.load(Ordering::Relaxed) + per_s / 10) % 360, Ordering::Relaxed);
            changed = true;
        }
    }
    changed
}

/// Dijana's nod while a record plays (not while she sleeps): one pixel
/// down on each beat of a one-drop at 75 beats a minute.
pub fn nod() -> i32 {
    if !PLAYING.load(Ordering::Relaxed) || ARM.load(Ordering::Relaxed) < 100 {
        return 0;
    }
    i32::from(PLAYED_MS.load(Ordering::Relaxed) % 800 < 200)
}

/// The tile: a palm-wood plinth, the record, the tonearm, the speed and
/// what it is doing.
pub fn draw(s: &Screen) {
    if !SHOWN.load(Ordering::Relaxed) {
        return;
    }
    let (x, y, w, h) = at();
    s.rect(x + 5, y + 6, w, h, mix(pal().wall_bottom, 0, 1, 2));
    s.rect(x, y, w, h, pal().tile);
    s.frame(x, y, w, h, pal().line);
    single(s, x + 8, y + 5);
    // In the desk's language, like the Clock and the Meter (owner's
    // Cyrillic test, 9.12.2026: it stayed in Latin).
    s.text(x + 22, y + 6, super::lang::pick("Gramofon", "Gramophone").as_str(), 1, pal().ink);
    if hifi() {
        hifi_tile(s, (x, y, w, h));
        return;
    }
    // The plinth, in the skin's colours (steps 312, 328, 441); it ends
    // above the bottom row, so the speeds and the visualisation are not
    // drawn over it.
    let sk = skin_colours();
    s.rect(x + 6, y + 26, w - 12, 130, sk.base);
    s.frame(x + 6, y + 26, w - 12, 130, sk.edge);
    for k in 0..6 {
        // The wood's grain, or the player's lines.
        s.rect(x + 10, y + 34 + k * 22, w - 20, 1, sk.grain);
    }
    let (cx, cy) = centre();
    s.disc(cx, cy, R + 4, 0x2A2A2A);
    if sk.cd {
        compact_disc(s, (cx, cy), R, ANGLE.load(Ordering::Relaxed));
    } else {
        record(s, (cx, cy), R, ANGLE.load(Ordering::Relaxed));
    }
    // The tonearm: from its pivot, at rest along the right edge, playing
    // with its head on the record's grooves.
    let (pxc, pyc) = pivot();
    s.disc(pxc, pyc, 8, 0x3A3A3A);
    s.disc(pxc, pyc, 4, SAND);
    let arm = ARM.load(Ordering::Relaxed);
    // From 180 degrees (straight down) to 212 (onto the grooves).
    let deg = 180 + arm * 32 / 100;
    let len = 96;
    let (ex, ey) = (pxc + len * sin1000(deg) / 1000, pyc - len * sin1000(deg + 90) / 1000);
    s.line(pxc, pyc, ex, ey, 3, 0xC8C8C0);
    s.rect(ex - 4, ey - 3, 9, 8, 0x3A3A3A);
    s.rect(ex - 2, ey - 1, 5, 4, GOLD);
    // Speed and state.
    let fast = FAST.load(Ordering::Relaxed);
    for (f, label) in [(false, "33"), (true, "45")] {
        let (bx, by, bw, bh) = speed_box(f);
        let lit = f == fast;
        s.rect(bx, by, bw, bh, if lit { pal().accent } else { pal().page });
        s.frame(bx, by, bw, bh, pal().line);
        s.text(bx + 5, by + 1, label, 1, if lit { pal().page } else { pal().ink });
    }
    let playing = PLAYING.load(Ordering::Relaxed);
    let words = if playing { super::lang::pick("Svira", "Plays") } else { super::lang::pick("Stoji", "Stopped") };
    s.text(x + 68, y + h - 22, words.as_str(), 1, pal().ink);
    if playing {
        visualisation(s, (x + 122, y + h - 24, 62, 18));
    }
    // The guest resident dances beside it while it plays, once it is here.
    if playing && on() {
        guest(s, (guest_x(), y + h - 52));
    }
}

/// The Hi-Fi tile: a black deck with an amber display, the state and the
/// look's visualisation inside the display, two silver knobs, nothing
/// over anything else.
fn hifi_tile(s: &Screen, (x, y, w, _): (i32, i32, i32, i32)) {
    s.rect(x + 6, y + 24, w - 12, 132, 0x24272D);
    for k in 0..6 {
        s.rect(x + 6, y + 30 + k * 20, w - 12, 1, 0x30343A);
    }
    s.frame(x + 6, y + 24, w - 12, 132, 0x5A6068);
    // The display.
    s.rect(x + 14, y + 32, w - 28, 92, 0x0C0D0F);
    s.frame(x + 14, y + 32, w - 28, 92, 0x5A6068);
    let playing = PLAYING.load(Ordering::Relaxed);
    let amber = 0xF0A030;
    let words = if playing { super::lang::pick("SVIRA", "PLAY") } else { super::lang::pick("STOP", "STOP") };
    s.text(x + 22, y + 38, words.as_str(), 1, amber);
    let sec = PLAYED_MS.load(Ordering::Relaxed) / 1000;
    let mut t = [b'0'; 5];
    t[0] += (sec / 600 % 10) as u8;
    t[1] += (sec / 60 % 10) as u8;
    t[2] = b':';
    t[3] += (sec % 60 / 10) as u8;
    t[4] += (sec % 10) as u8;
    s.text(x + w - 70, y + 38, core::str::from_utf8(&t).unwrap_or(""), 1, amber);
    if playing {
        visualisation(s, (x + 22, y + 58, w - 44, 58));
    } else {
        s.rect(x + 22, y + 112, w - 44, 2, 0x30343A);
    }
    // Two knobs below the display.
    for kx in [x + 34, x + w - 34] {
        s.disc(kx, y + 140, 10, 0x9AA0A8);
        s.disc(kx, y + 140, 7, 0xC8CCD2);
        s.rect(kx - 1, y + 131, 2, 6, 0x24272D);
    }
    s.text(x + w / 2 - 20, y + 136, "HI-FI", 1, 0x8A9099);
}

// ------------------------------------------------- Dijana and the guest

/// Dijana Roots (step 384): her cap, sunglasses and headphones over frame
/// `frame` drawn at `(x, y)`, in the Roots look only.
pub fn dijana_over(s: &Screen, (x, y): (i32, i32), frame: usize) {
    if !on() {
        return;
    }
    let (dx, dy) = dijana_roots::OFFSET[frame % dijana_roots::OFFSET.len()];
    s.sprite(
        x + dijana_roots::OX + dx,
        y + dijana_roots::OY + dy,
        &dijana_roots::OVERLAY,
        dijana_roots::W,
        &dijana_roots::PALETTE,
        1,
    );
}

/// Her cap and sunglasses on her head on the Bar (the head is cut from
/// the first frame at 36, 6).
pub fn head_over(s: &Screen, (x, y): (i32, i32)) {
    if !on() {
        return;
    }
    // Only the rows down to the sunglasses.
    let rows = 15 * dijana_roots::W as usize;
    s.sprite(
        x + dijana_roots::OX - 36,
        y + dijana_roots::OY - 6,
        &dijana_roots::OVERLAY[..rows],
        dijana_roots::W,
        &dijana_roots::PALETTE,
        1,
    );
}

/// A guest resident: a sprite in its own colours.
#[allow(dead_code)]
pub struct Guest {
    /// Its slot's name in the theme (`resident.guest`).
    pub slot: &'static str,
    pub w: i32,
    pub pixels: &'static [u8],
    pub palette: &'static [u32],
}

/// The guest resident's slot (step 384): `resident.guest = "roots-guest"`,
/// beside the turntable, where a guest dances while a record plays in the
/// Roots look. It stays EMPTY until our own second resident is drawn
/// (docs/RESIDENTS.md); a licensed character would come as a package of
/// its own with its own licence, never in this GPL repository.
#[allow(dead_code)]
pub const GUEST_SLOT: &str = "roots-guest";
pub const GUEST: Option<Guest> = None;

fn guest(s: &Screen, (x, y): (i32, i32)) {
    if let Some(g) = GUEST {
        let bob = i32::from(nod() != 0) * 2;
        s.sprite(x, y - bob, g.pixels, g.w, g.palette, 1);
    }
}

// ------------------------------------------------------------------- icons

/// Small icons in the Roots style (step 382), 12 x 12, for the Neo menu.
/// Folders are a crate of records.
pub fn crate_icon(s: &Screen, x: i32, y: i32) {
    s.rect(x, y + 4, 12, 8, WOOD);
    s.frame(x, y + 4, 12, 8, 0x4A2E1A);
    s.rect(x + 1, y + 7, 10, 1, 0x4A2E1A);
    // Record sleeves standing in it.
    for (k, col) in [RED, GOLD, GREEN].iter().enumerate() {
        s.rect(x + 2 + 3 * k as i32, y + 1 + k as i32, 2, 4, *col);
    }
}
/// Music is a 7-inch single.
pub fn single(s: &Screen, x: i32, y: i32) {
    s.disc(x + 6, y + 6, 6, VINYL);
    s.disc(x + 6, y + 6, 2, RED);
    s.put(x + 6, y + 6, SAND);
}
/// Settings and looks are a mixing desk knob.
pub fn knob(s: &Screen, x: i32, y: i32) {
    s.disc(x + 6, y + 6, 6, 0x3A3A3A);
    s.disc(x + 6, y + 6, 4, 0x9A9A90);
    s.line(x + 6, y + 6, x + 9, y + 3, 1, VINYL);
    s.put(x + 1, y + 11, GREEN);
    s.put(x + 11, y + 11, RED);
}
/// The trash is a woven basket (kept for the Bin, which has no place on
/// the desk yet).
#[allow(dead_code)]
pub fn basket(s: &Screen, x: i32, y: i32) {
    s.rect(x + 1, y + 3, 10, 9, 0xC9A060);
    for k in 0..3 {
        s.rect(x + 1, y + 5 + 3 * k, 10, 1, WOOD);
        s.rect(x + 2 + 3 * k, y + 3, 1, 9, WOOD);
    }
    s.rect(x, y + 2, 12, 1, WOOD);
}
/// A small picture: the backdrop item.
pub fn palm(s: &Screen, x: i32, y: i32) {
    s.rect(x, y + 9, 12, 3, GOLD);
    s.line(x + 5, y + 11, x + 7, y + 3, 2, WOOD);
    s.line(x + 7, y + 3, x + 1, y + 4, 1, GREEN);
    s.line(x + 7, y + 3, x + 12, y + 5, 1, GREEN);
    s.line(x + 7, y + 3, x + 6, y, 1, GREEN);
}

// ------------------------------------------- skins and the visualisation

/// The Gramophone's skin (steps 312 and 328; `GRAMOPHONE SKIN`): 0 follows
/// the look (step 441), 1 palm wood, 2 Platinum CD player, 3 Silver Remote
/// (CDTV), 4 Blue Disc (CD32), 5 Gold Lines (3DO). The CD skins play a
/// compact disc instead of a record. All drawn by us; no maker's artwork.
/// Inspired by: Winamp skins (1997), the CDTV (1991), the CD32 (1993), the
/// 3DO (1993), Mac OS 8's Platinum appearance (1997).
pub static SKIN: AtomicU64 = AtomicU64::new(0);

struct Skin {
    base: u32,
    grain: u32,
    edge: u32,
    cd: bool,
}

fn skin_colours() -> Skin {
    let sk = |base, grain, edge, cd| Skin { base, grain, edge, cd };
    match SKIN.load(Ordering::Relaxed) {
        1 => sk(WOOD, 0x6A4226, 0x4A2E1A, false),
        2 => sk(0xDDDDDD, 0xC4C4C4, 0x808080, true),
        3 => sk(0x1A1A1A, 0x2E2E2E, 0x000000, true),
        4 => sk(0x34343E, 0x2A50A0, 0x16161C, true),
        5 => sk(0x101010, 0x8A6A20, 0x000000, true),
        // Follow the look (step 441): Roots and Neo Silver keep the palm
        // wood; the others take their accent and border.
        _ if on() || LOOK.load(Ordering::Relaxed) == 0 => sk(WOOD, 0x6A4226, 0x4A2E1A, false),
        _ => sk(mix(pal().accent, 0x000000, 1, 2), pal().accent, pal().line, false),
    }
}

/// A compact disc for the CD skins: silver, the rainbow of its tracks in
/// rings, a sheen that turns with it, the clear hub.
fn compact_disc(c: &Screen, (cx, cy): (i32, i32), r: i32, deg: i32) {
    const HUES: [u32; 6] = [0xE0B0D0, 0xB0C8F0, 0xB0F0E0, 0xE8F0B0, 0xF0C8A0, 0xD8D8E0];
    c.disc(cx, cy, r, 0xC8CCD2);
    let mut k = r - 3;
    while k > r / 3 {
        c.disc(cx, cy, k, HUES[((k / 5) % 6) as usize]);
        c.disc(cx, cy, k - 2, mix(HUES[((k / 5) % 6) as usize], 0xC8CCD2, 1, 2));
        k -= 5;
    }
    let (sn, cs) = (sin1000(deg), sin1000(deg + 90));
    for t in -2..=2 {
        let (dx, dy) = (cs * (r - 4) / 1000, sn * (r - 4) / 1000);
        c.line(cx - dx + t, cy - dy, cx + dx + t, cy + dy, 1, 0xFFFFFF);
    }
    c.disc(cx, cy, r / 3, 0xE8ECF0);
    c.disc(cx, cy, r / 6, 0x9AA0A8);
    c.disc(cx, cy, r / 12 + 1, pal().tile);
}

/// The look's own music visualisation while it plays (step 441): QL
/// paper and ink bars in the ICE looks, copper bars in the Amiga looks,
/// gold sparks in Gold Cabinet, and the look's accent bars elsewhere.
/// It follows the turntable's clock, so it stands still when stopped.
/// Inspired by: Winamp's spectrum (1997), the Amiga copper (1985).
fn visualisation(s: &Screen, (x, y, w, h): (i32, i32, i32, i32)) {
    let t = PLAYED_MS.load(Ordering::Relaxed) / 100;
    let level = |k: i32| -> i32 {
        let v = (t * 37 + k * 53 + (t / 3) * k * 11) % 97;
        2 + v * (h - 2) / 97
    };
    match LOOK.load(Ordering::Relaxed) {
        1 | 3 => {
            s.rect(x, y, w, h, 0x000000);
            for k in 0..(w / 8) {
                let l = level(k);
                s.rect(x + 1 + k * 8, y + h - l, 6, l, if k % 2 == 0 { 0x00D000 } else { 0xD00000 });
            }
        }
        8..=11 => {
            // Copper: bands of colour that slide up and down.
            for r in 0..h {
                let band = ((r + t) % 12) as u32;
                let c = mix(0x2040C0, 0xF0A030, band as i32, 11);
                s.rect(x, y + r, w, 1, c);
            }
        }
        12 => {
            s.rect(x, y, w, h, 0x000000);
            for k in 0..14 {
                let (px, py) = ((k * 29 + t * 7) % w, (k * 13 + t * 5) % h);
                s.rect(x + px, y + py, 2, 2, 0xFFD34D);
            }
        }
        _ => {
            s.rect(x, y, w, h, pal().page);
            for k in 0..(w / 8) {
                let l = level(k);
                s.rect(x + 1 + k * 8, y + h - l, 6, l, pal().accent);
            }
            s.frame(x, y, w, h, pal().line);
        }
    }
}
