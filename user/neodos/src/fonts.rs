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
                "FONTOVI <fajl.ttf>: ime, stil, broj znakova i da li font ima sva srpska slova (latinica i ćirilica). U FONTS: su Sysfont i ChiKareGo2 (FONTOVI FONTS:Sysfont.otf); osnovni fontovi DejaVu i Liberation dolaze u sledećem delu koraka 631.",
                "FONTS <file.ttf>: the name, style, number of glyphs and whether the font has every Serbian letter (Latin and Cyrillic). FONTS: has Sysfont and ChiKareGo2 (FONTS FONTS:Sysfont.otf); the base fonts DejaVu and Liberation come in the next part of step 631."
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
    // FONTS: keeps the bigger fonts packed as raw deflate (`.z`, step
    // 1398) so BOOT: stays small; they are unpacked here, as TESTER does.
    let mut data: &[u8] = &buf[..n];
    if file.len() > 2 && file[file.len() - 2..].eq_ignore_ascii_case(".z") {
        let Some(out) = crate::printing::block(2, 4 << 20) else {
            println!("{}", tr("Nema memorije.", "No memory."));
            return;
        };
        match neo_zip::inflate::inflate(&buf[..n], out) {
            Ok(k) => data = &out[..k],
            Err(_) => {
                println!("FONTS: {}: {}", file, tr("ne mogu da ga raspakujem", "cannot unpack it"));
                return;
            }
        }
    }
    let n = data.len();
    let f = match neo_font::Font::parse(data) {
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
