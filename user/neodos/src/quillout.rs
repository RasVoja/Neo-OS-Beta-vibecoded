//! Quill on paper and in PDF (steps 1602 and 1609): the same rows the
//! page view shows, with the fonts put into the file, so a PDF looks the
//! same everywhere, and as a job for a PCL LaserJet at 300 or 600 dpi.
//!
//! End user: *Export › PDF* and *Print…* give what is on the screen.
//! Power user: `QUILL EXPORT <file> PDF`, `QUILL PRINT <file> [PAGES 1-3]
//! [600] [TO <file.pcl>]`.
//!
//! Inspired by: Adobe PDF (1993), TeX's dvi files (1979), the Amiga's
//! printer.device (1985).

use crate::quillfont;
use crate::quillpaper::{self, Place, Set};
use crate::quillpics::{self, Moment};
use crate::{tr, Shell, Txt};
use core::fmt::Write;
use neo_font::draw::{subset, Used};
use neo_gfx::{contrast, Canvas};
use neo_page::rich::{Border, Style};
use neo_page::sheet::{self, Face, Line, Types, GAP};
use neo_page::{What, COLOR};

/// Room in front of the file for its path (as the system wants a file).
const PATH: usize = 256;
/// Three to a page, and the fonts and pictures: some 1 900 pages.
const MOST_OBJECTS: usize = 6000;
const MOST_PICTURES: usize = 40;

struct Out<'b> {
    b: &'b mut [u8],
    n: usize,
    full: bool,
    /// Twips are this many thousandths of what they say (links of slides).
    by: i32,
}

impl Out<'_> {
    fn raw(&mut self, d: &[u8]) {
        match self.b.get_mut(self.n..self.n + d.len()) {
            Some(to) => {
                to.copy_from_slice(d);
                self.n += d.len();
            }
            None => self.full = true,
        }
    }
    /// Hundredths: 1234 as `12.34`.
    fn num(&mut self, v: i32) {
        let mut t = Txt::new();
        neo_page::rich::hundredths(v, &mut |s| t.push(s));
        self.raw(t.as_str().as_bytes());
        self.raw(b" ");
    }
    /// Twips as points.
    fn pt(&mut self, tw: i32) {
        self.num(if self.by == 1000 { tw * 5 } else { (tw as i64 * 5 * self.by as i64 / 1000) as i32 });
    }
    fn color(&mut self, c: u32, op: &str) {
        for s in [16, 8, 0] {
            self.num(((c >> s & 255) * 100 / 255) as i32);
        }
        self.raw(op.as_bytes());
        self.raw(b"\n");
    }
    fn packed(&mut self, d: &[u8]) -> bool {
        // A zlib stream: its head, deflate, and the Adler sum.
        self.raw(&[0x78, 0x9C]);
        let Some(n) = neo_zip::deflate::compress(d, &mut self.b[self.n..]) else {
            self.full = true;
            return false;
        };
        self.n += n;
        let (mut a, mut b) = (1u32, 0u32);
        for part in d.chunks(5000) {
            for x in part {
                a += *x as u32;
                b += a;
            }
            a %= 65521;
            b %= 65521;
        }
        self.raw(&(b << 16 | a).to_be_bytes());
        true
    }
}

impl Write for Out<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.raw(s.as_bytes());
        Ok(())
    }
}

/// Where each object of the PDF begins.
struct Objects {
    at: [u32; MOST_OBJECTS],
    n: usize,
}

impl Objects {
    fn take(&mut self) -> usize {
        self.n += 1;
        self.n.min(MOST_OBJECTS - 1)
    }
    fn begin(&mut self, k: usize, o: &mut Out) {
        self.at[k] = o.n as u32;
        let _ = write!(o, "{} 0 obj\n", k);
    }
    /// A stream packed with deflate; `more` goes in its dictionary.
    fn stream(&mut self, k: usize, o: &mut Out, data: &[u8], more: &str) {
        // The length comes after, in an object of its own.
        let len = self.take();
        self.begin(k, o);
        let _ = write!(o, "<< /Length {} 0 R /Filter /FlateDecode {} >>\nstream\n", len, more);
        let from = o.n;
        o.packed(data);
        let n = o.n - from;
        let _ = write!(o, "\nendstream\nendobj\n");
        self.begin(len, o);
        let _ = write!(o, "{}\nendobj\n", n);
    }
}

/// The letters a font of the file has: glyph and sign.
#[derive(Clone, Copy)]
struct Sign {
    font: u8,
    glyph: u16,
    /// What it says: more than one letter when they grew together.
    ch: [char; 3],
}

struct Book<'a> {
    used: &'a mut [Used],
    signs: &'a mut [Sign],
    signs_n: usize,
    pics: [Txt; MOST_PICTURES],
    pics_n: usize,
}

impl Book<'_> {
    fn sign(&mut self, font: usize, glyph: u16, ch: [char; 3]) {
        if !self.used[font].has(glyph) {
            self.used[font].add(glyph);
            if let Some(s) = self.signs.get_mut(self.signs_n) {
                *s = Sign { font: font as u8, glyph, ch };
                self.signs_n += 1;
            }
        }
    }
    fn picture(&mut self, path: &Txt) -> Option<usize> {
        if let Some(k) = self.pics[..self.pics_n].iter().position(|p| p.as_str() == path.as_str()) {
            return Some(k);
        }
        let k = self.pics_n;
        *self.pics.get_mut(k)? = *path;
        self.pics_n += 1;
        Some(k)
    }
}

/// A page being written: its contents and its links.
struct Sheet<'p> {
    c: Out<'p>,
    links: Out<'p>,
    /// The page's height, and where it is in the document.
    tall: i32,
    y0: i32,
}

impl Sheet<'_> {
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.c.color(color, "rg");
        self.c.pt(x);
        self.c.pt(self.tall - (y - self.y0) - h);
        self.c.pt(w);
        self.c.pt(h);
        self.c.raw(b"re f\n");
    }
    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.c.color(color, "RG");
        self.c.raw(b"0.5 w ");
        self.c.pt(x);
        self.c.pt(self.tall - (y - self.y0) - h);
        self.c.pt(w);
        self.c.pt(h);
        self.c.raw(b"re S\n");
    }

    /// Letters of one face, each with its place; `y` is their line.
    fn words(&mut self, book: &mut Book, f: &Face, y: i32, letters: &mut dyn Iterator<Item = (char, i32)>) {
        let size = f.half as i32 * 10;
        let yy = self.tall - (y - self.y0);
        let mut now: Option<usize> = None;
        // Where the pen is after the last letter, in 1/64 twips.
        let mut pen = 0i64;
        let mut ahead = [letters.next(), letters.next(), letters.next()];
        let mut step = || {
            let now = ahead[0];
            ahead = [ahead[1], ahead[2], letters.next()];
            (now, ahead)
        };
        while let (Some((ch, x)), then) = step() {
            if quillfont::unseen(ch) || matches!(ch, '\t' | '\n' | neo_page::OBJECT) {
                continue;
            }
            let next = then[..2].iter().map_while(|l| l.map(|l| l.0));
            let mut says = [ch, '\0', '\0'];
            let (k, g) = match quillfont::grown(f, core::iter::once(ch).chain(next.clone())) {
                Some((k, g, n)) => {
                    for (s, c) in says[1..n].iter_mut().zip(next) {
                        *s = c;
                        step();
                    }
                    (k, g)
                }
                None => quillfont::find(f, ch),
            };
            let Some(o) = quillfont::outline(k) else { continue };
            if now != Some(k) {
                if now.is_some() {
                    self.c.raw(b"] TJ ET\n");
                }
                now = Some(k);
                self.c.color(f.color, "rg");
                let (thick, lean) = quillfont::lacks(f, k);
                if thick {
                    // Quill thickens the regular letters, here as there.
                    self.c.color(f.color, "RG");
                    self.c.num((size * 5 / 24).max(10));
                    self.c.raw(b"w 2 Tr ");
                } else {
                    self.c.raw(b"0 Tr ");
                }
                let _ = write!(self.c, "BT /F{} ", k);
                self.c.pt(size);
                let _ = write!(self.c, "Tf 1 0 {} 1 ", if lean { "0.21" } else { "0" });
                self.c.pt(x);
                self.c.pt(yy);
                self.c.raw(b"Tm [");
                pen = x as i64 * 64;
            }
            // In 1/1000 of the size: how far the pen must go back.
            let back = (pen - x as i64 * 64) * 1000 / (size as i64 * 64);
            if back != 0 {
                let _ = write!(self.c, "{}", back);
            }
            pen = pen - back * size as i64 * 64 / 1000 + o.advance(g) as i64 * size as i64 * 64 / o.em as i64;
            let _ = write!(self.c, "<{:04X}>", g);
            book.sign(k, g, says);
        }
        if now.is_some() {
            self.c.raw(b"] TJ ET\n");
        }
    }

    fn say(&mut self, book: &mut Book, s: &Set, f: &Face, t: &str, x: i32, y: i32) {
        let mut x = x;
        self.words(
            book,
            f,
            y,
            &mut t.chars().map(|ch| {
                let at = x;
                x += s.ty.wide(f, ch);
                (ch, at)
            }),
        );
    }

    fn row(&mut self, book: &mut Book, s: &Set, r: &Line) {
        let (ax, ay, aw, ah) = r.around;
        let (left, wide) = (s.paper.left, s.paper.wide());
        match r.block.what {
            What::Code => self.fill(left, r.y, wide, r.h, 0xEFEDE8),
            _ if r.style == Style::Note => {
                self.fill(left, r.y, wide, r.h, s.sheet.get(Style::Note).mark.unwrap_or(0xFFF6D8));
                self.fill(left, r.y, 45, r.h, 0xE0B84C);
            }
            What::Quote => self.fill(r.x - 135, r.y, 30, r.h, 0xB8B4AA),
            What::Cell { head, .. } if r.first => {
                if head && r.border != Border::None {
                    self.fill(ax, ay, aw, ah, 0xEDEBE5);
                }
                match r.border {
                    Border::Full => self.frame(ax, ay, aw, ah, 0x606060),
                    Border::Light => self.frame(ax, ay, aw, ah, 0xD0D0D0),
                    _ => {}
                }
            }
            What::Item { number, tick, .. } if r.first => {
                let base = r.y + r.base;
                let size = r.face.half as i32 * 10;
                if tick > 0 {
                    let d = size * 7 / 10;
                    self.frame(r.x - 320, base - d, d, d, 0x1a1a1a);
                    if tick == 2 {
                        self.c.color(0x2F6FD0, "RG");
                        self.c.raw(b"1.5 w ");
                        for (k, (x, y)) in [(2, 5), (4, 8), (8, 2)].into_iter().enumerate() {
                            self.c.pt(r.x - 320 + d * x / 10);
                            self.c.pt(self.tall - (base - d - self.y0) - d * y / 10);
                            self.c.raw(if k == 0 { b"m " } else { b"l " });
                        }
                        self.c.raw(b"S\n");
                    }
                } else {
                    let mut t = Txt::new();
                    if number > 0 {
                        let _ = write!(t, "{}.", number);
                    } else {
                        t.push("•");
                    }
                    let long: i32 = t.as_str().chars().map(|ch| s.ty.wide(&r.face, ch)).sum();
                    self.say(book, s, &r.face, t.as_str(), r.x - 120 - long, base);
                }
            }
            _ => {}
        }
        if r.block.what.is_object() {
            return self.object(book, s, r);
        }
        // What is behind the letters.
        for p in r.letters {
            if p.face.mark & COLOR != 0 && r.style != Style::Note {
                let half = p.face.half as i32;
                self.fill(p.x, r.y + r.base - half * 9, p.w, half * 12, p.face.mark & 0xFFFFFF);
            } else if p.l.look.code && r.block.what != What::Code {
                self.fill(p.x, r.y, p.w, r.h, 0xEFEDE8);
            }
        }
        let mut k = 0;
        while k < r.letters.len() {
            let f = r.letters[k].face;
            let n = r.letters[k..].iter().take_while(|p| p.face == f).count();
            let run = &r.letters[k..k + n];
            let y = r.y + r.base - sheet::lift(&f);
            self.words(book, &f, y, &mut run.iter().map(|p| (p.l.ch, p.x)));
            let (from, to) = (run[0].x, run[n - 1].x + run[n - 1].w);
            let thick = (f.half as i32 * 10 / 14).max(10);
            if f.under {
                self.fill(from, y + thick, to - from, thick, f.color);
            }
            if f.strike {
                self.fill(from, y - f.half as i32 * 5 / 2, to - from, thick, f.color);
            }
            if run[0].l.look.link {
                if let Some(a) = neo_page::address(s.t, s.kind, run[0].l.at).filter(|a| a.contains(':')) {
                    self.links.raw(b"<< /Type /Annot /Subtype /Link /Border [0 0 0] /Rect [");
                    let top = self.tall - (r.y - self.y0);
                    self.links.pt(from);
                    self.links.pt(top - r.h);
                    self.links.pt(to);
                    self.links.pt(top);
                    self.links.raw(b"] /A << /S /URI /URI (");
                    for b in a.bytes().filter(|b| !matches!(b, b'(' | b')' | b'\\') && b.is_ascii_graphic()) {
                        self.links.raw(&[b]);
                    }
                    self.links.raw(b") >> >>\n");
                }
            }
            k += n;
        }
        if r.hyphen {
            if let Some(p) = r.letters.last() {
                self.say(book, s, &p.face, "-", p.x + p.w, r.y + r.base);
            }
        }
    }

    fn object(&mut self, book: &mut Book, s: &Set, r: &Line) {
        let (ax, ay, aw, ah) = r.around;
        match r.block.what {
            What::Rule => self.fill(ax, ay + ah / 2, aw, 12, 0x7A7A7A),
            What::Picture => {
                let (file, words) = neo_page::picture(s.t, s.kind, &r.block);
                let path = quillfont::beside(s.ty.folder, file);
                let own = if words.is_empty() { ah } else { ah - sheet::CAPTION };
                let there = quillpics::size(s.ty.shell, path.as_str()).and_then(|_| book.picture(&path));
                let f = quillpaper::caption(s);
                match there {
                    Some(k) => {
                        self.c.raw(b"q ");
                        self.c.pt(aw);
                        self.c.raw(b"0 0 ");
                        self.c.pt(own);
                        self.c.pt(ax);
                        self.c.pt(self.tall - (ay - self.y0) - own);
                        let _ = write!(self.c, "cm /P{} Do Q\n", k);
                    }
                    None => {
                        self.frame(ax, ay, aw, own, 0xB8B4AA);
                        self.say(book, s, &f, file, ax + 120, ay + 300);
                    }
                }
                if !words.is_empty() {
                    let long: i32 = words.chars().map(|ch| s.ty.wide(&f, ch)).sum();
                    self.say(book, s, &f, words, ax + (aw - long) / 2, ay + ah - 80);
                }
            }
            _ => {
                self.frame(ax, ay, aw, ah, 0xB8B4AA);
                let first = s.t[r.block.outer.0..r.block.outer.1].lines().next().unwrap_or("");
                let cut = first.char_indices().nth(70).map_or(first.len(), |k| k.0);
                self.say(book, s, &quillpaper::caption(s), &first[..cut], ax + 120, ay + 220);
            }
        }
    }
}

/// The fonts' names in the file have no spaces.
fn ps_name(k: usize) -> Txt {
    let mut t = Txt::new();
    t.push("NEOQLL+");
    for ch in quillfont::face_name(k).chars().filter(|c| c.is_ascii_alphanumeric()) {
        t.push(ch.encode_utf8(&mut [0; 4]));
    }
    t
}

/// The look's colour on a slide: where, and which.
pub type Band = ((i32, i32, i32, i32), u32);
/// Slide `k` of a deck to the function given: its text laid out, which page
/// of it, and the colour behind it (step 1690).
pub type Slides<'f> = &'f mut dyn FnMut(i32, &mut dyn FnMut(&Set, i32, Option<Band>));

/// The document as a PDF in `file`: how many pages and bytes.
pub fn pdf(s: &Set, file: &str) -> Option<(i32, usize)> {
    written(s, None, file)
}

/// `n` slides, one to a page as large as the paper of `s`.
pub fn deck(s: &Set, n: i32, file: &str, slides: Slides) -> Option<(i32, usize)> {
    written(s, Some((n, slides)), file)
}

fn written(s: &Set, slides: Option<(i32, Slides)>, file: &str) -> Option<(i32, usize)> {
    let mut all = Moment::new(12 << 20)?;
    let mut page = Moment::new(1 << 20)?;
    let mut links = Moment::new(64 << 10)?;
    let mut work = Moment::new(4 << 20)?;
    let mut fonts = Moment::new(quillfont::FACES * core::mem::size_of::<Used>())?;
    let mut signs = Moment::new(4096 * core::mem::size_of::<Sign>())?;
    let mut table = Moment::new(core::mem::size_of::<Objects>())?;
    // Safe: each block is page aligned, zeroed and long enough, and zeroes
    // are a good value of all three.
    let (used, signs, obj) = unsafe {
        (
            core::slice::from_raw_parts_mut(fonts.as_mut_ptr() as *mut Used, quillfont::FACES),
            core::slice::from_raw_parts_mut(signs.as_mut_ptr() as *mut Sign, 4096),
            &mut *(table.as_mut_ptr() as *mut Objects),
        )
    };
    let mut book = Book { used, signs, signs_n: 0, pics: [Txt::new(); MOST_PICTURES], pics_n: 0 };
    let mut o = Out { b: &mut all[PATH..], n: 0, full: false, by: 1000 };
    let p = &s.paper;
    let pages = slides.as_ref().map_or_else(|| s.pages(), |x| x.0).min(MOST_OBJECTS as i32 / 3 - 100);
    let title = crate::quillstyle::title(s.t);
    // 1 the catalogue, 2 the pages, 3 what they use, 4 about it.
    obj.n = 4 + pages as usize;
    o.raw(b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n");
    let mut now = 0;
    let mut sheet = Sheet {
        c: Out { b: &mut page, n: 0, full: false, by: 1000 },
        links: Out { b: &mut links, n: 0, full: false, by: 1000 },
        tall: p.h,
        y0: 0,
    };
    let finish = |sheet: &mut Sheet, book: &mut Book, o: &mut Out, obj: &mut Objects, k: i32| {
        (sheet.y0, sheet.tall) = (0, p.h);
        if !(p.first && k == 0) {
            quillpaper::headers(s, k, pages, title, &mut |f, t, x, y| sheet.say(book, s, f, t, x, y));
        }
        let c = obj.take();
        obj.stream(c, o, &sheet.c.b[..sheet.c.n], "");
        obj.begin(5 + k as usize, o);
        o.raw(b"<< /Type /Page /Parent 2 0 R /Resources 3 0 R /MediaBox [0 0 ");
        o.pt(p.w);
        o.pt(p.h);
        let _ = write!(o, "] /Contents {} 0 R", c);
        if sheet.links.n > 0 {
            o.raw(b" /Annots [");
            o.raw(&sheet.links.b[..sheet.links.n]);
            o.raw(b"]");
        }
        o.raw(b" >>\nendobj\n");
        o.full |= sheet.c.full;
        (sheet.c.n, sheet.links.n) = (0, 0);
    };
    if let Some((_, f)) = slides {
        while now < pages {
            f(now, &mut |x, page, band| {
                let q = &x.paper;
                sheet.tall = p.h;
                if let Some(((x, y, w, h), ink)) = band {
                    sheet.fill(x, y, w, h, ink);
                }
                // The slide is laid out on a paper of its own size.
                let by = (p.w as i64 * 100_000 / q.w as i64) as i32;
                sheet.links.by = by / 100;
                let _ = write!(
                    sheet.c,
                    "q {}.{:05} 0 0 {}.{:05} 0 0 cm\n",
                    by / 100_000,
                    by % 100_000,
                    by / 100_000,
                    by % 100_000
                );
                sheet.tall = q.h;
                quillpaper::headers(x, page, pages, "", &mut |f, t, tx, y| sheet.say(&mut book, x, f, t, tx, y));
                sheet.y0 = page * (q.h + GAP);
                x.lay(&mut |r| {
                    if r.page == page {
                        sheet.row(&mut book, x, r);
                    }
                });
                sheet.c.raw(b"Q\n");
                sheet.links.by = 1000;
            });
            finish(&mut sheet, &mut book, &mut o, obj, now);
            now += 1;
        }
    } else {
        s.lay(&mut |r| {
            while now < r.page && now + 1 < pages {
                finish(&mut sheet, &mut book, &mut o, obj, now);
                now += 1;
            }
            sheet.y0 = now * (p.h + GAP);
            sheet.row(&mut book, s, r);
        });
    }
    while now < pages {
        finish(&mut sheet, &mut book, &mut o, obj, now);
        now += 1;
    }
    // The fonts, each with only the letters used.
    let mut first = [0u16; quillfont::FACES];
    for k in 0..quillfont::FACES {
        if !book.signs[..book.signs_n].iter().any(|x| x.font as usize == k) {
            continue;
        }
        let f = quillfont::outline(k)?;
        let n = subset(f, &mut book.used[k], &mut work)?;
        let (top, cid, about, data, uni) = (obj.take(), obj.take(), obj.take(), obj.take(), obj.take());
        first[k] = top as u16;
        let mut more = Txt::new();
        let _ = write!(more, "/Length1 {}", n);
        obj.stream(data, &mut o, &work[..n], more.as_str());
        let name = ps_name(k);
        let em = |v: i32| v * 1000 / f.em;
        obj.begin(about, &mut o);
        let _ = write!(
            o,
            "<< /Type /FontDescriptor /FontName /{} /Flags 4 /FontBBox [-500 {} 2000 {}] /ItalicAngle 0 /Ascent {} /Descent {} /CapHeight 700 /StemV 80 /FontFile2 {} 0 R >>\nendobj\n",
            name.as_str(),
            -em(f.down),
            em(f.up),
            em(f.up),
            -em(f.down),
            data
        );
        obj.begin(cid, &mut o);
        let _ = write!(
            o,
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {} 0 R /CIDToGIDMap /Identity /DW 500 /W [",
            name.as_str(),
            about
        );
        let mine = || book.signs[..book.signs_n].iter().filter(move |x| x.font as usize == k);
        for x in mine() {
            let _ = write!(o, "{} [{}] ", x.glyph, em(f.advance(x.glyph)));
        }
        o.raw(b"] >>\nendobj\n");
        obj.begin(top, &mut o);
        let _ = write!(
            o,
            "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H /DescendantFonts [{} 0 R] /ToUnicode {} 0 R >>\nendobj\n",
            name.as_str(),
            cid,
            uni
        );
        // Which letter each sign is, so the text can be found and copied.
        let mut u = Out { b: &mut work, n: 0, full: false, by: 1000 };
        u.raw(b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /Neo def /CMapType 2 def\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n");
        let mut left = mine().count();
        let mut it = mine();
        while left > 0 {
            let n = left.min(100);
            let _ = write!(u, "{} beginbfchar\n", n);
            for x in it.by_ref().take(n) {
                let _ = write!(u, "<{:04X}> <", x.glyph);
                for ch in x.ch.into_iter().filter(|c| *c != '\0') {
                    for c in ch.encode_utf16(&mut [0; 2]) {
                        let _ = write!(u, "{:04X}", c);
                    }
                }
                u.raw(b">\n");
            }
            u.raw(b"endbfchar\n");
            left -= n;
        }
        u.raw(b"endcmap CMapName currentdict /CMap defineresource pop end end\n");
        let n = u.n;
        obj.stream(uni, &mut o, &work[..n], "");
    }
    // The pictures: a JPEG as it is, others as their dots.
    let mut pics = [0u16; MOST_PICTURES];
    for k in 0..book.pics_n {
        let path = book.pics[k];
        let k2 = obj.take();
        pics[k] = k2 as u16;
        let kept = quillpics::file(s.ty.shell, path.as_str());
        let jpeg = kept.as_ref().and_then(|(d, n)| neo_jpeg::info(&d[..*n]).ok().map(|i| (i, &d[..*n])));
        if let Some((i, d)) = jpeg {
            obj.begin(k2, &mut o);
            // How many colours, from the frame's own head.
            let grey = frame_parts(d) == 1;
            let _ = write!(
                o,
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /{} /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                i.width,
                i.height,
                if grey { "DeviceGray" } else { "DeviceRGB" },
                d.len()
            );
            o.raw(d);
            o.raw(b"\nendstream\nendobj\n");
            continue;
        }
        let (px, w, h) = quillpics::pixels(s.ty.shell, path.as_str()).unwrap_or((&[0xE9E7E2], 1, 1));
        if w * h * 3 > work.len() {
            continue;
        }
        for (to, x) in work.chunks_exact_mut(3).zip(px) {
            to.copy_from_slice(&[(x >> 16) as u8, (x >> 8) as u8, *x as u8]);
        }
        let mut more = Txt::new();
        let _ = write!(
            more,
            "/Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8",
            w, h
        );
        obj.stream(k2, &mut o, &work[..w * h * 3], more.as_str());
    }
    obj.begin(3, &mut o);
    o.raw(b"<< /Font <<");
    for (k, f) in first.iter().enumerate().filter(|f| *f.1 > 0) {
        let _ = write!(o, " /F{} {} 0 R", k, f);
    }
    o.raw(b" >> /XObject <<");
    for (k, x) in pics[..book.pics_n].iter().enumerate() {
        let _ = write!(o, " /P{} {} 0 R", k, x);
    }
    o.raw(b" >> >>\nendobj\n");
    obj.begin(4, &mut o);
    o.raw(b"<< /Producer (Neo Quill) /Title <FEFF");
    for c in title.encode_utf16() {
        let _ = write!(o, "{:04X}", c);
    }
    o.raw(b"> >>\nendobj\n");
    obj.begin(1, &mut o);
    o.raw(b"<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    obj.begin(2, &mut o);
    let _ = write!(o, "<< /Type /Pages /Count {} /Kids [", pages);
    for k in 0..pages {
        let _ = write!(o, "{} 0 R ", 5 + k);
    }
    o.raw(b"] >>\nendobj\n");
    let xref = o.n;
    let n = obj.n;
    if n >= MOST_OBJECTS || o.full {
        return None;
    }
    let _ = write!(o, "xref\n0 {}\n0000000000 65535 f \n", n + 1);
    for a in &obj.at[1..=n] {
        let _ = write!(o, "{:010} 00000 n \n", a);
    }
    let _ = write!(o, "trailer\n<< /Size {} /Root 1 0 R /Info 4 0 R >>\nstartxref\n{}\n%%EOF\n", n + 1, xref);
    let n = o.n;
    if o.full {
        return None;
    }
    put(s.ty.shell, file, &mut all, n).then_some((pages, n))
}

/// The parts of a JPEG's frame: 1 grey, 3 colour.
fn frame_parts(d: &[u8]) -> u8 {
    let mut at = 2;
    while at + 9 < d.len() && d[at] == 0xFF {
        let m = d[at + 1];
        if matches!(m, 0xC0..=0xCF) && !matches!(m, 0xC4 | 0xC8 | 0xCC) {
            return d[at + 9];
        }
        at += 2 + u16::from_be_bytes([d[at + 2], d[at + 3]]) as usize;
    }
    3
}

/// Writes `all[PATH..PATH + n]` as `file`, its path right in front.
fn put(shell: &Shell, file: &str, all: &mut [u8], n: usize) -> bool {
    let Some((v, path)) = shell.resolve(file) else {
        neo_rt::println!("{}: {}", file, tr("nema takvog diska.", "no such volume.").as_str());
        return false;
    };
    if path.len() > PATH {
        return false;
    }
    let from = PATH - path.len();
    all[from..PATH].copy_from_slice(path.as_bytes());
    match neo_rt::put(crate::VOLUMES[v].1, &all[from..PATH + n], path.len()) {
        Ok(_) => true,
        Err(e) => {
            Shell::say_write_error(file, e);
            false
        }
    }
}

/// Pages `from` to `to` (from 1) as a PCL job in `file`; how many pages
/// and bytes.
pub fn print(s: &Set, file: &str, from: i32, to: i32, dpi: usize) -> Option<(i32, usize)> {
    use neo_print::{Options, Page, Paper};
    let p = &s.paper;
    let turned = p.landscape();
    let paper = [Paper::A4, Paper::Letter, Paper::A5][p.size().min(2)];
    let o = Options { dpi, paper, job: "Neo Quill", ..Options::default() };
    let (w, h) = paper.dots(dpi);
    // Drawn as it lies on the screen; a page on its side is turned after.
    let (cw, ch) = if turned { (h, w) } else { (w, h) };
    let band = (3_900_000 / cw).min(ch);
    let mut colour = Moment::new(cw * band * 4)?;
    let mut bits = Moment::new(Page::bytes_for(w, h))?;
    let mut all = Moment::new(12 << 20)?;
    let mut out = neo_print::Out::new(&mut all[PATH..]);
    // Safe: page aligned, `cw * band` dots long, used only here.
    let c = unsafe { Canvas::new(colour.as_mut_ptr() as *mut u32, cw as i32, band as i32) };
    let pages = s.pages();
    let place = Place::at_dpi(dpi as i32);
    // On paper there is no other contrast.
    let mode = contrast::mode();
    contrast::set(0);
    neo_print::pjl_begin(&o, &mut out);
    let mut made = 0;
    for k in (from.max(1) - 1)..to.min(pages) {
        let mut page = Page::new(&mut bits, w, h)?;
        let mut y = 0;
        while y < ch {
            c.set_clip((0, 0, cw as i32, band as i32));
            c.paint(0, 0, cw as i32, band as i32, 0xFFFFFF);
            // The printer does not print the sheet's very edge: its dots
            // begin a sixth of an inch in.
            let edge = (dpi / 6) as i32;
            place.sheet(&c, s, k, pages, (-edge, -edge - y as i32));
            for yy in 0..band.min(ch - y) {
                for x in 0..cw {
                    const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
                    let v = c.get(x as i32, yy as i32);
                    if v & 0xFFFFFF == 0xFFFFFF {
                        continue;
                    }
                    let light = ((v >> 16 & 255) * 77 + (v >> 8 & 255) * 150 + (v & 255) * 29) >> 8;
                    let ty = y + yy;
                    if light < 90 || (255 - light) * 16 / 255 > BAYER[ty % 4][x % 4] {
                        if turned {
                            page.dot(w - 1 - ty, x);
                        } else {
                            page.dot(x, ty);
                        }
                    }
                }
            }
            y += band;
        }
        neo_print::job_page(&o, &page, &mut out);
        made += 1;
        if out.full {
            break;
        }
    }
    contrast::set(mode);
    neo_print::pjl_end(&o, &mut out);
    let (n, full) = (out.len, out.full);
    if full || made == 0 {
        return None;
    }
    put(s.ty.shell, file, &mut all, n).then_some((made, n))
}
