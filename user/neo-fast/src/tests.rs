use super::*;

fn noise(n: usize, seed: u32) -> Vec<u32> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            s ^ s >> 13
        })
        .collect()
}

/// Every path of every job gives the plain path's pixels, at every length
/// and place in memory near the group sizes.
#[test]
fn every_path_gives_the_same_pixels() {
    println!("widest here: {}", widest().name());
    for n in (0..70).chain([1000, 1023]) {
        for shift in 0..3 {
            let (a, b) = (noise(n + shift, 7), noise(n + shift, 99));
            let (a, b) = (&a[shift..], &b[shift..]);
            for p in [Path::Sse2, Path::Avx2] {
                let run = |f: &dyn Fn(Path, &mut [u32])| {
                    let (mut x, mut y) = (b.to_vec(), b.to_vec());
                    f(Path::Plain, &mut x);
                    f(p, &mut y);
                    assert_eq!(x, y, "{} n={n} shift={shift}", p.name());
                };
                run(&|p, o| fill_with(p, o, 0x80FF_1234));
                for w in [0, 1, 77, 128, 255, 256] {
                    run(&|p, o| mix_with(p, o, a, b, w));
                }
                run(&|p, o| tint_with(p, o, (256, 224, 150)));
                run(&|p, o| tint_with(p, o, (0, 1, 255)));
                run(&|p, o| {
                    let src: Vec<u32> = a.iter().map(|&c| if c % 3 == 0 { 0xFF00FF } else { c }).collect();
                    keyed_with(p, o, &src, 0xFF00FF)
                });
                let cov: Vec<Cover> =
                    (0..n as u32).map(|i| Cover { a: i * 4 / 5, b: (i * 4 / 5 + 1).min(n as u32 - 1) }).collect();
                let share: Vec<u32> = (0..n as u32).map(|i| share_of(i * 51 % 257)).collect();
                run(&|p, o| stretch_with(p, o, a, &cov, &share));
            }
        }
    }
}

#[test]
fn colour_is_the_same_for_every_cb_cr() {
    // Every pair of cb and cr with several y.
    for y0 in [0i16, 16, 90, 128, 200, 255] {
        for cb in -128i16..128 {
            let cr: Vec<i16> = (-128..128).collect();
            let (y, cb) = (vec![y0; 256], vec![cb; 256]);
            let mut plain = vec![0; 256];
            colour_with(Path::Plain, &mut plain, &y, &cb, &cr);
            for p in [Path::Sse2, Path::Avx2] {
                let mut o = vec![0; 256];
                colour_with(p, &mut o, &y, &cb, &cr);
                assert_eq!(plain, o, "{}", p.name());
            }
        }
    }
}

#[test]
fn an_index_past_the_source_is_safe() {
    let src = [1u32, 2, 3];
    let mut out = [9u32; 16];
    stretch(&mut out, &src, &[Cover { a: 7, b: 1 << 30 }; 16], &[share_of(0); 16]);
    assert_eq!(out, [0; 16]);
}

#[test]
fn choices_travel_in_one_number() {
    choose(Job::Mix, Some(Path::Plain));
    choose(Job::Tint, Some(Path::Sse2));
    let v = pack();
    choose(Job::Mix, None);
    unpack(v);
    assert_eq!((path(Job::Mix), pack()), (Path::Plain, v));
    unpack(0xFFF);
    assert_eq!(path(Job::Mix), widest());
}

/// `cargo test --release -p neo-fast -- --ignored --nocapture speed`
#[test]
#[ignore]
fn speed() {
    let n = 2048;
    let (a, b) = (noise(n, 7), noise(n, 9));
    let mut o = b.clone();
    let cov: Vec<Cover> = (0..n as u32).map(|i| Cover { a: i * 4 / 5, b: i * 4 / 5 + 1 }).collect();
    let share: Vec<u32> = (0..n as u32).map(|i| share_of(i % 257)).collect();
    let y: Vec<i16> = a.iter().map(|&c| (c & 255) as i16).collect();
    let c: Vec<i16> = b.iter().map(|&c| (c & 255) as i16 - 128).collect();
    type F<'a> = Box<dyn Fn(Path, &mut [u32]) + 'a>;
    let jobs: Vec<(&str, F)> = vec![
        ("fill", Box::new(|p, o| fill_with(p, o, 5))),
        ("mix", Box::new(|p, o| mix_with(p, o, &a, &b, 77))),
        ("stretch", Box::new(|p, o| stretch_with(p, o, &a, &cov, &share))),
        ("tint", Box::new(|p, o| tint_with(p, o, (256, 224, 150)))),
        ("keyed", Box::new(|p, o| keyed_with(p, o, &a, 5))),
        ("colour", Box::new(|p, o| colour_with(p, o, &y, &c, &c))),
    ];
    for (name, f) in &jobs {
        for p in PATHS {
            let t = std::time::Instant::now();
            for _ in 0..20_000 {
                f(p, std::hint::black_box(&mut o));
            }
            println!("{name:8} {:6} {:7.0} Mpx/s", p.name(), 20_000.0 * n as f64 / t.elapsed().as_secs_f64() / 1e6);
        }
    }
}

/// The desk at 125 to 300 %: the rows give the pixels the compositor gave
/// before step 1478, when it worked out each one alone.
#[test]
fn a_scaled_picture_is_the_same_as_pixel_by_pixel() {
    let (w, h) = (160i32, 90i32);
    let desk = noise((w * h) as usize, 5);
    for sc in [125, 150, 175, 200, 300] {
        let (sw, sh) = (w * sc / 100, h * sc / 100);
        let cov: Vec<Cover> =
            (0..sw).map(|x| cover(x, sc, w)).map(|c| Cover { a: c.0 as u32, b: c.1 as u32 }).collect();
        let share: Vec<u32> = (0..sw).map(|x| share_of(cover(x, sc, w).2)).collect();
        for part in [0..sw as usize, 13..101] {
            let n = part.len();
            let (mut a, mut b, mut out) = (vec![0; n], vec![0; n], vec![0; n]);
            let mut held = NO_ROWS;
            for oy in 7..sh {
                let row = |y: i32| &desk[(y * w) as usize..][..w as usize];
                let tables = (&cov[part.clone()], &share[part.clone()]);
                scaled_row(&mut out, (&mut a, &mut b), &mut held, (oy, sc, h), &row, tables);
                for (k, ox) in part.clone().enumerate() {
                    let px = |x: i32, y: i32| desk[(y * w + x) as usize];
                    let (xa, xb, wx) = cover(ox as i32, sc, w);
                    let (ya, yb, wy) = cover(oy, sc, h);
                    let was = if sc % 100 == 0 {
                        px(ox as i32 * 100 / sc, oy * 100 / sc)
                    } else {
                        mix1(mix1(px(xa, ya), px(xb, ya), wx), mix1(px(xa, yb), px(xb, yb), wx), wy)
                    };
                    assert_eq!(out[k], was, "{sc} % at {ox}, {oy}");
                }
            }
        }
    }
}
