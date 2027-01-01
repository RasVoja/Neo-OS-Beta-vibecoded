//! Host tests: the fonts of the build machine when it has them (DejaVu
//! and Liberation are on Ubuntu and on GitHub's runners).
extern crate std;
use super::*;

fn load(path: &str) -> Option<std::vec::Vec<u8>> {
    std::fs::read(path).ok()
}

#[test]
fn dejavu_and_liberation_carry_serbian() {
    let fonts = [
        ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "DejaVu Sans"),
        ("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", "DejaVu Sans Mono"),
        ("/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf", "Liberation Sans"),
        ("/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf", "Liberation Serif"),
    ];
    let mut seen = 0;
    for (path, family) in fonts {
        let Some(data) = load(path) else { continue };
        seen += 1;
        let f = Font::parse(&data).unwrap();
        let mut b = [0u8; 128];
        assert_eq!(f.name(1, &mut b), family);
        assert!(f.glyphs > 500, "{} glyphs", f.glyphs);
        let mut miss = ['\0'; 16];
        let n = missing_serbian(&f, &mut miss);
        assert_eq!(n, 0, "{} lacks {:?}", family, &miss[..n.min(16)]);
        assert_ne!(f.glyph('Ђ'), f.glyph('Ћ'));
        assert_eq!(f.glyph('\u{E000}'), 0, "a private-use point has no glyph");
    }
    std::println!("{} fonts checked", seen);
}

#[test]
fn not_a_font() {
    assert_eq!(Font::parse(b"PK\x03\x04").err(), Some(Error::NotFont));
    assert_eq!(Font::parse(b"\0\x01\0\0\0\x09").err(), Some(Error::Short));
}

/// The extra fonts in FONTS: (step 1398) parse, and their missing Serbian
/// letters are counted, so FONTS can warn before one is used for Serbian.
#[test]
fn fonts_assign_extras_parse() {
    let sys = include_bytes!("../../../system/fonts/Sysfont.otf");
    let f = Font::parse(sys).unwrap();
    let mut b = [0u8; 64];
    assert_eq!(f.name(1, &mut b), "Sysfont");
    assert!(f.glyph('A') != 0);
    let mut miss = ['\0'; 16];
    assert!(missing_serbian(&f, &mut miss) > 0, "Sysfont has no Cyrillic");
    let chi = include_bytes!("../../../system/fonts/ChiKareGo2.ttf");
    let f = Font::parse(chi).unwrap();
    assert_eq!(f.name(1, &mut b), "ChiKareGo2");
    assert!(f.glyph('A') != 0);
    assert!(missing_serbian(&f, &mut miss) > 0, "ChiKareGo2 has no Serbian letters");
}

/// Letters from the fonts that ship, drawn, looked at and made smaller.
#[test]
fn letters_are_drawn_and_a_small_font_has_them() {
    extern crate std;
    use crate::draw::*;
    use std::{println, vec, vec::Vec};
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../system/fonts/");
    for name in ["PTF55F.ttf", "NotoSans-Regular.ttf", "Caladea-Regular.ttf", "JetBrainsMono-Regular.ttf"] {
        let d = std::fs::read(std::format!("{dir}{name}")).unwrap();
        let face = Face::new(Font::parse(&d).unwrap()).unwrap();
        let mut room = vec![0i32; 64 * 1024];
        let mut out = vec![0u8; 64 * 1024];
        let cut = Cut { size: 32 * 64, ..Cut::default() };
        let ink = |b: &[u8]| b.iter().map(|x| *x as u32).sum::<u32>() / 255;
        for ch in ['H', 'o', 'š', 'g'] {
            let s = face.draw(face.font.glyph(ch), cut, &mut room, &mut out).unwrap();
            let all = &out[..(s.w * s.h) as usize];
            println!("{name} {ch} {s:?} ink {}", ink(all));
            for r in all.chunks(s.w as usize) {
                println!(
                    "{}",
                    r.iter().map(|v| b" .:+*#@@"[(*v / 32) as usize] as char).collect::<std::string::String>()
                );
            }
            assert!(ink(all) > 40, "{name} {ch}");
            // Something white is left in the box, and its edge is empty.
            assert!(all.iter().any(|v| *v == 0) && all.iter().any(|v| *v == 255));
            let (n, y) = (ink(all), s.y);
            let s = face.draw(face.font.glyph(ch), Cut { bold: true, ..cut }, &mut room, &mut out).unwrap();
            assert!(ink(&out[..(s.w * s.h) as usize]) > n && s.y == y);
            assert!(face.draw(face.font.glyph(ch), Cut { slant: true, ..cut }, &mut room, &mut out).is_some());
        }
        let mut used = std::boxed::Box::new(Used::NEW);
        let text = "Šćepan";
        text.chars().for_each(|c| used.add(face.font.glyph(c)));
        let mut small = vec![0u8; d.len()];
        let n = subset(&face, &mut used, &mut small).unwrap();
        assert!(n < d.len() / 3, "{name} {n} of {}", d.len());
        std::fs::write(std::format!("{}/small-{name}", std::env::temp_dir().display()), &small[..n]).unwrap();
        // The copy has no cmap, so it is read by its tables alone.
        let t = |tag: &[u8; 4], d: &[u8]| -> Vec<u8> {
            let k = (0..9).find(|k| d.get(12 + 16 * k..16 + 16 * k) == Some(tag)).unwrap();
            let a = be32(d, 12 + 16 * k + 8).unwrap() as usize;
            d[a..a + be32(d, 12 + 16 * k + 12).unwrap() as usize].to_vec()
        };
        let (loca, glyf) = (t(b"loca", &small), t(b"glyf", &small));
        let g = face.font.glyph('S') as usize;
        let at = be32(&loca, 4 * g).unwrap() as usize;
        assert!(be32(&loca, 4 * g + 4).unwrap() as usize <= glyf.len() && at < glyf.len());
    }
}

/// Step 1687: pairs, fi and the Serbian italic letters, from the fonts
/// that ship.
#[test]
fn letters_side_by_side() {
    use crate::shape::Shaper;
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../system/fonts/");
    let read = |n: &str| std::fs::read(std::format!("{dir}{n}.ttf")).unwrap();
    for name in [
        "NotoSerif-Regular",
        "NotoSans-Italic",
        "PTF55F",
        "NeoVukSans-Italic",
        "NeoPressSerif-Regular",
        "Carlito-Regular",
    ] {
        let d = read(name);
        let f = Font::parse(&d).unwrap();
        let s = Shaper::new(&f);
        let g = |c| f.glyph(c);
        assert!(s.pair(g('A'), g('V')) < 0, "{name}: A V {}", s.pair(g('A'), g('V')));
        assert_eq!(s.pair(g('n'), g('n')), 0, "{name}");
    }
    for name in ["NotoSerif-Regular", "PTF55F", "NeoVukSerif-Italic", "NeoVukSans-BoldItalic"] {
        let d = read(name);
        let f = Font::parse(&d).unwrap();
        let (got, n) = Shaper::new(&f).grown(&[f.glyph('f'), f.glyph('i'), f.glyph('x')]).unwrap();
        assert!(n == 2 && got != f.glyph('f') && got != 0, "{name}");
        assert_eq!(Shaper::new(&f).grown(&[f.glyph('f'), f.glyph('x')]), None);
    }
    for name in
        ["NotoSerif-Italic", "NotoSans-Italic", "NeoPressSerif-Italic", "NeoVukSerif-Italic", "NeoVukSans-BoldItalic"]
    {
        let d = read(name);
        let f = Font::parse(&d).unwrap();
        let s = Shaper::new(&f);
        for c in "гдпт".chars() {
            assert_ne!(s.serbian(f.glyph(c)), f.glyph(c), "{name} {c}");
        }
        assert_eq!(s.serbian(f.glyph('ж')), f.glyph('ж'));
        let face = crate::draw::Face::new(f).unwrap();
        let mut parts = 0;
        face.outline(s.serbian(f.glyph('т')), &mut |_| parts += 1);
        assert!(parts > 10, "{name}: an empty т");
    }
    // A font for code keeps every sign apart.
    let d = read("JetBrainsMono-Regular");
    assert_eq!(Shaper::new(&Font::parse(&d).unwrap()).has(), (false, false, false));
    // Broken tables say nothing, and nothing falls.
    let d = read("NotoSerif-Italic");
    for cut in (0..d.len()).step_by(997) {
        let Ok(f) = Font::parse(&d[..cut]) else { continue };
        let s = Shaper::new(&f);
        let _ = (s.pair(40, 60), s.grown(&[70, 73]), s.serbian(600));
    }
}
