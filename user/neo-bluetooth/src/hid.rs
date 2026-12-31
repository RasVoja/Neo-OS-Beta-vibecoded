//! Reports of keyboards, mice and game pads (USB HID 1.11, which
//! Bluetooth uses as it is): what a device's report descriptor says, and
//! events out of its reports.

/// What a wireless device did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// A key by its code in neo-keys, down or up.
    Key { code: u16, down: bool },
    /// Movement right and down, the buttons held (1 left, 2 right,
    /// 4 middle, …) and the wheel (up is positive).
    Mouse { x: i32, y: i32, buttons: u16, wheel: i32 },
    /// A volume, mute or player key, by its Consumer usage.
    Media { usage: u16, down: bool },
    /// A game pad: buttons, the two sticks (-127 to 127) and the cross
    /// (0 to 7 clockwise from up, 15 let go).
    Pad { buttons: u32, axes: [i8; 4], cross: u8 },
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Field {
    report: u8,
    /// Of the first item, in bits after the report's number.
    at: u16,
    bits: u8,
    count: u16,
    page: u16,
    /// The usage of the first item (of value `min` for an array).
    usage: u16,
    min: i32,
    max: i32,
    /// The values are usages (a list of held keys), not one bit each.
    array: bool,
    pad: bool,
}

const FIELDS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Map {
    fields: [Field; FIELDS],
    n: usize,
    /// Reports start with their number.
    pub numbered: bool,
}

impl Default for Map {
    fn default() -> Self {
        Map { fields: [Field::default(); FIELDS], n: 0, numbered: false }
    }
}

const KEYS: u16 = 7;
const BUTTONS: u16 = 9;
const DESKTOP: u16 = 1;
const CONSUMER: u16 = 12;

impl Map {
    /// Reads a report descriptor. Input fields nobody uses are left out.
    pub fn parse(d: &[u8]) -> Map {
        #[derive(Clone, Copy, Default)]
        struct Global {
            page: u16,
            min: i32,
            max: i32,
            bits: u8,
            count: u16,
            report: u8,
        }
        let mut m = Map::default();
        let (mut g, mut saved) = (Global::default(), [Global::default(); 4]);
        let mut depth = 0;
        let mut usages = [(0u16, 0u16); 16];
        let (mut n_usages, mut low, mut high) = (0, None, None);
        // Where the next field of each report starts.
        let mut ends = [(0u8, 0u16); 16];
        let mut n_ends = 0;
        // The top collection is a joystick or a game pad.
        let (mut level, mut pad) = (0, false);
        let mut i = 0;
        while i < d.len() {
            let head = d[i];
            if head == 0xFE {
                // A long item: nobody defined one.
                i += 3 + d.get(i + 1).copied().unwrap_or(0) as usize;
                continue;
            }
            let size = [0, 1, 2, 4][(head & 3) as usize];
            let Some(data) = d.get(i + 1..i + 1 + size) else { break };
            i += 1 + size;
            let raw = data.iter().rev().fold(0u32, |v, &b| v << 8 | b as u32);
            let signed = match size {
                1 => raw as u8 as i8 as i32,
                2 => raw as u16 as i16 as i32,
                _ => raw as i32,
            };
            // A four-byte usage brings its page along.
            let usage = if size == 4 { ((raw >> 16) as u16, raw as u16) } else { (g.page, raw as u16) };
            match head & 0xFC {
                0x04 => g.page = raw as u16,
                0x14 => g.min = signed,
                0x24 => g.max = if signed < g.min { raw as i32 } else { signed },
                0x74 => g.bits = raw.min(32) as u8,
                0x84 => {
                    g.report = raw as u8;
                    m.numbered = true;
                }
                0x94 => g.count = raw.min(1024) as u16,
                0xA4 if depth < saved.len() => {
                    saved[depth] = g;
                    depth += 1;
                }
                0xB4 if depth > 0 => {
                    depth -= 1;
                    g = saved[depth];
                }
                0x08 if n_usages < usages.len() => {
                    usages[n_usages] = usage;
                    n_usages += 1;
                }
                0x18 => low = Some(usage),
                0x28 => high = Some(usage),
                0xA0 => {
                    if level == 0 {
                        pad = n_usages > 0 && usages[0].0 == DESKTOP && matches!(usages[0].1, 4 | 5);
                    }
                    level += 1;
                }
                0xC0 => level = (level - 1i32).max(0),
                0x80 => {
                    let k = match ends[..n_ends].iter().position(|e| e.0 == g.report) {
                        Some(k) => k,
                        None if n_ends < ends.len() => {
                            ends[n_ends] = (g.report, 0);
                            n_ends += 1;
                            n_ends - 1
                        }
                        None => break,
                    };
                    let at = ends[k].1;
                    ends[k].1 = at.saturating_add(g.bits as u16 * g.count);
                    let array = raw & 2 == 0;
                    let f = Field {
                        report: g.report,
                        at,
                        bits: g.bits,
                        count: g.count,
                        page: g.page,
                        usage: 0,
                        min: g.min,
                        max: g.max,
                        array,
                        pad,
                    };
                    if raw & 1 != 0 || g.bits == 0 {
                        // Constant: filling.
                    } else if let (Some(lo), true) = (low, n_usages == 0) {
                        let count = match high {
                            Some(h) if !array => g.count.min(h.1.saturating_sub(lo.1).saturating_add(1)),
                            _ => g.count,
                        };
                        m.keep(Field { page: lo.0, usage: lo.1, count, ..f });
                    } else if array {
                        // An array of single usages; only a run of them is
                        // of any use (the first usage names the run).
                        if n_usages > 0 {
                            m.keep(Field { page: usages[0].0, usage: usages[0].1, ..f });
                        }
                    } else {
                        for c in 0..g.count {
                            // The last usage goes on for the items left.
                            let Some(u) = usages[..n_usages].get(c as usize) else { break };
                            m.keep(Field { page: u.0, usage: u.1, at: at + c * g.bits as u16, count: 1, ..f });
                        }
                    }
                }
                _ => {}
            }
            // Main items use up the local ones.
            if head & 0x0C == 0 {
                (n_usages, low, high) = (0, None, None);
            }
        }
        m
    }

    fn keep(&mut self, f: Field) {
        let of_use = match f.page {
            KEYS | BUTTONS | CONSUMER => true,
            DESKTOP => matches!(f.usage, 0x30..=0x39),
            _ => false,
        };
        if of_use && self.n < FIELDS {
            self.fields[self.n] = f;
            self.n += 1;
        }
    }

    fn all(&self) -> &[Field] {
        &self.fields[..self.n]
    }

    pub fn keyboard(&self) -> bool {
        self.all().iter().any(|f| f.page == KEYS && !f.pad && f.count > 5)
    }

    pub fn mouse(&self) -> bool {
        self.all().iter().any(|f| f.page == DESKTOP && f.usage == 0x30 && !f.pad)
    }

    pub fn pad(&self) -> bool {
        self.all().iter().any(|f| f.pad && f.page == DESKTOP)
    }
}

fn value(data: &[u8], at: usize, bits: u8, signed: bool) -> i32 {
    let mut v = 0u32;
    for k in 0..bits as usize {
        let bit = at + k;
        if let Some(b) = data.get(bit / 8) {
            v |= (b >> (bit % 8) as u8 & 1) as u32 * (1 << k);
        }
    }
    if signed && bits < 32 && v >> (bits - 1) & 1 != 0 {
        v |= u32::MAX << bits;
    }
    v as i32
}

/// What a device holds down now.
#[derive(Clone, Copy, Default, Debug)]
pub struct Held {
    keys: [u64; 4],
    media: [u16; 4],
    buttons: u16,
}

impl Held {
    /// One report (`number` 0 for a device that does not number them).
    pub fn report(&mut self, map: &Map, number: u8, data: &[u8], mut say: impl FnMut(Input)) {
        let (mut keys, mut has_keys, mut rolled) = ([0u64; 4], false, false);
        let (mut media, mut n_media, mut has_media) = ([0u16; 4], 0, false);
        let (mut x, mut y, mut wheel, mut buttons) = (0, 0, 0, 0u16);
        let (mut has_mouse, mut has_buttons) = (false, false);
        let (mut pad, mut pad_buttons, mut axes, mut cross) = (false, 0u32, [0i8; 4], 15u8);
        for f in map.all().iter().filter(|f| f.report == number) {
            let end = f.at as usize + f.bits as usize * f.count as usize;
            if f.at as usize / 8 >= data.len() {
                continue;
            }
            let get = |k: u16| value(data, f.at as usize + (k * f.bits as u16) as usize, f.bits, f.min < 0);
            let short = end > data.len() * 8;
            let mut held = |usage: u16| match f.page {
                KEYS if usage < 256 => keys[usage as usize / 64] |= 1 << (usage % 64),
                CONSUMER if usage != 0 && n_media < media.len() => {
                    media[n_media] = usage;
                    n_media += 1;
                }
                BUTTONS if f.pad && (1..=32).contains(&usage) => pad_buttons |= 1 << (usage - 1),
                BUTTONS if (1..=16).contains(&usage) => buttons |= 1 << (usage - 1),
                _ => {}
            };
            match f.page {
                KEYS => has_keys = true,
                CONSUMER => has_media = true,
                BUTTONS if f.pad => pad = true,
                BUTTONS => has_buttons = true,
                _ => {}
            }
            if f.page != DESKTOP {
                for k in 0..f.count {
                    if short && f.at as usize + (k as usize + 1) * f.bits as usize > data.len() * 8 {
                        break;
                    }
                    let v = get(k);
                    if f.array {
                        // 1 to 3 in a list of keys: too many are held at once.
                        if f.page == KEYS && matches!(v, 1..=3) && f.usage as i32 + v - f.min <= 3 {
                            rolled = true;
                        } else if v >= f.min && v <= f.max && (v != 0 || f.min != 0) {
                            held((f.usage as i32 + v - f.min) as u16);
                        }
                    } else if v != 0 {
                        held(f.usage.wrapping_add(k));
                    }
                }
            } else if f.pad {
                pad = true;
                let v = get(0);
                if f.usage == 0x39 {
                    cross = if v >= f.min && v <= f.max {
                        ((v - f.min) * 8 / (f.max - f.min + 1).max(1)) as u8
                    } else {
                        15
                    };
                } else if let Some(k) = [0x30, 0x31, 0x32, 0x35].iter().position(|&u| u == f.usage) {
                    let span = (f.max as i64 - f.min as i64).max(1);
                    axes[k] = ((v as i64 - f.min as i64) * 254 / span - 127).clamp(-127, 127) as i8;
                }
            } else {
                match f.usage {
                    0x30 => (x, has_mouse) = (get(0), true),
                    0x31 => (y, has_mouse) = (get(0), true),
                    0x38 => (wheel, has_mouse) = (get(0), true),
                    _ => {}
                }
            }
        }
        if has_keys && !rolled {
            for (up, set) in [(true, &self.keys), (false, &keys)] {
                let other = if up { &keys } else { &self.keys };
                for u in (0..256usize).filter(|u| set[u / 64] & !other[u / 64] & 1 << (u % 64) != 0) {
                    if let Some(code) = key_code(u as u8) {
                        say(Input::Key { code, down: !up });
                    }
                }
            }
            self.keys = keys;
        }
        if has_media {
            for u in self.media.into_iter().filter(|&u| u != 0 && !media.contains(&u)) {
                say(Input::Media { usage: u, down: false });
            }
            for u in media.into_iter().filter(|&u| u != 0 && !self.media.contains(&u)) {
                say(Input::Media { usage: u, down: true });
            }
            self.media = media;
        }
        if has_mouse || has_buttons {
            if !has_buttons {
                buttons = self.buttons;
            }
            self.buttons = buttons;
            say(Input::Mouse { x, y, buttons, wheel });
        }
        if pad {
            say(Input::Pad { buttons: pad_buttons, axes, cross });
        }
    }

    /// The device went away: whatever it held is let go.
    pub fn let_go(&mut self, mut say: impl FnMut(Input)) {
        for u in (0..256usize).filter(|u| self.keys[u / 64] & 1 << (u % 64) != 0) {
            if let Some(code) = key_code(u as u8) {
                say(Input::Key { code, down: false });
            }
        }
        for u in self.media.into_iter().filter(|&u| u != 0) {
            say(Input::Media { usage: u, down: false });
        }
        if self.buttons != 0 {
            say(Input::Mouse { x: 0, y: 0, buttons: 0, wheel: 0 });
        }
        *self = Held::default();
    }
}

/// A HID keyboard usage as the key code neo-keys reads.
pub fn key_code(u: u8) -> Option<u16> {
    const LETTERS: [u8; 26] =
        [30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44];
    // From 0x28 (Enter) to 0x65 (Menu); 0: no such key in Neo.
    const REST: [u8; 62] = [
        28, 1, 14, 15, 57, 12, 13, 26, 27, 43, 43, 39, 40, 41, 51, 52, 53, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68,
        87, 88, 0, 0, 0, 0, 102, 104, 111, 107, 109, 106, 105, 108, 103, 0, 98, 55, 74, 78, 96, 79, 80, 81, 75, 76, 77,
        71, 72, 73, 82, 83, 86, 127,
    ];
    const MODIFIERS: [u8; 8] = [29, 42, 56, 125, 97, 54, 100, 126];
    let code = match u {
        0x04..=0x1D => LETTERS[u as usize - 0x04],
        0x1E..=0x27 => u - 0x1E + 2,
        0x28..=0x65 => REST[u as usize - 0x28],
        0xE0..=0xE7 => MODIFIERS[u as usize - 0xE0],
        _ => 0,
    };
    (code != 0).then_some(code as u16)
}

/// The boot protocol's layouts, for a device whose own descriptor could
/// not be read: report 1 a keyboard, 2 a mouse.
pub const BOOT: &[u8] = &[
    5, 1, 9, 6, 0xA1, 1, 0x85, 1, 5, 7, 0x19, 0xE0, 0x29, 0xE7, 0x15, 0, 0x25, 1, 0x75, 1, 0x95, 8, 0x81, 2, 0x75, 8,
    0x95, 1, 0x81, 1, 0x95, 6, 0x75, 8, 0x15, 0, 0x26, 0xFF, 0, 0x19, 0, 0x29, 0xFF, 0x81, 0, 0xC0, 5, 1, 9, 2, 0xA1,
    1, 0x85, 2, 5, 9, 0x19, 1, 0x29, 3, 0x15, 0, 0x25, 1, 0x75, 1, 0x95, 3, 0x81, 2, 0x75, 5, 0x95, 1, 0x81, 1, 5, 1,
    9, 0x30, 9, 0x31, 9, 0x38, 0x15, 0x81, 0x25, 0x7F, 0x75, 8, 0x95, 3, 0x81, 6, 0xC0,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn run(m: &Map, h: &mut Held, id: u8, d: &[u8]) -> Vec<Input> {
        let mut v = Vec::new();
        h.report(m, id, d, |e| v.push(e));
        v
    }

    #[test]
    fn a_keyboard_and_a_mouse() {
        let m = Map::parse(BOOT);
        assert!(m.keyboard() && m.mouse() && m.numbered && !m.pad());
        let mut h = Held::default();
        let k = |code, down| Input::Key { code, down };
        assert_eq!(run(&m, &mut h, 1, &[2, 0, 4, 0, 0, 0, 0, 0]), [k(30, true), k(42, true)]);
        assert_eq!(run(&m, &mut h, 1, &[0, 0, 4, 5, 0, 0, 0, 0]), [k(42, false), k(48, true)]);
        // Too many keys at once: what was held stays held.
        assert_eq!(run(&m, &mut h, 1, &[0, 0, 1, 1, 1, 1, 1, 1]), []);
        assert_eq!(run(&m, &mut h, 2, &[1, 0xFE, 5, 1]), [Input::Mouse { x: -2, y: 5, buttons: 1, wheel: 1 }]);
        let mut v = Vec::new();
        h.let_go(|e| v.push(e));
        assert_eq!(v, [k(30, false), k(48, false), Input::Mouse { x: 0, y: 0, buttons: 0, wheel: 0 }]);
    }

    /// 12-bit movement and keys as bits, as many wireless ones have.
    #[test]
    fn odd_sizes() {
        let m = Map::parse(&[
            5, 1, 9, 2, 0xA1, 1, 5, 9, 0x19, 1, 0x29, 8, 0x15, 0, 0x25, 1, 0x75, 1, 0x95, 8, 0x81, 2, 5, 1, 9, 0x30, 9,
            0x31, 0x16, 1, 0xF8, 0x26, 0xFF, 7, 0x75, 12, 0x95, 2, 0x81, 6, 0xC0,
        ]);
        assert!(!m.numbered);
        assert_eq!(
            run(&m, &mut Held::default(), 0, &[0, 0xFF, 0x4F, 0x00]),
            [Input::Mouse { x: -1, y: 4, buttons: 0, wheel: 0 }]
        );
        let m = Map::parse(&[5, 7, 9, 6, 0xA1, 1, 0x19, 0, 0x29, 0x67, 0x15, 0, 0x25, 1, 0x75, 1, 0x95, 0x68, 0x81, 2]);
        let mut d = [0u8; 13];
        d[0] = 0x10;
        d[0x28 / 8] |= 1;
        let got = run(&m, &mut Held::default(), 0, &d);
        assert_eq!(got, [Input::Key { code: 30, down: true }, Input::Key { code: 28, down: true }]);
    }

    #[test]
    fn a_game_pad_and_media_keys() {
        let m = Map::parse(&[
            5, 1, 9, 5, 0xA1, 1, 0x85, 3, 9, 0x30, 9, 0x31, 9, 0x32, 9, 0x35, 0x15, 0, 0x26, 0xFF, 0, 0x75, 8, 0x95, 4,
            0x81, 2, 9, 0x39, 0x15, 0, 0x25, 7, 0x75, 4, 0x95, 1, 0x81, 0x42, 5, 9, 0x19, 1, 0x29, 12, 0x25, 1, 0x75,
            1, 0x95, 12, 0x81, 2, 0xC0, 5, 12, 9, 1, 0xA1, 1, 0x85, 4, 0x19, 0, 0x2A, 0x3C, 2, 0x26, 0x3C, 2, 0x75, 16,
            0x95, 1, 0x81, 0, 0xC0,
        ]);
        assert!(m.pad() && !m.mouse() && !m.keyboard());
        let mut h = Held::default();
        assert_eq!(
            run(&m, &mut h, 3, &[0, 255, 127, 127, 0x12, 0x80]),
            [Input::Pad { buttons: 0x801, axes: [-127, 127, -1, -1], cross: 2 }]
        );
        assert_eq!(run(&m, &mut h, 4, &[0xE9, 0]), [Input::Media { usage: 0xE9, down: true }]);
        assert_eq!(run(&m, &mut h, 4, &[0, 0]), [Input::Media { usage: 0xE9, down: false }]);
    }

    /// Broken descriptors and reports never go past their end.
    #[test]
    fn nonsense() {
        let mut x = 1u32;
        for _ in 0..3000 {
            let d: Vec<u8> = (0..60)
                .map(|_| {
                    x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                    (x >> 16) as u8
                })
                .collect();
            let m = Map::parse(&d);
            let mut h = Held::default();
            for id in 0..4 {
                run(&m, &mut h, id, &d[..id as usize * 7]);
            }
        }
    }
}
