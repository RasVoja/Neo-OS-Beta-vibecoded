//! The chart as a PNG that carries its own text, so a program that opens
//! it again can change the numbers.

use neo_zip::{crc32_update, deflate};

const KEY: &[u8] = b"neo-chart";

/// Bytes `write` needs to work in.
pub const fn room(w: usize, h: usize) -> usize {
    (w * 3 + 1) * h
}

fn put(out: &mut [u8], n: &mut usize, d: &[u8]) -> Option<()> {
    out.get_mut(*n..*n + d.len())?.copy_from_slice(d);
    *n += d.len();
    Some(())
}

fn chunk(out: &mut [u8], n: &mut usize, kind: &[u8; 4], parts: &[&[u8]]) -> Option<()> {
    let len: usize = parts.iter().map(|p| p.len()).sum();
    put(out, n, &(len as u32).to_be_bytes())?;
    put(out, n, kind)?;
    let mut crc = crc32_update(0, kind);
    for p in parts {
        put(out, n, p)?;
        crc = crc32_update(crc, p);
    }
    put(out, n, &crc.to_be_bytes())
}

/// The picture and the text as a PNG file; its length.
pub fn write(px: &[u32], (w, h): (usize, usize), text: &str, work: &mut [u8], out: &mut [u8]) -> Option<usize> {
    let raw = work.get_mut(..room(w, h))?;
    for (y, row) in raw.chunks_exact_mut(w * 3 + 1).enumerate() {
        // Each row against the one over it: flat colours become noughts.
        row[0] = if y == 0 { 0 } else { 2 };
        for x in 0..w {
            let p = px[y * w + x];
            let over = if y == 0 { 0 } else { px[(y - 1) * w + x] };
            for (k, s) in [16, 8, 0].into_iter().enumerate() {
                row[1 + x * 3 + k] = ((p >> s) as u8).wrapping_sub((over >> s) as u8);
            }
        }
    }
    let mut n = 0;
    put(out, &mut n, b"\x89PNG\r\n\x1a\n")?;
    let mut head = [0u8; 13];
    head[..4].copy_from_slice(&(w as u32).to_be_bytes());
    head[4..8].copy_from_slice(&(h as u32).to_be_bytes());
    (head[8], head[9]) = (8, 2);
    chunk(out, &mut n, b"IHDR", &[&head])?;
    chunk(out, &mut n, b"iTXt", &[KEY, &[0, 0, 0, 0, 0], text.as_bytes()])?;
    // The packed rows go straight to their place.
    let at = n + 8;
    let room = out.get_mut(at + 2..)?;
    let packed = deflate::compress(raw, room)?;
    let sum = raw.iter().fold((1u32, 0u32), |(a, b), v| {
        let a = (a + *v as u32) % 65521;
        (a, (b + a) % 65521)
    });
    let len = packed + 6;
    out.get_mut(at..at + 2)?.copy_from_slice(&[0x78, 0x9C]);
    out.get_mut(at + 2 + packed..at + len)?.copy_from_slice(&(sum.1 << 16 | sum.0).to_be_bytes());
    put(out, &mut n, &(len as u32).to_be_bytes())?;
    put(out, &mut n, b"IDAT")?;
    n += len;
    let crc = crc32_update(crc32_update(0, b"IDAT"), &out[at..at + len]);
    put(out, &mut n, &crc.to_be_bytes())?;
    chunk(out, &mut n, b"IEND", &[])?;
    Some(n)
}

/// The chart's text in a PNG `write` made.
pub fn text(d: &[u8]) -> Option<&str> {
    let mut at = 8;
    d.starts_with(b"\x89PNG").then_some(())?;
    loop {
        let n = u32::from_be_bytes(d.get(at..at + 4)?.try_into().ok()?) as usize;
        let kind = d.get(at + 4..at + 8)?;
        let body = d.get(at + 8..at + 8 + n)?;
        if kind == b"iTXt" && body.starts_with(KEY) && body.get(KEY.len()) == Some(&0) {
            return core::str::from_utf8(body.get(KEY.len() + 5..)?).ok();
        }
        if kind == b"IDAT" || kind == b"IEND" {
            return None;
        }
        at += n + 12;
    }
}
