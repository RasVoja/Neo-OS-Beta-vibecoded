//! Host tests: a small ZIM made here (uncompressed clusters), read back.
extern crate std;
use super::*;
use std::vec::Vec;

/// Builds a ZIM: entries sorted by (namespace, URL); each article's HTML
/// in one uncompressed cluster; one redirect; one zstd cluster.
fn make() -> Vec<u8> {
    let arts: [(&str, &str, &str); 3] = [
        ("Beograd", "Beograd", "<h1>Beograd</h1><p>Glavni grad &amp; najveći grad Srbije.</p><script>x()</script>"),
        ("Nikola_Tesla", "Nikola Tesla", "<p>Pronalazač naizmenične struje.</p><ul><li>Smiljan</li></ul>"),
        ("Đurđevdan", "Đurđevdan", "<p>Prolećni praznik.</p>"),
    ];
    // URL order: A/Beograd, A/Nikola_Tesla, A/Tesla (redirect), A/Đurđevdan, C/z (zstd).
    let mut f = std::vec![0u8; 80];
    let mime_list = f.len() as u64;
    f.extend_from_slice(b"text/html\0\0");
    // Clusters: 0, 1, 2 = articles; 3 = zstd.
    let mut cluster_offs = Vec::new();
    for (_, _, html) in arts {
        cluster_offs.push(f.len() as u64);
        f.push(1);
        f.extend_from_slice(&8u32.to_le_bytes());
        f.extend_from_slice(&(8 + html.len() as u32).to_le_bytes());
        f.extend_from_slice(html.as_bytes());
    }
    cluster_offs.push(f.len() as u64);
    f.extend_from_slice(&[5, 0, 0, 0]);
    let mut dirent = |f: &mut Vec<u8>, mime: u16, ns: u8, a: u32, b: Option<u32>, url: &str, title: &str| {
        let at = f.len() as u64;
        f.extend_from_slice(&mime.to_le_bytes());
        f.push(0);
        f.push(ns);
        f.extend_from_slice(&0u32.to_le_bytes());
        f.extend_from_slice(&a.to_le_bytes());
        if let Some(b) = b {
            f.extend_from_slice(&b.to_le_bytes());
        }
        f.extend_from_slice(url.as_bytes());
        f.push(0);
        f.extend_from_slice(title.as_bytes());
        f.push(0);
        at
    };
    let d = [
        dirent(&mut f, 0, b'A', 0, Some(0), arts[0].0, arts[0].1),
        dirent(&mut f, 0, b'A', 1, Some(0), arts[1].0, arts[1].1),
        dirent(&mut f, 0xFFFF, b'A', 1, None, "Tesla", "Tesla"),
        dirent(&mut f, 0, b'A', 2, Some(0), arts[2].0, arts[2].1),
        dirent(&mut f, 0, b'C', 3, Some(0), "z", "Sažeto"),
    ];
    let url_ptr = f.len() as u64;
    for a in d {
        f.extend_from_slice(&a.to_le_bytes());
    }
    let title_ptr = f.len() as u64;
    for i in [0u32, 1, 2, 3, 4] {
        f.extend_from_slice(&i.to_le_bytes());
    }
    let cluster_ptr = f.len() as u64;
    for c in &cluster_offs {
        f.extend_from_slice(&c.to_le_bytes());
    }
    f[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    f[4..6].copy_from_slice(&6u16.to_le_bytes());
    f[6..8].copy_from_slice(&1u16.to_le_bytes());
    f[24..28].copy_from_slice(&5u32.to_le_bytes());
    f[28..32].copy_from_slice(&(cluster_offs.len() as u32).to_le_bytes());
    f[32..40].copy_from_slice(&url_ptr.to_le_bytes());
    f[40..48].copy_from_slice(&title_ptr.to_le_bytes());
    f[48..56].copy_from_slice(&cluster_ptr.to_le_bytes());
    f[56..64].copy_from_slice(&mime_list.to_le_bytes());
    f[64..68].copy_from_slice(&0u32.to_le_bytes());
    f
}

#[test]
fn reads_a_small_zim() {
    let zim = make();
    let mut s: &[u8] = &zim;
    let h = Header::read(&mut s).unwrap();
    assert_eq!((h.major, h.entries, h.clusters), (6, 5, 4));
    let mut m = [0u8; 64];
    assert_eq!(h.mime(&mut s, 0, &mut m).unwrap(), "text/html");
    let i = find_url(&mut s, &h, b'A', "Nikola_Tesla").unwrap().unwrap();
    assert_eq!(i, 1);
    assert_eq!(find_url(&mut s, &h, b'A', "Novi_Sad").unwrap(), None);
    let mut buf = [0u8; 512];
    let e = entry(&mut s, &h, 2, &mut buf).unwrap();
    assert_eq!((e.redirect, e.url), (Some(1), "Tesla"));
    let mut hits = Vec::new();
    let n = find_title(&mut s, &h, "đurđ", 10, |i, e| hits.push((i, std::string::String::from(e.shown())))).unwrap();
    assert_eq!(n, 1);
    assert_eq!(hits[0].1, "Đurđevdan");
    assert_eq!(find_title(&mut s, &h, "TESLA", 10, |_, _| {}).unwrap(), 1, "the redirect is not counted");
    let e = entry(&mut s, &h, 0, &mut buf).unwrap();
    let (c, b) = (e.cluster, e.blob);
    let mut html = [0u8; 4096];
    let n = blob(&mut s, &h, c, b, &mut html).unwrap();
    let mut text = [0u8; 4096];
    let t = html_text(&html[..n], &mut text);
    let t = core::str::from_utf8(&text[..t]).unwrap();
    assert_eq!(t, "Beograd\nGlavni grad & najveći grad Srbije.\n");
    assert_eq!(blob(&mut s, &h, 3, 0, &mut html), Err(Error::Compressed(5)));
    assert!(contains("Ђурђевдан", "ђур"));
}

#[test]
fn not_a_zim() {
    let mut s: &[u8] = b"PK\x03\x04 this is a zip, not a zim at all; long enough to have a header ............";
    assert_eq!(Header::read(&mut s).unwrap_err(), Error::NotZim);
}
