//! Reset keys, on a USB keyboard (all of them are kept, for every habit):
//!
//! - Shift + left Alt + right Alt: soft reset, the Amiga way for every PC
//!   keyboard (the owner's choice, 2 December 2026). Either Shift works, and
//!   the keys can go down in any order. The two Alt keys stand in for the
//!   Amiga's two Amiga keys, so it works where the Win key is locked or
//!   missing (gaming keyboards, laptops),
//! - Ctrl+Alt+Del: soft reset (DOS and Windows),
//! - Ctrl + Neo + Esc (the key with the Neo/Windows logo, either side): soft
//!   reset (the Amiga's Ctrl+Amiga+Amiga; many keyboards have one logo key),
//! - Ctrl + left Neo + right Neo: soft reset, the Amiga's own
//!   Ctrl+Amiga+Amiga (step 138), on keyboards with both logo keys,
//! - left Shift + right Shift + Esc: hard reset (RISC OS style): the chipset
//!   restarts the whole machine, devices included.
//!
//! Every reset first tries the ACPI reset register from the FADT (what the
//! firmware itself uses), then the keyboard controller and the chipset.

use core::sync::atomic::{AtomicU32, Ordering};

const L_CTRL: u16 = 29;
const R_CTRL: u16 = 97;
const L_ALT: u16 = 56;
const R_ALT: u16 = 100;
const L_SHIFT: u16 = 42;
const R_SHIFT: u16 = 54;
const L_NEO: u16 = 125;
const R_NEO: u16 = 126;
const DELETE: u16 = 111;
/// Del on the numeric keypad (with Num Lock off), as PCs always took it.
const KP_DELETE: u16 = 83;
const ESC: u16 = 1;

static HELD: AtomicU32 = AtomicU32::new(0);

fn bit(code: u16) -> u32 {
    match code {
        L_CTRL => 1,
        R_CTRL => 2,
        L_ALT => 4,
        R_ALT => 8,
        L_SHIFT => 16,
        R_SHIFT => 32,
        L_NEO => 64,
        R_NEO => 128,
        _ => 0,
    }
}

/// What the keys held and the one just pressed ask for: `Some(hard)`.
pub fn wanted(held: u32, code: u16) -> Option<bool> {
    let ctrl = held & 3 != 0;
    let alt = held & 12 != 0;
    let neo = held & 192 != 0;
    let both_shift = held & 16 != 0 && held & 32 != 0;
    let both_neo = held & 192 == 192;
    let shift = held & 48 != 0;
    let both_alt = held & 12 == 12;
    if shift && both_alt && matches!(code, L_ALT | R_ALT | L_SHIFT | R_SHIFT) {
        // Shift+Alt+Alt: whichever of the three keys goes down last
        // completes it.
        Some(false)
    } else if ctrl && alt && (code == DELETE || code == KP_DELETE) {
        Some(false)
    } else if ctrl && both_neo && (code == L_NEO || code == R_NEO) {
        // Ctrl+Amiga+Amiga (Amiga, 1985): the second Win key completes it.
        Some(false)
    } else if ctrl && neo && code == ESC {
        Some(false)
    } else if both_shift && code == ESC {
        Some(true)
    } else {
        None
    }
}

/// A key went down or up (key codes as in neo-keys). Restarts the PC when
/// a reset combination is complete.
pub fn key(code: u16, down: bool) {
    let b = bit(code);
    if b != 0 {
        if down {
            HELD.fetch_or(b, Ordering::Relaxed);
        } else {
            HELD.fetch_and(!b, Ordering::Relaxed);
        }
    }
    if !down {
        return;
    }
    // The modifier just pressed counts as held already.
    let held = HELD.load(Ordering::Relaxed);
    if let Some(hard) = wanted(held, code) {
        crate::kprintln!("{} reset (keyboard).", if hard { "Hard" } else { "Soft" });
        crate::arch::reset(hard);
    }
    // Ctrl+Alt with another key: written to the boot log, so BOOTLOG
    // CTRL+ALT shows what a keyboard's Del sends when Ctrl+Alt+Del does not
    // restart (S-154 test, 4 December 2026).
    if held & 3 != 0 && held & 12 != 0 && bit(code) == 0 {
        crate::kprintln!("Keys: Ctrl+Alt+key {} (held {:#04x}); Del is 111, keypad Del 83.", code, held);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(codes: &[u16]) -> u32 {
        codes.iter().fold(0, |h, &c| h | bit(c))
    }

    #[test]
    fn shift_alt_alt_is_soft() {
        for shift in [L_SHIFT, R_SHIFT] {
            assert_eq!(wanted(held(&[shift, L_ALT, R_ALT]), R_ALT), Some(false));
            assert_eq!(wanted(held(&[L_ALT, R_ALT, shift]), shift), Some(false));
        }
        // One Alt with Shift is the layout switch, not a reset.
        assert_eq!(wanted(held(&[L_SHIFT, L_ALT]), L_ALT), None);
        assert_eq!(wanted(held(&[R_SHIFT, R_ALT]), R_ALT), None);
    }

    #[test]
    fn hard_and_others() {
        assert_eq!(wanted(held(&[L_SHIFT, R_SHIFT]), ESC), Some(true));
        assert_eq!(wanted(held(&[L_SHIFT]), ESC), None);
        assert_eq!(wanted(held(&[L_CTRL, L_ALT]), DELETE), Some(false));
        assert_eq!(wanted(held(&[L_CTRL, L_NEO, R_NEO]), R_NEO), Some(false));
    }
}
