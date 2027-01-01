use crate::rich::{paper, sheet, Paper, PLAIN};
use crate::sheet::*;
use crate::{Kind, OBJECT};

/// Every letter half as wide as it is high.
struct Mono;
impl Types for Mono {
    fn font(&self, n: &str) -> u8 {
        n.len() as u8
    }
    fn wide(&self, f: &Face, _: char) -> i32 {
        f.half as i32 * 5
    }
    fn tall(&self, f: &Face) -> (i32, i32) {
        (f.half as i32 * 8, f.half as i32 * 2)
    }
    fn picture(&self, _: &str) -> Option<(i32, i32)> {
        Some((200, 100))
    }
}

struct R {
    s: String,
    page: i32,
    x: i32,
    end: i32,
    y: i32,
    h: i32,
    around: (i32, i32, i32, i32),
    hyphen: bool,
}

fn go(t: &str) -> (Vec<R>, Total) {
    let mut v = vec![];
    let total = lay(t, Kind::Md, &paper(t), &sheet(&PLAIN).with(t), &Mono, &mut |l| {
        let mut end = l.x;
        let mut s = String::new();
        for p in l.letters {
            s.push(p.l.ch);
            if !matches!(p.l.ch, ' ' | '\n') {
                end = p.x + p.w;
            }
        }
        let x = l.letters.first().map_or(l.x, |p| p.x);
        v.push(R { s, page: l.page, x, end, y: l.y, h: l.h, around: l.around, hyphen: l.hyphen });
    });
    (v, total)
}

fn words(n: usize) -> String {
    (0..n).map(|k| format!("rec{k:03} ")).collect::<String>().trim_end().into()
}

#[test]
fn rows_fill_the_page_and_go_on_the_next() {
    let t = words(1200);
    let (v, total) = go(&t);
    let p = Paper::default();
    assert!(total.pages > 2);
    for r in &v {
        assert!(r.x >= p.left && r.end <= p.w - p.right, "{} {}", r.x, r.end);
        let y = r.y - r.page * (p.h + GAP);
        assert!(y >= p.top && y + r.h <= p.h - p.bottom);
    }
    assert_eq!(v.iter().map(|r| r.s.as_str()).collect::<String>(), t);
    // A break puts the rest on a page of its own.
    let (v, total) = go("Jedan\n\n{.newpage}\nDva\n\nTri");
    assert_eq!((v[0].page, v[1].page, v[2].page, total.pages), (0, 1, 1, 2));
}

#[test]
fn paragraphs_stand_as_they_are_told() {
    let long = words(40);
    let p = Paper::default();
    let (left, right) = (p.left, p.w - p.right);
    let (v, _) = go(&format!("{{.right}}\n{long}"));
    assert!(v.iter().all(|r| r.end == right));
    let (v, _) = go(&format!("{{.justify}}\n{long}"));
    let n = v.len();
    assert!(v[..n - 1].iter().all(|r| r.end == right && r.x == left) && v[n - 1].end < right);
    let (v, _) = go("{.center}\nabcd\n\n{.center}\n\nx");
    assert_eq!(v[0].x - left, right - v[0].end);
    // The cursor of an empty centred paragraph is in the middle.
    assert_eq!(v[1].x, (left + right) / 2);
    let (v, _) = go(&format!("{{first=1cm left=2cm line=2}}\n{long}"));
    assert_eq!((v[0].x, v[1].x), (left + 1134 + 567, left + 1134));
    assert_eq!(v[1].y - v[0].y, 24 * 10 * 2);
    // Space over and under.
    let (v, _) = go("{after=20pt}\na\n\n{before=10pt}\nb");
    assert_eq!(v[1].y - v[0].y - v[0].h, 600);
}

#[test]
fn tabs_stop_where_the_ruler_says() {
    let p = Paper::default();
    let (v, _) = go("{tabs=5cm,10cm:r,15cm:c}\na\tbb\tcccc\tdd");
    let mut at = vec![];
    lay("{tabs=5cm,10cm:r,15cm:c}\na\tbb\tcccc\tdd", Kind::Md, &p, &sheet(&PLAIN), &Mono, &mut |l| {
        at.extend(l.letters.iter().map(|q| (q.l.ch, q.x - p.left, q.w)));
    });
    assert_eq!(v.len(), 1);
    let x = |c: char| at.iter().filter(|a| a.0 == c).map(|a| a.1).collect::<Vec<_>>();
    assert_eq!(x('b')[0], 2835);
    assert_eq!(x('c')[3] + 120, 5669);
    assert_eq!(x('d')[0] + 120, 8504);
    // Without stops: every 1.25 cm.
    let (v, _) = go("a\tb");
    assert_eq!(v[0].end - 120, p.left + 709);
}

#[test]
fn serbian_words_are_cut_between_syllables() {
    let cut = |w: &str| {
        let c: Vec<char> = w.chars().collect();
        let mut o = String::new();
        for (k, x) in c.iter().enumerate() {
            if may_split(&|i| c.get(i).copied(), k) {
                o.push('-');
            }
            o.push(*x);
        }
        o
    };
    for (w, o) in [
        ("zadatak", "za-da-tak"),
        ("biblioteka", "bi-blio-te-ka"),
        ("ljubav", "lju-bav"),
        ("prijatelj", "pri-ja-telj"),
        ("nedelja", "ne-de-lja"),
        ("задатак", "за-да-так"),
        ("недеља", "не-де-ља"),
        ("sestra", "ses-tra"),
        ("ovde", "ov-de"),
        ("rad", "rad"),
    ] {
        assert_eq!(cut(w), o, "{w}");
    }
    let t = format!("{{.justify}}\n{}", "Najneverovatnije pripovedanje čitaocima ".repeat(8).trim_end());
    let (v, _) = go(&t);
    assert!(v.iter().any(|r| r.hyphen));
    let p = Paper::default();
    assert!(v.iter().filter(|r| r.hyphen).all(|r| r.end + 120 == p.w - p.right));
}

#[test]
fn tables_with_merged_cells_and_borders() {
    let t = "{cols=4cm,4cm,4cm}\n| a | b | c |\n|---|:-:|--:|\n| široko preko dva || x |\n| ^^ | y | z |\n\nposle";
    let (v, _) = go(t);
    let cm4 = 2268;
    let at = |s: &str| v.iter().find(|r| r.s == s).unwrap();
    assert_eq!(at("b").around.2, cm4);
    assert_eq!(at("široko preko dva").around.2, 2 * cm4);
    // `^^` is not a cell; it makes the one above higher.
    assert!(at("široko preko dva").around.3 > at("x").around.3 || v.iter().all(|r| r.s != "^^"));
    assert_eq!(at("y").around.1, at("x").around.1 + at("x").around.3);
    assert!(at("posle").y >= at("z").around.1 + at("z").around.3);
    // Centred and at the right by the rule's colons.
    let b = at("b");
    assert_eq!(b.x - b.around.0, b.around.0 + b.around.2 - b.end);
    let c = at("c");
    assert_eq!(c.around.0 + c.around.2 - c.end, 80);
    // A long table goes on over pages, no row cut in two.
    let mut t = String::from("| a |\n|---|\n");
    (0..80).for_each(|k| t += &format!("| red {k} |\n"));
    let (v, total) = go(&t);
    let p = Paper::default();
    assert!(total.pages == 3 || total.pages == 2, "{}", total.pages);
    assert!(v.iter().all(|r| r.around.1 + r.around.3 - r.page * (p.h + GAP) <= p.h - p.bottom));
}

#[test]
fn text_goes_beside_a_picture() {
    let p = Paper::default();
    let t = format!("{{width=5cm .besideright}}\n![](a.png)\n\n{}", words(200));
    let (v, _) = go(&t);
    let pic = v.iter().find(|r| r.s.starts_with(OBJECT)).unwrap();
    assert_eq!((pic.around.2, pic.around.3), (2835, 1417));
    assert_eq!(pic.around.0 + pic.around.2, p.w - p.right);
    let near: Vec<_> = v.iter().filter(|r| r.s.len() > 4 && r.y < pic.y + pic.h).collect();
    assert!(near.len() > 2 && near.iter().all(|r| r.end < pic.around.0));
    assert!(v.last().unwrap().y > pic.y + pic.h && v.iter().any(|r| r.end > pic.around.0 + 1000));
    let (v, _) = go("![Reka](a.png)");
    assert_eq!(v[0].around, (p.left + (p.wide() - 3000) / 2, p.top, 3000, 1500 + CAPTION));
}

#[test]
fn the_cursor_finds_its_way() {
    let t = format!("# Naslov\n\n{}\n\n- stavka\n\nkraj", words(30));
    let p = Paper::default();
    let s = sheet(&PLAIN);
    let l = |f: &mut dyn FnMut(&Line)| lay(&t, Kind::Md, &p, &s, &Mono, f);
    let mut v = vec![];
    crate::lay::places(&t, Kind::Md, &mut |q| v.push(q));
    for at in v {
        let c = caret(&l, at).0;
        assert_eq!(c.at, at);
        let h = caret(&l, hit(&l, c.x, c.y + c.h / 2)).0;
        assert_eq!((h.x, h.y), (c.x, c.y), "{at}");
    }
    let down = up_down(&l, 12, p.left, false);
    assert!(caret(&l, down).0.y > caret(&l, 12).0.y);
    assert_eq!(up_down(&l, down, caret(&l, 12).0.x, true), 12);
    let e = home_end(&l, 14, true);
    assert_eq!(home_end(&l, e, false), 10);
    let mut o = String::new();
    fill("Strana {page} od {pages} · {title} {x}", 3, 10, "Pismo", &mut |s| o.push_str(s));
    assert_eq!(o, "Strana 3 od 10 · Pismo {x}");
}

#[test]
fn the_language_of_a_paragraph_from_its_letters() {
    for t in ["Љубав и грађевина", "A plain line", "Ѓорѓи и Ќиро"] {
        assert!(!other_cyrillic(t), "{t}");
    }
    for t in ["Мой город", "Україна", "ещё"] {
        assert!(other_cyrillic(t), "{t}");
    }
}

#[test]
fn the_fonts_a_document_names() {
    let t = "---\nstyle.normal: font=\"Calibri\" size=11\n---\n{font=Arial}\nA font: no. [x]{font=\"Comic Sans MS\" size=9} font=no\n";
    let mut l = Vec::new();
    crate::rich::fonts_used(t, &mut |n| l.push(n.to_string()));
    assert_eq!(l, ["Calibri", "Arial", "Comic Sans MS"]);
}
