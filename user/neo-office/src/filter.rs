//! What a document filter and the system say to each other (step 1667).
//!
//! A filter is an ordinary program, `LIBS:filters/<name>.filter`, with a
//! few lines beside it that say what it reads (`<name>.format`). It gets
//! one thing: a piece of memory as its handle 0, with the document in it
//! and room for the answer. It has no files, no disks, no network and no
//! ports, so a filter from a stranger sees that one document and nothing
//! else, and a broken document can stop only the filter.
//!
//! The memory begins with one page of numbers and short words (`Head`),
//! then come the document, the answer, the pictures and some room.
//!
//! Inspired by: Amiga datatypes (1992), AbiWord's import plugins (1998),
//! Unix filters (1973).

use crate::{Error, Read};

pub const MAGIC: u64 = u64::from_le_bytes(*b"NEOFILT1");
pub const PAGE: usize = 4096;

/// What is asked for.
pub const READ: u64 = 1;
pub const WRITE: u64 = 2;

/// What a reader leaves out, counted by kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lost {
    Notes,
    Comments,
    Frames,
    Drawings,
    Objects,
    Columns,
    Changes,
    Fonts,
    Codes,
    Pictures,
    Look,
    Other,
}

pub const KINDS: usize = 12;

/// Their names, Serbian and English.
pub const LOST: [(&str, &str); KINDS] = [
    ("fusnote", "notes"),
    ("komentari", "comments"),
    ("okviri", "frames"),
    ("crteži", "drawings"),
    ("ubačeni objekti", "embedded objects"),
    ("kolone", "columns"),
    ("obrisan tekst", "deleted text"),
    ("fontovi", "fonts"),
    ("kodovi za štampač", "printer codes"),
    ("slike", "pictures"),
    ("izgled (ostale su reči)", "the look (the words are here)"),
    ("drugo", "other things"),
];

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Losses(pub [u32; KINDS]);

impl Losses {
    pub fn add(&mut self, l: Lost) {
        self.0[l as usize] += 1;
    }
    pub fn total(&self) -> u32 {
        self.0.iter().sum()
    }
}

/// The places of the numbers in the first page, eight bytes each.
const OP: usize = 1;
const LONG: usize = 2;
const PARTS: usize = 3;
const STATUS: usize = 11;
const TEXT: usize = 12;
const PICS: usize = 13;
const LOSSES: usize = 14;
/// The places of the short words: a length, then up to 250 bytes.
const DIR: usize = 512;
const NAME: usize = 768;
const WAS: usize = 1024;

/// The page at the start of the memory.
pub struct Head<'a>(pub &'a mut [u8]);

impl Head<'_> {
    pub fn get(&self, k: usize) -> u64 {
        self.0.get(k * 8..k * 8 + 8).map_or(0, |b| u64::from_le_bytes(b.try_into().unwrap_or([0; 8])))
    }
    pub fn set(&mut self, k: usize, v: u64) {
        if let Some(b) = self.0.get_mut(k * 8..k * 8 + 8) {
            b.copy_from_slice(&v.to_le_bytes());
        }
    }
    fn words(&self, at: usize) -> &str {
        let n = self.0.get(at).map_or(0, |n| (*n as usize).min(250));
        self.0.get(at + 1..at + 1 + n).and_then(|b| core::str::from_utf8(b).ok()).unwrap_or("")
    }
    fn put(&mut self, at: usize, t: &str) {
        let n = t.char_indices().map(|(i, c)| i + c.len_utf8()).take_while(|e| *e <= 250).last().unwrap_or(0);
        self.0[at] = n as u8;
        self.0[at + 1..at + 1 + n].copy_from_slice(&t.as_bytes()[..n]);
    }
    /// What the document was: `WordStar 5`.
    pub fn was(&self) -> &str {
        self.words(WAS)
    }
    pub fn losses(&self) -> Losses {
        Losses(core::array::from_fn(|k| self.get(LOSSES + k).min(1_000_000) as u32))
    }
    /// What the filter said, once it has ended: the text's length and the
    /// pictures'.
    pub fn answer(&self, text: usize, pics: usize) -> Result<(usize, usize), Error> {
        match self.get(STATUS) {
            1 => {
                let (n, p) = (self.get(TEXT) as usize, self.get(PICS) as usize);
                if n > text || p > pics {
                    return Err(Error::Damaged);
                }
                Ok((n, p))
            }
            2 => Err(Error::TooBig),
            4 => Err(Error::NotMine),
            _ => Err(Error::Damaged),
        }
    }
}

/// How the memory is cut: the document, the answer, the pictures, room.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cut {
    pub given: usize,
    pub answer: usize,
    pub pictures: usize,
    pub room: usize,
}

impl Cut {
    pub fn total(&self) -> usize {
        PAGE + self.given + self.answer + self.pictures + self.room
    }
}

pub struct Parts<'a> {
    pub head: Head<'a>,
    pub given: &'a mut [u8],
    pub answer: &'a mut [u8],
    pub pictures: &'a mut [u8],
    pub room: &'a mut [u8],
}

/// Cuts the memory; None when it is smaller than said.
pub fn cut<'a>(all: &'a mut [u8], c: &Cut) -> Option<Parts<'a>> {
    if c.given.checked_add(c.answer)?.checked_add(c.pictures)?.checked_add(c.room)?.checked_add(PAGE)? > all.len() {
        return None;
    }
    let (head, all) = all.split_at_mut(PAGE);
    let (given, all) = all.split_at_mut(c.given);
    let (answer, all) = all.split_at_mut(c.answer);
    let (pictures, all) = all.split_at_mut(c.pictures);
    Some(Parts { head: Head(head), given, answer, pictures, room: &mut all[..c.room] })
}

/// The system's side: fills in the first page.
pub fn ask(all: &mut [u8], op: u64, c: &Cut, name: &str, dir: &str) {
    let mut h = Head(&mut all[..PAGE]);
    h.0.fill(0);
    h.set(0, MAGIC);
    h.set(OP, op);
    h.set(LONG, c.total() as u64);
    for (k, v) in [c.given, c.answer, c.pictures, c.room].into_iter().enumerate() {
        h.set(PARTS + k, v as u64);
    }
    h.put(NAME, name);
    h.put(DIR, dir);
}

/// How long the memory is, from its first page.
pub fn long(page: &[u8]) -> Option<usize> {
    let magic = u64::from_le_bytes(page.get(..8)?.try_into().ok()?);
    let n = u64::from_le_bytes(page.get(LONG * 8..LONG * 8 + 8)?.try_into().ok()?);
    (magic == MAGIC && n < 1 << 32).then_some(n as usize)
}

/// A document to read, and where its text and its pictures go.
pub struct Job<'a> {
    pub data: &'a [u8],
    pub name: &'a str,
    /// The folder the text names its pictures in.
    pub dir: &'a str,
    pub out: &'a mut [u8],
    pub pics: Pics<'a>,
    pub room: &'a mut [u8],
    pub losses: Losses,
    /// What the document was.
    pub was: &'static str,
}

pub type Reader = fn(&mut Job) -> Result<usize, Error>;
pub type Writer = fn(&str, &PicFiles, &mut [u8], &mut [u8]) -> Result<usize, Error>;

/// The filter's side: does what is asked; the program's exit code.
pub fn serve(all: &mut [u8], read: Reader, write: Option<Writer>) -> i64 {
    let h = Head(all);
    let c = Cut {
        given: h.get(PARTS) as usize,
        answer: h.get(PARTS + 1) as usize,
        pictures: h.get(PARTS + 2) as usize,
        room: h.get(PARTS + 3) as usize,
    };
    let Some(p) = cut(h.0, &c) else { return 20 };
    let mut head = p.head;
    let mut words = [[0u8; 251]; 2];
    for (b, at) in words.iter_mut().zip([NAME, DIR]) {
        b.copy_from_slice(&head.0[at..at + 251]);
    }
    let say = |b: &'_ [u8; 251]| b[0] as usize;
    let text = |b: &[u8; 251], n: usize| core::str::from_utf8(&b[1..1 + n.min(250)]).unwrap_or("").len();
    let (n0, n1) = (text(&words[0], say(&words[0])), text(&words[1], say(&words[1])));
    let name = core::str::from_utf8(&words[0][1..1 + n0]).unwrap_or("");
    let dir = core::str::from_utf8(&words[1][1..1 + n1]).unwrap_or("");
    let r = match (head.get(OP), write) {
        (READ, _) => {
            let mut j = Job {
                data: p.given,
                name,
                dir,
                out: p.answer,
                pics: Pics { b: p.pictures, n: 0 },
                room: p.room,
                losses: Losses::default(),
                was: "",
            };
            read(&mut j).map(|n| {
                head.put(WAS, j.was);
                for (k, v) in j.losses.0.iter().enumerate() {
                    head.set(LOSSES + k, *v as u64);
                }
                (n, j.pics.n)
            })
        }
        (WRITE, Some(w)) => match core::str::from_utf8(p.given) {
            Ok(md) => w(md, &PicFiles(p.pictures), p.room, p.answer).map(|n| (n, 0)),
            Err(_) => Err(Error::Damaged),
        },
        _ => Err(Error::NotMine),
    };
    let status = match r {
        Ok((n, pics)) => {
            head.set(TEXT, n as u64);
            head.set(PICS, pics as u64);
            1
        }
        Err(Error::TooBig) => 2,
        Err(Error::NotMine) => 4,
        Err(_) => 3,
    };
    head.set(STATUS, status);
    i64::from(status != 1)
}

/// Pictures one after another: a name, its width and height in pixels,
/// its bytes.
pub struct Pics<'a> {
    pub b: &'a mut [u8],
    pub n: usize,
}

const BEFORE: usize = 1 + 64 + 8;

impl Pics<'_> {
    /// Begins a picture; its bytes come with `byte`.
    pub fn begin(&mut self, name: &str, size: (u32, u32)) -> Option<usize> {
        let at = self.n;
        if name.len() > 64 || self.n + BEFORE > self.b.len() {
            return None;
        }
        let h = &mut self.b[at..at + BEFORE];
        h.fill(0);
        h[0] = name.len() as u8;
        h[1..1 + name.len()].copy_from_slice(name.as_bytes());
        h[65..67].copy_from_slice(&(size.0.min(65535) as u16).to_le_bytes());
        h[67..69].copy_from_slice(&(size.1.min(65535) as u16).to_le_bytes());
        self.n += BEFORE;
        Some(at)
    }
    pub fn byte(&mut self, b: u8) -> bool {
        if self.n < self.b.len() {
            self.b[self.n] = b;
            self.n += 1;
            return true;
        }
        false
    }
    /// Ends it; `keep` false takes it away again.
    pub fn end(&mut self, at: usize, keep: bool) {
        if keep {
            let n = (self.n - at - BEFORE) as u32;
            self.b[at + 69..at + 73].copy_from_slice(&n.to_le_bytes());
        } else {
            self.n = at;
        }
    }
}

/// A picture with its size and its bytes.
pub struct Pic<'a> {
    pub name: &'a str,
    pub size: (u32, u32),
    pub data: &'a [u8],
}

pub fn pictures(b: &[u8]) -> impl Iterator<Item = Pic<'_>> {
    let mut at = 0;
    core::iter::from_fn(move || {
        let h = b.get(at..at + BEFORE)?;
        let n = h[0] as usize;
        let two = |k: usize| u16::from_le_bytes([h[k], h[k + 1]]) as u32;
        let long = u32::from_le_bytes([h[69], h[70], h[71], h[72]]) as usize;
        let name = core::str::from_utf8(h.get(1..1 + n.min(64))?).ok().filter(|n| !n.is_empty())?;
        let data = b.get(at + BEFORE..(at + BEFORE).checked_add(long)?)?;
        at += BEFORE + long;
        Some(Pic { name, size: (two(65), two(67)), data })
    })
}

/// The pictures the system gave for writing.
pub struct PicFiles<'a>(pub &'a [u8]);

impl PicFiles<'_> {
    pub fn get(&self, file: &str) -> Option<Pic<'_>> {
        pictures(self.0).find(|p| p.name == file)
    }
}

impl crate::common::Files for PicFiles<'_> {
    fn size(&self, file: &str) -> Option<(u32, u32)> {
        self.get(file).map(|p| p.size)
    }
}

/// For the kinds inside the system: the same answer.
impl From<Read> for Losses {
    fn from(r: Read) -> Losses {
        let mut l = Losses::default();
        l.0[Lost::Other as usize] = r.lost;
        l
    }
}
