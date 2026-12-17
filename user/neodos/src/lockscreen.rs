//! `LOCK` (SR `ZAKLJUCAJ`), step 768 (docs/MORPHOS.md, M17): the lock
//! screen. `LOCK` locks the desk now (as Win+Shift+L; Win+L stays the
//! look switch), `LOCK PIN <pin>` sets the PIN (4 to 32 characters),
//! `LOCK PIN OFF` takes it away, `LOCK STATE` says how it stands. Only the
//! PIN's SHA-256 is kept, in `ENVARC:lockpin`, and handed to the kernel at
//! every start; the kernel takes every key while the desk is locked.
//! With no PIN, Enter opens the desk again (a privacy curtain).
//!
//! Inspired by: the MorphOS blanker lock (MorphOS 2.x, 2009, to be
//! checked), xlock (X11, 1988), Windows Win+L (Windows XP, 2001).

use crate::{setenv, tr};
use neo_rt::println;

fn kernel(line: &str) -> neo_rt::lang::Txt {
    let mut buf = [0u8; 256];
    let n = line.len().min(250);
    buf[..n].copy_from_slice(&line.as_bytes()[..n]);
    let got = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_LOCK, &mut buf).unwrap_or(0);
    let mut t = neo_rt::lang::Txt::new();
    t.push(core::str::from_utf8(&buf[..got.min(buf.len())]).unwrap_or("").trim());
    t
}

/// ENVARC:lockpin at start and after a change: the sum to the kernel.
pub fn apply(text: &str) {
    let t = text.trim();
    let mut line = neo_rt::lang::Txt::new();
    if t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()) {
        line.push("pin ");
        line.push(t);
    } else {
        line.push("pin off");
    }
    let _ = kernel(line.as_str());
}

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    if first.is_empty() || is("now", "sada") {
        let _ = kernel("now");
        println!(
            "{}",
            tr(
                "Zaključano. Ukucaj PIN i Enter na tastaturi (Win+Shift+L zaključava i sa radnog stola).",
                "Locked. Type the PIN and Enter on the keyboard (Win+Shift+L locks from the desk too)."
            )
        );
        return;
    }
    if is("pin", "pin") {
        let Some(pin) = w.next() else {
            println!(
                "{}",
                tr(
                    "LOCK PIN <pin> (4 do 32 znaka) ili LOCK PIN OFF",
                    "LOCK PIN <pin> (4 to 32 characters) or LOCK PIN OFF"
                )
            );
            return;
        };
        if pin.eq_ignore_ascii_case("off") || pin.eq_ignore_ascii_case("iskljuci") {
            setenv("save lockpin off");
            apply("off");
            println!("{}", tr("PIN je uklonjen: Enter otključava.", "The PIN is gone: Enter unlocks."));
            return;
        }
        if !(4..=32).contains(&pin.len()) || !pin.bytes().all(|b| (0x21..0x7F).contains(&b)) {
            println!(
                "{}",
                tr("PIN: 4 do 32 slova ili cifre, bez razmaka.", "PIN: 4 to 32 letters or digits, no spaces.")
            );
            return;
        }
        let mut h = neo_disc::sha256::Sha256::new();
        h.update(b"neo-lock:");
        h.update(pin.as_bytes());
        let hex = neo_disc::sha256::hex(&h.finish());
        let hex = core::str::from_utf8(&hex).unwrap_or("");
        let mut line = neo_rt::lang::Txt::new();
        line.push("save lockpin ");
        line.push(hex);
        setenv(line.as_str());
        apply(hex);
        println!(
            "{}",
            tr(
                "PIN je postavljen; čuva se samo njegov SHA-256 u ENVARC:lockpin. LOCK ili Win+Shift+L zaključava.",
                "The PIN is set; only its SHA-256 is kept, in ENVARC:lockpin. LOCK or Win+Shift+L locks."
            )
        );
        return;
    }
    if is("state", "stanje") {
        let t = kernel("state");
        let mut p = t.as_str().split_whitespace();
        let locked = p.next() == Some("locked");
        let pin = p.next() == Some("pin");
        let wrong = p.next().unwrap_or("0");
        println!(
            "{} {}; {} {}; {} {}",
            tr("Ekran:", "Screen:"),
            if locked { tr("zaključan", "locked") } else { tr("otključan", "open") },
            tr("PIN:", "PIN:"),
            if pin {
                tr("postavljen", "set")
            } else {
                tr("nije postavljen (Enter otključava)", "not set (Enter unlocks)")
            },
            tr("pogrešnih pokušaja:", "wrong tries:"),
            wrong
        );
        return;
    }
    println!(
        "{}",
        tr(
            "LOCK zaključava sada, LOCK PIN <pin> postavlja PIN, LOCK PIN OFF ga uklanja, LOCK STATE pokazuje stanje.",
            "LOCK locks now, LOCK PIN <pin> sets the PIN, LOCK PIN OFF takes it away, LOCK STATE shows how it stands."
        )
    );
}
