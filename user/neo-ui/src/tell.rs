//! "Tell it what you want" (steps 1682 and 1746): which of a program's
//! commands a few words mean, in Serbian (both scripts, with or without
//! the marks on the letters) or in English.
//!
//! End user: type *margine* or *bigger letters*; the command is there.
//! Power user: `score` is the whole rule, and it is the same everywhere.
//!
//! Every word asked has to mean something in the command's words: the word
//! itself, its beginning, the same word in another case (*marginu*,
//! *margine*) or with one letter wrong. Small words (*kako*, *the*) may
//! mean nothing. No model and no guessing beyond that.
//!
//! Inspired by: Word 2016's *Tell me*; LibreOffice's command search (FLOSS,
//! 2021); Ubuntu's HUD (FLOSS, 2012).

/// Words that may stay without a match.
const SMALL: &str =
    " a an and da do e gde how i in into it je kako me mi moj moja my na ne o of on or please se sa staviti \
stavi the this to u uradi hocu i'd want with za make napravi put set tekst text ";

/// Letters a word has here at most; the rest is not looked at.
pub const LONG: usize = 20;

/// One word: small letters, without marks, in Latin.
#[derive(Clone, Copy, Default)]
pub struct Word {
    b: [u8; LONG],
    n: usize,
}

impl Word {
    fn put(&mut self, s: &str) {
        for b in s.bytes() {
            if self.n < LONG {
                self.b[self.n] = b;
                self.n += 1;
            }
        }
    }
    pub fn get(&self) -> &[u8] {
        &self.b[..self.n]
    }
}

const CYRILLIC: [(char, &str); 30] = [
    ('а', "a"),
    ('б', "b"),
    ('в', "v"),
    ('г', "g"),
    ('д', "d"),
    ('ђ', "dj"),
    ('е', "e"),
    ('ж', "z"),
    ('з', "z"),
    ('и', "i"),
    ('ј', "j"),
    ('к', "k"),
    ('л', "l"),
    ('љ', "lj"),
    ('м', "m"),
    ('н', "n"),
    ('њ', "nj"),
    ('о', "o"),
    ('п', "p"),
    ('р', "r"),
    ('с', "s"),
    ('т', "t"),
    ('ћ', "c"),
    ('у', "u"),
    ('ф', "f"),
    ('х', "h"),
    ('ц', "c"),
    ('ч', "c"),
    ('џ', "dz"),
    ('ш', "s"),
];

/// The words of `t`, each folded, to `f`.
pub fn words(t: &str, f: &mut dyn FnMut(&Word)) {
    let mut w = Word::default();
    for c in t.chars().chain([' ']) {
        let c = c.to_lowercase().next().unwrap_or(c);
        match c {
            'č' | 'ć' => w.put("c"),
            'š' => w.put("s"),
            'ž' => w.put("z"),
            'đ' => w.put("dj"),
            c if c.is_ascii_alphanumeric() => w.put(c.encode_utf8(&mut [0; 4])),
            c => match CYRILLIC.iter().find(|x| x.0 == c) {
                Some(x) => w.put(x.1),
                None if w.n > 0 => {
                    f(&w);
                    w = Word::default();
                }
                None => {}
            },
        }
    }
}

/// Whether one letter more, less, other or changed in place makes `a` `b`.
fn near(a: &[u8], b: &[u8]) -> bool {
    let (a, b) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if b.len() - a.len() > 1 || a.len() < 5 {
        return false;
    }
    let Some(k) = (0..a.len()).find(|&i| a[i] != b[i]) else { return true };
    if a.len() < b.len() {
        return a[k..] == b[k + 1..];
    }
    a[k + 1..] == b[k + 1..] || k + 1 < a.len() && a[k] == b[k + 1] && a[k + 1] == b[k] && a[k + 2..] == b[k + 2..]
}

/// How well an asked word `a` is the command's word `b`: 0 not at all.
fn like(a: &[u8], b: &[u8]) -> u32 {
    if a == b {
        return 10;
    }
    if b.starts_with(a) {
        return if a.len() >= 3 { 7 } else { 4 };
    }
    // The same word in another case or number: margine, marginu.
    let same = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    if same >= 4 && same + 2 >= a.len() && same + 3 >= b.len() {
        return 6;
    }
    if near(a, b) {
        return 3;
    }
    0
}

/// How well `asked` means the command whose words are `said`, the first of
/// them its name. 0 when it does not.
pub fn score(asked: &str, said: &[&str]) -> u32 {
    let (mut sum, mut any, mut lost) = (0, false, false);
    words(asked, &mut |a| {
        let mut best = 0;
        for (k, s) in said.iter().enumerate() {
            let mut at = 0;
            words(s, &mut |b| {
                // Its name counts more, and the first word of it most.
                let l = like(a.get(), b.get());
                let v = if l == 0 { 0 } else { l * 4 + if k > 0 { 0 } else { 3u32.saturating_sub(at) + 1 } };
                best = best.max(v);
                at += 1;
            });
        }
        let small = || {
            let w = a.get();
            SMALL
                .as_bytes()
                .windows(w.len() + 2)
                .any(|x| x[0] == b' ' && x[w.len() + 1] == b' ' && &x[1..=w.len()] == w)
        };
        if best > 0 {
            any = true;
            sum += best;
        } else if !small() {
            lost = true;
        }
    });
    if any && !lost {
        sum
    } else {
        0
    }
}

/// The best `to.len()` of `n` commands, best first; the number found.
pub fn best(n: usize, of: &mut dyn FnMut(usize) -> u32, to: &mut [usize]) -> usize {
    let mut last = (u32::MAX, 0);
    for k in 0..to.len() {
        let mut top: Option<(u32, usize)> = None;
        for i in 0..n {
            let s = of(i);
            let after = s > 0 && (s < last.0 || s == last.0 && i > last.1);
            if after && (k > 0 || s > 0) && top.is_none_or(|t| s > t.0) {
                top = Some((s, i));
            }
        }
        let Some(t) = top else { return k };
        to[k] = t.1;
        last = t;
    }
    to.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARGINS: [&str; 2] = ["Strana: papir, margine", "Page: paper, margins orientation"];
    const NUMBERS: [&str; 2] = ["Lista sa brojevima", "Numbered list numeracija nabrajanje"];

    #[test]
    fn both_languages_and_scripts() {
        for w in ["margine", "marginu", "МАРГИНЕ", "margins", "margin", "papir", "kako da stavim margine", "mragine"]
        {
            if w.starts_with("kako") {
                // "stavim" is not among the small words.
                assert_eq!(score(w, &MARGINS), 0);
                assert!(score("kako margine", &MARGINS) > 0);
            } else {
                assert!(score(w, &MARGINS) > 0, "{w}");
            }
            assert_eq!(score(w, &NUMBERS), 0, "{w}");
        }
        assert!(score("numeraciju", &NUMBERS) > 0);
        assert!(score("нумерација", &NUMBERS) > 0);
        assert!(score("podvučeno", &["Podvuceno"]) > 0 && score("podvuceno", &["Podvučeno"]) > 0);
        assert!(score("ђаци", &["Djaci"]) > 0);
    }

    #[test]
    fn words_that_mean_nothing() {
        assert_eq!(score("", &MARGINS), 0);
        assert_eq!(score("the", &MARGINS), 0);
        assert_eq!(score("margine banana", &MARGINS), 0);
        assert_eq!(score("x", &MARGINS), 0);
    }

    #[test]
    fn the_best_first() {
        let all = [&MARGINS[..], &NUMBERS[..], &["Margina slike", "picture"][..]];
        let mut to = [9; 2];
        let n = best(3, &mut |k| score("margina", all[k]), &mut to);
        assert_eq!((n, to), (2, [2, 0]));
        assert_eq!(best(3, &mut |_| 0, &mut to), 0);
        // Equal ones in their own order.
        let n = best(3, &mut |_| 5, &mut to);
        assert_eq!((n, to), (2, [0, 1]));
    }
}
