//! ENERGY (step 579, docs/ADDITIONS-REVIEW.md row 9): the processor
//! package's energy counter (RAPL), read by Neo DOS twice to show watts.
//!
//! AMD Zen (family 17h and later) when CPUID 8000_0007h EDX bit 14 says
//! the counter is there (MSR C001_0299h units, C001_029Bh package), Intel
//! Core from Sandy Bridge on by model (MSR 606h units, 611h package).
//! Everything else says `none` and why; no MSR is read on a guess, so a
//! virtual machine cannot fault here.
//!
//! Inspired by: Linux powercap/intel-rapl (2013) and `turbostat`, the
//! Puma Phone's energy page (Sagem Wireless and Puma, 2010).

use alloc::string::String;

/// Intel models with a package energy counter (Sandy Bridge 2011 to
/// Arrow Lake), as Linux's intel_rapl_msr lists them.
#[cfg(target_arch = "x86_64")]
fn intel_rapl(model: u32) -> bool {
    matches!(
        model,
        0x2A | 0x2D
            | 0x3A
            | 0x3C
            | 0x3E
            | 0x3F
            | 0x45
            | 0x46
            | 0x47
            | 0x4F
            | 0x56
            | 0x4E
            | 0x5E
            | 0x55
            | 0x8E
            | 0x9E
            | 0xA5
            | 0xA6
            | 0x66
            | 0x6A
            | 0x6C
            | 0x7D
            | 0x7E
            | 0x8C
            | 0x8D
            | 0xA7
            | 0x97
            | 0x9A
            | 0xB7
            | 0xBA
            | 0xBF
            | 0xAA
            | 0xAC
            | 0xC5
            | 0xC6
            | 0xBD
            | 0x8F
            | 0xCF
    )
}

/// `rapl <source> <microjoules> <ticks>` or `none <why>`.
pub fn text() -> String {
    let ticks = crate::sched::TICKS.load(core::sync::atomic::Ordering::Relaxed);
    match read() {
        Ok((uj, what)) => alloc::format!("rapl {} {} {}\n", what, uj, ticks),
        Err(why) => alloc::format!("none {}\n", why),
    }
}

#[cfg(target_arch = "x86_64")]
fn read() -> Result<(u64, &'static str), &'static str> {
    use core::arch::x86_64::__cpuid;
    let (vendor, family, model, _) = crate::sensors::cpu_ids();
    let (unit_msr, pkg_msr, what) = if &vendor == b"AuthenticAMD" || &vendor == b"HygonGenuine" {
        let max = __cpuid(0x8000_0000).eax;
        let edx = if max >= 0x8000_0007 { __cpuid(0x8000_0007).edx } else { 0 };
        if family < 0x17 || edx & (1 << 14) == 0 {
            return Err("this processor tells of no energy counter (RAPL)");
        }
        (0xC001_0299, 0xC001_029B, "AMD-RAPL")
    } else if &vendor == b"GenuineIntel" {
        if family != 6 || !intel_rapl(model) {
            return Err("this Intel model is not on Neo's RAPL list yet");
        }
        (0x606, 0x611, "Intel-RAPL")
    } else {
        return Err("this processor tells of no energy counter (RAPL)");
    };
    // Energy unit: 1 / 2^ESU joules (bits 12..8).
    let esu = (crate::arch::rdmsr(unit_msr) >> 8) & 0x1F;
    let raw = crate::arch::rdmsr(pkg_msr) & 0xFFFF_FFFF;
    Ok((raw * 1_000_000 >> esu, what))
}

#[cfg(not(target_arch = "x86_64"))]
fn read() -> Result<(u64, &'static str), &'static str> {
    Err("on ARM the PMIC comes later (AMD64 first)")
}
