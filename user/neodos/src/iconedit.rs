//! The icon editor, first part (step 1438; the owner, 26 December 2026:
//! *"leave a way to change icons or theme elements in the theme
//! editor"*). `ICONS EDIT` (SR `IKONE UREDI`) opens a window: the chosen
//! icon big, in the set in use; the set's 16 colours on the right; click
//! a colour, then a colour from the box under it, and every icon changes
//! at once. S keeps it as *my set* (ENVARC:iconmine, ENVARC:iconset
//! mine), F goes back to the factory colours of the look's set; the
//! original set is never changed.
//!
//! End user: two clicks change a colour of all icons, S keeps it, F
//! brings the factory colours back. Power user: the same as `ICONS SET
//! MINE` with ENVARC:iconmine (the base set's word and 16 colours).
//!
//! Inspired by: Amiga IconEdit (Commodore, 1985), the Mac's ResEdit icon
//! editor (Apple, 1985), NewIcons' palette (Amiga, 1997).

use crate::ctxrun::{row, Ctx, Row};
use crate::iconsets;
use crate::{tr, Txt};
use neo_gfx::icons;
use neo_gfx::{Event, Window};
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
/// The big picture: the 48 grid four times.
const BIG: i32 = 192;
/// Where the 16 colours start, 4 x 4 cells.
const SW_X: i32 = 300;
const SW_Y: i32 = 48;
const SW: i32 = 30;
/// The colours to choose from, 8 x 4 cells under the swatches: greys,
/// MagicWB, Neo, the tricolour and the looks' own.
const CHOICES: [u32; 32] = [
    0x000000, 0x3A3A3A, 0x7B7B7B, 0x959595, 0xAFAFAF, 0xD0D0D0, 0xEEEEEE, 0xFFFFFF, 0x3B67A2, 0x0C4076, 0x1F4E79,
    0x5FA8E8, 0x9FC6E8, 0x00E5FF, 0x0D6F78, 0x2E8B3A, 0x39FF88, 0xA8D8A0, 0xE8C547, 0xD4A017, 0xC86F00, 0xC0302A,
    0xC6363C, 0xFF2E97, 0xF4A6C1, 0xFFA997, 0xAA907C, 0x6B4A2B, 0xE9DCC0, 0xB9A6D6, 0x3A3A50, 0x14102A,
];
const CH_X: i32 = 300;
const CH_Y: i32 = 210;
const CH: i32 = 30;

/// What each palette place is used for in the base set, for the status
/// line.
const ROLES: [(&str, &str); 16] = [
    ("obris", "outline"),
    ("siva", "grey"),
    ("bela", "white"),
    ("plava", "blue"),
    ("tamnosiva", "dark grey"),
    ("svetlosiva", "light grey"),
    ("bež", "beige"),
    ("roze", "pink"),
    ("ćilibar", "amber"),
    ("tirkiz", "teal"),
    ("zelena", "green"),
    ("crvena", "red"),
    ("žuta", "yellow"),
    ("braon", "brown"),
    ("nebo", "sky"),
    ("škriljac", "slate"),
];

struct Ed {
    icon: usize,
    place: usize,
    palette: [u32; 16],
    base: usize,
    saved: bool,
}

fn draw(win: &Window, e: &Ed) {
    static mut BUF: [u32; (BIG * BIG) as usize] = [0; (BIG * BIG) as usize];
    static mut SMALL: [u32; 32 * 32] = [0; 32 * 32];
    // One window at a time, on Neo DOS's one thread.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    let small = unsafe { &mut *core::ptr::addr_of_mut!(SMALL) };
    let c = &win.canvas;
    c.rect(0, 0, W, H, BACK);
    let set = icons::LookSet {
        word: "mine",
        sr: "Moj set",
        en: "My set",
        style: icons::LOOK_SETS[e.base].style,
        palette: e.palette,
    };
    // The icon big, on a light and a dark field, so both show.
    c.rect(16, 16, BIG + 24, BIG + 24, PANEL);
    c.frame(16, 16, BIG + 24, BIG + 24, ACCENT);
    icons::render_set(icons::icon_in(&icons::LOOK_SETS[e.base], e.icon), BIG, &set, buf);
    icons::draw(c, 28, 28, BIG, buf, None);
    let icon = &icons::SET[e.icon];
    let mut t = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!(
            "{} / {}  ({})",
            e.icon + 1,
            icons::SET.len(),
            if crate::dos_lang() >= 2 { icon.sr } else { icon.en }
        ),
    );
    c.text(16, 236, t.as_str(), 1, INK);
    // A row of neighbours at 32 px: the icons around the chosen one.
    for k in 0..6usize {
        let i = (e.icon + k + icons::SET.len() - 2) % icons::SET.len();
        let x = 16 + k as i32 * 36;
        if i == e.icon {
            c.rect(x - 2, 256, 36, 36, 0xC8DAEE);
        }
        icons::render_set(icons::icon_in(&icons::LOOK_SETS[e.base], i), 32, &set, small);
        icons::draw(c, x, 258, 32, small, None);
    }
    // The 16 colours of the set.
    c.text(SW_X, 28, tr("Boje seta (klik bira)", "The set's colours (click picks)").as_str(), 1, ACCENT);
    for (k, &col) in e.palette.iter().enumerate() {
        let (x, y) = (SW_X + (k as i32 % 4) * (SW + 4), SW_Y + (k as i32 / 4) * (SW + 4));
        c.paint(x, y, SW, SW, col);
        c.frame(x, y, SW, SW, INK);
        if k == e.place {
            c.frame(x - 3, y - 3, SW + 6, SW + 6, ACCENT);
            c.frame(x - 2, y - 2, SW + 4, SW + 4, ACCENT);
        }
    }
    let role = ROLES[e.place];
    let mut t = Txt::new();
    let mut hex = [0u8; 7];
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!("{}: {} {}", e.place, tr(role.0, role.1).as_str(), neo_look::hex(e.palette[e.place], &mut hex)),
    );
    c.text(SW_X + 4 * (SW + 4) + 8, SW_Y, t.as_str(), 1, INK);
    c.text(CH_X, CH_Y - 18, tr("Nova boja (klik menja)", "New colour (click changes)").as_str(), 1, ACCENT);
    for (k, &col) in CHOICES.iter().enumerate() {
        let (x, y) = (CH_X + (k as i32 % 8) * (CH + 4), CH_Y + (k as i32 / 8) * (CH + 4));
        c.paint(x, y, CH, CH, col);
        c.frame(x, y, CH, CH, MUTED);
    }
    let base = &icons::LOOK_SETS[e.base];
    let mut t = Txt::new();
    t.push(tr("Polazi od seta: ", "Starts from the set: ").as_str());
    t.push(if crate::dos_lang() >= 2 { base.sr } else { base.en });
    t.push(if e.saved { tr("  · sačuvano", "  · saved") } else { tr("  · nije sačuvano", "  · not saved") }.as_str());
    c.text(56, 382, t.as_str(), 1, MUTED);
    // Round 86 (1438): the icon as it is drawn now, in its own set (T
    // takes it from the next set, O gives it back to its own).
    let now = iconsets::for_icon(e.icon);
    icons::render_set(icons::icon_in(now, e.icon), 32, now, small);
    icons::draw(c, 16, 366, 32, small, None);
    let mut t = Txt::new();
    t.push(tr("Na stolu i u Fioci iz seta: ", "On the desk and in the Drawer from the set: ").as_str());
    t.push(if crate::dos_lang() >= 2 { now.sr } else { now.en });
    c.text(56, 366, t.as_str(), 1, MUTED);
    c.text(
        16,
        350,
        tr(
            "Desni klik: sve radnje · Strelice: ikona · Tab, C: boja · S čuva · Esc zatvara",
            "Right click: every action · Arrows: icon · Tab, C: colour · S keeps · Esc closes",
        )
        .as_str(),
        1,
        INK,
    );
    let _ = win.drawn();
}

const MENU: [Row; 9] = [
    row("Prethodna ikona", "Previous icon", ("Levo", "Left"), b"\x1b[D"),
    row("Sledeća ikona", "Next icon", ("Desno", "Right"), b"\x1b[C"),
    row("Sledeća boja seta", "Next colour of the set", ("Tab", "Tab"), b"\t"),
    row("Bilo koja boja…", "Any colour…", ("C", "C"), b"c").under(),
    row("Ova ikona iz drugog seta", "This icon from another set", ("T", "T"), b"t"),
    row("Ova ikona iz svog seta", "This icon from its own set", ("O", "O"), b"o").under(),
    row("Sačuvaj kao moj set", "Keep as my set", ("S", "S"), b"s"),
    row("Fabričke boje", "Factory colours", ("F", "F"), b"f").under(),
    row("Podešavanja izgleda", "Look settings", ("Win+,", "Win+,"), &[0, 0]),
];

/// ICONS EDIT [<icon number>]: the window.
pub fn open(arg: &str) {
    crate::drawer::close_window();
    let name = if crate::dos_lang() >= 2 { "Ikone" } else { "Icons" };
    let Ok(mut win) = Window::open(name, W, H) else {
        println!(
            "{}",
            tr(
                "IKONE UREDI treba radni sto; u Neo DOS-u: ICONS SET <set>.",
                "ICONS EDIT needs the desk; in Neo DOS: ICONS SET <set>."
            )
        );
        return;
    };
    let (base, palette) = iconsets::start_palette();
    let first = arg.trim().parse::<usize>().unwrap_or(1).clamp(1, icons::SET.len()) - 1;
    let mut e = Ed { icon: first, place: 0, palette, base, saved: true };
    println!(
        "{}",
        tr(
            "Uređivač ikona: klik na boju seta, pa na novu boju; S čuva, F vraća fabričke, Esc zatvara.",
            "Icon editor: click a colour of the set, then a new colour; S keeps, F factory, Esc closes."
        )
    );
    let mut esc = 0u8;
    let mut ctx = Ctx::with_help("icons", (W, H));
    draw(&win, &e);
    loop {
        let mut redraw = false;
        while let Some(ev) = ctx.next(&win) {
            redraw = true;
            let took = ctx.table(&ev, (W, H), |x, y| {
                let (sx, sy) = ((x - SW_X).div_euclid(SW + 4), (y - SW_Y).div_euclid(SW + 4));
                if (0..4).contains(&sx) && (0..4).contains(&sy) {
                    e.place = (sy * 4 + sx) as usize;
                } else if (16..16 + 6 * 36).contains(&x) && (256..292).contains(&y) {
                    let n = icons::SET.len();
                    e.icon = (e.icon + ((x - 16) / 36) as usize + n - 2) % n;
                }
                // Keeping and going back need a change.
                (&MENU, if e.saved { !(1 << 6) } else { !0 })
            });
            if took {
                continue;
            }
            match ev {
                Event::Quit => {
                    let _ = win.close();
                    return;
                }
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(k) if esc == 2 => {
                    esc = 0;
                    let n = icons::SET.len();
                    match k {
                        b'D' => e.icon = (e.icon + n - 1) % n,
                        b'C' => e.icon = (e.icon + 1) % n,
                        b'A' => e.place = (e.place + 12) % 16,
                        b'B' => e.place = (e.place + 4) % 16,
                        _ => {}
                    }
                }
                Event::Key(b'\t') => e.place = (e.place + 1) % 16,
                Event::Key(b'c' | b'C') => {
                    // K39: the one colour picker, then this window again.
                    let _ = win.close();
                    if let Some(c) = crate::colours::pick(e.palette[e.place]) {
                        e.palette[e.place] = c;
                        e.saved = false;
                    }
                    let Ok(again) = Window::open(name, W, H) else { return };
                    win = again;
                }
                Event::Key(b's' | b'S') => {
                    iconsets::save_mine(e.base, &e.palette);
                    e.saved = true;
                }
                Event::Key(b't' | b'T') => {
                    // The next of the 33 sets after the one it is in now.
                    let now = iconsets::for_icon(e.icon) as *const icons::LookSet;
                    let at = icons::LOOK_SETS.iter().position(|s| core::ptr::eq(s, now)).map_or(0, |k| k + 1);
                    let _ = iconsets::take(e.icon, (at % icons::LOOK_SETS.len()) as u64 + 1);
                }
                Event::Key(b'o' | b'O') => {
                    let _ = iconsets::take(e.icon, 0);
                }
                Event::Key(b'f' | b'F') => {
                    e.palette = icons::LOOK_SETS[e.base].palette;
                    e.saved = false;
                }
                Event::Click { x, y, .. } => {
                    let (sx, sy) = ((x - SW_X).div_euclid(SW + 4), (y - SW_Y).div_euclid(SW + 4));
                    let (cx, cy) = ((x - CH_X).div_euclid(CH + 4), (y - CH_Y).div_euclid(CH + 4));
                    if (0..4).contains(&sx) && (0..4).contains(&sy) {
                        e.place = (sy * 4 + sx) as usize;
                    } else if (0..8).contains(&cx) && (0..4).contains(&cy) {
                        e.palette[e.place] = CHOICES[(cy * 8 + cx) as usize];
                        e.saved = false;
                    } else if (16..16 + 6 * 36).contains(&x) && (256..292).contains(&y) {
                        let n = icons::SET.len();
                        e.icon = (e.icon + ((x - 16) / 36) as usize + n - 2) % n;
                    }
                }
                _ => esc = 0,
            }
        }
        redraw |= ctx.settle();
        if esc == 1 {
            let _ = win.close();
            if !e.saved {
                println!(
                    "{}",
                    tr(
                        "Uređivač zatvoren; promene nisu sačuvane (S ih čuva sledeći put).",
                        "Editor closed; the changes were not kept (S keeps them next time)."
                    )
                );
            }
            return;
        }
        if redraw {
            draw(&win, &e);
            if ctx.at.is_some() {
                ctx.paint(
                    &win,
                    &neo_gfx::ctxmenu::Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: 0xC4CCD4 },
                );
                let _ = win.drawn();
            }
        }
        neo_rt::sleep(1);
    }
}
