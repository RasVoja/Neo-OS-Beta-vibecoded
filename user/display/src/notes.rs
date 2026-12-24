//! The notification server, step 227 (docs/LOOK-AND-KIT.md, K4): any
//! program sends a line (`neo_rt::notify`, Neo DOS `NOTIFY`), the desk
//! shows it for a few seconds in the top right corner, under the menu
//! bar, and keeps the last eight for Neo › Notifications. One at a time,
//! never over the pointer's work: a new one takes the old one's place.
//! With *reduced motion* it does not slide in. Linux box programs come
//! through the freedesktop interface later (org.freedesktop.Notifications).
//!
//! Inspired by: Growl (Mac OS X, 2004), the freedesktop notification
//! specification (2004), Ringhio (AmigaOS 4.1, 2008), MorphOS Magic
//! Beacon (2010s).

use core::sync::atomic::{AtomicU64, Ordering};

pub const KEEP: usize = 8;
pub const TEXT: usize = 96;
/// How long a notification stays on the screen.
pub const SHOW_MS: i32 = 5_000;

#[derive(Clone, Copy)]
pub struct Note {
    pub text: [u8; TEXT],
    pub len: usize,
    pub kind: u64,
    /// Its number since the start (1, 2, ...).
    pub seq: u64,
}

const EMPTY: Note = Note { text: [0; TEXT], len: 0, kind: 0, seq: 0 };

struct State {
    /// The text coming in pieces.
    incoming: [u8; TEXT],
    incoming_len: usize,
    /// The last ones, newest at `(next - 1) % KEEP`.
    kept: [Note; KEEP],
    next: usize,
    /// How long the newest one still shows (ms), 0 when gone.
    showing_ms: i32,
}

static mut STATE: State = State { incoming: [0; TEXT], incoming_len: 0, kept: [EMPTY; KEEP], next: 0, showing_ms: 0 };
static COUNT: AtomicU64 = AtomicU64::new(0);

fn state() -> &'static mut State {
    // Only the display service's one thread uses it.
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

/// How many notifications came since the start.
pub fn count() -> u64 {
    COUNT.load(Ordering::Relaxed)
}

/// A notification from the desk itself (FX TEST's result).
pub fn own(text: &str, kind: u64) {
    for chunk in text.as_bytes().chunks(16) {
        let mut b = [0u8; 16];
        b[..chunk.len()].copy_from_slice(chunk);
        piece(
            u64::from_le_bytes(b[..8].try_into().unwrap_or([0; 8])),
            u64::from_le_bytes(b[8..].try_into().unwrap_or([0; 8])),
        );
    }
    show(kind);
}

/// A piece of the coming text: 16 bytes, 0 after the end.
pub fn piece(a0: u64, a1: u64) {
    let st = state();
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&a0.to_le_bytes());
    b[8..].copy_from_slice(&a1.to_le_bytes());
    for &c in b.iter().take_while(|&&c| c != 0) {
        if st.incoming_len < TEXT {
            st.incoming[st.incoming_len] = c;
            st.incoming_len += 1;
        }
    }
}

/// The text that came in pieces becomes a notification, shown now.
pub fn show(kind: u64) {
    let st = state();
    let mut len = st.incoming_len;
    while len > 0 && core::str::from_utf8(&st.incoming[..len]).is_err() {
        len -= 1;
    }
    let seq = COUNT.fetch_add(1, Ordering::Relaxed) + 1;
    let slot = st.next % KEEP;
    st.kept[slot] = Note { text: st.incoming, len, kind: kind.min(2), seq };
    st.next = st.next.wrapping_add(1);
    st.incoming_len = 0;
    st.incoming = [0; TEXT];
    st.showing_ms = SHOW_MS;
}

/// The newest one, while it shows.
pub fn current() -> Option<Note> {
    let st = state();
    (st.showing_ms > 0 && st.next > 0).then(|| st.kept[(st.next - 1) % KEEP])
}

/// The kept ones, newest first.
pub fn kept() -> impl Iterator<Item = Note> {
    let st = state();
    let n = st.next.min(KEEP);
    (0..n).map(move |k| st.kept[(st.next - 1 - k) % KEEP])
}

/// Time passes; true when the notification just went away (draw again).
pub fn tick(ms: i32) -> bool {
    let st = state();
    if st.showing_ms <= 0 {
        return false;
    }
    st.showing_ms -= ms;
    st.showing_ms <= 0
}

/// Puts the one showing away (a click on it).
pub fn dismiss() -> bool {
    let st = state();
    let was = st.showing_ms > 0;
    st.showing_ms = 0;
    was
}

pub fn text(n: &Note) -> &str {
    core::str::from_utf8(&n.text[..n.len]).unwrap_or("")
}
