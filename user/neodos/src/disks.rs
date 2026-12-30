//! DISKS (SR DISKOVI, step 1395): every NVMe drive in the computer, which
//! one Neo uses, and `DISKS SPEED` how fast it reads, one command at a
//! time against several at once.
//!
//! End user: *DISKS* shows each M.2 drive by its name and size, and which
//! one holds DH0:. Power user: `DISKS SPEED` reads 32 MiB spread over the
//! drive twice and gives MB/s for both ways, with the queues per drive and
//! the largest command.
//!
//! Inspired by: CrystalDiskMark (Windows, 2007), `hdparm -t` (Linux,
//! 1994), SysSpeed and DiskSpeed (Amiga, 1990s).

use crate::{tr, KEYBOARD};
use neo_rt::println;

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    line.split(' ').find_map(|w| w.strip_prefix(key).and_then(|r| r.strip_prefix('='))).unwrap_or("?")
}

/// The model runs from `model=` to ` mib=` (it may hold spaces).
fn model(line: &str) -> &str {
    let from = line.find("model=").map(|i| i + 6).unwrap_or(0);
    let to = line.find(" mib=").unwrap_or(line.len());
    line.get(from..to).unwrap_or("?")
}

pub fn command(arg: &str) {
    let speed = arg.trim().eq_ignore_ascii_case("speed") || arg.trim().eq_ignore_ascii_case("brzina");
    let mut buf = [0u8; 2048];
    let word: &[u8] = if speed { b"speed" } else { b"" };
    buf[..word.len()].copy_from_slice(word);
    buf[word.len()] = 0;
    if speed {
        println!("{}", tr("Merim brzinu čitanja (32 MiB, dva puta)...", "Timing reads (32 MiB, twice)..."));
    }
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_DISKS, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut any = false;
    for line in text.lines() {
        if line.starts_with("drive=") {
            any = true;
            let mib: u64 = field(line, "mib").parse().unwrap_or(0);
            let (amount, unit) = if mib >= 1024 { (mib * 1_048_576 / 1_000_000_000, "GB") } else { (mib, "MiB") };
            let used = match field(line, "use") {
                "dh0" => tr("Neo ga koristi kao DH0:", "Neo uses it as DH0:"),
                "read" => {
                    tr("Neo ga čita (drugi sistem, ne piše po njemu)", "Neo reads it (another system, never written)")
                }
                _ => tr("viđen, Neo ga ne koristi", "seen, Neo does not use it"),
            };
            println!("NVMe {}: {}, {} {}, {}", field(line, "drive"), model(line).trim(), amount, unit, used);
            println!(
                "  {} {}, {} {} KiB",
                field(line, "queues"),
                tr("redova za komande", "command queues"),
                tr("najveća komanda", "largest command"),
                field(line, "max_kib")
            );
        } else if let Some(why) = line.strip_prefix("refused=") {
            println!("NVMe: {} ({})", tr("disk koji Neo ne može da koristi", "a drive Neo cannot use"), why);
        } else if line.starts_with("speed_") {
            let one = line.starts_with("speed_one");
            println!(
                "  {:<34} {} MB/s{}",
                if one {
                    tr("Jedna komanda za drugom:", "One command after another:")
                } else {
                    tr("Više komandi odjednom:", "Several commands at once:")
                },
                if one { field(line, "speed_one") } else { field(line, "speed_many") },
                if field(line, "ok") == "true" { "" } else { " (!)" }
            );
        }
    }
    if !any {
        println!("{}", tr("Nema NVMe diska. SATA diskove pokazuje PART.", "No NVMe drive. PART shows the SATA disks."));
    } else if !speed {
        println!("{}", tr("DISKS SPEED meri brzinu čitanja.", "DISKS SPEED times the reads."));
    }
}

/// `USB SPEED` / `USB BRZINA` (step 1407): how fast each USB stick or disk
/// reads, and whether it goes over UAS (with USB 3 streams) or Bulk-Only.
pub fn usb_speed() {
    println!("{}", tr("Merim brzinu USB diskova (do 16 MiB)...", "Timing USB disks (up to 16 MiB)..."));
    let mut buf = [0u8; 2048];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_USB_SPEED, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut any = false;
    for line in text.lines().filter(|l| l.starts_with("stick=")) {
        any = true;
        let name = line.find("name=").map(|i| &line[i + 5..]).unwrap_or("?");
        let how = match field(line, "how") {
            "UAS3" => tr("UAS sa USB 3 tokovima", "UAS with USB 3 streams"),
            "UAS" => tr("UAS", "UAS"),
            _ => tr("Bulk-Only (stari način)", "Bulk-Only (the old way)"),
        };
        println!(
            "USB{}: {}, {} MB/s ({} MiB {} {} ms), {}",
            field(line, "stick"),
            name.trim(),
            field(line, "mbs"),
            field(line, "mib"),
            tr("za", "in"),
            field(line, "ms"),
            how.as_str()
        );
    }
    if !any {
        println!("{}", tr("Nema USB diska.", "No USB disk."));
    }
}
