//! arena22: Arena 22: Day One (step 1378) in a window of its own.
//!
//! The rules and the drawing are in neo-arena22 (tested without a
//! screen); here the window, the keys, the clock and the speed test.
//! Neo DOS starts it with `ARENA22` and gives it RAM: as handle 0, with
//! `arena22.cfg` in it:
//!
//! - `lang sr` or `lang en`: the language to start in (J switches);
//! - `mode play` (the default) or `mode bench`: the speed test draws the
//!   demo for 300 frames as fast as it can and writes `arena22.out`
//!   (frames, the first frame's time, the whole time, the most objects
//!   drawn), which `ARENA22 BENCH` reads.
//!
//! It returns the awards the day earned (bit k = `neo_trophy::DAY_ONE[k]`)
//! plus 1 << 16 when the day was finished; Neo DOS gives the awards
//! (`TROPHY`). In the speed test it returns the frames drawn.

#![no_std]
#![no_main]

use neo_arena22::{draw, Game, Input, Key, Paint, H, HZ, W};
use neo_gfx::{Event, Window};
use neo_rt::Error;

const DIR: u64 = 0;
const BENCH_FRAMES: u64 = 300;
/// Ends by itself after this long with no key on the title or the
/// awards (2 minutes): a game left open does not keep the CPU busy.
const IDLE_TICKS: u32 = 120 * HZ;

struct Pen<'a>(&'a neo_gfx::Canvas);
impl Paint for Pen<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.0.rect(x, y, w, h, c);
    }
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        self.0.disc(cx, cy, r, c);
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u32) {
        self.0.line(x0, y0, x1, y1, thick, c);
    }
    fn text(&mut self, x: i32, y: i32, s: &str, scale: i32, c: u32) -> i32 {
        self.0.text(x, y, s, scale, c)
    }
}

/// The settings Neo DOS left in RAM:arena22.cfg: Serbian?, the speed test?
fn settings() -> (bool, bool) {
    let mut buf = [0u8; 128];
    let n = match neo_rt::open(DIR, "arena22.cfg") {
        Ok(f) => {
            let n = neo_rt::read(f, &mut buf, 0).unwrap_or(0);
            let _ = neo_rt::close(f);
            n
        }
        Err(_) => 0,
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut sr = true;
    let mut bench = false;
    for line in text.lines() {
        let mut w = line.split_whitespace();
        match (w.next(), w.next()) {
            (Some("lang"), Some(l)) => sr = !l.eq_ignore_ascii_case("en"),
            (Some("mode"), Some(m)) => bench = m.eq_ignore_ascii_case("bench"),
            _ => {}
        }
    }
    (sr, bench)
}

fn clock() -> (u64, u64) {
    neo_rt::stats().map(|s| (s.ticks, s.hz.max(1))).unwrap_or((0, 100))
}

fn ms_since(start: u64) -> u64 {
    let (now, hz) = clock();
    now.saturating_sub(start) * 1000 / hz
}

/// The speed test: the demo drawn as fast as it goes.
fn bench(win: &Window, sr: bool) -> Result<i64, Error> {
    let mut g = Game::attract(22, sr);
    let (start, _) = clock();
    let mut first = 0;
    let mut most = 0;
    for f in 0..BENCH_FRAMES {
        g.step(Input::default());
        most = most.max(draw(&g, &mut Pen(&win.canvas)));
        win.drawn()?;
        if f == 0 {
            first = ms_since(start);
        }
        if let Some(Event::Quit) = win.poll()? {
            break;
        }
    }
    let total = ms_since(start);
    let mut out = [0u8; 200];
    let mut n = 0;
    let mut put = |s: &[u8]| {
        let k = s.len().min(out.len() - n);
        out[n..n + k].copy_from_slice(&s[..k]);
        n += k;
    };
    put(b"arena22.out");
    for (key, v) in [("frames", BENCH_FRAMES), ("first_ms", first), ("total_ms", total), ("objects", most as u64)] {
        put(key.as_bytes());
        put(b" ");
        let mut t = [0u8; 20];
        put(fmt(v, &mut t).as_bytes());
        put(b"\n");
    }
    let _ = neo_rt::put(DIR, &out[..n], "arena22.out".len());
    let _ = win.close();
    Ok(BENCH_FRAMES as i64)
}

fn fmt(v: u64, buf: &mut [u8; 20]) -> &str {
    let mut n = v;
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 || i == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

/// Typed bytes into the game's keys; the arrows come as `ESC [ A`.
struct Keys {
    esc: u8,
    esc_wait: u32,
    /// The direction held, and for how many more ticks (key repeat keeps
    /// it held).
    dx: i32,
    dy: i32,
    hold: u32,
    fire: u32,
    fire2: u32,
}

/// Ticks a typed direction stays held (longer than the key repeat's
/// first wait).
const HOLD: u32 = 16;

impl Keys {
    fn byte(&mut self, b: u8, g: &mut Game) -> bool {
        if self.esc == 1 {
            if b == b'[' {
                self.esc = 2;
                return true;
            }
            self.esc = 0;
            if !g.key(Key::Esc) {
                return false;
            }
        } else if self.esc == 2 {
            self.esc = 0;
            return match b {
                b'A' => self.dir(0, -1, Key::Up, g),
                b'B' => self.dir(0, 1, Key::Down, g),
                b'C' => self.dir(1, 0, Key::Right, g),
                b'D' => self.dir(-1, 0, Key::Left, g),
                _ => true,
            };
        }
        let ctrl = neo_gfx::modifiers() & neo_keys_ctrl() != 0;
        match b {
            0x1B => {
                self.esc = 1;
                self.esc_wait = 3;
                true
            }
            b' ' if ctrl => self.second(g),
            b' ' => {
                self.fire = 2;
                g.key(Key::Fire)
            }
            b'x' | b'X' | 0x00 => self.second(g),
            b'\r' | b'\n' => g.key(Key::Enter),
            b'w' | b'W' => self.dir(0, -1, Key::Up, g),
            b's' | b'S' => self.dir(0, 1, Key::Down, g),
            b'a' | b'A' => self.dir(-1, 0, Key::Left, g),
            b'd' | b'D' => self.dir(1, 0, Key::Right, g),
            b'h' | b'H' => g.key(Key::Hint),
            b'j' | b'J' => g.key(Key::Lang),
            b'l' | b'L' => g.key(Key::Level),
            b'p' | b'P' => g.key(Key::Esc),
            b'q' | b'Q' if matches!(g.phase, neo_arena22::Phase::Title | neo_arena22::Phase::End) => false,
            b'1'..=b'3' => g.key(Key::Num(b - b'0')),
            _ => true,
        }
    }

    fn second(&mut self, g: &mut Game) -> bool {
        self.fire2 = 2;
        g.key(Key::Fire2)
    }

    fn dir(&mut self, dx: i32, dy: i32, k: Key, g: &mut Game) -> bool {
        // Two keys held together make a diagonal: a key of the other axis
        // while one is held adds to it.
        let other = (dx != 0 && self.dx == 0 && self.dy != 0) || (dy != 0 && self.dy == 0 && self.dx != 0);
        if self.hold > 0 && other {
            if dx != 0 {
                self.dx = dx;
            } else {
                self.dy = dy;
            }
        } else {
            self.dx = dx;
            self.dy = dy;
        }
        self.hold = HOLD;
        g.key(k)
    }

    /// One tick: what is held now. A lone Esc becomes Esc after 3 ticks.
    fn tick(&mut self, g: &mut Game) -> (Input, bool) {
        let mut go = true;
        if self.esc == 1 {
            self.esc_wait = self.esc_wait.saturating_sub(1);
            if self.esc_wait == 0 {
                self.esc = 0;
                go = g.key(Key::Esc);
            }
        }
        let held = self.hold > 0;
        let i = Input {
            dx: if held { self.dx } else { 0 },
            dy: if held { self.dy } else { 0 },
            fire: self.fire > 0,
            fire2: self.fire2 > 0,
        };
        self.hold = self.hold.saturating_sub(1);
        self.fire = self.fire.saturating_sub(1);
        self.fire2 = self.fire2.saturating_sub(1);
        (i, go)
    }
}

/// neo_keys::CTRL, without the whole crate.
const fn neo_keys_ctrl() -> u64 {
    2
}

fn run() -> Result<i64, Error> {
    let (sr, bench_mode) = settings();
    let win = Window::open("Arena 22", W, H)?;
    if bench_mode {
        return bench(&win, sr);
    }
    let (now, hz) = clock();
    let mut g = Game::new(now as u32 ^ 0x2126, sr);
    let mut keys = Keys { esc: 0, esc_wait: 0, dx: 0, dy: 0, hold: 0, fire: 0, fire2: 0 };
    // One game tick every 1/50 s, in the system's timer ticks.
    let per = (hz / HZ as u64).max(1);
    let mut quiet = 0u32;
    'game: loop {
        while let Some(e) = win.poll()? {
            quiet = 0;
            match e {
                Event::Quit => break 'game,
                Event::Key(b) => {
                    if !keys.byte(b, &mut g) {
                        break 'game;
                    }
                }
                Event::Click { x, y, buttons } if buttons & 1 != 0 => g.click(x, y),
                _ => {}
            }
        }
        let (input, go) = keys.tick(&mut g);
        if !go {
            break;
        }
        g.step(input);
        draw(&g, &mut Pen(&win.canvas));
        win.drawn()?;
        quiet = quiet.saturating_add(1);
        let waiting =
            matches!(g.phase, neo_arena22::Phase::Title | neo_arena22::Phase::End | neo_arena22::Phase::Attract)
                || g.paused;
        if waiting && quiet > IDLE_TICKS {
            break;
        }
        neo_rt::sleep(per);
    }
    let _ = win.close();
    Ok(g.awards as i64 | if g.stats.day_done { 1 << 16 } else { 0 })
}

neo_rt::version!("arena22 0.1 (24.12.2026)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    run().unwrap_or(-1)
}
