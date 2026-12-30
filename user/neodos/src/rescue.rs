//! RESCUE / SPAS (step 364, first part): Time Traveller Rescue for the
//! partition table. RESCUE GPT CHECK <disk> looks at both copies of the
//! GPT, SAVE keeps it in a file (on a stick or DH0:), REPAIR rebuilds a
//! damaged copy from the good one, RESTORE writes a saved table back.
//! Writing needs two confirmations: the word YES (DA) and the disk's name
//! typed once more after it.
//!
//! Inspired by gdisk's "b" (back up) and "l" (load) and its repair of a
//! damaged main or backup GPT (Rod Smith, Linux/Windows/macOS, 2009) and
//! Amiga's RDB rescue tools (DiskSalv, Dave Haynie, 1989).

use crate::install::kernel_install;
use crate::println;
use crate::tr;
use neo_rt::lang::Txt;

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    if !what.eq_ignore_ascii_case("gpt") {
        println!(
            "{}",
            tr(
                "SPAS GPT PROVERI <disk> | SACUVAJ <disk> VOL:fajl | POPRAVI <disk> DA <disk> | VRATI <disk> VOL:fajl DA <disk>\n  Vremeplov Spas za tabelu particija (GPT): obe kopije, čuvanje u fajl, popravka i vraćanje. PART pokazuje diskove.",
                "RESCUE GPT CHECK <disk> | SAVE <disk> VOL:file | REPAIR <disk> YES <disk> | RESTORE <disk> VOL:file YES <disk>\n  Time Traveller Rescue for the partition table (GPT): both copies, saving to a file, repair and restore. PART shows the disks."
            )
        );
        return;
    }
    let op = w.next().unwrap_or("check");
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    let op = match () {
        _ if is("check", "proveri") => "check",
        _ if is("save", "sacuvaj") || op == "sačuvaj" || op == "SAČUVAJ" => "save",
        _ if is("repair", "popravi") => "repair",
        _ if is("restore", "vrati") => "restore",
        _ => {
            println!(
                "{}",
                tr("SPAS GPT: PROVERI, SACUVAJ, POPRAVI ili VRATI", "RESCUE GPT: CHECK, SAVE, REPAIR or RESTORE")
            );
            return;
        }
    };
    let Some(disk) = w.next() else {
        println!(
            "{}",
            tr("Koji disk? PART pokazuje diskove (npr. NVME).", "Which disk? PART shows the disks (e.g. NVME).")
        );
        return;
    };
    let mut line = Txt::new();
    line.push("gpt ");
    line.push(op);
    line.push(" ");
    line.push(disk);
    if op == "save" || op == "restore" {
        let Some(file) = w.next() else {
            println!("{}", tr("Koji fajl? Npr. USB0:gpt-nvme.neogpt", "Which file? E.g. USB0:gpt-nvme.neogpt"));
            return;
        };
        line.push(" ");
        line.push(file);
    }
    if op == "repair" || op == "restore" {
        let yes = w.next().is_some_and(|y| y.eq_ignore_ascii_case("yes") || y.eq_ignore_ascii_case("da"));
        let again = w.next().is_some_and(|d| d.eq_ignore_ascii_case(disk));
        if !(yes && again) {
            println!(
                "{}",
                tr(
                    "!! Ovo piše tabelu particija diska. Pogrešna tabela sakriva sve particije na njemu.\n!! Za potvrdu dodaj DA i još jednom ime diska, npr. ... DA NVME",
                    "!! This writes the disk's partition table. A wrong table hides every partition on it.\n!! To confirm, add YES and the disk's name once more, e.g. ... YES NVME"
                )
            );
            return;
        }
        line.push(" yes");
    }
    kernel_install(line.as_str(), "");
}
