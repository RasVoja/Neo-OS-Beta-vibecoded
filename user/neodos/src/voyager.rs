//! `VOYAGER` / `PUTNIK` (step 876, the part that needs no browser yet):
//! the homage to the Amiga browser Voyager. *About Voyager* with the
//! name's origin, in memory of Oliver Wagner and with thanks to David
//! Gerber, and the spinning platinum ball that will turn in the
//! Browser's toolbar while a page loads, drawn here in text. The Browser
//! itself (two engines, steps 251 to 257 and 700 to 707) comes later and
//! takes both as they are.
//!
//! Inspired by: Voyager (Oliver Wagner and David Gerber, VaporWare,
//! Amiga, 1995), its animated logo while loading; the Boing Ball (Amiga,
//! 1984).

use crate::{say_long, tr};
use neo_rt::{print, println};

const W: i32 = 26;
const H: i32 = 13;

/// One frame of the platinum ball: a checked sphere lit from the upper
/// left, turned by `frame` (0 to 15). Platinum: light and dark grey,
/// shown with denser and lighter letters.
pub fn ball_row(frame: u32, row: i32, out: &mut [u8; W as usize]) {
    const LIGHT: &[u8] = b"+*#%%@@@";
    const DARK: &[u8] = b"  ..,,:;";
    let r = (H as f32) / 2.0 - 0.5;
    let y = (row as f32 - r) / r;
    for c in 0..W {
        // Letters are about twice as tall as wide.
        let x = (c as f32 - (W as f32 / 2.0 - 0.5)) / (W as f32 / 2.0 - 0.5);
        let d = x * x + y * y;
        out[c as usize] = if d > 1.0 {
            b' '
        } else {
            let z = libm_sqrt(1.0 - d);
            // Longitude and latitude on the ball, turned by the frame.
            let lon = atan2(x, z) + frame as f32 * (core::f32::consts::PI / 16.0);
            let lat = y;
            let cx = ((lon / (core::f32::consts::PI / 4.0)) + 16.0) as i32;
            let cy = ((lat * 4.0) + 8.0) as i32;
            let light = (-0.5 * x - 0.6 * y + 0.6 * z).clamp(0.0, 1.0);
            let k = ((light * 7.0) as usize).min(7);
            if (cx + cy) % 2 == 0 {
                LIGHT[k]
            } else {
                DARK[k]
            }
        };
    }
}

fn libm_sqrt(v: f32) -> f32 {
    if v <= 0.0 {
        return 0.0;
    }
    let mut g = v.max(0.5);
    for _ in 0..8 {
        g = 0.5 * (g + v / g);
    }
    g
}

/// atan2 to about a hundredth of a radian, enough for a picture.
fn atan2(y: f32, x: f32) -> f32 {
    use core::f32::consts::PI;
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let a = ax.min(ay) / ax.max(ay);
    let s = a * a;
    let mut r = ((-0.046_496_475 * s + 0.159_314_22) * s - 0.327_622_76) * s * a + a;
    if ay > ax {
        r = PI / 2.0 - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 {
        -r
    } else {
        r
    }
}

pub fn command(arg: &str) {
    let w = arg.trim();
    if w.eq_ignore_ascii_case("ball") || w.eq_ignore_ascii_case("kugla") {
        // Four turns in a column, as the toolbar would show them in a row.
        for f in [0u32, 4, 8, 12] {
            ball(f);
        }
        return;
    }
    let frame = (neo_rt::clock() % 16) as u32;
    ball(frame);
    println!("{}", tr("O Putniku (Voyager)", "About Voyager (Putnik)"));
    say_long(
        "Putnik je Neo pregledač; na engleskom se zove Voyager, po pregledaču za Amigu koji je 1995. započeo Oliver Wagner (VaporWare), a razvijao ga sa Davidom Gerberom. Platinasta kugla se vrti dok se strana učitava, kao Voyager-ov znak.",
        "Voyager is the Neo browser (Putnik in Serbian, the traveller), named after the Amiga browser Oliver Wagner (VaporWare) started in 1995 and developed with David Gerber. The platinum ball turns while a page loads, as Voyager's sign did.",
    );
    println!(
        "{}",
        tr(
            "U spomen na Olivera Wagnera. Hvala Davidu Gerberu.",
            "In memory of Oliver Wagner. With thanks to David Gerber."
        )
    );
    say_long(
        "Voyager-ov izvorni kod (GPL, 2017): github.com/zapek/Voyager i github.com/amigazen/Voyager; Neo ga koristi samo kao izvor ideja, kod se ne kopira. Sam pregledač stiže sa koracima 251 do 257 i 700 do 707; VOYAGER BALL pokazuje kuglu.",
        "Voyager's source (GPL, 2017): github.com/zapek/Voyager and github.com/amigazen/Voyager; Neo uses it only for ideas, no code is copied. The browser itself comes with steps 251 to 257 and 700 to 707; VOYAGER BALL shows the ball.",
    );
}

fn ball(frame: u32) {
    let mut row = [0u8; W as usize];
    for r in 0..H {
        ball_row(frame, r, &mut row);
        let line = core::str::from_utf8(&row).unwrap_or("");
        print!("    {}", line.trim_end());
        println!();
    }
}
