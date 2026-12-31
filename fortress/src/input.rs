//! Bytes typed on the serial console.
//!
//! The UART raises an interrupt when a byte arrives; the handler moves every
//! waiting byte into a small buffer and wakes the thread that waits for
//! input. A reader that finds the buffer empty parks until then, so nothing
//! polls the port any more. When the buffer is full, further bytes are
//! dropped (and counted).

use crate::sched;
use crate::sync::SpinLock;
use core::sync::atomic::{AtomicU64, Ordering};

const SIZE: usize = 256;

struct Ring {
    buf: [u8; SIZE],
    head: usize,
    len: usize,
}

static RING: SpinLock<Ring> = SpinLock::new(Ring { buf: [0; SIZE], head: 0, len: 0 });
/// Thread waiting for input, or `NOBODY`.
static WAITER: AtomicU64 = AtomicU64::new(NOBODY);
const NOBODY: u64 = u64::MAX;

/// Serial interrupts handled so far.
pub static IRQS: AtomicU64 = AtomicU64::new(0);
/// Bytes dropped because the buffer was full.
pub static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Called from the serial interrupt (interrupts off).
pub fn irq() {
    IRQS.fetch_add(1, Ordering::Relaxed);
    {
        let mut r = RING.lock();
        while let Some(b) = crate::arch::getc() {
            if b == 0x1B && crate::fbcon::reveal() {
                continue;
            }
            r.put(b);
        }
    }
    wake();
}

/// Where keyboard bytes go instead of the console, while a window has the
/// focus: that window's event port (set by the display service).
static FOCUS: crate::sync::SpinLock<Option<alloc::sync::Arc<crate::ipc::Port>>> = crate::sync::SpinLock::new(None);

/// The tag of a typed byte sent to a window: `EVENT_KEY` in neo-rt.
pub const EVENT_KEY: u64 = 18;

/// Sends keyboard bytes to `port` from now on, or back to the console.
/// (The serial console always types into the console.)
pub fn set_focus(port: Option<alloc::sync::Arc<crate::ipc::Port>>) {
    let_go();
    *FOCUS.lock() = port;
}

/// A game that holds the mouse and the keys (step 1632): the window in
/// focus, when it asked the display service for it (`WINDOW_HOLD`). It
/// hears every key going down and up, not only what is typed, and how the
/// mouse moves; the desk's pointer stands still meanwhile. Only the window
/// in focus can have it, so no program listens to keys typed elsewhere,
/// and any key of the desk (the Win key and its shortcuts) or a new focus
/// ends it.
/// Inspired by: pointer lock (W3C, 2012), Quake's mouse look (1996).
struct Hold {
    port: alloc::sync::Arc<crate::ipc::Port>,
    /// Movement not delivered yet (a full port loses none of it).
    left: (i64, i64),
    buttons: u64,
}
static HOLD: crate::sync::SpinLock<Option<Hold>> = crate::sync::SpinLock::new(None);
/// A cheap look at whether there is a hold.
static HELD: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// `EVENT_MOUSE` in neo-rt: a0 = dx | dy << 32 (as i32), a1 the buttons,
/// or `LET_GO` when the hold ended.
pub const EVENT_MOUSE: u64 = 24;
/// `EVENT_HELD` in neo-rt: a0 the key's code (neo-keys), a1 1 down, 0 up.
pub const EVENT_HELD: u64 = 25;
const LET_GO: u64 = 1 << 32;

/// The window in focus holds the mouse and the keys from now on.
pub fn hold(port: alloc::sync::Arc<crate::ipc::Port>) {
    *HOLD.lock() = Some(Hold { port, left: (0, 0), buttons: 0 });
    HELD.store(true, Ordering::Relaxed);
}

/// Ends the hold, tells the window, and shows the pointer again.
pub fn let_go() {
    if !HELD.swap(false, Ordering::Relaxed) {
        return;
    }
    let was = HOLD.lock().take();
    if let Some(h) = was {
        h.port.try_send(crate::ipc::Message::new(EVENT_MOUSE, [0, LET_GO, 0]));
    }
    crate::pointer::again();
}

/// The mouse moved: true when a window holds it.
pub fn held_mouse(dx: i64, dy: i64, buttons: u64) -> bool {
    if !HELD.load(Ordering::Relaxed) {
        return false;
    }
    let mut hold = HOLD.lock();
    let Some(h) = hold.as_mut() else { return false };
    h.left = (h.left.0 + dx, h.left.1 + dy);
    if h.left == (0, 0) && h.buttons == buttons {
        return true;
    }
    let (x, y) = (h.left.0 as i32 as u32 as u64, h.left.1 as i32 as u32 as u64);
    if h.port.try_send(crate::ipc::Message::new(EVENT_MOUSE, [x | y << 32, buttons & 7, 0])) {
        h.left = (0, 0);
        h.buttons = buttons;
    }
    true
}

/// A key went down or up (every keyboard driver says so).
pub fn raw_key(code: u16, down: bool) {
    if HELD.load(Ordering::Relaxed) {
        if let Some(h) = HOLD.lock().as_ref() {
            h.port.try_send(crate::ipc::Message::new(EVENT_HELD, [code as u64, down as u64, 0]));
        }
    }
}

/// Whether a window has the keyboard now (the terminal test waits for its
/// window before it types there).
pub fn has_focus() -> bool {
    FOCUS.lock().is_some()
}

/// The keyboard layout in use: 0 is US, 1 is Serbian Latin, 2 Serbian
/// Cyrillic. It lives here,
/// not in a driver, so both keyboard drivers and the Bar (which shows it
/// and switches it on a click) agree on it.
static LAYOUT: AtomicU64 = AtomicU64::new(0);
/// Who hears about a new layout: the display service's port.
static LAYOUT_SINK: crate::sync::SpinLock<Option<alloc::sync::Arc<crate::ipc::Port>>> =
    crate::sync::SpinLock::new(None);
/// The tag of that message (`LAYOUT_CHANGED` in neo-rt); a0 is the layout,
/// a1 is 1 when the user switched it (Alt+Shift, the Bar), so the desk
/// keeps it in ENVARC:kbd, and 0 when a program set it (Neo DOS loading
/// ENVARC:kbd at start, a test).
pub const LAYOUT_CHANGED: u64 = 9;

/// Sticky keys (step 152, accessibility): Shift, Ctrl, Alt or the Win key
/// pressed and let go alone holds for the next key, so a shortcut needs no
/// two fingers. Every keyboard driver reads it.
/// Inspired by: StickyKeys (Windows 95 Accessibility Options, 1995; first
/// in Easy Access, Mac System 6, 1988).
static STICKY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub fn sticky() -> bool {
    STICKY.load(Ordering::Relaxed)
}

pub fn set_sticky(on: bool) {
    if STICKY.swap(on, Ordering::Relaxed) != on {
        crate::kprintln!("Sticky keys {}.", if on { "on" } else { "off" });
    }
}

pub fn layout() -> u64 {
    LAYOUT.load(Ordering::Relaxed)
}

/// The layouts the Bar's click and call 26 op 2 go through: US, Serbian
/// Latin and, since step 374 (3.12.2026), Serbian Cyrillic.
pub const LAYOUTS_SHOWN: u64 = 3;

/// Sets the layout (0, 1 or 2) and tells the display service if it changed.
pub fn set_layout(layout: u64) {
    change_layout(layout, false);
}

/// The user switched the layout (Alt+Shift, a click on the Bar's switch):
/// as `set_layout`, and the display service is told to keep it.
pub fn user_layout(layout: u64) {
    change_layout(layout, true);
}

fn change_layout(layout: u64, by_user: bool) {
    let layout = layout % 3;
    if LAYOUT.swap(layout, Ordering::Relaxed) != layout {
        if let Some(port) = LAYOUT_SINK.lock().as_ref() {
            port.try_send(crate::ipc::Message::new(LAYOUT_CHANGED, [layout, u64::from(by_user), 0]));
        }
    }
}

/// Sends layout changes to `port` from now on (and the layout now).
pub fn set_layout_sink(port: Option<alloc::sync::Arc<crate::ipc::Port>>) {
    if let Some(p) = &port {
        p.try_send(crate::ipc::Message::new(LAYOUT_CHANGED, [layout(), 0, 0]));
    }
    *LAYOUT_SINK.lock() = port;
}

/// Adds one byte, as typed on a keyboard (the keyboard service, or the
/// virtio keyboard): to the window in focus if there is one, else to the
/// console.
pub fn push(b: u8) {
    push_key(b, 0);
}

/// Adds one byte typed with `modifiers` held (neo-keys' SHIFT, CTRL, ALT
/// and NEO bits): a window in focus gets them as the event's second word.
pub fn push_key(b: u8, modifiers: u64) {
    KEYS_TYPED.fetch_add(1, Ordering::Relaxed);
    // Esc on the quiet boot screen shows the boot log, and only that.
    if b == 0x1B && crate::fbcon::reveal() {
        return;
    }
    // The lock screen (step 768): every key is the lock's while it is on.
    if crate::lock::locked() {
        crate::lock::key(b);
        return;
    }
    if desk_key(b, modifiers) {
        let_go();
        return;
    }
    if let Some(port) = FOCUS.lock().as_ref() {
        // A slow window loses keys rather than stopping the keyboard.
        port.try_send(crate::ipc::Message::new(EVENT_KEY, [b as u64, modifiers, 0]));
        return;
    }
    push_console(b);
}

/// The tag of a desk key combination sent to the display service
/// (`DESK_KEY` in neo-rt); a0 is the key.
pub const DESK_KEY: u64 = 11;

/// The code of a player's button (step 628): a1 is its usage on HID's
/// consumer page.
pub const MEDIA: u64 = 0x10;

/// The neo-keys bit for the Win key (the one with the logo).
const NEO: u64 = 8;
/// The neo-keys bit for Shift.
const SHIFT: u64 = 1;

/// A message to the display service as a desk key with a code (the lock
/// screen, step 768): a0 = `code`, a1 = what it says.
pub fn desk_message(code: u64, a1: u64) {
    if let Some(port) = LAYOUT_SINK.lock().as_ref() {
        port.try_send(crate::ipc::Message::new(DESK_KEY, [code, a1, 0]));
    }
}

/// Win+Tab, Win+H, Win+W, Win+F, Win+M, Win+N and Win+L (the look, step
/// 149) belong to the desk (step 130): while the display service runs they go to it, never to the
/// window in focus or the console. True if it took the key.
fn desk_key(b: u8, modifiers: u64) -> bool {
    // 0x1E: the Win key tapped alone (neo-keys' NEO_TAP), the Neo menu;
    // 0x1F: the Menu key or Shift+F10 (MENU_TAP), the right-click menu.
    // Win+Shift+C is the camera (step 740); Win+C alone stays the window's.
    let camera = b.eq_ignore_ascii_case(&b'c') && modifiers & SHIFT != 0;
    if modifiers & NEO == 0
        || !camera
            && !matches!(
                b.to_ascii_lowercase(),
                b'\t'
                | b'h'
                | b'w'
                | b'f'
                | b'm'
                | b'n'
                | b'l'
                | b'e'
                | b'd'
                | b'p'
                | b'r'
                | b'u'
                | b'a'
                | b' '
                | b','
                // Win+plus, Win+minus and Win+Esc: the magnifier (1503).
                | b'+'
                | b'='
                | b'-'
                | 0x1B
                | 0x1C
                | 0x1D
                | 0x1E
                | 0x1F
                // Win+arrows: snap (step 1420).
                | 0x11
                | 0x12
                | 0x13
                | 0x14
                // Alt+Tab, the quick switch, and Win+Enter in the view of
                // all windows (step 1421).
                | 0x15
                | b'\r'
                | b'\n'
            )
    {
        return false;
    }
    // Win+Shift+P a picture of the screen, Win+Shift+R a take (the owner,
    // 18 December 2026: a key, saved to the stick or where GRAB TO says).
    if matches!(b.to_ascii_lowercase(), b'p' | b'r') {
        // Win+P alone stays the window's; Win+R alone is redo (step 920),
        // the desk's like Win+U undo, Win+A the Quick panel (991), Win+Space
        // one search (921) and Win+, the program's settings (992).
        if modifiers & SHIFT == 0 && b.eq_ignore_ascii_case(&b'p') {
            return false;
        }
    }
    if matches!(b.to_ascii_lowercase(), b'p' | b'r') && modifiers & SHIFT != 0 {
        crate::grab::key(b.eq_ignore_ascii_case(&b'r'));
        DESK_KEYS.fetch_add(1, Ordering::Relaxed);
        return true;
    }
    // Win+Shift+L locks the desk (step 768); Win+L alone is the look.
    if b.eq_ignore_ascii_case(&b'l') && modifiers & SHIFT != 0 && LAYOUT_SINK.lock().is_some() {
        crate::lock::lock();
        DESK_KEYS.fetch_add(1, Ordering::Relaxed);
        return true;
    }
    match LAYOUT_SINK.lock().as_ref() {
        Some(port) => {
            // 0x1B is a message of the desk's own (`desk_message`), so
            // Win+Esc goes as 0x16.
            let b = if b == 0x1B {
                0x16
            } else if camera {
                b'c'
            } else {
                b
            };
            port.try_send(crate::ipc::Message::new(DESK_KEY, [b as u64, 0, 0]));
            DESK_KEYS.fetch_add(1, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

/// Desk key combinations passed to the display service, for tests.
pub static DESK_KEYS: AtomicU64 = AtomicU64::new(0);

/// Set by the Neo menu's Restart (`shut_down` with 1, step 138): when Neo
/// DOS ends, the machine restarts instead of switching off.
pub static RESTART: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The state snapshot's beat (step 698): every this many seconds the timer
/// puts byte 0x1F into the console input; Neo DOS counts the beats and
/// writes its snapshot when its own interval (5 minutes by default) is
/// up. `neo.statetick=N` on the command line changes it (tests); 0 = off.
pub static STATE_TICK_SECS: AtomicU64 = AtomicU64::new(60);
/// The byte of that beat.
pub const STATE_BEAT: u8 = 0x1F;
/// "A restart was asked for: save the state, then end" (step 697): the
/// Neo menu's Restart and the three-finger salute put it into the console
/// input instead of Ctrl+D, which Shut down still uses (a clean end).
pub const STATE_RESTART: u8 = 0x1E;

/// "The desk was started again" (round 101, display.rs): Neo DOS tells it
/// the look and the other settings anew. 0, which no key types.
pub const DESK_BACK: u8 = 0;

/// Bytes typed on any keyboard (not the serial line), for `USB` and tests.
pub static KEYS_TYPED: AtomicU64 = AtomicU64::new(0);

/// Adds one byte to the console input, whoever has the focus.
pub fn push_console(b: u8) {
    RING.lock().put(b);
    wake();
}

fn wake() {
    let w = WAITER.load(Ordering::Relaxed);
    if w != NOBODY {
        sched::unpark(w);
    }
}

impl Ring {
    fn put(&mut self, b: u8) {
        if self.len == SIZE {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let at = (self.head + self.len) % SIZE;
        self.buf[at] = b;
        self.len += 1;
    }
}

/// Moves up to `out.len()` buffered bytes into `out` without waiting;
/// returns how many.
pub fn take(out: &mut [u8]) -> usize {
    let mut r = RING.lock();
    let n = r.len.min(out.len());
    for o in out[..n].iter_mut() {
        *o = r.buf[r.head];
        r.head = (r.head + 1) % SIZE;
    }
    r.len -= n;
    n
}

/// Waits until at least one byte has been typed, then returns what is
/// buffered (at most `out.len()` bytes, and at least one).
pub fn read(out: &mut [u8]) -> usize {
    if out.is_empty() {
        return 0;
    }
    let me = sched::current_id();
    loop {
        // Register first: a byte that arrives between the check and the
        // park leaves an unpark behind, so the park returns at once.
        WAITER.store(me, Ordering::Relaxed);
        let n = take(out);
        if n > 0 {
            WAITER.store(NOBODY, Ordering::Relaxed);
            return n;
        }
        sched::park();
    }
}
