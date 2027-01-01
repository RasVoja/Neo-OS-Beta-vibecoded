//! The music library of Hi Fi Sound Box (step 1742, with the first parts of
//! 1533 and 1534): every song on `DH0:Music/`, on the sticks and in the
//! folders you add, with its title, artist, album, kind, year and cover.
//!
//! End user: open *Listen*; the songs are there, and a search finds them
//! while you type, whether you write š or s, Đ or Dj, Latin or Cyrillic.
//! Power user: `SOUNDBOX SCAN [ADD|REMOVE <folder>]`, `SOUNDBOX FIND
//! <words>`, `ENVARC:soundfolders`, the list itself in `DH0:soundlib.txt`.
//!
//! The list is made while the window has nothing else to do, a file at a
//! time; next time only new files are read.
//!
//! Inspired by: Rhythmbox (FLOSS, 2001), iTunes' library (Apple, 2001).

use crate::deck::{self, Kind};
use crate::gramwin::{format_of, handle_of, mp3_of};
use crate::production::Big;
use crate::{tr, Shell};
use core::fmt::Write;
use neo_rt::lang::Txt;
use neo_rt::println;
use neo_ui::tell;
use neo_wave::input::Source;
use neo_wave::tags::{self, Tags, Text};

/// Songs at most, and bytes of a path.
pub const MOST: usize = 6000;
const PATH: usize = 120;
const FILE: &str = "DH0:soundlib.txt";

/// One song. All zeros is an empty one, so the block needs no filling.
#[derive(Clone, Copy)]
pub struct Song {
    path: [u8; PATH],
    n: u8,
    /// Seen in this scan.
    seen: u8,
    pub track: u16,
    pub year: u16,
    size: u32,
    pub ms: u32,
    cover_len: u32,
    cover_at: u64,
    pub title: Text,
    pub artist: Text,
    pub album: Text,
    pub genre: Text,
}

impl Song {
    pub fn path(&self) -> &str {
        core::str::from_utf8(&self.path[..self.n as usize]).unwrap_or("")
    }
    /// The file's name without its folder and ending.
    fn file(&self) -> &str {
        let p = self.path();
        let p = p.rsplit(['/', ':']).next().unwrap_or(p);
        p.rsplit_once('.').map_or(p, |x| x.0)
    }
    pub fn name(&self) -> &str {
        if self.title.is_empty() {
            self.file()
        } else {
            self.title.get()
        }
    }
    pub fn folder(&self) -> &str {
        let p = self.path();
        &p[..p.rfind(['/', ':']).map_or(0, |k| k + 1)]
    }
    pub fn here(&self) -> bool {
        let vol = self.path().split(':').next().unwrap_or("");
        crate::VOLUMES.iter().any(|(n, d)| n.eq_ignore_ascii_case(vol) && crate::present(*d))
    }
}

struct At(neo_rt::Handle);
impl Source for At {
    fn read(&mut self, at: u64, buf: &mut [u8]) -> usize {
        neo_rt::read(self.0, buf, at).unwrap_or(0)
    }
}

fn old_letters(raw: &[u8], out: &mut [u8]) -> usize {
    neo_locale::charset::to_utf8(raw, out).map_or(0, |x| x.0)
}

/// Where a scan is: which place, which name of its list.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scan {
    Rest,
    At(usize, u64),
}

pub struct Lib {
    mem: Option<Big>,
    pub n: usize,
    scan: Scan,
    /// The place being looked at has songs to check.
    changed: bool,
    /// Counts up with every change, for lists made from it.
    pub stamp: u32,
    read: bool,
}
static mut LIB: Lib = Lib { mem: None, n: 0, scan: Scan::Rest, changed: false, stamp: 1, read: false };

pub fn lib() -> &'static mut Lib {
    // Safe: one window at a time, and nothing here runs beside itself.
    unsafe { &mut *core::ptr::addr_of_mut!(LIB) }
}

/// The places that are looked at: music on DH0:, the sticks, then yours.
fn place(k: usize) -> Option<Txt> {
    let mut t = Txt::new();
    if k == 0 {
        t.push("DH0:Music/");
        return Some(t);
    }
    let mut usb = crate::VOLUMES.iter().filter(|v| v.0.starts_with("USB"));
    let count = usb.clone().count();
    if k <= count {
        t.push(usb.nth(k - 1)?.0);
        t.push(":");
        return Some(t);
    }
    let own =
        crate::var_text("soundfolders").unwrap_or("").split('|').filter(|f| f.contains(':')).nth(k - count - 1)?;
    t.push(own.trim());
    Some(t)
}

impl Lib {
    pub fn songs(&self) -> &[Song] {
        match &self.mem {
            // Safe: the block holds MOST of them and zeros are a song.
            Some(b) => unsafe { core::slice::from_raw_parts(b.0.as_ptr() as *const Song, self.n) },
            None => &[],
        }
    }
    fn all(&mut self) -> &mut [Song] {
        match &mut self.mem {
            Some(b) => unsafe { core::slice::from_raw_parts_mut(b.0.as_mut_ptr() as *mut Song, MOST) },
            None => &mut [],
        }
    }

    /// The kept list, once; then a scan begins.
    pub fn open(&mut self, shell: &Shell) {
        if self.mem.is_none() {
            self.mem = Big::new(MOST * core::mem::size_of::<Song>());
        }
        if self.mem.is_some() && !core::mem::replace(&mut self.read, true) {
            self.load(shell);
        }
        if self.scan == Scan::Rest {
            self.begin();
        }
    }

    pub fn begin(&mut self) {
        for s in self.all().iter_mut() {
            s.seen = 0;
        }
        self.scan = Scan::At(0, 0);
    }
    pub fn scans(&self) -> bool {
        self.scan != Scan::Rest
    }

    fn load(&mut self, shell: &Shell) {
        let long = shell.open(FILE).map_or(0, |h| crate::close_after(h, neo_rt::file_size(h).unwrap_or(0))) as usize;
        let Some(room) = (long > 0).then(|| Big::new(long + 1)).flatten() else { return };
        let n = shell.read_all(FILE, room.0).unwrap_or(0);
        let text = core::str::from_utf8(&room.0[..n]).unwrap_or("");
        let mut count = 0;
        for l in text.lines().take(MOST) {
            let mut f = l.split('|');
            let path = f.next().unwrap_or("");
            if path.len() > PATH || !path.contains(':') {
                continue;
            }
            let mut num = || f.next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
            let s = &mut self.all()[count];
            s.path[..path.len()].copy_from_slice(path.as_bytes());
            s.n = path.len() as u8;
            (s.size, s.ms, s.track, s.year) = (num() as u32, num() as u32, num() as u16, num() as u16);
            (s.cover_at, s.cover_len) = (num(), num() as u32);
            for t in [&mut s.title, &mut s.artist, &mut s.album, &mut s.genre] {
                t.set(f.next().unwrap_or(""));
            }
            count += 1;
        }
        self.n = count;
        self.stamp += 1;
    }

    fn keep(&mut self) {
        let Some(room) = Big::new(crate::production::NAME + self.n * 440 + 16) else { return };
        let mut at = crate::production::NAME;
        for s in self.songs() {
            let mut l = Line { b: &mut room.0[at..], n: 0 };
            let _ = writeln!(
                l,
                "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                s.path(),
                s.size,
                s.ms,
                s.track,
                s.year,
                s.cover_at,
                s.cover_len,
                s.title.get(),
                s.artist.get(),
                s.album.get(),
                s.genre.get()
            );
            at += l.n;
        }
        let Some(k) = crate::VOLUMES.iter().position(|v| v.0 == "DH0") else { return };
        let name = &FILE.as_bytes()[4..];
        let from = crate::production::NAME - name.len();
        room.0[from..crate::production::NAME].copy_from_slice(name);
        let _ = neo_rt::put(crate::VOLUMES[k].1, &room.0[from..at], name.len());
    }

    /// A little of the scan: one file read, or many names passed over.
    /// True when the list changed.
    pub fn turn(&mut self) -> bool {
        let Scan::At(k, mut i) = self.scan else { return false };
        let Some(at) = place(k) else {
            self.scan = Scan::Rest;
            if core::mem::take(&mut self.changed) {
                self.keep();
            }
            return true;
        };
        let (vol, pre) = at.as_str().split_once(':').unwrap_or(("", ""));
        let dir = crate::VOLUMES.iter().find(|v| v.0.eq_ignore_ascii_case(vol)).map(|v| v.1);
        let Some(dir) = dir.filter(|d| crate::present(*d)) else {
            self.scan = Scan::At(k + 1, 0);
            return false;
        };
        let mut name = [0u8; 100];
        for _ in 0..64 {
            let Ok(n) = neo_rt::list(dir, i, &mut name) else {
                // What was not seen here is gone.
                let before = self.n;
                let mut to = 0;
                let all = self.all();
                for j in 0..before {
                    let s = all[j];
                    if s.seen != 0 || !starts(s.path(), at.as_str()) {
                        all[to] = s;
                        to += 1;
                    }
                }
                self.n = to;
                self.scan = Scan::At(k + 1, 0);
                if to != before {
                    self.changed = true;
                    self.stamp += 1;
                }
                return to != before;
            };
            i += 1;
            let f = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
            if !starts(f, pre) || deck::kind_of(f).is_none() {
                continue;
            }
            self.scan = Scan::At(k, i);
            return self.take(vol, f);
        }
        self.scan = Scan::At(k, i);
        false
    }

    /// Looks at one file; its name alone when it is known already.
    fn take(&mut self, vol: &str, f: &str) -> bool {
        let mut path = Txt::new();
        path.push(vol);
        path.push(":");
        path.push(f);
        let path = path.as_str();
        if path.len() > PATH {
            return false;
        }
        let Some(h) = handle_of(path) else { return false };
        let size = neo_rt::file_size(h).unwrap_or(0);
        let n = self.n;
        let known = self.all()[..n].iter().position(|s| s.path() == path);
        if let Some(k) = known.filter(|&k| self.songs()[k].size == size as u32) {
            let _ = neo_rt::close(h);
            self.all()[k].seen = 1;
            return false;
        }
        let t = tags::read(&mut At(h), size, old_letters);
        let ms = long(path, h);
        let _ = neo_rt::close(h);
        let k = known.unwrap_or(n);
        if k == MOST {
            return false;
        }
        let Tags { title, artist, album, genre, year, track, cover } = t;
        let c = cover.unwrap_or_default();
        let mut s = Song {
            path: [0; PATH],
            n: path.len() as u8,
            seen: 1,
            track,
            year,
            size: size as u32,
            ms,
            cover_len: c.len,
            cover_at: c.at,
            title,
            artist,
            album,
            genre,
        };
        s.path[..path.len()].copy_from_slice(path.as_bytes());
        // "Artist - Title.mp3" says it too.
        if s.title.is_empty() && s.artist.is_empty() {
            let whole = s;
            if let Some((a, b)) = whole.file().split_once(" - ") {
                s.artist.set(a.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' '));
                s.title.set(b);
            }
        }
        self.all()[k] = s;
        self.n = self.n.max(k + 1);
        self.changed = true;
        self.stamp += 1;
        true
    }
}

struct Line<'a> {
    b: &'a mut [u8],
    n: usize,
}
impl Write for Line<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let k = s.len().min(self.b.len() - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
        Ok(())
    }
}

fn starts(f: &str, pre: &str) -> bool {
    f.len() > pre.len() && f.is_char_boundary(pre.len()) && f[..pre.len()].eq_ignore_ascii_case(pre)
}

/// A song's length, without touching the decoder that plays now.
fn long(path: &str, h: neo_rt::Handle) -> u32 {
    let close = |x: neo_rt::Handle| {
        let _ = neo_rt::close(x);
    };
    match deck::kind_of(path) {
        Some(Kind::Mp3) => mp3_of(path).map_or(0, |(m, x)| {
            close(x);
            m.ms as u32
        }),
        Some(Kind::Wav) => format_of(path).map_or(0, |(f, x)| {
            close(x);
            f.ms() as u32
        }),
        Some(Kind::Flac) => tags::flac_ms(&mut At(h)) as u32,
        Some(k) => deck::look(k, h, |_, _| {}).map_or(0, |(_, i)| i.ms() as u32),
        None => 0,
    }
}

/// How well a song answers a search.
pub fn fits(s: &Song, words: &str) -> u32 {
    tell::score(words, &[s.name(), s.artist.get(), s.album.get(), s.genre.get(), s.folder()])
}

/// A text as its letters without marks, for sorting: `Đorđe` by `djordje`.
pub fn key(t: &str) -> [u8; 24] {
    let (mut k, mut n) = ([0u8; 24], 0);
    tell::words(t, &mut |w| {
        for &b in w.get().iter().chain(b" ") {
            if n < 24 {
                k[n] = b;
                n += 1;
            }
        }
    });
    k
}

// ------------------------------------------------------------- covers

/// A cover, `SIDE` x `SIDE`.
pub const SIDE: usize = 168;
const SMALL: usize = 92;
pub const SMALL_SIDE: i32 = SMALL as i32;
const SHELF: usize = 32;

/// Which song's cover stands where (the path's own number), and whether it
/// could be read.
struct Covers {
    mem: Option<Big>,
    of: [(u32, bool); SHELF + 1],
    next: usize,
    wanted: Option<(usize, bool)>,
}
static mut COVERS: Covers = Covers { mem: None, of: [(0, false); SHELF + 1], next: 0, wanted: None };

fn covers() -> &'static mut Covers {
    // Safe: as `lib`.
    unsafe { &mut *core::ptr::addr_of_mut!(COVERS) }
}

fn number(s: &Song) -> u32 {
    // Songs of one album show one picture.
    let t = if s.album.is_empty() { s.path() } else { s.album.get() };
    t.bytes().chain(s.folder().bytes()).fold(0x811C_9DC5, |h: u32, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) | 1
}

/// The cover of song `k`, small or large: its pixels, or None when there
/// is none yet (it is read in a quiet moment) or none at all.
pub fn cover(k: usize, large: bool) -> Option<&'static [u32]> {
    let (c, l) = (covers(), lib());
    let s = l.songs().get(k)?;
    let id = number(s);
    let at = if large { (c.of[SHELF].0 == id).then_some(SHELF) } else { c.of[..SHELF].iter().position(|o| o.0 == id) };
    let Some(at) = at else {
        if c.wanted.is_none() || large {
            c.wanted = Some((k, large));
        }
        return None;
    };
    let m = c.mem.as_ref().filter(|_| c.of[at].1)?;
    let (from, side) = if large { (SHELF * SMALL * SMALL, SIDE) } else { (at * SMALL * SMALL, SMALL) };
    // Safe: the block is that large and stays.
    Some(unsafe { core::slice::from_raw_parts((m.0.as_ptr() as *const u32).add(from), side * side) })
}

/// Reads one cover that was asked for; true when there is a new one.
pub fn read_cover() -> bool {
    let c = covers();
    let Some((k, large)) = c.wanted.take() else { return false };
    if c.mem.is_none() {
        c.mem = Big::new((SHELF * SMALL * SMALL + SIDE * SIDE) * 4);
    }
    let l = lib();
    let (Some(m), Some(s)) = (c.mem.as_mut(), l.songs().get(k)) else { return false };
    let (at, from, side) = if large {
        (SHELF, SHELF * SMALL * SMALL, SIDE)
    } else {
        c.next = (c.next + 1) % SHELF;
        (c.next, c.next * SMALL * SMALL, SMALL)
    };
    // Safe: as in `cover`.
    let out = unsafe { core::slice::from_raw_parts_mut((m.0.as_mut_ptr() as *mut u32).add(from), side * side) };
    c.of[at] = (number(s), picture(s, side, out).is_some());
    true
}

/// The song's own picture, or the one in its folder.
fn picture(s: &Song, side: usize, out: &mut [u32]) -> Option<()> {
    const LARGE: u32 = 12 << 20;
    if s.cover_len > 0 && s.cover_len <= LARGE {
        let h = handle_of(s.path())?;
        let b = all_of(h, s.cover_at, s.cover_len as usize);
        let _ = neo_rt::close(h);
        if let Some(b) = b {
            if shrink(&b.0[..s.cover_len as usize], side, out).is_some() {
                return Some(());
            }
        }
    }
    for name in ["cover.jpg", "folder.jpg", "cover.png", "Cover.jpg", "Folder.jpg", "front.jpg"] {
        let mut p = Txt::new();
        p.push(s.folder());
        p.push(name);
        let Some(h) = handle_of(p.as_str()) else { continue };
        let n = neo_rt::file_size(h).unwrap_or(0) as usize;
        let b = (n > 0 && n <= LARGE as usize).then(|| all_of(h, 0, n)).flatten();
        let _ = neo_rt::close(h);
        if let Some(b) = b {
            if shrink(&b.0[..n], side, out).is_some() {
                return Some(());
            }
        }
    }
    None
}

fn all_of(h: neo_rt::Handle, from: u64, n: usize) -> Option<Big> {
    let b = Big::new(n)?;
    let mut at = 0;
    while at < n {
        match neo_rt::read(h, &mut b.0[at..n], from + at as u64) {
            Ok(k) if k > 0 => at += k,
            _ => return None,
        }
    }
    Some(b)
}

/// A JPEG or PNG as a square of `side`, its middle when it is none.
fn shrink(data: &[u8], side: usize, out: &mut [u32]) -> Option<()> {
    let sums = Big::new(side * side * 16)?;
    // Safe: zeroed and large enough.
    let sums = unsafe { core::slice::from_raw_parts_mut(sums.0.as_mut_ptr() as *mut [u32; 4], side * side) };
    let mut add = |w: usize, h: usize, y: usize, row: &[u32]| {
        let m = w.min(h);
        let (x0, y0) = ((w - m) / 2, (h - m) / 2);
        if !(y0..y0 + m).contains(&y) {
            return;
        }
        // A small picture fills more than one place.
        let (a, b) = ((y - y0) * side / m, ((y - y0 + 1) * side / m).max((y - y0) * side / m + 1).min(side));
        for ty in a..b {
            for x in 0..side {
                let (p, q) = (x * m / side, ((x + 1) * m / side).max(x * m / side + 1));
                let s = &mut sums[ty * side + x];
                for &v in &row[x0 + p..x0 + q] {
                    s[0] += v >> 16 & 255;
                    s[1] += v >> 8 & 255;
                    s[2] += v & 255;
                    s[3] += 1;
                }
            }
        }
    };
    if let Ok(i) = neo_jpeg::info(data) {
        let band = crate::jpeg::band_buf(i.width)?;
        neo_jpeg::decode(data, band, |y0, rows, px| {
            for r in 0..rows {
                add(i.width, i.height, y0 + r, &px[r * i.width..(r + 1) * i.width]);
            }
        })
        .ok()?;
    } else {
        let i = neo_png::info(data).ok()?;
        let (room, row) = (Big::new(i.need(data.len()))?, Big::new(i.width * 4)?);
        let row = unsafe { core::slice::from_raw_parts_mut(row.0.as_mut_ptr() as *mut u32, i.width) };
        neo_png::decode(data, room.0, row, &mut |y, px| add(i.width, i.height, y, px)).ok()?;
    }
    for (o, s) in out.iter_mut().zip(sums.iter()) {
        let n = s[3].max(1);
        *o = (s[0] / n) << 16 | (s[1] / n) << 8 | s[2] / n;
    }
    Some(())
}

// ------------------------------------------------------------- Neo DOS

/// Finishes the scan that runs, for commands.
fn finish() {
    let l = lib();
    while l.scans() {
        l.turn();
    }
}

/// `SOUNDBOX SCAN [ADD|REMOVE <folder>]`.
pub fn scan(shell: &mut Shell, rest: &str) {
    let (word, folder) = rest.split_once(' ').map_or((rest, ""), |(a, b)| (a, b.trim()));
    let add = word.eq_ignore_ascii_case("add") || word.eq_ignore_ascii_case("dodaj");
    if add || word.eq_ignore_ascii_case("remove") || word.eq_ignore_ascii_case("skloni") {
        let mut t = Txt::new();
        for f in crate::var_text("soundfolders").unwrap_or("").split('|').filter(|f| !f.is_empty()) {
            if !f.eq_ignore_ascii_case(folder) {
                t.push(f);
                t.push("|");
            }
        }
        if add && folder.contains(':') {
            t.push(folder);
            if !folder.ends_with([':', '/']) {
                t.push("/");
            }
        }
        // ENVARC keeps 64 bytes of a setting.
        if t.as_str().len() > 64 {
            return println!(
                "{}",
                tr("Previše dugih fascikli: najviše 64 znaka.", "Too many long folders: 64 letters.")
            );
        }
        crate::looks::keep("soundfolders", t.as_str().trim_end_matches('|'));
    }
    let l = lib();
    l.open(shell);
    l.begin();
    finish();
    let mut k = 0;
    while let Some(p) = place(k) {
        let n = l.songs().iter().filter(|s| starts(s.path(), p.as_str())).count();
        if n > 0 || k == 0 {
            println!("  {:<24} {:>5}", p.as_str(), n);
        }
        k += 1;
    }
    println!("{} {}", tr("Pesama u biblioteci:", "Songs in the library:"), l.n);
}

/// `SOUNDBOX FIND <words>`.
pub fn find(shell: &mut Shell, words: &str) {
    let words = words.trim_matches('"');
    if words.is_empty() {
        return crate::boxwin::open(shell, crate::boxwin::Room::Listen, "find");
    }
    let l = lib();
    l.open(shell);
    if l.n == 0 {
        l.begin();
    }
    finish();
    let mut n = 0;
    for s in l.songs().iter().filter(|s| fits(s, words) > 0) {
        n += 1;
        if n <= 20 {
            let by = if s.artist.is_empty() { "" } else { s.artist.get() };
            println!("  {}  {}  {}", s.name(), by, s.path());
        }
    }
    println!("{} {}. SOUNDBOX <{}>", tr("Nađeno:", "Found:"), n, tr("pesma", "song"));
}
