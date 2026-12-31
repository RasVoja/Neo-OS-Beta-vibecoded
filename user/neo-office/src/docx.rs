//! DOCX (Office Open XML, Word 2007 and later): read into Markdown and
//! written from it.
//!
//! Kept: headings and styles (by name, also Serbian ones, through
//! styles.xml), fonts, sizes, colours, highlight, underline, raised
//! letters, alignment, spacing, indents and tab stops (step 1600), line
//! and page breaks, links, lists with levels (numbering.xml), quotes,
//! tables with merged cells, column widths and borders, pictures with
//! their size and place, the paper, margins, header and footer. Not kept,
//! and counted in `lost`: footnotes, comments, text boxes; tracked
//! deletions are left out, insertions kept.

use crate::common::{self, less, whole, Cell, Files, Form, Para as P, Picture, Run, Sink};
use crate::mdout::{Look, MdOut, Out, Para};
use crate::xml::{attr, decode, element, Tok, Toks};
use crate::{Error, Read};
use neo_page::rich::{self, Align, Attrs, Border, Paper, Sheet, Side, Stop, Style, Tabs, COLS, STOPS, STYLES};
use neo_zip::{Archive, Writer};

fn member<'a>(zip: &Archive, name: &str, buf: &'a mut [u8]) -> Result<&'a str, Error> {
    let Some(e) = zip.find(name) else { return Ok("") };
    let n = zip.unpack(&e, buf).map_err(Error::Zip)?;
    Ok(core::str::from_utf8(&buf[..n]).unwrap_or(""))
}

fn on(attrs: &str) -> bool {
    !matches!(attr(attrs, "w:val"), Some("0" | "false" | "none" | "off"))
}

/// The kinds of paragraph styles Quill has names for, by their name in
/// the file: 1 to 6 headings, 7 a quote, 8 the title, 9 a caption, 10
/// code, 11 a note, 12 LibreOffice's plain text (*Text body*).
fn style_kind(styles: &str, id: &str) -> u8 {
    let low_starts = |s: &str, p: &str| s.get(..p.len()).is_some_and(|x| x.eq_ignore_ascii_case(p));
    let from_name = |n: &str| -> u8 {
        if low_starts(n, "heading") {
            let d = n[7..].trim().bytes().next().unwrap_or(b'1');
            if (b'1'..=b'6').contains(&d) {
                return d - b'0';
            }
            if d.is_ascii_digit() {
                return 6;
            }
        }
        match n {
            _ if n.eq_ignore_ascii_case("title") => 8,
            _ if n.eq_ignore_ascii_case("subtitle") => 2,
            _ if n.eq_ignore_ascii_case("caption") => 9,
            "Source Code" | "SourceCode" | "HTML Preformatted" => 10,
            "Quill Note" | "QuillNote" => 11,
            _ if n.eq_ignore_ascii_case("body text") || n == "BodyText" => 12,
            _ if low_starts(n, "quote")
                || low_starts(n, "intense quote")
                || low_starts(n, "intensequote")
                || low_starts(n, "block")
                || n.contains("Quotation") =>
            {
                7
            }
            _ => 0,
        }
    };
    if let Some(el) = element(styles, "w:style", "w:styleId", id) {
        for t in Toks::new(el) {
            if let Tok::Open { name, attrs, .. } = t {
                if name == "w:name" {
                    let k = from_name(attr(attrs, "w:val").unwrap_or(""));
                    if k != 0 {
                        return k;
                    }
                } else if name == "w:outlineLvl" {
                    if let Some(v) = attr(attrs, "w:val").and_then(|v| v.parse::<u8>().ok()) {
                        if v < 6 {
                            return v + 1;
                        }
                    }
                }
            }
        }
    }
    from_name(id)
}

pub(crate) fn style_for(kind: u8) -> Style {
    match kind {
        1 => Style::Head1,
        2 => Style::Head2,
        3..=6 => Style::Head3,
        7 => Style::Quote,
        8 => Style::Title,
        10 => Style::Code,
        11 => Style::Note,
        _ => Style::Normal,
    }
}

fn twips(a: &str, key: &str) -> Option<i16> {
    attr(a, key)?.split('.').next()?.parse::<i32>().ok().map(|v| v.clamp(-30000, 30000) as i16)
}

/// One `w:rPr` child into the letters' attributes.
fn letter_prop<'t>(name: &str, a: &'t str, to: &mut Attrs<'t>, code: &mut bool, strike: &mut bool) {
    match name {
        "w:b" => to.bold = Some(on(a)),
        "w:i" => to.italic = Some(on(a)),
        "w:u" => to.under = Some(on(a)),
        "w:strike" | "w:dstrike" => *strike = on(a),
        "w:sz" => to.size = attr(a, "w:val").and_then(|v| v.parse::<u16>().ok()).map(|v| v.clamp(8, 288)),
        "w:color" => {
            to.color = attr(a, "w:val").and_then(|v| {
                if v == "auto" {
                    return Some(0);
                }
                u32::from_str_radix(v, 16).ok().filter(|_| v.len() == 6)
            })
        }
        "w:shd" => {
            to.mark = attr(a, "w:fill")
                .and_then(|v| u32::from_str_radix(v, 16).ok().filter(|_| v.len() == 6))
                .filter(|c| *c != 0xFFFFFF)
        }
        "w:highlight" => {
            to.mark = match attr(a, "w:val").unwrap_or("") {
                "yellow" => Some(0xFFF200),
                "green" => Some(0x00FF00),
                "cyan" => Some(0x00FFFF),
                "magenta" => Some(0xFF00FF),
                "blue" => Some(0x0000FF),
                "red" => Some(0xFF0000),
                "lightGray" => Some(0xC0C0C0),
                "darkGray" => Some(0x808080),
                "darkYellow" => Some(0x808000),
                "darkCyan" => Some(0x008080),
                "darkGreen" => Some(0x008000),
                _ => None,
            }
        }
        "w:vertAlign" => {
            to.raise = Some(match attr(a, "w:val") {
                Some("superscript") => 1,
                Some("subscript") => -1,
                _ => 0,
            })
        }
        "w:rFonts" => {
            let f = attr(a, "w:ascii").or_else(|| attr(a, "w:hAnsi"));
            match f {
                Some(f) if common::mono(f) => (*code, to.font) = (true, None),
                Some(f) => (*code, to.font) = (false, common::font_name(f)),
                // A theme's font: Word's own are Calibri and Calibri Light.
                None if attr(a, "w:asciiTheme").is_some() => to.font = Some("Calibri"),
                None => {}
            }
        }
        _ => {}
    }
}

/// One `w:pPr` child into the paragraph's.
fn para_prop(name: &str, a: &str, to: &mut Attrs) {
    match name {
        "w:jc" => {
            to.align = match attr(a, "w:val").unwrap_or("") {
                "center" => Some(Align::Center),
                "right" | "end" => Some(Align::Right),
                "both" | "distribute" => Some(Align::Justify),
                _ => Some(Align::Left),
            }
        }
        "w:spacing" => {
            to.before = twips(a, "w:before").or(to.before);
            to.after = twips(a, "w:after").or(to.after);
            if let Some(l) = twips(a, "w:line").filter(|l| *l > 0) {
                if matches!(attr(a, "w:lineRule"), None | Some("auto")) {
                    to.line = Some(((l as u32 * 100 + 120) / 240).clamp(50, 500) as u16);
                }
            }
        }
        "w:ind" => {
            to.left = twips(a, "w:left").or(twips(a, "w:start")).or(to.left);
            to.right = twips(a, "w:right").or(twips(a, "w:end")).or(to.right);
            to.first = twips(a, "w:firstLine").or(twips(a, "w:hanging").map(|v| -v)).or(to.first);
        }
        "w:tab" => {
            if let Some(x) = twips(a, "w:pos") {
                let s = match attr(a, "w:val").unwrap_or("") {
                    "clear" => return,
                    "right" | "end" | "decimal" => Stop::Right,
                    "center" => Stop::Center,
                    _ => Stop::Left,
                };
                let t = to.tabs.get_or_insert(Tabs::default());
                if (t.n as usize) < STOPS {
                    t.at[t.n as usize] = (x, s);
                    t.n += 1;
                }
            }
        }
        "w:pageBreakBefore" => to.page = on(a),
        _ => {}
    }
}

/// What `el` (a style, or the defaults) says for letters and paragraph.
fn props(el: &str) -> (Attrs<'_>, bool) {
    let mut a = Attrs::default();
    let (mut code, mut strike) = (false, false);
    for t in Toks::new(el) {
        if let Tok::Open { name, attrs, .. } = t {
            letter_prop(name, attrs, &mut a, &mut code, &mut strike);
            para_prop(name, attrs, &mut a);
        }
    }
    a.tabs = a.tabs.filter(|t| t.n > 0);
    (a, code)
}

/// A style with those it is based on under it, up to one Quill has a name
/// for (its kind) or the end.
fn chain<'t>(styles: &'t str, id: &'t str, stop: bool) -> (u8, Attrs<'t>, bool) {
    let mut a = Attrs::default();
    let mut code = false;
    let mut id = id;
    for _ in 0..8 {
        if id.is_empty() {
            break;
        }
        let kind = style_kind(styles, id);
        if stop && kind != 0 {
            return (kind, a, code);
        }
        let Some(el) = element(styles, "w:style", "w:styleId", id) else { break };
        if stop && el.contains("w:default=\"1\"") {
            break;
        }
        let (own, c) = props(el);
        a = own.over(&a);
        code |= c;
        id = Toks::new(el)
            .find_map(|t| match t {
                Tok::Open { name: "w:basedOn", attrs, .. } => attr(attrs, "w:val"),
                _ => None,
            })
            .unwrap_or("");
    }
    (0, a, code)
}

/// The file's styles as Quill's eight, whole, when it says how they look.
fn read_sheet<'a>(styles: &'a str, doc: &str) -> Option<[Option<Attrs<'a>>; 8]> {
    // The plain text is *Text body* where the document uses it.
    let body = doc.contains("w:val=\"BodyText\"");
    let defaults = styles.find("<w:docDefaults").map(|a| {
        let end = styles[a..].find("</w:docDefaults>").map_or(styles.len(), |e| a + e);
        props(&styles[a..end]).0
    })?;
    let bare = Attrs {
        font: Some("Times New Roman"),
        size: Some(20),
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
    let bare = bare.over(&defaults);
    let mut all = [None; 8];
    let mut rest = styles;
    while let Some(k) = rest.find("<w:style ") {
        rest = &rest[k..];
        let end = rest.find("</w:style>").map_or(rest.len(), |e| e + 10);
        let el = &rest[..end];
        rest = &rest[end..];
        let Some(Tok::Open { attrs, .. }) = Toks::new(el).next() else { continue };
        if attr(attrs, "w:type") != Some("paragraph") {
            continue;
        }
        let id = attr(attrs, "w:styleId").unwrap_or("");
        let normal = attr(attrs, "w:default") == Some("1");
        let kind = if normal { 0 } else { style_kind(styles, id) };
        if (normal && body) || (kind == 12 && !body) || (!normal && !matches!(kind, 1..=3 | 7 | 8 | 10..=12)) {
            continue;
        }
        let st = style_for(kind);
        let slot = &mut all[STYLES.iter().position(|s| *s == st).unwrap_or(0)];
        if slot.is_none() {
            let (_, own, _) = chain(styles, id, false);
            let mut a = bare.over(&own);
            a.page = false;
            if a.font.is_some_and(common::mono) || st == Style::Code {
                a.font = common::whole(&rich::sheet(&rich::PLAIN), st).font;
            }
            *slot = Some(a);
        }
    }
    if all[0].is_none() {
        all[0] = Some(bare);
    }
    Some(all)
}

/// A header's or footer's words, with tabs as ` | ` and its fields.
fn header<'b>(zip: &Archive, rels: &str, id: &str, buf: &mut [u8], out: &'b mut [u8]) -> &'b str {
    let Some(target) = rel_target(rels, id) else { return "" };
    let mut name = [0u8; 128];
    let mut o = Out::new(&mut name);
    o.s("word/");
    o.s(target);
    let n = o.n;
    let x = member(zip, core::str::from_utf8(&name[..n]).unwrap_or(""), buf).unwrap_or("");
    let mut o = Out::new(out);
    let (mut text, mut skip, mut instr) = (false, false, false);
    for t in Toks::new(x) {
        match t {
            Tok::Open { name: "w:t", empty: false, .. } => text = !skip,
            Tok::Close("w:t") => text = false,
            Tok::Open { name: "w:instrText", empty: false, .. } => instr = true,
            Tok::Close("w:instrText") => instr = false,
            Tok::Open { name: "w:fldSimple", attrs, empty } => {
                field(&mut o, attr(attrs, "w:instr").unwrap_or(""));
                skip = !empty;
            }
            Tok::Close("w:fldSimple") => skip = false,
            Tok::Open { name: "w:fldChar", attrs, .. } => match attr(attrs, "w:fldCharType") {
                Some("separate") => skip = true,
                Some("end") => skip = false,
                _ => {}
            },
            Tok::Open { name: "w:tab", attrs, .. } if !attrs.contains("w:pos") => o.s(" | "),
            Tok::Text(s) if instr => field(&mut o, s),
            Tok::Text(s) if text => decode(s, |p| {
                p.split(['\n', '|']).for_each(|p| o.s(p));
            }),
            _ => {}
        }
    }
    let n = o.n;
    core::str::from_utf8(&out[..n]).unwrap_or("").trim()
}

fn field(o: &mut Out, s: &str) {
    match s.split_whitespace().next() {
        Some("PAGE") => o.s("{page}"),
        Some("NUMPAGES") => o.s("{pages}"),
        _ => {}
    }
}

/// Whether list `num_id` at `level` is numbered (not bullets).
fn numbered(numbering: &str, num_id: &str, level: &str) -> bool {
    let Some(num) = element(numbering, "w:num", "w:numId", num_id) else { return false };
    let abs = Toks::new(num).find_map(|t| match t {
        Tok::Open { name: "w:abstractNumId", attrs, .. } => attr(attrs, "w:val"),
        _ => None,
    });
    let Some(abs) = abs.and_then(|a| element(numbering, "w:abstractNum", "w:abstractNumId", a)) else {
        return false;
    };
    let Some(lvl) = element(abs, "w:lvl", "w:ilvl", level) else { return false };
    Toks::new(lvl)
        .find_map(|t| match t {
            Tok::Open { name: "w:numFmt", attrs, .. } => attr(attrs, "w:val"),
            _ => None,
        })
        .is_some_and(|f| f != "bullet" && f != "none")
}

fn rel_target<'a>(rels: &'a str, id: &str) -> Option<&'a str> {
    let el = element(rels, "Relationship", "Id", id)?;
    match Toks::new(el).next()? {
        Tok::Open { attrs, .. } => attr(attrs, "Target"),
        _ => None,
    }
}

/// Reads a DOCX into Markdown. Pictures are named `<dir>/image1.png`; with
/// no `dir` they are left out and counted.
pub fn read(data: &[u8], dir: &str, scratch: &mut [u8], out: &mut [u8]) -> Result<Read, Error> {
    let zip = Archive::open(data).map_err(Error::Zip)?;
    if zip.find("word/document.xml").is_none() {
        return Err(Error::NotDocx);
    }
    // The small parts first, then the document after them.
    let (a, rest) = scratch.split_at_mut(scratch.len() / 8);
    let (small, a) = a.split_at_mut(a.len() / 2);
    let rels = member(&zip, "word/_rels/document.xml.rels", a)?;
    let (b, rest) = rest.split_at_mut(rest.len() / 4);
    let styles = member(&zip, "word/styles.xml", b)?;
    let (c, rest) = rest.split_at_mut(rest.len() / 5);
    let numbering = member(&zip, "word/numbering.xml", c)?;
    let doc = member(&zip, "word/document.xml", rest)?;

    let mut m = MdOut::new(out);
    // The paper is said at the document's end and written at its start.
    let mut paper = Paper::default();
    let (mut hb, mut fb) = ([0u8; 256], [0u8; 256]);
    let (mut hid, mut fid) = ("", "");
    let sect = doc.rfind("<w:sectPr").map_or("", |k| &doc[k..]);
    for t in Toks::new(sect) {
        let Tok::Open { name, attrs, .. } = t else { continue };
        let n = |k: &str| twips(attrs, k).map(i32::from);
        match name {
            "w:pgSz" => (paper.w, paper.h) = (n("w:w").unwrap_or(paper.w), n("w:h").unwrap_or(paper.h)),
            "w:pgMar" => {
                paper.top = n("w:top").unwrap_or(paper.top).abs();
                paper.right = n("w:right").unwrap_or(paper.right).max(0);
                paper.bottom = n("w:bottom").unwrap_or(paper.bottom).abs();
                paper.left = n("w:left").unwrap_or(paper.left).max(0);
            }
            "w:headerReference" if attr(attrs, "w:type") == Some("default") => hid = attr(attrs, "r:id").unwrap_or(""),
            "w:footerReference" if attr(attrs, "w:type") == Some("default") => fid = attr(attrs, "r:id").unwrap_or(""),
            "w:titlePg" => paper.first = on(attrs),
            _ => {}
        }
    }
    if !hid.is_empty() {
        paper.header = header(&zip, rels, hid, small, &mut hb);
    }
    if !fid.is_empty() {
        paper.footer = header(&zip, rels, fid, small, &mut fb);
    }
    let own_sheet = read_sheet(styles, doc);
    if !doc.is_empty() {
        common::front(&mut m.o, &paper, own_sheet.as_ref());
    }
    let sheet_of = |st: Style| -> Attrs {
        let k = STYLES.iter().position(|s| *s == st).unwrap_or(0);
        own_sheet.as_ref().and_then(|s| s[k]).unwrap_or(Attrs::default())
    };

    // The paragraph being read: its kind waits for </w:pPr>.
    let mut para = Para::Plain;
    let mut kind = 0u8;
    let mut set = Attrs::default();
    // What its style gives to its letters.
    let mut worn = Attrs::default();
    let mut base = sheet_of(Style::Normal);
    let mut base_code = false;
    let (mut num_id, mut ilvl) = ("", "0");
    let mut in_ppr = false;
    let mut in_rpr = false;
    let (mut own, mut code, mut strike) = (Attrs::default(), false, false);
    let mut in_t = false;
    // Inside something left out (deleted text, field code, note).
    let mut skip = 0u32;
    let mut skip_tag = "";
    // Numbers of numbered lists, by level, and the list they belong to.
    let mut counters = [0u32; 9];
    let mut counter_list = "";
    let mut link_depth = 0u32;
    let mut link_target = "";
    let mut cell_depth = 0u32;
    // The table: its widths, and what the cell at hand goes over.
    let mut table = Attrs::default();
    let (mut span, mut up) = (1usize, false);
    let mut in_tblpr = false;
    // A picture: its width, words and side.
    let mut pic = Attrs::default();
    let mut pic_words = "";
    let mut anchor = false;
    let mut across = false;
    let (mut drawn, mut drawing) = (false, false);
    let mut caption = false;

    macro_rules! look {
        () => {{
            let mut a = worn.over(&own);
            if code || base_code {
                a.font = None;
            }
            let base = Attrs { bold: base.bold.or(Some(false)), italic: base.italic.or(Some(false)), ..base };
            let mut r = less(a, &base).of_letters();
            let bold = a.bold == Some(true) && base.bold != Some(true);
            let italic = a.italic == Some(true) && base.italic != Some(true);
            r.bold = r.bold.filter(|b| !*b);
            r.italic = r.italic.filter(|b| !*b);
            if link_depth > 0 {
                // The link's own blue and line.
                (r.under, r.color) = (None, None);
            }
            Look { bold, italic, strike, code: code || base_code, rich: r }
        }};
    }

    for t in Toks::new(doc) {
        if skip > 0 {
            match t {
                Tok::Open { name, empty: false, .. } if name == skip_tag => skip += 1,
                Tok::Close(name) if name == skip_tag => skip -= 1,
                _ => {}
            }
            continue;
        }
        match t {
            Tok::Open { name, attrs, empty } => match name {
                "w:p" => {
                    if cell_depth == 0 {
                        m.start(Para::Plain);
                    }
                    para = Para::Plain;
                    kind = 0;
                    set = Attrs::default();
                    worn = Attrs::default();
                    base = sheet_of(Style::Normal);
                    base_code = false;
                    num_id = "";
                    ilvl = "0";
                    in_ppr = false;
                    if empty && cell_depth == 0 {
                        m.end();
                    }
                }
                "w:pPr" if !empty => in_ppr = true,
                "w:pStyle" if in_ppr => {
                    let id = attr(attrs, "w:val").unwrap_or("");
                    if num_id.is_empty() && (id.starts_with("ListBullet") || id.starts_with("ListNumber")) {
                        num_id = if id.starts_with("ListBullet") { "-bullet" } else { "-number" };
                    }
                    let c = chain(styles, id, true);
                    kind = c.0;
                    base = sheet_of(style_for(kind));
                    base_code = c.2 && kind != 10;
                    if id != "ListParagraph" {
                        worn = c.1.of_letters();
                        set = c.1;
                    }
                }
                "w:numId" if in_ppr => num_id = attr(attrs, "w:val").unwrap_or(""),
                "w:ilvl" if in_ppr => ilvl = attr(attrs, "w:val").unwrap_or("0"),
                "w:rPr" if !empty && !in_ppr => {
                    in_rpr = true;
                    (own, code, strike) = (Attrs::default(), false, false);
                }
                "w:r" => (own, code, strike) = (Attrs::default(), false, false),
                "w:rStyle" if in_rpr => {
                    let v = attr(attrs, "w:val").unwrap_or("");
                    if v.contains("Strong") {
                        own.bold = Some(true);
                    } else if v.contains("Emphasis") {
                        own.italic = Some(true);
                    } else if v.contains("Code") || v.contains("Source") || v.contains("Verbatim") {
                        code = true;
                    } else if v != "Hyperlink" {
                        let c = chain(styles, v, false);
                        own = c.1.of_letters();
                        code |= c.2;
                    }
                }
                _ if in_rpr => letter_prop(name, attrs, &mut own, &mut code, &mut strike),
                _ if in_ppr => {
                    if name == "w:rPr" {
                        // The paragraph mark's own look: nobody sees it.
                        if !empty {
                            skip = 1;
                            skip_tag = name;
                        }
                    } else {
                        para_prop(name, attrs, &mut set);
                    }
                }
                "w:t" if !empty => in_t = !caption && !drawing,
                "w:tab" => m.tab(),
                "w:br" | "w:cr" => match attr(attrs, "w:type") {
                    Some("page") => m.break_page = true,
                    Some("column") => {}
                    _ => m.line_break(),
                },
                "w:hyperlink" if !empty => {
                    link_depth += 1;
                    if link_depth == 1 {
                        link_target = attr(attrs, "r:id").and_then(|id| rel_target(rels, id)).unwrap_or("");
                        m.link_start();
                    }
                }
                "w:tbl" if !empty => {
                    if cell_depth == 0 {
                        m.start(Para::Cell);
                        table = Attrs::default();
                    }
                }
                "w:tblPr" => in_tblpr = !empty,
                "w:gridCol" if cell_depth == 0 => {
                    if (table.ncols as usize) < COLS {
                        table.cols[table.ncols as usize] = twips(attrs, "w:w").unwrap_or(1000);
                        table.ncols += 1;
                    }
                }
                "w:insideH" if in_tblpr => {
                    table.border = match attr(attrs, "w:val") {
                        Some("nil" | "none") => Some(Border::None),
                        _ if attr(attrs, "w:color").is_some_and(|c| c.eq_ignore_ascii_case("d0d0d0")) => {
                            Some(Border::Light)
                        }
                        _ => None,
                    }
                }
                "w:tc" if !empty => {
                    cell_depth += 1;
                    if cell_depth == 1 {
                        m.start(Para::Cell);
                        if m.rows == 0 && m.column() == 0 {
                            // Columns of one width are what a table has anyway.
                            let c = &table.cols[..table.ncols as usize];
                            let (lo, hi) = (c.iter().min().copied().unwrap_or(0), c.iter().max().copied().unwrap_or(0));
                            let wide: i32 = c.iter().map(|c| *c as i32).sum();
                            if hi - lo < 40 && (wide - paper.wide()).abs() < 400 {
                                (table.ncols, table.cols) = (0, [0; COLS]);
                            }
                        }
                        m.attrs = table;
                        (span, up) = (1, false);
                    }
                }
                "w:gridSpan" if cell_depth == 1 => {
                    span = attr(attrs, "w:val").and_then(|v| v.parse().ok()).unwrap_or(1)
                }
                "w:vMerge" if cell_depth == 1 => up = attr(attrs, "w:val") != Some("restart"),
                "w:drawing" if !empty => {
                    (pic, pic_words, anchor, across) = (Attrs::default(), "", false, false);
                    (drawn, drawing) = (false, true);
                }
                "wp:anchor" => anchor = true,
                "wp:positionH" => across = true,
                "wp:extent" | "a:ext" if pic.width.is_none() => {
                    pic.width = attr(attrs, "cx")
                        .and_then(|v| v.parse::<i64>().ok())
                        .map(|v| (v / 635).clamp(150, 30000) as i16)
                }
                "wp:docPr" => pic_words = attr(attrs, "descr").unwrap_or(""),
                "a:blip" => {
                    drawn = true;
                    let target = attr(attrs, "r:embed").and_then(|id| rel_target(rels, id)).unwrap_or("");
                    let file = target.rsplit('/').next().unwrap_or("");
                    if dir.is_empty() || file.is_empty() {
                        m.lost += 1;
                    } else {
                        if anchor {
                            pic.side = Some(pic.side.unwrap_or(Side::Right));
                        } else {
                            pic.align = set.align.filter(|a| *a != Align::Center);
                        }
                        m.attrs.page = set.page;
                        m.picture(dir, file, pic_words, &pic);
                    }
                }
                "w:drawing" => m.lost += 1,
                "w:del" | "w:instrText" | "w:delText" | "w:fldData" | "w:commentReference" if !empty => {
                    skip = 1;
                    skip_tag = name;
                }
                "w:pict"
                | "w:object"
                | "w:footnoteReference"
                | "w:endnoteReference"
                | "w:txbxContent"
                | "mc:AlternateContent" => {
                    m.lost += 1;
                    if !empty {
                        skip = 1;
                        skip_tag = name;
                    }
                }
                _ => {}
            },
            Tok::Close(name) => match name {
                "w:pPr" => {
                    in_ppr = false;
                    if cell_depth > 0 {
                        let k = m.column();
                        if m.rows == 0 && k < COLS {
                            m.align[k] = match set.align {
                                Some(Align::Center) => 1,
                                Some(Align::Right) => 2,
                                _ => 0,
                            };
                        }
                        continue;
                    }
                    let item = !num_id.is_empty() && num_id != "0" && !matches!(kind, 1..=8);
                    para = if item {
                        let level = ilvl.parse::<u8>().unwrap_or(0).min(8);
                        let is_num = match num_id {
                            "-number" => true,
                            "-bullet" => false,
                            id => numbered(numbering, id, ilvl),
                        };
                        if counter_list != num_id {
                            counters = [0; 9];
                            counter_list = num_id;
                        }
                        counters[level as usize] += 1;
                        for c in counters.iter_mut().skip(level as usize + 1) {
                            *c = 0;
                        }
                        Para::Item { numbered: is_num, level, no: counters[level as usize] }
                    } else {
                        match kind {
                            1..=6 => Para::Heading(kind),
                            7 => Para::Quote,
                            10 => Para::Code,
                            _ => Para::Plain,
                        }
                    };
                    caption = kind == 9;
                    if caption {
                        continue;
                    }
                    m.turn(para);
                    let mut a = less(set, &base);
                    a = Attrs {
                        align: a.align,
                        line: a.line,
                        before: a.before,
                        after: a.after,
                        first: a.first,
                        left: a.left,
                        right: a.right,
                        tabs: a.tabs,
                        page: set.page,
                        style: match kind {
                            8 => Some(Style::Title),
                            11 => Some(Style::Note),
                            _ => None,
                        },
                        ..Attrs::default()
                    };
                    if item {
                        // Where a list stands is its level's business.
                        (a.first, a.left, a.tabs, a.before, a.after) = (None, None, None, None, None);
                    }
                    if para == Para::Code {
                        a = Attrs::default();
                    }
                    m.attrs = a;
                }
                "w:rPr" => in_rpr = false,
                "w:tblPr" => in_tblpr = false,
                "w:t" => in_t = false,
                "wp:positionH" => across = false,
                "w:drawing" => {
                    (anchor, drawing) = (false, false);
                    m.lost += u32::from(!drawn);
                }
                "w:p" => {
                    if caption {
                        // The picture above has these words already.
                        caption = false;
                    } else if cell_depth == 0 {
                        m.end();
                        if !matches!(para, Para::Item { .. }) && !num_id.is_empty() {
                            counter_list = "";
                        }
                    } else {
                        // Paragraphs in one cell: a space between them.
                        m.text(" ", Look::default());
                    }
                }
                "w:hyperlink" => {
                    if link_depth == 1 {
                        m.link_end(link_target);
                    }
                    link_depth = link_depth.saturating_sub(1);
                }
                "w:tc" => {
                    if cell_depth == 1 {
                        if up {
                            m.up();
                        }
                        m.cell_end();
                        m.cell_wide(span - 1);
                    }
                    cell_depth = cell_depth.saturating_sub(1);
                }
                "w:tr" if cell_depth == 0 => m.row_end(),
                "w:tbl" if cell_depth == 0 => m.table_end(),
                _ => {}
            },
            Tok::Text(s) if across => {
                // Word's place for a picture beside the text.
                if s.trim() == "left" {
                    pic.side = Some(Side::Left);
                }
            }
            Tok::Text(s) if in_t => {
                let l = if cell_depth > 0 && m.rows == 0 && own.bold == Some(true) {
                    // The head of a table is bold by itself.
                    Look { bold: false, ..look!() }
                } else {
                    look!()
                };
                decode(s, |p| m.text(p, l));
            }
            Tok::Text(_) => {}
        }
    }
    let lost = m.lost;
    let n = m.finish()?;
    Ok(Read { n, lost })
}

// ------------------------------------------------------------ writing

const CONTENT_TYPES: &str = r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"##;

const RELS: &str = r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/></Relationships>"##;

const APP: &str = r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>Neo Boing Platinum OS Quill</Application></Properties>"##;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const HEAD: &str = r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
"##;
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn val(o: &mut Out, tag: &str, v: usize) {
    o.s("<w:");
    o.s(tag);
    o.s(" w:val=\"");
    o.num(v);
    o.s("\"/>");
}

fn int(o: &mut Out, key: &str, v: i32) {
    o.s(" w:");
    o.s(key);
    o.s(if v < 0 { "=\"-" } else { "=\"" });
    o.num(v.unsigned_abs() as usize);
    o.s("\"");
}

/// The children of `w:rPr`, in the order the format wants.
fn letters_of(o: &mut Out, a: &Attrs, strike: bool, code: Option<&str>) {
    if let Some(f) = code.or(a.font) {
        o.s("<w:rFonts");
        for k in ["ascii", "hAnsi", "cs"] {
            o.s(" w:");
            o.s(k);
            o.s("=\"");
            o.esc(f);
            o.s("\"");
        }
        o.s("/>");
    }
    for (v, tag) in [(a.bold, "b"), (a.italic, "i")] {
        if let Some(v) = v {
            o.s("<w:");
            o.s(tag);
            o.s(if v { "/>" } else { " w:val=\"0\"/>" });
        }
    }
    if strike {
        o.s("<w:strike/>");
    }
    if let Some(c) = a.color {
        o.s("<w:color w:val=\"");
        rich::hex(c, &mut |s| o.s(s));
        o.s("\"/>");
    }
    if let Some(s) = a.size {
        val(o, "sz", s as usize);
    }
    if a.under == Some(true) {
        o.s("<w:u w:val=\"single\"/>");
    }
    if let Some(c) = a.mark {
        o.s("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"");
        rich::hex(c, &mut |s| o.s(s));
        o.s("\"/>");
    }
    match a.raise {
        Some(1) => o.s("<w:vertAlign w:val=\"superscript\"/>"),
        Some(-1) => o.s("<w:vertAlign w:val=\"subscript\"/>"),
        _ => {}
    }
}

/// The children of `w:pPr` after the style and the list.
fn para_of(o: &mut Out, a: &Attrs) {
    if let Some(t) = a.tabs {
        o.s("<w:tabs>");
        for (x, s) in t.list() {
            o.s(match s {
                Stop::Left => "<w:tab w:val=\"left\"",
                Stop::Center => "<w:tab w:val=\"center\"",
                Stop::Right => "<w:tab w:val=\"right\"",
            });
            int(o, "pos", *x as i32);
            o.s("/>");
        }
        o.s("</w:tabs>");
    }
    if a.before.is_some() || a.after.is_some() || a.line.is_some() {
        o.s("<w:spacing");
        if let Some(v) = a.before {
            int(o, "before", v as i32);
        }
        if let Some(v) = a.after {
            int(o, "after", v as i32);
        }
        if let Some(v) = a.line {
            int(o, "line", v as i32 * 240 / 100);
            o.s(" w:lineRule=\"auto\"");
        }
        o.s("/>");
    }
    if a.left.is_some() || a.right.is_some() || a.first.is_some() {
        o.s("<w:ind");
        if let Some(v) = a.left {
            int(o, "left", v as i32);
        }
        if let Some(v) = a.right {
            int(o, "right", v as i32);
        }
        match a.first {
            Some(v) if v < 0 => int(o, "hanging", -(v as i32)),
            Some(v) => int(o, "firstLine", v as i32),
            None => {}
        }
        o.s("/>");
    }
    if let Some(v) = a.align {
        o.s("<w:jc w:val=\"");
        o.s(match v {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify => "both",
        });
        o.s("\"/>");
    }
}

fn styles(o: &mut Out, sheet: &Sheet) {
    o.s(HEAD);
    o.s("<w:styles xmlns:w=\"");
    o.s(W);
    o.s("\"><w:docDefaults><w:rPrDefault><w:rPr>");
    let n = whole(sheet, Style::Normal);
    letters_of(o, &n, false, None);
    o.s("<w:lang w:val=\"sr-Latn-RS\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr>");
    para_of(o, &n);
    o.s("</w:pPr></w:pPrDefault></w:docDefaults>");
    o.s("<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>");
    let list: [(&str, &str, Style, Option<usize>); 11] = [
        ("Title", "Title", Style::Title, None),
        ("Heading1", "heading 1", Style::Head1, Some(0)),
        ("Heading2", "heading 2", Style::Head2, Some(1)),
        ("Heading3", "heading 3", Style::Head3, Some(2)),
        ("Heading4", "heading 4", Style::Head3, Some(3)),
        ("Heading5", "heading 5", Style::Head3, Some(4)),
        ("Heading6", "heading 6", Style::Head3, Some(5)),
        ("Quote", "Quote", Style::Quote, None),
        ("QuillNote", "Quill Note", Style::Note, None),
        ("SourceCode", "Source Code", Style::Code, None),
        ("Caption", "caption", Style::Normal, None),
    ];
    for (id, name, st, level) in list {
        o.s("<w:style w:type=\"paragraph\" w:styleId=\"");
        o.s(id);
        o.s("\"><w:name w:val=\"");
        o.s(name);
        o.s("\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"");
        o.s(if matches!(st, Style::Note | Style::Code | Style::Quote) { id } else { "Normal" });
        o.s("\"/><w:qFormat/><w:pPr>");
        if level.is_some() {
            o.s("<w:keepNext/>");
        }
        let mut a = whole(sheet, st);
        if id == "Caption" {
            (a.italic, a.size, a.align) = (Some(true), Some(20), Some(Align::Center));
        }
        para_of(o, &a);
        if let Some(l) = level {
            val(o, "outlineLvl", l);
        }
        o.s("</w:pPr><w:rPr>");
        letters_of(o, &a, false, if st == Style::Code { Some("Courier New") } else { None });
        o.s("</w:rPr></w:style>");
    }
    o.s(r##"<w:style w:type="paragraph" w:styleId="ListParagraph"><w:name w:val="List Paragraph"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:after="40"/><w:ind w:left="720"/></w:pPr></w:style><w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/><w:rPr><w:color w:val="2F6FD0"/><w:u w:val="single"/></w:rPr></w:style><w:style w:type="table" w:styleId="TableGrid"><w:name w:val="Table Grid"/><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:left w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:bottom w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:right w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:insideH w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:insideV w:val="single" w:sz="4" w:space="0" w:color="auto"/></w:tblBorders></w:tblPr></w:style></w:styles>"##);
}

/// Bullets (list 1) and numbers (list 2), nine levels each.
fn numbering(o: &mut Out) {
    o.s(r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"##);
    o.s("\n<w:numbering xmlns:w=\"");
    o.s(W);
    o.s("\">");
    for (abs, bullet) in [(0, true), (1, false)] {
        o.s("<w:abstractNum w:abstractNumId=\"");
        o.num(abs);
        o.s("\"><w:multiLevelType w:val=\"hybridMultilevel\"/>");
        for l in 0..9usize {
            o.s("<w:lvl w:ilvl=\"");
            o.num(l);
            o.s("\"><w:start w:val=\"1\"/><w:numFmt w:val=\"");
            o.s(if bullet {
                "bullet"
            } else if l % 3 == 1 {
                "lowerLetter"
            } else if l % 3 == 2 {
                "lowerRoman"
            } else {
                "decimal"
            });
            o.s("\"/><w:lvlText w:val=\"");
            if bullet {
                o.s(["•", "◦", "▪"][l % 3]);
            } else {
                o.s("%");
                o.num(l + 1);
                o.s(".");
            }
            o.s("\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"");
            o.num(720 * (l + 1));
            o.s("\" w:hanging=\"360\"/></w:pPr></w:lvl>");
        }
        o.s("</w:abstractNum>");
    }
    o.s(r##"<w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num></w:numbering>"##);
}

/// A document's pictures, in the order they go into the ZIP.
pub(crate) const PICTURES: usize = 64;

struct Doc<'o, 'b, 't> {
    o: &'o mut Out<'b>,
    rels: &'o mut Out<'b>,
    files: &'o dyn Files,
    links: usize,
    pics: &'o mut [&'t str; PICTURES],
    npics: usize,
    cols: [i32; 12],
    n: usize,
    col: usize,
    head: bool,
    jc: Align,
}

impl Doc<'_, '_, '_> {
    fn open_run(&mut self, r: &Run) {
        self.o.s("<w:r>");
        let mut a = r.rich;
        if r.bold || self.head {
            a.bold = Some(!(self.head && a.bold == Some(false)));
        }
        if r.italic {
            a.italic = Some(true);
        }
        let link = r.link.is_some();
        if link || r.strike || r.code || !a.is_empty() {
            self.o.s("<w:rPr>");
            if link {
                self.o.s("<w:rStyle w:val=\"Hyperlink\"/>");
            }
            letters_of(self.o, &a, r.strike, r.code.then_some("Courier New"));
            self.o.s("</w:rPr>");
        }
    }
}

impl<'t> Sink<'t> for Doc<'_, '_, 't> {
    fn para(&mut self, p: &P<'t>) {
        let mut hs = *b"Heading1";
        let style = match p.form {
            Form::Head(h) => {
                hs[7] = b'0' + h.clamp(1, 6);
                core::str::from_utf8(&hs).unwrap_or("Heading1")
            }
            Form::Item { .. } => "ListParagraph",
            Form::Code => "SourceCode",
            Form::Caption => "Caption",
            Form::Body => match p.style {
                Style::Title => "Title",
                Style::Quote => "Quote",
                Style::Note => "QuillNote",
                _ => "",
            },
            _ => "",
        };
        let mut a = p.a;
        self.head = matches!(p.form, Form::Cell { head: true });
        if matches!(p.form, Form::Cell { .. }) {
            a = Attrs { before: Some(0), after: Some(0), ..Attrs::default() };
            if self.jc != Align::Left {
                a.align = Some(self.jc);
            }
        }
        if p.form == Form::Code {
            a = Attrs::default();
        }
        self.o.s("<w:p>");
        if !style.is_empty() || !a.is_empty() || p.form == Form::Rule {
            self.o.s("<w:pPr>");
            if !style.is_empty() {
                self.o.s("<w:pStyle w:val=\"");
                self.o.s(style);
                self.o.s("\"/>");
            }
            if a.page {
                self.o.s("<w:pageBreakBefore/>");
            }
            if let Form::Item { numbered, depth, .. } = p.form {
                self.o.s("<w:numPr>");
                val(self.o, "ilvl", depth as usize);
                val(self.o, "numId", if numbered { 2 } else { 1 });
                self.o.s("</w:numPr>");
            }
            if p.form == Form::Rule {
                self.o.s("<w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"auto\"/></w:pBdr>");
            }
            para_of(self.o, &a);
            self.o.s("</w:pPr>");
        }
        if let Form::Item { tick: t @ 1..=2, .. } = p.form {
            self.run(if t == 2 { "☑ " } else { "☐ " }, &Run::default());
        }
    }
    fn run(&mut self, t: &str, r: &Run<'t>) {
        if let Some(target) = r.link {
            self.links += 1;
            let id = self.links + 200;
            self.rels.s("<Relationship Id=\"rId");
            self.rels.num(id);
            self.rels.s("\" Type=\"");
            self.rels.s(REL);
            self.rels.s("/hyperlink\" Target=\"");
            self.rels.esc(target);
            self.rels.s("\" TargetMode=\"External\"/>");
            self.o.s("<w:hyperlink r:id=\"rId");
            self.o.num(id);
            self.o.s("\">");
        }
        self.open_run(r);
        self.o.s("<w:t xml:space=\"preserve\">");
        self.o.esc(t);
        self.o.s("</w:t></w:r>");
        if r.link.is_some() {
            self.o.s("</w:hyperlink>");
        }
    }
    fn tab(&mut self, r: &Run<'t>) {
        self.open_run(r);
        self.o.s("<w:tab/></w:r>");
    }
    fn line_break(&mut self) {
        self.o.s("<w:r><w:br/></w:r>");
    }
    fn end(&mut self, _: &P<'t>) {
        self.o.s("</w:p>");
        self.head = false;
    }
    fn picture(&mut self, p: &Picture<'t>) {
        if self.files.size(p.file).is_none() || self.npics >= PICTURES {
            // Its words are all there is.
            let words = if p.words.is_empty() { p.file } else { p.words };
            if p.inside || p.words.is_empty() {
                self.run(words, &Run::default());
            }
            return;
        }
        self.pics[self.npics] = p.file;
        self.npics += 1;
        let k = self.npics;
        self.rels.s("<Relationship Id=\"rId");
        self.rels.num(k + 20);
        self.rels.s("\" Type=\"");
        self.rels.s(REL);
        self.rels.s("/image\" Target=\"media/");
        common::image_name(self.rels, k, p.file);
        self.rels.s("\"/>");
        let o = &mut *self.o;
        let (cx, cy) = (p.w as usize * 635, p.h as usize * 635);
        o.s("<w:r><w:drawing>");
        let beside = p.side != Side::Line;
        o.s(if beside {
            "<wp:anchor distT=\"0\" distB=\"76200\" distL=\"114300\" distR=\"114300\" simplePos=\"0\" relativeHeight=\"1\" behindDoc=\"0\" locked=\"0\" layoutInCell=\"1\" allowOverlap=\"1\"><wp:simplePos x=\"0\" y=\"0\"/><wp:positionH relativeFrom=\"margin\"><wp:align>"
        } else {
            "<wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">"
        });
        if beside {
            o.s(if p.side == Side::Left { "left" } else { "right" });
            o.s("</wp:align></wp:positionH><wp:positionV relativeFrom=\"paragraph\"><wp:posOffset>0</wp:posOffset></wp:positionV>");
        }
        o.s("<wp:extent cx=\"");
        o.num(cx);
        o.s("\" cy=\"");
        o.num(cy);
        o.s("\"/>");
        if beside {
            o.s("<wp:wrapSquare wrapText=\"bothSides\"/>");
        }
        o.s("<wp:docPr id=\"");
        o.num(k);
        o.s("\" name=\"Slika ");
        o.num(k);
        o.s("\" descr=\"");
        o.esc(p.words);
        o.s("\"/><a:graphic xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:nvPicPr><pic:cNvPr id=\"");
        o.num(k);
        o.s("\" name=\"slika\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"rId");
        o.num(k + 20);
        o.s("\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"");
        o.num(cx);
        o.s("\" cy=\"");
        o.num(cy);
        o.s("\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic>");
        o.s(if beside { "</wp:anchor></w:drawing></w:r>" } else { "</wp:inline></w:drawing></w:r>" });
    }
    fn table(&mut self, a: &Attrs<'t>, cols: &[i32]) {
        self.cols[..cols.len()].copy_from_slice(cols);
        self.n = cols.len();
        let o = &mut *self.o;
        o.s("<w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/><w:tblW w:w=\"0\" w:type=\"auto\"/>");
        if let Some(b) = a.border.filter(|b| *b != Border::Full) {
            o.s("<w:tblBorders>");
            for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
                o.s("<w:");
                o.s(side);
                o.s(if b == Border::None {
                    " w:val=\"nil\"/>"
                } else {
                    " w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"D0D0D0\"/>"
                });
            }
            o.s("</w:tblBorders>");
        }
        o.s("<w:tblLayout w:type=\"fixed\"/></w:tblPr><w:tblGrid>");
        for w in cols {
            o.s("<w:gridCol");
            int(o, "w", *w);
            o.s("/>");
        }
        o.s("</w:tblGrid>");
    }
    fn row(&mut self) {
        self.o.s("<w:tr>");
        self.col = 0;
    }
    fn cell(&mut self, c: Cell) {
        let (w, h, up) = match c {
            Cell::Own(w, h, a) => {
                self.jc = a;
                (w, h, false)
            }
            Cell::Left => return,
            Cell::Up => (1, 1, true),
        };
        let wide: i32 = self.cols[self.col.min(self.n)..(self.col + w).min(self.n)].iter().sum();
        self.o.s("<w:tc><w:tcPr><w:tcW");
        int(self.o, "w", wide);
        self.o.s(" w:type=\"dxa\"/>");
        if w > 1 {
            val(self.o, "gridSpan", w);
        }
        if h > 1 {
            self.o.s("<w:vMerge w:val=\"restart\"/>");
        }
        self.o.s(if up { "<w:vMerge/></w:tcPr><w:p/>" } else { "</w:tcPr>" });
    }
    fn cell_end(&mut self, c: Cell) {
        self.col += 1;
        if c != Cell::Left {
            self.o.s("</w:tc>");
        }
        self.jc = Align::Left;
    }
    fn row_end(&mut self) {
        self.o.s("</w:tr>");
    }
    fn table_end(&mut self, last: bool) {
        self.o.s("</w:tbl>");
        if last {
            // Word wants a paragraph after a table.
            self.o.s("<w:p/>");
        }
    }
}

/// A header or footer part.
fn header_part(o: &mut Out, tag: &str, what: &str, title: &str, wide: i32) {
    o.s(HEAD);
    o.s("<w:");
    o.s(tag);
    o.s(" xmlns:w=\"");
    o.s(W);
    o.s("\"><w:p><w:pPr><w:tabs><w:tab w:val=\"center\"");
    int(o, "pos", wide / 2);
    o.s("/><w:tab w:val=\"right\"");
    int(o, "pos", wide);
    o.s("/></w:tabs><w:spacing w:before=\"0\" w:after=\"0\"/></w:pPr>");
    for (k, part) in common::three(what).iter().enumerate() {
        if k > 0 {
            o.s("<w:r><w:tab/></w:r>");
        }
        common::fields(part, title, &mut |s, f| match f {
            0 => {
                o.s("<w:r><w:t xml:space=\"preserve\">");
                o.esc(s);
                o.s("</w:t></w:r>");
            }
            _ => o.s(if f == 1 {
                "<w:fldSimple w:instr=\"PAGE\"><w:r><w:t>1</w:t></w:r></w:fldSimple>"
            } else {
                "<w:fldSimple w:instr=\"NUMPAGES\"><w:r><w:t>1</w:t></w:r></w:fldSimple>"
            }),
        });
    }
    o.s("</w:p></w:");
    o.s(tag);
    o.s(">");
}

/// Writes Quill's Markdown as a DOCX; returns its length in `out`.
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
    // The document in one half, the small parts and a picture at a time in
    // the other.
    let (dbuf, rest) = scratch.split_at_mut(scratch.len() / 2);
    let (rbuf, spare) = rest.split_at_mut(rest.len() / 4);
    let mut o = Out::new(dbuf);
    let mut rels = Out::new(rbuf);
    o.s(HEAD);
    o.s("<w:document xmlns:w=\"");
    o.s(W);
    o.s("\" xmlns:r=\"");
    o.s(REL);
    o.s("\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\"><w:body>");
    rels.s(HEAD);
    rels.s("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">");
    let parts: [(&str, &str, bool); 4] = [
        ("styles", "styles.xml", true),
        ("numbering", "numbering.xml", true),
        ("header", "header1.xml", !paper.header.is_empty()),
        ("footer", "footer1.xml", !paper.footer.is_empty()),
    ];
    for (k, (kind, target, _)) in parts.iter().enumerate().filter(|p| p.1 .2) {
        rels.s("<Relationship Id=\"rId");
        rels.num(k + 1);
        rels.s("\" Type=\"");
        rels.s(REL);
        rels.s("/");
        rels.s(kind);
        rels.s("\" Target=\"");
        rels.s(target);
        rels.s("\"/>");
    }
    let npics = {
        let mut d = Doc {
            o: &mut o,
            rels: &mut rels,
            files,
            links: 0,
            pics: &mut pics,
            npics: 0,
            cols: [0; 12],
            n: 0,
            col: 0,
            head: false,
            jc: Align::Left,
        };
        common::walk(src, &paper, files, &mut d);
        d.npics
    };
    o.s("<w:sectPr>");
    if parts[2].2 {
        o.s("<w:headerReference w:type=\"default\" r:id=\"rId3\"/>");
    }
    if parts[3].2 {
        o.s("<w:footerReference w:type=\"default\" r:id=\"rId4\"/>");
    }
    o.s("<w:pgSz");
    int(&mut o, "w", paper.w);
    int(&mut o, "h", paper.h);
    if paper.landscape() {
        o.s(" w:orient=\"landscape\"");
    }
    o.s("/><w:pgMar");
    for (k, v) in [("top", paper.top), ("right", paper.right), ("bottom", paper.bottom), ("left", paper.left)] {
        int(&mut o, k, v);
    }
    o.s(" w:header=\"709\" w:footer=\"709\" w:gutter=\"0\"/>");
    if paper.first {
        o.s("<w:titlePg/>");
    }
    o.s("</w:sectPr></w:body></w:document>");
    rels.s("</Relationships>");
    if o.full || rels.full {
        return Err(Error::TooBig);
    }
    let (doc, rels) = (&o.b[..o.n], &rels.b[..rels.n]);
    let mut z = Writer::new(out);
    let mut add = |name: &str, data: &[u8]| z.add_packed(name, data, date, time).map_err(Error::Zip);
    let mut types = Out::new(&mut spare[..]);
    // The kinds of pictures and the header parts, beside the usual ones.
    let (head, tail) = CONTENT_TYPES.split_at(CONTENT_TYPES.find("<Override").unwrap_or(0));
    types.s(head);
    for (ext, mime) in [("png", "image/png"), ("jpg", "image/jpeg"), ("jpeg", "image/jpeg"), ("qoi", "image/qoi")] {
        types.s("<Default Extension=\"");
        types.s(ext);
        types.s("\" ContentType=\"");
        types.s(mime);
        types.s("\"/>");
    }
    types.s(tail.trim_end_matches("</Types>"));
    for (kind, name, _) in parts[2..].iter().filter(|p| p.2) {
        types.s("<Override PartName=\"/word/");
        types.s(name);
        types.s("\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.");
        types.s(kind);
        types.s("+xml\"/>");
    }
    types.s("</Types>");
    if types.full {
        return Err(Error::TooBig);
    }
    let n = types.n;
    add("[Content_Types].xml", &spare[..n])?;
    add("_rels/.rels", RELS.as_bytes())?;
    add("docProps/app.xml", APP.as_bytes())?;
    add("word/document.xml", doc)?;
    add("word/_rels/document.xml.rels", rels)?;
    for (k, name) in
        ["word/styles.xml", "word/numbering.xml", "word/header1.xml", "word/footer1.xml"].iter().enumerate()
    {
        if !parts[k].2 {
            continue;
        }
        let mut p = Out::new(&mut spare[..]);
        match k {
            0 => styles(&mut p, &sheet),
            1 => numbering(&mut p),
            2 => header_part(&mut p, "hdr", paper.header, title, paper.wide()),
            _ => header_part(&mut p, "ftr", paper.footer, title, paper.wide()),
        }
        if p.full {
            return Err(Error::TooBig);
        }
        let n = p.n;
        add(name, &spare[..n])?;
    }
    for (k, file) in pics[..npics].iter().enumerate() {
        let mut name = [0u8; 32];
        let mut p = Out::new(&mut name);
        p.s("word/media/");
        common::image_name(&mut p, k + 1, file);
        let len = p.n;
        let n = files.load(file, spare).ok_or(Error::TooBig)?;
        // Pictures are packed already.
        z.add(core::str::from_utf8(&name[..len]).unwrap_or(""), &spare[..n], date, time).map_err(Error::Zip)?;
    }
    z.finish().map_err(Error::Zip)
}
