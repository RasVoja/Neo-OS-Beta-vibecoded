//! Headphones and speakers (step 628): the sound's way to them (A2DP over
//! AVDTP, with SBC), the buttons on them (AVRCP over AVCTP), and the few
//! lines about ourselves they like to read first (an SDP server).
//!
//! One pair plays at a time. The sound is pulled from [`Air::sound`] at the
//! headphones' pace; when nothing has played for a few seconds, the stream
//! is suspended, so that their battery lasts.

use super::*;
use crate::sbc::{self, Encoder, FRAMES};

pub(super) const AVDTP: u16 = 0x19;
pub(super) const AVCTP: u16 = 0x17;
/// Our own end point's number.
const SEAT: u8 = 1;
/// How far ahead of the clock the packets go, in milliseconds.
const AHEAD: u64 = 40;
/// Silence that suspends the stream.
const QUIET: u64 = 5 * S;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ear {
    /// They called: they may want to begin, until this time.
    Theirs(u64),
    Discover,
    Ask,
    Set,
    Open,
    /// The channel for the sound opens.
    Way,
    Paused,
    Starting,
    Playing,
    Stopping,
}

pub(super) struct Sound {
    /// The link it goes over.
    pub link: usize,
    pub state: Ear,
    since: u64,
    label: u8,
    /// The end points they have for sound, and the one asked now.
    seats: [u8; 8],
    seats_n: usize,
    at: usize,
    rate: u32,
    encoder: Encoder,
    /// Packets sent, frames sent, and the clock when the first went out.
    seq: u16,
    frames: u32,
    began: u64,
    sent: u64,
    heard: u64,
}

/// What our end point can do: SBC, 44.1 and 48 kHz, joint stereo, 16
/// blocks, 8 bands, loudness, a pool from 2 to 53.
const CAN: [u8; 10] = [1, 0, 7, 6, 0, 0, 0x31, 0x15, 2, 53];

// ---- About ourselves (SDP) ----

/// A record: its handle, the services it answers to, its attributes.
struct Record {
    handle: u32,
    is: &'static [u16],
    has: &'static [(u16, &'static [u8])],
}

/// Where files are sent to us.
pub(super) const SEND_CHANNEL: u8 = 9;

const RECORDS: [Record; 3] = [
    // A source of sound.
    Record {
        handle: 0x10001,
        is: &[0x110A, 0x0100, 0x0019, 0x1002, 0x110D],
        has: &[
            (0, &[0x0A, 0, 1, 0, 1]),
            (1, &[0x35, 3, 0x19, 0x11, 0x0A]),
            (4, &[0x35, 16, 0x35, 6, 0x19, 1, 0, 9, 0, 0x19, 0x35, 6, 0x19, 0, 0x19, 9, 1, 3]),
            (5, &[0x35, 3, 0x19, 0x10, 2]),
            (9, &[0x35, 8, 0x35, 6, 0x19, 0x11, 0x0D, 9, 1, 3]),
            (0x311, &[9, 0, 1]),
        ],
    },
    // It listens to their buttons.
    Record {
        handle: 0x10002,
        is: &[0x110C, 0x0100, 0x0017, 0x1002, 0x110E],
        has: &[
            (0, &[0x0A, 0, 1, 0, 2]),
            (1, &[0x35, 3, 0x19, 0x11, 0x0C]),
            (4, &[0x35, 16, 0x35, 6, 0x19, 1, 0, 9, 0, 0x17, 0x35, 6, 0x19, 0, 0x17, 9, 1, 3]),
            (5, &[0x35, 3, 0x19, 0x10, 2]),
            (9, &[0x35, 8, 0x35, 6, 0x19, 0x11, 0x0E, 9, 1, 3]),
            (0x311, &[9, 0, 1]),
        ],
    },
    // It takes files, of any kind.
    Record {
        handle: 0x10003,
        is: &[0x1105, 0x0100, 0x0003, 0x0008, 0x1002],
        has: &[
            (0, &[0x0A, 0, 1, 0, 3]),
            (1, &[0x35, 3, 0x19, 0x11, 5]),
            (4, &[0x35, 17, 0x35, 3, 0x19, 1, 0, 0x35, 5, 0x19, 0, 3, 8, SEND_CHANNEL, 0x35, 3, 0x19, 0, 8]),
            (5, &[0x35, 3, 0x19, 0x10, 2]),
            (9, &[0x35, 8, 0x35, 6, 0x19, 0x11, 5, 9, 1, 0]),
            (0x100, &[0x25, 8, b'N', b'e', b'o', b' ', b'f', b'i', b'l', b'e']),
            (0x303, &[0x35, 2, 8, 0xFF]),
        ],
    },
];

/// The bytes of a sequence at the front, and what follows it.
fn sequence(d: &[u8]) -> Option<(&[u8], &[u8])> {
    let (at, n) = match d.first()? {
        0x35 => (2, *d.get(1)? as usize),
        0x36 => (3, u16::from_be_bytes([*d.get(1)?, *d.get(2)?]) as usize),
        _ => return None,
    };
    Some((d.get(at..at + n)?, d.get(at + n..)?))
}

/// Whether `r` answers to every service the pattern names.
fn answers(r: &Record, mut pattern: &[u8]) -> bool {
    while let Some(&t) = pattern.first() {
        let n = match t {
            0x19 => 2,
            0x1A => 4,
            0x1C => 16,
            _ => return false,
        };
        let Some(u) = pattern.get(1..1 + n) else { return false };
        let short = if n == 2 { [u[0], u[1]] } else { [u[2], u[3]] };
        if !r.is.contains(&u16::from_be_bytes(short)) {
            return false;
        }
        pattern = &pattern[1 + n..];
    }
    true
}

/// Whether the list of attributes (numbers and ranges) has `a`.
fn wanted(mut list: &[u8], a: u16) -> bool {
    loop {
        match *list {
            [0x09, h, l, ref rest @ ..] => {
                if u16::from_be_bytes([h, l]) == a {
                    return true;
                }
                list = rest;
            }
            [0x0A, a1, a2, b1, b2, ref rest @ ..] => {
                if (u16::from_be_bytes([a1, a2])..=u16::from_be_bytes([b1, b2])).contains(&a) {
                    return true;
                }
                list = rest;
            }
            _ => return false,
        }
    }
}

/// An answer being put together.
struct Page {
    b: [u8; 512],
    n: usize,
}

impl Page {
    fn put(&mut self, d: &[u8]) {
        if let Some(to) = self.b.get_mut(self.n..self.n + d.len()) {
            to.copy_from_slice(d);
            self.n += d.len();
        }
    }

    /// A record's attributes, as a sequence.
    fn record(&mut self, r: &Record, list: &[u8]) {
        let head = self.n;
        self.put(&[0x36, 0, 0]);
        for (a, v) in r.has.iter().filter(|(a, _)| wanted(list, *a)) {
            self.put(&[9, (a >> 8) as u8, *a as u8]);
            self.put(v);
        }
        let n = ((self.n - head - 3) as u16).to_be_bytes();
        self.b[head + 1..head + 3].copy_from_slice(&n);
    }
}

impl Host {
    /// They ask who we are.
    pub(super) fn sdp_serve(&mut self, i: usize, there: u16, m: &[u8], air: &mut dyn Air) -> Option<()> {
        let (what, id) = (*m.first()?, m.get(1..3)?);
        let p = m.get(5..)?;
        let mut page = Page { b: [0; 512], n: 0 };
        let (most, more);
        match what {
            // Which services?
            2 => {
                let (pattern, _) = sequence(p)?;
                let mut n = 0u16;
                for r in RECORDS.iter().filter(|r| answers(r, pattern)) {
                    page.put(&r.handle.to_be_bytes());
                    n += 1;
                }
                let n = n.to_be_bytes();
                let size = (page.n as u16 + 5).to_be_bytes();
                let m = Out::new().put(&[3, id[0], id[1], size[0], size[1], n[0], n[1], n[0], n[1]]);
                self.send(i, there, m.put(&page.b[..page.n]).put(&[0]).all(), air);
                return Some(());
            }
            // One's attributes.
            4 => {
                let handle = u32::from_be_bytes(take(p, 0)?);
                most = u16::from_be_bytes(take(p, 4)?);
                let (list, rest) = sequence(p.get(6..)?)?;
                let Some(r) = RECORDS.iter().find(|r| r.handle == handle) else {
                    // No such record.
                    self.send(i, there, &[1, id[0], id[1], 0, 2, 0, 2], air);
                    return None;
                };
                page.record(r, list);
                more = rest;
            }
            // Both at once.
            6 => {
                let (pattern, rest) = sequence(p)?;
                most = u16::from_be_bytes(take(rest, 0)?);
                let (list, rest) = sequence(rest.get(2..)?)?;
                page.put(&[0x36, 0, 0]);
                for r in RECORDS.iter().filter(|r| answers(r, pattern)) {
                    page.record(r, list);
                }
                let n = (page.n as u16 - 3).to_be_bytes();
                page.b[1..3].copy_from_slice(&n);
                more = rest;
            }
            _ => {
                self.send(i, there, &[1, id[0], id[1], 0, 2, 0, 3], air);
                return None;
            }
        }
        // Where the last part ended, if this is a longer answer going on.
        let from = if more.first() == Some(&2) { u16::from_be_bytes(take(more, 1)?) as usize } else { 0 };
        let part = page.b.get(from.min(page.n)..page.n)?;
        let part = &part[..part.len().min(most.max(7) as usize).min(480)];
        let end = from + part.len();
        let count = (part.len() as u16).to_be_bytes();
        let tail = (end as u16).to_be_bytes();
        let tail: &[u8] = if end < page.n { &[2, tail[0], tail[1]] } else { &[0] };
        let size = ((2 + part.len() + tail.len()) as u16).to_be_bytes();
        let m = Out::new().put(&[what + 1, id[0], id[1], size[0], size[1]]).put(&count).put(part).put(tail);
        self.send(i, there, m.all(), air);
        Some(())
    }

    // ---- The buttons (AVRCP) ----

    pub(super) fn button(&mut self, i: usize, there: u16, m: &[u8], air: &mut dyn Air) -> Option<()> {
        let head = *m.first()?;
        // Only whole commands (no parts, no answers).
        if head & 0x0E != 0 {
            return None;
        }
        if m.get(1..3)? != [0x11, 0x0E] {
            // Not for the buttons' profile.
            self.send(i, there, &[head | 3, m[1], m[2]], air);
            return None;
        }
        let (what, op) = (*m.get(4)?, *m.get(5)?);
        let out = Out::new().put(&[head | 2, 0x11, 0x0E]);
        let out = match op {
            0x30 | 0x31 => out.put(&[0x0C, 0xFF, op, 7, 0x48, 0xFF, 0xFF, 0xFF]),
            0x7C => {
                let k = *m.get(6)?;
                // The numbers a keyboard's media keys have.
                let usage = match k & 0x7F {
                    0x41 => 0xE9,
                    0x42 => 0xEA,
                    0x43 => 0xE2,
                    0x44 => 0xB0,
                    0x45 => 0xB7,
                    0x46 => 0xB1,
                    0x4B => 0xB5,
                    0x4C => 0xB6,
                    _ => 0,
                };
                if usage != 0 {
                    air.input(Input::Media { usage, down: k & 0x80 == 0 });
                }
                out.put(&[if usage != 0 { 9 } else { 8 }]).put(&m[4..])
            }
            // Titles and the like: not here.
            _ => out.put(&[8, what]).put(&m[5..]),
        };
        self.send(i, there, out.all(), air);
        Some(())
    }

    // ---- The stream (AVDTP) ----

    /// The channel link `i` has for `psm`: the first, or (the sound's own)
    /// the second.
    fn ear_channel(&self, i: usize, second: bool) -> Option<Channel> {
        let l = self.links[i].as_ref()?;
        l.channels.iter().find(|c| c.psm == AVDTP && c.second == second && c.ours && c.theirs).copied()
    }

    /// Headphones are paired and safe: the stream is set up. `called`:
    /// they came by themselves, so they may want to begin.
    pub(super) fn sound_next(&mut self, i: usize, air: &mut dyn Air) {
        if self.sound.as_ref().is_some_and(|s| s.link != i) {
            // One pair at a time: the new one wins.
            self.sound_gone(air);
        }
        let now = self.now;
        if self.sound.is_none() {
            let called = self.wish.is_none();
            self.sound = Some(Sound {
                link: i,
                state: if called { Ear::Theirs(now + 2 * S) } else { Ear::Discover },
                since: now,
                label: 0,
                seats: [0; 8],
                seats_n: 0,
                at: 0,
                rate: 44_100,
                encoder: Encoder::new(44_100, 53),
                seq: 0,
                frames: 0,
                began: 0,
                sent: 0,
                heard: 0,
            });
        }
        let Some(state) = self.sound.as_ref().map(|s| s.state) else { return };
        let there = self.links[i].as_ref().is_some_and(|l| l.channels.iter().any(|c| c.psm == AVDTP));
        match state {
            Ear::Discover if !there => self.open(i, AVDTP, air),
            Ear::Discover => self.ear_ask(1, &[], air),
            Ear::Way if self.ear_channel(i, true).is_some() => {
                self.ear(Ear::Paused);
                let rate = self.sound.as_ref().map_or(0, |s| s.rate);
                self.ready(i, air);
                air.headphones(rate);
                // The buttons: some wait for us to open their channel.
                if !self.links[i].as_ref().is_some_and(|l| l.channels.iter().any(|c| c.psm == AVCTP)) {
                    self.open(i, AVCTP, air);
                }
            }
            _ => {}
        }
    }

    pub(super) fn sound_gone(&mut self, air: &mut dyn Air) {
        if self.sound.take().is_some() {
            air.headphones(0);
        }
    }

    fn ear(&mut self, state: Ear) {
        let now = self.now;
        if let Some(s) = self.sound.as_mut() {
            (s.state, s.since) = (state, now);
            if state == Ear::Playing {
                (s.began, s.sent, s.heard) = (now, 0, now);
            }
        }
    }

    /// A command to them.
    fn ear_ask(&mut self, what: u8, p: &[u8], air: &mut dyn Air) {
        let Some(s) = self.sound.as_mut() else { return };
        let i = s.link;
        s.label = (s.label + 1) & 15;
        let label = s.label;
        if let Some(c) = self.ear_channel(i, false) {
            self.send(i, c.there, Out::new().put(&[label << 4, what]).put(p).all(), air);
        }
    }

    fn seat(&self) -> u8 {
        self.sound.as_ref().map_or(0, |s| s.seats[s.at.min(7)])
    }

    /// Settings of SBC: the rate, and the pool within theirs.
    fn settle_sound(&mut self, how: &[u8]) -> Option<()> {
        let s = self.sound.as_mut()?;
        s.rate = if how[0] & 0x20 != 0 { 44_100 } else { 48_000 };
        s.encoder = Encoder::new(s.rate, how[3].min(53));
        Some(())
    }

    /// What they say on the stream's first channel.
    pub(super) fn ear_heard(&mut self, i: usize, m: &[u8], air: &mut dyn Air) -> Option<()> {
        let (head, what) = (*m.first()?, m.get(1)? & 0x3F);
        let p = &m[2..];
        // Parts of a longer message: nobody has that much to say here.
        if head >> 2 & 3 != 0 {
            return None;
        }
        match head & 3 {
            0 => self.ear_asked(i, head, what, p, air),
            2 => self.ear_answered(i, what, p, air),
            _ => {
                // They refuse: another end point may do; a stream that
                // will not start or stop is let go.
                match self.sound.as_ref()?.state {
                    Ear::Ask | Ear::Set => self.next_seat(i, air),
                    Ear::Starting => {
                        self.ear(Ear::Paused);
                        Some(())
                    }
                    _ => {
                        self.hang_up(i, 0x13, air);
                        None
                    }
                }
            }
        }
    }

    fn next_seat(&mut self, i: usize, air: &mut dyn Air) -> Option<()> {
        let s = self.sound.as_mut()?;
        s.at += 1;
        if s.at >= s.seats_n {
            // No SBC anywhere: not headphones after all.
            self.not_ears(i, air);
            return None;
        }
        self.ear(Ear::Ask);
        let seat = self.seat();
        self.ear_ask(2, &[seat << 2], air);
        Some(())
    }

    pub(super) fn not_ears(&mut self, i: usize, air: &mut dyn Air) {
        let addr = self.links[i].as_ref().map_or([0; 6], |l| l.addr);
        self.sound_gone(air);
        self.say("not-driven");
        self.wish = self.wish.filter(|w| w.addr != addr);
        self.hang_up(i, 0x13, air);
    }

    fn ear_answered(&mut self, i: usize, what: u8, p: &[u8], air: &mut dyn Air) -> Option<()> {
        let state = self.sound.as_ref()?.state;
        match (what, state) {
            (1, Ear::Discover) => {
                let s = self.sound.as_mut()?;
                s.seats_n = 0;
                for e in p.chunks_exact(2) {
                    // Sound, listening, and not taken.
                    if e[1] >> 4 == 0 && e[1] & 8 != 0 && e[0] & 2 == 0 && s.seats_n < s.seats.len() {
                        s.seats[s.seats_n] = e[0] >> 2;
                        s.seats_n += 1;
                    }
                }
                s.at = 0;
                if s.seats_n == 0 {
                    self.not_ears(i, air);
                    return None;
                }
                self.ear(Ear::Ask);
                let seat = self.seat();
                self.ear_ask(2, &[seat << 2], air);
            }
            (2, Ear::Ask) => {
                let Some(can) = codec(p).filter(|c| c[0] & 0x30 != 0 && c[1] & 0x15 == 0x15 && c[0] & 1 != 0) else {
                    return self.next_seat(i, air);
                };
                let rate = if can[0] & 0x20 != 0 { 0x20 } else { 0x10 };
                let how = [rate | 1, 0x15, can[2].max(2), can[3].clamp(2, 53)];
                self.settle_sound(&how)?;
                self.ear(Ear::Set);
                let seat = self.seat();
                let p = Out::new().put(&[seat << 2, SEAT << 2, 1, 0, 7, 6, 0, 0]).put(&how);
                self.ear_ask(3, p.all(), air);
            }
            (3, Ear::Set) => {
                self.ear(Ear::Open);
                let seat = self.seat();
                self.ear_ask(6, &[seat << 2], air);
            }
            (6, Ear::Open) => {
                self.ear(Ear::Way);
                self.open(i, AVDTP, air);
            }
            (7, Ear::Starting) => self.ear(Ear::Playing),
            (9, Ear::Stopping) => self.ear(Ear::Paused),
            _ => {}
        }
        Some(())
    }

    /// They begin (many do when they come back by themselves).
    fn ear_asked(&mut self, i: usize, head: u8, what: u8, p: &[u8], air: &mut dyn Air) -> Option<()> {
        let there = self.ear_channel(i, false)?.there;
        let state = self.sound.as_ref()?.state;
        let yes = [head | 2, what];
        let out = Out::new().put(&yes);
        let taken = !matches!(state, Ear::Theirs(_) | Ear::Discover | Ear::Ask);
        let out = match what {
            1 => out.put(&[SEAT << 2 | (taken as u8) << 1, 0]),
            2 | 0x0C => out.put(&CAN),
            3 => {
                let how = codec(p.get(2..)?).filter(|c| c[0] & 0x30 != 0 && c[0] & 1 != 0 && c[1] == 0x15);
                match how.filter(|_| !taken) {
                    Some(how) => {
                        self.settle_sound(&how)?;
                        let s = self.sound.as_mut()?;
                        (s.seats[0], s.seats_n, s.at) = (p[1] >> 2, 1, 0);
                        // They open it as well.
                        self.ear(Ear::Open);
                        out
                    }
                    // In use, or a way of packing we do not have.
                    None => Out::new().put(&[head | 3, what, 7, if taken { 0x13 } else { 0x29 }]),
                }
            }
            6 => {
                self.ear(Ear::Way);
                out
            }
            7 => {
                self.ear(Ear::Playing);
                out
            }
            9 => {
                self.ear(Ear::Paused);
                out
            }
            // Closed or called off: from the start, when sound comes.
            8 | 0x0A => {
                air.headphones(0);
                self.ear(Ear::Theirs(self.now + 10 * S));
                out
            }
            // How late their sound is: good to know, nothing to do.
            0x0D => out,
            _ => Out::new().put(&[head | 1, what]),
        };
        self.send(i, there, out.all(), air);
        Some(())
    }

    /// Whether the clock of a stream runs: then `tick` is wanted every
    /// hundredth of a second.
    pub fn playing(&self) -> bool {
        self.sound.as_ref().is_some_and(|s| s.state == Ear::Playing)
    }

    /// Headphones are there and ready (for the program's own sounds too).
    pub(super) fn sound_tick(&mut self, air: &mut dyn Air) {
        let now = self.now;
        let Some(s) = self.sound.as_ref() else { return };
        let (i, past) = (s.link, now.saturating_sub(s.since));
        match s.state {
            Ear::Theirs(until) if now >= until => {
                self.ear(Ear::Discover);
                self.sound_next(i, air);
            }
            Ear::Paused if air.waits() => {
                self.ear(Ear::Starting);
                let seat = self.seat();
                self.ear_ask(7, &[seat << 2], air);
            }
            Ear::Playing => self.play(i, air),
            Ear::Paused | Ear::Theirs(_) => {}
            // A step nobody answers.
            _ if past > 8 * S => self.hang_up(i, 0x13, air),
            _ => {}
        }
    }

    fn play(&mut self, i: usize, air: &mut dyn Air) {
        let Some(c) = self.ear_channel(i, true) else { return };
        loop {
            // The queue is short: a late packet is worse than a lost one.
            let unsent = self.links[i].as_ref().map_or(0, |l| l.unsent);
            if self.packets_n > 0 || unsent >= 6 || self.room[0] == 0 {
                return;
            }
            let now = self.now;
            let Some(s) = self.sound.as_mut() else { return };
            let due = s.began + s.sent * 1000 / s.rate as u64;
            if due > now + AHEAD {
                return;
            }
            if now > due + 200 {
                // Something held us up: the time lost is let go.
                (s.began, s.sent) = (now, 0);
            }
            let size = sbc::length(s.encoder.pool);
            // As much as the headphones and our queue take at once.
            let queue = (self.size[0] as usize).clamp(27, PIECE) * PACKETS;
            let most = (c.mtu as usize).min(queue).min(PIECE) - 4;
            let many = ((most - 13) / size).clamp(1, 7);
            let mut m = [0u8; PIECE];
            m[..2].copy_from_slice(&[0x80, 0x60]);
            m[2..4].copy_from_slice(&s.seq.to_be_bytes());
            m[4..8].copy_from_slice(&s.frames.to_be_bytes());
            m[8..12].copy_from_slice(&[0, 0, 0, 1]);
            m[12] = many as u8;
            let mut n = 13;
            for _ in 0..many {
                let mut pcm = [0i16; 2 * FRAMES];
                if air.sound(&mut pcm) {
                    s.heard = now;
                }
                n += s.encoder.frame(&pcm, &mut m[n..]);
            }
            s.seq = s.seq.wrapping_add(1);
            s.frames = s.frames.wrapping_add((many * FRAMES) as u32);
            s.sent += (many * FRAMES) as u64;
            let quiet = now.saturating_sub(s.heard) > QUIET;
            self.send(i, c.there, &m[..n], air);
            if quiet {
                self.ear(Ear::Stopping);
                let seat = self.seat();
                self.ear_ask(9, &[seat << 2], air);
                return;
            }
        }
    }
}

/// The SBC settings in a list of what a stream can do.
fn codec(mut p: &[u8]) -> Option<[u8; 4]> {
    while p.len() >= 2 {
        let n = p[1] as usize;
        let d = p.get(2..2 + n)?;
        if p[0] == 7 && n >= 6 && d[0] >> 4 == 0 && d[1] == 0 {
            return take(d, 2);
        }
        p = &p[2 + n..];
    }
    None
}
