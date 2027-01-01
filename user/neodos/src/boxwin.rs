//! Hi Fi Sound Box as one window with five rooms (steps 1739 to 1741 and
//! 1745, 1746, 1752): *Listen*, *Edit*, *Make*, *Record*, *Sounds*. The
//! rooms at the left, the workspace and *Tell it* at the top, one
//! transport at the bottom whatever room is shown.
//!
//! End user: click a room; Alt+1 to Alt+5 go to them, Alt+Q asks what you
//! want to do. Power user: `SOUNDBOX ROOM`, `SIZE`, `DENSITY`,
//! `WORKSPACE`, `FACE`, `DO`, `START`, and every room's own commands.
//!
//! A room is a program's own window: `neo_gfx::set_around` puts it into the
//! frame, so Production, Sonic Catcher and the sound font editor are the
//! same here and on their own (`SOUNDBOX ROOMS OFF`).
//!
//! Inspired by: Ardour's Editor, Mixer and Cue pages (FLOSS, 2020s),
//! Audacity 4's workspaces (FLOSS, 2026), Amiga screens (1985).

use crate::gramwin::{self, deck};
use crate::quillwin::tr_static as say;
use crate::shellbar::{icon, mix, tint, Tint};
use crate::{tr, Shell};
use core::cell::Cell;
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use neo_gfx::{label_width, Around, Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;
use neo_ui::tell;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Room {
    Listen,
    Edit,
    Make,
    Record,
    Sounds,
}

const ROOMS: [Room; 5] = [Room::Listen, Room::Edit, Room::Make, Room::Record, Room::Sounds];

/// A room: its word, its picture, its name.
const NAMES: [(&str, &str, (&str, &str)); 5] = [
    ("listen", "headphones", ("Slušaj", "Listen")),
    ("edit", "wave", ("Uredi", "Edit")),
    ("make", "beat", ("Pravi", "Make")),
    ("record", "mic", ("Snimaj", "Record")),
    ("sounds", "sounds", ("Zvuci", "Sounds")),
];

impl Room {
    fn of(w: &str) -> Option<Room> {
        NAMES.iter().position(|n| [n.0, n.2 .0, n.2 .1].iter().any(|x| tell::score(w, &[x]) > 0)).map(|k| ROOMS[k])
    }
    fn name(self) -> &'static str {
        let (sr, en) = NAMES[self as usize].2;
        say(sr, en)
    }
}

/// A workspace (step 1745): which rooms it shows, which tabs of Edit, and
/// whether Edit has its effects and its bed of music open.
pub struct Space {
    pub word: &'static str,
    pub name: (&'static str, &'static str),
    rooms: u8,
    pub tabs: u8,
    pub side: bool,
    pub bed: bool,
}

const fn space(
    word: &'static str,
    name: (&'static str, &'static str),
    rooms: u8,
    tabs: u8,
    side: bool,
    bed: bool,
) -> Space {
    Space { word, name, rooms, tabs, side, bed }
}

pub const SPACES: [Space; 7] = [
    space("simple", ("Jednostavno", "Simple"), 0b01011, 0b0001, false, false),
    space("all", ("Sve", "Everything"), 0b11111, 0b1111, true, false),
    space("podcast", ("Podkast i govor", "Podcast and voice"), 0b01011, 0b1111, true, true),
    space("music", ("Pravljenje muzike", "Music making"), 0b11111, 0b1111, false, false),
    space("record", ("Snimanje", "Recording"), 0b01011, 0b0111, false, false),
    space("classic", ("Klasično", "Classic"), 0b00011, 0b1111, false, false),
    space("school", ("Školski radio", "School radio"), 0b01111, 0b0111, true, true),
];

/// The workspace in use, ENVARC:soundboxspace.
pub fn workspace() -> &'static Space {
    let t = crate::var_text("soundboxspace").unwrap_or("").trim();
    SPACES.iter().find(|s| s.word.eq_ignore_ascii_case(t)).unwrap_or(&SPACES[1])
}

/// Little room (`SOUNDBOX DENSITY COMPACT`): lower rows, a narrow rail.
pub fn compact() -> bool {
    crate::var_text("soundboxdensity").is_some_and(|t| t.trim().eq_ignore_ascii_case("compact"))
}

/// The retro face (step 1752): chosen, or the look's own. The looks that
/// draw with a machine's own letters start with it.
pub fn retro() -> bool {
    let t = crate::var_text("soundboxface").unwrap_or("").trim();
    match () {
        _ if t.eq_ignore_ascii_case("retro") => true,
        _ if t.eq_ignore_ascii_case("modern") => false,
        _ => {
            let look = crate::var_text("look").unwrap_or("").trim();
            ["workbench", "os4", "aros", "geos", "spectrum", "symbos", "gem", "mint", "turbo"]
                .iter()
                .any(|w| neo_look::by_word(look).is_some_and(|l| l.word == *w))
        }
    }
}

// ------------------------------------------------------------- the frame

const LARGEST: (i32, i32) = (1920, 1056);
const HEAD: i32 = 30;
const FOOT: i32 = 46;
fn rail() -> i32 {
    if compact() {
        44
    } else {
        72
    }
}

/// The smallest: a room of 640 x 400 always fits.
const LEAST: (i32, i32) = (640 + 72, 400 + HEAD + FOOT);

static OPEN: AtomicBool = AtomicBool::new(false);
static ROOM: AtomicU8 = AtomicU8::new(0);
/// Where to go when the room has closed: a room's number and 1, 0 away.
static GO: AtomicU8 = AtomicU8::new(0);
static mut ARG: Txt = Txt::new();
static mut FRAME: Option<Around> = None;
static mut SIZE: (i32, i32) = LEAST;
static mut DRAWN: (u64, bool, u64) = (0, false, 0);

pub fn inside() -> bool {
    OPEN.load(Relaxed)
}
pub fn room() -> Room {
    ROOMS[ROOM.load(Relaxed) as usize % 5]
}
/// Whether the rooms share a window; off, each opens its own as before.
fn rooms_on() -> bool {
    !crate::var_text("soundboxrooms").is_some_and(|t| t.trim().eq_ignore_ascii_case("off"))
}

fn arg() -> &'static mut Txt {
    // Safe: one window at a time.
    unsafe { &mut *core::ptr::addr_of_mut!(ARG) }
}
fn frame() -> Option<&'static Around> {
    unsafe { (*core::ptr::addr_of!(FRAME)).as_ref() }
}
fn size() -> (i32, i32) {
    unsafe { *core::ptr::addr_of!(SIZE) }
}
fn drawn_at() -> &'static mut (u64, bool, u64) {
    unsafe { &mut *core::ptr::addr_of_mut!(DRAWN) }
}

/// The room that is shown closes and `to` opens, with `with` as its words.
pub fn go(to: Room, with: &str) {
    *arg() = Txt::new();
    arg().push(with);
    GO.store(to as u8 + 1, Relaxed);
}

/// Another room waits: what plays goes on.
pub fn goes_on() -> bool {
    inside() && GO.load(Relaxed) != 0
}

/// Shows `first` (a room's own window) in the frame, then the rooms that
/// are asked for. Without the desk or with the rooms off it only runs.
pub fn around(shell: &mut Shell, at: Room, first: impl FnOnce(&mut Shell)) {
    if inside() {
        ROOM.store(at as u8, Relaxed);
        foot_now();
        return first(shell);
    }
    if !rooms_on() {
        return first(shell);
    }
    crate::drawer::close_window();
    let (w, h) = wanted();
    let least = (640 + rail(), LEAST.1);
    let Ok(win) = Window::open_sized("SoundBox", w.min(720).max(least.0), h.min(480), LARGEST.0, LARGEST.1) else {
        return first(shell);
    };
    win.want_release();
    unsafe {
        SIZE = (w.max(least.0), h);
        FRAME = Some(Around { win, inside: Cell::new((0, 0, 0, 0)), event, idle });
    }
    let Some(f) = frame() else { return };
    OPEN.store(true, Relaxed);
    ROOM.store(at as u8, Relaxed);
    GO.store(0, Relaxed);
    place(f);
    neo_gfx::set_around(Some(f));
    first(shell);
    loop {
        let to = GO.swap(0, Relaxed);
        if to == 0 {
            break;
        }
        let r = ROOMS[to as usize - 1];
        ROOM.store(to - 1, Relaxed);
        place(f);
        let with = core::mem::replace(arg(), Txt::new());
        match r {
            Room::Listen => gramwin::listen(shell, with.as_str(), None),
            Room::Edit => crate::boxedit::run(shell, with.as_str()),
            Room::Make => crate::production::command(shell, with.as_str()),
            Room::Record => crate::catcher::command(shell, with.as_str()),
            Room::Sounds => crate::soundedit::open(shell, with.as_str()),
        }
    }
    neo_gfx::set_around(None);
    OPEN.store(false, Relaxed);
    gramwin::closed();
    crate::boxedit::closed();
    crate::looks::keep("soundboxroom", NAMES[room() as usize].0);
    let (w, h) = size();
    let mut t = Txt::new();
    let _ = write!(t, "{w} {h}");
    crate::looks::keep("soundboxsize", t.as_str());
    let _ = f.win.close();
}

/// The size kept or set, ENVARC:soundboxsize.
fn wanted() -> (i32, i32) {
    let mut n = crate::var_text("soundboxsize").unwrap_or("").split_whitespace().map(|v| v.parse::<i32>().unwrap_or(0));
    let (w, h) = (n.next().unwrap_or(0), n.next().unwrap_or(0));
    (w.clamp(LEAST.0, LARGEST.0), h.clamp(LEAST.1, LARGEST.1))
}

/// Lays the frame out at its size and draws it.
fn place(f: &Around) {
    let (w, h) = size();
    f.inside.set((rail(), HEAD, w - rail(), h - HEAD - FOOT));
    draw(f);
    let _ = f.win.drawn_at(w, h);
}

// ------------------------------------------------------------- the picture

/// The buttons of the transport: what, its picture, from the left edge.
const KEYS: [(&str, &str); 5] =
    [("prev", "Prethodna"), ("back", "10 s nazad"), ("play", "Pusti"), ("on", "10 s napred"), ("next", "Sledeća")];

fn key_at(k: usize, h: i32) -> (i32, i32, i32, i32) {
    (8 + k as i32 * 32, h - FOOT + 8, 30, 30)
}
/// The line of the song's time.
fn line_at(w: i32, h: i32) -> (i32, i32, i32, i32) {
    (176, h - 16, w - 176 - 200, 8)
}
fn volume_at(w: i32, h: i32) -> (i32, i32, i32, i32) {
    (w - 108, h - 27, 96, 8)
}
/// The places at the top, from the right: the home (start screen), the
/// face, *Tell it*, the workspace.
fn top_at(k: usize, w: i32) -> (i32, i32, i32, i32) {
    match k {
        0 => (w - 30, 3, 24, 24),
        1 => (w - 58, 3, 24, 24),
        2 => (w - 86, 3, 24, 24),
        3 => (w - 276, 4, 184, 22),
        _ => (rail() + 110, 4, 170, 22),
    }
}

fn shown(k: usize) -> bool {
    workspace().rooms >> k & 1 != 0 || room() as usize == k
}
fn room_at(k: usize) -> (i32, i32, i32, i32) {
    let before = (0..k).filter(|&j| shown(j)).count() as i32;
    let tall = if compact() { 40 } else { 54 };
    (4, HEAD + 6 + before * tall, rail() - 8, tall - 4)
}

fn hit((x, y, w, h): (i32, i32, i32, i32), px: i32, py: i32) -> bool {
    (x..x + w).contains(&px) && (y..y + h).contains(&py)
}

/// A round-cornered box.
pub fn soft(c: &Canvas, (x, y, w, h): (i32, i32, i32, i32), ink: u32) {
    c.rect(x + 2, y, w - 4, h, ink);
    c.rect(x + 1, y + 1, w - 2, h - 2, ink);
    c.rect(x, y + 2, w, h - 4, ink);
}

/// `t` cut to `room` pixels, with dots when it is longer.
pub fn short(t: &str, room: i32) -> Txt {
    let mut o = Txt::new();
    if label_width(t) <= room {
        o.push(t);
        return o;
    }
    let mut end = 0;
    for (k, ch) in t.char_indices() {
        if label_width(&t[..k + ch.len_utf8()]) > room - label_width("…") {
            break;
        }
        end = k + ch.len_utf8();
    }
    o.push(t[..end].trim_end());
    o.push("…");
    o
}

fn draw(f: &Around) {
    let (c, t) = (&f.win.canvas, tint());
    let (w, h) = size();
    let (r, now) = (rail(), room());
    c.rect(0, 0, w, HEAD, t.row);
    c.rect(0, HEAD, r, h - HEAD, t.row);
    c.rect(r - 1, HEAD, 1, h - HEAD - FOOT, t.line);
    c.rect(0, HEAD - 1, w, 1, t.line);
    c.rect(r, HEAD, w - r, h - HEAD - FOOT, t.room);
    c.label(10, 7, "Hi Fi", t.accent);
    c.label(r + 10, 7, now.name(), t.ink);
    for (k, n) in NAMES.iter().enumerate().filter(|(k, _)| shown(*k)) {
        let b = room_at(k);
        if k == now as usize {
            soft(c, b, mix(t.accent, t.row, 4));
            c.rect(b.0, b.1 + 6, 3, b.3 - 12, t.accent);
        }
        let words = say(n.2 .0, n.2 .1);
        if compact() {
            icon(c, n.1, (b.0 + (b.2 - 20) / 2, b.1 + 8), &t);
        } else {
            icon(c, n.1, (b.0 + (b.2 - 20) / 2, b.1 + 5), &t);
            c.label(
                b.0 + (b.2 - label_width(words)) / 2,
                b.1 + 29,
                words,
                if k == now as usize { t.accent } else { t.ink },
            );
        }
    }
    let space = workspace();
    let b = top_at(4, w);
    soft(c, b, t.room);
    c.label(b.0 + 8, b.1 + 3, short(say(space.name.0, space.name.1), b.2 - 28).as_str(), t.ink);
    down(c, (b.0 + b.2 - 14, b.1 + 9), &t);
    let b = top_at(3, w);
    soft(c, b, 0xFFFFFF);
    icon(c, "find", (b.0 + 3, b.1 + 1), &t);
    c.label(b.0 + 28, b.1 + 3, say("Šta hoćeš? Alt+Q", "Tell it: Alt+Q"), t.muted);
    icon(c, "help", (top_at(0, w).0 + 2, 5), &t);
    icon(c, "face", (top_at(1, w).0 + 2, 5), &t);
    icon(c, "home", (top_at(2, w).0 + 2, 5), &t);
    foot(c, &t);
}

fn down(c: &Canvas, (x, y): (i32, i32), t: &Tint) {
    c.line(x, y, x + 4, y + 4, 2, t.muted);
    c.line(x + 4, y + 4, x + 8, y, 2, t.muted);
}

/// What the transport shows and moves: the open sound in Edit, the music
/// in every other room.
pub struct Now {
    pub name: Txt,
    pub at: u64,
    pub total: u64,
    pub playing: bool,
    pub levels: [u32; 2],
}

fn now() -> Now {
    if room() == Room::Edit {
        if let Some(n) = crate::boxedit::now() {
            return n;
        }
    }
    let d = deck();
    let mut name = Txt::new();
    if let Some(t) = d.now() {
        name.push(t.name());
    }
    Now {
        name,
        at: d.player.at(),
        total: d.now().map_or(0, |t| t.ms),
        playing: d.player.playing,
        levels: if d.player.playing { d.player.out.levels } else { [0; 2] },
    }
}

fn clock(ms: u64, out: &mut Txt) {
    let s = ms / 1000;
    let _ = if s >= 3600 {
        write!(out, "{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        write!(out, "{}:{:02}", s / 60, s % 60)
    };
}

fn foot(c: &Canvas, t: &Tint) {
    let (w, h) = size();
    let n = now();
    c.rect(0, h - FOOT, w, FOOT, t.row);
    c.rect(0, h - FOOT, w, 1, t.line);
    for (k, key) in KEYS.iter().enumerate() {
        let b = key_at(k, h);
        let what = if k == 2 {
            c.disc(b.0 + 15, b.1 + 15, 15, t.accent);
            if n.playing {
                "pause"
            } else {
                "play"
            }
        } else {
            key.0
        };
        icon(c, what, (b.0 + 5, b.1 + 5), t);
    }
    let l = line_at(w, h);
    let name = if n.name.as_str().is_empty() { say("Ništa ne svira", "Nothing plays") } else { n.name.as_str() };
    let mut time = Txt::new();
    clock(n.at, &mut time);
    time.push(" / ");
    if n.total > 0 {
        clock(n.total, &mut time);
    } else {
        time.push("--:--");
    }
    let tw = label_width(time.as_str());
    c.label(l.0, h - FOOT + 8, short(name, l.2 - tw - 12).as_str(), t.ink);
    c.label(l.0 + l.2 - tw, h - FOOT + 8, time.as_str(), t.muted);
    soft(c, l, t.line);
    if n.total > 0 {
        let x = (n.at.min(n.total) * l.2 as u64 / n.total) as i32;
        if x > 4 {
            soft(c, (l.0, l.1, x, l.3), t.accent);
        }
        c.disc(l.0 + x, l.1 + 3, 6, t.accent);
        c.disc(l.0 + x, l.1 + 3, 3, 0xFFFFFF);
    }
    // The loudness of both sides, then the volume.
    let m = w - 194;
    for side in 0..2 {
        let y = h - 30 + side as i32 * 9;
        for k in 0..12 {
            let on = n.levels[side] as i32 * 12 / 100 > k;
            let ink = if !on {
                t.line
            } else if k > 9 {
                0xD04030
            } else {
                0x3FA55A
            };
            c.rect(m + k * 5, y, 4, 6, ink);
        }
    }
    let v = volume_at(w, h);
    icon(c, "speaker", (v.0 - 22, v.1 - 6), t);
    soft(c, v, t.line);
    let x = gramwin::volume() as i32 * v.2 / 100;
    if x > 4 {
        soft(c, (v.0, v.1, x, v.3), t.accent);
    }
    c.disc(v.0 + x, v.1 + 3, 6, t.accent);
}

/// How much room a room has.
pub fn inner() -> (i32, i32) {
    frame().map_or((640, 400), |f| (f.inside.get().2, f.inside.get().3))
}

/// Draws the transport again and shows it.
pub fn foot_now() {
    if let Some(f) = frame().filter(|_| inside()) {
        foot(&f.win.canvas, &tint());
        let _ = f.win.drawn();
    }
}

// ------------------------------------------------------------- what happens

/// A turn whenever the room has nothing to do: the music goes on and the
/// transport moves ten times a second.
fn idle() {
    let d = deck();
    // The retro face plays its own music while it is shown.
    let own = room() == Room::Listen && retro();
    let changed = !own && d.turn();
    let n = now();
    let at = drawn_at();
    let t = gramwin::now_ms();
    if changed || n.playing != at.1 || n.at / 1000 != at.2 || n.playing && t >= at.0 + 100 {
        *at = (t, n.playing, n.at / 1000);
        if !own {
            gramwin::tell_state(&d.player);
        }
        foot_now();
    }
}

/// Everything that happens to the window passes here first.
fn event(e: Event) -> Option<Event> {
    let f = frame()?;
    let (w, h) = size();
    match e {
        Event::Resize(w, h) => {
            unsafe { SIZE = (w.clamp(640 + rail(), LARGEST.0), h.clamp(LEAST.1, LARGEST.1)) };
            place(f);
            Some(e)
        }
        Event::Look => {
            place(f);
            Some(e)
        }
        Event::Key(b) => {
            let held = neo_gfx::modifiers() & 7;
            if held != neo_keys::ALT {
                return Some(e);
            }
            match b {
                b'1'..=b'5' => to_room(ROOMS[(b - b'1') as usize]),
                // Alt with a letter may come as its control code.
                b'q' | b'Q' | 0x11 => ask(f),
                b'w' | b'W' | 0x17 => spaces(f),
                _ => Some(e),
            }
        }
        Event::Click { x, y, buttons } => {
            if y >= h - FOOT {
                if buttons & 1 != 0 {
                    transport(x, y);
                }
                return None;
            }
            if y < HEAD {
                if buttons & 1 == 0 {
                    return None;
                }
                return match (0..5).find(|&k| hit(top_at(k, w), x, y)) {
                    // F1: the room's own help.
                    Some(0) => {
                        crate::boxwin::help();
                        None
                    }
                    Some(1) => {
                        crate::looks::keep("soundboxface", if retro() { "modern" } else { "retro" });
                        to_room(Room::Listen)
                    }
                    Some(2) => {
                        go(Room::Listen, "start");
                        Some(Event::Quit)
                    }
                    Some(3) => ask(f),
                    Some(_) => spaces(f),
                    None => None,
                };
            }
            if x < rail() {
                let k = (0..5).find(|&k| shown(k) && hit(room_at(k), x, y))?;
                return to_room(ROOMS[k]);
            }
            Some(e)
        }
        e => Some(e),
    }
}

/// F2 in Listen and Edit: the whole manual over the window.
pub fn manual() {
    let Some(f) = frame() else { return };
    let (w, h) = size();
    let t = tint();
    let col = (t.room, 0xFFFFFF, t.accent, t.ink, t.muted);
    let (top, esc) = (core::cell::Cell::new(0i64), core::cell::Cell::new(0u8));
    let show = || {
        let n = crate::manview::draw(&f.win.canvas, w, h, &gramwin::CHAPTER, top.get().max(0) as usize, col);
        top.set(n as i64);
        let _ = f.win.drawn();
    };
    show();
    wait(f, &mut |e| {
        match *e {
            Event::Wheel(by) => top.set(top.get() - by * 3),
            Event::Key(b' ') => top.set(top.get() + crate::manview::page(h) as i64),
            Event::Key(0x1B) if esc.get() == 0 => return esc.replace(1) == 9,
            Event::Key(b'[' | b'O') if esc.get() == 1 => {
                esc.set(2);
                return false;
            }
            Event::Key(b @ b'A'..=b'B') if esc.get() == 2 => {
                esc.set(0);
                top.set(top.get() + if b == b'A' { -1 } else { 1 });
            }
            Event::Key(_) | Event::Click { .. } => return true,
            _ => return false,
        }
        show();
        false
    });
    place(f);
}

/// The help button: F1 comes to the room from the desk as from the keys.
pub fn help() {
    let word = match room() {
        Room::Listen => "soundbox",
        Room::Edit => "wave",
        Room::Make => "production",
        Room::Record => "catcher",
        Room::Sounds => "soundfont",
    };
    if let Some(f) = frame() {
        crate::progdocs::draw_over(&f.win, size(), word);
        let _ = f.win.drawn();
        wait(f, &mut |e| matches!(e, Event::Key(_) | Event::Click { .. }));
        place(f);
    }
}

fn to_room(r: Room) -> Option<Event> {
    go(r, "");
    Some(Event::Quit)
}

/// Waits in the frame until `done` says so; the music goes on.
fn wait(f: &Around, done: &mut dyn FnMut(&Event) -> bool) {
    loop {
        match f.win.poll() {
            Ok(Some(Event::Quit)) | Err(_) => return,
            Ok(Some(e)) => {
                if done(&e) {
                    // The rest of a long key goes with it.
                    while let Ok(Some(_)) = f.win.poll() {}
                    return;
                }
            }
            Ok(None) => {
                deck().turn();
                neo_rt::sleep(2);
            }
        }
    }
}

/// A list that opens at `at` and waits for a choice.
pub fn choose(f: &Window, at: (i32, i32), rows: &[Txt], mut sel: usize, end: (i32, i32)) -> Option<usize> {
    const ROW: i32 = 24;
    let (c, t) = (&f.canvas, tint());
    let wide = rows.iter().map(|r| label_width(r.as_str())).max().unwrap_or(0) + 28;
    let tall = rows.len() as i32 * ROW + 8;
    let (x, y) = (at.0.min(end.0 - wide - 4).max(0), at.1.min(end.1 - tall - 4).max(0));
    let mut got = None;
    let mut esc = 0;
    let mut redraw = true;
    loop {
        if core::mem::take(&mut redraw) {
            c.tint((x + 3, y + 3, wide, tall), (200, 200, 200));
            c.rect(x, y, wide, tall, 0xFFFFFF);
            c.frame(x, y, wide, tall, t.line);
            for (k, r) in rows.iter().enumerate() {
                let ry = y + 4 + k as i32 * ROW;
                if k == sel {
                    c.rect(x + 2, ry, wide - 4, ROW, mix(t.accent, 0xFFFFFF, 3));
                }
                c.label(x + 14, ry + 4, r.as_str(), t.ink);
            }
            let _ = f.drawn();
        }
        match f.poll() {
            Ok(Some(e)) => {
                redraw = true;
                match e {
                    Event::Click { x: px, y: py, .. } => {
                        let k = (py - y - 4).div_euclid(ROW);
                        if (x..x + wide).contains(&px) && (0..rows.len() as i32).contains(&k) {
                            got = Some(k as usize);
                        }
                        return got;
                    }
                    Event::Key(0x1B) => esc = 1,
                    Event::Key(b'[' | b'O') if esc == 1 => esc = 2,
                    Event::Key(k) if esc == 2 => {
                        esc = 0;
                        match k {
                            b'A' => sel = sel.checked_sub(1).unwrap_or(rows.len() - 1),
                            b'B' => sel = (sel + 1) % rows.len().max(1),
                            _ => {}
                        }
                    }
                    Event::Key(b'\r' | b'\n') => return (sel < rows.len()).then_some(sel),
                    Event::Quit => return None,
                    _ => {}
                }
            }
            Ok(None) if esc == 1 => return got,
            Ok(None) => {
                deck().turn();
                neo_rt::sleep(2);
            }
            Err(_) => return None,
        }
    }
}

fn spaces(f: &Around) -> Option<Event> {
    let mut rows = [Txt::new(); SPACES.len()];
    for (r, s) in rows.iter_mut().zip(&SPACES) {
        r.push(say(s.name.0, s.name.1));
    }
    let now = SPACES.iter().position(|s| s.word == workspace().word).unwrap_or(0);
    let b = top_at(4, size().0);
    if let Some(k) = choose(&f.win, (b.0, HEAD), &rows, now, size()) {
        crate::looks::keep("soundboxspace", SPACES[k].word);
        crate::boxedit::space();
    }
    place(f);
    Some(Event::Look)
}

/// The transport's buttons and lines.
fn transport(x: i32, y: i32) {
    let (w, h) = size();
    let edit = room() == Room::Edit && crate::boxedit::now().is_some();
    let n = now();
    let to = |ms: u64| if edit { crate::boxedit::seek(ms) } else { deck().seek(ms) };
    match (0..5).find(|&k| hit(key_at(k, h), x, y)) {
        Some(0) if edit => to(0),
        Some(4) if edit => to(n.total),
        Some(0) => deck().step(-1),
        Some(4) => deck().step(1),
        Some(1) => to(n.at.saturating_sub(10_000)),
        Some(3) => to((n.at + 10_000).min(n.total)),
        Some(_) if edit => crate::boxedit::toggle(),
        Some(_) => play(),
        None => {}
    }
    let (l, v) = (line_at(w, h), volume_at(w, h));
    if hit((l.0 - 6, l.1 - 8, l.2 + 12, 24), x, y) && n.total > 0 {
        to(n.total * (x - l.0).clamp(0, l.2) as u64 / l.2 as u64);
    }
    if hit((v.0 - 6, v.1 - 10, v.2 + 12, 28), x, y) {
        gramwin::set_volume(((x - v.0) * 100 / v.2).clamp(0, 100) as u32);
    }
    gramwin::tell_state(&deck().player);
    foot_now();
}

/// Play or pause the music; the sound of another room is quiet first.
pub fn play() {
    crate::boxedit::quiet();
    deck().toggle();
}

// ------------------------------------------------------------- tell it

/// A thing that can be asked for: its words, more words, and the
/// `SOUNDBOX` command that does it.
struct Ask(&'static str, &'static str, &'static str, &'static str);

/// `edit …` goes to the open sound, the rest is a command of its own.
const ASKS: [Ask; 47] = [
    Ask("Pusti ili pauziraj", "Play or pause", "sviraj stani start stop", "play"),
    Ask("Sledeća pesma", "The next song", "dalje preskoci skip", "next"),
    Ask("Prethodna pesma", "The song before", "nazad previous", "prev"),
    Ask("Otvori zvuk za sečenje", "Open a sound to cut", "ucitaj fajl uredi load edit file", "edit open"),
    Ask("Sačuvaj kao WAV", "Save as a WAV", "snimi izvezi export store", "edit save"),
    Ask("Zapamti rezove (.talas)", "Keep the cuts (.talas)", "lista projekat project list", "edit keep"),
    Ask("Poništi", "Undo", "vrati nazad opozovi", "edit undo"),
    Ask("Vrati poništeno", "Redo", "ponovi again", "edit redo"),
    Ask("Iseci izabrano", "Cut what is chosen", "odseci ukloni remove", "edit cut"),
    Ask("Obriši izabrano", "Delete what is chosen", "izbaci ukloni remove", "edit delete"),
    Ask("Zadrži samo izabrano", "Keep only what is chosen", "obrezi skrati trim crop", "edit trim"),
    Ask("Nalepi", "Paste", "ubaci insert", "edit paste"),
    Ask("Izaberi sve", "Choose all", "oznaci obelezi select", "edit all"),
    Ask(
        "Najglasnije bez pucanja",
        "As loud as it goes",
        "normalise normalize normalizuj normalizacija pojacaj glasnije louder",
        "edit normalise",
    ),
    Ask("Jačina za podkast", "Loudness for a podcast", "ebu r128 lufs radio emisija", "edit podcast"),
    Ask("Pojačavanje od tišine", "Fade in", "uvod postepeno pocetak", "edit fadein"),
    Ask("Stišavanje do kraja", "Fade out", "utisaj postepeno kraj", "edit fadeout"),
    Ask("Tišina umesto izabranog", "Silence instead", "utisaj obrisi mute", "edit silence"),
    Ask("Naopačke", "Backwards", "okreni unazad reverse", "edit reverse"),
    Ask("Spoji sa drugim fajlom", "Join another file", "spoji dodaj nalepi merge join append", "edit join"),
    Ask(
        "Snimi ponovo izabrani deo",
        "Record the chosen piece again",
        "punch in ispravi presnimi preko greska",
        "edit punch",
    ),
    Ask("Obeleži ovo mesto", "Mark this place", "marker oznaka mark", "edit mark"),
    Ask(
        "Podeli na pesme po tišini",
        "Split into songs at silence",
        "kaseta ploca razdvoji album cassette record",
        "edit split",
    ),
    Ask("Spektar umesto talasa", "Spectrogram", "frekvencije slika frequencies", "edit spectrum"),
    Ask("Muzika ispod glasa", "Music under the voice", "podloga bed ducking podkast jingle", "edit bed"),
    Ask("Manje šuma trake", "Less tape hiss", "ocisti sum noise remove clean kaseta", "edit fx hiss"),
    Ask("Bez zujanja 50 Hz", "No 50 Hz hum", "ocisti brum struja hum clean", "edit fx hum"),
    Ask("Ujednačena jačina", "Even loudness", "kompresor compressor level", "edit fx even"),
    Ask("Jasniji govor", "Clearer voice", "glas dikcija speech", "edit fx voice"),
    Ask("Više basa", "More bass", "dublje niski low", "edit fx bass"),
    Ask("Odjek", "Echo", "delay", "edit fx echo"),
    Ask("Prostorija", "A room", "reverb hala dvorana hall", "edit fx room"),
    Ask("Glas robota", "A robot's voice", "zabava fun", "edit fx robot"),
    Ask("Snimi mikrofonom", "Record with a microphone", "snimanje glas record voice", "room record"),
    Ask("Napravi muziku", "Make music", "ritam bubnjevi melodija beat drums compose", "room make"),
    Ask("Zvuci sistema", "The system's sounds", "sound font zvucni klik", "room sounds"),
    Ask("Početni ekran sa receptima", "Start screen with recipes", "recepti skorasnje recent", "start"),
    Ask("Radio stanice", "Radio stations", "uzivo internet live", "radio"),
    Ask("Nađi pesmu", "Find a song", "trazi pretraga search", "find"),
    Ask("Pregledaj muziku na diskovima", "Look for music on the disks", "skeniraj biblioteka scan library", "scan"),
    Ask("Izgled: moderan", "Look: modern", "lice novo face", "face modern"),
    Ask("Izgled: retro", "Look: retro", "lice staro gramofon hifi face old", "face retro"),
    Ask("Zbijeni redovi", "Compact rows", "gustina manje density", "density compact"),
    Ask("Udobni redovi", "Comfortable rows", "gustina vece density", "density comfortable"),
    Ask("Kvalitet: pun", "Quality: full", "zvuk sound", "quality full"),
    Ask("Kvalitet: bit po bit", "Quality: bit for bit", "tacan exact", "quality exact"),
    Ask("Najjednostavniji prikaz", "The simplest workspace", "lako decje radni easy simple", "workspace simple"),
];

/// The best command for some words, for `SOUNDBOX DO` too.
fn found(words: &str, to: &mut [usize]) -> usize {
    tell::best(ASKS.len(), &mut |k| tell::score(words, &[ASKS[k].0, ASKS[k].1, ASKS[k].2]), to)
}

fn ask(f: &Around) -> Option<Event> {
    const N: usize = 8;
    let (c, t) = (&f.win.canvas, tint());
    let (w, _) = size();
    let (wide, y) = (420, HEAD);
    let x = (top_at(3, w).0 + top_at(3, w).2 - wide).max(0);
    let mut text = Txt::new();
    let (mut esc, mut lead, mut sel) = (0, 0u8, 0);
    let mut redraw = true;
    let mut rows = [0usize; N];
    let mut n = 0;
    let mut got = None;
    loop {
        if core::mem::take(&mut redraw) {
            if text.as_str().trim().is_empty() {
                rows = [3, 13, 24, 15, 32, 33, 37, 35];
                n = N;
            } else {
                n = found(text.as_str(), &mut rows);
            }
            sel = sel.min(n.saturating_sub(1));
            let tall = 40 + N as i32 * 24 + 6;
            c.rect(x, y, wide, tall, 0xFFFFFF);
            c.frame(x, y, wide, tall, t.accent);
            icon(c, "find", (x + 8, y + 8), &t);
            if text.as_str().is_empty() {
                let s = say("normalizuj, spoji, manje šuma, podeli…", "normalise, join, less hiss, split…");
                c.label(x + 38, y + 10, s, t.muted);
                c.rect(x + 35, y + 8, 2, 20, t.accent);
            } else {
                let e = c.label(x + 38, y + 10, text.as_str(), t.ink);
                c.rect(e + 1, y + 8, 2, 20, t.accent);
            }
            c.rect(x + 8, y + 34, wide - 16, 1, t.line);
            for k in 0..n {
                let ry = y + 40 + k as i32 * 24;
                if k == sel {
                    c.rect(x + 4, ry, wide - 8, 24, mix(t.accent, 0xFFFFFF, 3));
                }
                let a = &ASKS[rows[k]];
                c.label(x + 16, ry + 4, say(a.0, a.1), t.ink);
                let cw = label_width(a.3);
                c.label(x + wide - 12 - cw, ry + 4, a.3, t.muted);
            }
            if n == 0 {
                let s = say("Ništa sa tim rečima; F1 je pomoć.", "Nothing with those words; F1 is the help.");
                c.label(x + 16, y + 44, s, t.muted);
            }
            let _ = f.win.drawn();
        }
        match f.win.poll() {
            Ok(Some(e)) => {
                redraw = true;
                match e {
                    Event::Click { x: px, y: py, .. } => {
                        let k = (py - y - 40).div_euclid(24);
                        if (x..x + wide).contains(&px) && (0..n as i32).contains(&k) {
                            got = Some(rows[k as usize]);
                        }
                        break;
                    }
                    Event::Key(0x1B) => esc = 1,
                    Event::Key(b'[' | b'O') if esc == 1 => esc = 2,
                    Event::Key(k) if esc == 2 => {
                        esc = 0;
                        match k {
                            b'A' => sel = sel.saturating_sub(1),
                            b'B' => sel = (sel + 1).min(n.saturating_sub(1)),
                            _ => {}
                        }
                    }
                    Event::Key(b'\r' | b'\n') => {
                        got = (sel < n).then(|| rows[sel]);
                        break;
                    }
                    Event::Key(k) => typed(&mut text, &mut lead, k),
                    Event::Quit => return Some(Event::Quit),
                    _ => {}
                }
            }
            Ok(None) if esc == 1 => break,
            Ok(None) => {
                deck().turn();
                neo_rt::sleep(2);
            }
            Err(_) => break,
        }
    }
    place(f);
    match got {
        Some(k) => act(ASKS[k].3),
        None => Some(Event::Look),
    }
}

/// A byte typed into a field: letters of two bytes come one by one.
pub fn typed(text: &mut Txt, lead: &mut u8, b: u8) {
    match b {
        0x08 | 0x7F => {
            let t = *text;
            let mut c = t.as_str().chars();
            c.next_back();
            *text = Txt::new();
            text.push(c.as_str());
        }
        0x15 => *text = Txt::new(),
        0xC0.. => *lead = b,
        0x20.. => {
            let two = [core::mem::take(lead), b];
            let s = if two[0] != 0 { &two[..] } else { &two[1..] };
            if text.as_str().len() < 60 {
                text.push(core::str::from_utf8(s).unwrap_or(""));
            }
        }
        _ => {}
    }
}

/// Does a command while the window is open; what the room then gets.
fn act(cmd: &str) -> Option<Event> {
    let (word, rest) = cmd.split_once(' ').unwrap_or((cmd, ""));
    match word {
        "play" => play(),
        "next" => deck().step(1),
        "prev" => deck().step(-1),
        "edit" if room() == Room::Edit => crate::boxedit::ask(rest),
        "edit" => {
            go(Room::Edit, cmd);
            return Some(Event::Quit);
        }
        "room" => return to_room(Room::of(rest).unwrap_or(Room::Listen)),
        "start" | "radio" | "find" | "scan" => {
            go(Room::Listen, word);
            return Some(Event::Quit);
        }
        "face" => {
            crate::looks::keep("soundboxface", rest);
            return to_room(Room::Listen);
        }
        "density" => crate::looks::keep("soundboxdensity", rest),
        "workspace" => crate::looks::keep("soundboxspace", rest),
        "quality" => crate::hifi::choose(if rest == "exact" { crate::hifi::EXACT } else { crate::hifi::FULL }),
        _ => {}
    }
    if let Some(f) = frame() {
        place(f);
    }
    Some(Event::Look)
}

/// What Prefs knows: bits 0-1 the face (modern, retro, the look's), 2
/// compact, 3 no start screen, 4-6 the workspace.
static PREFS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(2 | 1 << 4);

/// SETENV and the start: Prefs shows the choice.
pub fn apply_env(name: &str, text: &str) {
    let t = text.trim();
    let is = |w: &str| t.eq_ignore_ascii_case(w);
    let (at, mask, v) = match name {
        "soundboxface" => (0, 3, if is("modern") { 0 } else { 2 - is("retro") as u64 }),
        "soundboxdensity" => (2, 1, is("compact") as u64),
        "soundboxstart" => (3, 1, is("off") as u64),
        "soundboxspace" => (4, 7, SPACES.iter().position(|s| is(s.word)).unwrap_or(1) as u64),
        _ => return,
    };
    let w = PREFS.load(Relaxed) & !(mask << at) | v << at;
    PREFS.store(w, Relaxed);
    neo_rt::tell_desk(neo_rt::MENU_PREFS, 28, w);
}

// ------------------------------------------------------------- Neo DOS

/// The `SOUNDBOX` words of the frame; false when `arg` is none of them.
pub fn command(shell: &mut Shell, arg: &str) -> bool {
    let (word, rest) = arg.trim().split_once(' ').map_or((arg.trim(), ""), |(a, b)| (a, b.trim()));
    let is = |list: &[&str]| list.iter().any(|w| w.eq_ignore_ascii_case(word));
    let on_off = |w: &str| match () {
        _ if ["on", "da", "uklj"].iter().any(|x| x.eq_ignore_ascii_case(w)) => Some("on"),
        _ if ["off", "ne", "isklj"].iter().any(|x| x.eq_ignore_ascii_case(w)) => Some("off"),
        _ => None,
    };
    if is(&["room", "soba"]) {
        match Room::of(rest) {
            Some(r) => open(shell, r, ""),
            None => println!("SOUNDBOX ROOM LISTEN|EDIT|MAKE|RECORD|SOUNDS"),
        }
    } else if is(&["rooms", "sobe"]) {
        match on_off(rest) {
            Some(w) => crate::looks::keep("soundboxrooms", w),
            None => println!("SOUNDBOX ROOMS ON|OFF: {}", if rooms_on() { "ON" } else { "OFF" }),
        }
    } else if is(&["size", "velicina"]) {
        let mut n = rest.split(|c: char| !c.is_ascii_digit()).filter_map(|v| v.parse::<i32>().ok());
        if let (Some(w), Some(h)) = (n.next(), n.next()) {
            let mut t = Txt::new();
            let _ = write!(t, "{} {}", w.clamp(LEAST.0, LARGEST.0), h.clamp(LEAST.1, LARGEST.1));
            crate::looks::keep("soundboxsize", t.as_str());
        } else {
            let (w, h) = wanted();
            println!("SOUNDBOX SIZE {} {} ({} x {} … {} x {})", w, h, LEAST.0, LEAST.1, LARGEST.0, LARGEST.1);
        }
    } else if is(&["density", "gustina"]) {
        let dense = ["compact", "zbijeno"].iter().any(|x| x.eq_ignore_ascii_case(rest));
        if dense || ["comfortable", "udobno"].iter().any(|x| x.eq_ignore_ascii_case(rest)) {
            crate::looks::keep("soundboxdensity", if dense { "compact" } else { "comfortable" });
        } else {
            println!("SOUNDBOX DENSITY COMFORTABLE|COMPACT: {}", if compact() { "COMPACT" } else { "COMFORTABLE" });
        }
    } else if is(&["workspace", "radni"]) {
        match SPACES.iter().find(|s| !rest.is_empty() && tell::score(rest, &[s.word, s.name.0, s.name.1]) > 0) {
            Some(s) => crate::looks::keep("soundboxspace", s.word),
            None => {
                let now = workspace().word;
                for s in &SPACES {
                    let mark = if s.word == now { "*" } else { " " };
                    println!("{} {:<9} {}", mark, s.word, tr(s.name.0, s.name.1));
                }
            }
        }
    } else if is(&["face", "lice"]) {
        let w = ["modern", "retro", "look"].iter().find(|x| x.eq_ignore_ascii_case(rest));
        match w {
            Some(w) => crate::looks::keep("soundboxface", w),
            None => println!("SOUNDBOX FACE MODERN|RETRO|LOOK: {}", if retro() { "RETRO" } else { "MODERN" }),
        }
    } else if is(&["do", "uradi"]) {
        let mut to = [0; 3];
        let n = found(rest, &mut to);
        if n == 0 {
            println!("{} {}", tr("Ne nalazim komandu za:", "No command found for:"), rest);
        }
        for &k in &to[..n] {
            println!("  {:<34} SOUNDBOX {}", tr(ASKS[k].0, ASKS[k].1).as_str(), ASKS[k].3);
        }
    } else if is(&["edit", "uredi"]) {
        open(shell, Room::Edit, rest);
    } else if is(&["start", "pocetak"]) {
        match on_off(rest) {
            Some(w) => crate::looks::keep("soundboxstart", w),
            None => open(shell, Room::Listen, "start"),
        }
    } else if is(&["find", "nadji", "nađi"]) {
        crate::boxlib::find(shell, rest);
    } else if is(&["scan", "pregledaj"]) {
        crate::boxlib::scan(shell, rest);
    } else {
        return false;
    }
    true
}

/// Opens the window in a room.
pub fn open(shell: &mut Shell, r: Room, with: &str) {
    match r {
        Room::Listen => around(shell, r, |s| gramwin::listen(s, with, None)),
        Room::Edit => around(shell, r, |s| crate::boxedit::run(s, with)),
        Room::Make => crate::production::command(shell, with),
        Room::Record => crate::catcher::command(shell, with),
        Room::Sounds => around(shell, r, |s| crate::soundedit::open(s, with)),
    }
}
