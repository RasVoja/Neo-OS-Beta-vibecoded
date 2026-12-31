//! GFX FLIP (step 1260, first part): the try of picture flips on an Intel
//! Arc card, and what it found.
//!
//! End user: Prefs menu › Screen › *Picture without tearing: the try*, five
//! seconds, and a sentence. Power user: `GFX FLIP GO` and its numbers, for a
//! report.
//!
//! Inspired by: the Amiga's double-buffered screens (Kickstart 3.0, 1992),
//! Picasso96 (1996).

use crate::{tr, KEYBOARD};
use neo_rt::println;

pub fn command(rest: &str) {
    if !["go", "kreni", "do"].iter().any(|w| rest.eq_ignore_ascii_case(w)) {
        println!(
            "{}",
            tr(
                "GFX FLIP: proba slike bez cepanja na Intel Arc B kartici (na primer B580).",
                "GFX FLIP: a try of the picture without tearing on an Intel Arc B card (a B580, for example)."
            )
        );
        println!(
            "  {}",
            tr(
                "Beli stub ide preko stola: 2 sekunde kao danas, pa 3 sekunde sa smenom dve cele slike.",
                "A white bar crosses the desk: 2 seconds as today, then 3 seconds with two whole pictures in turn."
            )
        );
        println!(
            "  {}",
            tr(
                "Posle toga Neo vraća karticu kako je bila. Prvo sačuvaj ono na čemu radiš.",
                "Neo then puts the card back as it was. Save what you are working on first."
            )
        );
        println!("  {}  GFX FLIP GO", tr("Pokreni probu:", "Start the try:"));
        return;
    }
    let mut buf = [0u8; 1024];
    let n = match neo_rt::hardware(KEYBOARD, neo_rt::HW_GFX_FLIP, &mut buf) {
        Ok(n) => n.min(buf.len()),
        Err(e) => {
            println!("GFX FLIP: {:?}", e);
            return;
        }
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut frames_now = 0;
    for l in text.lines() {
        let mut w = l.split(' ');
        let what = w.next().unwrap_or("");
        let num = |k: usize| l.split(' ').nth(k + 1).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        // Frames a second, in tenths.
        let rate = |count: u64, us: u64| count * 10_000_000 / us.max(1);
        match what {
            "card" => println!(
                "{}",
                tr(
                    "Ova proba je za Intel Arc B karticu (Battlemage); ovde je nema. Ništa nije menjano.",
                    "This try is for an Intel Arc B card (Battlemage); there is none here. Nothing was changed."
                )
            ),
            "refused" => println!(
                "{} {}",
                tr("Neo nije dirao karticu:", "Neo did not touch the card:"),
                l.strip_prefix("refused ").unwrap_or("")
            ),
            "screen" => println!(
                "{} {}: {} x {}, {}",
                tr("Izlaz", "Pipe"),
                w.next().unwrap_or("?"),
                num(1),
                num(2),
                l.splitn(5, ' ').nth(4).unwrap_or("")
            ),
            "buffers" => println!(
                "  {} {}-{}, {} {}-{}",
                tr("Bafer pokazivača", "The pointer's buffer"),
                num(0),
                num(1),
                tr("slike", "the picture's"),
                num(2),
                num(3)
            ),
            "direct" => {
                frames_now = rate(num(1), num(2));
                println!(
                    "{} {}.{} Hz",
                    tr("Ekran osvežava", "The screen refreshes at"),
                    frames_now / 10,
                    frames_now % 10
                );
            }
            "flips" | "stuck" => {
                let r = rate(num(0), num(2));
                println!(
                    "{} {}.{} {}, {} {} us",
                    tr("Smena slika:", "Pictures in turn:"),
                    r / 10,
                    r % 10,
                    tr("u sekundi", "a second"),
                    tr("najduže čekanje", "the longest wait"),
                    num(3)
                );
                if what == "stuck" {
                    println!(
                        "{}",
                        tr(
                            "Kartica nije preuzela novu sliku na vreme; proba je prekinuta.",
                            "The card did not take a new picture in time; the try was stopped."
                        )
                    );
                } else if r + r / 20 >= frames_now {
                    println!(
                        "{}",
                        tr("Radi: svaka slika je prikazana cela.", "It works: every picture was shown whole.")
                    );
                } else {
                    println!(
                        "{}",
                        tr(
                            "Radi, ali Neo ne stiže da nacrta svaku sliku na vreme.",
                            "It works, but Neo cannot draw every picture in time."
                        )
                    );
                }
            }
            "back" if num(0) == 0 && l.ends_with("yes") => {
                println!("{}", tr("Kartica je vraćena kako je bila.", "The card is as it was."));
            }
            "back" => println!(
                "{}",
                tr(
                    "Kartica nije potvrdila povratak. Ako slika nije dobra: Shift+Alt+Alt, 2 sekunde.",
                    "The card did not confirm the way back. If the picture is not right: Shift+Alt+Alt, 2 seconds."
                )
            ),
            _ => {}
        }
    }
    println!("{}", tr("Pošalji sliku ovih redova.", "Please send a photo of these lines."));
}
