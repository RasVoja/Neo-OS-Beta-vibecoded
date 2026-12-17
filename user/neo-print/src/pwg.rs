//! PWG raster (step 721 with 751, first part): the page format driverless
//! printers take (IPP Everywhere). One 1796-byte header per page, then
//! the rows, each packed: a row-repeat byte, then runs (0..=127: the next
//! pixel n+1 times; 129..=255: 257-n pixels as they are). 8-bit grey
//! (sgray_8), 0 black, 255 white.
//!
//! Inspired by: PWG 5102.4 Raster (Printer Working Group, 2012), CUPS
//! raster (Easy Software Products, 1990s).

use crate::{Out, Page, Paper};

fn be32(h: &mut [u8], at: usize, v: u32) {
    h[at..at + 4].copy_from_slice(&v.to_be_bytes());
}

fn name(h: &mut [u8], at: usize, s: &str) {
    h[at..at + s.len()].copy_from_slice(s.as_bytes());
}

/// The file's sync word.
pub const SYNC: &[u8; 4] = b"RaS2";

pub fn begin(out: &mut Out) {
    out.put(SYNC);
}

/// One page: the header, then the 1-bit page as 8-bit grey rows.
pub fn page(page: &Page, paper: Paper, dpi: usize, two_sided: bool, out: &mut Out) {
    let mut h = [0u8; 1796];
    name(&mut h, 0, "PwgRaster");
    name(&mut h, 64, "auto"); // MediaColor
    name(&mut h, 128, "stationery"); // MediaType
    name(&mut h, 192, "normal"); // PrintContentOptimize
    be32(&mut h, 272, two_sided as u32); // Duplex (cupsBool at 272)
    be32(&mut h, 276, dpi as u32); // HWResolution x
    be32(&mut h, 280, dpi as u32); // HWResolution y
    let (pw, ph) = match paper {
        Paper::A4 => (595, 842),
        Paper::A5 => (420, 595),
        Paper::Letter => (612, 792),
    };
    be32(&mut h, 352, pw); // PageSize in points
    be32(&mut h, 356, ph);
    // The full sheet: the page is put at its margin (1/6 inch, as 709).
    let (w, hh) = (pw as usize * dpi / 72, ph as usize * dpi / 72);
    be32(&mut h, 372, w as u32); // Width
    be32(&mut h, 376, hh as u32); // Height
    be32(&mut h, 384, 8); // BitsPerColor
    be32(&mut h, 388, 8); // BitsPerPixel
    be32(&mut h, 392, w as u32); // BytesPerLine
    be32(&mut h, 396, 0); // ColorOrder chunky
    be32(&mut h, 400, 18); // ColorSpace sgray
    be32(&mut h, 420, 1); // NumColors
    be32(&mut h, 452, 1); // TotalPageCount
    name(
        &mut h,
        1732,
        match paper {
            Paper::A4 => "iso_a4_210x297mm",
            Paper::A5 => "iso_a5_148x210mm",
            Paper::Letter => "na_letter_8.5x11in",
        },
    );
    out.put(&h);
    let margin = dpi / 6;
    let pixel = |x: usize, y: usize| -> u8 {
        let (px, py) = (x.wrapping_sub(margin), y.wrapping_sub(margin));
        if px < page.w && py < page.h && page.get(px, py) {
            0
        } else {
            255
        }
    };
    let mut y = 0;
    while y < hh {
        // Rows the same as this one are sent once with a repeat count.
        let mut same = 0;
        while same < 255 && y + same + 1 < hh && (0..w).all(|x| pixel(x, y) == pixel(x, y + same + 1)) {
            same += 1;
        }
        out.put(&[same as u8]);
        let mut x = 0;
        while x < w {
            let v = pixel(x, y);
            let mut run = 1;
            while run < 128 && x + run < w && pixel(x + run, y) == v {
                run += 1;
            }
            if run > 1 {
                out.put(&[(run - 1) as u8, v]);
                x += run;
                continue;
            }
            // Literal pixels up to the next run of two.
            let mut lit = 1;
            while lit < 128 && x + lit < w && !(x + lit + 1 < w && pixel(x + lit, y) == pixel(x + lit + 1, y)) {
                lit += 1;
            }
            if lit == 1 {
                out.put(&[0, v]);
                x += 1;
                continue;
            }
            out.put(&[(257 - lit) as u8]);
            for k in 0..lit {
                out.put(&[pixel(x + k, y)]);
            }
            x += lit;
        }
        y += same + 1;
    }
}
