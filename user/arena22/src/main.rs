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
//! - `mix <droids> <weapons> <world> <signs> modern|retro on|off` (step
//!   1645): how loud each group of sounds is, how they are made, and
//!   whether they are also shown on the screen (C while playing);
//! - `opts <words>` (steps 1632 and 1633): mouse, keys or both, the
//!   mouse's speed, the physics (`neo_arena22::Options`); changed while
//!   playing (K, F), they go back in `arena22.out` and Neo DOS keeps them;
//! - `builds <n> <n> <n> <n>` (steps 1644 and 1639): the upgrades each robot
//!   had the last time and the droids you have met, a bit each; they go back
//!   the same way;
//! - `moments <font|off> [<volume>]` (step 1468): the sound font of the
//!   desk, so a round won, lost or begun sounds in its voice, mixed with
//!   the arena and never louder than it (`neo-sound.library`).
//!
//! **The mouse and the keys** (step 1632): in a running round the window
//! holds them (`Window::hold`): every key is known down and up, so two and
//! three at once work, and the mouse turns the robot however far it goes.
//! Esc, P or the Win key give the pointer back and pause.
//!
//! It returns the awards the day earned (bit k = `neo_trophy::DAY_ONE[k]`)
//! plus 1 << 16 when the day was finished; Neo DOS gives the awards
//! (`TROPHY`). In the speed test it returns the frames drawn.

#![no_std]
#![no_main]

use neo_3dsound::{Mixer, Out, Place, Sfx, MAX_FRAMES, RATE};
use neo_arena22::{draw, Game, Input, Key, Options, Paint, Phase, H, HZ, W};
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
    opts: Options,
    /// The last upgrades of each robot (step 1644).
    builds: [u16; 3],
    /// The droids seen before, a bit each (step 1639).
    met: u8,
    /// Step 1645: how loud each group is, the Retro sound, sound on screen.
    groups: [u8; 4],
    retro: bool,
    captions: bool,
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
fn word_of(p: Phase) -> Option<&'static str> {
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
    m.listener = Place::new(g.me.x(), g.me.y(), 0);
    m.facing = (neo_3dgui::cos(g.heading) / 64, neo_3dgui::sin(g.heading) / 64);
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
    let mut buf = [0u8; 256];
    let n = match neo_rt::open(DIR, "arena22.cfg") {
        Ok(f) => {
            let n = neo_rt::read(f, &mut buf, 0).unwrap_or(0);
            let _ = neo_rt::close(f);
            n
        }
        Err(_) => 0,
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut st = Settings {
        sr: true,
        bench: false,
        out: Out::Speakers,
        volume: 70,
        moments: Sound::QUIET,
        opts: Options::NEW,
        builds: [0; 3],
        met: 0,
        groups: [100; 4],
        retro: false,
        captions: false,
    };
    for line in text.lines() {
        if let Some(s) = Sound::parse(line) {
            st.moments = s;
            continue;
        }
        if let Some(o) = line.strip_prefix("opts ") {
            st.opts = Options::parse(o);
            continue;
        }
        if let Some(b) = line.strip_prefix("builds ") {
            let mut w = b.split(' ').map(|w| w.parse::<u16>().unwrap_or(0));
            for to in &mut st.builds {
                *to = w.next().unwrap_or(0);
            }
            st.met = w.next().unwrap_or(0) as u8;
            continue;
        }
        if let Some(m) = line.strip_prefix("mix ") {
            let mut w = m.split(' ');
            for g in &mut st.groups {
                *g = w.next().and_then(|v| v.parse().ok()).unwrap_or(100).min(100);
            }
            st.retro = w.next() == Some("retro");
            st.captions = w.next() == Some("on");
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

/// Keys by their place on the keyboard (the codes of neo-keys), so W A S D
/// are the same four on every layout.
mod code {
    pub const Q: usize = 16;
    pub const W: usize = 17;
    pub const E: usize = 18;
    pub const A: usize = 30;
    pub const S: usize = 31;
    pub const D: usize = 32;
    pub const CTRL: usize = 29;
    pub const X: usize = 45;
    pub const SPACE: usize = 57;
    pub const RIGHT_CTRL: usize = 97;
    pub const UP: usize = 103;
    pub const LEFT: usize = 105;
    pub const RIGHT: usize = 106;
    pub const DOWN: usize = 108;
}

/// A round or a try-out runs: the hands drive.
fn driving(g: &Game) -> bool {
    matches!(g.phase, Phase::Round(_) | Phase::Trial(_)) && !g.paused
}

/// What the hands do.
struct Hands {
    opts: Options,
    /// Typed escape codes (the arrows on the title come as `ESC [ A`).
    esc: u8,
    esc_wait: u32,
    /// The window holds the mouse and the keys, as far as we asked.
    held: bool,
    down: [bool; 128],
    buttons: u64,
    /// How the mouse went since the last tick.
    moved: (i32, i32),
    /// With the mouse alone: pushed ahead (100) or pulled back (-100).
    push: i32,
    /// Something is really held: `Held` came since the hold began. Without
    /// it a typed letter counts for a few ticks, as before step 1632.
    heard: bool,
    typed: [u32; 8],
    /// C, M, K or F was typed.
    change: u8,
}

/// Lines in one step of the wheel.
const LINES: i64 = 3;
/// Ticks a typed key counts as held (longer than the repeat's first wait).
const TYPED: u32 = 16;

impl Hands {
    fn new(opts: Options) -> Hands {
        Hands {
            opts,
            esc: 0,
            esc_wait: 0,
            held: false,
            down: [false; 128],
            buttons: 0,
            moved: (0, 0),
            push: 0,
            heard: false,
            typed: [0; 8],
            change: 0,
        }
    }

    fn free(&mut self) {
        self.down = [false; 128];
        self.buttons = 0;
        self.moved = (0, 0);
        self.push = 0;
        self.typed = [0; 8];
    }

    /// A typed byte: the menus, and the letters that do one thing. False
    /// ends the game.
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
                b'A' => self.way(0, Key::Up, g),
                b'B' => self.way(1, Key::Down, g),
                b'C' => self.way(3, Key::Right, g),
                b'D' => self.way(2, Key::Left, g),
                _ => true,
            };
        }
        match b {
            0x1B => {
                self.esc = 1;
                self.esc_wait = 3;
                true
            }
            b' ' => self.way(6, Key::Fire, g),
            b'x' | b'X' | 0x00 => self.way(7, Key::Fire2, g),
            b'\r' | b'\n' => g.key(Key::Enter),
            b'w' | b'W' => self.way(0, Key::Up, g),
            b's' | b'S' => self.way(1, Key::Down, g),
            b'a' | b'A' => self.way(2, Key::Left, g),
            b'd' | b'D' => self.way(3, Key::Right, g),
            b'q' | b'Q' if matches!(g.phase, Phase::Title | Phase::End) => false,
            b'q' | b'Q' => self.way(4, Key::Left, g),
            b'e' | b'E' => self.way(5, Key::Right, g),
            b'h' | b'H' => g.key(Key::Hint),
            b'j' | b'J' => g.key(Key::Lang),
            b'l' | b'L' => g.key(Key::Level),
            // P pauses and goes on; only Esc on the pause leaves the day.
            b'p' | b'P' => g.key(if g.paused { Key::Enter } else { Key::Esc }),
            b'1'..=b'9' => g.key(Key::Num(b - b'0')),
            b'r' | b'R' => g.key(Key::Again),
            b't' | b'T' => g.key(Key::Try),
            b'c' | b'C' | b'm' | b'M' | b'k' | b'K' | b'f' | b'F' => {
                self.change = b.to_ascii_lowercase();
                true
            }
            _ => true,
        }
    }

    fn way(&mut self, k: usize, key: Key, g: &mut Game) -> bool {
        self.typed[k] = TYPED;
        if driving(g) {
            // Held keys steer; a typed one says nothing more here.
            return true;
        }
        g.key(key)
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
        let typed = |k: usize| !self.heard && self.typed[k] > 0;
        let on = |codes: &[usize], k: usize| codes.iter().any(|&c| self.down[c]) || typed(k);
        let axis = |plus: bool, minus: bool| plus as i32 - minus as i32;
        let mut i = Input::default();
        if self.opts.controls != 1 {
            i.ahead = axis(on(&[code::W, code::UP], 0), on(&[code::S, code::DOWN], 1));
            let turn = axis(self.down[code::RIGHT], self.down[code::LEFT]);
            let ad = axis(on(&[code::D], 3), on(&[code::A], 2));
            i.side = axis(on(&[code::E], 5), on(&[code::Q], 4));
            i.turn = turn;
            // With the mouse to turn, A and D step aside; alone they turn.
            if self.opts.controls == 0 && self.heard {
                i.side = (i.side + ad).clamp(-1, 1);
            } else {
                i.turn = (turn + ad).clamp(-1, 1);
            }
            i.fire = on(&[code::SPACE], 6);
            i.fire2 = on(&[code::X, code::CTRL, code::RIGHT_CTRL], 7);
        }
        if self.opts.controls != 2 {
            (i.look, i.up) = self.opts.look(self.moved.0, self.moved.1);
            i.fire |= self.buttons & 1 != 0;
            i.fire2 |= self.buttons & 2 != 0;
            if self.opts.controls == 1 {
                // The mouse alone: pushed away drives ahead, pulled back.
                self.push = (self.push - self.moved.1).clamp(-100, 100);
                i.up = 0;
                i.ahead = axis(self.push > 25, self.push < -25);
            }
        }
        self.moved = (0, 0);
        for t in &mut self.typed {
            *t = t.saturating_sub(1);
        }
        (i, go)
    }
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
    let mut g = Game::with(now as u32 ^ 0x2126, st.sr, st.opts.full);
    st.opts.give(&mut g);
    g.last = st.builds;
    g.met = st.met;
    let mut mixer = Mixer::new(st.out, st.volume);
    mixer.groups = st.groups;
    mixer.retro = st.retro;
    g.captions = st.captions;
    // The square is twice as wide as a room: two tiles are near.
    mixer.near = 512;
    let mut hands = Hands::new(st.opts);
    // One game tick every 1/50 s, in the system's timer ticks.
    let per = (hz / HZ as u64).max(1);
    let mut quiet = 0u32;
    let mut moments = Moments { sound: st.moments, len: 0, at: 0 };
    moments.sound.volume = moments.sound.volume.min(st.volume);
    let mut phase = g.phase;
    // Whether a round ran, and whether held keys were ever heard.
    let (mut ever, mut heard) = (false, false);
    let mut lines = 0i64;
    // Ticks the hold still lasts after a round.
    let mut linger = 0u32;
    'game: loop {
        while let Some(e) = win.poll()? {
            quiet = 0;
            match e {
                Event::Quit => break 'game,
                Event::Key(b) => {
                    if !hands.byte(b, &mut g) {
                        break 'game;
                    }
                }
                Event::Held { code, down } => {
                    hands.heard = true;
                    heard = true;
                    if let Some(k) = hands.down.get_mut(code as usize) {
                        *k = down;
                    }
                }
                Event::Mouse { dx, dy, buttons } => {
                    hands.moved = (hands.moved.0 + dx, hands.moved.1 + dy);
                    hands.buttons = buttons;
                }
                // Up: the weapon before, down: the next (step 1640).
                Event::Wheel(n) => g.wheel(n.signum() as i32),
                Event::WheelLines(n) => {
                    // A smooth desk sends a step as three lines.
                    if n.signum() != lines.signum() {
                        lines = 0;
                    }
                    lines += n;
                    while lines.abs() >= LINES {
                        g.wheel(lines.signum() as i32);
                        lines -= LINES * lines.signum();
                    }
                }
                Event::HoldEnded => {
                    // The Win key or another window: the round waits.
                    if hands.held && driving(&g) {
                        g.key(Key::Esc);
                    }
                    hands.held = false;
                    linger = 0;
                    hands.free();
                }
                Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                    if driving(&g) {
                        // Not held after all: ask again.
                        hands.held = false;
                    }
                    g.click(x, y);
                }
                _ => {}
            }
        }
        let (input, go) = hands.tick(&mut g);
        if !go {
            break;
        }
        if hands.change != 0 {
            let said = match core::mem::take(&mut hands.change) {
                b'm' => {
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
                    SAID[mixer.out as usize]
                }
                b'c' => {
                    g.captions = !g.captions;
                    if g.captions {
                        ("Zvuk na ekranu: uključen (C)", "Sound on screen: on (C)")
                    } else {
                        ("Zvuk na ekranu: isključen (C)", "Sound on screen: off (C)")
                    }
                }
                b'k' => {
                    hands.opts.controls = (hands.opts.controls + 1) % 3;
                    hands.push = 0;
                    const SAID: [(&str, &str); 3] = [
                        ("Upravljanje: miš i tasteri (K)", "Controls: mouse and keys (K)"),
                        ("Upravljanje: samo miš, guraj ga napred (K)", "Controls: mouse only, push it ahead (K)"),
                        ("Upravljanje: samo tasteri (K)", "Controls: keys only (K)"),
                    ];
                    SAID[hands.opts.controls as usize]
                }
                _ => {
                    hands.opts.full = !hands.opts.full;
                    g.set_physics(hands.opts.full);
                    if hands.opts.full {
                        ("Fizika: puna, stvari se guraju i padaju (F)", "Physics: full, things are pushed and fall (F)")
                    } else {
                        ("Fizika: prosta (F)", "Physics: simple (F)")
                    }
                }
            };
            g.hint = Some(said);
            g.hint_ticks = 2 * HZ as i32;
        }
        g.step(input);
        // In a running round the window holds the mouse and the keys.
        // It keeps them half a second longer, so a player still firing
        // does not click another window when the round ends.
        let drives = driving(&g);
        linger = match (drives, g.paused) {
            (true, _) => HZ as u32 / 2,
            (false, true) => 0,
            _ => linger.saturating_sub(1),
        };
        let want = drives || linger > 0;
        ever |= drives;
        if want != hands.held {
            hands.held = want;
            hands.heard = false;
            hands.free();
            let _ = win.hold(want);
        }
        if g.phase != phase {
            let tried = matches!(phase, Phase::Trial(_));
            phase = g.phase;
            if let Some(w) = word_of(phase).filter(|_| !tried) {
                moments.play(w);
            }
        }
        hear(&mut g, &mut mixer, &mut moments);
        draw(&g, &mut Pen(&win.canvas));
        win.drawn()?;
        quiet = quiet.saturating_add(1);
        let waiting = matches!(g.phase, Phase::Title | Phase::End | Phase::Attract) || g.paused;
        if waiting && quiet > IDLE_TICKS {
            break;
        }
        neo_rt::sleep(per);
    }
    // How it went, and what was changed: Neo DOS says the one and keeps
    // the other (ENVARC:arena22).
    let mut out = [0u8; 400];
    let mut n = 0;
    let mut put = |s: &str| {
        out[n..n + s.len()].copy_from_slice(s.as_bytes());
        n += s.len();
    };
    put("arena22.out");
    // Two metres to a tile; the walk is counted in eighths of 1 / 16.
    let day = [g.score as u64, g.stats.drones_down as u64, g.walked as u64 / 256, g.stats.shots as u64];
    for (k, v) in ["points", "down", "metres", "shots"].into_iter().zip(day) {
        put(k);
        put(" ");
        put(fmt(v, &mut [0u8; 20]));
        put("\n");
    }
    if ever && !heard {
        put("typed 1\n");
    }
    if hands.opts != st.opts {
        put("opts ");
        hands.opts.line(&mut put);
        put("\n");
    }
    if g.captions != st.captions {
        put(if g.captions { "captions on\n" } else { "captions off\n" });
    }
    if g.builds() != st.builds || g.met != st.met {
        put("builds");
        for b in g.builds().into_iter().chain([g.met as u16]) {
            put(" ");
            put(fmt(b as u64, &mut [0u8; 20]));
        }
        put("\n");
    }
    let _ = neo_rt::put(DIR, &out[..n], "arena22.out".len());
    let _ = win.close();
    Ok(g.awards as i64 | if g.stats.day_done { 1 << 16 } else { 0 })
}

neo_rt::version!("arena22 0.5 (31.12.2026)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    run().unwrap_or(-1)
}
