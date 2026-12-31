//! Files to and from telephones and other computers (step 628): Object
//! Push, that is OBEX over RFCOMM.
//!
//! One file at a time, only with paired devices, and nothing that comes in
//! is kept before the person says yes. Sending finds the channel in the
//! other side's records first.

use super::sound::SEND_CHANNEL;
use super::*;

pub(super) const RFCOMM: u16 = 3;
/// The longest OBEX packet we take.
const MOST: usize = 4096;
/// The most of a file's bytes in a frame.
const FRAME: usize = 600;
/// Frames they may send before we say more.
const CREDITS: u8 = 7;
/// Nobody answers for this long: it is over.
const PATIENCE: u64 = 30 * S;

const SABM: u8 = 0x3F;
const UA: u8 = 0x73;
const DM: u8 = 0x1F;
const DISC: u8 = 0x53;
const UIH: u8 = 0xEF;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Way {
    /// Waiting for the link.
    Link,
    /// Which channel takes files?
    Look,
    /// RFCOMM: the whole, then the channel.
    Mux,
    Speak,
    Channel,
    /// OBEX: hello, the file, goodbye.
    Hello,
    Put,
    Wait,
    Bye,
    /// Theirs: listening, the person is asked, bytes come.
    Serve,
    Ask,
    Take,
}

pub(super) struct Files {
    addr: Addr,
    /// The link it goes over.
    link: Option<usize>,
    /// We send.
    ours: bool,
    way: Way,
    since: u64,
    /// The RFCOMM channel, as an address.
    dlci: u8,
    /// Frames we may send, frames they may still send.
    credits: u16,
    given: u8,
    frame: usize,
    name: [u8; 120],
    name_n: usize,
    size: u32,
    done: u32,
    shown: u32,
    /// Their longest packet and the number they gave the talk.
    most: usize,
    number: Option<[u8; 4]>,
    /// A packet on its way in.
    rx: [u8; MOST],
    rx_n: usize,
    /// The head of the packet going out, and the file's bytes after it.
    head: [u8; 300],
    head_n: usize,
    head_at: usize,
    body: usize,
}

/// The check at the end of a frame (TS 07.10, turned round).
fn check(b: &[u8]) -> u8 {
    let mut c = 0xFFu8;
    for x in b {
        c ^= x;
        for _ in 0..8 {
            c = if c & 1 != 0 { c >> 1 ^ 0xE0 } else { c >> 1 };
        }
    }
    0xFF - c
}

/// The RFCOMM channel in an answer of SDP: the number after its protocol.
fn channel_in(m: &[u8]) -> Option<u8> {
    m.windows(5).find(|w| w[..4] == [0x19, 0, 3, 8]).map(|w| w[4]).filter(|c| (1..=30).contains(c))
}

/// A header of an OBEX packet: its number and its bytes.
fn headers(mut p: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    core::iter::from_fn(move || {
        let (&h, rest) = p.split_first()?;
        let (d, next) = match h >> 6 {
            0 | 1 => {
                let n = u16::from_be_bytes([*rest.first()?, *rest.get(1)?]) as usize;
                (rest.get(2..n.checked_sub(1)?)?, n - 1)
            }
            2 => (rest.get(..1)?, 1),
            _ => (rest.get(..4)?, 4),
        };
        p = &rest[next..];
        Some((h, d))
    })
}

impl Files {
    fn new(addr: Addr, link: Option<usize>, ours: bool, now: u64) -> Files {
        Files {
            addr,
            link,
            ours,
            way: if ours { Way::Link } else { Way::Serve },
            since: now,
            dlci: 0,
            credits: 0,
            given: 0,
            frame: 127,
            name: [0; 120],
            name_n: 0,
            size: 0,
            done: 0,
            shown: 0,
            most: 255,
            number: None,
            rx: [0; MOST],
            rx_n: 0,
            head: [0; 300],
            head_n: 0,
            head_at: 0,
            body: 0,
        }
    }

    pub(super) fn link(&self) -> Option<usize> {
        self.link
    }

    fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_n]).unwrap_or("")
    }

    /// Takes a name from UTF-16, without anything that means a path.
    fn name_from(&mut self, d: &[u8]) {
        let units = d.chunks_exact(2).map(|u| u16::from_be_bytes([u[0], u[1]]));
        self.name_n = 0;
        for c in char::decode_utf16(units).map(|c| c.unwrap_or('_')).take_while(|&c| c != '\0') {
            let c = if c.is_control() || "/\\:*?\"<>|".contains(c) { '_' } else { c };
            if c == '.' && self.name_n == 0 {
                continue;
            }
            let n = self.name_n;
            if n + c.len_utf8() > self.name.len() {
                break;
            }
            self.name_n += c.encode_utf8(&mut self.name[n..]).len();
        }
        if self.name_n == 0 {
            self.name[..4].copy_from_slice(b"file");
            self.name_n = 4;
        }
    }

    fn put(&mut self, d: &[u8]) {
        if let Some(to) = self.head.get_mut(self.head_n..self.head_n + d.len()) {
            to.copy_from_slice(d);
            self.head_n += d.len();
        }
    }

    /// The packet to send: `head` as put so far, then `body` bytes of the
    /// file. Fills in its length.
    fn packet(&mut self, body: usize) {
        let n = ((self.head_n + body) as u16).to_be_bytes();
        self.head[1..3].copy_from_slice(&n);
        (self.head_at, self.body) = (0, body);
    }

    /// The next part of the file, with its name in front the first time.
    fn next_put(&mut self) {
        self.head_n = 0;
        let first = self.done == 0;
        self.put(&[2, 0, 0]);
        if let Some(n) = self.number {
            self.put(&[0xCB]);
            self.put(&n);
        }
        if first {
            let mut wide = [0u8; 242];
            let mut n = 0;
            for u in self.name().encode_utf16().take(120) {
                wide[n..n + 2].copy_from_slice(&u.to_be_bytes());
                n += 2;
            }
            n += 2;
            self.put(&[1]);
            self.put(&(n as u16 + 3).to_be_bytes());
            self.put(&wide[..n]);
            self.put(&[0xC3]);
            self.put(&self.size.to_be_bytes());
        }
        let left = (self.size - self.done) as usize;
        let n = left.min(self.most.saturating_sub(self.head_n + 3));
        let last = n == left;
        if last {
            self.head[0] = 0x82;
        }
        self.put(&[if last { 0x49 } else { 0x48 }]);
        self.put(&(n as u16 + 3).to_be_bytes());
        self.packet(n);
        self.way = Way::Put;
    }
}

impl Host {
    /// `send <address> <path>`.
    pub(super) fn send_file(&mut self, addr: Addr, path: &str, air: &mut dyn Air) -> bool {
        if self.files.is_some() || self.wish.is_some() {
            self.say("busy");
            return false;
        }
        if !self.bonds.iter().flatten().any(|b| b.addr == addr && !b.le) {
            self.say("not-paired");
            return false;
        }
        let Some(size) = air.file_open(path) else {
            self.say("no-file");
            return false;
        };
        let link = self.by_addr(&addr);
        let mut f = Files::new(addr, link, true, self.now);
        f.size = size;
        let name = path.rsplit(['/', ':']).next().unwrap_or(path);
        for c in name.chars() {
            if f.name_n + c.len_utf8() <= f.name.len() {
                f.name_n += c.encode_utf8(&mut f.name[f.name_n..]).len();
            }
        }
        self.files = Some(f);
        match link {
            Some(i) if self.links[i].as_ref().is_some_and(|l| l.step == Step::Ready) => self.files_next(i, air),
            Some(_) => {}
            None => self.wish_for(addr, false, false, false, air),
        }
        self.news += 1;
        true
    }

    /// A telephone or a computer is connected and safe.
    pub(super) fn files_next(&mut self, i: usize, air: &mut dyn Air) {
        let Some(l) = self.links[i].as_ref() else { return };
        let addr = l.addr;
        let there = |psm: u16, asks: bool| l.channels.iter().find(|c| c.psm == psm && c.asks == asks).copied();
        let (sdp, talk, old) = (there(SDP, false), there(RFCOMM, false), there(RFCOMM, true));
        if l.step != Step::Ready {
            self.ready(i, air);
        }
        let now = self.now;
        let Some(f) = self.files.as_mut().filter(|f| f.ours && f.addr == addr) else { return };
        f.link = Some(i);
        match f.way {
            Way::Link => {
                (f.way, f.since) = (Way::Look, now);
                match sdp {
                    None => self.open(i, SDP, air),
                    Some(c) => self.files_look(i, c.there, air),
                }
            }
            Way::Look => {
                if let Some(c) = sdp.filter(|c| c.ours && c.theirs) {
                    self.files_look(i, c.there, air);
                }
            }
            Way::Mux => match talk {
                None => {
                    // A channel left over from a talk of theirs is closed.
                    if let Some(c) = old {
                        let id = self.next_id();
                        self.signal_out(i, 6, id, &[c.there, c.here], air);
                    }
                    self.open(i, RFCOMM, air);
                }
                Some(c) if c.ours && c.theirs => self.frame_out(i, 0, SABM, &[], air),
                _ => {}
            },
            _ => {}
        }
    }

    /// Asks for the protocols of Object Push (0x1105).
    fn files_look(&mut self, i: usize, there: u16, air: &mut dyn Air) {
        let p = [6, 0, 9, 0, 13, 0x35, 3, 0x19, 0x11, 5, 0x02, 0x80, 0x35, 3, 9, 0, 4, 0];
        self.send(i, there, &p, air);
    }

    /// SDP answers; true when the answer was ours.
    pub(super) fn files_found(&mut self, i: usize, m: &[u8], air: &mut dyn Air) -> bool {
        let now = self.now;
        let Some(f) = self.files.as_mut().filter(|f| f.link == Some(i) && f.way == Way::Look) else { return false };
        match channel_in(m) {
            Some(c) => {
                (f.dlci, f.way, f.since) = (c << 1, Way::Mux, now);
                self.close_sdp(i, air);
                self.files_next(i, air);
            }
            None => self.files_over("no-files-there", air),
        }
        true
    }

    /// It ended; `word` says how.
    fn files_over(&mut self, word: &'static str, air: &mut dyn Air) {
        let Some(f) = self.files.take() else { return };
        if f.way == Way::Take || f.ours {
            air.file_end(false);
        }
        if !word.is_empty() {
            self.say(word);
        }
        self.news += 1;
        if let Some(i) = f.link.filter(|_| f.ours) {
            self.hang_up(i, 0x13, air);
        }
    }

    /// The link of `i` went.
    pub(super) fn files_gone(&mut self, i: usize, air: &mut dyn Air) {
        let Some(f) = self.files.as_ref().filter(|f| f.link == Some(i)) else { return };
        let word = if matches!(f.way, Way::Serve) { "" } else { "file-broke" };
        if let Some(f) = self.files.as_mut() {
            f.link = None;
        }
        self.files_over(word, air);
    }

    /// The other side of a wish to send could not be reached.
    pub(super) fn files_failed(&mut self, addr: &Addr, air: &mut dyn Air) {
        if self.files.as_ref().is_some_and(|f| f.ours && f.way == Way::Link && f.addr == *addr) {
            self.files_over("", air);
        }
    }

    /// The person's yes or no to a file.
    pub(super) fn files_answer(&mut self, yes: bool, air: &mut dyn Air) -> bool {
        let now = self.now;
        let Some(f) = self.files.as_mut().filter(|f| f.way == Way::Ask) else { return false };
        f.since = now;
        self.news += 1;
        if yes {
            if air.file_new(f.name(), f.size) {
                f.way = Way::Take;
                self.files_take(air);
            } else {
                f.way = Way::Serve;
                self.reply(0xCD, air);
                self.say("file-too-big");
            }
        } else {
            f.way = Way::Serve;
            self.reply(0xC3, air);
            self.say("file-refused");
        }
        true
    }

    pub(super) fn files_tick(&mut self, air: &mut dyn Air) {
        let now = self.now;
        // An answer too waits when the adapter's queue is full.
        self.files_send(air);
        let Some(f) = self.files.as_mut() else { return };
        let past = now.saturating_sub(f.since);
        match f.way {
            Way::Ask if past > 60 * S => {
                self.files_answer(false, air);
            }
            Way::Serve | Way::Ask => {}
            _ if past > PATIENCE => self.files_over("no-answer", air),
            _ => {}
        }
    }

    /// A line for the window: `file in|out <address> ask|going <percent>
    /// <bytes> <name>`.
    pub(super) fn files_tell(&self, w: &mut dyn Write) -> core::fmt::Result {
        let Some(f) = self.files.as_ref().filter(|f| f.way != Way::Serve) else { return Ok(()) };
        writeln!(
            w,
            "file {} {} {} {} {} {}",
            if f.ours { "out" } else { "in" },
            Shown(&f.addr),
            if f.way == Way::Ask { "ask" } else { "going" },
            f.done as u64 * 100 / f.size.max(1) as u64,
            f.size,
            f.name()
        )
    }

    // ---- RFCOMM ----

    fn talk(&self, i: usize) -> Option<Channel> {
        let asks = !self.files.as_ref()?.ours;
        let c = self.links[i].as_ref()?.channels.iter().find(|c| c.psm == RFCOMM && c.asks == asks)?;
        (c.ours && c.theirs).then_some(*c)
    }

    /// Sends a frame. A `control` with 0x10 on UIH brings a credit byte
    /// first in `d`.
    fn frame_out(&mut self, i: usize, dlci: u8, control: u8, d: &[u8], air: &mut dyn Air) {
        let Some(c) = self.talk(i) else { return };
        self.frame_on(i, c, dlci, control, d, air);
    }

    fn frame_on(&mut self, i: usize, c: Channel, dlci: u8, control: u8, d: &[u8], air: &mut dyn Air) {
        let ours = !c.asks;
        // Whose command, whose answer.
        let answer = matches!(control, UA | DM);
        let address = dlci << 2 | ((ours != answer) as u8) << 1 | 1;
        // The credit byte is not counted.
        let credit = (control == UIH | 0x10) as usize;
        let n = d.len() - credit;
        let mut head = [address, control, (n as u8) << 1 | 1, 0];
        let mut head_n = 3;
        if n > 127 {
            (head[2], head[3], head_n) = ((n as u8) << 1, (n >> 7) as u8, 4);
        }
        let sum = check(&head[..if control | 0x10 == UIH | 0x10 { 2 } else { 3 }]);
        let m = Out::new().put(&head[..head_n]).put(d).put(&[sum]);
        self.send(i, c.there, m.all(), air);
    }

    /// A word about the channels, on channel 0.
    fn mux(&mut self, i: usize, kind: u8, d: &[u8], air: &mut dyn Air) {
        let m = Out::new().put(&[kind, (d.len() as u8) << 1 | 1]).put(d);
        self.frame_out(i, 0, UIH, m.all(), air);
    }

    pub(super) fn frame_in(&mut self, i: usize, c: Channel, m: &[u8], air: &mut dyn Air) -> Option<()> {
        let (address, control) = (*m.first()?, *m.get(1)?);
        let dlci = address >> 2;
        let (n, at) = match *m.get(2)? {
            l if l & 1 == 1 => (l as usize >> 1, 3),
            l => (l as usize >> 1 | (*m.get(3)? as usize) << 7, 4),
        };
        let credit = control == UIH | 0x10;
        let at = at + credit as usize;
        let d = m.get(at..at + n)?;
        let sum = *m.get(at + n)?;
        if check(&m[..if control | 0x10 == UIH | 0x10 { 2 } else { at }]) != sum {
            return None;
        }
        let (addr, now) = (self.links[i].as_ref()?.addr, self.now);
        let mine = self.files.as_ref().is_some_and(|f| f.link == Some(i) && f.ours != c.asks);
        match control {
            SABM if dlci == 0 => {
                if !c.asks || self.files.is_some() && !mine {
                    // Something else is going on.
                    self.frame_on(i, c, 0, DM, &[], air);
                    return None;
                }
                self.files = Some(Files::new(addr, Some(i), false, now));
                self.frame_out(i, 0, UA, &[], air);
            }
            SABM => {
                let ok = mine && dlci >> 1 == SEND_CHANNEL;
                self.frame_on(i, c, dlci, if ok { UA } else { DM }, &[], air);
                if ok {
                    self.files.as_mut()?.dlci = dlci;
                    self.mux(i, 0xE3, &[dlci << 2 | 3, 0x8D], air);
                }
            }
            DISC => {
                self.frame_on(i, c, dlci, UA, &[], air);
                if mine {
                    let over = self.files.as_ref().is_some_and(|f| f.way == Way::Serve);
                    self.files_over(if over { "" } else { "file-broke" }, air);
                }
            }
            UA if mine => {
                let f = self.files.as_mut()?;
                match f.way {
                    Way::Mux if dlci == 0 => {
                        (f.way, f.since) = (Way::Speak, now);
                        let n = (FRAME as u16).to_le_bytes();
                        let p = [f.dlci, 0xF0, 7, 0, n[0], n[1], 0, CREDITS];
                        f.given = CREDITS;
                        self.mux(i, 0x83, &p, air);
                    }
                    Way::Channel if dlci == f.dlci => {
                        (f.way, f.since) = (Way::Hello, now);
                        let to = f.dlci;
                        f.head_n = 0;
                        f.put(&[0x80, 0, 0, 0x10, 0, (MOST >> 8) as u8, MOST as u8]);
                        f.packet(0);
                        self.mux(i, 0xE3, &[to << 2 | 3, 0x8D], air);
                        self.files_send(air);
                    }
                    Way::Bye => self.files_done(air),
                    _ => {}
                }
            }
            DM if mine => self.files_over("file-refused-there", air),
            UIH | 0xFF if mine && dlci == 0 => {
                let mut d = d;
                while d.len() >= 2 {
                    let (kind, n) = (d[0], d[1] as usize >> 1);
                    let p = d.get(2..2 + n)?;
                    self.mux_in(i, kind, p, air);
                    d = &d[2 + n..];
                }
            }
            UIH | 0xFF if mine && dlci == self.files.as_ref()?.dlci => {
                let f = self.files.as_mut()?;
                if credit {
                    f.credits += m[at - 1] as u16;
                }
                if !d.is_empty() {
                    f.given = f.given.saturating_sub(1);
                    let room = MOST - f.rx_n;
                    let n = d.len().min(room);
                    f.rx[f.rx_n..f.rx_n + n].copy_from_slice(&d[..n]);
                    f.rx_n += n;
                    let more = CREDITS - f.given.min(CREDITS);
                    if more >= CREDITS / 2 {
                        f.given += more;
                        self.frame_out(i, dlci, UIH | 0x10, &[more], air);
                    }
                    self.packet_in(air);
                }
                self.files_send(air);
            }
            _ => {}
        }
        Some(())
    }

    fn mux_in(&mut self, i: usize, kind: u8, p: &[u8], air: &mut dyn Air) -> Option<()> {
        let now = self.now;
        match kind {
            // How a channel works: frames' length, credits.
            0x83 => {
                let theirs = u16_at(p, 4)?;
                let f = self.files.as_mut().filter(|f| f.link == Some(i))?;
                let n = theirs.min(FRAME as u16);
                f.frame = n as usize;
                let flow = *p.get(1)? == 0xF0;
                (f.credits, f.given) = if flow { (*p.get(7)? as u16, CREDITS) } else { (u16::MAX / 2, CREDITS) };
                let b = n.to_le_bytes();
                let answer =
                    [p[0], if flow { 0xE0 } else { 0 }, p[2], 0, b[0], b[1], 0, if flow { CREDITS } else { 0 }];
                self.mux(i, 0x81, &answer, air);
            }
            0x81 => {
                let f = self.files.as_mut().filter(|f| f.link == Some(i) && f.way == Way::Speak)?;
                f.frame = (u16_at(p, 4)? as usize).clamp(23, FRAME);
                f.credits = if *p.get(1)? == 0xE0 { *p.get(7)? as u16 } else { u16::MAX / 2 };
                (f.way, f.since) = (Way::Channel, now);
                let to = f.dlci;
                self.frame_out(i, to, SABM, &[], air);
            }
            // The lines' state, the port's settings, a test: the same back.
            0xE3 | 0x93 | 0x53 | 0x23 => self.mux(i, kind & !2, p, air),
            _ if kind & 2 != 0 => self.mux(i, 0x11, &[kind], air),
            _ => {}
        }
        Some(())
    }

    /// Sends on what waits, as credits and the adapter allow.
    fn files_send(&mut self, air: &mut dyn Air) {
        loop {
            let Some(f) = self.files.as_ref() else { return };
            let (Some(i), dlci) = (f.link, f.dlci) else { return };
            let left = f.head_n - f.head_at + f.body;
            if left == 0 || f.credits == 0 || self.packets_n > 0 || self.room[0] == 0 {
                return;
            }
            let Some(c) = self.talk(i) else { return };
            // As much as goes in the queue whole.
            let queue = (self.size[0] as usize).clamp(27, PIECE) * PACKETS;
            let now = self.now;
            let Some(f) = self.files.as_mut() else { return };
            let most = f.frame.min(c.mtu as usize - 6).min(queue - 10).min(FRAME - 70);
            let mut b = [0u8; FRAME];
            let n = (f.head_n - f.head_at).min(most);
            b[..n].copy_from_slice(&f.head[f.head_at..f.head_at + n]);
            f.head_at += n;
            let mut all = n;
            let part = f.body.min(most - n);
            if part > 0 {
                let got = air.file_part(f.done, &mut b[n..n + part]);
                if got < part {
                    self.files_over("file-broke", air);
                    return;
                }
                f.body -= part;
                f.done += part as u32;
                all += part;
            }
            f.credits -= 1;
            f.since = now;
            if f.way == Way::Put && f.body == 0 && f.head_at == f.head_n {
                f.way = Way::Wait;
            }
            self.files_news();
            self.frame_out(i, dlci, UIH, &b[..all], air);
        }
    }

    /// The window shows every twentieth.
    fn files_news(&mut self) {
        if let Some(f) = self.files.as_mut() {
            let now = (f.done as u64 * 20 / f.size.max(1) as u64) as u32;
            if now != f.shown {
                f.shown = now;
                self.news += 1;
            }
        }
    }

    // ---- OBEX ----

    /// Answers their packet with a code.
    fn reply(&mut self, code: u8, air: &mut dyn Air) {
        if let Some(f) = self.files.as_mut() {
            (f.head_n, f.rx_n) = (0, 0);
            f.put(&[code, 0, 0]);
            f.packet(0);
        }
        self.files_send(air);
    }

    /// A packet, when it is whole.
    fn packet_in(&mut self, air: &mut dyn Air) -> Option<()> {
        let now = self.now;
        let f = self.files.as_mut()?;
        let all = u16::from_be_bytes([f.rx[1], f.rx[2]]) as usize;
        if f.rx_n < 3 || f.rx_n < all {
            return None;
        }
        if all < 3 {
            self.files_over("file-broke", air);
            return None;
        }
        f.since = now;
        let what = f.rx[0];
        if f.ours {
            f.rx_n = 0;
            match (f.way, what) {
                (Way::Hello, 0xA0) => {
                    f.most = (u16::from_be_bytes([f.rx[5], f.rx[6]]) as usize).clamp(255, 0x8000);
                    f.number = headers(&f.rx[7..all.max(7)]).find(|h| h.0 == 0xCB).and_then(|h| take(h.1, 0));
                    f.next_put();
                    self.files_send(air);
                }
                (Way::Wait, 0x90) => {
                    f.next_put();
                    self.files_send(air);
                }
                (Way::Wait, 0xA0) if f.done == f.size => {
                    f.way = Way::Bye;
                    f.head_n = 0;
                    f.put(&[0x81, 0, 0]);
                    if let Some(n) = f.number {
                        f.put(&[0xCB]);
                        f.put(&n);
                    }
                    f.packet(0);
                    self.files_send(air);
                }
                (Way::Bye, _) => self.files_done(air),
                // They said no.
                _ => self.files_over("file-refused-there", air),
            }
            return Some(());
        }
        match (what, f.way) {
            (0x80, Way::Serve) => {
                f.most = (u16::from_be_bytes([f.rx[5], f.rx[6]]) as usize).max(255);
                (f.head_n, f.rx_n) = (0, 0);
                f.put(&[0xA0, 0, 0, 0x10, 0, (MOST >> 8) as u8, MOST as u8]);
                f.packet(0);
                self.files_send(air);
            }
            (2 | 0x82, Way::Serve) => {
                // A new file: its name and length, then the question. The
                // packet waits as it is.
                let rx = f.rx;
                (f.size, f.done, f.name_n, f.shown) = (0, 0, 0, 0);
                for (h, d) in headers(&rx[3..all]) {
                    match h {
                        1 => f.name_from(d),
                        0xC3 => f.size = u32::from_be_bytes(take(d, 0).unwrap_or([0; 4])),
                        _ => {}
                    }
                }
                if f.name_n == 0 {
                    // Only the talk's number: the name comes with the next.
                    self.reply(if what == 2 { 0x90 } else { 0xC0 }, air);
                    return None;
                }
                f.way = Way::Ask;
                self.news += 1;
            }
            (2 | 0x82, Way::Take) => self.files_take(air),
            (0x81, _) => self.reply(0xA0, air),
            (0xFF, _) => {
                if f.way == Way::Take {
                    air.file_end(false);
                    self.say("file-broke");
                }
                if let Some(f) = self.files.as_mut() {
                    f.way = Way::Serve;
                }
                self.reply(0xA0, air);
            }
            (_, Way::Ask) => {}
            _ => self.reply(0xD1, air),
        }
        Some(())
    }

    /// The bytes of the packet that is here go to the disk.
    fn files_take(&mut self, air: &mut dyn Air) {
        let Some(f) = self.files.as_mut() else { return };
        let all = (u16::from_be_bytes([f.rx[1], f.rx[2]]) as usize).clamp(3, MOST);
        let last = f.rx[0] & 0x80 != 0;
        let mut ok = true;
        for (_, d) in headers(&f.rx[3..all]).filter(|(h, _)| matches!(h, 0x48 | 0x49)) {
            ok &= air.file_write(d);
            f.done += d.len() as u32;
        }
        if !ok {
            f.way = Way::Serve;
            air.file_end(false);
            self.say("file-too-big");
            self.reply(0xCD, air);
            return;
        }
        if last {
            f.way = Way::Serve;
            let kept = air.file_end(true);
            self.say(if kept { "file-came" } else { "file-no-room" });
            self.reply(if kept { 0xA0 } else { 0xE0 }, air);
            return;
        }
        self.files_news();
        self.reply(0x90, air);
    }

    /// Ours is there.
    fn files_done(&mut self, air: &mut dyn Air) {
        self.files_over("file-sent", air);
    }

    /// Whether a file is on its way (for how often to look).
    pub fn sending(&self) -> bool {
        self.files.as_ref().is_some_and(|f| f.way == Way::Put)
    }
}
