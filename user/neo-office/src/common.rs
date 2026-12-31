//! What DOCX and ODT have in common (step 1600): the document walked by
//! `neo-page.library`'s blocks and letters for the two writers, and the
//! styles of a read file against Quill's own for the two readers.

use crate::mdout::Out;
use neo_page::rich::{self, Align, Attrs, Paper, Sheet, Side, Style, PLAIN, STYLES};
use neo_page::{address, attrs, blocks, letters, picture, style_of, Block, Kind, Letter, What, OBJECT};

/// The files beside a document: its pictures.
pub trait Files {
    /// A picture's width and height in pixels.
    fn size(&self, _file: &str) -> Option<(u32, u32)> {
        None
    }
    /// The whole file into `out`; how long it is.
    fn load(&self, _file: &str, _out: &mut [u8]) -> Option<usize> {
        None
    }
}

/// No pictures: only their words go out.
pub struct NoFiles;
impl Files for NoFiles {}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Run<'t> {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub rich: Attrs<'t>,
    pub link: Option<&'t str>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    Body,
    Head(u8),
    Item { numbered: bool, depth: u8, number: u16, tick: u8 },
    Code,
    Rule,
    Caption,
    Cell { head: bool },
}

#[derive(Clone, Copy, Debug)]
pub struct Para<'t> {
    pub form: Form,
    pub style: Style,
    /// Its own attributes, without the style's.
    pub a: Attrs<'t>,
}

#[derive(Clone, Copy, Debug)]
pub struct Picture<'t> {
    pub file: &'t str,
    pub words: &'t str,
    /// Twips.
    pub w: i32,
    pub h: i32,
    pub side: Side,
    pub align: Option<Align>,
    /// Among the letters of a paragraph.
    pub inside: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    /// Its columns and rows.
    Own(usize, usize, Align),
    /// Under the one at its left.
    Left,
    /// Under the one above.
    Up,
}

pub trait Sink<'t> {
    fn para(&mut self, p: &Para<'t>);
    fn run(&mut self, t: &str, r: &Run<'t>);
    fn tab(&mut self, r: &Run<'t>);
    fn line_break(&mut self);
    fn end(&mut self, p: &Para<'t>);
    fn picture(&mut self, p: &Picture<'t>);
    fn table(&mut self, a: &Attrs<'t>, cols: &[i32]);
    fn row(&mut self);
    fn cell(&mut self, c: Cell);
    fn cell_end(&mut self, c: Cell);
    fn row_end(&mut self);
    /// `last`: nothing, or another table, comes right after.
    fn table_end(&mut self, last: bool);
}

/// The text between the bars `k` and `k + 1` of a table's line.
fn raw_cell(line: &str, k: usize) -> Option<&str> {
    let b = line.as_bytes();
    let (mut i, mut n, mut from) = (0, 0, None);
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            b'|' => {
                if let Some(f) = from {
                    return line.get(f..i);
                }
                if n == k {
                    from = Some(i + 1);
                }
                n += 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn words<'t>(t: &'t str, b: &Block, files: &dyn Files, wide: i32, s: &mut dyn Sink<'t>) {
    let mut buf = [0u8; 256];
    let mut n = 0;
    let mut now = Run::default();
    let head = matches!(b.what, What::Head(_) | What::Cell { head: true, .. });
    letters(t, Kind::Md, b, &mut |l: &Letter| {
        let mut rich = l.look.rich(t);
        if head && !l.look.bold {
            rich.bold = Some(false);
        }
        // A note's mark is a raised number; its text is at the end.
        if l.look.note {
            rich.raise = Some(1);
        }
        let r = Run {
            bold: l.look.bold && !head,
            italic: l.look.italic,
            strike: l.look.strike,
            code: l.look.code && b.what != What::Code,
            rich,
            // Inside the link: past its `[`.
            link: if l.look.link { address(t, Kind::Md, l.at) } else { None },
        };
        if r != now || n + 4 > buf.len() || matches!(l.ch, '\t' | '\n' | OBJECT) {
            if n > 0 {
                s.run(core::str::from_utf8(&buf[..n]).unwrap_or(""), &now);
            }
            n = 0;
            now = r;
        }
        match l.ch {
            '\t' => s.tab(&r),
            '\n' => s.line_break(),
            OBJECT => {
                let block = Block { what: What::Picture, outer: (l.at, l.at + l.len), inner: (l.at, l.at + l.len) };
                let (file, words) = picture(t, Kind::Md, &block);
                let (w, h) = files.size(file).map_or((3000, 1500), |z| (z.0 as i32 * 15, z.1 as i32 * 15));
                let (w, h) = fit(w, h, wide / 3);
                s.picture(&Picture { file, words, w, h, side: Side::Line, align: None, inside: true });
            }
            c => n += c.encode_utf8(&mut buf[n..]).len(),
        }
    });
    if n > 0 {
        s.run(core::str::from_utf8(&buf[..n]).unwrap_or(""), &now);
    }
}

fn fit(w: i32, h: i32, most: i32) -> (i32, i32) {
    let w2 = w.clamp(150, most.max(150));
    (w2, ((h as i64 * w2 as i64 / w.max(1) as i64) as i32).max(150))
}

/// Everything in the document, in order, to a writer.
pub fn walk<'t>(t: &'t str, paper: &Paper, files: &dyn Files, s: &mut dyn Sink<'t>) {
    // The open table: its columns, the line at hand and the last column
    // seen in it.
    let mut table: Option<(usize, usize, usize)> = None;
    fn missing<'t>(t: &'t str, line: usize, from: usize, to: usize, s: &mut dyn Sink<'t>) {
        let l = t[line..].split('\n').next().unwrap_or("");
        for k in from..to {
            let c = match raw_cell(l, k) {
                Some("") => Cell::Left,
                Some(x) if x.trim() == "^^" => Cell::Up,
                _ => Cell::Own(1, 1, Align::Left),
            };
            s.cell(c);
            if c == Cell::Own(1, 1, Align::Left) {
                let p = Para { form: Form::Cell { head: false }, style: Style::Normal, a: Attrs::default() };
                s.para(&p);
                s.end(&p);
            }
            s.cell_end(c);
        }
    }
    blocks(t, Kind::Md, &mut |b| {
        let mut a = attrs(t, Kind::Md, b);
        let style = style_of(t, Kind::Md, b);
        a.style = None;
        if let What::Cell { row, col, head } = b.what {
            let line = t[..b.outer.0].rfind('\n').map_or(0, |k| k + 1);
            let start = row == 0 && col == 0;
            if let Some((cols, was, last)) = table.take() {
                if was != line {
                    missing(t, was, last + 1, cols, s);
                    s.row_end();
                    if start {
                        s.table_end(true);
                    } else {
                        s.row();
                        table = Some((cols, line, usize::MAX));
                    }
                } else {
                    table = Some((cols, line, last));
                }
            }
            let rule = t[line..].split('\n').nth(1).unwrap_or("");
            if start {
                let n = rule.trim().bytes().filter(|c| *c == b'|').count().saturating_sub(1).clamp(1, 12);
                let mut cols = [0i32; 12];
                for (k, c) in cols[..n].iter_mut().enumerate() {
                    *c = if k < a.ncols as usize { a.cols[k] as i32 } else { paper.wide() / n as i32 };
                }
                s.table(&a, &cols[..n]);
                s.row();
                table = Some((n, line, usize::MAX));
            }
            let Some((cols, line, last)) = table else { return };
            missing(t, line, last.wrapping_add(1), col as usize, s);
            table = Some((cols, line, col as usize));
            let (w, h) = neo_page::cell_span(t, b);
            let c = Cell::Own(w as usize, h as usize, column_align(t, b, col as usize));
            s.cell(c);
            let p = Para { form: Form::Cell { head }, style: Style::Normal, a: Attrs::default() };
            s.para(&p);
            words(t, b, files, paper.wide(), s);
            s.end(&p);
            s.cell_end(c);
            return;
        }
        if let Some((cols, line, last)) = table.take() {
            missing(t, line, last.wrapping_add(1), cols, s);
            s.row_end();
            s.table_end(false);
        }
        let form = match b.what {
            What::Head(h) => Form::Head(h),
            What::Item { depth, number, tick } => Form::Item { numbered: number > 0, depth, number, tick },
            What::Code => Form::Code,
            What::Rule => Form::Rule,
            _ => Form::Body,
        };
        let p = Para { form, style, a };
        match b.what {
            What::Picture => {
                let (file, words) = picture(t, Kind::Md, b);
                let side = a.side.unwrap_or(Side::Line);
                let (pw, ph) = files.size(file).map_or((4800, 2700), |z| (z.0 as i32 * 15, z.1 as i32 * 15));
                let w = a.width.map_or(pw, |w| w as i32).max(150);
                let h = (ph as i64 * w as i64 / pw.max(1) as i64) as i32;
                let (w, h) = fit(w, h, paper.wide());
                let a = Attrs { align: Some(a.align.unwrap_or(Align::Center)), page: a.page, ..Attrs::default() };
                let p = Para { form: Form::Body, style: Style::Normal, a };
                s.para(&p);
                s.picture(&Picture { file, words, w, h, side, align: a.align, inside: false });
                s.end(&p);
                if !words.is_empty() {
                    let p = Para { form: Form::Caption, ..p };
                    s.para(&p);
                    s.run(words, &Run::default());
                    s.end(&p);
                }
            }
            What::Code => {
                // A paragraph for each line.
                for l in t[b.inner.0..b.inner.1].split('\n') {
                    s.para(&p);
                    for (k, x) in l.split('\t').enumerate() {
                        if k > 0 {
                            s.tab(&Run::default());
                        }
                        if !x.is_empty() {
                            s.run(x, &Run::default());
                        }
                    }
                    s.end(&p);
                }
            }
            What::Box => {
                s.para(&p);
                s.run(&t[b.outer.0..b.outer.1], &Run::default());
                s.end(&p);
            }
            _ => {
                s.para(&p);
                if b.what != What::Rule {
                    words(t, b, files, paper.wide(), s);
                }
                s.end(&p);
            }
        }
    });
    if let Some((cols, line, last)) = table.take() {
        missing(t, line, last.wrapping_add(1), cols, s);
        s.row_end();
        s.table_end(true);
    }
}

fn column_align(t: &str, b: &Block, col: usize) -> Align {
    // The `|---|` line is the second of the table's.
    let mut a = t[..b.outer.0].rfind('\n').map_or(0, |k| k + 1);
    while a > 0 {
        let up = t[..a - 1].rfind('\n').map_or(0, |k| k + 1);
        if !t[up..a].trim_start().starts_with('|') {
            break;
        }
        a = up;
    }
    let c = t[a..].split('\n').nth(1).and_then(|l| raw_cell(l, col)).unwrap_or("").trim();
    match (c.starts_with(':'), c.len() > 1 && c.ends_with(':')) {
        (true, true) => Align::Center,
        (false, true) => Align::Right,
        _ => Align::Left,
    }
}

/// The document's styles: Quill's own set, the text's over it.
pub fn sheet(t: &str) -> Sheet<'_> {
    rich::sheet(&PLAIN).with(t)
}

/// A style with the plain text's under it, everything said.
pub fn whole<'t>(s: &Sheet<'t>, st: Style) -> Attrs<'t> {
    let n = *s.get(Style::Normal);
    let a = s.get(st);
    let all = Attrs {
        font: Some("PT Serif"),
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
    // The space over it is a style's own, as on Quill's page.
    let n = Attrs { mark: None, ..n };
    all.over(&n).over(a)
}

/// What `a` says that `base` does not.
pub fn less<'t>(mut a: Attrs<'t>, base: &Attrs) -> Attrs<'t> {
    macro_rules! drop_same {
        ($($f:ident)*) => { $( if a.$f == base.$f { a.$f = None; } )* };
    }
    drop_same!(size color mark bold italic under raise align line before after first left right tabs);
    if a.font.is_some() && a.font == base.font {
        a.font = None;
    }
    // Off is only worth saying where something is on.
    if a.bold == Some(false) && base.bold != Some(true) {
        a.bold = None;
    }
    if a.italic == Some(false) && base.italic != Some(true) {
        a.italic = None;
    }
    if a.under == Some(false) {
        a.under = None;
    }
    if a.raise == Some(0) {
        a.raise = None;
    }
    for (v, b) in [
        (&mut a.before, base.before),
        (&mut a.after, base.after),
        (&mut a.first, base.first),
        (&mut a.left, base.left),
        (&mut a.right, base.right),
    ] {
        if *v == Some(0) && b.unwrap_or(0) == 0 {
            *v = None;
        }
    }
    if a.align == Some(Align::Left) && base.align.is_none() {
        a.align = None;
    }
    if a.line == Some(100) && base.line.is_none() {
        a.line = None;
    }
    if a.color == Some(0) && base.color.is_none() {
        a.color = None;
    }
    a
}

/// The settings at the start of the text: the paper and the styles that
/// are not as Quill's own. `styles` are whole (see `whole`).
pub fn front(o: &mut Out, paper: &Paper, styles: Option<&[Option<Attrs>; 8]>) {
    let begin = o.n;
    o.s("---\n");
    let from = o.n;
    let plain = Paper::default();
    if (paper.w - plain.w).abs() > 20 || (paper.h - plain.h).abs() > 20 {
        o.s("page: ");
        o.s(rich::SIZES[paper.size()].0);
        o.s(if paper.landscape() { " landscape\n" } else { "\n" });
    }
    let m = |p: &Paper| [p.top, p.right, p.bottom, p.left];
    if m(paper).iter().zip(m(&plain)).any(|(a, b)| (a - b).abs() > 10) {
        o.s("margins:");
        for v in m(paper) {
            o.s(" ");
            rich::write_length(v.clamp(0, 5000) as i16, true, &mut |s| o.s(s));
        }
        o.s("\n");
    }
    for (k, v) in [("header: ", paper.header), ("footer: ", paper.footer)] {
        if !v.is_empty() {
            o.s(k);
            o.s(v);
            o.s("\n");
        }
    }
    if paper.first {
        o.s("first-page: clean\n");
    }
    if let Some(styles) = styles {
        let own = rich::sheet(&PLAIN);
        for (st, a) in STYLES.into_iter().zip(styles) {
            let Some(a) = a else { continue };
            let a = less(*a, &whole(&own, st));
            if !a.is_empty() {
                o.s("style.");
                o.s(st.key());
                o.s(": ");
                a.write(&mut |s| o.s(s));
                o.s("\n");
            }
        }
    }
    if o.n == from {
        o.n = begin;
    } else {
        o.s("---\n\n");
    }
}

/// Splits `left | centre | right` of a header.
pub fn three(s: &str) -> [&str; 3] {
    let mut p = s.split('|').map(str::trim);
    let a = p.next().unwrap_or("");
    match (p.next(), p.next()) {
        (Some(b), Some(c)) => [a, b, c],
        (Some(b), None) => [a, "", b],
        // Alone it stands in the middle.
        _ => ["", a, ""],
    }
}

/// `{page}` and `{pages}` as fields: `f(words, field)`.
pub fn fields(s: &str, title: &str, f: &mut dyn FnMut(&str, u8)) {
    let mut rest = s;
    while let Some(k) = rest.find('{') {
        if k > 0 {
            f(&rest[..k], 0);
        }
        rest = &rest[k..];
        let (n, field) = if rest.starts_with("{page}") {
            (6, 1)
        } else if rest.starts_with("{pages}") {
            (7, 2)
        } else if rest.starts_with("{title}") {
            f(title, 0);
            (7, 3)
        } else {
            f("{", 0);
            (1, 3)
        };
        if field < 3 {
            f("", field);
        }
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        f(rest, 0);
    }
}

/// The first heading's words, for `{title}`.
pub fn title(t: &str) -> &str {
    let mut found = "";
    blocks(t, Kind::Md, &mut |b| {
        if found.is_empty() && (matches!(b.what, What::Head(_)) || style_of(t, Kind::Md, b) == Style::Title) {
            found = t[b.inner.0..b.inner.1].trim();
        }
    });
    found
}

/// The file's name with its path in the ZIP: `image3.png`.
pub fn image_name(o: &mut Out, k: usize, file: &str) {
    o.s("image");
    o.num(k);
    o.s(".");
    o.s(file.rsplit_once('.').map_or("png", |x| x.1).get(..4).unwrap_or("png"));
}

pub fn mono(font: &str) -> bool {
    ["Mono", "Courier", "Consolas", "Code", "Menlo", "Lucida Console"].iter().any(|m| font.contains(m))
}

/// A font's name that can stand in the text's attributes.
pub fn font_name(f: &str) -> Option<&str> {
    let f = f.split(',').next().unwrap_or("").trim();
    let f = f.trim_start_matches("&apos;").trim_end_matches("&apos;").trim_matches('\'').trim();
    let ok = !f.is_empty() && f.len() < 64 && !f.contains(['"', '{', '}', '&', '\n']);
    ok.then_some(f)
}
