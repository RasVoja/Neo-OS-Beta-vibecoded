//! How Arena 22 is played (steps 1632 and 1633): with the mouse, the keys
//! or both, how fast the mouse turns, and how much physics there is. One
//! line of words, the same in `ENVARC:arena22`, in the game's settings
//! file and in what it hands back when you change something while playing.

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
}

/// The words, English and Serbian; the first of each is what is written.
const CONTROLS: [&[&str]; 3] = [&["both", "oba"], &["mouse", "mis", "miš"], &["keys", "tasteri"]];
const SPEEDS: [&[&str]; 3] = [&["slow", "sporo"], &["normal", "normalno"], &["fast", "brzo"]];
const INVERT: [&[&str]; 2] = [&["straight", "pravo"], &["invert", "obrnuto"]];
const OFFER: [&[&str]; 3] = [&["one", "jedna"], &["same", "iste"], &["all", "sve"]];
const PHYSICS: [&[&str]; 2] = [&["simple", "prosta"], &["full", "puna"]];

fn which(list: &[&[&str]], w: &str) -> Option<u8> {
    list.iter().position(|names| names.iter().any(|n| n.eq_ignore_ascii_case(w))).map(|k| k as u8)
}

impl Options {
    pub const NEW: Options = Options { controls: 0, speed: 1, invert: false, full: true, offer: 0 };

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

    /// The five words, for the file.
    pub fn words(&self) -> [&'static str; 5] {
        [
            CONTROLS[self.controls as usize % 3][0],
            SPEEDS[self.speed as usize % 3][0],
            INVERT[self.invert as usize][0],
            PHYSICS[self.full as usize][0],
            OFFER[self.offer as usize % 3][0],
        ]
    }

    /// As one number, for the desk's Prefs.
    pub fn number(&self) -> u64 {
        self.controls as u64
            | (self.speed as u64) << 4
            | (self.invert as u64) << 8
            | (self.full as u64) << 12
            | (self.offer as u64) << 16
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
        assert_eq!(o.words(), ["both", "normal", "straight", "full", "one"]);
        for w in ["TASTERI", "brzo", "invert", "Prosta", "sve"] {
            assert!(o.word(w));
        }
        assert!(!o.word("tank"));
        assert_eq!(Options::parse(&o.words().join(" ")), o);
        assert_eq!(Options::parse("nonsense keys"), Options { controls: 2, ..Options::NEW });
        assert_eq!(o.number(), 0x20122);
        assert_eq!(Options::NEW.number(), 0x1010);
    }

    #[test]
    fn the_mouse_turns() {
        let o = Options::NEW;
        assert_eq!((o.look(10, 0), o.look(-10, -8)), ((30, 0), (-30, 8)));
        assert_eq!(Options { invert: true, ..o }.look(0, 8), (0, 8));
        assert!(Options { speed: 2, ..o }.look(10, 0).0 > Options { speed: 0, ..o }.look(10, 0).0);
    }
}
