//! CAMERA / KAMERA (steps 738 and 741, first parts): the webcams Fortress
//! found on USB (USB Video Class, class 0e) and which programs may use
//! the camera. The camera stays off for every program until you allow it
//! for that one (`CAMERA ALLOW <program>`); the list is kept in
//! `ENVARC:camera`. The picture itself comes with the UVC driver.
//!
//! Inspired by: the camera permission of iOS (Apple, 2012) and Android 6
//! (Google, 2015), macOS's green camera light (2006), Video4Linux (1998).

use crate::{setenv, tr, var_value, KEYBOARD};
use neo_rt::println;

fn allowed() -> &'static str {
    var_value(b"camera").and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("").trim_matches('"')
}

fn save(list: &str) {
    let mut line = neo_rt::lang::Txt::new();
    line.push("save camera ");
    line.push(if list.is_empty() { "-" } else { list });
    setenv(line.as_str());
}

/// May `program` use the camera?
pub fn may(program: &str) -> bool {
    allowed().split(',').any(|p| p.eq_ignore_ascii_case(program))
}

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let op = w.next().unwrap_or("");
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    if op.is_empty() || is("list", "spisak") {
        let mut buf = [0u8; 4096];
        let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_USB, &mut buf).unwrap_or(0).min(buf.len());
        let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
        let mut found = 0;
        for l in text.lines().filter(|l| l.contains("webcam")) {
            println!("{}", l);
            found += 1;
        }
        if found == 0 {
            println!("{}", tr("Nema veb kamere na USB-u (USB Video Class).", "No webcam on USB (USB Video Class)."));
        } else {
            println!(
                "{}",
                tr(
                    "Slika stiže sa UVC drajverom (korak 738, sledeći deo).",
                    "The picture comes with the UVC driver (step 738, next part)."
                )
            );
        }
        let list = allowed();
        if list.is_empty() || list == "-" {
            println!("{}", tr("Kamera je isključena za sve programe.", "The camera is off for every program."));
        } else {
            println!("{} {}", tr("Kameru smeju da koriste:", "May use the camera:"), list);
        }
        return;
    }
    let Some(program) = w.next() else {
        println!("CAMERA [LIST | ALLOW <{0}> | DENY <{0}> | OFF]", tr("program", "program"));
        return;
    };
    let mut out = neo_rt::lang::Txt::new();
    if is("allow", "dozvoli") {
        if may(program) {
            println!("{} {}", program, tr("već sme da koristi kameru.", "may use the camera already."));
            return;
        }
        for p in allowed().split(',').filter(|p| !p.is_empty() && *p != "-") {
            out.push(p);
            out.push(",");
        }
        out.push(program);
        save(out.as_str());
        println!("{} {}", program, tr("sme da koristi kameru (ENVARC:camera).", "may use the camera (ENVARC:camera)."));
    } else if is("deny", "zabrani") {
        for p in allowed().split(',').filter(|p| !p.is_empty() && *p != "-" && !p.eq_ignore_ascii_case(program)) {
            if !out.as_str().is_empty() {
                out.push(",");
            }
            out.push(p);
        }
        save(out.as_str());
        println!("{} {}", program, tr("više ne sme da koristi kameru.", "may not use the camera any more."));
    } else if is("off", "iskljuci") {
        save("");
        println!("{}", tr("Kamera je isključena za sve programe.", "The camera is off for every program."));
    } else {
        println!("CAMERA [LIST | ALLOW <program> | DENY <program> | OFF]");
    }
}
