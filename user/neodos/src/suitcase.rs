//! SUITCASE (SR `KOFER`, step 1563): the old computer's habits in Neo.
//!
//! - `SUITCASE`, `SUITCASE UNPACK`: the window *how it was, how it is in
//!   Neo*: the wheel, the double click, the keys, the mouse, the keyboard's
//!   letters, 24 or 12 hours, the picture on the desk, the colour, the
//!   pinned programs, bookmarks. Every line has a tick; nothing changes
//!   before *Start*, and *Undo* puts it back.
//! - `SUITCASE UNPACK PRETEND` says the same in words and changes nothing;
//!   `SUITCASE UNPACK ALL` does every line at once, for scripts and BASIC.
//! - `SUITCASE PACKER [USB0]` puts the packing script for Windows (step
//!   1560) on a stick; `SUITCASE UNDO`.
//!
//! It reads `NEO-SUITCASE/suitcase.json` from any disk, and without one the
//! registry file of the person on a mounted Windows disk
//! (neo-suitcase.library).
//!
//! End user: Neo menu › I'm coming from…. Power user: `FROM <disk or
//! folder>`, `ONLY wheel,clock,…`; the suitcase is a text file.
//!
//! Inspired by: Windows Easy Transfer (Microsoft, 2007), Migration
//! Assistant (Apple, 2003), Data Transfer Project (2018).

use crate::comeover::{list_under, LAYOUTS, NOT_PEOPLE};
use crate::ctxrun::{row, Ctx, Row};
use crate::production::Big;
use crate::{hands, tr, var_text, Shell, Txt};
use core::fmt::Write;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::println;
use neo_suitcase::{json, nearest, Habits, Word};

const DISKS: [&str; 5] = ["USB0:", "USB1:", "DH0:", "DH1:", "DH2:"];
const CASE: &str = "NEO-SUITCASE/";

/// The table's lines, their words for `ONLY`.
const WHEEL: usize = 0;
const LINES: usize = 1;
const DOUBLE: usize = 2;
const REPEAT: usize = 3;
const SPEED: usize = 4;
const LEFT: usize = 5;
const LETTERS: usize = 6;
const CLOCK: usize = 7;
const PICTURE: usize = 8;
const COLOUR: usize = 9;
const PINS: usize = 10;
const MARKS: usize = 11;
const N: usize = 13;
const NAMES: [(&str, &str, &str); N] = [
    ("wheel", "Smer točkića", "The wheel's way"),
    ("lines", "Redova po zupcu", "Lines a notch"),
    ("double", "Dupli klik", "Double click"),
    ("keys", "Držan taster", "A held key"),
    ("mouse", "Brzina miša", "Mouse speed"),
    ("left", "Ruka", "The hand"),
    ("letters", "Tastatura", "Keyboard"),
    ("clock", "Sat i datum", "Clock and date"),
    ("picture", "Slika na stolu", "Desk picture"),
    ("colour", "Boja", "Colour"),
    ("pins", "Prikačeni programi", "Pinned programs"),
    ("bookmarks", "Obeleživači", "Bookmarks"),
    ("defaults", "Pregledač i pošta", "Browser and mail"),
];

/// Pinned programs and Neo's own for each.
const SAME: [(&str, &str); 22] = [
    ("chrome", "Voyager"),
    ("firefox", "Voyager"),
    ("edge", "Voyager"),
    ("brave", "Voyager"),
    ("opera", "Voyager"),
    ("word", "Quill"),
    ("writer", "Quill"),
    ("notepad", "Quill"),
    ("excel", "Sheet"),
    ("libreoffice calc", "Sheet"),
    ("vlc", "SoundBox"),
    ("winamp", "SoundBox"),
    ("spotify", "SoundBox"),
    ("itunes", "SoundBox"),
    ("groove", "SoundBox"),
    ("media player", "SoundBox"),
    ("camera", "Snaps"),
    ("kamera", "Snaps"),
    ("calendar", "Calendar"),
    ("calculator", "Calc"),
    ("explorer", "Drawer"),
    ("audacity", "Talas"),
];

fn has(name: &str, word: &str) -> bool {
    name.len() >= word.len() && name.as_bytes().windows(word.len()).any(|w| w.eq_ignore_ascii_case(word.as_bytes()))
}

/// What was found, and where.
struct Case {
    h: Habits,
    /// `USB0:NEO-SUITCASE/`, or `DH1:Users/Ana/` for a Windows disk.
    dir: Txt,
    /// suitcase.json; None when the registry spoke.
    text: Option<(Big, usize)>,
    /// More people on the Windows disk than this one.
    people: usize,
    ticks: u32,
}

impl Case {
    fn json(&self) -> &str {
        self.text.as_ref().and_then(|(b, n)| core::str::from_utf8(&b.0[..*n]).ok()).unwrap_or("")
    }

    fn list(&self, key: &str, f: &mut dyn FnMut(&str)) {
        json::list(self.json(), key, &mut [0u8; 160], f);
    }

    fn many(&self, key: &str) -> usize {
        let mut n = 0;
        self.list(key, &mut |_| n += 1);
        n
    }

    fn at(&self, file: &str) -> Txt {
        let mut t = self.dir;
        t.push(file);
        t
    }

    /// Every pinned program's name.
    fn pinned(&self, f: &mut dyn FnMut(&str)) {
        if self.text.is_some() {
            return self.list("pinned", f);
        }
        let Some((vol, dir)) = self.dir.as_str().split_once(':') else { return };
        let mut d = Txt::new();
        d.push(dir);
        d.push("AppData/Roaming/Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar/");
        for name in list_under(vol, d.as_str()).unwrap_or("").lines() {
            if let Some(n) = name.strip_suffix(".lnk") {
                f(n);
            }
        }
    }

    /// The Neo programs for them, each once.
    fn favourites(&self) -> ([&'static str; 8], usize) {
        let (mut to, mut n) = ([""; 8], 0);
        self.pinned(&mut |p| {
            if let Some((_, neo)) = SAME.iter().find(|s| has(p, s.0)) {
                if n < 8 && !to[..n].contains(neo) {
                    to[n] = neo;
                    n += 1;
                }
            }
        });
        (to, n)
    }

    /// The desk picture's file, when it is there.
    fn picture(&self, shell: &Shell) -> Option<Txt> {
        let p = if self.text.is_some() {
            if self.h.wallpaper.1 == 0 {
                return None;
            }
            self.at(self.h.wallpaper.as_str())
        } else {
            self.at("AppData/Roaming/Microsoft/Windows/Themes/TranscodedWallpaper")
        };
        let f = shell.open(p.as_str())?;
        crate::close_after(f, Some(p))
    }

    /// The browsers' bookmark files.
    fn marks(&self, shell: &Shell, f: &mut dyn FnMut(&str, &str)) {
        for (name, folder) in
            [("Chrome", "Google/Chrome"), ("Edge", "Microsoft/Edge"), ("Brave", "BraveSoftware/Brave-Browser")]
        {
            let mut p = self.dir;
            if self.text.is_some() {
                let _ = write!(p, "bookmarks-{}.json", name);
            } else {
                let _ = write!(p, "AppData/Local/{}/User Data/Default/Bookmarks", folder);
            }
            if let Some(h) = shell.open(p.as_str()) {
                crate::close_after(h, ());
                f(name, p.as_str());
            }
        }
    }

    fn look(&self) -> Option<&'static neo_look::Look> {
        let mut colours = [0u32; neo_look::LOOKS.len()];
        for (c, l) in colours.iter_mut().zip(&neo_look::LOOKS) {
            // The contrast look is for the eyes, not for the taste.
            *c = if l.word == "contrast" { 0 } else { l.colours.accent };
        }
        nearest(self.h.accent?, &colours).map(|k| &neo_look::LOOKS[k])
    }

    /// Line `k`: how it was, how it will be in Neo, and what is left to do.
    fn line(&self, shell: &Shell, k: usize) -> (Txt, Txt, Does) {
        let (h, v) = (&self.h, hands::now());
        let nothing = (tr("nije zapisano", "not written down"), Txt::new(), Does::No);
        let set = |was: Txt, neo: Txt, same: bool| (was, neo, if same { Does::Same } else { Does::Yes });
        let way = |n: bool| if n { tr("strana prati prste", "the page follows") } else { tr("obično", "as usual") };
        match k {
            WHEEL => match h.natural {
                Some(n) => set(way(n), way(n), v[10] == n as u32),
                None if self.text.is_none() => (
                    tr("Windows to čuva drugde", "Windows keeps it elsewhere"),
                    tr("izaberi: MOUSE", "choose: MOUSE"),
                    Does::No,
                ),
                None => nothing,
            },
            LINES => match h.lines {
                Some(n) => set(hands::shown(9, n), hands::shown(9, n), v[9] == n),
                None => nothing,
            },
            DOUBLE => match h.double {
                Some(n) => set(hands::shown(8, n), hands::shown(8, n), v[8] == n),
                None => nothing,
            },
            REPEAT => match (h.wait, h.rate) {
                (Some(w), Some(r)) => {
                    let mut t = Txt::new();
                    let _ = write!(t, "{} ms, {}/s", w, r);
                    set(t, t, (v[3], v[4]) == (w, r))
                }
                _ => nothing,
            },
            SPEED => match h.speed {
                Some(n) => {
                    let mut t = hands::shown(5, n);
                    if h.accel == Some(true) {
                        t.push(tr(", ubrzava", ", quickens").as_str());
                    }
                    set(t, t, (v[5], v[6]) == (n, h.accel.unwrap_or(false) as u32))
                }
                None => nothing,
            },
            LEFT => match h.left {
                Some(l) => {
                    let t = if l { tr("leva", "left") } else { tr("desna", "right") };
                    set(t, t, v[7] == l as u32)
                }
                None => nothing,
            },
            LETTERS => {
                let mut was = Txt::new();
                for w in h.layouts.iter().filter(|w| w.1 > 0) {
                    if !was.as_str().is_empty() {
                        was.push(", ");
                    }
                    let known = LAYOUTS.iter().find(|l| l.0.eq_ignore_ascii_case(w.as_str()));
                    was.push(known.map_or(w.as_str(), |l| short(l.0)));
                }
                let first =
                    h.layouts.iter().find_map(|w| LAYOUTS.iter().find(|l| l.0.eq_ignore_ascii_case(w.as_str())));
                match first {
                    Some(l) => set(was, tr(l.2, l.3), var_text("kbd").unwrap_or("us").eq_ignore_ascii_case(l.1)),
                    None if h.layouts[0].1 > 0 => {
                        (was, tr("Neo nema taj raspored", "Neo has no such layout"), Does::No)
                    }
                    None => nothing,
                }
            }
            CLOCK => match h.hours12 {
                Some(t) => {
                    let mut was = Txt::new();
                    let _ = write!(was, "{} h", if t { 12 } else { 24 });
                    let mut neo = was;
                    if h.date.1 > 0 {
                        was.push(", ");
                        was.push(h.date.as_str());
                    }
                    neo.push(tr(", datum po jeziku", ", date by language").as_str());
                    set(was, neo, (var_text("clockhours") == Some("12")) == t)
                }
                None => nothing,
            },
            PICTURE => match self.picture(shell) {
                Some(p) => {
                    let whole = if self.h.wallpaper.1 > 0 { self.h.wallpaper.as_str() } else { p.as_str() };
                    let mut was = Txt::new();
                    was.push(whole.rsplit(['/', '\\']).next().unwrap_or(""));
                    set(was, tr("ista slika na stolu", "the same picture"), false)
                }
                None => nothing,
            },
            COLOUR => match (h.accent, self.look()) {
                (Some(c), Some(l)) => {
                    let mut was = Txt::new();
                    let _ = write!(was, "#{:06X}", c);
                    let mut neo = tr("izgled ", "the look ");
                    neo.push(l.name);
                    set(was, neo, var_text("look").unwrap_or("silver").eq_ignore_ascii_case(l.word))
                }
                _ => nothing,
            },
            PINS => {
                let mut was = Txt::new();
                self.pinned(&mut |p| {
                    if !was.as_str().is_empty() {
                        was.push(", ");
                    }
                    was.push(p);
                });
                let (to, n) = self.favourites();
                if was.as_str().is_empty() {
                    return nothing;
                }
                let mut neo = Txt::new();
                for (i, p) in to[..n].iter().enumerate() {
                    neo.push(if i > 0 { ", " } else { "" });
                    neo.push(p);
                }
                if n == 0 {
                    return (was, tr("nema zamene još", "none in Neo yet"), Does::No);
                }
                let now = var_text("favs").unwrap_or("");
                set(was, neo, to[..n].iter().all(|p| has(now, p)))
            }
            MARKS => {
                let mut was = Txt::new();
                self.marks(shell, &mut |name, _| {
                    if !was.as_str().is_empty() {
                        was.push(", ");
                    }
                    was.push(name);
                });
                if was.as_str().is_empty() {
                    return nothing;
                }
                set(was, tr("u BOOKMARKS", "into BOOKMARKS"), false)
            }
            _ => {
                let mut was = Txt::new();
                was.push(h.browser.as_str());
                if h.mail.1 > 0 && h.mail.as_str() != h.browser.as_str() {
                    was.push(if h.browser.1 > 0 { ", " } else { "" });
                    was.push(h.mail.as_str());
                }
                if was.as_str().is_empty() {
                    return nothing;
                }
                (was, tr("Voyager; pošta kasnije", "Voyager; mail comes later"), Does::No)
            }
        }
    }

    /// Ticks what differs; the look only when the person asks, because it
    /// changes the whole desk.
    fn tick(&mut self, shell: &Shell) {
        self.ticks = 0;
        for k in 0..N {
            if self.line(shell, k).2 == Does::Yes && k != COLOUR {
                self.ticks |= 1 << k;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Does {
    Yes,
    /// Neo has it like that already.
    Same,
    No,
}

/// A keyboard's name, short enough for the table.
fn short(id: &str) -> &'static str {
    match id {
        "0000081a" | "0000241a" => "SR lat",
        "00000c1a" | "0000281a" => "SR ћир",
        "00000409" => "US",
        "00000809" => "UK",
        "0000041a" => "HR",
        "00000424" => "SL",
        _ => "MK",
    }
}

// ----------------------------------------------------------------- finding it

fn suitcase_in(shell: &Shell, dir: &str) -> Option<Case> {
    let mut d = Txt::new();
    d.push(dir);
    if !dir.ends_with([':', '/']) {
        d.push("/");
    }
    let mut p = d;
    p.push("suitcase.json");
    let f = shell.open(p.as_str())?;
    let size = crate::close_after(f, neo_rt::file_size(f).unwrap_or(0));
    if size == 0 || size > 1 << 20 {
        return None;
    }
    let b = Big::new(size as usize + 1)?;
    let n = shell.read_all(p.as_str(), b.0)?;
    let h = Habits::from_json(core::str::from_utf8(&b.0[..n]).ok()?)?;
    Some(Case { h, dir: d, text: Some((b, n)), people: 1, ticks: 0 })
}

/// Person number `who` on a Windows disk.
fn windows_on(shell: &Shell, disk: &str, who: usize) -> Option<Case> {
    let vol = disk.trim_end_matches(':');
    let mut names = [Word::<60>::default(); 8];
    let mut n = 0;
    for line in list_under(vol, "Users/")?.lines() {
        let Some(name) = line.strip_suffix('/') else { continue };
        if n < names.len() && !NOT_PEOPLE.iter().any(|p| p.eq_ignore_ascii_case(name)) {
            names[n].set(name);
            n += 1;
        }
    }
    let name = names[..n].get(who % n.max(1))?;
    let mut dir = Txt::new();
    let _ = write!(dir, "{}:Users/{}/", vol, name.as_str());
    let mut p = dir;
    p.push("NTUSER.DAT");
    let f = shell.open(p.as_str())?;
    let h = Habits::from_hive(&mut |at, to| {
        let mut n = 0;
        while n < to.len() {
            match neo_rt::read(f, &mut to[n..], at as u64 + n as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        n
    });
    crate::close_after(f, ());
    Some(Case { h: h?, dir, text: None, people: n, ticks: 0 })
}

/// From `place`, or the first suitcase, or the first Windows disk.
fn find(shell: &Shell, place: Option<&str>, who: usize) -> Option<Case> {
    let mut c = match place {
        Some(p) => suitcase_in(shell, p)
            .or_else(|| {
                let mut d = Txt::new();
                d.push(p);
                d.push(if p.ends_with([':', '/']) { "" } else { ":" });
                d.push(CASE);
                suitcase_in(shell, d.as_str())
            })
            .or_else(|| windows_on(shell, p, who)),
        None => DISKS
            .iter()
            .find_map(|d| {
                let mut p = Txt::new();
                p.push(d);
                p.push(CASE);
                suitcase_in(shell, p.as_str())
            })
            .or_else(|| DISKS.iter().filter(|d| **d != "DH0:").find_map(|d| windows_on(shell, d, who))),
    }?;
    c.tick(shell);
    Some(c)
}

// ------------------------------------------------------------------ doing it

/// What stood before *Start*: hands, kbd, clockhours, look, favs, deskpic.
const VARS: [(&str, &str); 6] =
    [("hands", "0"), ("kbd", "us"), ("clockhours", "24"), ("look", "silver"), ("favs", "none"), ("deskpic", "off")];
static mut BEFORE: Option<[Txt; VARS.len()]> = None;

fn before() -> &'static mut Option<[Txt; VARS.len()]> {
    // One command at a time, on Neo DOS's one thread.
    unsafe { &mut *core::ptr::addr_of_mut!(BEFORE) }
}

/// Does the ticked lines; how many were done, and what did not work.
fn start(shell: &Shell, c: &Case) -> (usize, Option<Txt>) {
    let mut was = [Txt::new(); VARS.len()];
    for (w, (name, or)) in was.iter_mut().zip(VARS) {
        w.push(var_text(name).unwrap_or(or));
    }
    if before().is_none() {
        *before() = Some(was);
    }
    let (h, mut v) = (&c.h, hands::now());
    let on = |k: usize| c.ticks & 1 << k != 0;
    let (mut done, mut wrong) = (0, None);
    for (k, at, n) in [
        (WHEEL, 10, h.natural.map(|n| n as u32)),
        (LINES, 9, h.lines),
        (DOUBLE, 8, h.double),
        (REPEAT, 3, h.wait),
        (REPEAT, 4, h.rate),
        (SPEED, 5, h.speed),
        (SPEED, 6, h.accel.map(|a| a as u32)),
        (LEFT, 7, h.left.map(|l| l as u32)),
    ] {
        if let (true, Some(n)) = (on(k), n) {
            v[at] = n;
            done += !matches!(at, 4 | 6) as usize;
        }
    }
    if v != hands::now() {
        hands::save(&v);
    }
    if on(LETTERS) {
        if let Some(l) = h.layouts.iter().find_map(|w| LAYOUTS.iter().find(|l| l.0.eq_ignore_ascii_case(w.as_str()))) {
            crate::looks::keep("kbd", l.1);
            done += 1;
        }
    }
    if on(CLOCK) {
        crate::looks::keep("clockhours", if h.hours12 == Some(true) { "12" } else { "24" });
        done += 1;
    }
    if on(PINS) {
        let (to, n) = c.favourites();
        for p in &to[..n] {
            let mut t = Txt::new();
            t.push("add ");
            t.push(p);
            crate::bridges::favs(t.as_str());
        }
        done += 1;
    }
    if on(MARKS) {
        c.marks(shell, &mut |_, p| {
            let mut t = Txt::new();
            let _ = write!(t, "import \"{}\"", p);
            crate::modes::bookmarks(shell, t.as_str());
        });
        done += 1;
    }
    if on(COLOUR) {
        if let Some(l) = c.look() {
            crate::looks::keep("look", l.word);
            done += 1;
        }
    }
    // The picture last: it takes the longest.
    if let (true, Some(p)) = (on(PICTURE), c.picture(shell)) {
        match crate::deskpic::set(shell, p.as_str(), false) {
            Ok(()) => done += 1,
            Err(e) => wrong = Some(e),
        }
    }
    (done, wrong)
}

/// Everything as it stood before; false when nothing was done.
fn undo() -> bool {
    let Some(was) = before().take() else { return false };
    for (t, (name, or)) in was.iter().zip(VARS) {
        if var_text(name).unwrap_or(or) != t.as_str() {
            crate::looks::keep(name, t.as_str());
        }
    }
    true
}

/// The script for the old computer, onto a stick.
fn packer(shell: &Shell, to: Option<&str>) -> Result<Txt, Txt> {
    let to = match to {
        Some(t) => t.trim_end_matches([':', '/']),
        None => ["USB0", "USB1"]
            .into_iter()
            .find(|v| list_under(v, "").is_some())
            .ok_or_else(|| tr("Nema stika: ubaci ga, pa opet.", "There is no stick: put one in, then again."))?,
    };
    let mut place = Txt::new();
    let _ = write!(place, "{}:{}", to, CASE);
    let b = Big::new(64 * 1024).ok_or_else(|| tr("Nema memorije.", "Out of memory."))?;
    for file in ["Pack.cmd", "pack.ps1"] {
        let (mut from, mut on) = (Txt::new(), place);
        from.push("BOOT:tools/suitcase/");
        from.push(file);
        on.push(file);
        let n = shell.read_all(from.as_str(), b.0).unwrap_or(0);
        if n == 0 || !shell.put_quiet(on.as_str(), &b.0[..n]) {
            let mut e = tr("Ne može da upiše ", "Cannot write ");
            e.push(on.as_str());
            return Err(e);
        }
    }
    Ok(place)
}

// --------------------------------------------------------------------- words

fn none() {
    println!(
        "{}",
        tr(
            "Nema kofera ni Windows diska. SUITCASE PACKER stavlja skript na stik; na starom računaru dupli klik na Pack.cmd.",
            "No suitcase and no Windows disk. SUITCASE PACKER puts the script on a stick; on the old computer double-click Pack.cmd."
        )
    );
}

fn say(shell: &Shell, c: &Case) {
    println!("{} {}", tr("Kofer:", "The suitcase:"), c.dir.as_str());
    for (k, name) in NAMES.iter().enumerate() {
        let (was, neo, does) = c.line(shell, k);
        let mark = match does {
            Does::Yes if c.ticks & 1 << k != 0 => "[x]",
            Does::Yes => "[ ]",
            Does::Same => " = ",
            Does::No => " - ",
        };
        println!("{} {:<20} {} -> {}", mark, tr(name.1, name.2).as_str(), cut(&was, 30), neo.as_str());
    }
}

/// At most `n` letters.
fn cut(t: &Txt, n: usize) -> &str {
    let s = t.as_str();
    s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i])
}

pub fn command(shell: &mut Shell, arg: &str) {
    let mut words = arg.split_whitespace().peekable();
    let (mut unpack, mut pretend, mut all) = (false, false, false);
    let (mut from, mut only) = (None, None);
    let any = |w: &str, l: &[&str]| l.iter().any(|x| x.eq_ignore_ascii_case(w));
    while let Some(w) = words.next() {
        if any(w, &["unpack", "raspakuj"]) {
            unpack = true;
        } else if any(w, &["pretend", "proba"]) {
            pretend = true;
        } else if any(w, &["all", "sve"]) {
            all = true;
        } else if any(w, &["from", "sa"]) {
            from = words.next();
        } else if any(w, &["only", "samo"]) {
            only = words.next();
        } else if any(w, &["undo", "vrati"]) {
            return println!(
                "{}",
                if undo() {
                    tr("Vraćeno kako je bilo.", "Back as it was.")
                } else {
                    tr("Nema šta da se vrati.", "There is nothing to put back.")
                }
            );
        } else if any(w, &["packer", "pack", "spakuj"]) {
            return match packer(shell, words.next()) {
                Ok(p) => println!(
                    "{} {} {}",
                    tr("Na stiku:", "On the stick:"),
                    p.as_str(),
                    tr("Na starom računaru: dupli klik na Pack.cmd.", "On the old computer: double-click Pack.cmd.")
                ),
                Err(e) => println!("SUITCASE: {}", e.as_str()),
            };
        } else {
            return println!(
                "SUITCASE [UNPACK [PRETEND|ALL] [FROM <{}>] [ONLY wheel,clock,...]] | PACKER [USB0] | UNDO   (KOFER)",
                tr("disk", "disk")
            );
        }
    }
    if !pretend && !all && only.is_none() {
        return window(shell, from);
    }
    let _ = unpack;
    let Some(mut c) = find(shell, from, 0) else { return none() };
    if let Some(o) = only {
        c.ticks = 0;
        for w in o.split(',') {
            match NAMES.iter().position(|n| n.0.eq_ignore_ascii_case(w)) {
                Some(k) if c.line(shell, k).2 == Does::Yes => c.ticks |= 1 << k,
                Some(_) => {}
                None => {
                    return println!(
                        "SUITCASE ONLY wheel,lines,double,keys,mouse,left,letters,clock,picture,colour,pins,bookmarks"
                    )
                }
            }
        }
    }
    say(shell, &c);
    if pretend {
        return println!("{}", tr("Samo proba: ništa nije promenjeno.", "Only a try: nothing was changed."));
    }
    let (n, wrong) = start(shell, &c);
    if let Some(e) = wrong {
        println!("  {}: {}", tr("Slika na stolu", "Desk picture").as_str(), e.as_str());
    }
    println!("{} {}. SUITCASE UNDO {}", tr("Raspakovano:", "Unpacked:"), n, tr("vraća.", "puts it back."));
}

// ------------------------------------------------------------------- window

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xE7E2D8;
const PANEL: u32 = 0xFBFAF6;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x6C6860;
const ACCENT: u32 = 0x8A4B20;
const PICK: u32 = 0xF0DFC8;
const LINE: u32 = 0xD0C8B8;
const TY: i32 = 76;
const RH: i32 = 19;
const BY: i32 = 344;

static MENU: [Row; 8] = [
    row("Štikliraj ili skini", "Tick or untick", ("Razmak", "Space"), b" "),
    row("Sve ili ništa", "All or none", ("A", "A"), b"a").under(),
    row("Počni", "Start", ("Enter", "Enter"), b"\r"),
    row("Vrati kako je bilo", "Put it back", ("U", "U"), b"u").under(),
    row("Druga osoba na tom disku", "Another person on that disk", ("O", "O"), b"o"),
    row("Traži ponovo", "Look again", ("F", "F"), b"f"),
    row("Spakuj na stik", "The packer onto a stick", ("S", "S"), b"s").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

const FROM: [((&str, &str), &str, &str); 4] = [
    (("Windows", "Windows"), "", ""),
    (
        ("Mac", "Mac"),
        "Kofer za Mac stiže u verziji 1.1. Do tada: slike, muzika i dokumenti preko stika.",
        "The suitcase for a Mac comes in version 1.1. Until then: pictures, music and documents on a stick.",
    ),
    (
        ("Linux", "Linux"),
        "Kofer za Linux stiže u verziji 1.1. Do tada: slike, muzika i dokumenti preko stika.",
        "The suitcase for Linux comes in version 1.1. Until then: pictures, music and documents on a stick.",
    ),
    (
        ("Telefon", "Phone"),
        "Kontakti, poruke i slike sa telefona: koraci 1566 do 1572. Do tada: slike preko stika ili kartice.",
        "Contacts, messages and pictures from a phone: steps 1566 to 1572. Until then: pictures on a stick or a card.",
    ),
];

const BUTTONS: [((&str, &str), u8, i32); 5] = [
    (("Enter Počni", "Enter Start"), b'\r', 116),
    (("U Vrati", "U Undo"), b'u', 84),
    (("A Sve", "A All"), b'a', 68),
    (("F Traži ponovo", "F Look again"), b'f', 132),
    (("S Spakuj na stik", "S Packer to a stick"), b's', 168),
];

struct Win {
    case: Option<Case>,
    sel: usize,
    from: usize,
    who: usize,
    said: Txt,
    /// The lines, kept so that drawing does not read the disk.
    rows: [(Txt, Txt, Does); N],
}

impl Win {
    fn look(&mut self, shell: &Shell, place: Option<&str>) {
        self.case = find(shell, place, self.who);
        self.read(shell);
    }

    fn read(&mut self, shell: &Shell) {
        if let Some(c) = &self.case {
            for (k, r) in self.rows.iter_mut().enumerate() {
                *r = c.line(shell, k);
            }
        }
    }

    fn flip(&mut self) {
        if let Some(c) = self.case.as_mut().filter(|_| self.rows[self.sel].2 == Does::Yes) {
            c.ticks ^= 1 << self.sel;
        } else {
            self.said = match self.rows[self.sel].2 {
                Does::Same => tr("To je u Neo-u već tako.", "That is so in Neo already."),
                _ => tr("Tu Neo nema šta da promeni.", "Neo has nothing to change there."),
            };
        }
    }
}

/// `text` over as many lines as it needs, `n` letters each.
fn paragraph(c: &Canvas, (x, mut y): (i32, i32), n: usize, text: &str, ink: u32) {
    let mut line = Txt::new();
    let mut long = 0;
    for w in text.split(' ') {
        let l = w.chars().count();
        if long + l + 1 > n {
            c.text(x, y, line.as_str(), 1, ink);
            (line, long, y) = (Txt::new(), 0, y + 20);
        }
        line.push(w);
        line.push(" ");
        long += l + 1;
    }
    c.text(x, y, line.as_str(), 1, ink);
}

fn draw(c: &Canvas, e: &Win) {
    c.rect(0, 0, W, H, BACK);
    c.text(8, 10, tr("Dolazim sa:", "I'm coming from:").as_str(), 1, INK);
    for (k, f) in FROM.iter().enumerate() {
        let x = 148 + k as i32 * 104;
        c.rect(x, 6, 100, 24, if k == e.from { PICK } else { PANEL });
        c.frame(x, 6, 100, 24, if k == e.from { ACCENT } else { LINE });
        c.text(x + 8, 10, tr(f.0 .0, f.0 .1).as_str(), 1, if k == 0 { INK } else { MUTED });
    }
    let case = e.case.as_ref().filter(|_| e.from == 0);
    if e.from > 0 {
        c.rect(8, 40, 624, 296, PANEL);
        paragraph(c, (24, 60), 72, tr(FROM[e.from].1, FROM[e.from].2).as_str(), INK);
    } else if let Some(s) = case {
        let mut t = Txt::new();
        t.push(s.dir.as_str());
        let mut b = [0u8; 60];
        for key in ["computer", "packed"] {
            if let Some(w) = json::text(s.json(), key, &mut b).filter(|w| !w.is_empty()) {
                t.push(" · ");
                t.push(w);
            }
        }
        if s.text.is_none() {
            t.push(tr(" · pravo sa Windows diska", " · straight from the Windows disk").as_str());
        }
        c.text(8, 38, cut(&t, 77), 1, ACCENT);
        for (x, sr, en) in
            [(34, "", ""), (196, "kako je bilo", "how it was"), (404, "kako je u Neo-u", "how it is in Neo")]
        {
            c.text(x, 57, tr(sr, en).as_str(), 1, MUTED);
        }
        c.rect(8, TY - 2, 624, N as i32 * RH + 4, PANEL);
        c.frame(8, TY - 2, 624, N as i32 * RH + 4, LINE);
        for (k, (was, neo, does)) in e.rows.iter().enumerate() {
            let y = TY + k as i32 * RH;
            if k == e.sel {
                c.rect(10, y, 620, RH, PICK);
            }
            let ink = if *does == Does::Yes { INK } else { MUTED };
            if *does == Does::Yes {
                c.rect(14, y + 3, 13, 13, 0xFFFFFF);
                c.frame(14, y + 3, 13, 13, INK);
                if s.ticks & 1 << k != 0 {
                    c.line(17, y + 9, 19, y + 12, 2, ACCENT);
                    c.line(19, y + 12, 24, y + 5, 2, ACCENT);
                }
            } else if *does == Does::Same {
                c.text(17, y + 1, "=", 1, MUTED);
            }
            c.text(34, y + 1, tr(NAMES[k].1, NAMES[k].2).as_str(), 1, ink);
            c.text(196, y + 1, cut(was, 25), 1, ink);
            let mut x = 404;
            if let (COLOUR, Some(l)) = (k, s.look()) {
                // Both colours, so that the eye decides.
                for col in [s.h.accent.unwrap_or(0), l.colours.accent] {
                    c.rect(x, y + 3, 13, 13, col);
                    c.frame(x, y + 3, 13, 13, INK);
                    x += 17;
                }
            }
            c.text(x, y + 1, cut(neo, ((626 - x) / 8) as usize), 1, ink);
        }
        let mut t = tr("I u koferu: ", "Also inside: ");
        let _ = write!(
            t,
            "{} {}, {} {}, {} {}",
            s.many("programs"),
            tr("programa", "programs"),
            s.many("wifi"),
            tr("Wi-Fi (čekaju drajver)", "Wi-Fi (wait for the driver)"),
            s.many("fonts"),
            tr("fontova", "fonts")
        );
        if s.text.is_none() {
            t = tr(
                "Dokumenta i slike sa tog diska: COMEOVER WINDOWS",
                "Documents and pictures from it: COMEOVER WINDOWS",
            );
        }
        c.text(8, TY + N as i32 * RH + 5, t.as_str(), 1, MUTED);
    } else {
        c.rect(8, 40, 624, 296, PANEL);
        c.text(24, 54, tr("Još nema kofera.", "There is no suitcase yet.").as_str(), 1, ACCENT);
        for (k, (sr, en)) in [
            (
                "1. Ubaci stik i pritisni S: Neo stavlja na njega fasciklu NEO-SUITCASE.",
                "1. Put a stick in and press S: Neo puts the folder NEO-SUITCASE on it.",
            ),
            (
                "2. Na starom Windows računaru otvori je i dupli klik na Pack.cmd. Skript samo čita, ništa ne menja i ništa ne šalje.",
                "2. On the old Windows computer open it and double-click Pack.cmd. The script only reads, changes nothing and sends nothing.",
            ),
            ("3. Vrati stik ovde i pritisni F.", "3. Bring the stick back here and press F."),
            (
                "Ako je Windows na ovom računaru: MOUNT, pa F. Neo čita podešavanja pravo sa njegovog diska.",
                "If Windows is on this computer: MOUNT, then F. Neo reads the settings straight from its disk.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            paragraph(c, (24, 88 + [0, 32, 84, 128][k]), 72, tr(sr, en).as_str(), INK);
        }
    }
    let mut x = 8;
    for ((sr, en), key, w) in BUTTONS {
        let on = match key {
            b'\r' | b'a' => case.is_some(),
            b'u' => before().is_some(),
            _ => e.from == 0,
        };
        c.rect(x, BY, w, 24, PANEL);
        c.frame(x, BY, w, 24, if on { ACCENT } else { LINE });
        c.text(x + 6, BY + 4, tr(sr, en).as_str(), 1, if on { INK } else { MUTED });
        x += w + 5;
    }
    let foot = if e.said.as_str().is_empty() {
        tr(
            "Strelice i Razmak; ništa se ne menja pre Enter. F1 pomoć",
            "Arrows and Space; nothing changes before Enter. F1 help",
        )
    } else {
        e.said
    };
    c.text(8, H - 22, cut(&foot, 76), 1, if e.said.as_str().is_empty() { MUTED } else { ACCENT });
}

fn window(shell: &mut Shell, place: Option<&str>) {
    crate::drawer::close_window();
    let Ok(win) = Window::open("Suitcase", W, H) else {
        // Without the desk: the same in words.
        return match find(shell, place, 0) {
            Some(c) => say(shell, &c),
            None => none(),
        };
    };
    let mut e =
        Win { case: None, sel: 0, from: 0, who: 0, said: Txt::new(), rows: [(Txt::new(), Txt::new(), Does::No); N] };
    e.look(shell, place);
    let mut ctx = Ctx::with_help("suitcase", (W, H));
    let (mut esc, mut redraw) = (0u8, true);
    'run: loop {
        while let Some(ev) = ctx.next_key(&win) {
            redraw = true;
            let have = e.case.is_some() && e.from == 0;
            let people = e.case.as_ref().is_some_and(|c| c.people > 1);
            let on =
                if have { 0b111 } else { 0 } | (before().is_some() as u32) << 3 | (people as u32) << 4 | 0b1110_0000;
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
                        b'A' => e.sel = (e.sel + N - 1) % N,
                        b'B' => e.sel = (e.sel + 1) % N,
                        b'C' => (e.from, e.said) = ((e.from + 1) % FROM.len(), Txt::new()),
                        b'D' => (e.from, e.said) = ((e.from + FROM.len() - 1) % FROM.len(), Txt::new()),
                        _ => {}
                    }
                }
                Event::Key(k) => (esc, key) = (0, Some(k)),
                Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                    let r = (y - TY).div_euclid(RH);
                    if (6..30).contains(&y) && x >= 148 {
                        e.from = (((x - 148) / 104) as usize).min(FROM.len() - 1);
                        e.said = Txt::new();
                    } else if have && (0..N as i32).contains(&r) {
                        e.sel = r as usize;
                        key = Some(b' ');
                    } else if (BY..BY + 24).contains(&y) {
                        let mut at = 8;
                        for (_, k, w) in BUTTONS {
                            if (at..at + w).contains(&x) {
                                key = Some(k);
                            }
                            at += w + 5;
                        }
                    }
                }
                _ => {}
            }
            let Some(key) = key.map(|k| k.to_ascii_lowercase()) else { continue };
            e.said = Txt::new();
            match key {
                b' ' if have => e.flip(),
                b'a' if have => {
                    let full = (0..N).filter(|&k| e.rows[k].2 == Does::Yes).fold(0, |a, k| a | 1 << k);
                    if let Some(c) = e.case.as_mut() {
                        c.ticks = if c.ticks == full { 0 } else { full };
                    }
                }
                b'\r' | b'\n' if have => {
                    if let Some(c) = &e.case {
                        e.said = tr("Raspakujem…", "Unpacking…");
                        draw(&win.canvas, &e);
                        let _ = win.drawn();
                        let (n, wrong) = start(shell, c);
                        e.said = wrong.unwrap_or_else(|| {
                            let mut t = tr("Raspakovano: ", "Unpacked: ");
                            let _ = write!(t, "{}. ", n);
                            t.push(tr("U vraća kako je bilo.", "U puts it back.").as_str());
                            t
                        });
                    }
                    e.read(shell);
                    if let Some(c) = e.case.as_mut() {
                        c.ticks = 0;
                    }
                }
                b'u' if undo() => {
                    crate::deskpic::pending(shell);
                    e.read(shell);
                    if let Some(c) = e.case.as_mut() {
                        c.tick(shell);
                    }
                    e.said = tr("Vraćeno kako je bilo.", "Back as it was.");
                }
                b'o' => {
                    e.who += 1;
                    e.look(shell, place);
                }
                b'f' => {
                    e.look(shell, place);
                    if e.case.is_none() {
                        e.said = tr("Nema ga ni na jednom disku.", "It is on none of the disks.");
                    }
                }
                b's' => {
                    e.said = match packer(shell, None) {
                        Ok(p) => {
                            let mut t = tr("Na stiku je: ", "On the stick: ");
                            t.push(p.as_str());
                            t.push("Pack.cmd");
                            t
                        }
                        Err(e) => e,
                    }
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

/// The lesson (LEARN SUITCASE), beside the window.
pub(crate) const LESSON: [(&str, &str); 4] = [
    (
        "1. Ubaci USB stik i pritisni S. Neo stavlja na njega fasciklu NEO-SUITCASE sa skriptom za Windows.",
        "1. Put a USB stick in and press S. Neo puts the folder NEO-SUITCASE on it, with the script for Windows.",
    ),
    (
        "2. Na starom Windows računaru dupli klik na Pack.cmd. Pita za Wi-Fi lozinke i fontove; Enter znači ne.",
        "2. On the old Windows computer double-click Pack.cmd. It asks about Wi-Fi passwords and fonts; Enter means no.",
    ),
    (
        "3. Vrati stik i pritisni F. Pročitaj tabelu kako je bilo, kako je u Neo-u; Razmak skida štiklu.",
        "3. Bring the stick back and press F. Read the table how it was, how it is in Neo; Space takes a tick off.",
    ),
    (
        "4/4: Enter raspakuje: miš, tasteri i slika na stolu su kao kod kuće. U vraća sve kako je bilo.",
        "4/4: Enter unpacks: the mouse, the keys and the picture on the desk are as at home. U puts it all back.",
    ),
];
