//! The sounds of Neo games, each made from a few lines of numbers. Step
//! 1645: every droid, weapon and material of Arena 22 has its own.
//!
//! Inspired by: the sight sounds of Doom (id Software, 1993), Thief
//! (Looking Glass, 1998), Paula's four voices (Amiga, 1985).

use crate::{square, step, tri, RATE};

/// What a sound belongs to; each has its own volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Droids,
    Weapons,
    World,
    /// The signs of the game: a round won, an award, the shield.
    Signs,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::Droids, Group::Weapons, Group::World, Group::Signs];
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Group::Droids => ("droidi", "droids"),
            Group::Weapons => ("oružje", "weapons"),
            Group::World => ("svet", "world"),
            Group::Signs => ("znaci", "signs"),
        }
    }
}

macro_rules! sounds {
    ($($(#[$doc:meta])* $v:ident $word:literal $ms:literal $group:ident $sr:literal $en:literal;)*) => {
        /// The sounds of Neo games.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Sfx { $($(#[$doc])* $v,)* }
        impl Sfx {
            pub const ALL: [Sfx; [$($ms),*].len()] = [$(Sfx::$v),*];
            /// How long, in samples.
            pub const fn samples(self) -> usize {
                let ms = match self { $(Sfx::$v => $ms,)* };
                RATE as usize * ms / 1000
            }
            pub fn word(self) -> &'static str {
                match self { $(Sfx::$v => $word,)* }
            }
            pub fn group(self) -> Group {
                match self { $(Sfx::$v => Group::$group,)* }
            }
            /// Its name in Serbian and English (sound on screen).
            pub fn name(self) -> (&'static str, &'static str) {
                match self { $(Sfx::$v => ($sr, $en),)* }
            }
        }
    };
}

sounds! {
    /// Your shot: a quick falling zap.
    Zap "zap" 120 Weapons "hitac" "shot";
    /// A droid's shot: lower and slower.
    EnemyZap "enemyzap" 150 Droids "droid puca" "droid fires";
    /// Something hit: a short low knock.
    Thud "thud" 110 World "udarac" "knock";
    /// Something broke: glass and metal.
    Crash "crash" 380 World "lom" "crash";
    /// A droid went down: a soft low boom.
    Boom "boom" 620 World "eksplozija" "explosion";
    /// You were hit: a buzz that wobbles.
    Hurt "hurt" 220 Signs "pogođen si" "you are hit";
    /// A round won: four notes up.
    Win "win" 480 Signs "runda je tvoja" "round won";
    /// An award: two bright notes (A, then E, like Neo's chime).
    Award "award" 320 Signs "odličje" "award";
    /// The Bumblebee: a buzz that comes and goes.
    Bee "bee" 420 Droids "Bumbar" "Bumblebee";
    /// The Hornet: blades in the air.
    Rotor "rotor" 460 Droids "Stršljen" "Hornet";
    /// The Ironclad: tracks and a deep engine.
    Tracks "tracks" 560 Droids "Oklopnik" "Ironclad";
    /// The Hornet has you in its sight: three beeps.
    Lock "lock" 340 Droids "Stršljen nišani" "Hornet aims";
    /// The Ironclad loads its gun: a rising hum.
    Charge "charge" 400 Droids "Oklopnik puni top" "Ironclad loads";
    /// A rocket leaves.
    Launch "launch" 420 Droids "raketa" "rocket";
    /// The Ironclad's gun.
    Cannon "cannon" 300 Droids "Oklopnik puca" "Ironclad fires";
    /// A Bumblebee down: its buzz falls and pops.
    BeeDown "beedown" 340 Droids "Bumbar pada" "Bumblebee falls";
    /// A Hornet down: the blades slow, then the ground.
    RotorDown "rotordown" 560 Droids "Stršljen pada" "Hornet falls";
    /// An Ironclad down: plates and a long rumble.
    TracksDown "tracksdown" 760 Droids "Oklopnik pada" "Ironclad falls";
    /// The Wasps: many thin wings.
    Swarm "swarm" 360 Droids "Ose" "Wasps";
    /// A Wasp down: a thin squeak and a tick.
    SwarmDown "swarmdown" 200 Droids "Osa pada" "Wasp falls";
    /// The Tortoise: a heavy step, and another.
    Shell "shell" 540 Droids "Kornjača" "Tortoise";
    /// The Tortoise loads: two bolts slide home.
    Load "load" 380 Droids "Kornjača puni top" "Tortoise loads";
    /// The Tortoise's gun: short and round.
    ShellShot "shellshot" 280 Droids "Kornjača puca" "Tortoise fires";
    /// A Tortoise down: the shield falls and rings.
    ShellDown "shelldown" 700 Droids "Kornjača pada" "Tortoise falls";
    /// Your shot off its shield: a high clean note.
    Plink "plink" 160 Droids "štit odbija hitac" "shield turns the shot";
    /// The Mole under the floor: scraping, far down.
    Dig "dig" 480 Droids "Krtica" "Mole";
    /// The floor cracks: a rumble that grows.
    Rumble "rumble" 880 Droids "pod puca" "the floor cracks";
    /// The Mole comes up: slabs fly.
    Burst "burst" 460 Droids "Krtica izlazi" "Mole comes up";
    /// A Mole down: its drill runs out.
    DigDown "digdown" 620 Droids "Krtica pada" "Mole falls";
    /// The Spider: eight quick feet on stone.
    Skitter "skitter" 380 Droids "Pauk" "Spider";
    /// A Spider down: a rattle of legs.
    SkitterDown "skitterdown" 480 Droids "Pauk pada" "Spider falls";
    /// The Spider throws a mine.
    Drop "drop" 260 Droids "Pauk baca minu" "Spider throws a mine";
    /// A mine blinks near you.
    Beep "beep" 70 Droids "mina" "mine";
    /// Your shot on armour: a short ring.
    Clang "clang" 240 Droids "pogodak u oklop" "armour hit";
    /// The wave leaves you.
    Wave "wave" 520 Weapons "talas" "wave";
    /// The Scatter: five pellets at once.
    Scatter "scatter" 260 Weapons "sačmara" "scatter";
    /// A shell or a rocket is loaded.
    Shells "shells" 110 Weapons "punjenje" "loaded";
    /// The rockets have a mark.
    Mark "mark" 90 Weapons "meta uhvaćena" "marked";
    /// Your rockets leave.
    Away "away" 460 Weapons "tvoje rakete" "your rockets";
    /// The Beam: a bright hum, again and again while it shines.
    Ray "ray" 280 Weapons "zrak" "beam";
    /// Another weapon in your hand.
    Swap "swap" 120 Weapons "drugo oružje" "other weapon";
    /// The gun is too hot: steam.
    Steam "steam" 460 Weapons "top je vreo" "gun too hot";
    /// The gun is ready again.
    Ready "ready" 120 Weapons "top je spreman" "gun ready";
    /// Fired while hot: a dry click.
    Click "click" 60 Weapons "top ne puca" "gun is empty";
    /// Glass breaks: many small bright pieces.
    Glass "glass" 420 World "staklo" "glass";
    /// Stone breaks.
    Stone "stone" 420 World "kamen" "stone";
    /// Sheet metal breaks: a container, a kiosk.
    Metal "metal" 480 World "lim" "sheet metal";
    /// A lamp goes out: a spark and a hum that stops.
    Spark "spark" 320 World "lampa" "lamp";
    /// The blue pad throws.
    Spring "spring" 260 World "odskok" "jump pad";
    /// The green pad mends.
    Mend "mend" 420 Signs "štit je popravljen" "shield mended";
    /// A pillar cracks and shakes: it will fall (step 1641).
    Creak "creak" 620 World "stub puca" "a pillar cracks";
    /// A pillar, a roof or a wall comes down.
    Collapse "collapse" 900 World "ruši se" "it comes down";
    /// Something falls into the river.
    Splash "splash" 560 World "pljusak" "splash";
    /// Your tracks slide in a fast turn.
    Skid "skid" 300 World "proklizavanje" "skidding";
}

impl Sfx {
    pub fn parse(w: &str) -> Option<Sfx> {
        Sfx::ALL.into_iter().find(|s| s.word().eq_ignore_ascii_case(w))
    }

    /// Whether it says something you act on: these are shown on the screen
    /// for whoever does not hear them.
    pub fn told(self) -> bool {
        matches!(
            self,
            Sfx::Bee
                | Sfx::Rotor
                | Sfx::Tracks
                | Sfx::Lock
                | Sfx::Charge
                | Sfx::Launch
                | Sfx::Cannon
                | Sfx::Swarm
                | Sfx::Shell
                | Sfx::Load
                | Sfx::ShellShot
                | Sfx::Plink
                | Sfx::Dig
                | Sfx::Rumble
                | Sfx::Burst
                | Sfx::Skitter
                | Sfx::Drop
                | Sfx::Beep
                | Sfx::Creak
                | Sfx::Collapse
        )
    }
}

/// What a voice keeps from one sample to the next.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Osc {
    pub ph: u32,
    pub ph2: u32,
    pub rng: u32,
    pub lp: i32,
}

impl Osc {
    fn noise(&mut self) -> i32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng & 0x7FF) as i32 - 1024
    }
    fn go(&mut self, hz: i32) -> u32 {
        self.ph = self.ph.wrapping_add(step(hz.max(20) as u32));
        self.ph
    }
    fn go2(&mut self, hz: i32) -> u32 {
        self.ph2 = self.ph2.wrapping_add(step(hz.max(20) as u32));
        self.ph2
    }
    /// Noise with its highs taken away, `k` in 1/64.
    fn soft(&mut self, k: i32) -> i32 {
        let n = self.noise();
        self.lp += (n - self.lp) * k / 64;
        self.lp
    }
}

/// Up and down again over the whole sound, 0 to 1024 to 0.
fn swell(t: i32) -> i32 {
    let up = if t < 512 { t } else { 1024 - t };
    (up * 4).min(1024)
}

/// Sample `i` of sound `s`, about -8000 to 8000 (without the fade in).
pub(crate) fn sample(s: Sfx, i: usize, o: &mut Osc) -> i32 {
    let n = s.samples();
    // How far into the sound, 0 to 1024; the fall to silence.
    let t = (i * 1024 / n) as i32;
    let fall = 1024 - t;
    let fall2 = fall * fall / 1024;
    // The part of a sound made of `parts`, and how far into it.
    let part = |parts: usize| (i * parts / n, (i * parts % n * 1024 / n) as i32);
    match s {
        Sfx::Zap => square(o.go(1500 - 1100 * t / 1024)) * fall / 1024 * 5,
        Sfx::EnemyZap => {
            let p = o.go(720 - 460 * t / 1024);
            (square(p) + tri(p)) / 2 * fall / 1024 * 5
        }
        Sfx::Thud => {
            let p = o.go(130 - 70 * t / 1024);
            let n = if i < 240 { o.noise() / 2 } else { 0 };
            (tri(p) + n) * fall / 1024 * 7
        }
        // Noise, a little dulled, falling fast.
        // Dry wood and stone: clicks that come faster, over a groan.
        Sfx::Creak => {
            let every = 1500 - t * 5 / 4;
            let tick = i as i32 % every.max(180);
            let snap = if tick < 90 { o.noise() * (90 - tick) / 90 } else { 0 };
            (snap * 2 + square(o.go(62 + t / 40)) / 3) * swell(t) / 1024 * 4
        }
        // A deep rush with stones in it, long to fade.
        Sfx::Collapse => {
            let stones = if (i / 1100) % 3 != 1 { o.soft(26) } else { o.soft(12) };
            (stones * 2 + tri(o.go(48 - 14 * t / 1024))) * fall / 1024 * 4
        }
        // A slap, then water that falls back.
        Sfx::Splash => {
            let slap = if t < 90 { 1024 } else { swell((t - 90) * 1024 / 934) * fall / 1024 };
            (o.soft(if t < 90 { 20 } else { 52 }) * 2) * slap / 1024 * 5
        }
        // Tracks over stone: a rough squeal that sinks.
        Sfx::Skid => (o.soft(40) + square(o.go(620 - 260 * t / 1024)) / 5) * swell(t) / 1024 * 3,
        Sfx::Crash => o.soft(48) * fall2 / 1024 * 7,
        Sfx::Boom => (o.soft(11) * 3 + tri(o.go(55))) * fall2 / 1024 * 3,
        Sfx::Hurt => square(o.go(if (i / 600) % 2 == 0 { 180 } else { 150 })) * fall / 1024 * 4,
        Sfx::Win => {
            // C, E, G, then the high C.
            const NOTES: [i32; 4] = [523, 659, 784, 1047];
            let (k, inside) = part(4);
            tri(o.go(NOTES[k.min(3)])) * (1024 - inside / 2) / 1024 * 6
        }
        Sfx::Award => {
            let (k, inside) = part(2);
            tri(o.go(if k == 0 { 880 } else { 1319 })) * (1024 - inside * 3 / 4) / 1024 * 6
        }
        // The droids' engines: quiet, and gone at both ends.
        Sfx::Bee => {
            let wob = tri(o.go2(9)) * 14 / 1024;
            (square(o.go(205 + wob)) + tri(o.ph.wrapping_mul(2))) / 2 * swell(t) / 1024 * 3
        }
        Sfx::Rotor => {
            // Eleven blades a second, air in each.
            let blade = 1024 - (o.go2(11) & 0xFFFF) as i32 / 64;
            (o.soft(14) * 3 + tri(o.go(92))) * blade / 1024 * swell(t) / 1024 * 3
        }
        Sfx::Tracks => {
            let link = 1024 - (o.go2(14) & 0xFFFF) as i32 / 64;
            (tri(o.go(46)) * 2 + o.soft(20) * link / 1024 + square(o.ph * 2) / 4) * swell(t) / 1024 * 3
        }
        // What comes next is told first.
        Sfx::Lock => {
            let (k, inside) = part(3);
            if inside > 620 {
                0
            } else {
                square(o.go(1180 + 120 * k as i32)) * 4
            }
        }
        Sfx::Charge => {
            let p = o.go(90 + 330 * t / 1024);
            (tri(p) + square(p) / 3) * (300 + t * 3 / 4).min(1024) / 1024 * fall.min(128) / 128 * 5
        }
        Sfx::Launch => (o.soft(10 + 40 * fall / 1024) * 2 + tri(o.go(420 - 260 * t / 1024))) * fall / 1024 * 4,
        Sfx::Cannon => {
            let p = o.go(190 - 130 * t / 1024);
            (tri(p) + o.soft(26)) * fall2 / 1024 * 7
        }
        Sfx::BeeDown => {
            if t < 700 {
                square(o.go(230 - 170 * t / 700)) * 4
            } else {
                o.soft(30) * (1024 - t) / 324 * 6
            }
        }
        Sfx::RotorDown => {
            let blade = 1024 - (o.go2(12 - 9 * t / 1024) & 0xFFFF) as i32 / 64;
            let fly = (o.soft(16) * 3 + tri(o.go(320 - 250 * t / 1024))) * blade / 1024;
            if t < 640 {
                fly * 4
            } else {
                (o.soft(12) * 3 + tri(o.go(50))) * (1024 - t) / 384 * 4
            }
        }
        Sfx::TracksDown => {
            // Plates that ring, over a long rumble.
            let ring = square(o.go(311)) + square(o.go2(467));
            let plate = ring * (1024 - 3 * t).max(0) / 1024;
            plate * 2 + (o.soft(8) * 4 + tri(o.ph / 6)) * fall2 / 1024 * 3
        }
        // Step 1640: the new weapons.
        Sfx::Scatter => (o.soft(44) * 2 + tri(o.go(150 - 90 * t / 1024))) * fall2 / 1024 * 5,
        Sfx::Shells => {
            let (k, inside) = part(2);
            (o.soft(50) + tri(o.go(500 + 260 * k as i32))) * (1024 - 2 * inside).max(0) / 1024 * 4
        }
        Sfx::Mark => tri(o.go(if t < 400 { 1320 } else { 1760 })) * fall.min(256) / 256 * 4,
        Sfx::Away => (o.soft(12 + 36 * t / 1024) * 2 + tri(o.go(180 + 420 * t / 1024))) * fall / 1024 * 4,
        Sfx::Ray => {
            let wob = tri(o.go2(31)) * 18 / 1024;
            (square(o.go(660 + wob)) / 2 + tri(o.ph / 2)) * swell(t) / 1024 * 3
        }
        Sfx::Swap => (o.soft(36) + square(o.go(if t < 512 { 260 } else { 390 })) / 2) * fall / 1024 * 5,
        // Step 1639: the four that came later.
        Sfx::Swarm => {
            let wob = tri(o.go2(23)) * 40 / 1024;
            (square(o.go(430 + wob)) + tri(o.ph.wrapping_mul(3) / 2)) / 2 * swell(t) / 1024 * 3
        }
        Sfx::SwarmDown => tri(o.go(900 - 700 * t / 1024)) * fall / 1024 * 5,
        Sfx::Shell => {
            // Two steps, the second softer.
            let (k, inside) = part(2);
            let step = (1024 - 3 * inside).max(0);
            let p = o.go(64 - 14 * k as i32);
            (tri(p) * 2 + o.soft(12) * 2) * step / 1024 * fall.min(128) / 128 * 3
        }
        Sfx::Load => {
            let (k, inside) = part(2);
            let p = o.go(240 + 130 * k as i32);
            (square(p) / 2 + o.soft(40)) * (1024 - 4 * inside).max(0) / 1024 * 6
        }
        Sfx::ShellShot => {
            let p = o.go(130 - 70 * t / 1024);
            (tri(p) * 2 + square(p) / 4) * fall2 / 1024 * 5
        }
        Sfx::ShellDown => {
            let ring = tri(o.go(523)) + tri(o.go2(785));
            (ring * fall2 / 1024 + o.soft(9) * 3 * swell(t) / 1024) * 3
        }
        Sfx::Plink => (tri(o.go(1760)) + tri(o.go2(2637)) / 2) * fall2 / 1024 * 5,
        Sfx::Dig => {
            let scrape = 1024 - (o.go2(7) & 0xFFFF) as i32 / 64;
            (o.soft(7) * 5 * scrape / 1024 + tri(o.go(38))) * swell(t) / 1024 * 3
        }
        Sfx::Rumble => (o.soft(6) * 6 + tri(o.go(34 + 20 * t / 1024))) * t / 1024 * fall.min(96) / 96 * 4,
        Sfx::Burst => (o.soft(30) * 3 + tri(o.go(95 - 50 * t / 1024))) * fall2 / 1024 * 5,
        Sfx::DigDown => {
            let p = o.go(260 - 220 * t / 1024);
            (square(p) / 2 + o.soft(20) * 2) * fall / 1024 * 4
        }
        Sfx::Skitter => {
            // Sixteen feet a second, each a little tick.
            let (_, inside) = part(8);
            (o.noise() - o.soft(16)) * (1024 - 6 * inside).max(0) / 1024 * swell(t) / 1024 * 3
        }
        Sfx::SkitterDown => {
            let (_, inside) = part(6);
            (o.soft(40) + square(o.go(150 - 80 * t / 1024)) / 3) * (1024 - inside) / 1024 * fall / 1024 * 6
        }
        Sfx::Drop => tri(o.go(620 - 400 * t / 1024)) * fall / 1024 * 5,
        Sfx::Beep => square(o.go(1560)) * fall.min(200) / 200 * 3,
        Sfx::Clang => (tri(o.go(880)) + tri(o.go2(1337)) + square(o.ph / 2) / 4) * fall2 / 1024 * 4,
        Sfx::Wave => {
            let p = o.go(70 + 500 * swell(t) / 1024);
            (tri(p) * 2 + o.soft(24)) * fall / 1024 * 4
        }
        Sfx::Steam => (o.noise() - o.soft(20)) * fall2 / 1024 * 4,
        Sfx::Ready => tri(o.go(if t < 512 { 660 } else { 990 })) * fall.min(300) / 300 * 5,
        Sfx::Click => (o.noise() / 2 + square(o.go(300))) * fall2 / 1024 * 4,
        Sfx::Glass => {
            // Splinters: a new high note every 12 ms, lower and softer.
            if i % 288 == 0 {
                o.lp = 2100 + (o.noise() + 1024) * 2 * (512 + fall / 2) / 1024;
            }
            let (hz, n) = (o.lp, o.noise());
            (tri(o.go(hz)) * 2 + n / 2 * (1024 - 4 * t).max(0) / 1024) * fall2 / 1024 * 3
        }
        Sfx::Stone => {
            // Three falls of rubble.
            let (_, inside) = part(3);
            (o.soft(16) * 4 + tri(o.go(70))) * (1024 - inside) / 1024 * fall / 1024 * 4
        }
        Sfx::Metal => {
            let wob = tri(o.go2(17)) * 40 / 1024;
            (square(o.go(196 + wob)) + tri(o.ph.wrapping_mul(3)) + o.soft(40)) * fall2 / 1024 * 3
        }
        Sfx::Spark => {
            let on = (i / 200 * 7) % 3 != 0;
            let hum = tri(o.go(100)) * (1024 - 2 * t).max(0) / 1024;
            (if on { o.noise() } else { 0 }) * fall2 / 1024 * 5 + hum * 3
        }
        Sfx::Spring => {
            let wob = tri(o.go2(22)) * 60 * fall / 1024 / 1024;
            tri(o.go(180 + 420 * t / 1024 + wob)) * fall / 1024 * 7
        }
        Sfx::Mend => {
            const NOTES: [i32; 3] = [392, 523, 784];
            let (k, inside) = part(3);
            tri(o.go(NOTES[k.min(2)])) * (1024 - inside / 2) / 1024 * 5
        }
    }
}
