use crate::edit::Text;
use crate::*;

fn w(l: &Letter) -> i32 {
    if l.ch == OBJECT {
        40
    } else {
        8 * l.look.size.max(16) as i32 / 16
    }
}

/// The page as words: `B:` bold, `I:` italics and so on, per block.
fn show(t: &str, k: Kind) -> Vec<String> {
    let mut v = Vec::new();
    blocks(t, k, &mut |b| {
        let mut s = match b.what {
            What::Para => "p ".into(),
            What::Head(n) => format!("h{n} "),
            What::Item { depth, number, tick } => format!("li{depth}/{number}/{tick} "),
            What::Quote => "q ".into(),
            What::Code => "pre ".into(),
            What::Cell { row, col, head } => format!("{}{row},{col} ", if head { "th" } else { "td" }),
            What::Rule => "hr ".to_string(),
            What::Picture => "img ".into(),
            What::Box => "box ".into(),
            What::Empty => "- ".into(),
        };
        let own = b.what.look_for_tests();
        let mut was = own;
        letters(t, k, b, &mut |l| {
            for (m, c) in
                [(Mark::Bold, 'B'), (Mark::Italic, 'I'), (Mark::Code, 'C'), (Mark::Link, 'L'), (Mark::Strike, 'S')]
            {
                if l.look.has(m) != was.has(m) {
                    s.push_str(&format!("{{{}{c}}}", if l.look.has(m) { "" } else { "/" }));
                }
            }
            was = l.look;
            s.push(if l.ch == OBJECT { '#' } else { l.ch });
        });
        v.push(s);
    });
    v
}

impl What {
    fn look_for_tests(self) -> Look {
        self.look()
    }
}

fn with(t: &str, k: Kind, at: usize, f: impl FnOnce(&mut Text)) -> (String, usize) {
    let mut b = vec![0u8; 8192];
    b[..t.len()].copy_from_slice(t.as_bytes());
    let mut x = Text { b: &mut b, n: t.len(), at, kind: k };
    f(&mut x);
    (x.text().to_string(), x.at)
}

/// `|` in the text is the cursor.
fn ed(t: &str, k: Kind, f: impl FnOnce(&mut Text)) -> String {
    let at = t.find('¦').unwrap();
    let (mut s, at) = with(&t.replace('¦', ""), k, at, f);
    s.insert(at, '¦');
    s
}

/// Marked from `[` to `]`, written `«` and `»`.
fn mark(t: &str, k: Kind, m: Mark) -> String {
    let s = t.find('«').unwrap();
    let e = t.find('»').unwrap() - 2;
    let (r, _) = with(&t.replace(['«', '»'], ""), k, e, |x| {
        x.toggle(m, s, e);
    });
    r
}

use Kind::{Html, Md};

#[test]
fn markdown_blocks() {
    let t = "# Big **one**\n\nHello *there* and `code`,\nsame [link](http://x) end.\n\n- one\n- two\n  - deep\n3. three\n- [x] done\n\n> said\n> so\n\n---\n\n```rust\na *b*\n\nc\n```\n\n| A | B |\n|---|---|\n| 1 | **2** |\n\n![A cat](cat.png)\n\n<div>\nraw\n</div>\n";
    assert_eq!(
        show(t, Md),
        [
            "h1 Big one",
            "p Hello {I}there{/I} and {C}code{/C}, same {L}link{/L} end.",
            "li0/0/0 one",
            "li0/0/0 two",
            "li1/0/0 deep",
            "li0/3/0 three",
            "li0/0/2 done",
            "q said so",
            "hr #",
            "pre a *b*\n\nc",
            "th0,0 A",
            "th0,1 B",
            "td1,0 1",
            "td1,1 {B}2",
            "img #",
            "box #"
        ]
    );
}

#[test]
fn markdown_that_is_not_marks() {
    assert_eq!(show("2 * 3 * 4 and snake_case_name, a ** b", Md), ["p 2 * 3 * 4 and snake_case_name, a ** b"]);
    assert_eq!(show("\\*not\\* **open", Md), ["p *not* **open"]);
    assert_eq!(show("***both*** &amp; ~~old~~", Md), ["p {B}{I}both{/B}{/I} & {S}old"]);
    assert_eq!(show("one  \n> two\nthree   \n  four  ", Md), ["p one  ", "q two", "p three\nfour  "]);
    assert_eq!(show("Đura č ž **ш**", Md), ["p Đura č ž {B}ш"]);
}

#[test]
fn html_blocks() {
    let t = "<!DOCTYPE html>\n<html><head><title>x</title><style>p{}</style></head>\n<body>\n<h1>Big</h1>\n<p>Hello <b>bold <i>both</i></b> &amp; <a href=\"u\">link</a>\n  next</p>\nloose text<br>two\n<ul><li>one</li><li>two</li></ul><ol><li>first<li>second</ol>\n<blockquote><p>said</p></blockquote><hr>\n<table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td></td></tr></table>\n<pre>\na\n  b\n</pre><img src=\"cat.png\" alt=\"A cat\"><video src=v><p>no</p></video><!-- note -->\n</body></html>";
    assert_eq!(
        show(t, Html),
        [
            "h1 Big",
            "p Hello {B}bold {I}both{/B}{/I} & {L}link{/L} next",
            "p loose text\ntwo",
            "li0/0/0 one",
            "li0/0/0 two",
            "li0/1/0 first",
            "li0/2/0 second",
            "q said",
            "hr #",
            "th0,0 A",
            "th0,1 B",
            "td1,0 1",
            "td1,1 ",
            "pre a\n  b",
            "img #",
            "box #",
            "box #"
        ]
    );
}

#[test]
fn places_and_hits_agree() {
    for (t, k) in [
        ("# T\n\nsome **bold** words that go over the edge of the page\n\n| a | b |\n|--|--|\n| c | d |\n\n- x\n- y\n", Md),
        ("<h2>T</h2><p>some <b>bold</b> words that go over</p><ul><li>x</li></ul>", Html),
    ] {
        lay::places(t, k, &mut |p| {
            let c = caret(t, k, 160, &w, p);
            let back = hit(t, k, 160, &w, c.x, c.y + 2);
            let d = caret(t, k, 160, &w, back);
            assert_eq!((c.x, c.y), (d.x, d.y), "place {p} of {t:?}");
        });
        // Right to the end and left back pass the same places.
        let mut at = lay::snap(t, k, 0);
        let mut seen = vec![at];
        while right(t, k, at) != at {
            at = right(t, k, at);
            seen.push(at);
        }
        for &p in seen.iter().rev().skip(1) {
            at = left(t, k, at);
            assert_eq!(at, p);
        }
        // Down to the last row and up again.
        let mut down = 0;
        let mut a = 0;
        while up_down(t, k, 160, &w, a, 0, false) != a && down < 50 {
            a = up_down(t, k, 160, &w, a, 0, false);
            down += 1;
        }
        assert!((3..50).contains(&down), "{down}");
        for _ in 0..down {
            a = up_down(t, k, 160, &w, a, 0, true);
        }
        assert_eq!(caret(t, k, 160, &w, a).y, caret(t, k, 160, &w, 0).y);
    }
}

#[test]
fn rows_stay_on_the_page() {
    let t = "aaaa bbbb cccc dddd eeee ffff averyveryverylongwordthatdoesnotfitatall x\n";
    let mut n = 0;
    lay(t, Md, 80, &w, &mut |r| {
        n += 1;
        let words = r.letters.iter().rev().skip_while(|p| p.l.ch == ' ').next().map_or(0, |p| p.x + p.w);
        assert!(words <= 80, "{words}");
    });
    assert!(n >= 7);
}

#[test]
fn typing() {
    let t = |s: &str, k, c: &str| ed(s, k, |x| assert!(x.letter(c.as_bytes(), &[])));
    assert_eq!(t("ab¦", Md, "č"), "abč¦");
    assert_eq!(t("<p>ab¦</p>", Html, "<"), "<p>ab&lt;¦</p>");
    assert_eq!(t("<body>¦</body>", Html, "x"), "<body><p>x¦</p></body>");
    assert_eq!(t("| a¦ | b |\n|--|--|\n", Md, "|"), "| a\\|¦ | b |\n|--|--|\n");
    assert_eq!(
        ed("ab ¦", Md, |x| {
            x.letter(b"c", &[Mark::Bold]);
            x.letter(b"d", &[]);
        }),
        "ab **cd¦**"
    );
    assert_eq!(
        ed("**ab¦cd**", Md, |x| {
            x.letter(b"x", &[Mark::Bold]);
        }),
        "**ab**x¦**cd**"
    );
    assert_eq!(
        ed("<p>¦</p>", Html, |x| {
            x.letter(b"c", &[Mark::Italic]);
        }),
        "<p><em>c¦</em></p>"
    );
}

/// Words typed letter by letter come out whole, wherever they are typed.
#[test]
fn typing_words() {
    let words = "One two  &  three, četiri.";
    for (t, k) in [
        ("¦", Md),
        ("# ¦", Md),
        ("- ¦\n- x", Md),
        ("> ¦", Md),
        ("| ¦ | b |\n|--|--|\n", Md),
        ("```\n¦\n```", Md),
        ("a\n\n¦\n\nb", Md),
        ("¦", Html),
        ("<h1>¦</h1>\n<p>x</p>", Html),
        ("<ul>\n<li>¦</li>\n</ul>", Html),
        ("<table><tr><td>¦</td></tr></table>", Html),
        ("<body>\n<p>¦</p>\n</body>", Html),
        ("<pre>¦</pre>", Html),
    ] {
        let r = ed(t, k, |x| {
            for c in words.chars() {
                x.letter(c.encode_utf8(&mut [0; 4]).as_bytes(), &[]);
            }
        });
        let shown = show(&r.replace('¦', ""), k);
        let shown = shown.iter().map(|s| s.replace("  ", " ")).find(|s| s.contains("One")).unwrap_or_default();
        assert!(shown.ends_with("One two & three, četiri."), "{t:?} {k:?}: {r:?} {shown:?}");
    }
}

#[test]
fn enter_key() {
    let e = |s: &str, k| {
        ed(s, k, |x| {
            x.enter();
        })
    };
    assert_eq!(e("one¦ two", Md), "one\n\n¦two");
    assert_eq!(e("**one¦two**", Md), "**one**\n\n**¦two**");
    assert_eq!(e("- a¦", Md), "- a\n- ¦");
    assert_eq!(e("- a\n- ¦", Md), "- a\n\n¦");
    assert_eq!(e("2. a¦\n", Md), "2. a\n3. ¦\n");
    assert_eq!(e("# T¦\n\nx", Md), "# T\n\n¦\n\nx");
    assert_eq!(e("> a¦", Md), "> a\n>\n> ¦");
    assert_eq!(
        e("| a | b |\n|--|--|\n| c¦ | d |", Md),
        "| a | b |\n|--|--|\n| c | d |\n|  |¦  |".replace("|  |¦  |", "| ¦ |  |")
    );
    assert_eq!(e("<p>one¦two</p>", Html), "<p>one</p>\n<p>¦two</p>");
    assert_eq!(e("<p><b>one¦two</b></p>", Html), "<p><b>one</b></p>\n<p><b>¦two</b></p>");
    assert_eq!(e("<h1>T¦</h1><p>x</p>", Html), "<h1>T</h1>\n<p>¦</p><p>x</p>");
    assert_eq!(e("<ul><li>a¦</li></ul>", Html), "<ul><li>a</li>\n<li>¦</li></ul>");
    assert_eq!(e("<ul><li>a</li>\n<li>¦</li></ul>", Html), "<ul><li>a</li>\n</ul>\n<p>¦</p>");
}

#[test]
fn backspace_and_delete() {
    let b = |s: &str, k| {
        ed(s, k, |x| {
            x.backspace();
        })
    };
    assert_eq!(b("abč¦", Md), "ab¦");
    assert_eq!(b("a **b**¦ c", Md), "a ¦ c");
    assert_eq!(b("one\n\n¦two", Md), "one¦two");
    assert_eq!(b("# ¦T", Md), "¦T");
    assert_eq!(b("- a\n- ¦b", Md), "- a\n\n¦b");
    assert_eq!(b("one\n\n¦\n\ntwo", Md), "one¦\n\ntwo");
    assert_eq!(b("one\n\n![a](b)¦\n\ntwo", Md), "one¦\n\n\n\ntwo".replace("one¦\n\n\n\n", "one\n\n¦\n\n"));
    assert_eq!(b("<p>one</p>\n<p>¦two</p>", Html), "<p>one¦two</p>");
    assert_eq!(b("<p>a &amp;¦</p>", Html), "<p>a ¦</p>");
    assert_eq!(
        ed("on¦e", Md, |x| {
            x.delete();
        }),
        "on¦"
    );
    assert_eq!(
        ed("one¦\n\ntwo", Md, |x| {
            x.delete();
        }),
        "one¦two"
    );
    assert_eq!(
        ed("<p>one¦</p><p>two</p>", Html, |x| {
            x.delete();
        }),
        "<p>one¦two</p>"
    );
}

#[test]
fn ranges() {
    let cut = |t: &str, k| {
        let s = t.find('«').unwrap();
        let e = t.find('»').unwrap() - 2;
        let (mut r, at) = with(&t.replace(['«', '»'], ""), k, e, |x| {
            x.delete_range(s, e);
        });
        r.insert(at, '¦');
        r
    };
    assert_eq!(cut("a«bc»d", Md), "a¦d");
    assert_eq!(cut("a **b«old** an»d", Md), "a **b¦**d");
    assert_eq!(cut("on«e\n\nmid\n\nt»wo\n\nend", Md), "on¦wo\n\nend");
    assert_eq!(cut("<p>on«e</p><p>mid</p><p>t»wo</p><p>end</p>", Html), "<p>on¦wo</p><p>end</p>");
}

#[test]
fn bold_and_italics() {
    assert_eq!(mark("a «word» b", Md, Mark::Bold), "a **word** b");
    assert_eq!(mark("a **«word»** b", Md, Mark::Bold), "a word b");
    assert_eq!(mark("**one «two» three**", Md, Mark::Bold), "**one **two** three**");
    assert_eq!(mark("a« word »b", Md, Mark::Italic), "a *word* b");
    assert_eq!(mark("on«e\n\ntw»o", Md, Mark::Bold), "on**e**\n\n**tw**o");
    assert_eq!(mark("<p>a «word»</p>", Html, Mark::Bold), "<p>a <strong>word</strong></p>");
    assert_eq!(mark("<p><b>«word»</b></p>", Html, Mark::Bold), "<p>word</p>");
    assert_eq!(mark("- «a\n- b»", Md, Mark::Italic), "- *a*\n- *b*");
}

#[test]
fn block_kinds() {
    let s = |t: &str, k, w| {
        ed(t, k, |x| {
            x.set_block(w);
        })
    };
    let item = What::Item { depth: 0, number: 0, tick: 0 };
    assert_eq!(s("a¦b\n\nc", Md, What::Head(2)), "## a¦b\n\nc");
    assert_eq!(s("## a¦b", Md, What::Para), "a¦b");
    assert_eq!(s("a¦b", Md, item), "- a¦b");
    assert_eq!(s("- x\n- a¦\n- y", Md, What::Para), "- x\n\na¦\n\n- y");
    assert_eq!(s("a¦", Md, What::Code), "```\na¦\n```");
    assert_eq!(s("```\na¦\n```", Md, What::Para), "a¦");
    assert_eq!(s("<p>a¦</p>", Html, What::Head(1)), "<h1>a¦</h1>");
    assert_eq!(s("<p>a¦</p>", Html, item), "<ul><li>a¦</li></ul>");
    assert_eq!(s("<ul><li>x</li><li>a¦</li></ul>", Html, What::Para), "<ul><li>x</li></ul>\n<p>a¦</p>");
    assert_eq!(s("<p>a¦</p>", Html, What::Quote), "<blockquote><p>a¦</p></blockquote>");
    assert_eq!(s("<blockquote><p>a¦</p></blockquote>", Html, What::Para), "<p>a¦</p>");
}

#[test]
fn many_blocks_at_once() {
    let all = |t: &str, k, w| {
        with(t, k, 0, |x| {
            let n = x.n;
            x.set_blocks(0, n, w);
        })
        .0
    };
    let nums = What::Item { depth: 0, number: 1, tick: 0 };
    let dots = What::Item { depth: 0, number: 0, tick: 0 };
    assert_eq!(show(&all("a\n\nb\n\nc", Md, nums), Md), ["li0/1/0 a", "li0/2/0 b", "li0/3/0 c"]);
    assert_eq!(show(&all("- a\n- b\n", Md, dots), Md), ["p a", "p b"]);
    assert_eq!(show(&all("- a\n- b\n", Md, What::Quote), Md), ["q a", "q b"]);
    let h = all("<p>a</p><p>b</p>", Html, nums);
    assert_eq!(show(&h, Html), ["li0/1/0 a", "li0/2/0 b"], "{h}");
    assert_eq!(show(&all(&h, Html, nums), Html), ["p a", "p b"]);
    assert_eq!(show(&all("a", Md, What::Head(1)), Md), ["h1 a"]);
}

#[test]
fn tables_links_pictures() {
    let t = ed("ab¦\n\nc", Md, |x| {
        x.table(2, 2);
    });
    assert_eq!(t, "ab\n\n| ¦ |  |\n|---|---|\n|  |  |\n\nc");
    let t = ed(&t, Md, |x| {
        x.letter(b"q", &[]);
        x.tab(false);
        x.letter(b"r", &[]);
    });
    assert_eq!(show(&t.replace('¦', ""), Md)[1..3], ["th0,0 q", "th0,1 r"]);
    let t = ed("<p>ab¦</p>", Html, |x| {
        x.table(2, 1);
    });
    assert_eq!(t, "<p>ab</p>\n<table>\n<tr><th>¦</th></tr>\n<tr><td></td></tr>\n</table>");
    assert_eq!(
        ed("a word¦", Md, |x| {
            x.link(2, 6, "http://n");
        }),
        "a [word](http://n)¦"
    );
    assert_eq!(
        ed("a [wo¦rd](x)", Md, |x| {
            let a = x.at;
            x.link(a, a, "y");
        }),
        "a [wo¦rd](y)"
    );
    assert_eq!(
        ed("a [wo¦rd](x)", Md, |x| {
            let a = x.at;
            x.link(a, a, "");
        }),
        "a wo¦rd"
    );
    assert_eq!(
        ed("<p>a¦</p>", Html, |x| {
            let a = x.at;
            x.link(a, a, "u");
        }),
        "<p>a<a href=\"u\">u</a>¦</p>"
    );
    assert_eq!(
        ed("a¦", Md, |x| {
            x.rule();
        }),
        "a\n\n---¦"
    );
    assert_eq!(
        ed("a¦", Md, |x| {
            x.picture("c.png", "cat");
        }),
        "a\n\n![cat](c.png)¦"
    );
    assert_eq!(address("a [w](http://z) b", Md, 4), Some("http://z"));
    assert_eq!(address("<a href='z'>w</a>", Html, 13), Some("z"));
}

/// Any keys on any text: never a panic, always whole letters, and the
/// cursor stays at a place of the text.
#[test]
fn a_thousand_keys() {
    let texts = [
        ("# T\n\na **b *c* d** e\n\n- x\n  - y\n1. z\n\n> q\n\n```\nk\n```\n\n| a | b |\n|--|--|\n| c | d |\n\n![p](q)\n\n<b>r</b>\n", Md),
        ("<h1>T</h1><p>a <b>b <i>c</i></b> &amp; č</p><ul><li>x</ul><blockquote>q</blockquote><pre>k</pre><table><tr><td>a<td>b</table><img src=q><hr>end <", Html),
        ("", Md),
        ("", Html),
        ("****[](\n|a|\n|-|\n``` \n- [ ] \n>", Md),
    ];
    let mut seed = 7u32;
    let mut r = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 12) % n
    };
    for round in 0..40 {
        for (t, k) in texts {
            let mut b = vec![0u8; 4096];
            b[..t.len()].copy_from_slice(t.as_bytes());
            let mut x = Text { b: &mut b, n: t.len(), at: 0, kind: k };
            for step in 0..60 {
                let what = r(20);
                let mut ps = Vec::new();
                lay::places(x.text(), k, &mut |p| ps.push(p));
                if what < 6 {
                    x.at = ps[r(ps.len() as u32) as usize];
                }
                let (mut s, mut e) = (ps[r(ps.len() as u32) as usize], ps[r(ps.len() as u32) as usize]);
                if s > e {
                    (s, e) = (e, s);
                }
                let before = x.text().to_string();
                if std::env::var("TR").is_ok() {
                    eprintln!("{k:?} key {what} at {} {s} {e}: {before:?}", x.at);
                }
                match what {
                    0 => {
                        x.enter();
                    }
                    1 => {
                        x.backspace();
                    }
                    2 => {
                        x.delete();
                    }
                    3 => {
                        x.tab(r(2) == 0);
                    }
                    4 => {
                        x.set_block(
                            [
                                What::Para,
                                What::Head(2),
                                What::Quote,
                                What::Code,
                                What::Item { depth: 0, number: 1, tick: 0 },
                            ][r(5) as usize],
                        );
                    }
                    5 => {
                        x.link(x.at, x.at, "u");
                    }
                    6 => {
                        x.toggle([Mark::Bold, Mark::Italic, Mark::Code][r(3) as usize], s, e);
                    }
                    7 => {
                        x.delete_range(s, e);
                    }
                    8 => {
                        x.table(2, 2);
                    }
                    9 => {
                        x.letter(b"m", &[Mark::Bold, Mark::Italic]);
                    }
                    _ => {
                        x.letter(["a", "č", " ", "*", "<", "|", "_"][r(7) as usize].as_bytes(), &[]);
                    }
                }
                let now = core::str::from_utf8(&x.b[..x.n])
                    .unwrap_or_else(|_| panic!("round {round} step {step} key {what}: {before:?} at {s} {e}"))
                    .to_string();
                assert!(now.is_char_boundary(x.at), "key {what}: {before:?} -> {now:?} at {}", x.at);
                assert!(nested(&now) || !nested(&before) || k == Md, "key {what} at {s} {e}: {before:?} -> {now:?}");
                caret(&now, k, 200, &w, x.at);
            }
        }
    }
}

/// Whether `<strong>`, `<em>`, `<code>` and `<a>` close in the order they
/// opened.
fn nested(t: &str) -> bool {
    let mut open: Vec<&str> = Vec::new();
    for part in t.split('<').skip(1) {
        let name = part.split([' ', '>']).next().unwrap_or("");
        match name.strip_prefix('/') {
            Some(n) if ["strong", "em", "code", "a", "b", "i"].contains(&n) => {
                if open.pop() != Some(n) {
                    return false;
                }
            }
            None if ["strong", "em", "code", "a", "b", "i"].contains(&name) => open.push(name),
            _ => {}
        }
    }
    open.is_empty()
}

#[test]
fn web_page() {
    let web = |t: &str, p| {
        let mut s = String::new();
        to_html(t, p, &mut |x| s.push_str(x));
        s
    };
    assert_eq!(
        web("# T & co\n\nTekst sa *kurzivom*", true),
        "<h1>T &amp; co</h1>\n<p>Tekst sa <em>kurzivom</em></p>\n"
    );
    assert_eq!(
        web("a **b *c** d* [x](u?a&b)", true),
        "<p>a <strong>b <em>c</em></strong><em> d</em> <a href=\"u?a&amp;b\">x</a></p>\n"
    );
    assert_eq!(
        web("- a\n  - b\n- c\n1. d\n\n> q\n\n---", true),
        "<ul>\n<li>a\n<ul>\n<li>b</li>\n</ul>\n</li>\n<li>c</li>\n</ul>\n<ol>\n<li>d</li>\n</ol>\n<blockquote>\n<p>q</p>\n</blockquote>\n<hr />\n"
    );
    assert_eq!(
        web("| a | b |\n|--|--|\n| 1 |  |\n\n![w](f.png)\n\n```\nx < y\n```", true),
        "<table>\n<tr><th>a</th><th>b</th></tr>\n<tr><td>1</td><td></td></tr>\n</table>\n<p><img src=\"f.png\" alt=\"w\" /></p>\n<pre>x &lt; y\n</pre>\n"
    );
    assert_eq!(web("![w](f.png)\n\n<b>x</b>", false), "<p>w</p>\n");
    // What the export writes, the page reads back the same.
    let t = "# T\n\na **b** *c* `d`\n\n- x\n- y\n\n| a | b |\n|--|--|\n| 1 | 2 |\n";
    assert_eq!(show(&web(t, true), Html), show(t, Md));
}

/// Step 1600: a web page keeps the fonts, colours and merged cells; plain
/// text keeps only the words.
#[test]
fn html_and_words_of_a_dressed_text() {
    let md = "---\npage: A4\n---\n{.center before=12pt}\nMoj [crveni]{color=#c00000 size=14} tekst\n\n{.noborder}\n| A || C |\n|---|---|--:|\n| x | y | 1 |\n| ^^ | z | 2 |\n";
    let mut h = String::new();
    to_html(md, true, &mut |s| h.push_str(s));
    assert_eq!(
        h,
        "<p style=\"text-align:center;margin-top:12pt;\">Moj <span style=\"font-size:14pt;color:#c00000;\">crveni</span> tekst</p>\n<table class=\"plain\">\n<tr><th colspan=\"2\">A</th><th style=\"text-align:right\">C</th></tr>\n<tr><td rowspan=\"2\">x</td><td>y</td><td style=\"text-align:right\">1</td></tr>\n<tr><td>z</td><td style=\"text-align:right\">2</td></tr>\n</table>\n"
    );
    let mut w = String::new();
    crate::rich::words_only("Moj [**crveni** [link](a)]{.u} \\[tekst] [x](y)", &mut |s| w.push_str(s));
    assert_eq!(w, "Moj **crveni** [link](a) \\[tekst] [x](y)");
}
