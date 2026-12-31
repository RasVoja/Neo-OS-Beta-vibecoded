//! What Arena 22 looks like (step 1631): the square at sunset seen from
//! the cockpit, drawn with `neo-3dgui.library`, and the cockpit itself.

use crate::*;
use neo_3dgui::{lit, mix, Depth3, Eye, Solid, TURN};

const INK: u32 = 0x10141A;
const WHITE: u32 = 0xF4F1EA;
const TEAL: u32 = 0x3CC8E8;
const AMBER: u32 = 0xF0902A;
const RED: u32 = 0xD03030;
const GREEN: u32 = 0x78DC64;
const STONE: u32 = 0x968E80;
const DASH: u32 = 0x2A3044;
const PLATE: u32 = 0x141A2A;
const EDGE: u32 = 0x5AC8D8;

/// The rows of the view in a round; the cockpit is under it.
const VIEW_H: i32 = 300;
/// The crosshair's row.
const AIM: i32 = 128;

/// The sky from the top down to the horizon.
const SKY: [(i32, u32); 5] = [(0, 0x10163A), (90, 0x4A2050), (160, 0x962848), (215, 0xC85A3C), (256, 0xE8903C)];

pub(crate) fn prop_colour(k: PropKind) -> u32 {
    match k {
        PropKind::Barrier => 0xD8D2C4,
        PropKind::Lamp => 0x5A6470,
        PropKind::Kiosk => 0xB4ACA0,
        PropKind::Container => 0xA84430,
        PropKind::Glass => 0x9FD0E0,
        PropKind::Boat => 0xE8E0D0,
    }
}

pub(crate) fn foe_colour(k: Foe) -> u32 {
    match k {
        Foe::Bumblebee => 0xE8C828,
        Foe::Hornet => 0xE88A1C,
        Foe::Ironclad => 0x5E7452,
    }
}

/// One thing to draw, in depth order.
#[derive(Clone, Copy)]
enum Thing {
    Prop(usize),
    Drone(usize),
    Bolt(usize),
    Debris(usize),
}

/// Draws the whole frame. Returns how many objects it sorted and drew
/// (the speed test logs it).
pub fn draw(g: &Game, p: &mut dyn Paint) -> usize {
    let cockpit = matches!(g.phase, Phase::Round(_) | Phase::Lost(_) | Phase::Attract);
    let (at, look, h) = if cockpit {
        let [x, y, z] = g.me.at();
        // The cockpit sways with its steps and shakes when hit.
        let sway = if g.me.on_floor() { sin(g.walked & (TURN - 1)) * 5 / ONE } else { 0 };
        let shake = if g.hurt > 28 { (g.hurt % 3 - 1) * 14 } else { 0 };
        ([x, y, z + EYE_Z + sway], g.heading + shake, VIEW_H)
    } else {
        // A slow look round the square.
        ([COLS * T / 2, ROWS * T / 2 + 2 * T, 420], 3072 + (g.ticks as i32 * 2 & (TURN - 1)), H)
    };
    let eye = Eye {
        at,
        heading: look & (TURN - 1),
        view: (0, 0, W, h),
        horizon: AIM + if cockpit { g.pitch } else { 0 },
        focal: FOCAL,
        // Low over the river.
        sun: [ONE / 2, -ONE * 3 / 5, ONE * 5 / 8],
        haze: 0x8A5A50,
        far: 30 * T,
    };
    behind(&eye, p, g);
    ground(&eye, p, g);
    let n = things(&eye, p, g);
    if cockpit {
        flashes(p, g);
        dash(p, g);
    }
    hud(g, p);
    n
}

/// Where a heading is across the screen, and how much larger things are
/// there than in the middle (in 1 / 256), if it is ahead.
fn across(e: &Eye, h: i32) -> Option<(i32, i32)> {
    let d = turn_to(e.heading, h);
    let c = cos(d);
    if c < ONE / 4 {
        return None;
    }
    Some((W / 2 + e.focal * sin(d) / c, ONE * 256 / c))
}

/// The sky, the sun and the town round the square: far enough to have a
/// heading and no place.
fn behind(e: &Eye, p: &mut dyn Paint, g: &Game) {
    let hz = e.horizon;
    let mut y = 0;
    while y < hz.min(e.view.3) {
        // 256 at the horizon, over 220 rows.
        let k = (256 - (hz - y) * 256 / 220).max(0);
        let i = SKY.iter().rposition(|s| s.0 <= k).unwrap_or(0).min(SKY.len() - 2);
        let (a, b) = (SKY[i], SKY[i + 1]);
        p.rect(0, y, W, 4.min(hz - y), mix(a.1, b.1, (k - a.0) * 256 / (b.0 - a.0)));
        y += 4;
    }
    // A few early stars.
    for k in 0..24i32 {
        let up = 130 + (k * 37) % 70;
        if let Some((x, _)) = across(e, k * 171 + (k * k * 13) % 90) {
            if hz - up > 0 && (0..W - 2).contains(&x) {
                p.rect(x, hz - up, 2, 2, 0xB8B0D0);
            }
        }
    }
    if let Some((x, _)) = across(e, 3340) {
        for (r, c) in [(62, 0xE07A40), (54, 0xF0A048), (46, 0xFFD060)] {
            if x + r > 0 && x - r < W {
                p.disc(x, hz - 26, r, c);
            }
        }
    }
    // (heading, half as wide, how high, colour, what it is)
    for &(h, w, up, c, kind) in &TOWN {
        let (Some((a, _)), Some((b, _)), Some((x, k))) = (across(e, h - w), across(e, h + w), across(e, h)) else {
            continue;
        };
        if b < 0 || a >= W {
            continue;
        }
        let top = hz - up * k / 256;
        bar(p, a, top, b, hz, c);
        match kind {
            Town::Block => {}
            Town::Glass => {
                // The low sun on its west side, lit floors.
                bar(p, a, top, a + (b - a) / 4, hz, mix(c, 0xF0A060, 90));
                let mut y = top + 6;
                while y < hz - 3 {
                    bar(p, a + (b - a) / 3, y, b - 2, y + 1, mix(c, 0xF8D890, 110));
                    y += 7;
                }
            }
            Town::Church => {
                bar(p, x - 1, top - 12, x + 1, top, c);
                bar(p, x - 4, top - 9, x + 4, top - 7, c);
                if x > -20 && x < W + 20 {
                    p.disc(x, top + 2, (b - a) / 2 + 2, c);
                }
            }
            Town::Wall => {
                let mut x = a;
                while x < b {
                    bar(p, x, top - 4, x + 5, top, c);
                    x += 10;
                }
            }
        }
    }
    let _ = g;
}

/// A rectangle from corner to corner, cut at the window's sides.
fn bar(p: &mut dyn Paint, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
    let (x0, x1, y0, y1) = (x0.max(0), x1.min(W), y0.max(0), y1.min(H));
    if x0 < x1 && y0 < y1 {
        p.rect(x0, y0, x1 - x0, y1 - y0, c);
    }
}

#[derive(Clone, Copy)]
enum Town {
    Block,
    Glass,
    Church,
    Wall,
}
const NIGHT: u32 = 0x3C2440;
const NIGHT2: u32 = 0x4C2C48;
const PANE: u32 = 0x5C7C8C;
const TOWN: [(i32, i32, i32, u32, Town); 27] = [
    // Over the river: the blocks of the new town.
    (2560, 70, 22, NIGHT2, Town::Block),
    (2700, 50, 34, NIGHT, Town::Block),
    (2790, 34, 46, NIGHT2, Town::Block),
    (2880, 60, 26, NIGHT, Town::Block),
    (3000, 40, 38, NIGHT2, Town::Block),
    (3070, 24, 58, NIGHT, Town::Block),
    (3118, 18, 50, NIGHT, Town::Block),
    (3200, 60, 24, NIGHT2, Town::Block),
    (3480, 70, 28, NIGHT, Town::Block),
    (3600, 40, 40, NIGHT2, Town::Block),
    (3720, 80, 20, NIGHT, Town::Block),
    // Down the river: the fortress.
    (3990, 120, 30, NIGHT2, Town::Wall),
    (3960, 26, 48, NIGHT, Town::Wall),
    (100, 60, 24, NIGHT2, Town::Wall),
    // The old town and its churches.
    (300, 60, 30, NIGHT, Town::Block),
    (400, 20, 66, NIGHT2, Town::Church),
    (500, 60, 26, NIGHT, Town::Block),
    (640, 80, 34, NIGHT2, Town::Block),
    (1500, 60, 28, NIGHT, Town::Block),
    (1650, 26, 60, NIGHT2, Town::Church),
    (1780, 80, 30, NIGHT, Town::Block),
    // The waterfront's own glass towers, near.
    (860, 46, 92, PANE, Town::Glass),
    (980, 38, 126, PANE, Town::Glass),
    (1110, 50, 84, PANE, Town::Glass),
    (1260, 34, 150, PANE, Town::Glass),
    (2050, 40, 96, PANE, Town::Glass),
    (2220, 48, 74, PANE, Town::Glass),
];

/// The floor, the river, the pads and the walls.
fn ground(e: &Eye, p: &mut dyn Paint, g: &Game) {
    let (_, _, w, h) = e.view;
    let hz = e.horizon.max(0);
    if hz < h {
        p.rect(0, hz, w, h - hz, 0x4A4048);
        // The land under the haze by the horizon.
        for k in 0..6 {
            if hz + k * 2 < h {
                p.rect(0, hz + k * 2, w, 2.min(h - hz - k * 2), mix(0x8A5A50, 0x4A4048, k * 42));
            }
        }
    }
    let quad = |x0: i32, y0: i32, x1: i32, y1: i32, z: i32| [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
    let (wide, deep) = (COLS * T, ROWS * T);
    // The Sava, with the sun's way on it.
    e.poly(p, &quad(-30 * T, -14 * T, wide + 30 * T, 0, -40), 0x34506C);
    for k in 0..12 {
        let y = -T - k * T;
        let drift = sin((g.ticks as i32 * 12 + k * 900) & (TURN - 1)) * 60 / ONE;
        let x = e.at[0] + (e.at[1] - y) / 3 + drift;
        e.poly(p, &quad(x - 200, y, x + 200, y + 50, -40), 0xC88858);
    }
    // The square: big slabs.
    e.poly(p, &quad(0, 0, wide, deep, 0), STONE);
    for y in 0..ROWS / 4 {
        for x in 0..COLS / 4 {
            if (x + y) % 2 == 0 {
                e.poly(p, &quad(x * 4 * T, y * 4 * T, (x + 1) * 4 * T, (y + 1) * 4 * T, 0), 0x887F72);
            }
        }
    }
    for k in 1..COLS / 2 {
        e.line(p, [k * 2 * T, 0, 0], [k * 2 * T, deep, 0], 3, 0x6E665C);
    }
    for k in 1..ROWS / 2 {
        e.line(p, [0, k * 2 * T, 0], [wide, k * 2 * T, 0], 3, 0x6E665C);
    }
    for (k, &(kind, x, y)) in PADS.iter().enumerate() {
        let c = match kind {
            PadKind::Jump => 0x3A78E0,
            PadKind::Shield => 0x34B858,
            PadKind::Spikes => 0xC03434,
        };
        let ready = g.pads[k] == 0;
        let c = if ready { c } else { lit(c, 110) };
        e.poly(p, &quad(x - PAD, y - PAD, x + PAD, y + PAD, 0), lit(c, 150));
        let r = PAD * 3 / 4 - if ready { (g.ticks / 8 % 4) as i32 * 6 } else { 20 };
        e.poly(p, &quad(x - r, y - r, x + r, y + r, 0), c);
        if kind == PadKind::Shield && ready {
            e.poly(p, &quad(x - 60, y - 16, x + 60, y + 16, 0), WHITE);
            e.poly(p, &quad(x - 16, y - 60, x + 16, y + 60, 0), WHITE);
        }
    }
    // The boats lie behind the river's wall.
    for b in g.props.iter().filter(|b| b.kind == PropKind::Boat) {
        draw_prop(e, p, b, g);
    }
    // The walls, far ones first by being inside only.
    const PART: i32 = 4 * T;
    let wall = |p: &mut dyn Paint, a: [i32; 2], b: [i32; 2], high: i32, light: i32| {
        let mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 0];
        let c = e.hazed(lit(0x9A9490, light), e.ahead(mid));
        let up = |q: [i32; 2], z: i32| [q[0], q[1], z];
        e.poly(p, &[up(a, 0), up(b, 0), up(b, high), up(a, high)], c);
        let strip = e.hazed(lit(0xC8C2B8, light), e.ahead(mid));
        e.poly(p, &[up(a, high - 24), up(b, high - 24), up(b, high), up(a, high)], strip);
        e.line(p, up(a, 0), up(a, high), 6, lit(c, 190));
    };
    for k in 0..COLS * T / PART {
        let (a, b) = (k * PART, (k + 1) * PART);
        wall(p, [a, 0], [b, 0], LOW_WALL, 170);
        wall(p, [b, deep], [a, deep], 230, 256);
    }
    for k in 0..ROWS * T / PART {
        let (a, b) = (k * PART, (k + 1) * PART);
        wall(p, [0, b], [0, a], 230, 235);
        wall(p, [wide, a], [wide, b], 230, 150);
    }
}

fn things(e: &Eye, p: &mut dyn Paint, g: &Game) -> usize {
    let mut list: Depth3<Thing, { 24 + DRONES + BOLTS + DEBRIS }> = Depth3::new(Thing::Prop(0));
    let mut all = 0;
    let mut add = |at: [i32; 3], t: Thing| {
        all += 1;
        let z = e.ahead(at);
        if z > -200 {
            list.add(z, t);
        }
    };
    for (k, q) in g.props.iter().enumerate().filter(|(_, q)| q.kind != PropKind::Boat) {
        add(q.b.at(), Thing::Prop(k));
    }
    for (k, d) in g.drones.iter().enumerate().filter(|(_, d)| d.alive) {
        add(d.b.at(), Thing::Drone(k));
    }
    for (k, b) in g.bolts.iter().enumerate().filter(|(_, b)| b.life > 0) {
        add(b.at, Thing::Bolt(k));
    }
    for (k, d) in g.debris.iter().enumerate().filter(|(_, d)| d.life > 0) {
        add(d.b.at(), Thing::Debris(k));
    }
    // Far ones first (`neo-3dgui`).
    list.sort();
    for t in list.items() {
        match t {
            Thing::Prop(k) => draw_prop(e, p, &g.props[k], g),
            Thing::Drone(k) => draw_drone(e, p, &g.drones[k], g.ticks),
            Thing::Bolt(k) => {
                let b = &g.bolts[k];
                match b.kind {
                    Shot::Rocket => {
                        let s = Solid { at: b.at, half: [34, 10, 10], heading: b.heading, tip: 0, colour: 0xE04030 };
                        e.solid(p, &s);
                        let tail = [b.at[0] - b.v[0] * 3, b.at[1] - b.v[1] * 3, b.at[2]];
                        let fire = if g.ticks % 4 < 2 { 0xFFE080 } else { 0xFF9030 };
                        e.ball(p, tail, 16, fire);
                    }
                    kind => {
                        let tail = [b.at[0] - b.v[0], b.at[1] - b.v[1], b.at[2] - b.v[2]];
                        let c = if kind == Shot::Mine { 0x18E0F0 } else { 0xFF9020 };
                        e.line(p, tail, b.at, 9, c);
                        e.line(p, tail, b.at, 3, WHITE);
                    }
                }
            }
            Thing::Debris(k) => {
                let d = &g.debris[k];
                let at = d.b.at();
                if d.smoke {
                    e.ball(p, at, 14 + (24 - d.life) * 2, d.colour);
                } else {
                    let half = [16, 12, 9];
                    e.solid(
                        p,
                        &Solid {
                            at: [at[0], at[1], at[2] + 9],
                            half,
                            heading: d.spin,
                            tip: d.spin * 2,
                            colour: d.colour,
                        },
                    );
                }
            }
        }
    }
    all
}

fn draw_prop(e: &Eye, p: &mut dyn Paint, q: &Prop, g: &Game) {
    let [x, y, z] = q.b.at();
    let c = prop_colour(q.kind);
    let look = q.look();
    let h = q.heading;
    let solid = |half: [i32; 3], up: i32, colour: u32| Solid { at: [x, y, z + up], half, heading: h, tip: 0, colour };
    if look == Look::Broken && !(q.kind == PropKind::Lamp && q.tip > 0) {
        // What is left of it.
        for (dx, dy, a, half) in
            [(-40, 10, 300, [46, 26, 9]), (36, -22, 1100, [34, 24, 13]), (8, 34, 2000, [28, 18, 7])]
        {
            let at = [x + dx, y + dy, half[2]];
            e.solid(p, &Solid { at, half, heading: a + h, tip: 60, colour: lit(c, 150) });
        }
        return;
    }
    let hurt = look == Look::Damaged;
    let cracks = |p: &mut dyn Paint, s: &Solid| {
        if hurt {
            for side in [(0, 1), (0, -1), (1, 1), (1, -1)] {
                e.decal(p, s, side, (-9, -4, -2, 9), lit(s.colour, 90));
                e.decal(p, s, side, (3, -12, 8, 1), lit(s.colour, 70));
            }
        }
    };
    match q.kind {
        PropKind::Barrier => {
            let s = Solid { tip: if hurt { 60 } else { 0 }, ..solid([26, 110, 44], 44, c) };
            e.solid(p, &s);
            for side in [(0, 1), (0, -1)] {
                for k in 0..4 {
                    e.decal(p, &s, side, (-16 + k * 8, 2, -12 + k * 8, 12), RED);
                }
            }
            cracks(p, &s);
        }
        PropKind::Lamp => {
            // Its foot stays, the post turns over it.
            let [_, _, up] = neo_3dgui::axes(h, q.tip);
            let on = |far: i32| [x + up[0] * far / ONE, y + up[1] * far / ONE, z + up[2] * far / ONE + 10];
            e.solid(p, &solid([22, 22, 14], 14, lit(c, 200)));
            e.solid(p, &Solid { at: on(190), half: [9, 9, 190], heading: h, tip: q.tip, colour: c });
            let light = q.hp > 0 && (!hurt || g.ticks / 7 % 2 == 0);
            e.ball(p, on(395), 30, if light { 0xFFE088 } else { 0x6A6450 });
        }
        PropKind::Kiosk => {
            let s = solid([110, 110, 100], 100, c);
            e.solid(p, &s);
            for side in [(0, 1), (0, -1), (1, 1), (1, -1)] {
                e.decal(p, &s, side, (-11, -2, 11, 9), if hurt { 0x584838 } else { 0xF8D070 });
                e.decal(p, &s, side, (-1, -2, 1, 9), lit(c, 170));
            }
            cracks(p, &s);
            e.solid(p, &solid([128, 128, 16], 216, 0xB42828));
        }
        PropKind::Container => {
            let s = solid([180, 84, 95], 95, c);
            e.solid(p, &s);
            for side in [(1, 1), (1, -1)] {
                for k in 0..7 {
                    e.decal(p, &s, side, (-14 + k * 4, -14, -13 + k * 4, 14), lit(c, 130));
                }
            }
            for side in [(0, 1), (0, -1)] {
                e.decal(p, &s, side, (-1, -15, 1, 15), lit(c, 110));
            }
            cracks(p, &s);
        }
        PropKind::Glass => {
            let s = solid([125, 6, 100], 120, c);
            e.solid(p, &s);
            for side in [(1, 1), (1, -1)] {
                e.decal(p, &s, side, (-15, -14, 15, 14), 0x7CA8BC);
                e.decal(p, &s, side, (-8, -14, -3, 14), 0xA8D0DC);
                e.decal(p, &s, side, (5, -14, 7, 14), 0xA8D0DC);
            }
        }
        PropKind::Boat => {
            let bob = sin((g.ticks as i32 * 25 + x) & (TURN - 1)) * 8 / ONE - 30;
            let s = solid([230, 80, 44], 44 + bob, c);
            e.solid(p, &s);
            for side in [(1, 1), (1, -1)] {
                e.decal(p, &s, side, (-16, -16, 16, -6), 0x2A6A8A);
            }
            cracks(p, &s);
            e.solid(p, &solid([90, 56, 36], 124 + bob, 0x2E8C98));
        }
    }
}

fn draw_drone(e: &Eye, p: &mut dyn Paint, d: &Drone, ticks: u64) {
    let [x, y, z] = d.b.at();
    e.patch(p, [x, y, 0], d.b.r * 3 / 4, 0x5A5248);
    let c = foe_colour(d.kind);
    let mid = [x, y, z + d.kind.middle()];
    let (ch, sh) = (cos(d.heading), sin(d.heading));
    let off = |ahead: i32, side: i32, up: i32| {
        [mid[0] + (ch * ahead - sh * side) / ONE, mid[1] + (sh * ahead + ch * side) / ONE, mid[2] + up]
    };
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
    }
    let _ = INK;
}

/// Over the view: the wave, a hit, the crosshair, the line of the round.
fn flashes(p: &mut dyn Paint, g: &Game) {
    if g.blast > 0 {
        let r = (16 - g.blast) * 22;
        for k in 0..24 {
            let a = k * TURN / 24;
            let (x, y) = (W / 2 + cos(a) * r / ONE, AIM + 60 + sin(a) * r / 2 / ONE);
            bar(p, x - 5, y - 3, x + 5, y.min(VIEW_H - 4) + 3, TEAL);
        }
    }
    if g.hurt > 26 {
        let c = 0xC02020;
        for (x, y, w, h) in [(0, 0, W, 8), (0, VIEW_H - 8, W, 8), (0, 0, 8, VIEW_H), (W - 8, 0, 8, VIEW_H)] {
            p.rect(x, y, w, h, c);
        }
    }
    let c = if g.hot {
        RED
    } else if g.target().is_some() {
        0x60FF60
    } else {
        0xF8F040
    };
    let x = W / 2;
    for (dx, dy, w, h) in [(-15, -1, 9, 2), (6, -1, 9, 2), (-1, -15, 2, 9), (-1, 6, 2, 9)] {
        p.rect(x + dx, AIM + dy, w, h, c);
    }
    if let (Some(n), None) = (g.note, g.hint) {
        let s = g.t(n);
        let x = (W - s.chars().count() as i32 * 8) / 2;
        p.text(x + 1, 233, s, 1, INK);
        p.text(x, 232, s, 1, WHITE);
    }
}

fn plate(p: &mut dyn Paint, x: i32, y: i32, w: i32, h: i32, edge: u32) {
    p.rect(x, y, w, h, edge);
    p.rect(x + 1, y + 1, w - 2, h - 2, PLATE);
}

/// The cockpit: who is left, the radar, the heat, the shield, the speed.
fn dash(p: &mut dyn Paint, g: &Game) {
    let y = VIEW_H;
    p.rect(0, y, W, H - y, DASH);
    p.rect(0, y, W, 2, 0x707CA8);
    // Who is left.
    plate(p, 10, y + 8, 190, 84, 0x566C68);
    p.text(20, y + 12, g.t(("NEPRIJATELJI", "ENEMIES")), 1, 0xF0C848);
    for (k, f) in Foe::ALL.into_iter().enumerate() {
        let y = y + 31 + k as i32 * 19;
        let n = g.drones.iter().filter(|d| d.alive && d.kind == f).count() as u64;
        let c = if n > 0 { foe_colour(f) } else { 0x404848 };
        p.disc(27, y + 8, 5, c);
        let mut b = [0u8; 64];
        let mut w = Buf { b: &mut b, n: 0 };
        w.put(g.t(f.name()));
        p.text(42, y, w.str(), 1, if n > 0 { 0xA8E4B0 } else { 0x566860 });
        w.n = 0;
        w.put("x");
        w.num(n);
        p.text(160, y, w.str(), 1, if n > 0 { 0xA8E4B0 } else { 0x566860 });
    }
    radar(p, g, W / 2, y + 51, 44);
    // The bars.
    let part = |v: i32, of: i32| (v.max(0) * 100 / of.max(1)).min(100);
    let fast = isqrt(dist2(g.me.v[0], g.me.v[1]) as u32) as i32;
    let blink = g.hot && g.ticks / 6 % 2 == 0;
    let shield = part(g.hp, g.max_hp);
    for (k, (name, v, c)) in [
        (
            ("TEMP", "TEMP"),
            part(g.heat, 200),
            if blink {
                WHITE
            } else if g.heat > 130 {
                RED
            } else {
                AMBER
            },
        ),
        (("ŠTIT", "SHIELD"), shield, if shield > 34 { TEAL } else { RED }),
        (("BRZINA", "SPEED"), part(fast, g.speed), GREEN),
    ]
    .into_iter()
    .enumerate()
    {
        let y = y + 8 + k as i32 * 29;
        plate(p, W - 200, y, 190, 25, 0x5A6488);
        p.text(W - 192, y + 5, g.t(name), 1, 0xD8DCE8);
        p.rect(W - 122, y + 8, 100, 9, 0x20283C);
        p.rect(W - 122, y + 8, v, 9, c);
    }
    // The plates over the view.
    let n = match g.phase {
        Phase::Round(n) | Phase::Lost(n) => n,
        _ => return,
    };
    let mut b = [0u8; 64];
    let mut w = Buf { b: &mut b, n: 0 };
    w.put(g.t(("RUNDA ", "ROUND ")));
    w.num(n as u64);
    w.put("/3");
    if g.second {
        w.put(if g.cool2 == 0 { g.t(("  TALAS X", "  WAVE X")) } else { "  ..." });
    }
    plate(p, 8, 5, 24 + w.str().chars().count() as i32 * 8, 20, EDGE);
    p.text(20, 7, w.str(), 1, 0x90E8F0);
    w.n = 0;
    w.num(g.score as u64);
    let long = w.str().len() as i32 * 8;
    plate(p, W - 112, 5, 104, 20, EDGE);
    p.text(W - 20 - long, 7, w.str(), 1, 0x90E8F0);
}

/// Round, ahead is up; 12 tiles to its edge.
fn radar(p: &mut dyn Paint, g: &Game, cx: i32, cy: i32, r: i32) {
    p.rect(cx - 62, cy - 48, 124, 96, 0x16191E);
    p.disc(cx, cy, r, 0x3C9C50);
    p.disc(cx, cy, r - 1, 0x102818);
    p.rect(cx - r + 1, cy, 2 * r - 2, 1, 0x285C34);
    p.rect(cx, cy - r + 1, 1, 2 * r - 2, 0x285C34);
    let (s, c) = (sin(g.heading), cos(g.heading));
    let mut dot = |x: i32, y: i32, size: i32, col: u32| {
        let (dx, dy) = (x - g.me.x(), y - g.me.y());
        let (mut side, mut ahead) = ((dy * c - dx * s) / ONE, (dx * c + dy * s) / ONE);
        let far = isqrt(dist2(side, ahead) as u32) as i32;
        let edge = 12 * T;
        if far > edge {
            // At the edge: it is farther than that.
            side = side * edge / far;
            ahead = ahead * edge / far;
        }
        let k = r - 5;
        p.disc(cx + side * k / edge, cy - ahead * k / edge, size, col);
    };
    for &(kind, x, y) in &PADS {
        if kind == PadKind::Shield {
            dot(x, y, 1, 0x34B858);
        }
    }
    for b in g.bolts.iter().filter(|b| b.life > 0 && b.kind == Shot::Rocket) {
        dot(b.at[0], b.at[1], 1, 0xFF5040);
    }
    for d in g.drones.iter().filter(|d| d.alive) {
        dot(d.b.x(), d.b.y(), 3, foe_colour(d.kind));
    }
    for k in 0..6 {
        p.rect(cx - k / 2 - 1, cy - 4 + k, k / 2 * 2 + 2, 1, 0x80FFA0);
    }
}

fn centre(p: &mut dyn Paint, y: i32, s: &str, scale: i32, c: u32) {
    let w = s.chars().count() as i32 * 8 * scale;
    p.text((W - w) / 2, y, s, scale, c);
}

/// A dark panel for the menus and cards.
fn panel(p: &mut dyn Paint, x: i32, y: i32, w: i32, h: i32) {
    p.rect(x, y, w, h, 0x10182A);
    p.rect(x, y, w, 2, AMBER);
    p.rect(x, y + h - 2, w, 2, AMBER);
}

/// Text broken at spaces into lines of `max` characters, each drawn.
fn wrapped(p: &mut dyn Paint, x: i32, mut y: i32, text: &str, max: usize, c: u32) -> i32 {
    let mut rest = text.trim();
    while !rest.is_empty() {
        let cut = if rest.chars().count() <= max {
            rest.len()
        } else {
            let mut last = None;
            for (count, (i, ch)) in rest.char_indices().enumerate() {
                if count > max {
                    break;
                }
                if ch == ' ' {
                    last = Some(i);
                }
            }
            last.unwrap_or(rest.len())
        };
        p.text(x, y, &rest[..cut], 1, c);
        y += 18;
        rest = rest[cut..].trim_start();
    }
    y
}

/// The title, the menus, the cards and the line of the round.
#[allow(clippy::needless_range_loop)]
fn hud(g: &Game, p: &mut dyn Paint) {
    let t = |pair: Pair| g.t(pair);
    match g.phase {
        Phase::Title | Phase::Upgrade(_) => {
            panel(p, 40, 120, W - 80, 220);
            let head = if g.phase == Phase::Title {
                t(("ARENA 22: PRVI DAN", "ARENA 22: DAY ONE"))
            } else {
                t(("Izaberi nadogradnju", "Pick an upgrade"))
            };
            centre(p, 132, head, 2, WHITE);
            for i in 0..3 {
                let (bx, by) = (W / 2 - 220 + i as i32 * 150, 200);
                let lit = g.pick == i;
                p.rect(bx, by, 140, 90, if lit { 0x24406A } else { 0x18223A });
                p.rect(bx, by, 140, 2, if lit { AMBER } else { 0x3A4A60 });
                let name = if g.phase == Phase::Title { Robot::ALL[i].name() } else { UPGRADES[i].0 };
                let num = [b'1' + i as u8, b'.'];
                let n = core::str::from_utf8(&num).unwrap_or("");
                p.text(bx + 8, by + 10, n, 1, AMBER);
                wrapped(p, bx + 8, by + 34, t(name), 15, WHITE);
            }
            if g.phase == Phase::Title {
                let level = if g.hard {
                    t(("Nivo: težak (L)", "Level: hard (L)"))
                } else {
                    t(("Nivo: običan (L)", "Level: normal (L)"))
                };
                centre(p, 168, t(("Beograd na vodi, 2126", "Belgrade Waterfront, 2126")), 1, 0xB8C4D8);
                p.text(60, 300, level, 1, 0xB8C4D8);
                p.text(
                    60,
                    318,
                    t((
                        "Enter počinje, Esc izlazi, J jezik, K upravljanje, F fizika",
                        "Enter starts, Esc leaves, J language, K controls, F physics",
                    )),
                    1,
                    0xB8C4D8,
                );
            } else {
                // Dijana's tip for the choice in front (link L7).
                p.text(60, 300, t(("Dijana:", "Dijana:")), 1, AMBER);
                wrapped(p, 130, 300, t(g.upgrade_tip()), 56, WHITE);
            }
        }
        Phase::Story => {
            panel(p, 40, 110, W - 80, 200);
            centre(p, 124, t(("Kraj Prvog dana", "End of Day One")), 2, WHITE);
            wrapped(
                p,
                60,
                170,
                t((
                    "Beograd na vodi, 2126. Sava se smiruje, droidi ćute, a ljudi na šetalištu kliču. Robot se hladi pored ponton mosta. Sutra je novi dan u Areni 22.",
                    "Belgrade Waterfront, 2126. The Sava calms down, the droids go quiet and the people on the promenade cheer. Your robot cools down by the pontoon bridge. Tomorrow is another day in Arena 22.",
                )),
                64,
                WHITE,
            );
            p.text(60, 286, t(("Enter: odličja dana", "Enter: the day's awards")), 1, AMBER);
        }
        Phase::End => {
            panel(p, 20, 40, W - 40, 340);
            centre(p, 50, t(("Odličja Prvog dana", "Awards of Day One")), 2, WHITE);
            let mut y = 92;
            let mut any = false;
            for a in g.earned() {
                any = true;
                let mut pen = PenOf(p);
                neo_trophy::draw_icon(&mut pen, a.icon, a.tier, (40, y - 4), 32, true);
                p.text(84, y - 2, t(a.name), 1, WHITE);
                p.text(84, y + 14, t(a.line), 1, 0xB8C4D8);
                y += 40;
            }
            if !any {
                centre(
                    p,
                    150,
                    t(("Ovog puta bez odličja. Dijana veruje u tebe.", "No awards this time. Dijana believes in you.")),
                    1,
                    WHITE,
                );
            }
            p.text(40, 356, t(("Enter: novi dan, Esc: izlaz", "Enter: a new day, Esc: leave")), 1, AMBER);
        }
        Phase::Lost(_) => {
            panel(p, 120, 150, W - 240, 100);
            centre(p, 166, t(("Robot je pao.", "Your robot fell.")), 2, WHITE);
            centre(p, 210, t(("Enter: pokušaj ponovo, Esc: izlaz", "Enter: try again, Esc: leave")), 1, AMBER);
        }
        Phase::Round(_) | Phase::Attract => {}
    }
    if g.phase == Phase::Attract {
        p.rect(0, 0, W, 22, 0x10182A);
        centre(
            p,
            3,
            t(("DEMO: Arena 22, Prvi dan. Pritisni taster.", "DEMO: Arena 22, Day One. Press a key.")),
            1,
            AMBER,
        );
    }
    if g.paused {
        panel(p, 160, 160, W - 320, 70);
        centre(p, 172, t(("Pauza", "Paused")), 2, WHITE);
        centre(p, 206, t(("Enter: nastavi, Esc: napusti dan", "Enter: go on, Esc: leave the day")), 1, AMBER);
    }
    if let Some(h) = g.hint {
        panel(p, 20, 26, W - 40, 30);
        p.text(30, 33, t(("Dijana:", "Dijana:")), 1, AMBER);
        p.text(100, 33, t(h), 1, WHITE);
    }
}

struct Buf<'a> {
    b: &'a mut [u8; 64],
    n: usize,
}
impl Buf<'_> {
    fn put(&mut self, s: &str) {
        let k = s.len().min(64 - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
    }
    fn str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    fn num(&mut self, v: u64) {
        let mut t = [0u8; 20];
        let s = neo_trophy::fmt_u64(v, &mut t);
        let mut c = [0u8; 20];
        c[..s.len()].copy_from_slice(s.as_bytes());
        let l = s.len();
        self.put(core::str::from_utf8(&c[..l]).unwrap_or("0"));
    }
}

/// The awards' icons drawn into the game's paint.
pub struct PenOf<'a>(pub &'a mut dyn Paint);
impl neo_trophy::Pen for PenOf<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.0.rect(x, y, w, h, c);
    }
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        self.0.disc(cx, cy, r, c);
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: i32, c: u32) {
        self.0.line(x0, y0, x1, y1, t, c);
    }
}
