extern crate std;
use super::*;
use std::string::String;
use std::vec;

pub const MD: &str = "# Pismo iz Nea\n\nDraga Dijana, ovo je **debelo**, ovo *kurziv* i `kod`.\nNovi red u istom pasusu.\n\n## Spisak\n\n- jabuke\n- kruške\n  - viljamovke\n1. prvo\n2. drugo\n\n> Citat iz knjige\n\nLink: [Neo](https://example.org/neo?a=1&b=2)\n\n| Ime | Grad |\n|---|---|\n| Vojin | Beograd |\n| Ана | Ниш |\n\n```\nDIR DH0:\n```\n\nĆirilica: Ђурђевдан, čćžšđ.\n";

pub const EXPECT: &str = "# Pismo iz Nea\n\nDraga Dijana, ovo je **debelo**, ovo *kurziv* i `kod`. Novi red u istom pasusu.\n\n## Spisak\n\n- jabuke\n- kruške\n  - viljamovke\n\n1. prvo\n2. drugo\n\n> Citat iz knjige\n\nLink: [Neo](https://example.org/neo?a=1&b=2)\n\n| Ime | Grad |\n|---|---|\n| Vojin | Beograd |\n| Ана | Ниш |\n\n```\nDIR DH0:\n```\n\nĆirilica: Ђурђевдан, čćžšđ.\n";

fn round(kind: Kind, md: &str) -> (String, usize) {
    let mut scratch = vec![0u8; 1 << 20];
    let mut file = vec![0u8; 1 << 20];
    let n = from_markdown(kind, md, &mut scratch, &mut file, 0x5B9E, 0x6000).unwrap();
    assert_eq!(sniff(&file[..n]), Some(kind));
    let mut out = vec![0u8; 1 << 16];
    let r = to_markdown(&file[..n], &mut scratch, &mut out).unwrap();
    assert_eq!(r.lost, 0);
    (String::from_utf8(out[..r.n].to_vec()).unwrap(), n)
}

#[test]
fn docx_round_trip() {
    let (md, _) = round(Kind::Docx, MD);
    assert_eq!(md, EXPECT);
    // Twice is the same as once.
    let (again, _) = round(Kind::Docx, &md);
    assert_eq!(again, md);
}

#[test]
fn odt_round_trip() {
    let (md, _) = round(Kind::Odt, MD);
    assert_eq!(md, EXPECT);
    let (again, _) = round(Kind::Odt, &md);
    assert_eq!(again, md);
}

#[test]
fn odt_mimetype_first_and_stored() {
    let mut scratch = vec![0u8; 1 << 18];
    let mut file = vec![0u8; 1 << 18];
    let n = from_markdown(Kind::Odt, "zdravo", &mut scratch, &mut file, 0, 0).unwrap();
    assert_eq!(&file[30..38], b"mimetype");
    assert_eq!(&file[38..38 + odt::MIME.len()], odt::MIME.as_bytes());
    assert_eq!(u16::from_le_bytes([file[8], file[9]]), 0, "stored");
    assert!(n > 200);
}

fn zip_of(parts: &[(&str, &str)]) -> std::vec::Vec<u8> {
    let mut buf = vec![0u8; 1 << 18];
    let mut w = neo_zip::Writer::new(&mut buf);
    for (n, d) in parts {
        w.add_packed(n, d.as_bytes(), 0, 0).unwrap();
    }
    let n = w.finish().unwrap();
    buf.truncate(n);
    buf
}

fn read(data: &[u8]) -> (String, u32) {
    let mut scratch = vec![0u8; 1 << 20];
    let mut out = vec![0u8; 1 << 16];
    let r = to_markdown(data, &mut scratch, &mut out).unwrap();
    (String::from_utf8(out[..r.n].to_vec()).unwrap(), r.lost)
}

/// A document the way Word on a Serbian Windows writes it: style ids in
/// Serbian, runs cut by spell checking, a picture, a deleted word, a field.
#[test]
fn docx_from_word() {
    let styles = r#"<w:styles xmlns:w="w"><w:style w:type="paragraph" w:styleId="Naslov1"><w:name w:val="heading 1"/></w:style><w:style w:type="paragraph" w:styleId="Naslov2"><w:name w:val="heading 2"/><w:pPr><w:outlineLvl w:val="1"/></w:pPr></w:style><w:style w:type="paragraph" w:styleId="Moj"><w:name w:val="Moj stil"/><w:pPr><w:outlineLvl w:val="2"/></w:pPr></w:style></w:styles>"#;
    let numbering = r#"<w:numbering xmlns:w="w"><w:abstractNum w:abstractNumId="3"><w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl><w:lvl w:ilvl="1"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="4"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum><w:num w:numId="7"><w:abstractNumId w:val="3"/></w:num><w:num w:numId="8"><w:abstractNumId w:val="4"/></w:num></w:numbering>"#;
    let rels = r#"<Relationships xmlns="r"><Relationship Id="rId9" Type="hyperlink" Target="https://www.rts.rs/?a=1&amp;b=2" TargetMode="External"/></Relationships>"#;
    let doc = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="w" xmlns:r="r"><w:body>
<w:p w:rsidR="00A1"><w:pPr><w:pStyle w:val="Naslov1"/></w:pPr><w:r><w:t>Godišnji</w:t></w:r><w:r w:rsidR="1"><w:t xml:space="preserve"> izveštaj</w:t></w:r></w:p>
<w:p><w:pPr><w:spacing w:after="0"/></w:pPr></w:p>
<w:p><w:r><w:t xml:space="preserve">Prihod je </w:t></w:r><w:r><w:rPr><w:b/><w:bCs/></w:rPr><w:t>po</w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>rastao</w:t></w:r><w:del><w:r><w:delText>mnogo</w:delText></w:r></w:del><w:r><w:t xml:space="preserve"> za 5 &amp; 6 %</w:t></w:r><w:r><w:rPr><w:i/><w:b w:val="0"/></w:rPr><w:t xml:space="preserve"> (procena)</w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:t>.</w:t></w:r></w:p>
<w:p><w:pPr><w:pStyle w:val="Naslov2"/></w:pPr><w:r><w:t>Koraci</w:t></w:r></w:p>
<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="7"/></w:numPr></w:pPr><w:r><w:t>Prvi</w:t></w:r></w:p>
<w:p><w:pPr><w:numPr><w:ilvl w:val="1"/><w:numId w:val="7"/></w:numPr></w:pPr><w:r><w:t>ispod</w:t></w:r></w:p>
<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="7"/></w:numPr></w:pPr><w:r><w:t>Drugi</w:t></w:r></w:p>
<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="8"/></w:numPr></w:pPr><w:r><w:t>tačka</w:t></w:r></w:p>
<w:p><w:pPr><w:pStyle w:val="Moj"/></w:pPr><w:r><w:t>Moj naslov</w:t></w:r></w:p>
<w:p><w:r><w:t xml:space="preserve">Vidi </w:t></w:r><w:hyperlink r:id="rId9" w:history="1"><w:r><w:rPr><w:rStyle w:val="Hyperlink"/></w:rPr><w:t>RTS</w:t></w:r></w:hyperlink><w:r><w:drawing><wp:inline><a:graphic><w:t>ne</w:t></a:graphic></wp:inline></w:drawing></w:r><w:r><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/></w:rPr><w:t>x=1</w:t></w:r></w:p>
<w:tbl><w:tr><w:tc><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B|C</w:t></w:r></w:p><w:p><w:r><w:t>D</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:p/></w:tc><w:tc><w:p><w:r><w:t>2</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
<w:p><w:r><w:t>Kraj</w:t></w:r><w:r><w:br/><w:t>drugi red</w:t></w:r><w:r><w:br w:type="page"/></w:r></w:p>
<w:sectPr/></w:body></w:document>"#;
    let z = zip_of(&[
        ("[Content_Types].xml", "<Types/>"),
        ("word/document.xml", doc),
        ("word/styles.xml", styles),
        ("word/numbering.xml", numbering),
        ("word/_rels/document.xml.rels", rels),
    ]);
    let (md, lost) = read(&z);
    assert_eq!(lost, 1);
    assert_eq!(
        md,
        "# Godišnji izveštaj\n\n\n\nPrihod je **porastao** za 5 & 6 % *(procena)*.\n\n## Koraci\n\n1. Prvi\n  - ispod\n2. Drugi\n\n- tačka\n\n### Moj naslov\n\nVidi [RTS](https://www.rts.rs/?a=1&b=2)`x=1`\n\n| A | B\\|C D |\n|---|---|\n|  | 2 |\n\nKraj  \ndrugi red\n"
    );
}

/// A document the way LibreOffice writes it: automatic styles for bold,
/// a paragraph style based on a heading, nested lists, spaces as text:s.
#[test]
fn odt_from_libreoffice() {
    let content = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="o" xmlns:style="s" xmlns:text="t" xmlns:table="tb" xmlns:fo="f" xmlns:xlink="x" xmlns:draw="d"><office:font-face-decls><style:font-face style:name="T1" svg:font-family="x"/></office:font-face-decls><office:automatic-styles><style:style style:name="P1" style:family="paragraph" style:parent-style-name="Heading_20_2"><style:text-properties fo:font-size="20pt"/></style:style><style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style><style:style style:name="T2" style:family="text"><style:text-properties fo:font-style="italic" fo:font-weight="normal"/></style:style><style:style style:name="T3" style:family="text"><style:text-properties style:font-name="Liberation Mono"/></style:style><text:list-style style:name="L1"><text:list-level-style-number text:level="1" style:num-format="1"/><text:list-level-style-bullet text:level="2" text:bullet-char="•"/></text:list-style></office:automatic-styles><office:body><office:text><text:sequence-decls><text:sequence-decl text:name="Table"/></text:sequence-decls>
<text:h text:style-name="Heading_20_1" text:outline-level="1">Zapisnik</text:h>
<text:p text:style-name="P1">Pod naslov</text:p>
<text:p text:style-name="Standard">Ovo   je <text:span text:style-name="T1">važno<text:span text:style-name="T2"> i</text:span></text:span><text:s text:c="2"/>dalje<text:tab/>tab <text:span text:style-name="T3">DIR</text:span>.</text:p>
<text:p text:style-name="Standard"/>
<text:list text:style-name="L1"><text:list-item><text:p>jedan</text:p><text:list><text:list-item><text:p>pod</text:p></text:list-item></text:list></text:list-item><text:list-item><text:p>dva</text:p></text:list-item></text:list>
<text:p text:style-name="Quotations">Citat<text:line-break/>drugi</text:p>
<text:p>Link <text:a xlink:type="simple" xlink:href="https://www.b92.net/">B92</text:a><draw:frame draw:name="slika"><draw:image xlink:href="Pictures/1.png"/></draw:frame><text:note><text:note-body><text:p>fusnota</text:p></text:note-body></text:note></text:p>
<table:table table:name="T"><table:table-column/><table:table-row><table:table-cell office:value-type="string"><text:p>X</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Y</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell/><table:table-cell><text:p>2</text:p></table:table-cell></table:table-row></table:table>
</office:text></office:body></office:document-content>"#;
    let z = zip_of(&[("mimetype", odt::MIME), ("content.xml", content), ("styles.xml", "<office:document-styles/>")]);
    let (md, lost) = read(&z);
    assert_eq!(lost, 2);
    assert_eq!(
        md,
        "# Zapisnik\n\n## [Pod naslov]{size=20}\n\nOvo je **važno** *i*  dalje\ttab `DIR`.\n\n\n\n1. jedan\n  - pod\n2. dva\n\n> Citat  \n> drugi\n\nLink [B92](https://www.b92.net/)\n\n| X | Y |\n|---|---|\n|  | 2 |\n"
    );
}

#[test]
fn not_office() {
    let z = zip_of(&[("a.txt", "x")]);
    let mut s = vec![0u8; 4096];
    let mut o = vec![0u8; 4096];
    assert_eq!(to_markdown(&z, &mut s, &mut o), Err(Error::NotDocx));
    assert_eq!(to_markdown(b"hello", &mut s, &mut o), Err(Error::Zip(neo_zip::Error::NotZip)));
    assert_eq!(kind_of("DH0:Pismo.DOCX"), Some(Kind::Docx));
    assert_eq!(kind_of("a.odt"), Some(Kind::Odt));
    assert_eq!(kind_of("a.md"), None);
}

#[test]
fn too_small_buffer() {
    let mut s = vec![0u8; 1 << 16];
    let mut o = vec![0u8; 100];
    assert_eq!(from_markdown(Kind::Docx, MD, &mut s, &mut o, 0, 0), Err(Error::Zip(neo_zip::Error::TooBig)));
}

/// Everything step 1600 adds, there and back.
pub const RICH: &str = "---\npage: A5 landscape\nmargins: 2cm 1.5cm 2cm 3cm\nheader: Izveštaj |  | strogo\nfooter: | strana {page} od {pages} |\nfirst-page: clean\nstyle.h1: size=30 color=#2040a0\n---\n\n{.title}\nGodišnji izveštaj\n\n# Uvod\n\n{.justify line=1.5 before=6pt first=1cm}\nPrihod je [porastao]{font=\"Open Sans\" size=14 color=#c00000} za **5** i [~~pao~~]{.u} za H[2]{.sub}O, [*žuto*]{mark=#fff200} polje.\n\n{.center .newpage}\nNa sredini\n\n{tabs=5cm,14cm:r}\nPotpis\t[ime]{.u}\tdatum\n\n{.note}\nNapomena uz tekst.\n\n{.light cols=3cm,5cm,4cm}\n| Stavka | Opis | Cena |\n|---|:-:|--:|\n| Sto || 100 |\n| Stolica | drvena | 40 |\n| ^^ | plastična | 20 |\n\n{width=5cm}\n![Naš sto](slike/image1.png)\n\nKraj.\n";

struct Two;
impl common::Files for Two {
    fn size(&self, _: &str) -> Option<(u32, u32)> {
        Some((200, 100))
    }
    fn load(&self, _: &str, out: &mut [u8]) -> Option<usize> {
        out[..4].copy_from_slice(b"\x89PNG");
        Some(4)
    }
}

fn round_rich(kind: Kind, md: &str) -> String {
    let mut scratch = vec![0u8; 1 << 20];
    let mut file = vec![0u8; 1 << 20];
    let n = from_markdown_with(kind, md, &Two, &mut scratch, &mut file, 0, 0).unwrap();
    let mut out = vec![0u8; 1 << 16];
    let r = to_markdown_with(&file[..n], "slike", &mut scratch, &mut out).unwrap();
    assert_eq!(r.lost, 0);
    let mut name = [0u8; 64];
    let mut bytes = [0u8; 16];
    if md.contains("![") {
        let (k, len) = picture_file(&file[..n], 0, &mut name, &mut bytes).unwrap().unwrap();
        assert_eq!((&name[..k], &bytes[..len]), (&b"image1.png"[..], &b"\x89PNG"[..]));
    }
    String::from_utf8(out[..r.n].to_vec()).unwrap()
}

#[test]
fn docx_keeps_the_dress() {
    let md = round_rich(Kind::Docx, RICH);
    assert_eq!(md, RICH);
}

#[test]
fn odt_keeps_the_dress() {
    let md = round_rich(Kind::Odt, RICH);
    assert_eq!(md, RICH);
}

/// `cargo test -p neo-office -- --ignored dump`: writes the sample as DOCX
/// and ODT into NEO_OFFICE_DUMP (a folder) to open in Word or LibreOffice,
/// and reads back any .docx/.odt found there into .md beside it.
#[test]
#[ignore]
fn dump() {
    let Ok(dir) = std::env::var("NEO_OFFICE_DUMP") else { return };
    // Pictures come from the same folder: `slike/image1.png` is `image1.png`.
    struct In(String);
    impl common::Files for In {
        fn size(&self, _: &str) -> Option<(u32, u32)> {
            Some((400, 300))
        }
        fn load(&self, f: &str, out: &mut [u8]) -> Option<usize> {
            let d = std::fs::read(std::format!("{}/{}", self.0, f.rsplit('/').next()?)).ok()?;
            out.get_mut(..d.len())?.copy_from_slice(&d);
            Some(d.len())
        }
    }
    let files = In(dir.clone());
    for kind in [Kind::Docx, Kind::Odt] {
        let mut scratch = vec![0u8; 1 << 20];
        let mut file = vec![0u8; 1 << 20];
        for (name, md) in [("neo-sample", MD), ("neo-sample-rich", RICH)] {
            let n = from_markdown_with(kind, md, &files, &mut scratch, &mut file, 0x5B9E, 0x6000).unwrap();
            std::fs::write(std::format!("{}/{}.{}", dir, name, kind.ext()), &file[..n]).unwrap();
        }
    }
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.to_string_lossy().into_owned();
        if kind_of(&name).is_none() || name.contains("neo-sample") {
            continue;
        }
        let data = std::fs::read(&p).unwrap();
        let mut scratch = vec![0u8; 8 << 20];
        let mut out = vec![0u8; 1 << 20];
        match to_markdown(&data, &mut scratch, &mut out) {
            Ok(r) => std::fs::write(std::format!("{}.md", name), &out[..r.n]).unwrap(),
            Err(e) => std::eprintln!("{}: {:?}", name, e),
        }
    }
}

/// A line that ends in bold, with the next line in the same paragraph.
#[test]
fn bold_before_a_line_break() {
    for k in [Kind::Odt, Kind::Docx] {
        let r = round_rich(k, "**Your name**  \nStreet, town\n\n*One*  \n**two**  \nthree\n");
        assert_eq!(r, "**Your name**  \nStreet, town\n\n*One*  \n**two**  \nthree\n", "{k:?}");
    }
}

#[test]
fn a_note_is_a_raised_number() {
    for k in [Kind::Odt, Kind::Docx] {
        let r = round_rich(k, "Tekst.[^1] Dalje.\n");
        assert_eq!(r, "Tekst.[1]{.sup} Dalje.\n", "{k:?}");
    }
}

#[test]
fn boxes_come_back() {
    for k in [Kind::Odt, Kind::Docx] {
        let md = "- [ ] kupiti sir\n- [x] **umutiti** jaja\n- obično\n";
        assert_eq!(round_rich(k, md), md, "{k:?}");
    }
}
