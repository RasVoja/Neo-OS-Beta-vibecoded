//! Key numbers to characters, for every Neo keyboard driver: the PS/2
//! driver in user mode and the virtio keyboard in the kernel. Scan code
//! set 1 (PS/2 with translation) and Linux key codes (virtio-input) agree
//! for these keys, so one table serves both.
//!
//! Three layouts: US English, Serbian Latin (QWERTZ, with č, ć, ž, š and
//! đ on the keys right of the letters) and Serbian Cyrillic (the standard
//! Serbian layout: љ њ е р т з у и о п ш ђ, а с д ф г х ј к л ч ћ ж,
//! ѕ џ ц в б н м), "equality of the scripts" (the owner, 30.11.2026).
//! Left Alt + Shift goes US › Latin › Cyrillic › US, as on other systems.
//! Only the letters move; the digits and symbols stay where the US layout
//! has them for now.

#![no_std]

/// Keys 0-57 without and with Shift, US layout.
const PLAIN: &[u8; 58] = b"\0\x1b1234567890-=\x08\tqwertyuiop[]\n\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
const SHIFTED: &[u8; 58] = b"\0\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\n\0ASDFGHJKL:\"~\0|ZXCVBNM<>?\0*\0 ";
const LCTRL: u16 = 29;
const RCTRL: u16 = 97;
const RALT: u16 = 100;
const LNEO: u16 = 125;
const RNEO: u16 = 126;
const LSHIFT: u16 = 42;
const RSHIFT: u16 = 54;
const LALT: u16 = 56;
const CAPS: u16 = 58;
// Keys outside the typing block (Linux key codes).
const HOME: u16 = 102;
const UP: u16 = 103;
const LEFT: u16 = 105;
const RIGHT: u16 = 106;
const END: u16 = 107;
const DOWN: u16 = 108;
const DELETE: u16 = 111;
const INSERT: u16 = 110;
const PAGE_UP: u16 = 104;
const PAGE_DOWN: u16 = 109;
const F1: u16 = 59;
const F2: u16 = 60;
const F4: u16 = 62;
/// F7, the spelling key (step 759).
const F5: u16 = 63;
const F6: u16 = 64;
const F7: u16 = 65;
const F8: u16 = 66;
const F9: u16 = 67;
const F10: u16 = 68;
const F11: u16 = 87;
const F12: u16 = 88;
const BACKSPACE: u16 = 14;
const TAB: u16 = 15;
/// The Menu key, right of the right Win key (KEY_COMPOSE in Linux).
const MENU: u16 = 127;
const KP_ENTER: u16 = 96;
const KP_SLASH: u16 = 98;

/// Modifier bits, as `Keys::modifiers` gives them and windows get them
/// with each typed key (EVENT_KEY's second word).
pub const SHIFT: u64 = 1;
pub const CTRL: u64 = 2;
pub const ALT: u64 = 4;
/// The logo key (Win key; Amiga key on an Amiga keyboard).
pub const NEO: u64 = 8;
/// The byte a tap of the Neo (Win) key alone types, with NEO held: the
/// kernel hands it to the desk, which opens the Neo menu.
pub const NEO_TAP: u8 = 0x1E;
/// The byte the Menu key or Shift+F10 types, with NEO held: the kernel
/// hands it to the desk, which opens the right-click menu (step 613).
pub const MENU_TAP: u8 = 0x1F;
/// The byte F1 types, with NEO held: the kernel hands it to the desk,
/// which opens the short help of the window in front (step 733).
pub const HELP_TAP: u8 = 0x1C;
/// The bytes Win+Up, Win+Down, Win+Left and Win+Right type, with NEO held:
/// the kernel hands them to the desk, which snaps the window in front to
/// the whole screen, back, the left or the right half (step 1420).
/// Alt+Tab (step 1421): the quick switch, apart from Win+Tab's view.
pub const QUICK_TAB: u8 = 0x15;
pub const SNAP_UP: u8 = 0x11;
pub const SNAP_DOWN: u8 = 0x12;
pub const SNAP_LEFT: u8 = 0x13;
pub const SNAP_RIGHT: u8 = 0x14;
/// The byte Alt+F4 types, with NEO held: the kernel hands it to the desk,
/// which closes the window in front as its close box does (step 1357).
pub const CLOSE_TAP: u8 = 0x1D;

/// PS/2 sends these keys as 0xE0 followed by a scan code that, alone,
/// would be a key on the number pad. Turns that second code (without the
/// release bit) into the key code `Keys` understands.
pub fn ps2_extended(code: u8) -> Option<u16> {
    Some(match code {
        0x47 => HOME,
        0x48 => UP,
        0x4B => LEFT,
        0x4D => RIGHT,
        0x4F => END,
        0x50 => DOWN,
        0x53 => DELETE,
        0x52 => INSERT,
        0x49 => PAGE_UP,
        0x51 => PAGE_DOWN,
        0x1C => KP_ENTER,
        0x1D => RCTRL,
        0x38 => RALT,
        0x35 => KP_SLASH,
        0x5B => LNEO,
        0x5C => RNEO,
        0x5D => MENU,
        _ => return None,
    })
}

/// The Latin letter on the key that types the Cyrillic `c`: for a command
/// or a window's letter key pressed with the Cyrillic layout on. Љ, Њ and
/// Џ stand on Q, W and X; Ш, Ђ, Ч, Ћ and Ж give š, đ, č, ć and ž.
pub fn latin_key(c: char) -> Option<char> {
    const CYR: &str = "љњертзуиопшђасдфгхјклчћжѕџцвбнмЉЊЕРТЗУИОПШЂАСДФГХЈКЛЧЋЖЅЏЦВБНМ";
    const LAT: &str = "qwertzuiopšđasdfghjklčćžyxcvbnmQWERTZUIOPŠĐASDFGHJKLČĆŽYXCVBNM";
    let k = CYR.chars().position(|x| x == c)?;
    LAT.chars().nth(k)
}

/// Serbian Latin: the keys that differ from US, as (key, plain, shifted).
const SERBIAN: [(u16, char, char); 7] = [
    (21, 'z', 'Z'), // where US has Y
    (44, 'y', 'Y'), // where US has Z
    (26, 'š', 'Š'), // [
    (27, 'đ', 'Đ'), // ]
    (39, 'č', 'Č'), // ;
    (40, 'ć', 'Ć'), // '
    (43, 'ž', 'Ž'), // \
];

/// Serbian Cyrillic: every letter key, as (key, plain, shifted).
const CYRILLIC: [(u16, char, char); 31] = [
    (16, 'љ', 'Љ'),
    (17, 'њ', 'Њ'),
    (18, 'е', 'Е'),
    (19, 'р', 'Р'),
    (20, 'т', 'Т'),
    (21, 'з', 'З'),
    (22, 'у', 'У'),
    (23, 'и', 'И'),
    (24, 'о', 'О'),
    (25, 'п', 'П'),
    (26, 'ш', 'Ш'),
    (27, 'ђ', 'Ђ'),
    (30, 'а', 'А'),
    (31, 'с', 'С'),
    (32, 'д', 'Д'),
    (33, 'ф', 'Ф'),
    (34, 'г', 'Г'),
    (35, 'х', 'Х'),
    (36, 'ј', 'Ј'),
    (37, 'к', 'К'),
    (38, 'л', 'Л'),
    (39, 'ч', 'Ч'),
    (40, 'ћ', 'Ћ'),
    (43, 'ж', 'Ж'),
    (44, 'ѕ', 'Ѕ'),
    (45, 'џ', 'Џ'),
    (46, 'ц', 'Ц'),
    (47, 'в', 'В'),
    (48, 'б', 'Б'),
    (49, 'н', 'Н'),
    (50, 'м', 'М'),
];

/// Serbian Cyrillic is in the Alt+Shift round and on the Bar (step 374,
/// 3.12.2026); it was hidden until the font, the terminal and Neo DOS
/// handled it (user's ask, 30.11.2026).
pub const CYRILLIC_SHOWN: bool = true;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Layout {
    #[default]
    Us,
    SerbianLatin,
    SerbianCyrillic,
}

impl Layout {
    /// The number the kernel keeps for it: 0 US, 1 Serbian Latin, 2
    /// Serbian Cyrillic.
    pub fn number(self) -> u64 {
        self as u64
    }

    pub fn from_number(n: u64) -> Layout {
        match n {
            1 => Layout::SerbianLatin,
            2 => Layout::SerbianCyrillic,
            _ => Layout::Us,
        }
    }

    /// Both Serbian layouts are QWERTZ (Z and Y swapped).
    fn qwertz(self) -> bool {
        self != Layout::Us
    }
}

/// The on-screen keyboard (step 1508).
pub mod board;

/// The number pad (Num Lock on): key code and what it types.
const KEYPAD: [(u16, u8); 15] = [
    (71, b'7'),
    (72, b'8'),
    (73, b'9'),
    (74, b'-'),
    (75, b'4'),
    (76, b'5'),
    (77, b'6'),
    (78, b'+'),
    (79, b'1'),
    (80, b'2'),
    (81, b'3'),
    (82, b'0'),
    (83, b'.'),
    (KP_ENTER, b'\n'),
    (KP_SLASH, b'/'),
];

/// Shift, Ctrl, Alt, the Win key and Caps Lock state, the layout, and the
/// translation itself.
#[derive(Default)]
pub struct Keys {
    shift: bool,
    /// Left and right Shift, Ctrl and the Win keys apart, so letting go of
    /// one while the other is held keeps the modifier.
    shifts: u8,
    ctrls: u8,
    neos: u8,
    /// The Neo (Win) key went down with nothing else pressed since.
    neo_alone: bool,
    /// The Win key was just tapped alone: this event reports NEO_TAP.
    neo_tap: bool,
    alt: bool,
    /// Alt+Shift went down with nothing else since: the layout switches
    /// when one of the two is let go. On the release, not the press, so
    /// Shift + left Alt + right Alt (the soft reset) does not switch the
    /// layout on its way (S-172 test, 23 December 2026).
    switch_pending: bool,
    /// Right Alt (AltGr) types like no Alt at all.
    altgr: bool,
    caps: bool,
    pub layout: Layout,
    /// Sticky keys (step 152): set by the driver from the kernel's switch.
    pub sticky: bool,
    /// The modifier pressed alone since it went down (its key code).
    alone: Option<u16>,
    /// Modifiers latched by a tap with sticky keys on: they count for the
    /// next key, then let go (SHIFT | CTRL | ALT | NEO bits).
    latched: u64,
    /// The latch that counted for the key just typed (step 152).
    latched_now: u64,
}

impl Keys {
    /// The modifiers a tap holds for the next key (sticky keys), and Caps
    /// Lock, for an on-screen keyboard to show.
    pub fn held_for_next(&self) -> (u64, bool) {
        (self.latched, self.caps)
    }

    /// Shift, Ctrl, Alt and Neo held down now (`SHIFT | CTRL | ...`).
    pub fn modifiers(&self) -> u64 {
        self.latched_now
            | (self.shift as u64) * SHIFT
            | (self.ctrls != 0) as u64 * CTRL
            | (self.alt as u64) * ALT
            | (self.neos != 0 || self.neo_tap) as u64 * NEO
    }

    /// Feeds one key event; returns the character it types, if any. With
    /// Ctrl held, a letter gives its control character (Ctrl+C is 3, as on
    /// every terminal).
    pub fn key(&mut self, code: u16, down: bool) -> Option<char> {
        self.latched_now = 0;
        let modifier = matches!(code, LSHIFT | RSHIFT | LCTRL | RCTRL | LALT | LNEO | RNEO);
        if !self.sticky {
            self.latched = 0;
            return self.key_plain(code, down);
        }
        if modifier {
            if down {
                self.alone = Some(code);
            } else if self.alone.take() == Some(code) {
                // Tapped alone: held for the next key; a second tap lets go.
                let bit = match code {
                    LSHIFT | RSHIFT => SHIFT,
                    LCTRL | RCTRL => CTRL,
                    LALT => ALT,
                    _ => NEO,
                };
                self.latched ^= bit;
            }
            // The Win key tapped alone still opens the Neo menu.
            let out = self.key_plain(code, down);
            if out.is_some() {
                self.latched &= !NEO;
            }
            return out;
        }
        if !down {
            return self.key_plain(code, down);
        }
        self.alone = None;
        let latched = core::mem::take(&mut self.latched);
        if latched == 0 {
            return self.key_plain(code, down);
        }
        // The latched modifiers act as if held for this one key.
        let saved = (self.shift, self.ctrls, self.alt, self.neos);
        self.shift |= latched & SHIFT != 0;
        if latched & CTRL != 0 {
            self.ctrls |= 4;
        }
        self.alt |= latched & ALT != 0;
        if latched & NEO != 0 {
            self.neos |= 4;
        }
        let out = self.key_plain(code, down);
        // Reported with this key's bytes (modifiers() reads it), until the
        // next key event.
        self.latched_now = latched;
        (self.shift, self.ctrls, self.alt, self.neos) = saved;
        out
    }

    fn key_plain(&mut self, code: u16, down: bool) -> Option<char> {
        self.neo_tap = false;
        if down && !matches!(code, LNEO | RNEO) {
            self.neo_alone = false;
        }
        let bit = |held: &mut u8, b: u8| {
            if down {
                *held |= b
            } else {
                *held &= !b
            }
        };
        if down && !matches!(code, LSHIFT | RSHIFT | LALT) {
            // Any other key (right Alt too) makes it a chord, not a switch.
            self.switch_pending = false;
        }
        match code {
            LSHIFT | RSHIFT => {
                if down && !self.shift && self.alt {
                    self.switch_pending = true;
                }
                if !down && core::mem::take(&mut self.switch_pending) {
                    self.switch();
                }
                bit(&mut self.shifts, if code == LSHIFT { 1 } else { 2 });
                self.shift = self.shifts != 0;
            }
            LALT => {
                if down && !self.alt && self.shift {
                    self.switch_pending = true;
                }
                if !down && core::mem::take(&mut self.switch_pending) {
                    self.switch();
                }
                self.alt = down;
            }
            RALT => self.altgr = down,
            LCTRL | RCTRL => bit(&mut self.ctrls, if code == LCTRL { 1 } else { 2 }),
            LNEO | RNEO => {
                if down && self.neos == 0 {
                    self.neo_alone = true;
                }
                bit(&mut self.neos, if code == LNEO { 1 } else { 2 });
                // The Win key pressed and let go alone opens the Neo menu
                // (the owner, 3.12.2026), as the Start menu on a PC.
                if !down && self.neos == 0 && core::mem::take(&mut self.neo_alone) {
                    self.neo_tap = true;
                    return Some(NEO_TAP as char);
                }
            }
            CAPS if down => self.caps = !self.caps,
            // The Menu key, or Shift+F10 as on a PC: the right-click menu.
            MENU if down => {
                self.neo_tap = true;
                return Some(MENU_TAP as char);
            }
            F10 if down && self.shift => {
                self.neo_tap = true;
                return Some(MENU_TAP as char);
            }
            // Alt+F4: close the window in front (step 1357, as in Windows).
            F4 if down && self.alt => {
                self.neo_tap = true;
                return Some(CLOSE_TAP as char);
            }
            // Alt+Tab: the quick switch to the next window (step 1357, as
            // in Windows; Alt+Shift+Tab too, so it does not switch the
            // layout). Win+Tab shows all windows (step 1421).
            TAB if down && self.alt => {
                self.neo_tap = true;
                return Some(QUICK_TAB as char);
            }
            // F1: help for the program in front (step 733).
            F1 if down => {
                self.neo_tap = true;
                return Some(HELP_TAP as char);
            }
            // Alt+Backspace: undo, as in Windows (Quill's Word keys).
            BACKSPACE if down && self.alt => return Some('\x08'),
            // Alt+Q: tell the program in front what you want (step 1682);
            // the same byte as Ctrl+Q, told apart by the keys held.
            16 if down && self.alt && self.ctrls == 0 => return Some('\x11'),
            // Alt+W: the workspace, and Alt+1 to Alt+9: the rooms of a
            // program (steps 1739, 1745); neo-gfx gives them to rooms only.
            17 if down && self.alt && self.ctrls == 0 => return Some('\x17'),
            2..=10 if down && self.alt && self.ctrls == 0 && !self.shift => {
                return Some((b'1' + code as u8 - 2) as char);
            }
            _ if !down || self.alt => {}
            k if self.ctrls != 0 => {
                // Ctrl + a letter, [, backslash, ] or space: control characters.
                let plain = *PLAIN.get(k as usize)?;
                let plain = if self.layout.qwertz() && k == 21 {
                    b'z'
                } else if self.layout.qwertz() && k == 44 {
                    b'y'
                } else {
                    plain
                };
                return match plain {
                    b'a'..=b'z' => Some((plain - b'a' + 1) as char),
                    b'[' => Some('\x1b'),
                    b'\\' => Some('\x1c'),
                    b']' => Some('\x1d'),
                    b' ' => Some('\0'),
                    _ => None,
                };
            }
            k if (k as usize) < PLAIN.len() => {
                let table: &[(u16, char, char)] = match self.layout {
                    Layout::Us => &[],
                    Layout::SerbianLatin => &SERBIAN,
                    Layout::SerbianCyrillic => &CYRILLIC,
                };
                if let Some(&(_, plain, shifted)) = table.iter().find(|&&(key, _, _)| key == k) {
                    let upper = self.shift ^ self.caps;
                    return Some(if upper { shifted } else { plain });
                }
                let plain = PLAIN[k as usize];
                let upper = self.shift ^ (self.caps && plain.is_ascii_lowercase());
                let c = if upper { SHIFTED[k as usize] } else { plain };
                return (c != 0).then_some(c as char);
            }
            k => {
                if let Some(&(_, c)) = KEYPAD.iter().find(|&&(key, _)| key == k) {
                    return Some(c as char);
                }
            }
        }
        None
    }

    /// Feeds one key event and writes the bytes it types into `out`: a
    /// letter as UTF-8, and the arrows, Home, End and Delete as the escape
    /// sequences a VT100 terminal sends (`ESC [ A` for up, `ESC [ 3 ~` for
    /// Delete), so programs read them the same way from the serial line.
    /// Returns how many bytes it wrote.
    pub fn key_bytes(&mut self, code: u16, down: bool, out: &mut [u8; 4]) -> usize {
        // Step 1420: the Win key with an arrow snaps the window in front.
        if down && self.neos != 0 && matches!(code, UP | DOWN | LEFT | RIGHT) {
            self.neo_alone = false;
            out[0] = match code {
                UP => SNAP_UP,
                DOWN => SNAP_DOWN,
                LEFT => SNAP_LEFT,
                _ => SNAP_RIGHT,
            };
            return 1;
        }
        let seq: &[u8] = match code {
            _ if !down => b"",
            UP => b"\x1b[A",
            DOWN => b"\x1b[B",
            RIGHT => b"\x1b[C",
            LEFT => b"\x1b[D",
            HOME => b"\x1b[H",
            END => b"\x1b[F",
            DELETE => b"\x1b[3~",
            INSERT => b"\x1b[2~",
            PAGE_UP => b"\x1b[5~",
            PAGE_DOWN => b"\x1b[6~",
            // F1 is the desk's (help, step 733); F2 to F4 as a VT100 sends
            // them, except Alt+F4, the desk's close (step 1357).
            F4 if self.alt => b"",
            F2..=F4 => &[b"\x1bOQ", b"\x1bOR", b"\x1bOS"][(code - F1 - 1) as usize][..],
            // F7 fixes the word at the cursor in Quill (step 759); three
            // bytes like F2 to F4, so it fits the same short sequence.
            // F5 changes a program's view and F6 goes to its button strip
            // (step 1433, Quill).
            F5 => b"\x1bOT",
            F6 => b"\x1bOU",
            F7 => b"\x1bOV",
            // F8: help with the text (step 1428, Quill).
            F8 => b"\x1bOW",
            // F9 to F12: a program's own (step 1662, Quill's commands).
            F9 => b"\x1bOX",
            F10 if !self.shift => b"\x1bOY",
            F11 => b"\x1bOZ",
            F12 => b"\x1bO[",
            _ => b"",
        };
        if !seq.is_empty() {
            out[..seq.len()].copy_from_slice(seq);
            return seq.len();
        }
        match self.key(code, down) {
            // Ctrl+Space is NUL: a byte like any other.
            Some(c) => c.encode_utf8(out).len(),
            None => 0,
        }
    }

    /// Alt+Shift goes US -> Serbian Latin -> Serbian Cyrillic -> US
    /// (CYRILLIC_SHOWN; without it Cyrillic is left out of the round).
    fn switch(&mut self) {
        self.layout = match self.layout {
            Layout::Us => Layout::SerbianLatin,
            Layout::SerbianLatin if CYRILLIC_SHOWN => Layout::SerbianCyrillic,
            Layout::SerbianLatin | Layout::SerbianCyrillic => Layout::Us,
        };
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    fn press(k: &mut Keys, codes: &[(u16, bool)]) {
        for &(c, d) in codes {
            k.key(c, d);
        }
    }

    #[test]
    fn cyrillic_keys_back_to_latin() {
        let word: std::string::String = "суитцасе дир љ".chars().map(|c| latin_key(c).unwrap_or(c)).collect();
        assert_eq!(word, "suitcase dir q");
        assert_eq!((latin_key('Ш'), latin_key('ћ'), latin_key('a')), (Some('Š'), Some('ć'), None));
    }

    #[test]
    fn alt_shift_switches_on_release() {
        let mut k = Keys::default();
        press(&mut k, &[(LALT, true), (LSHIFT, true)]);
        assert!(matches!(k.layout, Layout::Us));
        press(&mut k, &[(LSHIFT, false), (LALT, false)]);
        assert!(matches!(k.layout, Layout::SerbianLatin));
    }

    #[test]
    fn shift_alt_alt_keeps_the_layout() {
        // The soft reset (Shift + left Alt + right Alt) is not a switch.
        let mut k = Keys::default();
        press(&mut k, &[(LSHIFT, true), (LALT, true), (RALT, true), (RALT, false), (LALT, false), (LSHIFT, false)]);
        assert!(matches!(k.layout, Layout::Us));
    }

    #[test]
    fn alt_tab_is_the_desks_quick_switch() {
        let mut k = Keys::default();
        let mut out = [0u8; 4];
        press(&mut k, &[(LALT, true)]);
        let n = k.key_bytes(TAB, true, &mut out);
        assert_eq!(&out[..n], &[QUICK_TAB]);
        assert!(k.modifiers() & NEO != 0);
        press(&mut k, &[(LALT, false)]);
        assert!(k.modifiers() & NEO == 0);
    }

    #[test]
    fn f9_to_f12_and_alt_backspace_reach_programs() {
        // Step 1662.
        let mut k = Keys::default();
        let mut out = [0u8; 4];
        for (code, last) in [(F9, b'X'), (F10, b'Y'), (F11, b'Z'), (F12, b'[')] {
            assert_eq!(k.key_bytes(code, true, &mut out), 3);
            assert_eq!(out[..3], [0x1B, b'O', last]);
        }
        press(&mut k, &[(LALT, true)]);
        assert_eq!(k.key_bytes(BACKSPACE, true, &mut out), 1);
        assert_eq!((out[0], k.modifiers()), (8, ALT));
        // Alt+Q (step 1682), Alt+W and Alt+1 to 9 (1739); other letters
        // with Alt type nothing.
        assert_eq!(k.key_bytes(16, true, &mut out), 1);
        assert_eq!((out[0], k.modifiers()), (0x11, ALT));
        for (code, byte) in [(17, 0x17), (2, b'1'), (10, b'9')] {
            assert_eq!(k.key_bytes(code, true, &mut out), 1);
            assert_eq!((out[0], k.modifiers()), (byte, ALT));
        }
        assert_eq!(k.key_bytes(18, true, &mut out), 0);
        press(&mut k, &[(LALT, false), (LSHIFT, true)]);
        assert_eq!(k.key_bytes(F10, true, &mut out), 1);
        assert_eq!(out[0], MENU_TAP);
    }

    #[test]
    fn alt_f4_is_the_desks_close() {
        // Step 1357: Alt+F4 types CLOSE_TAP with NEO held; F4 alone stays
        // the VT100 sequence.
        let mut k = Keys::default();
        let mut out = [0u8; 4];
        let n = k.key_bytes(F4, true, &mut out);
        assert_eq!(&out[..n], b"\x1bOS");
        press(&mut k, &[(LALT, true)]);
        let n = k.key_bytes(F4, true, &mut out);
        assert_eq!(&out[..n], &[CLOSE_TAP]);
        assert!(k.modifiers() & NEO != 0);
    }
}
