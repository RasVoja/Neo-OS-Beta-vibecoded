//! One TCP client connection. The caller sends and receives the segments
//! and keeps the data; this keeps the numbers. What comes out of order is
//! left for the other side to send again.

pub const FIN: u8 = 1;
pub const SYN: u8 = 2;
pub const RST: u8 = 4;
pub const PSH: u8 = 8;
pub const ACK: u8 = 16;
/// The largest piece we ask for: an Ethernet frame without its headers.
pub const MSS: u16 = 1460;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Our first segment went out.
    Opening,
    Open,
    /// The other side sent all it had.
    Ended,
    /// It said no, or broke off.
    Refused,
}

/// What a segment brought.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Got {
    /// It must be answered with an acknowledgement.
    pub ack: bool,
    /// The new data in the segment: from, to.
    pub data: (usize, usize),
}

pub struct Conn {
    pub me: [u8; 4],
    pub to: [u8; 4],
    pub mine: u16,
    pub port: u16,
    /// The next number we send, and the oldest not acknowledged.
    next: u32,
    una: u32,
    /// The next number we wait for.
    want: u32,
    pub state: State,
}

fn sum(data: &[u8], mut s: u32) -> u32 {
    let mut c = data.chunks_exact(2);
    for w in &mut c {
        s += u16::from_be_bytes([w[0], w[1]]) as u32;
    }
    if let [b] = c.remainder() {
        s += (*b as u32) << 8;
    }
    s
}

/// The checksum of a TCP segment between two addresses (0 when right).
pub fn checksum(from: [u8; 4], to: [u8; 4], seg: &[u8]) -> u16 {
    let mut s = sum(&from, 0);
    s = sum(&to, s);
    s = sum(seg, s + 6 + seg.len() as u32);
    while s > 0xFFFF {
        s = (s & 0xFFFF) + (s >> 16);
    }
    !(s as u16)
}

impl Conn {
    /// `seed` is the first number we use; any that is not always the same.
    pub fn new(me: [u8; 4], mine: u16, to: [u8; 4], port: u16, seed: u32) -> Conn {
        Conn { me, to, mine, port, next: seed, una: seed, want: 0, state: State::Opening }
    }

    /// Everything we sent has arrived.
    pub fn all_sent(&self) -> bool {
        self.next == self.una
    }

    fn write(&self, out: &mut [u8], seq: u32, flags: u8, payload: &[u8], window: u16) -> usize {
        let head = if flags & SYN != 0 { 24 } else { 20 };
        let n = head + payload.len();
        out[..head].fill(0);
        out[0..2].copy_from_slice(&self.mine.to_be_bytes());
        out[2..4].copy_from_slice(&self.port.to_be_bytes());
        out[4..8].copy_from_slice(&seq.to_be_bytes());
        if flags & ACK != 0 {
            out[8..12].copy_from_slice(&self.want.to_be_bytes());
        }
        out[12] = (head as u8 / 4) << 4;
        out[13] = flags;
        out[14..16].copy_from_slice(&window.to_be_bytes());
        if flags & SYN != 0 {
            out[20..22].copy_from_slice(&[2, 4]);
            out[22..24].copy_from_slice(&MSS.to_be_bytes());
        }
        out[head..n].copy_from_slice(payload);
        let c = checksum(self.me, self.to, &out[..n]);
        out[16..18].copy_from_slice(&c.to_be_bytes());
        n
    }

    /// The opening segment; again the same when it was lost.
    pub fn open(&mut self, out: &mut [u8], window: u16) -> usize {
        self.next = self.una.wrapping_add(1);
        self.write(out, self.una, SYN, &[], window)
    }

    /// A segment with `payload`, one `MSS` at most, after all before it
    /// arrived; `again` sends the same one once more.
    pub fn send(&mut self, out: &mut [u8], payload: &[u8], window: u16, again: bool) -> usize {
        if !again {
            self.next = self.una.wrapping_add(payload.len() as u32);
        }
        self.write(out, self.una, ACK | PSH, payload, window)
    }

    pub fn ack(&self, out: &mut [u8], window: u16) -> usize {
        self.write(out, self.next, ACK, &[], window)
    }

    /// Breaks the connection off: a listener who has heard enough.
    pub fn stop(&self, out: &mut [u8]) -> usize {
        self.write(out, self.next, RST | ACK, &[], 0)
    }

    /// Takes a segment; `free` is the room for data. None: not ours.
    pub fn take(&mut self, from: [u8; 4], seg: &[u8], free: usize) -> Option<Got> {
        if from != self.to || seg.len() < 20 {
            return None;
        }
        let w = |k: usize| u16::from_be_bytes([seg[k], seg[k + 1]]);
        let d = |k: usize| u32::from_be_bytes([seg[k], seg[k + 1], seg[k + 2], seg[k + 3]]);
        if w(0) != self.port || w(2) != self.mine || checksum(from, self.me, seg) != 0 {
            return None;
        }
        let (seq, acked, flags) = (d(4), d(8), seg[13]);
        let head = (seg[12] >> 4) as usize * 4;
        if head < 20 || head > seg.len() {
            return None;
        }
        // An acknowledgement of something we did send.
        let good_ack = flags & ACK != 0 && acked.wrapping_sub(self.una) <= self.next.wrapping_sub(self.una);
        if flags & RST != 0 {
            // Only one that fits the numbers counts (RFC 5961).
            let fits = if self.state == State::Opening { good_ack && acked == self.next } else { seq == self.want };
            if fits {
                self.state = State::Refused;
            }
            return Some(Got::default());
        }
        if self.state == State::Opening {
            if flags & (SYN | ACK) != SYN | ACK || acked != self.next {
                return Some(Got::default());
            }
            self.una = acked;
            self.want = seq.wrapping_add(1);
            self.state = State::Open;
            return Some(Got { ack: true, data: (0, 0) });
        }
        if good_ack {
            self.una = acked;
        }
        let len = seg.len() - head;
        if len == 0 && flags & (FIN | SYN) == 0 {
            // Also a question whether we are still here (keep-alive).
            return Some(Got { ack: seq != self.want, data: (0, 0) });
        }
        // How much of it we have already.
        let old = self.want.wrapping_sub(seq) as usize;
        if old > len || self.state != State::Open {
            return Some(Got { ack: true, data: (0, 0) });
        }
        let fresh = (len - old).min(free);
        self.want = self.want.wrapping_add(fresh as u32);
        if flags & FIN != 0 && fresh == len - old {
            self.want = self.want.wrapping_add(1);
            self.state = State::Ended;
        }
        Some(Got { ack: true, data: (head + old, head + old + fresh) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ME: [u8; 4] = [10, 0, 2, 15];
    const THEM: [u8; 4] = [10, 0, 2, 2];

    /// The other side, by hand.
    fn theirs(seq: u32, ack: u32, flags: u8, data: &[u8]) -> Vec<u8> {
        let mut s = vec![0u8; 20 + data.len()];
        s[0..2].copy_from_slice(&80u16.to_be_bytes());
        s[2..4].copy_from_slice(&4000u16.to_be_bytes());
        s[4..8].copy_from_slice(&seq.to_be_bytes());
        s[8..12].copy_from_slice(&ack.to_be_bytes());
        s[12] = 0x50;
        s[13] = flags;
        s[20..].copy_from_slice(data);
        let c = checksum(THEM, ME, &s);
        s[16..18].copy_from_slice(&c.to_be_bytes());
        s
    }

    fn opened(seed: u32, first: u32) -> Conn {
        let mut c = Conn::new(ME, 4000, THEM, 80, seed);
        let mut b = [0u8; 1500];
        let n = c.open(&mut b, 8192);
        assert_eq!((n, b[13], checksum(ME, THEM, &b[..n])), (24, SYN, 0));
        let got = c.take(THEM, &theirs(first, seed.wrapping_add(1), SYN | ACK, &[]), 100);
        assert_eq!(got, Some(Got { ack: true, data: (0, 0) }));
        assert!(c.state == State::Open && c.all_sent());
        c
    }

    #[test]
    fn opens_sends_and_reads_to_the_end() {
        // The numbers go over the top on the way.
        let mut c = opened(u32::MAX - 2, u32::MAX);
        let mut b = [0u8; 1500];
        let n = c.send(&mut b, b"GET /", 8192, false);
        assert_eq!((&b[20..n], c.all_sent()), (&b"GET /"[..], false));
        let me = c.next;
        let seg = theirs(0, me, ACK, b"abcdef");
        assert_eq!(c.take(THEM, &seg, 100), Some(Got { ack: true, data: (20, 26) }));
        assert!(c.all_sent());
        // The same again brings nothing; an overlap only its new part.
        assert_eq!(c.take(THEM, &seg, 100).unwrap().data, (26, 26));
        assert_eq!(c.take(THEM, &theirs(3, me, ACK, b"defGHI"), 100).unwrap().data, (23, 26));
        assert_eq!(c.take(THEM, &theirs(9, me, ACK | FIN, b"j"), 100).unwrap().data, (20, 21));
        assert_eq!(c.state, State::Ended);
    }

    #[test]
    fn a_hole_waits_and_a_full_buffer_takes_a_part() {
        let mut c = opened(5, 100);
        let me = c.next;
        assert_eq!(c.take(THEM, &theirs(105, me, ACK, b"late"), 100), Some(Got { ack: true, data: (0, 0) }));
        assert_eq!(c.take(THEM, &theirs(101, me, ACK | FIN, b"early"), 3).unwrap().data, (20, 23));
        // The end does not count while something before it is missing.
        assert_eq!(c.state, State::Open);
        assert_eq!(c.take(THEM, &theirs(101, me, ACK | FIN, b"early"), 9).unwrap().data, (23, 25));
        assert_eq!(c.state, State::Ended);
    }

    #[test]
    fn strangers_and_damage_are_not_ours() {
        let mut c = opened(5, 100);
        let me = c.next;
        let mut seg = theirs(101, me, ACK, b"hello");
        assert_eq!(c.take([1, 2, 3, 4], &seg, 100), None);
        seg[22] ^= 1;
        assert_eq!(c.take(THEM, &seg, 100), None);
        // A break with the wrong number is a stranger's guess.
        c.take(THEM, &theirs(500, me, RST, &[]), 100);
        assert_eq!(c.state, State::Open);
        c.take(THEM, &theirs(101, me, RST, &[]), 100);
        assert_eq!(c.state, State::Refused);
        let mut c = Conn::new(ME, 4000, THEM, 80, 9);
        c.open(&mut [0u8; 64], 100);
        c.take(THEM, &theirs(0, 10, RST | ACK, &[]), 100);
        assert_eq!(c.state, State::Refused);
        // Any bytes at all are safe to take.
        let mut x = 7u32;
        for n in 0..3000 {
            let junk: Vec<u8> = (0..n % 90)
                .map(|_| {
                    x = x.wrapping_mul(1103515245).wrapping_add(12345);
                    (x >> 16) as u8
                })
                .collect();
            c.take(THEM, &junk, 10);
        }
    }
}
