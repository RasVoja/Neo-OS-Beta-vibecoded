//! neo-zim.library, step 748 first part (docs/ROADMAP-1.0.md, Knowledge
//! Library, early edition): reads ZIM files, the offline libraries of
//! Kiwix (Wikipedia, Wiktionary, Project Gutenberg, Stack Exchange,
//! TED...), from a stick or a disk, with no internet.
//!
//! This part reads the header, the MIME list, every directory entry (URL,
//! title, redirects), finds an article by its URL (binary search) or by
//! words of its title, and reads articles from uncompressed clusters.
//! Clusters compressed with zstd or xz (most downloaded ZIMs) are found
//! and named; their decoder is the next part.
//!
//! No allocation: the caller gives the buffers and a `Source` that reads
//! at an offset, so a ZIM of many gigabytes is never loaded whole.
//!
//! Inspired by: Kiwix and the openZIM format (openZIM, 2007), Encarta
//! (Microsoft, 1993), the BBC Domesday Project (BBC Micro, 1986).
#![no_std]

#[cfg(test)]
mod tests;

pub const VERSION: &str = "0.1";
pub const MAGIC: u32 = 0x044D_495A;

/// Reads bytes of the ZIM file at an offset; returns how many were read.
pub trait Source {
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> usize;
}

impl Source for &[u8] {
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> usize {
        let o = offset as usize;
        if o >= self.len() {
            return 0;
        }
        let n = buf.len().min(self.len() - o);
        buf[..n].copy_from_slice(&self[o..o + n]);
        n
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NotZim,
    Short,
    BadEntry,
    /// The cluster is compressed: 4 xz, 5 zstd.
    Compressed(u8),
    TooBig,
}

impl Error {
    pub fn text(self) -> &'static str {
        match self {
            Error::NotZim => "not a ZIM file",
            Error::Short => "the file is cut short",
            Error::BadEntry => "a damaged directory entry",
            Error::Compressed(4) => "the article is compressed with xz (the decoder comes next)",
            Error::Compressed(5) => "the article is compressed with zstd (the decoder comes next)",
            Error::Compressed(_) => "the article is compressed in an unknown way",
            Error::TooBig => "the article is larger than the buffer",
        }
    }
}

fn exact<S: Source>(s: &mut S, off: u64, buf: &mut [u8]) -> Result<(), Error> {
    if s.read_at(off, buf) == buf.len() {
        Ok(())
    } else {
        Err(Error::Short)
    }
}

fn u32_at<S: Source>(s: &mut S, off: u64) -> Result<u32, Error> {
    let mut b = [0u8; 4];
    exact(s, off, &mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn u64_at<S: Source>(s: &mut S, off: u64) -> Result<u64, Error> {
    let mut b = [0u8; 8];
    exact(s, off, &mut b)?;
    Ok(u64::from_le_bytes(b))
}

#[derive(Debug, Clone, Copy)]
pub struct Header {
    pub major: u16,
    pub minor: u16,
    pub entries: u32,
    pub clusters: u32,
    pub url_ptr: u64,
    pub title_ptr: u64,
    pub cluster_ptr: u64,
    pub mime_list: u64,
    pub main_page: u32,
}

impl Header {
    pub fn read<S: Source>(s: &mut S) -> Result<Header, Error> {
        let mut h = [0u8; 80];
        exact(s, 0, &mut h).map_err(|_| Error::NotZim)?;
        let le32 = |a: usize| u32::from_le_bytes([h[a], h[a + 1], h[a + 2], h[a + 3]]);
        let le64 = |a: usize| u64::from_le_bytes(h[a..a + 8].try_into().unwrap());
        if le32(0) != MAGIC {
            return Err(Error::NotZim);
        }
        Ok(Header {
            major: u16::from_le_bytes([h[4], h[5]]),
            minor: u16::from_le_bytes([h[6], h[7]]),
            entries: le32(24),
            clusters: le32(28),
            url_ptr: le64(32),
            title_ptr: le64(40),
            cluster_ptr: le64(48),
            mime_list: le64(56),
            main_page: le32(64),
        })
    }

    /// MIME type number `n` into `buf`.
    pub fn mime<'a, S: Source>(&self, s: &mut S, n: u16, buf: &'a mut [u8; 64]) -> Result<&'a str, Error> {
        let mut off = self.mime_list;
        let mut k = 0;
        loop {
            let got = s.read_at(off, buf);
            let end = buf[..got].iter().position(|&b| b == 0).ok_or(Error::Short)?;
            if end == 0 {
                return Err(Error::BadEntry);
            }
            if k == n {
                return core::str::from_utf8(&buf[..end]).map_err(|_| Error::BadEntry);
            }
            off += end as u64 + 1;
            k += 1;
        }
    }
}

/// One directory entry; `url` and `title` point into the caller's buffer.
#[derive(Debug, Clone, Copy)]
pub struct Entry<'a> {
    pub mime: u16,
    pub namespace: u8,
    /// For a redirect, the entry it points to.
    pub redirect: Option<u32>,
    pub cluster: u32,
    pub blob: u32,
    pub url: &'a str,
    pub title: &'a str,
}

impl Entry<'_> {
    /// The title, or the URL when the entry has no title of its own.
    pub fn shown(&self) -> &str {
        if self.title.is_empty() {
            self.url
        } else {
            self.title
        }
    }
}

/// Entry number `i` in URL order.
pub fn entry<'a, S: Source>(s: &mut S, h: &Header, i: u32, buf: &'a mut [u8; 512]) -> Result<Entry<'a>, Error> {
    if i >= h.entries {
        return Err(Error::BadEntry);
    }
    let at = u64_at(s, h.url_ptr + 8 * i as u64)?;
    let got = s.read_at(at, buf);
    if got < 12 {
        return Err(Error::Short);
    }
    let mime = u16::from_le_bytes([buf[0], buf[1]]);
    let extra = buf[2] as usize;
    let namespace = buf[3];
    let le32 = |b: &[u8], a: usize| u32::from_le_bytes([b[a], b[a + 1], b[a + 2], b[a + 3]]);
    let (redirect, cluster, blob, start) = if mime == 0xFFFF {
        (Some(le32(buf, 8)), 0, 0, 12)
    } else if got >= 16 {
        (None, le32(buf, 8), le32(buf, 12), 16)
    } else {
        return Err(Error::Short);
    };
    let rest = &buf[start..got];
    let u_end = rest.iter().position(|&b| b == 0).ok_or(Error::BadEntry)?;
    let t_end = rest[u_end + 1..].iter().position(|&b| b == 0).ok_or(Error::BadEntry)?;
    let _ = extra;
    let (url, title) = (&rest[..u_end], &rest[u_end + 1..u_end + 1 + t_end]);
    Ok(Entry {
        mime,
        namespace,
        redirect,
        cluster,
        blob,
        url: core::str::from_utf8(url).map_err(|_| Error::BadEntry)?,
        title: core::str::from_utf8(title).map_err(|_| Error::BadEntry)?,
    })
}

/// The entry with this namespace and URL (binary search on the URL list).
pub fn find_url<S: Source>(s: &mut S, h: &Header, ns: u8, url: &str) -> Result<Option<u32>, Error> {
    let (mut lo, mut hi) = (0u32, h.entries);
    let mut buf = [0u8; 512];
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let e = entry(s, h, mid, &mut buf)?;
        match (e.namespace, e.url.as_bytes()).cmp(&(ns, url.as_bytes())) {
            core::cmp::Ordering::Equal => return Ok(Some(mid)),
            core::cmp::Ordering::Less => lo = mid + 1,
            core::cmp::Ordering::Greater => hi = mid,
        }
    }
    Ok(None)
}

/// Lower case for the ASCII letters and the Serbian ones (both scripts).
fn fold(c: char) -> char {
    match c {
        'A'..='Z' => c.to_ascii_lowercase(),
        'Č' => 'č',
        'Ć' => 'ć',
        'Š' => 'š',
        'Ž' => 'ž',
        'Đ' => 'đ',
        'А'..='Я' => char::from_u32(c as u32 + 32).unwrap_or(c),
        'Ђ' | 'Ј' | 'Љ' | 'Њ' | 'Ћ' | 'Џ' => char::from_u32(c as u32 + 80).unwrap_or(c),
        _ => c,
    }
}

/// Does `hay` contain `needle`, letters folded?
pub fn contains(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let mut starts = hay.char_indices();
    loop {
        let Some((i, _)) = starts.next() else { return false };
        let mut a = hay[i..].chars().map(fold);
        if needle.chars().map(fold).all(|c| a.next() == Some(c)) {
            return true;
        }
    }
}

/// Calls `found` for each article (namespace A or C, not a redirect) whose
/// title has `words` in it, up to `max`; returns how many were found.
pub fn find_title<S: Source>(
    s: &mut S,
    h: &Header,
    words: &str,
    max: usize,
    mut found: impl FnMut(u32, &Entry),
) -> Result<usize, Error> {
    let mut n = 0;
    let mut buf = [0u8; 512];
    for i in 0..h.entries {
        let e = entry(s, h, i, &mut buf)?;
        if (e.namespace == b'A' || e.namespace == b'C') && e.redirect.is_none() && contains(e.shown(), words) {
            found(i, &e);
            n += 1;
            if n >= max {
                break;
            }
        }
    }
    Ok(n)
}

/// Reads blob `blob` of cluster `cluster` into `out`; returns its length.
pub fn blob<S: Source>(s: &mut S, h: &Header, cluster: u32, blob: u32, out: &mut [u8]) -> Result<usize, Error> {
    if cluster >= h.clusters {
        return Err(Error::BadEntry);
    }
    let at = u64_at(s, h.cluster_ptr + 8 * cluster as u64)?;
    let mut info = [0u8; 1];
    exact(s, at, &mut info)?;
    let comp = info[0] & 0x0F;
    let extended = info[0] & 0x10 != 0;
    if comp > 1 {
        return Err(Error::Compressed(comp));
    }
    let data = at + 1;
    let (a, b) = if extended {
        (u64_at(s, data + 8 * blob as u64)?, u64_at(s, data + 8 * (blob as u64 + 1))?)
    } else {
        (u32_at(s, data + 4 * blob as u64)? as u64, u32_at(s, data + 4 * (blob as u64 + 1))? as u64)
    };
    let len = b.checked_sub(a).ok_or(Error::BadEntry)? as usize;
    if len > out.len() {
        return Err(Error::TooBig);
    }
    exact(s, data + a, &mut out[..len])?;
    Ok(len)
}

/// HTML into plain text: tags dropped, `<p>`, `<br>`, headings and list
/// items start lines, the common entities turned into letters. Returns the
/// length written into `out`.
pub fn html_text(html: &[u8], out: &mut [u8]) -> usize {
    let mut n = 0;
    let mut i = 0;
    let put = |out: &mut [u8], b: &[u8], n: &mut usize| {
        for &c in b {
            if *n < out.len() {
                out[*n] = c;
                *n += 1;
            }
        }
    };
    let mut skip_until: Option<&[u8]> = None;
    while i < html.len() {
        if let Some(end) = skip_until {
            if html[i..].len() >= end.len() && html[i..i + end.len()].eq_ignore_ascii_case(end) {
                skip_until = None;
                i += end.len();
            } else {
                i += 1;
            }
            continue;
        }
        match html[i] {
            b'<' => {
                let close = html[i..].iter().position(|&c| c == b'>').map_or(html.len(), |p| i + p);
                let tag = &html[i + 1..close];
                let name: &[u8] = tag.split(|&c| c == b' ').next().unwrap_or(b"");
                let lower = |t: &[u8], w: &[u8]| t.eq_ignore_ascii_case(w);
                if lower(name, b"script") || lower(name, b"style") {
                    skip_until = Some(if lower(name, b"script") { b"</script>" } else { b"</style>" });
                } else if ["p", "br", "br/", "/p", "li", "h1", "h2", "h3", "/h1", "/h2", "/h3", "tr", "div"]
                    .iter()
                    .any(|w| lower(name, w.as_bytes()))
                {
                    if n > 0 && out[n - 1] != b'\n' {
                        put(out, b"\n", &mut n);
                    }
                    if lower(name, b"li") {
                        put(out, b"- ", &mut n);
                    }
                }
                i = close + 1;
            }
            b'&' => {
                let ents: [(&[u8], &[u8]); 6] = [
                    (b"&amp;", b"&"),
                    (b"&lt;", b"<"),
                    (b"&gt;", b">"),
                    (b"&quot;", b"\""),
                    (b"&#39;", b"'"),
                    (b"&nbsp;", b" "),
                ];
                match ents.iter().find(|(e, _)| html[i..].starts_with(e)) {
                    Some((e, r)) => {
                        put(out, r, &mut n);
                        i += e.len();
                    }
                    None => {
                        put(out, b"&", &mut n);
                        i += 1;
                    }
                }
            }
            b'\n' | b'\r' | b'\t' => {
                if n > 0 && out[n - 1] != b' ' && out[n - 1] != b'\n' {
                    put(out, b" ", &mut n);
                }
                i += 1;
            }
            c => {
                put(out, &[c], &mut n);
                i += 1;
            }
        }
    }
    n
}
