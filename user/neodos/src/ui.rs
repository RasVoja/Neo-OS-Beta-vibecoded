//! `UI` and `CLASSES` (SR `KLASE`, step 1327, first part): Neo BOOPSI
//! from Neo DOS, for scripts, Neo BASIC (through `DOS`) and people who
//! write programs. A window's objects are made, tied with notes and drawn
//! with letters, so a layout can be tried without the desk.
//!
//! - `CLASSES [<class>]`: the public classes of neo-ui.library with their
//!   Amiga names; one class adds its attributes.
//! - `UI NEW <class> [IN <group>] [<text>]` (NEWOBJECT), `UI TEXT <id>
//!   <text>`, `UI SET <id> <attr> <value>` (SETATTR), `UI GET <id> <attr>`
//!   (GETATTR), `UI NOTIFY <id> <attr> [=<when>] <id> <attr>
//!   [TRIGGER|NOT|<n>]` (NOTIFY), `UI CLICK <x> <y>`, `UI SHOW [<width>]`,
//!   `UI LIST`, `UI CLEAR`.
//!
//! End user: nothing to learn (programs use it). Power user: the whole
//! object model from the command line.
//!
//! Inspired by: BOOPSI (AmigaOS 2.0, 1990), MUI's notification (1993),
//! ARexx ports driving MUI programs (1990s).

use crate::ctxrun::{row, Ctx, Row};
use crate::tr;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::{print, println};
use neo_ui::{Class, Id, Key, Paint, Put, Role, Ui, LETTERS, NONE, PIXELS};

static mut UI: Ui<64, 32> = Ui::new();

fn ui() -> &'static mut Ui<64, 32> {
    // Safe: Neo DOS runs one command at a time; only this module uses UI.
    unsafe { &mut *core::ptr::addr_of_mut!(UI) }
}

const COLS: usize = 100;
const ROWS: usize = 30;
static mut GRID: [[char; COLS]; ROWS] = [[' '; COLS]; ROWS];

struct Letters;

fn grid() -> &'static mut [[char; COLS]; ROWS] {
    // Safe: used only while one UI SHOW draws.
    unsafe { &mut *core::ptr::addr_of_mut!(GRID) }
}

fn put(x: i32, y: i32, c: char) {
    if (0..COLS as i32).contains(&x) && (0..ROWS as i32).contains(&y) {
        grid()[y as usize][x as usize] = c;
    }
}

impl Paint for Letters {
    fn fill(&mut self, r: (i32, i32, i32, i32), role: Role) {
        let c = if role == Role::Accent { '=' } else { ' ' };
        for y in r.1..r.1 + r.3.max(1) {
            for x in r.0..r.0 + r.2 {
                put(x, y, c);
            }
        }
    }
    fn frame(&mut self, r: (i32, i32, i32, i32), role: Role) {
        let (x1, y1) = (r.0 + r.2 - 1, r.1 + r.3 - 1);
        if r.3 <= 1 {
            // A one-line frame (a slider, a button): brackets; the object
            // with the keyboard's focus gets angle brackets.
            for x in r.0..=x1 {
                put(x, r.1, '-');
            }
            let (a, b) = if role == Role::Accent { ('<', '>') } else { ('[', ']') };
            put(r.0, r.1, a);
            put(x1, r.1, b);
            return;
        }
        for x in r.0..=x1 {
            put(x, r.1, '-');
            put(x, y1, '-');
        }
        for y in r.1..=y1 {
            put(r.0, y, '|');
            put(x1, y, '|');
        }
        for (x, y) in [(r.0, r.1), (x1, r.1), (r.0, y1), (x1, y1)] {
            put(x, y, '+');
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, _: Role) {
        for (i, c) in s.chars().enumerate() {
            put(x + i as i32, y, c);
        }
    }
}

fn first(arg: &str) -> (&str, &str) {
    let a = arg.trim();
    a.split_once(' ').map(|(x, y)| (x, y.trim())).unwrap_or((a, ""))
}

fn id_of(w: &str) -> Option<Id> {
    w.trim_start_matches('#').parse::<Id>().ok()
}

fn attr_of(w: &str) -> Option<u32> {
    let a = neo_ui::attr_by_name(w);
    if a.is_none() {
        println!("{}: {} (CLASSES <class>)", w, tr("nema tog atributa", "no such attribute"));
    }
    a
}

fn said(e: neo_ui::Error) {
    match e {
        neo_ui::Error::Full => {
            println!("{}", tr("UI: nema mesta za još objekata (64).", "UI: no room for more objects (64)."))
        }
        neo_ui::Error::NoSuchObject => {
            println!("{}", tr("UI: nema tog objekta (UI LIST).", "UI: no such object (UI LIST)."))
        }
        neo_ui::Error::NotAGroup => {
            println!("{}", tr("UI: samo grupa drži objekte.", "UI: only a group holds objects."))
        }
    }
}

/// CLASSES [<class>].
pub fn classes(arg: &str) {
    let a = arg.trim();
    if let Some(c) = (!a.is_empty()).then(|| neo_ui::class_by_name(a)).flatten() {
        let row = neo_ui::CLASSES.iter().find(|x| x.0 == c).copied();
        if let Some((_, name, alias, sr, en)) = row {
            println!("{} ({}): {}", name, alias, tr(sr, en));
        }
        println!("{}", tr("Atributi:", "Attributes:"));
        for (_, name, alias, kind) in neo_ui::ATTRS {
            let k = match kind {
                neo_ui::Kind::Number => tr("broj", "number"),
                neo_ui::Kind::YesNo => tr("da/ne", "yes/no"),
                neo_ui::Kind::Colour => tr("boja", "colour"),
            };
            println!("  {:<10} {:<24} {}", name, alias, k.as_str());
        }
        return;
    }
    println!("{} {} {}", neo_ui::NAME, tr("verzija", "version"), neo_ui::VERSION);
    println!("{}", tr("Javne klase (Amiga ime):", "Public classes (Amiga name):"));
    for (_, name, alias, sr, en) in neo_ui::CLASSES {
        println!("  {:<12} {:<16} {}", name, alias, tr(sr, en));
    }
    println!(
        "UI NEW|TEXT|SET|GET|NOTIFY|CLICK|KEY|ROW|ADD|REMOVE|MOVE|SORT|COLOUR|KILIM|SHOW|LIST|CLEAR; CLASSES <class>"
    );
}

/// UI ...
pub fn command(arg: &str) {
    let (w, rest) = first(arg);
    let u = ui();
    let is = |n: &[&str]| n.iter().any(|x| w.eq_ignore_ascii_case(x));
    if is(&["new", "novi"]) {
        let (cname, mut rest) = first(rest);
        let Some(class) = neo_ui::class_by_name(cname) else {
            println!("{}: {} (CLASSES)", cname, tr("nema te klase", "no such class"));
            return;
        };
        let mut parent = NONE;
        let (kw, after) = first(rest);
        // IN (SR U) only when a group's number follows: "U redu" on a
        // button is its text, not "in redu".
        if kw.eq_ignore_ascii_case("in") || kw.eq_ignore_ascii_case("u") {
            let (p, after2) = first(after);
            if let Some(g) = id_of(p) {
                parent = g;
                rest = after2;
            }
        }
        match u.new_object(class, parent) {
            Ok(id) => {
                let text = rest.trim_matches('"');
                if !text.is_empty() {
                    let _ = u.set_text(id, text);
                }
                println!("{} {}: {}", tr("Objekat", "Object"), id, neo_ui::class_name(class));
            }
            Err(e) => said(e),
        }
    } else if is(&["text", "tekst"]) {
        let (i, text) = first(rest);
        match id_of(i).map(|id| u.set_text(id, text.trim_matches('"'))) {
            Some(Ok(())) => {}
            Some(Err(e)) => said(e),
            None => println!("UI TEXT <id> <text>"),
        }
    } else if is(&["set", "postavi"]) {
        let mut p = rest.split_whitespace();
        let (Some(id), Some(a), Some(v)) =
            (p.next().and_then(id_of), p.next(), p.next().and_then(|v| v.parse::<i64>().ok()))
        else {
            println!("UI SET <id> <attr> <value>");
            return;
        };
        let Some(tag) = attr_of(a) else { return };
        match u.set(id, tag, v) {
            Ok(kept) => println!("#{} {} = {}", id, neo_ui::attr_name(tag), kept),
            Err(e) => said(e),
        }
    } else if is(&["get", "uzmi"]) {
        let mut p = rest.split_whitespace();
        let (Some(id), Some(a)) = (p.next().and_then(id_of), p.next()) else {
            println!("UI GET <id> <attr>");
            return;
        };
        let Some(tag) = attr_of(a) else { return };
        match u.get(id, tag) {
            Some(v) => println!("#{} {} = {}", id, neo_ui::attr_name(tag), v),
            None => said(neo_ui::Error::NoSuchObject),
        }
    } else if is(&["notify", "javi"]) {
        let mut p = rest.split_whitespace().peekable();
        let src = p.next().and_then(id_of);
        let tag = p.next();
        let when = p.next_if(|w| w.starts_with('=')).and_then(|w| w[1..].parse::<i64>().ok());
        let dst = p.next().and_then(id_of);
        let dtag = p.next();
        let put = match p.next() {
            None => Put::Triggered,
            Some(w) if w.eq_ignore_ascii_case("trigger") => Put::Triggered,
            Some(w) if w.eq_ignore_ascii_case("not") => Put::Not,
            Some(w) => Put::Fixed(w.parse().unwrap_or(0)),
        };
        let (Some(src), Some(tag), Some(dst), Some(dtag)) = (src, tag, dst, dtag) else {
            println!("UI NOTIFY <id> <attr> [=<when>] <id> <attr> [TRIGGER|NOT|<n>]");
            return;
        };
        let (Some(t1), Some(t2)) = (attr_of(tag), attr_of(dtag)) else { return };
        match u.notify(src, t1, when, dst, t2, put) {
            Ok(()) => println!(
                "{} #{} {} -> #{} {}",
                tr("Beleška:", "Note:"),
                src,
                neo_ui::attr_name(t1),
                dst,
                neo_ui::attr_name(t2)
            ),
            Err(e) => said(e),
        }
    } else if is(&["row", "red", "add", "dodaj", "remove", "ukloni", "move", "pomeri", "sort", "slozi", "složi"]) {
        rows(w, rest);
    } else if is(&["colour", "color", "boja"]) {
        colour(rest);
    } else if is(&["kilim"]) {
        println!(
            "{}",
            tr(
                "Pirotski ćilim, gotova paleta (UI BOJA <id> KILIM <n>):",
                "The Pirot kilim, a ready palette (UI COLOUR <id> KILIM <n>):"
            )
        );
        for (i, (rgb, sr, en)) in neo_ui::KILIM.iter().enumerate() {
            let mut b = [0u8; 7];
            println!("  {} {} {}", i + 1, neo_ui::hex(*rgb, &mut b), tr(sr, en));
        }
    } else if is(&["show", "pokazi", "pokaži"]) {
        show(rest.trim().parse::<i32>().unwrap_or(0));
    } else if is(&["window", "prozor"]) {
        let title = rest.trim();
        window_on(ui(), if title.is_empty() { "Neo Kit" } else { title });
    } else if is(&["click", "klik"]) {
        let mut p = rest.split_whitespace().filter_map(|v| v.parse::<i32>().ok());
        let (Some(x), Some(y)) = (p.next(), p.next()) else {
            println!("UI CLICK <x> <y>   (UI SHOW first)");
            return;
        };
        match u.click(x, y) {
            Some(id) if u.class(id) == Some(Class::Link) => link(id),
            Some(id) => println!(
                "{} #{} {}",
                tr("Klik na", "Click on"),
                id,
                neo_ui::class_name(u.class(id).unwrap_or(Class::Text))
            ),
            None => println!("{}", tr("Tu nema objekta.", "No object there.")),
        }
    } else if is(&["key", "taster"]) {
        // Step 1327: the keyboard, as on the desk: Tab moves the focus.
        let w = rest.trim();
        let any = |names: &[&str]| names.iter().any(|n| n.eq_ignore_ascii_case(w));
        let k = match () {
            _ if any(&["tab"]) => neo_ui::Key::Tab,
            _ if any(&["backtab", "shift+tab", "nazad"]) => neo_ui::Key::BackTab,
            _ if any(&["left", "levo"]) => neo_ui::Key::Left,
            _ if any(&["right", "desno"]) => neo_ui::Key::Right,
            _ if any(&["up", "gore"]) => neo_ui::Key::Up,
            _ if any(&["down", "dole"]) => neo_ui::Key::Down,
            _ if any(&["space", "enter", "press", "razmak", "pritisni"]) => neo_ui::Key::Press,
            _ => {
                println!("UI KEY TAB|BACKTAB|LEFT|RIGHT|UP|DOWN|SPACE");
                return;
            }
        };
        match u.key(k) {
            Some(id) if k == neo_ui::Key::Press && u.class(id) == Some(Class::Link) => link(id),
            Some(id) => {
                let class = u.class(id).unwrap_or(Class::Text);
                print!("{} #{} {}", tr("Fokus:", "Focus:"), id, neo_ui::class_name(class));
                if matches!(class, Class::Slider | Class::Check | Class::List | Class::Tabs) {
                    print!(" value={}", u.get(id, neo_ui::A_VALUE).unwrap_or(0));
                }
                println!();
            }
            None => println!("{}", tr("Taster nije uzeo nijedan objekat.", "No object took the key.")),
        }
    } else if is(&["list", "spisak"]) {
        for id in u.ids() {
            let mut depth = 0;
            let mut p = u.parent(id).unwrap_or(NONE);
            while p != NONE && depth < 8 {
                depth += 1;
                p = u.parent(p).unwrap_or(NONE);
            }
            for _ in 0..depth {
                print!("  ");
            }
            let class = u.class(id).unwrap_or(Class::Text);
            print!("#{} {}", id, neo_ui::class_name(class));
            if !u.text(id).is_empty() {
                print!(" \"{}\"", u.text(id));
            }
            if matches!(class, Class::Slider | Class::Text | Class::Check | Class::Process) {
                print!(" value={}", u.get(id, neo_ui::A_VALUE).unwrap_or(0));
            }
            println!();
        }
        println!("{} {}", u.notes(), tr("beleški", "notes"));
    } else if is(&["clear", "obrisi", "obriši"]) {
        u.clear();
        println!("{}", tr("UI: prazno.", "UI: empty."));
    } else {
        classes("");
    }
}

/// K33, K34, K40: rows of a list or tabs. UI ROW <id> <n> <text> edits
/// row n (from 1), UI ADD <id> <text> adds one at the end, UI REMOVE <id>
/// <n>, UI MOVE <id> <from> <to>, UI SORT <id> [DOWN].
fn rows(w: &str, rest: &str) {
    let u = ui();
    let (id, rest) = first(rest);
    let Some(id) = id_of(id).filter(|&i| matches!(u.class(i), Some(Class::List | Class::Tabs))) else {
        println!("{}", tr("UI: to nije spisak ni kartice (UI LIST).", "UI: that is not a list or tabs (UI LIST)."));
        return;
    };
    let is = |n: &[&str]| n.iter().any(|x| w.eq_ignore_ascii_case(x));
    let num = |x: &str| x.parse::<usize>().ok().filter(|&n| n >= 1).map(|n| n - 1);
    let r = if is(&["row", "red"]) {
        let (n, text) = first(rest);
        num(n).map(|n| u.set_row(id, n, text))
    } else if is(&["add", "dodaj"]) {
        Some(u.add_row(id, usize::MAX, rest))
    } else if is(&["remove", "ukloni"]) {
        num(rest).map(|n| u.remove_row(id, n))
    } else if is(&["move", "pomeri"]) {
        let (a, b) = first(rest);
        num(a).zip(num(b)).map(|(a, b)| u.move_row(id, a, b))
    } else {
        let down = ["down", "dole", "nadole"].iter().any(|x| rest.eq_ignore_ascii_case(x));
        Some(u.sort_rows(id, down))
    };
    match r {
        None => println!(
            "UI ROW <id> <n> <text> | ADD <id> <text> | REMOVE <id> <n> | MOVE <id> <from> <to> | SORT <id> [DOWN]"
        ),
        Some(Err(_)) => println!("{}", tr("UI: nema tog reda, ili nema mesta.", "UI: no such row, or no room.")),
        Some(Ok(())) => {
            let n = u.get(id, neo_ui::A_ENTRIES).unwrap_or(0);
            println!("#{} ({} {}): {}", id, n, tr("redova", "rows"), u.text(id));
        }
    }
}

/// K36: a link shows its address before it opens.
fn link(id: Id) {
    let a = ui().link_address(id);
    println!(
        "{} #{}: {} ({}: VOYAGER {})",
        tr("Veza", "Link"),
        id,
        a,
        tr("otvara se u Putniku", "opens in Voyager"),
        a
    );
}

/// K39: UI COLOUR <id> #rrggbb | KILIM <n>.
fn colour(rest: &str) {
    let u = ui();
    let (id, rest) = first(rest);
    let Some(id) = id_of(id) else {
        println!("UI COLOUR <id> #rrggbb | KILIM <n>   (UI KILIM)");
        return;
    };
    let (k, n) = first(rest);
    let rgb = if k.eq_ignore_ascii_case("kilim") {
        n.parse::<usize>().ok().and_then(|n| neo_ui::KILIM.get(n.wrapping_sub(1))).map(|c| c.0)
    } else {
        neo_ui::parse_hex(rest)
    };
    let Some(rgb) = rgb else {
        println!("UI COLOUR <id> #rrggbb | KILIM <n>   (UI KILIM)");
        return;
    };
    match u.set(id, neo_ui::A_COLOUR, rgb as i64) {
        Ok(_) => {
            let mut b = [0u8; 7];
            let (h, sa, v) = neo_ui::to_hsv(rgb);
            println!("#{} {} {} (H {} S {} V {})", id, tr("boja", "colour"), neo_ui::hex(rgb, &mut b), h, sa, v);
        }
        Err(e) => said(e),
    }
}

/// Step 1327: Neo BASIC's NEWOBJECT, SETATTR, GETATTR and NOTIFY work on
/// the same objects as UI (so `DOS "UI SHOW"` draws them).
pub fn call(op: u8, n: [i64; 4], words: &str) -> i64 {
    ui().call(op, n, words)
}

/// Lays out every root object one under the other, `width` letters wide,
/// and draws them with letters.
fn show(width: i32) {
    show_on(ui(), width);
}

static mut ABOUT: Ui<64, 32> = Ui::new();

/// ABOUT <program> (SR `OPROGRAMU`), K37: one About window for every Neo
/// program, built from neo-ui.library's objects: name and version, what it
/// is based on (with its *Inspired by*), the licence, where the authors
/// and translators are listed, and the way to its manual. False when the words name no program.
pub fn about(arg: &str) -> bool {
    // `ABOUT <program> WINDOW` (SR `OPROGRAMU <program> PROZOR`): the same
    // objects in a real window on the desk (step 617).
    let a = arg.trim();
    let (arg, in_window) = match a.rsplit_once(' ') {
        Some((name, w)) if w.eq_ignore_ascii_case("window") || w.eq_ignore_ascii_case("prozor") => (name, true),
        _ => (a, false),
    };
    let Some(p) = crate::progdocs::find(arg) else { return false };
    // Safe: Neo DOS runs one command at a time; only ABOUT uses it.
    let u = unsafe { &mut *core::ptr::addr_of_mut!(ABOUT) };
    u.clear();
    let line = |u: &mut Ui<64, 32>, parent: Id, class: Class, text: &str| {
        if let Ok(id) = u.new_object(class, parent) {
            let _ = u.set_text(id, text);
        }
    };
    let Ok(g) = u.new_object(Class::Group, NONE) else { return true };
    let mut title = [0u8; 120];
    let mut n = 0;
    let (name, word) = (tr(p.name.0, p.name.1), tr("O programu", "About"));
    for part in [name.as_str(), " · ", word.as_str()] {
        let b = part.as_bytes();
        let k = b.len().min(title.len() - n);
        title[n..n + k].copy_from_slice(&b[..k]);
        n += k;
    }
    line(u, g, Class::About, core::str::from_utf8(&title[..n]).unwrap_or(""));
    let mut v = [0u8; 80];
    if let Some(k) = crate::version_of(p.keys[0], &mut v) {
        line(u, g, Class::Text, core::str::from_utf8(&v[..k]).unwrap_or(""));
    }
    let based = tr(p.based.0, p.based.1);
    // A long line is cut where a word ends, so the window stays on screen.
    let mut rest = based.as_str();
    while !rest.is_empty() {
        let cut = if rest.chars().count() <= 60 {
            rest.len()
        } else {
            let at = rest.char_indices().nth(60).map_or(rest.len(), |c| c.0);
            rest[..at].rfind(' ').unwrap_or(at)
        };
        line(u, g, Class::Text, rest[..cut].trim());
        rest = rest[cut..].trim_start();
    }
    line(u, g, Class::Text, tr("Licenca: GNU GPL v3 ili novija.", "Licence: GNU GPL v3 or later.").as_str());
    line(
        u,
        g,
        Class::Text,
        tr(
            "Autori: projekat Neo (README.sr.md); prevodioci: docs/TRANSLATION-REVIEW.",
            "Authors: the Neo project (README.md); translators: docs/TRANSLATION-REVIEW.",
        )
        .as_str(),
    );
    line(u, g, Class::Link, tr("Uputstvo|HELP ", "Manual|HELP ").as_str());
    let _ = u.new_object(Class::Button, g).map(|b| u.set_text(b, tr("U redu", "OK").as_str()));
    if in_window {
        window_on(u, tr(p.name.0, p.name.1).as_str());
        return true;
    }
    show_on(u, 0);
    println!("{} HELP {}", tr("Kratka pomoć:", "Short help:"), p.keys[0]);
    true
}

/// Neo Kit's colours on the desk: page, ink, muted, line, accent.
const PAGE: u32 = 0xECECEC;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x707070;
const LINE: u32 = 0x9A9A9A;
const ACCENT: u32 = 0x2F6FD0;

/// Neo BOOPSI's painter for a real window: the objects in pixels, with the
/// Neo 8x16 font (step 617, the window base).
struct Pixels<'a>(&'a Canvas);

fn role_rgb(role: Role) -> u32 {
    match role {
        Role::Page => PAGE,
        Role::Ink => INK,
        Role::Muted => MUTED,
        Role::Line => LINE,
        Role::Accent => ACCENT,
    }
}

impl Paint for Pixels<'_> {
    fn fill(&mut self, r: (i32, i32, i32, i32), role: Role) {
        self.0.rect(r.0, r.1, r.2, r.3, role_rgb(role));
    }
    fn colour(&mut self, r: (i32, i32, i32, i32), rgb: u32) {
        self.0.rect(r.0, r.1, r.2, r.3, rgb);
    }
    fn frame(&mut self, r: (i32, i32, i32, i32), role: Role) {
        self.0.frame(r.0, r.1, r.2, r.3, role_rgb(role));
        if role == Role::Accent {
            // The object with the keyboard's focus: a second ring inside.
            self.0.frame(r.0 + 1, r.1 + 1, r.2 - 2, r.3 - 2, ACCENT);
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, role: Role) {
        self.0.text(x, y, s, 1, role_rgb(role));
    }
}

/// The root objects, one under the other: their ids and the size they need.
fn roots(u: &Ui<64, 32>, m: &neo_ui::Metrics) -> ([Id; 16], usize, i32, i32) {
    let mut roots = [NONE; 16];
    let mut k = 0;
    let (mut w, mut h) = (0, 0);
    for id in u.ids() {
        if u.parent(id) == Some(NONE) && k < roots.len() {
            roots[k] = id;
            k += 1;
            let (rw, rh) = u.min_size(id, m);
            w = w.max(rw);
            h += rh + m.spacing;
        }
    }
    (roots, k, w, h)
}

/// The right-click menu of a window made of objects (1412).
const MENU: [Row; 4] = [
    row("Pritisni izabrano", "Press the chosen one", ("Enter", "Enter"), b"\r"),
    row("Sledeće polje", "Next field", ("Tab", "Tab"), b"\t"),
    row("Prethodno polje", "Previous field", ("Shift+Tab", "Shift+Tab"), b"\x1b[Z").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

/// `UI WINDOW [<title>]` (SR `UI PROZOR`, step 617, the window base): the
/// objects made with UI, NEWOBJECT or a program, in a real window on the
/// desk. A click presses buttons, turns checks over, picks a list's row
/// and opens links; Tab and Shift+Tab move the focus, the arrows move a
/// slider or a list, Enter and Space press; Esc, the close box or an OK
/// button closes the window, and what changed is in UI LIST afterwards.
/// End user: a window like any other. Power user: the same objects, notes
/// and layout as UI SHOW, now in pixels.
/// Inspired by: MUI's windows built from objects (Amiga, 1993), BOOPSI
/// gadgets in Intuition windows (AmigaOS 2.0, 1990).
fn window_on(u: &mut Ui<64, 32>, title: &str) {
    let m = PIXELS;
    let (ids, k, need_w, need_h) = roots(u, &m);
    if k == 0 {
        println!("{}", tr("Nema objekata: prvo UI NOVI <klasa>.", "No objects: UI NEW <class> first."));
        return;
    }
    let pad = 8;
    // Room at the bottom for the window's size grip.
    let (w, h) = ((need_w + 2 * pad).clamp(240, 760), (need_h + 2 * pad + 16).clamp(96, 560));
    crate::drawer::close_window();
    let Ok(win) = Window::open(title, w, h) else {
        println!(
            "{}",
            tr(
                "UI PROZOR treba radni sto (Neo DOS je bez njega).",
                "UI WINDOW needs the desk (Neo DOS runs without it)."
            )
        );
        return;
    };
    let mut y = pad;
    for &id in &ids[..k] {
        let (_, rh) = u.min_size(id, &m);
        u.layout(id, (pad, y, w - 2 * pad, rh), &m);
        y += rh + m.spacing;
    }
    let draw = |u: &Ui<64, 32>, ctx: &Ctx| {
        let c = &win.canvas;
        c.rect(0, 0, w, h, PAGE);
        let mut p = Pixels(c);
        for &id in &ids[..k] {
            u.paint(id, &mut p);
        }
        ctx.paint(&win, &Colors { page: PAGE, ink: 0x1E1E1E, muted: 0x7A7A7A, accent: 0x2F6FD0, line: 0xC4CCD4 });
        let _ = win.drawn();
    };
    let mut ctx = Ctx::new();
    draw(u, &ctx);
    println!(
        "{}",
        tr(
            "Prozor je otvoren: klik, Tab, strelice, Enter; Esc ili U redu ga zatvara.",
            "The window is open: click, Tab, the arrows, Enter; Esc or OK closes it."
        )
    );
    let mut esc = 0u8;
    'run: loop {
        let mut changed = false;
        while let Some(e) = ctx.next(&win) {
            if ctx.table(&e, (w, h), |_, _| (&MENU, !0)) {
                changed = true;
                continue;
            }
            let key = match e {
                Event::Quit => break 'run,
                Event::Click { x, y, .. } => {
                    if let Some(id) = u.click(x, y) {
                        if u.class(id) == Some(Class::Link) {
                            link(id);
                        }
                        if closes(u, id) {
                            break 'run;
                        }
                    }
                    changed = true;
                    None
                }
                Event::Key(b) => {
                    let k = match (esc, b) {
                        (1, b'[') => {
                            esc = 2;
                            continue;
                        }
                        (2, b'A') => Some(Key::Up),
                        (2, b'B') => Some(Key::Down),
                        (2, b'C') => Some(Key::Right),
                        (2, b'D') => Some(Key::Left),
                        (2, b'Z') => Some(Key::BackTab),
                        (_, 0x1B) => {
                            esc = 1;
                            continue;
                        }
                        (1, _) => break 'run,
                        (_, b'\t') => Some(Key::Tab),
                        (_, b'\r' | b'\n' | b' ') => Some(Key::Press),
                        _ => None,
                    };
                    esc = 0;
                    k
                }
                _ => None,
            };
            if let Some(k) = key {
                if let Some(id) = u.key(k) {
                    if k == Key::Press && closes(u, id) {
                        break 'run;
                    }
                }
                changed = true;
            }
        }
        changed |= ctx.settle();
        // Esc alone (no arrow after it): the window closes.
        if esc == 1 {
            break;
        }
        if changed {
            draw(u, &ctx);
        }
        neo_rt::sleep(1);
    }
    let _ = win.close();
    println!(
        "{}",
        tr("Prozor je zatvoren (UI SPISAK pokazuje vrednosti).", "The window is closed (UI LIST shows the values).")
    );
}

/// Whether pressing `id` closes the window: a button that says OK, Close or
/// Cancel, in either language.
fn closes(u: &Ui<64, 32>, id: Id) -> bool {
    u.class(id) == Some(Class::Button)
        && ["ok", "u redu", "zatvori", "close", "cancel", "otkaži", "otkazi"]
            .iter()
            .any(|w| u.text(id).trim().eq_ignore_ascii_case(w))
}

fn show_on(u: &mut Ui<64, 32>, width: i32) {
    let width = width.clamp(0, COLS as i32);
    for row in grid().iter_mut() {
        *row = [' '; COLS];
    }
    let mut roots = [NONE; 16];
    let mut k = 0;
    for id in u.ids() {
        if u.parent(id) == Some(NONE) && k < roots.len() {
            roots[k] = id;
            k += 1;
        }
    }
    let mut y = 0;
    for &id in &roots[..k] {
        // The window is at least as wide as its objects need: a longer
        // Serbian or Cyrillic label makes it grow by itself.
        let (w, h) = u.min_size(id, &LETTERS);
        u.layout(id, (0, y, width.max(w).min(COLS as i32), h), &LETTERS);
        y += h;
    }
    for &id in &roots[..k] {
        u.paint(id, &mut Letters);
    }
    let last = (y as usize).min(ROWS);
    for row in &grid()[..last] {
        let n = row.iter().rposition(|&c| c != ' ').map_or(0, |i| i + 1);
        let mut line = [0u8; COLS * 4];
        let mut at = 0;
        for c in &row[..n] {
            at += c.encode_utf8(&mut line[at..]).len();
        }
        println!("{}", core::str::from_utf8(&line[..at]).unwrap_or(""));
    }
}
