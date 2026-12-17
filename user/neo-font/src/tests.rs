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
