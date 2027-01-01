//! Quill's styles and ruler (steps 1604 and 1605): how Text, Title,
//! Heading, Quote, Note and Code look, the sets that dress a whole
//! document at once, and the ruler with margins, indents and tab stops.
//!
//! End user: pick a style in the list on the strip; drag the marks on the
//! ruler. Power user: `QUILL STYLE <file> H1 size=30 color=#2040a0`,
//! `QUILL STYLE <file> SET BOOK`, `QUILL STYLE DEFAULT <set>`
//! (`ENVARC:quillset`), `SETENV quillunit inch`.
//!
//! Inspired by: Microsoft Word's style sheets (1983), MacWrite's ruler
//! (1984), PageStream (Amiga, 1986).

use crate::looks::now_text;
use crate::quillpaper::{Place, Set, RULER};
use crate::quillwin::{w, Doc, ACCENT, BAR, INK, MUTED};
use crate::tr;
use neo_gfx::Canvas;
use neo_page::rich::{self, Attrs, Sheet, Stop, Style, PLAIN, STYLES};
use neo_page::{Kind, What};

/// The styles' names, in the order of `STYLES`.
pub const NAMES: [(&str, &str); 8] = [
    ("Tekst", "Text"),
    ("Naslov dokumenta", "Title"),
    ("Naslov 1", "Heading 1"),
    ("Naslov 2", "Heading 2"),
    ("Naslov 3", "Heading 3"),
    ("Citat", "Quote"),
    ("Napomena", "Note"),
    ("Kod", "Code"),
];

/// A set: its SR and EN names and what it changes, over `PLAIN`.
pub type Dress = (&'static str, &'static str, [&'static str; 8]);

pub const SETS: [Dress; 5] = [
    ("Klasično", "Classic", ["", "", "", "", "", "", "", ""]),
    (
        "Knjiga",
        "Book",
        [
            "font=\"PT Serif\" size=11 line=1.25 after=0pt first=0.6cm .justify",
            "font=\"PT Serif\" size=28 first=0cm",
            "font=\"PT Serif\" size=18 .center first=0cm before=24pt after=12pt",
            "font=\"PT Serif\" size=14 first=0cm",
            "font=\"PT Serif\" size=12 .i first=0cm",
            "size=10 first=0cm before=6pt after=6pt",
            "font=\"PT Serif\"",
            "",
        ],
    ),
    (
        "Savremeno",
        "Modern",
        [
            "font=\"Open Sans\" size=11 line=1.3 after=8pt",
            "font=\"Open Sans\" size=30 .left color=#1f4e8c",
            "font=\"Open Sans\" size=20 color=#1f4e8c",
            "font=\"Open Sans\" size=15 color=#2f6fd0",
            "font=\"Open Sans\" size=12 color=#2f6fd0",
            "color=#1f4e8c",
            "font=\"Open Sans\" mark=#e8f0fb",
            "font=\"Fira Code\"",
        ],
    ),
    (
        "Pisaća mašina",
        "Typewriter",
        [
            "font=\"JetBrains Mono\" size=11 line=1.5 after=6pt",
            "font=\"JetBrains Mono\" size=18 .u",
            "font=\"JetBrains Mono\" size=14 .u",
            "font=\"JetBrains Mono\" size=12 .u",
            "font=\"JetBrains Mono\" size=11 .u",
            "",
            "font=\"JetBrains Mono\" mark=#f4f4f0",
            "",
        ],
    ),
    (
        "Srbija",
        "Serbia",
        [
            "font=\"PT Serif\" size=12",
            "font=\"PT Serif\" size=28 color=#a3182a",
            "font=\"PT Serif\" size=20 color=#a3182a",
            "font=\"PT Serif\" size=16 color=#1b3f7a",
            "font=\"PT Serif\" size=13 color=#1b3f7a",
            "color=#1b3f7a",
            "font=\"PT Sans\" mark=#fbeaec",
            "",
        ],
    ),
];

/// The set by its name, SR or EN, or its number from 1.
pub fn set_named(name: &str) -> Option<usize> {
    let plain = |s: &str| {
        let mut t = crate::Txt::new();
        for ch in s.chars() {
            let c = match ch.to_lowercase().next().unwrap_or(ch) {
                'č' | 'ć' => 'c',
                'š' => 's',
                'ž' => 'z',
                c => c,
            };
            t.push(c.encode_utf8(&mut [0; 4]));
        }
        t
    };
    let n = plain(name);
    SETS.iter()
        .position(|s| {
            [s.0, s.1].iter().any(|x| {
                let x = plain(x);
                x.as_str() == n.as_str() || x.as_str().split(' ').next() == Some(n.as_str())
            })
        })
        .or_else(|| name.parse::<usize>().ok().filter(|k| (1..=SETS.len()).contains(k)).map(|k| k - 1))
}

/// The set for documents that say nothing themselves.
pub fn usual() -> usize {
    set_named(now_text(b"quillset").trim()).unwrap_or(0)
}

/// How the styles look in this document.
pub fn sheet(t: &str) -> Sheet<'_> {
    let mut s = rich::sheet(&PLAIN);
    // Step 1684: the font of documents from Prefs.
    if let Some(f) = crate::fonts::document() {
        s.s[0].font = Some(f);
    }
    let k = usual();
    // A document with styles of its own is not dressed over.
    if k > 0 && !rich::front(t).0.contains("style.") {
        for (a, more) in s.s.iter_mut().zip(SETS[k].2) {
            if let Some(m) = Attrs::parse(more) {
                *a = a.over(&m);
            }
        }
    }
    s.with(t)
}

/// Writes a set into the document's own settings, so it looks the same
/// in Word, LibreOffice and on another Neo.
pub fn write_set(t: &mut neo_page::edit::Text, k: usize) -> bool {
    let mut ok = true;
    for (st, more) in STYLES.into_iter().zip(SETS[k].2) {
        let mut key = crate::Txt::new();
        key.push("style.");
        key.push(st.key());
        ok &= t.set_setting(key.as_str(), more);
    }
    ok
}

/// The document's title: its setting, the first Title or heading.
pub fn title(t: &str) -> &str {
    if let Some(v) = rich::setting(t, "title").filter(|v| !v.is_empty()) {
        return v;
    }
    let mut found = None;
    // Most have it on the first page: more is read only when not.
    let mut far = 4096;
    while found.is_none() {
        neo_page::blocks_in(t, Kind::Md, (0, far), &mut |b| {
            if found.is_none()
                && (matches!(b.what, What::Head(1)) || neo_page::attrs(t, Kind::Md, b).style == Some(Style::Title))
            {
                found = Some(b.inner);
            }
        });
        if far >= t.len() {
            break;
        }
        far *= 8;
    }
    found.map_or("", |(a, e)| t[a..e].trim_matches(['*', '_', ' ']))
}

// ------------------------------------------------ the ruler (step 1604)

/// What a press on the ruler took hold of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hold {
    /// The page's margins.
    Left,
    Right,
    /// The paragraph's: first line, left and right.
    First,
    Indent,
    Far,
    /// A tab stop, by its place.
    Tab(i16),
    /// Nothing: a new tab stop goes there.
    New,
    /// The corner: centimetres or inches.
    Unit,
}

pub fn inches() -> bool {
    let t = now_text(b"quillunit").trim();
    t.eq_ignore_ascii_case("inch") || t.eq_ignore_ascii_case("in")
}

/// The paragraph's own places: first, left, right (as set over its style).
pub fn indents<'a>(s: &Set<'a>, at: usize) -> (Attrs<'a>, i32, i32, i32) {
    let b = s.block(at);
    let own = neo_page::attrs(s.t, s.kind, &b);
    let st = neo_page::style_of(s.t, s.kind, &b);
    let a = s.sheet.get(st).over(&own);
    let of = |v: Option<i16>| v.unwrap_or(0) as i32;
    (a, of(a.first), of(a.left), of(a.right))
}

/// The marks on the ruler, in twips from the paper's edge.
fn marks(s: &Set, at: usize, f: &mut dyn FnMut(Hold, i32)) {
    let p = &s.paper;
    let (a, first, left, right) = indents(s, at);
    let x0 = p.left;
    f(Hold::First, x0 + left + first);
    f(Hold::Indent, x0 + left);
    f(Hold::Far, x0 + p.wide() - right);
    for t in a.tabs.unwrap_or_default().list() {
        f(Hold::Tab(t.0), x0 + t.0 as i32);
    }
}

/// What is under a press at `x`, `y` (from the ruler's top) on the ruler.
pub fn grab(p: &Place, s: &Set, at: usize, x: i32, y: i32) -> Hold {
    let x0 = p.x0(&s.paper);
    let mut best = (6, Hold::New);
    marks(s, at, &mut |h, tw| {
        let far = (x0 + p.px(tw) - x).abs();
        // The first line's mark hangs from the top, the others stand.
        let good = match h {
            Hold::First => y < 8,
            Hold::Indent | Hold::Far => y >= 7,
            _ => true,
        };
        if good && far < best.0 {
            best = (far, h);
        }
    });
    if best.1 == Hold::New {
        for (h, tw) in [(Hold::Left, s.paper.left), (Hold::Right, s.paper.w - s.paper.right)] {
            if (x0 + p.px(tw) - x).abs() < 5 {
                return h;
            }
        }
        if (0..18).contains(&(x - unit_x(p, s))) {
            return Hold::Unit;
        }
    }
    best.1
}

/// Where the unit stands: at the window's edge, or right of the marks
/// when those are there.
fn unit_x(p: &Place, s: &Set) -> i32 {
    let left = p.x0(&s.paper) + p.px(s.paper.left);
    if left < 26 {
        left.max(0) + 8
    } else {
        2
    }
}

pub fn draw_ruler(c: &Canvas, p: &Place, s: &Set, doc: &Doc) {
    let y = crate::quillpaper::top(false);
    c.rect(0, y, w(), RULER, BAR);
    c.rect(0, y + RULER - 1, w(), 1, 0xC8C4BA);
    let x0 = p.x0(&s.paper);
    let (wide, l, r) = (p.px(s.paper.w), p.px(s.paper.left), p.px(s.paper.w - s.paper.right));
    c.set_clip((0, y, w(), RULER));
    c.rect(x0, y + 2, wide, RULER - 5, 0xCFCCC4);
    c.rect(x0 + l, y + 2, r - l, RULER - 5, 0xFFFFFF);
    // A mark every half, a number every whole one, from the margin.
    let unit = if inches() { 1440 } else { 567 };
    for k in -20..80 {
        let x = x0 + p.px(s.paper.left + k * unit / 2);
        if x < x0 || x > x0 + wide {
            continue;
        }
        if k % 2 != 0 || k == 0 {
            c.rect(x, y + 5, 1, 4, LIGHT);
            continue;
        }
        let mut t = crate::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}", (k / 2).abs()));
        if p.px(unit) < 24 && k % 4 != 0 {
            c.rect(x, y + 4, 1, 6, LIGHT);
        } else {
            small(c, x, y + 4, t.as_str());
        }
    }
    // The unit, clear of the marks at the text's left edge.
    let x = unit_x(p, s);
    c.rect(x - 2, y, 19, RULER - 1, BAR);
    c.text(x, y - 1, if inches() { "in" } else { "cm" }, 1, MUTED);
    marks(s, doc.at, &mut |h, tw| {
        let x = x0 + p.px(tw);
        match h {
            Hold::First => (0..5).for_each(|k| c.rect(x - 4 + k, y + 1 + k, 9 - 2 * k, 1, ACCENT)),
            Hold::Indent | Hold::Far => (0..5).for_each(|k| c.rect(x - k, y + 8 + k, 1 + 2 * k, 1, ACCENT)),
            _ => {
                let (a, ..) = indents(s, doc.at);
                let kind = a.tabs.unwrap_or_default().list().iter().find(|t| Hold::Tab(t.0) == h).map(|t| t.1);
                c.rect(x, y + 5, 2, 7, INK);
                match kind {
                    Some(Stop::Center) => c.rect(x - 3, y + 11, 8, 2, INK),
                    Some(Stop::Right) => c.rect(x - 4, y + 11, 6, 2, INK),
                    _ => c.rect(x, y + 11, 6, 2, INK),
                }
            }
        }
    });
    c.clear_clip();
}

const LIGHT: u32 = 0x9A968C;

/// Little numbers, 3 by 5 dots.
fn small(c: &Canvas, x: i32, y: i32, t: &str) {
    const D: [u16; 10] = [0o75557, 0o26227, 0o71747, 0o71717, 0o55711, 0o74717, 0o74757, 0o71111, 0o75757, 0o75717];
    let n = t.len() as i32;
    let mut x = x - (n * 4 - 1) / 2;
    for b in t.bytes().filter(u8::is_ascii_digit) {
        let g = D[(b - b'0') as usize];
        for k in 0..15 {
            if g >> (14 - k) & 1 != 0 {
                c.rect(x + k % 3, y + k / 3, 1, 1, 0x5A574F);
            }
        }
        x += 4;
    }
}

/// Lets go of a mark at `tw` twips from the paper's edge: changes the
/// document. `kind` is the tab stop a click puts down.
pub fn drop(
    t: &mut neo_page::edit::Text,
    hold: Hold,
    tw: i32,
    kind: Stop,
    paper: (i32, i32, i32, i32, i32),
    ind: (i32, i32),
) -> bool {
    // To the nearest eighth of an inch or two millimetres.
    let step = if inches() { 90 } else { 113 };
    let snap = |v: i32| (v + v.signum() * step / 2) / step * step;
    let (w, top, right, bottom, left) = paper;
    let wide = w - left - right;
    let at = t.at;
    match hold {
        Hold::Unit => return false,
        Hold::Left | Hold::Right => {
            let v = snap(if hold == Hold::Left { tw } else { w - tw }).clamp(0, 5000).min(w / 2 - 720);
            let m = if hold == Hold::Left { [top, right, bottom, v] } else { [top, v, bottom, left] };
            return margins(t, m);
        }
        _ => {}
    }
    let x = tw - left;
    let (first, indent) = ind;
    let put = |v: i32| Some(snap(v).clamp(-3000, wide - 720) as i16);
    t.set_attrs(at, at, &|a| match hold {
        Hold::First => a.first = put(x - indent),
        // The first line stays where it is against the rest.
        Hold::Indent => a.left = put(x.max(-first.min(0))),
        Hold::Far => a.right = put((wide - x).max(0)),
        Hold::Tab(old) => {
            let mut tabs = a.tabs.unwrap_or_default();
            let was = tabs.list().iter().find(|q| q.0 == old).map_or(Stop::Left, |q| q.1);
            tabs.toggle(old, was);
            // Off the paper's words: it goes away.
            if x > 60 && x < wide + 300 {
                tabs.toggle(snap(x) as i16, was);
            }
            a.tabs = (tabs.n > 0).then_some(tabs);
        }
        Hold::New => {
            let mut tabs = a.tabs.unwrap_or_default();
            if x > 60 && x < wide {
                tabs.toggle(snap(x) as i16, kind);
            }
            a.tabs = (tabs.n > 0).then_some(tabs);
        }
        _ => {}
    })
}

/// Writes the margins: top, right, bottom and left in twips.
pub fn margins(t: &mut neo_page::edit::Text, m: [i32; 4]) -> bool {
    let mut line = crate::Txt::new();
    for (k, v) in m.into_iter().enumerate() {
        if k > 0 {
            line.push(" ");
        }
        rich::write_length(v.clamp(0, 5000) as i16, true, &mut |s| line.push(s));
    }
    t.set_setting("margins", line.as_str())
}

/// The name of the style at the cursor, for the strip.
pub fn name(st: Style) -> neo_rt::lang::Txt {
    let k = STYLES.iter().position(|s| *s == st).unwrap_or(0);
    tr(NAMES[k].0, NAMES[k].1)
}

/// Tells the desk (from SETENV, so at start too): Prefs shows it.
pub fn apply_env(name: &str) {
    if [
        "quillview",
        "quillset",
        "docfont",
        "quillunit",
        "quillcodes",
        "quillkeys",
        "quillfix",
        "quillwrite",
        "quillsound",
        "quillsheet",
        "quillfade",
        "quillgoal",
        "quillbar",
        "quillside",
        "quillmini",
        "quillpaper",
        "quillzoom",
        "quillnav",
        "quillstart",
        "quillpreview",
    ]
    .iter()
    .any(|n| name.eq_ignore_ascii_case(n))
    {
        use crate::quillwin::Show;
        let show = match crate::menus::quill_view() {
            Show::Page => 0,
            Show::Draft => 1,
            Show::Marks => 2,
        };
        neo_rt::tell_desk(
            neo_rt::MENU_PREFS,
            21,
            show | (usual() as u64) << 4
                | (inches() as u64) << 8
                | (crate::quillcodes::wanted() as u64) << 12
                | (crate::quillkeys::chosen() as u64) << 16
                | (crate::quillfix::on() as u64) << 20
                | crate::quillwrite::bits() << 24
                | crate::quilltabs::bits() << 40
                | crate::quillside::bits() << 43
                | (crate::quillmini::on() as u64) << 46
                | crate::quillsheet::bits() << 47
                | crate::quillnav::bits() << 52
                | (crate::quillstart::wanted() as u64) << 54
                | (crate::quillbrush::wanted() as u64) << 55,
        );
    }
}
