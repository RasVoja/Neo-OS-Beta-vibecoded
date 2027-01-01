//! The add-on formats: RTF there and back, and old documents made byte
//! by byte as those programs wrote them.

extern crate std;
use crate::filter::*;
use crate::{old, rtf};
use std::string::String;
use std::vec;
use std::vec::Vec;

/// Asks a filter as the system does: through the memory alone.
pub fn ask_read(
    data: &[u8],
    name: &str,
    dir: &str,
    read: Reader,
) -> Result<(String, Losses, String, Vec<u8>), crate::Error> {
    let c = Cut { given: data.len(), answer: 1 << 18, pictures: 1 << 18, room: 1 << 18 };
    let mut all = vec![0u8; c.total()];
    ask(&mut all, READ, &c, name, dir);
    assert_eq!(long(&all[..PAGE]), Some(c.total()));
    cut(&mut all, &c).unwrap().given.copy_from_slice(data);
    let code = serve(&mut all, read, None);
    let p = cut(&mut all, &c).unwrap();
    let (n, pics) = p.head.answer(c.answer, c.pictures)?;
    assert_eq!(code, 0);
    let text = String::from_utf8(p.answer[..n].to_vec()).unwrap();
    Ok((text, p.head.losses(), String::from(p.head.was()), p.pictures[..pics].to_vec()))
}

pub fn ask_write(md: &str, pics: &[u8]) -> Vec<u8> {
    let c = Cut { given: md.len(), answer: 1 << 19, pictures: pics.len(), room: 1 << 19 };
    let mut all = vec![0u8; c.total()];
    ask(&mut all, WRITE, &c, "x.rtf", "");
    let p = cut(&mut all, &c).unwrap();
    p.given.copy_from_slice(md.as_bytes());
    p.pictures.copy_from_slice(pics);
    serve(&mut all, rtf::read, Some(rtf::write));
    let p = cut(&mut all, &c).unwrap();
    let (n, _) = p.head.answer(c.answer, 0).unwrap();
    p.answer[..n].to_vec()
}

fn one_picture() -> Vec<u8> {
    let mut b = vec![0u8; 200];
    let mut p = Pics { b: &mut b, n: 0 };
    let at = p.begin("slike/image1.png", (200, 100)).unwrap();
    b"\x89PNG".iter().for_each(|c| assert!(p.byte(*c)));
    p.end(at, true);
    let n = p.n;
    b.truncate(n);
    b
}

fn round(md: &str) -> String {
    let f = ask_write(md, &one_picture());
    let (t, lost, was, pics) = ask_read(&f, "x.rtf", "slike", rtf::read).unwrap();
    assert_eq!((lost.total(), was.as_str()), (0, "RTF"), "{}", String::from_utf8_lossy(&f));
    if md.contains("![") {
        let p = pictures(&pics).next().unwrap();
        assert_eq!((p.name, p.data), ("image1.png", &b"\x89PNG"[..]));
    }
    t
}

#[test]
fn rtf_round_trip() {
    assert_eq!(round(super::tests::MD), super::tests::EXPECT);
}

#[test]
fn rtf_keeps_the_dress() {
    assert_eq!(round(super::tests::RICH), super::tests::RICH);
}

#[test]
fn rtf_boxes_and_breaks() {
    for md in [
        "- [ ] kupiti sir\n- [x] **umutiti** jaja\n- obično\n",
        "**Your name**  \nStreet, town\n",
        "a \\{b\\} c\\\\d 😀\n",
    ] {
        let md = md.replace("\\{", "{").replace("\\}", "}");
        assert_eq!(round(&md), md);
    }
}

/// As WordPad writes: no styles, codes of Windows, its own bullets.
#[test]
fn rtf_from_wordpad() {
    let t = b"{\\rtf1\\ansi\\ansicpg1250\\deff0\\deflang2074{\\fonttbl{\\f0\\fnil\\fcharset238 Calibri;}{\\f1\\fnil\\fcharset2 Symbol;}}\r\n{\\colortbl ;\\red255\\green0\\blue0;}\r\n{\\*\\generator Riched20 10.0.19041}\\viewkind4\\uc1 \r\n\\pard\\sa200\\sl276\\slmult1\\f0\\fs22 \\'8ata \\b je\\b0  \\cf1 ovo\\cf0 ?\\par\r\n\r\n\\pard{\\pntext\\f1\\'B7\\tab}{\\*\\pn\\pnlvlblt\\pnf1\\pnindent0{\\pntxtb\\'B7}}\\fi-360\\li720\\sa200\\sl276\\slmult1 prvo\\par\r\n{\\pntext\\f1\\'B7\\tab}drugo\\par\r\n\r\n\\pard\\sa200\\sl276\\slmult1\\qc \\u268?\\u1046?\\par\r\n}\r\n\0";
    let (md, lost, _, _) = ask_read(t, "a.rtf", "", rtf::read).unwrap();
    let body = md.rsplit_once("---\n\n").unwrap().1;
    assert_eq!(lost.total(), 0);
    assert_eq!(
        body,
        "{line=1.15 after=10pt}\nŠta **je** [ovo]{color=#ff0000}?\n\n{line=1.15}\n- prvo\n{line=1.15}\n- drugo\n\n{.center line=1.15 after=10pt}\nČЖ\n"
    );
}

#[test]
fn rtf_counts_what_it_leaves() {
    let t = b"{\\rtf1{\\fonttbl{\\f0 Arial;}}Tekst{\\footnote beleska} i {\\field{\\*\\fldinst{HYPERLINK \"http://a.b/c\"}}{\\fldrslt{\\ul veza}}} kraj{\\*\\annotation x}{\\pict\\wmetafile8 0102}{\\object{\\*\\objdata 00}{\\result slika}}\\par}";
    let (md, lost, _, _) = ask_read(t, "a.rtf", "", rtf::read).unwrap();
    assert!(md.ends_with("Tekst i [veza](http://a.b/c) krajslika\n"), "{md}");
    for l in [Lost::Notes, Lost::Comments, Lost::Pictures, Lost::Objects] {
        assert_eq!(lost.0[l as usize], 1, "{l:?}");
    }
}

/// Broken and hostile files end, and never with a crash.
#[test]
fn broken_files() {
    let good = ask_write(super::tests::RICH, &one_picture());
    for k in (0..good.len()).step_by(97) {
        let _ = ask_read(&good[..k], "a.rtf", "s", rtf::read);
        let mut b = good.clone();
        b[k] = b'{';
        let _ = ask_read(&b, "a.rtf", "s", rtf::read);
        b[k] = b'}';
        let _ = ask_read(&b, "a.rtf", "s", rtf::read);
    }
    let _ = ask_read(&[b"{\\rtf1".as_slice(), &[b'{'; 5000]].concat(), "a.rtf", "", rtf::read);
    for s in samples() {
        for k in 0..s.len() {
            let _ = ask_read(&s[..k], "a.doc", "", old::read);
            let mut b = s.clone();
            b[k] ^= 0xFF;
            let _ = ask_read(&b, "a.doc", "", old::read);
        }
    }
}

fn samples() -> [Vec<u8>; 6] {
    [ql(), star3(), star7(), ftxt(), prowrite(), printer()]
}

fn ql() -> Vec<u8> {
    let text = b"none\0page nnn\0\x0fMY TITLE\x0f\0\0Some \x0fbold\x0f and \x10under\x10 and H\x112\x11O, caf\x83, \x605.\0\x09In\x0c\0Second page\0\x0e";
    let mut d = vec![0, 20];
    d.extend(b"vrm1qdf0");
    d.extend((text.len() as u32 + 20).to_be_bytes());
    d.extend([0, 4, 0, 2, 0, 2]);
    d.extend(text);
    d.extend([0, 1, 2, 3, 4, 5, 6, 7]);
    d
}

fn star3() -> Vec<u8> {
    let mut d = Vec::new();
    d.extend(b".he Moj izve\x7btaj, strana #\r\n.op\r\n");
    d.extend(b"                       \x02O \x5buMI I PTICAMA\x02\r\n\r\n");
    for w in [&b"Ovo"[..], b"je", b"\x02jako\x02", b"\x19va`no\x19", b"pismo"] {
        let mut w = w.to_vec();
        let k = w.iter().rposition(u8::is_ascii_lowercase).unwrap();
        w[k] |= 0x80;
        d.extend(w);
        d.push(b' ');
    }
    d.extend(b"\x8d\nku}i, sa re\x1f\x8d\n~ju.\r\n.pa\r\nDruga strana\r\n\x1a\x1a\x1a");
    d
}

fn star7() -> Vec<u8> {
    let mut d = vec![0x1D, 125, 0, 0, 0x70];
    d.resize(125, 0);
    d.extend([125, 0, 0x1D]);
    d.extend(b"Jedan \x1b\xa7\x1c dva");
    d.extend([0x1D, 9, 0, 3, b'n', b'o', b't', b'e', b'.', 9, 0, 0x1D]);
    d.extend(b" kraj\r\n\x1a");
    d
}

fn iff(kind: &[u8; 4], parts: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut b = kind.to_vec();
    for (n, c) in parts {
        b.extend(*n);
        b.extend((c.len() as u32).to_be_bytes());
        b.extend(*c);
        if c.len() % 2 == 1 {
            b.push(0);
        }
    }
    let mut d = b"FORM".to_vec();
    d.extend((b.len() as u32).to_be_bytes());
    d.extend(b);
    d
}

fn ftxt() -> Vec<u8> {
    iff(b"FTXT", &[(b"CHRS", b"\x9b1mNaslov\x9b0m\n\nIma \x1b[3mkurziv\x1b[23m i caf\xe9.\n")])
}

fn prowrite() -> Vec<u8> {
    let para = |align: u8, style: u8| [0, 0, 0, 0, 0, 0, 0, align, 1, style, 0, 0, 0, 0, 0, 0];
    iff(
        b"WORD",
        &[
            (b"FONT", b"\x01\x00\x0ctopaz\0"),
            (b"HEAD", &[3, 0, 0, 0, 0, 0]),
            (b"PARA", &para(0, 0)),
            (b"TEXT", b"Strana \x80"),
            (b"DOC ", &[0, 1, 0, 0, 0, 0, 0, 0]),
            (b"PARA", &para(1, 2)),
            (b"TEXT", b"Velika prica"),
            (b"PARA", &para(0, 0)),
            (b"TEXT", b"Ima jako i koso."),
            (
                b"FSCC",
                &[0, 4, 1, 2, 0, 0, 0, 0, 0, 8, 1, 0, 0, 0, 0, 0, 0, 11, 1, 4, 0, 0, 0, 0, 0, 15, 1, 0, 0, 0, 0, 0],
            ),
            (b"PAGE", b""),
            (b"TEXT", b"Kraj"),
        ],
    )
}

fn printer() -> Vec<u8> {
    b"IZVE[TAJ O U\\ENICIMA\n====================\n\n\x1bEMarko\x1bF je \x1b4vrlo\x1b5 dobar u\x7eenik i to zna cela {kola, a i {ire\nsusedstvo.\n\nn\x08ne\x08e\n\n- jedan\n- dva\n"
        .to_vec()
}

fn old(d: &[u8], name: &str) -> (String, String, Losses) {
    let (t, l, w, _) = ask_read(d, name, "", old::read).unwrap();
    (t, w, l)
}

#[test]
fn ql_quill() {
    let (t, was, lost) = old(&ql(), "letter_doc");
    assert_eq!(was, "QL Quill");
    assert_eq!(
        t,
        "---\nfooter: page {page}\n---\n\n# MY TITLE\n\nSome **bold** and [under]{.u} and H[2]{.sub}O, café, £5.\n\n{first=1.27cm}\nIn\n\n{.newpage}\nSecond page\n"
    );
    assert_eq!(lost.total(), 0);
}

#[test]
fn wordstar() {
    let (t, was, _) = old(&star3(), "pismo.ws");
    assert_eq!(was, "WordStar");
    assert_eq!(
        t,
        "---\nheader: Moj izveštaj, strana {page}\n---\n\n{.center}\n# O ŠuMI I PTICAMA\n\nOvo je **jako** *važno* pismo kući, sa rečju.\n\n{.newpage}\nDruga strana\n"
    );
    let (t, was, lost) = old(&star7(), "x");
    assert_eq!((t.as_str(), was.as_str()), ("Jedan ž dva kraj\n", "WordStar 6/7"));
    assert_eq!(lost.0[Lost::Notes as usize], 1);
}

#[test]
fn amiga() {
    let (t, was, _) = old(&ftxt(), "pismo");
    assert_eq!((t.as_str(), was.as_str()), ("# Naslov\n\nIma *kurziv* i café.\n", "IFF FTXT"));
    let (t, was, lost) = old(&prowrite(), "prica");
    assert_eq!(was, "ProWrite");
    assert_eq!(
        t,
        "---\nheader: Strana {page}\n---\n\n{.center}\n# Velika prica\n\nIma **jako** i *koso*.\n\n{.newpage}\nKraj\n"
    );
    assert_eq!(lost.0[Lost::Fonts as usize], 1);
    let w = iff(b"WOWO", &[(b"ABCD", &[1, 2, 3, 4]), (b"XTXT", b"Words of a letter, and nothing else")]);
    let (t, was, lost) = old(&w, "letter");
    assert_eq!((t.as_str(), was.as_str()), ("Words of a letter, and nothing else\n", "Wordworth"));
    assert_eq!(lost.0[Lost::Look as usize], 1);
}

#[test]
fn printer_codes() {
    let (t, _, _) = old(&printer(), "izv.txt");
    assert_eq!(
        t,
        "# IZVEŠTAJ O UĐENICIMA\n\n**Marko** je *vrlo* dobar učenik i to zna cela škola, a i šire susedstvo.\n\n## ne\n\n- jedan\n- dva\n"
    );
    assert!(old::wants(&printer()));
    for plain in ["Just a text.\n====\nwith lines\n", "# Naslov\n\n**b** [a](b)\n", ".pa is a command\n"] {
        assert!(!old::wants(plain.as_bytes()), "{plain}");
    }
}

/// `cargo test -p neo-office -- --ignored rtf_dump`: as `dump`, for RTF.
#[test]
#[ignore]
fn rtf_dump() {
    let Ok(dir) = std::env::var("NEO_OFFICE_DUMP") else { return };
    for (name, md) in [("neo-sample", super::tests::MD), ("neo-sample-rich", super::tests::RICH)] {
        let mut b = vec![0u8; 1 << 20];
        let mut p = Pics { b: &mut b, n: 0 };
        if let Ok(d) = std::fs::read(std::format!("{dir}/image1.png")) {
            let at = p.begin("slike/image1.png", (400, 300)).unwrap();
            d.iter().for_each(|c| assert!(p.byte(*c)));
            p.end(at, true);
        }
        let n = p.n;
        std::fs::write(std::format!("{dir}/{name}.rtf"), ask_write(md, &b[..n])).unwrap();
    }
    let names = ["letter_doc", "izvestaj.ws", "star7.ws", "amiga.ftxt", "prica", "popis.txt"];
    for (d, name) in samples().iter().zip(names) {
        std::fs::write(std::format!("{dir}/{name}"), d).unwrap();
    }
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.to_string_lossy().into_owned();
        if name.ends_with(".rtf") {
            let d = std::fs::read(&p).unwrap();
            match ask_read(&d, &name, "slike", rtf::read) {
                Ok(r) => std::fs::write(std::format!("{name}.md"), std::format!("{}\n<<{:?}>>\n", r.0, r.1)).unwrap(),
                Err(e) => std::eprintln!("{name}: {e:?}"),
            }
        }
    }
}
