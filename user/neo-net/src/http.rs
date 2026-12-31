//! HTTP as a radio needs it: the parts of an address, one GET, the
//! answer's headers, and the ICY stream with the song titles in it.

/// `http://host[:port]/path`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Url<'a> {
    pub host: &'a str,
    pub port: u16,
    pub path: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bad {
    /// `https://`: Neo has no TLS yet.
    Secure,
    NotAnAddress,
}

pub fn url(text: &str) -> Result<Url<'_>, Bad> {
    let t = text.trim();
    let lower = |p: &str| t.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p));
    if lower("https://") {
        return Err(Bad::Secure);
    }
    if !lower("http://") || t.bytes().any(|b| b <= b' ' || b == 0x7F) {
        return Err(Bad::NotAnAddress);
    }
    let rest = &t[7..];
    let cut = rest.find(['/', '?']).unwrap_or(rest.len());
    let (place, path) = rest.split_at(cut);
    let (host, port) = match place.split_once(':') {
        Some((h, p)) => (h, p.parse().map_err(|_| Bad::NotAnAddress)?),
        None => (place, 80),
    };
    if host.is_empty() || port == 0 || host.contains('@') {
        return Err(Bad::NotAnAddress);
    }
    Ok(Url { host, port, path: if path.is_empty() { "/" } else { path } })
}

/// Writes the GET for `u`; `icy` asks for the song titles. None: no room.
pub fn request(u: &Url, icy: bool, out: &mut [u8]) -> Option<usize> {
    let mut n = 0;
    let mut put = |s: &str| {
        let to = out.get_mut(n..n + s.len())?;
        to.copy_from_slice(s.as_bytes());
        n += s.len();
        Some(())
    };
    put("GET ")?;
    if u.path.starts_with('?') {
        put("/")?;
    }
    put(u.path)?;
    // 1.0: the answer then comes in one piece, not in chunks.
    put(" HTTP/1.0\r\nHost: ")?;
    put(u.host)?;
    put("\r\nUser-Agent: NeoRadio/1.0\r\nAccept: */*\r\n")?;
    if icy {
        put("Icy-MetaData: 1\r\n")?;
    }
    put("Connection: close\r\n\r\n")?;
    Some(n)
}

/// An answer's headers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Head<'a> {
    pub status: u16,
    /// Where the body starts.
    pub body: usize,
    pub kind: &'a str,
    pub location: &'a str,
    /// The station's name, and the bytes of sound between two titles.
    pub name: &'a str,
    pub metaint: usize,
}

/// Reads the headers once all are there (None: not yet).
pub fn head(b: &[u8]) -> Option<Head<'_>> {
    let end = b.windows(4).position(|w| w == b"\r\n\r\n")?;
    let mut h = Head { body: end + 4, ..Head::default() };
    for (k, line) in b[..end].split(|&c| c == b'\n').enumerate() {
        // A name in an old code page loses its line, not the rest.
        let Ok(line) = core::str::from_utf8(line) else { continue };
        let line = line.trim();
        if k == 0 {
            // `HTTP/1.1 200 OK`, or an old station's `ICY 200 OK`.
            h.status = line.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            continue;
        }
        let Some((key, v)) = line.split_once(':') else { continue };
        let v = v.trim();
        match () {
            _ if key.eq_ignore_ascii_case("content-type") => h.kind = v,
            _ if key.eq_ignore_ascii_case("location") => h.location = v,
            _ if key.eq_ignore_ascii_case("icy-name") => h.name = v,
            _ if key.eq_ignore_ascii_case("icy-metaint") => h.metaint = v.parse().unwrap_or(0),
            _ => {}
        }
    }
    Some(h)
}

/// The first `http://` station address in a playlist (M3U, PLS).
pub fn playlist(text: &str) -> Option<&str> {
    text.lines().find_map(|l| {
        let l = l.trim();
        let l = if l.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("file")) { l.split_once('=')?.1 } else { l };
        url(l).ok().map(|_| l.trim())
    })
}

/// Takes the titles out of an ICY stream: every `metaint` bytes of sound
/// comes one length byte (times 16) and that much text.
pub struct Icy {
    metaint: usize,
    /// Bytes of sound left to the next title.
    sound: usize,
    /// Bytes of the title left.
    left: usize,
    text: [u8; 256],
    n: usize,
    /// `StreamTitle`, new since `title()` was asked.
    fresh: bool,
}

impl Icy {
    pub const fn new(metaint: usize) -> Icy {
        Icy { metaint, sound: metaint, left: 0, text: [0; 256], n: 0, fresh: false }
    }

    /// Leaves only the sound of `b`, moved to its front; how much.
    pub fn sound(&mut self, b: &mut [u8]) -> usize {
        if self.metaint == 0 {
            return b.len();
        }
        let (mut at, mut kept) = (0, 0);
        while at < b.len() {
            if self.left > 0 {
                let take = self.left.min(b.len() - at);
                for &c in &b[at..at + take] {
                    if self.n < self.text.len() {
                        self.text[self.n] = c;
                        self.n += 1;
                    }
                }
                at += take;
                self.left -= take;
                if self.left == 0 {
                    self.fresh = true;
                    self.sound = self.metaint;
                }
            } else if self.sound == 0 {
                self.left = b[at] as usize * 16;
                at += 1;
                if self.left == 0 {
                    // Nothing new: the title stays.
                    self.sound = self.metaint;
                } else {
                    self.n = 0;
                }
            } else {
                let take = self.sound.min(b.len() - at);
                b.copy_within(at..at + take, kept);
                at += take;
                kept += take;
                self.sound -= take;
            }
        }
        kept
    }

    /// The song's name when a new one came.
    pub fn title(&mut self) -> Option<&str> {
        if !core::mem::take(&mut self.fresh) {
            return None;
        }
        let b = &self.text[..self.n];
        let t = match core::str::from_utf8(b) {
            Ok(t) => t,
            Err(e) => core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
        };
        let t = &t[t.find("StreamTitle='")? + 13..];
        Some(t.find("';").map_or(t.trim_end_matches(['\0', '\'']), |k| &t[..k]).trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(url("http://a.rs:8000/live.mp3"), Ok(Url { host: "a.rs", port: 8000, path: "/live.mp3" }));
        assert_eq!(url(" HTTP://a.rs "), Ok(Url { host: "a.rs", port: 80, path: "/" }));
        assert_eq!(url("https://a.rs/x"), Err(Bad::Secure));
        for bad in ["ftp://a", "http://", "http://:80/", "http://a:x/", "http://a/b c", "http://a/\r\nX: y", "ž"] {
            assert_eq!(url(bad), Err(Bad::NotAnAddress), "{bad}");
        }
        let mut b = [0u8; 300];
        let n = request(&url("http://a.rs?x=1").unwrap(), true, &mut b).unwrap();
        let t = core::str::from_utf8(&b[..n]).unwrap();
        assert!(t.starts_with("GET /?x=1 HTTP/1.0\r\nHost: a.rs\r\n") && t.contains("Icy-MetaData: 1"));
        assert!(request(&url("http://a.rs").unwrap(), true, &mut b[..40]).is_none());
    }

    #[test]
    fn answers() {
        assert_eq!(head(b"HTTP/1.0 200 OK\r\nContent-Type: a"), None);
        let h =
            head(b"ICY 200 OK\r\nicy-name: Radio 202\r\nIcy-MetaInt:16\r\ncontent-type: audio/mpeg\r\n\r\nXY").unwrap();
        assert_eq!((h.status, h.name, h.metaint, h.kind), (200, "Radio 202", 16, "audio/mpeg"));
        let h = head(b"HTTP/1.1 302 Found\r\nLocation: http://b.rs/\r\n\r\n").unwrap();
        assert_eq!((h.status, h.location), (302, "http://b.rs/"));
        assert_eq!(playlist("#EXTM3U\n#EXTINF:-1,R\nhttp://c.rs/s\n"), Some("http://c.rs/s"));
        assert_eq!(playlist("[playlist]\nFile1=http://d.rs:80/;\n"), Some("http://d.rs:80/;"));
        assert_eq!(playlist("nothing"), None);
    }

    #[test]
    fn titles_leave_the_sound_whole_in_any_pieces() {
        let mut stream = Vec::new();
        let mut meta = b"StreamTitle='Idoli - Mal\xC4\x8Diki';StreamUrl='';".to_vec();
        meta.resize(48, 0);
        for k in 0..6u8 {
            stream.extend((0..10).map(|i| k * 10 + i));
            if k == 2 {
                stream.push(3);
                stream.extend(&meta);
            } else {
                stream.push(0);
            }
        }
        for piece in [1, 3, 7, 64, 500] {
            let (mut icy, mut all, mut title) = (Icy::new(10), Vec::<u8>::new(), String::new());
            for p in stream.chunks(piece) {
                let mut p = p.to_vec();
                let n = icy.sound(&mut p);
                all.extend(&p[..n]);
                if let Some(t) = icy.title() {
                    title = t.into();
                }
            }
            assert_eq!(all, (0..60).collect::<Vec<u8>>(), "pieces of {piece}");
            assert_eq!(title, "Idoli - Malčiki");
        }
    }
}
