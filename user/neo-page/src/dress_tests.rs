use crate::edit::Text;
use crate::rich::{self, Align, Attrs, Border, Stop, Style};
use crate::*;

fn with(t: &str, at: usize, f: impl FnOnce(&mut Text)) -> (String, usize) {
    let mut b = vec![0u8; 8192];
    b[..t.len()].copy_from_slice(t.as_bytes());
    let mut x = Text { b: &mut b, n: t.len(), at, kind: Kind::Md };
    f(&mut x);
    (x.text().to_string(), x.at)
}

fn show(t: &str) -> Vec<(What, String)> {
    let mut v = vec![];
    blocks(t, Kind::Md, &mut |b| {
        let mut s = String::new();
        letters(t, Kind::Md, b, &mut |l| s.push(l.ch));
        v.push((b.what, s));
    });
    v
}

#[test]
fn attributes_there_and_back() {
    for s in [
        ".title .center font=\"PT Serif\" size=14 color=#c00000",
        "size=10.5 mark=#fff200",
        "line=1.15 before=6pt after=12pt first=1.25cm left=-1cm",
        "tabs=3cm,8cm:r,12.5cm:c",
        ".light cols=3cm,4.5cm,2cm",
        ".nob .i .u .sup",
        ".besideright width=5cm",
    ] {
        let a = Attrs::parse(s).unwrap();
        let mut o = String::new();
        a.write(&mut |x| o.push_str(x));
        assert_eq!(o, s);
        assert_eq!(Attrs::parse(&o), Some(a));
    }
    for s in ["", "words here", ".nothing", "size=x", "font=\"open", "a=b", "1, 2, 3"] {
        assert_eq!(Attrs::parse(s), None, "{s}");
    }
    let mut t = Attrs::parse("tabs=3cm,8cm").unwrap().tabs.unwrap();
    t.toggle(2835, Stop::Right);
    assert_eq!(t.list()[1], (2835, Stop::Right));
    t.toggle(2850, Stop::Left);
    assert_eq!(t.n, 2);
    assert_eq!(rich::length("2,5cm"), Some(1417));
    assert_eq!(rich::length("1in"), Some(1440));
}

#[test]
fn spans_and_lines_of_attributes_are_not_words() {
    let t = "{.center line=1.5}\n# Naslov\n\nA [crvena [veza](x.md) i **deb**]{color=#c00 .u} kraj [a]\n\n{.right}\n- stavka\n";
    let v = show(t);
    assert_eq!(v[0], (What::Head(1), "Naslov".into()));
    assert_eq!(v[1].1, "A crvena veza i deb kraj [a]");
    assert_eq!(v[2].1, "stavka");
    let mut b = vec![];
    blocks(t, Kind::Md, &mut |x| b.push(*x));
    assert_eq!(attrs(t, Kind::Md, &b[0]).align, Some(Align::Center));
    assert!(attrs(t, Kind::Md, &b[1]).is_empty());
    assert_eq!(attrs(t, Kind::Md, &b[2]).align, Some(Align::Right));
    let mut red = String::new();
    letters(t, Kind::Md, &b[1], &mut |l| {
        if l.look.color == COLOR | 0xCC0000 && l.look.under {
            red.push(l.ch)
        }
    });
    assert_eq!(red, "crvena veza i deb");
    // Braces that say nothing known stay words.
    assert_eq!(show("{ovo je tekst}\nred")[0].1, "{ovo je tekst} red");
    assert_eq!(show("[a]{b}")[0].1, "[a]{b}");
}

#[test]
fn restyle_puts_spans_and_takes_them_off() {
    let set = Attrs::parse("size=14 .u").unwrap();
    let t = "Jedan **dva** tri";
    let e = t.len();
    let mut part = (0, 0);
    let (o, _) = with(t, 0, |x| part = x.restyle(6, e, &set, false).unwrap());
    assert_eq!(o, "Jedan [**dva** tri]{.u size=14}");
    // The marked part is where the letters are.
    assert_eq!(&o[part.0..part.1], "dva** tri");
    let (o, _) = with(&o, 0, |x| {
        x.restyle(part.0, part.1, &Attrs { color: Some(0xFF), ..Attrs::default() }, false);
    });
    assert_eq!(o, "Jedan [**dva** tri]{.u size=14 color=#0000ff}");
    let (o, _) = with(&o, 0, |x| {
        x.restyle(0, o.len(), &Attrs::default(), true);
    });
    assert_eq!(o, t.replace("**", ""));
    // One letter in the middle.
    let (o, at) = with("abc", 2, |x| {
        x.restyle(1, 2, &Attrs { raise: Some(1), ..Attrs::default() }, false);
    });
    assert_eq!((o.as_str(), at), ("a[b]{.sup}c", 3));
    // And its size back to the style's: 0 is not a size.
    let (o, _) = with("a[b]{.sup}c", 0, |x| {
        x.restyle(0, 11, &Attrs { raise: Some(0), ..Attrs::default() }, false);
    });
    assert_eq!(o, "abc");
}

#[test]
fn restyle_over_blocks_links_and_items() {
    let t = "# Naslov\n\nPrvi *red*\n\n- [veza](a.md) x\n- dva\n\nKraj";
    let set = Attrs { font: Some("PT Sans"), ..Attrs::default() };
    let (o, _) = with(t, 0, |x| {
        x.restyle(0, t.len() - 4, &set, false).unwrap();
    });
    assert_eq!(
        o,
        "# [Naslov]{font=\"PT Sans\"}\n\n[Prvi *red*]{font=\"PT Sans\"}\n\n- [[veza](a.md) x]{font=\"PT Sans\"}\n- [dva]{font=\"PT Sans\"}\n\nKraj"
    );
    let v = show(&o);
    assert_eq!(v[2].1, "veza x");
    assert_eq!(address(&o, Kind::Md, o.find("veza").unwrap() + 1), Some("a.md"));
    // Bold in a heading can go off; Unicode stays whole.
    let (o, _) = with("# Šćepan", 0, |x| {
        x.restyle(2, 10, &Attrs { bold: Some(false), ..Attrs::default() }, false);
    });
    assert_eq!(o, "# [Šćepan]{.nob}");
}

#[test]
fn paragraphs_get_and_lose_a_line() {
    let t = "Jedan\n\nDva";
    let center = |a: &mut Attrs| a.align = Some(Align::Center);
    let (o, at) = with(t, 8, |x| {
        assert!(x.set_attrs(0, 8, &center));
    });
    assert_eq!(o, "{.center}\nJedan\n\n{.center}\nDva");
    assert_eq!(&o[at..], "va");
    let (o, _) = with(&o, at, |x| {
        x.set_attrs(at, at, &|a| a.align = None);
    });
    assert_eq!(o, "{.center}\nJedan\n\nDva");
    // Enter goes on centred, a new page does not come twice.
    let (o, at) = with("{.center .newpage}\nJedan", 24, |x| {
        x.enter();
        x.letter(b"x", &[]);
    });
    assert_eq!(o, "{.center .newpage}\nJedan\n\n{.center}\nx");
    assert_eq!(at, o.len());
    // Backspace joins without the line between them.
    let (o, _) = with(&o, o.len(), |x| {
        x.backspace();
        x.backspace();
    });
    assert_eq!(o, "{.center .newpage}\nJedan");
    // An empty line gets its own.
    let (o, _) = with("A\n\n\n\nB", 3, |x| {
        x.set_attrs(3, 3, &center);
        x.letter(b"y", &[]);
    });
    assert_eq!(show(&o).iter().map(|b| b.1.clone()).filter(|s| !s.is_empty()).collect::<Vec<_>>(), ["A", "y", "B"]);
}

#[test]
fn typing_in_a_span_and_enter_in_it() {
    let t = "a [bc]{size=20} d";
    let (o, _) = with(t, 4, |x| {
        x.letter(b"x", &[]);
    });
    assert_eq!(o, "a [bxc]{size=20} d");
    let (o, _) = with(t, 4, |x| {
        x.enter();
    });
    assert_eq!(o, "a [b]{size=20}\n\n[c]{size=20} d");
    let (o, _) = with("[b]{size=20}", 2, |x| {
        x.backspace();
    });
    assert_eq!(o, "");
}

#[test]
fn styles_of_the_gallery() {
    let t = "Jedan\n\nDva";
    let (o, _) = with(t, 0, |x| x.set_style(0, 0, Style::Title));
    assert_eq!(o, "{.title}\nJedan\n\nDva");
    let (o, _) = with(&o, 10, |x| {
        assert_eq!(x.style_at(12), Style::Title);
        x.set_style(12, 12, Style::Head2);
    });
    assert_eq!(o, "## Jedan\n\nDva");
    let (o, _) = with(&o, 4, |x| x.set_style(4, 4, Style::Head2));
    assert_eq!(o, "## Jedan\n\nDva");
    let (o, _) = with(&o, 4, |x| x.set_style(4, 4, Style::Normal));
    assert_eq!(o, t);
}

#[test]
fn settings_of_the_document() {
    let (o, at) = with("Tekst", 3, |x| {
        x.set_setting("page", "A5 landscape");
        x.set_setting("margins", "2cm 1in");
        x.set_setting("style.h1", "size=30 color=#ff0000");
    });
    assert_eq!(o, "---\npage: A5 landscape\nmargins: 2cm 1in\nstyle.h1: size=30 color=#ff0000\n---\n\nTekst");
    assert_eq!(&o[at..], "st");
    let p = rich::paper(&o);
    assert_eq!((p.w, p.h, p.top, p.left), (11906, 8391, 1134, 1440));
    assert!(p.landscape());
    let s = rich::sheet(&rich::PLAIN).with(&o);
    assert_eq!((s.get(Style::Head1).size, s.get(Style::Head1).bold), (Some(60), Some(true)));
    assert_eq!(show(&o), [(What::Para, "Tekst".into())]);
    let (o, at) = with(&o, at, |x| {
        for k in ["page", "margins", "style.h1"] {
            x.set_setting(k, "");
        }
    });
    assert_eq!((o.as_str(), at), ("Tekst", 3));
    // A rule and words are not settings.
    assert_eq!(rich::front("---\nObičan red\n---\n").1, 0);
}

#[test]
fn rows_columns_and_merged_cells() {
    let t = "{.light}\n| a | b |\n|---|---|\n| c | d |\n\nx";
    let c = t.find("c |").unwrap();
    let (o, at) = with(t, c, |x| {
        x.row_add(false);
        x.letter(b"n", &[]);
    });
    assert_eq!(o, "{.light}\n| a | b |\n|---|---|\n| c | d |\n| n |  |\n\nx");
    let (o, _) = with(&o, at, |x| {
        x.column(true);
        x.letter(b"k", &[]);
    });
    assert_eq!(o, "{.light}\n| a |  | b |\n|---|---|---|\n| c |  | d |\n| n | k |  |\n\nx");
    let k = o.find("k |").unwrap();
    let (o, _) = with(&o, k, |x| {
        x.row_delete();
        x.column(false);
    });
    assert_eq!(o.replace(' ', ""), t.replace(' ', "").replace("|b|\n|---|---|", "|b|\n|---|---|"));
    // Merged: one cell with the words of both, and apart again.
    let c = t.find("c |").unwrap();
    let (o, _) = with(t, c, |x| {
        assert!(x.merge());
    });
    assert_eq!(o, "{.light}\n| a | b |\n|---|---|\n| c d ||\n\nx");
    assert_eq!(cell_span(&o, &block_at(&o, Kind::Md, c)), (2, 1));
    let (o, _) = with(&o, c, |x| {
        assert!(x.merge());
    });
    assert_eq!(show(&o)[3], (What::Cell { row: 1, col: 1, head: false }, "".into()));
    let a = t.find("a |").unwrap();
    let (o, _) = with(t, a, |x| {
        assert!(x.merge_down());
    });
    assert_eq!(o, "{.light}\n| a c | b |\n|---|---|\n| ^^ | d |\n\nx");
    assert_eq!(cell_span(&o, &block_at(&o, Kind::Md, a)), (1, 2));
    let mut b = vec![];
    blocks(&o, Kind::Md, &mut |x| b.push(*x));
    assert_eq!(attrs(&o, Kind::Md, &b[2]).border, Some(Border::Light));
}

#[test]
fn cutting_a_picture_takes_its_width() {
    let t = "Jedan\n\n{width=5cm}\n![a](b.png)\n\nDva";
    let (o, _) = with(t, 0, |x| {
        x.delete_range(5, t.find("\n\nDva").unwrap());
    });
    assert!(!o.contains("width"), "{o}");
    assert!(o.contains("Jedan") && o.contains("Dva"), "{o}");
}

#[test]
fn table_line_from_the_middle() {
    let mut b = [0u8; 400];
    let t = "a\n\n| a | b |\n|---|---|\n| c | d |\n\nz";
    b[..t.len()].copy_from_slice(t.as_bytes());
    let mut x = Text { b: &mut b, n: t.len(), at: t.find('d').unwrap(), kind: Kind::Md };
    let at = x.at;
    assert!(x.set_attrs(at, at, &|a| a.border = Some(crate::rich::Border::Light)));
    assert_eq!(x.text(), "a\n\n{.light}\n| a | b |\n|---|---|\n| c | d |\n\nz");
    assert_eq!(&x.text()[x.at..x.at + 1], "d");
}

/// A style picked on an empty line is the style of what is typed there.
#[test]
fn a_style_on_an_empty_line() {
    for (st, want) in
        [(Style::Head1, "one\n\n# New\n"), (Style::Title, "one\n\n{.title}\nNew\n"), (Style::Quote, "one\n\n> New\n")]
    {
        let (o, _) = with("one", 3, |x| {
            x.enter();
            let at = x.at;
            x.set_style(at, at, st);
            "New".chars().for_each(|c| {
                x.letter(c.encode_utf8(&mut [0; 4]).as_bytes(), &[]);
            });
        });
        assert_eq!(o.trim_end(), want.trim_end(), "{:?}", st);
    }
}
