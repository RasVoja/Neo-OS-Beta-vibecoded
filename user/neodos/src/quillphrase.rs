//! Phrases and synonyms (step 1664). A phrase is text kept under a short
//! name: picked from a list, or written as `;;name`. Synonyms are English,
//! from `BOOT:tools/thesaurus/en.z` (Princeton WordNet); the list stands
//! beside the word and puts the one picked in its place.
//!
//! End user: F9 and *Phrases*; a right click on a word and *Synonyms…*.
//! Power user: `QUILL PHRASE LIST|ADD|SHOW|DELETE`, files of `DH0:Phrases/`
//! (Markdown, `[DATE]` for today), `SYNONYM <word>`, `SYNONYM$("word")` in
//! Neo BASIC.
//!
//! Inspired by: Wordworth's Librarian and its Collins thesaurus (Amiga,
//! 1990s), WordPerfect's thesaurus (1986), AutoText in Word (1993).

use crate::quillpics::Moment;
use crate::quillwin::{h, tr_static as say, w, ACCENT, INK, LH, MUTED, SELECT};
use crate::{tr, Shell, Txt};
use core::fmt::Write;
use neo_gfx::Canvas;
use neo_page::synonym::{Found, Word};
use neo_rt::println;
use neo_zip::lzma;

const FOLDER: &str = "DH0:Phrases/";
const WORDS: &str = "BOOT:tools/thesaurus/en.z";
/// The longest phrase.
pub const MAX: usize = 4096;

/// What is there from the start: the name, and the text. A file of the
/// same name comes before it.
const READY: [(&str, &str); 6] = [
    ("postovani", "Poštovani,"),
    ("pozdrav", "S poštovanjem,"),
    ("danas", "[DATUM]"),
    ("dear", "Dear Sir or Madam,"),
    ("regards", "Kind regards,"),
    ("today", "[DATE]"),
];

/// A phrase's name: letters, digits, - and _.
fn good(name: &str) -> bool {
    !name.is_empty() && name.len() <= 24 && name.chars().all(part_of_name)
}

fn part_of_name(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

fn same(a: &str, b: &str) -> bool {
    a.chars().flat_map(char::to_lowercase).eq(b.chars().flat_map(char::to_lowercase))
}

fn names(shell: &Shell, found: &mut Found) {
    found.n = 0;
    let mut add = |name: &str, kind: u8| {
        let there = found.words[..found.n].iter().any(|x| same(x.0.as_str(), name));
        if let (Some(w), false, true) = (Word::of(name), there, found.n < found.words.len()) {
            found.words[found.n] = (w, kind);
            found.n += 1;
        }
    };
    crate::bridges::each_file(shell, FOLDER, &mut |f| {
        if let Some(n) = f.strip_suffix(".md").filter(|n| good(n)) {
            add(n, b'o');
        }
    });
    READY.iter().for_each(|r| add(r.0, b'r'));
}

fn file(name: &str) -> Txt {
    let mut t = Txt::new();
    [FOLDER, name, ".md"].iter().for_each(|s| t.push(s));
    t
}

/// The text of a phrase, the date filled in; None when there is none.
pub fn text<'a>(shell: &Shell, name: &str, out: &'a mut [u8]) -> Option<&'a str> {
    let mut found = Found::new();
    names(shell, &mut found);
    let (name, kind) = found.words[..found.n].iter().find(|x| same(x.0.as_str(), name))?;
    let mut b = [0u8; MAX];
    let t = if *kind == b'r' {
        READY.iter().find(|r| r.0 == name.as_str())?.1
    } else {
        let n = shell.read_all(file(name.as_str()).as_str(), &mut b)?;
        core::str::from_utf8(&b[..n]).ok()?.trim_end_matches('\n')
    };
    let n = crate::quilltemplates::fill(t, out);
    core::str::from_utf8(&out[..n]).ok()
}

/// Keeps `text` under `name`.
fn keep(shell: &Shell, name: &str, text: &str) -> bool {
    good(name) && !text.trim().is_empty() && text.len() <= MAX && shell.put_quiet(file(name).as_str(), text.as_bytes())
}

/// `;;name` at the end of `t`, which what is typed next ends: where it
/// begins, and the name.
pub fn called(t: &str) -> Option<(usize, &str)> {
    let n: usize = t.chars().rev().take_while(|c| part_of_name(*c)).map(char::len_utf8).sum();
    let (before, name) = t.split_at(t.len() - n);
    before.strip_suffix(";;").filter(|_| n > 0).map(|b| (b.len(), name))
}

/// The synonyms of an English word.
pub fn synonyms(shell: &Shell, word: &str) -> Found {
    let none = Found::new();
    if !word.is_ascii() || word.len() < 2 {
        return none;
    }
    let (Some(mut from), Some(mut room)) = (Moment::new(160 << 10), Moment::new(lzma::ROOM * 2)) else { return none };
    let Some(n) = shell.read_all(WORDS, &mut from).filter(|n| *n > 4) else { return none };
    let long = u32::from_le_bytes([from[0], from[1], from[2], from[3]]) as usize;
    let Some(mut to) = Moment::new(long.min(1 << 20)) else { return none };
    // Safe: page aligned, ROOM * 2 bytes long, any bits will do.
    let room = unsafe { &mut *room.as_mut_ptr().cast::<[u16; lzma::ROOM]>() };
    let long = long.min(to.len());
    if lzma::unlzma(&from[4..n], &mut to[..long], lzma::Model::within(room)).is_err() {
        return none;
    }
    neo_page::synonym::find(core::str::from_utf8(&to[..long]).unwrap_or(""), word)
}

fn kind(k: u8) -> &'static str {
    match k {
        b'n' => say("imenica", "noun"),
        b'v' => say("glagol", "verb"),
        b'a' => say("pridev", "adjective"),
        b'd' => say("prilog", "adverb"),
        b'o' => say("tvoja", "yours"),
        _ => say("gotova", "ready"),
    }
}

/// The open list.
pub struct Picker {
    found: Found,
    at: usize,
    /// The synonyms' word, in the text; None for the phrases.
    word: Option<(usize, usize)>,
    title: Word,
    /// Marked words wait for a name: this much of it is typed.
    name: Option<Txt>,
    x: i32,
    y: i32,
    esc: u8,
    part: [u8; 4],
    have: usize,
    shown: Txt,
    said: &'static str,
}

/// What the list gives back.
pub enum Got {
    Stay,
    Close,
    /// This goes in, in the place of the marked words.
    Phrase(Word),
    /// This goes in the place of these bytes.
    Word((usize, usize), Word),
}

impl Picker {
    fn new(found: Found) -> Picker {
        Picker {
            found,
            at: 0,
            word: None,
            title: Word::NONE,
            name: None,
            x: 0,
            y: 0,
            esc: 0,
            part: [0; 4],
            have: 0,
            shown: Txt::new(),
            said: "",
        }
    }

    /// The phrases; with words marked, a name can be typed for them.
    pub fn phrases(shell: &Shell, marked: bool) -> Picker {
        let mut found = Found::new();
        names(shell, &mut found);
        let mut p = Picker::new(found);
        p.name = marked.then(Txt::new);
        p.x = (w() - p.wide()) / 2;
        p.y = ((h() - p.high()) / 2 - 8).max(26);
        p.look(shell);
        p
    }

    /// The phrases with `name` under the cursor (a macro's).
    pub fn on(shell: &Shell, name: &str) -> Option<Picker> {
        let mut p = Picker::phrases(shell, false);
        p.at = p.found.words[..p.found.n].iter().position(|x| same(x.0.as_str(), name))?;
        Some(p)
    }

    /// The synonyms of the word at `part` in the text, beside `near`.
    pub fn words(shell: &Shell, word: &str, part: (usize, usize), near: (i32, i32)) -> Option<Picker> {
        let found = synonyms(shell, word);
        if found.n == 0 {
            return None;
        }
        let mut p = Picker::new(found);
        (p.word, p.title) = (Some(part), Word::of(word)?);
        p.x = near.0.min(w() - p.wide() - 8).max(8);
        p.y = if near.1 + 24 + p.high() < h() - LH - 6 { near.1 + 24 } else { (near.1 - p.high() - 4).max(26) };
        Some(p)
    }

    /// The first of a phrase's text, for the row under the list.
    fn look(&mut self, shell: &Shell) {
        self.shown = Txt::new();
        if let (None, Some((n, _))) = (self.word, self.found.words[..self.found.n].get(self.at)) {
            let mut b = [0u8; MAX];
            if let Some(t) = text(shell, n.as_str(), &mut b) {
                let line = t.lines().next().unwrap_or("");
                self.shown.push(line.char_indices().nth(44).map_or(line, |(k, _)| &line[..k]));
                self.shown.push(if self.shown.as_str().len() < t.len() { "…" } else { "" });
            }
        }
    }

    fn pick(&self) -> Got {
        match (self.found.words[..self.found.n].get(self.at), self.word) {
            (Some(x), Some(part)) => Got::Word(part, x.0),
            (Some(x), None) => Got::Phrase(x.0),
            _ => Got::Close,
        }
    }

    fn go(&mut self, shell: &Shell, down: bool) {
        let last = self.found.n.saturating_sub(1);
        self.at = if down { (self.at + 1).min(last) } else { self.at.saturating_sub(1) };
        self.look(shell);
    }

    pub fn wheel(&mut self, shell: &Shell, rows: i32) {
        (0..rows.abs()).for_each(|_| self.go(shell, rows < 0));
    }

    /// Esc by itself (nothing came after it).
    pub fn escape(&mut self) -> bool {
        core::mem::take(&mut self.esc) == 1
    }

    /// A key; `marked` are the words marked in the text.
    pub fn key(&mut self, shell: &Shell, b: u8, marked: &str) -> Got {
        let esc = core::mem::take(&mut self.esc);
        self.said = "";
        match (esc, b) {
            (0, 0x1B) => self.esc = 1,
            (1, b'[') => self.esc = 2,
            (1, b'O') => self.esc = 3,
            (2, b'A' | b'B') => self.go(shell, b == b'B'),
            (2, b'3') => {
                self.esc = 4;
                self.drop_own(shell);
            }
            (2, b'0'..=b'9') => self.esc = 4,
            (3, _) => return Got::Close,
            (0, b'\r' | b'\n') => {
                let Some(name) = self.name.as_ref().filter(|n| !n.as_str().is_empty()) else { return self.pick() };
                if !keep(shell, name.as_str(), marked) {
                    self.said =
                        say("Ime: slova i cifre; najviše 4 KB teksta.", "A name: letters, digits; 4 KB at most.");
                    return Got::Stay;
                }
                let name = *name;
                names(shell, &mut self.found);
                self.at = self.found.words[..self.found.n]
                    .iter()
                    .position(|x| same(x.0.as_str(), name.as_str()))
                    .unwrap_or(0);
                self.name = None;
                self.look(shell);
                self.said = say("Sačuvano.", "Kept.");
            }
            (0, 0x08 | 0x7F) => {
                if let Some(t) = &mut self.name {
                    let mut s = Txt::new();
                    s.push(t.as_str().char_indices().next_back().map_or("", |(k, _)| &t.as_str()[..k]));
                    *t = s;
                }
            }
            (0, 0x21..) => {
                if b & 0xC0 != 0x80 {
                    self.have = 0;
                }
                if self.have < 4 {
                    self.part[self.have] = b;
                    self.have += 1;
                }
                let Ok(s) = core::str::from_utf8(&self.part[..self.have]) else { return Got::Stay };
                self.have = 0;
                let Some(c) = s.chars().next() else { return Got::Stay };
                if let Some(t) = &mut self.name {
                    t.push(s);
                } else {
                    // The next one that begins with the letter.
                    let n = self.found.n.max(1);
                    let begins = |k: &usize| {
                        let word = self.found.words[*k].0;
                        word.as_str().chars().next().is_some_and(|x| x.to_lowercase().eq(c.to_lowercase()))
                    };
                    if let Some(k) = (1..=n).map(|k| (self.at + k) % n).find(begins) {
                        self.at = k;
                        self.look(shell);
                    }
                }
            }
            _ => {}
        }
        Got::Stay
    }

    /// Delete: a phrase of the person's own goes to the Bin.
    fn drop_own(&mut self, shell: &Shell) {
        if let (None, Some((n, b'o'))) = (self.word, self.found.words[..self.found.n].get(self.at)) {
            shell.delete(file(n.as_str()).as_str());
            names(shell, &mut self.found);
            self.at = self.at.min(self.found.n.saturating_sub(1));
            self.look(shell);
        }
    }

    pub fn click(&mut self, shell: &Shell, x: i32, y: i32) -> Got {
        let (x, y) = (x - self.x, y - self.y);
        if !(0..self.wide()).contains(&x) || !(0..self.high()).contains(&y) || (x > self.wide() - 24 && y < 24) {
            return Got::Close;
        }
        let r = (y - LIST).div_euclid(ROW);
        if (0..self.seen() as i32).contains(&r) {
            self.at = (self.first() + r as usize).min(self.found.n.saturating_sub(1));
            self.look(shell);
            return self.pick();
        }
        Got::Stay
    }

    fn seen(&self) -> usize {
        self.found.n.clamp(1, 12)
    }
    fn first(&self) -> usize {
        self.at.saturating_sub(self.seen() - 1)
    }
    fn wide(&self) -> i32 {
        if self.word.is_some() {
            260
        } else {
            400
        }
    }
    fn high(&self) -> i32 {
        LIST + self.seen() as i32 * ROW + if self.word.is_some() { 6 } else { 48 }
    }

    pub fn draw(&self, c: &Canvas) {
        let (x0, y0, wide, high) = (self.x, self.y, self.wide(), self.high());
        c.rect(x0 + 4, y0 + 4, wide, high, 0xC8C6C0);
        c.rect(x0, y0, wide, high, 0xF4F2EC);
        c.frame(x0, y0, wide, high, ACCENT);
        let title = if self.word.is_some() { say("Sinonimi:", "Synonyms:") } else { say("Fraze", "Phrases") };
        let x = c.text(x0 + 12, y0 + 5, title, 1, ACCENT);
        c.text(x + 8, y0 + 5, self.title.as_str(), 1, INK);
        c.text(x0 + wide - 18, y0 + 5, "×", 1, INK);
        let from = self.first();
        let mut above = 0;
        for (r, (word, k)) in self.found.words[..self.found.n].iter().enumerate().skip(from).take(self.seen()) {
            let y = y0 + LIST + (r - from) as i32 * ROW;
            if r == self.at {
                c.rect(x0 + 6, y - 1, wide - 12, ROW, SELECT);
            }
            c.text(x0 + 16, y, word.as_str(), 1, INK);
            // The kind once, where it changes.
            if *k != above {
                let t = kind(*k);
                c.text(x0 + wide - 24 - t.chars().count() as i32 * 8, y, t, 1, MUTED);
            }
            above = *k;
        }
        if self.found.n > self.seen() {
            let (all, n) = (self.seen() as i32 * ROW, self.found.n as i32);
            c.rect(x0 + wide - 8, y0 + LIST + from as i32 * all / n, 3, self.seen() as i32 * all / n, MUTED);
        }
        if self.word.is_some() {
            return;
        }
        let y = y0 + high - 42;
        c.rect(x0 + 12, y - 4, wide - 24, 1, 0xB8B4AA);
        if let Some(name) = &self.name {
            let x = c.text(x0 + 12, y, say("Obeleženo sačuvaj kao:", "Keep what is marked as:"), 1, INK);
            let x = c.text(x + 8, y, name.as_str(), 1, ACCENT);
            c.rect(x, y, 2, 16, ACCENT);
        } else {
            c.text(x0 + 12, y, self.shown.as_str(), 1, INK);
        }
        let hint = match self.said {
            "" if self.name.is_some() => {
                say("ime pa Enter · strelice: ubaci gotovu", "a name, Enter · arrows: put one in")
            }
            "" => say("Enter ubacuje · ili piši ;;ime · Del briše", "Enter puts it in · or write ;;name · Del"),
            t => t,
        };
        c.text(x0 + 12, y + 20, hint, 1, if self.said.is_empty() { MUTED } else { ACCENT });
    }
}

const LIST: i32 = 28;
const ROW: i32 = 18;

/// `word` as `was` was written: a capital stays one.
pub fn dressed(was: &str, word: &str) -> Txt {
    let mut t = Txt::new();
    let mut c = word.chars();
    if let (true, Some(f)) = (was.starts_with(char::is_uppercase), c.next()) {
        t.push(neo_page::quick::upper(f).encode_utf8(&mut [0; 4]));
        t.push(c.as_str());
    } else {
        t.push(word);
    }
    t
}

/// `QUILL PHRASE [LIST | ADD <name> "<text>" | ADD <name> FROM <file> |
/// SHOW <name> | DELETE <name>]`.
pub fn dos(shell: &Shell, rest: &str) {
    let mut words = crate::quillcmd::Words(rest);
    let first = words.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    let mut b = [0u8; MAX];
    if first.is_empty() || is("list", "spisak") {
        let mut found = Found::new();
        names(shell, &mut found);
        println!("{}", tr("Fraze (u Peru: ;;ime, pa razmak):", "Phrases (in Quill: ;;name, then a space):"));
        for (name, k) in &found.words[..found.n] {
            let t = text(shell, name.as_str(), &mut b).unwrap_or("");
            let line = t.lines().next().unwrap_or("");
            let line = line.char_indices().nth(40).map_or(line, |(k, _)| &line[..k]);
            println!("  {:<16} {:<8} {}", name.as_str(), kind(*k), line);
        }
        return;
    }
    let name = words.next().unwrap_or("");
    let done = if is("add", "dodaj") {
        let t = words.0.trim();
        let from = t.split_once(' ').filter(|x| x.0.eq_ignore_ascii_case("from") || x.0.eq_ignore_ascii_case("iz"));
        let t = match from {
            Some((_, f)) => {
                let n = shell.read_all(f.trim().trim_matches('"'), &mut b).unwrap_or(0);
                core::str::from_utf8(&b[..n]).unwrap_or("")
            }
            None => t.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(t),
        };
        let ok = keep(shell, name, t);
        if ok {
            println!("{} ;;{}", tr("Fraza sačuvana:", "Phrase kept:"), name);
        }
        ok
    } else if is("show", "pokazi") || is("use", "prikazi") {
        text(shell, name, &mut b).map(|t| println!("{}", t)).is_some()
    } else if is("delete", "obrisi") && good(name) {
        shell.delete(file(name).as_str());
        true
    } else {
        false
    };
    if !done {
        println!(
            "QUILL PHRASE LIST | ADD potpis \"Ana Anić, tel. 123\" | ADD potpis FROM ram:p.md | SHOW | DELETE potpis"
        );
    }
}

/// `SYNONYM <word>` (SR `SINONIM`).
pub fn command(shell: &Shell, arg: &str) {
    let word = arg.trim().trim_matches('"');
    if word.is_empty() {
        println!("SYNONYM <{}>   (SINONIM)", tr("engleska reč", "English word"));
        return;
    }
    let f = synonyms(shell, word);
    if f.n == 0 {
        println!("{}: {}", word, tr("nema sinonima (rečnik je engleski).", "no synonyms (the thesaurus is English)."));
        return;
    }
    let mut above = 0;
    let mut line = Txt::new();
    for (x, k) in &f.words[..f.n] {
        if *k != above {
            if above != 0 {
                println!("{}", line);
            }
            line = Txt::new();
            let _ = write!(line, "  {}: {}", kind(*k), x.as_str());
        } else {
            let _ = write!(line, ", {}", x.as_str());
        }
        above = *k;
    }
    println!("{}", line);
}

/// `SYNONYM$("word")`: what was found, commas between; how long it is.
pub fn basic(shell: &Shell, word: &str, out: &mut [u8]) -> usize {
    let f = synonyms(shell, word);
    let mut n = 0;
    for (x, _) in &f.words[..f.n] {
        let (s, comma) = (x.as_str().as_bytes(), (n > 0) as usize);
        if n + comma + s.len() > out.len() {
            break;
        }
        if comma > 0 {
            out[n] = b',';
        }
        n += comma;
        out[n..n + s.len()].copy_from_slice(s);
        n += s.len();
    }
    n
}
