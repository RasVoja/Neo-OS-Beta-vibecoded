//! QOI written band by band (the format `GRAB` saves and the desk and
//! the Drawer show), so a JPEG becomes a picture Neo shows everywhere.
//! Inspired by: QOI (Dominic Szablewski, 2021).

pub struct QoiWriter<'a> {
    out: &'a mut [u8],
    pub len: usize,
    index: [u32; 64],
    prev: u32,
    run: u8,
    full: bool,
}

fn hash(p: u32) -> usize {
    let (r, g, b) = ((p >> 16) & 255, (p >> 8) & 255, p & 255);
    ((r * 3 + g * 5 + b * 7 + 255 * 11) % 64) as usize
}

impl<'a> QoiWriter<'a> {
    /// The header for `w` x `h` (RGB, sRGB).
    pub fn new(out: &'a mut [u8], w: u32, h: u32) -> QoiWriter<'a> {
        let mut q = QoiWriter { out, len: 0, index: [0; 64], prev: 0, run: 0, full: false };
        q.put(b"qoif");
        q.put(&w.to_be_bytes());
        q.put(&h.to_be_bytes());
        q.put(&[3, 0]);
        q
    }
    fn put(&mut self, b: &[u8]) {
        if self.len + b.len() > self.out.len() {
            self.full = true;
            return;
        }
        self.out[self.len..self.len + b.len()].copy_from_slice(b);
        self.len += b.len();
    }
    /// One pixel 0xRRGGBB, in order.
    pub fn pixel(&mut self, p: u32) {
        let p = p & 0xFF_FFFF;
        if p == self.prev {
            self.run += 1;
            if self.run == 62 {
                self.put(&[0xC0 | 61]);
                self.run = 0;
            }
            return;
        }
        if self.run > 0 {
            let r = self.run;
            self.put(&[0xC0 | (r - 1)]);
            self.run = 0;
        }
        let i = hash(p);
        if self.index[i] == p && p != 0 {
            self.put(&[i as u8]);
        } else {
            self.index[i] = p;
            let d = |s: u32| (((p >> s) & 255) as i32 - ((self.prev >> s) & 255) as i32) as i8 as i32;
            let (dr, dg, db) = (d(16), d(8), d(0));
            if (-2..2).contains(&dr) && (-2..2).contains(&dg) && (-2..2).contains(&db) {
                self.put(&[0x40 | ((dr + 2) << 4 | (dg + 2) << 2 | (db + 2)) as u8]);
            } else if (-32..32).contains(&dg) && (-8..8).contains(&(dr - dg)) && (-8..8).contains(&(db - dg)) {
                self.put(&[0x80 | (dg + 32) as u8, ((dr - dg + 8) << 4 | (db - dg + 8)) as u8]);
            } else {
                self.put(&[0xFE, (p >> 16) as u8, (p >> 8) as u8, p as u8]);
            }
        }
        self.prev = p;
    }
    /// Ends the picture; None if it did not fit.
    pub fn finish(mut self) -> Option<usize> {
        if self.run > 0 {
            let r = self.run;
            self.put(&[0xC0 | (r - 1)]);
        }
        self.put(&[0, 0, 0, 0, 0, 0, 0, 1]);
        (!self.full).then_some(self.len)
    }
}
