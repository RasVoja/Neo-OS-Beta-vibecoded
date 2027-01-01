//! Words of the same meaning (step 1664), in English: sets of them from
//! Princeton WordNet (`system/tools/thesaurus/en.txt`, made by
//! `scripts/make-thesaurus.py`), one set a line. A word that is not there
//! is looked for by its base (*walked*, *cities*, *running*), and what is
//! found comes back in the same form.
//!
//! Inspired by: the thesaurus of WordPerfect 4.2 (1986), the Collins one in
//! Wordworth (Amiga, 1990s), MyThes (Kevin Hendricks, 2003), WordNet
//! (Princeton University, 1985).

/// A short word kept by itself.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Word {
    b: [u8; 30],
    n: u8,
}

impl Word {
    pub const NONE: Word = Word { b: [0; 30], n: 0 };

    /// None when it is too long.
    pub fn of(s: &str) -> Option<Word> {
        let mut w = Word::NONE;
        w.b.get_mut(..s.len())?.copy_from_slice(s.as_bytes());
        w.n = s.len() as u8;
        Some(w)
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n as usize]).unwrap_or("")
    }
    fn with(s: &str, end: &str) -> Option<Word> {
        let mut w = Word::of(s)?;
        let n = s.len();
        w.b.get_mut(n..n + end.len())?.copy_from_slice(end.as_bytes());
        w.n += end.len() as u8;
        Some(w)
    }
}

impl Default for Found {
    fn default() -> Self {
        Found::new()
    }
}

/// What was found: the words with their kind (`n`, `v`, `a`, `d`).
pub struct Found {
    pub words: [(Word, u8); 36],
    pub n: usize,
}

impl Found {
    pub const fn new() -> Found {
        Found { words: [(Word::NONE, 0); 36], n: 0 }
    }
    fn add(&mut self, w: Word, kind: u8) {
        if self.n < self.words.len() && !self.words[..self.n].iter().any(|x| x.0 == w) {
            self.words[self.n] = (w, kind);
            self.n += 1;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Same,
    S,
    Ed,
    Ing,
}

/// Verbs whose past is not made with -ed: not offered for one that is.
const STRONG: [&str; 62] = [
    "be", "bear", "beat", "become", "begin", "bend", "bind", "bite", "blow", "break", "bring", "build", "buy", "catch",
    "choose", "come", "cut", "deal", "do", "draw", "drive", "eat", "fall", "feel", "fight", "find", "fly", "get",
    "give", "go", "grow", "have", "hit", "hold", "keep", "know", "lead", "leave", "let", "lose", "make", "mean",
    "meet", "pay", "put", "read", "ride", "run", "say", "see", "sell", "send", "set", "show", "sit", "speak", "spend",
    "stand", "take", "tell", "think", "write",
];

fn vowel(b: u8) -> bool {
    b"aeiou".contains(&b)
}

/// `w` in the form asked for, by the rules that have no exceptions here.
fn form(w: &str, f: Form) -> Option<Word> {
    let b = w.as_bytes();
    let (Some(&z), y) = (b.last(), b.len().checked_sub(2).map_or(0, |k| b[k])) else { return None };
    let cut = |n: usize, end: &str| Word::with(&w[..w.len() - n], end);
    // One short vowel before one consonant: it is doubled (*plan*).
    let short = b.len() > 2 && !vowel(z) && !b"wxy".contains(&z) && vowel(y) && !vowel(b[b.len() - 3]);
    let double = short && b.iter().filter(|c| vowel(**c)).count() == 1;
    let last = &w[w.len() - 1..];
    match f {
        Form::Same => Word::of(w),
        Form::S if b"sxz".contains(&z) || w.ends_with("ch") || w.ends_with("sh") => cut(0, "es"),
        Form::S if z == b'y' && !vowel(y) => cut(1, "ies"),
        Form::S => cut(0, "s"),
        Form::Ed if STRONG.contains(&w) => None,
        Form::Ed if z == b'e' => cut(0, "d"),
        Form::Ed if z == b'y' && !vowel(y) => cut(1, "ied"),
        Form::Ing if w.ends_with("ie") => cut(2, "ying"),
        Form::Ing if z == b'e' && !b"eoy".contains(&y) && b.len() > 2 => cut(1, "ing"),
        Form::Ed | Form::Ing => {
            let end = if f == Form::Ed { "ed" } else { "ing" };
            let w = Word::with(w, if double { last } else { "" })?;
            Word::with(w.as_str(), end)
        }
    }
}

/// The words that share a meaning with `word` in `sets`, in its form.
pub fn find(sets: &str, word: &str) -> Found {
    let mut out = Found::new();
    let Some(mut w) = Word::of(word).filter(|w| w.n > 1 && word.is_ascii()) else { return out };
    w.b.make_ascii_lowercase();
    let w = w.as_str();
    look(sets, w, Form::Same, w, &mut out);
    let mut bases = [(Word::NONE, Form::Same); 8];
    let mut n = 0;
    for (end, f) in [("s", Form::S), ("ed", Form::Ed), ("ing", Form::Ing)] {
        let Some(stem) = w.strip_suffix(end).filter(|s| s.len() > 1) else { continue };
        let b = stem.as_bytes();
        let less = |k: usize| &stem[..stem.len() - k];
        let mut add = |x: Option<Word>| {
            // Only a base whose form is this very word.
            if let Some(x) = x.filter(|x| form(x.as_str(), f).is_some_and(|y| y.as_str() == w)) {
                bases[n] = (x, f);
                n += 1;
            }
        };
        add(Word::of(stem));
        add(Word::with(stem, "e"));
        match f {
            Form::S if stem.ends_with("ie") => add(Word::with(less(2), "y")),
            Form::S if stem.ends_with('e') => add(Word::of(less(1))),
            Form::Ed if stem.ends_with('i') => add(Word::with(less(1), "y")),
            Form::Ing if stem.ends_with('y') => add(Word::with(less(1), "ie")),
            _ => {}
        }
        if b.len() > 2 && b[b.len() - 1] == b[b.len() - 2] {
            add(Word::of(less(1)));
        }
    }
    for (base, f) in &bases[..n] {
        look(sets, base.as_str(), *f, w, &mut out);
    }
    out
}

fn look(sets: &str, base: &str, f: Form, word: &str, out: &mut Found) {
    for l in sets.lines() {
        let Some((kind, set)) = l.split_once(' ') else { continue };
        let kind = kind.as_bytes().first().copied().unwrap_or(0);
        let fits = match f {
            Form::Same => true,
            Form::S => kind == b'n' || kind == b'v',
            _ => kind == b'v',
        };
        if !fits || !set.split(',').any(|x| x == base) {
            continue;
        }
        for x in set.split(',').filter(|x| *x != base) {
            if let Some(x) = form(x, f).filter(|x| x.as_str() != word) {
                out.add(x, kind);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(w: &str) -> Vec<String> {
        let sets = include_str!("../../../system/tools/thesaurus/en.txt");
        let f = find(sets, w);
        f.words[..f.n].iter().map(|x| x.0.as_str().into()).collect()
    }

    #[test]
    fn words_of_the_same_meaning() {
        assert!(all("big").contains(&"large".into()));
        assert!(all("Quick").contains(&"speedy".into()));
        assert!(all("xyzzy").is_empty() && all("a").is_empty() && all("čaša").is_empty());
        for (w, x) in [("demonstrated", "established"), ("cars", "automobiles"), ("hurrying", "rushing")] {
            assert!(all(w).contains(&x.into()), "{w}: {:?}", all(w));
        }
        // No *showed*'s neighbour in a form that does not exist.
        assert!(!all("demonstrated").contains(&"showed".into()));
    }

    #[test]
    fn forms() {
        for (w, s, ed, ing) in [
            ("walk", "walks", "walked", "walking"),
            ("plan", "plans", "planned", "planning"),
            ("carry", "carries", "carried", "carrying"),
            ("like", "likes", "liked", "liking"),
            ("die", "dies", "died", "dying"),
            ("watch", "watches", "watched", "watching"),
            ("clean", "cleans", "cleaned", "cleaning"),
            ("agree", "agrees", "agreed", "agreeing"),
            ("enter", "enters", "entered", "entering"),
        ] {
            let f = |k| form(w, k).unwrap();
            assert_eq!((f(Form::S).as_str(), f(Form::Ed).as_str(), f(Form::Ing).as_str()), (s, ed, ing));
        }
        assert!(form("go", Form::Ed).is_none());
    }
}
