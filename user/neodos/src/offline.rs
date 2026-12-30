//! `OFFLINE` (SR `BEZMREZE`), step 577 first part: the Offline day. One
//! switch, or hours by the clock, and Neo DOS leaves the network alone:
//! NTP, PING, TRACE and NSLOOKUP wait (FORCE goes through),
//! NOTIFY keeps quiet, the on-network event script does not run. Alarms
//! and what you start yourself stay.
//!
//! `OFFLINE ON` / `OFF`, `OFFLINE 20-7` every day from 20 to 7 (the PC's
//! clock, as DATE shows it), `OFFLINE` how it stands. ENVARC:offline.
//! The calm Paper look and the desk's own notifications come with the
//! rest of the step.
//!
//! Inspired by: Mudita Pure and its offline mode (Mudita, Poland, 2021),
//! the Light Phone (2017), Focus modes (Apple iOS 15, 2021).

use crate::{setenv, tr, var_value};
use neo_rt::println;

/// The hours (from, to) or always (None) when the setting is on.
fn setting() -> Option<Option<(u64, u64)>> {
    let v = core::str::from_utf8(var_value(b"offline")?).ok()?.trim();
    if v.eq_ignore_ascii_case("on") {
        return Some(None);
    }
    let (a, b) = v.split_once('-')?;
    let (a, b): (u64, u64) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    (a < 24 && b < 24).then_some(Some((a, b)))
}

/// Is the Offline day on now?
pub fn active() -> bool {
    match setting() {
        Some(None) => true,
        Some(Some((a, b))) => {
            let hour = crate::from_unix(neo_rt::clock()).3;
            if a <= b {
                (a..b).contains(&hour)
            } else {
                hour >= a || hour < b
            }
        }
        None => false,
    }
}

/// For a network command: true when it may go on (says why not).
pub fn allow(arg: &str) -> bool {
    if !active() || arg.split_whitespace().any(|w| w.eq_ignore_ascii_case("force")) {
        return true;
    }
    println!(
        "{}",
        tr(
            "Dan bez mreže: mreža odmara (BEZMREZE OFF ili FORCE na kraju naredbe).",
            "Offline day: the network rests (OFFLINE OFF, or FORCE at the end of the command)."
        )
    );
    false
}

pub fn command(arg: &str) {
    let a = arg.trim();
    let is = |names: &[&str]| names.iter().any(|n| a.eq_ignore_ascii_case(n));
    if is(&["on", "da"]) {
        setenv("save offline on");
    } else if is(&["off", "ne"]) {
        setenv("save offline off");
    } else if let Some((x, y)) = a.split_once('-') {
        match (x.trim().parse::<u64>(), y.trim().parse::<u64>()) {
            (Ok(x), Ok(y)) if x < 24 && y < 24 => {
                let mut line = crate::Txt::new();
                line.push("save offline ");
                line.push(a);
                setenv(line.as_str());
            }
            _ => println!("OFFLINE <from>-<to>  (0 to 23, e.g. 20-7)"),
        }
        return;
    } else if !a.is_empty() {
        println!("OFFLINE [ON | OFF | <from>-<to>]  (BEZMREZE)");
        return;
    }
    let state = if active() { tr("uključen sada", "on now") } else { tr("isključen sada", "off now") };
    match setting() {
        Some(Some((x, y))) => println!(
            "{}{} ({} {}-{} h)",
            tr("Dan bez mreže: ", "Offline day: "),
            state.as_str(),
            tr("svaki dan", "every day"),
            x,
            y
        ),
        _ => println!("{}{}", tr("Dan bez mreže: ", "Offline day: "), state.as_str()),
    }
    println!(
        "{}",
        tr(
            "Dok traje: NTP, PING, TRACE, NSLOOKUP čekaju, NOTIFY ćuti, skripta on-network se ne pokreće.",
            "While on: NTP, PING, TRACE, NSLOOKUP wait, NOTIFY keeps quiet, the on-network script does not run."
        )
    );
}
