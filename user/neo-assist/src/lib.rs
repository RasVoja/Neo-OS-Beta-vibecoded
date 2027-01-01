//! neo-assist.library (step 1428): assistance without a model.
//!
//! Plain rules over plain text, in Serbian (Latin and Cyrillic) and
//! English. Nothing is written by a machine and nothing leaves the
//! computer:
//!
//! - [`summary`] picks whole sentences of the text itself: the ones whose
//!   words come back most often, few that say the same (SumBasic, 2005).
//! - [`dates`] finds dates and deadlines: `28.12.2026.`, `28. decembra`,
//!   `December 28`, *sutra*, *do petka*, *in 3 days*.
//! - [`Words::shared`] says how close two texts are, by the words they
//!   share.
//! - [`todo`] finds the first open `- [ ]` item.
//!
//! No heap: the caller gives the tables. Damaged text does no harm.
//!
//! Inspired by: Luhn's *Automatic Creation of Literature Abstracts* (IBM,
//! 1958), SumBasic (Nenkova and Vanderwende, 2005), Apple's Summary
//! Service (Mac OS X, 2001) and Data Detectors (1998), the Newton's
//! Assist (1993).

#![no_std]

#[cfg(test)]
extern crate std;

/// A piece of the text: where it starts and ends, in bytes.
pub type Span = (usize, usize);

// ---- letters and words ----

/// One letter in lower case, without Serbian marks and in Latin script,
/// so *Чаша*, *čaša* and *casa* are one word. Up to two letters.
fn plain(c: char) -> [u8; 2] {
    let l = c.to_lowercase().next().unwrap_or(c);
    let one = |b: u8| [b, 0];
    match l {
        'a'..='z' | '0'..='9' => one(l as u8),
        'č' | 'ć' | 'ч' | 'ћ' | 'ц' => one(b'c'),
        'š' | 'ш' => one(b's'),
        'ž' | 'ж' => one(b'z'),
        'đ' | 'ђ' => *b"dj",
        'а' => one(b'a'),
        'б' => one(b'b'),
        'в' => one(b'v'),
        'г' => one(b'g'),
        'д' => one(b'd'),
        'е' => one(b'e'),
        'з' => one(b'z'),
        'и' => one(b'i'),
        'ј' => one(b'j'),
        'к' => one(b'k'),
        'л' => one(b'l'),
        'љ' => *b"lj",
        'м' => one(b'm'),
        'н' => one(b'n'),
        'њ' => *b"nj",
        'о' => one(b'o'),
        'п' => one(b'p'),
        'р' => one(b'r'),
        'с' => one(b's'),
        'т' => one(b't'),
        'у' => one(b'u'),
        'ф' => one(b'f'),
        'х' => one(b'h'),
        'џ' => *b"dz",
        _ => one(b'?'),
    }
}

/// A word in plain letters, up to 24 of them.
#[derive(Clone, Copy)]
struct Plain {
    b: [u8; 24],
    n: usize,
}

impl Plain {
    fn of(word: &str) -> Plain {
        let mut p = Plain { b: [0; 24], n: 0 };
        for c in word.chars() {
            for b in plain(c) {
                if b != 0 && p.n < 24 {
                    p.b[p.n] = b;
                    p.n += 1;
                }
            }
        }
        p
    }

    fn bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }

    fn is(&self, list: &[&str]) -> bool {
        list.iter().any(|w| w.as_bytes() == self.bytes())
    }

    /// Without its ending, so *računar*, *računara* and *računarima* are
    /// one word, and *file* and *files*. Rough on purpose.
    fn stem(&self) -> &[u8] {
        const ENDS: [&str; 20] = [
            "ovima", "evima", "ing", "ama", "ima", "ega", "og", "om", "em", "oj", "ih", "im", "es", "ed", "a", "e",
            "i", "o", "u", "s",
        ];
        let b = self.bytes();
        for e in ENDS {
            if b.len() >= e.len() + 4 && b.ends_with(e.as_bytes()) {
                return &b[..b.len() - e.len()];
            }
        }
        b
    }
}

/// Words that say nothing about what a text is about.
const EMPTY_WORDS: &str = " i u na je se da su za od sa ne to kao koji koja koje ali ili a o iz do po pri bez kad kada ako \
sto jer samo vec jos bi ce smo ste sam si nije nisu bio bila bilo biti ima imaju moze mogu treba ovaj ova ovo taj ta te \
ti mi vi on ona ono oni ih ga mu joj im svi sve sva svoj svoje njegov njen nas vas kroz pod nad pred posle pre izmedju \
gde kako zato zbog dok pa onda tako vrlo veoma vise manje neki neka neko nesto svaki svaka the a an and or of to in on \
at for with from by as is are was were be been it its this that these those not no but if then than so we you he she \
they them his her our your their i me my can could will would should has have had do does did which who what when where \
how there here also more most some any all one very just into out up down over under about after before ";

fn says_nothing(p: &Plain) -> bool {
    if p.n < 3 || p.b[0].is_ascii_digit() {
        return true;
    }
    let w = p.bytes();
    EMPTY_WORDS.as_bytes().windows(p.n + 2).any(|s| s[0] == b' ' && s[p.n + 1] == b' ' && &s[1..=p.n] == w)
}

/// The words of a piece of text, with where each one starts and ends.
fn words(text: &str) -> impl Iterator<Item = Span> + '_ {
    let mut at = 0;
    core::iter::from_fn(move || {
        let rest = &text[at..];
        let start = at + rest.char_indices().find(|(_, c)| c.is_alphanumeric())?.0;
        let end =
            text[start..].char_indices().find(|(_, c)| !c.is_alphanumeric()).map_or(text.len(), |(i, _)| start + i);
        at = end;
        Some((start, end))
    })
}

fn hash(b: &[u8]) -> u32 {
    let h = b.iter().fold(0x811C_9DC5u32, |h, &x| (h ^ x as u32).wrapping_mul(0x0100_0193));
    h.max(1)
}

/// How many different words a table holds; the rest are not counted.
pub const MOST_WORDS: usize = 1024;

/// How often each word of a text comes back.
pub struct Words {
    slot: [(u32, u16); MOST_WORDS],
    /// Words counted, with repeats.
    pub all: u32,
}

impl Default for Words {
    fn default() -> Self {
        Words::new()
    }
}

impl Words {
    pub const fn new() -> Words {
        Words { slot: [(0, 0); MOST_WORDS], all: 0 }
    }

    /// Counts the words of `text` from the start again.
    pub fn count(&mut self, text: &str) {
        self.slot.fill((0, 0));
        self.all = 0;
        for (s, e) in words(text) {
            let p = Plain::of(&text[s..e]);
            if says_nothing(&p) {
                continue;
            }
            let h = hash(p.stem());
            if let Some(k) = self.place(h) {
                self.slot[k] = (h, self.slot[k].1.saturating_add(1));
                self.all += 1;
            }
        }
    }

    /// Where word `h` is or would go; None when the table is full.
    fn place(&self, h: u32) -> Option<usize> {
        let from = h as usize % MOST_WORDS;
        (0..64).map(|k| (from + k) % MOST_WORDS).find(|&k| self.slot[k].0 == h || self.slot[k].0 == 0)
    }

    fn times(&self, h: u32) -> u16 {
        self.place(h).map_or(0, |k| self.slot[k].1)
    }

    /// How close another text is, 0 to 100: the shared words, by how often
    /// both use them (the cosine of the two counts).
    pub fn shared(&self, other: &Words) -> u32 {
        let (mut both, mut one, mut two) = (0u64, 0u64, 0u64);
        for &(h, n) in &self.slot {
            if h != 0 {
                both += n as u64 * other.times(h) as u64;
                one += n as u64 * n as u64;
            }
        }
        for &(_, n) in &other.slot {
            two += n as u64 * n as u64;
        }
        let under = (one * two).isqrt();
        if under == 0 {
            0
        } else {
            (both * 100 / under).min(100) as u32
        }
    }
}

// ---- sentences ----

/// Shortened words whose full stop does not end a sentence.
const SHORT: [&str; 26] = [
    "npr", "tj", "tzv", "dr", "mr", "prof", "br", "str", "ul", "god", "st", "min", "sek", "sl", "ing", "ref", "tel",
    "eg", "ie", "etc", "vs", "mrs", "ms", "no", "fig", "approx",
];

/// Calls `f` for each sentence of running text and list items. Headings,
/// tables, code and rules of Markdown are left out; a line that goes on in
/// the next one is one sentence.
pub fn sentences(text: &str, mut f: impl FnMut(Span)) {
    let mut code = false;
    // The sentence under way: where it began, where its last letter ended.
    let mut open: Option<Span> = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let from = at;
        at += line.len();
        let body = line.trim();
        if body.starts_with("```") {
            code = !code;
        }
        let aside = code
            || body.is_empty()
            || body.starts_with(['#', '|'])
            || body.starts_with("```")
            || body.bytes().all(|b| matches!(b, b'-' | b'*' | b'=' | b'_' | b' '));
        if aside {
            open.take().into_iter().for_each(&mut f);
            continue;
        }
        let mut s = from + (line.len() - line.trim_start().len());
        // A list item, a quote: a new sentence without its mark.
        let mark = ["- [ ] ", "- [x] ", "- [X] ", "- ", "* ", "+ ", "> "].iter().find(|m| body.starts_with(**m));
        if let Some(m) = mark {
            open.take().into_iter().for_each(&mut f);
            s += m.len();
        }
        let end = from + line.trim_end().len();
        if s >= end {
            continue;
        }
        let mut start = open.map_or(s, |(b, _)| b);
        let part = &text[s..end];
        for (i, c) in part.char_indices() {
            if s + i < start || !matches!(c, '.' | '!' | '?' | '…') {
                continue;
            }
            let mut stop = s + i + c.len_utf8();
            let after = &text[stop..end];
            // Quotes and brackets that close belong to the sentence.
            let close: usize = after
                .chars()
                .take_while(|c| matches!(c, '"' | '”' | '“' | '\'' | ')' | '*' | '.'))
                .map(char::len_utf8)
                .sum();
            let next = after[close..].chars().next();
            if next.is_some_and(|c| !c.is_whitespace())
                || (c == '.' && goes_on(&text[start..stop - 1], &after[close..]))
            {
                continue;
            }
            stop += close;
            if stop > start {
                f((start, stop));
            }
            start = stop + (text[stop..end].len() - text[stop..end].trim_start().len());
        }
        open = (start < end).then_some((start, end));
    }
    open.into_iter().for_each(&mut f);
}

/// Is a full stop after `before` inside the sentence: a shortened word, a
/// date's day (`28. decembra`, `28. 12.`), or a small letter comes next.
fn goes_on(before: &str, after: &str) -> bool {
    let word = before.rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
    if !word.is_empty() && Plain::of(word).is(&SHORT) {
        return true;
    }
    let next = after.trim_start().chars().next();
    let figure = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    next.is_some_and(|c| c.is_lowercase()) || figure(next) && figure(word.chars().next())
}

/// The table [`summary`] works in.
pub struct Summary {
    words: Words,
}

impl Default for Summary {
    fn default() -> Self {
        Summary::new()
    }
}

impl Summary {
    pub const fn new() -> Summary {
        Summary { words: Words::new() }
    }

    /// Picks up to `out.len()` key sentences of `text`, in the text's own
    /// order; returns how many. A text with hardly more sentences than
    /// asked for gives fewer: there is nothing to leave out of it.
    pub fn pick(&mut self, text: &str, out: &mut [Span]) -> usize {
        self.words.count(text);
        let mut total = 0;
        sentences(text, |s| total += (words_in(text, s) >= 4) as usize);
        let want = out.len().min(total.div_ceil(3));
        let mut n = 0;
        while n < want {
            let mut best = (0u64, (0, 0));
            let mut k = 0u64;
            sentences(text, |s| {
                let len = words_in(text, s) as u64;
                if len < 4 || out[..n].contains(&s) {
                    k += 1;
                    return;
                }
                let mut sum = 0u64;
                let mut seen = [0u32; 48];
                let mut m = 0;
                for (a, b) in words(&text[s.0..s.1]) {
                    let p = Plain::of(&text[s.0 + a..s.0 + b]);
                    let h = hash(p.stem());
                    if says_nothing(&p) || seen[..m].contains(&h) {
                        continue;
                    }
                    if m < seen.len() {
                        seen[m] = h;
                        m += 1;
                    }
                    sum += self.words.times(h) as u64 * 1000;
                }
                // Long sentences carry more words: their sum is divided by
                // the length, but not all the way, and 8 is the least.
                let mut score = sum * 10 / (len + 8);
                // The first sentence usually says what the text is about.
                if k == 0 {
                    score += score / 4;
                }
                k += 1;
                if score > best.0 {
                    best = (score, s);
                }
            });
            if best.0 == 0 {
                break;
            }
            out[n] = best.1;
            n += 1;
            // What is said counts half from now on, so the next sentence
            // says something else.
            let (a, b) = best.1;
            for (s, e) in words(&text[a..b]) {
                let h = hash(Plain::of(&text[a + s..a + e]).stem());
                if let Some(i) = self.words.place(h).filter(|&i| self.words.slot[i].0 == h) {
                    self.words.slot[i].1 = self.words.slot[i].1.div_ceil(3);
                }
            }
        }
        out[..n].sort_unstable();
        n
    }
}

fn words_in(text: &str, (a, b): Span) -> usize {
    words(&text[a..b]).count()
}

/// The first open to-do item (`- [ ] …`) and how many there are.
pub fn todo(text: &str) -> Option<(Span, usize)> {
    let mut at = 0;
    let mut first = None;
    let mut n = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim();
        if let Some(rest) = body.strip_prefix("- [ ] ").filter(|r| !r.trim().is_empty()) {
            n += 1;
            let end = at + line.trim_end().len();
            first = first.or(Some((end - rest.len(), end)));
        }
        at += line.len();
    }
    first.map(|s| (s, n))
}

// ---- dates ----

/// Days since 1 January 1970 (Howard Hinnant's algorithm, public domain).
pub fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Year, month and day of a day number.
pub fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

/// A date the text names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Found {
    /// Days since 1970.
    pub day: i64,
    /// The words of the date itself.
    pub at: Span,
    /// The sentence it stands in.
    pub sentence: Span,
    /// The text says *by then*: *do*, *rok*, *najkasnije*, *by*, *due*.
    pub deadline: bool,
}

const MONTHS: [&[&str]; 12] = [
    &["januar", "januara", "januaru", "sijecnja", "january", "jan"],
    &["februar", "februara", "februaru", "february", "feb"],
    &["mart", "marta", "martu", "march", "mar"],
    &["april", "aprila", "aprilu", "apr"],
    &["maj", "maja", "maju", "may"],
    &["jun", "juna", "junu", "juni", "june"],
    &["jul", "jula", "julu", "juli", "july"],
    &["avgust", "avgusta", "avgustu", "august", "aug"],
    &["septembar", "septembra", "septembru", "september", "sep", "sept"],
    &["oktobar", "oktobra", "oktobru", "october", "okt", "oct"],
    &["novembar", "novembra", "novembru", "november", "nov"],
    &["decembar", "decembra", "decembru", "december", "dec"],
];

const WEEKDAYS: [&[&str]; 7] = [
    &["ponedeljak", "ponedeljka", "ponedeljku", "monday"],
    &["utorak", "utorka", "utorku", "tuesday"],
    &["sreda", "srede", "sredu", "sredi", "wednesday"],
    &["cetvrtak", "cetvrtka", "cetvrtku", "thursday"],
    &["petak", "petka", "petku", "friday"],
    &["subota", "subote", "subotu", "suboti", "saturday"],
    &["nedelja", "nedelje", "nedelju", "nedelji", "sunday"],
];

const BY: [&str; 16] = [
    "do",
    "rok",
    "roka",
    "roku",
    "najkasnije",
    "zakljucno",
    "by",
    "due",
    "until",
    "till",
    "before",
    "deadline",
    "latest",
    "predati",
    "dospeva",
    "istice",
];

const NUMBERS: [&[&str]; 8] = [
    &[],
    &["jedan", "one"],
    &["dva", "dve", "two"],
    &["tri", "three"],
    &["cetiri", "four"],
    &["pet", "five"],
    &["sest", "six"],
    &["sedam", "seven"],
];

fn number(w: &str) -> Option<i64> {
    if !w.is_empty() && w.len() <= 4 && w.bytes().all(|b| b.is_ascii_digit()) {
        return w.parse().ok();
    }
    let p = Plain::of(w);
    NUMBERS.iter().position(|l| p.is(l)).map(|k| k as i64)
}

fn day_ok(y: i64, m: i64, d: i64) -> Option<i64> {
    let ok = (1900..=2199).contains(&y) && (1..=12).contains(&m) && d >= 1;
    ok.then(|| days(y, m, d)).filter(|&z| civil(z) == (y, m, d))
}

/// A day and month without a year: this year's, or the next one's when it
/// passed more than two months ago (in December, *5. januar* is ahead); in
/// January and February, *20.12.* is still last December.
fn this_or_next(m: i64, d: i64, today: i64) -> Option<i64> {
    let y = civil(today).0;
    if let Some(z) = day_ok(y - 1, m, d).filter(|&z| z >= today - 60) {
        return Some(z);
    }
    let z = day_ok(y, m, d);
    match z {
        Some(z) if z >= today - 60 => Some(z),
        _ => day_ok(y + 1, m, d).or(z),
    }
}

/// Finds the dates in `text`, seen from the day `today`; returns how many.
/// The same day twice in one sentence is one.
pub fn dates(text: &str, today: i64, out: &mut [Found]) -> usize {
    let mut n = 0;
    sentences(text, |s| {
        let body = &text[s.0..s.1];
        // The words of the sentence; a date needs at most the last few.
        let mut skip = 0;
        for (a, b) in words(body) {
            if a < skip || n == out.len() {
                continue;
            }
            let Some((day, end)) = date_at(body, (a, b), today) else { continue };
            skip = end;
            let twice = out[..n].iter().any(|f| f.day == day && f.sentence == s);
            if twice {
                continue;
            }
            let mut before = [""; 3];
            for (x, y) in words(&body[..a]) {
                before = [before[1], before[2], &body[x..y]];
            }
            let deadline = before.iter().any(|w| Plain::of(w).is(&BY));
            out[n] = Found { day, at: (s.0 + a, s.0 + end), sentence: s, deadline };
            n += 1;
        }
    });
    n
}

/// Is there a date at the word `(a, b)`? The day and where it ends.
fn date_at(t: &str, (a, b): Span, today: i64) -> Option<(i64, usize)> {
    let w = &t[a..b];
    let p = Plain::of(w);
    // The words after this one, only over spaces, full stops and commas.
    let follow = |from: usize| -> Option<Span> {
        let (x, y) = words(&t[from..]).next()?;
        let gap = &t[from..from + x];
        (gap.len() <= 3 && gap.bytes().all(|b| matches!(b, b' ' | b'.' | b',' | b'\n'))).then_some((from + x, from + y))
    };
    if p.is(&["danas", "today", "veceras", "tonight"]) {
        return Some((today, b));
    }
    if p.is(&["sutra", "tomorrow"]) {
        return Some((today + 1, b));
    }
    if p.is(&["prekosutra"]) {
        return Some((today + 2, b));
    }
    if p.is(&["sledece", "iduce", "next"]) {
        let (x, y) = follow(b)?;
        if Plain::of(&t[x..y]).is(&["nedelje", "sedmice", "week"]) {
            return Some((today + 7, y));
        }
    }
    // "za 3 dana", "in two weeks", "za nedelju dana".
    if p.is(&["za", "in", "within", "kroz"]) {
        let (x, y) = follow(b)?;
        let unit = |w: &str| {
            let p = Plain::of(w);
            if p.is(&["dan", "dana", "day", "days"]) {
                Some(1)
            } else if p.is(&["nedelju", "nedelje", "nedelja", "sedmicu", "sedmice", "week", "weeks"]) {
                Some(7)
            } else {
                None
            }
        };
        if let Some(k) = number(&t[x..y]) {
            let (u, v) = follow(y)?;
            return unit(&t[u..v]).map(|d| (today + k * d, v));
        }
        let (u, v) = follow(y)?;
        if unit(&t[x..y]) == Some(7) && unit(&t[u..v]) == Some(1) {
            return Some((today + 7, v));
        }
        return None;
    }
    if let Some(k) = WEEKDAYS.iter().position(|l| p.is(l)) {
        // 1 January 1970 was a Thursday; Monday is 0. The same weekday as
        // today means the next one.
        let now = (today + 3).rem_euclid(7);
        // "nedelje" is also *weeks*: only after a word like "do", "u".
        if k == 6 && !p.is(&["sunday"]) {
            let last = words(&t[..a]).last().map(|(x, y)| Plain::of(&t[x..y]));
            if !last.is_some_and(|l| l.is(&["do", "u", "za", "od"])) {
                return None;
            }
        }
        let ahead = (k as i64 - now).rem_euclid(7);
        return Some((today + if ahead == 0 { 7 } else { ahead }, b));
    }
    // "December 28, 2026".
    if let Some(m) = MONTHS.iter().position(|l| p.is(l)) {
        let (x, y) = follow(b)?;
        let d = number(&t[x..y]).filter(|d| (1..=31).contains(d) && t.as_bytes()[x].is_ascii_digit())?;
        if let Some((u, v)) = follow(y) {
            if let Some(year) = number(&t[u..v]).filter(|y| *y >= 1900) {
                return day_ok(year, m as i64 + 1, d).map(|z| (z, v));
            }
        }
        return this_or_next(m as i64 + 1, d, today).map(|z| (z, y));
    }
    // What is left begins with a figure.
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(w) || w.len() > 4 || a > 0 && matches!(t.as_bytes()[a - 1], b'.' | b'-' | b'/' | b':' | b',') {
        return None;
    }
    let first: i64 = w.parse().ok()?;
    let sep = *t.as_bytes().get(b)?;
    // "28. decembra 2026", "28 December".
    if first <= 31 {
        if let Some((x, y)) = follow(b) {
            let q = Plain::of(&t[x..y]);
            if let Some(m) = MONTHS.iter().position(|l| q.is(l)) {
                if let Some((u, v)) = follow(y) {
                    if let Some(year) = number(&t[u..v]).filter(|n| *n >= 1900) {
                        return day_ok(year, m as i64 + 1, first).map(|z| (z, v));
                    }
                }
                return this_or_next(m as i64 + 1, first, today).map(|z| (z, y));
            }
        }
    }
    if !matches!(sep, b'.' | b'-' | b'/') {
        return None;
    }
    // 28.12.2026, 28. 12. 2026, 2026-12-28, 28/12/2026, 28.12.
    let gap = |from: usize| from + (sep == b'.' && t.as_bytes().get(from) == Some(&b' ')) as usize;
    let num = |from: usize| -> Option<(i64, usize)> {
        let n = t[from..].bytes().take_while(u8::is_ascii_digit).count();
        (1..=4).contains(&n).then(|| (t[from..from + n].parse().unwrap_or(0), from + n))
    };
    let (second, e2) = num(gap(b + 1))?;
    if t.as_bytes().get(e2) == Some(&sep) {
        if let Some((third, e3)) = num(gap(e2 + 1)) {
            // A letter right after it: a part number, not a date.
            if t[e3..].chars().next().is_some_and(char::is_alphanumeric) {
                return None;
            }
            let (y, m, d) = if w.len() == 4 { (first, second, third) } else { (third, second, first) };
            if y >= 1900 {
                return day_ok(y, m, d).map(|z| (z, e3));
            }
            return None;
        }
        // "28.12.": with its full stop, and not a time ("u 12.10.").
        let last = words(&t[..a]).last().map(|(x, y)| Plain::of(&t[x..y]));
        if sep == b'.' && first <= 31 && !last.is_some_and(|l| l.is(&["u", "at", "oko"])) {
            return this_or_next(second, first, today).map(|z| (z, e2 + 1));
        }
    }
    None
}

#[cfg(test)]
mod tests;
