//! Step 1531: how the FLAC, Vorbis and Opus decoders read: from any place
//! of a file, a small piece at a time, through whatever the program has
//! (a Neo DOS file, bytes in memory).

/// Bytes of a file from a place in it.
pub trait Source {
    /// Fills `buf` from byte `at`; how many came, 0 at the end.
    fn read(&mut self, at: u64, buf: &mut [u8]) -> usize;
}

impl Source for &[u8] {
    fn read(&mut self, at: u64, buf: &mut [u8]) -> usize {
        let from = (at as usize).min(self.len());
        let n = buf.len().min(self.len() - from);
        buf[..n].copy_from_slice(&self[from..from + n]);
        n
    }
}

const PIECE: usize = 8192;

/// A reading place with a few kilobytes read ahead.
pub struct Feed {
    buf: [u8; PIECE],
    /// Where `buf` starts in the file.
    from: u64,
    len: usize,
    at: usize,
}

impl Feed {
    pub const fn new() -> Feed {
        Feed { buf: [0; PIECE], from: 0, len: 0, at: 0 }
    }

    /// The place of the next byte.
    pub fn place(&self) -> u64 {
        self.from + self.at as u64
    }

    pub fn go(&mut self, to: u64) {
        if to >= self.from && to <= self.from + self.len as u64 {
            self.at = (to - self.from) as usize;
        } else {
            (self.from, self.len, self.at) = (to, 0, 0);
        }
    }

    /// Another file: nothing read is of use any more.
    pub fn forget(&mut self) {
        (self.from, self.len, self.at) = (0, 0, 0);
    }

    pub fn byte(&mut self, s: &mut dyn Source) -> Option<u8> {
        if self.at >= self.len {
            self.from += self.len as u64;
            self.at = 0;
            self.len = s.read(self.from, &mut self.buf).min(PIECE);
            if self.len == 0 {
                return None;
            }
        }
        let b = self.buf[self.at];
        self.at += 1;
        Some(b)
    }

    /// Fills `out`; false when the file ends first.
    pub fn fill(&mut self, s: &mut dyn Source, out: &mut [u8]) -> bool {
        for o in out.iter_mut() {
            match self.byte(s) {
                Some(b) => *o = b,
                None => return false,
            }
        }
        true
    }
}

impl Default for Feed {
    fn default() -> Self {
        Feed::new()
    }
}

/// What a file says about itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub rate: u32,
    pub channels: u32,
    /// Bits a sample; 16 for the formats that do not say.
    pub bits: u32,
    /// Frames in all (0: the file does not say).
    pub total: u64,
}

impl Info {
    pub fn ms(&self) -> u64 {
        self.total * 1000 / self.rate.max(1) as u64
    }
}
