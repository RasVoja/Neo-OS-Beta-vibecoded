//! The sensor service, first slice (step 208): the processor's temperature
//! read where the kernel can do it safely without ACPI's AML, with its
//! limit and the last hour, for `SENSORS` in Neo DOS and the number next
//! to the clock on the Bar (step 209).
//!
//! - AMD Zen (family 17h and 19h, the owner's Threadripper PRO 3945WX):
//!   Tctl from the System Management Network through the host bridge's
//!   index and data registers (PCI 0:0.0, 0x60 and 0x64), and each CCD's
//!   own sensor where the model has them, as Linux's k10temp reads them.
//! - Intel (Core 2 and later): the digital thermal sensor of the package
//!   (IA32_PACKAGE_THERM_STATUS) or of this core (IA32_THERM_STATUS),
//!   below TjMax (MSR_TEMPERATURE_TARGET), as Linux's coretemp reads them.
//! - Everything else (QEMU, ARM boards, ACPI thermal zones, fans, the
//!   graphics card): later, through Genode and the Linux box's hwmon
//!   (decision 0001), not new Fortress drivers.
//!
//! Inspired by: lm-sensors and hwmon (Linux, 1998 and 2005), k10temp and
//! coretemp (Linux), the Amiga's lack of any (so Neo says it plainly).

use alloc::string::String;
use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

/// Temperatures in tenths of a degree Celsius.
#[derive(Clone, Copy)]
pub struct Reading {
    pub cpu: i32,
    /// Where it came from.
    pub source: &'static str,
    /// The limit: TjMax on Intel, 95 °C (Tctl max) on AMD Zen.
    pub crit: i32,
}

/// `neo.temptest` on the command line: a made-up sensor for the tests and
/// the screenshots (QEMU has none), 52.5 °C, with a made-up last hour.
static TEST: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub fn note_cmdline(cmdline: &str) {
    if cmdline.split(' ').any(|w| w == "neo.temptest") {
        TEST.store(true, Ordering::Relaxed);
        let mut h = HOUR.lock();
        for (i, v) in h.iter_mut().enumerate() {
            *v = (420 + (i as i32 * 37 % 23) * 10 + if (40..48).contains(&i) { 250 } else { 0 }) as i16;
        }
    }
}

/// The last hour, one sample a minute (0 = none yet), oldest first.
static HOUR: crate::sync::SpinLock<[i16; 60]> = crate::sync::SpinLock::new([0; 60]);
static LAST_SAMPLE: AtomicU64 = AtomicU64::new(u64::MAX);

#[cfg(target_arch = "x86_64")]
fn amd_smn(reg: u32) -> Option<u32> {
    let root = crate::pci::Function { bus: 0, dev: 0, func: 0, id: 0, class: 0 };
    if root.read(0) & 0xFFFF != 0x1022 {
        return None;
    }
    root.write(0x60, reg);
    Some(root.read(0x64))
}

#[cfg(target_arch = "x86_64")]
pub(crate) fn cpu_ids() -> ([u8; 12], u32, u32, u32) {
    use core::arch::x86_64::__cpuid;
    let l0 = __cpuid(0);
    let mut vendor = [0u8; 12];
    vendor[0..4].copy_from_slice(&l0.ebx.to_le_bytes());
    vendor[4..8].copy_from_slice(&l0.edx.to_le_bytes());
    vendor[8..12].copy_from_slice(&l0.ecx.to_le_bytes());
    let eax1 = if l0.eax >= 1 { __cpuid(1).eax } else { 0 };
    let base = (eax1 >> 8) & 0xF;
    let family = if base == 0xF { base + ((eax1 >> 20) & 0xFF) } else { base };
    let model = ((eax1 >> 4) & 0xF) | if base >= 6 { ((eax1 >> 16) & 0xF) << 4 } else { 0 };
    let leaf6 = if l0.eax >= 6 { __cpuid(6).eax } else { 0 };
    (vendor, family, model, leaf6)
}

/// The CCD sensors' place for this AMD model, as k10temp knows it.
#[cfg(target_arch = "x86_64")]
fn ccd_offset(family: u32, model: u32) -> Option<u32> {
    match (family, model) {
        (0x17, 0x01 | 0x08 | 0x11 | 0x18) => Some(0x154),
        (0x17, 0x31 | 0x60..=0x6F | 0x71 | 0xA0..=0xAF) => Some(0x154),
        (0x19, 0x00..=0x0F | 0x20..=0x2F) => Some(0x154),
        (0x19, 0x10..=0x1F | 0x60..=0x7F | 0xA0..=0xAF) => Some(0x300),
        _ => None,
    }
}

/// Reads the processor's temperature, if this kernel can here.
pub fn read() -> Option<Reading> {
    if TEST.load(Ordering::Relaxed) {
        return Some(Reading { cpu: 525, source: "made up for the test (neo.temptest)", crit: 950 });
    }
    read_chip()
}

#[cfg(target_arch = "x86_64")]
fn read_chip() -> Option<Reading> {
    let (vendor, family, model, leaf6) = cpu_ids();
    if &vendor == b"AuthenticAMD" && (family == 0x17 || family == 0x19 || family == 0x1A) {
        let v = amd_smn(0x0005_9800)?;
        let mut t = ((v >> 21) as i32) * 125 / 100; // tenths of a degree
        if v & (1 << 19) != 0 {
            t -= 490;
        }
        // An implausible number means the register is not there (a VM).
        if !(-200..=1500).contains(&t) || v == 0xFFFF_FFFF || v == 0 {
            return None;
        }
        let _ = model;
        return Some(Reading { cpu: t, source: "AMD Zen Tctl (SMN)", crit: 950 });
    }
    if &vendor == b"GenuineIntel" && leaf6 & 1 != 0 {
        let tjmax = ((crate::arch::rdmsr(0x1A2) >> 16) & 0xFF) as i32;
        let tjmax = if (60..=130).contains(&tjmax) { tjmax } else { 100 };
        let (status, what) = if leaf6 & (1 << 6) != 0 {
            (crate::arch::rdmsr(0x1B1), "Intel package sensor")
        } else {
            (crate::arch::rdmsr(0x19C), "Intel core sensor")
        };
        if status & (1 << 31) == 0 && what == "Intel core sensor" {
            return None;
        }
        let below = ((status >> 16) & 0x7F) as i32;
        return Some(Reading { cpu: (tjmax - below) * 10, source: what, crit: tjmax * 10 });
    }
    None
}

#[cfg(not(target_arch = "x86_64"))]
fn read_chip() -> Option<Reading> {
    None
}

/// The CCDs' own temperatures (AMD Zen 2 and later), tenths of a degree.
#[cfg(target_arch = "x86_64")]
fn ccds() -> alloc::vec::Vec<i32> {
    let mut out = alloc::vec::Vec::new();
    let (vendor, family, model, _) = cpu_ids();
    if &vendor != b"AuthenticAMD" {
        return out;
    }
    let Some(off) = ccd_offset(family, model) else { return out };
    for i in 0..8 {
        let Some(v) = amd_smn(0x0005_9800 + off + 4 * i) else { break };
        if v & (1 << 11) != 0 {
            out.push((v & 0x7FF) as i32 * 125 / 100 - 490);
        }
    }
    out
}

#[cfg(not(target_arch = "x86_64"))]
fn ccds() -> alloc::vec::Vec<i32> {
    alloc::vec::Vec::new()
}

/// Keeps one sample a minute for the hour graph.
fn sample(r: &Reading) {
    let minute = crate::sched::TICKS.load(Ordering::Relaxed) / (crate::arch::HZ as u64 * 60);
    if LAST_SAMPLE.swap(minute, Ordering::Relaxed) == minute {
        return;
    }
    let mut h = HOUR.lock();
    h.rotate_left(1);
    h[59] = r.cpu.clamp(1, 1500) as i16;
}

fn deg(t: i32) -> String {
    alloc::format!("{}.{} °C", t / 10, (t % 10).abs())
}

/// What `SENSORS` shows, and the Bar's record line first:
/// `record temp=<tenths> crit=<tenths> hour=<60 samples>`.
pub fn text() -> String {
    let mut s = String::new();
    let Some(r) = read() else {
        s.push_str("record temp=0 crit=0\n");
        s.push_str("No temperature sensor this kernel can read here.\n");
        s.push_str("Fortress reads AMD Zen and Intel Core processors; QEMU and ARM boards have none it knows.\n");
        s.push_str("ACPI thermal zones, fans and the graphics card come through Genode and the Linux box (hwmon).\n");
        return s;
    };
    sample(&r);
    let hour = *HOUR.lock();
    let _ = write!(s, "record temp={} crit={} hour=", r.cpu, r.crit);
    for (i, v) in hour.iter().enumerate() {
        let _ = write!(s, "{}{}", if i > 0 { "," } else { "" }, v);
    }
    s.push('\n');
    let _ = writeln!(s, "Processor: {} ({}), limit {}", deg(r.cpu), r.source, deg(r.crit));
    for (i, t) in ccds().iter().enumerate() {
        let _ = writeln!(s, "  CCD {}: {}", i, deg(*t));
    }
    let (lo, hi) =
        hour.iter().filter(|v| **v > 0).fold((i32::MAX, 0), |(a, b), v| (a.min(*v as i32), b.max(*v as i32)));
    if hi > 0 {
        let _ = writeln!(s, "Last hour: lowest {}, highest {}", deg(lo), deg(hi));
    }
    let state = match r.cpu * 100 / r.crit.max(1) {
        0..=59 => "cool",
        60..=79 => "warm, fine",
        80..=94 => "hot: check the fans and the dust",
        _ => "at its limit: the processor slows itself down",
    };
    let _ = writeln!(s, "State: {}.", state);
    s
}
