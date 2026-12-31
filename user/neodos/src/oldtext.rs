//! `CHARSET` (step 1578, first part): old Serbian texts come out right.
//!
//! - `CHARSET` (SR `STARAPISMA`): a window with the texts on the disks
//!   whose letters are in an old set; it shows each one as it would read,
//!   and Enter mends it.
//! - `CHARSET GUESS <file>`: which set it is in, how sure that is, and a
//!   line of it in each; `CHARSET FIX <file> [AS <set>]` writes it as
//!   UTF-8 and keeps the old one as `<file>.old`; `CHARSET FIX ALL
//!   [<folder>]` does all that are sure.
//!
//! It knows CP1250 and 1251 (Windows), CP852 and 855 (DOS), ISO-8859-2 and
//! 5, YUSCII Latin and Cyrillic, the Mac's two sets, and text that was read
//! wrongly once (`Å¡ta` for `šta`, `kuæa` for `kuća`). Quill opens such a
//! text right by itself, and the names in old ZIPs come out right too.
//!
//! Inspired by: uchardet (freedesktop.org, 2015; Mozilla's detector,
//! 2001), CharsetConvert (MorphOS 3), YUSCII converters of the nineties.

use crate::ctxrun::{row, Ctx, Row};
use crate::production::{write, Big, NAME};
use crate::{present, tr, Shell, Txt, VOLUMES};
use core::fmt::Write;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_locale::charset::{self, Charset};
use neo_rt::println;

/// The largest text it mends.
const LARGEST: usize = 4 << 20;
/// How much of a file is looked at to guess.
const LOOK: usize = 16 * 1024;
/// As sure as this, a text is mended without a look.
const SURE: u8 = 60;

/// A file whole, from `NAME` on, and its length.
fn load(shell: &Shell, file: &str, most: usize) -> Option<(Big, usize)> {
    let (v, p) = shell.resolve(file)?;
    let f = neo_rt::open(VOLUMES[v].1, p).ok()?;
    let size = (neo_rt::file_size(f).unwrap_or(0) as usize).min(most);
    let big = Big::new(NAME + size.max(1));
    let mut n = 0;
    if let Some(b) = big.as_ref() {
        // Through a second view: `big` is only given back meanwhile.
        let to = unsafe { core::slice::from_raw_parts_mut(b.0.as_ptr().add(NAME) as *mut u8, size) };
        while let Ok(k @ 1..) = neo_rt::read(f, &mut to[n..], n as u64) {
            n += k;
        }
    }
    let _ = neo_rt::close(f);
    big.map(|b| (b, n))
}

/// `text` as UTF-8 from `set` (UTF-8 itself: what was read wrongly once).
fn turned(set: Charset, text: &[u8], out: &mut [u8]) -> Option<usize> {
    if set == Charset::Utf8 {
        return charset::mend(text, out);
    }
    let d = charset::convert(set, Charset::Utf8, text, out);
    (!d.cut).then_some(d.written)
}

/// The set and how sure; None when the text is right as it is.
fn needs(text: &[u8], out: &mut [u8]) -> Option<charset::Guess> {
    let g = charset::rank(text)[0]?;
    if g.set == Charset::Utf8 && charset::mend(text, out).is_none() {
        return None;
    }
    Some(g)
}

fn set_name(c: Charset) -> Txt {
    if c == Charset::Utf8 {
        return tr("UTF-8, jednom pogrešno pročitan", "UTF-8, read wrongly once");
    }
    let mut t = Txt::new();
    t.push(charset::name(c));
    t
}

/// The first line of `text` with a letter past ASCII, 60 letters of it.
fn telling(text: &str) -> &str {
    let l = text.lines().find(|l| !l.is_ascii()).unwrap_or(text.lines().next().unwrap_or("")).trim();
    let from = l.char_indices().find(|(_, c)| !c.is_ascii()).map_or(0, |x| x.0);
    let start = l[..from].char_indices().rev().nth(24).map_or(0, |x| x.0);
    let end = l[start..].char_indices().nth(60).map_or(l.len(), |x| start + x.0);
    &l[start..end]
}

fn guess(shell: &Shell, file: &str) {
    let (Some((b, n)), Some(out)) = (load(shell, file, LOOK), Big::new(LOOK * 3)) else {
        return crate::no_file(file);
    };
    let text = &b.0[NAME..NAME + n];
    let Some(first) = needs(text, out.0) else {
        return println!(
            "CHARSET: {} {}",
            file,
            tr("je ispravan (UTF-8 ili ASCII).", "is right as it is (UTF-8 or ASCII).")
        );
    };
    println!("CHARSET: {}", file);
    let mut line = |g: charset::Guess| {
        if let Some(n) = turned(g.set, text, out.0) {
            let read = core::str::from_utf8(&out.0[..n]).unwrap_or("");
            println!("  {:>2} %  {:<26} {}", g.sure, set_name(g.set), telling(read));
        }
    };
    if first.set == Charset::Utf8 {
        line(first);
    } else {
        charset::rank(text).into_iter().flatten().for_each(line);
    }
    println!("{} CHARSET FIX {}", tr("Popravi:", "Mend it:"), file);
}

/// Writes `file` as UTF-8 and the old one beside it; what was done.
fn fix(shell: &Shell, file: &str, set: Option<Charset>) -> Result<Charset, Txt> {
    let none = || tr("nema dovoljno memorije", "there is not enough memory");
    let (mut b, n) = load(shell, file, LARGEST).ok_or_else(|| tr("nema tog fajla", "there is no such file"))?;
    if n == LARGEST {
        return Err(tr("veći je od 4 MB", "it is larger than 4 MB"));
    }
    let mut out = Big::new(NAME + n * 3 + 16).ok_or_else(none)?;
    let set = match set {
        Some(s) => s,
        None => match needs(&b.0[NAME..NAME + n], &mut out.0[NAME..]) {
            Some(g) if g.sure >= SURE => g.set,
            Some(_) => {
                return Err(tr(
                    "nije sigurno koje je pismo: CHARSET GUESS, pa FIX … AS <skup>",
                    "the set is not sure: CHARSET GUESS, then FIX … AS <set>",
                ));
            }
            None => return Err(tr("već je ispravan", "it is right already")),
        },
    };
    let Some(m) = turned(set, &b.0[NAME..NAME + n], &mut out.0[NAME..]) else {
        return Err(tr("tako se ne čita", "it does not read that way"));
    };
    let mut old = Txt::new();
    old.push(file);
    old.push(".old");
    if !write(shell, old.as_str(), &mut b, n) || !write(shell, file, &mut out, m) {
        return Err(crate::production::no_disk());
    }
    Ok(set)
}

fn is_text(f: &str) -> bool {
    let end = f.rsplit_once('.').map_or("", |x| x.1);
    ["txt", "srt", "sub", "md", "csv", "nfo", "lrc", "htm", "html"].iter().any(|e| e.eq_ignore_ascii_case(end))
}

/// The old texts of the disks a person writes to: calls `f` with each
/// path and its guess, until it says false. `under`: only this folder.
fn search(shell: &Shell, under: Option<&str>, f: &mut dyn FnMut(&str, charset::Guess) -> bool) {
    let Some(out) = Big::new(LOOK * 3) else { return };
    let folder = under.and_then(|u| shell.resolve(u));
    let mut name = [0u8; 100];
    for (v, vol) in VOLUMES.iter().enumerate() {
        let here = match folder {
            Some((w, _)) => w == v,
            None => ["DH0", "RAM", "USB0", "USB1"].contains(&vol.0),
        };
        if !here || !present(vol.1) {
            continue;
        }
        let mut i = 0;
        while let Ok(k) = neo_rt::list(vol.1, i, &mut name) {
            i += 1;
            let Ok(s) = core::str::from_utf8(&name[..k.min(name.len())]) else { continue };
            let inside = folder.is_none_or(|(_, p)| s.starts_with(p));
            if k > name.len() || !inside || !is_text(s) || s.starts_with("trash/") || s.starts_with("bin/") {
                continue;
            }
            let mut path = Txt::new();
            let _ = write!(path, "{}:{}", vol.0, s);
            let Some((b, n)) = load(shell, path.as_str(), LOOK) else { continue };
            if let Some(g) = needs(&b.0[NAME..NAME + n], out.0) {
                if !f(path.as_str(), g) {
                    return;
                }
            }
        }
    }
}

fn fix_all(shell: &Shell, under: Option<&str>) {
    let (mut done, mut left) = (0, 0);
    // The list changes while files are written, so: one at a time, each
    // time from the start, and past those that were not mended.
    loop {
        let (mut at, mut next) = (0, None);
        search(shell, under, &mut |p, _| {
            if at < left {
                at += 1;
                return true;
            }
            let mut t = Txt::new();
            t.push(p);
            next = Some(t);
            false
        });
        let Some(p) = next else { break };
        match fix(shell, p.as_str(), None) {
            Ok(set) => {
                done += 1;
                println!("  {}: {}", p, set_name(set));
            }
            Err(e) => {
                left += 1;
                println!("  {}: {}", p, e);
            }
        }
    }
    println!("CHARSET: {} {}, {} {}", tr("popravljeno", "mended"), done, tr("ostavljeno", "left as they were"), left);
}

pub fn command(shell: &mut Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let (word, file, as_word, set) = (w.next().unwrap_or(""), w.next(), w.next(), w.next());
    let is = |a: &str, b: &str| word.eq_ignore_ascii_case(a) || word.eq_ignore_ascii_case(b);
    if word.is_empty() || is("open", "otvori") {
        return window(shell);
    }
    if is("list", "spisak") {
        return crate::notes::charsetconvert(shell, "list");
    }
    match file {
        Some(f) if is("guess", "pogodi") => guess(shell, f),
        Some(f) if is("fix", "popravi") && (f.eq_ignore_ascii_case("all") || f.eq_ignore_ascii_case("sve")) => {
            fix_all(shell, as_word)
        }
        Some(f) if is("fix", "popravi") => {
            let set = match (as_word, set) {
                (Some(_), Some(s)) => match charset::by_name(s) {
                    Some(c) => Some(c),
                    None => {
                        return println!("CHARSET: {} {} (CHARSET LIST)", s, tr("nije poznat skup", "is not known"))
                    }
                },
                _ => None,
            };
            match fix(shell, f, set) {
                Ok(set) => println!(
                    "CHARSET: {} {} ({}); {} {}.old",
                    f,
                    tr("je sada UTF-8", "is UTF-8 now"),
                    set_name(set),
                    tr("stari je", "the old one is"),
                    f
                ),
                Err(e) => println!("CHARSET: {}: {}", f, e),
            }
        }
        _ => println!(
            "{}",
            tr(
                "CHARSET | GUESS <fajl> | FIX <fajl> [AS <skup>] | FIX ALL [<fascikla>] | LIST",
                "CHARSET | GUESS <file> | FIX <file> [AS <set>] | FIX ALL [<folder>] | LIST",
            )
        ),
    }
}

// ------------------------------------------------------------------ the window

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
const PICK: u32 = 0xC8DAEE;
const LINE: u32 = 0xD4D8DC;

const FILES: usize = 40;
const ROWS: usize = 7;
/// The rows of the two lists, the sets' buttons, the text.
const FY: i32 = 28;
const SY: i32 = 152;
const TY: i32 = 184;
const LINES: usize = 10;
const BY: i32 = 352;

static mut FOUND: [([u8; 100], u8, u8); FILES] = [([0; 100], 0, 0); FILES];

fn found(k: usize) -> (&'static str, u8) {
    // One command at a time, on Neo DOS's one thread.
    let (b, n, sure) = unsafe { &(*core::ptr::addr_of!(FOUND))[k.min(FILES - 1)] };
    (core::str::from_utf8(&b[..*n as usize]).unwrap_or(""), *sure)
}

struct Win {
    files: usize,
    sel: usize,
    /// The chosen file's text, its sets, and the one shown.
    text: Option<(Big, usize)>,
    sets: [Option<charset::Guess>; 3],
    set: usize,
    shown: Option<Big>,
    long: usize,
    said: Txt,
}

impl Win {
    fn find(&mut self, shell: &Shell) {
        let to = unsafe { &mut *core::ptr::addr_of_mut!(FOUND) };
        let mut n = 0;
        search(shell, None, &mut |p, g| {
            if p.len() <= 100 {
                to[n].0[..p.len()].copy_from_slice(p.as_bytes());
                (to[n].1, to[n].2) = (p.len() as u8, g.sure);
                n += 1;
            }
            n < FILES
        });
        self.files = n;
        self.sel = self.sel.min(n.saturating_sub(1));
        self.read(shell);
    }

    /// Reads the chosen file and its first guess.
    fn read(&mut self, shell: &Shell) {
        (self.text, self.shown, self.sets, self.set) = (None, None, [None; 3], 0);
        if self.files == 0 {
            return;
        }
        self.text = load(shell, found(self.sel).0, LOOK);
        if let Some((b, n)) = self.text.as_ref() {
            self.sets = charset::rank(&b.0[NAME..NAME + n]);
        }
        self.turn();
    }

    fn turn(&mut self) {
        (self.shown, self.long) = (None, 0);
        if let (Some((b, n)), Some(g), Some(out)) = (&self.text, self.sets[self.set], Big::new(LOOK * 3)) {
            self.long = turned(g.set, &b.0[NAME..NAME + n], out.0).unwrap_or(0);
            self.shown = Some(out);
        }
    }

    fn mend(&mut self, shell: &Shell) {
        let Some(g) = self.sets[self.set] else { return };
        let file = found(self.sel).0;
        match fix(shell, file, Some(g.set)) {
            Ok(_) => {
                self.said = tr("Popravljen: ", "Mended: ");
                self.said.push(file);
                self.said.push(tr(" (stari je .old)", " (the old one is .old)").as_str());
            }
            Err(e) => self.said = e,
        }
        self.find(shell);
    }
}

static MENU: [Row; 5] = [
    row("Popravi ovaj", "Mend this one", ("Enter", "Enter"), b"\r"),
    row("Popravi sve sigurne", "Mend all the sure ones", ("A", "A"), b"a").under(),
    row("Drugo pismo", "Another set", ("K", "K"), b"k"),
    row("Traži ponovo", "Look again", ("F", "F"), b"f").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

const BUTTONS: [((&str, &str), u8, i32); 4] = [
    (("Enter Popravi ovaj", "Enter Mend this one"), b'\r', 168),
    (("A Sve sigurne", "A All the sure ones"), b'a', 168),
    (("K Drugo pismo", "K Another set"), b'k', 128),
    (("F Traži ponovo", "F Look again"), b'f', 128),
];

fn draw(c: &Canvas, e: &Win) {
    c.rect(0, 0, W, H, BACK);
    let mut t = tr("Tekstovi sa starim pismima: ", "Texts in old letters: ");
    let _ = write!(t, "{}", e.files);
    c.text(8, 7, t.as_str(), 1, ACCENT);
    c.rect(8, FY, 624, ROWS as i32 * 17 + 2, PANEL);
    c.frame(8, FY, 624, ROWS as i32 * 17 + 2, LINE);
    if e.files == 0 {
        let none = tr(
            "Nema ih: sve što je na diskovima čita se kako treba.",
            "There are none: all on the disks reads as it should.",
        );
        c.text(16, FY + 8, none.as_str(), 1, INK);
    }
    let first = e.sel.saturating_sub(ROWS - 1);
    for (r, k) in (first..e.files.min(first + ROWS)).enumerate() {
        let y = FY + 1 + r as i32 * 17;
        if k == e.sel {
            c.rect(10, y, 620, 17, PICK);
        }
        let (f, sure) = found(k);
        c.text(16, y, f, 1, INK);
        let mut t = Txt::new();
        let _ = write!(t, "{} %", sure);
        c.text(586, y, t.as_str(), 1, if sure >= SURE { ACCENT } else { MUTED });
    }
    for (k, g) in e.sets.iter().enumerate() {
        let Some(g) = g else { continue };
        let x = 8 + k as i32 * 209;
        c.rect(x, SY, 206, 24, if k == e.set { PICK } else { PANEL });
        c.frame(x, SY, 206, 24, if k == e.set { ACCENT } else { LINE });
        c.text(x + 5, SY + 4, set_name(g.set).as_str().get(..24).unwrap_or(set_name(g.set).as_str()), 1, INK);
    }
    c.rect(8, TY, 624, LINES as i32 * 16 + 4, 0xFFFFFF);
    c.frame(8, TY, 624, LINES as i32 * 16 + 4, LINE);
    if let Some(b) = e.shown.as_ref() {
        let text = core::str::from_utf8(&b.0[..e.long]).unwrap_or("");
        c.set_clip((10, TY + 2, 620, LINES as i32 * 16));
        // From a line that tells something: the first past ASCII.
        let skip = text.lines().position(|l| !l.is_ascii()).unwrap_or(0).saturating_sub(2);
        for (k, l) in text.lines().skip(skip).take(LINES).enumerate() {
            let end = l.char_indices().nth(77).map_or(l.len(), |x| x.0);
            c.text(14, TY + 2 + k as i32 * 16, &l[..end], 1, INK);
        }
        c.clear_clip();
    }
    let mut x = 8;
    for ((sr, en), _, w) in BUTTONS {
        c.rect(x, BY, w, 22, PANEL);
        c.frame(x, BY, w, 22, ACCENT);
        c.text(x + 6, BY + 3, tr(sr, en).as_str(), 1, if e.files > 0 { INK } else { MUTED });
        x += w + 4;
    }
    let foot = if e.said.as_str().is_empty() {
        tr(
            "Strelice: fajl i pismo · čitaj tekst: ako su č, ć, š, ž dobri, Enter",
            "Arrows: the file and the set · read the text: if č, ć, š, ž are right, Enter",
        )
    } else {
        e.said
    };
    c.text(8, H - 20, foot.as_str(), 1, MUTED);
}

fn window(shell: &mut Shell) {
    crate::drawer::close_window();
    let Ok(win) = Window::open("Charset", W, H) else {
        return println!(
            "{}",
            tr(
                "Prozor treba radni sto; bez njega: CHARSET FIX ALL.",
                "The window needs the desk; without it: CHARSET FIX ALL."
            )
        );
    };
    let mut e = Win { files: 0, sel: 0, text: None, sets: [None; 3], set: 0, shown: None, long: 0, said: Txt::new() };
    e.find(shell);
    let mut ctx = Ctx::with_help("charset", (W, H));
    let (mut esc, mut redraw) = (0u8, true);
    'run: loop {
        while let Some(ev) = ctx.next_key(&win) {
            redraw = true;
            let on = if e.files > 0 { 0b11111 } else { 0b11000 };
            if ctx.table(&ev, (W, H), |_, _| (&MENU, on)) {
                continue;
            }
            let mut key = None;
            match ev {
                Event::Quit => break 'run,
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(k) if esc == 2 => {
                    esc = 0;
                    match k {
                        b'A' | b'B' if e.files > 0 => {
                            let by = if k == b'A' { -1 } else { 1 };
                            e.sel = (e.sel as i32 + by).clamp(0, e.files as i32 - 1) as usize;
                            e.read(shell);
                        }
                        b'C' | b'D' => key = Some(if k == b'C' { b'k' } else { b'j' }),
                        _ => {}
                    }
                }
                Event::Key(k) => (esc, key) = (0, Some(k)),
                Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                    let r = (y - FY - 1).div_euclid(17);
                    if (0..ROWS as i32).contains(&r) {
                        let k = e.sel.saturating_sub(ROWS - 1) + r as usize;
                        if k < e.files {
                            e.sel = k;
                            e.read(shell);
                        }
                    } else if (SY..SY + 24).contains(&y) {
                        let k = ((x - 8) / 209).clamp(0, 2) as usize;
                        if e.sets[k].is_some() {
                            e.set = k;
                            e.turn();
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
            match key.map(|k| k.to_ascii_lowercase()) {
                Some(b'\r' | b'\n') => e.mend(shell),
                Some(b'a') if e.files > 0 => {
                    fix_all(shell, None);
                    let was = e.files;
                    e.find(shell);
                    e.said = tr("Popravljeno: ", "Mended: ");
                    let _ = write!(e.said, "{}", was - e.files.min(was));
                    e.said.push(tr("; stari su pored, .old", "; the old ones are beside, .old").as_str());
                }
                Some(k @ (b'k' | b'j')) => {
                    let n = e.sets.iter().flatten().count().max(1);
                    e.set = (e.set + if k == b'k' { 1 } else { n - 1 }) % n;
                    e.turn();
                }
                Some(b'f') => {
                    e.said = Txt::new();
                    e.find(shell);
                }
                _ => {}
            }
        }
        redraw |= ctx.settle();
        if core::mem::take(&mut esc) == 1 {
            break;
        }
        if core::mem::take(&mut redraw) {
            draw(&win.canvas, &e);
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: LINE });
            let _ = win.drawn();
        }
        neo_rt::sleep(3);
    }
    let _ = win.close();
}

/// The lesson (LEARN CHARSET), beside the window.
pub(crate) const LESSON: [(&str, &str); 3] = [
    (
        "1. Prekopiraj na DH0: jedan stari tekst u kom umesto č, ć, š i ž stoji nešto drugo, pa pritisni F.",
        "1. Copy to DH0: one old text where č, ć, š and ž show as something else, then press F.",
    ),
    (
        "2. Pročitaj uzorak ispod spiska. Ako slova nisu dobra, K pokazuje sledeće pismo.",
        "2. Read the sample under the list. If the letters are not right, K shows the next set.",
    ),
    (
        "3. Kad su dobra, Enter. Fajl je sada UTF-8, a stari ostaje pored njega kao .old.",
        "3. When they are right, Enter. The file is UTF-8 now, and the old one stays beside it as .old.",
    ),
];
