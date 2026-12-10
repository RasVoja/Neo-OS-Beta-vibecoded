//! The PCI bus of a PC: finds every function, on every bus, through the
//! bridges the firmware has set up.
//!
//! In QEMU every device sits on bus 0, but a real PC puts most of them
//! behind PCI Express root ports and bridges: the USB controller of a
//! typical AMD board is on bus 3 or higher. So the drivers no longer look
//! at bus 0 only; they ask this module, which walks the tree once at boot
//! through the legacy configuration ports (0xCF8/0xCFC).
//!
//! It also makes a device's registers reachable: the kernel identity maps
//! memory up to 4 GiB or the end of RAM, but UEFI firmware often puts
//! 64-bit BARs far above that, so `map` maps those into a window in the
//! kernel half, uncached.

use crate::arch::{pci_read32, pci_write32};
use crate::sync::SpinLock;
use alloc::vec::Vec;

/// One PCI function.
#[derive(Clone, Copy, Debug)]
pub struct Function {
    pub bus: u8,
    pub dev: u8,
    pub func: u8,
    /// Device id in the high half, vendor id in the low half.
    pub id: u32,
    /// Class, subclass and programming interface (0x0C0330 for xHCI).
    pub class: u32,
}

/// A memory BAR: where it is and how big.
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub addr: u64,
    pub size: u64,
}

const CLASS_BRIDGE: u32 = 0x0604;
const CAP_MSI: u8 = 0x05;
const CAP_MSIX: u8 = 0x11;

/// How a device's interrupts reach the CPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Msi,
    MsiX,
}

impl Function {
    pub fn read(&self, offset: u8) -> u32 {
        pci_read32(self.bus, self.dev, self.func, offset)
    }

    pub fn write(&self, offset: u8, val: u32) {
        pci_write32(self.bus, self.dev, self.func, offset, val)
    }

    /// Sets bits in the command register: 1 I/O, 2 memory, 4 bus master.
    pub fn enable(&self, bits: u32) {
        let cmd = self.read(0x04) & 0xFFFF;
        self.write(0x04, cmd | bits);
    }

    /// Where capability `id` starts in configuration space, if the
    /// function has it.
    pub fn capability(&self, id: u8) -> Option<u8> {
        if self.read(0x04) >> 16 & 0x10 == 0 {
            return None; // no capability list
        }
        let mut at = (self.read(0x34) & 0xFC) as u8;
        // A broken list could loop; there is room for 48 at most.
        for _ in 0..48 {
            if at < 0x40 {
                return None;
            }
            let v = self.read(at);
            if v as u8 == id {
                return Some(at);
            }
            at = (v >> 8) as u8 & 0xFC;
        }
        None
    }

    /// Sends the function's interrupts as one message: a write of `data`
    /// to `addr` (on a PC, a vector to a local APIC). MSI is used if the
    /// function has it, else entry 0 of its MSI-X table; `bar_base` maps a
    /// BAR for the table. The old interrupt pin is switched off. Returns
    /// which way, or `None` when the function can do neither.
    pub fn enable_msi(&self, addr: u64, data: u32, bar_base: impl Fn(u8) -> Option<usize>) -> Option<Signal> {
        if let Some(c) = self.capability(CAP_MSI) {
            let head = self.read(c);
            let control = head >> 16;
            let wide = control & 0x80 != 0;
            self.write(c + 4, addr as u32);
            if wide {
                self.write(c + 8, (addr >> 32) as u32);
                self.write(c + 12, data & 0xFFFF);
            } else {
                self.write(c + 8, data & 0xFFFF);
            }
            // One message (multiple message enable 0), enabled.
            self.write(c, ((control & !0x70) | 1) << 16 | (head & 0xFFFF));
            self.enable(1 << 10); // interrupt pin off
            return Some(Signal::Msi);
        }
        let c = self.capability(CAP_MSIX)?;
        let table = self.read(c + 4);
        let base = bar_base((table & 7) as u8)?;
        let entry = base + (table & !7) as usize;
        unsafe {
            let e = entry as *mut u32;
            e.write_volatile(addr as u32);
            e.add(1).write_volatile((addr >> 32) as u32);
            e.add(2).write_volatile(data);
            e.add(3).write_volatile(0); // not masked
        }
        let head = self.read(c);
        // Enabled (bit 15), the whole function not masked (bit 14).
        let control = ((head >> 16) & !(1 << 14)) | 1 << 15;
        self.write(c, control << 16 | (head & 0xFFFF));
        self.enable(1 << 10);
        Some(Signal::MsiX)
    }

    /// The I/O port base of BAR `n`, if it is an I/O BAR.
    pub fn io_bar(&self, n: u8) -> Option<u16> {
        let v = self.read(0x10 + 4 * n);
        (v & 1 == 1).then_some((v & 0xFFFC) as u16)
    }

    /// Memory BAR `n` (32 or 64 bits), with its size. Decoding is off for
    /// the moment it takes to size it.
    pub fn mem_bar(&self, n: u8) -> Option<Bar> {
        let off = 0x10 + 4 * n;
        let lo = self.read(off);
        if lo & 1 != 0 {
            return None;
        }
        let wide = lo & 0x6 == 0x4;
        let hi = if wide { self.read(off + 4) } else { 0 };
        let cmd = self.read(0x04) & 0xFFFF;
        self.write(0x04, cmd & !0x3);
        self.write(off, 0xFFFF_FFFF);
        let mut mask = (self.read(off) & !0xF) as u64;
        self.write(off, lo);
        if wide {
            self.write(off + 4, 0xFFFF_FFFF);
            mask |= (self.read(off + 4) as u64) << 32;
            self.write(off + 4, hi);
        } else {
            mask |= 0xFFFF_FFFF_0000_0000;
        }
        self.write(0x04, cmd);
        let addr = (hi as u64) << 32 | (lo & !0xF) as u64;
        let size = (!mask).wrapping_add(1);
        (addr != 0 && size != 0).then_some(Bar { addr, size })
    }
}

static FUNCTIONS: SpinLock<Vec<Function>> = SpinLock::new(Vec::new());

fn scan_bus(bus: u8, out: &mut Vec<Function>, seen: &mut [bool; 256]) {
    if seen[bus as usize] {
        return;
    }
    seen[bus as usize] = true;
    for dev in 0..32u8 {
        if pci_read32(bus, dev, 0, 0) & 0xFFFF == 0xFFFF {
            continue;
        }
        let multi = pci_read32(bus, dev, 0, 0x0C) >> 16 & 0x80 != 0;
        for func in 0..if multi { 8 } else { 1 } {
            let id = pci_read32(bus, dev, func, 0);
            if id & 0xFFFF == 0xFFFF {
                continue;
            }
            let class = pci_read32(bus, dev, func, 0x08) >> 8;
            out.push(Function { bus, dev, func, id, class });
            if class >> 8 == CLASS_BRIDGE {
                let secondary = (pci_read32(bus, dev, func, 0x18) >> 8) as u8;
                if secondary != 0 {
                    scan_bus(secondary, out, seen);
                }
            }
        }
    }
}

/// Walks the buses once; returns (functions, buses).
pub fn init() -> (usize, usize) {
    let mut out = Vec::new();
    let mut seen = [false; 256];
    scan_bus(0, &mut out, &mut seen);
    // A multi-function host bridge at 0:0 means one root bus per function.
    if pci_read32(0, 0, 0, 0x0C) >> 16 & 0x80 != 0 {
        for func in 1..8u8 {
            if pci_read32(0, 0, func, 0) & 0xFFFF != 0xFFFF {
                scan_bus(func, &mut out, &mut seen);
            }
        }
    }
    // Big AMD boards (Threadripper, EPYC) have more root buses that no bridge
    // on bus 0 leads to (their USB ports are on some of them): look at every
    // bus number that is left.
    for bus in 1..=255u8 {
        scan_bus(bus, &mut out, &mut seen);
    }
    out.sort_by_key(|f| (f.bus, f.dev, f.func));
    let buses = out.iter().map(|f| f.bus).collect::<alloc::collections::BTreeSet<_>>().len();
    let n = out.len();
    *FUNCTIONS.lock() = out;
    (n, buses)
}

/// Before the warm restart (kexec): every device that can write to memory
/// on its own (bus master) is told to stop, so nothing writes into the
/// memory the next kernel hands out before its drivers reset the devices.
/// Bridges keep forwarding (the next kernel's devices behind them need
/// it) and the graphics card keeps showing the screen. Never waits for a
/// lock: None when the list is busy. Returns how many were stopped.
pub fn stop_dma() -> Option<usize> {
    let list = FUNCTIONS.try_lock()?;
    let mut stopped = 0;
    for f in list.iter() {
        let class = f.class >> 8;
        if class >> 8 == 0x06 || class >> 8 == 0x03 {
            continue;
        }
        let cmd = f.read(0x04) & 0xFFFF;
        if cmd & 0x4 != 0 {
            f.write(0x04, cmd & !0x4);
            stopped += 1;
        }
    }
    Some(stopped)
}

/// The graphics card the PCI bus shows (step 442): its vendor:device id
/// and its largest memory BAR, the part of its memory (VRAM) the
/// processor can reach. Found once at boot, before the desk draws, as
/// sizing a BAR switches its decoding off for a moment.
static VIDEO: SpinLock<Option<(u32, u64)>> = SpinLock::new(None);
/// The graphics card itself and its memory BARs (step 333, Neo RTG's
/// card board): found at the same time, so they are never sized again
/// while the desk draws.
static VIDEO_CARD: SpinLock<Option<(Function, [Option<Bar>; 6])>> = SpinLock::new(None);

/// The graphics card and its BARs, as found at boot.
pub fn video_card() -> Option<(Function, [Option<Bar>; 6])> {
    *VIDEO_CARD.lock()
}

/// Notes the first display controller (class 0x03) and its largest BAR.
pub fn note_video() {
    let Some(f) = find(|f| f.class >> 16 == 0x03) else { return };
    let mut largest = 0;
    let mut bars = [None; 6];
    let mut n = 0;
    while n < 6 {
        let wide = f.read(0x10 + 4 * n) & 0x7 == 0x4;
        if let Some(bar) = f.mem_bar(n) {
            largest = largest.max(bar.size);
            bars[n as usize] = Some(bar);
        }
        n += if wide { 2 } else { 1 };
    }
    *VIDEO.lock() = Some((f.id, largest));
    *VIDEO_CARD.lock() = Some((f, bars));
}

/// For AVAIL and MEM (kernel call 28, `which` 7): one line of words,
/// `id=8086:e20b aperture=<bytes> screen=<bytes> mode=<w>x<h>`; with no
/// graphics card on the bus only the screen.
pub fn video_text() -> alloc::string::String {
    let (w, h, pitch) = crate::display::mode();
    let screen = h * pitch;
    match *VIDEO.lock() {
        Some((id, aperture)) => alloc::format!(
            "id={:04x}:{:04x} aperture={} screen={} mode={}x{}\n",
            id & 0xFFFF,
            id >> 16,
            aperture,
            screen,
            w,
            h
        ),
        None => alloc::format!("aperture=0 screen={} mode={}x{}\n", screen, w, h),
    }
}

/// The first function `wanted` accepts.
pub fn find(wanted: impl Fn(&Function) -> bool) -> Option<Function> {
    FUNCTIONS.lock().iter().find(|f| wanted(f)).copied()
}

/// Every function `wanted` accepts, in bus order.
pub fn find_all(wanted: impl Fn(&Function) -> bool) -> alloc::vec::Vec<Function> {
    FUNCTIONS.lock().iter().filter(|f| wanted(f)).copied().collect()
}

/// Makes a memory BAR reachable by the kernel; returns the address the
/// kernel reads its registers at.
pub fn map(bar: Bar) -> Result<usize, &'static str> {
    crate::arch::paging::map_device(bar.addr, bar.size).map(|a| a as usize)
}

/// A short name for a class (class and subclass).
fn class_name(class: u32) -> &'static str {
    match class >> 8 {
        0x0100 => "SCSI storage",
        0x0101 => "IDE storage",
        0x0106 => "SATA storage",
        0x0108 => "NVMe storage",
        0x0200 => "Ethernet",
        0x0280 => "Wi-Fi or other network",
        0x0300 => "VGA display",
        0x0302 => "3D display",
        0x0380 => "display",
        0x0401 => "audio",
        0x0403 => "HD audio",
        0x0600 => "host bridge",
        0x0601 => "ISA bridge",
        0x0604 => "PCI bridge",
        0x0680 => "bridge",
        0x0C03 => match class & 0xFF {
            0x00 => "USB 1 (UHCI)",
            0x10 => "USB 1 (OHCI)",
            0x20 => "USB 2 (EHCI)",
            0x30 => "USB 3 (xHCI)",
            0x40 => "USB 4",
            _ => "USB",
        },
        0x0C05 => "SMBus",
        _ => match class >> 16 {
            0x01 => "storage",
            0x02 => "network",
            0x03 => "display",
            0x04 => "multimedia",
            0x05 => "memory",
            0x06 => "bridge",
            0x07 => "communication",
            0x08 => "system",
            0x0C => "serial bus",
            0x0D => "wireless",
            0x10 => "encryption",
            0x11 => "signal processing",
            0x13 => "non-essential",
            _ => "other",
        },
    }
}

/// Names of devices the project knows by vendor and device id, for the
/// listing and the boot log (test machines send these in their reports).
pub fn device_name(vendor: u32, device: u32) -> Option<&'static str> {
    Some(match (vendor, device) {
        (0x1022, 0x1480) => "AMD Starship/Matisse root complex (Zen 2: Threadripper 3000 and PRO 3000WX, Ryzen 3000, TRX40 or WRX80 or X570 boards)",
        (0x1022, 0x1481) => "AMD IOMMU",
        (0x1022, 0x1482) => "AMD host bridge",
        (0x1022, 0x1483) | (0x1022, 0x1484) => "AMD PCIe bridge",
        (0x8086, 0xE20B) => "Intel Arc B580 Graphics (Battlemage, BMG-G21, 12 GB)",
        (0x8086, 0xE20C) => "Intel Arc B570 Graphics (Battlemage, BMG-G21, 10 GB)",
        (0x8086, 0xE2F0) | (0x8086, 0xE2FF) => "Intel Arc PCIe bridge",
        _ => return None,
    })
}

/// Lines for the boot log about machines the project has a name for: the
/// AMD Zen 2 platform and Intel Arc cards. None on other machines.
pub fn known_platform() -> alloc::vec::Vec<alloc::string::String> {
    use alloc::format;
    let mut out = alloc::vec::Vec::new();
    let functions = FUNCTIONS.lock();
    if functions.iter().any(|f| f.id == 0x1480_1022) {
        out.push(format!("Platform: {}", device_name(0x1022, 0x1480).unwrap_or("AMD")));
    }
    for f in functions.iter().filter(|f| f.id & 0xFFFF == 0x8086 && f.class >> 16 == 0x03) {
        if let Some(name) = device_name(0x8086, f.id >> 16) {
            out.push(format!(
                "Graphics: {} at {:02x}:{:02x}.{}; no native driver yet, the screen is the boot loader's",
                name, f.bus, f.dev, f.func
            ));
        }
    }
    out
}

/// Every function, one a line: place, vendor:device, class and its name.
pub fn listing() -> alloc::string::String {
    use core::fmt::Write;
    let mut s = alloc::string::String::new();
    for f in FUNCTIONS.lock().iter() {
        let _ = writeln!(
            s,
            "{:02x}:{:02x}.{}  {:04x}:{:04x}  {:06x}  {}",
            f.bus,
            f.dev,
            f.func,
            f.id & 0xFFFF,
            f.id >> 16,
            f.class,
            class_name(f.class)
        );
        if let Some(name) = device_name(f.id & 0xFFFF, f.id >> 16) {
            s.pop();
            let _ = writeln!(s, " ({})", name);
        }
    }
    s
}
