//! FONTS / FONTOVI (step 631, first part): what a TrueType or OpenType
//! font is and whether it carries every Serbian letter, Latin and
//! Cyrillic, read with neo-font.library (alias diskfont.library).
//! `FONTS <file.ttf>`; the base fonts (DejaVu, Liberation) in `FONTS:`
//! and their drawing on the desk come in the next part.
//!
//! Inspired by: FONTS: and diskfont.library (AmigaOS, 1985), fontconfig's
//! fc-query (2000s).

use crate::{tr, Shell};
use neo_rt::println;

pub fn command(shell: &Shell, arg: &str) {
    let file = arg.trim();
    if file.is_empty() {
        println!(
            "{}",
            tr(
                "FONTOVI <fajl.ttf>: ime, stil, broj znakova i da li font ima sva srpska slova (latinica i ćirilica). Osnovni fontovi DejaVu i Liberation u FONTS: dolaze u sledećem delu koraka 631.",
                "FONTS <file.ttf>: the name, style, number of glyphs and whether the font has every Serbian letter (Latin and Cyrillic). The base fonts DejaVu and Liberation in FONTS: come in the next part of step 631."
            )
        );
        return;
    }
    let Some(buf) = crate::printing::block(1, 4 << 20) else {
        println!("{}", tr("Nema memorije.", "No memory."));
        return;
    };
    let Some(n) = shell.read_all(file, buf) else {
        crate::no_file(file);
        return;
    };
    let f = match neo_font::Font::parse(&buf[..n]) {
        Ok(f) => f,
        Err(e) => {
            println!("FONTS: {}: {}", file, e.text());
            return;
        }
    };
    let (mut a, mut b, mut c) = ([0u8; 96], [0u8; 64], [0u8; 96]);
    println!(
        "{}: {} {}, {}, {} {}, {} KB",
        file,
        f.name(1, &mut a),
        f.name(2, &mut b),
        f.outlines,
        f.glyphs,
        tr("znakova", "glyphs"),
        n / 1024
    );
    let v = f.name(5, &mut c);
    if !v.is_empty() {
        println!("  {}", v);
    }
    let mut miss = ['\0'; 16];
    let k = neo_font::missing_serbian(&f, &mut miss);
    if k == 0 {
        println!(
            "  {}",
            tr("Ima sva srpska slova, latinicu i ćirilicu.", "Has every Serbian letter, Latin and Cyrillic.")
        );
    } else {
        let mut t = neo_rt::lang::Txt::new();
        for ch in &miss[..k.min(16)] {
            let mut e = [0u8; 4];
            t.push(ch.encode_utf8(&mut e));
            t.push(" ");
        }
        println!("  {} {} {}", tr("Nedostaje", "Missing"), k, tr("srpskih slova:", "Serbian letters:"));
        println!("  {}", t.as_str());
    }
}
