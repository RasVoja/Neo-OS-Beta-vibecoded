//! The host at work outside Neo: talks H4 with `scripts/bluetooth-sim.py
//! --h4 <socket>` (pretend keyboards and mice), pairs with each device the
//! words name and prints what they do.
//!
//!     cargo run -p neo-bluetooth --example room -- <socket> <number file> <seconds> <address>...
use neo_bluetooth::{hid::Input, host::*};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

struct Wire {
    s: UnixStream,
    save: bool,
}

impl Air for Wire {
    fn command(&mut self, p: &[u8]) {
        if std::env::var("PACKETS").is_ok() {
            println!("> {:02x?}", &p[..p.len().min(20)]);
        }
        let _ = self.s.write_all(&[&[1], p].concat());
    }
    fn data(&mut self, p: &[u8]) {
        let _ = self.s.write_all(&[&[2], p].concat());
    }
    fn random(&mut self, out: &mut [u8]) {
        let _ = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(out));
    }
    fn input(&mut self, i: Input) {
        println!("input {:?}", i);
    }
    fn save(&mut self) {
        self.save = true;
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s = UnixStream::connect(&a[1]).unwrap();
    s.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
    let mut air = Wire { s, save: false };
    let mut h = Host::new();
    let kept = std::env::var("KEPT").ok();
    if let Some(t) = kept.as_ref().and_then(|k| std::fs::read_to_string(k).ok()) {
        h.remember(&t);
    }
    let began = Instant::now();
    h.start(&mut air);
    let (mut rx, mut b) = (Vec::new(), [0; 4096]);
    let (mut news, mut wishes, mut asked) = (0, a[4..].to_vec(), false);
    while began.elapsed().as_secs() < a[3].parse().unwrap() {
        if let Ok(n) = air.s.read(&mut b) {
            rx.extend_from_slice(&b[..n]);
        }
        loop {
            let n = match rx.first() {
                Some(4) if rx.len() >= 3 => 3 + rx[2] as usize,
                Some(2) if rx.len() >= 5 => 5 + u16::from_le_bytes([rx[3], rx[4]]) as usize,
                _ => break,
            };
            if rx.len() < n {
                break;
            }
            let p: Vec<u8> = rx.drain(..n).collect();
            if std::env::var("PACKETS").is_ok() {
                println!("< {:02x?}", p);
            }
            if p[0] == 4 {
                h.event(&p[1..], &mut air)
            } else {
                h.data(&p[1..], &mut air)
            }
        }
        h.tick(began.elapsed().as_millis() as u64, &mut air);
        if h.phase == Phase::Ready && !asked && !wishes.is_empty() {
            asked = h.ask("scan", &mut air);
        }
        if h.news != news {
            news = h.news;
            let mut t = String::new();
            h.tell(&mut t).unwrap();
            println!("-- {:.1}\n{}", began.elapsed().as_secs_f32(), t);
            if let Some(n) = t.lines().find_map(|l| l.split(" type ").nth(1)) {
                std::fs::write(&a[2], n).unwrap();
            }
            if t.contains(" same ") {
                h.ask("yes", &mut air);
            }
            if !t.contains("pairing ") {
                if let Some(k) = wishes.iter().position(|w| t.contains(w.as_str()) && t.contains("Neo test")) {
                    let line = t.lines().find(|l| l.contains(&wishes[k])).unwrap();
                    if line.contains("Neo test") {
                        let w = wishes.remove(k);
                        println!("pair {}: {}", w, h.ask(&format!("pair {}", w), &mut air));
                        asked = false;
                    }
                }
            }
        }
        if std::mem::take(&mut air.save) {
            let mut t = String::new();
            h.keep(&mut t).unwrap();
            println!("saved {} paired", t.lines().count());
            if let Some(k) = &kept {
                std::fs::write(k, t).unwrap();
            }
        }
    }
}
