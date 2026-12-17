//! Report a bug, from the system itself (step 813; docs/ROADMAP-1.0.md,
//! AROS and developer tools): `BUGREPORT [what happened]` (SR `PRIJAVI`),
//! Help › Report a bug… on the desk. Neo gathers a sensible log into one
//! text file: the version and build, the date, the language, look and
//! keyboard, the CPU, the Grim Reaper report on the last stopped program
//! (with its Guru number and return addresses) and the end of BOOTLOG.
//!
//! **Nothing is sent and none of your files go in.** The report is
//! written to `RAM:bug-report.txt` (and `DH0:bug-report.txt` when DH0: can
//! be written); you read it (`TYPE`), take out what you do not want, and
//! send it yourself (the project's issues page, a mail, a stick).
//!
//! Inspired by: Amiga's GURU and Enforcer logs (1985, 1990s), Mozilla's
//! crash reporter that asks first (2007), GNOME's bug-buddy (1999).

use crate::{tr, KEYBOARD, VOLUMES};
use neo_rt::println;

const SIZE: usize = 16 * 1024;
static mut OUT: [u8; SIZE + 64] = [0; SIZE + 64];

struct Rep {
    n: usize,
}

impl Rep {
    fn buf(&mut self) -> &'static mut [u8] {
        unsafe { &mut *core::ptr::addr_of_mut!(OUT) }
    }
    fn put(&mut self, s: &[u8]) {
        let n = self.n;
        let room = SIZE.saturating_sub(n);
        let k = s.len().min(room);
        self.buf()[n..n + k].copy_from_slice(&s[..k]);
        self.n += k;
    }
    fn line(&mut self, a: &str, b: &[u8]) {
        self.put(a.as_bytes());
        self.put(b);
        self.put(b"\n");
    }
}

fn hw(which: u64, buf: &mut [u8]) -> usize {
    neo_rt::hardware(KEYBOARD, which, buf).unwrap_or(0).min(buf.len())
}

/// BUGREPORT [what happened].
pub fn command(arg: &str) {
    let name = "bug-report.txt";
    let mut r = Rep { n: 0 };
    r.put(name.as_bytes());
    let start = r.n;
    r.put(b"Neo Boing Platinum OS bug report (BUGREPORT, step 813)\n");
    r.put(
        b"Nothing in this file was sent anywhere. Read it, take out what you do not want, then send it yourself.\n\n",
    );
    r.line(
        "What happened: ",
        if arg.trim().is_empty() { b"(not written; describe it here)" } else { arg.trim().as_bytes() },
    );
    let mut buf = [0u8; 2048];
    let n = hw(neo_rt::HW_VERSION, &mut buf);
    r.put(b"\n[version]\n");
    r.put(&buf[..n]);
    if n > 0 && buf[n - 1] != b'\n' {
        r.put(b"\n");
    }
    let mut d = neo_rt::lang::Txt::new();
    let (y, mo, da, h, mi, _) = crate::from_unix(neo_rt::clock());
    let _ = core::fmt::Write::write_fmt(&mut d, format_args!("{:04}-{:02}-{:02} {:02}:{:02} UTC", y, mo, da, h, mi));
    r.line("date ", d.as_str().as_bytes());
    for var in ["lang", "look", "kbd"] {
        let v = crate::var_value(var.as_bytes()).unwrap_or(b"(default)");
        r.put(var.as_bytes());
        r.line(" ", v);
    }
    let n = hw(neo_rt::HW_CPU, &mut buf);
    r.put(b"\n[cpu]\n");
    r.put(&buf[..n.min(600)]);
    r.put(b"\n[last stopped program]\n");
    let n = hw(neo_rt::HW_LAST_STOP, &mut buf);
    if n == 0 {
        r.put(b"none since start\n");
    } else {
        r.put(&buf[..n]);
        r.put(b"\n");
    }
    // The end of BOOTLOG: the last 6 KiB.
    r.put(b"\n[end of BOOTLOG]\n");
    let mut total = 0u64;
    let mut chunk = [0u8; 512];
    while let Ok(k) = neo_rt::read_log(KEYBOARD, &mut chunk, total) {
        if k == 0 {
            break;
        }
        total += k as u64;
    }
    let mut at = total.saturating_sub(6 * 1024);
    let mut first = true;
    while at < total {
        let Ok(k) = neo_rt::read_log(KEYBOARD, &mut chunk, at) else { break };
        if k == 0 {
            break;
        }
        let mut part = &chunk[..k];
        if first {
            // From the first whole line.
            first = false;
            if let Some(p) = part.iter().position(|&b| b == b'\n') {
                part = &part[p + 1..];
            }
        }
        r.put(part);
        at += k as u64;
    }
    let body = r.n - start;
    let mut lines = 0;
    let out = r.buf();
    for &b in &out[start..r.n] {
        lines += (b == b'\n') as usize;
    }
    let ram = neo_rt::put(VOLUMES[2].1, &out[..r.n], name.len()).is_ok();
    let disk = neo_rt::put(VOLUMES[crate::DH0].1, &out[..r.n], name.len()).is_ok();
    if !ram && !disk {
        println!("BUGREPORT: {}", tr("izveštaj nije mogao da se zapiše.", "the report could not be written."));
        return;
    }
    println!(
        "{} {}{}{} ({} {}, {} {}).",
        tr("Izveštaj o grešci je u", "The bug report is in"),
        if ram { "RAM:bug-report.txt" } else { "" },
        if ram && disk { tr(" i ", " and ") } else { neo_rt::lang::Txt::new() },
        if disk { "DH0:bug-report.txt" } else { "" },
        lines,
        tr("redova", "lines"),
        body,
        tr("bajtova", "bytes")
    );
    println!(
        "  {}",
        tr(
            "Ništa nije poslato i nijedan tvoj fajl nije u njemu. Pročitaj ga (TYPE RAM:bug-report.txt), skloni šta ne želiš, pa ga pošalji sam.",
            "Nothing was sent and none of your files are in it. Read it (TYPE RAM:bug-report.txt), take out what you do not want, then send it yourself."
        )
    );
}
