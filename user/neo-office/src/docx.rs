//! DOCX (Office Open XML, Word 2007 and later): read into Markdown and
//! written from it.
//!
//! Kept: headings (by style, also Serbian and other named styles, through
//! styles.xml), paragraphs, line breaks, tabs, bold, italic, monospace,
//! links, bullet and numbered lists with levels (through numbering.xml),
//! quotes, tables (as Markdown tables). Not kept, and counted in `lost`:
//! pictures and drawings, footnotes, comments, text boxes; tracked
//! deletions are left out, insertions kept.

use crate::md::{self, Block, Look, MdOut, Out, Para};
use crate::xml::{attr, decode, element, Tok, Toks};
use crate::{Error, Read};
use neo_zip::{Archive, Writer};

fn member<'a>(zip: &Archive, name: &str, buf: &'a mut [u8]) -> Result<&'a str, Error> {
    let Some(e) = zip.find(name) else { return Ok("") };
    let n = zip.unpack(&e, buf).map_err(Error::Zip)?;
    Ok(core::str::from_utf8(&buf[..n]).unwrap_or(""))
}

fn on(attrs: &str) -> bool {
    !matches!(attr(attrs, "w:val"), Some("0" | "false" | "none" | "off"))
}

/// The heading level (1-6), or 7 for a quote, of a paragraph style.
fn style_kind(styles: &str, id: &str) -> u8 {
    let low_starts = |s: &str, p: &str| s.len() >= p.len() && s[..p.len()].eq_ignore_ascii_case(p);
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
        if n.eq_ignore_ascii_case("title") {
            return 1;
        }
        if n.eq_ignore_ascii_case("subtitle") {
            return 2;
        }
        if low_starts(n, "quote")
            || low_starts(n, "intense quote")
            || low_starts(n, "intensequote")
            || low_starts(n, "block")
            || n.contains("Quotation")
        {
            return 7;
        }
        0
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

fn is_mono(font: &str) -> bool {
    ["Courier", "Consolas", "Mono", "Menlo", "Lucida Console", "Source Code"].iter().any(|m| font.contains(m))
}

/// Reads a DOCX into Markdown.
pub fn read(data: &[u8], scratch: &mut [u8], out: &mut [u8]) -> Result<Read, Error> {
    let zip = Archive::open(data).map_err(Error::Zip)?;
    if zip.find("word/document.xml").is_none() {
        return Err(Error::NotDocx);
    }
    // The small parts first, then the document after them.
    let (a, rest) = scratch.split_at_mut(scratch.len() / 8);
    let rels = member(&zip, "word/_rels/document.xml.rels", a)?;
    let (b, rest) = rest.split_at_mut(rest.len() / 4);
    let styles = member(&zip, "word/styles.xml", b)?;
    let (c, rest) = rest.split_at_mut(rest.len() / 5);
    let numbering = member(&zip, "word/numbering.xml", c)?;
    let doc = member(&zip, "word/document.xml", rest)?;

    let mut m = MdOut::new(out);
    // The paragraph being read: its kind waits for </w:pPr>.
    let mut para = Para::Plain;
    let mut style = 0u8;
    let (mut num_id, mut ilvl) = ("", "0");
    let mut in_ppr = false;
    let mut in_rpr = false;
    let mut look = Look::default();
    let mut in_t = false;
    // Inside something left out (deleted text, field code, picture, note).
    let mut skip = 0u32;
    let mut skip_tag = "";
    // Numbers of numbered lists, by level, and the list they belong to.
    let mut counters = [0u32; 9];
    let mut counter_list = "";
    let mut link_depth = 0u32;
    let mut link_target = "";
    let mut cell_depth = 0u32;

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
                    style = 0;
                    num_id = "";
                    ilvl = "0";
                    in_ppr = false;
                }
                "w:pPr" if !empty => in_ppr = true,
                "w:pStyle" if in_ppr => {
                    style = style_kind(styles, attr(attrs, "w:val").unwrap_or(""));
                    let id = attr(attrs, "w:val").unwrap_or("");
                    if num_id.is_empty() && (id.starts_with("ListBullet") || id.starts_with("ListNumber")) {
                        num_id = if id.starts_with("ListBullet") { "-bullet" } else { "-number" };
                    }
                }
                "w:numId" if in_ppr => num_id = attr(attrs, "w:val").unwrap_or(""),
                "w:ilvl" if in_ppr => ilvl = attr(attrs, "w:val").unwrap_or("0"),
                "w:rPr" if !empty && !in_ppr => {
                    in_rpr = true;
                    look = Look::default();
                }
                "w:r" => look = Look::default(),
                "w:b" if in_rpr => look.bold = on(attrs),
                "w:i" if in_rpr => look.italic = on(attrs),
                "w:rStyle" if in_rpr => {
                    let v = attr(attrs, "w:val").unwrap_or("");
                    if v.contains("Strong") {
                        look.bold = true;
                    } else if v.contains("Emphasis") {
                        look.italic = true;
                    } else if v.contains("Code") || v.contains("Source") || v.contains("Verbatim") {
                        look.code = true;
                    }
                }
                "w:rFonts" if in_rpr => {
                    look.code = attr(attrs, "w:ascii").or_else(|| attr(attrs, "w:hAnsi")).is_some_and(is_mono)
                }
                "w:t" if !empty => in_t = true,
                "w:tab" if !in_ppr && !in_rpr => m.tab(),
                "w:br" | "w:cr" => {
                    if !matches!(attr(attrs, "w:type"), Some("page" | "column")) {
                        m.line_break();
                    }
                }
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
                    }
                }
                "w:tc" if !empty => {
                    cell_depth += 1;
                    if cell_depth == 1 {
                        m.start(Para::Cell);
                    }
                }
                "w:del" | "w:instrText" | "w:delText" | "w:fldData" | "w:commentReference" if !empty => {
                    skip = 1;
                    skip_tag = name;
                }
                "w:drawing"
                | "w:pict"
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
                    para = if !num_id.is_empty() && num_id != "0" {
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
                        match style {
                            1..=6 => Para::Heading(style),
                            7 => Para::Quote,
                            _ => Para::Plain,
                        }
                    };
                    if cell_depth == 0 {
                        m.start(para);
                    }
                }
                "w:rPr" => in_rpr = false,
                "w:t" => in_t = false,
                "w:p" => {
                    if cell_depth == 0 {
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
                        m.cell_end();
                    }
                    cell_depth = cell_depth.saturating_sub(1);
                }
                "w:tr" if cell_depth == 0 => m.row_end(),
                "w:tbl" if cell_depth == 0 => m.table_end(),
                _ => {}
            },
            Tok::Text(s) if in_t => decode(s, |p| m.text(p, look)),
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

const STYLES: &str = concat!(
    r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:lang w:val="sr-Latn-RS"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="160" w:line="259" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>"##,
    r##"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="360" w:after="120"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/><w:color w:val="2F6FD0"/><w:sz w:val="36"/></w:rPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="240" w:after="80"/><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:b/><w:color w:val="2F6FD0"/><w:sz w:val="30"/></w:rPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="200" w:after="60"/><w:outlineLvl w:val="2"/></w:pPr><w:rPr><w:b/><w:sz w:val="26"/></w:rPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="Heading4"><w:name w:val="heading 4"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:outlineLvl w:val="3"/></w:pPr><w:rPr><w:b/><w:i/></w:rPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="Heading5"><w:name w:val="heading 5"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:outlineLvl w:val="4"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="Heading6"><w:name w:val="heading 6"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:outlineLvl w:val="5"/></w:pPr><w:rPr><w:i/></w:rPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:ind w:left="720"/></w:pPr><w:rPr><w:i/><w:color w:val="555555"/></w:rPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="ListParagraph"><w:name w:val="List Paragraph"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:after="40"/><w:ind w:left="720"/></w:pPr></w:style>"##,
    r##"<w:style w:type="paragraph" w:styleId="SourceCode"><w:name w:val="Source Code"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:after="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Courier New" w:hAnsi="Courier New"/><w:sz w:val="20"/></w:rPr></w:style>"##,
    r##"<w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/><w:rPr><w:color w:val="2F6FD0"/><w:u w:val="single"/></w:rPr></w:style>"##,
    r##"<w:style w:type="table" w:styleId="TableGrid"><w:name w:val="Table Grid"/><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:left w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:bottom w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:right w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:insideH w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:insideV w:val="single" w:sz="4" w:space="0" w:color="auto"/></w:tblBorders></w:tblPr></w:style>"##,
    r##"</w:styles>"##
);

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

struct Doc<'o, 'b> {
    o: &'o mut Out<'b>,
    rels: &'o mut Out<'b>,
    links: usize,
}

impl Doc<'_, '_> {
    fn runs(&mut self, line: &str, base: Look) {
        md::inline(line, &mut |s| {
            if s.text.is_empty() {
                return;
            }
            if let Some(target) = s.link {
                self.links += 1;
                let id = self.links + 10;
                self.rels.s("<Relationship Id=\"rId");
                self.rels.num(id);
                self.rels.s("\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"");
                self.rels.esc(target);
                self.rels.s("\" TargetMode=\"External\"/>");
                self.o.s("<w:hyperlink r:id=\"rId");
                self.o.num(id);
                self.o.s("\">");
                self.run(
                    s.text,
                    Look { bold: s.look.bold || base.bold, italic: s.look.italic || base.italic, code: false },
                    true,
                );
                self.o.s("</w:hyperlink>");
            } else {
                let l = Look {
                    bold: s.look.bold || base.bold,
                    italic: s.look.italic || base.italic,
                    code: s.look.code || base.code,
                };
                self.run(s.text, l, false);
            }
        });
    }

    fn run(&mut self, text: &str, l: Look, link: bool) {
        self.o.s("<w:r>");
        if l.bold || l.italic || l.code || link {
            self.o.s("<w:rPr>");
            if link {
                self.o.s("<w:rStyle w:val=\"Hyperlink\"/>");
            }
            if l.code {
                self.o.s("<w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\"/>");
            }
            if l.bold {
                self.o.s("<w:b/>");
            }
            if l.italic {
                self.o.s("<w:i/>");
            }
            self.o.s("</w:rPr>");
        }
        // Tabs become w:tab, the rest one w:t.
        let mut first = true;
        for part in text.split('\t') {
            if !first {
                self.o.s("<w:tab/>");
            }
            first = false;
            if !part.is_empty() {
                self.o.s("<w:t xml:space=\"preserve\">");
                self.o.esc(part);
                self.o.s("</w:t>");
            }
        }
        self.o.s("</w:r>");
    }

    fn para(&mut self, style: &str, num: Option<(u8, u8)>, lines: &str, quote: bool, base: Look) {
        self.o.s("<w:p>");
        if !style.is_empty() || num.is_some() {
            self.o.s("<w:pPr>");
            if !style.is_empty() {
                self.o.s("<w:pStyle w:val=\"");
                self.o.s(style);
                self.o.s("\"/>");
            }
            if let Some((list, level)) = num {
                self.o.s("<w:numPr><w:ilvl w:val=\"");
                self.o.num(level as usize);
                self.o.s("\"/><w:numId w:val=\"");
                self.o.num(list as usize);
                self.o.s("\"/></w:numPr>");
            }
            self.o.s("</w:pPr>");
        }
        for (k, line) in lines.split('\n').enumerate() {
            if k > 0 {
                self.o.s("<w:r><w:br/></w:r>");
            }
            let line = line.trim_end();
            let line = if quote { line.trim_start_matches('>').trim_start() } else { line };
            self.runs(line, base);
        }
        self.o.s("</w:p>");
    }

    fn table(&mut self, rows: &str) {
        let cols = rows.lines().next().map_or(1, |l| md::cells(l).count()).max(1);
        self.o.s(
            "<w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/><w:tblW w:w=\"0\" w:type=\"auto\"/></w:tblPr><w:tblGrid>",
        );
        for _ in 0..cols {
            self.o.s("<w:gridCol w:w=\"");
            self.o.num(9000 / cols);
            self.o.s("\"/>");
        }
        self.o.s("</w:tblGrid>");
        for (r, line) in rows.lines().enumerate() {
            if md::is_table_rule(line) {
                continue;
            }
            self.o.s("<w:tr>");
            let mut n = 0;
            for cell in md::cells(line) {
                if n == cols {
                    break;
                }
                self.o.s("<w:tc><w:tcPr><w:tcW w:w=\"");
                self.o.num(9000 / cols);
                self.o.s("\" w:type=\"dxa\"/></w:tcPr>");
                self.para("", None, cell, false, Look { bold: r == 0, ..Look::default() });
                self.o.s("</w:tc>");
                n += 1;
            }
            while n < cols {
                self.o.s("<w:tc><w:p/></w:tc>");
                n += 1;
            }
            self.o.s("</w:tr>");
        }
        self.o.s("</w:tbl>");
    }
}

/// Writes Quill's Markdown as a DOCX; returns its length in `out`.
pub fn write(src: &str, scratch: &mut [u8], out: &mut [u8], date: u16, time: u16) -> Result<usize, Error> {
    let (dbuf, rbuf) = scratch.split_at_mut(scratch.len() * 3 / 4);
    let (rbuf, nbuf) = rbuf.split_at_mut(rbuf.len() / 2);
    let mut o = Out::new(dbuf);
    let mut rels = Out::new(rbuf);
    o.s(r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"##);
    o.s("\n<w:document xmlns:w=\"");
    o.s(W);
    o.s("\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><w:body>");
    rels.s(r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"##);
    rels.s("\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering\" Target=\"numbering.xml\"/>");
    {
        let mut d = Doc { o: &mut o, rels: &mut rels, links: 0 };
        let mut hs = [0u8; 8];
        for b in md::blocks(src) {
            match b {
                Block::Heading(l, t) => {
                    hs[..7].copy_from_slice(b"Heading");
                    hs[7] = b'0' + l;
                    let style = core::str::from_utf8(&hs).unwrap_or("Heading1");
                    d.para(style, None, t, false, Look::default());
                }
                Block::Para(t) => d.para("", None, t, false, Look::default()),
                Block::Quote(t) => d.para("Quote", None, t, true, Look::default()),
                Block::Item { numbered, level, text } => {
                    d.para("ListParagraph", Some((if numbered { 2 } else { 1 }, level)), text, false, Look::default())
                }
                Block::Code(t) => {
                    d.o.s("<w:p><w:pPr><w:pStyle w:val=\"SourceCode\"/></w:pPr>");
                    d.run(t, Look { code: true, ..Look::default() }, false);
                    d.o.s("</w:p>");
                }
                Block::Table(rows) => {
                    d.table(rows);
                    // Word wants a paragraph after a table.
                    d.o.s("<w:p/>");
                }
                Block::Rule => d.o.s("<w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"auto\"/></w:pBdr></w:pPr></w:p>"),
            }
        }
    }
    // A4, 2.5 cm margins.
    o.s("<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1418\" w:right=\"1418\" w:bottom=\"1418\" w:left=\"1418\" w:header=\"709\" w:footer=\"709\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>");
    rels.s("</Relationships>");
    let mut num = Out::new(nbuf);
    numbering(&mut num);
    if o.full || rels.full || num.full {
        return Err(Error::TooBig);
    }
    let (dn, rn, nn) = (o.n, rels.n, num.n);
    let (dbuf, rest) = scratch.split_at(scratch.len() * 3 / 4);
    let (rbuf, nbuf) = rest.split_at(rest.len() / 2);
    let mut z = Writer::new(out);
    let parts: [(&str, &[u8]); 7] = [
        ("[Content_Types].xml", CONTENT_TYPES.as_bytes()),
        ("_rels/.rels", RELS.as_bytes()),
        ("docProps/app.xml", APP.as_bytes()),
        ("word/document.xml", &dbuf[..dn]),
        ("word/_rels/document.xml.rels", &rbuf[..rn]),
        ("word/styles.xml", STYLES.as_bytes()),
        ("word/numbering.xml", &nbuf[..nn]),
    ];
    for (name, data) in parts {
        z.add_packed(name, data, date, time).map_err(Error::Zip)?;
    }
    z.finish().map_err(Error::Zip)
}
