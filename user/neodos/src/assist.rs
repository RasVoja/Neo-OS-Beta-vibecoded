//! Help with a text, without a model (step 1428, round 95). `ASSIST
//! <file>` (SR `POMOZI`), F8 or the right-click menu in Quill open a card
//! beside the text with four things: the next step, key sentences picked
//! from the text itself, the dates and deadlines in it, and files that
//! are about the same. Rules only (`neo-assist.library`): nothing is
//! written by a machine, nothing leaves the computer, nothing happens by
//! itself.
//!
//! - `ASSIST <file> SUMMARY|DATES [ADD]|RELATED|NEXT`: the same as text.
//! - `ASSIST NOTES [ADD]`: DreamCatcher's notes that name a date, and into
//!   Today with them.
//! - `ASSIST` alone: what waits, from Today and the recent work.
//!
//! End user: a long letter in three sentences, no date forgotten. Power
//! user: the rules are in one library, `ASSIST` is text for `>` and `|`.
//!
//! Inspired by: Apple's Summary Service (Mac OS X, 2001) and Data
//! Detectors (1998), the Newton's Assist (Apple, 1993), Luhn's literature
//! abstracts (IBM, 1958).

use crate::{tr, Shell, Txt};
use core::fmt::Write;
use neo_assist::{Found, Span, Summary, Words};
use neo_gfx::{Event, Window};
use neo_rt::println;

const W: i32 = 368;
/// A window is at most 640 x 400.
const H: i32 = 400;
const LH: i32 = 16;
const COLS: usize = 42;
const HEAD_H: i32 = 24;
const FOOT_Y: i32 = H - 58;
const BACK: u32 = 0xF6F6F2;
const HEAD: u32 = 0x3C6E57;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
const LINE: u32 = 0xB8C2CC;
const LATE: u32 = 0xA03020;
/// The buttons under the list: left edge and width.
const BUTTONS: [(i32, i32); 3] = [(8, 80), (94, 168), (268, 72)];

const MAX: usize = 48 * 1024;
const PICKS: usize = 3;
const DATES: usize = 6;
const FILES: usize = 4;
/// How much of another file is read to see what it is about.
const PEEK: usize = 12 * 1024;

/// What was found in one text.
struct Seen {
    file: Txt,
    n: usize,
    today: i64,
    pick: [Span; PICKS],
    picks: usize,
    date: [Found; DATES],
    dates: usize,
    todo: Option<(Span, usize)>,
    near: [(Txt, u32); FILES],
    nears: usize,
}

struct Tables {
    text: [u8; MAX],
    other: [u8; PEEK],
    summary: Summary,
    mine: Words,
    theirs: Words,
}

static mut T: Tables =
    Tables { text: [0; MAX], other: [0; PEEK], summary: Summary::new(), mine: Words::new(), theirs: Words::new() };

fn tables() -> &'static mut Tables {
    // Safe: only the one thread of Neo DOS uses them; `side::tick` is
    // never inside itself, and no caller keeps them over another call.
    unsafe { &mut *core::ptr::addr_of_mut!(T) }
}

/// Reads a text file as plain text with Markdown marks; the length.
fn load(shell: &Shell, file: &str) -> Option<usize> {
    let t = tables();
    let n = if crate::office::known(shell, file).is_some() {
        crate::office::read_md(shell, file, &mut t.text)?
    } else {
        shell.read_all(file, &mut t.text)?
    };
    Some(take(file, n))
}

/// The text without what is not running text; its length stays, so every
/// place in it is the same place in the document.
fn take(file: &str, n: usize) -> usize {
    let t = tables();
    let n = n - crate::utf8_cut(&t.text[..n]);
    if ends(file, ".html") || ends(file, ".htm") {
        no_tags(&mut t.text[..n]);
    }
    n
}

fn ends(file: &str, end: &str) -> bool {
    file.len() > end.len() && file.as_bytes()[file.len() - end.len()..].eq_ignore_ascii_case(end.as_bytes())
}

/// HTML's tags become spaces, the ones between paragraphs empty lines.
fn no_tags(b: &mut [u8]) {
    const INLINE: [&[u8]; 14] =
        [b"b", b"i", b"u", b"s", b"a", b"em", b"strong", b"span", b"code", b"del", b"small", b"mark", b"sub", b"sup"];
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'<' {
            i += 1;
            continue;
        }
        let from = i + 1 + (b.get(i + 1) == Some(&b'/')) as usize;
        let len = b[from.min(b.len())..].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
        let name = &b[from.min(b.len())..(from + len).min(b.len())];
        let inline = INLINE.iter().any(|t| t.eq_ignore_ascii_case(name));
        // What stands inside a script or a style is not text either.
        let skip: &[u8] = if name.eq_ignore_ascii_case(b"script") {
            b"</script"
        } else if name.eq_ignore_ascii_case(b"style") {
            b"</style"
        } else {
            b""
        };
        let mut e = i;
        if !skip.is_empty() && from == i + 1 {
            e = b[i..].windows(skip.len()).position(|w| w.eq_ignore_ascii_case(skip)).map_or(b.len(), |k| i + k);
        }
        let end = b[e..].iter().position(|&c| c == b'>').map_or(b.len(), |k| e + k + 1);
        b[i..end].fill(b' ');
        if !inline && end - i >= 2 {
            b[i] = b'\n';
            b[i + 1] = b'\n';
        }
        i = end;
    }
}

fn text(n: usize) -> &'static str {
    core::str::from_utf8(&tables().text[..n]).unwrap_or("")
}

fn today() -> i64 {
    let (y, m, d, _, _, _) = crate::from_unix(neo_rt::clock());
    neo_assist::days(y as i64, m as i64, d as i64)
}

/// Looks the loaded text over.
fn look(shell: &Shell, file: &str, n: usize) -> Seen {
    let mut s = Seen {
        file: Txt::new(),
        n,
        today: today(),
        pick: [(0, 0); PICKS],
        picks: 0,
        date: [Found::default(); DATES],
        dates: 0,
        todo: neo_assist::todo(text(n)),
        near: [(Txt::new(), 0); FILES],
        nears: 0,
    };
    s.file.push(file);
    s.picks = tables().summary.pick(text(n), &mut s.pick);
    let mut all = [Found::default(); 24];
    let found = neo_assist::dates(text(n), s.today, &mut all);
    // What is ahead, the nearest first; what passed is only read.
    let ahead = &mut all[..found];
    ahead.sort_unstable_by_key(|f| (f.day, f.at.0));
    for f in ahead.iter().filter(|f| f.day >= s.today).take(DATES) {
        s.date[s.dates] = *f;
        s.dates += 1;
    }
    near(shell, &mut s);
    s
}

/// The files that share this one's words: beside it and in the recent work.
fn near(shell: &Shell, s: &mut Seen) {
    tables().mine.count(text(s.n));
    let file = s.file;
    let base = |f: &str| f.rsplit([':', '/']).next().map_or(0, str::len);
    let folder = &file.as_str()[..file.as_str().len() - base(file.as_str())];
    if let Some((v, path)) = shell.resolve(folder) {
        let (vol, dir) = crate::VOLUMES[v];
        let mut name = [0u8; 100];
        let (mut k, mut read) = (0, 0);
        while let Ok(n) = neo_rt::list(dir, k, &mut name) {
            k += 1;
            let Ok(f) = core::str::from_utf8(&name[..n.min(name.len())]) else { continue };
            let here =
                f.get(..path.len()).is_some_and(|a| a.eq_ignore_ascii_case(path)) && !f[path.len()..].contains('/');
            if !here || read == 32 || !is_text(f) {
                continue;
            }
            read += 1;
            let mut full = Txt::new();
            full.push(vol);
            full.push(":");
            full.push(f);
            weigh(shell, s, full);
        }
    }
    let mut b = [0u8; 2048];
    let n = shell.read_all(crate::everyday::RECENT_FILE, &mut b).unwrap_or(0);
    for l in core::str::from_utf8(&b[..n]).unwrap_or("").lines() {
        if let Some(f) = l.split_whitespace().find(|w| is_text(w)) {
            let mut full = Txt::new();
            full.push(f);
            weigh(shell, s, full);
        }
    }
}

fn is_text(f: &str) -> bool {
    [".md", ".txt", ".html", ".htm"].iter().any(|e| ends(f, e))
}

fn weigh(shell: &Shell, s: &mut Seen, full: Txt) {
    let same = |a: &str| a.eq_ignore_ascii_case(full.as_str());
    if same(s.file.as_str()) || s.near[..s.nears].iter().any(|(f, _)| same(f.as_str())) {
        return;
    }
    let t = tables();
    let Some(n) = shell.read_all(full.as_str(), &mut t.other) else { return };
    let n = n - crate::utf8_cut(&t.other[..n]);
    if ends(full.as_str(), ".html") || ends(full.as_str(), ".htm") {
        no_tags(&mut t.other[..n]);
    }
    t.theirs.count(core::str::from_utf8(&t.other[..n]).unwrap_or(""));
    let how = t.mine.shared(&t.theirs);
    // Under this two texts share only everyday words.
    if how < 15 {
        return;
    }
    let at = s.near[..s.nears].iter().position(|x| x.1 < how).unwrap_or(s.nears);
    if at < FILES {
        s.near[at..].rotate_right(1);
        s.near[at] = (full, how);
        s.nears = (s.nears + 1).min(FILES);
    }
}

/// A piece of the text to read: one line, without Markdown's marks.
fn clean(from: &str) -> Txt {
    let mut t = Txt::new();
    let mut gap = false;
    let mut link = false;
    let mut rest = from.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '*' | '`' | '[' => continue,
            ']' if rest.peek() == Some(&'(') => link = true,
            ']' => continue,
            _ if link => link = c != ')',
            c if c.is_whitespace() => gap = !t.as_str().is_empty(),
            c => {
                if core::mem::take(&mut gap) {
                    t.push(" ");
                }
                let mut b = [0u8; 4];
                t.push(c.encode_utf8(&mut b));
            }
        }
    }
    t
}

fn piece(s: Span, n: usize) -> Txt {
    clean(text(n).get(s.0..s.1).unwrap_or(""))
}

/// `15.1.2027. za 15 dana, rok`.
fn when(f: &Found, now: i64) -> Txt {
    let (y, m, d) = neo_assist::civil(f.day);
    let mut t = Txt::new();
    let _ = write!(t, "{d}.{m}.{y}.");
    let left = f.day - now;
    match left {
        0 => t.push(tr(" danas", " today").as_str()),
        1 => t.push(tr(" sutra", " tomorrow").as_str()),
        _ => {
            let days = if left % 10 == 1 && left % 100 != 11 { "dan" } else { "dana" };
            let _ = if crate::dos_lang() >= 2 { write!(t, " za {left} {days}") } else { write!(t, " in {left} days") };
        }
    }
    if f.deadline {
        t.push(tr(", rok", ", a deadline").as_str());
    }
    t
}

/// The task a found date makes: the date first, then its sentence.
fn task(f: &Found, sentence: &str) -> Txt {
    let (y, m, d) = neo_assist::civil(f.day);
    let mut t = Txt::new();
    let _ = write!(t, "{d}.{m}.{y}. ");
    for (k, c) in clean(sentence).as_str().chars().enumerate() {
        // Today keeps 160 bytes with the file beside it; ` | ` is its own.
        if k == 70 {
            t.push("…");
            break;
        }
        let mut b = [0u8; 4];
        t.push(if c == '|' { "/" } else { c.encode_utf8(&mut b) });
    }
    t
}

fn in_today(shell: &Shell, f: &Found, n: usize) -> bool {
    crate::today::has(shell, task(f, text(n).get(f.sentence.0..f.sentence.1).unwrap_or("")).as_str())
}

/// Puts date `k` into Today, with the file. False when it was there.
fn add(shell: &Shell, s: &Seen, k: usize) -> bool {
    let f = &s.date[k];
    if in_today(shell, f, s.n) {
        return false;
    }
    crate::today::add(shell, task(f, text(s.n).get(f.sentence.0..f.sentence.1).unwrap_or("")).as_str(), s.file.as_str())
}

/// What a click does.
#[derive(Clone, Copy, PartialEq)]
enum Act {
    No,
    Go(Span),
    Today(usize),
    Open(usize),
    Spell,
}

/// The next step for this text, by plain rules, the first that fits.
fn next(shell: &Shell, s: &Seen) -> (Txt, Act) {
    let mut t = Txt::new();
    let soon = (0..s.dates).find(|&k| s.date[k].day <= s.today + 14 && !in_today(shell, &s.date[k], s.n));
    if let Some(k) = soon {
        let _ = write!(
            t,
            "{} {}",
            tr("Stavi u Danas:", "Put into Today:").as_str(),
            piece(s.date[k].sentence, s.n).as_str()
        );
        return (t, Act::Today(k));
    }
    if let Some((at, n)) = s.todo {
        let _ = write!(
            t,
            "{} ({} {}): {}",
            tr("Prva otvorena stavka", "The first open item").as_str(),
            tr("od", "of").as_str(),
            n,
            piece(at, s.n).as_str()
        );
        return (t, Act::Go(at));
    }
    if let Some(at) = mistake(text(s.n)) {
        let _ = write!(
            t,
            "{} {}",
            tr("Proveri pravopis, prva reč:", "Check the spelling, the first word:").as_str(),
            piece(at, s.n).as_str()
        );
        return (t, if s.file.as_str().is_empty() { Act::Go(at) } else { Act::Spell });
    }
    if s.nears > 0 {
        let _ =
            write!(t, "{} {}", tr("Pogledaj srodan tekst:", "Look at a related text:").as_str(), s.near[0].0.as_str());
        return (t, Act::Open(0));
    }
    t.push(tr("Ništa ne čeka u ovom tekstu.", "Nothing waits in this text.").as_str());
    (t, Act::No)
}

fn mistake(t: &str) -> Option<Span> {
    let mut at = 0;
    for w in t.split(|c: char| !c.is_alphabetic()) {
        if !w.is_empty() && crate::spell::wrong(w).is_some() {
            return Some((at, at + w.len()));
        }
        at += w.len() + t[at + w.len()..].chars().next().map_or(0, char::len_utf8);
    }
    None
}

// ---- the card ----

struct Card {
    win: Window,
    seen: Seen,
    top: i32,
    /// How tall everything is, from the last drawing.
    tall: i32,
    /// Each row to click: from, to (in the list) and what it does.
    rows: [(i32, i32, Act); 16],
    n: usize,
    note: (&'static str, &'static str),
    esc: u8,
    /// The document is open in Quill: *Go* moves its cursor.
    quill: bool,
}

static mut CARD: Option<Card> = None;
static mut WANT: Option<Want> = None;

/// What the card asks of Quill.
pub enum Want {
    /// Select this piece of the text.
    Go(Span),
    Open(Txt),
    /// The text changed: look again.
    Again,
}

fn card() -> &'static mut Option<Card> {
    // Safe: one thread, `side::tick` never runs inside itself.
    unsafe { &mut *core::ptr::addr_of_mut!(CARD) }
}

/// Quill asks between its events.
pub fn wanted() -> Option<Want> {
    // Safe: as above.
    unsafe { (*core::ptr::addr_of_mut!(WANT)).take() }
}

fn want(w: Want) {
    // Safe: as above.
    unsafe { *core::ptr::addr_of_mut!(WANT) = Some(w) }
}

pub fn is_open() -> bool {
    card().is_some()
}

pub fn close() {
    if let Some(c) = card().take() {
        let _ = c.win.close();
        crate::side::changed();
    }
}

/// F8 in Quill: the card for the text as it is now. False without a desk.
pub fn beside(shell: &Shell, file: &str, now: &[u8]) -> bool {
    let n = now.len().min(MAX);
    tables().text[..n].copy_from_slice(&now[..n]);
    let n = take(file, n);
    let open = show(shell, file, n, true);
    if let Some(c) = card().as_mut().filter(|_| open && now.len() > MAX) {
        c.note = ("Dug tekst: gledam prvih 48 KB.", "A long text: its first 48 KB.");
        draw(shell, c);
    }
    open
}

/// Quill closed: the card stays, its sentences are only read.
pub fn alone() {
    if let Some(c) = card() {
        c.quill = false;
    }
}

fn show(shell: &Shell, file: &str, n: usize, quill: bool) -> bool {
    let seen = look(shell, file, n);
    if let Some(c) = card() {
        (c.seen, c.top, c.quill) = (seen, 0, quill);
        c.note = ("Pogledano ponovo.", "Looked again.");
        draw(shell, c);
        return true;
    }
    crate::side::close();
    let name = if crate::dos_lang() >= 2 { "Pomoć" } else { "Assist" };
    let Ok(win) = Window::open_second(name, W, H) else { return false };
    *card() =
        Some(Card { win, seen, top: 0, tall: 0, rows: [(0, 0, Act::No); 16], n: 0, note: ("", ""), esc: 0, quill });
    crate::side::changed();
    if let Some(c) = card() {
        draw(shell, c);
    }
    true
}

pub fn turn() {
    let Some(c) = card() else { return };
    let mut act = Act::No;
    let mut redraw = false;
    let mut button = None;
    while let Some(e) = c.win.poll().ok().flatten() {
        redraw = true;
        match e {
            Event::Quit => return close(),
            Event::Key(0x1B) if c.esc == 0 => c.esc = 1,
            Event::Key(b'[') if c.esc == 1 => c.esc = 2,
            Event::Key(k) if c.esc == 2 => {
                c.esc = 0;
                match k {
                    b'A' => c.top -= LH,
                    b'B' => c.top += LH,
                    _ => {}
                }
            }
            Event::Key(b'\r' | b'\n') => act = c.rows[..c.n].first().map_or(Act::No, |r| r.2),
            Event::Key(b'r' | b'R' | b'o' | b'O') => button = Some(0),
            Event::Key(b'c' | b'C' | b'k' | b'K') => button = Some(1),
            Event::Wheel(n) => c.top -= n as i32 * 3 * LH,
            Event::WheelLines(n) => c.top -= n as i32 * LH,
            Event::Click { x, y, .. } if y >= FOOT_Y => {
                button = BUTTONS.iter().position(|&(bx, bw)| (bx..bx + bw).contains(&x));
            }
            Event::Click { y, .. } if y >= HEAD_H => {
                let at = y - HEAD_H + c.top;
                act = c.rows[..c.n].iter().find(|r| (r.0..r.1).contains(&at)).map_or(Act::No, |r| r.2);
            }
            _ => c.esc = 0,
        }
    }
    if c.esc == 1 {
        return close();
    }
    let shell = Shell::fresh();
    if act != Act::No || button.is_some() {
        c.note = ("", "");
    }
    match act {
        Act::No => {}
        Act::Go(s) if c.quill => want(Want::Go(s)),
        // Without Quill the file is opened there first.
        Act::Go(_) => open(c, c.seen.file),
        Act::Open(k) => open(c, c.seen.near[k].0),
        Act::Today(k) => {
            c.note = if add(&shell, &c.seen, k) {
                ("Dodato u Danas (TODAY).", "Added to Today (TODAY).")
            } else {
                ("Već je u Danas.", "It is in Today already.")
            }
        }
        Act::Spell if c.quill => {
            if let Some(s) = mistake(text(c.seen.n)) {
                want(Want::Go(s));
            }
        }
        Act::Spell => open(c, c.seen.file),
    }
    match button {
        Some(0) if c.quill => want(Want::Again),
        Some(0) => {
            let file = c.seen.file;
            if let Some(n) = load(&shell, file.as_str()) {
                show(&shell, file.as_str(), n, false);
                return;
            }
        }
        Some(1) if c.seen.picks > 0 => {
            let mut all = [0u8; 1024];
            let mut n = 0;
            for &s in &c.seen.pick[..c.seen.picks] {
                let t = piece(s, c.seen.n);
                let b = t.as_str().as_bytes();
                all[n..n + b.len()].copy_from_slice(b);
                n += b.len();
                all[n] = b'\n';
                n += 1;
            }
            crate::clip::set(&all[..n]);
            c.note = ("Rečenice su u isečku (Ctrl+V).", "The sentences are on the clipboard (Ctrl+V).");
        }
        Some(2) => return close(),
        _ => {}
    }
    if redraw {
        draw(&shell, c);
    }
}

/// Opens a file in Quill: through Quill itself, or typed at the prompt.
fn open(c: &mut Card, file: Txt) {
    if c.quill {
        want(Want::Open(file));
    } else if crate::side::free() {
        let mut line = Txt::new();
        line.push("quill open ");
        line.push(file.as_str());
        crate::side::type_line(line.as_str());
    } else {
        c.note = ("Prvo zatvori program koji je otvoren.", "First close the program that is open.");
    }
}

/// Draws the list piece by piece from `top`, keeping what can be clicked.
struct Pen<'a> {
    c: &'a neo_gfx::Canvas,
    y: i32,
    top: i32,
}

impl Pen<'_> {
    fn line(&mut self, x: i32, text: &str, ink: u32) {
        let y = HEAD_H + self.y - self.top;
        if y >= HEAD_H && y + LH <= FOOT_Y {
            self.c.text(x, y, text, 1, ink);
        }
        self.y += LH;
    }

    fn head(&mut self, sr: &str, en: &str) {
        self.y += 6;
        let y = HEAD_H + self.y - self.top;
        self.line(8, tr(sr, en).as_str(), HEAD);
        if y >= HEAD_H && y + LH < FOOT_Y {
            self.c.rect(8, y + LH, W - 32, 1, LINE);
        }
        self.y += 4;
    }

    /// Wrapped text, at most `most` lines, the last with `…`.
    fn para(&mut self, x: i32, text: &str, ink: u32, most: usize) {
        let cols = COLS - (x as usize - 8) / 8;
        let mut rest = text;
        for k in 0..most {
            if rest.is_empty() {
                return;
            }
            let mut cut = rest.len();
            let mut space = None;
            for (n, (i, c)) in rest.char_indices().enumerate() {
                if n == cols {
                    cut = space.unwrap_or(i);
                    break;
                }
                if c == ' ' {
                    space = Some(i);
                }
            }
            let mut l = Txt::new();
            l.push(&rest[..cut]);
            rest = rest[cut..].trim_start();
            if k + 1 == most && !rest.is_empty() {
                l.push("…");
            }
            self.line(x, l.as_str(), ink);
        }
    }
}

fn draw(shell: &Shell, c: &mut Card) {
    c.top = c.top.clamp(0, (c.tall - (FOOT_Y - HEAD_H)).max(0));
    let g = &c.win.canvas;
    let s = &c.seen;
    g.rect(0, 0, W, H, BACK);
    g.rect(0, 0, W, HEAD_H, HEAD);
    let mut t = Txt::new();
    let name = s.file.as_str().rsplit([':', '/']).next().unwrap_or("");
    let _ = write!(t, "{} {}", tr("Pomoć uz tekst:", "Help with the text:").as_str(), name);
    g.text(8, 4, t.as_str(), 1, 0xFFFFFF);
    let mut p = Pen { c: g, y: 0, top: c.top };
    let (mut rows, mut n) = ([(0, 0, Act::No); 16], 0);
    let mut row = |from: i32, to: i32, act: Act| {
        if act != Act::No && n < rows.len() {
            rows[n] = (from, to, act);
            n += 1;
        }
    };
    p.head("Sledeći korak", "The next step");
    let (say, act) = next(shell, s);
    let from = p.y;
    p.para(8, say.as_str(), if act == Act::No { MUTED } else { INK }, 3);
    row(from, p.y, act);
    p.head("Ključne rečenice (izabrane, ne prepisane)", "Key sentences (picked, not rewritten)");
    for &a in &s.pick[..s.picks] {
        let from = p.y;
        if (HEAD_H..FOOT_Y - LH).contains(&(HEAD_H + p.y - p.top)) {
            g.rect(8, HEAD_H + p.y - p.top + 6, 4, 4, HEAD);
        }
        p.para(16, piece(a, s.n).as_str(), INK, 3);
        row(from, p.y, Act::Go(a));
    }
    if s.picks == 0 {
        p.para(8, tr("Tekst je prekratak za to.", "The text is too short for that.").as_str(), MUTED, 1);
    }
    p.head("Datumi u tekstu (klik: u Danas)", "Dates in the text (a click: into Today)");
    for k in 0..s.dates {
        let from = p.y;
        let mut t = Txt::new();
        t.push(if in_today(shell, &s.date[k], s.n) { "[x] " } else { "[ ] " });
        t.push(when(&s.date[k], s.today).as_str());
        p.line(8, t.as_str(), if s.date[k].deadline { LATE } else { INK });
        p.para(40, piece(s.date[k].sentence, s.n).as_str(), MUTED, 1);
        row(from, p.y, Act::Today(k));
    }
    if s.dates == 0 {
        p.para(8, tr("Nema datuma koji tek dolaze.", "No dates still to come.").as_str(), MUTED, 1);
    }
    p.head("Srodni tekstovi (klik: otvori)", "Related texts (a click: open)");
    for k in 0..s.nears {
        let (f, how) = &s.near[k];
        let from = p.y;
        let mut t = Txt::new();
        let _ = write!(t, "{:>3} %  {}", how, f.as_str());
        p.para(8, t.as_str(), INK, 1);
        row(from, p.y, Act::Open(k));
    }
    if s.nears == 0 {
        p.para(
            8,
            tr("Nema ih pored fajla ni u skorašnjem radu.", "None beside the file or in recent work.").as_str(),
            MUTED,
            1,
        );
    }
    let tall = p.y + 8;
    // How far the list goes on, as a bar at the right edge.
    let room = FOOT_Y - HEAD_H;
    if tall > room {
        let len = room * room / tall;
        g.rect(W - 8, HEAD_H + 2 + c.top * (room - len) / (tall - room), 4, len - 4, LINE);
    }
    g.rect(0, FOOT_Y, W, 1, LINE);
    let labels = [("Osveži", "Refresh"), ("Kopiraj rečenice", "Copy the sentences"), ("Zatvori", "Close")];
    for (k, &(x, w)) in BUTTONS.iter().enumerate() {
        let on = k != 1 || s.picks > 0;
        g.frame(x, FOOT_Y + 6, w, 24, if on { HEAD } else { LINE });
        let l = tr(labels[k].0, labels[k].1);
        let tw = l.as_str().chars().count() as i32 * 8;
        g.text(x + (w - tw) / 2, FOOT_Y + 10, l.as_str(), 1, if on { HEAD } else { LINE });
    }
    let note = if c.note.0.is_empty() {
        ("Samo pravila; ništa ne napušta računar.", "Rules only; nothing leaves the computer.")
    } else {
        c.note
    };
    g.text(8, H - 22, tr(note.0, note.1).as_str(), 1, MUTED);
    (c.tall, c.rows, c.n) = (tall, rows, n);
    let _ = c.win.drawn();
}

// ---- Neo DOS ----

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

/// ASSIST (SR POMOZI). Gives a line to run, if one follows.
pub fn command(shell: &Shell, arg: &str) {
    let (first, rest) = arg.trim().split_once(' ').map_or((arg.trim(), ""), |(a, b)| (a, b.trim()));
    if first.is_empty() {
        return waiting(shell);
    }
    if word_is(first, &["notes", "beleske", "beleške"]) {
        return crate::dreamnotes::dated(shell, word_is(rest, &["add", "dodaj"]));
    }
    let Some(n) = load(shell, first) else {
        println!("{} {}", tr("Nema fajla", "No file"), first);
        println!("ASSIST [<file> [SUMMARY|DATES [ADD]|RELATED|NEXT]|NOTES [ADD]]");
        println!("POMOZI [<fajl> [SAZETAK|DATUMI [DODAJ]|SRODNO|DALJE]|BELESKE [DODAJ]]");
        return;
    };
    let (what, more) = rest.split_once(' ').map_or((rest, ""), |(a, b)| (a, b.trim()));
    if what.is_empty() && show(shell, first, n, false) {
        println!(
            "{} {}: {}",
            tr("Pomoć uz tekst", "Help with the text"),
            first,
            tr("kartica je desno.", "the card is on the right.")
        );
        return;
    }
    let s = look(shell, first, n);
    let all = what.is_empty();
    if all || word_is(what, &["next", "dalje"]) {
        println!("{} {}", tr("Sledeći korak:", "The next step:"), next(shell, &s).0);
    }
    if all || word_is(what, &["summary", "sazetak", "sažetak"]) {
        println!("{}", tr("Ključne rečenice (izabrane, ne prepisane):", "Key sentences (picked, not rewritten):"));
        for &a in &s.pick[..s.picks] {
            println!("  - {}", piece(a, s.n));
        }
    }
    if all || word_is(what, &["dates", "datumi"]) {
        println!("{} {}", tr("Datumi koji tek dolaze:", "Dates still to come:"), s.dates);
        for f in &s.date[..s.dates] {
            println!("  {}: {}", when(f, s.today), piece(f.sentence, s.n));
        }
        if word_is(more, &["add", "dodaj"]) {
            let k = (0..s.dates).filter(|&k| add(shell, &s, k)).count();
            println!("{} {}", tr("Dodato u Danas:", "Added to Today:"), k);
        }
    }
    if all || word_is(what, &["related", "srodno"]) {
        println!("{} {}", tr("Srodni tekstovi:", "Related texts:"), s.nears);
        for (f, how) in &s.near[..s.nears] {
            println!("  {:>3} %  {}", how, f);
        }
    }
}

/// ASSIST alone: what waits, one line each, with the command for it.
fn waiting(shell: &Shell) {
    println!("{}", tr("Šta čeka (samo pravila, bez modela):", "What waits (rules only, no model):"));
    let mut any = false;
    if let Some((text, left)) = crate::today::nearest(shell) {
        any = true;
        let how = match left {
            Some(d) if d < 0 => tr("kasni:", "late:"),
            Some(0) => tr("danas:", "today:"),
            Some(d) if d <= 7 => tr("ove nedelje:", "this week:"),
            _ => tr("na redu:", "next:"),
        };
        println!("  {} {}   (TODAY)", how, text);
    }
    any |= crate::dreamnotes::dated_line();
    let mut b = [0u8; 2048];
    let n = shell.read_all(crate::everyday::RECENT_FILE, &mut b).unwrap_or(0);
    if let Some(l) = core::str::from_utf8(&b[..n]).unwrap_or("").lines().find(|l| !l.is_empty()) {
        any = true;
        println!("  {} {}   (CONTINUE 1)", tr("nastavi:", "go on with:"), l);
    }
    if !any {
        println!("  {}", tr("ništa.", "nothing."));
    }
    println!("{}", tr("Za jedan tekst: POMOZI <fajl>.", "For one text: ASSIST <file>."));
}
