//! neo-print.library (Amiga alias `printer.device`), steps 708 to 710
//! (docs/ROADMAP-1.0.md, HP LaserJet printing), first part:
//!
//! - **708**: a printer's IEEE 1284 Device ID read (`MFG:HP;MDL:...;
//!   CMD:PCL,PJL,...`) and the table of known LaserJets with what they
//!   speak and their quirks (host-based "GDI" models need HP's firmware
//!   file, which Neo never ships).
//! - **709**: PJL job headers (job name on the printer's display, copies,
//!   duplex, EconoMode, resolution, paper) and PCL 5e raster pages
//!   (compression mode 2, TIFF PackBits), which every PCL LaserJet prints.
//! - **710**: Serbian text prints right: the text is drawn with Neo's own
//!   font (DejaVu Sans Mono, Latin and Cyrillic), never the printer's
//!   fonts, which lack č, ć, đ and Cyrillic; the Serbian test page.
//!
//! No allocation: the page is a 1-bit buffer the caller gives.
//!
//! Inspired by: HP PCL (Hewlett-Packard, 1984), PJL (Hewlett-Packard,
//! 1990s), IEEE 1284 Device ID (1994), Amiga printer.device and its
//! drivers (1985), CUPS and its model tables (1999).
#![no_std]

pub mod escl;
#[path = "../../neo-gfx/src/font.rs"]
mod font;
pub mod ipp;
pub mod models;
pub mod pclxl;
pub mod pwg;

#[cfg(test)]
mod tests;

pub const ALIAS: &str = "printer.device";
pub const VERSION: &str = "0.1";

/// The fields of an IEEE 1284 Device ID that matter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceId<'a> {
    pub maker: &'a str,
    pub model: &'a str,
    /// The page languages, comma separated (`PCL,PJL,POSTSCRIPT`).
    pub langs: &'a str,
    pub class: &'a str,
}

impl<'a> DeviceId<'a> {
    /// Reads `KEY:value;` pairs; the long and short key names both count.
    pub fn parse(s: &'a str) -> DeviceId<'a> {
        let mut d = DeviceId::default();
        for pair in s.split(';') {
            let Some((k, v)) = pair.split_once(':') else { continue };
            let k = k.trim();
            let v = v.trim();
            let is = |a: &str, b: &str| k.eq_ignore_ascii_case(a) || k.eq_ignore_ascii_case(b);
            if is("MFG", "MANUFACTURER") {
                d.maker = v;
            } else if is("MDL", "MODEL") {
                d.model = v;
            } else if is("CMD", "COMMAND SET") {
                d.langs = v;
            } else if is("CLS", "CLASS") {
                d.class = v;
            }
        }
        d
    }

    /// Whether the printer says it speaks `lang` (PCL, PCLXL, PJL, ...).
    pub fn speaks(&self, lang: &str) -> bool {
        self.langs.split(',').any(|l| l.trim().eq_ignore_ascii_case(lang))
    }
}

/// Paper sizes: name, PCL code, width and height in 1/300 inch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    A4,
    A5,
    Letter,
}

impl Paper {
    pub fn pcl(self) -> u32 {
        match self {
            Paper::A4 => 26,
            Paper::A5 => 25,
            Paper::Letter => 2,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Paper::A4 => "A4",
            Paper::A5 => "A5",
            Paper::Letter => "LETTER",
        }
    }
    /// The printable page at `dpi` (dots), a 1/6 inch margin off each side
    /// as LaserJets keep.
    pub fn dots(self, dpi: usize) -> (usize, usize) {
        let (w, h) = match self {
            Paper::A4 => (2480, 3508),
            Paper::A5 => (1748, 2480),
            Paper::Letter => (2550, 3300),
        };
        ((w - 100) * dpi / 300, (h - 100) * dpi / 300)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duplex {
    Off,
    LongEdge,
    ShortEdge,
}

/// What a job asks of the printer.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    pub job: &'a str,
    pub copies: u32,
    pub duplex: Duplex,
    pub econo: bool,
    pub dpi: usize,
    pub paper: Paper,
    /// PCL XL (PCL 6) instead of PCL 5e (step 630).
    pub xl: bool,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options { job: "Neo", copies: 1, duplex: Duplex::Off, econo: false, dpi: 300, paper: Paper::A4, xl: false }
    }
}

/// Bytes written into a buffer the caller gives; `full` once it overflows.
pub struct Out<'a> {
    buf: &'a mut [u8],
    pub len: usize,
    pub full: bool,
}

impl<'a> Out<'a> {
    pub fn new(buf: &'a mut [u8]) -> Out<'a> {
        Out { buf, len: 0, full: false }
    }
    pub fn put(&mut self, b: &[u8]) {
        if self.len + b.len() > self.buf.len() {
            self.full = true;
            return;
        }
        self.buf[self.len..self.len + b.len()].copy_from_slice(b);
        self.len += b.len();
    }
    pub fn num(&mut self, mut n: u64) {
        let mut d = [0u8; 20];
        let mut i = d.len();
        loop {
            i -= 1;
            d[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let digits: [u8; 20] = d;
        self.put(&digits[i..]);
    }
    pub fn bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

/// Universal Exit Language: leaves whatever language the printer was in.
pub const UEL: &[u8] = b"\x1B%-12345X";

/// The PJL job header and the switch to PCL.
pub fn pjl_begin(o: &Options, out: &mut Out) {
    out.put(UEL);
    out.put(b"@PJL JOB NAME = \"");
    // The printer's display has no Serbian letters: plain ASCII only.
    for c in o.job.chars().take(30) {
        let a = match c {
            'č' | 'ć' => 'c',
            'Č' | 'Ć' => 'C',
            'š' => 's',
            'Š' => 'S',
            'ž' => 'z',
            'Ž' => 'Z',
            'đ' => 'd',
            'Đ' => 'D',
            '"' => '\'',
            c if c.is_ascii() && !c.is_ascii_control() => c,
            _ => '?',
        };
        out.put(&[a as u8]);
    }
    out.put(b"\"\r\n@PJL SET COPIES = ");
    out.num(o.copies.clamp(1, 999) as u64);
    out.put(b"\r\n@PJL SET DUPLEX = ");
    out.put(if o.duplex == Duplex::Off { b"OFF" } else { b"ON" });
    if o.duplex != Duplex::Off {
        out.put(b"\r\n@PJL SET BINDING = ");
        out.put(if o.duplex == Duplex::LongEdge { b"LONGEDGE" } else { b"SHORTEDGE" });
    }
    out.put(b"\r\n@PJL SET ECONOMODE = ");
    out.put(if o.econo { b"ON" } else { b"OFF" });
    out.put(b"\r\n@PJL SET RESOLUTION = ");
    out.num(o.dpi as u64);
    out.put(b"\r\n@PJL SET PAPER = ");
    out.put(o.paper.name().as_bytes());
    if o.xl {
        out.put(b"\r\n@PJL ENTER LANGUAGE = PCLXL\r\n");
        pclxl::begin(o.dpi, out);
        return;
    }
    out.put(b"\r\n@PJL ENTER LANGUAGE = PCL\r\n");
    // PCL: reset, paper, duplex, copies, units.
    out.put(b"\x1BE\x1B&l");
    out.num(o.paper.pcl() as u64);
    out.put(b"a0o0E\x1B&l");
    out.num(match o.duplex {
        Duplex::Off => 0,
        Duplex::LongEdge => 1,
        Duplex::ShortEdge => 2,
    });
    out.put(b"S\x1B&l");
    out.num(o.copies.clamp(1, 999) as u64);
    out.put(b"X");
}

/// The end of the job: reset and back to PJL.
pub fn pjl_end(o: &Options, out: &mut Out) {
    if o.xl {
        pclxl::end(out);
    } else {
        out.put(b"\x1BE");
    }
    out.put(UEL);
    out.put(b"@PJL EOJ NAME = \"");
    let job: &str = o.job.split(|c: char| !c.is_ascii() || c == '"').next().unwrap_or("Neo");
    out.put(job.as_bytes());
    out.put(b"\"\r\n");
    out.put(UEL);
}

/// A 1-bit page (1 = black), rows `stride` bytes apart.
pub struct Page<'a> {
    pub w: usize,
    pub h: usize,
    pub stride: usize,
    pub bits: &'a mut [u8],
}

impl<'a> Page<'a> {
    /// A white page of `w` x `h` dots in `buf`; None when it does not fit.
    pub fn new(buf: &'a mut [u8], w: usize, h: usize) -> Option<Page<'a>> {
        let stride = w.div_ceil(8);
        let bits = buf.get_mut(..stride * h)?;
        bits.fill(0);
        Some(Page { w, h, stride, bits })
    }
    pub fn bytes_for(w: usize, h: usize) -> usize {
        w.div_ceil(8) * h
    }
    pub fn dot(&mut self, x: usize, y: usize) {
        if x < self.w && y < self.h {
            self.bits[y * self.stride + x / 8] |= 0x80 >> (x % 8);
        }
    }
    pub fn get(&self, x: usize, y: usize) -> bool {
        x < self.w && y < self.h && self.bits[y * self.stride + x / 8] & (0x80 >> (x % 8)) != 0
    }
    pub fn rect(&mut self, x: usize, y: usize, w: usize, h: usize) {
        for yy in y..(y + h).min(self.h) {
            for xx in x..(x + w).min(self.w) {
                self.dot(xx, yy);
            }
        }
    }
    pub fn frame(&mut self, x: usize, y: usize, w: usize, h: usize, t: usize) {
        self.rect(x, y, w, t);
        self.rect(x, y + h - t, w, t);
        self.rect(x, y, t, h);
        self.rect(x + w - t, y, t, h);
    }
    /// A grey box: `level` of 16 dots black in each 4 x 4 cell (an
    /// ordered dither, as laser printers do it).
    pub fn grey(&mut self, x: usize, y: usize, w: usize, h: usize, level: usize) {
        const BAYER: [[usize; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
        for yy in y..(y + h).min(self.h) {
            for xx in x..(x + w).min(self.w) {
                if BAYER[yy % 4][xx % 4] < level {
                    self.dot(xx, yy);
                }
            }
        }
    }
    /// Text in Neo's 8 x 16 font, each font pixel `scale` dots; returns the
    /// x after it. Characters the font lacks print as an open box, never
    /// silently dropped.
    pub fn text(&mut self, mut x: usize, y: usize, s: &str, scale: usize) -> usize {
        for ch in s.chars() {
            match font::CHARS.chars().position(|f| f == ch) {
                Some(i) => {
                    for (row, bits) in font::GLYPHS[i].iter().enumerate() {
                        for col in 0..8 {
                            if bits >> (7 - col) & 1 != 0 {
                                self.rect(x + col * scale, y + row * scale, scale, scale);
                            }
                        }
                    }
                }
                None => self.frame(x + scale, y + 3 * scale, 6 * scale, 11 * scale, scale.max(1)),
            }
            x += 8 * scale;
        }
        x
    }
    /// Characters of `s` the font has not got.
    pub fn missing(s: &str) -> usize {
        s.chars().filter(|&c| c != '\n' && !font::CHARS.contains(c)).count()
    }
}

/// TIFF PackBits (PCL compression mode 2) of one row; returns the length.
pub fn packbits(row: &[u8], out: &mut [u8]) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < row.len() {
        // A run of the same byte (at least 3 to be worth it).
        let mut run = 1;
        while i + run < row.len() && run < 128 && row[i + run] == row[i] {
            run += 1;
        }
        if run >= 3 {
            out[n] = (257 - run) as u8;
            out[n + 1] = row[i];
            n += 2;
            i += run;
            continue;
        }
        // Literal bytes until the next run of 3.
        let start = i;
        while i < row.len() && i - start < 128 {
            if i + 2 < row.len() && row[i] == row[i + 1] && row[i] == row[i + 2] {
                break;
            }
            i += 1;
        }
        let len = i - start;
        out[n] = (len - 1) as u8;
        out[n + 1..n + 1 + len].copy_from_slice(&row[start..i]);
        n += 1 + len;
    }
    n
}

/// One page in the job's language: PCL XL or PCL 5e raster.
pub fn job_page(o: &Options, page: &Page, out: &mut Out) {
    if o.xl {
        pclxl::page(page, o.paper, 1, out);
    } else {
        pcl_page(page, o.dpi, out);
    }
}

/// One page as PCL raster graphics (mode 2), then a form feed. Blank rows
/// at the end are left out (the printer moves on by itself).
pub fn pcl_page(page: &Page, dpi: usize, out: &mut Out) {
    let last = (0..page.h).rev().find(|&y| page.bits[y * page.stride..(y + 1) * page.stride].iter().any(|&b| b != 0));
    out.put(b"\x1B*t");
    out.num(dpi as u64);
    out.put(b"R\x1B*p0x0Y\x1B*r");
    out.num(page.w as u64);
    out.put(b"s1A\x1B*b2M");
    let mut packed = [0u8; 1024];
    if let Some(last) = last {
        for y in 0..=last {
            let row = &page.bits[y * page.stride..(y + 1) * page.stride];
            // The row's last black byte: the rest is white anyway.
            let used = row.iter().rposition(|&b| b != 0).map_or(0, |p| p + 1);
            let mut at = 0;
            let mut len = 0;
            // Packed in pieces of 512 bytes so the buffer always holds them.
            let mut piece = [0u8; 1100];
            while at < used {
                let end = (at + 512).min(used);
                let k = packbits(&row[at..end], &mut packed);
                piece[len..len + k].copy_from_slice(&packed[..k]);
                len += k;
                at = end;
                if len > 900 {
                    break;
                }
            }
            if at < used {
                // A row that packs badly: sent unpacked (mode 0) instead.
                out.put(b"\x1B*b0M\x1B*b");
                out.num(used as u64);
                out.put(b"W");
                out.put(&row[..used]);
                out.put(b"\x1B*b2M");
                continue;
            }
            out.put(b"\x1B*b");
            out.num(len as u64);
            out.put(b"W");
            out.put(&piece[..len]);
        }
    }
    out.put(b"\x1B*rB\x0C");
}

/// The Serbian test page (step 710): both scripts, the letters printers'
/// own fonts lack, a grey scale and the page margin.
pub fn test_page(page: &mut Page, dpi: usize, english: bool) {
    let s = dpi / 100; // font pixel: 1/100 inch
    let (w, h) = (page.w, page.h);
    page.frame(0, 0, w, h, s.max(1) * 2);
    let mut y = 30 * s;
    let x = 30 * s;
    let big = 2 * s;
    page.text(x, y, if english { "Neo test page" } else { "Neo probna strana" }, big);
    y += 40 * s;
    let lines: [&str; 6] = [
        "Latinica: Ђурђевдан? Ne - Đurđevdan, Šećer, Džep, Čačak, Ćuprija, Žabalj",
        "Ћирилица: Ђурђевдан, Шећер, Џеп, Чачак, Ћуприја, Жабаљ, Љубовија, Њива",
        "ABCČĆDDžĐEFGHIJKLLjMNNjOPRSŠTUVZŽ  abcčćdđefghijklmnoprsštuvzž",
        "АБВГДЂЕЖЗИЈКЛЉМНЊОПРСТЋУФХЦЧЏШ  абвгдђежзијклљмнњопрстћуфхцчџш",
        "0123456789 !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~",
        "Neo Boing Platinum OS: neo-print.library (printer.device)",
    ];
    for l in lines {
        page.text(x, y, l, s);
        y += 22 * s;
    }
    y += 10 * s;
    page.text(x, y, if english { "Grey scale (0 to 100 %):" } else { "Skala sive (0 do 100 %):" }, s);
    y += 22 * s;
    for k in 0..=16 {
        let bx = x + k * 40 * s;
        page.grey(bx, y, 36 * s, 36 * s, k);
        page.frame(bx, y, 36 * s, 36 * s, 1);
    }
    y += 50 * s;
    page.text(
        x,
        y,
        if english {
            "The frame is the edge of the printable page (1/6 inch in from the paper)."
        } else {
            "Okvir je ivica dela strane koji se štampa (1/6 inča od ivice papira)."
        },
        s,
    );
}
