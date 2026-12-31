//! Host tests: pictures made by Pillow (libjpeg) decoded here and
//! compared with what libjpeg gives, pixel by pixel.

use super::*;

fn check(name: &str, w: usize, h: usize) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/");
    let jpg = std::fs::read(format!("{}{}.jpg", dir, name)).unwrap();
    let want = std::fs::read(format!("{}{}.rgb", dir, name)).unwrap();
    let mut band = vec![0u32; w * 16];
    let mut got = vec![0u32; w * h];
    let info = decode(&jpg, &mut band, |y, rows, px| got[y * w..(y + rows) * w].copy_from_slice(px)).unwrap();
    assert_eq!((info.width, info.height), (w, h));
    let mut err = 0u64;
    let mut worst = 0i32;
    for i in 0..w * h {
        for (k, s) in [16, 8, 0].iter().enumerate() {
            let a = ((got[i] >> s) & 255) as i32;
            let b = want[i * 3 + k] as i32;
            err += (a - b).unsigned_abs() as u64;
            worst = worst.max((a - b).abs());
        }
    }
    let mean = err as f64 / (w * h * 3) as f64;
    // libjpeg upsamples chroma smoothly, Neo repeats it: small differences.
    assert!(mean < 4.0, "{}: mean difference {} (worst {})", name, mean, worst);
}

#[test]
fn colour_420() {
    check("c420", 64, 48);
}
#[test]
fn colour_444() {
    check("c444", 64, 48);
}
#[test]
fn colour_422() {
    check("c422", 64, 48);
}
#[test]
fn grey() {
    check("grey", 64, 48);
}
#[test]
fn odd_size() {
    check("odd", 61, 45);
}
#[test]
fn restart_markers() {
    check("restart", 64, 48);
}
#[test]
fn progressive_refused() {
    let jpg = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/prog.jpg")).unwrap();
    let i = info(&jpg).unwrap();
    assert!(i.progressive);
    let mut band = vec![0u32; 64 * 16];
    assert_eq!(decode(&jpg, &mut band, |_, _, _| {}), Err(Error::Progressive));
}
#[test]
fn qoi_round_trip_header() {
    let mut out = vec![0u8; 4096];
    let mut q = qoi::QoiWriter::new(&mut out, 4, 2);
    for p in [0, 0, 0x102030, 0x102030, 0xFFFFFF, 0x112131, 0, 0] {
        q.pixel(p);
    }
    let n = q.finish().unwrap();
    assert_eq!(&out[..4], b"qoif");
    assert_eq!(&out[n - 8..n], &[0, 0, 0, 0, 0, 0, 0, 1]);
}
/// Generalka (step 765): damaged pictures never crash the decoder.
#[test]
fn fuzz_damaged() {
    let jpg = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/c420.jpg")).unwrap();
    let mut seed = 12345u32;
    let mut band = vec![0u32; 64 * 16];
    for round in 0..2000 {
        let mut d = jpg.clone();
        for _ in 0..1 + round % 8 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let at = seed as usize % d.len();
            d[at] = (seed >> 8) as u8;
        }
        if round % 5 == 0 {
            d.truncate(seed as usize % d.len());
        }
        let _ = decode(&d, &mut band, |_, _, _| {});
    }
}

#[test]
fn cut_short_is_refused() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/");
    let jpg = std::fs::read(format!("{}c420.jpg", dir)).unwrap();
    let mut band = vec![0u32; 64 * 16];
    for cut in [jpg.len() / 2, jpg.len() - 200] {
        assert!(decode(&jpg[..cut], &mut band, |_, _, _| {}).is_err(), "cut at {}", cut);
    }
    // The whole file still decodes.
    assert!(decode(&jpg, &mut band, |_, _, _| {}).is_ok());
}

/// `cargo test --release -p neo-jpeg -- --ignored --nocapture speed`
#[test]
#[ignore]
fn speed() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/");
    for name in ["c420", "c444"] {
        let jpg = std::fs::read(format!("{}{}.jpg", dir, name)).unwrap();
        let i = info(&jpg).unwrap();
        let mut band = vec![0u32; i.width * 16];
        let t = std::time::Instant::now();
        let mut n = 0;
        while t.elapsed().as_millis() < 300 {
            decode(std::hint::black_box(&jpg), &mut band, |_, _, px| {
                std::hint::black_box(px);
            })
            .unwrap();
            n += 1;
        }
        println!("{name}: {:.1} Mpx/s", (n * i.width * i.height) as f64 / t.elapsed().as_secs_f64() / 1e6);
    }
}

/// The pictures stay the same to the last bit as before step 1479 (a sum
/// over the pixels, taken with the code of round 96).
#[test]
fn the_same_pixels_as_before() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/");
    let mut sums = std::vec::Vec::new();
    for name in ["c420", "c422", "c444", "grey", "odd", "restart"] {
        let jpg = std::fs::read(format!("{}{}.jpg", dir, name)).unwrap();
        let mut band = vec![0u32; info(&jpg).unwrap().width * 16];
        let mut s = 0xCBF2_9CE4_8422_2325u64;
        decode(&jpg, &mut band, |_, _, px| px.iter().for_each(|&p| s = (s ^ p as u64).wrapping_mul(0x100_0000_01B3)))
            .unwrap();
        sums.push(s);
    }
    assert_eq!(sums, WAS);
}
const WAS: [u64; 6] = [
    14372932504985686104,
    2713463030717265973,
    4807025715391313147,
    8056096077003986062,
    4488130895717646503,
    4549158821630233690,
];
