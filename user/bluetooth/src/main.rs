//! The Bluetooth service, step 627.
//!
//! Handle 0 is the radio: the adapter's packets through the kernel's pipe
//! (`usbblue.rs`), and keys and movement of the devices that are paired.
//! Handle 1 is DH0:, where the paired devices are kept with their keys
//! (`bluetooth/paired.txt`) and an adapter's firmware may lie
//! (`devs/firmware/`), and where files that come are put
//! (`Documents/Received/`); handle 2 is BOOT:. It has nothing else: no screen,
//! no network, no other files' handles.
//!
//! `BLUETOOTH` in Neo DOS (and its window, and the Quick panel) sends it
//! words and reads its state, a few lines of text.

#![no_std]
#![no_main]

use core::fmt::Write;
use neo_bluetooth::hid::Input;
use neo_bluetooth::host::{Air, Host, Phase};
use neo_bluetooth::intel::{File, Loader, State};
use neo_rt::Handle;

const RADIO: Handle = 0;
const DISK: Handle = 1;
const BOOT: Handle = 2;
const HW_BLUETOOTH: u64 = neo_rt::HW_BLUETOOTH;
const PAIRED: &str = "bluetooth/paired.txt";

static mut HOST: Host = Host::new();
static mut LOADER: Loader = Loader::new();
/// For files and long texts; one use at a time.
static mut TEXT: [u8; 24 * 1024] = [0; 24 * 1024];

struct Radio {
    save: bool,
    x: u64,
    coming: Option<Coming>,
    /// One of ours on its way, and its path.
    going: Option<Handle>,
    path: [u8; 200],
    path_n: usize,
}

/// A file on its way in: its path and its bytes, one after the other, in
/// memory of its own until it is whole.
struct Coming {
    share: Handle,
    b: &'static mut [u8],
    path: usize,
    n: usize,
}

/// Where files that come are kept.
const RECEIVED: &str = "Documents/Received/";
/// Files to send that were not on DH0: wait here; they go when sent.
const OUTGOING: &str = "bluetooth/out/";
/// The longest file DH0: takes, with its path.
const LONGEST: usize = 16 * 1024 * 1024 - 8192;
/// When they do not say how long the file is.
const UNKNOWN: usize = 4 * 1024 * 1024;

fn call(b: &mut [u8]) -> usize {
    neo_rt::hardware(RADIO, HW_BLUETOOTH, b).unwrap_or(0)
}

/// A letter, a length, the bytes.
fn send(letter: u8, p: &[u8]) {
    let mut b = [0u8; 1100];
    let n = p.len().min(b.len() - 3);
    b[0] = letter;
    b[1..3].copy_from_slice(&(n as u16).to_le_bytes());
    b[3..3 + n].copy_from_slice(&p[..n]);
    call(&mut b[..3 + n]);
}

/// The processor's own random numbers (every AMD Zen and Intel since 2012).
#[cfg(target_arch = "x86_64")]
fn hardware_random() -> Option<u64> {
    let features = core::arch::x86_64::__cpuid(1);
    if features.ecx & 1 << 30 == 0 {
        return None;
    }
    for _ in 0..10 {
        let (x, ok): (u64, u8);
        // Safe: the processor has the instruction, it touches no memory.
        unsafe { core::arch::asm!("rdrand {}", "setc {}", out(reg) x, out(reg_byte) ok) };
        if ok == 1 {
            return Some(x);
        }
    }
    None
}

#[cfg(not(target_arch = "x86_64"))]
fn hardware_random() -> Option<u64> {
    None
}

/// The processor's cycle counter.
fn fine_clock() -> u64 {
    #[cfg(target_arch = "x86_64")]
    // Safe: every x86_64 has it and lets programs read it.
    return unsafe { core::arch::x86_64::_rdtsc() };
    #[cfg(not(target_arch = "x86_64"))]
    neo_rt::clock()
}

impl Air for Radio {
    fn command(&mut self, p: &[u8]) {
        send(b'c', p);
    }

    fn data(&mut self, p: &[u8]) {
        send(b'd', p);
    }

    fn random(&mut self, out: &mut [u8]) {
        for c in out.chunks_mut(8) {
            let r = hardware_random().unwrap_or_else(|| {
                // An old processor: the clock's lowest digits, stirred.
                for _ in 0..64 {
                    self.x = (self.x ^ fine_clock()).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23);
                }
                self.x
            });
            c.copy_from_slice(&r.to_le_bytes()[..c.len()]);
        }
    }

    fn input(&mut self, i: Input) {
        match i {
            Input::Key { code, down } => {
                let c = code.to_le_bytes();
                call(&mut [b'k', c[0], c[1], down as u8, 0]);
            }
            Input::Mouse { x, y, buttons, wheel } => {
                let two = |v: i32| (v.clamp(-30000, 30000) as i16).to_le_bytes();
                let (x, y, b, w) = (two(x), two(y), buttons.to_le_bytes(), two(wheel));
                call(&mut [b'm', x[0], x[1], y[0], y[1], b[0], b[1], w[0], w[1]]);
            }
            Input::Media { usage, down } => {
                if down {
                    let c = usage.to_le_bytes();
                    call(&mut [b'u', c[0], c[1]]);
                }
            }
            // Game pads: see docs/BLUETOOTH.md.
            Input::Pad { .. } => {}
        }
    }

    fn save(&mut self) {
        self.save = true;
    }

    fn file_new(&mut self, name: &str, size: u32) -> bool {
        self.file_end(false);
        let size = if size == 0 { UNKNOWN } else { size as usize };
        if size > LONGEST {
            return false;
        }
        // A name that is there gets a number: `a.jpg`, `a-2.jpg`.
        let (stem, end) = name.rfind('.').filter(|&k| k > 0).map_or((name, ""), |k| name.split_at(k));
        let mut b = [0u8; 200];
        let mut path = Text { b: &mut b, n: 0 };
        for k in 1..1000 {
            path.n = 0;
            let _ = match k {
                1 => write!(path, "{}{}", RECEIVED, name),
                _ => write!(path, "{}{}-{}{}", RECEIVED, stem, k, end),
            };
            match core::str::from_utf8(&path.b[..path.n]).map(|p| neo_rt::open(DISK, p)) {
                Ok(Ok(h)) => {
                    let _ = neo_rt::close(h);
                }
                _ => break,
            }
        }
        let path = &path.b[..path.n];
        let all = path.len() + size;
        let Ok(share) = neo_rt::share(all.div_ceil(4096) as u64) else { return false };
        let Ok(at) = neo_rt::map_device(share) else {
            let _ = neo_rt::close(share);
            return false;
        };
        // Safe: ours alone, until `file_end` gives it back.
        let b = unsafe { core::slice::from_raw_parts_mut(at, all) };
        b[..path.len()].copy_from_slice(path);
        self.coming = Some(Coming { share, b, path: path.len(), n: path.len() });
        true
    }

    fn file_write(&mut self, d: &[u8]) -> bool {
        let Some(c) = self.coming.as_mut() else { return false };
        let Some(to) = c.b.get_mut(c.n..c.n + d.len()) else { return false };
        to.copy_from_slice(d);
        c.n += d.len();
        true
    }

    fn file_end(&mut self, whole: bool) -> bool {
        if let Some(h) = self.going.take() {
            let _ = neo_rt::close(h);
            if let Ok(p) = core::str::from_utf8(&self.path[..self.path_n]) {
                if p.starts_with(OUTGOING) {
                    let _ = neo_rt::remove(DISK, p);
                }
            }
        }
        let Some(c) = self.coming.take() else { return false };
        let kept = whole && neo_rt::put(DISK, &c.b[..c.n], c.path).is_ok();
        let _ = neo_rt::unmap(c.b.as_ptr());
        let _ = neo_rt::close(c.share);
        kept
    }

    fn file_open(&mut self, path: &str) -> Option<u32> {
        self.file_end(false);
        let to = self.path.get_mut(..path.len())?;
        to.copy_from_slice(path.as_bytes());
        self.path_n = path.len();
        let h = neo_rt::open(DISK, path).ok()?;
        self.going = Some(h);
        neo_rt::file_size(h).ok().and_then(|n| u32::try_from(n).ok())
    }

    fn file_part(&mut self, at: u32, out: &mut [u8]) -> usize {
        self.going.map_or(0, |h| neo_rt::read(h, out, at as u64).unwrap_or(0))
    }

    fn headphones(&mut self, rate: u32) {
        let r = (rate as u16).to_le_bytes();
        call(&mut [b'h', r[0], r[1]]);
    }

    fn waits(&mut self) -> bool {
        call(&mut [b'w']) == 1
    }

    fn sound(&mut self, out: &mut [i16]) -> bool {
        let mut b = [0u8; 1024];
        let n = (out.len() / 2).min(256);
        b[0] = b'p';
        b[1..3].copy_from_slice(&(n as u16).to_le_bytes());
        let got = call(&mut b[..(4 * n).max(3)]);
        for (o, v) in out.iter_mut().zip(b[..got.min(4 * n)].chunks_exact(2)) {
            *o = i16::from_le_bytes([v[0], v[1]]);
        }
        got > 0
    }
}

struct Text<'a> {
    b: &'a mut [u8],
    n: usize,
}

impl Write for Text<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.b.get_mut(self.n..self.n + s.len()).ok_or(core::fmt::Error)?.copy_from_slice(s.as_bytes());
        self.n += s.len();
        Ok(())
    }
}

struct Firmware(Handle);

impl File for Firmware {
    fn read(&mut self, at: usize, out: &mut [u8]) -> usize {
        neo_rt::read(self.0, out, at as u64).unwrap_or(0)
    }
}

fn firmware(name: &str) -> Option<(Firmware, usize)> {
    for (dir, folder) in [(DISK, "devs/firmware/"), (DISK, ""), (BOOT, "devs/firmware/")] {
        let mut b = [0u8; 64];
        let mut path = Text { b: &mut b, n: 0 };
        let _ = write!(path, "{}{}", folder, name);
        let n = path.n;
        let h = core::str::from_utf8(&b[..n]).ok().and_then(|p| neo_rt::open(dir, p).ok());
        if let Some(h) = h {
            if let Ok(size) = neo_rt::file_size(h) {
                return Some((Firmware(h), size as usize));
            }
            let _ = neo_rt::close(h);
        }
    }
    None
}

/// Did the person switch Bluetooth off last time? The file's first line.
fn host_off(text: &[u8]) -> bool {
    text.starts_with(b"# off")
}

/// Starts the adapter; Intel's gets its own program first.
fn begin(intel: bool, now: u64, loader: &mut Loader, host: &mut Host, air: &mut Radio) {
    call(&mut [b'b', intel as u8]);
    if intel {
        loader.start(now, air);
    } else {
        loader.state = State::Failed;
        host.start(air);
    }
}

neo_rt::version!("bluetooth 0.1 (31.12.2026)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    // Safe: this program has one thread, and nothing else uses them.
    let (host, loader, text) = unsafe {
        (
            &mut *core::ptr::addr_of_mut!(HOST),
            &mut *core::ptr::addr_of_mut!(LOADER),
            &mut *core::ptr::addr_of_mut!(TEXT),
        )
    };
    let mut air = Radio { save: false, x: fine_clock(), coming: None, going: None, path: [0; 200], path_n: 0 };
    if let Ok(h) = neo_rt::open(DISK, PAIRED) {
        let n = neo_rt::read(h, text, 0).unwrap_or(0);
        let _ = neo_rt::close(h);
        host.remember(core::str::from_utf8(&text[..n]).unwrap_or(""));
    }
    let (mut off, mut intel) = (host_off(text), false);
    let mut file: Option<Firmware> = None;
    let (mut told, mut told_loader) = (u32::MAX, (State::Failed, usize::MAX));
    let mut b = [0u8; 4200];
    loop {
        // The next packet, or a fifth of a second; while headphones play,
        // their next frames are due every tick.
        b[..3].copy_from_slice(&[b'r', if host.playing() || host.sending() { 1 } else { 20 }, 0]);
        let n = call(&mut b);
        let now = neo_rt::stats().map_or(0, |s| s.ticks * 1000 / s.hz.max(1));
        let was = loader.state;
        match b[..n].split_first() {
            Some((b'n', v)) => {
                intel = v.starts_with(&[0x80, 0x87]);
                if off {
                    host.stay_off();
                } else {
                    begin(intel, now, loader, host, &mut air);
                }
            }
            Some((b'g', _)) => {
                loader.state = State::Failed;
                host.gone(&mut air);
            }
            Some((b'e', e)) if loader.loading() => {
                loader.event(e, file.as_mut().map(|f| f as &mut dyn File), &mut air);
            }
            Some((b'e', e)) => host.event(e, &mut air),
            Some((b'd', d)) => host.data(d, &mut air),
            Some((b'a', w)) => {
                let w = core::str::from_utf8(w).unwrap_or("").trim();
                if w == "on" || w == "off" {
                    (off, air.save) = (w == "off", true);
                }
                if w == "firmware" || w == "on" && host.phase != Phase::Ready {
                    begin(intel, now, loader, host, &mut air);
                } else if w == "off" {
                    loader.state = State::Failed;
                    host.ask(w, &mut air);
                    host.stay_off();
                } else {
                    host.ask(w, &mut air);
                }
            }
            _ => {}
        }
        loader.tick(now, &mut air);
        if loader.state == State::Needs && was != State::Needs {
            if let Some((mut f, size)) = firmware(loader.name()) {
                loader.load(size, &mut f, &mut air);
                file = Some(f);
            }
        }
        if !loader.loading() {
            if let Some(f) = file.take() {
                let _ = neo_rt::close(f.0);
            }
            if was != loader.state && loader.state == State::Runs {
                // From now on events have a way of their own.
                call(&mut [b'b', 0]);
                host.start(&mut air);
            }
        }
        host.tick(now, &mut air);
        if core::mem::take(&mut air.save) {
            text[..PAIRED.len()].copy_from_slice(PAIRED.as_bytes());
            let mut t = Text { b: &mut text[PAIRED.len()..], n: 0 };
            let first = if off { t.write_str("# off\n") } else { Ok(()) };
            if first.and_then(|_| host.keep(&mut t)).is_ok() {
                let n = PAIRED.len() + t.n;
                let _ = neo_rt::put(DISK, &text[..n], PAIRED.len());
            }
        }
        // The state, when something in it changed.
        let part = (loader.state, loader.sent * 20 / loader.size.max(1));
        if host.news != told || part != told_loader {
            (told, told_loader) = (host.news, part);
            let mut t = Text { b: text, n: 0 };
            let _ = match loader.state {
                State::Needs => writeln!(t, "adapter needs {}", loader.name()),
                State::Sending | State::Checking | State::Restarting => {
                    writeln!(t, "adapter loading {}", loader.sent * 100 / loader.size.max(1))
                }
                State::Asking => writeln!(t, "adapter starting"),
                State::Failed if host.phase != Phase::Off && !loader.name().is_empty() => {
                    writeln!(t, "adapter refused {}", loader.name())
                }
                _ => host.tell(&mut t),
            };
            let n = t.n.min(4000);
            let mut s = [0u8; 4003];
            s[0] = b's';
            s[1..3].copy_from_slice(&(n as u16).to_le_bytes());
            s[3..3 + n].copy_from_slice(&text[..n]);
            call(&mut s[..3 + n]);
        }
    }
}
