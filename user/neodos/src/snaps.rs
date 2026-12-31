//! `SNAPS`, the camera's program (steps 740 and 742, first parts): photos,
//! short films, stop motion, time-lapse and a sheet of a notebook made
//! straight, from a USB webcam (step 738).
//!
//! - `SNAPS` (SR `SNIMKE`): the window; `SNAPS PHOTO | FILM | STOPMOTION |
//!   LAPSE | NOTEBOOK` opens it in that mode.
//! - `SNAPS TAKE [<name>]` (SR `SLIKAJ`), `SNAPS FILM <seconds>`, `SNAPS
//!   LAPSE <every s> <pictures>`, `SNAPS SCAN [<name>]` (SR `LIST`): the
//!   same without the window; `SNAPS LIST` (SR `SPISAK`) what there is.
//!
//! Everything is kept in `DH0:Documents/Snaps/` and goes nowhere else:
//! photos and sheets as JPEG, films as AVI with JPEG pictures and no
//! sound. The camera runs only while the window shows it live, and only
//! once you allow it (`ENVARC:camera`).
//!
//! Inspired by: Photo Booth (Apple, 2005), Cheese (GNOME, 2007); stop
//! motion after Dragonframe (2007) and iStopMotion (Boinx, 2005); the
//! School album frame after the class albums of our schools.

use crate::gramwin::now_ms;
use crate::lens::{self, Mode};
use crate::production::{exists, no_disk, write, Big, NAME};
use crate::{tr, Shell, Txt, VOLUMES};
use core::fmt::Write;
use neo_gfx::{Canvas, Rect};
use neo_rt::println;
use neo_snaps::{avi, paper};

pub(crate) const FOLDER: &str = "DH0:Documents/Snaps/";
/// A film's file, at most (a file on DH0: holds 16 MB).
const FILM: usize = 15 << 20;
/// A film ends by itself after this long.
const LONGEST: u64 = 60_000;
pub(crate) const EVERY: [u16; 7] = [1, 2, 5, 10, 30, 60, 300];
pub(crate) const RATES: [u8; 5] = [5, 8, 12, 15, 24];
const HEIGHTS: [usize; 4] = [480, 720, 1080, 9999];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Photo,
    Film,
    Stop,
    Lapse,
    Sheet,
}

pub(crate) const KINDS: [Kind; 5] = [Kind::Photo, Kind::Film, Kind::Stop, Kind::Lapse, Kind::Sheet];

/// ENVARC:snaps: what is remembered from one time to the next.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Opts {
    pub mirror: bool,
    /// The self-timer: 0, 3 or 10 seconds.
    pub timer: u8,
    /// The School album page around a photo.
    pub album: bool,
    /// The previous picture seen through the live one.
    pub ghost: bool,
    /// The sheet's shadows taken out.
    pub white: bool,
    /// Into `HEIGHTS`, `EVERY` and `RATES`.
    pub size: usize,
    pub every: usize,
    pub rate: usize,
}

impl Opts {
    fn read() -> Opts {
        let mut w = crate::var_text("snaps").unwrap_or("").split_whitespace();
        let mut next = |or: usize, most: usize| w.next().and_then(|n| n.parse().ok()).unwrap_or(or).min(most);
        Opts {
            mirror: next(0, 1) == 1,
            timer: next(0, 10) as u8,
            album: next(0, 1) == 1,
            ghost: next(1, 1) == 1,
            white: next(1, 1) == 1,
            size: next(1, HEIGHTS.len() - 1),
            every: next(2, EVERY.len() - 1),
            rate: next(2, RATES.len() - 1),
        }
    }

    fn save(&self) {
        let mut t = Txt::new();
        let b = |x: bool| x as u8;
        let _ = write!(
            t,
            "save snaps {} {} {} {} {} {} {} {}",
            b(self.mirror),
            self.timer,
            b(self.album),
            b(self.ghost),
            b(self.white),
            self.size,
            self.every,
            self.rate
        );
        crate::setenv(t.as_str());
    }
}

/// A block's bytes as pixels.
pub(crate) fn px(b: &mut Big) -> &mut [u32] {
    // Whole pages from the kernel, aligned for pixels; any bits are a pixel.
    unsafe { core::slice::from_raw_parts_mut(b.0.as_mut_ptr() as *mut u32, b.0.len() / 4) }
}

/// A picture in memory.
pub(crate) struct Pic {
    pub mem: Big,
    pub w: usize,
    pub h: usize,
}

impl Pic {
    pub fn new(w: usize, h: usize) -> Option<Pic> {
        Some(Pic { mem: Big::new((w * h * 4).max(4096))?, w, h })
    }

    pub fn px(&mut self) -> &mut [u32] {
        let n = self.w * self.h;
        &mut px(&mut self.mem)[..n]
    }
}

/// The pixel of a `w` x `h` picture for place x, y of a `dw` x `dh` one:
/// four places of it averaged, so that a smaller picture stays smooth.
fn sample(p: &[u32], (w, h): (usize, usize), (x, y): (usize, usize), (dw, dh): (usize, usize)) -> u32 {
    if dw >= w {
        return p[y * h / dh * w + x * w / dw];
    }
    let at = |i: usize, j: usize| p[(4 * y + j) * h / (4 * dh) * w + (4 * x + i) * w / (4 * dw)];
    let four = [at(1, 1), at(3, 1), at(1, 3), at(3, 3)];
    // Two channels at once, with room between them.
    let rb = four.iter().map(|p| p & 0xFF00FF).sum::<u32>() >> 2 & 0xFF00FF;
    let g = four.iter().map(|p| p & 0x00FF00).sum::<u32>() >> 2 & 0x00FF00;
    rb | g
}

/// Draws a picture into `at`.
fn blit(c: &Canvas, p: &[u32], size: (usize, usize), at: Rect) {
    let (dw, dh) = (at.2.max(1) as usize, at.3.max(1) as usize);
    for y in 0..dh {
        for x in 0..dw {
            c.put(at.0 + x as i32, at.1 + y as i32, sample(p, size, (x, y), (dw, dh)));
        }
    }
}

/// Where the photo stands on a School album page around it: the page's
/// size, then the photo's place on it.
fn page_of(w: usize, h: usize) -> (i32, i32, i32, i32) {
    let side = (w / 14) as i32;
    (w as i32 + 2 * side, h as i32 + side + (w / 7) as i32, side, side)
}

/// The School album page: cream paper, a white edge, paper corners, and
/// the date under the photo (the owner's plan, step 740).
fn album_page(c: &Canvas, w: usize, h: usize) {
    let (pw, ph, x, y) = page_of(w, h);
    let (w, h) = (w as i32, h as i32);
    let edge = (w / 70).max(2);
    c.rect(0, 0, pw, ph, 0xEFE4CC);
    c.frame(edge, edge, pw - 2 * edge, ph - 2 * edge, 0xC9B48A);
    c.rect(x - edge + 2, y - edge + 3, w + 2 * edge, h + 2 * edge, 0xCDBFA2);
    c.rect(x - edge, y - edge, w + 2 * edge, h + 2 * edge, 0xFFFFFF);
    let scale = (w / 320).max(1);
    let mut t = tr("Đački album", "School album");
    let (y4, m, d, ..) = crate::from_unix(neo_rt::clock());
    let _ = write!(t, "  {}. {}. {}.", d, m, y4);
    let wide = t.as_str().chars().count() as i32 * 8 * scale;
    c.text((pw - wide) / 2, y + h + edge + (ph - y - h - edge - 16 * scale) / 2, t.as_str(), scale, 0x5A3A22);
}

/// The paper corners over the photo at `at`.
fn album_corners(c: &Canvas, (x, y, w, h): Rect) {
    let side = (w / 12).max(6);
    for i in 0..side {
        let n = side - i;
        for (cx, cy) in
            [(x - 2, y - 2 + i), (x + w + 2 - n, y - 2 + i), (x - 2, y + h + 1 - i), (x + w + 2 - n, y + h + 1 - i)]
        {
            c.rect(cx, cy, n, 1, 0x8A2F2F);
        }
    }
}

// ----------------------------------------------------------------- the film

/// A film in memory: `NAME` bytes for its name, then the file.
pub(crate) struct Reel {
    pub film: avi::Film<'static>,
    at: *mut u8,
}

impl Reel {
    /// Takes the pages of `b`; `again` holds a film of that many bytes.
    fn from(b: Big, w: usize, h: usize, again: Option<usize>) -> Option<Reel> {
        let at = b.0.as_mut_ptr();
        let len = b.0.len();
        // The reel owns the pages from here; `b` gives them back only when
        // no film came of it.
        let body = unsafe { core::slice::from_raw_parts_mut(at.add(NAME), len - NAME) };
        let film = match again {
            Some(n) => avi::Film::again(body, n)?,
            None => avi::Film::new(body, w, h)?,
        };
        core::mem::forget(b);
        Some(Reel { film, at })
    }

    pub fn new(w: usize, h: usize) -> Option<Reel> {
        Reel::from(Big::new(NAME + FILM)?, w, h, None)
    }

    pub fn save(&mut self, shell: &Shell, path: &str, fps: u32) -> bool {
        let n = self.film.finish(fps);
        let Some((v, p)) = shell.resolve(path) else { return false };
        let k = p.len().min(NAME);
        // The name stands right before the film; `Film` never sees it.
        let all = unsafe { core::slice::from_raw_parts_mut(self.at.add(NAME - k), k + n) };
        all[..k].copy_from_slice(&p.as_bytes()[..k]);
        neo_rt::put(VOLUMES[v].1, all, k).is_ok()
    }
}

impl Drop for Reel {
    fn drop(&mut self) {
        let _ = neo_rt::unmap(self.at);
    }
}

/// A whole file into memory with `room` bytes in all, from `NAME` on.
fn load(shell: &Shell, path: &str, room: usize) -> Option<(Big, usize)> {
    let (v, p) = shell.resolve(path)?;
    let f = neo_rt::open(VOLUMES[v].1, p).ok()?;
    let size = neo_rt::file_size(f).unwrap_or(0) as usize;
    let mut n = 0;
    let big = if size <= 32 << 20 { Big::new(NAME + size.max(room)) } else { None };
    if let Some(b) = big.as_ref() {
        // Read through a second view; `big` is not touched meanwhile.
        let to = unsafe { core::slice::from_raw_parts_mut(b.0.as_ptr().add(NAME) as *mut u8, size) };
        while let Ok(k @ 1..) = neo_rt::read(f, &mut to[n..], n as u64) {
            n += k;
        }
    }
    let _ = neo_rt::close(f);
    big.map(|b| (b, n))
}

/// Decodes a JPEG into a new picture.
fn decode(jpeg: &[u8]) -> Option<Pic> {
    let i = neo_jpeg::info(jpeg).ok()?;
    let mut p = Pic::new(i.width, i.height)?;
    let mut band = Big::new(i.width * 64)?;
    decode_into(jpeg, &mut p, &mut band).then_some(p)
}

fn decode_into(jpeg: &[u8], p: &mut Pic, band: &mut Big) -> bool {
    let w = p.w;
    let (h, to) = (p.h, p.px());
    neo_jpeg::decode(jpeg, px(band), |y, n, b| {
        if (y + n) <= h {
            to[y * w..(y + n) * w].copy_from_slice(&b[..n * w]);
        }
    })
    .is_ok()
}

// ------------------------------------------------------------------- the list

const MOST: usize = 80;
static mut NAMES: [([u8; 40], u8); MOST] = [([0; 40], 0); MOST];

pub(crate) fn name(k: usize) -> &'static str {
    // One command at a time, on Neo DOS's one thread.
    let (b, n) = unsafe { &(*core::ptr::addr_of!(NAMES))[k.min(MOST - 1)] };
    core::str::from_utf8(&b[..*n as usize]).unwrap_or("")
}

fn ending(f: &str) -> &str {
    f.rsplit_once('.').map_or("", |x| x.1)
}

pub(crate) fn is_film(f: &str) -> bool {
    ending(f).eq_ignore_ascii_case("avi")
}

/// Reads the folder; how many photos and films, the newest first.
pub(crate) fn find(shell: &Shell) -> usize {
    let names = unsafe { &mut *core::ptr::addr_of_mut!(NAMES) };
    let Some((v, _)) = shell.resolve(FOLDER) else { return 0 };
    let mut when = [0u64; MOST];
    let (mut i, mut n) = (0, 0);
    let mut one = [0u8; 100];
    while let Ok(k) = neo_rt::list(VOLUMES[v].1, i, &mut one) {
        i += 1;
        let whole = core::str::from_utf8(&one[..k.min(one.len())]).unwrap_or("");
        let Some(f) = whole.strip_prefix("Documents/Snaps/") else { continue };
        let ours = is_film(f) || ending(f).eq_ignore_ascii_case("jpg");
        if !ours || f.len() > 40 {
            continue;
        }
        let t = neo_rt::file_time(VOLUMES[v].1, whole).unwrap_or(0);
        // Into its place: the newest first, then by name.
        let mut at = n;
        while at > 0 && (when[at - 1], name(at - 1)) < (t, f) {
            at -= 1;
        }
        if at == MOST {
            continue;
        }
        n = (n + 1).min(MOST);
        names.copy_within(at..n - 1, at + 1);
        when.copy_within(at..n - 1, at + 1);
        names[at].0[..f.len()].copy_from_slice(f.as_bytes());
        names[at].1 = f.len() as u8;
        when[at] = t;
    }
    n
}

pub(crate) fn path(f: &str) -> Txt {
    let mut t = Txt::new();
    t.push(FOLDER);
    t.push(f);
    t
}

/// The next free name: `photo-01.jpg`.
fn fresh(shell: &Shell, base: &str, end: &str) -> Txt {
    let mut t = Txt::new();
    for k in 1..1000 {
        t = path(base);
        let _ = write!(t, "-{:02}.{}", k, end);
        if !exists(shell, t.as_str()) {
            break;
        }
    }
    t
}

// ----------------------------------------------------------------- the camera

/// What the window shows.
pub(crate) enum Show {
    Live,
    /// A photo, or a sheet just made.
    Still(Pic),
    /// A film: its pictures, which one, since when.
    Film(Reel, Pic, u32, usize, u64),
}

pub(crate) struct Snaps {
    pub o: Opts,
    pub kind: Kind,
    pub live: Option<Mode>,
    raw: Option<Big>,
    /// The newest live picture (already mirrored).
    pub pic: Option<Pic>,
    band: Option<Big>,
    shot: Option<lens::Shot>,
    pub show: Show,
    pub reel: Option<Reel>,
    /// Films and time-lapse: since when; time-lapse: when the next one.
    pub since: Option<u64>,
    next: u64,
    pub timer: Option<u64>,
    pub flash: u64,
    /// The last picture of the stop motion.
    pub ghost: Option<Pic>,
    /// The notebook: the frozen picture's corners and the chosen one.
    pub corners: Option<(paper::Corners, usize)>,
    pub said: Txt,
    pub saved: Txt,
    pub files: usize,
    pub sel: usize,
}

static mut WORK: paper::Work = paper::Work::new();

fn work() -> &'static mut paper::Work {
    unsafe { &mut *core::ptr::addr_of_mut!(WORK) }
}

impl Snaps {
    pub fn new(shell: &Shell, kind: Kind) -> Snaps {
        Snaps {
            o: Opts::read(),
            kind,
            live: None,
            raw: None,
            pic: None,
            band: None,
            shot: None,
            show: Show::Live,
            reel: None,
            since: None,
            next: 0,
            timer: None,
            flash: 0,
            ghost: None,
            corners: None,
            said: Txt::new(),
            saved: Txt::new(),
            files: find(shell),
            sel: 0,
        }
    }

    pub fn say(&mut self, sr: &str, en: &str) {
        self.said = tr(sr, en);
    }

    pub fn change(&mut self, f: impl FnOnce(&mut Opts)) {
        let was = self.o;
        f(&mut self.o);
        if was != self.o {
            self.o.save();
        }
        if was.size != self.o.size && self.live.is_some() {
            self.open();
        }
    }

    /// Starts the camera in the chosen size; false with a word why not.
    pub fn open(&mut self) -> bool {
        self.close();
        self.show = Show::Live;
        self.corners = None;
        let h = HEIGHTS[self.o.size];
        let Some(m) = lens::best(h * 16 / 9, h) else {
            self.say(
                "Nema kamere na USB-u. Priključi je, pa pritisni C.",
                "No camera on USB. Plug it in, then press C.",
            );
            return false;
        };
        let bytes = (m.w * m.h * 2).max(1 << 20);
        let (raw, pic, band) = (Big::new(bytes), Pic::new(m.w, m.h), Big::new(m.w * 64));
        if raw.is_none() || pic.is_none() || band.is_none() {
            self.say("Nema dovoljno memorije.", "There is not enough memory.");
            return false;
        }
        (self.raw, self.pic, self.band) = (raw, pic, band);
        let mut buf = [0u8; 160];
        match lens::start(m, &mut buf) {
            Ok(()) => {
                self.live = Some(m);
                self.said = Txt::new();
                true
            }
            Err(e) => {
                self.said = tr("Kamera ne radi: ", "The camera does not work: ");
                self.said.push(e);
                false
            }
        }
    }

    /// Turns the camera off; its last picture stays.
    pub fn close(&mut self) {
        if self.live.take().is_some() {
            lens::stop();
        }
        self.shot = None;
    }

    /// Takes the newest picture; true when there is one.
    pub fn pull(&mut self, shell: &Shell) -> bool {
        if self.live.is_none() {
            return false;
        }
        let (Some(raw), Some(pic), Some(band)) = (self.raw.as_mut(), self.pic.as_mut(), self.band.as_mut()) else {
            return false;
        };
        let s = match lens::take(raw.0) {
            Ok(Some(s)) => s,
            Ok(None) => return false,
            Err(()) => {
                self.close();
                self.finish(shell);
                self.say("Kamera se ugasila. C je ponovo pali.", "The camera went off. C turns it on again.");
                return true;
            }
        };
        if (s.w, s.h) != (pic.w, pic.h) || !lens::pixels(&s, raw.0, pic.px(), px(band)) {
            return false;
        }
        if self.o.mirror && matches!(self.kind, Kind::Photo | Kind::Film) {
            let w = pic.w;
            pic.px().chunks_exact_mut(w).for_each(|r| r.reverse());
        }
        self.shot = Some(s);
        let now = now_ms();
        let going = self.since.is_some();
        match self.kind {
            Kind::Film if going => {
                self.add();
                if self.since.is_some_and(|t| now - t >= LONGEST) {
                    self.finish(shell);
                }
            }
            Kind::Lapse if going && now >= self.next => {
                self.next += EVERY[self.o.every] as u64 * 1000;
                self.add();
            }
            _ => {}
        }
        if going && self.reel.as_ref().is_some_and(|r| !r.film.fits(120 << 10, FILM)) {
            self.finish(shell);
            self.said.push(tr(" (fajl je pun)", " (the file is full)").as_str());
        }
        true
    }

    /// The live picture as the film's next one, 640 dots wide at most.
    fn add(&mut self) -> bool {
        let Some(pic) = self.pic.as_mut() else { return false };
        let size = (pic.w, pic.h);
        let k = size.0.div_ceil(640);
        // Even sizes: some players want them.
        let (fw, fh) = (size.0 / k & !1, size.1 / k & !1);
        if self.reel.is_none() {
            self.reel = Reel::new(fw, fh);
        }
        let Some(r) = self.reel.as_mut() else { return false };
        let to = (r.film.w, r.film.h);
        let p = pic.px();
        let n = neo_jpeg::enc::encode(to.0, to.1, 80, |x, y| sample(p, size, (x, y), to), r.film.room());
        match n.filter(|&n| r.film.fits(n, FILM)) {
            Some(n) => {
                r.film.added(n);
                true
            }
            None => false,
        }
    }

    /// Space, or the self-timer at its end.
    pub fn press(&mut self, shell: &Shell) {
        self.timer = None;
        match self.kind {
            Kind::Photo => self.photo(shell, None),
            Kind::Film | Kind::Lapse if self.since.is_some() => self.finish(shell),
            Kind::Film | Kind::Lapse => {
                self.reel = None;
                let now = now_ms();
                (self.since, self.next) = (Some(now), now);
                self.said = Txt::new();
            }
            Kind::Stop => {
                if self.add() {
                    self.flash = now_ms() + 90;
                    self.look_back();
                    self.said = Txt::new();
                } else {
                    self.say(
                        "Fajl je pun: S ga čuva, N počinje novi.",
                        "The file is full: S keeps it, N begins a new one.",
                    );
                }
            }
            Kind::Sheet => {
                self.close();
                self.find_again();
            }
        }
    }

    /// The sheet's edges in the picture that stands.
    pub fn find_again(&mut self) {
        let Some(p) = self.pic.as_mut() else { return };
        let (w, h) = (p.w, p.h);
        let found = paper::find(p.px(), w, h, work());
        let (x, y) = (w as i32 - 1, h as i32 - 1);
        let own = [(x / 8, y / 8), (x * 7 / 8, y / 8), (x * 7 / 8, y * 7 / 8), (x / 8, y * 7 / 8)];
        self.corners = Some((found.unwrap_or(own), 0));
        if found.is_some() {
            self.say(
                "List je nađen. Enter ga ispravlja i čuva.",
                "The sheet is found. Enter makes it straight and keeps it.",
            );
        } else {
            self.say(
                "Ivice nisu jasne: pomeri uglove, pa Enter.",
                "The edges are not clear: move the corners, then Enter.",
            );
        }
    }

    /// The see-through picture is the film's last one.
    pub fn look_back(&mut self) {
        self.ghost = None;
        if let Some(r) = self.reel.as_ref() {
            self.ghost = r.film.frames.checked_sub(1).and_then(|k| r.film.picture(k)).and_then(decode);
        }
    }

    pub fn photo(&mut self, shell: &Shell, as_name: Option<Txt>) {
        let to = as_name.unwrap_or_else(|| fresh(shell, tr("slika", "photo").as_str(), "jpg"));
        let (Some(pic), Some(raw), Some(s)) = (self.pic.as_mut(), self.raw.as_ref(), self.shot) else {
            return self.say("Kamera još nema sliku.", "The camera has no picture yet.");
        };
        let (w, h) = (pic.w, pic.h);
        let Some(mut out) = Big::new(NAME + w * h * 2 + (128 << 10)) else {
            return self.say("Nema dovoljno memorije.", "There is not enough memory.");
        };
        let n = if self.o.album {
            let (pw, ph, x, y) = page_of(w, h);
            let Some(mut page) = Pic::new(pw as usize, ph as usize) else {
                return self.say("Nema dovoljno memorije.", "There is not enough memory.");
            };
            let c = unsafe { Canvas::new(page.px().as_mut_ptr(), pw, ph) };
            album_page(&c, w, h);
            blit(&c, pic.px(), (w, h), (x, y, w as i32, h as i32));
            album_corners(&c, (x, y, w as i32, h as i32));
            let p = page.px();
            neo_jpeg::enc::encode(pw as usize, ph as usize, 92, |x, y| p[y * pw as usize + x], &mut out.0[NAME..])
        } else if s.mjpeg && !self.o.mirror {
            // The camera's own JPEG, as it came.
            neo_jpeg::enc::whole(&raw.0[..s.len], &mut out.0[NAME..])
        } else {
            let p = pic.px();
            neo_jpeg::enc::encode(w, h, 92, |x, y| p[y * w + x], &mut out.0[NAME..])
        };
        self.flash = now_ms() + 90;
        self.kept(shell, to, n.is_some_and(|n| write(shell, to.as_str(), &mut out, n)));
    }

    fn kept(&mut self, shell: &Shell, to: Txt, ok: bool) {
        if !ok {
            self.said = no_disk();
            return;
        }
        self.said = tr("Sačuvano: ", "Kept: ");
        self.said.push(to.as_str());
        self.saved = to;
        self.files = find(shell);
        let f = to.as_str().strip_prefix(FOLDER).unwrap_or("");
        self.sel = (0..self.files).find(|&k| name(k) == f).unwrap_or(0);
    }

    /// Ends a film or a time-lapse and writes it.
    pub fn finish(&mut self, shell: &Shell) {
        let Some(from) = self.since.take() else { return };
        let frames = self.reel.as_ref().map_or(0, |r| r.film.frames);
        if frames == 0 {
            return self.say("Nema nijedne slike.", "There is no picture.");
        }
        let (base, fps) = if self.kind == Kind::Film {
            let ms = now_ms().saturating_sub(from).max(1);
            (Txt::new(), ((frames as u64 * 1000 + ms / 2) / ms).clamp(1, 60) as u32)
        } else {
            (tr("ubrzano", "lapse"), RATES[self.o.rate] as u32)
        };
        let base = if base.as_str().is_empty() { "film" } else { base.as_str() };
        self.keep_film(shell, fresh(shell, base, "avi"), fps);
        self.reel = None;
    }

    pub fn keep_film(&mut self, shell: &Shell, to: Txt, fps: u32) {
        let Some(r) = self.reel.as_mut() else { return };
        let frames = r.film.frames;
        let ok = r.save(shell, to.as_str(), fps);
        self.kept(shell, to, ok);
        if ok {
            let tenths = frames as u32 * 10 / fps;
            let _ = write!(
                self.said,
                " ({} {}, {}.{} s)",
                frames,
                tr("slika", "pictures").as_str(),
                tenths / 10,
                tenths % 10
            );
        }
    }

    /// The stop motion so far as a file (S).
    pub fn keep_anim(&mut self, shell: &Shell) {
        if self.reel.as_ref().is_none_or(|r| r.film.is_empty()) {
            return self
                .say("Još nema kadrova: Razmak dodaje prvi.", "There are no pictures yet: Space adds the first.");
        }
        // The same film goes over its own file.
        let mine = self.saved.as_str().contains("anim-");
        let to = if mine { self.saved } else { fresh(shell, "anim", "avi") };
        self.keep_film(shell, to, RATES[self.o.rate] as u32);
    }

    /// Makes the sheet between the corners straight and keeps it.
    pub fn keep_sheet(&mut self, shell: &Shell, as_name: Option<Txt>) {
        let (Some((c, _)), Some(pic)) = (self.corners, self.pic.as_mut()) else { return };
        let (w, h) = (pic.w, pic.h);
        let (ow, oh) = paper::size(&c, w * h);
        let (Some(mut out), Some(mut file)) = (Pic::new(ow, oh), Big::new(NAME + ow * oh * 2 + (128 << 10))) else {
            return self.say("Nema dovoljno memorije.", "There is not enough memory.");
        };
        paper::flatten(pic.px(), (w, h), &c, out.px(), (ow, oh));
        if self.o.white {
            paper::whiten(out.px(), ow, oh, work());
        }
        let p = out.px();
        let n = neo_jpeg::enc::encode(ow, oh, 88, |x, y| p[y * ow + x], &mut file.0[NAME..]);
        let to = as_name.unwrap_or_else(|| fresh(shell, tr("list", "sheet").as_str(), "jpg"));
        let ok = n.is_some_and(|n| write(shell, to.as_str(), &mut file, n));
        self.kept(shell, to, ok);
        if ok {
            self.corners = None;
            self.show = Show::Still(out);
        }
    }

    /// Shows the chosen file.
    pub fn view(&mut self, shell: &Shell) {
        if self.files == 0 {
            return self.say("Još nema snimaka.", "There are no snaps yet.");
        }
        self.close();
        self.corners = None;
        let f = name(self.sel);
        let show = load(shell, path(f).as_str(), 0).and_then(|(b, n)| {
            if is_film(f) {
                self.roll(b, n)
            } else {
                decode(&b.0[NAME..NAME + n]).map(Show::Still)
            }
        });
        match show {
            Some(s) => {
                self.show = s;
                self.said = path(f);
            }
            None => self.say("Ovaj fajl ne mogu da pokažem.", "This file cannot be shown."),
        }
    }

    fn roll(&self, b: Big, n: usize) -> Option<Show> {
        let old = avi::read(&b.0[NAME..NAME + n])?;
        let r = Reel::from(b, 0, 0, Some(n))?;
        let p = Pic::new(old.w, old.h)?;
        Some(Show::Film(r, p, old.fps, usize::MAX, now_ms()))
    }

    /// Plays the stop motion as it is now, without a file.
    pub fn play(&mut self) {
        let Some(r) = self.reel.as_mut().filter(|r| !r.film.is_empty()) else {
            return self.say("Još nema kadrova.", "There are no pictures yet.");
        };
        let fps = RATES[self.o.rate] as u32;
        let n = r.film.finish(fps);
        let Some(b) = Big::new(NAME + n) else { return };
        let from = unsafe { core::slice::from_raw_parts(r.at.add(NAME), n) };
        b.0[NAME..NAME + n].copy_from_slice(from);
        if let Some(s) = self.roll(b, n) {
            self.close();
            self.show = s;
            self.say("Razmak vraća kameru.", "Space brings the camera back.");
        }
    }

    /// The film's picture for now; true when it changed.
    pub fn turn(&mut self) -> bool {
        let Show::Film(r, p, fps, k, from) = &mut self.show else { return false };
        let at = (now_ms() - *from) as usize * *fps as usize / 1000 % r.film.frames.max(1);
        if at == *k {
            return false;
        }
        *k = at;
        let Some(jpeg) = r.film.picture(at) else { return false };
        let Some(mut band) = Big::new(p.w * 64) else { return false };
        decode_into(jpeg, p, &mut band)
    }

    /// Goes on with the chosen film of the list as the stop motion (A).
    pub fn go_on(&mut self, shell: &Shell) {
        let f = name(self.sel);
        if self.files == 0 || !is_film(f) {
            return self.say("Izaberi film u spisku, pa A.", "Choose a film in the list, then A.");
        }
        let got = load(shell, path(f).as_str(), FILM).and_then(|(b, n)| {
            let old = avi::read(&b.0[NAME..NAME + n])?;
            Some((Reel::from(b, old.w, old.h, Some(n))?, old.fps))
        });
        let Some((r, fps)) = got else {
            return self.say("Ovaj film ne mogu da nastavim.", "This film cannot go on.");
        };
        self.reel = Some(r);
        self.kind = Kind::Stop;
        self.saved = path(f);
        if let Some(k) = RATES.iter().position(|&x| x as u32 == fps) {
            self.change(|o| o.rate = k);
        }
        self.look_back();
        if self.live.is_none() {
            self.open();
        }
        self.said = tr("Nastavljaš film ", "You go on with ");
        self.said.push(f);
    }

    /// Draws the picture into `room`; the place it took.
    pub fn draw(&mut self, c: &Canvas, room: Rect) -> Rect {
        let album = self.o.album && self.kind == Kind::Photo && matches!(self.show, Show::Live);
        let (stop, seen) = (self.kind == Kind::Stop, self.o.ghost);
        let (mut ghost, pic) = match &mut self.show {
            Show::Live => (self.ghost.as_mut().filter(|_| stop && seen), self.pic.as_mut()),
            Show::Still(p) => (None, Some(p)),
            Show::Film(_, p, ..) => (None, Some(p)),
        };
        let Some(p) = pic else { return room };
        let (w, h) = (p.w, p.h);
        let fit = |w: i32, h: i32| {
            let (dw, dh) = if w * room.3 > h * room.2 { (room.2, room.2 * h / w) } else { (room.3 * w / h, room.3) };
            (room.0 + (room.2 - dw) / 2, room.1 + (room.3 - dh) / 2, dw.max(1), dh.max(1))
        };
        if album {
            // The page small, the photo in it as it will be.
            let (pw, ph, ..) = page_of(w, h);
            let at = fit(pw, ph);
            let sw = at.2 * w as i32 / pw;
            let sh = sw * h as i32 / w as i32;
            let Some(mut page) = Pic::new(at.2 as usize + 8, at.3 as usize + 8) else { return room };
            let (cw, ch) = (page.w as i32, page.h as i32);
            let pc = unsafe { Canvas::new(page.px().as_mut_ptr(), cw, ch) };
            album_page(&pc, sw as usize, sh as usize);
            let (.., x, y) = page_of(sw as usize, sh as usize);
            blit(&pc, p.px(), (w, h), (x, y, sw, sh));
            album_corners(&pc, (x, y, sw, sh));
            let all = page_of(sw as usize, sh as usize);
            for y in 0..all.1.min(at.3) {
                for x in 0..all.0.min(at.2) {
                    c.put(at.0 + x, at.1 + y, pc.get(x, y));
                }
            }
            return at;
        }
        let at = fit(w as i32, h as i32);
        // The see-through picture has the film's own size.
        if let Some(g) = ghost.as_mut() {
            let size = (g.w, g.h);
            let g = g.px();
            let live = p.px();
            let to = (at.2 as usize, at.3 as usize);
            for y in 0..to.1 {
                for x in 0..to.0 {
                    let a = sample(live, (w, h), (x, y), to) >> 1 & 0x7F7F7F;
                    let b = sample(g, size, (x, y), to) >> 1 & 0x7F7F7F;
                    c.put(at.0 + x as i32, at.1 + y as i32, a + b);
                }
            }
        } else {
            blit(c, p.px(), (w, h), at);
        }
        at
    }
}

impl Drop for Snaps {
    fn drop(&mut self) {
        self.close();
    }
}

// --------------------------------------------------------------- the command

fn usage() {
    println!(
        "{}",
        tr(
            "SNIMKE [FOTO | FILM | STOPMOTION | UBRZANO | SVESKA] | SLIKAJ [ime] | FILM <s> | UBRZANO <na s> <slika> | LIST [ime] | SPISAK",
            "SNAPS [PHOTO | FILM | STOPMOTION | LAPSE | NOTEBOOK] | TAKE [name] | FILM <s> | LAPSE <every s> <pictures> | SCAN [name] | LIST",
        )
    );
}

pub fn command(shell: &mut Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let (word, a, b) = (w.next().unwrap_or(""), w.next(), w.next());
    let is = |list: &[&str]| list.iter().any(|x| x.eq_ignore_ascii_case(word));
    // LIST is the list in English and the sheet in Serbian.
    let serbian = crate::dos_lang() >= 2;
    if is(&["spisak"]) || is(&["list"]) && !serbian {
        let n = find(shell);
        for k in 0..n {
            println!("  {}{}", FOLDER, name(k));
        }
        if n == 0 {
            println!(
                "{}",
                tr("Još nema snimaka: SNIMKE otvara prozor.", "There are no snaps yet: SNAPS opens the window.")
            );
        }
        return;
    }
    let kind = if word.is_empty() || is(&["open", "otvori", "photo", "foto"]) {
        Kind::Photo
    } else if is(&["film", "video"]) {
        Kind::Film
    } else if is(&["stopmotion", "stop", "anim"]) {
        Kind::Stop
    } else if is(&["lapse", "ubrzano", "timelapse"]) {
        Kind::Lapse
    } else if is(&["notebook", "sveska"]) {
        Kind::Sheet
    } else if is(&["take", "slikaj"]) || is(&["scan", "list"]) {
        if crate::steady::privacy_blocks("SNAPS") {
            return;
        }
        return quiet(shell, if is(&["take", "slikaj"]) { Kind::Photo } else { Kind::Sheet }, a, 0, 0);
    } else {
        return usage();
    };
    if crate::steady::privacy_blocks("SNAPS") {
        return;
    }
    let number = |x: Option<&str>| x.and_then(|x| x.parse::<u64>().ok());
    match (kind, number(a), number(b)) {
        (Kind::Film, Some(s), _) => quiet(shell, kind, None, s.clamp(1, 60), 0),
        (Kind::Lapse, Some(s), Some(n)) => quiet(shell, kind, None, s.clamp(1, 3600), n.clamp(2, 2000)),
        _ if a.is_some() => usage(),
        _ => crate::snapwin::window(shell, kind),
    }
}

/// The same work without the window: one line at the end says what was
/// kept.
fn quiet(shell: &Shell, kind: Kind, as_name: Option<&str>, a: u64, n: u64) {
    if !crate::camera::may("snaps") {
        println!(
            "{}",
            tr(
                "Snimke još ne smeju da koriste kameru: CAMERA ALLOW SNAPS.",
                "Snaps may not use the camera yet: CAMERA ALLOW SNAPS."
            )
        );
        return;
    }
    let mut e = Snaps::new(shell, kind);
    e.o.album = false;
    if !e.open() {
        return println!("SNAPS: {}", e.said);
    }
    let to = as_name.map(|x| {
        let mut t = if x.contains([':', '/']) { Txt::new() } else { path("") };
        t.push(x);
        if !x.rsplit([':', '/']).next().unwrap_or(x).contains('.') {
            t.push(".jpg");
        }
        t
    });
    let from = now_ms();
    let mut seen = 0;
    let mut every = a * 1000;
    while now_ms() - from < 10_000 + every * n.max(1) {
        if !e.pull(shell) {
            if e.live.is_none() {
                break;
            }
            neo_rt::sleep(1);
            continue;
        }
        seen += 1;
        match kind {
            // The first pictures of a camera are dark: the third.
            Kind::Photo if seen == 3 => {
                e.photo(shell, to);
                break;
            }
            Kind::Sheet if seen == 3 => {
                e.press(shell);
                println!("{}", e.said);
                e.keep_sheet(shell, to);
                break;
            }
            Kind::Film if seen == 3 => e.press(shell),
            Kind::Film if e.since.is_some_and(|t| now_ms() - t >= every) => {
                e.finish(shell);
                break;
            }
            // Its own clock, not the window's list of times.
            Kind::Lapse if seen == 3 => {
                (e.since, every) = (Some(now_ms()), a * 1000);
                e.next = u64::MAX;
                e.add();
            }
            Kind::Lapse => {
                let have = e.reel.as_ref().map_or(0, |r| r.film.frames) as u64;
                if e.since.is_some_and(|t| now_ms() - t >= have * every) {
                    e.add();
                }
                if have + 1 >= n && e.reel.as_ref().is_some_and(|r| r.film.frames as u64 >= n) {
                    e.finish(shell);
                    break;
                }
            }
            _ => {}
        }
    }
    e.finish(shell);
    if e.said.as_str().is_empty() {
        e.say("Kamera ne šalje slike.", "The camera sends no pictures.");
    }
    println!("SNAPS: {}", e.said);
}
