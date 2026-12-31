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
//!   drawn, and how long one mix of every sound took), which `ARENA22
//!   BENCH` reads;
//! - `sound off`, `sound speakers` or `sound headphones` and `volume 0`
//!   to `100` (`GAMESOUND`, step 797): the sounds are placed in the arena
//!   by `neo-3dsound` and played with `neo_rt::play_mix`, which does not
//!   wait; M changes the sound while playing;
//! - `moments <font|off> [<volume>]` (step 1468): the sound font of the
//!   desk, so a round won, lost or begun sounds in its voice, mixed with
//!   the arena and never louder than it (`neo-sound.library`).
//!
//! It returns the awards the day earned (bit k = `neo_trophy::DAY_ONE[k]`)
//! plus 1 << 16 when the day was finished; Neo DOS gives the awards
//! (`TROPHY`). In the speed test it returns the frames drawn.

#![no_std]
#![no_main]

use neo_3dsound::{Mixer, Out, Place, Sfx, MAX_FRAMES, RATE};
use neo_arena22::{draw, Game, Input, Key, Paint, H, HZ, W};
use neo_gfx::{Event, Window};
use neo_rt::Error;
use neo_sound::Sound;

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

/// What Neo DOS left in RAM:arena22.cfg.
struct Settings {
    sr: bool,
    bench: bool,
    out: Out,
    volume: u8,
    moments: Sound,
}

/// The mix handed to the system (0.9 s, stereo).
static mut MIX: [i16; 2 * MAX_FRAMES] = [0; 2 * MAX_FRAMES];

fn mix_buf() -> &'static mut [i16; 2 * MAX_FRAMES] {
    // One thread; the buffer is only used between two calls.
    unsafe { &mut *core::ptr::addr_of_mut!(MIX) }
}

/// The moment playing now (step 1468): its samples and how far it is.
struct Moments {
    sound: Sound,
    len: usize,
    at: usize,
}

static mut MOMENT: [i16; neo_sound::MAX_SAMPLES] = [0; neo_sound::MAX_SAMPLES];

fn moment_buf() -> &'static mut [i16; neo_sound::MAX_SAMPLES] {
    // One thread; read only between two calls of `play`.
    unsafe { &mut *core::ptr::addr_of_mut!(MOMENT) }
}

impl Moments {
    /// `play_moment` of neo-sound.library: the word in the desk's font.
    fn play(&mut self, word: &str) {
        self.len = self.sound.play_moment(word, moment_buf()).len();
        self.at = 0;
    }
}

/// What the game's new phase sounds like.
fn word_of(p: neo_arena22::Phase) -> Option<&'static str> {
    use neo_arena22::Phase;
    match p {
        Phase::Round(_) => Some("attention"),
        Phase::Lost(_) => Some("error"),
        Phase::Upgrade(_) | Phase::Story => Some("done"),
        _ => None,
    }
}

/// The sounds of this tick into the mixer; when any started, the mix from
/// now on goes to the system (it replaces what was playing).
fn hear(g: &mut Game, m: &mut Mixer, mo: &mut Moments) {
    let mut fresh = mo.at == 0 && mo.len > 0;
    for &(s, x, y) in g.take_sounds() {
        fresh |= m.play(s, Place::new(x, y, 0));
    }
    m.listener = Place::new(g.px, g.py, 0);
    if fresh {
        let buf = mix_buf();
        let mut n = m.render(buf);
        let left = &moment_buf()[mo.at..mo.len];
        if m.out != Out::Off && !left.is_empty() {
            // Silence behind the mix, as long as the moment still lasts.
            let to = left.len().clamp(n, MAX_FRAMES);
            buf[2 * n..2 * to].fill(0);
            n = to;
            neo_sound::mix_stereo(&mut buf[..2 * n], left);
        }
        if n > 0 {
            let _ = neo_rt::play_mix(DIR, &mut buf[..2 * n]);
        }
    }
    m.advance(RATE as usize / HZ as usize);
    mo.at = (mo.at + RATE as usize / HZ as usize).min(mo.len);
}

fn settings() -> Settings {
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
    let mut st = Settings { sr: true, bench: false, out: Out::Speakers, volume: 70, moments: Sound::QUIET };
    for line in text.lines() {
        if let Some(s) = Sound::parse(line) {
            st.moments = s;
            continue;
        }
        let mut w = line.split_whitespace();
        match (w.next(), w.next()) {
            (Some("lang"), Some(l)) => st.sr = !l.eq_ignore_ascii_case("en"),
            (Some("mode"), Some(m)) => st.bench = m.eq_ignore_ascii_case("bench"),
            (Some("sound"), Some(o)) => st.out = Out::parse(o).unwrap_or(Out::Speakers),
            (Some("volume"), Some(v)) => st.volume = v.parse::<u8>().unwrap_or(70).min(100),
            _ => {}
        }
    }
    st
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
    // One mix of every sound at once, the way a busy moment sounds.
    let (t0, _) = clock();
    let mut m = Mixer::new(Out::Headphones, 70);
    for (k, s) in Sfx::ALL.into_iter().enumerate() {
        m.play(s, Place::new(k as i32 * 300 - 1200, -400, 0));
    }
    let mut frames = 0;
    for _ in 0..10 {
        frames = m.render(mix_buf());
    }
    let mix = ms_since(t0);
    let mut out = [0u8; 200];
    let mut n = 0;
    let mut put = |s: &[u8]| {
        let k = s.len().min(out.len() - n);
        out[n..n + k].copy_from_slice(&s[..k]);
        n += k;
    };
    put(b"arena22.out");
    for (key, v) in [
        ("frames", BENCH_FRAMES),
        ("first_ms", first),
        ("total_ms", total),
        ("objects", most as u64),
        ("mix10_ms", mix),
        ("mix_frames", frames as u64),
    ] {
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
    /// M was typed: the next sound setting.
    sound_key: bool,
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
            b'm' | b'M' => {
                self.sound_key = true;
                true
            }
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
    let st = settings();
    // A game keeps its own colours in the high-contrast look (step 1500).
    neo_gfx::contrast::keep_own();
    let win = Window::open("Arena 22", W, H)?;
    if st.bench {
        return bench(&win, st.sr);
    }
    let (now, hz) = clock();
    let mut g = Game::new(now as u32 ^ 0x2126, st.sr);
    let mut mixer = Mixer::new(st.out, st.volume);
    // Into the screen: the far side of the arena (small x + y).
    mixer.facing = (-256, -256);
    let mut keys = Keys { esc: 0, esc_wait: 0, dx: 0, dy: 0, hold: 0, fire: 0, fire2: 0, sound_key: false };
    // One game tick every 1/50 s, in the system's timer ticks.
    let per = (hz / HZ as u64).max(1);
    let mut quiet = 0u32;
    let mut moments = Moments { sound: st.moments, len: 0, at: 0 };
    moments.sound.volume = moments.sound.volume.min(st.volume);
    let mut phase = g.phase;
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
        if keys.sound_key {
            keys.sound_key = false;
            mixer.out = match mixer.out {
                Out::Off => Out::Speakers,
                Out::Speakers => Out::Headphones,
                Out::Headphones => Out::Off,
            };
            const SAID: [(&str, &str); 3] = [
                ("Zvuk: isključen (M)", "Sound: off (M)"),
                ("Zvuk: zvučnici (M)", "Sound: speakers (M)"),
                ("Zvuk: slušalice (M)", "Sound: headphones (M)"),
            ];
            g.hint = Some(SAID[mixer.out as usize]);
            g.hint_ticks = 2 * HZ as i32;
        }
        g.step(input);
        if g.phase != phase {
            phase = g.phase;
            if let Some(w) = word_of(phase) {
                moments.play(w);
            }
        }
        hear(&mut g, &mut mixer, &mut moments);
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
