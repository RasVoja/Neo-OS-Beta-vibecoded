//! ODT (OpenDocument Text, LibreOffice and others): read into Markdown
//! and written from it.
//!
//! Kept: headings and styles, fonts, sizes, colours, highlight, underline,
//! raised letters, alignment, spacing, indents and tab stops (step 1600),
//! line and page breaks, links, lists with levels, quotes, code, tables
//! with merged cells, column widths and borders, pictures with their size
//! and place, the paper, margins, header and footer. Not kept, counted in
//! `lost`: drawings, notes, comments.

use crate::common::{self, less, whole, Cell, Files, Form, Para as P, Picture, Run, Sink};
use crate::docx::{style_for, PICTURES};
use crate::mdout::{Look, MdOut, Out, Para};
use crate::xml::{attr, decode, element, Tok, Toks};
use crate::{Error, Read};
use neo_page::rich::{self, Align, Attrs, Border, Paper, Sheet, Side, Stop, Style, Tabs, COLS, STOPS, STYLES};
use neo_zip::{Archive, Writer};

pub const MIME: &str = "application/vnd.oasis.opendocument.text";

fn member<'a>(zip: &Archive, name: &str, buf: &'a mut [u8]) -> Result<&'a str, Error> {
    let Some(e) = zip.find(name) else { return Ok("") };
    let n = zip.unpack(&e, buf).map_err(Error::Zip)?;
    Ok(core::str::from_utf8(&buf[..n]).unwrap_or(""))
}

/// What a style says: the kind it stands for (as in `docx.rs`: 1 to 6 a
/// heading, 7 a quote, 8 the title, 9 a caption, 10 code, 11 a note) and
/// what it adds to that kind.
#[derive(Clone, Copy, Default)]
struct Named<'a> {
    kind: u8,
    a: Attrs<'a>,
    code: bool,
    strike: bool,
}

/// A few styles remembered, so each span does not search the file again.
struct Cache<'a> {
    names: [&'a str; 32],
    vals: [Named<'a>; 32],
    n: usize,
}

fn kind_by(n: &str) -> u8 {
    let starts = |p: &str| n.get(..p.len()).is_some_and(|x| x.eq_ignore_ascii_case(p));
    if starts("Heading") || starts("Naslov") {
        return match n.bytes().last() {
            Some(d @ b'1'..=b'6') => d - b'0',
            _ => 1,
        };
    }
    if starts("Title") {
        return 8;
    }
    if starts("Subtitle") {
        return 2;
    }
    if starts("Quill_20_Note") {
        return 11;
    }
    if starts("Preformatted") || starts("Source_20_Code") {
        return 10;
    }
    if starts("Caption") || n == "Illustration" || n == "Figure" {
        return 9;
    }
    if starts("Quote") || starts("Citat") || starts("Block") || n.contains("Quotation") {
        return 7;
    }
    0
}

/// The properties in style element `el`, over nothing.
fn props<'a>(content: &'a str, styles: &'a str, el: &'a str) -> Named<'a> {
    let mut n = Named::default();
    let a = &mut n.a;
    let len = |s: &str, k: &str| attr(s, k).and_then(rich::length);
    for t in Toks::new(el) {
        let Tok::Open { name, attrs, .. } = t else { continue };
        match name {
            "style:text-properties" => {
                if let Some(w) = attr(attrs, "fo:font-weight") {
                    a.bold = Some(w == "bold" || w.parse::<u32>().is_ok_and(|v| v >= 600));
                }
                if let Some(s) = attr(attrs, "fo:font-style") {
                    a.italic = Some(s == "italic" || s == "oblique");
                }
                let f = attr(attrs, "style:font-name").map(|f| {
                    element(content, "style:font-face", "style:name", f)
                        .or_else(|| element(styles, "style:font-face", "style:name", f))
                        .and_then(|e| match Toks::new(e).next() {
                            Some(Tok::Open { attrs, .. }) => attr(attrs, "svg:font-family"),
                            _ => None,
                        })
                        .unwrap_or(f)
                });
                if let Some(f) = f.or_else(|| attr(attrs, "fo:font-family")) {
                    n.code = common::mono(f);
                    a.font = common::font_name(f).filter(|_| !n.code);
                }
                if let Some(s) = attr(attrs, "fo:font-size").filter(|s| s.ends_with("pt")).and_then(rich::length) {
                    a.size = Some((s / 10).clamp(8, 288) as u16);
                }
                if let Some(c) = attr(attrs, "fo:color") {
                    a.color = rich::colour(c);
                }
                if let Some(c) = attr(attrs, "fo:background-color") {
                    a.mark = rich::colour(c).filter(|c| *c != 0xFFFFFF);
                }
                if let Some(u) = attr(attrs, "style:text-underline-style") {
                    a.under = Some(u != "none");
                }
                if let Some(u) = attr(attrs, "style:text-line-through-style") {
                    n.strike = u != "none";
                }
                if let Some(p) = attr(attrs, "style:text-position") {
                    a.raise =
                        Some(if p.starts_with("super") || p.as_bytes()[0].is_ascii_digit() && !p.starts_with("0%") {
                            1
                        } else if p.starts_with("sub") || p.starts_with('-') {
                            -1
                        } else {
                            0
                        });
                }
            }
            "style:paragraph-properties" => {
                a.align = match attr(attrs, "fo:text-align") {
                    Some("center") => Some(Align::Center),
                    Some("end" | "right") => Some(Align::Right),
                    Some("justify") => Some(Align::Justify),
                    Some(_) => Some(Align::Left),
                    None => None,
                };
                if let Some(l) = attr(attrs, "fo:line-height").and_then(|l| l.strip_suffix('%')) {
                    a.line = l.split('.').next().and_then(|l| l.parse::<u16>().ok()).map(|l| l.clamp(50, 500));
                }
                a.before = len(attrs, "fo:margin-top");
                a.after = len(attrs, "fo:margin-bottom");
                a.left = len(attrs, "fo:margin-left");
                a.right = len(attrs, "fo:margin-right");
                a.first = len(attrs, "fo:text-indent");
                a.page = attr(attrs, "fo:break-before") == Some("page");
            }
            "style:tab-stop" => {
                if let Some(x) = len(attrs, "style:position") {
                    let s = match attr(attrs, "style:type") {
                        Some("right" | "char") => Stop::Right,
                        Some("center") => Stop::Center,
                        _ => Stop::Left,
                    };
                    let t = a.tabs.get_or_insert(Tabs::default());
                    if (t.n as usize) < STOPS {
                        t.at[t.n as usize] = (x, s);
                        t.n += 1;
                    }
                }
            }
            _ => {}
        }
    }
    n
}

fn find<'a>(content: &'a str, styles: &'a str, name: &str) -> Option<&'a str> {
    element(content, "style:style", "style:name", name).or_else(|| element(styles, "style:style", "style:name", name))
}

fn parent(el: &str) -> &str {
    match Toks::new(el).next() {
        Some(Tok::Open { attrs, .. }) => attr(attrs, "style:parent-style-name").unwrap_or(""),
        _ => "",
    }
}

/// A style with its parents under it: up to one Quill has a name for when
/// `stop`, else all of them.
fn chain<'a>(content: &'a str, styles: &'a str, name: &'a str, stop: bool) -> Named<'a> {
    let mut all = Named::default();
    let mut name = name;
    for _ in 0..8 {
        let kind = kind_by(name);
        if stop && kind != 0 {
            all.kind = kind;
            break;
        }
        if stop && matches!(name, "Standard" | "Text_20_body") {
            break;
        }
        let Some(el) = find(content, styles, name) else { break };
        let own = props(content, styles, el);
        let page = all.a.page | own.a.page;
        all.a = own.a.over(&all.a);
        all.a.page = page;
        all.code |= own.code;
        all.strike |= own.strike;
        name = parent(el);
        if name.is_empty() {
            break;
        }
    }
    all
}

impl<'a> Cache<'a> {
    fn get(&mut self, content: &'a str, styles: &'a str, name: &'a str) -> Named<'a> {
        if name.is_empty() {
            return Named::default();
        }
        if let Some(i) = self.names[..self.n].iter().position(|&x| x == name) {
            return self.vals[i];
        }
        let st = chain(content, styles, name, true);
        if self.n < self.names.len() {
            self.names[self.n] = name;
            self.vals[self.n] = st;
            self.n += 1;
        }
        st
    }
}

/// The file's styles as Quill's eight, whole.
fn read_sheet(styles: &str) -> Option<[Option<Attrs<'_>>; 8]> {
    // The paragraphs' defaults, not the drawings'.
    let mut from = 0;
    let base = loop {
        let k = from + styles[from..].find("<style:default-style")?;
        let end = styles[k..].find("</style:default-style>").map_or(styles.len(), |e| k + e);
        let el = &styles[k..end];
        if let Some(Tok::Open { attrs, .. }) = Toks::new(el).next() {
            if attr(attrs, "style:family") == Some("paragraph") {
                break props("", styles, el).a;
            }
        }
        from = end;
    };
    let bare = Attrs {
        font: Some("Times New Roman"),
        size: Some(24),
        color: Some(0),
        bold: Some(false),
        italic: Some(false),
        align: Some(Align::Left),
        line: Some(100),
        before: Some(0),
        after: Some(0),
        first: Some(0),
        left: Some(0),
        right: Some(0),
        ..Attrs::default()
    };
    let bare = Attrs { page: false, tabs: None, ..bare.over(&base) };
    let mut all = [None; 8];
    // Names as LibreOffice and Quill write them.
    let names: [(&str, u8); 9] = [
        ("Text_20_body", 0),
        ("Standard", 0),
        ("Title", 8),
        ("Heading_20_1", 1),
        ("Heading_20_2", 2),
        ("Heading_20_3", 3),
        ("Quotations", 7),
        ("Quill_20_Note", 11),
        ("Preformatted_20_Text", 10),
    ];
    for (name, kind) in names {
        let st = style_for(kind);
        let slot = &mut all[STYLES.iter().position(|s| *s == st).unwrap_or(0)];
        if slot.is_some() || find("", styles, name).is_none() {
            continue;
        }
        let own = chain("", styles, name, false);
        let mut a = bare.over(&own.a);
        a.page = false;
        if own.code || a.font.is_some_and(common::mono) {
            a.font = whole(&rich::sheet(&rich::PLAIN), st).font;
        }
        *slot = Some(a);
    }
    if all[0].is_none() {
        all[0] = Some(bare);
    }
    Some(all)
}

/// The paper, from the first master page; header and footer into `hb`, `fb`.
fn read_paper<'b>(styles: &str, hb: &'b mut [u8], fb: &'b mut [u8]) -> Paper<'b> {
    let mut p = Paper::default();
    let master = styles
        .find("<style:master-page")
        .map_or("", |k| &styles[k..styles[k..].find("</style:master-page>").map_or(styles.len(), |e| k + e)]);
    let layout = match Toks::new(master).next() {
        Some(Tok::Open { attrs, .. }) => attr(attrs, "style:page-layout-name").unwrap_or(""),
        _ => "",
    };
    let el = element(styles, "style:page-layout", "style:name", layout).unwrap_or("");
    let (mut hh, mut fh, mut foot) = (0, 0, false);
    for t in Toks::new(el) {
        match t {
            Tok::Open { name: "style:page-layout-properties", attrs, .. } => {
                let set = |k: &str, v: &mut i32| {
                    if let Some(l) = attr(attrs, k).and_then(rich::length) {
                        *v = l.max(0) as i32;
                    }
                };
                set("fo:page-width", &mut p.w);
                set("fo:page-height", &mut p.h);
                for k in ["fo:margin", "fo:margin-top"] {
                    set(k, &mut p.top);
                }
                for k in ["fo:margin", "fo:margin-bottom"] {
                    set(k, &mut p.bottom);
                }
                for k in ["fo:margin", "fo:margin-left"] {
                    set(k, &mut p.left);
                }
                for k in ["fo:margin", "fo:margin-right"] {
                    set(k, &mut p.right);
                }
            }
            Tok::Open { name: "style:footer-style", .. } => foot = true,
            Tok::Open { name: "style:header-footer-properties", attrs, .. } => {
                let l = |k: &str| attr(attrs, k).and_then(rich::length).unwrap_or(0) as i32;
                let h = l("fo:min-height").max(l("svg:height"));
                if foot {
                    fh = h;
                } else {
                    hh = h;
                }
            }
            _ => {}
        }
    }
    let (mut ho, mut fo) = (Out::new(hb), Out::new(fb));
    let (mut now, mut skip) = (0, false);
    for t in Toks::new(master) {
        let o = if now == 1 { &mut ho } else { &mut fo };
        match t {
            Tok::Open { name: "style:header", empty: false, .. } => now = 1,
            Tok::Open { name: "style:footer", empty: false, .. } => now = 2,
            Tok::Open { name: "style:header-first" | "style:footer-first", .. } => p.first = true,
            Tok::Close("style:header" | "style:footer") => now = 0,
            _ if now == 0 => {}
            Tok::Open { name: "text:tab", .. } => o.s(" | "),
            Tok::Open { name: "text:s", .. } => o.s(" "),
            Tok::Open { name: "text:page-number", empty, .. } => {
                o.s("{page}");
                skip = !empty;
            }
            Tok::Open { name: "text:page-count", empty, .. } => {
                o.s("{pages}");
                skip = !empty;
            }
            Tok::Close("text:page-number" | "text:page-count") => skip = false,
            Tok::Text(s) if !skip => decode(s, |x| x.split(['\n', '|']).for_each(|x| o.s(x))),
            _ => {}
        }
    }
    let (hn, fn_) = (ho.n, fo.n);
    p.header = core::str::from_utf8(&hb[..hn]).unwrap_or("").trim();
    p.footer = core::str::from_utf8(&fb[..fn_]).unwrap_or("").trim();
    if !p.header.is_empty() {
        p.top += hh;
    }
    if !p.footer.is_empty() {
        p.bottom += fh;
    }
    p.first &= !(p.header.is_empty() && p.footer.is_empty());
    p
}

/// Whether list style `name` numbers its items at `level` (from 1).
fn list_numbered(content: &str, styles: &str, name: &str, level: usize) -> bool {
    let el = element(content, "text:list-style", "style:name", name)
        .or_else(|| element(styles, "text:list-style", "style:name", name));
    let Some(el) = el else { return false };
    let mut d = [0u8; 4];
    let lv = {
        let mut o = Out::new(&mut d);
        o.num(level);
        o.n
    };
    let lv = core::str::from_utf8(&d[..lv]).unwrap_or("1");
    for t in Toks::new(el) {
        if let Tok::Open { name, attrs, .. } = t {
            if attr(attrs, "text:level") == Some(lv) {
                return name == "text:list-level-style-number";
            }
        }
    }
    false
}

/// A table's cell style: how its borders look.
fn cell_border(content: &str, name: &str) -> Option<Border> {
    let el = element(content, "style:style", "style:name", name)?;
    for t in Toks::new(el) {
        if let Tok::Open { name: "style:table-cell-properties", attrs, .. } = t {
            if attrs.contains("#d0d0d0") {
                return Some(Border::Light);
            }
            let any = ["fo:border", "fo:border-left", "fo:border-top", "fo:border-bottom"]
                .iter()
                .any(|k| attr(attrs, k).is_some_and(|v| v != "none"));
            return if any { None } else { Some(Border::None) };
        }
    }
    Some(Border::None)
}

/// Reads an ODT into Markdown. Pictures are named `<dir>/<file>`; with no
/// `dir` they are left out and counted.
pub fn read(data: &[u8], dir: &str, scratch: &mut [u8], out: &mut [u8]) -> Result<Read, Error> {
    let zip = Archive::open(data).map_err(Error::Zip)?;
    if zip.find("content.xml").is_none() {
        return Err(Error::NotOdt);
    }
    let (a, rest) = scratch.split_at_mut(scratch.len() / 4);
    let styles = member(&zip, "styles.xml", a)?;
    let content = member(&zip, "content.xml", rest)?;

    let mut m = MdOut::new(out);
    let (mut hb, mut fb) = ([0u8; 256], [0u8; 256]);
    let paper = read_paper(styles, &mut hb, &mut fb);
    let sheet = read_sheet(styles);
    if !styles.is_empty() {
        common::front(&mut m.o, &paper, sheet.as_ref());
    }
    let sheet_of = |st: Style| -> Attrs {
        let k = STYLES.iter().position(|s| *s == st).unwrap_or(0);
        sheet.as_ref().and_then(|s| s[k]).unwrap_or(Attrs::default())
    };
    let mut cache = Cache { names: [""; 32], vals: [Named::default(); 32], n: 0 };
    // Letters of the open spans; the paragraph's own at the bottom.
    let mut stack = [(Attrs::default(), false, false); 12];
    let mut depth = 0usize;
    let mut base = sheet_of(Style::Normal);
    let mut in_para = false;
    let mut skip = 0u32;
    let mut skip_tag = "";
    // Lists: depth, the outer list's style, counters by level, and
    // whether the next paragraph is an item's first.
    let mut list_depth = 0usize;
    let mut list_style = "";
    let mut counters = [0u32; 9];
    let mut item_first = false;
    let mut cell_depth = 0u32;
    let mut table = Attrs::default();
    let mut span = 1usize;
    // A second paragraph in the cell.
    let mut more = false;
    // Rows the cells above still cover, by column.
    let mut down = [0u32; COLS];
    let mut link_target = "";
    let mut in_link = false;
    // A frame: its width, place, file and words, written at its end.
    let mut frame: Option<(Attrs, &str)> = None;
    let mut words = "";
    let mut in_words = false;
    let mut caption = false;

    let mut tk = Toks::new(content);
    // Straight to the body.
    for t in tk.by_ref() {
        if matches!(t, Tok::Open { name: "office:text", .. }) {
            break;
        }
    }
    macro_rules! look {
        () => {{
            let (a, code, strike) = stack[depth];
            let base = Attrs { bold: base.bold.or(Some(false)), italic: base.italic.or(Some(false)), ..base };
            let mut r = less(a, &base).of_letters();
            let head = cell_depth > 0 && m.rows == 0;
            let bold = a.bold == Some(true) && base.bold != Some(true) && !head;
            let italic = a.italic == Some(true) && base.italic != Some(true);
            r.bold = r.bold.filter(|b| !*b);
            r.italic = r.italic.filter(|b| !*b);
            if code {
                r.font = None;
            }
            if in_link {
                (r.under, r.color) = (None, None);
            }
            Look { bold, italic, strike, code, rich: r }
        }};
    }
    for t in tk {
        if skip > 0 {
            match t {
                Tok::Open { name, empty: false, .. } if name == skip_tag => skip += 1,
                Tok::Close(name) if name == skip_tag => skip -= 1,
                _ => {}
            }
            continue;
        }
        if frame.is_some() {
            match t {
                Tok::Open { name: "draw:image", attrs, .. } => {
                    let f = attr(attrs, "xlink:href").unwrap_or("");
                    if let Some(x) = &mut frame {
                        // A second image is the same one in another format.
                        if x.1.is_empty() && f.contains("Pictures/") {
                            x.1 = f.rsplit('/').next().unwrap_or("");
                        }
                    }
                }
                Tok::Open { name: "svg:desc" | "svg:title", empty: false, .. } => in_words = true,
                Tok::Close("svg:desc" | "svg:title") => in_words = false,
                Tok::Text(s) if in_words => words = s,
                Tok::Open { name: "draw:text-box", empty: false, .. } => {
                    frame = None;
                    m.lost += 1;
                    skip = 1;
                    skip_tag = "draw:text-box";
                }
                Tok::Close("draw:frame") => {
                    if let Some((set, file)) = frame.take() {
                        if file.is_empty() || dir.is_empty() {
                            m.lost += 1;
                        } else {
                            m.picture(dir, file, words, &set);
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        match t {
            Tok::Open { name, attrs, empty } => match name {
                "text:h" | "text:p" => {
                    let st = cache.get(content, styles, attr(attrs, "text:style-name").unwrap_or(""));
                    let level = attr(attrs, "text:outline-level").and_then(|v| v.parse::<u8>().ok());
                    let kind = match (name, st.kind) {
                        ("text:h", 8) => 8,
                        ("text:h", _) => level.unwrap_or(1).clamp(1, 6),
                        (_, k) => k,
                    };
                    let para = if list_depth > 0 && item_first {
                        let lv = (list_depth - 1).min(8);
                        counters[lv] += 1;
                        for c in counters.iter_mut().skip(lv + 1) {
                            *c = 0;
                        }
                        Para::Item {
                            numbered: list_numbered(content, styles, list_style, lv + 1),
                            level: lv as u8,
                            no: counters[lv],
                        }
                    } else if list_depth > 0 {
                        // A second paragraph in one item: a line of its own.
                        Para::Plain
                    } else {
                        match kind {
                            1..=6 => Para::Heading(kind),
                            7 => Para::Quote,
                            10 => Para::Code,
                            _ => Para::Plain,
                        }
                    };
                    item_first = false;
                    caption = kind == 9 && cell_depth == 0;
                    base = sheet_of(style_for(kind));
                    depth = 0;
                    stack[0] = (st.a.of_letters(), st.code && kind != 10, st.strike);
                    in_para = !empty && !caption;
                    if caption {
                        // The picture above has these words already.
                        continue;
                    }
                    if cell_depth == 0 {
                        m.start(para);
                        let mut a = less(st.a, &base);
                        a = Attrs {
                            align: a.align,
                            line: a.line,
                            before: a.before,
                            after: a.after,
                            first: a.first,
                            left: a.left,
                            right: a.right,
                            tabs: a.tabs,
                            page: st.a.page,
                            style: match kind {
                                8 => Some(Style::Title),
                                11 => Some(Style::Note),
                                _ => None,
                            },
                            ..Attrs::default()
                        };
                        if list_depth > 0 {
                            (a.first, a.left, a.tabs, a.before, a.after) = (None, None, None, None, None);
                        }
                        if para != Para::Code {
                            m.attrs = a;
                        }
                    } else {
                        let k = m.column();
                        if m.rows == 0 && k < COLS {
                            m.align[k] = match st.a.align {
                                Some(Align::Center) => 1,
                                Some(Align::Right) => 2,
                                _ => 0,
                            };
                        }
                        // Paragraphs in one cell: a space between them.
                        if core::mem::replace(&mut more, true) {
                            m.text(" ", Look::default());
                        }
                    }
                    if empty && cell_depth == 0 {
                        m.end();
                    }
                }
                "text:span" if in_para && !empty => {
                    let st = cache.get(content, styles, attr(attrs, "text:style-name").unwrap_or(""));
                    let below = stack[depth];
                    if depth + 1 < stack.len() {
                        depth += 1;
                        let mut a = below.0.over(&st.a.of_letters());
                        if st.code {
                            a.font = None;
                        }
                        stack[depth] = (a, below.1 || st.code, below.2 || st.strike);
                    }
                }
                "text:a" if in_para && !empty => {
                    link_target = attr(attrs, "xlink:href").unwrap_or("");
                    in_link = true;
                    m.link_start();
                }
                "text:s" if in_para => {
                    let c = attr(attrs, "text:c").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).min(64);
                    let l = look!();
                    for _ in 0..c {
                        m.text(" ", l);
                    }
                }
                "text:tab" if in_para => m.tab(),
                "text:line-break" if in_para => m.line_break(),
                "text:soft-page-break" => {}
                "text:list" if !empty => {
                    if list_depth == 0 {
                        list_style = attr(attrs, "text:style-name").unwrap_or("");
                        counters = [0; 9];
                    }
                    list_depth += 1;
                }
                "text:list-item" | "text:list-header" => item_first = name == "text:list-item",
                "table:table" if !empty && cell_depth == 0 => {
                    m.start(Para::Cell);
                    table = Attrs::default();
                    down = [0; COLS];
                }
                "table:table-column" if cell_depth == 0 => {
                    let n = attr(attrs, "table:number-columns-repeated").and_then(|v| v.parse().ok()).unwrap_or(1usize);
                    let w = attr(attrs, "table:style-name")
                        .and_then(|n| element(content, "style:style", "style:name", n))
                        .and_then(|e| {
                            Toks::new(e).find_map(|t| match t {
                                Tok::Open { name: "style:table-column-properties", attrs, .. } => {
                                    attr(attrs, "style:column-width").and_then(rich::length)
                                }
                                _ => None,
                            })
                        });
                    for _ in 0..n.min(COLS) {
                        if (table.ncols as usize) < COLS {
                            table.cols[table.ncols as usize] = w.unwrap_or(0);
                            table.ncols += 1;
                        }
                    }
                }
                "table:table-cell" => {
                    cell_depth += 1;
                    if cell_depth == 1 {
                        more = false;
                        m.start(Para::Cell);
                        if m.rows == 0 && m.column() == 0 {
                            let c = &table.cols[..table.ncols as usize];
                            let (lo, hi) = (c.iter().min().copied().unwrap_or(0), c.iter().max().copied().unwrap_or(0));
                            let wide: i32 = c.iter().map(|c| *c as i32).sum();
                            if lo == 0 || hi - lo < 40 && (wide - paper.wide()).abs() < 400 {
                                (table.ncols, table.cols) = (0, [0; COLS]);
                            }
                            table.border = attr(attrs, "table:style-name").and_then(|n| cell_border(content, n));
                        }
                        m.attrs = table;
                        let n = |k: &str| attr(attrs, k).and_then(|v| v.parse::<usize>().ok()).unwrap_or(1);
                        span = n("table:number-columns-spanned");
                        let k = m.column();
                        if k < COLS {
                            down[k] = n("table:number-rows-spanned") as u32 - 1;
                        }
                    }
                    if empty {
                        if cell_depth == 1 {
                            m.cell_end();
                            m.cell_wide(span - 1);
                        }
                        cell_depth -= 1;
                    }
                }
                "table:covered-table-cell" if cell_depth == 0 => {
                    let k = m.column();
                    // Those at the right of a wide cell are written with it.
                    if k < COLS && down[k] > 0 && k >= m.column() && span <= 1 {
                        down[k] -= 1;
                        m.start(Para::Cell);
                        m.up();
                        m.cell_end();
                    } else {
                        span = span.saturating_sub(1).max(1);
                    }
                    skip = u32::from(!empty);
                    skip_tag = name;
                }
                "draw:frame" if !empty => {
                    let mut set = Attrs {
                        width: attr(attrs, "svg:width").and_then(rich::length).map(|w| w.max(150)),
                        ..Attrs::default()
                    };
                    let el = attr(attrs, "draw:style-name").and_then(|n| find(content, styles, n)).unwrap_or("");
                    for t in Toks::new(el) {
                        if let Tok::Open { name: "style:graphic-properties", attrs: g, .. } = t {
                            let beside = !matches!(attr(g, "style:wrap"), None | Some("none"));
                            if beside && attr(attrs, "text:anchor-type") != Some("as-char") {
                                set.side = Some(match attr(g, "style:horizontal-pos") {
                                    Some("left" | "from-left") => Side::Left,
                                    _ => Side::Right,
                                });
                            }
                        }
                    }
                    if set.side.is_none() {
                        set.align = m.attrs.align.filter(|a| *a != Align::Center);
                    }
                    words = "";
                    in_words = false;
                    frame = Some((set, ""));
                }
                "draw:frame" | "draw:image" | "draw:custom-shape" | "text:note" | "office:annotation" | "draw:g" => {
                    m.lost += 1;
                    skip = u32::from(!empty);
                    skip_tag = name;
                }
                "text:tracked-changes" | "text:sequence-decls" | "office:forms" | "text:bookmark-start" => {
                    skip = u32::from(!empty);
                    skip_tag = name;
                }
                _ => {}
            },
            Tok::Close(name) => match name {
                "text:h" | "text:p" => {
                    in_para = false;
                    if cell_depth == 0 && !caption {
                        m.end();
                    }
                    caption = false;
                }
                "text:span" => depth = depth.saturating_sub(1),
                "text:a" if in_link => {
                    m.link_end(link_target);
                    in_link = false;
                }
                "text:list" => {
                    list_depth = list_depth.saturating_sub(1);
                    if list_depth > 0 {
                        // Deeper counters start again in the next sublist.
                        for c in counters.iter_mut().skip(list_depth) {
                            *c = 0;
                        }
                    }
                }
                "table:table-cell" => {
                    if cell_depth == 1 {
                        m.cell_end();
                        m.cell_wide(span - 1);
                    }
                    cell_depth = cell_depth.saturating_sub(1);
                }
                "table:table-row" if cell_depth == 0 => {
                    span = 1;
                    m.row_end();
                }
                "table:table" if cell_depth == 0 => m.table_end(),
                "office:text" => break,
                _ => {}
            },
            Tok::Text(s) if in_para => {
                // ODF: runs of white space in text count as one space.
                let look = look!();
                let mut space = false;
                decode(s, |p| {
                    let mut from = 0;
                    for (i, c) in p.char_indices() {
                        if c == ' ' || c == '\n' || c == '\t' || c == '\r' {
                            if i > from {
                                m.text(&p[from..i], look);
                                space = false;
                            }
                            if !space {
                                m.text(" ", look);
                                space = true;
                            }
                            from = i + 1;
                        }
                    }
                    if from < p.len() {
                        m.text(&p[from..], look);
                        space = false;
                    }
                });
            }
            Tok::Text(_) => {}
        }
    }
    let lost = m.lost;
    let n = m.finish()?;
    Ok(Read { n, lost })
}

// ------------------------------------------------------------ writing

const NS: &str = r##" xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" office:version="1.3""##;

fn list_styles(o: &mut Out) {
    for (name, number) in [("L1", false), ("L2", true)] {
        o.s("<text:list-style style:name=\"");
        o.s(name);
        o.s("\">");
        for l in 1..=9usize {
            if number {
                o.s("<text:list-level-style-number text:level=\"");
                o.num(l);
                o.s("\" style:num-suffix=\".\" style:num-format=\"");
                o.s(["1", "a", "i"][(l - 1) % 3]);
                o.s("\">");
            } else {
                o.s("<text:list-level-style-bullet text:level=\"");
                o.num(l);
                o.s("\" text:bullet-char=\"");
                o.s(["•", "◦", "▪"][(l - 1) % 3]);
                o.s("\">");
            }
            o.s("<style:list-level-properties text:list-level-position-and-space-mode=\"label-alignment\"><style:list-level-label-alignment text:label-followed-by=\"listtab\" fo:text-indent=\"-0.635cm\" fo:margin-left=\"");
            // 1.27 cm a level, in hundredths.
            let h = 127 * l;
            o.num(h / 100);
            o.s(".");
            if h % 100 < 10 {
                o.s("0");
            }
            o.num(h % 100);
            o.s("cm\"/></style:list-level-properties>");
            o.s(if number { "</text:list-level-style-number>" } else { "</text:list-level-style-bullet>" });
        }
        o.s("</text:list-style>");
    }
}

/// Twips as points, with two places.
fn pt(o: &mut Out, key: &str, v: i32) {
    o.s(" ");
    o.s(key);
    o.s(if v < 0 { "=\"-" } else { "=\"" });
    let h = v.unsigned_abs() as usize * 5;
    o.num(h / 100);
    if h % 100 > 0 {
        o.s(".");
        o.num(h % 100 / 10);
        o.num(h % 10);
    }
    o.s("pt\"");
}

fn text_props(o: &mut Out, a: &Attrs, strike: bool, code: bool) {
    let l = a.of_letters();
    if l.is_empty() && !strike && !code {
        return;
    }
    o.s("<style:text-properties");
    if let Some(f) = if code { Some("Courier New") } else { l.font } {
        o.s(" fo:font-family=\"'");
        o.esc(f);
        o.s("'\"");
    }
    if let Some(s) = l.size {
        pt(o, "fo:font-size", s as i32 * 10);
    }
    for (key, c) in [(" fo:color=\"#", l.color), (" fo:background-color=\"#", l.mark)] {
        if let Some(c) = c {
            o.s(key);
            rich::hex(c, &mut |s| o.s(s));
            o.s("\"");
        }
    }
    if let Some(b) = l.bold {
        o.s(if b { " fo:font-weight=\"bold\"" } else { " fo:font-weight=\"normal\"" });
    }
    if let Some(b) = l.italic {
        o.s(if b { " fo:font-style=\"italic\"" } else { " fo:font-style=\"normal\"" });
    }
    if l.under == Some(true) {
        o.s(" style:text-underline-style=\"solid\" style:text-underline-width=\"auto\" style:text-underline-color=\"font-color\"");
    }
    if strike {
        o.s(" style:text-line-through-style=\"solid\"");
    }
    match l.raise {
        Some(1) => o.s(" style:text-position=\"super 58%\""),
        Some(-1) => o.s(" style:text-position=\"sub 58%\""),
        _ => {}
    }
    o.s("/>");
}

fn para_props(o: &mut Out, a: &Attrs, keep: bool) {
    o.s("<style:paragraph-properties");
    if let Some(v) = a.align {
        o.s(" fo:text-align=\"");
        o.s(match v {
            Align::Left => "start",
            Align::Center => "center",
            Align::Right => "end",
            Align::Justify => "justify",
        });
        o.s("\"");
    }
    if let Some(l) = a.line {
        o.s(" fo:line-height=\"");
        o.num(l as usize);
        o.s("%\"");
    }
    for (key, v) in [
        ("fo:margin-top", a.before),
        ("fo:margin-bottom", a.after),
        ("fo:margin-left", a.left),
        ("fo:margin-right", a.right),
        ("fo:text-indent", a.first),
    ] {
        if let Some(v) = v {
            pt(o, key, v as i32);
        }
    }
    if a.page {
        o.s(" fo:break-before=\"page\"");
    }
    if keep {
        o.s(" fo:keep-with-next=\"always\"");
    }
    match a.tabs {
        Some(t) => {
            o.s("><style:tab-stops>");
            for (x, s) in t.list() {
                o.s("<style:tab-stop");
                pt(o, "style:position", *x as i32);
                o.s(match s {
                    Stop::Left => "/>",
                    Stop::Center => " style:type=\"center\"/>",
                    Stop::Right => " style:type=\"right\"/>",
                });
            }
            o.s("</style:tab-stops></style:paragraph-properties>");
        }
        None => o.s("/>"),
    }
}

/// An automatic style: for letters (`parent` is empty) or paragraphs.
#[derive(Clone, Copy, PartialEq)]
struct Auto<'t> {
    parent: &'static str,
    a: Attrs<'t>,
    strike: bool,
    code: bool,
}

const AUTOS: usize = 32;

struct Doc<'o, 'b, 't> {
    o: &'o mut Out<'b>,
    auto: &'o mut Out<'b>,
    files: &'o dyn Files,
    pics: &'o mut [&'t str; PICTURES],
    npics: usize,
    /// The last styles made, and how many in all.
    seen: [Option<(Auto<'t>, usize)>; AUTOS],
    made: usize,
    tables: usize,
    cell: &'static str,
    /// The open lists' kinds.
    open: [bool; 9],
    levels: usize,
    jc: Align,
    /// After a space, or at the start: the next one is an element.
    space: bool,
    head: bool,
}

impl<'t> Doc<'_, '_, 't> {
    /// The number of a style with these properties, made if need be.
    fn style(&mut self, s: Auto<'t>) -> usize {
        if let Some((_, n)) = self.seen.iter().flatten().find(|x| x.0 == s) {
            return *n;
        }
        self.made += 1;
        let n = self.made;
        self.seen[n % AUTOS] = Some((s, n));
        let o = &mut *self.auto;
        o.s("<style:style style:name=\"");
        o.s(if s.parent.is_empty() { "T" } else { "P" });
        o.num(n);
        if s.parent.is_empty() {
            o.s("\" style:family=\"text\">");
        } else {
            o.s("\" style:family=\"paragraph\" style:parent-style-name=\"");
            o.s(s.parent);
            o.s("\">");
            para_props(o, &s.a, false);
        }
        text_props(o, &s.a, s.strike, s.code);
        o.s("</style:style>");
        n
    }
    fn close_lists(&mut self, to: usize) {
        while self.levels > to {
            self.o.s("</text:list-item></text:list>");
            self.levels -= 1;
        }
    }
    fn letters(&mut self, t: &str) {
        // Spaces beyond one, and tabs, are elements in ODF.
        let mut from = 0;
        for (i, _) in t.match_indices(' ') {
            if i > from {
                self.space = false;
            }
            if self.space {
                self.o.esc(&t[from..i]);
                self.o.s("<text:s/>");
                from = i + 1;
            } else {
                self.o.esc(&t[from..i + 1]);
                from = i + 1;
                self.space = true;
            }
        }
        if from < t.len() {
            self.o.esc(&t[from..]);
            self.space = false;
        }
    }
    /// Opens a span for the run's look; true if one was needed.
    fn open_run(&mut self, r: &Run<'t>) -> bool {
        let mut a = r.rich.of_letters();
        if self.head && a.bold == Some(false) {
            a.bold = None;
        }
        if r.bold || self.head {
            a.bold = Some(true);
        }
        if r.italic {
            a.italic = Some(true);
        }
        if a.is_empty() && !r.strike && !r.code {
            return false;
        }
        let n = self.style(Auto { parent: "", a, strike: r.strike, code: r.code });
        self.o.s("<text:span text:style-name=\"T");
        self.o.num(n);
        self.o.s("\">");
        true
    }
}

impl<'t> Sink<'t> for Doc<'_, '_, 't> {
    fn para(&mut self, p: &P<'t>) {
        self.head = matches!(p.form, Form::Cell { head: true });
        self.space = true;
        let mut a = p.a;
        let parent = match p.form {
            Form::Head(h) => {
                ["Heading_20_1", "Heading_20_2", "Heading_20_3", "Heading_20_4", "Heading_20_5", "Heading_20_6"]
                    [h.clamp(1, 6) as usize - 1]
            }
            Form::Item { .. } => "List",
            Form::Code => "Preformatted_20_Text",
            Form::Caption => "Caption",
            Form::Rule => "Horizontal_20_Line",
            Form::Cell { .. } => "Table_20_Contents",
            Form::Body => match p.style {
                Style::Title => "Title",
                Style::Quote => "Quotations",
                Style::Note => "Quill_20_Note",
                _ => "Text_20_body",
            },
        };
        match p.form {
            Form::Cell { .. } => {
                a = Attrs::default();
                if self.jc != Align::Left {
                    a.align = Some(self.jc);
                }
            }
            Form::Code | Form::Caption => a = Attrs::default(),
            _ => {}
        }
        if let Form::Item { numbered, depth, .. } = p.form {
            let want = (depth as usize + 1).min(9);
            // Same level, other kind at the top: a new list.
            if self.levels >= 1 && want == 1 && self.open[0] != numbered {
                self.close_lists(0);
            }
            if self.levels >= want {
                self.close_lists(want);
                self.o.s("</text:list-item><text:list-item>");
            } else {
                while self.levels < want {
                    self.o.s("<text:list");
                    if self.levels == 0 {
                        self.o.s(if numbered { " text:style-name=\"L2\"" } else { " text:style-name=\"L1\"" });
                    }
                    self.o.s("><text:list-item>");
                    self.open[self.levels] = numbered;
                    self.levels += 1;
                }
            }
        } else {
            self.close_lists(0);
        }
        let n = if a.is_empty() { 0 } else { self.style(Auto { parent, a, strike: false, code: false }) };
        self.o.s(if matches!(p.form, Form::Head(_)) {
            "<text:h text:style-name=\""
        } else {
            "<text:p text:style-name=\""
        });
        if n > 0 {
            self.o.s("P");
            self.o.num(n);
        } else {
            self.o.s(parent);
        }
        if let Form::Head(h) = p.form {
            self.o.s("\" text:outline-level=\"");
            self.o.num(h as usize);
        }
        self.o.s("\">");
        if let Form::Item { tick: t @ 1..=2, .. } = p.form {
            self.letters(if t == 2 { "☑ " } else { "☐ " });
        }
    }
    fn run(&mut self, t: &str, r: &Run<'t>) {
        if let Some(target) = r.link {
            self.o.s("<text:a xlink:type=\"simple\" xlink:href=\"");
            self.o.esc(target);
            self.o.s("\" text:style-name=\"Internet_20_link\">");
        }
        let span = self.open_run(r);
        self.letters(t);
        if span {
            self.o.s("</text:span>");
        }
        if r.link.is_some() {
            self.o.s("</text:a>");
        }
    }
    fn tab(&mut self, r: &Run<'t>) {
        let span = self.open_run(r);
        self.o.s("<text:tab/>");
        if span {
            self.o.s("</text:span>");
        }
        self.space = true;
    }
    fn line_break(&mut self) {
        self.o.s("<text:line-break/>");
        self.space = true;
    }
    fn end(&mut self, p: &P<'t>) {
        self.o.s(if matches!(p.form, Form::Head(_)) { "</text:h>" } else { "</text:p>" });
        self.head = false;
    }
    fn picture(&mut self, p: &Picture<'t>) {
        if self.files.size(p.file).is_none() || self.npics >= PICTURES {
            let words = if p.words.is_empty() { p.file } else { p.words };
            if p.inside || p.words.is_empty() {
                self.run(words, &Run::default());
            }
            return;
        }
        self.pics[self.npics] = p.file;
        self.npics += 1;
        let k = self.npics;
        let o = &mut *self.o;
        o.s("<draw:frame draw:style-name=\"");
        o.s(match p.side {
            Side::Left => "frL",
            Side::Right => "frR",
            _ => "fr",
        });
        o.s("\" draw:name=\"Slika ");
        o.num(k);
        o.s(if p.side == Side::Line { "\" text:anchor-type=\"as-char\"" } else { "\" text:anchor-type=\"paragraph\"" });
        pt(o, "svg:width", p.w);
        pt(o, "svg:height", p.h);
        o.s("><draw:image xlink:href=\"Pictures/");
        common::image_name(o, k, p.file);
        o.s("\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/>");
        if !p.words.is_empty() {
            o.s("<svg:desc>");
            o.esc(p.words);
            o.s("</svg:desc>");
        }
        o.s("</draw:frame>");
    }
    fn table(&mut self, a: &Attrs<'t>, cols: &[i32]) {
        self.close_lists(0);
        self.tables += 1;
        let k = self.tables;
        self.cell = match a.border {
            Some(Border::Light) => "CellLight",
            Some(Border::None) => "CellNone",
            _ => "Cell",
        };
        let au = &mut *self.auto;
        au.s("<style:style style:name=\"Tab");
        au.num(k);
        au.s("\" style:family=\"table\"><style:table-properties");
        pt(au, "style:width", cols.iter().sum());
        au.s(" fo:margin-top=\"4pt\" fo:margin-bottom=\"8pt\" table:align=\"left\" table:border-model=\"collapsing\"/></style:style>");
        self.o.s("<table:table table:name=\"Tabela ");
        self.o.num(k);
        self.o.s("\" table:style-name=\"Tab");
        self.o.num(k);
        self.o.s("\">");
        for (c, w) in cols.iter().enumerate() {
            let au = &mut *self.auto;
            au.s("<style:style style:name=\"Tab");
            au.num(k);
            au.s(".");
            au.num(c + 1);
            au.s("\" style:family=\"table-column\"><style:table-column-properties");
            pt(au, "style:column-width", *w);
            au.s("/></style:style>");
            self.o.s("<table:table-column table:style-name=\"Tab");
            self.o.num(k);
            self.o.s(".");
            self.o.num(c + 1);
            self.o.s("\"/>");
        }
    }
    fn row(&mut self) {
        self.o.s("<table:table-row>");
    }
    fn cell(&mut self, c: Cell) {
        let Cell::Own(w, h, a) = c else {
            return self.o.s("<table:covered-table-cell/>");
        };
        self.jc = a;
        self.o.s("<table:table-cell table:style-name=\"");
        self.o.s(self.cell);
        self.o.s("\" office:value-type=\"string\"");
        for (key, v) in [(" table:number-columns-spanned=\"", w), (" table:number-rows-spanned=\"", h)] {
            if v > 1 {
                self.o.s(key);
                self.o.num(v);
                self.o.s("\"");
            }
        }
        self.o.s(">");
    }
    fn cell_end(&mut self, c: Cell) {
        if matches!(c, Cell::Own(..)) {
            self.o.s("</table:table-cell>");
        }
        self.jc = Align::Left;
    }
    fn row_end(&mut self) {
        self.o.s("</table:table-row>");
    }
    fn table_end(&mut self, _: bool) {
        self.o.s("</table:table>");
    }
}

/// How far from the paper's edge a header and a footer stand.
const EDGE: i32 = 709;

fn styles_part(o: &mut Out, sheet: &Sheet, paper: &Paper, title: &str) {
    o.s("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-styles");
    o.s(NS);
    o.s("><office:styles><style:default-style style:family=\"paragraph\"><style:paragraph-properties style:tab-stop-distance=\"36pt\"/>");
    let n = whole(sheet, Style::Normal);
    text_props(o, &n, false, false);
    o.s("</style:default-style><style:style style:name=\"Standard\" style:family=\"paragraph\" style:class=\"text\"/>");
    let list: [(&str, &str, Style, usize); 14] = [
        ("Text_20_body", "Text body", Style::Normal, 0),
        ("Title", "Title", Style::Title, 0),
        ("Heading_20_1", "Heading 1", Style::Head1, 1),
        ("Heading_20_2", "Heading 2", Style::Head2, 2),
        ("Heading_20_3", "Heading 3", Style::Head3, 3),
        ("Heading_20_4", "Heading 4", Style::Head3, 4),
        ("Heading_20_5", "Heading 5", Style::Head3, 5),
        ("Heading_20_6", "Heading 6", Style::Head3, 6),
        ("Quotations", "Quotations", Style::Quote, 0),
        ("Quill_20_Note", "Quill Note", Style::Note, 0),
        ("Preformatted_20_Text", "Preformatted Text", Style::Code, 0),
        ("List", "List", Style::Normal, 0),
        ("Table_20_Contents", "Table Contents", Style::Normal, 0),
        ("Caption", "Caption", Style::Normal, 0),
    ];
    for (id, name, st, level) in list {
        o.s("<style:style style:name=\"");
        o.s(id);
        o.s("\" style:display-name=\"");
        o.s(name);
        o.s("\" style:family=\"paragraph\" style:parent-style-name=\"Standard\"");
        if level > 0 {
            o.s(" style:next-style-name=\"Text_20_body\" style:default-outline-level=\"");
            o.num(level);
            o.s("\"");
        }
        o.s(">");
        let mut a = whole(sheet, st);
        match id {
            "Caption" => (a.italic, a.size, a.align) = (Some(true), Some(20), Some(Align::Center)),
            "List" => a.after = Some(40),
            "Table_20_Contents" => (a.before, a.after) = (Some(0), Some(0)),
            _ => {}
        }
        para_props(o, &a, level > 0);
        text_props(o, &a, false, st == Style::Code);
        o.s("</style:style>");
    }
    o.s(concat!(
        r##"<style:style style:name="Horizontal_20_Line" style:display-name="Horizontal Line" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:border-bottom="0.5pt solid #000000" fo:padding="0.05cm"/></style:style>"##,
        r##"<style:style style:name="Internet_20_link" style:display-name="Internet link" style:family="text"><style:text-properties fo:color="#2f6fd0" style:text-underline-style="solid" style:text-underline-width="auto" style:text-underline-color="font-color"/></style:style>"##,
        r##"</office:styles><office:automatic-styles>"##
    ));
    let wide = paper.wide();
    for name in ["Header", "Footer"] {
        o.s("<style:style style:name=\"");
        o.s(name);
        o.s("\" style:family=\"paragraph\" style:parent-style-name=\"Standard\"><style:paragraph-properties><style:tab-stops><style:tab-stop");
        pt(o, "style:position", wide / 2);
        o.s(" style:type=\"center\"/><style:tab-stop");
        pt(o, "style:position", wide);
        o.s(" style:type=\"right\"/></style:tab-stops></style:paragraph-properties></style:style>");
    }
    let (head, foot) = (!paper.header.is_empty(), !paper.footer.is_empty());
    // The header's room is a part of the margin here.
    let edge = |m: i32, on: bool| if on { m.min(EDGE) } else { m };
    o.s("<style:page-layout style:name=\"pm1\"><style:page-layout-properties");
    pt(o, "fo:page-width", paper.w);
    pt(o, "fo:page-height", paper.h);
    o.s(if paper.landscape() {
        " style:print-orientation=\"landscape\""
    } else {
        " style:print-orientation=\"portrait\""
    });
    pt(o, "fo:margin-top", edge(paper.top, head));
    pt(o, "fo:margin-bottom", edge(paper.bottom, foot));
    pt(o, "fo:margin-left", paper.left);
    pt(o, "fo:margin-right", paper.right);
    o.s("/>");
    for (on, tag, m) in [(head, "header", paper.top), (foot, "footer", paper.bottom)] {
        if on {
            o.s("<style:");
            o.s(tag);
            o.s("-style><style:header-footer-properties");
            pt(o, "fo:min-height", m - edge(m, true));
            pt(o, if tag == "header" { "fo:margin-bottom" } else { "fo:margin-top" }, 0);
            o.s("/></style:");
            o.s(tag);
            o.s("-style>");
        }
    }
    o.s("</style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name=\"Standard\" style:page-layout-name=\"pm1\">");
    for (what, tag, st) in [(paper.header, "header", "Header"), (paper.footer, "footer", "Footer")] {
        if what.is_empty() {
            continue;
        }
        o.s("<style:");
        o.s(tag);
        o.s("><text:p text:style-name=\"");
        o.s(st);
        o.s("\">");
        for (k, part) in common::three(what).iter().enumerate() {
            if k > 0 {
                o.s("<text:tab/>");
            }
            common::fields(part, title, &mut |s, f| match f {
                0 => o.esc(s),
                1 => o.s("<text:page-number text:select-page=\"current\">1</text:page-number>"),
                _ => o.s("<text:page-count>1</text:page-count>"),
            });
        }
        o.s("</text:p></style:");
        o.s(tag);
        o.s(">");
        if paper.first {
            o.s("<style:");
            o.s(tag);
            o.s("-first><text:p/></style:");
            o.s(tag);
            o.s("-first>");
        }
    }
    o.s("</style:master-page></office:master-styles></office:document-styles>");
}

const AUTO: &str = concat!(
    r##"<style:style style:name="Cell" style:family="table-cell"><style:table-cell-properties fo:padding-left="0.15cm" fo:padding-right="0.15cm" fo:padding-top="0.03cm" fo:padding-bottom="0.03cm" fo:border="0.5pt solid #000000"/></style:style>"##,
    r##"<style:style style:name="CellLight" style:family="table-cell"><style:table-cell-properties fo:padding-left="0.15cm" fo:padding-right="0.15cm" fo:padding-top="0.03cm" fo:padding-bottom="0.03cm" fo:border="0.5pt solid #d0d0d0"/></style:style>"##,
    r##"<style:style style:name="CellNone" style:family="table-cell"><style:table-cell-properties fo:padding-left="0.15cm" fo:padding-right="0.15cm" fo:padding-top="0.03cm" fo:padding-bottom="0.03cm" fo:border="none"/></style:style>"##,
    r##"<style:style style:name="fr" style:family="graphic"><style:graphic-properties style:vertical-pos="top" style:vertical-rel="baseline"/></style:style>"##,
    r##"<style:style style:name="frL" style:family="graphic"><style:graphic-properties style:wrap="parallel" style:number-wrapped-paragraphs="no-limit" style:horizontal-pos="left" style:horizontal-rel="paragraph" style:vertical-pos="top" style:vertical-rel="paragraph" fo:margin-right="0.3cm" fo:margin-bottom="0.2cm"/></style:style>"##,
    r##"<style:style style:name="frR" style:family="graphic"><style:graphic-properties style:wrap="parallel" style:number-wrapped-paragraphs="no-limit" style:horizontal-pos="right" style:horizontal-rel="paragraph" style:vertical-pos="top" style:vertical-rel="paragraph" fo:margin-left="0.3cm" fo:margin-bottom="0.2cm"/></style:style>"##,
);

/// Writes Quill's Markdown as an ODT; returns its length in `out`.
pub fn write(
    src: &str,
    files: &dyn Files,
    scratch: &mut [u8],
    out: &mut [u8],
    date: u16,
    time: u16,
) -> Result<usize, Error> {
    let paper = rich::paper(src);
    let sheet = common::sheet(src);
    let title = common::title(src);
    let mut pics = [""; PICTURES];
    // The automatic styles stand before the words in the file, but are
    // known only after them: two buffers, put together in the third.
    let all = scratch.len();
    let (body, rest) = scratch.split_at_mut(all * 2 / 5);
    let (auto, whole_doc) = rest.split_at_mut(all / 10);
    let mut o = Out::new(body);
    let mut au = Out::new(auto);
    let npics = {
        let mut d = Doc {
            o: &mut o,
            auto: &mut au,
            files,
            pics: &mut pics,
            npics: 0,
            seen: [None; AUTOS],
            made: 0,
            tables: 0,
            cell: "Cell",
            open: [false; 9],
            levels: 0,
            jc: Align::Left,
            space: true,
            head: false,
        };
        common::walk(src, &paper, files, &mut d);
        d.close_lists(0);
        d.npics
    };
    if o.full || au.full {
        return Err(Error::TooBig);
    }
    let mut c = Out::new(&mut whole_doc[..]);
    c.s("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-content");
    c.s(NS);
    c.s("><office:automatic-styles>");
    c.s(AUTO);
    c.bytes(&au.b[..au.n]);
    list_styles(&mut c);
    c.s("</office:automatic-styles><office:body><office:text>");
    c.bytes(&o.b[..o.n]);
    c.s("</office:text></office:body></office:document-content>");
    if c.full {
        return Err(Error::TooBig);
    }
    let cn = c.n;
    let meta = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:meta=\"urn:oasis:names:tc:opendocument:xmlns:meta:1.0\" office:version=\"1.3\">",
        "<office:meta><meta:generator>Neo Boing Platinum OS Quill</meta:generator></office:meta></office:document-meta>"
    );
    let mut z = Writer::new(out);
    let packed = |z: &mut Writer, name: &str, data: &[u8]| z.add_packed(name, data, date, time).map_err(Error::Zip);
    // The mimetype comes first and is stored, as ODF asks.
    z.add("mimetype", MIME.as_bytes(), date, time).map_err(Error::Zip)?;
    let (body, whole_doc) = scratch.split_at_mut(all * 2 / 5 + all / 10);
    packed(&mut z, "content.xml", &whole_doc[..cn])?;
    let mut s = Out::new(&mut body[..]);
    styles_part(&mut s, &sheet, &paper, title);
    if s.full {
        return Err(Error::TooBig);
    }
    let n = s.n;
    packed(&mut z, "styles.xml", &body[..n])?;
    packed(&mut z, "meta.xml", meta.as_bytes())?;
    let mut m = Out::new(&mut body[..]);
    m.s("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\"><manifest:file-entry manifest:full-path=\"/\" manifest:version=\"1.3\" manifest:media-type=\"");
    m.s(MIME);
    m.s("\"/>");
    for name in ["content.xml", "styles.xml", "meta.xml"] {
        m.s("<manifest:file-entry manifest:full-path=\"");
        m.s(name);
        m.s("\" manifest:media-type=\"text/xml\"/>");
    }
    for (k, file) in pics[..npics].iter().enumerate() {
        m.s("<manifest:file-entry manifest:full-path=\"Pictures/");
        common::image_name(&mut m, k + 1, file);
        m.s("\" manifest:media-type=\"");
        let e = file.rsplit_once('.').map_or("", |x| x.1);
        m.s(if e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg") { "image/jpeg" } else { "image/png" });
        m.s("\"/>");
    }
    m.s("</manifest:manifest>");
    if m.full {
        return Err(Error::TooBig);
    }
    let n = m.n;
    packed(&mut z, "META-INF/manifest.xml", &body[..n])?;
    for (k, file) in pics[..npics].iter().enumerate() {
        let mut name = [0u8; 32];
        let mut p = Out::new(&mut name);
        p.s("Pictures/");
        common::image_name(&mut p, k + 1, file);
        let len = p.n;
        let n = files.load(file, body).ok_or(Error::TooBig)?;
        z.add(core::str::from_utf8(&name[..len]).unwrap_or(""), &body[..n], date, time).map_err(Error::Zip)?;
    }
    z.finish().map_err(Error::Zip)
}
