//! The file requester: every disk and folder, for Open and Save as in
//! Quill and for sending over Bluetooth (the owner's S-188 test, 31
//! December 2026: Quill took documents only from the folder it was in).
//!
//! The disks stand on the left with their names, the folder is on the
//! right: folders first, then the files, by name. Documents is where it
//! starts when nothing else is known, never the only place.
//!
//! - Arrows, Page Up and Down, Home, End, the wheel; Enter or a second
//!   click opens. Backspace or the left arrow: the folder above. Tab: the
//!   next disk. A letter jumps to the next name that starts with it.
//! - F2 or *All files*: also the kinds the program does not open.
//! - Save as: the letters go into the name; Enter saves in the folder
//!   shown.
//!
//! End user: click the stick, click the document. Power user: the same
//! place in a command, `QUILL OPEN "USB0:My letter.docx"`.
//!
//! Inspired by: the AmigaOS ASL file requester (1990), ReqTools (Nico
//! François, 1991), the Mac's Standard File (1984).

use crate::{tr, Shell, Txt};
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use neo_gfx::{Canvas, Event, Window};

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xE4EAF2;
const PANEL: u32 = 0xFBFCFE;
const INK: u32 = 0x1C2430;
const MUTED: u32 = 0x5A6474;
const ACCENT: u32 = 0x1F5FBF;
const PICK: u32 = 0xCFE0F6;
const WARN: u32 = 0xB3261E;
const LINE: u32 = 0xB8C4D4;
/// The list: left, top, width, row height, rows.
const LX: i32 = 168;
const LY: i32 = 40;
const LW: i32 = W - LX - 8;
const RH: i32 = 20;
const ROWS: usize = 13;
/// The disks' column.
const DW: i32 = 152;
const DH: i32 = 28;
/// The name's field and the buttons.
const FY: i32 = 314;
const BY: i32 = 348;
const BH: i32 = 28;

/// Names the list holds (the folder may have more: said at the end).
const MOST: usize = 1024;
/// Bytes for those names.
const POOL: usize = 120 << 10;
/// The longest path of a file on a disk that is taken whole.
const NAME: usize = 220;

/// Also the files the program does not open.
static ALL: AtomicBool = AtomicBool::new(false);

/// The words of one requester.
pub struct Ask<'a> {
    /// Its title and the button that ends it, Serbian and English.
    pub title: (&'a str, &'a str),
    pub button: (&'a str, &'a str),
    /// Whether the program opens a file with this name.
    pub kinds: fn(&str) -> bool,
    /// Save as: the name to begin with.
    pub name: Option<&'a str>,
}

/// The folder on the screen: the names in one buffer, sorted.
struct Listing {
    pool: crate::production::Big,
    /// (start, length, folder).
    at: [(u32, u16, bool); MOST],
    n: usize,
    used: usize,
    /// Names that did not fit, and files passed over by their kind.
    more: usize,
    other: usize,
}

fn before(a: &str, b: &str) -> bool {
    let low = |s: &str| {
        let mut o = [0u8; 48];
        for (x, y) in o.iter_mut().zip(s.bytes()) {
            *x = y.to_ascii_lowercase();
        }
        o
    };
    (low(a), a) < (low(b), b)
}

impl Listing {
    fn name(&self, k: usize) -> &str {
        let (s, l, _) = self.at[k];
        core::str::from_utf8(&self.pool.0[s as usize..s as usize + l as usize]).unwrap_or("?")
    }

    fn folder(&self, k: usize) -> bool {
        self.at[k].2
    }

    fn add(&mut self, name: &str, folder: bool) {
        // Where it belongs: folders first, then by name.
        let mut lo = 0;
        let mut hi = self.n;
        while lo < hi {
            let m = (lo + hi) / 2;
            let first = if self.folder(m) != folder { self.folder(m) } else { before(self.name(m), name) };
            if first {
                lo = m + 1;
            } else {
                hi = m;
            }
        }
        if lo < self.n && self.folder(lo) == folder && self.name(lo) == name {
            return;
        }
        if self.n == MOST || self.used + name.len() > self.pool.0.len() {
            self.more += 1;
            return;
        }
        self.pool.0[self.used..self.used + name.len()].copy_from_slice(name.as_bytes());
        self.at.copy_within(lo..self.n, lo + 1);
        self.at[lo] = (self.used as u32, name.len() as u16, folder);
        self.used += name.len();
        self.n += 1;
    }

    fn fill(&mut self, shell: &Shell, folder: &str, kinds: fn(&str) -> bool) {
        (self.n, self.used, self.more, self.other) = (0, 0, 0, 0);
        let Some((v, pre)) = shell.resolve(folder) else { return };
        let mut name = [0u8; NAME];
        let mut i = 0u64;
        while let Ok(k) = neo_rt::list(crate::VOLUMES[v].1, i, &mut name) {
            i += 1;
            if k > name.len() {
                self.more += 1;
                continue;
            }
            let Ok(f) = core::str::from_utf8(&name[..k]) else { continue };
            let Some(rest) = f.strip_prefix(pre).filter(|r| !r.is_empty()) else { continue };
            // Neo's own and hidden things stay out (`.name`, `x.info`).
            if rest.starts_with('.') {
                continue;
            }
            match rest.split_once('/') {
                Some((sub, _)) => self.add(sub, true),
                None if ALL.load(Relaxed) || kinds(rest) => self.add(rest, false),
                None => self.other += 1,
            }
        }
    }
}

/// The disks that are here: their place in VOLUMES.
fn disks() -> ([usize; 8], usize) {
    let mut d = [0usize; 8];
    let mut n = 0;
    // BOOT: is Neo's own and cannot be written; it holds no documents.
    for (k, (vol, handle)) in crate::VOLUMES.iter().enumerate() {
        if *vol != "BOOT" && crate::present(*handle) {
            d[n] = k;
            n += 1;
        }
    }
    (d, n)
}

/// What a disk is, in a word, under its name: the partition's own name or
/// the kind.
fn disk_word(k: usize, labels: &str) -> Txt {
    let vol = crate::VOLUMES[k].0;
    let own = labels.lines().find_map(|l| {
        let (v, rest) = l.split_once(' ')?;
        let own = rest.split_once('"')?.1.split('"').next()?.trim();
        (v.eq_ignore_ascii_case(vol) && !own.is_empty()).then_some(own)
    });
    if let Some(own) = own {
        let mut t = Txt::new();
        t.push(own);
        return t;
    }
    match vol {
        "DH0" => tr("Neo disk", "Neo's disk"),
        "RAM" => tr("memorija", "memory"),
        "RAD" => tr("trajna memorija", "kept at restart"),
        "USB0" | "USB1" => tr("fleš", "flash stick"),
        _ => tr("disk", "disk"),
    }
}

fn cut(s: &str, n: usize) -> &str {
    s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i])
}

fn up(at: &mut Txt) -> Txt {
    let t = *at;
    let t = t.as_str().trim_end_matches('/');
    let end = t.rfind(['/', ':']).map_or(t.len(), |k| k + 1);
    let mut left = Txt::new();
    left.push(&t[end..]);
    *at = Txt::new();
    at.push(&t[..end]);
    left
}

/// The buttons at the bottom: left edge and width.
const BUTTONS: [(i32, i32); 4] = [(8, 120), (136, 190), (LX + LW - 232, 112), (LX + LW - 112, 112)];

/// Shows the requester in `win`, its corner at `place`, and waits. The
/// place chosen with its whole name (`USB0:My letter.docx`), or None when
/// it was given up.
pub fn choose(shell: &Shell, win: &Window, start: &str, ask: &Ask, place: (i32, i32)) -> Option<Txt> {
    let c: &Canvas = &win.canvas;
    let (ox, oy) = place;
    let mut at = Txt::new();
    let there = |f: &str| shell.resolve(f).is_some() && f.contains(':');
    at.push(if there(start) { start } else { "DH0:Documents/" });
    let mut list = Listing {
        pool: crate::production::Big::new(POOL)?,
        at: [(0, 0, false); MOST],
        n: 0,
        used: 0,
        more: 0,
        other: 0,
    };
    let mut label_buf = [0u8; 512];
    let got = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_VOLUMES, &mut label_buf).unwrap_or(0).min(512);
    let labels = core::str::from_utf8(&label_buf[..got]).unwrap_or("");
    let mut field = Txt::new();
    field.push(ask.name.unwrap_or(""));
    let saving = ask.name.is_some();
    let (mut esc, mut parm) = (0u8, 0u8);
    // Save as: this file is there already; the same answer again replaces it.
    let mut warned = Txt::new();
    // The name to stand on after going up a folder.
    let mut stand = Txt::new();
    'folder: loop {
        list.fill(shell, at.as_str(), ask.kinds);
        let (mut sel, mut top, mut redraw) = (0usize, 0usize, true);
        if let Some(k) = (0..list.n).find(|&k| list.name(k) == stand.as_str()) {
            sel = k;
        }
        let (disk, disk_n) = disks();
        let on_disk = shell.resolve(at.as_str()).map(|r| r.0);
        loop {
            if core::mem::take(&mut redraw) {
                top = top.min(sel).max((sel + 1).saturating_sub(ROWS));
                c.rect(ox, oy, W, H, BACK);
                c.frame(ox, oy, W, H, LINE);
                let mut t = tr(ask.title.0, ask.title.1);
                t.push("  ");
                t.push(at.as_str());
                c.text(ox + 10, oy + 12, cut(t.as_str(), 77), 1, ACCENT);
                // The disks.
                c.rect(ox + 8, oy + LY - 4, DW, ROWS as i32 * RH + 8, PANEL);
                c.frame(ox + 8, oy + LY - 4, DW, ROWS as i32 * RH + 8, LINE);
                for (i, &k) in disk[..disk_n].iter().enumerate() {
                    let y = oy + LY + i as i32 * (DH + 4);
                    if on_disk == Some(k) {
                        c.rect(ox + 10, y, DW - 4, DH + 2, PICK);
                    }
                    let mut t = Txt::new();
                    t.push(crate::VOLUMES[k].0);
                    t.push(":");
                    c.text(ox + 16, y, t.as_str(), 1, INK);
                    c.text(ox + 16, y + 14, cut(disk_word(k, labels).as_str(), 17), 1, MUTED);
                }
                // The folder.
                c.rect(ox + LX, oy + LY - 4, LW, ROWS as i32 * RH + 8, PANEL);
                c.frame(ox + LX, oy + LY - 4, LW, ROWS as i32 * RH + 8, LINE);
                for k in top..list.n.min(top + ROWS) {
                    let y = oy + LY + (k - top) as i32 * RH;
                    if k == sel {
                        c.rect(ox + LX + 2, y, LW - 4, RH, PICK);
                    }
                    let mut t = Txt::new();
                    t.push(cut(list.name(k), 54));
                    if list.folder(k) {
                        t.push("/");
                    }
                    c.text(ox + LX + 10, y + 2, t.as_str(), 1, if list.folder(k) { ACCENT } else { INK });
                }
                if list.n == 0 {
                    let t = if list.other > 0 {
                        tr(
                            "Ovde nema fajlova te vrste (F2: svi fajlovi).",
                            "No files of that kind here (F2: all files).",
                        )
                    } else {
                        tr("Ova fascikla je prazna.", "This folder is empty.")
                    };
                    c.text(ox + LX + 10, oy + LY + 2, t.as_str(), 1, MUTED);
                }
                // The name, or how many there are.
                if saving {
                    let label = tr("Ime:", "Name:");
                    c.text(ox + 16, oy + FY + 6, label.as_str(), 1, INK);
                    c.rect(ox + LX, oy + FY, LW, 26, PANEL);
                    c.frame(ox + LX, oy + FY, LW, 26, ACCENT);
                    // A long name shows its end.
                    let letters = field.as_str().chars().count();
                    let from = field.as_str().char_indices().nth(letters.saturating_sub(54)).map_or(0, |x| x.0);
                    let end = c.text(ox + LX + 8, oy + FY + 5, &field.as_str()[from..], 1, INK);
                    c.rect(end, oy + FY + 4, 2, 18, ACCENT);
                    if warned.as_str().ends_with(field.as_str().trim()) && !warned.as_str().is_empty() {
                        let t = tr("Već postoji! Enter zamenjuje.", "Is there! Enter replaces it.");
                        c.rect(ox + LX, oy + LY + (ROWS as i32 - 1) * RH, LW, RH + 4, WARN);
                        c.text(ox + LX + 10, oy + LY + (ROWS as i32 - 1) * RH + 4, t.as_str(), 1, 0xFFFFFF);
                    }
                } else {
                    let mut t = Txt::new();
                    if list.n > 0 {
                        let _ = write!(t, "{} / {}  ", sel + 1, list.n);
                        t.push(list.name(sel));
                    }
                    if list.more > 0 {
                        t.push(tr("  (ima ih još, ne staju)", "  (there are more, no room)").as_str());
                    }
                    c.text(ox + LX, oy + FY + 6, cut(t.as_str(), 57), 1, MUTED);
                }
                let all = ALL.load(Relaxed);
                for (k, &(x, w)) in BUTTONS.iter().enumerate() {
                    let word = match k {
                        0 => tr("Fascikla gore", "Folder up"),
                        1 if all => tr("Svi fajlovi: da (F2)", "All files: yes (F2)"),
                        1 => tr("Svi fajlovi: ne (F2)", "All files: no (F2)"),
                        2 => tr("Odustani", "Cancel"),
                        _ => tr(ask.button.0, ask.button.1),
                    };
                    let main = k == 3;
                    c.rect(ox + x, oy + BY, w, BH, if main { ACCENT } else { PANEL });
                    c.frame(ox + x, oy + BY, w, BH, if main { ACCENT } else { LINE });
                    let tw = word.as_str().chars().count() as i32 * 8;
                    c.text(ox + x + (w - tw) / 2, oy + BY + 6, word.as_str(), 1, if main { 0xFFFFFF } else { INK });
                }
                let _ = win.drawn();
            }
            let last = list.n.saturating_sub(1);
            let (mut go, mut above, mut done) = (false, false, false);
            while let Ok(Some(ev)) = win.poll() {
                redraw = true;
                match ev {
                    Event::Quit => return None,
                    Event::Key(0x1B) if esc == 0 => esc = 1,
                    Event::Key(b'[') if esc == 1 => (esc, parm) = (2, 0),
                    Event::Key(b'O') if esc == 1 => esc = 3,
                    Event::Key(k @ b'0'..=b'9') if esc == 2 => parm = k,
                    Event::Key(k) if esc >= 2 => {
                        match (esc, k, parm) {
                            (2, b'A', _) => sel = sel.saturating_sub(1),
                            (2, b'B', _) => sel = (sel + 1).min(last),
                            (2, b'D', _) => above = true,
                            (2, b'C', _) if list.n > 0 && list.folder(sel) => go = true,
                            (2, b'H', _) | (2, b'~', b'1') => sel = 0,
                            (2, b'F', _) | (2, b'~', b'4') => sel = last,
                            (2, b'~', b'5') => sel = sel.saturating_sub(ROWS - 1),
                            (2, b'~', b'6') => sel = (sel + ROWS - 1).min(last),
                            // F2.
                            (3, b'Q', _) => {
                                ALL.fetch_xor(true, Relaxed);
                                esc = 0;
                                stand = Txt::new();
                                continue 'folder;
                            }
                            _ => {}
                        }
                        esc = 0;
                    }
                    Event::Key(b'\r' | b'\n') => {
                        esc = 0;
                        // Save as: Enter is for the name.
                        if saving {
                            done = true;
                        } else {
                            go = true;
                        }
                    }
                    Event::Key(9) => {
                        // The next disk.
                        let now = disk[..disk_n].iter().position(|&k| Some(k) == on_disk).unwrap_or(0);
                        at = Txt::new();
                        at.push(crate::VOLUMES[disk[(now + 1) % disk_n.max(1)]].0);
                        at.push(":");
                        stand = Txt::new();
                        continue 'folder;
                    }
                    Event::Key(8 | 0x7F) if saving => {
                        let t = field;
                        let end = t.as_str().char_indices().last().map_or(0, |x| x.0);
                        field = Txt::new();
                        field.push(&t.as_str()[..end]);
                    }
                    Event::Key(8 | 0x7F) => above = true,
                    Event::Key(b) if saving && b >= 0x20 && !matches!(b, b'/' | b':' | b'"') => {
                        // UTF-8 comes byte by byte.
                        push_byte(&mut field, b);
                    }
                    Event::Key(b) if b > 0x20 && b < 0x7F && list.n > 0 => {
                        // The next name that starts with the letter.
                        let hit = (1..=list.n)
                            .map(|d| (sel + d) % list.n)
                            .find(|&k| list.name(k).as_bytes().first().is_some_and(|x| x.eq_ignore_ascii_case(&b)));
                        sel = hit.unwrap_or(sel);
                    }
                    Event::Wheel(d) | Event::WheelLines(d) => {
                        sel = if d > 0 { sel.saturating_sub(1) } else { (sel + 1).min(last) }
                    }
                    Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                        let (x, y) = (x - ox, y - oy);
                        let r = (y - LY).div_euclid(RH);
                        if (LX..LX + LW).contains(&x) && (0..ROWS as i32).contains(&r) && top + (r as usize) < list.n {
                            let k = top + r as usize;
                            // A folder opens at once, a file at the second click.
                            go = k == sel || list.folder(k);
                            sel = k;
                            if saving && !list.folder(k) {
                                go = false;
                                field = Txt::new();
                                field.push(list.name(k));
                            }
                        } else if (8..8 + DW).contains(&x) && y >= LY {
                            let i = ((y - LY) / (DH + 4)) as usize;
                            if i < disk_n {
                                at = Txt::new();
                                at.push(crate::VOLUMES[disk[i]].0);
                                at.push(":");
                                stand = Txt::new();
                                continue 'folder;
                            }
                        } else if (BY..BY + BH).contains(&y) {
                            match BUTTONS.iter().position(|&(bx, bw)| (bx..bx + bw).contains(&x)) {
                                Some(0) => above = true,
                                Some(1) => {
                                    ALL.fetch_xor(true, Relaxed);
                                    stand = Txt::new();
                                    continue 'folder;
                                }
                                Some(2) => return None,
                                Some(_) if saving => done = true,
                                Some(_) => go = true,
                                None => {}
                            }
                        }
                    }
                    _ => {}
                }
                if go || above || done {
                    break;
                }
            }
            if esc == 1 {
                return None;
            }
            if above {
                stand = up(&mut at);
                continue 'folder;
            }
            if done {
                let name = field.as_str().trim();
                if !name.is_empty() && at.as_str().len() + name.len() < 230 {
                    let mut full = at;
                    full.push(name);
                    let is = shell.open(full.as_str()).map(neo_rt::close).is_some();
                    if !is || warned.as_str() == full.as_str() {
                        return Some(full);
                    }
                    warned = full;
                    redraw = true;
                }
            }
            if go && list.n > 0 && at.as_str().len() + list.name(sel).len() < 230 {
                at.push(list.name(sel));
                if !list.folder(sel) {
                    return Some(at);
                }
                at.push("/");
                stand = Txt::new();
                continue 'folder;
            }
            neo_rt::sleep(3);
        }
    }
}

/// One byte of a letter: whole letters only go into the text, so the bytes
/// of one wait here until it is complete.
fn push_byte(t: &mut Txt, b: u8) {
    static mut PART: ([u8; 4], usize) = ([0; 4], 0);
    // Safe: Neo DOS runs one command at a time.
    let p = unsafe { &mut *core::ptr::addr_of_mut!(PART) };
    if !(0x80..0xC0).contains(&b) || p.1 >= 4 {
        p.1 = 0;
    }
    p.0[p.1] = b;
    p.1 += 1;
    if let Ok(s) = core::str::from_utf8(&p.0[..p.1]) {
        t.push(s);
        p.1 = 0;
    }
}
