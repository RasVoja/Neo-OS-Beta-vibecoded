//! Quill's start screen (step 1680): *New* with a picture of each template,
//! *Recent* with the first page of each document, and *Open*.
//!
//! End user: Quill from the Neo menu; click a picture, or N for a blank
//! page. Power user: `QUILL START [ON|OFF]`, `ENVARC:quillstart`; your own
//! templates (DH0:Templates/) stand first; the list is
//! `DH0:system/quill.recent`.
//!
//! Inspired by: LibreOffice's Start Center (FLOSS, 2011), the start screen
//! of Word 2013.

use crate::quillcmd::{kind_of, OWN};
use crate::quillpaper::{Place, Set};
use crate::quillpics::Moment;
use crate::quilltemplates::ALL;
use crate::quillwin::tr_static as say;
use crate::shellbar::{mix, tint};
use crate::{tr, Shell, Txt};
use core::fmt::Write;
use neo_gfx::{label_width, Canvas, Event, Window};
use neo_page::Kind;
use neo_rt::println;

const LIST: &str = "DH0:system/quill.recent";
const RECENT: usize = 12;
const MOST: usize = 1 + OWN + ALL.len() + RECENT;
/// The column at the left.
const SIDE: i32 = 150;

pub enum Chosen {
    File(Txt),
    /// The requester.
    Open,
    Close,
}

pub fn wanted() -> bool {
    !crate::looks::now_text(b"quillstart").trim().eq_ignore_ascii_case("off")
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Blank,
    Own(usize),
    Ready(usize),
    Recent(usize),
}

// -------------------------------------------------------- recent documents

/// The documents Quill opened, the last one first.
fn recent(shell: &Shell) -> ([Txt; RECENT], usize) {
    let (mut l, mut n) = ([Txt::new(); RECENT], 0);
    let mut b = [0u8; 4096];
    let len = shell.read_all(LIST, &mut b).unwrap_or(0);
    for f in core::str::from_utf8(&b[..len]).unwrap_or("").lines().filter(|f| !f.is_empty()) {
        if n < RECENT {
            l[n].push(f);
            n += 1;
        }
    }
    (l, n)
}

/// `file` was opened: it goes on top.
pub fn opened(shell: &Shell, file: &str) {
    let (l, n) = recent(shell);
    let mut b = [0u8; 4096];
    let mut len = 0;
    let old = l[..n].iter().map(|f| f.as_str()).filter(|f| !f.eq_ignore_ascii_case(file));
    for f in core::iter::once(file).chain(old).take(RECENT) {
        for t in [f, "\n"] {
            if let Some(x) = b.get_mut(len..len + t.len()) {
                x.copy_from_slice(t.as_bytes());
                len += t.len();
            }
        }
    }
    if l[0].as_str() != file {
        shell.put_quiet(LIST, &b[..len]);
    }
}

fn there(shell: &Shell, f: &str) -> bool {
    shell.open(f).map(|h| crate::close_after(h, ())).is_some()
}

// ------------------------------------------------------------- the screen

struct Start {
    size: (i32, i32),
    what: [What; MOST],
    n: usize,
    own: [Txt; OWN],
    last: [Txt; RECENT],
    at: usize,
    top: i32,
    /// The pictures, one after another, and how many are drawn.
    pics: Option<Moment>,
    done: usize,
}

type Rect = (i32, i32, i32, i32);

impl Start {
    /// A picture's size: larger when there is room.
    fn small(&self) -> (i32, i32) {
        if self.size.0 >= 1100 {
            (124, 175)
        } else {
            (86, 121)
        }
    }
    fn cols(&self) -> i32 {
        ((self.size.0 - SIDE - 20) / (self.small().0 + 26)).max(1)
    }
    fn news(&self) -> usize {
        self.what[..self.n].iter().filter(|w| !matches!(w, What::Recent(_))).count()
    }
    fn row(&self) -> i32 {
        self.small().1 + 30
    }
    /// Where the heading *Recent* stands, from the top of the list.
    fn second(&self) -> i32 {
        30 + (self.news() as i32 + self.cols() - 1) / self.cols() * self.row() + 4
    }
    fn tall(&self) -> i32 {
        let last = self.n - self.news();
        self.second() + 30 + (last as i32 + self.cols() - 1) / self.cols() * self.row()
    }
    /// The place of picture `k` on the screen.
    fn spot(&self, k: usize) -> Rect {
        let (w, h) = self.small();
        let (k, top) = match k.checked_sub(self.news()) {
            Some(r) => (r as i32, self.second() + 30),
            None => (k as i32, 30),
        };
        let (c, r) = (k % self.cols(), k / self.cols());
        (SIDE + 20 + c * (w + 26), 8 + top + r * self.row() - self.top, w, h)
    }
    fn button(k: i32) -> Rect {
        (12, 64 + k * 34, SIDE - 24, 26)
    }
    fn check(&self) -> Rect {
        (12, self.size.1 - 74, SIDE - 20, 40)
    }

    /// Draws picture `k`.
    fn picture(&mut self, shell: &Shell, work: &mut Moment) {
        let (k, (w, h)) = (self.done, self.small());
        self.done += 1;
        let what = self.what[k];
        let n = match what {
            What::Blank => 0,
            What::Ready(t) => crate::quilltemplates::write(t, work),
            What::Own(t) => {
                let mut f = Txt::new();
                f.push(crate::quillcmd::MINE);
                f.push(self.own[t].as_str());
                crate::quillcmd::read(shell, f.as_str(), work).unwrap_or(0)
            }
            What::Recent(t) => crate::quillcmd::read(shell, self.last[t].as_str(), work).unwrap_or(0),
        };
        // The first page is enough, cut where a line ends.
        let most = n.min(12 << 10);
        let end = if most < n { work[..most].iter().rposition(|b| *b == b'\n').unwrap_or(0) } else { n };
        let t = core::str::from_utf8(&work[..end]).unwrap_or("");
        let (file, folder) = match what {
            What::Recent(t) => (self.last[t], crate::quillcmd::folder(self.last[t].as_str()).len()),
            _ => (Txt::new(), 0),
        };
        let folder = &file.as_str()[..folder];
        let Some(m) = self.pics.as_mut() else { return };
        let dots = (w * h * 4) as usize;
        let Some(part) = m.get_mut(k * dots..(k + 1) * dots) else { return };
        // Safe: `part` is as long as the canvas, and on four bytes.
        let c = unsafe { Canvas::new(part.as_mut_ptr() as *mut u32, w, h) };
        c.rect(0, 0, w, h, tint().room);
        let s = Set::new(t, Kind::Md, shell, folder);
        let (pw, ph) = (s.paper.w.max(1), s.paper.h.max(1));
        // The paper's own shape, standing on the line of names.
        let wide = w.min((h as i64 * pw as i64 / ph as i64) as i32);
        let tall = (wide as i64 * ph as i64 / pw as i64) as i32;
        let (x, y) = ((w - wide) / 2, h - tall);
        c.rect(x, y, wide, tall, 0xFFFFFF);
        c.set_clip((x, y, wide, tall));
        if !t.is_empty() {
            Place::in_box(&s.paper, wide, tall).sheet(&c, &s, 0, 1, (x, y));
        }
        c.clear_clip();
        c.frame(x, y, wide, tall, tint().line);
    }

    fn name(&self, k: usize) -> Txt {
        let mut t = Txt::new();
        match self.what[k] {
            What::Blank => t.push(say("Prazna strana", "Blank page")),
            What::Ready(k) => t.push(say(ALL[k].sr, ALL[k].en)),
            What::Own(k) => {
                let f = self.own[k].as_str();
                t.push(f.rsplit_once('.').map_or(f, |x| x.0));
            }
            What::Recent(k) => {
                let f = self.last[k].as_str();
                t.push(&f[crate::quillcmd::folder(f).len()..]);
            }
        }
        t
    }

    fn paint(&self, c: &Canvas) {
        let t = tint();
        let (w, h) = self.size;
        c.clear_clip();
        c.rect(0, 0, w, h, t.room);
        c.rect(0, 0, SIDE, h, t.row);
        c.rect(SIDE, 0, 1, h, t.line);
        c.text(14, 14, say("Pero", "Quill"), 2, t.accent);
        for (k, n) in [tr("Prazna strana (N)", "Blank page (N)"), tr("Otvori… (O)", "Open… (O)")].iter().enumerate()
        {
            let (x, y, bw, bh) = Start::button(k as i32);
            c.rect(x, y, bw, bh, 0xFFFFFF);
            c.frame(x, y, bw, bh, t.line);
            c.label(x + (bw - label_width(n.as_str())) / 2, y + 5, n.as_str(), t.ink);
        }
        let (x, y, _, _) = self.check();
        c.rect(x, y + 2, 14, 14, 0xFFFFFF);
        c.frame(x, y + 2, 14, 14, t.line);
        if wanted() {
            c.line(x + 3, y + 9, x + 6, y + 12, 2, t.accent);
            c.line(x + 6, y + 12, x + 11, y + 5, 2, t.accent);
        }
        c.label(x + 20, y, say("Prikaži pri", "Show at"), t.ink);
        c.label(x + 20, y + 16, say("pokretanju", "the start"), t.ink);
        c.label(12, h - 24, say("Esc zatvara", "Esc closes"), t.muted);
        c.set_clip((SIDE + 1, 0, w - SIDE - 1, h));
        for (y, n) in [(0, tr("Novo", "New")), (self.second(), tr("Skorašnje", "Recent"))] {
            c.label(SIDE + 20, 10 + y - self.top, n.as_str(), t.accent);
        }
        if self.news() == self.n {
            let y = 10 + self.second() + 24 - self.top;
            c.label(
                SIDE + 20,
                y,
                say("Još ništa. Ovde će biti ono što pišeš.", "Nothing yet. What you write will be here."),
                t.muted,
            );
        }
        for k in 0..self.n {
            let (x, y, pw, ph) = self.spot(k);
            if y > h || y + ph + 30 < 0 {
                continue;
            }
            if self.at == k {
                c.rect(x - 8, y - 6, pw + 16, ph + 30, mix(t.accent, t.room, 4));
                c.frame(x - 8, y - 6, pw + 16, ph + 30, t.accent);
            }
            match &self.pics {
                // Safe: drawn already, `pw` by `ph` dots.
                Some(m) if k < self.done => unsafe {
                    let at = (k as i32 * pw * ph * 4) as usize;
                    c.blit(x, y, m.as_ptr().add(at) as *const u32, pw, ph, pw);
                },
                _ => c.frame(x, y, pw, ph, t.line),
            }
            let n = self.name(k);
            let n = n.as_str();
            let mut end = n.len();
            while end > 0 && (!n.is_char_boundary(end) || label_width(&n[..end]) > pw + 14) {
                end -= 1;
            }
            c.label(x + (pw - label_width(&n[..end])) / 2, y + ph + 4, &n[..end], t.ink);
        }
        c.clear_clip();
        // How far down the list is.
        let all = self.tall() + 16;
        if all > h {
            c.rect(w - 6, self.top * h / all, 4, h * h / all, t.line);
        }
    }

    fn show(&mut self, k: usize) {
        self.at = k;
        let (_, y, _, ph) = self.spot(k);
        if y < 30 {
            self.top -= 30 - y;
        } else if y + ph + 30 > self.size.1 {
            self.top += y + ph + 30 - self.size.1;
        }
        self.scroll(0);
    }
    fn scroll(&mut self, by: i32) {
        self.top = (self.top + by).clamp(0, (self.tall() + 16 - self.size.1).max(0));
    }
}

/// A name for a blank page that no file has yet; it is written only when
/// saved.
fn blank(shell: &Shell, folder: &str) -> Txt {
    for i in 1..1000 {
        let mut t = Txt::new();
        t.push(if folder.is_empty() { "DH0:Documents/" } else { folder });
        t.push(say("Dokument", "Document"));
        if i > 1 {
            let _ = write!(t, "-{}", i);
        }
        t.push(".md");
        let keep = crate::session::keep_name(t.as_str());
        if !there(shell, t.as_str()) && !there(shell, keep.as_str()) {
            return t;
        }
    }
    Txt::new()
}

/// The screen in `win` until something is chosen; new documents go in
/// `folder`.
pub fn run(shell: &mut Shell, win: &Window, size: (i32, i32), folder: &str) -> Chosen {
    let (own, own_n) = crate::quillcmd::mine(shell);
    let (all, all_n) = recent(shell);
    let mut s = Start { size, what: [What::Blank; MOST], n: 1, own, last: all, at: 0, top: 0, pics: None, done: 0 };
    let mut add = |w: What| {
        s.what[s.n] = w;
        s.n += 1;
    };
    (0..own_n).for_each(|k| add(What::Own(k)));
    (0..ALL.len()).for_each(|k| add(What::Ready(k)));
    for (k, f) in all[..all_n].iter().enumerate() {
        if there(shell, f.as_str()) && kind_of(f.as_str()) == Kind::Md {
            add(What::Recent(k));
        }
    }
    let Some(mut work) = Moment::new(crate::quillcmd::ROOM) else { return Chosen::Open };
    let (mut redraw, mut fresh, mut esc) = (true, true, 0u8);
    loop {
        let mut go: Option<usize> = None;
        while let Ok(Some(e)) = win.poll() {
            redraw = true;
            match e {
                Event::Quit => return Chosen::Close,
                Event::Resize(w, h) => {
                    let was = s.small();
                    s.size = (w.clamp(400, win.canvas.w), h.clamp(240, win.canvas.h));
                    fresh |= s.small() != was;
                    s.scroll(0);
                }
                Event::Look => fresh = true,
                Event::Wheel(n) => s.scroll(-(n as i32) * 60),
                Event::WheelLines(n) => s.scroll(-(n as i32) * 20),
                Event::Click { x, y, buttons } if buttons & 2 == 0 => {
                    let inside = |r: Rect| neo_ui::shell::within(r, x, y);
                    if inside(Start::button(0)) {
                        go = Some(0);
                    } else if inside(Start::button(1)) {
                        return Chosen::Open;
                    } else if inside(s.check()) {
                        crate::looks::keep("quillstart", if wanted() { "off" } else { "on" });
                    } else if x > SIDE {
                        go = (0..s.n).find(|&k| {
                            let r = s.spot(k);
                            inside((r.0 - 8, r.1 - 6, r.2 + 16, r.3 + 30))
                        });
                    }
                }
                Event::Key(b) => match (core::mem::take(&mut esc), b) {
                    (0, 27) => esc = 1,
                    (1, b'[' | b'O') => esc = 2,
                    (2, b'C') => s.show((s.at + 1).min(s.n - 1)),
                    (2, b'D') => s.show(s.at.saturating_sub(1)),
                    (2, b'B') => {
                        let (next, news) = (s.at + s.cols() as usize, s.news());
                        // Down from the last templates is the first document.
                        s.show(if s.at < news && next >= news { news.min(s.n - 1) } else { next.min(s.n - 1) });
                    }
                    (2, b'A') => {
                        let news = s.news();
                        let up = s.at.saturating_sub(s.cols() as usize);
                        s.show(if s.at >= news && up < news { news - 1 } else { up });
                    }
                    (2, b'H') => s.show(0),
                    (2, b'F') => s.show(s.n - 1),
                    (0, b'\r' | b'\n' | b' ') => go = Some(s.at),
                    (0, b'n' | b'N') => go = Some(0),
                    (0, b'o' | b'O') => return Chosen::Open,
                    _ => {}
                },
                _ => {}
            }
        }
        if esc == 1 {
            return Chosen::Close;
        }
        if let Some(k) = go {
            let made = match s.what[k] {
                What::Blank => Some(blank(shell, folder)),
                What::Ready(t) => {
                    crate::quill::from_template(shell, t, if folder.is_empty() { "DH0:Documents/" } else { folder })
                }
                What::Own(t) => {
                    let to = if folder.is_empty() { "DH0:Documents/" } else { folder };
                    crate::quillcmd::from_mine(shell, s.own[t].as_str(), to, None)
                }
                What::Recent(t) => Some(s.last[t]),
            };
            if let Some(f) = made {
                return Chosen::File(f);
            }
        }
        if core::mem::take(&mut fresh) {
            let (w, h) = s.small();
            s.pics = Moment::new(s.n * (w * h * 4) as usize);
            s.done = 0;
        }
        if s.done < s.n && !redraw {
            // One picture at a time, so a click never waits long.
            s.picture(shell, &mut work);
            redraw = true;
        }
        if core::mem::take(&mut redraw) {
            s.paint(&win.canvas);
            let _ = win.drawn_at(s.size.0, s.size.1);
        } else {
            neo_rt::sleep(4);
        }
    }
}

/// `QUILL START [ON|OFF]`.
pub fn dos(shell: &mut Shell, rest: &str) {
    let w = rest.trim();
    let is = |a: &str, b: &str| w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b);
    if w.is_empty() {
        return crate::quillwin::start(shell);
    }
    if is("on", "da") || is("off", "ne") {
        crate::looks::keep("quillstart", if is("on", "da") { "on" } else { "off" });
    } else if !is("list", "spisak") {
        println!("QUILL START [ON|OFF|LIST]");
        return crate::scripts::set_rc(10);
    }
    println!(
        "{} {}",
        tr("Početni ekran Pera:", "Quill's start screen:"),
        if wanted() { tr("uključen", "on") } else { tr("isključen", "off") }
    );
    let (l, n) = recent(shell);
    l[..n].iter().for_each(|f| println!("  {}", f.as_str()));
}
