//! One colour picker (step 619, K39): `COLOUR` (SR `BOJA`).
//!
//! - `COLOUR`: the window: six sliders (hue, saturation, brightness; red,
//!   green, blue), the Pirot kilim, the colours of the icon set in use and
//!   the last eight picked; the pipette takes a colour from anywhere on
//!   the desk. Enter keeps the colour, puts its code in the clipboard and
//!   closes.
//! - `COLOUR #C0302A` says a colour in every way and copies its code.
//! - `COLOUR LAST`: the last eight, `ENVARC:colours`.
//!
//! End user: click, slide, Enter; Ctrl+V anywhere. Power user: the codes,
//! `$()` in scripts, the same picker behind the icon editor's *Any colour*.
//!
//! Inspired by: the colour requester of MUI 4 (MorphOS, 2005), ReqTools'
//! palette (Amiga, 1991), the pipette of Deluxe Paint (Electronic Arts,
//! 1985).

use crate::ctxrun::{row, Ctx, Row};
use crate::tr;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;
use neo_ui::{from_hsv, hex, parse_hex, to_hsv, Paint, KILIM};

const W: i32 = 520;
const H: i32 = 340;
const PAGE: u32 = 0xECECEC;
const PANEL: u32 = 0xFBFAF6;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x6A6A6A;
const ACCENT: u32 = 0x2F6FD0;
/// The sliders.
const SX: i32 = 236;
const SW: i32 = 220;
const SY: i32 = 16;
const SH: i32 = 26;
/// The rows of ready colours.
const PX: i32 = 16;
const PY: i32 = 192;
const PS: i32 = 24;
const PH: i32 = 32;
const BY: i32 = 300;
const BUTTONS: [(&str, &str, u8); 4] = [
    ("Pipeta (P)", "Pipette (P)", b'p'),
    ("Kod # (K)", "Code # (K)", b'k'),
    ("Uzmi", "Take", b'\r'),
    ("Odustani", "Cancel", 0x1B),
];

const MENU: [Row; 6] = [
    row("Uzmi ovu boju", "Take this colour", ("Enter", "Enter"), b"\r"),
    row("Pipeta: sa bilo kog mesta", "Pipette: from anywhere", ("P", "P"), b"p"),
    row("Upiši kod #rrggbb", "Type a code #rrggbb", ("K", "K"), b"k").under(),
    row("Prethodna boja", "The colour before", ("U", "U"), b"u"),
    row("Suprotna boja", "The opposite colour", ("O", "O"), b"o").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

struct Pick {
    rgb: u32,
    /// Kept apart: a grey has no hue of its own to come back to.
    hsv: (i32, i32, i32),
    from: u32,
    slider: usize,
    before: u32,
    typing: Option<([u8; 6], usize)>,
    waits: bool,
    last: [u32; 8],
    last_n: usize,
    set: [u32; 16],
}

/// The last colours picked, newest first.
fn last() -> ([u32; 8], usize) {
    let mut out = [0; 8];
    let mut n = 0;
    for w in crate::var_text("colours").unwrap_or("").split_whitespace().filter_map(parse_hex).take(8) {
        out[n] = w;
        n += 1;
    }
    (out, n)
}

fn keep(rgb: u32) {
    let (old, n) = last();
    let mut line = Txt::new();
    line.push("save colours");
    let mut b = [0u8; 7];
    for c in core::iter::once(rgb).chain(old[..n].iter().copied().filter(|&c| c != rgb)).take(8) {
        line.push(" ");
        line.push(&hex(c, &mut b)[1..]);
    }
    crate::setenv(line.as_str());
}

fn copy(rgb: u32) {
    let mut b = [0u8; 7];
    crate::clip::set(hex(rgb, &mut b).as_bytes());
}

impl Pick {
    fn take(&mut self, rgb: u32) {
        if rgb != self.rgb {
            self.before = self.rgb;
        }
        self.rgb = rgb & 0xFF_FFFF;
        let (h, s, v) = to_hsv(self.rgb);
        self.hsv = (if s == 0 { self.hsv.0 } else { h }, if v == 0 { self.hsv.1 } else { s }, v);
    }

    fn value(&self, k: usize) -> (i32, i32) {
        match k {
            0 => (self.hsv.0, 359),
            1 => (self.hsv.1, 100),
            2 => (self.hsv.2, 100),
            k => (((self.rgb >> (8 * (5 - k))) & 255) as i32, 255),
        }
    }

    /// The colour with slider `k` at `v`, and the hue it stands for.
    fn at(&self, k: usize, v: i32) -> u32 {
        let (h, s, b) = self.hsv;
        match k {
            0 => from_hsv(v, s, b),
            1 => from_hsv(h, v, b),
            2 => from_hsv(h, s, v),
            k => {
                let shift = 8 * (5 - k) as u32;
                self.rgb & !(255 << shift) | (v.clamp(0, 255) as u32) << shift
            }
        }
    }

    fn slide(&mut self, k: usize, v: i32) {
        self.slider = k;
        let v = v.clamp(0, self.value(k).1);
        let rgb = self.at(k, v);
        if k < 3 {
            self.before = self.from;
            self.rgb = rgb;
            match k {
                0 => self.hsv.0 = v,
                1 => self.hsv.1 = v,
                _ => self.hsv.2 = v,
            }
        } else {
            self.take(rgb);
        }
    }

    /// The ready colour under a point.
    fn ready(&self, x: i32, y: i32) -> Option<u32> {
        let (c, r) = ((x - PX - 96).div_euclid(PS), (y - PY).div_euclid(PH));
        if (y - PY).rem_euclid(PH) >= PS - 2 {
            return None;
        }
        let c = usize::try_from(c).ok()?;
        match r {
            0 => KILIM.get(c).map(|k| k.0),
            1 => self.set.get(c).copied(),
            2 => self.last[..self.last_n].get(c).copied(),
            _ => None,
        }
    }
}

fn button_at(k: usize) -> (i32, i32, i32, i32) {
    (PX + k as i32 * 122, BY, 114, 26)
}

/// Black or white, whichever is read better on `rgb`.
fn on(rgb: u32) -> u32 {
    let l = 3 * ((rgb >> 16) & 255) + 6 * ((rgb >> 8) & 255) + (rgb & 255);
    if l > 1300 {
        0x101010
    } else {
        0xFFFFFF
    }
}

fn draw(c: &Canvas, p: &Pick) {
    let mut b = [0u8; 7];
    c.rect(0, 0, W, H, PAGE);
    // The colour, and the one it began from.
    c.paint(PX, SY, 200, 112, p.rgb);
    c.paint(PX, SY + 112, 200, 26, p.from);
    c.frame(PX - 1, SY - 1, 202, 140, INK);
    let code = match p.typing {
        Some((t, n)) => {
            let mut s = Txt::new();
            s.push("#");
            s.push(core::str::from_utf8(&t[..n]).unwrap_or(""));
            s.push("_");
            s
        }
        None => {
            let mut s = Txt::new();
            s.push(hex(p.rgb, &mut b));
            s
        }
    };
    c.text(PX + 12, SY + 40, code.as_str(), 2, on(p.rgb));
    c.text(PX + 12, SY + 117, tr("pre", "before").as_str(), 1, on(p.from));
    // The nearest kilim colour by name.
    let far = |a: u32, b: u32| {
        (0..3).map(|i| ((a >> (8 * i)) as i32 & 255) - ((b >> (8 * i)) as i32 & 255)).map(|d| d * d).sum::<i32>()
    };
    if let Some(k) = KILIM.iter().min_by_key(|k| far(k.0, p.rgb)) {
        let mut t = tr("blizu: ", "near: ");
        t.push(tr(k.1, k.2).as_str());
        c.text(PX, SY + 146, t.as_str(), 1, MUTED);
    }
    let names = [
        ("Ton", "Hue"),
        ("Zasićenje", "Saturat."),
        ("Svetlina", "Bright."),
        ("Crvena", "Red"),
        ("Zelena", "Green"),
        ("Plava", "Blue"),
    ];
    for (k, n) in names.iter().enumerate() {
        let y = SY + k as i32 * SH;
        let (v, most) = p.value(k);
        // The track shows what each place would give.
        for i in 0..SW / 2 {
            c.paint(SX + 2 * i, y, 2, 18, p.at(k, i * most / (SW / 2 - 1)));
        }
        let edge = if k == p.slider { ACCENT } else { MUTED };
        c.frame(SX - 1, y - 1, SW + 2, 20, edge);
        let x = SX + v * (SW - 1) / most;
        c.rect(x - 3, y - 3, 7, 24, INK);
        c.rect(x - 2, y - 2, 5, 22, 0xFFFFFF);
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}", v));
        c.text(SX + SW + 8, y + 1, t.as_str(), 1, INK);
        let w = tr(n.0, n.1);
        c.text(SX + 6, y + 1, w.as_str(), 1, on(p.at(k, 6 * most / SW)));
    }
    for (r, n) in [("Ćilim", "Kilim"), ("Ikone", "Icons"), ("Skorašnje", "Recent")].iter().enumerate() {
        let y = PY + r as i32 * PH;
        c.text(PX, y + 4, tr(n.0, n.1).as_str(), 1, INK);
        for i in 0..16 {
            let x = PX + 96 + i * PS;
            if let Some(rgb) = p.ready(x + 1, y + 1) {
                c.paint(x, y, PS - 4, PS - 4, rgb);
                c.frame(x, y, PS - 4, PS - 4, if rgb == p.rgb { ACCENT } else { MUTED });
            }
        }
    }
    for (k, n) in BUTTONS.iter().enumerate() {
        let r = button_at(k);
        let mut px = crate::ui::Pixels(c);
        let pressed = k == 0 && p.waits;
        if !px.button(r, k == 2, pressed) {
            c.frame(r.0, r.1, r.2, r.3, if k == 2 { ACCENT } else { MUTED });
        }
        let w = tr(n.0, n.1);
        let len = w.as_str().chars().count() as i32 * 8;
        c.text(r.0 + (r.2 - len) / 2 + 3, r.1 + 5, w.as_str(), 1, INK);
    }
    if p.waits {
        c.rect(PX, SY + 142, 206, 22, PANEL);
        c.text(PX + 2, SY + 146, tr("Klikni bilo gde na stolu", "Click anywhere on the desk").as_str(), 1, ACCENT);
    }
}

/// The picker's window, starting at `from`; the colour taken, or None.
pub fn pick(from: u32) -> Option<u32> {
    crate::drawer::close_window();
    let win = Window::open(if crate::dos_lang() >= 2 { "Boja" } else { "Colour" }, W, H).ok()?;
    win.want_release();
    let (l, ln) = last();
    let mut p = Pick {
        rgb: 0,
        hsv: (0, 0, 0),
        from,
        slider: 0,
        before: from,
        typing: None,
        waits: false,
        last: l,
        last_n: ln,
        set: crate::iconsets::start_palette().1,
    };
    p.take(from);
    p.before = from;
    let mut ctx = Ctx::with_help("colour", (W, H));
    let mut esc = 0u8;
    let mut redraw = true;
    loop {
        let mut done = None;
        while let Some(e) = ctx.next(&win) {
            redraw = true;
            if ctx.table(&e, (W, H), |x, y| {
                if let Some(c) = p.ready(x, y) {
                    p.take(c);
                }
                (&MENU, if p.before == p.rgb { !(1 << 3) } else { !0 })
            }) {
                continue;
            }
            let mut key = None;
            match e {
                Event::Quit => {
                    let _ = win.close();
                    return None;
                }
                Event::Colour(c) => {
                    p.waits = false;
                    p.take(c);
                }
                Event::Click { x, y, .. } => {
                    let k = (y - SY + 4).div_euclid(SH);
                    if (0..6).contains(&k) && (SX - 4..SX + SW + 4).contains(&x) {
                        let most = p.value(k as usize).1;
                        p.slide(k as usize, (x - SX) * most / (SW - 1));
                    } else if let Some(c) = p.ready(x, y) {
                        p.take(c);
                    } else {
                        key = (0..BUTTONS.len())
                            .find(|&k| {
                                let r = button_at(k);
                                (r.0..r.0 + r.2).contains(&x) && (r.1..r.1 + r.3).contains(&y)
                            })
                            .map(|k| BUTTONS[k].2);
                        if key == Some(0x1B) {
                            done = Some(None);
                        }
                    }
                }
                Event::Release { x, y } => {
                    // A slider let go farther along: it goes there.
                    let k = p.slider as i32;
                    if (SY + k * SH - 12..SY + k * SH + 30).contains(&y) && (SX - 40..SX + SW + 40).contains(&x) {
                        let most = p.value(p.slider).1;
                        p.slide(p.slider, (x - SX) * most / (SW - 1));
                    }
                }
                Event::Wheel(n) | Event::WheelLines(n) => {
                    let k = p.slider;
                    p.slide(k, p.value(k).0 + n.signum() as i32 * 2);
                }
                Event::Key(b) => key = Some(b),
                _ => {}
            }
            let Some(b) = key else { continue };
            if let Some((mut t, mut n)) = p.typing {
                match b {
                    b'\r' | b'\n' => {
                        if let Some(c) = core::str::from_utf8(&t[..n]).ok().and_then(parse_hex) {
                            p.take(c);
                        }
                        p.typing = None;
                        continue;
                    }
                    0x1B => p.typing = None,
                    8 | 0x7F => n = n.saturating_sub(1),
                    b if b.is_ascii_hexdigit() && n < 6 => {
                        t[n] = b;
                        n += 1;
                    }
                    _ => {}
                }
                if p.typing.is_some() {
                    p.typing = Some((t, n));
                    if let Some(c) = core::str::from_utf8(&t[..n]).ok().and_then(parse_hex) {
                        p.take(c);
                    }
                }
                continue;
            }
            match (esc, b) {
                (0, 0x1B) => esc = 1,
                (1, b'[') => esc = 2,
                (2, k) => {
                    esc = 0;
                    let s = p.slider;
                    match k {
                        b'A' => p.slider = (s + 5) % 6,
                        b'B' => p.slider = (s + 1) % 6,
                        b'C' => p.slide(s, p.value(s).0 + 1),
                        b'D' => p.slide(s, p.value(s).0 - 1),
                        _ => {}
                    }
                }
                (_, b'\t') => p.slider = (p.slider + 1) % 6,
                (_, b'p' | b'P') => p.waits = win.pick_colour().is_ok(),
                (_, b'k' | b'K' | b'#') => p.typing = Some(([0; 6], 0)),
                (_, b'u' | b'U') => p.take(p.before),
                (_, b'o' | b'O') => p.take(!p.rgb & 0xFF_FFFF),
                (_, b'\r' | b'\n') => done = Some(Some(p.rgb)),
                _ => esc = 0,
            }
        }
        redraw |= ctx.settle();
        if esc == 1 {
            done = Some(None);
        }
        if let Some(r) = done {
            let _ = win.close();
            if let Some(c) = r {
                keep(c);
            }
            return r;
        }
        if core::mem::take(&mut redraw) {
            draw(&win.canvas, &p);
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: 0xC4CCD4 });
            let _ = win.drawn();
        }
        neo_rt::sleep(1);
    }
}

fn say(rgb: u32) {
    let mut b = [0u8; 7];
    let (h, s, v) = to_hsv(rgb);
    println!(
        "{}  RGB {} {} {}  HSV {} {} {}",
        hex(rgb, &mut b),
        (rgb >> 16) & 255,
        (rgb >> 8) & 255,
        rgb & 255,
        h,
        s,
        v
    );
}

/// COLOUR [#rrggbb|LAST].
pub fn command(arg: &str) {
    let a = arg.trim();
    let (l, n) = last();
    if a.is_empty() || a.eq_ignore_ascii_case("window") || a.eq_ignore_ascii_case("prozor") {
        println!(
            "{}",
            tr(
                "Birač boja: klizači, ćilim, P pipeta; Enter uzima boju i stavlja kod u ostavu.",
                "Colour picker: sliders, the kilim, P the pipette; Enter takes the colour and copies its code."
            )
        );
        match pick(if n > 0 { l[0] } else { KILIM[0].0 }) {
            Some(c) => {
                copy(c);
                say(c);
            }
            None => println!("{}", tr("Boja nije uzeta.", "No colour was taken.")),
        }
    } else if ["last", "skorasnje", "skorašnje"].iter().any(|w| a.eq_ignore_ascii_case(w)) {
        for &c in &l[..n] {
            say(c);
        }
        if n == 0 {
            println!("{}", tr("Još nijedna boja nije uzeta.", "No colour was taken yet."));
        }
    } else if let Some(c) = parse_hex(a) {
        keep(c);
        copy(c);
        say(c);
    } else {
        println!("COLOUR [#rrggbb|LAST]");
    }
}
