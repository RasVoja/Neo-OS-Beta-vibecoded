//! WIFI (step 626, first part): the Wi-Fi box in words. `WIFI` lists the
//! wireless adapters this PC has (PCI class 02/80; USB Wi-Fi sticks later)
//! with the chip's name from Neo's table and the driver step it waits
//! for, beside the wired network (NET); `WIFI AIRPLANE ON|OFF` keeps the
//! airplane mode in ENVARC:airplane. The list of networks with signal bars,
//! the password and *Connect automatically* come with the Wi-Fi driver
//! (step 625, Wi-Fi part).
//!
//! Inspired by: the AirPort menu (Mac OS, 1999), the Windows network
//! flyout (Windows 7, 2009), the NetworkManager applet (GNOME, 2004).

use crate::{setenv, tr, var_text, KEYBOARD};
use neo_rt::println;

/// Known Wi-Fi chips: vendor:device, name.
const CHIPS: [(&str, &str); 14] = [
    ("8086:2723", "Intel Wi-Fi 6 AX200"),
    ("8086:2725", "Intel Wi-Fi 6E AX210/AX211"),
    ("8086:272b", "Intel Wi-Fi 7 BE200"),
    ("8086:51f0", "Intel Wi-Fi 6 AX201 (CNVi)"),
    ("8086:a0f0", "Intel Wi-Fi 6 AX201 (CNVi)"),
    ("8086:2526", "Intel Wireless-AC 9260"),
    ("8086:24fd", "Intel Wireless-AC 8265"),
    ("14c3:0608", "MediaTek MT7921 (AMD RZ608)"),
    ("14c3:0616", "MediaTek MT7922 (AMD RZ616)"),
    ("14c3:7961", "MediaTek MT7921"),
    ("10ec:c822", "Realtek RTL8822CE"),
    ("10ec:b852", "Realtek RTL8852BE"),
    ("168c:003e", "Qualcomm Atheros QCA6174"),
    ("17cb:1103", "Qualcomm FastConnect 6900 (WCN6855)"),
];

fn ask(which: u64, buf: &mut [u8]) -> &str {
    let n = neo_rt::hardware(KEYBOARD, which, buf).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let op = w.next().unwrap_or("");
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    if is("airplane", "avion") {
        let on = w.next().is_some_and(|v| v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("da"));
        crate::bluetooth::switch(!on);
        setenv(if on { "save airplane on" } else { "save airplane off" });
        println!(
            "{}",
            if on {
                tr(
                    "Režim aviona: uključen (Wi-Fi i Bluetooth ostaju ugašeni).",
                    "Airplane mode: on (Wi-Fi and Bluetooth stay off).",
                )
            } else {
                tr("Režim aviona: isključen.", "Airplane mode: off.")
            }
        );
        return;
    }
    if !op.is_empty() && !is("list", "spisak") {
        println!("WIFI [LIST | AIRPLANE ON|OFF]");
        return;
    }
    let mut pci = [0u8; 8192];
    let pci = ask(neo_rt::HW_PCI, &mut pci);
    let mut found = 0;
    println!("{}", tr("Wi-Fi adapteri:", "Wi-Fi adapters:"));
    for l in pci.lines() {
        let mut f = l.split_whitespace();
        let (Some(addr), Some(id), Some(class)) = (f.next(), f.next(), f.next()) else { continue };
        if !class.starts_with("0280") {
            continue;
        }
        found += 1;
        let name = CHIPS.iter().find(|c| c.0.eq_ignore_ascii_case(id)).map_or("", |c| c.1);
        println!(
            "  {} [{} {}] {}",
            if name.is_empty() { tr("bežični adapter", "wireless adapter") } else { tr(name, name) }.as_str(),
            id,
            addr,
            tr("nađen; drajver dolazi u koraku 625 (Wi-Fi deo)", "found; its driver comes in step 625 (Wi-Fi part)")
                .as_str()
        );
    }
    if found == 0 {
        println!("  {}", tr("Nema Wi-Fi adaptera (žičana mreža: NET).", "No Wi-Fi adapter (the wired network: NET)."));
    }
    let air = var_text("airplane").is_some_and(|v| v.trim_matches('"') == "on");
    println!(
        "{} {}",
        tr("Režim aviona:", "Airplane mode:"),
        if air { tr("uključen", "on") } else { tr("isključen", "off") }.as_str()
    );
    println!(
        "{}",
        tr(
            "Spisak mreža sa jačinom signala, lozinka i Poveži se samo dolaze sa Wi-Fi drajverom. Žičana mreža: NET.",
            "The list of networks with signal bars, the password and Connect automatically come with the Wi-Fi driver. The wired network: NET."
        )
    );
}
