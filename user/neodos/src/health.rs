//! DISKHEALTH (step 763, docs/MORPHOS.md M12): the NVMe disk's own health
//! log (SMART / Health Information, log page 2) in plain words: how warm
//! it is, how much of its life is used, the spare, the hours, unsafe
//! shutdowns and media errors, then one verdict: good, watch it, or copy
//! your work now.
//!
//! Not yet: SATA disks (ATA SMART through AHCI), the Caretaker's Disks
//! page and the Lamp on the Bar (`IMAGE WRITE` is in image.rs, round 78).
//!
//! Inspired by: SMARTDoctor (MorphOS 3.20, 2026), smartmontools (2002),
//! CrystalDiskInfo (Windows, 2008).

use crate::{tr, KEYBOARD};
use neo_rt::println;

fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
}

fn num(text: &str, key: &str) -> u64 {
    value(text, key).and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// The verdict alone, for the status strip (step 763's Lamp on the Bar):
/// 0 healthy or no NVMe disk, 1 keep an eye on it, 2 failing. Asked of
/// the disk at most every ten minutes.
pub fn verdict() -> u8 {
    use core::sync::atomic::{AtomicU64, Ordering};
    static ASKED: AtomicU64 = AtomicU64::new(0);
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = neo_rt::clock();
    let asked = ASKED.load(Ordering::Relaxed);
    if asked != 0 && now < asked + 600 {
        return LAST.load(Ordering::Relaxed) as u8;
    }
    ASKED.store(now.max(1), Ordering::Relaxed);
    let mut buf = [0u8; 600];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_DISK_HEALTH, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let v = if n == 0 || text.starts_with("none") || value(text, "error").is_some() {
        0
    } else {
        let (warning, temp) = (num(text, "warning"), num(text, "temp"));
        let (spare, spare_min, used) = (num(text, "spare"), num(text, "spare_min"), num(text, "used"));
        if warning != 0 || num(text, "media_errors") > 0 || (spare_min > 0 && spare < spare_min) || used >= 100 {
            2
        } else if used >= 80 || temp >= 70 {
            1
        } else {
            0
        }
    };
    LAST.store(v as u64, Ordering::Relaxed);
    v
}

pub fn command(_arg: &str) {
    let mut buf = [0u8; 600];
    let n = match neo_rt::hardware(KEYBOARD, neo_rt::HW_DISK_HEALTH, &mut buf) {
        Ok(n) => n.min(buf.len()),
        Err(_) => 0,
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    if n == 0 || text.starts_with("none") {
        println!(
            "DISKHEALTH: {}",
            tr(
                "nema NVMe diska. Zdravlje SATA diskova (SMART preko AHCI) dolazi kasnije.",
                "no NVMe disk. The health of SATA disks (SMART through AHCI) comes later."
            )
        );
        return;
    }
    let model = value(text, "model").unwrap_or("?");
    if let Some(e) = value(text, "error") {
        println!("{}: {} ({})", model, tr("disk nije dao izveštaj o zdravlju", "the disk gave no health report"), e);
        return;
    }
    let warning = num(text, "warning");
    let temp = num(text, "temp");
    let (spare, spare_min, used) = (num(text, "spare"), num(text, "spare_min"), num(text, "used"));
    let (hours, unsafe_off, media) = (num(text, "hours"), num(text, "unsafe"), num(text, "media_errors"));
    println!("{} {}", tr("NVMe disk:", "NVMe disk:"), model);
    println!("  {:<26} {} °C", tr("Temperatura", "Temperature").as_str(), temp);
    println!("  {:<26} {} %", tr("Potrošeno od veka", "Life used").as_str(), used);
    println!("  {:<26} {} % ({} {} %)", tr("Rezerva", "Spare").as_str(), spare, tr("granica", "threshold"), spare_min);
    println!(
        "  {:<26} {} GB / {} GB",
        tr("Pročitano / upisano", "Read / written"),
        num(text, "read_gb"),
        num(text, "written_gb")
    );
    println!(
        "  {:<26} {} h ({} {})",
        tr("Sati rada", "Hours on"),
        hours,
        num(text, "cycles"),
        tr("paljenja", "power cycles")
    );
    println!("  {:<26} {}", tr("Gašenja bez reda", "Unsafe shutdowns").as_str(), unsafe_off);
    println!("  {:<26} {}", tr("Greške medija", "Media errors").as_str(), media);
    let bad = warning != 0 || media > 0 || (spare_min > 0 && spare < spare_min) || used >= 100;
    let watch = used >= 80 || temp >= 70;
    if bad {
        println!(
            "{}",
            tr(
                "Presuda: disk se kvari. Kopiraj svoj rad odmah (BACKUP DH0:).",
                "Verdict: the disk is failing. Copy your work now (BACKUP DH0:)."
            )
        );
    } else if watch {
        println!(
            "{}",
            tr(
                "Presuda: pazi na njega (star ili vruć); napravi rezervnu kopiju uskoro.",
                "Verdict: keep an eye on it (old or hot); make a backup soon."
            )
        );
    } else {
        println!("{}", tr("Presuda: disk je zdrav.", "Verdict: the disk is healthy."));
    }
}
