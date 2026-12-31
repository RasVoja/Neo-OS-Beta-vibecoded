//! How Arena 22 is played (steps 1632 and 1633): with the mouse, the keys
//! or both, how fast the mouse turns, and how much physics there is. One
//! line of words, the same in `ENVARC:arena22`, in the game's settings
//! file and in what it hands back when you change something while playing.

use crate::{Foe, FOES};
use neo_trophy::Pair;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// 0 the mouse and the keys, 1 only the mouse, 2 only the keys.
    pub controls: u8,
    /// 0 slow, 1 normal, 2 fast.
    pub speed: u8,
    /// The mouse pulled back looks up.
    pub invert: bool,
    /// The full physics.
    pub full: bool,
    /// The upgrades (step 1644): 0 three drawn, 1 the same three, 2 all.
    pub offer: u8,
    /// The droids (step 1639): 0 fewer, 1 as usual, 2 more; a bit for
    /// each kind that stays at home.
    pub amount: u8,
    pub stay: u8,
    /// The weapons (step 1640): changed by 0 the wheel and the keys, 1 the
    /// wheel, 2 the keys; an empty one gives way; the right button's (0 to
    /// 4); the wheel goes 0 by number, 1 from near to far.
    pub by: u8,
    pub swap: bool,
    pub right: u8,
    pub order: u8,
}

/// The words, English and Serbian; the first of each is what is written.
const CONTROLS: [&[&str]; 3] = [&["both", "oba"], &["mouse", "mis", "miš"], &["keys", "tasteri"]];
const SPEEDS: [&[&str]; 3] = [&["slow", "sporo"], &["normal", "normalno"], &["fast", "brzo"]];
const INVERT: [&[&str]; 2] = [&["straight", "pravo"], &["invert", "obrnuto"]];
const OFFER: [&[&str]; 3] = [&["one", "jedna"], &["same", "iste"], &["all", "sve"]];
const AMOUNT: [&[&str]; 3] = [&["few", "malo"], &["usual", "obicno", "obično"], &["many", "mnogo"]];
const BY: [&[&str]; 3] = [&["anyway"], &["wheel", "tocak", "točak"], &["numbers", "brojevi"]];
const SWAP: [&[&str]; 2] = [&["keep", "zadrzi", "zadrži"], &["swap", "menjaj"]];
const ORDER: [&[&str]; 2] = [&["bynumber", "pobroju"], &["byreach", "podometu"]];
const RIGHT: [&[&str]; 5] = [
    &["right:gun", "desni:top"],
    &["right:wave", "desni:talas"],
    &["right:scatter", "desni:sacmara", "desni:sačmara"],
    &["right:rockets", "desni:rakete"],
    &["right:beam", "desni:zrak"],
];
const PHYSICS: [&[&str]; 2] = [&["simple", "prosta"], &["full", "puna"]];

fn which(list: &[&[&str]], w: &str) -> Option<u8> {
    list.iter().position(|names| names.iter().any(|n| n.eq_ignore_ascii_case(w))).map(|k| k as u8)
}

/// Somebody has to come.
const EVERYONE: u8 = (1 << FOES) - 1;

impl Options {
    pub const NEW: Options = Options {
        controls: 0,
        speed: 1,
        invert: false,
        full: true,
        offer: 0,
        amount: 1,
        stay: 0,
        by: 0,
        swap: true,
        right: 1,
        order: 0,
    };

    /// Takes one word; false when it is none of them.
    pub fn word(&mut self, w: &str) -> bool {
        if let Some(k) = which(&CONTROLS, w) {
            self.controls = k;
        } else if let Some(k) = which(&SPEEDS, w) {
            self.speed = k;
        } else if let Some(k) = which(&INVERT, w) {
            self.invert = k == 1;
        } else if let Some(k) = which(&PHYSICS, w) {
            self.full = k == 1;
        } else if let Some(k) = which(&OFFER, w) {
            self.offer = k;
        } else if let Some(k) = which(&AMOUNT, w) {
            self.amount = k;
        } else if let Some(k) = which(&BY, w) {
            self.by = k;
        } else if let Some(k) = which(&SWAP, w) {
            self.swap = k == 1;
        } else if let Some(k) = which(&ORDER, w) {
            self.order = k;
        } else if let Some(k) = which(&RIGHT, w) {
            self.right = k;
        } else if let Some(who) = w.strip_prefix("droids:") {
            self.stay = 0;
            for f in Foe::ALL {
                self.stay |= u8::from(!who.contains(f.letter())) << f as u32;
            }
            if self.stay == EVERYONE {
                self.stay = 0;
            }
        } else {
            return false;
        }
        true
    }

    pub fn parse(text: &str) -> Options {
        let mut o = Options::NEW;
        for w in text.split_whitespace() {
            o.word(w);
        }
        o
    }

    /// The words, a space between them, for the file.
    pub fn line(&self, put: &mut dyn FnMut(&str)) {
        for (k, w) in [
            CONTROLS[self.controls as usize % 3][0],
            SPEEDS[self.speed as usize % 3][0],
            INVERT[self.invert as usize][0],
            PHYSICS[self.full as usize][0],
            OFFER[self.offer as usize % 3][0],
            AMOUNT[self.amount as usize % 3][0],
        ]
        .into_iter()
        .enumerate()
        {
            if k > 0 {
                put(" ");
            }
            put(w);
        }
        // Only what is not as it comes: the line has to stay short.
        let n = Options::NEW;
        for (own, w) in [
            (self.by != n.by, BY[self.by as usize % 3][0]),
            (self.swap != n.swap, SWAP[self.swap as usize][0]),
            (self.order != n.order, ORDER[self.order as usize % 2][0]),
            (self.right != n.right, RIGHT[self.right as usize % 5][0]),
        ] {
            if own {
                put(" ");
                put(w);
            }
        }
        if self.stay != 0 {
            put(" droids:");
            for f in Foe::ALL.into_iter().filter(|&f| self.comes(f)) {
                put(f.letter().encode_utf8(&mut [0; 4]));
            }
        }
    }

    pub fn comes(&self, f: Foe) -> bool {
        self.stay >> f as u32 & 1 == 0
    }
    /// `f` comes or stays; false when it is the last one that comes.
    pub fn let_come(&mut self, f: Foe, yes: bool) -> bool {
        let bit = 1 << f as u32;
        let stay = if yes { self.stay & !bit } else { self.stay | bit };
        if stay == EVERYONE {
            return false;
        }
        self.stay = stay;
        true
    }

    /// As one number, for the desk's Prefs.
    pub fn number(&self) -> u64 {
        self.controls as u64
            | (self.speed as u64) << 4
            | (self.invert as u64) << 8
            | (self.full as u64) << 12
            | (self.offer as u64) << 16
            | (self.amount as u64) << 20
            | (self.stay as u64) << 24
            | (self.by as u64) << 32
            | (self.swap as u64) << 34
            | (self.order as u64) << 35
            | (self.right as u64) << 36
    }

    pub fn controls_name(&self) -> Pair {
        [("miš i tasteri", "mouse and keys"), ("samo miš", "mouse only"), ("samo tasteri", "keys only")]
            [self.controls as usize % 3]
    }
    pub fn speed_name(&self) -> Pair {
        [("spor", "slow"), ("normalan", "normal"), ("brz", "fast")][self.speed as usize % 3]
    }
    pub fn offer_name(&self) -> Pair {
        [
            ("jedna od tri", "one of three"),
            ("uvek iste tri", "always the same three"),
            ("biram od svih", "pick from all"),
        ][self.offer as usize % 3]
    }
    /// Everything the game itself keeps, into it.
    pub fn give(&self, g: &mut crate::Game) {
        g.set_physics(self.full);
        g.offer = self.offer;
        g.amount = self.amount;
        g.stay = self.stay;
        g.arms.by = self.by;
        g.arms.swap = self.swap;
        g.arms.order = self.order;
        g.arms.right = self.right as usize;
    }

    pub fn by_name(&self) -> Pair {
        [("točkić i brojevi", "wheel and numbers"), ("samo točkić", "wheel only"), ("samo brojevi", "numbers only")]
            [self.by as usize % 3]
    }
    pub fn order_name(&self) -> Pair {
        [("po broju", "by number"), ("po dometu", "by reach")][self.order as usize % 2]
    }
    pub fn amount_name(&self) -> Pair {
        [("malo", "few"), ("obično", "usual"), ("mnogo", "many")][self.amount as usize % 3]
    }
    pub fn physics_name(&self) -> Pair {
        if self.full {
            ("puna", "full")
        } else {
            ("prosta", "simple")
        }
    }

    /// What the mouse's way (dx, dy) turns: steps of the heading, pixels up.
    pub fn look(&self, dx: i32, dy: i32) -> (i32, i32) {
        // In halves: 1.5, 3 and 5 steps a count.
        let k = [3, 6, 10][self.speed as usize % 3];
        let up = dy * k / 6 * if self.invert { 1 } else { -1 };
        ((dx * k / 2).clamp(-900, 900), up.clamp(-120, 120))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_there_and_back() {
        let mut o = Options::NEW;
        let line = |o: &Options| {
            let mut t = String::new();
            o.line(&mut |w| t.push_str(w));
            t
        };
        assert_eq!(line(&o), "both normal straight full one usual");
        for w in ["TASTERI", "brzo", "invert", "Prosta", "sve", "mnogo", "droids:bwx", "wheel", "keep", "desni:zrak"] {
            assert!(o.word(w));
        }
        assert!(!o.word("tank"));
        assert_eq!(Options::parse(&line(&o)), o);
        assert_eq!(Options::parse("nonsense keys"), Options { controls: 2, ..Options::NEW });
        assert!(line(&o).ends_with("all many wheel keep right:beam droids:bw"), "{}", line(&o));
        assert_eq!(o.number(), 0x41_7622_0122);
        assert_eq!(Options::NEW.number(), 0x14_0010_1010);
        // Somebody has to come.
        assert!(o.let_come(Foe::Bumblebee, false) && !o.let_come(Foe::Wasp, false) && o.comes(Foe::Wasp));
        assert_eq!(Options::parse("droids:").stay, 0);
    }

    #[test]
    fn the_mouse_turns() {
        let o = Options::NEW;
        assert_eq!((o.look(10, 0), o.look(-10, -8)), ((30, 0), (-30, 8)));
        assert_eq!(Options { invert: true, ..o }.look(0, 8), (0, 8));
        assert!(Options { speed: 2, ..o }.look(10, 0).0 > Options { speed: 0, ..o }.look(10, 0).0);
    }
}
