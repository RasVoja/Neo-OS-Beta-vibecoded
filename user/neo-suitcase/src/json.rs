//! The suitcase's list: one flat JSON object with texts, numbers and lists
//! of texts. Objects inside are stepped over.

struct At<'a> {
    b: &'a [u8],
    i: usize,
}

impl At<'_> {
    fn peek(&mut self) -> Option<u8> {
        while matches!(self.b.get(self.i), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.i += 1;
        }
        self.b.get(self.i).copied()
    }

    fn eat(&mut self, c: u8) -> Option<()> {
        (self.peek()? == c).then(|| self.i += 1)
    }

    fn hex(&mut self) -> Option<u32> {
        let h = self.b.get(self.i..self.i + 4)?;
        self.i += 4;
        u32::from_str_radix(core::str::from_utf8(h).ok()?, 16).ok()
    }

    /// A text into `out` (cut when too long); its length.
    fn string(&mut self, out: &mut [u8]) -> Option<usize> {
        self.eat(b'"')?;
        let mut n = 0;
        let mut put = |c: &[u8]| {
            if n + c.len() <= out.len() {
                out[n..n + c.len()].copy_from_slice(c);
                n += c.len();
            }
        };
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(n),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'n' => put(b"\n"),
                        b't' => put(b"\t"),
                        b'r' | b'b' | b'f' => {}
                        b'u' => {
                            let mut u = self.hex()?;
                            if (0xD800..0xDC00).contains(&u) && self.b.get(self.i..self.i + 2) == Some(b"\\u") {
                                self.i += 2;
                                u = 0x10000 + ((u - 0xD800) << 10) + (self.hex()?.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            let mut t = [0; 4];
                            put(char::from_u32(u).unwrap_or('?').encode_utf8(&mut t).as_bytes());
                        }
                        c => put(&[c]),
                    }
                }
                c => put(&[c]),
            }
        }
    }

    /// Past one value of any kind.
    fn skip(&mut self) -> Option<()> {
        let mut deep = 0i32;
        loop {
            match self.peek()? {
                b'"' => {
                    self.string(&mut [])?;
                }
                b'{' | b'[' => {
                    deep += 1;
                    self.i += 1;
                }
                b'}' | b']' => {
                    deep -= 1;
                    self.i += 1;
                }
                b',' | b':' if deep > 0 => {
                    self.i += 1;
                    continue;
                }
                _ => {
                    let from = self.i;
                    while self.b.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) {
                        self.i += 1;
                    }
                    if self.i == from {
                        return None;
                    }
                }
            }
            if deep <= 0 {
                return Some(());
            }
        }
    }
}

/// Stands on the value of `key` in the outer object.
fn find<'a>(j: &'a str, key: &str) -> Option<At<'a>> {
    let mut a = At { b: j.trim_start_matches('\u{feff}').as_bytes(), i: 0 };
    a.eat(b'{')?;
    let mut name = [0u8; 40];
    loop {
        let n = a.string(&mut name)?;
        a.eat(b':')?;
        if &name[..n] == key.as_bytes() {
            return Some(a);
        }
        a.skip()?;
        a.eat(b',')?;
    }
}

/// The text (or number, as text) of `key`.
pub fn text<'o>(j: &str, key: &str, out: &'o mut [u8]) -> Option<&'o str> {
    let mut a = find(j, key)?;
    let n = if a.peek()? == b'"' {
        a.string(out)?
    } else {
        let from = a.i;
        a.skip()?;
        let t = &a.b[from..a.i];
        if t.first() == Some(&b'[') || t.first() == Some(&b'{') || t == b"null" {
            return None;
        }
        let n = t.len().min(out.len());
        out[..n].copy_from_slice(&t[..n]);
        n
    };
    // A cut in the middle of a letter leaves the letter out.
    let good = core::str::from_utf8(&out[..n]).map_or_else(|e| e.valid_up_to(), |s| s.len());
    core::str::from_utf8(&out[..good]).ok()
}

/// Every text in the list `key`.
pub fn list(j: &str, key: &str, out: &mut [u8], f: &mut dyn FnMut(&str)) {
    let Some(mut a) = find(j, key) else { return };
    if a.eat(b'[').is_none() {
        // PowerShell writes a list of one as a plain text.
        if let Some(t) = text(j, key, out).filter(|t| !t.is_empty()) {
            f(t);
        }
        return;
    }
    while a.peek() == Some(b'"') {
        let Some(n) = a.string(out) else { return };
        if let Ok(t) = core::str::from_utf8(&out[..n]) {
            f(t);
        }
        if a.eat(b',').is_none() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_and_steps_over() {
        let j = r#"{"a":{"b":[1,{"c":"}"}],"x":"no"},"n":-1.5,"t":true,"z":null,"l":["\u0110uro","",
            "\ud83d\ude00"],"one":"alone","x":"yes"}"#;
        let mut b = [0u8; 32];
        assert_eq!(text(j, "x", &mut b), Some("yes"));
        assert_eq!(text(j, "n", &mut b), Some("-1.5"));
        assert_eq!(text(j, "z", &mut b), None);
        assert_eq!(text(j, "a", &mut b), None);
        assert_eq!(text(j, "b", &mut b), None);
        let mut all = String::new();
        list(j, "l", &mut b, &mut |t| all += &format!("<{t}>"));
        list(j, "one", &mut b, &mut |t| all += t);
        assert_eq!(all, "<Đuro><><😀>alone");
        assert_eq!(text("{\"k\":\"ččč\"}", "k", &mut [0; 3]), Some("č"));
    }
}
