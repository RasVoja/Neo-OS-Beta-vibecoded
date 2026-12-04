//! The look *Ја волим Србију*'s own pictures (steps 592 and 593,
//! docs/SRBIJA-THEME.md): three backdrops, the *Feast* on the spit, Dijana's
//! folk costume and the guest Čika Bre on the Bar. All drawn by us in code;
//! no picture, flag or symbol taken from anywhere.
//!
//! Inspired by: Sunday lunch in Šumadija, village fairs (vašar), the
//! Serbian folk costume (šajkača, gunj, jelek, opanci).

use super::{mix, sin1000, Screen, LOOK, SRBIJA_LOOK};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};

/// Whether the desk shows the look now.
pub fn on() -> bool {
    LOOK.load(Ordering::Relaxed) == SRBIJA_LOOK
}

const RED: u32 = 0xB22222;
const WHITE: u32 = 0xFFFFFF;
const WALNUT: u32 = 0x6B4226;
const CREAM: u32 = 0xF3EBD8;
const SKIN: u32 = 0xE8B48A;
const DARK: u32 = 0x2A1A10;

// ---------------------------------------------------------------- backdrops

/// 0 Šumadija, 1 Lunch in the yard, 2 Village fair. The Neo menu's
/// *Pozadina · Backdrop* goes to the next one in this look.
pub static BACKDROP: AtomicU64 = AtomicU64::new(0);
pub const BACKDROPS: u64 = 3;
pub const BACKDROP_NAMES: [(&str, &str); BACKDROPS as usize] =
    [("Šumadija", "Šumadija"), ("Ručak u dvorištu", "Lunch in the yard"), ("Vašar", "Village fair")];

pub fn next_backdrop() -> u64 {
    (BACKDROP.load(Ordering::Relaxed) + 1) % BACKDROPS
}

/// The *Feast* on the spit (step 592): 0 a piglet, 1 a lamb, 2 gibanica and
/// proja for those who eat no meat or no pork. `SETENV SAVE gozba prase |
/// jagnje | gibanica` in Neo DOS.
pub static FEAST: AtomicU64 = AtomicU64::new(0);

/// Čika Bre on the Bar (step 593); `SETENV SAVE cikabre off` hides him.
pub static GUEST_SHOWN: AtomicBool = AtomicBool::new(true);

/// Paints the backdrop now chosen over the whole canvas `c`.
pub fn backdrop(c: &Screen) {
    match BACKDROP.load(Ordering::Relaxed) {
        1 => yard(c),
        2 => fair(c),
        _ => sumadija(c),
    }
}

fn sky(c: &Screen, y0: i32, y1: i32, top: u32, bottom: u32) {
    for y in y0..y1 {
        c.rect(0, y, c.w, 1, mix(top, bottom, y - y0, (y1 - y0).max(1)));
    }
}

/// A hill: the ground under a gentle wave from `y` at its crest.
fn hill(c: &Screen, y: i32, amp: i32, period: i32, phase: i32, col: u32) {
    for x in 0..c.w {
        let top = y - amp * sin1000((x * 360 / period.max(1) + phase) % 360) / 1000;
        c.rect(x, top, 1, c.h - top, col);
    }
}

/// A plum tree: a trunk and a round crown with dark plums.
fn plum_tree(c: &Screen, x: i32, ground: i32, size: i32) {
    c.rect(x - size / 10, ground - size, size / 5, size, 0x4A3020);
    c.disc(x, ground - size, size * 6 / 10, 0x3E6B2A);
    c.disc(x - size / 3, ground - size + size / 6, size * 4 / 10, 0x4F7F33);
    for k in 0..6 {
        let a = k * 60 + 15;
        let (px, py) = (x + size * 4 / 10 * sin1000(a) / 1000, ground - size + size * 3 / 10 * sin1000(a + 90) / 1000);
        c.disc(px, py, (size / 18).max(2), 0x4B2A6B);
    }
}

/// A Šumadija house: white walls, a brown roof, a small window and door.
fn house(c: &Screen, x: i32, ground: i32, w: i32) {
    let h = w * 6 / 10;
    c.rect(x, ground - h, w, h, 0xF4F1E8);
    for k in 0..w / 2 + 4 {
        c.rect(x - 4 + k, ground - h - k * 6 / 10, w + 8 - 2 * k, 2, 0x8A4B2A);
    }
    c.rect(x + w / 6, ground - h * 6 / 10, w / 5, h / 3, 0x6FA0C8);
    c.frame(x + w / 6, ground - h * 6 / 10, w / 5, h / 3, WALNUT);
    c.rect(x + w * 6 / 10, ground - h / 2, w / 5, h / 2, WALNUT);
}

/// *Šumadija*: green hills under a clear sky, plum trees, a white house.
fn sumadija(c: &Screen) {
    let (w, h) = (c.w, c.h);
    sky(c, 0, h, 0x9CC8E8, 0xE8F0E0);
    hill(c, h * 45 / 100, h / 20, w * 3 / 4, 40, 0x8DB45A);
    hill(c, h * 58 / 100, h / 24, w / 2, 200, 0x6F9A44);
    let ground = h * 72 / 100;
    hill(c, ground, h / 30, w, 120, 0x557F33);
    house(c, w * 62 / 100, ground + h / 60, w / 9);
    for (k, x) in [12, 24, 40, 84, 92].iter().enumerate() {
        plum_tree(c, w * x / 100, ground + h / 40 + (k as i32 % 2) * h / 40, h / 9);
    }
}

/// The feast on its spit at `(x, y)` (the spit's left end), `len` long.
pub fn feast(c: &Screen, x: i32, y: i32, len: i32, golden: i32) {
    // The fire under it, then the two forks and the spit.
    for k in 0..5 {
        c.disc(x + len / 6 + k * len / 6, y + len / 5, len / 14, if k % 2 == 0 { 0xE86A10 } else { 0xF2B705 });
    }
    c.line(x, y - len / 10, x, y + len / 4, 3, DARK);
    c.line(x + len, y - len / 10, x + len, y + len / 4, 3, DARK);
    c.line(x - 4, y, x + len + 4, y, 2, 0x707070);
    let body = mix(0xE8A070, 0xB8601E, golden, 100);
    match FEAST.load(Ordering::Relaxed) {
        1 => {
            // A lamb: a long body with a lighter fleece edge.
            c.disc(x + len / 2, y, len / 5, body);
            c.disc(x + len / 3, y, len / 6, body);
            c.disc(x + len * 7 / 10, y - 2, len / 8, mix(body, CREAM, 1, 3));
        }
        2 => {
            // Gibanica on a tray and a proja beside it: no spit turns.
            c.rect(x + len / 6, y - len / 10, len / 3, len / 8, 0xE0B050);
            c.rect(x + len / 6, y - len / 10, len / 3, 2, 0xB07020);
            c.rect(x + len * 6 / 10, y - len / 12, len / 4, len / 10, 0xF0D070);
        }
        _ => {
            // A piglet: round body, a snout and a curl of a tail.
            c.disc(x + len / 2, y, len / 5, body);
            c.disc(x + len * 3 / 4, y - 2, len / 9, body);
            c.disc(x + len * 3 / 4 + len / 10, y - 1, len / 30 + 1, mix(body, RED, 1, 3));
            c.ring(x + len / 4, y - len / 10, len / 30 + 1, body);
            // An ear and an eye, so it reads as a piglet from afar.
            c.rect(x + len * 3 / 4 - 2, y - len / 9 - 3, 4, 4, mix(body, DARK, 1, 3));
            c.put(x + len * 3 / 4 + len / 20, y - len / 30, DARK);
        }
    }
}

/// *Lunch in the yard*: the long table with its cloth, guests as
/// silhouettes, and the feast on the spit.
fn yard(c: &Screen) {
    let (w, h) = (c.w, c.h);
    sky(c, 0, h / 2, 0xF2C88A, 0xF8E8C0);
    hill(c, h / 2, h / 40, w, 60, 0x7FA34A);
    for y in h / 2..h {
        c.rect(0, y, w, 1, mix(0x7FA34A, 0x4F7030, y - h / 2, h / 2));
    }
    plum_tree(c, w * 8 / 100, h * 62 / 100, h / 6);
    let ty = h * 68 / 100;
    // Guests behind the table.
    for k in 0..7 {
        let gx = w * 22 / 100 + k * w * 6 / 100;
        c.disc(gx, ty - h / 14, h / 50, 0x3A2A20);
        c.rect(gx - h / 50, ty - h / 18, h / 25, h / 18, 0x3A2A20);
    }
    c.rect(w * 18 / 100, ty, w * 44 / 100, h / 60, WHITE);
    c.rect(w * 18 / 100, ty + h / 60, w * 44 / 100, h / 40, 0xF0F0F0);
    for k in 0..w * 44 / 100 / 12 {
        c.rect(w * 18 / 100 + k * 12, ty + h / 60 + h / 40 - 2, 6, 2, RED);
    }
    c.rect(w * 20 / 100, ty + h / 60, 4, h / 12, WALNUT);
    c.rect(w * 60 / 100, ty + h / 60, 4, h / 12, WALNUT);
    // In front of the table, where the Clock and the Meter do not stand.
    feast(c, w * 30 / 100, h * 84 / 100, w / 5, 80);
}

/// *Village fair*: a dusk sky, strings of lights, striped stalls and a
/// wheel.
fn fair(c: &Screen) {
    let (w, h) = (c.w, c.h);
    sky(c, 0, h * 7 / 10, 0x2A2050, 0xE88A50);
    for y in h * 7 / 10..h {
        c.rect(0, y, w, 1, mix(0x4A3A30, 0x201810, y - h * 7 / 10, h * 3 / 10));
    }
    // The wheel.
    let (wx, wy, r) = (w * 78 / 100, h * 42 / 100, h / 5);
    c.ring(wx, wy, r, 0xF2E0B0);
    for a in (0..360).step_by(30) {
        c.line(wx, wy, wx + r * sin1000(a) / 1000, wy + r * sin1000(a + 90) / 1000, 1, 0xF2E0B0);
        c.disc(
            wx + r * sin1000(a) / 1000,
            wy + r * sin1000(a + 90) / 1000,
            4,
            [RED, 0xF2B705, 0x3A8AD0][(a / 30 % 3) as usize],
        );
    }
    c.line(wx, wy, wx - r / 2, h * 7 / 10, 3, 0x806040);
    c.line(wx, wy, wx + r / 2, h * 7 / 10, 3, 0x806040);
    // Stalls with striped roofs.
    for k in 0..4 {
        let sx = w * 6 / 100 + k * w * 15 / 100;
        let sy = h * 7 / 10;
        c.rect(sx, sy - h / 10, w / 9, h / 10, 0x5A4030);
        for s in 0..6 {
            c.rect(
                sx - 4 + s * (w / 9 + 8) / 6,
                sy - h / 10 - h / 30,
                (w / 9 + 8) / 6,
                h / 30,
                if s % 2 == 0 { RED } else { WHITE },
            );
        }
    }
    // Strings of lights hanging between poles.
    for s in 0..3 {
        let (x0, x1) = (s * w / 3, (s + 1) * w / 3);
        for k in 0..12 {
            let x = x0 + (x1 - x0) * k / 12;
            let t = (x - x0) * 1000 / (x1 - x0).max(1);
            let sag = h / 14 * (4 * t * (1000 - t) / 1000) / 1000;
            c.disc(x, h / 6 + sag, 3, [0xFFE080, 0xFF8080, 0x80E0FF][(k % 3) as usize]);
        }
    }
}

// ------------------------------------------------- Dijana and the guest

/// Dijana's costume (step 593): a red head scarf with white dots and an
/// embroidered vest (jelek), over her frame drawn at `(x, y)`.
pub fn dijana_over(c: &Screen, (x, y): (i32, i32), (dx, dy): (i32, i32)) {
    if !on() {
        return;
    }
    // The top of her head is 13 rows down the sprite, from x 46 to 62.
    let (hx, hy) = (x + 47 + dx, y + 11 + dy);
    c.rect(hx + 2, hy, 12, 2, RED);
    c.rect(hx, hy + 2, 16, 3, RED);
    for k in 0..4 {
        c.put(hx + 2 + k * 4, hy + 3, WHITE);
    }
    // The knot and its two ends at the back of her head.
    c.rect(hx - 3, hy + 4, 3, 3, RED);
    c.rect(hx - 5, hy + 7, 2, 3, RED);
}

/// Time since the desk started, for Čika Bre's greeting (milliseconds).
static MS: AtomicI32 = AtomicI32::new(0);

/// Counts time; true while the greeting moves (draw him again).
pub fn tick(ms: i32) -> bool {
    let before = MS.fetch_add(ms, Ordering::Relaxed);
    on() && GUEST_SHOWN.load(Ordering::Relaxed) && before < GREETING_MS + 200
}

const GREETING_MS: i32 = 3000;

/// Starts Čika Bre's greeting again (the look was just chosen).
pub fn greet() {
    MS.store(0, Ordering::Relaxed);
}

/// Where Čika Bre stands: at the Bar, left of Dijana.
pub fn guest_at(desk_w: i32, desk_h: i32) -> (i32, i32, i32, i32) {
    (desk_w - 228, desk_h - 48, 22, 46)
}

/// Čika Bre (step 593), our own character: a peasant in a brown gunj and
/// a šajkača, a moustache, opanci. He raises his šajkača for the first
/// seconds after the start.
pub fn guest(c: &Screen, desk_w: i32, desk_h: i32) {
    if !on() || !GUEST_SHOWN.load(Ordering::Relaxed) {
        return;
    }
    let (x, y, _, _) = guest_at(desk_w, desk_h);
    let raised = MS.load(Ordering::Relaxed) < GREETING_MS;
    let lift = if raised { 5 } else { 0 };
    // Šajkača: a grey-olive cap with the dip on top.
    let cap = 0x5A5A40;
    c.rect(x + 5, y + 2 - lift, 12, 4, cap);
    c.rect(x + 9, y + 1 - lift, 4, 1, mix(cap, DARK, 1, 2));
    c.rect(x + 4, y + 5 - lift, 14, 2, mix(cap, DARK, 1, 3));
    // Face, eyes and moustache.
    c.rect(x + 6, y + 7, 10, 8, SKIN);
    c.put(x + 8, y + 9, DARK);
    c.put(x + 13, y + 9, DARK);
    c.rect(x + 7, y + 12, 8, 2, DARK);
    // Gunj, belt, trousers, opanci.
    c.rect(x + 3, y + 15, 16, 14, 0x7A5030);
    c.rect(x + 3, y + 23, 16, 2, RED);
    c.rect(x + 5, y + 29, 5, 12, 0x30302A);
    c.rect(x + 12, y + 29, 5, 12, 0x30302A);
    c.rect(x + 4, y + 41, 7, 3, 0x9A7040);
    c.rect(x + 11, y + 41, 7, 3, 0x9A7040);
    // Arms; one holds the cap up while he greets.
    c.rect(x, y + 16, 3, 10, 0x7A5030);
    if raised {
        c.rect(x + 19, y + 4, 3, 12, 0x7A5030);
        c.rect(x + 19, y + 2, 3, 2, SKIN);
    } else {
        c.rect(x + 19, y + 16, 3, 10, 0x7A5030);
    }
}

/// The spit as a progress bar (step 594, theme kit T4): the embers burn
/// along the part that is done, and the piglet sits where it ends,
/// more golden as the part grows. False when the look is off (draw the
/// plain bar then). Used by the Meter's gauges.
pub fn spit_bar(c: &Screen, (bx, by, bw, bh): (i32, i32, i32, i32), part: u64, whole: u64) -> bool {
    if !on() {
        return false;
    }
    let pct = if whole == 0 { 0 } else { (part.min(whole) * 100 / whole) as i32 };
    let fill = (bw - 2) * pct / 100;
    c.rect(bx, by, bw, bh, CREAM);
    c.frame(bx, by, bw, bh, WALNUT);
    let mut k = 0;
    while k + 3 <= fill {
        c.rect(bx + 1 + k, by + bh - 3, 3, 2, if (k / 4) % 2 == 0 { 0xE86A10 } else { 0xF2B705 });
        k += 4;
    }
    c.rect(bx - 2, by + bh / 2 - 2, bw + 4, 2, 0x707070);
    let body = mix(0xE8A070, 0xB8601E, pct, 100);
    let (px, py) = (bx + 1 + fill.max(5).min(bw - 9), by + bh / 2 - 2);
    c.disc(px, py, 4, body);
    c.disc(px + 4, py, 2, body);
    c.put(px + 6, py, mix(body, RED, 1, 2));
    c.put(px + 3, py - 4, mix(body, DARK, 1, 3));
    true
}

/// How long the desk rests before *Коло* starts (step 595, theme kit T9),
/// in milliseconds; 0 = never. `SETENV kolo 5` (minutes), `30s`, `off`.
pub static KOLO_AFTER_MS: AtomicI32 = AtomicI32::new(5 * 60 * 1000);
/// Time without the pointer or the keyboard, and how long Kolo has danced.
static IDLE_MS: AtomicI32 = AtomicI32::new(0);
static KOLO_MS: AtomicI32 = AtomicI32::new(0);

/// Kolo is on the screen now.
pub fn kolo_showing() -> bool {
    let after = KOLO_AFTER_MS.load(Ordering::Relaxed);
    on() && after > 0 && IDLE_MS.load(Ordering::Relaxed) >= after
}

/// The pointer moved or a key was typed: the desk is in use again. True
/// when Kolo was showing (the whole desk is drawn again).
pub fn activity() -> bool {
    let was = kolo_showing();
    IDLE_MS.store(0, Ordering::Relaxed);
    KOLO_MS.store(0, Ordering::Relaxed);
    was
}

/// Counts the rest; true when Kolo needs drawing (each 100 ms).
pub fn kolo_tick(ms: i32) -> bool {
    let idle = IDLE_MS.load(Ordering::Relaxed);
    IDLE_MS.store(idle.saturating_add(ms), Ordering::Relaxed);
    if !kolo_showing() {
        return false;
    }
    let before = KOLO_MS.fetch_add(ms, Ordering::Relaxed);
    before / 100 != (before + ms) / 100
}

/// *Коло*: dancers in a ring under the night sky over Šumadija, holding
/// hands, their feet on the beat; one more joins every half minute, up to
/// twenty, and the ring grows with them. Our own drawing.
pub fn kolo(c: &Screen, w: i32, h: i32) {
    if !kolo_showing() {
        return;
    }
    let t = KOLO_MS.load(Ordering::Relaxed);
    sky(c, 0, h, 0x0A1030, 0x2A3A20);
    for k in 0..40 {
        let (sx, sy) = ((k * 7919) % w, (k * 3571) % (h / 2));
        c.put(sx, sy, if k % 3 == 0 { 0xF2E8C0 } else { 0x8890B0 });
    }
    let dancers = (8 + t / 30_000).min(20);
    let (cx, cy) = (w / 2, h * 6 / 10);
    let r = h / 6 + dancers * h / 120;
    let turn = t / 40;
    let mut hands = [(0, 0); 20];
    for k in 0..dancers {
        let a = turn + k * 360 / dancers;
        let x = cx + r * sin1000(a) / 1000;
        // The ring seen from a little above: an ellipse, the back smaller.
        let depth = sin1000(a + 90);
        let y = cy + r * depth / 3000;
        let size = 18 + (depth + 1000) / 140;
        let step = if (t / 250 + k) % 2 == 0 { 2 } else { 0 };
        let dress = if k % 2 == 0 { RED } else { WHITE };
        // Legs, then the costume, the belt, the head.
        c.rect(x - size / 4, y + size, size / 5, size - step, DARK);
        c.rect(x + size / 10, y + size + step, size / 5, size - step, DARK);
        c.rect(x - size / 3, y, size * 2 / 3, size + 2, dress);
        c.rect(x - size / 3, y + size / 2, size * 2 / 3, 2, WALNUT);
        c.disc(x, y - size / 3, size / 4 + 1, SKIN);
        hands[k as usize] = (x, y + size / 3);
    }
    for k in 0..dancers as usize {
        let (a, b) = (hands[k], hands[(k + 1) % dancers as usize]);
        c.line(a.0, a.1, b.0, b.1, 1, CREAM);
    }
    let note = "Коло · помери миш или куцни тастер";
    c.text(w / 2 - note.chars().count() as i32 * 4, h - 30, note, 1, CREAM);
}
