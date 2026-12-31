//! Step 1531: three small files made with ffmpeg (tones of 440 then 660 Hz
//! on the left, twice that on the right) through the three decoders.

use neo_wave::flac::Flac;
use neo_wave::input::Info;
use neo_wave::ogg::{look, Pages};
use neo_wave::opus::Opus;
use neo_wave::vorbis::Vorbis;

/// How much of `hz` there is on one side, as an amplitude in 16 bits.
fn tone(f: &[[i32; 2]], side: usize, hz: f64, rate: u32) -> f64 {
    let (mut a, mut b) = (0f64, 0f64);
    for (i, s) in f.iter().enumerate() {
        let w = std::f64::consts::TAU * hz * i as f64 / rate as f64;
        a += s[side] as f64 / 65536.0 * w.cos();
        b += s[side] as f64 / 65536.0 * w.sin();
    }
    2.0 * a.hypot(b) / f.len() as f64
}

/// The tones where they should be, and not on the other side.
fn check(f: &[[i32; 2]], rate: u32) {
    let part = |from: f64, to: f64| &f[(from * rate as f64) as usize..(to * rate as f64) as usize];
    for (p, hz) in [(part(0.1, 0.4), 440.0), (part(0.7, 1.0), 660.0)] {
        assert!((tone(p, 0, hz, rate) - 9000.0).abs() < 500.0, "{hz} left {}", tone(p, 0, hz, rate));
        assert!((tone(p, 1, 2.0 * hz, rate) - 9000.0).abs() < 500.0, "{hz} right");
        assert!(tone(p, 1, hz, rate) < 200.0 && tone(p, 0, 2.0 * hz, rate) < 200.0, "{hz} crossed");
    }
}

#[test]
fn flac_with_a_cue_sheet() {
    let mut s = &include_bytes!("disc.flac")[..];
    let n = s.len() as u64;
    let mut d = Box::new(Flac::new());
    assert_eq!(d.open(&mut s, n), Some(Info { rate: 22_050, channels: 1, bits: 16, total: 19_845 }));
    assert_eq!(&d.cues[..d.ncues], &[(1, 0), (2, 11_025)]);
    let mut all = vec![[0; 2]; 20_000];
    assert_eq!(d.frames(&mut s, &mut all), 19_845);
    // The second track from its start is the same as in the whole.
    d.seek(&mut s, 11_025);
    let mut second = vec![[0; 2]; 9000];
    assert_eq!(d.frames(&mut s, &mut second), 8820);
    assert_eq!(second[..8820], all[11_025..19_845]);
    assert!((tone(&all[2000..9000], 1, 440.0, 22_050) - 9000.0).abs() < 100.0);
}

#[test]
fn vorbis() {
    let mut s = &include_bytes!("tone.ogg")[..];
    let n = s.len() as u64;
    let want = Info { rate: 44_100, channels: 2, bits: 16, total: 52_920 };
    assert_eq!(look(&mut Pages::new(), &mut s, n), Some((false, want)));
    let mut d = Box::new(Vorbis::new());
    assert_eq!(d.open(&mut s, n), Some(want));
    let mut all = vec![[0; 2]; 60_000];
    assert_eq!(d.frames(&mut s, &mut all), 52_920);
    check(&all[..52_920], 44_100);
}

#[test]
fn opus() {
    let mut s = &include_bytes!("tone.opus")[..];
    let n = s.len() as u64;
    let mut d = Box::new(Opus::new());
    let i = d.open(&mut s, n).unwrap();
    assert_eq!((i.rate, i.channels, i.total), (48_000, 2, 57_600));
    assert_eq!(look(&mut Pages::new(), &mut s, n), Some((true, i)));
    let mut all = vec![[0; 2]; 60_000];
    assert_eq!(d.frames(&mut s, &mut all), 57_600);
    check(&all[..57_600], 48_000);
}
