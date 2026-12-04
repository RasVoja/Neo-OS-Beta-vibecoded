//! The desk's language (step 372): both (Serbian and English side by
//! side, as before), English, Serbian in Latin, or Serbian in Cyrillic.
//!
//! Every word on the desk is written as a pair, Serbian (Latin) and
//! English. Cyrillic is not a third copy: it is made from the Latin by
//! transliteration, letter for letter, as Serbian allows (lj, nj and dž are
//! one letter each). Words that are not Serbian stay as they are: commands
//! and names in capitals (DOS, ICE, HELP), words with q, w, x or y,
//! numbers, keys (Win+L) and files.
//!
//! The language is chosen by the Bar's language button (step 615; it was
//! the time until then), in the Neo menu, in View at the top,
//! or with `SETENV SAVE lang en|sr|cyr|both` in Neo DOS, which keeps it.
//! Inspired by: Locale (AmigaOS 2.1, 1992), the language switch next to the
//! clock (Windows 2000), Serbian's two scripts on equal terms.

use core::sync::atomic::{AtomicU64, Ordering};
use neo_gfx::Canvas as Screen;

pub const BOTH: u64 = 0;
pub const EN: u64 = 1;
pub const SR: u64 = 2;
pub const CYR: u64 = 3;
pub const LANGS: u64 = 4;

static LANG: AtomicU64 = AtomicU64::new(BOTH);
/// The look *Ја волим Србију* (step 590) draws everything in Cyrillic
/// while it is on; leaving it brings the chosen language back.
static FORCED_CYR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub fn get() -> u64 {
    if FORCED_CYR.load(Ordering::Relaxed) {
        return CYR;
    }
    LANG.load(Ordering::Relaxed)
}

/// Cyrillic for the look *Ја волим Србију* (step 590), or the chosen
/// language again.
pub fn force_cyrillic(on: bool) {
    FORCED_CYR.store(on, Ordering::Relaxed);
}

pub fn set(lang: u64) {
    LANG.store(if lang < LANGS { lang } else { BOTH }, Ordering::Relaxed);
}

pub fn next() -> u64 {
    (LANG.load(Ordering::Relaxed) + 1) % LANGS
}

/// The word Neo DOS keeps in ENVARC:lang.
pub fn word(lang: u64) -> &'static str {
    ["both", "en", "sr", "cyr"][(lang % LANGS) as usize]
}

/// The language's name, as the Neo menu and Dijana say it (in Latin; the
/// Cyrillic one is transliterated when it is drawn).
pub fn name(lang: u64) -> (&'static str, &'static str) {
    [
        ("srpski i engleski", "Serbian and English"),
        ("engleski", "English"),
        ("srpski, latinica", "Serbian, Latin"),
        ("srpski, ćirilica", "Serbian, Cyrillic"),
    ][(lang % LANGS) as usize]
}

/// Short name for the Neo menu item.
pub fn short(lang: u64) -> &'static str {
    ["SR · EN", "EN", "SR", "СР"][(lang % LANGS) as usize]
}

pub use neo_rt::lang::{cyr, Txt};

/// The words of a pair in the language now: "sr · en" for both.
pub fn pick(sr: &str, en: &str) -> Txt {
    let mut t = Txt::new();
    match get() {
        EN => t.push(en),
        SR => t.push(sr),
        CYR => return cyr(sr),
        _ => {
            t.push(sr);
            t.push(" · ");
            t.push(en);
        }
    }
    t
}

/// For short names with room for one word (the Bar, a tile): Serbian in
/// BOTH, as before.
pub fn pick_one(sr: &str, en: &str) -> Txt {
    if get() == BOTH {
        let mut t = Txt::new();
        t.push(sr);
        t
    } else {
        pick(sr, en)
    }
}

/// A text written "sr · en" (window titles, tile names): split at its
/// first " · " and picked. Text without one is shown as it is.
pub fn pick_joined(text: &str) -> Txt {
    match text.split_once(" · ") {
        Some((sr, en)) if get() != BOTH => pick(sr, en),
        _ => {
            let mut t = Txt::new();
            t.push(text);
            t
        }
    }
}

/// One side of a pair, for places that draw it themselves (Dijana's two
/// lines, the tour's two blocks): None in BOTH.
pub fn one(sr: &str, en: &str) -> Option<Txt> {
    (get() != BOTH).then(|| pick(sr, en))
}

/// Draws a pair: in both languages the Serbian in `ink` and " · English"
/// in `muted`; otherwise the one language in `ink`. Returns the x after it.
pub fn draw(s: &Screen, x: i32, y: i32, (sr, en): (&str, &str), ink: u32, muted: u32) -> i32 {
    if get() == BOTH {
        let after = s.text(x, y, sr, 1, ink);
        let after = s.text(after, y, " · ", 1, muted);
        s.text(after, y, en, 1, muted)
    } else {
        s.text(x, y, pick(sr, en).as_str(), 1, ink)
    }
}
