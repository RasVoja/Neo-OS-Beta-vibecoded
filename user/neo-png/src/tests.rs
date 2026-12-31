extern crate std;
use super::*;
use std::vec;
use std::vec::Vec;

fn check(png: &[u8], rgb: &[u8]) {
    let i = info(png).unwrap();
    assert_eq!((i.width, i.height), (23, 17));
    let mut room = vec![0u8; i.need(png.len())];
    let (mut row, mut got) = ([0u32; 64], Vec::new());
    decode(png, &mut room, &mut row, &mut |y, r| {
        assert_eq!((y * 23 * 3, r.len()), (got.len(), 23));
        r.iter().for_each(|p| got.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
    })
    .unwrap();
    assert_eq!(got, rgb);
}

macro_rules! same {
    ($($name:ident)*) => { $(
        #[test]
        fn $name() {
            check(
                include_bytes!(concat!("../tests/data/", stringify!($name), ".png")),
                include_bytes!(concat!("../tests/data/", stringify!($name), ".rgb")),
            );
        }
    )* };
}
same!(rgba rgb grey la one pal);

#[test]
fn bad_files_say_so() {
    let png = include_bytes!("../tests/data/rgb.png");
    let mut room = vec![0u8; 8192];
    let mut row = [0u32; 64];
    assert_eq!(info(b"JFIF"), Err(Error::NotPng));
    assert_eq!(decode(png, &mut room[..100], &mut row, &mut |_, _| {}), Err(Error::TooBig));
    // Every cut and every changed byte ends in an answer, not in a crash.
    for n in 0..png.len() {
        let _ = decode(&png[..n], &mut room, &mut row, &mut |_, _| {});
        let mut d = png.to_vec();
        d[n] ^= 0x5A;
        if info(&d).is_ok_and(|i| i.need(d.len()) <= room.len()) {
            let _ = decode(&d, &mut room, &mut row, &mut |_, _| {});
        }
    }
}
