//! Intel's adapters (AX200, AX210 and their relatives) start with only a
//! loader inside: until their firmware is sent in, they can do no
//! Bluetooth. This asks what is there, names the file it needs and sends
//! it, piece by piece, the way the loader checks signatures.
//!
//! The file is Intel's own (`ibt-*.sfi` of linux-firmware, may be passed on
//! unchanged); Neo sends it as it is. After a restart from Windows the
//! firmware often still runs, and nothing is sent.

use crate::host::Air;
use core::fmt::Write;

const VERSION: u16 = 0xFC05;
const SEND: u16 = 0xFC09;
const RESET: u16 = 0xFC01;
const BOOT_ADDRESS: u16 = 0xFC0E;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// The version was asked for.
    Asking,
    /// The file `name` is needed.
    Needs,
    Sending,
    /// All sent; the adapter checks it.
    Checking,
    Restarting,
    /// The firmware runs: Bluetooth may start.
    Runs,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    /// A signature part: its type, where it is, where it ends.
    Whole(u8, usize, usize),
    Code,
}

pub struct Loader {
    pub state: State,
    name: ([u8; 32], usize),
    /// The newer adapters check another kind of signature.
    curve: bool,
    parts: [Part; 4],
    part: usize,
    at: usize,
    boot: u32,
    /// Where the code begins in the file.
    code: usize,
    /// Code: how much of the piece is sent.
    pub sent: usize,
    pub size: usize,
    since: u64,
    tries: u8,
}

impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}

/// The file being sent.
pub trait File {
    fn read(&mut self, at: usize, out: &mut [u8]) -> usize;
}

fn send(air: &mut dyn Air, op: u16, p: &[u8], bulk: bool) {
    let mut b = [0; 258];
    b[..2].copy_from_slice(&op.to_le_bytes());
    b[2] = p.len() as u8;
    b[3..3 + p.len()].copy_from_slice(p);
    // The firmware itself travels where data does.
    if bulk {
        air.data(&b[..3 + p.len()]);
    } else {
        air.command(&b[..3 + p.len()]);
    }
}

impl Loader {
    pub const fn new() -> Loader {
        Loader {
            state: State::Failed,
            name: ([0; 32], 0),
            curve: false,
            parts: [Part::Code; 4],
            part: 0,
            at: 0,
            boot: 0,
            code: 0,
            sent: 0,
            size: 0,
            since: 0,
            tries: 0,
        }
    }

    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name.0[..self.name.1]).unwrap_or("")
    }

    /// Whether it may still be in its loader: events come with the data.
    pub fn loading(&self) -> bool {
        !matches!(self.state, State::Runs | State::Failed)
    }

    pub fn start(&mut self, now: u64, air: &mut dyn Air) {
        *self = Loader { state: State::Asking, since: now, ..Loader::new() };
        // 0xFF: the newer ones answer with a list, the older ones do not
        // look at it.
        send(air, VERSION, &[0xFF], false);
    }

    pub fn tick(&mut self, now: u64, air: &mut dyn Air) {
        if self.since == 0 {
            self.since = now;
        }
        let past = now.saturating_sub(self.since);
        match self.state {
            State::Asking if past > 2000 && self.tries < 3 => {
                self.tries += 1;
                self.since = now;
                send(air, VERSION, &[0xFF], false);
            }
            // It may be another's adapter with Intel's number, or firmware
            // that does not say: the usual start decides.
            State::Asking if past > 2000 => self.state = State::Runs,
            State::Sending | State::Checking if past > 10_000 => self.state = State::Failed,
            // It said nothing after its restart; it may run all the same.
            State::Restarting if past > 5000 => self.state = State::Runs,
            _ => {}
        }
    }

    /// The file is found: sending begins.
    pub fn load(&mut self, size: usize, file: &mut dyn File, air: &mut dyn Air) {
        // The first signature (RSA): header, key and signature, with
        // four bytes nobody wants between them; the second (a curve's)
        // after it, for the adapters that check that one.
        let version = |file: &mut dyn File, at: usize| {
            let mut b = [0; 4];
            if file.read(at + 8, &mut b) == 4 {
                u32::from_le_bytes(b)
            } else {
                0
            }
        };
        let both = version(file, 644) == 0x2_0000;
        if version(file, 0) != 0x1_0000 || self.curve && !both || size < 1000 {
            self.state = State::Failed;
            return;
        }
        self.code = if both { 964 } else { 644 };
        let curve = self.curve;
        self.parts = if curve {
            [Part::Whole(0, 644, 772), Part::Whole(3, 772, 868), Part::Whole(2, 868, 964), Part::Code]
        } else {
            [Part::Whole(0, 0, 128), Part::Whole(3, 128, 384), Part::Whole(2, 388, 644), Part::Code]
        };
        (self.part, self.at, self.size, self.sent, self.since) = (0, 0, size, 0, 0);
        if let Part::Whole(_, from, _) = self.parts[0] {
            self.at = from;
        }
        self.state = State::Sending;
        self.next(file, air);
    }

    /// Sends the next piece. Each waits for the answer to the one before.
    fn next(&mut self, file: &mut dyn File, air: &mut dyn Air) {
        self.since = 0;
        let mut b = [0; 253];
        match self.parts[self.part] {
            Part::Whole(kind, _, to) => {
                let n = (to - self.at).min(252);
                b[0] = kind;
                if file.read(self.at, &mut b[1..1 + n]) != n {
                    self.state = State::Failed;
                    return;
                }
                send(air, SEND, &b[..1 + n], true);
                self.at += n;
                if self.at >= to {
                    self.part += 1;
                    self.at = match self.parts[self.part] {
                        Part::Whole(_, from, _) => from,
                        // The code follows both signatures if there are two.
                        Part::Code => self.code,
                    };
                }
            }
            Part::Code => {
                if self.at >= self.size {
                    self.state = State::Checking;
                    return;
                }
                // The code is a row of commands; a piece holds whole ones
                // and is a multiple of four bytes long.
                let n = file.read(self.at, &mut b[1..]);
                let (mut end, mut good) = (0, 0);
                while end + 3 <= n {
                    let one = 3 + b[1 + end + 2] as usize;
                    if end + one > n {
                        break;
                    }
                    let c = &b[1 + end..1 + end + one];
                    if u16::from_le_bytes([c[0], c[1]]) == BOOT_ADDRESS && one >= 7 {
                        self.boot = u32::from_le_bytes([c[3], c[4], c[5], c[6]]);
                    }
                    end += one;
                    if end % 4 == 0 {
                        good = end;
                    }
                }
                if good == 0 {
                    self.state = State::Failed;
                    return;
                }
                b[0] = 1;
                send(air, SEND, &b[..1 + good], true);
                self.at += good;
            }
        }
        self.sent = self.at;
    }

    /// An event from the adapter. True: it was for the loader.
    pub fn event(&mut self, e: &[u8], file: Option<&mut dyn File>, air: &mut dyn Air) {
        let op = match e {
            [0x0E, _, _, lo, hi, ..] => u16::from_le_bytes([*lo, *hi]),
            _ => 0,
        };
        match self.state {
            State::Asking if op == VERSION => self.version(&e[5..]),
            State::Sending if op == SEND => {
                if e.get(5).is_some_and(|&s| s != 0) {
                    self.state = State::Failed;
                } else if let Some(f) = file {
                    self.next(f, air);
                    // The verdict comes by itself.
                }
            }
            // Its own events: 6 the verdict, 2 it has started.
            State::Sending | State::Checking if e.starts_with(&[0xFF]) && e.get(2) == Some(&6) => {
                if e.get(3) != Some(&0) {
                    self.state = State::Failed;
                    return;
                }
                let a = self.boot.to_le_bytes();
                send(air, RESET, &[0, 1, 0, 1, a[0], a[1], a[2], a[3]], false);
                (self.state, self.since) = (State::Restarting, 0);
            }
            State::Restarting if e.starts_with(&[0xFF]) && e.get(2) == Some(&2) => self.state = State::Runs,
            _ => {}
        }
    }

    fn version(&mut self, v: &[u8]) {
        if v.first() != Some(&0) {
            // It does not know the question: not in its loader.
            self.state = State::Runs;
            return;
        }
        struct N<'a>(&'a mut ([u8; 32], usize));
        impl Write for N<'_> {
            fn write_str(&mut self, s: &str) -> core::fmt::Result {
                let n = self.0 .1;
                self.0 .0.get_mut(n..n + s.len()).ok_or(core::fmt::Error)?.copy_from_slice(s.as_bytes());
                self.0 .1 += s.len();
                Ok(())
            }
        }
        // The older answer has ten bytes: platform (0x37), variant,
        // revision, what runs (6 the loader, 0x23 the firmware), its
        // revision, …
        if v.len() == 10 && v[1] == 0x37 {
            if v[4] != 6 {
                self.state = State::Runs;
                return;
            }
            let _ = write!(N(&mut self.name), "ibt-{}-{}-{}.sfi", v[2], v[3], v[5]);
            self.state = State::Needs;
            return;
        }
        // The newer one is a list: a type, a length, the value.
        let (mut top, mut radio, mut image) = (0u32, 0u32, 0u8);
        let mut i = 1;
        while let (Some(&kind), Some(&n)) = (v.get(i), v.get(i + 1)) {
            let Some(b) = v.get(i + 2..i + 2 + n as usize) else { break };
            let four = b.iter().rev().fold(0u32, |a, &b| a << 8 | b as u32);
            match kind {
                0x10 => top = four,
                0x11 => radio = four,
                0x1C => image = four as u8,
                // Which signature it checks: 1 the curve's.
                0x2F => self.curve = four == 1,
                _ => {}
            }
            i += 2 + n as usize;
        }
        if image != 1 {
            self.state = State::Runs;
            return;
        }
        // The two halves' type and step make the name.
        let half = |v: u32| (((v & 0xFFF) << 4 | v >> 24 & 0xF) as u16).swap_bytes();
        let _ = write!(N(&mut self.name), "ibt-{:04x}-{:04x}.sfi", half(top), half(radio));
        self.state = State::Needs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Wire(Vec<(bool, Vec<u8>)>);

    impl Air for Wire {
        fn command(&mut self, p: &[u8]) {
            self.0.push((false, p.to_vec()));
        }
        fn data(&mut self, p: &[u8]) {
            self.0.push((true, p.to_vec()));
        }
        fn random(&mut self, _: &mut [u8]) {}
        fn input(&mut self, _: crate::hid::Input) {}
        fn save(&mut self) {}
    }

    impl File for Vec<u8> {
        fn read(&mut self, at: usize, out: &mut [u8]) -> usize {
            let n = out.len().min(self.len().saturating_sub(at));
            out[..n].copy_from_slice(&self[at..at + n]);
            n
        }
    }

    /// A pretend AX210: the list says the loader runs; the whole file but
    /// its unused parts arrives, in order.
    #[test]
    fn a_whole_load() {
        let (mut l, mut w) = (Loader::new(), Wire::default());
        l.start(1, &mut w);
        let mut e = vec![0x0E, 0, 1, 5, 0xFC, 0];
        e.extend([0x10, 4, 0x10, 4, 0, 0, 0x11, 4, 0x10, 4, 0, 0, 0x1C, 1, 1, 0x2F, 1, 1]);
        l.event(&e, None, &mut w);
        assert_eq!((l.state, l.name()), (State::Needs, "ibt-0041-0041.sfi"));
        let mut file: Vec<u8> = (0..964u32).map(|i| (i % 251) as u8).collect();
        file[8..12].copy_from_slice(&0x1_0000u32.to_le_bytes());
        file[652..656].copy_from_slice(&0x2_0000u32.to_le_bytes());
        for k in 0..100u8 {
            // Commands of odd lengths: a piece ends only at a multiple of 4.
            file.extend([0x8E, 0xFC, k % 9]);
            file.extend((0..k % 9).map(|i| i ^ k));
        }
        file.extend([0x0E, 0xFC, 5, 0x78, 0x56, 0x34, 0x12, 0]);
        while file.len() % 4 != 0 {
            file.extend([0, 0, 0]);
        }
        w.0.clear();
        let size = file.len();
        l.load(size, &mut file, &mut w);
        while l.state == State::Sending {
            l.event(&[0x0E, 4, 1, 9, 0xFC, 0], Some(&mut file), &mut w);
        }
        assert_eq!(l.state, State::Checking);
        let sent: Vec<u8> = w.0.iter().filter(|p| p.0).flat_map(|p| p.1[4..].to_vec()).collect();
        assert_eq!(sent, file[644..]);
        assert!(w.0.iter().all(|p| p.1[..2] == [9, 0xFC] && p.1[3] != 1 || (p.1.len() - 4) % 4 == 0));
        l.event(&[0xFF, 5, 6, 0, 9, 0xFC, 0], None, &mut w);
        assert_eq!(w.0.last().unwrap().1, [1, 0xFC, 8, 0, 1, 0, 1, 0x78, 0x56, 0x34, 0x12]);
        l.event(&[0xFF, 7, 2, 0, 0, 0, 0, 0, 0], None, &mut w);
        assert_eq!(l.state, State::Runs);
    }

    /// Intel's real files, when they are at hand (`IBT=<folder>`): every
    /// byte of the code goes out.
    #[test]
    fn real_files() {
        let Ok(dir) = std::env::var("IBT") else { return };
        for (name, curve, from) in [("ibt-0041-0041.sfi", true, 644), ("ibt-20-1-3.sfi", false, 0)] {
            let mut file = std::fs::read(format!("{dir}/{name}")).unwrap();
            let (mut l, mut w) = (Loader { curve, ..Loader::new() }, Wire::default());
            l.load(file.len(), &mut file, &mut w);
            while l.state == State::Sending {
                l.event(&[0x0E, 4, 1, 9, 0xFC, 0], Some(&mut file), &mut w);
            }
            assert_eq!(l.state, State::Checking);
            assert_ne!(l.boot, 0);
            let sent: Vec<u8> = w.0.iter().flat_map(|p| p.1[4..].to_vec()).collect();
            if from == 0 {
                file.drain(384..388);
            }
            assert_eq!(sent, file[from..]);
        }
    }

    #[test]
    fn the_older_ones() {
        let (mut l, mut w) = (Loader::new(), Wire::default());
        l.start(1, &mut w);
        l.event(&[0x0E, 13, 1, 5, 0xFC, 0, 0x37, 20, 1, 6, 3, 0, 0, 0, 0], None, &mut w);
        assert_eq!((l.state, l.name()), (State::Needs, "ibt-20-1-3.sfi"));
        l.start(1, &mut w);
        l.event(&[0x0E, 13, 1, 5, 0xFC, 0, 0x37, 20, 1, 0x23, 3, 0, 0, 0, 0], None, &mut w);
        assert_eq!(l.state, State::Runs);
    }
}
