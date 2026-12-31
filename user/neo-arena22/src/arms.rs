//! The five weapons (step 1640) and trying a new one.
//!
//! | | Weapon | How it works | What it costs |
//! | --- | --- | --- | --- |
//! | 1 | Gun | straight, helps you aim | heat |
//! | 2 | Wave | everything near you, on all sides | a wait |
//! | 3 | Scatter | five pellets, five tiles | six shells, one back at a time |
//! | 4 | Homing rockets | hold: up to three marks; let go: they fly | three rockets, slow to load |
//! | 5 | Beam | a steady light, goes through glass | heats fast |
//!
//! You start with the Gun. The Scatter comes after round 1, the rockets
//! and the Beam after round 2, the Wave is an upgrade. The rockets' burst
//! goes round a Tortoise's shield.
//!
//! Inspired by: the weapon slots of Doom (id Software, 1993), the second
//! fire of Unreal Tournament (Epic, 1999), Trex Warrior (Thalion, 1991).

use crate::*;

pub const ARMS: usize = 5;
pub const GUN: usize = 0;
pub const WAVE: usize = 1;
pub const SCATTER: usize = 2;
pub const ROCKETS: usize = 3;
pub const BEAM: usize = 4;

pub const SHELLS: i32 = 6;
pub const RACK: i32 = 3;
/// How long a try-out lasts.
pub const TRIAL: i32 = 5 * HZ as i32;
/// How far the Beam reaches.
const REACH: i32 = 14 * T;

/// Its name and what it is good for.
pub const TEXT: [[Pair; 2]; ARMS] = [
    [("Top", "Gun"), ("Puca pravo i pomaže pri nišanu.", "Shoots straight and helps you aim.")],
    [("Talas", "Wave"), ("Ruši sve oko tebe.", "Fells all around you.")],
    [
        ("Sačmara", "Scatter"),
        ("Pet kuglica, kratak domet. Dobra za Ose.", "Five pellets, short reach. Good for Wasps."),
    ],
    [("Navođene rakete", "Homing rockets"), ("Drži pa pusti: do tri mete.", "Hold, then let go: up to three marks.")],
    [("Zrak", "Beam"), ("Drži na meti. Prolazi kroz staklo.", "Keep it on the mark. It goes through glass.")],
];

/// The order of the wheel: by number, or from near to far.
const ORDER: [[usize; ARMS]; 2] = [[GUN, WAVE, SCATTER, ROCKETS, BEAM], [WAVE, SCATTER, GUN, BEAM, ROCKETS]];

/// The weapons in your hands.
#[derive(Clone, Copy, Debug)]
pub struct Arms {
    /// The left button's weapon.
    pub now: usize,
    /// The right button's: any of the five.
    pub right: usize,
    /// 0 the wheel and the keys, 1 only the wheel, 2 only the keys.
    pub by: u8,
    /// An empty weapon gives way to one that works.
    pub swap: bool,
    /// 0 by number, 1 from near to far.
    pub order: u8,
    /// A bit for each one you have, but the Wave (`Game::second`).
    pub have: u8,
    pub shells: i32,
    pub rockets: i32,
    /// Ticks to the next shell and the next rocket.
    load: [i32; 2],
    wait: [i32; 2],
    /// The Beam's heat, 0 to 200, and whether it is stopped.
    pub beam: i32,
    pub beam_hot: bool,
    /// Where the Beam ends now.
    pub light: Option<[i32; 3]>,
    held: i32,
    /// The droids marked for the rockets.
    pub locks: [u8; RACK as usize],
    pub n_locks: usize,
    /// Ticks the name of the weapon still shows.
    pub said: i32,
    /// Which of the new ones is tried next.
    tried: usize,
}

impl Arms {
    pub const NEW: Arms = Arms {
        now: GUN,
        right: WAVE,
        by: 0,
        swap: true,
        order: 0,
        have: 1,
        shells: SHELLS,
        rockets: RACK,
        load: [0; 2],
        wait: [0; 2],
        beam: 0,
        beam_hot: false,
        light: None,
        held: 0,
        locks: [0; RACK as usize],
        n_locks: 0,
        said: 0,
        tried: 0,
    };
    /// Full and cool, for round `n`.
    pub(crate) fn round(&mut self, n: u8) {
        let have = [1, 1 | 1 << SCATTER, 1 | 1 << SCATTER | 1 << ROCKETS | 1 << BEAM][n.clamp(1, 3) as usize - 1];
        *self = Arms {
            now: self.now,
            right: self.right,
            by: self.by,
            swap: self.swap,
            order: self.order,
            have,
            ..Arms::NEW
        };
    }
}

/// The weapons that are new after round `n`.
pub fn new_after(n: u8) -> &'static [usize] {
    match n {
        1 => &[SCATTER],
        2 => &[ROCKETS, BEAM],
        _ => &[],
    }
}

impl Game {
    pub fn has(&self, k: usize) -> bool {
        if k == WAVE {
            self.second
        } else {
            self.arms.have >> k & 1 != 0
        }
    }

    /// Whether it would fire now.
    pub fn ready(&self, k: usize) -> bool {
        self.has(k)
            && match k {
                GUN => !self.hot,
                WAVE => self.cool2 == 0,
                SCATTER => self.arms.shells > 0,
                ROCKETS => self.arms.rockets > 0,
                _ => !self.arms.beam_hot,
            }
    }

    /// The weapon `k` into the left hand.
    pub fn arm(&mut self, k: usize) {
        if k < ARMS && self.has(k) && self.arms.now != k {
            self.arms.now = k;
            self.arms.n_locks = 0;
            self.arms.held = 0;
            self.arms.said = HZ as i32;
            self.sound(Sfx::Swap, self.me.x(), self.me.y());
        }
    }

    /// One click of the wheel: the next one you have, that way.
    pub fn wheel(&mut self, way: i32) {
        if self.arms.by == 2 || !matches!(self.phase, Phase::Round(_) | Phase::Trial(_)) || self.paused {
            return;
        }
        let order = &ORDER[self.arms.order as usize % 2];
        let at = order.iter().position(|&k| k == self.arms.now).unwrap_or(0) as i32;
        let next = (1..ARMS as i32)
            .map(|d| order[(at + d * way.signum()).rem_euclid(ARMS as i32) as usize])
            .find(|&k| self.has(k));
        if let Some(k) = next {
            self.arm(k);
        }
    }

    pub(crate) fn fire(&mut self, i: Input) {
        if (1..=ARMS as u8).contains(&i.arm) {
            self.arm(i.arm as usize - 1);
        }
        self.arms.said = (self.arms.said - 1).max(0);
        self.arms.light = None;
        for k in 0..ARMS {
            let held = self.has(k) && ((i.fire && k == self.arms.now) || (i.fire2 && k == self.arms.right));
            match k {
                GUN => self.gun(held),
                WAVE => self.wave(held),
                SCATTER => self.scatter(held),
                ROCKETS => self.rockets(held),
                _ => self.beam(held),
            }
        }
        // Empty: the next one that works, the Gun first.
        let now = self.arms.now;
        if self.arms.swap && i.fire && !self.ready(now) && now != WAVE {
            if let Some(k) = [GUN, SCATTER, BEAM, ROCKETS].into_iter().find(|&k| self.ready(k)) {
                self.arm(k);
            }
        }
    }

    /// Where the shots start, and the way to where you look or to the
    /// droid by the crosshair, for a shot `fast` units a tick.
    pub(crate) fn aim(&self, fast: i32) -> ([i32; 3], [i32; 3]) {
        let me = self.me.at();
        let (c, s) = (cos(self.heading), sin(self.heading));
        let from = [me[0] + c * 60 / ONE, me[1] + s * 60 / ONE, me[2] + GUN_Z];
        let to = match self.target() {
            Some(k) => {
                let d = &self.drones[k];
                let far = isqrt(dist2(d.b.x() - from[0], d.b.y() - from[1]) as u32) as i32;
                // Where it will be when the shot is there.
                let on = |v: i32| v * (far / fast) >> FINE;
                [
                    d.b.x() + on(d.b.v[0]) - from[0],
                    d.b.y() + on(d.b.v[1]) - from[1],
                    d.b.z() + d.kind.middle() - from[2],
                ]
            }
            None => [c, s, self.pitch * ONE / FOCAL],
        };
        (from, to)
    }

    /// Loads: one back every `wait` ticks, faster with the Loader.
    fn reload(&mut self, k: usize, wait: i32, full: i32) {
        let quick = (wait * (4 - self.level(boosts::LOADER).min(3)) / 4).max(1);
        let a = &mut self.arms;
        a.wait[k] = (a.wait[k] - 1).max(0);
        let have = if k == 0 { &mut a.shells } else { &mut a.rockets };
        if *have >= full {
            a.load[k] = 0;
            return;
        }
        a.load[k] += 1;
        if a.load[k] >= quick {
            a.load[k] = 0;
            *have += 1;
            self.sound(Sfx::Shells, self.me.x(), self.me.y());
        }
    }

    fn scatter(&mut self, held: bool) {
        self.reload(0, 50, SHELLS);
        if !held || self.arms.wait[0] > 0 {
            return;
        }
        let (x, y) = (self.me.x(), self.me.y());
        self.arms.wait[0] = 24;
        if self.arms.shells == 0 {
            self.sound(Sfx::Click, x, y);
            return;
        }
        self.arms.shells -= 1;
        let (from, to) = self.aim(96);
        let to = long(to, 96);
        for k in -2..=2 {
            // Five and a half degrees between two pellets.
            let a = k * 62;
            let v = [(to[0] * cos(a) - to[1] * sin(a)) / ONE, (to[0] * sin(a) + to[1] * cos(a)) / ONE, to[2] + k % 2];
            self.shoot(from, v, Shot::Pellet);
        }
        self.stats.shots += 1;
        self.sound(Sfx::Scatter, x, y);
        // It kicks.
        let (c, s) = (cos(self.heading), sin(self.heading));
        self.me.throw((-c, -s), 2400, 0);
    }

    fn rockets(&mut self, held: bool) {
        self.reload(1, 170, RACK);
        // Whoever is gone is no mark.
        let mut n = 0;
        for i in 0..self.arms.n_locks {
            let k = self.arms.locks[i];
            if self.drones[k as usize].here() {
                self.arms.locks[n] = k;
                n += 1;
            }
        }
        self.arms.n_locks = n;
        let (x, y) = (self.me.x(), self.me.y());
        if held {
            if self.arms.rockets == 0 {
                if self.arms.held % 30 == 0 {
                    self.sound(Sfx::Click, x, y);
                }
                self.arms.held += 1;
                return;
            }
            self.arms.held += 1;
            let every = (18 - 4 * self.level(boosts::LOADER)).max(8);
            if self.arms.held % every == 0 && (n as i32) < self.arms.rockets {
                let near = |d: &Drone| dist2(d.b.x() - x, d.b.y() - y);
                let next = (0..DRONES)
                    .filter(|&k| {
                        let d = &self.drones[k];
                        d.here()
                            && !self.arms.locks[..n].contains(&(k as u8))
                            && near(d) < (15 * T).pow(2)
                            && turn_to(self.heading, heading(d.b.x() - x, d.b.y() - y)).abs() < 380
                    })
                    .min_by_key(|&k| near(&self.drones[k]));
                if let Some(k) = next {
                    self.arms.locks[n] = k as u8;
                    self.arms.n_locks += 1;
                    self.sound(Sfx::Mark, x, y);
                }
            }
        } else if self.arms.held > 0 {
            // Let go: each to its mark; without one, one straight on.
            self.arms.held = 0;
            self.arms.n_locks = 0;
            let many = n.max(1).min(self.arms.rockets.max(0) as usize);
            for i in 0..many {
                let (from, to) = self.aim(HOMER);
                // Side by side, and up a little.
                let (c, s) = (cos(self.heading), sin(self.heading));
                let side = (i as i32 * 2 + 1 - many as i32) * 26;
                let from = [from[0] - s * side / ONE, from[1] + c * side / ONE, from[2] + 10];
                if let Some(b) = self.shoot(from, long(to, HOMER), Shot::Homer) {
                    self.bolts[b].mark = if i < n { self.arms.locks[i] } else { NOBODY };
                    self.arms.rockets -= 1;
                }
            }
            if many > 0 {
                self.stats.shots += many as u32;
                self.sound(Sfx::Away, x, y);
            }
        }
    }

    /// One of your rockets steers to its mark.
    pub(crate) fn home(&self, b: &mut Bolt) {
        let Some(d) = self.drones.get(b.mark as usize).filter(|d| d.here()) else { return };
        let (dx, dy) = (d.b.x() - b.at[0], d.b.y() - b.at[1]);
        b.heading += turn_to(b.heading, heading(dx, dy)).clamp(-110, 110);
        let far = isqrt(dist2(dx, dy) as u32) as i32;
        let up = (d.b.z() + d.kind.middle() - b.at[2]) * HOMER / far.max(HOMER);
        b.v = [cos(b.heading) * HOMER / ONE, sin(b.heading) * HOMER / ONE, up.clamp(-30, 30)];
    }

    /// Your rocket bursts: the blast hurts what is near, shield or not.
    pub(crate) fn burst_at(&mut self, at: [i32; 3]) {
        self.boom(at, T * 3 / 2);
        for k in 0..DRONES {
            let d = self.drones[k];
            let z = d.b.z() + d.kind.middle() - at[2];
            if d.here() && z.abs() < T && dist2(d.b.x() - at[0], d.b.y() - at[1]) < (T * 5 / 4).pow(2) {
                self.hit_drone(k, 2);
            }
        }
        for k in 0..self.props.len() {
            let p = self.props[k];
            if p.hp > 0 && dist2(p.b.x() - at[0], p.b.y() - at[1]) < (T * 5 / 4).pow(2) {
                self.hit_prop(k, 2);
            }
        }
    }

    fn beam(&mut self, held: bool) {
        let more = if self.ticks % 5 == 0 { self.level(boosts::COOLING) } else { 0 };
        self.arms.beam = (self.arms.beam - 1 - more).max(0);
        let me = self.me.at();
        if self.arms.beam_hot && self.arms.beam < COOL * 2 {
            self.arms.beam_hot = false;
            self.sound(Sfx::Ready, me[0], me[1]);
        }
        if !held {
            return;
        }
        if self.arms.beam_hot {
            if self.ticks % 20 == 0 {
                self.sound(Sfx::Click, me[0], me[1]);
            }
            return;
        }
        self.arms.beam += 4;
        if self.arms.beam >= 200 {
            self.arms.beam = 200;
            self.arms.beam_hot = true;
            self.sound(Sfx::Steam, me[0], me[1]);
            return;
        }
        if self.ticks % 12 == 0 {
            self.sound(Sfx::Ray, me[0], me[1]);
        }
        let (from, to) = self.aim(REACH);
        const STEP: i32 = 28;
        let v = long(to, STEP);
        let mut at = from;
        for _ in 0..REACH / STEP {
            for i in 0..3 {
                at[i] += v[i];
            }
            let [x, y, z] = at;
            if z < 0 {
                break;
            }
            if let Some(stop) = self.wall_stops(at) {
                if let Some(wall) = stop.filter(|_| self.ticks % 18 == 0) {
                    self.hit_wall(wall, 1, at);
                }
                break;
            }
            let into = |c: &Body, more: i32| {
                z >= c.z() - more && z <= c.z() + c.tall + more && dist2(c.x() - x, c.y() - y) < (c.r + more).pow(2)
            };
            if let Some(d) = (0..DRONES).find(|&d| self.drones[d].here() && into(&self.drones[d].b, 10)) {
                if self.drones[d].shielded(v) {
                    if self.ticks % 12 == 0 {
                        self.burst(at, 1, 0xA0E0F0);
                        self.sound(Sfx::Plink, x, y);
                    }
                } else if self.ticks % 9 == 0 {
                    self.hit_drone(d, 1);
                }
                break;
            }
            // Mines and rockets in its way burst.
            if let Some(r) = (0..BOLTS).find(|&r| {
                let o = &self.bolts[r];
                o.life > 0
                    && matches!(o.kind, Shot::Rocket | Shot::Trap)
                    && dist2(o.at[0] - x, o.at[1] - y) < 60 * 60
                    && (o.at[2] - z).abs() < if o.kind == Shot::Trap { 150 } else { 70 }
            }) {
                self.bolts[r].life = 0;
                self.score += 50;
                self.boom(self.bolts[r].at, T);
                break;
            }
            let block = |p: &Prop| p.hp > 0 && p.kind != PropKind::Glass && into(&p.b, 0);
            if let Some(p) = self.props.iter().position(block) {
                if self.ticks % 18 == 0 {
                    self.hit_prop(p, 1);
                }
                break;
            }
        }
        self.arms.light = Some(at);
    }

    /// Five seconds with a new weapon, on the upgrade screen. The arena,
    /// the day's counts and your robot are as they were after it.
    pub(crate) fn try_arm(&mut self, n: u8) {
        let new = new_after(n);
        if new.is_empty() || self.wait > 0 {
            return;
        }
        let k = new[self.arms.tried % new.len()];
        let tried = self.arms.tried + 1;
        self.kept = Kept {
            props: self.props,
            ruins: self.ruins,
            stats: self.stats,
            score: self.score,
            awards: self.awards,
            hp: self.hp,
            arms: Arms { tried, ..self.arms },
            pick: self.pick,
        };
        self.place();
        self.arms.round(3);
        self.arms.now = k;
        self.heat = 0;
        self.hot = false;
        self.bolts = [Bolt::default(); BOLTS];
        self.drones = [Drone::default(); DRONES];
        // Three that only stand there.
        for (i, (kind, x, y)) in
            [(Foe::Wasp, 12, 14), (Foe::Tortoise, 14, 13), (Foe::Ironclad, 16, 14)].into_iter().enumerate()
        {
            let (r, tall, mass, hp) = kind.body();
            let mut b = Body::new(x * T, y * T, r, tall, mass);
            b.lift(kind.hover());
            self.drones[i] = Drone { kind, b, hp, heading: 1024, alive: true, ..Drone::default() };
        }
        // Nothing stands before them.
        for p in &mut self.props {
            if (11 * T..17 * T).contains(&p.b.x()) && p.b.y() > 11 * T {
                p.hp = 0;
                p.b.r = 0;
            }
        }
        self.trial = TRIAL;
        self.note = Some(TEXT[k][1]);
        self.note_ticks = TRIAL;
        self.arms.said = TRIAL;
        self.phase = Phase::Trial(n);
    }

    pub(crate) fn end_trial(&mut self, n: u8) {
        let k = self.kept;
        self.trial = 0;
        self.props = k.props;
        self.ruins = k.ruins;
        self.stats = k.stats;
        self.score = k.score;
        self.awards = k.awards;
        self.hp = k.hp;
        self.arms = k.arms;
        self.pick = k.pick;
        self.note = None;
        self.bolts = [Bolt::default(); BOLTS];
        self.debris = [Debris::default(); DEBRIS];
        self.drones = [Drone::default(); DRONES];
        self.phase = Phase::Upgrade(n);
        self.wait = boosts::FIRST_WAIT;
    }
}

/// How fast your rockets fly, and a rocket without a mark.
const HOMER: i32 = 42;
const NOBODY: u8 = 255;

/// What a try-out gives back.
#[derive(Clone, Copy)]
pub(crate) struct Kept {
    pub props: [Prop; PROPS],
    pub ruins: Ruins,
    pub stats: Stats,
    pub score: u32,
    pub awards: u32,
    pub hp: i32,
    pub arms: Arms,
    pub pick: usize,
}

impl Kept {
    pub(crate) const NONE: Kept = Kept {
        props: [NO_PROP; PROPS],
        ruins: Ruins::NONE,
        stats: Stats {
            hints: 0,
            hit_this_round: false,
            clean_rounds: 0,
            tries: [0; 3],
            upgrades: 0,
            drones_down: 0,
            props_broken: 0,
            day_done: false,
            shots: 0,
            pad_only_win: false,
        },
        score: 0,
        awards: 0,
        hp: 0,
        arms: Arms::NEW,
        pick: 0,
    };
}
