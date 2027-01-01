//! Macros in Quill (step 1666): what you type and pick is kept as a Neo
//! BASIC program, `DH0:Macros/<name>.bas`, one `ADDRESS QUILL "…"` a step,
//! so that a macro can be read, changed and given a loop. Playing it runs
//! the program; its commands wait in line and the window does them one by
//! one, through the same keys and lists a person uses.
//!
//! End user: F9 and 8 (or the red sign while it records), a name, and a
//! key if wanted. Power user: `QUILL MACRO LIST|SHOW|PLAY|RECORD|KEY|
//! DELETE|DO`, `ADDRESS QUILL "bold"` in Neo BASIC.
//!
//! Inspired by: WordPerfect's macros (DOS, 1986), the ARexx ports of Amiga
//! programs (1987) and of Wordworth (1991).

use crate::quilldress::{Panel, What, PICTURE, SIZES, TABLE};
use crate::quillkeys::{self as keys, Stroke};
use crate::quillwin::{h, tr_static as say, w, ACCENT, INK, LH, MUTED, SELECT};
use crate::{quillstyle, tr, Shell, Txt};
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use neo_gfx::Canvas;
use neo_page::synonym::Word;
use neo_rt::println;

const FOLDER: &str = "DH0:Macros/";
const KEYS: &str = "DH0:Macros/keys.txt";
/// Recorded steps, one a line.
const ROOM: usize = 4000;
/// A program file: what Neo BASIC loads.
const FILE: usize = 8000;
/// The most macros listed, and keys given.
const MOST: usize = 40;
const KEYED: usize = 16;

/// The cursor's moves: the word, the keys without the held ones, held.
const MOVES: [(&str, &[u8], u8); 12] = [
    ("up", b"\x1b[A", 0),
    ("down", b"\x1b[B", 0),
    ("right", b"\x1b[C", 0),
    ("left", b"\x1b[D", 0),
    ("start", b"\x1b[H", 0),
    ("end", b"\x1b[F", 0),
    ("pageup", b"\x1b[5~", 0),
    ("pagedown", b"\x1b[6~", 0),
    ("wordright", b"\x1b[C", CTRL),
    ("wordleft", b"\x1b[D", CTRL),
    ("top", b"\x1b[H", CTRL),
    ("bottom", b"\x1b[F", CTRL),
];
const SHIFT: u8 = neo_keys::SHIFT as u8;
const CTRL: u8 = neo_keys::CTRL as u8;
/// Keys that are not actions.
const PLAIN: [(&str, &[u8]); 4] = [("enter", b"\r"), ("tab", b"\t"), ("esc", b"\x1b"), ("quote", b"\"")];
/// They open a list of their own; what is picked there is what counts.
const OPENERS: [&str; 6] = ["commands", "macro", "phrase", "synonyms", "quickfix", "open"];

/// A line of text in a buffer of its own. Neo DOS runs one command at a
/// time, so nobody else holds these.
struct Lines<const N: usize> {
    b: [u8; N],
    n: usize,
}

impl<const N: usize> Lines<N> {
    fn text(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    fn push(&mut self, s: &str) -> bool {
        let to = self.n + s.len();
        let fits = to <= N;
        if fits {
            self.b[self.n..to].copy_from_slice(s.as_bytes());
            self.n = to;
        }
        fits
    }
    /// Where the last line begins.
    fn last(&self) -> usize {
        self.b[..self.n.saturating_sub(1)].iter().rposition(|b| *b == b'\n').map_or(0, |k| k + 1)
    }
}

static mut RECORDED: Lines<ROOM> = Lines { b: [0; ROOM], n: 0 };
static mut QUEUE: Lines<ROOM> = Lines { b: [0; ROOM], n: 0 };
/// Recording; the name it was begun with (`QUILL MACRO RECORD <name>`).
static RECORDS: AtomicBool = AtomicBool::new(false);
static mut NAME: Word = Word::NONE;
/// A macro's program runs in the window.
static RUNS: AtomicBool = AtomicBool::new(false);

fn recorded() -> &'static mut Lines<ROOM> {
    unsafe { &mut *core::ptr::addr_of_mut!(RECORDED) }
}
fn queue() -> &'static mut Lines<ROOM> {
    unsafe { &mut *core::ptr::addr_of_mut!(QUEUE) }
}

pub fn records() -> bool {
    RECORDS.load(Relaxed)
}

/// A macro's program must not open a second Quill inside the first.
pub fn runs() -> bool {
    RUNS.load(Relaxed)
}

fn good(name: &str) -> bool {
    !name.is_empty() && name.len() <= 24 && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

fn file(name: &str) -> Txt {
    let mut t = Txt::new();
    [FOLDER, name, ".bas"].iter().for_each(|s| t.push(s));
    t
}

/// What a command is, for the window.
pub enum Step {
    /// These keys, with these held.
    Keys([u8; 8], usize, u8),
    /// The list of this key with this in it, then Enter.
    List(u8, Word, Say),
    Phrase(Word),
    Open(Txt),
}

/// The words of a list's command.
#[derive(Clone, Copy)]
pub struct Say(Txt);

/// The lists: the word of the command, the key that opens it.
const LISTS: [(&str, u8); 11] = [
    ("font", b'b'),
    ("size", b'c'),
    ("colour", b'd'),
    ("marker", b'e'),
    ("style", b'a'),
    ("table", b'm'),
    ("cells", b'm'),
    ("image", b'p'),
    ("paragraph", b'k'),
    ("page", b'l'),
    ("print", b'q'),
];

fn list_key(word: &str) -> Option<u8> {
    LISTS.iter().find(|l| word.eq_ignore_ascii_case(l.0)).map(|l| l.1)
}

fn split(c: &str) -> (&str, &str) {
    c.split_once(' ').unwrap_or((c, ""))
}

/// Whether Quill knows this command.
fn known(c: &str) -> bool {
    let (word, more) = split(c);
    let is = |x: &str| word.eq_ignore_ascii_case(x);
    if is("type") || is("phrase") || is("open") {
        return !more.is_empty();
    }
    if is("go") || is("mark") {
        return MOVES.iter().any(|m| split(more).0.eq_ignore_ascii_case(m.0));
    }
    if !more.is_empty() {
        return list_key(word).is_some();
    }
    PLAIN.iter().any(|p| is(p.0)) || !keys::action(word).is_empty()
}

/// `ADDRESS QUILL "…"`: the command waits for the window. 0, or 5 for one
/// Quill does not know, 10 when too many wait.
pub fn address(words: &str) -> i64 {
    let c = words.trim_start();
    if c.contains('\n') || !known(c) {
        println!("ADDRESS QUILL: {} \"{}\"", tr("nepoznata naredba", "unknown command"), c);
        return 5;
    }
    let q = queue();
    if q.n + c.len() + 1 > ROOM {
        q.n = 0;
        return 10;
    }
    q.push(c);
    q.push("\n");
    0
}

/// The next step for the window, taken out of the line.
pub fn next() -> Option<Step> {
    let q = queue();
    loop {
        let t = q.text();
        let line = t.lines().next()?;
        let all = line.len() + 1;
        let (word, more) = split(line);
        let is = |x: &str| word.eq_ignore_ascii_case(x);
        // `left` bytes of the line go; the rest waits (typing, moves).
        let mut gone = all;
        let mut step = None;
        if is("type") {
            let mut n = 0;
            for c in more.chars().take_while(|c| !c.is_control()) {
                if n + c.len_utf8() > 8 {
                    break;
                }
                n += c.len_utf8();
            }
            let mut b = [0u8; 8];
            b[..n].copy_from_slice(&more.as_bytes()[..n]);
            if n > 0 && n < more.len() {
                // "type " stays before what is left.
                let at = word.len() + 1;
                q.b.copy_within(at + n..q.n, at);
                q.n -= n;
                gone = 0;
            }
            step = Some(Step::Keys(b, n, 0));
        } else if is("go") || is("mark") {
            let (to, times) = split(more);
            let times: u32 = times.trim().parse().unwrap_or(1);
            if let Some(m) = MOVES.iter().find(|m| to.eq_ignore_ascii_case(m.0)) {
                let held = m.2 | if is("mark") { SHIFT } else { 0 };
                let mut b = [0u8; 8];
                b[..m.1.len()].copy_from_slice(m.1);
                step = Some(Step::Keys(b, m.1.len(), held));
                if times > 1 {
                    let mut again = Txt::new();
                    let _ = write!(again, "{} {} {}", word, m.0, times - 1);
                    let s = again.as_str();
                    // The line again, one fewer: never longer than it was.
                    if s.len() < all {
                        let pad = all - 1 - s.len();
                        q.b[..pad].fill(b' ');
                        q.b[pad..all - 1].copy_from_slice(s.as_bytes());
                        gone = pad;
                    }
                }
            }
        } else if let Some(k) = list_key(word).filter(|_| !more.is_empty()) {
            let mut t = Txt::new();
            t.push(more.trim());
            step = Some(Step::List(k, Word::of(word).unwrap_or(Word::NONE), Say(t)));
        } else if is("phrase") {
            step = Word::of(more.trim()).map(Step::Phrase);
        } else if is("open") && !more.is_empty() {
            let mut t = Txt::new();
            t.push(more.trim());
            step = Some(Step::Open(t));
        } else {
            let k = PLAIN.iter().find(|p| is(p.0)).map_or_else(|| keys::action(word), |p| p.1);
            let mut b = [0u8; 8];
            let n = k.len().min(8);
            b[..n].copy_from_slice(&k[..n]);
            step = (n > 0).then_some(Step::Keys(b, n, 0));
        }
        q.b.copy_within(gone..q.n, 0);
        q.n -= gone;
        if step.is_some() {
            return step;
        }
    }
}

/// Nothing more is done: a list did not open, or the person pressed Esc.
pub fn stop() {
    queue().n = 0;
}

pub fn plays() -> bool {
    queue().n > 0
}

/// Sets a list as the command says; Enter is pressed on it next. False
/// when it has no such row.
pub fn set(p: &mut Panel, word: &Word, s: &Say) -> bool {
    let t = s.0.as_str();
    let row =
        |names: &[(&str, &str)]| names.iter().position(|n| t.eq_ignore_ascii_case(n.0) || t.eq_ignore_ascii_case(n.1));
    let mut numbers = t.split(' ').filter_map(|x| x.parse::<i32>().ok());
    let at = match p.what {
        What::Fonts => crate::quillfont::names()
            .iter()
            .position(|n| n.as_str().eq_ignore_ascii_case(t))
            .map(crate::quillfont::row_of),
        What::Sizes => {
            p.write(t);
            return true;
        }
        What::Colour | What::Marker if t.eq_ignore_ascii_case("none") => Some(crate::quilldress::PALETTE.len()),
        What::Colour | What::Marker => {
            p.write(t);
            return true;
        }
        What::Styles => row(&quillstyle::NAMES).or_else(|| {
            let same = |d: &quillstyle::Dress| t.eq_ignore_ascii_case(d.0) || t.eq_ignore_ascii_case(d.1);
            quillstyle::SETS.iter().position(same).map(|k| k + quillstyle::NAMES.len())
        }),
        What::Grid if word.as_str().eq_ignore_ascii_case("table") => t.split_once(['x', 'X']).and_then(|(r, c)| {
            let (r, c): (usize, usize) = (r.trim().parse().ok()?, c.trim().parse().ok()?);
            ((1..=6).contains(&r) && (1..=8).contains(&c)).then(|| (r - 1) << 4 | (c - 1))
        }),
        What::Table if word.as_str().eq_ignore_ascii_case("cells") => row(&TABLE),
        What::Picture => row(&PICTURE),
        What::Para | What::Print => {
            (0..p.fields).for_each(|k| p.field[k].v = numbers.next().unwrap_or(p.field[k].v));
            return true;
        }
        What::Paper => {
            for k in [0, 1, 2, 3, 4, 5, 8] {
                p.field[k].v = numbers.next().unwrap_or(p.field[k].v);
            }
            for (k, x) in t.split('|').skip(1).take(2).enumerate() {
                p.words[k] = Txt::new();
                p.words[k].push(x);
            }
            return true;
        }
        _ => None,
    };
    at.map(|k| p.sel = k).is_some()
}

/// A line of the record; false when there is no more room, and then
/// recording has to end.
fn add(s: &str) {
    let r = recorded();
    if !r.push(s) || !r.push("\n") {
        r.n = r.b[..r.n].iter().rposition(|b| *b == b'\n').map_or(0, |k| k + 1);
    }
}

/// Listens to the keys that reach the text.
pub struct Ear {
    seq: [u8; 8],
    n: usize,
}

impl Ear {
    pub const fn new() -> Ear {
        Ear { seq: [0; 8], n: 0 }
    }

    /// The keys so far became something else (a key of the chosen set).
    pub fn forget(&mut self) {
        self.n = 0;
    }

    /// One byte of a key.
    pub fn hear(&mut self, b: u8, held: u64) {
        if !records() {
            return;
        }
        if self.n == self.seq.len() || b == 0x1B {
            self.n = 0;
        }
        self.seq[self.n] = b;
        self.n += 1;
        let s = &self.seq[..self.n];
        let more = match s {
            [0x1B] | [0x1B, b'[' | b'O' | b'{'] => true,
            [0x1B, b'[', .., l] => !l.is_ascii_alphabetic() && *l != b'~',
            [a, ..] if *a >= 0xC0 => core::str::from_utf8(s).is_err() && self.n < 4,
            _ => false,
        };
        if !more {
            let n = core::mem::take(&mut self.n);
            one(&self.seq[..n], held as u8);
        }
    }

    /// Esc by itself closed something in the window.
    pub fn alone(&mut self) {
        if records() && core::mem::take(&mut self.n) == 1 {
            add("esc");
        }
    }
}

/// Keeps one whole key.
fn one(key: &[u8], held: u8) {
    let key = if key == b"\n" { b"\r" } else { key };
    let r = recorded();
    if key == b"\t" && held & CTRL != 0 {
        return add("italics");
    }
    if let Some(p) = PLAIN.iter().find(|p| p.1 == key) {
        return add(p.0);
    }
    let move_ = MOVES.iter().find(|m| m.1 == key && m.2 == held & CTRL).or_else(|| MOVES.iter().find(|m| m.1 == key));
    if let Some(m) = move_ {
        let mut t = Txt::new();
        let _ = write!(t, "{} {}", if held & SHIFT != 0 { "mark" } else { "go" }, m.0);
        // The same move again counts up.
        let at = r.last();
        let last = r.text().get(at..).unwrap_or("").trim_end();
        let again = last.strip_prefix(t.as_str()).filter(|x| x.is_empty() || x.starts_with(' '));
        if let Some(n) = again.map(|x| x.trim().parse().unwrap_or(1u32)) {
            r.n = at;
            let _ = write!(t, " {}", n + 1);
        }
        return add(t.as_str());
    }
    let name = keys::action_of(key);
    if !name.is_empty() {
        if !OPENERS.contains(&name) {
            add(name);
        }
        return;
    }
    let Some(s) = core::str::from_utf8(key).ok().filter(|s| !s.starts_with(|c: char| c.is_control())) else { return };
    let at = r.last();
    let typing = r.b[at..r.n].starts_with(b"type ") && r.n - at < 60;
    if typing && r.n + s.len() < ROOM {
        // On the same line as the letters before it.
        r.n -= 1;
        r.push(s);
        r.push("\n");
    } else {
        add("type ");
        r.n -= r.b[..r.n].ends_with(b"type \n") as usize;
        r.push(s);
        r.push("\n");
    }
}

/// A list opened by the last key: the key goes, what is picked is kept.
pub fn opened(c: u8) {
    if records() {
        let r = recorded();
        // The print form comes by way of Export and its letter.
        (0..1 + (c == b'q') as usize).for_each(|_| r.n = r.last());
    }
}

/// What a list or a form was closed with.
pub fn picked(p: &Panel, pick: Option<u32>) {
    if !records() {
        return;
    }
    let k = pick.unwrap_or(0) as usize;
    let mut t = Txt::new();
    let numbers = |t: &mut Txt, which: &[usize]| {
        for k in which {
            let _ = write!(t, " {}", p.field[*k].v);
        }
    };
    match p.what {
        What::Fonts => {
            let _ = write!(t, "font {}", crate::quillfont::names().get(k).map_or("", |n| n.as_str()));
        }
        What::Sizes => {
            let half = if k >= 1000 { k - 1000 } else { SIZES[k] as usize * 2 };
            let _ = write!(t, "size {}{}", half / 2, if half % 2 == 1 { ".5" } else { "" });
        }
        What::Colour | What::Marker => {
            t.push(if p.what == What::Colour { "colour " } else { "marker " });
            let _ = match pick.filter(|v| *v != neo_page::NONE) {
                Some(v) => write!(t, "#{:06x}", v & 0xFFFFFF),
                None => write!(t, "none"),
            };
        }
        What::Styles => {
            let n = quillstyle::NAMES.len();
            let name = if k < n { quillstyle::NAMES[k].1 } else { quillstyle::SETS.get(k - n).map_or("", |s| s.1) };
            let _ = write!(t, "style {}", name);
        }
        What::Grid => {
            let _ = write!(t, "table {}x{}", k >> 4, k & 15);
        }
        What::Table => {
            let _ = write!(t, "cells {}", TABLE.get(k).map_or("", |x| x.1));
        }
        What::Picture => {
            let _ = write!(t, "image {}", PICTURE.get(k).map_or("", |x| x.1));
        }
        What::Para => {
            t.push("paragraph");
            numbers(&mut t, &[0, 1, 2, 3, 4, 5, 6, 7]);
        }
        What::Paper => {
            t.push("page");
            numbers(&mut t, &[0, 1, 2, 3, 4, 5, 8]);
            // Ends with a bar: nothing in it is taken for a space.
            for x in &p.words {
                t.push("|");
                t.push(x.as_str().trim());
            }
        }
        What::Print => {
            t.push("print");
            numbers(&mut t, &[0, 1, 2]);
        }
        What::Zoom | What::Templates | What::Count | What::Used => return,
    }
    add(t.as_str());
}

/// A phrase was put in.
pub fn phrase(name: &str) {
    if records() {
        let mut t = Txt::new();
        let _ = write!(t, "phrase {}", name);
        add(t.as_str());
    }
}

fn begin(name: &str) {
    recorded().n = 0;
    unsafe { NAME = Word::of(name).unwrap_or(Word::NONE) };
    RECORDS.store(true, Relaxed);
}

/// The record as a Neo BASIC program under `name`.
fn keep(shell: &Shell, name: &str) -> bool {
    static mut OUT: Lines<FILE> = Lines { b: [0; FILE], n: 0 };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    out.n = 0;
    let mut t = Txt::new();
    let _ = write!(t, "10 REM {} {}\n", say("Makro za Pero:", "A macro for Quill:"), name);
    let mut fits = good(name) && out.push(t.as_str());
    for (k, l) in recorded().text().lines().enumerate() {
        let mut t = Txt::new();
        let _ = write!(t, "{} ADDRESS QUILL \"", (k + 2) * 10);
        // A text ends at its first quote in BASIC.
        fits = fits && out.push(t.as_str());
        for (k, part) in l.split('"').enumerate() {
            fits = fits && (k == 0 || out.push("\"&CHR$(34)&\"")) && out.push(part);
        }
        fits = fits && out.push("\"\n");
    }
    fits && recorded().n > 0 && shell.put_quiet(file(name).as_str(), &out.b[..out.n])
}

/// Runs the macro's program: its commands wait for the window.
pub fn run(shell: &mut Shell, name: &str) -> bool {
    use crate::{History, HISTORY, LINE_MAX};
    static NONE: History =
        History { lines: [[0; LINE_MAX]; HISTORY], lens: [0; HISTORY], count: 0, next: 0, loaded: 0 };
    let f = file(name);
    if !good(name) || shell.read_all(f.as_str(), &mut [0u8; 16]).is_none() {
        return false;
    }
    stop();
    RUNS.store(true, Relaxed);
    crate::basic::basic(shell, &NONE, f.as_str(), 1);
    RUNS.store(false, Relaxed);
    true
}

struct Found {
    names: [Word; MOST],
    n: usize,
}

fn names(shell: &Shell) -> Found {
    let mut f = Found { names: [Word::NONE; MOST], n: 0 };
    crate::bridges::each_file(shell, FOLDER, &mut |x| {
        if let Some(name) = x.strip_suffix(".bas").filter(|n| good(n)).and_then(Word::of).filter(|_| f.n < MOST) {
            f.names[f.n] = name;
            f.n += 1;
        }
    });
    f
}

/// The macros of the window: their keys, the open list.
pub struct Macros {
    keyed: [(Stroke, Word); KEYED],
    n: usize,
    pub window: Option<List>,
}

/// The list, or the question for the record's name.
pub struct List {
    found: Found,
    /// Row 0 is *Record*.
    at: usize,
    /// The name being typed, when the record ends.
    name: Option<Txt>,
    /// The next key becomes the macro's.
    wait: bool,
    esc: u8,
    said: &'static str,
}

pub enum Did {
    Stay,
    Close,
    Play(Word),
}

impl Macros {
    pub fn new(shell: &Shell) -> Macros {
        let mut m = Macros { keyed: [(Stroke::NONE, Word::NONE); KEYED], n: 0, window: None };
        let mut b = [0u8; 1024];
        let n = shell.read_all(KEYS, &mut b).unwrap_or(0);
        for l in core::str::from_utf8(&b[..n]).unwrap_or("").lines() {
            if let Some((s, name)) = l.split_once('=') {
                if let (Some(s), Some(name)) = (keys::parse(s), Word::of(name.trim())) {
                    m.give(s, name);
                }
            }
        }
        m
    }

    fn give(&mut self, s: Stroke, name: Word) -> bool {
        // One key for a macro, one macro for a key.
        let mut n = 0;
        for k in 0..self.n {
            if self.keyed[k].0 != s && self.keyed[k].1.as_str() != name.as_str() {
                self.keyed[n] = self.keyed[k];
                n += 1;
            }
        }
        self.n = n;
        if n == KEYED {
            return false;
        }
        self.keyed[n] = (s, name);
        self.n += 1;
        true
    }

    fn save(&self, shell: &Shell) -> bool {
        let mut b = Lines::<1024> { b: [0; 1024], n: 0 };
        for (s, name) in &self.keyed[..self.n] {
            for x in [keys::file_name(*s).as_str(), " = ", name.as_str(), "\n"] {
                b.push(x);
            }
        }
        shell.put_quiet(KEYS, &b.b[..b.n])
    }

    /// The macro of a key, if it has one.
    pub fn of(&self, esc: u8, b: u8) -> Option<Word> {
        let s = keys::stroke(esc, b)?;
        self.keyed[..self.n].iter().find(|k| k.0 == s).map(|k| k.1)
    }

    fn key_of(&self, name: &str) -> Txt {
        self.keyed[..self.n].iter().find(|k| k.1.as_str() == name).map_or(Txt::new(), |k| keys::name(k.0))
    }

    /// Opens the list; while recording, ends it and asks for the name.
    pub fn open(&mut self, shell: &Shell) -> &'static str {
        if records() {
            let name = unsafe { NAME };
            if !name.as_str().is_empty() {
                RECORDS.store(false, Relaxed);
                return if keep(shell, name.as_str()) {
                    say("Makro je sačuvan.", "The macro is kept.")
                } else {
                    FAILED()
                };
            }
        }
        self.window =
            Some(List { found: names(shell), at: 0, name: records().then(Txt::new), wait: false, esc: 0, said: "" });
        ""
    }

    /// Esc by itself (nothing came after it): back, and recording goes on.
    pub fn escape(&mut self) -> bool {
        let Some(l) = self.window.as_mut().filter(|l| l.esc == 1) else { return false };
        l.esc = 0;
        if l.wait {
            l.wait = false;
        } else {
            self.window = None;
        }
        true
    }

    pub fn wheel(&mut self, rows: i32) {
        if let Some(l) = &mut self.window {
            let last = l.found.n as i32;
            l.at = (l.at as i32 - rows).clamp(0, last) as usize;
        }
    }

    pub fn key(&mut self, shell: &Shell, b: u8) -> Did {
        let Some(mut l) = self.window.take() else { return Did::Close };
        let did = self.key_in(shell, b, &mut l);
        if !matches!(did, Did::Close) {
            self.window = Some(l);
        }
        did
    }

    fn key_in(&mut self, shell: &Shell, b: u8, l: &mut List) -> Did {
        let esc = core::mem::take(&mut l.esc);
        l.said = "";
        if l.wait && !matches!((esc, b), (0, 0x1B) | (1, b'[' | b'O')) {
            if let Some(s) = keys::stroke(esc, b) {
                l.wait = false;
                let name = l.found.names[l.at - 1];
                self.give(s, name);
                l.said = if self.save(shell) { say("Taster je sačuvan.", "The key is kept.") } else { FAILED() };
            }
            return Did::Stay;
        }
        match (esc, b) {
            (0, 0x1B) => l.esc = 1,
            (1, b'[') => l.esc = 2,
            (1, b'O') => l.esc = 3,
            (2, b'A') => l.at = l.at.saturating_sub(1),
            (2, b'B') => l.at = (l.at + 1).min(l.found.n),
            (2, b'3') => {
                l.esc = 4;
                return self.delete(shell, l);
            }
            (2, b'0'..=b'9') => l.esc = 4,
            (3, _) => return Did::Close,
            (0, b'\r' | b'\n') => return self.enter(shell, l),
            (0, 0x08 | 0x7F) => {
                if let Some(t) = &mut l.name {
                    let mut s = Txt::new();
                    s.push(t.as_str().char_indices().next_back().map_or("", |(k, _)| &t.as_str()[..k]));
                    *t = s;
                } else {
                    return self.delete(shell, l);
                }
            }
            (0, c) if c.is_ascii_alphanumeric() || c == b'-' || c == b'_' => match &mut l.name {
                Some(t) if t.as_str().len() < 24 => t.push((c as char).encode_utf8(&mut [0; 4])),
                Some(_) => {}
                // The key for the macro.
                None if matches!(c, b't' | b'T' | b'k' | b'K') => l.wait = l.at > 0,
                None => {
                    let begins = |w: &Word| w.as_str().as_bytes().first().is_some_and(|x| x.eq_ignore_ascii_case(&c));
                    let n = l.found.n;
                    if let Some(k) = (0..n).map(|k| (l.at + k) % n).find(|k| begins(&l.found.names[*k])) {
                        l.at = k + 1;
                    }
                }
            },
            _ => {}
        }
        Did::Stay
    }

    fn enter(&mut self, shell: &Shell, l: &mut List) -> Did {
        if let Some(t) = &l.name {
            if keep(shell, t.as_str()) {
                RECORDS.store(false, Relaxed);
                l.found = names(shell);
                let name = *t;
                l.at = l.found.names[..l.found.n].iter().position(|x| x.as_str() == name.as_str()).map_or(0, |k| k + 1);
                l.name = None;
                l.said = say("Sačuvano. T daje taster.", "Kept. T gives it a key.");
            } else {
                l.said = FAILED();
            }
            return Did::Stay;
        }
        if l.at == 0 {
            begin("");
            return Did::Close;
        }
        Did::Play(l.found.names[l.at - 1])
    }

    /// Delete: the macro goes to the Bin; while recording, the record goes.
    fn delete(&mut self, shell: &Shell, l: &mut List) -> Did {
        if l.name.is_some() {
            RECORDS.store(false, Relaxed);
            return Did::Close;
        }
        if l.at > 0 {
            shell.delete(file(l.found.names[l.at - 1].as_str()).as_str());
            l.found = names(shell);
            l.at = l.at.min(l.found.n);
        }
        Did::Stay
    }

    pub fn click(&mut self, shell: &Shell, x: i32, y: i32) -> Did {
        let Some(mut l) = self.window.take() else { return Did::Close };
        let (x0, y0, high) = l.place();
        let (x, y) = (x - x0, y - y0);
        if !(0..WIDE).contains(&x) || !(0..high).contains(&y) || (x > WIDE - 24 && y < 24) {
            return Did::Close;
        }
        let r = (y - LIST).div_euclid(ROW);
        let mut did = Did::Stay;
        if l.name.is_some() {
            if y > high - 30 {
                // Keep, or throw away.
                did = if x < WIDE / 2 { self.enter(shell, &mut l) } else { self.delete(shell, &mut l) };
            }
        } else if (0..l.seen() as i32).contains(&r) {
            l.at = (l.first() + r as usize).min(l.found.n);
            // On the key's column: another key.
            if l.at > 0 && x > WIDE - 130 {
                l.wait = true;
            } else {
                did = self.enter(shell, &mut l);
            }
        }
        if !matches!(did, Did::Close) {
            self.window = Some(l);
        }
        did
    }

    pub fn draw(&self, c: &Canvas) {
        if records() {
            let (x, _) = sign();
            c.rect(x, 3, SIGN, 17, 0xC00020);
            c.rect(x + 8, 8, 8, 8, 0xFFFFFF);
            c.text(x + 24, 4, "REC", 1, 0xFFFFFF);
        }
        let Some(l) = &self.window else { return };
        let (x0, y0, high) = l.place();
        c.rect(x0 + 4, y0 + 4, WIDE, high, 0xC8C6C0);
        c.rect(x0, y0, WIDE, high, 0xF4F2EC);
        c.frame(x0, y0, WIDE, high, ACCENT);
        c.text(x0 + 12, y0 + 5, say("Makroi", "Macros"), 1, ACCENT);
        c.text(x0 + WIDE - 18, y0 + 5, "×", 1, INK);
        if let Some(t) = &l.name {
            let x = c.text(x0 + 12, y0 + LIST, say("Sačuvaj snimak kao:", "Keep the record as:"), 1, INK);
            let x = c.text(x + 8, y0 + LIST, t.as_str(), 1, ACCENT);
            c.rect(x, y0 + LIST, 2, 16, ACCENT);
            let hint =
                if l.said.is_empty() { say("Esc: snimanje ide dalje", "Esc: recording goes on") } else { l.said };
            c.text(x0 + 12, y0 + LIST + 22, hint, 1, if l.said.is_empty() { MUTED } else { ACCENT });
            for (k, t) in
                [say("Enter: sačuvaj", "Enter: keep"), say("Del: baci snimak", "Del: throw away")].iter().enumerate()
            {
                let x = x0 + 12 + k as i32 * (WIDE / 2 - 6);
                c.frame(x, y0 + high - 28, WIDE / 2 - 24, 20, 0xB8B4AA);
                c.text(x + 8, y0 + high - 26, t, 1, INK);
            }
            return;
        }
        for r in 0..l.seen() {
            let k = l.first() + r;
            let y = y0 + LIST + r as i32 * ROW;
            if k == l.at {
                c.rect(x0 + 6, y - 1, WIDE - 12, ROW, SELECT);
            }
            if k == 0 {
                c.rect(x0 + 16, y + 4, 8, 8, 0xC00020);
                c.text(x0 + 32, y, say("Snimi nov makro", "Record a new macro"), 1, INK);
                continue;
            }
            let name = l.found.names[k - 1];
            c.text(x0 + 16, y, name.as_str(), 1, INK);
            let key = self.key_of(name.as_str());
            let key = match key.as_str() {
                _ if l.wait && k == l.at => say("pritisni…", "press it…"),
                "" => say("taster…", "a key…"),
                t => t,
            };
            c.text(x0 + WIDE - 126, y, key, 1, if k == l.at { ACCENT } else { MUTED });
        }
        let hint = match l.said {
            "" if l.wait => say("Ctrl ili Alt i slovo, ili F2 do F12", "Ctrl or Alt and a letter, or F2 to F12"),
            "" if l.at == 0 => say("Enter počinje; F9 pa 8 završava", "Enter begins; F9 then 8 ends it"),
            "" => say("Enter pušta · T taster · Del briše", "Enter plays · T key · Del deletes"),
            t => t,
        };
        c.text(x0 + 12, y0 + high - 22, hint, 1, if l.said.is_empty() { MUTED } else { ACCENT });
    }
}

/// The red sign while recording: a click on it ends the record.
const SIGN: i32 = 56;
fn sign() -> (i32, i32) {
    // Left of the small buttons, which stand at the end of the tabs.
    (w() - SIGN - if crate::quilltabs::on() { 104 } else { 8 }, 20)
}
pub fn on_sign(x: i32, y: i32) -> bool {
    records() && y < sign().1 && x >= sign().0
}

#[allow(non_snake_case)]
fn FAILED() -> &'static str {
    say("Nije: ime od slova i cifara, do 160 koraka.", "Not kept: letters and digits, 160 steps.")
}

const WIDE: i32 = 400;
const LIST: i32 = 28;
const ROW: i32 = 18;

impl List {
    fn seen(&self) -> usize {
        (self.found.n + 1).min(12)
    }
    fn first(&self) -> usize {
        self.at.saturating_sub(self.seen() - 1)
    }
    fn place(&self) -> (i32, i32, i32) {
        let high = LIST + if self.name.is_some() { 78 } else { self.seen() as i32 * ROW + 30 };
        ((w() - WIDE) / 2, ((h() - LH - high) / 2).max(26), high)
    }
}

/// `QUILL MACRO …`; true when a window is to be opened on the file.
pub fn dos<'a>(shell: &mut Shell, rest: &'a str) -> Option<&'a str> {
    let mut words = crate::quillcmd::Words(rest);
    let first = words.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    if first.is_empty() || is("list", "spisak") {
        let (f, m) = (names(shell), Macros::new(shell));
        println!("{} (DH0:Macros/):", tr("Makroi za Pero", "Macros of Quill"));
        for name in &f.names[..f.n] {
            println!("  {:<24} {}", name.as_str(), m.key_of(name.as_str()).as_str());
        }
        return None;
    }
    if is("do", "radi") {
        address(words.0.trim().trim_matches('"'));
        return None;
    }
    let name = words.next().unwrap_or("");
    let more = words.0.trim();
    let done = if is("play", "pusti") {
        let ok = run(shell, name);
        if ok && !more.is_empty() {
            return Some(more.trim_matches('"'));
        }
        if ok && plays() {
            println!(
                "{}",
                tr("Naredbe čekaju prozor: QUILL OPEN <fajl>", "The commands wait for a window: QUILL OPEN <file>")
            );
        }
        ok
    } else if is("record", "snimi") && good(name) && !more.is_empty() {
        begin(name);
        return Some(more.trim_matches('"'));
    } else if is("show", "pokazi") && good(name) {
        let mut b = [0u8; 4096];
        let n = shell.read_all(file(name).as_str(), &mut b);
        n.map(|n| println!("{}", core::str::from_utf8(&b[..n]).unwrap_or("").trim_end())).is_some()
    } else if is("key", "taster") && good(name) {
        let mut m = Macros::new(shell);
        let s = keys::parse(more).zip(Word::of(name));
        s.is_some_and(|(s, name)| m.give(s, name) && m.save(shell))
    } else if is("delete", "obrisi") && good(name) {
        shell.delete(file(name).as_str());
        true
    } else {
        false
    };
    if !done {
        println!("QUILL MACRO LIST | RECORD <{0}> <{1}> | PLAY <{0}> [<{1}>]", tr("ime", "name"), tr("fajl", "file"));
        println!("QUILL MACRO SHOW <{0}> | KEY <{0}> ctrl+m | DELETE <{0}> | DO \"bold\"", tr("ime", "name"));
    }
    None
}
