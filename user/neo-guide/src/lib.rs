//! neo-guide.library (alias wizard.library): the engine of Neo's guides
//! (steps 852 to 858, docs/WIZARDS.md).
//!
//! A guide is a small text file (`.guide`) that any program can run: the
//! questions it asks, the plan it tells in sentences, the Neo DOS commands
//! it runs and the commands that take it back. The engine is the same for
//! every guide, so the Installer, Prefs, the sound card and a teacher's
//! classroom guide all look and behave alike.
//!
//! "Library-shaped" (the BOOPSI and LIBS decision, option C): today a
//! static crate that Neo DOS carries; after Genode it becomes
//! `LIBS:neo-guide.library` with the same names (option B). It holds no
//! state of its own and needs no memory allocator: the caller gives the
//! text and the buffers.
//!
//! The file, one line each, fields split by `|`:
//!
//! ```text
//! GUIDE sound
//! TITLE Zvuk | Sound
//! ASK profile | Profil zvuka | Sound profile | everyday,studio | everyday | matters hw=sound
//! PLAN Profil zvuka biće {profile}. | The sound profile will be {profile}.
//! DO SOUND {profile}
//! UNDO SOUND {was:soundprof}
//! ```
//!
//! `ASK var | Serbian question | English question | choices | default |
//! flags`. Choices are comma separated (empty: free text). Flags: `matters`
//! (asked at the *Ask only what matters* level too), `need` (cannot be
//! empty), `known=<ENV name>` and `hw=<what>` (the invisible wizard, step
//! 856: when the answer is already known it is not asked). `{var}` in
//! PLAN, DO and UNDO is the answer, `{was:name}` the ENV value before the
//! guide ran.
//!
//! Inspired by: the Amiga Installer (Sylvan Technical Arts and Commodore,
//! AmigaOS 2.1, 1992: levels, *Pretend to install*, the log),
//! wizard.library and StormWizard (HAAGE & PARTNER, Amiga, 1996), the
//! Windows 95 wizards (Microsoft, 1995).

#![no_std]

/// The library's name, its Amiga alias and version.
pub const NAME: &str = "neo-guide.library";
pub const ALIAS: &str = "wizard.library";
pub const VERSION: &str = "0.1";

/// The three levels of one guide (step 853).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    /// *Guide me*: every question, one at a time, with Back.
    Guide = 1,
    /// *Ask only what matters*: the questions marked `matters`, and those
    /// that have no default; the rest take their default.
    Essential = 2,
    /// *Expert*: every question at once, as one form.
    Expert = 3,
}

impl Level {
    /// The level from a word or a number: GUIDE, ESSENTIAL, EXPERT (also
    /// in Serbian: VODI, BITNO, EKSPERT), 1, 2, 3.
    pub fn parse(word: &str) -> Option<Level> {
        let w = word.trim();
        let is = |list: &[&str]| list.iter().any(|x| w.eq_ignore_ascii_case(x));
        if is(&["1", "guide", "vodi", "novice", "водич", "води"]) {
            Some(Level::Guide)
        } else if is(&["2", "essential", "bitno", "average", "matters", "битно"]) {
            Some(Level::Essential)
        } else if is(&["3", "expert", "ekspert", "експерт"]) {
            Some(Level::Expert)
        } else {
            None
        }
    }

    /// From the number ENVARC: keeps.
    pub fn from_number(n: u64) -> Level {
        match n {
            2 => Level::Essential,
            3 => Level::Expert,
            _ => Level::Guide,
        }
    }

    /// The word for ENVARC: and scripts.
    pub fn word(self) -> &'static str {
        match self {
            Level::Guide => "guide",
            Level::Essential => "essential",
            Level::Expert => "expert",
        }
    }

    /// The name shown to people: (Serbian, English).
    pub fn names(self) -> (&'static str, &'static str) {
        match self {
            Level::Guide => ("Vodi me", "Guide me"),
            Level::Essential => ("Pitaj samo bitno", "Ask only what matters"),
            Level::Expert => ("Ekspert", "Expert"),
        }
    }
}

/// One question of a guide.
#[derive(Clone, Copy, Debug)]
pub struct Ask<'a> {
    pub var: &'a str,
    pub sr: &'a str,
    pub en: &'a str,
    /// Comma separated; empty for free text.
    pub choices: &'a str,
    pub default: &'a str,
    pub matters: bool,
    pub need: bool,
    /// The ENV name that may already hold the answer (step 856).
    pub known: &'a str,
    /// What `neo-hw` may already know (step 856): `sound`, `net`, `kbd`.
    pub hw: &'a str,
}

/// Why an answer was not taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    Empty,
    NotAChoice,
    TooLong,
    BadLetters,
}

impl Problem {
    /// What to say: (Serbian, English).
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            Problem::Empty => ("Ovde treba odgovor.", "This one needs an answer."),
            Problem::NotAChoice => (
                "To nije jedan od izbora; upiši reč ili broj.",
                "That is not one of the choices; type the word or its number.",
            ),
            Problem::TooLong => ("Predugo (najviše 60 znakova).", "Too long (60 letters at most)."),
            Problem::BadLetters => ("Bez znakova | { } i navodnika.", "No | { } or quotes, please."),
        }
    }
}

/// The longest answer.
pub const ANSWER_MAX: usize = 60;

impl<'a> Ask<'a> {
    /// The choices, one by one.
    pub fn choices(&self) -> impl Iterator<Item = &'a str> {
        self.choices.split(',').map(str::trim).filter(|c| !c.is_empty())
    }

    /// The question in the language asked for.
    pub fn question(&self, serbian: bool) -> &'a str {
        if serbian && !self.sr.is_empty() {
            self.sr
        } else {
            self.en
        }
    }

    /// Checks a typed answer (step 852, input checks). Empty takes the
    /// default; a number picks a choice. Returns the answer to keep.
    pub fn check<'t>(&self, typed: &'t str) -> Result<&'t str, Problem>
    where
        'a: 't,
    {
        let t = typed.trim();
        let t = if t.is_empty() { self.default } else { t };
        if t.is_empty() {
            return if self.need || !self.choices.is_empty() { Err(Problem::Empty) } else { Ok(t) };
        }
        if t.len() > ANSWER_MAX {
            return Err(Problem::TooLong);
        }
        if t.contains(['|', '{', '}', '"']) {
            return Err(Problem::BadLetters);
        }
        if self.choices.is_empty() {
            return Ok(t);
        }
        if let Ok(n) = t.parse::<usize>() {
            if let Some(c) = self.choices().nth(n.wrapping_sub(1)) {
                return Ok(c);
            }
        }
        self.choices().find(|c| c.eq_ignore_ascii_case(t)).ok_or(Problem::NotAChoice)
    }
}

/// One line of a guide.
#[derive(Clone, Copy, Debug)]
pub enum Line<'a> {
    Name(&'a str),
    Title(&'a str, &'a str),
    Ask(Ask<'a>),
    Plan(&'a str, &'a str),
    Do(&'a str),
    Undo(&'a str),
}

fn split2(rest: &str) -> (&str, &str) {
    match rest.split_once('|') {
        Some((a, b)) => (a.trim(), b.trim()),
        None => (rest.trim(), rest.trim()),
    }
}

fn parse_ask(rest: &str) -> Option<Ask<'_>> {
    let mut f = rest.split('|').map(str::trim);
    let var = f.next()?;
    if var.is_empty() || !var.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let sr = f.next().unwrap_or("");
    let en = f.next().unwrap_or(sr);
    let choices = f.next().unwrap_or("");
    let default = f.next().unwrap_or("");
    let flags = f.next().unwrap_or("");
    let mut ask = Ask { var, sr, en, choices, default, matters: false, need: false, known: "", hw: "" };
    for w in flags.split(' ') {
        if w.eq_ignore_ascii_case("matters") || w.eq_ignore_ascii_case("bitno") {
            ask.matters = true;
        } else if w.eq_ignore_ascii_case("need") {
            ask.need = true;
        } else if let Some(k) = w.strip_prefix("known=") {
            ask.known = k;
        } else if let Some(h) = w.strip_prefix("hw=") {
            ask.hw = h;
        }
    }
    Some(ask)
}

/// The lines of a guide, without comments and empty lines.
pub fn lines(text: &str) -> impl Iterator<Item = Line<'_>> {
    text.lines().filter_map(|l| {
        let l = l.trim();
        if l.is_empty() || l.starts_with('#') {
            return None;
        }
        let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
        let rest = rest.trim();
        let is = |w: &str| word.eq_ignore_ascii_case(w);
        if is("GUIDE") || is("VODIC") {
            Some(Line::Name(rest))
        } else if is("TITLE") {
            let (sr, en) = split2(rest);
            Some(Line::Title(sr, en))
        } else if is("ASK") || is("PITAJ") {
            parse_ask(rest).map(Line::Ask)
        } else if is("PLAN") {
            let (sr, en) = split2(rest);
            Some(Line::Plan(sr, en))
        } else if is("DO") || is("URADI") {
            Some(Line::Do(rest))
        } else if is("UNDO") || is("VRATI") {
            Some(Line::Undo(rest))
        } else {
            None
        }
    })
}

/// The guide's name (its GUIDE line).
pub fn name(text: &str) -> &str {
    lines(text).find_map(|l| if let Line::Name(n) = l { Some(n) } else { None }).unwrap_or("")
}

/// The guide's title: (Serbian, English).
pub fn title(text: &str) -> (&str, &str) {
    lines(text).find_map(|l| if let Line::Title(s, e) = l { Some((s, e)) } else { None }).unwrap_or(("", ""))
}

/// The guide's questions in order.
pub fn asks(text: &str) -> impl Iterator<Item = Ask<'_>> {
    lines(text).filter_map(|l| if let Line::Ask(a) = l { Some(a) } else { None })
}

/// How a question is handled at a level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    /// Asked (one by one, or on the Expert form).
    Ask,
    /// Not asked: its default is taken (*Ask only what matters*).
    Default,
    /// Not asked: already known, shown greyed (the invisible wizard, 856).
    Known,
}

/// What the engine does with a question at `level`, `known` when ENV or
/// neo-hw already has its answer.
pub fn decide(ask: &Ask, level: Level, known: bool) -> Decision {
    if known {
        return Decision::Known;
    }
    match level {
        Level::Essential if !ask.matters && !ask.default.is_empty() => Decision::Default,
        _ => Decision::Ask,
    }
}

/// How many answers a guide keeps, and how long a name is.
pub const ANSWERS: usize = 16;
const VAR_MAX: usize = 16;

/// The answers of one run: name and value pairs, in fixed memory.
#[derive(Clone, Copy)]
pub struct Answers {
    names: [[u8; VAR_MAX]; ANSWERS],
    values: [[u8; ANSWER_MAX]; ANSWERS],
    lens: [(u8, u8); ANSWERS],
    n: usize,
}

impl Default for Answers {
    fn default() -> Self {
        Self::new()
    }
}

impl Answers {
    pub const fn new() -> Answers {
        Answers { names: [[0; VAR_MAX]; ANSWERS], values: [[0; ANSWER_MAX]; ANSWERS], lens: [(0, 0); ANSWERS], n: 0 }
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    pub fn clear(&mut self) {
        self.n = 0;
    }

    /// Sets (or replaces) an answer; false when full or too long.
    pub fn set(&mut self, name: &str, value: &str) -> bool {
        if name.is_empty() || name.len() > VAR_MAX || value.len() > ANSWER_MAX {
            return false;
        }
        let at = (0..self.n).find(|&i| self.name(i).eq_ignore_ascii_case(name));
        let i = match at {
            Some(i) => i,
            None if self.n < ANSWERS => {
                self.n += 1;
                self.n - 1
            }
            None => return false,
        };
        self.names[i][..name.len()].copy_from_slice(name.as_bytes());
        self.values[i][..value.len()].copy_from_slice(value.as_bytes());
        self.lens[i] = (name.len() as u8, value.len() as u8);
        true
    }

    /// Takes the newest answer away (Back in *Guide me*).
    pub fn forget(&mut self, name: &str) {
        if let Some(i) = (0..self.n).find(|&i| self.name(i).eq_ignore_ascii_case(name)) {
            for k in i..self.n - 1 {
                self.names[k] = self.names[k + 1];
                self.values[k] = self.values[k + 1];
                self.lens[k] = self.lens[k + 1];
            }
            self.n -= 1;
        }
    }

    fn name(&self, i: usize) -> &str {
        core::str::from_utf8(&self.names[i][..self.lens[i].0 as usize]).unwrap_or("")
    }

    fn value(&self, i: usize) -> &str {
        core::str::from_utf8(&self.values[i][..self.lens[i].1 as usize]).unwrap_or("")
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        (0..self.n).find(|&i| self.name(i).eq_ignore_ascii_case(name)).map(|i| self.value(i))
    }

    /// Every answer: (name, value).
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        (0..self.n).map(|i| (self.name(i), self.value(i)))
    }

    /// Reads an answers file (step 855): `name=value` lines, `#` comments.
    /// Returns how many were taken.
    pub fn parse(&mut self, text: &str) -> usize {
        let mut got = 0;
        for l in text.lines() {
            let l = l.trim();
            if l.starts_with('#') || l.starts_with(';') {
                continue;
            }
            if let Some((n, v)) = l.split_once('=') {
                if self.set(n.trim(), v.trim().trim_matches('"')) {
                    got += 1;
                }
            }
        }
        got
    }

    /// Writes the answers as a file (step 855); returns the bytes used.
    pub fn write(&self, guide: &str, out: &mut [u8]) -> usize {
        let mut w = Out { out, n: 0 };
        w.push("# neo-guide.library answers for guide ");
        w.push(guide);
        w.push("\n# WIZARD ");
        w.push(guide);
        w.push(" ANSWERS=<this file> runs it with no questions\n");
        for (n, v) in self.iter() {
            w.push(n);
            w.push("=");
            w.push(v);
            w.push("\n");
        }
        w.n
    }
}

/// Bytes into a slice, cut when full.
pub struct Out<'b> {
    pub out: &'b mut [u8],
    pub n: usize,
}

impl Out<'_> {
    pub fn push(&mut self, s: &str) {
        let room = self.out.len() - self.n;
        let mut k = s.len().min(room);
        while k > 0 && !s.is_char_boundary(k) {
            k -= 1;
        }
        self.out[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
    }

    pub fn text(&self) -> &str {
        core::str::from_utf8(&self.out[..self.n]).unwrap_or("")
    }
}

/// Fills `{var}` with the answers and `{was:name}` with `was(name)` (the
/// ENV value before the guide ran). Returns the bytes written.
pub fn fill<'w>(template: &str, answers: &Answers, was: impl Fn(&str) -> Option<&'w str>, out: &mut [u8]) -> usize {
    let mut w = Out { out, n: 0 };
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        w.push(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            w.push(&rest[open..]);
            return w.n;
        };
        let key = &after[..close];
        if let Some(name) = key.strip_prefix("was:") {
            w.push(was(name).unwrap_or(""));
        } else {
            w.push(answers.get(key).unwrap_or(""));
        }
        rest = &after[close + 1..];
    }
    w.push(rest);
    w.n
}

/// True when an UNDO line, filled, still has every value: a `{was:x}`
/// that was empty makes the line useless, so it is skipped.
pub fn undo_complete<'w>(template: &str, was: impl Fn(&str) -> Option<&'w str>) -> bool {
    let mut rest = template;
    while let Some(i) = rest.find("{was:") {
        let after = &rest[i + 5..];
        let Some(close) = after.find('}') else { return true };
        if was(&after[..close]).is_none_or(|v| v.is_empty()) {
            return false;
        }
        rest = &after[close + 1..];
    }
    true
}

/// Which text a catalog holds (step 866).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tongue {
    /// Serbian; the Cyrillic one is made from it.
    Serbian,
    English,
}

/// The guide's texts as catalog lines (`key = text`), the way
/// `neo-locale` reads them: `title`, `ask.<var>`, `plan.<n>`. Each line
/// is handed to `put` so the caller may change its script (Cyrillic).
pub fn catalog(text: &str, tongue: Tongue, mut put: impl FnMut(&str, &str)) -> usize {
    let mut n = 0;
    let mut plan = 0;
    let mut key = [0u8; 48];
    for l in lines(text) {
        let (k, sr, en): (&str, &str, &str) = match l {
            Line::Title(sr, en) => ("title", sr, en),
            Line::Ask(a) => {
                let mut w = Out { out: &mut key, n: 0 };
                w.push("ask.");
                w.push(a.var);
                let kn = w.n;
                let k = core::str::from_utf8(&key[..kn]).unwrap_or("ask");
                put(k, if tongue == Tongue::Serbian { a.sr } else { a.en });
                n += 1;
                continue;
            }
            Line::Plan(sr, en) => {
                plan += 1;
                let mut w = Out { out: &mut key, n: 0 };
                w.push("plan.");
                let mut d = [0u8; 4];
                let mut i = d.len();
                let mut v = plan;
                while v > 0 && i > 0 {
                    i -= 1;
                    d[i] = b'0' + (v % 10) as u8;
                    v /= 10;
                }
                w.push(core::str::from_utf8(&d[i..]).unwrap_or("0"));
                let kn = w.n;
                let k = core::str::from_utf8(&key[..kn]).unwrap_or("plan");
                put(k, if tongue == Tongue::Serbian { sr } else { en });
                n += 1;
                continue;
            }
            _ => continue,
        };
        put(k, if tongue == Tongue::Serbian { sr } else { en });
        n += 1;
    }
    n
}
