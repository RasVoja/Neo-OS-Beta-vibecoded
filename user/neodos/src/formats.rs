//! Document formats as add-ons (step 1667) and old documents (step 1668):
//! every format beside Quill's own is a filter in `LIBS:filters/`, or in
//! your `DH0:Filters/`: a small program and a few lines that say what it
//! reads. The program gets one piece of memory with the document in it
//! and nothing else: no disks, no network, no ports.
//!
//! End user: an `.rtf`, a WordStar or a QL Quill document opens with a
//! double click; *Prefs › User and profiles › Document formats* lists what Quill reads and
//! writes, and turns each on and off. Power user: `FILTERS`, `FILTERS ON|
//! OFF <name>`, `ADD <file.format>`, `REMOVE <name>`, `TEST <file>`;
//! `ENVARC:filtersoff`; `FILTERS$()` in Neo BASIC.
//!
//! Inspired by: Amiga datatypes (1992), AmigaWriter's filters (1999),
//! AbiWord's import plugins (1998).

use crate::ctxrun::{row, Ctx, Row};
use crate::{tr, Shell, Txt, DH0, VOLUMES};
use core::fmt::Write;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_office::filter::{self, Cut, Losses, KINDS, LOST, READ, WRITE};
use neo_office::Error;
use neo_rt::println;

const MOST: usize = 16;
const OWN: &str = "DH0:Filters/";
/// The lesson (LEARN FILTERS).
pub const LESSON: [(&str, &str); 3] = [
    (
        "U ovom prozoru je spisak svega što Pero čita i piše. Klikni RTF: red ispod kaže odakle takvi fajlovi dolaze.",
        "This window lists everything Quill reads and writes. Click RTF: the line below says where such files come from.",
    ),
    (
        "Uzmi neki .rtf ili stari dokument sa stika i dupli klik: otvara se u Peru. Ako je nešto izostavljeno, to piše dole desno.",
        "Take an .rtf or an old document from a stick and double-click it: it opens in Quill. What was left out is said at the lower right.",
    ),
    (
        "Stari dokument čuvaj slobodno: nov fajl je .odt pored njega, a original ostaje kakav je bio.",
        "Save an old document freely: the new file is an .odt beside it, and the original stays as it was.",
    ),
];

/// A filter that takes longer is given up (100 ticks a second).
const PATIENCE: u64 = 30 * 100;

/// A few short words of a description.
#[derive(Clone, Copy)]
struct Words<const N: usize>([u8; N], u8);

impl<const N: usize> Words<N> {
    const NONE: Self = Words([0; N], 0);
    fn set(&mut self, t: &str) {
        let n = t.char_indices().map(|(i, c)| i + c.len_utf8()).take_while(|e| *e <= N.min(255)).last().unwrap_or(0);
        self.0[..n].copy_from_slice(&t.as_bytes()[..n]);
        self.1 = n as u8;
    }
    fn get(&self) -> &str {
        core::str::from_utf8(&self.0[..self.1 as usize]).unwrap_or("")
    }
}

#[derive(Clone, Copy)]
struct Format {
    /// English and Serbian.
    name: [Words<28>; 2],
    about: [Words<110>; 2],
    ends: Words<64>,
    /// What stands at which place of the file.
    starts: [(u8, Words<10>); 8],
    program: Words<32>,
    /// The name of its lines, without `.format`.
    file: Words<28>,
    writes: bool,
    /// From `DH0:Filters/`.
    own: bool,
    on: bool,
}

const NEW: Format = Format {
    name: [Words::NONE; 2],
    about: [Words::NONE; 2],
    ends: Words::NONE,
    starts: [(0, Words::NONE); 8],
    program: Words::NONE,
    file: Words::NONE,
    writes: false,
    own: false,
    on: true,
};

static mut TABLE: ([Format; MOST], usize, bool) = ([NEW; MOST], 0, false);

fn sr() -> usize {
    (crate::dos_lang() >= 2) as usize
}

impl Format {
    fn title(&self) -> &str {
        let t = self.name[sr()].get();
        if t.is_empty() {
            self.name[0].get()
        } else {
            t
        }
    }
    fn line(&self) -> &str {
        let t = self.about[sr()].get();
        if t.is_empty() {
            self.about[0].get()
        } else {
            t
        }
    }
    fn called(&self, name: &str) -> bool {
        [self.name[0].get(), self.name[1].get(), self.file.get()].iter().any(|n| n.eq_ignore_ascii_case(name.trim()))
    }
}

/// `{\x1d\x7d`: bytes, some of them written by their number.
fn bytes(t: &str, to: &mut Words<10>) {
    let b = t.as_bytes();
    let (mut i, mut n) = (0, 0);
    while i < b.len() && n < to.0.len() {
        let hex = (b[i] == b'\\' && b.get(i + 1) == Some(&b'x'))
            .then(|| t.get(i + 2..i + 4).and_then(|h| u8::from_str_radix(h, 16).ok()))
            .flatten();
        to.0[n] = hex.unwrap_or(b[i]);
        i += if hex.is_some() { 4 } else { 1 };
        n += 1;
    }
    to.1 = n as u8;
}

fn parse(text: &str, file: &str, own: bool) -> Option<Format> {
    let mut f = NEW;
    f.own = own;
    f.file.set(file);
    let (mut starts, mut reads) = (0, false);
    for l in text.lines() {
        let (k, v) = l.trim().split_once(' ').unwrap_or((l.trim(), ""));
        let v = v.trim();
        match k {
            "name" => f.name[0].set(v),
            "ime" => f.name[1].set(v),
            "en" => f.about[0].set(v),
            "sr" => f.about[1].set(v),
            "ends" => f.ends.set(v),
            "starts" if starts < f.starts.len() => {
                let (at, what) = v.split_once(' ')?;
                f.starts[starts].0 = at.parse().ok()?;
                bytes(what, &mut f.starts[starts].1);
                starts += 1;
            }
            "does" => {
                reads = v.split(' ').any(|w| w == "read");
                f.writes = v.split(' ').any(|w| w == "write");
            }
            "program" if !v.contains(['/', ':']) => f.program.set(v),
            _ => {}
        }
    }
    (reads && !f.name[0].get().is_empty() && !f.program.get().is_empty()).then_some(f)
}

fn read_at(v: usize, path: &str, to: &mut [u8]) -> Option<usize> {
    let h = neo_rt::open(VOLUMES[v].1, path).ok()?;
    let n = neo_rt::read(h, to, 0).ok();
    let _ = neo_rt::close(h);
    n
}

/// Reads the descriptions; the owner's own come first, so one of the same
/// name stands in front of the system's.
fn look() {
    // Safe: Neo DOS runs one command at a time.
    let t = unsafe { &mut *core::ptr::addr_of_mut!(TABLE) };
    t.1 = 0;
    t.2 = true;
    let off = crate::looks::now_text(b"filtersoff");
    for (v, folder, own) in [(DH0, "Filters/", true), (0, "libs/filters/", false)] {
        let (mut i, mut name) = (0, [0u8; 100]);
        while let Ok(n) = neo_rt::list(VOLUMES[v].1, i, &mut name) {
            i += 1;
            let path = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
            let Some(file) = path.strip_prefix(folder).and_then(|f| f.strip_suffix(".format")) else { continue };
            let mut b = [0u8; 1200];
            let n = read_at(v, path, &mut b).unwrap_or(0);
            let Some(mut f) = core::str::from_utf8(&b[..n]).ok().and_then(|x| parse(x, file, own)) else { continue };
            f.on = !off.split(',').any(|o| f.file.get().eq_ignore_ascii_case(o.trim()));
            if t.1 < MOST && !t.0[..t.1].iter().any(|g| g.file.get().eq_ignore_ascii_case(file)) {
                t.0[t.1] = f;
                t.1 += 1;
            }
        }
    }
}

fn all() -> &'static [Format] {
    let t = unsafe { &*core::ptr::addr_of!(TABLE) };
    if !t.2 {
        look();
    }
    &t.0[..t.1]
}

/// The filter for a file with this name; its number.
pub fn by_name(name: &str) -> Option<u8> {
    let name = name.rsplit(['/', ':']).next().unwrap_or(name);
    let fits = |e: &str| {
        let e = e.trim();
        let Some(at) = name.len().checked_sub(e.len()).filter(|a| *a > 0 && name.is_char_boundary(*a)) else {
            return false;
        };
        name[at..].eq_ignore_ascii_case(e) && (e.starts_with('_') || name[..at].ends_with('.'))
    };
    all().iter().position(|f| f.on && f.ends.get().split(' ').any(|e| !e.is_empty() && fits(e))).map(|k| k as u8)
}

/// The filter that knows a file by what stands in it.
pub fn by_bytes(d: &[u8]) -> Option<u8> {
    let fits = |s: &(u8, Words<10>)| {
        let b = &s.1 .0[..s.1 .1 as usize];
        !b.is_empty() && d.get(s.0 as usize..s.0 as usize + b.len()) == Some(b)
    };
    all().iter().position(|f| f.on && f.starts.iter().any(fits)).map(|k| k as u8)
}

/// The filter for texts with codes in them, when it is there and on.
pub fn by_codes(d: &[u8]) -> Option<u8> {
    let k = all().iter().position(|f| f.on && f.file.get() == "olddocs")?;
    neo_office::old::wants(d).then_some(k as u8)
}

pub fn writes(k: u8) -> bool {
    all().get(k as usize).is_some_and(|f| f.writes)
}

pub fn title(k: u8) -> &'static str {
    all().get(k as usize).map_or("", |f| f.title())
}

/// Memory that a filter shares with Neo DOS for one document.
pub struct Shared {
    h: neo_rt::Handle,
    b: &'static mut [u8],
    cut: Cut,
}

impl Shared {
    fn new(cut: Cut) -> Option<Shared> {
        let pages = cut.total().div_ceil(filter::PAGE) as u64;
        let h = neo_rt::share(pages).ok()?;
        match neo_rt::map_device(h) {
            // Safe: just mapped, `pages` long; unmapped only in `drop`.
            Ok(p) => {
                Some(Shared { h, b: unsafe { core::slice::from_raw_parts_mut(p, pages as usize * filter::PAGE) }, cut })
            }
            Err(_) => {
                let _ = neo_rt::close(h);
                None
            }
        }
    }
    pub fn parts(&mut self) -> Option<filter::Parts<'_>> {
        filter::cut(self.b, &self.cut)
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        let _ = neo_rt::unmap(self.b.as_ptr());
        let _ = neo_rt::close(self.h);
    }
}

/// Runs filter `k` over the memory. Nobody writes there any more once it
/// has ended.
fn run(k: u8, s: &Shared) -> Result<(), Error> {
    let f = all().get(k as usize).ok_or(Error::NotMine)?;
    let mut path = Txt::new();
    path.push(if f.own { "Filters/" } else { "libs/filters/" });
    path.push(f.program.get());
    let v = if f.own { DH0 } else { 0 };
    let program = neo_rt::open(VOLUMES[v].1, path.as_str()).map_err(|_| Error::Damaged)?;
    let id = neo_rt::spawn_alone(program, s.h);
    let _ = neo_rt::close(program);
    match id.ok().and_then(|id| neo_rt::wait_for(id, PATIENCE)) {
        Some(0 | 1) => Ok(()),
        _ => Err(Error::Damaged),
    }
}

/// What reading gave.
pub struct Got {
    pub mem: Shared,
    pub text: usize,
    pub pictures: usize,
    pub losses: Losses,
}

/// Reads `data` through filter `k`.
pub fn read(k: u8, data: &[u8], name: &str, dir: &str, most: usize) -> Result<Got, Error> {
    let n = data.len();
    let mut answer = (n * 3 + (64 << 10)).min(most);
    loop {
        let cut = Cut { given: n, answer, pictures: n / 2 + 4096, room: (n / 2).clamp(256 << 10, 4 << 20) };
        let mut mem = Shared::new(cut).ok_or(Error::TooBig)?;
        filter::ask(mem.b, READ, &cut, name, dir);
        mem.parts().ok_or(Error::TooBig)?.given.copy_from_slice(data);
        run(k, &mem)?;
        let p = mem.parts().ok_or(Error::Damaged)?;
        match p.head.answer(cut.answer, cut.pictures) {
            // Once more with all the room there is.
            Err(Error::TooBig) if answer < most => answer = most,
            Err(e) => return Err(e),
            Ok((text, pictures)) => {
                core::str::from_utf8(&p.answer[..text]).map_err(|_| Error::Damaged)?;
                let losses = p.head.losses();
                keep_said(p.head.was(), &losses);
                return Ok(Got { mem, text, pictures, losses });
            }
        }
    }
}

/// Writes Markdown through filter `k`; `fill` puts the pictures in.
pub fn write(
    k: u8,
    md: &[u8],
    pictures: usize,
    fill: &mut dyn FnMut(&mut filter::Pics),
) -> Result<(Shared, usize), Error> {
    let room = md.len() * 12 + pictures * 2 + pictures / 16 + (256 << 10);
    let cut = Cut { given: md.len(), answer: room, pictures, room };
    let mut mem = Shared::new(cut).ok_or(Error::TooBig)?;
    filter::ask(mem.b, WRITE, &cut, "", "");
    let p = mem.parts().ok_or(Error::TooBig)?;
    p.given.copy_from_slice(md);
    fill(&mut filter::Pics { b: p.pictures, n: 0 });
    run(k, &mem)?;
    let n = mem.parts().ok_or(Error::Damaged)?.head.answer(cut.answer, 0)?.0;
    Ok((mem, n))
}

// ---------------------------------------------------------- what was said

static mut SAID: Txt = Txt::new();

/// What the last document was and what was left out of it.
pub fn said() -> Txt {
    unsafe { *core::ptr::addr_of!(SAID) }
}

fn keep_said(was: &str, l: &Losses) {
    let mut t = Txt::new();
    t.push(if was == "text" { crate::quillwin::tr_static("tekst", "a text") } else { was });
    if l.total() > 0 {
        t.push(tr("; izostavljeno: ", "; left out: ").as_str());
        names(l, &mut t);
    }
    unsafe { *core::ptr::addr_of_mut!(SAID) = t };
}

/// `2 notes, 1 drawings`.
fn names(l: &Losses, t: &mut Txt) {
    let mut first = true;
    for k in (0..KINDS).filter(|k| l.0[*k] > 0) {
        let _ = write!(t, "{}{}", if core::mem::take(&mut first) { "" } else { ", " }, tr(LOST[k].0, LOST[k].1));
        if l.0[k] > 1 {
            let _ = write!(t, " ({})", l.0[k]);
        }
    }
}

// ---------------------------------------------------------------- Neo DOS

/// What the system reads by itself: the name, the endings, what it does.
const INSIDE: [(&str, &str, &str); 4] = [
    ("Word", "docx", "neo-office.library"),
    ("LibreOffice Writer", "odt", "neo-office.library"),
    ("Markdown, tekst", "md txt", "Quill"),
    ("HTML", "html htm", "Quill"),
];

fn inside_name(k: usize) -> &'static str {
    if k == 2 && sr() == 0 {
        "Markdown, text"
    } else {
        INSIDE[k].0
    }
}

fn does(writes: bool) -> Txt {
    if writes {
        tr("čita i piše", "reads, writes")
    } else {
        tr("čita", "reads")
    }
}

fn from(f: &Format) -> Txt {
    if f.own {
        tr("tvoj", "yours")
    } else {
        tr("dodatak", "add-on")
    }
}

/// Turns a format on or off.
fn turn(k: usize, on: bool) {
    let Some(f) = all().get(k) else { return };
    let was = crate::looks::now_text(b"filtersoff");
    let mut t = Txt::new();
    let mut add = |n: &str| {
        if !t.as_str().is_empty() {
            t.push(",");
        }
        t.push(n);
    };
    was.split(',').map(str::trim).filter(|o| !o.is_empty() && !o.eq_ignore_ascii_case(f.file.get())).for_each(&mut add);
    if !on {
        add(f.file.get());
    }
    crate::looks::keep("filtersoff", if t.as_str().is_empty() { "-" } else { t.as_str() });
    look();
}

fn list() {
    println!("{}", tr("Formati koje Pero čita i piše:", "The formats Quill reads and writes:"));
    for (k, (_, ends, by)) in INSIDE.iter().enumerate() {
        println!("  {:<22} {:<26} {:<14} {}", inside_name(k), ends, does(true), by);
    }
    for f in all() {
        println!(
            "  {:<22} {:<26} {:<14} {}{}",
            f.title(),
            f.ends.get(),
            does(f.writes),
            from(f),
            if f.on { tr("", "") } else { tr(", isključen", ", off") }
        );
    }
    println!(
        "{}",
        tr(
            "FILTERS ON|OFF <ime> | ADD <fajl.format> | REMOVE <ime> | TEST <fajl>",
            "FILTERS ON|OFF <name> | ADD <file.format> | REMOVE <name> | TEST <file>"
        )
    );
}

/// Takes a format from anywhere into `DH0:Filters/`: its lines and its
/// program beside them.
fn add(shell: &Shell, path: &str) -> Result<Txt, Txt> {
    let bad = || tr("to nije opis formata (ime.format)", "that is not a format's description (name.format)");
    let mut b = [0u8; 1200];
    let n = shell.read_all(path, &mut b).ok_or_else(|| tr("nema tog fajla", "there is no such file"))?;
    let folder = crate::quillcmd::folder(path);
    let file = path[folder.len()..].strip_suffix(".format").ok_or_else(bad)?;
    let f = core::str::from_utf8(&b[..n]).ok().and_then(|t| parse(t, file, true)).ok_or_else(bad)?;
    let mut from = Txt::new();
    from.push(folder);
    from.push(f.program.get());
    let (m, k) = crate::quillpics::file(shell, from.as_str())
        .filter(|(m, _)| m.starts_with(b"\x7fELF"))
        .ok_or_else(|| tr("nema njegovog programa pored", "its program is not beside it"))?;
    for (name, data) in [(f.program.get(), &m[..k]), (&path[folder.len()..], &b[..n])] {
        let mut to = Txt::new();
        to.push(OWN);
        to.push(name);
        let mut big = crate::production::Big::new(crate::production::NAME + data.len())
            .ok_or_else(|| tr("nema dovoljno memorije", "there is not enough memory"))?;
        big.0[crate::production::NAME..crate::production::NAME + data.len()].copy_from_slice(data);
        if !crate::production::write(shell, to.as_str(), &mut big, data.len()) {
            return Err(crate::production::no_disk());
        }
    }
    look();
    let mut t = Txt::new();
    t.push(f.title());
    Ok(t)
}

fn remove(shell: &mut Shell, k: usize) -> bool {
    let Some(f) = all().get(k).copied().filter(|f| f.own) else { return false };
    for end in [f.program.get(), ""] {
        let mut t = Txt::new();
        t.push("Filters/");
        t.push(if end.is_empty() { f.file.get() } else { end });
        t.push(if end.is_empty() { ".format" } else { "" });
        let _ = neo_rt::remove(VOLUMES[DH0].1, t.as_str());
    }
    let _ = shell;
    look();
    true
}

/// `FILTERS TEST <file>`: what would read it, and what comes of it.
fn test(shell: &Shell, file: &str) {
    let Some(mut room) = crate::quillpics::Moment::new(crate::quillbig::MAX) else { return };
    let Some(n) = crate::office::read_md(shell, file, &mut room) else { return };
    println!("{}: {}, {} {}", file, said(), n, tr("bajtova teksta", "bytes of text"));
    let text = core::str::from_utf8(&room[..n]).unwrap_or("");
    for l in text.lines().filter(|l| !l.trim().is_empty()).take(6) {
        let end = l.char_indices().nth(76).map_or(l.len(), |x| x.0);
        println!("  {}", &l[..end]);
    }
}

pub fn command(shell: &mut Shell, arg: &str) {
    let (word, rest) = arg.trim().split_once(' ').unwrap_or((arg.trim(), ""));
    let rest = rest.trim().trim_matches('"');
    let is = |a: &str, b: &str| word.eq_ignore_ascii_case(a) || word.eq_ignore_ascii_case(b);
    look();
    if word.is_empty() || is("open", "otvori") {
        return window(shell);
    }
    if is("list", "spisak") {
        return list();
    }
    if is("test", "proba") && !rest.is_empty() {
        return test(shell, rest);
    }
    if is("add", "dodaj") && !rest.is_empty() {
        return match add(shell, rest) {
            Ok(t) => println!("FILTERS: {} {}", tr("dodat je", "added:"), t),
            Err(e) => println!("FILTERS: {}: {}", rest, e),
        };
    }
    let found = all().iter().position(|f| f.called(rest));
    match found {
        Some(k) if is("on", "da") || is("off", "ne") => {
            turn(k, is("on", "da"));
            let f = &all()[k];
            println!("FILTERS: {} {}", f.title(), if f.on { tr("uključen", "on") } else { tr("isključen", "off") });
        }
        Some(k) if is("remove", "ukloni") => {
            let t = all()[k].title();
            if all()[k].own {
                println!("FILTERS: {} {}", tr("uklonjen je", "removed:"), t);
                remove(shell, k);
            } else {
                println!(
                    "FILTERS: {} {}",
                    t,
                    tr("je deo sistema; FILTERS OFF ga isključuje", "is part of the system; FILTERS OFF turns it off")
                );
            }
        }
        None if !rest.is_empty() => println!("FILTERS: {} {}", rest, tr("nije na spisku", "is not on the list")),
        _ => list(),
    }
}

/// `FILTERS$()`: every ending Quill reads; `+` after those it writes.
pub fn basic(out: &mut [u8]) -> usize {
    let mut t = Txt::new();
    INSIDE.iter().flat_map(|x| x.1.split(' ')).for_each(|e| {
        let _ = write!(t, "{}+ ", e);
    });
    for f in all().iter().filter(|f| f.on) {
        for e in f.ends.get().split(' ').filter(|e| !e.is_empty()) {
            let _ = write!(t, "{}{} ", e, if f.writes { "+" } else { "" });
        }
    }
    let t = t.as_str().trim_end().as_bytes();
    let n = t.len().min(out.len());
    out[..n].copy_from_slice(&t[..n]);
    n
}

// -------------------------------------------------------------- the window

const W: i32 = 640;
const H: i32 = 380;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x5C5C5C;
const PICK: u32 = 0xC8DAEE;
const LINE: u32 = 0xD4D8DC;
const ROWS: usize = 11;
const LY: i32 = 52;
const RH: i32 = 20;
const BY: i32 = 332;

static MENU: [Row; 5] = [
    row("Uključi ili isključi", "Turn on or off", ("Enter", "Enter"), b"\r"),
    row("Dodaj format sa diska…", "Add a format from a disk…", ("A", "A"), b"a"),
    row("Ukloni svoj format", "Remove your format", ("Del", "Del"), b"d").under(),
    row("Kako se pravi", "How one is made", ("H", "H"), b"h").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

const BUTTONS: [((&str, &str), u8, i32); 3] = [
    (("Enter Uključi / isključi", "Enter Turn on / off"), b'\r', 208),
    (("A Dodaj sa diska…", "A Add from a disk…"), b'a', 168),
    (("Del Ukloni svoj", "Del Remove yours"), b'd', 148),
];

fn draw(c: &Canvas, sel: usize, said: &Txt) {
    c.rect(0, 0, W, H, BACK);
    c.text(8, 7, tr("Formati dokumenata", "Document formats").as_str(), 1, ACCENT);
    let (a, b, d) = (16, 222, 430);
    for (x, t) in [(a, ("Format", "Format")), (b, ("Nastavci", "Endings")), (d, ("Pero", "Quill"))] {
        c.text(x, LY - 20, tr(t.0, t.1).as_str(), 1, MUTED);
    }
    c.rect(8, LY, 624, ROWS as i32 * RH + 2, PANEL);
    c.frame(8, LY, 624, ROWS as i32 * RH + 2, LINE);
    let list = all();
    let count = INSIDE.len() + list.len();
    let first = (sel + 1).saturating_sub(ROWS);
    for (r, k) in (first..count.min(first + ROWS)).enumerate() {
        let y = LY + 1 + r as i32 * RH;
        if k == sel {
            c.rect(10, y, 620, RH, PICK);
        }
        let (name, ends, what, on, by) = match k.checked_sub(INSIDE.len()).map(|k| &list[k]) {
            None => (inside_name(k), INSIDE[k].1, does(true), true, tr("ugrađen", "built in")),
            Some(f) => (f.title(), f.ends.get(), does(f.writes), f.on, from(f)),
        };
        let ink = if on { INK } else { MUTED };
        c.text(a, y + 2, name, 1, ink);
        c.text(b, y + 2, ends.get(..25).unwrap_or(ends), 1, ink);
        c.text(d, y + 2, what.as_str(), 1, ink);
        let t = if on { by } else { tr("isključen", "off") };
        c.text(d + 116, y + 2, t.as_str(), 1, if on { ACCENT } else { MUTED });
    }
    // What the chosen one is, in two lines.
    let own = sel.checked_sub(INSIDE.len()).map(|k| &list[k]);
    let about = match own {
        Some(f) => f.line(),
        None => crate::quillwin::tr_static("Deo sistema, uvek uključen.", "Part of the system, always on."),
    };
    let cut = about.char_indices().take(77).filter(|x| x.1 == ' ').last().map_or(0, |x| x.0);
    let cut = if about.chars().count() <= 77 { about.len() } else { cut };
    c.text(16, LY + ROWS as i32 * RH + 10, &about[..cut], 1, INK);
    c.text(16, LY + ROWS as i32 * RH + 27, about[cut..].trim(), 1, INK);
    let mut x = 8;
    for ((sr, en), k, w) in BUTTONS {
        let live = match k {
            b'\r' => own.is_some(),
            b'd' => own.is_some_and(|f| f.own),
            _ => true,
        };
        c.rect(x, BY, w, 22, PANEL);
        c.frame(x, BY, w, 22, if live { ACCENT } else { LINE });
        c.text(x + 6, BY + 3, tr(sr, en).as_str(), 1, if live { INK } else { 0x8C8C8C });
        x += w + 4;
    }
    let foot = if said.as_str().is_empty() {
        tr(
            "Filter vidi samo dokument koji čita: ni diskove, ni mrežu.",
            "A filter sees only the document it reads: no disks, no network.",
        )
    } else {
        *said
    };
    c.text(8, H - 20, foot.as_str(), 1, MUTED);
}

fn window(shell: &mut Shell) {
    crate::drawer::close_window();
    let Ok(win) = Window::open("Filters", W, H) else { return list() };
    let (mut sel, mut said) = (INSIDE.len(), Txt::new());
    let mut ctx = Ctx::with_help("filters", (W, H));
    let (mut esc, mut redraw) = (0u8, true);
    'run: loop {
        while let Some(ev) = ctx.next_key(&win) {
            redraw = true;
            let count = INSIDE.len() + all().len();
            sel = sel.min(count - 1);
            let own = sel.checked_sub(INSIDE.len()).map(|k| all()[k].own);
            let on = 0b11010 | own.is_some() as u32 | (own == Some(true)) as u32 * 4;
            if ctx.table(&ev, (W, H), |_, _| (&MENU, on)) {
                continue;
            }
            let mut key = None;
            match ev {
                Event::Quit => break 'run,
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(k) if esc == 2 => match k {
                    b'A' | b'B' => {
                        esc = 0;
                        sel = (sel as i32 + if k == b'A' { -1 } else { 1 }).clamp(0, count as i32 - 1) as usize;
                        said = Txt::new();
                    }
                    b'3' => esc = 3,
                    _ => esc = 0,
                },
                Event::Key(k) if esc == 3 => (esc, key) = (0, (k == b'~').then_some(b'd')),
                Event::Key(k) => (esc, key) = (0, Some(k)),
                Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                    let r = (y - LY - 1).div_euclid(RH);
                    if (0..ROWS as i32).contains(&r) {
                        let k = (sel + 1).saturating_sub(ROWS) + r as usize;
                        if k < count {
                            (sel, said) = (k, Txt::new());
                        }
                    } else if (BY..BY + 22).contains(&y) {
                        let mut at = 8;
                        for (_, k, w) in BUTTONS {
                            if (at..at + w).contains(&x) {
                                key = Some(k);
                            }
                            at += w + 4;
                        }
                    }
                }
                _ => {}
            }
            let k = sel.wrapping_sub(INSIDE.len());
            match key.map(|k| k.to_ascii_lowercase()) {
                Some(b'\r' | b'\n' | b' ') if own.is_some() => {
                    turn(k, !all()[k].on);
                    said = Txt::new();
                    said.push(all()[k].title());
                    let on = all()[k].on;
                    said.push(if on { tr(": uključen", ": on") } else { tr(": isključen", ": off") }.as_str());
                }
                Some(b'\r' | b'\n' | b' ') => {
                    said = tr("Ugrađeni formati su uvek uključeni.", "The built-in formats are always on.")
                }
                Some(b'd') => {
                    let name = all().get(k).map(|f| f.title()).unwrap_or("");
                    let mut t = Txt::new();
                    t.push(name);
                    said = if remove(shell, k) {
                        t.push(tr(": uklonjen", ": removed").as_str());
                        t
                    } else {
                        tr("Uklanjaju se samo formati koje si ti dodao.", "Only the formats you added can be removed.")
                    };
                }
                Some(b'a') => {
                    let ask = crate::pickfile::Ask {
                        title: ("Dodaj format (ime.format)", "Add a format (name.format)"),
                        button: ("Dodaj", "Add"),
                        kinds: |n| n.ends_with(".format"),
                        name: None,
                    };
                    if let Some(p) = crate::pickfile::choose(shell, &win, "USB0:", &ask, (0, 0)) {
                        said = match add(shell, p.as_str()) {
                            Ok(t) => {
                                let mut s = tr("Dodat: ", "Added: ");
                                s.push(t.as_str());
                                s
                            }
                            Err(e) => e,
                        };
                    }
                }
                Some(b'h') => {
                    said = tr(
                        "Uputstvo: LIBS:filters/README (TYPE LIBS:filters/README).",
                        "The guide is LIBS:filters/README (TYPE LIBS:filters/README).",
                    )
                }
                _ => {}
            }
        }
        redraw |= ctx.settle();
        if core::mem::take(&mut esc) == 1 {
            break;
        }
        if core::mem::take(&mut redraw) {
            sel = sel.min(INSIDE.len() + all().len() - 1);
            draw(&win.canvas, sel, &said);
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: LINE });
            let _ = win.drawn();
        }
        neo_rt::sleep(3);
    }
    let _ = win.close();
}
