//! neo-disc.library (alias `cdrom.library`): disc images for Neo, steps
//! 869 and 870. Writing an ISO 9660 + Joliet image from a folder, finding
//! the sectors in BIN, IMG, MDF and NRG images, the volume's name and
//! files, what kind of disc it is (data, DVD-Video titles and chapters,
//! Blu-ray, VCD, AVCHD), and SHA-256 to check an image against its sum.
//! No copy protection is broken or skipped (no CSS, no AACS keys): a
//! protected disc is named as such.
//!
//! Inspired by: mkisofs and isoinfo (cdrtools, Jörg Schilling, 1990s),
//! Toast (Astarte and Roxio, Mac, 1990s), lsdvd (Linux, 2003), the
//! CDTV and CD32 trackdisk and cd.device (Commodore, Amiga, 1991).
#![cfg_attr(not(test), no_std)]

pub mod chacha20;
pub mod image;
pub mod iso;
pub mod sha256;

#[cfg(test)]
mod tests {
    use super::image::*;
    use super::iso::*;
    use super::sha256::*;

    #[test]
    fn sha() {
        let d = Sha256::new().finish();
        assert_eq!(&hex(&d)[..16], b"e3b0c44298fc1c14");
        let mut h = Sha256::new();
        h.update(b"ab");
        h.update(b"c");
        assert_eq!(&hex(&h.finish())[..16], b"ba7816bf8f01cfea");
        let big = vec![b'a'; 1_000_000];
        let mut h = Sha256::new();
        for c in big.chunks(777) {
            h.update(c);
        }
        assert_eq!(&hex(&h.finish())[..16], b"cdc76e5c9914fb92");
    }

    fn image() -> Vec<u8> {
        let mut b = Builder::new("Neo test", 1_766_000_000);
        let files: [(&str, &[u8]); 4] = [
            ("README.txt", b"hello"),
            ("muzika/strana a/pesma.wav", &[7u8; 5000]),
            ("muzika/Ćirilica ђ.txt", b"x"),
            ("VIDEO_TS/VIDEO_TS.IFO", &[0u8; 10]),
        ];
        for (p, d) in files.iter() {
            b.add(p, d.len() as u32).unwrap();
        }
        let total = b.plan().unwrap();
        let mut out = vec![0xAAu8; total];
        b.write(&mut out).unwrap();
        for (k, (_, d)) in files.iter().enumerate() {
            let at = b.file_offset(k);
            out[at..at + d.len()].copy_from_slice(d);
        }
        out
    }

    #[test]
    fn iso_round_trip() {
        let img = image();
        if let Ok(p) = std::env::var("NEO_DISC_OUT") {
            std::fs::write(p, &img).unwrap();
        }
        let mut src: &[u8] = &img;
        let l = detect(&mut src).unwrap();
        assert_eq!(l.kind, Kind::Iso);
        let v = Volume::open(&mut src, l).unwrap();
        assert_eq!(v.label(), "NEO_TEST");
        let jr = v.joliet.unwrap();
        let mut names = Vec::new();
        list(&mut src, &l, jr, true, &mut |e| {
            names.push((e.name().to_string(), e.dir));
            true
        });
        assert!(names.contains(&("README.txt".into(), false)));
        assert!(names.contains(&("muzika".into(), true)));
        let m = find(&mut src, &l, jr, true, "muzika").unwrap();
        let c = find(&mut src, &l, (m.at, m.size), true, "Ćirilica ђ.txt").unwrap();
        assert_eq!(c.size, 1);
        let s = find(&mut src, &l, (m.at, m.size), true, "strana a").unwrap();
        let p = find(&mut src, &l, (s.at, s.size), true, "pesma.wav").unwrap();
        assert_eq!(p.size, 5000);
        assert_eq!(img[p.at as usize * 2048 + 4999], 7);
        // The ISO 9660 tree, short names.
        let mut iso = Vec::new();
        list(&mut src, &l, v.root, false, &mut |e| {
            iso.push(e.name().to_string());
            true
        });
        assert!(iso.contains(&"README.TXT".to_string()));
        assert!(iso.contains(&"MUZIKA".to_string()));
        assert_eq!(content(&mut src, &v), Content::DvdVideo { titles: 0, chapters: 0 });
    }

    #[test]
    fn raw_bin() {
        let img = image();
        let mut raw = Vec::new();
        for s in img.chunks(2048) {
            raw.extend_from_slice(&[0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 2, 0, 1]);
            raw.extend_from_slice(s);
            raw.extend_from_slice(&[0u8; 288]);
        }
        let mut src: &[u8] = &raw;
        let l = detect(&mut src).unwrap();
        assert_eq!(l.kind, Kind::Raw2352 { data: 16 });
        assert_eq!(l.sectors(raw.len() as u64), (img.len() / 2048) as u64);
        let v = Volume::open(&mut src, l).unwrap();
        assert_eq!(v.label(), "NEO_TEST");
    }

    #[test]
    fn cue_sheet() {
        assert_eq!(cue("FILE \"Igra.bin\" BINARY\n  TRACK 01 MODE1/2352\n"), Some(("Igra.bin", "MODE1/2352")));
    }

    #[test]
    fn garbage_is_safe() {
        // The fuzzing of step 765 in small: no panic on any bytes.
        let mut seed = 12345u32;
        for _ in 0..200 {
            let mut v = vec![0u8; 40_000];
            for b in v.iter_mut() {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                *b = (seed >> 16) as u8;
            }
            v[32769..32774].copy_from_slice(b"CD001");
            v[32768] = 1;
            let mut src: &[u8] = &v;
            if let Some(l) = detect(&mut src) {
                if let Some(vol) = Volume::open(&mut src, l) {
                    list(&mut src, &l, vol.root, false, &mut |_| true);
                    let _ = content(&mut src, &vol);
                }
            }
            let _ = cue(core::str::from_utf8(&v[..100]).unwrap_or("FILE"));
        }
    }

    /// Generalka (step 765): damaged images never panic the reader.
    #[test]
    fn fuzz_never_panics() {
        let base = image();
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for round in 0..2000 {
            let mut img = base.clone();
            for _ in 0..1 + next() % 6 {
                // Mostly the descriptors and directories (sectors 16 to 40).
                let at = if round % 3 == 0 {
                    next() as usize % img.len()
                } else {
                    (16 * 2048 + next() as usize % (24 * 2048)) % img.len()
                };
                img[at] = next() as u8;
            }
            if round % 7 == 0 {
                img.truncate(next() as usize % img.len());
            }
            let mut src: &[u8] = &img;
            let Some(l) = detect(&mut src) else { continue };
            let Some(v) = Volume::open(&mut src, l) else { continue };
            let _ = content(&mut src, &v);
            for (dir, joliet) in [(Some(v.root), false), (v.joliet, true)] {
                let Some(dir) = dir else { continue };
                let mut n = 0;
                list(&mut src, &l, dir, joliet, &mut |_| {
                    n += 1;
                    n < 500
                });
                let _ = find(&mut src, &l, dir, joliet, "muzika");
            }
        }
        let _ = cue("FILE \"x.bin\" BINARY\n  TRACK 01 MODE1/2352\n");
    }
}
