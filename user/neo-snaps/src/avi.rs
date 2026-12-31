//! A film as an AVI file of JPEG pictures (Motion JPEG): written into a
//! buffer picture by picture, and read back.
//!
//! Inspired by: Video for Windows (Microsoft, 1992), whose files every
//! player still opens.

/// Where the pictures start.
const HEAD: usize = 224;

/// Writes a film; `buf` holds the whole file.
pub struct Film<'a> {
    buf: &'a mut [u8],
    at: usize,
    pub frames: usize,
    pub w: usize,
    pub h: usize,
}

fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn get(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
}

impl<'a> Film<'a> {
    /// None when `buf` has no room for anything.
    pub fn new(buf: &'a mut [u8], w: usize, h: usize) -> Option<Film<'a>> {
        (buf.len() > HEAD + 1024).then_some(Film { buf, at: HEAD, frames: 0, w, h })
    }

    /// Goes on with a film that `buf` already holds (`read` knows it).
    pub fn again(buf: &'a mut [u8], len: usize) -> Option<Film<'a>> {
        let old = read(buf.get(..len)?)?;
        let (w, h, frames, end) = (old.w, old.h, old.frames, old.end);
        // Films of other programs have other heads: the pictures move.
        let from = old.first;
        if from < HEAD {
            return None;
        }
        buf.copy_within(from..end, HEAD);
        Some(Film { at: HEAD + end - from, buf, frames, w, h })
    }

    /// Bytes the file has now, with its index.
    pub fn len(&self) -> usize {
        self.at + 8 + 16 * self.frames
    }

    pub fn is_empty(&self) -> bool {
        self.frames == 0
    }

    /// Whether a picture of `n` bytes still fits in a file of `most`.
    pub fn fits(&self, n: usize, most: usize) -> bool {
        self.len() + n + 1 + 8 + 16 <= most.min(self.buf.len())
    }

    /// Room for the next picture: written there, then `added`.
    pub fn room(&mut self) -> &mut [u8] {
        let from = (self.at + 8).min(self.buf.len());
        &mut self.buf[from..]
    }

    /// The picture of `n` bytes written into `room` is the next one.
    pub fn added(&mut self, n: usize) {
        self.buf[self.at..self.at + 4].copy_from_slice(b"00dc");
        put(self.buf, self.at + 4, n as u32);
        self.at += 8 + n;
        if n % 2 == 1 {
            self.buf[self.at] = 0;
            self.at += 1;
        }
        self.frames += 1;
    }

    /// Takes the last picture back.
    pub fn undo(&mut self) -> bool {
        let Some(k) = self.frames.checked_sub(1) else { return false };
        let Some((from, _)) = self.place(k) else { return false };
        (self.at, self.frames) = (from - 8, k);
        true
    }

    fn place(&self, k: usize) -> Option<(usize, usize)> {
        let mut at = HEAD;
        for _ in 0..k {
            let n = get(self.buf, at + 4)?;
            at += 8 + n + (n & 1);
        }
        (at < self.at).then(|| (at + 8, get(self.buf, at + 4).unwrap_or(0)))
    }

    /// Picture `k` (from 0).
    pub fn picture(&self, k: usize) -> Option<&[u8]> {
        let (from, n) = self.place(k).filter(|_| k < self.frames)?;
        self.buf.get(from..from + n)
    }

    /// Writes the head and the index for `fps` pictures a second; the
    /// file's length. The film can go on afterwards.
    pub fn finish(&mut self, fps: u32) -> usize {
        let fps = fps.max(1);
        let (end, frames) = (self.at, self.frames as u32);
        let mut largest = 0;
        let mut at = HEAD;
        put(self.buf, end + 4, 16 * frames);
        self.buf[end..end + 4].copy_from_slice(b"idx1");
        for k in 0..self.frames {
            let n = get(self.buf, at + 4).unwrap_or(0);
            let i = end + 8 + 16 * k;
            self.buf[i..i + 4].copy_from_slice(b"00dc");
            put(self.buf, i + 4, 0x10);
            // From the word "movi".
            put(self.buf, i + 8, (at - HEAD + 4) as u32);
            put(self.buf, i + 12, n as u32);
            largest = largest.max(n as u32);
            at += 8 + n + (n & 1);
        }
        let len = end + 8 + 16 * self.frames;
        let b = &mut self.buf[..HEAD];
        b.fill(0);
        for (at, word) in [
            (0, b"RIFF"),
            (8, b"AVI "),
            (12, b"LIST"),
            (20, b"hdrl"),
            (24, b"avih"),
            (88, b"LIST"),
            (96, b"strl"),
            (100, b"strh"),
            (108, b"vids"),
            (112, b"MJPG"),
            (164, b"strf"),
            (188, b"MJPG"),
            (212, b"LIST"),
            (220, b"movi"),
        ] {
            b[at..at + 4].copy_from_slice(word);
        }
        let (w, h) = (self.w as u32, self.h as u32);
        for (at, v) in [
            (4, len as u32 - 8),
            (16, 192),
            (28, 56),
            // avih: us a picture, bytes a second, flags (an index), …
            (32, 1_000_000 / fps),
            (36, largest * fps),
            (44, 0x10),
            (48, frames),
            (56, 1),
            (60, largest),
            (64, w),
            (68, h),
            (92, 116),
            (104, 56),
            // strh: scale 1, rate fps, length, buffer, quality.
            (128, 1),
            (132, fps),
            (140, frames),
            (144, largest),
            (148, u32::MAX),
            (160, w | h << 16),
            (168, 40),
            // strf: a BITMAPINFOHEADER.
            (172, 40),
            (176, w),
            (180, h),
            (184, 1 | 24 << 16),
            (192, w * h * 3),
            (216, (end - HEAD + 4) as u32),
        ] {
            put(b, at, v);
        }
        len
    }
}

/// A film that was read: its size, how many pictures a second, and where
/// its pictures are.
pub struct Old {
    pub w: usize,
    pub h: usize,
    pub fps: u32,
    pub frames: usize,
    first: usize,
    end: usize,
}

/// Reads an AVI file whose pictures are JPEG, one stream of them.
pub fn read(b: &[u8]) -> Option<Old> {
    if b.get(..4)? != b"RIFF" || b.get(8..12)? != b"AVI " {
        return None;
    }
    let mut old = Old { w: 0, h: 0, fps: 0, frames: 0, first: 0, end: 0 };
    let mut at = 12;
    while at + 8 <= b.len() {
        let n = get(b, at + 4)?;
        match &b[at..at + 4] {
            // Into the lists; the pictures' own list ends the search.
            b"LIST" if b.get(at + 8..at + 12)? == b"movi" => {
                (old.first, old.end) = (at + 12, (at + 8 + n).min(b.len()));
                break;
            }
            b"LIST" => {
                at += 12;
                continue;
            }
            b"avih" => {
                old.fps = (1_000_000 / get(b, at + 8)?.max(1)) as u32;
                (old.w, old.h) = (get(b, at + 40)?, get(b, at + 44)?);
            }
            b"strh" if b.get(at + 8..at + 12)? == b"vids" => {
                if !b.get(at + 12..at + 16)?.eq_ignore_ascii_case(b"MJPG") {
                    return None;
                }
                let (scale, rate) = (get(b, at + 28)?, get(b, at + 32)?);
                old.fps = (rate / scale.max(1)) as u32;
            }
            _ => {}
        }
        at += 8 + n + (n & 1);
    }
    let mut at = old.first;
    while old.first > 0 && at + 8 <= old.end {
        let n = get(b, at + 4)?;
        // Sound between the pictures: not one of ours.
        if &b[at..at + 4] != b"00dc" || at + 8 + n > b.len() {
            return None;
        }
        old.frames += 1;
        at += 8 + n + (n & 1);
    }
    (old.frames > 0 && old.w > 0 && old.h > 0 && old.fps > 0).then_some(old)
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;

    #[test]
    fn a_film_there_and_back() {
        let pics: [&[u8]; 2] = [
            include_bytes!("../../../scripts/webcam/view-1.jpg"),
            include_bytes!("../../../scripts/webcam/view-2.jpg"),
        ];
        let mut buf = std::vec![0u8; 400_000];
        let mut f = Film::new(&mut buf, 320, 240).unwrap();
        for k in 0..12 {
            let p = pics[k % 2];
            assert!(f.fits(p.len(), 400_000));
            f.room()[..p.len()].copy_from_slice(p);
            f.added(p.len());
        }
        assert!(f.undo() && f.undo());
        assert_eq!(f.picture(9), Some(pics[1]));
        assert_eq!(f.picture(10), None);
        assert!(!f.fits(9000, f.len() + 9000));
        let n = f.finish(5);
        assert_eq!(n, f.len());
        std::fs::write("/tmp/film.avi", &buf[..n]).ok();
        let old = read(&buf[..n]).unwrap();
        assert_eq!((old.w, old.h, old.fps, old.frames), (320, 240, 5, 10));
        // And on with it.
        let mut g = Film::again(&mut buf, n).unwrap();
        assert_eq!((g.frames, g.picture(9)), (10, Some(pics[1])));
        g.room()[..pics[0].len()].copy_from_slice(pics[0]);
        g.added(pics[0].len());
        let n = g.finish(10);
        assert_eq!(read(&buf[..n]).unwrap().frames, 11);
        for cut in [0, 11, 30, 100, 223, 300] {
            let _ = read(&buf[..cut]);
        }
    }
}
