//! ODT (OpenDocument Text, LibreOffice and others): read into Markdown
//! and written from it.
//!
//! Kept: headings (`text:h` and heading styles), paragraphs, line breaks,
//! tabs and spaces, bold, italic and monospace (from automatic and named
//! styles), links, bullet and numbered lists with levels, quotes, tables.
//! Not kept, counted in `lost`: pictures and frames, notes, comments.

use crate::md::{self, Block, Look, MdOut, Out, Para};
use crate::xml::{attr, decode, element, Tok, Toks};
use crate::{Error, Read};
use neo_zip::{Archive, Writer};

pub const MIME: &str = "application/vnd.oasis.opendocument.text";

fn member<'a>(zip: &Archive, name: &str, buf: &'a mut [u8]) -> Result<&'a str, Error> {
    let Some(e) = zip.find(name) else { return Ok("") };
    let n = zip.unpack(&e, buf).map_err(Error::Zip)?;
    Ok(core::str::from_utf8(&buf[..n]).unwrap_or(""))
}

/// What a style says: look, and heading level (1-6) or 7 for a quote.
#[derive(Clone, Copy, Default)]
struct Style {
    look: Look,
    kind: u8,
}

/// A few styles remembered, so each span does not search the file again.
struct Cache<'a> {
    names: [&'a str; 32],
    vals: [Style; 32],
    n: usize,
}

fn heading_of(name: &str) -> u8 {
    // "Heading_20_2", "Heading 2", "Naslov_20_2" all end in the level.
    let n = name;
    let lower_starts = |p: &str| n.len() >= p.len() && n[..p.len()].eq_ignore_ascii_case(p);
    if lower_starts("Heading") || lower_starts("Naslov") || lower_starts("Title") {
        if lower_starts("Title") {
            return 1;
        }
        let d = n.bytes().last().unwrap_or(b'1');
        if (b'1'..=b'6').contains(&d) {
            return d - b'0';
        }
        return 1;
    }
    if lower_starts("Subtitle") {
        return 2;
    }
    if lower_starts("Quotations")
        || lower_starts("Quote")
        || lower_starts("Citat")
        || lower_starts("Block")
        || n.contains("Quotation")
    {
        return 7;
    }
    0
}

fn look_of(el: &str) -> Look {
    let mut l = Look::default();
    for t in Toks::new(el) {
        if let Tok::Open { name: "style:text-properties", attrs, .. } = t {
            if let Some(w) = attr(attrs, "fo:font-weight") {
                l.bold = w == "bold" || w.parse::<u32>().is_ok_and(|v| v >= 600);
            }
            if let Some(s) = attr(attrs, "fo:font-style") {
                l.italic = s == "italic" || s == "oblique";
            }
            if let Some(f) = attr(attrs, "style:font-name").or_else(|| attr(attrs, "fo:font-family")) {
                l.code = ["Mono", "Courier", "Consolas", "Code"].iter().any(|m| f.contains(m));
            }
        }
    }
    l
}

impl<'a> Cache<'a> {
    fn get(&mut self, content: &'a str, styles: &'a str, name: &'a str) -> Style {
        if name.is_empty() {
            return Style::default();
        }
        if let Some(i) = self.names[..self.n].iter().position(|&x| x == name) {
            return self.vals[i];
        }
        let mut st = Style { look: Look::default(), kind: heading_of(name) };
        let el = element(content, "style:style", "style:name", name)
            .or_else(|| element(styles, "style:style", "style:name", name));
        if let Some(el) = el {
            st.look = look_of(el);
            if name.contains("Source") || name.contains("Preformatted") {
                st.look.code = true;
            }
            if st.kind == 0 {
                if let Some(Tok::Open { attrs, .. }) = Toks::new(el).next() {
                    if let Some(p) = attr(attrs, "style:parent-style-name") {
                        st.kind = heading_of(p);
                        let parent = self.get(content, styles, p);
                        st.kind = st.kind.max(parent.kind);
                        st.look.bold |= parent.look.bold && st.kind == 0;
                        st.look.code |= parent.look.code;
                    }
                }
            }
        }
        // Heading styles are bold by nature; the # says so already.
        if st.kind != 0 {
            st.look = Look::default();
        }
        if self.n < self.names.len() {
            self.names[self.n] = name;
            self.vals[self.n] = st;
            self.n += 1;
        }
        st
    }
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

/// Reads an ODT into Markdown.
pub fn read(data: &[u8], scratch: &mut [u8], out: &mut [u8]) -> Result<Read, Error> {
    let zip = Archive::open(data).map_err(Error::Zip)?;
    if zip.find("content.xml").is_none() {
        return Err(Error::NotOdt);
    }
    let (a, rest) = scratch.split_at_mut(scratch.len() / 4);
    let styles = member(&zip, "styles.xml", a)?;
    let content = member(&zip, "content.xml", rest)?;

    let mut m = MdOut::new(out);
    let mut cache = Cache { names: [""; 32], vals: [Style::default(); 32], n: 0 };
    // Looks of the open spans; the paragraph's own look at the bottom.
    let mut stack = [Look::default(); 12];
    let mut depth = 0usize;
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
    let mut link_target = "";
    let mut in_link = false;

    let mut tk = Toks::new(content);
    // Straight to the body.
    for t in tk.by_ref() {
        if matches!(t, Tok::Open { name: "office:text", .. }) {
            break;
        }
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
        match t {
            Tok::Open { name, attrs, empty } => match name {
                "text:h" | "text:p" => {
                    let st = cache.get(content, styles, attr(attrs, "text:style-name").unwrap_or(""));
                    let level = attr(attrs, "text:outline-level").and_then(|v| v.parse::<u8>().ok());
                    let kind = if name == "text:h" { level.unwrap_or(1).clamp(1, 6) } else { st.kind };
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
                            _ => Para::Plain,
                        }
                    };
                    item_first = false;
                    if cell_depth == 0 {
                        m.start(para);
                    } else if in_para {
                        m.text(" ", Look::default());
                    }
                    depth = 0;
                    stack[0] = st.look;
                    in_para = !empty;
                    if empty && cell_depth == 0 {
                        m.end();
                    }
                }
                "text:span" if in_para && !empty => {
                    let st = cache.get(content, styles, attr(attrs, "text:style-name").unwrap_or(""));
                    let below = stack[depth];
                    if depth + 1 < stack.len() {
                        depth += 1;
                        stack[depth] = Look {
                            bold: below.bold || st.look.bold,
                            italic: below.italic || st.look.italic,
                            code: below.code || st.look.code,
                        };
                    }
                }
                "text:a" if in_para && !empty => {
                    link_target = attr(attrs, "xlink:href").unwrap_or("");
                    in_link = true;
                    m.link_start();
                }
                "text:s" if in_para => {
                    let c = attr(attrs, "text:c").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).min(64);
                    for _ in 0..c {
                        m.text(" ", stack[depth]);
                    }
                }
                "text:tab" if in_para => m.tab(),
                "text:line-break" if in_para => m.line_break(),
                "text:list" if !empty => {
                    if list_depth == 0 {
                        list_style = attr(attrs, "text:style-name").unwrap_or("");
                        counters = [0; 9];
                    }
                    list_depth += 1;
                }
                "text:list-item" | "text:list-header" => item_first = name == "text:list-item",
                "table:table" if !empty && cell_depth == 0 => m.start(Para::Cell),
                "table:table-cell" if !empty => {
                    cell_depth += 1;
                    if cell_depth == 1 {
                        m.start(Para::Cell);
                    }
                }
                "table:table-cell" | "table:covered-table-cell" if empty && cell_depth == 0 => {
                    m.start(Para::Cell);
                    m.cell_end();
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
                    if cell_depth == 0 {
                        m.end();
                    }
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
                    }
                    cell_depth = cell_depth.saturating_sub(1);
                }
                "table:table-row" if cell_depth == 0 => m.row_end(),
                "table:table" if cell_depth == 0 => m.table_end(),
                "office:text" => break,
                _ => {}
            },
            Tok::Text(s) if in_para => {
                // ODF: runs of white space in text count as one space.
                let look = stack[depth];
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

const NS: &str = r##" xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" office:version="1.3""##;

const MANIFEST: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="application/vnd.oasis.opendocument.text"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="meta.xml" manifest:media-type="text/xml"/></manifest:manifest>"##;

const STYLES_BODY: &str = concat!(
    r##"<office:font-face-decls><style:font-face style:name="Liberation Serif" svg:font-family="'Liberation Serif'" style:font-family-generic="roman"/><style:font-face style:name="Liberation Sans" svg:font-family="'Liberation Sans'" style:font-family-generic="swiss"/><style:font-face style:name="Liberation Mono" svg:font-family="'Liberation Mono'" style:font-pitch="fixed"/></office:font-face-decls>"##,
    r##"<office:styles><style:default-style style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.25cm"/><style:text-properties style:font-name="Liberation Serif" fo:font-size="12pt" fo:language="sr" fo:country="RS"/></style:default-style>"##,
    r##"<style:style style:name="Standard" style:family="paragraph" style:class="text"/>"##,
    r##"<style:style style:name="Text_20_body" style:display-name="Text body" style:family="paragraph" style:parent-style-name="Standard" style:class="text"/>"##,
    r##"<style:style style:name="Heading" style:family="paragraph" style:parent-style-name="Standard" style:next-style-name="Text_20_body" style:class="text"><style:paragraph-properties fo:margin-top="0.42cm" fo:margin-bottom="0.21cm" fo:keep-with-next="always"/><style:text-properties style:font-name="Liberation Sans" fo:font-weight="bold" fo:color="#2f6fd0"/></style:style>"##,
    r##"<style:style style:name="Heading_20_1" style:display-name="Heading 1" style:family="paragraph" style:parent-style-name="Heading" style:default-outline-level="1" style:class="text"><style:text-properties fo:font-size="18pt"/></style:style>"##,
    r##"<style:style style:name="Heading_20_2" style:display-name="Heading 2" style:family="paragraph" style:parent-style-name="Heading" style:default-outline-level="2" style:class="text"><style:text-properties fo:font-size="15pt"/></style:style>"##,
    r##"<style:style style:name="Heading_20_3" style:display-name="Heading 3" style:family="paragraph" style:parent-style-name="Heading" style:default-outline-level="3" style:class="text"><style:text-properties fo:font-size="13pt"/></style:style>"##,
    r##"<style:style style:name="Heading_20_4" style:display-name="Heading 4" style:family="paragraph" style:parent-style-name="Heading" style:default-outline-level="4" style:class="text"><style:text-properties fo:font-size="12pt" fo:font-style="italic"/></style:style>"##,
    r##"<style:style style:name="Heading_20_5" style:display-name="Heading 5" style:family="paragraph" style:parent-style-name="Heading" style:default-outline-level="5" style:class="text"><style:text-properties fo:font-size="11pt"/></style:style>"##,
    r##"<style:style style:name="Heading_20_6" style:display-name="Heading 6" style:family="paragraph" style:parent-style-name="Heading" style:default-outline-level="6" style:class="text"><style:text-properties fo:font-size="11pt" fo:font-style="italic"/></style:style>"##,
    r##"<style:style style:name="Quotations" style:family="paragraph" style:parent-style-name="Standard" style:class="html"><style:paragraph-properties fo:margin-left="1cm" fo:margin-right="1cm"/><style:text-properties fo:font-style="italic" fo:color="#555555"/></style:style>"##,
    r##"<style:style style:name="Preformatted_20_Text" style:display-name="Preformatted Text" style:family="paragraph" style:parent-style-name="Standard" style:class="html"><style:paragraph-properties fo:margin-bottom="0cm"/><style:text-properties style:font-name="Liberation Mono" fo:font-size="10pt"/></style:style>"##,
    r##"<style:style style:name="Table_20_Contents" style:display-name="Table Contents" style:family="paragraph" style:parent-style-name="Standard" style:class="extra"/>"##,
    r##"<style:style style:name="Internet_20_link" style:display-name="Internet link" style:family="text"><style:text-properties fo:color="#2f6fd0" style:text-underline-style="solid" style:text-underline-width="auto" style:text-underline-color="font-color"/></style:style>"##,
    r##"</office:styles><office:automatic-styles><style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" fo:margin-top="2.5cm" fo:margin-bottom="2.5cm" fo:margin-left="2.5cm" fo:margin-right="2.5cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"/></office:master-styles>"##
);

const AUTO_STYLES: &str = concat!(
    r##"<office:automatic-styles>"##,
    r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"##,
    r##"<style:style style:name="T2" style:family="text"><style:text-properties fo:font-style="italic"/></style:style>"##,
    r##"<style:style style:name="T3" style:family="text"><style:text-properties fo:font-weight="bold" fo:font-style="italic"/></style:style>"##,
    r##"<style:style style:name="T4" style:family="text"><style:text-properties style:font-name="Liberation Mono"/></style:style>"##,
    r##"<style:style style:name="T5" style:family="text"><style:text-properties style:font-name="Liberation Mono" fo:font-weight="bold"/></style:style>"##,
    r##"<style:style style:name="T6" style:family="text"><style:text-properties style:font-name="Liberation Mono" fo:font-style="italic"/></style:style>"##,
    r##"<style:style style:name="T7" style:family="text"><style:text-properties style:font-name="Liberation Mono" fo:font-weight="bold" fo:font-style="italic"/></style:style>"##,
    r##"<style:style style:name="Rule" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:border-bottom="0.5pt solid #000000" fo:padding="0.05cm"/></style:style>"##,
    r##"<style:style style:name="Tbl" style:family="table"><style:table-properties style:width="16cm" table:align="margins"/></style:style>"##,
    r##"<style:style style:name="Cell" style:family="table-cell"><style:table-cell-properties fo:padding="0.1cm" fo:border="0.5pt solid #000000"/></style:style>"##,
);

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

fn spans(o: &mut Out, line: &str, base: Look) {
    md::inline(line, &mut |s| {
        if s.text.is_empty() {
            return;
        }
        let l = Look {
            bold: s.look.bold || base.bold,
            italic: s.look.italic || base.italic,
            code: s.look.code || base.code,
        };
        if let Some(target) = s.link {
            o.s("<text:a xlink:type=\"simple\" xlink:href=\"");
            o.esc(target);
            o.s("\" text:style-name=\"Internet_20_link\">");
            text(o, s.text, Look { code: false, ..l });
            o.s("</text:a>");
        } else {
            text(o, s.text, l);
        }
    });
}

fn text(o: &mut Out, t: &str, l: Look) {
    let n = (l.bold as usize) + 2 * (l.italic as usize) + 4 * (l.code as usize);
    if n > 0 {
        o.s("<text:span text:style-name=\"T");
        o.num(n);
        o.s("\">");
    }
    // Spaces beyond one, and tabs, are elements in ODF.
    let mut prev_space = true;
    for c in t.chars() {
        match c {
            '\t' => o.s("<text:tab/>"),
            ' ' if prev_space => o.s("<text:s/>"),
            ' ' => o.s(" "),
            _ => {
                let mut b = [0u8; 4];
                o.esc(c.encode_utf8(&mut b));
            }
        }
        prev_space = c == ' ';
    }
    if n > 0 {
        o.s("</text:span>");
    }
}

fn para(o: &mut Out, tag: &str, attrs: &str, lines: &str, quote: bool, base: Look) {
    o.s("<");
    o.s(tag);
    o.s(attrs);
    o.s(">");
    for (k, line) in lines.split('\n').enumerate() {
        if k > 0 {
            o.s("<text:line-break/>");
        }
        let line = line.trim_end();
        let line = if quote { line.trim_start_matches('>').trim_start() } else { line };
        spans(o, line, base);
    }
    o.s("</");
    o.s(tag);
    o.s(">");
}

/// Writes Quill's Markdown as an ODT; returns its length in `out`.
pub fn write(src: &str, scratch: &mut [u8], out: &mut [u8], date: u16, time: u16) -> Result<usize, Error> {
    let (cbuf, sbuf) = scratch.split_at_mut(scratch.len() * 3 / 4);
    let mut o = Out::new(cbuf);
    o.s("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-content");
    o.s(NS);
    o.s(">");
    o.s(AUTO_STYLES);
    list_styles(&mut o);
    o.s("</office:automatic-styles><office:body><office:text>");
    // The open lists: their kind, so a change of kind starts a new list.
    let mut open: [bool; 9] = [false; 9];
    let mut levels = 0usize;
    let close_lists = |o: &mut Out, levels: &mut usize, to: usize| {
        while *levels > to {
            o.s("</text:list-item></text:list>");
            *levels -= 1;
        }
    };
    for b in md::blocks(src) {
        if !matches!(b, Block::Item { .. }) {
            close_lists(&mut o, &mut levels, 0);
        }
        match b {
            Block::Heading(l, t) => {
                o.s("<text:h text:style-name=\"Heading_20_");
                o.num(l as usize);
                o.s("\" text:outline-level=\"");
                o.num(l as usize);
                o.s("\">");
                spans(&mut o, t, Look::default());
                o.s("</text:h>");
            }
            Block::Para(t) => para(&mut o, "text:p", " text:style-name=\"Text_20_body\"", t, false, Look::default()),
            Block::Quote(t) => para(&mut o, "text:p", " text:style-name=\"Quotations\"", t, true, Look::default()),
            Block::Code(t) => {
                o.s("<text:p text:style-name=\"Preformatted_20_Text\">");
                text(&mut o, t, Look::default());
                o.s("</text:p>");
            }
            Block::Rule => o.s("<text:p text:style-name=\"Rule\"/>"),
            Block::Item { numbered, level, text: t } => {
                let want = level as usize + 1;
                // Same level, other kind at the top: a new list.
                if levels >= 1 && want == 1 && open[0] != numbered {
                    close_lists(&mut o, &mut levels, 0);
                }
                if levels >= want {
                    close_lists(&mut o, &mut levels, want);
                    o.s("</text:list-item><text:list-item>");
                } else {
                    while levels < want {
                        o.s("<text:list");
                        if levels == 0 {
                            o.s(if numbered { " text:style-name=\"L2\"" } else { " text:style-name=\"L1\"" });
                        }
                        o.s("><text:list-item>");
                        open[levels] = numbered;
                        levels += 1;
                    }
                }
                para(&mut o, "text:p", " text:style-name=\"Standard\"", t, false, Look::default());
            }
            Block::Table(rows) => {
                let cols = rows.lines().next().map_or(1, |l| md::cells(l).count()).max(1);
                o.s("<table:table table:name=\"Tabela\" table:style-name=\"Tbl\"><table:table-column table:number-columns-repeated=\"");
                o.num(cols);
                o.s("\"/>");
                for (r, line) in rows.lines().enumerate() {
                    if md::is_table_rule(line) {
                        continue;
                    }
                    o.s("<table:table-row>");
                    let mut n = 0;
                    for cell in md::cells(line).take(cols) {
                        o.s("<table:table-cell table:style-name=\"Cell\" office:value-type=\"string\">");
                        para(
                            &mut o,
                            "text:p",
                            " text:style-name=\"Table_20_Contents\"",
                            cell,
                            false,
                            Look { bold: r == 0, ..Look::default() },
                        );
                        o.s("</table:table-cell>");
                        n += 1;
                    }
                    while n < cols {
                        o.s("<table:table-cell table:style-name=\"Cell\"><text:p/></table:table-cell>");
                        n += 1;
                    }
                    o.s("</table:table-row>");
                }
                o.s("</table:table>");
            }
        }
    }
    close_lists(&mut o, &mut levels, 0);
    o.s("</office:text></office:body></office:document-content>");
    let mut st = Out::new(sbuf);
    st.s("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-styles");
    st.s(NS);
    st.s(">");
    st.s(STYLES_BODY);
    st.s("</office:document-styles>");
    if o.full || st.full {
        return Err(Error::TooBig);
    }
    let (cn, sn) = (o.n, st.n);
    let (cbuf, sbuf) = scratch.split_at(scratch.len() * 3 / 4);
    let meta = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:meta=\"urn:oasis:names:tc:opendocument:xmlns:meta:1.0\" office:version=\"1.3\">",
        "<office:meta><meta:generator>Neo Boing Platinum OS Quill</meta:generator></office:meta></office:document-meta>"
    );
    let mut z = Writer::new(out);
    // The mimetype comes first and is stored, as ODF asks.
    z.add("mimetype", MIME.as_bytes(), date, time).map_err(Error::Zip)?;
    z.add_packed("META-INF/manifest.xml", MANIFEST.as_bytes(), date, time).map_err(Error::Zip)?;
    z.add_packed("meta.xml", meta.as_bytes(), date, time).map_err(Error::Zip)?;
    z.add_packed("styles.xml", &sbuf[..sn], date, time).map_err(Error::Zip)?;
    z.add_packed("content.xml", &cbuf[..cn], date, time).map_err(Error::Zip)?;
    z.finish().map_err(Error::Zip)
}
