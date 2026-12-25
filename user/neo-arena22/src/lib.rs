//! Arena 22: Day One (step 1378, docs/ACHIEVEMENTS.md section 6): the
//! rules and the drawing of the first Neo game, kept apart from the
//! window so they can be tested on any computer and run without a screen
//! (`ARENA22 SIM` in Neo DOS, the tests below).
//!
//! **Belgrade Waterfront, 2126.** You drive a small fighting robot on the
//! promenade by the Sava, through three rounds against drones, pick one
//! upgrade between rounds (armour, a second weapon or speed), and the day
//! ends with a short story card. The barriers, lamps, kiosks, containers,
//! the glass of the promenade and the boats at the pier can all be
//! destroyed during the fight: each has three looks (whole, damaged,
//! broken) and throws debris; the arena is whole again at the start of
//! each day. Our own game, art and text, **inspired by** Trex Warrior:
//! 22nd Century Gladiator (Thalion, Amiga and Atari ST, 1991) and the
//! destructible scenery of Rampage (Bally Midway, arcade, 1986); nothing
//! is taken from them, and no real brand or logo appears.
//!
//! **As a system test** it draws an isometric scene with depth sorting,
//! up to 60 moving objects and many changing sprites every frame, the
//! first user of the 2.5D drawing that `neo-25dgui.library` (step 796)
//! grows from. Its awards are the ten of `neo_trophy::DAY_ONE`.
//!
//! Keys: arrows or W A S D move, Space fires, Ctrl (or X) the second
//! weapon, H a hint from Dijana, Esc or P pauses, J switches the
//! language. **Nothing is on Z or Y**, so the Serbian and the US
//! keyboards play the same.

#![cfg_attr(not(test), no_std)]

pub use neo_25dgui::Paint;
use neo_25dgui::{Depth, Iso, Terrain};
pub use neo_3dsound::Sfx;
use neo_trophy::{Pair, DAY_ONE};

pub const VERSION: &str = "0.1";

/// The window's inside.
pub const W: i32 = 640;
pub const H: i32 = 400;
/// The arena, in tiles; row 0 is the Sava with the pier.
pub const COLS: i32 = 14;
pub const ROWS: i32 = 10;
/// A tile is 256 units; positions are in units.
pub const T: i32 = 256;
/// Half a tile on the screen, across and down.
const HW: i32 = 20;
const HH: i32 = 10;
const OX: i32 = W / 2 - (COLS - ROWS) * HW / 2;
const OY: i32 = 150;
/// Game ticks a second.
pub const HZ: u32 = 50;

/// The arena's isometric grid (`neo-25dgui.library`, step 796).
pub const GRID: Iso = Iso::new(T, HW, OX, OY);

/// Where a point of the arena is on the screen.
pub const fn iso(x: i32, y: i32) -> (i32, i32) {
    GRID.at(x, y)
}

/// Sounds waiting for the program, at most this many a tick.
pub const SOUNDS: usize = 8;

// ---------------------------------------------------------------------
// A small random number source (xorshift), the same on every computer.

#[derive(Clone, Copy, Debug)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed | 1)
    }
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// 0 .. n-1.
    pub fn below(&mut self, n: u32) -> u32 {
        self.next_u32() % n.max(1)
    }
}

// ---------------------------------------------------------------------
// The arena's objects.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Barrier,
    Lamp,
    Kiosk,
    Container,
    Glass,
    Boat,
}

impl PropKind {
    pub fn hp(self) -> i32 {
        match self {
            PropKind::Glass => 1,
            PropKind::Lamp => 2,
            PropKind::Barrier => 3,
            PropKind::Kiosk => 4,
            PropKind::Boat => 5,
            PropKind::Container => 6,
        }
    }
    /// Whether it stands in the way while whole or damaged.
    fn blocks(self) -> bool {
        !matches!(self, PropKind::Boat)
    }
}

/// The three looks of a destructible object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Whole,
    Damaged,
    Broken,
}

#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub kind: PropKind,
    pub x: i32,
    pub y: i32,
    pub hp: i32,
}

impl Prop {
    pub fn look(&self) -> Look {
        if self.hp <= 0 {
            Look::Broken
        } else if self.hp < self.kind.hp() {
            Look::Damaged
        } else {
            Look::Whole
        }
    }
}

/// Belgrade Waterfront: boats at the pier, the glass of the promenade,
/// lamps along it, kiosks, containers and barriers on the square.
const LAYOUT: [(PropKind, i32, i32); 24] = [
    (PropKind::Boat, 2, 0),
    (PropKind::Boat, 6, 0),
    (PropKind::Boat, 11, 0),
    (PropKind::Glass, 1, 1),
    (PropKind::Glass, 3, 1),
    (PropKind::Glass, 5, 1),
    (PropKind::Glass, 8, 1),
    (PropKind::Glass, 10, 1),
    (PropKind::Glass, 12, 1),
    (PropKind::Lamp, 2, 3),
    (PropKind::Lamp, 6, 3),
    (PropKind::Lamp, 10, 3),
    (PropKind::Lamp, 4, 7),
    (PropKind::Lamp, 9, 7),
    (PropKind::Kiosk, 3, 5),
    (PropKind::Kiosk, 11, 5),
    (PropKind::Container, 7, 5),
    (PropKind::Container, 1, 8),
    (PropKind::Container, 12, 8),
    (PropKind::Barrier, 5, 4),
    (PropKind::Barrier, 9, 4),
    (PropKind::Barrier, 5, 8),
    (PropKind::Barrier, 9, 8),
    (PropKind::Barrier, 7, 7),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Bolt {
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    /// Ticks left; 0 is a free slot.
    pub life: i32,
    pub enemy: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Drone {
    pub x: i32,
    pub y: i32,
    pub hp: i32,
    pub shooter: bool,
    pub reload: i32,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Debris {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub vx: i32,
    pub vy: i32,
    pub vz: i32,
    pub life: i32,
    pub colour: u32,
}

/// The three robots to pick from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Robot {
    Fast,
    Medium,
    Slow,
}

impl Robot {
    pub const ALL: [Robot; 3] = [Robot::Fast, Robot::Medium, Robot::Slow];
    pub fn name(self) -> Pair {
        match self {
            Robot::Fast => ("Vrabac (brz)", "Sparrow (fast)"),
            Robot::Medium => ("Lala (srednji)", "Lala (medium)"),
            Robot::Slow => ("Puž (spor, jak)", "Snail (slow, tough)"),
        }
    }
    fn speed(self) -> i32 {
        match self {
            Robot::Fast => 11,
            Robot::Medium => 8,
            Robot::Slow => 6,
        }
    }
    fn hp(self) -> i32 {
        match self {
            Robot::Fast => 7,
            Robot::Medium => 10,
            Robot::Slow => 14,
        }
    }
}

/// The upgrades between rounds.
pub const UPGRADES: [(Pair, Pair); 3] = [
    (("Oklop", "Armour"), ("Oklop pomaže kad su dronovi brzi.", "Armour helps when the drones are fast.")),
    (
        ("Drugo oružje", "Second weapon"),
        ("Ctrl ispali talas koji ruši sve oko tebe.", "Ctrl fires a wave that knocks down all around you."),
    ),
    (("Brzina", "Speed"), ("Brzina pomaže protiv onih koji pucaju.", "Speed helps against the ones that shoot.")),
];

/// Dijana's hints (H); each one used counts.
const HINTS: [Pair; 4] = [
    ("Stani iza kioska: dronovi ne vide kroz njega.", "Stand behind a kiosk: drones cannot see through it."),
    ("Kontejneri trpe najviše udaraca.", "Containers take the most hits."),
    ("Narandžasti dronovi pucaju, ubij njih prve.", "Orange drones shoot: get them first."),
    ("Staklo šetališta pada od jednog pogotka.", "The promenade glass breaks with one hit."),
];

/// Where the game is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Pick a robot and a level.
    Title,
    /// Round 1, 2 or 3.
    Round(u8),
    /// The robot fell in this round: try again or leave.
    Lost(u8),
    /// Pick an upgrade after this round.
    Upgrade(u8),
    /// The story card at the end of the day.
    Story,
    /// The awards of the day.
    End,
    /// The game plays itself (after 6 s on the title, or `attract`).
    Attract,
}

/// The keys the game understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Fire,
    Fire2,
    Enter,
    Esc,
    Hint,
    Lang,
    Level,
    Num(u8),
}

/// What is held this tick (the window turns typed keys into this).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    /// -1, 0 or 1 across and down the screen.
    pub dx: i32,
    pub dy: i32,
    pub fire: bool,
    pub fire2: bool,
}

/// What one game day counted, for the awards.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub hints: u32,
    pub hit_this_round: bool,
    pub clean_rounds: u32,
    pub tries: [u8; 3],
    pub upgrades: u32,
    pub drones_down: u32,
    pub props_broken: u32,
    pub day_done: bool,
    pub pad_only_win: bool,
}

pub const BOLTS: usize = 32;
pub const DRONES: usize = 12;
pub const DEBRIS: usize = 48;

pub struct Game {
    pub phase: Phase,
    pub paused: bool,
    /// Serbian (true) or English.
    pub sr: bool,
    pub hard: bool,
    pub robot: Robot,
    pub pick: usize,
    pub px: i32,
    pub py: i32,
    /// Facing, a vector of length about 256.
    pub fx: i32,
    pub fy: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub speed: i32,
    pub second: bool,
    pub cool: i32,
    pub cool2: i32,
    pub blast: i32,
    pub hurt: i32,
    pub props: [Prop; 24],
    pub drones: [Drone; DRONES],
    pub bolts: [Bolt; BOLTS],
    pub debris: [Debris; DEBRIS],
    pub stats: Stats,
    /// The awards earned this day, bit k = `DAY_ONE[k]`.
    pub awards: u32,
    /// The hint showing, and for how long.
    pub hint: Option<Pair>,
    pub hint_ticks: i32,
    pub ticks: u64,
    pub idle: u32,
    /// The demo's driver plays (the attract mode, the tests).
    pub autopilot: bool,
    /// The sounds of this tick and where they are (`take_sounds`).
    pub sounds: [(Sfx, i32, i32); SOUNDS],
    pub n_sounds: usize,
    /// The hills behind the old town, Voxel Space (step 796).
    pub hills: Terrain<64>,
    rng: Rng,
    hint_next: usize,
}

impl Game {
    pub fn new(seed: u32, sr: bool) -> Game {
        let mut g = Game {
            phase: Phase::Title,
            paused: false,
            sr,
            hard: false,
            robot: Robot::Medium,
            pick: 1,
            px: 0,
            py: 0,
            fx: T,
            fy: 0,
            hp: 0,
            max_hp: 0,
            speed: 0,
            second: false,
            cool: 0,
            cool2: 0,
            blast: 0,
            hurt: 0,
            props: [Prop { kind: PropKind::Barrier, x: 0, y: 0, hp: 0 }; 24],
            drones: [Drone::default(); DRONES],
            bolts: [Bolt::default(); BOLTS],
            debris: [Debris::default(); DEBRIS],
            stats: Stats::default(),
            awards: 0,
            hint: None,
            hint_ticks: 0,
            ticks: 0,
            idle: 0,
            autopilot: false,
            sounds: [(Sfx::Zap, 0, 0); SOUNDS],
            n_sounds: 0,
            hills: Terrain::hills(1878, 120),
            rng: Rng::new(seed),
            hint_next: 0,
        };
        g.new_day();
        g
    }

    /// A game that plays itself from the first round (the attract mode,
    /// the speed test and `ARENA22 SIM`).
    pub fn attract(seed: u32, sr: bool) -> Game {
        let mut g = Game::new(seed, sr);
        g.robot = Robot::Medium;
        g.new_day();
        g.start_round(1);
        g.phase = Phase::Attract;
        g.autopilot = true;
        g
    }

    pub fn t(&self, (sr, en): Pair) -> &'static str {
        if self.sr {
            sr
        } else {
            en
        }
    }

    /// The arena whole again, the robot as picked.
    fn new_day(&mut self) {
        for (p, &(kind, x, y)) in self.props.iter_mut().zip(LAYOUT.iter()) {
            *p = Prop { kind, x: x * T + T / 2, y: y * T + T / 2, hp: kind.hp() };
        }
        self.max_hp = self.robot.hp();
        self.hp = self.max_hp;
        self.speed = self.robot.speed();
        self.second = false;
        self.stats = Stats::default();
        self.awards = 0;
        self.hint = None;
    }

    fn start_round(&mut self, n: u8) {
        self.px = COLS * T / 2;
        self.py = (ROWS - 2) * T;
        self.fx = 0;
        self.fy = -T;
        self.hp = self.max_hp;
        self.cool = 0;
        self.cool2 = 0;
        self.blast = 0;
        self.hurt = 0;
        self.bolts = [Bolt::default(); BOLTS];
        self.drones = [Drone::default(); DRONES];
        self.stats.hit_this_round = false;
        let count = match n {
            1 => 4,
            2 => 6,
            _ => 8,
        } + if self.hard { 2 } else { 0 };
        let shooters = match n {
            1 => 0,
            2 => 2,
            _ => 3,
        };
        for i in 0..count.min(DRONES) {
            // From the land side, left and right.
            let left = i % 2 == 0;
            let x = if left { T / 2 } else { COLS * T - T / 2 };
            let y = 3 * T + (self.rng.below(6) as i32) * T;
            self.drones[i] = Drone {
                x,
                y,
                hp: if self.hard { 2 } else { 1 },
                shooter: i < shooters,
                reload: 60 + self.rng.below(60) as i32,
                alive: true,
            };
        }
        let r = (n - 1) as usize;
        self.stats.tries[r] = self.stats.tries[r].saturating_add(1);
        self.phase = Phase::Round(n);
    }

    fn earn(&mut self, k: usize) {
        if self.phase != Phase::Attract {
            if self.awards & 1 << k == 0 {
                self.sound(Sfx::Award, self.px, self.py);
            }
            self.awards |= 1 << k;
        }
    }

    /// A sound at a place of the arena (`neo-3dsound.library`, step 797);
    /// the demo is silent.
    fn sound(&mut self, s: Sfx, x: i32, y: i32) {
        if self.phase != Phase::Attract && self.n_sounds < SOUNDS {
            self.sounds[self.n_sounds] = (s, x, y);
            self.n_sounds += 1;
        }
    }

    /// The sounds since the last call, and where they are.
    pub fn take_sounds(&mut self) -> &[(Sfx, i32, i32)] {
        let n = self.n_sounds;
        self.n_sounds = 0;
        &self.sounds[..n]
    }

    /// The awards this day earned, by their ids.
    pub fn earned(&self) -> impl Iterator<Item = &'static neo_trophy::Award> + '_ {
        DAY_ONE.iter().enumerate().filter(move |(k, _)| self.awards >> k & 1 != 0).map(|(_, a)| a)
    }

    /// A key typed. Returns false when the game is to end (Esc on the
    /// pause, or on the title and the awards).
    pub fn key(&mut self, k: Key) -> bool {
        self.idle = 0;
        if k == Key::Lang {
            self.sr = !self.sr;
            return true;
        }
        if k == Key::Hint && matches!(self.phase, Phase::Round(_)) && !self.paused {
            self.hint = Some(HINTS[self.hint_next % HINTS.len()]);
            self.hint_next += 1;
            self.hint_ticks = 4 * HZ as i32;
            self.stats.hints += 1;
            return true;
        }
        match self.phase {
            Phase::Title => match k {
                Key::Esc => return false,
                Key::Left | Key::Up => self.pick = (self.pick + 2) % 3,
                Key::Right | Key::Down => self.pick = (self.pick + 1) % 3,
                Key::Num(n @ 1..=3) => self.pick = n as usize - 1,
                Key::Level => self.hard = !self.hard,
                Key::Enter | Key::Fire => {
                    self.robot = Robot::ALL[self.pick];
                    self.new_day();
                    self.start_round(1);
                }
                _ => {}
            },
            Phase::Attract => {
                // Any key leaves the demo.
                self.phase = Phase::Title;
                self.autopilot = false;
                self.new_day();
            }
            Phase::Round(_) if self.paused => match k {
                Key::Esc => return false,
                Key::Enter | Key::Fire => self.paused = false,
                _ => {}
            },
            Phase::Round(_) => {
                if k == Key::Esc {
                    self.paused = true;
                }
            }
            Phase::Lost(n) => match k {
                Key::Esc => return false,
                Key::Enter | Key::Fire => self.start_round(n),
                _ => {}
            },
            Phase::Upgrade(n) => match k {
                Key::Left | Key::Up => self.pick = (self.pick + 2) % 3,
                Key::Right | Key::Down => self.pick = (self.pick + 1) % 3,
                Key::Num(m @ 1..=3) => {
                    self.pick = m as usize - 1;
                    self.upgrade(n);
                }
                Key::Enter | Key::Fire => self.upgrade(n),
                _ => {}
            },
            Phase::Story => {
                if matches!(k, Key::Enter | Key::Fire | Key::Esc) {
                    self.phase = Phase::End;
                }
            }
            Phase::End => match k {
                Key::Esc => return false,
                Key::Enter | Key::Fire => {
                    self.phase = Phase::Title;
                    self.pick = Robot::ALL.iter().position(|&r| r == self.robot).unwrap_or(1);
                }
                _ => {}
            },
        }
        true
    }

    /// A click in the window: picks on the title and the upgrades.
    pub fn click(&mut self, x: i32, y: i32) {
        self.idle = 0;
        let row = |i: usize| (W / 2 - 220 + i as i32 * 150, 200, 140, 90);
        if matches!(self.phase, Phase::Title | Phase::Upgrade(_)) {
            for i in 0..3 {
                let (bx, by, bw, bh) = row(i);
                if (bx..bx + bw).contains(&x) && (by..by + bh).contains(&y) {
                    let again = self.pick == i;
                    self.pick = i;
                    if again || matches!(self.phase, Phase::Upgrade(_)) {
                        self.key(Key::Enter);
                    }
                    return;
                }
            }
        } else if matches!(self.phase, Phase::Round(_)) && !self.paused && y > 100 {
            // Aim with the mouse: the floor point under it (the grid's
            // inverse, step 796), and a shot.
            let (wx, wy) = GRID.floor_at(x, y + 10);
            let (fx, fy) = norm(wx - self.px, wy - self.py, T);
            if (fx, fy) != (0, 0) {
                self.fx = fx;
                self.fy = fy;
            }
            if self.cool == 0 {
                self.fire(Input { fire: true, ..Input::default() });
            }
        } else {
            self.key(Key::Enter);
        }
    }

    fn upgrade(&mut self, n: u8) {
        match self.pick {
            0 => {
                self.max_hp += 4;
            }
            1 => self.second = true,
            _ => self.speed += 3,
        }
        self.stats.upgrades += 1;
        if self.stats.upgrades == 1 {
            self.earn(1);
        }
        self.start_round(n + 1);
    }

    /// The tip for the upgrade under the cursor (Dijana, link L7).
    pub fn upgrade_tip(&self) -> Pair {
        UPGRADES[self.pick % 3].1
    }

    /// One tick (1/50 s) of the game with `input` held.
    pub fn step(&mut self, input: Input) {
        self.ticks += 1;
        self.idle = self.idle.saturating_add(1);
        if self.phase == Phase::Title && self.idle > 6 * HZ {
            *self = Game::attract(self.rng.next_u32(), self.sr);
            return;
        }
        // The debris falls in every phase.
        for d in self.debris.iter_mut().filter(|d| d.life > 0) {
            d.life -= 1;
            d.x += d.vx;
            d.y += d.vy;
            d.z += d.vz;
            d.vz -= 2;
            if d.z < 0 {
                d.z = 0;
                d.vz = -d.vz / 2;
                d.vx /= 2;
                d.vy /= 2;
            }
        }
        if self.hint_ticks > 0 {
            self.hint_ticks -= 1;
            if self.hint_ticks == 0 {
                self.hint = None;
            }
        }
        let n = match self.phase {
            Phase::Round(n) if !self.paused => n,
            Phase::Attract => 0,
            _ => return,
        };
        let input = if self.autopilot { self.auto_input() } else { input };
        self.move_robot(input);
        self.fire(input);
        self.move_drones();
        self.move_bolts();
        if self.hurt > 0 {
            self.hurt -= 1;
        }
        if self.blast > 0 {
            self.blast -= 1;
        }
        if n == 0 {
            // The demo starts over when it ends.
            if self.hp <= 0 || self.drones.iter().all(|d| !d.alive) {
                let seed = self.rng.next_u32();
                let sr = self.sr;
                *self = Game::attract(seed, sr);
            }
            return;
        }
        if self.hp <= 0 {
            self.phase = Phase::Lost(n);
            return;
        }
        if self.drones.iter().all(|d| !d.alive) {
            self.round_won(n);
        }
    }

    fn round_won(&mut self, n: u8) {
        self.sound(Sfx::Win, self.px, self.py);
        if n == 1 {
            self.earn(0);
        }
        if !self.stats.hit_this_round {
            self.stats.clean_rounds += 1;
            self.earn(2);
        }
        if n == 3 && self.stats.tries[2] == 3 {
            self.earn(5);
        }
        if self.stats.pad_only_win {
            self.earn(8);
        }
        if n < 3 {
            self.phase = Phase::Upgrade(n);
            self.pick = 0;
            return;
        }
        self.stats.day_done = true;
        self.earn(7);
        if self.stats.hints == 0 {
            self.earn(4);
        }
        if self.robot == Robot::Slow {
            self.earn(3);
        }
        if self.hard {
            self.earn(6);
        }
        self.phase = Phase::Story;
    }

    /// The demo's driver: towards the nearest drone, firing when it
    /// faces one.
    pub fn auto_input(&self) -> Input {
        let Some(d) = self.drones.iter().filter(|d| d.alive).min_by_key(|d| dist2(d.x - self.px, d.y - self.py)) else {
            return Input::default();
        };
        let (ddx, ddy) = (d.x - self.px, d.y - self.py);
        let far = dist2(ddx, ddy) > 3 * T * 3 * T;
        // Arena directions to screen keys: across is (x - y), down (x + y).
        let (sx, sy) = (ddx - ddy, ddx + ddy);
        let sign = |v: i32| {
            if v > T / 4 {
                1
            } else if v < -T / 4 {
                -1
            } else {
                0
            }
        };
        let (mx, my) = if far { (sign(sx), sign(sy)) } else { (0, 0) };
        Input { dx: mx, dy: my, fire: true, fire2: self.second && !far }
    }

    fn move_robot(&mut self, i: Input) {
        if i.dx == 0 && i.dy == 0 {
            if self.autopilot {
                // The demo turns to its target to fire.
                if let Some(d) =
                    self.drones.iter().filter(|d| d.alive).min_by_key(|d| dist2(d.x - self.px, d.y - self.py))
                {
                    let (vx, vy) = norm(d.x - self.px, d.y - self.py, T);
                    self.fx = vx;
                    self.fy = vy;
                }
            }
            return;
        }
        // Screen across (dx) and down (dy) into the arena's x and y.
        let (ax, ay) = (i.dx + i.dy, i.dy - i.dx);
        let (vx, vy) = norm(ax, ay, T);
        self.fx = vx;
        self.fy = vy;
        let (sx, sy) = (vx * self.speed / T, vy * self.speed / T);
        let (nx, ny) = (self.px + sx, self.py + sy);
        if self.free(nx, self.py) {
            self.px = nx;
        }
        if self.free(self.px, ny) {
            self.py = ny;
        }
    }

    /// Whether a robot or drone can be at (x, y): inside, out of the
    /// river, not in a standing object.
    fn free(&self, x: i32, y: i32) -> bool {
        let r = T * 3 / 10;
        if x < r || y < T + r || x > COLS * T - r || y > ROWS * T - r {
            return false;
        }
        !self.props.iter().any(|p| p.hp > 0 && p.kind.blocks() && dist2(p.x - x, p.y - y) < (T * 6 / 10).pow(2))
    }

    fn fire(&mut self, i: Input) {
        if self.cool > 0 {
            self.cool -= 1;
        }
        if self.cool2 > 0 {
            self.cool2 -= 1;
        }
        if i.fire && self.cool == 0 {
            self.cool = 12;
            let (vx, vy) = (self.fx * 24 / T, self.fy * 24 / T);
            self.shoot(self.px + self.fx / 3, self.py + self.fy / 3, vx, vy, false);
            self.sound(Sfx::Zap, self.px, self.py);
        }
        if i.fire2 && self.second && self.cool2 == 0 {
            // The wave: everything near goes down, drones and objects.
            self.cool2 = 90;
            self.blast = 12;
            self.sound(Sfx::Boom, self.px, self.py);
            let reach = (T * 2).pow(2);
            for k in 0..DRONES {
                let d = self.drones[k];
                if d.alive && dist2(d.x - self.px, d.y - self.py) < reach {
                    self.hit_drone(k, 2);
                }
            }
            for k in 0..self.props.len() {
                let p = self.props[k];
                if p.hp > 0 && dist2(p.x - self.px, p.y - self.py) < reach {
                    self.hit_prop(k, 2);
                }
            }
        }
    }

    fn shoot(&mut self, x: i32, y: i32, vx: i32, vy: i32, enemy: bool) {
        if let Some(b) = self.bolts.iter_mut().find(|b| b.life == 0) {
            *b = Bolt { x, y, vx, vy, life: 2 * HZ as i32, enemy };
        }
    }

    fn move_drones(&mut self) {
        let speed = if self.hard { 7 } else { 5 };
        for k in 0..DRONES {
            let mut d = self.drones[k];
            if !d.alive {
                continue;
            }
            let (vx, vy) = norm(self.px - d.x, self.py - d.y, speed);
            // A small wobble, so they do not stack up.
            let w = (self.rng.below(5) as i32 - 2) * 2;
            let (nx, ny) = (d.x + vx + w, d.y + vy - w);
            if self.free(nx, d.y) {
                d.x = nx;
            }
            if self.free(d.x, ny) {
                d.y = ny;
            }
            if d.shooter {
                d.reload -= 1;
                if d.reload <= 0 {
                    d.reload = if self.hard { 70 } else { 100 };
                    let (bx, by) = norm(self.px - d.x, self.py - d.y, 12);
                    self.drones[k] = d;
                    self.shoot(d.x, d.y, bx, by, true);
                    self.sound(Sfx::EnemyZap, d.x, d.y);
                    d = self.drones[k];
                }
            }
            if dist2(d.x - self.px, d.y - self.py) < (T / 2).pow(2) {
                self.hurt_robot(1);
                // Knocked back.
                let (bx, by) = norm(d.x - self.px, d.y - self.py, T / 2);
                if self.free(d.x + bx, d.y + by) {
                    d.x += bx;
                    d.y += by;
                }
            }
            self.drones[k] = d;
        }
    }

    fn hurt_robot(&mut self, n: i32) {
        if self.hurt > 0 {
            return;
        }
        self.hp -= n;
        self.hurt = 40;
        self.sound(Sfx::Hurt, self.px, self.py);
        self.stats.hit_this_round = true;
    }

    fn move_bolts(&mut self) {
        for k in 0..BOLTS {
            let mut b = self.bolts[k];
            if b.life == 0 {
                continue;
            }
            b.life -= 1;
            b.x += b.vx;
            b.y += b.vy;
            if b.x < 0 || b.y < 0 || b.x > COLS * T || b.y > ROWS * T {
                b.life = 0;
            }
            if b.life > 0 && b.enemy && dist2(b.x - self.px, b.y - self.py) < (T * 4 / 10).pow(2) {
                self.hurt_robot(1);
                b.life = 0;
            }
            if b.life > 0 && !b.enemy {
                if let Some(d) = (0..DRONES).find(|&d| {
                    self.drones[d].alive && dist2(self.drones[d].x - b.x, self.drones[d].y - b.y) < (T * 4 / 10).pow(2)
                }) {
                    self.hit_drone(d, 1);
                    b.life = 0;
                }
            }
            if b.life > 0 {
                if let Some(p) = (0..self.props.len()).find(|&p| {
                    self.props[p].hp > 0 && dist2(self.props[p].x - b.x, self.props[p].y - b.y) < (T * 4 / 10).pow(2)
                }) {
                    self.hit_prop(p, 1);
                    b.life = 0;
                }
            }
            self.bolts[k] = b;
        }
    }

    fn hit_drone(&mut self, k: usize, n: i32) {
        let d = &mut self.drones[k];
        d.hp -= n;
        if d.hp <= 0 {
            d.alive = false;
            let (x, y) = (d.x, d.y);
            self.stats.drones_down += 1;
            self.burst(x, y, 5, 0xC8C8D0);
            self.sound(Sfx::Boom, x, y);
        } else {
            let (x, y) = (d.x, d.y);
            self.sound(Sfx::Thud, x, y);
        }
    }

    fn hit_prop(&mut self, k: usize, n: i32) {
        let p = &mut self.props[k];
        let before = p.hp;
        p.hp = (p.hp - n).max(0);
        let (x, y, kind) = (p.x, p.y, p.kind);
        if before > 0 && p.hp == 0 {
            self.stats.props_broken += 1;
            self.burst(x, y, 8, prop_colour(kind));
            self.sound(Sfx::Crash, x, y);
        } else {
            self.burst(x, y, 3, prop_colour(kind));
            self.sound(Sfx::Thud, x, y);
        }
    }

    fn burst(&mut self, x: i32, y: i32, n: usize, colour: u32) {
        for _ in 0..n {
            let vx = self.rng.below(17) as i32 - 8;
            let vy = self.rng.below(17) as i32 - 8;
            let vz = 6 + self.rng.below(8) as i32;
            if let Some(d) = self.debris.iter_mut().find(|d| d.life == 0) {
                *d = Debris { x, y, z: 8, vx, vy, vz, life: 40, colour };
            }
        }
    }

    /// How many things move or change now (the test's measure).
    pub fn moving(&self) -> usize {
        1 + self.drones.iter().filter(|d| d.alive).count()
            + self.bolts.iter().filter(|b| b.life > 0).count()
            + self.debris.iter().filter(|d| d.life > 0).count()
    }
}

pub fn dist2(dx: i32, dy: i32) -> i32 {
    let (dx, dy) = (dx.clamp(-46_000, 46_000), dy.clamp(-46_000, 46_000));
    dx * dx + dy * dy
}

/// (x, y) made `len` long (about; integer square root).
pub fn norm(x: i32, y: i32, len: i32) -> (i32, i32) {
    let d = isqrt(dist2(x, y) as u32) as i32;
    if d == 0 {
        return (0, 0);
    }
    (x * len / d, y * len / d)
}

fn isqrt(v: u32) -> u32 {
    let mut r = 0u32;
    let mut bit = 1u32 << 30;
    let mut v = v;
    while bit > v {
        bit >>= 2;
    }
    while bit != 0 {
        if v >= r + bit {
            v -= r + bit;
            r = (r >> 1) + bit;
        } else {
            r >>= 1;
        }
        bit >>= 2;
    }
    r
}

// ---------------------------------------------------------------------
// The drawing.

const SKY: u32 = 0x1C2A44;
const SKY2: u32 = 0x2E4468;
const RIVER: u32 = 0x245A80;
const STONE: u32 = 0xB8B0A0;
const STONE2: u32 = 0xA8A090;
const INK: u32 = 0x10141A;
const WHITE: u32 = 0xF4F1EA;
const TEAL: u32 = 0x18A0A8;
const AMBER: u32 = 0xE08A1E;
const RED: u32 = 0xD03030;

fn prop_colour(k: PropKind) -> u32 {
    match k {
        PropKind::Barrier => 0xD8D2C4,
        PropKind::Lamp => 0x5A6470,
        PropKind::Kiosk => 0x3C8C7C,
        PropKind::Container => 0xB04A30,
        PropKind::Glass => 0x9FD0E0,
        PropKind::Boat => 0xE8E0D0,
    }
}

/// One thing to draw, in depth order.
#[derive(Clone, Copy)]
enum Thing {
    Prop(usize),
    Drone(usize),
    Robot,
    Bolt(usize),
    Debris(usize),
}

/// Draws the whole frame. Returns how many objects it sorted and drew
/// (the speed test logs it).
pub fn draw(g: &Game, p: &mut dyn Paint) -> usize {
    p.rect(0, 0, W, H, SKY);
    backdrop(p, g);
    floor(p);
    let mut list: Depth<Thing, { 24 + DRONES + BOLTS + DEBRIS + 1 }> = Depth::new(Thing::Robot);
    for (k, pr) in g.props.iter().enumerate() {
        list.add(Iso::depth(pr.x, pr.y, 0), Thing::Prop(k));
    }
    let playing = matches!(g.phase, Phase::Round(_) | Phase::Attract | Phase::Lost(_));
    if playing {
        for (k, d) in g.drones.iter().enumerate().filter(|(_, d)| d.alive) {
            list.add(Iso::depth(d.x, d.y, 0), Thing::Drone(k));
        }
        list.add(Iso::depth(g.px, g.py, 0), Thing::Robot);
        for (k, b) in g.bolts.iter().enumerate().filter(|(_, b)| b.life > 0) {
            list.add(Iso::depth(b.x, b.y, 0), Thing::Bolt(k));
        }
    }
    for (k, d) in g.debris.iter().enumerate().filter(|(_, d)| d.life > 0) {
        list.add(Iso::depth(d.x, d.y, 0), Thing::Debris(k));
    }
    // Depth sort (`neo-25dgui`): far (small x + y) first.
    list.sort();
    let n = list.len();
    for t in list.items() {
        match t {
            Thing::Prop(k) => draw_prop(p, &g.props[k], g.ticks),
            Thing::Drone(k) => draw_drone(p, &g.drones[k], g.ticks),
            Thing::Robot => draw_robot(p, g),
            Thing::Bolt(k) => {
                let b = &g.bolts[k];
                let (x, y) = iso(b.x, b.y);
                let (tx, ty) = iso(b.x - b.vx, b.y - b.vy);
                p.line(tx, ty - 10, x, y - 10, 2, if b.enemy { AMBER } else { TEAL });
            }
            Thing::Debris(k) => {
                let d = &g.debris[k];
                let (x, y) = iso(d.x, d.y);
                p.rect(x - 1, y - d.z / 4 - 1, 3, 3, d.colour);
            }
        }
    }
    hud(g, p);
    n
}

fn backdrop(p: &mut dyn Paint, g: &Game) {
    p.rect(0, 40, W, 50, SKY2);
    // The hills behind the old town, Voxel Space style (`neo-25dgui`).
    g.hills.draw(p, (0, 30, W, 62), (8, 0), 230, 90, 6, 160, &[0x34507A, 0x3C5A86, 0x466692]);
    // The old town across the river: the fortress walls, roofs, a church
    // tower and the two bridges (drawn by us, no real logos).
    let mut x = 0;
    let heights = [18, 26, 14, 30, 22, 40, 16, 24, 34, 20, 28, 12, 22, 30, 18, 26];
    let mut k = 0;
    while x < W {
        let h = heights[k % heights.len()];
        p.rect(x, 92 - h, 38, h, 0x26324A);
        if k % 3 == 0 {
            p.rect(x + 8, 92 - h - 6, 6, 6, 0x26324A);
            p.rect(x + 18, 92 - h + 6, 3, 3, 0xE8C86A);
        }
        x += 40;
        k += 1;
    }
    p.rect(250, 34, 6, 58, 0x26324A);
    p.disc(253, 32, 5, 0x26324A);
    p.rect(0, 92, W, 50, RIVER);
    // The near bank under the promenade: paving at night.
    p.rect(0, 142, W, H - 142, 0x2C3442);
    // Two bridges over the Sava.
    p.line(0, 104, W, 96, 3, 0x3A4A60);
    for k in 0..8 {
        p.rect(30 + k * 80, 98, 4, 14, 0x3A4A60);
    }
    for k in 0..12 {
        p.line(k * 60, 126 + (k % 3), k * 60 + 24, 126 + (k % 3), 1, 0x4A7AA0);
    }
}

fn floor(p: &mut dyn Paint) {
    for y in 0..ROWS {
        for x in 0..COLS {
            let (cx, cy) = iso(x * T + T / 2, y * T + T / 2);
            let c = if y == 0 {
                RIVER
            } else if (x + y) % 2 == 0 {
                STONE
            } else {
                STONE2
            };
            diamond(p, cx, cy, c);
        }
    }
    // The edge of the promenade.
    let (ax, ay) = iso(0, T);
    let (bx, by) = iso(COLS * T, T);
    p.line(ax, ay, bx, by, 2, WHITE);
}

/// A tile: a diamond of rows.
fn diamond(p: &mut dyn Paint, cx: i32, cy: i32, c: u32) {
    neo_25dgui::diamond(p, cx, cy, HW, HH, c);
}

fn draw_prop(p: &mut dyn Paint, pr: &Prop, ticks: u64) {
    let (x, y) = iso(pr.x, pr.y);
    let c = prop_colour(pr.kind);
    let look = pr.look();
    if look == Look::Broken {
        // Rubble.
        p.rect(x - 10, y - 3, 20, 4, darker(c));
        p.rect(x - 6, y - 6, 6, 3, c);
        p.rect(x + 2, y - 5, 5, 3, darker(c));
        return;
    }
    let cracked = look == Look::Damaged;
    match pr.kind {
        PropKind::Barrier => {
            p.rect(x - 12, y - 10, 24, 10, c);
            p.rect(x - 12, y - 10, 24, 3, RED);
        }
        PropKind::Lamp => {
            p.rect(x - 1, y - 34, 3, 34, c);
            let lit = !cracked || ticks / 7 % 2 == 0;
            p.disc(x, y - 36, 4, if lit { 0xF0D878 } else { 0x6A6450 });
        }
        PropKind::Kiosk => {
            p.rect(x - 12, y - 24, 24, 24, c);
            p.rect(x - 14, y - 28, 28, 5, WHITE);
            p.rect(x - 8, y - 18, 16, 8, 0xE8C86A);
        }
        PropKind::Container => {
            p.rect(x - 16, y - 22, 32, 22, c);
            for k in 0..5 {
                p.rect(x - 14 + k * 7, y - 20, 2, 18, darker(c));
            }
        }
        PropKind::Glass => {
            p.rect(x - 14, y - 16, 28, 16, c);
            p.frame_like(x - 14, y - 16, 28, 16, WHITE);
        }
        PropKind::Boat => {
            let bob = (ticks / 25 % 2) as i32;
            p.rect(x - 16, y - 6 + bob, 32, 7, c);
            p.rect(x - 6, y - 14 + bob, 12, 8, TEAL);
        }
    }
    if cracked {
        p.line(x - 8, y - 14, x - 2, y - 6, 1, INK);
        p.line(x - 2, y - 6, x + 6, y - 12, 1, INK);
    }
}

trait FrameLike {
    fn frame_like(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32);
}
impl FrameLike for dyn Paint + '_ {
    fn frame_like(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }
}

fn darker(c: u32) -> u32 {
    (c >> 1) & 0x7F7F7F
}

fn draw_drone(p: &mut dyn Paint, d: &Drone, ticks: u64) {
    let (x, y) = iso(d.x, d.y);
    let hover = (ticks / 6 % 3) as i32;
    p.disc(x, y, 6, 0x303A48);
    let body = if d.shooter { AMBER } else { 0xC8C8D0 };
    p.disc(x, y - 18 - hover, 8, body);
    p.disc(x, y - 18 - hover, 3, RED);
    p.line(x - 14, y - 22 - hover, x + 14, y - 22 - hover, 2, INK);
}

fn draw_robot(p: &mut dyn Paint, g: &Game) {
    let (x, y) = iso(g.px, g.py);
    if g.hurt > 0 && g.hurt / 4 % 2 == 0 {
        return;
    }
    let body = match g.robot {
        Robot::Fast => 0x3A78C8,
        Robot::Medium => 0x2E9A5A,
        Robot::Slow => 0x8A6A3A,
    };
    p.disc(x, y, 9, 0x303030);
    p.rect(x - 9, y - 22, 18, 18, body);
    p.rect(x - 6, y - 30, 12, 9, body);
    p.rect(x - 3, y - 28, 6, 3, AMBER);
    let (fx, fy) = iso(g.px + g.fx / 2, g.py + g.fy / 2);
    p.line(x, y - 14, fx, fy - 14, 3, INK);
    if g.blast > 0 {
        let r = (12 - g.blast) * 6;
        for a in 0..8 {
            let (dx, dy) = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)][a];
            p.rect(x + dx * r - 2, y + dy * r / 2 - 2, 4, 4, TEAL);
        }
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
                    t(("Enter počinje, Esc izlazi, J jezik", "Enter starts, Esc leaves, J language")),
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
                    "Beograd na vodi, 2126. Sava se smiruje, dronovi ćute, a ljudi na šetalištu kliču. Robot se hladi pored ponton mosta. Sutra je novi dan u Areni 22.",
                    "Belgrade Waterfront, 2126. The Sava calms down, the drones go quiet and the people on the promenade cheer. Your robot cools down by the pontoon bridge. Tomorrow is another day in Arena 22.",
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
    if let Phase::Round(n) | Phase::Lost(n) = g.phase {
        top_line(g, p, n);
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
        panel(p, 20, H - 46, W - 40, 36);
        p.text(30, H - 36, t(("Dijana:", "Dijana:")), 1, AMBER);
        p.text(100, H - 36, t(h), 1, WHITE);
    }
}

fn top_line(g: &Game, p: &mut dyn Paint, n: u8) {
    p.rect(0, 0, W, 22, 0x10182A);
    let mut b = [0u8; 64];
    let mut w = Buf { b: &mut b, n: 0 };
    w.put(g.t(("Runda ", "Round ")));
    w.num(n as u64);
    w.put("/3   ");
    w.put(g.t(("Dronovi: ", "Drones: ")));
    w.num(g.drones.iter().filter(|d| d.alive).count() as u64);
    w.put(g.t(("   H savet", "   H hint")));
    let len = w.n;
    p.text(8, 3, core::str::from_utf8(&b[..len]).unwrap_or(""), 1, WHITE);
    // The robot's health.
    let full = g.max_hp.max(1);
    p.rect(W - 168, 6, 160, 10, 0x3A2020);
    p.rect(W - 168, 6, 160 * g.hp.max(0) / full, 10, if g.hp * 3 > full { 0x40B060 } else { RED });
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

// ---------------------------------------------------------------------
// Without a screen: ARENA22 SIM and the tests.

/// What a run of the demo did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimReport {
    pub ticks: u64,
    pub drones_down: u32,
    pub props_broken: u32,
    pub most_moving: usize,
    pub most_drawn: usize,
    pub draw_calls: u64,
}

/// Counts what a frame draws.
#[derive(Default)]
pub struct Counter {
    pub calls: u64,
}
impl Paint for Counter {
    fn rect(&mut self, _: i32, _: i32, _: i32, _: i32, _: u32) {
        self.calls += 1;
    }
    fn disc(&mut self, _: i32, _: i32, _: i32, _: u32) {
        self.calls += 1;
    }
    fn line(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32) {
        self.calls += 1;
    }
    fn text(&mut self, _: i32, _: i32, s: &str, scale: i32, _: u32) -> i32 {
        self.calls += 1;
        s.chars().count() as i32 * 8 * scale
    }
}

/// Plays the demo for `ticks`, drawing every second tick into a counter.
pub fn simulate(seed: u32, ticks: u64) -> SimReport {
    let mut g = Game::attract(seed, true);
    let mut r = SimReport::default();
    let mut c = Counter::default();
    let (mut down, mut broken) = (0, 0);
    for t in 0..ticks {
        let before = (g.stats.drones_down, g.stats.props_broken);
        g.step(Input::default());
        // A new demo starts with new counts: keep what the last one did.
        if g.stats.drones_down < before.0 || g.stats.props_broken < before.1 {
            down += before.0;
            broken += before.1;
        }
        r.most_moving = r.most_moving.max(g.moving());
        if t % 2 == 0 {
            r.most_drawn = r.most_drawn.max(draw(&g, &mut c));
        }
    }
    r.ticks = ticks;
    r.drones_down = down + g.stats.drones_down;
    r.props_broken = broken + g.stats.props_broken;
    r.draw_calls = c.calls;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play_round(g: &mut Game) {
        // The demo's driver plays for us.
        for _ in 0..60 * HZ {
            if !matches!(g.phase, Phase::Round(_)) {
                return;
            }
            g.autopilot = true;
            g.step(Input::default());
            for &(s, _, _) in g.take_sounds() {
                HEARD.with(|h| h.borrow_mut().push(s));
            }
        }
    }

    std::thread_local! {
        static HEARD: std::cell::RefCell<Vec<Sfx>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    #[test]
    fn the_demo_fights_and_breaks_things() {
        let r = simulate(22, 120 * HZ as u64);
        assert!(r.drones_down >= 4, "{r:?}");
        assert!(r.props_broken >= 1, "{r:?}");
        assert!(r.most_moving >= 5 && r.most_moving <= 1 + DRONES + BOLTS + DEBRIS);
        assert!(r.most_drawn >= 24);
        // The same seed plays the same day on every computer.
        assert_eq!(r, simulate(22, 120 * HZ as u64));
    }

    #[test]
    fn a_whole_day_and_its_awards() {
        let mut g = Game::new(7, false);
        g.key(Key::Num(3)); // the slowest robot
        assert!(g.key(Key::Enter));
        assert_eq!(g.phase, Phase::Round(1));
        assert_eq!(g.robot, Robot::Slow);
        // Make the robot safe enough for the test: lots of armour.
        g.max_hp = 500;
        g.hp = 500;
        let mut rounds = 0;
        while rounds < 10 {
            play_round(&mut g);
            rounds += 1;
            match g.phase {
                Phase::Upgrade(_) => {
                    g.key(Key::Num(1));
                    g.max_hp = 500;
                }
                Phase::Lost(_) => {
                    g.key(Key::Enter);
                }
                _ => break,
            }
        }
        assert_eq!(g.phase, Phase::Story, "{:?}", g.phase);
        assert!(g.stats.day_done);
        let ids: Vec<&str> = g.earned().map(|a| a.id).collect();
        for want in ["a22.usce", "a22.srafovi", "a22.bre", "a22.polako", "a22.dijana"] {
            assert!(ids.contains(&want), "{ids:?}");
        }
        assert!(!ids.contains(&"a22.most"), "not on the hard level");
        // Every kind of moment was heard (`neo-3dsound`, step 797).
        let heard = HEARD.with(|h| h.borrow().clone());
        for want in [Sfx::Zap, Sfx::Boom, Sfx::Thud, Sfx::Win, Sfx::Award] {
            assert!(heard.contains(&want), "{want:?} not in {heard:?}");
        }
        assert!(!ids.contains(&"a22.daljinski"), "no game pad");
        g.key(Key::Enter);
        assert_eq!(g.phase, Phase::End);
        let mut c = Counter::default();
        draw(&g, &mut c);
        assert!(c.calls > 50);
        assert!(!g.key(Key::Esc), "Esc on the awards leaves");
    }

    #[test]
    fn a_hint_counts_and_third_try() {
        let mut g = Game::new(3, true);
        g.key(Key::Enter);
        g.key(Key::Hint);
        assert_eq!(g.stats.hints, 1);
        assert!(g.hint.is_some());
        // Round 3 won on the third try is Third Time Lucky.
        g.start_round(3);
        g.start_round(3);
        g.start_round(3);
        assert_eq!(g.stats.tries[2], 3);
        for d in g.drones.iter_mut() {
            d.alive = false;
        }
        g.step(Input::default());
        assert_eq!(g.phase, Phase::Story);
        assert!(g.earned().any(|a| a.id == "a22.treca"));
        assert!(!g.earned().any(|a| a.id == "a22.dijana"), "a hint was used");
    }

    #[test]
    fn objects_have_three_looks() {
        let mut g = Game::new(1, true);
        let k = g.props.iter().position(|p| p.kind == PropKind::Container).unwrap();
        assert_eq!(g.props[k].look(), Look::Whole);
        g.hit_prop(k, 1);
        assert_eq!(g.props[k].look(), Look::Damaged);
        g.hit_prop(k, 10);
        assert_eq!(g.props[k].look(), Look::Broken);
        assert_eq!(g.stats.props_broken, 1);
        assert!(g.debris.iter().any(|d| d.life > 0));
        // A new day: whole again.
        g.key(Key::Enter);
        assert!(g.props.iter().all(|p| p.look() == Look::Whole));
    }

    #[test]
    fn pause_and_leave() {
        let mut g = Game::new(5, true);
        g.key(Key::Enter);
        g.key(Key::Esc);
        assert!(g.paused);
        let t = g.drones[0].x;
        g.step(Input::default());
        assert_eq!(g.drones[0].x, t, "nothing moves while paused");
        assert!(g.key(Key::Enter));
        assert!(!g.paused);
        g.key(Key::Esc);
        assert!(!g.key(Key::Esc), "Esc on the pause leaves the day");
    }

    #[test]
    fn title_turns_into_the_demo() {
        let mut g = Game::new(9, true);
        for _ in 0..7 * HZ {
            g.step(Input::default());
        }
        assert_eq!(g.phase, Phase::Attract);
        assert_eq!(g.awards, 0, "the demo earns nothing");
        assert!(g.take_sounds().is_empty(), "the demo is silent");
        g.key(Key::Fire);
        assert_eq!(g.phase, Phase::Title);
    }

    #[test]
    fn iso_corners() {
        let (x0, y0) = iso(0, 0);
        let (x1, y1) = iso(COLS * T, ROWS * T);
        assert!((0..W).contains(&x0) && (0..H).contains(&y0));
        assert!((0..W).contains(&x1) && (0..H).contains(&y1));
        assert_eq!(norm(3 * T, 4 * T, 10), (6, 8));
    }

    #[test]
    fn a_click_aims_at_the_floor_under_the_mouse() {
        let mut g = Game::new(5, false);
        g.key(Key::Enter);
        assert!(matches!(g.phase, Phase::Round(1)));
        let (sx, sy) = iso(g.px + 3 * T, g.py);
        g.click(sx, sy - 10);
        assert!(g.fx > 200 && g.fy.abs() < 60, "faces +x: {} {}", g.fx, g.fy);
        assert!(g.bolts.iter().any(|b| b.life > 0 && !b.enemy), "and shoots");
        assert!(g.take_sounds().iter().any(|&(s, _, _)| s == Sfx::Zap));
    }
}
