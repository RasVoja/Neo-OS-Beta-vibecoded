//! HID report descriptors: where a mouse puts its buttons and movement.
//!
//! A boot mouse sends three bytes (buttons, x, y) once it is switched to
//! the boot protocol, and many mice do only that. Others, gaming mice and
//! tablets among them, describe their own reports in a report descriptor:
//! a report ID first or not, 16-bit movement, a wheel, absolute positions
//! for a tablet or a KVM switch. This module reads such a descriptor and
//! finds the fields a pointer needs, so the mouse can stay in its own
//! (report) protocol, as Linux keeps it.
//!
//! Only what a pointer needs is read: the buttons (usage page 9), X and Y
//! (generic desktop 0x30 and 0x31) and the wheel (0x38) of the first input
//! report that has both X and Y.

/// One field in a report: where it is in bits (after the report ID byte,
/// when there is one), how wide, and whether it is signed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Field {
    pub offset: u32,
    pub size: u32,
    pub signed: bool,
}

impl Field {
    /// The field's value in `data` (a report without its ID byte), or 0 if
    /// the report is too short.
    pub fn read(&self, data: &[u8]) -> i64 {
        if self.size == 0 || self.size > 32 {
            return 0;
        }
        let mut v: u64 = 0;
        for i in 0..self.size {
            let bit = self.offset + i;
            let Some(&byte) = data.get((bit / 8) as usize) else { return 0 };
            v |= ((byte >> (bit % 8)) as u64 & 1) << i;
        }
        if self.signed && v >> (self.size - 1) & 1 != 0 {
            (v | !0u64 << self.size) as i64
        } else {
            v as i64
        }
    }
}

/// Where a pointer's report keeps what it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Pointer {
    /// The report's ID (its first byte), if the device numbers its reports.
    pub report_id: Option<u8>,
    /// The first button; buttons 2 and 3 follow it, one bit each.
    pub buttons: Option<Field>,
    pub buttons_count: u32,
    pub x: Field,
    pub y: Field,
    pub wheel: Option<Field>,
    /// X and Y are positions (a tablet), not movements.
    pub absolute: bool,
    /// The largest X and Y a tablet sends (for scaling to the screen).
    pub max: (i64, i64),
}

/// What a report said: movement (or position), buttons (bit 0 left, bit 1
/// right, bit 2 middle) and wheel steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub x: i64,
    pub y: i64,
    pub buttons: u64,
    pub wheel: i64,
}

impl Pointer {
    /// Reads one report (as it came from the device, ID byte included);
    /// None if it is another report than the pointer's.
    pub fn decode(&self, data: &[u8]) -> Option<Report> {
        let body = match self.report_id {
            Some(id) => {
                if data.first() != Some(&id) {
                    return None;
                }
                &data[1..]
            }
            None => data,
        };
        let mut buttons = 0;
        if let Some(b) = self.buttons {
            for i in 0..self.buttons_count.min(3) {
                let f = Field { offset: b.offset + i * b.size, size: 1, signed: false };
                buttons |= (f.read(body) as u64 & 1) << i;
            }
        }
        Some(Report {
            x: self.x.read(body),
            y: self.y.read(body),
            buttons,
            wheel: self.wheel.map_or(0, |w| w.read(body)),
        })
    }
}

const MAX_REPORTS: usize = 16;
const MAX_USAGES: usize = 16;

/// Finds the pointer fields in a report descriptor, or None if it has no
/// report with both X and Y.
pub fn parse_pointer(desc: &[u8]) -> Option<Pointer> {
    // Global state (with one level of Push/Pop).
    #[derive(Clone, Copy, Default)]
    struct Globals {
        page: u32,
        logical_min: i64,
        logical_max: i64,
        size: u32,
        count: u32,
        id: u8,
    }
    let mut g = Globals::default();
    let mut pushed = g;
    // Local state, cleared after every main item.
    let mut usages = [0u32; MAX_USAGES];
    let mut n_usages = 0;
    let mut usage_min: Option<u32> = None;
    let mut usage_max: Option<u32> = None;
    // Bits used so far in each report ID's input report.
    let mut bits: [(u8, u32); MAX_REPORTS] = [(0, 0); MAX_REPORTS];
    let mut n_reports = 0;
    let mut uses_ids = false;
    // What has been found, per report ID: the first report with X and Y wins.
    let mut found: [(u8, Pointer, bool, bool); MAX_REPORTS] = [(0, Pointer::default(), false, false); MAX_REPORTS];
    let mut n_found = 0;

    let mut i = 0;
    while i < desc.len() {
        let prefix = desc[i];
        if prefix == 0xFE {
            // A long item: its size is the next byte.
            let len = *desc.get(i + 1)? as usize;
            i += 3 + len;
            continue;
        }
        let size = match prefix & 3 {
            3 => 4,
            n => n as usize,
        };
        if i + 1 + size > desc.len() {
            break;
        }
        let raw = desc[i + 1..i + 1 + size].iter().rev().fold(0u32, |v, &b| v << 8 | b as u32);
        let signed = match size {
            1 => raw as u8 as i8 as i64,
            2 => raw as u16 as i16 as i64,
            4 => raw as i32 as i64,
            _ => 0,
        };
        let (kind, tag) = (prefix >> 2 & 3, prefix >> 4);
        i += 1 + size;
        match (kind, tag) {
            // Global items.
            (1, 0) => g.page = raw,
            (1, 1) => g.logical_min = signed,
            (1, 2) => {
                // A maximum that only fits unsigned (0..255 in one byte, say).
                g.logical_max = if signed < g.logical_min { raw as i64 } else { signed }
            }
            (1, 7) => g.size = raw,
            (1, 8) => {
                g.id = raw as u8;
                uses_ids = true;
            }
            (1, 9) => g.count = raw,
            (1, 10) => pushed = g,
            (1, 11) => g = pushed,
            // Local items.
            (2, 0) => {
                if n_usages < MAX_USAGES {
                    usages[n_usages] = if size == 4 { raw } else { g.page << 16 | raw };
                    n_usages += 1;
                }
            }
            (2, 1) => usage_min = Some(if size == 4 { raw } else { g.page << 16 | raw }),
            (2, 2) => usage_max = Some(if size == 4 { raw } else { g.page << 16 | raw }),
            // Main items.
            (0, 8) => {
                // Input: where this report ID's bits are so far.
                let slot = match bits[..n_reports].iter().position(|b| b.0 == g.id) {
                    Some(s) => s,
                    None if n_reports < MAX_REPORTS => {
                        bits[n_reports] = (g.id, 0);
                        n_reports += 1;
                        n_reports - 1
                    }
                    None => return None,
                };
                let start = bits[slot].1;
                let constant = raw & 1 != 0;
                let relative = raw & 4 != 0;
                if !constant && g.size > 0 {
                    let fslot = match found[..n_found].iter().position(|f| f.0 == g.id) {
                        Some(s) => s,
                        None if n_found < MAX_REPORTS => {
                            found[n_found].0 = g.id;
                            n_found += 1;
                            n_found - 1
                        }
                        None => return None,
                    };
                    let p = &mut found[fslot];
                    for k in 0..g.count {
                        let usage = if n_usages > 0 {
                            usages[(k as usize).min(n_usages - 1)]
                        } else if let Some(min) = usage_min {
                            let u = min + k;
                            if usage_max.is_some_and(|max| u > max) {
                                continue;
                            }
                            u
                        } else {
                            continue;
                        };
                        let field = Field { offset: start + k * g.size, size: g.size, signed: g.logical_min < 0 };
                        match usage {
                            0x0009_0001..=0x0009_00FF => {
                                if p.1.buttons.is_none() {
                                    p.1.buttons = Some(field);
                                    p.1.buttons_count = 0;
                                }
                                p.1.buttons_count += 1;
                            }
                            0x0001_0030 if !p.2 => {
                                p.1.x = field;
                                p.1.absolute = !relative;
                                p.1.max.0 = g.logical_max;
                                p.2 = true;
                            }
                            0x0001_0031 if !p.3 => {
                                p.1.y = field;
                                p.1.max.1 = g.logical_max;
                                p.3 = true;
                            }
                            0x0001_0038 if p.1.wheel.is_none() => p.1.wheel = Some(field),
                            _ => {}
                        }
                    }
                }
                bits[slot].1 = start + g.size * g.count;
                n_usages = 0;
                usage_min = None;
                usage_max = None;
            }
            (0, _) => {
                n_usages = 0;
                usage_min = None;
                usage_max = None;
            }
            _ => {}
        }
    }
    let (id, mut p, _, _) = *found[..n_found].iter().find(|f| f.2 && f.3)?;
    p.report_id = if uses_ids && id != 0 { Some(id) } else { None };
    Some(p)
}

/// A boot test of the parser on descriptors of real kinds: a boot mouse
/// (QEMU's), a mouse with a report ID and 16-bit movement (as gaming mice
/// send), and a tablet with absolute positions.
pub fn self_test() -> Result<(), &'static str> {
    // QEMU's usb-mouse: three buttons, 5 bits padding, X, Y, wheel (8 bits).
    const MOUSE: [u8; 52] = [
        0x05, 0x01, 0x09, 0x02, 0xA1, 0x01, 0x09, 0x01, 0xA1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29, 0x03, 0x15, 0x00,
        0x25, 0x01, 0x95, 0x03, 0x75, 0x01, 0x81, 0x02, 0x95, 0x01, 0x75, 0x05, 0x81, 0x01, 0x05, 0x01, 0x09, 0x30,
        0x09, 0x31, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7F, 0x75, 0x08, 0x95, 0x03, 0x81, 0x06, 0xC0, 0xC0,
    ];
    let p = parse_pointer(&MOUSE).ok_or("boot mouse: no pointer")?;
    let r = p.decode(&[0x05, 0xFE, 0x03, 0x01]).ok_or("boot mouse: report not read")?;
    if p.report_id.is_some() || p.absolute || (r.x, r.y, r.buttons, r.wheel) != (-2, 3, 5, 1) {
        return Err("boot mouse: wrong values");
    }
    // A mouse with report ID 1, 5 buttons, 16-bit X and Y, 8-bit wheel.
    const GAMING: [u8; 48] = [
        0x05, 0x01, 0x09, 0x02, 0xA1, 0x01, 0x85, 0x01, 0x09, 0x01, 0xA1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29, 0x05,
        0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x05, 0x81, 0x02, 0x75, 0x03, 0x95, 0x01, 0x81, 0x03, 0x05, 0x01,
        0x16, 0x01, 0x80, 0x26, 0xFF, 0x7F, 0x09, 0x30, 0x09, 0x31, 0x75, 0x10,
    ];
    const GAMING_END: [u8; 12] = [0x95, 0x02, 0x81, 0x06, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7F, 0x75, 0x08];
    const GAMING_TAIL: [u8; 6] = [0x95, 0x01, 0x81, 0x06, 0xC0, 0xC0];
    let mut d = [0u8; 66];
    d[..48].copy_from_slice(&GAMING);
    d[48..60].copy_from_slice(&GAMING_END);
    d[60..].copy_from_slice(&GAMING_TAIL);
    let p = parse_pointer(&d).ok_or("gaming mouse: no pointer")?;
    if p.report_id != Some(1) {
        return Err("gaming mouse: report ID not found");
    }
    // Left and right, x = -300, y = 2, wheel -1.
    let r = p.decode(&[0x01, 0x03, 0xD4, 0xFE, 0x02, 0x00, 0xFF]).ok_or("gaming mouse: report not read")?;
    if (r.x, r.y, r.buttons, r.wheel) != (-300, 2, 3, -1) {
        return Err("gaming mouse: wrong values");
    }
    if p.decode(&[0x02, 0, 0, 0, 0, 0, 0]).is_some() {
        return Err("gaming mouse: another report was taken");
    }
    // QEMU's usb-tablet: absolute X and Y in 0..32767 (16 bits).
    const TABLET: [u8; 74] = [
        0x05, 0x01, 0x09, 0x02, 0xA1, 0x01, 0x09, 0x01, 0xA1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29, 0x03, 0x15, 0x00,
        0x25, 0x01, 0x95, 0x03, 0x75, 0x01, 0x81, 0x02, 0x95, 0x01, 0x75, 0x05, 0x81, 0x01, 0x05, 0x01, 0x09, 0x30,
        0x09, 0x31, 0x15, 0x00, 0x26, 0xFF, 0x7F, 0x35, 0x00, 0x46, 0xFF, 0x7F, 0x75, 0x10, 0x95, 0x02, 0x81, 0x02,
        0x05, 0x01, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7F, 0x35, 0x00, 0x45, 0x00, 0x75, 0x08, 0x95, 0x01, 0x81, 0x06,
        0xC0, 0xC0,
    ];
    let p = parse_pointer(&TABLET).ok_or("tablet: no pointer")?;
    let r = p.decode(&[0x01, 0xFF, 0x3F, 0x00, 0x20, 0x00]).ok_or("tablet: report not read")?;
    if !p.absolute || p.max != (32767, 32767) || (r.x, r.y, r.buttons) != (0x3FFF, 0x2000, 1) {
        return Err("tablet: wrong values");
    }
    // No pointer in a keyboard's descriptor.
    const KEYBOARD: [u8; 14] = [0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x05, 0x07, 0x75, 0x08, 0x95, 0x06, 0x81, 0x00];
    if parse_pointer(&KEYBOARD).is_some() {
        return Err("keyboard taken for a pointer");
    }
    Ok(())
}
