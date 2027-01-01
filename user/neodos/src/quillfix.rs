//! Quick correct in Quill (step 1663): what `neo_page::quick` says about
//! the letter just typed goes in as a step of its own, so undo takes back
//! the correction and leaves what was typed. The window switches the rules
//! and keeps the person's own pairs.
//!
//! End user: it works while you write; *Quick fix* in F9 opens the window.
//! Power user: `QUILL FIX ON|OFF|LIST`, `QUILL FIX ADD a b`, `QUILL FIX
//! DASHES OFF`, `QUILL FIX TRY "text"`, `ENVARC:quillfix`,
//! `ENVARC:quillrules`, `ENVARC:quillquotes`, `DH0:quillfix.txt`,
//! `QUILLFIX 1` in Neo BASIC.
//!
//! Inspired by: see `neo_page::quick`.

use crate::looks::{keep, now_text};
use crate::quillpage::Page;
use crate::quillwin::{h, tr_static as say, w, Doc, ACCENT, BAR, INK, MUTED, SELECT};
use crate::{tr, Shell, Txt};
use core::fmt::Write;
use neo_gfx::Canvas;
use neo_page::quick::{self, Fix};
use neo_page::What;
use neo_rt::println;

const FILE: &str = "DH0:quillfix.txt";
const HEAD: &str = "# wrong = right\n";

/// The rules in the order of their bits: the word, SR, EN, an example.
const RULES: [(&str, &str, &str, &str); 6] = [
    ("quotes", "Navodnici i apostrof", "Quotes and apostrophe", ""),
    ("dashes", "Crte", "Dashes", "--  –   ---  —"),
    ("dots", "Tri tačke", "Three dots", "...  …"),
    ("signs", "Znaci", "Signs", "(c) ©  (r) ®  (tm) ™  -> →"),
    ("capitals", "Veliko slovo posle tačke", "Capital after a full stop", "a. b  a. B"),
    ("words", "Česte greške i tvoji parovi", "Common slips and your pairs", "nebi  ne bi"),
];

pub fn on() -> bool {
    !now_text(b"quillfix").trim().eq_ignore_ascii_case("off")
}

fn rules() -> u8 {
    let t = now_text(b"quillrules").trim();
    if t.is_empty() {
        return quick::ALL;
    }
    let has = |n: &str| t.split_whitespace().any(|x| x.eq_ignore_ascii_case(n));
    (0..6).filter(|k| has(RULES[*k].0)).fold(0, |a, k| a | 1 << k)
}

fn serbian() -> bool {
    match now_text(b"quillquotes").trim() {
        t if t.eq_ignore_ascii_case("sr") => true,
        t if t.eq_ignore_ascii_case("en") => false,
        _ => crate::dos_lang() >= 2,
    }
}

pub struct Fixer {
    on: bool,
    rules: u8,
    serbian: bool,
    /// `DH0:quillfix.txt` as it is: a pair in a row.
    own: [u8; 3072],
    n: usize,
    /// The window: the row (0 the switch, 1 to 6 the rules, the pairs).
    pub window: Option<usize>,
    line: Txt,
    /// The bytes of a letter that came so far.
    part: [u8; 4],
    have: usize,
    esc: u8,
    said: &'static str,
}

/// The pairs in the text of the file.
fn pairs(t: &str) -> impl Iterator<Item = (&str, &str)> {
    t.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(a, b)| (a.trim(), b.trim()))
        .filter(|(a, b)| !a.is_empty() && !b.is_empty())
}

fn same(a: &str, b: &str) -> bool {
    a.chars().flat_map(char::to_lowercase).eq(b.chars().flat_map(char::to_lowercase))
}

/// What goes in, with its capital.
fn with(f: &Fix, was: &str) -> Txt {
    let mut t = Txt::new();
    let from = if f.with.is_empty() { was } else { f.with };
    let mut c = from.chars();
    if let (true, Some(first)) = (f.capital, c.next()) {
        t.push(quick::upper(first).encode_utf8(&mut [0; 4]));
        t.push(c.as_str());
    } else {
        t.push(from);
    }
    t
}

impl Fixer {
    pub fn new(shell: &Shell) -> Fixer {
        let mut f = Fixer {
            on: on(),
            rules: rules(),
            serbian: serbian(),
            own: [0; 3072],
            n: 0,
            window: None,
            line: Txt::new(),
            part: [0; 4],
            have: 0,
            esc: 0,
            said: "",
        };
        f.n = shell.read_all(FILE, &mut f.own).unwrap_or(0);
        if f.n == f.own.len() {
            // Only whole rows of a longer file.
            f.n = f.own.iter().rposition(|b| *b == b'\n').map_or(0, |p| p + 1);
        }
        f
    }

    fn list(&self) -> &str {
        core::str::from_utf8(&self.own[..self.n]).unwrap_or("")
    }

    fn find<'a>(&'a self, t: &str, c: char) -> Option<Fix<'a>> {
        if !self.on {
            return None;
        }
        // The person's own pair first; `a = a` leaves a known slip alone.
        let right = |w: &str| {
            let r = pairs(self.list()).find(|p| same(p.0, w)).map(|p| p.1).or_else(|| crate::spell::wrong(w));
            r.filter(|r| !same(r, w))
        };
        quick::fix(t, c, self.rules, self.serbian, &right)
    }

    /// After the letter `c` (before Enter, `\n`): corrects what it ended
    /// and says what. `undo` is the key that takes it back.
    pub fn typed(&self, doc: &mut Doc, page: &Page, c: char, undo: Txt) -> Option<Txt> {
        let b = page.block(doc);
        if matches!(b.what, What::Code | What::Box | What::Rule | What::Picture) {
            return None;
        }
        let from = b.inner.0.min(doc.at);
        let t = &doc.text()[from..doc.at];
        let f = self.find(t, c)?;
        let (was, new) = (&t[f.from..f.to], with(&f, &t[f.from..f.to]));
        let mut note = Txt::new();
        let _ = write!(note, "{} → {}   ({} {})", was, new, undo, say("vraća", "takes it back"));
        let (a, z, at) = (from + f.from, from + f.to, doc.at);
        doc.step();
        if !doc.splice(a, z, new.as_str().as_bytes()) {
            return None;
        }
        doc.at = at + new.as_str().len() - (z - a);
        doc.step();
        Some(note)
    }

    fn keep_rules(&self) {
        let mut t = Txt::new();
        for (k, r) in RULES.iter().enumerate().filter(|(k, _)| self.rules >> k & 1 != 0) {
            t.push(if k > 0 && !t.as_str().is_empty() { " " } else { "" });
            t.push(r.0);
        }
        keep("quillrules", if self.rules == 0 { "none" } else { t.as_str() });
    }

    fn switch(&mut self, on: bool) {
        self.on = on;
        keep("quillfix", if on { "on" } else { "off" });
    }

    fn quotes(&mut self, serbian: bool) {
        self.serbian = serbian;
        keep("quillquotes", if serbian { "sr" } else { "en" });
    }

    /// Takes the pair of `wrong` out of the rows kept.
    fn forget(&mut self, wrong: &str) -> bool {
        let t = core::str::from_utf8(&self.own[..self.n]).unwrap_or("");
        let Some(row) = t.split_inclusive('\n').find(|l| pairs(l).any(|p| same(p.0, wrong))) else { return false };
        let a = row.as_ptr() as usize - t.as_ptr() as usize;
        let e = a + row.len();
        self.own.copy_within(e..self.n, a);
        self.n -= e - a;
        true
    }

    /// Keeps `wrong = right`; false with nothing changed when it cannot.
    fn add(&mut self, shell: &Shell, wrong: &str, right: &str) -> bool {
        let word = !wrong.is_empty() && wrong.chars().all(char::is_alphabetic);
        let fits = self.n + wrong.len() + right.len() + HEAD.len() + 5 <= self.own.len();
        if !word || right.is_empty() || right.len() > 120 || right.contains(['=', '\n']) || !fits {
            return false;
        }
        self.forget(wrong);
        if self.n == 0 {
            self.put(HEAD);
        } else if self.own[self.n - 1] != b'\n' {
            self.put("\n");
        }
        for s in [wrong, " = ", right, "\n"] {
            self.put(s);
        }
        shell.put_quiet(FILE, &self.own[..self.n])
    }

    fn put(&mut self, s: &str) {
        self.own[self.n..self.n + s.len()].copy_from_slice(s.as_bytes());
        self.n += s.len();
    }

    fn toggle(&mut self, row: usize) {
        match row {
            0 => self.switch(!self.on),
            1..=6 => {
                self.rules ^= 1 << (row - 1);
                self.keep_rules();
            }
            _ => {}
        }
    }

    fn rows(&self) -> usize {
        RULE_ROWS + pairs(self.list()).count()
    }

    fn arrow(&mut self, b: u8) {
        let last = self.rows() - 1;
        if let Some(at) = &mut self.window {
            *at = if b == b'A' { at.saturating_sub(1) } else { (*at + 1).min(last) };
        }
    }

    fn drop_pair(&mut self, shell: &Shell, row: usize) {
        let mut wrong = Txt::new();
        if let Some(p) = row.checked_sub(RULE_ROWS).and_then(|k| pairs(self.list()).nth(k)) {
            wrong.push(p.0);
        }
        if self.forget(wrong.as_str()) {
            shell.put_quiet(FILE, &self.own[..self.n]);
            self.window = Some(row.min(self.rows() - 1));
        }
    }

    /// Enter in the line of a new pair: the first word, then the rest.
    fn enter(&mut self, shell: &Shell) {
        let line = core::mem::replace(&mut self.line, Txt::new());
        let t = line.as_str().trim();
        let (a, b) = t.split_once(['=', ' ']).unwrap_or((t, ""));
        if self.add(shell, a.trim(), b.trim_start_matches(['=', ' ']).trim()) {
            self.window = Some(self.rows() - 1);
        } else {
            self.line = line;
            self.said =
                say("Prvo pogrešna reč, razmak, pa ispravno.", "First the wrong word, a space, then the right one.");
        }
    }

    /// Esc by itself (nothing came after it).
    pub fn escape(&mut self) -> bool {
        if core::mem::take(&mut self.esc) != 1 {
            return false;
        }
        self.window = None;
        true
    }

    /// A key while the window is open.
    pub fn key(&mut self, shell: &Shell, b: u8) {
        let esc = core::mem::take(&mut self.esc);
        let Some(at) = self.window else { return };
        self.said = "";
        let empty = self.line.as_str().is_empty();
        match (esc, b) {
            (0, 0x1B) => self.esc = 1,
            (1, b'[') => self.esc = 2,
            (1, b'O') => self.esc = 3,
            (2, b'A' | b'B') => self.arrow(b),
            (2, b'3') => {
                self.drop_pair(shell, at);
                self.esc = 4;
            }
            (2, b'0'..=b'9') => self.esc = 4,
            (3, b'X') => self.window = None,
            (0, b'\r' | b'\n') if !empty => self.enter(shell),
            (0, b'\r' | b'\n' | b' ') if empty => self.toggle(at),
            (0, b'\t') => self.quotes(!self.serbian),
            (0, 0x08 | 0x7F) => {
                let mut t = Txt::new();
                let s = self.line.as_str();
                t.push(s.char_indices().next_back().map_or("", |(k, _)| &s[..k]));
                self.line = t;
            }
            (0, 0x20..) => {
                if b & 0xC0 != 0x80 {
                    self.have = 0;
                }
                if self.have < 4 {
                    self.part[self.have] = b;
                    self.have += 1;
                }
                if let Ok(s) = core::str::from_utf8(&self.part[..self.have]) {
                    self.line.push(s);
                    self.have = 0;
                }
            }
            _ => {}
        }
    }

    pub fn wheel(&mut self, rows: i32) {
        (0..rows.abs()).for_each(|_| self.arrow(if rows > 0 { b'A' } else { b'B' }));
    }

    pub fn click(&mut self, shell: &Shell, x: i32, y: i32) {
        let Some(at) = self.window else { return };
        let (x0, y0) = corner();
        let (x, y) = (x - x0, y - y0);
        if !(0..WIDE).contains(&x) || !(0..HIGH).contains(&y) || (x > WIDE - 26 && y < 24) {
            self.window = None;
            return;
        }
        if (TOP..TOP + RULE_ROWS as i32 * ROW).contains(&y) {
            let r = ((y - TOP) / ROW) as usize;
            self.window = Some(r);
            if r == 1 && x >= EXAMPLE {
                self.quotes(!self.serbian);
            } else {
                self.toggle(r);
            }
        } else if let Some(r) = (y - PAIRS).checked_div(ROW).filter(|r| y >= PAIRS && *r < SEEN as i32) {
            let k = self.first(at) + r as usize + RULE_ROWS;
            if k < self.rows() {
                self.window = Some(k);
                if x > WIDE - 40 {
                    self.drop_pair(shell, k);
                }
            }
        } else if (NEW..NEW + 22).contains(&y) && x > WIDE - 100 && !self.line.as_str().is_empty() {
            self.enter(shell);
        }
    }

    /// The first pair seen.
    fn first(&self, at: usize) -> usize {
        (at.saturating_sub(RULE_ROWS) / SEEN) * SEEN
    }

    pub fn draw(&self, c: &Canvas) {
        let Some(at) = self.window else { return };
        let (x0, y0) = corner();
        c.rect(x0 + 4, y0 + 4, WIDE, HIGH, 0xC8C6C0);
        c.rect(x0, y0, WIDE, HIGH, 0xF4F2EC);
        c.frame(x0, y0, WIDE, HIGH, ACCENT);
        c.text(x0 + 12, y0 + 5, say("Brzi ispravljač", "Quick correct"), 1, ACCENT);
        c.text(x0 + WIDE - 18, y0 + 5, "×", 1, INK);
        for r in 0..RULE_ROWS {
            let y = y0 + TOP + r as i32 * ROW;
            if r == at {
                c.rect(x0 + 6, y - 1, WIDE - 12, ROW, SELECT);
            }
            let (ticked, name) = match r {
                0 => (self.on, say("Ispravljaj dok kucam", "Correct while I type")),
                _ => (self.rules >> (r - 1) & 1 != 0, say(RULES[r - 1].1, RULES[r - 1].2)),
            };
            // Off as a whole: the rules wait, grey.
            let ink = if r > 0 && !self.on { MUTED } else { INK };
            let x = x0 + if r == 0 { 12 } else { 28 };
            c.rect(x, y + 2, 12, 12, 0xFFFFFF);
            c.frame(x, y + 2, 12, 12, ink);
            if ticked {
                c.rect(x + 3, y + 5, 6, 6, if ink == INK { ACCENT } else { MUTED });
            }
            c.text(x + 20, y, name, 1, ink);
            let show = match r {
                0 => "",
                1 if self.serbian => "\"a\"  „a“   (Tab: “a”)",
                1 => "\"a\"  “a”   (Tab: „a“)",
                _ => RULES[r - 1].3,
            };
            c.text(x0 + EXAMPLE, y, show, 1, MUTED);
        }
        c.rect(x0 + 12, y0 + PAIRS - 5, WIDE - 24, 1, 0xB8B4AA);
        let from = self.first(at);
        let n = self.rows() - RULE_ROWS;
        for (r, p) in pairs(self.list()).enumerate().skip(from).take(SEEN) {
            let y = y0 + PAIRS + (r - from) as i32 * ROW;
            if r + RULE_ROWS == at {
                c.rect(x0 + 6, y - 1, WIDE - 12, ROW, SELECT);
            }
            let x = c.text(x0 + 28, y, cut(p.0, 20), 1, INK);
            let x = c.text(x + 8, y, "→", 1, MUTED);
            c.text(x + 8, y, cut(p.1, 34), 1, INK);
            c.text(x0 + WIDE - 28, y, "×", 1, INK);
        }
        if n == 0 {
            let t = say("Još nema tvojih parova.", "No pairs of your own yet.");
            c.text(x0 + 28, y0 + PAIRS, t, 1, MUTED);
        } else if n > SEEN {
            let all = SEEN as i32 * ROW;
            c.rect(x0 + WIDE - 6, y0 + PAIRS, 3, all, BAR);
            let (a, b) = (from as i32 * all / n as i32, SEEN as i32 * all / n as i32);
            c.rect(x0 + WIDE - 6, y0 + PAIRS + a, 3, b.min(all - a), MUTED);
        }
        // A new pair: what is typed goes here.
        let y = y0 + NEW;
        let t = self.line.as_str();
        let x = c.text(x0 + 12, y + 3, say("Nov par:", "New pair:"), 1, INK) + 8;
        let wide = x0 + WIDE - 108 - x;
        c.rect(x, y, wide, 22, 0xFFFFFF);
        c.frame(x, y, wide, 22, 0xB8B4AA);
        if t.is_empty() {
            c.text(x + 8, y + 3, say("nebi ne bi", "teh the"), 1, 0xB8B4AA);
        }
        let skip = t.chars().count().saturating_sub((wide / 8 - 3) as usize);
        let end = c.text(x + 6, y + 3, t.char_indices().nth(skip).map_or("", |(k, _)| &t[k..]), 1, INK);
        c.rect(end, y + 3, 2, 16, ACCENT);
        c.rect(x0 + WIDE - 100, y, 88, 22, if t.is_empty() { BAR } else { ACCENT });
        c.text(x0 + WIDE - 84, y + 3, say("Dodaj", "Add"), 1, if t.is_empty() { MUTED } else { 0xFFFFFF });
        let hint = if self.said.is_empty() {
            say(
                "razmak: uključi · Enter: dodaj · Del: briše par · Esc zatvara",
                "Space: switch · Enter: add · Del: removes a pair · Esc closes",
            )
        } else {
            self.said
        };
        c.text(x0 + 12, y0 + HIGH - 20, hint, 1, if self.said.is_empty() { MUTED } else { ACCENT });
    }

    /// `text` as if it were typed letter by letter.
    fn run(&self, text: &str) -> Txt {
        let mut t = Txt::new();
        for c in text.chars().chain(['\n']) {
            if c != '\n' {
                t.push(c.encode_utf8(&mut [0; 4]));
            }
            let Some(f) = self.find(t.as_str(), c) else { continue };
            let s = t.as_str();
            let mut o = Txt::new();
            o.push(&s[..f.from]);
            o.push(with(&f, &s[f.from..f.to]).as_str());
            o.push(&s[f.to..]);
            t = o;
        }
        t
    }
}

fn cut(s: &str, n: usize) -> &str {
    s.char_indices().nth(n).map_or(s, |(k, _)| &s[..k])
}

const RULE_ROWS: usize = 7;
const ROW: i32 = 18;
const WIDE: i32 = 560;
const TOP: i32 = 26;
const EXAMPLE: i32 = 300;
const PAIRS: i32 = TOP + RULE_ROWS as i32 * ROW + 9;
const SEEN: usize = 5;
const NEW: i32 = PAIRS + SEEN as i32 * ROW + 4;
const HIGH: i32 = NEW + 50;

fn corner() -> (i32, i32) {
    ((w() - WIDE) / 2, ((h() - HIGH) / 2 - 8).max(26))
}

/// `QUILL FIX [ON|OFF | LIST | ADD a b | REMOVE a | <rule> ON|OFF |
/// QUOTES SR|EN | TRY "text"]`.
pub fn dos(shell: &Shell, rest: &str) {
    let mut words = crate::quillcmd::Words(rest);
    let first = words.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    let mut f = Fixer::new(shell);
    let more = words.0.trim();
    let yes = |w: &str| match w {
        w if w.eq_ignore_ascii_case("on") || w == "1" => Some(true),
        w if w.eq_ignore_ascii_case("off") || w == "0" => Some(false),
        _ => None,
    };
    let rule = RULES.iter().position(|r| first.eq_ignore_ascii_case(r.0));
    let usage = || {
        println!("QUILL FIX ON|OFF | LIST | ADD nebi ne bi | REMOVE nebi | TRY \"a -- b\"");
        println!("QUILL FIX QUOTES|DASHES|DOTS|SIGNS|CAPITALS|WORDS ON|OFF | QUOTES SR|EN");
    };
    if let Some(on) = yes(first) {
        f.switch(on);
    } else if is("add", "dodaj") || is("remove", "izbaci") {
        let (a, b) = more.split_once(' ').unwrap_or((more, ""));
        let (a, b) = (a.trim_matches('"'), b.trim().trim_matches('"'));
        let good = if is("remove", "izbaci") {
            f.forget(a) && shell.put_quiet(FILE, &f.own[..f.n])
        } else {
            f.add(shell, a, b)
        };
        if !good {
            println!("{} {}", tr("QUILL FIX: ne može:", "QUILL FIX: cannot do that:"), more);
            return usage();
        }
    } else if is("try", "probaj") {
        println!("{}", f.run(more.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(more)));
        return;
    } else if let Some(r) = rule {
        if r == 0 && (more.eq_ignore_ascii_case("sr") || more.eq_ignore_ascii_case("en")) {
            f.quotes(more.eq_ignore_ascii_case("sr"));
        } else if let Some(on) = yes(more) {
            f.rules = f.rules & !(1 << r) | (on as u8) << r;
            f.keep_rules();
        } else {
            return usage();
        }
    } else if !first.is_empty() && !is("list", "spisak") {
        return usage();
    }
    let word = |on: bool| if on { tr("uključeno", "on") } else { tr("isključeno", "off") };
    println!("{} {}", tr("Pero, brzi ispravljač:", "Quill, quick correct:"), word(f.on));
    for (k, r) in RULES.iter().enumerate() {
        let quotes = if f.serbian { "„a“" } else { "“a”" };
        println!("  {:<9} {:<10} {}", r.0, word(f.rules >> k & 1 != 0).as_str(), if k == 0 { quotes } else { r.3 });
    }
    if is("list", "spisak") || is("add", "dodaj") || is("remove", "izbaci") {
        pairs(f.list()).for_each(|p| println!("  {} = {}", p.0, p.1));
    }
}
