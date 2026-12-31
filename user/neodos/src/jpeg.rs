//! JPEG photos in Neo DOS (step 739, first part; docs/CAMERA-EDU.md):
//! neo-jpeg.library (alias jpeg.datatype) decodes baseline JPEG band by
//! band, so a camera photo needs no whole-picture buffer.
//!
//! - `JPEG <file>`: what the photo is (size, colour sampling, baseline or
//!   progressive).
//! - `JPEG <file> TO <file.qoi>` (`U` in Serbian): the photo as a QOI
//!   picture, which the desk, Drawer and THUMB already show.
//! - `THUMB <photo.jpg>` and the Drawer's icons make the thumbnail straight
//!   from the JPEG (`thumb_from`), and `DATATYPE` adds the photo's size.
//!
//! Progressive JPEG, arithmetic coding, 12-bit and CMYK are refused with
//! their name (they come later); a damaged file is refused, never shown
//! half-read.
//!
//! Inspired by: the IJG libjpeg (1991), Amiga jpeg.datatype (1993),
//! Haiku's translators (2002), stb_image (2006).

use crate::{tr, Shell, VOLUMES};
use neo_gfx::thumb::{self, Thumb, SIDE};
use neo_rt::println;

/// Biggest photo read (bytes).
const MAX_IN: usize = 16 << 20;

/// A block of memory from the kernel (pages shared with nobody), kept for
/// as long as Neo DOS runs.
pub(crate) fn block(slot: usize, bytes: usize) -> Option<&'static mut [u8]> {
    static mut AT: [(usize, usize); 8] = [(0, 0); 8];
    let at = unsafe { &mut (*core::ptr::addr_of_mut!(AT))[slot] };
    if at.1 < bytes {
        if at.0 != 0 {
            let _ = neo_rt::unmap(at.0 as *const u8);
        }
        let pages = bytes.div_ceil(4096) as u64;
        let p = neo_rt::share(pages).and_then(neo_rt::map_device).ok()? as usize;
        *at = (p, pages as usize * 4096);
    }
    Some(unsafe { core::slice::from_raw_parts_mut(at.0 as *mut u8, at.1) })
}

pub(crate) fn band_buf(w: usize) -> Option<&'static mut [u32]> {
    let b = block(1, w * 16 * 4)?;
    Some(unsafe { core::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut u32, w * 16) })
}

fn say(e: neo_jpeg::Error) -> neo_rt::lang::Txt {
    let (sr, en) = e.words();
    tr(sr, en)
}

/// The thumbnail of a JPEG photo (a box filter over each band); returns
/// the photo's size.
pub fn thumb_from(data: &[u8], out: &mut Thumb) -> Result<(usize, usize), neo_jpeg::Error> {
    let head = neo_jpeg::info(data)?;
    let (tw, th) = thumb::fit(head.width, head.height);
    if tw == 0 {
        return Err(neo_jpeg::Error::Damaged("empty"));
    }
    let band = band_buf(head.width).ok_or(neo_jpeg::Error::TooBig)?;
    // Sums per thumbnail pixel: r, g, b and how many.
    static mut SUMS: [[u32; 4]; SIDE * SIDE] = [[0; 4]; SIDE * SIDE];
    let sums = unsafe { &mut *core::ptr::addr_of_mut!(SUMS) };
    for s in sums.iter_mut() {
        *s = [0; 4];
    }
    let (w, h) = (head.width, head.height);
    neo_jpeg::decode(data, band, |y0, rows, px| {
        for r in 0..rows {
            let ty = (y0 + r) * th / h;
            for (x, &p) in px[r * w..(r + 1) * w].iter().enumerate() {
                let s = &mut sums[ty * SIDE + x * tw / w];
                s[0] += p >> 16 & 0xFF;
                s[1] += p >> 8 & 0xFF;
                s[2] += p & 0xFF;
                s[3] += 1;
            }
        }
    })?;
    out.w = tw;
    out.h = th;
    for y in 0..th {
        for x in 0..tw {
            let s = sums[y * SIDE + x];
            let n = s[3].max(1);
            out.px[y * SIDE + x] = (s[0] / n) << 16 | (s[1] / n) << 8 | s[2] / n;
        }
    }
    Ok((w, h))
}

/// For DATATYPE: the photo's size and sampling, when the frame header is
/// in `head` (a big EXIF block puts it later; then None).
pub fn describe(head: &[u8]) -> Option<(usize, usize, &'static str, bool)> {
    let i = neo_jpeg::info(head).ok()?;
    Some((i.width, i.height, sampling(i), i.progressive))
}

fn sampling(i: neo_jpeg::Info) -> &'static str {
    match (i.components, i.sampling) {
        (1, _) => "grey",
        (_, (1, 1)) => "4:4:4",
        (_, (2, 1)) => "4:2:2",
        (_, (2, 2)) => "4:2:0",
        (_, (1, 2)) => "4:4:0",
        _ => "?",
    }
}

/// The test photo (64 x 48, 4:2:0, made by libjpeg) and what libjpeg
/// decodes it to.
const TEST_JPG: &[u8] = include_bytes!("../../neo-jpeg/tests/data/c420.jpg");
const TEST_RGB: &[u8] = include_bytes!("../../neo-jpeg/tests/data/c420.rgb");

/// JPEG TEST: the test photo decoded and compared with libjpeg, its
/// thumbnail made, and the photo written to RAM:test.jpg to try.
fn self_test() {
    let Some(band) = band_buf(64) else { return };
    let (mut err, mut worst, mut count) = (0u64, 0i32, 0usize);
    let r = neo_jpeg::decode(TEST_JPG, band, |y0, rows, px| {
        for (i, &p) in px[..rows * 64].iter().enumerate() {
            let at = (y0 * 64 + i) * 3;
            for (k, sh) in [16u32, 8, 0].iter().enumerate() {
                let d = ((p >> sh) & 255) as i32 - TEST_RGB[at + k] as i32;
                err += d.unsigned_abs() as u64;
                worst = worst.max(d.abs());
            }
            count += 1;
        }
    });
    let mean10 = err * 10 / (count.max(1) as u64 * 3);
    let ok = r.is_ok() && count == 64 * 48 && mean10 < 40;
    println!(
        "JPEG TEST: 64 x 48, 4:2:0; {} {}.{}, {} {} ({})",
        tr("prosečna razlika od libjpeg-a", "mean difference from libjpeg"),
        mean10 / 10,
        mean10 % 10,
        tr("najveća", "largest"),
        worst,
        if ok { "OK" } else { "WRONG" }
    );
    static mut T: Thumb = Thumb { w: 0, h: 0, px: [0; SIDE * SIDE] };
    let t = unsafe { &mut *core::ptr::addr_of_mut!(T) };
    let thumb_ok = thumb_from(TEST_JPG, t).is_ok() && (t.w, t.h) == (64, 48);
    println!("  {} {} x {} ({})", tr("Sličica:", "Thumbnail:"), t.w, t.h, if thumb_ok { "OK" } else { "WRONG" });
    // Damaged on purpose: refused, never shown half-read.
    let mut bad = [0u8; 2048];
    let n = TEST_JPG.len().min(bad.len());
    bad[..n].copy_from_slice(&TEST_JPG[..n]);
    let refused = neo_jpeg::decode(&bad[..n / 2], band, |_, _, _| {}).is_err();
    println!(
        "  {} ({})",
        tr("Pola fajla: odbijeno, ne prikazuje se napola.", "Half a file: refused, not shown half-read."),
        if refused { "OK" } else { "WRONG" }
    );
    let mut out = [0u8; 4096];
    let name = "test.jpg";
    out[..name.len()].copy_from_slice(name.as_bytes());
    out[name.len()..name.len() + TEST_JPG.len()].copy_from_slice(TEST_JPG);
    if neo_rt::put(VOLUMES[2].1, &out[..name.len() + TEST_JPG.len()], name.len()).is_ok() {
        println!(
            "  {}",
            tr(
                "Probna fotografija je u RAM:test.jpg (JPEG RAM:test.jpg U RAM:test.qoi).",
                "The test photo is in RAM:test.jpg (JPEG RAM:test.jpg TO RAM:test.qoi)."
            )
        );
    }
}

/// JPEG <file> [TO <file.qoi>] | TEST.
pub fn command(shell: &Shell, arg: &str) {
    if arg.trim().eq_ignore_ascii_case("test") || arg.trim().eq_ignore_ascii_case("proba") {
        self_test();
        return;
    }
    let mut words = arg.split_whitespace();
    let Some(name) = words.next() else {
        println!("JPEG <{}> [TO <{}.qoi>]", tr("fajl", "file"), tr("fajl", "file"));
        return;
    };
    let to = match (words.next(), words.next()) {
        (Some(t), Some(file)) if t.eq_ignore_ascii_case("to") || t.eq_ignore_ascii_case("u") => Some(file),
        (None, _) => None,
        _ => {
            println!("JPEG <{}> [TO <{}.qoi>]", tr("fajl", "file"), tr("fajl", "file"));
            return;
        }
    };
    let Some(input) = block(0, MAX_IN) else {
        println!("JPEG: {}", tr("nema memorije.", "no memory."));
        return;
    };
    let Some(n) = shell.read_all(name, input) else {
        crate::no_file(name);
        return;
    };
    if n == input.len() {
        println!("JPEG: {} {}", name, tr("je veći od 16 MiB.", "is larger than 16 MiB."));
        return;
    }
    let data = &input[..n];
    let head = match neo_jpeg::info(data) {
        Ok(h) => h,
        Err(e) => {
            println!("JPEG {}: {}", name, say(e));
            return;
        }
    };
    println!(
        "JPEG {}: {} x {}, {}, {} ({} {}; {} {})",
        name,
        head.width,
        head.height,
        sampling(head),
        if head.progressive { tr("progresivni", "progressive") } else { tr("osnovni", "baseline") },
        n,
        tr("bajtova", "bytes"),
        neo_jpeg::ALIAS,
        neo_jpeg::VERSION
    );
    let Some(to) = to else {
        // Decode once to say whether every block reads.
        let Some(band) = band_buf(head.width) else { return };
        let (t0, hz) = crate::ticks();
        match neo_jpeg::decode(data, band, |_, _, _| {}) {
            Ok(_) => println!(
                "  {} {} ms.",
                tr("Cela slika se čita, dekodirana za", "The whole picture reads, decoded in"),
                (crate::ticks().0 - t0) * 1000 / hz
            ),
            Err(e) => println!("  {}", say(e)),
        }
        return;
    };
    let Some((v, path)) = shell.resolve(to) else {
        println!("{}: {}", to, tr("nema takvog diska.", "no such volume."));
        return;
    };
    // QOI: 14 header + at most 5 bytes a pixel + 8 end; the name first.
    let room = 128 + 14 + head.width * head.height * 4 + 8 + head.width * head.height / 64 * 4;
    let Some(out) = block(2, room + 4096) else {
        println!("JPEG: {}", tr("nema memorije za QOI.", "no memory for the QOI."));
        return;
    };
    let name_len = path.len().min(100);
    out[..name_len].copy_from_slice(&path.as_bytes()[..name_len]);
    let Some(band) = band_buf(head.width) else { return };
    let mut q = neo_jpeg::qoi::QoiWriter::new(&mut out[name_len..], head.width as u32, head.height as u32);
    let w = head.width;
    let r = neo_jpeg::decode(data, band, |_, rows, px| {
        for &p in &px[..rows * w] {
            q.pixel(p);
        }
    });
    if let Err(e) = r {
        println!("JPEG {}: {}", name, say(e));
        return;
    }
    let Some(len) = q.finish() else {
        println!("JPEG: {}", tr("QOI ne staje u memoriju.", "the QOI does not fit in memory."));
        return;
    };
    match neo_rt::put(VOLUMES[v].1, &out[..name_len + len], name_len) {
        Ok(_) => {
            println!("  {} {} ({} {}).", tr("Upisano kao QOI:", "Written as QOI:"), to, len, tr("bajtova", "bytes"))
        }
        Err(e) => Shell::say_write_error(path, e),
    }
}

/// LOOK PHOTO <file.jpg> (step 1311, first part): the ten colours of a
/// look drawn from a photo (the top and bottom of the picture for the
/// backdrop, its most lively colour for the accent, the title's ink by
/// contrast), written through Theme Central as DH0:central.theme.
/// Inspired by: Material You (Android 12, 2021), the Windows 10 accent
/// colour from the background (2015).
pub fn look_from_photo(shell: &Shell, file: &str) {
    let file = file.trim();
    if file.is_empty() {
        println!("LOOK PHOTO <{}.jpg>", tr("slika", "picture"));
        return;
    }
    let Some(input) = block(0, MAX_IN) else { return };
    let Some(n) = shell.read_all(file, input) else {
        crate::no_file(file);
        return;
    };
    static mut T: Thumb = Thumb { w: 0, h: 0, px: [0; SIDE * SIDE] };
    let t = unsafe { &mut *core::ptr::addr_of_mut!(T) };
    if let Err(e) = thumb_from(&input[..n], t) {
        println!("{}: {}", file, say(e));
        return;
    }
    let (w, h) = (t.w.max(1), t.h.max(1));
    let avg = |y0: usize, y1: usize| -> u32 {
        let (mut r, mut g, mut b, mut c) = (0u32, 0u32, 0u32, 0u32);
        for y in y0..y1 {
            for x in 0..w {
                let p = t.px[y * SIDE + x];
                r += p >> 16 & 0xFF;
                g += p >> 8 & 0xFF;
                b += p & 0xFF;
                c += 1;
            }
        }
        let c = c.max(1);
        (r / c) << 16 | (g / c) << 8 | b / c
    };
    let (top, bottom) = (avg(0, h / 2), avg(h / 2, h));
    // The most lively colour: the largest spread between channels, not
    // too dark and not too light.
    let mut accent = 0x3366AAu32;
    let mut best = 0;
    for y in 0..h {
        for x in 0..w {
            let p = t.px[y * SIDE + x];
            let (r, g, b) = (p >> 16 & 0xFF, p >> 8 & 0xFF, p & 0xFF);
            let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
            if hi - lo > best && hi > 60 && lo < 200 {
                best = hi - lo;
                accent = p;
            }
        }
    }
    let mix = |a: u32, b: u32, k: u32| -> u32 {
        let ch = |s: u32| ((a >> s & 0xFF) * (16 - k) + (b >> s & 0xFF) * k) / 16;
        ch(16) << 16 | ch(8) << 8 | ch(0)
    };
    let luma = |p: u32| ((p >> 16 & 0xFF) * 299 + (p >> 8 & 0xFF) * 587 + (p & 0xFF) * 114) / 1000;
    // Step 1311: the contrast check (WCAG 2): the accent must stand out
    // from the page at least 3:1, so it is darkened step by step if not.
    let lin = |c: u32| -> f32 {
        let v = c as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            // (v + 0.055) / 1.055 to the power 2.4, close enough by v^2.2.
            let x = (v + 0.055) / 1.055;
            x * x * (0.8 + 0.2 * x)
        }
    };
    let lum = |p: u32| 0.2126 * lin(p >> 16 & 0xFF) + 0.7152 * lin(p >> 8 & 0xFF) + 0.0722 * lin(p & 0xFF);
    let ratio = |a: u32, b: u32| {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    };
    let mut darker = 0;
    while ratio(accent, 0xF8F8F4) < 3.0 && darker < 12 {
        accent = mix(accent, 0x000000, 3);
        darker += 1;
    }
    if darker > 0 {
        println!(
            "{}",
            tr("Naglasak potamnjen da se čita (kontrast 3:1).", "The accent made darker so it reads (contrast 3:1).")
        );
    }
    let title_ink = if luma(accent) < 140 { 0xFFFFFF } else { 0x111111 };
    let colours = [
        top,
        bottom,
        mix(accent, 0xFFFFFF, 13),
        0xF8F8F4,
        0x111111,
        0x666666,
        mix(accent, 0x000000, 6),
        accent,
        accent,
        title_ink,
    ];
    let mut line = neo_rt::lang::Txt::new();
    for c in colours.iter() {
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:06X} ", c));
    }
    println!("{} {}: {}", tr("Boje iz slike", "Colours from the picture"), file, line);
    crate::looks::theme_central(shell, line.as_str());
}
