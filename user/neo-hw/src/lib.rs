//! neo-hw.library (alias hardware.library): one live list of the
//! computer's devices (step 860, docs/WIZARDS.md).
//!
//! Every program asks the same place what the computer has: the PCI
//! devices by class (graphics, network, sound, storage, USB controllers,
//! the board), the USB devices plugged in, the sound card, the network
//! link, the disks and the temperature. A snapshot can be compared with a
//! later one, so a program sees what was plugged in or pulled out
//! (`HW WATCH`). `HWCHECK` (step 229) and the sensors (step 778) are parts
//! of it now, not lists of their own; the invisible wizard (step 856) asks
//! it what it already knows.
//!
//! Library-shaped (option C): a static crate over the kernel's hardware
//! call now, `LIBS:neo-hw.library` after Genode (the same names).
//!
//! Inspired by: expansion.library (Amiga, 1985), IOKit (Mac OS X, 2001),
//! udev (Linux, 2003).

#![no_std]

use neo_rt::Handle;

pub const NAME: &str = "neo-hw.library";
pub const ALIAS: &str = "hardware.library";
pub const VERSION: &str = "0.1";

/// What kind of device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Graphics,
    Network,
    Sound,
    Storage,
    UsbController,
    UsbDevice,
    Board,
    Other,
}

impl Class {
    /// Its name: (Serbian, English).
    pub fn names(self) -> (&'static str, &'static str) {
        match self {
            Class::Graphics => ("Grafika", "Graphics"),
            Class::Network => ("Mreža", "Network"),
            Class::Sound => ("Zvuk", "Sound"),
            Class::Storage => ("Diskovi", "Storage"),
            Class::UsbController => ("USB kontroleri", "USB controllers"),
            Class::UsbDevice => ("USB uređaji", "USB devices"),
            Class::Board => ("Ploča", "Board"),
            Class::Other => ("Ostalo", "Other"),
        }
    }

    /// All classes, in the order a list shows them.
    pub const ALL: [Class; 8] = [
        Class::Graphics,
        Class::Network,
        Class::Sound,
        Class::Storage,
        Class::UsbController,
        Class::UsbDevice,
        Class::Board,
        Class::Other,
    ];

    /// The class from a word (`HW USB`, `HW GRAFIKA`).
    pub fn parse(word: &str) -> Option<Class> {
        let w = word.trim();
        Class::ALL.into_iter().find(|c| {
            let (sr, en) = c.names();
            sr.eq_ignore_ascii_case(w)
                || en.eq_ignore_ascii_case(w)
                || (w.eq_ignore_ascii_case("usb") && *c == Class::UsbDevice)
                || (w.eq_ignore_ascii_case("gfx") && *c == Class::Graphics)
                || (w.eq_ignore_ascii_case("net") && *c == Class::Network)
                || (w.eq_ignore_ascii_case("disk") && *c == Class::Storage)
        })
    }
}

/// The class of a PCI device from its class code (six hex digits).
pub fn pci_class(code: &str) -> Class {
    let c = code.as_bytes();
    match (c.first(), c.get(1)) {
        (Some(b'0'), Some(b'3')) => Class::Graphics,
        (Some(b'0'), Some(b'2')) => Class::Network,
        (Some(b'0'), Some(b'4')) => Class::Sound,
        (Some(b'0'), Some(b'1')) => Class::Storage,
        (Some(b'0'), Some(b'6')) => Class::Board,
        (Some(b'0'), Some(b'c')) | (Some(b'0'), Some(b'C')) if code.get(2..4) == Some("03") => Class::UsbController,
        (Some(b'0'), Some(b'c')) | (Some(b'0'), Some(b'C')) => Class::Board,
        (Some(b'0'), Some(b'8')) => Class::Board,
        _ => Class::Other,
    }
}

/// One device.
#[derive(Clone, Copy, Debug)]
pub struct Device<'a> {
    pub class: Class,
    /// Where it is: `00:02.0` or `USB port 5`.
    pub place: &'a str,
    /// Vendor and device: `8086:10d3`.
    pub id: &'a str,
    /// What it is, in the kernel's words.
    pub what: &'a str,
}

const PCI_LEN: usize = 6144;
const USB_LEN: usize = 3072;
const LINE_LEN: usize = 768;

/// What the computer has at one moment.
pub struct Snapshot {
    pci: [u8; PCI_LEN],
    usb: [u8; USB_LEN],
    sound: [u8; LINE_LEN],
    net: [u8; LINE_LEN],
    lens: [usize; 4],
}

impl Default for Snapshot {
    fn default() -> Self {
        Self::new()
    }
}

fn ask(console: Handle, which: u64, buf: &mut [u8]) -> usize {
    neo_rt::hardware(console, which, buf).map_or(0, |n| n.min(buf.len()))
}

fn text(b: &[u8]) -> &str {
    // Cut at the last whole letter.
    let mut n = b.len();
    while n > 0 && core::str::from_utf8(&b[..n]).is_err() {
        n -= 1;
    }
    core::str::from_utf8(&b[..n]).unwrap_or("")
}

impl Snapshot {
    pub const fn new() -> Snapshot {
        Snapshot { pci: [0; PCI_LEN], usb: [0; USB_LEN], sound: [0; LINE_LEN], net: [0; LINE_LEN], lens: [0; 4] }
    }

    /// Asks the kernel for everything now (`console`: the program's
    /// console handle, as for `neo_rt::hardware`).
    pub fn take(&mut self, console: Handle) {
        self.lens[0] = ask(console, neo_rt::HW_PCI, &mut self.pci);
        self.lens[1] = ask(console, neo_rt::HW_USB, &mut self.usb);
        self.lens[2] = ask(console, neo_rt::HW_SOUND, &mut self.sound);
        self.lens[3] = ask(console, neo_rt::HW_NET, &mut self.net);
    }

    fn pci_text(&self) -> &str {
        text(&self.pci[..self.lens[0]])
    }

    fn usb_text(&self) -> &str {
        text(&self.usb[..self.lens[1]])
    }

    /// Every device: the PCI ones by class, then the USB ones.
    pub fn devices(&self) -> impl Iterator<Item = Device<'_>> {
        let pci = self.pci_text().lines().filter_map(|l| {
            // "00:02.0  8086:10d3  020000  Ethernet"
            let mut w = l.split_whitespace();
            let place = w.next()?;
            let id = w.next()?;
            let code = w.next()?;
            if !place.contains(':') || code.len() != 6 {
                return None;
            }
            let what = l.split_once(code).map_or("", |(_, r)| r.trim());
            Some(Device { class: pci_class(code), place, id, what })
        });
        let usb = self.usb_text().lines().filter_map(|l| {
            // "USB port 5: 0627:0001, high speed, slot 1, keyboard (boot protocol), ..."
            let (place, rest) = l.split_once(": ")?;
            if !place.starts_with("USB port") {
                return None;
            }
            let (id, what) = rest.split_once(", ").unwrap_or((rest, ""));
            Some(Device { class: Class::UsbDevice, place, id, what })
        });
        pci.chain(usb)
    }

    /// The sound card's first line, the network's first line.
    pub fn sound_line(&self) -> &str {
        text(&self.sound[..self.lens[2]]).lines().next().unwrap_or("")
    }

    pub fn net_line(&self) -> &str {
        text(&self.net[..self.lens[3]]).lines().next().unwrap_or("")
    }

    /// What the computer already knows for the invisible wizard (step
    /// 856): `sound` the sound card, `net` the network link, `kbd` the
    /// keyboard. None when it does not know.
    pub fn known(&self, what: &str) -> Option<&str> {
        if what.eq_ignore_ascii_case("sound") {
            let l = self.sound_line();
            if l.starts_with("Sound: HD Audio controller") {
                return Some(l.trim_start_matches("Sound: ").split(" (codec mask").next().unwrap_or(l));
            }
            return None;
        }
        if what.eq_ignore_ascii_case("net") {
            let l = self.net_line();
            return (l.contains("link up")).then_some(l.split(", MAC").next().unwrap_or(l));
        }
        if what.eq_ignore_ascii_case("kbd") {
            return self
                .devices()
                .find(|d| d.class == Class::UsbDevice && d.what.contains("keyboard"))
                .map(|d| d.place);
        }
        None
    }

    /// Calls `f(plugged_in, device)` for every device in `self` that is
    /// not in `old` (true) and every one in `old` that is gone (false).
    /// Returns how many changed.
    pub fn changes(&self, old: &Snapshot, mut f: impl FnMut(bool, &Device)) -> usize {
        let mut n = 0;
        let same = |a: &Device, b: &Device| a.place == b.place && a.id == b.id;
        for d in self.devices() {
            if !old.devices().any(|o| same(&o, &d)) {
                f(true, &d);
                n += 1;
            }
        }
        for o in old.devices() {
            if !self.devices().any(|d| same(&o, &d)) {
                f(false, &o);
                n += 1;
            }
        }
        n
    }
}

/// The temperature text (the sensors of step 778, part of neo-hw now).
pub fn sensors(console: Handle, buf: &mut [u8]) -> &str {
    let n = ask(console, neo_rt::HW_SENSORS, buf);
    text(&buf[..n])
}
