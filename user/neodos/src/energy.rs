//! `ENERGY` (SR `ENERGIJA`), step 579 first part: what the processor draws
//! now, in watts, from its energy counter (RAPL, kernel call 46), and what
//! an hour, a day and a month of it would cost at your price per kWh.
//!
//! `ENERGY` measures for half a second, `ENERGY <seconds>` longer (up to
//! 10), `ENERGY PRICE <dinars per kWh>` keeps the price in
//! ENVARC:energyprice. The package only: no disk, card or screen.
//!
//! Inspired by: the Puma Phone's energy page (Sagem Wireless and Puma,
//! 2010), `turbostat` and powertop (Linux, 2007), the Kill A Watt meter
//! (P3 International, 2000s).

use crate::{setenv, tr, var_value, KEYBOARD};
use neo_rt::println;

fn sample() -> Result<(&'static str, u64, u64), crate::Txt> {
    let mut buf = [0u8; 256];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_ENERGY, &mut buf).unwrap_or(0);
    let text = core::str::from_utf8(&buf[..n.min(256) as usize]).unwrap_or("").trim();
    let mut w = text.split_whitespace();
    if w.next() != Some("rapl") {
        let mut t = crate::Txt::new();
        t.push(text.strip_prefix("none ").unwrap_or("no answer from the kernel"));
        return Err(t);
    }
    let what = match w.next() {
        Some("AMD-RAPL") => "AMD RAPL",
        _ => "Intel RAPL",
    };
    let uj = w.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let ticks = w.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    Ok((what, uj, ticks))
}

/// The price in hundredths of a dinar per kWh.
fn price() -> Option<u64> {
    let t = core::str::from_utf8(var_value(b"energyprice")?).ok()?.trim().replace_comma();
    let v = t.as_str();
    let (whole, frac) = v.split_once('.').unwrap_or((v, "0"));
    let f: u64 = frac.get(..2.min(frac.len()))?.parse().ok()?;
    Some(whole.parse::<u64>().ok()? * 100 + if frac.len() == 1 { f * 10 } else { f })
}

trait Comma {
    fn replace_comma(&self) -> crate::Txt;
}
impl Comma for str {
    fn replace_comma(&self) -> crate::Txt {
        let mut t = crate::Txt::new();
        for c in self.chars() {
            let mut b = [0u8; 4];
            t.push(if c == ',' { "." } else { c.encode_utf8(&mut b) });
        }
        t
    }
}

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    if first.eq_ignore_ascii_case("price") || first.eq_ignore_ascii_case("cena") {
        let Some(p) = w.next() else {
            println!("ENERGY PRICE <din/kWh>  (ENERGIJA CENA <din/kWh>)");
            return;
        };
        let mut line = crate::Txt::new();
        line.push("save energyprice ");
        line.push(p);
        setenv(line.as_str());
        return;
    }
    let secs: u64 = first.parse().unwrap_or(0).clamp(0, 10);
    let wait = if secs == 0 { 50 } else { secs * 100 };
    let (what, e0, t0) = match sample() {
        Ok(s) => s,
        Err(why) => {
            println!("{}{}", tr("ENERGIJA: nema brojača energije: ", "ENERGY: no energy counter: "), why.as_str());
            println!(
                "{}",
                tr(
                    "Na AMD Zen i Intel Core (od 2011) radi; u virtuelnoj mašini obično ne.",
                    "It works on AMD Zen and Intel Core (2011 on); in a virtual machine usually not."
                )
            );
            return;
        }
    };
    neo_rt::sleep(wait);
    let Ok((_, e1, t1)) = sample() else { return };
    let dt = t1.saturating_sub(t0).max(1); // hundredths of a second
                                           // The counter is 32 bits of units; a wrap shows as going back.
    let du = if e1 >= e0 { e1 - e0 } else { 0 };
    // Milliwatts: microjoules per hundredth of a second * 100 / 1000.
    let mw = du * 100 / dt / 1000;
    println!(
        "{}{}.{} W  ({}, {} s)",
        tr("Procesor sada troši: ", "The processor draws now: "),
        mw / 1000,
        mw % 1000 / 100,
        what,
        dt as f32 / 100.0
    );
    // Wh in an hour, a day, a month of 30 days at this draw.
    let wh_day = mw * 24 / 1000;
    println!(
        "{}{} Wh {} {} kWh",
        tr("Ovako za dan: ", "At this for a day: "),
        wh_day,
        tr("· za mesec:", "· for a month:"),
        wh_day * 30 / 1000
    );
    match price() {
        Some(p) => {
            // Hundredths of a dinar: mW * h * p / 1e6.
            let month = mw * 24 * 30 * p / 1_000_000;
            println!(
                "{}{}.{:02} din ({} {}.{:02} din/kWh)",
                tr("Mesec ovako košta oko ", "A month of this costs about "),
                month / 100,
                month % 100,
                tr("po ceni", "at"),
                p / 100,
                p % 100
            );
        }
        None => println!(
            "{}",
            tr(
                "Cenu struje upiši sa ENERGIJA CENA <din/kWh> (vidi svoj račun).",
                "Set your price with ENERGY PRICE <din/kWh> (see your bill)."
            )
        ),
    }
}
