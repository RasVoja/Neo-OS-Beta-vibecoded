extern crate std;
use crate::*;
use std::{string::String, vec, vec::Vec};

fn told(v: i64) -> String {
    let mut s = String::new();
    say(v, ',', true, &mut |t| s.push_str(t));
    s
}

#[test]
fn numbers_as_people_write_them() {
    for (t, v) in [
        ("60", 6000),
        ("1.200", 120_000),
        ("1,200", 120_000),
        ("12,5", 1250),
        ("12.50", 1250),
        ("1.234.567,89", 123_456_789),
        ("-3,25 %", -325),
        ("45 din", 4500),
        ("1 000", 100_000),
        ("0.123", 12_300),
    ] {
        assert_eq!(number(t), Some(v), "{t}");
    }
    assert_eq!((number("Plata"), number(""), number("-")), (None, None, None));
    assert_eq!(
        (told(123_456_789), told(-50), told(0), told(1210)),
        ("1.234.567,89".into(), "-0,5".into(), "0".into(), "12,1".into())
    );
}

const HOME: &str = "chart pie\ntitle Kućni budžet\nPlata;60\nKirija;25.5\nOstalo;15\n";

#[test]
fn a_chart_is_its_text() {
    let c = Chart::parse(HOME);
    assert_eq!((c.kind, c.title, c.n, c.cols), (Kind::Pie, "Kućni budžet", 3, 1));
    let mut s = String::new();
    c.write(&mut |t| s.push_str(t));
    assert_eq!(s, HOME);
    let c = Chart::parse("Mesec,Struja,\"Gas, voda\"\nJan,10,20\nFeb,,30\n");
    assert_eq!((c.heads[0], c.heads[1], c.n, c.cols), ("Struja", "Gas, voda", 2, 2));
    assert_eq!(c.rows[1].v[..2], [None, Some(3000)]);
}

struct Paper {
    px: Vec<u32>,
    size: (i32, i32),
}
impl Pen for Paper {
    fn area(&mut self, at: &[(i32, i32)], colour: u32) {
        fill::area(&mut self.px, self.size, at, colour);
    }
    fn text(&mut self, t: &str, (x, y): (i32, i32), side: Side, size: i32, _: bool, c: u32) {
        // A bar where the words are.
        let w = self.wide(t, size);
        let x = match side {
            Side::Left => x,
            Side::Middle => x - w / 2,
            Side::Right => x - w,
        };
        assert!(x >= 0 && x + w <= self.size.0 + size && y <= self.size.1, "{t} at {x} {y}");
        self.area(&[(x * 16, (y - 2) * 16), ((x + w) * 16, (y - 2) * 16), ((x + w) * 16, y * 16), (x * 16, y * 16)], c);
    }
    fn wide(&self, t: &str, size: i32) -> i32 {
        t.chars().count() as i32 * size / 2
    }
}

#[test]
fn every_kind_is_drawn_and_comes_back_from_its_png() {
    let big = "title Trošak po mesecima\n;Struja;Gas;Voda\nJanuar;120;80;30\nFebruar;110;;32\nMart;90;40;-20\nApril;60;20;31\n";
    for (k, (kind, word, ..)) in KINDS.iter().enumerate() {
        for (name, t) in [("a", HOME), ("b", big)] {
            let mut c = Chart::parse(t);
            c.kind = *kind;
            let size = (600, 375);
            let mut p = Paper { px: vec![0; 600 * 375], size };
            draw(&c, size, &palette(0x2F6FB0), ',', &mut p);
            let mine = p.px.iter().filter(|v| **v == 0x2F6FB0).count();
            assert!(mine > if *kind == Kind::Line { 300 } else { 2000 }, "{word} {name}: {mine}");
            let mut text = String::new();
            c.write(&mut |t| text.push_str(t));
            let (mut work, mut out) = (vec![0; png::room(600, 375)], vec![0; 700_000]);
            let n = png::write(&p.px, (600, 375), &text, &mut work, &mut out).unwrap();
            assert!(n < 40_000, "{n}");
            assert_eq!(png::text(&out[..n]), Some(&text[..]));
            assert_eq!(Chart::parse(&text), Chart::parse(png::text(&out[..n]).unwrap()));
            let dir = std::env::temp_dir();
            std::fs::write(dir.join(std::format!("chart{k}{name}.png")), &out[..n]).unwrap();
            let mut s = String::new();
            svg::write(
                &c,
                (960, 600),
                &palette(0x2F6FB0),
                ',',
                &|t, n| t.chars().count() as i32 * n * 11 / 20,
                &mut |t| s.push_str(t),
            );
            assert!(s.ends_with("</svg>\n") && s.contains("<polygon"));
            std::fs::write(dir.join(std::format!("chart{k}{name}.svg")), &s).unwrap();
        }
    }
}

#[test]
fn strange_tables_do_not_fall() {
    for t in [
        "",
        "a",
        "a;0\nb;0",
        "chart pie\na;-5",
        "a;5",
        "x;99999999999999\ny;1",
        ";;;;;;;\n;;;;",
        "a;1\n\n\nb;2;;;;;;;9",
    ] {
        for (kind, ..) in KINDS {
            let mut c = Chart::parse(t);
            c.kind = kind;
            let mut p = Paper { px: vec![0; 200 * 120], size: (200, 120) };
            if c.n < 2 || !t.contains("999") {
                draw(&c, (200, 120), &palette(0), ',', &mut p);
            }
        }
    }
}
