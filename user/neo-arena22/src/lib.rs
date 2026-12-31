//! Arena 22: Day One (steps 1378, 1631 and 1633, docs/ACHIEVEMENTS.md
//! section 11.2): the rules, the physics and the drawing of the first Neo
//! game, kept apart from the window so they can be tested on any computer
//! and run without a screen (`ARENA22 SIM` in Neo DOS, the tests below).
//!
//! **Belgrade Waterfront, 2126, seen from the cockpit.** You drive a
//! fighting robot on the square by the Sava at sunset, through three
//! rounds: the Bumblebees ram you, the Hornets fly and send slow rockets
//! that turn after you (shoot them down), the Ironclads are slow, take
//! three hits and shoot straight. A gun that fires too long gets too hot.
//! Blue pads throw you over things (land on a droid and it is gone), a
//! green one mends the shield, red ones have spikes. Between the rounds
//! you pick an upgrade (`boosts`), and the day ends with a short story card. The
//! barriers, lamps, kiosks, containers, the glass and the boats can all
//! be destroyed: each has three looks and throws pieces; with the full
//! physics they are also pushed, thrown by a blast and tip over.
//!
//! Our own game, art, names and text, **inspired by** Trex Warrior: 22nd
//! Century Gladiator (Thalion, Amiga and Atari ST, 1991): the view from
//! inside, the droids, the pads, the radar and the heat of the gun come
//! from that kind of game; nothing is taken from it, and no real brand or
//! logo appears.
//!
//! **As a system test** it draws a sorted 3D scene of up to 90 moving
//! solids every frame with `neo-3dgui.library` (step 1630).
//!
//! `view.rs` draws, `phys.rs` moves; both whole numbers only.

#![cfg_attr(not(test), no_std)]

pub mod boosts;
mod options;
pub mod phys;
mod view;

pub use neo_3dgui::Paint;
use neo_3dgui::{cos, heading, isqrt, sin, turn_to, ONE};
pub use neo_3dsound::Sfx;
use neo_trophy::{Pair, DAY_ONE};
pub use options::Options;
use phys::{meet, Body, FINE, FIXED};
pub use view::{draw, PenOf};

pub const VERSION: &str = "0.2";

/// The window's inside.
pub const W: i32 = 640;
pub const H: i32 = 400;
/// The arena, in tiles; the Sava is behind the wall at row 0.
pub const COLS: i32 = 28;
pub const ROWS: i32 = 20;
/// A tile is 256 units, about two metres.
pub const T: i32 = 256;
const FIELD: (i32, i32, i32, i32) = (0, 0, COLS * T, ROWS * T);
/// Game ticks a second.
pub const HZ: u32 = 50;
/// The river's wall is low: shots pass over it, to the boats.
const LOW_WALL: i32 = 90;
/// How high the cockpit is, and the gun a little under it.
const EYE_Z: i32 = 150;
const GUN_Z: i32 = 125;
/// The lens: pixels at one unit away (88 degrees across).
pub const FOCAL: i32 = 330;
/// How far up or down you can look, in pixels.
const PITCH: i32 = 90;
/// How near to the crosshair a droid has to be for the gun to help: 6
/// degrees.
const HELP: i32 = 68;
/// The gun stops at 100 and fires again under this.
const COOL: i32 = 40;

/// Sounds waiting for the program, at most this many a tick.
pub const SOUNDS: usize = 16;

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
    /// Its radius, how high it is, how heavy with the full physics.
    fn body(self) -> (i32, i32, i32) {
        match self {
            PropKind::Barrier => (85, 90, 14),
            PropKind::Lamp => (24, 400, FIXED),
            PropKind::Kiosk => (125, 240, 160),
            PropKind::Container => (150, 200, 90),
            PropKind::Glass => (100, 230, FIXED),
            PropKind::Boat => (170, 170, FIXED),
        }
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
    pub b: Body,
    pub hp: i32,
    pub heading: i32,
    /// How far it has tipped over (a broken lamp), and how fast.
    pub tip: i32,
    pub tipping: i32,
}

const NO_PROP: Prop = Prop { kind: PropKind::Barrier, b: Body::ZERO, hp: 0, heading: 0, tip: 0, tipping: 0 };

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

/// Belgrade Waterfront: boats behind the river's wall, the glass of the
/// promenade along it, lamps, kiosks, containers and barriers on the
/// square. Half tiles, and which way each is turned.
const LAYOUT: [(PropKind, i32, i32, i32); 24] = [
    (PropKind::Boat, 9, -5, 60),
    (PropKind::Boat, 27, -6, 0),
    (PropKind::Boat, 45, -5, -90),
    (PropKind::Glass, 5, 1, 0),
    (PropKind::Glass, 13, 1, 0),
    (PropKind::Glass, 21, 1, 0),
    (PropKind::Glass, 35, 1, 0),
    (PropKind::Glass, 43, 1, 0),
    (PropKind::Glass, 51, 1, 0),
    (PropKind::Lamp, 10, 9, 0),
    (PropKind::Lamp, 28, 7, 0),
    (PropKind::Lamp, 46, 9, 0),
    (PropKind::Lamp, 16, 30, 0),
    (PropKind::Lamp, 40, 30, 0),
    (PropKind::Kiosk, 12, 20, 0),
    (PropKind::Kiosk, 44, 20, 0),
    (PropKind::Container, 28, 17, 300),
    (PropKind::Container, 5, 33, 900),
    (PropKind::Container, 51, 33, 1200),
    (PropKind::Barrier, 20, 15, 200),
    (PropKind::Barrier, 36, 15, -200),
    (PropKind::Barrier, 19, 26, 0),
    (PropKind::Barrier, 37, 26, 0),
    (PropKind::Barrier, 28, 24, 1024),
];

/// What lies on the floor and works when driven over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadKind {
    Jump,
    Shield,
    Spikes,
}
/// The pads and their middles, in units.
pub const PADS: [(PadKind, i32, i32); 7] = [
    (PadKind::Jump, 8 * T, 7 * T),
    (PadKind::Jump, 20 * T, 7 * T),
    (PadKind::Jump, 14 * T, 15 * T),
    (PadKind::Shield, 3 * T, 11 * T),
    (PadKind::Shield, 25 * T, 11 * T),
    (PadKind::Spikes, 11 * T, 10 * T),
    (PadKind::Spikes, 17 * T, 10 * T),
];
/// Half a pad.
pub const PAD: i32 = 110;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shot {
    #[default]
    Mine,
    Droid,
    /// It turns after you, and can be shot.
    Rocket,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Bolt {
    pub at: [i32; 3],
    pub v: [i32; 3],
    /// Where a rocket flies to.
    pub heading: i32,
    /// Ticks left; 0 is a free slot.
    pub life: i32,
    pub kind: Shot,
}

/// The droids.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Foe {
    #[default]
    Bumblebee,
    Hornet,
    Ironclad,
}
impl Foe {
    pub const ALL: [Foe; 3] = [Foe::Bumblebee, Foe::Hornet, Foe::Ironclad];
    pub fn name(self) -> Pair {
        match self {
            Foe::Bumblebee => ("Bumbar", "Bumblebee"),
            Foe::Hornet => ("Stršljen", "Hornet"),
            Foe::Ironclad => ("Oklopnik", "Ironclad"),
        }
    }
    /// The height of its middle.
    pub fn middle(self) -> i32 {
        match self {
            Foe::Bumblebee => 90,
            Foe::Hornet => 90,
            Foe::Ironclad => 80,
        }
    }
    fn score(self) -> u32 {
        [100, 250, 400][self as usize]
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
}

/// A piece of something broken, or smoke.
#[derive(Clone, Copy, Debug, Default)]
pub struct Debris {
    pub b: Body,
    pub spin: i32,
    pub life: i32,
    pub colour: u32,
    pub smoke: bool,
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
            Robot::Fast => 27 << FINE,
            Robot::Medium => 22 << FINE,
            Robot::Slow => 17 << FINE,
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

/// Dijana's hints (H); each one used counts.
const HINTS: [Pair; 6] = [
    ("Stani iza kioska: hici ne prolaze kroz njega.", "Stand behind a kiosk: shots do not go through it."),
    ("Pucaj na raketu: puca kao i droid.", "Shoot at the rocket: it bursts like a droid."),
    ("Zeleni jastučić popravlja štit.", "The green pad mends your shield."),
    ("Plavi jastučić te baca. Doskoči na droida.", "The blue pad throws you. Land on a droid."),
    ("Pusti top da se ohladi pre crvenog.", "Let the gun cool before it is red."),
    ("Droid odbačen na šiljke je gotov droid.", "A droid thrown on the spikes is a finished droid."),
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
    /// Other upgrade cards, once a day (step 1644).
    Again,
    Num(u8),
}

/// What is held this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    /// -1, 0 or 1: ahead, to the right, turning right.
    pub ahead: i32,
    pub side: i32,
    pub turn: i32,
    /// From the mouse: steps of the heading to the right, pixels up.
    pub look: i32,
    pub up: i32,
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
    pub shots: u32,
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
    /// The full physics (step 1633): things are pushed, thrown and tip
    /// over. The simple one only lets the pieces fall.
    pub full: bool,
    pub robot: Robot,
    pub pick: usize,
    pub me: Body,
    pub heading: i32,
    /// How fast it turns, in 1 / 16 steps.
    pub turning: i32,
    /// Looking up, in pixels.
    pub pitch: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub speed: i32,
    pub second: bool,
    /// The gun's heat in 1 / 2 parts of 100, and whether it is stopped.
    pub heat: i32,
    pub hot: bool,
    pub cool: i32,
    pub cool2: i32,
    pub blast: i32,
    pub hurt: i32,
    /// The walk of the cockpit, for its sway.
    pub walked: i32,
    pub score: u32,
    pub props: [Prop; 24],
    pub drones: [Drone; DRONES],
    pub bolts: [Bolt; BOLTS],
    pub debris: [Debris; DEBRIS],
    /// The upgrades taken this day, the cards on the table (step 1644).
    pub boosts: [u8; boosts::BOOSTS],
    pub cards: [u8; boosts::BOOSTS],
    pub n_cards: usize,
    /// 0 three drawn, 1 always the same three, 2 all.
    pub offer: u8,
    /// Sound on screen: names and arrows for whoever does not hear.
    pub captions: bool,
    pub redrawn: bool,
    /// Ticks in which the new screen takes nothing.
    pub wait: i32,
    /// What each robot had the last time, a bit each.
    pub last: [u16; 3],
    built: u16,
    mend: i32,
    /// Ticks until each pad works again.
    pub pads: [i32; PADS.len()],
    pub stats: Stats,
    /// The awards earned this day, bit k = `DAY_ONE[k]`.
    pub awards: u32,
    /// The hint showing, and for how long.
    pub hint: Option<Pair>,
    pub hint_ticks: i32,
    /// The line in the middle of the view.
    pub note: Option<Pair>,
    pub note_ticks: i32,
    pub ticks: u64,
    pub idle: u32,
    /// The demo's driver plays (the attract mode, the tests).
    pub autopilot: bool,
    /// Sound on screen (step 1645): the last sounds you act on, where they
    /// were and how long they still show.
    pub shown: [(Sfx, i32, i32, i32); 3],
    /// The sounds of this tick and where they are (`take_sounds`).
    pub sounds: [(Sfx, i32, i32); SOUNDS],
    pub n_sounds: usize,
    rng: Rng,
    hint_next: usize,
}

impl Game {
    pub fn new(seed: u32, sr: bool) -> Game {
        Game::with(seed, sr, true)
    }
    /// With the full or the simple physics.
    pub fn with(seed: u32, sr: bool, full: bool) -> Game {
        let mut g = Game {
            phase: Phase::Title,
            paused: false,
            sr,
            hard: false,
            full,
            robot: Robot::Medium,
            pick: 1,
            me: Body::ZERO,
            heading: 0,
            turning: 0,
            pitch: 0,
            hp: 0,
            max_hp: 0,
            speed: 0,
            second: false,
            heat: 0,
            hot: false,
            cool: 0,
            cool2: 0,
            blast: 0,
            hurt: 0,
            walked: 0,
            score: 0,
            props: [NO_PROP; 24],
            drones: [Drone::default(); DRONES],
            bolts: [Bolt::default(); BOLTS],
            debris: [Debris::default(); DEBRIS],
            boosts: [0; boosts::BOOSTS],
            cards: [0; boosts::BOOSTS],
            n_cards: 0,
            offer: 0,
            captions: false,
            redrawn: false,
            wait: 0,
            last: [0; 3],
            built: 0,
            mend: 0,
            pads: [0; PADS.len()],
            stats: Stats::default(),
            awards: 0,
            hint: None,
            hint_ticks: 0,
            note: None,
            note_ticks: 0,
            ticks: 0,
            idle: 0,
            autopilot: false,
            shown: [(Sfx::Zap, 0, 0, 0); 3],
            sounds: [(Sfx::Zap, 0, 0); SOUNDS],
            n_sounds: 0,
            rng: Rng::new(seed),
            hint_next: 0,
        };
        g.new_day();
        g
    }

    /// A game that plays itself from the second round, where every way to
    /// fight is seen (the attract mode, the speed test, `ARENA22 SIM`).
    pub fn attract(seed: u32, sr: bool) -> Game {
        Game::demo(seed, sr, true)
    }
    fn demo(seed: u32, sr: bool, full: bool) -> Game {
        let mut g = Game::with(seed, sr, full);
        g.start_round(3);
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
        for (p, &(kind, x, y, heading)) in self.props.iter_mut().zip(LAYOUT.iter()) {
            let (r, tall, mass) = kind.body();
            let mass = if self.full { mass } else { FIXED };
            let b = Body::new(x * T / 2, y * T / 2, r, tall, mass);
            *p = Prop { kind, b, hp: kind.hp(), heading, tip: 0, tipping: 0 };
        }
        self.max_hp = self.robot.hp();
        self.hp = self.max_hp;
        self.speed = self.robot.speed();
        self.second = false;
        self.boosts = [0; boosts::BOOSTS];
        self.built = 0;
        self.redrawn = false;
        self.mend = 0;
        self.stats = Stats::default();
        self.awards = 0;
        self.score = 0;
        self.hint = None;
        self.place();
    }

    /// The full or the simple physics from now on.
    pub fn set_physics(&mut self, full: bool) {
        self.full = full;
        for p in &mut self.props {
            p.b.mass = if full { p.kind.body().2 } else { FIXED };
            p.b.v = [0; 3];
        }
    }

    /// The robot at its gate, looking over the square to the river.
    fn place(&mut self) {
        self.me = Body::new(COLS * T / 2, (ROWS - 2) * T, 80, 170, 40);
        self.heading = 3072;
        self.turning = 0;
        self.pitch = 0;
    }

    fn start_round(&mut self, n: u8) {
        self.place();
        self.hp = self.max_hp;
        self.heat = 0;
        self.hot = false;
        self.cool = 0;
        self.cool2 = 0;
        self.blast = 0;
        self.hurt = 0;
        self.bolts = [Bolt::default(); BOLTS];
        self.drones = [Drone::default(); DRONES];
        self.pads = [0; PADS.len()];
        self.stats.hit_this_round = false;
        let (bees, hornets, tanks) = match n {
            1 => (4, 0, 0),
            2 => (4, 2, 0),
            _ => (4, 2, 2),
        };
        let more = if self.hard { 2 } else { 0 };
        for i in 0..(bees + hornets + tanks + more).min(DRONES) {
            let kind = match i {
                i if i < tanks => Foe::Ironclad,
                i if i < tanks + hornets => Foe::Hornet,
                _ => Foe::Bumblebee,
            };
            // From the far half, left and right.
            let left = i % 2 == 0;
            let x = if left { 2 * T } else { (COLS - 2) * T } + self.rng.below(3) as i32 * T;
            let y = 2 * T + self.rng.below(8) as i32 * T;
            let (r, tall, mass, hp) = match kind {
                Foe::Bumblebee => (62, 150, 10, 1),
                Foe::Hornet => (80, 180, 12, 1),
                Foe::Ironclad => (130, 170, 70, 3),
            };
            let mut b = Body::new(x.min((COLS - 1) * T), y, r, tall, mass);
            if kind == Foe::Hornet {
                b.lift(HOVER);
            }
            let hp = hp + if self.hard { 1 } else { 0 };
            let reload = 100 + self.rng.below(90) as i32;
            self.drones[i] = Drone { kind, b, hp, heading: 1024, reload, alive: true, stun: 0 };
        }
        let r = (n - 1) as usize;
        self.stats.tries[r] = self.stats.tries[r].saturating_add(1);
        self.phase = Phase::Round(n);
        self.say(match n {
            1 => ("Bumbari dolaze. Ne daj da te udare.", "Bumblebees ahead. Do not let them ram you."),
            2 => ("Stršljen se pojavio. Pazi na rakete.", "A Hornet has come. Watch for its rockets."),
            _ => ("Oklopnici na trgu. Tri pogotka za svakog.", "Ironclads on the square. Three hits each."),
        });
    }

    /// A line in the middle of the view for three seconds.
    fn say(&mut self, p: Pair) {
        self.note = Some(p);
        self.note_ticks = 3 * HZ as i32;
    }

    fn earn(&mut self, k: usize) {
        if self.phase != Phase::Attract {
            if self.awards & 1 << k == 0 {
                self.sound(Sfx::Award, self.me.x(), self.me.y());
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
            if s.told() {
                // The same kind takes its old row, a new one the oldest.
                let k = (0..3).find(|&k| self.shown[k].0 == s && self.shown[k].3 > 0);
                let k = k.unwrap_or_else(|| (0..3).min_by_key(|&k| self.shown[k].3).unwrap_or(0));
                self.shown[k] = (s, x, y, 45);
            }
        }
    }

    /// The engines of the three nearest droids, a breath each (step 1645).
    fn engines(&mut self) {
        const EVERY: u64 = 28;
        let me = self.me;
        let mut near = [None::<(i32, usize)>; 3];
        for (k, d) in self.drones.iter().enumerate().filter(|(_, d)| d.alive) {
            let far = dist2(d.b.x() - me.x(), d.b.y() - me.y());
            if far < (11 * T).pow(2) {
                let last = near[2];
                if last.is_none_or(|(f, _)| far < f) {
                    near[2] = Some((far, k));
                    near.sort_unstable_by_key(|n| n.map_or(i32::MAX, |n| n.0));
                }
            }
        }
        for (_, k) in near.into_iter().flatten() {
            // Not all in the same moment.
            if (self.ticks + k as u64 * 9) % EVERY == 0 {
                let d = self.drones[k];
                let s = match d.kind {
                    Foe::Bumblebee => Sfx::Bee,
                    Foe::Hornet => Sfx::Rotor,
                    Foe::Ironclad => Sfx::Tracks,
                };
                self.sound(s, d.b.x(), d.b.y());
            }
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
                    self.last = self.builds();
                    self.robot = Robot::ALL[self.pick % 3];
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
                // A key marks, only Enter takes: whoever still holds the
                // fire key has taken nothing.
                Key::Left | Key::Right | Key::Up | Key::Down => {
                    let n = self.n_cards.max(1);
                    let row = if n > 3 { 4 } else { 1 };
                    let by = match k {
                        Key::Left => n - 1,
                        Key::Right => 1,
                        Key::Up => n - row,
                        _ => row,
                    };
                    self.pick = (self.pick + by) % n;
                }
                Key::Num(m) if (1..=self.n_cards).contains(&(m as usize)) => self.pick = m as usize - 1,
                Key::Again => self.draw_again(),
                Key::Enter => self.take(n),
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

    /// A click in the window: picks on the title and the upgrades. In a
    /// round the buttons are in `Input`.
    pub fn click(&mut self, x: i32, y: i32) {
        self.idle = 0;
        let row = |i: usize| (W / 2 - 220 + i as i32 * 150, 200, 140, 90);
        match self.phase {
            Phase::Upgrade(n) => {
                if self.wait > 0 {
                } else if boosts::inside(boosts::NEXT, x, y) {
                    self.take(n);
                } else if boosts::inside(boosts::AGAIN, x, y) {
                    self.draw_again();
                } else if let Some(i) = (0..self.n_cards).find(|&i| boosts::inside(boosts::card(self.n_cards, i), x, y))
                {
                    self.pick = i;
                }
            }
            Phase::Title => {
                for i in 0..3 {
                    let (bx, by, bw, bh) = row(i);
                    if (bx..bx + bw).contains(&x) && (by..by + bh).contains(&y) {
                        let again = self.pick == i;
                        self.pick = i;
                        if again {
                            self.key(Key::Enter);
                        }
                        return;
                    }
                }
            }
            Phase::Round(_) if !self.paused => {}
            _ => {
                self.key(Key::Enter);
            }
        }
    }

    /// One tick (1/50 s) of the game with `input` held.
    pub fn step(&mut self, input: Input) {
        self.ticks += 1;
        self.idle = self.idle.saturating_add(1);
        if self.phase == Phase::Title && self.idle > 6 * HZ {
            *self = Game::demo(self.rng.next_u32(), self.sr, self.full);
            return;
        }
        if self.paused {
            return;
        }
        // The pieces fall in every phase.
        for d in self.debris.iter_mut().filter(|d| d.life > 0) {
            d.life -= 1;
            if d.smoke {
                d.b.lift(d.b.z() + 3);
            } else {
                d.b.go(FIELD, 7);
                d.b.rub(13);
                if !d.b.on_floor() {
                    d.spin += 90;
                }
            }
        }
        for t in [
            &mut self.hint_ticks,
            &mut self.note_ticks,
            &mut self.hurt,
            &mut self.blast,
            &mut self.cool,
            &mut self.cool2,
            &mut self.wait,
        ]
        .into_iter()
        .chain(self.shown.iter_mut().map(|s| &mut s.3))
        {
            *t = (*t - 1).max(0);
        }
        if self.hint_ticks == 0 {
            self.hint = None;
        }
        if self.note_ticks == 0 {
            self.note = None;
        }
        let n = match self.phase {
            Phase::Round(n) => n,
            Phase::Attract => 0,
            _ => return,
        };
        let input = if self.autopilot { self.auto_input() } else { input };
        self.move_robot(input);
        self.fire(input);
        self.move_drones();
        self.move_props();
        self.touch();
        self.use_pads();
        self.move_bolts();
        self.boosts_work();
        self.engines();
        if n == 0 {
            // The demo starts over when it ends.
            if self.hp <= 0 || self.drones.iter().all(|d| !d.alive) {
                let seed = self.rng.next_u32();
                *self = Game::demo(seed, self.sr, self.full);
            }
            return;
        }
        if self.hp <= 0 {
            self.sound(Sfx::Crash, self.me.x(), self.me.y());
            self.phase = Phase::Lost(n);
            return;
        }
        if self.drones.iter().all(|d| !d.alive) {
            self.round_won(n);
        }
    }

    fn round_won(&mut self, n: u8) {
        self.sound(Sfx::Win, self.me.x(), self.me.y());
        if n == 1 {
            self.earn(0);
        }
        if !self.stats.hit_this_round {
            self.stats.clean_rounds += 1;
            self.score += 500;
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
            self.wait = boosts::FIRST_WAIT;
            self.deal(false);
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

    fn nearest(&self) -> Option<&Drone> {
        let (x, y) = (self.me.x(), self.me.y());
        self.drones.iter().filter(|d| d.alive).min_by_key(|d| dist2(d.b.x() - x, d.b.y() - y))
    }

    /// The demo's driver: turns to the nearest droid, keeps its distance,
    /// steps aside, and lets the gun cool.
    pub fn auto_input(&self) -> Input {
        let Some(d) = self.nearest() else { return Input::default() };
        let (dx, dy) = (d.b.x() - self.me.x(), d.b.y() - self.me.y());
        let off = turn_to(self.heading, heading(dx, dy));
        let far = dist2(dx, dy);
        let aside = if self.ticks / 60 % 2 == 0 { 1 } else { -1 };
        let slow = self.me.v[0].abs() + self.me.v[1].abs() < 40;
        Input {
            ahead: if far > (6 * T).pow(2) {
                1
            } else if far < (3 * T).pow(2) {
                -1
            } else {
                0
            },
            side: if slow || far < (8 * T).pow(2) { aside } else { 0 },
            look: off.clamp(-50, 50),
            fire: off.abs() < 100 && far < (12 * T).pow(2) && self.heat < 160,
            fire2: self.second && far < (2 * T).pow(2),
            ..Input::default()
        }
    }

    fn move_robot(&mut self, i: Input) {
        // The keys turn faster the longer they are held.
        let want = i.turn.clamp(-1, 1) * 40 * 16;
        self.turning += (want - self.turning) / if want == 0 { 3 } else { 8 };
        self.heading = (self.heading + self.turning / 16 + i.look) & (neo_3dgui::TURN - 1);
        self.pitch = (self.pitch + i.up).clamp(-PITCH, PITCH);
        let (s, c) = (sin(self.heading), cos(self.heading));
        // Backwards and sideways a little slower; two ways at once no faster.
        let part = if i.ahead != 0 && i.side != 0 { 181 } else { 256 };
        let ahead = i.ahead.clamp(-1, 1) * self.speed * part / 256 * if i.ahead < 0 { 12 } else { 16 } / 16;
        let side = i.side.clamp(-1, 1) * self.speed * part / 256 * 13 / 16;
        let go = [(c * ahead - s * side) / ONE, (s * ahead + c * side) / ONE];
        // Its weight: on the floor it takes a moment, in the air hardly any.
        let slow = if self.me.on_floor() { 7 } else { 40 };
        for (v, go) in self.me.v.iter_mut().zip(go) {
            let d = go - *v;
            *v += if d.abs() < slow { d.signum() } else { d / slow };
        }
        let falling = -self.me.v[2];
        let hit = self.me.go(FIELD, 4);
        if hit > 150 {
            self.sound(Sfx::Thud, self.me.x(), self.me.y());
        }
        if self.me.on_floor() {
            self.me.v[2] = 0;
            self.walked += (self.me.v[0].abs() + self.me.v[1].abs()) / 8;
            if self.full && falling > 250 {
                // Landing shakes what stands near.
                self.throw_all([self.me.x(), self.me.y(), 0], 2 * T, 900, false);
            }
        }
    }

    /// The droid the gun helps with now, if one is near the crosshair.
    pub fn target(&self) -> Option<usize> {
        let (x, y) = (self.me.x(), self.me.y());
        let near = |d: &Drone| dist2(d.b.x() - x, d.b.y() - y);
        (0..DRONES)
            .filter(|&k| {
                let d = &self.drones[k];
                let off = turn_to(self.heading, heading(d.b.x() - x, d.b.y() - y)).abs();
                // A near one is wider than the cone.
                let wide = d.b.r * 652 / (isqrt(near(d) as u32) as i32).max(1);
                d.alive && off < HELP.max(wide) && near(d) < (16 * T).pow(2)
            })
            .min_by_key(|&k| near(&self.drones[k]))
    }

    fn fire(&mut self, i: Input) {
        // The cooling: a fifth more for each.
        let more = if self.ticks % 5 == 0 { self.level(boosts::COOLING) } else { 0 };
        self.heat = (self.heat - 1 - more).max(0);
        let me = self.me.at();
        if self.hot && self.heat < COOL * 2 {
            self.hot = false;
            self.sound(Sfx::Ready, me[0], me[1]);
        }
        if i.fire && self.hot && self.ticks % 20 == 0 {
            self.sound(Sfx::Click, me[0], me[1]);
        }
        if i.fire && self.cool == 0 && !self.hot {
            self.cool = boosts::gun_wait(self.level(boosts::LOADER));
            self.heat += 19;
            if self.heat >= 200 {
                self.heat = 200;
                self.hot = true;
                self.sound(Sfx::Steam, me[0], me[1]);
                self.say(("Top je pregrejan. Sačekaj da se ohladi.", "The gun is too hot. Wait for it to cool."));
            }
            const FAST: i32 = 96;
            let (c, s) = (cos(self.heading), sin(self.heading));
            let from = [me[0] + c * 60 / ONE, me[1] + s * 60 / ONE, me[2] + GUN_Z];
            // Where you look, or at the droid by the crosshair.
            let to = match self.target() {
                Some(k) => {
                    let d = &self.drones[k];
                    let far = isqrt(dist2(d.b.x() - from[0], d.b.y() - from[1]) as u32) as i32;
                    // Where it will be when the shot is there.
                    let on = |v: i32| v * (far / FAST) >> FINE;
                    [
                        d.b.x() + on(d.b.v[0]) - from[0],
                        d.b.y() + on(d.b.v[1]) - from[1],
                        d.b.z() + d.kind.middle() - from[2],
                    ]
                }
                None => [c, s, self.pitch * ONE / FOCAL],
            };
            self.shoot(from, long(to, FAST), Shot::Mine);
            self.stats.shots += 1;
            self.sound(Sfx::Zap, me[0], me[1]);
        }
        if i.fire2 && self.second && self.cool2 == 0 {
            // The wave: everything near goes down, droids and objects.
            self.cool2 = boosts::wave_wait(self.level(boosts::WAVE));
            self.blast = 16;
            self.sound(Sfx::Wave, me[0], me[1]);
            let reach = (T * 5 / 2).pow(2);
            for k in 0..DRONES {
                let d = self.drones[k];
                if d.alive && dist2(d.b.x() - me[0], d.b.y() - me[1]) < reach {
                    self.hit_drone(k, 2);
                }
            }
            for k in 0..self.props.len() {
                let p = self.props[k];
                if p.hp > 0 && dist2(p.b.x() - me[0], p.b.y() - me[1]) < reach {
                    self.hit_prop(k, 2);
                }
            }
            self.throw_all(me, T * 5 / 2, 2600, false);
        }
    }

    fn shoot(&mut self, at: [i32; 3], v: [i32; 3], kind: Shot) {
        if let Some(b) = self.bolts.iter_mut().find(|b| b.life == 0) {
            let life = if kind == Shot::Rocket { 6 } else { 2 } * HZ as i32;
            *b = Bolt { at, v, heading: heading(v[0], v[1]), life, kind };
        }
    }

    fn move_drones(&mut self) {
        let me = self.me.at();
        for k in 0..DRONES {
            let mut d = self.drones[k];
            if !d.alive {
                continue;
            }
            let (dx, dy) = (me[0] - d.b.x(), me[1] - d.b.y());
            let to = heading(dx, dy);
            let far = isqrt(dist2(dx, dy) as u32) as i32;
            // Which way each goes round you.
            let round = if k % 2 == 0 { 1 } else { -1 };
            let (way, speed, turn) = match d.kind {
                // Straight at you, weaving.
                Foe::Bumblebee => {
                    let weave = sin((self.ticks as i32 * 40 + k as i32 * 700) & 4095) * 500 / ONE;
                    (to + if far > 2 * T { weave } else { 0 }, if self.hard { 17 } else { 13 }, 60)
                }
                // Round you, five to eight tiles away.
                Foe::Hornet => {
                    let out = if far < 5 * T {
                        1700
                    } else if far > 8 * T {
                        300
                    } else {
                        1024
                    };
                    (to + out * round, 11, 40)
                }
                Foe::Ironclad => (to, if far > 4 * T { 6 } else { 0 }, 14),
            };
            if d.stun > 0 {
                d.stun -= 1;
            } else {
                d.heading += turn_to(d.heading, way).clamp(-turn, turn);
                d.heading &= neo_3dgui::TURN - 1;
                let go = [cos(d.heading) * speed / (ONE >> FINE), sin(d.heading) * speed / (ONE >> FINE)];
                for (v, go) in d.b.v.iter_mut().zip(go) {
                    *v += (go - *v) / 10;
                }
            }
            if d.kind == Foe::Hornet {
                // It holds its height on its wings.
                let z = HOVER + sin((self.ticks as i32 * 30 + k as i32 * 900) & 4095) * 30 / ONE;
                d.b.v[2] += ((z - d.b.z()) / 2).clamp(-20, 20) + 10 - d.b.v[2] / 6;
            }
            if d.b.go(FIELD, 8) > 40 {
                // Off the wall: it looks for another way.
                d.heading = (d.heading + 1500) & (neo_3dgui::TURN - 1);
            }
            d.reload -= 1;
            // It tells you half a second before (step 1645).
            if d.reload == 24 && far < 14 * T {
                match d.kind {
                    Foe::Hornet => self.sound(Sfx::Lock, d.b.x(), d.b.y()),
                    Foe::Ironclad => self.sound(Sfx::Charge, d.b.x(), d.b.y()),
                    Foe::Bumblebee => {}
                }
            }
            if d.reload <= 0 && far < 14 * T && d.kind != Foe::Bumblebee {
                let from = [d.b.x(), d.b.y(), d.b.z() + d.kind.middle()];
                let at = [me[0] - from[0], me[1] - from[1], me[2] + 90 - from[2]];
                if d.kind == Foe::Hornet {
                    d.reload = if self.hard { 130 } else { 190 };
                    self.shoot(from, long(at, 17), Shot::Rocket);
                    self.sound(Sfx::Launch, from[0], from[1]);
                } else if turn_to(d.heading, to).abs() < 100 {
                    d.reload = if self.hard { 70 } else { 110 };
                    self.shoot(from, long(at, 44), Shot::Droid);
                    self.sound(Sfx::Cannon, from[0], from[1]);
                }
            }
            self.drones[k] = d;
        }
    }

    /// Pushed things slide, broken lamps fall over.
    fn move_props(&mut self) {
        for p in self.props.iter_mut().filter(|p| p.kind != PropKind::Boat) {
            if p.b.mass < FIXED && p.b.v != [0; 3] {
                p.b.go(FIELD, 5);
                p.b.rub(13);
                // A slide turns it.
                p.heading += (p.b.v[0] - p.b.v[1]) / 24;
            }
            if p.tipping > 0 {
                p.tip += p.tipping;
                p.tipping += 1 + p.tip / 60;
                if p.tip >= 1000 {
                    p.tip = 1000;
                    // It bounces once.
                    p.tipping = if p.tipping > 70 { -12 } else { 0 };
                }
            } else if p.tipping < 0 {
                p.tip += p.tipping;
                p.tipping += 3;
                p.tipping += i32::from(p.tipping == 0);
            }
        }
    }

    /// Whoever touches whom.
    fn touch(&mut self) {
        // You and the droids.
        for k in 0..DRONES {
            let mut d = self.drones[k];
            if !d.alive {
                continue;
            }
            let (dx, dy) = (d.b.x() - self.me.x(), d.b.y() - self.me.y());
            let over = self.me.z() - d.b.z();
            if self.me.v[2] < -40 && over > d.b.tall / 2 && over < d.b.tall + 30 && dist2(dx, dy) < (d.b.r + 80).pow(2)
            {
                // Landed on it.
                self.me.v[2] = 200;
                self.hit_drone(k, 3);
                continue;
            }
            if meet(&mut self.me, &mut d.b, 6).is_some() {
                if d.kind == Foe::Bumblebee {
                    self.hurt_robot(1);
                    d.b.throw((dx, dy), 1600, 600);
                    d.stun = 25;
                }
                self.drones[k] = d;
            }
            for j in k + 1..DRONES {
                let (a, b) = self.drones.split_at_mut(j);
                if b[0].alive {
                    meet(&mut a[k].b, &mut b[0].b, 8);
                }
            }
        }
        // Everything and the objects.
        for k in 0..self.props.len() {
            let mut p = self.props[k];
            if p.hp <= 0 || p.kind == PropKind::Boat {
                continue;
            }
            let hard = meet(&mut self.me, &mut p.b, 3).unwrap_or(0);
            if hard > 120 {
                self.sound(Sfx::Thud, p.b.x(), p.b.y());
            }
            for d in self.drones.iter_mut().filter(|d| d.alive) {
                if meet(&mut d.b, &mut p.b, 6).is_some() && d.kind != Foe::Ironclad {
                    // It goes round.
                    d.heading += 40;
                }
            }
            self.props[k] = p;
            for j in k + 1..self.props.len() {
                let (a, b) = self.props.split_at_mut(j);
                if b[0].hp > 0 && (a[k].b.v != [0; 3] || b[0].b.v != [0; 3]) {
                    meet(&mut a[k].b, &mut b[0].b, 6);
                }
            }
        }
    }

    fn use_pads(&mut self) {
        let on = |b: &Body, x: i32, y: i32| b.on_floor() && (b.x() - x).abs() < PAD && (b.y() - y).abs() < PAD;
        for (k, &(kind, x, y)) in PADS.iter().enumerate() {
            self.pads[k] = (self.pads[k] - 1).max(0);
            if on(&self.me, x, y) && self.pads[k] == 0 {
                match kind {
                    PadKind::Jump => {
                        self.me.v[2] = boosts::jump(self.level(boosts::JUMP));
                        self.pads[k] = 20;
                        self.sound(Sfx::Spring, x, y);
                    }
                    PadKind::Shield if self.hp < self.max_hp => {
                        let l = self.level(boosts::PADS_BETTER);
                        self.hp = (self.hp + 3 + l).min(self.max_hp);
                        self.pads[k] = boosts::pad_wait(l);
                        self.sound(Sfx::Mend, x, y);
                        self.say(("Štit je popravljen.", "The shield is mended."));
                    }
                    PadKind::Shield => {}
                    PadKind::Spikes => self.hurt_robot(1),
                }
            }
            if kind == PadKind::Spikes {
                for d in 0..DRONES {
                    // Only the thrown ones: a steering droid goes round.
                    if self.drones[d].alive && self.drones[d].stun > 0 && on(&self.drones[d].b, x, y) {
                        self.hit_drone(d, 3);
                    }
                }
            }
        }
    }

    fn hurt_robot(&mut self, n: i32) {
        if self.hurt > 0 {
            return;
        }
        self.hp -= n;
        self.hurt = 40;
        self.sound(Sfx::Hurt, self.me.x(), self.me.y());
        self.stats.hit_this_round = true;
    }

    fn move_bolts(&mut self) {
        let turn = boosts::rocket_turn(self.level(boosts::JAMMER));
        let me = self.me.at();
        for k in 0..BOLTS {
            let mut b = self.bolts[k];
            if b.life == 0 {
                continue;
            }
            b.life -= 1;
            if b.kind == Shot::Rocket {
                // It turns after you, a little at a time.
                let to = heading(me[0] - b.at[0], me[1] - b.at[1]);
                b.heading += turn_to(b.heading, to).clamp(-turn, turn);
                let h = b.heading;
                let up = (me[2] + 90 - b.at[2]).clamp(-4, 4);
                b.v = [cos(h) * 17 / ONE, sin(h) * 17 / ONE, up];
                if b.life % 3 == 0 {
                    self.smoke(b.at);
                }
            }
            // Fast ones in small steps, so nothing is jumped over.
            let long = b.v[0].abs().max(b.v[1].abs());
            let steps = long / 32 + 1;
            for s in 0..steps {
                let part = |v: i32| v * (s + 1) / steps - v * s / steps;
                for i in 0..3 {
                    b.at[i] += part(b.v[i]);
                }
                if self.lands(k, &b) {
                    if b.kind == Shot::Rocket {
                        self.boom(b.at, T * 3 / 2);
                    }
                    b.life = 0;
                    break;
                }
            }
            self.bolts[k].at = b.at;
            self.bolts[k].v = b.v;
            self.bolts[k].heading = b.heading;
            // Another shot may have ended it.
            self.bolts[k].life = self.bolts[k].life.min(b.life);
        }
    }

    /// Whether the shot `k`, now `b`, hit something, and what that does.
    fn lands(&mut self, k: usize, b: &Bolt) -> bool {
        let [x, y, z] = b.at;
        let high = if y < 0 { LOW_WALL } else { 3 * T };
        if z < 0 || x < 0 || x > COLS * T || y > ROWS * T || y < -5 * T || (y < 0 && y > -100 && z < high) {
            return true;
        }
        let into = |c: &Body, more: i32| {
            z >= c.z() - more && z <= c.z() + c.tall + more && dist2(c.x() - x, c.y() - y) < (c.r + more).pow(2)
        };
        if b.kind != Shot::Mine {
            if into(&self.me, if b.kind == Shot::Rocket { 45 } else { 10 }) {
                self.hurt_robot(1);
                if self.full {
                    self.me.throw((b.v[0], b.v[1]), 2400, 0);
                }
                return true;
            }
        } else {
            if let Some(d) = (0..DRONES).find(|&d| self.drones[d].alive && into(&self.drones[d].b, 14)) {
                if self.full {
                    self.drones[d].b.throw((b.v[0], b.v[1]), 900, 0);
                }
                self.hit_drone(d, 1 + self.level(boosts::DAMAGE));
                return true;
            }
            // A rocket in the way.
            if let Some(r) = (0..BOLTS).find(|&r| {
                let o = &self.bolts[r];
                r != k
                    && o.life > 0
                    && o.kind == Shot::Rocket
                    && dist2(o.at[0] - x, o.at[1] - y) < 70 * 70
                    && (o.at[2] - z).abs() < 80
            }) {
                self.bolts[r].life = 0;
                self.score += 50;
                self.boom(self.bolts[r].at, T);
                return true;
            }
        }
        if let Some(p) = (0..self.props.len()).find(|&p| self.props[p].hp > 0 && into(&self.props[p].b, 0)) {
            if self.full {
                self.props[p].b.throw((b.v[0], b.v[1]), 700, 0);
            }
            // Only your own shots are harder.
            let more = if b.kind == Shot::Mine { self.level(boosts::DAMAGE) } else { 0 };
            self.hit_prop(p, 1 + more);
            return true;
        }
        false
    }

    /// A burst that throws what is near.
    fn boom(&mut self, at: [i32; 3], reach: i32) {
        self.burst(at, 5, 0xE8A040);
        self.smoke(at);
        self.sound(Sfx::Boom, at[0], at[1]);
        self.throw_all(at, reach, 1500, true);
    }

    /// The full physics: everything within `reach` of `at` is thrown away
    /// from it, the nearer the harder; `you` too, or not.
    fn throw_all(&mut self, at: [i32; 3], reach: i32, push: i32, you: bool) {
        if !self.full {
            return;
        }
        let go = |b: &mut Body, at: [i32; 3]| {
            let (dx, dy) = (b.x() - at[0], b.y() - at[1]);
            let far = isqrt(dist2(dx, dy) as u32) as i32;
            if far >= reach || (b.z() - at[2]).abs() > reach {
                return false;
            }
            let p = push * (reach - far / 2) / reach;
            b.throw((dx, dy), p, p);
            true
        };
        if you {
            go(&mut self.me, at);
        }
        for d in self.drones.iter_mut().filter(|d| d.alive) {
            if go(&mut d.b, at) {
                d.stun = 20;
            }
        }
        for p in self.props.iter_mut().filter(|p| p.hp > 0) {
            go(&mut p.b, at);
        }
    }

    fn hit_drone(&mut self, k: usize, n: i32) {
        let d = &mut self.drones[k];
        d.hp -= n;
        let at = [d.b.x(), d.b.y(), d.b.z() + d.kind.middle()];
        if d.hp <= 0 {
            d.alive = false;
            let kind = d.kind;
            self.stats.drones_down += 1;
            self.score += kind.score();
            self.burst(at, 7, view::foe_colour(kind));
            self.sound(
                match kind {
                    Foe::Bumblebee => Sfx::BeeDown,
                    Foe::Hornet => Sfx::RotorDown,
                    Foe::Ironclad => Sfx::TracksDown,
                },
                at[0],
                at[1],
            );
            self.boom(at, T * 3 / 2);
        } else {
            self.burst(at, 2, 0xE8A040);
            self.sound(Sfx::Clang, at[0], at[1]);
        }
    }

    fn hit_prop(&mut self, k: usize, n: i32) {
        let full = self.full;
        let from = self.me;
        let p = &mut self.props[k];
        let before = p.hp;
        p.hp = (p.hp - n).max(0);
        let at = [p.b.x(), p.b.y(), p.b.z() + p.b.tall / 2];
        let c = view::prop_colour(p.kind);
        if before > 0 && p.hp == 0 {
            if p.kind == PropKind::Lamp && full {
                // It falls away from you.
                p.heading = heading(at[0] - from.x(), at[1] - from.y());
                p.tipping = 4;
            }
            self.stats.props_broken += 1;
            self.score += 10;
            let kind = p.kind;
            self.burst(at, 8, c);
            self.sound(
                match kind {
                    PropKind::Barrier => Sfx::Stone,
                    PropKind::Lamp => Sfx::Spark,
                    PropKind::Kiosk | PropKind::Container => Sfx::Metal,
                    PropKind::Glass => Sfx::Glass,
                    PropKind::Boat => Sfx::Crash,
                },
                at[0],
                at[1],
            );
        } else {
            self.burst(at, 3, c);
            self.sound(Sfx::Thud, at[0], at[1]);
        }
    }

    fn piece(&mut self) -> Option<&mut Debris> {
        self.debris.iter_mut().find(|d| d.life == 0)
    }

    fn burst(&mut self, at: [i32; 3], n: usize, colour: u32) {
        for _ in 0..n {
            let mut b = Body::new(at[0], at[1], 14, 20, 1);
            b.lift(at[2]);
            let mut any = |n: u32| self.rng.below(n) as i32;
            b.v = [any(400) - 200, any(400) - 200, 80 + any(200)];
            let d = Debris { b, spin: any(4096), life: 70 + any(40), colour, smoke: false };
            if let Some(p) = self.piece() {
                *p = d;
            }
        }
    }

    fn smoke(&mut self, at: [i32; 3]) {
        let mut b = Body::new(at[0], at[1], 14, 20, 1);
        b.lift(at[2]);
        if let Some(p) = self.piece() {
            *p = Debris { b, spin: 0, life: 24, colour: 0x8A8088, smoke: true };
        }
    }

    /// How many things move or change now (the test's measure).
    pub fn moving(&self) -> usize {
        1 + self.drones.iter().filter(|d| d.alive).count()
            + self.bolts.iter().filter(|b| b.life > 0).count()
            + self.debris.iter().filter(|d| d.life > 0).count()
    }
}

/// How high the Hornets fly.
const HOVER: i32 = 300;

pub fn dist2(dx: i32, dy: i32) -> i32 {
    let (dx, dy) = (dx.clamp(-32_000, 32_000), dy.clamp(-32_000, 32_000));
    dx * dx + dy * dy
}

/// `v` made `len` long.
fn long(v: [i32; 3], len: i32) -> [i32; 3] {
    let d = isqrt((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]) as u32).max(1) as i32;
    [v[0] * len / d, v[1] * len / d, v[2] * len / d]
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
mod tests;
