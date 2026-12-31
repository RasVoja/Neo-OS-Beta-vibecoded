//! The host: everything between an adapter's packets and a wireless
//! keyboard's keys. It looks for devices, pairs with them, keeps the keys
//! and connects again, over classic Bluetooth and Low Energy alike.
//!
//! It holds no thread and no clock of its own: the program feeds it
//! packets, words from the user and the time, and it answers through
//! [`Air`].
//!
//! What it does not allow (each was a hole somewhere): a device that is
//! not paired cannot connect, type or pair by itself; reports are read
//! only over an encrypted link; a short key ends the link; a public key
//! that is no point of the curve ends the pairing.

use crate::aes::{self, Block};
use crate::hid::{Held, Input, Map};
use crate::p256;
use core::fmt::Write;

mod files;
mod sound;
use files::{Files, RFCOMM};
use sound::{Sound, AVCTP, AVDTP};

/// The adapter and the rest of the machine, as the host sees them.
pub trait Air {
    /// Sends a command (operation, length, parameters).
    fn command(&mut self, packet: &[u8]);
    /// Sends data (link and flags, length, bytes).
    fn data(&mut self, packet: &[u8]);
    fn random(&mut self, out: &mut [u8]);
    /// A paired device's key, movement or button.
    fn input(&mut self, input: Input);
    /// The list of paired devices changed: keep it.
    fn save(&mut self);
    /// Headphones are ready to play at `rate` frames a second, or gone (0).
    fn headphones(&mut self, _rate: u32) {}
    /// Files (step 628): one that comes begins, with its length (0 when
    /// they do not say); false when there is no room.
    fn file_new(&mut self, _name: &str, _size: u32) -> bool {
        false
    }
    /// Its next bytes.
    fn file_write(&mut self, _d: &[u8]) -> bool {
        false
    }
    /// It is whole (true) or it broke off; also when one of ours ends.
    /// Says whether it is kept.
    fn file_end(&mut self, _whole: bool) -> bool {
        false
    }
    /// One of ours to send: its length.
    fn file_open(&mut self, _path: &str) -> Option<u32> {
        None
    }
    /// Its bytes from `at`; fewer are the end of it.
    fn file_part(&mut self, _at: u32, _out: &mut [u8]) -> usize {
        0
    }
    /// Whether some sound waits to be played.
    fn waits(&mut self) -> bool {
        false
    }
    /// The next stereo frames for the headphones (left and right in turn);
    /// false when there is only silence.
    fn sound(&mut self, _out: &mut [i16]) -> bool {
        false
    }
}

pub const FOUND: usize = 24;
pub const BONDS: usize = 8;
pub const LINKS: usize = 4;
const DESCRIPTOR: usize = 768;
const ROOM: usize = 1024;

/// An address, the lowest byte first (as it travels).
pub type Addr = [u8; 6];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Name {
    b: [u8; 32],
    n: u8,
}

impl Name {
    const NONE: Name = Name { b: [0; 32], n: 0 };

    /// The text up to its end or the last whole letter that fits; signs
    /// that would disturb a list are left out.
    pub fn new(b: &[u8]) -> Name {
        let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
        let text = match core::str::from_utf8(b) {
            Ok(t) => t,
            Err(e) => core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
        };
        let mut name = Name::NONE;
        for c in text.trim().chars().filter(|c| !c.is_control()) {
            let n = name.n as usize;
            if n + c.len_utf8() > name.b.len() {
                break;
            }
            name.n += c.encode_utf8(&mut name.b[n..]).len() as u8;
        }
        name
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n as usize]).unwrap_or("")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Other,
    Keyboard,
    Mouse,
    /// A keyboard with a touchpad, or a receiver for both.
    Both,
    Pad,
    Sound,
    Phone,
    Computer,
}

impl Kind {
    const WORDS: [(Kind, &'static str); 8] = [
        (Kind::Other, "other"),
        (Kind::Keyboard, "keyboard"),
        (Kind::Mouse, "mouse"),
        (Kind::Both, "both"),
        (Kind::Pad, "pad"),
        (Kind::Sound, "sound"),
        (Kind::Phone, "phone"),
        (Kind::Computer, "computer"),
    ];

    pub fn word(self) -> &'static str {
        Self::WORDS.iter().find(|w| w.0 == self).map_or("other", |w| w.1)
    }

    pub fn from_word(w: &str) -> Kind {
        Self::WORDS.iter().find(|k| k.1 == w).map_or(Kind::Other, |k| k.0)
    }

    /// From a classic device's class.
    fn class(c: u32) -> Kind {
        match c >> 8 & 0x1F {
            1 => Kind::Computer,
            2 => Kind::Phone,
            4 => Kind::Sound,
            5 => match (c >> 6 & 3, c >> 2 & 0xF) {
                (1, _) => Kind::Keyboard,
                (2, _) => Kind::Mouse,
                (3, _) => Kind::Both,
                (_, 1 | 2) => Kind::Pad,
                _ => Kind::Other,
            },
            _ => Kind::Other,
        }
    }

    /// From a Low Energy device's appearance.
    fn appearance(a: u16) -> Kind {
        match a {
            0x03C1 => Kind::Keyboard,
            0x03C2 => Kind::Mouse,
            0x03C3 | 0x03C4 => Kind::Pad,
            0x0040..=0x007F => Kind::Phone,
            0x0080..=0x00BF => Kind::Computer,
            0x0840..=0x087F | 0x0940..=0x097F => Kind::Sound,
            _ => Kind::Other,
        }
    }

    fn of(map: &Map) -> Kind {
        match (map.keyboard(), map.mouse(), map.pad()) {
            (_, _, true) => Kind::Pad,
            (true, true, _) => Kind::Both,
            (true, ..) => Kind::Keyboard,
            (_, true, _) => Kind::Mouse,
            _ => Kind::Other,
        }
    }

    /// Whether this version can use it.
    pub fn driven(self) -> bool {
        !matches!(self, Kind::Other | Kind::Phone | Kind::Computer)
    }
}

/// A device heard nearby.
#[derive(Clone, Copy)]
struct Found {
    addr: Addr,
    le: bool,
    /// Its Low Energy address is a random one.
    random: bool,
    name: Name,
    kind: Kind,
    rssi: i8,
    at: u64,
    /// For asking a classic device its name.
    clock: u16,
    asked: bool,
}

/// A paired device and its keys, kept on the disk.
#[derive(Clone, Copy)]
pub struct Bond {
    pub addr: Addr,
    pub le: bool,
    random: bool,
    name: Name,
    pub kind: Kind,
    /// The link key, or the long term key.
    key: Block,
    rand: [u8; 8],
    ediv: u16,
    irk: Block,
    /// The key was agreed on with a number or a check, not blindly.
    checked: bool,
    /// It has lost our key: it is not called again until it is paired anew.
    stale: bool,
    battery: u8,
    /// Its report descriptor (classic only: Low Energy reads it anew).
    desc: [u8; DESCRIPTOR],
    desc_n: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    /// Connected; the keys come next.
    Start,
    Pair,
    Encrypt,
    /// Low Energy: the device hands its keys over.
    Keys,
    /// Reading what it is (GATT or SDP).
    Ask,
    Ready,
}

#[derive(Clone, Copy, Default)]
struct Channel {
    psm: u16,
    here: u16,
    there: u16,
    /// The longest message they take.
    mtu: u16,
    /// The second one for the same thing (the sound, after the words).
    second: bool,
    /// They opened it to ask us (SDP).
    asks: bool,
    /// Their settings answered; ours accepted.
    theirs: bool,
    ours: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Gatt {
    #[default]
    Mtu,
    Services,
    Characteristics,
    Descriptors,
    References(u8),
    Map,
    Listen(u8),
    Battery,
    BatteryListen,
    Done,
}

#[derive(Clone, Copy, Default)]
struct Report {
    /// The attribute of its value, of its switch and of its number.
    value: u16,
    switch: u16,
    reference: u16,
    number: u8,
    input: bool,
}

const REPORTS: usize = 16;
const CHANNELS: usize = 6;

/// Pairing over Low Energy.
#[derive(Clone, Copy)]
struct Smp {
    /// The encryption was asked for; it is not said to be on yet.
    starting: bool,
    request: [u8; 7],
    response: [u8; 7],
    /// Both know Secure Connections.
    secure: bool,
    /// The number typed on the other side takes part.
    passkey: bool,
    /// The number is compared by a person.
    compare: bool,
    number: u32,
    secret: [u8; 32],
    ours: ([u8; 32], [u8; 32]),
    theirs: ([u8; 32], [u8; 32]),
    dh: [u8; 32],
    na: Block,
    nb: Block,
    confirm: Block,
    round: u8,
    mac: Block,
    ltk: Block,
    said_yes: bool,
    /// Keys still to come (bits as in the pairing response).
    wait: u8,
    /// Their check came before the person's yes.
    check: Option<Block>,
}

const SMP: Smp = Smp {
    starting: false,
    request: [0; 7],
    response: [0; 7],
    secure: false,
    passkey: false,
    compare: false,
    number: 0,
    secret: [0; 32],
    ours: ([0; 32], [0; 32]),
    theirs: ([0; 32], [0; 32]),
    dh: [0; 32],
    na: [0; 16],
    nb: [0; 16],
    confirm: [0; 16],
    round: 0,
    mac: [0; 16],
    ltk: [0; 16],
    said_yes: false,
    wait: 0,
    check: None,
};

struct Link {
    handle: u16,
    le: bool,
    addr: Addr,
    random: bool,
    bond: Option<usize>,
    step: Step,
    encrypted: bool,
    /// When the step began.
    since: u64,
    /// Packets the adapter has not sent yet.
    unsent: u8,
    /// A message on its way in: what is here, how much there will be.
    rx: [u8; ROOM],
    rx_n: usize,
    rx_all: usize,
    channels: [Channel; CHANNELS],
    smp: Smp,
    gatt: Gatt,
    /// The attribute asked for last (its opcode), for the answer.
    asked: u8,
    from: u16,
    /// The services' ranges: HID, battery.
    hid: [(u16, u16); 3],
    hid_n: usize,
    at_hid: usize,
    power: (u16, u16),
    battery: u16,
    battery_switch: u16,
    map_at: u16,
    reports: [Report; REPORTS],
    reports_n: usize,
    desc: [u8; DESCRIPTOR],
    desc_n: usize,
    map: Map,
    held: Held,
    /// SDP: a part of a longer answer.
    more: [u8; 17],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// No adapter.
    Absent,
    /// Switched off by the user.
    Off,
    Starting,
    Ready,
    /// It did not answer, or not in a way this host knows.
    Failed,
}

/// Pairing, as the user sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Connecting,
    Pairing,
    /// Type this number on the device.
    Type(u32),
    /// Do both show this number?
    Same(u32),
    Reading,
}

#[derive(Clone, Copy)]
struct Wish {
    addr: Addr,
    le: bool,
    /// As it was heard: a new search empties that list.
    name: Name,
    kind: Kind,
    stage: Stage,
    /// A new pairing (or only a connection to a paired device).
    pair: bool,
    since: u64,
}

const COMMANDS: usize = 12;
const PACKETS: usize = 12;
const PIECE: usize = 679;

pub struct Host {
    pub phase: Phase,
    now: u64,
    setup: u8,
    pub addr: Addr,
    /// Classic and Low Energy are there.
    classic: bool,
    le: bool,
    commands: [([u8; 255], u8); COMMANDS],
    commands_n: usize,
    may_send: bool,
    sent_at: u64,
    packets: [([u8; PIECE + 4], u16, bool); PACKETS],
    packets_n: usize,
    /// What the adapter takes: packet size and how many (classic, LE).
    size: [u16; 2],
    room: [u16; 2],
    found: [Option<Found>; FOUND],
    bonds: [Option<Bond>; BONDS],
    links: [Option<Link>; LINKS],
    /// The user's search, until when.
    look: Option<u64>,
    inquiring: bool,
    naming: Option<Addr>,
    /// Low Energy listening: 0 off, 1 for paired devices, 2 for all.
    listening: u8,
    /// A Low Energy connection is being made (since when).
    calling: Option<u64>,
    wish: Option<Wish>,
    /// Headphones or speakers that are connected.
    sound: Option<Sound>,
    /// A file on its way.
    files: Option<Files>,
    id: u8,
    /// The last thing worth a line, as a word for the window.
    said: &'static str,
    /// Counts changes of anything the window shows.
    pub news: u32,
}

const fn op(group: u16, n: u16) -> u16 {
    group << 10 | n
}

const RESET: u16 = op(3, 3);
const VERSION: u16 = op(4, 1);
const FEATURES: u16 = op(4, 3);
const BUFFERS: u16 = op(4, 5);
const ADDRESS: u16 = op(4, 9);
const EVENT_MASK: u16 = op(3, 1);
const SIMPLE_PAIRING: u16 = op(3, 0x56);
const LE_HOST: u16 = op(3, 0x6D);
const LE_EVENT_MASK: u16 = op(8, 1);
const LE_BUFFERS: u16 = op(8, 2);
const LOCAL_NAME: u16 = op(3, 0x13);
const CLASS: u16 = op(3, 0x24);
const INQUIRY_MODE: u16 = op(3, 0x45);
const POLICY: u16 = op(2, 0xF);
const SECURE_HOST: u16 = op(3, 0x7A);
const SCAN_ENABLE: u16 = op(3, 0x1A);
const INQUIRY: u16 = op(1, 1);
const INQUIRY_CANCEL: u16 = op(1, 2);
const CONNECT: u16 = op(1, 5);
const DISCONNECT: u16 = op(1, 6);
const CONNECT_CANCEL: u16 = op(1, 8);
const ACCEPT: u16 = op(1, 9);
const REJECT: u16 = op(1, 0xA);
const KEY_REPLY: u16 = op(1, 0xB);
const NO_KEY: u16 = op(1, 0xC);
const PIN_REPLY: u16 = op(1, 0xD);
const NO_PIN: u16 = op(1, 0xE);
const AUTHENTICATE: u16 = op(1, 0x11);
const ENCRYPT: u16 = op(1, 0x13);
const REMOTE_NAME: u16 = op(1, 0x19);
const IO_REPLY: u16 = op(1, 0x2B);
const YES: u16 = op(1, 0x2C);
const NO: u16 = op(1, 0x2D);
const NO_PASSKEY: u16 = op(1, 0x2F);
const NO_OOB: u16 = op(1, 0x33);
const NO_IO: u16 = op(1, 0x34);
const KEY_SIZE: u16 = op(5, 8);
const LE_SCAN_SET: u16 = op(8, 0xB);
const LE_SCAN: u16 = op(8, 0xC);
const LE_CONNECT: u16 = op(8, 0xD);
const LE_CONNECT_CANCEL: u16 = op(8, 0xE);
const LE_UPDATE: u16 = op(8, 0x13);
const LE_ENCRYPT: u16 = op(8, 0x19);

/// The start, in order. The first must succeed, the rest say what the
/// adapter has.
const SETUP: [u16; 16] = [
    RESET,
    VERSION,
    FEATURES,
    BUFFERS,
    ADDRESS,
    EVENT_MASK,
    SIMPLE_PAIRING,
    SECURE_HOST,
    LE_HOST,
    LE_EVENT_MASK,
    LE_BUFFERS,
    LOCAL_NAME,
    CLASS,
    INQUIRY_MODE,
    POLICY,
    SCAN_ENABLE,
];

const SDP: u16 = 1;
const CONTROL: u16 = 0x11;
const INTERRUPT: u16 = 0x13;

/// Seconds, in the milliseconds of `now`.
const S: u64 = 1000;

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]))
}

fn take<const N: usize>(b: &[u8], at: usize) -> Option<[u8; N]> {
    b.get(at..at + N)?.try_into().ok()
}

fn turned<const N: usize>(mut b: [u8; N]) -> [u8; N] {
    b.reverse();
    b
}

/// An address and its type, as the pairing sums take them.
fn full(addr: &Addr, random: bool) -> [u8; 7] {
    let mut a = [0; 7];
    a[0] = random as u8;
    a[1..].copy_from_slice(&turned(*addr));
    a
}

/// Bytes being put together for a packet.
struct Out {
    b: [u8; 544],
    n: usize,
}

impl Out {
    fn new() -> Out {
        Out { b: [0; 544], n: 0 }
    }

    fn put(mut self, bytes: &[u8]) -> Out {
        let n = bytes.len().min(self.b.len() - self.n);
        self.b[self.n..self.n + n].copy_from_slice(&bytes[..n]);
        self.n += n;
        self
    }

    fn u16(self, v: u16) -> Out {
        self.put(&v.to_le_bytes())
    }

    fn all(&self) -> &[u8] {
        &self.b[..self.n]
    }
}

/// `AA:BB:CC:DD:EE:FF`, the highest byte first.
pub fn read_addr(t: &str) -> Option<Addr> {
    let mut a = [0; 6];
    let mut parts = t.split(':');
    for b in a.iter_mut().rev() {
        let p = parts.next().filter(|p| p.len() == 2)?;
        *b = u8::from_str_radix(p, 16).ok()?;
    }
    parts.next().is_none().then_some(a)
}

struct Shown<'a>(&'a Addr);

impl core::fmt::Display for Shown<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let a = self.0;
        write!(f, "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}", a[5], a[4], a[3], a[2], a[1], a[0])
    }
}

impl Default for Host {
    fn default() -> Self {
        Self::new()
    }
}

impl Host {
    pub const fn new() -> Host {
        Host {
            phase: Phase::Absent,
            now: 0,
            setup: 0,
            addr: [0; 6],
            classic: false,
            le: false,
            commands: [([0; 255], 0); COMMANDS],
            commands_n: 0,
            may_send: true,
            sent_at: 0,
            packets: [([0; PIECE + 4], 0, false); PACKETS],
            packets_n: 0,
            size: [27; 2],
            room: [0; 2],
            found: [None; FOUND],
            bonds: [None; BONDS],
            links: [const { None }; LINKS],
            look: None,
            inquiring: false,
            naming: None,
            listening: 0,
            calling: None,
            wish: None,
            sound: None,
            files: None,
            id: 0,
            said: "",
            news: 0,
        }
    }

    fn say(&mut self, word: &'static str) {
        self.said = word;
        self.news += 1;
    }

    // ---- Words from outside ----

    /// An adapter is there (its firmware runs) and is started.
    pub fn start(&mut self, air: &mut dyn Air) {
        self.gone(air);
        self.phase = Phase::Starting;
        self.setup = 0;
        self.said = "";
        self.news += 1;
        self.next_setup(air);
    }

    /// The adapter was pulled out (or switched off): nothing goes on.
    pub fn gone(&mut self, air: &mut dyn Air) {
        for l in self.links.iter_mut() {
            if let Some(l) = l {
                l.held.let_go(|i| air.input(i));
            }
            *l = None;
        }
        self.sound_gone(air);
        if let Some(i) = self.files.as_ref().and_then(|f| f.link()) {
            self.files_gone(i, air);
        }
        self.files = None;
        self.phase = Phase::Absent;
        (self.commands_n, self.packets_n, self.may_send) = (0, 0, true);
        (self.look, self.inquiring, self.naming) = (None, false, None);
        (self.listening, self.calling, self.wish) = (0, None, None);
        self.found = [None; FOUND];
        self.news += 1;
    }

    /// `scan`, `stop`, `pair|connect|disconnect|forget <address>`, `yes`,
    /// `no`, `off`, `on`. False: not such a word, or not now.
    pub fn ask(&mut self, words: &str, air: &mut dyn Air) -> bool {
        let mut w = words.split_whitespace();
        let (verb, addr) = (w.next().unwrap_or(""), w.next().and_then(read_addr));
        self.said = "";
        self.news += 1;
        match (verb, addr) {
            ("on", _) => {
                if self.phase != Phase::Ready {
                    self.start(air);
                }
            }
            ("off", _) => {
                self.gone(air);
                self.phase = Phase::Off;
                self.command(air, RESET, &[]);
            }
            ("forget", Some(a)) => self.forget(a, air),
            // Not up yet: it looks as soon as it is.
            ("scan", _) if self.phase == Phase::Starting => self.look = Some(self.now + 25 * S),
            _ if self.phase != Phase::Ready => return false,
            ("scan", _) => {
                self.found = [None; FOUND];
                self.look = Some(self.now + 25 * S);
                self.settle(air);
            }
            ("stop", _) => {
                self.look = None;
                self.settle(air);
            }
            ("pair", Some(a)) => {
                let Some(f) = self.found.iter().flatten().find(|f| f.addr == a).copied() else {
                    self.say("not-found");
                    return false;
                };
                if self.wish.is_some() {
                    self.say("busy");
                    return false;
                }
                self.forget(a, air);
                self.look = None;
                self.wish_for(a, f.le, f.random, true, air);
            }
            ("connect", Some(a)) => {
                let Some(b) = self.bonds.iter().flatten().find(|b| b.addr == a).copied() else { return false };
                for b in self.bonds.iter_mut().flatten().filter(|b| b.addr == a) {
                    b.stale = false;
                }
                if self.wish.is_none() && !self.links.iter().flatten().any(|l| l.addr == a) {
                    self.wish_for(a, b.le, b.random, false, air);
                }
            }
            ("disconnect", Some(a)) => {
                let at = self.bonds.iter().position(|b| b.is_some_and(|b| b.addr == a));
                for i in 0..LINKS {
                    if self.links[i].as_ref().is_some_and(|l| l.addr == a || l.bond.is_some() && l.bond == at) {
                        self.hang_up(i, 0x13, air);
                    }
                }
            }
            ("yes" | "no", _) => return self.answer(verb == "yes", air) || self.files_answer(verb == "yes", air),
            // The path is the rest of the line, spaces and all.
            ("send", Some(a)) => {
                let path = words.trim().splitn(3, ' ').nth(2).unwrap_or("").trim();
                return self.send_file(a, path, air);
            }
            _ => return false,
        }
        true
    }

    /// Time goes on: call it a few times a second.
    pub fn tick(&mut self, now: u64, air: &mut dyn Air) {
        self.now = now;
        self.sound_tick(air);
        self.files_tick(air);
        if !self.may_send && now.saturating_sub(self.sent_at) > 4 * S {
            // The adapter forgot a command.
            self.may_send = true;
            if self.phase == Phase::Starting {
                if self.setup == 0 {
                    self.phase = Phase::Failed;
                    self.say("silent");
                    return;
                }
                self.next_setup(air);
            }
            self.pump(air);
        }
        if self.phase != Phase::Ready {
            return;
        }
        if self.look.is_some_and(|t| now >= t) {
            self.look = None;
            self.news += 1;
            self.settle(air);
        }
        if self.calling.is_some_and(|t| now.saturating_sub(t) > 12 * S) {
            self.calling = None;
            self.command(air, LE_CONNECT_CANCEL, &[]);
            if self.wish.is_some_and(|w| w.le && w.stage == Stage::Connecting) {
                self.wish = None;
                self.say("no-answer");
            }
            self.settle(air);
        }
        if let Some(w) = self.wish {
            // A number to type takes a person a while.
            let long = matches!(w.stage, Stage::Type(_) | Stage::Same(_));
            if now.saturating_sub(w.since) > if long { 60 * S } else { 30 * S } {
                if !w.le && w.stage == Stage::Connecting {
                    self.command(air, CONNECT_CANCEL, &w.addr);
                }
                self.fail(w.addr, "no-answer", air);
            }
        }
        for i in 0..LINKS {
            let Some(l) = self.links[i].as_mut() else { continue };
            let past = now.saturating_sub(l.since);
            match l.step {
                // Some devices promise keys they do not send.
                Step::Keys if past > 2 * S => {
                    l.smp.wait = 0;
                    self.paired(i, air);
                }
                Step::Start | Step::Encrypt if past > 20 * S => self.hang_up(i, 0x13, air),
                Step::Ask if past > 20 * S => {
                    self.say("no-answer");
                    self.hang_up(i, 0x13, air);
                }
                _ => {}
            }
        }
        // Old news of devices nobody hears any more.
        if self.look.is_some() {
            for f in self.found.iter_mut() {
                if f.is_some_and(|f| f.le && now.saturating_sub(f.at) > 20 * S) {
                    *f = None;
                    self.news += 1;
                }
            }
        }
    }

    // ---- For the window and the disk ----

    /// What there is, a line each: `adapter <state> <address>`, `look`,
    /// `dev <address> le|classic <kind> <dBm> paired|near on|off <battery>
    /// <name>`, `pairing <address> <stage> [<number>]`, `said <word>`.
    pub fn tell(&self, w: &mut dyn Write) -> core::fmt::Result {
        let state = match self.phase {
            Phase::Absent => "absent",
            Phase::Off => "off",
            Phase::Starting => "starting",
            Phase::Ready => "ready",
            Phase::Failed => "failed",
        };
        writeln!(w, "adapter {} {}", state, Shown(&self.addr))?;
        if self.look.is_some() {
            writeln!(w, "look")?;
        }
        for (i, b) in self.bonds.iter().enumerate() {
            let Some(b) = b else { continue };
            let on = self.links.iter().flatten().any(|l| l.bond == Some(i) && l.step == Step::Ready);
            let rssi = self.found.iter().flatten().find(|f| f.addr == b.addr).map_or(0, |f| f.rssi);
            writeln!(
                w,
                "dev {} {} {} {} paired {} {} {}",
                Shown(&b.addr),
                if b.le { "le" } else { "classic" },
                b.kind.word(),
                rssi,
                if on { "on" } else { "off" },
                b.battery,
                b.name.as_str()
            )?;
        }
        for f in self.found.iter().flatten() {
            if self.bonds.iter().flatten().any(|b| b.addr == f.addr) {
                continue;
            }
            let (le, kind) = (if f.le { "le" } else { "classic" }, f.kind.word());
            writeln!(w, "dev {} {} {} {} near off 255 {}", Shown(&f.addr), le, kind, f.rssi, f.name.as_str())?;
        }
        if let Some(p) = &self.wish {
            write!(w, "pairing {} ", Shown(&p.addr))?;
            match p.stage {
                Stage::Connecting => writeln!(w, "connecting")?,
                Stage::Pairing => writeln!(w, "pairing")?,
                Stage::Type(n) => writeln!(w, "type {:06}", n)?,
                Stage::Same(n) => writeln!(w, "same {:06}", n)?,
                Stage::Reading => writeln!(w, "reading")?,
            }
        }
        self.files_tell(w)?;
        if !self.said.is_empty() {
            writeln!(w, "said {}", self.said)?;
        }
        Ok(())
    }

    /// The paired devices with their keys, for a file.
    pub fn keep(&self, w: &mut dyn Write) -> core::fmt::Result {
        for b in self.bonds.iter().flatten() {
            let hex = |w: &mut dyn Write, b: &[u8]| -> core::fmt::Result {
                b.iter().try_for_each(|b| write!(w, "{:02x}", b))?;
                w.write_char(' ')
            };
            let way = match (b.le, b.random) {
                (false, _) => "classic",
                (true, false) => "le",
                (true, true) => "le-random",
            };
            write!(w, "{} {} {} {} ", Shown(&b.addr), way, b.kind.word(), if b.checked { "checked" } else { "plain" })?;
            hex(w, &b.key)?;
            hex(w, &b.rand)?;
            hex(w, &b.ediv.to_le_bytes())?;
            hex(w, &b.irk)?;
            match b.desc_n as usize {
                0 => w.write_str("- ")?,
                n => hex(w, &b.desc[..n])?,
            }
            writeln!(w, "{}", b.name.as_str())?;
        }
        Ok(())
    }

    /// Off from the start: the person switched it off last time.
    pub fn stay_off(&mut self) {
        self.phase = Phase::Off;
        self.news += 1;
    }

    /// Reads that file back.
    pub fn remember(&mut self, text: &str) {
        self.bonds = [None; BONDS];
        for (slot, b) in self.bonds.iter_mut().zip(text.lines().filter_map(Bond::read)) {
            *slot = Some(b);
        }
        self.news += 1;
    }

    // ---- Commands and data going out ----

    fn command(&mut self, air: &mut dyn Air, op: u16, p: &[u8]) {
        if self.commands_n == COMMANDS || p.len() > 252 {
            return;
        }
        let c = &mut self.commands[self.commands_n];
        c.0[..2].copy_from_slice(&op.to_le_bytes());
        c.0[2] = p.len() as u8;
        c.0[3..3 + p.len()].copy_from_slice(p);
        c.1 = 3 + p.len() as u8;
        self.commands_n += 1;
        self.pump(air);
    }

    /// Hands on what waits: one command at a time, data as the adapter has
    /// room for it.
    fn pump(&mut self, air: &mut dyn Air) {
        if self.may_send && self.commands_n > 0 {
            let c = self.commands[0];
            self.commands.copy_within(1..self.commands_n, 0);
            self.commands_n -= 1;
            (self.may_send, self.sent_at) = (false, self.now);
            air.command(&c.0[..c.1 as usize]);
        }
        let mut i = 0;
        while i < self.packets_n {
            let (b, n, le) = &self.packets[i];
            let handle = u16::from_le_bytes([b[0], b[1]]) & 0xFFF;
            let pool = *le as usize;
            let link = self.links.iter_mut().flatten().find(|l| l.handle == handle);
            if link.is_some() && self.room[pool] == 0 {
                i += 1;
                continue;
            }
            if let Some(l) = link {
                l.unsent += 1;
                self.room[pool] -= 1;
                air.data(&b[..*n as usize]);
            }
            self.packets.copy_within(i + 1..self.packets_n, i);
            self.packets_n -= 1;
        }
    }

    /// Sends a message on a channel of link `i`, in pieces the adapter
    /// takes.
    fn send(&mut self, i: usize, channel: u16, m: &[u8], air: &mut dyn Air) {
        let Some(l) = &self.links[i] else { return };
        let (handle, le) = (l.handle, l.le);
        let piece = (self.size[le as usize] as usize).clamp(27, PIECE);
        let head = [m.len() as u8, (m.len() >> 8) as u8, channel as u8, (channel >> 8) as u8];
        let total = 4 + m.len();
        let at = |k: usize| if k < 4 { head[k] } else { m[k - 4] };
        // Half a message is worse than none.
        if self.packets_n + total.div_ceil(piece) > PACKETS {
            return;
        }
        let mut done = 0;
        while done < total {
            let n = piece.min(total - done);
            let p = &mut self.packets[self.packets_n];
            // The first piece (not to be flushed), or one that goes on.
            let flags = if done == 0 { 0u16 } else { 1 << 12 };
            p.0[..2].copy_from_slice(&(handle | flags).to_le_bytes());
            p.0[2..4].copy_from_slice(&(n as u16).to_le_bytes());
            (0..n).for_each(|k| p.0[4 + k] = at(done + k));
            (p.1, p.2) = (4 + n as u16, le);
            self.packets_n += 1;
            done += n;
        }
        self.pump(air);
    }

    fn hang_up(&mut self, i: usize, why: u8, air: &mut dyn Air) {
        if let Some(l) = self.links[i].as_mut() {
            let h = l.handle.to_le_bytes();
            // Once is enough while it goes.
            (l.step, l.since) = (Step::Start, self.now);
            self.command(air, DISCONNECT, &[h[0], h[1], why]);
        }
    }

    fn step(&mut self, i: usize, step: Step) {
        let now = self.now;
        if let Some(l) = self.links[i].as_mut() {
            (l.step, l.since) = (step, now);
        }
    }

    fn stage(&mut self, addr: &Addr, stage: Stage) {
        let now = self.now;
        if let Some(w) = self.wish.as_mut().filter(|w| w.addr == *addr) {
            (w.stage, w.since) = (stage, now);
            self.news += 1;
        }
    }

    // ---- Starting ----

    fn next_setup(&mut self, air: &mut dyn Air) {
        let Some(&next) = SETUP.get(self.setup as usize) else {
            self.phase = Phase::Ready;
            self.news += 1;
            self.settle(air);
            return;
        };
        match next {
            // All the events named here, but not the ones of version 2.
            EVENT_MASK => self.command(air, next, &[0xFF, 0xFF, 0xFB, 0xFF, 0x07, 0xF8, 0xBF, 0x3D]),
            SIMPLE_PAIRING | SECURE_HOST => self.command(air, next, &[1]),
            LE_HOST => self.command(air, next, &[1, 0]),
            LE_EVENT_MASK => self.command(air, next, &[0x1F, 0, 0, 0, 0, 0, 0, 0]),
            LOCAL_NAME => {
                let mut name = [0; 248];
                name[..3].copy_from_slice(b"Neo");
                self.command(air, next, &name);
            }
            // A desktop computer.
            CLASS => self.command(air, next, &[0x04, 0x01, 0x00]),
            INQUIRY_MODE => self.command(air, next, &[2]),
            // Roles may change; a quiet device may sleep between reports.
            POLICY => self.command(air, next, &[5, 0]),
            // Answers calls only when somebody paired may call.
            SCAN_ENABLE => self.answer_calls(air),
            _ => self.command(air, next, &[]),
        }
    }

    fn answer_calls(&mut self, air: &mut dyn Air) {
        let on = self.bonds.iter().flatten().any(|b| !b.le);
        self.command(air, SCAN_ENABLE, &[if on { 2 } else { 0 }]);
    }

    fn done(&mut self, op: u16, p: &[u8], air: &mut dyn Air) {
        let status = p.first().copied().unwrap_or(0xFF);
        let ok = status == 0;
        match op {
            RESET if !ok && self.phase == Phase::Starting => {
                self.phase = Phase::Failed;
                self.say("refused");
                return;
            }
            FEATURES if ok => {
                let f4 = p.get(5).copied().unwrap_or(0);
                (self.classic, self.le) = (f4 & 0x20 == 0, f4 & 0x40 != 0);
            }
            BUFFERS if ok => {
                if let (Some(size), Some(n)) = (u16_at(p, 1), u16_at(p, 4)) {
                    (self.size, self.room) = ([size; 2], [n; 2]);
                }
            }
            LE_BUFFERS if ok => {
                // None of its own: they are shared with classic.
                if let (Some(size), Some(&n)) = (u16_at(p, 1), p.get(3)) {
                    if size != 0 && n != 0 {
                        (self.size[1], self.room[1]) = (size, n as u16);
                    }
                }
            }
            ADDRESS if ok => self.addr = take(p, 1).unwrap_or([0; 6]),
            KEY_SIZE => match (u16_at(p, 1).and_then(|h| self.by_handle(h)), p.get(3)) {
                // Somebody in between may have made the key short (the KNOB
                // attack, 2019).
                (Some(i), Some(&size)) if ok && size < 7 => {
                    self.say("weak");
                    self.hang_up(i, 5, air);
                }
                (Some(i), _) => self.secured(i, air),
                // An adapter that cannot say: every link that waits goes on.
                _ => self.size_unknown(air),
            },
            _ => {}
        }
        if self.phase == Phase::Starting && SETUP.get(self.setup as usize) == Some(&op) {
            self.setup += 1;
            self.next_setup(air);
        }
    }

    fn size_unknown(&mut self, air: &mut dyn Air) {
        for i in 0..LINKS {
            if self.links[i].as_ref().is_some_and(|l| !l.le && l.encrypted && l.step == Step::Encrypt) {
                self.secured(i, air);
            }
        }
    }

    // ---- Looking and connecting ----

    /// Brings searching in line with what is wanted now.
    fn settle(&mut self, air: &mut dyn Air) {
        if self.phase != Phase::Ready {
            return;
        }
        let look = self.look.is_some();
        let calling = self.calling.is_some() || self.wish.is_some_and(|w| w.stage == Stage::Connecting);
        if self.classic {
            if look && !self.inquiring && !calling {
                // The general inquiry, about ten seconds.
                self.inquiring = true;
                self.command(air, INQUIRY, &[0x33, 0x8B, 0x9E, 8, 0]);
            } else if self.inquiring && (!look || calling) {
                self.inquiring = false;
                self.command(air, INQUIRY_CANCEL, &[]);
            }
        }
        if self.le {
            let away = (0..BONDS).any(|i| {
                self.bonds[i].is_some_and(|b| b.le && !b.stale)
                    && !self.links.iter().flatten().any(|l| l.bond == Some(i))
            });
            let want = match (calling, look, away) {
                (true, ..) => 0,
                (_, true, _) => 2,
                (_, _, true) => 1,
                _ => 0,
            };
            if want != self.listening {
                if self.listening != 0 {
                    self.command(air, LE_SCAN, &[0, 0]);
                }
                if want != 0 {
                    // The user's search asks for names; the quiet one only
                    // listens, a third of the time.
                    let (active, window) = if want == 2 { (1, 0x60) } else { (0, 0x20) };
                    self.command(air, LE_SCAN_SET, &[active, 0x60, 0, window, 0, 0, 0]);
                    self.command(air, LE_SCAN, &[1, 0]);
                }
                self.listening = want;
            }
        }
    }

    fn wish_for(&mut self, addr: Addr, le: bool, random: bool, pair: bool, air: &mut dyn Air) {
        let (name, kind) = self
            .found
            .iter()
            .flatten()
            .find(|f| f.addr == addr)
            .map_or((Name::NONE, Kind::Other), |f| (f.name, f.kind));
        self.wish = Some(Wish { addr, le, name, kind, stage: Stage::Connecting, pair, since: self.now });
        self.news += 1;
        self.settle(air);
        if le {
            self.call(addr, random, air);
        } else {
            let clock = self.found.iter().flatten().find(|f| f.addr == addr).map_or(0, |f| f.clock);
            // Any packet of the basic rate, page scan mode R2, roles may
            // change.
            let clock = if clock != 0 { clock | 0x8000 } else { 0 };
            self.command(air, CONNECT, Out::new().put(&addr).u16(0xCC18).put(&[2, 0]).u16(clock).put(&[1]).all());
        }
    }

    /// Low Energy: connects to an address heard just now.
    fn call(&mut self, addr: Addr, random: bool, air: &mut dyn Air) {
        self.calling = Some(self.now);
        self.settle(air);
        // Reports every 7.5 to 15 ms; given up after five seconds of
        // silence.
        let p = Out::new().u16(0x60).u16(0x60).put(&[0, random as u8]).put(&addr).put(&[0]);
        let p = p.u16(6).u16(12).u16(0).u16(500).u16(0).u16(0);
        self.command(air, LE_CONNECT, p.all());
    }

    fn forget(&mut self, addr: Addr, air: &mut dyn Air) {
        let Some(k) = self.bonds.iter().position(|b| b.is_some_and(|b| b.addr == addr)) else { return };
        self.bonds[k] = None;
        for i in 0..LINKS {
            if self.links[i].as_ref().is_some_and(|l| l.bond == Some(k)) {
                if let Some(l) = self.links[i].as_mut() {
                    l.bond = None;
                    l.held.let_go(|i| air.input(i));
                }
                self.hang_up(i, 0x13, air);
            }
        }
        self.news += 1;
        air.save();
        if self.phase == Phase::Ready {
            self.answer_calls(air);
            self.settle(air);
        }
    }

    /// A device heard: `name` empty and `kind` Other say nothing new.
    #[allow(clippy::too_many_arguments)]
    fn heard(&mut self, addr: Addr, le: bool, random: bool, name: Name, kind: Kind, rssi: i8, clock: u16) {
        let new = Found { addr, le, random, name, kind, rssi, at: self.now, clock, asked: false };
        let at = self.found.iter().position(|f| f.is_some_and(|f| f.addr == addr && f.le == le));
        let slot = at.or_else(|| self.found.iter().position(|f| f.is_none())).or_else(|| {
            // Full: the faintest one makes room for a louder one.
            let k = (0..FOUND).min_by_key(|&k| self.found[k].map_or(0, |f| f.rssi))?;
            self.found[k].is_some_and(|f| f.rssi < rssi).then_some(k)
        });
        let Some(slot) = slot else { return };
        let old = self.found[slot].filter(|_| at.is_some());
        let mut now = new;
        if let Some(o) = old {
            if name == Name::NONE {
                now.name = o.name;
            }
            if kind == Kind::Other {
                now.kind = o.kind;
            }
            now.asked = o.asked;
        }
        if old.is_none_or(|o| o.name != now.name || o.kind != now.kind || (o.rssi - now.rssi).unsigned_abs() > 5) {
            self.news += 1;
        }
        self.found[slot] = Some(now);
    }

    /// The name, class and services out of advertising data.
    fn advert(d: &[u8]) -> (Name, Kind) {
        let (mut name, mut kind) = (Name::NONE, Kind::Other);
        let mut i = 0;
        while let Some(&n) = d.get(i).filter(|&&n| n > 0) {
            let Some(part) = d.get(i + 1..i + 1 + n as usize) else { break };
            let body = &part[1..];
            match part[0] {
                9 => name = Name::new(body),
                8 if name == Name::NONE => name = Name::new(body),
                0x19 => kind = u16_at(body, 0).map_or(kind, Kind::appearance),
                0x0D if body.len() >= 3 => kind = Kind::class(u32::from_le_bytes([body[0], body[1], body[2], 0])),
                _ => {}
            }
            i += 1 + n as usize;
        }
        (name, kind)
    }

    /// Which paired device an address belongs to: its own, or one it made
    /// up with its identity key.
    fn bond_of(&self, addr: &Addr, le: bool, random: bool) -> Option<usize> {
        self.bonds.iter().position(|b| {
            let Some(b) = b.as_ref().filter(|b| b.le == le) else { return false };
            if b.addr == *addr {
                return true;
            }
            le && random
                && addr[5] >> 6 == 1
                && b.irk != [0; 16]
                && aes::ah(&turned(b.irk), &[addr[5], addr[4], addr[3]]) == [addr[2], addr[1], addr[0]]
        })
    }

    /// Asks the next nameless classic device for its name.
    fn ask_names(&mut self, air: &mut dyn Air) {
        if self.naming.is_some() || self.look.is_none() || self.inquiring {
            return;
        }
        let next = self.found.iter_mut().flatten().find(|f| !f.le && f.name == Name::NONE && !f.asked);
        if let Some(f) = next {
            f.asked = true;
            let (addr, clock) = (f.addr, f.clock | 0x8000);
            self.naming = Some(addr);
            self.command(air, REMOTE_NAME, Out::new().put(&addr).put(&[2, 0]).u16(clock).all());
        }
    }

    fn by_handle(&self, h: u16) -> Option<usize> {
        self.links.iter().position(|l| l.as_ref().is_some_and(|l| l.handle == h & 0xFFF))
    }

    fn by_addr(&self, a: &Addr) -> Option<usize> {
        self.links.iter().position(|l| l.as_ref().is_some_and(|l| !l.le && l.addr == *a))
    }

    fn connected(&mut self, handle: u16, addr: Addr, le: bool, random: bool, air: &mut dyn Air) {
        let bond = self.bond_of(&addr, le, random);
        let wished = self.wish.is_some_and(|w| w.addr == addr && w.pair);
        let slot = self.links.iter().position(|l| l.is_none());
        let Some(i) = slot.filter(|_| bond.is_some() || wished) else {
            // Nobody asked for it, or there is no room.
            let h = handle.to_le_bytes();
            self.command(air, DISCONNECT, &[h[0], h[1], 0x13]);
            return;
        };
        self.links[i] = Some(Link {
            handle: handle & 0xFFF,
            le,
            addr,
            random,
            bond,
            step: Step::Start,
            encrypted: false,
            since: self.now,
            unsent: 0,
            rx: [0; ROOM],
            rx_n: 0,
            rx_all: 0,
            channels: [Channel::default(); CHANNELS],
            smp: SMP,
            gatt: Gatt::Mtu,
            asked: 0,
            from: 0,
            hid: [(0, 0); 3],
            hid_n: 0,
            at_hid: 0,
            power: (0, 0),
            battery: 0,
            battery_switch: 0,
            map_at: 0,
            reports: [Report::default(); REPORTS],
            reports_n: 0,
            desc: [0; DESCRIPTOR],
            desc_n: 0,
            map: Map::default(),
            held: Held::default(),
            more: [0; 17],
        });
        self.stage(&addr, Stage::Pairing);
        let h = handle.to_le_bytes();
        match (le, bond.and_then(|b| self.bonds[b])) {
            (true, Some(b)) => {
                self.step(i, Step::Encrypt);
                let p = Out::new().put(&h).put(&b.rand).u16(b.ediv).put(&b.key);
                self.command(air, LE_ENCRYPT, p.all());
            }
            (true, None) => self.smp_start(i, air),
            (false, _) => {
                self.step(i, if bond.is_some() { Step::Encrypt } else { Step::Pair });
                self.command(air, AUTHENTICATE, &h);
            }
        }
        self.settle(air);
    }

    fn dropped(&mut self, i: usize, why: u8, air: &mut dyn Air) {
        let Some(mut l) = self.links[i].take() else { return };
        l.held.let_go(|i| air.input(i));
        if self.sound.as_ref().is_some_and(|s| s.link == i) {
            self.sound_gone(air);
        }
        self.files_gone(i, air);
        self.files_failed(&l.addr, air);
        self.room[l.le as usize] += l.unsent as u16;
        if self.wish.is_some_and(|w| w.addr == l.addr) {
            self.wish = None;
            if self.said.is_empty() {
                // 5, 6 and 0x3D: the keys did not match.
                self.said = if matches!(why, 5 | 6 | 0x3D) { "keys" } else { "dropped" };
            }
        }
        self.news += 1;
        self.settle(air);
    }

    /// The wish cannot come true.
    fn fail(&mut self, addr: Addr, word: &'static str, air: &mut dyn Air) {
        if self.wish.is_some_and(|w| w.addr == addr) {
            self.wish = None;
            self.files_failed(&addr, air);
            self.say(word);
        }
        if let Some(i) = self.links.iter().position(|l| l.as_ref().is_some_and(|l| l.addr == addr)) {
            self.hang_up(i, 0x13, air);
        }
        self.settle(air);
    }

    /// The user said yes or no to a number.
    fn answer(&mut self, yes: bool, air: &mut dyn Air) -> bool {
        let Some(w) = self.wish.filter(|w| matches!(w.stage, Stage::Same(_) | Stage::Type(_))) else { return false };
        if !yes {
            if !w.le && matches!(w.stage, Stage::Same(_)) {
                self.command(air, NO, &w.addr);
            }
            self.fail(w.addr, "refused-by-you", air);
            return true;
        }
        if matches!(w.stage, Stage::Type(_)) {
            return false;
        }
        self.stage(&w.addr, Stage::Pairing);
        if !w.le {
            self.command(air, YES, &w.addr);
        } else if let Some(i) = self.links.iter().position(|l| l.as_ref().is_some_and(|l| l.addr == w.addr)) {
            if let Some(l) = self.links[i].as_mut() {
                l.smp.said_yes = true;
            }
            self.smp_check(i, air);
        }
        true
    }

    // ---- Events ----

    /// An event from the adapter: its number, its length, its bytes.
    pub fn event(&mut self, e: &[u8], air: &mut dyn Air) {
        let Some(p) = e.get(2..) else { return };
        let p = &p[..p.len().min(e[1] as usize)];
        self.event_inner(e[0], p, air);
        self.pump(air);
    }

    fn event_inner(&mut self, code: u8, p: &[u8], air: &mut dyn Air) -> Option<()> {
        p.first()?;
        match code {
            // Command complete, command status.
            0x0E => {
                self.may_send = p.first().is_some_and(|&n| n > 0);
                let op = u16_at(p, 1)?;
                if op != 0 {
                    self.done(op, p.get(3..)?, air);
                }
            }
            0x0F => {
                self.may_send = p.get(1).is_some_and(|&n| n > 0);
                let (status, op) = (p[0], u16_at(p, 2)?);
                if status != 0 {
                    self.refused(op, status, air);
                }
            }
            // Devices found: plain, with loudness, with their own words.
            0x02 | 0x22 => {
                let n = *p.first()? as usize;
                for k in 0..n {
                    // 0x02 has a reserved byte more and no loudness.
                    let r = p.get(1 + 14 * k..15 + 14 * k)?;
                    let at = if code == 2 { 9 } else { 8 };
                    let class = u32::from_le_bytes([r[at], r[at + 1], r[at + 2], 0]);
                    let rssi = if code == 2 { -70 } else { r[13] as i8 };
                    self.heard(take(r, 0)?, false, false, Name::NONE, Kind::class(class), rssi, u16_at(r, at + 3)?);
                }
            }
            0x2F => {
                let r = p.get(1..15)?;
                let (name, _) = Self::advert(p.get(15..)?);
                let class = u32::from_le_bytes([r[8], r[9], r[10], 0]);
                self.heard(take(r, 0)?, false, false, name, Kind::class(class), r[13] as i8, u16_at(r, 11)?);
            }
            0x01 => {
                self.inquiring = false;
                self.ask_names(air);
                if self.naming.is_none() {
                    self.settle(air);
                }
            }
            0x07 => {
                let addr: Addr = take(p, 1)?;
                if p[0] == 0 {
                    let name = Name::new(p.get(7..)?);
                    for f in self.found.iter_mut().flatten().filter(|f| f.addr == addr) {
                        f.name = name;
                    }
                    for b in self.bonds.iter_mut().flatten().filter(|b| b.addr == addr && b.name == Name::NONE) {
                        b.name = name;
                    }
                    self.news += 1;
                }
                self.naming = None;
                self.ask_names(air);
                if self.naming.is_none() {
                    self.settle(air);
                }
            }
            // Somebody calls: only a paired device gets through.
            0x04 => {
                let addr: Addr = take(p, 0)?;
                let known = p.get(9) == Some(&1) && self.bond_of(&addr, false, false).is_some();
                let mut m = [0; 7];
                m[..6].copy_from_slice(&addr);
                if known {
                    self.command(air, ACCEPT, &m);
                } else {
                    m[6] = 0x0F;
                    self.command(air, REJECT, &m);
                }
            }
            0x03 => {
                let addr: Addr = take(p, 3)?;
                if p[0] == 0 {
                    self.connected(u16_at(p, 1)?, addr, false, false, air);
                } else {
                    self.fail(addr, "no-answer", air);
                }
            }
            0x05 => {
                if p[0] == 0 {
                    let i = self.by_handle(u16_at(p, 1)?)?;
                    self.dropped(i, *p.get(3)?, air);
                }
            }
            0x06 => {
                let i = self.by_handle(u16_at(p, 1)?)?;
                let l = self.links[i].as_ref()?;
                if p[0] == 0 {
                    let h = l.handle.to_le_bytes();
                    self.step(i, Step::Encrypt);
                    self.command(air, ENCRYPT, &[h[0], h[1], 1]);
                } else {
                    self.no_keys(i, p[0], air);
                }
            }
            // Encryption is on (or could not be).
            0x08 => {
                let i = self.by_handle(u16_at(p, 1)?)?;
                if p[0] != 0 || p.get(3) == Some(&0) {
                    self.no_keys(i, p[0], air);
                    return None;
                }
                let l = self.links[i].as_mut()?;
                l.encrypted = true;
                if l.le {
                    self.secured(i, air);
                } else {
                    let h = l.handle.to_le_bytes();
                    self.command(air, KEY_SIZE, &h);
                }
            }
            // The key changed or was refreshed: nothing to do.
            0x30 => {}
            0x13 => {
                for k in 0..*p.first()? as usize {
                    let (h, n) = (u16_at(p, 1 + 4 * k)?, u16_at(p, 3 + 4 * k)?);
                    if let Some(l) = self.links.iter_mut().flatten().find(|l| l.handle == h & 0xFFF) {
                        let n = n.min(l.unsent as u16);
                        l.unsent -= n as u8;
                        self.room[l.le as usize] += n;
                    }
                }
            }
            // The link key: the adapter asks for it, or has a new one.
            0x17 => {
                let addr: Addr = take(p, 0)?;
                match self.bond_of(&addr, false, false).and_then(|b| self.bonds[b]) {
                    Some(b) => self.command(air, KEY_REPLY, Out::new().put(&addr).put(&b.key).all()),
                    None => self.command(air, NO_KEY, &addr),
                }
            }
            0x18 => {
                let (addr, key): (Addr, Block) = (take(p, 0)?, take(p, 6)?);
                let kind = *p.get(22)?;
                let i = self.by_addr(&addr)?;
                // Type 3 is the debug key everybody knows.
                if kind != 3 && (self.wished(&addr) || self.links[i].as_ref()?.bond.is_some()) {
                    // 5 and 8: agreed on with a number.
                    let l = self.links[i].as_mut()?;
                    l.smp.ltk = key;
                    l.smp.said_yes = matches!(kind, 5 | 8);
                    self.keep_bond(i, air);
                }
            }
            // An old keyboard wants a PIN; an old mouse has 0000.
            0x16 => {
                let addr: Addr = take(p, 0)?;
                if !self.wished(&addr) {
                    self.command(air, NO_PIN, &addr);
                    return None;
                }
                let typed = !matches!(self.kind_of(&addr), Kind::Mouse | Kind::Sound);
                let mut pin = *b"0000\0\0";
                if typed {
                    let n = self.number(air);
                    (0..6).for_each(|k| pin[k] = b'0' + (n / 10u32.pow(5 - k as u32) % 10) as u8);
                    self.stage(&addr, Stage::Type(n));
                }
                let n = if typed { 6 } else { 4 };
                self.command(air, PIN_REPLY, Out::new().put(&addr).put(&[n]).put(&pin).put(&[0; 10]).all());
            }
            // Simple pairing: what we can do, …
            0x31 => {
                let addr: Addr = take(p, 0)?;
                if self.wished(&addr) {
                    // A screen and yes or no; a keyboard's number is asked
                    // for (bonding, 5 with protection, 4 without).
                    let need = if matches!(self.kind_of(&addr), Kind::Mouse | Kind::Pad | Kind::Sound) { 4 } else { 5 };
                    self.command(air, IO_REPLY, Out::new().put(&addr).put(&[1, 0, need]).all());
                } else {
                    self.command(air, NO_IO, Out::new().put(&addr).put(&[0x18]).all());
                }
            }
            0x32 => {
                let i = self.by_addr(&take(p, 0)?)?;
                self.links[i].as_mut()?.smp.response[1] = *p.get(6)?;
            }
            0x33 => {
                let (addr, n): (Addr, [u8; 4]) = (take(p, 0)?, take(p, 6)?);
                if !self.wished(&addr) {
                    self.command(air, NO, &addr);
                    return None;
                }
                let i = self.by_addr(&addr)?;
                // It has no screen to compare with (a mouse): the user's
                // own click on Pair is the yes.
                if self.links[i].as_ref()?.smp.response[1] == 3 {
                    self.command(air, YES, &addr);
                } else {
                    self.stage(&addr, Stage::Same(u32::from_le_bytes(n)));
                }
            }
            0x34 => self.command(air, NO_PASSKEY, &take::<6>(p, 0)?),
            0x35 => self.command(air, NO_OOB, &take::<6>(p, 0)?),
            0x3B => {
                let (addr, n): (Addr, [u8; 4]) = (take(p, 0)?, take(p, 6)?);
                self.stage(&addr, Stage::Type(u32::from_le_bytes(n)));
            }
            0x36 => {
                let addr: Addr = take(p, 1)?;
                if p[0] != 0 && self.wished(&addr) {
                    self.fail(addr, "refused", air);
                } else {
                    self.stage(&addr, Stage::Pairing);
                }
            }
            0x3E => self.le_event(p, air)?,
            _ => {}
        }
        Some(())
    }

    fn wished(&self, addr: &Addr) -> bool {
        self.wish.is_some_and(|w| w.addr == *addr && w.pair)
    }

    fn kind_of(&self, addr: &Addr) -> Kind {
        self.wish.filter(|w| w.addr == *addr).map_or(Kind::Other, |w| w.kind)
    }

    fn number(&mut self, air: &mut dyn Air) -> u32 {
        let mut b = [0; 8];
        air.random(&mut b);
        (u64::from_le_bytes(b) % 1_000_000) as u32
    }

    fn refused(&mut self, op: u16, status: u8, air: &mut dyn Air) {
        if self.phase == Phase::Starting && SETUP.get(self.setup as usize) == Some(&op) {
            // It does not know this one: the next.
            self.done(op, &[status], air);
            return;
        }
        match op {
            KEY_SIZE => self.size_unknown(air),
            INQUIRY => self.inquiring = false,
            REMOTE_NAME => {
                self.naming = None;
                self.ask_names(air);
            }
            LE_CONNECT | CONNECT => {
                if op == LE_CONNECT {
                    self.calling = None;
                }
                if let Some(w) = self.wish.filter(|w| w.stage == Stage::Connecting) {
                    self.fail(w.addr, if status == 0x0D { "busy" } else { "no-answer" }, air);
                }
            }
            _ => {}
        }
    }

    /// The device and we do not have the same keys.
    fn no_keys(&mut self, i: usize, why: u8, air: &mut dyn Air) {
        let Some(l) = &self.links[i] else { return };
        let (addr, bond) = (l.addr, l.bond);
        if bond.is_some() && matches!(why, 5 | 6) {
            self.say("pair-again");
            if let Some(b) = bond.and_then(|b| self.bonds[b].as_mut()) {
                b.stale = true;
            }
        }
        if self.wish.is_some_and(|w| w.addr == addr) {
            self.fail(addr, if bond.is_some() { "pair-again" } else { "refused" }, air);
        } else {
            self.hang_up(i, 5, air);
        }
    }

    /// The link is encrypted.
    fn secured(&mut self, i: usize, air: &mut dyn Air) {
        let Some(l) = self.links[i].as_mut() else { return };
        match (l.le, l.step) {
            (true, Step::Pair) => {
                self.step(i, Step::Keys);
                self.keys_come(i, air);
            }
            (true, _) => {
                self.step(i, Step::Ask);
                self.gatt_next(i, air);
            }
            // The second time (a key refreshed) changes nothing.
            (false, Step::Ready | Step::Ask) => {}
            (false, _) => {
                self.step(i, Step::Ask);
                let addr = self.links[i].as_ref().map_or([0; 6], |l| l.addr);
                self.stage(&addr, Stage::Reading);
                self.classic_next(i, air);
            }
        }
    }

    /// Keeps the keys of link `i` (in its `smp`), as a new bond or in place
    /// of the old one.
    fn keep_bond(&mut self, i: usize, air: &mut dyn Air) {
        let Some(l) = &self.links[i] else { return };
        let w = self.wish.filter(|w| w.addr == l.addr);
        let s = &l.smp;
        // Low Energy: `confirm` holds its identity key by now, `secret` its
        // identity address.
        let own = l.le && s.secret[7] == 1;
        let b = Bond {
            addr: if own { take(&s.secret, 1).unwrap_or(l.addr) } else { l.addr },
            le: l.le,
            random: if own { s.secret[0] == 1 } else { l.random },
            name: w.map_or(Name::NONE, |w| w.name),
            kind: w.map_or(Kind::Other, |w| w.kind),
            key: s.ltk,
            rand: take(&s.nb, 0).unwrap_or([0; 8]),
            ediv: s.number as u16,
            irk: if l.le { s.confirm } else { [0; 16] },
            checked: s.said_yes,
            stale: false,
            battery: 255,
            desc: [0; DESCRIPTOR],
            desc_n: 0,
        };
        let same = |o: &Option<Bond>| o.is_some_and(|o| o.addr == b.addr && o.le == b.le);
        let old = l.bond.or_else(|| self.bonds.iter().position(same));
        let slot = old.or_else(|| self.bonds.iter().position(|b| b.is_none()));
        let Some(k) = slot else {
            let addr = l.addr;
            self.fail(addr, "full", air);
            return;
        };
        self.bonds[k] = Some(match old.and(self.bonds[k]) {
            Some(o) if !b.le => Bond { key: b.key, checked: b.checked, stale: false, ..o },
            _ => b,
        });
        if let Some(l) = self.links[i].as_mut() {
            l.bond = Some(k);
            // The address it was heard under may have been a passing one.
            let passing = l.addr;
            if own && passing != b.addr {
                for f in self.found.iter_mut().filter(|f| f.is_some_and(|f| f.addr == passing)) {
                    *f = None;
                }
            }
        }
        self.news += 1;
        air.save();
        if !b.le {
            self.answer_calls(air);
        }
    }

    /// Everything needed is read: it works.
    fn ready(&mut self, i: usize, air: &mut dyn Air) {
        self.step(i, Step::Ready);
        let Some(l) = self.links[i].as_mut() else { return };
        l.map = Map::parse(&l.desc[..l.desc_n]);
        let bond = l.bond;
        let known = bond.and_then(|b| self.bonds[b].as_ref()).map_or(Kind::Other, |b| b.kind);
        let keep = matches!(known, Kind::Sound | Kind::Phone | Kind::Computer);
        let (addr, kind) = (l.addr, if keep { known } else { Kind::of(&l.map) });
        if let Some(b) = bond.and_then(|b| self.bonds[b].as_mut()) {
            let mut new = false;
            if !b.le && b.desc[..b.desc_n as usize] != l.desc[..l.desc_n] {
                b.desc[..l.desc_n].copy_from_slice(&l.desc[..l.desc_n]);
                b.desc_n = l.desc_n as u16;
                new = true;
            }
            if kind != Kind::Other && b.kind != kind {
                b.kind = kind;
                new = true;
            }
            if new {
                air.save();
            }
        }
        if self.wish.is_some_and(|w| w.addr == addr) {
            self.wish = None;
        }
        self.say(if keep || kind.driven() { "connected" } else { "not-driven" });
        self.settle(air);
    }

    fn le_event(&mut self, p: &[u8], air: &mut dyn Air) -> Option<()> {
        match *p.first()? {
            // Connected.
            1 => {
                self.calling = None;
                let addr: Addr = take(p, 6)?;
                if p[1] == 0 {
                    self.connected(u16_at(p, 2)?, addr, true, p[5] & 1 == 1, air);
                } else {
                    // 2: we called it off ourselves.
                    if let Some(w) = self.wish.filter(|w| w.le && w.stage == Stage::Connecting && p[1] != 2) {
                        self.fail(w.addr, "no-answer", air);
                    }
                    self.settle(air);
                }
            }
            // Heard.
            2 => {
                let mut at = 2;
                for _ in 0..*p.get(1)? {
                    let (event, random, addr): (u8, bool, Addr) =
                        (*p.get(at)?, p.get(at + 1)? & 1 == 1, take(p, at + 2)?);
                    let n = *p.get(at + 8)? as usize;
                    let data = p.get(at + 9..at + 9 + n)?;
                    let rssi = *p.get(at + 9 + n)? as i8;
                    at += 10 + n;
                    let bond = self.bond_of(&addr, true, random);
                    if let Some(b) = bond {
                        let on = self.links.iter().flatten().any(|l| l.bond == Some(b));
                        // 0 and 1: it takes connections.
                        if !on
                            && event <= 1
                            && !self.bonds[b].is_some_and(|b| b.stale)
                            && self.calling.is_none()
                            && self.wish.is_none()
                        {
                            self.call(addr, random, air);
                        }
                        continue;
                    }
                    if self.look.is_some() {
                        let (name, kind) = Self::advert(data);
                        self.heard(addr, true, random, name, kind, rssi, 0);
                    }
                }
            }
            _ => {}
        }
        Some(())
    }

    // ---- Data coming in ----

    /// A data packet from the adapter.
    pub fn data(&mut self, d: &[u8], air: &mut dyn Air) {
        self.data_inner(d, air);
        self.pump(air);
    }

    fn data_inner(&mut self, d: &[u8], air: &mut dyn Air) -> Option<()> {
        let head = u16_at(d, 0)?;
        let n = u16_at(d, 2)? as usize;
        let part = d.get(4..4 + n)?;
        let i = self.by_handle(head)?;
        let l = self.links[i].as_mut()?;
        if head >> 12 & 3 != 1 {
            // A new message: its length, its channel, its bytes.
            (l.rx_n, l.rx_all) = (0, u16_at(part, 0)? as usize + 4);
        }
        if l.rx_all == 0 || l.rx_all > ROOM || l.rx_n + part.len() > l.rx_all {
            l.rx_all = 0;
            return None;
        }
        l.rx[l.rx_n..l.rx_n + part.len()].copy_from_slice(part);
        l.rx_n += part.len();
        if l.rx_n < l.rx_all {
            return None;
        }
        let (m, all) = (l.rx, l.rx_all);
        l.rx_all = 0;
        let channel = u16_at(&m, 2)?;
        let m = &m[4..all];
        match (l.le, channel) {
            (true, 4) => self.att(i, m, air)?,
            (true, 5) => self.le_signal(i, m, air)?,
            (true, 6) => self.smp(i, m, air)?,
            (false, 1) => self.signal(i, m, air)?,
            (false, _) => {
                let c = *l.channels.iter().find(|c| c.here == channel && c.psm != 0)?;
                match c.psm {
                    SDP if c.asks => self.sdp_serve(i, c.there, m, air)?,
                    AVDTP if !c.second => self.ear_heard(i, m, air)?,
                    RFCOMM => self.frame_in(i, c, m, air)?,
                    AVCTP => self.button(i, c.there, m, air)?,
                    SDP => self.sdp_answer(i, m, air)?,
                    INTERRUPT if l.encrypted && m.first() == Some(&0xA1) => self.report(i, None, &m[1..], air),
                    // The device ends the friendship.
                    CONTROL if m.first() == Some(&0x15) => {
                        let addr = l.addr;
                        self.forget(addr, air);
                        self.say("unplugged");
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(())
    }

    /// A report, with its number in front unless it is given.
    fn report(&mut self, i: usize, number: Option<u8>, d: &[u8], air: &mut dyn Air) {
        let Some(l) = self.links[i].as_mut().filter(|l| l.encrypted && l.bond.is_some() && l.step == Step::Ready)
        else {
            return;
        };
        let (number, d) = match number {
            Some(n) => (n, d),
            None if l.map.numbered => match d.split_first() {
                Some((&n, d)) => (n, d),
                None => return,
            },
            None => (0, d),
        };
        l.held.report(&l.map, number, d, |i| air.input(i));
    }

    // ---- Classic: channels, SDP ----

    /// The next thing a classic link needs: its descriptor, then its two
    /// channels.
    fn classic_next(&mut self, i: usize, air: &mut dyn Air) {
        let Some(l) = self.links[i].as_mut().filter(|l| l.step == Step::Ask) else { return };
        let bond = l.bond.and_then(|b| self.bonds[b].as_ref());
        if bond.is_some_and(|b| b.kind == Kind::Sound) {
            self.sound_next(i, air);
            return;
        }
        if bond.is_some_and(|b| matches!(b.kind, Kind::Phone | Kind::Computer)) {
            self.files_next(i, air);
            return;
        }
        if l.desc_n == 0 {
            if let Some(b) = bond.filter(|b| b.desc_n > 0) {
                l.desc_n = b.desc_n as usize;
                l.desc = b.desc;
            }
        }
        let open = |l: &Link, psm| l.channels.iter().any(|c| c.psm == psm && c.theirs && c.ours);
        let there = |l: &Link, psm| l.channels.iter().any(|c| c.psm == psm && !c.asks);
        if l.desc_n == 0 {
            if !there(l, SDP) {
                self.open(i, SDP, air);
            }
        } else if !there(l, CONTROL) {
            self.open(i, CONTROL, air);
        } else if open(l, CONTROL) && !there(l, INTERRUPT) {
            self.open(i, INTERRUPT, air);
        } else if open(l, CONTROL) && open(l, INTERRUPT) {
            self.ready(i, air);
        }
    }

    fn next_id(&mut self) -> u8 {
        self.id = self.id % 254 + 1;
        self.id
    }

    fn signal_out(&mut self, i: usize, code: u8, id: u8, words: &[u16], air: &mut dyn Air) {
        let m = Out::new().put(&[code, id]).u16(2 * words.len() as u16);
        let m = words.iter().fold(m, |m, &w| m.u16(w));
        let channel = if self.links[i].as_ref().is_some_and(|l| l.le) { 5 } else { 1 };
        self.send(i, channel, m.all(), air);
    }

    fn open(&mut self, i: usize, psm: u16, air: &mut dyn Air) {
        let Some(l) = self.links[i].as_mut() else { return };
        let Some(k) = l.channels.iter().position(|c| c.psm == 0) else { return };
        let here = 0x40 + k as u16;
        let second = l.channels.iter().any(|c| c.psm == psm && psm == AVDTP);
        l.channels[k] = Channel { psm, here, second, mtu: 672, ..Channel::default() };
        let id = self.next_id();
        self.signal_out(i, 2, id, &[psm, here], air);
    }

    /// Our settings: none, the usual ones will do.
    fn configure(&mut self, i: usize, there: u16, air: &mut dyn Air) {
        let id = self.next_id();
        self.signal_out(i, 4, id, &[there, 0], air);
    }

    fn signal(&mut self, i: usize, mut m: &[u8], air: &mut dyn Air) -> Option<()> {
        // Several commands may share a packet.
        while m.len() >= 4 {
            let (code, id, n) = (m[0], m[1], u16_at(m, 2)? as usize);
            let p = m.get(4..4 + n)?;
            self.signal_one(i, code, id, p, air);
            m = &m[4 + n..];
        }
        Some(())
    }

    fn signal_one(&mut self, i: usize, code: u8, id: u8, p: &[u8], air: &mut dyn Air) -> Option<()> {
        let l = self.links[i].as_mut()?;
        match code {
            // They open a channel: only a paired keyboard or mouse, only
            // when encrypted, only the two channels of its reports.
            2 => {
                let (psm, there) = (u16_at(p, 0)?, u16_at(p, 2)?);
                let allowed = l.encrypted && l.bond.is_some();
                let ears = l.bond.is_some_and(|b| self.bonds[b].is_some_and(|b| b.kind == Kind::Sound));
                let free = l.channels.iter().position(|c| c.psm == 0);
                let (here, result) = match (psm, allowed, free) {
                    (CONTROL | INTERRUPT, true, Some(k)) => {
                        // Theirs wins over one we were just opening.
                        for c in l.channels.iter_mut().filter(|c| c.psm == psm) {
                            *c = Channel::default();
                        }
                        l.channels[k] = Channel { psm, here: 0x40 + k as u16, there, ..Channel::default() };
                        (0x40 + k as u16, 0)
                    }
                    // Who we are may be asked before the keys are there.
                    (SDP, _, Some(k)) => {
                        let mtu = 672;
                        l.channels[k] =
                            Channel { psm, here: 0x40 + k as u16, there, mtu, asks: true, ..Channel::default() };
                        (0x40 + k as u16, 0)
                    }
                    // Headphones: their words, the sound, the buttons.
                    (AVDTP | AVCTP, true, Some(k)) if ears => {
                        let have = l.channels.iter().filter(|c| c.psm == psm).count();
                        if have > (psm == AVDTP) as usize {
                            (0, 4)
                        } else {
                            let second = have == 1;
                            let here = 0x40 + k as u16;
                            l.channels[k] = Channel { psm, here, there, second, mtu: 672, ..Channel::default() };
                            (here, 0)
                        }
                    }
                    // Files.
                    (RFCOMM, true, Some(k)) if !l.channels.iter().any(|c| c.psm == RFCOMM && c.asks) => {
                        let here = 0x40 + k as u16;
                        l.channels[k] = Channel { psm, here, there, mtu: 672, asks: true, ..Channel::default() };
                        (here, 0)
                    }
                    (CONTROL | INTERRUPT, true, None) => (0, 4),
                    (CONTROL | INTERRUPT, ..) => (0, 3),
                    _ => (0, 2),
                };
                self.signal_out(i, 3, id, &[here, there, result, 0], air);
                if result == 0 {
                    self.configure(i, there, air);
                }
            }
            3 => {
                let (there, here, result) = (u16_at(p, 0)?, u16_at(p, 2)?, u16_at(p, 4)?);
                let c = l.channels.iter_mut().find(|c| c.here == here && c.psm != 0)?;
                match result {
                    0 => {
                        c.there = there;
                        self.configure(i, there, air);
                    }
                    // Wait.
                    1 => {}
                    _ => {
                        let psm = c.psm;
                        *c = Channel::default();
                        if psm == SDP {
                            self.no_descriptor(i, air);
                        } else if psm != AVCTP {
                            // (Without buttons there is still sound.)
                            self.say("not-driven");
                            self.hang_up(i, 0x13, air);
                        }
                    }
                }
            }
            // Their settings: all right as they are.
            4 => {
                let (here, flags) = (u16_at(p, 0)?, u16_at(p, 2)?);
                let c = l.channels.iter_mut().find(|c| c.here == here && c.psm != 0)?;
                let there = c.there;
                // The one that matters: how long a message may be.
                let mut o = p.get(4..)?;
                while let [kind, n, rest @ ..] = o {
                    if kind & 0x7F == 1 && *n == 2 {
                        c.mtu = u16_at(rest, 0)?.max(48);
                    }
                    o = rest.get(*n as usize..).unwrap_or(&[]);
                }
                if flags & 1 == 0 {
                    c.theirs = true;
                }
                self.signal_out(i, 5, id, &[there, flags & 1, 0], air);
                self.opened(i, here, air);
            }
            5 => {
                let (here, result) = (u16_at(p, 0)?, u16_at(p, 4)?);
                let c = l.channels.iter_mut().find(|c| c.here == here && c.psm != 0)?;
                if result == 0 {
                    c.ours = true;
                    self.opened(i, here, air);
                }
            }
            6 => {
                let (here, there) = (u16_at(p, 0)?, u16_at(p, 2)?);
                let known = l.channels.iter_mut().find(|c| c.here == here && c.psm != 0);
                let psm = known.map(|c| core::mem::take(c).psm);
                self.signal_out(i, 7, id, &[here, there], air);
                match psm {
                    Some(INTERRUPT) => self.hang_up(i, 0x13, air),
                    // The stream is over: they open a new one, or we do.
                    Some(AVDTP) if self.sound.as_ref().is_some_and(|s| s.link == i) => {
                        self.sound_gone(air);
                        self.sound_next(i, air);
                    }
                    _ => {}
                }
            }
            7 => {
                let here = u16_at(p, 2)?;
                *l.channels.iter_mut().find(|c| c.here == here)? = Channel::default();
                self.classic_next(i, air);
            }
            8 => self.signal_out(i, 9, id, &[], air),
            // What we can do: nothing special.
            10 => {
                let kind = u16_at(p, 0)?;
                if kind == 2 {
                    self.signal_out(i, 11, id, &[kind, 0, 0, 0], air);
                } else {
                    self.signal_out(i, 11, id, &[kind, 1], air);
                }
            }
            _ => {}
        }
        Some(())
    }

    fn opened(&mut self, i: usize, here: u16, air: &mut dyn Air) {
        let Some(c) = self.links[i].as_ref().and_then(|l| l.channels.iter().find(|c| c.here == here)) else { return };
        if !(c.theirs && c.ours) {
            return;
        }
        if c.asks || c.psm == AVCTP {
            return;
        }
        if c.psm == AVDTP {
            self.sound_next(i, air);
            return;
        }
        if c.psm == RFCOMM || c.psm == SDP && self.links[i].as_ref().is_some_and(|l| l.step == Step::Ready) {
            self.files_next(i, air);
            return;
        }
        if c.psm == SDP {
            self.sdp_ask(i, &[0], air);
        } else {
            self.classic_next(i, air);
        }
    }

    /// Asks for the HID service's descriptor list; `more` says where to go
    /// on.
    fn sdp_ask(&mut self, i: usize, more: &[u8], air: &mut dyn Air) {
        let Some(there) =
            self.links[i].as_ref().and_then(|l| l.channels.iter().find(|c| c.psm == SDP && !c.asks)).map(|c| c.there)
        else {
            return;
        };
        // The service 0x1124, at most 0x0280 bytes, the attribute 0x0206.
        let p = [0x35, 3, 0x19, 0x11, 0x24, 0x02, 0x80, 0x35, 3, 0x09, 0x02, 0x06];
        let n = (p.len() + more.len()) as u16;
        let m = Out::new().put(&[6, 0, 1]).put(&n.to_be_bytes()).put(&p).put(more);
        self.send(i, there, m.all(), air);
    }

    fn sdp_answer(&mut self, i: usize, m: &[u8], air: &mut dyn Air) -> Option<()> {
        if self.files_found(i, m, air) {
            return Some(());
        }
        let l = self.links[i].as_mut()?;
        if l.step != Step::Ask || l.desc_n > 0 {
            return None;
        }
        if m.first() != Some(&7) {
            self.no_descriptor(i, air);
            return None;
        }
        let n = u16::from_be_bytes([*m.get(5)?, *m.get(6)?]) as usize;
        let part = m.get(7..7 + n)?;
        // The parts are put together in `desc`, then the descriptor is cut
        // out of them.
        let at = l.from as usize;
        let n = n.min(DESCRIPTOR - at);
        l.desc[at..at + n].copy_from_slice(&part[..n]);
        l.from += n as u16;
        let more = m.get(7 + part.len()..)?;
        let k = *more.first()? as usize;
        if k > 0 && k <= 16 && (l.from as usize) < DESCRIPTOR {
            let mut next = [0; 17];
            next[..=k].copy_from_slice(more.get(..=k)?);
            l.more = next;
            self.sdp_ask(i, &next[..=k], air);
            return Some(());
        }
        let all = l.from as usize;
        match find_descriptor(&l.desc[..all]) {
            Some((at, n)) => {
                l.desc.copy_within(at..at + n, 0);
                l.desc_n = n;
                self.close_sdp(i, air);
            }
            None => self.no_descriptor(i, air),
        }
        Some(())
    }

    fn close_sdp(&mut self, i: usize, air: &mut dyn Air) {
        let Some(c) = self.links[i].as_ref().and_then(|l| l.channels.iter().find(|c| c.psm == SDP && !c.asks)).copied()
        else {
            self.classic_next(i, air);
            return;
        };
        let id = self.next_id();
        self.signal_out(i, 6, id, &[c.there, c.here], air);
    }

    /// It does not say what its reports look like: the boot layouts are
    /// tried, if it is a keyboard or a mouse at all.
    fn no_descriptor(&mut self, i: usize, air: &mut dyn Air) {
        let Some(l) = self.links[i].as_mut() else { return };
        let addr = l.addr;
        let boot = crate::hid::BOOT;
        l.desc[..boot.len()].copy_from_slice(boot);
        l.desc_n = boot.len();
        if self.kind_of(&addr).driven()
            || self.bond_of(&addr, false, false).is_some_and(|b| self.bonds[b].is_some_and(|b| b.kind.driven()))
        {
            self.close_sdp(i, air);
        } else {
            self.say("not-driven");
            self.wish = self.wish.filter(|w| w.addr != addr);
            self.hang_up(i, 0x13, air);
        }
    }

    // ---- Low Energy: pairing ----

    fn smp_start(&mut self, i: usize, air: &mut dyn Air) {
        self.step(i, Step::Pair);
        // A screen and yes or no; bonding, protection, Secure Connections;
        // keys of 16 bytes; they give theirs, we give none.
        let request = [1, 1, 0, 0x0D, 16, 0, 3];
        if let Some(l) = self.links[i].as_mut() {
            l.smp = Smp { request, ..SMP };
        }
        self.send(i, 6, &request, air);
    }

    fn smp_fail(&mut self, i: usize, why: u8, air: &mut dyn Air) {
        self.send(i, 6, &[5, why], air);
        if let Some(l) = &self.links[i] {
            let addr = l.addr;
            self.fail(addr, "refused", air);
        }
    }

    fn smp(&mut self, i: usize, m: &[u8], air: &mut dyn Air) -> Option<()> {
        let us = full(&self.addr, false);
        let l = self.links[i].as_mut()?;
        let them = full(&l.addr, l.random);
        let addr = l.addr;
        let s = &mut l.smp;
        // Only while we pair (0x0B, a wish for security, is not needed: a
        // paired device is encrypted already).
        if !matches!(l.step, Step::Pair | Step::Keys) {
            return None;
        }
        let late = l.step == Step::Keys || s.starting;
        match (*m.first()?, l.step) {
            (2, Step::Pair) if s.response[0] == 0 => {
                s.response = take(m, 0)?;
                let [_, io, _, auth, size, _, keys] = s.response;
                if size < 7 || size > 16 {
                    self.smp_fail(i, 6, air);
                    return None;
                }
                s.secure = auth & 8 != 0;
                s.wait = keys & if s.secure { 2 } else { 3 };
                // 2 only keys, 4 keys and a screen, 1 a screen and yes.
                s.passkey = io == 2 || io == 4 && !s.secure;
                s.compare = s.secure && matches!(io, 1 | 4);
                if s.passkey {
                    let n = self.number(air);
                    self.links[i].as_mut()?.smp.number = n;
                    self.stage(&addr, Stage::Type(n));
                }
                let s = &mut self.links[i].as_mut()?.smp;
                if s.secure {
                    loop {
                        air.random(&mut s.secret);
                        if p256::good_secret(&s.secret) {
                            break;
                        }
                    }
                    s.ours = p256::public(&s.secret)?;
                    let (x, y) = (turned(s.ours.0), turned(s.ours.1));
                    self.send(i, 6, Out::new().put(&[12]).put(&x).put(&y).all(), air);
                } else {
                    air.random(&mut s.na);
                    let c = turned(s.legacy(&s.na, &us, &them));
                    self.send(i, 6, Out::new().put(&[3]).put(&c).all(), air);
                }
            }
            (12, Step::Pair) if s.secure && s.theirs.0 == [0; 32] => {
                s.theirs = (turned(take(m, 1)?), turned(take(m, 33)?));
                // Our own key sent back would let somebody guess it.
                let dh = p256::shared(&s.secret, &s.theirs.0, &s.theirs.1).filter(|_| s.theirs.0 != s.ours.0);
                let Some(dh) = dh else {
                    self.smp_fail(i, 0xB, air);
                    return None;
                };
                s.dh = dh;
                air.random(&mut s.na);
                if s.passkey {
                    self.smp_round(i, air);
                }
            }
            (3, Step::Pair) => {
                s.confirm = turned(take(m, 1)?);
                let na = turned(s.na);
                self.send(i, 6, Out::new().put(&[4]).put(&na).all(), air);
            }
            (4, Step::Pair) => {
                s.nb = turned(take(m, 1)?);
                let expected = match (s.secure, s.passkey) {
                    (false, _) => s.legacy(&s.nb, &us, &them),
                    (true, true) => aes::f4(&s.theirs.0, &s.ours.0, &s.nb, s.bit()),
                    (true, false) => aes::f4(&s.theirs.0, &s.ours.0, &s.nb, 0),
                };
                if expected != s.confirm {
                    self.smp_fail(i, 4, air);
                    return None;
                }
                if !s.secure {
                    // The short key, only until it gives us the long one.
                    let stk = aes::s1(&s.tk(), &s.nb, &s.na);
                    s.said_yes = s.passkey;
                    self.start_encryption(i, stk, air);
                } else if s.passkey && s.round < 19 {
                    s.round += 1;
                    air.random(&mut s.na);
                    self.smp_round(i, air);
                } else if s.compare {
                    let n = aes::g2(&s.ours.0, &s.theirs.0, &s.na, &s.nb);
                    self.stage(&addr, Stage::Same(n));
                } else {
                    self.smp_check(i, air);
                }
            }
            (13, Step::Pair) => {
                let check = turned(take(m, 1)?);
                if s.mac == [0; 16] {
                    s.check = Some(check);
                    return None;
                }
                self.smp_finish(i, check, air);
            }
            (5, _) => self.fail(addr, "refused", air),
            // The keys, sent once the link is encrypted. Data and events
            // come by two USB pipes, so these may overtake the event that
            // says so; they are kept, and used when it comes.
            (6, _) if late && !s.secure => s.ltk = take(m, 1)?,
            (7, _) if late && !s.secure => {
                s.number = u16_at(m, 1)? as u32;
                s.nb = [0; 16];
                s.nb[..8].copy_from_slice(m.get(3..11)?);
                s.wait &= !1;
                self.keys_come(i, air);
            }
            (8, _) if late => s.confirm = take(m, 1)?,
            (9, _) if late => {
                s.secret = [0; 32];
                s.secret[..7].copy_from_slice(m.get(1..8)?);
                s.secret[7] = 1;
                s.wait &= !2;
                self.keys_come(i, air);
            }
            _ => {}
        }
        Some(())
    }

    /// One of the twenty rounds, a binary digit of the number each.
    fn smp_round(&mut self, i: usize, air: &mut dyn Air) {
        let Some(l) = &self.links[i] else { return };
        let s = &l.smp;
        let c = turned(aes::f4(&s.ours.0, &s.theirs.0, &s.na, s.bit()));
        self.send(i, 6, Out::new().put(&[3]).put(&c).all(), air);
    }

    /// Secure Connections: the keys are worked out and our check sent.
    fn smp_check(&mut self, i: usize, air: &mut dyn Air) {
        let us = full(&self.addr, false);
        let Some(l) = self.links[i].as_mut() else { return };
        let them = full(&l.addr, l.random);
        let s = &mut l.smp;
        let (mac, ltk) = aes::f5(&s.dh, &s.na, &s.nb, &us, &them);
        (s.mac, s.ltk) = (mac, ltk);
        let io = [s.request[3], s.request[2], s.request[1]];
        let e = turned(aes::f6(&mac, &s.na, &s.nb, &s.tk(), &io, &us, &them));
        let check = s.check.take();
        self.send(i, 6, Out::new().put(&[13]).put(&e).all(), air);
        if let Some(c) = check {
            self.smp_finish(i, c, air);
        }
    }

    fn smp_finish(&mut self, i: usize, check: Block, air: &mut dyn Air) {
        let us = full(&self.addr, false);
        let Some(l) = self.links[i].as_mut() else { return };
        let them = full(&l.addr, l.random);
        let s = &mut l.smp;
        let io = [s.response[3], s.response[2], s.response[1]];
        if aes::f6(&s.mac, &s.nb, &s.na, &s.tk(), &io, &them, &us) != check {
            self.smp_fail(i, 0xB, air);
            return;
        }
        s.said_yes = s.passkey || s.compare;
        let ltk = s.ltk;
        // As it is kept and handed over: the lowest byte first; no numbers
        // beside it, no identity yet.
        (s.ltk, s.nb, s.number, s.confirm, s.secret) = (turned(ltk), [0; 16], 0, [0; 16], [0; 32]);
        self.start_encryption(i, ltk, air);
    }

    fn start_encryption(&mut self, i: usize, key: Block, air: &mut dyn Air) {
        let Some(l) = self.links[i].as_mut() else { return };
        if !l.smp.secure {
            (l.smp.confirm, l.smp.secret, l.smp.nb, l.smp.number) = ([0; 16], [0; 32], [0; 16], 0);
        }
        l.smp.starting = true;
        let p = Out::new().u16(l.handle).put(&[0; 10]).put(&turned(key));
        self.command(air, LE_ENCRYPT, p.all());
    }

    fn keys_come(&mut self, i: usize, air: &mut dyn Air) {
        if self.links[i].as_ref().is_some_and(|l| l.step == Step::Keys && l.smp.wait == 0) {
            self.paired(i, air);
        }
    }

    fn paired(&mut self, i: usize, air: &mut dyn Air) {
        self.keep_bond(i, air);
        let Some(l) = &self.links[i] else { return };
        let addr = l.addr;
        if l.bond.is_none() {
            return;
        }
        self.stage(&addr, Stage::Reading);
        self.step(i, Step::Ask);
        self.gatt_next(i, air);
    }

    /// A device asks for a calmer or a quicker rhythm.
    fn le_signal(&mut self, i: usize, m: &[u8], air: &mut dyn Air) -> Option<()> {
        if *m.first()? != 0x12 {
            return None;
        }
        let id = *m.get(1)?;
        let (min, max, latency, timeout) = (u16_at(m, 4)?, u16_at(m, 6)?, u16_at(m, 8)?, u16_at(m, 10)?);
        let good = (6..=3200).contains(&min)
            && (min..=3200).contains(&max)
            && latency < 500
            && (10..=3200).contains(&timeout)
            && timeout as u32 * 4 > (1 + latency as u32) * max as u32;
        self.signal_out(i, 0x13, id, &[!good as u16], air);
        if good {
            let h = self.links[i].as_ref()?.handle;
            let p = Out::new().u16(h).u16(min).u16(max).u16(latency).u16(timeout).u16(0).u16(0);
            self.command(air, LE_UPDATE, p.all());
        }
        Some(())
    }

    // ---- Low Energy: GATT ----

    fn att_ask(&mut self, i: usize, m: &[u8], air: &mut dyn Air) {
        if let Some(l) = self.links[i].as_mut() {
            l.asked = m[0];
        }
        self.send(i, 4, m, air);
    }

    /// The next question about the device, by where the reading is.
    fn gatt_next(&mut self, i: usize, air: &mut dyn Air) {
        loop {
            let Some(l) = self.links[i].as_mut().filter(|l| l.step == Step::Ask) else { return };
            let ask = |op: u8, from: u16, to: u16| Out::new().put(&[op]).u16(from).u16(to);
            let m = match l.gatt {
                Gatt::Mtu => Out::new().put(&[2]).u16(247),
                Gatt::Services => ask(0x10, l.from.max(1), 0xFFFF).u16(0x2800),
                Gatt::Characteristics | Gatt::Descriptors => {
                    // The HID services in turn, then the battery's.
                    let range = if l.at_hid < l.hid_n { Some(l.hid[l.at_hid]) } else { None };
                    let range = range.or((l.at_hid == l.hid_n && l.power.0 != 0).then_some(l.power));
                    let Some((first, last)) = range else {
                        if l.hid_n == 0 || l.map_at == 0 {
                            self.not_driven(i, air);
                            return;
                        }
                        l.gatt = Gatt::References(0);
                        continue;
                    };
                    let from = l.from.max(first);
                    if from > last || from == 0 {
                        l.from = 0;
                        if l.gatt == Gatt::Characteristics {
                            l.gatt = Gatt::Descriptors;
                        } else {
                            l.gatt = Gatt::Characteristics;
                            l.at_hid += 1;
                        }
                        continue;
                    }
                    if l.gatt == Gatt::Characteristics {
                        ask(8, from, last).u16(0x2803)
                    } else {
                        ask(4, from, last)
                    }
                }
                Gatt::References(k) => match l.reports[..l.reports_n].get(k as usize) {
                    Some(r) if r.reference != 0 => Out::new().put(&[0x0A]).u16(r.reference),
                    Some(r) => {
                        // A single report without a number.
                        let input = r.switch != 0;
                        l.reports[k as usize].input = input;
                        l.gatt = Gatt::References(k + 1);
                        continue;
                    }
                    None => {
                        l.gatt = Gatt::Map;
                        continue;
                    }
                },
                Gatt::Map if l.desc_n == 0 => Out::new().put(&[0x0A]).u16(l.map_at),
                Gatt::Map => Out::new().put(&[0x0C]).u16(l.map_at).u16(l.desc_n as u16),
                Gatt::Listen(k) => match l.reports[..l.reports_n].get(k as usize) {
                    Some(r) if r.input && r.switch != 0 => Out::new().put(&[0x12]).u16(r.switch).u16(1),
                    Some(_) => {
                        l.gatt = Gatt::Listen(k + 1);
                        continue;
                    }
                    None => {
                        l.gatt = Gatt::Battery;
                        continue;
                    }
                },
                Gatt::Battery if l.battery != 0 => Out::new().put(&[0x0A]).u16(l.battery),
                Gatt::BatteryListen if l.battery_switch != 0 => Out::new().put(&[0x12]).u16(l.battery_switch).u16(1),
                Gatt::Battery | Gatt::BatteryListen | Gatt::Done => {
                    l.gatt = Gatt::Done;
                    self.ready(i, air);
                    return;
                }
            };
            self.att_ask(i, m.all(), air);
            return;
        }
    }

    fn not_driven(&mut self, i: usize, air: &mut dyn Air) {
        let Some(l) = &self.links[i] else { return };
        let (addr, bond) = (l.addr, l.bond);
        self.wish = self.wish.filter(|w| w.addr != addr);
        // Nothing to use: it is not kept either.
        if let Some(b) = bond.and_then(|b| self.bonds[b]) {
            self.forget(b.addr, air);
        } else {
            self.hang_up(i, 0x13, air);
        }
        self.say("not-driven");
    }

    fn att(&mut self, i: usize, m: &[u8], air: &mut dyn Air) -> Option<()> {
        let op = *m.first()?;
        let l = self.links[i].as_mut()?;
        // Told without being asked: a report, or the battery.
        if op == 0x1B || op == 0x1D {
            let at = u16_at(m, 1)?;
            let d = &m[3..];
            if op == 0x1D {
                self.send(i, 4, &[0x1E], air);
            }
            let l = self.links[i].as_mut()?;
            if at == l.battery && at != 0 {
                self.battery(i, *d.first()?);
            } else if let Some(r) = l.reports[..l.reports_n].iter().find(|r| r.value == at) {
                let n = r.number;
                self.report(i, Some(n), d, air);
            }
            return Some(());
        }
        // Asked by them: we have nothing to read here.
        if op & 1 == 0 {
            if op == 2 {
                self.send(i, 4, &[3, 247, 0], air);
            } else if op & 0x40 == 0 && op != 0x1E {
                self.send(i, 4, &[1, op, *m.get(1).unwrap_or(&0), *m.get(2).unwrap_or(&0), 0x0A], air);
            }
            return None;
        }
        if l.asked == 0 || !(op == l.asked + 1 || op == 1) {
            return None;
        }
        l.asked = 0;
        // An error: the end of a list, or something it does not have.
        let ok = op != 1;
        let more = |l: &mut Link, last: u16| l.from = last.checked_add(1).unwrap_or(0);
        match l.gatt {
            Gatt::Mtu => (l.gatt, l.from) = (Gatt::Services, 1),
            Gatt::Services => {
                let mut last = 0;
                if ok {
                    for r in m.get(2..)?.chunks_exact((*m.get(1)? as usize).max(6)) {
                        let (a, b) = (u16_at(r, 0)?, u16_at(r, 2)?);
                        last = b;
                        if r.len() == 6 {
                            match u16_at(r, 4)? {
                                0x1812 if l.hid_n < l.hid.len() => {
                                    l.hid[l.hid_n] = (a, b);
                                    l.hid_n += 1;
                                }
                                0x180F => l.power = (a, b),
                                _ => {}
                            }
                        }
                    }
                }
                if ok && last != 0xFFFF && last >= l.from {
                    l.from = last + 1;
                } else {
                    (l.gatt, l.from) = (Gatt::Characteristics, 0);
                }
            }
            Gatt::Characteristics => {
                let mut last = 0;
                if ok {
                    for r in m.get(2..)?.chunks_exact((*m.get(1)? as usize).max(7)) {
                        last = u16_at(r, 0)?;
                        let (value, uuid) = (u16_at(r, 3)?, u16_at(r, 5)?);
                        match uuid {
                            _ if r.len() != 7 => {}
                            0x2A4D if l.reports_n < REPORTS => {
                                l.reports[l.reports_n] = Report { value, ..Report::default() };
                                l.reports_n += 1;
                            }
                            0x2A4B if l.map_at == 0 => l.map_at = value,
                            0x2A19 => l.battery = value,
                            _ => {}
                        }
                    }
                }
                if ok && last >= l.from {
                    more(l, last);
                } else {
                    l.from = 0xFFFF;
                }
                if l.from == 0xFFFF || l.from == 0 {
                    (l.gatt, l.from) = (Gatt::Descriptors, 0);
                }
            }
            Gatt::Descriptors => {
                let mut last = 0;
                if ok && m.get(1) == Some(&1) {
                    for r in m[2..].chunks_exact(4) {
                        let (at, uuid) = (u16_at(r, 0)?, u16_at(r, 2)?);
                        last = at;
                        // It belongs to the last value before it.
                        let owner =
                            l.reports[..l.reports_n].iter_mut().filter(|r| r.value < at).max_by_key(|r| r.value);
                        let near = owner.as_ref().map_or(0, |r| r.value);
                        match uuid {
                            0x2902 if l.battery != 0 && l.battery < at && l.battery > near => l.battery_switch = at,
                            0x2902 => {
                                if let Some(r) = owner.filter(|r| r.switch == 0) {
                                    r.switch = at;
                                }
                            }
                            0x2908 => {
                                if let Some(r) = owner {
                                    r.reference = at;
                                }
                            }
                            _ => {}
                        }
                    }
                } else if ok {
                    // Long ones: none we know.
                    last = m.get(2..)?.chunks_exact(18).last().and_then(|r| u16_at(r, 0))?;
                }
                if ok && last >= l.from && last != 0xFFFF {
                    l.from = last + 1;
                } else {
                    (l.gatt, l.from) = (Gatt::Characteristics, 0);
                    l.at_hid += 1;
                }
            }
            Gatt::References(k) => {
                if let Some(r) = l.reports.get_mut(k as usize).filter(|_| ok) {
                    (r.number, r.input) = (*m.get(1)?, *m.get(2)? == 1);
                }
                l.gatt = Gatt::References(k + 1);
            }
            Gatt::Map => {
                let part = if ok { &m[1..] } else { &[] };
                let n = part.len().min(DESCRIPTOR - l.desc_n);
                l.desc[l.desc_n..l.desc_n + n].copy_from_slice(&part[..n]);
                l.desc_n += n;
                // A short answer is the last one.
                if n < 22 || l.desc_n == DESCRIPTOR {
                    if l.desc_n == 0 {
                        self.not_driven(i, air);
                        return None;
                    }
                    l.gatt = Gatt::Listen(0);
                }
            }
            Gatt::Listen(k) => l.gatt = Gatt::Listen(k + 1),
            Gatt::Battery => {
                l.gatt = Gatt::BatteryListen;
                if ok {
                    self.battery(i, *m.get(1)?);
                }
            }
            Gatt::BatteryListen | Gatt::Done => l.gatt = Gatt::Done,
        }
        self.gatt_next(i, air);
        Some(())
    }

    fn battery(&mut self, i: usize, percent: u8) {
        let bond = self.links[i].as_ref().and_then(|l| l.bond);
        if let Some(b) = bond.and_then(|b| self.bonds[b].as_mut()) {
            b.battery = percent.min(100);
            self.news += 1;
        }
    }
}

impl Smp {
    /// The temporary key, or r in the last check: the number typed.
    fn tk(&self) -> Block {
        let mut k = [0; 16];
        if self.passkey {
            k[12..].copy_from_slice(&self.number.to_be_bytes());
        }
        k
    }

    /// This round's binary digit of the number.
    fn bit(&self) -> u8 {
        0x80 | (self.number >> self.round & 1) as u8
    }

    fn legacy(&self, r: &Block, us: &[u8; 7], them: &[u8; 7]) -> Block {
        let six = |a: &[u8; 7]| -> [u8; 6] { core::array::from_fn(|i| a[i + 1]) };
        let (preq, pres) = (turned(self.request), turned(self.response));
        aes::c1(&self.tk(), r, &pres, &preq, us[0], &six(us), them[0], &six(them))
    }
}

impl Bond {
    fn read(line: &str) -> Option<Bond> {
        fn hex(t: &str, out: &mut [u8]) -> Option<usize> {
            let n = t.len() / 2;
            if t.len() % 2 != 0 || n > out.len() || !t.is_ascii() {
                return None;
            }
            for (k, b) in out[..n].iter_mut().enumerate() {
                *b = u8::from_str_radix(&t[2 * k..2 * k + 2], 16).ok()?;
            }
            Some(n)
        }
        let mut w = line.trim_end().splitn(10, ' ');
        let addr = read_addr(w.next()?)?;
        let way = w.next()?;
        let kind = Kind::from_word(w.next()?);
        let checked = w.next()? == "checked";
        let (mut key, mut rand, mut ediv, mut irk) = ([0; 16], [0; 8], [0; 2], [0; 16]);
        for part in [&mut key[..], &mut rand, &mut ediv, &mut irk] {
            let whole = part.len();
            if hex(w.next()?, part)? != whole {
                return None;
            }
        }
        let mut desc = [0; DESCRIPTOR];
        let desc_n = match w.next()? {
            "-" => 0,
            t => hex(t, &mut desc)? as u16,
        };
        Some(Bond {
            addr,
            le: way.starts_with("le"),
            random: way == "le-random",
            name: Name::new(w.next().unwrap_or("").as_bytes()),
            kind,
            key,
            rand,
            ediv: u16::from_le_bytes(ediv),
            irk,
            checked,
            stale: false,
            battery: 255,
            desc,
            desc_n,
        })
    }
}

/// Where the report descriptor is in an SDP answer: the text after the
/// number 0x22, however deep the lists go. (place, length)
fn find_descriptor(d: &[u8]) -> Option<(usize, usize)> {
    let (mut i, mut report) = (0, false);
    while i < d.len() {
        let head = d[i];
        let (kind, size) = (head >> 3, head & 7);
        let (n, body) = match size {
            0 if kind == 0 => (0, i + 1),
            0..=4 => (1 << size, i + 1),
            5 => (*d.get(i + 1)? as usize, i + 2),
            6 => (u16::from_be_bytes([*d.get(i + 1)?, *d.get(i + 2)?]) as usize, i + 3),
            _ => return None,
        };
        match kind {
            // Lists are walked into.
            6 | 7 => i = body,
            4 if report => return (body + n <= d.len() && n > 0).then_some((body, n)),
            _ => {
                report = kind == 1 && n == 1 && d.get(body) == Some(&0x22);
                i = body + n;
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Wire {
        commands: Vec<Vec<u8>>,
        data: Vec<Vec<u8>>,
        inputs: usize,
        x: u32,
    }

    impl Wire {
        fn next(&mut self) -> u8 {
            self.x = self.x.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (self.x >> 16) as u8
        }
    }

    impl Air for Wire {
        fn command(&mut self, p: &[u8]) {
            self.commands.push(p.to_vec());
        }
        fn data(&mut self, p: &[u8]) {
            self.data.push(p.to_vec());
        }
        fn random(&mut self, out: &mut [u8]) {
            out.iter_mut().for_each(|b| *b = self.next());
        }
        fn input(&mut self, _: Input) {
            self.inputs += 1;
        }
        fn save(&mut self) {}
    }

    const KNOWN: Addr = [1, 2, 3, 4, 5, 6];
    const PAIRED: &str = "06:05:04:03:02:01 classic keyboard checked 000102030405060708090a0b0c0d0e0f 0000000000000000 0000 00000000000000000000000000000000 05010906a1 My old keyboard\n";

    /// A host with one paired keyboard, started.
    fn started() -> (Host, Wire) {
        let (mut h, mut w) = (Host::new(), Wire::default());
        h.remember(PAIRED);
        h.start(&mut w);
        for _ in 0..40 {
            let Some(c) = w.commands.last().cloned() else { break };
            let mut e = vec![0x0E, 0, 1, c[0], c[1], 0];
            // Classic and Low Energy, packets of 64 bytes, eight of them.
            e.extend(match u16::from_le_bytes([c[0], c[1]]) {
                FEATURES => vec![0, 0, 0, 0, 0x40, 0, 0, 0],
                BUFFERS => vec![64, 0, 0, 8, 0, 0, 0],
                _ => vec![],
            });
            e[1] = e.len() as u8 - 2;
            if h.phase == Phase::Ready {
                break;
            }
            h.event(&e, &mut w);
        }
        assert_eq!(h.phase, Phase::Ready);
        (h, w)
    }

    fn sent(w: &Wire, op: u16) -> bool {
        w.commands.iter().any(|c| c[..2] == op.to_le_bytes())
    }

    #[test]
    fn the_file_comes_back_the_same() {
        let (h, _) = started();
        let mut t = String::new();
        h.keep(&mut t).unwrap();
        assert_eq!(t, PAIRED);
        let mut h = Host::new();
        h.remember("nonsense\n06:05:04:03:02 le\n\u{10D}\u{10D} le mouse plain \u{10D} 0 0 0 - x\n");
        let mut t = String::new();
        h.keep(&mut t).unwrap();
        assert_eq!(t, "");
    }

    /// A stranger calls and wants to pair by itself; then a keyboard with a
    /// known address wants to type before the link is encrypted (the hole
    /// CVE-2023-45866 was).
    #[test]
    fn strangers_stay_out() {
        let (mut h, mut w) = started();
        let ok = |w: &Wire| {
            let c = w.commands.last().unwrap();
            [0x0E, 4, 1, c[0], c[1], 0]
        };
        h.event(&[4, 10, 9, 9, 9, 9, 9, 9, 0x40, 5, 0, 1], &mut w);
        assert!(sent(&w, REJECT) && !sent(&w, ACCEPT));
        h.event(&ok(&w), &mut w);
        h.event(&[0x31, 6, 9, 9, 9, 9, 9, 9], &mut w);
        assert!(sent(&w, NO_IO) && !sent(&w, IO_REPLY));
        h.event(&ok(&w), &mut w);
        h.event(&[4, 10, 1, 2, 3, 4, 5, 6, 0x40, 5, 0, 1], &mut w);
        assert!(sent(&w, ACCEPT));
        h.event(&ok(&w), &mut w);
        h.event(&[3, 11, 0, 7, 0, 1, 2, 3, 4, 5, 6, 1, 0], &mut w);
        assert!(h.links[0].as_ref().is_some_and(|l| l.addr == KNOWN && l.bond == Some(0)));
        // The interrupt channel asked for: refused, security (3).
        h.data(&[7, 0x20, 12, 0, 8, 0, 1, 0, 2, 5, 4, 0, 0x13, 0, 0x70, 0], &mut w);
        let answer = w.data.last().unwrap();
        assert_eq!(answer[8..10], [3, 5]);
        assert_eq!(answer[16..18], [3, 0]);
        h.data(&[7, 0x20, 14, 0, 10, 0, 0x40, 0, 0xA1, 1, 0, 0, 4, 0, 0, 0, 0, 0], &mut w);
        assert_eq!(w.inputs, 0);
        // It has no key: no new pairing without the user either.
        h.event(&[0x31, 6, 1, 2, 3, 4, 5, 6], &mut w);
        assert!(!sent(&w, IO_REPLY));
    }

    /// Whatever arrives, the host goes on.
    #[test]
    fn noise() {
        for seed in 0..300 {
            let (mut h, mut w) = started();
            w.x = seed;
            h.event(&[3, 11, 0, 7, 0, 1, 2, 3, 4, 5, 6, 1, 0], &mut w);
            h.ask("scan", &mut w);
            let mut now = 0;
            for _ in 0..400 {
                let n = w.next() as usize % 40;
                let mut p: Vec<u8> = (0..n + 2).map(|_| w.next()).collect();
                now += w.next() as u64 * 8;
                match w.next() % 6 {
                    0 => h.tick(now, &mut w),
                    1 | 2 => {
                        p[0] = [
                            1, 2, 3, 4, 5, 6, 7, 8, 0xE, 0xF, 0x13, 0x16, 0x17, 0x18, 0x22, 0x2F, 0x31, 0x32, 0x33,
                            0x36, 0x3B, 0x3E,
                        ][w.next() as usize % 22];
                        p[1] = n as u8;
                        if n > 3 && w.next() % 2 == 0 {
                            p[2] = w.next() % 3;
                            p[3] = 7;
                            p[4] = 0;
                        }
                        h.event(&p, &mut w);
                    }
                    3 => {
                        // Low Energy: a link of its own, then pairing talk.
                        h.found[0] = Some(Found {
                            addr: [9; 6],
                            le: true,
                            random: true,
                            name: Name::NONE,
                            kind: Kind::Mouse,
                            rssi: -9,
                            at: now,
                            clock: 0,
                            asked: false,
                        });
                        h.ask("pair 09:09:09:09:09:09", &mut w);
                        h.event(&[0x3E, 19, 1, 0, 8, 0, 0, 1, 9, 9, 9, 9, 9, 9, 6, 0, 0, 0, 0, 1, 0], &mut w);
                    }
                    _ => {
                        let handle = 7 + w.next() % 2;
                        let channel = [1, 4, 5, 6, 0x40, 0x41][w.next() as usize % 6];
                        let mut d = vec![handle, 0x20, n as u8 + 4, 0, n as u8, 0, channel, 0];
                        if n > 0 {
                            p[0] %= 20;
                        }
                        d.extend(&p[..n]);
                        h.data(&d, &mut w);
                    }
                }
                let mut t = String::new();
                h.tell(&mut t).unwrap();
            }
        }
    }
}
