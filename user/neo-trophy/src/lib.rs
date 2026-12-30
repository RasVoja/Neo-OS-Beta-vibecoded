//! neo-trophy.library (alias trophy.library): Neo awards, SR *Odličja*
//! (step 1379, docs/ACHIEVEMENTS.md, adopted by the owner on 24 December
//! 2026).
//!
//! Every award is three things, always shown together (principle P0):
//! **one own icon** (its tier is the frame: bronze, silver, gold,
//! platinum), **a name of 2 to 5 words** and **one short line** that
//! Dijana says. The library holds:
//!
//! - the built-in awards (the ten of Arena 22: Day One, step 1378), with
//!   their icons drawn from lines and discs through the `Pen` trait, so
//!   the desk, the game and Neo DOS draw the same icon;
//! - your own awards: one line each in a text file (`TROPHIES:`, today
//!   `DH0:trophies/own.txt`), for your own Neo BASIC games;
//! - the **ledger**: what you earned, when, and whether it was earned
//!   here or brought from another PC; a plain text file, so a backup
//!   carries it and `TROPHY EXPORT` / `TROPHY IMPORT` move it;
//! - the **quiet card** rule: a card at most once an hour in *Quiet*, and
//!   no card at all in Focus or *Do not disturb* (the award waits in the
//!   list, marked new); *Off* keeps nothing.
//!
//! No allocation, no network, no time points, no streaks: nothing here
//! counts how long you worked, and nothing can be taken away.
//!
//! Library-shaped (option C): a static crate now, `LIBS:neo-trophy.library`
//! after Genode.
//!
//! Inspired by: Xbox 360 achievements (Microsoft, 2005), PlayStation
//! trophies with bronze, silver, gold and platinum (Sony, PS3, 2008),
//! Steam achievement icons (Valve, 2007), Amiga shared libraries
//! (AmigaOS 1.0, 1985).

#![cfg_attr(not(test), no_std)]

pub const NAME: &str = "neo-trophy.library";
pub const ALIAS: &str = "trophy.library";
pub const VERSION: &str = "0.1";

/// A pair of texts: Serbian, English.
pub type Pair = (&'static str, &'static str);

/// The four tiers, after the medals of sport and the name of the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Bronze,
    Silver,
    Gold,
    Platinum,
}

impl Tier {
    pub const ALL: [Tier; 4] = [Tier::Bronze, Tier::Silver, Tier::Gold, Tier::Platinum];

    pub fn name(self) -> Pair {
        match self {
            Tier::Bronze => ("Bronza", "Bronze"),
            Tier::Silver => ("Srebro", "Silver"),
            Tier::Gold => ("Zlato", "Gold"),
            Tier::Platinum => ("Platina", "Platinum"),
        }
    }

    /// The word in a definition file.
    pub fn word(self) -> &'static str {
        match self {
            Tier::Bronze => "bronze",
            Tier::Silver => "silver",
            Tier::Gold => "gold",
            Tier::Platinum => "platinum",
        }
    }

    pub fn parse(w: &str) -> Option<Tier> {
        let pairs = [
            ("bronze", "bronza", Tier::Bronze),
            ("silver", "srebro", Tier::Silver),
            ("gold", "zlato", Tier::Gold),
            ("platinum", "platina", Tier::Platinum),
        ];
        pairs.iter().find(|p| w.eq_ignore_ascii_case(p.0) || w.eq_ignore_ascii_case(p.1)).map(|p| p.2)
    }

    /// The frame's colour, 0xRRGGBB.
    pub fn colour(self) -> u32 {
        match self {
            Tier::Bronze => 0xB06A32,
            Tier::Silver => 0xB8C0C8,
            Tier::Gold => 0xE2B12E,
            Tier::Platinum => 0xE6EAF0,
        }
    }

    pub fn number(self) -> u64 {
        self as u64
    }

    pub fn from_number(n: u64) -> Tier {
        Tier::ALL[(n as usize).min(3)]
    }
}

/// The icons, drawn by us in the Neo look (no picture files needed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    /// A bridge over two rivers (Ušće).
    Bridge,
    /// A screw and a nut.
    Screw,
    /// A clean, shiny shield.
    Shield,
    /// A snail with a helmet.
    Snail,
    /// Dijana's paw.
    Paw,
    /// A three-leaf clover.
    Clover,
    /// The pillar of a bridge.
    Pillar,
    /// A robot raising its arm.
    Robot,
    /// A TV remote.
    Remote,
    /// The platinum Boing ball with a laurel.
    Ball,
    /// A plain medal, for your own awards.
    Medal,
    /// A question mark: a hidden award not yet earned.
    Secret,
}

impl Icon {
    pub const ALL: [Icon; 12] = [
        Icon::Bridge,
        Icon::Screw,
        Icon::Shield,
        Icon::Snail,
        Icon::Paw,
        Icon::Clover,
        Icon::Pillar,
        Icon::Robot,
        Icon::Remote,
        Icon::Ball,
        Icon::Medal,
        Icon::Secret,
    ];

    /// The word in a definition file.
    pub fn word(self) -> &'static str {
        match self {
            Icon::Bridge => "bridge",
            Icon::Screw => "screw",
            Icon::Shield => "shield",
            Icon::Snail => "snail",
            Icon::Paw => "paw",
            Icon::Clover => "clover",
            Icon::Pillar => "pillar",
            Icon::Robot => "robot",
            Icon::Remote => "remote",
            Icon::Ball => "ball",
            Icon::Medal => "medal",
            Icon::Secret => "secret",
        }
    }

    pub fn parse(w: &str) -> Option<Icon> {
        Icon::ALL.iter().copied().find(|i| w.eq_ignore_ascii_case(i.word()))
    }

    pub fn number(self) -> u64 {
        Icon::ALL.iter().position(|&i| i == self).unwrap_or(10) as u64
    }

    pub fn from_number(n: u64) -> Icon {
        *Icon::ALL.get(n as usize).unwrap_or(&Icon::Medal)
    }
}

/// One award.
#[derive(Clone, Copy, Debug)]
pub struct Award {
    pub id: &'static str,
    pub icon: Icon,
    pub tier: Tier,
    pub name: Pair,
    /// The short line Dijana says (at most about 80 characters).
    pub line: Pair,
    /// What to do to earn it, shown under a grey icon.
    pub hint: Pair,
    /// Shown as a question mark until earned.
    pub hidden: bool,
    /// Needs a game pad; while Neo has no game pad driver it cannot be
    /// earned, and Champion of Day One does not wait for it.
    pub needs_gamepad: bool,
}

#[allow(clippy::too_many_arguments)]
const fn aw(id: &'static str, icon: Icon, tier: Tier, name: Pair, line: Pair, hint: Pair, hidden: bool) -> Award {
    Award { id, icon, tier, name, line, hint, hidden, needs_gamepad: false }
}

/// The ten awards of Arena 22: Day One (step 1378), in the order of the
/// bits the game reports: bit k is `DAY_ONE[k]`.
pub const DAY_ONE: [Award; 10] = [
    aw(
        "a22.usce",
        Icon::Bridge,
        Tier::Bronze,
        ("Dobro došao na Ušće", "Welcome to Ušće"),
        ("Dve reke, jedan robot, nula straha.", "Two rivers, one robot, zero fear."),
        ("Završi prvu rundu.", "Finish round 1."),
        false,
    ),
    aw(
        "a22.srafovi",
        Icon::Screw,
        Tier::Bronze,
        ("Šrafovi i navrtke", "Screws and Bolts"),
        ("Tvoj robot ti zahvaljuje. Tiho.", "Your robot thanks you. Quietly."),
        ("Uzmi prvu nadogradnju između rundi.", "Take your first upgrade between rounds."),
        false,
    ),
    aw(
        "a22.ogrebotina",
        Icon::Shield,
        Tier::Silver,
        ("Ni ogrebotine", "Not a Scratch"),
        ("Mama ne bi ni primetila da si izlazio.", "Mother would not even notice you went out."),
        ("Završi rundu bez ijednog udarca.", "Finish a round without being hit."),
        false,
    ),
    aw(
        "a22.polako",
        Icon::Snail,
        Tier::Silver,
        ("Polako, ali sigurno", "Slow but Sure"),
        ("Polako, ali sigurno, rekao bi deda.", "Slow but sure, as grandpa said."),
        ("Završi dan sa najsporijim robotom.", "Finish the day with the slowest robot."),
        false,
    ),
    aw(
        "a22.dijana",
        Icon::Paw,
        Tier::Silver,
        ("Dijana je ponosna", "Dijana Is Proud"),
        ("Bez saveta. Dijana maše repom.", "No hints. Dijana wags her tail."),
        ("Završi dan bez ijednog saveta (H).", "Finish the day without a single hint (H)."),
        false,
    ),
    aw(
        "a22.treca",
        Icon::Clover,
        Tier::Bronze,
        ("Treća sreća", "Third Time Lucky"),
        ("Treći put je pravi. Zvanično.", "The third time is the charm. Officially."),
        ("Tajna. Istražuj dalje.", "A secret, keep exploring."),
        true,
    ),
    aw(
        "a22.most",
        Icon::Pillar,
        Tier::Gold,
        ("Most se drži", "The Bridge Holds"),
        ("Teški nivo, a most i dalje stoji.", "Hard level, and the bridge is still standing."),
        ("Završi dan na teškom nivou.", "Finish the day on the hard level."),
        false,
    ),
    aw(
        "a22.bre",
        Icon::Robot,
        Tier::Bronze,
        ("Bre, uspelo je!", "Bre, It Worked!"),
        ("Bre! Prvi dan je iza tebe.", "Bre! Day One is behind you."),
        ("Završi Prvi dan.", "Finish Day One."),
        false,
    ),
    Award {
        needs_gamepad: true,
        ..aw(
            "a22.daljinski",
            Icon::Remote,
            Tier::Silver,
            ("Na daljinski", "Remote Control"),
            ("Kao televizor '85, samo sa laserima.", "Like the TV in '85, but with lasers."),
            (
                "Dobij rundu samo džojpedom (kad stigne drajver).",
                "Win a round with the game pad only (with its driver).",
            ),
            false,
        )
    },
    aw(
        "a22.sampion",
        Icon::Ball,
        Tier::Platinum,
        ("Šampion Prvog dana", "Champion of Day One"),
        ("Ušće ima novog šampiona.", "Ušće has a new champion."),
        ("Sva zlatna i srebrna odličja Prvog dana.", "Every gold and silver award of Day One."),
        false,
    ),
];

/// The Day One award that is given by the others (Champion).
pub const CHAMPION: usize = 9;

/// A built-in award by its id.
pub fn find(id: &str) -> Option<(usize, &'static Award)> {
    DAY_ONE.iter().enumerate().find(|(_, a)| a.id.eq_ignore_ascii_case(id))
}

/// Whether `id` is a valid award id: 1 to 31 of a-z, 0-9, `.`, `_`, `-`.
pub fn id_ok(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= ID_MAX
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}
pub const ID_MAX: usize = 31;

// ---------------------------------------------------------------------
// The icons.

/// What draws an icon: the desk's screen, a game's window, a test.
pub trait Pen {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32);
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32);
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u32);
}

const INK: u32 = 0x1E2328;
const GREY: u32 = 0x8C9096;
const PAGE: u32 = 0xF4F1EA;

/// Draws `icon` in its `tier` frame into the square at (x, y) of side
/// `size` (64 and 256 in the cabinet, 32 on a card). Not yet earned: all
/// grey. The drawing is made for a 64 unit square and scaled.
pub fn draw_icon(pen: &mut dyn Pen, icon: Icon, tier: Tier, (x, y): (i32, i32), size: i32, earned: bool) {
    let u = |v: i32| v * size / 64;
    let col = |c: u32| if earned { c } else { grey(c) };
    let (cx, cy) = (x + u(32), y + u(32));
    // The medal: the tier's ring, the page inside.
    pen.disc(cx, cy, u(31), col(tier.colour()));
    pen.disc(cx, cy, u(27), col(INK));
    pen.disc(cx, cy, u(25), col(PAGE));
    let ink = col(INK);
    let acc = col(0x0D6F78);
    let warm = col(0xC86F00);
    let t = (size / 32).max(1);
    let p = |dx: i32, dy: i32| (cx + u(dx), cy + u(dy));
    let ln = |pen: &mut dyn Pen, a: (i32, i32), b: (i32, i32), c: u32| {
        let (x0, y0) = p(a.0, a.1);
        let (x1, y1) = p(b.0, b.1);
        pen.line(x0, y0, x1, y1, t, c);
    };
    match icon {
        Icon::Bridge => {
            // Two rivers meeting under an arch.
            ln(pen, (-18, 8), (18, 8), ink);
            ln(pen, (-18, 8), (-10, -6), ink);
            ln(pen, (-10, -6), (10, -6), ink);
            ln(pen, (10, -6), (18, 8), ink);
            ln(pen, (-20, 14), (-2, 18), acc);
            ln(pen, (20, 14), (2, 18), acc);
            ln(pen, (-2, 18), (2, 18), acc);
        }
        Icon::Screw => {
            // A screw and a hexagonal nut.
            ln(pen, (-14, -16), (-14, 14), ink);
            ln(pen, (-20, -16), (-8, -16), ink);
            for k in 0..4 {
                ln(pen, (-17, -10 + k * 6), (-11, -7 + k * 6), acc);
            }
            let (nx, ny) = p(10, 2);
            pen.disc(nx, ny, u(10), ink);
            pen.disc(nx, ny, u(4), col(PAGE));
        }
        Icon::Shield => {
            ln(pen, (-14, -16), (14, -16), ink);
            ln(pen, (-14, -16), (-14, 2), ink);
            ln(pen, (14, -16), (14, 2), ink);
            ln(pen, (-14, 2), (0, 18), ink);
            ln(pen, (14, 2), (0, 18), ink);
            // The shine.
            ln(pen, (-8, -10), (-2, -10), acc);
            ln(pen, (-8, -10), (-8, -2), acc);
        }
        Icon::Snail => {
            let (sx, sy) = p(2, 0);
            pen.disc(sx, sy, u(12), warm);
            pen.disc(sx, sy, u(6), col(PAGE));
            pen.disc(sx, sy, u(2), warm);
            ln(pen, (-20, 12), (18, 12), ink);
            ln(pen, (-20, 12), (-16, -2), ink);
            // The helmet.
            let (hx, hy) = p(-16, -6);
            pen.disc(hx, hy, u(5), acc);
        }
        Icon::Paw => {
            let (px, py) = p(0, 6);
            pen.disc(px, py, u(10), ink);
            for (dx, dy) in [(-12, -8), (-4, -14), (4, -14), (12, -8)] {
                let (tx, ty) = p(dx, dy);
                pen.disc(tx, ty, u(4), ink);
            }
        }
        Icon::Clover => {
            for (dx, dy) in [(0, -9), (-8, 3), (8, 3)] {
                let (lx, ly) = p(dx, dy);
                pen.disc(lx, ly, u(7), col(0x3C8C3C));
            }
            ln(pen, (0, 4), (4, 20), col(0x3C8C3C));
        }
        Icon::Pillar => {
            let (x0, y0) = p(-6, -18);
            pen.rect(x0, y0, u(12), u(34), ink);
            ln(pen, (-20, -14), (20, -14), acc);
            ln(pen, (-6, -14), (-20, 0), acc);
            ln(pen, (6, -14), (20, 0), acc);
            ln(pen, (-20, 18), (20, 18), acc);
        }
        Icon::Robot => {
            let (bx, by) = p(-9, -6);
            pen.rect(bx, by, u(18), u(18), ink);
            let (hx, hy) = p(-6, -16);
            pen.rect(hx, hy, u(12), u(9), ink);
            let (ex, ey) = p(-2, -13);
            pen.rect(ex, ey, u(4), u(3), warm);
            ln(pen, (9, -4), (18, -18), ink);
            ln(pen, (-9, -4), (-16, 8), ink);
            ln(pen, (-5, 12), (-5, 20), ink);
            ln(pen, (5, 12), (5, 20), ink);
        }
        Icon::Remote => {
            let (rx, ry) = p(-7, -18);
            pen.rect(rx, ry, u(14), u(36), ink);
            let (bx, by) = p(0, -11);
            pen.disc(bx, by, u(3), warm);
            for k in 0..3 {
                let (kx, ky) = p(-3, -2 + k * 6);
                pen.rect(kx, ky, u(6), u(3), acc);
            }
        }
        Icon::Ball => {
            // The Boing ball: a red and white checker, with a laurel.
            let (bx, by) = p(0, -2);
            pen.disc(bx, by, u(15), col(0xD02020));
            for (dx, dy) in [(-6, -8), (6, -8), (0, -2), (-6, 4), (6, 4)] {
                let (qx, qy) = p(dx, dy);
                pen.rect(qx - u(3), qy - u(3), u(6), u(6), col(0xFFFFFF));
            }
            ln(pen, (-18, 4), (-8, 18), col(0x3C8C3C));
            ln(pen, (18, 4), (8, 18), col(0x3C8C3C));
        }
        Icon::Medal => {
            let (mx, my) = p(0, 2);
            pen.disc(mx, my, u(11), col(tier.colour()));
            pen.disc(mx, my, u(6), col(PAGE));
            ln(pen, (-8, -18), (-2, -8), acc);
            ln(pen, (8, -18), (2, -8), acc);
        }
        Icon::Secret => {
            // A question mark.
            ln(pen, (-8, -10), (-4, -16), ink);
            ln(pen, (-4, -16), (6, -16), ink);
            ln(pen, (6, -16), (9, -10), ink);
            ln(pen, (9, -10), (0, -2), ink);
            ln(pen, (0, -2), (0, 6), ink);
            let (dx, dy) = p(0, 14);
            pen.disc(dx, dy, u(3), ink);
        }
    }
}

/// A colour as grey of the same lightness (a not yet earned icon).
pub fn grey(c: u32) -> u32 {
    let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
    let l = (r * 3 + g * 6 + b) / 10;
    let l = ((l + GREY) / 2) & 255;
    l << 16 | l << 8 | l
}

// ---------------------------------------------------------------------
// The switch and the card.

/// *Awards: Off / Quiet / Full* (ENVARC:trophymode).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Nothing is kept and nothing is shown.
    Off,
    /// Kept; a card at most once an hour, no sound (the default).
    Quiet,
    /// Kept; a card for every award, with its sound.
    Full,
}

impl Mode {
    pub fn parse(w: &str) -> Option<Mode> {
        let pairs = [("off", "iskljuceno", Mode::Off), ("quiet", "tiho", Mode::Quiet), ("full", "puno", Mode::Full)];
        let w = w.trim();
        if w.eq_ignore_ascii_case("isključeno") {
            return Some(Mode::Off);
        }
        pairs.iter().find(|p| w.eq_ignore_ascii_case(p.0) || w.eq_ignore_ascii_case(p.1)).map(|p| p.2)
    }

    pub fn word(self) -> &'static str {
        match self {
            Mode::Off => "off",
            Mode::Quiet => "quiet",
            Mode::Full => "full",
        }
    }

    pub fn name(self) -> Pair {
        match self {
            Mode::Off => ("Isključeno", "Off"),
            Mode::Quiet => ("Tiho", "Quiet"),
            Mode::Full => ("Puno", "Full"),
        }
    }

    pub fn number(self) -> u64 {
        self as u64
    }
}

/// In *Quiet*, a card at most once an hour (principle P3).
pub const CARD_GAP_SECS: u64 = 3600;
/// How long a card stays, in milliseconds.
pub const CARD_MS: i32 = 4_000;

/// What to do with a new award's card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    /// Nothing: awards are off.
    None,
    /// Show it now.
    Show,
    /// It waits in the list, marked new: Focus, *Do not disturb*, or a
    /// card was shown less than an hour ago.
    Wait,
}

/// The card for an award earned at `now`, with the last card shown at
/// `last` (0: none yet) and `held` true in Focus or *Do not disturb*.
pub fn card(mode: Mode, last: u64, now: u64, held: bool) -> Card {
    match mode {
        Mode::Off => Card::None,
        _ if held => Card::Wait,
        Mode::Full => Card::Show,
        Mode::Quiet if last == 0 || now >= last.saturating_add(CARD_GAP_SECS) => Card::Show,
        Mode::Quiet => Card::Wait,
    }
}

// ---------------------------------------------------------------------
// The ledger: what you earned.

/// The most awards one ledger keeps.
pub const KEEP: usize = 96;
/// The first line of a ledger file.
pub const HEADER: &str = "NEO-TROPHIES 1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    id: [u8; ID_MAX],
    id_len: u8,
    /// When, in seconds since 1970 (UTC).
    pub at: u64,
    /// Brought from another PC (TROPHY IMPORT), not earned here.
    pub brought: bool,
    /// Not yet seen in the list (its card waited or was missed).
    pub new: bool,
}

impl Entry {
    pub fn id(&self) -> &str {
        core::str::from_utf8(&self.id[..self.id_len as usize]).unwrap_or("")
    }
}

const NO_ENTRY: Entry = Entry { id: [0; ID_MAX], id_len: 0, at: 0, brought: false, new: false };

#[derive(Clone, Copy, Debug)]
pub struct Ledger {
    entries: [Entry; KEEP],
    len: usize,
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

/// What an import did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Imported {
    pub added: usize,
    pub already: usize,
    pub bad: usize,
}

impl Ledger {
    pub const fn new() -> Ledger {
        Ledger { entries: [NO_ENTRY; KEEP], len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries[..self.len]
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries().iter().find(|e| e.id().eq_ignore_ascii_case(id))
    }

    pub fn has(&self, id: &str) -> bool {
        self.get(id).is_some()
    }

    fn push(&mut self, id: &str, at: u64, brought: bool, new: bool) -> bool {
        if !id_ok(id) || self.has(id) || self.len == KEEP {
            return false;
        }
        let mut e = NO_ENTRY;
        e.id[..id.len()].copy_from_slice(id.as_bytes());
        e.id_len = id.len() as u8;
        e.at = at;
        e.brought = brought;
        e.new = new;
        self.entries[self.len] = e;
        self.len += 1;
        true
    }

    /// Earns `id` at `now`; false when it was already earned (nothing can
    /// be earned twice, nothing can be taken away).
    pub fn earn(&mut self, id: &str, now: u64) -> bool {
        self.push(id, now, false, true)
    }

    /// Everything seen (the list was shown).
    pub fn mark_seen(&mut self) {
        for e in self.entries[..self.len].iter_mut() {
            e.new = false;
        }
    }

    /// One award seen (its card was shown).
    pub fn seen(&mut self, id: &str) {
        if let Some(e) = self.entries[..self.len].iter_mut().find(|e| e.id().eq_ignore_ascii_case(id)) {
            e.new = false;
        }
    }

    pub fn new_count(&self) -> usize {
        self.entries().iter().filter(|e| e.new).count()
    }

    /// The built-in awards earned, by tier (own awards count by the tier
    /// their definition gives, through `tier_of`).
    pub fn per_tier(&self, tier_of: impl Fn(&str) -> Tier) -> [usize; 4] {
        let mut n = [0; 4];
        for e in self.entries() {
            n[tier_of(e.id()) as usize] += 1;
        }
        n
    }

    /// Whether Champion of Day One is due: every gold and silver of Day
    /// One that can be earned on this PC (no game pad driver yet) is in,
    /// and Champion is not.
    pub fn champion_due(&self) -> bool {
        !self.has(DAY_ONE[CHAMPION].id)
            && DAY_ONE
                .iter()
                .filter(|a| matches!(a.tier, Tier::Silver | Tier::Gold) && !a.needs_gamepad)
                .all(|a| self.has(a.id))
    }

    /// Reads a ledger file. Lines: `<id> <time> here|brought [new]`;
    /// `#` starts a remark. A file without the header gives an empty
    /// ledger.
    pub fn parse(text: &str) -> Ledger {
        let mut l = Ledger::new();
        let mut lines = text.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#'));
        if lines.next() != Some(HEADER) {
            return l;
        }
        for line in lines {
            let mut w = line.split_whitespace();
            let (Some(id), Some(at)) = (w.next(), w.next().and_then(|t| t.parse::<u64>().ok())) else {
                continue;
            };
            let brought = w.next().is_some_and(|x| x.eq_ignore_ascii_case("brought"));
            let new = w.next().is_some_and(|x| x.eq_ignore_ascii_case("new"));
            l.push(id, at, brought, new);
        }
        l
    }

    /// Writes the ledger as text into `out`; how many bytes. The file a
    /// backup copies and `TROPHY EXPORT` writes.
    pub fn write(&self, out: &mut [u8]) -> usize {
        let mut w = Out { buf: out, n: 0 };
        w.put("# Neo odlicja / Neo awards (neo-trophy.library ");
        w.put(VERSION);
        w.put(")\n# <id> <seconds since 1970> here|brought [new]\n");
        w.put(HEADER);
        w.put("\n");
        for e in self.entries() {
            w.put(e.id());
            w.put(" ");
            let mut num = [0u8; 20];
            w.put(fmt_u64(e.at, &mut num));
            w.put(if e.brought { " brought" } else { " here" });
            if e.new {
                w.put(" new");
            }
            w.put("\n");
        }
        w.n
    }

    /// Takes in a ledger file from another PC: what is not here yet comes
    /// in marked *brought*; what is here stays as it was.
    pub fn import(&mut self, text: &str) -> Imported {
        let mut r = Imported::default();
        let mut lines = text.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#'));
        if lines.next() != Some(HEADER) {
            r.bad = 1;
            return r;
        }
        for line in lines {
            let mut w = line.split_whitespace();
            let (Some(id), Some(at)) = (w.next(), w.next().and_then(|t| t.parse::<u64>().ok())) else {
                r.bad += 1;
                continue;
            };
            if !id_ok(id) {
                r.bad += 1;
            } else if self.has(id) {
                r.already += 1;
            } else if self.push(id, at, true, true) {
                r.added += 1;
            } else {
                r.bad += 1;
            }
        }
        r
    }
}

struct Out<'a> {
    buf: &'a mut [u8],
    n: usize,
}

impl Out<'_> {
    fn put(&mut self, s: &str) {
        let k = s.len().min(self.buf.len() - self.n);
        self.buf[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
    }
}

pub fn fmt_u64(v: u64, buf: &mut [u8; 20]) -> &str {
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

// ---------------------------------------------------------------------
// Your own awards.

/// One of your own awards, from a line of a definition file:
///
/// `award <id> <tier> <icon> | name sr | name en | line sr | line en [| hint sr | hint en]`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Own<'a> {
    pub id: &'a str,
    pub tier: Tier,
    pub icon: Icon,
    pub name: (&'a str, &'a str),
    pub line: (&'a str, &'a str),
    pub hint: (&'a str, &'a str),
}

/// The longest short line, in characters (principle P0: about 80).
pub const LINE_MAX: usize = 90;
/// The longest name, in characters.
pub const NAME_MAX: usize = 40;

/// Why a definition line is not right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bad {
    NotAward,
    Id,
    Tier,
    Icon,
    Parts,
    TooLong,
    BuiltIn,
}

pub fn parse_own(line: &str) -> Result<Own<'_>, Bad> {
    let line = line.trim();
    let Some(rest) = line.strip_prefix("award ").or_else(|| line.strip_prefix("odlicje ")) else {
        return Err(Bad::NotAward);
    };
    let mut parts = rest.split('|').map(str::trim);
    let head = parts.next().unwrap_or("");
    let mut w = head.split_whitespace();
    let id = w.next().unwrap_or("");
    if !id_ok(id) {
        return Err(Bad::Id);
    }
    if find(id).is_some() {
        return Err(Bad::BuiltIn);
    }
    let tier = w.next().and_then(Tier::parse).ok_or(Bad::Tier)?;
    let icon = match w.next() {
        None => Icon::Medal,
        Some(i) => Icon::parse(i).ok_or(Bad::Icon)?,
    };
    let mut p = [""; 6];
    let mut n = 0;
    for part in parts {
        if n == 6 {
            return Err(Bad::Parts);
        }
        p[n] = part;
        n += 1;
    }
    if n != 4 && n != 6 || p[..n].iter().any(|s| s.is_empty()) {
        return Err(Bad::Parts);
    }
    let chars = |s: &str| s.chars().count();
    if chars(p[0]).max(chars(p[1])) > NAME_MAX || p[2..n].iter().any(|s| chars(s) > LINE_MAX) {
        return Err(Bad::TooLong);
    }
    let hint = if n == 6 { (p[4], p[5]) } else { ("", "") };
    Ok(Own { id, tier, icon, name: (p[0], p[1]), line: (p[2], p[3]), hint })
}

/// The award of `id` among the own definitions in `file`, if any.
pub fn own_in<'a>(file: &'a str, id: &str) -> Option<Own<'a>> {
    file.lines().filter_map(|l| parse_own(l).ok()).find(|o| o.id.eq_ignore_ascii_case(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_one_is_ten_with_short_lines() {
        assert_eq!(DAY_ONE.len(), 10);
        for a in DAY_ONE.iter() {
            assert!(id_ok(a.id), "{}", a.id);
            for t in [a.name.0, a.name.1] {
                let words = t.split_whitespace().count();
                assert!((2..=5).contains(&words), "{t}");
            }
            for t in [a.line.0, a.line.1] {
                assert!(t.chars().count() <= 80, "{t}");
            }
        }
        // Unique ids, and the tiers of the plan (section 6).
        for (i, a) in DAY_ONE.iter().enumerate() {
            assert!(DAY_ONE[i + 1..].iter().all(|b| b.id != a.id));
        }
        let count = |t: Tier| DAY_ONE.iter().filter(|a| a.tier == t).count();
        assert_eq!((count(Tier::Bronze), count(Tier::Silver), count(Tier::Gold), count(Tier::Platinum)), (4, 4, 1, 1));
        assert_eq!(DAY_ONE[CHAMPION].tier, Tier::Platinum);
    }

    #[test]
    fn card_rule() {
        assert_eq!(card(Mode::Off, 0, 100, false), Card::None);
        assert_eq!(card(Mode::Quiet, 0, 100, false), Card::Show);
        assert_eq!(card(Mode::Quiet, 100, 100 + 59 * 60, false), Card::Wait);
        assert_eq!(card(Mode::Quiet, 100, 100 + 3600, false), Card::Show);
        assert_eq!(card(Mode::Full, 100, 101, false), Card::Show);
        assert_eq!(card(Mode::Full, 0, 101, true), Card::Wait);
        assert_eq!(card(Mode::Quiet, 0, 101, true), Card::Wait);
        assert_eq!(Mode::parse("TIHO"), Some(Mode::Quiet));
        assert_eq!(Mode::parse("isključeno"), Some(Mode::Off));
        assert_eq!(Mode::parse("loud"), None);
    }

    #[test]
    fn earn_once_and_keep() {
        let mut l = Ledger::new();
        assert!(l.earn("a22.usce", 1_000));
        assert!(!l.earn("a22.usce", 2_000));
        assert_eq!(l.get("a22.usce").unwrap().at, 1_000);
        assert!(!l.earn("Bad Id", 5));
        assert_eq!(l.new_count(), 1);
        l.mark_seen();
        assert_eq!(l.new_count(), 0);
    }

    #[test]
    fn write_parse_and_move() {
        let mut here = Ledger::new();
        here.earn("a22.usce", 1_766_000_000);
        here.earn("a22.bre", 1_766_000_100);
        here.seen("a22.usce");
        let mut buf = [0u8; 1024];
        let n = here.write(&mut buf);
        let text = core::str::from_utf8(&buf[..n]).unwrap();
        assert!(text.contains("NEO-TROPHIES 1\na22.usce 1766000000 here\na22.bre 1766000100 here new\n"));
        let back = Ledger::parse(text);
        assert_eq!(back.entries(), here.entries());
        // On another PC: one already there, one new, marked brought.
        let mut there = Ledger::new();
        there.earn("a22.bre", 5);
        let r = there.import(text);
        assert_eq!(r, Imported { added: 1, already: 1, bad: 0 });
        assert!(there.get("a22.usce").unwrap().brought);
        assert!(!there.get("a22.bre").unwrap().brought);
        assert_eq!(there.get("a22.bre").unwrap().at, 5);
        assert_eq!(there.import("not a ledger").bad, 1);
        assert!(Ledger::parse("garbage").is_empty());
    }

    #[test]
    fn champion_waits_for_silver_and_gold_not_the_pad() {
        let mut l = Ledger::new();
        for a in DAY_ONE.iter().filter(|a| a.tier == Tier::Bronze) {
            l.earn(a.id, 1);
        }
        assert!(!l.champion_due());
        for a in DAY_ONE.iter().filter(|a| matches!(a.tier, Tier::Silver | Tier::Gold) && !a.needs_gamepad) {
            l.earn(a.id, 2);
        }
        assert!(l.champion_due());
        l.earn(DAY_ONE[CHAMPION].id, 3);
        assert!(!l.champion_due());
        let tiers = l.per_tier(|id| find(id).map_or(Tier::Bronze, |(_, a)| a.tier));
        assert_eq!(tiers, [4, 3, 1, 1]);
    }

    #[test]
    fn own_awards() {
        let file = "# my game\naward moja.prva gold robot | Prva pobeda | First Win | Pobedio si! | You won! | Pobedi | Win\nbroken line\n";
        let o = own_in(file, "moja.prva").unwrap();
        assert_eq!(o.tier, Tier::Gold);
        assert_eq!(o.icon, Icon::Robot);
        assert_eq!(o.line, ("Pobedio si!", "You won!"));
        assert_eq!(o.hint, ("Pobedi", "Win"));
        assert_eq!(parse_own("award x bronze | a | b | c").unwrap_err(), Bad::Parts);
        assert_eq!(parse_own("award x tin | a | b | c | d").unwrap_err(), Bad::Tier);
        assert_eq!(parse_own("award a22.usce gold | a | b | c | d").unwrap_err(), Bad::BuiltIn);
        assert_eq!(parse_own("award x silver comet | a | b | c | d").unwrap_err(), Bad::Icon);
        assert_eq!(parse_own("odlicje x silver | a | b | c | d").unwrap().icon, Icon::Medal);
        assert_eq!(parse_own("hello").unwrap_err(), Bad::NotAward);
    }

    struct Count(usize, usize);
    impl Pen for Count {
        fn rect(&mut self, _: i32, _: i32, w: i32, h: i32, _: u32) {
            assert!(w >= 0 && h >= 0);
            self.0 += 1;
        }
        fn disc(&mut self, _: i32, _: i32, r: i32, c: u32) {
            assert!(r >= 0);
            if (c >> 16) & 255 == c & 255 && (c >> 8) & 255 == c & 255 {
                self.1 += 1;
            }
            self.0 += 1;
        }
        fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, _: i32, _: u32) {
            assert!((0..=256).contains(&x0) && (0..=256).contains(&y1) && x1 >= 0 && y0 >= 0);
            self.0 += 1;
        }
    }

    #[test]
    fn every_icon_draws_inside_its_square() {
        for icon in Icon::ALL {
            for size in [32, 64, 256] {
                let mut c = Count(0, 0);
                draw_icon(&mut c, icon, Tier::Gold, (0, 0), size, true);
                assert!(c.0 > 3, "{icon:?}");
            }
            assert_eq!(Icon::parse(icon.word()), Some(icon));
            assert_eq!(Icon::from_number(icon.number()), icon);
        }
        let mut c = Count(0, 0);
        draw_icon(&mut c, Icon::Paw, Tier::Bronze, (0, 0), 64, false);
        assert_eq!(c.1, 8, "a grey icon is all grey (3 discs of the medal, 5 of the paw)");
    }
}
