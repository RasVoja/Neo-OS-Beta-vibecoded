//! Network tools and the time zone (step 250, docs/NEO-DOS.md):
//!
//! - `NTP [server]`: asks an NTP server (pool.ntp.org by default, through
//!   DNS) for the time and corrects Neo's clock; the PC's own clock chip is
//!   not written, so Windows keeps its own.
//! - `ROUTE`: where packets go (the local network, the default gateway,
//!   DNS). `TRACE <host>`: the routers on the way, one per line.
//!   `NSLOOKUP <name>` (or `DNS`): the address of a name.
//! - `TZ [<zone>]`: the time zone (`Europe/Belgrade`, `UTC`, `+1`), kept in
//!   ENVARC: as `tz`; `DATE` then shows the local time too. European zones
//!   follow the EU summer time (last Sunday of March to last Sunday of
//!   October).
//!
//! Inspired by: SNTP (RFC 4330), AmigaOS SetDST and the TZ variable,
//! route and traceroute (BSD, 1980s), nslookup (1980s).

use crate::{from_unix, tr, var_value, KEYBOARD};
use neo_rt::println;

fn ask<'a>(words: &str, buf: &'a mut [u8; 2048]) -> &'a str {
    buf[..words.len()].copy_from_slice(words.as_bytes());
    buf[words.len()] = 0;
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_NET_TOOLS, buf).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn get<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(' ')))
}

fn say_error(cmd: &str, text: &str) -> bool {
    match get(text, "error") {
        Some(e) => {
            println!("{}: {}.", cmd, e);
            crate::scripts::set_rc(10);
            true
        }
        None if text.is_empty() => {
            println!("{}: {}", cmd, tr("mreža nije dostupna (NET pokazuje zašto).", "no network (NET shows why)."));
            true
        }
        None => false,
    }
}

pub fn ntp(arg: &str) {
    let mut buf = [0u8; 2048];
    let mut words = [0u8; 120];
    let server = arg.trim();
    if server.len() > 100 {
        return;
    }
    let w = b"ntp ";
    words[..4].copy_from_slice(w);
    words[4..4 + server.len()].copy_from_slice(server.as_bytes());
    let text = ask(core::str::from_utf8(&words[..4 + server.len()]).unwrap_or("ntp"), &mut buf);
    if say_error("NTP", text) {
        return;
    }
    let (Some(srv), Some(unix), Some(off)) = (get(text, "server"), get(text, "unix"), get(text, "offset")) else {
        return println!("NTP: ?");
    };
    let unix: u64 = unix.parse().unwrap_or(0);
    let off: i64 = off.parse().unwrap_or(0);
    let (y, mo, d, h, mi, s) = from_unix(unix);
    // "pool.ntp.org 1.2.3.4", or the address once when it was typed.
    let srv = match srv.split_once(' ') {
        Some((a, b)) if a == b => a,
        _ => srv,
    };
    println!("NTP: {} {:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", srv, y, mo, d, h, mi, s);
    let how = if off == 0 {
        tr("Sat je bio tačan.", "The clock was right.")
    } else if off > 0 {
        let mut t = tr("Sat je kasnio", "The clock was behind by");
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!(" {} s; ", off));
        t.push(tr("ispravljeno.", "corrected.").as_str());
        t
    } else {
        let mut t = tr("Sat je žurio", "The clock was ahead by");
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!(" {} s; ", -off));
        t.push(tr("ispravljeno.", "corrected.").as_str());
        t
    };
    println!("{}", how);
    crate::events::fire_network();
}

pub fn route() {
    let mut buf = [0u8; 2048];
    let text = ask("route", &mut buf);
    if say_error("ROUTE", text) {
        return;
    }
    println!(
        "{:<20} {:<16} {}",
        tr("Odredište", "Destination").as_str(),
        tr("Preko", "Via").as_str(),
        tr("Kartica", "Card").as_str()
    );
    if let Some(n) = get(text, "net") {
        let mut w = n.split(' ');
        let (dest, card, me) = (w.next().unwrap_or("?"), w.next().unwrap_or("?"), w.next().unwrap_or("?"));
        println!("{:<20} {:<16} {} ({})", dest, tr("direktno", "direct").as_str(), card, me);
    }
    if let Some(g) = get(text, "default") {
        let (gw, card) = g.split_once(' ').unwrap_or((g, "lan0"));
        println!("{:<20} {:<16} {}", "default", gw, card);
    }
    if let Some(dns) = get(text, "dns") {
        println!("DNS: {}", dns);
    }
    crate::events::fire_network();
}

pub fn trace(arg: &str) {
    let host = arg.trim();
    if host.is_empty() || host.len() > 100 {
        return println!("TRACE <{}>", tr("adresa ili ime", "address or name"));
    }
    let mut words = [0u8; 120];
    words[..6].copy_from_slice(b"trace ");
    words[6..6 + host.len()].copy_from_slice(host.as_bytes());
    let mut buf = [0u8; 2048];
    println!("TRACE {} ({})", host, tr("do 15 skokova, po sekundu čekanja", "15 hops at most, a second's wait each"));
    let text = ask(core::str::from_utf8(&words[..6 + host.len()]).unwrap_or(""), &mut buf);
    if say_error("TRACE", text) {
        return;
    }
    for l in text.lines() {
        let mut w = l.split(' ');
        if w.next() != Some("hop") {
            continue;
        }
        let (n, ip, ms) = (w.next().unwrap_or("?"), w.next().unwrap_or("?"), w.next().unwrap_or("0"));
        if ip == "*" {
            println!("  {:>2}  *", n);
        } else {
            println!("  {:>2}  {:<16} < {} ms", n, ip, ms);
        }
    }
}

pub fn nslookup(arg: &str) {
    let name = arg.trim();
    if name.is_empty() || name.len() > 100 {
        return println!("NSLOOKUP <{}> [<{}>]", tr("ime", "name"), tr("DNS server", "DNS server"));
    }
    let mut words = [0u8; 120];
    words[..4].copy_from_slice(b"dns ");
    words[4..4 + name.len()].copy_from_slice(name.as_bytes());
    let mut buf = [0u8; 2048];
    let text = ask(core::str::from_utf8(&words[..4 + name.len()]).unwrap_or(""), &mut buf);
    if say_error("NSLOOKUP", text) {
        return;
    }
    let only = name.split(' ').next().unwrap_or(name);
    println!("{} = {}", only, get(text, "ip").unwrap_or("?"));
}

// ---- The time zone -------------------------------------------------------

/// Zones by name: (name, hours from UTC, EU summer time).
const ZONES: [(&str, i64, bool); 12] = [
    ("utc", 0, false),
    ("europe/london", 0, true),
    ("europe/lisbon", 0, true),
    ("europe/belgrade", 1, true),
    ("europe/berlin", 1, true),
    ("europe/paris", 1, true),
    ("europe/vienna", 1, true),
    ("europe/zagreb", 1, true),
    ("europe/ljubljana", 1, true),
    ("europe/sarajevo", 1, true),
    ("europe/athens", 2, true),
    ("europe/sofia", 2, true),
];

/// The zone kept in ENV: as (offset hours, EU summer time).
fn zone_of(text: &str) -> Option<(i64, bool)> {
    let t = text.trim();
    if let Some((_, h, dst)) = ZONES.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(t)) {
        return Some((*h, *dst));
    }
    if t.eq_ignore_ascii_case("beograd") || t.eq_ignore_ascii_case("srbija") {
        return Some((1, true));
    }
    let n: i64 = t.trim_start_matches('+').parse().ok()?;
    (-12..=14).contains(&n).then_some((n, false))
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The last Sunday of a month (UTC day of the month).
fn last_sunday(y: u64, mo: u64) -> u64 {
    let days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][mo as usize - 1];
    let first_next = days_from_civil(y as i64, mo as i64, days as i64) as u64;
    // 1970-01-01 was a Thursday (4).
    let wd = (first_next + 4) % 7;
    days - wd
}

/// Seconds to add to UTC now, and the zone's short name.
pub fn offset(unix: u64) -> Option<(i64, &'static str)> {
    let v = var_value(b"tz")?;
    let (h, dst) = zone_of(core::str::from_utf8(v).ok()?)?;
    let mut off = h * 3600;
    let mut summer = false;
    if dst {
        let (y, mo, d, hh, _, _) = from_unix(unix);
        let start = last_sunday(y, 3);
        let end = last_sunday(y, 10);
        // From 01:00 UTC on the last Sunday of March to 01:00 UTC on the last Sunday of October.
        let after_start = mo > 3 || (mo == 3 && (d > start || (d == start && hh >= 1)));
        let before_end = mo < 10 || (mo == 10 && (d < end || (d == end && hh < 1)));
        summer = after_start && before_end;
        if summer {
            off += 3600;
        }
    }
    let name = match (h, summer) {
        (0, false) if !dst => "UTC",
        (0, false) => "GMT/WET",
        (0, true) => "BST/WEST",
        (1, false) => "CET",
        (1, true) => "CEST",
        (2, false) => "EET",
        (2, true) => "EEST",
        _ => "",
    };
    Some((off, name))
}

pub fn tz(arg: &str) {
    let a = arg.trim();
    if a.is_empty() {
        match var_value(b"tz").and_then(|v| core::str::from_utf8(v).ok()) {
            Some(z) => println!("TZ: {}", z),
            None => println!(
                "TZ: UTC ({})",
                tr("TZ <zona> menja, npr. TZ Europe/Belgrade", "TZ <zone> changes it, for example TZ Europe/Belgrade")
            ),
        }
        return;
    }
    if a.eq_ignore_ascii_case("list") {
        for (n, h, dst) in ZONES {
            let summer = if dst { tr(" (letnje vreme EU)", " (EU summer time)") } else { tr("", "") };
            println!("  {:<18} UTC{:+}{}", n, h, summer);
        }
        return;
    }
    if zone_of(a).is_none() {
        return println!("TZ: {} {}", a, tr("nije zona koju Neo zna (TZ LIST).", "is not a zone Neo knows (TZ LIST)."));
    }
    let mut line = [0u8; 64];
    let set = b"SAVE tz ";
    line[..set.len()].copy_from_slice(set);
    line[set.len()..set.len() + a.len()].copy_from_slice(a.as_bytes());
    crate::setenv(core::str::from_utf8(&line[..set.len() + a.len()]).unwrap_or(""));
}

/// DATE's second line: the local time, if a zone is set.
pub fn local_line(unix: u64) {
    if let Some((off, name)) = offset(unix) {
        let (y, mo, d, h, mi, s) = from_unix((unix as i64 + off) as u64);
        println!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} {} ({})", y, mo, d, h, mi, s, name, tr("lokalno", "local"));
    }
}
