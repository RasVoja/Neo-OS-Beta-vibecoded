//! KNOW / ZNANJE (step 748, first part): the Knowledge Library, early
//! edition. Reads Kiwix ZIM files (offline Wikipedia, Wiktionary, books)
//! from a stick or a disk with neo-zim.library, no internet needed:
//!
//! - `KNOW <file.zim>`: what the library is (entries, articles, version).
//! - `KNOW <file.zim> FIND <words>`: articles whose title has the words
//!   (letters folded: "đurđ" finds "Đurđevdan", Cyrillic too).
//! - `KNOW <file.zim> READ <article>`: the article as text.
//!
//! Most downloaded ZIMs keep articles compressed with zstd; their decoder
//! is the next part, so READ says so for them.
//!
//! Inspired by: Kiwix (2007), Encarta (Microsoft, 1993), the BBC Domesday
//! Project (BBC Micro, 1986).

use crate::{close_after, tr, Shell};
use neo_rt::{print, println};
use neo_zim::{Entry, Header, Source};

struct File(neo_rt::Handle);

impl Source for File {
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> usize {
        let mut got = 0;
        while got < buf.len() {
            match neo_rt::read(self.0, &mut buf[got..], offset + got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        got
    }
}

/// The first word and the rest, trimmed.
fn word(s: &str) -> (&str, &str) {
    let s = s.trim();
    s.split_once(' ').map_or((s, ""), |(a, b)| (a, b.trim()))
}

pub fn command(shell: &Shell, arg: &str) {
    let (name, after) = word(arg);
    if name.is_empty() {
        println!(
            "{}",
            tr(
                "ZNANJE <fajl.zim> [FIND <reči> | READ <članak>]: Biblioteka znanja, Kiwix ZIM fajlovi bez interneta (Wikipedia, Wiktionary, knjige).",
                "KNOW <file.zim> [FIND <words> | READ <article>]: the Knowledge Library, Kiwix ZIM files with no internet (Wikipedia, Wiktionary, books)."
            )
        );
        return;
    }
    let Some(h) = shell.open(name) else {
        crate::no_file(name);
        return;
    };
    let (op, rest) = word(after);
    let mut f = File(h);
    close_after(h, run(&mut f, name, op, rest));
}

fn run(f: &mut File, name: &str, op: &str, rest: &str) {
    let h = match Header::read(f) {
        Ok(h) => h,
        Err(e) => {
            println!("KNOW: {}: {}", name, e.text());
            return;
        }
    };
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    if op.is_empty() {
        println!(
            "{}: ZIM {}.{}, {} {}, {} {}",
            name,
            h.major,
            h.minor,
            h.entries,
            tr("unosa", "entries"),
            h.clusters,
            tr("grupa (clusters)", "clusters")
        );
        let mut buf = [0u8; 512];
        if let Ok(e) = neo_zim::entry(f, &h, h.main_page, &mut buf) {
            println!("{} {}", tr("Glavna strana:", "Main page:"), e.shown());
        }
        println!(
            "{}",
            tr(
                "KNOW <fajl> FIND <reči> traži, READ <članak> čita.",
                "KNOW <file> FIND <words> searches, READ <article> reads."
            )
        );
    } else if is("find", "nadji") {
        let mut n = 0;
        let r = neo_zim::find_title(f, &h, rest, 40, |_, e: &Entry| {
            n += 1;
            println!("  {}", e.shown());
        });
        match r {
            Ok(0) => println!("{} \"{}\".", tr("Nema članka sa", "No article with"), rest),
            Ok(k) => println!("{} {}.", k, tr("članaka (najviše 40)", "articles (40 at most)")),
            Err(e) => println!("KNOW: {}", e.text()),
        }
    } else if is("read", "citaj") {
        read(f, &h, rest);
    } else {
        println!("KNOW <file.zim> [FIND <words> | READ <article>]");
    }
}

fn read(f: &mut File, h: &Header, title: &str) {
    // By URL first (spaces as underscores), in the old A and new C
    // namespaces, then by title.
    let mut url = neo_rt::lang::Txt::new();
    for c in title.chars() {
        let mut b = [0u8; 4];
        url.push(if c == ' ' { "_" } else { c.encode_utf8(&mut b) });
    }
    let mut at = None;
    for ns in [b'A', b'C'] {
        if let Ok(Some(i)) = neo_zim::find_url(f, h, ns, url.as_str()) {
            at = Some(i);
            break;
        }
    }
    if at.is_none() {
        let _ = neo_zim::find_title(f, h, title, 1, |i, _| at = Some(i));
    }
    let Some(mut i) = at else {
        println!("{} \"{}\" (KNOW <file> FIND).", tr("Nema članka", "No article"), title);
        return;
    };
    let mut buf = [0u8; 512];
    // Follow up to four redirects.
    for _ in 0..4 {
        match neo_zim::entry(f, h, i, &mut buf) {
            Ok(e) if e.redirect.is_some() => i = e.redirect.unwrap_or(0),
            _ => break,
        }
    }
    let (cluster, blob, shown) = match neo_zim::entry(f, h, i, &mut buf) {
        Ok(e) => {
            let mut t = neo_rt::lang::Txt::new();
            t.push(e.shown());
            (e.cluster, e.blob, t)
        }
        Err(e) => {
            println!("KNOW: {}", e.text());
            return;
        }
    };
    static mut HTML: [u8; 256 * 1024] = [0; 256 * 1024];
    static mut TEXT: [u8; 128 * 1024] = [0; 128 * 1024];
    let (html, text) = unsafe { (&mut *core::ptr::addr_of_mut!(HTML), &mut *core::ptr::addr_of_mut!(TEXT)) };
    match neo_zim::blob(f, h, cluster, blob, html) {
        Ok(n) => {
            let t = neo_zim::html_text(&html[..n], text);
            println!("== {} ==", shown.as_str());
            print!("{}", core::str::from_utf8(&text[..t]).unwrap_or("?"));
            println!();
        }
        Err(e) => println!("KNOW: {}: {}", shown.as_str(), e.text()),
    }
}
