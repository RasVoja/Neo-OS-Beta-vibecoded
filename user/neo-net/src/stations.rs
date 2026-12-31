//! radio-browser.info's station list as CSV: the first line names the
//! columns, a field may stand in quotes with commas inside.

/// Which columns hold what we show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Columns {
    name: usize,
    url: usize,
    codec: usize,
    bitrate: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Station<'a> {
    pub name: &'a str,
    pub url: &'a str,
    pub codec: &'a str,
    pub kbps: u32,
}

/// The fields of a line, without their quotes.
fn fields(line: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(line);
    core::iter::from_fn(move || {
        let r = rest?;
        if let Some(q) = r.strip_prefix('"') {
            // Up to a quote with a comma or the end after it.
            let mut from = 0;
            while let Some(k) = q[from..].find('"').map(|k| k + from) {
                let after = &q[k + 1..];
                if after.is_empty() || after.starts_with(',') {
                    rest = after.strip_prefix(',');
                    return Some(&q[..k]);
                }
                from = k + if after.starts_with('"') { 2 } else { 1 };
            }
            rest = None;
            return Some(q);
        }
        match r.split_once(',') {
            Some((a, b)) => {
                rest = Some(b);
                Some(a)
            }
            None => {
                rest = None;
                Some(r)
            }
        }
    })
}

/// The first line; `url_resolved` is preferred to `url`.
pub fn columns(line: &str) -> Option<Columns> {
    let at = |w: &str| fields(line.trim_end()).position(|f| f == w);
    Some(Columns {
        name: at("name")?,
        url: at("url_resolved").or_else(|| at("url"))?,
        codec: at("codec")?,
        bitrate: at("bitrate")?,
    })
}

pub fn station<'a>(c: &Columns, line: &'a str) -> Option<Station<'a>> {
    let mut s = Station { name: "", url: "", codec: "", kbps: 0 };
    for (k, f) in fields(line.trim_end()).enumerate() {
        match k {
            _ if k == c.name => s.name = f.trim(),
            _ if k == c.url => s.url = f.trim(),
            _ if k == c.codec => s.codec = f.trim(),
            _ if k == c.bitrate => s.kbps = f.trim().parse().unwrap_or(0),
            _ => {}
        }
    }
    (!s.name.is_empty() && !s.url.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let c = columns("changeuuid,name,url,url_resolved,codec,bitrate,hls\r\n").unwrap();
        let s = station(&c, "x,\"Radio \"\"S\"\", Beograd\",http://a,http://b/s,MP3,128,0\r\n").unwrap();
        assert_eq!((s.name, s.url, s.codec, s.kbps), ("Radio \"\"S\"\", Beograd", "http://b/s", "MP3", 128));
        assert_eq!(station(&c, "x,,http://a,http://b,MP3,128,0"), None);
        assert_eq!(station(&c, "x,\"open"), None);
        assert_eq!(columns("<html>"), None);
    }
}
