//! The small second window beside a program (steps 1434 and 1428): a
//! lesson's card or the help with a text, one at a time. While a program
//! of Neo DOS has its window open the card gets its turn between that
//! program's events; at the prompt, between keys.

use crate::{assist, lessoncard, Txt};
use core::sync::atomic::{AtomicBool, Ordering};

/// Bytes waiting to be typed at the prompt (a card's *Open*).
static mut TYPED: Option<(Txt, usize)> = None;
static BUSY: AtomicBool = AtomicBool::new(false);
/// Neo DOS waits at its prompt, so a card can start a program.
static FREE: AtomicBool = AtomicBool::new(false);

fn typed() -> &'static mut Option<(Txt, usize)> {
    // Safe: only the one thread of Neo DOS uses it, never inside itself.
    unsafe { &mut *core::ptr::addr_of_mut!(TYPED) }
}

pub fn is_open() -> bool {
    lessoncard::is_open() || assist::is_open()
}

/// Is Neo DOS at its prompt (no program of its own in a window)?
pub fn free() -> bool {
    FREE.load(Ordering::Relaxed)
}

/// Closes whatever stands there.
pub fn close() {
    lessoncard::close();
    assist::close();
}

/// After a card opened or closed: programs give it turns, or not.
pub fn changed() {
    neo_gfx::set_idle(if is_open() { Some(in_program) } else { None });
}

/// Types a line at the prompt, over what somebody began to type (Ctrl+X).
pub fn type_line(line: &str) {
    let mut t = Txt::new();
    t.push("\x18");
    t.push(line);
    t.push("\r");
    *typed() = Some((t, 0));
}

fn in_program() {
    FREE.store(false, Ordering::Relaxed);
    tick();
}

/// While Neo DOS waits at the prompt. Gives a byte to type, if any.
pub fn at_prompt() -> Option<u8> {
    if let Some((t, at)) = typed() {
        if let Some(&b) = t.as_str().as_bytes().get(*at) {
            *at += 1;
            return Some(b);
        }
        *typed() = None;
    }
    FREE.store(true, Ordering::Relaxed);
    tick();
    None
}

fn tick() {
    if BUSY.swap(true, Ordering::Relaxed) {
        return;
    }
    lessoncard::turn();
    assist::turn();
    BUSY.store(false, Ordering::Relaxed);
}
