//! What the droids look like (steps 1631 and 1639), each with its own
//! shape: a ball with wings, a gem, a tank, a thin striped body, a dome
//! behind a shield, a drill out of the floor, eight legs.

use super::*;

pub(super) fn draw(e: &Eye, p: &mut dyn Paint, d: &Drone, ticks: u64) {
    let [x, y, z] = d.b.at();
    let c = foe_colour(d.kind);
    if d.kind == Foe::Mole && d.deep > 0 {
        earth(e, p, d, ticks);
        if !d.here() {
            return;
        }
    } else {
        e.patch(p, [x, y, 0], d.b.r * 3 / 4, 0x5A5248);
    }
    let mid = [x, y, z + d.kind.middle()];
    let (ch, sh) = (cos(d.heading), sin(d.heading));
    let off = |ahead: i32, side: i32, up: i32| {
        [mid[0] + (ch * ahead - sh * side) / ONE, mid[1] + (sh * ahead + ch * side) / ONE, mid[2] + up]
    };
    // Whether its face is towards you.
    let faces = e.ahead(off(60, 0, 0)) < e.ahead(mid);
    match d.kind {
        Foe::Bumblebee => {
            let bob = sin((ticks as i32 * 90) & (TURN - 1)) * 6 / ONE;
            // Wings beat, a dark band round it, a red eye ahead.
            let wing = if ticks % 4 < 2 { 46 } else { 20 };
            for s in [-1, 1] {
                let w = [off(-20, 30 * s, 40 + bob), off(20, 30 * s, 40 + bob), off(0, 105 * s, 40 + wing + bob)];
                e.poly(p, &w, 0xD8E4F0);
            }
            e.ball(p, off(0, 0, bob), 62, c);
            e.line(p, off(0, -64, bob), off(0, 64, bob), 18, 0x181818);
            if e.ahead(off(60, 0, 0)) < e.ahead(mid) {
                e.ball(p, off(52, 0, 18 + bob), 15, RED);
            }
        }
        Foe::Hornet => {
            e.gem(p, mid, (95, 100), (ticks as i32 * 22) & (TURN - 1), c);
            e.ball(p, off(0, 0, -104), 13, if ticks % 20 < 10 { 0xFFF0A0 } else { RED });
        }
        Foe::Ironclad => {
            let s = Solid { at: [x, y, z + 46], half: [140, 96, 40], heading: d.heading, tip: 0, colour: c };
            let turret = Solid { at: off(-14, 0, 40), half: [66, 58, 32], ..s };
            // The near end last.
            let tracks = |p: &mut dyn Paint| {
                e.solid(p, &s);
                for side in [(1, 1), (1, -1)] {
                    e.decal(p, &s, side, (-16, -16, 16, 0), 0x2A2E28);
                    for k in 0..4 {
                        e.decal(p, &s, side, (-14 + k * 8, -13, -9 + k * 8, -4), 0x50564C);
                    }
                }
            };
            tracks(p);
            let ahead = e.ahead(off(150, 0, 0)) < e.ahead(mid);
            let gun = |p: &mut dyn Paint| e.line(p, off(40, 0, 44), off(210, 0, 44), 22, 0x22281E);
            if !ahead {
                gun(p);
            }
            e.solid(p, &turret);
            e.decal(p, &turret, (0, 1), (-10, 2, 10, 9), RED);
            if ahead {
                gun(p);
            }
        }
        Foe::Wasp => {
            let bob = sin((ticks as i32 * 120 + x) & (TURN - 1)) * 5 / ONE;
            let wing = if ticks % 4 < 2 { 40 } else { 8 };
            for s in [-1, 1] {
                let w = [off(-14, 8 * s, 8 + bob), off(16, 8 * s, 8 + bob), off(-24, 78 * s, 14 + wing + bob)];
                e.poly(p, &w, 0xD8E4F0);
            }
            // The sting behind, the striped body, the head.
            let sting = |p: &mut dyn Paint| e.line(p, off(-50, 0, bob - 6), off(-86, 0, bob - 22), 7, 0x202020);
            let head = |p: &mut dyn Paint| {
                e.ball(p, off(44, 0, bob + 6), 19, 0x282820);
                if faces {
                    e.ball(p, off(56, 9, bob + 11), 7, RED);
                    e.ball(p, off(56, -9, bob + 11), 7, RED);
                }
            };
            if faces {
                sting(p);
            } else {
                head(p);
            }
            // The far end first.
            for k in 0..4 {
                let k = if faces { k } else { 3 - k };
                let r = [15, 22, 25, 19][k as usize];
                e.ball(p, off(-44 + k * 24, 0, bob - 6 + k * 3), r, if k % 2 == 0 { c } else { 0x282820 });
            }
            if faces {
                head(p);
            } else {
                sting(p);
            }
        }
        Foe::Tortoise => {
            let low = Solid { at: [x, y, z + 34], half: [104, 88, 22], heading: d.heading, tip: 0, colour: lit(c, 150) };
            let shield = Solid { at: off(122, 0, 8), half: [7, 112, 84], colour: 0x88C8E0, ..low };
            let front = |p: &mut dyn Paint| {
                e.solid(p, &shield);
                for side in [(0, 1), (0, -1)] {
                    e.decal(p, &shield, side, (-14, -14, 14, 14), 0x5A9CC0);
                    e.decal(p, &shield, side, (-14, 3, 14, 7), 0xD8F4FF);
                    e.decal(p, &shield, side, (-3, -8, 3, -4), 0x203040);
                }
            };
            if !faces {
                front(p);
            }
            for (a, s) in [(64, 1), (64, -1), (-64, 1), (-64, -1)] {
                e.ball(p, off(a, 84 * s, -62), 24, lit(c, 110));
            }
            e.solid(p, &low);
            // The dome, a lighter plate on its top, and behind it the
            // weak place: a glowing vent.
            e.ball(p, off(-6, 0, -8), 88, c);
            e.ball(p, off(-6, 0, 24), 58, lit(c, 300));
            e.ball(p, off(-6, 0, 44), 32, c);
            if !faces {
                let vent = Solid { at: off(-88, 0, -14), half: [10, 38, 20], colour: 0x303030, ..low };
                e.solid(p, &vent);
                let glow = if ticks % 30 < 20 { 0xFFB040 } else { 0xD06020 };
                e.decal(p, &vent, (0, -1), (-12, -8, 12, 8), glow);
            }
            if faces {
                front(p);
            }
        }
        Foe::Mole => {
            // It grows out of the floor: all of it a little smaller first.
            let k = 170 - d.deep;
            let at = |ahead: i32, side: i32, up: i32| off(ahead * k / 170, side * k / 170, (75 + up) * k / 170 - 75);
            let turn = if d.plan > 100 { ticks as i32 * 200 } else { ticks as i32 * 30 } & (TURN - 1);
            for s in [-1, 1] {
                // The digging hands.
                e.line(p, at(10, 60 * s, -20), at(70, 92 * s, 10), 14, lit(c, 170));
                for f in -1..2 {
                    e.line(p, at(70, 92 * s, 10), at(104, (92 + f * 18) * s, 22), 7, 0xD8D0C0);
                }
            }
            e.ball(p, at(0, 0, -10), 72 * k / 170, c);
            if faces {
                e.ball(p, at(58, 24, 8), 11 * k / 170, 0xFFE060);
                e.ball(p, at(58, -24, 8), 11 * k / 170, 0xFFE060);
            }
            // The drill on its head, turning.
            let tip = at(0, 0, 150);
            for q in 0..6 {
                let (a, b) = (turn + q * TURN / 6, turn + (q + 1) * TURN / 6);
                let rim = |h: i32| {
                    let m = at(0, 0, 36);
                    [m[0] + cos(h) * 46 * k / 170 / ONE, m[1] + sin(h) * 46 * k / 170 / ONE, m[2]]
                };
                let (u, v) = (rim(a), rim(b));
                // Only the sides towards you.
                let half = [(u[0] + v[0]) / 2, (u[1] + v[1]) / 2, u[2]];
                if e.ahead(half) < e.ahead(at(0, 0, 36)) {
                    e.poly(p, &[u, v, tip], if q % 2 == 0 { 0xC8CCD4 } else { 0x7C8490 });
                }
            }
        }
        Foe::Spider => {
            let (n, gap) = d.wall();
            let on_wall = gap < 60 && z > 40;
            // Its back looks away from what it walks on.
            let ([nx, ny], w) = (n, i32::from(!on_wall));
            let out = |k: i32| if on_wall { [x + nx * (k - 40), y + ny * (k - 40), mid[2]] } else { [x, y, z + k] };
            let place = |ahead: i32, side: i32, k: i32| {
                let o = out(k);
                if on_wall {
                    // Along the wall, and up and down it.
                    [o[0] + ch * ahead / ONE, o[1] + sh * ahead / ONE, o[2] + side]
                } else {
                    [o[0] + (ch * ahead - sh * side) / ONE, o[1] + (sh * ahead + ch * side) / ONE, o[2]]
                }
            };
            for s in [-1, 1] {
                for k in 0..4 {
                    let step = sin((ticks as i32 * 260 + k * 1500 + s * 700) & (TURN - 1)) * 12 / ONE;
                    let (a, b) = (-33 + k * 22, -78 + k * 52 + step);
                    let knee = place((a + b) / 2, 62 * s, 74);
                    e.line(p, place(a, 22 * s, 44), knee, 10, 0x3A2850);
                    e.line(p, knee, place(b, 108 * s, 4), 7, 0x3A2850);
                }
            }
            e.ball(p, place(-40, 0, 48), 46, c);
            e.ball(p, place(-46, 0, 62), 22, lit(c, 330));
            e.ball(p, place(24, 0, 44), 30, lit(c, 200));
            for s in [-1, 1] {
                e.ball(p, place(42, 13 * s, 54 + 4 * w), 8, if ticks % 40 < 34 { 0xFF4040 } else { 0x501010 });
            }
        }
    }
}

/// The floor over a Mole: a ridge that runs, then cracks.
fn earth(e: &Eye, p: &mut dyn Paint, d: &Drone, ticks: u64) {
    let [x, y, _] = d.b.at();
    const EARTH: u32 = 0x7A6A58;
    if d.reload > 0 || d.deep < UNDER_ALL {
        // The later, the longer.
        let long = if d.reload > 0 { 60 + (45 - d.reload) * 4 } else { 230 };
        for k in 0..7 {
            let a = k * TURN / 7 + 200;
            let bend = a + if k % 2 == 0 { 260 } else { -260 };
            let m = [x + cos(a) * long / 2 / ONE, y + sin(a) * long / 2 / ONE, 2];
            let to = [m[0] + cos(bend) * long / 2 / ONE, m[1] + sin(bend) * long / 2 / ONE, 2];
            e.line(p, [x, y, 2], m, 13, 0x2A241E);
            e.line(p, m, to, 8, 0x2A241E);
        }
    }
    let shake = |k: i32| sin((ticks as i32 * 300 + k * 1300) & (TURN - 1)) * 8 / ONE;
    for k in 0..5 {
        let a = d.heading + 2048;
        let far = if d.reload > 0 { 0 } else { k * 46 };
        let side = [0, 24, -22, 16, -10][k as usize] * if d.reload > 0 { 3 } else { 1 };
        let at = [
            x + (cos(a) * far - sin(a) * side) / ONE,
            y + (sin(a) * far + cos(a) * side) / ONE,
            14 - k * 2 + shake(k),
        ];
        let half = [44 - k * 5, 36 - k * 4, 16 - k * 2];
        e.solid(p, &Solid { at, half, heading: k * 500 + d.heading, tip: 90, colour: EARTH });
    }
}
const UNDER_ALL: i32 = foes::UNDER;

/// A mine on the floor: flat, with a light that blinks.
pub(super) fn mine(e: &Eye, p: &mut dyn Paint, b: &Bolt, ticks: u64) {
    let [x, y, z] = b.at;
    e.patch(p, [x, y, 0], 40, 0x5A5248);
    let s = Solid { at: [x, y, z + 6], half: [30, 30, 10], heading: 300, tip: 0, colour: 0x4A3A60 };
    e.solid(p, &s);
    e.solid(p, &Solid { heading: 300 + 512, ..s });
    e.ball(p, [x, y, z + 20], 13, if ticks % 24 < 12 { 0xFF3030 } else { 0x601818 });
}
