//! The room *Listen* of Hi Fi Sound Box (steps 1742 and 1747): the library
//! with a search that answers while you type, albums as a wall of covers,
//! *Now playing* with what comes next; and the start screen with what you
//! had open and recipes for common jobs.
//!
//! End user: click a song twice, or an album; `/` starts a search.
//! Power user: `SOUNDBOX FIND`, `SOUNDBOX START ON|OFF`; your own recipes
//! are text files in `DH0:Recipes/`, a command a line, as `SOUNDBOX DO`
//! names them (`open DH0:Music/voice.wav`, `fx hiss 40`, `podcast`).
//!
//! Inspired by: Rhythmbox (FLOSS, 2001), Strawberry (FLOSS, 2018),
//! LibreOffice's Start Center (FLOSS, 2011).

use crate::boxlib::{self, lib, Song};
use crate::boxwin::{self, choose, short, soft, typed, Room};
use crate::gramwin::{self, deck};
use crate::quillwin::tr_static as say;
use crate::shellbar::{icon, mix, tint, Tint};
use crate::{tr, Shell};
use core::fmt::Write;
use neo_gfx::{label_width, Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Start,
    Songs,
    Albums,
    Artists,
    Genres,
    Folders,
    Radio,
}
const VIEWS: [(View, &str, &str); 7] = [
    (View::Start, "Početak", "Start"),
    (View::Songs, "Pesme", "Songs"),
    (View::Albums, "Albumi", "Albums"),
    (View::Artists, "Izvođači", "Artists"),
    (View::Genres, "Žanrovi", "Genres"),
    (View::Folders, "Fascikle", "Folders"),
    (View::Radio, "Radio", "Radio"),
];

/// A recipe of the start screen: its picture, its name, what it says, the
/// workspace it needs, the room and the words the room gets.
struct Recipe(
    &'static str,
    (&'static str, &'static str),
    (&'static str, &'static str),
    &'static str,
    Room,
    &'static str,
);

const RECIPES: [Recipe; 7] = [
    Recipe(
        "mic",
        ("Očisti glasovnu poruku", "Clean a voice message"),
        ("manje šuma, jasniji govor", "less hiss, a clearer voice"),
        "podcast",
        Room::Edit,
        "recipe clean",
    ),
    Recipe(
        "tape",
        ("Kaseta ili ploča na pesme", "A cassette or record into songs"),
        ("podela po tišini između njih", "split at the silence between"),
        "all",
        Room::Edit,
        "recipe split",
    ),
    Recipe(
        "bell",
        ("Napravi zvono", "Make a ringtone"),
        ("30 sekundi, sa stišavanjem", "30 seconds, with fades"),
        "all",
        Room::Edit,
        "recipe ring",
    ),
    Recipe(
        "podcast",
        ("Podkast: glas i muzika", "A podcast: voice and music"),
        ("muzika se sama stišava", "the music gives way by itself"),
        "podcast",
        Room::Edit,
        "recipe bed",
    ),
    Recipe(
        "beat",
        ("Napravi ritam", "Make a beat"),
        ("bubnjevi, bas i melodija", "drums, bass and a melody"),
        "music",
        Room::Make,
        "",
    ),
    Recipe(
        "home",
        ("Digitalizuj porodičnu kasetu", "Digitise a family tape"),
        ("snimi sa linijskog ulaza", "record from the line input"),
        "record",
        Room::Record,
        "",
    ),
    Recipe(
        "wave",
        ("Otvori zvuk za sečenje", "Open a sound to cut"),
        ("i dva sata odjednom", "two hours at once too"),
        "all",
        Room::Edit,
        "open",
    ),
];

const LIST: &str = "DH0:soundrecent.txt";
const LAST: usize = 6;

fn recent(shell: &Shell) -> ([Txt; LAST], usize) {
    let (mut l, mut n) = ([Txt::new(); LAST], 0);
    let mut b = [0u8; 1600];
    let len = shell.read_all(LIST, &mut b).unwrap_or(0);
    for f in core::str::from_utf8(&b[..len]).unwrap_or("").lines().filter(|f| !f.is_empty()).take(LAST) {
        l[n].push(f);
        n += 1;
    }
    (l, n)
}

const OWN: usize = 5;
/// The files of `DH0:Recipes/`.
fn recipes() -> ([Txt; OWN], usize) {
    let (mut l, mut n, mut i) = ([Txt::new(); OWN], 0, 0);
    let mut name = [0u8; 100];
    let Some(vol) = crate::VOLUMES.iter().find(|v| v.0 == "DH0") else { return (l, 0) };
    while let Ok(k) = neo_rt::list(vol.1, i, &mut name) {
        i += 1;
        let f = core::str::from_utf8(&name[..k.min(name.len())]).unwrap_or("");
        if k <= 60 && n < OWN && f.get(..8).is_some_and(|d| d.eq_ignore_ascii_case("recipes/")) && f.ends_with(".txt") {
            l[n].push("DH0:");
            l[n].push(f);
            n += 1;
        }
    }
    (l, n)
}

/// `file` was opened for editing: it goes on top.
pub fn opened(shell: &Shell, file: &str) {
    let (l, n) = recent(shell);
    if n > 0 && l[0].as_str() == file {
        return;
    }
    let (mut b, mut len) = ([0u8; 1600], 0);
    let old = l[..n].iter().map(|f| f.as_str()).filter(|f| !f.eq_ignore_ascii_case(file));
    for f in core::iter::once(file).chain(old).take(LAST) {
        for t in [f, "\n"] {
            if let Some(x) = b.get_mut(len..len + t.len()) {
                x.copy_from_slice(t.as_bytes());
                len += t.len();
            }
        }
    }
    shell.put_quiet(LIST, &b[..len]);
}

/// The songs of the list now, and the groups when it shows them.
struct Ui {
    view: View,
    size: (i32, i32),
    words: Txt,
    typing: bool,
    lead: u8,
    /// Only this group: its view and its name.
    only: Option<(View, Txt)>,
    n: usize,
    sel: usize,
    top: usize,
    stamp: u32,
    sort: u8,
    note: Txt,
    last: [Txt; LAST],
    last_n: usize,
    /// Your own recipes: their files.
    own: [Txt; OWN],
    own_n: usize,
    /// The row the button went down on, for a drag to the rail.
    held: Option<usize>,
    vis: bool,
}

/// What the rows are: songs by number, or the first song of each group and
/// how many it has.
static mut ROWS: [(u16, u16); boxlib::MOST] = [(0, 0); boxlib::MOST];
fn rows() -> &'static mut [(u16, u16); boxlib::MOST] {
    // Safe: one window at a time.
    unsafe { &mut *core::ptr::addr_of_mut!(ROWS) }
}

fn group(v: View, s: &Song) -> &str {
    match v {
        View::Albums => s.album.get(),
        View::Artists => s.artist.get(),
        View::Genres => s.genre.get(),
        _ => s.folder(),
    }
}

const SIDE: i32 = 200;
const TOP: i32 = 62;
fn row_tall() -> i32 {
    if boxwin::compact() {
        20
    } else {
        26
    }
}
const CELL: (i32, i32) = (108, 132);

impl Ui {
    /// The list's place.
    fn list(&self) -> (i32, i32, i32, i32) {
        (0, TOP, self.size.0 - SIDE, self.size.1 - TOP - 20)
    }
    fn wall(&self) -> bool {
        self.view == View::Albums && self.only.is_none()
    }
    fn groups(&self) -> bool {
        self.only.is_none() && matches!(self.view, View::Albums | View::Artists | View::Genres | View::Folders)
    }
    fn columns(&self) -> usize {
        (self.list().2 / CELL.0).max(1) as usize
    }
    /// How many rows (or songs of the wall) are seen at once.
    fn page(&self) -> usize {
        let (_, _, _, h) = self.list();
        if self.wall() {
            (h / CELL.1).max(1) as usize * self.columns()
        } else {
            ((h - 20) / row_tall()).max(1) as usize
        }
    }

    /// Makes the list again: what fits the words, in order.
    fn make(&mut self) {
        let l = lib();
        self.stamp = l.stamp;
        if matches!(self.view, View::Radio | View::Start) {
            self.n = if self.view == View::Radio { deck_radio() } else { RECIPES.len() + self.own_n + self.last_n };
            self.sel = self.sel.min(self.n.saturating_sub(1));
            return;
        }
        let was = rows().get(self.sel).map(|r| r.0);
        let (songs, rows) = (l.songs(), rows());
        let words = self.words;
        let words = words.as_str().trim();
        let mut n = 0;
        for (k, s) in songs.iter().enumerate() {
            let fits = words.is_empty() || boxlib::fits(s, words) > 0;
            let only = self.only.as_ref().is_none_or(|(v, g)| group(*v, s) == g.as_str());
            if fits && only {
                rows[n] = (k as u16, 1);
                n += 1;
            }
        }
        let groups = self.groups();
        let (view, sort) = (self.view, self.sort);
        let in_album = self.only.as_ref().is_some_and(|o| matches!(o.0, View::Albums | View::Folders));
        rows[..n].sort_by_cached(|r| {
            let s = &songs[r.0 as usize];
            let first = match () {
                _ if groups => group(view, s),
                _ if in_album => "",
                _ if sort == 1 => s.artist.get(),
                _ if sort == 2 => s.album.get(),
                _ => s.name(),
            };
            (boxlib::key(first), s.track, r.0)
        });
        if groups {
            let mut to = 0;
            for k in 0..n {
                let g = group(view, &songs[rows[k].0 as usize]);
                if to > 0 && group(view, &songs[rows[to - 1].0 as usize]) == g {
                    rows[to - 1].1 += 1;
                } else {
                    rows[to] = (rows[k].0, 1);
                    to += 1;
                }
            }
            n = to;
        }
        self.n = n;
        self.sel = rows[..n].iter().position(|r| Some(r.0) == was).unwrap_or(0);
        self.see();
    }

    /// The chosen row is seen.
    fn see(&mut self) {
        let page = self.page();
        let c = if self.wall() { self.columns() } else { 1 };
        if self.sel < self.top {
            self.top = self.sel / c * c;
        }
        if self.sel >= self.top + page {
            self.top = (self.sel / c * c + c).saturating_sub(page);
        }
    }

    fn go(&mut self, by: i32) {
        self.sel = (self.sel as i32 + by).clamp(0, self.n as i32 - 1).max(0) as usize;
        self.see();
    }

    fn show(&mut self, v: View) {
        self.view = v;
        self.only = None;
        (self.sel, self.top) = (0, 0);
        self.make();
    }

    fn say(&mut self, t: Txt) {
        self.note = t;
    }
}

/// Sorting a list by a key made once: the keys go into a block.
trait SortByCached {
    fn sort_by_cached(&mut self, key: impl Fn(&(u16, u16)) -> ([u8; 24], u16, u16));
}
impl SortByCached for [(u16, u16)] {
    fn sort_by_cached(&mut self, key: impl Fn(&(u16, u16)) -> ([u8; 24], u16, u16)) {
        type K = ([u8; 24], u16, u16);
        let n = self.len();
        let Some(b) = crate::production::Big::new((n + 1) * core::mem::size_of::<K>()) else { return };
        // Safe: plain numbers, and the block starts at a page.
        let keys = unsafe { core::slice::from_raw_parts_mut(b.0.as_mut_ptr() as *mut K, n) };
        for (k, r) in keys.iter_mut().zip(self.iter()) {
            *k = key(r);
        }
        keys.sort_unstable();
        for (k, r) in keys.iter().zip(self.iter_mut()) {
            r.0 = k.2;
        }
    }
}

/// The stations stand in the deck only while the radio is chosen.
fn deck_radio() -> usize {
    let d = deck();
    if d.folder.as_str() == crate::radio::PLACE {
        d.n
    } else {
        0
    }
}

// ------------------------------------------------------------- the picture

/// A cover that is not there: the record itself, in a colour of its own.
fn record(c: &Canvas, (x, y, side): (i32, i32, i32), name: &str, t: &Tint) {
    let h = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    const INKS: [u32; 8] = [0x3E6C8F, 0x8F4A3E, 0x4E7D4A, 0x7A5A94, 0xA07A2C, 0x2E7F7B, 0x8A4468, 0x555F6B];
    let ink = INKS[h as usize % 8];
    c.rect(x, y, side, side, mix(ink, 0xFFFFFF, 5));
    let (m, r) = (side / 2, side * 2 / 5);
    c.disc(x + m, y + m, r, 0x1E1E1E);
    for k in 1..5 {
        c.ring(x + m, y + m, r - k * r / 8, 0x343434);
    }
    c.disc(x + m, y + m, r / 3, ink);
    c.disc(x + m, y + m, 2, t.room);
}

fn cover(c: &Canvas, at: (i32, i32, i32), k: Option<usize>, name: &str, t: &Tint) {
    let large = at.2 as usize == boxlib::SIDE;
    match k.and_then(|k| boxlib::cover(k, large)) {
        Some(px) => {
            for (row, line) in px.chunks_exact(at.2 as usize).enumerate() {
                for (x, &v) in line.iter().enumerate() {
                    c.put(at.0 + x as i32, at.1 + row as i32, v);
                }
            }
        }
        None => record(c, at, name, t),
    }
    c.frame(at.0, at.1, at.2, at.2, t.line);
}

/// The song of the library that plays.
fn playing() -> Option<usize> {
    let d = deck();
    let p = d.now()?;
    lib().songs().iter().position(|s| s.path() == p.path())
}

fn minutes(ms: u64) -> Txt {
    let mut t = Txt::new();
    if ms > 0 {
        let _ = write!(t, "{}:{:02}", ms / 60_000, ms / 1000 % 60);
    }
    t
}

fn chip(k: usize) -> (i32, i32, i32, i32) {
    let wide = |j: usize| label_width(say(VIEWS[j].1, VIEWS[j].2)) + 18;
    (6 + (0..k).map(|j| wide(j) + 2).sum::<i32>(), 34, wide(k), 24)
}
const FIND: (i32, i32, i32, i32) = (6, 6, 236, 24);

fn draw(c: &Canvas, u: &Ui) {
    let t = tint();
    let (w, h) = u.size;
    c.rect(0, 0, w, h, t.room);
    // The search and the views.
    soft(c, FIND, 0xFFFFFF);
    if u.typing {
        c.frame(FIND.0, FIND.1, FIND.2, FIND.3, t.accent);
    }
    icon(c, "find", (FIND.0 + 3, FIND.1 + 2), &t);
    let words = u.words.as_str();
    if words.is_empty() && !u.typing {
        c.label(FIND.0 + 28, FIND.1 + 4, say("Nađi pesmu, izvođača, album", "Find a song, artist, album"), t.muted);
    } else {
        let e = c.label(FIND.0 + 28, FIND.1 + 4, words, t.ink);
        if u.typing {
            c.rect(e + 1, FIND.1 + 4, 2, 16, t.accent);
        }
    }
    let mut info = Txt::new();
    let _ = write!(info, "{} {}", lib().n, tr("pesama", "songs").as_str());
    if lib().scans() {
        info.push(say(" · pregledam…", " · looking…"));
    }
    c.label(FIND.0 + FIND.2 + 14, FIND.1 + 4, info.as_str(), t.muted);
    for (k, v) in VIEWS.iter().enumerate() {
        let b = chip(k);
        let on = v.0 == u.view;
        if on {
            soft(c, b, mix(t.accent, t.room, 4));
        }
        c.label(b.0 + 9, b.1 + 4, say(v.1, v.2), if on { t.accent } else { t.ink });
    }
    match u.view {
        View::Start => start(c, u, &t),
        _ if u.wall() => wall(c, u, &t),
        _ => list(c, u, &t),
    }
    now_playing(c, u, &t);
    c.rect(0, h - 20, w - SIDE, 20, t.room);
    c.label(8, h - 18, short(u.note.as_str(), w - SIDE - 16).as_str(), t.muted);
}

fn list(c: &Canvas, u: &Ui, t: &Tint) {
    let (x, y, w, h) = u.list();
    let (tall, l) = (row_tall(), lib());
    let pad = (tall - 16) / 2;
    c.rect(x, y, w, h, 0xFFFFFF);
    let at = playing();
    let radio = u.view == View::Radio;
    let (a, b) = (x + 34, w - 34 - 52);
    let (c2, c3) = (a + b * 45 / 100, a + b * 72 / 100);
    c.rect(x, y, w, 20, t.row);
    let head = |px, sr, en, on: bool| c.label(px, y + 2, say(sr, en), if on { t.accent } else { t.muted });
    if let Some((_, g)) = &u.only {
        let e = c.label(x + 8, y + 2, "‹ ", t.accent);
        c.label(e, y + 2, short(g.as_str(), w - 60).as_str(), t.accent);
    } else if u.groups() {
        head(a, "Ime", "Name", true);
        head(x + w - 60, "Pesama", "Songs", false);
    } else {
        head(a, "Pesma", "Song", u.sort == 0 && !radio);
        if !radio {
            head(c2, "Izvođač", "Artist", u.sort == 1);
            head(c3, "Album", "Album", u.sort == 2);
        }
    }
    if u.n == 0 {
        let (one, two) = if radio {
            (
                say("Još nema stanica.", "No stations yet."),
                say("R traži srpske stanice na mreži.", "R looks for stations on the net."),
            )
        } else if !u.words.as_str().is_empty() {
            (
                say("Ništa sa tim rečima.", "Nothing with those words."),
                say("Esc briše pretragu.", "Esc clears the search."),
            )
        } else {
            (
                say("Još nema muzike.", "No music yet."),
                say("Stavi je u DH0:Music/ ili na stik.", "Put it in DH0:Music/ or on a stick."),
            )
        };
        c.label(a, y + 50, one, t.ink);
        c.label(a, y + 72, two, t.muted);
    }
    for k in u.top..u.n.min(u.top + u.page()) {
        let ry = y + 20 + (k - u.top) as i32 * tall;
        if k == u.sel {
            c.rect(x, ry, w, tall, mix(t.accent, 0xFFFFFF, 3));
        } else if k % 2 == 1 {
            c.rect(x, ry, w, tall, 0xF7F7F5);
        }
        if radio {
            let s = &deck().list[k];
            if deck().index == Some(k) {
                icon(c, "play", (x + 8, ry + pad - 2), t);
            }
            c.label(a, ry + pad, short(s.name(), b).as_str(), t.ink);
            continue;
        }
        let (i, count) = rows()[k];
        let s = &l.songs()[i as usize];
        if u.groups() {
            let g = group(u.view, s);
            let g = if g.is_empty() { say("(bez imena)", "(no name)") } else { g };
            c.label(a, ry + pad, short(g, b - 10).as_str(), t.ink);
            let mut n = Txt::new();
            let _ = write!(n, "{}", count);
            c.label(x + w - 14 - label_width(n.as_str()), ry + pad, n.as_str(), t.muted);
            continue;
        }
        if at == Some(i as usize) {
            icon(c, "play", (x + 8, ry + pad - 2), t);
        }
        let ink = if s.here() { t.ink } else { t.muted };
        c.label(a, ry + pad, short(s.name(), c2 - a - 8).as_str(), ink);
        c.label(c2, ry + pad, short(s.artist.get(), c3 - c2 - 8).as_str(), t.muted);
        c.label(c3, ry + pad, short(s.album.get(), a + b - c3 - 8).as_str(), t.muted);
        let m = minutes(s.ms as u64);
        c.label(x + w - 12 - label_width(m.as_str()), ry + pad, m.as_str(), t.muted);
    }
    slider(c, u, t);
}

/// Where the seen part of the list is.
fn slider(c: &Canvas, u: &Ui, t: &Tint) {
    let (x, y, w, h) = u.list();
    let page = u.page();
    if u.n > page {
        let (h, y) = (h - 20, y + 20);
        let tall = (h as usize * page / u.n).max(16) as i32;
        let at = (h - tall) * u.top as i32 / (u.n - page).max(1) as i32;
        c.rect(x + w - 5, y + at.min(h - tall), 4, tall, t.line);
    }
}

fn wall(c: &Canvas, u: &Ui, t: &Tint) {
    let (x, y, w, h) = u.list();
    c.rect(x, y, w, h, 0xFFFFFF);
    let (cols, l) = (u.columns(), lib());
    c.set_clip((x, y, w, h));
    for k in u.top..u.n.min(u.top + u.page() + cols) {
        let j = k - u.top;
        let (px, py) = (x + (j % cols) as i32 * CELL.0 + 8, y + (j / cols) as i32 * CELL.1 + 6);
        let i = rows()[k].0 as usize;
        let s = &l.songs()[i];
        if k == u.sel {
            soft(c, (px - 5, py - 4, CELL.0 - 6, CELL.1 - 2), mix(t.accent, 0xFFFFFF, 4));
        }
        let name = if s.album.is_empty() { say("(bez albuma)", "(no album)") } else { s.album.get() };
        cover(c, (px, py, boxlib::SMALL_SIDE), Some(i), name, t);
        c.label(px, py + 94, short(name, 92).as_str(), t.ink);
        c.label(px, py + 109, short(s.artist.get(), 92).as_str(), t.muted);
    }
    c.clear_clip();
    if u.n == 0 {
        c.label(x + 34, y + 50, say("Još nema albuma.", "No albums yet."), t.muted);
    }
    slider(c, u, t);
}

/// *Now playing*: the cover (or what is heard, with V), then what follows.
fn now_playing(c: &Canvas, u: &Ui, t: &Tint) {
    let (w, h) = u.size;
    let x = w - SIDE;
    c.rect(x, 0, SIDE, h, t.row);
    c.rect(x, 0, 1, h, t.line);
    let d = deck();
    let s = playing();
    let name = d.now().map_or("", |p| p.name());
    let (px, side) = (x + 16, boxlib::SIDE as i32);
    if u.vis && d.player.playing {
        c.rect(px, 12, side, side, 0x14181C);
        let b = gramwin::bands(crate::hifi::heard(d.player.at()));
        for (k, v) in b.iter().enumerate() {
            let tall = *v as i32 * (side - 16) / 100;
            c.rect(px + 5 + k as i32 * 10, 12 + side - 6 - tall, 8, tall + 1, mix(t.accent, 0xFFFFFF, 11));
        }
    } else if let Some(k) = s {
        let l = lib();
        let album = l.songs()[k].album.get();
        cover(c, (px, 12, side), Some(k), if album.is_empty() { name } else { album }, t);
    } else {
        cover(c, (px, 12, side), None, name, t);
    }
    let y = side + 18;
    if name.is_empty() {
        c.label(px, y, say("Izaberi pesmu", "Choose a song"), t.muted);
        return;
    }
    c.label(px, y, short(name, side).as_str(), t.ink);
    if let Some(s) = s.map(|k| &lib().songs()[k]) {
        c.label(px, y + 16, short(s.artist.get(), side).as_str(), t.muted);
        let mut a = Txt::new();
        a.push(s.album.get());
        if s.year > 0 {
            let _ = write!(a, "{}{}", if s.album.is_empty() { "" } else { ", " }, s.year);
        }
        c.label(px, y + 32, short(a.as_str(), side).as_str(), t.muted);
    }
    let y = y + 54;
    c.rect(px, y, side, 1, t.line);
    c.label(px, y + 5, say("Sledi", "Next"), t.accent);
    let from = d.index.unwrap_or(0) + 1;
    for (j, p) in d.list[..d.n].iter().skip(from).take(((h - y - 30) / 18).max(0) as usize).enumerate() {
        c.label(px, y + 24 + j as i32 * 18, short(p.name(), side).as_str(), t.ink);
    }
}

/// The start screen's places: the recipes two in a row, then the recent.
fn place(u: &Ui, k: usize) -> (i32, i32, i32, i32) {
    let (x, y, w, _) = u.list();
    let cols = if w >= 700 { 3 } else { 2 };
    let wide = (w - 16) / cols;
    let k = k as i32;
    let n = (RECIPES.len() + u.own_n) as i32;
    if k < n {
        return (x + 8 + k % cols * wide, y + 4 + k / cols * 50, wide - 6, 45);
    }
    let under = y + 4 + (n + cols - 1) / cols * 50 + 20;
    let j = k - n;
    (x + 8 + j % cols * wide, under + j / cols * 24, wide - 6, 22)
}

fn start(c: &Canvas, u: &Ui, t: &Tint) {
    for (k, r) in RECIPES.iter().enumerate() {
        let b = place(u, k);
        soft(c, b, if k == u.sel { mix(t.accent, 0xFFFFFF, 3) } else { 0xFFFFFF });
        icon(c, r.0, (b.0 + 8, b.1 + 12), t);
        c.label(b.0 + 36, b.1 + 5, short(say(r.1 .0, r.1 .1), b.2 - 42).as_str(), t.ink);
        c.label(b.0 + 36, b.1 + 23, short(say(r.2 .0, r.2 .1), b.2 - 42).as_str(), t.muted);
    }
    let n = RECIPES.len() + u.own_n;
    for (j, f) in u.own[..u.own_n].iter().enumerate() {
        let k = RECIPES.len() + j;
        let b = place(u, k);
        soft(c, b, if k == u.sel { mix(t.accent, 0xFFFFFF, 3) } else { 0xFFFFFF });
        icon(c, "chains", (b.0 + 8, b.1 + 12), t);
        let name = f.as_str().rsplit('/').next().unwrap_or("").trim_end_matches(".txt");
        c.label(b.0 + 36, b.1 + 5, short(name, b.2 - 42).as_str(), t.ink);
        c.label(b.0 + 36, b.1 + 23, say("tvoj recept", "your own recipe"), t.muted);
    }
    if u.last_n > 0 {
        let b = place(u, n);
        c.label(b.0, b.1 - 18, say("Skorašnje", "Recent"), t.accent);
    }
    for (j, f) in u.last[..u.last_n].iter().enumerate() {
        let k = n + j;
        let b = place(u, k);
        if k == u.sel {
            soft(c, b, mix(t.accent, 0xFFFFFF, 3));
        }
        icon(c, "wave", (b.0 + 2, b.1 + 1), t);
        let name = f.as_str().rsplit(['/', ':']).next().unwrap_or("");
        c.label(b.0 + 28, b.1 + 3, short(name, b.2 - 32).as_str(), t.ink);
    }
}

// ------------------------------------------------------------- what is done

/// Plays from the chosen row on, or opens the group.
fn enter(u: &mut Ui) -> bool {
    match u.view {
        View::Start => {
            if let Some(r) = RECIPES.get(u.sel) {
                crate::looks::keep("soundboxspace", r.3);
                boxwin::go(r.4, r.5);
            } else if let Some(f) = u.own[..u.own_n].get(u.sel - RECIPES.len()) {
                let mut t = Txt::new();
                t.push("recipe file ");
                t.push(f.as_str());
                boxwin::go(Room::Edit, t.as_str());
            } else if let Some(f) = u.last[..u.last_n].get(u.sel - RECIPES.len() - u.own_n) {
                let mut t = Txt::new();
                t.push("open ");
                t.push(f.as_str());
                boxwin::go(Room::Edit, t.as_str());
            }
            return true;
        }
        View::Radio => {
            crate::boxedit::quiet();
            let d = deck();
            d.start(u.sel, 0);
            if let Some(why) = d.player.why() {
                u.say(why);
            }
            return false;
        }
        _ => {}
    }
    if u.sel >= u.n {
        return false;
    }
    let l = lib();
    let s = &l.songs()[rows()[u.sel].0 as usize];
    if u.groups() {
        let mut g = Txt::new();
        g.push(group(u.view, s));
        u.only = Some((u.view, g));
        (u.sel, u.top) = (0, 0);
        u.make();
        return false;
    }
    if !s.here() {
        u.say(tr("Disk sa tom pesmom nije ovde.", "The disk with that song is not here."));
        return false;
    }
    crate::boxedit::quiet();
    gramwin::row_of(rows()[u.sel..u.n].iter().map(|r| &l.songs()[r.0 as usize]));
    if !deck().start(0, 0) {
        u.say(tr("Ovu pesmu ne mogu da pročitam.", "This track cannot be read."));
    } else {
        u.note = Txt::new();
    }
    false
}

/// The song chosen, for another room (also a drag over the rail).
fn to_edit(u: &Ui) -> bool {
    if u.groups() || u.sel >= u.n || matches!(u.view, View::Radio | View::Start) {
        return false;
    }
    let mut t = Txt::new();
    t.push("open ");
    t.push(lib().songs()[rows()[u.sel].0 as usize].path());
    boxwin::go(Room::Edit, t.as_str());
    true
}

const MENU: [(&str, &str); 6] = [
    ("Pusti odavde", "Play from here"),
    ("Uredi ovaj zvuk", "Edit this sound"),
    ("Samo ovaj izvođač", "Only this artist"),
    ("Samo ovaj album", "Only this album"),
    ("Omot ili spektar (V)", "Cover or spectrum (V)"),
    ("Pregledaj diskove ponovo", "Look at the disks again"),
];

pub fn run(shell: &mut Shell, arg: &str, first: Option<(Option<&str>, usize)>) {
    let word = arg.trim();
    let own = matches!(word, "start" | "find" | "scan");
    // The library shows all; the deck gets what was asked for.
    let asked = if own { "" } else { word };
    let goes = deck().index.is_some() && asked.is_empty() && first.is_none();
    let mut l = None;
    if !goes {
        l = gramwin::load(shell, asked, first);
        if l.is_none() {
            return;
        }
    }
    let size = boxwin::inner();
    let Ok(win) = Window::open_sized("SoundBox", size.0, size.1, 1920, 1056) else { return };
    win.want_release();
    gramwin::opened_line();
    lib().open(shell);
    let (last, last_n) = recent(shell);
    let (mine, mine_n) = recipes();
    let radio = deck().folder.as_str() == crate::radio::PLACE;
    let wants = crate::var_text("soundboxstart").is_none_or(|t| !t.trim().eq_ignore_ascii_case("off"));
    let view = match () {
        _ if word == "start" => View::Start,
        _ if radio => View::Radio,
        _ if own || !asked.is_empty() || first.is_some() || goes => View::Songs,
        _ if wants => View::Start,
        _ => View::Songs,
    };
    let mut u = Ui {
        view,
        size,
        words: Txt::new(),
        typing: word == "find",
        lead: 0,
        only: None,
        n: 0,
        sel: 0,
        top: 0,
        stamp: 0,
        sort: 0,
        note: tr("Enter pušta, E uređuje, / traži, F1 pomoć.", "Enter plays, E edits, / searches, F1 help."),
        last,
        last_n,
        own: mine,
        own_n: mine_n,
        held: None,
        vis: false,
    };
    // A folder that was asked for is shown alone.
    if !asked.is_empty() && !radio && crate::deck::kind_of(asked).is_none() {
        u.only = Some((View::Folders, deck().folder));
    }
    if word == "scan" {
        lib().begin();
    }
    u.make();
    if let Some(l) = l {
        if l.begin {
            deck().start(l.chosen, 0);
            if let Some(why) = deck().player.why() {
                u.say(why);
            }
        } else if l.resume > 0 && deck().n > l.chosen {
            // The kept place waits in the transport.
            let d = deck();
            d.index = Some(l.chosen);
            d.player.base = l.resume;
        }
    }
    let mut ctx = crate::ctxrun::Ctx::new();
    let (mut esc, mut redraw, mut drawn) = (0u8, true, 0u64);
    let mut shown = (None, false);
    'run: loop {
        while let Some(e) = ctx.next(&win) {
            redraw = true;
            match e {
                Event::Quit => break 'run,
                Event::Resize(w, h) => {
                    u.size = (w, h);
                    u.see();
                }
                Event::Wheel(by) => {
                    let c = if u.wall() { u.columns() as i64 } else { 3 };
                    let most = u.n.saturating_sub(u.page()) as i64;
                    u.top = (u.top as i64 - by.signum() * c).clamp(0, most) as usize;
                }
                // A song dragged over the rail opens in Edit.
                Event::Release { x, .. } => {
                    if u.held.take().is_some_and(|k| k == u.sel) && x < 0 && to_edit(&u) {
                        break 'run;
                    }
                }
                Event::Click { x, y, buttons } => {
                    u.held = None;
                    let right = buttons & 2 != 0;
                    u.typing = false;
                    if (FIND.0..FIND.0 + FIND.2).contains(&x) && (FIND.1..FIND.1 + FIND.3).contains(&y) {
                        u.typing = true;
                        if u.view == View::Start || u.view == View::Radio {
                            u.show(View::Songs);
                        }
                        continue;
                    }
                    if let Some(k) = (0..VIEWS.len()).find(|&k| {
                        let b = chip(k);
                        (b.0..b.0 + b.2).contains(&x) && (b.1..b.1 + b.3).contains(&y)
                    }) {
                        if VIEWS[k].0 == View::Radio && deck().folder.as_str() != crate::radio::PLACE {
                            crate::radio::first_time(shell);
                            gramwin::row_of_radio(shell);
                        }
                        u.show(VIEWS[k].0);
                        continue;
                    }
                    if x >= u.size.0 - SIDE {
                        if y < boxlib::SIDE as i32 + 12 {
                            u.vis = !u.vis;
                        } else if y > boxlib::SIDE as i32 + 96 {
                            let k = deck().index.unwrap_or(0) + 1 + ((y - boxlib::SIDE as i32 - 96) / 18) as usize;
                            deck().start(k, 0);
                        }
                        continue;
                    }
                    let Some(k) = at(&u, x, y) else {
                        let (_, ly, w, _) = u.list();
                        if (ly..ly + 20).contains(&y) && u.only.is_some() {
                            let v = u.view;
                            u.show(v);
                        } else if (ly..ly + 20).contains(&y) && u.view == View::Songs {
                            u.sort = ((x - 34) * 100 / (w - 86).max(1)).clamp(0, 99) as u8 / 45;
                            u.sort = if (x - 34) * 100 / (w - 86).max(1) >= 72 { 2 } else { u.sort.min(1) };
                            u.make();
                        }
                        continue;
                    };
                    let again = k == u.sel;
                    u.sel = k;
                    u.held = (!right).then_some(k);
                    if right && !matches!(u.view, View::Start | View::Radio) {
                        let mut r = [Txt::new(); MENU.len()];
                        for (r, m) in r.iter_mut().zip(&MENU) {
                            r.push(say(m.0, m.1));
                        }
                        draw(&win.canvas, &u);
                        let got = choose(&win, (x, y), &r, 0, u.size);
                        let s = lib().songs()[rows()[k].0 as usize];
                        let only = |u: &mut Ui, v: View| {
                            let mut g = Txt::new();
                            g.push(group(v, &s));
                            u.view = v;
                            u.only = Some((v, g));
                            u.sel = 0;
                            u.make();
                        };
                        match got {
                            Some(0) if enter(&mut u) => break 'run,
                            Some(1) if to_edit(&u) => break 'run,
                            Some(2) => only(&mut u, View::Artists),
                            Some(3) => only(&mut u, View::Albums),
                            Some(4) => u.vis = !u.vis,
                            Some(5) => lib().begin(),
                            _ => {}
                        }
                    } else if (again || u.view == View::Start || u.view == View::Radio || u.groups())
                        && buttons & 1 != 0
                        && enter(&mut u)
                    {
                        break 'run;
                    }
                }
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[' | b'O') if esc == 1 => esc = 2,
                Event::Key(b'0'..=b'9' | b';') if esc == 2 => {}
                Event::Key(b) if esc == 2 => {
                    esc = 0;
                    let c = if u.wall() || u.view == View::Start && u.sel < RECIPES.len() + u.own_n {
                        if u.wall() {
                            u.columns() as i32
                        } else {
                            2
                        }
                    } else {
                        1
                    };
                    match b {
                        // F1, F2.
                        b'P' => boxwin::help(),
                        b'Q' => boxwin::manual(),
                        b'A' => u.go(-c),
                        b'B' => u.go(c),
                        b'C' | b'D' if c > 1 => u.go(if b == b'C' { 1 } else { -1 }),
                        b'C' | b'D' => {
                            let at = deck().player.at();
                            deck().seek(if b == b'C' { at + 5000 } else { at.saturating_sub(5000) });
                        }
                        b'H' => u.go(-(u.n as i32)),
                        b'F' => u.go(u.n as i32),
                        _ => {}
                    }
                }
                Event::Key(b'\r' | b'\n') => {
                    u.typing = false;
                    if enter(&mut u) {
                        break 'run;
                    }
                }
                Event::Key(b) if u.typing => {
                    if u.view == View::Start || u.view == View::Radio {
                        u.view = View::Songs;
                    }
                    u.only = None;
                    typed(&mut u.words, &mut u.lead, b);
                    u.sel = 0;
                    u.top = 0;
                    u.make();
                    u.sel = 0;
                }
                Event::Key(0x08 | 0x7F) if u.only.is_some() => {
                    let v = u.view;
                    u.show(v);
                }
                Event::Key(b) => match b.to_ascii_lowercase() {
                    b'/' | 0x06 => u.typing = true,
                    b' ' => boxwin::play(),
                    b'n' => deck().step(1),
                    b'p' => deck().step(-1),
                    b's' => deck().stop(),
                    b'v' => u.vis = !u.vis,
                    b'e' if to_edit(&u) => break 'run,
                    b'+' | b'=' => gramwin::set_volume(gramwin::volume() + 5),
                    b'-' => gramwin::set_volume(gramwin::volume().saturating_sub(5)),
                    b'q' => {
                        let q = (crate::hifi::quality() + 1) % 3;
                        crate::hifi::choose(q);
                        u.say(crate::hifi::name(q));
                    }
                    b'm' => gramwin::mini("toggle"),
                    b'r' => {
                        if u.view == View::Radio {
                            crate::radio::again(shell);
                        } else {
                            crate::radio::first_time(shell);
                        }
                        gramwin::row_of_radio(shell);
                        u.show(View::Radio);
                    }
                    b'k' => {
                        crate::looks::keep("soundboxface", "retro");
                        boxwin::go(Room::Listen, "");
                        break 'run;
                    }
                    b'o' => u.show(View::Folders),
                    b'1'..=b'7' => u.show(VIEWS[(b - b'1') as usize].0),
                    _ => {}
                },
                _ => {}
            }
        }
        if esc == 1 {
            esc = 0;
            redraw = true;
            if u.typing || !u.words.as_str().is_empty() {
                u.typing = false;
                u.words = Txt::new();
                u.make();
            } else if u.only.is_some() {
                let v = u.view;
                u.show(v);
            } else {
                break 'run;
            }
        }
        // One quiet thing at a time: a file of the library or a cover.
        if lib().turn() || lib().stamp != u.stamp && !lib().scans() {
            let t = gramwin::now_ms();
            if t >= drawn + 400 || !lib().scans() {
                u.make();
                redraw = true;
            }
        } else if boxlib::read_cover() {
            redraw = true;
        }
        let d = deck();
        if let Some(r) = d.player.station() {
            if r.as_str() != u.note.as_str() && !r.as_str().is_empty() {
                u.say(r);
                redraw = true;
            }
        }
        let now = (d.index, d.player.playing);
        let t = gramwin::now_ms();
        if now != shown || u.vis && d.player.playing && t >= drawn + 60 {
            shown = now;
            redraw = true;
        }
        if core::mem::take(&mut redraw) {
            drawn = t;
            draw(&win.canvas, &u);
            let _ = win.drawn();
        }
        neo_rt::sleep(if d.player.playing { 4 } else { 2 });
    }
    let idx = deck().index.unwrap_or(0);
    let _ = win.close();
    gramwin::leave(idx);
    if lib().scans() {
        println!("{}", tr("Biblioteka nastavlja sledeći put.", "The library goes on next time."));
    }
}

/// The row under the pointer.
fn at(u: &Ui, x: i32, y: i32) -> Option<usize> {
    if u.view == View::Start {
        return (0..u.n).find(|&k| {
            let b = place(u, k);
            (b.0..b.0 + b.2).contains(&x) && (b.1..b.1 + b.3).contains(&y)
        });
    }
    let (lx, ly, w, h) = u.list();
    if !(lx..lx + w).contains(&x) || !(ly..ly + h).contains(&y) {
        return None;
    }
    let k = if u.wall() {
        let c = (x - lx) / CELL.0;
        if c >= u.columns() as i32 {
            return None;
        }
        u.top + (y - ly) as usize / CELL.1 as usize * u.columns() + c as usize
    } else {
        if y < ly + 20 {
            return None;
        }
        u.top + ((y - ly - 20) / row_tall()) as usize
    };
    (k < u.n).then_some(k)
}
