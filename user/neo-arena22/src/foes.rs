//! Who comes to the arena and how each droid thinks (step 1639): seven
//! kinds, and a small table that says which of them a round brings.
//!
//! - **Bumblebee** rams you; **Hornet** flies round you and sends rockets;
//!   **Ironclad** is slow, tough and shoots straight.
//! - **Wasp**: small and fast, five at a time, circles you and dives.
//! - **Tortoise**: a shield in front. Only from the side, from behind, by
//!   the wave, a landing or the spikes does anything reach it; it turns
//!   slowly, so drive round it.
//! - **Mole**: goes under the floor. Cracks and a rumble show where it
//!   comes up; whoever stands there is thrown.
//! - **Spider**: walks on the walls and throws mines on the floor. A mine
//!   blinks, and can be shot.
//!
//! Inspired by: Trex Warrior (Thalion, 1991), Robotron: 2084 (Williams,
//! 1982), the monster roster of Doom (id Software, 1993).

use crate::*;

/// The droids.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Foe {
    #[default]
    Bumblebee,
    Hornet,
    Ironclad,
    Wasp,
    Tortoise,
    Mole,
    Spider,
}

pub const FOES: usize = 7;

/// A round of the day: how many of each kind, in the order of `Foe::ALL`.
/// Every round brings something new.
const ROUNDS: [[u8; FOES]; 3] = [[2, 0, 0, 5, 0, 0, 0], [2, 2, 0, 0, 1, 1, 0], [2, 1, 2, 0, 1, 1, 2]];

/// How deep a Mole is when nothing of it is seen.
pub const UNDER: i32 = 170;
/// Ticks between the first crack and the Mole.
const CRACKS: i32 = 45;
/// How high the Spiders walk.
const CLIMB: i32 = 110;

impl Foe {
    pub const ALL: [Foe; FOES] =
        [Foe::Bumblebee, Foe::Hornet, Foe::Ironclad, Foe::Wasp, Foe::Tortoise, Foe::Mole, Foe::Spider];

    pub fn name(self) -> Pair {
        match self {
            Foe::Bumblebee => ("Bumbar", "Bumblebee"),
            Foe::Hornet => ("Stršljen", "Hornet"),
            Foe::Ironclad => ("Oklopnik", "Ironclad"),
            Foe::Wasp => ("Osa", "Wasp"),
            Foe::Tortoise => ("Kornjača", "Tortoise"),
            Foe::Mole => ("Krtica", "Mole"),
            Foe::Spider => ("Pauk", "Spider"),
        }
    }

    /// The card shown the first time it is seen.
    pub fn card(self) -> Pair {
        match self {
            Foe::Bumblebee => ("Udara te telom. Skloni se u stranu.", "It rams you. Step aside."),
            Foe::Hornet => ("Leti i šalje rakete. Obori ih.", "It flies and sends rockets. Shoot them."),
            Foe::Ironclad => ("Spor je, a trpi tri pogotka.", "It is slow and takes three hits."),
            Foe::Wasp => ("Dolazi u roju. Jedan pogodak je dosta.", "It comes in a swarm. One hit is enough."),
            Foe::Tortoise => ("Štit joj je napred. Gađaj je otpozadi.", "Its shield is in front. Hit it from behind."),
            Foe::Mole => ("Gde pod puca, tu izlazi. Skloni se.", "Where the floor cracks, it comes up. Move."),
            Foe::Spider => {
                ("Hoda po zidu i baca mine. Pucaj i u mine.", "It walks on walls and throws mines. Shoot them.")
            }
        }
    }

    /// The letter of the options' word `droids:`.
    pub fn letter(self) -> char {
        ['b', 'h', 'i', 'w', 't', 'm', 's'][self as usize]
    }

    /// By its name in either language, also without the marks.
    pub fn parse(w: &str) -> Option<Foe> {
        const PLAIN: [&str; FOES] = ["bumbar", "strsljen", "oklopnik", "osa", "kornjaca", "krtica", "pauk"];
        Foe::ALL.into_iter().find(|f| {
            let (sr, en) = f.name();
            en.eq_ignore_ascii_case(w) || sr.eq_ignore_ascii_case(w) || PLAIN[*f as usize].eq_ignore_ascii_case(w)
        })
    }

    /// The height of its middle.
    pub fn middle(self) -> i32 {
        [90, 90, 80, 45, 85, 75, 40][self as usize]
    }
    pub(crate) fn score(self) -> u32 {
        [100, 250, 400, 60, 350, 300, 300][self as usize]
    }
    /// Radius, height, weight, hits.
    pub fn body(self) -> (i32, i32, i32, i32) {
        match self {
            Foe::Bumblebee => (62, 150, 10, 1),
            Foe::Hornet => (80, 180, 12, 1),
            Foe::Ironclad => (130, 170, 70, 3),
            Foe::Wasp => (44, 90, 4, 1),
            Foe::Tortoise => (118, 170, 80, 3),
            Foe::Mole => (85, 150, 50, 2),
            Foe::Spider => (70, 80, 8, 2),
        }
    }
    /// How high it flies, 0 when it does not.
    pub fn hover(self) -> i32 {
        match self {
            Foe::Hornet => 300,
            Foe::Wasp => 85,
            _ => 0,
        }
    }
    /// Its engine or steps, what it says half a second before, its end.
    pub(crate) fn sounds(self) -> (Sfx, Option<Sfx>, Sfx) {
        match self {
            Foe::Bumblebee => (Sfx::Bee, None, Sfx::BeeDown),
            Foe::Hornet => (Sfx::Rotor, Some(Sfx::Lock), Sfx::RotorDown),
            Foe::Ironclad => (Sfx::Tracks, Some(Sfx::Charge), Sfx::TracksDown),
            Foe::Wasp => (Sfx::Swarm, None, Sfx::SwarmDown),
            Foe::Tortoise => (Sfx::Shell, Some(Sfx::Load), Sfx::ShellDown),
            Foe::Mole => (Sfx::Dig, None, Sfx::DigDown),
            Foe::Spider => (Sfx::Skitter, None, Sfx::SkitterDown),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Drone {
    pub kind: Foe,
    pub b: Body,
    pub hp: i32,
    pub heading: i32,
    pub reload: i32,
    pub alive: bool,
    /// Thrown or rammed: it does not steer for so long.
    pub stun: i32,
    /// The Mole: how far it is under the floor.
    pub deep: i32,
    /// What it does next: ticks to the dive, the way along the wall, how
    /// long the Mole stays up (or, under 0, how long it has been down).
    pub plan: i32,
}

impl Drone {
    /// It can be seen, touched and hit.
    pub fn here(&self) -> bool {
        self.alive && self.deep < 60
    }
    /// It cannot hold itself: thrown over the river's edge, it falls in.
    pub(crate) fn wet(&self) -> bool {
        self.stun > 0 || self.b.y() < self.b.r - 1
    }
    /// The floor cracks over it: it is about to come up.
    pub fn cracks(&self) -> bool {
        self.kind == Foe::Mole && self.deep == UNDER && self.reload > 0
    }
    /// A shot that flies along `v` meets the shield.
    pub(crate) fn shielded(&self, v: [i32; 3]) -> bool {
        self.kind == Foe::Tortoise && self.stun == 0 && turn_to(self.heading, heading(-v[0], -v[1])).abs() < 740
    }
}

/// How many of each kind round `n` brings; `amount` 0 fewer, 1 usual, 2
/// more; `out`: a bit for every kind that stays at home.
pub fn round(n: u8, amount: u8, out: u8, hard: bool) -> [usize; FOES] {
    let mut r = [0; FOES];
    for (k, to) in r.iter_mut().enumerate() {
        let usual = ROUNDS[(n.clamp(1, 3) - 1) as usize][k] as usize;
        if out >> k & 1 == 0 {
            *to = match amount {
                0 => usual.div_ceil(2),
                1 => usual,
                _ => usual + usual.div_ceil(2),
            };
        }
    }
    let first = (0..FOES).find(|&k| out >> k & 1 == 0).unwrap_or(0);
    if r.iter().all(|&n| n == 0) {
        // Everyone of this round stays at home: others come.
        r[first] = 2 + amount.min(2) as usize;
    }
    if hard {
        r[first] += 2;
    }
    r
}

impl Game {
    /// The droids of round `n`, from the far half, left and right.
    pub(crate) fn send(&mut self, n: u8) {
        self.drones = [Drone::default(); DRONES];
        let mut i = 0;
        // The heavy ones first: they stand at the far end.
        for (k, &many) in round(n, self.amount, self.stay, self.hard).iter().enumerate().rev() {
            let kind = Foe::ALL[k];
            for _ in 0..many {
                if i == DRONES {
                    return;
                }
                let x = if i % 2 == 0 { 2 * T } else { (COLS - 2) * T } + self.rng.below(3) as i32 * T;
                let y = 2 * T + self.rng.below(8) as i32 * T;
                let (r, tall, mass, hp) = kind.body();
                let mut b = Body::new(x.min((COLS - 1) * T), y, r, tall, mass);
                b.lift(kind.hover());
                // A Wasp falls after one hit on every level.
                let hp = hp + i32::from(self.hard && kind != Foe::Wasp);
                let reload = 100 + self.rng.below(90) as i32;
                let mut d = Drone { kind, b, hp, heading: 1024, reload, alive: true, ..Drone::default() };
                match kind {
                    Foe::Mole => (d.deep, d.plan, d.reload) = (UNDER, -1, 0),
                    Foe::Wasp => d.plan = 90 + 45 * (i as i32 % 5),
                    Foe::Spider => d.plan = if i % 2 == 0 { 1 } else { -1 },
                    _ => {}
                }
                self.drones[i] = d;
                i += 1;
            }
        }
    }

    pub(crate) fn move_drones(&mut self) {
        for k in 0..DRONES {
            if !self.drones[k].alive {
                continue;
            }
            if self.drones[k].kind != Foe::Mole {
                let (x, y) = (self.drones[k].b.x(), self.drones[k].b.y());
                self.drones[k].b.ground = self.floor_at(x, y);
            }
            match self.drones[k].kind {
                Foe::Mole => self.move_mole(k),
                Foe::Spider => self.move_spider(k),
                _ => self.move_droid(k),
            }
        }
        self.meet_new();
    }

    /// Those that steer over the floor or fly.
    fn move_droid(&mut self, k: usize) {
        let me = self.me.at();
        let mut d = self.drones[k];
        let (dx, dy) = (me[0] - d.b.x(), me[1] - d.b.y());
        let to = heading(dx, dy);
        let far = isqrt(dist2(dx, dy) as u32) as i32;
        // Which way each goes round you.
        let round = if k % 2 == 0 { 1 } else { -1 };
        let circle = |near: i32, wide: i32| {
            round
                * if far < near {
                    1700
                } else if far > wide {
                    300
                } else {
                    1024
                }
        };
        let weave = sin((self.ticks as i32 * 40 + k as i32 * 700) & 4095) * 500 / ONE;
        let (way, speed, turn) = match d.kind {
            // Straight at you, weaving.
            Foe::Bumblebee => (to + if far > 2 * T { weave } else { 0 }, if self.hard { 17 } else { 13 }, 60),
            // Round you, five to eight tiles away.
            Foe::Hornet => (to + circle(5 * T, 8 * T), 11, 40),
            Foe::Ironclad => (to, if far > 4 * T { 6 } else { 0 }, 14),
            // It never stops; the turn is slow enough to drive round it.
            Foe::Tortoise => (to, if far > 3 * T { 6 } else { 2 }, if self.hard { 8 } else { 6 }),
            // The swarm circles close, and each dives in its turn.
            _ => {
                d.plan -= 1;
                if d.plan < -45 {
                    d.plan = 150 + (k as i32 % 5) * 30;
                }
                if d.plan < 0 {
                    (to, 21, 90)
                } else {
                    (to + circle(2 * T, 3 * T) + weave / 2, 18, 80)
                }
            }
        };
        if d.stun > 0 {
            d.stun -= 1;
        } else {
            d.heading += turn_to(d.heading, way).clamp(-turn, turn);
            d.heading &= neo_3dgui::TURN - 1;
            d.steer(speed);
        }
        let hover = d.kind.hover();
        if hover > 0 && !(d.kind == Foe::Wasp && d.stun > 0) {
            // It holds its height on its wings.
            d.hold(hover + sin((self.ticks as i32 * 30 + k as i32 * 900) & 4095) * 30 / ONE);
        }
        if d.b.go(self.ruins.room(&d.b, d.wet()), 8) > 40 {
            // Off the wall: it looks for another way.
            d.heading = (d.heading + 1500) & (neo_3dgui::TURN - 1);
        }
        d.reload -= 1;
        let (_, warning, _) = d.kind.sounds();
        if let Some(w) = warning.filter(|_| far < 14 * T) {
            // It tells you half a second before (step 1645).
            if d.reload == 24 {
                self.sound(w, d.b.x(), d.b.y());
            }
            let from = [d.b.x(), d.b.y(), d.b.z() + d.kind.middle()];
            let at = [me[0] - from[0], me[1] - from[1], me[2] + 90 - from[2]];
            let faces = turn_to(d.heading, to).abs() < 100;
            if d.reload <= 0 && (faces || d.kind == Foe::Hornet) {
                let (wait, hard, shot, fast, s) = match d.kind {
                    Foe::Hornet => (190, 130, Shot::Rocket, 17, Sfx::Launch),
                    Foe::Tortoise => (170, 120, Shot::Droid, 34, Sfx::ShellShot),
                    _ => (110, 70, Shot::Droid, 44, Sfx::Cannon),
                };
                d.reload = if self.hard { hard } else { wait };
                let _ = self.shoot(from, long(at, fast), shot);
                self.sound(s, from[0], from[1]);
            }
        }
        self.drones[k] = d;
    }

    /// Down, under you, cracks, up.
    fn move_mole(&mut self, k: usize) {
        let mut d = self.drones[k];
        let (dx, dy) = (self.me.x() - d.b.x(), self.me.y() - d.b.y());
        let far = isqrt(dist2(dx, dy) as u32) as i32;
        d.heading += turn_to(d.heading, heading(dx, dy)).clamp(-40, 40);
        d.heading &= neo_3dgui::TURN - 1;
        d.stun = (d.stun - 1).max(0);
        if d.plan > 0 {
            // Up: it shakes off the earth, and can be hit.
            d.deep = (d.deep - 17).max(0);
            d.plan -= 1;
            d.b.go(self.ruins.room(&d.b, d.wet()), 4);
            d.b.rub(12);
            if d.plan == 0 && !d.b.on_floor() {
                d.plan = 1;
            }
        } else if d.deep < UNDER {
            d.deep = (d.deep + 6).min(UNDER);
            d.plan = -1;
            d.reload = 0;
        } else if d.reload > 0 {
            // The floor cracks.
            d.reload -= 1;
            if d.reload % 6 == 0 {
                self.smoke([d.b.x(), d.b.y(), 8]);
            }
            if d.reload == 0 {
                d.plan = if self.hard { 90 } else { 130 };
                d.b.v = [0; 3];
                let at = d.b.at();
                self.sound(Sfx::Burst, at[0], at[1]);
                self.burst([at[0], at[1], 20], 8, 0x7A6A58);
                if far < T * 5 / 4 && self.me.z() < 60 {
                    self.hurt_robot(1);
                    self.me.throw((dx, dy), 2600, 5200);
                }
            }
        } else {
            d.plan -= 1;
            d.steer(if self.hard { 17 } else { 14 });
            d.b.go(self.ruins.room(&d.b, d.wet()), 0);
            if far < T || d.plan < -300 {
                d.reload = CRACKS;
                d.b.v = [0; 3];
                self.sound(Sfx::Rumble, d.b.x(), d.b.y());
            }
        }
        self.drones[k] = d;
    }

    /// To the nearest wall, up it, and along it; from there the mines.
    fn move_spider(&mut self, k: usize) {
        let mut d = self.drones[k];
        let me = self.me.at();
        if d.stun > 0 {
            d.stun -= 1;
            d.b.go(self.ruins.room(&d.b, d.wet()), 6);
            d.b.rub(13);
            self.drones[k] = d;
            return;
        }
        let (wall, gap) = d.wall();
        let up = gap < 30;
        let mut holds = true;
        if up {
            // Along the wall, and back before the corner and away from you.
            let (x, y) = (d.b.x(), d.b.y());
            let (along, end, you) = if wall[0] != 0 { (y, ROWS * T, me[1]) } else { (x, COLS * T, me[0]) };
            if along < 3 * T {
                d.plan = 1;
            } else if along > end - 3 * T / 2 {
                d.plan = -1;
            } else if (along - you).abs() > 9 * T {
                d.plan = (you - along).signum();
            }
            // Where the wall is gone it has to walk on the floor.
            let to =
                |by: i32| if wall[0] != 0 { [x - wall[0] * 200, y + by, 0] } else { [x + by, y - wall[1] * 200, 0] };
            let gone = |g: &Game, by: i32| ruin::behind(to(by)).is_some_and(|w| g.ruins.wall(w.0) == ruin::Wall::Gone);
            holds = !gone(self, 0);
            if holds && gone(self, d.plan * 90) {
                d.plan = -d.plan;
            }
            let way = if wall[0] != 0 { [0, d.plan] } else { [d.plan, 0] };
            d.heading = heading(way[0] * 64, way[1] * 64);
            // On eight legs: quick, a stop, quick.
            d.steer(if (self.ticks as i32 + k as i32 * 31) % 90 < 60 { 12 } else { 0 });
            // It holds on to the wall.
            d.b.v[usize::from(wall[0] == 0)] -= (wall[0] + wall[1]) * 20;
            if holds {
                d.hold(CLIMB);
            }
        } else {
            let to = heading(-wall[0] * 64, -wall[1] * 64);
            d.heading += turn_to(d.heading, to).clamp(-60, 60);
            d.heading &= neo_3dgui::TURN - 1;
            d.steer(14);
        }
        d.b.go(self.ruins.room(&d.b, d.wet()), 0);
        d.reload -= 1;
        let (dx, dy) = (me[0] - d.b.x(), me[1] - d.b.y());
        let far = isqrt(dist2(dx, dy) as u32) as i32;
        let traps = self.bolts.iter().filter(|b| b.life > 0 && b.kind == Shot::Trap).count();
        if up && holds && d.reload <= 0 && far < 16 * T && traps < 6 {
            d.reload = if self.hard { 130 } else { 200 };
            // Short of where you are, forty ticks in the air.
            let part = (far - T * 5 / 4).clamp(T, 6 * T);
            let z = d.b.z() + 40;
            let v = [dx * part / far.max(1) / 40, dy * part / far.max(1) / 40, 20 - z / 40];
            let _ = self.shoot([d.b.x() + wall[0] * 40, d.b.y() + wall[1] * 40, z], v, Shot::Trap);
            self.sound(Sfx::Drop, d.b.x(), d.b.y());
        }
        self.drones[k] = d;
    }

    /// The card of a kind you see for the first time.
    fn meet_new(&mut self) {
        self.card_ticks = (self.card_ticks - 1).max(0);
        if self.card_ticks > 0 || self.phase == Phase::Attract || self.trial > 0 {
            return;
        }
        let (x, y) = (self.me.x(), self.me.y());
        let seen = self.drones.iter().find(|d| {
            d.alive
                && self.met >> d.kind as u32 & 1 == 0
                && (d.here() || d.cracks())
                && dist2(d.b.x() - x, d.b.y() - y) < (12 * T).pow(2)
                && turn_to(self.heading, heading(d.b.x() - x, d.b.y() - y)).abs() < 460
        });
        if let Some(kind) = seen.map(|d| d.kind) {
            self.met |= 1 << kind as u32;
            self.card = kind;
            self.card_ticks = 4 * HZ as i32;
        }
    }

    /// A mine flies, lies, blinks and waits; whether it is over.
    pub(crate) fn trap(&mut self, b: &mut Bolt) -> bool {
        if b.at[2] > 8 || b.v[2] > 0 {
            for i in 0..3 {
                b.at[i] += b.v[i];
            }
            b.v[2] -= 1;
            b.at[0] = b.at[0].clamp(40, COLS * T - 40);
            b.at[1] = b.at[1].clamp(40, ROWS * T - 40);
            if b.at[2] <= 8 {
                b.at[2] = 8;
                b.v = [0; 3];
            }
            return false;
        }
        let far = dist2(self.me.x() - b.at[0], self.me.y() - b.at[1]);
        if b.life % 50 == 0 && far < (6 * T).pow(2) {
            self.sound(Sfx::Beep, b.at[0], b.at[1]);
        }
        if far < 125 * 125 && self.me.z() < 60 {
            self.hurt_robot(1);
            self.boom(b.at, T * 3 / 2);
            return true;
        }
        false
    }
}

impl Drone {
    /// Towards `speed` along its heading, a tenth of the way each tick.
    fn steer(&mut self, speed: i32) {
        let go = [cos(self.heading) * speed / (ONE >> FINE), sin(self.heading) * speed / (ONE >> FINE)];
        for (v, go) in self.b.v.iter_mut().zip(go) {
            *v += (go - *v) / 10;
        }
    }
    /// Towards the height `z`, against its weight.
    pub(crate) fn hold(&mut self, z: i32) {
        self.b.v[2] += ((z - self.b.z()) / 2).clamp(-20, 20) + 10 - self.b.v[2] / 6;
    }
    /// The nearest wall it can walk on: which way it looks into the arena
    /// and how far it is. The river's wall is too low.
    pub fn wall(&self) -> ([i32; 2], i32) {
        let (x, y, r) = (self.b.x(), self.b.y(), self.b.r);
        let walls = [([1, 0], x - r), ([-1, 0], COLS * T - x - r), ([0, -1], ROWS * T - y - r)];
        walls.into_iter().min_by_key(|w| w.1).unwrap_or(walls[0])
    }
}
