//! neo-suitcase.library (steps 1560 and 1563): what the old computer was
//! set to, and the same thing in Neo's own numbers.
//!
//! - `json`: the suitcase's list, `suitcase.json`, one flat object.
//! - `hive`: one value from a Windows registry file (`NTUSER.DAT`), read
//!   piece by piece, never written.
//! - `Habits`: the wheel, the double click, the keys, the clock, the
//!   colours, from either of the two.
//!
//! The registry's shape: "The Windows NT Registry File Format" (Timothy
//! D. Morgan, 2009) and msregf (Joachim Metz, libregf documentation).

#![cfg_attr(not(test), no_std)]

pub mod hive;
pub mod json;

/// A short text of its own.
#[derive(Clone, Copy)]
pub struct Word<const N: usize>(pub [u8; N], pub usize);

impl<const N: usize> Default for Word<N> {
    fn default() -> Self {
        Word([0; N], 0)
    }
}

impl<const N: usize> Word<N> {
    pub fn set(&mut self, s: &str) {
        let mut n = s.len().min(N);
        while !s.is_char_boundary(n) {
            n -= 1;
        }
        self.0[..n].copy_from_slice(&s.as_bytes()[..n]);
        self.1 = n;
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0[..self.1]).unwrap_or("")
    }
}

/// How the old computer was set; None: it did not say.
#[derive(Default, Clone, Copy)]
pub struct Habits {
    /// The page follows the fingers.
    pub natural: Option<bool>,
    /// Lines a notch of the wheel.
    pub lines: Option<u32>,
    /// Milliseconds between two clicks.
    pub double: Option<u32>,
    /// Milliseconds before a held key repeats, and how often a second.
    pub wait: Option<u32>,
    pub rate: Option<u32>,
    /// 1 to 10, as Neo counts.
    pub speed: Option<u32>,
    pub accel: Option<bool>,
    pub left: Option<bool>,
    /// The keyboards, as Windows numbers them: `0000081a`.
    pub layouts: [Word<8>; 4],
    pub hours12: Option<bool>,
    pub date: Word<24>,
    /// 0xRRGGBB.
    pub accent: Option<u32>,
    pub wallpaper: Word<120>,
    pub browser: Word<40>,
    pub mail: Word<40>,
}

/// Windows' own scales in Neo's numbers.
fn wait_of(delay: u32) -> u32 {
    (delay.min(3) + 1) * 250
}
fn rate_of(speed: u32) -> u32 {
    // 0 is about 2 a second, 31 about 30.
    (2 + speed.min(31) * 28 / 31).max(5)
}
fn speed_of(sensitivity: u32) -> u32 {
    sensitivity.clamp(1, 20).div_ceil(2)
}

/// The name of the program that opens web pages or mail, from what the
/// registry calls it (`ChromeHTML`, `FirefoxURL-308046B0AF4A39CB`).
fn program(id: &str) -> &str {
    let has =
        |w: &str| id.len() >= w.len() && id.as_bytes().windows(w.len()).any(|x| x.eq_ignore_ascii_case(w.as_bytes()));
    for (word, name) in [
        ("chrome", "Google Chrome"),
        ("firefox", "Mozilla Firefox"),
        ("msedge", "Microsoft Edge"),
        ("brave", "Brave"),
        ("opera", "Opera"),
        ("vivaldi", "Vivaldi"),
        ("ie.http", "Internet Explorer"),
        ("outlook", "Outlook"),
        ("thunderbird", "Thunderbird"),
        ("mailto", "Mail"),
    ] {
        if has(word) {
            return name;
        }
    }
    id
}

impl Habits {
    /// How many things it says.
    pub fn count(&self) -> usize {
        self.natural.is_some() as usize
            + self.lines.is_some() as usize
            + self.double.is_some() as usize
            + self.wait.is_some() as usize
            + self.speed.is_some() as usize
            + self.left.is_some() as usize
            + self.hours12.is_some() as usize
            + self.accent.is_some() as usize
            + [self.layouts[0].1, self.date.1, self.wallpaper.1, self.browser.1, self.mail.1]
                .iter()
                .filter(|&&n| n > 0)
                .count()
    }

    fn clock(&mut self, format: &str) {
        if !format.is_empty() {
            // Letters between quotes are plain words.
            let mut quoted = false;
            let mut small = false;
            let mut large = false;
            for b in format.bytes() {
                match b {
                    b'\'' => quoted = !quoted,
                    b'h' if !quoted => small = true,
                    b'H' if !quoted => large = true,
                    _ => {}
                }
            }
            if small != large {
                self.hours12 = Some(small);
            }
        }
    }

    fn layout(&mut self, id: &str) {
        if id.len() == 8 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
            if let Some(w) = self.layouts.iter_mut().find(|w| w.1 == 0 || w.as_str().eq_ignore_ascii_case(id)) {
                w.set(id);
            }
        }
    }

    /// From `suitcase.json`; None when it is not a suitcase of ours.
    pub fn from_json(j: &str) -> Option<Habits> {
        let mut h = Habits::default();
        let mut b = [0u8; 160];
        json::text(j, "suitcase", &mut b)?;
        let mut num = |key: &str| json::text(j, key, &mut b).and_then(|t| t.trim().parse::<u32>().ok());
        h.natural = num("wheel_flip").map(|v| v != 0);
        h.lines = num("wheel_lines").map(|v| v.clamp(1, 20));
        h.double = num("double_click").map(|v| v.clamp(200, 1500));
        h.wait = num("key_delay").map(wait_of);
        h.rate = num("key_speed").map(rate_of);
        h.speed = num("mouse_speed").map(speed_of);
        h.accel = num("mouse_accel").map(|v| v != 0);
        h.left = num("mouse_left").map(|v| v != 0);
        if let Some(t) = json::text(j, "time_format", &mut b) {
            h.clock(t);
        }
        for (key, to) in [("date_format", 0), ("accent", 1), ("wallpaper", 2), ("browser", 3), ("mail", 4)] {
            let Some(t) = json::text(j, key, &mut b) else { continue };
            match to {
                0 => h.date.set(t),
                1 => h.accent = u32::from_str_radix(t.trim_start_matches('#'), 16).ok().filter(|c| *c <= 0xFF_FFFF),
                2 => h.wallpaper.set(t),
                3 => h.browser.set(program(t)),
                _ => h.mail.set(program(t)),
            }
        }
        json::list(j, "keyboards", &mut b, &mut |id| h.layout(id));
        Some(h)
    }

    /// From a person's registry file; `read(at, to)` gives its bytes.
    pub fn from_hive(read: &mut dyn FnMut(u32, &mut [u8]) -> usize) -> Option<Habits> {
        let mut r = hive::Hive::open(read)?;
        let mut h = Habits::default();
        let mut b = [0u8; 240];
        let mouse = r.key("Control Panel\\Mouse");
        let mut num = |r: &mut hive::Hive, key: Option<u32>, name: &str| {
            r.text(key?, name, &mut b).and_then(|t| t.trim().parse::<u32>().ok())
        };
        h.double = num(&mut r, mouse, "DoubleClickSpeed").map(|v| v.clamp(200, 1500));
        h.speed = num(&mut r, mouse, "MouseSensitivity").map(speed_of);
        h.accel = num(&mut r, mouse, "MouseSpeed").map(|v| v != 0);
        h.left = num(&mut r, mouse, "SwapMouseButtons").map(|v| v != 0);
        let desk = r.key("Control Panel\\Desktop");
        // 4294967295 is Windows' "a page at a time".
        h.lines = num(&mut r, desk, "WheelScrollLines").map(|v| v.clamp(1, 20));
        let keys = r.key("Control Panel\\Keyboard");
        h.wait = num(&mut r, keys, "KeyboardDelay").map(wait_of);
        h.rate = num(&mut r, keys, "KeyboardSpeed").map(rate_of);
        if let Some(t) = desk.and_then(|k| r.text(k, "WallPaper", &mut b)) {
            h.wallpaper.set(t);
        }
        if let Some(k) = r.key("Control Panel\\International") {
            if let Some(t) = r.text(k, "sTimeFormat", &mut b) {
                h.clock(t);
            }
            if let Some(t) = r.text(k, "sShortDate", &mut b) {
                h.date.set(t);
            }
        }
        // Preload names the keyboards; Substitutes says which was meant.
        let other = r.key("Keyboard Layout\\Substitutes");
        if let Some(k) = r.key("Keyboard Layout\\Preload") {
            for n in ["1", "2", "3", "4"] {
                let Some(id) = r.text(k, n, &mut b) else { break };
                let mut id = {
                    let mut w = Word::<8>::default();
                    w.set(id);
                    w
                };
                if let Some(t) = other.and_then(|o| r.text(o, id.as_str(), &mut b)) {
                    id.set(t);
                }
                h.layout(id.as_str());
            }
        }
        // The colour lies as 0xAABBGGRR.
        h.accent = r
            .key("Software\\Microsoft\\Windows\\DWM")
            .and_then(|k| r.number(k, "AccentColor"))
            .map(|c| (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF);
        for (what, mail) in [("https", false), ("mailto", true)] {
            let mut path = Word::<120>::default();
            path.set("Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\");
            let n = path.1;
            path.0[n..n + what.len()].copy_from_slice(what.as_bytes());
            path.0[n + what.len()..n + what.len() + 11].copy_from_slice(b"\\UserChoice");
            path.1 = n + what.len() + 11;
            if let Some(t) = r.key(path.as_str()).and_then(|k| r.text(k, "ProgId", &mut b)) {
                if mail { &mut h.mail } else { &mut h.browser }.set(program(t));
            }
        }
        Some(h)
    }
}

/// The nearest of `colours` to `c`: hue first, because a pale and a dark
/// blue are both blue to the eye; which one, and how far (0 is the same).
pub fn nearest(c: u32, colours: &[u32]) -> Option<usize> {
    let hsv = |c: u32| {
        let (r, g, b) = ((c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32);
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        let d = hi - lo;
        let hue = if d == 0 {
            0
        } else if hi == r {
            (60 * (g - b) / d + 360) % 360
        } else if hi == g {
            60 * (b - r) / d + 120
        } else {
            60 * (r - g) / d + 240
        };
        (hue, if hi == 0 { 0 } else { d * 255 / hi }, hi)
    };
    let (h, s, v) = hsv(c);
    (0..colours.len()).min_by_key(|&k| {
        let (h2, s2, v2) = hsv(colours[k]);
        let turn = (h - h2).abs();
        let turn = turn.min(360 - turn);
        // Hue says little when either is nearly grey.
        turn * 6 * s.min(s2) / 255 + (s - s2).abs() + (v - v2).abs() / 2
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const J: &str = "\u{feff}{\r\n  \"suitcase\":  \"1\",\r\n  \"wheel_flip\": \"1\", \"double_click\": 430,\n \"key_delay\":\"0\",\"key_speed\":\"31\",\"mouse_speed\":\"10\",\n \"time_format\": \"h:mm 'H' tt\", \"date_format\": \"d.M.yyyy.\",\"accent\":\"#0078D4\",\"wallpaper\":\"C:\\\\Slike\\\\Du\\u0161an.jpg\",\"browser\":\"ChromeHTML\",\"keyboards\":[\"0000081A\", \"00000409\"],\"programs\":[]}";

    #[test]
    fn a_suitcase() {
        let h = Habits::from_json(J).unwrap();
        assert_eq!(
            (h.natural, h.double, h.wait, h.rate, h.speed),
            (Some(true), Some(430), Some(250), Some(30), Some(5))
        );
        assert_eq!((h.hours12, h.accent), (Some(true), Some(0x0078D4)));
        assert_eq!(h.wallpaper.as_str(), "C:\\Slike\\Dušan.jpg");
        assert_eq!((h.date.as_str(), h.browser.as_str()), ("d.M.yyyy.", "Google Chrome"));
        assert_eq!((h.layouts[0].as_str(), h.layouts[1].as_str(), h.layouts[2].1), ("0000081A", "00000409", 0));
        assert!(h.lines.is_none() && h.mail.1 == 0);
        assert!(Habits::from_json("{\"wheel_flip\":\"1\"}").is_none());
        for cut in 0..J.len() {
            if J.is_char_boundary(cut) {
                let _ = Habits::from_json(&J[..cut]);
            }
        }
    }

    #[test]
    fn the_colour() {
        let looks = [0x3A6FC4, 0xB22222, 0x1E8C3A, 0x808080];
        assert_eq!(nearest(0x0078D4, &looks), Some(0));
        assert_eq!(nearest(0xE81123, &looks), Some(1));
        assert_eq!(nearest(0x767676, &looks), Some(3));
        assert_eq!(nearest(0, &[]), None);
    }

    /// A registry file made by hivex (scripts/suitcase/make-hive.sh).
    #[test]
    fn a_registry() {
        let file = include_bytes!("../test/ntuser.dat");
        let mut read = |at: u32, to: &mut [u8]| {
            let from = file.get(at as usize..).unwrap_or(&[]);
            let n = from.len().min(to.len());
            to[..n].copy_from_slice(&from[..n]);
            n
        };
        let h = Habits::from_hive(&mut read).unwrap();
        assert_eq!((h.double, h.speed, h.accel, h.left), (Some(380), Some(7), Some(false), Some(false)));
        assert_eq!((h.lines, h.wait, h.rate), (Some(5), Some(500), Some(30)));
        assert_eq!((h.hours12, h.date.as_str()), (Some(false), "d.M.yyyy."));
        assert_eq!((h.layouts[0].as_str(), h.layouts[1].as_str()), ("0000281a", "00000409"));
        assert_eq!(h.accent, Some(0x0078D4));
        assert_eq!(h.wallpaper.as_str(), "C:\\Users\\Jovan\\Slike\\Đerdap.jpg");
        assert_eq!((h.browser.as_str(), h.mail.as_str()), ("Mozilla Firefox", "Thunderbird"));
        // Damaged files end, they do not fall over.
        for bad in 0..400usize {
            let mut b = file.to_vec();
            let at = 4096 + bad * 37 % (b.len() - 4096);
            b[at] ^= 0xFF;
            let mut read = |at: u32, to: &mut [u8]| {
                let from = b.get(at as usize..).unwrap_or(&[]);
                let n = from.len().min(to.len());
                to[..n].copy_from_slice(&from[..n]);
                n
            };
            let _ = Habits::from_hive(&mut read);
        }
    }
}
