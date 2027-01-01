use super::*;
use std::{string::String, vec, vec::Vec};

/// Thursday, 31 December 2026.
fn today() -> i64 {
    days(2026, 12, 31)
}

fn found(text: &str) -> Vec<((i64, i64, i64), String, bool)> {
    let mut out = [Found::default(); 16];
    let n = dates(text, today(), &mut out);
    out[..n].iter().map(|f| (civil(f.day), String::from(&text[f.at.0..f.at.1]), f.deadline)).collect()
}

fn one(text: &str) -> (i64, i64, i64) {
    let f = found(text);
    assert_eq!(f.len(), 1, "{text}: {f:?}");
    f[0].0
}

#[test]
fn numbers_as_dates() {
    assert_eq!(one("Rok je 15.1.2027. godine."), (2027, 1, 15));
    assert_eq!(one("Sastanak 5.1. u podne."), (2027, 1, 5));
    assert_eq!(one("Bilo je 20.12."), (2026, 12, 20));
    assert_eq!(one("Due 2027-02-03, please."), (2027, 2, 3));
    assert_eq!(one("On 14/02/2027 we meet."), (2027, 2, 14));
    assert_eq!(one("Dana 7. 3. 2027. počinje."), (2027, 3, 7));
}

#[test]
fn a_day_around_the_new_year() {
    let first = days(2027, 1, 1);
    for (m, d, y) in [(12, 20, 2026), (11, 2, 2026), (11, 1, 2027), (1, 1, 2027), (3, 5, 2027)] {
        assert_eq!(this_or_next(m, d, first), Some(days(y, m, d)), "{d}.{m}.");
    }
    assert_eq!(this_or_next(1, 5, days(2026, 12, 31)), Some(days(2027, 1, 5)));
}

#[test]
fn not_dates() {
    for t in [
        "Verzija 1.2.3 je izašla.",
        "Pi je 3.14 i to je to.",
        "Počinje u 12.10.",
        "Adresa je 192.168.1.1 u mreži.",
        "Plata 12.500.000 dinara.",
        "31.2.2027. ne postoji.",
        "Knjiga ima 28 strana.",
        "Tri nedelje rada.",
        "Radi za tri čoveka.",
        "May I ask you something?",
        "Vreme 10:30 i 2026-13-40.",
    ] {
        assert_eq!(found(t), vec![], "{t}");
    }
}

#[test]
fn words_as_dates() {
    assert_eq!(one("Predaj do 10. januara."), (2027, 1, 10));
    assert_eq!(one("Slava je 28. juna 2027. godine."), (2027, 6, 28));
    assert_eq!(one("The fair opens on March 5, 2027."), (2027, 3, 5));
    assert_eq!(one("Come on 5 March."), (2027, 3, 5));
    assert_eq!(one("Zovi banku sutra."), (2027, 1, 1));
    assert_eq!(one("Završi do petka."), (2027, 1, 1));
    assert_eq!(one("Pošalji u četvrtak."), (2027, 1, 7));
    assert_eq!(one("Vidimo se u nedelju."), (2027, 1, 3));
    assert_eq!(one("Pay it in 3 days."), (2027, 1, 3));
    assert_eq!(one("Vrati knjigu za dve nedelje."), (2027, 1, 14));
    assert_eq!(one("Stiže za nedelju dana."), (2027, 1, 7));
    assert_eq!(one("Поднеси захтев до 10. јануара."), (2027, 1, 10));
}

#[test]
fn deadlines_are_marked() {
    assert!(found("Prijava se predaje najkasnije do 15.1.2027.")[0].2);
    assert!(found("The report is due on Friday.")[0].2);
    assert!(!found("Koncert je 15.1.2027.")[0].2);
    // Twice in one sentence is one, in two sentences two.
    assert_eq!(found("Sutra, da, sutra.").len(), 1);
    assert_eq!(found("Sutra zovi. I sutra piši.").len(), 2);
}

fn cut(text: &str) -> Vec<String> {
    let mut v = vec![];
    sentences(text, |(a, b)| v.push(String::from(&text[a..b])));
    v
}

#[test]
fn sentences_of_markdown() {
    let t = "# Naslov. Ne ulazi\n\nPrva rečenica ide\nu drugi red. Druga, npr. Petrova! „Treća?” Dr. Marko.\n\n- stavka jedan\n- [ ] stavka dva\n\n```\nkod. kod.\n```\n| a | b |\n---\nKraj 28. decembra je tu";
    assert_eq!(
        cut(t),
        [
            "Prva rečenica ide\nu drugi red.",
            "Druga, npr. Petrova!",
            "„Treća?”",
            "Dr. Marko.",
            "stavka jedan",
            "stavka dva",
            "Kraj 28. decembra je tu"
        ]
    );
}

const TEXT: &str = "Radna zajednica gradi mali računar za škole. Boja kutije je plava. \
Računar ima četiri programa i radi bez mreže. Neko je doneo kafu i kolače. \
Škole dobijaju računare besplatno, a programe pišu đaci. Juče je padala kiša. \
Ručak je bio u jedan sat. Računari za škole stižu u martu, sa programima za učenje. \
Parking je iza zgrade.";

#[test]
fn a_summary_is_the_texts_own_sentences() {
    let mut s = Summary::new();
    let mut out = [(0, 0); 3];
    let n = s.pick(TEXT, &mut out);
    assert_eq!(n, 3);
    let all = cut(TEXT);
    for &(a, b) in &out {
        let got = &TEXT[a..b];
        assert!(all.iter().any(|x| x == got), "{got}");
        assert!(got.contains("ačunar"), "{got}");
    }
    assert!(out[0] < out[1] && out[1] < out[2]);
}

#[test]
fn a_short_text_has_little_to_leave_out() {
    let mut s = Summary::new();
    let mut out = [(0, 0); 5];
    assert_eq!(s.pick("", &mut out), 0);
    assert_eq!(s.pick("Samo jedna kratka rečenica ovde.", &mut out), 1);
    assert_eq!(s.pick("# Naslov\n\n| a | b |\n", &mut out), 0);
}

#[test]
fn related_texts() {
    let (mut a, mut b, mut c) = (Words::new(), Words::new(), Words::new());
    a.count(TEXT);
    b.count("Рачунари за школе и програми које пишу ђаци.");
    c.count("Recept za gibanicu: kore, sir, jaja i malo ulja.");
    assert!(a.shared(&b) > 40, "{}", a.shared(&b));
    assert!(a.shared(&c) < 8, "{}", a.shared(&c));
    assert_eq!(a.shared(&a), 100);
    assert_eq!(a.shared(&Words::new()), 0);
}

#[test]
fn the_first_open_item() {
    let t = "- [x] gotovo\n- [ ] kupi hleb  \n- [ ] zovi Anu\n- [ ] \n";
    let ((a, b), n) = todo(t).unwrap();
    assert_eq!((&t[a..b], n), ("kupi hleb", 2));
    assert!(todo("nema").is_none());
}

#[test]
fn damaged_text_does_no_harm() {
    let base: Vec<char> = "a. 28.12.2026- [ ] # `|ščЂњ\n\n—„”…! za 3 dana do petka 9999.99.9999 ".chars().collect();
    let mut x = 7u32;
    let mut s = Summary::new();
    let mut out = [Found::default(); 8];
    let mut spans = [(0, 0); 4];
    for _ in 0..4000 {
        let mut t = String::new();
        for _ in 0..60 {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            t.push(base[(x >> 16) as usize % base.len()]);
        }
        let n = dates(&t, today(), &mut out);
        for f in &out[..n] {
            let _ = (&t[f.at.0..f.at.1], &t[f.sentence.0..f.sentence.1]);
        }
        let n = s.pick(&t, &mut spans);
        for &(a, b) in &spans[..n] {
            let _ = &t[a..b];
        }
        let _ = todo(&t);
    }
}
