//! The display service: the first pixels of Neo Boing Platinum OS.
//!
//! Handle 0 is the framebuffer (memory the service maps into its own
//! address space), handle 1 is the service's own port (a message with tag
//! `QUIT` ends it) and handle 2 is the clock chip, for the time on the
//! Clock tile: the CMOS ports 0x70-0x71 on a PC, the PL031's registers on
//! AArch64. On a PC under QEMU, handle 4 is the card's mode registers (the
//! Bochs display's index and data ports, 0x1CE-0x1D0). When the boot loader
//! has already set the mode (UEFI GOP or VBE, as on a real PC) there is no
//! handle 4 and the service keeps that mode; on AArch64 the kernel has
//! already set the mode (ramfb).
//!
//! It sets 800 x 600 at 32 bits per pixel and draws the desk: wallpaper,
//! the Bar (with Dijana's head as the logo), a first window, the Clock
//! tile (Sat) and Dijana herself, the first resident, who lives on the
//! Bar. Then it keeps the
//! clock going: it reads the clock chip a few times a second and redraws
//! the tile and the Bar's time when the second changes. It draws the
//! pointer's arrow where the kernel says the pointer is (messages tagged
//! `POINTER_MOVED`), keeping what the arrow covers. On `QUIT` it ends with
//! the number of clock redraws.
//!
//! Dijana greets once at start-up (a speech bubble, as the specification
//! says: she speaks up by herself only at first start, after an error and
//! when called). She breathes and wags (idle), sniffs when the pointer
//! comes close, falls asleep after half a minute without the pointer
//! moving, wakes when it moves, and answers a click on her. After an
//! error (a message tagged `DIJANA_TIP`, from Neo DOS: an unknown command,
//! a missing file, a program that crashed or failed) she wakes and gives a
//! short tip. When the system shuts down (`QUIT` with `QUIT_GOOD_NIGHT`)
//! she says good night and curls up to sleep before the desk goes. On
//! `QUIT` the service ends with its clock redraws, plus the tips given
//! times 2^32.
//!
//! Windows: the amber dot at the left of a title bar is the close box. A
//! click on the X box asks the window's program to close (an `EVENT_QUIT`), or
//! hides the Welcome window, which the Neo menu's About brings back. The
//! Bar lists the windows, a button each in the order they opened; the
//! front window's button is lit and a click on a button brings its window
//! to the front. The box with a bar beside the close box (X) minimizes a window: it
//! leaves the desk and its button on the Bar turns grey; a click on the
//! button brings it back, and a click on the lit button minimizes it.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering};
use neo_gfx::dijana;
use neo_gfx::kit;
use neo_rt::{Error, Handle};

mod anim;
mod awards;
mod bluebar;
mod caretaker;
mod effects;
mod lang;
mod mini;
mod notes;
mod osk;
mod roots;
mod savers;
mod sound;
mod srbija;
mod thumb;

const FRAMEBUFFER: Handle = 0;
const CONTROL: Handle = 1;
const CLOCK: Handle = 2;
const FOCUS: Handle = 3;
/// The boot volume, for the letters: after the card's registers, when the
/// service has those (step 1683).
const BOOT: [Handle; 2] = [5, 4];
/// The fonts the person chose (step 1684), as Neo DOS tells them: the
/// system's in bits 0 to 3 and its size in 4 to 7, the icons' names' in 8
/// to 11 and 12 to 15, the columns' in 16 to 19, the documents' (only for
/// Prefs) in 20 to 23. `smooth::LOOK` is the look's own, size 0 too.
static FONTS: AtomicU64 = AtomicU64::new(0xF_0F0F);
/// A theme file's own set (`fonts =`), the same way.
static CUSTOM_FONTS: AtomicU64 = AtomicU64::new(0xF_0F0F);
fn looks_fonts() -> neo_look::fonts::Fonts {
    let look = LOOK.load(Ordering::Relaxed);
    let f = neo_look::fonts::of(look);
    if look == CUSTOM_LOOK {
        chosen(CUSTOM_FONTS.load(Ordering::Relaxed), f)
    } else {
        f
    }
}
fn chosen(v: u64, mut f: neo_look::fonts::Fonts) -> neo_look::fonts::Fonts {
    let take = |at: u64, none: u64, to: &mut u8| {
        if v >> at & 15 != none {
            *to = (v >> at & 15) as u8;
        }
    };
    // The names under the icons go with the system unless chosen alone.
    take(0, neo_gfx::smooth::LOOK, &mut f.system);
    take(0, neo_gfx::smooth::LOOK, &mut f.icons);
    take(4, 0, &mut f.size);
    take(4, 0, &mut f.icon_size);
    take(8, neo_gfx::smooth::LOOK, &mut f.icons);
    take(12, 0, &mut f.icon_size);
    take(16, neo_gfx::smooth::LOOK, &mut f.columns);
    f
}
/// What is written in now. High contrast keeps the pixel letters: the grey
/// edge of a smooth letter is under 7 to 1 (step 1500).
fn fonts_now() -> neo_look::fonts::Fonts {
    if LOOK.load(Ordering::Relaxed) == CONTRAST_LOOK {
        return neo_look::fonts::PIXEL;
    }
    chosen(FONTS.load(Ordering::Relaxed), looks_fonts())
}
/// What the programs are told of it.
fn letters_word() -> u64 {
    let f = fonts_now();
    neo_gfx::smooth_word(f.system as u64, f.size as u64) | (f.columns as u64) << 8
}
/// Reads the chosen fonts; without one the desk writes in the 8x16 one.
fn take_letters() {
    let f = fonts_now();
    let file = |k: u8| neo_gfx::smooth::FONTS.get(k as usize).map_or("", |f| f.1);
    neo_gfx::set_smooth(None);
    neo_gfx::set_label(None);
    neo_gfx::set_bench(f.system == 4);
    for dir in BOOT {
        let size = neo_gfx::smooth::quarters(f.size as u32);
        if file(f.system).is_empty() || neo_gfx::smooth::start(dir, file(f.system), size, false) {
            if (f.icons, f.icon_size) != (f.system, f.size) {
                neo_gfx::smooth::second(dir, file(f.icons), f.icon_size as u32);
            }
            break;
        }
    }
}
/// The font of the names under the icons.
fn icon_font() -> Option<&'static neo_gfx::Smooth> {
    let f = fonts_now();
    if (f.icons, f.icon_size) == (f.system, f.size) {
        neo_gfx::smooth()
    } else {
        neo_gfx::label_only()
    }
}
#[cfg(target_arch = "x86_64")]
const DISPI: Handle = 4;
/// The message that ends the service.
pub const QUIT: u64 = 2;

/// The desk's size: the desk's own 800 x 600, or the whole screen when the
/// boot loader's mode is larger (set once at start-up from the kernel).
static DESK_W: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(800);
static DESK_H: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(600);
/// The largest desk: its back buffer must fit a shared piece of memory.
const MAX_DESK_W: i32 = 2560;
const MAX_DESK_H: i32 = 1440;
fn desk_w() -> i32 {
    DESK_W.load(Ordering::Relaxed)
}
fn desk_h() -> i32 {
    DESK_H.load(Ordering::Relaxed)
}

// The looks (0xRRGGBB): Neo Silver, and the ICE Look (step 149). The
// colours are read through `pal()`, so a look changes while the desk runs
// ("Facelifting on the fly"): every window is drawn again in the new one.
/// The first eight colours come from neo-look.library (step 862).
#[derive(Clone, Copy)]
struct Palette {
    wall_top: u32,
    wall_bottom: u32,
    window: u32,
    page: u32,
    ink: u32,
    muted: u32,
    line: u32,
    accent: u32,
    amber: u32,
    tile: u32,
    bar: u32,
    /// Window border width (ICE: a coloured border, no rounded corners).
    border: i32,
    /// The title bar and its words (Grey Office: navy with white words;
    /// the other looks: the window colour and ink).
    title: u32,
    title_ink: u32,
    /// Raised 3D edges inside the border (Grey Office).
    bevel: bool,
    /// The title bar runs from `title` to this colour, left to right
    /// (Ambient, AmigaOS 4, Grey Office 2000; step 304, 316).
    title2: Option<u32>,
    /// The desk: 0 a gradient, 1 a one-pixel stipple of the two wall
    /// colours (GEOS, step 307), 2 the Spectrum's paper with its border
    /// (step 308), 3 a quiet Workbench pattern (step 305).
    wall_pattern: u8,
    /// Square corners even without a bevel (GEOS, Spectrum).
    square: bool,
    /// The GEOS title bar: thin black lines on both sides of the name.
    title_lines: bool,
    /// Glass title bars (round 9): 0 none, 1 light glass tinted by the
    /// desk behind (Glass, step 317), 2 dark frost (Frost, step 321).
    glass: u8,
    /// A dotted title bar with the name on a white gap (GEM, step 322).
    title_pattern: bool,
    /// A ruler in millimetres under the title (Press Desk, step 324).
    rulers: bool,
}
const SILVER: Palette = Palette {
    wall_top: neo_look::LOOKS[0].colours.wall_top,
    wall_bottom: neo_look::LOOKS[0].colours.wall_bottom,
    window: neo_look::LOOKS[0].colours.window,
    page: neo_look::LOOKS[0].colours.page,
    ink: neo_look::LOOKS[0].colours.ink,
    muted: neo_look::LOOKS[0].colours.muted,
    line: neo_look::LOOKS[0].colours.line,
    accent: neo_look::LOOKS[0].colours.accent,
    amber: 0xC86F00,
    tile: 0xF4F6F3,
    bar: 0xE4E8E5,
    border: 1,
    title: 0xECECEA,
    title_ink: 0x1B2125,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// ICE Look, ICE 4 palette: black, red, green and white, as the Sinclair
/// QL's MODE 4. Paper is black on the desk and white in windows, ink is
/// black, the strip (title bar and Bar) green, the border red.
/// Inspired by: QL ICE (Eidersoft, Sinclair QL, 1985), QJump Pointer
/// Environment (Sinclair QL, 1986).
const ICE: Palette = Palette {
    wall_top: neo_look::LOOKS[1].colours.wall_top,
    wall_bottom: neo_look::LOOKS[1].colours.wall_bottom,
    window: neo_look::LOOKS[1].colours.window,
    page: neo_look::LOOKS[1].colours.page,
    ink: neo_look::LOOKS[1].colours.ink,
    muted: neo_look::LOOKS[1].colours.muted,
    line: neo_look::LOOKS[1].colours.line,
    accent: neo_look::LOOKS[1].colours.accent,
    amber: 0xD00000,
    tile: 0xFFFFFF,
    bar: 0x00B000,
    border: 2,
    title: 0x00B000,
    title_ink: 0x000000,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Roots look (step 382, docs/RASTA-THEME.md): sand windows, palm-wood
/// lines, vinyl-black desk, gold Bar; red, gold and green only as three
/// thin stripes (`stripes`), never as a flag. Optional, never the default.
/// Inspired by: the red, gold and green of Rastafarian culture (Jamaica,
/// from the 1930s), Jamaican sound system culture (1950s on).
const ROOTS: Palette = Palette {
    wall_top: neo_look::LOOKS[3].colours.wall_top,
    wall_bottom: neo_look::LOOKS[3].colours.wall_bottom,
    window: neo_look::LOOKS[3].colours.window,
    page: neo_look::LOOKS[3].colours.page,
    ink: neo_look::LOOKS[3].colours.ink,
    muted: neo_look::LOOKS[3].colours.muted,
    line: neo_look::LOOKS[3].colours.line,
    accent: neo_look::LOOKS[3].colours.accent,
    amber: 0xC8102E,
    tile: 0xF4E9D2,
    bar: 0xF2B705,
    border: 2,
    title: 0xF4E9D2,
    title_ink: 0x141414,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Grey Office (step 145, a small preview of step 316, docs/THEMES.md
/// N1 and N2): a silver-grey face with raised 3D edges, square corners,
/// a navy title bar with white words, the teal desk. No gloss.
/// Inspired by: Windows NT 4.0 (Microsoft, 1996), Windows 2000
/// (Microsoft, 2000).
const GREY_OFFICE: Palette = Palette {
    wall_top: neo_look::LOOKS[4].colours.wall_top,
    wall_bottom: neo_look::LOOKS[4].colours.wall_bottom,
    window: neo_look::LOOKS[4].colours.window,
    page: neo_look::LOOKS[4].colours.page,
    ink: neo_look::LOOKS[4].colours.ink,
    muted: neo_look::LOOKS[4].colours.muted,
    line: neo_look::LOOKS[4].colours.line,
    accent: neo_look::LOOKS[4].colours.accent,
    amber: 0x000000,
    tile: 0xC0C0C0,
    bar: 0xC0C0C0,
    border: 1,
    title: 0x000080,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Clear Grey (step 145, a small preview of step 319, docs/THEMES.md E1):
/// light grey faces, a green-grey selection, a calm green desk, compact.
/// Inspired by: Clearlooks (GNOME 2.12, 2005), MATE Desktop (from 2011).
const CLEAR_GREY: Palette = Palette {
    wall_top: neo_look::LOOKS[5].colours.wall_top,
    wall_bottom: neo_look::LOOKS[5].colours.wall_bottom,
    window: neo_look::LOOKS[5].colours.window,
    page: neo_look::LOOKS[5].colours.page,
    ink: neo_look::LOOKS[5].colours.ink,
    muted: neo_look::LOOKS[5].colours.muted,
    line: neo_look::LOOKS[5].colours.line,
    accent: neo_look::LOOKS[5].colours.accent,
    amber: 0xA35A2A,
    tile: 0xF2F1F0,
    bar: 0xDCDAD5,
    border: 1,
    title: 0xD6D4D0,
    title_ink: 0x2E3436,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// ICE 8 (step 149, Q2): the Sinclair QL's MODE 8 colours, black, blue,
/// red, magenta, green, cyan, yellow and white: a blue desk, cyan strips,
/// magenta borders, a yellow Bar, ink still black on white paper.
/// Inspired by: Sinclair QL MODE 8 (256 x 256, eight colours, 1984).
const ICE8: Palette = Palette {
    wall_top: neo_look::LOOKS[2].colours.wall_top,
    wall_bottom: neo_look::LOOKS[2].colours.wall_bottom,
    window: neo_look::LOOKS[2].colours.window,
    page: neo_look::LOOKS[2].colours.page,
    ink: neo_look::LOOKS[2].colours.ink,
    muted: neo_look::LOOKS[2].colours.muted,
    line: neo_look::LOOKS[2].colours.line,
    accent: neo_look::LOOKS[2].colours.accent,
    amber: 0xD00000,
    tile: 0xFFFFFF,
    bar: 0xE0E000,
    border: 2,
    title: 0x00C8C8,
    title_ink: 0x000000,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// *Ја волим Србију* (steps 590 and 591, docs/SRBIJA-THEME.md): cream
/// linen windows, walnut title bars with cream words, a red and white
/// woven border of our own (`stripes`), the green hills of Šumadija on the
/// desk. Everything in Cyrillic while it is on. Optional, never the
/// default. Inspired by: Serbian woven ćilim borders and Sunday lunch in
/// Šumadija; Serbian's Cyrillic, letter for letter.
const SRBIJA: Palette = Palette {
    wall_top: neo_look::LOOKS[6].colours.wall_top,
    wall_bottom: neo_look::LOOKS[6].colours.wall_bottom,
    window: neo_look::LOOKS[6].colours.window,
    page: neo_look::LOOKS[6].colours.page,
    ink: neo_look::LOOKS[6].colours.ink,
    muted: neo_look::LOOKS[6].colours.muted,
    line: neo_look::LOOKS[6].colours.line,
    accent: neo_look::LOOKS[6].colours.accent,
    amber: 0xC8A000,
    tile: 0xF3EBD8,
    bar: 0xEDE2C8,
    border: 2,
    title: 0x6B4226,
    title_ink: 0xFFF8E8,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// The look's number (step 590).
const SRBIJA_LOOK: u64 = 6;
/// High contrast (step 150, accessibility): black ink on white paper, a
/// black desk and title bars with white words, a deep blue for what is
/// chosen, thick borders. Black on white is 21 to 1, well past WCAG AAA
/// (7 to 1); the blue on white is 12.6 to 1.
/// Inspired by: Windows 95 High Contrast (1995), WCAG 2.0 (W3C, 2008),
/// GNOME's HighContrast theme (2000s).
const CONTRAST: Palette = Palette {
    wall_top: neo_look::LOOKS[7].colours.wall_top,
    wall_bottom: neo_look::LOOKS[7].colours.wall_bottom,
    window: neo_look::LOOKS[7].colours.window,
    page: neo_look::LOOKS[7].colours.page,
    ink: neo_look::LOOKS[7].colours.ink,
    muted: neo_look::LOOKS[7].colours.muted,
    line: neo_look::LOOKS[7].colours.line,
    accent: neo_look::LOOKS[7].colours.accent,
    amber: 0x8B0000,
    tile: 0xFFFFFF,
    bar: 0xFFFFFF,
    border: 3,
    title: 0x000000,
    title_ink: 0xFFFFFF,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// High contrast, dark (step 1501, the owner's choice): white words on
/// pure black, yellow for what has the focus or can be followed, cyan for
/// what is chosen, thick white edges.
/// Inspired by: High Contrast Black (Windows 95 Plus!, 1995), Workbench
/// 1.x (Commodore, 1985).
const CONTRAST_DARK: Palette = Palette {
    wall_top: 0x000000,
    wall_bottom: 0x000000,
    window: 0x000000,
    page: 0x000000,
    ink: 0xFFFFFF,
    muted: 0xFFFFFF,
    line: 0xFFFFFF,
    accent: 0x00E5FF,
    amber: 0xFFE600,
    tile: 0x000000,
    bar: 0x000000,
    title: 0x000000,
    title_ink: 0xFFE600,
    ..CONTRAST
};
/// Its number (step 150).
const CONTRAST_LOOK: u64 = 7;
/// White on black (true, step 1501) or black on white.
static CONTRAST_IS_DARK: AtomicBool = AtomicBool::new(true);
/// The contrast programs draw with: `neo_look::contrast`'s numbers.
/// `ACCESS COLOURS` (step 1507): the kind of eye, 0x100 the whole screen.
static EYE: AtomicU64 = AtomicU64::new(0);
/// What the programs are told of step 1507 (`EVENT_LOOK`, a1).
fn eye_now() -> u64 {
    let e = EYE.load(Ordering::Relaxed);
    let kind = if e & 0x100 == 0 { e } else { 0 };
    kind | (neo_gfx::readable_font() as u64) << 8 | letters_word() << 9
}
/// The filter of the whole screen, 0 none.
fn screen_eye() -> u8 {
    match EYE.load(Ordering::Relaxed) {
        e if e & 0x100 != 0 => e as u8,
        _ => 0,
    }
}
fn contrast_mode() -> u64 {
    match (LOOK.load(Ordering::Relaxed), CONTRAST_IS_DARK.load(Ordering::Relaxed)) {
        (CONTRAST_LOOK, true) => neo_gfx::contrast::DARK as u64,
        (CONTRAST_LOOK, false) => neo_gfx::contrast::LIGHT as u64,
        _ => 0,
    }
}
/// `EASIER` 1 to 5 as Neo DOS last said (step 1500), for Prefs.
static EASIER: AtomicU64 = AtomicU64::new(1);
/// The games' sound (step 1645): the four groups a byte each, bit 32
/// Retro, bits 40 and 41 sound on screen (off, on, as the captions).
static GAME_MIX: AtomicU64 = AtomicU64::new(0x200_6464_6464);
/// How Arena 22 is played (`neo_arena22::Options::number`), for Prefs.
static ARENA22: AtomicU64 = AtomicU64::new(0x7214_0010_1010);
/// The window in front when the magnifier last looked (step 1503).
static FOCUS_SEQ: AtomicU64 = AtomicU64::new(0);
/// The pointer chosen in `ACCESS POINTER` (step 1502): 0 as the look has
/// it, 1 black with a clear white edge, 2 white with a black edge.
static POINTER_INK: AtomicU64 = AtomicU64::new(0);
/// Black with a wide white edge now: chosen, or the dark contrast's own.
fn pointer_black() -> bool {
    match POINTER_INK.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => contrast_mode() == neo_gfx::contrast::DARK as u64,
    }
}

/// Ambient (step 304, docs/THEMES.md): MorphOS's blue desk, light
/// windows with soft corners and a blue title bar that fades from left to
/// right. Inspired by: Ambient (MorphOS desktop, from 2004).
const AMBIENT: Palette = Palette {
    wall_top: neo_look::LOOKS[8].colours.wall_top,
    wall_bottom: neo_look::LOOKS[8].colours.wall_bottom,
    window: neo_look::LOOKS[8].colours.window,
    page: neo_look::LOOKS[8].colours.page,
    ink: neo_look::LOOKS[8].colours.ink,
    muted: neo_look::LOOKS[8].colours.muted,
    line: neo_look::LOOKS[8].colours.line,
    accent: neo_look::LOOKS[8].colours.accent,
    amber: 0xC0392B,
    tile: 0xF4F6FA,
    bar: 0xD8DFEA,
    border: 1,
    title: 0x6E95D0,
    title_ink: 0xFFFFFF,
    bevel: false,
    title2: Some(0x3A5F9E),
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// AmigaOS 4 (step 304): a dark night-blue desk, silver Reaction windows,
/// a steel title bar with a gradient. Inspired by: AmigaOS 4.1 (Hyperion
/// Entertainment, 2008) and its Reaction gadgets.
const OS4: Palette = Palette {
    wall_top: neo_look::LOOKS[9].colours.wall_top,
    wall_bottom: neo_look::LOOKS[9].colours.wall_bottom,
    window: neo_look::LOOKS[9].colours.window,
    page: neo_look::LOOKS[9].colours.page,
    ink: neo_look::LOOKS[9].colours.ink,
    muted: neo_look::LOOKS[9].colours.muted,
    line: neo_look::LOOKS[9].colours.line,
    accent: neo_look::LOOKS[9].colours.accent,
    amber: 0xE08A1E,
    tile: 0xE8EAEE,
    bar: 0xC5CAD2,
    border: 1,
    title: 0x5C7BA6,
    title_ink: 0xFFFFFF,
    bevel: false,
    title2: Some(0x2C4466),
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Workbench (step 305): the four colours of Workbench 3.1, grey, black,
/// white and blue, raised edges, square windows, the blue title bar of the
/// window in front, a quiet pattern on the desk. Inspired by: AmigaOS 3.1
/// Workbench (Commodore, 1994).
const WORKBENCH: Palette = Palette {
    wall_top: neo_look::LOOKS[10].colours.wall_top,
    wall_bottom: neo_look::LOOKS[10].colours.wall_bottom,
    window: neo_look::LOOKS[10].colours.window,
    page: neo_look::LOOKS[10].colours.page,
    ink: neo_look::LOOKS[10].colours.ink,
    muted: neo_look::LOOKS[10].colours.muted,
    line: neo_look::LOOKS[10].colours.line,
    accent: neo_look::LOOKS[10].colours.accent,
    amber: 0xFF8800,
    tile: 0xBBBBBB,
    bar: 0xAAAAAA,
    border: 1,
    title: 0x6688BB,
    title_ink: 0x000000,
    bevel: true,
    title2: None,
    wall_pattern: 3,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// AROS, the Workbench variant (step 305): Zune's light grey windows on a
/// blue desk, a soft blue title. Inspired by: AROS Research Operating
/// System and its Zune toolkit (from 1995; Icaros Desktop, 2007).
const AROS: Palette = Palette {
    wall_top: neo_look::LOOKS[11].colours.wall_top,
    wall_bottom: neo_look::LOOKS[11].colours.wall_bottom,
    window: neo_look::LOOKS[11].colours.window,
    page: neo_look::LOOKS[11].colours.page,
    ink: neo_look::LOOKS[11].colours.ink,
    muted: neo_look::LOOKS[11].colours.muted,
    line: neo_look::LOOKS[11].colours.line,
    accent: neo_look::LOOKS[11].colours.accent,
    amber: 0xD06000,
    tile: 0xE4E4E4,
    bar: 0xC8C8C8,
    border: 1,
    title: 0x5A7AB0,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: Some(0x3A5588),
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Gold Cabinet (step 306): black and gold, gold words on dark pages, as
/// the arcade cabinet's marquee. Inspired by: the Neo Geo MVS cabinet and
/// AES console (SNK, 1990).
const GOLD: Palette = Palette {
    wall_top: neo_look::LOOKS[12].colours.wall_top,
    wall_bottom: neo_look::LOOKS[12].colours.wall_bottom,
    window: neo_look::LOOKS[12].colours.window,
    page: neo_look::LOOKS[12].colours.page,
    ink: neo_look::LOOKS[12].colours.ink,
    muted: neo_look::LOOKS[12].colours.muted,
    line: neo_look::LOOKS[12].colours.line,
    accent: neo_look::LOOKS[12].colours.accent,
    amber: 0xFF9F1C,
    tile: 0x26221A,
    bar: 0x14110A,
    border: 2,
    title: 0x000000,
    title_ink: 0xFFD34D,
    bevel: false,
    title2: Some(0x3A2C08),
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// GEOS (step 307): black on white, a stippled blue desk as the C64's,
/// square windows, the title between thin black lines. Light to draw: no
/// gradients, no shadows. Inspired by: GEOS (Berkeley Softworks,
/// Commodore 64, 1986).
const GEOS: Palette = Palette {
    wall_top: neo_look::LOOKS[13].colours.wall_top,
    wall_bottom: neo_look::LOOKS[13].colours.wall_bottom,
    window: neo_look::LOOKS[13].colours.window,
    page: neo_look::LOOKS[13].colours.page,
    ink: neo_look::LOOKS[13].colours.ink,
    muted: neo_look::LOOKS[13].colours.muted,
    line: neo_look::LOOKS[13].colours.line,
    accent: neo_look::LOOKS[13].colours.accent,
    amber: 0x000000,
    tile: 0xFFFFFF,
    bar: 0xFFFFFF,
    border: 1,
    title: 0xFFFFFF,
    title_ink: 0x000000,
    bevel: false,
    title2: None,
    wall_pattern: 1,
    square: true,
    title_lines: true,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Spectrum (step 308): the ZX Spectrum's grey paper inside a cyan border,
/// black ink, a black title bar with the 128's four stripes. Inspired by:
/// ZX Spectrum 128 (Sinclair Research, 1986).
const SPECTRUM: Palette = Palette {
    wall_top: neo_look::LOOKS[14].colours.wall_top,
    wall_bottom: neo_look::LOOKS[14].colours.wall_bottom,
    window: neo_look::LOOKS[14].colours.window,
    page: neo_look::LOOKS[14].colours.page,
    ink: neo_look::LOOKS[14].colours.ink,
    muted: neo_look::LOOKS[14].colours.muted,
    line: neo_look::LOOKS[14].colours.line,
    accent: neo_look::LOOKS[14].colours.accent,
    amber: 0xD70000,
    tile: 0xFFFFFF,
    bar: 0xD7D7D7,
    border: 1,
    title: 0x000000,
    title_ink: 0xFFFFFF,
    bevel: false,
    title2: None,
    wall_pattern: 2,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// SymbOS (step 285): an 8-bit take on the Windows 95 desk, grey raised
/// windows with a bright blue title on the CPC's dark blue. Inspired by:
/// SymbOS (Jörn Mika "Prodatron", Amstrad CPC, 2006).
const SYMBOS: Palette = Palette {
    wall_top: neo_look::LOOKS[15].colours.wall_top,
    wall_bottom: neo_look::LOOKS[15].colours.wall_bottom,
    window: neo_look::LOOKS[15].colours.window,
    page: neo_look::LOOKS[15].colours.page,
    ink: neo_look::LOOKS[15].colours.ink,
    muted: neo_look::LOOKS[15].colours.muted,
    line: neo_look::LOOKS[15].colours.line,
    accent: neo_look::LOOKS[15].colours.accent,
    amber: 0xFF8000,
    tile: 0xC0C0C0,
    bar: 0xC0C0C0,
    border: 1,
    title: 0x0000FF,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: None,
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Grey Office 2000 (step 316): the 2000 face of Grey Office, a warmer
/// grey, the title fading from navy to light blue, the blue desk.
/// Inspired by: Windows 2000 (Microsoft, 2000).
const OFFICE2000: Palette = Palette {
    wall_top: neo_look::LOOKS[16].colours.wall_top,
    wall_bottom: neo_look::LOOKS[16].colours.wall_bottom,
    window: neo_look::LOOKS[16].colours.window,
    page: neo_look::LOOKS[16].colours.page,
    ink: neo_look::LOOKS[16].colours.ink,
    muted: neo_look::LOOKS[16].colours.muted,
    line: neo_look::LOOKS[16].colours.line,
    accent: neo_look::LOOKS[16].colours.accent,
    amber: 0x000000,
    tile: 0xD4D0C8,
    bar: 0xD4D0C8,
    border: 1,
    title: 0x0A246A,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: Some(0xA6CAF0),
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Glass (step 317): title bars of glass tinted by the desk behind them,
/// soft and rounded. Inspired by: Windows Vista Aero (2007), Windows 7 (2009).
const GLASS: Palette = Palette {
    wall_top: neo_look::LOOKS[17].colours.wall_top,
    wall_bottom: neo_look::LOOKS[17].colours.wall_bottom,
    window: neo_look::LOOKS[17].colours.window,
    page: neo_look::LOOKS[17].colours.page,
    ink: neo_look::LOOKS[17].colours.ink,
    muted: neo_look::LOOKS[17].colours.muted,
    line: neo_look::LOOKS[17].colours.line,
    accent: neo_look::LOOKS[17].colours.accent,
    amber: 0xC0392B,
    tile: 0xF0F4F8,
    bar: 0xDCE8F2,
    border: 1,
    title: 0x9CC4E4,
    title_ink: 0x101820,
    bevel: false,
    title2: Some(0xE8F2FA),
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 1,
    title_pattern: false,
    rulers: false,
};
/// Retro Window (step 318): teal desk, grey 3D windows, a navy title;
/// three variants (`RETRO 31|95|ME`). Inspired by: Windows 3.1 (1992),
/// Windows 95 (1995), Windows ME (2000).
const RETRO31: Palette = Palette {
    wall_top: neo_look::LOOKS[18].colours.wall_top,
    wall_bottom: neo_look::LOOKS[18].colours.wall_bottom,
    window: neo_look::LOOKS[18].colours.window,
    page: neo_look::LOOKS[18].colours.page,
    ink: neo_look::LOOKS[18].colours.ink,
    muted: neo_look::LOOKS[18].colours.muted,
    line: neo_look::LOOKS[18].colours.line,
    accent: neo_look::LOOKS[18].colours.accent,
    amber: 0x800000,
    tile: 0xC0C0C0,
    bar: 0xC0C0C0,
    border: 1,
    title: 0x000080,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: None,
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const RETRO95: Palette = Palette {
    wall_top: 0x008080,
    wall_bottom: neo_look::LOOKS[18].colours.wall_bottom,
    window: neo_look::LOOKS[18].colours.window,
    page: neo_look::LOOKS[18].colours.page,
    ink: neo_look::LOOKS[18].colours.ink,
    muted: neo_look::LOOKS[18].colours.muted,
    line: neo_look::LOOKS[18].colours.line,
    accent: neo_look::LOOKS[18].colours.accent,
    amber: 0x800000,
    tile: 0xC0C0C0,
    bar: 0xC0C0C0,
    border: 1,
    title: 0x000080,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: None,
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const RETROME: Palette = Palette {
    wall_top: neo_look::LOOKS[18].colours.wall_top,
    wall_bottom: neo_look::LOOKS[18].colours.wall_bottom,
    window: neo_look::LOOKS[18].colours.window,
    page: neo_look::LOOKS[18].colours.page,
    ink: neo_look::LOOKS[18].colours.ink,
    muted: neo_look::LOOKS[18].colours.muted,
    line: neo_look::LOOKS[18].colours.line,
    accent: neo_look::LOOKS[18].colours.accent,
    amber: 0x800000,
    tile: 0xC0C0C0,
    bar: 0xC0C0C0,
    border: 1,
    title: 0x0A246A,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: Some(0xA6CAF0),
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Soft Dock (step 320): light, rounded, a blue accent. Inspired by:
/// Zorin OS (2009 on), Ubuntu with its dock (2017).
const SOFTDOCK: Palette = Palette {
    wall_top: neo_look::LOOKS[19].colours.wall_top,
    wall_bottom: neo_look::LOOKS[19].colours.wall_bottom,
    window: neo_look::LOOKS[19].colours.window,
    page: neo_look::LOOKS[19].colours.page,
    ink: neo_look::LOOKS[19].colours.ink,
    muted: neo_look::LOOKS[19].colours.muted,
    line: neo_look::LOOKS[19].colours.line,
    accent: neo_look::LOOKS[19].colours.accent,
    amber: 0xE95420,
    tile: 0xFFFFFF,
    bar: 0xEDEDED,
    border: 1,
    title: 0xF6F6F6,
    title_ink: 0x2E3436,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Frost (step 321): dark frosted glass over a dusk desk. Inspired by:
/// the Deepin desktop (DDE, 2015 look).
const FROST: Palette = Palette {
    wall_top: neo_look::LOOKS[20].colours.wall_top,
    wall_bottom: neo_look::LOOKS[20].colours.wall_bottom,
    window: neo_look::LOOKS[20].colours.window,
    page: neo_look::LOOKS[20].colours.page,
    ink: neo_look::LOOKS[20].colours.ink,
    muted: neo_look::LOOKS[20].colours.muted,
    line: neo_look::LOOKS[20].colours.line,
    accent: neo_look::LOOKS[20].colours.accent,
    amber: 0xFF5A5A,
    tile: 0x26303E,
    bar: 0x1E2632,
    border: 1,
    title: 0x2A3446,
    title_ink: 0xE8EEF5,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 2,
    title_pattern: false,
    rulers: false,
};
/// GEM Look (step 322): green desk, black and white windows with a
/// dotted title bar, square. Inspired by: GEM on Atari TOS (1985).
const GEM: Palette = Palette {
    wall_top: neo_look::LOOKS[21].colours.wall_top,
    wall_bottom: neo_look::LOOKS[21].colours.wall_bottom,
    window: neo_look::LOOKS[21].colours.window,
    page: neo_look::LOOKS[21].colours.page,
    ink: neo_look::LOOKS[21].colours.ink,
    muted: neo_look::LOOKS[21].colours.muted,
    line: neo_look::LOOKS[21].colours.line,
    accent: neo_look::LOOKS[21].colours.accent,
    amber: 0x000000,
    tile: 0xFFFFFF,
    bar: 0xFFFFFF,
    border: 1,
    title: 0xFFFFFF,
    title_ink: 0x000000,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: true,
    rulers: false,
};
/// MiNT Look (step 323): a newer TOS with 3D objects and colour.
/// Inspired by: FreeMiNT with XaAES (1998 on), AES 4.1 (Falcon, 1992).
const MINT: Palette = Palette {
    wall_top: neo_look::LOOKS[22].colours.wall_top,
    wall_bottom: neo_look::LOOKS[22].colours.wall_bottom,
    window: neo_look::LOOKS[22].colours.window,
    page: neo_look::LOOKS[22].colours.page,
    ink: neo_look::LOOKS[22].colours.ink,
    muted: neo_look::LOOKS[22].colours.muted,
    line: neo_look::LOOKS[22].colours.line,
    accent: neo_look::LOOKS[22].colours.accent,
    amber: 0xA00000,
    tile: 0xC0C0C0,
    bar: 0xC0C0C0,
    border: 1,
    title: 0x0000A0,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: Some(0x5A78C8),
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Press Desk (step 324): a white page on a grey pasteboard, rulers,
/// thin lines. Inspired by: Calamus (Atari ST, 1987).
const PRESS: Palette = Palette {
    wall_top: neo_look::LOOKS[23].colours.wall_top,
    wall_bottom: neo_look::LOOKS[23].colours.wall_bottom,
    window: neo_look::LOOKS[23].colours.window,
    page: neo_look::LOOKS[23].colours.page,
    ink: neo_look::LOOKS[23].colours.ink,
    muted: neo_look::LOOKS[23].colours.muted,
    line: neo_look::LOOKS[23].colours.line,
    accent: neo_look::LOOKS[23].colours.accent,
    amber: 0xC00000,
    tile: 0xFFFFFF,
    bar: 0xE8E8E8,
    border: 1,
    title: 0xFFFFFF,
    title_ink: 0x000000,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: true,
};
/// Lilac Pad (step 376): lilac and light grey, a tilted floor desk.
/// Inspired by: Super Famicom and Super Nintendo (1990, 1991).
const LILAC: Palette = Palette {
    wall_top: neo_look::LOOKS[24].colours.wall_top,
    wall_bottom: neo_look::LOOKS[24].colours.wall_bottom,
    window: neo_look::LOOKS[24].colours.window,
    page: neo_look::LOOKS[24].colours.page,
    ink: neo_look::LOOKS[24].colours.ink,
    muted: neo_look::LOOKS[24].colours.muted,
    line: neo_look::LOOKS[24].colours.line,
    accent: neo_look::LOOKS[24].colours.accent,
    amber: 0xD03030,
    tile: 0xF2F0F6,
    bar: 0xE6E4EA,
    border: 1,
    title: 0xB8A8D8,
    title_ink: 0x2A2440,
    bevel: false,
    title2: Some(0xE6E0F4),
    wall_pattern: 4,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Turbo Black (step 377), two modes: 8-bit (red, a grid) and 16-bit
/// (blue, chrome titles); `TURBO 8|16`. Inspired by: Sega Master System
/// (1985), Mega Drive (1988).
const TURBO8: Palette = Palette {
    wall_top: neo_look::LOOKS[25].colours.wall_top,
    wall_bottom: neo_look::LOOKS[25].colours.wall_bottom,
    window: neo_look::LOOKS[25].colours.window,
    page: neo_look::LOOKS[25].colours.page,
    ink: neo_look::LOOKS[25].colours.ink,
    muted: neo_look::LOOKS[25].colours.muted,
    line: neo_look::LOOKS[25].colours.line,
    accent: neo_look::LOOKS[25].colours.accent,
    amber: 0xE00000,
    tile: 0x202020,
    bar: 0x101010,
    border: 1,
    title: 0x000000,
    title_ink: 0xFF2020,
    bevel: false,
    title2: None,
    wall_pattern: 5,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const TURBO16: Palette = Palette {
    wall_top: 0x0A1030,
    wall_bottom: 0x000000,
    window: neo_look::LOOKS[25].colours.window,
    page: neo_look::LOOKS[25].colours.page,
    ink: neo_look::LOOKS[25].colours.ink,
    muted: neo_look::LOOKS[25].colours.muted,
    line: neo_look::LOOKS[25].colours.line,
    accent: 0x2050E0,
    amber: 0x2050E0,
    tile: 0x202020,
    bar: 0x101010,
    border: 1,
    title: 0xD8D8E0,
    title_ink: 0x000000,
    bevel: false,
    title2: Some(0x6A6A78),
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Night Cat (step 378): black and red-orange with heavy bevels; a
/// purple variant (`NIGHTCAT PURPLE`). Inspired by: Atari Jaguar (1993).
const NIGHTCAT: Palette = Palette {
    wall_top: neo_look::LOOKS[26].colours.wall_top,
    wall_bottom: neo_look::LOOKS[26].colours.wall_bottom,
    window: neo_look::LOOKS[26].colours.window,
    page: neo_look::LOOKS[26].colours.page,
    ink: neo_look::LOOKS[26].colours.ink,
    muted: neo_look::LOOKS[26].colours.muted,
    line: neo_look::LOOKS[26].colours.line,
    accent: neo_look::LOOKS[26].colours.accent,
    amber: 0xFF5A1E,
    tile: 0x2A2A2A,
    bar: 0x1A1A1A,
    border: 2,
    title: 0xC8321E,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: Some(0xFF8A3C),
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const NIGHTCAT_PURPLE: Palette = Palette {
    wall_top: 0x0A0A0A,
    wall_bottom: 0x240A30,
    window: neo_look::LOOKS[26].colours.window,
    page: neo_look::LOOKS[26].colours.page,
    ink: neo_look::LOOKS[26].colours.ink,
    muted: neo_look::LOOKS[26].colours.muted,
    line: 0x4A2A5A,
    accent: 0xB050FF,
    amber: 0xB050FF,
    tile: 0x2A2A2A,
    bar: 0x1A1A1A,
    border: 2,
    title: 0x6A2AB0,
    title_ink: 0xFFFFFF,
    bevel: true,
    title2: Some(0xB070F0),
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// Starke (step 998): one strong colour (red) on white, black ink, flat
/// square cards, a red title strip with white words, no glass.
/// Inspired by: the Puma Phone look (Sagem and Puma, 2010).
const STARKE: Palette = Palette {
    wall_top: neo_look::LOOKS[27].colours.wall_top,
    wall_bottom: neo_look::LOOKS[27].colours.wall_bottom,
    window: neo_look::LOOKS[27].colours.window,
    page: neo_look::LOOKS[27].colours.page,
    ink: neo_look::LOOKS[27].colours.ink,
    muted: neo_look::LOOKS[27].colours.muted,
    line: neo_look::LOOKS[27].colours.line,
    accent: neo_look::LOOKS[27].colours.accent,
    amber: 0xD0021B,
    tile: 0xFFFFFF,
    bar: 0xFFFFFF,
    border: 2,
    title: 0xD0021B,
    title_ink: 0xFFFFFF,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const STARKE_LOOK: u64 = 27;
/// Bright Pane (step 1358, first part): flat light panels with rounded
/// corners, a light glass title and one calm blue, for people who come
/// from Windows 10 and 11. Inspired by: AnduinOS 2.0 (2026), Windows 11
/// Fluent (2021).
const BRIGHT: Palette = Palette {
    wall_top: neo_look::LOOKS[28].colours.wall_top,
    wall_bottom: neo_look::LOOKS[28].colours.wall_bottom,
    window: neo_look::LOOKS[28].colours.window,
    page: neo_look::LOOKS[28].colours.page,
    ink: neo_look::LOOKS[28].colours.ink,
    muted: neo_look::LOOKS[28].colours.muted,
    line: neo_look::LOOKS[28].colours.line,
    accent: neo_look::LOOKS[28].colours.accent,
    amber: 0x0067C0,
    tile: 0xFBFBFB,
    bar: 0xF3F3F3,
    border: 1,
    title: 0xF3F3F3,
    title_ink: 0x1B1B1B,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 1,
    title_pattern: false,
    rulers: false,
};
const BRIGHT_LOOK: u64 = 28;
/// Bright Pane with dark panels (`BRIGHT DARK ON`), for people used to the
/// dark mode of Windows 10 and 11.
const BRIGHT_DARK: Palette = Palette {
    wall_top: 0x1F2A38,
    wall_bottom: 0x0E1622,
    window: 0x2B2B2B,
    page: 0x202020,
    ink: 0xF3F3F3,
    muted: 0xA8A8A8,
    line: 0x3C3C3C,
    accent: 0x4CC2FF,
    amber: 0x4CC2FF,
    tile: 0x2B2B2B,
    bar: 0x1C1C1C,
    border: 1,
    title: 0x2B2B2B,
    title_ink: 0xF3F3F3,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: false,
    title_lines: false,
    glass: 2,
    title_pattern: false,
    rulers: false,
};
static BRIGHT_DARK_ON: AtomicBool = AtomicBool::new(false);
/// First Desk (step 1012, C1 in docs/CLASSIC-MAC.md, first part): one bit,
/// black on white, a grey stipple desk, striped title bars with the name on
/// a white gap, the close box on the left, square corners, and the heavy
/// "Neo System" font. Neo's own drawing; no Apple names, fonts or art.
/// Inspired by: Lisa Office System (Apple, 1983), System 1 to 7 (Apple,
/// 1984 to 1991).
const FIRST_DESK: Palette = Palette {
    wall_top: neo_look::LOOKS[29].colours.wall_top,
    wall_bottom: neo_look::LOOKS[29].colours.wall_bottom,
    window: neo_look::LOOKS[29].colours.window,
    page: neo_look::LOOKS[29].colours.page,
    ink: neo_look::LOOKS[29].colours.ink,
    muted: neo_look::LOOKS[29].colours.muted,
    line: neo_look::LOOKS[29].colours.line,
    accent: neo_look::LOOKS[29].colours.accent,
    amber: 0x000000,
    tile: 0xFFFFFF,
    bar: 0xFFFFFF,
    border: 1,
    title: 0xFFFFFF,
    title_ink: 0x000000,
    bevel: false,
    title2: None,
    wall_pattern: 1,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const FIRST_DESK_LOOK: u64 = 29;
/// Candy, SR Ratluk (step 1408, first part): glossy gel title bars and
/// buttons, round title buttons, soft pinstripes, rounded windows, in rose
/// and pistachio. Inspired by: the unfinished "Candy" style of Windows XP
/// (2001); Aqua (2000) only as an idea, nothing copied.
const CANDY: Palette = Palette {
    wall_top: neo_look::LOOKS[30].colours.wall_top,
    wall_bottom: neo_look::LOOKS[30].colours.wall_bottom,
    window: neo_look::LOOKS[30].colours.window,
    page: neo_look::LOOKS[30].colours.page,
    ink: neo_look::LOOKS[30].colours.ink,
    muted: neo_look::LOOKS[30].colours.muted,
    line: neo_look::LOOKS[30].colours.line,
    accent: neo_look::LOOKS[30].colours.accent,
    amber: 0xD6336C,
    tile: 0xFFFFFF,
    bar: 0xF4E6EB,
    border: 1,
    title: 0xF2C4D3,
    title_ink: 0x3B2630,
    bevel: false,
    title2: None,
    wall_pattern: 6,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const CANDY_LOOK: u64 = 30;
/// Night Neon, SR Noćni neon (step 1409, first part): a dark desk with a
/// skyline of neon signs, windows outlined in neon, round neon title
/// buttons. Inspired by: Candy Icons and Sweet-Dark (2019); the Serbian
/// angle is the old neon signs of Terazije and Knez Mihailova.
const NEON: Palette = Palette {
    wall_top: neo_look::LOOKS[31].colours.wall_top,
    wall_bottom: neo_look::LOOKS[31].colours.wall_bottom,
    window: neo_look::LOOKS[31].colours.window,
    page: neo_look::LOOKS[31].colours.page,
    ink: neo_look::LOOKS[31].colours.ink,
    muted: neo_look::LOOKS[31].colours.muted,
    line: neo_look::LOOKS[31].colours.line,
    accent: neo_look::LOOKS[31].colours.accent,
    amber: 0xFF8A00,
    tile: 0x1C1726,
    bar: 0x0D0A15,
    border: 1,
    title: 0x15111E,
    title_ink: 0x00E5FF,
    bevel: false,
    title2: None,
    wall_pattern: 7,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const NEON_LOOK: u64 = 31;
/// Kids Soft, SR Meko za decu (step 1410, first part): sky and meadow,
/// soft bubbles, sunny title bars, big round title buttons with plain
/// signs. Inspired by: Android 4.4 KitKat (2013), CandyOS (2024).
const KIDSOFT: Palette = Palette {
    wall_top: neo_look::LOOKS[32].colours.wall_top,
    wall_bottom: neo_look::LOOKS[32].colours.wall_bottom,
    window: neo_look::LOOKS[32].colours.window,
    page: neo_look::LOOKS[32].colours.page,
    ink: neo_look::LOOKS[32].colours.ink,
    muted: neo_look::LOOKS[32].colours.muted,
    line: neo_look::LOOKS[32].colours.line,
    accent: neo_look::LOOKS[32].colours.accent,
    amber: 0xFF7A59,
    tile: 0xFFFFFF,
    bar: 0xEAF6FF,
    border: 2,
    title: 0xFFE38A,
    title_ink: 0x24324A,
    bevel: false,
    title2: None,
    wall_pattern: 8,
    square: false,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
const KIDSOFT_LOOK: u64 = 32;
/// Whether Kids Soft is the look now.
fn kidsoft() -> bool {
    LOOK.load(Ordering::Relaxed) == KIDSOFT_LOOK && !PAPER_ON.load(Ordering::Relaxed)
}
/// The four neon colours: pink, cyan, purple, orange.
const NEON_COLOURS: [u32; 4] = [0xFF2E88, 0x00E5FF, 0xB14CFF, 0xFF8A00];
/// Whether Night Neon is the look now.
fn neon() -> bool {
    LOOK.load(Ordering::Relaxed) == NEON_LOOK && !PAPER_ON.load(Ordering::Relaxed)
}
/// A window's neon colour, the same each time for the same name.
fn neon_of(title: &str) -> u32 {
    let sum = title.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    NEON_COLOURS[(sum % 4) as usize]
}
/// Whether Candy is the look now (gel title bar, round title buttons, gel
/// buttons).
fn candy() -> bool {
    LOOK.load(Ordering::Relaxed) == CANDY_LOOK && !PAPER_ON.load(Ordering::Relaxed)
}
/// A gel colour for row `r` of `h`: a white shine on the top half, the
/// colour deepening to the bottom, lighter again at the very end, as a
/// sweet in its wrapper.
fn gel(c: u32, r: i32, h: i32) -> u32 {
    let h = h.max(2);
    if r < h / 2 {
        mix(mix(c, 0xFFFFFF, 3, 5), mix(c, 0xFFFFFF, 1, 4), r, h / 2)
    } else if r < h - 2 {
        mix(c, mix(c, 0x000000, 1, 6), r - h / 2, h - h / 2)
    } else {
        mix(c, 0xFFFFFF, 1, 3)
    }
}
/// A round gel title button: a candy ball with a shine at its top.
fn gel_ball(s: &Screen, (cx, cy): (i32, i32), c: u32) {
    s.disc(cx, cy, 6, mix(c, 0x000000, 1, 4));
    for r in -5..=5 {
        let half = isqrt(25 - r * r);
        s.rect(cx - half, cy + r, 2 * half + 1, 1, gel(c, r + 5, 11));
    }
    s.rect(cx - 2, cy - 4, 4, 2, mix(c, 0xFFFFFF, 4, 5));
}
fn isqrt(n: i32) -> i32 {
    let mut k = 0;
    while (k + 1) * (k + 1) <= n {
        k += 1;
    }
    k
}
/// How far in row `i` of a rounded box `h` high starts (corners of
/// radius `r`): 0 in the middle rows.
/// The radius of the Bar's small buttons.
const BAR_R: i32 = 9;
fn round_inset(i: i32, h: i32, r: i32) -> i32 {
    if r <= 0 {
        return 0;
    }
    // Doubled, so the corner circle's centre sits between two rows.
    let dy = if i < r {
        2 * r - 1 - 2 * i
    } else if i >= h - r {
        2 * (i - (h - r)) + 1
    } else {
        return 0;
    };
    r - isqrt((4 * r * r - dy * dy).max(0)) / 2
}
/// A soft control (S-184: the owner found the Bar's buttons and the
/// choice buttons "rough for today's round, styled UX"): rounded corners
/// of radius `r` and a one-pixel edge, in the look's own colours.
/// The square looks (ICE, the bevelled and square ones) keep square boxes,
/// as their machines had. Inspired by: the rounded controls of Mac OS X
/// Aqua (2001), KDE Breeze (2014) and MUI 5 (MorphOS, 2015).
fn soft_box(s: &Screen, (x, y, w, h): Rect, fill: u32, edge: u32, r: i32) {
    if square_look() || w < 4 || h < 4 {
        s.rect(x, y, w, h, fill);
        s.frame(x, y, w, h, edge);
        return;
    }
    let r = r.min(h / 2).min(w / 2);
    for i in 0..h {
        let d = round_inset(i, h, r);
        if i == 0 || i == h - 1 {
            s.rect(x + d, y + i, w - 2 * d, 1, edge);
            continue;
        }
        let di = round_inset(i - 1, h - 2, r - 1) + 1;
        s.rect(x + d, y + i, (di - d).max(1), 1, edge);
        s.rect(x + w - di, y + i, (di - d).max(1), 1, edge);
        s.rect(x + di, y + i, w - 2 * di, 1, fill);
    }
}
/// How the names under the icons are written (step 1685): 0 halo, 1 box,
/// 2 letters alone; the halo's strength from bit 4, the lines from bit 8.
static LABELS: AtomicU64 = AtomicU64::new(0x220);
/// From one line of a name to the next.
const LABEL_LINE: i32 = 15;
fn label_lines() -> usize {
    (LABELS.load(Ordering::Relaxed) >> 8 & 15).clamp(1, 3) as usize
}
/// How many lines a name takes in `room`.
fn lines_of(t: &str, room: i32) -> i32 {
    let font = icon_font();
    neo_gfx::names::lay(t, room, label_lines(), &|t| neo_gfx::width_in(font, t, 1), &mut |_, _| {}) as i32
}
/// How light the desk is there, 0 to 255.
fn wall_light((x, y, w, h): Rect) -> u32 {
    let wall = WALL.load(Ordering::Relaxed);
    let (mut sum, mut n) = (0, 0);
    for py in (y.max(0)..(y + h).min(desk_h())).step_by(3) {
        for px in (x.max(0)..(x + w).min(desk_w())).step_by(3) {
            // Safe: WALL holds desk_w() x desk_h() pixels.
            let c = if wall.is_null() { wall_at(py) } else { unsafe { *wall.add((py * desk_w() + px) as usize) } };
            sum += light(c);
            n += 1;
        }
    }
    sum / n.max(1)
}
fn light(c: u32) -> u32 {
    ((c >> 16 & 0xFF) * 3 + (c >> 8 & 0xFF) * 6 + (c & 0xFF)) / 10
}
/// A name under an icon on the desk (S-184: "the text under the icons is
/// not readable until selected"), around the middle `mid`, from `y` down:
/// lit, on a rounded accent plate; else with a soft halo, in a box or as
/// letters alone, dark on a light desk and light on a dark one (step 1685).
/// Inspired by: the outlined icon labels of the Amiga Workbench 3.5
/// (1999), of Windows XP's desktop (2001) and the Mac OS X Finder's.
fn icon_label(s: &Screen, (mid, y): (i32, i32), room: i32, t: &str, lit: bool) {
    let font = icon_font();
    let wide = |t: &str| neo_gfx::width_in(font, t, 1);
    neo_gfx::names::lay(t, room, label_lines(), &wide, &mut |k, t| {
        let n = wide(t);
        let (x, y) = (mid - n / 2, y + k as i32 * LABEL_LINE);
        if lit {
            soft_box(s, (x - 4, y - 1, n + 8, 16), pal().accent, pal().accent, 7);
            s.letters(font, x, y, t, 1, pal().page);
            return;
        }
        let style = LABELS.load(Ordering::Relaxed);
        if style & 15 == 1 {
            s.rect(x - 3, y, n + 6, LABEL_LINE, pal().page);
            s.letters(font, x, y, t, 1, pal().ink);
            return;
        }
        // The look's ink where it stands out, else its opposite.
        let desk = wall_light((x, y, n, 16));
        let ink = match pal().ink {
            c if light(c).abs_diff(desk) >= 130 => c,
            _ if desk < 128 => 0xFFFFFF,
            _ => 0x101418,
        };
        if style & 15 == 0 {
            halo(s, font, (x, y), n, t, if light(ink) < 128 { 0xFFFFFF } else { 0x0A0E12 }, style >> 4 & 15);
        }
        s.letters(font, x, y, t, 1, ink);
    });
}
/// The soft edge around a line of letters.
fn halo(s: &Screen, font: Option<&neo_gfx::Smooth>, (x, y): (i32, i32), n: i32, t: &str, c: u32, strength: u64) {
    const W: i32 = 168;
    const H: i32 = 24;
    const R: i32 = 3;
    let (cx, cy, cw, ch) = s.clip();
    if x + n + R < cx || x - R > cx + cw || y + H < cy || y - R > cy + ch {
        return;
    }
    static mut INK: [u32; (W * H) as usize] = [0; (W * H) as usize];
    // Safe: only the display service's one thread draws.
    let ink = unsafe { &mut *core::ptr::addr_of_mut!(INK) };
    ink.fill(0);
    let pen = unsafe { Screen::new(ink.as_mut_ptr(), W, H) };
    pen.letters(font, R, R, t, 1, 0xFFFFFF);
    let w = (n + 2 * R).min(W);
    // How much of a letter's ink reaches a pixel this far away (squared).
    let part = |d: i32| match (d, strength) {
        (0..=1, _) => 256,
        (2, _) => 210,
        (4, 2..) => 130,
        (5, 2..) => 90,
        (4 | 5, _) => 40,
        (8, 3..) => 110,
        (9, 3..) => 70,
        _ => 0,
    };
    let mut row = [0u8; W as usize];
    for yy in 0..H {
        for xx in 0..w {
            let mut most = 0;
            for dy in -R..=R {
                for dx in -R..=R {
                    let (px, py) = (xx + dx, yy + dy);
                    if (0..W).contains(&px) && (0..H).contains(&py) {
                        let i = (ink[(py * W + px) as usize] & 255) as i32;
                        if i > 0 {
                            most = most.max(i * part(dx * dx + dy * dy) >> 8);
                        }
                    }
                }
            }
            row[xx as usize] = most.min(255) as u8;
        }
        s.ink(x - R, y - R + yy, w, &row[..w as usize], c);
    }
}
/// Whether First Desk is the look now (its title bar, its close box on the
/// left, its font).
fn first_desk() -> bool {
    LOOK.load(Ordering::Relaxed) == FIRST_DESK_LOOK && !PAPER_ON.load(Ordering::Relaxed)
}
/// The Roots stripes, top to bottom.
const ROOTS_STRIPES: [u32; 3] = [0xC8102E, 0xF2B705, 0x1E8C3A];
/// 0 Neo Silver, 1 ICE Look (ICE 4), 2 Roots, 3 ICE 8, 4 Grey Office,
/// 5 Clear Grey, 6 Ја волим Србију, 7 high contrast; 8 Ambient, 9 AmigaOS
/// 4, 10 Workbench, 11 AROS, 12 Gold Cabinet, 13 GEOS, 14 Spectrum, 15
/// SymbOS, 16 Grey Office 2000 (23 December 2026); 17 Glass, 18 Retro
/// Window, 19 Soft Dock, 20 Frost, 21 GEM, 22 MiNT, 23 Press Desk, 24 Lilac
/// Pad, 25 Turbo Black, 26 Night Cat (round 9, 24 December 2026), 27 Starke (step 998),
/// 28 Bright Pane (step 1358), 29 First Desk (step 1012), 30 Candy (step
/// 1408).
static LOOK: AtomicU64 = AtomicU64::new(0);
/// Try before you click (step 1419): pointing at a look shows it (on by
/// default; `MENU SET PREVIEW OFF`, Prefs › Look).
static LOOK_PREVIEW: AtomicBool = AtomicBool::new(true);
/// The look that was on before the one pointed at, + 1 (0: no preview).
static LOOK_FROM: AtomicU64 = AtomicU64::new(0);
/// Long press (step 1413): holding the left button still on the empty
/// desk opens its right-click menu, as on a touch screen.
static LONG_PRESS: AtomicBool = AtomicBool::new(true);
/// The 100 ms rule (step 1415): clicks measured, their total, the
/// slowest and how many took over 100 ms (ticks of 10 ms).
static ANSWER_N: AtomicU64 = AtomicU64::new(0);
static ANSWER_SUM: AtomicU64 = AtomicU64::new(0);
static ANSWER_MAX: AtomicU64 = AtomicU64::new(0);
static ANSWER_SLOW: AtomicU64 = AtomicU64::new(0);
/// How many looks Win+L goes through.
const LOOKS: u64 = 33;
/// Retro Window's variant (step 318): 0 Windows 3.1, 1 95, 2 ME.
static RETRO_MODE: AtomicU64 = AtomicU64::new(1);
/// Turbo Black's 16-bit mode (step 377); 8-bit when off.
static TURBO16_ON: AtomicBool = AtomicBool::new(false);
/// Night Cat's purple variant (step 378).
static NIGHT_PURPLE: AtomicBool = AtomicBool::new(false);
/// Glass without transparency (step 317, *Reduced transparency*): a solid
/// tint instead of the desk showing through.
static GLASS_SOLID: AtomicBool = AtomicBool::new(false);
/// GEM menus that drop when the pointer touches their title (step 322,
/// A3; off by default).
static GEM_DROP: AtomicBool = AtomicBool::new(false);
/// The Spectrum look's number (step 308).
const SPECTRUM_LOOK: u64 = 14;
/// The look of a theme file (step 224): its colours come from Neo DOS's
/// `THEME LOAD` in THEME_COLOUR messages, and THEME_APPLY puts it in use.
/// (It was 7 until high contrast took that number, step 150.)
const CUSTOM_LOOK: u64 = 64;
static mut CUSTOM: Palette = SILVER;
fn custom() -> &'static mut Palette {
    // Only the display service's one thread uses it.
    unsafe { &mut *core::ptr::addr_of_mut!(CUSTOM) }
}
/// Sets colour `k` of the theme file's look (`neo_gfx::theme::COLOUR_KEYS`).
fn set_custom_colour(k: u64, v: u32) {
    let c = custom();
    let field = match k {
        0 => &mut c.wall_top,
        1 => &mut c.wall_bottom,
        2 => &mut c.window,
        3 => &mut c.page,
        4 => &mut c.ink,
        5 => &mut c.muted,
        6 => &mut c.line,
        7 => &mut c.accent,
        8 => &mut c.amber,
        9 => &mut c.tile,
        10 => &mut c.bar,
        11 => &mut c.title,
        12 => &mut c.title_ink,
        _ => return,
    };
    *field = v & 0xFF_FFFF;
}
fn pal() -> &'static Palette {
    if PAPER_ON.load(Ordering::Relaxed) {
        return &PAPER;
    }
    palette_of(LOOK.load(Ordering::Relaxed))
}

/// The Paper look of the Offline day (step 577b): off-white paper, black
/// ink, one grey, no colour and square corners, like an e-ink page. It lies
/// over whichever look is on (`PAPER ON`, and OFFLINE ON puts it on), so
/// the look comes back as it was. Inspired by: Mudita Pure (2021), the
/// reMarkable tablet (2017), Kindle's e-ink (2007).
static PAPER_ON: AtomicBool = AtomicBool::new(false);
const PAPER: Palette = Palette {
    wall_top: 0xEEEBE3,
    wall_bottom: 0xE2DED4,
    window: 0xF6F4EE,
    page: 0xFBFAF6,
    ink: 0x1A1A1A,
    muted: 0x6A6A66,
    line: 0x8A8A86,
    accent: 0x2A2A2A,
    amber: 0x4A4A4A,
    tile: 0xF0EDE6,
    bar: 0xE6E2DA,
    border: 1,
    title: 0xE6E2DA,
    title_ink: 0x1A1A1A,
    bevel: false,
    title2: None,
    wall_pattern: 0,
    square: true,
    title_lines: false,
    glass: 0,
    title_pattern: false,
    rulers: false,
};
/// The colours of any look, also one not on now (the chooser's live
/// preview, step 309).
fn palette_of(look: u64) -> &'static Palette {
    match look {
        CUSTOM_LOOK => custom(),
        8 => &AMBIENT,
        9 => &OS4,
        10 => &WORKBENCH,
        11 => &AROS,
        12 => &GOLD,
        13 => &GEOS,
        SPECTRUM_LOOK => &SPECTRUM,
        15 => &SYMBOS,
        16 => &OFFICE2000,
        17 => &GLASS,
        18 => match RETRO_MODE.load(Ordering::Relaxed) {
            0 => &RETRO31,
            2 => &RETROME,
            _ => &RETRO95,
        },
        19 => &SOFTDOCK,
        20 => &FROST,
        21 => &GEM,
        22 => &MINT,
        23 => &PRESS,
        24 => &LILAC,
        25 if TURBO16_ON.load(Ordering::Relaxed) => &TURBO16,
        25 => &TURBO8,
        26 if NIGHT_PURPLE.load(Ordering::Relaxed) => &NIGHTCAT_PURPLE,
        26 => &NIGHTCAT,
        1 => &ICE,
        2 => &ROOTS,
        3 => &ICE8,
        4 => &GREY_OFFICE,
        5 => &CLEAR_GREY,
        SRBIJA_LOOK => &SRBIJA,
        CONTRAST_LOOK if CONTRAST_IS_DARK.load(Ordering::Relaxed) => &CONTRAST_DARK,
        CONTRAST_LOOK => &CONTRAST,
        STARKE_LOOK => &STARKE,
        BRIGHT_LOOK if BRIGHT_DARK_ON.load(Ordering::Relaxed) => &BRIGHT_DARK,
        BRIGHT_LOOK => &BRIGHT,
        FIRST_DESK_LOOK => &FIRST_DESK,
        CANDY_LOOK => &CANDY,
        NEON_LOOK => &NEON,
        KIDSOFT_LOOK => &KIDSOFT,
        _ => &SILVER,
    }
}
/// One of the two ICE looks (ICE 4 or ICE 8): QL gadgets and the RESET
/// square on the Bar (step 149, Q5 and Q12).
fn ice() -> bool {
    matches!(LOOK.load(Ordering::Relaxed), 1 | 3)
}

/// The looks whose windows stay square (E14): ICE, as the QL, and Grey
/// Office, as NT 4.0.
fn square_look() -> bool {
    ice() || pal().bevel || pal().square
}

/// Roots: three thin stripes (red, gold, green) `w` wide from `(x, y)`.
fn stripes(s: &Screen, x: i32, y: i32, w: i32) {
    if LOOK.load(Ordering::Relaxed) == SRBIJA_LOOK {
        // The woven border (step 591): red, a row of small red and white
        // steps, red. Our own pattern, not copied from any ćilim.
        s.rect(x, y, w, 1, 0xB22222);
        let mut k = 0;
        while k < w {
            s.rect(x + k, y + 1, 3.min(w - k), 1, if (k / 3) % 2 == 0 { 0xFFFFFF } else { 0xB22222 });
            k += 3;
        }
        s.rect(x, y + 2, w, 1, 0xB22222);
        return;
    }
    if LOOK.load(Ordering::Relaxed) == 2 {
        for (k, c) in ROOTS_STRIPES.iter().enumerate() {
            s.rect(x, y + k as i32, w, 1, *c);
        }
    }
}

/// The desk: a canvas over the back buffer, in ordinary memory. Everything
/// is drawn there first and only finished areas are copied to the screen.
type Screen = neo_gfx::Canvas;

/// The pointer's colours (step 143, the first slice of steps 370 and
/// 371): white with a black edge in every look, so it shows on the ICE
/// Look's black desk, on white pages and on the Roots sand alike.
/// Inspired by: the Amiga Workbench pointer and its editor (1985).
const POINTER_BODY: u32 = 0xFFFFFF;
const POINTER_EDGE: u32 = 0x000000;
/// The pointer wears the look's colours (step 370), unless `POINTER THEME
/// OFF` keeps the white arrow everywhere.
static POINTER_THEMED: AtomicBool = AtomicBool::new(true);
/// The pointer's (body, edge) in the look now on. Each pair keeps a light
/// and a dark side, so the arrow shows on any desk and any page.
fn pointer_colours() -> (u32, u32) {
    // Step 1502: the owner of the PC chooses, in every look.
    if pointer_black() {
        return (0x000000, 0xFFFFFF);
    }
    if POINTER_INK.load(Ordering::Relaxed) == 2 {
        return (POINTER_BODY, POINTER_EDGE);
    }
    if !POINTER_THEMED.load(Ordering::Relaxed) {
        return (POINTER_BODY, POINTER_EDGE);
    }
    match LOOK.load(Ordering::Relaxed) {
        // ICE: the strip's green, as the QL pointer's ink and paper (Q9).
        1 => (0x00D000, 0x000000),
        3 => (0x00E0E0, 0x000000),
        2 | 12 => (0xF2D24A, 0x000000),
        SRBIJA_LOOK => (0xFFFFFF, 0xB22222),
        // Workbench and AROS: the orange arrow of the Amiga.
        10 | 11 => (0xFF8800, 0x000000),
        // GEOS: black with a white edge, as on the C64.
        13 => (0x000000, 0xFFFFFF),
        8 | 9 => (0xFFFFFF, 0x1E3459),
        _ => (POINTER_BODY, POINTER_EDGE),
    }
}
/// Your own pointer (step 371): 19 rows of 12 cells (`.` clear, `#` edge,
/// `o` body), drawn instead of the arrow when CUSTOM_ARROW_ON.
static mut CUSTOM_ARROW: [[u8; 12]; 19] = [[b' '; 12]; 19];
static CUSTOM_ARROW_ON: AtomicBool = AtomicBool::new(false);
fn custom_arrow() -> &'static mut [[u8; 12]; 19] {
    // Only the display service's one thread uses it.
    unsafe { &mut *core::ptr::addr_of_mut!(CUSTOM_ARROW) }
}
/// The pointer now as the editor's Save types it for Neo DOS: four
/// letters a row, two bits a cell (POINTER SAVE, step 371).
fn pointer_code(out: &mut [u8; 76]) {
    const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for r in 0..19 {
        let v = (0..12).fold(0u64, |a, c| {
            a | match arrow_cell(false, r, c) {
                b'#' => 1,
                b'o' => 2,
                _ => 0,
            } << (2 * c)
        });
        for k in 0..4 {
            out[4 * r + k] = B64[((v >> (6 * k)) & 63) as usize];
        }
    }
}
/// The arrow's cell (`#`, `o` or blank) at `row`, `col`: the size arrow,
/// your own pointer, or the drawn arrow.
fn arrow_cell(size_shape: bool, row: usize, col: usize) -> u8 {
    if size_shape {
        SIZE_ARROW[row][col]
    } else if CUSTOM_ARROW_ON.load(Ordering::Relaxed) {
        custom_arrow()[row][col]
    } else {
        ARROW[row][col]
    }
}
/// One pixel of the arrow drawn `k` times larger, `(dx, dy)` from its tip:
/// `(body, edge)` or None where the desk shows. The black pointer (step
/// 1502) has its white edge one pixel wider, outside the drawn arrow, so
/// it is seen on black too; that reaches `ARROW_MARGIN` out of its box.
fn arrow_px(size_shape: bool, dx: i32, dy: i32, k: i32, (body, edge): (u32, u32)) -> Option<u32> {
    let cell = |dx: i32, dy: i32| {
        if (0..ARROW_W * k).contains(&dx) && (0..ARROW_H * k).contains(&dy) {
            arrow_cell(size_shape, (dy / k) as usize, (dx / k) as usize)
        } else {
            b' '
        }
    };
    match cell(dx, dy) {
        b'#' => Some(edge),
        b'o' => Some(body),
        _ if pointer_black() => {
            let near = (-1..=1).any(|y| (-1..=1).any(|x| cell(dx + x, dy + y) == b'#'));
            near.then_some(edge)
        }
        _ => None,
    }
}
const ARROW_MARGIN: i32 = 1;
/// The arrow: `#` the black edge, `o` white, blank shows what is under it.
const ARROW: [&[u8; 12]; 19] = [
    b"#           ",
    b"##          ",
    b"#o#         ",
    b"#oo#        ",
    b"#ooo#       ",
    b"#oooo#      ",
    b"#ooooo#     ",
    b"#oooooo#    ",
    b"#ooooooo#   ",
    b"#oooooooo#  ",
    b"#ooooooooo# ",
    b"#oooooo#####",
    b"#ooo#oo#    ",
    b"#oo# #oo#   ",
    b"#o#  #oo#   ",
    b"##    #oo#  ",
    b"#     #oo#  ",
    b"       #o#  ",
    b"       ##   ",
];
/// The pointer over a window's edge or corner (step 139): a diagonal
/// double arrow, as the size gadget's own (the owner's report, 2.12.2026).
const SIZE_ARROW: [&[u8; 12]; 19] = [
    b"#####       ",
    b"#oo#        ",
    b"#oo#        ",
    b"###o#       ",
    b"#  #o#      ",
    b"    #o#     ",
    b"     #o#    ",
    b"      #o#  #",
    b"       #o###",
    b"        #oo#",
    b"        #oo#",
    b"       #####",
    b"            ",
    b"            ",
    b"            ",
    b"            ",
    b"            ",
    b"            ",
    b"            ",
];
/// The size arrow is shown instead of the arrow.
static SIZE_POINTER: AtomicBool = AtomicBool::new(false);
const ARROW_W: i32 = 12;
const ARROW_H: i32 = 19;
/// The pointer 1, 2 or 3 times its size (step 153, `ACCESS POINTER`).
static POINTER_SCALE: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(1);
/// The interface scale in percent (step 155, `ACCESS SCALE`), as the
/// compositor uses it; pointer positions from the kernel are in screen
/// pixels and are turned into desk pixels with it.
static SCALE: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(100);
/// A thick frame around the window in focus (step 151, `ACCESS FOCUS`).
static FOCUS_RING: AtomicBool = AtomicBool::new(false);
fn arrow_scale() -> i32 {
    POINTER_SCALE.load(Ordering::Relaxed).clamp(1, 3)
}

/// The first piece of the compositor: the desk is drawn in a back buffer
/// in ordinary (cached) memory, and finished areas are copied to the
/// framebuffer with the pointer's arrow laid on top. The screen never
/// shows half-drawn layers (no flicker while a window is dragged), and
/// nothing is ever read back from video memory, which is slow on real
/// cards. The arrow lives only on the screen, so the desk under it never
/// needs to be saved and put back.
struct Compositor {
    /// The desk's top left pixel in the framebuffer, and the pixels
    /// from one line of the screen to the next (the desk may sit in the
    /// middle of a larger screen).
    front: *mut u32,
    pitch: i32,
    back: *const u32,
    /// Where the arrow is on the screen.
    arrow: Option<(i32, i32)>,
    /// The size arrow is drawn now (SIZE_POINTER when last drawn).
    size_shape: bool,
    /// Pixels copied to the screen, for the log and tests.
    copied: u64,
    /// The whole framebuffer and the screen mode (width, height), for the
    /// scale of step 155.
    fb: *mut u32,
    mode: (i32, i32),
    /// The interface scale in percent (step 155): 100 copies pixel for
    /// pixel; more draws each desk pixel larger.
    scale: i32,
    /// The whole screen magnified (step 1503): what lies left of and above
    /// the screen, in screen pixels at the magnified scale.
    off: (i32, i32),
}

/// The longest row the screen can take at any scale.
const LINE: usize = 3 * MAX_DESK_W as usize;

/// What drawing a row at another scale needs (step 1478): which desk pixels
/// each screen pixel covers, worked out once for a scale, and the desk rows
/// already made as wide as the screen (two screen rows out of three use the
/// same ones again).
struct Lines {
    /// The scale, the desk's width and the first screen pixel `cover` was
    /// made for.
    made: (i32, i32, i32),
    cover: [neo_fast::Cover; LINE],
    share: [u32; LINE],
    /// The row being put together.
    out: [u32; LINE],
    /// Two desk rows made wide.
    wide: [[u32; LINE]; 2],
}

static mut LINES: Lines = Lines {
    made: (0, 0, 0),
    cover: [neo_fast::Cover { a: 0, b: 0 }; LINE],
    share: [0; LINE],
    out: [0; LINE],
    wide: [[0; LINE]; 2],
};

/// Sends one finished row to the screen.
///
/// # Safety
/// `to` must point to `row.len()` pixels of the mapped framebuffer.
unsafe fn send_row(to: *mut u32, row: &[u32]) {
    if FAST_ROWS {
        // Write-combining memory (step 125) takes the row in bursts.
        core::ptr::copy_nonoverlapping(row.as_ptr(), to, row.len());
        return;
    }
    for (k, &c) in row.iter().enumerate() {
        // Device memory (AArch64) wants one aligned write per pixel.
        to.add(k).write_volatile(c);
    }
}

/// Rows are copied whole where the framebuffer takes wide writes
/// (x86_64); AArch64 maps it as device memory, which wants one aligned
/// 32-bit write per pixel.
const FAST_ROWS: bool = cfg!(target_arch = "x86_64");

impl Compositor {
    /// Copies `area` of the back buffer to the screen, with the arrow (when
    /// it is there) on top.
    fn present(&mut self, (x, y, w, h): Rect) {
        let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + w).min(desk_w()), (y + h).min(desk_h()));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        if self.percent() != 100 {
            return self.present_scaled((x0, y0, x1, y1));
        }
        let k = arrow_scale();
        let arrow_rows = self.arrow.map_or(0..0, |(_, ay)| ay - ARROW_MARGIN..ay + ARROW_H * k + ARROW_MARGIN);
        // Round 44: the night light (E30) changes every pixel; the zoom
        // lens (E29) shows the place around the pointer larger.
        let night = effects::night();
        let eye = screen_eye();
        let lens = self.lens();
        let lens_rows = lens.map_or(0..0, |(_, (_, ly, _, lh))| ly..ly + lh);
        for yy in y0..y1 {
            let row = (yy * desk_w()) as usize;
            let out = (yy * self.pitch) as isize;
            if !arrow_rows.contains(&yy) && FAST_ROWS && night == 0 && eye == 0 && !lens_rows.contains(&yy) {
                // A whole row at once (step 125): the framebuffer is mapped
                // write-combining on x86_64, so the CPU sends it in bursts
                // instead of one 4-byte write after the other.
                // Both buffers hold the row; the range is clipped above.
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        self.back.add(row + x0 as usize),
                        self.front.offset(out + x0 as isize),
                        (x1 - x0) as usize,
                    )
                };
                continue;
            }
            // The row put together in memory (the lens, the night light by
            // the widest path, the arrow over it), then sent whole.
            // Safe: only the compositor uses LINES, one row at a time.
            let l = unsafe { &mut *core::ptr::addr_of_mut!(LINES) };
            let line = &mut l.out[..(x1 - x0) as usize];
            // The back buffer holds the row; the range is clipped above.
            line.copy_from_slice(unsafe {
                core::slice::from_raw_parts(self.back.add(row + x0 as usize), (x1 - x0) as usize)
            });
            self.lens_row(line, x0, yy, lens);
            neo_gfx::colours::row(eye, line);
            if night > 0 {
                neo_fast::tint(line, effects::night_rgb(night));
            }
            self.arrow_row(line, x0, yy, k);
            // The framebuffer holds the row (clipped above).
            unsafe { send_row(self.front.offset(out + x0 as isize), line) };
        }
        // Empty the write-combining buffers, so the picture is whole now.
        #[cfg(target_arch = "x86_64")]
        unsafe {
            core::arch::asm!("sfence", options(nostack, preserves_flags))
        };
        self.copied += ((x1 - x0) * (y1 - y0)) as u64;
    }

    /// The arrow's pixels over one finished row that starts at `x0`, row
    /// `y` of the screen; `k` screen pixels to one of the arrow's.
    fn arrow_row(&self, line: &mut [u32], x0: i32, y: i32, k: i32) {
        let Some((ax, ay)) = self.arrow else { return };
        let dy = y - ay;
        if !(-ARROW_MARGIN..ARROW_H * k + ARROW_MARGIN).contains(&dy) {
            return;
        }
        let colours = pointer_colours();
        for dx in -ARROW_MARGIN..ARROW_W * k + ARROW_MARGIN {
            let at = ax + dx - x0;
            if at < 0 || at as usize >= line.len() {
                continue;
            }
            if let Some(c) = arrow_px(self.size_shape, dx, dy, k, colours) {
                line[at as usize] = c;
            }
        }
    }

    /// The zoom lens now: the pointer and the lens's place, both in pixels
    /// of the screen's own part (the desk times the scale).
    fn lens(&self) -> Option<((i32, i32), Rect)> {
        let (zoom, whole) = effects::zoom();
        if zoom == 0 || whole {
            return None;
        }
        let up = |v: i32| v * self.scale / 100;
        let (x, y) = self.arrow?;
        let p = (up(x), up(y));
        Some((p, effects::lens_at(p, (up(desk_w()), up(desk_h())))))
    }

    /// The lens's part of one finished row (step 1503): the desk around
    /// the pointer, larger, its colours inverted if asked.
    fn lens_row(&self, line: &mut [u32], x0: i32, y: i32, lens: Option<((i32, i32), Rect)>) {
        let Some((p, area)) = lens else { return };
        let (lx, ly, lw, lh) = area;
        if !(ly..ly + lh).contains(&y) {
            return;
        }
        let (zoom, _) = effects::zoom();
        let edge = pointer_colours().1;
        for x in lx.max(x0)..(lx + lw).min(x0 + line.len() as i32) {
            line[(x - x0) as usize] = match effects::lens_source((x, y), area, p, zoom) {
                Some((sx, sy)) => {
                    let (sx, sy) = (sx * 100 / self.scale, sy * 100 / self.scale);
                    if (0..desk_w()).contains(&sx) && (0..desk_h()).contains(&sy) {
                        // Checked inside the back buffer just above.
                        effects::lens_ink(unsafe { self.back.add((sy * desk_w() + sx) as usize).read() })
                    } else {
                        0
                    }
                }
                None => edge,
            };
        }
    }

    /// Percent of a desk pixel on the screen: the scale times the
    /// magnifier of the whole screen (step 1503).
    fn percent(&self) -> i32 {
        match effects::zoom() {
            (z, true) if z > 0 => self.scale * z / 10,
            _ => self.scale,
        }
    }

    /// Moves the magnified part so that desk point `(x, y)` is where it
    /// would be on the screen without the magnifier: at the left edge of
    /// the desk the left edge shows, at the right the right. True if it
    /// moved.
    fn follow(&mut self, (x, y): (i32, i32)) -> bool {
        let more = self.percent() - self.scale;
        let to = (x.clamp(0, desk_w()) * more / 100, y.clamp(0, desk_h()) * more / 100);
        core::mem::replace(&mut self.off, to) != to
    }

    /// `present` at a scale other than 100 % (step 155): at 200 and 300 %
    /// every screen pixel takes the desk pixel under it (nearest, no
    /// blur). At 125, 150 and 175 % (step 1396) nearest would make some
    /// strokes one pixel wide and others two, so each screen pixel mixes
    /// the desk pixels it covers by how much of each it covers: every
    /// stroke keeps the same width and text stays even. The arrow is
    /// always drawn by nearest, so it stays crisp.
    ///
    /// Since step 1478 it goes a row at a time: a desk row is made wide
    /// once and kept for the next screen row, two such rows are mixed, and
    /// the finished row is sent whole. The pixels are the same as before.
    fn present_scaled(&mut self, (x0, y0, x1, y1): (i32, i32, i32, i32)) {
        let k = arrow_scale();
        let sc = self.percent();
        let (dw, dh) = (desk_w(), desk_h());
        // The part of the magnified desk that is on the screen.
        let (ox0, oy0) = if sc == self.scale { (0, 0) } else { self.off };
        let (sw, sh) = ((dw * self.scale / 100).min(LINE as i32), dh * self.scale / 100);
        let (sx0, sy0) = ((x0 * sc / 100).max(ox0), (y0 * sc / 100).max(oy0));
        let (sx1, sy1) = (((x1 * sc + 99) / 100).min(ox0 + sw), ((y1 * sc + 99) / 100).min(oy0 + sh));
        if sx1 <= sx0 {
            return;
        }
        let night = effects::night();
        let eye = screen_eye();
        // Safe: only the compositor uses LINES, and it is one thread.
        let l = unsafe { &mut *core::ptr::addr_of_mut!(LINES) };
        if l.made != (sc, dw, ox0) {
            for ox in 0..sw {
                let (a, b, w) = neo_fast::cover(ox + ox0, sc, dw);
                l.cover[ox as usize] = neo_fast::Cover { a: a as u32, b: b as u32 };
                l.share[ox as usize] = neo_fast::share_of(w);
            }
            l.made = (sc, dw, ox0);
        }
        let part = (sx0 - ox0) as usize..(sx1 - ox0) as usize;
        let lens = self.lens();
        let n = part.len();
        let mut held = neo_fast::NO_ROWS;
        let [w0, w1] = &mut l.wide;
        let back = self.back;
        for oy in sy0..sy1 {
            let line = &mut l.out[..n];
            // scaled_row asks only for rows 0 to dh - 1 of the back buffer.
            let row = |y: i32| unsafe { core::slice::from_raw_parts(back.add((y * dw) as usize), dw as usize) };
            neo_fast::scaled_row(
                line,
                (&mut w0[..n], &mut w1[..n]),
                &mut held,
                (oy, sc, dh),
                &row,
                (&l.cover[part.clone()], &l.share[part.clone()]),
            );
            self.lens_row(line, sx0 - ox0, oy - oy0, lens);
            neo_gfx::colours::row(eye, line);
            if night > 0 {
                neo_fast::tint(line, effects::night_rgb(night));
            }
            // The arrow by nearest: the desk pixel under each screen pixel.
            if let Some((ax, ay)) = self.arrow {
                let dy = (oy * 100).div_euclid(sc) - ay;
                if (-ARROW_MARGIN..ARROW_H * k + ARROW_MARGIN).contains(&dy) {
                    let colours = pointer_colours();
                    let from = ((ax - ARROW_MARGIN) * sc / 100 - 1).max(sx0);
                    let to = ((ax + ARROW_W * k + ARROW_MARGIN) * sc / 100 + 2).min(sx1);
                    for ox in from..to {
                        if let Some(c) = arrow_px(self.size_shape, ox * 100 / sc - ax, dy, k, colours) {
                            line[(ox - sx0) as usize] = c;
                        }
                    }
                }
            }
            // The scaled desk fits the screen (set_scale).
            unsafe { send_row(self.front.offset(((oy - oy0) * self.pitch + sx0 - ox0) as isize), line) };
        }
        #[cfg(target_arch = "x86_64")]
        unsafe {
            core::arch::asm!("sfence", options(nostack, preserves_flags))
        };
        self.copied += ((sx1 - sx0) * (sy1 - sy0)).max(0) as u64;
    }

    /// The biggest scale this screen allows: the desk never gets smaller
    /// than its own 800 x 600.
    fn max_scale(&self) -> i32 {
        (self.mode.0 * 100 / 800).min(self.mode.1 * 100 / 600).clamp(100, 300)
    }

    /// Puts the interface at `pct` percent (step 155): the desk gets
    /// smaller by as much, and each of its pixels is drawn larger, so
    /// everything (windows, text, the Bar, Dijana) grows together. The
    /// largest the screen allows is used when `pct` is too big. Returns
    /// the scale now.
    fn set_scale(&mut self, pct: i32) -> i32 {
        let pct = pct.clamp(100, self.max_scale());
        let (mw, mh) = self.mode;
        let (dw, dh) = ((mw * 100 / pct).clamp(800, MAX_DESK_W), (mh * 100 / pct).clamp(600, MAX_DESK_H));
        DESK_W.store(dw, Ordering::Relaxed);
        DESK_H.store(dh, Ordering::Relaxed);
        // The rest of the screen black, the desk in the middle.
        for y in 0..mh {
            for x in 0..mw {
                // Inside the mapped framebuffer (mode width and height).
                unsafe { self.fb.offset((y * self.pitch + x) as isize).write_volatile(0) };
            }
        }
        let (ox, oy) = (((mw - dw * pct / 100) / 2).max(0), ((mh - dh * pct / 100) / 2).max(0));
        // Inside the framebuffer: the scaled desk fits from (ox, oy).
        self.front = unsafe { self.fb.offset((oy * self.pitch + ox) as isize) };
        self.scale = pct;
        SCALE.store(pct, Ordering::Relaxed);
        pct
    }

    /// Moves the arrow: the old place gets the desk back, the new one the
    /// arrow.
    fn move_arrow(&mut self, to: Option<(i32, i32)>) {
        let size_shape = SIZE_POINTER.load(Ordering::Relaxed);
        if to == self.arrow && size_shape == self.size_shape {
            return;
        }
        self.size_shape = size_shape;
        let old = self.arrow;
        self.arrow = to;
        // The whole screen magnified follows it (step 1503).
        if let (Some(p), (1.., true)) = (to, effects::zoom()) {
            if self.follow(p) {
                self.present(full_at());
                return;
            }
        }
        // The old place at the largest size, in case the size just changed.
        for (x, y) in [old, to].into_iter().flatten() {
            let m = ARROW_MARGIN;
            self.present((x - m, y - m, ARROW_W * 3 + 2 * m, ARROW_H * 3 + 2 * m));
        }
        // The zoom lens follows the pointer (E29): where it was, where it is.
        for p in [old, to] {
            self.arrow = p;
            let at = self.lens();
            self.arrow = to;
            if let Some((_, (x, y, w, h))) = at {
                let down = |v: i32| v * 100 / self.scale;
                self.present((down(x) - 1, down(y) - 1, down(w) + 3, down(h) + 3));
            }
        }
    }
}

fn mix(a: u32, b: u32, t: i32, n: i32) -> u32 {
    let ch = |s: u32| {
        let (ca, cb) = ((a >> s) & 0xFF, (b >> s) & 0xFF);
        ((ca as i32 + (cb as i32 - ca as i32) * t / n) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// The PC: the Bochs display's mode registers and the CMOS clock.
#[cfg(target_arch = "x86_64")]
mod pc {
    use super::{desk_h, desk_w, Error, CLOCK, DISPI};

    // Bochs display ("DISPI") registers.
    const INDEX: u16 = 0;
    const DATA: u16 = 1;
    const REG_ID: u16 = 0;
    const REG_XRES: u16 = 1;
    const REG_YRES: u16 = 2;
    const REG_BPP: u16 = 3;
    const REG_ENABLE: u16 = 4;
    const ENABLED: u16 = 0x01;
    const LINEAR: u16 = 0x40;

    fn dispi(reg: u16, val: u16) -> Result<(), Error> {
        neo_rt::io_out16(DISPI, INDEX, reg)?;
        neo_rt::io_out16(DISPI, DATA, val)
    }

    pub fn set_mode() -> Result<(), Error> {
        // No registers behind the handle (it is the boot volume then, or
        // nothing): the boot loader has set the mode.
        if neo_rt::io_out16(DISPI, INDEX, REG_ID).is_err() {
            return Ok(());
        }
        let id = neo_rt::io_in16(DISPI, DATA)?;
        if !(0xB0C0..=0xB0CF).contains(&id) {
            return Err(Error::NotFound);
        }
        dispi(REG_ENABLE, 0)?;
        dispi(REG_XRES, desk_w() as u16)?;
        dispi(REG_YRES, desk_h() as u16)?;
        dispi(REG_BPP, 32)?;
        dispi(REG_ENABLE, ENABLED | LINEAR)
    }

    /// Hours, minutes and seconds from the clock chip (it may count in BCD).
    pub fn time() -> Result<(i32, i32, i32), Error> {
        let read = |reg: u8| -> Result<u8, Error> {
            neo_rt::io_out(CLOCK, 0, reg)?;
            neo_rt::io_in(CLOCK, 1)
        };
        // Wait while the chip is updating, so the three values belong together.
        while read(0x0A)? & 0x80 != 0 {}
        let bcd = read(0x0B)? & 0x04 == 0;
        let conv = |v: u8| if bcd { (v >> 4) * 10 + (v & 0x0F) } else { v } as i32;
        Ok((conv(read(0x04)? & 0x7F), conv(read(0x02)?), conv(read(0x00)?)))
    }
}

/// AArch64 (QEMU `virt`): the kernel has set the mode (ramfb); the clock is
/// the PL031, whose first register counts seconds (UTC).
#[cfg(target_arch = "aarch64")]
mod arm {
    use super::{Error, CLOCK};

    pub fn set_mode() -> Result<(), Error> {
        Ok(())
    }

    pub fn time() -> Result<(i32, i32, i32), Error> {
        static mut RTC: *const u32 = core::ptr::null();
        // Only this one thread uses it: map the chip on first use.
        let rtc = unsafe {
            if RTC.is_null() {
                RTC = neo_rt::map_device(CLOCK)? as *const u32;
            }
            RTC
        };
        let secs = unsafe { rtc.read_volatile() } % 86_400;
        Ok(((secs / 3600) as i32, (secs / 60 % 60) as i32, (secs % 60) as i32))
    }
}

#[cfg(target_arch = "aarch64")]
use arm::{set_mode, time};
#[cfg(target_arch = "x86_64")]
use pc::{set_mode, time};

/// Sine of `deg` degrees, times 1000 (a table every 6 degrees is enough
/// for clock hands).
fn sin1000(deg: i32) -> i32 {
    const T: [i32; 16] = [0, 105, 208, 309, 407, 500, 588, 669, 743, 809, 866, 914, 951, 978, 995, 1000];
    let d = deg.rem_euclid(360);
    let q = |a: i32| T[(a / 6) as usize];
    match d {
        0..=90 => q(d),
        91..=180 => q(180 - d),
        181..=270 => -q(d - 180),
        _ => -q(360 - d),
    }
}

fn hand(s: &Screen, cx: i32, cy: i32, deg: i32, len: i32, thick: i32, c: u32) {
    let x = cx + len * sin1000(deg) / 1000;
    let y = cy - len * sin1000(deg + 90) / 1000;
    s.line(cx, cy, x, y, thick, c);
}

fn two(n: i32) -> [u8; 2] {
    [b'0' + (n / 10) as u8, b'0' + (n % 10) as u8]
}

/// x, y, width, height.
type Rect = (i32, i32, i32, i32);

fn full_at() -> Rect {
    (0, 0, desk_w(), desk_h())
}
/// The first window's size; its place changes when it is dragged.
const WIN_W: i32 = 460;
const WIN_H: i32 = 270;
/// The title bar's height: grab a window there to drag it.
const TITLE_H: i32 = 28;
/// At most this many windows: the first one and three from programs.
const MAX_WINDOWS: usize = 4;
/// The largest window a program may open.
const MAX_CONTENT: (i32, i32) = (720, 480);
/// The largest inside `WINDOW_FULL` gives; on a larger screen it is shown
/// twice as large when it fits, else in the middle.
const FULL: (i32, i32) = (1920, 1056);

/// A program's window: its pixels live in memory it shares with us.
#[derive(Clone, Copy)]
struct Content {
    pixels: *const u32,
    /// What the program draws now (it may change, up to `cap`).
    w: i32,
    h: i32,
    /// The shared block's own size: pixels per row and rows (a program
    /// that follows its window's size, as Neo DOS, asks for a larger one).
    stride: i32,
    cap_h: i32,
    /// The program that owns it.
    owner: u64,
    /// Where its events go, if it asked for them.
    events: Option<neo_rt::Handle>,
    /// Its program was asked to close it (a click on X); the next click
    /// closes it without asking.
    asked: bool,
}

#[derive(Clone, Copy)]
struct Window {
    at: (i32, i32),
    title: [u8; 8],
    /// When it opened: the Bar lists windows in this order.
    seq: u32,
    /// Minimized: only its button on the Bar shows.
    hidden: bool,
    /// None for the first window, which this service draws itself.
    content: Option<Content>,
    /// Its picture (step 127): the frame, title bar and contents, made in
    /// memory of its own (`size()` pixels) when the program has drawn, and
    /// only copied when the window moves or something above it changes.
    /// Null if there was no memory for it: then it is drawn directly.
    pic: *mut u32,
    /// The picture must be made again (the program drew something new).
    stale: bool,
    /// The inside's size when the window was resized by its edges or
    /// maximized (step 139); None: the program's own size. The program's
    /// pixels show from the top left, cut or with white around them, and
    /// it is told the new size (`EVENT_RESIZE`) to draw again if it can.
    view: Option<(i32, i32)>,
    /// Where it was and how large before a double click on the title bar
    /// maximized it; a second double click puts it back.
    restore: Option<((i32, i32), Option<(i32, i32)>)>,
    /// The same, before the program asked for the whole screen
    /// (`WINDOW_FULL`, step 1665).
    before: Option<((i32, i32), Option<(i32, i32)>)>,
    /// Its widget face (step 147, the first slice of step 325): the window
    /// shown small, half size, as a pločica on the desk, with its name on
    /// a thin strip and no gadgets; the program keeps drawing. A double
    /// click (or the window's menu) makes it a window again.
    widget: bool,
    /// Iconified (step 228): an icon on the desk instead of the window;
    /// a double click on it brings the window back.
    icon: bool,
    /// Paused from its Bar button's menu (step 769): the window is frosted
    /// with a snowflake until it goes on (or its program draws again,
    /// when THAW in Neo DOS woke it).
    frozen: bool,
}

/// All windows at a glance (step 1421): the place in the Bar's order of
/// the lit picture, or -1 while the view is closed.
static OVERVIEW: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1);
/// Times the view was opened, for the boot test.
static OVERVIEWS: AtomicU64 = AtomicU64::new(0);

fn overview_open() -> bool {
    OVERVIEW.load(Ordering::Relaxed) >= 0
}

/// Columns in the view's grid for `n` windows.
fn overview_cols(n: usize) -> usize {
    match n {
        0..=1 => 1,
        2..=4 => 2,
        5..=9 => 3,
        _ => 4,
    }
}

/// Cell `k` of `n` in the view's grid: x, y, w, h (the picture and its
/// name under it), largest first in rows of up to four.
fn overview_cell(k: usize, n: usize) -> Rect {
    let cols = overview_cols(n);
    let rows = n.div_ceil(cols).max(1);
    let (top, bottom) = (desk_top() + 40, desk_h() - 41 - 12);
    let (cw, ch) = ((desk_w() - 40) / cols as i32, (bottom - top) / rows as i32);
    let (c, r) = ((k % cols) as i32, (k / cols) as i32);
    (20 + c * cw + 8, top + r * ch + 6, cw - 16, ch - 12)
}

/// Draws the view over the desk: the desk dimmed, every window small with
/// its name, the lit one framed in the look's accent.
fn draw_overview(s: &Screen, windows: &[Option<Window>]) {
    let sel = OVERVIEW.load(Ordering::Relaxed);
    if sel < 0 {
        return;
    }
    effects::shade_area(s, (0, desk_top(), desk_w(), desk_h() - 41 - desk_top()), 70);
    let head = lang::pick_one(
        "Svi prozori · klik ili Win+Enter dovodi napred, Win+Tab i Win+strelice biraju",
        "All windows · a click or Win+Enter brings one forward, Win+Tab and Win+arrows choose",
    );
    s.text(28, desk_top() + 14, head.as_str(), 1, pal().page);
    let (order, n) = tasks(windows);
    for (k, &i) in order[..n].iter().enumerate() {
        let Some(w) = windows[i] else { continue };
        let (x, y, cw, ch) = overview_cell(k, n);
        // The picture keeps the window's shape inside the cell.
        let (ww, wh) = w.size();
        let room_h = ch - 22;
        let scale_num = (cw * 1000 / ww.max(1)).min(room_h * 1000 / wh.max(1)).clamp(50, 1000);
        let (tw, th) = (ww * scale_num / 1000, wh * scale_num / 1000);
        let (tx, ty) = (x + (cw - tw) / 2, y + (room_h - th) / 2);
        s.rect(tx + 4, ty + 4, tw, th, mix(pal().wall_bottom, 0, 1, 2));
        s.rect(tx, ty, tw, th, pal().page);
        s.rect(tx, ty, tw, (TITLE_H * scale_num / 1000).max(3), pal().title);
        if w.content.is_none() {
            // The welcome window has no picture of its own: its name.
            let t = lang::pick_one("Dobrodošli", "Welcome");
            s.text(tx + 8, ty + th / 2 - 8, cut(t.as_str(), ((tw - 16) / 8).max(1) as usize), 1, pal().ink);
        }
        if let Some(c) = w.content {
            // Nearest pixel from the program's own picture.
            let (vw, vh) = w.view.unwrap_or((c.w, c.h));
            let (ox, oy) = (tx + 1, ty + (TITLE_H * scale_num / 1000).max(3));
            let (pw, ph) = ((vw * scale_num / 1000).min(tw - 2), (vh * scale_num / 1000).min(th - (oy - ty) - 1));
            for row in 0..ph.max(0) {
                let sy = row * 1000 / scale_num;
                if sy >= c.h.min(c.cap_h) {
                    break;
                }
                for col in 0..pw.max(0) {
                    let sx = col * 1000 / scale_num;
                    if sx >= c.w.min(c.stride) {
                        break;
                    }
                    // Inside the shared block, whose size was checked.
                    let px = unsafe { c.pixels.add((sy * c.stride + sx) as usize).read_volatile() };
                    s.put(ox + col, oy + row, px & 0xFF_FFFF);
                }
            }
        }
        let lit = k as i32 == sel;
        for t in 0..if lit { 3 } else { 1 } {
            s.frame(tx - t, ty - t, tw + 2 * t, th + 2 * t, if lit { pal().accent } else { pal().line });
        }
        let name = lang::pick_joined(task_name(&w));
        let shown = cut(name.as_str(), (cw / 8).max(1) as usize);
        let nx = x + (cw - neo_gfx::text_width(shown, 1)) / 2;
        // The name right under its picture.
        let ny = (ty + th + 6).min(y + ch - 18);
        if lit {
            s.rect(nx - 4, ny - 1, neo_gfx::text_width(shown, 1) + 8, 18, pal().accent);
        }
        s.text(nx, ny, shown, 1, pal().page);
    }
}

/// Snap steps and layouts done (step 1420), for the boot test.
static SNAPS: AtomicU64 = AtomicU64::new(0);

/// Where Win+arrow `k` takes window `w` (step 1420): from a half, Up and
/// Down give its quarter; from a quarter, Down or Up gives the half
/// again; Up on a free window fills the desk, Down puts it back.
fn snap_side(w: Window, k: u8) -> u64 {
    let now = if w.restore.is_some() { snapped_side(&w) } else { 0 };
    match (k, now) {
        (0x13, 6) => 5,
        (0x13, 8) => 7,
        (0x14, 5) => 6,
        (0x14, 7) => 8,
        (0x13, _) => 1,
        (0x14, _) => 2,
        (0x11, 1) => 5,
        (0x11, 2) => 6,
        (0x11, 7) => 1,
        (0x11, 8) => 2,
        (0x12, 1) => 7,
        (0x12, 2) => 8,
        (0x12, 5) => 1,
        (0x12, 6) => 2,
        (0x11, _) => 3,
        _ => 4,
    }
}

/// Which snap place window `w` sits in now (1, 2, 3, 5 to 8), or 0.
fn snapped_side(w: &Window) -> u64 {
    let (ww, wh) = w.size();
    for side in [1, 2, 3, 5, 6, 7, 8] {
        if let Some((x, y, rw, rh)) = effects::snap_rect(side, (desk_w(), desk_h(), desk_top())) {
            if w.at == (x, y) && (ww - (rw - 8 + 2)).abs() <= 4 && (wh - (rh - 10)).abs() <= 4 + TITLE_H {
                return side;
            }
        }
    }
    0
}

/// Looks changed in the chooser (step 438), for the test's count.
static LIFTS: AtomicU64 = AtomicU64::new(0);
/// The widget face's strip and its smallest width (step 147).
const WIDGET_BAR: i32 = 18;
const WIDGET_MIN_W: i32 = 96;
/// Windows turned into widgets (step 147), for the test's count.
static WIDGETS: AtomicU64 = AtomicU64::new(0);

/// Window pictures made (step 127), and how often windows moved; the
/// exit code carries both, so the kernel's test can see that moving a
/// window never made its picture again.
static PICTURES: AtomicU64 = AtomicU64::new(0);
static MOVES: AtomicU64 = AtomicU64::new(0);
/// Windows resized or maximized (step 139).
static RESIZES: AtomicU64 = AtomicU64::new(0);
/// How close to the right or bottom edge a press resizes (step 139).
const EDGE: i32 = 6;
/// The smallest inside a window is resized to.
const MIN_W: i32 = 120;
const MIN_H: i32 = 40;
/// Two presses on a title bar this many clock ticks apart (10 ms each)
/// are a double click. The clock, not the turns of the loop: on a real PC
/// a turn can be much shorter or longer (the owner's report, 2.12.2026).
const DOUBLE_CLICK_TICKS: u32 = 50;
/// Neo DOS's HANDS (steps 1505 and 1506), packed: the double click in
/// milliseconds, the pointer's speed << 16, left hand << 24, mouse keys
/// Step 1530: 0 full, 1 saving, 2 exact.
static MUSIC_QUALITY: AtomicU64 = AtomicU64::new(0);
/// Step 1752: the face, density, start and workspace of the Sound Box.
static SOUND_BOX: AtomicU64 = AtomicU64::new(2 | 1 << 4);
/// << 25.
static HANDS: AtomicU64 = AtomicU64::new(500 | 5 << 16);
/// How far apart the two clicks may be, in ticks.
fn double_ticks() -> u32 {
    match (HANDS.load(Ordering::Relaxed) & 0xFFFF) as u32 / 10 {
        0 => DOUBLE_CLICK_TICKS,
        t => t,
    }
}

/// The clock in ticks (100 a second).
fn ticks() -> u32 {
    neo_rt::stats().map(|s| s.ticks as u32).unwrap_or(0)
}

/// Memory for a `w` x `h` picture, or null.
fn picture_memory(w: i32, h: i32) -> *mut u32 {
    let pages = ((w * h * 4) as u64).div_ceil(4096);
    let Ok(handle) = neo_rt::share(pages) else { return core::ptr::null_mut() };
    let at = neo_rt::map_device(handle).map_or(core::ptr::null_mut(), |p| p as *mut u32);
    // The mapping keeps the memory.
    let _ = neo_rt::close(handle);
    at
}

impl Window {
    fn size(&self) -> (i32, i32) {
        match self.content {
            None => (WIN_W, WIN_H),
            Some(c) => {
                let (w, h) = self.view.unwrap_or((c.w, c.h));
                (w + 2, h + TITLE_H + 2)
            }
        }
    }

    /// The size it takes on the desk: `size()`, or the widget face's.
    fn shown(&self) -> (i32, i32) {
        match self.content {
            Some(_) if self.widget => {
                let (w, h) = self.size();
                (((w - 2) / 2 + 2).max(WIDGET_MIN_W), (h - TITLE_H - 2) / 2 + WIDGET_BAR + 2)
            }
            _ => self.size(),
        }
    }

    /// The window with its shadow.
    fn area(&self) -> Rect {
        let (w, h) = self.shown();
        // Room for the deepest shadow (E13 with Full reaches 8 pixels).
        (self.at.0, self.at.1, w + 9, h + 9)
    }

    /// The widget face (step 147): a thin strip with the name, then the
    /// window's picture at half size.
    fn draw_widget(&self, s: &Screen) {
        let (x, y) = self.at;
        let (tw, th) = self.shown();
        s.rect(x + 4, y + 5, tw, th, mix(pal().wall_bottom, 0, 1, 2));
        s.rect(x, y, tw, th, pal().page);
        s.rect(x + 1, y + 1, tw - 2, WIDGET_BAR, pal().title);
        let name = title_words(&self.title);
        s.text(x + 6, y + 2, lang::pick_joined(name).as_str(), 1, pal().ink);
        s.frame(x, y, tw, th, pal().line);
        let (ww, wh) = self.size();
        if self.pic.is_null() || self.stale {
            return;
        }
        // The contents start one pixel in and a title bar down in the
        // picture, which holds ww x wh pixels.
        let to = (x + 1, y + 1 + WIDGET_BAR, tw - 2, th - WIDGET_BAR - 2);
        unsafe {
            s.blit_scaled(to, self.pic.add((TITLE_H + 1) as usize * ww as usize + 1), ww - 2, wh - TITLE_H - 2, ww)
        };
    }

    /// Makes the window's picture again, if it is stale.
    fn refresh(&mut self) {
        if !self.stale || self.pic.is_null() {
            return;
        }
        let (w, h) = self.size();
        // The picture holds w x h pixels (picture_memory).
        let c = unsafe { Screen::new(self.pic, w, h) };
        self.paint(&c, (0, 0));
        self.stale = false;
        PICTURES.fetch_add(1, Ordering::Relaxed);
    }

    /// Draws the window: its shadow, then its picture (or, without one,
    /// the window itself).
    fn draw(&self, s: &Screen) {
        if self.widget && self.content.is_some() {
            return self.draw_widget(s);
        }
        let (x, y) = self.at;
        let (w, h) = self.size();
        // Rounded corners (E14): what is under the corners is kept and put
        // back over the window, then the arc's edge is drawn.
        let round = effects::rounds(square_look());
        if round && effects::alpha_shadows() {
            // Round 44 (E13): the shadow darkens what is under it, a thin L
            // right of and under the window.
            effects::soft_shadow(s, (x, y, w, h));
        } else if round {
            // The soft shadow (step 696): four bands, darkest under the
            // window, fading outward; no pixel is read back, so it costs
            // the same as the hard one (the Off profile keeps it).
            for k in 0..4 {
                s.rect(x + 2 + k, y + 3 + k, w + 4 - 2 * k, h + 5 - 2 * k, mix(pal().wall_bottom, 0, k + 1, 8));
            }
        } else {
            // Square looks (ICE, Grey) keep the classic hard shadow.
            s.rect(x + 6, y + 8, w, h, mix(pal().wall_bottom, 0, 1, 2));
        }
        let mut under = [0u32; effects::CORNER_PIXELS];
        if round {
            effects::corner_cut((x, y, w, h), |n, px, py| under[n] = s.get(px, py));
        }
        if self.pic.is_null() || self.stale {
            self.paint(s, self.at);
        } else {
            // The picture holds w x h pixels.
            unsafe { s.blit(x, y, self.pic, w, h, w) };
        }
        if self.frozen && self.content.is_some() {
            frost(s, (x + 1, y + TITLE_H + 1, w - 2, h - TITLE_H - 2));
        }
        if round {
            effects::corner_cut((x, y, w, h), |n, px, py| s.put(px, py, under[n]));
            effects::corner_edge(s, (x, y, w, h), pal().line);
            effects::inner_edge(s, (x, y, w, h), mix(pal().page, 0x00FF_FFFF, 1, 2), mix(pal().line, 0, 1, 3));
        }
    }

    /// Paints frame and contents with the top left corner at `(x, y)`.
    fn paint(&self, s: &Screen, (x, y): (i32, i32)) {
        let Some(c) = self.content else {
            return welcome(s, (x, y));
        };
        let (w, wh) = self.size();
        FRAME_TRUST.store(1, Ordering::Relaxed);
        frame(s, (x, y), (w, wh), title_words(&self.title));
        // Only rows and columns inside the clip are copied.
        let (cx0, cy0, cx1, cy1) = s.clip();
        let (ox, oy) = (x + 1, y + TITLE_H + 1);
        let (vw, vh) = self.view.unwrap_or((c.w, c.h));
        // Larger than the program drew (step 139): white around its pixels.
        if vw > c.w {
            s.rect(ox + c.w, oy, vw - c.w, vh, pal().page);
        }
        if vh > c.h {
            s.rect(ox, oy + c.h, c.w.min(vw), vh - c.h, pal().page);
        }
        for row in (cy0 - oy).max(0)..(cy1 - oy).min(c.h.min(vh)) {
            for col in (cx0 - ox).max(0)..(cx1 - ox).min(c.w.min(vw)) {
                // Inside the shared block, whose size was checked.
                let px = unsafe { c.pixels.add((row * c.stride + col) as usize).read_volatile() };
                s.put(ox + col, oy + row, px & 0xFF_FFFF);
            }
        }
        if !self.widget {
            gear_tab(s, (x, y), (w, wh));
        }
    }
}

/// Step 992: the Settings corner, a small gear tab at the bottom right,
/// left of the resize corner; a click opens the program's own settings in
/// place (PREFS HERE). Inspired by: the Puma Phone's settings corner
/// (2010), AmigaOS Prefs (1985).
fn gear_at((x, y): (i32, i32), (w, wh): (i32, i32)) -> Rect {
    (x + w - 34, y + wh - 17, 18, 14)
}
fn gear_tab(s: &Screen, at: (i32, i32), size: (i32, i32)) {
    let (gx, gy, gw, gh) = gear_at(at, size);
    s.rect(gx, gy, gw, gh, pal().window);
    s.frame(gx, gy, gw, gh, pal().line);
    let (cx, cy) = (gx + gw / 2, gy + gh / 2);
    for (dx, dy) in [(-4, 0), (4, 0), (0, -4), (0, 4), (-3, -3), (3, 3), (-3, 3), (3, -3)] {
        s.rect(cx + dx - 1, cy + dy - 1, 2, 2, pal().muted);
    }
    s.disc(cx, cy, 3, pal().muted);
    s.disc(cx, cy, 1, pal().window);
}

/// The smallest rectangle around both.
fn union(a: Rect, b: Rect) -> Rect {
    let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
    let (x1, y1) = ((a.0 + a.2).max(b.0 + b.2), (a.1 + a.3).max(b.1 + b.3));
    (x0, y0, x1 - x0, y1 - y0)
}

/// Draws everything inside `area`, back to front: wallpaper, the Clock
/// tile, the windows (first to last), a window sliding to or from the Bar,
/// then the Bar and Dijana, which stay on top; over all of it a program's
/// screen, from where it has been pulled down to (step 128).
/// The Time Traveller's picture (step 365): set by TIMETRIP_SHOW, drawn
/// by `timetrip_show` while its time runs.
static TIMETRIP_KIND: AtomicU64 = AtomicU64::new(0);
static TIMETRIP_FROM: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
/// How long the picture runs: two and a half seconds.
const TIMETRIP_TICKS: u32 = 250;
fn timetrip_at() -> Rect {
    (0, desk_top() + 70, desk_w(), 64)
}
/// Where in its run the picture is, 0 to 1000, while it runs.
fn timetrip_phase() -> Option<i32> {
    if TIMETRIP_KIND.load(Ordering::Relaxed) == 0 {
        return None;
    }
    let t = ticks().wrapping_sub(TIMETRIP_FROM.load(Ordering::Relaxed));
    (t < TIMETRIP_TICKS).then(|| (t * 1000 / TIMETRIP_TICKS) as i32)
}
/// The Time Traveller's picture (step 365, docs/BACKUP.md): on a backup
/// the drawn car drives forward from left to right; on a restore the
/// Victorian machine travels back from right to left, its brass wheel
/// turning. A strip across the desk, two and a half seconds, then gone;
/// with *Reduced motion* the picture stands still in the middle.
/// Inspired by: the time machine of H. G. Wells (1895) and its film
/// (George Pal, 1960), and the car-shaped time machine of the cinema
/// (1985); drawn our own way.
fn timetrip_show(s: &Screen) {
    let Some(phase) = timetrip_phase() else { return };
    let kind = TIMETRIP_KIND.load(Ordering::Relaxed);
    let (x0, y0, w, h) = timetrip_at();
    s.rect(x0, y0, w, h, mix(pal().page, pal().wall_bottom, 1, 6));
    s.rect(x0, y0, w, 1, pal().line);
    s.rect(x0, y0 + h - 1, w, 1, pal().line);
    let still = effects::reduced_bit() != 0;
    let travel = if still { 500 } else { phase };
    let (sr, en) = if kind == 1 {
        ("Vremeplov: kopija ide napred", "Time Traveller: the backup drives forward")
    } else {
        ("Vremeplov: vraćanje putuje nazad", "Time Traveller: the restore travels back")
    };
    lang::draw(s, x0 + 12, y0 + 6, (sr, en), pal().ink, pal().muted);
    let road = y0 + h - 10;
    s.rect(x0, road, w, 2, pal().muted);
    if kind == 1 {
        // The car: a low body, a cabin, two wheels, a headlight, speed lines.
        let cx = x0 - 90 + (w + 180) * travel / 1000;
        let body = 0xB22222;
        s.rect(cx, road - 22, 80, 14, body);
        s.rect(cx + 18, road - 34, 38, 13, body);
        s.rect(cx + 24, road - 31, 12, 8, 0xCFE8EA);
        s.rect(cx + 40, road - 31, 12, 8, 0xCFE8EA);
        s.rect(cx + 76, road - 19, 4, 4, 0xFFE066);
        for wx in [cx + 16, cx + 62] {
            s.disc(wx, road - 7, 7, 0x202020);
            s.disc(wx, road - 7, 3, 0xB0B0B0);
        }
        if !still {
            for k in 0..3 {
                s.rect(cx - 30 - 10 * k, road - 26 + 8 * k, 22, 2, pal().muted);
            }
        }
    } else {
        // The machine: a brass wheel with turning spokes, a red seat, rods.
        let cx = x0 + w + 60 - (w + 120) * travel / 1000;
        let brass = 0xC9A227;
        s.ring(cx, road - 22, 20, brass);
        s.ring(cx, road - 22, 19, brass);
        let turn = phase * 2;
        for k in 0..6 {
            let deg = turn + 60 * k;
            let (dx, dy) = (sin1000(deg + 90) * 18 / 1000, sin1000(deg) * 18 / 1000);
            s.line(cx, road - 22, cx + dx, road - 22 + dy, 1, brass);
        }
        s.rect(cx + 18, road - 30, 28, 8, 0x8B1A1A);
        s.rect(cx + 22, road - 44, 4, 14, brass);
        s.rect(cx + 40, road - 22, 4, 20, brass);
        s.rect(cx + 6, road - 3, 40, 3, brass);
        if !still {
            for k in 0..3 {
                s.rect(cx + 56 + 10 * k, road - 30 + 8 * k, 22, 2, pal().muted);
            }
        }
    }
}

/// The reader line (step 156, `ACCESS READER ON`): the name and kind of
/// what is under the pointer, large, at the top of the desk: *Button:
/// Close*, *Window: Neo DOS*, *Bar: the clock, 12:30*. The first piece of
/// the screen reader: the same names go to speech (`SPEAK`, step 276) and
/// to AT-SPI2 for Orca when those come.
/// Inspired by: Orca (GNOME, 2006), Narrator (Windows 2000), VoiceOver
/// (Mac OS X 10.4, 2005), and the Amiga's `SAY` (1985).
static READER_ON: AtomicBool = AtomicBool::new(false);
static mut READER_TEXT: ([u8; 120], usize) = ([0; 120], 0);
/// The size of window titles and the reader line (step 157, `ACCESS TEXT
/// 1|2|3`), apart from the scale of the whole interface (step 155).
static TEXT_SIZE: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(1);
fn text_size() -> i32 {
    TEXT_SIZE.load(Ordering::Relaxed).clamp(1, 3)
}
fn reader_text() -> &'static str {
    // Only the display service's one thread uses it.
    let t = unsafe { &*core::ptr::addr_of!(READER_TEXT) };
    core::str::from_utf8(&t.0[..t.1]).unwrap_or("")
}
/// Puts a new text on the reader line; true when it changed.
fn set_reader(text: &str) -> bool {
    let t = unsafe { &mut *core::ptr::addr_of_mut!(READER_TEXT) };
    let mut n = text.len().min(t.0.len());
    while !text.is_char_boundary(n) {
        n -= 1;
    }
    if &t.0[..t.1] == &text.as_bytes()[..n] {
        return false;
    }
    t.0[..n].copy_from_slice(&text.as_bytes()[..n]);
    t.1 = n;
    true
}
fn reader_at() -> Rect {
    let k = text_size().max(2);
    (16, desk_top() + 6, desk_w() - 32, 16 * k + 12)
}
fn reader_line(s: &Screen) {
    if !READER_ON.load(Ordering::Relaxed) || reader_text().is_empty() {
        return;
    }
    let (x, y, w, h) = reader_at();
    let k = text_size().max(2);
    let room = ((w - 24) / (8 * k)).max(1) as usize;
    s.rect(x, y, w, h, pal().ink);
    s.frame(x, y, w, h, pal().accent);
    s.text(x + 12, y + 6, cut(reader_text(), room), k, pal().page);
}

fn repaint(s: &Screen, area: Rect, desk: &Desk, now: (i32, i32, i32), dog: &Dijana, calc: &Calc) {
    let windows = &desk.windows;
    s.set_clip(area);
    draw(s);
    clock(s, now);
    meter(s);
    calc.draw(s);
    draw_icons(s, windows, desk.last_icon.map(|l| l.0));
    draw_desk_things(s, desk.last_thing.map(|l| l.0));
    let front = windows.iter().flatten().rev().find(|w| !w.hidden && !desk.is_screen(w) && !w.icon).map(|w| w.at);
    for w in windows.iter().flatten().filter(|w| !w.hidden && !desk.is_screen(w)) {
        w.draw(s);
        let ((x, y), (ww, wh)) = (w.at, w.shown());
        // Round 44: the Neo DOS window as a Galaksija screen (E33), and
        // the windows behind dimmed with Full (E9).
        if effects::crt() && !w.widget && w.title.starts_with(b"Neo DOS") {
            effects::crt_lines(s, (x + 1, y + TITLE_H + 1, ww - 2, wh - TITLE_H - 2));
        }
        if effects::dim_inactive() && !w.icon && Some(w.at) != front {
            effects::shade_area(s, (x, y, ww, wh), 225);
        }
    }
    // The focus ring (step 151): three pixels of the look's accent just
    // inside the front window's edge, so the keyboard's place is plain.
    if FOCUS_RING.load(Ordering::Relaxed) {
        if let Some(w) = windows.iter().flatten().rev().find(|w| !w.hidden && !desk.is_screen(w) && !w.icon) {
            let ((x, y), (ww, wh)) = (w.at, w.shown());
            for k in 0..3 {
                s.frame(x + k, y + k, ww - 2 * k, wh - 2 * k, pal().accent);
            }
        }
    }
    if let Some(sl) = desk.slide {
        if let Some(w) = windows.iter().flatten().find(|w| w.seq == sl.seq) {
            sl.draw(s, w);
        }
    }
    if let Some((r, f)) = desk.vanish {
        // Two outlines, the second a step further in.
        for k in [f, f + 1] {
            let (x, y, w, h) = vanish_at(r, k);
            s.frame(x, y, w, h, pal().accent);
        }
    }
    draw_overview(s, windows);
    bar(s, now, windows);
    srbija::guest(s, desk_w(), desk_h());
    dog.draw(s);
    prefs_window(s);
    menu_bar(s, windows);
    status_strip(s);
    menu(s);
    ctx_menu(s);
    quick_menu(s);
    pages_strip(s);
    // Step 1236: the picture just taken, small, before anything covers it.
    thumb::capture(s, desk_w(), desk_h());
    if !LOCK_ON.load(Ordering::Relaxed) {
        note_toast(s);
        award_card(s);
        thumb::draw(s, desk_w(), desk_h());
    }
    reset_ask(s);
    reader_line(s);
    timetrip_show(s);
    // Eye candy over the desk (step 428): snap preview, ripple, finder
    // rings, the Boing ball.
    effects::overlay(s, (desk_w(), desk_h(), desk_top()), pal().accent, pal().ink);
    // Коло, the screen saver of Ја волим Србију (step 595), over all.
    srbija::kolo(s, desk_w(), desk_h());
    // Step 283: the screen saver of the other looks; step 313: Concert.
    savers::concert(s, desk_w(), desk_h());
    savers::draw(s, desk_w(), desk_h(), (now.0, now.1));
    if let Some(sc) = desk.screen {
        if let Some(w) = windows.iter().flatten().find(|w| w.seq == sc.seq) {
            let (x0, y0, x1, y1) = s.clip();
            // Only the rows the screen covers.
            if sc.y < y1 {
                s.set_clip((x0, y0.max(sc.y), x1 - x0, y1 - y0.max(sc.y)));
                draw_screen(s, sc.y, w);
            }
        }
    }
    goodbye(s);
    lock_screen(s, now);
    // Step 1508: over everything, the lock screen and full screens too.
    osk::draw(s);
    s.set_clip(full_at());
}

/// A program's screen (step 128): a window made a screen of its own, as a
/// program on the Amiga opened its own screen. It fills the desk under a
/// title bar of its own; its contents are scaled up by a whole number
/// (nearest pixel, no blur) and stand in the middle on black, so a small
/// program, or an old one made for 640 x 400, looks like its own screen.
/// Pulling the title bar down shows the desk above it; let go and it stays
/// there. Inspired by: AmigaOS screens (Amiga, 1985).
#[derive(Clone, Copy)]
struct ProgramScreen {
    /// Which window (its `seq`).
    seq: u32,
    /// Where its title bar's top is: 0 in front, `desk_h()` behind the desk.
    y: i32,
    /// Held by its title bar: where the pointer took it, from the top.
    grab: Option<i32>,
    /// Sliding to the front or behind the desk (E23): from, to, frame.
    glide: Option<(i32, i32, i32)>,
}

/// Frames the screen takes to slide to the desk or back (E23), in Calm.
const SCREEN_FRAMES: i32 = 10;

/// A screen's contents: the part of its window's picture inside the
/// frame, and where it goes on the screen at `y`.
fn screen_layout(y: i32, w: &Window) -> (Rect, i32, i32) {
    let (ww, wh) = w.size();
    let (cw, ch) = (ww - 2, wh - TITLE_H - 2);
    let k = ((desk_w() / cw.max(1)).min((desk_h() - TITLE_H) / ch.max(1))).max(1);
    let (dw, dh) = (cw * k, ch * k);
    ((((desk_w() - dw) / 2), y + TITLE_H + (desk_h() - TITLE_H - dh) / 2, dw, dh), cw, ch)
}

fn draw_screen(s: &Screen, y: i32, w: &Window) {
    if w.before.is_some() {
        // Writing and slides (steps 1665 and 1690) want a quiet row.
        s.rect(0, y, desk_w(), TITLE_H, 0x202024);
        s.text(10, y + 6, task_name(w), 1, 0x9A9AA0);
    } else {
        s.rect(0, y, desk_w(), TITLE_H, pal().title);
        s.rect(0, y + TITLE_H - 1, desk_w(), 1, pal().line);
        s.text(10, y + 6, task_name(w), 1, pal().title_ink);
        let hint = if pal().title != pal().window { pal().title_ink } else { pal().muted };
        s.text(10 + 8 * 12, y + 6, "· povuci dole · pull down", 1, hint);
    }
    screen_box(s, (desk_w() - 40, y + 14));
    depth_box(s, (desk_w() - 16, y + 14));
    s.rect(0, y + TITLE_H, desk_w(), desk_h() - y - TITLE_H, 0x000000);
    let (to, cw, ch) = screen_layout(y, w);
    let (ww, _) = w.size();
    if w.pic.is_null() {
        return;
    }
    // The contents start one pixel in and a title bar down in the picture,
    // which holds ww x wh pixels.
    unsafe { s.blit_scaled(to, w.pic.add((TITLE_H + 1) as usize * ww as usize + 1), cw, ch, ww) };
}

/// A window sliding into its button on the Bar as it is minimized, or out
/// of it as it comes back (step 129): its picture, made smaller, moves
/// along the way in a few frames. Inspired by: the minimize animation of
/// Windows 95 (PC, 1995) and the Mac OS X Dock (2001).
#[derive(Clone, Copy)]
struct Slide {
    seq: u32,
    /// The window's place and its button's.
    window: Rect,
    button: Rect,
    /// Frames done, of `SLIDE_FRAMES`.
    frame: i32,
    /// Into the Bar (minimizing), or out of it.
    into: bool,
}
const SLIDE_FRAMES: i32 = 8;

/// A closed window's outline shrinking to its middle (the owner's report,
/// 30.11.2026): frames done of `VANISH_FRAMES`, about 20 ms each, and
/// where the window was. Inspired by: the zoom rectangles of the Finder
/// (Macintosh, 1984).
const VANISH_FRAMES: i32 = 6;
fn vanish_at((x, y, w, h): Rect, frame: i32) -> Rect {
    let (dw, dh) = (w * frame / (VANISH_FRAMES + 1), h * frame / (VANISH_FRAMES + 1));
    (x + dw / 2, y + dh / 2, (w - dw).max(2), (h - dh).max(2))
}

impl Slide {
    /// Where the picture is now.
    fn at(&self) -> Rect {
        // Eased (step 425): quick at the start, soft at the end; the
        // number of frames follows the effects profile.
        let n = effects::frames(SLIDE_FRAMES);
        let done = effects::ease(self.frame.min(n), n);
        let t = if self.into { done } else { 1000 - done };
        let l = |a: i32, b: i32| a + (b - a) * t / 1000;
        let (a, b) = (self.window, self.button);
        (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2).max(1), l(a.3, b.3).max(1))
    }

    fn draw(&self, s: &Screen, w: &Window) {
        let (ww, wh) = w.size();
        if w.pic.is_null() {
            let (x, y, dw, dh) = self.at();
            return s.frame(x, y, dw, dh, pal().accent);
        }
        // The picture holds ww x wh pixels.
        unsafe { s.blit_scaled(self.at(), w.pic, ww, wh, ww) };
    }
}

/// Window `i`'s button on the Bar.
fn task_button(windows: &[Option<Window>], i: usize) -> Rect {
    let (order, n) = tasks(windows);
    let k = order[..n].iter().position(|&j| j == i).unwrap_or(0) as i32;
    (TASK_X + k * TASK_STEP, task_y_at(), TASK_W, TASK_H)
}

/// Where each tile was moved to by the mouse, from its own place (x, y):
/// 0 Clock, 1 Meter, 2 Calculator, 3 Gramophone. A tile is moved by its
/// title strip, as a window (the owner's test, 3.12.2026).
static TILE_OFF: [core::sync::atomic::AtomicI32; 8] = [const { core::sync::atomic::AtomicI32::new(0) }; 8];
fn tile_off(i: usize) -> (i32, i32) {
    (TILE_OFF[2 * i].load(Ordering::Relaxed), TILE_OFF[2 * i + 1].load(Ordering::Relaxed))
}
/// A tile's place and size, if it is on the desk.
fn tile_at(i: usize) -> Option<Rect> {
    match i {
        0 => Some((tx_at(), ty_at(), TW, TH)),
        1 => Some(meter_at()),
        2 => Some(calc_at()),
        3 => roots::SHOWN.load(Ordering::Relaxed).then(roots::at),
        _ => None,
    }
}
/// A tile with its shadow, to draw again.
fn tile_area(i: usize) -> Rect {
    tile_at(i).map_or((0, 0, 0, 0), |(x, y, w, h)| (x, y, w + 6, h + 8))
}
/// The tile whose title strip is at a point, front first.
fn tile_title_at((px, py): (i32, i32)) -> Option<usize> {
    (0..4).rev().find(|&i| tile_at(i).is_some_and(|(x, y, w, _)| (x..x + w).contains(&px) && (y..y + 24).contains(&py)))
}
/// Moves tile `i` to `off` from its own place, kept on the desk; returns
/// the area to draw again.
fn move_tile(i: usize, off: (i32, i32)) -> Option<Rect> {
    let before = tile_area(i);
    let (x, y, w, h) = tile_at(i)?;
    let (ox, oy) = tile_off(i);
    let (bx, by) = (x - ox, y - oy);
    let nx = (bx + off.0).clamp(0, desk_w() - w) - bx;
    let ny = (by + off.1).clamp(0, desk_h() - 41 - h) - by;
    TILE_OFF[2 * i].store(nx, Ordering::Relaxed);
    TILE_OFF[2 * i + 1].store(ny, Ordering::Relaxed);
    Some(union(before, tile_area(i)))
}

/// The wallpaper's picture, desk_w() x desk_h() pixels, made again when
/// the look or the Roots backdrop changes (`paint_wall`) and then only
/// copied: the Roots backdrops are drawn pixel by pixel (step 382).
static WALL: AtomicPtr<u32> = AtomicPtr::new(core::ptr::null_mut());

/// A picture of the person's own on the desk (step 1563, `DESKPIC`), as
/// large as the desk; null until there is one.
static OWN: AtomicPtr<u32> = AtomicPtr::new(core::ptr::null_mut());
/// 0 none, 1 it fills the desk (its edges may be cut), 2 whole.
static OWN_ON: AtomicU64 = AtomicU64::new(0);
/// The time on the Bar in twelve hours (`CLOCK 12`).
static HOURS12: AtomicBool = AtomicBool::new(false);

/// Takes the `w` x `h` pixels in `handle` as the desk's picture. The
/// desk keeps its own copy, already as large as it is.
fn own_picture(handle: neo_rt::Handle, (w, h): (i32, i32), whole: bool) {
    // How much there is: what a first mapping gives back.
    let pages = neo_rt::map_device(handle).and_then(|p| neo_rt::unmap(p)).unwrap_or(0);
    let from = neo_rt::map_device(handle);
    let _ = neo_rt::close(handle);
    let Ok(from) = from else { return };
    if OWN.load(Ordering::Relaxed).is_null() {
        OWN.store(picture_memory(desk_w(), desk_h()), Ordering::Relaxed);
    }
    let to = OWN.load(Ordering::Relaxed);
    let sized = (1..=8192).contains(&w) && (1..=8192).contains(&h);
    if !to.is_null() && sized && pages * 4096 >= w as u64 * h as u64 * 4 {
        let (dw, dh) = (desk_w() as i64, desk_h() as i64);
        let (sw, sh) = (w as i64, h as i64);
        // The picture's step a desk pixel, in 65536ths, one for both ways.
        let (sx, sy) = ((sw << 16) / dw, (sh << 16) / dh);
        let step = if whole { sx.max(sy) } else { sx.min(sy) };
        let (x0, y0) = (((sw << 16) - dw * step) / 2, ((sh << 16) - dh * step) / 2);
        let edge = 0x0010_1010;
        for y in 0..dh {
            let fy = y0 + y * step;
            for x in 0..dw {
                let fx = x0 + x * step;
                let c = if fx < 0 || fy < 0 || fx >= sw << 16 || fy >= sh << 16 {
                    edge
                } else {
                    // Between four pixels, so that a small one is smooth.
                    let (ix, iy) = (fx >> 16, fy >> 16);
                    let (jx, jy) = ((ix + 1).min(sw - 1), (iy + 1).min(sh - 1));
                    let (px, py) = ((fx >> 8 & 255) as u32, (fy >> 8 & 255) as u32);
                    // Safe: 0 <= ix, jx < w and 0 <= iy, jy < h.
                    let at = |x: i64, y: i64| unsafe { (from as *const u32).add((y * sw + x) as usize).read() };
                    let two = |a: u32, b: u32, t: u32| {
                        let odd = ((a & 0xFF00FF) * (256 - t) + (b & 0xFF00FF) * t) >> 8 & 0xFF00FF;
                        let even = ((a >> 8 & 0xFF) * (256 - t) + (b >> 8 & 0xFF) * t) & 0xFF00;
                        odd | even
                    };
                    two(two(at(ix, iy), at(jx, iy), px), two(at(ix, jy), at(jx, jy), px), py)
                };
                // Safe: OWN holds dw x dh pixels.
                unsafe { to.add((y * dw + x) as usize).write(c) };
            }
        }
        OWN_ON.store(1 + whole as u64, Ordering::Relaxed);
    }
    let _ = neo_rt::unmap(from);
}

/// The wallpaper of the look now on the desk: a vertical gradient, or in
/// the Roots look the backdrop chosen (Roots, Vinyl, Sound system).
fn wallpaper(s: &Screen) {
    let own = OWN.load(Ordering::Relaxed);
    if OWN_ON.load(Ordering::Relaxed) != 0 && !own.is_null() && contrast_mode() == 0 {
        // Safe: OWN holds desk_w() x desk_h() pixels. The contrast looks
        // stay plain, so that what stands on the desk is read easily.
        unsafe { s.blit(0, 0, own, desk_w(), desk_h(), desk_w()) };
        return;
    }
    if roots::on() {
        roots::backdrop(s);
    } else if srbija::on() {
        srbija::backdrop(s);
    } else if pal().wall_pattern == 1 || (ice() && ICE_STIPPLE.load(Ordering::Relaxed)) {
        // A one-pixel stipple of two colours (GEOS, step 307; the ICE
        // stipple Q3, step 267): the eye mixes them, as on the C64 and QL.
        let (a, b) = if ice() {
            (pal().wall_top, mix(pal().wall_top, pal().line, 1, 3))
        } else {
            (pal().wall_top, pal().wall_bottom)
        };
        for y in 0..desk_h() {
            for x in 0..desk_w() {
                s.put(x, y, if (x + y) % 2 == 0 { a } else { b });
            }
        }
    } else if pal().wall_pattern == 2 {
        spectrum_wall(s, SPECTRUM_LOADING.load(Ordering::Relaxed));
    } else if pal().wall_pattern == 3 {
        // Workbench (step 305): grey with a quiet two-pixel weave.
        s.rect(0, 0, desk_w(), desk_h(), pal().wall_top);
        for y in (0..desk_h()).step_by(4) {
            for x in (((y / 4) % 2) * 2..desk_w()).step_by(4) {
                s.put(x, y, pal().wall_bottom);
            }
        }
    } else if pal().wall_pattern == 4 {
        lilac_floor(s);
    } else if pal().wall_pattern == 6 {
        // Candy (step 1408): the rose to pistachio gradient with soft
        // pinstripes, a lighter line every fourth row.
        for y in 0..desk_h() {
            let c = page_tint(mix(pal().wall_top, pal().wall_bottom, y, desk_h()));
            s.rect(0, y, desk_w(), 1, if y % 4 == 0 { mix(c, 0xFFFFFF, 1, 3) } else { c });
        }
    } else if pal().wall_pattern == 8 {
        // Kids Soft (step 1410): sky to meadow with big soft bubbles in
        // the same places every time.
        for y in 0..desk_h() {
            s.rect(0, y, desk_w(), 1, mix(pal().wall_top, pal().wall_bottom, y, desk_h()));
        }
        for k in 0..18i32 {
            let bx = (k * 211 + 37) % desk_w().max(1);
            let by = (k * 137 + 61) % (desk_h() - 60).max(1);
            let r = 18 + (k * 29) % 40;
            let c = mix(wall_at(by), 0xFFFFFF, 1, 3);
            s.disc(bx, by, r, c);
        }
    } else if pal().wall_pattern == 7 {
        neon_wall(s);
    } else if pal().wall_pattern == 5 {
        // Turbo Black 8-bit (step 377): black with a dark red grid.
        s.rect(0, 0, desk_w(), desk_h(), pal().wall_top);
        for y in (0..desk_h()).step_by(16) {
            s.rect(0, y, desk_w(), 1, 0x400000);
        }
        for x in (0..desk_w()).step_by(16) {
            s.rect(x, 0, 1, desk_h(), 0x400000);
        }
    } else {
        for y in 0..desk_h() {
            s.rect(0, y, desk_w(), 1, page_tint(mix(pal().wall_top, pal().wall_bottom, y, desk_h())));
        }
    }
}

/// Night Neon's desk (step 1409): a dark violet sky and a row of houses
/// along the bottom with their roofs and signs outlined in neon, as a
/// street of old Belgrade signs at night. The same picture every time
/// (no chance in it), so it is drawn once and only copied.
fn neon_wall(s: &Screen) {
    let (w, h) = (desk_w(), desk_h());
    for y in 0..h {
        s.rect(0, y, w, 1, mix(pal().wall_top, pal().wall_bottom, y, h));
    }
    let base = h - 41;
    let mut x = 0;
    let mut k = 0u32;
    while x < w {
        let bw = 60 + ((k * 37) % 70) as i32;
        let bh = 50 + ((k * 53) % 130) as i32;
        let top = base - bh;
        s.rect(x, top, bw - 4, bh, 0x0A0714);
        let c = NEON_COLOURS[(k % 4) as usize];
        // The glow: a dim wide line under the bright thin one.
        s.rect(x - 1, top - 2, bw - 2, 5, mix(0x0A0714, c, 1, 4));
        s.rect(x, top, bw - 4, 1, c);
        s.rect(x, top, 1, bh, mix(0x0A0714, c, 1, 2));
        s.rect(x + bw - 5, top, 1, bh, mix(0x0A0714, c, 1, 2));
        // A sign on every third house, a lit window or two on the rest.
        if k % 3 == 1 {
            let sw = bw - 20;
            s.frame(x + 6, top + 12, sw, 14, c);
            s.rect(x + 9, top + 18, sw - 6, 2, mix(c, 0xFFFFFF, 1, 3));
        } else {
            for j in 0..(bh / 30) {
                s.rect(x + 10 + (j % 2) * 20, top + 14 + j * 24, 8, 10, mix(0x0A0714, 0xFFC86B, 1, 2));
            }
        }
        x += bw;
        k += 1;
    }
}

/// Lilac Pad's desk (step 376): a lilac sky over a floor of tiles that
/// runs away to the horizon, as the tilted floors of 16-bit games. It is
/// a still picture, so *Reduced motion* has nothing to stop.
/// Inspired by: Mode 7 floors on the Super Famicom (1990).
fn lilac_floor(s: &Screen) {
    let (w, h) = (desk_w(), desk_h());
    let horizon = h * 2 / 5;
    for y in 0..horizon {
        s.rect(0, y, w, 1, mix(pal().wall_top, 0xF0E8FF, y, horizon));
    }
    for y in horizon..h {
        // Depth: rows near the horizon are far away and small.
        let d = (y - horizon + 1).max(1);
        let z = 4096 / d;
        for x in 0..w {
            let u = (x - w / 2) * z / 64;
            let cell = ((u.div_euclid(64)) + z / 8) % 2 == 0;
            let c = if cell { pal().wall_bottom } else { mix(pal().wall_bottom, 0xFFFFFF, 1, 3) };
            s.put(x, y, mix(0xE0D8F0, c, d, d + 6));
        }
    }
}

/// The desk's colour behind a point, for the glass title bars (step
/// 317): the gradient's row, as the desk is drawn.
fn wall_at(y: i32) -> u32 {
    mix(pal().wall_top, pal().wall_bottom, y.clamp(0, desk_h()), desk_h().max(1))
}

/// The ICE stipple on the desk (step 267, THEMES.md Q3): off by default,
/// Neo DOS `ICE STIPPLE ON|OFF` (ENVARC:icestipple).
static ICE_STIPPLE: AtomicBool = AtomicBool::new(false);
/// The Spectrum's loading stripes run on its border (`CLASH`, step 308).
static SPECTRUM_LOADING: AtomicBool = AtomicBool::new(false);
/// When the loading stripes stop (ticks()).
static SPECTRUM_LOADING_TILL: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
/// The Spectrum's border, around the grey paper.
const SPECTRUM_BORDER: i32 = 24;

/// The Spectrum look's desk (step 308): grey paper inside a cyan border;
/// while loading (`CLASH`), the border runs red and cyan stripes, as a
/// tape loading, and the paper shows a few cells of attribute clash: two
/// colours to each 8 x 8 cell, as the Spectrum's own screen.
fn spectrum_wall(s: &Screen, loading: bool) {
    let (w, h) = (desk_w(), desk_h());
    if loading {
        let mut y = 0;
        let mut k = 0u32;
        while y < h {
            // Uneven stripes, as the pilot tone and the data look.
            let band = 3 + ((k * 7 + 3) % 9) as i32;
            s.rect(0, y, w, band, if k % 2 == 0 { 0xD70000 } else { 0x00D7D7 });
            y += band;
            k += 1;
        }
    } else {
        s.rect(0, 0, w, h, 0x00D7D7);
    }
    let b = SPECTRUM_BORDER;
    s.rect(b, b, w - 2 * b, h - 2 * b, 0xD7D7D7);
    if loading {
        // Attribute clash: a yellow ink and a magenta paper fight over the
        // same cells, in blocks of 8 x 8.
        let (cx, cy) = (w / 2 - 64, h / 3);
        for j in 0..6 {
            for i in 0..16 {
                let (ink, paper) = if (i + j) % 3 == 0 { (0xD7D700, 0xD700D7) } else { (0x0000D7, 0xD7D7D7) };
                let (x, y) = (cx + i * 8, cy + j * 8);
                s.rect(x, y, 8, 8, paper);
                s.rect(x + 2, y + 2, 4, 4, ink);
            }
        }
    }
}

/// Makes the wallpaper's picture again.
fn paint_wall() {
    let wall = WALL.load(Ordering::Relaxed);
    if !wall.is_null() {
        // WALL holds desk_w() x desk_h() pixels (made at start-up).
        let c = unsafe { Screen::new(wall, desk_w(), desk_h()) };
        wallpaper(&c);
    }
}

fn draw(s: &Screen) {
    let wall = WALL.load(Ordering::Relaxed);
    if wall.is_null() {
        wallpaper(s);
    } else {
        // WALL holds desk_w() x desk_h() pixels.
        unsafe { s.blit(0, 0, wall, desk_w(), desk_h(), desk_w()) };
    }

    // The Clock tile's frame; the face is drawn by `clock`.
    s.rect(tx_at() + 5, ty_at() + 6, TW, TH, mix(pal().wall_bottom, 0, 1, 2));
    s.rect(tx_at(), ty_at(), TW, TH, pal().tile);
    s.frame(tx_at(), ty_at(), TW, TH, pal().line);
    s.text(tx_at() + 10, ty_at() + 6, lang::pick("Sat", "Clock").as_str(), 1, pal().ink);

    // The Meter tile's frame; the readings are drawn by `meter`.
    s.rect(mx_at() + 5, my_at() + 6, MW, MH, mix(pal().wall_bottom, 0, 1, 2));
    s.rect(mx_at(), my_at(), MW, MH, pal().tile);
    s.frame(mx_at(), my_at(), MW, MH, pal().line);
    s.text(mx_at() + 10, my_at() + 6, lang::pick("Merač", "Meter").as_str(), 1, pal().ink);

    // The Gramophone tile (step 383), when it is shown.
    roots::draw(s);
    // The look's animated corner (steps 600 to 608).
    anim::draw(s);
}

/// The Calculator tile (Kalkulator), on the right under the Meter (bottom
/// left when the desk is too low for that): whole numbers, the four
/// operations, C to clear. Clicked like a pocket calculator; a division by
/// zero is answered by Dijana instead of a crash.
fn calc_right() -> bool {
    desk_h() - 218 >= MY0 + MH + 16
}
fn cx_at() -> i32 {
    tile_off(2).0 + if calc_right() { desk_w() - 210 + TW - CW } else { 8 }
}
fn cy_at() -> i32 {
    tile_off(2).1 + if calc_right() { MY0 + MH + 16 } else { desk_h() - 218 }
}
// As wide as fits under the Meter (and, bottom left, beside Neo DOS from x = 150).
const CW: i32 = 140;
const CH: i32 = 172;
fn calc_at() -> Rect {
    (cx_at(), cy_at(), CW, CH)
}
/// The keys, row after row.
const KEYS: [[u8; 4]; 4] = [*b"789/", *b"456*", *b"123-", *b"C0=+"];
const KEY_W: i32 = 28;
const KEY_H: i32 = 24;
const KEY_GAP: i32 = 4;
/// Where the keys start.
fn keys_x_at() -> i32 {
    cx_at() + 8
}
fn keys_y_at() -> i32 {
    cy_at() + 56
}
/// The largest number shown (12 digits); beyond it the tile says so.
const CALC_MAX: i64 = 999_999_999_999;

/// What a key press did that the desk must know about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CalcSaid {
    Fine,
    DivideByZero,
    TooLarge,
}

/// The calculator's state: the number being typed (or the last result),
/// the number before the operator, and the operator.
struct Calc {
    shown: i64,
    before: i64,
    op: Option<u8>,
    /// True when the next digit starts a new number.
    fresh: bool,
    /// Shown instead of the number after an error.
    error: Option<&'static str>,
}

impl Calc {
    fn new() -> Calc {
        Calc { shown: 0, before: 0, op: None, fresh: true, error: None }
    }

    /// The place of the key at a point on the screen, for the press (E19).
    fn key_rect((px, py): (i32, i32)) -> Rect {
        let (col, row) = ((px - keys_x_at()) / (KEY_W + KEY_GAP), (py - keys_y_at()) / (KEY_H + KEY_GAP));
        (keys_x_at() + col * (KEY_W + KEY_GAP), keys_y_at() + row * (KEY_H + KEY_GAP), KEY_W, KEY_H)
    }

    /// The key at a point on the screen, if any.
    fn key_at((px, py): (i32, i32)) -> Option<u8> {
        let (dx, dy) = (px - keys_x_at(), py - keys_y_at());
        if dx < 0 || dy < 0 {
            return None;
        }
        let (col, row) = (dx / (KEY_W + KEY_GAP), dy / (KEY_H + KEY_GAP));
        let inside = dx % (KEY_W + KEY_GAP) < KEY_W && dy % (KEY_H + KEY_GAP) < KEY_H;
        (inside && col < 4 && row < 4).then(|| KEYS[row as usize][col as usize])
    }

    /// Applies the pending operator to `before` and `shown`.
    fn apply(&mut self) -> CalcSaid {
        let Some(op) = self.op.take() else { return CalcSaid::Fine };
        let r = match op {
            b'+' => self.before.checked_add(self.shown),
            b'-' => self.before.checked_sub(self.shown),
            b'*' => self.before.checked_mul(self.shown),
            _ if self.shown == 0 => {
                self.error = Some("/ 0 ?");
                return CalcSaid::DivideByZero;
            }
            _ => self.before.checked_div(self.shown),
        };
        match r {
            Some(v) if v.abs() <= CALC_MAX => {
                self.shown = v;
                CalcSaid::Fine
            }
            _ => {
                self.error = Some("Too big·Veliko");
                CalcSaid::TooLarge
            }
        }
    }

    fn press(&mut self, key: u8) -> CalcSaid {
        if key == b'C' {
            *self = Calc::new();
            return CalcSaid::Fine;
        }
        if self.error.is_some() {
            // After an error only C helps; a digit starts over too.
            if !key.is_ascii_digit() {
                return CalcSaid::Fine;
            }
            *self = Calc::new();
        }
        match key {
            b'0'..=b'9' => {
                let d = (key - b'0') as i64;
                if self.fresh {
                    self.shown = d;
                    self.fresh = false;
                } else if self.shown.abs() * 10 + d <= CALC_MAX {
                    self.shown = self.shown * 10 + if self.shown < 0 { -d } else { d };
                }
                CalcSaid::Fine
            }
            b'=' => {
                let said = self.apply();
                self.fresh = true;
                said
            }
            op => {
                // A chain such as 2 + 3 * 4 works left to right.
                let said = if self.fresh { CalcSaid::Fine } else { self.apply() };
                self.before = self.shown;
                self.op = Some(op);
                self.fresh = true;
                said
            }
        }
    }

    fn draw(&self, s: &Screen) {
        s.rect(cx_at() + 5, cy_at() + 6, CW, CH, mix(pal().wall_bottom, 0, 1, 2));
        // A MUI background behind the group of keys (E18).
        effects::back(
            s,
            calc_at(),
            (cx_at() + 1, keys_y_at() - 4, CW - 2, CH - (keys_y_at() - 4 - cy_at()) - 1),
            pal().tile,
            square_look(),
        );
        s.frame(cx_at(), cy_at(), CW, CH, pal().line);
        s.text(cx_at() + 10, cy_at() + 6, lang::pick_one("Kalkulator", "Calculator").as_str(), 1, pal().ink);
        // The display, numbers on the right.
        let (dx, dy, dw, dh) = (cx_at() + 9, cy_at() + 26, CW - 18, 22);
        s.rect(dx, dy, dw, dh, pal().page);
        s.frame(dx, dy, dw, dh, pal().line);
        let mut buf = [0u8; 20];
        let text = match self.error {
            Some(e) => e,
            None if self.shown < 0 => {
                let n = number(self.shown.unsigned_abs(), &mut buf).len();
                let at = buf.len() - n - 1;
                buf[at] = b'-';
                core::str::from_utf8(&buf[at..]).unwrap_or("?")
            }
            None => number(self.shown as u64, &mut buf),
        };
        let width = neo_gfx::text_width(text, 1);
        s.text(dx + dw - 6 - width, dy + 3, text, 1, if self.error.is_some() { pal().amber } else { pal().ink });
        for (row, keys) in KEYS.iter().enumerate() {
            for (col, &k) in keys.iter().enumerate() {
                let x = keys_x_at() + col as i32 * (KEY_W + KEY_GAP);
                let y = keys_y_at() + row as i32 * (KEY_H + KEY_GAP);
                let operator = !k.is_ascii_digit();
                s.rect(
                    x,
                    y,
                    KEY_W,
                    KEY_H,
                    if k == b'=' {
                        pal().accent
                    } else if operator {
                        pal().window
                    } else {
                        pal().page
                    },
                );
                s.frame(x, y, KEY_W, KEY_H, pal().line);
                let label = [k];
                let c = if k == b'=' { pal().page } else { pal().ink };
                s.text(x + 10, y + 4, core::str::from_utf8(&label).unwrap_or("?"), 1, c);
            }
        }
    }
}

/// The Meter tile (Merač), under the Clock: how busy the processor was in
/// the last second, how much memory is in use, how many threads run. Read
/// from the kernel once a second, with the clock.
fn mx_at() -> i32 {
    desk_w() - 210 + tile_off(1).0
}
/// The Meter's place before it is moved.
const MY0: i32 = TY0 + TH + 16;
fn my_at() -> i32 {
    MY0 + tile_off(1).1
}
const MW: i32 = TW;
const MH: i32 = 134;
fn meter_at() -> Rect {
    (mx_at(), my_at(), MW, MH)
}

/// The last readings: processor busy (percent), memory used and usable
/// (MiB), threads. Kept here so any repaint can draw them.
static CPU: AtomicU64 = AtomicU64::new(0);
static RAM_USED: AtomicU64 = AtomicU64::new(0);
static RAM_ALL: AtomicU64 = AtomicU64::new(0);
static THREADS: AtomicU64 = AtomicU64::new(0);
/// The graphics card's memory as the bus shows it, and the screen's share
/// (MiB; step 443): read once from the kernel.
static VRAM_ALL: AtomicU64 = AtomicU64::new(0);
static VRAM_USED: AtomicU64 = AtomicU64::new(0);
/// DH0: used and in all (MiB), as Neo DOS last sent them (step 443);
/// 0 in all when there is no disk.
static DISK_USED: AtomicU64 = AtomicU64::new(0);
static DISK_ALL: AtomicU64 = AtomicU64::new(0);
/// Seconds the Meter has counted, for the lightning's flicker.
static BEATS: AtomicU64 = AtomicU64::new(0);

/// Reads the card's memory once (HW_VIDEO: aperture= and screen=, bytes).
fn read_vram() {
    let mut buf = [0u8; 160];
    let n = neo_rt::hardware(FOCUS, neo_rt::HW_VIDEO, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let value = |key: &str| {
        text.split_whitespace().find_map(|w| w.strip_prefix(key)?.strip_prefix('=')?.parse::<u64>().ok()).unwrap_or(0)
    };
    VRAM_ALL.store(value("aperture") >> 20, Ordering::Relaxed);
    VRAM_USED.store(value("screen").div_ceil(1 << 20), Ordering::Relaxed);
}

/// Reads the kernel's counters and works out the readings since `last`.
fn measure(last: &mut neo_rt::Stats) {
    let Ok(now) = neo_rt::stats() else { return };
    let ticks = now.ticks.saturating_sub(last.ticks);
    let idle = now.idle_ticks.saturating_sub(last.idle_ticks).min(ticks);
    if ticks > 0 {
        CPU.store((ticks - idle) * 100 / ticks, Ordering::Relaxed);
    }
    let mib = |frames: u64| frames * 4096 / (1024 * 1024);
    RAM_ALL.store(mib(now.ram_frames), Ordering::Relaxed);
    RAM_USED.store(mib(now.ram_frames.saturating_sub(now.free_frames)), Ordering::Relaxed);
    THREADS.store(now.threads, Ordering::Relaxed);
    energy();
    BEATS.fetch_add(1, Ordering::Relaxed);
    *last = now;
}

/// The processor's draw for the Meter (step 579b): the energy counter
/// (RAPL, kernel call 46, "rapl <kind> <microjoules> <ticks>") read with
/// the clock; milliwatts from the difference, 0 where there is none (a
/// virtual machine, an older processor). Same sum as Neo DOS's ENERGY.
static ENERGY_LAST: AtomicU64 = AtomicU64::new(0);
static ENERGY_TICKS: AtomicU64 = AtomicU64::new(0);
static ENERGY_MW: AtomicU64 = AtomicU64::new(0);
fn energy() {
    let mut buf = [0u8; 96];
    let n = neo_rt::hardware(FOCUS, neo_rt::HW_ENERGY, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut w = text.split_whitespace();
    if w.next() != Some("rapl") {
        ENERGY_MW.store(0, Ordering::Relaxed);
        return;
    }
    let _kind = w.next();
    let uj: u64 = w.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let ticks: u64 = w.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let (e0, t0) = (ENERGY_LAST.swap(uj, Ordering::Relaxed), ENERGY_TICKS.swap(ticks, Ordering::Relaxed));
    let dt = ticks.saturating_sub(t0);
    if t0 == 0 || dt == 0 || uj < e0 {
        return;
    }
    ENERGY_MW.store((uj - e0) * 100 / dt / 1000, Ordering::Relaxed);
}

/// A number into text without a heap.
fn number(n: u64, buf: &mut [u8; 20]) -> &str {
    let mut i = buf.len();
    let mut n = n;
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("?")
}

/// A reading: label, value text, and a bar filled `part` of `whole`.
fn gauge(s: &Screen, y: i32, label: &str, value: &[&str], part: u64, whole: u64) {
    s.rect(mx_at() + 1, y, MW - 2, 30, pal().tile);
    s.text(mx_at() + 10, y, label, 1, pal().muted);
    let mut x = mx_at() + 54;
    for v in value {
        x = s.text(x, y, v, 1, pal().ink);
    }
    let (bx, by, bw, bh) = (mx_at() + 10, y + 19, MW - 20, 8);
    // Ја волим Србију turns the bar into the spit (step 594).
    if srbija::spit_bar(s, (bx, by, bw, bh), part, whole) {
        return;
    }
    s.rect(bx, by, bw, bh, pal().page);
    s.frame(bx, by, bw, bh, pal().line);
    let fill = if whole == 0 { 0 } else { ((bw - 2) as u64 * part.min(whole) / whole) as i32 };
    s.rect(bx + 1, by + 1, fill, bh - 2, if part * 10 > whole * 8 { pal().amber } else { pal().accent });
}

fn meter(s: &Screen) {
    let (mut a, mut b, mut c) = ([0u8; 20], [0u8; 20], [0u8; 20]);
    let cpu = CPU.load(Ordering::Relaxed);
    if meter_dial() {
        // Step 996: the processor as a dial with a needle.
        s.rect(mx_at() + 1, my_at() + 24, MW - 2, 30, pal().tile);
        s.text(mx_at() + 10, my_at() + 24, "CPU", 1, pal().muted);
        s.text(mx_at() + 10, my_at() + 38, number(cpu, &mut a), 1, pal().ink);
        dial(s, (mx_at() + MW / 2 + 20, my_at() + 52), 26, cpu);
    } else {
        gauge(s, my_at() + 24, "CPU", &[number(cpu, &mut a), " %"], cpu, 100);
    }
    let (used, all) = (RAM_USED.load(Ordering::Relaxed), RAM_ALL.load(Ordering::Relaxed));
    if all >= 4096 {
        // 4 GB and more in GB with a tenth (the owner's report, 30.11.2026):
        // "0.1 / 63.8 GB".
        let (mut e, mut f) = ([0u8; 20], [0u8; 20]);
        let tenths = |mib: u64| (mib * 10 + 512) / 1024;
        let (u, t) = (tenths(used), tenths(all));
        let parts = [
            number(u / 10, &mut b),
            ".",
            number(u % 10, &mut e),
            " / ",
            number(t / 10, &mut c),
            ".",
            number(t % 10, &mut f),
            " GB",
        ];
        gauge(s, my_at() + 54, "RAM", &parts, used, all);
    } else {
        gauge(s, my_at() + 54, "RAM", &[number(used, &mut b), " / ", number(all, &mut c), " MB"], used, all);
    }
    // VRAM and DISK (step 443): one line each, a thin bar under it.
    let (vu, va) = (VRAM_USED.load(Ordering::Relaxed), VRAM_ALL.load(Ordering::Relaxed));
    small_gauge(s, my_at() + 84, "VRAM", vu, va);
    let (du, da) = (DISK_USED.load(Ordering::Relaxed), DISK_ALL.load(Ordering::Relaxed));
    small_gauge(s, my_at() + 101, "DISK", du, da);
    let mut d = [0u8; 20];
    s.rect(mx_at() + 1, my_at() + 118, MW - 2, 15, pal().tile);
    s.text(mx_at() + 10, my_at() + 118, lang::pick("Procesi", "Proc.").as_str(), 1, pal().muted);
    let t = THREADS.load(Ordering::Relaxed);
    let n = number(t, &mut d);
    s.text(mx_at() + MW - 10 - neo_gfx::text_width(n, 1), my_at() + 118, n, 1, pal().ink);
    // Step 579b: the processor's draw in watts between the label and the
    // count, where the counter answers ("18 W").
    let mw = ENERGY_MW.load(Ordering::Relaxed);
    if mw > 0 {
        let mut e = [0u8; 20];
        let mut wt = lang::Txt::new();
        wt.push(number((mw + 500) / 1000, &mut e));
        wt.push(" W");
        s.text(
            mx_at() + MW - 26 - neo_gfx::text_width(n, 1) - neo_gfx::text_width(wt.as_str(), 1),
            my_at() + 118,
            wt.as_str(),
            1,
            pal().accent,
        );
    }
    lightning(s, cpu);
}

/// A short reading (step 443): label, "used / all" in MB or GB on the
/// right, and a 2-pixel bar under them; a dash when there is nothing.
fn small_gauge(s: &Screen, y: i32, label: &str, used: u64, all: u64) {
    s.rect(mx_at() + 1, y, MW - 2, 17, pal().tile);
    s.text(mx_at() + 10, y, label, 1, pal().muted);
    let mut t = lang::Txt::new();
    let (mut a, mut b, mut c, mut e) = ([0u8; 20], [0u8; 20], [0u8; 20], [0u8; 20]);
    if all == 0 {
        t.push("-");
    } else if all >= 10 * 1024 {
        let tenths = |mib: u64| (mib * 10 + 512) / 1024;
        let (u, w) = (tenths(used), tenths(all));
        t.push(number(u / 10, &mut a));
        t.push(".");
        t.push(number(u % 10, &mut b));
        t.push("/");
        t.push(number(w / 10, &mut c));
        t.push(".");
        t.push(number(w % 10, &mut e));
        t.push(" GB");
    } else {
        t.push(number(used, &mut a));
        t.push("/");
        t.push(number(all, &mut b));
        t.push(" MB");
    }
    let text = cut(t.as_str(), 12);
    s.text(mx_at() + MW - 10 - neo_gfx::text_width(text, 1), y, text, 1, pal().ink);
    let (bx, by, bw) = (mx_at() + 10, y + 15, MW - 20);
    s.rect(bx, by, bw, 2, pal().page);
    if all > 0 {
        let fill = ((bw as u64) * used.min(all) / all) as i32;
        s.rect(bx, by, fill, 2, if used * 10 > all * 8 { pal().amber } else { pal().accent });
    }
}

/// The Meter's lightning (step 443, Meter lightning): a bolt beside the
/// title that grows with the load, from a spark when idle to the tile's
/// full title height at 100 %. With motion it flickers from second to
/// second; with Reduced motion (or effects off) it is a still picture.
/// Inspired by: Amiga Workbench's PerfMeter / SysMon load gauges and the
/// "Thunderbolt" of Tesla coils in old computer magazine covers.
fn lightning(s: &Screen, load: u64) {
    let (x, y) = (mx_at() + MW - 34, my_at() + 4);
    s.rect(x - 2, y, 30, 19, pal().tile);
    let h = 8 + (10 * load.min(100) / 100) as i32;
    let bright = !effects::lively() || BEATS.load(Ordering::Relaxed) % 2 == 0;
    let colour = if load >= 80 {
        pal().amber
    } else if bright {
        pal().accent
    } else {
        mix(pal().accent, pal().tile, 1, 2)
    };
    // A zig-zag: down-left, across, down-left again, scaled by h.
    let top = y + 19 - h;
    let mid = top + h / 2;
    let w = 4 + h / 3;
    s.line(x + 12 + w / 2, top, x + 12 - w / 2, mid, 2, colour);
    s.line(x + 12 - w / 2, mid, x + 12 + w / 2, mid, 2, colour);
    s.line(x + 12 + w / 2, mid, x + 12 - w / 2, y + 18, 2, colour);
    if load >= 50 && effects::lively() && bright {
        // Sparks when it is busy.
        s.put(x + 4, top + 2, colour);
        s.put(x + 20, mid + 2, colour);
    }
}

/// The looks by name (Serbian, English), in the order Win+L, the Neo menu
/// and the look button on the Bar go through them.
const LOOK_NAMES: [(&str, &str); LOOKS as usize] = [
    ("Neo Srebro", "Neo Silver"),
    ("ICE", "ICE Look"),
    ("Roots", "Roots"),
    ("ICE 8", "ICE 8"),
    ("Siva kancelarija", "Grey Office"),
    ("Čisto sivo", "Clear Grey"),
    ("Ja volim Srbiju", "I love Serbia"),
    ("Visok kontrast", "High contrast"),
    ("Ambient", "Ambient"),
    ("AmigaOS 4", "AmigaOS 4"),
    ("Workbench", "Workbench"),
    ("AROS", "AROS"),
    ("Zlatni ormarić", "Gold Cabinet"),
    ("GEOS", "GEOS"),
    ("Spectrum", "Spectrum"),
    ("SymbOS", "SymbOS"),
    ("Siva kancelarija 2000", "Grey Office 2000"),
    ("Staklo", "Glass"),
    ("Retro prozor", "Retro Window"),
    ("Meki dok", "Soft Dock"),
    ("Inje", "Frost"),
    ("GEM", "GEM Look"),
    ("MiNT", "MiNT Look"),
    ("Štamparski sto", "Press Desk"),
    ("Lila pad", "Lilac Pad"),
    ("Turbo crno", "Turbo Black"),
    ("Noćna mačka", "Night Cat"),
    ("Starke (jaka boja)", "Starke (one strong colour)"),
    ("Svetlo okno", "Bright Pane"),
    ("Prvi sto", "First Desk"),
    ("Ratluk", "Candy"),
    ("Noćni neon", "Night Neon"),
    ("Meko za decu", "Kids Soft"),
];
/// Three colours that stand for a look, on the Bar's look button.
fn look_swatch(look: u64) -> [u32; 3] {
    match look {
        1 => [0x000000, 0xD00000, 0x00A000],
        2 => ROOTS_STRIPES,
        3 => [0x0000B0, 0xC800C8, 0x00C8C8],
        4 => [0x008080, 0xC0C0C0, 0x000080],
        5 => [0x5E7A5A, 0xEDECEB, 0x6A8F5C],
        SRBIJA_LOOK => [0x7FA34A, 0xB22222, 0xF3EBD8],
        CONTRAST_LOOK => [0x000000, 0xFFFFFF, 0x0000B4],
        8 => [0x5A7FB5, 0xE6EAF0, 0x3A5F9E],
        9 => [0x2F3D52, 0xD9DCE1, 0x5C7BA6],
        10 => [0xAAAAAA, 0x6688BB, 0x000000],
        11 => [0x4A6A9A, 0xD2D2D2, 0x5A7AB0],
        12 => [0x000000, 0xC9A227, 0xFFD34D],
        13 => [0x6C5EB5, 0xFFFFFF, 0x000000],
        SPECTRUM_LOOK => [0xD70000, 0xD7D700, 0x00D7D7],
        15 => [0x000080, 0xC0C0C0, 0x0000FF],
        16 => [0x3A6EA5, 0xD4D0C8, 0x0A246A],
        17 => [0x2E6E9E, 0x9CC4E4, 0xF0F4F8],
        18 => [0x008080, 0xC0C0C0, 0x000080],
        19 => [0x15A6F0, 0xF6F6F6, 0xE95420],
        20 => [0x1E2A44, 0x5A3C6E, 0x2CA7F8],
        21 => [0x00A000, 0xFFFFFF, 0x000000],
        22 => [0x5A7A8C, 0xC0C0C0, 0x0000A0],
        23 => [0x8A8A8A, 0xFFFFFF, 0x0060A0],
        24 => [0xC8B8E8, 0x6A4FB0, 0xE6E4EA],
        25 => [0x000000, 0xE00000, 0x2050E0],
        26 => [0x0A0A0A, 0xFF5A1E, 0xC8321E],
        STARKE_LOOK => [0xD0021B, 0xFFFFFF, 0x111111],
        BRIGHT_LOOK => [0x0067C0, 0xF3F3F3, 0x9EBEDF],
        FIRST_DESK_LOOK => [0x000000, 0xFFFFFF, 0x808080],
        CANDY_LOOK => [0xD6336C, 0xF7DCE5, 0x93C47D],
        NEON_LOOK => [0xFF2E88, 0x00E5FF, 0x1A0E33],
        KIDSOFT_LOOK => [0xFF7A59, 0xFFE38A, 0xBFE6FF],
        _ => [0x5A8086, 0x0D6F78, 0xE4E8E5],
    }
}
/// The look after the one shown now: Neo Silver, ICE Look, ICE 8, Roots,
/// Grey Office, Clear Grey (step 145), and round again (the two ICE looks
/// side by side).
fn next_look() -> u64 {
    match LOOK.load(Ordering::Relaxed) {
        0 => 1,
        1 => 3,
        3 => 2,
        2 => 4,
        4 => 5,
        5 => SRBIJA_LOOK,
        SRBIJA_LOOK => CONTRAST_LOOK,
        // The looks of 23 December 2026 follow, then Neo Silver again.
        CONTRAST_LOOK => 8,
        n @ 8..=25 => n + 1,
        26 => STARKE_LOOK,
        STARKE_LOOK => BRIGHT_LOOK,
        BRIGHT_LOOK => FIRST_DESK_LOOK,
        FIRST_DESK_LOOK => CANDY_LOOK,
        CANDY_LOOK => NEON_LOOK,
        NEON_LOOK => KIDSOFT_LOOK,
        _ => 0,
    }
}
/// Set when the look button on the Bar was clicked, so Dijana names the
/// new look (the desk itself does not hold her).
static LOOK_CLICKED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The Bar's look button, left of the layout switch (step 151, the owner's
/// wish of 3.12.2026: a theme icon on the Bar): it shows the colours of the
/// next look, and a click switches to it, as Win+L.
/// Inspired by: the colour scheme switcher of the Windows 95 Plus! pack
/// (PC, 1995) and the light/dark switch in the macOS Control Center (2020).
fn look_box_at() -> Rect {
    (desk_w() - 136, desk_h() - 32, 28, 24)
}

/// Goodbye screens (step 875): on when nothing says otherwise; Neo DOS
/// `GOODBYE ON|OFF` (ENVARC:goodbye) and Settings › Look › *Goodbye
/// screens* switch them.
static GOODBYE_ON: AtomicBool = AtomicBool::new(true);
/// The goodbye screen shown now: 0 none, 1 "Dijana is sad to see you go",
/// 2 "Good night", 3 Dijana's welcome (step 899, at the desk's start and
/// after the lock opens), 4 "Logging off" (step 900, Neo DOS `LOGOFF`).
static GOODBYE: AtomicU64 = AtomicU64::new(0);
/// The RESET question's *Laku noć* button was pressed: good night, at any
/// hour.
static GOODBYE_NIGHT: AtomicBool = AtomicBool::new(false);
/// How long a goodbye screen stays: two seconds, any key skips it.
const GOODBYE_MS: i32 = 2_000;

/// Which goodbye screen: *Good night* after the RESET question's *Laku
/// noć* button or late (20:00 to 5:00 by the PC's clock), otherwise
/// *Dijana is sad to see you go*.
fn goodbye_kind(hour: i32) -> u64 {
    if GOODBYE_NIGHT.load(Ordering::Relaxed) || !(5..20).contains(&hour) {
        2
    } else {
        1
    }
}

/// The goodbye screen over everything (step 875), in the look's own
/// colours: Dijana curled up, the words in Serbian and English.
/// Inspired by: "It's now safe to turn off your computer" (Microsoft,
/// Windows 95, 1995), the Amiga Kickstart hand (Commodore, 1985).
fn goodbye(s: &Screen) {
    let kind = GOODBYE.load(Ordering::Relaxed);
    if kind == 0 {
        return;
    }
    let (w, h) = (desk_w(), desk_h());
    s.rect(0, 0, w, h, pal().wall_bottom);
    let (pw, ph) = (560.min(w - 20), 300);
    let (px, py) = ((w - pw) / 2, (h - ph) / 2);
    s.rect(px, py, pw, ph, pal().page);
    for k in 0..2 {
        s.frame(px + k, py + k, pw - 2 * k, ph - 2 * k, pal().line);
    }
    s.rect(px + 2, py + ph - 8, pw - 4, 6, pal().accent);
    // Dijana curled up, asleep, three times her size; awake to say hello.
    let f = &dijana::FRAMES[if kind == 3 { dijana::IDLE.0 } else { dijana::SLEEP.0 }];
    s.sprite((w - dijana::W * 3) / 2, py + 24, f, dijana::W, &dijana::PALETTE, 3);
    let cyr = LOOK.load(Ordering::Relaxed) == SRBIJA_LOOK;
    let hour = time().map_or(12, |t| t.0);
    let (sr, en) = match (kind, cyr) {
        (3, false) => (greeting(hour).0, greeting(hour).1),
        (3, true) => (greeting_cyr(hour), greeting(hour).1),
        (4, false) => ("Odjavljuješ se. Vidimo se!", "Logging off. See you soon!"),
        (4, true) => ("Одјављујеш се. Видимо се!", "Logging off. See you soon!"),
        (2, false) => ("Laku noć", "Good night"),
        (2, true) => ("Лаку ноћ", "Good night"),
        (_, false) => ("Dijani je žao što odlaziš", "Dijana is sad to see you go"),
        (_, true) => ("Дијани је жао што одлазиш", "Dijana is sad to see you go"),
    };
    let line = |text: &str, y: i32, scale: i32, c: u32| {
        let tw = neo_gfx::text_width(text, scale);
        s.text((w - tw) / 2, y, text, scale, c);
    };
    line(sr, py + 190, 2, pal().ink);
    line(en, py + 230, 1, pal().muted);
    line("Bilo koji taster preskače · Any key skips", py + 262, 1, pal().muted);
}

/// Dijana's welcome by the PC's clock (step 899): morning to 12, day to
/// 18, evening after; Serbian first, English under it.
/// Inspired by: the Windows XP Welcome screen (Microsoft, 2001) and the
/// Amiga Workbench "Welcome" requester of Kickstart 1.x (Commodore, 1985).
fn greeting(hour: i32) -> (&'static str, &'static str) {
    match hour {
        5..=11 => ("Dobro jutro! Dijana te čeka.", "Good morning! Dijana is waiting."),
        12..=17 => ("Dobar dan! Dijana te čeka.", "Good day! Dijana is waiting."),
        _ => ("Dobro veče! Dijana te čeka.", "Good evening! Dijana is waiting."),
    }
}

fn greeting_cyr(hour: i32) -> &'static str {
    match hour {
        5..=11 => "Добро јутро! Дијана те чека.",
        12..=17 => "Добар дан! Дијана те чека.",
        _ => "Добро вече! Дијана те чека.",
    }
}

/// The lock screen (step 768): the kernel says locked (1), the dots typed
/// (2 | n << 8), a wrong PIN (3 | tries << 8), waiting (4 | s << 8) or
/// open (0) as a desk key with code 0x1D; every key while it is up is
/// the kernel's, so no program sees the PIN.
static LOCK_ON: AtomicBool = AtomicBool::new(false);
/// What the lock screen says under the field: 0 nothing, 1 wrong, 2 wait.
static LOCK_NOTE: AtomicU64 = AtomicU64::new(0);
/// Dots typed, tries, seconds to wait.
static LOCK_DOTS: AtomicU64 = AtomicU64::new(0);
/// Messages that came while the desk was locked (step 768): the lock
/// screen shows how many, never what they say.
static LOCK_HELD: AtomicU64 = AtomicU64::new(0);
/// Dijana barks "Vau!" and "Av!" in turn (the owner, 30 December 2026).
static BARK_AV: AtomicBool = AtomicBool::new(false);
static LOCK_TRIES: AtomicU64 = AtomicU64::new(0);
static LOCK_WAIT: AtomicU64 = AtomicU64::new(0);

/// The lock opened: show Dijana's welcome once (step 899).
static WELCOME_AGAIN: AtomicBool = AtomicBool::new(false);

/// The kernel's lock messages (step 768). True when the screen changes.
fn lock_message(a1: u64) -> bool {
    let n = a1 >> 8;
    match a1 & 0xFF {
        0 => {
            // Back from the lock (or a log off, step 900): Dijana says
            // hello again (step 899), when goodbye screens are on.
            if LOCK_ON.load(Ordering::Relaxed) && GOODBYE_ON.load(Ordering::Relaxed) {
                WELCOME_AGAIN.store(true, Ordering::Relaxed);
            }
            LOCK_ON.store(false, Ordering::Relaxed);
            LOCK_NOTE.store(0, Ordering::Relaxed);
            LOCK_DOTS.store(0, Ordering::Relaxed);
        }
        1 => {
            LOCK_ON.store(true, Ordering::Relaxed);
            LOCK_NOTE.store(0, Ordering::Relaxed);
            LOCK_DOTS.store(0, Ordering::Relaxed);
        }
        2 => {
            LOCK_DOTS.store(n, Ordering::Relaxed);
            LOCK_NOTE.store(0, Ordering::Relaxed);
        }
        3 => {
            LOCK_DOTS.store(0, Ordering::Relaxed);
            LOCK_TRIES.store(n, Ordering::Relaxed);
            LOCK_NOTE.store(1, Ordering::Relaxed);
        }
        _ => {
            LOCK_WAIT.store(n, Ordering::Relaxed);
            LOCK_NOTE.store(2, Ordering::Relaxed);
        }
    }
    true
}

/// The lock screen over everything (step 768), in the look's colours:
/// the time big, Dijana asleep, the PIN field as dots, no notifications.
/// Inspired by: the MorphOS blanker lock (2009, to be checked), xlock
/// (X11, 1988), the Windows XP Welcome lock (2001).
fn lock_screen(s: &Screen, time: (i32, i32, i32)) {
    if !LOCK_ON.load(Ordering::Relaxed) {
        return;
    }
    let (w, h) = (desk_w(), desk_h());
    s.rect(0, 0, w, h, pal().wall_bottom);
    let mut t = [0u8; 5];
    t[0] = b'0' + (time.0 / 10) as u8;
    t[1] = b'0' + (time.0 % 10) as u8;
    t[2] = b':';
    t[3] = b'0' + (time.1 / 10) as u8;
    t[4] = b'0' + (time.1 % 10) as u8;
    let clock = core::str::from_utf8(&t).unwrap_or("--:--");
    let line = |text: &str, y: i32, scale: i32, c: u32| {
        let tw = neo_gfx::text_width(text, scale);
        s.text((w - tw) / 2, y, text, scale, c);
    };
    let top = (h / 2 - 220).max(20);
    line(clock, top, 6, pal().ink);
    let (pw, ph) = (440.min(w - 20), 250);
    let (px, py) = ((w - pw) / 2, top + 130);
    s.rect(px, py, pw, ph, pal().page);
    for k in 0..2 {
        s.frame(px + k, py + k, pw - 2 * k, ph - 2 * k, pal().line);
    }
    let f = &dijana::FRAMES[dijana::SLEEP.0];
    s.sprite((w - dijana::W * 2) / 2, py + 14, f, dijana::W, &dijana::PALETTE, 2);
    let cyr = LOOK.load(Ordering::Relaxed) == SRBIJA_LOOK;
    line(if cyr { "Закључано" } else { "Zaključano" }, py + 104, 2, pal().ink);
    line("Locked · Win+Shift+L", py + 138, 1, pal().muted);
    // The field: one dot per character typed, never the characters.
    let (fx, fy, fw) = (px + 60, py + 160, pw - 120);
    s.rect(fx, fy, fw, 30, pal().window);
    s.frame(fx, fy, fw, 30, pal().line);
    let dots = LOCK_DOTS.load(Ordering::Relaxed).min(24) as i32;
    for k in 0..dots {
        s.rect(fx + 14 + k * 14, fy + 11, 8, 8, pal().ink);
    }
    let mut buf = [0u8; 80];
    let note: &str = match LOCK_NOTE.load(Ordering::Relaxed) {
        1 => {
            let n = LOCK_TRIES.load(Ordering::Relaxed);
            let mut c = Cursor { buf: &mut buf, len: 0 };
            let _ = core::fmt::Write::write_fmt(&mut c, format_args!("Pogrešan PIN ({}) · Wrong PIN", n));
            let len = c.len;
            core::str::from_utf8(&buf[..len]).unwrap_or("")
        }
        2 => {
            let n = LOCK_WAIT.load(Ordering::Relaxed);
            let mut c = Cursor { buf: &mut buf, len: 0 };
            let _ = core::fmt::Write::write_fmt(&mut c, format_args!("Sačekaj {} s · Wait {} s", n, n));
            let len = c.len;
            core::str::from_utf8(&buf[..len]).unwrap_or("")
        }
        _ => "PIN, pa Enter · PIN, then Enter",
    };
    line(note, py + 204, 1, pal().muted);
    // Notifications stay hidden: only how many wait (step 768).
    let held = LOCK_HELD.load(Ordering::Relaxed);
    if held > 0 {
        let mut c = Cursor { buf: &mut buf, len: 0 };
        let _ = core::fmt::Write::write_fmt(
            &mut c,
            format_args!("Poruka čeka: {} (skrivene) · {} waiting (hidden)", held, held),
        );
        let len = c.len;
        line(core::str::from_utf8(&buf[..len]).unwrap_or(""), py + 226, 1, pal().accent);
    }
    let _ = cyr;
}

/// A small text writer into a byte buffer (no heap in the desk).
struct Cursor<'a> {
    buf: &'a mut [u8],
    len: usize,
}
impl core::fmt::Write for Cursor<'_> {
    fn write_str(&mut self, t: &str) -> core::fmt::Result {
        let b = t.as_bytes();
        let n = b.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&b[..n]);
        self.len += n;
        Ok(())
    }
}

/// The RESET square on the Bar in the ICE looks (step 149, Q12), left of
/// Dijana (she lives left of the look button): a click asks Restart, Shut down or Cancel in a QL
/// information window. The keys stay as in every look: Ctrl+Win+Neo.
/// Inspired by: the reset button on the side of the Sinclair QL (1984).
fn reset_box_at() -> Rect {
    (desk_w() - 236, desk_h() - 32, 28, 24)
}
/// The RESET question is open.
static RESET_ASK: AtomicBool = AtomicBool::new(false);
/// The QL information window with the RESET question.
fn reset_ask_at() -> Rect {
    ((desk_w() - 320) / 2, (desk_h() - 130) / 2, 320, 130)
}
/// The question's three buttons: Restart, Shut down, Cancel.
const RESET_BUTTONS: [(&str, &str); 3] = [("Restartuj", "Restart"), ("Laku noć", "Shut down"), ("Odustani", "Cancel")];
fn reset_button_at(k: usize) -> Rect {
    let (x, y, _, h) = reset_ask_at();
    (x + 12 + 102 * k as i32, y + h - 40, 92, 28)
}
/// The button of the RESET question at a point, if any.
fn reset_button(p: (i32, i32)) -> Option<usize> {
    (0..3).find(|&k| {
        let (x, y, w, h) = reset_button_at(k);
        (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1)
    })
}
fn reset_ask(s: &Screen) {
    if !RESET_ASK.load(Ordering::Relaxed) {
        return;
    }
    let (x, y, w, h) = reset_ask_at();
    // A QL window: paper, a two-pixel border, the strip with the title.
    s.rect(x, y, w, h, pal().page);
    for k in 0..2 {
        s.frame(x + k, y + k, w - 2 * k, h - 2 * k, pal().line);
    }
    s.rect(x + 2, y + 2, w - 4, 22, pal().window);
    s.text(x + 10, y + 5, "RESET", 1, pal().ink);
    s.text(x + 14, y + 34, "Ponovo pokrenuti ili ugasiti?", 1, pal().ink);
    s.text(x + 14, y + 54, "Restart or shut down the PC?", 1, pal().muted);
    for (k, (sr, en)) in RESET_BUTTONS.iter().enumerate() {
        let (bx, by, bw, bh) = reset_button_at(k);
        s.rect(bx, by, bw, bh, if k == 2 { pal().page } else { pal().window });
        s.frame(bx, by, bw, bh, pal().ink);
        let _ = sr;
        s.text(bx + 8, by + 6, en, 1, pal().ink);
    }
}

/// Dijana names the look now on the desk.
fn say_look(dog: &mut Dijana) {
    match LOOK.load(Ordering::Relaxed) {
        1 => dog.say("ICE Look, kao na QL-u.", "ICE Look, as on the QL."),
        2 => dog.say("Roots: crvena, zlatna, zelena.", "Roots: red, gold and green."),
        3 => dog.say("ICE 8: osam boja QL-a.", "ICE 8: the QL's eight colours."),
        4 => dog.say("Siva kancelarija, kao NT 4.0.", "Grey Office, as NT 4.0 and 2000."),
        5 => dog.say("Čisto sivo, kao MATE.", "Clear Grey, as MATE."),
        SRBIJA_LOOK => dog.say("Ja volim Srbiju. Sve je na ćirilici, bre.", "I love Serbia: all in Cyrillic."),
        CONTRAST_LOOK if CONTRAST_IS_DARK.load(Ordering::Relaxed) => {
            dog.say("Visok kontrast: belo na crnom.", "High contrast: white on black.")
        }
        CONTRAST_LOOK => dog.say("Visok kontrast: crno na belom.", "High contrast: black on white."),
        8 => dog.say("Ambient, kao MorphOS.", "Ambient, as on MorphOS."),
        9 => dog.say("AmigaOS 4, srebro i čelik.", "AmigaOS 4: silver and steel."),
        10 => dog.say("Workbench 3.1: četiri boje.", "Workbench 3.1: four colours."),
        11 => dog.say("AROS, otvoreni Workbench.", "AROS, the open Workbench."),
        12 => dog.say("Zlatni ormarić: ubaci žeton.", "Gold Cabinet: insert coin."),
        13 => dog.say("GEOS: crno na belom, kao C64.", "GEOS: black on white, as the C64."),
        SPECTRUM_LOOK => dog.say("Spectrum! Probaj CLASH u Neo DOS-u.", "Spectrum! Try CLASH in Neo DOS."),
        15 => dog.say("SymbOS: Windows 95 na 8 bita.", "SymbOS: Windows 95 on 8 bits."),
        16 => dog.say("Siva kancelarija 2000.", "Grey Office 2000."),
        17 => dog.say("Staklo: sto se vidi kroz naslove.", "Glass: the desk shows through the titles."),
        18 => dog.say("Retro prozor. Probaj RETRO 31 ili ME.", "Retro Window. Try RETRO 31 or ME."),
        19 => dog.say("Meki dok: blago i zaobljeno.", "Soft Dock: gentle and rounded."),
        20 => dog.say("Inje: tamno staklo.", "Frost: dark glass."),
        21 => dog.say("GEM, kao Atari ST. Probaj GEM DROP ON.", "GEM, as the Atari ST. Try GEM DROP ON."),
        22 => dog.say("MiNT: TOS u boji.", "MiNT: TOS in colour."),
        23 => dog.say("Štamparski sto: lenjir na svakom prozoru.", "Press Desk: a ruler on every window."),
        24 => dog.say("Lila pad: pod do horizonta.", "Lilac Pad: a floor to the horizon."),
        25 => dog.say("Turbo crno. Probaj TURBO 16.", "Turbo Black. Try TURBO 16."),
        26 => dog.say("Noćna mačka. Probaj NIGHTCAT PURPLE.", "Night Cat. Try NIGHTCAT PURPLE."),
        STARKE_LOOK => dog.say("Starke: jedna jaka boja, ravno i jasno.", "Starke: one strong colour, flat and clear."),
        BRIGHT_LOOK => {
            dog.say("Svetlo okno: mirno i pregledno, kao kod kuće.", "Bright Pane: light and calm, like home.")
        }
        FIRST_DESK_LOOK => dog.say("Prvi sto: crno na belom, kao 1984.", "First Desk: black on white, as in 1984."),
        CANDY_LOOK => dog.say("Ratluk: ružičasto i pistać, sjajno.", "Candy: rose and pistachio, glossy."),
        NEON_LOOK => dog.say("Noćni neon: Terazije posle ponoći.", "Night Neon: Terazije after midnight."),
        KIDSOFT_LOOK => dog.say("Meko za decu: krupno, šareno, bez sitnica.", "Kids Soft: big, bright, nothing tiny."),
        _ => dog.say("Opet Neo Srebro.", "Neo Silver again."),
    }
}

/// The keyboard layout shown on the Bar (0 US, 1 SR), as the kernel last
/// reported it.
static LAYOUT: AtomicU64 = AtomicU64::new(0);
/// The Bar's layout switch, left of the time: a click switches the layout.
fn layout_box_at() -> Rect {
    (desk_w() - 104, desk_h() - 32, 36, 24)
}

/// The Bar's time, right of the layout switch: a click shows the date
/// (Dijana says the day, date and time). Until step 615 it switched the
/// language; the owner found the language hidden there (S-154 test, 4
/// December 2026) and wanted it as its own button.
fn time_box_at() -> Rect {
    (desk_w() - 62, desk_h() - 34, 56, 28)
}
/// The language button (step 615), left of Dijana and of the
/// ICE RESET square: one click, the next language of the desk. Also in the
/// Neo menu and the View pull-down.
/// Inspired by: the language bar of Windows XP (2001) and the input menu of
/// Mac OS X (2001), as a button of its own, not under the clock.
/// With the menu bar on, it sits at the bar's right end, apart from the
/// keyboard layout on the Bar (the owner's choice after the S-172 test, 23
/// December 2026: the two looked alike side by side); without it, on the
/// Bar as before.
fn lang_box_at() -> Rect {
    if mbar_on() {
        (desk_w() - 44, 2, 38, MBAR_H - 4)
    } else {
        (desk_w() - 276, desk_h() - 32, 32, 24)
    }
}
static LANG_CLICKED: AtomicBool = AtomicBool::new(false);
/// The processor's temperature on the Bar (step 209), left of the language
/// button; a click opens the Caretaker's temperature page.
/// Inspired by: the CPU temperature in GNOME's and KDE's panels, and the
/// BeOS Deskbar's replicants (1996).
fn temp_box_at() -> Rect {
    (desk_w() - 324, desk_h() - 32, 42, 24)
}
/// A camera runs now (step 741), from the kernel's answer to the beat.
static CAMERA_ON: AtomicBool = AtomicBool::new(false);
static TEMP_CLICKED: AtomicBool = AtomicBool::new(false);
static CLOCK_CLICKED: AtomicBool = AtomicBool::new(false);
/// Seconds to add to the clock chip's UTC for the Bar's time (Neo DOS's
/// TZ, sent as CLOCK_OFFSET). The owner's S-172 test: the Bar showed UTC
/// while DATE knew Europe/Belgrade.
static CLOCK_OFF: core::sync::atomic::AtomicI64 = core::sync::atomic::AtomicI64::new(0);

/// The glance screen's date (step 1310): "Petak, 4. decembar 2026" without
/// the time.
fn glance_date() -> (&'static str, &'static str) {
    let off = CLOCK_OFF.load(Ordering::Relaxed);
    let (sr, en) = date_words((neo_rt::clock() as i64 + off).max(0) as u64, off != 0);
    let cut = |t: &'static str| t.rsplit_once(',').map_or(t, |(a, _)| a);
    (cut(sr), cut(en))
}

/// The clock chip's time moved into the time zone Neo DOS set.
fn local((h, m, s): (i32, i32, i32)) -> (i32, i32, i32) {
    let secs = (h as i64 * 3600 + m as i64 * 60 + s as i64 + CLOCK_OFF.load(Ordering::Relaxed)).rem_euclid(86_400);
    ((secs / 3600) as i32, (secs / 60 % 60) as i32, (secs % 60) as i32)
}
/// Neo DOS's X was clicked: it went to the Bar, and Dijana says why (the
/// S-172 test, 23 December 2026: "X does not close, it minimises").
static DOS_X_CLICKED: AtomicBool = AtomicBool::new(false);
/// Neo DOS closed with its X (the owner's S-178 test, 25 December 2026:
/// "X only puts the window down, like minimize"): it keeps running as the
/// system's shell, but its window leaves the desk and the Bar; Neo menu ›
/// Neo DOS opens it again.
static DOS_PARKED: AtomicBool = AtomicBool::new(false);

/// The language button's word: S·E (both), ENG, SRP, СРП.
fn lang_short(l: u64) -> &'static str {
    match l {
        lang::EN => "ENG",
        lang::SR => "SRP",
        lang::CYR => "СРП",
        _ => "S·E",
    }
}

/// Day `days` after 1 January 1970: (year, month 1-12, day 1-31).
/// Inspired by: Howard Hinnant's days-from-civil algorithm (2013).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

/// The date and time in words, in Serbian and in English, as Dijana says
/// them after a click on the Bar's time (step 615): "Petak, 4. decembar
/// 2026, 17:45 (UTC)."
fn date_words(secs: u64, zoned: bool) -> (&'static str, &'static str) {
    const DAYS_SR: [&str; 7] = ["Nedelja", "Ponedeljak", "Utorak", "Sreda", "Četvrtak", "Petak", "Subota"];
    const DAYS_EN: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    const MONTHS_SR: [&str; 12] = [
        "januar",
        "februar",
        "mart",
        "april",
        "maj",
        "jun",
        "jul",
        "avgust",
        "septembar",
        "oktobar",
        "novembar",
        "decembar",
    ];
    const MONTHS_EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    struct Buf {
        b: [u8; 80],
        n: usize,
    }
    impl core::fmt::Write for Buf {
        fn write_str(&mut self, t: &str) -> core::fmt::Result {
            let k = t.len().min(self.b.len() - self.n);
            self.b[self.n..self.n + k].copy_from_slice(&t.as_bytes()[..k]);
            self.n += k;
            Ok(())
        }
    }
    static mut SR: Buf = Buf { b: [0; 80], n: 0 };
    static mut EN: Buf = Buf { b: [0; 80], n: 0 };
    let days = (secs / 86_400) as i64;
    let (y, m, d) = civil(days);
    let wd = (days + 4).rem_euclid(7) as usize;
    let (h, mi) = (secs / 3600 % 24, secs / 60 % 60);
    use core::fmt::Write;
    // Only the display's one thread writes these, and only here.
    unsafe {
        let sr = &mut *core::ptr::addr_of_mut!(SR);
        let en = &mut *core::ptr::addr_of_mut!(EN);
        sr.n = 0;
        en.n = 0;
        let (zs, ze) = if zoned { ("lokalno", "local") } else { ("UTC", "UTC") };
        let _ = write!(sr, "{}, {}. {} {}, {:02}:{:02} ({}).", DAYS_SR[wd], d, MONTHS_SR[m as usize - 1], y, h, mi, zs);
        let _ = write!(en, "{}, {} {} {}, {:02}:{:02} ({}).", DAYS_EN[wd], d, MONTHS_EN[m as usize - 1], y, h, mi, ze);
        (core::str::from_utf8(&sr.b[..sr.n]).unwrap_or("?"), core::str::from_utf8(&en.b[..en.n]).unwrap_or("?"))
    }
}

/// The next language of the desk, from the time or the Neo menu: Dijana
/// says it, Neo DOS keeps it in ENVARC:lang, everything is drawn again.
fn next_language(desk: &mut Desk, dog: &mut Dijana) {
    desk.set_lang(lang::next());
    let (sr, en) = lang::name(lang::get());
    dog.say(lang_say(sr), en);
    dog.wake();
    let keys = [0x19].iter().chain(b"setenv save lang ".iter());
    for b in keys.chain(lang::word(lang::get()).as_bytes()).chain(b"\r") {
        let _ = neo_rt::type_to_console(FOCUS, *b);
    }
}
/// The keyboard layout the user picked (Alt+Shift, the Bar's switch) goes
/// to ENVARC:kbd through Neo DOS, as the language does: Neo DOS sets it
/// again at the next start (the owner's Cyrillic test, 9.12.2026).
fn keep_layout(layout: u64) {
    let word = ["us", "sr", "cyr"][layout.min(2) as usize];
    let keys = [0x19].iter().chain(b"setenv save kbd ".iter());
    for b in keys.chain(word.as_bytes()).chain(b"\r") {
        let _ = neo_rt::type_to_console(FOCUS, *b);
    }
}

/// What Dijana says for each language (Serbian side; Cyrillic is
/// transliterated when drawn).
fn lang_say(name: &'static str) -> &'static str {
    match name {
        "engleski" => "Jezik: engleski.",
        "srpski, latinica" => "Jezik: srpski, latinica.",
        "srpski, ćirilica" => "Jezik: srpski, ćirilica.",
        _ => "Jezik: srpski i engleski.",
    }
}

/// The Neo menu: opened by a click on Dijana's head and "Neo" at the left
/// end of the Bar; it opens upwards, over everything. A click on an item
/// does it and closes the menu; a click anywhere else only closes it.
fn neo_box_at() -> Rect {
    (0, desk_h() - 40, 70, 40)
}
/// Neo DOS first (the owner's report, 30.11.2026: a closed Neo DOS window
/// could not be called back).
/// The look item goes to the next look (Neo Silver, ICE, Roots), as Win+L
/// does (the owner's wish, 3.12.2026: the theme as a menu choice); its
/// words name the look it switches to.
/// The Roots backdrop and the Gramophone have items of their own (steps
/// 382 and 383; every new feature gets a menu item, the owner's rule of
/// 3.12.2026).
/// First steps starts the tour again (step 142).
/// Prefs (step 699): the row that was *Restart the computer* (through the
/// BIOS) now opens Prefs; the hard reset lives in Advanced Prefs
/// (`RESTART FULL`) and on left Shift + right Shift + Esc. The plain
/// Restart saves the state first and jumps back into Neo without the
/// firmware (steps 616 and 697).
const MENU_ITEMS: [(&str, &str); 13] = [
    ("Neo DOS", "Neo DOS"),
    ("O sistemu", "About"),
    ("Pomoć", "Help"),
    ("Obilazak", "First steps"),
    ("Izgled", "Look"),
    ("Izgled pri startu", "Look at start"),
    ("Jezik", "Language"),
    ("Pozadina", "Backdrop"),
    ("Hi Fi Sound Box", "Hi Fi Sound Box"),
    ("Ponovo pokreni Neo", "Restart Neo"),
    ("Laku noć", "Shut down"),
    ("Efekti", "Effects"),
    ("Podešavanja", "Prefs"),
];
const ITEM_H: i32 = 26;
const TOUR_ITEM: usize = 3;
const LOOK_ITEM: usize = 4;
/// The look chooser of step 148: LOOKMENU typed into Neo DOS, in front.
const LOOK_START_ITEM: usize = 5;
/// The desk's language (step 372): the next one, as a click on the time.
const LANG_ITEM: usize = 6;
const BACKDROP_ITEM: usize = 7;
const GRAMOPHONE_ITEM: usize = 8;
const RESTART_ITEM: usize = 9;
/// Effects (step 426): the next profile. Shown in the menu's first row, so
/// every other item keeps its place on the screen.
const EFFECTS_ITEM: usize = 11;
/// Prefs (step 699), below Restart (the row of the old Restart (BIOS)).
const PREFS_ITEM: usize = 12;
/// The items row by row: Effects first, Restart, Prefs
/// and Shut down last.
const MENU_ORDER: [usize; 13] = [EFFECTS_ITEM, 0, 1, 2, 3, 4, 5, 6, 7, 8, RESTART_ITEM, PREFS_ITEM, RESTART_ITEM + 1];
/// The row an item is drawn in, and the item in a row.
fn menu_row(i: usize) -> usize {
    MENU_ORDER.iter().position(|&k| k == i).unwrap_or(i)
}
fn menu_at() -> Rect {
    (4, desk_h() - 41 - 4 - (ITEM_H * MENU_ITEMS.len() as i32 + 8), menu_w(), ITEM_H * MENU_ITEMS.len() as i32 + 8)
}

/// What is drawn again when the menu opens or closes: it, its shadow and
/// its button.
fn menu_area() -> Rect {
    let (x, y, w, h) = menu_at();
    union((x, y, w + 4, h + 5), neo_box_at())
}

/// The Neo menu as wide as its longest item (the owner's S-162 report:
/// in both languages the items were cut off), at least 300 pixels.
fn menu_w() -> i32 {
    let both = lang::get() == lang::BOTH;
    let longest = (0..MENU_ITEMS.len())
        .map(|i| {
            let (sr, en) = (menu_word(i, MENU_ITEMS[i].0), MENU_ITEMS[i].1);
            let (a, b) = (neo_gfx::text_width(sr.as_str(), 1), neo_gfx::text_width(en, 1));
            if both {
                a + neo_gfx::text_width(" · ", 1) + b
            } else {
                a.max(b)
            }
        })
        .max()
        .unwrap_or(0);
    (longest + 34).max(300).min(desk_w() - 8)
}
static MENU_OPEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The menu item at a point, if the point is on one.
fn menu_item((px, py): (i32, i32)) -> Option<usize> {
    let (x, y, w, _) = menu_at();
    // Beside the menu there is no row: the row is looked up only inside it
    // (a click above the menu used to end the desk, found in round 100).
    if !(x..x + w).contains(&px) || py < y + 4 {
        return None;
    }
    MENU_ORDER.get(((py - y - 4) / ITEM_H) as usize).copied()
}

/// Rounded menus (step 696, the rest): the Neo menu, the menu bar's
/// menus, their submenus and the right-click menus get the same small arc
/// as the windows in the looks that round (not ICE, Grey Office and the
/// other square looks, and not with the Off profile). `keep` saves what
/// is under the four corners before the menu is drawn; when the drawing
/// ends (also on an early return) the corners are put back and the arc's
/// edge is drawn.
/// `MENU SET ROUND OFF` keeps the menus square in every look.
/// Event scripts allowed (`EVENTS ON`), and a script for the screen
/// saver's start in DH0:s/on-blank (round 74, step 770).
static EVENTS_ON: AtomicBool = AtomicBool::new(true);
static BLANK_EVENT: AtomicBool = AtomicBool::new(false);
static MENU_ROUND: AtomicBool = AtomicBool::new(true);
/// Steps 1433 and 1601: how Quill opens documents (Prefs › Language and
/// keyboard, `MENU SET QUILLVIEW`): 0 the page, 1 the draft, 2 the marks;
/// four bits up its style set, four more the ruler's unit.
static QUILL: AtomicU64 = AtomicU64::new(0);
/// Step 617: the button set of Neo Kit programs (Prefs › Look shows it).
static BUTTON_SET: AtomicU64 = AtomicU64::new(0);
struct Rounded<'a> {
    s: &'a Screen,
    r: Rect,
    under: Option<[u32; effects::CORNER_PIXELS]>,
}
impl<'a> Rounded<'a> {
    fn keep(s: &'a Screen, r: Rect) -> Self {
        let on = MENU_ROUND.load(Ordering::Relaxed) && effects::rounds(square_look());
        let under = on.then(|| {
            let mut u = [0u32; effects::CORNER_PIXELS];
            effects::corner_cut(r, |n, px, py| u[n] = s.get(px, py));
            u
        });
        Rounded { s, r, under }
    }
}
impl Drop for Rounded<'_> {
    fn drop(&mut self) {
        if let Some(u) = self.under {
            effects::corner_cut(self.r, |n, px, py| self.s.put(px, py, u[n]));
            effects::corner_edge(self.s, self.r, pal().line);
        }
    }
}

fn menu(s: &Screen) {
    if !MENU_OPEN.load(Ordering::Relaxed) {
        return;
    }
    let (x, y, w, h) = menu_at();
    s.rect(x + 4, y + 5, w, h, mix(pal().wall_bottom, 0, 1, 2));
    let _round = Rounded::keep(s, (x, y, w, h));
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    for (i, (sr, en)) in MENU_ITEMS.iter().enumerate() {
        let iy = y + 4 + menu_row(i) as i32 * ITEM_H;
        if i == RESTART_ITEM {
            // Restart, Prefs and Shut down, apart from the rest.
            s.rect(x + 6, iy - 1, w - 12, 1, pal().line);
        }
        if roots::on() {
            // Roots icons (step 382): a crate of records, a mixing desk
            // knob, a palm, a 7-inch single.
            match i {
                0 => roots::crate_icon(s, x + 6, iy + 6),
                LOOK_ITEM => roots::knob(s, x + 6, iy + 6),
                BACKDROP_ITEM => roots::palm(s, x + 6, iy + 6),
                GRAMOPHONE_ITEM => roots::single(s, x + 6, iy + 6),
                _ => {}
            }
        }
        let word = menu_word(i, sr);
        lang::draw(s, x + 22, iy + 5, (word.as_str(), en), pal().ink, pal().muted);
    }
}

/// A Neo menu item's Serbian words with what it switches to:
/// "Izgled: ICE · Look", "Pozadina: Vinil · Backdrop", "Jezik: EN · Language".
fn menu_word(i: usize, sr: &str) -> lang::Txt {
    let mut word = lang::Txt::new();
    word.push(sr);
    let to = match i {
        LOOK_ITEM => Some(LOOK_NAMES[next_look() as usize].0),
        BACKDROP_ITEM if roots::on() => Some(roots::BACKDROP_NAMES[roots::next_backdrop() as usize].0),
        BACKDROP_ITEM if srbija::on() => Some(srbija::BACKDROP_NAMES[srbija::next_backdrop() as usize].0),
        LANG_ITEM => Some(lang::short(lang::next())),
        EFFECTS_ITEM => Some(effects::name(effects::next()).0),
        _ => None,
    };
    if let Some(to) = to {
        word.push(": ");
        word.push(to);
    }
    word
}

// The menu bar at the top of the screen (step 614, the owner, 3.12.2026:
// "Da li cemo imati amiga/mek meni gore?"). Neo, Window, View and Help
// pull down from it; a click opens one, or, the Amiga way, hold the right
// button on the bar, move to an item and let go. On the right the front
// window's name. `SETENV SAVE menubar off` (or its own item) keeps the Bar
// alone. Inspired by: the Workbench screen title bar menus (Amiga, 1985),
// the Macintosh menu bar (1984), GEM (Atari ST, 1985).
static MBAR_ON: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(true);
/// The menu pulled down: its number + 1, or 0.
static MBAR_OPEN: AtomicU64 = AtomicU64::new(0);
const MBAR_H: i32 = 24;
/// What a menu bar item does: a Neo menu item, a window's menu item for
/// the front window, or the menu bar itself off.
#[derive(Clone, Copy, PartialEq)]
enum MAct {
    Neo(usize),
    Win(usize),
    BarOff,
    /// Речник (step 597): the dictionary's page on the desk.
    Recnik,
    /// The look chooser (step 438).
    Looks,
    /// A command typed into Neo DOS, in front: NET (step 625), GFX (step
    /// 333).
    Dos(&'static str, (&'static str, &'static str)),
    /// *Neo SysInfo* (step 422): BENCH's bars, or BENCH run first.
    SysInfo,
    /// The Caretaker (steps 207 to 209): tasks and temperature.
    Caretaker,
    /// Help › This program (step 733): the short help of the window in
    /// front, as F1.
    HelpThis,
    /// Help › Manual for this program (round 42): Quill and NeoFilm open
    /// their chapter over the window (F2); others get the short help.
    ManualThis,
    /// Screen picture › Take a picture now (false) / Record video (true):
    /// as Win+Shift+P and Win+Shift+R (the owner, 24 December 2026).
    Grab(bool),
    /// A group (step 1375): its submenu, `MGROUPS[k]`.
    Sub(usize),
    /// An expert item (step 1375): shown only with *Expert items* on
    /// (More options…, `MENU SET EXPERT ON`), as step 1217's switch.
    X(&'static MAct),
    /// The Prefs window with its icons (step 789's window, the owner, 24
    /// December 2026: "kao kontrol panel ili Amiga preferences").
    Prefs,
    /// More options… (step 1376): the Prefs window on its Menus icon.
    More,
    /// Usual order (step 1414): below the favourites, one click back to
    /// the menus as they were, the learning off.
    Usual,
}

// The menus in groups (step 1375, the owner, 24 December 2026: "Opcije su
// dobre, ali nepregledne i bez jasnog grupisanja"; the grouping he
// confirmed is docs/MENU-GROUPING.md). Each menu keeps a few items on top,
// the rest in groups that open to the side; rare items are expert items.
// Inspired by: Workbench submenus (Amiga, 1985), MagicMenu (Amiga, 1993),
// the Macintosh hierarchical menus (System 7, 1991).
const MGROUPS: [((&str, &str), &[MAct]); 23] = [
    // 0-6: Neo.
    (
        ("Računar", "Computer"),
        &[
            MAct::SysInfo,
            MAct::Caretaker,
            MAct::Dos("clean", ("Domar › Čišćenje (CLEAN)", "Caretaker › Cleaning (CLEAN)")),
            MAct::Dos("tasks groups", ("Domar › Grupe zadataka", "Caretaker › Task groups")),
            MAct::Dos("hwcheck", ("Ovaj računar", "This computer")),
            // Step 860: every device by class, live (neo-hw.library).
            MAct::Dos("hw", ("Uređaji (HW)", "Devices (HW)")),
            MAct::Dos("drivers", ("Drajveri i firmver", "Drivers and firmware")),
            // Step 868: the sound cards view and test.
            MAct::Dos("sound cards", ("Zvučne karte", "Sound cards")),
            MAct::X(&MAct::Dos("libstat", ("Biblioteke (LIBS:)", "Libraries (LIBS:)"))),
            MAct::X(&MAct::Dos("profile", ("Profil procesora", "Processor profile"))),
            MAct::X(&MAct::Dos("level", ("Nivo računara (LEVEL)", "This PC's level (LEVEL)"))),
            // Step 1070 (GEOS G5): beginner, intermediate or advanced.
            MAct::Dos(
                "level user",
                ("Moj nivo (početnik, srednji, napredni)", "My level (beginner, intermediate, advanced)"),
            ),
        ],
    ),
    (
        ("Diskovi", "Disks"),
        &[
            MAct::Dos("mount", ("Diskovi i stikovi", "Disks and sticks")),
            // Steps 226, 764 and 773: the Drawer, its hidden files and its link.
            MAct::Dos("drawer DH0: go", ("Fioka DH0: sa ikonama (DRAWER)", "Drawer DH0: as icons (DRAWER)")),
            MAct::Dos("drawer link", ("Fioka › Kopiraj vezu", "Drawer › Copy link")),
            MAct::X(&MAct::Dos("drawer hidden on", ("Fioka › Pokaži skrivene fajlove", "Drawer › Show hidden files"))),
            MAct::X(&MAct::Dos("drawer hidden off", ("Fioka › Sakrij skrivene fajlove", "Drawer › Hide hidden files"))),
            MAct::Dos("part", ("Particije (PART)", "Partitions (PART)")),
            MAct::Dos("iostat", ("Brzina diskova", "Disk speed")),
            MAct::Dos("diskhealth", ("Zdravlje diska (DISKHEALTH)", "Disk health (DISKHEALTH)")),
            // Step 763: an image to a whole stick, checked.
            MAct::Dos("image", ("Upiši sliku na USB stik… (IMAGE WRITE)", "Write image to USB stick… (IMAGE WRITE)")),
            // Steps 869 and 870: disc images (neo-disc.library).
            MAct::Dos("disc", ("Slike diskova (DISC)", "Disc images (DISC)")),
            MAct::Dos("disc mount", ("Slika diska kao CD0:", "Disc image as CD0:")),
            MAct::Dos("zip", ("ZIP arhive (ZIP)", "ZIP archives (ZIP)")),
            MAct::X(&MAct::Dos(
                "rescue gpt check nvme",
                ("Spas tabele particija (SPAS)", "Partition table rescue (RESCUE)"),
            )),
        ],
    ),
    (
        ("Mreža", "Network"),
        &[
            MAct::Dos("net", ("Mreža", "Network")),
            MAct::Dos("wifi", ("Wi-Fi (WIFI)", "Wi-Fi (WIFI)")),
            MAct::Dos("bluetooth", ("Bluetooth (BLUETOOTH)", "Bluetooth (BLUETOOTH)")),
            MAct::Dos("offline", ("Dan bez mreže", "Offline day")),
            MAct::X(&MAct::Dos("ntp", ("Sat sa mreže (NTP)", "Clock from the network (NTP)"))),
        ],
    ),
    (
        ("Popravi i proveri", "Fix and check"),
        &[
            // Step 1212: one entry to fix the computer, the checks under it.
            MAct::Dos("fixit", ("Popravi računar", "Fix my computer")),
            MAct::Dos("syscheck", ("Provera sistema", "Check the system")),
            MAct::Dos("whatnow", ("Šta sad? (posle greške)", "What now? (after an error)")),
            MAct::Dos("undo list", ("Poništi… (Win+U)", "Undo… (Win+U)")),
            MAct::X(&MAct::Dos("freeze", ("Zamrzni program (FREEZE)", "Freeze a program (FREEZE)"))),
            MAct::X(&MAct::Dos("secureboot", ("Lanac poverenja (Secure Boot)", "Chain of trust (Secure Boot)"))),
        ],
    ),
    (
        ("Instalacija i osvežavanje", "Install and update"),
        &[
            // Steps 279, 280 and 342: Renewal and going back.
            MAct::Dos("renewal", ("Obnova (šta donosi osvežavanje)", "Renewal (what an update brings)")),
            MAct::Dos("renewal do", ("Obnova › Osveži", "Renewal › Update")),
            MAct::Dos("renewal back", ("Obnova › Vrati raniju verziju", "Renewal › Go back")),
            MAct::Dos("install update", ("Osveži instalirani Neo", "Update the installed Neo")),
            MAct::Dos("install update flash", ("Osveži Neo sa fleša", "Update Neo from a flash stick")),
            MAct::Dos("install groups", ("Šta da instaliram (grupe)", "What to install (groups)")),
            MAct::X(&MAct::Dos("install plan", ("Instaliraj (plan)", "Install (plan)"))),
            MAct::X(&MAct::Dos("install check", ("Instalirani Neo (provera)", "Installed Neo (check)"))),
        ],
    ),
    (
        ("Pokretanje računara", "Starting the PC"),
        &[
            MAct::Dos("startup list", ("Šta se pokreće na startu", "What runs at start")),
            MAct::Dos("speed budget", ("Brzina starta (SPEED)", "Start speed (SPEED)")),
            MAct::Dos("dualboot", ("Windows i Linux pored Nea", "Windows and Linux beside Neo")),
            // Step 1563.
            MAct::Dos("suitcase", ("Dolazim sa… (SUITCASE)", "I'm coming from… (SUITCASE)")),
            // Step 806: the start menu in the Neo look or the classic one.
            MAct::Dos(
                "dualboot menu switch",
                ("Izgled menija za start (Neo / klasičan)", "Start menu look (Neo / classic)"),
            ),
            // Step 757: a full restart through the BIOS, so the PC comes
            // to the start menu, where Windows is one entry.
            MAct::Dos(
                "restart full",
                ("Restartuj računar (ceo, pa start meni)", "Restart the PC (all of it, to the start menu)"),
            ),
            // Round 107: into the firmware's own settings.
            MAct::Dos("restart bios", ("Otvori BIOS podešavanja (restart)", "Open the BIOS settings (restart)")),
            MAct::X(&MAct::Dos("startup", ("Start skripte (STARTUP)", "Start scripts (STARTUP)"))),
            MAct::X(&MAct::Dos("dualboot list", ("UEFI spisak za pokretanje", "UEFI boot list"))),
        ],
    ),
    (
        ("Alati", "Tools"),
        &[
            // Steps 1067, 1066 (GEOS G2, G1): desk accessories, scrap albums.
            MAct::Dos("accessory", ("Pomoćni programi", "Desk accessories")),
            // Steps 1505 and 1506.
            MAct::Dos("hands", ("Tastatura i miš…", "Keyboard and mouse…")),
            MAct::Dos("clips album", ("Albumi isečaka", "Scrap albums")),
            // Step 852: Guides (neo-guide.library); step 821: Notes.
            MAct::Dos("wizard", ("Vodiči…", "Guides…")),
            MAct::Dos("note list", ("DreamCatcher › Beleške (Win+D)", "DreamCatcher › Notes (Win+D)")),
            MAct::Dos("basic", ("Neo BASIC", "Neo BASIC")),
            // Step 1689.
            MAct::Dos("chart", ("Grafikon (CHART)", "Chart (CHART)")),
            MAct::X(&MAct::Dos("lux", ("Radnje programa (LUX)", "Program actions (LUX)"))),
            MAct::X(&MAct::Dos("link", ("Napravi link (LINK)", "Make a link (LINK)"))),
            // Steps 245 to 247: assigns (the menu had ASSIGN twice).
            MAct::X(&MAct::Dos("assign", ("Dodele i fascikle (ASSIGN)", "Assigns and folders (ASSIGN)"))),
            MAct::X(&MAct::Dos("filenote list", ("Beleške fajlova (FILENOTE)", "File notes (FILENOTE)"))),
            MAct::X(&MAct::Dos("charset", ("Kodne strane (CHARSETCONVERT)", "Code pages (CHARSETCONVERT)"))),
            // Step 1667.
            MAct::X(&MAct::Dos("filters", ("Formati dokumenata (FILTERS)", "Document formats (FILTERS)"))),
            MAct::X(&MAct::Dos("events", ("Skripte događaja (EVENTS)", "Event scripts (EVENTS)"))),
        ],
    ),
    // 7-12: View.
    (
        ("Izgled", "Look"),
        &[
            MAct::Neo(LOOK_START_ITEM),
            MAct::Dos("theme central", ("Centrala tema", "Theme Central")),
            MAct::Dos("era", ("Vremeplov izgleda", "Time machine of looks")),
            MAct::Dos("setenv save look starke", ("Izgled › Starke", "Look › Starke")),
            MAct::Dos("setenv save look bright", ("Izgled › Svetlo okno", "Look › Bright Pane")),
            MAct::Dos("setenv save look firstdesk", ("Izgled › Prvi sto", "Look › First Desk")),
            MAct::Dos("setenv save look candy", ("Izgled › Ratluk", "Look › Candy")),
            MAct::Dos("setenv save look neon", ("Izgled › Noćni neon", "Look › Night Neon")),
            MAct::Dos("setenv save look kidsoft", ("Izgled › Meko za decu", "Look › Kids Soft")),
            // Step 1437: every look has its own icon set.
            MAct::Dos("icons set look", ("Ikone › Prate izgled", "Icons › Follow the look")),
            MAct::Dos("icons sets", ("Ikone › Svi setovi (ICONS SETS)", "Icons › All sets (ICONS SETS)")),
            MAct::Dos("icons edit", ("Ikone › Uredi boje… (ICONS EDIT)", "Icons › Edit colours… (ICONS EDIT)")),
            // Round 86 (1436 to 1438): the 60 icons, mixing, back to factory.
            MAct::Dos("icons list", ("Ikone › Spisak svih 60 (ICONS LIST)", "Icons › All 60 (ICONS LIST)")),
            MAct::Dos(
                "icons size next",
                ("Ikone › Veće na stolu (ICONS SIZE)", "Icons › Bigger on the desk (ICONS SIZE)"),
            ),
            MAct::X(&MAct::Dos(
                "icons mix",
                ("Ikone › Mešanje po grupama (ICONS MIX)", "Icons › Mix by group (ICONS MIX)"),
            )),
            MAct::X(&MAct::Dos(
                "theme reset",
                ("Ikone › Fabrički (THEME RESET)", "Icons › Back to factory (THEME RESET)"),
            )),
            MAct::X(&MAct::Dos("look", ("Izgledi i njihove boje (LOOK)", "Looks and their colours (LOOK)"))),
            MAct::X(&MAct::Dos("theme show", ("Tema iz fajla", "Theme file"))),
            MAct::X(&MAct::Dos("pointer edit", ("Uređivač pokazivača", "Pointer editor"))),
        ],
    ),
    (
        ("Radna površina", "Desk"),
        &[
            MAct::Neo(BACKDROP_ITEM),
            MAct::Dos("room", ("Soba 2.5D (fajlovi kao predmeti)", "Room 2.5D (files as objects)")),
            MAct::Dos("resident next", ("Stanar (sledeći)", "Resident (next)")),
            MAct::Dos("desk pages 3", ("Tri strane: Rad · Omiljeno · Igra", "Three pages: Work · Favourites · Play")),
            MAct::Dos("desk pages 1", ("Jedna strana radne površine", "One desk page")),
            MAct::Dos("clock digital", ("Sat › Brojevi na preklop", "Clock › Flip counter")),
            MAct::Dos("clock analog", ("Sat › Kazaljke", "Clock › Dial")),
            MAct::Dos("meter gauges", ("Merač › Kazaljka (uklj/isklj)", "Meter › Dial (on/off)")),
            MAct::Dos("quick", ("Brzi panel (Win+A)", "Quick panel (Win+A)")),
            MAct::Dos("zen", ("Neo Zen", "Neo Zen")),
            MAct::BarOff,
        ],
    ),
    (
        ("Pokret i zvuk", "Motion and sound"),
        &[
            MAct::Neo(EFFECTS_ITEM),
            MAct::Dos("effects fewer", ("Animacije: manje", "Animations: fewer")),
            MAct::Dos("effects more", ("Animacije: više", "Animations: more")),
            MAct::Dos("anim", ("Animacija izgleda", "The look's animation")),
            MAct::Dos("soundset auto", ("Zvuci izgleda", "The look's sounds")),
            // Step 1471: a quiet bed of sound.
            MAct::Dos("ambient toggle", ("Ambijentalni zvuk (uklj/isklj)", "Ambient sound (on/off)")),
            // Step 1470: the sound font's own window.
            MAct::Dos("soundfont edit", ("Uredi zvučni font…", "Edit the sound font…")),
            MAct::Dos("saver test", ("Čuvar ekrana (proba)", "Screen saver (try)")),
            // Step 875: the goodbye screens on shutting down.
            MAct::Dos("goodbye", ("Ekrani za rastanak", "Goodbye screens")),
        ],
    ),
    (
        ("Ekran", "Screen"),
        &[
            MAct::Grab(false),
            MAct::Grab(true),
            MAct::Dos("grab to", ("Snimak ekrana › Gde (Win+Shift+P)", "Screen picture › Where (Win+Shift+P)")),
            MAct::Dos("gfx", ("Ekran i grafička kartica", "Screen and card")),
            MAct::Dos("gfx mode", ("Mod ekrana", "Screen mode")),
            // Step 1396: the desk at 100, 125, 150, 175 or 200 %.
            MAct::Dos("scale", ("Veličina (100, 125, 150 %)", "Size (100, 125, 150 %)")),
            // Step 1260: the Arc card shows pictures by flips, a try.
            MAct::X(&MAct::Dos(
                "gfx flip",
                ("Slika bez cepanja: o probi (Intel Arc)", "Picture without tearing: about the try (Intel Arc)"),
            )),
            MAct::X(&MAct::Dos(
                "gfx flip go",
                ("Slika bez cepanja: proba, 5 sekundi", "Picture without tearing: the try, 5 seconds"),
            )),
            MAct::X(&MAct::Dos("gfx card", ("Profil grafičke kartice", "Graphics card profile"))),
        ],
    ),
    (
        ("Jezik i pismo", "Language and script"),
        &[
            MAct::Dos("locale", ("Jezik i datumi (LOCALE)", "Language and dates (LOCALE)")),
            MAct::Dos("fonts", ("Fontovi (FONTS)", "Fonts (FONTS)")),
            MAct::Dos("spell list", ("Pravopis (česte greške)", "Spelling (common mistakes)")),
        ],
    ),
    (
        ("Za stare izglede", "Retro touches"),
        &[
            MAct::Dos("trust on", ("Boje poverenja", "Trust colours")),
            MAct::Dos("ice stipple on", ("ICE › Šara na stolu", "ICE › Desk stipple")),
            MAct::Dos("clash", ("Spectrum › CLASH", "Spectrum › CLASH")),
        ],
    ),
    // 13-16: Programs.
    (
        ("Hi Fi Sound Box", "Hi Fi Sound Box"),
        &[
            MAct::Neo(GRAMOPHONE_ITEM),
            // Steps 310, 311: Disc mode in its own window.
            MAct::Dos("soundbox", ("Hi Fi Sound Box · Disk (prozor)", "Hi Fi Sound Box · Disc (window)")),
            // Step 1346.
            MAct::Dos("radio", ("Radio · srpske stanice", "Radio · Serbian stations")),
            // Steps 885, 886, 888.
            MAct::Dos("production", ("Napravi muziku (Produkcija)", "Make music (Production)")),
            // Step 889.
            MAct::Dos("catch", ("Snimi zvuk (Sonic Catcher)", "Record sound (Sonic Catcher)")),
            // Steps 867, 871, 872: Gramophone's Edit mode and the synths.
            MAct::Dos("talas", ("Uredi zvuk (Talas)", "Edit sound (Wave)")),
            MAct::Dos("ritam play", ("Ritam 8", "Ritam 8")),
            MAct::Dos("sound map", ("Mapa zvuka", "Sound map")),
            MAct::Dos("concert on", ("Koncert", "Concert")),
            MAct::X(&MAct::Dos("talas marks", ("Markeri i regioni (Talas)", "Markers and regions (Wave)"))),
        ],
    ),
    (
        ("Pisanje i brojevi", "Writing and numbers"),
        &[
            MAct::Dos("quill open DH0:Documents/Beleska.md", ("Pero (piši)", "Quill (write)")),
            MAct::Dos("quill new template dopis", ("Pero: dopis iz šablona", "Quill: official letter from a template")),
            // Round 107: the file requester, on any disk.
            MAct::Dos("quill open", ("Pero: otvori dokument…", "Quill: open a document…")),
            MAct::Dos("quill", ("Pero (tekst, Markdown, izvoz)", "Quill (text, Markdown, export)")),
            MAct::Dos("sheet", ("Tablica (CSV sa formulama)", "Sheet (CSV with formulas)")),
            MAct::Dos("calendar", ("Kalendar i praznici", "Calendar and holidays")),
            MAct::Dos("clips", ("Isečci (CLIPS)", "Clips (CLIPS)")),
            // Steps 1423-1426: the day, sums and the status strip.
            MAct::Dos("today", ("Danas (zadaci i rad)", "Today (tasks and work)")),
            MAct::Dos("assist", ("Šta čeka (POMOZI, bez modela)", "What waits (ASSIST, no model)")),
            MAct::Dos("colour", ("Birač boja i pipeta (BOJA)", "Colour picker and pipette (COLOUR)")),
            MAct::Dos("rate", ("Kursevi (KURS, upisani rukom)", "Rates (RATE, typed by hand)")),
            MAct::Dos("lights", ("Traka stanja (SVETLA)", "Status strip (LIGHTS)")),
        ],
    ),
    (
        ("Slike i znanje", "Pictures and knowledge"),
        &[
            // Step 739: JPEG photos (neo-jpeg.library, jpeg.datatype).
            // Steps 740 and 742: Snaps, the camera's program.
            MAct::Dos("snaps", ("Snaps · kamera (Win+Shift+C)", "Snaps · camera (Win+Shift+C)")),
            MAct::Dos("snaps film", ("Kamera › Film", "Camera › Film")),
            MAct::Dos("snaps stopmotion", ("Kamera › Stop-motion", "Camera › Stop motion")),
            MAct::Dos("snaps lapse", ("Kamera › Ubrzano", "Camera › Time-lapse")),
            MAct::Dos("snaps notebook", ("Kamera › Sveska", "Camera › Notebook")),
            MAct::Dos("jpeg test", ("Fotografije › Proba JPEG-a", "Photos › JPEG test")),
            // Steps 1092, 1093: NeoFilm's own window.
            MAct::Dos("film", ("NeoFilm (montaža)", "NeoFilm (cutting)")),
            // Step 748: the Knowledge Library, Neo's own ZIM first.
            MAct::Dos("know boot:tools/neo-znanje.zim", ("Biblioteka znanja (KNOW)", "Knowledge Library (KNOW)")),
            MAct::Dos("treasury", ("Riznica › Polica", "Treasury › Shelf")),
        ],
    ),
    (
        ("Uređaji", "Devices"),
        &[
            // Steps 708 to 711, 630, 721, 751: printers.
            MAct::Dos("printers", ("Štampači", "Printers")),
            MAct::Dos("print test to ram:probna.pcl", ("Štampači › Probna strana (PCL)", "Printers › Test page (PCL)")),
            MAct::Dos("printstatus", ("Štampači › Stanje (PRINTSTATUS)", "Printers › Status (PRINTSTATUS)")),
            MAct::Dos("scan", ("Skener (SCAN, eSCL)", "Scanner (SCAN, eSCL)")),
            // Steps 738 and 741: webcams and who may use them.
            MAct::Dos("camera", ("Kamera i dozvole (CAMERA)", "Camera and permissions (CAMERA)")),
            MAct::Dos("energy", ("Merač › Energija (W)", "Meter › Energy (W)")),
            MAct::X(&MAct::Dos(
                "print test to ram:probna.pxl xl",
                ("Štampači › Probna strana (PCL XL)", "Printers › Test page (PCL XL)"),
            )),
            MAct::X(&MAct::Dos(
                "print test to ram:probna.pwg ipp",
                ("Štampači › Probna strana (IPP)", "Printers › Test page (IPP)"),
            )),
        ],
    ),
    // 17-20: Help (headings in the menu, no submenus).
    (
        ("Pomoć", "Help"),
        &[
            // Step 733: the short help of the program in front (F1).
            MAct::HelpThis,
            MAct::ManualThis,
            MAct::Neo(2),
            // Step 921: one search across the system.
            MAct::Dos("find all", ("Traži svuda… (Win+Space)", "Search everywhere… (Win+Space)")),
        ],
    ),
    // Step 1434: every lesson in a window too (Help › Lessons).
    (
        ("Učenje", "Learning"),
        &[
            MAct::Neo(TOUR_ITEM),
            MAct::Recnik,
            MAct::Dos("thumb", ("Sličice", "Thumbnails")),
            MAct::Dos("lessons", ("Lekcije…", "Lessons…")),
        ],
    ),
    (
        ("Kad nešto ne radi", "When something goes wrong"),
        &[
            MAct::Dos("guru", ("Poslednji pad (GURU)", "Last crash (GURU)")),
            // Step 813: a bug report, written, never sent.
            MAct::Dos("bugreport", ("Prijavi grešku…", "Report a bug…")),
        ],
    ),
    // Step 876: About Voyager, the homage.
    // Step 765: what this release brings (WHATSNEW), and the Generalka.
    (
        ("O…", "About…"),
        &[
            MAct::Dos("whatsnew", ("Šta je novo u ovom izdanju", "What is new in this release")),
            MAct::Dos("voyager", ("O Putniku (Voyager)", "About Voyager (Putnik)")),
        ],
    ),
    // 21: Programs (steps 1378 and 1379): the first Neo game and the awards.
    (
        ("Igre i odličja", "Games and awards"),
        &[
            MAct::Dos("arena22", ("Arena 22: Prvi dan", "Arena 22: Day One")),
            MAct::Dos("trophy list", ("Moja odličja (TROPHY)", "My awards (TROPHY)")),
            MAct::X(&MAct::Dos("arena22 upgrade", ("Arena 22: dvanaest nadogradnji", "Arena 22: the twelve upgrades"))),
            MAct::X(&MAct::Dos("arena22 droids", ("Arena 22: droidi", "Arena 22: the droids"))),
            MAct::X(&MAct::Dos("arena22 weapon", ("Arena 22: oružje", "Arena 22: the weapons"))),
            MAct::X(&MAct::Dos("arena22 breaks", ("Arena 22: šta se ruši", "Arena 22: what breaks"))),
            MAct::X(&MAct::Dos("arena22 bench", ("Arena 22: proba brzine (BENCH)", "Arena 22: speed test (BENCH)"))),
            // Step 797: the games' sound.
            MAct::Dos("gamesound test", ("Proba zvuka igara (GAMESOUND)", "Game sound test (GAMESOUND)")),
            MAct::Dos("gamesound headphones", ("Zvuk igara: slušalice", "Game sound: headphones")),
            MAct::Dos("gamesound speakers", ("Zvuk igara: zvučnici", "Game sound: speakers")),
            MAct::X(&MAct::Dos("gamesound list", ("Zvuci igara: spisak", "Game sounds: the list"))),
            MAct::X(&MAct::Dos("gamesound onscreen on", ("Zvuk igara i na ekranu", "Game sound on the screen too"))),
            MAct::X(&MAct::Dos("gamesound off", ("Zvuk igara: isključen", "Game sound: off"))),
        ],
    ),
    // 22: Help › Testing (step 691, round 60; the owner: a debug menu with
    // the test tasks, the tester's desk and a bug report).
    (
        ("Testiranje", "Testing"),
        &[
            MAct::Dos("tester window", ("Zadaci za test (lista)", "Test tasks (list)")),
            MAct::Dos("tester window", ("Testerski sto", "Tester's desk")),
            MAct::Dos("tester window report", ("Prijavi grešku testera", "Tester's bug report")),
            MAct::Dos("tester export", ("Izvoz rezultata na USB", "Export the results to USB")),
            MAct::X(&MAct::Dos("tester go", ("Zadatak po zadatak (Neo DOS)", "Task by task (Neo DOS)"))),
        ],
    ),
];

/// The menus on the bar: the title, the items on top (groups as
/// `MAct::Sub`), and whether its groups are always shown in place, as
/// headings (Help: ten items need no submenus).
const MBAR: [((&str, &str), &[MAct], bool); 5] = [
    (
        ("Neo", "Neo"),
        &[
            MAct::Neo(1),
            MAct::Neo(0),
            MAct::Prefs,
            MAct::Sub(0),
            MAct::Sub(1),
            MAct::Sub(2),
            MAct::Sub(3),
            MAct::Sub(4),
            MAct::Sub(5),
            MAct::Sub(6),
            MAct::Neo(RESTART_ITEM),
            // Step 900: log off (the log off screen, then the lock).
            MAct::Dos("logoff", ("Odjavi se…", "Log off…")),
            MAct::Neo(RESTART_ITEM + 1),
            MAct::More,
        ],
        false,
    ),
    (
        ("Prozor", "Window"),
        &[
            MAct::Win(0),
            MAct::Win(1),
            MAct::Win(2),
            MAct::Win(4),
            MAct::Win(3),
            MAct::Dos("windows all", ("Svi prozori (Win+Tab)", "All windows (Win+Tab)")),
            // Snap layouts (step 1420); the halves are Win+arrows.
            MAct::Dos("window snap left", ("Uz levu ivicu (Win+levo)", "To the left half (Win+Left)")),
            MAct::Dos("window snap right", ("Uz desnu ivicu (Win+desno)", "To the right half (Win+Right)")),
            MAct::Dos("window layout two", ("Raspored: dva jedan pored drugog", "Layout: two side by side")),
            MAct::Dos("window layout three", ("Raspored: tri kolone", "Layout: three columns")),
            MAct::Dos("window layout big", ("Raspored: jedan veliki, dva mala", "Layout: one large, two small")),
            MAct::Dos("window layout four", ("Raspored: četiri četvrtine", "Layout: four quarters")),
        ],
        false,
    ),
    (
        ("Prikaz", "View"),
        &[
            MAct::Neo(LOOK_ITEM),
            MAct::Looks,
            MAct::Neo(LANG_ITEM),
            MAct::Sub(7),
            MAct::Sub(8),
            MAct::Sub(9),
            MAct::Sub(10),
            MAct::Sub(11),
            MAct::X(&MAct::Sub(12)),
            MAct::More,
        ],
        false,
    ),
    (
        ("Programi", "Programs"),
        &[
            MAct::Sub(13),
            MAct::Sub(14),
            MAct::Sub(15),
            MAct::Sub(16),
            MAct::Sub(21),
            // Step 992: the settings of the program in front, in place.
            MAct::Dos("prefs here", ("Podešavanja ovog programa (Win+,)", "Settings of this program (Win+,)")),
            MAct::More,
        ],
        false,
    ),
    (("Pomoć", "Help"), &[MAct::Sub(17), MAct::Sub(18), MAct::Sub(19), MAct::Sub(22), MAct::Sub(20), MAct::More], true),
];
/// The narrowest a pulled-down menu is.
const MBAR_MENU_W: i32 = 200;

// The menus' own settings (steps 1375 to 1377): More options… (the Prefs
// window on its Menus icon) or `MENU SET` in Neo DOS, kept in ENVARC:.
/// Groups in place, as headings, instead of submenus.
static MENU_FLAT: AtomicBool = AtomicBool::new(false);
/// Expert items shown (step 1217's switch, for the menus).
static MENU_EXPERT: AtomicBool = AtomicBool::new(false);
/// Command names in brackets shown: "Particije (PART)".
static MENU_NAMES: AtomicBool = AtomicBool::new(false);
/// Shortcuts in brackets shown: "Poništi… (Win+U)".
static MENU_KEYS: AtomicBool = AtomicBool::new(true);
/// A submenu opens when the pointer comes over its group, not only on a
/// click.
static MENU_HOVER: AtomicBool = AtomicBool::new(false);
/// How many favourites at the top of a menu (step 1377), 0 to 5.
static MENU_FAVS: AtomicU64 = AtomicU64::new(3);
/// Groups taken out of their menus: bit k is `MGROUPS[k]`.
static MENU_HIDE: AtomicU64 = AtomicU64::new(0);
/// The submenu open: its group + 1, or 0.
static MBAR_SUB: AtomicU64 = AtomicU64::new(0);
/// How often each group item was chosen since the start (k * 16 + i), for
/// the favourites.
static FAV_USE: [core::sync::atomic::AtomicU8; MGROUPS.len() * 16] =
    [const { core::sync::atomic::AtomicU8::new(0) }; MGROUPS.len() * 16];
const NO_FAV: u16 = u16::MAX;

/// One row of a pulled-down menu: an item (with its place among the group
/// items, for the favourites) or a heading.
#[derive(Clone, Copy, PartialEq)]
enum MRow {
    Act(MAct, u16),
    Head((&'static str, &'static str)),
}
const MROWS: usize = 96;

/// An expert item's own action, and whether it may show now.
fn unwrap_x(a: MAct) -> Option<MAct> {
    match a {
        MAct::X(inner) => MENU_EXPERT.load(Ordering::Relaxed).then_some(*inner),
        a => Some(a),
    }
}

/// A group's items that show now: (place in the group, item).
fn group_items(k: usize) -> impl Iterator<Item = (usize, MAct)> {
    MGROUPS[k].1.iter().enumerate().filter_map(|(i, a)| unwrap_x(*a).map(|a| (i, a)))
}

/// Opens menu `t` + 1 (0 closes), its submenu closed.
fn mbar_pull(t: u64) {
    MBAR_OPEN.store(t, Ordering::Relaxed);
    MBAR_SUB.store(0, Ordering::Relaxed);
}

/// The rows of menu `t` as they show now: the favourites (step 1377), the
/// items on top, the groups as submenus or, flat (and always in Help), as
/// headings with their items.
fn mbar_rows(t: usize) -> ([MRow; MROWS], usize) {
    let mut rows = [MRow::Head(("", "")); MROWS];
    let mut n = 0;
    let mut push = |r: MRow, n: &mut usize| {
        if *n < MROWS {
            rows[*n] = r;
            *n += 1;
        }
    };
    let (_, items, headings) = MBAR[t];
    let flat = headings || MENU_FLAT.load(Ordering::Relaxed);
    let hide = MENU_HIDE.load(Ordering::Relaxed);
    // Favourites: the group items of this menu chosen most since the start.
    let want = MENU_FAVS.load(Ordering::Relaxed).min(5) as usize;
    let mut favs: [(u8, u16, MAct); 5] = [(0, NO_FAV, MAct::More); 5];
    for a in items.iter().filter_map(|a| unwrap_x(*a)) {
        if let MAct::Sub(k) = a {
            if hide >> k & 1 != 0 {
                continue;
            }
            for (i, item) in group_items(k) {
                let id = (k * 16 + i) as u16;
                let used = FAV_USE[id as usize].load(Ordering::Relaxed);
                if used == 0 || want == 0 {
                    continue;
                }
                if let Some(slot) = (0..want).min_by_key(|&s| favs[s].0).filter(|&s| favs[s].0 < used) {
                    favs[slot] = (used, id, item);
                }
            }
        }
    }
    favs[..want].sort_unstable_by(|a, b| b.0.cmp(&a.0));
    if favs[..want].iter().any(|f| f.0 > 0) {
        // Step 1414: the mark says the order is learned, and one click
        // gives the usual order back; every item also stays in its place.
        push(MRow::Head(("Omiljeno · složeno za tebe", "Favourites · sorted for you")), &mut n);
        for f in favs[..want].iter().filter(|f| f.0 > 0) {
            push(MRow::Act(f.2, f.1), &mut n);
        }
        push(MRow::Act(MAct::Usual, NO_FAV), &mut n);
        push(MRow::Head(("Sve, uobičajenim redom", "Everything, in the usual order")), &mut n);
    }
    for a in items.iter().filter_map(|a| unwrap_x(*a)) {
        match a {
            MAct::Sub(k) if hide >> k & 1 != 0 => {}
            MAct::Sub(k) if flat => {
                push(MRow::Head(MGROUPS[k].0), &mut n);
                for (i, item) in group_items(k) {
                    push(MRow::Act(item, (k * 16 + i) as u16), &mut n);
                }
            }
            a => push(MRow::Act(a, NO_FAV), &mut n),
        }
    }
    (rows, n)
}

/// Takes the brackets a person did not ask for out of an item's words:
/// command names ("(PART)", one word in capitals) unless *Command names*
/// is on, shortcuts ("(Win+U)", "(F1)") unless *Shortcuts* is on.
fn menu_clean(text: &str) -> lang::Txt {
    let names = MENU_NAMES.load(Ordering::Relaxed);
    let keys = MENU_KEYS.load(Ordering::Relaxed);
    let mut t = lang::Txt::new();
    let mut rest = text;
    while let Some(open) = rest.find(" (") {
        let Some(close) = rest[open..].find(')').map(|c| open + c) else { break };
        let inner = &rest[open + 2..close];
        let key = inner.starts_with("Win") || inner.starts_with("Ctrl") || (inner.len() <= 3 && inner.starts_with('F'));
        let name = !key
            && !inner.contains(' ')
            && inner.chars().count() >= 3
            && !inner.chars().any(|c| c.is_lowercase())
            && !["PCL", "IPP", "TXT", "CSV", "USB"].contains(&inner);
        t.push(&rest[..open]);
        if !(key && !keys || name && !names) {
            t.push(&rest[open..=close]);
        }
        rest = &rest[close + 1..];
    }
    t.push(rest);
    t
}

/// A row's words, cleaned (a group's "›" is drawn at the row's end).
fn mrow_words(r: MRow) -> (lang::Txt, lang::Txt) {
    match r {
        MRow::Head((sr, en)) => (menu_clean(sr), menu_clean(en)),
        MRow::Act(a, _) => {
            let (sr, en) = mbar_words(a);
            (menu_clean(sr.as_str()), menu_clean(en))
        }
    }
}

/// How many characters a pair takes in the language shown.
fn pair_len(sr: &str, en: &str) -> i32 {
    let (a, b) = (neo_gfx::text_width(sr, 1), neo_gfx::text_width(en, 1));
    if lang::get() == lang::BOTH {
        a + neo_gfx::text_width(" · ", 1) + b
    } else if lang::one(sr, en).is_some_and(|t| t.as_str() == en) {
        b
    } else {
        a
    }
}

/// A pulled-down menu as wide as its longest item, in the language shown
/// (both languages make it wider; the owner's S-162 report: items were cut
/// off at 320 pixels), never past the right edge of the desk.
fn mbar_menu_w(t: usize) -> i32 {
    let (rows, n) = mbar_rows(t);
    let longest = rows[..n]
        .iter()
        .map(|r| {
            let (sr, en) = mrow_words(*r);
            pair_len(sr.as_str(), en.as_str()) + if matches!(r, MRow::Act(MAct::Sub(_), _)) { 24 } else { 0 }
        })
        .max()
        .unwrap_or(0);
    (longest + 24).max(MBAR_MENU_W).min(desk_w() - 16)
}

/// A long menu in columns (the Tools menu passed the screen's bottom on
/// 800x600 and its last items could not be reached): (left, column width,
/// rows per column, columns), kept inside the desk.
fn mbar_layout(t: usize) -> (i32, i32, usize, usize) {
    let n = mbar_rows(t).1.max(1);
    let rows = (((desk_h() - MBAR_H - 8 - 5 - 44) / ITEM_H).max(1) as usize).min(n);
    let cols = n.div_ceil(rows);
    let cw = mbar_menu_w(t);
    let total = cw * cols as i32;
    let (x, _) = mbar_title_x(t);
    let x = x.min(desk_w() - total - 8).max(0);
    let cw = if total > desk_w() { (desk_w() - 8) / cols as i32 } else { cw };
    (x, cw, rows, cols)
}

fn mbar_on() -> bool {
    MBAR_ON.load(Ordering::Relaxed)
}

/// The top of the desk windows may use: under the menu bar when it shows.
fn desk_top() -> i32 {
    if mbar_on() {
        MBAR_H
    } else {
        0
    }
}

/// A title's place on the bar: x and width.
fn mbar_title_x(t: usize) -> (i32, i32) {
    let mut x = 8;
    for (k, ((sr, en), _, _)) in MBAR.iter().enumerate() {
        let w = neo_gfx::text_width(lang::pick_one(sr, en).as_str(), 1) + 20;
        if k == t {
            return (x, w);
        }
        x += w;
    }
    (x, 0)
}

fn mbar_title_at((px, py): (i32, i32)) -> Option<usize> {
    if !mbar_on() || py >= MBAR_H {
        return None;
    }
    (0..MBAR.len()).find(|&t| {
        let (x, w) = mbar_title_x(t);
        (x..x + w).contains(&px)
    })
}

/// The pulled-down menu's place (with its shadow).
fn mbar_menu_at(t: usize) -> Rect {
    let (x, cw, rows, cols) = mbar_layout(t);
    (x, MBAR_H, cw * cols as i32 + 4, ITEM_H * rows as i32 + 8 + 5)
}

/// The row of group `k` in menu `t`: its column's left and its top.
fn mbar_group_row(t: usize, k: usize) -> Option<(i32, i32)> {
    let (x, cw, rows, _) = mbar_layout(t);
    let (r, n) = mbar_rows(t);
    let i = r[..n].iter().position(|r| *r == MRow::Act(MAct::Sub(k), NO_FAV))?;
    Some((x + (i / rows) as i32 * cw, MBAR_H + 4 + (i % rows) as i32 * ITEM_H))
}

/// The open submenu's place (with its shadow): to the right of its group,
/// or to the left when the desk ends.
fn mbar_sub_at(t: usize, k: usize) -> Rect {
    let n = group_items(k).count().max(1) as i32;
    let longest = group_items(k)
        .map(|(_, a)| {
            let (sr, en) = mrow_words(MRow::Act(a, 0));
            pair_len(sr.as_str(), en.as_str())
        })
        .max()
        .unwrap_or(0);
    let w = (longest + 24).max(MBAR_MENU_W).min(desk_w() - 16);
    let h = ITEM_H * n + 8;
    let (_, cw, _, _) = mbar_layout(t);
    let (cx, cy) = mbar_group_row(t, k).unwrap_or((0, MBAR_H));
    // No room on the right: against the desk's right edge, over the
    // menu's right part, its group names still showing.
    let x = if cx + cw + w + 4 <= desk_w() {
        cx + cw - 2
    } else {
        (desk_w() - w - 6).max(cx + 140).min(desk_w() - w - 4).max(0)
    };
    let y = (cy - 4).min(desk_h() - 41 - h - 5).max(MBAR_H);
    (x, y, w + 4, h + 5)
}

/// The bar and, if one is open, its menu and submenu: what to draw again.
fn mbar_area() -> Rect {
    let bar = (0, 0, desk_w(), MBAR_H + 1);
    match MBAR_OPEN.load(Ordering::Relaxed) {
        0 => bar,
        t => {
            let r = union(bar, mbar_menu_at(t as usize - 1));
            match MBAR_SUB.load(Ordering::Relaxed) {
                0 => r,
                k => union(r, mbar_sub_at(t as usize - 1, k as usize - 1)),
            }
        }
    }
}

fn mbar_item(t: usize, (px, py): (i32, i32)) -> Option<MRow> {
    let (x, cw, rows, cols) = mbar_layout(t);
    let y = MBAR_H;
    let row = (py - y - 4).div_euclid(ITEM_H);
    let col = (px - x).div_euclid(cw);
    if px < x || col >= cols as i32 || py < y + 4 || row >= rows as i32 {
        return None;
    }
    let (r, n) = mbar_rows(t);
    let i = col as usize * rows + row as usize;
    (i < n).then(|| r[i])
}

/// The item of the open submenu under the pointer, with its favourite id.
fn mbar_sub_item(t: usize, k: usize, (px, py): (i32, i32)) -> Option<(MAct, u16)> {
    let (x, y, w, _) = mbar_sub_at(t, k);
    if px < x || px >= x + w - 4 || py < y + 4 {
        return None;
    }
    let row = ((py - y - 4) / ITEM_H) as usize;
    group_items(k).nth(row).map(|(i, a)| (a, (k * 16 + i) as u16))
}

/// Whether a point is on the open submenu.
fn on_sub(t: usize, p: (i32, i32)) -> bool {
    match MBAR_SUB.load(Ordering::Relaxed) {
        0 => false,
        k => {
            let (x, y, w, h) = mbar_sub_at(t, k as usize - 1);
            (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1)
        }
    }
}

/// Draws one menu row at (ix, iy) in a column `cw` wide.
fn draw_mrow(s: &Screen, r: MRow, (ix, iy): (i32, i32), cw: i32, lit: bool) {
    if lit {
        s.rect(ix + 2, iy, cw - 4, ITEM_H - 1, pal().accent);
    }
    let (ink, muted) = if lit { (pal().page, pal().page) } else { (pal().ink, pal().muted) };
    let (sr, en) = mrow_words(r);
    let heading = matches!(r, MRow::Head(_));
    let (ink, x0) = if heading { (pal().accent, ix + 8) } else { (ink, ix + 12) };
    let group = matches!(r, MRow::Act(MAct::Sub(_), _));
    if group {
        s.text(ix + cw - 18, iy + 5, "›", 1, ink);
    }
    let room = (cw - if group { 40 } else { 16 }).max(32);
    let sr = neo_gfx::text_fit(sr.as_str(), 1, room);
    let en = en.as_str();
    let gap = neo_gfx::text_width(" · ", 1);
    if lang::get() == lang::BOTH && neo_gfx::text_width(sr, 1) + gap + neo_gfx::text_width(en, 1) > room {
        // Both languages in a narrow column ran into the next column
        // (Prikaz on 800x600, 24 December 2026): the English part
        // gets what is left, or the line stays Serbian.
        let left = room - neo_gfx::text_width(sr, 1) - gap;
        if left >= 48 {
            let after = s.text(x0, iy + 5, sr, 1, ink);
            let after = s.text(after, iy + 5, " · ", 1, muted);
            s.text(after, iy + 5, neo_gfx::text_fit(en, 1, left), 1, muted);
        } else {
            s.text(x0, iy + 5, sr, 1, ink);
        }
    } else {
        lang::draw(s, x0, iy + 5, (sr, neo_gfx::text_fit(en, 1, room)), ink, muted);
    }
}

/// Whether a line goes above row `i`: before the groups, after them,
/// before Restart, More options… and the headings.
fn mrow_line(rows: &[MRow], i: usize) -> bool {
    if i == 0 {
        return false;
    }
    let sub = |r: &MRow| matches!(r, MRow::Act(MAct::Sub(_), _));
    match rows[i] {
        MRow::Head(_) => true,
        MRow::Act(MAct::More | MAct::Win(2) | MAct::Neo(RESTART_ITEM), _) => true,
        MRow::Act(MAct::Dos("prefs here", _), _) => true,
        r => sub(&r) != sub(&rows[i - 1]) && !matches!(rows[i - 1], MRow::Head(_)),
    }
}

fn mbar_words(a: MAct) -> (lang::Txt, &'static str) {
    match a {
        MAct::Neo(i) => (menu_word(i, MENU_ITEMS[i].0), MENU_ITEMS[i].1),
        MAct::Win(k) => {
            let mut t = lang::Txt::new();
            t.push(WINDOW_CTX[k].0);
            (t, WINDOW_CTX[k].1)
        }
        MAct::BarOff => {
            let mut t = lang::Txt::new();
            t.push("Bez trake menija");
            (t, "Menu bar off")
        }
        MAct::Recnik => {
            let mut t = lang::Txt::new();
            t.push("Rečnik");
            (t, "Dictionary")
        }
        MAct::Dos(_, (sr, en)) => {
            let mut t = lang::Txt::new();
            t.push(sr);
            (t, en)
        }
        MAct::Looks => {
            let mut t = lang::Txt::new();
            t.push("Izaberi izgled...");
            (t, "Choose a look...")
        }
        MAct::SysInfo => {
            let mut t = lang::Txt::new();
            t.push("Neo SysInfo");
            (t, "Neo SysInfo")
        }
        MAct::Caretaker => {
            let mut t = lang::Txt::new();
            t.push("Domar (zadaci, temperatura)");
            (t, "Caretaker (tasks, temperature)")
        }
        MAct::HelpThis => {
            let mut t = lang::Txt::new();
            t.push("Ovaj program (F1)");
            (t, "This program (F1)")
        }
        MAct::ManualThis => {
            let mut t = lang::Txt::new();
            t.push("Priručnik ovog programa (F2)");
            (t, "Manual for this program (F2)")
        }
        MAct::Sub(k) => {
            let mut t = lang::Txt::new();
            t.push(MGROUPS[k].0 .0);
            (t, MGROUPS[k].0 .1)
        }
        MAct::X(a) => mbar_words(*a),
        MAct::Prefs => {
            let mut t = lang::Txt::new();
            t.push("Podešavanja…");
            (t, "Prefs…")
        }
        MAct::More => {
            let mut t = lang::Txt::new();
            t.push("Više opcija…");
            (t, "More options…")
        }
        MAct::Usual => {
            let mut t = lang::Txt::new();
            t.push("Uobičajen red (meniji ne uče)");
            (t, "Usual order (menus stop learning)")
        }
        MAct::Grab(video) => {
            let mut t = lang::Txt::new();
            if video {
                t.push("Snimak ekrana › Snimaj video / stani (Win+Shift+R)");
                (t, "Screen picture › Record video / stop (Win+Shift+R)")
            } else {
                t.push("Snimak ekrana › Slikaj sada (Win+Shift+P)");
                (t, "Screen picture › Take a picture now (Win+Shift+P)")
            }
        }
    }
}

/// Windows that show their own F1 help inside the window.
const SELF_HELP: [&str; 24] = [
    "Bluetooth",
    "Suitcase",
    "Charset",
    "Snaps",
    "Catcher",
    "NeoMusic",
    "Quill",
    "NeoFilm",
    "SoundBox",
    "Tester",
    "Sounds",
    "Zvuci",
    "Icons",
    "Ikone",
    "Lessons",
    "Lekcije",
    "Room",
    "Soba",
    "Colour",
    "Boja",
    "Tuning",
    "Merenje",
    "Hands",
    "Ruke",
];

/// Where a dragged window `ww` wide may go: its title bar stays on the
/// desk, above the Bar.
fn drag_to(ww: i32, (x, y): (i32, i32)) -> (i32, i32) {
    (x.clamp(40 - ww, desk_w() - 40), y.clamp(desk_top(), desk_h() - 41 - TITLE_H))
}

/// F1 and Help › This program (step 733): Neo DOS shows the short help of
/// the window in front (`HELP PROGRAM <its title>`); Neo DOS comes to the
/// front to show it. Returns what must be drawn again.
fn help_this(desk: &mut Desk) -> Option<Rect> {
    let mut name = [0u8; 24];
    let mut n = 0;
    if let Some(w) = front(&desk.windows).and_then(|i| desk.windows[i]) {
        for &b in task_name(&w).as_bytes().iter().take(name.len()) {
            name[n] = b;
            n += 1;
        }
    }
    // A window that draws its own help (Quill, round 30) gets F1 as the
    // keys ESC O P, the way a terminal sends it, and shows it in place.
    if SELF_HELP.iter().any(|t| name[..n].eq_ignore_ascii_case(t.as_bytes())) {
        if let Some(port) = desk.focus {
            for b in [0x1Bu8, b'O', b'P'] {
                let _ = neo_rt::try_send(port, neo_rt::EVENT_KEY, b as u64, 0);
            }
            return None;
        }
    }
    run_dos(desk, &["help program ", core::str::from_utf8(&name[..n]).unwrap_or("")])
}

/// Is the window in front one that shows its own F1 help?
fn front_self_help(desk: &Desk) -> bool {
    front(&desk.windows)
        .and_then(|i| desk.windows[i])
        .is_some_and(|w| SELF_HELP.iter().any(|t| task_name(&w).eq_ignore_ascii_case(t)))
}

/// Win+D (step 821): Neo DOS forward with `NOTE ` typed, the line cleared
/// first; the note is the rest of the line.
fn quick_note(desk: &mut Desk) -> Option<Rect> {
    let r = desk.neodos().and_then(|i| desk.bring_back(i));
    for &b in core::iter::once(&0x18u8).chain(b"note ".iter()) {
        let _ = neo_rt::type_to_console(FOCUS, b);
    }
    r
}

/// The status strip's colour (step 1424): 0 off, 1 cyan, 2 green, 3 amber,
/// as Neo DOS's LIGHTS sends it (desk tag 55).
static STATUS_LIGHT: AtomicU64 = AtomicU64::new(0);
/// Its height in pixels, just under the menu bar.
const STRIP_H: i32 = 3;

/// The strip shows: amber always, cyan and green only with Full effects
/// (Calm is quiet by default, Neo Zen line 9).
fn strip_colour() -> Option<u32> {
    let c = STATUS_LIGHT.load(Ordering::Relaxed);
    let calm = effects::profile() != effects::FULL;
    match c {
        3 => Some(0xE0A030),
        1 if !calm => Some(0x30C8D8),
        2 if !calm => Some(0x40B860),
        _ => None,
    }
}

fn status_strip(s: &Screen) {
    if let Some(c) = strip_colour() {
        s.rect(0, desk_top(), desk_w(), STRIP_H, c);
    }
}

fn menu_bar(s: &Screen, windows: &[Option<Window>]) {
    if !mbar_on() {
        return;
    }
    let open = MBAR_OPEN.load(Ordering::Relaxed) as usize;
    see_through(s, 0, MBAR_H, pal().page);
    s.rect(0, MBAR_H, desk_w(), 1, pal().line);
    for (t, ((sr, en), _, _)) in MBAR.iter().enumerate() {
        let (x, w) = mbar_title_x(t);
        let lit = open == t + 1;
        if lit {
            s.rect(x, 0, w, MBAR_H, pal().accent);
        }
        let ink = if lit { pal().page } else { pal().ink };
        s.text(x + 10, 4, lang::pick_one(sr, en).as_str(), 1, ink);
    }
    // The front window's name on the right, as the Amiga's screen title.
    let front_w = front(windows).and_then(|i| windows[i]);
    let name = match &front_w {
        Some(w) if w.content.is_some() => task_name(w),
        Some(_) => "Dobrodošli · Welcome",
        None => "Neo Boing Platinum OS",
    };
    let picked = lang::pick_joined(name);
    let n = neo_gfx::text_width(picked.as_str(), 1);
    s.text(lang_box_at().0 - 10 - n, 4, picked.as_str(), 1, pal().muted);
    draw_lang_box(s);
    if open == 0 {
        return;
    }
    let t = open - 1;
    let (x, y, w, h) = mbar_menu_at(t);
    let (w, h) = (w - 4, h - 5);
    s.rect(x + 4, y + 5, w, h, mix(pal().wall_bottom, 0, 1, 2));
    let _round = Rounded::keep(s, (x, y, w, h));
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    let (_, cw, rows, _) = mbar_layout(t);
    let (list, n) = mbar_rows(t);
    let sub = MBAR_SUB.load(Ordering::Relaxed) as usize;
    for (k, r) in list[..n].iter().enumerate() {
        let (col, row) = ((k / rows) as i32, (k % rows) as i32);
        let (ix, iy) = (x + col * cw, y + 4 + row * ITEM_H);
        if col > 0 && row == 0 {
            s.rect(ix, y + 4, 1, h - 8, pal().line);
        }
        if row > 0 && mrow_line(&list[..n], k) {
            s.rect(ix + 6, iy - 1, cw - 12, 1, pal().line);
        }
        let lit = sub > 0 && *r == MRow::Act(MAct::Sub(sub - 1), NO_FAV);
        draw_mrow(s, *r, (ix, iy), cw, lit);
    }
    if sub > 0 {
        // The group's submenu, to the side (step 1375).
        let (x, y, w, h) = mbar_sub_at(t, sub - 1);
        let (w, h) = (w - 4, h - 5);
        s.rect(x + 4, y + 5, w, h, mix(pal().wall_bottom, 0, 1, 2));
        let _round = Rounded::keep(s, (x, y, w, h));
        s.rect(x, y, w, h, pal().page);
        s.frame(x, y, w, h, pal().line);
        for (row, (_, a)) in group_items(sub - 1).enumerate() {
            draw_mrow(s, MRow::Act(a, 0), (x, y + 4 + row as i32 * ITEM_H), w, false);
        }
    }
}

// The Prefs window (the window of step 789; the owner, 24 December 2026:
// "jedan centralizovani Prefs sa ikonicama za grupe opcija ... kao kontrol
// panel ili Amiga preferences, može u osnovni Neo start meni"). Nine icons,
// the eight Prefs hubs and Menus; a click on one shows its few easy
// choices, *Advanced* below unfolds the rest (in Neo DOS). Every choice is
// a command typed into Neo DOS behind the window, so ENVARC: keeps it and
// the same works from Neo DOS and Neo BASIC. The controls follow the
// owner's rule of the same evening (the General GUI principle): a switch
// for on and off, buttons for two or three choices, a list for more, a
// slider for a number or a time.
// Inspired by: the Amiga Prefs drawer (Workbench 2.0, 1990), the Control
// Panel (Windows 95), System Preferences (Mac OS X, 2001), KDE System
// Settings (2008).
/// 0 closed, 1 the icons, 2 + k hub k.
static PREFS_OPEN: AtomicU64 = AtomicU64::new(0);
/// Prefs was closed by something other than its own box: its place is
/// drawn again (UX review B3).
static PREFS_SHUT: AtomicBool = AtomicBool::new(false);
/// *Advanced* unfolded in the hub shown.
static PREFS_MORE: AtomicBool = AtomicBool::new(false);
/// The drop-down list open: its row + 1, or 0.
static PREFS_DROP: AtomicU64 = AtomicU64::new(0);
/// The menu whose groups the Menus hub shows (0 Neo .. 4 Help).
static PREFS_MENU: AtomicU64 = AtomicU64::new(0);
const DEVICES_HUB: usize = 5;
const MENUS_HUB: usize = 8;
/// The hubs: their names and the word PREFS knows them by.
const PREFS_HUBS: [((&str, &str), &str); 9] = [
    (("Izgled", "Look"), "look"),
    (("Zvuk", "Sound"), "sound"),
    (("Mreža", "Network"), "network"),
    (("Jezik i tastatura", "Language and keyboard"), "language"),
    (("Ekran i napajanje", "Screen and power"), "screen"),
    (("Uređaji", "Devices"), "devices"),
    (("Korisnik i profili", "User and profiles"), "user"),
    (("Privatnost", "Privacy"), "privacy"),
    (("Meniji", "Menus"), "menus"),
];
type Pair = (&'static str, &'static str);
/// One control: what it shows, which state it reads (`prefs_now`), and the
/// commands it types.
#[derive(Clone, Copy)]
enum Ctl {
    /// On and off.
    Switch(Pair, u8, &'static str, &'static str),
    /// Two or three choices, side by side.
    Choice(Pair, &'static [Pair], u8, &'static [&'static str]),
    /// More choices, in a drop-down list.
    Drop(Pair, &'static [Pair], u8, &'static [&'static str]),
    /// A number: min, max, the command before the number, the unit.
    Slider(Pair, u8, u64, u64, &'static str, Pair),
    /// Opens a tool (Neo DOS in front).
    Open(Pair, &'static str),
}
const ON_OFF: &[Pair] = &[("Uključeno", "On"), ("Isključeno", "Off")];
const HUB_CTLS: [&[Ctl]; 9] = [
    &[
        Ctl::Open(("Izaberi izgled…", "Choose a look…"), "#looks"),
        // Step 1419: try before you click.
        Ctl::Switch(
            ("Izgled se vidi kad pokažeš", "A look shows when pointed at"),
            20,
            "menu set preview on",
            "menu set preview off",
        ),
        Ctl::Choice(
            ("Efekti", "Effects"),
            &[("Isključeno", "Off"), ("Mirno", "Calm"), ("Puno", "Full")],
            1,
            &["setenv save effects off", "setenv save effects calm", "setenv save effects full"],
        ),
        Ctl::Switch(
            ("Traka menija gore", "Menu bar at the top"),
            2,
            "setenv save menubar on",
            "setenv save menubar off",
        ),
        Ctl::Choice(
            ("Sat", "Clock"),
            &[("Kazaljke", "Dial"), ("Brojevi", "Flip")],
            3,
            &["clock analog", "clock digital"],
        ),
        // Step 1563: the time in 24 or 12 hours, a picture on the desk.
        Ctl::Choice(("Sati", "Hours"), &[("24", "24"), ("12", "12")], 56, &["clock 24", "clock 12"]),
        Ctl::Choice(
            ("Slika na stolu", "Picture on the desk"),
            &[("Puni sto", "Fills it"), ("Cela", "Whole"), ("Bez", "None")],
            57,
            &["deskpic fill", "deskpic whole", "deskpic off"],
        ),
        Ctl::Choice(
            ("Strane stola", "Desk pages"),
            &[("Jedna", "One"), ("Tri", "Three")],
            4,
            &["desk pages 1", "desk pages 3"],
        ),
        // Step 1411: the disks and the Bin on the desk.
        Ctl::Switch(
            ("Diskovi i Kanta na stolu", "Disks and the Bin on the desk"),
            23,
            "menu set deskicons on",
            "menu set deskicons off",
        ),
        // Step 430a: the see-through Bar and menu bar.
        // Step 1683: the letters of the whole system.
        Ctl::Drop(
            ("Fontovi: sistem", "Fonts: the system"),
            &[
                ("Kao izgled", "As the look"),
                ("Neo 8x16", "Neo 8x16"),
                ("Noto Sans", "Noto Sans"),
                ("PT Sans", "PT Sans"),
                ("Inter", "Inter"),
                ("Neo Bench", "Neo Bench"),
            ],
            89,
            &[
                "fonts set system look",
                "fonts set system \"Neo 8x16\"",
                "fonts set system \"Noto Sans\"",
                "fonts set system \"PT Sans\"",
                "fonts set system Inter",
                "fonts set system \"Neo Bench\"",
            ],
        ),
        // Step 1684: the other three places.
        Ctl::Drop(
            ("Fontovi: natpisi ikona", "Fonts: icons' names"),
            &[
                ("Kao sistem", "As the system"),
                ("Neo 8x16", "Neo 8x16"),
                ("Noto Sans", "Noto Sans"),
                ("PT Sans", "PT Sans"),
                ("Inter", "Inter"),
                ("Neo Bench", "Neo Bench"),
            ],
            99,
            &[
                "fonts set icons look",
                "fonts set icons \"Neo 8x16\"",
                "fonts set icons \"Noto Sans\"",
                "fonts set icons \"PT Sans\"",
                "fonts set icons Inter",
                "fonts set icons \"Neo Bench\"",
            ],
        ),
        Ctl::Drop(
            ("Fontovi: dokumenti", "Fonts: documents"),
            &[
                ("PT Serif", "PT Serif"),
                ("PT Sans", "PT Sans"),
                ("Noto Serif", "Noto Serif"),
                ("Open Sans", "Open Sans"),
                ("Caladea", "Caladea"),
                ("Carlito", "Carlito"),
            ],
            101,
            &[
                "fonts set documents \"PT Serif\"",
                "fonts set documents \"PT Sans\"",
                "fonts set documents \"Noto Serif\"",
                "fonts set documents \"Open Sans\"",
                "fonts set documents Caladea",
                "fonts set documents Carlito",
            ],
        ),
        Ctl::Drop(
            ("Fontovi: Neo DOS", "Fonts: Neo DOS"),
            &[
                ("Kao izgled", "As the look"),
                ("Neo 8x16", "Neo 8x16"),
                ("JetBrains Mono", "JetBrains Mono"),
                ("Fira Code", "Fira Code"),
                ("DejaVu Sans Mono", "DejaVu Sans Mono"),
                ("Neo Bench", "Neo Bench"),
            ],
            100,
            &[
                "fonts set dos look",
                "fonts set dos \"Neo 8x16\"",
                "fonts set dos \"JetBrains Mono\"",
                "fonts set dos \"Fira Code\"",
                "fonts set dos \"DejaVu Sans Mono\"",
                "fonts set dos \"Neo Bench\"",
            ],
        ),
        Ctl::Slider(("Veličina teksta", "Size of the text"), 90, 1, 8, "fonts text ", ("", "")),
        // Step 1685: the names under the icons.
        Ctl::Choice(
            ("Natpisi ikona", "Icons' names"),
            &[("Oreol", "Halo"), ("Kutija", "Box"), ("Samo slova", "Plain")],
            102,
            &["icons label halo", "icons label box", "icons label plain"],
        ),
        Ctl::Slider(("Jačina oreola", "Strength of the halo"), 103, 1, 3, "icons label strength ", ("", "")),
        Ctl::Choice(
            ("Redova u natpisu", "Lines in a name"),
            &[("1", "1"), ("2", "2"), ("3", "3")],
            104,
            &["icons label lines 1", "icons label lines 2", "icons label lines 3"],
        ),
        // Step 617 (K40): the button sets of programs built with Neo Kit.
        Ctl::Drop(
            ("Dugmad u programima", "Buttons in programs"),
            &[("Prate izgled", "Follow the look"), ("Ravna", "Flat"), ("Zaobljena", "Rounded"), ("Iskra", "Iskra")],
            35,
            &["ui buttons look", "ui buttons flat", "ui buttons soft", "ui buttons iskra"],
        ),
        Ctl::Slider(
            ("Providna Traka i meni", "See-through Bar and menu"),
            24,
            0,
            80,
            "menu set translucent ",
            ("%", "%"),
        ),
        // Step 696 (the rest): rounded menus.
        Ctl::Switch(("Zaobljeni meniji", "Rounded menus"), 25, "menu set round on", "menu set round off"),
        Ctl::Open(("Centrala tema", "Theme Central"), "theme central"),
    ],
    &[
        Ctl::Choice(("Zvuk sistema", "System sound"), ON_OFF, 0, &["setenv save zvuk on", "setenv save zvuk off"]),
        // Step 1530.
        Ctl::Choice(
            ("Kvalitet muzike", "Music quality"),
            &[("Pun", "Full"), ("Štednja", "Saving"), ("Tačan", "Exact")],
            55,
            &["soundbox quality full", "soundbox quality save", "soundbox quality exact"],
        ),
        // Steps 1740 to 1752.
        Ctl::Choice(
            ("Hi Fi Sound Box: lice", "Hi Fi Sound Box: face"),
            &[("Moderno", "Modern"), ("Retro", "Retro"), ("Po izgledu", "The look's")],
            108,
            &["soundbox face modern", "soundbox face retro", "soundbox face look"],
        ),
        Ctl::Choice(
            ("Sound Box: radni prostor", "Sound Box: workspace"),
            &[
                ("Lako", "Simple"),
                ("Sve", "All"),
                ("Podkast", "Podcast"),
                ("Muzika", "Music"),
                ("Snimanje", "Record"),
                ("Klasično", "Classic"),
                ("Škola", "School"),
            ],
            109,
            &[
                "soundbox workspace simple",
                "soundbox workspace all",
                "soundbox workspace podcast",
                "soundbox workspace music",
                "soundbox workspace record",
                "soundbox workspace classic",
                "soundbox workspace school",
            ],
        ),
        Ctl::Choice(
            ("Sound Box: redovi", "Sound Box: rows"),
            &[("Udobno", "Comfortable"), ("Zbijeno", "Compact")],
            110,
            &["soundbox density comfortable", "soundbox density compact"],
        ),
        Ctl::Choice(
            ("Sound Box: početni ekran", "Sound Box: start screen"),
            ON_OFF,
            111,
            &["soundbox start on", "soundbox start off"],
        ),
        Ctl::Choice(
            ("Profil zvuka", "Sound profile"),
            &[("Svaki dan", "Everyday"), ("Studio", "Studio")],
            0,
            &["sound everyday", "sound studio"],
        ),
        Ctl::Choice(("Tišina", "Quiet"), ON_OFF, 0, &["quiet on", "quiet off"]),
        // Steps 1466 to 1474: the font, its editor, volume and clicks.
        Ctl::Choice(
            ("Zvučni font", "Sound font"),
            &[("Bez", "None"), ("Prati izgled", "Follows the look"), ("Moj", "Mine")],
            27,
            &["soundfont use off", "soundfont use auto", "soundfont use mine"],
        ),
        Ctl::Slider(("Glasnoća trenutaka", "Moments' volume"), 29, 0, 100, "soundfont volume ", ("%", "%")),
        Ctl::Switch(("Klikovi koje osećaš", "Clicks you feel"), 28, "clicks on", "clicks off"),
        Ctl::Open(("Uredi zvučni font", "Edit the sound font"), "soundfont edit"),
        // Step 1471: the quiet bed of sound and the state as sound.
        Ctl::Drop(
            ("Ambijentalni zvuk", "Ambient sound"),
            &[
                ("Isključen", "Off"),
                ("Kiša", "Rain"),
                ("More", "The sea"),
                ("Kafe", "A café"),
                ("Kafana noću", "A kafana at night"),
                ("Radio", "A radio"),
                ("Prati izgled", "Follows the look"),
            ],
            30,
            &[
                "ambient off",
                "ambient rain",
                "ambient sea",
                "ambient cafe",
                "ambient kafana",
                "ambient radio",
                "ambient look",
            ],
        ),
        Ctl::Slider(("Glasnoća ambijenta", "Ambient volume"), 31, 0, 100, "ambient volume ", ("%", "%")),
        Ctl::Switch(("Stanje kao zvuk", "State as sound"), 32, "ambient state on", "ambient state off"),
        Ctl::Open(("Zvučne karte", "Sound cards"), "sound cards"),
        Ctl::Open(("Proba zvuka", "Sound test"), "sound test"),
    ],
    &[
        Ctl::Open(("Mreža (LAN, Wi-Fi)", "Network (LAN, Wi-Fi)"), "net"),
        Ctl::Open(("Wi-Fi mreže", "Wi-Fi networks"), "wifi"),
        Ctl::Open(("Proba veze", "Connection test"), "net ping"),
        Ctl::Open(("Dan bez mreže", "Offline day"), "offline"),
    ],
    &[
        Ctl::Choice(
            ("Jezik", "Language"),
            &[("Srpski", "Serbian"), ("English", "English"), ("Oba", "Both")],
            5,
            &["setenv save lang sr", "setenv save lang en", "setenv save lang both"],
        ),
        Ctl::Drop(
            ("Tastatura", "Keyboard"),
            &[("US", "US"), ("Srpska latinica", "Serbian Latin"), ("Srpska ćirilica", "Serbian Cyrillic")],
            0,
            &["setenv save kbd us", "setenv save kbd sr", "setenv save kbd srcyr"],
        ),
        Ctl::Open(("Jezik i datumi", "Language and dates"), "locale"),
        Ctl::Open(("Fontovi", "Fonts"), "fonts"),
        // Step 1433.
        Ctl::Choice(
            ("Pero prikazuje", "Quill shows"),
            &[("Stranicu", "The page"), ("Nacrt", "The draft"), ("Oznake", "The marks")],
            34,
            &["menu set quillview page", "menu set quillview draft", "menu set quillview off"],
        ),
        // Steps 1604 and 1605.
        Ctl::Drop(
            ("Pero: stilovi", "Quill: styles"),
            &[
                ("Klasično", "Classic"),
                ("Knjiga", "Book"),
                ("Savremeno", "Modern"),
                ("Pisaća mašina", "Typewriter"),
                ("Srbija", "Serbia"),
            ],
            44,
            &[
                "quill style default 1",
                "quill style default 2",
                "quill style default 3",
                "quill style default 4",
                "quill style default 5",
            ],
        ),
        Ctl::Choice(
            ("Pero: lenjir", "Quill: ruler"),
            &[("cm", "cm"), ("inč", "inch")],
            45,
            &["setenv save quillunit cm", "setenv save quillunit inch"],
        ),
        // Step 1661.
        Ctl::Choice(
            ("Pero: oznake ispod", "Quill: codes under"),
            &[("Isključeno", "Off"), ("Uključeno", "On")],
            81,
            &["quill codes off", "quill codes on"],
        ),
        // Step 1662.
        Ctl::Drop(
            ("Pero: tasteri kao u", "Quill: keys as in"),
            &[("Neo", "Neo"), ("Word", "Word"), ("WordPerfect", "WordPerfect"), ("QL Quill", "QL Quill")],
            82,
            &["quill keys neo", "quill keys word", "quill keys wp", "quill keys ql"],
        ),
        // Step 1663.
        Ctl::Drop(
            ("Pero: brzi ispravljač", "Quill: quick correct"),
            &[("Isključen", "Off"), ("Uključen", "On")],
            83,
            &["quill fix off", "quill fix on"],
        ),
        // Step 1667: what Quill reads and writes, with its own window.
        Ctl::Open(("Pero: formati dokumenata…", "Quill: document formats…"), "filters"),
        // Step 1665.
        Ctl::Drop(
            ("Pero: režim pisanja (F11)", "Quill: writing mode (F11)"),
            &[("Kad ga pozovem", "When I ask for it"), ("Pero se otvara u njemu", "Quill opens in it")],
            84,
            &["quill write mode off", "quill write mode on"],
        ),
        Ctl::Drop(
            ("Režim pisanja: zvuk", "Writing mode: sound"),
            &[("Bez zvuka", "No sound"), ("Pisaća mašina", "Typewriter")],
            85,
            &["quill write mode sound off", "quill write mode sound on"],
        ),
        // Step 1675: Quill's tabs.
        Ctl::Choice(
            ("Pero: dugmad", "Quill: buttons"),
            &[("Kartice", "Tabs"), ("Traka", "Strip"), ("Bez", "None")],
            91,
            &["quill bar tabs", "quill bar strip", "quill bar off"],
        ),
        Ctl::Switch(
            ("Pero: reči ispod sličica", "Quill: words under the pictures"),
            92,
            "quill bar words on",
            "quill bar words off",
        ),
        // Step 1676.
        Ctl::Choice(
            ("Pero: panel", "Quill: panel"),
            &[("Bez", "None"), ("Desno", "Right"), ("Levo", "Left")],
            93,
            &["quill panel off", "quill panel right", "quill panel left"],
        ),
        // Step 1677.
        Ctl::Switch(
            ("Pero: mala traka nad obeleženim", "Quill: small bar over marked words"),
            94,
            "quill minibar on",
            "quill minibar off",
        ),
        // Step 1678.
        Ctl::Choice(
            ("Pero: papir", "Quill: paper"),
            &[("Beli", "White"), ("Krem", "Cream"), ("Noćni", "Night")],
            95,
            &["quill paper white", "quill paper cream", "quill paper night"],
        ),
        Ctl::Switch(
            ("Pero: taman sto ispod strane", "Quill: dark desk under the page"),
            96,
            "quill paper desk dark",
            "quill paper desk light",
        ),
        Ctl::Switch(
            ("Pero: strane jedna pored druge", "Quill: pages side by side"),
            97,
            "quill paper side on",
            "quill paper side off",
        ),
        Ctl::Switch(
            ("Pero: senka ispod strane", "Quill: shadow under the page"),
            98,
            "quill paper shadow on",
            "quill paper shadow off",
        ),
        // Steps 1679, 1690 and 1681.
        Ctl::Drop(
            ("Pero: navigacija", "Quill: navigation"),
            &[("Ne", "Off"), ("Naslovi", "Headings"), ("Strane", "Pages"), ("Nađeno", "Found")],
            105,
            &["quill nav off", "quill nav headings", "quill nav pages", "quill nav found"],
        ),
        Ctl::Switch(("Pero: početni ekran", "Quill: start screen"), 106, "quill start on", "quill start off"),
        Ctl::Switch(
            ("Pero: pregled pre izbora", "Quill: preview before choosing"),
            107,
            "quill preview on",
            "quill preview off",
        ),
        Ctl::Drop(
            ("Režim pisanja: papir", "Writing mode: paper"),
            &[("Bela", "White"), ("Krem", "Cream"), ("Noć", "Night")],
            86,
            &["quill write mode paper white", "quill write mode paper cream", "quill write mode paper night"],
        ),
        Ctl::Drop(
            ("Režim pisanja: ostalo bledi", "Writing mode: the rest fades"),
            &[("Blago", "Lightly"), ("Jako", "Strongly"), ("Ne", "No")],
            87,
            &["quill write mode fade light", "quill write mode fade strong", "quill write mode fade off"],
        ),
        Ctl::Drop(
            ("Režim pisanja: cilj reči za danas", "Writing mode: words for today"),
            &[("Bez cilja", "No goal"), ("250", "250"), ("500", "500"), ("1000", "1000"), ("2000", "2000")],
            88,
            &[
                "quill write mode goal 0",
                "quill write mode goal 250",
                "quill write mode goal 500",
                "quill write mode goal 1000",
                "quill write mode goal 2000",
            ],
        ),
    ],
    &[
        Ctl::Open(("Ekran i grafička kartica", "Screen and card"), "gfx"),
        Ctl::Open(("Mod ekrana", "Screen mode"), "gfx mode"),
        Ctl::Drop(
            ("Veličina", "Size"),
            &[("100 %", "100 %"), ("125 %", "125 %"), ("150 %", "150 %"), ("175 %", "175 %"), ("200 %", "200 %")],
            0,
            &["scale 100", "scale 125", "scale 150", "scale 175", "scale 200"],
        ),
        Ctl::Slider(("Čuvar ekrana posle", "Screen saver after"), 6, 1, 30, "setenv save saverwait ", ("min", "min")),
        Ctl::Open(("Energija", "Energy"), "energy"),
        Ctl::Open(("Brzina starta", "Start speed"), "speed budget"),
        // Step 1477.
        Ctl::Open(("Podešeno za ovaj PC", "Tuned for this PC"), "tune window"),
        // Round 74, step 770: the Startup Editor's page for event scripts.
        Ctl::Switch(("Skripte događaja", "Event scripts"), 26, "events on", "events off"),
        Ctl::Open(("Skripte događaja: spisak", "Event scripts: the list"), "events"),
        Ctl::Open(("Skripta kad krene čuvar", "Script when the saver starts"), "events edit blank"),
    ],
    &[
        Ctl::Open(("Uređaji", "Devices"), "hw"),
        // Steps 1505 and 1506.
        Ctl::Open(("Tastatura i miš po tvojoj ruci", "Keyboard and mouse for your hand"), "hands"),
        Ctl::Slider(("Brzina pokazivača", "Pointer speed"), 46, 1, 10, "mouse speed ", ("/10", "/10")),
        Ctl::Switch(("Miš za levu ruku", "Mouse for the left hand"), 47, "mouse left on", "mouse left off"),
        Ctl::Switch(
            ("Miš sa brojčane tastature", "Mouse from the keypad"),
            48,
            "access mousekeys on",
            "access mousekeys off",
        ),
        Ctl::Open(("Diskovi i stikovi", "Disks and sticks"), "mount"),
        Ctl::Open(("Štampači", "Printers"), "printers"),
        Ctl::Open(("Skener", "Scanner"), "scan"),
        Ctl::Open(("Bluetooth", "Bluetooth"), "bluetooth"),
        Ctl::Open(("Kamera", "Camera"), "camera"),
        // Steps 1632 and 1633: how Arena 22 is played.
        Ctl::Drop(
            ("Arena 22: upravljanje", "Arena 22: controls"),
            &[("Miš i tasteri", "Mouse and keys"), ("Samo miš", "Mouse only"), ("Samo tasteri", "Keys only")],
            40,
            &["arena22 controls both", "arena22 controls mouse", "arena22 controls keys"],
        ),
        Ctl::Choice(
            ("Arena 22: miš", "Arena 22: mouse"),
            &[("Spor", "Slow"), ("Normalan", "Normal"), ("Brz", "Fast")],
            41,
            &["arena22 mouse slow", "arena22 mouse normal", "arena22 mouse fast"],
        ),
        Ctl::Switch(
            ("Arena 22: obrnut miš", "Arena 22: mouse inverted"),
            42,
            "arena22 mouse invert on",
            "arena22 mouse invert off",
        ),
        Ctl::Switch(
            ("Arena 22: puna fizika", "Arena 22: full physics"),
            43,
            "arena22 physics full",
            "arena22 physics simple",
        ),
        // Step 1644.
        Ctl::Drop(
            ("Arena 22: nadogradnje", "Arena 22: upgrades"),
            &[
                ("Jedna od tri", "One of three"),
                ("Uvek iste tri", "Always the same three"),
                ("Biram od svih", "Let me pick from all"),
            ],
            58,
            &["arena22 upgrade one", "arena22 upgrade same", "arena22 upgrade all"],
        ),
        // Step 1639: how many droids and which.
        Ctl::Choice(
            ("Arena 22: koliko droida", "Arena 22: how many droids"),
            &[("Malo", "Fewer"), ("Obično", "Normal"), ("Mnogo", "More")],
            65,
            &["arena22 droids few", "arena22 droids usual", "arena22 droids many"],
        ),
        Ctl::Switch(
            ("Arena 22: dolazi Bumbar", "Arena 22: the Bumblebee comes"),
            66,
            "arena22 droids bumblebee on",
            "arena22 droids bumblebee off",
        ),
        Ctl::Switch(
            ("Arena 22: dolazi Stršljen", "Arena 22: the Hornet comes"),
            67,
            "arena22 droids hornet on",
            "arena22 droids hornet off",
        ),
        Ctl::Switch(
            ("Arena 22: dolazi Oklopnik", "Arena 22: the Ironclad comes"),
            68,
            "arena22 droids ironclad on",
            "arena22 droids ironclad off",
        ),
        Ctl::Switch(
            ("Arena 22: dolazi Osa", "Arena 22: the Wasp comes"),
            69,
            "arena22 droids wasp on",
            "arena22 droids wasp off",
        ),
        Ctl::Switch(
            ("Arena 22: dolazi Kornjača", "Arena 22: the Tortoise comes"),
            70,
            "arena22 droids tortoise on",
            "arena22 droids tortoise off",
        ),
        Ctl::Switch(
            ("Arena 22: dolazi Krtica", "Arena 22: the Mole comes"),
            71,
            "arena22 droids mole on",
            "arena22 droids mole off",
        ),
        Ctl::Switch(
            ("Arena 22: dolazi Pauk", "Arena 22: the Spider comes"),
            72,
            "arena22 droids spider on",
            "arena22 droids spider off",
        ),
        // Step 1640: the weapons.
        Ctl::Drop(
            ("Arena 22: menjanje oružja", "Arena 22: changing weapons"),
            &[
                ("Točkić i brojevi", "Wheel and numbers"),
                ("Samo točkić", "Wheel only"),
                ("Samo brojevi", "Numbers only"),
            ],
            73,
            &["arena22 weapon change both", "arena22 weapon change wheel", "arena22 weapon change numbers"],
        ),
        Ctl::Choice(
            ("Arena 22: red točkića", "Arena 22: order of the wheel"),
            &[("Po broju", "By number"), ("Po dometu", "By reach")],
            74,
            &["arena22 weapon order number", "arena22 weapon order reach"],
        ),
        Ctl::Drop(
            ("Arena 22: desni taster", "Arena 22: right button"),
            &[
                ("Top", "Gun"),
                ("Talas", "Wave"),
                ("Sačmara", "Scatter"),
                ("Navođene rakete", "Homing rockets"),
                ("Zrak", "Beam"),
            ],
            75,
            &[
                "arena22 weapon right gun",
                "arena22 weapon right wave",
                "arena22 weapon right scatter",
                "arena22 weapon right rockets",
                "arena22 weapon right beam",
            ],
        ),
        Ctl::Switch(
            ("Arena 22: prazno oružje se zameni", "Arena 22: change an empty weapon"),
            76,
            "arena22 weapon swap on",
            "arena22 weapon swap off",
        ),
        // Steps 1641 and 1642: what breaks, and the wrecks.
        Ctl::Drop(
            ("Arena 22: ruši se", "Arena 22: what breaks"),
            &[
                ("Samo predmeti", "Only the objects"),
                ("I stubovi i prozori", "Pillars and windows too"),
                ("Sve, i zidovi", "Everything, walls too"),
            ],
            77,
            &["arena22 breaks objects", "arena22 breaks some", "arena22 breaks all"],
        ),
        Ctl::Switch(
            ("Arena 22: popravka između rundi", "Arena 22: mended between rounds"),
            78,
            "arena22 breaks repair on",
            "arena22 breaks repair off",
        ),
        Ctl::Switch(
            ("Arena 22: olupine ostaju (puna fizika)", "Arena 22: wrecks stay (full physics)"),
            79,
            "arena22 physics wrecks on",
            "arena22 physics wrecks off",
        ),
        Ctl::Switch(
            ("Arena 22: proklizavanje (puna fizika)", "Arena 22: fast turns slide (full physics)"),
            80,
            "arena22 physics slide on",
            "arena22 physics slide off",
        ),
    ],
    &[
        Ctl::Open(("Pristupačnost", "Accessibility"), "access"),
        // Steps 1500 to 1503.
        Ctl::Slider(("Lakše za čitanje", "Easier to read"), 36, 1, 5, "easier ", ("/5", "/5")),
        Ctl::Drop(
            ("Jak kontrast", "Strong contrast"),
            &[("Isključen", "Off"), ("Belo na crnom", "White on black"), ("Crno na belom", "Black on white")],
            37,
            &["access contrast off", "access contrast dark", "access contrast light"],
        ),
        Ctl::Drop(
            ("Pokazivač", "Pointer"),
            &[
                ("Prati izgled", "Follows the look"),
                ("Crn, bela ivica", "Black, white edge"),
                ("Beo, crna ivica", "White, black edge"),
            ],
            38,
            &["access pointer look", "access pointer black", "access pointer white"],
        ),
        // Step 1507.
        Ctl::Drop(
            ("Boje za tvoje oko", "Colours for your eye"),
            &[
                ("Kakve jesu", "As they are"),
                ("Crvena slabija", "Red is weaker"),
                ("Zelena slabija", "Green is weaker"),
                ("Plava slabija", "Blue is weaker"),
                ("Nijanse sive", "Shades of grey"),
            ],
            49,
            &[
                "access colours off",
                "access colours protan",
                "access colours deutan",
                "access colours tritan",
                "access colours grey",
            ],
        ),
        Ctl::Switch(
            ("Boje menjaju i slike i filmove", "Colours change pictures and films too"),
            50,
            "access colours same screen",
            "access colours same programs",
        ),
        Ctl::Switch(("Čitljiviji font", "Readable font"), 51, "access font readable", "access font usual"),
        // Step 1508.
        Ctl::Switch(("Tastatura na ekranu", "On-screen keyboard"), 52, "osk on", "osk off"),
        Ctl::Switch(("Tastatura gore, ne dole", "Keyboard at the top"), 53, "osk top", "osk bottom"),
        Ctl::Switch(("Taster se kuca zadržavanjem", "Resting on a key types it"), 54, "osk dwell 900", "osk dwell off"),
        Ctl::Drop(
            ("Lupa (Win i plus)", "Magnifier (Win+plus)"),
            &[
                ("Isključena", "Off"),
                ("Sočivo 2x", "Lens 2x"),
                ("Sočivo 3x", "Lens 3x"),
                ("Ceo ekran 2x", "Whole screen 2x"),
            ],
            39,
            &["zoom off", "zoom 2 lens", "zoom 3 lens", "zoom 2 full"],
        ),
        Ctl::Open(("Obaveštenja", "Notifications"), "notify"),
        Ctl::Choice(("Ne uznemiravaj", "Do not disturb"), ON_OFF, 0, &["quick dnd on", "quick dnd off"]),
        Ctl::Open(("Rezervna kopija", "Backup"), "backup status"),
        // Step 1379: the awards' one switch, and the list (TROPHY).
        Ctl::Choice(
            ("Odličja", "Awards"),
            &[("Isključeno", "Off"), ("Tiho", "Quiet"), ("Puno", "Full")],
            17,
            &["trophy mode off", "trophy mode quiet", "trophy mode full"],
        ),
        Ctl::Open(("Moja odličja", "My awards"), "trophy list"),
        // Step 797: where the games' sound goes and how loud (GAMESOUND).
        Ctl::Choice(
            ("Zvuk igara", "Game sound"),
            &[("Isključen", "Off"), ("Zvučnici", "Speakers"), ("Slušalice", "Headphones")],
            18,
            &["gamesound off", "gamesound speakers", "gamesound headphones"],
        ),
        Ctl::Slider(("Glasnoća igara", "Game volume"), 19, 0, 100, "gamesound volume ", ("%", "%")),
        // Step 1645: the groups, how the sounds are made, sound on screen.
        Ctl::Slider(("Igre: droidi", "Games: droids"), 59, 0, 100, "gamesound droids ", ("%", "%")),
        Ctl::Slider(("Igre: oružje", "Games: weapons"), 60, 0, 100, "gamesound weapons ", ("%", "%")),
        Ctl::Slider(("Igre: svet", "Games: world"), 61, 0, 100, "gamesound world ", ("%", "%")),
        Ctl::Slider(("Igre: znaci", "Games: signs"), 62, 0, 100, "gamesound signs ", ("%", "%")),
        Ctl::Choice(
            ("Igre: izrada zvuka", "Games: sound made"),
            &[("Modern", "Modern"), ("Retro", "Retro")],
            63,
            &["gamesound modern", "gamesound retro"],
        ),
        Ctl::Choice(
            ("Igre: zvuk na ekranu", "Games: sound on screen"),
            &[("Isključen", "Off"), ("Uključen", "On"), ("Kao titlovi", "As captions")],
            64,
            &["gamesound onscreen off", "gamesound onscreen on", "gamesound onscreen auto"],
        ),
    ],
    &[
        Ctl::Choice(
            ("Bez kamere i snimaka", "No camera or recordings"),
            ON_OFF,
            0,
            &["quick privacy on", "quick privacy off"],
        ),
        Ctl::Open(("Kamera i dozvole", "Camera and permissions"), "camera"),
        Ctl::Open(("Lanac poverenja", "Chain of trust"), "secureboot"),
        Ctl::Open(("Šta je privatno", "What stays private"), "privacy"),
    ],
    &[
        Ctl::Choice(
            ("Raspored", "Layout"),
            &[("Grupe", "Groups"), ("Ravna lista", "Flat list")],
            10,
            &["menu set flat off", "menu set flat on"],
        ),
        Ctl::Switch(("Stručne stavke", "Expert items"), 11, "menu set expert on", "menu set expert off"),
        Ctl::Switch(("Imena komandi", "Command names"), 12, "menu set names on", "menu set names off"),
        Ctl::Switch(("Prečice", "Shortcuts"), 13, "menu set keys on", "menu set keys off"),
        // Step 1413: a long press as a right click.
        Ctl::Switch(
            ("Dugo držanje = desni klik", "Long press = right click"),
            21,
            "menu set hold on",
            "menu set hold off",
        ),
        // Step 1418: windows keep their place.
        Ctl::Switch(
            ("Prozor se otvara gde je bio", "A window opens where it was"),
            22,
            "menu set places on",
            "menu set places off",
        ),
        Ctl::Choice(
            ("Podmeni se otvara", "A submenu opens"),
            &[("Klikom", "On click"), ("Preletom", "On hover")],
            14,
            &["menu set hover off", "menu set hover on"],
        ),
        // Step 1347.
        Ctl::Switch(("Mini plejer na Traci", "Mini player on the Bar"), 33, "soundbox mini on", "soundbox mini off"),
        Ctl::Slider(("Omiljeno na vrhu", "Favourites on top"), 15, 0, 5, "menu set favs ", ("", "")),
        Ctl::Drop(
            ("Grupe menija", "Groups of the menu"),
            &[("Neo", "Neo"), ("Prikaz", "View"), ("Programi", "Programs"), ("Pomoć", "Help")],
            16,
            &["", "", "", ""],
        ),
    ],
];
/// The menus whose groups the Menus hub lists (Window has none).
const PREFS_MENUS: [usize; 4] = [0, 2, 3, 4];

/// What a control's state is now, as the desk knows it: the choice, the
/// switch (1 on) or the number; None where only Neo DOS knows.
fn prefs_now(id: u8) -> Option<u64> {
    let b = |a: &AtomicBool| Some(a.load(Ordering::Relaxed) as u64);
    match id {
        1 => Some(effects::profile()).filter(|&p| p <= 2),
        2 => Some(mbar_on() as u64),
        3 => Some(FACES.load(Ordering::Relaxed) & 1),
        4 => Some((PAGES.load(Ordering::Relaxed) == 3) as u64),
        5 => Some(match lang::get() {
            lang::EN => 1,
            lang::BOTH => 2,
            _ => 0,
        }),
        6 => Some((savers::AFTER_MS.load(Ordering::Relaxed).max(0) as u64 / 60_000).clamp(1, 30)),
        10 => b(&MENU_FLAT),
        11 => b(&MENU_EXPERT),
        12 => b(&MENU_NAMES),
        13 => b(&MENU_KEYS),
        14 => b(&MENU_HOVER),
        15 => Some(MENU_FAVS.load(Ordering::Relaxed)),
        16 => Some(PREFS_MENU.load(Ordering::Relaxed)),
        17 => Some(awards::MODE.load(Ordering::Relaxed)),
        18 => Some(GAME_SOUND.load(Ordering::Relaxed)),
        19 => Some(GAME_VOLUME.load(Ordering::Relaxed)),
        20 => b(&LOOK_PREVIEW),
        21 => b(&LONG_PRESS),
        22 => b(&PLACES_ON),
        23 => b(&DESK_ICONS_ON),
        24 => Some(BAR_SEE.load(Ordering::Relaxed)),
        25 => b(&MENU_ROUND),
        33 => b(&mini::ON),
        // Steps 1500 to 1503.
        36 => Some(EASIER.load(Ordering::Relaxed).clamp(1, 5)),
        // Steps 1632 and 1633.
        40..=43 => Some(ARENA22.load(Ordering::Relaxed) >> ((id - 40) * 4) & 15),
        58 => Some(ARENA22.load(Ordering::Relaxed) >> 16 & 15),
        65 => Some(ARENA22.load(Ordering::Relaxed) >> 20 & 15),
        66..=72 => Some(!(ARENA22.load(Ordering::Relaxed) >> (24 + id - 66)) & 1),
        73 => Some(ARENA22.load(Ordering::Relaxed) >> 32 & 3),
        74 => Some(ARENA22.load(Ordering::Relaxed) >> 35 & 1),
        75 => Some(ARENA22.load(Ordering::Relaxed) >> 36 & 7),
        76 => Some(ARENA22.load(Ordering::Relaxed) >> 34 & 1),
        77 => Some(ARENA22.load(Ordering::Relaxed) >> 40 & 3),
        78..=80 => Some(ARENA22.load(Ordering::Relaxed) >> (44 + id - 78) & 1),
        59..=62 => Some(GAME_MIX.load(Ordering::Relaxed) >> ((id - 59) * 8) & 0xFF),
        63 => Some(GAME_MIX.load(Ordering::Relaxed) >> 32 & 1),
        64 => Some(GAME_MIX.load(Ordering::Relaxed) >> 40 & 3),
        37 => Some([0, 2, 1][contrast_mode().min(2) as usize]),
        49 => Some(EYE.load(Ordering::Relaxed) & 0xFF),
        50 => Some(EYE.load(Ordering::Relaxed) >> 8 & 1),
        51 => Some(neo_gfx::readable_font() as u64),
        // Step 1508.
        52..=54 => Some(osk::now() >> (id - 52) & 1),
        38 => Some(POINTER_INK.load(Ordering::Relaxed)),
        39 => Some(match effects::zoom() {
            (0, _) => 0,
            (_, true) => 3,
            (..=20, _) => 1,
            _ => 2,
        }),
        35 => Some(BUTTON_SET.load(Ordering::Relaxed)),
        34 => Some(QUILL.load(Ordering::Relaxed) & 15),
        84 | 85 => Some(QUILL.load(Ordering::Relaxed) >> (id - 60) & 1),
        86 | 87 => Some(QUILL.load(Ordering::Relaxed) >> ((id - 86) * 2 + 26) & 3),
        88 => Some(QUILL.load(Ordering::Relaxed) >> 30 & 7),
        91 => Some(QUILL.load(Ordering::Relaxed) >> 40 & 3),
        92 => Some(QUILL.load(Ordering::Relaxed) >> 42 & 1),
        93 => Some(QUILL.load(Ordering::Relaxed) >> 43 & 3),
        94 => Some(QUILL.load(Ordering::Relaxed) >> 46 & 1),
        95 => Some(QUILL.load(Ordering::Relaxed) >> 47 & 3),
        105 => Some(QUILL.load(Ordering::Relaxed) >> 52 & 3),
        106 | 107 => Some(QUILL.load(Ordering::Relaxed) >> (id - 52) & 1),
        k @ 96..=98 => Some(QUILL.load(Ordering::Relaxed) >> (k - 47) & 1),
        // Step 1684: 0 as the look says, then the list.
        89 => Some(slot(FONTS.load(Ordering::Relaxed))),
        99 => Some(slot(FONTS.load(Ordering::Relaxed) >> 8)),
        100 => Some(slot(FONTS.load(Ordering::Relaxed) >> 16)),
        101 => Some(FONTS.load(Ordering::Relaxed) >> 20 & 15),
        // The size of the text: 9 to 12 points, then the whole screen.
        90 => Some(match SCALE.load(Ordering::Relaxed).max(100) as u64 {
            100 => fonts_now().size as u64 - 8,
            s => 4 + ((s - 100) / 25).clamp(1, 4),
        }),
        // Step 1685.
        102 => Some(LABELS.load(Ordering::Relaxed) & 15),
        103 => Some(LABELS.load(Ordering::Relaxed) >> 4 & 15),
        104 => Some((LABELS.load(Ordering::Relaxed) >> 8 & 15) - 1),
        83 => Some(QUILL.load(Ordering::Relaxed) >> 20 & 1),
        82 => Some(QUILL.load(Ordering::Relaxed) >> 16 & 3),
        81 => Some(QUILL.load(Ordering::Relaxed) >> 12 & 1),
        44 | 45 => Some(QUILL.load(Ordering::Relaxed) >> ((id - 43) * 4) & 15),
        55 => Some(MUSIC_QUALITY.load(Ordering::Relaxed)),
        108 => Some(SOUND_BOX.load(Ordering::Relaxed) & 3),
        109 => Some(SOUND_BOX.load(Ordering::Relaxed) >> 4 & 7),
        110 | 111 => Some(SOUND_BOX.load(Ordering::Relaxed) >> (id - 108) & 1),
        56 => b(&HOURS12),
        57 => Some([2, 0, 1][OWN_ON.load(Ordering::Relaxed).min(2) as usize]),
        // Steps 1505 and 1506.
        46 => Some(HANDS.load(Ordering::Relaxed) >> 16 & 0xFF),
        47 | 48 => Some(HANDS.load(Ordering::Relaxed) >> (id - 23) & 1),
        26 => b(&EVENTS_ON),
        // Steps 1466 to 1474: the sound font, the clicks, the moments' volume.
        27 => Some(sound::font_on()),
        28 => Some(sound::clicks_on()),
        29 => Some(sound::volume()),
        // Step 1471: the bed, its volume, the state as sound.
        30 => Some(sound::AMBIENT.load(Ordering::Relaxed) & 0xFF),
        31 => Some(sound::AMBIENT.load(Ordering::Relaxed) >> 8 & 0xFF),
        32 => Some(sound::AMBIENT.load(Ordering::Relaxed) >> 16 & 1),
        _ => None,
    }
}

/// A font's place in its Prefs list: the look's own first.
fn slot(v: u64) -> u64 {
    match v & 15 {
        neo_gfx::smooth::LOOK => 0,
        k => k + 1,
    }
}

/// The menus' settings from More options… or `MENU SET` (desk tag
/// MENU_PREFS): 1 flat, 2 expert, 3 command names, 4 shortcuts, 5 hover,
/// 6 favourites, 7 the hidden groups.
fn menu_setting(key: u64, v: u64) {
    match key {
        19 => EASIER.store(v, Ordering::Relaxed),
        20 => ARENA22.store(v, Ordering::Relaxed),
        25 => GAME_MIX.store(v, Ordering::Relaxed),
        21 => QUILL.store(v, Ordering::Relaxed),
        26 => {
            FONTS.store(v, Ordering::Relaxed);
        }
        27 => CUSTOM_FONTS.store(v, Ordering::Relaxed),
        22 => HANDS.store(v, Ordering::Relaxed),
        23 => MUSIC_QUALITY.store(v.min(2), Ordering::Relaxed),
        28 => SOUND_BOX.store(v, Ordering::Relaxed),
        24 => HOURS12.store(v != 0, Ordering::Relaxed),
        1 => MENU_FLAT.store(v != 0, Ordering::Relaxed),
        2 => MENU_EXPERT.store(v != 0, Ordering::Relaxed),
        3 => MENU_NAMES.store(v != 0, Ordering::Relaxed),
        4 => MENU_KEYS.store(v != 0, Ordering::Relaxed),
        5 => MENU_HOVER.store(v != 0, Ordering::Relaxed),
        6 => MENU_FAVS.store(v.min(5), Ordering::Relaxed),
        7 => MENU_HIDE.store(v, Ordering::Relaxed),
        // MENUS RESET (step 1414): what was counted is forgotten.
        8 => FAV_USE.iter().for_each(|u| u.store(0, Ordering::Relaxed)),
        // Step 1419: a look shows when pointed at.
        9 => LOOK_PREVIEW.store(v != 0, Ordering::Relaxed),
        // Step 1413: a long press opens the right-click menu.
        10 => LONG_PRESS.store(v != 0, Ordering::Relaxed),
        // Step 1418: windows keep their place (0 off, 1 on, 2 forget).
        11 => {
            if v == 2 {
                PLACE_KEY.iter().for_each(|k| k.store(0, Ordering::Relaxed));
            } else {
                PLACES_ON.store(v != 0, Ordering::Relaxed);
            }
        }
        // Step 1411: the disks and the Bin on the desk.
        12 => DESK_ICONS_ON.store(v != 0, Ordering::Relaxed),
        // Step 430a: the desk through the Bar and the menu bar.
        13 => BAR_SEE.store(v.min(80), Ordering::Relaxed),
        // Step 696 (the rest): rounded menus, on or square.
        14 => MENU_ROUND.store(v != 0, Ordering::Relaxed),
        // Step 1433: Quill opens as printed (1) or with the marks (0).
        // Step 1477: the paths chosen for the desk's own drawing.
        18 => neo_fast::unpack(v),
        17 => BUTTON_SET.store(v.min(3), Ordering::Relaxed),
        // Round 74 (step 770): Neo DOS says whether event scripts are on
        // (bit 0) and whether DH0:s/on-blank waits for the saver (bit 1).
        15 => {
            EVENTS_ON.store(v & 1 != 0, Ordering::Relaxed);
            BLANK_EVENT.store(v & 2 != 0, Ordering::Relaxed);
        }
        _ => {}
    }
    MBAR_SUB.store(0, Ordering::Relaxed);
}

/// What Prefs may have drawn on: the window, its shadow and a long page's
/// last row below it, down to the Bar (UX review B4: black lines and the
/// word *Advanced* stayed on the desk after Prefs closed).
fn prefs_area() -> Rect {
    let (x, y, w, _) = prefs_at();
    (x, y, w + 6, (desk_h() - 41 - y).max(1))
}

fn prefs_at() -> Rect {
    let w = 680.min(desk_w() - 24);
    let h = 440.min(desk_h() - desk_top() - 60);
    ((desk_w() - w) / 2, desk_top() + (desk_h() - desk_top() - 41 - h) / 2, w, h)
}

/// Opens the Prefs window on its icons (1) or a hub (2 + k); what to draw.
/// Step 762, *Settings for this…*: the Prefs hub of a program that runs
/// inside Neo DOS (Neo DOS is busy with it, so typing PREFS HERE would
/// wait until it closes): the hub's number, or None.
fn hub_of(name: &str) -> Option<u64> {
    let has = |w: &str| {
        name.len() >= w.len() && name.as_bytes().windows(w.len()).any(|x| x.eq_ignore_ascii_case(w.as_bytes()))
    };
    if has("gramof") || has("soundbox") || has("talas") || has("ritam") || has("produkc") || has("catcher") {
        Some(1)
    } else if has("snaps") {
        Some(5)
    } else if has("neofilm") {
        Some(4)
    } else if has("quill") || has("pero") {
        Some(3)
    } else if has("fioka") || has("drawer") || has("soba") || has("room") {
        Some(0)
    } else {
        None
    }
}

/// The settings of the program called `name`, in place (step 762): its
/// Prefs hub straight in the Prefs window, else `PREFS HERE <name>`.
fn settings_here(desk: &mut Desk, name: &str) -> Option<Rect> {
    if name.len() >= 5 && name.as_bytes()[..5].eq_ignore_ascii_case(b"arena") {
        // Its rows are far down among the devices.
        let r = prefs_open(2 + DEVICES_HUB as u64);
        let first = HUB_CTLS[DEVICES_HUB].iter().position(|c| ctl_name(c).0.starts_with("Arena"));
        PREFS_PART.store((first.unwrap_or(0) / prefs_parts(DEVICES_HUB).0) as u64, Ordering::Relaxed);
        return r;
    }
    match hub_of(name) {
        Some(h) => prefs_open(2 + h),
        None => run_dos(desk, &["prefs here ", name]),
    }
}

/// The part of a long hub on show: a page with more rows than the window
/// has room for is shown a windowful at a time (the wheel or < and >).
static PREFS_PART: AtomicU64 = AtomicU64::new(0);
/// Rows of a hub that fit, the two of *Advanced* kept together.
fn prefs_fit() -> usize {
    ((prefs_at().3 - TITLE_H - 46) / prefs_row_h()).max(3) as usize
}
/// Rows in one part, and how many parts the hub has.
fn prefs_parts(hub: usize) -> (usize, usize) {
    let (rows, fit) = (HUB_CTLS[hub].len() + 2, prefs_fit());
    if rows <= fit {
        return (rows, 1);
    }
    // One row less, so that *Every option* fits under a last *Advanced*.
    let one = fit - 1;
    (one, (rows - 1).div_ceil(one))
}
fn prefs_part(hub: usize) -> usize {
    (PREFS_PART.load(Ordering::Relaxed) as usize).min(prefs_parts(hub).1 - 1)
}
/// Whether row `i` is in the part on show; *Advanced* is row `len`.
fn prefs_shown(hub: usize, i: usize) -> bool {
    i / prefs_parts(hub).0 == prefs_part(hub)
}
/// The other part, `by` parts on; what to draw, None at the ends.
fn prefs_turn(by: i32) -> Option<Rect> {
    let hub = (PREFS_OPEN.load(Ordering::Relaxed) as usize).checked_sub(2)?;
    let to = (prefs_part(hub) as i32 + by).clamp(0, prefs_parts(hub).1 as i32 - 1) as usize;
    if to == prefs_part(hub) {
        return None;
    }
    PREFS_PART.store(to as u64, Ordering::Relaxed);
    PREFS_DROP.store(0, Ordering::Relaxed);
    Some(prefs_at())
}
/// The < and > of a long hub, in the middle of its head.
fn prefs_turn_at(k: i32) -> Rect {
    let (x, y, w, _) = prefs_at();
    (x + w / 2 - 74 + k * 100, y + TITLE_H + 6, 34, 24)
}

fn prefs_open(to: u64) -> Option<Rect> {
    PREFS_PART.store(0, Ordering::Relaxed);
    PREFS_OPEN.store(to, Ordering::Relaxed);
    PREFS_MORE.store(false, Ordering::Relaxed);
    PREFS_DROP.store(0, Ordering::Relaxed);
    if to == 2 + MENUS_HUB as u64 {
        // More options… of the menu just used shows that menu's groups.
        let last = PREFS_MENU_FROM.load(Ordering::Relaxed);
        PREFS_MENU.store(PREFS_MENUS.iter().position(|&m| m == last as usize).unwrap_or(0) as u64, Ordering::Relaxed);
    }
    Some(prefs_at())
}
/// The menu whose More options… was chosen last.
static PREFS_MENU_FROM: AtomicU64 = AtomicU64::new(0);

const PREFS_ROW: i32 = 32;
/// The height of a row: a page with more than nine controls draws them
/// closer, so all of them and *Advanced* fit.
fn prefs_row_h() -> i32 {
    match PREFS_OPEN.load(Ordering::Relaxed) as usize {
        h if h >= 2 && HUB_CTLS[h - 2].len() > 9 => 27,
        _ => PREFS_ROW,
    }
}
/// The close box in the title bar.
fn prefs_close_at() -> Rect {
    let (x, y, w, _) = prefs_at();
    let (cx, cy) = close_dot(w);
    (x + cx - 9, y + cy - 9, 19, 19)
}
/// The icon tile `k`: 3 by 3.
fn prefs_tile_at(k: usize) -> Rect {
    let (x, y, w, h) = prefs_at();
    let (tw, th) = ((w - 40) / 3, (h - TITLE_H - 24) / 3);
    (x + 20 + (k % 3) as i32 * tw, y + TITLE_H + 12 + (k / 3) as i32 * th, tw, th)
}
/// The control rows' left column: its right edge (the Menus hub keeps its
/// groups on the right).
fn prefs_col_r(hub: usize) -> i32 {
    let (x, _, w, _) = prefs_at();
    if hub == MENUS_HUB {
        x + w * 64 / 100
    } else {
        x + w - 16
    }
}
fn prefs_row_y(i: usize) -> i32 {
    let first = match (PREFS_OPEN.load(Ordering::Relaxed) as usize).checked_sub(2) {
        Some(hub) => prefs_part(hub) * prefs_parts(hub).0,
        None => 0,
    };
    prefs_at().1 + TITLE_H + 40 + (i as i32 - first as i32) * prefs_row_h()
}
/// A control's own part of its row (the switch, the buttons, the list,
/// the track, the button): x, width.
fn prefs_ctl_x(c: &Ctl, right: i32) -> (i32, i32) {
    let w = match c {
        Ctl::Switch(..) => 44,
        Ctl::Choice(_, opts, ..) => opts.iter().map(|o| choice_w(*o)).sum(),
        Ctl::Drop(..) => 190,
        Ctl::Slider(..) => 200,
        Ctl::Open(..) => 90,
    };
    (right - w, w)
}
fn choice_w((sr, en): Pair) -> i32 {
    neo_gfx::text_width(lang::pick_one(sr, en).as_str(), 1) + 16
}
/// The Back button of a hub.
fn prefs_back_at() -> Rect {
    let (x, y, _, _) = prefs_at();
    (x + 12, y + TITLE_H + 6, 84, 24)
}
/// Copy link (step 773): top right of a hub, puts `neo:prefs/<word>` in
/// the clipboard (LINK COPY PREFS in Neo DOS), to paste in a note, a mail
/// or a guide; a click on such a link opens this page again.
fn prefs_link_at() -> Rect {
    let (x, y, w, _) = prefs_at();
    (x + w - 16 - 150, y + TITLE_H + 6, 150, 24)
}
/// The hub whose link was copied, + 1 (its button then says so).
static PREFS_LINKED: AtomicU64 = AtomicU64::new(0);
/// The Advanced switch's row, after the controls.
fn prefs_more_row(hub: usize) -> usize {
    HUB_CTLS[hub].len()
}

fn prefs_window(s: &Screen) {
    let open = PREFS_OPEN.load(Ordering::Relaxed);
    if open == 0 {
        return;
    }
    let (x, y, w, h) = prefs_at();
    s.rect(x + 5, y + 6, w, h, mix(pal().wall_bottom, 0, 1, 2));
    let title = if open == 1 {
        let mut t = lang::Txt::new();
        t.push("Podešavanja · Prefs");
        t
    } else {
        let ((sr, en), _) = PREFS_HUBS[open as usize - 2];
        let mut t = lang::Txt::new();
        t.push("Podešavanja › ");
        t.push(sr);
        t.push(" · Prefs › ");
        t.push(en);
        t
    };
    // A window frame of the look; its close box closes it.
    frame(s, (x, y), (w, h), title.as_str());
    if open == 1 {
        for (k, ((sr, en), _)) in PREFS_HUBS.iter().enumerate() {
            let (tx, ty, tw, th) = prefs_tile_at(k);
            s.rect(tx + 6, ty + 4, tw - 12, th - 8, pal().page);
            s.frame(tx + 6, ty + 4, tw - 12, th - 8, pal().line);
            hub_icon(s, k, (tx + tw / 2, ty + th / 2 - 12));
            let name = lang::pick_one(sr, en);
            let n = neo_gfx::text_width(name.as_str(), 1);
            s.text(
                tx + (tw - n) / 2,
                ty + th - if lang::get() == lang::BOTH { 42 } else { 30 },
                name.as_str(),
                1,
                pal().ink,
            );
            if lang::get() == lang::BOTH {
                let m = neo_gfx::text_width(en, 1);
                s.text(tx + (tw - m) / 2, ty + th - 25, en, 1, pal().muted);
            }
        }
        return;
    }
    let hub = open as usize - 2;
    let (bx, by, bw, bh) = prefs_back_at();
    button(s, (bx, by, bw, bh), ("< Sve", "< All"), false);
    hub_icon(s, hub, (bx + bw + 34, by + 16));
    let copied = PREFS_LINKED.load(Ordering::Relaxed) == hub as u64 + 1;
    let label = if copied { ("Veza kopirana", "Link copied") } else { ("Kopiraj vezu", "Copy link") };
    button(s, prefs_link_at(), label, copied);
    let right = prefs_col_r(hub);
    for (i, c) in HUB_CTLS[hub].iter().enumerate().filter(|(i, _)| prefs_shown(hub, *i)) {
        draw_ctl(s, c, prefs_row_y(i), right);
    }
    // Advanced (step 789: Advanced Prefs as a switch in the same window).
    let mr = prefs_more_row(hub);
    if prefs_shown(hub, mr) {
        let my = prefs_row_y(mr) + 6;
        s.rect(x + 16, my - 4, right - x - 16, 1, pal().line);
        let more = PREFS_MORE.load(Ordering::Relaxed);
        draw_ctl(s, &Ctl::Switch(("Napredno", "Advanced"), 0, "", ""), my, right);
        draw_switch(s, (right - 44, my + 4), more);
        if more {
            let open_all = Ctl::Open(("Sve opcije (u Neo DOS-u)", "Every option (in Neo DOS)"), "");
            draw_ctl(s, &open_all, my + prefs_row_h(), right);
        }
    }
    let parts = prefs_parts(hub).1;
    if parts > 1 {
        // Which part of how many, and the way to the others.
        let at = prefs_part(hub);
        button(s, prefs_turn_at(0), ("<", "<"), at > 0);
        button(s, prefs_turn_at(1), (">", ">"), at + 1 < parts);
        let mut t = lang::Txt::new();
        for (k, n) in [at + 1, parts].into_iter().enumerate() {
            if k == 1 {
                t.push(" / ");
            }
            t.push(core::str::from_utf8(&[b'0' + n.min(9) as u8]).unwrap_or(""));
        }
        let (tx, ty, tw, th) = prefs_turn_at(0);
        s.text(tx + tw + 13, ty + (th - 12) / 2, t.as_str(), 1, pal().ink);
    }
    if hub == MENUS_HUB {
        // The groups of the chosen menu: a tick shows it in its menu.
        let gx = right + 24;
        let m = PREFS_MENUS[PREFS_MENU.load(Ordering::Relaxed) as usize % PREFS_MENUS.len()];
        let hide = MENU_HIDE.load(Ordering::Relaxed);
        let room = ((x + w - gx - 12) / 8).max(4) as usize;
        let head = lang::pick_one("Grupe u meniju", "Groups in the menu");
        s.text(gx, prefs_row_y(0) + 8, cut(head.as_str(), room), 1, pal().accent);
        for (i, k) in menu_groups(m).enumerate() {
            let gy = prefs_row_y(i + 1);
            s.rect(gx, gy + 6, 14, 14, pal().page);
            s.frame(gx, gy + 6, 14, 14, pal().ink);
            if hide >> k & 1 == 0 {
                s.line(gx + 3, gy + 13, gx + 6, gy + 17, 2, pal().accent);
                s.line(gx + 6, gy + 17, gx + 12, gy + 8, 2, pal().accent);
            }
            let (sr, en) = MGROUPS[k].0;
            let room = room.saturating_sub(3).max(4);
            s.text(gx + 22, gy + 8, cut(lang::pick_one(sr, en).as_str(), room), 1, pal().ink);
        }
    }
    // The open drop-down list, over everything below it.
    if let Some(Ctl::Drop(_, opts, id, _)) = open_drop(hub) {
        let (lx, ly, lw, _) = drop_list_at(hub);
        let now = prefs_now(id);
        s.rect(lx, ly, lw, opts.len() as i32 * 24 + 4, pal().page);
        s.frame(lx, ly, lw, opts.len() as i32 * 24 + 4, pal().ink);
        for (j, (sr, en)) in opts.iter().enumerate() {
            let iy = ly + 2 + j as i32 * 24;
            if now == Some(j as u64) {
                s.rect(lx + 2, iy, lw - 4, 23, pal().accent);
            }
            let ink = if now == Some(j as u64) { pal().page } else { pal().ink };
            s.text(lx + 10, iy + 4, cut(lang::pick_one(sr, en).as_str(), ((lw - 20) / 8) as usize), 1, ink);
        }
    }
}

/// The groups of menu `m`, as `MGROUPS` numbers.
fn menu_groups(m: usize) -> impl Iterator<Item = usize> {
    MBAR[m].1.iter().filter_map(|a| match a {
        MAct::Sub(k) => Some(*k),
        MAct::X(MAct::Sub(k)) => Some(*k),
        _ => None,
    })
}

fn open_drop(hub: usize) -> Option<Ctl> {
    match PREFS_DROP.load(Ordering::Relaxed) {
        0 => None,
        r => HUB_CTLS[hub].get(r as usize - 1).copied(),
    }
}
fn drop_list_at(hub: usize) -> Rect {
    let r = PREFS_DROP.load(Ordering::Relaxed).max(1) as usize - 1;
    let c = HUB_CTLS[hub][r.min(HUB_CTLS[hub].len() - 1)];
    let n = if let Ctl::Drop(_, opts, ..) = c { opts.len() } else { 1 };
    let (cx, cw) = prefs_ctl_x(&c, prefs_col_r(hub));
    let lh = n as i32 * 24 + 4;
    let under = prefs_row_y(r) + 28;
    // Low on the page the list opens upwards: only the window is redrawn.
    let (_, py, _, ph) = prefs_at();
    let ly = if under + lh > py + ph { (prefs_row_y(r) - lh).max(py + TITLE_H) } else { under };
    (cx, ly, cw, lh)
}

fn button(s: &Screen, (x, y, w, h): Rect, (sr, en): Pair, lit: bool) {
    if !candy() && !neon() && !square_look() {
        // S-184: a soft, rounded button in the look's colours.
        soft_box(
            s,
            (x, y, w, h),
            if lit { pal().accent } else { pal().window },
            if lit { pal().accent } else { pal().line },
            h / 2,
        );
        let t = lang::pick_one(sr, en);
        let n = neo_gfx::text_width(t.as_str(), 1);
        s.text(x + (w - n) / 2, y + (h - 12) / 2, t.as_str(), 1, if lit { pal().page } else { pal().ink });
        return;
    }
    s.rect(x, y, w, h, if lit { pal().accent } else { pal().window });
    if candy() {
        // Candy (step 1408): a gel button, rose when lit, pistachio else.
        let c = if lit { pal().accent } else { 0xD8EDCF };
        for r in 1..h - 1 {
            s.rect(x + 1, y + r, w - 2, 1, gel(c, r - 1, h - 2));
        }
    }
    // Night Neon (step 1409): a neon outline, cyan, pink when lit.
    let edge = if neon() { NEON_COLOURS[if lit { 0 } else { 1 }] } else { pal().line };
    s.frame(x, y, w, h, edge);
    let t = lang::pick_one(sr, en);
    let n = neo_gfx::text_width(t.as_str(), 1);
    s.text(x + (w - n) / 2, y + (h - 12) / 2, t.as_str(), 1, if lit { pal().page } else { pal().ink });
}

fn draw_switch(s: &Screen, (x, y): (i32, i32), on: bool) {
    if !square_look() {
        // S-184: a round track and a round knob, as switches look today.
        let track = if on { pal().accent } else { pal().muted };
        soft_box(s, (x, y, 44, 20), track, if on { pal().accent } else { pal().line }, 10);
        let kx = if on { x + 34 } else { x + 10 };
        s.disc(kx, y + 11, 8, mix(track, 0, 1, 4));
        s.disc(kx, y + 10, 8, pal().page);
        return;
    }
    s.rect(x, y, 44, 20, if on { pal().accent } else { pal().line });
    s.rect(x + 1, y + 1, 42, 18, if on { pal().accent } else { pal().muted });
    let kx = if on { x + 26 } else { x + 3 };
    s.rect(kx, y + 3, 15, 14, pal().page);
}

fn ctl_name(c: &Ctl) -> Pair {
    match c {
        Ctl::Switch(l, ..) | Ctl::Choice(l, ..) | Ctl::Drop(l, ..) | Ctl::Slider(l, ..) | Ctl::Open(l, _) => *l,
    }
}

fn draw_ctl(s: &Screen, c: &Ctl, y: i32, right: i32) {
    let x = prefs_at().0 + 16;
    let label = ctl_name(c);
    let (cx, cw) = prefs_ctl_x(c, right);
    draw_pair_cut(s, (x, y + 8), label, ((cx - x - 12) / 8).max(4) as usize);
    match *c {
        Ctl::Switch(_, id, ..) => {
            if id != 0 {
                draw_switch(s, (cx, y + 4), prefs_now(id) == Some(1));
            }
        }
        Ctl::Choice(_, opts, id, _) if !square_look() && !candy() && !neon() => {
            // S-184: one rounded track, the chosen part a pill inside it
            // (a segmented control); the parts stay where clicks find them.
            let now = prefs_now(id);
            let total: i32 = opts.iter().map(|o| choice_w(*o) - 1).sum::<i32>() + 1;
            soft_box(s, (cx, y + 2, total, 24), pal().window, pal().line, 12);
            let mut bx = cx;
            for (j, o) in opts.iter().enumerate() {
                let bw = choice_w(*o);
                let lit = now == Some(j as u64);
                if lit {
                    soft_box(s, (bx + 2, y + 4, bw - 4, 20), pal().accent, pal().accent, 10);
                } else if j > 0 && now != Some(j as u64 - 1) {
                    s.rect(bx, y + 8, 1, 12, pal().line);
                }
                let t = lang::pick_one(o.0, o.1);
                let n = neo_gfx::text_width(t.as_str(), 1);
                s.text(bx + (bw - n) / 2, y + 8, t.as_str(), 1, if lit { pal().page } else { pal().ink });
                bx += bw - 1;
            }
        }
        Ctl::Choice(_, opts, id, _) => {
            let now = prefs_now(id);
            let mut bx = cx;
            for (j, o) in opts.iter().enumerate() {
                let bw = choice_w(*o);
                button(s, (bx, y + 2, bw, 24), *o, now == Some(j as u64));
                bx += bw - 1;
            }
        }
        Ctl::Drop(_, opts, id, _) => {
            let now = prefs_now(id).map_or(("…", "…"), |j| opts[j as usize % opts.len()]);
            soft_box(s, (cx, y + 2, cw, 24), pal().page, pal().ink, 8);
            s.text(cx + 8, y + 8, cut(lang::pick_one(now.0, now.1).as_str(), ((cw - 30) / 8) as usize), 1, pal().ink);
            s.text(cx + cw - 16, y + 8, "v", 1, pal().ink);
        }
        Ctl::Slider(_, id, min, max, _, (usr, uen)) => {
            let v = prefs_now(id).unwrap_or(min).clamp(min, max);
            let tw = cw - 50;
            let fill = ((v - min) * tw as u64 / (max - min).max(1)) as i32;
            s.rect(cx, y + 13, tw, 4, pal().line);
            s.rect(cx, y + 13, fill, 4, pal().accent);
            s.disc(cx + fill, y + 15, 7, pal().accent);
            s.disc(cx + fill, y + 15, 4, pal().page);
            let mut t = lang::Txt::new();
            let mut num = [0u8; 20];
            t.push(fmt_u(v, &mut num));
            let unit = lang::pick_one(usr, uen);
            if !unit.as_str().is_empty() {
                t.push(" ");
                t.push(unit.as_str());
            }
            s.text(cx + tw + 10, y + 8, t.as_str(), 1, pal().ink);
        }
        Ctl::Open(..) => button(s, (cx, y + 2, cw, 24), ("Otvori", "Open"), false),
    }
}

/// A pair in at most `room` characters: in both languages the English
/// part gets what is left, or the label stays Serbian.
fn draw_pair_cut(s: &Screen, (x, y): (i32, i32), (sr, en): Pair, room: usize) {
    if lang::get() == lang::BOTH {
        let sr = cut(sr, room);
        let left = room as i32 * 8 - neo_gfx::text_width(sr, 1) - neo_gfx::text_width(" · ", 1);
        let after = s.text(x, y, sr, 1, pal().ink);
        if left >= 40 {
            let after = s.text(after, y, " · ", 1, pal().muted);
            s.text(after, y, neo_gfx::text_fit(en, 1, left), 1, pal().muted);
        }
    } else {
        let t = lang::pick_one(sr, en);
        s.text(x, y, cut(t.as_str(), room), 1, pal().ink);
    }
}

/// A small number as text.
fn fmt_u(v: u64, buf: &mut [u8; 20]) -> &str {
    let mut n = v;
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 || i == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("?")
}

/// The hubs' icons, drawn with lines and discs in the look's colours,
/// about 48 by 40 around (cx, cy).
fn hub_icon(s: &Screen, k: usize, (cx, cy): (i32, i32)) {
    let (ink, acc, page) = (pal().ink, pal().accent, pal().page);
    match k {
        0 => {
            // Look: a palette with three dabs.
            s.disc(cx, cy, 18, ink);
            s.disc(cx, cy, 16, page);
            s.disc(cx - 7, cy - 6, 4, acc);
            s.disc(cx + 6, cy - 7, 4, pal().line);
            s.disc(cx + 8, cy + 5, 4, ink);
            s.disc(cx - 4, cy + 8, 3, pal().window);
        }
        1 => {
            // Sound: a speaker and two waves.
            s.rect(cx - 16, cy - 6, 8, 12, ink);
            s.line(cx - 8, cy - 6, cx, cy - 14, 2, ink);
            s.line(cx - 8, cy + 6, cx, cy + 14, 2, ink);
            s.line(cx, cy - 14, cx, cy + 14, 2, ink);
            s.line(cx + 6, cy - 6, cx + 6, cy + 6, 2, acc);
            s.line(cx + 12, cy - 11, cx + 12, cy + 11, 2, acc);
        }
        2 => {
            // Network: four bars, growing.
            for b in 0..4 {
                let bh = 8 + b * 7;
                s.rect(cx - 16 + b * 9, cy + 14 - bh, 6, bh, if b < 3 { acc } else { pal().line });
            }
        }
        3 => {
            // Language: "Aa" and "Ћ".
            s.text(cx - 18, cy - 8, "Aa", 2, ink);
            s.text(cx + 6, cy - 8, "Ћ", 2, acc);
        }
        4 => {
            // Screen: a monitor on its foot.
            s.rect(cx - 18, cy - 14, 36, 22, ink);
            s.rect(cx - 15, cy - 11, 30, 16, acc);
            s.rect(cx - 3, cy + 8, 6, 5, ink);
            s.rect(cx - 10, cy + 13, 20, 3, ink);
        }
        5 => {
            // Devices: a plug.
            s.rect(cx - 10, cy - 6, 20, 16, ink);
            s.rect(cx - 6, cy - 14, 3, 8, ink);
            s.rect(cx + 3, cy - 14, 3, 8, ink);
            s.rect(cx - 2, cy + 10, 4, 8, acc);
        }
        6 => {
            // User: a head and shoulders.
            s.disc(cx, cy - 7, 8, ink);
            s.disc(cx, cy + 16, 15, ink);
            s.rect(cx - 16, cy + 16, 32, 16, pal().page);
            s.disc(cx, cy - 7, 5, acc);
        }
        7 => {
            // Privacy: a padlock.
            s.disc(cx, cy - 6, 9, ink);
            s.disc(cx, cy - 6, 6, page);
            s.rect(cx - 6, cy - 6, 12, 6, page);
            s.rect(cx - 12, cy - 2, 24, 18, ink);
            s.disc(cx, cy + 6, 3, acc);
        }
        _ => {
            // Menus: a bar and a pulled-down list.
            s.rect(cx - 18, cy - 14, 36, 6, ink);
            s.rect(cx - 14, cy - 8, 22, 22, page);
            s.frame(cx - 14, cy - 8, 22, 22, ink);
            for r in 0..3 {
                s.rect(cx - 10, cy - 4 + r * 6, 14, 2, if r == 1 { acc } else { ink });
            }
        }
    }
}

/// What the Prefs window does with a click at `p` (it is open): the
/// command to type into Neo DOS (`quiet` behind the window, or Neo DOS
/// in front for a tool), and whether the click was the window's.
enum PrefsDo {
    Nothing,
    Quiet(&'static str),
    QuietNum(&'static str, u64),
    Front(&'static str),
    PrefsMore(&'static str),
    Looks,
    CopyLink(&'static str),
}

fn prefs_click(p: (i32, i32)) -> (bool, PrefsDo, Option<Rect>) {
    let open = PREFS_OPEN.load(Ordering::Relaxed);
    let (x, y, w, h) = prefs_at();
    let inside = |(rx, ry, rw, rh): Rect| (rx..rx + rw).contains(&p.0) && (ry..ry + rh).contains(&p.1);
    let all = Some(prefs_area());
    if inside(prefs_close_at()) {
        PREFS_OPEN.store(0, Ordering::Relaxed);
        return (true, PrefsDo::Nothing, all);
    }
    if open >= 2 {
        let hub = open as usize - 2;
        if let Some(Ctl::Drop(_, opts, id, cmds)) = open_drop(hub) {
            let (lx, ly, lw, lh) = drop_list_at(hub);
            PREFS_DROP.store(0, Ordering::Relaxed);
            if inside((lx, ly, lw, lh)) {
                let j = (((p.1 - ly - 2) / 24).max(0) as usize).min(opts.len() - 1);
                if id == 16 {
                    PREFS_MENU.store(j as u64, Ordering::Relaxed);
                    return (true, PrefsDo::Nothing, all);
                }
                return (true, PrefsDo::Quiet(cmds[j]), all);
            }
            if inside((x, y, w, h)) {
                return (true, PrefsDo::Nothing, all);
            }
        }
    }
    if !inside((x, y, w, h)) {
        return (false, PrefsDo::Nothing, None);
    }
    if open == 1 {
        for k in 0..PREFS_HUBS.len() {
            if inside(prefs_tile_at(k)) {
                PREFS_OPEN.store(2 + k as u64, Ordering::Relaxed);
                PREFS_PART.store(0, Ordering::Relaxed);
                PREFS_MORE.store(false, Ordering::Relaxed);
                return (true, PrefsDo::Nothing, all);
            }
        }
        return (true, PrefsDo::Nothing, None);
    }
    let hub = open as usize - 2;
    if inside(prefs_back_at()) {
        PREFS_OPEN.store(1, Ordering::Relaxed);
        PREFS_DROP.store(0, Ordering::Relaxed);
        PREFS_LINKED.store(0, Ordering::Relaxed);
        return (true, PrefsDo::Nothing, all);
    }
    if inside(prefs_link_at()) {
        PREFS_LINKED.store(hub as u64 + 1, Ordering::Relaxed);
        return (true, PrefsDo::CopyLink(PREFS_HUBS[hub].1), all);
    }
    let right = prefs_col_r(hub);
    let row_hit =
        |ry: i32, (cx, cw): (i32, i32)| (cx..cx + cw).contains(&p.0) && (ry..ry + prefs_row_h()).contains(&p.1);
    for k in 0..2 {
        if prefs_parts(hub).1 > 1 && inside(prefs_turn_at(k)) {
            return (true, PrefsDo::Nothing, prefs_turn(k * 2 - 1));
        }
    }
    for (i, c) in HUB_CTLS[hub].iter().enumerate().filter(|(i, _)| prefs_shown(hub, *i)) {
        let ry = prefs_row_y(i);
        let (cx, cw) = prefs_ctl_x(c, right);
        if !row_hit(ry, (cx, cw)) {
            continue;
        }
        let what = match *c {
            Ctl::Switch(_, id, on, off) => PrefsDo::Quiet(if prefs_now(id) == Some(1) { off } else { on }),
            Ctl::Choice(_, opts, id, cmds) => {
                let mut bx = cx;
                let mut pick = None;
                for (j, o) in opts.iter().enumerate() {
                    let bw = choice_w(*o);
                    if (bx..bx + bw).contains(&p.0) {
                        pick = Some(j);
                    }
                    bx += bw - 1;
                }
                match pick {
                    Some(j) => {
                        prefs_local(id, j as u64);
                        PrefsDo::Quiet(cmds[j])
                    }
                    None => PrefsDo::Nothing,
                }
            }
            Ctl::Drop(..) => {
                PREFS_DROP.store(i as u64 + 1, Ordering::Relaxed);
                PrefsDo::Nothing
            }
            Ctl::Slider(_, id, min, max, cmd, _) => {
                let tw = cw - 50;
                let v = min + (((p.0 - cx).clamp(0, tw) as u64 * (max - min) + tw as u64 / 2) / tw.max(1) as u64);
                prefs_local(id, v);
                // Step 1473: the end of a slider, as a detent under a finger.
                sound::click(if v == min || v == max { 0 } else { 2 });
                PrefsDo::QuietNum(cmd, v)
            }
            Ctl::Open(_, "#looks") => PrefsDo::Looks,
            Ctl::Open(_, cmd) => PrefsDo::Front(cmd),
        };
        return (true, what, all);
    }
    // Advanced, and Every option under it.
    let my = prefs_row_y(prefs_more_row(hub)) + 6;
    let last = prefs_shown(hub, prefs_more_row(hub));
    if last && row_hit(my, (right - 44, 44)) {
        PREFS_MORE.store(!PREFS_MORE.load(Ordering::Relaxed), Ordering::Relaxed);
        return (true, PrefsDo::Nothing, all);
    }
    if last && PREFS_MORE.load(Ordering::Relaxed) && row_hit(my + prefs_row_h(), (right - 90, 90)) {
        return (true, PrefsDo::PrefsMore(PREFS_HUBS[hub].1), all);
    }
    if hub == MENUS_HUB {
        let gx = right + 24;
        let m = PREFS_MENUS[PREFS_MENU.load(Ordering::Relaxed) as usize % PREFS_MENUS.len()];
        for (i, k) in menu_groups(m).enumerate() {
            if row_hit(prefs_row_y(i + 1), (gx, x + w - gx)) {
                let hide = MENU_HIDE.load(Ordering::Relaxed) ^ (1 << k);
                menu_setting(7, hide);
                return (true, PrefsDo::QuietNum("menu set hide ", hide), all);
            }
        }
    }
    (true, PrefsDo::Nothing, None)
}

/// The games' sound as Neo DOS told it (step 797): 0 off, 1 speakers,
/// 2 headphones; and the volume.
static GAME_SOUND: AtomicU64 = AtomicU64::new(1);
static GAME_VOLUME: AtomicU64 = AtomicU64::new(70);

/// A menu choice takes effect on the desk at once; Neo DOS then keeps it.
fn prefs_local(id: u8, v: u64) {
    match id {
        10 => menu_setting(1, v),
        14 => menu_setting(5, v),
        15 => menu_setting(6, v),
        17 => awards::MODE.store(v.min(2), Ordering::Relaxed),
        18 => GAME_SOUND.store(v.min(2), Ordering::Relaxed),
        19 => GAME_VOLUME.store(v.min(100), Ordering::Relaxed),
        29 => sound::set_volume(v),
        31 => sound::ambient_volume(v),
        _ => {}
    }
}

/// Types a command into Neo DOS without bringing it forward: the Prefs
/// window stays in front, Neo DOS keeps the setting in ENVARC:.
fn dos_quiet(parts: &[&str]) {
    for b in core::iter::once(0x18u8).chain(parts.iter().flat_map(|p| p.bytes())).chain(core::iter::once(b'\r')) {
        let _ = neo_rt::type_to_console(FOCUS, b);
    }
}

/// The menu bar on or off (SETENV menubar, kept in ENVARC:).
fn set_menubar(desk: &mut Desk, on: bool) -> bool {
    if MBAR_ON.swap(on, Ordering::Relaxed) == on {
        return false;
    }
    mbar_pull(0);
    if on {
        // Windows under the bar come down below it.
        for w in desk.windows.iter_mut().flatten() {
            w.at.1 = w.at.1.max(MBAR_H);
        }
    }
    true
}

/// Has Neo DOS keep the menu bar on or off, and tells the desk.
fn keep_menubar(on: bool) {
    let word: &[u8] = if on { b"on" } else { b"off" };
    let keys = [0x18].iter().chain(b"setenv save menubar ".iter());
    for b in keys.chain(word).chain(b"\r") {
        let _ = neo_rt::type_to_console(FOCUS, *b);
    }
}

// The right-click menu, one for the whole system (step 613, the owner,
// 3.12.2026). A right click on the desk or the Bar gives the desk's menu,
// on a window's title bar or its button on the Bar that window's menu; the
// Menu key and Shift+F10 open it where the pointer is. Inside a program's
// window the right click stays the program's (it adds its own entries
// later). Inspired by: Workbench's right mouse button menus (Amiga, 1985),
// the context menu (Windows 95, 1995), the Services menu (NeXTSTEP, 1989).
static CTX_OPEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static CTX_X: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
static CTX_Y: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
/// 0: the desk's menu; otherwise the window's `seq` + 1.
static CTX_WINDOW: AtomicU64 = AtomicU64::new(0);
/// The desk's menu: these Neo menu items, which do the same there, and
/// the menu bar on or off (MBAR_ITEM, step 614).
const DESK_CTX: [usize; 6] = [0, LOOK_ITEM, LANG_ITEM, 2, 1, MBAR_ITEM];
const MBAR_ITEM: usize = 100;
/// A window's menu.
const WINDOW_CTX: [(&str, &str); 7] = [
    ("U prvi plan", "To the front"),
    ("Na Traku", "To the Bar"),
    // Step 147: the widget face, and back (the same item).
    ("Pločica ili prozor", "Widget or window"),
    ("Zatvori", "Close"),
    // Step 228: iconify, as AmigaOS 4 and MorphOS do.
    ("Ikona na radnom stolu", "Iconify to the desk"),
    // Step 992: the Settings corner, the program's own settings in place.
    ("Podešavanja ovog programa", "Settings of this program"),
    // Step 769: pause the program (frosted) and go on, as FREEZE and THAW.
    ("Pauza ili nastavak", "Pause or go on"),
];
const CTX_W_ONE: i32 = 240;
/// Step 1412: the menu of a tile (0 none, 1 Clock, 2 Meter): what the
/// tile itself can do, each a Neo DOS command.
static CTX_TILE: AtomicU64 = AtomicU64::new(0);
const CLOCK_CTX: [((&str, &str), &str); 5] = [
    (("Sat sa kazaljkama", "Analogue clock"), "clock analog"),
    (("Sat sa ciframa", "Digital clock"), "clock digital"),
    (("Tajmer 5 minuta", "Timer 5 minutes"), "timer 5"),
    (("Štoperica", "Stopwatch"), "stopwatch start"),
    (("Kalendar meseca", "This month"), "cal"),
];
const METER_CTX: [((&str, &str), &str); 4] = [
    (("Domar: ko troši", "Caretaker: who uses it"), "caretaker"),
    (("Kazaljke", "Gauges"), "meter gauges on"),
    (("Brojevi", "Numbers"), "meter gauges off"),
    (("Struja procesora", "Processor power"), "energy"),
];
fn tile_ctx() -> &'static [((&'static str, &'static str), &'static str)] {
    match CTX_TILE.load(Ordering::Relaxed) {
        1 => &CLOCK_CTX,
        2 => &METER_CTX,
        _ => &[],
    }
}

/// The right-click menu's width: wider when it shows both languages.
fn ctx_w() -> i32 {
    if lang::get() == lang::BOTH {
        (CTX_W_ONE * 2).min(desk_w() - 8)
    } else {
        CTX_W_ONE
    }
}

/// The window the open menu belongs to (its `seq`), or None for the desk.
fn ctx_window() -> Option<u32> {
    CTX_WINDOW.load(Ordering::Relaxed).checked_sub(1).map(|s| s as u32)
}

fn ctx_len() -> usize {
    if !tile_ctx().is_empty() {
        tile_ctx().len()
    } else if ctx_window().is_some() {
        WINDOW_CTX.len()
    } else {
        DESK_CTX.len()
    }
}

/// Where the right-click menu is: at the pointer, kept on the desk and
/// above the Bar.
fn ctx_at() -> Rect {
    let h = ITEM_H * ctx_len() as i32 + 8;
    let x = CTX_X.load(Ordering::Relaxed).min(desk_w() - ctx_w() - 8).max(0);
    let y = CTX_Y.load(Ordering::Relaxed).min(desk_h() - 41 - h - 8).max(0);
    (x, y, ctx_w() + 4, h + 5)
}

/// Opens the right-click menu at `p`, for the desk or a window.
fn ctx_open((px, py): (i32, i32), window: Option<u32>) {
    CTX_X.store(px, Ordering::Relaxed);
    CTX_Y.store(py, Ordering::Relaxed);
    CTX_WINDOW.store(window.map_or(0, |s| s as u64 + 1), Ordering::Relaxed);
    CTX_TILE.store(0, Ordering::Relaxed);
    CTX_OPEN.store(true, Ordering::Relaxed);
}

/// The tile under `p` that has a menu of its own (Clock 1, Meter 2).
fn ctx_tile_at((px, py): (i32, i32)) -> u64 {
    for (i, t) in [(0, 1), (1, 2)] {
        if tile_at(i).is_some_and(|(x, y, w, h)| (x..x + w).contains(&px) && (y..y + h).contains(&py)) {
            return t;
        }
    }
    0
}

/// The right-click menu's item at a point.
fn ctx_item((px, py): (i32, i32)) -> Option<usize> {
    let (x, y, _, _) = ctx_at();
    let i = (py - y - 4).div_euclid(ITEM_H);
    ((x..x + ctx_w()).contains(&px) && py >= y + 4 && (i as usize) < ctx_len()).then_some(i as usize)
}

fn ctx_menu(s: &Screen) {
    if !CTX_OPEN.load(Ordering::Relaxed) {
        return;
    }
    let (x, y, _, h) = ctx_at();
    let (w, h) = (ctx_w(), h - 5);
    s.rect(x + 4, y + 5, w, h, mix(pal().wall_bottom, 0, 1, 2));
    let _round = Rounded::keep(s, (x, y, w, h));
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    for k in 0..ctx_len() {
        let iy = y + 4 + k as i32 * ITEM_H;
        if let Some((words, _)) = tile_ctx().get(k) {
            lang::draw(s, x + 12, iy + 5, *words, pal().ink, pal().muted);
        } else if ctx_window().is_some() {
            if k == WINDOW_CTX.len() - 2 {
                s.rect(x + 6, iy - 1, w - 12, 1, pal().line);
            }
            lang::draw(s, x + 12, iy + 5, WINDOW_CTX[k], pal().ink, pal().muted);
        } else {
            if DESK_CTX[k] == MBAR_ITEM {
                s.rect(x + 6, iy - 1, w - 12, 1, pal().line);
                let words = if mbar_on() {
                    ("Bez trake menija", "Menu bar off")
                } else {
                    ("Traka menija gore", "Menu bar at the top")
                };
                lang::draw(s, x + 12, iy + 5, words, pal().ink, pal().muted);
                continue;
            }
            let (sr, en) = MENU_ITEMS[DESK_CTX[k]];
            let word = menu_word(DESK_CTX[k], sr);
            lang::draw(s, x + 12, iy + 5, (word.as_str(), en), pal().ink, pal().muted);
        }
    }
}

// The Quick panel (step 991): a small button on the Bar left of the
// temperature, and Win+A; each row types `QUICK <item>` into Neo DOS,
// which keeps the setting and tells the desk. A click on the clock still
// says the date. Inspired by: the Puma Phone status tab (Sagem and Puma,
// 2010) and Android quick settings (Google, 2012).
/// Whether a menu is open: the on-screen keyboard steps aside for it.
fn menu_is_open() -> bool {
    MENU_OPEN.load(Ordering::Relaxed)
        || CTX_OPEN.load(Ordering::Relaxed)
        || QUICK_OPEN.load(Ordering::Relaxed)
        || MBAR_OPEN.load(Ordering::Relaxed) != 0
        || GOODBYE.load(Ordering::Relaxed) != 0
}
static QUICK_OPEN: AtomicBool = AtomicBool::new(false);
const QUICK_ITEMS: [((&str, &str), &str); 18] = [
    // Step 1500: large text and strong contrast in every program.
    (("Krupno, kontrastno", "Large and clear"), "easier toggle"),
    // Step 1508.
    (("Tastatura na ekranu", "On-screen keyboard"), "osk toggle"),
    (("Wi-Fi", "Wi-Fi"), "quick wifi"),
    (("Bluetooth", "Bluetooth"), "quick bluetooth"),
    (("Zvuk ili tišina", "Sound or mute"), "quick mute"),
    (("Ne uznemiravaj", "Do not disturb"), "quick dnd"),
    (("Sledeći izgled", "Next look"), "quick look"),
    (("Jezik", "Language"), "quick lang"),
    (("Ćirilica ili latinica", "Cyrillic or Latin"), "quick script"),
    (("Efekti", "Effects"), "quick effects"),
    (("Energija", "Energy"), "energy"),
    // Step 1225: sounds, motion and notifications in one switch.
    (("Tišina", "Quiet"), "quiet toggle"),
    // Step 1471: the last ambient sound on and off.
    (("Ambijentalni zvuk", "Ambient sound"), "ambient toggle"),
    // Step 1314: no camera, screen pictures or recordings.
    (("Privatnost", "Privacy"), "quick privacy"),
    // Step 1389: the sound output switch, its three places.
    (("Zvuk: HDMI", "Sound: HDMI"), "sound out hdmi"),
    (("Zvuk: zvučnici", "Sound: speakers"), "sound out line"),
    (("Zvuk: slušalice", "Sound: headphones"), "sound out front"),
    // Step 628: and to the wireless ones.
    (("Zvuk: Bluetooth", "Sound: Bluetooth"), "sound out bluetooth"),
];
fn quick_box_at() -> Rect {
    (desk_w() - 362, desk_h() - 32, 30, 24)
}
fn quick_w() -> i32 {
    if lang::get() == lang::BOTH {
        360
    } else {
        220
    }
}
fn quick_at() -> Rect {
    let h = 28 + ITEM_H * QUICK_ITEMS.len() as i32 + 8;
    (desk_w() - quick_w() - 12, desk_h() - 41 - h - 6, quick_w() + 4, h + 5)
}
fn quick_item((px, py): (i32, i32)) -> Option<usize> {
    let (x, y, w, _) = quick_at();
    let i = (py - y - 28).div_euclid(ITEM_H);
    ((x..x + w).contains(&px) && py >= y + 28 && (i as usize) < QUICK_ITEMS.len()).then_some(i as usize)
}
fn quick_menu(s: &Screen) {
    if !QUICK_OPEN.load(Ordering::Relaxed) {
        return;
    }
    let (x, y, w, h) = quick_at();
    let (w, h) = (w - 4, h - 5);
    s.rect(x + 4, y + 5, w, h, mix(pal().wall_bottom, 0, 1, 2));
    let _round = Rounded::keep(s, (x, y, w, h));
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    s.rect(x + 1, y + 1, w - 2, 22, pal().window);
    lang::draw(s, x + 10, y + 5, ("Brzi panel (Win+A)", "Quick panel (Win+A)"), pal().ink, pal().muted);
    for (k, (words, _)) in QUICK_ITEMS.iter().enumerate() {
        let iy = y + 28 + k as i32 * ITEM_H;
        if square_look() {
            s.rect(x + 10, iy + 6, 8, 8, pal().accent);
        } else {
            s.disc(x + 14, iy + 10, 4, pal().accent);
        }
        lang::draw(s, x + 26, iy + 5, *words, pal().ink, pal().muted);
    }
}
/// The Quick panel's button: three small sliders.
fn quick_button(s: &Screen) {
    let (x, y, w, h) = quick_box_at();
    let open = QUICK_OPEN.load(Ordering::Relaxed);
    soft_box(s, (x, y, w, h), if open { pal().accent } else { pal().page }, pal().line, BAR_R);
    let (ink, knob) = if open { (pal().page, pal().page) } else { (pal().ink, pal().accent) };
    for k in 0..3 {
        let ly = y + 6 + 6 * k;
        s.rect(x + 7, ly, w - 14, 1, ink);
        if square_look() {
            s.rect(x + 8 + 6 * ((k + 1) % 3), ly - 2, 4, 5, knob);
        } else {
            // Round knobs on the three small sliders (S-184).
            s.disc(x + 10 + 6 * ((k + 1) % 3), ly, 2, knob);
        }
    }
}

/// Types `parts` into Neo DOS, in front, on a fresh line (Ctrl+X first).
/// While Neo DOS is not open on the desk (owner, 2026-12-27) the line
/// goes in quietly instead (Ctrl+] first): Neo DOS stays where it is and
/// shows the answer in a message window of its own.
fn run_dos(desk: &mut Desk, parts: &[&str]) -> Option<Rect> {
    let quiet = desk.dos_quiet() && !parts.first().is_some_and(|p| needs_dos(p));
    let r = if quiet { None } else { desk.neodos().and_then(|i| desk.bring_back(i)) };
    let first = if quiet { QUIET_LINE } else { 0x18u8 };
    for b in core::iter::once(first).chain(parts.iter().flat_map(|p| p.bytes())).chain(core::iter::once(b'\r')) {
        let _ = neo_rt::type_to_console(FOCUS, b);
    }
    r
}

/// The byte that starts a quiet line (GS, Ctrl+]): Neo DOS runs it out of
/// sight and answers in a message window.
const QUIET_LINE: u8 = 0x1D;

/// Commands that ask questions in Neo DOS itself, so it comes forward for
/// them even when it is put away.
fn needs_dos(cmd: &str) -> bool {
    let c = cmd.trim_start();
    [
        "more",
        "edit",
        "lookmenu",
        "looks",
        "izgled",
        "wizard",
        "vodic",
        "vodič",
        "tester go",
        "tester kreni",
        "requeststring",
        "requestchoice",
        "ttp",
        "macro record",
        "makro record",
        "note ",
        "find all",
    ]
    .iter()
    .any(|w| c.len() >= w.len() && c.is_char_boundary(w.len()) && c[..w.len()].eq_ignore_ascii_case(w))
}

/// The front program window's name, for PREFS HERE (step 992).
fn front_name(desk: &Desk) -> lang::Txt {
    let mut t = lang::Txt::new();
    if let Some(w) = front(&desk.windows).and_then(|i| desk.windows[i]) {
        t.push(task_name(&w));
    }
    t
}

// The desk as three pages (step 993): Work · Favourites · Play, named in
// a strip at the top; a click on a name turns the page (DESKPAGE in Neo
// DOS keeps it). Each page tints the backdrop a little. Inspired by: the
// Puma Phone's Sport · Favourites · Lifestyle pages (2010).
static PAGES: AtomicU64 = AtomicU64::new(1);
static PAGE: AtomicU64 = AtomicU64::new(1);
const PAGE_NAMES: [(&str, &str); 3] = [("Rad", "Work"), ("Omiljeno", "Favourites"), ("Igra", "Play")];
fn pages_at() -> Rect {
    ((desk_w() - 330) / 2, desk_top() + 6, 330, 22)
}
fn page_hit((px, py): (i32, i32)) -> Option<usize> {
    if PAGES.load(Ordering::Relaxed) != 3 {
        return None;
    }
    let (x, y, w, h) = pages_at();
    ((x..x + w).contains(&px) && (y..y + h).contains(&py)).then(|| ((px - x) / (w / 3)).clamp(0, 2) as usize)
}
fn pages_strip(s: &Screen) {
    if PAGES.load(Ordering::Relaxed) != 3 {
        return;
    }
    let (x, y, w, h) = pages_at();
    let now = PAGE.load(Ordering::Relaxed) as usize;
    for (k, (sr, en)) in PAGE_NAMES.iter().enumerate() {
        let bx = x + k as i32 * (w / 3);
        let lit = k == now;
        s.rect(bx, y, w / 3 - 4, h, if lit { pal().accent } else { pal().page });
        s.frame(bx, y, w / 3 - 4, h, pal().line);
        let word = lang::pick_one(sr, en);
        s.text(bx + 10, y + 3, word.as_str(), 1, if lit { pal().page } else { pal().ink });
    }
}
/// The backdrop's tint for the page: Work cooler, Play warmer.
fn page_tint(c: u32) -> u32 {
    if PAGES.load(Ordering::Relaxed) != 3 {
        return c;
    }
    match PAGE.load(Ordering::Relaxed) {
        0 => mix(c, 0x2A4A7A, 1, 5),
        2 => mix(c, 0xC8641E, 1, 5),
        _ => c,
    }
}

// The Clock's flip counter and Meter's dial (step 996), the first
// analogue gadgets of Neo Kit. Inspired by: 1970s flip clocks, 1980s hi-fi
// VU meters, the Puma Phone stopwatch (2010).
static FACES: AtomicU64 = AtomicU64::new(0);
fn flip_clock() -> bool {
    FACES.load(Ordering::Relaxed) & 1 != 0
}
fn meter_dial() -> bool {
    FACES.load(Ordering::Relaxed) & 2 != 0
}
/// Two flip cards, HH and MM, with the hinge line across.
fn flip_face(s: &Screen, (h, m, sec): (i32, i32, i32)) {
    let (x, y) = (tx_at() + 12, ty_at() + 54);
    for (k, v) in [h, m].iter().enumerate() {
        let cx = x + k as i32 * 76;
        s.rect(cx, y, 68, 80, pal().ink);
        let d = two(*v);
        s.text(cx + 6, y + 16, core::str::from_utf8(&d).unwrap_or(""), 4, pal().page);
        s.rect(cx, y + 39, 68, 2, pal().tile);
    }
    // The seconds as a thin line under the cards.
    s.rect(x, y + 90, 144, 4, pal().page);
    s.rect(x, y + 90, 144 * sec / 60, 4, pal().amber);
}
/// A half dial with a needle for `value` of 100.
fn dial(s: &Screen, (cx, cy): (i32, i32), r: i32, value: u64) {
    for i in 0..=10 {
        let deg = 180 - i * 18;
        let (ox, oy) = (sin1000(deg + 90), sin1000(deg));
        let len = if i % 5 == 0 { 6 } else { 3 };
        s.line(
            cx + r * ox / 1000,
            cy - r * oy / 1000,
            cx + (r - len) * ox / 1000,
            cy - (r - len) * oy / 1000,
            1,
            pal().ink,
        );
    }
    let deg = 180 - (value.min(100) as i32 * 180 / 100);
    let (ox, oy) = (sin1000(deg + 90), sin1000(deg));
    let c = if value >= 80 { pal().amber } else { pal().accent };
    s.line(cx, cy, cx + (r - 4) * ox / 1000, cy - (r - 4) * oy / 1000, 2, c);
    s.disc(cx, cy, 2, pal().ink);
}

/// The Bar's window list: a button per window, in the order they opened,
/// from just right of the Neo menu. The front window's button is lit and a
/// minimized one's is grey. A click on a button brings its window to the
/// front (back from the Bar if it was minimized); a click on the lit one
/// minimizes it.
const TASK_X: i32 = 80;
const TASK_W: i32 = 96;
const TASK_STEP: i32 = TASK_W + 8;
fn task_y_at() -> i32 {
    desk_h() - 32
}
const TASK_H: i32 = 24;
/// The whole Bar, drawn again when windows open, close or change places.
fn bar_area_at() -> Rect {
    (0, desk_h() - 41, desk_w(), 41)
}

/// The windows' indices in the order they opened, and how many there are.
fn tasks(windows: &[Option<Window>]) -> ([usize; MAX_WINDOWS], usize) {
    let mut order = [0; MAX_WINDOWS];
    let mut n = 0;
    for (i, w) in windows.iter().enumerate() {
        let parked = DOS_PARKED.load(Ordering::Relaxed)
            && w.is_some_and(|w| w.hidden && w.content.is_some() && w.title.starts_with(b"Neo DOS"));
        if w.is_some() && !parked && n < MAX_WINDOWS {
            order[n] = i;
            n += 1;
        }
    }
    order[..n].sort_unstable_by_key(|&i| windows[i].map_or(0, |w| w.seq));
    (order, n)
}

/// The windows with a button on the Bar: the mini player stands for the
/// Sound Box's own (step 1347).
fn bar_tasks(windows: &[Option<Window>]) -> ([usize; MAX_WINDOWS], usize) {
    let (mut order, mut n) = tasks(windows);
    let its = mini::window(windows).filter(|_| mini::at().is_some());
    if let Some(k) = its.and_then(|i| order[..n].iter().position(|&o| o == i)) {
        order.copy_within(k + 1..n, k);
        n -= 1;
    }
    (order, n)
}

/// The last Pause was refused: the window belongs to Neo DOS itself.
static FREEZE_SAID_NO: AtomicBool = AtomicBool::new(false);

/// A paused window (step 769): its inside turns pale, as through frosted
/// glass, with a snowflake in the middle. Inspired by: MorphOS's Freeze
/// (MorphOS 2.x), the frosted look of paused apps in macOS (2020s).
fn frost(s: &Screen, (x, y, w, h): Rect) {
    let (cx0, cy0, cx1, cy1) = s.clip();
    let ice = 0x00E8_F4FC;
    for py in y.max(cy0)..(y + h).min(cy1) {
        for px in x.max(cx0)..(x + w).min(cx1) {
            s.put(px, py, mix(s.get(px, py), ice, 2, 3));
        }
    }
    snowflake(s, (x + w / 2, y + h / 2), (w.min(h) / 6).clamp(8, 40), 0x0046_82B4);
}

/// A six-armed snowflake of radius `r` around `(cx, cy)`, each arm with
/// two small branches.
fn snowflake(s: &Screen, (cx, cy): (i32, i32), r: i32, c: u32) {
    // The six directions, as (dx, dy) * 1000 (0, 60, 120 ... degrees).
    const DIRS: [(i32, i32); 6] = [(1000, 0), (500, 866), (-500, 866), (-1000, 0), (-500, -866), (500, -866)];
    let dot = |px: i32, py: i32| s.rect(px - 1, py - 1, 2, 2, c);
    for (k, &(dx, dy)) in DIRS.iter().enumerate() {
        for t in 0..=r {
            dot(cx + dx * t / 1000, cy + dy * t / 1000);
        }
        // Two branches two thirds out, along the neighbouring directions.
        let (bx, by) = (cx + dx * r * 2 / 3000, cy + dy * r * 2 / 3000);
        for side in [(k + 1) % 6, (k + 5) % 6] {
            let (ex, ey) = DIRS[side];
            for t in 0..=r / 3 {
                dot(bx + ex * t / 1000, by + ey * t / 1000);
            }
        }
    }
}

/// The window whose Bar button is at a point, if any.
fn task_at(windows: &[Option<Window>], (px, py): (i32, i32)) -> Option<usize> {
    let (order, n) = bar_tasks(windows);
    let k = (px - TASK_X).div_euclid(TASK_STEP);
    let inside =
        (task_y_at()..task_y_at() + TASK_H).contains(&py) && px >= TASK_X && (px - TASK_X) % TASK_STEP < TASK_W;
    (inside && (k as usize) < n).then(|| order[k as usize])
}

/// The front window: the last one shown, if any.
fn front(windows: &[Option<Window>]) -> Option<usize> {
    (0..windows.len()).rev().find(|&i| windows[i].is_some_and(|w| !w.hidden))
}

/// The name a window has on the Bar.
fn task_name(w: &Window) -> &str {
    match w.content {
        None => "Dobrodošli",
        Some(_) => title_words(&w.title),
    }
}

/// A window's title: a program sends eight letters, one name needs nine.
fn title_words(t: &[u8; 8]) -> &str {
    match t {
        b"Bluetoot" => "Bluetooth",
        _ => core::str::from_utf8(t).unwrap_or("?").trim_end_matches('\0'),
    }
}

/// The Bar, along the bottom, with the window list, the layout switch and
/// the time on it.
/// The see-through Bar and menu bar (step 430a, E17, first part): how
/// much of the desk shows through them, 0 (solid, the default) to 80 per
/// cent; `MENU SET TRANSLUCENT 50`, Prefs › Look. The desk behind is
/// softened by averaging eight pixels across, a light blur that costs
/// little. Off by default (the person turns it on, on any machine); the
/// Paper look keeps the bars solid. Inspired by: Windows Vista's Aero glass (2006), the translucent
/// menu bar of Mac OS X 10.5 (2007).
static BAR_SEE: AtomicU64 = AtomicU64::new(0);
/// Fills `(0, y, desk_w(), h)` with `c`, or with `c` over the softened
/// desk when the bars are see-through.
fn see_through(s: &Screen, y: i32, h: i32, c: u32) {
    let see = BAR_SEE.load(Ordering::Relaxed) as i32;
    let wall = WALL.load(Ordering::Relaxed);
    if see == 0 || wall.is_null() || PAPER_ON.load(Ordering::Relaxed) {
        s.rect(0, y, desk_w(), h, c);
        return;
    }
    let w = desk_w();
    for r in y.max(0)..(y + h).min(desk_h()) {
        // WALL holds desk_w() x desk_h() pixels; row r is inside it.
        let row = unsafe { core::slice::from_raw_parts(wall.add((r * w) as usize), w as usize) };
        let mut x = 0;
        while x < w {
            let end = (x + 8).min(w);
            let (mut rs, mut gs, mut bs) = (0u32, 0u32, 0u32);
            for p in &row[x as usize..end as usize] {
                rs += (p >> 16) & 0xFF;
                gs += (p >> 8) & 0xFF;
                bs += p & 0xFF;
            }
            let n = (end - x) as u32;
            let behind = ((rs / n) << 16) | ((gs / n) << 8) | (bs / n);
            s.rect(x, r, end - x, 1, mix(c, behind, see, 100));
            x = end;
        }
    }
}

fn bar(s: &Screen, (h, m, _): (i32, i32, i32), windows: &[Option<Window>]) {
    see_through(s, desk_h() - 40, 40, pal().bar);
    s.rect(0, desk_h() - 41, desk_w(), 1, pal().line);
    stripes(s, 0, desk_h() - 40, desk_w());
    // Dijana's head is the logo, then the name: together the Neo menu's
    // button, lit while the menu is open.
    if MENU_OPEN.load(Ordering::Relaxed) {
        s.rect(1, desk_h() - 38, 66, 36, pal().window);
    }
    savers::strip(s, desk_w(), desk_h() - 39);
    resident_head(s, (4, desk_h() - 31));
    if RESIDENT.load(Ordering::Relaxed) == 0 {
        roots::head_over(s, (4, desk_h() - 31));
    }
    s.text(36, desk_h() - 28, lang::pick_one("Neo", "Neo").as_str(), 1, pal().ink);
    s.rect(70, desk_h() - 32, 1, 24, pal().line);
    let (order, n) = bar_tasks(windows);
    let front = front(windows);
    for (k, &i) in order[..n].iter().enumerate() {
        let Some(w) = windows[i] else { continue };
        let x = TASK_X + k as i32 * TASK_STEP;
        let (fill, ink) = match (Some(i) == front, w.hidden) {
            (true, _) => (pal().accent, pal().page),
            (_, true) => (pal().window, pal().muted),
            _ => (pal().page, pal().ink),
        };
        soft_box(s, (x, task_y_at(), TASK_W, TASK_H), fill, pal().line, 6);
        if w.frozen {
            // Paused (step 769): a small snowflake at the button's right.
            snowflake(s, (x + TASK_W - 10, task_y_at() + TASK_H / 2), 5, 0x0046_82B4);
        }
        if w.content.is_none() {
            s.text(x + 8, task_y_at() + 4, lang::pick_one("Dobrodošli", "Welcome").as_str(), 1, ink);
        } else {
            // In Cyrillic too (Ja volim Srbiju, S-163: "Neo DOS" stayed Latin).
            let name =
                if lang::get() == lang::CYR { lang::cyr(task_name(&w)) } else { lang::pick_joined(task_name(&w)) };
            s.text(x + 8, task_y_at() + 4, name.as_str(), 1, ink);
        }
    }
    let twelve = HOURS12.load(Ordering::Relaxed);
    let hm = [two(if twelve { (h + 11) % 12 + 1 } else { h }), two(m)];
    let digits = [hm[0][0], hm[0][1], b':', hm[1][0], hm[1][1], if h < 12 { b'a' } else { b'p' }, b'm'];
    // The camera looks (step 741): a red dot with a light middle; over the
    // time when that is longer.
    if CAMERA_ON.load(Ordering::Relaxed) {
        let y = desk_h() - if twelve { 34 } else { 20 };
        s.disc(desk_w() - 8, y, 5, 0x00C0_3028);
        s.disc(desk_w() - 8, y, 2, 0x00FF_FFFF);
    }
    // 3:42pm, not 03:42pm.
    let shown = match (twelve, digits[0]) {
        (false, _) => &digits[..5],
        (true, b'0') => &digits[1..],
        _ => &digits[..],
    };
    let shown = core::str::from_utf8(shown).unwrap_or("");
    let wide = neo_gfx::text_width(shown, 1);
    // Where the 8x16 digits stood, in the middle of their room.
    let (x, room) = if twelve { (2 + shown.len() as i32 * 8, shown.len() as i32 * 8) } else { (56, 40) };
    s.text(desk_w() - x + (room - wide) / 2, desk_h() - 28, shown, 1, pal().ink);
    let (x, y, w, bh) = look_box_at();
    soft_box(s, (x, y, w, bh), pal().page, pal().line, BAR_R);
    for (k, c) in look_swatch(next_look()).iter().enumerate() {
        if square_look() {
            s.rect(x + 4 + 7 * k as i32, y + 5, 6, bh - 10, *c);
        } else {
            // Round dots of the next look's colours (S-184).
            s.disc(x + 7 + 7 * k as i32, y + bh / 2, 3, *c);
        }
    }
    if ice() {
        // RESET (step 149, Q12): a small square in the strip colour.
        let (x, y, w, bh) = reset_box_at();
        s.rect(x, y, w, bh, pal().window);
        s.frame(x, y, w, bh, pal().ink);
        s.rect(x + 9, y + 7, 10, 10, pal().line);
    }
    // The temperature by the clock (step 209), when the kernel can read it.
    let temp = caretaker::TEMP.load(Ordering::Relaxed);
    if temp > 0 {
        let (x, y, w, bh) = temp_box_at();
        let h = caretaker::heat(temp, caretaker::CRIT.load(Ordering::Relaxed));
        soft_box(s, (x, y, w, bh), pal().page, pal().line, BAR_R);
        let mut t = lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}", temp / 10));
        let end = s.text(x + 6, y + 4, t.as_str(), 1, heat_colour(h));
        degree(s, end + 1, y + 4, 1, heat_colour(h));
        s.text(end + 6, y + 4, "C", 1, heat_colour(h));
    }
    // The mini player (step 1347), then the Quick panel's button (991).
    mini::draw(s, windows);
    bluebar::draw(s);
    quick_button(s);
    // The language button (step 615): the desk's language in three letters
    // (in the menu bar when it is on).
    if !mbar_on() {
        draw_lang_box(s);
    }
    let (x, y, w, bh) = layout_box_at();
    let layout = LAYOUT.load(Ordering::Relaxed);
    let serbian = layout != 0;
    soft_box(s, (x, y, w, bh), if serbian { pal().accent } else { pal().page }, pal().line, BAR_R);
    // US, SR (Latin), СР (Cyrillic): both scripts alike.
    let name = ["US", "SR", "СР"][layout.min(2) as usize];
    s.text(x + 10, y + 4, name, 1, if serbian { pal().page } else { pal().ink });
}

fn draw_lang_box(s: &Screen) {
    let (x, y, w, bh) = lang_box_at();
    soft_box(s, (x, y, w, bh), pal().page, pal().line, BAR_R);
    s.text(x + (w - 24) / 2, y + (bh - 16) / 2, lang_short(lang::get()), 1, pal().ink);
}

/// Iconified windows so far (step 228), for the tests.
static ICONIFIED: AtomicU64 = AtomicU64::new(0);
/// An icon went away: the icons' column is drawn again.
static DIRTY_ICONS: AtomicBool = AtomicBool::new(false);
const ICON_CELL: i32 = 84;
/// With room for a name in as many lines as are allowed (step 1685).
fn icon_cell() -> i32 {
    ICON_CELL + (label_lines() as i32 - 1) * LABEL_LINE
}
/// The iconified windows in the order of their icons (by when they opened).
fn icon_order(windows: &[Option<Window>]) -> [Option<usize>; MAX_WINDOWS] {
    let mut out = [None; MAX_WINDOWS];
    let mut n = 0;
    let mut seqs: [(u32, usize); MAX_WINDOWS] = [(u32::MAX, 0); MAX_WINDOWS];
    for (i, w) in windows.iter().enumerate() {
        if let Some(w) = w.filter(|w| w.icon) {
            seqs[n] = (w.seq, i);
            n += 1;
        }
    }
    seqs[..n].sort_unstable();
    for (k, (_, i)) in seqs[..n].iter().enumerate() {
        out[k] = Some(*i);
    }
    out
}
/// Icon `k`'s place: a column on the desk's left, under the menu bar.
fn icon_at(k: usize) -> Rect {
    (10, desk_top() + 12 + things_h() + icon_cell() * k as i32, 72, icon_cell() - 6)
}
/// The column all icons can take.
fn icons_area() -> Rect {
    (0, desk_top(), 92.max(desk_icon_size() + 28), desk_h() - desk_top() - 40)
}

/// The disks and the Bin on the desk (step 1411, first part): DH0:, RAM:
/// and the Bin (*Kanta*) in a row above the Bar's right end, as the disk
/// icons of the Workbench and the Mac's Trash; a double click opens the
/// disk's drawer or the Bin's list in Neo DOS. `DESK ICONS ON|OFF`,
/// Prefs › Look. Inspired by: Amiga Workbench disk icons (Commodore,
/// 1985), the Mac Trash (Apple, 1984).
static DESK_ICONS_ON: AtomicBool = AtomicBool::new(true);
/// The things on the desk: the name (Serbian, English) and the command a
/// double click runs.
const DESK_THINGS: [(Pair, &str); 3] =
    [(("DH0:", "DH0:"), "drawer DH0: go"), (("RAM:", "RAM:"), "drawer RAM: go"), (("Kanta", "Bin"), "bin")];
/// The volumes that come and go (S-184: "I have no USB flash icon", "when
/// will I see the Windows disks as icons", "I also need my DATA disk"):
/// USB0:, USB1: (sticks), DH1: (Windows) and DH2: (a DATA disk), shown
/// under DH0: while mounted, with the partition's own name under the icon
/// when it has one (DATA, Windows), the system name otherwise, as the
/// Workbench shows volume names. Their icon numbers in the base set and the
/// command a double click runs.
const VOL_THINGS: [(&str, &str, usize); 4] = [
    ("USB0:", "drawer USB0: go", 8),
    ("USB1:", "drawer USB1: go", 8),
    ("DH1:", "drawer DH1: go", 34),
    ("DH2:", "drawer DH2: go", 34),
];
/// Bit k: VOL_THINGS k is mounted (from HW 58, every two seconds).
static VOL_ON: AtomicU64 = AtomicU64::new(0);
/// The partitions' own names (up to 11 bytes), "" for none.
static mut VOL_LABEL: [([u8; 12], usize); 4] = [([0; 12], 0); 4];
/// Asks the kernel which volumes are there; true if the icons changed.
fn poll_volumes() -> bool {
    let mut buf = [0u8; 512];
    let Ok(n) = neo_rt::hardware(FOCUS, neo_rt::HW_VOLUMES, &mut buf) else { return false };
    let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
    let mut on = 0u64;
    let mut labels = [([0u8; 12], 0usize); 4];
    for l in text.lines() {
        let name = l.split(' ').next().unwrap_or("");
        let Some(k) = VOL_THINGS.iter().position(|v| v.0.trim_end_matches(':') == name) else { continue };
        on |= 1 << k;
        // `USB0 FAT32 "LABEL" ro`: the words between the quotes.
        if let Some((_, rest)) = l.split_once('"') {
            let label = rest.split('"').next().unwrap_or("").trim();
            // Whole letters only, at most 11 bytes.
            let mut end = 0;
            for (i, c) in label.char_indices() {
                if i + c.len_utf8() > 11 {
                    break;
                }
                end = i + c.len_utf8();
            }
            labels[k].0[..end].copy_from_slice(&label.as_bytes()[..end]);
            labels[k].1 = end;
        }
    }
    // Only the display service's one thread writes and reads them.
    let old = unsafe { *core::ptr::addr_of!(VOL_LABEL) };
    let changed = VOL_ON.swap(on, Ordering::Relaxed) != on || old != labels;
    unsafe { *core::ptr::addr_of_mut!(VOL_LABEL) = labels };
    changed
}
/// How many things are on the desk now: the three, then the volumes there.
fn things_n() -> usize {
    DESK_THINGS.len() + VOL_ON.load(Ordering::Relaxed).count_ones() as usize
}
/// Thing `k` past the three: its place in VOL_THINGS.
fn thing_vol(k: usize) -> Option<usize> {
    let on = VOL_ON.load(Ordering::Relaxed);
    (0..VOL_THINGS.len()).filter(|v| on >> v & 1 == 1).nth(k.checked_sub(DESK_THINGS.len())?)
}
/// The command a double click on thing `k` runs.
fn thing_cmd(k: usize) -> &'static str {
    match thing_vol(k) {
        Some(v) => VOL_THINGS[v].1,
        None => DESK_THINGS.get(k).map_or("", |t| t.1),
    }
}
/// Thing `k`'s place: the top of the desk's left column, as the disks on
/// the Workbench; iconified windows (step 228) come under them.
fn thing_at(k: usize) -> Rect {
    let w = 72.max(desk_icon_size() + 8);
    (10, desk_top() + 12 + thing_cell() * k as i32, w, thing_cell() - 8)
}
/// A thing's cell: 76 for 48 px icons, more for bigger (ICONS SIZE) and
/// for a name in more lines (step 1685).
fn thing_cell() -> i32 {
    let w = 72.max(desk_icon_size() + 8) + 4;
    let lines = (0..things_n()).map(|k| lines_of(thing_name(k).as_str(), w)).max().unwrap_or(1);
    76.max(desk_icon_size() + 28) + (lines - 1) * LABEL_LINE
}
/// What is written under thing `k`.
fn thing_name(k: usize) -> lang::Txt {
    match thing_vol(k) {
        Some(v) => {
            // The partition's own name, else the system name.
            let (b, len) = unsafe { (*core::ptr::addr_of!(VOL_LABEL))[v] };
            let mut t = lang::Txt::new();
            t.push(match core::str::from_utf8(&b[..len]) {
                Ok(l) if !l.is_empty() => l,
                _ => VOL_THINGS[v].0,
            });
            t
        }
        None => {
            let ((sr, en), _) = DESK_THINGS[k.min(DESK_THINGS.len() - 1)];
            lang::pick_one(sr, en)
        }
    }
}
/// How far down the iconified windows start (the things above them).
fn things_h() -> i32 {
    if DESK_ICONS_ON.load(Ordering::Relaxed) {
        thing_cell() * things_n() as i32
    } else {
        0
    }
}
fn things_area() -> Rect {
    (0, desk_top(), 92.max(desk_icon_size() + 28), 12 + thing_cell() * things_n() as i32)
}
/// The thing under the point, if the things are on the desk.
fn thing_hit((px, py): (i32, i32)) -> Option<usize> {
    if !DESK_ICONS_ON.load(Ordering::Relaxed) {
        return None;
    }
    (0..things_n()).find(|&k| {
        let (x, y, w, h) = thing_at(k);
        (x..x + w).contains(&px) && (y..y + h).contains(&py)
    })
}
/// The icon set (step 1437): 0 follows the look, k + 1 is set k
/// (`ICONS SET`, ENVARC:iconset, sent by Neo DOS as LOOK_FX 13).
static ICON_SET: AtomicU64 = AtomicU64::new(0);
/// My set from the icon editor (step 1438): colours and base set sent by
/// Neo DOS as LOOK_FX 14 and 15; used when ICON_SET is 100.
static mut MINE_SET: neo_gfx::icons::LookSet = neo_gfx::icons::LookSet {
    word: "mine",
    sr: "Moj set",
    en: "My set",
    style: neo_gfx::icons::Style::Gradient,
    palette: neo_gfx::icons::PALETTE,
};
fn icon_set() -> &'static neo_gfx::icons::LookSet {
    set_by_code(ICON_SET.load(Ordering::Relaxed))
}
fn set_by_code(code: u64) -> &'static neo_gfx::icons::LookSet {
    match code {
        0 => neo_gfx::icons::set_for_look(LOOK.load(Ordering::Relaxed)),
        // Only the display service's one thread writes it.
        100 => unsafe { &*core::ptr::addr_of!(MINE_SET) },
        k => neo_gfx::icons::LOOK_SETS.get(k as usize - 1).unwrap_or(&neo_gfx::icons::LOOK_SETS[0]),
    }
}
/// Round 86: a group's set (`ICONS MIX`, LOOK_FX 16) and an icon's own
/// set (`ICONS TAKE`, LOOK_FX 18), as set codes (0 none); the size of the
/// desk's icons (`ICONS SIZE`, LOOK_FX 17).
static ICON_MIX: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static ICON_PICK: [AtomicU64; neo_gfx::icons::SET.len()] = [const { AtomicU64::new(0) }; neo_gfx::icons::SET.len()];
static DESK_ICON_SIZE: AtomicU64 = AtomicU64::new(48);
/// The set icon `k` is drawn in: taken, else its group's, else the set.
fn icon_set_for(k: usize) -> &'static neo_gfx::icons::LookSet {
    let pick = ICON_PICK.get(k).map_or(0, |p| p.load(Ordering::Relaxed));
    let mix = ICON_MIX[neo_gfx::icons::group_of(k)].load(Ordering::Relaxed);
    match (pick, mix) {
        (0, 0) => icon_set(),
        (0, m) => set_by_code(m),
        (p, _) => set_by_code(p),
    }
}
fn desk_icon_size() -> i32 {
    (DESK_ICON_SIZE.load(Ordering::Relaxed) as i32).clamp(16, neo_gfx::icons::MAX_SIZE)
}
fn draw_desk_things(s: &Screen, lit: Option<usize>) {
    if !DESK_ICONS_ON.load(Ordering::Relaxed) {
        return;
    }
    for k in 0..things_n() {
        let (x, y, w, _) = thing_at(k);
        let size = desk_icon_size();
        let (bx, by) = (x + (w - size) / 2, y + 4);
        let on = lit == Some(k);
        // Step 1436: the base set's Disk, RAM: and Bin, in the look's own
        // set (step 1437); round 86: the look's own drawing of it, the
        // set taken or mixed for it, and the size from ICONS SIZE.
        const MAX: usize = neo_gfx::icons::MAX_SIZE as usize;
        static mut BUF: [u32; MAX * MAX] = [0; MAX * MAX];
        // Only the display service's one thread draws.
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
        let n = match thing_vol(k) {
            Some(v) => VOL_THINGS[v].2,
            None => [0, 10, 6][k],
        };
        let set = icon_set_for(n);
        neo_gfx::icons::render_set(neo_gfx::icons::icon_in(set, n), size, set, buf);
        neo_gfx::icons::draw(s, bx, by, size, buf, on.then_some(pal().accent));
        icon_label(s, (x + w / 2, by + size + 2), w + 4, thing_name(k).as_str(), on);
    }
}

/// The iconified windows as icons (step 228): a small copy of the window's
/// own picture (the thumbnail as its icon, step 226's idea), its name under
/// it; the one clicked last is lit.
fn draw_icons(s: &Screen, windows: &[Option<Window>], lit: Option<u32>) {
    for (k, i) in icon_order(windows).iter().enumerate() {
        let Some(w) = i.and_then(|i| windows[i]) else { break };
        let (x, y, iw, _) = icon_at(k);
        let (bx, by, side) = (x + (iw - 52) / 2, y, 52);
        let on = lit == Some(w.seq);
        s.rect(bx, by, side, side, pal().page);
        s.frame(bx, by, side, side, if on { pal().accent } else { pal().line });
        let (ww, wh) = w.size();
        if !w.pic.is_null() && ww > 0 && wh > 0 {
            // Nearest pixel from the window's picture, 48 x 48 at most.
            let scale = ww.max(wh) as i64;
            let (tw, th) = ((ww as i64 * 48 / scale) as i32, (wh as i64 * 48 / scale) as i32);
            let (ox, oy) = (bx + 2 + (48 - tw) / 2, by + 2 + (48 - th) / 2);
            for ty in 0..th {
                for tx in 0..tw {
                    let sx = (tx as i64 * scale / 48) as i32;
                    let sy = (ty as i64 * scale / 48) as i32;
                    // Safe: the picture holds ww x wh pixels.
                    let c = unsafe { *w.pic.add((sy * ww + sx) as usize) };
                    s.rect(ox + tx, oy + ty, 1, 1, c);
                }
            }
        }
        icon_label(s, (x + iw / 2, by + side + 4), iw + 8, task_name(&w), on);
    }
}

/// The close box: a square with an X at the right end of a title bar, and
/// the square around it that takes the click.
fn close_dot(w: i32) -> (i32, i32) {
    // First Desk: the close box at the left end, as on the classic desks.
    if first_desk() {
        return (16, 14);
    }
    (w - 16, 14)
}
/// The minimize box: a square with a bar at its bottom, left of the close
/// box (as on the Amiga and the classic Mac); the window goes to its button
/// on the Bar.
fn min_dot(w: i32) -> (i32, i32) {
    (w - 64, 14)
}

/// Whether a point is on the box around `dot` of a window at `at`.
fn on_dot((x, y): (i32, i32), dot: (i32, i32), (px, py): (i32, i32)) -> bool {
    let (dx, dy) = (px - x - dot.0, py - y - dot.1);
    dx.abs() <= 7 && dy.abs() <= 7
}

/// A window's frame and title bar (the shadow is drawn under it by
/// `Window::draw`).
fn frame(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32), title: &str) {
    // "Obilazak · First steps": in one language only the one (step 372).
    let title = lang::pick_joined(title);
    let title = title.as_str();
    s.rect(x, y, w, wh, pal().window);
    // ICE: a coloured border of its own width, square corners.
    for k in 0..pal().border {
        s.frame(x + k, y + k, w - 2 * k, wh - 2 * k, pal().line);
    }
    bevel(s, (x + pal().border, y + pal().border), (w - 2 * pal().border, wh - 2 * pal().border));
    if pal().title != pal().window || pal().title2.is_some() {
        // Grey Office: the navy title bar, inside the edges; Ambient,
        // AmigaOS 4 and Grey Office 2000 fade it from left to right.
        let b = pal().border + if pal().bevel { 2 } else { 0 };
        match pal().title2 {
            Some(to) => {
                let tw = (w - 2 * b).max(1);
                for k in 0..tw {
                    s.rect(x + b + k, y + b, 1, TITLE_H - b, mix(pal().title, to, k, tw));
                }
            }
            None => s.rect(x + b, y + b, w - 2 * b, TITLE_H - b, pal().title),
        }
    }
    if LOOK.load(Ordering::Relaxed) == 5 {
        // Clear Grey (step 319): the Clearlooks title bar, light at the top
        // and a shade darker below, with the soft green-grey line of its
        // selection under it. Inspired by: Clearlooks (GNOME 2, 2005).
        for r in 1..TITLE_H {
            s.rect(x + 1, y + r, w - 2, 1, mix(0xF4F3F1, 0xCFCCC6, r, TITLE_H));
        }
        s.rect(x + 1, y + TITLE_H - 2, w - 2, 2, 0x8FA889);
    }
    if pal().glass != 0 {
        // Glass and Frost (steps 317, 321): the desk shows through the
        // title bar, tinted light or dark; a light sheen on the top half.
        // With GLASS SOLID (reduced transparency) one steady tint.
        let b = pal().border;
        let solid = GLASS_SOLID.load(Ordering::Relaxed);
        let (tint, k) = if pal().glass == 1 { (0xFFFFFF, 2) } else { (0x101820, 2) };
        for r in 0..TITLE_H - b {
            let behind = if solid { pal().title } else { wall_at(y + b + r) };
            let mut c = mix(behind, tint, k, 3);
            if r < (TITLE_H - b) / 2 {
                c = mix(c, 0xFFFFFF, 1, 5);
            }
            s.rect(x + b, y + b + r, w - 2 * b, 1, c);
        }
    }
    if candy() {
        // Candy (step 1408): a gel title bar, shine above, rose below.
        let b = pal().border;
        for r in 0..TITLE_H - b {
            s.rect(x + b, y + b + r, w - 2 * b, 1, gel(pal().title, r, TITLE_H - b));
        }
    }
    if pal().title_pattern {
        // GEM (step 322, A2): the title bar dotted, the name on white.
        for r in (3..TITLE_H - 3).step_by(2) {
            for c in (4 + (r / 2) % 2 * 1..w - 4).step_by(2) {
                s.put(x + c, y + r, pal().ink);
            }
        }
        let n = neo_gfx::text_width(title, 1);
        s.rect(x + 6, y + 4, n + 8, TITLE_H - 8, pal().page);
    }
    if pal().rulers {
        // Press Desk (step 324): a ruler under the title, one mark a
        // millimetre (4 pixels at 100 %), longer at 5 and 10.
        let ry = y + TITLE_H - 7;
        s.rect(x + 2, ry, w - 4, 6, 0xF4F4F4);
        let mut k = 0;
        while 4 * k < w - 8 {
            let len = if k % 10 == 0 {
                6
            } else if k % 5 == 0 {
                4
            } else {
                2
            };
            s.rect(x + 4 + 4 * k, ry + 6 - len, 1, len, pal().muted);
            k += 1;
        }
    }
    if pal().title_lines {
        // GEOS: thin black lines across the title bar, the name on a white
        // gap (drawn below).
        for k in 0..4 {
            s.rect(x + 4, y + 5 + 3 * k, w - 8, 1, pal().ink);
        }
        let n = neo_gfx::text_width(title, 1);
        s.rect(x + 6, y + 3, n + 8, TITLE_H - 6, pal().page);
    }
    if first_desk() {
        // First Desk (step 1012): seven thin black stripes across the title
        // bar, the name on a white gap in the middle, a white gap round
        // the close box on the left and round the boxes on the right.
        for k in 0..7 {
            s.rect(x + 3, y + 4 + 3 * k, w - 6, 1, pal().ink);
        }
        let n = neo_gfx::text_width(title, 1);
        let tx = x + (w - n) / 2;
        s.rect(tx - 6, y + 2, n + 12, TITLE_H - 4, pal().page);
        s.rect(x + 6, y + 2, 20, TITLE_H - 4, pal().page);
        s.rect(x + min_dot(w).0 - 10, y + 2, w - min_dot(w).0 + 4, TITLE_H - 4, pal().page);
    }
    if LOOK.load(Ordering::Relaxed) == SPECTRUM_LOOK {
        // The ZX Spectrum 128's four stripes at the right of the title.
        for (k, c) in [0xD70000, 0xD7D700, 0x00D700, 0x00D7D7].iter().enumerate() {
            let sx = x + w - 120 + 9 * k as i32;
            for r in 0..TITLE_H - 4 {
                s.rect(sx + (TITLE_H - 4 - r) / 2, y + 2 + r, 8, 1, *c);
            }
        }
    }
    // Copper title bars (E34, Custom).
    effects::copper(s, (x + 1, y + 1, w - 2, TITLE_H - 1));
    s.rect(x + 1, y + TITLE_H, w - 2, 1, pal().line);
    stripes(s, x + 2, y + TITLE_H - 3, w - 4);
    if ice() {
        ql_gadgets(s, (x, y), (w, wh));
        s.text(x + 30, y + 6, title, 1, pal().ink);
        return;
    }
    if kidsoft() {
        // Kids Soft (step 1410): big round buttons, each with a plain
        // sign in white: a minus, a square, a cross.
        let (cx, cy) = close_dot(w);
        s.disc(x + cx, y + cy, 8, 0xFF6B6B);
        s.line(x + cx - 3, y + cy - 3, x + cx + 3, y + cy + 3, 2, 0xFFFFFF);
        s.line(x + cx - 3, y + cy + 3, x + cx + 3, y + cy - 3, 2, 0xFFFFFF);
        let (mx, my) = min_dot(w);
        s.disc(x + mx, y + my, 8, 0x4DABF7);
        s.rect(x + mx - 4, y + my - 1, 9, 3, 0xFFFFFF);
        let (zx, zy) = zoom_dot(w);
        s.disc(x + zx, y + zy, 8, 0x51CF66);
        s.frame(x + zx - 4, y + zy - 4, 9, 9, 0xFFFFFF);
        s.frame(x + zx - 3, y + zy - 3, 7, 7, 0xFFFFFF);
        s.text(x + 12, y + 6, title, 1, pal().title_ink);
        if savers::TRUST.load(Ordering::Relaxed) {
            let b = pal().border;
            let kind = FRAME_TRUST.swap(0, Ordering::Relaxed);
            s.rect(x + b, y + b, 4, TITLE_H - b, savers::trust_colour(kind));
        }
        return;
    }
    if neon() {
        // Night Neon (step 1409): the window outlined in its neon colour
        // with a dim glow inside, the name and three neon rings.
        let c = neon_of(title);
        s.frame(x, y, w, wh, c);
        s.frame(x + 1, y + 1, w - 2, wh - 2, mix(pal().window, c, 1, 3));
        s.rect(x + 2, y + TITLE_H, w - 4, 1, mix(pal().window, c, 1, 2));
        let (cx, cy) = close_dot(w);
        s.ring(x + cx, y + cy, 6, NEON_COLOURS[0]);
        s.line(x + cx - 2, y + cy - 2, x + cx + 2, y + cy + 2, 1, NEON_COLOURS[0]);
        s.line(x + cx - 2, y + cy + 2, x + cx + 2, y + cy - 2, 1, NEON_COLOURS[0]);
        let (mx, my) = min_dot(w);
        s.ring(x + mx, y + my, 6, NEON_COLOURS[1]);
        s.rect(x + mx - 2, y + my + 1, 5, 1, NEON_COLOURS[1]);
        let (zx, zy) = zoom_dot(w);
        s.ring(x + zx, y + zy, 6, NEON_COLOURS[3]);
        s.frame(x + zx - 2, y + zy - 2, 5, 5, NEON_COLOURS[3]);
        s.text(x + 10, y + 6, title, 1, c);
        if savers::TRUST.load(Ordering::Relaxed) {
            let b = pal().border;
            let kind = FRAME_TRUST.swap(0, Ordering::Relaxed);
            s.rect(x + b, y + b, 4, TITLE_H - b, savers::trust_colour(kind));
        }
        return;
    }
    if candy() {
        // Round gel title buttons: rose closes, pistachio minimizes, honey
        // makes it as big as it gets.
        let (cx, cy) = close_dot(w);
        gel_ball(s, (x + cx, y + cy), 0xE04A7A);
        let (mx, my) = min_dot(w);
        gel_ball(s, (x + mx, y + my), 0x8CC474);
        let (zx, zy) = zoom_dot(w);
        gel_ball(s, (x + zx, y + zy), 0xF0B44C);
        s.text(x + 10, y + 6, title, 1, pal().title_ink);
        if savers::TRUST.load(Ordering::Relaxed) {
            let b = pal().border;
            let kind = FRAME_TRUST.swap(0, Ordering::Relaxed);
            s.rect(x + b, y + b, 4, TITLE_H - b, savers::trust_colour(kind));
        }
        return;
    }
    let (cx, cy) = close_dot(w);
    s.rect(x + cx - 6, y + cy - 6, 13, 13, pal().page);
    s.frame(x + cx - 6, y + cy - 6, 13, 13, pal().line);
    s.line(x + cx - 3, y + cy - 3, x + cx + 3, y + cy + 3, 2, pal().amber);
    s.line(x + cx - 3, y + cy + 3, x + cx + 3, y + cy - 3, 2, pal().amber);
    let (mx, my) = min_dot(w);
    s.rect(x + mx - 6, y + my - 6, 13, 13, pal().page);
    s.frame(x + mx - 6, y + my - 6, 13, 13, pal().line);
    s.rect(x + mx - 4, y + my + 2, 9, 3, pal().line);
    max_box(s, (x + zoom_dot(w).0, y + zoom_dot(w).1));
    if first_desk() {
        // The name in the middle of the stripes.
        let n = neo_gfx::text_width(title, 1);
        s.text(x + (w - n) / 2, y + 6, title, 1, pal().title_ink);
    } else {
        s.text(x + 10, y + 6, title, 1, pal().title_ink);
    }
    // Trust colours (step 359): whose window it is, as a stripe on the
    // left of the title bar.
    if savers::TRUST.load(Ordering::Relaxed) {
        let b = pal().border;
        let kind = FRAME_TRUST.swap(0, Ordering::Relaxed);
        s.rect(x + b, y + b, 4, TITLE_H - b, savers::trust_colour(kind));
    }
}

/// Whose the next frame is (step 359): 0 the system's own windows, 1 a
/// program's, 2 from outside (the Linux box); set just before `frame`.
static FRAME_TRUST: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);

/// Grey Office's raised 3D edge (step 145): white on the top and left,
/// grey on the bottom and right, two pixels, as NT 4.0's windows.
fn bevel(s: &Screen, (x, y): (i32, i32), (w, h): (i32, i32)) {
    if !pal().bevel {
        return;
    }
    s.rect(x, y, w, 1, 0xFFFFFF);
    s.rect(x, y, 1, h, 0xFFFFFF);
    s.rect(x + 1, y + 1, w - 2, 1, 0xDFDFDF);
    s.rect(x + 1, y + 1, 1, h - 2, 0xDFDFDF);
    s.rect(x, y + h - 1, w, 1, 0x404040);
    s.rect(x + w - 1, y, 1, h, 0x404040);
    s.rect(x + 1, y + h - 2, w - 2, 1, 0x808080);
    s.rect(x + w - 2, y + 1, 1, h - 2, 0x808080);
}

/// The window gadgets drawn QL-style in the ICE looks (step 149, Q5):
/// square, flat, in the paper and border colours. **Move** (four arrows)
/// at the left of the strip, where dragging the title moves the window;
/// at the right **Esc** (a cross on a solid square: close), **Sleep** (zZ:
/// to the Bar, Neo's iconify) and the maximize box; **Resize** is the corner
/// mark at the bottom right, where the corner is dragged. The same places
/// and clicks as in every look, only drawn the QL way.
/// Inspired by: the Move, Resize, Sleep and Esc items of the QJump Pointer
/// Environment (Sinclair QL, 1986).
fn ql_gadgets(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    let (ink, paper, border) = (pal().ink, pal().page, pal().line);
    // Move: a cross of four arrows.
    let (gx, gy) = (x + 14, y + 14);
    s.rect(gx - 6, gy - 6, 13, 13, paper);
    s.frame(gx - 6, gy - 6, 13, 13, ink);
    s.rect(gx - 4, gy, 9, 1, ink);
    s.rect(gx, gy - 4, 1, 9, ink);
    for (dx, dy) in [(-3, 0), (3, 0), (0, -3), (0, 3)] {
        // A small head at each end, across the arrow.
        if dx != 0 {
            s.rect(gx + dx, gy - 1, 1, 3, ink);
        } else {
            s.rect(gx - 1, gy + dy, 3, 1, ink);
        }
    }
    // Esc: a paper cross on a solid border-coloured square.
    let (cx, cy) = close_dot(w);
    s.rect(x + cx - 6, y + cy - 6, 13, 13, border);
    s.frame(x + cx - 6, y + cy - 6, 13, 13, ink);
    s.line(x + cx - 3, y + cy - 3, x + cx + 3, y + cy + 3, 2, paper);
    s.line(x + cx - 3, y + cy + 3, x + cx + 3, y + cy - 3, 2, paper);
    // Sleep: a small z and a bigger Z.
    let (mx, my) = (x + min_dot(w).0, y + min_dot(w).1);
    s.rect(mx - 6, my - 6, 13, 13, paper);
    s.frame(mx - 6, my - 6, 13, 13, ink);
    s.rect(mx - 4, my - 1, 4, 1, ink);
    s.line(mx - 1, my - 1, mx - 4, my + 2, 1, ink);
    s.rect(mx - 4, my + 2, 4, 1, ink);
    s.rect(mx, my - 4, 5, 1, ink);
    s.line(mx + 4, my - 4, mx, my + 4, 1, ink);
    s.rect(mx, my + 4, 5, 1, ink);
    max_box(s, (x + zoom_dot(w).0, y + zoom_dot(w).1));
    // Resize: the corner mark, three steps.
    let (rx, ry) = (x + w - 4 - pal().border, y + wh - 4 - pal().border);
    for k in 0..3 {
        s.line(rx - 4 - 3 * k, ry, rx, ry - 4 - 3 * k, 1, border);
    }
}

/// The maximize box, between minimize and close (the owner's S-162
/// report, 11 December 2026: minimize, maximize, close, as on Windows and
/// most desktops): the window fills the desk, a second click puts it back.
/// A screen of its own (step 128) is Win+F.
fn zoom_dot(w: i32) -> (i32, i32) {
    (w - 40, 14)
}
/// A square with a thick top edge: a window as big as it gets.
fn max_box(s: &Screen, (cx, cy): (i32, i32)) {
    s.rect(cx - 6, cy - 6, 13, 13, pal().page);
    s.frame(cx - 6, cy - 6, 13, 13, pal().line);
    s.frame(cx - 4, cy - 4, 9, 8, pal().line);
    s.rect(cx - 4, cy - 4, 9, 2, pal().line);
}
/// The Amiga-style screen box, on a screen's own title bar.
fn screen_box(s: &Screen, (cx, cy): (i32, i32)) {
    s.rect(cx - 6, cy - 6, 13, 13, pal().page);
    s.frame(cx - 6, cy - 6, 13, 13, pal().line);
    s.frame(cx - 4, cy - 4, 6, 5, pal().line);
}

/// The depth box at the right end of a screen's title bar: two
/// overlapping squares, as on the Amiga. A click sends the screen behind
/// the desk (Win+M brings it back, so does its button on the Bar).
fn depth_box(s: &Screen, (cx, cy): (i32, i32)) {
    s.rect(cx - 6, cy - 6, 13, 13, pal().page);
    s.frame(cx - 6, cy - 6, 13, 13, pal().line);
    s.frame(cx - 4, cy - 4, 6, 6, pal().line);
    s.rect(cx - 1, cy - 1, 6, 6, pal().line);
}

/// *Neo SysInfo* (step 422): the machine as the kernel tells it, then
/// BENCH's mark as bars beside the reference machines, all in Pi 5 units
/// (this PC in the accent colour), as SysInfo set an Amiga beside an
/// A600, A1200 and A4000. Follows the look's palette.
/// Shows one page in the Welcome window, in front: 1 Rečnik, 2 looks,
/// 3 Neo Kit.
fn show_page(desk: &mut Desk, page: u8) -> Option<Rect> {
    HELP_PAGE.store(false, Ordering::Relaxed);
    ABOUT_PAGE.store(false, Ordering::Relaxed);
    SYSINFO_PAGE.store(false, Ordering::Relaxed);
    TOUR_PAGE.store(0, Ordering::Relaxed);
    RECNIK_PAGE.store(page == 1, Ordering::Relaxed);
    LOOKS_PAGE.store(page == 2, Ordering::Relaxed);
    KIT_PAGE.store(page == 3, Ordering::Relaxed);
    REAPER_PAGE.store(page == 4, Ordering::Relaxed);
    EXTRA_PAGE.store(0, Ordering::Relaxed);
    MORE_PAGE.store(0, Ordering::Relaxed);
    caretaker::PAGE.store(0, Ordering::Relaxed);
    desk.welcome()
}

/// The Caretaker in the Welcome window (steps 207 to 209): 1 tasks,
/// 2 temperature.
fn show_caretaker(desk: &mut Desk, tab: u64) -> Option<Rect> {
    show_page(desk, 0);
    caretaker::PAGE.store(tab, Ordering::Relaxed);
    desk.welcome()
}

/// Shows one of the extra pages (EXTRA_PAGE) in the Welcome window.
fn show_extra(desk: &mut Desk, extra: u64) -> Option<Rect> {
    show_page(desk, 0);
    EXTRA_PAGE.store(extra, Ordering::Relaxed);
    desk.welcome()
}

/// The Grim Reaper window (step 490): shown when Neo DOS says a program it
/// ran was stopped. Calm by default, in the look's colours: never red
/// (unless the user chose Classic, step 494), never blinking, never takes
/// the keys. Continue closes it, Restart types GURU AGAIN, Details shows
/// the registers and the return addresses (step 491), Save report types
/// GURU SAVE, Report types BUGREPORT with the Guru number (step 813).
/// Inspired by: Guru Meditation (AmigaOS 1.x, 1985), the Grim
/// Reaper (AmigaOS 4.0, 2006), the Mac's bomb box (System 1, 1984).
static REAPER_PAGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static REAPER_DETAILS: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static REAPER_CLASSIC: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The report as the kernel gave it, and its length.
static mut REAPER_TEXT: ([u8; 1024], usize) = ([0; 1024], 0);
/// Programs the kernel stopped, as last seen (step 492).
static STOPS_SEEN: AtomicU64 = AtomicU64::new(0);
/// The system's own services: when one of these stops, the Bar gets one
/// quiet note instead of a window (step 492).
const SERVICES: [&str; 5] = ["keyboard", "console", "terminal", "hello-console", "runner"];

/// Reads the last stop's report from the kernel into REAPER_TEXT; returns
/// (stopped since start, its name is a service).
fn reaper_read() -> (u64, bool) {
    // Safe: only the display's one thread uses it.
    let t = unsafe { &mut *core::ptr::addr_of_mut!(REAPER_TEXT) };
    t.1 = neo_rt::hardware(FOCUS, neo_rt::HW_REAPER_WINDOW, &mut t.0).unwrap_or(0).min(t.0.len());
    let text = reaper_text();
    let n = reaper_field(text, "stopped").parse::<u64>().unwrap_or(0);
    (n, SERVICES.contains(&reaper_field(text, "name")))
}
fn reaper_text() -> &'static str {
    // Safe: only the display's one thread uses it.
    let t = unsafe { &*core::ptr::addr_of!(REAPER_TEXT) };
    core::str::from_utf8(&t.0[..t.1]).unwrap_or("")
}
fn reaper_field<'a>(text: &'a str, field: &str) -> &'a str {
    text.lines().find_map(|l| l.strip_prefix(field).and_then(|v| v.strip_prefix(' '))).unwrap_or("?")
}

#[derive(Clone, Copy, PartialEq)]
enum ReaperButton {
    Continue,
    Restart,
    Details,
    Save,
    /// Report a bug (step 813): types BUGREPORT with the Guru number.
    Report,
}
const REAPER_BUTTONS: [ReaperButton; 5] =
    [ReaperButton::Continue, ReaperButton::Restart, ReaperButton::Details, ReaperButton::Save, ReaperButton::Report];
fn reaper_button_at(b: ReaperButton) -> Rect {
    let w = (WIN_W - 16 * 2 - 8 * 4) / 5;
    let k = REAPER_BUTTONS.iter().position(|&x| x == b).unwrap_or(0) as i32;
    (16 + k * (w + 8), WIN_H - 42, w, 26)
}

fn reaper_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Kosač · Grim Reaper");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    // Classic (step 494): a red frame, as the Amiga's alert, only while
    // effects may move (not Off, not reduced motion).
    if REAPER_CLASSIC.load(Ordering::Relaxed) && effects::motion() {
        for k in 0..3 {
            s.frame(x + 8 + k, y + 36 + k, w - 16 - 2 * k, wh - 44 - 2 * k, 0x00CC_2222);
        }
    }
    let text = reaper_text();
    let f = |n| reaper_field(text, n);
    let mut row = y + 46;
    let room = ((w - 36) / 8) as usize;
    let mut line = |s: &Screen, t: &str, c: u32| {
        s.text(x + 18, row, cut(t, room), 1, c);
        row += 16;
    };
    // Both languages: the Serbian line, the English one under it, muted.
    let both = lang::get() == lang::BOTH;
    let mut l = neo_rt::lang::Txt::new();
    let _ = core::fmt::write(&mut l, format_args!("{}: {}", f("name"), f("reason")));
    line(s, l.as_str(), pal().accent);
    let mut l = neo_rt::lang::Txt::new();
    let _ = core::fmt::write(&mut l, format_args!("Guru Meditation #{}", f("guru")));
    line(s, l.as_str(), pal().ink);
    let details = REAPER_DETAILS.load(Ordering::Relaxed);
    // Details take the room of the words (they would run into the buttons).
    for (sr, en) in if details {
        &[][..]
    } else {
        &[
            ("Sistem je zaustavio samo taj program.", "The system stopped only that program."),
            ("Neo DOS i ostali programi rade dalje.", "Neo DOS and your other programs carry on."),
        ][..]
    } {
        if both {
            line(s, sr, pal().ink);
            line(s, en, pal().muted);
        } else {
            line(s, lang::pick_one(sr, en).as_str(), pal().ink);
        }
    }
    line(s, "", pal().muted);
    if details {
        let mut l = neo_rt::lang::Txt::new();
        let _ = core::fmt::write(&mut l, format_args!("at {}  detail {}", f("at"), f("detail")));
        line(s, l.as_str(), pal().muted);
        for r in text.lines().filter_map(|l| l.strip_prefix("regs ")) {
            // Nine registers on two short rows each.
            let words: [&str; 9] = core::array::from_fn(|k| r.split(' ').nth(k).unwrap_or(""));
            for chunk in words.chunks(3) {
                let mut l = neo_rt::lang::Txt::new();
                let _ = core::fmt::write(&mut l, format_args!("{} {} {}", chunk[0], chunk[1], chunk[2]));
                line(s, l.as_str(), pal().ink);
            }
        }
        let mut l = neo_rt::lang::Txt::new();
        let _ = core::fmt::write(&mut l, format_args!("trace {}", f("trace")));
        line(s, l.as_str(), pal().ink);
    } else {
        line(
            s,
            lang::pick_one("Detalji: registri i stek.", "Details: the registers and the stack.").as_str(),
            pal().muted,
        );
    }
    let labels = [
        ("Nastavi", "Continue"),
        ("Pokreni", "Restart"),
        ("Detalji", "Details"),
        ("Sačuvaj", "Save"),
        ("Prijavi", "Report"),
    ];
    for (b, (sr, en)) in REAPER_BUTTONS.iter().zip(labels) {
        let (bx, by, bw, bh) = reaper_button_at(*b);
        let lit = *b == ReaperButton::Continue;
        let (fill, ink) = if lit { (pal().accent, pal().page) } else { (pal().page, pal().ink) };
        s.rect(x + bx, y + by, bw, bh, fill);
        s.frame(x + bx, y + by, bw, bh, pal().line);
        s.text(x + bx + 8, y + by + 5, cut(lang::pick_one(sr, en).as_str(), (bw as usize - 12) / 8), 1, ink);
    }
}

/// Text cut to `n` letters, for the narrow rows.
fn cut(t: &str, n: usize) -> &str {
    neo_gfx::text_fit(t, 1, n as i32 * 8)
}

/// The Rečnik (step 597): the word of the day large, its meaning, then
/// every word of ours with its meaning on one row; the words the user adds
/// (RECNIK DODAJ) are in Neo DOS.
fn recnik_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Rečnik · Dictionary");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    let words = &neo_rt::recnik::WORDS;
    let today = neo_rt::recnik::of_day(neo_rt::clock());
    let (word, sr, en) = words[today];
    lang::draw(s, x + 16, y + 42, ("Reč dana", "Word of the day"), pal().muted, pal().muted);
    s.text(x + 16, y + 60, lang::pick_one(word, word).as_str(), 2, pal().accent);
    // Both languages: the Serbian meaning, the English one under it.
    s.text(x + 16, y + 92, cut(one_side(sr, en).as_str(), 54), 1, pal().ink);
    if lang::get() == lang::BOTH {
        s.text(x + 16, y + 108, cut(en, 54), 1, pal().muted);
    }
    let mut row = y + 132;
    s.rect(x + 16, row - 6, w - 32, 1, pal().line);
    for (k, (word, sr, en)) in words.iter().enumerate() {
        if k == today {
            continue;
        }
        let name = lang::pick_one(word, word);
        let after = s.text(x + 16, row, name.as_str(), 1, pal().accent);
        let meaning = one_side(sr, en);
        let room = ((x + w - 20 - after - 8) / 8).max(0) as usize;
        s.text(after + 8, row, cut(meaning.as_str(), room), 1, pal().ink);
        row += 16;
    }
    lang::draw(s, x + 16, y + wh - 22, ("Tvoje: RECNIK DODAJ", "Yours: RECNIK ADD"), pal().muted, pal().muted);
}

/// One language of a pair, never both: English, or the Serbian in Latin
/// or Cyrillic (the Rečnik's meanings are too long for two).
fn one_side(sr: &str, en: &str) -> lang::Txt {
    match lang::get() {
        lang::EN => lang::pick(sr, en),
        lang::CYR => lang::cyr(sr),
        _ => {
            let mut t = lang::Txt::new();
            t.push(sr);
            t
        }
    }
}

/// The look chooser's rows (step 438).
const LOOKS_ROW: i32 = 22;
fn looks_top(y: i32) -> i32 {
    y + 64
}
/// Neo DOS's word for each look, for `SETENV SAVE look`.
const LOOK_WORDS: [&str; LOOKS as usize] = [
    "silver",
    "ice",
    "roots",
    "ice8",
    "office",
    "mate",
    "srbija",
    "contrast",
    "ambient",
    "os4",
    "workbench",
    "aros",
    "gold",
    "geos",
    "spectrum",
    "symbos",
    "office2000",
    "glass",
    "retro",
    "softdock",
    "frost",
    "gem",
    "mint",
    "pressdesk",
    "lilac",
    "turbo",
    "nightcat",
    "starke",
    "bright",
    "firstdesk",
    "candy",
    "neon",
    "kidsoft",
];
/// The order the chooser lists the looks in (as Win+L goes round).
const LOOK_ORDER: [u64; LOOKS as usize] = [
    0,
    1,
    3,
    2,
    4,
    5,
    SRBIJA_LOOK,
    CONTRAST_LOOK,
    8,
    9,
    10,
    11,
    12,
    13,
    14,
    15,
    16,
    17,
    18,
    19,
    20,
    21,
    22,
    23,
    24,
    25,
    26,
    STARKE_LOOK,
    BRIGHT_LOOK,
    FIRST_DESK_LOOK,
    CANDY_LOOK,
    NEON_LOOK,
    KIDSOFT_LOOK,
];

/// The Welcome window shows the Neo Kit (step 222): a list of 100 000
/// rows and tabs.
static KIT_PAGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The Neo Kit page's tab: 0 the list, 1 about.
static KIT_TAB: AtomicU64 = AtomicU64::new(0);
/// The list's state and its order (400 KB), made on first use.
static mut KIT_VIEW: kit::ListView = kit::ListView::new();
static mut KIT_ORDER: [u32; kit::DEMO_ROWS] = [0; kit::DEMO_ROWS];
static KIT_READY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The list's state and order. The display service has one thread, and
/// only the Neo Kit page uses them.
fn kit_state() -> (&'static mut kit::ListView, &'static mut [u32]) {
    let (view, order) = unsafe { (&mut *core::ptr::addr_of_mut!(KIT_VIEW), &mut *core::ptr::addr_of_mut!(KIT_ORDER)) };
    if !KIT_READY.swap(true, Ordering::Relaxed) {
        kit::reset_order(order);
    }
    (view, &mut order[..])
}

fn kit_look() -> kit::Look {
    kit::Look {
        page: pal().page,
        ink: pal().ink,
        muted: pal().muted,
        line: pal().line,
        accent: pal().accent,
        header: pal().tile,
        selected_ink: pal().page,
    }
}

const KIT_TABS_SR: [&str; 4] = ["Lista", "Gadžeti", "Ikone", "O Kitu"];
const KIT_TABS_EN: [&str; 4] = ["List", "Gadgets", "Icons", "About"];

fn kit_tabs() -> [&'static str; 4] {
    if lang::get() == lang::EN {
        KIT_TABS_EN
    } else {
        KIT_TABS_SR
    }
}

/// The list's place in the window at `(x, y)`.
fn kit_list_at((x, y): (i32, i32)) -> Rect {
    (x + 12, y + 36 + kit::TAB_H, WIN_W - 24, WIN_H - 44 - kit::TAB_H)
}

/// The Gadgets tab (step 223): a ToolBar, a ProgressBar that fills while
/// it is watched, one of unknown time, a PieChart and a bar chart, in the
/// look's colours.
fn kit_gadgets_tab(s: &Screen, (x, y, w, h): Rect, look: &kit::Look) {
    use neo_gfx::gadgets::{self, Part};
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    let en = lang::get() == lang::EN;
    gadgets::toolbar(s, x + 8, y + 8, &gadgets::DEMO_TOOLS, None, look, en);
    let t = KIT_FRAMES.load(Ordering::Relaxed);
    gadgets::progress(s, (x + 8, y + 40, w - 16, 20), t % 101, 100, 0, false, look);
    let reduced = effects::reduced_bit() != 0;
    gadgets::progress(s, (x + 8, y + 66, w - 16, 12), 0, 0, t * 3, reduced, look);
    let pie = [
        Part { value: 45, colour: pal().accent },
        Part { value: 30, colour: pal().amber },
        Part { value: 25, colour: pal().line },
    ];
    gadgets::pie(s, x + 60, y + 136, 44, &pie, look);
    let vals = [
        Part { value: 4, colour: pal().accent },
        Part { value: 9, colour: pal().amber },
        Part { value: 6, colour: pal().accent },
        Part { value: 7, colour: pal().accent },
    ];
    gadgets::bars(s, (x + 130, y + 92, w - 140, 88), &vals, look);
}

/// Frames the Gadgets tab has seen (its ProgressBar moves with them).
static KIT_FRAMES: AtomicU64 = AtomicU64::new(0);

/// The Icons tab (step 225): the eight icons at the four sizes, the first
/// with its hover glow, and the high-contrast row.
fn kit_icons_tab(s: &Screen, (x, y, w, h): Rect) {
    use neo_gfx::icons;
    static mut BUF: [u32; 48 * 48] = [0; 48 * 48];
    // Only the display service's one thread draws.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    let mut ix = x + 10;
    for (k, icon) in icons::SET.iter().enumerate() {
        let mut iy = y + 8;
        let set = icon_set_for(k);
        for &size in icons::SIZES.iter().rev() {
            icons::render_set(icons::icon_in(set, k), size, set, buf);
            let glow = (k == 0 && size == 48).then_some(pal().accent);
            icons::draw(s, ix + (48 - size) / 2, iy, size, buf, glow);
            iy += size + 6;
        }
        icons::render(icon, 24, &icons::HIGH_CONTRAST, buf);
        s.rect(ix + 10, iy, 28, 28, 0x000000);
        icons::draw(s, ix + 12, iy + 2, 24, buf, None);
        ix += 54;
        if ix + 48 > x + w {
            break;
        }
    }
}

/// The Neo Kit page (step 222): four tabs; the first holds the list of
/// 100 000 made-up people, the second says what the gadgets do.
fn kit_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Neo Kit");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().window);
    let look = kit_look();
    let tab = KIT_TAB.load(Ordering::Relaxed) as usize;
    kit::tabs(s, x + 12, y + 36, &kit_tabs(), tab, &look);
    let r = kit_list_at((x, y));
    if tab == 0 {
        let (view, order) = kit_state();
        view.draw(s, r, &kit::Demo, order, &look, lang::get() == lang::EN);
        return;
    }
    if tab == 1 {
        return kit_gadgets_tab(s, r, &look);
    }
    if tab == 2 {
        return kit_icons_tab(s, r);
    }
    s.rect(r.0, r.1, r.2, r.3, pal().page);
    s.frame(r.0, r.1, r.2, r.3, pal().line);
    let lines: [(&str, &str); 5] = [
        ("100 000 redova; crta samo vidljive.", "100 000 rows; it draws only those shown."),
        ("Klik na naslov slaže, drugi obrće.", "A click on a title sorts, again reverses."),
        ("Točkić i strelice listaju.", "The wheel and the arrows scroll."),
        ("KIT u Neo DOS-u meri brzinu.", "KIT in Neo DOS times it."),
        ("Inspirisano: MUI Listview (AmigaOS).", "Inspired by: MUI Listview (AmigaOS)."),
    ];
    let mut ty = r.1 + 8;
    for (sr, en) in lines {
        match lang::one(sr, en) {
            Some(t) => {
                s.text(r.0 + 10, ty, t.as_str(), 1, pal().ink);
                ty += 20;
            }
            None => {
                s.text(r.0 + 10, ty, sr, 1, pal().ink);
                s.text(r.0 + 10, ty + 16, en, 1, pal().muted);
                ty += 34;
            }
        }
    }
}

/// Facelifting on the fly (step 438): every look with its colours; the
/// one on now is lit. A click puts it on at once, every window where it
/// was, and Neo DOS keeps it for the next start.
fn looks_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Izgled · Look");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    lang::draw(s, x + 16, y + 42, ("Klikni, menja se odmah.", "Click, it changes at once."), pal().muted, pal().muted);
    let now = LOOK.load(Ordering::Relaxed);
    for (k, &look) in LOOK_ORDER.iter().enumerate() {
        let (rx, ry) = look_row_at((x, y), k);
        if look == now {
            s.rect(rx - 4, ry - 3, LOOKS_COL - 8, LOOKS_ROW - 2, pal().tile);
        }
        // A live preview of the look (step 309): its desk, a window with
        // its title bar, border, page and ink.
        mini_preview(s, (rx, ry), look);
        let (sr, en) = LOOK_NAMES[look as usize];
        let name = lang::pick_one(sr, en);
        s.text(rx + 34, ry + 3, cut(name.as_str(), 12), 1, pal().ink);
        if look == now {
            s.rect(rx + LOOKS_COL - 22, ry + 5, 6, 6, pal().accent);
        }
    }
}

/// The chooser's columns: three of nine rows (round 9: 27 looks).
const LOOKS_COL: i32 = 144;
const LOOKS_PER_COL: usize = 9;
fn look_row_at((x, y): (i32, i32), k: usize) -> (i32, i32) {
    (x + 16 + LOOKS_COL * (k / LOOKS_PER_COL) as i32, looks_top(y) + LOOKS_ROW * (k % LOOKS_PER_COL) as i32)
}

/// A look drawn small, 30 x 18 (step 309): the desk, and a window on it.
fn mini_preview(s: &Screen, (x, y): (i32, i32), look: u64) {
    let p = palette_of(look);
    let (w, h) = (30, 18);
    for r in 0..h {
        s.rect(x, y + r, w, 1, mix(p.wall_top, p.wall_bottom, r, h));
    }
    if p.wall_pattern == 2 {
        s.rect(x + 3, y + 3, w - 6, h - 6, 0xD7D7D7);
    }
    let (wx, wy, ww, wh) = (x + 4, y + 3, 23, 13);
    s.rect(wx, wy, ww, wh, p.window);
    s.frame(wx, wy, ww, wh, p.line);
    for k in 0..ww - 2 {
        let c = match p.title2 {
            Some(to) => mix(p.title, to, k, ww - 2),
            None => p.title,
        };
        s.rect(wx + 1 + k, wy + 1, 1, 4, c);
    }
    s.rect(wx + 2, wy + 6, ww - 4, wh - 8, p.page);
    s.rect(wx + 4, wy + 8, 10, 1, p.ink);
    s.rect(wx + 4, wy + 10, 7, 1, p.ink);
    s.rect(wx + ww - 7, wy + 8, 3, 3, p.accent);
    s.frame(x, y, w, h, pal().line);
}

fn sysinfo_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Neo SysInfo");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    let mut buf = [0u8; 256];
    let n = neo_rt::hardware(FOCUS, neo_rt::HW_VERSION, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut row = y + 46;
    for line in text.lines().filter(|l| l.starts_with("Processor: ") || l.starts_with("Machine: ")) {
        let line = line.strip_prefix("Processor: ").or_else(|| line.strip_prefix("Machine: ")).unwrap_or(line);
        let cut = line.char_indices().nth(52).map_or(line, |(i, _)| &line[..i]);
        s.text(x + 20, row, cut, 1, pal().ink);
        row += 18;
    }
    let packed = SYSINFO_MARKS.load(Ordering::Relaxed);
    let mark = |i: usize| (packed >> (16 * i)) & 0xFFFF;
    let this = mark(1);
    if this == 0 {
        s.text(
            x + 20,
            row + 10,
            lang::pick("Otkucaj BENCH u Neo DOS-u.", "Type BENCH in Neo DOS.").as_str(),
            1,
            pal().muted,
        );
        return;
    }
    // Each machine in Pi 5 units: this PC is mark(1); reference r is
    // this / mark(r).
    let bars: [(lang::Txt, u64, bool); 5] = core::array::from_fn(|k| {
        if k == 0 {
            (lang::pick_one("Ovaj PC", "This PC"), this, true)
        } else {
            let mut t = lang::Txt::new();
            t.push(SYSINFO_REFS[k - 1]);
            (t, this * 1000 / mark(k - 1).max(1), false)
        }
    });
    let most = bars.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    row += 8;
    let (lx, bx, bw) = (x + 20, x + 150, w - 230);
    for (name, v, me) in bars.iter() {
        s.text(lx, row, name.as_str(), 1, if *me { pal().accent } else { pal().ink });
        let len = ((bw as u64 * v / most) as i32).max(2);
        s.rect(bx, row + 2, bw, 12, pal().tile);
        s.rect(bx, row + 2, len, 12, if *me { pal().accent } else { pal().muted });
        let mut t = [0u8; 20];
        let tenths = (v + 50) / 100;
        let mut i = t.len();
        let mut put = |b: u8| {
            i -= 1;
            t[i] = b;
        };
        put(b'x');
        put(b'0' + (tenths % 10) as u8);
        put(b'.');
        let mut whole = tenths / 10;
        loop {
            put(b'0' + (whole % 10) as u8);
            whole /= 10;
            if whole == 0 {
                break;
            }
        }
        s.text(bx + bw + 8, row, core::str::from_utf8(&t[i..]).unwrap_or("?"), 1, pal().ink);
        row += 22;
    }
    let mut c = [0u8; 20];
    let cores = number(SYSINFO_CORES.load(Ordering::Relaxed), &mut c);
    let mut line = lang::Txt::new();
    line.push(lang::pick_one("Pi 5 = 1.0x · procesora: ", "Pi 5 = 1.0x · processors: ").as_str());
    line.push(cores);
    line.push(" · BENCH SAVE");
    s.text(lx, row + 4, line.as_str(), 1, pal().muted);
}

/// The first window, its top left corner at `(x, y)`.
/// The Welcome window shows the help page (the Neo menu's Help) instead.
static HELP_PAGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The Welcome window shows the About page (the Neo menu's About).
static ABOUT_PAGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The Welcome window shows *Neo SysInfo* (step 422): BENCH's marks
/// against the reference machines as bars.
static SYSINFO_PAGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The Welcome window shows the Rečnik (step 597): the word of the day
/// and all of the joke dictionary's words.
static RECNIK_PAGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The Welcome window shows the look chooser (step 438): every look, a
/// click changes it at once and Neo DOS keeps it in ENVARC:look.
static LOOKS_PAGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// BENCH's last processors and marks (see neo_rt::SYSINFO).
static SYSINFO_CORES: AtomicU64 = AtomicU64::new(0);
static SYSINFO_MARKS: AtomicU64 = AtomicU64::new(0);
/// The references, in the order BENCH sends their marks.
const SYSINFO_REFS: [&str; 4] = ["QEMU (CI)", "Raspberry Pi 5", "AMD Zen 2", "Intel 10. gen"];
/// The Help page (the owner's report, 30.11.2026: "make it useful"): a
/// click on a line runs its command in Neo DOS, in front.
/// The first line starts the first-steps tour (step 142) on the desk.
const HELP_CMDS: [(&str, &str); 9] = [
    ("TOUR     Obilazak · First steps", "tour"),
    ("VER ALL  Verzije · Versions", "ver all"),
    ("MEM      Memorija · Memory", "mem"),
    ("AVAIL    Slobodno · Free space", "avail"),
    ("PROCS    Procesi · Processes", "procs"),
    ("CPU      Procesori · Processors", "cpu"),
    ("BOOTLOG  Dnevnik · Boot log", "bootlog"),
    ("BENCH    Brzina, SysInfo · Speed", "bench"),
    ("HELP     Sve komande · All commands", "help"),
];
const HELP_ROW: i32 = 18;
fn help_top(y: i32) -> i32 {
    y + 44
}

/// The first-steps tour (step 142, the first slice of step 366): the
/// Welcome window shows page 1 to `TOUR_PAGES` of it, 0 when it is not on.
/// Neo DOS starts it at the first start (no `tour` setting in ENVARC:);
/// Help › the first line, the Neo menu's First steps and `TOUR` bring it
/// back. Inspired by: the Guided Tour disks (Macintosh, 1984) and
/// AmigaGuide (Amiga, 1992).
static TOUR_PAGE: AtomicU64 = AtomicU64::new(0);
/// More pages of the Welcome window (11 December 2026): 1 the list of
/// notifications (step 227), 2 Help for the whole system (step 366), 3 +
/// n one topic of it.
static EXTRA_PAGE: AtomicU64 = AtomicU64::new(0);
/// The first-start tutorial's *Coming from* (step 367): 0 not chosen, 1
/// Windows, 2 Mac, 3 Amiga, 4 Linux.
static COMING_FROM: AtomicU64 = AtomicU64::new(0);
/// The tour's box *Ne prikazuj ponovo · Do not show again* (the owner's
/// wish, 12 December 2026: "dosadna je baš svaki put"). Off by default;
/// a click types `TOUR OFF` (checked) or `TOUR ON` into Neo DOS, which
/// keeps it in ENVARC:tour for this user. Neo DOS tells the desk the
/// saved state at the start and after TOUR OFF/ON or Prefs, so the box
/// shows the truth. Inspired by: the "Show this at startup" box of the
/// Windows 95 Welcome screen (1995).
static TOUR_HIDE: AtomicBool = AtomicBool::new(false);
/// The Welcome window's box *Ne prikazuj na startu · Do not show at the
/// start* (the owner's S-178 test, 25 December 2026: "no box to tick so it
/// does not show, or shows only the first time?"). A click types `TOUR
/// WELCOME OFF|ON` into Neo DOS (ENVARC:welcome); at the start Neo DOS
/// tells the desk, and the window closes before it is seen.
static WELCOME_HIDE: AtomicBool = AtomicBool::new(false);
/// The first saved state from Neo DOS has come (the start is over).
static WELCOME_TOLD: AtomicBool = AtomicBool::new(false);
const TOUR_PAGES: u64 = 6;
/// Each page: its title, four Serbian lines, four English lines.
type TourPage = ((&'static str, &'static str), [&'static str; 4], [&'static str; 4]);
const TOUR: [TourPage; TOUR_PAGES as usize - 1] = [
    (
        ("Radni sto", "The desk"),
        [
            "Prozor pomeraš za naslovnu traku, a veličinu",
            "mu menjaš za ivicu ili donji desni ugao.",
            "Dupli klik na naslov ga raširi i vrati.",
            "Traka: Neo, prozori, jezik (S·E), izgled, sat.",
        ],
        [
            "Drag a window by its title bar; its edge or",
            "lower right corner changes its size.",
            "Double click the title: full size and back.",
            "The Bar: Neo, windows, language (S·E), look, time.",
        ],
    ),
    (
        ("Neo meni", "The Neo menu"),
        [
            "Dugme Neo dole levo otvara meni: Neo DOS,",
            "O sistemu, Pomoć, Izgled, Ponovo pokreni",
            "i Laku noć. Restart i tasterima:",
            "Shift+Alt+Alt (kao Amiga) ili Ctrl+Alt+Del.",
        ],
        [
            "The Neo button, bottom left, opens the menu:",
            "Neo DOS, About, Help, Look, Restart and",
            "Shut down. Restart by keys too:",
            "Shift+Alt+Alt (the Amiga way) or Ctrl+Alt+Del.",
        ],
    ),
    (
        ("Neo DOS", "Neo DOS"),
        [
            "Neo DOS je komandna linija, kao na Amigi.",
            "HELP daje komande, VER verziju, MEM memoriju.",
            "Pogrešna reč? Neo DOS pita: Did you mean.",
            "Strelice gore i dole vraćaju stare redove.",
        ],
        [
            "Neo DOS is the command line, as on the Amiga.",
            "HELP lists the commands, VER the version.",
            "A typo? Neo DOS asks: Did you mean.",
            "Up and Down bring back earlier lines.",
        ],
    ),
    (
        ("Izgled", "Looks"),
        [
            "Šest izgleda: Neo Srebro, ICE, ICE 8, Roots,",
            "Siva kancelarija i Čisto sivo. Dugme sa tri",
            "boje na Traci, Win+L ili Neo meni > Izgled.",
            "SETENV SAVE look ice ga pamti.",
        ],
        [
            "Six looks: Neo Silver, ICE, ICE 8, Roots,",
            "Grey Office and Clear Grey. The three-colour",
            "button on the Bar, Win+L or Neo menu > Look.",
            "SETENV SAVE look ice keeps it.",
        ],
    ),
    (
        ("Dijana i pomoć", "Dijana and Help"),
        [
            "Dijana daje savet kad nešto zapne.",
            "Pomoć je u Neo meniju. Ovaj obilazak je",
            "tamo pod Obilazak, a u Neo DOS-u: TOUR.",
            "Vodič je na USB-u: guide/index.html.",
        ],
        [
            "Dijana gives a tip when something goes wrong.",
            "Help is in the Neo menu. This tour is there",
            "as First steps, and in Neo DOS: TOUR.",
            "The guide is on the USB stick: guide/index.html.",
        ],
    ),
];
/// The tour's buttons, relative to the window's top left corner.
#[derive(Clone, Copy, PartialEq)]
enum TourButton {
    ShowMe,
    Skip,
    Next,
}
fn tour_button_at(b: TourButton) -> Rect {
    match b {
        TourButton::ShowMe => (16, WIN_H - 72, 176, 26),
        TourButton::Skip => (16, WIN_H - 42, 140, 26),
        TourButton::Next => (WIN_W - 16 - 140, WIN_H - 42, 140, 26),
    }
}
/// The *Do not show again* box, relative to the window's top left corner:
/// right of Show me, above Next.
fn tour_check_at() -> Rect {
    (WIN_W - 16 - 224, WIN_H - 72, 224, 26)
}
fn tour_check(s: &Screen, (x, y): (i32, i32)) {
    let (bx, by, _, _) = tour_check_at();
    s.rect(x + bx + 4, y + by + 5, 16, 16, pal().page);
    s.frame(x + bx + 4, y + by + 5, 16, 16, pal().line);
    if TOUR_HIDE.load(Ordering::Relaxed) {
        s.rect(x + bx + 8, y + by + 9, 8, 8, pal().accent);
    }
    // Both languages at once take the short words, to fit.
    let words = if lang::get() == lang::BOTH {
        ("Ne prikazuj", "Do not show")
    } else {
        ("Ne prikazuj ponovo", "Do not show again")
    };
    lang::draw(s, x + bx + 26, y + by + 5, words, pal().ink, pal().muted);
}
/// The Welcome page's *Do not show at the start* box, relative to the
/// window's top left corner: under Dijana's lines.
fn welcome_check_at() -> Rect {
    (20, WIN_H - 32, 300, 24)
}
fn welcome_check(s: &Screen, (x, y): (i32, i32)) {
    let (bx, by, _, _) = welcome_check_at();
    s.rect(x + bx + 4, y + by + 4, 16, 16, pal().page);
    s.frame(x + bx + 4, y + by + 4, 16, 16, pal().line);
    if WELCOME_HIDE.load(Ordering::Relaxed) {
        s.rect(x + bx + 8, y + by + 8, 8, 8, pal().accent);
    }
    let words = if lang::get() == lang::BOTH {
        ("Ne prikazuj", "Do not show")
    } else {
        ("Ne prikazuj na startu", "Do not show at the start")
    };
    lang::draw(s, x + bx + 26, y + by + 4, words, pal().ink, pal().muted);
}
/// True when the Welcome window shows its own page (no tour, About, Help
/// or other page in it).
fn welcome_plain() -> bool {
    TOUR_PAGE.load(Ordering::Relaxed) == 0
        && caretaker::PAGE.load(Ordering::Relaxed) == 0
        && MORE_PAGE.load(Ordering::Relaxed) == 0
        && EXTRA_PAGE.load(Ordering::Relaxed) == 0
        && !REAPER_PAGE.load(Ordering::Relaxed)
        && !SYSINFO_PAGE.load(Ordering::Relaxed)
        && !RECNIK_PAGE.load(Ordering::Relaxed)
        && !LOOKS_PAGE.load(Ordering::Relaxed)
        && !KIT_PAGE.load(Ordering::Relaxed)
        && !ABOUT_PAGE.load(Ordering::Relaxed)
        && !HELP_PAGE.load(Ordering::Relaxed)
}
fn tour_button(s: &Screen, (x, y): (i32, i32), b: TourButton, sr: &str, en: &str, lit: bool) {
    let (bx, by, bw, bh) = tour_button_at(b);
    let (fill, ink) = if lit { (pal().accent, pal().page) } else { (pal().page, pal().ink) };
    s.rect(x + bx, y + by, bw, bh, fill);
    s.frame(x + bx, y + by, bw, bh, pal().line);
    lang::draw(s, x + bx + 8, y + by + 5, (sr, en), ink, ink);
}
/// Puts the tour's first page in the Welcome window, in front.
fn start_tour(desk: &mut Desk, dog: &mut Dijana) -> Option<Rect> {
    HELP_PAGE.store(false, Ordering::Relaxed);
    ABOUT_PAGE.store(false, Ordering::Relaxed);
    SYSINFO_PAGE.store(false, Ordering::Relaxed);
    RECNIK_PAGE.store(false, Ordering::Relaxed);
    KIT_PAGE.store(false, Ordering::Relaxed);
    EXTRA_PAGE.store(0, Ordering::Relaxed);
    caretaker::PAGE.store(0, Ordering::Relaxed);
    LOOKS_PAGE.store(false, Ordering::Relaxed);
    REAPER_PAGE.store(false, Ordering::Relaxed);
    MORE_PAGE.store(0, Ordering::Relaxed);
    TOUR_PAGE.store(1, Ordering::Relaxed);
    dog.say("Zdravo! Ja sam Dijana. Kreni sa Dalje.", "Hi! I am Dijana. Start with Next.");
    dog.wake();
    desk.welcome()
}
/// Ends the tour (Skip, Done, or Show me on the last page, which leaves
/// the Help page open). Done and Show me on the last page finish it, and
/// a finished tour does not come at the next start; Skip only closes it,
/// and it comes again unless *Do not show again* is checked. Neo DOS
/// keeps it in ENVARC:: `TOUR DONE` is typed on a fresh line (Ctrl+X
/// first clears what may be half typed).
fn end_tour(help: bool, finished: bool) {
    TOUR_PAGE.store(0, Ordering::Relaxed);
    HELP_PAGE.store(help, Ordering::Relaxed);
    ABOUT_PAGE.store(false, Ordering::Relaxed);
    SYSINFO_PAGE.store(false, Ordering::Relaxed);
    RECNIK_PAGE.store(false, Ordering::Relaxed);
    KIT_PAGE.store(false, Ordering::Relaxed);
    EXTRA_PAGE.store(0, Ordering::Relaxed);
    caretaker::PAGE.store(0, Ordering::Relaxed);
    LOOKS_PAGE.store(false, Ordering::Relaxed);
    REAPER_PAGE.store(false, Ordering::Relaxed);
    if finished || TOUR_HIDE.load(Ordering::Relaxed) {
        type_line(b"tour done\r");
    }
}
/// Types one line into Neo DOS on a fresh line (Ctrl+X first clears what
/// may be half typed).
fn type_line(line: &[u8]) {
    for b in core::iter::once(0x18).chain(line.iter().copied()) {
        let _ = neo_rt::type_to_console(FOCUS, b);
    }
}
/// The tour's page `page` (1 to `TOUR_PAGES`) in the Welcome window.
fn tour(s: &Screen, (x, y): (i32, i32), page: u64) {
    if page == TOUR_PAGES {
        return coming_from_page(s, (x, y));
    }
    let ((sr, en), lines_sr, lines_en) = TOUR[(page - 1) as usize];
    frame(s, (x, y), (WIN_W, WIN_H), "Obilazak · First steps");
    s.rect(x + 8, y + 36, WIN_W - 16, WIN_H - 44, pal().page);
    // Five dots right of the page's name: the page now is lit.
    for k in 0..TOUR_PAGES {
        let c = if k + 1 == page { pal().accent } else { pal().line };
        s.rect(x + WIN_W - 66 + 10 * k as i32, y + 47, 6, 6, c);
    }
    lang::draw(s, x + 16, y + 42, (sr, en), pal().accent, pal().accent);
    if lang::get() == lang::BOTH {
        for (k, line) in lines_sr.iter().enumerate() {
            s.text(x + 16, y + 62 + 16 * k as i32, line, 1, pal().ink);
        }
        for (k, line) in lines_en.iter().enumerate() {
            s.text(x + 16, y + 130 + 16 * k as i32, line, 1, pal().muted);
        }
    } else {
        // One language: its lines, a little apart.
        for (k, (l_sr, l_en)) in lines_sr.iter().zip(lines_en.iter()).enumerate() {
            s.text(x + 16, y + 66 + 22 * k as i32, lang::pick(l_sr, l_en).as_str(), 1, pal().ink);
        }
    }
    tour_button(s, (x, y), TourButton::ShowMe, "Pokaži mi", "Show me", false);
    tour_button(s, (x, y), TourButton::Skip, "Preskoči", "Skip", false);
    if page == TOUR_PAGES {
        tour_button(s, (x, y), TourButton::Next, "Gotovo", "Done", true);
    } else {
        tour_button(s, (x, y), TourButton::Next, "Dalje", "Next", true);
    }
    tour_check(s, (x, y));
}

/// The words of the *Coming from* choices, and what each one tells.
/// Step 368 added the QL, Spectrum and Commodore 8-bits, consoles, and
/// rare computers (Atari ST, RISC OS, BeOS and Haiku).
const FROM_NAMES: [&str; 7] = ["Windows", "Mac", "Amiga", "Linux", "QL/8-bit", "Konzola", "Retko"];
const FROM_KEYS: [&str; 7] = ["windows", "mac", "amiga", "linux", "ql", "console", "rare"];
const FROM_TIPS: [[(&str, &str); 3]; 7] = [
    [
        ("Win taster otvara Neo meni.", "The Win key opens the Neo menu."),
        ("Diskovi su DH0:, USB0:, RAM:.", "Disks are DH0:, USB0:, RAM:."),
        ("Windows particija je DH1:.", "Your Windows partition is DH1:."),
    ],
    [
        ("Traka menija je gore.", "The menu bar is at the top."),
        ("Win radi što i Command.", "Win does what Command does."),
        ("Kanta je Dijanina Korpa.", "The Trash is Dijana's Bin."),
    ],
    [
        ("Shift+Alt+Alt: topli restart.", "Shift+Alt+Alt: the warm restart."),
        ("Desni klik na traku menija.", "Right-click the menu bar."),
        ("DH0:, RAM:, ENVARC: su tu.", "DH0:, RAM:, ENVARC: are here."),
    ],
    [
        ("Neo DOS zna ls, cat, ps.", "Neo DOS takes ls, cat, ps."),
        ("Linux particija je DH1:.", "A Linux partition is DH1:."),
        ("ENVARC: je kao ~/.config.", "ENVARC: is like ~/.config."),
    ],
    [
        ("Neo BASIC dolazi (koraci 258+).", "Neo BASIC is coming (steps 258+)."),
        ("ICE izgled je QL (Win+L).", "The ICE look is the QL (Win+L)."),
        ("CALC računa kao PRINT 2+2.", "CALC works like PRINT 2+2."),
    ],
    [
        ("Arkada i MAME dolaze kasnije.", "The Arcade Hall comes later."),
        ("Džojpad kao tastatura: kasnije.", "A gamepad as keys: later."),
        ("Win taster je Home dugme.", "The Win key is the Home button."),
    ],
    [
        ("Atari: desni klik je meni.", "Atari: a right-click is the menu."),
        ("RISC OS: srednji klik = meni.", "RISC OS: the middle click is a menu."),
        ("BeOS: Bar je kao Deskbar.", "BeOS: the Bar is like the Deskbar."),
    ],
];
/// Two rows of buttons: four, then three.
fn from_button_at(k: usize) -> Rect {
    let (row, col) = (k / 4, k % 4);
    (16 + 108 * col as i32, 70 + 30 * row as i32, 100, 26)
}
/// The tour's last page (step 367): *If you are coming from...* four
/// buttons; the chosen one's three tips under them. A click types `TOUR
/// FROM <name>` into Neo DOS, which keeps it in ENVARC:from.
fn coming_from_page(s: &Screen, (x, y): (i32, i32)) {
    frame(s, (x, y), (WIN_W, WIN_H), "Obilazak · First steps");
    s.rect(x + 8, y + 36, WIN_W - 16, WIN_H - 44, pal().page);
    for k in 0..TOUR_PAGES {
        let c = if k + 1 == TOUR_PAGES { pal().accent } else { pal().line };
        s.rect(x + WIN_W - 76 + 10 * k as i32, y + 47, 6, 6, c);
    }
    lang::draw(s, x + 16, y + 42, ("Dolaziš sa...", "Coming from..."), pal().accent, pal().accent);
    let chosen = COMING_FROM.load(Ordering::Relaxed) as usize;
    for (k, name) in FROM_NAMES.iter().enumerate() {
        let (bx, by, bw, bh) = from_button_at(k);
        let lit = chosen == k + 1;
        let (fill, ink) = if lit { (pal().accent, pal().page) } else { (pal().page, pal().ink) };
        s.rect(x + bx, y + by, bw, bh, fill);
        s.frame(x + bx, y + by, bw, bh, pal().line);
        let name = if *name == "Konzola" {
            lang::pick_one("Konzola", "Console")
        } else if *name == "Retko" {
            lang::pick_one("Retko", "Rare")
        } else {
            lang::pick_one(name, name)
        };
        s.text(x + bx + 10, y + by + 5, name.as_str(), 1, ink);
    }
    if chosen >= 1 {
        for (k, (sr, en)) in FROM_TIPS[chosen - 1].iter().enumerate() {
            s.text(x + 16, y + 134 + 17 * k as i32, lang::pick_one(sr, en).as_str(), 1, pal().ink);
        }
    } else {
        s.text(
            x + 16,
            y + 134,
            lang::pick("Izaberi: saveti za prelazak.", "Pick one: tips for switching.").as_str(),
            1,
            pal().muted,
        );
    }
    tour_button(s, (x, y), TourButton::ShowMe, "Pokaži mi", "Show me", false);
    tour_button(s, (x, y), TourButton::Skip, "Preskoči", "Skip", false);
    tour_button(s, (x, y), TourButton::Next, "Gotovo", "Done", true);
    tour_check(s, (x, y));
}

/// The list of the last notifications (step 227).
fn notes_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Obaveštenja · Notifications");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    let mut ty = y + 46;
    let mut any = false;
    for n in notes::kept() {
        any = true;
        let colour = note_colour(n.kind);
        s.rect(x + 16, ty + 3, 8, 8, colour);
        let mut num = [0u8; 20];
        let k = kit::decimal(n.seq, &mut num);
        let after = s.text(x + 32, ty, core::str::from_utf8(&num[..k]).unwrap_or(""), 1, pal().muted);
        let text = notes::text(&n);
        let cut = text.char_indices().nth(40).map_or(text.len(), |(i, _)| i);
        s.text(after + 8, ty, &text[..cut], 1, pal().ink);
        ty += 20;
    }
    if !any {
        s.text(
            x + 16,
            ty,
            lang::pick(
                "Još nema obaveštenja. NOTIFY <tekst> pravi jedno.",
                "No notifications yet. NOTIFY <text> makes one.",
            )
            .as_str(),
            1,
            pal().muted,
        );
    }
}

fn note_colour(kind: u64) -> u32 {
    match kind {
        1 => 0x2E8B3A,
        2 => pal().amber,
        _ => pal().accent,
    }
}

/// The notification showing now, top right under the menu bar.
fn note_at() -> Rect {
    (desk_w() - 352, desk_top() + 8, 344, 46)
}
fn note_toast(s: &Screen) {
    let Some(n) = notes::current() else { return };
    let (x, y, w, h) = note_at();
    s.rect(x + 3, y + 3, w, h, mix(pal().wall_bottom, 0, 1, 2));
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    s.rect(x, y, 4, h, note_colour(n.kind));
    let title = match n.kind {
        1 => lang::pick("Gotovo", "Done"),
        2 => lang::pick("Pažnja", "Attention"),
        _ => lang::pick("Obaveštenje", "Notification"),
    };
    s.text(x + 12, y + 5, title.as_str(), 1, pal().muted);
    let text = notes::text(&n);
    let cut = text.char_indices().nth(40).map_or(text.len(), |(i, _)| i);
    s.text(x + 12, y + 24, &text[..cut], 1, pal().ink);
}

/// A new award's card (step 1379), under the notification: the award's
/// icon in its tier's frame, its name and its short line.
fn award_at() -> Rect {
    (desk_w() - 352, desk_top() + 60, 344, 60)
}
fn award_card(s: &Screen) {
    let Some(a) = awards::card() else { return };
    let (x, y, w, h) = award_at();
    s.rect(x + 3, y + 3, w, h, mix(pal().wall_bottom, 0, 1, 2));
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    s.rect(x, y, 4, h, a.tier.colour());
    neo_trophy::draw_icon(&mut awards::ScreenPen(s), a.icon, a.tier, (x + 10, y + 8), 44, true);
    let mut head = lang::Txt::new();
    head.push(lang::pick_one("Odličje", "Award").as_str());
    head.push(" · ");
    head.push(lang::pick_one(a.tier.name().0, a.tier.name().1).as_str());
    s.text(x + 62, y + 4, head.as_str(), 1, pal().muted);
    s.text(x + 62, y + 22, cut(lang::pick_one(a.name.0, a.name.1).as_str(), 34), 1, pal().ink);
    s.text(x + 62, y + 40, cut(lang::pick_one(a.line.0, a.line.1).as_str(), 34), 1, pal().ink);
}

/// Help for the whole system (step 366): every topic with its four ways
/// in; a click on a topic's name shows what to read, the buttons do the
/// rest (Do it and Open it type the command into Neo DOS, Watch it opens
/// the tour's page).
const TOPIC_ROW: i32 = 18;
fn topics_top(y: i32) -> i32 {
    y + 44
}
/// The *This page did not help* button of an open topic (step 369),
/// relative to the window; `below` is where the topic's text starts.
fn not_helped_at(below: i32) -> Rect {
    (WIN_W - 132, below + 14, 116, 17)
}
const TOPIC_BUTTONS: [(&str, &str); 3] = [("Uradi", "Do it"), ("Gledaj", "Watch"), ("Otvori", "Open")];
fn topic_button_x(k: usize) -> i32 {
    WIN_W - 16 - (3 - k as i32) * 72
}
fn topics_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32), open: Option<usize>) {
    frame(s, (x, y), (w, wh), "Pomoć za ceo sistem · Help");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    let sr = lang::get() != lang::EN;
    for (i, t) in neo_rt::help::TOPICS.iter().enumerate() {
        let ry = topics_top(y) + TOPIC_ROW * i as i32;
        let lit = open == Some(i);
        if lit {
            s.rect(x + 10, ry - 2, w - 20, TOPIC_ROW - 2, pal().tile);
        }
        s.text(x + 16, ry, lang::pick_one(t.name.0, t.name.1).as_str(), 1, if lit { pal().accent } else { pal().ink });
        for (k, (bsr, ben)) in TOPIC_BUTTONS.iter().enumerate() {
            let bx = x + topic_button_x(k);
            let off = k == 1 && t.watch == 0;
            s.frame(bx, ry - 1, 66, 17, pal().line);
            s.text(bx + 6, ry, if sr { bsr } else { ben }, 1, if off { pal().line } else { pal().ink });
        }
    }
    let below = topics_top(y) + TOPIC_ROW * neo_rt::help::TOPICS.len() as i32 + 4;
    match open {
        Some(i) => {
            let t = &neo_rt::help::TOPICS[i];
            let text = lang::pick_one(t.learn.0, t.learn.1);
            // Two lines of what to read (Learn it), cut on a space.
            let words = text.as_str();
            let cut = words.char_indices().filter(|(k, c)| *k < 53 && *c == ' ').last().map_or(words.len(), |(k, _)| k);
            let cut = if words.chars().count() <= 53 { words.len() } else { cut };
            s.text(x + 16, below, &words[..cut], 1, pal().ink);
            if cut < words.len() {
                let rest = words[cut..].trim_start();
                // Room for the *This page did not help* button at the right.
                let end = rest.char_indices().nth(38).map_or(rest.len(), |(k, _)| k);
                s.text(x + 16, below + 16, &rest[..end], 1, pal().ink);
            }
            // Step 369: *This page did not help*, one click, kept by Neo DOS.
            let (bx, by, bw, bh) = not_helped_at(below - y);
            s.rect(x + bx, y + by, bw, bh, pal().tile);
            s.frame(x + bx, y + by, bw, bh, pal().line);
            s.text(x + bx + 6, y + by + 1, lang::pick_one("Nije pomoglo", "Did not help").as_str(), 1, pal().ink);
        }
        None => {
            s.text(
                x + 16,
                below,
                lang::pick_one("Klik na temu: pročitaj (Nauči).", "Click a topic: read it (Learn it).").as_str(),
                1,
                pal().muted,
            );
        }
    }
}

/// What a click in the Caretaker hit.
enum CareHit {
    Tab(usize),
    /// A task's row and its button: 0 Hold or Go, 1 Close, 2 Why.
    Row(caretaker::Task, usize),
}

/// The Caretaker's tabs, rows and buttons (steps 207 to 209).
const CARE_TABS: [(&str, &str); 2] = [("Zadaci", "Tasks"), ("Temperatura", "Temperature")];
const CARE_ROW: i32 = 15;
fn care_tab_x(k: usize) -> i32 {
    12 + 128 * k as i32
}
fn care_rows_top(y: i32) -> i32 {
    y + 82
}
/// The row buttons: Pause or Resume, Close, Why (x from the window's left, width).
const CARE_BUTTONS: [(i32, i32); 3] = [(344, 46), (394, 22), (420, 22)];

/// A tiny degree sign (the font has none).
fn degree(s: &Screen, x: i32, y: i32, scale: i32, c: u32) {
    s.frame(x, y, 3 * scale, 3 * scale, c);
}

/// The colour of a temperature: the look's ink while cool, amber when hot,
/// red at the limit (step 209).
fn heat_colour(h: u8) -> u32 {
    match h {
        0 => pal().ink,
        1 => pal().accent,
        2 => 0xD0_90_20,
        _ => 0xC8_30_30,
    }
}

fn caretaker_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Domar · Caretaker");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    let tab = caretaker::PAGE.load(Ordering::Relaxed);
    for (k, (sr, en)) in CARE_TABS.iter().enumerate() {
        let tx = x + care_tab_x(k);
        let on = tab == k as u64 + 1;
        s.rect(tx, y + 40, 120, 20, if on { pal().accent } else { pal().window });
        s.frame(tx, y + 40, 120, 20, pal().line);
        s.text(tx + 8, y + 45, lang::pick_one(sr, en).as_str(), 1, if on { pal().page } else { pal().ink });
    }
    if tab == 2 {
        return caretaker_heat(s, (x, y), (w, wh));
    }
    let mut buf = [0u8; 4096];
    let n = neo_rt::hardware(FOCUS, neo_rt::HW_TASKS, &mut buf).unwrap_or(0).min(buf.len());
    let (rows, count) = caretaker::tasks(core::str::from_utf8(&buf[..n]).unwrap_or(""));
    let head = lang::pick_one("Br.  Ime            Stanje    CPU s  Udeo", "No.  Name           State     CPU s Share");
    s.text(x + 12, y + 66, head.as_str(), 1, pal().muted);
    let mut kind = 9;
    for (i, t) in rows[..count].iter().enumerate() {
        let ry = care_rows_top(y) + CARE_ROW * i as i32;
        if t.kind != kind {
            kind = t.kind;
            s.rect(x + 10, ry - 2, w - 20, 1, pal().line);
        }
        let ink = if t.kind == 0 { pal().ink } else { pal().muted };
        let mut line = lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(
            &mut line,
            format_args!(
                "{:>3}  {:<14} {:<9} {:>3}.{:02} {:>3}%",
                t.id,
                t.name(),
                t.state(),
                t.cpu / 100,
                t.cpu % 100,
                t.share
            ),
        );
        s.text(x + 12, ry, line.as_str(), 1, ink);
        for (k, (bx, bw)) in CARE_BUTTONS.iter().enumerate() {
            if k < 2 && t.kind != 0 {
                continue;
            }
            let word = match k {
                0 if t.paused => lang::pick_one("Kreni", "Go"),
                0 => lang::pick_one("Stani", "Hold"),
                1 => lang::pick_one("X", "X"),
                _ => lang::pick_one("?", "?"),
            };
            s.frame(x + bx, ry - 2, *bw, 14, pal().line);
            s.text(x + bx + 4 - (k > 0) as i32, ry, word.as_str(), 1, pal().ink);
        }
    }
    if count == 0 {
        s.text(x + 16, y + 90, "TASKS?", 1, pal().muted);
    }
    let idle = caretaker::IDLE_SHARE.load(Ordering::Relaxed);
    if idle <= 100 {
        let (mut sr, mut en) = (lang::Txt::new(), lang::Txt::new());
        let _ = core::fmt::Write::write_fmt(&mut sr, format_args!("Procesor zauzet: {} %", 100 - idle));
        let _ = core::fmt::Write::write_fmt(&mut en, format_args!("Processor in use: {} %", 100 - idle));
        let t = lang::pick(sr.as_str(), en.as_str());
        s.text(x + 12, y + wh - 26, t.as_str(), 1, pal().ink);
    }
}

/// The temperature tab (steps 208 and 209): the number, the limit and the
/// last hour as bars, one a minute.
fn caretaker_heat(s: &Screen, (x, y): (i32, i32), (w, _wh): (i32, i32)) {
    let mut buf = [0u8; 2048];
    let n = neo_rt::hardware(FOCUS, neo_rt::HW_SENSORS, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let (temp, crit, hour) = caretaker::sensors(text);
    if temp == 0 {
        // No sensor this kernel reads here: the kernel's own words.
        // Each line wrapped at a space, 54 letters a row.
        let mut row = 0;
        for l in text.lines().filter(|l| !l.starts_with("record ")) {
            let mut rest = l;
            while !rest.is_empty() && row < 9 {
                let cut = if rest.chars().count() <= 54 {
                    rest.len()
                } else {
                    rest.char_indices().filter(|(k, c)| *k <= 54 && *c == ' ').last().map_or(54, |(k, _)| k)
                };
                s.text(x + 16, y + 72 + 16 * row, &rest[..cut], 1, if row == 0 { pal().ink } else { pal().muted });
                rest = rest[cut..].trim_start();
                row += 1;
            }
        }
        return;
    }
    let h = caretaker::heat(temp, crit);
    let mut num = lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut num, format_args!("{}.{}", temp / 10, temp % 10));
    let end = s.text(x + 16, y + 70, num.as_str(), 3, heat_colour(h));
    degree(s, end + 2, y + 70, 2, heat_colour(h));
    s.text(end + 12, y + 70, "C", 3, heat_colour(h));
    let mut lim = lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut lim,
        format_args!("{} {} C", lang::pick_one("granica", "limit").as_str(), crit / 10),
    );
    s.text(x + 200, y + 72, lim.as_str(), 1, pal().muted);
    let words = match h {
        0 => ("Hladno.", "Cool."),
        1 => ("Toplo, u redu.", "Warm, fine."),
        2 => ("Vruće: pogledaj ventilatore i prašinu.", "Hot: check the fans and the dust."),
        _ => ("Na granici: procesor sam usporava.", "At its limit: the processor slows down."),
    };
    s.text(x + 200, y + 88, lang::pick_one(words.0, words.1).as_str(), 1, heat_colour(h));
    // The last hour: 60 bars from 20 °C to the limit.
    let (gx, gy, gw, gh) = (x + 16, y + 112, w - 32, 128);
    s.frame(gx, gy, gw, gh, pal().line);
    let lo = 200u64;
    let hi = crit.max(lo + 10);
    for (i, v) in hour.iter().enumerate() {
        let v = *v as u64;
        if v == 0 {
            continue;
        }
        let bh = ((v.clamp(lo, hi) - lo) * (gh as u64 - 4) / (hi - lo)) as i32;
        let bx = gx + 2 + i as i32 * (gw - 4) / caretaker::HOUR as i32;
        s.rect(
            bx,
            gy + gh - 2 - bh,
            ((gw - 4) / caretaker::HOUR as i32 - 1).max(1),
            bh,
            heat_colour(caretaker::heat(v, crit)),
        );
    }
    s.text(
        gx + 4,
        gy + gh + 2,
        lang::pick_one("poslednji sat, jedan stubić u minutu", "the last hour, one bar a minute").as_str(),
        1,
        pal().muted,
    );
}

/// More pages of the Welcome window (round 8): 1 the pointer editor
/// (step 371).
static MORE_PAGE: AtomicU64 = AtomicU64::new(0);
const POINTER_EDITOR: u64 = 1;
/// Theme Central (step 439) and the time machine of looks (step 440).
const THEME_CENTRAL: u64 = 2;
const TIME_MACHINE: u64 = 3;
/// Theme Central's rows: the colour (its theme-file key number) and its
/// name. The look before the first change comes back with *Back*.
const TC_ROWS: [(u64, &str, &str); 10] = [
    (0, "Sto gore", "Desk, top"),
    (1, "Sto dole", "Desk, bottom"),
    (2, "Prozor", "Window"),
    (3, "Strana", "Page"),
    (4, "Mastilo", "Ink"),
    (5, "Tiho", "Muted"),
    (6, "Linija", "Line"),
    (7, "Naglasak", "Accent"),
    (11, "Naslov", "Title"),
    (12, "Slova naslova", "Title words"),
];
/// Sixteen colours to pick from: greys, Neo's teal, navy, lilac, the
/// Roots red, gold and green, orange and sand.
const TC_CHIPS: [u32; 16] = [
    0x000000, 0x404040, 0x808080, 0xC0C0C0, 0xFFFFFF, 0x1C3236, 0x5A8086, 0x0D6F78, 0x0A246A, 0x3A6EA5, 0x6A4FB0,
    0xC8102E, 0xF2B705, 0x1E8C3A, 0xFF5A1E, 0xF4E9D2,
];
const TC_Y: i32 = 44;
const TC_ROW: i32 = 17;
const TC_CHIP_X: i32 = 214;
/// The look on before Theme Central's first change.
static TC_BEFORE: AtomicU64 = AtomicU64::new(u64::MAX);
/// What a click on Theme Central hit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TcHit {
    Chip(usize, usize),
    Save,
    Back,
}
fn tc_field(p: &Palette, key: u64) -> u32 {
    match key {
        0 => p.wall_top,
        1 => p.wall_bottom,
        2 => p.window,
        3 => p.page,
        4 => p.ink,
        5 => p.muted,
        6 => p.line,
        7 => p.accent,
        11 => p.title,
        _ => p.title_ink,
    }
}

/// Theme Central (step 439): every colour of the look on now, a click on
/// a chip changes it live (the look becomes your own), *Save* writes it
/// as a theme file through Neo DOS, *Back* returns to the look before.
/// Easy on top; the theme file (step 224) is the power underneath.
/// Inspired by: the Appearance panel of Mac OS 8 (1997), Kaleidoscope
/// (Mac, 1990s), the Palette editor of Workbench Preferences (1985).
fn theme_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Centrala tema · Theme Central");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    for (r, (key, sr, en)) in TC_ROWS.iter().enumerate() {
        let ry = y + TC_Y + r as i32 * TC_ROW;
        let name = lang::pick_one(sr, en);
        s.text(x + 16, ry + 2, cut(name.as_str(), 14), 1, pal().ink);
        s.rect(x + 140, ry, 60, TC_ROW - 3, tc_field(pal(), *key));
        s.frame(x + 140, ry, 60, TC_ROW - 3, pal().line);
        for (k, c) in TC_CHIPS.iter().enumerate() {
            s.rect(x + TC_CHIP_X + 14 * k as i32, ry + 1, 12, TC_ROW - 5, *c);
        }
    }
    for (k, (sr, en)) in [("Sačuvaj", "Save"), ("Natrag", "Back")].iter().enumerate() {
        let (bx, by, bw, bh) = pe_button_at(k);
        let lit = k == 0;
        let (fill, ink) = if lit { (pal().accent, pal().page) } else { (pal().page, pal().ink) };
        s.rect(x + bx, y + by, bw, bh, fill);
        s.frame(x + bx, y + by, bw, bh, pal().line);
        lang::draw(s, x + bx + 8, y + by + 5, (*sr, *en), ink, ink);
    }
}

/// The time machine of looks (step 440): the systems by year; a click
/// turns the desk into that era, every function stays.
fn era_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Vremeplov izgleda · Time machine");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    lang::draw(s, x + 16, y + 42, ("Izaberi godinu.", "Pick a year."), pal().muted, pal().muted);
    let now = LOOK.load(Ordering::Relaxed);
    for (k, (year, look)) in neo_look::ERAS.iter().enumerate() {
        let (rx, ry) = era_cell((x, y), k);
        if *look == now {
            s.rect(rx - 3, ry - 3, LOOKS_COL - 8, LOOKS_ROW - 2, pal().tile);
        }
        let mut t = lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} ", year));
        let (sr, en) = LOOK_NAMES[*look as usize];
        t.push(lang::pick_one(sr, en).as_str());
        s.rect(rx, ry + 2, 8, 8, look_swatch(*look)[1]);
        s.frame(rx, ry + 2, 8, 8, pal().line);
        s.text(rx + 12, ry + 2, cut(t.as_str(), 16), 1, pal().ink);
    }
}
/// Eight rows of three columns, from the top left.
fn era_cell((x, y): (i32, i32), k: usize) -> (i32, i32) {
    (x + 16 + LOOKS_COL * (k / 8) as i32, y + 64 + LOOKS_ROW * (k % 8) as i32)
}
/// The editor's grid: its top left corner in the window and a cell's size.
const PE_X: i32 = 20;
const PE_Y: i32 = 46;
const PE_CELL: i32 = 10;
/// Its two buttons: Save and the drawn arrow back.
fn pe_button_at(k: usize) -> Rect {
    (WIN_W - 16 - 132 * (2 - k as i32), WIN_H - 42, 124, 26)
}
/// What a click on the editor hit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PeHit {
    Cell(usize, usize),
    Save,
    Reset,
}

/// The pointer editor (step 371): the grid, the pointer at 1x, 2x and 3x
/// on the page and on the desk's colour, Save and Reset.
/// Inspired by: the pointer editor of Workbench Preferences (Amiga, 1985).
fn pointer_page(s: &Screen, (x, y): (i32, i32), (w, wh): (i32, i32)) {
    frame(s, (x, y), (w, wh), "Uređivač pokazivača · Pointer editor");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    let (body, edge) = pointer_colours();
    for r in 0..19 {
        for c in 0..12 {
            let (cx, cy) = (x + PE_X + c as i32 * PE_CELL, y + PE_Y + r as i32 * PE_CELL);
            let fill = match arrow_cell(false, r, c) {
                b'#' => edge,
                b'o' => body,
                _ => mix(pal().page, pal().line, 1, 4),
            };
            s.rect(cx, cy, PE_CELL - 1, PE_CELL - 1, fill);
        }
    }
    s.frame(x + PE_X - 1, y + PE_Y - 1, 12 * PE_CELL + 1, 19 * PE_CELL + 1, pal().line);
    // The previews: 1x and 2x on the page, 3x on the desk's colour.
    let draw_at = |ox: i32, oy: i32, k: i32| {
        for r in 0..19 {
            for c in 0..12 {
                match arrow_cell(false, r, c) {
                    b'#' => s.rect(ox + c as i32 * k, oy + r as i32 * k, k, k, edge),
                    b'o' => s.rect(ox + c as i32 * k, oy + r as i32 * k, k, k, body),
                    _ => {}
                }
            }
        }
    };
    let px = x + 170;
    lang::draw(s, px, y + 44, ("Klik: prazno, ivica, telo.", "Click: clear, edge, body."), pal().muted, pal().muted);
    draw_at(px, y + 66, 1);
    draw_at(px + 24, y + 66, 2);
    s.rect(px + 64, y + 62, 48, 66, pal().wall_top);
    draw_at(px + 70, y + 66, 3);
    lang::draw(
        s,
        px,
        y + 140,
        ("Boje prate izgled (POINTER THEME).", "Colours follow the look (POINTER THEME)."),
        pal().muted,
        pal().muted,
    );
    for (k, (sr, en)) in [("Sačuvaj", "Save"), ("Strelica", "Arrow")].iter().enumerate() {
        let (bx, by, bw, bh) = pe_button_at(k);
        let lit = k == 0;
        let (fill, ink) = if lit { (pal().accent, pal().page) } else { (pal().page, pal().ink) };
        s.rect(x + bx, y + by, bw, bh, fill);
        s.frame(x + bx, y + by, bw, bh, pal().line);
        lang::draw(s, x + bx + 8, y + by + 5, (*sr, *en), ink, ink);
    }
}

fn welcome(s: &Screen, (x, y): (i32, i32)) {
    let (w, wh) = (WIN_W, WIN_H);
    let page = TOUR_PAGE.load(Ordering::Relaxed);
    if (1..=TOUR_PAGES).contains(&page) {
        return tour(s, (x, y), page);
    }
    if caretaker::PAGE.load(Ordering::Relaxed) != 0 {
        return caretaker_page(s, (x, y), (w, wh));
    }
    match MORE_PAGE.load(Ordering::Relaxed) {
        POINTER_EDITOR => return pointer_page(s, (x, y), (w, wh)),
        THEME_CENTRAL => return theme_page(s, (x, y), (w, wh)),
        TIME_MACHINE => return era_page(s, (x, y), (w, wh)),
        _ => {}
    }
    match EXTRA_PAGE.load(Ordering::Relaxed) {
        0 => {}
        1 => return notes_page(s, (x, y), (w, wh)),
        2 => return topics_page(s, (x, y), (w, wh), None),
        n => return topics_page(s, (x, y), (w, wh), Some(n as usize - 3)),
    }
    if REAPER_PAGE.load(Ordering::Relaxed) {
        reaper_page(s, (x, y), (w, wh));
        return;
    }
    if SYSINFO_PAGE.load(Ordering::Relaxed) {
        sysinfo_page(s, (x, y), (w, wh));
        return;
    }
    if RECNIK_PAGE.load(Ordering::Relaxed) {
        recnik_page(s, (x, y), (w, wh));
        return;
    }
    if LOOKS_PAGE.load(Ordering::Relaxed) {
        looks_page(s, (x, y), (w, wh));
        return;
    }
    if KIT_PAGE.load(Ordering::Relaxed) {
        kit_page(s, (x, y), (w, wh));
        return;
    }
    if ABOUT_PAGE.load(Ordering::Relaxed) {
        // About (the owner's report, 30.11.2026): the system, its build and
        // the kernel, as the kernel tells them (the same lines as VER).
        frame(s, (x, y), (w, wh), "O sistemu · About");
        s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
        if let Some((f, palette)) = resident_frame(0) {
            s.sprite(x + 20, y + 52, f, dijana::W, palette, 1);
        }
        s.text(x + 96, y + 50, "Neo Boing", 2, pal().accent);
        s.text(x + 96, y + 78, "Platinum OS", 2, pal().accent);
        let mut buf = [0u8; 256];
        let n = neo_rt::hardware(FOCUS, neo_rt::HW_VERSION, &mut buf).unwrap_or(0).min(buf.len());
        let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
        let mut row = y + 124;
        for line in text.lines() {
            // "Neo Boing Platinum OS 0.1-dev (test build D, C, A)": the
            // name is above, so from the version on.
            let line = line.strip_prefix("Neo Boing Platinum OS ").unwrap_or(line);
            for part in line.split(" (") {
                s.text(x + 24, row, part.trim_end_matches(')'), 1, pal().ink);
                row += 20;
            }
        }
        // Step 840: the motto, in the language of the desk.
        s.text(
            x + 24,
            row + 6,
            lang::pick("Retro, ali spreman za budućnost", "Retro but future ready").as_str(),
            1,
            pal().accent,
        );
        s.text(x + 24, row + 26, "Neo DOS · Dijana · GPLv3 · VER ALL", 1, pal().muted);
        return;
    }
    if HELP_PAGE.load(Ordering::Relaxed) {
        frame(s, (x, y), (w, wh), "Pomoć · Help");
        s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
        for (k, (line, _)) in HELP_CMDS.iter().enumerate() {
            let ry = help_top(y) + HELP_ROW * k as i32;
            // A small button in front of each line: it is clicked.
            s.rect(x + 16, ry + 3, 8, 8, pal().accent);
            // "TOUR     Obilazak · First steps": the command, then the words.
            let (cmd, words) = line.split_at(9);
            let after = s.text(x + 32, ry, cmd, 1, pal().ink);
            s.text(after, ry, lang::pick_joined(words).as_str(), 1, pal().ink);
        }
        let below = help_top(y) + HELP_ROW * HELP_CMDS.len() as i32 + 4;
        s.text(x + 16, below, lang::pick("Klik na red: izvrši", "Click a line: run it").as_str(), 1, pal().muted);
        // The owner's soft reset (2 December 2026), said in more than one
        // place: here, in Dijana's tips, in Neo DOS's HELP and the boot log.
        s.text(x + 16, below + 18, "Restart: Shift+Alt+Alt (Amiga) · Ctrl+Alt+Del", 1, pal().ink);
        s.text(x + 16, below + 36, "Vodič · Guide: guide/index.html (USB)", 1, pal().muted);
        return;
    }
    frame(s, (x, y), (w, wh), "Dobrodošli · Welcome");
    s.rect(x + 8, y + 36, w - 16, wh - 44, pal().page);
    // The logo: Dijana, then the name.
    if let Some((f, palette)) = resident_frame(0) {
        s.sprite(x + 20, y + 52, f, dijana::W, palette, 1);
    }
    s.text(x + 96, y + 50, "Neo Boing", 2, pal().accent);
    s.text(x + 96, y + 78, "Platinum OS", 2, pal().accent);
    // Step 899 (the owner, 18.12.2026): Dijana says hello and how to
    // start, no more words about who drew the window.
    s.text(x + 24, y + 124, "Zdravo! Ja sam Dijana, tvoja Neo drugarica.", 1, pal().ink);
    s.text(x + 24, y + 144, "Win taster: meni · F1: pomoć · Win+Shift+P: slika", 1, pal().ink);
    s.text(x + 24, y + 164, "Testiraš? U Neo DOS-u: TESTER KRENI", 1, pal().ink);
    s.text(x + 24, y + 194, "Hi! I am Dijana, your Neo companion.", 1, pal().muted);
    s.text(x + 24, y + 214, "Win key: menu · F1: help · Win+Shift+P: picture", 1, pal().muted);
    s.rect(x + 24, y + 232, 120, 2, pal().amber);
    welcome_check(s, (x, y));
}

fn tx_at() -> i32 {
    desk_w() - 210 + tile_off(0).0
}
/// The Clock's place before it is moved.
const TY0: i32 = 100;
fn ty_at() -> i32 {
    TY0 + tile_off(0).1
}
const TW: i32 = 170;
const TH: i32 = 214;

/// The clock face and the digits under it.
fn clock(s: &Screen, (h, m, sec): (i32, i32, i32)) {
    if flip_clock() {
        s.rect(tx_at() + 1, ty_at() + 26, TW - 2, TH - 27, pal().tile);
        flip_face(s, (h, m, sec));
        return;
    }
    let (cx, cy, r) = (tx_at() + TW / 2, ty_at() + 98, 62);
    s.disc(cx, cy, r, pal().page);
    s.ring(cx, cy, r, pal().ink);
    for i in 0..12 {
        let len = if i % 3 == 0 { 10 } else { 5 };
        let deg = i * 30;
        let (ox, oy) = (sin1000(deg), sin1000(deg + 90));
        s.line(
            cx + (r - 3) * ox / 1000,
            cy - (r - 3) * oy / 1000,
            cx + (r - 3 - len) * ox / 1000,
            cy - (r - 3 - len) * oy / 1000,
            2,
            pal().ink,
        );
    }
    hand(s, cx, cy, (h % 12) * 30 + m / 2, 34, 4, pal().ink);
    hand(s, cx, cy, m * 6, 50, 3, pal().ink);
    hand(s, cx, cy, sec * 6, 54, 1, pal().amber);
    s.disc(cx, cy, 3, pal().amber);
    let hms = [two(h), two(m), two(sec)];
    let digits = [hms[0][0], hms[0][1], b':', hms[1][0], hms[1][1], b':', hms[2][0], hms[2][1]];
    s.rect(cx - 34, ty_at() + TH - 26, 68, 18, pal().tile);
    s.text(cx - 32, ty_at() + TH - 24, core::str::from_utf8(&digits).unwrap_or(""), 1, pal().ink);
}

/// Dijana lives on the Bar, left of the layout switch, with her head above
/// its edge: like the Bar she stays in front of the windows, so they never
/// hide her.
const DOG_SCALE: i32 = 1;
fn dog_x_at() -> i32 {
    desk_w() - 200
}
fn dog_y_at() -> i32 {
    desk_h() - 50
}
fn dog_at() -> Rect {
    // One row more for her nod (step 384).
    (dog_x_at(), dog_y_at(), dijana::W * DOG_SCALE, dijana::H * DOG_SCALE + 1)
}
/// Her speech bubble, above and left of her, with its tail; also in front.
/// What the Neo menu's Help says, one after the other.
const HELP_TIPS: [(&str, &str); 5] = [
    (
        "Win+Tab: svi prozori, Alt+Tab: sledeći. Win+W: zatvori.",
        "Win+Tab: all windows, Alt+Tab: the next. Win+W: close.",
    ),
    ("Win+H umanji prozor, Win+F ceo ekran.", "Win+H minimizes, Win+F a whole screen."),
    ("Kucaj HELP u Neo DOS-u za komande.", "Type HELP in Neo DOS for the commands."),
    ("Shift+Alt+Alt restartuje, kao na Amigi.", "Shift+Alt+Alt restarts, as on the Amiga."),
    ("VER ALL kaže build za prijavu greške.", "VER ALL names the build for a report."),
];
static HELP_SAID: AtomicU64 = AtomicU64::new(0);

/// The most a speech bubble takes (its area to draw again): the bubble
/// itself is as wide as its text and wraps long lines, so nothing runs past
/// its edge (the S-172 test, 23 December 2026: "bre" and "Uf, vruće mi je"
/// went out of it). Its right edge and bottom stay where they were.
const BUBBLE_MAX_W: i32 = 480;
const BUBBLE_MAX_H: i32 = 12 + 12 + 4 * BUBBLE_LINE_H;
const BUBBLE_LINE_H: i32 = 18;
fn bubble_at() -> Rect {
    (dog_x_at() + 116 - BUBBLE_MAX_W, dog_y_at() - BUBBLE_MAX_H, BUBBLE_MAX_W, BUBBLE_MAX_H)
}

/// `text` broken at spaces into lines of at most `max` characters (a word
/// longer than that gets a line of its own); at most `room` lines go into
/// `out`, the count is returned.
fn wrap<'a>(text: &'a str, max: usize, out: &mut [&'a str], room: usize) -> usize {
    let mut n = 0;
    let mut rest = text.trim();
    while !rest.is_empty() && n < room.min(out.len()) {
        if rest.chars().count() <= max {
            out[n] = rest;
            return n + 1;
        }
        // The last space within `max` characters, or the first after.
        let mut cut = None;
        for (count, (i, c)) in rest.char_indices().enumerate() {
            if c == ' ' {
                if count <= max || cut.is_none() {
                    cut = Some(i);
                }
                if count > max {
                    break;
                }
            }
        }
        let Some(i) = cut else {
            out[n] = rest;
            return n + 1;
        };
        out[n] = &rest[..i];
        n += 1;
        rest = rest[i..].trim_start();
    }
    n
}
/// How close the pointer comes before she sniffs at it.
const SNIFF_REACH: i32 = 48;
/// She falls asleep after this long without the pointer moving.
const SLEEP_AFTER_MS: i32 = 30_000;
/// How long a speech bubble stays.
const SAY_MS: i32 = 7_000;
/// How long her good night stays on the screen before the desk goes.
const GOOD_NIGHT_MS: i32 = 1_500;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mood {
    Idle,
    Sniff,
    Sleep,
}

/// The first resident: which animation, which frame, and what she says.
/// The resident on the Bar (steps 620 to 623): 0 Dijana, 1 the Mangalica
/// piglet, 2 the Cat, 3 the Chimpanzee, 4 none. Kept by Neo DOS in
/// `ENVARC:resident` (`RESIDENT <name>`, View › Resident).
/// Inspired by: Neko (Mac, 1989), the Office Assistants (1997), without
/// their ads or data: ours only live on the desk.
static RESIDENT: AtomicU64 = AtomicU64::new(0);
/// A frame of the resident now: its pixels and colours; None with no
/// resident.
fn resident_frame(frame: usize) -> Option<(&'static [u8], &'static [u32])> {
    use neo_gfx::residents;
    let r = match RESIDENT.load(Ordering::Relaxed) {
        0 => return Some((&dijana::FRAMES[frame][..], &dijana::PALETTE[..])),
        1 => &residents::PIGLET,
        2 => &residents::CAT,
        3 => &residents::CHIMP,
        _ => return None,
    };
    Some((&r.frames[frame % 12][..], r.palette))
}
/// The logo follows the resident (step 624): its head on the Bar's Neo
/// button; with none, the NB monogram.
fn resident_head(s: &Screen, (x, y): (i32, i32)) {
    use neo_gfx::residents;
    let r = match RESIDENT.load(Ordering::Relaxed) {
        0 => return s.sprite(x, y, &dijana::HEAD, dijana::HEAD_W, &dijana::PALETTE, 1),
        1 => &residents::PIGLET,
        2 => &residents::CAT,
        3 => &residents::CHIMP,
        _ => {
            s.rect(x + 2, y + 2, 24, 18, pal().accent);
            s.text(x + 6, y + 7, "NB", 1, pal().page);
            return;
        }
    };
    s.sprite(x, y, r.head, dijana::HEAD_W, r.palette, 1);
}

struct Dijana {
    mood: Mood,
    frame: usize,
    /// Pingpong direction for the sniff (+1 or -1).
    step: isize,
    /// Time left on this frame.
    left_ms: i32,
    /// Time since the pointer last moved.
    still_ms: i32,
    /// Two lines (Serbian, English) and how long they stay.
    says: Option<(&'static str, &'static str)>,
    say_ms: i32,
    /// What she was to say while the desk was locked (step 768): kept
    /// out of sight and said once it is open.
    held: Option<(&'static str, &'static str)>,
    /// Woken by Help or the Neo menu: she sniffs about this long.
    awake_ms: i32,
}

impl Dijana {
    fn new() -> Dijana {
        let mut d = Dijana {
            mood: Mood::Idle,
            frame: 0,
            step: 1,
            left_ms: 0,
            still_ms: 0,
            says: None,
            say_ms: 0,
            held: None,
            awake_ms: 0,
        };
        d.set(Mood::Idle);
        // She speaks up by herself at start-up.
        d.say("Zdravo! Ja sam Dijana.", "Hello! I'm Dijana. Welcome.");
        d
    }

    fn range(mood: Mood) -> (usize, usize) {
        match mood {
            Mood::Idle => dijana::IDLE,
            Mood::Sniff => dijana::SNIFF,
            Mood::Sleep => dijana::SLEEP,
        }
    }

    fn set(&mut self, mood: Mood) {
        self.mood = mood;
        self.frame = Self::range(mood).0;
        self.step = 1;
        self.left_ms = dijana::DURATION_MS[self.frame] as i32;
    }

    /// One pixel down on the beat while a record plays, unless she sleeps.
    fn nod(&self) -> i32 {
        if self.mood == Mood::Sleep {
            0
        } else {
            roots::nod()
        }
    }

    fn say(&mut self, sr: &'static str, en: &'static str) {
        if LOCK_ON.load(Ordering::Relaxed) {
            // Hidden on the lock screen (step 768): only how many wait.
            self.held = Some((sr, en));
            LOCK_HELD.fetch_add(1, Ordering::Relaxed);
            return;
        }
        self.says = Some((sr, en));
        self.say_ms = SAY_MS;
    }

    /// She wakes up and sniffs about (Help and the Neo menu: the owner saw
    /// her stand still, 30.11.2026).
    fn wake(&mut self) {
        self.still_ms = 0;
        self.awake_ms = 3000;
        if self.mood != Mood::Sniff {
            self.set(Mood::Sniff);
        }
    }

    /// Time passes; returns the area to draw again, if anything changed.
    fn tick(&mut self, ms: i32) -> Option<Rect> {
        let mut dirty = None;
        self.still_ms = self.still_ms.saturating_add(ms);
        if self.awake_ms > 0 {
            self.awake_ms -= ms;
            if self.awake_ms <= 0 && self.mood == Mood::Sniff {
                self.set(Mood::Idle);
                dirty = Some(dog_at());
            }
        }
        if self.mood != Mood::Sleep && self.still_ms >= SLEEP_AFTER_MS {
            self.set(Mood::Sleep);
            dirty = Some(dog_at());
        }
        if !LOCK_ON.load(Ordering::Relaxed) {
            if let Some(said) = self.held.take() {
                // The desk is open: what waited is said now.
                LOCK_HELD.store(0, Ordering::Relaxed);
                self.says = Some(said);
                self.say_ms = SAY_MS;
                dirty = Some(union(dirty.unwrap_or(bubble_at()), bubble_at()));
            }
        }
        if self.says.is_some() {
            self.say_ms -= ms;
            if self.say_ms <= 0 {
                self.says = None;
                dirty = Some(union(dirty.unwrap_or(bubble_at()), bubble_at()));
            }
        }
        self.left_ms -= ms;
        if self.left_ms <= 0 {
            let (first, last) = Self::range(self.mood);
            self.frame = if self.mood == Mood::Sniff {
                // There and back.
                if (self.frame == last && self.step > 0) || (self.frame == first && self.step < 0) {
                    self.step = -self.step;
                }
                (self.frame as isize + self.step) as usize
            } else if self.frame >= last {
                first
            } else {
                self.frame + 1
            };
            self.left_ms = dijana::DURATION_MS[self.frame] as i32;
            dirty = Some(union(dirty.unwrap_or(dog_at()), dog_at()));
        }
        dirty
    }

    /// The pointer moved (and maybe clicked on her): she wakes, sniffs when
    /// it is close, answers a click. Returns the area to draw again.
    fn pointer(&mut self, (px, py): (i32, i32), clicked: bool) -> Option<Rect> {
        self.still_ms = 0;
        let (x, y, w, h) = dog_at();
        let r = SNIFF_REACH;
        let near = (x - r..x + w + r).contains(&px) && (y - r..y + h + r).contains(&py);
        let on = (x..x + w).contains(&px) && (y..y + h).contains(&py);
        let mut dirty = None;
        let mood = match (self.mood, near) {
            (_, true) => Mood::Sniff,
            (Mood::Sniff, false) if self.awake_ms > 0 => Mood::Sniff,
            (Mood::Sniff | Mood::Sleep, false) => Mood::Idle,
            (m, false) => m,
        };
        if mood != self.mood {
            self.set(mood);
            dirty = Some(dog_at());
        }
        if clicked && on {
            // The owner (30 December 2026): "Vau" and the Serbian "Av" in turn.
            let av = BARK_AV.fetch_xor(true, Ordering::Relaxed);
            if av {
                self.say("Av! Pomoć: kucaj HELP u Neo DOS-u.", "Woof! For help, type HELP in Neo DOS.");
            } else {
                self.say("Vau! Pomoć: kucaj HELP u Neo DOS-u.", "Woof! For help, type HELP in Neo DOS.");
            }
            dirty = Some(union(dirty.unwrap_or(bubble_at()), bubble_at()));
        }
        dirty
    }

    /// The words for a tip after an error, if `kind` is one she knows.
    fn tip_words(kind: u64) -> Option<(&'static str, &'static str)> {
        Some(match kind {
            neo_rt::TIP_UNKNOWN_COMMAND => {
                ("Ne znam tu reč. HELP kaže sve reči.", "Not a command. HELP lists them all.")
            }
            neo_rt::TIP_NO_FILE => ("Nema tog fajla. DIR kaže šta ima.", "No such file. DIR shows the files."),
            neo_rt::TIP_PROGRAM_STOPPED => {
                ("Program je pao, ali sve ostalo radi.", "A program crashed; the rest is fine.")
            }
            neo_rt::TIP_DESK_BACK => {
                ("Radna površina je bila stala. Vratila sam je.", "The desk had stopped. I brought it back.")
            }
            neo_rt::TIP_PROGRAM_FAILED => ("Taj program je završio sa greškom.", "That program ended with an error."),
            _ => return None,
        })
    }

    /// After an error: she wakes up and gives a tip. Returns the area to
    /// draw again, or None for a kind she does not know.
    fn tip(&mut self, kind: u64) -> Option<Rect> {
        let (sr, en) = Self::tip_words(kind)?;
        self.still_ms = 0;
        if self.mood == Mood::Sleep {
            self.set(Mood::Idle);
        }
        self.say(sr, en);
        Some(union(dog_at(), bubble_at()))
    }

    /// The system is shutting down: she says good night and curls up.
    fn good_night(&mut self) -> Rect {
        self.set(Mood::Sleep);
        self.say("Laku noć! Vidimo se sutra.", "Good night! See you tomorrow.");
        union(dog_at(), bubble_at())
    }

    fn draw(&self, s: &Screen) {
        // She nods to the beat while the Gramophone plays (step 384).
        let y = dog_y_at() + self.nod();
        // The resident picked (steps 620 to 623): Dijana, the piglet, the
        // Cat or the Chimpanzee, in the same frames; none shows only her
        // words.
        if let Some((f, palette)) = resident_frame(self.frame) {
            s.sprite(dog_x_at(), y, f, dijana::W, palette, DOG_SCALE);
        }
        if RESIDENT.load(Ordering::Relaxed) == 0 {
            roots::dijana_over(s, (dog_x_at(), y), self.frame);
            let off = neo_gfx::dijana_roots::OFFSET;
            srbija::dijana_over(s, (dog_x_at(), y), off[self.frame % off.len()]);
        }
        if let Some((sr, en)) = self.says {
            let (mx, my, mw, mh) = bubble_at();
            let max = ((mw - 20) / 8) as usize;
            let one = lang::one(sr, en);
            // Up to four lines: one language wrapped, or Serbian (ink) over
            // English (muted), two lines each.
            let mut lines: [(&str, bool); 4] = [("", false); 4];
            let mut n = 0;
            let mut part = [""; 4];
            match &one {
                Some(t) => {
                    let k = wrap(t.as_str(), max, &mut part, 4);
                    for &l in &part[..k] {
                        lines[n] = (l, false);
                        n += 1;
                    }
                }
                None => {
                    for (text, muted) in [(sr, false), (en, true)] {
                        let k = wrap(text, max, &mut part, 2);
                        for &l in &part[..k] {
                            lines[n] = (l, muted);
                            n += 1;
                        }
                    }
                }
            }
            let widest = lines[..n].iter().map(|(l, _)| neo_gfx::text_width(l, 1)).max().unwrap_or(0);
            let bw = (widest + 20).clamp(140, mw);
            let body = n as i32 * BUBBLE_LINE_H + 12;
            let (bx, by) = (mx + mw - bw, my + mh - body - 12);
            s.rect(bx, by, bw, body, pal().page);
            s.frame(bx, by, bw, body, pal().ink);
            // The tail points down to her head.
            for d in 0..10 {
                s.rect(bx + bw - 60 + d, by + body - 1 + d, 12 - d, 1, pal().page);
                s.put(bx + bw - 60 + d, by + body - 1 + d, pal().ink);
                s.put(bx + bw - 48, by + body - 1 + d, pal().ink);
            }
            for (k, (l, muted)) in lines[..n].iter().enumerate() {
                let ink = if *muted { pal().muted } else { pal().ink };
                s.text(bx + 10, by + 6 + k as i32 * BUBBLE_LINE_H, l, 1, ink);
            }
        }
    }
}

/// Set in the owner of a program's second window (a card).
const CARD_OWNER: u64 = 1 << 62;

/// The windows, and dragging them: which one the pointer holds and where.
struct Desk {
    windows: [Option<Window>; MAX_WINDOWS],
    /// The window being dragged, where it is going, and where the pointer
    /// grabbed it.
    grab: Option<(usize, (i32, i32), (i32, i32))>,
    /// The program whose window the left button went down in, and where
    /// its inside begins (step 617).
    inside: Option<(Handle, (i32, i32))>,
    /// The window that asked for the colour of the next click (K39).
    pick: Option<u64>,
    /// The window that wants to know where the pointer goes, and the place
    /// it heard last (step 1681).
    moves: Option<(u64, (i32, i32))>,
    buttons: u64,
    /// A title and an event port waiting for their window, and who sent
    /// them.
    title: Option<(u64, [u8; 8])>,
    events: Option<(u64, neo_rt::Handle)>,
    /// The event port typed keys go to, if a program's window has the
    /// focus; otherwise they go to the console (Neo DOS).
    focus: Option<neo_rt::Handle>,
    /// The next window's place in the Bar's list.
    seq: u32,
    /// Windows whose memory was given back.
    freed: u64,
    /// A window that is a screen of its own (step 128), if one is.
    screen: Option<ProgramScreen>,
    /// A window sliding to or from the Bar (step 129).
    slide: Option<Slide>,
    /// A closed window's shrinking outline: where it was, and the frame.
    vanish: Option<(Rect, i32)>,
    /// The Welcome window's picture, kept while it is closed.
    welcome_pic: *mut u32,
    /// The window being resized by an edge or corner (step 139): which,
    /// the edges (1 right, 2 bottom), the pointer and the size it started at.
    sizing: Option<(usize, u8, (i32, i32), (i32, i32))>,
    /// The last press on a title bar: the window's number and the turn of
    /// the loop, for a double click (step 139).
    last_title: Option<(u32, u32)>,
    /// The icon clicked last and when (step 228), for the double click.
    last_icon: Option<(u32, u32)>,
    /// The desk thing clicked last and when (step 1411), for a double click.
    last_thing: Option<(usize, u32)>,
    /// The last press on a window's button on the Bar, the same way, so a
    /// double click there works as one on the title bar.
    last_bar: Option<(u32, u32)>,
    /// Turns of the main loop (about 20 ms each).
    turns: u32,
}

impl Desk {
    /// The topmost window under the point, if any.
    fn hit(&self, (px, py): (i32, i32)) -> Option<usize> {
        (0..MAX_WINDOWS).rev().find(|&i| {
            self.windows[i].is_some_and(|w| {
                let ((x, y), (ww, wh)) = (w.at, w.shown());
                !w.hidden && !self.is_screen(&w) && (x..x + ww).contains(&px) && (y..y + wh).contains(&py)
            })
        })
    }

    /// Neo DOS's window (the terminal's), if it is on the desk.
    /// Neo DOS in front with `cmd` typed on a fresh line (Ctrl+X first),
    /// as a menu item does; the area to draw again.
    fn run_dos(&mut self, cmd: &str) -> Option<Rect> {
        run_dos(self, &[cmd])
    }

    /// Neo DOS is not open on the desk: put away (its X, or the start's
    /// `neo.dos=menu`), on the Bar, or an icon. Menu items then run their
    /// command quietly (owner, 2026-12-27).
    fn dos_quiet(&self) -> bool {
        self.neodos().and_then(|i| self.windows[i]).is_some_and(|w| w.hidden || w.icon)
    }

    fn neodos(&self) -> Option<usize> {
        self.windows.iter().position(|w| w.is_some_and(|w| w.content.is_some() && w.title.starts_with(b"Neo DOS")))
    }

    /// The tour's button under the point, if the tour is in front there.
    /// The Welcome window drawn again where it is, not raised (the
    /// Gadgets tab's ProgressBar moves).
    fn refresh_welcome(&mut self) -> Option<Rect> {
        let w = self.windows.iter_mut().flatten().find(|w| w.content.is_none() && !w.hidden)?;
        w.stale = true;
        Some(w.area())
    }

    /// The Welcome window's top left corner, if it is in front at `p`.
    fn welcome_at(&self, p: (i32, i32)) -> Option<(i32, i32)> {
        Some(self.windows[self.hit(p)?].filter(|w| w.content.is_none())?.at)
    }

    /// A click in the Caretaker (steps 207 to 209): a tab, or a row's button.
    fn care_click(&self, (px, py): (i32, i32)) -> Option<CareHit> {
        let tab = caretaker::PAGE.load(Ordering::Relaxed);
        if tab == 0 || TOUR_PAGE.load(Ordering::Relaxed) != 0 {
            return None;
        }
        let (x, y) = self.welcome_at((px, py))?;
        if (y + 40..y + 60).contains(&py) {
            return (0..CARE_TABS.len())
                .find(|&k| (x + care_tab_x(k)..x + care_tab_x(k) + 120).contains(&px))
                .map(CareHit::Tab);
        }
        if tab != 1 {
            return None;
        }
        let i = (py - care_rows_top(y) + 2).div_euclid(CARE_ROW);
        let k = CARE_BUTTONS.iter().position(|(bx, bw)| (x + bx..x + bx + bw).contains(&px))?;
        let mut buf = [0u8; 4096];
        let n = neo_rt::hardware(FOCUS, neo_rt::HW_TASKS, &mut buf).unwrap_or(0).min(buf.len());
        let (rows, count) = caretaker::tasks(core::str::from_utf8(&buf[..n]).unwrap_or(""));
        if !(0..count as i32).contains(&i) {
            return None;
        }
        let t = rows[i as usize];
        (k == 2 || t.kind == 0).then_some(CareHit::Row(t, k))
    }

    /// A *Coming from* button on the tour's last page (step 367).
    fn from_button(&self, (px, py): (i32, i32)) -> Option<usize> {
        if TOUR_PAGE.load(Ordering::Relaxed) != TOUR_PAGES {
            return None;
        }
        let (x, y) = self.welcome_at((px, py))?;
        (0..FROM_NAMES.len()).find(|&k| {
            let (bx, by, bw, bh) = from_button_at(k);
            (x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)
        })
    }

    /// A click on *This page did not help* (step 369): the open topic.
    fn not_helped_click(&self, (px, py): (i32, i32)) -> Option<usize> {
        let open = EXTRA_PAGE.load(Ordering::Relaxed);
        if open < 3 || TOUR_PAGE.load(Ordering::Relaxed) != 0 {
            return None;
        }
        let (x, y) = self.welcome_at((px, py))?;
        let below = topics_top(0) + TOPIC_ROW * neo_rt::help::TOPICS.len() as i32 + 4;
        let (bx, by, bw, bh) = not_helped_at(below);
        ((x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)).then_some(open as usize - 3)
    }

    /// A click on Help for the whole system (step 366): the topic and the
    /// button (None for its name: Learn it).
    fn topic_click(&self, (px, py): (i32, i32)) -> Option<(usize, Option<usize>)> {
        if EXTRA_PAGE.load(Ordering::Relaxed) < 2 || TOUR_PAGE.load(Ordering::Relaxed) != 0 {
            return None;
        }
        let (x, y) = self.welcome_at((px, py))?;
        let i = (py - topics_top(y) + 2).div_euclid(TOPIC_ROW);
        if !(0..neo_rt::help::TOPICS.len() as i32).contains(&i) || !(x + 10..x + WIN_W - 10).contains(&px) {
            return None;
        }
        let b = (0..3).find(|&k| (x + topic_button_x(k)..x + topic_button_x(k) + 66).contains(&px));
        Some((i as usize, b))
    }

    /// Whether the point is on the tour's *Do not show again* box.
    /// Whether the point is on the Welcome page's *Do not show at the
    /// start* box.
    fn welcome_check(&self, (px, py): (i32, i32)) -> bool {
        if !welcome_plain() {
            return false;
        }
        let Some(w) = self.hit((px, py)).and_then(|i| self.windows[i]).filter(|w| w.content.is_none()) else {
            return false;
        };
        let (x, y) = w.at;
        let (bx, by, bw, bh) = welcome_check_at();
        (x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)
    }

    fn tour_check(&self, (px, py): (i32, i32)) -> bool {
        if TOUR_PAGE.load(Ordering::Relaxed) == 0 {
            return false;
        }
        let Some(w) = self.hit((px, py)).and_then(|i| self.windows[i]).filter(|w| w.content.is_none()) else {
            return false;
        };
        let (x, y) = w.at;
        let (bx, by, bw, bh) = tour_check_at();
        (x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)
    }

    fn tour_button(&self, (px, py): (i32, i32)) -> Option<TourButton> {
        if TOUR_PAGE.load(Ordering::Relaxed) == 0 {
            return None;
        }
        let w = self.windows[self.hit((px, py))?].filter(|w| w.content.is_none())?;
        let (x, y) = w.at;
        [TourButton::ShowMe, TourButton::Skip, TourButton::Next].into_iter().find(|&b| {
            let (bx, by, bw, bh) = tour_button_at(b);
            (x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)
        })
    }

    /// The Grim Reaper's button under the point (step 490), if its window
    /// is in front there.
    fn reaper_button(&self, (px, py): (i32, i32)) -> Option<(usize, ReaperButton)> {
        if !REAPER_PAGE.load(Ordering::Relaxed) {
            return None;
        }
        let i = self.hit((px, py))?;
        let w = self.windows[i].filter(|w| w.content.is_none())?;
        let (x, y) = w.at;
        REAPER_BUTTONS
            .into_iter()
            .find(|&b| {
                let (bx, by, bw, bh) = reaper_button_at(b);
                (x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)
            })
            .map(|b| (i, b))
    }

    /// The Help page's line under the point, if the Help page is in front
    /// there.
    fn help_line(&self, (px, py): (i32, i32)) -> Option<usize> {
        if !HELP_PAGE.load(Ordering::Relaxed) {
            return None;
        }
        let w = self.windows[self.hit((px, py))?].filter(|w| w.content.is_none())?;
        let (x, y) = w.at;
        let k = (py - help_top(y) + 4).div_euclid(HELP_ROW);
        ((x + 12..x + WIN_W - 12).contains(&px) && (0..HELP_CMDS.len() as i32).contains(&k)).then_some(k as usize)
    }

    /// The Welcome window at `p`, when it shows the Neo Kit (step 222):
    /// its top left corner.
    /// What is under the pointer, for the reader line (step 156): its
    /// kind and its name, in the desk's language.
    fn describe(&self, p: (i32, i32), dog_area: Rect) -> lang::Txt {
        let inside = |(x, y, w, h): Rect| (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1);
        let mut t = lang::Txt::new();
        let pair = |t: &mut lang::Txt, sr: &str, en: &str, name: &str| {
            t.push(lang::pick(sr, en).as_str());
            if !name.is_empty() {
                t.push(": ");
                t.push(name);
            }
        };
        if mbar_on() && p.1 < desk_top() {
            if let Some(i) = mbar_title_at(p) {
                let (sr, en) = MBAR[i].0;
                pair(&mut t, "Meni", "Menu", lang::pick(sr, en).as_str());
            } else {
                pair(&mut t, "Traka menija", "Menu bar", "");
            }
            return t;
        }
        if let Some(i) = self.hit(p) {
            let w = self.windows[i].unwrap_or_else(|| unreachable!());
            let name = lang::pick_joined(task_name(&w));
            let (x, y) = w.at;
            let ww = w.shown().0;
            let near = |(cx, cy): (i32, i32)| (p.0 - x - cx).abs() <= 7 && (p.1 - y - cy).abs() <= 7;
            if near(close_dot(ww)) {
                pair(&mut t, "Dugme", "Button", lang::pick("Zatvori", "Close").as_str());
            } else if near(min_dot(ww)) {
                pair(&mut t, "Dugme", "Button", lang::pick("U Traku", "To the Bar").as_str());
            } else if near(zoom_dot(ww)) {
                pair(&mut t, "Dugme", "Button", lang::pick("Najveći", "Full size").as_str());
            } else if p.1 < y + TITLE_H {
                pair(&mut t, "Naslov prozora", "Window title", name.as_str());
            } else {
                pair(&mut t, "Prozor", "Window", name.as_str());
            }
            return t;
        }
        if inside(dog_area) {
            pair(&mut t, "Dijana, stanar", "Dijana, the resident", "");
        } else if inside(neo_box_at()) {
            pair(&mut t, "Dugme", "Button", lang::pick("Neo meni", "Neo menu").as_str());
        } else if inside(time_box_at()) {
            let (h, m, _) = time().unwrap_or((0, 0, 0));
            let mut hm = lang::Txt::new();
            let _ = core::fmt::Write::write_fmt(&mut hm, format_args!("{:02}:{:02}", h, m));
            pair(&mut t, "Sat", "Clock", hm.as_str());
        } else if inside(look_box_at()) {
            let (sr, en) = LOOK_NAMES[next_look() as usize];
            pair(&mut t, "Sledeći izgled", "Next look", lang::pick(sr, en).as_str());
        } else if inside(layout_box_at()) {
            pair(&mut t, "Raspored tastature", "Keyboard layout", "");
        } else if inside(lang_box_at()) {
            pair(&mut t, "Jezik", "Language", "");
        } else if mini::hit(p).is_some() {
            pair(
                &mut t,
                "Mini plejer: točkić menja jačinu, desni klik kožu",
                "Mini player: the wheel sets the volume, a right click the skin",
                "",
            );
        } else if let Some(i) = task_at(&self.windows, p) {
            let name = self.windows[i].map_or_else(lang::Txt::new, |w| lang::pick_joined(task_name(&w)));
            pair(&mut t, "Dugme na Traci", "Bar button", name.as_str());
        } else if inside(calc_at()) {
            pair(&mut t, "Kalkulator", "Calculator", "");
        } else if inside(anim::at()) && anim::ON.load(Ordering::Relaxed) {
            let (sr, en) = anim::name();
            pair(&mut t, sr, en, "");
        } else if p.1 >= desk_h() - 40 {
            pair(&mut t, "Traka", "Bar", "");
        } else {
            pair(&mut t, "Radni sto", "Desk", "");
        }
        t
    }

    /// A click in the pointer editor (step 371).
    fn pointer_click(&self, (px, py): (i32, i32)) -> Option<PeHit> {
        if MORE_PAGE.load(Ordering::Relaxed) != POINTER_EDITOR || TOUR_PAGE.load(Ordering::Relaxed) != 0 {
            return None;
        }
        let (x, y) = self.welcome_at((px, py))?;
        let (c, r) = ((px - x - PE_X).div_euclid(PE_CELL), (py - y - PE_Y).div_euclid(PE_CELL));
        if (0..12).contains(&c) && (0..19).contains(&r) {
            return Some(PeHit::Cell(r as usize, c as usize));
        }
        [PeHit::Save, PeHit::Reset].into_iter().enumerate().find_map(|(k, hit)| {
            let (bx, by, bw, bh) = pe_button_at(k);
            ((x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)).then_some(hit)
        })
    }

    /// A click on Theme Central (step 439).
    fn theme_click(&self, (px, py): (i32, i32)) -> Option<TcHit> {
        if MORE_PAGE.load(Ordering::Relaxed) != THEME_CENTRAL || TOUR_PAGE.load(Ordering::Relaxed) != 0 {
            return None;
        }
        let (x, y) = self.welcome_at((px, py))?;
        let (r, k) = ((py - y - TC_Y).div_euclid(TC_ROW), (px - x - TC_CHIP_X).div_euclid(14));
        if (0..TC_ROWS.len() as i32).contains(&r) && (0..TC_CHIPS.len() as i32).contains(&k) {
            return Some(TcHit::Chip(r as usize, k as usize));
        }
        [TcHit::Save, TcHit::Back].into_iter().enumerate().find_map(|(k, hit)| {
            let (bx, by, bw, bh) = pe_button_at(k);
            ((x + bx..x + bx + bw).contains(&px) && (y + by..y + by + bh).contains(&py)).then_some(hit)
        })
    }

    /// A click on the time machine (step 440): the era's look.
    fn era_click(&self, (px, py): (i32, i32)) -> Option<u64> {
        if MORE_PAGE.load(Ordering::Relaxed) != TIME_MACHINE || TOUR_PAGE.load(Ordering::Relaxed) != 0 {
            return None;
        }
        let (x, y) = self.welcome_at((px, py))?;
        let (c, r) = ((px - x - 16).div_euclid(LOOKS_COL), (py - y - 64 + 3).div_euclid(LOOKS_ROW));
        let k = c * 8 + r;
        ((0..3).contains(&c) && (0..8).contains(&r) && (0..neo_look::ERAS.len() as i32).contains(&k))
            .then(|| neo_look::ERAS[k as usize].1)
    }

    fn kit_window(&self, p: (i32, i32)) -> Option<(i32, i32)> {
        if !KIT_PAGE.load(Ordering::Relaxed) {
            return None;
        }
        Some(self.windows[self.hit(p)?].filter(|w| w.content.is_none())?.at)
    }

    /// A click on the Neo Kit page: a tab, a column title (sorts), a row
    /// (chooses it) or the scroll bar. True when the page must be drawn.
    fn kit_click(&self, p: (i32, i32)) -> bool {
        let Some((x, y)) = self.kit_window(p) else { return false };
        if let Some(t) = kit::tab_at(x + 12, y + 36, &kit_tabs(), p) {
            return KIT_TAB.swap(t as u64, Ordering::Relaxed) != t as u64;
        }
        if KIT_TAB.load(Ordering::Relaxed) != 0 {
            return false;
        }
        let r = kit_list_at((x, y));
        let (view, order) = kit_state();
        match view.hit(&kit::Demo, r, order.len(), p) {
            Some(hit) => view.press(&kit::Demo, order, hit, kit::ListView::visible(r.3)),
            None => false,
        }
    }

    /// The wheel over the Neo Kit's list: three rows a step.
    fn kit_wheel(&self, p: (i32, i32), steps: i64) -> bool {
        if self.kit_window(p).is_none() || KIT_TAB.load(Ordering::Relaxed) != 0 {
            return false;
        }
        let (view, order) = kit_state();
        let visible = kit::ListView::visible(WIN_H - 44 - kit::TAB_H);
        view.scroll(-3 * steps, order.len(), visible);
        true
    }

    /// The look chooser's row under the point (step 438): the look.
    fn look_line(&self, (px, py): (i32, i32)) -> Option<u64> {
        if !LOOKS_PAGE.load(Ordering::Relaxed) {
            return None;
        }
        let w = self.windows[self.hit((px, py))?].filter(|w| w.content.is_none())?;
        let (x, y) = w.at;
        let row = (py - looks_top(y) + 3).div_euclid(LOOKS_ROW);
        let col = (px - x - 12).div_euclid(LOOKS_COL);
        let k = col * LOOKS_PER_COL as i32 + row;
        ((x + 12..x + WIN_W - 12).contains(&px)
            && (0..LOOKS_PER_COL as i32).contains(&row)
            && (0..LOOKS as i32).contains(&k))
        .then(|| LOOK_ORDER[k as usize])
    }

    /// Whether window `w` is a screen just now.
    fn is_screen(&self, w: &Window) -> bool {
        self.screen.is_some_and(|sc| sc.seq == w.seq)
    }

    fn index_of(&self, seq: u32) -> Option<usize> {
        self.windows.iter().position(|w| w.is_some_and(|w| w.seq == seq))
    }

    /// Makes every stale window picture again (step 127).
    fn refresh(&mut self) {
        for w in self.windows.iter_mut().flatten() {
            w.refresh();
        }
    }

    /// Makes window `i` a screen of its own, in front (step 128); a screen
    /// that was there becomes a window again. Returns the area to draw.
    fn make_screen(&mut self, i: usize) -> Option<Rect> {
        let w = self.windows[i]?;
        self.screen = Some(ProgramScreen { seq: w.seq, y: 0, grab: None, glide: None });
        if let Some(wi) = self.windows[i].as_mut() {
            wi.hidden = false;
        }
        self.grab = None;
        self.set_focus(w.content.and_then(|c| c.events));
        Some(full_at())
    }

    /// `WINDOW_FULL` (step 1665): window `i` as large as the screen under
    /// the title's row, at its real size; or a window again.
    fn full_screen(&mut self, i: usize, on: bool) -> Option<Rect> {
        let w = self.windows[i]?;
        let is = w.before.is_some() && self.screen.is_some_and(|sc| sc.seq == w.seq);
        if is == on || w.content.is_none() {
            return None;
        }
        // Another program's screen is a window again first.
        self.unmake_screen();
        if on {
            if let Some(w) = self.windows[i].as_mut() {
                // A program's own size, or it would stay as large as the
                // screen after.
                w.before = Some((w.at, w.view.or(w.content.map(|c| (c.w, c.h)))));
                w.view = Some((desk_w().min(FULL.0), (desk_h() - TITLE_H).min(FULL.1)));
                (w.widget, w.icon) = (false, false);
                // What it draws is drawn again where its window is.
                w.at = (0, 0);
            }
            self.sized(i);
            return self.make_screen(i);
        }
        Some(full_at())
    }

    /// The screen becomes a window again, where it was.
    fn unmake_screen(&mut self) -> Rect {
        let seq = self.screen.take().map(|sc| sc.seq);
        // A program that asked for the whole screen is as it was (step 1665).
        if let Some(i) = seq.and_then(|s| self.index_of(s)) {
            if let Some((at, view)) = self.windows[i].as_mut().and_then(|w| w.before.take()) {
                if let Some(w) = self.windows[i].as_mut() {
                    (w.at, w.view) = (at, view);
                }
                self.sized(i);
            }
        }
        full_at()
    }

    /// Brings the screen to the front, or sends it behind the desk
    /// (Win+M, the depth box; `front` None toggles).
    fn screen_to(&mut self, front: Option<bool>) -> Option<Rect> {
        let sc = self.screen.as_mut()?;
        let to_front = front.unwrap_or(sc.y >= desk_h() || sc.glide.is_some_and(|g| g.1 >= desk_h()));
        let to = if to_front { 0 } else { desk_h() };
        sc.grab = None;
        // It slides there (E23), eased; with Off or reduced motion it is
        // just there.
        if effects::motion() && sc.y != to {
            sc.glide = Some((sc.y, to, 0));
        } else {
            sc.y = to;
            sc.glide = None;
        }
        let seq = sc.seq;
        let events = self.index_of(seq).and_then(|i| self.windows[i]).and_then(|w| w.content).and_then(|c| c.events);
        self.set_focus(if to_front { events } else { None });
        Some(full_at())
    }

    /// The pointer on a screen (step 128): its title bar is held and pulled
    /// down or up, its boxes clicked, or a click inside goes to its
    /// program. Returns None if the screen does not take this report (the
    /// desk does), else the area to draw.
    fn screen_pointer(&mut self, (px, py): (i32, i32), buttons: u64) -> Option<Option<Rect>> {
        let mut sc = self.screen?;
        let i = self.index_of(sc.seq)?;
        let w = self.windows[i]?;
        let pressed = buttons & !self.buttons & 3;
        if let Some(gy) = sc.grab {
            self.buttons = buttons;
            if buttons & 1 == 0 {
                sc.grab = None;
                self.screen = Some(sc);
                return Some(None);
            }
            let old = sc.y;
            sc.y = (py - gy).clamp(0, desk_h() - TITLE_H);
            self.screen = Some(sc);
            let top = old.min(sc.y);
            return Some((old != sc.y).then_some((0, top, desk_w(), desk_h() - top)));
        }
        if pressed == 0 || py < sc.y {
            return None;
        }
        self.buttons = buttons;
        if py < sc.y + TITLE_H {
            if pressed & 1 == 0 {
                return Some(None);
            }
            let near = |cx: i32| (px - cx).abs() <= 7 && (py - sc.y - 14).abs() <= 7;
            if near(desk_w() - 16) {
                return Some(self.screen_to(Some(false)));
            }
            if near(desk_w() - 40) {
                return Some(Some(self.unmake_screen()));
            }
            sc.grab = Some(py - sc.y);
            sc.glide = None;
            self.screen = Some(sc);
            self.set_focus(w.content.and_then(|c| c.events));
            return Some(None);
        }
        // A click inside: in the program's own pixels, as in its window.
        self.set_focus(w.content.and_then(|c| c.events));
        let ((x, y, dw, dh), cw, ch) = screen_layout(sc.y, &w);
        if let Some(Content { events: Some(port), .. }) = w.content {
            if (x..x + dw).contains(&px) && (y..y + dh).contains(&py) {
                let (cx, cy) = ((px - x) * cw / dw, (py - y) * ch / dh);
                let _ = neo_rt::try_send(port, neo_rt::EVENT_CLICK, (cx as u64) << 16 | cy as u64, pressed);
            }
        }
        Some(None)
    }

    /// The next frame of a slide; returns the area to draw (step 129).
    /// Draws everything in `look` from now on (0 Neo Silver, 1 ICE Look,
    /// step 149, 2 Roots, step 382); true if it changed.
    fn set_look(&mut self, look: u64) -> bool {
        self.set_look_as(look, false)
    }

    /// Try before you click (step 1419): the look pointed at, or back to
    /// the one before (None); the area to draw. Nothing is saved.
    fn preview_look(&mut self, want: Option<u64>) -> Option<Rect> {
        let from = LOOK_FROM.load(Ordering::Relaxed);
        match want {
            Some(l) => {
                if from == 0 {
                    let now = LOOK.load(Ordering::Relaxed);
                    if l == now {
                        return None;
                    }
                    LOOK_FROM.store(now + 1, Ordering::Relaxed);
                }
                self.set_look_as(l, true).then(full_at)
            }
            None if from != 0 => {
                LOOK_FROM.store(0, Ordering::Relaxed);
                self.set_look_as(from - 1, true).then(full_at)
            }
            None => None,
        }
    }

    /// The look under the pointer (step 1419): a row of the look chooser,
    /// or a menu item that puts a look on.
    fn pointed_look(&self, p: (i32, i32)) -> Option<u64> {
        if let Some(l) = self.look_line(p) {
            return Some(l);
        }
        let pulled = MBAR_OPEN.load(Ordering::Relaxed) as usize;
        if pulled == 0 {
            return None;
        }
        let t = pulled - 1;
        let act = if on_sub(t, p) {
            let k = MBAR_SUB.load(Ordering::Relaxed) as usize;
            k.checked_sub(1).and_then(|k| mbar_sub_item(t, k, p)).map(|(a, _)| a)
        } else {
            match mbar_item(t, p) {
                Some(MRow::Act(a, _)) => Some(a),
                _ => None,
            }
        };
        match act? {
            MAct::Dos(cmd, _) => {
                let word = cmd.strip_prefix("setenv save look ")?;
                LOOK_WORDS.iter().position(|w| *w == word).map(|k| k as u64)
            }
            _ => None,
        }
    }

    /// `set_look`; `quiet` (a preview) leaves out greetings and firsts.
    fn set_look_as(&mut self, look: u64, quiet: bool) -> bool {
        let was = fonts_now();
        if LOOK.swap(look, Ordering::Relaxed) == look {
            return false;
        }
        if fonts_now() != was {
            take_letters();
        }
        // Ја волим Србију: everything in Cyrillic, and back when it goes.
        lang::force_cyrillic(look == SRBIJA_LOOK);
        // First Desk writes in its heavy "Neo System" font (step 1012).
        neo_gfx::set_system_font(look == FIRST_DESK_LOOK);
        if look == SRBIJA_LOOK && !quiet {
            // Čika Bre raises his šajkača each time the look comes.
            srbija::greet();
        }
        // The Gramophone comes the first time the Roots look does, then
        // stays in every look until it is put away in the Neo menu (the
        // owner's test, 3.12.2026).
        if look == 2 && !quiet && !roots::PICKED.swap(true, Ordering::Relaxed) {
            roots::SHOWN.store(true, Ordering::Relaxed);
        }
        paint_wall();
        for w in self.windows.iter_mut().flatten() {
            w.stale = true;
        }
        self.tell_contrast();
        true
    }

    /// Every program draws in the desk's contrast (step 1500).
    fn tell_contrast(&self) {
        for port in self.windows.iter().flatten().filter_map(|w| w.content?.events) {
            let _ = neo_rt::try_send(port, neo_rt::EVENT_LOOK, contrast_mode(), eye_now());
        }
    }

    /// Every window's frame is drawn again (copper title bars on or off).
    fn restyle(&mut self) {
        for w in self.windows.iter_mut().flatten() {
            w.stale = true;
        }
    }

    /// A new language for the desk (step 372): every window's frame is
    /// drawn again in it.
    fn set_lang(&mut self, l: u64) -> bool {
        if lang::get() == l {
            return false;
        }
        lang::set(l);
        for w in self.windows.iter_mut().flatten() {
            w.stale = true;
        }
        true
    }

    /// The next frame of the screen sliding (E23); returns the area to draw.
    fn tick_screen(&mut self) -> Option<Rect> {
        let sc = self.screen.as_mut()?;
        let (from, to, f) = sc.glide?;
        let n = effects::frames(SCREEN_FRAMES);
        let f = f + 1;
        let old = sc.y;
        sc.y = from + (to - from) * effects::ease(f, n) / 1000;
        sc.glide = (f < n).then_some((from, to, f));
        let top = old.min(sc.y);
        Some((0, top, desk_w(), desk_h() - top))
    }

    /// The next frame of a closed window's outline, until it is gone.
    fn tick_vanish(&mut self) -> Option<Rect> {
        let (r, f) = self.vanish?;
        // Off and reduced motion: the window is just gone (step 425).
        self.vanish = (effects::motion() && f + 1 < VANISH_FRAMES).then_some((r, f + 1));
        Some(r)
    }

    fn tick_slide(&mut self) -> Option<Rect> {
        let mut sl = self.slide?;
        let before = sl.at();
        sl.frame += 1;
        let mut area = union(before, sl.at());
        if sl.frame >= effects::frames(SLIDE_FRAMES) {
            self.slide = None;
            if !sl.into {
                // Out of the Bar: the window itself is back.
                if let Some(i) = self.index_of(sl.seq) {
                    if let Some(w) = self.windows[i].as_mut() {
                        w.hidden = false;
                        // Its button on the Bar is lit again too.
                        area = union(union(area, w.area()), bar_area_at());
                    }
                }
            }
        } else {
            self.slide = Some(sl);
        }
        Some(area)
    }

    /// A Win key combination for the desk (step 130), as the kernel passes
    /// them on: Win+Tab the next window, Win+H minimize, Win+W close, Win+F
    /// a screen of its own (and back), Win+M the screen to the front or
    /// behind the desk, Win+N the desk to the front. Returns the area.
    fn key(&mut self, k: u8) -> Option<Rect> {
        let front = front(&self.windows);
        match k.to_ascii_lowercase() {
            b'\t' => {
                // Step 1421: Win+Tab shows all windows; again, the next one.
                let (order, n) = tasks(&self.windows);
                if n == 0 {
                    return None;
                }
                let sel = OVERVIEW.load(Ordering::Relaxed);
                let next = if sel >= 0 {
                    (sel as usize + 1) % n
                } else {
                    OVERVIEWS.fetch_add(1, Ordering::Relaxed);
                    front.and_then(|f| order[..n].iter().position(|&i| i == f)).map_or(0, |k| (k + 1) % n)
                };
                OVERVIEW.store(next as i32, Ordering::Relaxed);
                Some(full_at())
            }
            0x15 => {
                OVERVIEW.store(-1, Ordering::Relaxed);
                // Alt+Tab: the quick switch, the next window in the Bar's
                // order after the front one, minimized ones too.
                let (order, n) = tasks(&self.windows);
                if n == 0 {
                    return None;
                }
                let at = front.and_then(|f| order[..n].iter().position(|&i| i == f)).map_or(0, |k| (k + 1) % n);
                self.bring_back(order[at])
            }
            b'h' => {
                let f = front?;
                Some(self.minimize(f))
            }
            b'w' => {
                let f = front?;
                let w = self.windows[f]?;
                if Some(f) == self.neodos() {
                    return Some(self.minimize(f));
                }
                match w.content {
                    None => Some(union(self.remove(f), bar_area_at())),
                    Some(Content { events: Some(port), asked: false, .. }) => {
                        let _ = neo_rt::try_send(port, neo_rt::EVENT_QUIT, 0, 0);
                        if let Some(Some(c)) = self.windows[f].as_mut().map(|w| w.content.as_mut()) {
                            c.asked = true;
                        }
                        None
                    }
                    Some(_) => Some(self.close_at(f)),
                }
            }
            b'f' => {
                if self.screen.is_some_and(|sc| Some(sc.seq) == front.and_then(|f| self.windows[f]).map(|w| w.seq)) {
                    return Some(self.unmake_screen());
                }
                self.make_screen(front?)
            }
            b'm' => self.screen_to(None),
            b'n' => self.screen_to(Some(false)),
            // In the view of all windows (step 1421): the arrows choose,
            // Enter brings the lit one forward, the Win key alone closes.
            0x11..=0x14 if overview_open() => {
                let (_, n) = tasks(&self.windows);
                let cols = overview_cols(n);
                let sel = OVERVIEW.load(Ordering::Relaxed) as usize;
                let to = match k {
                    0x11 => sel.checked_sub(cols).unwrap_or(sel),
                    0x12 if sel + cols < n => sel + cols,
                    0x13 => sel.saturating_sub(1),
                    0x14 if sel + 1 < n => sel + 1,
                    _ => sel,
                };
                OVERVIEW.store(to as i32, Ordering::Relaxed);
                Some(full_at())
            }
            b'\r' | b'\n' if overview_open() => self.overview_pick(None),
            0x1E if overview_open() => {
                OVERVIEW.store(-1, Ordering::Relaxed);
                Some(full_at())
            }
            // Win+arrows (step 1420): halves, the whole desk, back; from a
            // half, Up and Down make its quarter.
            0x11..=0x14 => {
                let f = self.front_program()?;
                let side = snap_side(self.windows[f]?, k);
                self.snap_key(f, side)
            }
            _ => None,
        }
    }

    /// Closes the view of all windows (step 1421) and brings forward the
    /// lit window, or the one clicked at `at` (a click elsewhere only
    /// closes it).
    fn overview_pick(&mut self, at: Option<(i32, i32)>) -> Option<Rect> {
        let sel = OVERVIEW.swap(-1, Ordering::Relaxed);
        let (order, n) = tasks(&self.windows);
        let k = match at {
            Some((px, py)) => (0..n).find(|&k| {
                let (x, y, w, h) = overview_cell(k, n);
                (x..x + w).contains(&px) && (y..y + h).contains(&py)
            }),
            None => (sel >= 0 && (sel as usize) < n).then_some(sel as usize),
        };
        let mut area = full_at();
        if let Some(k) = k {
            if let Some(r) = self.bring_back(order[k]) {
                area = union(area, r);
            }
        }
        Some(area)
    }

    /// WINDOWS ALL from Neo DOS (step 1421): opens the view, or closes it.
    fn overview_cmd(&mut self, open: bool) -> Option<Rect> {
        if !open {
            OVERVIEW.store(-1, Ordering::Relaxed);
            return Some(full_at());
        }
        if overview_open() {
            return None;
        }
        self.key(b'\t')
    }

    /// One Snap step for window `f`: 1 to 3 and 5 to 8 as `snap`, 4 back.
    fn snap_key(&mut self, f: usize, side: u64) -> Option<Rect> {
        SNAPS.fetch_add(1, Ordering::Relaxed);
        sound::moment("snap");
        match side {
            4 => {
                self.windows[f]?.restore?;
                Some(self.zoom(f))
            }
            3 => {
                if self.windows[f]?.restore.is_some() {
                    // From a half or a quarter: back first, then the whole.
                    let a = self.zoom(f);
                    return Some(union(a, self.zoom(f)));
                }
                Some(self.zoom(f))
            }
            s => self.snap(f, s),
        }
    }

    /// WINDOW SNAP (step 1420): 1 to 8 for the window in front (Neo DOS
    /// itself when it is in front), 10 to 13 a layout.
    fn snap_cmd(&mut self, what: u64) -> Option<Rect> {
        if what >= 10 {
            return self.layout(what);
        }
        let f = self.front_program()?;
        self.snap_key(f, what)
    }

    /// The program window nearest the front (not the welcome window, an
    /// icon or a widget): the one Snap moves (step 1420).
    fn front_program(&self) -> Option<usize> {
        (0..MAX_WINDOWS)
            .rev()
            .find(|&i| self.windows[i].is_some_and(|w| w.content.is_some() && !w.hidden && !w.icon && !w.widget))
    }

    /// A layout (step 1420) for the windows in front: 10 two side by side,
    /// 11 three columns, 12 one large and two small, 13 four quarters.
    fn layout(&mut self, kind: u64) -> Option<Rect> {
        let want = match kind {
            10 => 2,
            11 | 12 => 3,
            13 => 4,
            _ => return None,
        };
        // The front windows that are programs' and shown, front first.
        let mut picked = [0usize; 4];
        let mut n = 0;
        for i in (0..MAX_WINDOWS).rev() {
            if n == want {
                break;
            }
            if let Some(w) = self.windows[i] {
                if w.content.is_some() && !w.hidden && !w.icon && !w.widget {
                    picked[n] = i;
                    n += 1;
                }
            }
        }
        if n == 0 {
            return None;
        }
        let (dw, top) = (desk_w(), desk_top());
        let h = desk_h() - 41 - top - 2;
        let rects: [Rect; 4] = match kind {
            10 => [(0, top, dw / 2, h), (dw / 2, top, dw - dw / 2, h), (0, 0, 0, 0), (0, 0, 0, 0)],
            11 => [(0, top, dw / 3, h), (dw / 3, top, dw / 3, h), (2 * dw / 3, top, dw - 2 * dw / 3, h), (0, 0, 0, 0)],
            12 => [
                (0, top, dw * 2 / 3, h),
                (dw * 2 / 3, top, dw - dw * 2 / 3, h / 2),
                (dw * 2 / 3, top + h / 2, dw - dw * 2 / 3, h - h / 2),
                (0, 0, 0, 0),
            ],
            _ => [
                (0, top, dw / 2, h / 2),
                (dw / 2, top, dw - dw / 2, h / 2),
                (0, top + h / 2, dw / 2, h - h / 2),
                (dw / 2, top + h / 2, dw - dw / 2, h - h / 2),
            ],
        };
        let mut area: Option<Rect> = None;
        for k in 0..n {
            if let Some(r) = self.place(picked[k], rects[k]) {
                area = Some(area.map_or(r, |a| union(a, r)));
            }
        }
        SNAPS.fetch_add(1, Ordering::Relaxed);
        area
    }

    /// Window `i` is the front one.
    fn in_front(&self, i: usize) -> bool {
        front(&self.windows) == Some(i)
    }

    /// Window `i` to the front with the keys; a minimized one slides out
    /// of its button first (step 129). A screen comes to the front.
    fn bring_back(&mut self, i: usize) -> Option<Rect> {
        if Some(i) == self.neodos() {
            DOS_PARKED.store(false, Ordering::Relaxed);
        }
        if let Some(w) = self.windows[i].as_mut().filter(|w| w.icon) {
            w.icon = false;
            DIRTY_ICONS.store(true, Ordering::Relaxed);
        }
        let i = self.raise(i);
        let w = *self.windows[i].as_ref()?;
        self.set_focus(w.content.and_then(|c| c.events));
        if self.is_screen(&w) {
            return self.screen_to(Some(true));
        }
        if w.hidden {
            sound::moment("restore");
        }
        if w.hidden && self.slide.is_none() {
            let (x, y) = w.at;
            let (ww, wh) = w.size();
            let button = task_button(&self.windows, i);
            self.slide = Some(Slide { seq: w.seq, window: (x, y, ww, wh), button, frame: 0, into: false });
            return Some(union(button, bar_area_at()));
        }
        if let Some(wi) = self.windows[i].as_mut() {
            wi.hidden = false;
        }
        Some(union(w.area(), bar_area_at()))
    }

    /// Puts window `i` in front of the others; returns its new index.
    fn raise(&mut self, i: usize) -> usize {
        let last = (0..MAX_WINDOWS).rev().find(|&j| self.windows[j].is_some()).unwrap_or(i);
        let w = self.windows[i];
        for j in i..last {
            self.windows[j] = self.windows[j + 1];
        }
        self.windows[last] = w;
        last
    }

    /// Takes one pointer report. A press raises the window under the
    /// pointer (returns its area to draw again), grabs it by its title bar,
    /// or tells its program about a click inside.
    fn pointer(&mut self, (px, py): (i32, i32), buttons: u64) -> Option<Rect> {
        let pressed = buttons & !self.buttons & 3;
        // Over a program window's right or bottom edge (or resizing): the
        // size arrow (the owner's report, 2.12.2026).
        let over_edge = self.sizing.is_some()
            || self.hit((px, py)).and_then(|i| self.windows[i]).is_some_and(|w| {
                let ((x, y), (ww, wh)) = (w.at, w.size());
                w.content.is_some() && py >= y + TITLE_H && (px >= x + ww - EDGE || py >= y + wh - EDGE)
            });
        SIZE_POINTER.store(over_edge, Ordering::Relaxed);
        self.buttons = buttons;
        if let Some((owner, last)) = self.moves.filter(|_| buttons == 0) {
            let of = |w: &Option<Window>| w.is_some_and(|w| w.content.is_some_and(|c| c.owner == owner));
            if let Some(i) = self.windows.iter().position(of) {
                let w = self.windows[i].filter(|_| !overview_open() && self.hit((px, py)) == Some(i));
                let at = w.and_then(|w| {
                    let (c, at) = (w.content?, (px - w.at.0 - 1, py - w.at.1 - TITLE_H - 1));
                    ((0..c.w).contains(&at.0) && (0..c.h).contains(&at.1)).then_some(at)
                });
                let at = at.unwrap_or((-1, -1));
                if let Some(port) = self.windows[i].and_then(|w| w.content?.events).filter(|_| at != last) {
                    let n = |v: i32| (v + 0x4000) as u64;
                    if neo_rt::try_send(port, neo_rt::EVENT_MOVE, n(at.0) << 16 | n(at.1), 0).is_ok() {
                        self.moves = Some((owner, at));
                    }
                }
            }
        }
        if overview_open() {
            // The view of all windows takes the clicks (step 1421).
            return if pressed & 1 != 0 { self.overview_pick(Some((px, py))) } else { None };
        }
        if pressed & 1 != 0 && strip_colour().is_some() && (desk_top()..desk_top() + STRIP_H + 2).contains(&py) {
            // The status strip (step 1424): Neo DOS says why.
            let r = self.neodos().and_then(|i| self.bring_back(i));
            for b in core::iter::once(0x18).chain(*b"lights\r") {
                let _ = neo_rt::type_to_console(FOCUS, b);
            }
            return r;
        }
        let (bx, by, bw, bh) = look_box_at();
        if pressed & 1 != 0 && (bx..bx + bw).contains(&px) && (by..by + bh).contains(&py) {
            // The look button: the next look, at once (step 151).
            LOOK_CLICKED.store(true, Ordering::Relaxed);
            return self.set_look(next_look()).then(full_at);
        }
        let (tx, ty, tw, th) = time_box_at();
        if pressed & 1 != 0 && (tx..tx + tw).contains(&px) && (ty..ty + th).contains(&py) {
            // The time: Dijana says the date (step 615).
            CLOCK_CLICKED.store(true, Ordering::Relaxed);
            return None;
        }
        let (cx, cy, cw, ch) = temp_box_at();
        if pressed & 1 != 0
            && caretaker::TEMP.load(Ordering::Relaxed) > 0
            && (cx..cx + cw).contains(&px)
            && (cy..cy + ch).contains(&py)
        {
            // The temperature: the Caretaker's page for it (step 209).
            TEMP_CLICKED.store(true, Ordering::Relaxed);
            return None;
        }
        let (gx, gy, gw, gh) = lang_box_at();
        if pressed & 1 != 0 && (gx..gx + gw).contains(&px) && (gy..gy + gh).contains(&py) {
            // The language button: the next language of the desk (step 615).
            LANG_CLICKED.store(true, Ordering::Relaxed);
            return None;
        }
        let (lx, ly, lw, lh) = layout_box_at();
        if pressed & 1 != 0 && (lx..lx + lw).contains(&px) && (ly..ly + lh).contains(&py) {
            // The kernel switches it and tells us back (LAYOUT_CHANGED);
            // the focus stays where it was.
            let _ = neo_rt::keyboard_layout(FOCUS, neo_rt::LAYOUT_SWITCH);
            return None;
        }
        if pressed & 1 != 0 {
            // A window's button on the Bar: that window comes to the front
            // and gets the keys.
            if let Some(i) = task_at(&self.windows, (px, py)) {
                // UX review B3: Prefs is drawn over every window, so a
                // window called from the Bar stayed behind it; Prefs
                // closes and the window really comes to the front.
                // A window that was behind Prefs only comes up: it is not
                // minimised, even when its button was lit.
                let was_covered = PREFS_OPEN.swap(0, Ordering::Relaxed) != 0;
                if was_covered {
                    PREFS_DROP.store(0, Ordering::Relaxed);
                    PREFS_SHUT.store(true, Ordering::Relaxed);
                }
                // A double click on a window's button works as one on its
                // title bar: the window is shown in front and fills the
                // desk, or goes back to its size. Before, the first click
                // hid it and the second brought it back (S-154 test).
                let now = ticks();
                let seq = self.windows[i].map(|w| w.seq);
                let double = seq.is_some()
                    && self.last_bar.is_some_and(|(s, t)| Some(s) == seq && now.wrapping_sub(t) <= double_ticks());
                if double {
                    self.last_bar = None;
                    if self.slide.is_some_and(|sl| Some(sl.seq) == seq) {
                        self.slide = None;
                    }
                    let j = self.raise(i);
                    let w = *self.windows[j].as_ref()?;
                    if let Some(wj) = self.windows[j].as_mut() {
                        wj.hidden = false;
                    }
                    self.set_focus(w.content.and_then(|c| c.events));
                    if self.is_screen(&w) {
                        return self.screen_to(Some(true));
                    }
                    let shown = union(w.area(), bar_area_at());
                    if w.content.is_some() {
                        return Some(union(shown, self.zoom(j)));
                    }
                    return Some(shown);
                }
                self.last_bar = seq.map(|s| (s, now));
                let screen_behind = self.windows[i].is_some_and(|w| self.is_screen(&w))
                    && self.screen.is_some_and(|sc| sc.y >= desk_h());
                if front(&self.windows) == Some(i) && !screen_behind && !was_covered {
                    if self.windows[i].is_some_and(|w| self.is_screen(&w)) {
                        return self.screen_to(Some(false));
                    }
                    return Some(self.minimize(i));
                }
                return self.bring_back(i);
            }
        }
        // An iconified window's icon (step 228): a double click brings the
        // window back.
        if pressed & 1 != 0 && self.hit((px, py)).is_none() {
            if let Some(i) = self.icon_hit((px, py)) {
                let now = ticks();
                let seq = self.windows[i].map(|w| w.seq).unwrap_or(0);
                let double = self.last_icon.is_some_and(|(s, t)| s == seq && now.wrapping_sub(t) < double_ticks());
                if double {
                    self.last_icon = None;
                    return self.bring_back(i).map(|r| union(r, icons_area()));
                }
                self.last_icon = Some((seq, now));
                return Some(icons_area());
            }
            // The disks and the Bin (step 1411): a click marks one, a
            // double click opens it through Neo DOS.
            if let Some(k) = thing_hit((px, py)) {
                let now = ticks();
                if self.last_thing.is_some_and(|(t, at)| t == k && now.wrapping_sub(at) < double_ticks()) {
                    self.last_thing = None;
                    let r = self.run_dos(thing_cmd(k));
                    return Some(r.map_or(things_area(), |r| union(r, things_area())));
                }
                self.last_thing = Some((k, now));
                return Some(things_area());
            }
        }
        let mut dirty = None;
        if pressed != 0 {
            // The window clicked gets the keys; the desk gives them back
            // to the console.
            let target = self
                .hit((px, py))
                .and_then(|i| self.windows[i])
                .filter(|w| !w.widget)
                .and_then(|w| w.content)
                .and_then(|c| c.events);
            self.set_focus(target);
            if let Some(mut i) = self.hit((px, py)) {
                if self.windows.get(i + 1).is_some_and(|w| w.is_some()) {
                    i = self.raise(i);
                    dirty = self.windows[i].map(|w| w.area());
                }
                let Some(w) = self.windows[i] else { return dirty };
                let (x, y) = w.at;
                if w.widget && w.content.is_some() {
                    // A widget (step 147) moves wherever it is held; a
                    // double click makes it a window again.
                    if pressed & 1 != 0 {
                        let now = ticks();
                        let double = self
                            .last_title
                            .is_some_and(|(seq, t)| seq == w.seq && now.wrapping_sub(t) <= double_ticks());
                        if double {
                            self.last_title = None;
                            let r = self.toggle_widget(i).unwrap_or(w.area());
                            return Some(union(dirty.unwrap_or(r), r));
                        }
                        self.last_title = Some((w.seq, now));
                        self.grab = Some((i, w.at, (px - x, py - y)));
                    }
                    return dirty;
                }
                if pressed & 1 != 0 && on_dot(w.at, min_dot(w.size().0), (px, py)) {
                    return Some(self.minimize(i));
                }
                if pressed & 1 != 0 && on_dot(w.at, zoom_dot(w.size().0), (px, py)) {
                    // Maximize, or back (the owner's report: not a black
                    // screen of its own; that is Win+F).
                    if w.content.is_some() && !w.widget {
                        return Some(union(dirty.unwrap_or(w.area()), self.zoom(i)));
                    }
                    return self.make_screen(i);
                }
                if pressed & 1 != 0 && on_dot(w.at, close_dot(w.size().0), (px, py)) {
                    return self.close_window(i).or(dirty.map(|d| union(d, bar_area_at())));
                }
                let (ww, wh) = w.size();
                // Step 992: the gear tab, the program's settings in place.
                let (gx, gy, gw, gh) = gear_at((x, y), (ww, wh));
                if pressed & 1 != 0
                    && w.content.is_some()
                    && !w.widget
                    && (gx..gx + gw).contains(&px)
                    && (gy..gy + gh).contains(&py)
                {
                    let mut name = lang::Txt::new();
                    name.push(task_name(&w));
                    let r = settings_here(self, name.as_str());
                    return match (r, dirty) {
                        (Some(a), Some(b)) => Some(union(a, b)),
                        (a, b) => a.or(b),
                    };
                }
                let edges = (px >= x + ww - EDGE) as u8 | ((py >= y + wh - EDGE) as u8) << 1;
                if pressed & 1 != 0 && edges != 0 && py >= y + TITLE_H && w.content.is_some() {
                    // An edge or the corner: resize (step 139).
                    let inner = (ww - 2, wh - TITLE_H - 2);
                    self.sizing = Some((i, edges, (px, py), inner));
                    return dirty;
                }
                if py < y + TITLE_H {
                    if pressed & 1 != 0 {
                        let now = ticks();
                        let double = self
                            .last_title
                            .is_some_and(|(seq, t)| seq == w.seq && now.wrapping_sub(t) <= double_ticks());
                        if double && w.content.is_some() {
                            self.last_title = None;
                            return Some(union(dirty.unwrap_or(w.area()), self.zoom(i)));
                        }
                        self.last_title = Some((w.seq, now));
                        self.grab = Some((i, w.at, (px - x, py - y)));
                    }
                } else if let Some(Content { events: Some(port), w: cw, h: ch, .. }) = w.content {
                    let (cx, cy) = (px - x - 1, py - y - TITLE_H - 1);
                    if (0..cw).contains(&cx) && (0..ch).contains(&cy) {
                        // Never wait for a slow program.
                        let _ = neo_rt::try_send(port, neo_rt::EVENT_CLICK, (cx as u64) << 16 | cy as u64, pressed);
                        if pressed & 1 != 0 {
                            self.inside = Some((port, (x + 1, y + TITLE_H + 1)));
                        }
                    }
                }
            }
        }
        if buttons & 1 == 0 {
            // Step 617: the program hears where its press ended (a drag);
            // only a window still on the desk.
            if let Some((port, (x, y))) = self.inside.take() {
                if self.windows.iter().flatten().any(|w| w.content.and_then(|c| c.events) == Some(port)) {
                    let at = |v: i32| (v + 0x4000).clamp(0, 0x7FFF) as u64;
                    let _ = neo_rt::try_send(port, neo_rt::EVENT_RELEASE, at(px - x) << 16 | at(py - y), 0);
                }
            }
            // Let go at an edge: the window takes the half or the whole
            // desk the preview showed (E10, step 428).
            let side = effects::take_snap();
            if let Some((i, _, (gx, gy))) = self.grab.take() {
                // The last position counts too: a fast hand's (or a slow
                // desk's) last move and the release come in one turn, and
                // the window stopped short of the pointer.
                if let Some(w) = self.windows[i].as_mut() {
                    let to = drag_to(w.size().0, (px - gx, py - gy));
                    if w.at != to {
                        let old = w.area();
                        w.at = to;
                        MOVES.fetch_add(1, Ordering::Relaxed);
                        let r = union(old, w.area());
                        dirty = Some(dirty.map_or(r, |d| union(d, r)));
                    }
                }
                // Step 1418: the window's place is kept for its name.
                if let Some(w) = self.windows[i] {
                    if side == 0 && w.content.is_some() {
                        keep_place(w.title, w.at);
                    }
                }
                // A widget keeps its size (step 147): no snapping.
                if side != 0 && !self.windows[i].is_some_and(|w| w.widget) {
                    if let Some(r) = self.snap(i, side) {
                        return Some(union(union(dirty.unwrap_or(r), r), full_at()));
                    }
                }
            }
        }
        if let Some((i, edges, (sx, sy), (iw, ih))) = self.sizing {
            let Some(w) = self.windows[i].as_mut() else { return dirty };
            let old = w.area();
            if buttons & 1 == 0 {
                // Let go: the last position counts too (a fast hand's move
                // and release can come in one report), then a new picture.
                let (mut nw, mut nh) = w.view.unwrap_or((iw, ih));
                if edges & 1 != 0 {
                    nw = (iw + px - sx).clamp(MIN_W, desk_w() - w.at.0 - 8);
                }
                if edges & 2 != 0 {
                    nh = (ih + py - sy).clamp(MIN_H, desk_h() - 41 - w.at.1 - TITLE_H - 10);
                }
                w.view = Some((nw, nh));
                self.sizing = None;
                return Some(union(old, self.sized(i)));
            }
            let (mut nw, mut nh) = w.view.unwrap_or((iw, ih));
            if edges & 1 != 0 {
                nw = (iw + px - sx).clamp(MIN_W, desk_w() - w.at.0 - 8);
            }
            if edges & 2 != 0 {
                nh = (ih + py - sy).clamp(MIN_H, desk_h() - 41 - w.at.1 - TITLE_H - 10);
            }
            if w.view != Some((nw, nh)) {
                // While it changes size the window is drawn directly; its
                // picture is made again when the button goes up.
                if !w.pic.is_null() {
                    let _ = neo_rt::unmap(w.pic as *const u8);
                    w.pic = core::ptr::null_mut();
                }
                w.view = Some((nw, nh));
                w.restore = None;
                return Some(union(old, w.area()));
            }
            return dirty;
        }
        if let Some(d) = dirty {
            // The front window changed: so did the lit button.
            dirty = Some(union(d, bar_area_at()));
        }
        if let Some((i, _, (gx, gy))) = self.grab {
            let (ww, _) = self.windows[i].map(|w| w.size()).unwrap_or((0, 0));
            // Keep the title bar on the desk, above the Bar.
            let to = drag_to(ww, (px - gx, py - gy));
            self.grab = Some((i, to, (gx, gy)));
        }
        dirty
    }

    /// Window `i` snapped to the left half (1), the right half (2) or the
    /// whole desk (3), from where the preview showed it (step 428). A
    /// double click on the title bar puts it back.
    fn snap(&mut self, i: usize, side: u64) -> Option<Rect> {
        if side == 3 {
            if self.windows[i]?.restore.is_some() {
                return None;
            }
            return Some(self.zoom(i));
        }
        let r = effects::snap_rect(side, (desk_w(), desk_h(), desk_top()))?;
        self.place(i, r)
    }

    /// Window `i` in the rectangle `(x, y, w, h)` (its frame and shadow
    /// inside), remembering where it was (step 1420, Snap and layouts).
    fn place(&mut self, i: usize, (x, y, w, h): Rect) -> Option<Rect> {
        let win = self.windows[i].as_mut()?;
        let c = win.content?;
        let old = win.area();
        if win.restore.is_none() {
            win.restore = Some((win.at, win.view));
        }
        win.at = (x, y);
        // A program with a fixed block (no room to grow) keeps its size
        // and only moves; one that follows its window fills the place.
        let (vw, vh) = ((w - 8).max(MIN_W), (h - TITLE_H - 10).max(MIN_H));
        let before = win.size();
        win.view = Some((vw.min(c.stride.max(c.w)), vh.min(c.cap_h.max(c.h))));
        if win.size() == before {
            // Only moved: the picture it has is still right.
            return Some(union(union(old, win.area()), bar_area_at()));
        }
        Some(union(old, self.sized(i)))
    }

    /// A double click on the title bar (step 139): window `i` fills the
    /// desk above the Bar, or goes back to where and how large it was.
    fn zoom(&mut self, i: usize) -> Rect {
        let Some(w) = self.windows[i].as_mut() else { return bar_area_at() };
        let old = w.area();
        match w.restore.take() {
            Some((at, view)) => {
                w.at = at;
                w.view = view;
            }
            None => {
                w.restore = Some((w.at, w.view));
                w.at = (0, desk_top());
                w.view = Some((desk_w() - 8, desk_h() - 41 - TITLE_H - 10 - desk_top()));
            }
        }
        self.grab = None;
        union(old, self.sized(i))
    }

    /// Window `i` has its new size: a new picture, and its program is
    /// told the size of its inside. Returns its area.
    fn sized(&mut self, i: usize) -> Rect {
        let Some(w) = self.windows[i].as_mut() else { return bar_area_at() };
        if !w.pic.is_null() {
            let _ = neo_rt::unmap(w.pic as *const u8);
        }
        let (ww, wh) = w.size();
        w.pic = picture_memory(ww, wh);
        w.stale = true;
        RESIZES.fetch_add(1, Ordering::Relaxed);
        if let Some(Content { events: Some(port), .. }) = w.content {
            let _ =
                neo_rt::try_send(port, neo_rt::EVENT_RESIZE, ((ww - 2) as u64) << 16 | (wh - TITLE_H - 2) as u64, 0);
        }
        // Where it was is drawn again by the caller; this is where it is.
        let area = w.area();
        union(area, bar_area_at())
    }

    /// Sends typed keys to `port`, or to the console with `None`.
    fn set_focus(&mut self, port: Option<neo_rt::Handle>) {
        if self.focus != port {
            self.focus = port;
            let _ = neo_rt::focus_keys(FOCUS, port);
        }
    }

    /// What the close box does (and the right-click menu's Close, step
    /// 613); returns the area to draw again, or None while a program is
    /// asked to close.
    fn close_window(&mut self, i: usize) -> Option<Rect> {
        let w = self.windows[i]?;
        // Neo DOS is the system's shell and cannot start again yet: its X
        // puts it on the Bar, and the Neo menu brings it back (the owner's
        // report, 30.11.2026).
        if Some(i) == self.neodos() {
            DOS_X_CLICKED.store(true, Ordering::Relaxed);
            DOS_PARKED.store(true, Ordering::Relaxed);
            return Some(self.minimize(i));
        }
        match w.content {
            // The Welcome window is ours: it just goes (the Neo menu's
            // About brings it back).
            None => Some(union(self.remove(i), bar_area_at())),
            // A program is asked to close its own window; it answers with
            // WINDOW_CLOSE. One without an event port cannot be asked, so
            // its window stays. The second click on X closes it whatever
            // the program does (one that hangs, or has no event port), as a
            // force quit.
            Some(Content { events: Some(port), asked: false, .. }) => {
                let _ = neo_rt::try_send(port, neo_rt::EVENT_QUIT, 0, 0);
                if let Some(Some(Content { asked, .. })) = self.windows[i].as_mut().map(|w| w.content.as_mut()) {
                    *asked = true;
                }
                None
            }
            Some(_) => Some(self.close_at(i)),
        }
    }

    /// The program window whose inside is under `p`: its event port and
    /// the point inside it (step 1412, the Menu key).
    fn program_under(&self, (px, py): (i32, i32)) -> Option<(neo_rt::Handle, i32, i32)> {
        if self.ctx_target((px, py)).is_some() {
            return None;
        }
        let w = self.windows[self.hit((px, py))?]?;
        let Content { events: Some(port), w: cw, h: ch, .. } = w.content? else { return None };
        let (cx, cy) = (px - w.at.0 - 1, py - w.at.1 - TITLE_H - 1);
        ((0..cw).contains(&cx) && (0..ch).contains(&cy)).then_some((port, cx, cy))
    }

    /// What a right click at `p` opens (step 613): Some(None) the desk's
    /// menu, Some(Some(seq)) a window's; None inside a program's window,
    /// where the click is the program's.
    fn ctx_target(&self, (px, py): (i32, i32)) -> Option<Option<u32>> {
        if mbar_on() && py < MBAR_H {
            return None;
        }
        if let Some(i) = task_at(&self.windows, (px, py)) {
            return Some(self.windows[i].map(|w| w.seq));
        }
        if let Some(i) = self.hit((px, py)) {
            let w = self.windows[i]?;
            return (py < w.at.1 + TITLE_H || w.content.is_none() || w.widget).then_some(Some(w.seq));
        }
        Some(None)
    }

    /// An item of a window's right-click menu: to the front, to the Bar,
    /// or close.
    fn window_action(&mut self, seq: u32, k: usize) -> Option<Rect> {
        let i = self.windows.iter().position(|w| w.is_some_and(|w| w.seq == seq))?;
        match k {
            0 => self.bring_back(i),
            1 if self.windows[i].is_some_and(|w| !w.hidden) => Some(self.minimize(i)),
            1 => None,
            2 => self.toggle_widget(i),
            4 => self.iconify(i),
            6 => self.freeze(i),
            _ => self.close_window(i).or(Some(bar_area_at())),
        }
    }

    /// The window of program `owner` frosted (paused) or not, when the
    /// Caretaker holds or lets it go (step 769). Returns what to draw.
    fn frost_owner(&mut self, owner: u64, frozen: bool) -> Option<Rect> {
        // Neo DOS itself is never paused, so its windows are never frosted.
        let dos = self.neodos().and_then(|i| self.windows[i]).and_then(|w| w.content).map(|c| c.owner);
        if owner == 0 || dos == Some(owner) {
            return None;
        }
        let w = self.windows.iter_mut().flatten().find(|w| w.content.is_some_and(|c| c.owner == owner))?;
        w.frozen = frozen;
        w.stale = true;
        Some(union(w.area(), bar_area_at()))
    }

    /// Pause or go on (step 769): the window's program is held by Fortress
    /// (the PAUSE of steps 206 and 207, FREEZE in Neo DOS) and its window
    /// frosted; the same again lets it go on. Neo DOS itself is not paused
    /// from here, since it is where THAW is typed.
    fn freeze(&mut self, i: usize) -> Option<Rect> {
        let w = self.windows[i].as_mut().filter(|w| w.content.is_some())?;
        let owner = w.content?.owner & !CARD_OWNER;
        let mut buf = [0u8; 256];
        let word: &[u8] = if w.frozen { b"resume " } else { b"pause " };
        let mut n = word.len();
        buf[..n].copy_from_slice(word);
        let mut digits = [0u8; 20];
        let mut k = 0;
        let mut v = owner;
        loop {
            digits[k] = b'0' + (v % 10) as u8;
            k += 1;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        while k > 0 {
            k -= 1;
            buf[n] = digits[k];
            n += 1;
        }
        let said = neo_rt::hardware(FOCUS, neo_rt::HW_TASK_ACT, &mut buf).unwrap_or(0).min(buf.len());
        // Fortress leaves the system's own tasks alone: Neo DOS and the
        // programs it runs inside itself (Quill, Gramophone, NeoFilm) keep
        // the system going, so Dijana says why instead.
        let done = core::str::from_utf8(&buf[..said]).is_ok_and(|t| t.contains("paused") || t.contains("runs again"));
        if !done {
            FREEZE_SAID_NO.store(true, Ordering::Relaxed);
            return None;
        }
        w.frozen = !w.frozen;
        w.stale = true;
        Some(union(w.area(), bar_area_at()))
    }

    /// Window `i` becomes an icon on the desk (step 228): the program keeps
    /// running, its button stays on the Bar, a double click on the icon (or
    /// the button) brings it back. Inspired by: the iconify gadget of
    /// AmigaOS 4 (2006) and MorphOS Ambient (2000s), and twm's icons (1987).
    fn iconify(&mut self, i: usize) -> Option<Rect> {
        let w = self.windows[i].as_mut().filter(|w| w.content.is_some() && !w.icon)?;
        let area = w.area();
        w.icon = true;
        w.hidden = true;
        w.widget = false;
        let seq = w.seq;
        if self.screen.is_some_and(|sc| sc.seq == seq) {
            self.screen = None;
        }
        self.grab = None;
        self.set_focus(None);
        ICONIFIED.fetch_add(1, Ordering::Relaxed);
        Some(union(union(area, icons_area()), bar_area_at()))
    }

    /// The iconified window whose icon is at `p`, if any.
    fn icon_hit(&self, (px, py): (i32, i32)) -> Option<usize> {
        let order = icon_order(&self.windows);
        order.iter().enumerate().find_map(|(k, i)| {
            let i = (*i)?;
            let (x, y, w, h) = icon_at(k);
            ((x..x + w).contains(&px) && (y..y + h).contains(&py)).then_some(i)
        })
    }

    /// Window `i` becomes its widget face, or a window again (step 147).
    /// Returns the area to draw again; None for the Welcome window, which
    /// has no widget face.
    fn toggle_widget(&mut self, i: usize) -> Option<Rect> {
        let w = self.windows[i].as_mut().filter(|w| w.content.is_some())?;
        let old = w.area();
        w.widget = !w.widget;
        w.hidden = false;
        w.stale = true;
        let (seq, now) = (w.seq, w.widget);
        let area = w.area();
        if now {
            WIDGETS.fetch_add(1, Ordering::Relaxed);
            // A widget does not take the keys.
            self.set_focus(None);
            if self.screen.is_some_and(|sc| sc.seq == seq) {
                self.screen = None;
            }
        }
        self.grab = None;
        Some(union(union(old, area), bar_area_at()))
    }

    /// A program closes its window; returns the area it leaves.
    fn close(&mut self, owner: u64) -> Option<Rect> {
        let i = self.windows.iter().position(|w| w.is_some_and(|w| w.content.is_some_and(|c| c.owner == owner)))?;
        Some(self.close_at(i))
    }

    /// Takes window `i` off the desk for good: keys go back to the
    /// console, its event port is closed and its pixels are unmapped, so
    /// the memory goes back to the system (step 123). Returns the area.
    fn close_at(&mut self, i: usize) -> Rect {
        let Some(w) = self.windows[i] else { return bar_area_at() };
        sound::moment("close");
        if let Some(c) = w.content {
            if let Some(port) = c.events {
                if self.focus == Some(port) {
                    self.set_focus(None);
                }
                let _ = neo_rt::close(port);
            }
            if neo_rt::unmap(c.pixels as *const u8).is_ok() {
                self.freed += 1;
            }
        }
        union(self.remove(i), bar_area_at())
    }

    /// Minimizes window `i` to its button on the Bar; the keys go back to
    /// the console. Returns the area to draw again.
    fn minimize(&mut self, i: usize) -> Rect {
        let button = task_button(&self.windows, i);
        let Some(w) = self.windows[i].as_mut() else { return bar_area_at() };
        w.hidden = true;
        sound::moment("minimize");
        let area = w.area();
        let (x, y) = w.at;
        let (ww, wh) = w.size();
        // It slides into its button (step 129); one slide at a time.
        if self.slide.is_none() {
            self.slide = Some(Slide { seq: w.seq, window: (x, y, ww, wh), button, frame: 0, into: true });
        }
        if self.screen.is_some_and(|sc| sc.seq == w.seq) {
            self.screen = None;
        }
        self.grab = None;
        self.set_focus(None);
        union(area, bar_area_at())
    }

    /// Takes window `i` off the desk; returns the area it leaves. The rest
    /// move down one; a program's memory stays mapped (the next window gets
    /// its own).
    fn remove(&mut self, i: usize) -> Rect {
        let mut area = self.windows[i].map_or((0, 0, 0, 0), |w| w.area());
        if let Some(w) = self.windows[i].filter(|w| !w.hidden) {
            let (ww, wh) = w.size();
            self.vanish = Some(((w.at.0, w.at.1, ww, wh), 0));
        }
        if let Some(w) = self.windows[i] {
            // A program's window picture goes back to the system; the
            // Welcome window's is kept for next time.
            if w.content.is_some() && !w.pic.is_null() {
                let _ = neo_rt::unmap(w.pic as *const u8);
            }
            if self.is_screen(&w) {
                self.screen = None;
                area = full_at();
            }
            if self.slide.is_some_and(|sl| sl.seq == w.seq) {
                self.slide = None;
                area = union(area, bar_area_at());
            }
        }
        for j in i..MAX_WINDOWS - 1 {
            self.windows[j] = self.windows[j + 1];
        }
        self.windows[MAX_WINDOWS - 1] = None;
        self.grab = None;
        area
    }

    /// Brings the Welcome window back, or to the front if it is there.
    /// Returns the area to draw, or None if the desk is full.
    fn welcome(&mut self) -> Option<Rect> {
        let i = match self.windows.iter().position(|w| w.is_some_and(|w| w.content.is_none())) {
            Some(i) => {
                let i = self.raise(i);
                if let Some(w) = self.windows[i].as_mut() {
                    w.hidden = false;
                    // Its page may have changed (About or Help).
                    w.stale = true;
                }
                i
            }
            None => {
                let slot = self.windows.iter().position(|w| w.is_none())?;
                self.seq += 1;
                self.windows[slot] = Some(Window {
                    at: (90, 100),
                    title: [0; 8],
                    seq: self.seq,
                    hidden: false,
                    content: None,
                    pic: self.welcome_pic,
                    stale: true,
                    view: None,
                    restore: None,
                    before: None,
                    widget: false,
                    icon: false,
                    frozen: false,
                });
                slot
            }
        };
        self.set_focus(None);
        Some(union(self.windows[i]?.area(), bar_area_at()))
    }

    /// A program opens a window with its pixels in shared memory `handle`.
    /// Returns the area to draw, or None if it was refused.
    fn open(&mut self, owner: u64, size: u64, handle: Option<neo_rt::Handle>) -> Option<Rect> {
        let handle = handle?;
        let (w, h) = ((size >> 16) as i32 & 0xFFFF, size as i32 & 0xFFFF);
        // Bits 32 to 63: the block's own size, when it is larger than what
        // is drawn at first (a window that follows its size, step 139).
        let (bw, bh) = match ((size >> 48) as i32 & 0xFFFF, (size >> 32) as i32 & 0xFFFF) {
            (0, _) | (_, 0) => (w, h),
            (bw, bh) => (bw.max(w), bh.max(h)),
        };
        let slot = self.windows.iter().position(|w| w.is_none());
        let bytes = neo_rt::file_size(handle).ok();
        let fits = bytes.is_some_and(|b| b >= (bw * bh * 4) as u64);
        let ok = slot.is_some()
            && fits
            && bw <= MAX_DESK_W
            && bh <= MAX_DESK_H
            && (1..=MAX_CONTENT.0).contains(&w)
            && (1..=MAX_CONTENT.1).contains(&h)
            && self.windows.iter().flatten().all(|win| win.content.is_none_or(|c| c.owner != owner));
        let pixels = if ok { neo_rt::map_device(handle).ok() } else { None };
        // The mapping keeps the memory; the handle is not needed any more.
        let _ = neo_rt::close(handle);
        // A window that cannot be shown says so, or its program would wait
        // for keys that never come (round 102).
        let (Some(slot), Some(pixels)) = (slot, pixels) else {
            if let Some((_, port)) = self.events.take() {
                let _ = neo_rt::try_send(port, neo_rt::EVENT_QUIT, 0, 0);
                let _ = neo_rt::close(port);
            }
            return None;
        };
        let title = match self.title.take() {
            Some((from, t)) if from == owner => t,
            _ => *b"Program\0",
        };
        // New windows cascade from the lower right of the desk; a large one
        // moves left and up until it fits above the Bar.
        let (ow, oh) = (w + 2, h + TITLE_H + 2);
        let at = (
            // New windows open in the desk's own 800 x 600 corner, whatever
            // the screen, so that they always come up in the same place.
            (570 - 24 * (slot as i32 - 1)).min(800 - ow - 8).max(8),
            (340 - 24 * (slot as i32 - 1)).min(600 - 41 - oh - 8).max(8),
        );
        // Step 1434: a card stands at the right edge, beside the program.
        let at = if owner & CARD_OWNER != 0 { ((desk_w() - ow - 16).max(8), desk_top() + 12) } else { at };
        // Step 1418: a program opens where its window was last put, if it
        // still fits on the desk.
        let at = kept_place(title)
            .filter(|&(x, y)| x >= 0 && y >= desk_top() && x + ow <= desk_w() && y + oh <= desk_h() - 41)
            .unwrap_or(at);
        let events = match self.events.take() {
            Some((from, port)) if from == owner => Some(port),
            Some((_, port)) => {
                let _ = neo_rt::close(port);
                None
            }
            None => None,
        };
        // Step 1500: what the program draws in, before its first picture.
        if let Some(port) = events {
            let _ = neo_rt::try_send(port, neo_rt::EVENT_LOOK, contrast_mode(), eye_now());
        }
        self.seq += 1;
        let content =
            Some(Content { pixels: pixels as *const u32, w, h, stride: bw, cap_h: bh, owner, events, asked: false });
        let pic = picture_memory(ow, oh);
        let win = Window {
            at,
            title,
            seq: self.seq,
            hidden: false,
            content,
            pic,
            stale: true,
            view: None,
            restore: None,
            before: None,
            widget: false,
            icon: false,
            frozen: false,
        };
        self.windows[slot] = Some(win);
        // A new window comes up in front and gets the keys.
        self.set_focus(events);
        sound::moment("open");
        Some(union(win.area(), bar_area_at()))
    }

    /// The area of `owner`'s window, to show what it drew; its picture is
    /// made again before the next drawing.
    /// `size` not 0: the program draws at a new size now (width << 16 |
    /// height, within its block), after its window was resized.
    fn drawn(&mut self, owner: u64, size: u64) -> Option<Rect> {
        let screen = self.screen;
        let w = self.windows.iter_mut().flatten().find(|w| w.content.is_some_and(|c| c.owner == owner))?;
        let old = w.area();
        // A paused program does not draw: drawing means it goes on again
        // (THAW in Neo DOS), so the frost goes (step 769).
        let thawed = core::mem::take(&mut w.frozen);
        if size != 0 {
            if let Some(c) = w.content.as_mut() {
                c.w = ((size >> 16) as i32 & 0xFFFF).clamp(1, c.stride);
                c.h = (size as i32 & 0xFFFF).clamp(1, c.cap_h);
            }
        }
        w.stale = true;
        if size != 0 || thawed {
            return Some(union(union(old, w.area()), if thawed { bar_area_at() } else { old }));
        }
        Some(match screen {
            Some(sc) if sc.seq == w.seq => (0, sc.y, desk_w(), desk_h() - sc.y),
            _ => w.area(),
        })
    }
}

neo_rt::version!("display 0.6 (29.11.2026)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    if set_mode().is_err() {
        return 1;
    }
    let Ok(fb) = neo_rt::map_device(FRAMEBUFFER) else { return 2 };
    // The desk fills the screen, up to the size its back buffer may have
    // (2560 x 1440); a larger screen gets the desk in the middle, and the
    // rest stays black. An 800 x 600 screen is the desk's own size.
    let (mw, mh, mpitch) = neo_rt::screen_mode(FRAMEBUFFER).unwrap_or((800, 600, 3200));
    let pitch = (mpitch / 4) as i32;
    let (dw, dh) = ((mw as i32).clamp(800, MAX_DESK_W), (mh as i32).clamp(600, MAX_DESK_H));
    DESK_W.store(dw, Ordering::Relaxed);
    DESK_H.store(dh, Ordering::Relaxed);
    let (ox, oy) = (((mw as i32 - dw) / 2).max(0), ((mh as i32 - dh) / 2).max(0));
    if (mw as i32, mh as i32) != (dw, dh) {
        for y in 0..mh as i32 {
            for x in 0..mw as i32 {
                unsafe { (fb as *mut u32).offset((y * pitch + x) as isize).write_volatile(0) };
            }
        }
    }
    let front = unsafe { (fb as *mut u32).offset((oy * pitch + ox) as isize) };
    // The back buffer: desk_w() x desk_h() pixels of ordinary memory.
    let pages = ((desk_w() * desk_h() * 4) as u64).div_ceil(4096);
    let Ok(back) = neo_rt::share(pages).and_then(neo_rt::map_device) else { return 3 };
    // The mode is desk_w() x desk_h() at 32 bits, the whole framebuffer is mapped, and
    // the back buffer is as large.
    let mut screen = unsafe { Screen::new(back as *mut u32, desk_w(), desk_h()) };
    // The wallpaper's picture, as large (without it the wallpaper is drawn
    // every time).
    take_letters();
    WALL.store(picture_memory(desk_w(), desk_h()), Ordering::Relaxed);
    paint_wall();
    let mut out = Compositor {
        front,
        pitch,
        back: back as *const u32,
        arrow: None,
        size_shape: false,
        copied: 0,
        fb: fb as *mut u32,
        mode: (mw as i32, mh as i32),
        scale: 100,
        off: (0, 0),
    };
    let welcome_pic = picture_memory(WIN_W, WIN_H);
    let welcome = Window {
        at: (90, 100),
        title: [0; 8],
        seq: 0,
        hidden: false,
        content: None,
        pic: welcome_pic,
        stale: true,
        view: None,
        restore: None,
        before: None,
        widget: false,
        icon: false,
        frozen: false,
    };
    let mut desk = Desk {
        windows: [Some(welcome), None, None, None],
        grab: None,
        inside: None,
        pick: None,
        moves: None,
        buttons: 0,
        title: None,
        events: None,
        focus: None,
        seq: 0,
        freed: 0,
        screen: None,
        slide: None,
        vanish: None,
        welcome_pic,
        sizing: None,
        last_title: None,
        last_icon: None,
        last_thing: None,
        last_bar: None,
        turns: 0,
    };
    let mut dog = Dijana::new();
    let mut calc = Calc::new();
    let mut readings = neo_rt::Stats::default();
    read_vram();
    measure(&mut readings);
    let mut shown = time().unwrap_or((12, 0, 0));
    desk.refresh();
    repaint(&screen, full_at(), &desk, shown, &dog, &calc);
    out.present(full_at());
    let mut redraws = 1; // the first drawing counts
    let mut pointer = None;
    // The button went down on the on-screen keyboard (step 1508).
    let mut osk_down = false;
    // A game holds the mouse (step 1632): moves still waiting are old.
    let mut held = false;
    let mut tips: i64 = 0;
    // Time left before the desk goes, once Dijana has said good night.
    let mut closing: Option<i32> = None;
    // A goodbye screen shown for a moment by GOODBYE TEST (step 875).
    let mut goodbye_preview: Option<i32> = None;
    // The wheel's lines still to scroll, and the window's port (E20).
    let mut wheel: Option<(u64, i64)> = None;
    // Step 1413: a left press held still on the empty desk: when, where.
    let mut hold: Option<(u32, (i32, i32))> = None;
    // Step 1415: when the click being answered came (ticks + 1, 0 none).
    let mut answer_from: u32 = 0;
    // A tile being moved: which, where the pointer took it, its offset then.
    let mut tile_grab: Option<(usize, (i32, i32), (i32, i32))> = None;
    // The window whose name the menu bar shows (UX review B2): its seq + 1,
    // 0 for none.
    let mut named_front: u64 = 0;
    loop {
        // Orders, windows and pointer moves; what needs drawing is
        // gathered into one rectangle.
        let mut dirty: Option<Rect> = None;
        let mut add = |r: Rect| dirty = Some(dirty.map_or(r, |d| union(d, r)));
        while let Ok(Some(mut m)) = neo_rt::try_recv(CONTROL) {
            // Step 1434: a program's second window, a card, is kept under
            // an owner of its own.
            if m.tag & neo_rt::WINDOW_SECOND != 0 {
                m.tag &= !neo_rt::WINDOW_SECOND;
                m.sender |= CARD_OWNER;
            }
            match m.tag {
                QUIT if m.a0 == neo_rt::QUIT_GOOD_NIGHT && closing.is_none() => {
                    // Shutting down: a moment for her good night first.
                    add(dog.good_night());
                    closing = Some(GOOD_NIGHT_MS);
                    // Step 875: the goodbye screen, not on a restart (a1).
                    if GOODBYE_ON.load(Ordering::Relaxed) && m.a1 == 0 {
                        let hour = time().map_or(12, |t| t.0);
                        GOODBYE.store(goodbye_kind(hour), Ordering::Relaxed);
                        closing = Some(GOODBYE_MS);
                        add(full_at());
                    }
                }
                // Any key skips the goodbye screen (the kernel sends the
                // keys here while it is up).
                neo_rt::EVENT_KEY if closing.is_some() && GOODBYE.load(Ordering::Relaxed) != 0 => {
                    closing = Some(0);
                }
                neo_rt::POINTER_ROW => match m.a0 {
                    // Your own pointer, row by row (step 371).
                    r @ 0..=18 => {
                        for (c, cell) in custom_arrow()[r as usize].iter_mut().enumerate() {
                            *cell = match (m.a1 >> (2 * c)) & 3 {
                                1 => b'#',
                                2 => b'o',
                                _ => b' ',
                            };
                        }
                    }
                    97 => {
                        // POINTER EDIT: the editor in the Welcome window.
                        if let Some(r) = show_page(&mut desk, 0) {
                            add(r);
                        }
                        MORE_PAGE.store(POINTER_EDITOR, Ordering::Relaxed);
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                    98 | 99 => {
                        CUSTOM_ARROW_ON.store(m.a0 == 98, Ordering::Relaxed);
                        add(full_at());
                        if MORE_PAGE.load(Ordering::Relaxed) == POINTER_EDITOR {
                            if let Some(r) = desk.welcome() {
                                add(r);
                            }
                        }
                    }
                    _ => {}
                },
                neo_rt::TIMETRIP_SHOW => {
                    TIMETRIP_KIND.store(m.a0.clamp(1, 2), Ordering::Relaxed);
                    TIMETRIP_FROM.store(ticks(), Ordering::Relaxed);
                    add(timetrip_at());
                }
                neo_rt::HELP_NOT_HELPED => {
                    dog.say(
                        "Hvala, zapisano. Ova strana će biti bolja.",
                        "Thank you, noted. This page will get better.",
                    );
                    dog.wake();
                    add(union(dog_at(), bubble_at()));
                }
                neo_rt::POINTER_THEME => {
                    POINTER_THEMED.store(m.a0 == 1, Ordering::Relaxed);
                    add(full_at());
                }
                neo_rt::LOOK_FX if m.a0 == 1 => {
                    // CLASH (step 308): three seconds of loading stripes.
                    SPECTRUM_LOADING.store(true, Ordering::Relaxed);
                    SPECTRUM_LOADING_TILL.store(ticks().wrapping_add(300), Ordering::Relaxed);
                    if LOOK.load(Ordering::Relaxed) == SPECTRUM_LOOK {
                        paint_wall();
                        add(full_at());
                    }
                }
                neo_rt::LOOK_FX if (3..=7).contains(&m.a0) => {
                    // Round 9: glass solid (317), Retro Window's variant
                    // (318), Turbo Black's mode (377), Night Cat purple
                    // (378), GEM menus on touch (322).
                    match m.a0 {
                        3 => GLASS_SOLID.store(m.a1 == 1, Ordering::Relaxed),
                        4 => RETRO_MODE.store(m.a1.min(2), Ordering::Relaxed),
                        5 => TURBO16_ON.store(m.a1 == 16, Ordering::Relaxed),
                        6 => NIGHT_PURPLE.store(m.a1 == 1, Ordering::Relaxed),
                        _ => GEM_DROP.store(m.a1 == 1, Ordering::Relaxed),
                    }
                    paint_wall();
                    add(full_at());
                }
                neo_rt::LOOK_FX if m.a0 == 12 => {
                    // Bright Pane's dark panels (step 1358).
                    BRIGHT_DARK_ON.store(m.a1 == 1, Ordering::Relaxed);
                    paint_wall();
                    add(full_at());
                }
                neo_rt::LOOK_FX if m.a0 == 8 => {
                    // GRAMOPHONE SKIN (steps 312, 328, 441); in Roots it
                    // shows the turntable on the desk too. Elsewhere the
                    // skin is the Sound Box window's alone (round 89).
                    roots::SKIN.store(m.a1.min(6), Ordering::Relaxed);
                    if roots::on() {
                        roots::SHOWN.store(true, Ordering::Relaxed);
                        roots::PICKED.store(true, Ordering::Relaxed);
                    }
                    add(full_at());
                }
                neo_rt::LOOK_FX if m.a0 == 11 => {
                    // PAPER ON|OFF and the Offline day (step 577b).
                    PAPER_ON.store(m.a1 == 1, Ordering::Relaxed);
                    paint_wall();
                    if m.a1 == 1 {
                        dog.say("Papir: dan bez mreže, tiho i mirno.", "Paper: an offline day, quiet and calm.");
                    }
                    add(full_at());
                }
                neo_rt::LOOK_FX if m.a0 == 9 || m.a0 == 10 => {
                    // THEME CENTRAL (step 439) and ERA (step 440): the page
                    // in the Welcome window.
                    if let Some(r) = show_page(&mut desk, 0) {
                        add(r);
                    }
                    MORE_PAGE.store(if m.a0 == 9 { THEME_CENTRAL } else { TIME_MACHINE }, Ordering::Relaxed);
                    if let Some(r) = desk.welcome() {
                        add(r);
                    }
                }
                neo_rt::RESIDENT => {
                    RESIDENT.store(m.a0.min(4), Ordering::Relaxed);
                    match m.a0 {
                        0 => dog.say("Dijana je opet tu.", "Dijana is back."),
                        1 => {
                            dog.say("Mangulica njuši fajlove kao tartufe.", "The Mangalica sniffs files like truffles.")
                        }
                        2 => dog.say("Mačka spava na Traci. Mjau.", "The Cat sleeps on the Bar. Miaow."),
                        3 => dog.say(
                            "Šimpanza nosi alat i sve popravlja.",
                            "The Chimpanzee carries tools and fixes it all.",
                        ),
                        _ => dog.say("Bez stanara. Logo je NB.", "No resident. The logo is NB."),
                    }
                    add(full_at());
                }
                neo_rt::DESK_MORE => {
                    // Round 11 (desk tag 49): savers, the light strip, trust
                    // colours, Concert mode.
                    match m.a0 {
                        1 => {
                            savers::KIND.store(m.a1.min(4), Ordering::Relaxed);
                        }
                        2 => savers::AFTER_MS.store((m.a1.clamp(10, 86_400) * 1000) as i32, Ordering::Relaxed),
                        3 => savers::test(),
                        4 => savers::STRIP.store(m.a1 == 1, Ordering::Relaxed),
                        5 => savers::TRUST.store(m.a1 == 1, Ordering::Relaxed),
                        6 => savers::CONCERT.store(m.a1 == 1, Ordering::Relaxed),
                        // Owner, 2026-12-27: Neo DOS starts put away, in the
                        // Neo menu (the boot menu's `neo.dos=menu`).
                        // HANGS TEST (round 101): the desk ends, or stops
                        // drawing, on purpose, to see it come back.
                        97 => panic!("HANGS TEST: the desk ended on purpose"),
                        98 => loop {
                            core::hint::spin_loop();
                        },
                        11 => {
                            if let Some(i) = desk.neodos() {
                                if let Some(w) = desk.windows[i].as_mut() {
                                    w.hidden = true;
                                }
                                DOS_PARKED.store(true, Ordering::Relaxed);
                                desk.set_focus(None);
                            }
                        }
                        // Step 1261: FX TEST, measured in the loop below.
                        8 => FX_TEST.store(true, Ordering::Relaxed),
                        // Step 1415: SPEED ANSWER, the clicks' answer times.
                        10 => answer_report(m.a1 == 1),
                        // Step 996: TIMER <minutes> from Neo DOS, a1 seconds (0 stops it).
                        9 => {
                            let at = if m.a1 == 0 { 0 } else { neo_rt::clock() + m.a1.min(86_400) };
                            TIMER_AT.store(at, Ordering::Relaxed);
                            TIMER_SECS.store(m.a1, Ordering::Relaxed);
                        }
                        _ => savers::pulse(),
                    }
                    if m.a0 == 4 && m.a1 == 1 {
                        savers::pulse();
                    }
                    add(full_at());
                }
                neo_rt::ANIM => {
                    match m.a0 {
                        0 | 1 => anim::ON.store(m.a0 == 1, Ordering::Relaxed),
                        // Step 610: music starts; the beat and its length.
                        3 => {
                            anim::BEAT.store((m.a1 & 0xFFFF) as u32, Ordering::Relaxed);
                            anim::LEFT.store((m.a1 >> 16).min(600_000) as u32, Ordering::Relaxed);
                            savers::pulse();
                        }
                        _ => {
                            anim::ON.store(true, Ordering::Relaxed);
                            anim::SCENE.store(m.a1.min(8), Ordering::Relaxed);
                        }
                    }
                    add(full_at());
                }
                neo_rt::LOOK_FX if m.a0 == 14 || m.a0 == 15 => {
                    // Step 1438: my set's colour (place << 24 | colour) or
                    // its base set; redrawn after the last of each eight.
                    // Only this thread writes MINE_SET.
                    let mine = unsafe { &mut *core::ptr::addr_of_mut!(MINE_SET) };
                    if m.a0 == 14 {
                        mine.palette[(m.a1 >> 24) as usize & 15] = (m.a1 & 0xFF_FFFF) as u32;
                    } else if let Some(b) = neo_gfx::icons::LOOK_SETS.get(m.a1 as usize) {
                        mine.style = b.style;
                    }
                    if ICON_SET.load(Ordering::Relaxed) == 100 && (m.a0 == 15 || m.a1 >> 24 & 7 == 7) {
                        paint_wall();
                        add(full_at());
                    }
                }
                // Steps 1468 and 1473: the sound font, clicks and volume,
                // then the notes of a font of your own.
                neo_rt::LOOK_FX if m.a0 == 19 => sound::set(m.a1),
                neo_rt::LOOK_FX if m.a0 == 20 => sound::note(m.a1),
                // Step 1347: the mini player on the Bar.
                neo_rt::LOOK_FX if (22..=24).contains(&m.a0) => {
                    let was = mini::at();
                    match m.a0 {
                        22 => mini::state(m.a1),
                        23 => mini::name(m.a1),
                        _ => mini::ON.store(m.a1 != 0, Ordering::Relaxed),
                    }
                    if mini::at() != was {
                        add(bar_area_at());
                    } else if let Some(r) = was {
                        add(r);
                    }
                }
                neo_rt::LOOK_FX if m.a0 == 21 => sound::AMBIENT.store(m.a1, Ordering::Relaxed),
                neo_rt::LOOK_FX if m.a0 == 25 => {
                    // ICONS LABEL (step 1685).
                    add(icons_area());
                    LABELS.store(m.a1, Ordering::Relaxed);
                    add(icons_area());
                }
                neo_rt::LOOK_FX if (16..=18).contains(&m.a0) => {
                    // Round 86: ICONS MIX (16, group << 8 | set code), ICONS
                    // SIZE (17, px) and ICONS TAKE (18, icon << 8 | set
                    // code); 0xFFFF forgets all, 0xFFFE redraws.
                    let table: &[AtomicU64] = if m.a0 == 16 { &ICON_MIX } else { &ICON_PICK };
                    let redraw = match (m.a0, m.a1) {
                        (17, px) => {
                            // The old column is cleared with the new one.
                            add(icons_area());
                            DESK_ICON_SIZE.store(px.clamp(16, neo_gfx::icons::MAX_SIZE as u64), Ordering::Relaxed);
                            true
                        }
                        (_, 0xFFFF) => {
                            table.iter().for_each(|t| t.store(0, Ordering::Relaxed));
                            false
                        }
                        (_, 0xFFFE) => true,
                        (_, v) => {
                            if let Some(t) = table.get((v >> 8) as usize) {
                                t.store(v & 0xFF, Ordering::Relaxed);
                            }
                            false
                        }
                    };
                    if redraw {
                        paint_wall();
                        add(full_at());
                    }
                }
                neo_rt::LOOK_FX if m.a0 == 13 => {
                    // Step 1437: ICONS SET, the desk icons redrawn.
                    ICON_SET.store(m.a1, Ordering::Relaxed);
                    paint_wall();
                    add(full_at());
                }
                neo_rt::LOOK_FX if m.a0 == 2 => {
                    // The ICE stipple (step 267, Q3).
                    ICE_STIPPLE.store(m.a1 == 1, Ordering::Relaxed);
                    if ice() {
                        paint_wall();
                        add(full_at());
                    }
                }
                neo_rt::GOODBYE => match m.a0 {
                    0 | 1 => GOODBYE_ON.store(m.a0 == 1, Ordering::Relaxed),
                    // GOODBYE TEST: two seconds now, the desk stays; 4 is
                    // the welcome (step 899), 5 the log off (step 900).
                    kind => {
                        let show = match kind {
                            3 => 2,
                            4 => 3,
                            5 => 4,
                            _ => 1,
                        };
                        GOODBYE.store(show, Ordering::Relaxed);
                        goodbye_preview = Some(GOODBYE_MS);
                        add(full_at());
                    }
                },
                QUIT => closing = Some(0),
                neo_rt::DIJANA_TIP => {
                    if let Some(r) = dog.tip(m.a0) {
                        tips += 1;
                        add(r);
                    }
                }
                // F1 (step 733): the short help of the window in front.
                // Step 1357: Alt+F4 closes the window in front, as its X does.
                neo_rt::DESK_KEY if m.a0 == 0x1D => {
                    if let Some(i) = crate::front(&desk.windows) {
                        if let Some(r) = desk.close_window(i) {
                            add(r);
                        }
                    }
                    if DOS_X_CLICKED.load(Ordering::Relaxed) {
                        add(union(dog_at(), bubble_at()));
                    }
                }
                // Step 628: pause, next and previous on headphones.
                neo_rt::DESK_KEY if m.a0 == 0x10 => {
                    mini::button(&desk.windows, crate::front(&desk.windows), m.a1);
                }
                neo_rt::DESK_KEY if m.a0 == 0x1C => {
                    let own = front_self_help(&desk);
                    if let Some(r) = help_this(&mut desk) {
                        add(r);
                    }
                    if !own {
                        dog.say("Kratka pomoć je u Neo DOS-u.", "The short help is in Neo DOS.");
                        add(union(dog_at(), bubble_at()));
                    }
                }
                // Steps 920, 921, 991 and 992: Win+U undo, Win+R redo,
                // Win+Space one search, Win+A the Quick panel, Win+,
                // the settings of the program in front.
                neo_rt::DESK_KEY if (m.a0 as u8).eq_ignore_ascii_case(&b'u') => {
                    if let Some(r) = run_dos(&mut desk, &["undo"]) {
                        add(r);
                    }
                }
                neo_rt::DESK_KEY if (m.a0 as u8).eq_ignore_ascii_case(&b'r') => {
                    if let Some(r) = run_dos(&mut desk, &["redo"]) {
                        add(r);
                    }
                }
                neo_rt::DESK_KEY if m.a0 == b' ' as u64 => {
                    // The line waits for the word: FIND ALL typed, no Enter.
                    let r = desk.neodos().and_then(|i| desk.bring_back(i));
                    for &b in core::iter::once(&0x18u8).chain(b"find all ".iter()) {
                        let _ = neo_rt::type_to_console(FOCUS, b);
                    }
                    if let Some(r) = r {
                        add(r);
                    }
                    dog.say("Upiši reč i Enter.", "Type a word and press Enter.");
                    add(union(dog_at(), bubble_at()));
                }
                neo_rt::DESK_KEY if (m.a0 as u8).eq_ignore_ascii_case(&b'a') => {
                    QUICK_OPEN.store(!QUICK_OPEN.load(Ordering::Relaxed), Ordering::Relaxed);
                    add(union(quick_at(), quick_box_at()));
                }
                neo_rt::DESK_KEY if m.a0 == b',' as u64 => {
                    let name = front_name(&desk);
                    if let Some(r) = settings_here(&mut desk, name.as_str()) {
                        add(r);
                    }
                }
                // Win+D (step 821): quick capture into DreamCatcher's Inbox.
                neo_rt::DESK_KEY if m.a0 == b'd' as u64 || m.a0 == b'D' as u64 => {
                    if let Some(r) = quick_note(&mut desk) {
                        add(r);
                    }
                    dog.say("Napiši belešku i Enter.", "Type the note and press Enter.");
                    add(union(dog_at(), bubble_at()));
                }
                // Win+Shift+C (step 740): Snaps, the camera.
                neo_rt::DESK_KEY if m.a0 == b'c' as u64 => {
                    if let Some(r) = run_dos(&mut desk, &["snaps"]) {
                        add(r);
                    }
                }
                // Win+Shift+P and Win+Shift+R: where the picture or take went.
                neo_rt::DESK_KEY if m.a0 == 0x1B => {
                    let (to, what) = (m.a1 & 3, m.a1 >> 2 & 3);
                    let (sr, en) = match (what, to) {
                        (3, _) => ("Snimak nije uspeo (GRAB kaže zašto).", "The grab failed (GRAB says why)."),
                        (2, _) => ("Snimanje ekrana je stalo.", "Screen recording stopped."),
                        (1, 2) => ("Snimam ekran na stik, 60 s.", "Recording the screen to the stick, 60 s."),
                        (1, 1) => ("Snimam ekran na disk, 60 s.", "Recording the screen to the disk, 60 s."),
                        (1, _) => ("Snimam ekran u TEMP:, 60 s.", "Recording the screen into TEMP:, 60 s."),
                        (_, 2) => ("Slika ekrana je na stiku (USB0:t/).", "The picture is on the stick (USB0:t/)."),
                        (_, 1) => ("Slika ekrana je na disku (DH0:t/).", "The picture is on the disk (DH0:t/)."),
                        _ => ("Slika ekrana je u TEMP:.", "The picture is in TEMP:."),
                    };
                    dog.say(sr, en);
                    add(union(dog_at(), bubble_at()));
                    // Step 1236: the small picture in the corner.
                    if what == 0 {
                        thumb::start(to, m.a1 >> 8);
                        add(thumb::at(desk_w(), desk_h()));
                    }
                }
                // The lock screen (step 768): the kernel's messages. 0x1A,
                // since 0x1D is Alt+F4 (CLOSE_TAP), which used to catch
                // them first and close the front window (round 73 fix).
                neo_rt::DESK_KEY if m.a0 == 0x1A => {
                    if lock_message(m.a1) {
                        add(full_at());
                    }
                }
                // Step 1508: the on-screen keyboard takes the pointer first,
                // on the lock screen too.
                neo_rt::POINTER_MOVED
                    if osk::visible() && !held && {
                        let sc = SCALE.load(Ordering::Relaxed).max(100) as i32;
                        let p = (
                            (m.a0 as i32 * 100 / sc).min(desk_w() - 1),
                            ((m.a1 & 0xFFFF) as i32 * 100 / sc).min(desk_h() - 1),
                        );
                        let buttons = m.a1 >> 16;
                        // A button that went down elsewhere (a drag) stays there.
                        let taken = if desk.buttons & 7 != 0 && !osk_down {
                            None
                        } else {
                            osk::pointer(p, buttons & 1 != 0 && !osk_down, buttons & 1 != 0)
                        };
                        if taken == Some(true) {
                            add(osk::at());
                        }
                        // Until the button is let go, the press is the board's.
                        let on_it = osk::describe(p).is_some() && taken.is_some() || osk_down && buttons & 1 != 0;
                        osk_down = on_it && buttons & 1 != 0;
                        if on_it {
                            pointer = Some(p);
                            if READER_ON.load(Ordering::Relaxed)
                                && osk::describe(p).is_some_and(|t| set_reader(t.as_str()))
                            {
                                add(reader_at());
                            }
                        }
                        on_it
                    } => {}
                // While locked the pointer does nothing on the desk.
                neo_rt::POINTER_WHEEL | neo_rt::POINTER_MOVED if LOCK_ON.load(Ordering::Relaxed) => {}
                neo_rt::POINTER_WHEEL => {
                    // A game holds the mouse: the wheel is its own (1640).
                    if held {
                        if let Some(p) = desk.focus {
                            let _ = neo_rt::try_send(p, neo_rt::EVENT_WHEEL, m.a0, 0);
                        }
                        continue;
                    }
                    // Step 1473: a wheel step, as a detent.
                    sound::click(3);
                    // Over the mini player: the music's volume (step 1347).
                    if pointer.and_then(mini::hit).is_some() {
                        mini::key(&desk.windows, if (m.a0 as i64) < 0 { b'+' } else { b'-' });
                        continue;
                    }
                    // A long page of Prefs: its next or last part.
                    let (px, py, pw, ph) = prefs_at();
                    let on = |p: &(i32, i32)| (px..px + pw).contains(&p.0) && (py..py + ph).contains(&p.1);
                    if PREFS_OPEN.load(Ordering::Relaxed) >= 2 && pointer.as_ref().is_some_and(on) {
                        if let Some(r) = prefs_turn((m.a0 as i64).signum() as i32) {
                            add(r);
                        }
                        continue;
                    }
                    // The Neo Kit's list scrolls itself (step 222).
                    let kit = pointer.is_some_and(|p| desk.kit_wheel(p, m.a0 as i64));
                    if kit {
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                    // To the window under the pointer, if its program listens.
                    let port = pointer
                        .filter(|_| !kit)
                        .and_then(|p| desk.hit(p))
                        .and_then(|i| desk.windows[i])
                        .and_then(|w| w.content)
                        .and_then(|c| c.events);
                    if let Some(port) = port {
                        // Smooth scrolling (E20): the steps become lines
                        // the loop sends a few a frame. Another window
                        // first gets what was left for the last one.
                        if let Some((was, left)) = wheel.filter(|w| w.0 != port) {
                            let _ = neo_rt::try_send(was, neo_rt::EVENT_WHEEL, left as u64, neo_rt::WHEEL_IN_LINES);
                            wheel = None;
                        }
                        if m.a1 & 2 != 0 {
                            // Ctrl held (step 1601): the program's zoom, step
                            // by step.
                            let _ = neo_rt::try_send(port, neo_rt::EVENT_WHEEL, m.a0, m.a1 << 8);
                        } else if effects::motion() {
                            let left = wheel.map_or(0, |w| w.1) + m.a0 as i64 * effects::WHEEL_LINES;
                            wheel = (left != 0).then_some((port, left));
                        } else {
                            let _ = neo_rt::try_send(port, neo_rt::EVENT_WHEEL, m.a0, 0);
                        }
                    }
                }
                neo_rt::POINTER_MOVED if held && m.sender != 1 => {}
                neo_rt::POINTER_MOVED => {
                    held = false;
                    if srbija::activity() | savers::activity() | savers::concert_activity() {
                        add(full_at());
                    }
                    let sc = SCALE.load(Ordering::Relaxed).max(100);
                    let p = (
                        (m.a0 as i32 * 100 / sc).min(desk_w() - 1),
                        ((m.a1 & 0xFFFF) as i32 * 100 / sc).min(desk_h() - 1),
                    );
                    pointer = Some(p);
                    if READER_ON.load(Ordering::Relaxed) {
                        let said = desk.describe(p, dog_at());
                        if set_reader(said.as_str()) {
                            add(reader_at());
                        }
                    }
                    let buttons = m.a1 >> 16;
                    // A program's screen in front takes the pointer first.
                    if let Some(r) = desk.screen_pointer(p, buttons) {
                        if let Some(r) = r {
                            add(r);
                        }
                        continue;
                    }
                    let clicked = buttons & !desk.buttons & 1 != 0;
                    // UX review B8: a click anywhere but on Dijana or her
                    // bubble puts the bubble away, so it never stays over
                    // a status line or the text being read.
                    if clicked && dog.says.is_some() {
                        let inside = |(x, y, w, h): Rect| (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1);
                        if !inside(bubble_at()) && !inside(dog_at()) {
                            dog.says = None;
                            add(union(dog_at(), bubble_at()));
                        }
                    }
                    // Step 1415: a press or a let go starts the clock until
                    // the desk has drawn its answer.
                    if buttons != desk.buttons && answer_from == 0 {
                        answer_from = ticks().wrapping_add(1);
                    }
                    // Step 1413: a long press on the empty desk, as on a
                    // touch screen; moving or letting go ends it.
                    if clicked
                        && LONG_PRESS.load(Ordering::Relaxed)
                        && desk.hit(p).is_none()
                        && p.1 >= desk_top()
                        && p.1 < desk_h() - 41
                        && (0..4).all(|i| {
                            tile_at(i)
                                .is_none_or(|(x, y, w, h)| !(x..x + w).contains(&p.0) || !(y..y + h).contains(&p.1))
                        })
                        && !CTX_OPEN.load(Ordering::Relaxed)
                        && !MENU_OPEN.load(Ordering::Relaxed)
                        && MBAR_OPEN.load(Ordering::Relaxed) == 0
                    {
                        hold = Some((ticks(), p));
                    } else if hold
                        .is_some_and(|(_, q)| buttons & 1 == 0 || (p.0 - q.0).abs() > 6 || (p.1 - q.1).abs() > 6)
                    {
                        hold = None;
                    }
                    // Step 1419: try before you click. Pointing at a look
                    // shows it; pointing away puts the old one back; a
                    // click keeps it.
                    let mut kept_preview = false;
                    if LOOK_PREVIEW.load(Ordering::Relaxed) || LOOK_FROM.load(Ordering::Relaxed) != 0 {
                        let want = if LOOK_PREVIEW.load(Ordering::Relaxed) { desk.pointed_look(p) } else { None };
                        if clicked && want.is_some() {
                            kept_preview = LOOK_FROM.swap(0, Ordering::Relaxed) != 0;
                        } else if buttons & 1 == 0 {
                            if let Some(r) = desk.preview_look(want) {
                                sound::click(1);
                                add(r);
                            }
                        }
                    }
                    // Eye candy (steps 427, 428): the pointer finder, the
                    // click ripple, the Boing ball stopping.
                    if let Some(r) = effects::pointer(p, ticks(), clicked, (desk_w(), desk_top())) {
                        add(r);
                    }
                    if desk.grab.is_some() {
                        // Step 1473: the edge the window will lie along.
                        if let Some(r) = effects::snap_at(p, (desk_w(), desk_h(), desk_top())) {
                            sound::click(0);
                            add(r);
                        }
                    }
                    // K39: a window waits for a colour from anywhere; the
                    // back buffer has no pointer drawn on it.
                    if let Some(owner) = desk.pick.filter(|_| clicked) {
                        desk.pick = None;
                        let c = screen.get(p.0, p.1) & 0xFF_FFFF;
                        let port = desk
                            .windows
                            .iter()
                            .flatten()
                            .filter_map(|w| w.content)
                            .find(|c| c.owner == owner)
                            .and_then(|c| c.events);
                        if let Some(port) = port {
                            let _ = neo_rt::try_send(port, neo_rt::EVENT_COLOUR, c as u64, 0);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // The RESET question (step 149, Q12) takes the click
                    // first while it is open; the RESET square opens it.
                    if clicked && RESET_ASK.load(Ordering::Relaxed) {
                        match reset_button(p) {
                            Some(0) => {
                                dog.say("Vidimo se odmah!", "See you in a moment!");
                                add(union(dog_at(), bubble_at()));
                                let _ = neo_rt::restart(FOCUS);
                            }
                            Some(1) => {
                                // Its button says Laku noć: good night at any hour.
                                GOODBYE_NIGHT.store(true, Ordering::Relaxed);
                                let _ = neo_rt::shut_down(FOCUS);
                            }
                            _ => {}
                        }
                        RESET_ASK.store(false, Ordering::Relaxed);
                        add(reset_ask_at());
                        desk.buttons = buttons;
                        continue;
                    }
                    if clicked && ice() && !MENU_OPEN.load(Ordering::Relaxed) {
                        let (x, y, w, h) = reset_box_at();
                        if (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1) {
                            RESET_ASK.store(true, Ordering::Relaxed);
                            add(reset_ask_at());
                            desk.buttons = buttons;
                            continue;
                        }
                    }
                    // The Quick panel (step 991) takes the next click while
                    // it is open; its button opens it.
                    if clicked && QUICK_OPEN.swap(false, Ordering::Relaxed) {
                        add(quick_at());
                        add(quick_box_at());
                        if let Some(k) = quick_item(p) {
                            if let Some(r) = run_dos(&mut desk, &[QUICK_ITEMS[k].1]) {
                                add(r);
                            }
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    if clicked && {
                        let (x, y, w, h) = quick_box_at();
                        (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1)
                    } {
                        QUICK_OPEN.store(true, Ordering::Relaxed);
                        add(quick_at());
                        add(quick_box_at());
                        desk.buttons = buttons;
                        continue;
                    }
                    // Step 628: Bluetooth's button, its window.
                    let blue = bluebar::at()
                        .is_some_and(|(x, y, w, h)| (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1));
                    if clicked && blue {
                        let open = desk
                            .windows
                            .iter()
                            .position(|w| w.is_some_and(|w| w.content.is_some() && w.title.starts_with(b"Bluetoot")));
                        let r = match open {
                            Some(i) => desk.bring_back(i),
                            None => run_dos(&mut desk, &["bluetooth"]),
                        };
                        if let Some(r) = r {
                            add(r);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // The mini player (step 1347): its buttons, the Sound
                    // Box behind the rest, a right click for its next skin.
                    let right = buttons & !desk.buttons & 2 != 0;
                    if let Some(k) = mini::hit(p).filter(|_| clicked || right) {
                        match (right, k) {
                            (true, _) => mini::key(&desk.windows, b'k'),
                            (_, 0) => {
                                // As a window's button: to the front, or to the Bar.
                                let i = mini::window(&desk.windows);
                                let r = match i {
                                    Some(i) if desk.in_front(i) => Some(desk.minimize(i)),
                                    Some(i) => desk.bring_back(i),
                                    None => None,
                                };
                                if let Some(r) = r {
                                    add(r);
                                }
                            }
                            (_, k) => mini::key(&desk.windows, k),
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // The three pages' strip (step 993): a click turns the page.
                    if let Some(k) = page_hit(p).filter(|_| clicked) {
                        let n = [b'1' + k as u8];
                        if let Some(r) = run_dos(&mut desk, &["deskpage ", core::str::from_utf8(&n).unwrap_or("2")]) {
                            add(r);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // The right-click menu (step 613) takes the next click
                    // while it is open; the desk's items are the Neo menu's.
                    let mut chosen = None;
                    if clicked && CTX_OPEN.load(Ordering::Relaxed) {
                        CTX_OPEN.store(false, Ordering::Relaxed);
                        add(ctx_at());
                        let tile = tile_ctx();
                        match (ctx_item(p), ctx_window()) {
                            (Some(k), None) if k < tile.len() => {
                                // A tile's own item: its Neo DOS command.
                                if let Some(r) = run_dos(&mut desk, &[tile[k].1]) {
                                    add(r);
                                }
                                CTX_TILE.store(0, Ordering::Relaxed);
                                desk.buttons = buttons;
                                continue;
                            }
                            (Some(k), None) if DESK_CTX[k] == MBAR_ITEM => {
                                keep_menubar(!mbar_on());
                                desk.buttons = buttons;
                                continue;
                            }
                            (Some(k), None) => chosen = Some(DESK_CTX[k]),
                            (Some(5), Some(seq)) => {
                                // Step 992: PREFS HERE <the window's name>.
                                let mut name = lang::Txt::new();
                                if let Some(w) = desk.windows.iter().flatten().find(|w| w.seq == seq) {
                                    name.push(task_name(w));
                                }
                                if let Some(r) = settings_here(&mut desk, name.as_str()) {
                                    add(r);
                                }
                                desk.buttons = buttons;
                                continue;
                            }
                            (Some(k), Some(seq)) => {
                                if let Some(r) = desk.window_action(seq, k) {
                                    add(r);
                                }
                                if FREEZE_SAID_NO.swap(false, Ordering::Relaxed) {
                                    dog.say(
                                        "Ovaj prozor radi u Neo DOS-u, a njega ne pauziram.",
                                        "This window runs inside Neo DOS, which I do not pause.",
                                    );
                                }
                                desk.buttons = buttons;
                                continue;
                            }
                            (None, _) => {
                                desk.buttons = buttons;
                                continue;
                            }
                        }
                    }
                    let right = buttons & !desk.buttons & 2 != 0;
                    // The menu bar at the top (step 614): a press on a title
                    // pulls its menu down (again: up); a click on an item, or
                    // the right button let go over one, does it.
                    let pulled = MBAR_OPEN.load(Ordering::Relaxed) as usize;
                    if mbar_on() && chosen.is_none() {
                        let title = mbar_title_at(p);
                        let let_go = desk.buttons & 2 != 0 && buttons & 2 == 0;
                        let (gx, gy, gw, gh) = lang_box_at();
                        if clicked && (gx..gx + gw).contains(&p.0) && (gy..gy + gh).contains(&p.1) {
                            // The language button at the bar's right end.
                            next_language(&mut desk, &mut dog);
                            add(full_at());
                            desk.buttons = buttons;
                            continue;
                        }
                        // Step 952 (the owner, 23 December 2026): a right
                        // click in the top band of the desk, not on a
                        // window, pulls down the menu above the pointer.
                        let band = right
                            && p.1 >= MBAR_H
                            && p.1 < MBAR_H + desk_h() / 8
                            && desk.hit(p).is_none()
                            && !CTX_OPEN.load(Ordering::Relaxed);
                        let title = if band { mbar_title_at((p.0, 2)).or(Some(0)) } else { title };
                        if (clicked || right) && p.1 < MBAR_H || band {
                            add(mbar_area());
                            let to = match title {
                                Some(t) if pulled != t + 1 || right => t + 1,
                                _ => 0,
                            };
                            mbar_pull(to as u64);
                            for flag in [&MENU_OPEN, &CTX_OPEN] {
                                if flag.swap(false, Ordering::Relaxed) {
                                    add(full_at());
                                }
                            }
                            add(mbar_area());
                            desk.buttons = buttons;
                            continue;
                        }
                        if GEM_DROP.load(Ordering::Relaxed) && buttons == 0 && p.1 < MBAR_H {
                            // GEM (step 322, A3): the menu drops when the
                            // pointer touches its title, no click needed.
                            if let Some(t) = title.filter(|&t| t + 1 != pulled) {
                                add(mbar_area());
                                mbar_pull(t as u64 + 1);
                                add(mbar_area());
                                desk.buttons = buttons;
                                continue;
                            }
                        }
                        // A group under the pointer (step 1375): its submenu
                        // opens to the side; the menu stays.
                        let group_at = |p| match mbar_item(pulled - 1, p) {
                            Some(MRow::Act(MAct::Sub(k), _)) => Some(k),
                            _ => None,
                        };
                        if pulled != 0
                            && (buttons & 2 != 0 && !clicked || buttons == 0 && MENU_HOVER.load(Ordering::Relaxed))
                            && !on_sub(pulled - 1, p)
                        {
                            if let Some(k) = group_at(p).filter(|&k| MBAR_SUB.load(Ordering::Relaxed) != k as u64 + 1) {
                                add(mbar_area());
                                MBAR_SUB.store(k as u64 + 1, Ordering::Relaxed);
                                add(mbar_area());
                                desk.buttons = buttons;
                                continue;
                            }
                        }
                        if pulled != 0 && buttons & 2 != 0 && !clicked {
                            // The right button held: moving along the bar
                            // pulls the next menu down.
                            if let Some(t) = title.filter(|&t| t + 1 != pulled) {
                                add(mbar_area());
                                mbar_pull(t as u64 + 1);
                                add(mbar_area());
                            }
                            desk.buttons = buttons;
                            continue;
                        }
                        if pulled != 0 && (clicked || let_go) {
                            let t = pulled - 1;
                            let picked = if on_sub(t, p) {
                                let k = MBAR_SUB.load(Ordering::Relaxed) as usize - 1;
                                mbar_sub_item(t, k, p).map(|(a, id)| (Some(a), id))
                            } else {
                                match mbar_item(t, p) {
                                    Some(MRow::Act(MAct::Sub(k), _)) => {
                                        // A click on a group opens its
                                        // submenu (again: closes it).
                                        add(mbar_area());
                                        let open = MBAR_SUB.load(Ordering::Relaxed) == k as u64 + 1;
                                        MBAR_SUB.store(if open { 0 } else { k as u64 + 1 }, Ordering::Relaxed);
                                        add(mbar_area());
                                        desk.buttons = buttons;
                                        continue;
                                    }
                                    Some(MRow::Head(_)) => {
                                        desk.buttons = buttons;
                                        continue;
                                    }
                                    Some(MRow::Act(a, id)) => Some((Some(a), id)),
                                    None => None,
                                }
                            };
                            if let Some((_, id)) = picked.filter(|(_, id)| *id != NO_FAV) {
                                let used = &FAV_USE[id as usize % FAV_USE.len()];
                                used.store(used.load(Ordering::Relaxed).saturating_add(1), Ordering::Relaxed);
                            }
                            add(mbar_area());
                            mbar_pull(0);
                            match picked.and_then(|(a, _)| a) {
                                Some(MAct::Prefs) => {
                                    if let Some(r) = prefs_open(1) {
                                        add(r);
                                    }
                                }
                                Some(MAct::More) => {
                                    PREFS_MENU_FROM.store(t as u64, Ordering::Relaxed);
                                    if let Some(r) = prefs_open(2 + MENUS_HUB as u64) {
                                        add(r);
                                    }
                                }
                                Some(MAct::Sub(_) | MAct::X(_)) => {}
                                Some(MAct::Usual) => {
                                    // Saved through Neo DOS, as MENU SET FAVS 0.
                                    MENU_FAVS.store(0, Ordering::Relaxed);
                                    type_line(b"menus learn off\r");
                                }
                                Some(MAct::Neo(i)) => chosen = Some(i),
                                Some(MAct::Win(k)) => {
                                    let seq = crate::front(&desk.windows).and_then(|i| desk.windows[i]).map(|w| w.seq);
                                    if let Some(r) = seq.and_then(|seq| desk.window_action(seq, k)) {
                                        add(r);
                                    }
                                }
                                Some(MAct::BarOff) => keep_menubar(false),
                                Some(MAct::SysInfo) => {
                                    // Neo SysInfo (step 422): the last BENCH, or
                                    // BENCH in Neo DOS first (it then opens it).
                                    if SYSINFO_MARKS.load(Ordering::Relaxed) == 0 {
                                        if let Some(i) = desk.neodos() {
                                            if let Some(r) = desk.bring_back(i) {
                                                add(r);
                                            }
                                        }
                                        for b in b"bench\r" {
                                            let _ = neo_rt::type_to_console(FOCUS, *b);
                                        }
                                        dog.say("BENCH meri, par sekundi.", "BENCH is measuring, a few seconds.");
                                    } else {
                                        HELP_PAGE.store(false, Ordering::Relaxed);
                                        ABOUT_PAGE.store(false, Ordering::Relaxed);
                                        TOUR_PAGE.store(0, Ordering::Relaxed);
                                        SYSINFO_PAGE.store(true, Ordering::Relaxed);
                                        RECNIK_PAGE.store(false, Ordering::Relaxed);
                                        KIT_PAGE.store(false, Ordering::Relaxed);
                                        EXTRA_PAGE.store(0, Ordering::Relaxed);
                                        caretaker::PAGE.store(0, Ordering::Relaxed);
                                        LOOKS_PAGE.store(false, Ordering::Relaxed);
                                        REAPER_PAGE.store(false, Ordering::Relaxed);
                                        if let Some(r) = desk.welcome() {
                                            add(r);
                                        }
                                    }
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(MAct::Recnik) => {
                                    // The joke dictionary on the desk (step
                                    // 597): the word of the day and the rest.
                                    if let Some(r) = show_page(&mut desk, 1) {
                                        add(r);
                                    }
                                    // Neo DOS says it too, behind (and counts
                                    // the user's own words, which the page
                                    // does not).
                                    for b in b"recnik dana\r" {
                                        let _ = neo_rt::type_to_console(FOCUS, *b);
                                    }
                                    dog.say("Reč dana i ostale reči.", "Word of the day and more.");
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(MAct::Caretaker) => {
                                    if let Some(r) = show_caretaker(&mut desk, 1) {
                                        add(r);
                                    }
                                    dog.say("Domar: ko radi i koliko.", "The Caretaker: who works, and how much.");
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(MAct::Dos(cmd, _)) => {
                                    // Neo DOS in front, the command typed
                                    // on a fresh line (Ctrl+X first).
                                    if let Some(i) = desk.neodos() {
                                        if let Some(r) = desk.bring_back(i) {
                                            add(r);
                                        }
                                    }
                                    for b in core::iter::once(0x18).chain(cmd.bytes()).chain(core::iter::once(b'\r')) {
                                        let _ = neo_rt::type_to_console(FOCUS, b);
                                    }
                                    dog.say("Neo DOS radi to za tebe.", "Neo DOS runs it for you.");
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(MAct::Grab(video)) => {
                                    // The kernel waits for the menu to close;
                                    // Dijana then says where it went (0x1B).
                                    let _ = neo_rt::grab(FOCUS, neo_rt::GRAB_FROM_MENU, video as u64);
                                }
                                Some(MAct::ManualThis) if front_self_help(&desk) => {
                                    // F2 as the keys ESC O Q, as a terminal sends it.
                                    if let Some(port) = desk.focus {
                                        for b in [0x1Bu8, b'O', b'Q'] {
                                            let _ = neo_rt::try_send(port, neo_rt::EVENT_KEY, b as u64, 0);
                                        }
                                    }
                                }
                                Some(MAct::HelpThis | MAct::ManualThis) => {
                                    if let Some(r) = help_this(&mut desk) {
                                        add(r);
                                    }
                                    dog.say("Kratka pomoć je u Neo DOS-u.", "The short help is in Neo DOS.");
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(MAct::Looks) => {
                                    // Facelifting on the fly (step 438).
                                    if let Some(r) = show_page(&mut desk, 2) {
                                        add(r);
                                    }
                                    dog.say("Klikni izgled. Prozori ostaju gde su.", "Click a look. Windows stay put.");
                                    add(union(dog_at(), bubble_at()));
                                }
                                None => {}
                            }
                            if chosen.is_none() {
                                desk.buttons = buttons;
                                continue;
                            }
                        }
                    }
                    // The Prefs window (step 789's window) takes the
                    // clicks inside it.
                    if (clicked || right) && PREFS_OPEN.load(Ordering::Relaxed) != 0 {
                        let (mine, what, r) = if clicked {
                            prefs_click(p)
                        } else {
                            let (x, y, w, h) = prefs_at();
                            ((x..x + w).contains(&p.0) && (y..y + h).contains(&p.1), PrefsDo::Nothing, None)
                        };
                        if let Some(r) = r {
                            add(r);
                        }
                        match what {
                            PrefsDo::Nothing => {}
                            PrefsDo::Quiet(cmd) => {
                                if !cmd.is_empty() {
                                    dos_quiet(&[cmd]);
                                }
                            }
                            PrefsDo::QuietNum(cmd, v) => {
                                let mut num = [0u8; 20];
                                dos_quiet(&[cmd, fmt_u(v, &mut num)]);
                            }
                            PrefsDo::Front(cmd) => {
                                if let Some(r) = run_dos(&mut desk, &[cmd]) {
                                    add(r);
                                }
                            }
                            PrefsDo::PrefsMore(word) => {
                                let r = if word == "menus" {
                                    run_dos(&mut desk, &["menu"])
                                } else {
                                    run_dos(&mut desk, &["prefs ", word, " more"])
                                };
                                if let Some(r) = r {
                                    add(r);
                                }
                            }
                            PrefsDo::CopyLink(word) => dos_quiet(&["link copy prefs ", word]),
                            PrefsDo::Looks => {
                                if let Some(r) = show_page(&mut desk, 2) {
                                    add(r);
                                }
                            }
                        }
                        if mine {
                            desk.buttons = buttons;
                            continue;
                        }
                    }
                    if right && !RESET_ASK.load(Ordering::Relaxed) && desk.hit(p).is_none() && ctx_tile_at(p) != 0 {
                        // Step 1412: the Clock and the Meter have menus of their own.
                        if CTX_OPEN.load(Ordering::Relaxed) {
                            add(ctx_at());
                        }
                        if MENU_OPEN.swap(false, Ordering::Relaxed) {
                            add(menu_area());
                        }
                        ctx_open(p, None);
                        CTX_TILE.store(ctx_tile_at(p), Ordering::Relaxed);
                        add(ctx_at());
                        desk.buttons = buttons;
                        continue;
                    }
                    if right && !RESET_ASK.load(Ordering::Relaxed) {
                        if let Some(target) = desk.ctx_target(p) {
                            if CTX_OPEN.load(Ordering::Relaxed) {
                                add(ctx_at());
                            }
                            if MENU_OPEN.swap(false, Ordering::Relaxed) {
                                add(menu_area());
                            }
                            ctx_open(p, target);
                            add(ctx_at());
                            desk.buttons = buttons;
                            continue;
                        }
                    }
                    // The Neo menu takes the click first.
                    let open = MENU_OPEN.load(Ordering::Relaxed);
                    let on_button = {
                        let (x, y, w, h) = neo_box_at();
                        (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1)
                    };
                    if (clicked && (open || on_button)) || chosen.is_some() {
                        if chosen.is_none() {
                            MENU_OPEN.store(!open && on_button, Ordering::Relaxed);
                            if !open && on_button {
                                sound::moment("menu");
                            }
                            add(menu_area());
                        }
                        let picked = chosen.or(if open { menu_item(p) } else { None });
                        if open || chosen.is_some() {
                            match picked {
                                Some(0) => {
                                    // Neo DOS's window back from the Bar, in front.
                                    match desk.neodos() {
                                        Some(i) => {
                                            if let Some(r) = desk.bring_back(i) {
                                                add(r);
                                            }
                                        }
                                        None => dog.say("Neo DOS je završio rad.", "Neo DOS has ended."),
                                    }
                                    dog.wake();
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(1) => {
                                    // The Welcome window comes back, in front.
                                    HELP_PAGE.store(false, Ordering::Relaxed);
                                    ABOUT_PAGE.store(true, Ordering::Relaxed);
                                    SYSINFO_PAGE.store(false, Ordering::Relaxed);
                                    RECNIK_PAGE.store(false, Ordering::Relaxed);
                                    KIT_PAGE.store(false, Ordering::Relaxed);
                                    EXTRA_PAGE.store(0, Ordering::Relaxed);
                                    caretaker::PAGE.store(0, Ordering::Relaxed);
                                    LOOKS_PAGE.store(false, Ordering::Relaxed);
                                    REAPER_PAGE.store(false, Ordering::Relaxed);
                                    TOUR_PAGE.store(0, Ordering::Relaxed);
                                    if let Some(r) = desk.welcome() {
                                        add(r);
                                    }
                                    dog.say("Neo Boing Platinum OS", "0.1-dev · Fortress 0.1 · VER ALL: build");
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(2) => {
                                    // The same window shows the help page (the owner's
                                    // report, 30.11.2026), and Dijana a different tip
                                    // at every Help.
                                    HELP_PAGE.store(true, Ordering::Relaxed);
                                    ABOUT_PAGE.store(false, Ordering::Relaxed);
                                    SYSINFO_PAGE.store(false, Ordering::Relaxed);
                                    RECNIK_PAGE.store(false, Ordering::Relaxed);
                                    KIT_PAGE.store(false, Ordering::Relaxed);
                                    EXTRA_PAGE.store(0, Ordering::Relaxed);
                                    caretaker::PAGE.store(0, Ordering::Relaxed);
                                    LOOKS_PAGE.store(false, Ordering::Relaxed);
                                    REAPER_PAGE.store(false, Ordering::Relaxed);
                                    TOUR_PAGE.store(0, Ordering::Relaxed);
                                    if let Some(r) = desk.welcome() {
                                        add(r);
                                    }
                                    let n = HELP_SAID.fetch_add(1, Ordering::Relaxed) as usize % HELP_TIPS.len();
                                    dog.say(HELP_TIPS[n].0, HELP_TIPS[n].1);
                                    dog.wake();
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(TOUR_ITEM) => {
                                    // The first-steps tour from its first page.
                                    if let Some(r) = start_tour(&mut desk, &mut dog) {
                                        add(r);
                                    }
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(LOOK_ITEM) => {
                                    // The next look, at once, as Win+L (all three,
                                    // Roots too).
                                    if desk.set_look(next_look()) {
                                        add(full_at());
                                    }
                                    say_look(&mut dog);
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(LOOK_START_ITEM) => {
                                    // The look chooser (step 148) in Neo DOS, in front.
                                    if let Some(i) = desk.neodos() {
                                        if let Some(r) = desk.bring_back(i) {
                                            add(r);
                                        }
                                    }
                                    for b in b"lookmenu\r" {
                                        let _ = neo_rt::type_to_console(FOCUS, *b);
                                    }
                                    dog.say("Izaberi izgled u Neo DOS-u.", "Pick a look in Neo DOS.");
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(LANG_ITEM) => {
                                    next_language(&mut desk, &mut dog);
                                    add(full_at());
                                }
                                Some(EFFECTS_ITEM) => {
                                    // The next effects profile (step 426);
                                    // Neo DOS keeps it in ENVARC:effects.
                                    let next = effects::next();
                                    if effects::set(
                                        next | effects::reduced_bit() | effects::more_bit(),
                                        effects::extras(),
                                    ) {
                                        desk.restyle();
                                    }
                                    let (sr, en) = effects::name(next);
                                    dog.say(sr, en);
                                    dog.wake();
                                    for b in b"\x18effects ".iter().chain(effects::word(next).as_bytes()).chain(b"\r") {
                                        let _ = neo_rt::type_to_console(FOCUS, *b);
                                    }
                                    add(full_at());
                                }
                                Some(BACKDROP_ITEM) => {
                                    // The next Roots backdrop (step 382).
                                    if roots::on() {
                                        roots::BACKDROP.store(roots::next_backdrop(), Ordering::Relaxed);
                                        paint_wall();
                                        add(full_at());
                                        let (sr, en) =
                                            roots::BACKDROP_NAMES[roots::BACKDROP.load(Ordering::Relaxed) as usize];
                                        dog.say(sr, en);
                                    } else if srbija::on() {
                                        // Ја волим Србију's three (step 592).
                                        srbija::BACKDROP.store(srbija::next_backdrop(), Ordering::Relaxed);
                                        paint_wall();
                                        add(full_at());
                                        let (sr, en) =
                                            srbija::BACKDROP_NAMES[srbija::BACKDROP.load(Ordering::Relaxed) as usize];
                                        dog.say(sr, en);
                                    } else {
                                        dog.say("Pozadine su u Roots izgledu.", "Backdrops come with the Roots look.");
                                    }
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(GRAMOPHONE_ITEM) => {
                                    // The Gramophone tile on or off, in any look (step 383).
                                    let shown = !roots::SHOWN.load(Ordering::Relaxed);
                                    roots::SHOWN.store(shown, Ordering::Relaxed);
                                    roots::PICKED.store(true, Ordering::Relaxed);
                                    if !shown {
                                        roots::PLAYING.store(false, Ordering::Relaxed);
                                    }
                                    add(roots::area());
                                    if shown {
                                        dog.say("Gramofon: klikni na ploču.", "Turntable: click the record.");
                                    } else {
                                        dog.say("Gramofon je sklonjen.", "The turntable is put away.");
                                    }
                                    add(union(dog_at(), bubble_at()));
                                }
                                Some(RESTART_ITEM) => {
                                    // As Shut down, and then the PC starts again (step 138).
                                    dog.say("Vidimo se odmah!", "See you in a moment!");
                                    add(union(dog_at(), bubble_at()));
                                    let _ = neo_rt::restart(FOCUS);
                                }
                                Some(PREFS_ITEM) => {
                                    // Prefs (steps 699 and 789): the window
                                    // with the icons; PREFS in Neo DOS lists
                                    // the same.
                                    if let Some(r) = prefs_open(1) {
                                        add(r);
                                    }
                                }
                                Some(_) => {
                                    // Neo DOS ends; the kernel then stops us with a good night.
                                    let _ = neo_rt::shut_down(FOCUS);
                                }
                                None => {}
                            }
                        }
                        // The desk does not see this click, only that the button is down.
                        desk.buttons = buttons;
                        continue;
                    }
                    // A click on a button of the Grim Reaper (steps 490, 491).
                    if let Some((i, b)) = desk.reaper_button(p).filter(|_| clicked) {
                        let typed: &[u8] = match b {
                            ReaperButton::Continue => {
                                REAPER_PAGE.store(false, Ordering::Relaxed);
                                if let Some(r) = desk.close_window(i) {
                                    add(r);
                                }
                                b""
                            }
                            ReaperButton::Restart => b"guru again\r",
                            ReaperButton::Details => {
                                REAPER_DETAILS.fetch_xor(true, Ordering::Relaxed);
                                if let Some(r) = desk.welcome() {
                                    add(r);
                                }
                                b""
                            }
                            ReaperButton::Save => b"guru save\r",
                            ReaperButton::Report => b"bugreport Guru Meditation #",
                        };
                        for &c in typed {
                            let _ = neo_rt::type_to_console(FOCUS, c);
                        }
                        if b == ReaperButton::Report {
                            // The Guru number and the program's name go in the
                            // report's first line.
                            let t = reaper_text();
                            for part in [reaper_field(t, "guru"), " ", reaper_field(t, "name"), "\r"] {
                                for c in part.bytes() {
                                    let _ = neo_rt::type_to_console(FOCUS, c);
                                }
                            }
                        }
                        if !typed.is_empty() {
                            dog.say("Neo DOS to radi za tebe.", "Neo DOS does it for you.");
                            add(union(dog_at(), bubble_at()));
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // Step 1236: the screen picture's corner.
                    if clicked {
                        if let Some(k) = thumb::click(desk_w(), desk_h(), p) {
                            let path = thumb::path();
                            let r = match k {
                                0 => run_dos(&mut desk, &["copy ", path, " usb0:"]),
                                1 => run_dos(&mut desk, &["sendto ", path]),
                                _ => None,
                            };
                            if let Some(r) = r {
                                add(r);
                            }
                            thumb::hide();
                            add(thumb::at(desk_w(), desk_h()));
                            desk.buttons = buttons;
                            continue;
                        }
                    }
                    // A click on an award's card: Dijana says its line
                    // (step 1379, link L1; each click again).
                    let (ax, ay, aw, ah) = award_at();
                    if clicked && (ax..ax + aw).contains(&p.0) && (ay..ay + ah).contains(&p.1) {
                        if let Some(a) = awards::card() {
                            dog.say(a.line.0, a.line.1);
                            add(union(dog_at(), bubble_at()));
                            desk.buttons = buttons;
                            continue;
                        }
                    }
                    // A click on the notification puts it away (step 227).
                    let (nx, ny, nw, nh) = note_at();
                    if clicked
                        && notes::current().is_some()
                        && (nx..nx + nw).contains(&p.0)
                        && (ny..ny + nh).contains(&p.1)
                    {
                        notes::dismiss();
                        add(full_at());
                        desk.buttons = buttons;
                        continue;
                    }
                    // The Caretaker (steps 207 to 209): tabs, Hold or Go,
                    // Close (BREAK) and Why, typed into Neo DOS.
                    if let Some(hit) = desk.care_click(p).filter(|_| clicked) {
                        match hit {
                            CareHit::Tab(k) => caretaker::PAGE.store(k as u64 + 1, Ordering::Relaxed),
                            CareHit::Row(t, k) if k < 2 => {
                                let word: &[u8] = match (k, t.paused) {
                                    (0, true) => b"resume ",
                                    (0, false) => b"pause ",
                                    _ => b"break ",
                                };
                                // Hold or Go also frosts or thaws the program's
                                // window, as its Bar button does (step 769).
                                if k == 0 {
                                    if let Some(r) = desk.frost_owner(t.id, !t.paused) {
                                        add(r);
                                    }
                                }
                                let mut num = lang::Txt::new();
                                let _ = core::fmt::Write::write_fmt(&mut num, format_args!("{}", t.id));
                                for b in core::iter::once(0x18)
                                    .chain(word.iter().copied())
                                    .chain(num.as_str().bytes())
                                    .chain(core::iter::once(b'\r'))
                                {
                                    let _ = neo_rt::type_to_console(FOCUS, b);
                                }
                            }
                            CareHit::Row(t, _) => {
                                let (sr, en) = caretaker::why(&t);
                                dog.say(sr, en);
                                dog.wake();
                                add(union(dog_at(), bubble_at()));
                            }
                        }
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // *Coming from* (step 367): Neo DOS keeps the choice.
                    if let Some(k) = desk.from_button(p).filter(|_| clicked) {
                        COMING_FROM.store(k as u64 + 1, Ordering::Relaxed);
                        let name = FROM_KEYS[k];
                        for b in core::iter::once(0x18)
                            .chain(b"tour from ".iter().copied())
                            .chain(name.bytes())
                            .chain(core::iter::once(b'\r'))
                        {
                            let _ = neo_rt::type_to_console(FOCUS, b);
                        }
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // Help for the whole system (step 366).
                    if let Some(i) = desk.not_helped_click(p).filter(|_| clicked) {
                        // Neo DOS keeps the note (HELP NOTHELPED <topic>).
                        let key = neo_rt::help::TOPICS[i].key;
                        for c in core::iter::once(0x18)
                            .chain(b"help nothelped ".iter().copied())
                            .chain(key.bytes())
                            .chain(core::iter::once(b'\r'))
                        {
                            let _ = neo_rt::type_to_console(FOCUS, c);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    if let Some((i, b)) = desk.topic_click(p).filter(|_| clicked) {
                        let t = &neo_rt::help::TOPICS[i];
                        match b {
                            None => EXTRA_PAGE.store(3 + i as u64, Ordering::Relaxed),
                            Some(1) if t.watch != 0 => {
                                TOUR_PAGE.store(t.watch, Ordering::Relaxed);
                                EXTRA_PAGE.store(0, Ordering::Relaxed);
                                caretaker::PAGE.store(0, Ordering::Relaxed);
                            }
                            Some(1) => dog.say("Za ovo još nema prikaza.", "No show for this one yet."),
                            Some(k) => {
                                // Do it, Open it: Neo DOS does it.
                                let cmd = if k == 0 { t.do_it } else { "" };
                                let open: &[u8] = if k == 2 { b"help " } else { b"" };
                                let tail: &[u8] = if k == 2 { b" open" } else { b"" };
                                let key = if k == 2 { t.key } else { "" };
                                for c in core::iter::once(0x18)
                                    .chain(open.iter().copied())
                                    .chain(key.bytes())
                                    .chain(tail.iter().copied())
                                    .chain(cmd.bytes())
                                    .chain(core::iter::once(b'\r'))
                                {
                                    let _ = neo_rt::type_to_console(FOCUS, c);
                                }
                                dog.say("Neo DOS to radi za tebe.", "Neo DOS does it for you.");
                            }
                        }
                        add(union(dog_at(), bubble_at()));
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    // A click on the Welcome page's *Do not show at the start* box.
                    if clicked && desk.welcome_check(p) {
                        let hide = !WELCOME_HIDE.load(Ordering::Relaxed);
                        WELCOME_HIDE.store(hide, Ordering::Relaxed);
                        if hide {
                            type_line(b"tour welcome off\r");
                            dog.say(
                                "Važi, prozor Dobrodošli neće dolaziti na startu (TOUR WELCOME ON ga vraća).",
                                "All right, the Welcome window will not come at the start (TOUR WELCOME ON brings it back).",
                            );
                        } else {
                            type_line(b"tour welcome on\r");
                            dog.say("Opet ću ga prikazati na startu.", "It will show at the start again.");
                        }
                        if let Some(r) = desk.refresh_welcome() {
                            add(r);
                        }
                        add(union(dog_at(), bubble_at()));
                        desk.buttons = buttons;
                        continue;
                    }
                    // A click on the tour's *Do not show again* box.
                    if clicked && desk.tour_check(p) {
                        let hide = !TOUR_HIDE.load(Ordering::Relaxed);
                        TOUR_HIDE.store(hide, Ordering::Relaxed);
                        if hide {
                            type_line(b"tour off\r");
                            dog.say(
                                "Važi, neću je prikazivati na startu.",
                                "All right, it will not show at the start.",
                            );
                        } else {
                            type_line(b"tour on\r");
                            dog.say("Opet ću je prikazati na startu.", "It will show at the start again.");
                        }
                        if let Some(r) = desk.refresh_welcome() {
                            add(r);
                        }
                        add(union(dog_at(), bubble_at()));
                        desk.buttons = buttons;
                        continue;
                    }
                    // A click on a button of the tour (step 142).
                    if let Some(b) = desk.tour_button(p).filter(|_| clicked) {
                        let page = TOUR_PAGE.load(Ordering::Relaxed);
                        match b {
                            TourButton::Next if page < TOUR_PAGES => {
                                TOUR_PAGE.store(page + 1, Ordering::Relaxed);
                                if let Some(r) = desk.welcome() {
                                    add(r);
                                }
                            }
                            TourButton::Next | TourButton::Skip => {
                                end_tour(false, b == TourButton::Next);
                                if let Some(r) = desk.welcome() {
                                    add(r);
                                }
                                dog.say("Obilazak je u Neo meniju.", "First steps are in the Neo menu.");
                                dog.wake();
                            }
                            TourButton::ShowMe => match page {
                                1 => {
                                    dog.say("Probaj: povuci ovaj prozor.", "Try it: drag this window.");
                                    dog.wake();
                                }
                                2 => {
                                    MENU_OPEN.store(true, Ordering::Relaxed);
                                    add(menu_area());
                                    dog.say("Ovo je Neo meni.", "This is the Neo menu.");
                                }
                                3 => {
                                    match desk.neodos() {
                                        Some(i) => {
                                            if let Some(r) = desk.bring_back(i) {
                                                add(r);
                                            }
                                            for b in b"ver\r" {
                                                let _ = neo_rt::type_to_console(FOCUS, *b);
                                            }
                                            dog.say("Neo DOS kuca VER za tebe.", "Neo DOS types VER for you.");
                                        }
                                        None => dog.say("Neo DOS je završio rad.", "Neo DOS has ended."),
                                    }
                                    dog.wake();
                                }
                                4 => {
                                    if desk.set_look(next_look()) {
                                        add(full_at());
                                    }
                                    say_look(&mut dog);
                                }
                                _ => {
                                    // The last page: the Help page itself.
                                    end_tour(true, true);
                                    if let Some(r) = desk.welcome() {
                                        add(r);
                                    }
                                    dog.say("Klik na red ga izvrši.", "Click a line to run it.");
                                    dog.wake();
                                }
                            },
                        }
                        add(union(dog_at(), bubble_at()));
                        desk.buttons = buttons;
                        continue;
                    }
                    // A click on a line of the Help page runs it in Neo DOS.
                    let help = desk.help_line(p).filter(|_| clicked);
                    // A click on a look in the chooser (step 438).
                    let look_pick = desk.look_line(p).filter(|_| clicked);
                    // A click in the pointer editor (step 371).
                    if let Some(hit) = desk.pointer_click(p).filter(|_| clicked) {
                        match hit {
                            PeHit::Cell(r, c) => {
                                if !CUSTOM_ARROW_ON.swap(true, Ordering::Relaxed) {
                                    for (row, from) in custom_arrow().iter_mut().zip(ARROW.iter()) {
                                        *row = **from;
                                    }
                                }
                                let cell = &mut custom_arrow()[r][c];
                                *cell = match *cell {
                                    b'#' => b'o',
                                    b'o' => b' ',
                                    _ => b'#',
                                };
                                add(full_at());
                            }
                            PeHit::Save => {
                                let mut code = [0u8; 76];
                                pointer_code(&mut code);
                                for b in core::iter::once(0x18)
                                    .chain(b"pointer save ".iter().copied())
                                    .chain(code.iter().copied())
                                    .chain(core::iter::once(b'\r'))
                                {
                                    let _ = neo_rt::type_to_console(FOCUS, b);
                                }
                                dog.say("Sačuvan tvoj pokazivač.", "Your pointer is saved.");
                                add(union(dog_at(), bubble_at()));
                            }
                            PeHit::Reset => {
                                for b in core::iter::once(0x18).chain(b"pointer reset\r".iter().copied()) {
                                    let _ = neo_rt::type_to_console(FOCUS, b);
                                }
                            }
                        }
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                    // A click on Theme Central (step 439).
                    if let Some(hit) = desk.theme_click(p).filter(|_| clicked) {
                        match hit {
                            TcHit::Chip(r, k) => {
                                let now = LOOK.load(Ordering::Relaxed);
                                if now != CUSTOM_LOOK {
                                    TC_BEFORE.store(now, Ordering::Relaxed);
                                    *custom() = *pal();
                                }
                                set_custom_colour(TC_ROWS[r].0, TC_CHIPS[k]);
                                LOOK.store(0, Ordering::Relaxed);
                                desk.set_look(CUSTOM_LOOK);
                                paint_wall();
                                add(full_at());
                            }
                            TcHit::Save => {
                                let mut line = lang::Txt::new();
                                line.push("theme central");
                                for (key, ..) in TC_ROWS.iter() {
                                    let _ = core::fmt::Write::write_fmt(
                                        &mut line,
                                        format_args!(" {:06X}", tc_field(pal(), *key)),
                                    );
                                }
                                for b in
                                    core::iter::once(0x18).chain(line.as_str().bytes()).chain(core::iter::once(b'\r'))
                                {
                                    let _ = neo_rt::type_to_console(FOCUS, b);
                                }
                                dog.say("Tema je sačuvana.", "Your theme is saved.");
                                add(union(dog_at(), bubble_at()));
                            }
                            TcHit::Back => {
                                let before = TC_BEFORE.swap(u64::MAX, Ordering::Relaxed);
                                if before != u64::MAX && desk.set_look(before) {
                                    paint_wall();
                                    add(full_at());
                                }
                            }
                        }
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                    // A click on the time machine (step 440).
                    if let Some(look) = desk.era_click(p).filter(|_| clicked) {
                        if desk.set_look(look) {
                            add(full_at());
                            let word = LOOK_WORDS[look as usize];
                            for b in core::iter::once(0x18)
                                .chain(b"setenv save look ".iter().copied())
                                .chain(word.bytes())
                                .chain(core::iter::once(b'\r'))
                            {
                                let _ = neo_rt::type_to_console(FOCUS, b);
                            }
                        }
                        say_look(&mut dog);
                        add(union(dog_at(), bubble_at()));
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                    // A click on the Neo Kit page (step 222).
                    let kit_moved = clicked && desk.kit_click(p);
                    // A click on the Calculator, where no window covers it.
                    let key = Calc::key_at(p).filter(|_| clicked && desk.hit(p).is_none());
                    if key.is_some() {
                        // The key presses in for a moment (E19).
                        if let Some(r) = effects::press(Calc::key_rect(p)) {
                            add(r);
                        }
                    }
                    // A tile held by its title strip moves with the pointer.
                    if let Some((i, from, off)) = tile_grab {
                        if buttons & 1 == 0 {
                            tile_grab = None;
                        } else if let Some(r) = move_tile(i, (off.0 + p.0 - from.0, off.1 + p.1 - from.1)) {
                            add(r);
                        }
                        desk.buttons = buttons;
                        continue;
                    }
                    if clicked && desk.hit(p).is_none() {
                        if let Some(i) = tile_title_at(p) {
                            tile_grab = Some((i, p, tile_off(i)));
                            desk.buttons = buttons;
                            continue;
                        }
                    }
                    // Step 1242: a click on the Meter's body opens the
                    // Caretaker, with one sentence on how busy it is.
                    let (mx, my, mw, mh) = meter_at();
                    if clicked
                        && desk.hit(p).is_none()
                        && (mx..mx + mw).contains(&p.0)
                        && (my + 24..my + mh).contains(&p.1)
                    {
                        if let Some(r) = show_caretaker(&mut desk, 1) {
                            add(r);
                        }
                        let busy = CPU.load(Ordering::Relaxed);
                        if busy >= 50 {
                            dog.say(
                                "Procesor je zauzet više od pola: Domar pokazuje ko ga drži.",
                                "The processor is more than half busy: the Caretaker shows who holds it.",
                            );
                        } else {
                            dog.say(
                                "Procesor je uglavnom slobodan: Domar pokazuje ko šta radi.",
                                "The processor is mostly free: the Caretaker shows who does what.",
                            );
                        }
                        dog.wake();
                        add(union(dog_at(), bubble_at()));
                        desk.buttons = buttons;
                        continue;
                    }
                    // A click on the Gramophone, where no window covers it.
                    let record = roots::press_at(p).filter(|_| clicked && desk.hit(p).is_none());
                    if let Some(r) = desk.pointer(p, buttons) {
                        add(r);
                    }
                    if LOOK_CLICKED.swap(false, Ordering::Relaxed) {
                        say_look(&mut dog);
                        add(union(dog_at(), bubble_at()));
                    }
                    if LANG_CLICKED.swap(false, Ordering::Relaxed) {
                        next_language(&mut desk, &mut dog);
                        add(full_at());
                    }
                    if TEMP_CLICKED.swap(false, Ordering::Relaxed) {
                        if let Some(r) = show_caretaker(&mut desk, 2) {
                            add(r);
                        }
                    }
                    if DOS_X_CLICKED.swap(false, Ordering::Relaxed) {
                        dog.say(
                            "Neo DOS je zatvoren. Neo meni › Neo DOS ga opet otvara, sa svim što je bilo u njemu.",
                            "Neo DOS is closed. Neo menu › Neo DOS opens it again, with everything that was in it.",
                        );
                        dog.wake();
                        add(union(dog_at(), bubble_at()));
                    }
                    if CLOCK_CLICKED.swap(false, Ordering::Relaxed) {
                        let off = CLOCK_OFF.load(Ordering::Relaxed);
                        let (sr, en) = date_words((neo_rt::clock() as i64 + off).max(0) as u64, off != 0);
                        dog.say(sr, en);
                        dog.wake();
                        add(union(dog_at(), bubble_at()));
                        // Step 1348: and the small month in Neo DOS.
                        if let Some(r) = run_dos(&mut desk, &["cal"]) {
                            add(r);
                        }
                    }
                    if kit_moved {
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                    if let Some(look) = look_pick {
                        // Facelifting on the fly (step 438): the new look at
                        // once, every window stays where it is; Neo DOS keeps
                        // it in ENVARC:look (Ctrl+X clears a half-typed line).
                        if desk.set_look(look) || kept_preview {
                            add(full_at());
                            LIFTS.fetch_add(1, Ordering::Relaxed);
                            let word = LOOK_WORDS[look as usize];
                            for b in core::iter::once(0x18)
                                .chain(b"setenv save look ".iter().copied())
                                .chain(word.bytes())
                                .chain(core::iter::once(b'\r'))
                            {
                                let _ = neo_rt::type_to_console(FOCUS, b);
                            }
                        }
                        say_look(&mut dog);
                        add(union(dog_at(), bubble_at()));
                    }
                    if help == Some(0) {
                        // TOUR: the first-steps tour, here on the desk.
                        if let Some(r) = start_tour(&mut desk, &mut dog) {
                            add(r);
                        }
                        add(union(dog_at(), bubble_at()));
                    } else if let Some(k) = help {
                        if let Some(i) = desk.neodos() {
                            if let Some(r) = desk.bring_back(i) {
                                add(r);
                            }
                        }
                        let cmd = HELP_CMDS[k].1;
                        for b in cmd.bytes().chain(core::iter::once(b'\r')) {
                            let _ = neo_rt::type_to_console(FOCUS, b);
                        }
                        dog.say("Neo DOS radi to za tebe.", "Neo DOS runs it for you.");
                        dog.wake();
                        add(union(dog_at(), bubble_at()));
                    }
                    if let Some(k) = key {
                        add(calc_at());
                        match calc.press(k) {
                            CalcSaid::Fine => {}
                            CalcSaid::DivideByZero => {
                                dog.say("Nulom se ne deli. Pritisni C.", "No dividing by zero. Press C.");
                                tips += 1;
                                add(union(dog_at(), bubble_at()));
                            }
                            CalcSaid::TooLarge => {}
                        }
                    }
                    match record {
                        Some(roots::Press::Record) => {
                            add(roots::area());
                            if roots::toggle() {
                                dog.say("Ploča se vrti; zvuk uz audio drajver.", "It spins; sound comes with audio.");
                                dog.wake();
                            } else {
                                dog.say("Ručica se diže. Pauza.", "The tonearm lifts. Pause.");
                            }
                            add(union(dog_at(), bubble_at()));
                        }
                        Some(roots::Press::Speed(fast)) => {
                            roots::FAST.store(fast, Ordering::Relaxed);
                            add(roots::area());
                        }
                        None => {}
                    }
                    if let Some(r) = dog.pointer(p, clicked).filter(|_| closing.is_none()) {
                        add(r);
                    }
                }
                neo_rt::DESK_PICTURE => {
                    // Step 1563: a picture on the desk, or none.
                    match m.handle {
                        Some(h) => {
                            own_picture(h, ((m.a0 >> 16 & 0xFFFF) as i32, (m.a0 & 0xFFFF) as i32), m.a0 >> 32 & 1 != 0)
                        }
                        None => OWN_ON.store(0, Ordering::Relaxed),
                    }
                    paint_wall();
                    add(full_at());
                }
                neo_rt::SRBIJA_OPTION => {
                    // Ја волим Србију's settings from Neo DOS (steps 592
                    // and 593): 0 the feast, 1 Čika Bre on or off, 2 the
                    // backdrop.
                    match m.a0 {
                        0 => srbija::FEAST.store(m.a1 % 3, Ordering::Relaxed),
                        2 => srbija::BACKDROP.store(m.a1 % srbija::BACKDROPS, Ordering::Relaxed),
                        3 => srbija::KOLO_AFTER_MS.store(m.a1.min(i32::MAX as u64) as i32, Ordering::Relaxed),
                        _ => srbija::GUEST_SHOWN.store(m.a1 != 0, Ordering::Relaxed),
                    }
                    if srbija::on() {
                        paint_wall();
                        add(full_at());
                    }
                }
                neo_rt::MENU_PREFS => {
                    // MENU in Neo DOS (steps 1375 to 1377): a0 0 opens the
                    // Prefs window (a1 0 its icons, 1 + k a hub), else one
                    // of the menus' settings.
                    if m.a0 == 0 {
                        let to = if m.a1 == 0 { 1 } else { 1 + m.a1.min(PREFS_HUBS.len() as u64) };
                        if let Some(r) = prefs_open(to) {
                            add(r);
                        }
                    } else {
                        add(mbar_area());
                        menu_setting(m.a0, m.a1);
                        add(mbar_area());
                        if m.a0 == 26 || m.a0 == 27 {
                            // Everything is drawn again in the new letters.
                            take_letters();
                            paint_wall();
                            desk.restyle();
                            desk.tell_contrast();
                            add(full_at());
                        }
                        if m.a0 == 13 {
                            add(bar_area_at());
                            add(mbar_area());
                        }
                        if m.a0 == 12 {
                            // The disks and the Bin come or go (step 1411).
                            add(icons_area());
                        }
                        if PREFS_OPEN.load(Ordering::Relaxed) != 0 {
                            add(prefs_area());
                        }
                    }
                }
                neo_rt::GAMESOUND => {
                    GAME_SOUND.store(m.a0.min(2), Ordering::Relaxed);
                    GAME_VOLUME.store(m.a1.min(100), Ordering::Relaxed);
                    if PREFS_OPEN.load(Ordering::Relaxed) != 0 {
                        add(prefs_area());
                    }
                }
                neo_rt::TROPHY => {
                    // Neo awards (step 1379): the switch, a card, Dijana
                    // saying an award's line.
                    match m.a0 {
                        0 => {
                            awards::MODE.store(m.a1.min(2), Ordering::Relaxed);
                            if PREFS_OPEN.load(Ordering::Relaxed) != 0 {
                                add(prefs_area());
                            }
                        }
                        1 => {
                            if awards::show(m.a1) {
                                add(award_at());
                            }
                        }
                        _ => {
                            if let Some((sr, en)) = awards::line(m.a1) {
                                dog.say(sr, en);
                                add(union(dog_at(), bubble_at()));
                            }
                        }
                    }
                }
                neo_rt::QUICK_PANEL => {
                    // QUICK in Neo DOS (step 991): the panel on the desk.
                    let open = match m.a0 {
                        1 => true,
                        2 => false,
                        _ => !QUICK_OPEN.load(Ordering::Relaxed),
                    };
                    QUICK_OPEN.store(open, Ordering::Relaxed);
                    add(union(quick_at(), quick_box_at()));
                }
                neo_rt::DESK_PAGES => {
                    // DESK PAGES and DESKPAGE (step 993).
                    PAGES.store(if m.a0 == 3 { 3 } else { 1 }, Ordering::Relaxed);
                    PAGE.store(m.a1.min(2), Ordering::Relaxed);
                    paint_wall();
                    add(full_at());
                }
                neo_rt::CLOCK_FACE => {
                    // CLOCK and METER GAUGES (step 996).
                    FACES.store(m.a0 & 3, Ordering::Relaxed);
                    add(union((tx_at(), ty_at(), TW, TH), meter_at()));
                }
                neo_rt::CLOCK_OFFSET => {
                    // Neo DOS's TZ: the Bar's time in the local zone.
                    CLOCK_OFF.store(m.a0 as i64, Ordering::Relaxed);
                    add((desk_w() - 60, desk_h() - 32, 48, 20));
                }
                neo_rt::EFFECTS => {
                    // Neo DOS's ENVARC:effects, or EFFECTS (step 426).
                    if effects::set(m.a0, m.a1) {
                        desk.restyle();
                    }
                    add(full_at());
                }
                neo_rt::DESK_KEY if matches!(m.a0 as u8, b'+' | b'=' | b'-' | 0x16) => {
                    // Win+plus, Win+minus and Win+Esc: the magnifier (step
                    // 1503), the lens or the whole screen as last chosen.
                    let was = effects::zoom().0;
                    let z = match m.a0 as u8 {
                        0x16 => {
                            effects::zoom_off();
                            0
                        }
                        k => effects::zoom_step(k != b'-'),
                    };
                    if let Some(p) = pointer {
                        out.follow(p);
                    }
                    if z == 0 && was != 0 {
                        dog.say("Lupa je isključena.", "The magnifier is off.");
                    } else if was == 0 && z != 0 {
                        dog.say(
                            "Lupa: Win i minus smanjuje, Win i Esc gasi.",
                            "Magnifier: Win+minus is less, Win+Esc is off.",
                        );
                    }
                    add(full_at());
                }
                neo_rt::EYE_FX => {
                    // Round 44: NIGHT, ZOOM and CRT from Neo DOS.
                    if effects::set_eye(m.a0, m.a1) {
                        desk.restyle();
                    }
                    if let Some(p) = pointer {
                        out.follow(p);
                    }
                    add(full_at());
                }
                neo_rt::STATUS_LIGHT => {
                    // LIGHTS from Neo DOS (step 1424): the strip's colour.
                    if STATUS_LIGHT.swap(m.a0.min(3), Ordering::Relaxed) != m.a0.min(3) {
                        add((0, desk_top(), desk_w(), STRIP_H));
                    }
                }
                neo_rt::SNAP => {
                    // WINDOW SNAP from Neo DOS (step 1420).
                    let r = match m.a0 {
                        20 => desk.overview_cmd(true),
                        21 => desk.overview_cmd(false),
                        // FREEZE, THAW, PAUSE and RESUME in Neo DOS (step 769).
                        30 | 31 => desk.frost_owner(m.a1, m.a0 == 30),
                        _ => desk.snap_cmd(m.a0),
                    };
                    if let Some(r) = r {
                        add(r);
                    }
                }
                neo_rt::DESK_KEY if (m.a0 as u8).eq_ignore_ascii_case(&b'e') => {
                    // Win+E: every effect off, and back (step 426).
                    let now = effects::toggle();
                    desk.restyle();
                    let (sr, en) = effects::name(now);
                    dog.say(sr, en);
                    add(full_at());
                }
                neo_rt::MENUBAR => {
                    // Neo DOS's ENVARC:menubar, or SETENV menubar (step 614).
                    if set_menubar(&mut desk, m.a0 != 0) {
                        add(full_at());
                    }
                }
                neo_rt::LANGUAGE => {
                    // Neo DOS's ENVARC:lang, or SETENV lang (step 372).
                    if desk.set_lang(m.a0 % lang::LANGS) {
                        add(full_at());
                    }
                }
                neo_rt::GRIM_REAPER => {
                    // Step 490: a program Neo DOS ran was stopped.
                    let (n, _) = reaper_read();
                    STOPS_SEEN.store(n, Ordering::Relaxed);
                    REAPER_CLASSIC.store(m.a0 & 1 != 0, Ordering::Relaxed);
                    REAPER_DETAILS.store(false, Ordering::Relaxed);
                    if let Some(r) = show_page(&mut desk, 4) {
                        add(r);
                    }
                    dog.say("Program je pao; ostalo radi.", "A program crashed; the rest is fine.");
                    add(union(dog_at(), bubble_at()));
                }
                neo_rt::DISK_USE => {
                    // Neo DOS's DH0: numbers for the Meter (step 443).
                    DISK_USED.store(m.a0, Ordering::Relaxed);
                    DISK_ALL.store(m.a1, Ordering::Relaxed);
                    add(meter_at());
                }
                neo_rt::SYSINFO => {
                    // BENCH ended (step 422): its marks as bars, in front.
                    SYSINFO_CORES.store(m.a0, Ordering::Relaxed);
                    SYSINFO_MARKS.store(m.a1, Ordering::Relaxed);
                    HELP_PAGE.store(false, Ordering::Relaxed);
                    ABOUT_PAGE.store(false, Ordering::Relaxed);
                    TOUR_PAGE.store(0, Ordering::Relaxed);
                    SYSINFO_PAGE.store(true, Ordering::Relaxed);
                    RECNIK_PAGE.store(false, Ordering::Relaxed);
                    KIT_PAGE.store(false, Ordering::Relaxed);
                    EXTRA_PAGE.store(0, Ordering::Relaxed);
                    caretaker::PAGE.store(0, Ordering::Relaxed);
                    LOOKS_PAGE.store(false, Ordering::Relaxed);
                    REAPER_PAGE.store(false, Ordering::Relaxed);
                    if let Some(r) = desk.welcome() {
                        add(r);
                    }
                    dog.say("BENCH je gotov: Neo SysInfo.", "BENCH is done: Neo SysInfo.");
                    add(union(dog_at(), bubble_at()));
                }
                neo_rt::TOUR => {
                    // a1 bit 0: *Do not show again* is saved in ENVARC:;
                    // bit 1: only that news (TOUR OFF/ON, the start), the
                    // tour is not opened.
                    if m.a1 & neo_rt::TOUR_STATE_ONLY != 0 {
                        TOUR_HIDE.store(m.a1 & neo_rt::TOUR_HIDDEN != 0, Ordering::Relaxed);
                        let hide_welcome = m.a1 & neo_rt::TOUR_WELCOME_HIDDEN != 0;
                        WELCOME_HIDE.store(hide_welcome, Ordering::Relaxed);
                        // At the start only: the Welcome window goes before
                        // it is looked at, unless the tour is in it.
                        if !WELCOME_TOLD.swap(true, Ordering::Relaxed) && hide_welcome && welcome_plain() {
                            if let Some(i) = desk.windows.iter().position(|w| w.is_some_and(|w| w.content.is_none())) {
                                if let Some(r) = desk.close_window(i) {
                                    add(r);
                                }
                            }
                            continue;
                        }
                        if welcome_plain() {
                            if let Some(r) = desk.refresh_welcome() {
                                add(r);
                            }
                        }
                        if TOUR_PAGE.load(Ordering::Relaxed) != 0 {
                            if let Some(r) = desk.refresh_welcome() {
                                add(r);
                            }
                        }
                        continue;
                    }
                    // Neo DOS starts the tour (the first start, or TOUR).
                    if let Some(r) = start_tour(&mut desk, &mut dog) {
                        add(r);
                    }
                    // HELP <topic> WATCH (step 366): straight to its page.
                    if (2..=TOUR_PAGES).contains(&m.a0) {
                        TOUR_PAGE.store(m.a0, Ordering::Relaxed);
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                    add(union(dog_at(), bubble_at()));
                }
                neo_rt::THEME_COLOUR => set_custom_colour(m.a0, m.a1 as u32),
                neo_rt::THEME_APPLY => {
                    // A theme file (step 224), live: every window again.
                    let c = custom();
                    c.border = (m.a0 as i32).clamp(0, 8);
                    c.bevel = m.a1 & 1 != 0;
                    LOOK.store(0, Ordering::Relaxed);
                    if desk.set_look(CUSTOM_LOOK) {
                        add(full_at());
                    }
                }
                neo_rt::NOTIFY_TEXT => notes::piece(m.a0, m.a1),
                neo_rt::NOTIFY_SHOW if m.a0 == neo_rt::NOTIFY_LIST => {
                    if let Some(r) = show_extra(&mut desk, 1) {
                        add(r);
                    }
                }
                neo_rt::NOTIFY_SHOW => {
                    notes::show(m.a0);
                    sound::moment("notify");
                    add(note_at());
                    // The light strip pulses with a note (step 574).
                    savers::pulse();
                    if EXTRA_PAGE.load(Ordering::Relaxed) == 1 {
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                }
                neo_rt::HELP_TOPICS => {
                    let extra = if m.a0 == 0 { 2 } else { 2 + m.a0 };
                    if let Some(r) = show_extra(&mut desk, extra) {
                        add(r);
                    }
                }
                neo_rt::ICONIFY => {
                    if m.a0 == 1 {
                        for i in 0..MAX_WINDOWS {
                            if desk.windows[i].is_some_and(|w| w.icon) {
                                if let Some(r) = desk.bring_back(i) {
                                    add(r);
                                }
                            }
                        }
                        add(icons_area());
                    } else {
                        let pick = (0..MAX_WINDOWS)
                            .filter(|&i| {
                                desk.windows[i]
                                    .is_some_and(|w| w.content.is_some() && !w.icon && !w.title.starts_with(b"Neo DOS"))
                            })
                            .max_by_key(|&i| desk.windows[i].map_or(0, |w| w.seq));
                        if let Some(r) = pick.and_then(|i| desk.iconify(i)) {
                            add(r);
                        }
                    }
                }
                neo_rt::ACCESS_MORE => {
                    match m.a0 {
                        // Steps 1501 to 1503.
                        4 => {
                            if CONTRAST_IS_DARK.swap(m.a1 != 0, Ordering::Relaxed) != (m.a1 != 0)
                                && LOOK.load(Ordering::Relaxed) == CONTRAST_LOOK
                            {
                                paint_wall();
                                desk.restyle();
                                desk.tell_contrast();
                                say_look(&mut dog);
                            }
                        }
                        5 => POINTER_INK.store(m.a1.min(2), Ordering::Relaxed),
                        6 => effects::set_invert(m.a1 != 0),
                        // Step 1508: the on-screen keyboard.
                        9 => {
                            let was = osk::at();
                            osk::set(m.a1);
                            add(union(was, osk::at()));
                        }
                        // Step 1507: colours and the readable font.
                        7 | 8 => {
                            let was = (eye_now(), screen_eye());
                            if m.a0 == 8 {
                                neo_gfx::set_readable_font(m.a1 != 0);
                            } else {
                                let kind = (m.a1 & 0xFF).min(neo_gfx::colours::GREY as u64);
                                EYE.store(kind | m.a1 & 0x100, Ordering::Relaxed);
                            }
                            if was != (eye_now(), screen_eye()) {
                                neo_gfx::colours::set(eye_now() as u8);
                                paint_wall();
                                desk.restyle();
                                desk.tell_contrast();
                            }
                        }
                        1 => {
                            // The interface scale (step 155): a smaller desk,
                            // drawn larger; windows kept inside it.
                            let now = out.set_scale(m.a1 as i32);
                            screen = unsafe { Screen::new(back as *mut u32, desk_w(), desk_h()) };
                            for w in desk.windows.iter_mut().flatten() {
                                let (ww, wh) = w.shown();
                                w.at.0 = w.at.0.clamp(0, (desk_w() - ww).max(0));
                                w.at.1 = w.at.1.clamp(desk_top(), (desk_h() - 40 - wh).max(desk_top()));
                                w.stale = true;
                            }
                            paint_wall();
                            let said = match now {
                                _ if (now as u64) < m.a1 && now == 100 => (
                                    "Ekran je mali za uvećanje: sto mora ostati bar 800 x 600.",
                                    "The screen is too small to scale: the desk keeps at least 800 x 600.",
                                ),
                                _ if (now as u64) < m.a1 => {
                                    ("Koliko ekran dozvoljava.", "As far as the screen allows.")
                                }
                                100 => ("Uvećanje 100 %.", "Scale 100 %."),
                                101..=149 => ("Malo veće.", "A little larger."),
                                150..=199 => ("Uvećanje oko 150 %.", "Scale about 150 %."),
                                _ => ("Krupno: 200 % i više.", "Large: 200 % and more."),
                            };
                            dog.say(said.0, said.1);
                        }
                        2 => {
                            READER_ON.store(m.a1 == 1, Ordering::Relaxed);
                            set_reader("");
                        }
                        3 => TEXT_SIZE.store((m.a1 as i32).clamp(1, 3), Ordering::Relaxed),
                        _ => {}
                    }
                    add(full_at());
                }
                neo_rt::ACCESS => {
                    // Neo DOS's ACCESS and ENVARC:access (steps 151 and 153).
                    POINTER_SCALE.store(m.a0.clamp(1, 3) as i32, Ordering::Relaxed);
                    FOCUS_RING.store(m.a1 & 1 != 0, Ordering::Relaxed);
                    add(full_at());
                }
                neo_rt::CARETAKER => {
                    if let Some(r) = show_caretaker(&mut desk, m.a0.clamp(1, 2)) {
                        add(r);
                    }
                }
                neo_rt::COMING_FROM => {
                    COMING_FROM.store(m.a0.min(FROM_NAMES.len() as u64), Ordering::Relaxed);
                    if TOUR_PAGE.load(Ordering::Relaxed) == TOUR_PAGES {
                        if let Some(r) = desk.welcome() {
                            add(r);
                        }
                    }
                }
                neo_rt::LOOK => {
                    // A new look (SETENV look ice): every window and tile
                    // is drawn again in it, while everything keeps running.
                    if desk.set_look(if m.a0 < LOOKS { m.a0 } else { 0 }) {
                        add(full_at());
                    }
                }
                neo_rt::DESK_KEY if (m.a0 as u8).eq_ignore_ascii_case(&b'l') => {
                    // Win+L: the next look, at once.
                    if desk.set_look(next_look()) {
                        add(full_at());
                    }
                    say_look(&mut dog);
                    add(union(dog_at(), bubble_at()));
                }
                neo_rt::DESK_KEY if m.a0 == 0x1E && overview_open() => {
                    // The Win key alone closes the view of all windows
                    // (step 1421) before it opens the Neo menu.
                    OVERVIEW.store(-1, Ordering::Relaxed);
                    add(full_at());
                }
                neo_rt::DESK_KEY if m.a0 == 0x1E => {
                    // The Win key alone (the owner, 3.12.2026): the Neo menu
                    // opens, or closes if it is open.
                    let open = !MENU_OPEN.load(Ordering::Relaxed);
                    MENU_OPEN.store(open, Ordering::Relaxed);
                    add(full_at());
                    if open {
                        dog.wake();
                    }
                }
                neo_rt::DESK_KEY if m.a0 == 0x1F => {
                    // The Menu key or Shift+F10 (step 613): the right-click
                    // menu where the pointer is, or closed if it is open.
                    if CTX_OPEN.swap(false, Ordering::Relaxed) {
                        add(ctx_at());
                    } else if let Some((port, cx, cy)) =
                        desk.program_under(pointer.unwrap_or((desk_w() / 2, desk_h() / 2)))
                    {
                        // Step 1412: inside a program's window the Menu key
                        // and Shift+F10 open the program's own menu, as a
                        // right click there does.
                        let _ = neo_rt::try_send(port, neo_rt::EVENT_CLICK, (cx as u64) << 16 | cy as u64, 2);
                    } else {
                        let p = pointer.unwrap_or((desk_w() / 2, desk_h() / 2));
                        let target = desk
                            .ctx_target(p)
                            .unwrap_or_else(|| desk.hit(p).and_then(|i| desk.windows[i]).map(|w| w.seq));
                        if MENU_OPEN.swap(false, Ordering::Relaxed) {
                            add(menu_area());
                        }
                        ctx_open(p, target);
                        add(ctx_at());
                    }
                }
                neo_rt::DESK_KEY => {
                    if let Some(r) = desk.key(m.a0 as u8) {
                        add(r);
                    }
                }
                neo_rt::LAYOUT_CHANGED => {
                    LAYOUT.store(m.a0 % 3, Ordering::Relaxed);
                    add(layout_box_at());
                    if m.a1 == 1 {
                        // The user switched it: Neo DOS keeps it in
                        // ENVARC:kbd, so it is back after a restart.
                        keep_layout(m.a0 % 3);
                    }
                }
                neo_rt::WINDOW_EVENTS => {
                    if let Some(h) = m.handle {
                        if let Some((_, old)) = desk.events.replace((m.sender, h)) {
                            let _ = neo_rt::close(old);
                        }
                    }
                }
                neo_rt::WINDOW_PICK => desk.pick = Some(m.sender),
                neo_rt::WINDOW_HOLD => {
                    // Step 1632: a game holds the mouse while its window is
                    // in focus; the arrow is put away meanwhile.
                    let port = desk
                        .windows
                        .iter()
                        .flatten()
                        .find(|w| w.content.is_some_and(|c| c.owner == m.sender))
                        .and_then(|w| Some((w.content?.events?, w.at, w.size())));
                    if let Some((p, at, size)) = port.filter(|p| desk.focus == Some(p.0)) {
                        let on = m.a0 != 0;
                        // A pointer outside the window would click another
                        // one when the game lets the mouse go.
                        let out = pointer
                            .is_some_and(|(x, y)| x < at.0 || y < at.1 || x >= at.0 + size.0 || y >= at.1 + size.1);
                        let done = if on && out {
                            let sc = SCALE.load(Ordering::Relaxed).max(100);
                            let mid = |a: i32, s: i32| ((a + s / 2) * sc / 100).max(0) as u16;
                            neo_rt::hold_keys_at(FOCUS, p, mid(at.0, size.0), mid(at.1, size.1))
                        } else {
                            neo_rt::hold_keys(FOCUS, p, on)
                        };
                        if done.is_ok() && on {
                            pointer = None;
                            held = true;
                        }
                    }
                }
                neo_rt::WINDOW_MOVES if m.a0 != 0 => desk.moves = Some((m.sender, (-1, -1))),
                neo_rt::WINDOW_MOVES => desk.moves = desk.moves.filter(|q| q.0 != m.sender),
                neo_rt::WINDOW_FULL => {
                    let of = |w: &Option<Window>| w.is_some_and(|w| w.content.is_some_and(|c| c.owner == m.sender));
                    if let Some(r) = desk.windows.iter().position(of).and_then(|i| desk.full_screen(i, m.a0 != 0)) {
                        add(r);
                    }
                }
                neo_rt::WINDOW_CLOSE => {
                    if desk.pick == Some(m.sender) {
                        desk.pick = None;
                    }
                    desk.moves = desk.moves.filter(|q| q.0 != m.sender);
                    if let Some(r) = desk.close(m.sender) {
                        add(r);
                    }
                    // Dijana reacts (E36, Custom): the last window closed,
                    // she looks up; she says nothing unasked.
                    if effects::extra(effects::DIJANA)
                        && desk.windows.iter().flatten().all(|w| w.hidden || w.content.is_none())
                    {
                        dog.wake();
                        add(dog_at());
                    }
                }
                neo_rt::WINDOW_TITLE => desk.title = Some((m.sender, m.a0.to_le_bytes())),
                neo_rt::WINDOW_OPEN => {
                    if let Some(r) = desk.open(m.sender, m.a0, m.handle) {
                        add(r);
                    }
                }
                neo_rt::WINDOW_DRAWN => {
                    // Typing shows in a window: the desk is in use.
                    if srbija::activity() | savers::activity() | savers::concert_activity() {
                        add(full_at());
                    }
                    if let Some(r) = effects::touched(desk_w(), desk_top()) {
                        add(r);
                    }
                    if let Some(r) = desk.drawn(m.sender, m.a0) {
                        add(r);
                    }
                }
                _ => {
                    // Not for us: a handle that came with it is closed.
                    if let Some(h) = m.handle {
                        let _ = neo_rt::close(h);
                    }
                }
            }
        }
        if let Some((i, to, _)) = desk.grab {
            if let Some(w) = desk.windows[i].as_mut() {
                if w.at != to {
                    // Only its picture moves (step 127): the program draws
                    // nothing, and the picture is not made again.
                    let old = w.area();
                    w.at = to;
                    MOVES.fetch_add(1, Ordering::Relaxed);
                    add(union(old, w.area()));
                }
            }
        }
        // Each turn of the loop is about 20 ms (it sleeps two ticks).
        if let Some(r) = dog.tick(20) {
            add(r);
        }
        if notes::tick(20) {
            add(full_at());
        }
        if awards::tick(20) {
            add(award_at());
        }
        if thumb::tick(20) {
            add(thumb::at(desk_w(), desk_h()));
        }
        // The temperature by the clock (step 209), every five seconds; the
        // Caretaker's page every two. Dijana fans herself once when it is hot.
        if desk.turns % 250 == 1 {
            if caretaker::poll(FOCUS) {
                add(temp_box_at());
            }
            let h = caretaker::heat(caretaker::TEMP.load(Ordering::Relaxed), caretaker::CRIT.load(Ordering::Relaxed));
            if h >= 2 && caretaker::FANNED.swap(1, Ordering::Relaxed) == 0 {
                dog.say(
                    "Uf, vruće mi je! Mašem lepezom. Klik na stepene.",
                    "Phew, it is hot! I fan myself. Click the degrees.",
                );
                dog.wake();
                add(union(dog_at(), bubble_at()));
            } else if h < 2 {
                caretaker::FANNED.store(0, Ordering::Relaxed);
            }
        }
        if DIRTY_ICONS.swap(false, Ordering::Relaxed) {
            add(icons_area());
        }
        // The freeze finder's beat (S-184), once a second: the kernel
        // writes down a desk that stops drawing for ten seconds.
        if desk.turns % 50 == 7 {
            let mut beat = *b"beat\0   ";
            let n = neo_rt::hardware(FOCUS, neo_rt::HW_HANGS, &mut beat).unwrap_or(0).min(beat.len());
            // Its answer: whether a camera looks (step 741).
            let on = beat[..n].starts_with(b"c");
            // Step 628: Bluetooth on the Bar, and a file that waits for a yes.
            let was = bluebar::asked();
            if bluebar::heard(beat[..n].get(1).map_or(0, |c| c.saturating_sub(b'0') as u64)) {
                add(bar_area_at());
                if bluebar::asked() && !was {
                    dog.say("Stiže fajl: klikni BT na Traci.", "A file is coming: click BT on the Bar.");
                    add(union(dog_at(), bubble_at()));
                }
            }
            if CAMERA_ON.swap(on, Ordering::Relaxed) != on {
                add(bar_area_at());
                // Said once a start; the dot is there each time.
                static SAID: AtomicBool = AtomicBool::new(false);
                if on && !SAID.swap(true, Ordering::Relaxed) {
                    dog.say("Kamera je uključena.", "The camera is on.");
                    add(union(dog_at(), bubble_at()));
                }
            }
        }
        // The sticks and disks on the desk (S-184), every two seconds.
        if desk.turns % 100 == 3 && poll_volumes() {
            add(icons_area());
        }
        if caretaker::PAGE.load(Ordering::Relaxed) != 0 && desk.turns % 100 == 50 {
            if let Some(r) = desk.refresh_welcome() {
                add(r);
            }
        }
        // The Gadgets tab (step 223): its ProgressBar fills, five times a second.
        if KIT_PAGE.load(Ordering::Relaxed) && KIT_TAB.load(Ordering::Relaxed) == 1 {
            let f = KIT_FRAMES.fetch_add(1, Ordering::Relaxed);
            if f % 10 == 0 {
                if let Some(r) = desk.refresh_welcome() {
                    add(r);
                }
            }
        }
        // The Gramophone turns, and Dijana nods on the beat.
        let nod = dog.nod();
        if roots::tick(20) {
            add(roots::area());
        }
        if anim::tick(20) {
            add(anim::at());
        }
        // Čika Bre raises his šajkača at the start (step 593).
        if srbija::tick(20) {
            add(srbija::guest_at(desk_w(), desk_h()));
        }
        // Коло after the desk rests (step 595).
        if srbija::kolo_tick(20) | savers::tick(20) | savers::concert_tick(20) {
            add(full_at());
        }
        // The blank event (step 770): Neo DOS runs DH0:s/on-blank when
        // the saver starts, only if that script is there.
        if savers::started() && BLANK_EVENT.load(Ordering::Relaxed) {
            let _ = desk.run_dos("events fire blank");
        }
        if savers::strip_tick(20) {
            add((0, desk_h() - 41, desk_w(), 4));
        }
        if dog.nod() != nod {
            add(dog_at());
        }
        if let Some(r) = desk.tick_vanish() {
            add(r);
        }
        if let Some(r) = effects::tick(20, (desk_w(), desk_top())) {
            add(r);
        }
        desk.turns = desk.turns.wrapping_add(1);
        if let Some(r) = desk.tick_slide() {
            add(r);
        }
        if let Some(r) = desk.tick_screen() {
            add(r);
        }
        // Smooth scrolling (E20): the lines still to go, a few a frame.
        if let Some((port, left)) = wheel {
            let step = effects::wheel_step(left);
            let _ = neo_rt::try_send(port, neo_rt::EVENT_WHEEL, step as u64, neo_rt::WHEEL_IN_LINES);
            wheel = (left != step).then_some((port, left - step));
        }
        if WELCOME_AGAIN.swap(false, Ordering::Relaxed) {
            GOODBYE.store(3, Ordering::Relaxed);
            goodbye_preview = Some(GOODBYE_MS);
            add(full_at());
        }
        if TIMETRIP_KIND.load(Ordering::Relaxed) != 0 {
            // The Time Traveller's picture moves on, and goes when done.
            if timetrip_phase().is_none() {
                TIMETRIP_KIND.store(0, Ordering::Relaxed);
            }
            add(timetrip_at());
        }
        if SPECTRUM_LOADING.load(Ordering::Relaxed)
            && (ticks().wrapping_sub(SPECTRUM_LOADING_TILL.load(Ordering::Relaxed)) as i32) >= 0
        {
            // The tape has loaded: the border is cyan again.
            SPECTRUM_LOADING.store(false, Ordering::Relaxed);
            if LOOK.load(Ordering::Relaxed) == SPECTRUM_LOOK {
                paint_wall();
                add(full_at());
            }
        }
        if let Some(left) = goodbye_preview {
            if left <= 0 {
                GOODBYE.store(0, Ordering::Relaxed);
                goodbye_preview = None;
                add(full_at());
            } else {
                goodbye_preview = Some(left - 20);
            }
        }
        if let Some(left) = closing {
            if left <= 0 {
                // Keys back to the console; tell every program with a
                // window that the desk is going.
                desk.set_focus(None);
                for w in desk.windows.iter().flatten() {
                    if let Some(Content { events: Some(port), .. }) = w.content {
                        let _ = neo_rt::try_send(port, neo_rt::EVENT_QUIT, 0, 0);
                    }
                }
                // Clock redraws, tips (8 bits), window pictures made (12
                // bits) and window moves (11 bits): the kernel's tests
                // read them.
                let pictures = PICTURES.load(Ordering::Relaxed).min(0xFFF) as i64;
                let moves = MOVES.load(Ordering::Relaxed).min(0x7FF) as i64;
                return (redraws & 0xFFFF_FFFF) | tips.min(0xFF) << 32 | pictures << 40 | moves << 52;
            }
            closing = Some(left - 20);
        }
        let now = local(time().unwrap_or((12, 0, 0)));
        let clock_due = now != shown;
        if PREFS_SHUT.swap(false, Ordering::Relaxed) {
            let r = prefs_area();
            dirty = Some(dirty.map_or(r, |d| union(d, r)));
        }
        // Draw in the back buffer, then copy what changed to the screen.
        desk.refresh();
        if let Some(r) = dirty {
            repaint(&screen, r, &desk, now, &dog, &calc);
            out.present(r);
        }
        // UX review B2: the program name at the right of the menu bar
        // follows the front window (it showed Neo DOS while Quill was in
        // front, and Quill after Quill had closed).
        let front_now = crate::front(&desk.windows).and_then(|i| desk.windows[i]).map_or(0, |w| w.seq as u64 + 1);
        if front_now != named_front {
            named_front = front_now;
            if mbar_on() {
                let r = (desk_w() / 3, 0, desk_w() - desk_w() / 3, MBAR_H);
                repaint(&screen, r, &desk, now, &dog, &calc);
                out.present(r);
            }
        }
        // Step 1415: the click's answer is on the screen; how long it took.
        if answer_from != 0 {
            let t = ticks().wrapping_sub(answer_from.wrapping_sub(1)) as u64;
            if dirty.is_some() {
                ANSWER_N.fetch_add(1, Ordering::Relaxed);
                ANSWER_SUM.fetch_add(t, Ordering::Relaxed);
                ANSWER_MAX.fetch_max(t, Ordering::Relaxed);
                if t > 10 {
                    ANSWER_SLOW.fetch_add(1, Ordering::Relaxed);
                }
            }
            answer_from = 0;
        }
        // Step 1508: the on-screen keyboard's repeat and dwell.
        let osk_was = osk::at();
        if osk::tick() {
            let r = union(osk_was, osk::at());
            repaint(&screen, r, &desk, now, &dog, &calc);
            out.present(r);
        }
        // Step 1413: held still long enough (0.6 s): the right-click menu.
        if let Some((t0, q)) = hold {
            if ticks().wrapping_sub(t0) >= 60 {
                hold = None;
                sound::click(0);
                if desk.buttons & 1 != 0 && !CTX_OPEN.load(Ordering::Relaxed) {
                    if let Some(target) = desk.ctx_target(q) {
                        ctx_open(q, target);
                        repaint(&screen, ctx_at(), &desk, now, &dog, &calc);
                        out.present(ctx_at());
                    }
                }
            }
        }
        if clock_due {
            // The tiles and the Bar's time, under windows that are over them.
            measure(&mut readings);
            for r in [(tx_at(), ty_at(), TW, TH), meter_at(), (desk_w() - 60, desk_h() - 32, 48, 20)] {
                repaint(&screen, r, &desk, now, &dog, &calc);
                out.present(r);
            }
            shown = now;
            redraws += 1;
            // Step 492: a system service stopped (the kernel counts every
            // stop): one quiet note on the Bar, no window. A program Neo
            // DOS ran gets its window through GRIM_REAPER instead.
            if redraws % 2 == 0 {
                let mut b = [0u8; 256];
                let report = neo_rt::hardware(FOCUS, neo_rt::HW_LAST_STOP, &mut b).unwrap_or(0).min(b.len());
                let text = core::str::from_utf8(&b[..report]).unwrap_or("");
                let n = reaper_field(text, "stopped").parse::<u64>().unwrap_or(0);
                if n > STOPS_SEEN.load(Ordering::Relaxed) {
                    STOPS_SEEN.store(n, Ordering::Relaxed);
                    if SERVICES.contains(&reaper_field(text, "name")) {
                        dog.say(
                            "Jedan servis je stao; BOOTLOG kaže koji.",
                            "A system service stopped; BOOTLOG says which.",
                        );
                        let r = union(dog_at(), bubble_at());
                        repaint(&screen, r, &desk, now, &dog, &calc);
                        out.present(r);
                    }
                }
            }
        }
        // Step 996: the timer is up: a notification and Dijana says so.
        let at = TIMER_AT.load(Ordering::Relaxed);
        if at != 0 && neo_rt::clock() >= at {
            TIMER_AT.store(0, Ordering::Relaxed);
            let secs = TIMER_SECS.load(Ordering::Relaxed);
            let mut line = lang::Txt::new();
            if secs >= 60 && secs % 60 == 0 {
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!("TIMER {} min: Tajmer / Timer", secs / 60));
            } else {
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!("TIMER {} s: Tajmer / Timer", secs));
            }
            notes::own(line.as_str(), 1);
            sound::moment("timer");
            line.push("\n");
            let _ = neo_rt::print(line.as_str());
            dog.say("Vreme je isteklo!", "Time is up!");
            dog.wake();
            repaint(&screen, full_at(), &desk, now, &dog, &calc);
            out.present(full_at());
        }
        // Step 1261: FX TEST draws the whole desk ten times with every
        // effects profile and writes the time per frame to the log, where
        // Neo DOS reads it. The profile is put back.
        if FX_TEST.swap(false, Ordering::Relaxed) {
            let (old, extras) = (effects::profile() | effects::reduced_bit() | effects::more_bit(), effects::extras());
            let mut line = lang::Txt::new();
            let _ = core::fmt::Write::write_fmt(&mut line, format_args!("FX TEST {}x{}:", desk_w(), desk_h()));
            for (p, word) in [(effects::OFF, "off"), (effects::CALM, "calm"), (effects::FULL, "full")] {
                effects::set(p, extras);
                desk.restyle();
                let t0 = ticks();
                for _ in 0..10 {
                    repaint(&screen, full_at(), &desk, now, &dog, &calc);
                    out.present(full_at());
                }
                // Ten frames, ticks of 10 ms: the ticks are the ms per frame.
                let ms = ticks().wrapping_sub(t0);
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!(" {} {} ms", word, ms));
            }
            effects::set(old, extras);
            desk.restyle();
            repaint(&screen, full_at(), &desk, now, &dog, &calc);
            out.present(full_at());
            line.push(" per frame");
            notes::own(line.as_str(), 1);
            line.push("\n");
            let _ = neo_rt::print(line.as_str());
            repaint(&screen, full_at(), &desk, now, &dog, &calc);
            out.present(full_at());
        }
        out.move_arrow(pointer);
        // Step 1503: with the whole screen magnified, a window chosen with
        // the keyboard comes into view; the next move of the pointer takes
        // the view back to it.
        let seq = desk.windows.iter().rev().flatten().find(|w| !w.hidden).map_or(0, |w| w.seq);
        if FOCUS_SEQ.swap(seq as u64, Ordering::Relaxed) != seq as u64 && desk.buttons == 0 {
            if let (Some(w), (1.., true)) = (desk.windows.iter().flatten().find(|w| w.seq == seq), effects::zoom()) {
                let (ww, wh) = w.shown();
                if out.follow((w.at.0 + ww / 2, w.at.1 + wh / 2)) {
                    out.present(full_at());
                }
            }
        }
        neo_rt::sleep(2);
    }
}

/// Step 996: when the timer is up (the clock's seconds, 0 none) and how
/// long it was (desk tag 49, 9).
static TIMER_AT: AtomicU64 = AtomicU64::new(0);
static TIMER_SECS: AtomicU64 = AtomicU64::new(0);

/// Step 1415 (SPEED ANSWER, desk tag 49, 10): how fast the desk answered
/// clicks since the start, as a notification and a line in the log (a1 1
/// starts counting again).
fn answer_report(clear: bool) {
    let n = ANSWER_N.load(Ordering::Relaxed);
    let mut line = lang::Txt::new();
    if n == 0 {
        line.push("ANSWER 0: nijedan klik još / no clicks yet");
    } else {
        let avg = ANSWER_SUM.load(Ordering::Relaxed) * 10 / n;
        let max = ANSWER_MAX.load(Ordering::Relaxed) * 10;
        let slow = ANSWER_SLOW.load(Ordering::Relaxed);
        let _ = core::fmt::Write::write_fmt(
            &mut line,
            format_args!("ANSWER {} clicks: average {} ms, slowest {} ms, over 100 ms {}", n, avg, max, slow),
        );
    }
    notes::own(line.as_str(), 1);
    line.push("\n");
    let _ = neo_rt::print(line.as_str());
    if clear {
        for a in [&ANSWER_N, &ANSWER_SUM, &ANSWER_MAX, &ANSWER_SLOW] {
            a.store(0, Ordering::Relaxed);
        }
    }
}

/// Step 1418: where each window was last put by hand, by its name (the
/// eight bytes of the title as one number), for this session.
const PLACES: usize = 16;
static PLACE_KEY: [AtomicU64; PLACES] = [const { AtomicU64::new(0) }; PLACES];
static PLACE_AT: [AtomicU64; PLACES] = [const { AtomicU64::new(0) }; PLACES];
static PLACE_NEXT: AtomicU64 = AtomicU64::new(0);
/// Windows keep their place (on by default; `WINDOW PLACES OFF`).
static PLACES_ON: AtomicBool = AtomicBool::new(true);

fn keep_place(title: [u8; 8], (x, y): (i32, i32)) {
    if !PLACES_ON.load(Ordering::Relaxed) {
        return;
    }
    let key = u64::from_le_bytes(title).max(1);
    let k = (0..PLACES).find(|&k| PLACE_KEY[k].load(Ordering::Relaxed) == key).unwrap_or_else(|| {
        let k = PLACE_NEXT.fetch_add(1, Ordering::Relaxed) as usize % PLACES;
        PLACE_KEY[k].store(key, Ordering::Relaxed);
        k
    });
    PLACE_AT[k].store((x as u32 as u64) << 32 | y as u32 as u64, Ordering::Relaxed);
}

fn kept_place(title: [u8; 8]) -> Option<(i32, i32)> {
    if !PLACES_ON.load(Ordering::Relaxed) {
        return None;
    }
    let key = u64::from_le_bytes(title).max(1);
    let k = (0..PLACES).find(|&k| PLACE_KEY[k].load(Ordering::Relaxed) == key)?;
    let v = PLACE_AT[k].load(Ordering::Relaxed);
    Some(((v >> 32) as u32 as i32, v as u32 as i32))
}

/// Step 1261: FX TEST asked for (desk tag 49, 8).
static FX_TEST: AtomicBool = AtomicBool::new(false);
