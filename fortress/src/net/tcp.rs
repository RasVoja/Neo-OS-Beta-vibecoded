//! One TCP connection at a time for Neo DOS (step 1346, `hardware` call
//! 55): internet radio and its station list. The numbers are
//! `neo-net.library`'s; here are the frames and the data that waits. The
//! card is polled while the program reads, as everywhere in `net`.
//!
//! The buffer's first byte says what to do: `O` open (`host port`), `S`
//! send (two bytes of length, then the data), `R` read (the answer: a
//! byte of state, then the data), `C` close.

use super::*;
use alloc::collections::VecDeque;
use neo_net::tcp::{Conn, State};

/// What may wait to be read; it fits the cards' 32 receive buffers.
const ROOM: usize = 32 * 1024;

struct Stream {
    conn: Conn,
    mac: [u8; 6],
    data: VecDeque<u8>,
    /// The room the other side heard of last.
    told: usize,
}

static STREAM: SpinLock<Option<Stream>> = SpinLock::new(None);
static PORT: core::sync::atomic::AtomicU16 = core::sync::atomic::AtomicU16::new(0);

impl Stream {
    fn window(&self) -> u16 {
        ROOM.saturating_sub(self.data.len()) as u16
    }

    fn put(&self, e: &mut Card, seg: &[u8]) {
        let me = e.mac;
        e.send(&ether(self.mac, me, 0x0800, &ipv4(6, self.conn.me, self.conn.to, seg)));
    }

    /// Takes one segment, waiting `ms` for it. False when none came.
    fn poll(&mut self, e: &mut Card, ms: u64) -> bool {
        let to = self.conn.to;
        let Some(seg) = wait_for(e, Some(self.conn.me), ms, |f| {
            let ihl = (f.get(14).copied().unwrap_or(0) & 0xF) as usize * 4;
            if f.len() < 14 + 20 || ihl < 20 || f[12..14] != [8, 0] || f[23] != 6 || f[26..30] != to {
                return None;
            }
            // A piece of a larger packet is not a segment.
            if f[20] & 0x3F != 0 || f[21] != 0 {
                return None;
            }
            // The packet's own length: short frames are padded.
            let end = 14 + u16::from_be_bytes([f[16], f[17]]) as usize;
            f.get(14 + ihl..end).map(|s| s.to_vec())
        }) else {
            return false;
        };
        let free = ROOM.saturating_sub(self.data.len());
        let Some(got) = self.conn.take(to, &seg, free) else { return true };
        self.data.extend(&seg[got.data.0..got.data.1]);
        if got.ack {
            let mut b = [0u8; 32];
            let n = self.conn.ack(&mut b, self.window());
            self.put(e, &b[..n]);
            self.told = self.window() as usize;
        }
        true
    }

    /// Polls until `done`, at most `ms`.
    fn until(&mut self, e: &mut Card, ms: u64, done: impl Fn(&Stream) -> bool) -> bool {
        let start = crate::arch::boot_ms().unwrap_or(0);
        for _ in 0..ms {
            if done(self) {
                return true;
            }
            if crate::arch::boot_ms().unwrap_or(0) >= start + ms {
                break;
            }
            self.poll(e, 10);
        }
        done(self)
    }
}

fn open(words: &str) -> String {
    let (host, port) = words.trim().split_once(' ').unwrap_or((words.trim(), "80"));
    let Ok(port) = port.trim().parse::<u16>() else { return String::from("error a port is a number") };
    close();
    let done = with_net(|net| -> Result<Stream, String> {
        ensure_lease(net)?;
        let to = resolve(net, host)?;
        let lease = net.lease.unwrap_or_default();
        // In our own network straight to it, else through the gateway.
        let near = (0..4).all(|k| to[k] & lease.mask[k] == lease.ip[k] & lease.mask[k]) && to != lease.gateway;
        let mac = if near {
            let Some((_, e)) = net.card.as_mut() else { return Err(String::from("no card Neo drives")) };
            arp(e, lease.ip, to).ok_or_else(|| alloc::format!("{} did not answer ARP", ip_text(&to)))?
        } else {
            gateway_mac(net)?
        };
        let Some((_, e)) = net.card.as_mut() else { return Err(String::from("no card Neo drives")) };
        let seed = (crate::arch::boot_ms().unwrap_or(0) as u32).wrapping_mul(0x9E37_79B1)
            ^ (crate::clock::unix_seconds() as u32).rotate_left(16);
        // A port of its own for each connection.
        let mine = 49152 + (PORT.fetch_add(1, Ordering::Relaxed).wrapping_add(seed as u16) & 0x3FFF);
        let mut s = Stream { conn: Conn::new(lease.ip, mine, to, port, seed), mac, data: VecDeque::new(), told: ROOM };
        for wait in [1_000, 2_000, 3_000] {
            let mut b = [0u8; 32];
            let n = s.conn.open(&mut b, s.window());
            s.put(e, &b[..n]);
            if s.until(e, wait, |s| s.conn.state != State::Opening) {
                break;
            }
        }
        match s.conn.state {
            State::Opening => Err(alloc::format!("{} does not answer on port {}", host, port)),
            State::Refused => Err(alloc::format!("{} refused port {}", host, port)),
            _ => Ok(s),
        }
    });
    match done {
        None => String::from("error the network is busy, or not started"),
        Some(Err(why)) => alloc::format!("error {}", why),
        Some(Ok(s)) => {
            *STREAM.lock() = Some(s);
            String::from("ok")
        }
    }
}

/// Runs `f` with the connection and the card, both out of their locks.
fn with<T>(f: impl FnOnce(&mut Stream, &mut Card) -> T) -> Option<T> {
    let mut s = STREAM.lock().take()?;
    let out = with_net(|net| net.card.as_mut().map(|(_, e)| f(&mut s, e))).flatten();
    *STREAM.lock() = Some(s);
    out
}

fn send(data: &[u8]) -> String {
    let done = with(|s, e| {
        for piece in data.chunks(neo_net::tcp::MSS as usize) {
            let mut arrived = false;
            for (k, wait) in [500, 1_000, 2_000].into_iter().enumerate() {
                let mut b = [0u8; 1500];
                let n = s.conn.send(&mut b, piece, s.window(), k > 0);
                s.put(e, &b[..n]);
                arrived = s.until(e, wait, |s| s.conn.all_sent() || s.conn.state == State::Refused);
                if arrived {
                    break;
                }
            }
            if !arrived || s.conn.state == State::Refused {
                return false;
            }
        }
        true
    });
    String::from(if done == Some(true) { "ok" } else { "error the connection broke" })
}

/// Fills `out[1..]` with what came; `out[0]` 1 more may come, 2 the end,
/// 3 no connection. Waits 20 ms at most.
fn read(out: &mut [u8]) -> usize {
    let got = with(|s, e| {
        let mut wait = if s.data.is_empty() { 20 } else { 1 };
        // At most what the cards hold, so that this always ends.
        for _ in 0..64 {
            if s.conn.state != State::Open || s.window() == 0 || !s.poll(e, wait) {
                break;
            }
            wait = 1;
        }
        let n = s.data.len().min(out.len() - 1);
        for (to, b) in out[1..].iter_mut().zip(s.data.drain(..n)) {
            *to = b;
        }
        // The other side waits while we have no room: say there is again.
        if s.conn.state == State::Open && s.told < ROOM / 2 && s.window() as usize >= ROOM / 2 {
            let mut b = [0u8; 32];
            let k = s.conn.ack(&mut b, s.window());
            s.put(e, &b[..k]);
            s.told = s.window() as usize;
        }
        out[0] = match s.conn.state {
            _ if !s.data.is_empty() => 1,
            State::Open | State::Opening => 1,
            State::Ended => 2,
            State::Refused => 3,
        };
        1 + n
    });
    got.unwrap_or_else(|| {
        // The network is in use for a moment, or nothing is open.
        out[0] = if STREAM.lock().is_some() { 1 } else { 3 };
        1
    })
}

fn close() {
    with(|s, e| {
        if s.conn.state != State::Refused {
            let mut b = [0u8; 32];
            let n = s.conn.stop(&mut b);
            s.put(e, &b[..n]);
        }
    });
    *STREAM.lock() = None;
}

/// `hardware` call 55; the answer goes into the same buffer.
pub fn call(b: &mut [u8]) -> usize {
    let text = match b.first() {
        Some(b'O') => {
            let end = b.iter().take(256).position(|&c| c == 0).unwrap_or(b.len().min(256));
            open(core::str::from_utf8(&b[1..end]).unwrap_or(""))
        }
        Some(b'S') if b.len() >= 3 => {
            let n = u16::from_le_bytes([b[1], b[2]]) as usize;
            match b.get(3..3 + n) {
                Some(data) => send(&data.to_vec()),
                None => String::from("error the length is wrong"),
            }
        }
        Some(b'R') if b.len() >= 2 => return read(b),
        Some(b'C') => {
            close();
            String::from("ok")
        }
        _ => String::from("error O, S, R or C"),
    };
    let n = text.len().min(b.len());
    b[..n].copy_from_slice(&text.as_bytes()[..n]);
    n
}
