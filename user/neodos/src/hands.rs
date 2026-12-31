//! Keys and the mouse for every hand (steps 1505 and 1506).
//!
//! - `HANDS` (SR `RUKE`): the window: every setting with minus and plus,
//!   a place to try the keys and one to try the double click.
//! - `ACCESS SLOW 300`, `ACCESS BOUNCE 200`, `ACCESS MOUSEKEYS ON`,
//!   `KEYREPEAT 400 30`.
//! - `MOUSE SPEED 5`, `ACCEL ON`, `LEFT ON`, `DOUBLE 500`, `WHEEL 3`,
//!   `NATURAL ON`, `SLOW CTRL`, `MOUSE RESET`.
//!
//! Kept in `ENVARC:hands`, twelve numbers in the order of `ROWS`, and put
//! to work in the kernel (fortress keys.rs, pointer.rs) at every start.
//!
//! End user: Prefs › Devices › Keyboard and mouse. Power user: the words
//! above, from scripts and Neo BASIC too.
//!
//! Inspired by: Input Preferences (Amiga Workbench 1.0, 1985), the Mouse
//! control panel (Mac System 1, 1984), Easy Access (Mac System 6, 1988),
//! AccessDOS (IBM and the Trace Center, 1990s).

use crate::ctxrun::{row, Ctx, Row};
use crate::tr;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;
use neo_ui::Paint;

const N: usize = 12;

/// One setting: names, its word, the smallest, the largest, the step, the
/// usual value, the number the kernel knows it by (0: the desk's).
struct Item {
    sr: &'static str,
    en: &'static str,
    word: &'static str,
    least: u32,
    most: u32,
    step: u32,
    usual: u32,
    kernel: u64,
    unit: Unit,
}

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Ms,
    Second,
    Switch,
    Lines,
    Key,
    Plain,
}

#[allow(clippy::too_many_arguments)] // a table's row
const fn i(
    sr: &'static str,
    en: &'static str,
    word: &'static str,
    range: (u32, u32, u32),
    usual: u32,
    kernel: u64,
    unit: Unit,
) -> Item {
    Item { sr, en, word, least: range.0, most: range.1, step: range.2, usual, kernel, unit }
}

const ON: (u32, u32, u32) = (0, 1, 1);
const ROWS: [Item; N] = [
    i("Taster se računa posle", "A key counts after", "slow", (0, 2000, 100), 0, neo_rt::KEYS_SLOW, Unit::Ms),
    i(
        "Ponovljen pritisak se ne računa",
        "A second press left out",
        "bounce",
        (0, 2000, 100),
        0,
        neo_rt::KEYS_BOUNCE,
        Unit::Ms,
    ),
    i("Miš sa brojčane tastature", "Mouse from the keypad", "mousekeys", ON, 0, neo_rt::KEYS_MOUSE, Unit::Switch),
    i("Držan taster čeka", "A held key waits", "wait", (0, 2000, 50), 400, neo_rt::KEYS_DELAY, Unit::Ms),
    i("pa se ponavlja", "then repeats", "rate", (5, 50, 5), 30, neo_rt::KEYS_RATE, Unit::Second),
    i("Brzina pokazivača", "Pointer speed", "speed", (1, 10, 1), 5, neo_rt::MOUSE_SPEED, Unit::Plain),
    i("Brz pokret ide dalje", "A quick move goes farther", "accel", ON, 0, neo_rt::MOUSE_ACCEL, Unit::Switch),
    i("Miš za levu ruku", "Mouse for the left hand", "left", ON, 0, neo_rt::MOUSE_LEFT, Unit::Switch),
    i("Dupli klik do", "Double click within", "double", (200, 1500, 50), 500, 0, Unit::Ms),
    i("Točkić pomera", "The wheel moves", "wheel", (1, 20, 1), 3, neo_rt::MOUSE_LINES, Unit::Lines),
    i("Točkić obrnuto", "The wheel turned over", "natural", ON, 0, neo_rt::MOUSE_NATURAL, Unit::Switch),
    i("Sporiji pokazivač uz", "Slower pointer with", "slowkey", (0, 3, 1), 0, neo_rt::MOUSE_SLOW_KEY, Unit::Key),
];
const DOUBLE: usize = 8;

/// The settings now.
pub(crate) fn now() -> [u32; N] {
    parse(crate::var_text("hands").unwrap_or(""))
}

fn parse(text: &str) -> [u32; N] {
    let mut v = [0; N];
    let mut words = text.split_whitespace();
    for (k, r) in ROWS.iter().enumerate() {
        v[k] = words.next().and_then(|w| w.parse().ok()).unwrap_or(r.usual).clamp(r.least, r.most);
    }
    v
}

/// Puts `ENVARC:hands` to work: called when it is loaded or changed.
pub fn apply_env(name: &str, text: &str) {
    if !name.eq_ignore_ascii_case("hands") {
        return;
    }
    let all = parse(text);
    // The desk: how far apart a double click may be, and what its Prefs
    // rows show (speed, left hand, mouse keys).
    let desk = all[DOUBLE] | all[5] << 16 | all[7] << 24 | all[2] << 25;
    neo_rt::tell_desk(neo_rt::MENU_PREFS, 22, desk as u64);
    for (r, &v) in ROWS.iter().zip(&all) {
        if r.kernel == 0 {
            continue;
        }
        // Shift, Ctrl and Alt are 1, 2 and 4 for the kernel.
        let v = if r.unit == Unit::Key && v > 0 { 1 << (v - 1) } else { v };
        let _ = neo_rt::key_set(crate::KEYBOARD, r.kernel, v as u64);
    }
}

pub(crate) fn save(v: &[u32; N]) {
    crate::setenv(line_of("save hands", v).as_str());
}

fn line_of(first: &str, v: &[u32; N]) -> Txt {
    let mut line = Txt::new();
    line.push(first);
    for n in v {
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!(" {}", n));
    }
    line
}

/// How long two clicks may be apart, in timer ticks (Quill's own too).
pub fn double_ticks() -> u64 {
    now()[DOUBLE] as u64 / 10
}

pub(crate) fn shown(k: usize, v: u32) -> Txt {
    let mut t = Txt::new();
    let mut put = |sr: &str, en: &str| {
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} {}", v, tr(sr, en).as_str()));
    };
    match ROWS[k].unit {
        Unit::Ms if v == 0 && k == 3 => return tr("ne ponavlja se", "never repeats"),
        Unit::Ms if v == 0 => return tr("odmah", "at once"),
        Unit::Ms => put("ms", "ms"),
        Unit::Second => put("u sekundi", "a second"),
        Unit::Switch => return if v == 1 { tr("uključeno", "on") } else { tr("isključeno", "off") },
        Unit::Lines => put(
            if v % 10 == 1 && v != 11 {
                "red"
            } else if (2..5).contains(&(v % 10)) && v < 10 {
                "reda"
            } else {
                "redova"
            },
            if v == 1 { "line" } else { "lines" },
        ),
        Unit::Key => {
            return [tr("isključeno", "off"), tr("Shift", "Shift"), tr("Ctrl", "Ctrl"), tr("Alt", "Alt")]
                [v as usize % 4]
        }
        Unit::Plain => put("od 10", "of 10"),
    }
    t
}

fn say(v: &[u32; N], from: usize, to: usize) {
    for k in from..to {
        // Bounce at zero is off, not "at once".
        let s = if k == 1 && v[k] == 0 { tr("isključeno", "off") } else { shown(k, v[k]) };
        println!("  {:<32} {}", tr(ROWS[k].sr, ROWS[k].en).as_str(), s.as_str());
    }
}

/// A word for a setting: a number, ON, OFF, SHIFT, CTRL, ALT.
fn value(k: usize, w: &str) -> Option<u32> {
    let is = |l: &[&str]| l.iter().any(|x| x.eq_ignore_ascii_case(w));
    let r = &ROWS[k];
    if is(&["off", "ne", "no", "isklj", "iskljuci"]) {
        return Some(if r.least > 0 { r.usual } else { 0 });
    }
    match r.unit {
        Unit::Switch if is(&["on", "da", "yes", "ukljuci"]) => return Some(1),
        Unit::Key => {
            return ["shift", "ctrl", "alt"].iter().position(|x| x.eq_ignore_ascii_case(w)).map(|n| n as u32 + 1)
        }
        _ => {}
    }
    let digits = w.trim_end_matches("ms");
    digits.parse::<u32>().ok().filter(|n| (r.least..=r.most).contains(n))
}

/// `ACCESS SLOW|BOUNCE|MOUSEKEYS <value>`: false when the word is not one
/// of these.
pub fn access(what: &str, w: &str) -> bool {
    let k = match what {
        w if w.eq_ignore_ascii_case("slow") || w.eq_ignore_ascii_case("spori") => 0,
        w if w.eq_ignore_ascii_case("bounce") || w.eq_ignore_ascii_case("odbojni") => 1,
        w if w.eq_ignore_ascii_case("mousekeys") || w.eq_ignore_ascii_case("mistasteri") => 2,
        _ => return false,
    };
    let mut v = now();
    match value(k, w) {
        Some(n) => {
            v[k] = n;
            save(&v);
            say(&v, k, k + 1);
        }
        None => println!("ACCESS SLOW 0..2000 | BOUNCE 0..2000 | MOUSEKEYS ON|OFF   (ms)"),
    }
    true
}

/// KEYREPEAT [<wait ms> [<a second>]|OFF].
pub fn repeat(arg: &str) {
    let mut v = now();
    let mut w = arg.split_whitespace();
    match (w.next(), w.next()) {
        (None, _) => {
            say(&v, 0, 5);
            println!("  KEYREPEAT 400 30 | OFF");
            return;
        }
        (Some(a), b) => match (value(3, a), b.map(|b| value(4, b))) {
            (Some(n), None) => v[3] = n,
            (Some(n), Some(Some(r))) => (v[3], v[4]) = (n, r),
            _ => {
                println!("KEYREPEAT 0..2000 5..50 | OFF");
                return;
            }
        },
    }
    save(&v);
    say(&v, 3, 5);
}

/// MOUSE [SPEED|ACCEL|LEFT|DOUBLE|WHEEL|NATURAL|SLOW <value>|RESET|WINDOW].
pub fn mouse(arg: &str) {
    let mut v = now();
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    let is = |l: &[&str]| l.iter().any(|x| x.eq_ignore_ascii_case(what));
    if what.is_empty() {
        println!("{}", tr("Miš (MOUSE / MIS):", "The mouse (MOUSE):"));
        say(&v, 5, N);
        println!("  MOUSE SPEED 1..10 | ACCEL ON|OFF | LEFT ON|OFF | DOUBLE 200..1500 | WHEEL 1..20 | NATURAL ON|OFF");
        println!("  MOUSE SLOW SHIFT|CTRL|ALT|OFF | RESET | WINDOW");
        return;
    }
    if is(&["window", "prozor"]) {
        return window();
    }
    if is(&["reset", "vrati"]) {
        for k in 5..N {
            v[k] = ROWS[k].usual;
        }
        save(&v);
        say(&v, 5, N);
        return;
    }
    let k = match () {
        _ if is(&["speed", "brzina"]) => 5,
        _ if is(&["accel", "ubrzanje"]) => 6,
        _ if is(&["left", "levi", "levoruki"]) => 7,
        _ if is(&["double", "dupli"]) => 8,
        _ if is(&["wheel", "tockic", "točkić"]) => 9,
        _ if is(&["natural", "obrnuto"]) => 10,
        _ if is(&["slow", "sporo"]) => 11,
        _ => {
            println!(
                "MOUSE [SPEED|ACCEL|LEFT|DOUBLE|WHEEL|NATURAL|SLOW <{}>|RESET|WINDOW]",
                tr("vrednost", "value").as_str()
            );
            return;
        }
    };
    match w.next().and_then(|x| value(k, x)) {
        Some(n) => {
            v[k] = n;
            save(&v);
            say(&v, k, k + 1);
        }
        None => println!("MOUSE {} {}..{}", ROWS[k].word, ROWS[k].least, ROWS[k].most),
    }
}

const W: i32 = 560;
const H: i32 = 398;
const PAGE: u32 = 0xECECEC;
const PANEL: u32 = 0xFBFAF6;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x5A5A5A;
const ACCENT: u32 = 0x2F6FD0;
const LAMP: u32 = 0x2E9E4F;
const TOP: i32 = 14;
const RH: i32 = 24;
/// Minus, the value, plus.
const MX: i32 = 324;
const PX: i32 = 516;
const BW: i32 = 28;
/// The two places to try things.
const TRY: (i32, i32, i32, i32) = (16, 324, 330, 48);
const LIGHT: (i32, i32, i32, i32) = (360, 324, 184, 48);
const FOOT: i32 = 374;

const MENU: [Row; 4] = [
    row("Više (desno)", "More (Right)", ("Desno", "Right"), b"\x1b[C"),
    row("Manje (levo)", "Less (Left)", ("Levo", "Left"), b"\x1b[D").under(),
    row("Sve kako je bilo na početku", "Everything as it came", ("F8", "F8"), b"\x12").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

/// Where row `k` stands: the mouse's part a little lower.
fn row_y(k: usize) -> i32 {
    TOP + k as i32 * RH + if k >= 5 { 14 } else { 0 }
}

struct Page {
    v: [u32; N],
    at: usize,
    typed: [u8; 64],
    n: usize,
    lit: bool,
    /// Milliseconds between the last two clicks.
    gap: Option<u64>,
}

fn draw(c: &Canvas, p: &Page) {
    c.rect(0, 0, W, H, PAGE);
    c.rect(16, row_y(5) - 8, W - 32, 1, 0xC4C4C4);
    for (k, r) in ROWS.iter().enumerate() {
        let y = row_y(k);
        if k == p.at {
            c.rect(10, y - 3, W - 20, RH - 2, PANEL);
            c.frame(10, y - 3, W - 20, RH - 2, ACCENT);
        }
        c.text(18, y + 1, tr(r.sr, r.en).as_str(), 1, INK);
        let mut px = crate::ui::Pixels(c);
        for (x, sign) in [(MX, "-"), (PX, "+")] {
            let r = (x, y - 1, BW, 20);
            if !px.button(r, false, false) {
                c.frame(r.0, r.1, r.2, r.3, MUTED);
            }
            // Greyed out at the end of its range, never hidden.
            let done = if sign == "-" { p.v[k] <= ROWS[k].least } else { p.v[k] >= ROWS[k].most };
            c.text(x + 10, y + 1, sign, 1, if done { 0xA8A8A8 } else { INK });
        }
        let s = if k == 1 && p.v[k] == 0 { tr("isključeno", "off") } else { shown(k, p.v[k]) };
        let w = s.as_str().chars().count() as i32 * 8;
        c.text((MX + BW + PX - w) / 2, y + 1, s.as_str(), 1, INK);
    }
    c.rect(TRY.0, TRY.1, TRY.2, TRY.3, 0xFFFFFF);
    c.frame(TRY.0, TRY.1, TRY.2, TRY.3, MUTED);
    c.text(TRY.0 + 6, TRY.1 + 4, tr("Probaj tastere ovde:", "Try the keys here:").as_str(), 1, MUTED);
    let t = core::str::from_utf8(&p.typed[..p.n]).unwrap_or("");
    let skip = t.chars().count().saturating_sub(38);
    let from = t.char_indices().nth(skip).map_or(0, |c| c.0);
    let x = c.text(TRY.0 + 6, TRY.1 + 25, &t[from..], 1, INK);
    c.rect(x + 1, TRY.1 + 25, 2, 16, ACCENT);
    c.rect(LIGHT.0, LIGHT.1, LIGHT.2, LIGHT.3, if p.lit { LAMP } else { 0xFFFFFF });
    c.frame(LIGHT.0, LIGHT.1, LIGHT.2, LIGHT.3, MUTED);
    let ink = if p.lit { 0xFFFFFF } else { INK };
    c.text(LIGHT.0 + 8, LIGHT.1 + 6, tr("Dupli klik ovde", "Double click here").as_str(), 1, ink);
    if let Some(ms) = p.gap {
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} ms", ms));
        c.text(LIGHT.0 + 8, LIGHT.1 + 26, t.as_str(), 1, ink);
    }
    let foot = if p.v[2] == 1 {
        tr(
            "1 do 9 pomera, 5 klik, + dupli, - desni, 0 drži, tačka pušta",
            "1 to 9 move, 5 clicks, + twice, - right, 0 holds, . lets go",
        )
    } else {
        tr(
            "Strelice: izbor i vrednost   F8: kao na početku   F1: pomoć   Esc",
            "Arrows: choose and change   F8: as it came   F1: help   Esc",
        )
    };
    c.text(16, FOOT + 6, foot.as_str(), 1, MUTED);
}

impl Page {
    /// One step up or down; every change works at once, and is kept once,
    /// when the window closes.
    fn change(&mut self, up: bool) {
        let r = &ROWS[self.at];
        let old = self.v[self.at];
        let new = if up { old + r.step } else { old.saturating_sub(r.step) }.clamp(r.least, r.most);
        if new != old {
            self.v[self.at] = new;
            crate::set_var(line_of("hands", &self.v).as_str());
        }
    }

    fn reset(&mut self) {
        for (v, r) in self.v.iter_mut().zip(&ROWS) {
            *v = r.usual;
        }
        crate::set_var(line_of("hands", &self.v).as_str());
    }

    /// The window closes: what changed goes to ENVARC:.
    fn end(&self, win: &Window, came: &[u32; N]) {
        let _ = win.close();
        if self.v != *came {
            save(&self.v);
        }
    }
}

/// The window *Keyboard and mouse*.
pub fn window() {
    crate::drawer::close_window();
    let title = if crate::dos_lang() >= 2 { "Ruke" } else { "Hands" };
    let Ok(win) = Window::open(title, W, H) else {
        // No desk: the same list as text.
        say(&now(), 0, N);
        return;
    };
    let mut p = Page { v: now(), at: 0, typed: [0; 64], n: 0, lit: false, gap: None };
    let came = p.v;
    let mut last: Option<u64> = None;
    let mut ctx = Ctx::with_help("hands", (W, H));
    let mut esc = 0u8;
    let mut redraw = true;
    loop {
        while let Some(e) = ctx.next(&win) {
            redraw = true;
            if ctx.table(&e, (W, H), |_, y| {
                if let Some(k) = (0..N).find(|&k| (row_y(k) - 3..row_y(k) + RH - 5).contains(&y)) {
                    p.at = k;
                }
                (&MENU, !0)
            }) {
                continue;
            }
            match e {
                Event::Quit => {
                    p.end(&win, &came);
                    return;
                }
                Event::Click { x, y, .. } => {
                    let inside =
                        |r: (i32, i32, i32, i32)| (r.0..r.0 + r.2).contains(&x) && (r.1..r.1 + r.3).contains(&y);
                    if inside(LIGHT) {
                        let t = crate::ticks().0;
                        p.gap = last.map(|l| (t - l) * 10).filter(|&g| g < 3000);
                        if p.gap.is_some_and(|g| g <= p.v[DOUBLE] as u64) {
                            p.lit = !p.lit;
                            last = None;
                        } else {
                            last = Some(t);
                        }
                    } else if let Some(k) = (0..N).find(|&k| (row_y(k) - 3..row_y(k) + RH - 5).contains(&y)) {
                        p.at = k;
                        if (MX..MX + BW).contains(&x) {
                            p.change(false);
                        } else if (PX..PX + BW).contains(&x) {
                            p.change(true);
                        }
                    }
                }
                Event::Wheel(n) | Event::WheelLines(n) => {
                    // The wheel walks the rows, so its lines can be tried.
                    let to = p.at as i64 - n as i64;
                    p.at = to.clamp(0, N as i64 - 1) as usize;
                }
                Event::Key(b) => match (esc, b) {
                    (0, 0x1B) => esc = 1,
                    (1, b'[') => esc = 2,
                    (1, b'O') => esc = 3,
                    (2, k) => {
                        esc = 0;
                        match k {
                            b'A' => p.at = (p.at + N - 1) % N,
                            b'B' => p.at = (p.at + 1) % N,
                            b'C' => p.change(true),
                            b'D' => p.change(false),
                            _ => {}
                        }
                    }
                    (3, k) => {
                        esc = 0;
                        if k == b'W' {
                            p.reset();
                        }
                    }
                    (_, 0x12) => p.reset(),
                    (_, 8 | 0x7F) => {
                        while p.n > 0 {
                            p.n -= 1;
                            if p.typed[p.n] & 0xC0 != 0x80 {
                                break;
                            }
                        }
                    }
                    (_, b) if b >= 0x20 => {
                        if p.n == p.typed.len() {
                            p.n = 0;
                        }
                        // A letter of two bytes stays whole at the start.
                        if p.n > 0 || b & 0xC0 != 0x80 {
                            p.typed[p.n] = b;
                            p.n += 1;
                        }
                    }
                    _ => esc = 0,
                },
                _ => {}
            }
        }
        redraw |= ctx.settle();
        if esc == 1 {
            p.end(&win, &came);
            return;
        }
        if core::mem::take(&mut redraw) {
            draw(&win.canvas, &p);
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: 0xC4CCD4 });
            let _ = win.drawn();
        }
        neo_rt::sleep(1);
    }
}
