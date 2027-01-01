//! The room *Edit* of Hi Fi Sound Box (steps 1743, 1744, 1746, 1749 and
//! 1750): a whole song, a lecture or a two-hour tape as a wave you can
//! touch. Cuts are kept as a list, so nothing is written until you save and
//! every step can be undone; effects are heard before you choose them.
//!
//! End user: press on the wave, let go further on, and that piece is
//! chosen; then *Cut*, *Louder*, *Fade out*. Space plays it.
//! Power user: the list is plain text (`.talas`), `SOUNDBOX EDIT <file>`,
//! `SOUNDBOX DO`, chains in `DH0:soundchains.txt`.
//!
//! Inspired by: AudioMaster (Amiga, 1987), Sound Forge (Sonic Foundry,
//! 1993), Audacity (FLOSS, 2000) and Audacity 4 (FLOSS, 2026).

use crate::boxsrc::{Part, Src, PARTS, STEP};
use crate::boxwin::{self, choose, short, soft, typed, Now};
use crate::gramwin::{deck, now_ms, volume};
use crate::hifi::{self, Out};
use crate::production::{self, Big};
use crate::quillwin::tr_static as say;
use crate::shellbar::{icon, mix, small, tall, tint, Bar, Hit, Item, Row, State, Tab, Tint};
use crate::{tr, Shell};
use core::fmt::Write;
use neo_gfx::{label_width, Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;
use neo_wave::cuts::{Cuts, History, Piece, MOST};
use neo_wave::full::Frame;
use neo_wave::live::{Chain, Fx, Job, Live, Loud, ALL};

const CHAINS: usize = 60;
const MARKS: usize = 40;
const STEPS: usize = 200;
/// Pieces the history holds: about 3 MB.
const PAST: usize = 60_000;

#[derive(Clone, Copy)]
struct Mark {
    at: u64,
    name: [u8; 24],
}
const NO_MARK: Mark = Mark { at: 0, name: [0; 24] };
impl Mark {
    fn name(&self) -> &str {
        let n = self.name.iter().position(|b| *b == 0).unwrap_or(24);
        core::str::from_utf8(&self.name[..n]).unwrap_or("")
    }
}

/// The marks as they were at a step.
#[derive(Clone, Copy)]
struct Marks {
    m: [Mark; MARKS],
    n: usize,
}

/// Music under the voice.
struct Bed {
    src: Src,
    on: bool,
    /// How loud, of 100, and how much lower under the voice, in dB.
    level: u32,
    duck: u32,
    env: i64,
}

struct Ed {
    src: Src,
    /// The file it is saved to, and the one it came from.
    path: Txt,
    cuts: Cuts<'static>,
    past: History<'static>,
    past_marks: &'static mut [Marks],
    clip: &'static mut [Piece],
    clip_n: usize,
    chains: [Chain; CHAINS],
    chain_n: usize,
    marks: Marks,
    /// What is chosen, and the place of the line.
    sel: (u64, u64),
    cur: u64,
    /// What is seen: from, and frames for each picture dot (times 256).
    from: u64,
    zoom: u64,
    dirty: bool,
    bed: Bed,
    // Playing.
    out: Out,
    playing: bool,
    looped: bool,
    begun: u64,
    pos: u64,
    fed: u64,
    base: u64,
    start: u64,
    /// The effects that are tried now, over what is chosen.
    draft: Chain,
    draft_on: bool,
    _rooms: [Big; 4],
}

static mut ED: Option<Ed> = None;
static mut LIVE: Live = Live::new();
static mut MIX: [Frame; hifi::PIECE] = [[0; 2]; hifi::PIECE];
/// What the window shall do next (from *Tell it* and the transport).
static mut ASKED: Txt = Txt::new();

// Safe, all four: one window at a time, one thing at a time.
fn ed() -> Option<&'static mut Ed> {
    unsafe { (*core::ptr::addr_of_mut!(ED)).as_mut() }
}
fn live() -> &'static mut Live {
    unsafe { &mut *core::ptr::addr_of_mut!(LIVE) }
}
fn asked() -> &'static mut Txt {
    unsafe { &mut *core::ptr::addr_of_mut!(ASKED) }
}

fn text(t: &str) -> Txt {
    let mut x = Txt::new();
    x.push(t);
    x
}

/// A block as a list of plain things (pages start where any of them may).
fn list_in<T>(b: &mut Big, n: usize) -> &'static mut [T] {
    debug_assert!(n * core::mem::size_of::<T>() <= b.0.len());
    // Safe: the block lives in `_rooms` as long as the slice, and all
    // zeros is a good value of the plain types used here.
    unsafe { core::slice::from_raw_parts_mut(b.0.as_mut_ptr() as *mut T, n) }
}

impl Ed {
    fn new() -> Option<Ed> {
        let size = core::mem::size_of::<Piece>();
        let mut a = Big::new(2 * MOST * size)?;
        let mut b = Big::new(PAST * size)?;
        let mut c = Big::new(STEPS * 12)?;
        let mut d = Big::new(STEPS * core::mem::size_of::<Marks>())?;
        let (p, clip) = list_in::<Piece>(&mut a, 2 * MOST).split_at_mut(MOST);
        Some(Ed {
            src: Src::new(),
            path: Txt::new(),
            cuts: Cuts { p, n: 0 },
            past: History { room: list_in(&mut b, PAST), steps: list_in(&mut c, STEPS), n: 0, now: 0 },
            past_marks: list_in(&mut d, STEPS),
            clip,
            clip_n: 0,
            chains: [Chain::NONE; CHAINS],
            chain_n: 1,
            marks: Marks { m: [NO_MARK; MARKS], n: 0 },
            sel: (0, 0),
            cur: 0,
            from: 0,
            zoom: 0,
            dirty: false,
            bed: Bed { src: Src::new(), on: false, level: 40, duck: 12, env: 1 << 16 },
            out: Out::new(),
            playing: false,
            looped: false,
            begun: 0,
            pos: 0,
            fed: 0,
            base: 0,
            start: 0,
            draft: Chain::NONE,
            draft_on: false,
            _rooms: [a, b, c, d],
        })
    }

    fn rate(&self) -> u64 {
        self.src.rate.max(1) as u64
    }
    fn len(&self) -> u64 {
        self.cuts.len()
    }
    fn ms(&self, at: u64) -> u64 {
        at * 1000 / self.rate()
    }
    fn chosen(&self) -> bool {
        self.sel.1 > self.sel.0
    }
    /// What a command works on: what is chosen, else all of it.
    fn span(&self) -> (u64, u64) {
        if self.chosen() {
            self.sel
        } else {
            (0, self.len())
        }
    }
    fn name(&self) -> &str {
        self.path.as_str().rsplit(['/', ':']).next().unwrap_or("")
    }

    // ------------------------------------------------------------ playing

    /// The sound of the list from `at`, with its effects; how many frames.
    fn sound(&mut self, at: u64, out: &mut [Frame]) -> usize {
        let mut most = out.len() as u64;
        let (a, b) = self.span();
        let tried = self.draft_on && self.draft.n > 0;
        if tried {
            for edge in [a, b] {
                if at < edge {
                    most = most.min(edge - at);
                }
            }
        }
        let src = &self.src;
        let (n, chain) = self.cuts.play(at, &mut out[..most as usize], &mut |f, o| src.read(f, o));
        let chain = if tried && (a..b).contains(&at) { self.draft } else { self.chains[chain as usize % CHAINS] };
        live().run(&chain, self.src.rate, &mut out[..n]);
        if self.bed.on {
            self.under(at, &mut out[..n]);
        }
        n
    }

    /// The music under the voice: quieter while the voice speaks.
    fn under(&mut self, at: u64, out: &mut [Frame]) {
        let bed = &mut self.bed;
        let len = bed.src.len();
        if len == 0 {
            return;
        }
        // Safe: one window at a time.
        let mix = unsafe { &mut *core::ptr::addr_of_mut!(MIX) };
        let mix = &mut mix[..out.len()];
        let mut n = 0;
        while n < out.len() {
            let t = (at + n as u64) % len;
            let k = ((len - t).min((out.len() - n) as u64)) as usize;
            let got = bed.src.read(t, &mut mix[n..n + k]);
            mix[n + got..n + k].fill([0; 2]);
            n += k;
        }
        const DOWN: [i64; 25] = [
            65536, 58409, 52057, 46396, 41350, 36853, 32846, 29274, 26090, 23253, 20724, 18471, 16462, 14672, 13076,
            11654, 10387, 9257, 8250, 7353, 6554, 5841, 5206, 4640, 4135,
        ];
        let low = DOWN[bed.duck.min(24) as usize];
        let level = bed.level.min(100) as i64;
        // Down in 80 ms, up in 0.8 s.
        let (fast, slow) = (self.src.rate as i64 / 64 * 8 / 100 + 1, self.src.rate as i64 / 64 * 8 / 10 + 1);
        for (voice, music) in out.chunks_mut(64).zip(mix.chunks(64)) {
            let top = voice.iter().map(|v| v[0].unsigned_abs().max(v[1].unsigned_abs())).max().unwrap_or(0);
            let want = if top > (1u32 << 31) / 50 { low } else { 1 << 16 };
            let by = if want < bed.env { fast } else { slow };
            bed.env += (want - bed.env) / by;
            for (v, m) in voice.iter_mut().zip(music) {
                for s in 0..2 {
                    let x = v[s] as i64 + ((m[s] as i64 * level / 100) * bed.env >> 16);
                    v[s] = x.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
                }
            }
        }
    }

    fn at_ms(&self) -> u64 {
        if self.playing {
            self.base + now_ms().saturating_sub(self.start)
        } else {
            self.base
        }
    }

    /// The place that is heard now.
    fn heard(&self) -> u64 {
        if !self.playing {
            return self.cur;
        }
        let t = self.begun + self.at_ms() * self.rate() / 1000;
        let (a, b) = self.span();
        if self.looped && b > a && t >= b && self.begun < b {
            a + (t - b) % (b - a)
        } else {
            t.min(self.len())
        }
    }

    fn play(&mut self, from: u64) {
        deck().player.pause();
        self.stop();
        live().quiet();
        self.bed.env = 1 << 16;
        (self.begun, self.pos) = (from, from);
        (self.fed, self.base, self.start) = (0, 0, now_ms());
        self.playing = self.len() > 0;
    }
    fn stop(&mut self) {
        if self.playing {
            self.cur = self.heard();
            self.playing = false;
            self.out.clear();
        }
    }

    /// Keeps a quarter of a second with the card, so a knob is heard at
    /// once; false when the end was heard.
    fn feed(&mut self) -> bool {
        while self.playing && self.fed < self.at_ms() + 250 {
            if self.out.empty() {
                let (a, b) = self.span();
                let end = if self.chosen() && self.begun < b { b } else { self.len() };
                if self.looped && self.pos >= b && b > a {
                    self.pos = a;
                }
                let room = hifi::room();
                let most = (end.saturating_sub(self.pos)).min(room.len() as u64) as usize;
                let n = if most == 0 { 0 } else { self.sound(self.pos, &mut room[..most]) };
                if n == 0 {
                    return self.fed > self.at_ms();
                }
                self.pos += n as u64;
                let bits = self.src.kind().0;
                self.out.load(n, self.src.rate, bits, volume(), self.fed);
            }
            self.fed += self.out.send();
            if self.out.card.there {
                let at = self.fed.saturating_sub(self.out.card.waits as u64);
                if at.abs_diff(self.at_ms()) > 40 {
                    (self.base, self.start) = (at, now_ms());
                }
                if !self.out.empty() {
                    break;
                }
            }
        }
        true
    }

    // ------------------------------------------------------------- editing

    /// An edit happened: it goes into the history.
    fn did(&mut self, what: u16) {
        self.cuts.tidy();
        self.past.add(&self.cuts, what);
        // When the oldest went, their marks went too.
        if self.past.now + 1 == STEPS && self.past.n == STEPS {
            self.past_marks.copy_within(2.., 1);
        }
        self.past_marks[self.past.now.min(STEPS - 1)] = self.marks;
        self.dirty = true;
        self.fit();
        boxwin::foot_now();
    }
    fn fit(&mut self) {
        let n = self.len();
        self.sel = (self.sel.0.min(n), self.sel.1.min(n));
        self.cur = self.cur.min(n);
        self.from = self.from.min(n);
    }
    fn step(&mut self, k: usize) -> bool {
        self.stop();
        if k == self.past.now || !self.past.go(k, &mut self.cuts) {
            return false;
        }
        self.marks = self.past_marks[k];
        self.dirty = true;
        self.fit();
        boxwin::foot_now();
        true
    }

    /// Marks after a piece from `a` to `b` went, or `b - a` came at `a`.
    fn move_marks(&mut self, a: u64, b: u64, came: bool) {
        let mut to = 0;
        for k in 0..self.marks.n {
            let mut m = self.marks.m[k];
            if came {
                m.at += if m.at >= a { b - a } else { 0 };
            } else if m.at >= b {
                m.at -= b - a;
            } else if m.at > a {
                continue;
            }
            self.marks.m[to] = m;
            to += 1;
        }
        self.marks.n = to;
    }
    fn mark(&mut self, at: u64, name: &str) -> bool {
        if self.marks.n == MARKS || name.len() > 24 {
            return false;
        }
        let k = self.marks.m[..self.marks.n].iter().position(|m| m.at > at).unwrap_or(self.marks.n);
        self.marks.m.copy_within(k..self.marks.n, k + 1);
        let mut m = Mark { at, ..NO_MARK };
        m.name[..name.len()].copy_from_slice(name.as_bytes());
        self.marks.m[k] = m;
        self.marks.n += 1;
        true
    }

    /// A chain's number, a new one when it is not there yet.
    fn number(&mut self, c: Chain) -> Option<u8> {
        if c.n == 0 {
            return Some(0);
        }
        if let Some(k) = self.chains[1..self.chain_n].iter().position(|x| *x == c) {
            return Some(k as u8 + 1);
        }
        if self.chain_n == CHAINS {
            return None;
        }
        self.chains[self.chain_n] = c;
        self.chain_n += 1;
        Some(self.chain_n as u8 - 1)
    }

    /// The chain at the start of what is chosen.
    fn chain_here(&self) -> Chain {
        self.cuts.find(self.span().0).map_or(Chain::NONE, |(k, _)| self.chains[self.cuts.p[k].chain as usize % CHAINS])
    }

    /// Puts an effect over what is chosen, after those that are there.
    fn effect(&mut self, f: Fx, v: u8) -> Option<bool> {
        let mut c = self.chain_here();
        if !c.add(f, v) {
            return Some(false);
        }
        let (a, b) = self.span();
        let k = self.number(c)?;
        self.cuts.chain(a, b, k).ok()?;
        Some(true)
    }

    /// The lowest and highest of the list between `a` and `b`.
    fn peak(&self, a: u64, b: u64) -> Option<(i32, i32)> {
        let (mut r, mut t) = ((0, 0), a);
        while t < b {
            let Some((k, off)) = self.cuts.find(t) else { break };
            let p = &self.cuts.p[k];
            let n = (p.len - off).min(b - t).max(1);
            if !p.silent {
                let from = if p.back { p.from + p.len - off - n } else { p.from + off };
                let q = self.src.peak(from, from + n)?;
                let l = (p.loud[0] as i64
                    + (p.loud[1] as i64 - p.loud[0] as i64) * (off + n / 2) as i64 / p.len.max(1) as i64)
                    as i32;
                r = (r.0.min(q.0 as i32 * l / 1000), r.1.max(q.1 as i32 * l / 1000));
            }
            t += n;
        }
        Some(r)
    }

    /// Waits until the files are read whole; false when Esc was pressed.
    fn whole(&mut self, win: &Window) -> bool {
        let mut shown = u32::MAX;
        while self.src.work() {
            let r = self.src.ready();
            if r != shown {
                shown = r;
                if !progress(win, say("Čitam ceo zvuk", "Reading the whole sound"), r) {
                    return false;
                }
            }
        }
        while self.bed.on && self.bed.src.work() {}
        true
    }
}

/// A line over the room that says how far a long work is; false on Esc.
fn progress(win: &Window, what: &str, part: u32) -> bool {
    let (w, h) = win.size();
    let (c, t) = (&win.canvas, tint());
    let b = (w / 2 - 150, h / 2 - 30, 300, 60);
    c.rect(b.0, b.1, b.2, b.3, t.room);
    c.frame(b.0, b.1, b.2, b.3, t.line);
    c.label(b.0 + 16, b.1 + 10, what, t.ink);
    soft(c, (b.0 + 16, b.1 + 36, 268, 8), t.line);
    soft(c, (b.0 + 16, b.1 + 36, 268 * part.min(100) as i32 / 100, 8), t.accent);
    let _ = win.drawn();
    !matches!(win.poll(), Ok(Some(Event::Key(0x1B) | Event::Quit)))
}

/// What was done, for the history.
const DONE: [(&str, &str); 25] = [
    ("Otvoreno", "Opened"),
    ("Isečeno", "Cut"),
    ("Obrisano", "Deleted"),
    ("Zadržano izabrano", "Kept what was chosen"),
    ("Nalepljeno", "Pasted"),
    ("Tišina", "Silence"),
    ("Glasnije", "Louder"),
    ("Tiše", "Quieter"),
    ("Najglasnije", "As loud as it goes"),
    ("Pojačavanje", "Fade in"),
    ("Stišavanje", "Fade out"),
    ("Naopačke", "Backwards"),
    ("Dodat fajl", "Joined a file"),
    ("Obeležje", "Mark"),
    ("Efekat", "Effect"),
    ("Jačina za podkast", "Podcast loudness"),
    ("Podela po tišini", "Split at silence"),
    ("Zvono", "Ringtone"),
    ("Čišćenje govora", "Voice cleaned"),
    ("Efekti skinuti", "Effects taken off"),
    ("Jačina za radio", "Radio loudness"),
    ("Deo efekata", "Chain"),
    ("Obeležje skinuto", "Mark taken off"),
    ("Jačina", "Loudness"),
    ("Snimljeno opet", "Punched in"),
];

// ------------------------------------------------------- for the frame

/// What the transport shows while this room is open.
pub fn now() -> Option<Now> {
    let e = ed()?;
    Some(Now {
        name: text(e.name()),
        at: e.ms(e.heard()),
        total: e.ms(e.len()),
        playing: e.playing,
        levels: if e.playing { e.out.levels } else { [0; 2] },
    })
}
pub fn seek(ms: u64) {
    if let Some(e) = ed() {
        let at = (ms * e.rate() / 1000).min(e.len());
        if e.playing {
            e.play(at);
        }
        e.cur = at;
    }
}
pub fn toggle() {
    if let Some(e) = ed() {
        if e.playing {
            e.stop();
        } else {
            let (a, b) = e.span();
            let at = if e.chosen() && !(a..b).contains(&e.cur) || e.cur >= e.len() { a } else { e.cur };
            e.play(at);
        }
    }
}
pub fn quiet() {
    if let Some(e) = ed() {
        e.stop();
    }
}
/// The window has gone: the sound goes too; its list waits beside the file.
pub fn closed() {
    quiet();
    // Safe: as `ed`.
    unsafe { *core::ptr::addr_of_mut!(ED) = None };
}
/// Another workspace: what it shows at first.
pub fn space() {
    *asked() = text("space");
}
pub fn ask(words: &str) {
    *asked() = text(words);
}

// --------------------------------------------------------------- buttons

const T_HOME: [Item; 13] = [
    tall("open", "Otvori", "Open"),
    tall("save", "Sačuvaj", "Save"),
    small("undo", "Poništi", "Undo", Row::Top, 26).group(),
    small("redo", "Vrati", "Redo", Row::Low, 26),
    tall("cut", "Iseci", "Cut").group(),
    tall("copy", "Kopiraj", "Copy"),
    tall("paste", "Nalepi", "Paste"),
    tall("delete", "Obriši", "Delete"),
    tall("trim", "Zadrži", "Keep only"),
    tall("fadein", "Pojačaj", "Fade in").group(),
    tall("fadeout", "Stišaj", "Fade out"),
    tall("normalise", "Najglasnije", "As loud"),
    tall("all", "Sve", "All").group(),
];
const T_EDIT: [Item; 11] = [
    small("louder", "Glasnije", "Louder", Row::Top, 26),
    small("quieter", "Tiše", "Quieter", Row::Low, 26),
    tall("silence", "Tišina", "Silence").group(),
    tall("reverse", "Naopačke", "Reverse"),
    tall("join", "Spoji", "Join"),
    tall("punch", "Snimi opet", "Punch in"),
    tall("mark", "Obeleži", "Mark").group(),
    tall("split", "Podeli", "Split"),
    tall("songs", "Posebno", "Each alone"),
    tall("keep", "Rezovi", "Keep cuts").group(),
    tall("savesel", "Izabrano", "Chosen"),
];
const T_FX: [Item; 8] = [
    tall("hiss", "Šum", "Hiss"),
    tall("hum", "Zujanje", "Hum"),
    tall("voice", "Govor", "Voice"),
    tall("even", "Ujednači", "Even out"),
    tall("podcast", "Podkast", "Podcast").group(),
    tall("radio", "Radio", "Radio"),
    tall("chains", "Zbirke", "Chains").group(),
    tall("plain", "Bez efekata", "No effects"),
];
const T_VIEW: [Item; 7] = [
    tall("zoomin", "Bliže", "Closer"),
    tall("zoomout", "Dalje", "Further"),
    tall("fitall", "Ceo zvuk", "All of it"),
    tall("spectrum", "Spektar", "Spectrum").group(),
    tall("effects", "Efekti", "Effects").group(),
    tall("history", "Istorija", "History"),
    tall("bed", "Podloga", "Music bed"),
];
const TABS_: [Tab; 4] = [
    (("Osnovno", "Home"), &T_HOME),
    (("Uredi", "Edit"), &T_EDIT),
    (("Efekti", "Effects"), &T_FX),
    (("Prikaz", "View"), &T_VIEW),
];
const QUICK: [Item; 3] =
    [tall("undo", "Poništi", "Undo"), tall("redo", "Vrati", "Redo"), tall("save", "Sačuvaj", "Save")];

const WAVE: i32 = 18;
const OVER: i32 = 30;
const SIDE: i32 = 212;
const LINE: i32 = 20;
const LANE: i32 = 44;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    None,
    Effects,
    History,
}

struct Ui {
    size: (i32, i32),
    state: State,
    side: Side,
    top: usize,
    job: usize,
    spectrum: bool,
    note: Txt,
    /// Where the button went down on the wave; which handle it took.
    held: Option<(i32, u8)>,
    help: bool,
    /// What the kept picture was made of.
    made: (u64, u64, usize, u32, i32),
    over_made: (usize, u32, i32, u64),
    shades: Option<Big>,
    shaded: i32,
}

impl Ui {
    fn bar(&self) -> Bar<'static> {
        let bits = boxwin::workspace().tabs;
        let n = (0..4).take_while(|k| bits & 1 << k != 0).count().max(1);
        let mut state = self.state;
        state.tab = state.tab.min(n - 1);
        Bar { tabs: &TABS_[..n], quick: &QUICK, state, words: !boxwin::compact(), w: self.size.0 }
    }
    fn side_w(&self) -> i32 {
        if self.side == Side::None {
            0
        } else {
            SIDE
        }
    }
    /// The whole sound, small.
    fn over(&self) -> (i32, i32, i32, i32) {
        (0, self.state.high(), self.size.0 - self.side_w(), OVER)
    }
    /// The zoomed wave.
    fn wave(&self, bed: bool) -> (i32, i32, i32, i32) {
        let y = self.state.high() + OVER + WAVE;
        (0, y, self.size.0 - self.side_w(), self.size.1 - LINE - y - if bed { LANE } else { 0 })
    }
}

fn to_x(e: &Ed, at: u64) -> i32 {
    ((at as i64 - e.from as i64) * 256 / e.zoom.max(1) as i64).clamp(-5000, 50_000) as i32
}
fn to_at(e: &Ed, x: i32) -> u64 {
    (e.from + x.max(0) as u64 * e.zoom / 256).min(e.len())
}
fn fit_all(e: &mut Ed, w: i32) {
    e.from = 0;
    e.zoom = (e.len() * 256 / w.max(1) as u64 + 1).max(8);
}
fn zoom(e: &mut Ed, w: i32, closer: bool) {
    let mid = if e.chosen() { (e.sel.0 + e.sel.1) / 2 } else { e.heard() };
    let most = (e.len() * 256 / w.max(1) as u64 + 1).max(8);
    e.zoom = if closer { e.zoom * 2 / 3 } else { e.zoom * 3 / 2 + 1 }.clamp(16, most);
    let seen = w as u64 * e.zoom / 256;
    e.from = mid.saturating_sub(seen / 2).min(e.len().saturating_sub(seen));
}

/// The kept columns of the wave and of the small one above it: lowest and
/// highest, and whose piece (for its colour); 1 in the third: not read yet.
const COLS: usize = 1920;
static mut WIDE: [(i16, i16, u8); COLS] = [(0, 0, 0); COLS];
static mut SMALL: [(i16, i16, u8); COLS] = [(0, 0, 0); COLS];

fn columns(e: &Ed, from: u64, zoom: u64, w: i32, to: &mut [(i16, i16, u8)]) {
    // Safe: one window at a time.
    let near = zoom < STEP * 256;
    let room = unsafe { &mut *core::ptr::addr_of_mut!(MIX) };
    for (x, c) in to.iter_mut().enumerate().take(w.max(0) as usize) {
        let (a, b) = (from + x as u64 * zoom / 256, from + (x as u64 + 1) * zoom / 256);
        if a >= e.len() {
            *c = (0, 0, 255);
            continue;
        }
        let piece = e.cuts.find(a).map_or(0, |p| p.0);
        let b = b.max(a + 1).min(e.len());
        let p = if near {
            // Close enough to look at the sound itself.
            let n = ((b - a + 1) as usize).min(room.len());
            let (n, _) = e.cuts.play(a, &mut room[..n], &mut |f, o| e.src.read(f, o));
            let mut r = (i16::MAX, i16::MIN);
            for f in &room[..n] {
                let v = ((f[0] as i64 + f[1] as i64) >> 17) as i16;
                r = (r.0.min(v), r.1.max(v));
            }
            Some(if n == 0 { (0, 0) } else { r })
        } else {
            let cut = |v: i32| v.clamp(-32768, 32767) as i16;
            e.peak(a, b).map(|p| (cut(p.0), cut(p.1)))
        };
        *c = p.map_or((0, 0, 1), |p| (p.0, p.1, 2 + (piece % 6) as u8));
    }
}

fn clock(t: &mut Txt, ms: u64, fine: bool) {
    let s = ms / 1000;
    if s >= 3600 {
        let _ = write!(t, "{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
    } else {
        let _ = write!(t, "{}:{:02}", s / 60, s % 60);
    }
    if fine {
        let _ = write!(t, "{}{:02}", if crate::dos_lang() >= 2 { ',' } else { '.' }, ms % 1000 / 10);
    }
}

fn draw_wave(c: &Canvas, r: (i32, i32, i32, i32), cols: &[(i16, i16, u8)], t: &Tint, e: &Ed, big: bool) {
    let (x, y, w, h) = r;
    c.rect(x, y, w, h, if big { 0xFFFFFF } else { t.row });
    const INKS: [u32; 6] = [0x3E7CB8, 0x3E9A6E, 0x8A62B8, 0xB87A2E, 0x2F8F98, 0xB05A72];
    let (mid, half) = (y + h / 2, h / 2 - 2);
    let many = e.cuts.n > 1;
    for (i, &(lo, hi, who)) in cols.iter().enumerate().take(w as usize) {
        let px = x + i as i32;
        match who {
            255 => c.rect(px, y, 1, h, t.room),
            1 => c.rect(px, mid, 1, 1, t.line),
            _ => {
                let at = if big { to_at(e, i as i32) } else { i as u64 * e.len() / w.max(1) as u64 };
                let on = e.chosen() && (e.sel.0..e.sel.1).contains(&at);
                let ink = if !big {
                    mix(t.accent, t.row, 9)
                } else if many {
                    INKS[(who - 2) as usize % 6]
                } else {
                    mix(t.accent, 0xFFFFFF, 13)
                };
                if on {
                    c.rect(px, y, 1, h, mix(t.accent, 0xFFFFFF, 4));
                }
                let (a, b) = (mid - hi as i32 * half / 32768, mid - lo as i32 * half / 32768);
                c.rect(px, a, 1, (b - a).max(0) + 1, ink);
            }
        }
    }
}

/// The marks and the time over the wave.
fn ruler(c: &Canvas, e: &Ed, (x, y, w, _): (i32, i32, i32, i32), t: &Tint) {
    let y = y - WAVE;
    c.rect(x, y, w, WAVE, t.row);
    // A line every 80 dots or more, at a round time.
    let ms_dot = e.zoom * 1000 * 80 / 256 / e.rate();
    const ROUND: [u64; 16] =
        [10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10_000, 30_000, 60_000, 120_000, 300_000, 600_000, 1_800_000];
    let by = *ROUND.iter().find(|r| **r >= ms_dot).unwrap_or(&3_600_000);
    let mut at = e.ms(e.from) / by * by;
    if e.zoom == 0 {
        return;
    }
    loop {
        let px = to_x(e, at * e.rate() / 1000);
        if px >= w || at > e.ms(e.len()) {
            break;
        }
        if px >= 0 {
            c.rect(x + px, y + 10, 1, 8, t.line);
            let mut n = Txt::new();
            clock(&mut n, at, by < 1000);
            c.label(x + px + 4, y, n.as_str(), t.muted);
        }
        at += by;
    }
}

fn marks(c: &Canvas, e: &Ed, (x, y, w, h): (i32, i32, i32, i32), t: &Tint) {
    for m in &e.marks.m[..e.marks.n] {
        let px = x + to_x(e, m.at);
        if (x..x + w).contains(&px) {
            c.rect(px, y - WAVE, 1, h + WAVE, 0xD07A1E);
            let name = short(m.name(), 90);
            let n = label_width(name.as_str());
            c.rect(px, y - WAVE, n + 8, 17, 0xD07A1E);
            c.label(px + 4, y - WAVE, name.as_str(), 0xFFFFFF);
        }
    }
    // The handles of the fades, at the ends of the sound.
    for (at, d) in [(0, 1), (e.len(), -1)] {
        let px = x + to_x(e, at);
        if (x - 2..=x + w).contains(&px) {
            for k in 0..9 {
                c.rect(if d > 0 { px } else { px - 9 + k }, y + k, 9 - k, 1, t.accent);
            }
        }
    }
}

/// A turn of the spectrum: a few columns more. Two dots a column, 64 steps
/// of pitch, a short Fourier transform in whole numbers.
fn shade(u: &mut Ui, e: &Ed, w: i32) -> bool {
    const N: usize = 512;
    static mut SIN: [i32; N] = [0; N];
    // Safe: one window at a time.
    let sin = unsafe { &mut *core::ptr::addr_of_mut!(SIN) };
    if sin[N / 4] == 0 {
        for (k, s) in sin.iter_mut().enumerate() {
            *s = (neo_wave::maths::sin(k as f64 * 2.0 * core::f64::consts::PI / N as f64) * 16384.0) as i32;
        }
    }
    let Some(to) = u.shades.as_mut() else { return false };
    let room = unsafe { &mut *core::ptr::addr_of_mut!(MIX) };
    for _ in 0..12 {
        if u.shaded * 2 >= w {
            return false;
        }
        let k = u.shaded as usize;
        u.shaded += 1;
        let at = to_at(e, u.shaded * 2).saturating_sub(N as u64 / 2);
        let (n, _) = e.cuts.play(at, &mut room[..N], &mut |f, o| e.src.read(f, o));
        room[n..N].fill([0; 2]);
        let (mut re, mut im) = ([0i32; N], [0i32; N]);
        for i in 0..N {
            // A Hann window, and the places in turned order.
            let v = ((room[i][0] as i64 + room[i][1] as i64) >> 13) as i32;
            let hann = (16384 - sin[(i + N / 4) % N]) >> 1;
            re[i.reverse_bits() >> (usize::BITS - 9)] = (v as i64 * hann as i64 >> 14) as i32;
        }
        let mut half = 1;
        while half < N {
            for g in (0..N).step_by(half * 2) {
                for j in 0..half {
                    let a = j * N / (half * 2);
                    let (cs, sn) = (sin[(a + N / 4) % N] as i64, -sin[a] as i64);
                    let (r, i) = (re[g + j + half] as i64, im[g + j + half] as i64);
                    let (tr, ti) = (((r * cs - i * sn) >> 14) as i32, ((r * sn + i * cs) >> 14) as i32);
                    (re[g + j + half], im[g + j + half]) = ((re[g + j] - tr) >> 1, (im[g + j] - ti) >> 1);
                    (re[g + j], im[g + j]) = ((re[g + j] + tr) >> 1, (im[g + j] + ti) >> 1);
                }
            }
            half *= 2;
        }
        for b in 0..64 {
            // Low notes get more room: step b reaches from b² up.
            let (lo, hi) = (b * b * 255 / 4096 + 1, (b + 1) * (b + 1) * 255 / 4096 + 1);
            let top = (lo..=hi.min(255)).map(|i| re[i] as i64 * re[i] as i64 + im[i] as i64 * im[i] as i64).max();
            let p = (top.unwrap_or(0) + 1) as u64;
            // 3 dB a bit, and the part of the next one.
            let bits = 63 - p.leading_zeros() as u64;
            let part = if bits >= 3 { (p >> (bits - 3)) & 7 } else { 0 };
            to.0[k * 64 + b] = ((bits * 8 + part).saturating_sub(24) * 255 / 200).min(255) as u8;
        }
    }
    true
}

fn draw_shades(c: &Canvas, u: &Ui, (x, y, w, h): (i32, i32, i32, i32)) {
    let Some(s) = &u.shades else { return };
    // Black, blue, red, yellow, white.
    let ink = |v: i32| {
        let r = ((v - 70) * 3).clamp(0, 255);
        let g = ((v - 130) * 3).clamp(0, 255);
        let b = (v * 2).min(140 + (v - 200).max(0) * 2) - (v - 90).clamp(0, 100) + (v - 200).max(0);
        (r << 16 | g << 8 | b.clamp(0, 255)) as u32
    };
    for k in 0..w / 2 {
        for row in 0..h {
            let f = ((h - 1 - row) * 64 * 16 / h) as usize;
            let (b, part) = (f / 16, (f % 16) as i32);
            let v = if k < u.shaded {
                let at = k as usize * 64 + b;
                let next = s.0[at + (b < 63) as usize] as i32;
                s.0[at] as i32 + (next - s.0[at] as i32) * part / 16
            } else {
                0
            };
            c.rect(x + 2 * k, y + row, 2, 1, ink(v));
        }
    }
}

// --------------------------------------------------------- the side panel

const JOBS: [(Job, &str, &str); 5] = [
    (Job::Clean, "Čišćenje", "Clean"),
    (Job::Loudness, "Jačina", "Loudness"),
    (Job::Shape, "Boja", "Shape"),
    (Job::Space, "Prostor", "Space"),
    (Job::Fun, "Zabava", "Fun"),
];

fn jobs(j: usize) -> impl Iterator<Item = Fx> {
    ALL.iter().copied().filter(move |f| f.about().2 == JOBS[j].0)
}

/// The places of the effects panel: 0 to 4 the jobs, 10 on the effects of
/// the job, 20 on the knobs, 30 on their crosses, 40 bypass, 41 loop, 42
/// apply, 43 off, 44 the saved chains.
fn fx_places(u: &Ui, e: &Ed, f: &mut dyn FnMut(usize, (i32, i32, i32, i32))) {
    let x = u.size.0 - SIDE;
    let y = u.state.high();
    for k in 0..5 {
        f(k, (x + 8 + (k as i32 % 3) * 66, y + 26 + k as i32 / 3 * 22, 64, 20));
    }
    for (k, _) in jobs(u.job).enumerate() {
        f(10 + k, (x + 8, y + 74 + k as i32 * 22, SIDE - 16, 21));
    }
    let y = y + 172;
    for k in 0..e.draft.n as usize {
        let ky = y + k as i32 * 34;
        f(30 + k, (x + SIDE - 26, ky, 18, 16));
        f(20 + k, (x + 10, ky + 16, SIDE - 20, 16));
    }
    let y = u.size.1 - LINE - 52;
    f(40, (x + 8, y, 96, 22));
    f(41, (x + 108, y, 96, 22));
    f(42, (x + 8, y + 26, 96, 22));
    f(43, (x + 108, y + 26, 96, 22));
}

fn effects(c: &Canvas, u: &Ui, e: &Ed, t: &Tint) {
    let x = u.size.0 - SIDE;
    let y = u.state.high();
    c.label(x + 10, y + 5, say("Efekti: čuješ ih odmah", "Effects: heard at once"), t.accent);
    fx_places(u, e, &mut |k, b| {
        let button = |sr, en, on: bool| {
            soft(c, b, if on { t.accent } else { t.room });
            let w = say(sr, en);
            c.label(b.0 + (b.2 - label_width(w)) / 2, b.1 + (b.3 - 16) / 2, w, if on { 0xFFFFFF } else { t.ink });
        };
        match k {
            0..=4 => button(JOBS[k].1, JOBS[k].2, k == u.job),
            10..=19 => {
                let Some(f) = jobs(u.job).nth(k - 10) else { return };
                let (_, name, _, _) = f.about();
                let on = e.draft.all().iter().any(|d| d.0 == f);
                soft(c, b, if on { mix(t.accent, t.row, 4) } else { t.room });
                c.label(b.0 + 8, b.1 + 2, say(name.0, name.1), t.ink);
                c.label(b.0 + b.2 - 16, b.1 + 2, if on { "✓" } else { "+" }, t.accent);
            }
            20..=29 => {
                let (f, v) = e.draft.fx[k - 20];
                let name = f.about().1;
                c.label(b.0, b.1 - 16, short(say(name.0, name.1), b.2 - 24).as_str(), t.ink);
                soft(c, (b.0, b.1 + 5, b.2, 6), t.line);
                let at = b.2 * v as i32 / 100;
                soft(c, (b.0, b.1 + 5, at.max(6), 6), t.accent);
                c.disc(b.0 + at, b.1 + 8, 7, t.accent);
                c.disc(b.0 + at, b.1 + 8, 3, 0xFFFFFF);
            }
            30..=39 => {
                c.line(b.0 + 4, b.1 + 3, b.0 + 12, b.1 + 11, 2, t.muted);
                c.line(b.0 + 12, b.1 + 3, b.0 + 4, b.1 + 11, 2, t.muted);
            }
            40 => button(
                if e.draft_on { "Sa efektom" } else { "Bez efekta" },
                if e.draft_on { "With it" } else { "Without" },
                e.draft_on,
            ),
            41 => button("U krug", "Loop", e.looped),
            42 => button("Primeni", "Apply", false),
            _ => button("Odustani", "Forget", false),
        }
    });
    if e.draft.n == 0 {
        c.label(x + 10, y + 176, say("Klikni efekat iznad.", "Click an effect above."), t.muted);
    } else if e.playing && e.draft_on {
        let l = live().levels;
        let mut s = text(say("pre / posle: ", "before / after: "));
        let _ = write!(s, "{} / {}", l[0], l[1]);
        c.label(x + 10, u.size.1 - LINE - 72, s.as_str(), t.muted);
    }
}

fn history(c: &Canvas, u: &Ui, e: &Ed, t: &Tint) {
    let (x, y) = (u.size.0 - SIDE, u.state.high());
    c.label(x + 10, y + 5, say("Istorija: klik vraća", "History: a click goes back"), t.accent);
    let rows = ((u.size.1 - LINE - y - 28) / 20) as usize;
    for (j, k) in (u.top..e.past.n).enumerate().take(rows) {
        let b = (x + 6, y + 26 + j as i32 * 20, SIDE - 12, 19);
        if k == e.past.now {
            soft(c, b, mix(t.accent, t.row, 4));
        }
        let w = DONE[e.past.steps[k].2 as usize % DONE.len()];
        let mut s = Txt::new();
        let _ = write!(s, "{}. {}", k + 1, say(w.0, w.1));
        c.label(b.0 + 6, b.1 + 1, short(s.as_str(), b.2 - 10).as_str(), if k > e.past.now { t.muted } else { t.ink });
    }
}

// --------------------------------------------------------------- drawing

fn draw(win: &Window, u: &mut Ui) {
    let (c, t) = (&win.canvas, tint());
    let Some(e) = ed() else { return empty(c, u, &t) };
    let bar = u.bar();
    let on = |a: &str| match a {
        "spectrum" => u.spectrum,
        "effects" => u.side == Side::Effects,
        "history" => u.side == Side::History,
        "bed" => e.bed.on,
        _ => false,
    };
    bar.draw(c, &t, None, &on, &|_, _| false);
    let (o, w) = (u.over(), u.wave(e.bed.on));
    // Safe: one window at a time.
    let (wide, over) = unsafe { (&mut *core::ptr::addr_of_mut!(WIDE), &mut *core::ptr::addr_of_mut!(SMALL)) };
    let ready = e.src.ready();
    let now = (e.from, e.zoom, e.past.now + e.past.n * 1000, ready, w.2);
    if u.made != now {
        u.made = now;
        columns(e, e.from, e.zoom, w.2, wide);
        u.shaded = 0;
    }
    let all = (now.2, ready, o.2, e.len());
    if u.over_made != all {
        u.over_made = all;
        columns(e, 0, (e.len() * 256 / o.2.max(1) as u64).max(1), o.2, over);
    }
    draw_wave(c, o, over, &t, e, false);
    let full = e.len().max(1);
    let (a, seen) = ((e.from * o.2 as u64 / full) as i32, w.2 as u64 * e.zoom / 256);
    let b = (((e.from + seen).min(full)) * o.2 as u64 / full) as i32;
    c.frame(o.0 + a, o.1, (b - a).max(3), o.3, t.accent);
    ruler(c, e, w, &t);
    if u.spectrum {
        draw_shades(c, u, w);
        if e.chosen() {
            let (a, b) = (to_x(e, e.sel.0).clamp(0, w.2), to_x(e, e.sel.1).clamp(0, w.2));
            c.frame(w.0 + a, w.1, (b - a).max(1), w.3, 0xFFFFFF);
        }
    } else {
        draw_wave(c, w, wide, &t, e, true);
    }
    marks(c, e, w, &t);
    line(c, u, e, &t);
    if e.bed.on {
        bed(c, u, e, &t);
    }
    if u.side != Side::None {
        let x = u.size.0 - SIDE;
        c.rect(x, bar.state.high(), SIDE, u.size.1 - bar.state.high(), t.row);
        c.rect(x, bar.state.high(), 1, u.size.1 - bar.state.high(), t.line);
        if u.side == Side::Effects {
            effects(c, u, e, &t);
        } else {
            history(c, u, e, &t);
        }
    }
    status(c, u, e, &t);
}

/// The line where it plays, in both waves.
fn line(c: &Canvas, u: &Ui, e: &Ed, _: &Tint) {
    let (o, w) = (u.over(), u.wave(e.bed.on));
    let at = e.heard();
    let x = to_x(e, at);
    if (0..w.2).contains(&x) {
        c.paint(w.0 + x, w.1, 1 + e.playing as i32, w.3, 0xD03030);
    }
    c.paint(o.0 + (at * o.2 as u64 / e.len().max(1)) as i32, o.1, 1, o.3, 0xD03030);
}

fn bed(c: &Canvas, u: &Ui, e: &Ed, t: &Tint) {
    let w = u.wave(true);
    let (y, b) = (w.1 + w.3, &e.bed);
    c.rect(0, y, w.2, LANE, t.room);
    c.rect(0, y, w.2, 1, t.line);
    let n = b.src.len().max(1);
    for x in 0..w.2 {
        let at = to_at(e, x);
        if at >= e.len() {
            break;
        }
        let p = b.src.peak(at % n, at % n + e.zoom / 256 + 1).unwrap_or((0, 0));
        let h = (p.1 as i32 - p.0 as i32) * 18 / 65536 * b.level as i32 / 100;
        c.rect(x, y + 32 - h / 2, 1, h + 1, 0x3E9A6E);
    }
    let mut s = text(say("Podloga: ", "Bed: "));
    s.push(short(b.src.iter().next().map_or("", |p| p.name()), 160).as_str());
    let _ = write!(
        s,
        "  ·  {} {} %  ·  {} {} dB",
        say("jačina", "level"),
        b.level,
        say("pod glasom", "under the voice"),
        b.duck
    );
    c.rect(4, y + 2, label_width(s.as_str()) + 8, 17, t.room);
    c.label(8, y + 2, s.as_str(), t.ink);
}

fn status(c: &Canvas, u: &Ui, e: &Ed, t: &Tint) {
    let (w, h) = u.size;
    c.rect(0, h - LINE, w, LINE, t.room);
    let mut r = Txt::new();
    if e.chosen() {
        clock(&mut r, e.ms(e.sel.0), true);
        r.push(" – ");
        clock(&mut r, e.ms(e.sel.1), true);
        r.push(" (");
        clock(&mut r, e.ms(e.sel.1 - e.sel.0), true);
        r.push(")   ");
    } else {
        clock(&mut r, e.ms(e.heard()), true);
        r.push("   ");
    }
    hifi::khz(&mut r, e.src.rate);
    if !e.src.iter().all(|p| p.ready()) {
        let _ = write!(r, "   {} {} %", say("čitam", "reading"), e.src.ready());
    }
    let x = w - label_width(r.as_str()) - 8;
    c.label(x, h - LINE + 2, r.as_str(), t.muted);
    let mut s = text(if e.dirty { "• " } else { "" });
    s.push(u.note.as_str());
    c.label(8, h - LINE + 2, short(s.as_str(), x - 20).as_str(), t.ink);
}

/// Nothing is open yet.
fn empty(c: &Canvas, u: &Ui, t: &Tint) {
    let (w, h) = u.size;
    c.rect(0, 0, w, h, t.room);
    let b = (w / 2 - 190, h / 2 - 70, 380, 130);
    soft(c, b, 0xFFFFFF);
    icon(c, "wave", (b.0 + 180, b.1 + 14), t);
    for (k, s) in [
        say("Klikni ovde da otvoriš zvuk (Ctrl+O).", "Click here to open a sound (Ctrl+O)."),
        say(
            "WAV, FLAC, OGG, Opus ili MP3, i dva sata odjednom.",
            "WAV, FLAC, OGG, Opus or MP3, two hours at once too.",
        ),
        say("Ništa se ne menja u fajlu dok ne sačuvaš.", "The file stays as it is until you save."),
    ]
    .iter()
    .enumerate()
    {
        let n = label_width(s);
        c.label(w / 2 - n / 2, b.1 + 46 + k as i32 * 24, s, if k == 0 { t.accent } else { t.ink });
    }
    c.label(8, h - LINE + 2, u.note.as_str(), t.muted);
}

const HELP: [(&str, &str); 17] = [
    ("Razmak        pusti i stani", "Space         play and stop"),
    ("klik          mesto; prevuci: izaberi deo", "click         the place; drag: choose a piece"),
    ("strelice      levo i desno kroz zvuk", "arrows        left and right through the sound"),
    ("gore, dole    bliže i dalje (i točkić)", "up, down      closer and further (and the wheel)"),
    ("[ i ]         početak i kraj izabranog", "[ and ]       start and end of what is chosen"),
    ("Ctrl+A        izaberi sve", "Ctrl+A        choose all"),
    ("Ctrl+X C V    iseci, kopiraj, nalepi", "Ctrl+X C V    cut, copy, paste"),
    ("Del           obriši izabrano", "Del           delete what is chosen"),
    ("K             zadrži samo izabrano", "K             keep only what is chosen"),
    ("I, O          pojačavanje, stišavanje", "I, O          fade in, fade out"),
    ("N             najglasnije bez pucanja", "N             as loud as it goes"),
    ("M             obeleži mesto", "M             mark the place"),
    ("L             u krug", "L             loop"),
    ("F, H, P       efekti, istorija, spektar", "F, H, P       effects, history, spectrum"),
    ("Ctrl+U, R     poništi, vrati", "Ctrl+U, R     undo, redo"),
    ("Ctrl+O, S     otvori, sačuvaj", "Ctrl+O, S     open, save"),
    ("Alt+Q         reci šta hoćeš", "Alt+Q         say what you want"),
];

fn help(c: &Canvas, (w, h): (i32, i32), t: &Tint) {
    let b = (w / 2 - 200, (h - 340) / 2, 400, 340);
    c.rect(b.0, b.1, b.2, b.3, 0xFFFFFF);
    c.frame(b.0, b.1, b.2, b.3, t.accent);
    for (k, r) in HELP.iter().enumerate() {
        let r = say(r.0, r.1);
        let (key, what) = r.split_at(r.char_indices().nth(14).map_or(r.len(), |x| x.0));
        c.label(b.0 + 14, b.1 + 10 + k as i32 * 19, key.trim_end(), t.accent);
        c.label(b.0 + 124, b.1 + 10 + k as i32 * 19, what, t.ink);
    }
}

// ------------------------------------------------------- a word or a file

/// A line to write in, under the bar; None when Esc was pressed.
fn prompt(win: &Window, size: (i32, i32), what: &str, first: &str, files: bool) -> Option<Txt> {
    let (c, t) = (&win.canvas, tint());
    let mut words = text(first);
    let (mut lead, mut esc, mut sel, mut redraw) = (0u8, 0u8, 0usize, true);
    let wide = (size.0 - 40).min(520);
    let x = (size.0 - wide) / 2;
    const ROWS: usize = 9;
    let mut found = [0usize; ROWS];
    let mut n = 0;
    loop {
        if core::mem::take(&mut redraw) {
            let songs = crate::boxlib::lib().songs();
            if files {
                n = 0;
                for (k, s) in songs.iter().enumerate() {
                    if n < ROWS && s.here() && (words.as_str().is_empty() || crate::boxlib::fits(s, words.as_str()) > 0)
                    {
                        found[n] = k;
                        n += 1;
                    }
                }
                sel = sel.min(n.saturating_sub(1));
            }
            let h = if files { 76 + ROWS as i32 * 20 } else { 64 };
            c.rect(x, 30, wide, h, t.room);
            c.frame(x, 30, wide, h, t.accent);
            c.label(x + 12, 36, what, t.ink);
            c.rect(x + 12, 56, wide - 24, 24, 0xFFFFFF);
            c.frame(x + 12, 56, wide - 24, 24, t.line);
            let mut from = 0;
            while label_width(&words.as_str()[from..]) > wide - 44 {
                from += words.as_str()[from..].chars().next().map_or(1, |c| c.len_utf8());
            }
            let e = c.label(x + 18, 60, &words.as_str()[from..], t.ink);
            c.rect(e + 1, 60, 2, 16, t.accent);
            if files {
                for (j, &k) in found[..n].iter().enumerate() {
                    let y = 84 + j as i32 * 20;
                    if j == sel {
                        c.rect(x + 8, y, wide - 16, 20, mix(t.accent, 0xFFFFFF, 3));
                    }
                    let s = &songs[k];
                    c.label(x + 18, y + 2, short(s.name(), wide / 2 - 20).as_str(), t.ink);
                    c.label(x + wide / 2, y + 2, short(s.path(), wide / 2 - 20).as_str(), t.muted);
                }
                let tip =
                    say("Reč iz imena, ili putanja: SD0:snimak.wav", "A word of the name, or a path: SD0:sound.wav");
                c.label(x + 18, 84 + ROWS as i32 * 20 + 2, tip, t.muted);
            }
            let _ = win.drawn();
        }
        match win.poll() {
            Ok(Some(ev)) => {
                redraw = true;
                match ev {
                    Event::Quit => return None,
                    Event::Key(0x1B) if esc == 0 => esc = 1,
                    Event::Key(b'[' | b'O') if esc == 1 => esc = 2,
                    Event::Key(b) if esc == 2 => {
                        esc = 0;
                        match b {
                            b'A' => sel = sel.saturating_sub(1),
                            b'B' if sel + 1 < n => sel += 1,
                            _ => {}
                        }
                    }
                    Event::Key(b'\r' | b'\n') => {
                        if words.as_str().contains(':') || !files {
                            return Some(words);
                        }
                        return (n > 0).then(|| text(crate::boxlib::lib().songs()[found[sel]].path()));
                    }
                    Event::Key(b) => {
                        typed(&mut words, &mut lead, b);
                        sel = 0;
                    }
                    Event::Click { x: px, y: py, buttons } if buttons & 1 != 0 => {
                        let inside = (x..x + wide).contains(&px) && (30..30 + 76 + ROWS as i32 * 20).contains(&py);
                        if !inside {
                            return None;
                        }
                        let j = (py - 84).div_euclid(20);
                        if files && (0..n as i32).contains(&j) {
                            return Some(text(crate::boxlib::lib().songs()[found[j as usize]].path()));
                        }
                    }
                    _ => {}
                }
            }
            _ => {
                if esc == 1 {
                    return None;
                }
                if files && crate::boxlib::lib().turn() {
                    redraw = crate::boxlib::lib().n % 16 == 0 || !crate::boxlib::lib().scans();
                }
                neo_rt::sleep(3);
            }
        }
    }
}

// ----------------------------------------------------------- open and save

fn stem(path: &str) -> &str {
    let from = path.rfind(['/', ':']).map_or(0, |i| i + 1);
    path[from..].rfind('.').map_or(path, |i| &path[..from + i])
}

fn open(shell: &Shell, path: &str) -> Txt {
    let mut full = Txt::new();
    if !path.contains(':') {
        full.push("DH0:");
        if !path.contains('/') {
            full.push("Music/");
        }
    }
    full.push(path);
    let path = full.as_str();
    let Some(mut e) = Ed::new() else { return tr("Nema dovoljno memorije.", "There is not enough memory.") };
    let listed = path.rsplit('.').next().is_some_and(|x| x.eq_ignore_ascii_case("talas"));
    if listed {
        let Some(mut b) = Big::new(512 * 1024) else {
            return tr("Nema dovoljno memorije.", "There is not enough memory.");
        };
        let n = shell.read_all(path, &mut b.0).unwrap_or(0);
        if !read_list(&mut e, core::str::from_utf8(&b.0[..n]).unwrap_or("")) {
            return tr("Ovu listu ne mogu da pročitam.", "This list cannot be read.");
        }
    } else {
        let Some(p) = Part::open(path) else {
            return tr("Ovaj zvuk ne mogu da otvorim.", "This sound cannot be opened.");
        };
        e.src.add(p);
        // A long take of the Catcher is name.wav, name_2.wav...: one sound.
        let base = stem(path);
        for k in 2..=PARTS {
            let mut next = text(base);
            let _ = write!(next, "_{}.wav", k);
            if !there(shell, next.as_str()) {
                break;
            }
            let Some(p) = Part::open(next.as_str()) else { break };
            e.src.add(p);
        }
        e.cuts.whole(e.src.len());
    }
    closed();
    e.path = text(stem(path));
    e.path.push(".wav");
    e.past.add(&e.cuts, 0);
    e.past_marks[0] = e.marks;
    // Safe: as `ed`.
    unsafe { *core::ptr::addr_of_mut!(ED) = Some(e) };
    crate::boxlisten::opened(shell, path);
    let mut t = tr("Otvoreno: ", "Opened: ");
    t.push(path);
    t
}

fn read_list(e: &mut Ed, t: &str) -> bool {
    e.cuts.n = 0;
    for l in t.lines() {
        let (w, rest) = l.split_once(' ').unwrap_or((l, ""));
        match w {
            "#" | "" | "rate" => {}
            "file" => {
                if Part::open(rest).and_then(|p| e.src.add(p)).is_none() {
                    return false;
                }
            }
            "chain" => {
                let c = rest.split_once(' ').and_then(|r| Chain::parse(r.1));
                let Some(c) = c.filter(|_| e.chain_n < CHAINS) else { return false };
                e.chains[e.chain_n] = c;
                e.chain_n += 1;
            }
            "mark" => {
                let (at, name) = rest.split_once(' ').unwrap_or((rest, ""));
                e.mark(at.parse().unwrap_or(0), name);
            }
            "bed" => {
                let mut n = rest.splitn(3, ' ');
                let mut num = || n.next().and_then(|v| v.parse().ok()).unwrap_or(0u32);
                (e.bed.level, e.bed.duck) = (num().min(100), num().min(24));
                e.bed.on = n.next().and_then(Part::open).map(|p| lay_bed(e, p)).is_some();
            }
            _ => {
                if !e.cuts.read_line(l, e.src.len()) {
                    return false;
                }
            }
        }
    }
    let n = e.chain_n;
    e.cuts.all().iter().all(|p| (p.chain as usize) < n) && e.cuts.n > 0
}

fn lay_bed(e: &mut Ed, p: Part) {
    e.bed.src.clear();
    e.bed.src.add(p);
    // It plays at the voice's own rate.
    if let Some(p) = e.bed.src.first() {
        p.len = p.own * e.src.rate as u64 / p.rate.max(1) as u64;
    }
    e.bed.src.rate = e.src.rate;
    e.bed.on = true;
}

/// Text into a block, as far as it fits.
struct Lines<'a>(&'a mut [u8], usize);
impl core::fmt::Write for Lines<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let to = self.0.get_mut(self.1..self.1 + s.len()).ok_or(core::fmt::Error)?;
        to.copy_from_slice(s.as_bytes());
        self.1 += s.len();
        Ok(())
    }
}

/// Keeps the cuts beside the file, as plain text.
fn keep(shell: &Shell, e: &mut Ed) -> Txt {
    let mut to = text(stem(e.path.as_str()));
    to.push(".talas");
    let Some(mut b) = Big::new(512 * 1024) else { return tr("Nema dovoljno memorije.", "There is not enough memory.") };
    let mut w = Lines(&mut b.0[240..], 0);
    let mut ok = writeln!(w, "# Hi Fi Sound Box").is_ok();
    for p in e.src.iter() {
        ok &= writeln!(w, "file {}", p.path.as_str()).is_ok();
    }
    ok &= writeln!(w, "rate {}", e.src.rate).is_ok();
    for (k, c) in e.chains[1..e.chain_n].iter().enumerate() {
        ok &= writeln!(w, "chain {} {}", k + 1, c).is_ok();
    }
    for m in &e.marks.m[..e.marks.n] {
        ok &= writeln!(w, "mark {} {}", m.at, m.name()).is_ok();
    }
    if let Some(p) = e.bed.src.iter().next().filter(|_| e.bed.on) {
        ok &= writeln!(w, "bed {} {} {}", e.bed.level, e.bed.duck, p.path.as_str()).is_ok();
    }
    e.cuts.write(&mut |l| ok &= writeln!(w, "{}", l).is_ok());
    let n = w.1;
    if !ok || !crate::production::write(shell, to.as_str(), &mut b, n) {
        return tr(
            "Nisam mogao da upišem; na ovom disku nema mesta ili se ne piše.",
            "It was not written: no room, or the disk is read-only.",
        );
    }
    e.dirty = false;
    let mut t = tr("Rezovi zapamćeni: ", "Cuts kept: ");
    t.push(to.as_str());
    t
}

/// The most a file may hold: what the disks take in one piece.
const ONE: usize = (64 << 20) - 8192;

/// Writes the sound from `a` to `b` as WAV; longer ones in parts -1, -2…
fn write(shell: &Shell, win: &Window, e: &mut Ed, path: &str, a: u64, b: u64) -> Result<u32, Txt> {
    let (bits, mono) = e.src.kind();
    let sides = if mono && !e.bed.on { 1usize } else { 2 };
    let fb = sides * bits as usize / 8;
    let most = ((ONE - 44) / fb) as u64;
    let parts = (b - a).div_ceil(most).max(1);
    let (mut at, was) = (a, (e.draft_on, e.playing));
    e.stop();
    e.draft_on = false;
    live().quiet();
    e.bed.env = 1 << 16;
    let mut r = Ok(parts as u32);
    for k in 0..parts {
        let n = (b - at).min(most);
        let Some(mut big) = Big::new(240 + 44 + n as usize * fb) else {
            r = Err(tr("Nema dovoljno memorije.", "There is not enough memory."));
            break;
        };
        let h = header(n as u32, e.src.rate, bits, sides as u32);
        big.0[240..284].copy_from_slice(&h);
        let (mut off, end) = (284, at + n);
        while at < end {
            let room = hifi::room();
            let want = (end - at).min(room.len() as u64) as usize;
            let got = e.sound(at, &mut room[..want]);
            if got == 0 {
                break;
            }
            for f in &room[..got] {
                for v in &f[..sides] {
                    // To the nearest step, not always down.
                    let v = v.saturating_add(1 << (31 - bits));
                    big.0[off..off + bits as usize / 8].copy_from_slice(&v.to_le_bytes()[4 - bits as usize / 8..]);
                    off += bits as usize / 8;
                }
            }
            at += got as u64;
            if at / 400_000 != (at - got as u64) / 400_000
                && !progress(win, say("Pišem WAV", "Writing the WAV"), ((at - a) * 100 / (b - a).max(1)) as u32)
            {
                e.draft_on = was.0;
                return Err(tr("Prekinuto.", "Stopped."));
            }
        }
        let mut to = text(stem(path));
        if parts > 1 {
            let _ = write!(to, "-{}", k + 1);
        }
        to.push(".wav");
        if !crate::production::write(shell, to.as_str(), &mut big, off - 240) {
            r = Err(tr(
                "Nisam mogao da upišem; na ovom disku nema mesta ili se ne piše.",
                "It was not written: no room, or the disk is read-only.",
            ));
            break;
        }
    }
    e.draft_on = was.0;
    r
}

fn header(frames: u32, rate: u32, bits: u32, sides: u32) -> [u8; 44] {
    let fb = sides * bits / 8;
    let mut h = [0u8; 44];
    h[..4].copy_from_slice(b"RIFF");
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[36..40].copy_from_slice(b"data");
    let mut put = |at: usize, v: u32| h[at..at + 4].copy_from_slice(&v.to_le_bytes());
    put(4, 36 + frames * fb);
    put(16, 16);
    put(20, 1 | sides << 16);
    put(24, rate);
    put(28, rate * fb);
    put(32, fb | bits << 16);
    put(40, frames * fb);
    h
}

// ------------------------------------------------------------- what is done

fn there(shell: &Shell, f: &str) -> bool {
    shell.open(f).map(|h| crate::close_after(h, ())).is_some()
}

/// A name that is free: `name-2.wav`.
fn free(shell: &Shell, path: &str) -> Txt {
    let mut t = text(stem(path));
    t.push(".wav");
    for k in 2..100 {
        if !there(shell, t.as_str()) {
            break;
        }
        t = text(stem(path));
        let _ = write!(t, "-{}.wav", k);
    }
    t
}

fn save(shell: &Shell, win: &Window, u: &mut Ui, e: &mut Ed, part: bool) {
    let (a, b) = if part { e.span() } else { (0, e.len()) };
    if !e.whole(win) {
        return;
    }
    // The file it came from is never written over by itself.
    let first = free(shell, e.path.as_str());
    let Some(to) = prompt(win, u.size, say("Sačuvaj kao WAV:", "Save as a WAV:"), first.as_str(), false) else {
        return;
    };
    u.note = match write(shell, win, e, to.as_str(), a, b) {
        Ok(n) => {
            e.dirty &= part;
            let mut t = tr("Sačuvano: ", "Saved: ");
            t.push(to.as_str());
            if n > 1 {
                let _ = write!(t, " ({} {})", n, tr("dela", "parts").as_str());
            }
            t
        }
        Err(why) => why,
    };
    println!("{}", u.note.as_str());
}

/// A file for each piece between the marks.
fn songs(shell: &Shell, win: &Window, u: &mut Ui, e: &mut Ed) {
    if e.marks.n == 0 {
        u.note = tr("Prvo Podeli ili Obeleži mesta.", "Split it first, or mark the places.");
        return;
    }
    if !e.whole(win) {
        return;
    }
    let (marks, mut n) = (e.marks, 0);
    let folder = text(&e.path.as_str()[..e.path.as_str().rfind(['/', ':']).map_or(0, |i| i + 1)]);
    for k in 0..marks.n {
        let a = marks.m[k].at;
        let b = if k + 1 < marks.n { marks.m[k + 1].at } else { e.len() };
        if b <= a {
            continue;
        }
        let mut to = folder;
        let _ = write!(to, "{:02} {}", k + 1, marks.m[k].name());
        to.push(".wav");
        let to = free(shell, to.as_str());
        match write(shell, win, e, to.as_str(), a, b) {
            Ok(_) => n += 1,
            Err(why) => {
                u.note = why;
                return;
            }
        }
    }
    u.note = Txt::new();
    let _ = write!(
        u.note,
        "{} {}",
        n,
        tr("fajlova je sačuvano pored originala.", "files were saved beside the original.").as_str()
    );
    println!("{}", u.note.as_str());
}

/// Marks where a song starts after a silence of 1.5 s or more.
fn split(win: &Window, e: &mut Ed) -> usize {
    if !e.whole(win) {
        return 0;
    }
    let (by, len) = (STEP * 16, e.len());
    let least = e.rate() * 3 / 2;
    let (mut quiet, mut t, mut n) = (least, 0, 0);
    while t < len {
        let p = e.peak(t, (t + by).min(len)).unwrap_or((0, 0));
        if p.1.max(-p.0) < 360 {
            quiet += by;
        } else {
            if quiet >= least {
                let mut name = Txt::new();
                let _ = write!(name, "{} {}", say("Pesma", "Song"), n + 1);
                // A moment before it, so nothing of it is lost.
                n += e.mark(t.saturating_sub(e.rate() / 5), name.as_str()) as usize;
            }
            quiet = 0;
        }
        t += by;
    }
    n
}

/// Records the chosen piece again (step 1751): three seconds before it are
/// played, so the one who speaks or plays comes in on time, and the
/// microphone's sound takes its place. The old one stays in its file.
fn punch(shell: &Shell, win: &Window, u: &mut Ui, e: &mut Ed) {
    use crate::catcher::{Choice, Tape};
    let (a, b) = e.span();
    let ms = e.ms(b - a);
    if e.src.iter().count() == PARTS || ms > 300_000 {
        u.note = tr("Najviše 5 minuta odjednom i 24 fajla.", "At most 5 minutes at once, and 24 files.");
        return;
    }
    if crate::catcher::privacy() {
        u.note = tr("Mikrofon je isključen (PRIVACY).", "The microphone is off (PRIVACY).");
        return;
    }
    let c = Choice::read();
    let mut tape = match Tape::start(&c) {
        Ok(t) => t,
        Err(why) => {
            u.note = why;
            return;
        }
    };
    let side = 1 + c.music as usize;
    let rate = if c.music { tape.rate } else { tape.rate / 2 } as u64;
    let want = (ms * rate / 1000) as usize * 2 * side;
    let Some(mut big) = Big::new(production::NAME + 44 + want + 8) else {
        u.note = tr("Nema dovoljno memorije.", "There is not enough memory.");
        return;
    };
    let head = production::NAME + 44;
    // The lead-in; what the microphone brings meanwhile is let go.
    e.looped = false;
    let sel = core::mem::take(&mut e.sel);
    e.play(a.saturating_sub(e.rate() * 3));
    let mut shown = 0;
    let mut go = true;
    while go && e.playing && e.heard() < a {
        e.feed();
        tape.pull(|_| {});
        let left = (a - e.heard()) * 10 / e.rate().max(1);
        if left != shown {
            shown = left;
            let mut t = tr("Počinje za ", "Begins in ");
            let _ = write!(t, "{}", left / 10 + 1);
            go = progress(win, t.as_str(), 100 - (left * 100 / 30).min(100) as u32);
        }
        neo_rt::sleep(2);
    }
    e.stop();
    (e.sel, e.cur) = (sel, a);
    if !go {
        u.note = tr("Ništa nije promenjeno.", "Nothing was changed.");
        return;
    }
    let (mut n, mut last, from) = (0, u64::MAX, now_ms());
    while n < want && now_ms() < from + ms + 3000 {
        tape.pull(|v| {
            if n < want {
                big.0[head + n..head + n + 2].copy_from_slice(&v.to_le_bytes());
                n += 2;
            }
        });
        let now = now_ms() / 50;
        if now != last {
            last = now;
            let mut t = tr("SNIMA; Esc završava ranije · ", "RECORDING; Esc ends it early · ");
            let _ = write!(t, "{} dB", crate::catcher::meter(tape.peak[0].max(tape.peak[1])) * 6 / 10 - 60);
            tape.peak = [0; 2];
            if !progress(win, t.as_str(), (n * 100 / want.max(1)) as u32) {
                break;
            }
        }
        neo_rt::sleep(2);
    }
    tape.stop();
    n -= n % (2 * side);
    if n < 200 {
        u.note = tr("Sa ulaza ništa nije stiglo.", "Nothing came from the input.");
        return;
    }
    big.0[production::NAME..head].copy_from_slice(&tape.head(n));
    let mut file = Txt::new();
    for k in 1..1000 {
        file = text(stem(e.path.as_str()));
        let _ = write!(file, "-{}-{}.wav", say("opet", "punch"), k);
        if !there(shell, file.as_str()) {
            break;
        }
    }
    if !production::write(shell, file.as_str(), &mut big, 44 + n) {
        u.note = production::no_disk();
        return;
    }
    drop(big);
    let Some((from, len)) = Part::open(file.as_str()).and_then(|p| e.src.add(p)) else {
        u.note = tr("Ovaj zvuk ne mogu da otvorim.", "This sound cannot be opened.");
        return;
    };
    // Ended early: what was not said again stays as it was.
    let len = len.min(b - a);
    let r = e.cuts.cut(a, a + len).and_then(|_| e.cuts.paste(a, &[Piece { from, len, ..Piece::NONE }]));
    if r.is_err() {
        u.note = tr("Previše rezova; sačuvaj pa otvori ponovo.", "Too many cuts; save it and open it again.");
        return;
    }
    e.sel = (a, a + len);
    e.did(24);
    u.note = tr("Snimljeno preko; novi zvuk je u ", "Recorded over; the new sound is in ");
    u.note.push(file.as_str());
}

/// Brings the loudness to `lufs` as the ear hears it.
fn loudness(win: &Window, e: &mut Ed, lufs: f64) -> Option<u32> {
    if !e.whole(win) {
        return None;
    }
    let mut b = Big::new(8 * 400_000)?;
    let list = list_in::<u64>(&mut b, 400_000);
    let mut meter = Loud::new(e.src.rate);
    let (a, end) = e.span();
    let (mut at, mut n) = (a, 0);
    live().quiet();
    while at < end {
        let room = hifi::room();
        let want = (end - at).min(room.len() as u64) as usize;
        let got = e.sound(at, &mut room[..want]);
        if got == 0 {
            break;
        }
        meter.push(&room[..got], &mut |v| {
            if n < list.len() {
                list[n] = v;
                n += 1;
            }
        });
        at += got as u64;
        if at / 400_000 != (at - got as u64) / 400_000
            && !progress(win, say("Merim jačinu", "Measuring the loudness"), ((at - a) * 100 / (end - a)) as u32)
        {
            return None;
        }
    }
    let energy = Loud::whole(&list[..n]);
    if energy == 0 {
        return None;
    }
    let by = Loud::gain(energy, lufs).clamp(50, 8000);
    if by > 1000 {
        // The peaks bend under a soft ceiling instead of clipping.
        e.effect(Fx::Louder, ((by - 1000) / 70).min(100) as u8).filter(|x| *x)?;
    } else {
        e.cuts.louder(a, end, by).ok()?;
    }
    Some(by)
}

const PRESETS: [(&str, &str, &str); 4] = [
    ("Kaseta 1985: manje šuma", "Cassette 1985: less hiss", "hiss 60, hum 50, treble 58"),
    ("Narodna u kafani", "A folk song in a tavern", "bass 64, treble 60, room 25"),
    ("Glas za podkast", "A voice for a podcast", "rumble 50, hiss 35, voice 60, even 55"),
    ("Radio iz šezdesetih", "A radio of the sixties", "phone 35, tape 55"),
];
const OWN: &str = "DH0:soundchains.txt";

/// The saved chains: ready ones, your own, and a row to save this one.
fn chains(shell: &Shell, win: &Window, u: &mut Ui, e: &mut Ed) {
    let mut b = [0u8; 2048];
    let n = shell.read_all(OWN, &mut b).unwrap_or(0);
    let mut rows = [Txt::new(); 16];
    for (r, p) in rows.iter_mut().zip(&PRESETS) {
        r.push(say(p.0, p.1));
    }
    let mut k = PRESETS.len();
    let t = core::str::from_utf8(&b[..n]).unwrap_or("");
    for l in t.lines().filter(|l| l.contains('=')).take(rows.len() - 1 - k) {
        rows[k] = text(l.split('=').next().unwrap_or(""));
        k += 1;
    }
    rows[k] = text(say("Zapamti ove efekte kao…", "Keep these effects as…"));
    let at = u.bar().place_of("chains").map_or((u.size.0 - SIDE, 100), |p| (p.0, p.1 + p.3));
    let Some(got) = choose(win, at, &rows[..=k], 0, u.size) else { return };
    if got == k {
        let c = if e.draft.n > 0 { e.draft } else { e.chain_here() };
        if c.n == 0 {
            u.note = tr("Prvo izaberi neki efekat.", "Choose an effect first.");
            return;
        }
        let Some(name) = prompt(win, u.size, say("Ime:", "Name:"), "", false) else { return };
        let mut w = Lines(&mut b, n);
        if !name.as_str().contains('=') && writeln!(w, "{}={}", name.as_str(), c).is_ok() {
            let n = w.1;
            shell.put_quiet(OWN, &b[..n]);
            u.note = tr("Zapamćeno.", "Kept.");
        }
        return;
    }
    let c = match PRESETS.get(got) {
        Some(p) => Chain::parse(p.2),
        None => t
            .lines()
            .filter(|l| l.contains('='))
            .nth(got - PRESETS.len())
            .and_then(|l| Chain::parse(l.split_once('=')?.1)),
    };
    if let Some(c) = c {
        (e.draft, e.draft_on, e.looped) = (c, true, true);
        u.side = Side::Effects;
        if !e.playing {
            let a = e.span().0;
            e.play(a);
        }
    }
}

/// Opens a file under the voice, or takes it away.
fn music(shell: &Shell, win: &Window, u: &mut Ui, e: &mut Ed, file: &str) {
    e.stop();
    if e.bed.on && file.is_empty() {
        e.bed.on = false;
        u.note = tr("Podloga je sklonjena.", "The bed is gone.");
        return;
    }
    let file = if file.is_empty() {
        crate::boxlib::lib().open(shell);
        match prompt(win, u.size, say("Muzika ispod glasa:", "Music under the voice:"), "", true) {
            Some(f) => f,
            None => return,
        }
    } else {
        text(file)
    };
    match Part::open(file.as_str()) {
        Some(p) => {
            lay_bed(e, p);
            e.dirty = true;
            u.note = tr(
                "Muzika se stišava dok glas govori; klik na nju menja jačinu.",
                "The music gives way to the voice; click it to set how loud.",
            );
        }
        None => u.note = tr("Ovaj zvuk ne mogu da otvorim.", "This sound cannot be opened."),
    }
}

/// Does a command; false when the room has to close.
fn act(shell: &mut Shell, win: &Window, u: &mut Ui, cmd: &str) -> bool {
    let (word, rest) = cmd.split_once(' ').map_or((cmd, ""), |(a, b)| (a, b.trim()));
    match word {
        "space" => {
            let s = boxwin::workspace();
            u.side = if s.side { Side::Effects } else { Side::None };
            if let Some(e) = ed().filter(|e| s.bed && !e.bed.on) {
                e.stop();
                u.note = tr(
                    "Podloga (kartica Prikaz) stavlja muziku ispod glasa.",
                    "Music bed (the View tab) puts music under the voice.",
                );
            }
            return true;
        }
        "open" => {
            if let Some(e) = ed().filter(|e| e.dirty) {
                // What was cut is not lost: the list is kept first.
                let _ = keep(shell, e);
            }
            let file = if rest.is_empty() {
                crate::boxlib::lib().open(shell);
                match prompt(win, u.size, say("Koji zvuk?", "Which sound?"), "", true) {
                    Some(f) => f,
                    None => return true,
                }
            } else {
                text(rest)
            };
            u.note = open(shell, file.as_str());
            u.made.4 = -1;
            if let Some(e) = ed() {
                fit_all(e, u.wave(e.bed.on).2);
            }
            println!("{}", u.note.as_str());
            return true;
        }
        "recipe" if rest.starts_with("file ") => {
            // A recipe of your own: a command a line, as SOUNDBOX DO
            // names them.
            let mut b = [0u8; 2048];
            let n = shell.read_all(&rest[5..], &mut b).unwrap_or(0);
            let t = core::str::from_utf8(&b[..n]).unwrap_or("");
            let opens = t.lines().any(|l| l.trim().trim_start_matches("edit ").starts_with("open"));
            if ed().is_none() && !opens {
                act(shell, win, u, "open");
            }
            for l in t.lines().map(str::trim) {
                let l = l.strip_prefix("edit ").unwrap_or(l);
                if !l.is_empty() && !l.starts_with(['#', ';']) && !l.starts_with("recipe") {
                    act(shell, win, u, l);
                }
            }
            return true;
        }
        "recipe" => {
            if ed().is_none() {
                act(shell, win, u, "open");
            }
            return ed().is_none() || recipe(shell, win, u, rest);
        }
        "zoomin" | "zoomout" | "fitall" => {
            if let Some(e) = ed() {
                let w = u.wave(e.bed.on).2;
                match word {
                    "fitall" => fit_all(e, w),
                    _ => zoom(e, w, word == "zoomin"),
                }
            }
            return true;
        }
        "spectrum" => {
            u.spectrum = !u.spectrum;
            if u.spectrum && u.shades.is_none() {
                u.shades = Big::new(COLS / 2 * 64);
            }
            u.shaded = 0;
            return true;
        }
        "effects" | "history" => {
            let s = if word == "effects" { Side::Effects } else { Side::History };
            u.side = if u.side == s { Side::None } else { s };
            return true;
        }
        _ => {}
    }
    let Some(e) = ed() else {
        u.note = tr("Prvo otvori zvuk: Ctrl+O.", "Open a sound first: Ctrl+O.");
        return true;
    };
    let (a, b) = e.span();
    let need = matches!(word, "cut" | "copy" | "delete" | "trim" | "savesel" | "punch");
    if need && !e.chosen() {
        u.note = tr(
            "Prvo izaberi deo: pritisni na talas i pusti dalje.",
            "Choose a piece first: press on the wave, let go further on.",
        );
        return true;
    }
    if !matches!(word, "fx" | "copy" | "chains") {
        e.stop();
    }
    u.note = Txt::new();
    let full = || tr("Previše rezova; sačuvaj pa otvori ponovo.", "Too many cuts; save it and open it again.");
    let mut done = |e: &mut Ed, r: Result<(), neo_wave::cuts::Full>, what: u16| match r {
        Ok(()) => e.did(what),
        Err(_) => u.note = full(),
    };
    match word {
        "save" | "savesel" => save(shell, win, u, e, word == "savesel"),
        "keep" => {
            u.note = keep(shell, e);
            println!("{}", u.note.as_str());
        }
        "undo" | "redo" => {
            let k = if word == "undo" { e.past.now.wrapping_sub(1) } else { e.past.now + 1 };
            if !e.step(k) {
                u.note = tr("Nema više.", "There is no more.");
            }
        }
        "all" => e.sel = (0, e.len()),
        "copy" | "cut" | "delete" => {
            if word != "delete" {
                match e.cuts.copy(a, b, e.clip) {
                    Ok(n) => e.clip_n = n,
                    Err(_) => {
                        u.note = full();
                        return true;
                    }
                }
            }
            if word == "copy" {
                u.note = tr("Kopirano.", "Copied.");
            } else {
                let r = e.cuts.cut(a, b);
                if r.is_ok() {
                    e.move_marks(a, b, false);
                    (e.sel, e.cur) = ((a, a), a);
                }
                done(e, r, if word == "cut" { 1 } else { 2 });
            }
        }
        "trim" => {
            let n = e.len();
            let r = e.cuts.keep(a, b);
            if r.is_ok() {
                e.move_marks(b, n, false);
                e.move_marks(0, a, false);
                (e.sel, e.cur) = ((0, 0), 0);
            }
            done(e, r, 3);
            fit_all(e, u.wave(e.bed.on).2);
        }
        "paste" => {
            let n: u64 = e.clip[..e.clip_n].iter().map(|p| p.len).sum();
            if n == 0 {
                u.note = tr("Nema šta da se nalepi.", "There is nothing to paste.");
                return true;
            }
            let at = e.cur;
            let r = e.cuts.paste(at, &e.clip[..e.clip_n]);
            if r.is_ok() {
                e.move_marks(at, at + n, true);
                e.sel = (at, at + n);
            }
            done(e, r, 4);
        }
        "silence" => {
            let r = e.cuts.silence(a, b);
            done(e, r, 5);
        }
        "louder" | "quieter" => {
            // 3 dB up or down.
            let r = e.cuts.louder(a, b, if word == "louder" { 1413 } else { 708 });
            done(e, r, 6 + (word == "quieter") as u16);
        }
        "normalise" => {
            if e.whole(win) {
                let p = e.peak(a, b).unwrap_or((0, 0));
                let top = p.1.max(-p.0).max(1) as i64;
                let by = (32_000_000 / top).clamp(1, 20_000) as u32;
                let r = e.cuts.louder(a, b, by);
                done(e, r, 8);
            }
        }
        "podcast" | "radio" => match loudness(win, e, if word == "podcast" { -16.0 } else { -23.0 }) {
            Some(by) => {
                e.did(if word == "podcast" { 15 } else { 20 });
                let _ = write!(
                    u.note,
                    "{} {}{}{:02}x; {}",
                    tr("Jačina", "Loudness").as_str(),
                    by / 1000,
                    if crate::dos_lang() >= 2 { ',' } else { '.' },
                    by % 1000 / 10,
                    if word == "podcast" { "-16 LUFS" } else { "-23 LUFS (EBU R128)" }
                );
            }
            None => u.note = tr("Nije izmereno.", "It was not measured."),
        },
        "fadein" | "fadeout" => {
            let out = word == "fadeout";
            // Nothing chosen: three seconds at the start or the end.
            let n = (e.rate() * 3).min(e.len());
            let (a, b) = match (e.chosen(), out) {
                (true, _) => (a, b),
                (_, false) => (0, n),
                _ => (e.len() - n, e.len()),
            };
            let r = e.cuts.fade(a, b, out);
            done(e, r, 9 + out as u16);
        }
        "reverse" => {
            let r = e.cuts.reverse(a, b);
            done(e, r, 11);
        }
        "join" => {
            if e.src.iter().count() == PARTS {
                u.note = tr("Najviše 24 fajla; sačuvaj pa nastavi.", "At most 24 files; save it and go on.");
                return true;
            }
            let file = if rest.is_empty() {
                crate::boxlib::lib().open(shell);
                match prompt(win, u.size, say("Koji fajl da dodam na kraj?", "Which file goes at the end?"), "", true) {
                    Some(f) => f,
                    None => return true,
                }
            } else {
                text(rest)
            };
            let was = e.len();
            match Part::open(file.as_str()).and_then(|p| e.src.add(p)) {
                Some((from, len)) => {
                    let p = [Piece { from, len, ..Piece::NONE }];
                    let r = e.cuts.paste(was, &p);
                    e.sel = (was, was + len);
                    done(e, r, 12);
                    fit_all(e, u.wave(e.bed.on).2);
                }
                None => u.note = tr("Ovaj zvuk ne mogu da otvorim.", "This sound cannot be opened."),
            }
        }
        "mark" => {
            let at = e.cur;
            if let Some(k) = e.marks.m[..e.marks.n].iter().position(|m| m.at.abs_diff(at) < e.rate() / 20) {
                e.marks.m.copy_within(k + 1..e.marks.n, k);
                e.marks.n -= 1;
                e.did(22);
                return true;
            }
            let mut name = Txt::new();
            let _ = write!(name, "{}", e.marks.n + 1);
            let name = if rest.is_empty() {
                prompt(win, u.size, say("Ime ovog mesta:", "A name for this place:"), name.as_str(), false)
            } else {
                Some(text(rest))
            };
            if let Some(name) = name {
                if e.mark(at, name.as_str()) {
                    e.did(13);
                } else {
                    u.note = tr("Najviše 40 obeležja, ime do 24 slova.", "At most 40 marks, a name of 24 letters.");
                }
            }
        }
        "split" => {
            e.marks.n = 0;
            let n = split(win, e);
            e.did(16);
            let _ = write!(
                u.note,
                "{}: {}. {}",
                tr("Nađeno pesama", "Songs found").as_str(),
                n,
                tr("Posebno: svaka u svoj fajl.", "Each alone saves them.").as_str()
            );
        }
        "songs" => songs(shell, win, u, e),
        "punch" => {
            draw(win, u);
            punch(shell, win, u, e);
        }
        "bed" => music(shell, win, u, e, rest),
        "chains" => chains(shell, win, u, e),
        "plain" => {
            let r = e.cuts.chain(a, b, 0);
            e.draft = Chain::NONE;
            done(e, r, 19);
        }
        "hiss" | "hum" | "voice" | "even" | "fx" => {
            let (name, v) = rest.split_once(' ').unwrap_or((rest, ""));
            let Some(f) = Fx::parse(if word == "fx" { name } else { word }) else { return true };
            if let Ok(v) = v.trim().parse::<u8>() {
                // With a number it is put there at once.
                match e.effect(f, v) {
                    Some(true) => e.did(14),
                    _ => u.note = tr("Najviše četiri efekta u nizu.", "At most four effects in a row."),
                }
                return true;
            }
            try_it(u, e, f);
        }
        _ => {}
    }
    true
}

/// An effect goes into what is tried, and is heard.
fn try_it(u: &mut Ui, e: &mut Ed, f: Fx) {
    u.side = Side::Effects;
    u.job = JOBS.iter().position(|j| j.0 == f.about().2).unwrap_or(0);
    if let Some(k) = e.draft.all().iter().position(|d| d.0 == f) {
        e.draft.take_off(k);
        return;
    }
    if e.draft.n == 0 {
        e.draft = e.chain_here();
    }
    if !e.draft.add(f, f.about().3) {
        u.note = tr("Najviše četiri efekta u nizu.", "At most four effects in a row.");
        return;
    }
    (e.draft_on, e.looped) = (true, true);
    if !e.playing {
        let (a, b) = e.span();
        e.play(if (a..b).contains(&e.cur) { e.cur } else { a });
    }
}

fn recipe(shell: &mut Shell, win: &Window, u: &mut Ui, what: &str) -> bool {
    let Some(e) = ed() else { return true };
    e.sel = (0, 0);
    match what {
        "clean" => {
            e.draft = Chain::parse(PRESETS[2].2).unwrap_or(Chain::NONE);
            (e.draft_on, e.looped) = (true, true);
            u.side = Side::Effects;
            e.play(0);
            u.note =
                tr("Slušaj, pomeri klizače, pa Primeni i Sačuvaj.", "Listen, move the knobs, then Apply and Save.");
        }
        "split" => return act(shell, win, u, "split"),
        "ring" => {
            let n = (e.rate() * 30).min(e.len());
            let a = e.cur.min(e.len() - n);
            let half = (e.rate() / 2).min(n);
            let tail = (e.rate() * 3).min(n);
            let r = e.cuts.keep(a, a + n).and_then(|_| e.cuts.fade(0, half, false));
            if r.and_then(|_| e.cuts.fade(n - tail, n, true)).is_ok() {
                e.marks.n = 0;
                e.did(17);
            }
            fit_all(e, u.wave(e.bed.on).2);
            u.note = tr(
                "Prvih 30 sekundi. Za drugi deo: Poništi, klikni mesto, pa recept opet.",
                "The first 30 seconds. For others: Undo, click the place, the recipe again.",
            );
        }
        "bed" => return act(shell, win, u, "bed"),
        _ => {}
    }
    true
}

// --------------------------------------------------------------- the room

pub fn run(shell: &mut Shell, arg: &str) {
    let size = boxwin::inner();
    let Ok(win) = Window::open_sized("SoundBox", size.0, size.1, COLS as i32, 1056) else {
        println!("{}", tr("SOUNDBOX treba radni sto.", "SOUNDBOX needs the desk."));
        return;
    };
    win.want_release();
    let mut u = Ui {
        size,
        state: State { tab: 0, folded: false },
        side: if boxwin::workspace().side { Side::Effects } else { Side::None },
        top: 0,
        job: 0,
        spectrum: false,
        note: tr("F1 pokazuje tastere.", "F1 shows the keys."),
        held: None,
        help: false,
        made: (0, 0, 0, 0, -1),
        over_made: (0, 0, 0, 0),
        shades: None,
        shaded: 0,
    };
    draw(&win, &mut u);
    let _ = win.drawn();
    let arg = arg.trim();
    if !arg.is_empty() {
        let known = ["open", "recipe", "join", "bed", "mark", "fx"].iter().any(|w| arg.split(' ').next() == Some(w));
        let mut cmd = Txt::new();
        if !known && (arg.contains(':') || arg.contains('.')) {
            cmd.push("open ");
        }
        cmd.push(arg);
        act(shell, &win, &mut u, cmd.as_str());
    }
    let (mut esc, mut redraw, mut drawn) = (0u8, true, 0u64);
    'run: loop {
        while let Ok(Some(ev)) = win.poll() {
            redraw = true;
            if core::mem::take(&mut u.help) && matches!(ev, Event::Key(_) | Event::Click { .. }) {
                continue;
            }
            match ev {
                Event::Quit => break 'run,
                Event::Resize(w, h) => {
                    u.size = (w, h);
                    if let Some(e) = ed().filter(|e| e.zoom == 0 || e.from == 0) {
                        fit_all(e, u.wave(e.bed.on).2);
                    }
                }
                Event::Wheel(by) => {
                    if let Some(e) = ed() {
                        let w = u.wave(e.bed.on).2;
                        if u.side == Side::History && neo_gfx::modifiers() & 7 == neo_keys::SHIFT {
                            u.top = (u.top as i64 - by).clamp(0, e.past.n as i64 - 1) as usize;
                        } else if neo_gfx::modifiers() & 7 == neo_keys::SHIFT {
                            slide(e, w, -by.signum() as i32 * w / 8);
                        } else {
                            zoom(e, w, by > 0);
                        }
                    }
                }
                Event::Click { x, y, buttons } if buttons & 3 != 0 => {
                    if let Some(cmd) = click(&win, &mut u, x, y, buttons) {
                        act(shell, &win, &mut u, cmd.as_str());
                    }
                }
                Event::Release { x, .. } => release(&mut u, x),
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[' | b'O') if esc == 1 => esc = 2,
                Event::Key(b'0'..=b'9' | b';') if esc == 2 => {
                    esc = if matches!(ev, Event::Key(b'3')) { 3 } else { 2 };
                }
                Event::Key(b'~') if esc == 3 => {
                    esc = 0;
                    act(shell, &win, &mut u, "delete");
                }
                Event::Key(b) if esc >= 2 => {
                    esc = 0;
                    let Some(e) = ed() else {
                        u.help = b == b'P';
                        continue;
                    };
                    let w = u.wave(e.bed.on).2;
                    let jump = (w as u64 * e.zoom / 256 / 20).max(1);
                    let at = e.heard();
                    let to = match b {
                        b'A' | b'B' => {
                            zoom(e, w, b == b'A');
                            continue;
                        }
                        b'C' => (at + jump).min(e.len()),
                        b'D' => at.saturating_sub(jump),
                        b'H' => 0,
                        b'F' => e.len(),
                        b'P' => {
                            u.help = true;
                            continue;
                        }
                        b'Q' => {
                            boxwin::manual();
                            continue;
                        }
                        _ => continue,
                    };
                    go_to(e, w, to);
                }
                Event::Key(b) => {
                    let cmd = match b {
                        0x01 => "all",
                        0x18 => "cut",
                        0x03 => "copy",
                        0x16 => "paste",
                        0x15 => "undo",
                        0x12 => "redo",
                        0x13 => "save",
                        0x0F => "open",
                        0x7F => "delete",
                        b' ' => {
                            toggle();
                            continue;
                        }
                        b'[' | b']' => {
                            if let Some(e) = ed() {
                                let at = e.heard();
                                if b == b'[' {
                                    e.sel = (at, e.sel.1.max(at));
                                } else {
                                    e.sel = (e.sel.0.min(at), at);
                                }
                            }
                            continue;
                        }
                        b'\r' | b'\n' if ed().is_none() => "open",
                        _ => match b.to_ascii_lowercase() {
                            b'k' => "trim",
                            b'i' => "fadein",
                            b'o' => "fadeout",
                            b'n' => "normalise",
                            b'm' => "mark",
                            b'f' => "effects",
                            b'h' => "history",
                            b'p' => "spectrum",
                            b'l' => {
                                if let Some(e) = ed() {
                                    e.looped = !e.looped;
                                }
                                continue;
                            }
                            b'+' | b'=' => "zoomin",
                            b'-' => "zoomout",
                            _ => continue,
                        },
                    };
                    act(shell, &win, &mut u, cmd);
                }
                _ => {}
            }
        }
        if esc == 1 {
            esc = 0;
            redraw = true;
            match ed() {
                Some(e) if e.chosen() => e.sel = (e.cur, e.cur),
                _ => break 'run,
            }
        }
        let cmd = core::mem::replace(asked(), Txt::new());
        if !cmd.as_str().is_empty() {
            redraw = true;
            act(shell, &win, &mut u, cmd.as_str());
        }
        let t = now_ms();
        let mut busy = false;
        if let Some(e) = ed() {
            if e.playing {
                if !e.feed() {
                    e.stop();
                    let (a, _) = e.span();
                    e.cur = a;
                    redraw = true;
                }
                follow(e, u.wave(e.bed.on).2);
                redraw |= t >= drawn + 50;
            }
            // The music of the other room has the decoders while it plays.
            if !deck().player.playing {
                let was = e.src.ready();
                let end = now_ms() + 12;
                while now_ms() < end {
                    busy = e.src.work() || e.bed.on && e.bed.src.work();
                    if !busy {
                        break;
                    }
                }
                redraw |= e.src.ready() != was && t >= drawn + 250 || !busy && e.src.ready() != u.made.3;
            }
            let wide = u.wave(e.bed.on).2;
            if u.spectrum && !busy && shade(&mut u, e, wide) {
                busy = true;
                redraw |= t >= drawn + 120;
                if u.shaded * 2 >= u.wave(e.bed.on).2 {
                    redraw = true;
                }
            }
        }
        if core::mem::take(&mut redraw) {
            drawn = now_ms();
            draw(&win, &mut u);
            if u.help {
                help(&win.canvas, u.size, &tint());
            }
            let _ = win.drawn();
        }
        neo_rt::sleep(if busy { 0 } else { 2 });
    }
    quiet();
    if let Some(e) = ed().filter(|e| e.dirty && !boxwin::goes_on()) {
        // Leaving for good: the cuts are never lost.
        println!("{}", keep(shell, e).as_str());
    }
    let _ = win.close();
}

fn slide(e: &mut Ed, w: i32, dots: i32) {
    let seen = w as u64 * e.zoom / 256;
    let by = dots.unsigned_abs() as u64 * e.zoom / 256;
    e.from = if dots < 0 { e.from.saturating_sub(by) } else { (e.from + by).min(e.len().saturating_sub(seen)) };
}

/// The page turns when the line leaves it.
fn follow(e: &mut Ed, w: i32) {
    let x = to_x(e, e.heard());
    if x >= w || x < 0 {
        let seen = w as u64 * e.zoom / 256;
        e.from = e.heard().min(e.len().saturating_sub(seen));
    }
}

fn go_to(e: &mut Ed, w: i32, at: u64) {
    if e.playing {
        e.play(at);
    }
    e.cur = at;
    follow(e, w);
}

/// A press: a button's command, or what the press itself does.
fn click(win: &Window, u: &mut Ui, x: i32, y: i32, buttons: u64) -> Option<Txt> {
    let Some(e) = ed() else { return Some(text("open")) };
    if y < u.state.high() {
        match u.bar().hit(x, y)? {
            Hit::Tab(k) => u.state.press(k),
            Hit::Fold => u.state.folded = !u.state.folded,
            Hit::Act(a) => return Some(text(a)),
        }
        return None;
    }
    let (w, h) = u.size;
    if u.side != Side::None && x >= w - SIDE {
        if u.side == Side::History {
            let k = u.top + ((y - u.state.high() - 26).max(0) / 20) as usize;
            e.step(k);
            return None;
        }
        let mut got = None;
        fx_places(u, e, &mut |k, b| {
            if (b.0..b.0 + b.2).contains(&x) && (b.1..b.1 + b.3).contains(&y) {
                got = Some((k, b));
            }
        });
        let (k, b) = got?;
        match k {
            0..=4 => u.job = k,
            10..=19 => {
                let f = jobs(u.job).nth(k - 10)?;
                try_it(u, e, f);
            }
            20..=29 => {
                e.draft.fx[k - 20].1 = ((x - b.0) * 100 / b.2).clamp(0, 100) as u8;
                u.held = Some((b.0, 20 + (k - 20) as u8));
            }
            30..=39 => e.draft.take_off(k - 30),
            40 => e.draft_on = !e.draft_on,
            41 => e.looped = !e.looped,
            42 if e.draft.n > 0 => {
                let (a, b) = e.span();
                let c = e.draft;
                let r = e.number(c).and_then(|k| e.cuts.chain(a, b, k).ok());
                if r.is_some() {
                    e.did(14);
                    e.stop();
                    e.draft = Chain::NONE;
                    u.note = tr("Primenjeno. Ctrl+U vraća.", "Applied. Ctrl+U takes it back.");
                }
            }
            43 => {
                e.draft = Chain::NONE;
                e.stop();
            }
            _ => {}
        }
        return None;
    }
    let (o, r) = (u.over(), u.wave(e.bed.on));
    if (o.1..o.1 + o.3).contains(&y) {
        let at = (x.max(0) as u64 * e.len() / o.2.max(1) as u64).min(e.len());
        e.from = at.saturating_sub(r.2 as u64 * e.zoom / 512).min(e.len().saturating_sub(r.2 as u64 * e.zoom / 256));
        if e.playing {
            e.play(at);
        }
        e.cur = at;
        return None;
    }
    if e.bed.on && (r.1 + r.3..h - LINE).contains(&y) {
        let mut rows = [Txt::new(); 9];
        const SET: [(u32, u32); 7] = [(20, 12), (30, 12), (40, 12), (60, 12), (40, 6), (40, 18), (40, 0)];
        for (r, s) in rows.iter_mut().zip(&SET) {
            let _ =
                write!(r, "{} {} %, {} {} dB", say("jačina", "level"), s.0, say("pod glasom", "under the voice"), s.1);
        }
        rows[7] = text(say("Druga muzika…", "Other music…"));
        rows[8] = text(say("Skloni podlogu", "Take the bed away"));
        match choose(win, (x, y), &rows, 2, u.size) {
            Some(k) if k < 7 => (e.bed.level, e.bed.duck) = SET[k],
            Some(7) => {
                e.bed.on = false;
                return Some(text("bed"));
            }
            Some(_) => return Some(text("bed")),
            None => {}
        }
        return None;
    }
    if buttons & 2 != 0 {
        const MENU: [(&str, &str, &str); 10] = [
            ("Iseci", "Cut", "cut"),
            ("Kopiraj", "Copy", "copy"),
            ("Nalepi ovde", "Paste here", "paste"),
            ("Zadrži samo izabrano", "Keep only what is chosen", "trim"),
            ("Pojačavanje", "Fade in", "fadein"),
            ("Stišavanje", "Fade out", "fadeout"),
            ("Najglasnije", "As loud as it goes", "normalise"),
            ("Obeleži ovo mesto", "Mark this place", "mark"),
            ("Sačuvaj izabrano kao WAV", "Save the chosen as a WAV", "savesel"),
            ("Poništi", "Undo", "undo"),
        ];
        let mut rows = [Txt::new(); 10];
        for (r, m) in rows.iter_mut().zip(&MENU) {
            r.push(say(m.0, m.1));
        }
        if !e.chosen() {
            e.stop();
            e.cur = to_at(e, x);
        }
        return choose(win, (x, y), &rows, 0, u.size).map(|k| text(MENU[k].2));
    }
    // A handle of a fade, a mark on the ruler, or a place on the wave.
    let (left, right) = (to_x(e, 0), to_x(e, e.len()));
    if y < r.1 {
        if let Some(m) = e.marks.m[..e.marks.n].iter().rev().find(|m| (0..60).contains(&(x - to_x(e, m.at)))) {
            let at = m.at;
            go_to(e, r.2, at);
            let end = e.marks.m[..e.marks.n].iter().find(|n| n.at > at).map_or(e.len(), |n| n.at);
            e.sel = (at, end);
        }
        return None;
    }
    let kind = match () {
        _ if y < r.1 + 12 && (x - left).abs() < 12 => 1,
        _ if y < r.1 + 12 && (x - right).abs() < 12 => 2,
        _ => 0,
    };
    if kind == 0 {
        let at = to_at(e, x);
        if neo_gfx::modifiers() & 7 == neo_keys::SHIFT {
            let a = if e.chosen() { e.sel.0 } else { e.cur };
            e.sel = (a.min(at), a.max(at));
            return None;
        }
        e.sel = (at, at);
        if e.playing {
            e.play(at);
        }
        e.cur = at;
    }
    u.held = Some((x, kind));
    None
}

/// Let go: what was pulled is as long as the way.
fn release(u: &mut Ui, x: i32) {
    let (Some((from, kind)), Some(e)) = (u.held.take(), ed()) else { return };
    if kind >= 20 {
        let k = (kind - 20) as usize;
        if k < e.draft.n as usize {
            e.draft.fx[k].1 = ((x - from) * 100 / (SIDE - 20)).clamp(0, 100) as u8;
        }
        return;
    }
    if (x - from).abs() < 4 {
        return;
    }
    let (w, n) = (u.wave(e.bed.on), e.len());
    let at = to_at(e, x.clamp(0, w.2));
    let r = match kind {
        1 => e.cuts.fade(0, at, false),
        2 => e.cuts.fade(at, n, true),
        _ => {
            let a = to_at(e, from);
            e.sel = (a.min(at), a.max(at));
            e.cur = e.sel.0;
            if e.playing {
                e.play(e.cur);
            }
            return;
        }
    };
    if r.is_ok() {
        e.stop();
        e.did(8 + kind as u16);
    }
}
