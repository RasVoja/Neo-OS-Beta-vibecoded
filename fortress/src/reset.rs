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
//! The soft ones are the three-finger salute (step 697, the owner's rule of
//! 12 December 2026): held for about 2 seconds (a slip of the hand does
//! nothing), they do not restart at once. They first ask Neo DOS to save
//! the state (as the Neo menu's Restart does: Neo DOS ends, writes
//! `DH0:state/`, and only then the kernel makes the OS reset, the warm
//! restart). If Neo DOS has not answered within 10 seconds, the salute
//! held again restarts anyway. The hard reset stays at once: it is the
//! bail-out for a frozen PC and saves nothing.
//!
//! Every reset first tries the ACPI reset register from the FADT (what the
//! firmware itself uses), then the keyboard controller and the chipset.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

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
/// When the salute's keys were all down (microseconds since start, + 1;
/// 0 = not armed).
static ARMED: AtomicU64 = AtomicU64::new(0);
/// When the save was asked for (microseconds + 1; 0 = not asked).
static ASKED: AtomicU64 = AtomicU64::new(0);
/// How long the salute is held (step 697).
pub const HOLD_US: u64 = 2_000_000;
/// How long Neo DOS has to save the state before the salute may restart
/// anyway.
pub const ANSWER_US: u64 = 10_000_000;

fn now() -> u64 {
    crate::iostat::now()
}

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

/// Shift, Ctrl, Alt and Win held now, as neo-keys' bits (1, 2, 4, 8).
pub fn modifiers() -> u64 {
    let h = HELD.load(Ordering::Relaxed);
    [(48, 1), (3, 2), (12, 4), (192, 8)].iter().map(|(m, b)| if h & m != 0 { *b } else { 0 }).sum()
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
    crate::input::raw_key(code, down);
    let b = bit(code);
    if b != 0 {
        if down {
            HELD.fetch_or(b, Ordering::Relaxed);
        } else {
            HELD.fetch_and(!b, Ordering::Relaxed);
        }
    }
    if !down {
        // A key of the salute let go: held long enough, it counts.
        let armed = ARMED.load(Ordering::Relaxed);
        if armed != 0 {
            ARMED.store(0, Ordering::Relaxed);
            salute(now().saturating_sub(armed - 1));
        }
        return;
    }
    // The modifier just pressed counts as held already.
    let held = HELD.load(Ordering::Relaxed);
    let combo = wanted(held, code);
    match combo {
        Some(true) => {
            // The bail-out: at once, nothing saved.
            crate::kprintln!("Hard reset (keyboard): the bail-out, nothing is saved.");
            crate::arch::reset(true);
        }
        Some(false) => {
            let armed = ARMED.load(Ordering::Relaxed);
            if armed == 0 {
                ARMED.store(now() + 1, Ordering::Relaxed);
                crate::kprintln!("Three-finger salute: hold it for 2 seconds (it saves the state first)...");
            } else if now().saturating_sub(armed - 1) >= HOLD_US {
                // A key repeat while held (PS/2 repeats the last key).
                ARMED.store(0, Ordering::Relaxed);
                salute(HOLD_US);
            }
        }
        None => {}
    }

    // Ctrl+Alt with another key: written to the boot log, so BOOTLOG
    // CTRL+ALT shows what a keyboard's Del sends when Ctrl+Alt+Del does not
    // restart (S-154 test, 4 December 2026).
    if combo.is_none() && held & 3 != 0 && held & 12 != 0 && bit(code) == 0 {
        crate::kprintln!("Keys: Ctrl+Alt+key {} (held {:#04x}); Del is 111, keypad Del 83.", code, held);
    }
}

/// The salute was held for `held` microseconds.
fn salute(held: u64) {
    // Without a clock (0) the time is unknown: it counts.
    if held < HOLD_US && now() != 0 {
        crate::kprintln!("Three-finger salute let go too soon ({} ms): nothing happens.", held / 1000);
        return;
    }
    let asked = ASKED.load(Ordering::Relaxed);
    if asked != 0 {
        if now().saturating_sub(asked - 1) >= ANSWER_US || now() == 0 {
            crate::kprintln!("Soft reset (keyboard): the state save did not answer; restarting anyway.");
            crate::arch::reset(false);
        }
        crate::kprintln!("Three-finger salute: the state is still being saved.");
        return;
    }
    ASKED.store(now() + 1, Ordering::Relaxed);
    crate::kprintln!("Soft reset (keyboard): asking Neo DOS to save the state first.");
    // As the Neo menu's Restart: Neo DOS ends, saves, and the kernel then
    // restarts (main.rs).
    crate::input::RESTART.store(true, Ordering::Relaxed);
    crate::input::push_console(crate::input::STATE_RESTART);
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
