//! The upgrades between two rounds (step 1644): twelve, of which the game
//! offers three, always the same three, or all of them, as you like.
//!
//! The screen waits: nothing is taken by a click on a card, by the fire
//! key or by time, only by *Next round* (or Enter), and not in the first
//! half second, so a button still held from the fight picks nothing.
//!
//! Inspired by: Hades (Supergiant Games, 2020), Slay the Spire (Mega Crit,
//! 2019), Vampire Survivors (poncle, 2022): three cards and a choice.

use crate::*;

pub const BOOSTS: usize = 12;

pub const ARMOUR: usize = 0;
pub const SPEED: usize = 1;
pub const WAVE: usize = 2;
pub const COOLING: usize = 3;
pub const DAMAGE: usize = 4;
pub const LOADER: usize = 5;
pub const MENDER: usize = 6;
pub const RADAR: usize = 7;
pub const JUMP: usize = 8;
pub const JAMMER: usize = 9;
pub const PADS_BETTER: usize = 10;
pub const MAGNET: usize = 11;

/// The three of *Always the same three*, as before step 1644.
const SAME: [u8; 3] = [ARMOUR as u8, WAVE as u8, SPEED as u8];

/// Name, what it does, and when it helps (Dijana, link L7).
pub const TEXT: [[Pair; 3]; BOOSTS] = [
    [
        ("Oklop", "Armour"),
        ("Robot podnosi više pogodaka.", "Your robot takes more hits."),
        ("Oklop pomaže kad su Bumbari brzi.", "Armour helps when the Bumblebees are fast."),
    ],
    [
        ("Brzina", "Speed"),
        ("Robot vozi brže.", "Your robot drives faster."),
        ("Brzina pomaže protiv raketa.", "Speed helps against the rockets."),
    ],
    [
        ("Talas", "Wave"),
        ("X ili desni taster ruši sve oko tebe.", "X or the right button fells all around you."),
        ("Talas čuvaj za trenutak kad te opkole.", "Keep the wave for the moment they surround you."),
    ],
    [
        ("Hlađenje", "Cooling"),
        ("Top se brže hladi.", "The gun cools faster."),
        ("Ko mnogo puca, uzima hlađenje.", "Whoever shoots a lot takes the cooling."),
    ],
    [
        ("Jači hitac", "Harder shot"),
        ("Svaki hitac obara više.", "Every shot does more."),
        ("Oklopnik pada iz dva pogotka umesto tri.", "An Ironclad falls after two hits, not three."),
    ],
    [
        ("Punjač", "Loader"),
        ("Top puca brže, sačma i rakete se brže pune.", "The gun fires faster, shells and rockets load faster."),
        ("Punjač i hlađenje idu zajedno.", "The loader and the cooling go together."),
    ],
    [
        ("Majstor", "Mender"),
        ("Štit se polako popravlja sam.", "The shield slowly mends itself."),
        ("Skloni se iza kioska i sačekaj majstora.", "Hide behind a kiosk and wait for the mender."),
    ],
    [
        ("Radar", "Radar"),
        ("Radar vidi dalje.", "The radar sees farther."),
        ("Ko ranije vidi raketu, lakše je obara.", "See a rocket early and it is easier to shoot."),
    ],
    [
        ("Viši skok", "Higher jump"),
        ("Plavi jastučić te baca više.", "The blue pad throws you higher."),
        ("Doskok na droida ga obara odmah.", "Landing on a droid fells it at once."),
    ],
    [
        ("Ometač", "Jammer"),
        ("Rakete slabije skreću za tobom.", "The rockets turn after you less."),
        ("Sa ometačem je dovoljan jedan korak u stranu.", "With the jammer one step aside is enough."),
    ],
    [
        ("Bolji jastučići", "Better pads"),
        ("Zeleni jastučić radi češće i popravlja više.", "The green pad works more often and mends more."),
        ("Zapamti gde je zeleni jastučić.", "Remember where the green pad is."),
    ],
    [
        ("Magnet", "Magnet"),
        ("Krhotine lete ka tebi: hlade top i nose poene.", "Pieces fly to you: they cool the gun and score."),
        ("Uz magnet se isplati rušiti i kioske.", "With the magnet even the kiosks pay."),
    ],
];

/// Ticks in which the new screen takes nothing.
pub const FIRST_WAIT: i32 = HZ as i32 / 2;

/// The places on the screen: x, y, width, height.
pub type Box4 = (i32, i32, i32, i32);
pub const NEXT: Box4 = (360, 346, 236, 26);
pub const TRY: Box4 = (416, 68, 180, 24);
pub const AGAIN: Box4 = (44, 346, 300, 26);

/// Card `i` of `n`: three large ones, or twelve small.
pub fn card(n: usize, i: usize) -> Box4 {
    let i = i as i32;
    if n <= 3 {
        (44 + i * 188, 100, 176, 196)
    } else {
        (38 + i % 4 * 142, 100 + i / 4 * 67, 138, 63)
    }
}

pub(crate) fn inside((bx, by, w, h): Box4, x: i32, y: i32) -> bool {
    (bx..bx + w).contains(&x) && (by..by + h).contains(&y)
}

impl Game {
    /// How many times `k` was taken this day.
    pub fn level(&self, k: usize) -> i32 {
        self.boosts[k % BOOSTS] as i32
    }

    /// What `k` changes, in numbers: now, after it, the unit; the numbers
    /// are in tenths for the last three.
    pub fn change(&self, k: usize) -> (i32, i32, Pair, bool) {
        let l = self.level(k);
        let both = |f: &dyn Fn(i32) -> i32| (f(l), f(l + 1));
        let ((a, b), unit, tenths) = match k {
            ARMOUR => ((self.max_hp, self.max_hp + 4), ("pogodaka", "hits"), false),
            // Two metres to a tile of 256, 50 ticks a second.
            SPEED => {
                let kmh = |v: i32| (v >> FINE) * 360 / 256;
                ((kmh(self.speed), kmh(self.speed + (5 << FINE))), ("km/h", "km/h"), false)
            }
            WAVE => (both(&|l| wave_wait(l) * 10 / HZ as i32), ("s čekanja", "s to wait"), true),
            COOLING => (both(&|l| 100 + 20 * l), ("%", "%"), false),
            DAMAGE => (both(&|l| 1 + l), ("po hicu", "a shot"), false),
            LOADER => (both(&|l| 10 * HZ as i32 / gun_wait(l)), ("hitaca u s", "shots a s"), true),
            MENDER => (both(&|l| 3 * l), ("u minutu", "a minute"), false),
            RADAR => (both(&|l| radar_tiles(l) * 2), ("m", "m"), false),
            JUMP => (both(&|l| jump(l) * jump(l) / (jump(0) * jump(0) / 100)), ("%", "%"), false),
            JAMMER => (both(&|l| rocket_turn(l) * 100 / rocket_turn(0)), ("% skretanja", "% of the turn"), false),
            PADS_BETTER => (both(&|l| pad_wait(l) / HZ as i32), ("s čekanja", "s to wait"), false),
            _ => (both(&|l| magnet_tiles(l) * 2), ("m", "m"), false),
        };
        (a, b, unit, tenths)
    }

    /// New cards on the table; `again`: not the ones that lie there.
    pub(crate) fn deal(&mut self, again: bool) {
        self.pick = 0;
        match self.offer {
            1 => {
                self.cards[..3].copy_from_slice(&SAME);
                self.n_cards = 3;
            }
            2 => {
                for (k, c) in self.cards.iter_mut().enumerate() {
                    *c = k as u8;
                }
                self.n_cards = BOOSTS;
            }
            _ => {
                let mut used = 0u32;
                if again {
                    for &c in &self.cards[..self.n_cards] {
                        used |= 1 << c;
                    }
                }
                for i in 0..3 {
                    let left = BOOSTS as u32 - used.count_ones();
                    let nth = self.rng.below(left) as usize;
                    let c = (0..BOOSTS).filter(|c| used >> c & 1 == 0).nth(nth).unwrap_or(0);
                    used |= 1 << c;
                    self.cards[i] = c as u8;
                }
                self.n_cards = 3;
            }
        }
    }

    /// Whether *Draw again* does something, and why not.
    pub fn again(&self) -> Result<(), Pair> {
        if self.offer != 0 {
            Err(("nema izvlačenja", "nothing is drawn"))
        } else if self.redrawn {
            Err(("iskorišćeno danas", "used today"))
        } else {
            Ok(())
        }
    }

    pub(crate) fn draw_again(&mut self) {
        if self.again().is_ok() && self.wait == 0 {
            self.redrawn = true;
            self.deal(true);
        }
    }

    /// The upgrade marked now.
    pub fn marked(&self) -> usize {
        self.cards[self.pick.min(self.n_cards.max(1) - 1)] as usize % BOOSTS
    }

    /// Whether this robot had `k` the last time.
    pub fn had(&self, k: usize) -> bool {
        self.last[self.robot as usize] >> k & 1 != 0
    }

    /// The builds to remember, a set of bits for each robot.
    pub fn builds(&self) -> [u16; 3] {
        let mut b = self.last;
        if self.built != 0 {
            b[self.robot as usize] = self.built;
        }
        b
    }

    pub(crate) fn take(&mut self, n: u8) {
        if self.wait > 0 {
            return;
        }
        let k = self.marked();
        self.boosts[k] = self.boosts[k].saturating_add(1);
        self.built |= 1 << k;
        match k {
            ARMOUR => self.max_hp += 4,
            SPEED => self.speed += 5 << FINE,
            WAVE => self.second = true,
            _ => {}
        }
        self.stats.upgrades += 1;
        if self.stats.upgrades == 1 {
            self.earn(1);
        }
        self.start_round(n + 1);
    }

    /// The mender and the magnet, once a tick.
    pub(crate) fn boosts_work(&mut self) {
        let l = self.level(MENDER);
        if l > 0 && self.hp < self.max_hp && self.hp > 0 {
            self.mend += l;
            if self.mend >= 20 * HZ as i32 {
                self.mend = 0;
                self.hp += 1;
            }
        }
        let reach = magnet_tiles(self.level(MAGNET)) * T;
        if reach == 0 {
            return;
        }
        let me = self.me.at();
        for d in self.debris.iter_mut().filter(|d| d.life > 0 && !d.smoke) {
            let (dx, dy) = (me[0] - d.b.x(), me[1] - d.b.y());
            let far = isqrt(dist2(dx, dy) as u32) as i32;
            if far >= reach {
                continue;
            }
            if far < 110 {
                d.life = 0;
                self.score += 5;
                self.heat = (self.heat - 6).max(0);
            } else {
                d.b.v[0] = dx * 260 / far;
                d.b.v[1] = dy * 260 / far;
            }
        }
    }
}

/// Ticks between two waves.
pub(crate) fn wave_wait(l: i32) -> i32 {
    // The first one brings the wave itself.
    (90 - 30 * (l - 1).max(0)).max(30)
}
/// Ticks between two shots.
pub(crate) fn gun_wait(l: i32) -> i32 {
    (10 - 2 * l).max(4)
}
pub(crate) fn radar_tiles(l: i32) -> i32 {
    12 + 6 * l
}
pub(crate) fn jump(l: i32) -> i32 {
    310 + 50 * l.min(4)
}
pub(crate) fn rocket_turn(l: i32) -> i32 {
    (24 - 8 * l).max(6)
}
pub(crate) fn pad_wait(l: i32) -> i32 {
    (15 - 5 * l).max(5) * HZ as i32
}
pub(crate) fn magnet_tiles(l: i32) -> i32 {
    if l == 0 {
        0
    } else {
        2 + 2 * l
    }
}
