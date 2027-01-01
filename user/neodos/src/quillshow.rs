//! Slides from a Quill document (step 1690): every Heading 1 is a slide,
//! what stands under it are its points, a picture goes beside them or
//! fills the slide. The text keeps its own fonts and styles and is made
//! smaller until it fits. Nothing is written into the document.
//!
//! End user: View › Slides; the arrows or a click go forward, N shows the
//! notes, a right click calls Dijana to point, Esc ends. Power user:
//! `QUILL SHOW <file> [PLAIN|LOOK] [16:9|4:3] [STILL|SOFT] [LIST|PDF [TO
//! <file>]]`, `ENVARC:quillshow`, `QUILLSHOW` in Neo BASIC.
//!
//! `---` or a page break also begins a slide. A paragraph that begins with
//! `Note:` (Beleška:) is for the speaker and is on no slide.
//!
//! Inspired by: Scala Multimedia (Amiga, 1988), AbiWord's Presentation
//! view, Pandoc's slides, Marp (2018). Their ideas only; the code is ours.

use crate::looks::{keep, now_text};
use crate::quillfont;
use crate::quillpaper::{Place, Set};
use crate::quillpics::Moment;
use crate::shellbar::{mix, tint};
use crate::{tr, Shell, Txt};
use core::cell::{Cell, RefCell};
use core::fmt::Write;
use neo_gfx::{dijana, label_width, Canvas, Event, Window};
use neo_page::rich::{self, Align, Attrs, Paper, Style};
use neo_page::{sheet, Block, Kind, What};
use neo_rt::println;

/// The lesson (`LEARN SLIDES`).
pub const LESSON: [(&str, &str); 3] = [
    (
        "U Peru napiši Moj grad i daj mu stil Naslov 1, pa ispod tri kratka reda. Još jedan Naslov 1 počinje drugi slajd.",
        "In Quill write My town and give it the style Heading 1, then three short lines. Another Heading 1 begins a second slide.",
    ),
    (
        "Prikaz, pa Slajdovi. Strelica ili klik idu dalje, N pokazuje beleške, desni klik zove Dijanu da pokaže.",
        "View, then Slides. An arrow or a click goes on, N shows the notes, a right click calls Dijana to point.",
    ),
    (
        "Esc se vraća u dokument, koji se nije promenio. Za nastavnika: QUILL SHOW <fajl> PDF.",
        "Esc goes back to the document, which has not changed. For the teacher: QUILL SHOW <file> PDF.",
    ),
];

const MOST: usize = 400;
/// How large letters and pictures may be, in percent: the first that fits.
const FITS: [(i32, i32); 9] =
    [(100, 100), (100, 80), (85, 80), (85, 60), (72, 60), (72, 45), (60, 45), (50, 45), (42, 35)];
/// Behind a slide that is not as wide as the screen.
const ROOM: u32 = 0x101014;
const WHITE: u32 = 0xFFFFFF;

/// How the slides look: `ENVARC:quillshow` has the words.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Looks {
    pub plain: bool,
    pub four: bool,
    pub still: bool,
}

impl Looks {
    fn now() -> Looks {
        let mut l = Looks { plain: false, four: false, still: false };
        now_text(b"quillshow").split(' ').for_each(|w| {
            l.word(w);
        });
        l
    }
    /// One word of them; whether it was one.
    fn word(&mut self, w: &str) -> bool {
        let is = |a: &str, b: &str| w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b);
        if is("plain", "obicno") {
            self.plain = true;
        } else if is("look", "izgled") {
            self.plain = false;
        } else if is("4:3", "4/3") {
            self.four = true;
        } else if is("16:9", "16/9") {
            self.four = false;
        } else if is("still", "mirno") {
            self.still = true;
        } else if is("soft", "blago") {
            self.still = false;
        } else {
            return false;
        }
        true
    }
    fn keep(&self) {
        let mut t = Txt::new();
        for (on, a, b) in [(self.plain, "plain", "look"), (self.four, "4:3", "16:9"), (self.still, "still", "soft")] {
            t.push(if on { a } else { b });
            t.push(" ");
        }
        keep("quillshow", t.as_str().trim());
    }
    fn size(&self) -> (i32, i32) {
        if self.four {
            (7200, 5400)
        } else {
            (9600, 5400)
        }
    }
}

/// One slide: its part of the document, which of `FITS` it took, and the
/// page of it when even the smallest letters need more than one.
#[derive(Clone, Copy, Default)]
struct Slide {
    from: u32,
    to: u32,
    fit: u8,
    page: u16,
    /// A title with at most a few words: in the middle, larger.
    alone: bool,
}

pub struct Deck<'a> {
    shell: &'a Shell,
    folder: &'a str,
    doc: &'a str,
    front: &'a str,
    pub looks: Cell<Looks>,
    list: RefCell<([Slide; MOST], usize)>,
    text: RefCell<Moment>,
}

/// What a speaker's paragraph begins with.
const NOTES: [&str; 6] = ["Note:", "Notes:", "Beleška:", "Beleške:", "Белешка:", "Белешке:"];

/// A note's words without `Note:`.
fn note<'t>(t: &'t str, b: &Block) -> Option<&'t str> {
    let p = t[b.inner.0..b.inner.1].trim_start_matches(['*', '_', ' ']);
    NOTES.iter().find_map(|n| {
        let head = p.get(..n.len())?;
        (b.what == What::Para && (head == *n || head.eq_ignore_ascii_case(n)))
            .then(|| p[n.len()..].trim_start_matches(['*', '_', ' ']).trim_end())
    })
}

/// Where the line with a block's attributes begins, or the block.
fn start(t: &str, b: &Block) -> usize {
    let over = &t[..b.outer.0];
    let Some(line) = over.strip_suffix('\n') else { return b.outer.0 };
    let at = line.rfind('\n').map_or(0, |n| n + 1);
    if rich::is_attrs(&line[at..]) {
        at
    } else {
        b.outer.0
    }
}

fn titled(t: &str, b: &Block) -> bool {
    matches!(b.what, What::Head(_)) || neo_page::attrs(t, Kind::Md, b).style == Some(Style::Title)
}

impl<'a> Deck<'a> {
    pub fn new(shell: &'a Shell, doc: &'a str, folder: &'a str, looks: Looks) -> Option<Deck<'a>> {
        let (_, at) = rich::front(doc);
        let d = Deck {
            shell,
            folder,
            doc,
            front: &doc[..at],
            looks: Cell::new(looks),
            list: RefCell::new(([Slide::default(); MOST], 0)),
            text: RefCell::new(Moment::new(2 * doc.len() + 4096)?),
        };
        d.cut();
        Some(d)
    }

    pub fn len(&self) -> usize {
        self.list.borrow().1
    }

    /// Cuts the document in slides and finds the letters for each.
    fn cut(&self) {
        let t = self.doc;
        // One title and headings under it: those are the slides too.
        let mut heads = [0usize; 7];
        neo_page::blocks(t, Kind::Md, &mut |b| {
            if let What::Head(n) = b.what {
                heads[(n as usize).min(6)] += 1;
            }
        });
        let top = (1..7).find(|&n| heads[n] > 0).unwrap_or(1);
        let top = if heads[top] == 1 { (top + 1..7).find(|&n| heads[n] > 0).unwrap_or(top) } else { top };
        let mut parts = [(0u32, 0u32); MOST];
        let mut n = 0;
        let mut add = |from: usize, to: usize| {
            if !t[from..to].trim().is_empty() && n < MOST {
                parts[n] = (from as u32, to as u32);
                n += 1;
            }
        };
        let (mut from, mut any) = (self.front.len(), false);
        neo_page::blocks(t, Kind::Md, &mut |b| {
            let head = matches!(b.what, What::Head(k) if k as usize <= top)
                || neo_page::attrs(t, Kind::Md, b).style == Some(Style::Title);
            if b.what == What::Rule {
                add(from, b.outer.0);
                (from, any) = (b.outer.1, false);
            } else if (head || neo_page::attrs(t, Kind::Md, b).page) && any {
                let at = start(t, b);
                add(from, at);
                from = at;
            }
            any |= !matches!(b.what, What::Empty | What::Rule);
        });
        add(from, t.len());
        let mut done = 0;
        for &(from, to) in &parts[..n] {
            let mut s = Slide { from, to, ..Slide::default() };
            let (mut more, mut words) = (false, 0);
            let part = &t[from as usize..to as usize];
            let (mut head, mut shown) = (false, false);
            neo_page::blocks(part, Kind::Md, &mut |b| match b.what {
                What::Empty => {}
                _ if note(part, b).is_some() => {}
                _ if titled(part, b) && !head => (head, shown) = (true, true),
                What::Para => {
                    shown = true;
                    words += b.inner.1 - b.inner.0;
                }
                _ => (more, shown) = (true, true),
            });
            if !shown {
                // Only notes: nothing for the wall.
                continue;
            }
            s.alone = head && !more && (words == 0 || done == 0 && words < 200);
            let mut pages = 1;
            for k in 0..FITS.len() {
                s.fit = k as u8;
                pages = self.with(&s, 0, &mut |x| x.lay(&mut |_| {}).pages);
                if pages == 1 {
                    break;
                }
            }
            for page in 0..pages.clamp(1, 50) {
                s.page = page as u16;
                let mut l = self.list.borrow_mut();
                if l.1 < MOST {
                    let k = l.1;
                    l.0[k] = s;
                    l.1 += 1;
                }
            }
            done += 1;
        }
    }

    fn slide(&self, k: usize) -> Slide {
        let l = self.list.borrow();
        l.0[k.min(l.1.max(1) - 1)]
    }

    /// The slide's text with its pictures where a slide has them; `nth` is
    /// the number written on it, 0: none.
    fn with<R>(&self, s: &Slide, nth: usize, f: &mut dyn FnMut(&Set) -> R) -> R {
        let (size, pics) = FITS[s.fit as usize];
        let part = &self.doc[s.from as usize..s.to as usize];
        let (w, h) = self.looks.get().size();
        let by = |v: i32| v * 100 / size;
        let mut number = Txt::new();
        if nth > 0 && !s.alone {
            let _ = write!(number, "||{}", nth);
        }
        let mut paper = Paper {
            w: by(w),
            h: by(h),
            top: by(460),
            right: by(700),
            bottom: by(480),
            left: by(700),
            header: "",
            footer: number.as_str(),
            first: false,
        };
        // How many pictures, and whether words stand with them.
        let (mut many, mut text, mut head) = (0, false, false);
        neo_page::blocks(part, Kind::Md, &mut |b| match b.what {
            What::Picture => many += 1,
            What::Empty => {}
            _ if titled(part, b) => head = true,
            _ => text |= note(part, b).is_none(),
        });
        let beside = many == 1 && text;
        let over = if head { by(900) } else { 0 };
        let mut buf = self.text.borrow_mut();
        let mut n = 0;
        let mut put = |t: &str| {
            if let Some(x) = buf.get_mut(n..n + t.len()) {
                x.copy_from_slice(t.as_bytes());
                n += t.len();
            }
        };
        put(self.front);
        let picture = |b: &Block, put: &mut dyn FnMut(&str)| {
            let (file, words) = neo_page::picture(part, Kind::Md, b);
            let ty = quillfont::Fonts { shell: self.shell, folder: self.folder };
            let (pw, ph) = sheet::Types::picture(&ty, file).filter(|p| p.0 > 0 && p.1 > 0).unwrap_or((16, 9));
            let wide = if beside { paper.wide() * 46 / 100 } else { paper.wide() };
            let tall = paper.tall() - over - 420 - if words.is_empty() { 0 } else { sheet::CAPTION };
            let w = (tall.max(600) as i64 * pw as i64 / ph as i64).min(wide as i64) as i32 * pics / 100;
            put("{width=");
            rich::write_length(w.clamp(300, 30_000) as i16, true, put);
            put(if beside { " .besideright}\n" } else { " .center}\n" });
            put(&part[b.outer.0..b.outer.1]);
            put("\n\n");
        };
        // The one picture goes under the title, so the points stand
        // beside it from the first.
        let mut copied = 0;
        let mut one = None;
        if beside {
            neo_page::blocks(part, Kind::Md, &mut |b| {
                if b.what == What::Picture {
                    one = Some(*b);
                }
            });
        }
        let (mut first, mut after) = (true, false);
        neo_page::blocks(part, Kind::Md, &mut |b| {
            if b.what == What::Empty || b.outer.1 <= copied {
                return;
            }
            let at = start(part, b);
            if at > copied {
                // A picture brought its own empty line.
                let gap = &part[copied..at];
                put(if after { gap.trim_start_matches('\n') } else { gap });
                after = false;
            }
            copied = at;
            let title = titled(part, b) && first;
            if first && !title {
                if let Some(p) = &one {
                    picture(p, &mut put);
                    after = true;
                }
            }
            if b.what == What::Picture {
                if !beside {
                    picture(b, &mut put);
                }
                after = true;
            } else if note(part, b).is_none() {
                put(&part[at..b.outer.1]);
            }
            copied = b.outer.1;
            if title {
                if let Some(p) = &one {
                    put("\n\n");
                    picture(p, &mut put);
                    after = true;
                }
            }
            first = false;
        });
        if copied < part.len() {
            put(part[copied..].trim_end());
        }
        let t = core::str::from_utf8(&buf[..n]).unwrap_or("").trim_end();
        let mut set = Set::new(t, Kind::Md, self.shell, self.folder);
        if !self.looks.get().plain {
            let c = dark(tint().accent);
            for a in [1, 2, 3, 4] {
                set.sheet.s[a].color = Some(c);
            }
        }
        if s.alone {
            let middle = Attrs { align: Some(Align::Center), ..Attrs::default() };
            set.sheet.s[0] = set.sheet.s[0].over(&middle);
            let big = Attrs { size: Some(60), ..middle };
            set.sheet.s[1] = set.sheet.s[1].over(&big);
            set.sheet.s[2] = set.sheet.s[2].over(&big);
            set.paper = paper;
            let mut used = 0;
            let pages = set.lay(&mut |r| used = used.max(r.y + r.h)).pages;
            if pages == 1 {
                paper.top += (paper.h - paper.bottom - used).max(0) * 45 / 100;
            }
        }
        set.paper = paper;
        f(&set)
    }

    /// The notes of slide `k`, each to `f`.
    fn notes(&self, k: usize, f: &mut dyn FnMut(&str)) {
        let s = self.slide(k);
        let part = &self.doc[s.from as usize..s.to as usize];
        neo_page::blocks(part, Kind::Md, &mut |b| {
            if let Some(n) = note(part, b) {
                f(n);
            }
        });
    }

    /// The first heading or words of slide `k`.
    fn title(&self, k: usize) -> Txt {
        let s = self.slide(k);
        let part = &self.doc[s.from as usize..s.to as usize];
        let mut t = Txt::new();
        neo_page::blocks(part, Kind::Md, &mut |b| {
            if t.as_str().is_empty() && b.what != What::Empty && note(part, b).is_none() {
                neo_page::letters(part, Kind::Md, b, &mut |l| {
                    if t.as_str().len() < 60 && l.ch >= ' ' && l.ch != neo_page::OBJECT {
                        t.push(l.ch.encode_utf8(&mut [0; 4]));
                    }
                });
            }
        });
        if t.as_str().is_empty() {
            return tr("(slika)", "(picture)");
        }
        t
    }

    /// Slide `k` in a box, in its own shape; the box it took.
    fn draw(&self, c: &Canvas, k: usize, (x, y, w, h): (i32, i32, i32, i32), nth: usize) -> (i32, i32, i32, i32) {
        let s = self.slide(k);
        let (sw, sh) = self.looks.get().size();
        let wide = w.min(h * sw / sh);
        let tall = wide * sh / sw;
        let (x, y) = (x + (w - wide) / 2, y + (h - tall) / 2);
        let clip = c.clip();
        c.set_clip((x, y, wide, tall));
        c.rect(x, y, wide, tall, WHITE);
        for (ax, ay, aw, ah) in self.bands(&s) {
            let by = |v: i32, of: i32, all: i32| (v as i64 * all as i64 / of as i64) as i32;
            let (x0, y0) = (by(ax, sw, wide), by(ay, sh, tall));
            let (x1, y1) = (by(ax + aw, sw, wide), by(ay + ah, sh, tall));
            c.rect(x + x0, y + y0, x1 - x0, y1 - y0, dark(tint().accent));
        }
        self.with(&s, nth, &mut |set| {
            let p = Place::in_box(&set.paper, wide, tall);
            p.sheet(c, set, s.page as i32, 1, (x, y));
        });
        c.set_clip((clip.0, clip.1, clip.2 - clip.0, clip.3 - clip.1));
        (x, y, wide, tall)
    }

    /// The look's colour on a slide: a line at the left, and under a title
    /// alone a broad one. In twips of a slide at full size.
    fn bands(&self, s: &Slide) -> impl Iterator<Item = (i32, i32, i32, i32)> {
        let (w, h) = self.looks.get().size();
        let b = if s.alone { (0, h - 420, w, 420) } else { (0, 0, 130, h) };
        Some(b).filter(|_| !self.looks.get().plain).into_iter()
    }

    /// The slides as a PDF, one to a page: how many, and bytes.
    pub fn pdf(&self, file: &str) -> Option<(i32, usize)> {
        let (w, h) = self.looks.get().size();
        let mut t = Set::new(self.doc, Kind::Md, self.shell, self.folder);
        // As large as the others make theirs: 13.33 by 7.5 inches.
        let big = |v: i32| v * 2;
        t.paper = Paper { w: big(w), h: big(h), header: "", footer: "", ..Paper::default() };
        let ink = dark(tint().accent);
        crate::quillout::deck(&t, self.len() as i32, file, &mut |k, f| {
            let s = self.slide(k as usize);
            let band = self.bands(&s).next().map(|b| (big(b.0), big(b.1), big(b.2), big(b.3)));
            self.with(&s, k as usize + 1, &mut |set| f(set, s.page as i32, band.map(|b| (b, ink))));
        })
    }
}

/// The look's colour, dark enough to read on white.
fn dark(c: u32) -> u32 {
    let mut c = c;
    for _ in 0..8 {
        if neo_look::contrast::luminance(c) < 1_800 {
            break;
        }
        c = mix(0, c, 15);
    }
    c
}

// ------------------------------------------------------------ on the wall

/// The buttons of the strip: what they do and how they are called.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Do {
    Back,
    On,
    Look,
    Shape,
    Soft,
    Pdf,
    Strip,
    End,
}

struct Show<'d, 'a> {
    d: &'d Deck<'a>,
    win: &'d Window,
    k: usize,
    size: (i32, i32),
    strip: bool,
    /// The wall is black (B), as when the speaker wants to be looked at.
    black: bool,
    dijana: Option<(i32, i32)>,
    since: u32,
    said: Txt,
    /// Where the slide and the buttons are now.
    on: Cell<(i32, i32, i32, i32)>,
    hit: Cell<[(i32, i32, i32, i32); 8]>,
}

const ROW: i32 = 26;

impl Show<'_, '_> {
    fn name(&self, b: Do) -> Txt {
        let l = self.d.looks.get();
        match b {
            Do::Back => tr("‹ Nazad", "‹ Back"),
            Do::On => tr("Dalje ›", "Next ›"),
            Do::Look if l.plain => tr("Obično", "Plain"),
            Do::Look => tr("U izgledu Nea", "In Neo's look"),
            Do::Shape if l.four => tr("4:3", "4:3"),
            Do::Shape => tr("16:9", "16:9"),
            Do::Soft if l.still => tr("Prelaz: nema", "Change: none"),
            Do::Soft => tr("Prelaz: blag", "Change: soft"),
            Do::Pdf => tr("PDF", "PDF"),
            Do::Strip => tr("Sakrij (N)", "Hide (N)"),
            Do::End => tr("Kraj (Esc)", "End (Esc)"),
        }
    }

    const ALL: [Do; 8] = [Do::Back, Do::On, Do::Look, Do::Shape, Do::Soft, Do::Pdf, Do::Strip, Do::End];

    fn tall(&self) -> i32 {
        if self.strip {
            (self.size.1 * 30 / 100).clamp(150, 300)
        } else {
            0
        }
    }

    fn paint(&self, c: &Canvas) {
        let (w, h) = self.size;
        c.clear_clip();
        c.paint(0, 0, w, h, if self.black { 0 } else { ROOM });
        let low = self.tall();
        if !self.black {
            self.on.set(self.d.draw(c, self.k, (0, 0, w, h - low), self.k + 1));
        }
        c.clear_clip();
        if let Some((x, y)) = self.dijana.filter(|_| !self.black) {
            // Her nose is at the place; near the left edge she comes from
            // the other side.
            let big = (h / 300).clamp(2, 4);
            let (wide, nose) = (dijana::W as usize, 62);
            let mut dog = dijana::FRAMES[0];
            let turned = x < nose * big;
            if turned {
                dog.chunks_mut(wide).for_each(|r| r.reverse());
            }
            let left = if turned { x - (dijana::W - nose) * big } else { x - nose * big };
            c.sprite(left, y - 20 * big, &dog, dijana::W, &dijana::PALETTE, big);
        }
        let mut hit = [(0, 0, 0, 0); 8];
        if self.strip {
            self.speaker(c, (0, h - low, w, low), &mut hit);
        } else if !self.black {
            // A quiet way to the strip for a mouse alone.
            let (x, y) = (w - 70, h - 22);
            for k in 0..3 {
                c.disc(x + 8 + k * 8, y + 10, 2, 0x8A8A90);
            }
            hit[6] = (x, y, 34, 22);
        }
        self.hit.set(hit);
    }

    /// What the speaker needs: the clock, the notes and the next slide.
    fn speaker(&self, c: &Canvas, (x, y, w, h): (i32, i32, i32, i32), hit: &mut [(i32, i32, i32, i32); 8]) {
        let t = tint();
        c.rect(x, y, w, h, t.room);
        c.rect(x, y, w, 1, t.line);
        let mut bx = x + 8;
        for (k, b) in Self::ALL.into_iter().enumerate() {
            let n = self.name(b);
            let bw = label_width(n.as_str()) + 18;
            c.rect(bx, y + 7, bw, ROW - 4, WHITE);
            c.frame(bx, y + 7, bw, ROW - 4, t.line);
            c.label(bx + 9, y + 10, n.as_str(), t.ink);
            hit[k] = (bx, y + 7, bw, ROW - 4);
            bx += bw + 6;
        }
        let top = y + ROW + 14;
        // The next slide, small, at the right.
        let small = (h - ROW - 40).max(40);
        let wide = small * 16 / 9;
        let nx = x + w - wide - 12;
        if self.k + 1 < self.d.len() {
            let at = self.d.draw(c, self.k + 1, (nx, top, wide, small), 0);
            c.frame(at.0 - 1, at.1 - 1, at.2 + 2, at.3 + 2, t.line);
            c.label(nx, top + small + 3, tr("Sledeći slajd", "The next slide").as_str(), t.muted);
        } else {
            c.label(nx, top, tr("Ovo je poslednji slajd.", "This is the last slide.").as_str(), t.muted);
        }
        let now = crate::local_time(neo_rt::clock());
        let went = (crate::gramwin::now_ms() / 1000) as u32 - self.since;
        let mut line = Txt::new();
        let _ = write!(
            line,
            "{:02}:{:02}   {} {}:{:02}   {} {}/{}",
            now / 3600 % 24,
            now / 60 % 60,
            tr("traje", "running").as_str(),
            went / 60,
            went % 60,
            tr("slajd", "slide").as_str(),
            self.k + 1,
            self.d.len()
        );
        c.label(x + 12, top, line.as_str(), t.accent);
        if !self.said.as_str().is_empty() {
            c.label(x + 12 + label_width(line.as_str()) + 24, top, self.said.as_str(), t.ink);
        }
        // The notes in the letters of the document, large enough to read
        // from a step away.
        let (mut ty, right) = (top + 24, nx - 20);
        let mut any = false;
        self.d.notes(self.k, &mut |n| {
            any = true;
            ty = wrapped(c, n, (x + 12, ty, right, y + h - 6), t.ink) + 6;
        });
        if !any {
            let t2 = tr(
                "Nema beležaka. Pasus koji počinje sa „Beleška:” vidi se samo ovde.",
                "No notes. A paragraph that begins with \"Note:\" shows only here.",
            );
            wrapped(c, t2.as_str(), (x + 12, ty, right, y + h - 6), t.muted);
        }
    }

    /// Draws and shows; softly when the slide changed and effects are on.
    fn show(&mut self, old: Option<&mut (Moment, Moment)>) {
        let c = &self.win.canvas;
        let (w, h) = self.size;
        let dots = (w * h) as usize;
        let Some((a, b)) = old else {
            self.paint(c);
            let _ = self.win.drawn_at(w, h);
            return;
        };
        // Safe: both are page aligned and at least `dots` long, and the
        // canvas lives as long as this call.
        let (a, b) = unsafe {
            (
                core::slice::from_raw_parts_mut(a.as_mut_ptr() as *mut u32, dots),
                core::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut u32, dots),
            )
        };
        for (k, p) in a.iter_mut().enumerate() {
            *p = c.get(k as i32 % w, k as i32 / w);
        }
        // Safe: as above.
        let next = unsafe { Canvas::new(b.as_mut_ptr(), w, h) };
        self.paint(&next);
        let mut row = [0u32; 1920];
        for step in 1..=5u32 {
            for y in 0..h {
                let r = (y * w) as usize..((y + 1) * w) as usize;
                let out = &mut row[..w as usize];
                neo_fast::mix(out, &a[r.clone()], &b[r], step * 256 / 5);
                // Safe: `out` is a row `w` long.
                unsafe { c.blit(0, y, out.as_ptr(), w, 1, w) };
            }
            let _ = self.win.drawn_at(w, h);
            neo_rt::sleep(25);
        }
    }
}

/// Words in lines no longer than the box; where the next ones go.
fn wrapped(c: &Canvas, t: &str, (x, y, right, bottom): (i32, i32, i32, i32), ink: u32) -> i32 {
    let mut y = y;
    let mut line = Txt::new();
    let mut words = t.split_whitespace().peekable();
    while let Some(w) = words.next() {
        line.push(w);
        line.push(" ");
        let more = words.peek().map_or(i32::MAX / 2, |n| label_width(line.as_str()) + label_width(n));
        if x + more > right || line.as_str().len() > 180 {
            if y + 18 > bottom {
                return y;
            }
            c.label(x, y, line.as_str(), ink);
            line = Txt::new();
            y += 20;
        }
    }
    y
}

/// Whether slides may fade: the effects are on and not reduced.
fn moves() -> bool {
    let t = now_text(b"effects");
    !["off", "iskljuceno", "reduced", "smanjeno"].iter().any(|w| t.split(' ').any(|x| x.eq_ignore_ascii_case(w)))
}

/// The slides over the whole screen in `win`, `size` large now, until the
/// speaker ends; where the last one begins in the document.
pub fn run(win: &Window, d: &Deck, size: (i32, i32), at: usize, file: &str) -> usize {
    let first = (0..d.len()).rev().find(|&k| d.slide(k).from as usize <= at).unwrap_or(0);
    let mut s = Show {
        d,
        win,
        k: first,
        size,
        strip: false,
        black: false,
        dijana: None,
        since: (crate::gramwin::now_ms() / 1000) as u32,
        said: Txt::new(),
        on: Cell::new((0, 0, 0, 0)),
        hit: Cell::new([(0, 0, 0, 0); 8]),
    };
    let full = crate::quillwrite::on();
    if !full {
        let _ = win.full(true);
    }
    let (mut esc, mut code) = (0u8, 0u8);
    let (mut redraw, mut shown, mut second) = (true, first, 0);
    let (mut typed, mut ended) = (0usize, false);
    while !ended {
        let mut doing: Option<Do> = None;
        let mut go: Option<usize> = None;
        while let Ok(Some(e)) = win.poll() {
            match e {
                Event::Quit => {
                    ended = true;
                    break;
                }
                Event::Resize(w, h) => {
                    s.size = (w.clamp(320, win.canvas.w), h.clamp(200, win.canvas.h));
                    (redraw, s.dijana) = (true, None);
                }
                Event::Look => redraw = true,
                Event::Wheel(n) | Event::WheelLines(n) if n != 0 => doing = Some(if n > 0 { Do::Back } else { Do::On }),
                Event::Click { x, y, buttons } => {
                    let inside = |r: (i32, i32, i32, i32)| x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3;
                    if let Some(k) = s.hit.get().iter().position(|r| inside(*r)) {
                        doing = Some(Show::ALL[k]);
                    } else if buttons & 2 != 0 {
                        // Dijana comes to point; again on her, she goes.
                        let near = s.dijana.is_some_and(|p| (p.0 - x).abs() < 40 && (p.1 - y).abs() < 40);
                        s.dijana = (!near && inside(s.on.get())).then_some((x, y));
                        redraw = true;
                    } else if y < s.size.1 - s.tall() {
                        doing = Some(Do::On);
                    }
                }
                Event::Key(k) => {
                    s.said = Txt::new();
                    match (esc, k) {
                        (0, 27) => esc = 1,
                        (1, b'[' | b'O') => (esc, code) = (2, 0),
                        (2, b'0'..=b'9') => code = code.wrapping_mul(10).wrapping_add(k - b'0'),
                        (2, _) => {
                            esc = 0;
                            match (k, code) {
                                (b'C' | b'B', _) | (b'~', 6) => doing = Some(Do::On),
                                (b'D' | b'A', _) | (b'~', 5) => doing = Some(Do::Back),
                                (b'H', _) | (b'~', 1) => go = Some(0),
                                (b'F', _) | (b'~', 4) => go = Some(usize::MAX),
                                _ => {}
                            }
                        }
                        (_, _) => {
                            esc = 0;
                            let number = core::mem::take(&mut typed);
                            match k {
                                b'0'..=b'9' => typed = (number * 10 + (k - b'0') as usize).min(9999),
                                b'\r' | b'\n' if number > 0 => go = Some(number - 1),
                                b'\r' | b'\n' | b' ' => doing = Some(Do::On),
                                8 | 0x7F => doing = Some(Do::Back),
                                b'n' | b'N' => doing = Some(Do::Strip),
                                b'l' | b'L' => doing = Some(Do::Look),
                                b'r' | b'R' => doing = Some(Do::Shape),
                                b't' | b'T' => doing = Some(Do::Soft),
                                b'p' | b'P' => doing = Some(Do::Pdf),
                                b'd' | b'D' => {
                                    let r = s.on.get();
                                    s.dijana =
                                        if s.dijana.is_some() { None } else { Some((r.0 + r.2 / 2, r.1 + r.3 / 2)) };
                                    redraw = true;
                                }
                                b'b' | b'B' => (s.black, redraw) = (!s.black, true),
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
            if doing.is_some() || go.is_some() {
                break;
            }
        }
        if esc == 1 && doing.is_none() && go.is_none() {
            ended = true;
        }
        let mut looks = d.looks.get();
        match doing {
            Some(Do::On) => go = Some(s.k + 1),
            Some(Do::Back) => go = Some(s.k.saturating_sub(1)),
            Some(Do::Look) => looks.plain = !looks.plain,
            Some(Do::Shape) => looks.four = !looks.four,
            Some(Do::Soft) => looks.still = !looks.still,
            Some(Do::Strip) => (s.strip, redraw, s.dijana) = (!s.strip, true, None),
            Some(Do::End) => ended = true,
            Some(Do::Pdf) => {
                let out = name(file);
                s.said = crate::quillcmd::said(d.pdf(out.as_str()), out.as_str(), false);
                (s.strip, redraw) = (true, true);
            }
            None => {}
        }
        if looks != d.looks.get() {
            let from = d.slide(s.k).from;
            let shape = looks.four != d.looks.get().four;
            d.looks.set(looks);
            looks.keep();
            if shape {
                d.list.borrow_mut().1 = 0;
                d.cut();
                s.k = (0..d.len()).find(|&k| d.slide(k).from == from).unwrap_or(0);
                shown = s.k;
            }
            redraw = true;
        }
        if let Some(k) = go {
            s.k = k.min(d.len() - 1);
            s.black = false;
            s.dijana = s.dijana.filter(|_| s.k == shown);
        }
        // The speaker's clock.
        let now = crate::gramwin::now_ms() / 1000;
        if s.strip && now != second {
            (second, redraw) = (now, true);
        }
        if s.k != shown && moves() && !looks.still {
            let dots = (s.size.0 * s.size.1 * 4) as usize;
            let mut two = Moment::new(dots).zip(Moment::new(dots));
            s.show(two.as_mut());
            (shown, redraw) = (s.k, false);
        } else if s.k != shown || redraw {
            s.show(None);
            (shown, redraw) = (s.k, false);
        }
        neo_rt::sleep(5);
    }
    if !full {
        let _ = win.full(false);
    }
    let (from, to) = (d.slide(s.k).from as usize, d.slide(s.k).to as usize);
    // The heading's words, after its marks.
    to - d.doc[from..to].trim_start_matches(['#', ' ', '\n']).len()
}

/// The file the slides go to.
fn name(file: &str) -> Txt {
    crate::quillcmd::renamed(file, crate::quillwin::tr_static("-slajdovi.pdf", "-slides.pdf"))
}

/// View › Slides in Quill's window: what it says after, when it can't.
pub fn in_quill(shell: &Shell, win: &Window, doc: &str, file: &str, at: usize) -> Result<usize, &'static str> {
    let word = crate::quillwin::tr_static;
    let d = Deck::new(shell, doc, crate::quillcmd::folder(file), Looks::now())
        .ok_or(word("Nema memorije.", "No memory."))?;
    if d.len() == 0 {
        return Err(word("Nema slajdova: dokument je prazan.", "No slides: the document is empty."));
    }
    Ok(run(win, &d, (crate::quillwin::w(), crate::quillwin::h()), at, file))
}

/// `QUILL SHOW …`.
pub fn command(shell: &Shell, arg: &str) {
    let mut looks = Looks::now();
    let (mut file, mut to) = (Txt::new(), Txt::new());
    let (mut pdf, mut list, mut set) = (false, false, false);
    let mut rest = arg;
    while let Some((w, quoted)) = crate::quillchart::word(&mut rest) {
        let is = |a: &str, b: &str| !quoted && (w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b));
        if !quoted && looks.word(w) {
            set = true;
        } else if is("pdf", "pdf") {
            pdf = true;
        } else if is("list", "spisak") {
            list = true;
        } else if is("to", "u") {
            to.push(crate::quillchart::word(&mut rest).map_or("", |x| x.0));
        } else if file.as_str().is_empty() {
            file.push(w);
        } else {
            return println!("QUILL SHOW: {}?", w);
        }
    }
    if set {
        looks.keep();
    }
    let file = file.as_str();
    if file.is_empty() {
        if !set {
            println!(
                "QUILL SHOW <{}> [LOOK|PLAIN] [16:9|4:3] [SOFT|STILL] [LIST | PDF [TO <x.pdf>]]",
                tr("fajl", "file")
            );
        }
        return;
    }
    if crate::quillcmd::kind_of(file) == Kind::Html {
        return println!("QUILL SHOW: {}", tr("za .md, .odt i .docx.", "for .md, .odt and .docx."));
    }
    let Some(Some(())) = crate::quillcmd::laid(shell, file, |s| {
        let d = Deck::new(shell, s.t, s.ty.folder, looks)?;
        if d.len() == 0 {
            println!("{}: {}", file, tr("nema slajdova, dokument je prazan.", "no slides, the document is empty."));
        } else if list {
            for k in 0..d.len() {
                let (mut notes, x) = (0, d.slide(k));
                d.notes(k, &mut |_| notes += 1);
                println!(
                    "{:3}  {}  ({} %, {}: {})",
                    k + 1,
                    d.title(k).as_str(),
                    FITS[x.fit as usize].0,
                    tr("beležaka", "notes"),
                    notes
                );
            }
        } else if pdf {
            let out = if to.as_str().is_empty() { name(file) } else { to };
            println!("{}", crate::quillcmd::said(d.pdf(out.as_str()), out.as_str(), false).as_str());
        } else {
            crate::drawer::close_window();
            let title = crate::quillwin::tr_static("Slajdovi", "Slides");
            match Window::open_sized(title, 640, 400, 1920, 1056) {
                Ok(win) => {
                    run(&win, &d, (640, 400), 0, file);
                    let _ = win.close();
                }
                Err(_) => {
                    println!("{}", tr("QUILL SHOW: bez stola reci i PDF.", "QUILL SHOW: with no desk say PDF too."))
                }
            }
        }
        Some(())
    }) else {
        return;
    };
}
