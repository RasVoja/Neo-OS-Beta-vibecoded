//! `WHATSNEW` (SR `NOVO`), step 765: what this release brings, in plain
//! words, and its kind: new features, or a *Generalka* (every fourth
//! release, only fixes; built with `NEO_GENERALKA=1`). The lines live in
//! `whatsnew.txt` beside this file, Serbian and English on one line.
//! Help › About… › *What is new in this release* types it.
//!
//! Inspired by: the Workbench release notes (AmigaOS 3.1, 1994), Mac OS X
//! Snow Leopard's "no new features" release (2009), the general overhaul
//! (*generalka*) a Yugo or a Zastava got.

use crate::tr;
use neo_rt::println;

const NEWS: &str = include_str!("whatsnew.txt");

/// True when this build is a Generalka (fixes only).
pub fn generalka() -> bool {
    option_env!("NEO_GENERALKA").is_some()
}

pub fn command() {
    println!(
        "{}",
        if generalka() {
            tr(
                "Šta je novo: ovo izdanje je Generalka, samo popravke, bez novih funkcija.",
                "What is new: this release is a Generalka, only fixes, no new features.",
            )
        } else {
            tr(
                "Šta je novo u ovom izdanju (svako četvrto izdanje je Generalka, samo popravke):",
                "What is new in this release (every fourth release is a Generalka, only fixes):",
            )
        }
    );
    for line in NEWS.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (sr, en) = line.split_once('|').unwrap_or((line, line));
        println!("  - {}", tr(sr, en));
    }
}
