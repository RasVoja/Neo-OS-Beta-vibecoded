//! One value from a Windows registry file. The file is a chain of cells
//! after a 4096-byte head; a key's cell (`nk`) points to a list of its keys
//! (`lf`, `lh`, `li`, `ri`) and of its values (`vk`). Only what a path asks
//! for is read, and every step checks what it got.

const HEAD: u32 = 0x1000;
/// More keys or values than this under one key is a damaged file.
const MOST: usize = 4096;

pub struct Hive<'a> {
    read: &'a mut dyn FnMut(u32, &mut [u8]) -> usize,
    root: u32,
}

fn u16_at(b: &[u8], i: usize) -> u32 {
    u16::from_le_bytes([b[i], b[i + 1]]) as u32
}
fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// Whether a name in the file (one byte a letter, or UTF-16) is `want`,
/// which is ASCII.
fn same(name: &[u8], narrow: bool, want: &str) -> bool {
    if narrow {
        name.eq_ignore_ascii_case(want.as_bytes())
    } else {
        name.len() == want.len() * 2
            && want.bytes().enumerate().all(|(i, w)| name[2 * i + 1] == 0 && name[2 * i].eq_ignore_ascii_case(&w))
    }
}

impl<'a> Hive<'a> {
    pub fn open(read: &'a mut dyn FnMut(u32, &mut [u8]) -> usize) -> Option<Hive<'a>> {
        let mut h = [0u8; 48];
        if read(0, &mut h) != h.len() || &h[..4] != b"regf" {
            return None;
        }
        Some(Hive { root: u32_at(&h, 36), read })
    }

    /// The start of the cell at `at`, past its size.
    fn cell(&mut self, at: u32, to: &mut [u8]) -> Option<()> {
        let n = (self.read)(at.checked_add(HEAD + 4)?, to);
        let n = n.min(to.len());
        to[n..].fill(0);
        (at != u32::MAX && n >= 4).then_some(())
    }

    /// The key at `path` (parts with `\`), from the root.
    pub fn key(&mut self, path: &str) -> Option<u32> {
        let mut at = self.root;
        for part in path.split('\\') {
            let mut k = [0u8; 76];
            self.cell(at, &mut k)?;
            if &k[..2] != b"nk" {
                return None;
            }
            if u32_at(&k, 20) == 0 {
                return None;
            }
            at = self.child(u32_at(&k, 28), part, true)?;
        }
        Some(at)
    }

    fn child(&mut self, list: u32, name: &str, top: bool) -> Option<u32> {
        let mut h = [0u8; 4];
        self.cell(list, &mut h)?;
        let n = (u16_at(&h, 2) as usize).min(MOST);
        let step = if matches!(&h[..2], b"lf" | b"lh") { 8 } else { 4 };
        for k in 0..n as u32 {
            let mut e = [0u8; 4];
            self.cell(list.checked_add(4 + k * step)?, &mut e)?;
            let to = u32_at(&e, 0);
            match &h[..2] {
                b"ri" if top => {
                    if let Some(k) = self.child(to, name, false) {
                        return Some(k);
                    }
                }
                b"lf" | b"lh" | b"li" => {
                    let mut key = [0u8; 76 + 128];
                    self.cell(to, &mut key)?;
                    let len = (u16_at(&key, 72) as usize).min(128);
                    if &key[..2] == b"nk" && same(&key[76..76 + len], u16_at(&key, 2) & 0x20 != 0, name) {
                        return Some(to);
                    }
                }
                _ => return None,
            }
        }
        None
    }

    /// The bytes of value `name` of `key`: how many.
    fn value(&mut self, key: u32, name: &str, out: &mut [u8]) -> Option<usize> {
        let mut k = [0u8; 44];
        self.cell(key, &mut k)?;
        let (n, list) = ((u32_at(&k, 36) as usize).min(MOST), u32_at(&k, 40));
        for i in 0..n as u32 {
            let mut e = [0u8; 4];
            self.cell(list.checked_add(i * 4)?, &mut e)?;
            let mut v = [0u8; 20 + 96];
            self.cell(u32_at(&e, 0), &mut v)?;
            let len = (u16_at(&v, 2) as usize).min(96);
            if &v[..2] != b"vk" || !same(&v[20..20 + len], u16_at(&v, 16) & 1 != 0, name) {
                continue;
            }
            let size = u32_at(&v, 4);
            // Four bytes or fewer lie in place of the pointer.
            if size & 0x8000_0000 != 0 {
                let n = ((size & 0x7FFF_FFFF) as usize).min(4).min(out.len());
                out[..n].copy_from_slice(&v[8..8 + n]);
                return Some(n);
            }
            let n = (size as usize).min(out.len());
            let got = (self.read)(u32_at(&v, 8).checked_add(HEAD + 4)?, &mut out[..n]);
            return (got == n).then_some(n);
        }
        None
    }

    pub fn number(&mut self, key: u32, name: &str) -> Option<u32> {
        let mut b = [0u8; 4];
        (self.value(key, name, &mut b)? == 4).then(|| u32::from_le_bytes(b))
    }

    /// A text value (UTF-16 in the file) as UTF-8, empty ones left out.
    pub fn text<'o>(&mut self, key: u32, name: &str, out: &'o mut [u8]) -> Option<&'o str> {
        let mut w = [0u8; 240];
        let n = self.value(key, name, &mut w)?;
        let units = w[..n].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|u| *u != 0);
        let mut at = 0;
        for c in char::decode_utf16(units) {
            let c = c.unwrap_or('?');
            if at + c.len_utf8() > out.len() {
                break;
            }
            at += c.encode_utf8(&mut out[at..]).len();
        }
        core::str::from_utf8(&out[..at]).ok().filter(|t| !t.is_empty())
    }
}
