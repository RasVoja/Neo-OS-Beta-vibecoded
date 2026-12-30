//! `BENCH APPS` (step 845): Neo's speed profiles for GIMP (NeoPhoto),
//! Inkscape and Kdenlive (NeoFilm), worked out from this PC's memory,
//! processors and GPU class. `BENCH APPS SAVE` keeps the profile in
//! ENVARC:appspeed; the Linux box writes it into the three programs'
//! settings when they come (step 727), and *Quick view* opens a large
//! canvas at a lower zoom first on a light PC.
//!
//! Inspired by: Photoshop's Performance preferences (Adobe, 2000s),
//! GIMP's tile cache setting (GIMP, 1990s), Kdenlive's proxy clips (2010s).

use crate::{setenv, tr, KEYBOARD};
use neo_rt::println;

/// Light, Normal or Strong.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tier {
    Light,
    Normal,
    Strong,
}

impl Tier {
    fn word(self) -> &'static str {
        match self {
            Tier::Light => "light",
            Tier::Normal => "normal",
            Tier::Strong => "strong",
        }
    }

    fn names(self) -> (&'static str, &'static str) {
        match self {
            Tier::Light => ("Lagan", "Light"),
            Tier::Normal => ("Običan", "Normal"),
            Tier::Strong => ("Snažan", "Strong"),
        }
    }
}

fn cores() -> u64 {
    let mut buf = [0u8; 4096];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_CPU, &mut buf).unwrap_or(0).min(buf.len());
    let t = core::str::from_utf8(&buf[..n]).unwrap_or("");
    t.split_whitespace().next().and_then(|w| w.parse().ok()).unwrap_or(1).max(1)
}

pub fn apps(arg: &str) {
    let save = arg.split_whitespace().any(|w| w.eq_ignore_ascii_case("save") || w.eq_ignore_ascii_case("sacuvaj"));
    let mib = neo_rt::stats().map(|s| s.ram_frames * 4096 / (1024 * 1024)).unwrap_or(0);
    let cores = cores();
    let class = crate::gfx_record("class");
    let tier = if mib < 7_500 || cores < 4 {
        Tier::Light
    } else if mib >= 30_000 && cores >= 12 && class >= 2 {
        Tier::Strong
    } else {
        Tier::Normal
    };
    let (sr, en) = tier.names();
    println!(
        "{} {} MiB RAM, {} {}, GPU {} {}: {} {}",
        tr("Ovaj računar:", "This PC:"),
        mib,
        cores,
        tr("jezgara", "cores"),
        tr("klasa", "class"),
        class,
        tr("profil", "profile"),
        tr(sr, en)
    );
    // GIMP: a quarter of the memory for tiles (up to 8 GiB), a twentieth
    // for undo (up to 2 GiB), every core, OpenCL from GPU class 2.
    let tiles = (mib / 4).min(8192);
    let undo = (mib / 20).min(2048);
    let threads = cores.min(32);
    println!(
        "  NeoPhoto (GIMP):  {} {} MiB, undo {} MiB, {} {}, OpenCL {}{}",
        tr("keš pločica", "tile cache"),
        tiles,
        undo,
        threads,
        tr("niti", "threads"),
        if class >= 2 { tr("da", "on") } else { tr("ne", "off") },
        if tier == Tier::Light {
            tr(", Brzi pogled za velika platna", ", Quick view for large canvases")
        } else {
            tr("", "")
        }
    );
    // Inkscape: render threads, the render cache, filters at preview
    // quality on a light PC.
    println!(
        "  Inkscape:         {} {}, {} {} MiB, {} {}",
        cores.min(16),
        tr("niti za crtanje", "render threads"),
        tr("keš", "cache"),
        (mib / 50).clamp(64, 1024),
        tr("filteri:", "filters:"),
        if tier == Tier::Light { tr("brzi pregled", "fast preview") } else { tr("puni kvalitet", "full quality") }
    );
    // Kdenlive: proxy clips below Strong, a half-size preview with few
    // cores, the GPU's effects only from class 3.
    let proxy = match tier {
        Tier::Light => tr("da, 640 px", "on, 640 px"),
        Tier::Normal => tr("da, 960 px", "on, 960 px"),
        Tier::Strong => tr("ne (pun snimak)", "off (full footage)"),
    };
    println!(
        "  NeoFilm (Kdenlive): proxy {}, {} {}, {} {}, GPU {}",
        proxy,
        tr("pregled", "preview"),
        if cores < 8 { tr("pola veličine", "half size") } else { tr("puna veličina", "full size") },
        cores.min(16),
        tr("niti", "threads"),
        if class >= 3 { tr("efekti na GPU", "effects on the GPU") } else { tr("ne", "off") }
    );
    if save {
        let mut line = neo_rt::lang::Txt::new();
        line.push("SAVE appspeed ");
        line.push(tier.word());
        setenv(line.as_str());
        println!(
            "{} ENVARC:appspeed = {} ({})",
            tr("Sačuvano:", "Saved:"),
            tier.word(),
            tr(
                "Linux kutija ga upisuje u podešavanja programa, korak 727",
                "the Linux box writes it into the programs' settings, step 727"
            )
        );
    } else {
        println!("BENCH APPS SAVE {}", tr("čuva profil.", "keeps the profile."));
    }
}
