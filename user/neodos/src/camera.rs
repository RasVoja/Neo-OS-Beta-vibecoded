//! CAMERA / KAMERA (steps 738 and 741, first parts): the webcams Fortress
//! found on USB (USB Video Class, class 0e) and which programs may use
//! the camera. The camera stays off for every program until you allow it
//! for that one (`CAMERA ALLOW <program>`); the list is kept in
//! `ENVARC:camera`. `CAMERA TEST` looks through it for two seconds; Snaps
//! (step 740) is the program for it.
//!
//! Inspired by: the camera permission of iOS (Apple, 2012) and Android 6
//! (Google, 2015), macOS's green camera light (2006), Video4Linux (1998).

use crate::{setenv, tr, var_value};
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
        let mut found = 0;
        crate::lens::list(|l| match l {
            Err(name) => {
                found += 1;
                println!("{} {}: {}", tr("Kamera", "Camera"), found, name);
            }
            Ok(m) => println!(
                "  {:>4} x {:<4}  {}  {} {}",
                m.w,
                m.h,
                if m.mjpeg { "MJPEG" } else { "YUY2 " },
                m.fps,
                tr("slika u sekundi", "pictures a second")
            ),
        });
        if found == 0 {
            println!("{}", tr("Nema veb kamere na USB-u (USB Video Class).", "No webcam on USB (USB Video Class)."));
        }
        let list = allowed();
        if list.is_empty() || list == "-" {
            println!("{}", tr("Kamera je isključena za sve programe.", "The camera is off for every program."));
        } else {
            println!("{} {}", tr("Kameru smeju da koriste:", "May use the camera:"), list);
        }
        return;
    }
    if is("test", "proba") {
        return test();
    }
    let Some(program) = w.next() else {
        println!("CAMERA [LIST | TEST | ALLOW <{0}> | DENY <{0}> | OFF]", tr("program", "program"));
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
        println!("CAMERA [LIST | TEST | ALLOW <program> | DENY <program> | OFF]");
    }
}

/// `CAMERA TEST`: starts the camera, counts its pictures for two seconds,
/// reads one, and stops it.
fn test() {
    let Some(m) = crate::lens::best(1280, 720) else {
        println!("{}", tr("Nema veb kamere na USB-u (USB Video Class).", "No webcam on USB (USB Video Class)."));
        return;
    };
    println!("{} {} x {}, {}…", tr("Kamera se pali:", "The camera starts:"), m.w, m.h, m.fps);
    let mut buf = [0u8; 160];
    if let Err(e) = crate::lens::start(m, &mut buf) {
        println!("{} {}", tr("Kamera ne radi:", "The camera does not work:"), e);
        return;
    }
    use crate::jpeg::{band_buf, block};
    let (raw, px) = (block(4, m.w * m.h * 2), block(5, m.w * m.h * 4));
    let (Some(raw), Some(px), Some(band)) = (raw, px, band_buf(m.w)) else {
        crate::lens::stop();
        println!("{}", tr("Nema dovoljno memorije.", "There is not enough memory."));
        return;
    };
    // Pages from the kernel, aligned for pixels.
    let px = unsafe { core::slice::from_raw_parts_mut(px.as_mut_ptr() as *mut u32, m.w * m.h) };
    let from = crate::gramwin::now_ms();
    let (mut got, mut good, mut light, mut bytes) = (0u32, 0u32, 0u64, 0usize);
    while crate::gramwin::now_ms() - from < 2000 {
        match crate::lens::take(raw) {
            Err(()) => break,
            Ok(None) => neo_rt::sleep(1),
            Ok(Some(s)) => {
                got += 1;
                bytes += s.len;
                if crate::lens::pixels(&s, raw, px, band) {
                    good += 1;
                    light = px.iter().step_by(97).map(|p| (p >> 8 & 255) as u64).sum::<u64>()
                        / (px.len() as u64).div_ceil(97);
                }
            }
        }
    }
    crate::lens::stop();
    let word = tr("slika za 2 sekunde", "pictures in 2 seconds");
    println!("{} {}, {} {}, {} KiB", got, word, good, tr("ispravnih", "good"), bytes / 1024 / got.max(1) as usize);
    if good > 0 {
        println!("{} {} %", tr("Svetlo na slici:", "Light in the picture:"), light * 100 / 255);
        println!("{}", tr("Kamera radi i opet je ugašena.", "The camera works and is off again."));
    } else {
        println!("{}", tr("Kamera se javlja, ali slika ne stiže.", "The camera answers, but no picture comes."));
    }
}
