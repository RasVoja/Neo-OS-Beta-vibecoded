//! A small XML reader for office files: tags, attributes and text, with
//! the five named entities and numeric ones decoded. No allocation, no
//! validation; what it does not know (comments, `<?...?>`, `<!...>`) it
//! steps over.

/// One piece of an XML document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tok<'a> {
    /// `<name attrs>` or `<name attrs/>` (`empty`).
    Open { name: &'a str, attrs: &'a str, empty: bool },
    /// `</name>`.
    Close(&'a str),
    /// Text between tags, still with its entities.
    Text(&'a str),
}

/// The pieces of `s`, in order; `pos` is where the next one starts.
pub struct Toks<'a> {
    s: &'a str,
    pub pos: usize,
}

impl<'a> Toks<'a> {
    pub fn new(s: &'a str) -> Self {
        Toks { s, pos: 0 }
    }
}

impl<'a> Iterator for Toks<'a> {
    type Item = Tok<'a>;
    fn next(&mut self) -> Option<Tok<'a>> {
        loop {
            let rest = self.s.get(self.pos..)?;
            if rest.is_empty() {
                return None;
            }
            if !rest.starts_with('<') {
                let end = rest.find('<').unwrap_or(rest.len());
                self.pos += end;
                return Some(Tok::Text(&rest[..end]));
            }
            if let Some(r) = rest.strip_prefix("<![CDATA[") {
                let end = r.find("]]>").unwrap_or(r.len());
                self.pos += 9 + end + 3;
                return Some(Tok::Text(&r[..end]));
            }
            if rest.starts_with("<!--") {
                self.pos += rest.find("-->").map_or(rest.len(), |e| e + 3);
                continue;
            }
            if rest.starts_with("<?") || rest.starts_with("<!") {
                self.pos += rest.find('>').map_or(rest.len(), |e| e + 1);
                continue;
            }
            // A tag: its end is the first '>' outside quotes.
            let b = rest.as_bytes();
            let mut q = 0u8;
            let mut end = b.len();
            for (i, &c) in b.iter().enumerate().skip(1) {
                if q != 0 {
                    if c == q {
                        q = 0;
                    }
                } else if c == b'"' || c == b'\'' {
                    q = c;
                } else if c == b'>' {
                    end = i;
                    break;
                }
            }
            self.pos += (end + 1).min(rest.len());
            let inner = &rest[1..end.min(rest.len())];
            if let Some(name) = inner.strip_prefix('/') {
                return Some(Tok::Close(name.trim()));
            }
            let (inner, empty) = match inner.strip_suffix('/') {
                Some(i) => (i, true),
                None => (inner, false),
            };
            let cut = inner.find(|c: char| c.is_ascii_whitespace()).unwrap_or(inner.len());
            return Some(Tok::Open { name: &inner[..cut], attrs: &inner[cut..], empty });
        }
    }
}

/// The value of attribute `key` in `attrs` (still with entities).
pub fn attr<'a>(attrs: &'a str, key: &str) -> Option<&'a str> {
    let b = attrs.as_bytes();
    let mut from = 0;
    while let Some(i) = attrs[from..].find(key) {
        let at = from + i;
        let before_ok = at == 0 || b[at - 1].is_ascii_whitespace();
        let mut j = at + key.len();
        while j < b.len() && b[j].is_ascii_whitespace() {
            j += 1;
        }
        if before_ok && b.get(j) == Some(&b'=') {
            j += 1;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if let Some(&q) = b.get(j) {
                if q == b'"' || q == b'\'' {
                    let v = &attrs[j + 1..];
                    let e = v.find(q as char).unwrap_or(v.len());
                    return Some(&v[..e]);
                }
            }
        }
        from = at + key.len();
    }
    None
}

/// Calls `f` with the decoded pieces of `s` (entities resolved).
pub fn decode(s: &str, mut f: impl FnMut(&str)) {
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        f(&rest[..i]);
        let r = &rest[i..];
        let Some(semi) = r.find(';').filter(|&e| e < 12) else {
            f("&");
            rest = &r[1..];
            continue;
        };
        let ent = &r[1..semi];
        let named = match ent {
            "lt" => Some("<"),
            "gt" => Some(">"),
            "amp" => Some("&"),
            "quot" => Some("\""),
            "apos" => Some("'"),
            _ => None,
        };
        if let Some(t) = named {
            f(t);
        } else if let Some(num) = ent.strip_prefix('#') {
            let v = match num.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok(),
                None => num.parse::<u32>().ok(),
            };
            match v.and_then(char::from_u32) {
                Some(c) => {
                    let mut buf = [0u8; 4];
                    f(c.encode_utf8(&mut buf));
                }
                None => f("\u{FFFD}"),
            }
        } else {
            f(&r[..=semi]);
        }
        rest = &r[semi + 1..];
    }
    f(rest);
}

/// The first element `<tag ...>` whose attribute `key` is `val`, as the
/// slice from its start tag to its end tag (or just the tag when empty).
pub fn element<'a>(xml: &'a str, tag: &str, key: &str, val: &str) -> Option<&'a str> {
    let mut t = Toks::new(xml);
    loop {
        let start = t.pos;
        match t.next()? {
            Tok::Open { name, attrs, empty } if name == tag && attr(attrs, key) == Some(val) => {
                if empty {
                    return Some(&xml[start..t.pos]);
                }
                let after = &xml[t.pos..];
                let mut close = [0u8; 64];
                let n = tag.len() + 3;
                if n > close.len() {
                    return None;
                }
                close[0] = b'<';
                close[1] = b'/';
                close[2..n - 1].copy_from_slice(tag.as_bytes());
                close[n - 1] = b'>';
                let close = core::str::from_utf8(&close[..n]).ok()?;
                let end = after.find(close).map_or(after.len(), |e| e + n);
                return Some(&xml[start..t.pos + end]);
            }
            _ => {}
        }
    }
}

/// True when `tag` appears as a start tag in `xml`.
pub fn has_tag(xml: &str, tag: &str) -> bool {
    Toks::new(xml).any(|t| matches!(t, Tok::Open { name, .. } if name == tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_and_attrs() {
        let x = r#"<?xml version="1.0"?><a x="1 > 2"><b y='q'/>t&amp;u</a>"#;
        let v: [Tok; 4] = {
            let mut t = Toks::new(x);
            [t.next().unwrap(), t.next().unwrap(), t.next().unwrap(), t.next().unwrap()]
        };
        assert_eq!(v[0], Tok::Open { name: "a", attrs: r#" x="1 > 2""#, empty: false });
        assert_eq!(attr(r#" x="1 > 2""#, "x"), Some("1 > 2"));
        assert_eq!(v[1], Tok::Open { name: "b", attrs: " y='q'", empty: true });
        assert_eq!(v[2], Tok::Text("t&amp;u"));
        assert_eq!(v[3], Tok::Close("a"));
        assert_eq!(attr(r#" w:val="1" xw:val="2""#, "w:val"), Some("1"));
        assert_eq!(attr(r#" xw:val="2""#, "w:val"), None);
    }

    #[test]
    fn entities() {
        let mut s = std::string::String::new();
        decode("a&lt;b&#382;&#x10D;&bogus", |p| s.push_str(p));
        assert_eq!(s, "a<bžč&bogus");
    }

    #[test]
    fn find_element() {
        let x = r#"<s:x s:n="A"><i/></s:x><s:x s:n="B"><b/></s:x>"#;
        assert_eq!(element(x, "s:x", "s:n", "B"), Some(r#"<s:x s:n="B"><b/></s:x>"#));
        assert!(element(x, "s:x", "s:n", "C").is_none());
    }
}
