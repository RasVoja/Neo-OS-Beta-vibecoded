//! Help that learns where it falls short (step 369, docs/HELP.md).
//!
//! Every open topic in Help for the whole system has a *This page did not
//! help* button (SR *Nije pomoglo*); a click types `HELP NOTHELPED
//! <topic>`, which keeps one line (the date and the topic) in
//! `DH0:helpnotes`, on this computer only: nothing is sent. `HELP
//! FEEDBACK` (SR `POMOC UTISCI`) shows which pages did not help and how
//! often; the Tester's desk and `BUGREPORT` can carry it. `HELP REVIEW`
//! (SR `PREGLED`) prints the review list every release goes through
//! before it ships: each page checked in Serbian and English against the
//! build.
//!
//! Inspired by: "Was this page helpful?" on documentation sites (Microsoft
//! Docs, 2016; MDN, 2017), and AmigaGuide's plain text that anyone could
//! correct (1992).

use crate::{tr, Shell, DH0, VOLUMES};
use neo_rt::println;

const FILE: &str = "helpnotes";
const SIZE: usize = 4096;

fn read(buf: &mut [u8; SIZE]) -> usize {
    let Ok(h) = neo_rt::open(VOLUMES[DH0].1, FILE) else { return 0 };
    let n = neo_rt::read(h, buf, 0).unwrap_or(0);
    let _ = neo_rt::close(h);
    n
}

/// The review list of every release (step 369), SR and EN.
const REVIEW: [(&str, &str); 6] = [
    (
        "Svaka tema otvorena na srpskom i engleskom, tekst odgovara verziji.",
        "Every topic opened in Serbian and English; the text matches the build.",
    ),
    ("Svaka naredba iz Uradi radi na ovom ISO-u.", "Every Do it command works on this ISO."),
    ("Gledaj vodi na pravu stranu obilaska.", "Watch it leads to the right page of the tour."),
    (
        "Otvori kaže gde je to u meniju, i tamo zaista jeste.",
        "Open it says where it is in the menu, and it really is there.",
    ),
    (
        "Strane sa najviše 'Nije pomoglo' (HELP FEEDBACK) prepisane.",
        "The pages with the most 'Did not help' (HELP FEEDBACK) rewritten.",
    ),
    (
        "Win taster, ne 'Neo taster'; nijedna prečica na Z ili Y.",
        "The Win key, never 'Neo key'; no shortcut on Z or Y.",
    ),
];

/// Some(true) when the line was one of these and is done, Some(false) when
/// it was but went wrong; None when it is something else.
pub fn command(arg: &str) -> Option<bool> {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    if is("nothelped", "nijepomoglo") {
        let topic = w.next().unwrap_or("");
        let Some(i) = neo_rt::help::find(topic) else {
            println!("HELP NOTHELPED <{}>", tr("tema", "topic").as_str());
            return Some(false);
        };
        let key = neo_rt::help::TOPICS[i].key;
        let mut buf = [0u8; SIZE];
        let mut n = read(&mut buf);
        let mut line = neo_rt::lang::Txt::new();
        let (y, mo, d, ..) = crate::from_unix(neo_rt::clock());
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:04}-{:02}-{:02} {}\n", y, mo, d, key));
        let line = line.as_str().as_bytes();
        // When full, the oldest lines make room.
        while n + line.len() > SIZE - FILE.len() {
            let cut = buf[..n].iter().position(|b| *b == b'\n').map_or(n, |k| k + 1);
            buf.copy_within(cut..n, 0);
            n -= cut;
        }
        let mut out = [0u8; SIZE + 16];
        out[..FILE.len()].copy_from_slice(FILE.as_bytes());
        out[FILE.len()..FILE.len() + n].copy_from_slice(&buf[..n]);
        out[FILE.len() + n..FILE.len() + n + line.len()].copy_from_slice(line);
        let total = FILE.len() + n + line.len();
        if let Err(e) = neo_rt::put(VOLUMES[DH0].1, &out[..total], FILE.len()) {
            Shell::say_write_error("DH0:helpnotes", e);
            return Some(false);
        }
        neo_rt::tell_desk(neo_rt::HELP_NOT_HELPED, i as u64, 0);
        println!(
            "{} {} ({})",
            tr("Hvala. Zapisano da strana nije pomogla:", "Thank you. Noted that this page did not help:"),
            key,
            tr(
                "samo na ovom računaru, DH0:helpnotes; HELP FEEDBACK pokazuje sve",
                "on this computer only, DH0:helpnotes; HELP FEEDBACK shows them all"
            )
        );
        return Some(true);
    }
    if is("feedback", "utisci") {
        let mut buf = [0u8; SIZE];
        let n = read(&mut buf);
        let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
        println!("{}", tr("Strane koje nisu pomogle (DH0:helpnotes):", "Pages that did not help (DH0:helpnotes):"));
        let mut any = false;
        for t in neo_rt::help::TOPICS.iter() {
            let count = text.lines().filter(|l| l.split_whitespace().nth(1) == Some(t.key)).count();
            if count > 0 {
                any = true;
                println!("  {:<10} {}x", t.key, count);
            }
        }
        if !any {
            println!("  {}", tr("nijedna dosad.", "none so far."));
        }
        return Some(true);
    }
    if is("review", "pregled") {
        println!("{}", tr("Pregled pomoći pre svakog izdanja:", "The help review before every release:"));
        for (k, (sr, en)) in REVIEW.iter().enumerate() {
            println!("  {}. {}", k + 1, tr(sr, en).as_str());
        }
        return Some(true);
    }
    None
}
