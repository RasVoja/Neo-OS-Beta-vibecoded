//! Tuned for this PC (steps 1477, 1480 and 1481): what the kernel can
//! measure and choose, for `TUNE` in Neo DOS.
//!
//! | Words | What |
//! | --- | --- |
//! | (none) | this PC and what is chosen now |
//! | `test disk` | the system's disk read in pieces of several sizes, with several requests at once; the best pair |
//! | `test cores` | a word between processors of one L3 island and of two; checking `BOOT:` on one and on all |
//! | `set ahead=64 flight=8 large=1 near=1` | the choice |
//!
//! Every answer is lines of `name=value`. Nothing is kept here: Neo DOS
//! keeps the choice in `ENVARC:tune` with this PC's number and gives it
//! back at start.
//!
//! Inspired by: ATLAS (University of Tennessee, 1990s), SetPatch (AmigaOS).

use crate::{blockdev, process, smp};
use alloc::string::String;
use core::fmt::Write;
use core::sync::atomic::Ordering;

#[cfg(target_arch = "x86_64")]
fn processor() -> String {
    let mut raw = [0u8; 48];
    for (k, leaf) in (0x8000_0002u32..=0x8000_0004).enumerate() {
        let r = core::arch::x86_64::__cpuid(leaf);
        for (w, v) in [r.eax, r.ebx, r.ecx, r.edx].iter().enumerate() {
            raw[k * 16 + w * 4..][..4].copy_from_slice(&v.to_le_bytes());
        }
    }
    let end = raw.iter().position(|&b| b == 0).unwrap_or(48);
    let s = core::str::from_utf8(&raw[..end]).unwrap_or("?").trim();
    String::from(if s.is_empty() { "?" } else { s })
}

#[cfg(not(target_arch = "x86_64"))]
fn processor() -> String {
    String::from("ARM")
}

/// The graphics cards' numbers, vendor:device.
fn cards() -> String {
    let mut s = String::new();
    #[cfg(target_arch = "x86_64")]
    for f in crate::pci::find_all(|f| f.class >> 16 == 0x03) {
        let _ = write!(s, "{}{:04x}:{:04x}", if s.is_empty() { "" } else { "," }, f.id & 0xFFFF, f.id >> 16);
    }
    if s.is_empty() {
        s.push('-');
    }
    s
}

fn disk() -> String {
    #[cfg(target_arch = "x86_64")]
    if let Some(m) = crate::nvme::model() {
        return m;
    }
    match blockdev::geometry(blockdev::Dev::Dh0) {
        Ok(_) => String::from("disk"),
        Err(_) => String::from("-"),
    }
}

/// This PC in words, and a number made of them: another processor, card or
/// disk gives another number.
fn this_pc() -> String {
    let (cpu, cards, disk) = (processor(), cards(), disk());
    let words = alloc::format!("{}|{}|{}|{}", cpu, smp::online(), cards, disk);
    let (islands, most) = smp::islands();
    alloc::format!(
        "pc={:08x}\ncpu={}\ncores={}\nislands={} of={}\ngpu={}\ndisk={}\n",
        neo_zip::crc32(words.as_bytes()),
        cpu,
        smp::online(),
        islands,
        most,
        cards,
        disk
    )
}

#[cfg(target_arch = "x86_64")]
fn flight(n: Option<usize>) -> usize {
    if let Some(n) = n {
        crate::nvme::TUNED.store(n.clamp(1, 8), Ordering::Relaxed);
    }
    crate::nvme::TUNED.load(Ordering::Relaxed)
}

#[cfg(not(target_arch = "x86_64"))]
fn flight(_: Option<usize>) -> usize {
    1
}

fn chosen() -> String {
    alloc::format!(
        "ahead={} flight={} large={} near={}\n",
        blockdev::AHEAD.load(Ordering::Relaxed),
        flight(None),
        process::LARGE_PAGES.load(Ordering::Relaxed) as u8,
        smp::KEEP_NEAR.load(Ordering::Relaxed) as u8
    )
}

/// The system's disk: DH0:, or the NVMe disk it could be on.
fn system_disk() -> Option<blockdev::Dev> {
    let ok = |d: blockdev::Dev| blockdev::geometry(d).is_ok_and(|(bs, n)| bs as u64 * n >= 4 << 20).then_some(d);
    #[cfg(target_arch = "x86_64")]
    {
        ok(blockdev::Dev::Nvme).or_else(|| ok(blockdev::Dev::Dh0))
    }
    #[cfg(not(target_arch = "x86_64"))]
    ok(blockdev::Dev::Dh0)
}

fn test_disk() -> String {
    let mut s = String::new();
    let Some(dev) = system_disk() else {
        s.push_str("error=no disk\n");
        return s;
    };
    #[cfg(target_arch = "x86_64")]
    let flights: &[usize] = if dev == blockdev::Dev::Nvme { &[4, 1, 8] } else { &[4] };
    #[cfg(not(target_arch = "x86_64"))]
    let flights: &[usize] = &[1];
    let was = flight(None);
    // How it was before step 1480, for the bars: 4 KiB at a time.
    let _ = blockdev::time_reads(dev, 16, 1 << 20); // the disk awake
    let old = blockdev::time_reads(dev, 1, 4 << 20).unwrap_or(0);
    let _ = writeln!(s, "read pieces=1 flight=1 mbs={}", old);
    let mut found: alloc::vec::Vec<(usize, usize, u64)> = alloc::vec::Vec::new();
    for &f in flights {
        flight(Some(f));
        for pieces in [16usize, 64, 256] {
            match blockdev::time_reads(dev, pieces, 32 << 20) {
                Ok(mbs) => {
                    let _ = writeln!(s, "read pieces={} flight={} mbs={}", pieces, f, mbs);
                    found.push((pieces, f, mbs));
                }
                Err(e) => {
                    let _ = writeln!(s, "error={}", e);
                }
            }
        }
    }
    flight(Some(was));
    // The least reading ahead that comes within a tenth of the fastest:
    // more only costs time when a small file is read.
    let top = found.iter().map(|f| f.2).max().unwrap_or(0);
    if let Some(b) = found.iter().filter(|f| f.2 * 10 >= top * 9).min_by_key(|f| (f.0, f.1)) {
        let _ = writeln!(s, "best ahead={} flight={} mbs={} before={}", b.0, b.1, b.2, old);
    }
    s
}

fn test_cores() -> String {
    let (near, far) = smp::ping();
    let time = |spread: bool| {
        let t0 = crate::iostat::now();
        let r = crate::syscheck::check_on(spread);
        core::hint::black_box(r.whole);
        crate::iostat::now().saturating_sub(t0).max(1)
    };
    time(true); // the files in the cache once
    let (one, all) = (time(false), time(true));
    alloc::format!("near_ns={} far_ns={}\ncheck one_us={} all_us={}\n", near, far, one, all)
}

/// The answer for `hardware` 57.
pub fn call(words: &str) -> String {
    let mut w = words.split_whitespace();
    match (w.next(), w.next()) {
        (Some("test"), Some("disk")) => test_disk(),
        (Some("test"), Some("cores")) => test_cores(),
        (Some("set"), _) => {
            for word in words.split_whitespace().skip(1) {
                let Some((k, v)) = word.split_once('=') else { continue };
                let Ok(v) = v.parse::<usize>() else { continue };
                match k {
                    "ahead" => blockdev::AHEAD.store(v.clamp(1, 256), Ordering::Relaxed),
                    "flight" => {
                        flight(Some(v));
                    }
                    "large" => process::LARGE_PAGES.store(v != 0, Ordering::Relaxed),
                    "near" => smp::KEEP_NEAR.store(v != 0, Ordering::Relaxed),
                    _ => {}
                }
            }
            chosen()
        }
        _ => this_pc() + &chosen(),
    }
}
