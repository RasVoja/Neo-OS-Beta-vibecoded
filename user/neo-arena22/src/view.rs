//! What Arena 22 looks like (step 1631): the square at sunset seen from
//! the cockpit, drawn with `neo-3dgui.library`, and the cockpit itself.

use crate::*;
use neo_3dgui::{lit, mix, Depth3, Eye, Solid, TURN};

#[path = "droids.rs"]
mod droids;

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
        PropKind::Pillar | PropKind::Rubble => 0xC8C0B0,
        PropKind::Fuel => 0xD89020,
        PropKind::Wreck => 0x5A5650,
    }
}

pub fn foe_colour(k: Foe) -> u32 {
    [0xE8C828, 0xE88A1C, 0x5E7452, 0xC4E048, 0x3AA090, 0xA8744C, 0x9A5CD0][k as usize]
}

/// One thing to draw, in depth order.
#[derive(Clone, Copy)]
enum Thing {
    Prop(usize),
    Drone(usize),
    Bolt(usize),
    Debris(usize),
    Roof(usize),
}

/// Draws the whole frame. Returns how many objects it sorted and drew
/// (the speed test logs it).
pub fn draw(g: &Game, p: &mut dyn Paint) -> usize {
    let cockpit = matches!(g.phase, Phase::Round(_) | Phase::Trial(_) | Phase::Lost(_) | Phase::Attract);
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
        aimed(&eye, p, g);
        flashes(p, g);
        slots(p, g);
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
    let mut towers = 0;
    for &(h, w, up, c, kind) in &TOWN {
        towers += usize::from(kind == Town::Glass);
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
                // The broken windows: dark, a last splinter in a corner.
                let broken = g.ruins.panes[(towers - 1) % ruin::TOWERS];
                for n in 0..if broken == 0 { 0 } else { 32 } {
                    if broken >> n & 1 != 0 {
                        let (col, row) = (n % ruin::PANES, n / ruin::PANES);
                        let x0 = a + (b - a) * col / ruin::PANES;
                        let x1 = a + (b - a) * (col + 1) / ruin::PANES;
                        let y1 = hz - row * ruin::FLOOR * k / 256;
                        let y0 = hz - (row + 1) * ruin::FLOOR * k / 256;
                        bar(p, x0 + 1, y0 + 1, x1 - 1, y1 - 1, 0x141020);
                        bar(p, x0 + 1, y1 - 4, x0 + (x1 - x0) / 3, y1 - 1, 0xA8D0DC);
                    }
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
}

/// The window of a tower a shot flies to, along `h` and `up` pixels over
/// the horizon: which tower, which window.
pub(crate) fn pane_at(h: i32, up: i32) -> Option<(usize, usize)> {
    let glass = TOWN.iter().filter(|t| t.4 == Town::Glass).enumerate();
    let (tower, off, t) = glass
        .map(|(n, t)| (n, turn_to(t.0, h), t))
        .filter(|&(_, off, t)| off.abs() < t.1 && (0..t.2).contains(&up))
        .last()?;
    let col = (off + t.1) * ruin::PANES / (2 * t.1);
    Some((tower, (up / ruin::FLOOR * ruin::PANES + col) as usize))
}

/// A rectangle from corner to corner, cut at the window's sides.
fn bar(p: &mut dyn Paint, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
    let (x0, x1, y0, y1) = (x0.max(0), x1.min(W), y0.max(0), y1.min(H));
    if x0 < x1 && y0 < y1 {
        p.rect(x0, y0, x1 - x0, y1 - y0, c);
    }
}

#[derive(Clone, Copy, PartialEq)]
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
    // Behind the walls, where one is broken: a dusty street.
    if g.ruins.any {
        let c = 0x5E564E;
        let out = ruin::OUT + 40;
        e.poly(p, &quad(-out, 0, 0, deep, 0), c);
        e.poly(p, &quad(wide, 0, wide + out, deep, 0), c);
        e.poly(p, &quad(-out, deep, wide + out, deep + out, 0), c);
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
    // How far a barrel's fire reaches, when you are near it.
    for q in g.props.iter().filter(|q| q.kind == PropKind::Fuel && (q.hp > 0 || q.tipping > 0)) {
        let [x, y, _] = q.b.at();
        let lit = q.tipping > 0;
        if lit || dist2(x - g.me.x(), y - g.me.y()) < (7 * T).pow(2) {
            let on = |k: i32| [x + cos(k * 256) * ruin::FIRE / ONE, y + sin(k * 256) * ruin::FIRE / ONE, 0];
            for k in (0..16).filter(|k| lit || k % 2 == 0) {
                e.line(p, on(k), on(k + 1), 8, if lit { 0xFFD040 } else { 0xD89020 });
            }
        }
    }
    // The boats lie behind the river's wall.
    for b in g.props.iter().filter(|b| b.kind == PropKind::Boat) {
        draw_prop(e, p, b, g);
    }
    // The walls, far ones first by being inside only.
    const PART: i32 = ruin::PART;
    let wall = |p: &mut dyn Paint, a: [i32; 2], b: [i32; 2], n: usize, light: i32| {
        let (high, look) = (ruin::high(n), g.ruins.wall(n));
        let mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 0];
        let c = e.hazed(lit(0x9A9490, light), e.ahead(mid));
        let up = |q: [i32; 2], z: i32| [q[0], q[1], z];
        // A point `at` along the part, from its lower end.
        let low = [a[0].min(b[0]), a[1].min(b[1])];
        let on = |at: i32, z: i32| if a[1] == b[1] { [low[0] + at, low[1], z] } else { [low[0], low[1] + at, z] };
        let part = |p: &mut dyn Paint, from: i32, to: i32, z0: i32, z1: i32, c: u32| {
            e.poly(p, &[on(from, z0), on(to, z0), on(to, z1), on(from, z1)], c);
        };
        let (h0, h1, z0, z1) = ruin::hole(n);
        if look == ruin::Wall::Gone {
            // Stumps at both ends, stones between.
            for (from, to, z) in [
                (0, 70, high * 3 / 4),
                (70, 130, high / 3),
                (PART - 60, PART, high / 2),
                (PART - 150, PART - 60, high / 5),
            ] {
                part(p, from, to, 0, z, c);
            }
            for k in 0..6 {
                part(p, 170 + k * 118, 230 + k * 118, 0, 10 + (k * 7) % 13, lit(c, 200));
            }
            return;
        }
        if look == ruin::Wall::Hole {
            part(p, 0, h0, 0, high, c);
            part(p, h1, PART, 0, high, c);
            part(p, h0, h1, 0, z0, c);
            part(p, h0, h1, z1, high, c);
            // Its edge is rough, and thick.
            let edge = lit(c, 150);
            let mid = (h0 + h1) / 2;
            e.poly(p, &[on(h0, z0), on(h0 + 60, z0), on(h0, z0 + (z1 - z0) / 2)], edge);
            e.poly(p, &[on(h1, z1), on(h1 - 80, z1), on(h1, z1 - (z1 - z0) / 2)], edge);
            e.poly(p, &[on(mid - 60, z1), on(mid + 40, z1), on(mid, z1 - (z1 - z0) / 4)], edge);
        } else {
            e.poly(p, &[up(a, 0), up(b, 0), up(b, high), up(a, high)], c);
        }
        if look != ruin::Wall::Whole {
            for (x0, z0, x1, z1) in [
                (150, 9, 260, 5),
                (260, 5, 230, 1),
                (260, 5, 420, 8),
                (620, 10, 560, 6),
                (560, 6, 700, 3),
                (560, 6, 470, 4),
            ] {
                e.line(p, on(x0, z0 * high / 10), on(x1, z1 * high / 10), 7, lit(c, 110));
            }
        }
        let strip = e.hazed(lit(0xC8C2B8, light), e.ahead(mid));
        e.poly(p, &[up(a, high - 24), up(b, high - 24), up(b, high), up(a, high)], strip);
        e.line(p, up(a, 0), up(a, high), 6, lit(c, 190));
    };
    for k in 0..COLS * T / PART {
        let (a, b) = (k * PART, (k + 1) * PART);
        wall(p, [a, 0], [b, 0], k as usize, 170);
        wall(p, [b, deep], [a, deep], (COLS * T / PART + k) as usize, 256);
    }
    for k in 0..ROWS * T / PART {
        let (a, b) = (k * PART, (k + 1) * PART);
        wall(p, [0, b], [0, a], (2 * COLS * T / PART + k) as usize, 235);
        wall(p, [wide, a], [wide, b], ((2 * COLS + ROWS) * T / PART + k) as usize, 150);
    }
}

fn things(e: &Eye, p: &mut dyn Paint, g: &Game) -> usize {
    let mut list: Depth3<Thing, { PROPS + 4 + DRONES + BOLTS + DEBRIS }> = Depth3::new(Thing::Prop(0));
    let mut all = 0;
    let mut add = |at: [i32; 3], t: Thing| {
        all += 1;
        let z = e.ahead(at);
        if z > -200 && !hidden(g, e.at, at) {
            list.add(z, t);
        }
    };
    let there = |q: &Prop| match q.kind {
        PropKind::Boat => false,
        // Empty places.
        PropKind::Rubble | PropKind::Wreck => q.hp > 0,
        PropKind::Fuel => q.hp > 0 || q.tipping > 0,
        _ => q.b.z() > -100,
    };
    for (k, q) in g.props.iter().enumerate().filter(|(_, q)| q.b.r > 0 && there(q)) {
        add(q.b.at(), Thing::Prop(k));
    }
    for k in (0..ruin::BEAMS.len()).filter(|&k| g.ruins.roof[k].0 > 0) {
        add(g.beam_at(k), Thing::Roof(k));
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
            Thing::Prop(k) => {
                let q = &g.props[k];
                let shakes =
                    (k.wrapping_sub(ruin::PILLARS) < 6).then(|| g.ruins.shakes[k - ruin::PILLARS]).unwrap_or(0);
                if q.kind == PropKind::Pillar {
                    pillar(e, p, q, shakes, g);
                } else {
                    draw_prop(e, p, q, g);
                }
            }
            Thing::Roof(k) => {
                let at = g.beam_at(k);
                let (falls, c) = (g.ruins.roof[k].1 > 0, 0xB8B0A2);
                let s = Solid {
                    at: [at[0], at[1], at[2] + 14],
                    half: [384, 62, 14],
                    heading: 0,
                    tip: if falls { 40 } else { 0 },
                    colour: c,
                };
                e.solid(p, &s);
                e.solid(p, &Solid { at: [at[0], at[1], at[2] + 34], half: [370, 44, 7], colour: 0xB04A34, ..s });
            }
            Thing::Drone(k) => droids::draw(e, p, &g.drones[k], g.ticks),
            Thing::Bolt(k) => {
                let b = &g.bolts[k];
                match b.kind {
                    Shot::Rocket | Shot::Homer => {
                        let c = if b.kind == Shot::Homer { 0x40B0E0 } else { 0xE04030 };
                        let s = Solid { at: b.at, half: [34, 10, 10], heading: b.heading, tip: 0, colour: c };
                        e.solid(p, &s);
                        let tail = [b.at[0] - b.v[0] * 3, b.at[1] - b.v[1] * 3, b.at[2]];
                        let fire = if g.ticks % 4 < 2 { 0xFFE080 } else { 0xFF9030 };
                        e.ball(p, tail, 16, fire);
                    }
                    Shot::Trap => droids::mine(e, p, b, g.ticks),
                    Shot::Pellet => e.ball(p, b.at, 9, 0xFFE070),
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

/// Whether a wall that stands hides `at` from you: one of the two is
/// behind it, the other in the square.
fn hidden(g: &Game, eye: [i32; 3], at: [i32; 3]) -> bool {
    let (a, b) = (ruin::behind(eye), ruin::behind(at));
    let (out, side) = match (a, b) {
        (None, Some((k, ..))) => ((at, eye), k),
        (Some((k, ..)), None) => ((eye, at), k),
        _ => return false,
    };
    // Where the line between them crosses the wall.
    let (o, i) = out;
    let cross = |k: usize, line: i32| {
        let (d, n) = ((o[k] - i[k]) as i64, (line - i[k]) as i64);
        if d == 0 {
            return o;
        }
        let on = |j: usize| i[j] + ((o[j] - i[j]) as i64 * n / d) as i32;
        let mut q = [on(0), on(1), on(2)];
        q[k] = line;
        q
    };
    let q = if o[0] < 0 {
        cross(0, -1)
    } else if o[0] > COLS * T {
        cross(0, COLS * T + 1)
    } else if o[1] < 0 {
        cross(1, -1)
    } else {
        cross(1, ROWS * T + 1)
    };
    q[2] < ruin::high(side) && g.wall_stops(q).is_some()
}

/// A pillar of the colonnade: whole, cracked, shaking, falling, lying.
fn pillar(e: &Eye, p: &mut dyn Paint, q: &Prop, shakes: i32, g: &Game) {
    let c = prop_colour(q.kind);
    let [x, y, z] = q.b.at();
    let x = x + if shakes > 0 { (g.ticks % 3) as i32 * 5 - 5 } else { 0 };
    e.solid(p, &Solid { at: [x, y, z + 12], half: [44, 44, 12], heading: 0, tip: 0, colour: lit(c, 190) });
    if q.hp <= 0 && q.tip >= 1000 {
        // It broke in three where it fell.
        let (cs, sn) = (cos(q.heading), sin(q.heading));
        for (far, long, turn) in [(90, 52, 40), (200, 46, -90), (296, 34, 60)] {
            let at = [x + cs * far / ONE, y + sn * far / ONE, 26];
            e.solid(p, &Solid { at, half: [long, 26, 26], heading: q.heading + turn, tip: 0, colour: lit(c, 215) });
        }
        return;
    }
    let [_, _, up] = neo_3dgui::axes(q.heading, q.tip);
    let on = |far: i32| [x + up[0] * far / ONE, y + up[1] * far / ONE, z + up[2] * far / ONE + 20];
    let body = Solid { at: on(145), half: [26, 26, 145], heading: q.heading, tip: q.tip, colour: c };
    e.solid(p, &body);
    if q.look() != Look::Whole {
        for side in [(0, 1), (0, -1), (1, 1), (1, -1)] {
            e.decal(p, &body, side, (-12, -3, 2, -1), lit(c, 80));
            e.decal(p, &body, side, (0, -1, 13, 1), lit(c, 90));
        }
    }
    e.solid(p, &Solid { at: on(298), half: [40, 40, 10], heading: q.heading, tip: q.tip, colour: lit(c, 240) });
}

fn draw_prop(e: &Eye, p: &mut dyn Paint, q: &Prop, g: &Game) {
    let [x, y, z] = q.b.at();
    let c = prop_colour(q.kind);
    let look = q.look();
    let h = q.heading;
    let solid = |half: [i32; 3], up: i32, colour: u32| Solid { at: [x, y, z + up], half, heading: h, tip: 0, colour };
    if look == Look::Broken && q.kind != PropKind::Fuel && !(q.kind == PropKind::Lamp && q.tip > 0) {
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
        PropKind::Pillar => {}
        PropKind::Fuel => {
            let lit_up = q.tipping > 0;
            let s = solid([40, 40, 58], 58, if lit_up && g.ticks % 4 < 2 { 0xFFF0A0 } else { c });
            e.solid(p, &s);
            for side in [(0, 1), (0, -1), (1, 1), (1, -1)] {
                e.decal(p, &s, side, (-16, -3, 16, 3), 0x1A1A20);
                e.decal(p, &s, side, (-5, 6, 5, 12), RED);
            }
            e.solid(p, &solid([30, 30, 5], 121, 0x4A4A54));
            if lit_up {
                e.ball(p, [x, y, z + 135], 34, 0xFF9020);
            }
        }
        PropKind::Rubble => {
            let k = q.hp * 256 / q.kind.hp();
            for (n, (dx, dy, up, half)) in [
                (-150, 20, 12, [62, 44, 18]),
                (140, -30, 14, [66, 40, 20]),
                (0, 90, 16, [70, 46, 22]),
                (30, -100, 14, [60, 50, 18]),
                (-60, -10, 40, [80, 60, 30]),
                (70, 20, 46, [72, 56, 28]),
                (0, 0, 92, [56, 48, 24]),
            ]
            .into_iter()
            .enumerate()
            {
                let colour = if n % 3 == 1 { 0xB04A34 } else { lit(c, 170 + n as i32 * 12) };
                let turn = h + n as i32 * 370;
                e.solid(p, &Solid { at: [x + dx, y + dy, z + up * k / 256], half, heading: turn, tip: 90, colour });
            }
        }
        PropKind::Wreck => {
            let own = lit(mix(foe_colour(Foe::ALL[q.tip.clamp(0, 6) as usize]), 0x302C2C, 130), 210);
            let s = solid([84, 58, 30], 30, own);
            e.solid(p, &s);
            cracks(p, &s);
            e.solid(
                p,
                &Solid { at: [x, y, z + 72], half: [44, 34, 16], heading: h + 300, tip: 130, colour: lit(own, 200) },
            );
            if g.ticks % 40 < 22 {
                let up = (g.ticks % 40) as i32 * 3;
                e.ball(p, [x + 10, y, z + 95 + up], 12 + up / 5, 0x57525A);
            }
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

/// The Beam, and the brackets round the droids the rockets have marked.
fn aimed(e: &Eye, p: &mut dyn Paint, g: &Game) {
    if let Some(to) = g.arms.light {
        let (c, s) = (cos(g.heading), sin(g.heading));
        let [x, y, z] = g.me.at();
        let from = [x + (c * 70 - s * 34) / ONE, y + (s * 70 + c * 34) / ONE, z + 105];
        e.line(p, from, to, 14, 0x2080C0);
        e.line(p, from, to, 8, 0x50E0FF);
        e.line(p, from, to, 3, WHITE);
        e.ball(p, to, if g.ticks % 4 < 2 { 24 } else { 15 }, 0xB0F4FF);
    }
    for &k in &g.arms.locks[..g.arms.n_locks] {
        let d = &g.drones[k as usize % DRONES];
        let [x, y, z] = d.b.at();
        let Some((x, y, size)) = e.project([x, y, z + d.kind.middle()]) else { continue };
        let r = ((d.b.r + 30) * size / 256).clamp(12, 90);
        let part = r / 2;
        for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (cx, cy) = (x + sx * r, y + sy * r);
            bar(p, cx.min(cx - sx * part), cy - 1, cx.max(cx - sx * part), (cy + 1).min(VIEW_H), RED);
            bar(p, cx - 1, cy.min(cy - sy * part), cx + 1, cy.max(cy - sy * part).min(VIEW_H), RED);
        }
    }
}

/// The five weapons over the cockpit: which one you hold, which you have.
fn slots(p: &mut dyn Paint, g: &Game) {
    const SW: i32 = 38;
    let (x0, y) = (W / 2 - SW * 5 / 2, VIEW_H - 32);
    for k in 0..arms::ARMS {
        let x = x0 + k as i32 * SW;
        let (has, now) = (g.has(k), g.arms.now == k);
        let edge = if now {
            AMBER
        } else if has {
            0x5A6488
        } else {
            0x303848
        };
        plate(p, x, y, SW - 2, 28, edge);
        if now {
            p.rect(x, y + 26, SW - 2, 2, AMBER);
        }
        arm_icon(p, k, x + 12, y + 3, if has { None } else { Some(0x3A4458) });
        let num = [b'1' + k as u8];
        p.text(x + 2, y + 1, core::str::from_utf8(&num).unwrap_or(""), 1, if has { 0xD8DCE8 } else { 0x4A5468 });
        if has && !g.ready(k) {
            p.rect(x + 3, y + 22, SW - 8, 2, RED);
        }
    }
    if g.arms.said > 0 {
        let name = g.t(arms::TEXT[g.arms.now][0]);
        let w = name.chars().count() as i32 * 8;
        plate(p, (W - w) / 2 - 8, y - 22, w + 16, 20, AMBER);
        p.text((W - w) / 2, y - 20, name, 1, WHITE);
    }
}

/// A weapon's picture, 22 dots; `one`: all of it in one colour.
fn arm_icon(p: &mut dyn Paint, k: usize, x: i32, y: i32, one: Option<u32>) {
    let c = |c: u32| one.unwrap_or(c);
    match k {
        arms::GUN => {
            p.rect(x + 1, y + 8, 12, 7, c(0x8A90A0));
            p.rect(x + 13, y + 10, 8, 3, c(0xD8DCE8));
            p.rect(x + 4, y + 15, 4, 5, c(0x5A6488));
        }
        arms::WAVE => {
            for (r, col) in [(10, 0x2A6480), (8, PLATE), (7, TEAL), (5, PLATE), (3, WHITE)] {
                p.disc(x + 11, y + 11, r, if col == PLATE { PLATE } else { c(col) });
            }
        }
        arms::SCATTER => {
            for d in -2..=2 {
                p.line(x + 3, y + 11, x + 14, y + 11 + d * 3, 1, c(0x8A6A30));
                p.disc(x + 18, y + 11 + d * 4, 2, c(0xFFE070));
            }
        }
        arms::ROCKETS => {
            for d in 0..3 {
                p.rect(x + 2 + d * 2, y + 4 + d * 6, 12, 3, c(0x40B0E0));
                p.rect(x + 14 + d * 2, y + 5 + d * 6, 2, 1, c(WHITE));
                p.rect(x + d * 2, y + 5 + d * 6, 2, 1, c(AMBER));
            }
        }
        _ => {
            p.rect(x + 1, y + 6, 5, 10, c(0x8A90A0));
            p.rect(x + 6, y + 9, 15, 5, c(0x2080C0));
            p.rect(x + 6, y + 10, 15, 3, c(0x90F0FF));
        }
    }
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
    let c = if !g.ready(g.arms.now) {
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
        p.text(x + 1, 221, s, 1, INK);
        p.text(x, 220, s, 1, WHITE);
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
    plate(p, 8, y + 8, 246, 84, 0x566C68);
    p.text(20, y + 12, g.t(("NEPRIJATELJI", "ENEMIES")), 1, 0xF0C848);
    // Up to three kinds one under the other, six in two columns.
    let kinds = || Foe::ALL.into_iter().filter(|&f| g.drones.iter().any(|d| d.kind == f && d.b.r > 0));
    let two = kinds().count() > 3;
    for (k, f) in kinds().enumerate() {
        let (x, y) = (if k > 2 { 125 } else { 0 }, y + 31 + k as i32 % 3 * 19);
        let n = g.drones.iter().filter(|d| d.alive && d.kind == f).count() as u64;
        p.disc(x + 21, y + 8, 5, if n > 0 { foe_colour(f) } else { 0x404848 });
        let ink = if n > 0 { 0xA8E4B0 } else { 0x566860 };
        let mut b = [0u8; 64];
        let mut w = Buf { b: &mut b, n: 0 };
        w.put(g.t(f.name()));
        p.text(x + 31, y, w.str(), 1, ink);
        w.n = 0;
        w.num(n);
        p.text(if two { x + 112 } else { 170 }, y, w.str(), 1, ink);
    }
    radar(p, g, W / 2, y + 51, 44);
    // The bars.
    let part = |v: i32, of: i32| (v.max(0) * 100 / of.max(1)).min(100);
    let fast = isqrt(dist2(g.me.v[0], g.me.v[1]) as u32) as i32;
    let now = g.arms.now;
    let (heat, hot) = if now == arms::BEAM { (g.arms.beam, g.arms.beam_hot) } else { (g.heat, g.hot) };
    let blink = hot && g.ticks / 6 % 2 == 0;
    let shield = part(g.hp, g.max_hp);
    for (k, (name, v, c)) in [
        (
            // The heat of the Gun and the Beam, or what is loaded.
            match now {
                arms::GUN | arms::BEAM => ("TEMP", "TEMP"),
                arms::WAVE => ("TALAS", "WAVE"),
                _ => ("MUNICIJA", "AMMO"),
            },
            match now {
                arms::GUN | arms::BEAM => part(heat, 200),
                arms::WAVE => 100 - part(g.cool2, boosts::wave_wait(g.level(boosts::WAVE))),
                arms::SCATTER => part(g.arms.shells, arms::SHELLS),
                _ => part(g.arms.rockets, arms::RACK),
            },
            if blink {
                WHITE
            } else if !matches!(now, arms::GUN | arms::BEAM) {
                TEAL
            } else if heat > 130 {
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
        // Shells and rockets one by one.
        let many = [0, 0, arms::SHELLS, arms::RACK, 0][now];
        if k == 0 {
            for i in 1..many {
                p.rect(W - 123 + i * 100 / many, y + 8, 2, 9, 0x141A2A);
            }
        }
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

/// Round, ahead is up; 12 tiles to its edge, more with the upgrade.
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
        let edge = boosts::radar_tiles(g.level(boosts::RADAR)) * T;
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
    for b in g.bolts.iter().filter(|b| b.life > 0 && matches!(b.kind, Shot::Rocket | Shot::Trap)) {
        dot(b.at[0], b.at[1], 1, 0xFF5040);
    }
    for d in g.drones.iter().filter(|d| d.alive) {
        // Under the floor: a small dot that comes and goes.
        if d.here() || g.ticks / 12 % 3 == 0 {
            dot(d.b.x(), d.b.y(), if d.here() { 3 } else { 1 }, foe_colour(d.kind));
        }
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
        Phase::Title => {
            panel(p, 40, 120, W - 80, 220);
            centre(p, 132, t(("ARENA 22: PRVI DAN", "ARENA 22: DAY ONE")), 2, WHITE);
            for i in 0..3 {
                let (bx, by) = (W / 2 - 220 + i as i32 * 150, 200);
                let lit = g.pick == i;
                p.rect(bx, by, 140, 90, if lit { 0x24406A } else { 0x18223A });
                p.rect(bx, by, 140, 2, if lit { AMBER } else { 0x3A4A60 });
                let name = Robot::ALL[i].name();
                let num = [b'1' + i as u8, b'.'];
                let n = core::str::from_utf8(&num).unwrap_or("");
                p.text(bx + 8, by + 10, n, 1, AMBER);
                wrapped(p, bx + 8, by + 34, t(name), 15, WHITE);
            }
            {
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
            }
        }
        Phase::Upgrade(n) => upgrades(g, p, n),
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
        Phase::Round(_) => {
            if g.captions {
                heard(g, p);
            }
            if g.card_ticks > 0 && g.hint.is_none() {
                met(g, p);
            }
        }
        Phase::Attract => {}
        Phase::Trial(_) => {
            let mut b = [0u8; 64];
            let mut w = Buf { b: &mut b, n: 0 };
            w.put(t(("Proba, još ", "Try-out, ")));
            w.num(g.trial as u64 / HZ as u64 + 1);
            w.put(t((" s. Esc vraća na nadogradnje.", " s left. Esc goes back to the upgrades.")));
            let len = w.str().chars().count() as i32 * 8;
            plate(p, (W - len) / 2 - 10, 5, len + 20, 20, AMBER);
            p.text((W - len) / 2, 7, w.str(), 1, WHITE);
        }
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

/// The card of a droid seen for the first time (step 1639).
fn met(g: &Game, p: &mut dyn Paint) {
    let (name, line) = (g.t(g.card.name()), g.t(g.card.card()));
    let w = (line.chars().count().max(12) as i32 + 4) * 8 + 34;
    // It slides down, and away again.
    let y = 32 - (g.card_ticks - 190).max(0) * 4 - (10 - g.card_ticks).max(0) * 6;
    let x = (W - w) / 2;
    plate(p, x, y, w, 42, foe_colour(g.card));
    p.disc(x + 22, y + 21, 10, foe_colour(g.card));
    p.text(x + 44, y + 4, name, 1, foe_colour(g.card));
    p.text(x + 44, y + 21, line, 1, WHITE);
}

/// Sound on screen (step 1645): the side it comes from and its name.
fn heard(g: &Game, p: &mut dyn Paint) {
    let (s, c) = (sin(g.heading), cos(g.heading));
    let mut rows = [0; 3];
    for &(what, x, y, left) in g.shown.iter().filter(|h| h.3 > 0) {
        let (dx, dy) = (x - g.me.x(), y - g.me.y());
        let (side, ahead) = ((dy * c - dx * s) / ONE, (dx * c + dy * s) / ONE);
        // 0 left, 1 in front or behind, 2 right.
        let at = if side.abs() < ahead.abs() / 2 { 1 } else { 1 + side.signum() };
        let name = g.t(what.name());
        let w = name.chars().count() as i32 * 8 + 34;
        let col = [8, (W - w) / 2, W - w - 8][at as usize];
        let row = if at == 1 && g.card_ticks > 0 { 78 } else { 34 } + 24 * rows[at as usize];
        rows[at as usize] += 1;
        let ink = if left > 12 { WHITE } else { 0x90A0B0 };
        plate(p, col, row, w, 20, if matches!(what, Sfx::Lock | Sfx::Charge | Sfx::Launch) { RED } else { EDGE });
        let (ax, ay) = (if at == 2 { col + w - 18 } else { col + 8 }, row + 10);
        for k in 0..6 {
            match at {
                0 => p.rect(ax + k, ay - k, 1, 2 * k + 1, AMBER),
                2 => p.rect(ax + 5 - k, ay - k, 1, 2 * k + 1, AMBER),
                // Up: in front. Down: behind you.
                _ if ahead > 0 => p.rect(ax + 5 - k, ay - 3 + k, 2 * k + 1, 1, AMBER),
                _ => p.rect(ax + 5 - k, ay + 3 - k, 2 * k + 1, 1, AMBER),
            }
        }
        p.text(if at == 2 { col + 8 } else { col + 24 }, row + 2, name, 1, ink);
    }
}

/// The upgrade screen (step 1644): it waits for you.
fn upgrades(g: &Game, p: &mut dyn Paint, n: u8) {
    use boosts::{card, AGAIN, NEXT, TEXT};
    const DIM: u32 = 0x7C889C;
    let t = |pair: Pair| g.t(pair);
    panel(p, 28, 40, W - 56, 356);
    let mut b = [0u8; 64];
    let mut w = Buf { b: &mut b, n: 0 };
    w.put(t(("Runda ", "Round ")));
    w.num(n as u64);
    w.put(t((" je tvoja. Bez žurbe izaberi nadogradnju.", " is yours. No hurry: pick an upgrade.")));
    centre(p, 48, w.str(), 1, 0xB8C4D8);
    // The weapons of the next round (step 1640).
    let mut x = 44;
    p.text(x, 72, t(("Novo:", "New:")), 1, AMBER);
    x += 48;
    for &k in arms::new_after(n) {
        arm_icon(p, k, x, 69, None);
        let name = t(arms::TEXT[k][0]);
        p.text(x + 27, 72, name, 1, WHITE);
        x += 27 + name.chars().count() as i32 * 8 + 14;
    }
    let (bx, by, bw, bh) = boosts::TRY;
    p.rect(bx, by, bw, bh, 0x3A4A60);
    p.rect(bx + 1, by + 1, bw - 2, bh - 2, 0x18223A);
    p.text(bx + 10, by + 4, t(("Probaj 5 s (T)", "Try it, 5 s (T)")), 1, if g.wait == 0 { WHITE } else { DIM });
    for i in 0..g.n_cards {
        let k = g.cards[i] as usize % boosts::BOOSTS;
        let (x, y, cw, ch) = card(g.n_cards, i);
        let lit = g.pick == i;
        p.rect(x, y, cw, ch, if lit { AMBER } else { 0x3A4A60 });
        p.rect(x + 2, y + 2, cw - 4, ch - 4, if lit { 0x24406A } else { 0x18223A });
        w.n = 0;
        w.num(i as u64 + 1);
        let large = g.n_cards <= 3;
        let ink = if lit { WHITE } else { 0xD8DCE8 };
        if large {
            p.text(x + 10, y + 8, w.str(), 1, AMBER);
            icon(p, k, x + cw / 2 - 24, y + 12, 48);
            let name = t(TEXT[k][0]);
            p.text(x + (cw - name.chars().count() as i32 * 8) / 2, y + 70, name, 1, ink);
            wrapped(p, x + 10, y + 96, t(TEXT[k][1]), 19, 0xB8C4D8);
        } else {
            icon(p, k, x + 8, y + 7, 24);
            wrapped(p, x + 40, y + 5, t(TEXT[k][0]), 11, ink);
            if i < 9 {
                p.text(x + cw - 14, y + ch - 21, w.str(), 1, AMBER);
            }
        }
        // What changes: from, an arrow, to.
        let (from, to, unit, tenths) = g.change(k);
        let (mut at, row) = (x + 10, y + ch - if large { 24 } else { 21 });
        if k == boosts::WAVE && g.level(k) == 0 {
            p.text(at, row, t(("novo oružje", "a new weapon")), 1, 0x90E8F0);
            continue;
        }
        w.n = 0;
        w.amount(from, tenths, g.sr);
        at += p_text(p, at, row, &w, 0xB8C4D8) + 6;
        p.rect(at, row + 7, 10, 2, AMBER);
        for d in 0..4 {
            p.rect(at + 9 - d, row + 7 - d, 2, 2 * d + 2, AMBER);
        }
        at += 18;
        w.n = 0;
        w.amount(to, tenths, g.sr);
        w.put(" ");
        // The small cards have room for the short ones only.
        if large || t(unit).chars().count() <= 6 {
            w.put(t(unit));
        } else if t(unit).starts_with('%') {
            w.put("%");
        }
        p.text(at, row, w.str(), 1, 0x90E8F0);
    }
    // Dijana's tip for the marked one (link L7).
    let k = g.marked();
    p.text(44, 306, "Dijana:", 1, AMBER);
    let y = wrapped(p, 110, 306, t(TEXT[k][2]), 60, WHITE);
    if g.n_cards > 3 {
        // The small cards have no room for what it does.
        p.text(110, y, t(TEXT[k][1]), 1, 0xB8C4D8);
    } else if g.had(k) {
        let s = t(("Prošli put je ovo bilo na ovom robotu.", "This robot had this one last time."));
        p.text(110, y, s, 1, DIM);
    }
    let ready = g.wait == 0;
    let (x, y, bw, bh) = NEXT;
    p.rect(x, y, bw, bh, if ready { AMBER } else { 0x3A4A60 });
    let s = t(("Sledeća runda (Enter)", "Next round (Enter)"));
    p.text(x + (bw - s.chars().count() as i32 * 8) / 2, y + 5, s, 1, if ready { INK } else { DIM });
    let (x, y, bw, bh) = AGAIN;
    p.rect(x, y, bw, bh, 0x3A4A60);
    p.rect(x + 1, y + 1, bw - 2, bh - 2, 0x18223A);
    let (more, ink) = match g.again() {
        Ok(()) => (t(("jednom na dan", "once a day")), if ready { WHITE } else { DIM }),
        Err(why) => (t(why), DIM),
    };
    let s = t(("Izvuci ponovo (R): ", "Draw again (R): "));
    p.text(x + 8, y + 5, s, 1, ink);
    p.text(x + 8 + s.chars().count() as i32 * 8, y + 5, more, 1, ink);
    // Your robot so far.
    let mut x = 44;
    let s = t(("Tvoj robot:", "Your robot:"));
    p.text(x, 376, s, 1, 0xB8C4D8);
    x += s.chars().count() as i32 * 8 + 10;
    if g.boosts.iter().all(|&l| l == 0) {
        p.text(x, 376, t(("još bez nadogradnji", "no upgrades yet")), 1, DIM);
    }
    for k in (0..boosts::BOOSTS).filter(|&k| g.level(k) > 0) {
        icon(p, k, x, 374, 18);
        let s = t(TEXT[k][0]);
        p.text(x + 23, 376, s, 1, WHITE);
        x += 23 + s.chars().count() as i32 * 8 + 14;
    }
}

fn p_text(p: &mut dyn Paint, x: i32, y: i32, w: &Buf, c: u32) -> i32 {
    p.text(x, y, w.str(), 1, c);
    w.str().chars().count() as i32 * 8
}

/// The picture of an upgrade, `s` dots wide (drawn on a grid of 24).
fn icon(p: &mut dyn Paint, k: usize, x: i32, y: i32, s: i32) {
    let g = |v: i32| v * s / 24;
    let thick = (s / 12).max(1);
    let mut rect = |a: i32, b: i32, w: i32, h: i32, c: u32| {
        p.rect(x + g(a), y + g(b), (g(a + w) - g(a)).max(1), (g(b + h) - g(b)).max(1), c)
    };
    match k {
        boosts::ARMOUR => {
            // A shield, a row at a time.
            for r in 0..20 {
                let half = if r < 10 { 9 } else { 9 - (r - 10) * (r - 10) / 11 };
                rect(12 - half, 2 + r, 2 * half, 1, TEAL);
                rect(12, 2 + r, half, 1, 0x2A94B4);
            }
        }
        boosts::SPEED => {
            for d in 0..3 {
                for r in 0..8 {
                    rect(3 + 6 * d + r, 4 + r, 4, 1, GREEN);
                    rect(3 + 6 * d + r, 19 - r, 4, 1, GREEN);
                }
            }
        }
        boosts::WAVE => {
            for (r, c) in [(11, 0x2A6480), (9, 0x18223A), (8, TEAL), (6, 0x18223A), (5, 0x90E8F0), (3, WHITE)] {
                p.disc(x + g(12), y + g(12), g(r), c);
            }
        }
        boosts::COOLING => {
            // A snowflake.
            for (dx, dy) in [(0, 10), (9, 5), (9, -5)] {
                p.line(x + g(12 - dx), y + g(12 - dy), x + g(12 + dx), y + g(12 + dy), thick, 0xA8E4F8);
            }
            p.disc(x + g(12), y + g(12), g(3), WHITE);
        }
        boosts::DAMAGE => {
            for (dx, dy) in [(0, 10), (10, 0), (7, 7), (7, -7)] {
                p.line(x + g(12 - dx), y + g(12 - dy), x + g(12 + dx), y + g(12 + dy), thick, AMBER);
            }
            p.disc(x + g(12), y + g(12), g(6), RED);
            p.disc(x + g(12), y + g(12), g(3), 0xF8E070);
        }
        boosts::LOADER => {
            for d in 0..3 {
                rect(3 + 7 * d, 9, 5, 11, 0xC8A040);
                rect(4 + 7 * d, 4, 3, 5, 0xB06030);
            }
            rect(2, 20, 20, 2, 0x5A6488);
        }
        boosts::MENDER => {
            rect(3, 3, 18, 18, 0xD8DCE8);
            rect(10, 6, 4, 12, 0x34B858);
            rect(6, 10, 12, 4, 0x34B858);
        }
        boosts::RADAR => {
            p.disc(x + g(12), y + g(12), g(10), 0x3C9C50);
            p.disc(x + g(12), y + g(12), g(9), 0x102818);
            p.line(x + g(12), y + g(12), x + g(18), y + g(6), thick, 0x80FFA0);
            p.disc(x + g(8), y + g(9), g(2), AMBER);
        }
        boosts::JUMP => {
            for r in 0..8 {
                rect(12 - r, 3 + r, 2 * r + 1, 1, 0x4C8CF0);
            }
            rect(9, 11, 6, 6, 0x4C8CF0);
            rect(3, 19, 18, 3, 0x2A4C90);
        }
        boosts::JAMMER => {
            // A rocket with a line through it.
            rect(6, 9, 12, 6, 0xD8DCE8);
            rect(18, 10, 3, 4, RED);
            rect(3, 7, 4, 10, 0x8A90A0);
            p.line(x + g(4), y + g(21), x + g(20), y + g(3), thick + 1, RED);
        }
        boosts::PADS_BETTER => {
            rect(3, 15, 18, 5, 0x34B858);
            rect(3, 20, 18, 2, 0x1C6830);
            rect(11, 3, 3, 9, GREEN);
            rect(8, 6, 9, 3, GREEN);
        }
        _ => {
            // A horseshoe.
            rect(4, 4, 16, 6, RED);
            rect(4, 10, 6, 7, RED);
            rect(14, 10, 6, 7, RED);
            rect(4, 17, 6, 4, 0xD8DCE8);
            rect(14, 17, 6, 4, 0xD8DCE8);
        }
    }
}

struct Buf<'a> {
    b: &'a mut [u8; 64],
    n: usize,
}
impl Buf<'_> {
    /// A number, or tenths of one.
    fn amount(&mut self, v: i32, tenths: bool, sr: bool) {
        if tenths {
            self.num(v as u64 / 10);
            self.put(if sr { "," } else { "." });
            self.num(v as u64 % 10);
        } else {
            self.num(v as u64);
        }
    }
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
