//! Animations for every look (steps 600 to 608): a small animated corner
//! on the desk, below the Meter (below the Calculator on a large desk),
//! that plays a scene of the look on now. The animation layer (600) keeps
//! the clock, the place and the speed: ten pictures a second with the
//! Full effects, two with Calm, one still picture with Off or *Reduced
//! motion*. `ANIM ON|OFF` and `ANIM <scene>` in Neo DOS (desk tag 48).
//!
//! Scenes, all drawn by us in code: Yugonostalgia (601: the pushed car,
//! the workers' council vote, Galaksija's READY), the Cyrillic look (602:
//! the piglet that turns golden on the spit, the Kolo), Roots (603: the
//! record at 33 and 45, the speaker), Brass Works (604: cogs and steam),
//! Retrofuture (605: scanlines and zine pages), Neo Silver (606: the
//! Platinum Ball), ICE (607: QL palettes and the Microdrive) and one for
//! every other look (608).
//!
//! Inspired by: the Boing Ball (Amiga, 1984), Galaksija (1983), the Sinclair
//! QL's Microdrive (1984), Technics SL-1200 (1972), steampunk (1987), the
//! Atari ST's busy bee (1985), After Dark (Mac, 1989).

use super::{effects, mix, pal, sin1000, Rect, Screen, CONTRAST_LOOK, LOOK, SRBIJA_LOOK};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// The corner is on (`ANIM ON`, the default).
pub static ON: AtomicBool = AtomicBool::new(true);
/// A scene picked by hand (`ANIM YUGO`...), else 0: the look's own.
pub static SCENE: AtomicU64 = AtomicU64::new(0);
/// Step 610: music plays (Talas, Ritam, Kiselina tell the beat; Gramophone
/// counts as 120 a minute): the beat in milliseconds and how long is left.
pub static BEAT: AtomicU32 = AtomicU32::new(0);
pub static LEFT: AtomicU32 = AtomicU32::new(0);

/// Music is on: a clip still plays, or Gramophone turns.
pub fn music() -> bool {
    LEFT.load(Ordering::Relaxed) > 0 || super::roots::PLAYING.load(Ordering::Relaxed)
}

/// The picture number and the milliseconds since the last one.
static FRAME: AtomicU32 = AtomicU32::new(0);
static MS: AtomicU32 = AtomicU32::new(0);

pub const AW: i32 = 128;
pub const AH: i32 = 72;

/// Scenes by number, as `ANIM <word>` picks them.
pub const YUGO: u64 = 1;
pub const SPIT: u64 = 2;
pub const ROOTS: u64 = 3;
pub const BRASS: u64 = 4;
pub const RETRO: u64 = 5;
pub const BALL: u64 = 6;
pub const QL: u64 = 7;
pub const OTHER: u64 = 8;

/// Where the corner is: under the Meter, or under the Calculator when the
/// Calculator stands there on a large desk.
pub fn at() -> Rect {
    let x = super::desk_w() - 210 + 8;
    let y = if super::calc_right() {
        let (_, cy, _, ch) = super::calc_at();
        cy + ch + 16
    } else {
        super::MY0 + super::MH + 16
    };
    (x, y, AW, AH)
}

fn shown() -> bool {
    let (_, y, _, h) = at();
    ON.load(Ordering::Relaxed) && LOOK.load(Ordering::Relaxed) != CONTRAST_LOOK && y + h < super::desk_h() - 44
}

/// Time passes; true when a new picture must be drawn.
pub fn tick(ms: u32) -> bool {
    if !shown() || !effects::motion() {
        return false;
    }
    let left = LEFT.load(Ordering::Relaxed);
    LEFT.store(left.saturating_sub(ms), Ordering::Relaxed);
    // With music two pictures to a beat, so the corner moves in time.
    let beat = match BEAT.load(Ordering::Relaxed) {
        b if left > 0 && b > 0 => b,
        _ => 500,
    };
    let every = match (music(), effects::profile() == effects::FULL) {
        (true, true) => (beat / 2).max(60),
        (true, false) => beat.max(250),
        (false, true) => 100,
        (false, false) => 500,
    };
    let t = MS.fetch_add(ms, Ordering::Relaxed) + ms;
    if t < every {
        return false;
    }
    MS.store(0, Ordering::Relaxed);
    FRAME.fetch_add(1, Ordering::Relaxed);
    true
}

/// The scene the look on now plays.
pub fn scene() -> u64 {
    match SCENE.load(Ordering::Relaxed) {
        0 => match LOOK.load(Ordering::Relaxed) {
            0 => BALL,
            1 | 3 => QL,
            2 => ROOTS,
            SRBIJA_LOOK => SPIT,
            _ => OTHER,
        },
        s => s,
    }
}

pub fn draw(s: &Screen) {
    if !shown() {
        return;
    }
    let (x, y, w, h) = at();
    let f = FRAME.load(Ordering::Relaxed) as i32;
    s.rect(x + 4, y + 5, w, h, mix(pal().wall_bottom, 0, 1, 2));
    s.rect(x, y, w, h, pal().tile);
    s.frame(x, y, w, h, pal().line);
    let r = (x + 1, y + 1, w - 2, h - 2);
    match scene() {
        YUGO => yugo(s, r, f),
        SPIT => spit(s, r, f),
        ROOTS => roots_scene(s, r, f),
        BRASS => brass(s, r, f),
        RETRO => retro(s, r, f),
        BALL => ball(s, r, f),
        QL => ql(s, r, f),
        _ => other(s, r, f),
    }
    if music() {
        beat_marks(s, r, f);
    }
}

/// Step 610: on the beat the frame lights in the look's accent and three
/// little bars jump in the corner, like a level meter.
fn beat_marks(s: &Screen, (x, y, w, h): Rect, f: i32) {
    let on = f % 2 == 0;
    if on {
        s.frame(x - 1, y - 1, w + 2, h + 2, pal().accent);
    }
    for k in 0..3 {
        let v = 3 + ((f * (k + 3) + k * 5) % 9);
        let bh = if on { v + 3 } else { v };
        s.rect(x + w - 16 + k * 5, y + h - 3 - bh, 3, bh, pal().accent);
    }
}

/// 601: a Fića pushed across by two friends, then the council's hands go
/// up, then Galaksija's READY on its black screen.
fn yugo(s: &Screen, (x, y, w, h): Rect, f: i32) {
    let part = (f / 40) % 3;
    let t = f % 40;
    match part {
        0 => {
            s.rect(x, y, w, h, 0xBFD8E8);
            s.rect(x, y + h - 14, w, 14, 0x707070);
            let cx = x + (t * (w + 40) / 40) - 40;
            // The car: a small round body, two windows, two wheels.
            s.rect(cx, y + h - 30, 34, 12, 0xD8D0B0);
            s.rect(cx + 6, y + h - 38, 20, 9, 0xD8D0B0);
            s.rect(cx + 8, y + h - 36, 7, 6, 0x8AB0D0);
            s.rect(cx + 17, y + h - 36, 7, 6, 0x8AB0D0);
            s.disc(cx + 7, y + h - 17, 4, 0x202020);
            s.disc(cx + 27, y + h - 17, 4, 0x202020);
            // Two who push, leaning in, legs in step.
            for k in 0..2 {
                let px = cx - 8 - k * 9;
                s.rect(px, y + h - 34, 5, 12, if k == 0 { 0x3A5A9A } else { 0x9A3A3A });
                s.disc(px + 3, y + h - 37, 3, 0xE0B090);
                let leg = if (t + k) % 2 == 0 { 2 } else { -2 };
                s.line(px + 2, y + h - 22, px + leg, y + h - 15, 1, 0x202020);
            }
        }
        1 => {
            s.rect(x, y, w, h, 0xE8E0D0);
            s.text(x + 4, y + 4, "ZBOR", 1, 0x8A1A1A);
            for k in 0..7 {
                let px = x + 8 + k * 17;
                s.disc(px + 4, y + h - 24, 4, 0xE0B090);
                s.rect(px, y + h - 19, 9, 14, 0x5A5A6A);
                // Hands go up one after another.
                if t > k * 4 {
                    s.line(px + 8, y + h - 18, px + 10, y + h - 34, 2, 0xE0B090);
                }
            }
        }
        _ => {
            s.rect(x, y, w, h, 0x000000);
            s.text(x + 6, y + 8, "READY", 1, 0xFFFFFF);
            if t % 10 < 5 {
                s.rect(x + 6, y + 24, 8, 12, 0xFFFFFF);
            }
            s.text(x + 6, y + h - 18, "GALAKSIJA", 1, 0x9A9A9A);
        }
    }
}

/// 602: the piglet on the spit over the fire, pink at first and golden
/// as it turns; then the Kolo, six dancers in a ring.
fn spit(s: &Screen, (x, y, w, h): Rect, f: i32) {
    if (f / 60) % 2 == 1 {
        s.rect(x, y, w, h, 0xF3EBD8);
        let (cx, cy) = (x + w / 2, y + h / 2);
        for k in 0..6 {
            let a = k * 60 + f * 6;
            let (px, py) = (cx + 40 * sin1000(a) / 1000, cy + 18 * sin1000(a + 90) / 1000);
            s.disc(px, py - 10, 3, 0xE0B090);
            s.rect(px - 3, py - 7, 7, 10, if k % 2 == 0 { 0xB22222 } else { 0xFFFFFF });
            s.frame(px - 3, py - 7, 7, 10, 0x502020);
        }
        return;
    }
    s.rect(x, y, w, h, 0x2A1A14);
    let golden = (f % 60) * 1000 / 60;
    let skin = mix(0xF0A0A8, 0xD89A30, golden, 1000);
    let (cx, cy) = (x + w / 2, y + 30);
    s.line(x + 10, cy, x + w - 10, cy, 2, 0x8A8A8A);
    s.rect(x + 12, cy, 3, 30, 0x5A3A20);
    s.rect(x + w - 15, cy, 3, 30, 0x5A3A20);
    // The piglet turns: its height grows and shrinks as it goes round.
    let turn = 8 + (6 * sin1000(f * 20) / 1000).abs();
    s.rect(cx - 22, cy - turn / 2, 44, turn, skin);
    s.disc(cx + 22, cy, turn / 2 + 1, skin);
    // The fire.
    for k in 0..9 {
        let fx = x + 24 + k * 9;
        let fh = 6 + ((f * 7 + k * 13) % 9);
        s.rect(fx, y + h - 4 - fh, 6, fh, if k % 2 == 0 { 0xF08020 } else { 0xF0C040 });
    }
}

/// 603: the record at 33 and then at 45, the speaker cone that breathes.
fn roots_scene(s: &Screen, (x, y, w, h): Rect, f: i32) {
    s.rect(x, y, w, h, 0x2A2A2A);
    let fast = (f / 50) % 2 == 1;
    let deg = (f * if fast { 27 } else { 20 }) % 360;
    super::roots::record(s, (x + 36, y + h / 2), 30, deg);
    s.text(x + 26, y + h - 12, if fast { "45" } else { "33" }, 1, 0xF2B705);
    let beat = if f % 4 == 0 { 3 } else { 0 };
    s.rect(x + 78, y + 6, 44, h - 12, 0x3A2A1A);
    s.disc(x + 100, y + 22, 10 + beat, 0x101010);
    s.disc(x + 100, y + 22, 4, 0x606060);
    s.disc(x + 100, y + 48, 7 + beat / 2, 0x101010);
}

/// 604: two cogs in mesh and a puff of steam (Brass Works).
fn brass(s: &Screen, (x, y, w, h): Rect, f: i32) {
    s.rect(x, y, w, h, 0x3A2A1A);
    cog(s, (x + 40, y + 36), 22, f * 6, 0xC8962E);
    cog(s, (x + 80, y + 30), 16, -f * 8 + 11, 0xA87A20);
    for k in 0..4 {
        let py = y + 30 - ((f * 2 + k * 8) % 30);
        s.disc(x + 108 + (k % 2) * 4, py, 4 + k, mix(0xE8E8E8, 0x3A2A1A, (f * 2 + k * 8) % 30, 30));
    }
}
fn cog(s: &Screen, (cx, cy): (i32, i32), r: i32, deg: i32, c: u32) {
    for k in 0..10 {
        let a = deg + k * 36;
        let (tx, ty) = (cx + (r + 3) * sin1000(a) / 1000, cy - (r + 3) * sin1000(a + 90) / 1000);
        s.rect(tx - 3, ty - 3, 6, 6, c);
    }
    s.disc(cx, cy, r, c);
    s.disc(cx, cy, r / 3, 0x3A2A1A);
}

/// 605: a zine page turning under scanlines (Retrofuture).
fn retro(s: &Screen, (x, y, w, h): Rect, f: i32) {
    s.rect(x, y, w, h, 0x101830);
    let page = (f / 20) % 4;
    let t = f % 20;
    let pw = 60 - (t * 3).min(60);
    s.rect(x + 34, y + 8, 60, h - 16, 0xF0E8D0);
    s.rect(x + 34, y + 8, pw, h - 16, [0xF0A0C0, 0xA0F0E0, 0xF0E070, 0xB0A0F0][page as usize]);
    for k in 0..5 {
        s.rect(x + 40, y + 14 + k * 9, 40, 2, 0x303030);
    }
    for r in (0..h).step_by(3) {
        s.rect(x, y + r, w, 1, 0x000000);
    }
}

/// 606: the Platinum Ball bounces, with its shadow.
fn ball(s: &Screen, (x, y, w, h): Rect, f: i32) {
    s.rect(x, y, w, h, pal().page);
    for k in (0..w).step_by(12) {
        s.rect(x + k, y + h - 10, 1, 10, pal().line);
    }
    s.rect(x, y + h - 10, w, 1, pal().line);
    let t = f % 40;
    let bx = x + 14 + ((f * 3) % (2 * (w - 28))).min(2 * (w - 28) - (f * 3) % (2 * (w - 28)));
    let by = y + h - 24 - (40 * t * (40 - t) / 400) * (h - 30) / 40;
    s.disc(bx + 3, y + h - 7, 9, mix(pal().page, 0, 1, 3));
    let r = 12;
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r * r {
                let check = ((dx + 24 + f) / 6 + (dy + 24) / 6) % 2 == 0;
                s.put(bx + dx, by + dy, if check { 0xE6E8EA } else { 0x8A9096 });
            }
        }
    }
}

/// 607: the QL's eight colours roll by, and the Microdrive's tape runs.
fn ql(s: &Screen, (x, y, w, h): Rect, f: i32) {
    const QL8: [u32; 8] = [0x000000, 0x0000FF, 0xFF0000, 0xFF00FF, 0x00FF00, 0x00FFFF, 0xFFFF00, 0xFFFFFF];
    for k in 0..8 {
        s.rect(x, y + k * 4, w, 4, QL8[((k + f) % 8) as usize]);
    }
    s.rect(x + 30, y + 38, 68, h - 42, 0x2A2A2A);
    s.rect(x + 34, y + 42, 60, 16, 0x101010);
    for k in 0..6 {
        let px = x + 36 + ((k * 10 + f * 2) % 56);
        s.rect(px, y + 48, 4, 4, 0x8A6A3A);
    }
    s.text(x + 36, y + h - 14, "MDV1_", 1, 0xE0E0E0);
}

/// 608: one scene for each of the other looks.
fn other(s: &Screen, (x, y, w, h): Rect, f: i32) {
    let look = LOOK.load(Ordering::Relaxed);
    match look {
        // Spectrum: the loading border around a small paper.
        14 => {
            let mut yy = 0;
            let mut k = f;
            while yy < h {
                let band = 2 + (k * 5 % 5);
                s.rect(x, y + yy, w, band, if k % 2 == 0 { 0x0000D7 } else { 0xD7D700 });
                yy += band;
                k += 1;
            }
            s.rect(x + 12, y + 10, w - 24, h - 20, 0xD7D7D7);
            s.text(x + 20, y + 26, "LOAD \"\"", 1, 0x000000);
        }
        // The Amiga looks: copper bars and a small Boing.
        8..=11 => {
            for r in 0..h {
                s.rect(x, y + r, w, 1, mix(0x2040C0, 0xF0A030, (r + f) % 16, 15));
            }
        }
        // Gold Cabinet: coins fall into the slot.
        12 => {
            s.rect(x, y, w, h, 0x000000);
            s.rect(x + w / 2 - 10, y + h - 12, 20, 4, 0xC9A227);
            for k in 0..4 {
                let cy = y + ((f * 4 + k * 18) % (h - 12));
                s.disc(x + w / 2 + (k % 2) * 4 - 2, cy, 5, 0xFFD34D);
            }
            s.text(x + 6, y + 4, "INSERT COIN", 1, if f % 10 < 5 { 0xFFD34D } else { 0x000000 });
        }
        // GEM and MiNT: the busy bee flies.
        21 | 22 => {
            s.rect(x, y, w, h, pal().wall_top);
            let bx = x + 20 + ((f * 4) % (w - 40));
            let by = y + h / 2 + 8 * sin1000(f * 30) / 1000;
            s.disc(bx, by, 6, 0xF0D020);
            s.rect(bx - 6, by - 1, 12, 2, 0x000000);
            s.disc(bx - 2, by - 7, 4, 0xFFFFFF);
            s.disc(bx + 3, by - 7, 4, 0xFFFFFF);
        }
        // Turbo Black: the grid scrolls towards you.
        25 => {
            s.rect(x, y, w, h, 0x000000);
            for k in 0..8 {
                let gy = y + h / 3 + ((k * 8 + f) % 48);
                s.rect(x, gy.min(y + h - 1), w, 1, 0xC00000);
            }
            for k in -6..=6 {
                s.line(x + w / 2, y + h / 3, x + w / 2 + k * 20, y + h - 1, 1, 0xC00000);
            }
        }
        // Night Cat: a light show.
        26 => {
            s.rect(x, y, w, h, 0x0A0A0A);
            for k in 0..5 {
                let a = f * 12 + k * 72;
                let (ex, ey) = (x + w / 2 + 60 * sin1000(a) / 1000, y + h - 60 * sin1000(a + 90).abs() / 1000);
                s.line(x + w / 2, y + h - 1, ex, ey, 2, mix(0xFF5A1E, 0xB050FF, k, 4));
            }
        }
        // Lilac Pad: the floor runs to the horizon.
        24 => {
            s.rect(x, y, w, h / 3, 0xE6E0F4);
            for r in h / 3..h {
                let d = r - h / 3 + 1;
                for c in 0..w {
                    let u = (c - w / 2) * 32 / d + f;
                    let v = 256 / d + f;
                    s.put(x + c, y + r, if (u / 8 + v / 4) % 2 == 0 { 0x7A6AA8 } else { 0xC8B8E8 });
                }
            }
        }
        // Press Desk: lines set on the page one after another.
        23 => {
            s.rect(x, y, w, h, 0x8A8A8A);
            s.rect(x + 30, y + 6, 68, h - 12, 0xFFFFFF);
            for k in 0..((f % 24) / 3) {
                s.rect(x + 36, y + 12 + k * 6, if k % 4 == 3 { 30 } else { 56 }, 2, 0x202020);
            }
        }
        // The office looks and the rest: the hourglass turns.
        _ => {
            s.rect(x, y, w, h, pal().page);
            let (cx, cy) = (x + w / 2, y + h / 2);
            let sand = f % 20;
            s.frame(cx - 10, cy - 18, 20, 36, pal().ink);
            for k in 0..18 {
                let half = 9 - k / 2;
                if k >= sand / 2 {
                    s.rect(cx - half, cy - 17 + k, 2 * half, 1, pal().accent);
                }
                if k < sand {
                    s.rect(cx - (k / 2 + 1), cy + 17 - k, 2 * (k / 2 + 1), 1, pal().accent);
                }
            }
            effects_note(s, (x, y, w, h));
        }
    }
}

/// A word under the still picture when nothing moves (Off or reduced
/// motion), so it does not look broken.
fn effects_note(s: &Screen, (x, y, _, h): Rect) {
    if !effects::motion() {
        s.text(x + 4, y + h - 12, "zZ", 1, pal().muted);
    }
}

/// What the corner says for the reader line and Dijana.
pub fn name() -> (&'static str, &'static str) {
    match scene() {
        YUGO => ("Jugonostalgija: guramo Fiću", "Yugonostalgia: pushing the car"),
        SPIT => ("Prase na ražnju, pa kolo", "The piglet on the spit, then the Kolo"),
        ROOTS => ("Ploča na 33 i 45", "The record at 33 and 45"),
        BRASS => ("Zupčanici i para", "Cogs and steam"),
        RETRO => ("Strane zina", "Zine pages"),
        BALL => ("Platinasta kugla", "The Platinum Ball"),
        QL => ("QL boje i Microdrive", "QL colours and the Microdrive"),
        _ => ("Animacija izgleda", "The look's animation"),
    }
}
