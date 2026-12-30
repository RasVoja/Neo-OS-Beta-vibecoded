//! Event scripts (step 770, docs/MORPHOS.md M19): a script in `DH0:s/`
//! runs by itself when something happens.
//!
//! | Event | Script | When |
//! |---|---|---|
//! | start | `DH0:s/on-start` | after the start scripts |
//! | network | `DH0:s/on-network` | the first time NTP or ROUTE find the network |
//! | stick | `DH0:s/on-stick` | a stick is mounted (MOUNT, or plugged in) |
//! | shutdown | `DH0:s/on-shutdown` | on ENDCLI or shutting down, before goodbye |
//!
//! `EVENTS` lists them and which have a script, `EVENTS TEST <event>` runs
//! one now, `EVENTS OFF` / `ON` stops or allows them all (`events` in
//! ENVARC:). A battery-low event waits for the battery reading (ACPI
//! AML); the Startup Editor page waits for the Prefs window.
//!
//! Inspired by: WBStartup and the Startup Editor (MorphOS), udev rules
//! and systemd units (Linux), Folder Actions (Mac OS 9, 1999).

use crate::{tr, var_value, History, Shell, VOLUMES};
use neo_rt::println;

const EVENTS: [(&str, &str, (&str, &str)); 4] = [
    ("start", "s/on-start", ("posle startnih skripti", "after the start scripts")),
    (
        "network",
        "s/on-network",
        ("kad NTP ili ROUTE prvi put nađu mrežu", "the first time NTP or ROUTE find the network"),
    ),
    ("stick", "s/on-stick", ("kad se stik montira (MOUNT ili uključen)", "a stick is mounted (MOUNT, or plugged in)")),
    (
        "shutdown",
        "s/on-shutdown",
        ("pri ENDCLI ili gašenju, pre pozdrava", "on ENDCLI or shutting down, before goodbye"),
    ),
];

static mut NETWORK_DONE: bool = false;
/// The network came up; the shell runs `on-network` at the next prompt.
static mut NETWORK_PENDING: bool = false;
/// A stick was mounted; `on-stick` runs at the next prompt.
static mut STICK_PENDING: bool = false;

/// A stick was mounted (MOUNT).
pub fn fire_stick() {
    unsafe { STICK_PENDING = true };
}

fn allowed() -> bool {
    !var_value(b"events").is_some_and(|v| v.eq_ignore_ascii_case(b"off"))
}

fn has(file: &str) -> bool {
    neo_rt::open(VOLUMES[crate::DH0].1, file).map(|h| neo_rt::close(h)).is_ok()
}

/// Runs the script of `event`, if there is one and events are on.
pub fn fire(shell: &mut Shell, hist: &History, event: &str) {
    let Some((name, file, _)) = EVENTS.iter().find(|e| e.0 == event) else { return };
    if !allowed() || !has(file) {
        return;
    }
    println!("{} {} (DH0:{})", tr("Događaj", "Event"), name, file);
    let mut path = [0u8; 40];
    path[..4].copy_from_slice(b"dh0:");
    path[4..4 + file.len()].copy_from_slice(file.as_bytes());
    shell.execute(core::str::from_utf8(&path[..4 + file.len()]).unwrap_or(""), hist, 0);
}

/// The network is up (NTP, ROUTE): once per start.
pub fn fire_network() {
    unsafe {
        if !NETWORK_DONE {
            NETWORK_DONE = true;
            NETWORK_PENDING = true;
        }
    }
}

/// Called before each prompt: runs what is waiting.
pub fn pending(shell: &mut Shell, hist: &History) {
    let go = unsafe { core::mem::replace(&mut *core::ptr::addr_of_mut!(NETWORK_PENDING), false) };
    // Step 577: not on an Offline day.
    if go && !crate::offline::active() {
        fire(shell, hist, "network");
    }
    let stick = unsafe { core::mem::replace(&mut *core::ptr::addr_of_mut!(STICK_PENDING), false) };
    if stick {
        fire(shell, hist, "stick");
    }
}

/// EVENTS [TEST <event> | ON | OFF].
pub fn command(shell: &mut Shell, hist: &History, arg: &str) {
    let (first, rest) = arg.trim().split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg.trim(), ""));
    if first.eq_ignore_ascii_case("test") {
        if !EVENTS.iter().any(|e| e.0.eq_ignore_ascii_case(rest)) {
            return println!("EVENTS TEST start|network|stick|shutdown");
        }
        let lower = EVENTS.iter().find(|e| e.0.eq_ignore_ascii_case(rest)).map(|e| e.0).unwrap_or("");
        let file = EVENTS.iter().find(|e| e.0 == lower).map(|e| e.1).unwrap_or("");
        if !has(file) {
            return println!(
                "EVENTS: DH0:{} {}",
                file,
                tr("ne postoji; napravi ga sa ECHO ili EDIT.", "does not exist; make it with ECHO or EDIT.")
            );
        }
        fire(shell, hist, lower);
        return;
    }
    if first.eq_ignore_ascii_case("off") || first.eq_ignore_ascii_case("on") {
        let line = if first.eq_ignore_ascii_case("off") { "SAVE events off" } else { "SAVE events on" };
        crate::setenv(line);
        return;
    }
    println!(
        "{} {}",
        tr("Skripte događaja", "Event scripts"),
        if allowed() {
            tr("(uključene; EVENTS OFF ih gasi):", "(on; EVENTS OFF stops them):")
        } else {
            tr("(isključene; EVENTS ON):", "(off; EVENTS ON):")
        }
    );
    for (name, file, when) in EVENTS {
        let mark = if has(file) { tr("ima skriptu", "has a script") } else { tr("nema", "none") };
        println!("  {:<9} DH0:{:<14} {:<12} {}", name, file, mark.as_str(), tr(when.0, when.1));
    }
    println!("{}", tr("Baterija: čeka čitanje baterije (ACPI).", "Battery low: waits for the battery reading (ACPI)."));
}
