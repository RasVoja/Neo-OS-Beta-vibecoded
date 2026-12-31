//! Event scripts (step 770, docs/MORPHOS.md M19): a script in `DH0:s/`
//! runs by itself when something happens.
//!
//! | Event | Script | When |
//! |---|---|---|
//! | start | `DH0:s/on-start` | after the start scripts |
//! | network | `DH0:s/on-network` | the first time NTP or ROUTE find the network |
//! | stick | `DH0:s/on-stick` | a stick is mounted (MOUNT, or plugged in) |
//! | shutdown | `DH0:s/on-shutdown` | on ENDCLI or shutting down, before goodbye |
//! | blank | `DH0:s/on-blank` | the screen saver starts (round 74) |
//!
//! `EVENTS` lists them and which have a script, `EVENTS TEST <event>` runs
//! one now, `EVENTS EDIT <event>` opens its script in Quill (made from a
//! short pattern the first time), `EVENTS OFF` / `ON` stops or allows
//! them all (`events` in ENVARC:). The Startup Editor page is Prefs ›
//! Screen and power › *Event scripts* (round 74). A battery-low event
//! waits for the battery reading (ACPI AML).
//!
//! Inspired by: WBStartup and the Startup Editor (MorphOS), udev rules
//! and systemd units (Linux), Folder Actions (Mac OS 9, 1999).

use crate::{tr, var_value, History, Shell, VOLUMES};
use neo_rt::println;

const EVENTS: [(&str, &str, (&str, &str)); 5] = [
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
    ("blank", "s/on-blank", ("kad krene čuvar ekrana", "the screen saver starts")),
];

/// Tells the desk whether events are on (bit 0) and whether a blank
/// script waits for the screen saver (bit 1): `MENU_PREFS` key 15.
pub fn announce() {
    let v = allowed() as u64 | ((allowed() && has("s/on-blank")) as u64) << 1;
    neo_rt::tell_desk(neo_rt::MENU_PREFS, 15, v);
}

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
    if first.eq_ignore_ascii_case("fire") {
        // The desk's own call when the saver starts: quiet without a script.
        if let Some(e) = EVENTS.iter().find(|e| e.0.eq_ignore_ascii_case(rest)) {
            fire(shell, hist, e.0);
        }
        return;
    }
    if first.eq_ignore_ascii_case("edit") || first.eq_ignore_ascii_case("uredi") {
        let Some(&(name, file, when)) = EVENTS.iter().find(|e| e.0.eq_ignore_ascii_case(rest)) else {
            return println!("EVENTS EDIT start|network|stick|shutdown|blank");
        };
        if !has(file) {
            // A short pattern to start from: comments only, nothing runs.
            let mut t = neo_rt::lang::Txt::new();
            t.push("; ");
            t.push(tr("Skripta događaja", "Event script").as_str());
            t.push(" ");
            t.push(name);
            t.push(": ");
            t.push(tr(when.0, when.1).as_str());
            t.push("\n; ");
            t.push(
                tr("Svaki red je Neo DOS naredba, na primer:", "Each line is a Neo DOS command, for example:").as_str(),
            );
            t.push("\n; ECHO ");
            t.push(tr("Zdravo", "Hello").as_str());
            t.push("\n");
            let mut path = neo_rt::lang::Txt::new();
            path.push("DH0:");
            path.push(file);
            if !shell.put(path.as_str(), t.as_str().as_bytes()) {
                return;
            }
        }
        let mut cmd = neo_rt::lang::Txt::new();
        cmd.push("quill open dh0:");
        cmd.push(file);
        crate::command(shell, hist, cmd.as_str(), 1);
        announce();
        return;
    }
    if first.eq_ignore_ascii_case("test") {
        if !EVENTS.iter().any(|e| e.0.eq_ignore_ascii_case(rest)) {
            return println!("EVENTS TEST start|network|stick|shutdown|blank");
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
        announce();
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
