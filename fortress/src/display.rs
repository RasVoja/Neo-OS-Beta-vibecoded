//! Finds the screen and starts the display service (bin/display).
//!
//! The kernel only finds the screen and hands the service its pieces as
//! capabilities; all drawing is done in user mode.
//!
//! - On a PC (x86_64), when the boot loader (GRUB, through UEFI GOP or
//!   VBE) has already set 800 x 600 at 32 bits, that framebuffer is used
//!   as it is: this is the screen on real PCs. Otherwise the screen is the
//!   standard VGA card under QEMU (the Bochs display, PCI 1234:1111): its
//!   framebuffer is BAR 0 and the service sets the mode itself through the
//!   card's registers (I/O ports 0x1CE-0x1D0). The clock is the CMOS chip
//!   (ports 0x70-0x71).
//! - On AArch64 (QEMU `virt`) the screen is ramfb: the kernel takes a piece
//!   of RAM for the framebuffer and tells the firmware interface (fw_cfg)
//!   where it is, once, at boot. The clock is the PL031 chip.
//!
//! The service's handles: 0 the framebuffer, 1 its control port, 2 the
//! clock, 3 the key focus (where typed keys go), and on a PC 4 the card's
//! mode registers.

use crate::{ipc, mem, process, sched};
use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicU64, Ordering};

/// The mode the screen runs in: 800 x 600, 32 bits per pixel.
pub const WIDTH: u64 = 800;
pub const HEIGHT: u64 = 600;
/// Pages of framebuffer of the desk's own mode (ramfb).
#[cfg(target_arch = "aarch64")]
pub const PAGES: u64 = (WIDTH * HEIGHT * 4).div_ceil(mem::PAGE_SIZE);

/// The screen's real mode, in pixels and bytes per line. It is the desk's
/// 800 x 600 unless the boot loader set a larger one (1920 x 1080 on a
/// real PC): then the desk is drawn in the middle of it.
static MODE_W: AtomicU64 = AtomicU64::new(WIDTH);
static MODE_H: AtomicU64 = AtomicU64::new(HEIGHT);
static MODE_PITCH: AtomicU64 = AtomicU64::new(WIDTH * 4);

/// The screen's width, height and bytes per line.
pub fn mode() -> (u64, u64, u64) {
    (MODE_W.load(Ordering::Relaxed), MODE_H.load(Ordering::Relaxed), MODE_PITCH.load(Ordering::Relaxed))
}

/// The largest desk (its back buffer must fit a piece of shared memory).
pub const MAX_DESK: (u64, u64) = (2560, 1440);

/// The desk's size: the screen's, between the desk's own 800 x 600 and the
/// largest desk. A larger screen gets the desk in the middle.
pub fn desk() -> (u64, u64) {
    let (w, h, _) = mode();
    (w.clamp(WIDTH, MAX_DESK.0), h.clamp(HEIGHT, MAX_DESK.1))
}

/// The display service's back buffer (the desk drawn in ordinary RAM):
/// the first shared block of the desk's size it makes. The screen
/// recorder reads pictures from here, not from the framebuffer: reading
/// video memory back is very slow on real cards (about a second for a
/// 1920 x 1080 screen on the Threadripper test PC, 3 December 2026),
/// while this is plain RAM.
static BACK: crate::sync::SpinLock<Option<Arc<process::Shared>>> = crate::sync::SpinLock::new(None);

/// Pages of the desk's back buffer.
fn back_pages() -> u64 {
    let (w, h) = desk();
    (w * h * 4).div_ceil(mem::PAGE_SIZE)
}

/// Called for every shared block a program makes: the display service's
/// first one of the desk's size is its back buffer.
pub fn note_shared(sh: &Arc<process::Shared>) {
    if sched::current_name() != NAME || sh.pages != back_pages() {
        return;
    }
    let mut back = BACK.lock();
    if back.is_none() {
        *back = Some(sh.clone());
    }
}

/// The desk's back buffer while the display service runs: its address
/// (RAM is identity mapped for the kernel), width and height in pixels;
/// a line is `width` pixels.
pub fn back() -> Option<(u64, u64, u64)> {
    let back = BACK.lock();
    let sh = back.as_ref()?;
    let (w, h) = desk();
    Some((sh.phys, w, h))
}

/// Pages of the whole screen (what the service may map).
pub fn pages() -> u64 {
    let (_, h, pitch) = mode();
    (pitch * h).div_ceil(mem::PAGE_SIZE)
}

/// Address of the desk's pixel (x, y) in the framebuffer at `fb`.
pub fn pixel_addr(fb: u64, x: u64, y: u64) -> *const u32 {
    let (w, h, pitch) = mode();
    let (dw, dh) = desk();
    let (ox, oy) = ((w - dw) / 2, (h - dh) / 2);
    (fb + (oy + y) * pitch + 4 * (ox + x)) as *const u32
}

/// The desk's pixel (x, y) as 0xRRGGBB.
pub fn pixel(fb: u64, x: u64, y: u64) -> u32 {
    unsafe { pixel_addr(fb, x, y).read_volatile() & 0xFF_FFFF }
}
/// Where the display service draws Dijana (x, y, width, height), and some
/// of her colours: white, tan, the scarf's red, black.
const DIJANA: (u64, u64, u64, u64) = (600, 550, 64, 48);
const DIJANA_COLOURS: [u32; 4] = [0xF4EFE6, 0xC9803C, 0xCD3228, 0x1E1E26];
/// Tells the display service to stop; it answers with its redraw count
/// (and Dijana's tips times 2^32). With `a0` = `GOOD_NIGHT` Dijana says
/// good night first (the system is shutting down).
pub const QUIT: u64 = 2;
pub const GOOD_NIGHT: u64 = 1;
/// Asks Dijana for a tip after an error; `a0` is the kind (1 to 4).
pub const DIJANA_TIP: u64 = 10;
/// The name programs find the display service by.
pub const NAME: &str = "display";

#[cfg(target_arch = "x86_64")]
mod pc {

    /// The card's mode registers (index and data port).
    pub const DISPI_IO: (u16, u16) = (0x1CE, 3);

    /// The loader's framebuffer, if its mode is one the service can draw
    /// the desk in: 32 bits, 0x00RRGGBB, at least the desk's 800 x 600
    /// (the desk is centred in a larger screen), with no padding left of
    /// the pixels. Returns its address and its width, height and pitch.
    fn boot_mode() -> Option<(u64, u64, u64, u64)> {
        let fb = crate::pvh::boot_framebuffer()?;
        let (w, h, pitch) = (fb.width as u64, fb.height as u64, fb.pitch as u64);
        let fits = fb.kind == 1
            && fb.bpp == 32
            && w >= super::WIDTH
            && h >= super::HEIGHT
            && pitch >= w * 4
            && fb.shifts == (16, 8, 0);
        fits.then_some((fb.addr, w, h, pitch))
    }

    /// The loader's framebuffer address, if it can be used.
    pub fn boot() -> Option<u64> {
        boot_mode().map(|m| m.0)
    }

    /// Records the loader's mode as the screen's.
    pub fn use_boot_mode() -> Option<u64> {
        let (addr, w, h, pitch) = boot_mode()?;
        super::MODE_W.store(w, super::Ordering::Relaxed);
        super::MODE_H.store(h, super::Ordering::Relaxed);
        super::MODE_PITCH.store(pitch, super::Ordering::Relaxed);
        Some(addr)
    }

    /// The framebuffer's physical address, if there is such a card.
    pub fn find() -> Option<u64> {
        let f = crate::pci::find(|f| f.id == 0x1111_1234)?;
        // A memory BAR, or it is not the card we know.
        let bar = f.mem_bar(0)?;
        f.enable(0x2);
        crate::pci::map(bar).ok().map(|a| a as u64)
    }
}

#[cfg(target_arch = "aarch64")]
mod ramfb {
    use super::{HEIGHT, PAGES, WIDTH};
    use core::ptr::{read_volatile, write_volatile};
    use core::sync::atomic::{AtomicU64, Ordering};

    /// QEMU `virt`'s firmware configuration interface: data at +0, the
    /// selector at +8 and the DMA address at +16, all big-endian.
    const FW_CFG: usize = 0x0902_0000;
    const FILE_DIR: u16 = 0x19;
    const DMA_ERROR: u32 = 0x01;
    const DMA_SELECT: u32 = 0x08;
    const DMA_WRITE: u32 = 0x10;
    /// 'XR24': 32-bit pixels, 0xXXRRGGBB, the same as on a PC.
    const XRGB8888: u32 = u32::from_le_bytes(*b"XR24");

    /// The framebuffer, once set up (0 = none).
    static FB: AtomicU64 = AtomicU64::new(0);

    #[repr(C)]
    struct DmaAccess {
        control: u32,
        length: u32,
        address: u64,
    }

    #[repr(C, packed)]
    struct Config {
        addr: u64,
        fourcc: u32,
        flags: u32,
        width: u32,
        height: u32,
        stride: u32,
    }

    fn select(key: u16) {
        unsafe { write_volatile((FW_CFG + 8) as *mut u16, key.to_be()) };
    }

    fn read_bytes(buf: &mut [u8]) {
        for b in buf {
            *b = unsafe { read_volatile(FW_CFG as *const u8) };
        }
    }

    /// The selector key of fw_cfg file `name`.
    fn find_file(name: &[u8]) -> Option<u16> {
        select(FILE_DIR);
        let mut n = [0u8; 4];
        read_bytes(&mut n);
        for _ in 0..u32::from_be_bytes(n).min(256) {
            let mut e = [0u8; 64];
            read_bytes(&mut e);
            let end = e[8..].iter().position(|&b| b == 0).unwrap_or(56);
            if &e[8..8 + end] == name {
                return Some(u16::from_be_bytes([e[4], e[5]]));
            }
        }
        None
    }

    /// Takes RAM for the framebuffer and gives it to ramfb, if QEMU has
    /// one (`-device ramfb`). Done once; later calls return the same.
    pub fn find() -> Option<u64> {
        let fb = FB.load(Ordering::Relaxed);
        if fb != 0 {
            return Some(fb);
        }
        let key = find_file(b"etc/ramfb")?;
        let fb = crate::mem::frame::alloc_contiguous(PAGES as usize)?;
        // RAM is identity mapped for the kernel: clear it to black.
        unsafe { core::ptr::write_bytes(fb as *mut u8, 0, (PAGES * crate::mem::PAGE_SIZE) as usize) };
        let cfg = Config {
            addr: fb.to_be(),
            fourcc: XRGB8888.to_be(),
            flags: 0,
            width: (WIDTH as u32).to_be(),
            height: (HEIGHT as u32).to_be(),
            stride: (WIDTH as u32 * 4).to_be(),
        };
        let dma = DmaAccess {
            control: (((key as u32) << 16) | DMA_SELECT | DMA_WRITE).to_be(),
            length: (core::mem::size_of::<Config>() as u32).to_be(),
            address: (&cfg as *const Config as u64).to_be(),
        };
        let dma_ptr = &dma as *const DmaAccess;
        unsafe {
            core::arch::asm!("dsb sy");
            write_volatile((FW_CFG + 16) as *mut u64, (dma_ptr as u64).to_be());
            // QEMU does the transfer during the write; wait anyway.
            let mut spins = 0;
            while u32::from_be(read_volatile(&(*dma_ptr).control)) & !DMA_ERROR != 0 && spins < 1_000_000 {
                spins += 1;
            }
            if u32::from_be(read_volatile(&(*dma_ptr).control)) & DMA_ERROR != 0 {
                for i in 0..PAGES {
                    crate::mem::frame::free(fb + i * crate::mem::PAGE_SIZE);
                }
                return None;
            }
        }
        FB.store(fb, Ordering::Relaxed);
        Some(fb)
    }
}

/// Where the kernel reads the framebuffer at physical address `fb`: itself
/// when it is inside the identity map, otherwise a window in the device
/// area (a high BAR on a real PC; reading it directly is a page fault).
#[cfg(not(target_arch = "x86_64"))]
pub fn view(fb: u64) -> u64 {
    fb
}

#[cfg(target_arch = "x86_64")]
pub fn view(fb: u64) -> u64 {
    static VIEW: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    static OF: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    if OF.load(Ordering::Relaxed) == fb {
        return VIEW.load(Ordering::Relaxed);
    }
    let v = crate::arch::paging::map_device(fb, pages() * mem::PAGE_SIZE).unwrap_or(fb);
    OF.store(fb, Ordering::Relaxed);
    VIEW.store(v, Ordering::Relaxed);
    v
}

/// The framebuffer's physical address, if there is a screen.
pub fn find() -> Option<u64> {
    #[cfg(target_arch = "x86_64")]
    return pc::use_boot_mode().or_else(pc::find);
    #[cfg(target_arch = "aarch64")]
    return ramfb::find();
}

/// A short name for the boot log.
pub fn kind() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if pc::boot().is_some() {
        return "boot loader's framebuffer (UEFI GOP or VBE)";
    }
    if cfg!(target_arch = "x86_64") {
        "VGA (Bochs display)"
    } else {
        "ramfb"
    }
}

/// The capabilities the display service gets.
fn caps(fb: u64, control: &Arc<ipc::Port>) -> Vec<process::Cap> {
    use process::{Cap, RIGHT_RECV};
    let mut caps = alloc::vec![Cap::Mem { phys: fb, pages: pages(), wc: true }, Cap::new(control.clone(), RIGHT_RECV)];
    #[cfg(target_arch = "x86_64")]
    caps.push(Cap::io(0x70, 2));
    #[cfg(target_arch = "aarch64")]
    caps.push(Cap::Mem { phys: 0x0901_0000, pages: 1, wc: false }); // the PL031 clock
    caps.push(Cap::KeyFocus);
    // The card's mode registers, unless the loader has set the mode: then
    // the service has no handle 4 and keeps the mode it finds.
    #[cfg(target_arch = "x86_64")]
    if pc::boot() != Some(fb) {
        let (io, len) = pc::DISPI_IO;
        caps.push(Cap::io(io, len));
    }
    // The boot volume, read only: the font of the desk's letters (step 1683).
    caps.push(Cap::Dir(process::Volume::Boot));
    caps
}

/// Starts the display service, if there is a screen and the program. It
/// keeps running and keeps the clock going; the returned port stops it.
pub fn start() -> Option<(u64, Arc<ipc::Port>)> {
    let fb = find()?;
    // The desk takes the screen: no more kernel text on it.
    crate::fbcon::stop();
    let file = crate::bootfs::image()?.find("bin/display")?;
    // Room for a burst of pointer reports (a 1000 Hz mouse sends 20 in one
    // turn of the service): a lost press or release breaks a click or a
    // drag (step 139).
    let control = ipc::Port::new(256);
    *BACK.lock() = None;
    let id = process::spawn_elf("display", file, caps(fb, &control), false).ok()?;
    crate::pointer::set_sink(Some(control.clone()));
    crate::input::set_layout_sink(Some(control.clone()));
    // Programs find it by name to open windows.
    ipc::withdraw(NAME);
    ipc::publish(NAME, control.clone());
    Some((id, control))
}

/// What the display service did while it ran.
pub struct Stopped {
    pub redraws: i64,
    /// Tips Dijana gave after errors.
    pub tips: i64,
    /// Window pictures made, and window moves (step 127).
    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
    pub pictures: i64,
    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
    pub moves: i64,
}

/// The desk that runs now, looked after by the keeper (`keep`).
static KEPT: crate::sync::SpinLock<Option<(u64, Arc<ipc::Port>)>> = crate::sync::SpinLock::new(None);
/// The windows' event ports of a desk that has just ended.
static WINDOWS: crate::sync::SpinLock<Vec<Arc<ipc::Port>>> = crate::sync::SpinLock::new(Vec::new());
/// `EVENT_DESK` in neo-rt: the desk was started again, open your window
/// again.
const EVENT_DESK: u64 = 26;

/// The display service is ending: which windows were open.
pub fn note_windows() {
    let ports = sched::with_current_process(|p| p.send_ports()).unwrap_or_default();
    *WINDOWS.lock() = ports;
}

/// Looks after the desk from now on (round 101, the owner's "anti freeze"):
/// if the display service ends by itself, or the freeze finder ends it
/// because it stopped drawing, it is started again. The programs go on
/// meanwhile; each is told to open its window again, with the same picture,
/// and Neo DOS sets the look and the other settings anew.
/// Inspired by: MINIX 3's reincarnation server (Tanenbaum, 2006), Windows
/// restarting Explorer (Microsoft, 1995).
pub fn keep(service: Option<(u64, Arc<ipc::Port>)>) {
    if service.is_none() {
        return;
    }
    *KEPT.lock() = service;
    sched::spawn("desk keeper", keeper);
}

/// The desk goes back to the caller (to be stopped); the keeper lets go.
pub fn kept() -> Option<(u64, Arc<ipc::Port>)> {
    KEPT.lock().take()
}

fn keeper() {
    /// So many times within `WITHIN` seconds, then it gives up: a desk that
    /// cannot start would only blink.
    const TIMES: usize = 4;
    const WITHIN: u64 = 60;
    let hz = crate::arch::HZ as u64;
    let mut at = [0u64; TIMES];
    let mut n = 0usize;
    let mut told: Vec<Arc<ipc::Port>> = Vec::new();
    loop {
        sched::sleep(hz / 10);
        // A program whose event port was full hears it a little later.
        told.retain(|w: &Arc<ipc::Port>| !w.try_send(ipc::Message::new(EVENT_DESK, [0, 0, 0])));
        let Some((id, control)) = KEPT.lock().as_ref().map(|k| (k.0, k.1.clone())) else { return };
        if process::ended(id).is_none() {
            continue;
        }
        let now = sched::TICKS.load(core::sync::atomic::Ordering::Relaxed);
        crate::pointer::set_sink(None);
        crate::input::set_layout_sink(None);
        crate::input::set_focus(None);
        ipc::withdraw(NAME);
        let first = at[n % TIMES];
        if n >= TIMES && now - first < WITHIN * hz {
            crate::watchdog::desk_lost();
            return;
        }
        at[n % TIMES] = now;
        n += 1;
        // Its windows, and those it was just being told about. Closing its
        // port lets every program go on that was waiting for it.
        told = core::mem::take(&mut *WINDOWS.lock());
        for m in control.close() {
            if let Some(process::Cap::Port { port, .. }) = m.cap {
                if !told.iter().any(|p| Arc::ptr_eq(p, &port)) {
                    told.push(port);
                }
            }
        }
        crate::watchdog::desk_back(n);
        let Some(new) = start() else {
            crate::watchdog::desk_lost();
            return;
        };
        {
            let mut kept = KEPT.lock();
            if kept.is_none() {
                // Shut down came in between: this desk has nobody to stop it.
                drop(kept);
                stop(new, false);
                return;
            }
            *kept = Some(new);
        }
        // Neo DOS hears it here, the windows on the next turn.
        crate::input::push_console(crate::input::DESK_BACK);
    }
}

/// Stops the display service, after Dijana's good night when the system
/// is shutting down (`good_night`).
pub fn stop((id, control): (u64, Arc<ipc::Port>), good_night: bool) -> Stopped {
    // The desk ends on purpose: the freeze finder stops listening.
    crate::watchdog::desk_stopped();
    crate::console::set_tee(None);
    crate::pointer::set_sink(None);
    crate::input::set_layout_sink(None);
    // Step 875: while the goodbye screen is up, any key goes to the
    // display service and skips it; a1 1 says a restart follows (no
    // goodbye screen then).
    crate::input::set_focus(if good_night { Some(control.clone()) } else { None });
    ipc::withdraw(NAME);
    let restart = crate::input::RESTART.load(core::sync::atomic::Ordering::Relaxed) as u64;
    control.send(ipc::Message::new(QUIT, [if good_night { GOOD_NIGHT } else { 0 }, restart, 0]));
    let code = process::wait(id);
    crate::input::set_focus(None);
    // Its back buffer goes back to the frame allocator.
    *BACK.lock() = None;
    // A program that was stopped answers with a negative code.
    if code < 0 {
        return Stopped { redraws: code, tips: 0, pictures: 0, moves: 0 };
    }
    Stopped {
        redraws: code & 0xFFFF_FFFF,
        tips: code >> 32 & 0xFF,
        pictures: code >> 40 & 0xFFF,
        moves: code >> 52 & 0x7FF,
    }
}

/// The display service draws the desk from user mode, through a device
/// memory capability, and keeps the clock going; the kernel checks pixels
/// in the framebuffer while it runs, then stops it.
pub fn self_test() -> (bool, String) {
    let Some(fb) = find() else {
        return (true, String::from("skipped: no screen"));
    };
    if crate::bootfs::image().and_then(|fs| fs.find("bin/display")).is_none() {
        return (true, String::from("skipped: no boot image"));
    }
    let threads = sched::thread_count();
    let free = mem::frame::free_frames();
    let heap = mem::heap::stats().mapped;
    let Some(service) = start() else {
        return (false, String::from("refused"));
    };
    // Let it run for over two seconds, so the clock ticks at least twice;
    // the pixels are checked while the service is still running.
    sched::sleep(250);
    // The framebuffer is inside the kernel's identity map.
    let px = |x: u64, y: u64| pixel(view(fb), x, y);
    // Things at the right edge and above the bottom edge move with the
    // size of the desk.
    let (dw, dh) = desk();
    let (rx, by) = (dw - WIDTH, dh - HEIGHT);
    let checks = [
        (0, 0, 0xFFFFFFu32),            // the menu bar at the top (step 614)
        (300, 120, 0xECECEA),           // the window's title bar
        (300, 215, 0xFFFFFF),           // the window's page
        (711 + rx, 500 + by, 0xFFFFFF), // Dijana's greeting bubble (its right edge stays; S-172 fix)
        (600 + rx, 290, 0xF4F6F3),      // the Clock tile
        (595 + rx, 440, 0xF4F6F3),      // the Meter tile, under it
        (740 + rx, 407, 0xFFFFFF),      // the end of the Meter's memory gauge
        (400, 590 + by, 0xE4E8E5),      // the Bar
    ];
    let right = checks.iter().filter(|&&(x, y, c)| px(x, y) == c).count();
    let mut ok = right == checks.len();
    // Dijana: her colours in her place, and a frame that changes (her
    // idle animation turns over in under a second).
    let (dx, dy, dijana_w, dijana_h) = DIJANA;
    let (dx, dy) = (dx + rx, dy + by);
    let snapshot = || {
        let (mut hash, mut hers) = (0u64, 0u32);
        for y in dy..dy + dijana_h {
            for x in dx..dx + dijana_w {
                let c = px(x, y);
                hash = hash.wrapping_mul(31).wrapping_add(c as u64);
                hers += DIJANA_COLOURS.contains(&c) as u32;
            }
        }
        (hash, hers)
    };
    let (first, hers) = snapshot();
    let moved = crate::thread_tests::wait_until(150, || snapshot().0 != first);
    ok &= hers > 300 && moved;
    // Dijana's tip after an error (as Neo DOS asks for one): she answers.
    service.1.send(ipc::Message::new(DIJANA_TIP, [3, 0, 0]));
    let Stopped { redraws, tips, .. } = stop(service, false);
    ok &= redraws >= 2 && tips == 1;
    ok &= crate::thread_tests::wait_until(100, || sched::thread_count() == threads);
    let heap_frames = (mem::heap::stats().mapped - heap) as u64 / mem::PAGE_SIZE;
    let leaked = free as i64 - mem::frame::free_frames() as i64 - heap_frames as i64;
    ok &= leaked == 0;
    (
        ok,
        alloc::format!(
            "{}x{} drawn from user mode at {:#x}, {} of {} pixels right, Dijana {} pixels{} ({} tip after an error), clock redrawn {} times, {} frames leaked",
            dw,
            dh,
            fb,
            right,
            checks.len(),
            hers,
            if moved { " and moving" } else { ", NOT moving" },
            tips,
            redraws,
            leaked
        ),
    )
}

/// The Bar shows the keyboard layout and switches it on a click. A driver
/// switching the layout (as Alt+Shift does) turns the Bar's box to a teal
/// "SR"; a click on the box goes on to Cyrillic "СР" (still teal, step
/// 374), a second click brings a white "US" back.
pub fn layout_test() -> (bool, String) {
    let Some(fb) = find() else {
        return (true, String::from("skipped: no screen"));
    };
    if crate::bootfs::image().and_then(|fs| fs.find("bin/display")).is_none() {
        return (true, String::from("skipped: no boot image"));
    }
    let threads = sched::thread_count();
    let free = mem::frame::free_frames();
    let heap = mem::heap::stats().mapped;
    crate::input::set_layout(0);
    let Some(service) = start() else {
        return (false, String::from("refused"));
    };
    let (dw, dh) = desk();
    // Inside the box's left end, below its rounded corner (S-184).
    let px = || pixel(view(fb), 700 + dw - WIDTH, 580 + dh - HEIGHT);
    let (white, teal) = (0xFFFFFF, 0x0D6F78);
    let wait = |c: u32| crate::thread_tests::wait_until(100, || px() == c);
    let mut ok = wait(white);
    let shown_us = ok;

    // A keyboard driver switches the layout.
    crate::input::set_layout(1);
    let shown_sr = wait(teal);
    ok &= shown_sr;

    // Click the box, at (714, 580): move there, press, let go; Cyrillic
    // comes on, a second click brings US back.
    let (x, y, _) = crate::pointer::position();
    crate::pointer::moved(714 + dw as i64 - WIDTH as i64 - x, 580 + dh as i64 - HEIGHT as i64 - y, 0);
    crate::pointer::moved(0, 0, 1);
    crate::pointer::moved(0, 0, 0);
    let cyrillic = crate::thread_tests::wait_until(100, || crate::input::layout() == 2) && wait(teal);
    ok &= cyrillic;
    crate::pointer::moved(0, 0, 1);
    crate::pointer::moved(0, 0, 0);
    let clicked = crate::thread_tests::wait_until(100, || crate::input::layout() == 0) && wait(white);
    ok &= clicked;

    stop(service, false);
    ok &= crate::thread_tests::wait_until(100, || sched::thread_count() == threads);
    let heap_frames = (mem::heap::stats().mapped - heap) as u64 / mem::PAGE_SIZE;
    let leaked = free as i64 - mem::frame::free_frames() as i64 - heap_frames as i64;
    ok &= leaked == 0;
    let say = |b: bool| if b { "" } else { "NOT " };
    (
        ok,
        alloc::format!(
            "Bar {}showed US, {}showed SR after the driver switched, a click {}went on to Cyrillic, another {}switched back, {} frames leaked",
            say(shown_us),
            say(shown_sr),
            say(cyrillic),
            say(clicked),
            leaked
        ),
    )
}

/// A program opens a window: bin/hello-window finds the display service by
/// name, shares a block of memory for its pixels and passes it in a message.
/// The kernel then finds those pixels on the screen, inside the frame the
/// service drew around them.
pub fn window_test() -> (bool, String) {
    let Some(fb) = find() else {
        return (true, String::from("skipped: no screen"));
    };
    let Some(file) = crate::bootfs::image().and_then(|fs| fs.find("bin/hello-window")) else {
        return (true, String::from("skipped: no boot image"));
    };
    let threads = sched::thread_count();
    let free = mem::frame::free_frames();
    let heap = mem::heap::stats().mapped;
    let Some(service) = start() else {
        return (false, String::from("display service refused"));
    };
    let id = match process::spawn_elf("hello-window", file, alloc::vec![], true) {
        Ok(id) => id,
        Err(e) => return (false, alloc::format!("refused: {}", e)),
    };
    let px = |x: u64, y: u64| pixel(view(fb), x, y);
    // The window's content starts below its title bar, at (571, 369).
    let (ox, oy) = (571, 369);
    let checks = [
        (ox + 5, oy + 5, 0x0D6F78u32),  // the teal page
        (ox + 100, oy + 60, 0xFFFFFF),  // the white disc
        (ox + 190, oy + 112, 0xC86F00), // the end of the full progress bar
        (ox + 150, oy - 15, 0xECECEA),  // its title bar, drawn by the service
    ];
    let shown = crate::thread_tests::wait_until(200, || checks.iter().all(|&(x, y, c)| px(x, y) == c));
    let right = checks.iter().filter(|&&(x, y, c)| px(x, y) == c).count();
    let mut ok = shown;
    // Stopping the service tells the program, which then ends.
    stop(service, false);
    let code = process::wait(id);
    ok &= code == 0;
    ok &= crate::thread_tests::wait_until(100, || sched::thread_count() == threads);
    let heap_frames = (mem::heap::stats().mapped - heap) as u64 / mem::PAGE_SIZE;
    let leaked = free as i64 - mem::frame::free_frames() as i64 - heap_frames as i64;
    ok &= leaked == 0;
    (
        ok,
        alloc::format!(
            "hello-window ended with {}, {} of {} pixels of its window right, {} frames leaked",
            code,
            right,
            checks.len(),
            leaked
        ),
    )
}

/// Steps 127 to 130 on the desk, with bin/hello-window: its window is
/// dragged (only its picture moves, the program draws nothing and the
/// picture is not made again), made a screen of its own with Win+F (its
/// pixels four times larger), the screen is pulled down by its title bar
/// so the desk shows above it, sent behind the desk and brought back with
/// Win+M, made a window again, minimized with Win+H (it slides into the
/// Bar), brought back with Win+Tab (it slides out) and closed with Win+W.
#[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
pub fn desk_test() -> (bool, String) {
    let Some(fb) = find() else {
        return (true, String::from("skipped: no screen"));
    };
    let Some(file) = crate::bootfs::image().and_then(|fs| fs.find("bin/hello-window")) else {
        return (true, String::from("skipped: no boot image"));
    };
    let threads = sched::thread_count();
    let free = mem::frame::free_frames();
    let heap = mem::heap::stats().mapped;
    let Some(service) = start() else {
        return (false, String::from("display service refused"));
    };
    let id = match process::spawn_elf("hello-window", file, alloc::vec![], true) {
        Ok(id) => id,
        Err(e) => return (false, alloc::format!("refused: {}", e)),
    };
    let px = |x: u64, y: u64| pixel(view(fb), x, y);
    let (teal, white, amber, title, black) = (0x0D6F78u32, 0xFFFFFF, 0xC86F00, 0xECECEA, 0);
    let (dw, dh) = desk();
    // Moves the pointer to (x, y) with `buttons` held.
    let go = |x: u64, y: u64, buttons: u64| {
        let (cx, cy, _) = crate::pointer::position();
        crate::pointer::moved(x as i64 - cx, y as i64 - cy, buttons);
        sched::sleep(3);
    };
    let keys = crate::input::DESK_KEYS.load(Ordering::Relaxed);
    let neo = |k: u8| {
        crate::input::push_key(k, 8);
        sched::sleep(5);
    };
    let mut said = Vec::new();
    let mut check = |what: &'static str, ok: bool| {
        if !ok {
            said.push(what);
        }
        ok
    };
    // Its window's contents start at (571, 369) and it has drawn all of
    // its progress bar.
    let (ox, oy) = (571, 369);
    let mut ok = check(
        "window",
        crate::thread_tests::wait_until(200, || px(ox + 5, oy + 5) == teal && px(ox + 190, oy + 112) == amber),
    );
    sched::sleep(20);

    // 127: drag it by its title bar, 200 left and 100 up, in ten moves.
    go(ox + 150, oy - 15, 0);
    go(ox + 150, oy - 15, 1);
    for k in 1..=10 {
        go(ox + 150 - 20 * k, oy - 15 - 10 * k, 1);
    }
    go(ox - 50, oy - 115, 0);
    let (nx, ny) = (ox - 200, oy - 100);
    ok &= check(
        "dragged",
        crate::thread_tests::wait_until(50, || px(nx + 5, ny + 5) == teal && px(nx + 190, ny + 112) == amber),
    );

    // 128: Win+F makes it a screen: 200 x 120 pixels scaled by k in the
    // middle under the screen's title bar.
    let k = (dw / 200).min((dh - 28) / 120).max(1);
    let (sx, sy) = ((dw - 200 * k) / 2, 28 + (dh - 28 - 120 * k) / 2);
    neo(b'f');
    let screen = |y: u64| px(dw - 80, y + 3) == title && px(sx + 2, y + sy + 2) == teal;
    ok &= check("screen", crate::thread_tests::wait_until(50, || screen(0) && px(sx + 100 * k, sy + 60 * k) == white));
    // Pulled down by its title bar, 300 pixels: the desk shows above it.
    go(dw / 2, 10, 0);
    go(dw / 2, 10, 1);
    for step in 1..=10 {
        go(dw / 2, 10 + 30 * step, 1);
    }
    go(dw / 2, 310, 0);
    let desk_above = || px(5, 100) != black && px(5, 100) != teal && px(5, 100) == px(20, 100);
    ok &= check("pulled down", crate::thread_tests::wait_until(50, || screen(300) && desk_above()));
    // Win+M: behind the desk; again: in front, at the top.
    neo(b'm');
    ok &= check("behind", crate::thread_tests::wait_until(50, || !screen(300) && !screen(0) && desk_above()));
    neo(b'm');
    ok &= check("in front", crate::thread_tests::wait_until(50, || screen(0)));
    // Win+F again: a window where it was.
    neo(b'f');
    ok &= check("window again", crate::thread_tests::wait_until(50, || px(nx + 5, ny + 5) == teal && desk_above()));

    // 129 and 130: Win+H minimizes it (it slides into the Bar), Alt+Tab
    // (the quick switch, 0x15 since step 1421 gave Win+Tab the view of all
    // windows) brings it back (it slides out), Win+W closes it.
    neo(b'h');
    ok &= check("minimized", crate::thread_tests::wait_until(50, || px(nx + 5, ny + 5) != teal));
    neo(0x15);
    ok &= check("back", crate::thread_tests::wait_until(50, || px(nx + 5, ny + 5) == teal));
    neo(b'w');
    let code = process::wait(id);
    ok &= check("closed", code == 0);
    let passed = crate::input::DESK_KEYS.load(Ordering::Relaxed) - keys;
    ok &= check("keys", passed == 7);
    // 768: Win+Shift+L locks the desk; while locked the keys are the
    // lock's, a wrong PIN leaves it locked, the right one opens it.
    let sum = crate::lock::sum(b"2468");
    let hex: alloc::string::String = sum.iter().map(|b| alloc::format!("{:02x}", b)).collect();
    crate::lock::run(&alloc::format!("pin {}", hex));
    let opened = crate::lock::OPENED.load(Ordering::Relaxed);
    crate::input::push_key(b'L', 8 | 1);
    sched::sleep(5);
    ok &= check("locked", crate::lock::locked());
    for &k in b"1111\r" {
        crate::input::push_key(k, 0);
    }
    ok &= check("wrong PIN", crate::lock::locked());
    for &k in b"2468\r" {
        crate::input::push_key(k, 0);
    }
    ok &= check("unlocked", !crate::lock::locked() && crate::lock::OPENED.load(Ordering::Relaxed) == opened + 1);
    crate::lock::run("pin off");
    sched::sleep(5);
    let st = stop(service, false);
    // Without its own picture, every one of the ten moves would have made
    // the window again; with it, only what the program drew (eleven
    // times at most) and the Welcome window count.
    ok &= check("pictures", st.moves >= 5 && st.pictures <= 13);
    ok &= crate::thread_tests::wait_until(100, || sched::thread_count() == threads);
    let heap_frames = (mem::heap::stats().mapped - heap) as u64 / mem::PAGE_SIZE;
    let leaked = free as i64 - mem::frame::free_frames() as i64 - heap_frames as i64;
    ok &= check("leak", leaked == 0);
    (
        ok,
        alloc::format!(
            "dragged in {} moves with {} window pictures made, screen at {}x, pulled down, behind and in front, slid into the Bar and out, {} desk keys, {} frames leaked{}{}",
            st.moves,
            st.pictures,
            k,
            passed,
            leaked,
            if said.is_empty() { "" } else { "; FAILED: " },
            said.join(", ")
        ),
    )
}

/// Starts the terminal (bin/terminal): what programs print is copied to
/// it, and what is typed in its window goes to the console. Needs the
/// display service to be running; ends when it stops.
pub fn start_terminal() -> Option<u64> {
    use process::{Cap, RIGHT_RECV};
    let file = crate::bootfs::image()?.find("bin/terminal")?;
    let text = ipc::Port::new(256);
    crate::console::set_tee(Some(text.clone()));
    // The boot volume is for its font (step 1684).
    let caps = alloc::vec![Cap::new(text, RIGHT_RECV), Cap::Typing, Cap::Dir(process::Volume::Boot)];
    let id = process::spawn_elf("terminal", file, caps, true).ok();
    if id.is_none() {
        crate::console::set_tee(None);
    }
    id
}

/// The terminal shows console text in its window, and what is typed while
/// its window has the focus reaches the console input.
pub fn terminal_test() -> (bool, String) {
    let Some(fb) = find() else {
        return (true, String::from("skipped: no screen"));
    };
    if crate::bootfs::image().and_then(|fs| fs.find("bin/terminal")).is_none() {
        return (true, String::from("skipped: no boot image"));
    }
    let threads = sched::thread_count();
    let free = mem::frame::free_frames();
    let heap = mem::heap::stats().mapped;
    let Some(service) = start() else {
        return (false, String::from("display service refused"));
    };
    let Some(id) = start_terminal() else {
        stop(service, false);
        return (false, String::from("terminal refused"));
    };
    let px = |x: u64, y: u64| pixel(view(fb), x, y);
    // The 640 x 400 window fits above the Bar: its text starts at (151, 150).
    let (ox, oy) = (151, 150);
    let page = || crate::thread_tests::wait_until(200, || px(ox + 300, oy + 200) == 0xFFFFFF);
    let mut ok = page();
    // The terminal opens its window and takes the keyboard first: until
    // then a key would go straight to the console and prove nothing (a
    // slow start of the terminal failed this test, 3.12.2026).
    ok &= crate::thread_tests::wait_until(200, crate::input::has_focus);
    // What a program prints shows on the first line (ink pixels).
    let line = b"Neo DOS test\n";
    crate::console::tee(line);
    let ink = || (0..16).any(|y| (0..96).any(|x| px(ox + x, oy + y) == 0x1B2125));
    let shown = crate::thread_tests::wait_until(100, ink);
    ok &= shown;
    // A key typed in its window reaches the console.
    let mut stale = [0u8; 64];
    while crate::input::take(&mut stale) > 0 {}
    crate::input::push(b'z');
    let mut got = [0u8; 4];
    let mut n = 0;
    for _ in 0..100 {
        n += crate::input::take(&mut got[n..]);
        if n > 0 {
            break;
        }
        sched::sleep(1);
    }
    let typed = n == 1 && got[0] == b'z';
    ok &= typed;
    stop(service, false);
    let bytes = process::wait(id);
    ok &= bytes == line.len() as i64;
    ok &= crate::thread_tests::wait_until(100, || sched::thread_count() == threads);
    let heap_frames = (mem::heap::stats().mapped - heap) as u64 / mem::PAGE_SIZE;
    let leaked = free as i64 - mem::frame::free_frames() as i64 - heap_frames as i64;
    ok &= leaked == 0;
    (
        ok,
        alloc::format!(
            "text {} in its window, a key typed there {} the console, it showed {} bytes, {} frames leaked",
            if shown { "shown" } else { "NOT shown" },
            if typed { "reached" } else { "did NOT reach" },
            bytes,
            leaked
        ),
    )
}
