//! What falls down in Arena 22 (steps 1641 and 1642): the arena's walls in
//! parts, the colonnade by the river, the windows of the Waterfront's
//! towers, barrels of fuel, the wrecks of heavy droids, and the Sava that
//! takes what is thrown into it. Whole numbers, so a round falls apart in
//! the same way on every PC.
//!
//! Nothing here hurts you without a warning: a pillar shakes and cracks
//! before it falls, what falls pushes you aside, and a ring on the floor
//! shows how far a barrel reaches. The wall of Kalemegdan over the river
//! cannot be broken.
//!
//! Inspired by: Rampage (Bally Midway, 1986), Worms (Team17, Amiga,
//! 1995), Red Faction (Volition, 2001), Half-Life 2 (Valve, 2004),
//! Battlefield: Bad Company 2 (DICE, 2010).

use crate::*;

/// A part of a wall is four tiles long.
pub const PART: i32 = 4 * T;
const ALONG: usize = (COLS / 4) as usize;
const ACROSS: usize = (ROWS / 4) as usize;
/// The parts: the river's, the back wall's, the left and the right ones.
pub const WALLS: usize = 2 * (ALONG + ACROSS);
const BACK: usize = ALONG;
const LEFT: usize = 2 * ALONG;
const RIGHT: usize = 2 * ALONG + ACROSS;
/// How many hits a part takes.
pub const TOUGH: i32 = 12;
pub const HIGH_WALL: i32 = 230;
/// How far you can go through a gap: a passage behind the wall.
pub const OUT: i32 = T * 3 / 4;
/// The towers of the Waterfront with windows that break.
pub const TOWERS: usize = 6;
pub const PANES: i32 = 3;
/// A row of windows, in pixels.
pub const FLOOR: i32 = 14;
/// The pillars: the first of them in `props`, and the roof on them.
pub const PILLARS: usize = LAYOUT.len();
pub const ROOF: i32 = 330;
/// Which pillars carry each part of the roof.
pub const BEAMS: [(usize, usize); 4] = [(0, 1), (1, 2), (3, 4), (4, 5)];
/// How far a barrel's fire reaches.
pub const FIRE: i32 = 2 * T;
/// Ticks a pillar shakes before it falls.
const SHAKES: i32 = 32;

/// Six pillars by the river and four barrels of fuel, in half tiles.
const MORE: [(PropKind, i32, i32); 10] = [
    (PropKind::Pillar, 7, 4),
    (PropKind::Pillar, 13, 4),
    (PropKind::Pillar, 19, 4),
    (PropKind::Pillar, 37, 4),
    (PropKind::Pillar, 43, 4),
    (PropKind::Pillar, 49, 4),
    (PropKind::Fuel, 22, 6),
    (PropKind::Fuel, 34, 6),
    (PropKind::Fuel, 8, 27),
    (PropKind::Fuel, 48, 27),
];
/// Where the fallen roof lies, and the wrecks.
const RUBBLE: usize = PILLARS + MORE.len();
const WRECKS: usize = RUBBLE + BEAMS.len();
pub const PROPS: usize = WRECKS + 6;

/// The four looks of a part of the wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wall {
    Whole,
    Cracked,
    /// You see and shoot through it.
    Hole,
    /// You can drive through.
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ruins {
    pub walls: [i32; WALLS],
    /// A bit for each broken window.
    pub panes: [u32; TOWERS],
    /// Ticks until a cracked pillar falls.
    pub shakes: [i32; 6],
    /// How high each part of the roof is, and how fast it falls.
    pub roof: [(i32, i32); 4],
    /// The next wreck's place.
    wreck: usize,
    /// Something broke in this round.
    pub any: bool,
}

impl Ruins {
    pub const NONE: Ruins =
        Ruins { walls: [TOUGH; WALLS], panes: [0; TOWERS], shakes: [0; 6], roof: [(ROOF, 0); 4], wreck: 0, any: false };

    pub fn wall(&self, k: usize) -> Wall {
        match self.walls[k] {
            i32::MIN..=0 => Wall::Gone,
            1..=4 => Wall::Hole,
            5..=8 => Wall::Cracked,
            _ => Wall::Whole,
        }
    }

    /// The parts of one side that are gone round `at`, if `at - r` to `at
    /// + r` is inside: from where to where.
    fn gap(&self, first: usize, parts: usize, at: i32, r: i32) -> Option<(i32, i32)> {
        let gone = |k: i32| (0..parts as i32).contains(&k) && self.wall(first + k as usize) == Wall::Gone;
        let k = at.div_euclid(PART);
        if !gone(k) {
            return None;
        }
        let (mut lo, mut hi) = (k, k + 1);
        while gone(lo - 1) {
            lo -= 1;
        }
        while gone(hi) {
            hi += 1;
        }
        let (lo, hi) = (lo * PART, hi * PART);
        (at - r >= lo && at + r <= hi).then_some((lo, hi))
    }

    /// Where a body may be: the square, and through the gaps the passage
    /// behind the wall. `wet`: it may fall into the Sava too.
    pub fn room(&self, b: &Body, wet: bool) -> (i32, i32, i32, i32) {
        let (x, y, r) = (b.x(), b.y(), b.r);
        let (mut x0, mut y0, mut x1, mut y1) = FIELD;
        let near = r + 60;
        if x < near || x > x1 - near {
            let left = x < near;
            if let Some((lo, hi)) = self.gap(if left { LEFT } else { RIGHT }, ACROSS, y, r) {
                let out = if left { x < r - 1 } else { x > x1 - r + 1 };
                if left {
                    x0 -= OUT
                } else {
                    x1 += OUT
                }
                if out {
                    (y0, y1) = (lo, hi);
                }
                return (x0, y0, x1, y1);
            }
        }
        if y > y1 - near {
            if let Some((lo, hi)) = self.gap(BACK, ALONG, x, r) {
                if y > y1 - r + 1 {
                    (x0, x1) = (lo, hi);
                }
                y1 += OUT;
            }
        } else if wet && y < near {
            if let Some((lo, hi)) = self.gap(0, ALONG, x, r) {
                if y < r - 1 {
                    (x0, x1) = (lo, hi);
                }
                y0 -= 3 * T;
            }
        }
        (x0, y0, x1, y1)
    }
}

/// The wall a point outside the square is behind: its part, how deep the
/// point is behind it, and where along the part.
pub fn behind([x, y, _]: [i32; 3]) -> Option<(usize, i32, i32)> {
    let part = |first: usize, parts: usize, at: i32| {
        let k = (at.div_euclid(PART)).clamp(0, parts as i32 - 1);
        (first + k as usize, at - k * PART)
    };
    let (k, deep, at) = if x < 0 {
        let (k, at) = part(LEFT, ACROSS, y);
        (k, -x, at)
    } else if x > COLS * T {
        let (k, at) = part(RIGHT, ACROSS, y);
        (k, x - COLS * T, at)
    } else if y < 0 {
        let (k, at) = part(0, ALONG, x);
        (k, -y, at)
    } else if y > ROWS * T {
        let (k, at) = part(BACK, ALONG, x);
        (k, y - ROWS * T, at)
    } else {
        return None;
    };
    Some((k, deep, at))
}

pub fn high(k: usize) -> i32 {
    if k < BACK {
        LOW_WALL
    } else {
        HIGH_WALL
    }
}

/// Where the hole in a part is: along it, and its height.
pub fn hole(k: usize) -> (i32, i32, i32, i32) {
    let h = high(k);
    (PART * 5 / 16, PART * 11 / 16, h / 5, h * 4 / 5)
}

impl Prop {
    /// How high the floor is on a heap of rubble, `far` from its middle.
    pub fn heap(&self, far: i32) -> i32 {
        if self.kind != PropKind::Rubble || self.hp <= 0 {
            return 0;
        }
        self.b.tall * (self.b.r - far).max(0) / self.b.r.max(1)
    }
}

impl Game {
    /// Whole again: the objects, the walls, the colonnade, the windows.
    pub(crate) fn mend_arena(&mut self) {
        self.ruins = Ruins::NONE;
        self.props = [NO_PROP; PROPS];
        let more = MORE.iter().map(|&(kind, x, y)| (kind, x, y, 0));
        for (p, (kind, x, y, heading)) in self.props.iter_mut().zip(LAYOUT.into_iter().chain(more)) {
            let (r, tall, mass) = kind.body();
            let mass = if self.full { mass } else { FIXED };
            let b = Body::new(x * T / 2, y * T / 2, r, tall, mass);
            *p = Prop { kind, b, hp: kind.hp(), heading, tip: 0, tipping: 0 };
        }
    }

    /// How high the floor is under a body: a heap of rubble is a ramp.
    pub(crate) fn floor_at(&self, x: i32, y: i32) -> i32 {
        self.props[RUBBLE..WRECKS]
            .iter()
            .filter(|p| p.hp > 0)
            .map(|p| p.heap(isqrt(dist2(p.b.x() - x, p.b.y() - y) as u32) as i32))
            .max()
            .unwrap_or(0)
    }

    /// A shot at `at` outside the square: `None` when it flies on, else
    /// whether it hit a wall (true) or only left (false).
    pub(crate) fn wall_stops(&self, at: [i32; 3]) -> Option<Option<usize>> {
        let (k, deep, along) = behind(at)?;
        if deep > 5 * T || (k >= BACK && deep > T) {
            return Some(None);
        }
        // A wall is thin: a shot meets it only while it passes.
        if deep > 40 || at[2] >= high(k) {
            return None;
        }
        let (a, b, low, up) = hole(k);
        match self.ruins.wall(k) {
            Wall::Gone => None,
            Wall::Hole if (a..b).contains(&along) && (low..up).contains(&at[2]) => None,
            _ => Some(Some(k)),
        }
    }

    /// A part of a wall takes `n` hits.
    pub(crate) fn hit_wall(&mut self, k: usize, n: i32, at: [i32; 3]) {
        if self.breaks < 2 || self.ruins.walls[k] <= 0 {
            return;
        }
        let before = self.ruins.wall(k);
        self.ruins.walls[k] = (self.ruins.walls[k] - n).max(0);
        let now = self.ruins.wall(k);
        if now == before {
            self.burst(at, 1, 0x9A9490);
            return;
        }
        self.ruins.any = true;
        self.burst(at, if now == Wall::Gone { 9 } else { 5 }, 0x9A9490);
        self.smoke(at);
        self.sound(if now == Wall::Gone { Sfx::Collapse } else { Sfx::Stone }, at[0], at[1]);
        if now == Wall::Gone {
            self.stats.props_broken += 1;
            self.score += 30;
            self.say(if k < BACK {
                ("Zid pored Save je pao. Ko upadne, tone.", "The river's wall fell. Whoever falls in, sinks.")
            } else {
                ("Zid je pao: tu je sada prolaz.", "The wall fell: there is a passage now.")
            });
        }
    }

    /// Your shot flew over a wall to a tower: a window breaks.
    pub(crate) fn hit_tower(&mut self, b: &Bolt) {
        if self.breaks == 0 || !matches!(b.kind, Shot::Mine | Shot::Pellet) {
            return;
        }
        let run = isqrt(dist2(b.v[0], b.v[1]) as u32) as i32;
        let up = FOCAL * b.v[2] / run.max(1);
        if let Some((tower, pane)) = view::pane_at(b.heading, up) {
            if self.ruins.panes[tower] >> pane & 1 == 0 {
                self.ruins.panes[tower] |= 1 << pane;
                self.ruins.any = true;
                self.score += 5;
                let at = [b.at[0].clamp(40, COLS * T - 40), b.at[1].clamp(40, ROWS * T - 40), HIGH_WALL + 60];
                // The glass comes down on this side of the wall.
                self.burst(at, 4, 0xA8D0DC);
                self.sound(Sfx::Glass, b.at[0], b.at[1]);
            }
        }
    }

    /// Everything within `reach` of `at` takes up to `most`, the farther
    /// the less; walls too.
    pub(crate) fn hurt_near(&mut self, at: [i32; 3], reach: i32, most: i32) {
        let part = |x: i32, y: i32| {
            let far = isqrt(dist2(x - at[0], y - at[1]) as u32) as i32;
            if far >= reach {
                0
            } else {
                (most * (reach - far) + reach - 1) / reach
            }
        };
        for k in 0..DRONES {
            let d = self.drones[k];
            let n = part(d.b.x(), d.b.y());
            if d.here() && n > 0 && (d.b.z() + d.kind.middle() - at[2]).abs() < reach {
                self.hit_drone(k, n);
            }
        }
        for k in 0..PROPS {
            let p = self.props[k];
            let n = part(p.b.x(), p.b.y());
            if p.hp > 0 && n > 0 {
                self.hit_prop(k, n);
            }
        }
        self.shake_walls(at, reach, most * 2);
    }

    /// A blast next to the walls.
    pub(crate) fn shake_walls(&mut self, at: [i32; 3], reach: i32, n: i32) {
        let [x, y, z] = at;
        for (deep, on) in [
            (x, [-1, y, z]),
            (COLS * T - x, [COLS * T + 1, y, z]),
            (y, [x, -1, z]),
            (ROWS * T - y, [x, ROWS * T + 1, z]),
        ] {
            let deep = deep.max(0);
            if deep < reach {
                if let Some((k, ..)) = behind(on) {
                    self.hit_wall(k, (n * (reach - deep) / reach).max(1), at);
                }
            }
        }
    }

    /// Barrels burn down, pillars shake and fall, the roof comes down.
    pub(crate) fn move_ruins(&mut self) {
        for k in PILLARS..PROPS {
            if self.props[k].kind == PropKind::Fuel && self.props[k].tipping > 0 {
                self.props[k].tipping -= 1;
                let at = self.props[k].b.at();
                if self.props[k].tipping == 0 {
                    self.fire_at([at[0], at[1], at[2] + 40]);
                }
            }
        }
        for k in 0..6 {
            if self.ruins.shakes[k] == 0 {
                continue;
            }
            self.ruins.shakes[k] -= 1;
            let at = self.props[PILLARS + k].b.at();
            if self.ruins.shakes[k] % 8 == 0 {
                self.smoke([at[0], at[1], ROOF - 20]);
            }
            if self.ruins.shakes[k] == 0 {
                self.props[PILLARS + k].tipping = 5;
                self.sound(Sfx::Collapse, at[0], at[1]);
                for (i, &(a, b)) in BEAMS.iter().enumerate() {
                    if (a == k || b == k) && self.ruins.roof[i] == (ROOF, 0) {
                        self.ruins.roof[i].1 = 1;
                    }
                }
            }
        }
        for i in 0..BEAMS.len() {
            let (z, v) = self.ruins.roof[i];
            if v == 0 || z <= 0 {
                continue;
            }
            let z = z - v;
            self.ruins.roof[i] = (z.max(0), v + 1);
            if z <= 0 {
                self.roof_down(i);
            }
        }
    }

    /// The middle of a part of the roof.
    pub fn beam_at(&self, i: usize) -> [i32; 3] {
        let (a, b) = (&self.props[PILLARS + BEAMS[i].0], &self.props[PILLARS + BEAMS[i].1]);
        [(a.b.x() + b.b.x()) / 2, (a.b.y() + b.b.y()) / 2, self.ruins.roof[i].0]
    }

    fn roof_down(&mut self, i: usize) {
        let [x, y, _] = self.beam_at(i);
        let under = |b: &Body| (b.x() - x).abs() < 400 && (b.y() - y).abs() < 60 + b.r && b.z() < ROOF;
        for k in 0..DRONES {
            if self.drones[k].here() && under(&self.drones[k].b) {
                self.hit_drone(k, 2);
            }
        }
        if under(&self.me) {
            // Aside, and no harm: the shaking was the warning.
            let way = if self.me.y() < y { -1 } else { 1 };
            self.me.throw((0, way), 4200, 2400);
        }
        let (r, tall, mass) = PropKind::Rubble.body();
        let b = Body::new(x, y, r, tall, mass);
        self.props[RUBBLE + i] =
            Prop { kind: PropKind::Rubble, b, hp: PropKind::Rubble.hp(), heading: 200 * i as i32, tip: 0, tipping: 0 };
        for dx in [-260, -90, 90, 260] {
            self.burst([x + dx, y, 40], 2, 0xB8B0A4);
            self.smoke([x + dx, y, 40]);
        }
        self.sound(Sfx::Collapse, x, y);
    }

    /// A pillar broke: it shakes first.
    pub(crate) fn pillar_cracks(&mut self, k: usize) {
        let at = self.props[k].b.at();
        self.ruins.shakes[k - PILLARS] = SHAKES;
        self.ruins.any = true;
        self.sound(Sfx::Creak, at[0], at[1]);
    }

    /// Fuel burns: the nearest take the most, and other barrels follow.
    fn fire_at(&mut self, at: [i32; 3]) {
        self.boom(at, FIRE);
        for k in 0..5 {
            let a = k * 819;
            self.smoke([at[0] + cos(a) * 120 / ONE, at[1] + sin(a) * 120 / ONE, at[2] + 30]);
        }
        self.burst(at, 5, 0xFFC040);
        let far = dist2(self.me.x() - at[0], self.me.y() - at[1]);
        if far < (FIRE * 5 / 8).pow(2) && self.me.z() < T {
            self.hurt_robot(1);
        }
        self.hurt_near(at, FIRE, 4);
    }

    /// A heavy droid fell: its wreck stays, a cover you can push.
    pub(crate) fn leave_wreck(&mut self, d: &Drone) {
        if !self.wrecks || !self.full || !matches!(d.kind, Foe::Ironclad | Foe::Tortoise | Foe::Hornet) {
            return;
        }
        let k = WRECKS + self.ruins.wreck;
        self.ruins.wreck = (self.ruins.wreck + 1) % (PROPS - WRECKS);
        let (r, tall, mass) = PropKind::Wreck.body();
        let mut b = Body::new(d.b.x(), d.b.y(), r, tall, mass);
        b.lift(d.b.z());
        b.v = d.b.v;
        self.props[k] = Prop {
            kind: PropKind::Wreck,
            b,
            hp: PropKind::Wreck.hp(),
            heading: d.heading,
            tip: d.kind as i32,
            tipping: 0,
        };
    }

    /// What went over the river's edge falls in and sinks.
    pub(crate) fn sink(&mut self) {
        let wet = |b: &Body| b.y() < -b.r / 2 && b.z() < 40;
        for k in 0..DRONES {
            let d = self.drones[k];
            if d.alive && wet(&d.b) {
                self.drones[k].alive = false;
                self.stats.drones_down += 1;
                self.score += d.kind.score() + 50;
                self.splash(&d.b);
            }
        }
        for k in 0..PROPS {
            let p = self.props[k];
            if p.kind != PropKind::Boat && p.b.z() > -100 && wet(&p.b) {
                self.props[k].hp = 0;
                self.props[k].tipping = 0;
                self.props[k].b.v = [0; 3];
                self.props[k].b.mass = FIXED;
                self.props[k].b.lift(-400);
                self.splash(&p.b);
            }
        }
    }

    fn splash(&mut self, b: &Body) {
        let at = [b.x(), b.y(), 10];
        self.burst(at, 9, 0xA8C8DC);
        self.sound(Sfx::Splash, at[0], at[1]);
    }
}
