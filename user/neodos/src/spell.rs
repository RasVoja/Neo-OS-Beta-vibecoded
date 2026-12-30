//! `SPELL` (SR `PRAVOPIS`), step 759 first part: the mistakes people make
//! most, found in a text or a file, in Serbian (Latin and Cyrillic) and
//! English. `SPELL <file>` lists them by line, `SPELL <file> FIX` writes
//! the corrected file (the old one stays as <file>.old), `SPELL "<text>"`
//! checks a line, `SPELL LIST` shows what Neo knows. The full Hunspell
//! dictionaries (ekavian, ijekavian, UK, US) in every Neo Kit field come
//! with the rest of the step.
//!
//! Inspired by: ispell (Ralph Gorin, 1971), Hunspell (László Németh,
//! 2002), the Serbian spelling rules of Matica srpska (Pravopis srpskoga
//! jezika, 2010): "ne" apart from verbs, the voicing of d before p and s.

use crate::{tr, Shell};
use neo_rt::println;

/// (wrong, right): words people often write wrong.
const WORDS: [(&str, &str); 52] = [
    // Serbian, Latin: "ne" apart from verbs, voicing (d → t before p, s, k).
    ("neznam", "ne znam"),
    ("nemogu", "ne mogu"),
    ("nemože", "ne može"),
    ("nemoze", "ne može"),
    ("nebi", "ne bi"),
    ("nezna", "ne zna"),
    ("neznaš", "ne znaš"),
    ("nevolim", "ne volim"),
    ("predpostavka", "pretpostavka"),
    ("predpostaviti", "pretpostaviti"),
    ("predhodno", "prethodno"),
    ("predhodni", "prethodni"),
    ("podpis", "potpis"),
    ("podpisati", "potpisati"),
    ("odpustiti", "otpustiti"),
    ("odkad", "otkad"),
    ("odkako", "otkako"),
    ("izpit", "ispit"),
    ("izpod", "ispod"),
    ("jedanajst", "jedanaest"),
    ("dvanajst", "dvanaest"),
    ("takodje", "takođe"),
    ("medjutim", "međutim"),
    ("izmedju", "između"),
    ("uopste", "uopšte"),
    ("zasto", "zašto"),
    // Serbian, Cyrillic.
    ("незнам", "не знам"),
    ("немогу", "не могу"),
    ("неможе", "не може"),
    ("неби", "не би"),
    ("предпоставка", "претпоставка"),
    ("предходно", "претходно"),
    ("подпис", "потпис"),
    ("једанајст", "једанаест"),
    // English.
    ("teh", "the"),
    ("recieve", "receive"),
    ("seperate", "separate"),
    ("definately", "definitely"),
    ("occured", "occurred"),
    ("untill", "until"),
    ("wich", "which"),
    ("accomodate", "accommodate"),
    ("adress", "address"),
    ("beleive", "believe"),
    ("goverment", "government"),
    ("enviroment", "environment"),
    ("existance", "existence"),
    ("neccessary", "necessary"),
    ("tommorow", "tomorrow"),
    ("wierd", "weird"),
    ("alot", "a lot"),
    ("thier", "their"),
];

/// Lower case for ASCII and the Serbian letters (Latin and Cyrillic).
fn same(a: &str, b: &str) -> bool {
    let mut x = a.chars().map(low);
    let mut y = b.chars().map(low);
    loop {
        match (x.next(), y.next()) {
            (None, None) => return true,
            (Some(c), Some(d)) if c == d => {}
            _ => return false,
        }
    }
}

fn low(c: char) -> char {
    match c {
        'A'..='Z' => c.to_ascii_lowercase(),
        'Č' => 'č',
        'Ć' => 'ć',
        'Š' => 'š',
        'Ž' => 'ž',
        'Đ' => 'đ',
        'Ѐ'..='Џ' => char::from_u32(c as u32 + 80).unwrap_or(c),
        'А'..='Я' => char::from_u32(c as u32 + 32).unwrap_or(c),
        _ => c,
    }
}

/// Ekavian and ijekavian pairs (step 759b): with `SPELL IJEKAVSKI` the
/// ekavian form is marked, with `SPELL EKAVSKI` the ijekavian one; by
/// default both are right. Kept in ENVARC:izgovor.
const YAT: [(&str, &str); 30] = [
    ("mleko", "mlijeko"),
    ("reka", "rijeka"),
    ("reč", "riječ"),
    ("reči", "riječi"),
    ("vreme", "vrijeme"),
    ("lepo", "lijepo"),
    ("lep", "lijep"),
    ("dete", "dijete"),
    ("deca", "djeca"),
    ("devojka", "djevojka"),
    ("mesto", "mjesto"),
    ("mesec", "mjesec"),
    ("svet", "svijet"),
    ("cvet", "cvijet"),
    ("belo", "bijelo"),
    ("beo", "bijel"),
    ("hleb", "hljeb"),
    ("sneg", "snijeg"),
    ("pesma", "pjesma"),
    ("pevati", "pjevati"),
    ("gde", "gdje"),
    ("ovde", "ovdje"),
    ("negde", "negdje"),
    ("uvek", "uvijek"),
    ("pre", "prije"),
    ("posle", "poslije"),
    ("telo", "tijelo"),
    ("leto", "ljeto"),
    ("vera", "vjera"),
    ("lečiti", "liječiti"),
];

pub(crate) fn wrong(word: &str) -> Option<&'static str> {
    if let Some(r) = WORDS.iter().find(|(w, _)| same(w, word)).map(|(_, r)| *r) {
        return Some(r);
    }
    match crate::var_text("izgovor").map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("ijekavski") => YAT.iter().find(|(e, _)| same(e, word)).map(|(_, i)| *i),
        Some(v) if v.eq_ignore_ascii_case("ekavski") => YAT.iter().find(|(_, i)| same(i, word)).map(|(e, _)| *e),
        _ => None,
    }
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic()
}

/// Calls `found(line, word, right)` for every mistake; with `out`, also
/// writes the corrected text there (a capital stays a capital). Returns
/// (mistakes, bytes written).
fn check(text: &str, mut out: Option<&mut [u8]>, found: &mut dyn FnMut(usize, &str, &str)) -> (usize, usize) {
    let mut count = 0;
    let mut n = 0;
    let mut put = |out: &mut Option<&mut [u8]>, s: &str| {
        if let Some(o) = out.as_deref_mut() {
            let k = s.len().min(o.len() - n);
            o[n..n + k].copy_from_slice(&s.as_bytes()[..k]);
            n += k;
        }
    };
    for (li, line) in text.split_inclusive('\n').enumerate() {
        let mut rest = line;
        while !rest.is_empty() {
            let start = rest.find(is_letter).unwrap_or(rest.len());
            put(&mut out, &rest[..start]);
            rest = &rest[start..];
            let len = rest.find(|c: char| !is_letter(c)).unwrap_or(rest.len());
            let word = &rest[..len];
            if len > 0 {
                match wrong(word) {
                    Some(right) => {
                        count += 1;
                        found(li + 1, word, right);
                        let upper = word.chars().next().is_some_and(|c| low(c) != c);
                        if upper {
                            let mut first = right.chars();
                            if let Some(c) = first.next() {
                                let mut b = [0u8; 4];
                                let cap = up(c);
                                put(&mut out, cap.encode_utf8(&mut b));
                                put(&mut out, first.as_str());
                            }
                        } else {
                            put(&mut out, right);
                        }
                    }
                    None => put(&mut out, word),
                }
            }
            rest = &rest[len..];
        }
    }
    (count, n)
}

fn up(c: char) -> char {
    match c {
        'a'..='z' => c.to_ascii_uppercase(),
        'č' => 'Č',
        'ć' => 'Ć',
        'š' => 'Š',
        'ž' => 'Ž',
        'đ' => 'Đ',
        'а'..='я' => char::from_u32(c as u32 - 32).unwrap_or(c),
        'ѐ'..='џ' => char::from_u32(c as u32 - 80).unwrap_or(c),
        _ => c,
    }
}

static mut TEXT: [u8; 8192] = [0; 8192];
static mut FIXED: [u8; 8192] = [0; 8192];

pub fn command(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    if arg.is_empty() {
        println!("SPELL <file> [FIX] | SPELL \"<text>\" | SPELL LIST | SPELL EKAVSKI|IJEKAVSKI|OBA  (PRAVOPIS)");
        return;
    }
    for (word, keep) in [
        ("ijekavski", "ijekavski"),
        ("ijekavian", "ijekavski"),
        ("ekavski", "ekavski"),
        ("ekavian", "ekavski"),
        ("oba", "oba"),
        ("both", "oba"),
    ] {
        if arg.eq_ignore_ascii_case(word) {
            let mut cmd = neo_rt::lang::Txt::new();
            cmd.push("save izgovor ");
            cmd.push(keep);
            crate::setenv(cmd.as_str());
            println!(
                "{}",
                match keep {
                    "ijekavski" =>
                        tr("Pravopis: ijekavski (mleko → mlijeko).", "Spelling: ijekavian (mleko → mlijeko)."),
                    "ekavski" => tr("Pravopis: ekavski (mlijeko → mleko).", "Spelling: ekavian (mlijeko → mleko)."),
                    _ => tr("Pravopis: oba izgovora su ispravna.", "Spelling: both pronunciations are right."),
                }
            );
            return;
        }
    }
    if arg.eq_ignore_ascii_case("list") || arg.eq_ignore_ascii_case("spisak") {
        println!(
            "{}",
            tr("Česte greške koje Neo zna (pogrešno → ispravno):", "Common mistakes Neo knows (wrong → right):")
        );
        for (w, r) in WORDS {
            println!("  {} → {}", w, r);
        }
        return;
    }
    let mut report = |line: usize, word: &str, right: &str| {
        println!("  {} {}: {} → {}", tr("red", "line"), line, word, right);
    };
    if let Some(text) = arg.strip_prefix('"') {
        let text = text.trim_end_matches('"');
        let (n, _) = check(text, None, &mut report);
        say(n);
        return;
    }
    let mut words = arg.split_whitespace();
    let file = words.next().unwrap_or("");
    let fix = words.next().is_some_and(|w| w.eq_ignore_ascii_case("fix") || w.eq_ignore_ascii_case("ispravi"));
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let Some(len) = shell.read_all(file, buf) else {
        crate::no_file(file);
        return;
    };
    let text = core::str::from_utf8(&buf[..len]).unwrap_or("");
    if fix {
        let out = unsafe { &mut *core::ptr::addr_of_mut!(FIXED) };
        let (n, m) = check(text, Some(&mut out[..]), &mut report);
        say(n);
        if n > 0 {
            let mut old = crate::Txt::new();
            old.push(file);
            old.push(".old");
            shell.put(old.as_str(), &buf[..len]);
            if shell.put(file, &out[..m]) {
                println!(
                    "{} {} ({} {}.old)",
                    tr("Ispravljeno:", "Fixed:"),
                    file,
                    tr("staro je u", "the old one is"),
                    file
                );
            }
        }
    } else {
        let (n, _) = check(text, None, &mut report);
        say(n);
    }
}

fn say(n: usize) {
    if n == 0 {
        println!("{}", tr("Pravopis: nisam našao česte greške.", "Spelling: no common mistakes found."));
    } else {
        println!("{}{}", tr("Pravopis: grešaka ", "Spelling: mistakes "), n);
    }
}
