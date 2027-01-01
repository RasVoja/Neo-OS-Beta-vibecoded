//! `QUILL` (SR `PERO`), steps 194, 195 and 197, first part: Quill, the
//! writing program, in three modes, with export.
//!
//! - Step 194, plain text and the mode switch: a document's mode comes from
//!   its name (`.txt` text, `.md` Markdown, `.html` HTML); `QUILL NEW
//!   <file>` starts one, `QUILL MODE <file> TEXT|MARKDOWN|HTML` turns it
//!   into another mode (a new file beside it; the old one stays).
//! - Step 195, Markdown: `QUILL VIEW <file.md>` shows it formatted, the
//!   marks gone (headings large and underlined, lists with bullets, bold
//!   and links in words); the window with marks only on the cursor's line
//!   comes with the Neo Kit window (617 to 619).
//! - Step 197, one document, three exports: `QUILL EXPORT <file.md>
//!   HTML|EPUB|PDF [TO <out>]`. HTML is one page in UTF-8; EPUB 3 is a
//!   real e-book (a ZIP with its `mimetype`, container, package and
//!   navigation) for any reader; PDF is A4 with Helvetica, headings bold,
//!   code in Courier, pages numbered.
//!
//! Easy on top: View › *Quill* and `QUILL <file>` show it; power
//! underneath: the modes, `EXPORT … TO`, and the same converter for Neo
//! BASIC later. Nothing leaves the computer.
//!
//! Inspired by: Markdown (John Gruber, 2004), Dreamweaver's split view
//! (1997), YAM's editor (Amiga, 1995), Pandoc (John MacFarlane, 2006),
//! EPUB 3 (IDPF, 2011).

use crate::quillpics::Moment;
use crate::{tr, Shell};
use neo_rt::println;

/// A document has up to 4 MB of text (step 1660); a web page or a mail of
/// it is longer.
const IN_MAX: usize = crate::quillbig::MAX + 4096;
const OUT_MAX: usize = 3 * crate::quillbig::MAX;

/// Memory for one command, given back when it is done.
fn room(bytes: usize) -> Option<Moment> {
    let m = Moment::new(bytes);
    if m.is_none() {
        println!("QUILL: {}", tr("nema dovoljno memorije.", "not enough memory."));
    }
    m
}

/// A growing piece of output in a fixed buffer.
struct Buf<'a> {
    b: &'a mut [u8],
    n: usize,
    full: bool,
}
impl<'a> Buf<'a> {
    fn new(b: &'a mut [u8]) -> Self {
        Buf { b, n: 0, full: false }
    }
    fn push(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }
    fn bytes(&mut self, s: &[u8]) {
        if self.n + s.len() > self.b.len() {
            self.full = true;
            return;
        }
        self.b[self.n..self.n + s.len()].copy_from_slice(s);
        self.n += s.len();
    }
    fn num(&mut self, v: usize) {
        let mut d = [0u8; 20];
        let mut k = d.len();
        let mut v = v;
        loop {
            k -= 1;
            d[k] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.bytes(&d[k..]);
    }
    fn done(&self) -> &[u8] {
        &self.b[..self.n]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Text,
    Markdown,
    Html,
}

fn mode_of(name: &str) -> Mode {
    let lower = |e: &str| name.len() > e.len() && name[name.len() - e.len()..].eq_ignore_ascii_case(e);
    if lower(".md") || lower(".markdown") || crate::office::kind(name).is_some() {
        Mode::Markdown
    } else if lower(".html") || lower(".htm") || lower(".xhtml") {
        Mode::Html
    } else {
        Mode::Text
    }
}

fn mode_word(m: Mode) -> neo_rt::lang::Txt {
    match m {
        Mode::Text => tr("običan tekst", "plain text"),
        Mode::Markdown => tr("Markdown", "Markdown"),
        Mode::Html => tr("HTML", "HTML"),
    }
}

fn escape(out: &mut Buf, t: &str) {
    neo_page::escape(t, &mut |s| out.push(s));
}

/// The marks gone from one line (for text, VIEW and PDF): `**b**` → b,
/// `[t](u)` → t (u).
fn plain(t: &str, out: &mut Buf) {
    let mut rest = t;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("**") {
            rest = r;
        } else if rest.starts_with('`') || rest.starts_with('*') {
            rest = &rest[1..];
        } else if rest.starts_with('[') && rest.contains("](") {
            let m = rest.find("](").unwrap_or(0);
            match rest[m..].find(')') {
                Some(e) => {
                    out.push(&rest[1..m]);
                    out.push(" (");
                    out.push(&rest[m + 2..m + e]);
                    out.push(")");
                    rest = &rest[m + e + 1..];
                }
                None => {
                    out.push("[");
                    rest = &rest[1..];
                }
            }
        } else {
            let c = rest.chars().next().unwrap_or(' ');
            let mut e = [0u8; 4];
            out.push(c.encode_utf8(&mut e));
            rest = &rest[c.len_utf8()..];
        }
    }
}

/// One block of a Markdown document.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading(u8),
    Para,
    Bullet,
    Number,
    Quote,
    Code,
    Rule,
    Blank,
}

fn kind(line: &str, in_code: bool) -> (Kind, &str) {
    let t = line.trim_end();
    if in_code {
        return (Kind::Code, t);
    }
    let s = t.trim_start();
    if s.is_empty() {
        return (Kind::Blank, s);
    }
    for (p, k) in [("### ", 3), ("## ", 2), ("# ", 1)] {
        if let Some(r) = s.strip_prefix(p) {
            return (Kind::Heading(k), r.trim());
        }
    }
    if s == "---" || s == "***" {
        return (Kind::Rule, s);
    }
    if let Some(r) = s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
        return (Kind::Bullet, r);
    }
    if let Some(dot) = s.find(". ") {
        if dot > 0 && dot < 4 && s[..dot].bytes().all(|b| b.is_ascii_digit()) {
            return (Kind::Number, &s[dot + 2..]);
        }
    }
    if let Some(r) = s.strip_prefix("> ") {
        return (Kind::Quote, r);
    }
    (Kind::Para, s)
}

/// The first heading, for the title.
fn title(md: &str) -> &str {
    match crate::quillstyle::title(md) {
        "" => "Quill",
        t => t,
    }
}

const STYLE: &str = "body{font-family:sans-serif;max-width:42em;margin:2em auto;line-height:1.5;padding:0 1em}\
code,pre{font-family:monospace;background:#f2f2f2}pre{padding:.6em}blockquote{border-left:3px solid #0d6f78;margin-left:0;padding-left:1em;color:#444}\
table{border-collapse:collapse}td,th{border:1px solid #aaa;padding:.2em .6em;text-align:left}img{max-width:100%}\
.plain td,.plain th{border:0}.title{font-size:200%;font-weight:bold;text-align:center}.note{background:#fff6d8;border-left:3px solid #e0b84c;padding:.4em 1em}";

/// `pictures`: they stay beside the page (not in an e-book, which has no
/// place for them yet).
fn html_page(md: &str, lang: &str, pictures: bool, out: &mut Buf) {
    out.push("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" lang=\"");
    out.push(lang);
    out.push("\" xml:lang=\"");
    out.push(lang);
    out.push("\">\n<head>\n<meta charset=\"utf-8\" />\n<title>");
    escape(out, title(md));
    out.push("</title>\n<style>");
    out.push(STYLE);
    // The document's own styles (step 1605).
    for (st, css) in
        neo_page::rich::STYLES.iter().zip(["body", ".title", "h1", "h2", "h3", "blockquote", ".note", "pre"])
    {
        let mut key = crate::Txt::new();
        key.push("style.");
        key.push(st.key());
        if let Some(a) = neo_page::rich::setting(md, key.as_str()).and_then(neo_page::rich::Attrs::parse) {
            out.push(css);
            out.push("{");
            a.css(&mut |s| out.push(s));
            out.push("}");
        }
    }
    out.push("</style>\n</head>\n<body>\n");
    // Step 1433: by the same page the window shows.
    neo_page::to_html(md, pictures, &mut |s| out.push(s));
    out.push("</body>\n</html>\n");
}

/// The lines of the document as text, each with its style (0 body, 1 big
/// heading, 2 heading, 3 code), wrapped at `width` letters.
fn text_lines(md: &str, width: usize, mut f: impl FnMut(u8, &str)) {
    let mut code = false;
    let mut n = 0;
    for line in md[neo_page::rich::front(md).1..].lines() {
        if line.trim_start().starts_with("```") {
            code = !code;
            continue;
        }
        let mut own = [0u8; 2048];
        let mut words = Buf::new(&mut own);
        let line = if code {
            line
        } else if neo_page::rich::is_attrs(line) {
            continue;
        } else {
            neo_page::rich::words_only(line, &mut |s| words.push(s));
            if words.full {
                line
            } else {
                let n = words.n;
                core::str::from_utf8(&own[..n]).unwrap_or(line)
            }
        };
        let (k, text) = kind(line, code);
        let mut tmp = [0u8; 1024];
        let mut b = Buf::new(&mut tmp);
        let (style, lead) = match k {
            Kind::Heading(1) => (1, ""),
            Kind::Heading(_) => (2, ""),
            Kind::Bullet => (0, "  • "),
            Kind::Number => {
                n += 1;
                (0, "  ")
            }
            Kind::Quote => (0, "  | "),
            Kind::Code => (3, "    "),
            Kind::Rule => (0, ""),
            _ => (0, ""),
        };
        if k != Kind::Number {
            if k != Kind::Blank {
                n = if matches!(k, Kind::Para | Kind::Heading(_)) { 0 } else { n };
            }
        }
        b.push(lead);
        if k == Kind::Number {
            b.num(n);
            b.push(". ");
        }
        if k == Kind::Rule {
            b.push("————————————————————");
        } else if k == Kind::Code {
            b.push(text);
        } else {
            plain(text, &mut b);
        }
        let all = core::str::from_utf8(b.done()).unwrap_or("");
        // Wrap on spaces.
        let mut rest = all;
        loop {
            if rest.chars().count() <= width {
                f(style, rest);
                break;
            }
            let cut = rest
                .char_indices()
                .take(width)
                .filter(|(_, c)| *c == ' ')
                .last()
                .map_or_else(|| rest.char_indices().nth(width).map_or(rest.len(), |(i, _)| i), |(i, _)| i);
            f(style, &rest[..cut]);
            rest = rest[cut..].trim_start();
            if rest.is_empty() {
                break;
            }
        }
    }
}

/// A letter in the PDF's WinAnsi: Serbian Latin š and ž are there; č, ć
/// and đ become c, c and dj; Cyrillic is written in Latin.
fn win_ansi(c: char, out: &mut Buf) {
    let s: &str = match c {
        'š' => return out.bytes(&[0x9A]),
        'Š' => return out.bytes(&[0x8A]),
        'ž' => return out.bytes(&[0x9E]),
        'Ž' => return out.bytes(&[0x8E]),
        '•' => return out.bytes(&[0x95]),
        '—' => return out.bytes(&[0x97]),
        'č' | 'ć' => "c",
        'Č' | 'Ć' => "C",
        'đ' => "dj",
        'Đ' => "Dj",
        '(' => "\\(",
        ')' => "\\)",
        '\\' => "\\\\",
        c if (c as u32) < 0x7F && (c as u32) >= 0x20 => {
            let mut e = [0u8; 4];
            return out.push(c.encode_utf8(&mut e));
        }
        c => {
            // Cyrillic, letter for letter (а..ш and the Serbian ones).
            const CYR: [(char, &str); 30] = [
                ('а', "a"),
                ('б', "b"),
                ('в', "v"),
                ('г', "g"),
                ('д', "d"),
                ('ђ', "dj"),
                ('е', "e"),
                ('ж', "\u{17e}"),
                ('з', "z"),
                ('и', "i"),
                ('ј', "j"),
                ('к', "k"),
                ('л', "l"),
                ('љ', "lj"),
                ('м', "m"),
                ('н', "n"),
                ('њ', "nj"),
                ('о', "o"),
                ('п', "p"),
                ('р', "r"),
                ('с', "s"),
                ('т', "t"),
                ('ћ', "c"),
                ('у', "u"),
                ('ф', "f"),
                ('х', "h"),
                ('ц', "c"),
                ('ч', "c"),
                ('џ', "dz"),
                ('ш', "\u{161}"),
            ];
            let low = c.to_lowercase().next().unwrap_or(c);
            match CYR.iter().find(|(k, _)| *k == low) {
                Some((_, l)) => {
                    for (i, ch) in l.chars().enumerate() {
                        let ch = if i == 0 && low != c { ch.to_uppercase().next().unwrap_or(ch) } else { ch };
                        win_ansi(ch, out);
                    }
                    return;
                }
                None => "?",
            }
        }
    };
    out.push(s);
}

/// The document as an A4 PDF: Helvetica, headings in Helvetica-Bold, code
/// in Courier, page numbers at the bottom.
fn pdf(md: &str, out: &mut Buf) -> usize {
    // Objects 1 catalog, 2 pages, 3 to 5 fonts, then per page a page and
    // its contents. Offsets for the cross-reference table.
    let mut offs = [0u32; 2816];
    let mut pages = 0usize;
    out.push("%PDF-1.4\n%\u{e2}\u{e3}\n");
    let mut page = [0u8; 24 * 1024];
    let mut pb = Buf::new(&mut page);
    let mut y = 0i32;
    let mut started = false;
    let mut obj = 6usize;
    let finish_page = |out: &mut Buf, pb: &mut Buf, pages: &mut usize, obj: &mut usize, offs: &mut [u32; 2816]| {
        if *obj + 2 >= offs.len() {
            return;
        }
        // Page number.
        pb.push("BT /F1 9 Tf 290 30 Td (");
        pb.num(*pages + 1);
        pb.push(") Tj ET\n");
        let (pobj, cobj) = (*obj, *obj + 1);
        offs[pobj] = out.n as u32;
        out.num(pobj);
        out.push(" 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> >> /Contents ");
        out.num(cobj);
        out.push(" 0 R >>\nendobj\n");
        offs[cobj] = out.n as u32;
        out.num(cobj);
        out.push(" 0 obj\n<< /Length ");
        out.num(pb.n);
        out.push(" >>\nstream\n");
        out.bytes(pb.done());
        out.push("\nendstream\nendobj\n");
        *pages += 1;
        *obj += 2;
        pb.n = 0;
    };
    text_lines(md, 86, |style, line| {
        let (font, size, lead) = match style {
            1 => ("/F2", 18, 28),
            2 => ("/F2", 14, 22),
            3 => ("/F3", 10, 14),
            _ => ("/F1", 11, 15),
        };
        if !started || y - lead < 56 {
            if started {
                finish_page(out, &mut pb, &mut pages, &mut obj, &mut offs);
            }
            started = true;
            y = 842 - 56;
        }
        y -= lead;
        pb.push("BT ");
        pb.push(font);
        pb.push(" ");
        pb.num(size);
        pb.push(" Tf 56 ");
        pb.num(y as usize);
        pb.push(" Td (");
        for c in line.chars() {
            win_ansi(c, &mut pb);
        }
        pb.push(") Tj ET\n");
    });
    if !started || pb.n > 0 {
        finish_page(out, &mut pb, &mut pages, &mut obj, &mut offs);
    }
    offs[1] = out.n as u32;
    out.push("1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    offs[2] = out.n as u32;
    out.push("2 0 obj\n<< /Type /Pages /Count ");
    out.num(pages);
    out.push(" /Kids [");
    for k in 0..pages {
        out.num(6 + 2 * k);
        out.push(" 0 R ");
    }
    out.push("] >>\nendobj\n");
    for (i, f) in ["Helvetica", "Helvetica-Bold", "Courier"].iter().enumerate() {
        offs[3 + i] = out.n as u32;
        out.num(3 + i);
        out.push(" 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /");
        out.push(f);
        out.push(" /Encoding /WinAnsiEncoding >>\nendobj\n");
    }
    let xref = out.n;
    out.push("xref\n0 ");
    out.num(obj);
    out.push("\n0000000000 65535 f \n");
    for o in &offs[1..obj] {
        let mut d = [b'0'; 10];
        let mut v = *o;
        for k in (0..10).rev() {
            d[k] = b'0' + (v % 10) as u8;
            v /= 10;
        }
        out.bytes(&d);
        out.push(" 00000 n \n");
    }
    out.push("trailer\n<< /Size ");
    out.num(obj);
    out.push(" /Root 1 0 R >>\nstartxref\n");
    out.num(xref);
    out.push("\n%%EOF\n");
    pages
}

/// The document as an EPUB 3 book.
fn epub(md: &str, lang: &str, zip: &mut [u8], scratch: &mut [u8]) -> Option<usize> {
    let (date, time) = neo_zip::dos_time(neo_rt::clock());
    let mut w = neo_zip::Writer::new(zip);
    // The mimetype first and stored, as EPUB asks.
    w.add("mimetype", b"application/epub+zip", date, time).ok()?;
    w.add(
        "META-INF/container.xml",
        b"<?xml version=\"1.0\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n<rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles>\n</container>\n",
        date,
        time,
    )
    .ok()?;
    let mut b = Buf::new(scratch);
    b.push("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\">\n<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n<dc:identifier id=\"id\">urn:neo:quill:");
    b.num(neo_rt::clock() as usize);
    b.push("</dc:identifier>\n<dc:title>");
    escape(&mut b, title(md));
    b.push("</dc:title>\n<dc:language>");
    b.push(lang);
    b.push("</dc:language>\n<meta property=\"dcterms:modified\">2026-01-01T00:00:00Z</meta>\n</metadata>\n<manifest>\n<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n<item id=\"text\" href=\"text.xhtml\" media-type=\"application/xhtml+xml\"/>\n</manifest>\n<spine><itemref idref=\"text\"/></spine>\n</package>\n");
    if b.full {
        return None;
    }
    let n = b.n;
    w.add_packed("OEBPS/content.opf", &scratch[..n], date, time).ok()?;
    let mut b = Buf::new(scratch);
    b.push("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\n<head><title>");
    escape(&mut b, title(md));
    b.push("</title></head>\n<body><nav epub:type=\"toc\"><ol><li><a href=\"text.xhtml\">");
    escape(&mut b, title(md));
    b.push("</a></li></ol></nav></body>\n</html>\n");
    let n = b.n;
    w.add_packed("OEBPS/nav.xhtml", &scratch[..n], date, time).ok()?;
    let mut b = Buf::new(scratch);
    html_page(md, lang, false, &mut b);
    if b.full {
        return None;
    }
    let n = b.n;
    w.add_packed("OEBPS/text.xhtml", &scratch[..n], date, time).ok()?;
    w.finish().ok()
}

/// `name` with its extension changed to `ext` (".html").
fn renamed(name: &str, ext: &str, out: &mut [u8; 128]) -> usize {
    let base =
        name.rfind('.').filter(|&d| !name[d..].contains('/') && !name[d..].contains(':')).map_or(name, |d| &name[..d]);
    let mut b = Buf::new(out);
    b.push(base);
    b.push(ext);
    b.n
}

fn doc_lang() -> &'static str {
    if crate::dos_lang() >= 2 {
        "sr"
    } else {
        "en"
    }
}

pub fn command(shell: &mut Shell, arg: &str) {
    // A name with spaces stands in quotes: "USB0:My letter.docx".
    let mut w = crate::quillcmd::Words(arg);
    let first = w.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    if first.is_empty() {
        println!(
            "{}",
            tr(
                "Pero (QUILL): piši u tri režima, otvori i sačuvaj DOCX i ODT, izvezi u HTML, EPUB i PDF.",
                "Quill (QUILL): write in three modes, open and save DOCX and ODT, export to HTML, EPUB and PDF."
            )
        );
        println!(
            "  QUILL NEW <{}>           {}",
            tr("fajl", "file").as_str(),
            tr("nov dokument (.txt, .md, .html, .docx, .odt)", "a new document (.txt, .md, .html, .docx, .odt)")
                .as_str()
        );
        println!(
            "  QUILL OPEN <{}>          {}",
            tr("fajl", "file").as_str(),
            tr(
                "piši u prozoru; u Markdown-u oznake samo u redu sa kursorom",
                "write in a window; in Markdown the marks show only on the cursor's line"
            )
            .as_str()
        );
        println!(
            "  QUILL VIEW <{}>          {}",
            tr("fajl", "file").as_str(),
            tr("Markdown prikazan, bez oznaka", "Markdown shown, without the marks").as_str()
        );
        println!(
            "  QUILL MODE <{}> TEXT|MARKDOWN|HTML   {}",
            tr("fajl", "file").as_str(),
            tr("u drugi režim", "into another mode").as_str()
        );
        println!(
            "  QUILL EXPORT <{}> HTML|EPUB|PDF|DOCX|ODT [TO <{}>]",
            tr("fajl", "file").as_str(),
            tr("izlaz", "out").as_str()
        );
        println!(
            "  QUILL FONT|STYLE|PAGE|TABLE|COUNT|PRINT <{}> …, QUILL FONTS, TEMPLATES   {}",
            tr("fajl", "file").as_str(),
            tr("stranica kao u Word-u", "the page, as in a word processor").as_str()
        );
        println!(
            "  QUILL LETTER <{}>        {}",
            tr("fajl.md", "file.md").as_str(),
            tr("službeni dopis sa današnjim datumom", "an official letter with today's date").as_str()
        );
        println!(
            "  QUILL MAIL <{}> TO <{}> [SUBJECT <{}>]   {}",
            tr("fajl", "file").as_str(),
            tr("adresa", "address").as_str(),
            tr("naslov", "subject").as_str(),
            tr(".eml za poštu", "an .eml for mail").as_str()
        );
        println!(
            "  QUILL WRITE [NEW] <{}>   {}",
            tr("tekst", "text").as_str(),
            tr(
                "piši bez čuvanja: DH0:Documents/, ime iz prvog reda (TITLE, LAST)",
                "write without saving: DH0:Documents/, named from the first line (TITLE, LAST)"
            )
            .as_str()
        );
        println!(
            "  QUILL MAP <{}> \"<{}>\"   {}",
            tr("fajl", "file").as_str(),
            tr("mesto", "place").as_str(),
            tr("link za mapu na kraju", "a map link at the end").as_str()
        );
        return;
    }
    // Step 1232: write without saving.
    let rest = arg.trim_start().split_once(char::is_whitespace).map_or("", |x| x.1);
    if is("write", "pisi") || first.eq_ignore_ascii_case("piši") {
        // Step 1665: the writing mode.
        let (word, more) = rest.trim().split_once(' ').unwrap_or((rest.trim(), ""));
        if word.eq_ignore_ascii_case("mode") || word.eq_ignore_ascii_case("rezim") || matches!(rest.trim(), "0" | "1") {
            if let Some(file) = crate::quillwrite::dos(if more.is_empty() && word.len() == 1 { word } else { more }) {
                crate::quillwin::open(shell, file, None);
            }
            return;
        }
        crate::quillnow::write(shell, rest);
        return;
    }
    // Steps 1602 to 1611: fonts, styles, the page, tables, print.
    if crate::quillcmd::command(shell, first, rest) {
        return;
    }
    if is("title", "naslov") {
        crate::quillnow::title(shell, rest);
        return;
    }
    if is("last", "poslednji") {
        crate::quillnow::show_last(shell);
        return;
    }
    if is("new", "nov") {
        let Some(file) = w.next() else {
            println!("QUILL NEW <file.txt|file.md|file.html|file.docx|file.odt>");
            return;
        };
        let text: &str = match mode_of(file) {
            Mode::Markdown => "# Naslov · Title\n\nPrvi pasus. **Podebljano**, *iskošeno*, [link](https://example.org).\n\n- jedan · one\n- dva · two\n",
            Mode::Html => "<!DOCTYPE html>\n<html lang=\"sr\"><head><meta charset=\"utf-8\"><title>Naslov</title></head>\n<body><h1>Naslov · Title</h1><p>Prvi pasus.</p></body></html>\n",
            Mode::Text => "Naslov · Title\n\nPrvi pasus.\n",
        };
        let ok = if crate::office::kind(file).is_some() {
            crate::office::write_md(shell, file, text.as_bytes())
        } else {
            shell.put(file, text.as_bytes())
        };
        if ok {
            println!("{} {} ({})", tr("Nov dokument:", "New document:"), file, mode_word(mode_of(file)).as_str());
        }
        return;
    }
    if is("open", "otvori") || is("edit", "uredi") {
        // Without quotes: when the whole line is a file, it is that one
        // (a stick is full of names with spaces, S-188).
        let whole = w.0.trim();
        if whole.contains(' ') && !whole.starts_with('"') && shell.open(whole).map(neo_rt::close).is_some() {
            crate::quillwin::open(shell, whole, None);
            return;
        }
        match w.next() {
            Some(f) => {
                // Steps 1433 and 1601: which view, else as MENU SET
                // QUILLVIEW says.
                let v = w.next().unwrap_or("");
                let is = |l: &[&str]| l.iter().any(|x| v.eq_ignore_ascii_case(x));
                use crate::quillwin::Show;
                let show = if is(&["page", "stranica", "wysiwyg", "printed", "stampano"]) {
                    Some(Show::Page)
                } else if is(&["draft", "nacrt"]) {
                    Some(Show::Draft)
                } else if is(&["marks", "oznake"]) {
                    Some(Show::Marks)
                } else {
                    None
                };
                crate::quillwin::open(shell, f, show)
            }
            // Alone: the file requester.
            None => crate::quillwin::open(shell, "", None),
        }
        return;
    }
    if is("letter", "dopis") {
        // Step 760: the *Official letter* template, Serbian or English by
        // the language, with today's date filled in.
        let Some(file) = w.next() else {
            println!("QUILL LETTER <file.md>");
            return;
        };
        let (y, m, d, _, _, _) = crate::from_unix(neo_rt::clock());
        let mut date = [0u8; 16];
        let mut b = Buf::new(&mut date);
        b.num(d as usize);
        b.push(".");
        b.num(m as usize);
        b.push(".");
        b.num(y as usize);
        b.push(".");
        let dn = b.n;
        let date = core::str::from_utf8(&date[..dn]).unwrap_or("");
        let Some(mut out) = room(16 << 10) else { return };
        let mut t = Buf::new(&mut out);
        if doc_lang() == "sr" {
            for l in [
                "**Ime i prezime**  \nUlica i broj  \nPoštanski broj i mesto  \nTelefon, mejl\n\n",
                "**Primalac**  \nNaziv ustanove  \nUlica i broj  \nMesto\n\n",
                "U Beogradu, ",
                date,
                "\n\n**Predmet:** kratko, o čemu je reč\n\nPoštovani,\n\n",
                "Prvi pasus: ko ste i zašto pišete.\n\nDrugi pasus: šta tražite ili javljate, sa brojevima i datumima.\n\n",
                "Treći pasus: šta očekujete i do kada.\n\nS poštovanjem,\n\n\n____________________\nIme i prezime\n\n",
                "Prilozi: 1. …\n",
            ] {
                t.push(l);
            }
        } else {
            for l in [
                "**Your name**  \nStreet and number  \nPost code and town  \nPhone, mail\n\n",
                "**To**  \nOrganisation  \nStreet and number  \nTown\n\n",
                date,
                "\n\n**Subject:** what it is about, in a few words\n\nDear Sir or Madam,\n\n",
                "First paragraph: who you are and why you write.\n\nSecond paragraph: what you ask or report, with numbers and dates.\n\n",
                "Third paragraph: what you expect and by when.\n\nYours faithfully,\n\n\n____________________\nYour name\n\n",
                "Enclosures: 1. …\n",
            ] {
                t.push(l);
            }
        }
        let n = t.n;
        let ok = if crate::office::kind(file).is_some() {
            crate::office::write_md(shell, file, &out[..n])
        } else {
            shell.put(file, &out[..n])
        };
        if ok {
            println!(
                "{} {} ({})",
                tr("Službeni dopis:", "Official letter:"),
                file,
                tr("QUILL EXPORT … PDF ga pravi za štampu", "QUILL EXPORT … PDF makes it ready to print").as_str()
            );
        }
        return;
    }
    let Some(file) = w.next() else {
        println!("QUILL {} <file>", first);
        return;
    };
    let long = if crate::office::known(shell, file).is_some() {
        IN_MAX
    } else {
        let n = shell.open(file).map_or(0, |h| crate::close_after(h, neo_rt::file_size(h).unwrap_or(0)));
        if n > crate::quillbig::MAX as u64 {
            crate::office::too_big();
            println!("{}: {}", file, crate::office::why_not().as_str());
            return;
        }
        n as usize + 4096
    };
    let Some(mut inbuf) = room(long) else { return };
    let inbuf = &mut inbuf[..];
    // Step 766: DOCX and ODT are read as Markdown first.
    let n = if crate::office::known(shell, file).is_some() {
        let Some(n) = crate::office::read_md(shell, file, inbuf) else { return };
        n
    } else {
        let Some(n) = shell.read_all(file, inbuf) else {
            crate::no_file(file);
            return;
        };
        n
    };
    let text = core::str::from_utf8(&inbuf[..n]).unwrap_or("");
    // What is made of the text, and a second piece for the ways that need
    // two.
    let most = (3 * n + (256 << 10)).min(OUT_MAX);
    let (Some(mut out), Some(mut zip)) = (room(most), room(most)) else { return };
    let (out, zip) = (&mut out[..], &mut zip[..]);
    if is("printed", "odstampano") {
        // Step 1433: what the printed page has.
        let kind = if mode_of(file) == Mode::Html { neo_page::Kind::Html } else { neo_page::Kind::Md };
        crate::quillpage::describe(file, text, kind);
        return;
    }
    if is("view", "prikazi") || is("show", "pokazi") {
        println!("{} {} ({})", tr("Pero:", "Quill:"), file, mode_word(mode_of(file)).as_str());
        let md;
        let shown = if mode_of(file) == Mode::Html {
            md = html_to_text(text, out);
            md
        } else {
            text
        };
        text_lines(shown, 76, |style, line| {
            println!("{}", line);
            if style == 1 || style == 2 {
                let n = line.chars().count();
                let mark = if style == 1 { "=" } else { "-" };
                let mut u = neo_rt::lang::Txt::new();
                for _ in 0..n.min(76) {
                    u.push(mark);
                }
                println!("{}", u.as_str());
            }
        });
        return;
    }
    if is("mode", "rezim") {
        let to = w.next().unwrap_or("");
        let (mode, ext) = match to.to_ascii_lowercase_first() {
            b't' => (Mode::Text, ".txt"),
            b'm' => (Mode::Markdown, ".md"),
            b'h' => (Mode::Html, ".html"),
            _ => {
                println!("QUILL MODE <file> TEXT|MARKDOWN|HTML");
                return;
            }
        };
        let from = mode_of(file);
        let mut b = Buf::new(out);
        match (from, mode) {
            (Mode::Markdown, Mode::Html) => html_page(text, doc_lang(), true, &mut b),
            (Mode::Markdown, Mode::Text) => text_lines(text, 76, |_, l| {
                b.push(l);
                b.push("\n");
            }),
            (Mode::Html, _) => {
                let mut tmp = [0u8; 8];
                let _ = &mut tmp;
                let t = html_to_text(text, zip);
                if mode == Mode::Markdown {
                    b.push("# ");
                }
                b.push(t);
            }
            (Mode::Text, Mode::Html) => {
                // Plain text: each paragraph a <p>, nothing else.
                let mut md = Buf::new(zip);
                for l in text.lines() {
                    escape(&mut md, l);
                    md.push("\n");
                }
                let m = md.n;
                let esc = core::str::from_utf8(&zip[..m]).unwrap_or("");
                html_page(esc, doc_lang(), true, &mut b);
            }
            _ => b.push(text),
        }
        let m = b.n;
        let mut name = [0u8; 128];
        let k = renamed(file, ext, &mut name);
        let name = core::str::from_utf8(&name[..k]).unwrap_or("out.txt");
        if shell.put(name, &out[..m]) {
            println!(
                "{} {} → {} ({})",
                tr("Pero, nov režim:", "Quill, new mode:"),
                file,
                name,
                mode_word(mode).as_str()
            );
        }
        return;
    }
    if is("mail", "posta") {
        // Step 200: the document as a mail file (.eml) with a plain text
        // part and an HTML part, for any mail program or a later Letter.
        let mut to = "";
        let mut subject = neo_rt::lang::Txt::new();
        let mut in_subject = false;
        for x in w.by_ref() {
            if x.eq_ignore_ascii_case("to") || x.eq_ignore_ascii_case("za") {
                in_subject = false;
            } else if x.eq_ignore_ascii_case("subject") || x.eq_ignore_ascii_case("naslov") {
                in_subject = true;
            } else if in_subject {
                if !subject.as_str().is_empty() {
                    subject.push(" ");
                }
                subject.push(x);
            } else if to.is_empty() {
                to = x;
            }
        }
        if subject.as_str().is_empty() {
            subject.push(file);
        }
        // An HTML document is its own HTML part and its words the plain
        // part; any other is the plain part and its page the HTML part.
        let (md, html): (&str, &[u8]) = if mode_of(file) == Mode::Html {
            (html_to_text(text, zip), text.as_bytes())
        } else {
            let mut h = Buf::new(zip);
            html_page(text, doc_lang(), false, &mut h);
            let hn = h.n;
            (text, &zip[..hn])
        };
        let mut b = Buf::new(out);
        b.push("From: \r\nTo: ");
        b.push(to);
        b.push("\r\nSubject: ");
        b.push(subject.as_str());
        b.push("\r\nMIME-Version: 1.0\r\nX-Mailer: Neo Quill\r\n");
        b.push("Content-Type: multipart/alternative; boundary=\"neo-quill\"\r\n\r\n");
        b.push("--neo-quill\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\n");
        for l in md[neo_page::rich::front(md).1..].lines().filter(|l| !neo_page::rich::is_attrs(l)) {
            neo_page::rich::words_only(l, &mut |s| b.push(s));
            b.push("\r\n");
        }
        b.push("\r\n--neo-quill\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\n");
        b.bytes(html);
        b.push("\r\n--neo-quill--\r\n");
        if b.full {
            println!("QUILL: {}", tr("dokument je prevelik za poštu.", "the document is too large for mail.").as_str());
            return;
        }
        let bytes = b.n;
        let mut name = [0u8; 128];
        let k = renamed(file, ".eml", &mut name);
        let name = core::str::from_utf8(&name[..k]).unwrap_or("out.eml");
        if shell.put(name, &out[..bytes]) {
            println!(
                "{} {} → {} ({} {})",
                tr("Pero, za poštu:", "Quill, for mail:"),
                file,
                name,
                if to.is_empty() { "-" } else { to },
                tr("otvori ga u programu za poštu i pošalji", "open it in a mail program and send").as_str()
            );
        }
        return;
    }
    if is("export", "izvoz") || is("izvezi", "save") {
        let kindw = w.next().unwrap_or("");
        let target = match (w.next(), w.next()) {
            (Some(t), Some(o)) if t.eq_ignore_ascii_case("to") || t.eq_ignore_ascii_case("u") => Some(o),
            _ => None,
        };
        let mut words;
        let md = if mode_of(file) == Mode::Html {
            let Some(m) = room(most) else { return };
            words = m;
            html_to_text(text, &mut words)
        } else {
            text
        };
        let (ext, bytes, what): (&str, usize, &str) = match kindw.to_ascii_lowercase_first() {
            b'h' => {
                let mut b = Buf::new(out);
                html_page(md, doc_lang(), true, &mut b);
                (".html", b.n, "HTML")
            }
            b'p' => {
                // Step 1602: as the page view, with the fonts in it.
                let name = target.map_or_else(
                    || crate::quillcmd::renamed(file, ".pdf"),
                    |t| {
                        let mut n = crate::Txt::new();
                        n.push(t);
                        n
                    },
                );
                if let Some((pages, bytes)) = crate::quillcmd::pdf(shell, file, name.as_str()) {
                    println!(
                        "{} {} → {} (PDF, {} {}, {} {})",
                        tr("Pero, izvoz:", "Quill, export:"),
                        file,
                        name.as_str(),
                        pages,
                        tr("strana", "pages").as_str(),
                        bytes,
                        tr("bajtova", "bytes").as_str()
                    );
                    let mut note = neo_rt::lang::Txt::new();
                    note.push(tr("Pero: izvezeno ", "Quill: exported ").as_str());
                    note.push(name.as_str());
                    let _ = neo_rt::notify(note.as_str(), 0);
                    return;
                }
                // Without the fonts: the plain one of step 197.
                let mut b = Buf::new(out);
                let pages = pdf(md, &mut b);
                let _ = pages;
                (".pdf", b.n, "PDF")
            }
            b'd' | b'o' | b'r' => {
                // Step 766: Word's DOCX or LibreOffice's ODT, written by
                // neo-office.library.
                let ext = match kindw.to_ascii_lowercase_first() {
                    b'd' => ".docx",
                    b'r' => ".rtf",
                    _ => ".odt",
                };
                let mut name = [0u8; 128];
                let name = match target {
                    Some(t) => t,
                    None => {
                        let k = renamed(file, ext, &mut name);
                        core::str::from_utf8(&name[..k]).unwrap_or("out")
                    }
                };
                let name = if crate::office::kind(name).is_none() {
                    match ext {
                        ".docx" => "out.docx",
                        ".rtf" => "out.rtf",
                        _ => "out.odt",
                    }
                } else {
                    name
                };
                if crate::office::write_from(shell, name, md.as_bytes(), crate::quillcmd::folder(file)) {
                    println!("{} {} → {} ({})", tr("Pero, izvoz:", "Quill, export:"), file, name, &ext[1..]);
                    let mut note = neo_rt::lang::Txt::new();
                    note.push(tr("Pero: izvezeno ", "Quill: exported ").as_str());
                    note.push(name);
                    let _ = neo_rt::notify(note.as_str(), 0);
                }
                return;
            }
            b'e' => {
                // The pages are made in OUT, the book in ZIP; copy back.
                let Some(z) = epub(md, doc_lang(), zip, out) else {
                    println!("QUILL: {}", tr("knjiga je prevelika.", "the book is too large."));
                    return;
                };
                out[..z].copy_from_slice(&zip[..z]);
                (".epub", z, "EPUB")
            }
            _ => {
                println!("QUILL EXPORT <file> HTML|EPUB|PDF|DOCX|ODT [TO <out>]");
                return;
            }
        };
        let mut name = [0u8; 128];
        let name = match target {
            Some(t) => t,
            None => {
                let k = renamed(file, ext, &mut name);
                core::str::from_utf8(&name[..k]).unwrap_or("out")
            }
        };
        if shell.put(name, &out[..bytes]) {
            println!(
                "{} {} → {} ({}, {} {})",
                tr("Pero, izvoz:", "Quill, export:"),
                file,
                name,
                what,
                bytes,
                tr("bajtova", "bytes").as_str()
            );
            let mut note = neo_rt::lang::Txt::new();
            note.push(tr("Pero: izvezeno ", "Quill: exported ").as_str());
            note.push(name);
            let _ = neo_rt::notify(note.as_str(), 0);
        }
        return;
    }
    println!("QUILL [NEW|LETTER|FONT|STYLE|PAGE|TABLE|COUNT|STATS|PRINT|VIEW|PRINTED|MODE|EXPORT|MAIL|SHOW|NAV|BRUSH|DO] <file> …");
}

/// The words of an HTML page, without its tags (for VIEW and MODE).
fn html_to_text<'a>(html: &str, buf: &'a mut [u8]) -> &'a str {
    let mut b = Buf::new(buf);
    let mut in_tag = false;
    let mut skip = false;
    let mut tag = [0u8; 8];
    let mut tn = 0;
    let mut chars = html.chars().peekable();
    while let Some(c) = chars.next() {
        if in_tag {
            if c == '>' {
                in_tag = false;
                let t = &tag[..tn];
                if t.eq_ignore_ascii_case(b"style")
                    || t.eq_ignore_ascii_case(b"script")
                    || t.eq_ignore_ascii_case(b"title")
                {
                    skip = true;
                } else if t.eq_ignore_ascii_case(b"/style")
                    || t.eq_ignore_ascii_case(b"/script")
                    || t.eq_ignore_ascii_case(b"/title")
                {
                    skip = false;
                } else if matches!(
                    t,
                    b"p" | b"/p" | b"br" | b"br/" | b"/h1" | b"/h2" | b"/h3" | b"/li" | b"li" | b"h1" | b"h2" | b"h3"
                ) {
                    b.push("\n");
                    if t == b"h1" {
                        b.push("# ");
                    } else if t == b"h2" || t == b"h3" {
                        b.push("## ");
                    } else if t == b"li" {
                        b.push("- ");
                    }
                }
            } else if tn < tag.len() && c != ' ' && !(tn > 0 && tag[0] != b'/' && c == '/') {
                if c.is_ascii() && !(tn > 0 && tag[..tn].contains(&b' ')) {
                    tag[tn] = c.to_ascii_lowercase() as u8;
                    tn += 1;
                }
            } else if c == ' ' {
                tn = tn.min(tag.len());
                // Attributes follow: the tag's name is whole.
                while chars.peek().is_some_and(|&n| n != '>') {
                    chars.next();
                }
            }
            continue;
        }
        if c == '<' {
            in_tag = true;
            tn = 0;
            continue;
        }
        if skip {
            continue;
        }
        if c == '&' {
            let mut ent = [0u8; 8];
            let mut k = 0;
            while let Some(&n) = chars.peek() {
                chars.next();
                if n == ';' || k == ent.len() {
                    break;
                }
                ent[k] = n as u8;
                k += 1;
            }
            b.push(match &ent[..k] {
                b"amp" => "&",
                b"lt" => "<",
                b"gt" => ">",
                b"quot" => "\"",
                b"nbsp" => " ",
                _ => "?",
            });
            continue;
        }
        let mut e = [0u8; 4];
        b.push(c.encode_utf8(&mut e));
    }
    let n = b.n;
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

trait FirstLower {
    fn to_ascii_lowercase_first(&self) -> u8;
}
impl FirstLower for str {
    fn to_ascii_lowercase_first(&self) -> u8 {
        self.bytes().next().unwrap_or(b' ').to_ascii_lowercase()
    }
}

/// A new document from template `k` in `folder`, named after it; its name
/// (step 1611).
pub fn from_template(shell: &mut Shell, k: usize, folder: &str) -> Option<crate::Txt> {
    let mut out = room(64 << 10)?;
    let n = crate::quilltemplates::write(k, &mut out);
    let t = &crate::quilltemplates::ALL[k];
    let word = t.word[(crate::dos_lang() < 2) as usize];
    for i in 1..100 {
        let mut name = crate::Txt::new();
        name.push(if folder.is_empty() { "DH0:" } else { folder });
        name.push(word);
        if i > 1 {
            let _ = core::fmt::Write::write_fmt(&mut name, format_args!("-{}", i));
        }
        name.push(".odt");
        if let Some(h) = shell.open(name.as_str()) {
            crate::close_after(h, ());
            continue;
        }
        return crate::office::write_md(shell, name.as_str(), &out[..n]).then_some(name);
    }
    None
}
