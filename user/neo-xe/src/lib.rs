//! The display engine of Intel Arc cards (step 1260, first part): flips
//! between two pictures, so no frame is shown half drawn.
//!
//! The firmware lights the screen from one picture in the card's memory.
//! A *plane* reads it: `PLANE_SURF` holds the picture's place in the
//! card's own address space (the GGTT), whose table, one 8-byte entry for
//! every 4 KiB, stands 8 MiB into the card's registers. Neo
//!
//! 1. reads what the plane shows and checks each thing it is going to rely
//!    on ([`Screen::read`]): nothing is written when one of them is not as
//!    expected,
//! 2. finds room for a second picture beside the first, in card memory the
//!    processor can write and in entries of the table that nothing on the
//!    screen uses ([`Screen::room`]),
//! 3. writes those entries, keeping what stood there ([`Pair::open`]),
//! 4. flips: the new place goes to `PLANE_SURF`, the card takes it at the
//!    next frame's start, and `PLANE_SURFLIVE` says when ([`Pair::flip`]),
//! 5. puts everything back ([`Pair::close`]).
//!
//! The registers' places and bits are from Intel's published programmer's
//! manuals (Tiger Lake and Alchemist, volume 12, *Display Engine*) and the
//! MIT-licensed register lists of Linux's Intel display driver.
//!
//! Inspired by: the Amiga's Copper and double-buffered screens
//! (`ChangeScreenBuffer`, Kickstart 3.0, 1992), Picasso96 (1996), Linux
//! atomic mode setting (2015).
#![cfg_attr(not(test), no_std)]

/// The card's registers and the time.
pub trait Card {
    fn rd(&self, off: usize) -> u32;
    fn wr(&mut self, off: usize, v: u32);
    /// The GGTT's entry for page `k`.
    fn entry(&self, k: usize) -> u64;
    fn set_entry(&mut self, k: usize, v: u64);
    /// Microseconds, only going up.
    fn now(&self) -> u64;
    /// Lets a little time go by (less than a frame's blank).
    fn pause(&mut self);
}

/// Registers of pipe A; pipe k's are `k * 0x1000` further.
pub const PLANE_CTL: usize = 0x70180;
pub const PLANE_STRIDE: usize = 0x70188;
pub const PLANE_POS: usize = 0x7018C;
pub const PLANE_SIZE: usize = 0x70190;
pub const PLANE_SURF: usize = 0x7019C;
pub const PLANE_OFFSET: usize = 0x701A4;
pub const PLANE_SURFLIVE: usize = 0x701AC;
pub const PIPE_SIZE: usize = 0x6001C;
pub const PIPE_FRAMES: usize = 0x70040;
pub const CUR_CTL: usize = 0x70080;
pub const CUR_BASE: usize = 0x70084;
pub const CUR_BUFFER: usize = 0x7017C;
pub const PLANE_BUFFER: usize = 0x7027C;
/// Where the memory the firmware keeps for itself starts (64 bits).
pub const KEPT_MEMORY: usize = 0x1080C0;
/// The table's place in the card's registers.
pub const TABLE: usize = 8 << 20;

const PIPE: usize = 0x1000;
const ON: u32 = 1 << 31;
const PAGE: u64 = 4096;
const PRESENT: u64 = 1;
/// The entry points into the card's own memory, not the PC's.
const LOCAL: u64 = 2;
/// Bits 12 to 51: the page's place.
const PLACE: u64 = 0x000F_FFFF_FFFF_F000;
/// The table's end (Intel keeps the last part for its own processor).
const TABLE_TOP: u64 = 0xFEE0_0000;
/// The second picture starts on a whole megabyte in both spaces.
const STEP: u64 = 1 << 20;
/// The largest picture: 3840 x 2160 at 4 bytes, and a little.
pub const MOST_PAGES: usize = 8192 + 512;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// No pipe shows the picture Neo draws in.
    NoPipe,
    /// The picture is not one row after another, 8 bits a colour.
    Kind(u32),
    /// Its row is as long as Neo's? (the card's, Neo's).
    Stride(u32, u32),
    /// The plane does not start at the picture's first dot.
    Offset(u32),
    /// The table's entry `k` is not what a picture in card memory has.
    Entry(u32),
    /// No room for a second picture.
    Room,
    /// The card did not take the new picture in time.
    Stuck,
}

impl Why {
    pub fn text(&self) -> &'static str {
        match self {
            Why::NoPipe => "no pipe shows the picture Neo draws in",
            Why::Kind(_) => "the picture is not a plain one (rows one after another, 8 bits a colour)",
            Why::Stride(..) => "the card's rows are not as long as Neo's",
            Why::Offset(_) => "the plane does not start at the picture's first dot",
            Why::Entry(_) => "the card's page table is not as expected",
            Why::Room => "no room for a second picture in the part of the card's memory the processor sees",
            Why::Stuck => "the card did not take the new picture in time",
        }
    }
}

/// The picture on the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Screen {
    pub pipe: usize,
    pub w: u32,
    pub h: u32,
    /// Bytes from one row to the next.
    pub stride: u32,
    /// Its place in the card's address space and in the card's memory.
    pub surf: u32,
    pub vram: u64,
    pub pages: usize,
    /// The table entry's bits beside the place.
    flags: u64,
}

/// Room for a second picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Room {
    pub surf: u32,
    pub vram: u64,
}

fn at(pipe: usize, reg: usize) -> usize {
    reg + pipe * PIPE
}

/// Whether pipe `k`'s first plane is on; None when the register does not
/// answer (the pipe is not powered, or there is none).
fn lit(card: &impl Card, k: usize) -> bool {
    let c = card.rd(at(k, PLANE_CTL));
    c != u32::MAX && c & ON != 0
}

impl Screen {
    /// The plane that shows the picture at `vram` in the card's memory, of
    /// rows `stride` bytes long. Only reads.
    pub fn read(card: &impl Card, vram: u64, stride: u32) -> Result<Screen, Why> {
        let mut other = Why::NoPipe;
        for pipe in 0..4 {
            if !lit(card, pipe) {
                continue;
            }
            let surf = card.rd(at(pipe, PLANE_SURF)) & !0xFFF;
            let first = card.entry((surf as u64 / PAGE) as usize);
            if first & (PRESENT | LOCAL) != PRESENT | LOCAL || first & PLACE != vram {
                other = Why::Entry(first as u32);
                continue;
            }
            let ctl = card.rd(at(pipe, PLANE_CTL));
            // Tiling (12:10), format (27:23) 8 = XRGB 8888, the colours'
            // order (20), flipped or turned (8, 1:0), packed (15, 4).
            if ctl >> 10 & 7 != 0 || ctl >> 23 & 31 != 8 || ctl & (1 << 20 | 1 << 15 | 1 << 8 | 1 << 4 | 3) != 0 {
                return Err(Why::Kind(ctl));
            }
            let own = (card.rd(at(pipe, PLANE_STRIDE)) & 0xFFF) * 64;
            if own != stride {
                return Err(Why::Stride(own, stride));
            }
            let offset = card.rd(at(pipe, PLANE_OFFSET));
            if offset != 0 {
                return Err(Why::Offset(offset));
            }
            let size = card.rd(at(pipe, PLANE_SIZE));
            let (w, h) = ((size & 0xFFFF) + 1, (size >> 16) + 1);
            let pages = (stride as u64 * h as u64).div_ceil(PAGE) as usize;
            if pages > MOST_PAGES || w * 4 > stride {
                return Err(Why::Kind(size));
            }
            // Every page of it, one after another in the card's memory.
            for k in 0..pages {
                let e = card.entry((surf as u64 / PAGE) as usize + k);
                if e & !PLACE != first & !PLACE || e & PLACE != vram + k as u64 * PAGE {
                    return Err(Why::Entry(k as u32));
                }
            }
            return Ok(Screen { pipe, w, h, stride, surf, vram, pages, flags: first & !PLACE });
        }
        Err(other)
    }

    /// Room for a second picture: after the first, in card memory below
    /// `seen` (what the processor can write) and below what the firmware
    /// keeps; and in the card's address space away from everything that is
    /// on a screen. Only reads.
    pub fn room(&self, card: &impl Card, seen: u64) -> Result<Room, Why> {
        let len = (self.pages as u64 * PAGE).next_multiple_of(STEP);
        let kept = (card.rd(KEPT_MEMORY) as u64 | (card.rd(KEPT_MEMORY + 4) as u64) << 32) & !(STEP - 1);
        let mut top = seen;
        if kept != 0 && kept < u64::MAX & !(STEP - 1) {
            top = top.min(kept);
        }
        let after = (self.vram + self.pages as u64 * PAGE).next_multiple_of(STEP);
        let vram = if after + len <= top {
            after
        } else {
            // The first stands at the end: before it, away from zero.
            let before = self.vram.min(top) / STEP * STEP;
            before.checked_sub(len).filter(|&v| v >= STEP).ok_or(Why::Room)?
        };
        let mut surf = (self.surf as u64 + self.pages as u64 * PAGE).next_multiple_of(STEP);
        'place: while surf + len <= TABLE_TOP {
            // Planes 1 to 5 and the pointer of every pipe that answers.
            for pipe in 0..4 {
                for k in 0..6 {
                    let (ctl, base) = match k {
                        5 => (CUR_CTL, CUR_BASE),
                        k => (PLANE_CTL + 0x100 * k, PLANE_SURF + 0x100 * k),
                    };
                    let c = card.rd(at(pipe, ctl));
                    let on = c != u32::MAX && if k == 5 { c & 0x27 != 0 } else { c & ON != 0 };
                    if !on {
                        continue;
                    }
                    // Its size is not known: 64 MiB from its start stay free.
                    let used = card.rd(at(pipe, base)) as u64 & !0xFFF;
                    let own = pipe == self.pipe && k == 0;
                    let end = used + if own { self.pages as u64 * PAGE } else { 64 << 20 };
                    if used < surf + len && surf < end {
                        surf = end.next_multiple_of(STEP);
                        continue 'place;
                    }
                }
            }
            return Ok(Room { surf: surf as u32, vram });
        }
        Err(Why::Room)
    }

    /// Frames this pipe has shown since it was lit.
    pub fn frames(&self, card: &impl Card) -> u32 {
        card.rd(at(self.pipe, PIPE_FRAMES))
    }
}

/// Two pictures, one on the screen.
pub struct Pair<'a> {
    pub screen: Screen,
    pub room: Room,
    /// What the table held at the second picture's place.
    kept: &'a mut [u64],
    /// The second one is on the screen.
    pub second: bool,
}

/// The longest wait for a flip: slower than 24 frames a second is no screen.
pub const LONGEST: u64 = 100_000;

impl<'a> Pair<'a> {
    /// Writes the second picture's entries. `kept` holds `screen.pages`.
    pub fn open(card: &mut impl Card, screen: Screen, room: Room, kept: &'a mut [u64]) -> Result<Pair<'a>, Why> {
        if kept.len() < screen.pages {
            return Err(Why::Room);
        }
        let first = (room.surf as u64 / PAGE) as usize;
        for (k, was) in kept[..screen.pages].iter_mut().enumerate() {
            *was = card.entry(first + k);
        }
        let mut pair = Pair { screen, room, kept, second: false };
        for k in 0..screen.pages {
            card.set_entry(first + k, screen.flags | (room.vram + k as u64 * PAGE));
        }
        // Read back: a table that does not take them is not used.
        for k in 0..screen.pages {
            if card.entry(first + k) != screen.flags | (room.vram + k as u64 * PAGE) {
                pair.table_back(card);
                return Err(Why::Entry(k as u32));
            }
        }
        Ok(pair)
    }

    /// Shows the other picture from the next frame on; waits until the
    /// card has taken it. The microseconds it took.
    pub fn flip(&mut self, card: &mut impl Card) -> Result<u64, Why> {
        self.show(card, !self.second)
    }

    fn show(&mut self, card: &mut impl Card, second: bool) -> Result<u64, Why> {
        let to = if second { self.room.surf } else { self.screen.surf };
        let pipe = self.screen.pipe;
        card.wr(at(pipe, PLANE_SURF), to);
        self.second = second;
        let from = card.now();
        loop {
            if card.rd(at(pipe, PLANE_SURFLIVE)) & !0xFFF == to {
                return Ok(card.now() - from);
            }
            if card.now() - from > LONGEST {
                return Err(Why::Stuck);
            }
            card.pause();
        }
    }

    fn table_back(&mut self, card: &mut impl Card) {
        let first = (self.room.surf as u64 / PAGE) as usize;
        for k in 0..self.screen.pages {
            card.set_entry(first + k, self.kept[k]);
        }
    }

    /// The first picture again, and the table as it was. When the card does
    /// not say that it took the first one, the entries stay (the plane may
    /// still read them).
    pub fn close(mut self, card: &mut impl Card) -> Result<(), Why> {
        if self.second || card.rd(at(self.screen.pipe, PLANE_SURFLIVE)) & !0xFFF != self.screen.surf {
            self.show(card, false)?;
        }
        self.table_back(card);
        Ok(())
    }
}

/// The pointer's part of the display's line buffer on pipe `k`, in blocks
/// (start, end); the first plane's too. Read for the next part, the
/// pointer drawn by the card.
pub fn buffers(card: &impl Card, k: usize) -> [(u32, u32); 2] {
    [CUR_BUFFER, PLANE_BUFFER].map(|r| {
        let v = card.rd(at(k, r));
        if v == u32::MAX {
            (0, 0)
        } else {
            (v & 0x1FFF, v >> 16 & 0x1FFF)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::HashMap;

    const FRAME: u64 = 6944; // 144 Hz

    /// A card that takes `PLANE_SURF` at the next frame.
    struct Fake {
        regs: HashMap<usize, u32>,
        table: Vec<u64>,
        clock: Cell<u64>,
        waiting: Option<(u64, usize, u32)>,
        stuck: bool,
        read_only: bool,
        flips: Vec<u32>,
    }

    const FB: u64 = 0x80_0000;
    const PITCH: u32 = 7680;

    impl Fake {
        fn new() -> Fake {
            let mut f = Fake {
                regs: HashMap::new(),
                table: vec![0; 1 << 20],
                clock: Cell::new(0),
                waiting: None,
                stuck: false,
                read_only: false,
                flips: vec![],
            };
            f.regs.insert(PLANE_CTL + 0x1000, ON | 8 << 23);
            f.regs.insert(PLANE_STRIDE + 0x1000, PITCH / 64);
            f.regs.insert(PLANE_SIZE + 0x1000, 1079 << 16 | 1919);
            f.regs.insert(PLANE_SURF + 0x1000, 0x10_0000);
            f.regs.insert(PLANE_SURFLIVE + 0x1000, 0x10_0000);
            for k in 0..2025 {
                f.table[0x100 + k] = FB + k as u64 * 4096 | 3;
            }
            f
        }
        fn step(&mut self) {
            if let Some((at, reg, v)) = self.waiting {
                if self.clock.get() >= at && !self.stuck {
                    self.regs.insert(reg, v);
                    self.waiting = None;
                }
            }
        }
    }

    impl Card for Fake {
        fn rd(&self, off: usize) -> u32 {
            self.clock.set(self.clock.get() + 1);
            if off == PIPE_FRAMES + 0x1000 {
                return (self.clock.get() / FRAME) as u32;
            }
            *self.regs.get(&off).unwrap_or(&0)
        }
        fn wr(&mut self, off: usize, v: u32) {
            assert_eq!(off, PLANE_SURF + 0x1000, "only the plane's place is written");
            self.regs.insert(off, v);
            self.flips.push(v);
            let next = (self.clock.get() / FRAME + 1) * FRAME;
            self.waiting = Some((next, PLANE_SURFLIVE + 0x1000, v));
        }
        fn entry(&self, k: usize) -> u64 {
            self.table[k]
        }
        fn set_entry(&mut self, k: usize, v: u64) {
            if !self.read_only {
                self.table[k] = v;
            }
        }
        fn now(&self) -> u64 {
            self.clock.get()
        }
        fn pause(&mut self) {
            self.clock.set(self.clock.get() + 50);
            self.step();
        }
    }

    #[test]
    fn flips_and_puts_all_back() {
        let mut c = Fake::new();
        let before = c.table.clone();
        let s = Screen::read(&c, FB, PITCH).unwrap();
        assert_eq!((s.pipe, s.w, s.h, s.pages), (1, 1920, 1080, 2025));
        let room = s.room(&c, 256 << 20).unwrap();
        assert!(room.vram >= FB + 2025 * 4096 && room.vram % STEP == 0);
        assert!(room.surf as u64 >= 0x10_0000 + 2025 * 4096);
        let mut kept = vec![0; MOST_PAGES];
        let mut p = Pair::open(&mut c, s, room, &mut kept).unwrap();
        let from = c.now();
        for _ in 0..100 {
            let us = p.flip(&mut c).unwrap();
            assert!(us <= FRAME + 100, "{us}");
        }
        // One flip a frame.
        assert!((c.now() - from).abs_diff(100 * FRAME) < 2 * FRAME);
        p.flip(&mut c).unwrap();
        p.close(&mut c).unwrap();
        assert_eq!(c.rd(PLANE_SURFLIVE + 0x1000), 0x10_0000);
        assert!(c.table == before, "the table is as it was");
        assert!(c.flips.iter().all(|&v| v == 0x10_0000 || v == room.surf));
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        let c = Fake::new();
        assert_eq!(Screen::read(&c, FB + 4096, PITCH), Err(Why::Entry(FB as u32 | 3)));
        assert_eq!(Screen::read(&c, FB, 8192), Err(Why::Stride(7680, 8192)));
        for (reg, v) in
            [(PLANE_CTL, ON | 8 << 23 | 1 << 10), (PLANE_CTL, ON | 4 << 23), (PLANE_CTL, ON | 8 << 23 | 1 << 20)]
        {
            let mut c = Fake::new();
            c.regs.insert(reg + 0x1000, v);
            assert_eq!(Screen::read(&c, FB, PITCH), Err(Why::Kind(v)));
        }
        let mut c = Fake::new();
        c.regs.insert(PLANE_OFFSET + 0x1000, 5);
        assert_eq!(Screen::read(&c, FB, PITCH), Err(Why::Offset(5)));
        let mut c = Fake::new();
        c.table[0x100 + 700] = 0;
        assert_eq!(Screen::read(&c, FB, PITCH), Err(Why::Entry(700)));
        let mut c = Fake::new();
        c.regs.insert(PLANE_CTL + 0x1000, 0);
        assert_eq!(Screen::read(&c, FB, PITCH), Err(Why::NoPipe));
    }

    #[test]
    fn room_keeps_away_from_what_is_used() {
        let mut c = Fake::new();
        let s = Screen::read(&c, FB, PITCH).unwrap();
        // The memory the firmware keeps starts just after the picture.
        c.regs.insert(KEPT_MEMORY, 0x100_0000);
        assert_eq!(s.room(&c, 256 << 20), Err(Why::Room));
        c.regs.insert(KEPT_MEMORY, 0x300_0000);
        assert!(s.room(&c, 256 << 20).unwrap().vram + 2025 * 4096 <= 0x300_0000);
        // A pointer on another pipe just after it in the address space.
        c.regs.insert(CUR_CTL, 0x27);
        c.regs.insert(CUR_BASE, 0x90_0000);
        assert!(s.room(&c, 256 << 20).unwrap().surf >= 0x90_0000 + (64 << 20));
        assert_eq!(s.room(&c, FB + (8 << 20)), Err(Why::Room));
    }

    #[test]
    fn a_card_that_does_not_answer() {
        let mut c = Fake::new();
        let before = c.table.clone();
        let s = Screen::read(&c, FB, PITCH).unwrap();
        let room = s.room(&c, 256 << 20).unwrap();
        let mut kept = vec![0; MOST_PAGES];
        c.read_only = true;
        assert!(matches!(Pair::open(&mut c, s, room, &mut kept), Err(Why::Entry(0))));
        assert!(c.table == before);
        c.read_only = false;
        let mut p = Pair::open(&mut c, s, room, &mut kept).unwrap();
        c.stuck = true;
        assert_eq!(p.flip(&mut c), Err(Why::Stuck));
        // Back to the first one, which the card still shows.
        p.close(&mut c).unwrap();
        assert_eq!(*c.flips.last().unwrap(), 0x10_0000);
        assert!(c.table == before);
    }
}
