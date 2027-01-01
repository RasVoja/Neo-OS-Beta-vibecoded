//! Neo DOS, first steps: a command line in the spirit of AmigaDOS.
//!
//! Handles: 0 is the boot image (`BOOT:`), 1 the console keyboard and 2,
//! when there is a disk, the disk (`DH0:`). Commands are not case
//! sensitive; a file name may start with a volume, as in `DH0:bin/crash`:
//!
//! - `DIR [volume:]`   list the files
//! - `TYPE <file>`     show a file
//! - `RUN <file>`      start a program and wait for it (a program's name
//!                     alone works too: `crash`, `bin/crash`)
//! - `WRITE <file> <text>`  make a file on the disk (DH0:) with the text
//! - `COPY <from> <to>`     copy a file (to DH0:, from either volume)
//! - `DELETE <file>`        delete a file on the disk (BOOT: is read only)
//! - `ECHO <text> > <file>`, `>> <file>`  make a file, or add a line to one
//! - `EXECUTE <file>`  run the lines of a script (`;` starts a comment);
//!                     `s/startup-sequence` on DH0: runs at start
//! - `RENAME <from> <to>`  rename a file on the disk
//! - `REPEAT <n> <command>` runs a command n times (up to 20).
//! - `SAVECFG` keeps aliases, variables and prompt in `s/user-startup`.
//! - `!<number>` / `!!` run an earlier line again (see `HISTORY`).
//! - `PROMPT <text>` sets the prompt (`%v` volume, `%t` time).
//! - `MOVE <pattern> <place>` moves many files at once.
//! - `TREE [vol:] [pattern]` the files grouped by folder.
//! - `REPLACE <file> <old> <new>` changes every old word in a text file.
//! - `DELETE <pattern>` with `*` or `?` deletes every matching file.
//! - `COPY <pattern> <place>` copies many files at once (the place ends with `:` or `/`).
//! - `TOUCH <file>` makes an empty file or gives an old one a fresh date.
//! - `WAIT <seconds>` a pause of 1 to 60 seconds.
//! - `FOR <name> IN <words> DO <command>` runs a command for each word, with `$name`.
//! - `MORE <file>` a text file a page at a time (typed only).
//! - `EDIT <file>` a line editor (typed only, not in scripts).
//! - `IF [NOT] EXISTS <file> <command>` / `IF [NOT] <a> = <b> <command>` run a command on a condition.
//! - `SET <name> <text>` keeps a text to use as `$name` (8 at most).
//! - `VER [ALL | <program>]` the release, build and kernel; with a program,
//!   its `$VER:` string, as in AmigaOS (step 137).
//! - `SETENV [SAVE] <name> <text>`, `GETENV`, `UNSETENV [SAVE]`, `ENV`, `ENVARC`:
//!   ENV: is the settings in memory (the same table as SET); ENVARC: is the
//!   kept copy on the disk (`DH0:envarc/`), loaded into ENV: at start and
//!   protected from DELETE, RENAME and MOVE; `SETENV SAVE` alone keeps all
//!   of ENV: (steps 134 to 136; inspired by
//!   ENV: and ENVARC: in AmigaOS, Amiga, 1990).
//! - `TEMP:` (also `T:`) is `RAM:t/`, the place for things made for a
//!   moment; it is gone at every restart, files in it older than
//!   `TEMPHOURS` (24) hours are cleaned away, `TEMP` tells what is in it
//!   and `TEMP CLEAN` empties it now (steps 523 to 525; inspired by `T:`
//!   in AmigaOS, Amiga, 1985, and systemd-tmpfiles, Linux, 2010).
//! - `GRAB [DH0]` one picture of the screen into `TEMP:` (or `DH0:t/`);
//!   `RECORD <seconds> [fps] [DH0]` records the screen while you work,
//!   `RECORD STOP`, `RECORD` alone tells how far it is (steps 520 to 522).
//! - `ALIAS <name> <text>` a short name for a command (8 at most).
//! - `TAC <file>` the lines of a file, last first.
//! - `NUMBER <file>` the lines of a file with their numbers.
//! - `UNIQ <file>` the lines of a file without repeats in a row.
//! - `CALC <sum>` a calculator with decimals, % and units (step 1423).
//! - `HEXDUMP <file> [n]` the first bytes of a file as numbers and letters.
//! - `SORT <file>` the lines of a text file in order.
//! - `CMP <a> <b>` whether two files are the same, or where they differ.
//! - `FIND <part> [vol:]` the files with a part in their names.
//! - `WC <file>` the lines, words and bytes of a file.
//! - `DIR [vol:] [pattern]` lists files; the pattern may have `*` and `?`.
//! - `HEAD <file> [n]` / `TAIL <file> [n]` the first or last n lines (10).
//! - `SEARCH <word> [vol:]` the lines of the text files that have a word
//! - `DATE`, `TIME`    the clock (UTC); files written get its time
//! - `CD <volume:>`    change the current volume
//! - `INFO`            list the volumes
//! - `ECHO <text>`     print the text
//! - `BOOTLOG [n|word]` the kernel's boot messages, 20 lines a page, or
//!                     only the lines with a word (`BOOTLOG USB`): on a
//!                     real PC the screen is the only place to read them
//! - `USB`, `PCI`      what the machine has right now, one device a line
//! - `CPU`            the processors: how many run, and the jobs each did
//!                     (for reports from real PCs)
//! - `MEM` the memory (`AVAIL` only what is free); `PROCS` (or `TASKS`, `STATUS`, `PS`) the processes
//! - `VERSION` (or `VER`), `HELP`, `ENDCLI`; a mistyped command gets a
//!   "Did you mean" (`BOOT.LOG` finds `BOOTLOG`)
//! - `KOAN` (or `FORTUNE`) a line for the day: a short quote from science
//!   fiction and fantasy, or a wink at the old home computers
//! - `HAIKU` a short poem from the system, in Serbian or English
//!
//! Not in HELP, on purpose (docs/EASTER-EGGS.md): `PLAN9` (a flying
//! saucer), `ULLA` (a Martian tripod), `BOING` (the platinum ball),
//! `KNIGHT` (a Monty Python knight).
//!
//! A started program gets the current volume as its handle 0. If it
//! misbehaves, the system stops it and Neo DOS carries on.

#![no_std]
#![no_main]

mod access;
mod ambient;
mod appspeed;
mod archives;
mod arena22;
mod assist;
mod basic;
mod bluetooth;
mod boxedit;
mod boxlib;
mod boxlisten;
mod boxsrc;
mod boxwin;
mod bridges;
mod bugreport;
mod calendar;
mod camera;
mod catcher;
mod clip;
mod colours;
mod comeover;
mod ctxrun;
mod deck;
mod deskmsg;
mod deskpic;
mod disc;
mod disks;
mod drawer;
mod dreamnotes;
mod eggs;
mod energy;
mod envver;
mod events;
mod everyday;
mod eyefx;
mod fluid;
mod fonts;
mod formats;
mod gamesound;
mod geos;
mod gestures;
mod gfxflip;
mod gramwin;
mod groups;
mod guide;
mod hands;
mod health;
mod helpfb;
mod hifi;
mod hw;
mod iconedit;
mod iconsets;
mod image;
mod install;
mod jpeg;
mod keeper;
mod kitmore;
mod know;
mod lens;
mod lessoncard;
mod level;
mod libapis;
mod libstat;
mod lights;
mod lockscreen;
mod looks;
mod manview;
mod menus;
mod moderns;
mod modes;
mod morphos;
mod neofilm;
mod nettools;
mod notes;
mod office;
mod offline;
mod oldtext;
mod pickfile;
mod pointer;
mod prefs;
mod printing;
mod production;
mod progdata;
mod progdocs;
mod puma;
mod quill;
mod quillbig;
mod quillbrush;
mod quillchart;
mod quillcmd;
mod quillcodes;
mod quilldo;
mod quilldress;
mod quillfix;
mod quillfont;
mod quillhelp;
mod quillkeys;
mod quillmacro;
mod quillmini;
mod quillnav;
mod quillnow;
mod quillout;
mod quillpage;
mod quillpaper;
mod quillphrase;
mod quillpics;
mod quillsheet;
mod quillshow;
mod quillside;
mod quillstart;
mod quillstrip;
mod quillstyle;
mod quilltabs;
mod quilltell;
mod quilltemplates;
mod quillwin;
mod quillwrite;
mod radio;
mod redirect;
mod rescue;
mod room;
mod scripts;
mod session;
mod sheet;
mod shellbar;
mod side;
mod simpler;
mod snaps;
mod snapwin;
mod soundcards;
mod soundedit;
mod soundfont;
mod soundset;
mod spell;
mod srdos;
mod state;
mod steady;
mod suitcase;
mod sums;
mod sysmore;
mod talas;
mod tester;
mod testwin;
mod timetrip;
mod today;
mod treasury;
mod trophy;
mod tune;
mod tutwin;
mod ui;
mod usable;
mod voyager;
mod whatsnew;
mod wifi;
mod zip;
use neo_rt::lang::{cyr, Txt};
use neo_rt::{print, println, Error, Handle, STOPPED_CODE};

const KEYBOARD: Handle = 1;
const LINE_MAX: usize = 120;

/// The volumes Neo DOS knows: name and directory handle.
/// RAM: (the scratch disk) and RAD: (kept for the system and documents)
/// live in memory and grow with their files (docs/RAD.md, level 1).
/// USB0: and USB1: are the first two USB sticks, DH1: a partition of the
/// first disk from another system (Windows, Linux), read only (steps 526,
/// 527 and 344); they answer only while something is mounted there.
/// DH2: is the next disk with files (a DATA disk), read only (S-184).
const VOLUMES: [(&str, Handle); 8] =
    [("BOOT", 0), ("DH0", 2), ("RAM", 3), ("RAD", 4), ("USB0", 5), ("USB1", 6), ("DH1", 7), ("DH2", 8)];
/// A volume by its partition's own name, as on the Amiga (S-184: `DIR
/// DATA:` is `DIR DH2:` when DH2:'s partition is called DATA): its place in
/// VOLUMES. The system names come first; a name two volumes share finds the
/// first. Inspired by: AmigaDOS volume names (1985).
pub(crate) fn by_label(name: &str) -> Option<usize> {
    if name.is_empty() {
        return None;
    }
    let mut buf = [0u8; 512];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_VOLUMES, &mut buf).ok()?.min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).ok()?;
    text.lines().find_map(|l| {
        let (vol, rest) = l.split_once(' ')?;
        let label = rest.split_once('"')?.1.split('"').next()?.trim();
        if !label.eq_ignore_ascii_case(name) {
            return None;
        }
        VOLUMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(vol))
    })
}

/// DH0:'s place in VOLUMES (the Bin and ENVARC: live there).
const DH0: usize = 1;
/// RAD:'s place in VOLUMES (kept over a restart Neo starts, RAD.md level 3).
const RAD: usize = 3;

/// Typed bytes not used yet: one read can bring more than one line.
/// The keyboard of Neo DOS, one for all its readers: the prompt, the
/// guides, and commands that ask (REQUESTSTRING, REQUESTCHOICE, ASK), so
/// typed-ahead keys are never read out of order.
static mut KEYS: Keyboard = Keyboard { buf: [0; 16], at: 0, end: 0 };

fn keys() -> &'static mut Keyboard {
    unsafe { &mut *core::ptr::addr_of_mut!(KEYS) }
}

struct Keyboard {
    buf: [u8; 16],
    at: usize,
    end: usize,
}

impl Keyboard {
    fn next(&mut self) -> Option<u8> {
        loop {
            if self.at == self.end {
                // Steps 1434, 1428: with a card beside it the prompt does not
                // sleep, so the card's buttons answer.
                while side::is_open() {
                    if let Some(b) = side::at_prompt() {
                        return Some(b);
                    }
                    let n = neo_rt::input_waiting(KEYBOARD, &mut self.buf).ok()?;
                    if n > 0 {
                        (self.at, self.end) = (0, n);
                        break;
                    }
                    neo_rt::sleep(2);
                }
            }
            if self.at == self.end {
                self.end = neo_rt::read_input(KEYBOARD, &mut self.buf).ok()?;
                self.at = 0;
            }
            self.at += 1;
            let b = self.buf[self.at - 1];
            // The kernel's state beat and restart request (steps 697, 698)
            // are not keys: every reader of keys passes them here.
            match state::special(b) {
                Some(None) => continue,
                Some(Some(instead)) => return Some(instead),
                None => return Some(b),
            }
        }
    }
}

/// Reads one line, echoing what is typed. Left and Right move the cursor,
/// Home and End jump to the ends, Backspace and Delete remove the letter
/// before or under the cursor. Keys arrive as UTF-8 and VT100 escape
/// sequences (`ESC [ D` is Left), the same from the keyboard drivers and
/// from a serial terminal. Up and Down step through earlier lines. Returns
/// None when the input ends.
fn read_line<'a>(keys: &mut Keyboard, line: &'a mut [u8; LINE_MAX], hist: &mut History) -> Option<&'a str> {
    AT_LINE.store(true, core::sync::atomic::Ordering::Relaxed);
    let r = read_line_keys(keys, line, hist);
    AT_LINE.store(false, core::sync::atomic::Ordering::Relaxed);
    r
}

/// A half-typed line put aside for a line from the desk (its bytes, how
/// many, and whether it waits).
static mut KEPT: ([u8; LINE_MAX], usize, bool) = ([0; LINE_MAX], 0, false);

fn read_line_keys<'a>(keys: &mut Keyboard, line: &'a mut [u8; LINE_MAX], hist: &mut History) -> Option<&'a str> {
    let mut ed = Editor { line, len: 0, cur: 0 };
    // What was being typed when the desk kept a setting comes back.
    // Safe: Neo DOS reads its lines in one thread.
    let kept = unsafe { &mut *core::ptr::addr_of_mut!(KEPT) };
    if core::mem::take(&mut kept.2) {
        ed.replace(&kept.0[..kept.1]);
    }
    // How far back in the history the line shown is (0: the one being
    // typed, kept in `draft` while an older one is shown).
    let mut back = 0;
    let mut draft = ([0u8; LINE_MAX], 0);
    // A letter of more than one byte, collected until it is whole.
    let (mut part, mut have) = ([0u8; 4], 0);
    // Escape sequence: 0 none, 1 after ESC, 2 after ESC [, 3 after ESC [ 3,
    // 4 after ESC [ and another digit, 5 after ESC O.
    let mut esc = 0;
    loop {
        let b = keys.next()?;
        match (esc, b) {
            (0, 0x1B) => esc = 1,
            (1, b'[') => esc = 2,
            (2, b'3') => esc = 3,
            (2, b'D') => (esc, _) = (0, ed.left()),
            (2, b'C') => (esc, _) = (0, ed.right()),
            (2, b'H') => (esc, _) = (0, ed.home()),
            (2, b'F') => (esc, _) = (0, ed.end()),
            (3, b'~') => (esc, _) = (0, ed.delete()),
            // Insert, Page Up, Page Down (ESC [ 2 ~, 5 ~, 6 ~): not used yet.
            (2, b'0'..=b'9') => esc = 4,
            (4, _) => esc = 0,
            // F1 to F4 (ESC O P to S): not used yet.
            (1, b'O') => esc = 5,
            (5, _) => esc = 0,
            (2, b'A') if back < hist.count => {
                if back == 0 {
                    draft.0[..ed.len].copy_from_slice(&ed.line[..ed.len]);
                    draft.1 = ed.len;
                }
                back += 1;
                (esc, _) = (0, ed.replace(hist.get(back)));
            }
            (2, b'B') if back > 0 => {
                back -= 1;
                let text = if back == 0 { &draft.0[..draft.1] } else { hist.get(back) };
                (esc, _) = (0, ed.replace(text));
            }
            (1.., _) => esc = 0, // Anything else after ESC: ignored.
            (_, b'\r' | b'\n') => {
                ed.end();
                println!();
                let len = ed.len;
                hist.add(&ed.line[..len]);
                return core::str::from_utf8(&ed.line[..len]).ok();
            }
            // End of input (Ctrl+D, or Shut down in the Neo menu): end
            // Neo DOS as ENDCLI does, whatever was typed on the line.
            (_, 0x04) => {
                println!();
                return Some("endcli");
            }
            // Ctrl+A and Ctrl+E: start and end of the line (as in bash).
            (_, 0x01) => _ = ed.home(),
            (_, 0x05) => _ = ed.end(),
            // Ctrl+X (AmigaDOS) and Ctrl+U: clear the line.
            (_, 0x18 | 0x15) => _ = ed.replace(b""),
            // From the desk (Ctrl+Y): the language or the keyboard was
            // switched, and a line that keeps it follows. The half-typed
            // line waits and is shown again after it.
            (_, 0x19) => {
                kept.0[..ed.len].copy_from_slice(&ed.line[..ed.len]);
                (kept.1, kept.2) = (ed.len, ed.len > 0);
                _ = ed.replace(b"");
            }
            // Ctrl+] from the desk (owner, 2026-12-27): a menu's line while
            // Neo DOS is put away; its answer goes to a message window.
            (_, 0x1D) => {
                _ = ed.replace(b"");
                deskmsg::QUIET.store(true, core::sync::atomic::Ordering::Relaxed);
            }
            // The desk was started again (round 101): say so, and show the
            // line once more.
            (_, state::DESK_BACK) => {
                println!(
                    "{}",
                    tr(
                        "Radna površina je stala, pa je pokrenuta ponovo. Programi i ono što je u njima su ostali. HANGS kaže zašto.",
                        "The desk had stopped, so it was started again. The programs and what is in them stayed. HANGS says why."
                    )
                );
                show_prompt(state::CURRENT.load(core::sync::atomic::Ordering::Relaxed));
                print!("{}", ed.text(0, ed.len));
                ed.cur = ed.len;
            }
            // Ctrl+C: the AmigaDOS break; the line is dropped.
            (_, 0x03) => {
                ed.end();
                println!(" ***Break");
                return Some("");
            }
            (_, 0x08 | 0x7F) => {
                if ed.left() {
                    ed.delete();
                }
            }
            // Tab (step 980): the command's name completed, in Serbian and
            // English alike; a second Tab lists what fits.
            (_, 0x09) => {
                ed.end();
                let typed = ed.text(0, ed.len);
                if typed.contains(' ') || typed.is_empty() {
                    continue;
                }
                let mut word = [0u8; 32];
                let n = typed.len().min(32);
                word[..n].copy_from_slice(&typed.as_bytes()[..n]);
                let typed = core::str::from_utf8(&word[..n]).unwrap_or("");
                let mut list = [""; 24];
                let fits = complete(typed, &mut list);
                match fits {
                    0 => {}
                    1 => {
                        let mut done = [0u8; 34];
                        let c = list[0];
                        done[..c.len()].copy_from_slice(c.as_bytes());
                        done[c.len()] = b' ';
                        ed.replace(&done[..c.len() + 1]);
                    }
                    _ => {
                        let common = common_start(&list[..fits.min(24)]);
                        if common.len() > typed.len() {
                            let mut done = [0u8; 32];
                            done[..common.len()].copy_from_slice(common.as_bytes());
                            ed.replace(&done[..common.len()]);
                        } else {
                            println!();
                            for c in list.iter().take(fits.min(24)) {
                                print!("{} ", c);
                            }
                            if fits > 24 {
                                print!("…");
                            }
                            println!();
                            print!("> {}", typed);
                        }
                    }
                }
            }
            // Ctrl+R (step 1243): the next older line that holds what was
            // typed before the first Ctrl+R.
            (_, 0x12) => {
                if back == 0 {
                    draft.0[..ed.len].copy_from_slice(&ed.line[..ed.len]);
                    draft.1 = ed.len;
                }
                let needle = &draft.0[..draft.1];
                let found = (back + 1..=hist.count).find(|&k| {
                    let l = hist.get(k);
                    needle.is_empty()
                        || l.len() >= needle.len() && l.windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle))
                });
                if let Some(k) = found {
                    back = k;
                    ed.replace(hist.get(k));
                }
            }
            (_, 0x20..=0x7E) => ed.insert(&[b]),
            (_, 0x80..=0xF4) => {
                if b & 0xC0 != 0x80 {
                    have = 0; // A new letter begins; drop an unfinished one.
                }
                if have < 4 {
                    part[have] = b;
                    have += 1;
                }
                if core::str::from_utf8(&part[..have]).is_ok() {
                    ed.insert(&part[..have]);
                    have = 0;
                }
            }
            _ => {}
        }
    }
}

/// Step 980: the command names starting with `typed` (any case), the
/// Serbian and the English ones together; how many there are.
/// Inspired by: Tab completion of tcsh (1981) and the AmigaOS 4 Shell
/// (2006).
fn complete(typed: &str, out: &mut [&'static str; 24]) -> usize {
    let mut n = 0;
    for c in COMMANDS {
        if c.len() >= typed.len() && c.as_bytes()[..typed.len()].eq_ignore_ascii_case(typed.as_bytes()) {
            if n < out.len() {
                out[n] = c;
            }
            n += 1;
        }
    }
    n
}

/// What the names have in common at their start.
fn common_start<'a>(names: &[&'a str]) -> &'a str {
    let Some(first) = names.first() else { return "" };
    let mut k = first.len();
    for n in &names[1..] {
        k = k.min(first.bytes().zip(n.bytes()).take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count());
    }
    &first[..k]
}

/// The line being typed and the cursor in it (byte offsets, always at the
/// start of a letter). The screen follows each change: 0x08 moves the
/// cursor left without erasing, on the serial line and in the terminal.
struct Editor<'a> {
    line: &'a mut [u8; LINE_MAX],
    len: usize,
    cur: usize,
}

/// The last lines typed, newest last, in a ring.
struct History {
    lines: [[u8; LINE_MAX]; HISTORY],
    lens: [usize; HISTORY],
    /// How many lines it holds (at most HISTORY) and where the next goes.
    count: usize,
    next: usize,
    /// Step 1243: how many of the oldest lines came from the last session
    /// (the arrows and Ctrl+R see them; HISTORY and !n count this one's).
    loaded: usize,
}

const HISTORY: usize = 16;
/// Step 1243: where the history waits between sessions.
const HISTORY_FILE: &str = "DH0:system/history.list";

impl History {
    /// Keeps a line, unless it is empty or the same as the last one.
    fn add(&mut self, line: &[u8]) {
        if line.iter().all(|&b| b == b' ') || (self.count > 0 && self.get(1) == line) {
            return;
        }
        state::remember_line(line);
        if self.count == HISTORY && self.loaded > 0 {
            self.loaded -= 1; // The oldest, a loaded line, gives way.
        }
        self.lines[self.next][..line.len()].copy_from_slice(line);
        self.lens[self.next] = line.len();
        self.next = (self.next + 1) % HISTORY;
        self.count = (self.count + 1).min(HISTORY);
    }

    /// Step 1243: the lines kept in DH0:system/history.list, oldest first, so
    /// that the arrows and Ctrl+R find them after a restart.
    fn load(&mut self, shell: &Shell) {
        let mut b = [0u8; HISTORY * (LINE_MAX + 1)];
        let Some(n) = shell.read_all(HISTORY_FILE, &mut b) else { return };
        let text = core::str::from_utf8(&b[..n]).unwrap_or("");
        for l in text.lines().filter(|l| !l.is_empty() && l.len() <= LINE_MAX) {
            let i = self.next;
            self.lines[i][..l.len()].copy_from_slice(l.as_bytes());
            self.lens[i] = l.len();
            self.next = (self.next + 1) % HISTORY;
            self.count = (self.count + 1).min(HISTORY);
        }
        self.loaded = self.count;
    }

    /// The lines typed in this session (HISTORY and !n number these).
    fn session(&self) -> usize {
        self.count - self.loaded
    }

    fn save(&self, shell: &Shell) {
        let mut b = [0u8; HISTORY * (LINE_MAX + 1)];
        let mut n = 0;
        for back in (1..=self.count).rev() {
            let l = self.get(back);
            b[n..n + l.len()].copy_from_slice(l);
            n += l.len();
            b[n] = b'\n';
            n += 1;
        }
        shell.put_quiet(HISTORY_FILE, &b[..n]);
    }

    /// The line `back` steps back: 1 is the last one typed.
    fn get(&self, back: usize) -> &[u8] {
        let i = (self.next + HISTORY - back) % HISTORY;
        &self.lines[i][..self.lens[i]]
    }
}

impl Editor<'_> {
    /// Shows `text` in place of the whole line, cursor at its end.
    fn replace(&mut self, text: &[u8]) {
        let old = self.text(0, self.len).chars().count();
        self.home();
        self.line[..text.len()].copy_from_slice(text);
        self.len = text.len();
        let new = self.text(0, self.len);
        print!("{}", new);
        let extra = old.saturating_sub(new.chars().count());
        for _ in 0..extra {
            print!(" ");
        }
        Self::back(extra);
        self.cur = self.len;
    }

    fn text(&self, from: usize, to: usize) -> &str {
        core::str::from_utf8(&self.line[from..to]).unwrap_or("")
    }

    fn back(n: usize) {
        for _ in 0..n {
            print!("\x08");
        }
    }

    /// Where the letter at `at` ends.
    fn next(&self, at: usize) -> usize {
        let mut i = at + 1;
        while i < self.len && self.line[i] & 0xC0 == 0x80 {
            i += 1;
        }
        i
    }

    /// Prints from the cursor to the end, `erase` blanks after it, and
    /// moves back to the cursor.
    fn redraw_tail(&self, erase: usize) {
        let tail = self.text(self.cur, self.len);
        print!("{}", tail);
        for _ in 0..erase {
            print!(" ");
        }
        Self::back(tail.chars().count() + erase);
    }

    fn insert(&mut self, bytes: &[u8]) {
        let n = bytes.len();
        if self.len + n > LINE_MAX {
            return;
        }
        self.line.copy_within(self.cur..self.len, self.cur + n);
        self.line[self.cur..self.cur + n].copy_from_slice(bytes);
        self.len += n;
        print!("{}", self.text(self.cur, self.cur + n));
        self.cur += n;
        self.redraw_tail(0);
    }

    fn left(&mut self) -> bool {
        if self.cur == 0 {
            return false;
        }
        self.cur -= 1;
        while self.cur > 0 && self.line[self.cur] & 0xC0 == 0x80 {
            self.cur -= 1;
        }
        Self::back(1);
        true
    }

    fn right(&mut self) {
        if self.cur < self.len {
            let next = self.next(self.cur);
            print!("{}", self.text(self.cur, next));
            self.cur = next;
        }
    }

    fn home(&mut self) {
        Self::back(self.text(0, self.cur).chars().count());
        self.cur = 0;
    }

    fn end(&mut self) {
        print!("{}", self.text(self.cur, self.len));
        self.cur = self.len;
    }

    fn delete(&mut self) {
        if self.cur < self.len {
            let next = self.next(self.cur);
            self.line.copy_within(next..self.len, self.cur);
            self.len -= next - self.cur;
            self.redraw_tail(1);
        }
    }
}

/// What `put` sends the system: the name and then the contents.
const PUT_BUF_LEN: usize = 48 * 1024;

/// A file too big for that buffer goes through memory of its own (step
/// 1660).
fn put_large(v: usize, path: &str, parts: &[&[u8]]) -> Result<(), Error> {
    let total: usize = parts.iter().map(|p| p.len()).sum();
    let Some(mut all) = quillpics::Moment::new(path.len() + total) else { return Err(Error::Other(neo_rt::ERR_FULL)) };
    all[..path.len()].copy_from_slice(path.as_bytes());
    let mut at = path.len();
    for p in parts {
        all[at..at + p.len()].copy_from_slice(p);
        at += p.len();
    }
    neo_rt::put(VOLUMES[v].1, &all[..at], path.len()).map(|_| ())
}

static mut PUT_BUF: [u8; PUT_BUF_LEN] = [0; PUT_BUF_LEN];
/// The startup sequence on the disk, run when Neo DOS starts.
const STARTUP: &str = "s/startup-sequence";
/// Where SAVECFG keeps the aliases, variables and prompt; run after the startup sequence.
const USER_STARTUP: &str = "s/user-startup";
/// Scripts (EXECUTE) and the old contents ECHO >> adds to.
const SCRIPT_LEN: usize = 4096;
static mut SCRIPT_BUF: [u8; SCRIPT_LEN] = [0; SCRIPT_LEN];
const ECHO_OLD: usize = 8192;
static mut COPY_BUF: [u8; COPY_LEN] = [0; COPY_LEN];
static mut OLD_BUF: [u8; ECHO_OLD] = [0; ECHO_OLD];
/// Largest file COPY handles in its small buffer.
const COPY_LEN: usize = 32 * 1024;
/// Largest file COPY handles at all (screen recordings to a stick).
const BIG_LEN: usize = 4 * 1024 * 1024;
/// The largest file COPY takes: the system writes 16 MiB in one go, the
/// name with it.
const COPY_MOST: usize = 16 * 1024 * 1024 - 4096;
static mut BIG_BUF: [u8; BIG_LEN + 256] = [0; BIG_LEN + 256];
/// The prompt text set by PROMPT (empty: the plain `VOL:> `).
const PROMPT_LEN: usize = 40;
static mut PROMPT_TEXT: ([u8; PROMPT_LEN], usize) = ([0; PROMPT_LEN], 0);
/// Most folders TREE shows, and the longest folder name.
const TREE_DIRS: usize = 24;
const TREE_NAME: usize = 48;
static mut TREE_TABLE: [([u8; TREE_NAME], u8); TREE_DIRS] = [([0; TREE_NAME], 0); TREE_DIRS];
/// Room for the text REPLACE builds.
const REPL_LEN: usize = 40 * 1024;
static mut REPL_BUF: [u8; REPL_LEN] = [0; REPL_LEN];
/// Most lines SORT sorts.
const SORT_LINES: usize = 512;
static mut SORT_INDEX: [(u16, u16); SORT_LINES] = [(0, 0); SORT_LINES];

struct Shell {
    /// Index into VOLUMES of the current volume.
    current: usize,
    /// The last program the system stopped, for GURU AGAIN.
    stopped: [u8; 32],
    stopped_len: usize,
    /// GURU OFF: a stopped program gets one line, not the Grim Reaper box.
    reaper_quiet: bool,
}

/// A volume is there when it can be listed (DH0: needs a disk).
pub(crate) fn present(dir: Handle) -> bool {
    let mut name = [0u8; 1];
    !matches!(neo_rt::list(dir, 0, &mut name), Err(Error::BadHandle))
}

pub(crate) fn close_after<T>(h: Handle, r: T) -> T {
    let _ = neo_rt::close(h);
    r
}

impl Shell {
    /// A shell that only looks at files (a lesson's check).
    fn fresh() -> Shell {
        Shell { current: 0, stopped: [0; 32], stopped_len: 0, reaper_quiet: true }
    }

    /// Splits `DH0:bin/crash` into the volume's handle and the path.
    fn resolve<'a>(&self, name: &'a str) -> Option<(usize, &'a str)> {
        match name.split_once(':') {
            Some((vol, path)) => {
                let v = VOLUMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(vol)).or_else(|| by_label(vol))?;
                present(VOLUMES[v].1).then_some((v, path))
            }
            None => Some((self.current, name)),
        }
    }

    fn dir(&self, arg: &str) {
        // DIR [volume:] [pattern]: the pattern may have * and ?.
        let (first, second) = match arg.split_once(' ') {
            Some((a, b)) => (a, b.trim()),
            None => (arg, ""),
        };
        let Some((v, path)) = self.resolve(first) else {
            println!("{}: no such volume", first.trim_end_matches(':'));
            return;
        };
        let pattern = if second.is_empty() { path } else { second };
        let dir = VOLUMES[v].1;
        let mut name = [0u8; 100];
        let (mut index, mut shown_count) = (0, 0);
        // File notes (step 764) show under their file.
        notes::load();
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("?");
            // `DIR TEMP:` is `DIR RAM:t/`: a pattern that ends with `/` is a folder.
            let in_folder = pattern.ends_with('/') && shown.starts_with(pattern);
            if !pattern.is_empty() && !in_folder && !wild_match(pattern.as_bytes(), shown.as_bytes()) {
                continue;
            }
            shown_count += 1;
            let size = neo_rt::open(dir, shown).and_then(|f| close_after(f, neo_rt::file_size(f)));
            match size {
                Ok(size) => match neo_rt::file_time(dir, shown) {
                    Ok(t) if t > 0 => {
                        let (y, mo, d, h, mi, _) = from_unix(local_time(t));
                        println!("  {:<24} {:>8} bytes  {:04}-{:02}-{:02} {:02}:{:02}", shown, size, y, mo, d, h, mi)
                    }
                    _ => println!("  {:<24} {:>8} bytes", shown, size),
                },
                Err(_) => println!("  {}", shown),
            }
            if let Some(note) = notes::note(v, shown) {
                println!("    : {}", note);
            }
        }
        if dos_lang() >= 2 {
            println!("{} {}: {}", tr("Fajlova na", ""), VOLUMES[v].0, shown_count);
        } else {
            println!("{} {} on {}:", shown_count, plural(shown_count, "file", "files"), VOLUMES[v].0);
        }
    }

    /// The folder handle and the path in it for a place like `DH0:Documents/`
    /// (the Room, step 798).
    pub(crate) fn place_dir<'a>(&self, place: &'a str) -> Option<(Handle, &'a str)> {
        let (v, path) = self.resolve(place)?;
        Some((VOLUMES[v].1, path))
    }

    pub(crate) fn open(&self, name: &str) -> Option<Handle> {
        let (v, path) = self.resolve(name)?;
        neo_rt::open(VOLUMES[v].1, path).ok()
    }

    fn type_file(&self, name: &str) {
        let Some(f) = self.open(name) else {
            no_file(name);
            // TEMP: and T: were turned into RAM:t/ before the command ran;
            // say so, so that T:name and TEMP:name read as the same place
            // (the owner's test of S-151b, 3.12.2026).
            if name.len() >= 6 && name.as_bytes()[..6].eq_ignore_ascii_case(b"ram:t/") {
                println!("  (TEMP: and T: are both RAM:t/; TEMP lists what is there)");
            }
            neo_rt::dijana_tip(neo_rt::TIP_NO_FILE);
            return;
        };
        let mut buf = [0u8; 256];
        let mut offset = 0;
        while let Ok(n @ 1..) = neo_rt::read(f, &mut buf, offset) {
            // A letter cut at the end of the block is read again with the
            // next one (Cyrillic and č take two bytes, step 374).
            let cut = utf8_cut(&buf[..n]);
            print_text(&buf[..n - cut], true);
            offset += (n - cut).max(1) as u64;
            if n - cut == 0 {
                print!(".");
            }
        }
        close_after(f, ());
    }

    /// Finds a program by its name as given, or under bin/.
    fn find_program(&self, name: &str) -> Option<Handle> {
        if let Some(f) = self.open(name) {
            return Some(f);
        }
        let (v, path) = self.resolve(name)?;
        let mut full = [0u8; LINE_MAX + 4];
        full[..4].copy_from_slice(b"bin/");
        full[4..4 + path.len()].copy_from_slice(path.as_bytes());
        let full = core::str::from_utf8(&full[..4 + path.len()]).ok()?;
        neo_rt::open(VOLUMES[v].1, full).ok()
    }

    fn run(&mut self, name: &str) {
        // `RUN prog &` (step 206): started in the background, as AmigaDOS
        // RUN did; TASKS shows it, BREAK <task> stops it.
        let (name, back) = match name.trim_end().strip_suffix('&') {
            Some(n) => (n.trim_end(), true),
            None => (name, false),
        };
        let Some(f) = self.find_program(name) else {
            match did_you_mean(name) {
                Some(c) => {
                    let mut up = [0u8; 24];
                    let up = &mut up[..c.len()];
                    up.copy_from_slice(c.as_bytes());
                    up.make_ascii_uppercase();
                    println!(
                        "{}: {} {}?",
                        name,
                        tr(
                            "nepoznata naredba ili program. Da li ste mislili",
                            "unknown command or program. Did you mean"
                        ),
                        core::str::from_utf8(up).unwrap_or(c)
                    );
                }
                None => println!("{}: {}", name, tr("nepoznata naredba ili program", "unknown command or program")),
            }
            scripts::set_rc(20);
            soundfont::moment("error");
            usable::happened("command");
            neo_rt::dijana_tip(neo_rt::TIP_UNKNOWN_COMMAND);
            return;
        };
        // Step 573: a program with its own look gets it while in front.
        let own_look = !back && looks::program_look(name);
        // Step 1187: GAMEMODE AUTO for a game.
        let game = !back && modes::game_before(name);
        let started = neo_rt::spawn(f, VOLUMES[self.current].1);
        if own_look && started.is_err() {
            looks::program_look_back();
        }
        match started {
            Ok(id) if back => println!(
                "[{} {}] {} ({})",
                tr("Zadatak", "Task"),
                id,
                name,
                tr("radi u pozadini; TASKS, BREAK", "runs in the background; TASKS, BREAK")
            ),
            Ok(id) => match neo_rt::wait(id) {
                Ok(STOPPED_CODE) => {
                    println!("{} was stopped by the system; Neo DOS carries on", name);
                    let n = name.len().min(self.stopped.len());
                    self.stopped[..n].copy_from_slice(&name.as_bytes()[..n]);
                    self.stopped_len = n;
                    if !self.reaper_quiet {
                        grim_reaper(false);
                        // Step 490: the Grim Reaper window on the desk too.
                        neo_rt::show_reaper(reaper_classic());
                    }
                    // Step 493: kept for the next start, shown once then.
                    keep_last_guru();
                    // Step 1177: the hit for RAM:hits.log.
                    steady::hit(self);
                    neo_rt::dijana_tip(neo_rt::TIP_PROGRAM_STOPPED);
                }
                Ok(0) => {}
                Ok(code) => {
                    println!("{} ended with code {}", name, code);
                    neo_rt::dijana_tip(neo_rt::TIP_PROGRAM_FAILED);
                }
                Err(_) => println!("{}: lost track of it", name),
            },
            Err(Error::Denied) => println!("{}: not a program", name),
            Err(e) => println!("{}: cannot start ({:?})", name, e),
        }
        if own_look {
            looks::program_look_back();
        }
        // Step 351: the program's ENV: temporaries go when it ends (a
        // program left in the background keeps them).
        if !back {
            bridges::tidy_after(name);
        }
        modes::game_after(game);
        close_after(f, ());
    }

    /// Why a write failed, in words.
    fn say_write_error(what: &str, e: Error) {
        match e {
            Error::Denied => {
                usable::happened("readonly");
                println!("{}: that volume is read only (or bin/ is kept)", what);
                if what.len() >= 5 && what.as_bytes()[..5].eq_ignore_ascii_case(b"boot:") {
                    println!("  BOOT: is the boot image. Write to the disk: WRITE DH0:name.txt text");
                }
            }
            Error::NotFound => no_file(what),
            Error::BadPointer => println!("{}: bad file name", what),
            Error::Other(neo_rt::ERR_FULL) => {
                usable::happened("full");
                println!("{}: no room on the disk, or too large", what)
            }
            Error::Other(neo_rt::ERR_DISK) => println!(
                "{}: {}",
                what,
                tr(
                    "disk nije odgovorio kako treba; fajl nije sačuvan. Probaj još jednom (BOOTLOG disk kaže zašto).",
                    "the disk did not answer as it should; the file is not saved. Try once more (BOOTLOG disk says why)."
                )
            ),
            e => println!("{}: cannot write ({:?})", what, e),
        }
    }

    /// Writes `data` as file `name` (may start with a volume).
    fn put(&self, name: &str, data: &[u8]) -> bool {
        self.put_parts(name, &[data])
    }

    /// The thumbnail of a picture by its full name (step 1433).
    fn picture(&self, name: &str) -> Option<&'static neo_gfx::thumb::Thumb> {
        let (v, path) = self.resolve(name)?;
        drawer::picture(VOLUMES[v].1, path)
    }

    /// Writes a small file without a word on the screen, and only where
    /// the volume can be written (steps 1243, 1205: kept on the side).
    fn put_quiet(&self, name: &str, data: &[u8]) -> bool {
        let Some((v, path)) = self.resolve(name) else { return false };
        if !writable(VOLUMES[v].1) {
            return false;
        }
        if path.len() + data.len() > PUT_BUF_LEN {
            return put_large(v, path, &[data]).is_ok();
        }
        // Safe: the one static buffer of this program; `data` never lies in it.
        let all = unsafe { &mut (&mut *core::ptr::addr_of_mut!(PUT_BUF))[..path.len() + data.len()] };
        all[..path.len()].copy_from_slice(path.as_bytes());
        all[path.len()..].copy_from_slice(data);
        neo_rt::put(VOLUMES[v].1, all, path.len()).is_ok()
    }

    /// Writes the parts, one after the other, as file `name`.
    fn put_parts(&self, name: &str, parts: &[&[u8]]) -> bool {
        let Some((mut v, path)) = self.resolve(name) else {
            println!("{}: no such volume", name);
            return false;
        };
        // A plain name while the current volume is read only (BOOT:, where
        // Neo DOS starts) goes to DH0: when that can be written: the
        // real-PC report of 29 November 2026 found WRITE test.txt refused.
        if !name.contains(':') && !writable(VOLUMES[v].1) {
            if let Some(d) = VOLUMES.iter().position(|(_, h)| *h != VOLUMES[v].1 && writable(*h)) {
                println!("({}: is read only, so this goes to {}:{})", VOLUMES[v].0, VOLUMES[d].0, path);
                v = d;
            }
        }
        let total: usize = parts.iter().map(|p| p.len()).sum();
        if path.len() + total > PUT_BUF_LEN {
            return match put_large(v, path, parts) {
                Ok(()) => true,
                Err(e) => {
                    Shell::say_write_error(name, e);
                    false
                }
            };
        }
        // The name and then the contents, in one buffer for the system.
        // Safe: the one static buffer of this program. The parts never lie in it.
        let all = unsafe { &mut (&mut *core::ptr::addr_of_mut!(PUT_BUF))[..path.len() + total] };
        all[..path.len()].copy_from_slice(path.as_bytes());
        let mut at = path.len();
        for p in parts {
            all[at..at + p.len()].copy_from_slice(p);
            at += p.len();
        }
        match neo_rt::put(VOLUMES[v].1, all, path.len()) {
            Ok(_) => true,
            Err(e) => {
                Self::say_write_error(name, e);
                false
            }
        }
    }

    /// REPLACE <file> <old> <new>: every `old` in a text file becomes `new`
    /// (single words; the file is written again).
    fn replace(&self, arg: &str) {
        let mut words = arg.split(' ').filter(|w| !w.is_empty());
        let (Some(name), Some(old), Some(new), None) = (words.next(), words.next(), words.next(), words.next()) else {
            println!("REPLACE <file> <old word> <new word>");
            return;
        };
        // Safe: the static buffers of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let out = unsafe { &mut *core::ptr::addr_of_mut!(REPL_BUF) };
        let Some(got) = self.read_all(name, data) else {
            no_file(name);
            return;
        };
        if got == COPY_LEN {
            println!("{}: too large for REPLACE (32 KiB at most)", name);
            return;
        }
        let (old, new) = (old.as_bytes(), new.as_bytes());
        let (mut i, mut n, mut count) = (0, 0, 0);
        while i < got {
            let (piece, skip): (&[u8], usize) = if data[i..got].starts_with(old) {
                count += 1;
                (new, old.len())
            } else {
                (&data[i..i + 1], 1)
            };
            if n + piece.len() > REPL_LEN {
                println!("{}: the result is too large", name);
                return;
            }
            out[n..n + piece.len()].copy_from_slice(piece);
            n += piece.len();
            i += skip;
        }
        if count > 0 && self.put(name, &out[..n]) {
            println!("{} {} {} {}", tr("Zamenjeno", "Replaced"), count, tr("puta u", "times in"), name);
        } else if count == 0 {
            println!("{}: nothing to replace", name);
        }
    }

    /// TREE [vol:] [pattern]: the files grouped by the folder in their names
    /// (`notes/hello.txt` is in `notes/`), with sizes.
    fn tree(&self, arg: &str) {
        let (first, second) = match arg.split_once(' ') {
            Some((a, b)) => (a, b.trim()),
            None => (arg, ""),
        };
        let Some((v, path)) = self.resolve(first) else {
            println!("{}: no such volume", first.trim_end_matches(':'));
            return;
        };
        let pattern = if second.is_empty() { path } else { second };
        let dir = VOLUMES[v].1;
        // Safe: the one static table of this program.
        let table = unsafe { &mut *core::ptr::addr_of_mut!(TREE_TABLE) };
        let folder_of = |name: &[u8]| -> usize { name.iter().rposition(|&b| b == b'/').map_or(0, |p| p + 1) };
        // The folders, in the order the files show them (len 0 is the top, found first).
        let mut folders = 0;
        let mut name = [0u8; 100];
        let (mut index, mut files) = (0, 0);
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            let file = &name[..n.min(name.len())];
            if !pattern.is_empty() && !wild_match(pattern.as_bytes(), file) {
                continue;
            }
            files += 1;
            let f = &file[..folder_of(file).min(TREE_NAME)];
            let known = table[..folders].iter().any(|(d, l)| &d[..*l as usize] == f);
            if !known && folders < TREE_DIRS {
                table[folders].0[..f.len()].copy_from_slice(f);
                table[folders].1 = f.len() as u8;
                folders += 1;
            }
        }
        for k in 0..folders {
            let (d, l) = (table[k].0, table[k].1 as usize);
            let d = &d[..l];
            println!("{}:{}", VOLUMES[v].0, core::str::from_utf8(d).unwrap_or("?"));
            let mut index = 0;
            while let Ok(n) = neo_rt::list(dir, index, &mut name) {
                index += 1;
                let file = &name[..n.min(name.len())];
                if (!pattern.is_empty() && !wild_match(pattern.as_bytes(), file)) || file.len() < l || &file[..l] != d {
                    continue;
                }
                let rest = &file[l..];
                if rest.contains(&b'/') && folder_of(file) != l {
                    continue; // belongs to a deeper folder shown on its own
                }
                let shown = core::str::from_utf8(file).unwrap_or("?");
                let size = neo_rt::open(dir, shown).and_then(|f| close_after(f, neo_rt::file_size(f))).unwrap_or(0);
                println!("  {:<24} {:>8} bytes", core::str::from_utf8(rest).unwrap_or("?"), size);
            }
        }
        println!(
            "{} {} in {} {} on {}:",
            files,
            plural(files, "file", "files"),
            folders,
            plural(folders, "folder", "folders"),
            VOLUMES[v].0
        );
    }

    /// TOUCH <file>: makes an empty file, or writes an old one again so that
    /// its date is now (files over 32 KiB are left alone).
    fn touch(&self, arg: &str) {
        if arg.is_empty() {
            println!("TOUCH <file>");
            return;
        }
        // Safe: the one static buffer of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        match self.read_all(arg, data) {
            None => {
                if self.put(arg, b"") {
                    println!("{} {}", tr("Napravljen", "Made"), arg);
                }
            }
            Some(n) if n < COPY_LEN => {
                if self.put(arg, &data[..n]) {
                    println!("{} {}", tr("Dodirnuto:", "Touched"), arg);
                }
            }
            Some(_) => println!("{}: too large to touch (32 KiB at most)", arg),
        }
    }

    fn write(&self, arg: &str) {
        match arg.split_once(' ') {
            Some((name, text)) => {
                if self.put(name, text.trim().as_bytes()) {
                    println!(
                        "{} {} {} {}",
                        tr("Upisano", "Wrote"),
                        text.trim().len(),
                        tr("bajtova u", "bytes to"),
                        name
                    );
                }
            }
            None => println!("WRITE <file> <text>"),
        }
    }

    /// COPY with `*` or `?` in the source: every matching file goes to the
    /// place `to`, which must end with `:` or `/` (a volume or a folder).
    fn copy_many(&self, from: &str, to: &str, remove: bool) {
        if !(to.ends_with(':') || to.ends_with('/')) {
            println!(
                "{} with a pattern needs a place that ends with : or /, such as dh0:backup/",
                if remove { "MOVE" } else { "COPY" }
            );
            return;
        }
        let Some((v, pattern)) = self.resolve(from) else {
            println!("{}: no such volume", from);
            return;
        };
        let dir = VOLUMES[v].1;
        let (mut index, mut copied, mut skipped) = (0, 0, 0);
        let mut name = [0u8; 100];
        // Only the files there now: the copies made on the way are not looked at.
        let mut total = 0;
        while neo_rt::list(dir, total, &mut name).is_ok() {
            total += 1;
        }
        // Step 1471: many files are a tone that rises to the end.
        let mut wanted = 0;
        for k in 0..total {
            if let Ok(n) = neo_rt::list(dir, k, &mut name) {
                wanted += wild_match(pattern.as_bytes(), &name[..n.min(name.len())]) as u64;
            }
        }
        let mut rising = ambient::Rising::new();
        while index < total {
            let Ok(n) = neo_rt::list(dir, index, &mut name) else { break };
            index += 1;
            let file = &name[..n.min(name.len())];
            if !wild_match(pattern.as_bytes(), file) {
                continue;
            }
            if remove && file.starts_with(b"envarc/") {
                // MOVE leaves the kept settings where they are.
                skipped += 1;
                continue;
            }
            let mut src = [0u8; 8 + 100];
            let mut dst = [0u8; LINE_MAX + 100];
            let (prefix, vol) = (VOLUMES[v].0.as_bytes(), b":");
            let mut a = 0;
            for part in [prefix, vol, file] {
                src[a..a + part.len()].copy_from_slice(part);
                a += part.len();
            }
            let mut b = 0;
            // The copy keeps the name without its folder.
            let base = &file[file.iter().rposition(|&c| c == b'/').map_or(0, |p| p + 1)..];
            for part in [to.as_bytes(), base] {
                if b + part.len() > dst.len() {
                    println!("{}: the name is too long", to);
                    return;
                }
                dst[b..b + part.len()].copy_from_slice(part);
                b += part.len();
            }
            let (Ok(src), Ok(dst)) = (core::str::from_utf8(&src[..a]), core::str::from_utf8(&dst[..b])) else {
                continue;
            };
            if self.open(dst).map(|f| close_after(f, ())).is_some() {
                println!("{}: already there, left alone", dst);
                skipped += 1;
                continue;
            }
            if self.copy_files(src, dst) {
                copied += 1;
                rising.at(copied as u64, wanted);
                if remove {
                    // The list shrinks by the file taken out.
                    if neo_rt::remove(dir, src.split_once(':').map_or(src, |(_, p)| p)).is_ok() {
                        index -= 1;
                        total -= 1;
                    }
                }
            }
        }
        let _ = skipped;
        if let Some((k, _)) = self.resolve(to).filter(|_| copied > 0) {
            ambient::disk_state(VOLUMES[k].0, VOLUMES[k].1);
        }
        println!("{} {} {}.", copied, plural(copied, "file", "files"), if remove { "moved" } else { "copied" });
    }

    /// MOVE <pattern> <place>: COPY, then each file is taken from where it was.
    fn move_files(&self, arg: &str) {
        match arg.split_once(' ') {
            Some((from, to)) if from.contains('*') || from.contains('?') => self.copy_many(from, to.trim(), true),
            Some(_) => self.rename(arg),
            None => println!("MOVE <pattern> <place>, or MOVE <from> <to> for one file"),
        }
    }

    fn copy(&self, arg: &str) {
        match arg.split_once(' ') {
            Some((from, to)) if from.contains('*') || from.contains('?') => self.copy_many(from, to.trim(), false),
            Some((from, to)) => {
                self.copy_files(from, to.trim());
            }
            None => println!("COPY <from> <to>"),
        }
    }

    fn copy_files(&self, from: &str, to: &str) -> bool {
        self.copy_quiet(from, to, false)
    }

    /// Copies a file; `quiet` leaves out the messages (Dijana's Bin uses it).
    fn copy_quiet(&self, from: &str, to: &str, quiet: bool) -> bool {
        let Some(f) = self.open(from) else {
            if !quiet {
                no_file(from);
            }
            return false;
        };
        // Not on the stack: a script runs commands inside commands.
        // Safe: the one static buffer of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let mut n = 0;
        while n < COPY_LEN {
            match neo_rt::read(f, &mut data[n..], n as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        let size = neo_rt::file_size(f).unwrap_or(0);
        if size > n as u64 {
            // Larger files (screen recordings for a USB stick, step 527) go
            // through the big buffer, and over 4 MiB (round 101) through
            // memory of their own.
            let ok = self.copy_big(f, size as usize, to, quiet);
            if size as usize > BIG_LEN {
                printing::let_go(3);
            }
            close_after(f, ());
            if !ok && !quiet && size as usize > COPY_MOST {
                println!("{}: too large for COPY ({} bytes at most)", from, COPY_MOST);
            }
            return ok;
        }
        close_after(f, ());
        if self.put(to, &data[..n]) {
            if !quiet {
                println!("{} {} {} {}", tr("Kopirano", "Copied"), n, tr("bajtova u", "bytes to"), to);
            }
            return true;
        }
        false
    }

    /// COPY of a file over 32 KiB: read straight after the name in the big
    /// buffer and handed to the system in one go.
    fn copy_big(&self, f: Handle, size: usize, to: &str, quiet: bool) -> bool {
        let Some((v, path)) = self.resolve(to) else {
            println!("{}: no such volume", to);
            return false;
        };
        if size > COPY_MOST {
            return false;
        }
        let all = if size <= BIG_LEN {
            // Safe: the one big buffer of this program, used only here.
            unsafe { &mut (&mut *core::ptr::addr_of_mut!(BIG_BUF))[..path.len() + size] }
        } else {
            let Some(own) = printing::block(3, path.len() + size) else {
                println!("{}: {}", to, tr("nema dovoljno slobodne memorije", "not enough free memory"));
                return false;
            };
            &mut own[..path.len() + size]
        };
        all[..path.len()].copy_from_slice(path.as_bytes());
        let mut n = 0;
        while n < size {
            match neo_rt::read(f, &mut all[path.len() + n..], n as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        if n < size {
            println!("{}: could not be read whole", to);
            return false;
        }
        match neo_rt::put(VOLUMES[v].1, all, path.len()) {
            Ok(_) => {
                if !quiet {
                    println!("{} {} {} {}", tr("Kopirano", "Copied"), n, tr("bajtova u", "bytes to"), to);
                }
                true
            }
            Err(e) => {
                Self::say_write_error(to, e);
                false
            }
        }
    }

    /// Reads the file `name` into `buf` (as much as fits); None when it
    /// cannot be opened.
    fn read_all(&self, name: &str, buf: &mut [u8]) -> Option<usize> {
        let f = self.open(name)?;
        let mut got = 0;
        while got < buf.len() {
            match neo_rt::read(f, &mut buf[got..], got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        close_after(f, ());
        Some(got)
    }

    /// Reads a text file into the shared buffer; shows an error and returns
    /// None when it is missing. A final newline is dropped.
    fn read_text(&self, name: &str) -> Option<&'static [u8]> {
        // Safe: the one static buffer of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let Some(got) = self.read_all(name, data) else {
            no_file(name);
            return None;
        };
        let mut data = &data[..got];
        if data.ends_with(b"\n") {
            data = &data[..data.len() - 1];
        }
        Some(data)
    }

    /// TAC <file>: the lines of a file, last first (the first 512 lines).
    fn tac(&self, arg: &str) {
        if arg.is_empty() {
            println!("TAC <file>");
            return;
        }
        let Some(data) = self.read_text(arg) else { return };
        let index = unsafe { &mut *core::ptr::addr_of_mut!(SORT_INDEX) };
        let (mut count, mut start) = (0, 0);
        for (i, &b) in data.iter().chain(core::iter::once(&b'\n')).enumerate() {
            if b == b'\n' {
                if count == SORT_LINES {
                    println!("(only the first {} lines are shown)", SORT_LINES);
                    break;
                }
                index[count] = (start as u16, i as u16);
                count += 1;
                start = i + 1;
            }
        }
        for &(a, b) in index[..count].iter().rev() {
            show_line(&data[a as usize..b as usize]);
        }
    }

    /// NUMBER <file>: the lines of a file with their numbers.
    fn number(&self, arg: &str) {
        if arg.is_empty() {
            println!("NUMBER <file>");
            return;
        }
        let Some(data) = self.read_text(arg) else { return };
        for (i, line) in data.split(|&b| b == b'\n').enumerate() {
            print!("{:>4}  ", i + 1);
            show_line(line);
        }
    }

    /// UNIQ <file>: the lines of a file, without a line that repeats the
    /// one before it.
    fn uniq(&self, arg: &str) {
        if arg.is_empty() {
            println!("UNIQ <file>");
            return;
        }
        let Some(data) = self.read_text(arg) else { return };
        let mut last: Option<&[u8]> = None;
        for line in data.split(|&b| b == b'\n') {
            if last != Some(line) {
                show_line(line);
            }
            last = Some(line);
        }
    }

    /// HEXDUMP <file> [n]: the first n bytes (64 by default, at most 512),
    /// sixteen to a row, as numbers and as letters.
    fn hexdump(&self, arg: &str) {
        let (name, count) = match arg.split_once(' ') {
            Some((f, n)) => (f, n.trim().parse::<usize>().unwrap_or(64)),
            None => (arg, 64),
        };
        if name.is_empty() {
            println!("HEXDUMP <file> [bytes]");
            return;
        }
        let mut buf = [0u8; 512];
        let want = count.min(buf.len());
        let Some(f) = self.open(name) else {
            no_file(name);
            return;
        };
        let got = neo_rt::read(f, &mut buf[..want], 0).unwrap_or(0);
        close_after(f, ());
        for (row, bytes) in buf[..got].chunks(16).enumerate() {
            print!("{:08x} ", row * 16);
            for i in 0..16 {
                match bytes.get(i) {
                    Some(b) => print!(" {:02x}", b),
                    None => print!("   "),
                }
            }
            print!("  |");
            for &c in bytes {
                print!("{}", if (0x20..0x7F).contains(&c) { c as char } else { '.' });
            }
            println!("|");
        }
    }

    /// SORT <file>: the lines of a text file in order (first 512 lines).
    fn sort(&self, arg: &str) {
        if arg.is_empty() {
            println!("SORT <file>");
            return;
        }
        // Safe: the static buffers of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let index = unsafe { &mut *core::ptr::addr_of_mut!(SORT_INDEX) };
        let Some(got) = self.read_all(arg, data) else {
            no_file(arg);
            return;
        };
        let mut data = &data[..got];
        if data.ends_with(b"\n") {
            data = &data[..data.len() - 1];
        }
        let mut count = 0;
        let mut start = 0;
        for (i, &b) in data.iter().chain(core::iter::once(&b'\n')).enumerate() {
            if b == b'\n' {
                if count == SORT_LINES {
                    println!("(only the first {} lines are sorted)", SORT_LINES);
                    break;
                }
                index[count] = (start as u16, i as u16);
                count += 1;
                start = i + 1;
            }
        }
        let line = |e: (u16, u16)| &data[e.0 as usize..e.1 as usize];
        for i in 1..count {
            let mut j = i;
            while j > 0 && line(index[j - 1]) > line(index[j]) {
                index.swap(j - 1, j);
                j -= 1;
            }
        }
        for &e in &index[..count] {
            show_line(line(e));
        }
    }

    /// CMP <a> <b>: whether two files are the same, or where they differ.
    fn cmp(&self, arg: &str) {
        let Some((a, b)) = arg.split_once(' ') else {
            println!("CMP <file> <file>");
            return;
        };
        let b = b.trim();
        // Safe: the one static buffer of this program, in two halves.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let (da, db) = data.split_at_mut(COPY_LEN / 2);
        let Some(na) = self.read_all(a, da) else {
            no_file(a);
            return;
        };
        let Some(nb) = self.read_all(b, db) else {
            no_file(b);
            return;
        };
        let (da, db) = (&da[..na], &db[..nb]);
        match da.iter().zip(db.iter()).position(|(x, y)| x != y) {
            Some(at) => println!(
                "The files differ at byte {} (line {}).",
                at + 1,
                1 + da[..at].iter().filter(|&&c| c == b'\n').count()
            ),
            None if na != nb => println!(
                "{} {} {} {} {}.",
                tr("Fajlovi se razlikuju po veličini:", "The files differ in size:"),
                na,
                tr("i", "and"),
                nb,
                tr("bajtova", "bytes")
            ),
            None if na == COPY_LEN / 2 => println!("{}", tr("Prvih 16 KiB je isto.", "The first 16 KiB are the same.")),
            None => println!("{}", tr("Fajlovi su isti.", "The files are the same.")),
        }
    }

    /// FIND <part> [volume:]: the files whose names have a word in them.
    fn find(&self, arg: &str) {
        let (word, vol) = match arg.split_once(' ') {
            Some((w, v)) => (w, v.trim()),
            None => (arg, ""),
        };
        if word.is_empty() {
            println!("FIND <part of a name> [volume:]");
            return;
        }
        let Some((v, _)) = self.resolve(vol) else {
            println!("{}: no such volume", vol.trim_end_matches(':'));
            return;
        };
        let dir = VOLUMES[v].1;
        let (mut index, mut hits) = (0, 0);
        let mut name = [0u8; 100];
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            let shown = &name[..n.min(name.len())];
            if has_word(shown, word.as_bytes()) {
                println!("{}:{}", VOLUMES[v].0, core::str::from_utf8(shown).unwrap_or("?"));
                hits += 1;
            }
        }
        println!("{} of {} files on {}:", hits, index, VOLUMES[v].0);
    }

    /// WC <file>: lines, words and bytes of a file.
    fn wc(&self, arg: &str) {
        if arg.is_empty() {
            println!("WC <file>");
            return;
        }
        // Safe: the one static buffer of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let Some(got) = self.read_all(arg, data) else {
            no_file(arg);
            return;
        };
        let data = &data[..got];
        let lines = data.iter().filter(|&&b| b == b'\n').count();
        let words = data.split(|b| b.is_ascii_whitespace()).filter(|w| !w.is_empty()).count();
        let more = if got == COPY_LEN { " (only the first 32 KiB counted)" } else { "" };
        println!(
            "{} {}, {} {}, {} bytes{}",
            lines,
            plural(lines, "line", "lines"),
            words,
            plural(words, "word", "words"),
            got,
            more
        );
    }

    /// DU [vol:]: how many files and bytes a volume holds, and the biggest file.
    fn du(&self, arg: &str) {
        let Some((v, _)) = self.resolve(arg.trim()) else {
            println!("{}: no such volume", arg.trim().trim_end_matches(':'));
            return;
        };
        let dir = VOLUMES[v].1;
        let (mut index, mut total, mut big, mut big_at) = (0u64, 0u64, 0u64, 0u64);
        let mut name = [0u8; 100];
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("?");
            if let Ok(size) = neo_rt::open(dir, shown).and_then(|f| close_after(f, neo_rt::file_size(f))) {
                total += size;
                if size > big {
                    big = size;
                    big_at = index;
                }
            }
            index += 1;
        }
        println!("{} {}, {} bytes on {}:", index, plural(index as usize, "file", "files"), total, VOLUMES[v].0);
        if big > 0 {
            if let Ok(n) = neo_rt::list(dir, big_at, &mut name) {
                let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("?");
                println!("Biggest: {} ({} bytes)", shown, big);
            }
        }
    }

    /// NEWEST [vol:]: the file written last.
    fn newest(&self, arg: &str) {
        let Some((v, _)) = self.resolve(arg.trim()) else {
            println!("{}: no such volume", arg.trim().trim_end_matches(':'));
            return;
        };
        let dir = VOLUMES[v].1;
        let (mut index, mut best, mut best_at) = (0u64, 0u64, None);
        let mut name = [0u8; 100];
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("?");
            // Neo's own notes in system/ are not what the person wrote last.
            let own = shown.starts_with("system/");
            if let Ok(t) = neo_rt::file_time(dir, shown).map(|t| if own { 0 } else { t }) {
                if t > 0 && t >= best {
                    best = t;
                    best_at = Some(index);
                }
            }
            index += 1;
        }
        match best_at.and_then(|at| neo_rt::list(dir, at, &mut name).ok()) {
            Some(n) => {
                let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("?");
                let (y, mo, d, h, mi, _) = from_unix(local_time(best));
                println!("{} ({:04}-{:02}-{:02} {:02}:{:02})", shown, y, mo, d, h, mi);
            }
            None => println!("No file with a date on {}:", VOLUMES[v].0),
        }
    }

    /// CRC <file>: the CRC-32 of a file (the first 32 KiB), to compare copies.
    fn crc(&self, arg: &str) {
        if arg.is_empty() {
            println!("CRC <file>");
            return;
        }
        // Safe: the one static buffer of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let Some(got) = self.read_all(arg, data) else {
            no_file(arg);
            return;
        };
        let mut crc = 0xFFFF_FFFFu32;
        for &b in &data[..got] {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xEDB8_8320 & (0u32.wrapping_sub(crc & 1)));
            }
        }
        let more = if got == COPY_LEN { " (only the first 32 KiB)" } else { "" };
        println!("{:08x} {}{}", !crc, arg, more);
    }

    /// HEAD / TAIL <file> [n]: the first or last n lines (10 by default).
    fn head_tail(&self, arg: &str, tail: bool) {
        let (name, count) = match arg.split_once(' ') {
            Some((f, n)) => (f, n.trim().parse::<usize>().unwrap_or(10)),
            None => (arg, 10),
        };
        if name.is_empty() {
            println!("{} <file> [lines]", if tail { "TAIL" } else { "HEAD" });
            return;
        }
        let Some(f) = self.open(name) else {
            no_file(name);
            return;
        };
        // Safe: the one static buffer of this program.
        let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
        let mut got = 0;
        while got < COPY_LEN {
            match neo_rt::read(f, &mut data[got..], got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        close_after(f, ());
        let mut data = &data[..got];
        if data.ends_with(b"\n") {
            data = &data[..data.len() - 1];
        }
        let total = data.split(|&b| b == b'\n').count();
        let skip = if tail { total.saturating_sub(count) } else { 0 };
        let show = if tail { total - skip } else { count };
        for line in data.split(|&b| b == b'\n').skip(skip).take(show) {
            show_line(line);
        }
    }

    /// SEARCH <word> [volume:]: the lines of the text files that have the
    /// word (any case), as `file:line: text`. Programs (files with a zero
    /// byte) are skipped, and only the first 32 KiB of a file are read.
    fn search(&self, arg: &str) {
        let (word, vol) = match arg.split_once(' ') {
            Some((w, v)) => (w, v.trim()),
            None => (arg, ""),
        };
        if word.is_empty() {
            println!("SEARCH <word> [volume:]");
            return;
        }
        let Some((v, _)) = self.resolve(vol) else {
            println!("{}: no such volume", vol.trim_end_matches(':'));
            return;
        };
        let dir = VOLUMES[v].1;
        let (mut index, mut files, mut hits) = (0, 0, 0);
        let mut name = [0u8; 100];
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("?");
            // Neo's own notes (the history, recent work, start times) are
            // not the person's files: SEARCH passes them by.
            if shown.starts_with("system/") {
                continue;
            }
            let Ok(f) = neo_rt::open(dir, shown) else { continue };
            // Safe: the one static buffer of this program.
            let data = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
            let mut got = 0;
            while got < COPY_LEN {
                match neo_rt::read(f, &mut data[got..], got as u64) {
                    Ok(0) | Err(_) => break,
                    Ok(k) => got += k,
                }
            }
            close_after(f, ());
            let data = &data[..got];
            if data.contains(&0) {
                continue;
            }
            let mut found = false;
            for (number, line) in data.split(|&b| b == b'\n').enumerate() {
                if has_word(line, word.as_bytes()) {
                    let line = &line[..line.len().min(100)];
                    println!("{}:{}: {}", shown, number + 1, core::str::from_utf8(line).unwrap_or("?"));
                    hits += 1;
                    found = true;
                }
            }
            files += found as usize;
        }
        println!(
            "{} {} in {} {} on {}:",
            hits,
            plural(hits, "line", "lines"),
            files,
            plural(files, "file", "files"),
            VOLUMES[v].0
        );
    }

    /// RENAME <from> <to>: on the disk, a copy and then a delete.
    fn rename(&self, arg: &str) {
        let Some((from, to)) = arg.split_once(' ') else {
            println!("RENAME <from> <to>");
            return;
        };
        let (to, force) = strip_force(to.trim());
        let (Some((v1, p1)), Some((v2, _))) = (self.resolve(from), self.resolve(to)) else {
            println!("{}: no such volume", arg);
            return;
        };
        if is_envarc(p1) && !force {
            envarc_protected();
            return;
        }
        if v1 != v2 {
            println!(
                "{}",
                tr(
                    "RENAME radi samo na jednom disku; između diskova koristi COPY i DELETE",
                    "RENAME stays on one volume; use COPY and DELETE between volumes"
                )
            );
            return;
        }
        if self.open(to).map(|f| close_after(f, ())).is_some() {
            println!("{}: already there", to);
            return;
        }
        let Some(f) = self.open(from) else {
            no_file(from);
            return;
        };
        close_after(f, ());
        // COPY, then DELETE: if the copy fails the original stays.
        let before = neo_rt::volume_status(VOLUMES[v1].1).map(|r| r.0).unwrap_or(false);
        if !before {
            println!("{}: that volume is read only", from);
            return;
        }
        if self.copy_files(from, to) {
            match neo_rt::remove(VOLUMES[v1].1, p1) {
                Ok(()) => println!("{} {} {} {}", tr("Preimenovano", "Renamed"), from, tr("u", "to"), to),
                Err(e) => Self::say_write_error(from, e),
            }
        }
    }

    fn delete(&self, name: &str) {
        let (name, force) = strip_force(name);
        let Some((v, path)) = self.resolve(name) else {
            println!("{}: no such volume", name);
            return;
        };
        let wild = path.contains('*') || path.contains('?');
        if !wild && is_envarc(path) && !force {
            envarc_protected();
            return;
        }
        if wild {
            // Every file that fits. Each delete changes the list, so look again from the start.
            let dir = VOLUMES[v].1;
            let mut deleted = 0;
            let mut kept_back = false;
            'again: while deleted < 200 {
                let mut buf = [0u8; 100];
                let mut index = 0;
                while let Ok(n) = neo_rt::list(dir, index, &mut buf) {
                    index += 1;
                    let file = &buf[..n.min(buf.len())];
                    if !wild_match(path.as_bytes(), file) {
                        continue;
                    }
                    let Ok(file) = core::str::from_utf8(file) else { continue };
                    if is_envarc(file) && !force {
                        // A pattern never takes the kept settings.
                        if !kept_back {
                            println!("({} in ENVARC: left alone: it is protected)", file);
                        }
                        kept_back = true;
                        continue;
                    }
                    match neo_rt::remove(dir, file) {
                        Ok(()) => {
                            deleted += 1;
                            continue 'again;
                        }
                        Err(e) => {
                            Self::say_write_error(name, e);
                            break 'again;
                        }
                    }
                }
                break;
            }
            println!("{} {} deleted.", deleted, plural(deleted, "file", "files"));
            return;
        }
        // Dijana's Bin: on a disk that can be written, a deleted file first
        // goes to trash/ (RESTORE brings it back, EMPTYBIN deletes for good).
        let writable = neo_rt::volume_status(VOLUMES[v].1).map(|r| r.0).unwrap_or(false);
        let mut kept = false;
        if writable && !path.starts_with("trash/") && !path.starts_with("bin/") && path.len() <= 80 {
            if self.open(name).map(|f| close_after(f, ())).is_some() {
                let mut b = [0u8; 100];
                let to = bin_path(&mut b, VOLUMES[v].0, path);
                kept = self.copy_quiet(name, to, true);
            }
        }
        match neo_rt::remove(VOLUMES[v].1, path) {
            Ok(()) if kept => {
                println!(
                    "{} {}. {} {} {}",
                    tr("Obrisano:", "Deleted"),
                    name,
                    tr("Dijana ga je stavila u Korpu: RESTORE", "Dijana put it in the Bin: RESTORE"),
                    path,
                    tr("ga vraća.", "brings it back.")
                )
            }
            Ok(()) => println!("{} {}", tr("Obrisano:", "Deleted"), name),
            Err(e) => Self::say_write_error(name, e),
        }
    }

    /// The disk (DH0:) when it can be written, for the Bin commands.
    fn bin_volume(&self) -> Option<usize> {
        let v = DH0;
        let ok = present(VOLUMES[v].1) && neo_rt::volume_status(VOLUMES[v].1).map(|r| r.0).unwrap_or(false);
        if !ok {
            println!(
                "{}",
                tr("Nema diska za upis, pa nema ni Korpe.", "There is no disk to write to, so there is no Bin.")
            );
        }
        ok.then_some(v)
    }

    /// BIN: what Dijana keeps in the Bin (trash/ on DH0:).
    fn bin(&self) {
        let Some(v) = self.bin_volume() else { return };
        let dir = VOLUMES[v].1;
        let (mut name, mut index, mut count) = ([0u8; 100], 0, 0);
        while let Ok(n) = neo_rt::list(dir, index, &mut name) {
            index += 1;
            if let Some(rest) = name[..n.min(100)].strip_prefix(b"trash/") {
                println!("  {}", core::str::from_utf8(rest).unwrap_or("?"));
                count += 1;
            }
        }
        if count == 0 {
            println!("{}", tr("Korpa je prazna.", "The Bin is empty."));
        } else {
            println!(
                "{} {} in the Bin. RESTORE <name> brings one back, EMPTYBIN deletes them all.",
                count,
                plural(count, "file", "files")
            );
        }
    }

    /// RESTORE <name>: a file from the Bin back where it was.
    fn restore(&self, arg: &str) {
        let Some(v) = self.bin_volume() else { return };
        let name = arg.trim();
        if name.is_empty() || name.len() > 80 {
            println!("RESTORE <name> (BIN lists them)");
            return;
        }
        let mut a = [0u8; 100];
        let from = bin_path(&mut a, VOLUMES[v].0, name);
        let mut b = [0u8; 100];
        let to = vol_path(&mut b, VOLUMES[v].0, name);
        if self.open(to).map(|f| close_after(f, ())).is_some() {
            println!("{}: already there", to);
            return;
        }
        if self.open(from).map(|f| close_after(f, ())).is_none() {
            println!("{}: not in the Bin", name);
            return;
        }
        if self.copy_quiet(from, to, true) {
            let mut p = [0u8; 100];
            let inside = bin_path(&mut p, "", name);
            let inside = inside.trim_start_matches(':');
            match neo_rt::remove(VOLUMES[v].1, inside) {
                Ok(()) => println!("{} {}", tr("Vraćeno:", "Restored"), to),
                Err(e) => Self::say_write_error(to, e),
            }
        }
    }

    /// EMPTYBIN: deletes everything in the Bin for good.
    fn emptybin(&self) {
        let Some(v) = self.bin_volume() else { return };
        let dir = VOLUMES[v].1;
        let mut gone = 0;
        'again: while gone < 500 {
            let (mut name, mut index) = ([0u8; 100], 0);
            while let Ok(n) = neo_rt::list(dir, index, &mut name) {
                index += 1;
                let file = &name[..n.min(100)];
                if !file.starts_with(b"trash/") {
                    continue;
                }
                let Ok(file) = core::str::from_utf8(file) else { continue };
                if neo_rt::remove(dir, file).is_ok() {
                    gone += 1;
                    continue 'again;
                }
                break 'again;
            }
            break;
        }
        println!("Bin emptied: {} {} deleted for good.", gone, plural(gone, "file", "files"));
    }

    /// `ECHO text`, or `ECHO text > file` (replace) and `ECHO text >> file`
    /// (add a line): the way to make a script a line at a time.
    fn echo(&self, arg: &str) {
        let Some(at) = arg.find('>') else {
            println!("{}", arg);
            return;
        };
        let (text, rest) = arg.split_at(at);
        let (append, file) = match rest.strip_prefix(">>") {
            Some(f) => (true, f),
            None => (false, &rest[1..]),
        };
        let (text, file) = (text.trim(), file.trim());
        if file.is_empty() {
            println!("ECHO <text> > <file>");
            return;
        }
        let mut old = 0;
        if append {
            if let Some(f) = self.open(file) {
                while old < ECHO_OLD {
                    // Safe: the one static buffer of this program.
                    let buf = unsafe { &mut (&mut *core::ptr::addr_of_mut!(OLD_BUF))[old..] };
                    match neo_rt::read(f, buf, old as u64) {
                        Ok(0) | Err(_) => break,
                        Ok(k) => old += k,
                    }
                }
                let size = neo_rt::file_size(f).unwrap_or(0);
                close_after(f, ());
                if size > old as u64 {
                    println!("{}: too large to add to ({} bytes at most)", file, ECHO_OLD);
                    return;
                }
            }
        }
        let old_bytes = unsafe { &(&*core::ptr::addr_of!(OLD_BUF))[..old] };
        if self.put_parts(file, &[old_bytes, text.as_bytes(), b"\n"]) {
            println!("{} {} bytes to {}", if append { "Added" } else { "Wrote" }, text.len() + 1, file);
        }
    }

    /// EXECUTE: runs the lines of a script file as commands. A line that
    /// starts with `;` is a comment; `ENDCLI` in a script ends the script.
    fn execute(&mut self, name: &str, hist: &History, depth: u8) {
        if depth > 0 {
            println!("EXECUTE: scripts do not run scripts");
            return;
        }
        let Some(f) = self.open(name) else {
            no_file(name);
            // TEMP: and T: were turned into RAM:t/ before the command ran;
            // say so, so that T:name and TEMP:name read as the same place
            // (the owner's test of S-151b, 3.12.2026).
            if name.len() >= 6 && name.as_bytes()[..6].eq_ignore_ascii_case(b"ram:t/") {
                println!("  (TEMP: and T: are both RAM:t/; TEMP lists what is there)");
            }
            neo_rt::dijana_tip(neo_rt::TIP_NO_FILE);
            return;
        };
        let mut n = 0;
        while n < SCRIPT_LEN {
            // Safe: the one static buffer of this program, used by one script at a time.
            let buf = unsafe { &mut (&mut *core::ptr::addr_of_mut!(SCRIPT_BUF))[n..] };
            match neo_rt::read(f, buf, n as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        let size = neo_rt::file_size(f).unwrap_or(0);
        close_after(f, ());
        if size > n as u64 {
            println!("{}: too long for a script ({} bytes at most)", name, SCRIPT_LEN);
            return;
        }
        let script = unsafe { &(&*core::ptr::addr_of!(SCRIPT_BUF))[..n] };
        let Ok(script) = core::str::from_utf8(script) else {
            println!("{}: not text", name);
            return;
        };
        // Blocks, labels, ASK and FAILAT (step 247) live in scripts.rs.
        let _ = scripts::run(self, hist, script);
    }

    fn cd(&mut self, arg: &str) {
        let vol = arg.trim_end_matches(':');
        match VOLUMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(vol)) {
            Some(v) if present(VOLUMES[v].1) => self.current = v,
            _ => println!("{}: no such volume", vol),
        }
    }

    fn info(&self) {
        for (name, dir) in VOLUMES {
            if !present(dir) {
                continue;
            }
            let mut count = 0;
            let mut bytes = 0;
            let mut buf = [0u8; 100];
            while let Ok(n) = neo_rt::list(dir, count, &mut buf) {
                let file = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
                if let Ok(f) = neo_rt::open(dir, file) {
                    bytes += close_after(f, neo_rt::file_size(f)).unwrap_or(0);
                }
                count += 1;
            }
            let (writable, free) = neo_rt::volume_status(dir).unwrap_or((false, 0));
            if writable {
                println!(
                    "  {:<6} {:>3} files {:>8} bytes  (disk, read and write, {} KiB free)",
                    Volume(name),
                    count,
                    bytes,
                    free / 1024
                );
            } else {
                let kind = if dir == 0 { "boot image, read only" } else { "disk, read only" };
                println!("  {:<6} {:>3} files {:>8} bytes  ({})", Volume(name), count, bytes, kind);
            }
        }
    }
}

/// Whether a volume is there and can be written.
fn writable(h: Handle) -> bool {
    present(h) && neo_rt::volume_status(h).is_ok_and(|(w, _)| w)
}

/// `word` in lower case (ASCII), in `buf`; too long a word gives "?".
fn lower<'a>(word: &str, buf: &'a mut [u8; 16]) -> &'a str {
    if word.len() > buf.len() {
        return "?";
    }
    buf[..word.len()].copy_from_slice(word.as_bytes());
    buf[..word.len()].make_ascii_lowercase();
    core::str::from_utf8(&buf[..word.len()]).unwrap_or("?")
}

/// The commands, for "did you mean" (step 131).
const COMMANDS: &[&str] = &[
    "gestures",
    "clash",
    "retro",
    "turbo",
    "nightcat",
    "gem",
    "glass",
    "gramophone",
    "gramofon",
    "soundbox",
    "hifi",
    "era",
    "doba",
    "resident",
    "stanar",
    "anim",
    "animacija",
    "soundset",
    "zvuci",
    "paper",
    "papir",
    "recipe",
    "recept",
    "shelf",
    "polica",
    "gpx",
    "news",
    "vesti",
    "speak",
    "govori",
    "slogan",
    "voodoo",
    "address",
    "adresa",
    "macro",
    "makro",
    "ttp",
    "plumb",
    "posalji",
    "favs",
    "fav",
    "omiljeni",
    "picto",
    "piktogram",
    "starter",
    "pocetak",
    "table",
    "tablica",
    "outbox",
    "odlazna",
    "template",
    "sablon",
    "meetpoint",
    "zborno",
    "whatnow",
    "stasad",
    "lang",
    "jezik",
    "streets",
    "ulice",
    "modcheck",
    "proverimodul",
    "saver",
    "cuvar",
    "glyph",
    "trust",
    "poverenje",
    "concert",
    "koncert",
    "pointer",
    "pokazivac",
    "quill",
    "pero",
    "talas",
    "ritam",
    "kiselina",
    "samples",
    "basic",
    "look",
    "locale",
    "lux",
    "hw",
    "wizard",
    "vodic",
    "theme",
    "icons",
    "thumb",
    "notify",
    "topics",
    "syscheck",
    "iostat",
    "numa",
    "kit",
    "mount",
    "dismount",
    "gfx",
    "fscheck",
    "net",
    "ping",
    "effects",
    "sound",
    "goodbye",
    "logoff",
    "odjava",
    "calendar",
    "kalendar",
    "praznici",
    "energy",
    "energija",
    "offline",
    "bezmreze",
    "speed",
    "brzina",
    "undo",
    "redo",
    "whatnow",
    "stasad",
    "quick",
    "brzo",
    "desk",
    "deskpage",
    "clock",
    "meter",
    "spell",
    "pravopis",
    "synonym",
    "sinonim",
    "sheet",
    "tablica",
    "libstat",
    "focus",
    "gamemode",
    "soundprofile",
    "instead",
    "do",
    "questions",
    "session",
    "restorepoint",
    "bookmarks",
    "comeover",
    "keymap",
    "classes",
    "openlibrary",
    "about",
    "ui",
    "bright",
    "vault",
    "video",
    "convert",
    "amiga",
    "pathbar",
    "anywhere",
    "expert",
    "fixit",
    "memguard",
    "hits",
    "lawbreaker",
    "privacy",
    "enforcer",
    "bedem",
    "findhit",
    "play",
    "autosave",
    "localecheck",
    "progdata",
    "pin",
    "fx",
    "unpin",
    "downloads",
    "easier",
    "readable",
    "simple",
    "cal",
    "timer",
    "layout",
    "stopwatch",
    "quiet",
    "continue",
    "sendto",
    "actions",
    "photos",
    "subtitles",
    "attr",
    "query",
    "openwith",
    "onejob",
    "tracker",
    "tour",
    "grab",
    "record",
    "temp",
    "assign",
    "startup",
    "secureboot",
    "break",
    "pause",
    "resume",
    "sensors",
    "caretaker",
    "iconify",
    "drawer",
    "hwcheck",
    "drivers",
    "part",
    "install",
    "renewal",
    "obnova",
    "lock",
    "zakljucaj",
    "clip",
    "ostava",
    "commands",
    "komande",
    "bugreport",
    "prijavi",
    "dualboot",
    "access",
    "scale",
    "velicina",
    "datatype",
    "jpeg",
    "note",
    "zabelezi",
    "print",
    "stampaj",
    "rescue",
    "level",
    "nivo",
    "zen",
    "clean",
    "cisti",
    "galaksija",
    "guraj",
    "stafeta",
    "plavivoz",
    "samouprava",
    "robi",
    "plan",
    "megabit",
    "sputnik",
    "printstatus",
    "bluetooth",
    "camera",
    "kamera",
    "know",
    "znanje",
    "treasury",
    "fonts",
    "chart",
    "grafikon",
    "wifi",
    "clips",
    "isecci",
    "fontovi",
    "scan",
    "skeniraj",
    "riznica",
    "spas",
    "printers",
    "stampaci",
    "keys",
    "temphours",
    "restart",
    "state",
    "prefs",
    "menu",
    "menus",
    "window",
    "windows",
    "rate",
    "today",
    "assist",
    "pomozi",
    "colour",
    "hands",
    "ruke",
    "mouse",
    "mis",
    "keyrepeat",
    "osk",
    "ekrantastatura",
    "tune",
    "ugodi",
    "podesi",
    "color",
    "boja",
    "lights",
    "trophy",
    "odlicja",
    "arena22",
    "gamesound",
    "ambient",
    "radio",
    "production",
    "charset",
    "filters",
    "formati",
    "deskpic",
    "suitcase",
    "starapisma",
    "snaps",
    "snimke",
    "snimci",
    "catch",
    "catcher",
    "uhvati",
    "produkcija",
    "zvukigre",
    "night",
    "nocno",
    "zoom",
    "lupa",
    "crt",
    "accessory",
    "pomocni",
    "merge",
    "spoji",
    "tester",
    "reboot",
    "alias",
    "avail",
    "bench",
    "bin",
    "bootlog",
    "calc",
    "cat",
    "cd",
    "cmp",
    "copy",
    "cpu",
    "crc",
    "date",
    "delete",
    "dir",
    "dmesg",
    "du",
    "echo",
    "edit",
    "emptybin",
    "endcli",
    "execute",
    "exit",
    "find",
    "for",
    "fortune",
    "grep",
    "guru",
    "haiku",
    "head",
    "help",
    "hexdump",
    "history",
    "if",
    "info",
    "koan",
    "ls",
    "lscpu",
    "lspci",
    "lsusb",
    "mem",
    "more",
    "move",
    "newest",
    "number",
    "pci",
    "prompt",
    "rename",
    "repeat",
    "replace",
    "restore",
    "backup",
    "run",
    "savecfg",
    "search",
    "set",
    "smp",
    "sort",
    "source",
    "status",
    "tac",
    "tail",
    "tasks",
    "procs",
    "processes",
    "time",
    "touch",
    "tree",
    "type",
    "uniq",
    "usb",
    "ver",
    "version",
    "whatsnew",
    "lessons",
    "image",
    "wait",
    "wc",
    "write",
    "del",
    "rm",
    "ren",
    "mv",
    "nl",
    "hex",
    "cpus",
    "ps",
    "setenv",
    "getenv",
    "unsetenv",
    "env",
    "envarc",
    "profile",
    "cpuid",
    "features",
    "lookmenu",
    "looks",
];

/// How many letters must change to turn `a` into `b` (Levenshtein), up to 3.
fn distance(a: &[u8], b: &[u8]) -> usize {
    if a.len() > 24 || b.len() > 24 {
        return 9;
    }
    let mut row = [0usize; 25];
    for (j, r) in row.iter_mut().enumerate().take(b.len() + 1) {
        *r = j;
    }
    for i in 1..=a.len() {
        let mut diag = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let up = row[j];
            let cost = (!a[i - 1].eq_ignore_ascii_case(&b[j - 1])) as usize;
            row[j] = (row[j] + 1).min(row[j - 1] + 1).min(diag + cost);
            diag = up;
        }
    }
    row[b.len()]
}

/// The command meant by a mistyped one, if one is close: the same letters
/// without dots, dashes and spaces (`BOOT.LOG`), or one or two letters off.
/// Inspired by: "did you mean" in git (2008) and zsh's correction (1990).
fn did_you_mean(cmd: &str) -> Option<&'static str> {
    let mut plain = [0u8; 24];
    let mut n = 0;
    for &c in cmd.as_bytes().iter().filter(|c| c.is_ascii_alphanumeric()) {
        if n == plain.len() {
            return None;
        }
        plain[n] = c.to_ascii_lowercase();
        n += 1;
    }
    let plain = &plain[..n];
    if let Some(c) = COMMANDS.iter().find(|c| c.as_bytes() == plain) {
        return Some(c);
    }
    let reach = if n <= 4 { 1 } else { 2 };
    // Equally close: the everyday commands first, then one with the same
    // first letter (UX review B6: `dr` offered DO instead of DIR).
    let rank = |c: &str| {
        let common = EVERYDAY.iter().position(|&e| e == c).unwrap_or(EVERYDAY.len());
        let first = (c.as_bytes().first() != plain.first()) as usize;
        (common, first)
    };
    COMMANDS
        .iter()
        .map(|c| (distance(plain, c.as_bytes()), *c))
        .filter(|&(d, _)| d <= reach)
        .min_by_key(|&(d, c)| (d, rank(c)))
        .map(|(_, c)| c)
}

/// The commands typed most, preferred when a typo is equally close to two.
const EVERYDAY: [&str; 11] = ["dir", "cd", "copy", "type", "delete", "rename", "help", "run", "echo", "info", "prefs"];

/// "VOL:path" in `buf`.
fn vol_path<'a>(buf: &'a mut [u8; 100], vol: &str, path: &str) -> &'a str {
    let mut at = 0;
    for part in [vol.as_bytes(), b":", path.as_bytes()] {
        let n = part.len().min(100 - at);
        buf[at..at + n].copy_from_slice(&part[..n]);
        at += n;
    }
    core::str::from_utf8(&buf[..at]).unwrap_or("")
}

/// "VOL:trash/path" in `buf` (with an empty `vol`, ":trash/path").
fn bin_path<'a>(buf: &'a mut [u8; 100], vol: &str, path: &str) -> &'a str {
    let mut at = 0;
    for part in [vol.as_bytes(), b":trash/", path.as_bytes()] {
        let n = part.len().min(100 - at);
        buf[at..at + n].copy_from_slice(&part[..n]);
        at += n;
    }
    core::str::from_utf8(&buf[..at]).unwrap_or("")
}

/// Shows a volume name with its colon ("BOOT:"), without a heap.
struct Volume<'a>(&'a str);

impl core::fmt::Display for Volume<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let mut buf = [0u8; 8];
        let n = self.0.len().min(7);
        buf[..n].copy_from_slice(&self.0.as_bytes()[..n]);
        buf[n] = b':';
        f.pad(core::str::from_utf8(&buf[..n + 1]).unwrap_or("?"))
    }
}

/// Lines of the boot log on one page.
const PAGE: usize = 20;

/// True if `word` is in `line`, ignoring case.
/// Whether `name` fits `pattern`: `*` or `#?` any letters, `?` one
/// letter, `#x` any number of x, `(a|b)` either, `~` not (step 859,
/// neo-dos.library; capital and small letters are the same).
fn wild_match(pattern: &[u8], name: &[u8]) -> bool {
    match (core::str::from_utf8(pattern), core::str::from_utf8(name)) {
        (Ok(p), Ok(n)) => neo_dos::matches(p, n),
        _ => false,
    }
}

/// Says a neo-dos.library error the same way for every command (step
/// 859): `WIZARD: required argument missing (NAME), error 116`.
fn fault(cmd: &str, e: neo_dos::Error) {
    let (sr, en) = e.fault.text();
    if e.name.is_empty() {
        println!("{}: {}, {} {}", cmd, tr(sr, en), tr("greška", "error"), e.fault.number());
    } else {
        println!("{}: {} ({}), {} {}", cmd, tr(sr, en), e.name, tr("greška", "error"), e.fault.number());
    }
}

/// `COMMAND ?`: the command's template (step 859, as in AmigaDOS).
fn template(cmd: &str, t: &str) {
    println!("{}: {}", cmd, t);
}

fn has_word(line: &[u8], word: &[u8]) -> bool {
    !word.is_empty() && line.windows(word.len()).any(|w| w.eq_ignore_ascii_case(word))
}

/// BOOTLOG: a page of the kernel's log (`n`, from 1), or the lines with a
/// word. Reads the log in pieces; lines longer than the buffer are cut.
fn bootlog(arg: &str) {
    // No word: the whole log (the terminal scrolls); a number: one page.
    let all = arg.is_empty() || arg.eq_ignore_ascii_case("all");
    let page = if all { Some(0) } else { arg.parse::<usize>().ok().filter(|&p| p > 0) };
    let (from, to) = match page {
        Some(0) => (1, usize::MAX),
        Some(p) => ((p - 1) * PAGE + 1, p * PAGE),
        None => (0, 0),
    };
    let mut chunk = [0u8; 512];
    let mut line = [0u8; 256];
    let (mut len, mut lines, mut found, mut offset) = (0, 0, 0, 0u64);
    let show = |text: &[u8], number: usize, found: &mut usize| {
        let wanted = match page {
            Some(_) => (from..=to).contains(&number),
            None => has_word(text, arg.as_bytes()),
        };
        if wanted {
            *found += 1;
            println!("{}", core::str::from_utf8(text).unwrap_or("?"));
        }
    };
    loop {
        let n = match neo_rt::read_log(KEYBOARD, &mut chunk, offset) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                println!("BOOTLOG: cannot read the log ({:?})", e);
                return;
            }
        };
        offset += n as u64;
        for &b in &chunk[..n] {
            if b == b'\n' {
                lines += 1;
                show(&line[..len], lines, &mut found);
                len = 0;
            } else if len < line.len() && b != b'\r' {
                line[len] = b;
                len += 1;
            }
        }
    }
    if len > 0 {
        lines += 1;
        show(&line[..len], lines, &mut found);
    }
    match page {
        Some(0) => println!("{} lines. BOOTLOG <n> shows page n of 20, BOOTLOG <word> the lines with it.", lines),
        Some(p) if found > 0 => {
            print!("Lines {}-{} of {}.", from, from + found - 1, lines);
            if to < lines {
                print!(" BOOTLOG {} for more.", p + 1);
            }
            println!();
        }
        Some(_) => println!("The log has {} lines ({} pages).", lines, lines.div_ceil(PAGE)),
        None => println!("{} {} with \"{}\".", found, plural(found, "line", "lines"), arg),
    }
}

/// USB or PCI: the kernel's list of what is there right now.
/// SOUND: the sound card (an HD Audio controller), its codecs and the way
/// out the kernel found (step 146); SOUND TEST plays Neo's chime.
/// Inspired by: AHI's prefs (Amiga, 1996), aplay -l (ALSA, Linux, 1998).
fn sound(arg: &str) {
    let arg = arg.trim();
    let is = |words: &[&str]| words.iter().any(|w| arg.eq_ignore_ascii_case(w));
    // Sonic Weapon's profiles (step 331), kept in ENVARC:sound.
    if is(&["studio", "everyday", "svakodnevno", "obicno"]) {
        let studio = is(&["studio"]);
        print_hw(if studio { neo_rt::HW_SOUND_STUDIO } else { neo_rt::HW_SOUND_EVERYDAY });
        setenv(if studio { "save sound studio" } else { "save sound everyday" });
        return;
    }
    // Step 1389: the output switch, HDMI, speakers, headphones.
    if let Some(rest) = arg.split_once(' ').map_or(
        Some(arg).filter(|a| ["out", "izlaz", "output"].iter().any(|w| a.eq_ignore_ascii_case(w))).map(|_| ""),
        |(w, r)| ["out", "izlaz", "output"].iter().any(|x| w.eq_ignore_ascii_case(x)).then_some(r),
    ) {
        soundcards::output(rest);
        return;
    }
    // Step 868: the cards, the channel test, "Why no sound?".
    if is(&["cards", "karte", "kartice", "card"]) {
        soundcards::cards();
        return;
    }
    if is(&["why", "zasto", "zašto"]) {
        soundcards::why();
        return;
    }
    // Step 887: the sound map, wires from programs to cards.
    if let Some(rest) = arg
        .split_once(' ')
        .filter(|(w, _)| w.eq_ignore_ascii_case("map") || w.eq_ignore_ascii_case("mapa"))
        .map(|(_, r)| r)
        .or_else(|| (arg.eq_ignore_ascii_case("map") || arg.eq_ignore_ascii_case("mapa")).then_some(""))
    {
        soundcards::map(rest);
        return;
    }
    let side = arg.split_whitespace().nth(1).unwrap_or("");
    if arg.split_whitespace().count() == 2
        && arg.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case("test"))
    {
        if ["left", "levo", "l"].iter().any(|w| side.eq_ignore_ascii_case(w)) {
            soundcards::test_side(true);
            return;
        }
        if ["right", "desno", "d", "r"].iter().any(|w| side.eq_ignore_ascii_case(w)) {
            soundcards::test_side(false);
            return;
        }
    }
    let which = if is(&["test", "chime", "play", "beep"]) {
        neo_rt::HW_CHIME
    } else if is(&["frula", "flute"]) {
        neo_rt::HW_FRULA
    } else if is(&["kucanje", "knock", "kuc"]) {
        neo_rt::HW_KNOCK
    } else if is(&["truba", "trumpet"]) {
        neo_rt::HW_TRUBA
    } else if arg.is_empty() {
        neo_rt::HW_SOUND
    } else {
        println!("SOUND [TEST | FRULA | KUCANJE | TRUBA | STUDIO | EVERYDAY]  (the sound card; TEST plays Neo's chime, the others the sounds of Ja volim Srbiju; STUDIO the best mode, EVERYDAY 48 kHz 16 bits)");
        println!("SOUND CARDS | TEST LEFT | TEST RIGHT | WHY  (every sound card, the chime on one side, why no sound)");
        return;
    };
    // Step 159: the sound in words too, when ACCESS CAPTIONS is on.
    match which {
        neo_rt::HW_CHIME => access::caption("Zvuk: Neo zvonce", "Sound: Neo's chime"),
        neo_rt::HW_FRULA => access::caption("Zvuk: frula", "Sound: the frula (shepherd's flute)"),
        neo_rt::HW_KNOCK => access::caption("Zvuk: kucanje na vrata", "Sound: a knock on the door"),
        neo_rt::HW_TRUBA => access::caption("Zvuk: truba", "Sound: the trumpet"),
        _ => {}
    }
    let mut buf = [0u8; 1024];
    match neo_rt::hardware(KEYBOARD, which, &mut buf) {
        Ok(n) => {
            let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?");
            for l in text.lines() {
                println!("{}", l);
            }
        }
        Err(e) => println!("SOUND: cannot ask the kernel ({:?})", e),
    }
}

/// GOODBYE (step 875): the goodbye screens on shutting down. `GOODBYE`
/// tells whether they are on, `GOODBYE ON` or `OFF` keeps the choice in
/// ENVARC:goodbye, `GOODBYE TEST` shows "Dijana is sad to see you go" on
/// the desk for two seconds, `GOODBYE TEST NIGHT` shows "Good night".
/// Inspired by: "It's now safe to turn off your computer" (Microsoft,
/// Windows 95, 1995), the Amiga Kickstart hand (Commodore, 1985).
fn goodbye(arg: &str) {
    let words: [&str; 2] = {
        let mut w = arg.split_whitespace();
        [w.next().unwrap_or(""), w.next().unwrap_or("")]
    };
    let is = |w: &str, names: &[&str]| names.iter().any(|n| w.eq_ignore_ascii_case(n));
    if is(words[0], &["on", "da", "ukljuci"]) || is(words[0], &["off", "ne", "iskljuci"]) {
        let on = is(words[0], &["on", "da", "ukljuci"]);
        setenv(if on { "save goodbye on" } else { "save goodbye off" });
        println!(
            "{}",
            if on {
                tr(
                    "Ekrani za rastanak: uključeni (pri gašenju, dve sekunde).",
                    "Goodbye screens: on (when shutting down, two seconds).",
                )
            } else {
                tr("Ekrani za rastanak: isključeni.", "Goodbye screens: off.")
            }
        );
    } else if is(words[0], &["test", "proba"]) && is(words[1], &["welcome", "dobrodoslica", "dobrodošlica"]) {
        // Step 899: Dijana's welcome, as at the desk's start.
        if neo_rt::tell_desk(neo_rt::GOODBYE, 4, 0) {
            println!(
                "{}",
                tr(
                    "Dijanina dobrodošlica na radnom stolu dve sekunde.",
                    "Dijana's welcome on the desk for two seconds."
                )
            );
        }
    } else if is(words[0], &["test", "proba"]) && is(words[1], &["logoff", "odjava"]) {
        if neo_rt::tell_desk(neo_rt::GOODBYE, 5, 0) {
            println!(
                "{}",
                tr("Ekran za odjavu na radnom stolu dve sekunde.", "The log off screen on the desk for two seconds.")
            );
        }
    } else if is(words[0], &["test", "proba"]) {
        let night = is(words[1], &["night", "noc", "noć"]);
        if neo_rt::tell_desk(neo_rt::GOODBYE, if night { 3 } else { 2 }, 0) {
            println!(
                "{}",
                if night {
                    tr(
                        "Ekran za rastanak na radnom stolu dve sekunde: Laku noć.",
                        "Goodbye screen on the desk for two seconds: Good night.",
                    )
                } else {
                    tr(
                        "Ekran za rastanak na radnom stolu dve sekunde: Dijani je žao što odlaziš.",
                        "Goodbye screen on the desk for two seconds: Dijana is sad to see you go.",
                    )
                }
            );
        } else {
            println!("{}", tr("GOODBYE TEST: nema radnog stola.", "GOODBYE TEST: there is no desk."));
        }
    } else if words[0].is_empty() {
        let off = var_value(b"goodbye").is_some_and(|v| v.eq_ignore_ascii_case(b"off"));
        println!(
            "{}{}",
            tr("Ekrani za rastanak: ", "Goodbye screens: "),
            if off { tr("isključeni", "off") } else { tr("uključeni", "on") }
        );
        println!(
            "{}",
            tr(
                "Pri gašenju: Dijani je žao što odlaziš; Laku noć posle 20 h ili na dugme Laku noć. Bilo koji taster preskače.",
                "On shutting down: Dijana is sad to see you go; Good night after 8 pm or on the Laku noć button. Any key skips."
            )
        );
    } else {
        println!("GOODBYE [ON | OFF | TEST | TEST NIGHT | TEST WELCOME | TEST LOGOFF]  (the goodbye screens on shutting down; Settings › Look › Goodbye screens)");
    }
}

/// Is a goodbye screen allowed (ENVARC:goodbye not off)?
fn goodbye_on() -> bool {
    !var_value(b"goodbye").is_some_and(|v| v.eq_ignore_ascii_case(b"off"))
}

/// LOGOFF (SR ODJAVA), step 900 (the owner, 18.12.2026: "Lepo je da
/// imamo log off ekran"): the log off screen with Dijana for two seconds,
/// then the lock screen; when it opens, Dijana says hello again (step
/// 899). Programs and files stay as they are (one user until profiles in
/// 1.1).
/// Inspired by: Log Off in the Windows 95 Start menu (Microsoft, 1995)
/// and the Mac OS Special › Log Out of At Ease (Apple, 1992).
fn logoff() {
    if goodbye_on() && neo_rt::tell_desk(neo_rt::GOODBYE, 5, 0) {
        neo_rt::sleep(200);
    }
    lockscreen::command("now");
    println!(
        "{}",
        tr(
            "Odjavljen si. Programi i fajlovi ostaju; ukucaj PIN (ili Enter bez PIN-a) za povratak.",
            "Logged off. Programs and files stay; type the PIN (or Enter with no PIN) to come back."
        )
    );
}

/// Prints what the kernel says for `which` (kernel call 28), the
/// `record` line left out.
/// HANGS (*ZASTOJ*, S-184): the freeze finder's last record (a kernel lock
/// never let go, or a desk that stopped drawing for 10 s) and what to do.
fn hangs(arg: &str) {
    let mut w = arg.split_whitespace();
    let on = |a: Option<&str>, l: &[&str]| a.is_some_and(|a| l.iter().any(|x| a.eq_ignore_ascii_case(x)));
    if on(w.next(), &["test", "proba"]) {
        let stuck = on(w.next(), &["stuck", "stoji"]);
        println!(
            "{}",
            if stuck {
                tr(
                    "Proba: radna površina sada stoji. Za oko 10 sekundi čuvar je gasi i pokreće ponovo; prozori se vraćaju.",
                    "Test: the desk stands still now. In about 10 seconds the watchman ends it and starts it again; the windows come back.",
                )
            } else {
                tr(
                    "Proba: radna površina se sada gasi i pokreće ponovo; prozori se vraćaju. HANGS TEST STUCK: kao da stoji.",
                    "Test: the desk ends now and is started again; the windows come back. HANGS TEST STUCK: as if it stood still.",
                )
            }
        );
        neo_rt::tell_desk(neo_rt::DESK_MORE, if stuck { 98 } else { 97 }, 0);
        return;
    }
    let mut buf = [0u8; 2048];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_HANGS, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("").trim();
    if text.is_empty() || text == "none" {
        println!(
            "{}",
            tr(
                "Zastoj: od starta nije bilo zastoja. Ako se sistem zamrzne, čuvar crta crvenu kutiju gore na ekranu: slikaj je i pošalji.",
                "Hangs: none since the start. If the system freezes, the watchman draws a red box at the top of the screen: take a photo and send it."
            )
        );
        return;
    }
    println!("{}", tr("Zastoj, poslednji zapis (reči kernela):", "Hangs, the last record:"));
    for l in text.lines() {
        println!("  {}", l);
    }
    println!(
        "{}",
        tr(
            "Šta dalje: slikaj ovo (ili crvenu kutiju) i pošalji uz test listu; BOOTLOG hangs pokazuje isto u dnevniku.",
            "Next: take a photo of this (or of the red box) and send it with the test list; BOOTLOG hangs shows the same in the log."
        )
    );
}

fn print_hw(which: u64) {
    let mut buf = [0u8; 8192];
    match neo_rt::hardware(KEYBOARD, which, &mut buf) {
        Ok(n) => {
            for l in core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?").lines() {
                if !l.starts_with("record ") {
                    println!("{}", l);
                }
            }
        }
        Err(e) => println!("Cannot ask the kernel ({:?})", e),
    }
}

/// The card board's record (step 333): the value of `key`, 0 if missing.
pub fn gfx_record(key: &str) -> u64 {
    let mut buf = [0u8; 8192];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_GFX, &mut buf).unwrap_or(0).min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let Some(line) = text.lines().find(|l| l.starts_with("record ")) else { return 0 };
    line.split(' ')
        .filter_map(|w| w.split_once('='))
        .find(|(k, _)| *k == key)
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0)
}

/// GFX (Neo RTG, steps 333 to 336): the card board; GFX MODES the modes
/// and fallbacks; GFX PROFILE [EFFICIENT | PRO | HDR] the profiles, with
/// the reason for every option that is greyed. Inspired by: CyberGraphX
/// and Picasso96 prefs (Amiga, 1995 and 1996), xrandr (X11, 2001).
fn gfx(arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map_or((arg, ""), |(a, b)| (a, b.trim()));
    let is = |w: &[&str]| w.iter().any(|x| first.eq_ignore_ascii_case(x));
    if arg.is_empty() {
        print_hw(neo_rt::HW_GFX);
        if let Some(p) = var_value(b"gfx").and_then(|t| core::str::from_utf8(t).ok()) {
            println!("{} {}", tr("Profil ekrana:", "Screen profile:"), p);
        }
    } else if is(&["modes", "modovi", "rezolucije"]) {
        print_hw(neo_rt::HW_GFX_MODES);
    } else if is(&["profile", "profil"]) {
        gfx_profile(rest);
    } else if is(&["card", "kartica"]) {
        gfx_card();
    } else if is(&["edid"]) {
        print_hw(neo_rt::HW_GFX_EDID);
    } else if is(&["mode", "mod"]) {
        print_hw(neo_rt::HW_GFX_MODE);
    } else if is(&["flip", "smena"]) {
        gfxflip::command(rest);
    } else {
        println!(
            "GFX [MODE | MODES | EDID | FLIP [GO] | PROFILE [EFFICIENT | PRO | HDR] | CARD]  (the graphics card and the screen)"
        );
    }
}

/// The three screen profiles (step 335): what each would set, and why an
/// option is greyed on this PC.
fn gfx_profile(want: &str) {
    let (hz, maxhz, bits, hdr, native, edid) = (
        gfx_record("hz"),
        gfx_record("maxhz"),
        gfx_record("bits"),
        gfx_record("hdr"),
        gfx_record("native"),
        gfx_record("edid"),
    );
    let pick = ["efficient", "pro", "hdr", "stedljivo", "štedljivo"].iter().position(|w| want.eq_ignore_ascii_case(w));
    let profile = match pick {
        Some(0) | Some(3) | Some(4) => "efficient",
        Some(1) => "pro",
        Some(2) => "hdr",
        _ if want.is_empty() => "",
        _ => {
            println!("GFX PROFILE [EFFICIENT | PRO | HDR]");
            return;
        }
    };
    if profile == "hdr" && (hdr == 0 || native == 0) {
        println!(
            "{}",
            tr(
                "HDR je siv: treba monitor koji to kaže u EDID-u i Neo RTG-ov sopstveni drajver (korak 336).",
                "HDR is greyed: it needs a monitor that says so in its EDID and Neo RTG's own driver (step 336)."
            )
        );
        return;
    }
    if !profile.is_empty() {
        let mut line = [0u8; 32];
        let parts: [&[u8]; 2] = [b"save gfx ", profile.as_bytes()];
        let mut n = 0;
        for p in parts {
            line[n..n + p.len()].copy_from_slice(p);
            n += p.len();
        }
        setenv(core::str::from_utf8(&line[..n]).unwrap_or("save gfx efficient"));
        if profile == "efficient" {
            // Efficient keeps the eye candy calm (EFFECTS CALM).
            neo_rt::set_effects(1, 0);
        }
    }
    let now = var_value(b"gfx").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("pro");
    println!("{} {}", tr("Profil:", "Profile:"), now);
    let refresh = if maxhz > 0 { maxhz } else { hz };
    let driver_sr = "treba Neo RTG-ov sopstveni drajver (korak 336)";
    let driver_en = "needs Neo RTG's own driver (step 336)";
    let rows: [(&str, &str, &str, bool, &str, &str); 6] = [
        ("Osvežavanje", "Refresh", "", native != 0, driver_sr, driver_en),
        ("Boja 30 bita", "30-bit colour", "", native != 0 && bits >= 10, driver_sr, driver_en),
        (
            "HDR",
            "HDR",
            "",
            native != 0 && hdr != 0,
            "monitor ne kaže HDR ili nema drajvera",
            "the monitor says no HDR, or no driver yet",
        ),
        ("Celobrojno uvećanje", "Integer scaling", "", native != 0, driver_sr, driver_en),
        ("Pun opseg RGB", "Full-range RGB", "", native != 0, driver_sr, driver_en),
        ("Efekti po profilu", "Effects by profile", "", true, "", ""),
    ];
    for (sr, en, _, can, why_sr, why_en) in rows {
        if can {
            println!("  {:<22} {}", tr(sr, en).as_str(), tr("može", "available"));
        } else {
            println!("  {:<22} {} ({})", tr(sr, en).as_str(), tr("nedostupno", "unavailable"), tr(why_sr, why_en));
        }
    }
    println!(
        "  {} {} Hz{}; {} {}.",
        tr("Monitor:", "Monitor:"),
        if refresh > 0 { refresh } else { 60 },
        if edid == 0 { tr(" (pretpostavka, nema EDID-a)", " (assumed, no EDID)") } else { Txt::new() },
        tr(
            "Štedljivo: do 60 Hz, 24 bita, mirni efekti. Pro: najviše osvežavanje i boja koje monitor ima. HDR:",
            "Efficient: up to 60 Hz, 24 bits, calm effects. Pro: the highest refresh and colour the monitor has. HDR:"
        ),
        tr("samo uz HDR monitor", "only with an HDR monitor")
    );
}

/// The first 512 bytes of up to 64 files, for IOSTAT BATCH.
static mut BATCH_BUF: [u8; 64 * 512] = [0; 64 * 512];

/// IOSTAT BATCH (step 299): opens up to 64 files of BOOT:, asks all their
/// sizes in one call and reads the first 512 bytes of each in a second
/// call, where one call a file would have taken twice as many. Inspired
/// by: io_uring (Linux 5.1, 2019), the Amiga's asynchronous DoIO/SendIO
/// (1985).
fn io_batch_demo() {
    let mut handles = [0 as Handle; 64];
    let mut n = 0;
    let mut name = [0u8; 128];
    let mut index = 0;
    while n < handles.len() {
        let Ok(len) = neo_rt::list(VOLUMES[0].1, index, &mut name) else { break };
        index += 1;
        let Ok(text) = core::str::from_utf8(&name[..len.min(name.len())]) else { continue };
        if let Ok(h) = neo_rt::open(VOLUMES[0].1, text) {
            handles[n] = h;
            n += 1;
        }
    }
    if n == 0 {
        println!("IOSTAT BATCH: no files on BOOT:.");
        return;
    }
    let mut entries = [neo_rt::IoEntry::default(); 64];
    for k in 0..n {
        entries[k] = neo_rt::IoEntry::size(handles[k]);
    }
    let sized = neo_rt::io_batch(&mut entries[..n]);
    let total: i64 = entries[..n].iter().map(|e| e.result.max(0) as i64).sum();
    // Safe: Neo DOS runs one command at a time; nothing else uses it.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BATCH_BUF) };
    for (k, chunk) in buf.chunks_mut(512).take(n).enumerate() {
        entries[k] = neo_rt::IoEntry::read(handles[k], chunk, 0);
    }
    let read = neo_rt::io_batch(&mut entries[..n]);
    let got: i64 = entries[..n].iter().map(|e| e.result.max(0) as i64).sum();
    let bad = entries[..n].iter().filter(|e| e.result < 0).count();
    for h in &handles[..n] {
        let _ = neo_rt::close(*h);
    }
    match (sized, read) {
        (Ok(_), Ok(_)) => {
            println!(
                "IOSTAT BATCH: {} files of BOOT: ({} KiB), sizes in 1 call, first 512 bytes of each ({} bytes) in 1 call: 2 calls instead of {}.",
                n,
                (total as u64).div_ceil(1024),
                got,
                2 * n
            );
            if bad > 0 {
                println!("{} entries came back with an error.", bad);
            }
        }
        (Err(e), _) | (_, Err(e)) => println!("IOSTAT BATCH: the kernel said {:?}", e),
    }
}

/// FSCHECK [DH0:] (step 339): every file on the disk checked against
/// the CRC-32 its header carries. Inspired by: DiskDoctor (Amiga, 1985),
/// ZFS scrub (2005).
fn fscheck() {
    print_hw(neo_rt::HW_FSCHECK);
}

/// NET (step 625): the LAN and Wi-Fi controllers, the address by DHCP;
/// NET PING asks the gateway. Inspired by: SANA-II and Roadshow (Amiga,
/// 1992 and 2005), ipconfig (Windows NT, 1993).
fn net(arg: &str) {
    let arg = arg.trim();
    if arg.eq_ignore_ascii_case("ping") || arg.eq_ignore_ascii_case("pinguj") {
        print_hw(neo_rt::HW_NET_PING);
    } else if arg.is_empty() {
        print_hw(neo_rt::HW_NET);
    } else {
        println!("NET [PING]  (the network: LAN and Wi-Fi cards, the address; PING asks the gateway)");
    }
}

/// KIT (step 222): the Neo Kit's list viewer over 100 000 rows, without a
/// window: sorts by every column (and checks the order), finds a name by
/// its first letters, goes to the end and draws the list off screen, then
/// the tabs. The same list is on the desk under Help › Neo Kit.
/// Inspired by: MUI Listview and Register (AmigaOS, 1993), BeOS
/// BColumnListView (1998), Mac OS List Manager (1984).
/// A developer self-test only (owner, 2026-12-24): toolkit showcases with
/// made-up people and charts belong in the SDK and its documents, so KIT
/// is in no menu and no HELP line; the boot test still runs it.
fn kit(arg: &str) {
    use neo_gfx::kit::{self, ListView, Nav, Source};
    const W: i32 = 440;
    const H: i32 = 240;
    static mut ORDER: [u32; kit::DEMO_ROWS] = [0; kit::DEMO_ROWS];
    static mut PX: [u32; (W * H) as usize] = [0; (W * H) as usize];
    // Neo DOS runs one command at a time, so these are only ever used here.
    let order = unsafe { &mut *core::ptr::addr_of_mut!(ORDER) };
    let canvas = unsafe { neo_gfx::Canvas::new(core::ptr::addr_of_mut!(PX) as *mut u32, W, H) };
    let src = kit::Demo;
    let ms = |t0: u64, hz: u64| (ticks().0 - t0) * 1000 / hz;
    let find = arg.trim();
    let find = if find.is_empty() { "Voj" } else { find };
    println!("{}", tr("Neo Kit (korak 222): lista sa 100000 redova.", "Neo Kit (step 222): a list of 100000 rows."));
    let mut ok = true;
    let mut view = ListView::new();
    let visible = ListView::visible(H);
    kit::reset_order(order);
    let mut cell = [0u8; 64];
    for (col, word) in [(1, ("imenu", "name")), (2, ("gradu", "town")), (3, ("veličini", "size"))] {
        let (t0, hz) = ticks();
        view.sort_by(&src, order, col, visible);
        let took = ms(t0, hz);
        let sorted = order.windows(2).all(|p| src.key(p[0] as usize, col) <= src.key(p[1] as usize, col));
        ok &= sorted;
        let n = src.cell(order[0] as usize, col, &mut cell);
        println!(
            "  {} {} {} {} ms{}; {}: {}",
            tr("Složeno po", "Sorted by"),
            tr(word.0, word.1),
            tr("za", "in"),
            took,
            if sorted { "" } else { " (WRONG ORDER)" },
            tr("prvi", "first"),
            core::str::from_utf8(&cell[..n]).unwrap_or("?")
        );
    }
    // The size again turns the order round.
    view.sort_by(&src, order, 3, visible);
    let down = order.windows(2).all(|p| src.key(p[0] as usize, 3) >= src.key(p[1] as usize, 3));
    ok &= down && view.sort == Some((3, true));
    println!(
        "  {}",
        if down {
            tr("Drugi klik obrće redosled: najveći prvi.", "A second click turns it round: largest first.")
        } else {
            tr("Drugi klik NIJE obrnuo redosled.", "A second click did NOT turn it round.")
        }
    );
    let (t0, hz) = ticks();
    let mut found = None;
    view.forget_find();
    for b in find.bytes().take(20) {
        found = view.type_letter(&src, order, 1, b, visible);
    }
    let took = ms(t0, hz);
    match found {
        Some(k) => {
            let n = src.cell(order[k] as usize, 1, &mut cell);
            let name = core::str::from_utf8(&cell[..n]).unwrap_or("?");
            ok &= name.to_lowercase_prefix(find);
            println!(
                "  {} \"{}\": {} {} ({}), {} ms",
                tr("Nađeno", "Found"),
                find,
                tr("mesto", "place"),
                k + 1,
                name,
                took
            );
        }
        None => println!("  \"{}\" {}", find, tr("nije nađeno", "not found")),
    }
    view.nav(Nav::End, order.len(), visible);
    ok &= view.selected == Some(kit::DEMO_ROWS - 1) && view.top == kit::DEMO_ROWS - visible;
    let look = kit::Look {
        page: 0xFFFFFF,
        ink: 0x000000,
        muted: 0x606060,
        line: 0x909090,
        accent: 0x2050A0,
        header: 0xE0E0E0,
        selected_ink: 0xFFFFFF,
    };
    let (t0, hz) = ticks();
    for _ in 0..20 {
        view.draw(&canvas, (0, 0, W, H), &src, order, &look, true);
    }
    let took = ms(t0, hz);
    // The last row is chosen, so the bottom row of the list is lit.
    let lit = canvas.get(4, kit::HEADER_H + (visible as i32 - 1) * kit::ROW_H + 1) == look.accent;
    ok &= lit;
    println!(
        "  {} {} {}, {} {}{}; {} 20 {} {} ms",
        tr("Kraj: mesto", "End: place"),
        kit::DEMO_ROWS,
        tr("izabrano", "chosen"),
        visible,
        tr("redova na strani", "rows a page"),
        if lit { "" } else { " (NOT LIT)" },
        tr("nacrtano", "drawn"),
        tr("puta za", "times in"),
        took
    );
    let labels = ["Lista", "O Kitu"];
    let end = kit::tabs(&canvas, 0, 0, &labels, 0, &look);
    let second = kit::tab_at(0, 0, &labels, (end - 10, 10));
    ok &= second == Some(1);
    println!("  {}", tr("Kartice: klik na drugu je bira.", "Tabs: a click on the second picks it."));
    println!("{}", if ok { tr("KIT: sve u redu.", "KIT: all good.") } else { tr("KIT: GREŠKA.", "KIT: FAILED.") });
}

trait PrefixFold {
    fn to_lowercase_prefix(&self, p: &str) -> bool;
}

impl PrefixFold for str {
    /// Whether the text starts with `p`, letters of any case.
    fn to_lowercase_prefix(&self, p: &str) -> bool {
        self.len() >= p.len() && self.as_bytes()[..p.len()].eq_ignore_ascii_case(p.as_bytes())
    }
}

/// MOUNT (step 344): every disk, its partitions and what they hold, and
/// the volumes; MOUNT <vol> <disk> <partition> takes another partition.
/// DISMOUNT <vol> lets it go (a stick can be pulled out then). Inspired
/// by: AmigaDOS MOUNT and MountList (1985), CrossDOS (1989), mount (Unix).
fn mount(arg: &str, dismount: bool) {
    let arg = arg.trim();
    if arg.is_empty() && !dismount {
        print_hw(neo_rt::HW_MOUNT_LIST);
        return;
    }
    if arg.is_empty() || arg.len() > 200 {
        println!(
            "{}",
            if dismount {
                "DISMOUNT <USB0:|USB1:|DH1:|DH2:>"
            } else {
                "MOUNT [<USB0|USB1|DH1> <DH0|USB0|USB1> <partition>] or MOUNT RESCAN"
            }
        );
        return;
    }
    // Step 1265: MOUNT RESCAN (SR: MOUNT PONOVO) looks at the SATA ports again.
    let arg = if !dismount && (arg.eq_ignore_ascii_case("ponovo") || arg.eq_ignore_ascii_case("rescan")) {
        "rescan"
    } else {
        arg
    };
    let mut buf = [0u8; 4096];
    buf[..arg.len()].copy_from_slice(arg.as_bytes());
    let which = if dismount { neo_rt::HW_DISMOUNT } else { neo_rt::HW_MOUNT };
    match neo_rt::hardware(KEYBOARD, which, &mut buf) {
        Ok(n) => {
            let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?");
            for l in text.lines() {
                println!("{}", l);
            }
            // A stick mounted: DH0:s/on-stick at the next prompt (step 770).
            if !dismount && arg.get(..3).is_some_and(|v| v.eq_ignore_ascii_case("usb")) && !text.contains("rror") {
                events::fire_stick();
            }
        }
        Err(e) => println!("Cannot ask the kernel ({:?})", e),
    }
}

/// BREAK, PAUSE and RESUME <task> (steps 206 and 207): asks the kernel to
/// stop, hold or let go a program by its number from TASKS. Inspired by:
/// BREAK in AmigaDOS (Amiga, 1985) and kill -STOP / -CONT (Unix).
/// Returns whether Fortress did it (paused, running again or stopped).
fn task_act(word: &str, arg: &str) -> bool {
    let arg = arg.trim();
    if arg.is_empty() || arg.len() > 20 {
        println!(
            "{} <task>  ({})",
            match word {
                "break" => "BREAK",
                "pause" => "PAUSE",
                _ => "RESUME",
            },
            tr("TASKS daje brojeve", "TASKS gives the numbers")
        );
        return false;
    }
    let mut buf = [0u8; 512];
    let mut n = 0;
    for part in [word.as_bytes(), b" ", arg.as_bytes()] {
        buf[n..n + part.len()].copy_from_slice(part);
        n += part.len();
    }
    match neo_rt::hardware(KEYBOARD, neo_rt::HW_TASK_ACT, &mut buf) {
        Ok(n) => {
            let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?");
            for l in text.lines() {
                println!("{}", l);
            }
            text.contains("paused") || text.contains("runs again") || text.contains("BREAK sent")
        }
        Err(e) => {
            println!("Cannot ask the kernel ({:?})", e);
            false
        }
    }
}

fn hardware(which: u64, name: &str) {
    let mut buf = [0u8; 12288];
    match neo_rt::hardware(KEYBOARD, which, &mut buf) {
        Ok(0) if which == neo_rt::HW_USB => println!("No USB devices set up."),
        Ok(0) => println!("No PCI bus here."),
        Ok(n) => {
            let shown = n.min(buf.len());
            let text = core::str::from_utf8(&buf[..shown]).unwrap_or("?");
            let lines = text.lines().count();
            for l in text.lines() {
                println!("{}", l);
            }
            if n > shown {
                println!("... and more ({} bytes not shown); BOOTLOG {} has them too.", n - shown, name);
            } else if which != neo_rt::HW_TASKS {
                println!("{} {} device{}.", lines, name, if lines == 1 { "" } else { "s" });
            }
        }
        Err(e) => println!("{}: cannot ask the kernel ({:?})", name, e),
    }
}

/// Hidden commands: a nod to Plan 9 from Bell Labs and the 1957 film
/// Plan 9 from Outer Space, to The War of the Worlds (1898), and to the
/// bouncing ball of the old demos. Plain ASCII, so every font has it.
const PLAN9: &[&str] = &[
    "             _.---._",
    "           .'  o o  '.",
    "      ____/___________\\____",
    "     (  o   o   o   o   o   )",
    "      '-.______________.-'",
    "           /  /  \\  \\",
    "Greetings, my friend. We are all interested in the future.",
    "Plan 9: from Bell Labs (everything is a file) and from outer space (1957).",
    "Nismo iz svemira, ali naš sistem jeste.",
];
const ULLA: &[&str] = &[
    "        .-\"\"-.",
    "       ( o  o )~~",
    "        '-..-'",
    "        / || \\",
    "       /  ||  \\",
    "      /   ||   \\",
    "Ulla! Ulla! The Martians have landed (H. G. Wells, 1898).",
    "No panic: it is only a radio play. Dijana is guarding the disk.",
];
const BOING: &[&str] = &[
    "  .-.                        .-.",
    " (   )        .-.           (   )",
    "  '-'   .-.  (   )  .-.      '-'",
    "  \\     (   )  '-'  (   )     /",
    "   \\     '-'        '-'     /",
    "  __\\________________________/__",
    "Boing! The platinum ball bounces. Every idea has its place.",
    "Svaka ideja ima svoje mesto.",
];

/// KOAN: a line for the day, picked by the clock. Short quotes with their
/// source, and winks at the old home computers (docs/EASTER-EGGS.md).
/// A personal motto goes in DH0:s/user-startup as an ECHO line.
const KOANS: &[&str] = &[
    "Svaka ideja ima svoje mesto. / Every idea has its place.",
    "OS od ljudi, za ljude. / An OS by people, for people.",
    "Nismo iz svemira, ali naš sistem jeste. / We are not from outer space, but our system is.",
    "We all float down here. (Stephen King, It)",
    "Fear is the mind-killer. (Frank Herbert, Dune)",
    "Any sufficiently advanced technology is indistinguishable from magic. (Arthur C. Clarke)",
    "My God, it's full of stars! (Arthur C. Clarke, 2001: A Space Odyssey)",
    "It's a dangerous business, going out your door. (J. R. R. Tolkien)",
    "The truth is a matter of the imagination. (Ursula K. Le Guin)",
    "Ulla! (H. G. Wells, The War of the Worlds)",
    "Don't panic. (Douglas Adams)",
    "Greetings, my friend. We are all interested in the future. (Plan 9 from Outer Space)",
    "AmigaOS: the computer is your girlfriend.",
    "RISC OS: first to rule ARM.",
    "ZX Spectrum: oh my God... it's full of... 8 colours, twice as bright!",
    "Commodore: captain of the starship.",
    "Prošlost u osnovi, budućnost u pogledu. / The past underneath, the future in view.",
];

/// HAIKU: the system speaks in verse now and then, 5, 7 and 5 syllables.
const HAIKU: &[&[&str]] = &[
    &["Kod se budi tih,", "pikseli traže svetlost,", "ekran zine dan."],
    &["Quiet code awakes,", "pixels reaching for the light,", "the screen yawns at dawn."],
    &["Nešto nije tu,", "bajtovi lutaju tmom,", "Dijana čuva."],
    &["Something is not here,", "bytes wander in the darkness,", "Dijana keeps watch."],
    &["Miš čeka miran,", "misli se skupljaju tu,", "pritisni Enter."],
    &["The mouse waits in peace,", "thoughts are gathering somewhere,", "press Enter, my friend."],
];

fn koan() {
    let i = (neo_rt::clock() % KOANS.len() as u64) as usize;
    println!("{}", KOANS[i]);
}

/// Roots eggs (step 385, docs/RASTA-THEME.md): our own lines and folk
/// sayings only, no lyrics. Inspired by: `fortune` (Unix, 1979), the dub
/// echo of King Tubby and Lee "Scratch" Perry (Jamaica, 1970s).
const ONELOVE: &[&str] = &[
    "      .-------.",
    "    .'  .---.  '.",
    "   /   / (o) \\   \\     33 1/3",
    "   \\   \\  '  /   /",
    "    '.  '---'  .'",
    "      '-------'",
    "One love. Neo is for everyone.",
    "Jedna ljubav. Neo je za svakoga.",
];
const ROOTS: &[&str] = &[
    "        \\|/ \\|/",
    "       --(  *  )--",
    "         \\ | /",
    "   ~~~~~~~~|~~~~~~~~",
    "     BOOT: | DH0:",
    "      RAM: | RAD:",
    "      /  / | \\  \\",
    "A tree without roots does not stand. (folk saying)",
    "Drvo bez korena ne stoji. (narodna)",
];
const DUB: &[&str] = &[
    "Dub!",
    "    dub ...",
    "        dub . . .",
    "            d u b   .   .   .",
    "Echo on the line, as a sound system does it.",
];
const SKANK: &[&str] = &[
    "  \\o/    o     \\o    o/   \\o/",
    "   |    /|\\    |\\   /|     |",
    "  / \\   / \\   / \\   / \\   / \\",
    "  . chk . chk . chk . chk .   (the off-beat)",
    "Dijana skanks on the off-beat. Dijana igra na kontra-dobu.",
];
const IRIE: &[&str] = &["  [ OK ]  Irie! Everything is all right.", "  [ OK ]  Irie! Sve je u redu."];

fn easter_egg(lines: &[&str]) {
    for l in lines {
        println!("{}", l);
    }
}

/// A line of text built on the stack (Neo DOS has no heap).
struct LineBuf {
    b: [u8; 96],
    n: usize,
}

impl core::fmt::Write for LineBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &c in s.as_bytes() {
            if self.n < self.b.len() {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
        Ok(())
    }
}

/// Width of the text inside the Grim Reaper box (80 columns in all).
const REAPER_WIDTH: usize = 66;
/// The top and bottom edges of the box.
const REAPER_DASHES: &str = "--------------------------------------------------------------------------------";

/// One line of the Grim Reaper box, cut or padded to the box.
fn reaper_line(args: core::fmt::Arguments) {
    let mut l = LineBuf { b: [0; 96], n: 0 };
    let _ = core::fmt::write(&mut l, args);
    let text = core::str::from_utf8(&l.b[..l.n.min(REAPER_WIDTH)]).unwrap_or("?");
    // Classic (step 494): the Amiga's frame of stars instead of lines.
    let side = if reaper_classic() { '*' } else { '|' };
    println!("  {} {:<w$} {}", side, text, side, w = REAPER_WIDTH);
}

/// The Grim Reaper's style (step 494), kept in ENVARC:guru: calm (the
/// default), classic (a frame of stars here, a red frame on the desk while
/// effects may move) or quiet (one line). GURU OFF and ON are quiet and calm.
fn reaper_classic() -> bool {
    var_value(b"guru").is_some_and(|t| t.eq_ignore_ascii_case(b"classic"))
}

/// Step 493: the last stopped program and its Guru Meditation number go to
/// ENVARC:lastguru (and RAD: when DH0: is in memory), so the next start
/// says it once, as the Amiga showed the Guru after a reset.
fn keep_last_guru() {
    let mut buf = [0u8; 512];
    let Ok(n) = neo_rt::hardware(KEYBOARD, neo_rt::HW_LAST_STOP, &mut buf) else { return };
    let report = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
    let mut l = LineBuf { b: [0; 96], n: 0 };
    let _ =
        core::fmt::write(&mut l, format_args!("{} #{}", report_field(report, "name"), report_field(report, "guru")));
    let text = &l.b[..l.n.min(VAR_TEXT)];
    let disk = VOLUMES[DH0].1;
    if !writable(disk) {
        return;
    }
    let mut b = [0u8; 40];
    let path = env_path(&mut b, "lastguru");
    let mut all = [0u8; 40 + VAR_TEXT];
    all[..path.len()].copy_from_slice(path.as_bytes());
    all[path.len()..path.len() + text.len()].copy_from_slice(text);
    if neo_rt::put(disk, &all[..path.len() + text.len()], path.len()).is_ok() && envarc_on_rad() {
        let _ = neo_rt::put(VOLUMES[RAD].1, &all[..path.len() + text.len()], path.len());
    }
}

/// At start (step 493): the program stopped last time, said once, then
/// forgotten.
fn say_last_guru() {
    let Some(text) = var_value(b"lastguru") else { return };
    let text = core::str::from_utf8(text).unwrap_or("?");
    let (name, guru) = text.split_once(' ').unwrap_or((text, ""));
    println!(
        "{} {}, Guru Meditation {}",
        tr("Prošli put je sistem zaustavio program", "Last time the system stopped a program:"),
        name,
        guru
    );
    let mut b = [0u8; 40];
    if envarc_on_rad() {
        let _ = neo_rt::remove(VOLUMES[RAD].1, env_path(&mut b, "lastguru"));
    }
    let _ = neo_rt::remove(VOLUMES[DH0].1, env_path(&mut b, "lastguru"));
    set_var("lastguru");
}

/// GURU DETAILS (step 491): the registers and the return addresses.
fn guru_details() {
    let mut buf = [0u8; 1024];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_LAST_STOP, &mut buf).unwrap_or(0).min(buf.len());
    if n == 0 {
        println!("{}", tr("Od starta nijedan program nije zaustavljen.", "No program has been stopped since start."));
        return;
    }
    let report = core::str::from_utf8(&buf[..n]).unwrap_or("");
    println!(
        "{} ({}), Guru Meditation #{}",
        report_field(report, "name"),
        report_field(report, "reason"),
        report_field(report, "guru")
    );
    println!("  at {}, detail {}", report_field(report, "at"), report_field(report, "detail"));
    let mut any = false;
    for l in report.lines() {
        if let Some(r) = l.strip_prefix("regs ") {
            any = true;
            println!("  {}", r);
        } else if let Some(t) = l.strip_prefix("trace ") {
            println!("  {} {}", tr("Povratne adrese:", "Return addresses:"), t);
        }
    }
    if !any {
        println!("  {}", tr("Registri dolaze sa ARM-om kasnije.", "The registers come on ARM later (AMD64 first)."));
    }
    println!("  {}", tr("Imena funkcija iz ELF-a: sledeći deo.", "Function names from the ELF: the next part."));
}

/// GURU SAVE (step 491): the report as a text file, RAM:guru-report.txt
/// (and DH0: when it can be written), for a bug report.
fn guru_save() {
    let mut buf = [0u8; 1024];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_LAST_STOP, &mut buf).unwrap_or(0).min(buf.len());
    if n == 0 {
        println!(
            "{}",
            tr(
                "Od starta nijedan program nije zaustavljen. Nema šta da se sačuva.",
                "No program has been stopped since start. Nothing to save."
            )
        );
        return;
    }
    const NAME: &str = "guru-report.txt";
    const HEAD: &str = "Neo Boing Platinum OS: Grim Reaper report (GURU SAVE)
";
    let mut all = [0u8; 1200];
    let mut at = 0;
    for part in [NAME.as_bytes(), HEAD.as_bytes(), &buf[..n]] {
        all[at..at + part.len()].copy_from_slice(part);
        at += part.len();
    }
    match neo_rt::put(VOLUMES[2].1, &all[..at], NAME.len()) {
        Ok(_) => println!("{} RAM:{} ({} bytes)", tr("Sačuvano u", "Saved to"), NAME, at - NAME.len()),
        Err(e) => Shell::say_write_error("RAM:guru-report.txt", e),
    }
    if writable(VOLUMES[DH0].1)
        && !neo_rt::volume_in_memory(VOLUMES[DH0].1)
        && neo_rt::put(VOLUMES[DH0].1, &all[..at], NAME.len()).is_ok()
    {
        println!("{} DH0:{}", tr("I u", "And to"), NAME);
    }
    println!(
        "{}",
        tr("COPY RAM:guru-report.txt USB0: ga stavlja na stik.", "COPY RAM:guru-report.txt USB0: puts it on a stick.")
    );
}

/// The value of `field` in the kernel's report (`field value` lines).
fn report_field<'a>(report: &'a str, field: &str) -> &'a str {
    report.lines().find_map(|l| l.strip_prefix(field).and_then(|v| v.strip_prefix(' '))).unwrap_or("?")
}

/// The Grim Reaper box for the last program the system stopped: what,
/// why, where, its Guru Meditation number and what you can do. Calm: no
/// red, no blinking, nothing to click away; the prompt comes right after.
/// Returns false when no program was stopped. `again` is set for GURU,
/// which shows an older report. Inspired by: Guru Meditation (AmigaOS
/// 1.x, 1985) and the Grim Reaper crash requester (AmigaOS 4.0, 2006).
fn grim_reaper(again: bool) -> bool {
    let mut buf = [0u8; 512];
    let n = match neo_rt::hardware(KEYBOARD, neo_rt::HW_LAST_STOP, &mut buf) {
        Ok(n) => n.min(buf.len()),
        Err(e) => {
            println!("GURU: cannot ask the kernel ({:?})", e);
            return true;
        }
    };
    if n == 0 {
        return false;
    }
    let report = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let f = |name| report_field(report, name);
    println!("  .-- Grim Reaper {}.", &REAPER_DASHES[..REAPER_WIDTH - 14]);
    reaper_line(format_args!("{} was stopped: {}", f("name"), f("reason")));
    reaper_line(format_args!("at {} ({})   Guru Meditation #{}", f("at"), f("detail"), f("guru")));
    if again {
        reaper_line(format_args!("Programs stopped since start: {}", f("stopped")));
    } else {
        reaper_line(format_args!("Neo DOS and your other programs are fine."));
    }
    reaper_line(format_args!("Continue: just type on.  GURU AGAIN: run it again."));
    reaper_line(format_args!("GURU: this report again.  GURU OFF: one line from now on."));
    println!("  '{}'", &REAPER_DASHES[..REAPER_WIDTH + 2]);
    true
}

/// GURU [AGAIN|OFF|ON]: the Grim Reaper report on the last stopped
/// program, run it again, or keep the next ones to one line.
fn guru(shell: &mut Shell, arg: &str) {
    let is = |w: &str| arg.eq_ignore_ascii_case(w);
    if arg.is_empty() {
        if !grim_reaper(true) {
            println!("No program has been stopped since start. Nothing to meditate on.");
        }
    } else if is("again") || is("restart") {
        if shell.stopped_len == 0 {
            println!("GURU AGAIN: no program was stopped in this Neo DOS.");
            return;
        }
        let mut name = [0u8; 32];
        let n = shell.stopped_len;
        name[..n].copy_from_slice(&shell.stopped[..n]);
        let name = core::str::from_utf8(&name[..n]).unwrap_or("?");
        println!("Running {} again.", name);
        shell.run(name);
    } else if is("details") || is("detalji") || is("regs") {
        guru_details();
    } else if is("save") || is("sacuvaj") || is("sačuvaj") {
        guru_save();
    } else if is("off") || is("style quiet") {
        shell.reaper_quiet = true;
        println!("A stopped program now gets one line. GURU shows the full report.");
        if arg.len() > 3 {
            setenv("SAVE guru quiet");
        }
    } else if is("on") || is("style calm") {
        shell.reaper_quiet = false;
        println!("A stopped program gets the Grim Reaper box again.");
        if arg.len() > 3 {
            setenv("SAVE guru calm");
        }
    } else if is("style classic") {
        shell.reaper_quiet = false;
        setenv("SAVE guru classic");
        println!("Classic: a frame of stars here, a red frame on the desk (not with EFFECTS OFF or reduced motion).");
    } else {
        println!("GURU [AGAIN | DETAILS | SAVE | OFF | ON | STYLE CALM|CLASSIC|QUIET]");
    }
}

fn help() {
    // Each part is wrapped at the terminal's 80 columns on whole words
    // (the Threadripper report showed words cut at the window's edge).
    const PARTS: [&str; 20] = [
        "Help and the desk: HELP TOPICS (Help for the whole system), HELP <topic> [DO | OPEN | WATCH]; TOUR FROM WINDOWS|MAC|AMIGA|LINUX (tips for switching); THEME [SHOW | TEST | SAVE <file> | LOAD <file>] (a theme file, put in use at once); ICONS (the Neo icons), SOUNDFONT the sound fonts (LIST, USE <font>|AUTO|OFF, PLAY <moment>, MOMENTS, MAKE <name>, INFO; yours in SOUNDS:), CLICKS ON|OFF the clicks you feel, ICONS SETS (a set for every look), ICONS SET <set>|LOOK|MINE, ICONS EDIT (the icon editor); THUMB [picture] (a thumbnail, kept in the cache); NOTIFY [DONE|WARN] <text> (a notification on the desk; NOTIFY alone lists them); GFX MODE (the mode, the refresh and the 1920 x 1080 plan).",
        "Files: DIR [vol:] [pattern], TYPE <file>, MORE <file>, CD <vol:>, INFO, WRITE <file> <text>, ECHO <text> [> or >> <file>], COPY <from> <to> (or <pattern> <place>), MOVE, RENAME <from> <to>, DELETE <file or pattern>, TOUCH <file>, TREE [vol:], EDIT <file> (a line editor), HISTORY. Patterns take * and ?.",
        "Text: HEAD, TAIL <file> [n], WC, SORT, UNIQ, TAC, NUMBER <file>, CMP <a> <b>, HEXDUMP <file> [n], SEARCH <word> [vol:] (inside files), FIND <part> [vol:] (in names), REPLACE <file> <old> <new>.",
        "Scripts: EXECUTE <script>, SET <name> <text> and $name, IF [NOT] EXISTS <file> <cmd>, IF [NOT] <a> = <b> <cmd>, IF WARN|ERROR|FAIL <cmd>; in a script IF ... ELSE ... ENDIF blocks, ASK \"<question>\" (yes = WARN), SKIP <label> [BACK] and LAB <label>, FAILAT <n>, QUIT [<rc>]; RC the last return code; <COMMAND> ? its template (AmigaDOS style); patterns #?, ~(...), [a-z], [~a-z], % and 'x; FOR <name> IN <words> DO <cmd>, REPEAT <n> <cmd>, WAIT <seconds>, ALIAS <name> <text>, CALC <sum> with decimals, % (15 % of 2400), ^ and units (CALC 72 F in C; SR RACUNAJ), CONVERT <number> <unit> TO <unit> (inches, feet, miles, pounds, F, gallons, mph, GB, hectares and more; SR PRETVORI ... U ...), RATE [<code> <dinars>] currency rates you type yourself, never fetched (SR KURS; CONVERT 10 EUR TO RSD), DO and Win+Space answer a sum or a conversion at once, TODAY the day's tasks and recent work (TODAY ADD <task> [WITH <file>], DONE|PIN|UNPIN|OPEN <n>, WITH <n> <file>, CLEAR, RULES the sorting rules you can see and switch, no AI; SR DANAS DODAJ, GOTOVO, ZAKAČI, OTVORI, OČISTI, PRAVILA), ASSIST <file> help with a text without a model: key sentences picked from it, dates and deadlines (DATES ADD puts them into Today), related files, the next step; F8 in Quill (ASSIST alone what waits, ASSIST NOTES [ADD] the notes with a date; SR POMOZI), LIGHTS [OFF|ON] the thin status strip under the menu bar: amber waits for you, cyan tasks open, green all done; a click on it says why (SR SVETLA).",
        "Settings: SETENV [SAVE] <name> <text> (SAVE keeps it in ENVARC: on DH0:; SETENV SAVE alone keeps all of ENV:), GETENV <name>, UNSETENV [SAVE] <name>, ENV (what is set), ENVARC (what is kept). ENVARC: is loaded at start and is protected: DELETE <file> FORCE if you mean it. Keyboard: SETENV SAVE kbd us|sr|cyr (Alt+Shift and the Bar do it themselves).",
        "Looks: LOOKMENU (or LOOKS, IZGLED) picks Neo Silver, ICE Look, ICE 8 or Roots and keeps it in ENVARC:look; A there asks at every start, N never. SETENV look ice8 does it by hand; Win+L switches at once. SETENV look srbija is Ja volim Srbiju (I love Serbia): everything in Cyrillic, the prompt Бре>, RECNIK (the joke dictionary; RECNIK DODAJ word = meaning adds yours, RECNIK LISTA, RECNIK DANA), BRE, and Cyrillic names such as ДИР and ПОМОЋ.",
        "Bin: DELETE keeps a copy in the Bin (Dijana); BIN lists it, RESTORE <name>, EMPTYBIN.",
        "TEMP: (or T:) is RAM:t/, for things made for a moment: empty after every restart, files older than TEMPHOURS (24) hours cleaned away. TEMP: alone goes there, TEMP tells what is in it, TEMP CLEAN empties it now (and DH0:t/), TEMPHOURS <n> changes the hours. ASSIGN lists every name, as on the Amiga: SYS:, C: (the programs), S: (scripts: DH0:s/ then BOOT:s/), L:, LIBS:, DEVS:, PREFS:, TOOLS:, EXPANSION:. ASSIGN <name:> <place> [ADD|PREPEND|DEFER|PATH] makes your own name (several places under one), ASSIGN <name:> REMOVE, ASSIGN SAVE and LOAD (ENVARC:assigns, loaded at start). STARTUP shows what ran at start (BOOT:s/startup-sequence first), STARTUP SKIP leaves your scripts out once.",
        "Screen: GRAB [DH0] one picture of the screen into TEMP:; RECORD <seconds> [fps] [DH0] records the screen while you work (up to 10 a second, 600 s), RECORD STOP ends it, RECORD alone tells how far it is. The pictures are QOI files; scripts/rec-to-video.sh makes an MP4.",
        "Disk: DU [vol:] (files and bytes), NEWEST [vol:] (last written), CRC <file> (CRC-32). MOUNT lists every disk and partition (FAT, exFAT, NTFS ...); MOUNT DH1 DH0 3 takes partition 3; DISMOUNT USB0: before you pull a stick out.",
"First steps: TOUR shows Dijana's tour of the desk (also Help and the Neo menu); TOUR DONE keeps it away at the start, TOUR AGAIN brings it back.",
        "Versions: VER (the system, its build and the kernel), VER <program> (its $VER string), VER ALL (every program on BOOT:).",
        "System: DATE (or TIME) in UTC, RUN <program> (or just its name), BOOTLOG [page|word], USB, PCI, CPU, PROFILE the CPU profile (FPU, MMU), SOUND the sound card (SOUND TEST plays a chime; FRULA, KUCANJE, TRUBA the sounds of Ja volim Srbiju; SOUND CARDS every card, SOUND TEST LEFT|RIGHT one side, SOUND WHY why no sound, SOUND OUT HDMI|LINE|FRONT where it plays), GOODBYE the goodbye screens on shutting down (ON, OFF, TEST), LIBSTAT the libraries in LIBS: and what sharing them would save, MEM the memory, BENCH memory and processor speed against a Pi 5, Zen 2 and Intel PCs (BENCH SAVE writes an anonymous result file; BENCH STANDARD runs the work of sysbench to compare with Linux; BENCH APPS the speed profiles for GIMP, Inkscape and Kdenlive, BENCH APPS SAVE keeps one) (AVAIL: VRAM, RAM and DISK the Amiga way, then every volume; AVAIL VRAM|FAST|DISK one row, AVAIL FUN a wink, AVAIL RAM:|RAD:|BOOT:|DH0: one volume), PROCS (or TASKS, STATUS) the tasks with their processor time (BREAK <task> stops a program, PAUSE and RESUME hold it), SENSORS the processor's temperature, CARETAKER both on the desk, DRAWER <volume:> the files as icons made from the files (DATATYPE <file> says what one is), ICONIFY the newest window as an icon on the desk (ICONIFY BACK), KEYS FROM <system> the key table for newcomers (Windows, Mac, Amiga, Linux, QL, console, rare), EFFECTS the eye candy (OFF, CALM, FULL, CUSTOM; Win+E), NIGHT ON|OFF|1|2|3 the night light, ZOOM ON|OFF|1.5..8 [LENS|FULL] [INVERT] the magnifier (Win+plus, Win+minus, Win+Esc), CRT ON|OFF Neo DOS as a Galaksija screen, ACCESSORY [<name>] the desk accessories, CLIPS ALBUM [<album> [page]|ADD|PICK|DEL] scrap albums, LEVEL USER BEGINNER|INTERMEDIATE|ADVANCED your level, MERGE <template> WITH <table.csv> one letter per row (MERGE LABELS <table.csv> address labels), GFX the graphics card and monitor (GFX MODES, GFX EDID over the cable, GFX PROFILE EFFICIENT|PRO|HDR, GFX CARD what Neo aims for on this card), SOUND STUDIO or EVERYDAY the sound profile, NET the network (NET PING), FSCHECK the disk's checksums, IOSTAT what every disk did and how fast (IOSTAT BATCH many reads in one call), HANGS what the freeze finder saw (a stuck lock or a desk that stopped drawing) [TEST [STUCK]], MEM NUMA the memory nodes, SYSCHECK checks the system (BOOT:) against its SHA-256 list, SECUREBOOT the chain of trust from the firmware to BOOT:, QUILL LETTER <file.md> an official letter, QUILL MAIL <file> TO <address> an .eml for mail, TALAS (WAVE) the sound editor of Gramophone (TALAS OPEN <file.wav>, VIEW, PLAY, CUT, FADE, NORMALIZE, ECHO, UNDO, SAVE; MARK, REGION, MARKS, SPLIT markers and regions; TRY, BYPASS, APPLY a live preview; BATCH <pattern> <effect> many files; neo-wave.library), DISC disc images (DISC IMAGE <folder/> TO <file.iso>, INFO, LIST, CHECK <image> [sum], CONVERT <bin|cue|img|mdf|nrg> TO <file.iso>; neo-disc.library), VOYAGER About Voyager and its platinum ball, HASH <file> [SHA256|CRC32], TIMEIT <command>, NEWER <a> <b>, PATHPART DIR|FILE|BASE|EXT <path>, TEE <file> <command>, REQUESTSTRING, REQUESTCHOICE, WAITFOR <file>, BATTERY, NETSTAT, QUOTE (from MorphOS), FREEZE and THAW <task|name>, LINK <command> and neo: links (neo:prefs/<word>, neo:dos/<command>, neo:folder/<path>), RITAM a drum machine (Ritam 8: RITAM kick=X...x... snare=....X... TEMPO=90), KISELINA a bass line (Kiselina 3: KISELINA C2 C2 C3 - ACCENT=x... SLIDE=..x.), SAMPLES the CC0 sounds in SAMPLES: (LIST, MAKE, <name>), BASIC Neo BASIC (BASIC <file> a program, BASIC <statements> one line; DOS and LUX inside; neo-basic.library), LOOK the looks with their colours, resident, progress bar and sounds (neo-look.library; ERA <year> the look of a year, RETRO, TURBO, NIGHTCAT, GEM DROP, GLASS SOLID their switches, SOUNDBOX SKIN, THEME CENTRAL, ANIM the animated corner, RESIDENT who lives on the Bar, SOUNDSET the look's system sounds), LOCALE dates, plurals, cases and catalogs in Serbian and English (LOCALE PLURAL <n>, LOCALE CASES <word>; neo-locale.library), LUX the actions programs declare (LUX <program> <action> does one; neo-lux.library), HW the devices by class from neo-hw.library (HW USB one class, HW WATCH [seconds] what is plugged in or pulled out, HW SENSORS the temperature), HWCHECK this computer's devices (works, needs something, not yet), DRIVERS what they need (DRIVERS SAVE the list), PART the disks and their partitions, INSTALL PLAN the Installer's plan (a dry run; INSTALL DO <disk> carries it out, INSTALL DO WHOLE <disk> takes an empty disk, BACKUP <volume:> everything of yours in one .timetrip file (RESTORE <file>.timetrip shows what would change, RESTORE <file> DO <date> brings it back with a return ticket), ENVARC VERSIONS <name> the last ten values of a setting (ENVARC RESTORE <name> <n>), INSTALL UPDATE <disk> refreshes an installed Neo from a newer stick (your files stay), INSTALL GROUPS what to install (SMALL, ALL or groups), INSTALL CHECK shows what is installed, INSTALL UNDO <disk> takes it away), RESCUE GPT the partition table's rescue (CHECK, SAVE, REPAIR, RESTORE), DUALBOOT Windows and Linux beside Neo (DUALBOOT SCRIPT for Windows' boot menu, DUALBOOT LIST the firmware's boot list, DUALBOOT WINDOWS restarts into Windows once, DUALBOOT FIRST NEO|WINDOWS which one the firmware starts by itself, DUALBOOT KEEP ON keeps Neo first after Windows updates, DUALBOOT MENU NEO|CLASSIC the start menu's look), ACCESS accessibility (CONTRAST DARK|LIGHT|OFF in every program, motion, POINTER 1|2|3|BLACK|WHITE, sticky keys, focus, captions for sounds, KEYS), SCALE 100|125|150|175|200 the size of the desk, menus, windows and text, RESTART (saves the state, then warm; RESTART FULL through the BIOS), STATE the state snapshots (SAVE, FORGET, AUTO <minutes>|OFF), PREFS the settings (PREFS ADVANCED, PREFS FIND <word>, PREFS <words> also in the words of Windows, Mac and the Amiga: PREFS wallpaper, PREFS control panel sound), FILENOTE <file> \"<note>\" a note on a file (FILENOTE LIST, FILENOTE FIND <word>; DIR shows it), NTP [server] sets the clock from the network, TZ <zone> the time zone (DATE shows the local time; TZ LIST), ROUTE, TRACE <host>, NSLOOKUP <name>, EVENTS the event scripts in DH0:s/ (on-start, on-network, on-stick, on-shutdown; EVENTS TEST <event>, EVENTS OFF|ON), ZIP LIST|TYPE <file.zip>, UNPACK <file.zip> [TO <folder/>], PACK <file.zip> <folder/|pattern> (neo-zip.library), LESSONS the lessons in a window (Help › Learning › Lessons…; LEARN <program> WINDOW a card beside the program, LEARN CARD CHECK|NEXT|AGAIN|CLOSE), DISKHEALTH the NVMe disk's health and a verdict, IMAGE WRITE <image> TO <USB0|USB1> [YES] an image to a whole stick (checked by its .sha256 and by reading back), DISKS every NVMe drive (DISKS SPEED how fast it reads), USB SPEED how fast each USB disk reads and whether over UAS, CHARSETCONVERT <from|AUTO> <to> <file> [<new file>] old texts in CP1250, CP1251, ISO-8859-2/5, CP852, CP855, YUSCII to UTF-8 and back (GUESS <file>, LIST), TESTER the tester's desk (WINDOW the list as a window with boxes and comments, Help › Testing; TASKS, PASS|FAIL|SKIP <n> [note], NOTE <n> <text>, GO task by task, EXPORT to USB0: as TXT and MD, REPORT), GRAB TO <TEMP|DH0|USB0|AUTO> where screen pictures go (Win+Shift+P a picture, Win+Shift+R a recording), CALENDAR [DAY|WEEK|MONTH|YEAR|HOLIDAYS] [yyyy-mm] with Serbia's holidays (CALENDAR IN|OUT zooms one level), ENERGY what the processor draws (ENERGY PRICE <din/kWh>), OFFLINE [ON|OFF|<from>-<to>] the Offline day (with the Paper look; PAPER ON|OFF by hand), SPEED [BUDGET] start against the speed budget, UNDO [LIST] and REDO the system undo list (Win+U, Win+R), FIND ALL <word> one search across the system (Win+Space), WHATNOW [DO|LIST] what now after an error, QUICK [<item> ON|OFF] the Quick panel (Win+A), PREFS HERE <program> its settings in place (Win+comma), DESK PAGES 3|1 and DESKPAGE 1|2|3 Work, Favourites and Play, CLOCK ANALOG|DIGITAL, METER GAUGES ON|OFF, EFFECTS FEWER|MORE, SPELL <file> [FIX] common mistakes (SPELL EKAVSKI|IJEKAVSKI|OBA the pronunciation), SHEET <file.csv|file.xlsx> [CELL A1|SAVE <file.csv|file.xlsx>] a table with formulas, RECIPE SAVE|SHOW|APPLY all your settings in one file, SHELF files parked while you work (ADD, REMOVE, CLEAR, COPY TO), GPX <file> a track's distance, climb and time, NEWS [<file>] a saved feed's titles, SPEAK <text> a small robot voice, STREETS <text|file> street addresses with map links, MODCHECK <file> a module's header and SHA-256, SAVER STARS|BOING|CLOCK|GLANCE|OFF|TEST|<minutes> the screen saver (GLANCE: dark, time, date, new notifications), PROGDATA [<program>|EXPORT|REMOVE] each program's drawer in PROGDATA:, QUILL WRITE <text> writes without saving (QUILL TITLE, QUILL LAST), PIN|UNPIN <program> <action> the front row of LUX <program>, FX TEST ms per frame for each effects profile, LAYOUT CLASSIC|WINDOWS where things are (Alt+F4 closes a window), TIMER <minutes>|OFF a timer on the desk, STOPWATCH START|LAP|STOP, CAL [yyyy] a small month with week numbers (CAL SLAVA <dd.mm> <name>; a click on the Bar's clock), SIMPLE ON|OFF one switch for a simple Neo (SIMPLE <program> ON|OFF), VIDEO TITLES Serbian titles (VIDEO TITLE <kind> <text>), MOUNT RESCAN the SATA ports again, GLYPH ON|OFF the light strip on the Bar, TRUST ON|OFF trust colours on the title bars, CONCERT ON|OFF the light show with music, LOOK FOR <program> <look> a program's own look, SLOGAN the slogan of the day, DIR <file.zip>/ inside an archive (and DIR <image.iso>/), ADDRESS <port> <command> drives a program (ADDRESS ALLOW <port> for scripts), MACRO RECORD|STOP|PLAY|BASIC <name> keeps what you type, TTP <command> asks for its parameters, PLUMB <text> sends a link, file or address where it belongs (PLUMB RULES), FAVS ADD|LIST|RUN eight favourites, PICTO <name> a pictogram, STARTER the first-start questions, TABLE <file.csv> [WHERE c=v] [SORT c] [COLS a,b], OUTBOX ADD|LIST|UNDO letters that wait, TEMPLATE USE <name> <file> [TO <who>], MEETPOINT SET|LIST meeting points, ASSIGN LAYERS <name:> [file], WHATNOW after an error, FOCUS WORK|STUDY|SLEEP|READING|CUSTOM|OFF notifications wait (FOCUS ALLOW <names>), AMBIENT RAIN|SEA|CAFE|KAFANA|RADIO|LOOK|OFF a quiet bed of sound (VOLUME 0-100, STATE ON|OFF copying and a full disk as sound), RADIO radio stations, Serbian ones first (RADIO LIST srb, FIND, GENRE, PLAY <words|number|http://…>, ADD), GAMEMODE ON|OFF|AUTO, SOUNDPROFILE NORMAL|SILENT|MEETING|OUTDOOR|OFFLINE [UNTIL 14:00|1H|TOMORROW], INSTEAD <Windows program> the Neo one, DO <words> opens the program for what you want to do (DO write a letter, DO play music), QUESTIONS which confirmations Neo kept and which it replaced by undo, MENUS LEARN ON|OFF the items used most on top, nothing hidden (MENUS RESET forgets), WINDOW SNAP LEFT|RIGHT|FULL|BACK|TOPLEFT|TOPRIGHT|BOTTOMLEFT|BOTTOMRIGHT the window in front (Win+arrows), WINDOW LAYOUT TWO|THREE|BIG|FOUR the windows in front, WINDOWS ALL every window at a glance (Win+Tab; Alt+Tab the quick switch), SESSION [BACK|FORGET] the documents left open by a crash or a power cut (Quill keeps unsaved text beside the file as <file>.neo-keep), TREASURY REACH <group> what it can reach, RESTOREPOINT [BACK] the settings from before the last update, BOOKMARKS IMPORT <file>|FIND|WHERE, KEYMAP FROM WINDOWS the keyboards Windows had, OPENLIBRARY <name> [<version>] asks for a library with a lowest version, ABOUT <program> one About window, TUNE [TEST|USE|OFF|SHOW|WINDOW] measures this PC and keeps the fastest ways, COLOUR [#rrggbb] the colour picker with a pipette, UI BUTTONS LOOK|FLAT|SOFT|ISKRA the buttons in programs, CLASSES the classes of neo-ui.library (UI NEW|TEXT|SET|GET|NOTIFY|CLICK|SHOW|LIST|CLEAR objects, attributes and notes from Neo DOS), COMEOVER WINDOWS [PRETEND] [USER <name>] your Documents, Pictures, Music, Videos, Desktop and bookmarks from a Windows disk (copied, never moved), CPU FIT the Neo build for this processor, VAULT LOCK|OPEN|STATUS <folder/> <passphrase> a locked folder, VIDEO INFO <file>|ENGINE|PRESETS, CONVERT <file> TO CYR|LAT|TSV|CSV|TXT, AMIGA ROMS finds Kickstarts, PATHBAR <path> the breadcrumb, ONEJOB ON|OFF large and simple, TRACKER [<file>] [PLAY] a tracker tune, EASIER 1..5 text size and contrast in one slider, HANDS keys and the mouse for your hand (also MOUSE, KEYREPEAT, ACCESS SLOW|BOUNCE|MOUSEKEYS), ACCESS COLOURS PROTAN|DEUTAN|TRITAN|GREY [SCREEN] colours for your eye, ACCESS FONT READABLE a clearer font, OSK ON|OFF|TOP|BOTTOM|DWELL <ms> the on-screen keyboard, QUIET ON|OFF sounds, motion and notifications at once, LOOK TRY <look> then LOOK KEEP or LOOK BACK, CONTINUE [n] the recent work, SENDTO <file> SHELF|USB|DH0|LETTER|MAIL <address>|PRINTER, ACTIONS <pattern> [n] quick actions on files, PHOTOS IMPORT [<folder>] new photos into DH0:Photos/, SUBTITLES <video> its subtitles, ATTR <file> key=value and QUERY key=value attributes, OPEN <file> with its program (OPENWITH .ext <command>), Ctrl+R searches the history (kept across restarts), DRIVERS MAP who drives each device (DRIVERS TRY <id> NATIVE|LINUX, DRIVERS BACK <id>), SPEED HISTORY the last starts, SPEED ANSWER how fast the desk answers clicks (the 100 ms rule), GESTURES the actions for mouse, keys and touch (GESTURES HOLD ON|OFF the long press), CLIPS PLAIN the clip as plain text, HELP SHORT twelve commands to start with (HELP FULL all), EXPERT ON|OFF the expert rows in PREFS, FIXIT fix my computer, MEMGUARD [<1..50>|OFF] the low memory guard, HITS [CLEAR] what Fortress stopped this session, LAWBREAKER the known hit as a test, PRIVACY ON|OFF no camera, screen pictures or recordings, LOOK PICK [1|2|3] three looks, LOOK PHOTO <picture.jpg> a look from a photo, BACKUP STATUS the last backup, KEYS the keys of the desk, CONVERT <file> what it can become, FIND ALL type:|size>|in: filters, ANYWHERE PACK|INFO|RUN .neoapp packages (LOOK INSIDE <package>), ENFORCER ON [TINY|SMALL|FULL] [DATESTAMP] [QUIET]|OFF how much a hit says, BEDEM the kernel heap walls (start menu: debug), FINDHIT [LAST|<address>] where a hit was, PLAY <folder> every WAV, the place kept, AUTOSAVE ON|OFF [<program>] and EVERY <seconds>, TOUR CARDS five cards, LOCALECHECK [sr|en] strings missing in a language, DOWNLOADS [DO] files from DH0:Downloads/ where they belong, FIND ALL new:<days>, CONVERT <file.md> TO HTML, QUILL MAP <file> \"<place>\", BASIC SHOW <file> SR|EN|CIR and LANG KEYWORDS the keywords in two languages, Tab completes a command's name, LOGOFF the log off screen and the lock, CLIPS the last clips, DISC MOUNT <image> as CD0:, <command> > <file>, >> and | between commands, WIZARD (VODIC) the guides: language, look, sound, install and yours in DH0:guides/ (WIZARD <name> [LEVEL=GUIDE|ESSENTIAL|EXPERT] [PRETEND] [SCRIPT] [ANSWERS=<file>] [SAVE=<file>] [ALL]; WIZARD RESUME goes on with a stopped guide, WIZARD UNDO takes the last one back, WIZARD MAKE FROM=<script|HISTORY> AS=<name> makes one from what you did, WIZARD CATALOG <name> writes its texts as SR Latin, SR Cyrillic and EN catalogs in DH0:catalogs/ (LOCALE CATALOG <name>.en <key> reads one); WIZARD LEVEL keeps the level; WIZARD ? the template; <COMMAND> ? for HW too), VERSION (or VER), KOAN, HAIKU, HELP, ENDCLI.",
        "When a program is stopped, the Grim Reaper box tells what and where, with its Guru Meditation number; Neo DOS and the rest carry on. GURU shows the last one again, GURU AGAIN runs that program again, GURU DETAILS the registers and return addresses, GURU SAVE writes RAM:guru-report.txt, GURU OFF (or ON) keeps it to one line, GURU STYLE CALM|CLASSIC|QUIET is kept in ENVARC:. On the desk the Grim Reaper window has Continue, Restart, Details and Save report; the next start says the last Guru number once.",
        "A mistyped command gets a \"Did you mean\" (BOOT.LOG finds BOOTLOG).",
        "Arrows, Home, End and Delete edit the line; Up and Down bring back earlier ones.",
        "Ctrl+A and Ctrl+E: start and end of the line; Ctrl+X clears it; Ctrl+C drops it (***Break).",
        "Restart: Shift+Alt+Alt (warm restart of Neo, without the BIOS, the Amiga way: either Shift, both Alt keys, any order) or Ctrl+Alt+Del. Hard reset (the whole PC, devices too): left Shift + right Shift + Esc. RESTART BIOS opens the BIOS settings. No numeric keypad needed: the digits above the letters do the same.",
        "Volumes: BOOT: (the boot image, read only), DH0: (the disk, if there is one), RAM: (your scratch disk in memory) and RAD: (in memory, kept for the system and documents); RAM: and RAD: grow with their files. USB0: and USB1: are USB sticks (FAT32 and exFAT, read and write); DH1: is a Windows or Linux partition of the disk and DH2: the next disk with files (a DATA disk), both read only.",
        "Neo DOS starts on BOOT:; a plain file name written there goes to DH0:.",
    ];
    // The same in Serbian (step 373), for SETENV lang sr or cyr; the
    // Cyrillic is made from it word by word as it is wrapped.
    const PARTS_SR: [&str; 20] = [
        "Pomoć i radni sto: HELP TOPICS (Pomoć za ceo sistem), HELP <tema> [DO | OPEN | WATCH]; TOUR FROM WINDOWS|MAC|AMIGA|LINUX (saveti za prelazak); THEME [SHOW | TEST | SAVE <fajl> | LOAD <fajl>] (fajl teme, odmah u upotrebi); ICONS (Neo ikone), ZVUCNIFONT zvučni fontovi (LIST, USE <font>|AUTO|OFF, PLAY <trenutak>, MOMENTS, MAKE <ime>, INFO; tvoji u SOUNDS:), KLIKOVI ON|OFF klikovi koje osećaš, ICONS SETS (set za svaki izgled), ICONS SET <set>|LOOK|MINE, ICONS EDIT (uređivač ikona); THUMB [slika] (sličica, čuva se u kešu); NOTIFY [DONE|WARN] <tekst> (obaveštenje na radnom stolu; samo NOTIFY ih izlistava); GFX MODE (režim, osvežavanje i plan za 1920 x 1080).",
        "Fajlovi: DIR [vol:] [uzorak], TYPE <fajl>, MORE <fajl>, CD <vol:>, INFO, WRITE <fajl> <tekst>, ECHO <tekst> [> ili >> <fajl>], COPY <odakle> <kuda> (ili <uzorak> <mesto>), MOVE, RENAME <staro> <novo>, DELETE <fajl ili uzorak>, TOUCH <fajl>, TREE [vol:], EDIT <fajl> (uređivač redova), HISTORY. Uzorci primaju * i ?.",
        "Tekst: HEAD, TAIL <fajl> [n], WC, SORT, UNIQ, TAC, NUMBER <fajl>, CMP <a> <b>, HEXDUMP <fajl> [n], SEARCH <reč> [vol:] (u fajlovima), FIND <deo> [vol:] (u imenima), REPLACE <fajl> <staro> <novo>.",
        "Skripte: EXECUTE <skripta>, SET <ime> <tekst> i $ime, IF [NOT] EXISTS <fajl> <naredba>, IF [NOT] <a> = <b> <naredba>, IF WARN|ERROR|FAIL <naredba>; u skripti blokovi IF ... ELSE ... ENDIF, ASK \"<pitanje>\" (da = WARN), SKIP <oznaka> [BACK] i LAB <oznaka>, FAILAT <n>, QUIT [<rc>]; RC poslednji povratni kod; <NAREDBA> ? njen šablon (kao u AmigaDOS-u); obrasci #?, ~(...), [a-z], [~a-z], % i 'x; FOR <ime> IN <reči> DO <naredba>, REPEAT <n> <naredba>, WAIT <sekunde>, ALIAS <ime> <tekst>, CALC <račun> sa decimalama, % (15 % od 2400), ^ i jedinicama (RACUNAJ 72 F u C), PRETVORI <broj> <jedinica> U <jedinica> (inči, stope, milje, funte, F, galoni, mph, GB, hektari i drugo; EN CONVERT ... TO ...), KURS [<kod> <dinara>] kursevi koje sam upišeš, Neo ih nikad ne skida (EN RATE; PRETVORI 10 EUR U RSD), URADI i Win+Space odmah odgovaraju na račun ili pretvaranje, DANAS zadaci za danas i skorašnji rad (DANAS DODAJ <zadatak> [SA <fajl>], GOTOVO|ZAKAČI|OTKAČI|OTVORI <n>, SA <n> <fajl>, OČISTI, PRAVILA pravila slaganja koja vidiš i menjaš, bez AI; EN TODAY ADD, DONE, PIN, OPEN, CLEAR, RULES), SVETLA [OFF|ON] tanka traka stanja ispod trake menija: žuto čeka tebe, plavo otvoreni zadaci, zeleno sve gotovo; klik na nju kaže zašto (EN LIGHTS).",
        "Podešavanja: SETENV [SAVE] <ime> <tekst> (SAVE ga čuva u ENVARC: na DH0:; samo SETENV SAVE čuva ceo ENV:), GETENV <ime>, UNSETENV [SAVE] <ime>, ENV (šta je postavljeno), ENVARC (šta je sačuvano). ENVARC: se učitava na startu i zaštićen je: DELETE <fajl> FORCE ako baš želiš. Jezik: SETENV SAVE LANG EN|SR|CYR|BOTH, ili dugme jezika gore desno. Tastatura: SETENV SAVE KBD US|SR|CYR (Alt+Shift i Traka to rade same).",
        "Izgledi: LOOKMENU (ili LOOKS, IZGLED) bira NEO SILVER, ICE LOOK, ICE 8 ili ROOTS i čuva ga u ENVARC:look; A tamo pita na svakom startu, N nikad. SETENV LOOK ICE8 to radi ručno; Win+L menja odmah. SETENV LOOK SRBIJA je izgled Ja volim Srbiju: sve na ćirilici, odziv Бре>, RECNIK (šaljivi rečnik; RECNIK DODAJ reč = značenje dodaje tvoju, RECNIK LISTA, RECNIK DANA), BRE i ćirilične naredbe kao ДИР i ПОМОЋ.",
        "Kanta: DELETE čuva kopiju u Kanti (Dijana); BIN je izlistava, RESTORE <ime>, EMPTYBIN.",
        "TEMP: (ili T:) je RAM:t/, za stvari napravljene na trenutak: prazan posle svakog restarta, fajlovi stariji od TEMPHOURS (24) sati se čiste. Samo TEMP: ide tamo, TEMP kaže šta je u njemu, TEMP CLEAN ga odmah prazni (i DH0:t/), TEMPHOURS <n> menja sate. ASSIGN izlistava sva imena, kao na Amigi: SYS:, C: (programi), S: (skripte: DH0:s/ pa BOOT:s/), L:, LIBS:, DEVS:, PREFS:, TOOLS:, EXPANSION:. ASSIGN <ime:> <mesto> [ADD|PREPEND|DEFER|PATH] pravi tvoje ime (više mesta pod jednim), ASSIGN <ime:> REMOVE, ASSIGN SAVE i LOAD (ENVARC:assigns, učitava se pri startu). STARTUP pokazuje šta je radilo pri startu (prvo BOOT:s/startup-sequence), STARTUP SKIP jednom preskače tvoje skripte.",
        "Ekran: GRAB [DH0] jedna slika ekrana u TEMP:; RECORD <sekunde> [FPS] [DH0] snima ekran dok radiš (do 10 u sekundi, 600 s), RECORD STOP ga završava, samo RECORD kaže dokle je stigao. Slike su QOI fajlovi; scripts/rec-to-video.sh pravi MP4.",
        "Disk: DU [vol:] (fajlovi i bajtovi), NEWEST [vol:] (poslednje upisano), CRC <fajl> (CRC-32). MOUNT izlistava diskove i particije (FAT, exFAT, NTFS ...); MOUNT DH1 DH0 3 uzima particiju 3; DISMOUNT USB0: pre nego što izvučeš stik.",
        "Obilazak: TOUR pokazuje Dijanin obilazak stola (i Pomoć i Neo meni); TOUR DONE ga ne pušta na startu, TOUR AGAIN ga vraća.",
        "Verzije: VER (sistem, njegovo izdanje i jezgro), VER <program> (njegov $VER), VER ALL (svaki program na BOOT:).",
        "Sistem: DATE (ili TIME) u UTC, RUN <program> (ili samo njegovo ime), BOOTLOG [strana ili reč], USB, PCI, CPU, PROFILE profil procesora (FPU, MMU), SOUND zvučna karta (SOUND TEST pušta zvonce; FRULA, KUCANJE, TRUBA zvuci izgleda Ja volim Srbiju; SOUND CARDS sve karte, SOUND TEST LEFT|RIGHT jedna strana, SOUND WHY zašto nema zvuka, ZVUK IZLAZ HDMI|ZVUČNICI|SLUŠALICE kuda svira), GOODBYE ekrani za rastanak pri gašenju (ON, OFF, TEST), LIBSTAT biblioteke u LIBS: i koliko bi deljenje uštedelo, MEM memorija, BENCH brzina memorije i procesora prema Pi 5, Zen 2 i Intel računarima (BENCH SAVE piše anonimni fajl rezultata; BENCH STANDARD pušta posao sysbench-a za poređenje sa Linuxom; BENCH APPS profili brzine za GIMP, Inkscape i Kdenlive, BENCH APPS SAVE čuva jedan) (AVAIL: VRAM, RAM i DISK na Amiga način, pa svaki volumen; AVAIL VRAM|FAST|DISK jedan red, AVAIL FUN namig, AVAIL RAM:|RAD:|BOOT:|DH0: jedan volumen), PROCS (ili TASKS, STATUS) zadaci sa vremenom procesora (BREAK <zadatak> zaustavlja program, PAUSE i RESUME ga drže), SENSORS temperatura procesora, CARETAKER (DOMAR) oba na radnom stolu, DRAWER <disk:> fajlovi kao ikone napravljene od samih fajlova (DATATYPE <fajl> kaže šta je), ICONIFY najnoviji prozor kao ikona na radnom stolu (ICONIFY BACK), KEYS FROM <sistem> tabela tastera za pridošlice (Windows, Mac, Amiga, Linux, QL, konzola, retko), EFFECTS efekti (OFF, CALM, FULL, CUSTOM; Win+E), NOCNO ON|OFF|1|2|3 noćno svetlo, LUPA ON|OFF|1.5..8 [LENS|FULL] [INVERT] lupa (Win i plus, minus, Esc), CRT ON|OFF Neo DOS kao ekran Galaksije, POMOCNI [<ime>] pomoćni programi, ISECCI ALBUM [<album> [strana]|ADD|PICK|DEL] albumi isečaka, NIVO KORISNIK POCETNIK|SREDNJI|NAPREDNI tvoj nivo, SPOJI <šablon> WITH <tabela.csv> jedno pismo po redu (SPOJI NALEPNICE <tabela.csv> nalepnice za adrese), GFX grafička karta i monitor (GFX MODES, GFX EDID preko kabla, GFX PROFILE EFFICIENT|PRO|HDR, GFX CARD šta Neo cilja na ovoj kartici), SOUND STUDIO ili EVERYDAY profil zvuka, NET mreža (NET PING), FSCHECK kontrolni zbirovi diska, IOSTAT šta je koji disk radio i kojom brzinom (IOSTAT BATCH mnogo čitanja u jednom pozivu), ZASTOJ (HANGS) šta je čuvar zamrzavanja video (zaglavljena brava ili sto koji ne crta) [PROBA [STOJI]], MEM NUMA čvorovi memorije, SYSCHECK proverava sistem (BOOT:) prema spisku SHA-256 zbirova, SECUREBOOT lanac poverenja od firmvera do BOOT:, QUILL LETTER <fajl.md> službeni dopis, QUILL MAIL <fajl> TO <adresa> .eml za poštu, TALAS (WAVE) uređivač zvuka u Gramofonu (TALAS OPEN <fajl.wav>, VIEW, PLAY, CUT, FADE, NORMALIZE, ECHO, UNDO, SAVE; MARK, REGION, MARKS, SPLIT markeri i regioni; TRY, BYPASS, APPLY pregled uživo; BATCH <šablon> <efekat> mnogo fajlova; neo-wave.library), DISC slike diskova (DISC IMAGE <fascikla/> TO <fajl.iso>, INFO, LIST, CHECK <slika> [zbir], CONVERT <bin|cue|img|mdf|nrg> TO <fajl.iso>; neo-disc.library), PUTNIK O Putniku i platinasta kugla, HASH <fajl> [SHA256|CRC32], TIMEIT <naredba>, NEWER <a> <b>, PATHPART DIR|FILE|BASE|EXT <putanja>, TEE <fajl> <naredba>, REQUESTSTRING, REQUESTCHOICE, WAITFOR <fajl>, BATTERY, NETSTAT, QUOTE (iz MorphOS-a), FREEZE i THAW <zadatak|ime>, LINK <naredba> i neo: linkovi (neo:prefs/<reč>, neo:dos/<naredba>, neo:folder/<putanja>), RITAM ritam mašina (Ritam 8: RITAM kick=X...x... snare=....X... TEMPO=90), KISELINA bas linija (Kiselina 3: KISELINA C2 C2 C3 - ACCENT=x... SLIDE=..x.), SAMPLES CC0 zvuci u SAMPLES: (LIST, MAKE, <ime>), BASIC Neo BASIC (BASIC <fajl> program, BASIC <naredbe> jedan red; DOS i LUX unutra; neo-basic.library), LOOK izgledi sa bojama, stanarom, trakom napretka i zvucima (neo-look.library; DOBA <godina> izgled te godine, RETRO, TURBO, NIGHTCAT, GEM DROP, GLASS SOLID njihovi prekidači, SOUNDBOX SKIN, THEME CENTRAL, ANIMACIJA animirani ugao, STANAR ko živi na Traci, ZVUCI sistemski zvuci izgleda), LOCALE datumi, množina, padeži i katalozi na srpskom i engleskom (LOCALE PLURAL <n>, LOCALE CASES <reč>; neo-locale.library), LUX radnje koje programi nude (LUX <program> <radnja> izvršava jednu; neo-lux.library), HW uređaji po vrsti iz neo-hw.library (HW USB jedna vrsta, HW WATCH [sekundi] šta je priključeno ili izvučeno, HW SENSORS temperatura), HWCHECK uređaji ovog računara (radi, treba nešto, još ne), DRIVERS šta im treba (DRIVERS SAVE spisak), PART diskovi i particije, INSTALL PLAN plan instalacije (proba bez pisanja; INSTALL DO <disk> ga izvršava, INSTALL DO WHOLE <disk> uzima prazan disk, BACKUP <disk:> sve tvoje u jedan .timetrip fajl (RESTORE <fajl>.timetrip pokazuje šta bi se promenilo, RESTORE <fajl> DO <datum> vraća uz povratnu kartu), ENVARC VERSIONS <ime> poslednjih deset vrednosti podešavanja (ENVARC RESTORE <ime> <n>), INSTALL UPDATE <disk> osvežava instalirani Neo sa novijeg stika (tvoji fajlovi ostaju), INSTALL GROUPS šta da instaliram (MALO, SVE ili grupe), INSTALL CHECK pokazuje šta je instalirano, INSTALL UNDO <disk> ga uklanja), SPAS GPT spas tabele particija (PROVERI, SACUVAJ, POPRAVI, VRATI), DUALBOOT Windows i Linux pored Nea (DUALBOOT SCRIPT za Windows boot meni, DUALBOOT LIST spisak firmvera, DUALBOOT WINDOWS restartuje jednom u Windows, DUALBOOT FIRST NEO|WINDOWS koji firmver sam pokreće, DUALBOOT KEEP ON drži Neo prvim posle Windows update-a, DUALBOOT MENU NEO|CLASSIC izgled menija za start), ACCESS pristupačnost (CONTRAST DARK|LIGHT|OFF u svakom programu, kretanje, POINTER 1|2|3|BLACK|WHITE, lepljivi tasteri, fokus, zvuci i na ekranu, KEYS), SCALE (VELICINA) 100|125|150|175|200 veličina radnog stola, menija, prozora i teksta, RESTART (sačuvaj stanje, pa topli; RESTART FULL kroz BIOS), STATE snimci stanja (SAVE, FORGET, AUTO <minuta>|OFF), PREFS podešavanja (PREFS ADVANCED, PREFS FIND <reč>, PREFS <reči> i rečima Windows-a, Mac-a i Amige: PREFS pozadina, PREFS control panel sound), FILENOTE <fajl> \"<beleška>\" beleška na fajlu (FILENOTE LIST, FILENOTE FIND <reč>; DIR je pokazuje), NTP [server] podešava sat sa mreže, TZ <zona> vremenska zona (DATE pokazuje i lokalno vreme; TZ LIST), ROUTE, TRACE <adresa>, NSLOOKUP <ime>, EVENTS skripte događaja u DH0:s/ (on-start, on-network, on-stick, on-shutdown; EVENTS TEST <događaj>, EVENTS OFF|ON), ZIP LIST|TYPE <fajl.zip>, UNPACK <fajl.zip> [TO <fascikla/>], PACK <fajl.zip> <fascikla/|obrazac> (neo-zip.library), LEKCIJE lekcije u prozoru (Pomoć › Učenje › Lekcije…), DISKHEALTH zdravlje NVMe diska i presuda, IMAGE WRITE <slika> TO <USB0|USB1> [DA] slika na ceo stik (provera po .sha256 i čitanjem nazad), DISKOVI svi NVMe diskovi (DISKOVI BRZINA koliko brzo čita), USB BRZINA koliko brzo čita svaki USB disk i da li preko UAS-a, CHARSETCONVERT <iz|AUTO> <u> <fajl> [<novi fajl>] stari tekstovi u CP1250, CP1251, ISO-8859-2/5, CP852, CP855, YUSCII u UTF-8 i nazad (GUESS <fajl>, LIST), TESTER Testerski sto (PROZOR lista kao prozor sa kućicama i komentarima, Pomoć › Testiranje; TASKS, PASS|FAIL|SKIP <n> [beleška], NOTE <n> <tekst>, KRENI zadatak po zadatak, EXPORT na USB0: kao TXT i MD, REPORT), GRAB TO <TEMP|DH0|USB0|AUTO> gde idu slike ekrana (Win+Shift+P slika, Win+Shift+R snimak), KALENDAR [DAN|NEDELJA|MESEC|GODINA|PRAZNICI] [gggg-mm] sa praznicima Srbije (KALENDAR UVECAJ|UMANJI zum za jedan nivo), ENERGIJA koliko procesor troši (ENERGIJA CENA <din/kWh>), BEZMREZE [ON|OFF|<od>-<do>] Dan bez mreže (sa izgledom Papir; PAPIR ON|OFF ručno), BRZINA (SPEED) [BUDGET] start prema budžetu brzine, UNDO [LIST] i REDO sistemski spisak za poništavanje (Win+U, Win+R), FIND ALL <reč> jedna pretraga za ceo sistem (Win+Space), STASAD (WHATNOW) [DO|LIST] šta sad posle greške, BRZO (QUICK) [<stavka> ON|OFF] Brzi panel (Win+A), PREFS HERE <program> njegova podešavanja na licu mesta (Win+zarez), DESK PAGES 3|1 i DESKPAGE 1|2|3 Rad, Omiljeno i Igra, SAT (CLOCK) ANALOG|DIGITAL, METER GAUGES ON|OFF, EFFECTS FEWER|MORE, PRAVOPIS <fajl> [ISPRAVI] česte greške (PRAVOPIS EKAVSKI|IJEKAVSKI|OBA izgovor), TABLICA <fajl.csv|fajl.xlsx> [CELL A1|SAVE <fajl.csv|fajl.xlsx>] tabela sa formulama, RECEPT SAVE|SHOW|APPLY sva tvoja podešavanja u jednom fajlu, POLICA fajlovi ostavljeni dok radiš (ADD, REMOVE, CLEAR, COPY TO), GPX <fajl> dužina, uspon i vreme staze, VESTI [<fajl>] naslovi sačuvanog izvora, GOVORI <tekst> mali robotski glas, ULICE <tekst|fajl> adrese sa linkom za mapu, PROVERIMODUL <fajl> zaglavlje i SHA-256 modula, CUVAR STARS|BOING|CLOCK|GLANCE|OFF|TEST|<minuta> čuvar ekrana (GLANCE: tamno, vreme, datum, nova obaveštenja), FIOKE (PROGDATA) [<program>|EXPORT|REMOVE] fioka svakog programa u PROGDATA:, PERO PISI <tekst> piše bez čuvanja (PERO NASLOV, PERO POSLEDNJI), ZAKACI|OTKACI <program> <radnja> prvi red u LUX <program>, FX TEST ms po slici za svaki profil efekata, RASPORED KLASICNI|WINDOWS gde su stvari (Alt+F4 zatvara prozor), TAJMER <minuta>|OFF tajmer na stolu, STOPERICA START|LAP|STOP, CAL [gggg] mali mesec sa brojevima nedelja (CAL SLAVA <dd.mm> <ime>; klik na sat na Traci), JEDNOSTAVNO ON|OFF jedan prekidač za jednostavan Neo (SIMPLE <program> ON|OFF), VIDEO NASLOVI srpski naslovi (VIDEO TITLE <vrsta> <tekst>), MOUNT PONOVO SATA portovi ponovo, GLYPH ON|OFF svetleća traka na Traci, POVERENJE ON|OFF boje poverenja na naslovima, KONCERT ON|OFF svetlosna predstava uz muziku, LOOK FOR <program> <izgled> izgled samo za program, SLOGAN slogan dana, DIR <fajl.zip>/ unutar arhive (i DIR <slika.iso>/), ADRESA <port> <naredba> upravlja programom (ADDRESS ALLOW <port> za skripte), MAKRO RECORD|STOP|PLAY|BASIC <ime> pamti ono što kucaš, TTP <naredba> pita za parametre, POSALJI <tekst> šalje link, fajl ili adresu gde pripada (PLUMB RULES), OMILJENI ADD|LIST|RUN osam omiljenih, PIKTOGRAM <ime> piktogram, POCETAK pitanja pri prvom startu, TABLICA <fajl.csv> [WHERE k=v] [SORT k] [COLS a,b], ODLAZNA ADD|LIST|UNDO pisma koja čekaju, SABLON USE <ime> <fajl> [TO <kome>], ZBORNO SET|LIST zborna mesta, ASSIGN LAYERS <ime:> [fajl], STASAD posle greške, FOKUS RAD|UCENJE|SAN|CITANJE|SVOJ|ISKLJUCI obaveštenja čekaju (FOKUS DOZVOLI <imena>), AMBIJENT KISA|MORE|KAFE|KAFANA|RADIO|IZGLED|ISKLJUCENO tiha zvučna podloga (GLASNOCA 0-100, STANJE ON|OFF kopiranje i pun disk kao zvuk), RADIO radio stanice, srpske prve (RADIO LIST srb, FIND, GENRE, PLAY <reči|broj|http://…>, ADD), IGRA ON|OFF|AUTO, ZVUKPROFIL OBICNO|TIHO|SASTANAK|NAPOLJU|BEZMREZE [DO 14:00|1H|SUTRA], UMESTO <Windows program> Neo program za njega, URADI <reči> otvara program za ono što želiš (URADI napiši pismo, URADI pusti muziku), PITANJA koje potvrde je Neo zadržao a koje zamenio poništavanjem, MENIJI UCI DA|NE najkorišćenije stavke na vrhu, ništa skriveno (MENIJI ISPOCETKA zaboravlja), PROZOR UZ LEVO|DESNO|CEO|NAZAD|GORE-LEVO|GORE-DESNO|DOLE-LEVO|DOLE-DESNO prozor napred (Win+strelice), PROZOR RASPORED DVA|TRI|VELIKI|CETIRI prozori napred, PROZORI SVI svi prozori odjednom (Win+Tab; Alt+Tab brza promena), SESIJA [NAZAD|ZABORAVI] dokumenti ostali otvoreni posle pada ili nestanka struje (Pero čuva nesačuvan tekst pored fajla kao <fajl>.neo-keep), RIZNICA DOSEG <grupa> šta može da dohvati, TACKAPOVRATKA [VRATI] podešavanja od pre poslednjeg osvežavanja, OBELEZIVACI UVEZI <fajl>|NADJI|GDE, TASTATURA SA WINDOWSA tastature koje je Windows imao, OTVORIBIBLIOTEKU <ime> [<verzija>] traži biblioteku sa najmanjom verzijom, OPROGRAMU <program> jedan prozor O programu, UGODI (TUNE) [TEST|USE|OFF|SHOW|WINDOW] meri ovaj računar i čuva najbrže načine, BOJA [#rrggbb] birač boja sa pipetom, UI DUGMAD LOOK|FLAT|SOFT|ISKRA dugmad u programima, KLASE klase biblioteke neo-ui.library (UI NEW|TEXT|SET|GET|NOTIFY|CLICK|SHOW|LIST|CLEAR objekti, atributi i beleške iz Neo DOS-a), PRELAZAK WINDOWS [PROBA] [KORISNIK <ime>] tvoji Dokumenti, Slike, Muzika, Video, Radna površina i obeleživači sa Windows diska (kopira, nikad ne seli), CPU FIT Neo izdanje za ovaj procesor, TREZOR ZAKLJUCAJ|OTVORI|STANJE <folder/> <lozinka> zaključan folder, VIDEO INFO <fajl>|MOTOR|IZVOZ, PRETVORI <fajl> U CIR|LAT|TSV|CSV|TXT, AMIGA ROMS nalazi Kickstart-e, PUTANJA <putanja> mrvice putanje, JEDANPOSAO ON|OFF krupno i jednostavno, TREKER [<fajl>] [PUSTI] melodija u trekeru, LAKSE 1..5 veličina teksta i kontrast jednim klizačem, TISINA ON|OFF zvuci, kretanje i obaveštenja odjednom, LOOK TRY <izgled> pa LOOK KEEP ili LOOK BACK, NASTAVI [n] skorašnji rad, POSALJIU <fajl> SHELF|USB|DH0|LETTER|MAIL <adresa>|PRINTER, RADNJE <obrazac> [n] brze radnje nad fajlovima, SLIKE UVEZI [<fascikla>] nove slike u DH0:Photos/, TITLOVI <video> njegovi titlovi, OSOBINE <fajl> ključ=vrednost i UPIT ključ=vrednost osobine fajlova, OTVORI <fajl> njegovim programom (OTVORISA .ext <naredba>), Ctrl+R traži po istoriji (čuva se i posle restarta), DRIVERS MAP ko vozi koji uređaj (DRIVERS TRY <id> NATIVE|LINUX, DRIVERS BACK <id>), BRZINA ISTORIJA poslednji startovi, BRZINA ODZIV koliko brzo sto odgovara na klik (pravilo od 100 ms), GESTOVI radnje za miš, tastere i dodir (GESTOVI DRZI ON|OFF dugo držanje), ISECCI OBICNO isečak kao običan tekst, HELP KRATKO dvanaest naredbi za početak (HELP SVE sve), STRUCNO ON|OFF napredni redovi u PREFS, POPRAVI popravi računar, MEMGUARD [<1..50>|OFF] čuvar memorije, POGOCI [CLEAR] šta je Tvrđava zaustavila u ovom radu, PREKRSILAC poznati pogodak kao proba, PRIVATNOST ON|OFF bez kamere, slika i snimaka ekrana, LOOK BIRAJ [1|2|3] tri izgleda, LOOK FOTO <slika.jpg> izgled iz fotografije, BACKUP STANJE poslednja kopija, TASTERI tasteri radnog stola, CONVERT <fajl> u šta može da se pretvori, NADJI SVE vrsta:|velicina>|u: filteri, SVUDA PACK|INFO|RUN paketi .neoapp (LOOK UNUTRA <paket>), CUVAR ON [TINY|SMALL|FULL] [DATESTAMP] [QUIET]|OFF koliko pogodak kaže, BEDEM zidovi kernel heap-a (meni za start: debug), NADJI [LAST|<adresa>] gde je bio pogodak, PUSTI <fascikla> svaki WAV, mesto se pamti, AUTOSAVE ON|OFF [<program>] i EVERY <sekundi>, TOUR KARTICE pet kartica, LOCALECHECK [sr|en] reči koje fale u jeziku, PREUZIMANJA [DO] fajlovi iz DH0:Downloads/ gde pripadaju, NADJI SVE novo:<dana>, CONVERT <fajl.md> TO HTML, PERO MAP <fajl> \"<mesto>\", BASIC SHOW <fajl> SR|EN|CIR i JEZIK KEYWORDS reči na dva jezika, Tab dopunjuje ime naredbe, ODJAVA ekran za odjavu i zaključavanje, ISECCI poslednji isečci, DISC MOUNT <slika> kao CD0:, <naredba> > <fajl>, >> i | između naredbi, VODIC (WIZARD) vodiči: jezik, izgled, zvuk, instalacija i tvoji u DH0:guides/ (VODIC <ime> [LEVEL=GUIDE|ESSENTIAL|EXPERT] [PRETEND] [SCRIPT] [ANSWERS=<fajl>] [SAVE=<fajl>] [ALL]; VODIC RESUME nastavlja prekinut vodič, VODIC UNDO vraća poslednji, VODIC MAKE FROM=<skripta|HISTORY> AS=<ime> pravi vodič od onoga što si uradio, VODIC CATALOG <ime> piše njegove tekstove kao kataloge SR latinica, SR ćirilica i EN u DH0:catalogs/ (LOCALE CATALOG <ime>.en <ključ> čita jedan); VODIC LEVEL čuva nivo; VODIC ? šablon; isto <KOMANDA> ? za HW), VERSION (ili VER), KOAN, HAIKU, HELP, ENDCLI.",
        "Kad se program zaustavi, Kosač (GRIM REAPER) kaže šta i gde, sa brojem GURU MEDITATION; Neo DOS i ostalo rade dalje. GURU ponovo pokazuje poslednji, GURU AGAIN ponovo pokreće taj program, GURU DETAILS registre i povratne adrese, GURU SAVE piše RAM:guru-report.txt, GURU OFF (ili ON) ga svodi na jedan red, GURU STYLE CALM|CLASSIC|QUIET se čuva u ENVARC:. Na radnom stolu prozor Kosača ima Nastavi, Ponovo, Detalji i Sačuvaj izveštaj; sledeći start jednom kaže poslednji Guru broj.",
        "Pogrešno otkucana naredba dobija \"Da li ste mislili\" (BOOT.LOG nalazi BOOTLOG).",
        "Strelice, Home, End i Delete uređuju red; gore i dole vraćaju ranije redove.",
        "Ctrl+A i Ctrl+E: početak i kraj reda; Ctrl+X ga briše; Ctrl+C ga odbacuje (***Break).",
        "Restart: Shift+Alt+Alt (topli restart Nea, bez BIOS-a, na Amiga način: bilo koji Shift, oba Alt tastera, bilo kojim redom) ili Ctrl+Alt+Del. Tvrdi reset (ceo PC, i uređaji): levi Shift + desni Shift + Esc. RESTART BIOS otvara BIOS podešavanja. Numerička tastatura nije potrebna: cifre iznad slova rade isto.",
        "Volumeni: BOOT: (slika za pokretanje, samo za čitanje), DH0: (disk, ako postoji), RAM: (tvoj radni disk u memoriji) i RAD: (u memoriji, za sistem i dokumente, preživi restart); RAM: i RAD: rastu sa svojim fajlovima. USB0: i USB1: su USB stikovi (FAT32 i exFAT, čitanje i pisanje); DH1: je Windows ili Linux particija diska, a DH2: sledeći disk sa fajlovima (DATA disk), oba samo za čitanje.",
        "Neo DOS počinje na BOOT:; obično ime fajla upisano tamo ide na DH0:.",
    ];
    let (parts, cyrillic) = match dos_lang() {
        2 => (&PARTS_SR, false),
        3 => (&PARTS_SR, true),
        _ => (&PARTS, false),
    };
    for part in parts {
        wrap(part, 78, cyrillic);
    }
}

/// Prints `text` in lines of at most `width` characters, broken between
/// words; the lines after the first are indented by two spaces. With
/// `cyrillic`, each Serbian word is written in Cyrillic (step 373).
fn wrap(text: &str, width: usize, cyrillic: bool) {
    let mut line = [0u8; 512];
    let (mut n, mut chars, mut words) = (0, 0, 0);
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let made = if cyrillic { cyr(word) } else { Txt::new() };
        let word = if cyrillic { made.as_str() } else { word };
        let len = word.chars().count();
        if words > 0 && chars + 1 + len > width {
            println!("{}", core::str::from_utf8(&line[..n]).unwrap_or(""));
            line[..2].copy_from_slice(b"  ");
            (n, chars, words) = (2, 2, 0);
        }
        if words > 0 {
            line[n] = b' ';
            n += 1;
            chars += 1;
        }
        let w = word.as_bytes();
        let mut take = w.len().min(line.len() - 1 - n);
        while take > 0 && !word.is_char_boundary(take) {
            take -= 1;
        }
        line[n..n + take].copy_from_slice(&w[..take]);
        n += take;
        chars += len;
        words += 1;
    }
    if words > 0 {
        println!("{}", core::str::from_utf8(&line[..n]).unwrap_or(""));
    }
}

/// MEM or AVAIL: the memory, in MiB and pages, and what uses it (step
/// 132). Inspired by: AVAIL in AmigaDOS (Amiga, 1985) and MEM in MS-DOS
/// (PC, 1986).
/// AVAIL: only what is free, in one line, as AmigaDOS's AVAIL is short
/// (the owner's report, 30.11.2026); MEM has the whole table.
/// AVAIL [RAM: | <volume>]: what is free; with a name only that one (the
/// owner's report, 30.11.2026: AVAIL DH0: listed everything).
fn avail(which: &str) {
    let Ok(st) = neo_rt::stats() else {
        println!("AVAIL: cannot ask the kernel");
        return;
    };
    let which = which.trim().trim_end_matches(':');
    let fun = which.eq_ignore_ascii_case("fun");
    let which = if fun { "" } else { which };
    let all = which.is_empty();
    if all || ["vram", "chip", "fast", "disk"].iter().any(|w| which.eq_ignore_ascii_case(w)) {
        avail_table(&st, which, fun);
        if !all {
            return;
        }
    }
    let is_ram = which.eq_ignore_ascii_case("ram");
    if !all
        && !is_ram
        && !VOLUMES.iter().any(|(n, h)| present(*h) && n.trim_end_matches(':').eq_ignore_ascii_case(which))
    {
        println!("AVAIL: no volume {}: (RAM:, RAD:, BOOT:, DH0:, USB0:, USB1:, DH1: or DH2:)", which);
        return;
    }
    if all || is_ram {
        let mib = st.free_frames * 4096 / (1024 * 1024);
        let gb10 = (st.free_frames * 4096 * 10 + (1 << 29)) / (1 << 30);
        // GB first (the owner's report, 30.11.2026).
        println!(
            "{} {}.{} GB ({} MiB). {}",
            tr("Slobodna memorija:", "Memory available:"),
            gb10 / 10,
            gb10 % 10,
            mib,
            tr("MEM pokazuje sve.", "MEM shows all of it.")
        );
    }
    // Every volume too (the owner's report, 30.11.2026), as AmigaDOS's
    // INFO lists the disks.
    for (name, h) in VOLUMES {
        if !present(h) || (!all && !name.trim_end_matches(':').eq_ignore_ascii_case(which)) {
            continue;
        }
        // DH0: in memory on a PC with no Neo disk yet: say so, it is not
        // the SSD (the owner's report, 30.11.2026).
        let mem_vol = name == "RAM" || name == "RAD";
        let where_ = if mem_vol {
            // RAM: and RAD: grow with their files, taken from free memory.
            " (in memory, grows as needed)"
        } else if h != 0 && neo_rt::volume_in_memory(h) {
            " (in memory: no Neo disk on this PC yet, gone at restart)"
        } else {
            ""
        };
        match neo_rt::volume_status(h) {
            Ok((true, free)) if free < 1 << 30 => {
                // Under 1 GB "(0.0 GB)" says nothing: MiB only.
                println!("{:<5} available: {} MiB free to write{}.", Volume(name), free / (1024 * 1024), where_)
            }
            Ok((true, free)) => {
                let (mb, gb10) = (free / (1024 * 1024), (free * 10 + (1 << 29)) / (1 << 30));
                println!(
                    "{:<5} available: {}.{} GB ({} MiB) free to write{}.",
                    Volume(name),
                    gb10 / 10,
                    gb10 % 10,
                    mb,
                    where_
                )
            }
            _ => println!("{:<5} read only.", Volume(name)),
        }
        if mem_vol {
            let used = neo_rt::volume_used(h).unwrap_or(0);
            let role = if name == "RAM" { "your scratch disk" } else { "kept for the system and documents" };
            println!("      holds {} KiB now; {}.", used.div_ceil(1024), role);
        }
    }
}

/// A number of bytes as MiB, right-aligned in 10 places.
struct Mib(u64);
impl core::fmt::Display for Mib {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let mut b = [0u8; 20];
        let mut n = self.0 / (1024 * 1024);
        let mut i = b.len();
        loop {
            i -= 1;
            b[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        f.pad(core::str::from_utf8(&b[i..]).unwrap_or("?"))
    }
}

/// A word's number in the kernel's `key=value` line (HW_VIDEO).
fn word_value(text: &str, key: &str) -> Option<u64> {
    text.split_whitespace().find_map(|w| w.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
}

/// AVAIL the Amiga way (step 442): one table with VRAM (the graphics
/// card's memory, today's CHIP), RAM (system memory, the FAST) and DISK
/// (DH0:), each available, in use and maximum, in MiB. `AVAIL VRAM` (or
/// CHIP, FAST, DISK) shows one row; `AVAIL FUN` adds a wink line. VRAM is
/// what the PCI bus shows of the card (its largest BAR): with no native
/// driver yet (Neo RTG, steps 333 to 336) the whole card is not known,
/// and the screen in use is the boot loader's framebuffer.
/// Inspired by: AmigaDOS AVAIL with its CHIP and FAST columns (Commodore,
/// 1985).
fn avail_table(st: &neo_rt::Stats, which: &str, fun: bool) {
    let mut buf = [0u8; 160];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_VIDEO, &mut buf).unwrap_or(0).min(buf.len());
    let video = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let aperture = word_value(video, "aperture").unwrap_or(0);
    let screen = word_value(video, "screen").unwrap_or(0);
    let mode = video.split_whitespace().find_map(|w| w.strip_prefix("mode=")).unwrap_or("?");
    let ram_total = st.ram_frames * 4096;
    let ram_free = st.free_frames * 4096;
    let disk = VOLUMES[DH0].1;
    let (disk_free, disk_used) = match (present(disk), neo_rt::volume_status(disk)) {
        (true, Ok((_, free))) => (free, neo_rt::volume_used(disk).unwrap_or(0)),
        _ => (0, 0),
    };
    let row = |w: &str| which.is_empty() || which.eq_ignore_ascii_case(w);
    println!("Type   {:>10} {:>10} {:>10}  (MiB)", "Available", "In use", "Maximum");
    if row("vram") || row("chip") {
        if aperture > 0 {
            println!(
                "VRAM   {:>10} {:>10} {:>10}  CHIP: graphics card, {} screen",
                Mib(aperture.saturating_sub(screen)),
                Mib(screen),
                Mib(aperture),
                mode
            );
        } else {
            println!(
                "VRAM   {:>10} {:>10} {:>10}  CHIP: no graphics card on the bus, {} screen",
                "-",
                Mib(screen),
                "-",
                mode
            );
        }
    }
    if row("fast") {
        println!(
            "RAM    {:>10} {:>10} {:>10}  FAST: system memory",
            Mib(ram_free),
            Mib(ram_total - ram_free),
            Mib(ram_total)
        );
    }
    if row("disk") {
        if present(disk) {
            println!("DISK   {:>10} {:>10} {:>10}  DH0:", Mib(disk_free), Mib(disk_used), Mib(disk_free + disk_used));
        } else {
            println!("DISK   {:>10} {:>10} {:>10}  no DH0: on this PC", "-", "-", "-");
        }
    }
    if aperture > 0 && (row("vram") || row("chip")) {
        println!("VRAM is what the PCI bus shows of the card; all of it comes with its own driver (Neo RTG).");
    }
    if fun {
        // A wink, after the Guru (the owner's idea, 30.11.2026).
        let low_ram = ram_free * 10 < ram_total;
        let low_chip = aperture > 0 && (aperture - screen.min(aperture)) * 10 < aperture;
        if low_ram {
            println!("FAST is running short. The Guru is stirring: close something.");
        } else if low_chip {
            println!("CHIP is nearly full. Smaller screen, happier Guru.");
        } else {
            println!("Plenty of CHIP and FAST left, the Guru stays asleep.");
        }
    }
}

/// The time in timer ticks (100 a second).
pub(crate) fn ticks() -> (u64, u64) {
    neo_rt::stats().map(|s| (s.ticks, s.hz.max(1))).unwrap_or((0, 100))
}

/// One BENCH test: runs `round` (which moves the bytes it returns) for
/// a quarter of a second and gives MB/s (1 MB = 1 000 000 bytes).
fn bench_run(round: impl FnMut() -> u64) -> u64 {
    let (units, micros) = bench_time(round);
    units / micros.max(1)
}

/// `bench_time` for other modules (BENCH 25D, step 1394).
pub(crate) fn bench_time_pub(round: impl FnMut() -> u64) -> (u64, u64) {
    bench_time(round)
}

/// Runs `round` for a quarter of a second; gives the units it returned
/// and the microseconds it took.
fn bench_time(mut round: impl FnMut() -> u64) -> (u64, u64) {
    // Start on a tick's edge, so the 10 ms steps do not skew short runs.
    let (t0, hz) = ticks();
    let mut start = t0;
    while start == t0 {
        start = ticks().0;
    }
    let want = (hz / 4).max(2);
    let mut bytes = 0u64;
    let mut now = start;
    while now - start < want {
        bytes += round();
        now = ticks().0;
    }
    (bytes, ((now - start) * 1_000_000 / hz).max(1))
}

/// The tests BENCH runs: ten of memory (MB/s) and three of the processor
/// (millions of operations a second), with a short key for BENCH SAVE.
const BENCH_TESTS: [(&str, &str); 13] = [
    ("copy4k", "Copy 4 KiB     (cache L1)"),
    ("copy64k", "Copy 64 KiB    (cache L2)"),
    ("copy1m", "Copy 1 MiB     (cache L3)"),
    ("copy16m", "Copy 16 MiB    (RAM)"),
    ("copy1m_odd", "Copy 1 MiB not aligned (+1/+3)"),
    ("copy16m_odd", "Copy 16 MiB not aligned (+1/+3)"),
    ("small", "Small copies 1-256 B, random"),
    ("fill", "Fill 16 MiB    (write)"),
    ("read", "Read 16 MiB    (sum)"),
    ("back", "Copy 16 MiB backwards (overlap)"),
    ("int", "Integer, one processor"),
    ("float", "Float (software), one processor"),
    ("all", "Integer, all processors"),
];

/// The reference machines (step 420): every result is set against them.
/// QEMU is measured on the CI machine; the others are estimates from
/// QEMU and published memcpy and Dhrystone ratios until testers send
/// `BENCH SAVE` files (docs/SYSINFO-BENCH.md), then they are replaced by
/// what real machines measured.
const BENCH_REFS: [(&str, [u64; 13]); 4] = [
    ("QEMU (CI)", [2390, 1560, 1480, 1340, 2820, 2750, 790, 2320, 2150, 1540, 1080, 6, 6400]),
    ("Raspberry Pi 5", [7170, 4680, 4440, 4020, 8460, 8250, 2370, 6960, 6450, 4620, 2700, 15, 10800]),
    ("AMD Zen 2 (TR 3945WX)", [19120, 12480, 11840, 10720, 22560, 22000, 6320, 18560, 17200, 12320, 8640, 48, 120960]),
    ("Intel 10th gen laptop", [14340, 9360, 8880, 8040, 16920, 16500, 4740, 13920, 12900, 9240, 7560, 42, 37800]),
];
/// The reference each test and the mark are read against: Raspberry Pi 5.
const BENCH_BASE: usize = 1;

/// The last results, for BENCH SAVE.
static mut BENCH_LAST: [u64; 13] = [0; 13];

/// log2(x) in 1/65536 steps, for the geometric mean without a FPU.
fn log2_q16(x: u64) -> i64 {
    if x == 0 {
        return 0;
    }
    let n = 63 - x.leading_zeros() as i64;
    // The mantissa in [1, 2) as Q32, then one bit of the fraction per square.
    let mut m: u128 = if n >= 32 { (x >> (n - 32)) as u128 } else { (x << (32 - n)) as u128 };
    let mut frac = 0i64;
    for bit in (0..16).rev() {
        m = (m * m) >> 32;
        if m >= 2 << 32 {
            m >>= 1;
            frac |= 1 << bit;
        }
    }
    (n << 16) | frac
}

/// 2^(q / 65536) for q >= 0, as an integer times 1000.
fn exp2_q16_milli(q: i64) -> u64 {
    const ROOTS: [u64; 16] = [
        6074001000, 5107605667, 4683695048, 4485121744, 4389014833, 4341736423, 4318288544, 4306612134, 4300785774,
        4297875550, 4296421177, 4295694175, 4295330720, 4295149004, 4295058149, 4295012722,
    ];
    let q = q.max(0);
    let mut v: u128 = 1000 << 32;
    for (i, r) in ROOTS.iter().enumerate() {
        if q & (1 << (15 - i)) != 0 {
            v = (v * *r as u128) >> 32;
        }
    }
    let int = (q >> 16).min(40) as u32;
    ((v >> 32) as u64).saturating_mul(1 << int)
}

/// The geometric mean of `results` against reference `r`, times 1000.
fn bench_mark(results: &[u64; 13], r: usize) -> u64 {
    let refs = &BENCH_REFS[r].1;
    let mut sum = 0i64;
    let mut n = 0i64;
    for (v, base) in results.iter().zip(refs) {
        if *v == 0 || *base == 0 {
            continue;
        }
        // log2(v / base) = log2(v * 2^20) - log2(base * 2^20), kept positive
        // by adding 64 before the mean and taking it off after.
        sum += log2_q16(*v << 20) - log2_q16(*base << 20) + (64 << 16);
        n += 1;
    }
    if n == 0 {
        return 0;
    }
    let mean = sum / n - (64 << 16);
    if mean >= 0 {
        exp2_q16_milli(mean)
    } else {
        // 2^-m = 1 / 2^m.
        1_000_000 / exp2_q16_milli(-mean).max(1)
    }
}

/// The word and the line for a speed (times 1000 against the Pi 5):
/// SysInfo's way of making a number smile, with a Serbian touch.
fn bench_band(milli: u64) -> (&'static str, &'static str, &'static str, &'static str) {
    match milli {
        0..=249 => ("puž", "snail", "Sporije od Fiće uzbrdo.", "Slower than a Fiat 600 uphill."),
        250..=599 => ("kornjača", "tortoise", "Kao Galaksija posle ponoći.", "Like a Galaksija after midnight."),
        600..=1499 => ("žustar", "brisk", "Taman kao Pi 5, ni brže ni sporije.", "About a Pi 5, no more, no less."),
        1500..=3999 => ("brz", "quick", "Brže od Fiće nizbrdo.", "Faster than a Fiat 600 downhill."),
        _ => ("raketa", "rocket", "Kao Galaksija na steroidima.", "Like a Galaksija on steroids."),
    }
}

/// "1.3x" from a speed times 1000.
fn times_text(milli: u64, buf: &mut [u8; 20]) -> &str {
    let tenths = (milli + 50) / 100;
    let mut i = buf.len();
    let mut put = |b: u8| {
        i -= 1;
        buf[i] = b;
    };
    put(b'x');
    put(b'0' + (tenths % 10) as u8);
    put(b'.');
    let mut whole = tenths / 10;
    loop {
        put(b'0' + (whole % 10) as u8);
        whole /= 10;
        if whole == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("?")
}

/// Float work without a FPU (the user programs are built soft-float until
/// the FPU profile, steps 496 to 503): a short polynomial and a divide.
fn float_round() -> u64 {
    let mut x = core::hint::black_box(1.000_1f64);
    let mut acc = 0.0f64;
    for _ in 0..64 {
        acc += x * x * 0.5 - x / 3.0;
        x += 0.000_01;
    }
    core::hint::black_box(acc);
    // Five operations a turn, 64 turns.
    320
}

/// Integer work: the kernel's Dhrystone-like round, here on one processor.
fn int_round() -> u64 {
    let mut a = [1u32, 3, 5, 7, 11, 13, 17, 19];
    let mut x: u32 = 0x4E45_4F21;
    for r in 0..1024u32 {
        let i = (r & 7) as usize;
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        a[i] = a[i].wrapping_add(x >> 7) ^ a[(i + 3) & 7];
        if a[i] & 1 == 0 {
            x ^= a[i] << 3;
        } else {
            x = x.wrapping_sub(a[i] >> 2);
        }
        core::hint::black_box(&mut a);
    }
    core::hint::black_box(x);
    1024 * 16
}

/// BENCH [SAVE]: mixed memory tests (the owner's ask, 30.11.2026: "dosta
/// memcopy testova mixed"), then the processor (step 419): integer and
/// float on one processor, integer on all of them. Each result is set
/// against the reference machines with a word, and one mark is the
/// geometric mean (step 420). SAVE writes an anonymous result file (step
/// 421). Inspired by: SysInfo (Amiga, 1990s), AIDA64 (PC, 2010), mbw
/// (Linux, 2006), sysbench (Linux, 2004).
fn bench(arg: &str) {
    let save = arg.trim().eq_ignore_ascii_case("save") || arg.trim().eq_ignore_ascii_case("sacuvaj");
    // Step 845: the speed profiles for GIMP, Inkscape and Kdenlive.
    let first = arg.split_whitespace().next().unwrap_or("");
    if first.eq_ignore_ascii_case("apps") || first.eq_ignore_ascii_case("programi") {
        appspeed::apps(&arg.trim()[first.len()..]);
        return;
    }
    if ["standard", "std", "sysbench", "standardni"].iter().any(|w| arg.trim().eq_ignore_ascii_case(w)) {
        bench_standard();
        return;
    }
    if !arg.trim().is_empty() && !save {
        println!(
            "BENCH [SAVE | STANDARD | APPS]  (SAVE also writes an anonymous result file; STANDARD runs the work of sysbench; APPS the speed profiles for GIMP, Inkscape and Kdenlive)"
        );
        return;
    }
    const PAGES: u64 = 4096; // 16 MiB, the largest share
    const BIG: usize = (PAGES * 4096) as usize;
    let mut maps: [Option<*mut u8>; 2] = [None, None];
    for m in maps.iter_mut() {
        if let Ok(h) = neo_rt::share(PAGES) {
            *m = neo_rt::map_device(h).ok();
            let _ = neo_rt::close(h);
        }
    }
    let (Some(a), Some(b)) = (maps[0], maps[1]) else {
        println!("BENCH: not enough free memory (it needs 32 MiB)");
        for p in maps.into_iter().flatten() {
            let _ = neo_rt::unmap(p);
        }
        return;
    };
    let src = unsafe { core::slice::from_raw_parts_mut(a, BIG) };
    let dst = unsafe { core::slice::from_raw_parts_mut(b, BIG) };
    for (i, x) in src.iter_mut().enumerate() {
        *x = (i * 7 + i / 4096) as u8;
    }
    let base_name = BENCH_REFS[BENCH_BASE].0;
    println!("BENCH: memory, MB/s (a quarter of a second each; more is better; against a {})", base_name);
    let mut results = [0u64; 13];
    let copy = |dst: &mut [u8], src: &[u8], size: usize, d: usize, s: usize| -> u64 {
        // As many copies as make 1 MiB, then the time is looked at.
        let times = (1 << 20) / size + 1;
        for _ in 0..times {
            dst[d..d + size].copy_from_slice(&src[s..s + size]);
            core::hint::black_box(&dst[d]);
        }
        (times * size) as u64
    };
    let mut seed: u32 = 0x4E454F21;
    let mut cores = 0u64;
    for i in 0..BENCH_TESTS.len() {
        if i == 10 {
            println!("BENCH: processor, millions of operations a second");
        }
        let r = match i {
            0 => bench_run(|| copy(dst, src, 4096, 0, 0)),
            1 => bench_run(|| copy(dst, src, 65536, 0, 0)),
            2 => bench_run(|| copy(dst, src, 1 << 20, 0, 0)),
            3 => bench_run(|| copy(dst, src, BIG, 0, 0)),
            4 => bench_run(|| copy(dst, src, (1 << 20) - 8, 3, 1)),
            5 => bench_run(|| copy(dst, src, BIG - 8, 3, 1)),
            6 => bench_run(|| {
                let mut n = 0u64;
                for _ in 0..4096 {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let size = 1 + (seed >> 24) as usize; // 1..=256
                    let s = (seed as usize >> 4) & ((1 << 20) - 1);
                    let d = (seed as usize >> 2) & ((1 << 20) - 1);
                    dst[d..d + size].copy_from_slice(&src[s..s + size]);
                    n += size as u64;
                }
                core::hint::black_box(&dst[0]);
                n
            }),
            7 => bench_run(|| {
                dst.fill(0x5A);
                core::hint::black_box(&dst[BIG - 1]);
                BIG as u64
            }),
            8 => bench_run(|| {
                let mut sum = 0u64;
                for c in src.chunks_exact(8) {
                    sum = sum.wrapping_add(u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]));
                }
                core::hint::black_box(sum);
                BIG as u64
            }),
            9 => bench_run(|| {
                // memmove with overlap, as an editor moving text does.
                dst.copy_within(0..BIG - 4096, 4096);
                core::hint::black_box(&dst[4096]);
                (BIG - 4096) as u64
            }),
            10 => bench_run(int_round),
            11 => bench_run(float_round),
            _ => {
                // The kernel runs the integer work on every processor.
                let mut buf = [0u8; 128];
                let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_BENCH_CORES, &mut buf).unwrap_or(0);
                let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
                let field = |k: &str| {
                    text.split_whitespace()
                        .find_map(|w| w.strip_prefix(k))
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(0)
                };
                cores = field("cores=");
                field("all=")
            }
        };
        results[i] = r;
        let rel = BENCH_REFS[BENCH_BASE].1[i];
        let milli = if rel == 0 { 0 } else { r * 1000 / rel };
        let mut t = [0u8; 20];
        let (_, en, _, _) = bench_band(milli);
        if i == 12 {
            println!(
                "  {:<32} {:>7}  {:>6}  {} ({} {})",
                BENCH_TESTS[i].1,
                r,
                times_text(milli, &mut t),
                en,
                cores,
                plural(cores as usize, "processor", "processors")
            );
        } else {
            println!("  {:<32} {:>7}  {:>6}  {}", BENCH_TESTS[i].1, r, times_text(milli, &mut t), en);
        }
    }
    // One number to compare PCs, as before: the average MB/s / 10.
    let score = results[..10].iter().sum::<u64>() / 10 / 10;
    println!("Neo memory score: {} (average MB/s / 10).", score);
    // The mark: the geometric mean against each reference (step 420).
    println!("Neo mark (geometric mean of all 13 tests):");
    for (r, (name, _)) in BENCH_REFS.iter().enumerate() {
        let mut t = [0u8; 20];
        println!("  {:<24} {:>7}", name, times_text(bench_mark(&results, r), &mut t));
    }
    let (sr, en, line_sr, line_en) = bench_band(bench_mark(&results, BENCH_BASE));
    println!("{}: {}", tr("Ocena", "Verdict"), tr(line_sr, line_en));
    let _ = (sr, en);
    unsafe { *core::ptr::addr_of_mut!(BENCH_LAST) = results };
    // The desk shows the marks as bars in *Neo SysInfo* (step 422).
    let marks = [0, 1, 2, 3].map(|r| bench_mark(&results, r));
    neo_rt::show_sysinfo(cores, marks);
    let _ = neo_rt::unmap(a);
    let _ = neo_rt::unmap(b);
    if save {
        bench_save(&results, cores);
    }
}

/// A value times 100 as text with two decimals ("312.45").
fn fixed2(v: u64, buf: &mut [u8; 24]) -> &str {
    let mut n = [0u8; 20];
    let whole = number_text(v / 100, &mut n);
    let k = whole.len();
    buf[..k].copy_from_slice(whole.as_bytes());
    buf[k] = b'.';
    buf[k + 1] = b'0' + (v / 10 % 10) as u8;
    buf[k + 2] = b'0' + (v % 10) as u8;
    core::str::from_utf8(&buf[..k + 3]).unwrap_or("?")
}

/// BENCH STANDARD (step 423): the work of sysbench 1.0, so a number lines
/// up with what Linux users measure: cpu (primes to 10000, one thread and
/// one per processor), memory (1 KiB blocks, write and read), threads
/// (here: messages through a port, Neo's scheduler path) and fileio
/// (sequential write and read of 128 KiB on RAM:). Runs are a quarter of a
/// second, not sysbench's ten, so expect a few percent of noise.
/// Inspired by: sysbench by Alexey Kopytov (Linux, 2004).
fn bench_standard() {
    println!("BENCH STANDARD: the work of sysbench 1.0, in short runs; compare with the Linux command at the end of each line.");
    let line = |what: &str, unit: &str, v: u64, cmd: &str| {
        let mut b = [0u8; 24];
        println!("  {:<34} {:<9} {:>10}  sysbench {}", what, unit, fixed2(v, &mut b), cmd);
    };
    // cpu: the kernel runs the events on one and on every processor.
    let mut buf = [0u8; 128];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_BENCH_PRIMES, &mut buf).unwrap_or(0);
    let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
    let field = |k: &str| {
        text.split_whitespace().find_map(|w| w.strip_prefix(k)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0)
    };
    let cores = field("cores=");
    if cores == 0 {
        println!("  cpu: comes later on this processor family (x86_64 PCs first)");
    } else {
        line("cpu, primes to 10000, 1 thread", "events/s", field("one="), "cpu run");
    }
    if cores > 1 {
        let mut what = [0u8; 48];
        let mut num = [0u8; 20];
        let mut k = 0;
        for part in ["cpu, primes to 10000, ", number_text(cores, &mut num), " threads"] {
            what[k..k + part.len()].copy_from_slice(part.as_bytes());
            k += part.len();
        }
        let mut cmd = [0u8; 40];
        let mut c = 0;
        for part in ["cpu --threads=", number_text(cores, &mut num), " run"] {
            cmd[c..c + part.len()].copy_from_slice(part.as_bytes());
            c += part.len();
        }
        line(
            core::str::from_utf8(&what[..k]).unwrap_or(""),
            "events/s",
            field("all="),
            core::str::from_utf8(&cmd[..c]).unwrap_or(""),
        );
    }
    // memory: sysbench writes (or reads) the same 1 KiB block again and
    // again, so this is the processor's nearest cache, as there.
    let mib_x100 = |(bytes, us): (u64, u64)| bytes * 100 * 1_000_000 / 1_048_576 / us;
    let mut block = [0u64; 128];
    let w = bench_time(|| {
        for r in 0..1024u64 {
            for (i, x) in block.iter_mut().enumerate() {
                *x = r ^ i as u64;
            }
            core::hint::black_box(&mut block);
        }
        1024 * 1024
    });
    line("memory, write, block 1K", "MiB/s", mib_x100(w), "memory run");
    let r = bench_time(|| {
        let mut sum = 0u64;
        for _ in 0..1024 {
            for x in core::hint::black_box(&block).iter() {
                sum = sum.wrapping_add(*x);
            }
        }
        core::hint::black_box(sum);
        1024 * 1024
    });
    line("memory, read, block 1K", "MiB/s", mib_x100(r), "memory --memory-oper=read run");
    // threads: sysbench's threads test is the scheduler's path; Neo's is
    // a message through a port, sent and received.
    match neo_rt::new_port(64) {
        Ok(port) => {
            let (events, us) = bench_time(|| {
                for i in 0..64 {
                    let _ = neo_rt::try_send(port, 1, i, 0);
                }
                let mut got = 0;
                while let Ok(Some(_)) = neo_rt::try_recv(port) {
                    got += 1;
                }
                got
            });
            let _ = neo_rt::close(port);
            line("threads (messages through a port)", "events/s", events * 100_000_000 / us, "threads run");
        }
        Err(_) => println!("  threads: no port free"),
    }
    // fileio: sequential write and read of 128 KiB on RAM: (a file is
    // written in one go, at most 256 KiB), 16 KiB blocks for the read
    // (sysbench's default block size).
    const SIZE: usize = 128 << 10;
    let name = "bench-fileio.tmp";
    let ram = VOLUMES[2].1;
    let Ok(h) = neo_rt::share((SIZE as u64 + 4096) / 4096) else {
        println!("  fileio: not enough free memory");
        return;
    };
    let Ok(at) = neo_rt::map_device(h) else {
        let _ = neo_rt::close(h);
        println!("  fileio: not enough free memory");
        return;
    };
    let _ = neo_rt::close(h);
    let all = unsafe { core::slice::from_raw_parts_mut(at, SIZE + name.len()) };
    all[..name.len()].copy_from_slice(name.as_bytes());
    for (i, x) in all[name.len()..].iter_mut().enumerate() {
        *x = (i * 13 + i / 4096) as u8;
    }
    let mut ok = true;
    let wr = bench_time(|| match neo_rt::put(ram, all, name.len()) {
        Ok(_) => SIZE as u64,
        Err(_) => {
            ok = false;
            SIZE as u64
        }
    });
    if ok {
        line("fileio, seqwr, 128 KiB on RAM:", "MiB/s", mib_x100(wr), "fileio --file-test-mode=seqwr run");
        let rd = bench_time(|| {
            let Ok(f) = neo_rt::open(ram, name) else { return 0 };
            let mut chunk = [0u8; 16384];
            let mut off = 0u64;
            while let Ok(n) = neo_rt::read(f, &mut chunk, off) {
                if n == 0 {
                    break;
                }
                off += n as u64;
            }
            let _ = neo_rt::close(f);
            off
        });
        line("fileio, seqrd, 128 KiB on RAM:", "MiB/s", mib_x100(rd), "fileio --file-test-mode=seqrd run");
        let _ = neo_rt::remove(ram, name);
    } else {
        println!("  fileio: RAM: has no room for 128 KiB");
    }
    let _ = neo_rt::unmap(at);
    println!("A sysbench run on Linux takes 10 s a test; these take a quarter of a second, so a few percent either way is noise.");
}

/// BENCH SAVE (step 421): a small text file anyone can send, with no
/// names, serials or addresses: the processor's model, cores, memory,
/// the OS build and the results. DH0: when it can be written, else RAM:.
fn bench_save(results: &[u64; 13], cores: u64) {
    let mut out = [0u8; 2048];
    let mut n = 0;
    let mut put = |s: &str| {
        let b = s.as_bytes();
        let k = b.len().min(out.len() - n);
        out[n..n + k].copy_from_slice(&b[..k]);
        n += k;
    };
    put("# Neo BENCH result, format 1 (docs/SYSINFO-BENCH.md).\n");
    put("# Anonymous: no names, serial numbers or addresses. Send it freely.\n");
    let mut ver = [0u8; 512];
    let got = neo_rt::hardware(KEYBOARD, neo_rt::HW_VERSION, &mut ver).unwrap_or(0);
    let ver = core::str::from_utf8(&ver[..got.min(512)]).unwrap_or("");
    for l in ver.lines() {
        if let Some(v) = l.strip_prefix("Neo Boing Platinum OS ") {
            put("os=");
            put(v);
            put("\n");
        } else if let Some(v) = l.strip_prefix("Processor: ") {
            put("cpu=");
            put(v);
            put("\n");
        } else if let Some(v) = l.strip_prefix("Machine: ") {
            put("machine=");
            put(v);
            put("\n");
        }
    }
    let mut num = [0u8; 20];
    put("processors=");
    put(number_text(cores, &mut num));
    put("\n");
    for (i, (key, _)) in BENCH_TESTS.iter().enumerate() {
        put(key);
        put("=");
        put(number_text(results[i], &mut num));
        put("\n");
    }
    put("mark_pi5_milli=");
    put(number_text(bench_mark(results, BENCH_BASE), &mut num));
    put("\n");
    let body = &out[..n];
    let name = "bench-result.txt";
    let (vol, label) = if writable(VOLUMES[DH0].1) { (DH0, "DH0:") } else { (2, "RAM:") };
    let mut all = [0u8; 2048 + 32];
    all[..name.len()].copy_from_slice(name.as_bytes());
    all[name.len()..name.len() + body.len()].copy_from_slice(body);
    match neo_rt::put(VOLUMES[vol].1, &all[..name.len() + body.len()], name.len()) {
        Ok(_) => println!(
            "Saved {}{} ({} bytes, anonymous): send it to the project, or add it to bench-results/ on GitHub.",
            label,
            name,
            body.len()
        ),
        Err(e) => Shell::say_write_error(label, e),
    }
}

/// A number as text without a heap.
fn number_text(v: u64, buf: &mut [u8; 20]) -> &str {
    let mut i = buf.len();
    let mut v = v;
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("?")
}

fn mem() {
    let Ok(st) = neo_rt::stats() else {
        println!("MEM: cannot ask the kernel");
        return;
    };
    let mib = |frames: u64| frames * 4096 / (1024 * 1024);
    let used = st.ram_frames.saturating_sub(st.free_frames);
    let pct = if st.ram_frames == 0 { 0 } else { used * 100 / st.ram_frames };
    // GB and the percentage first, the details after (the owner's report,
    // 30.11.2026).
    let gb = |frames: u64| (frames * 4096 * 10 + (1 << 29)) / (1 << 30);
    let (u, t, f) = (gb(used), gb(st.ram_frames), gb(st.free_frames));
    println!(
        "Memory: {}.{} GB of {}.{} GB in use ({}%), {}.{} GB free.",
        u / 10,
        u % 10,
        t / 10,
        t % 10,
        pct,
        f / 10,
        f % 10
    );
    println!("Details:");
    println!("Type      Available    In use     Total  (MiB)");
    let gb10 = st.ram_frames * 4096 * 10 / (1024 * 1024 * 1024);
    println!(
        "RAM       {:>9} {:>9} {:>9}  ({}.{} GB total, {}% in use)",
        mib(st.free_frames),
        mib(used),
        mib(st.ram_frames),
        gb10 / 10,
        gb10 % 10,
        pct
    );
    println!("{}% in use, {} pages of 4 KiB free of {}; {} processes.", pct, st.free_frames, st.ram_frames, st.threads);
    let (ram, rad) = (neo_rt::volume_used(3).unwrap_or(0), neo_rt::volume_used(4).unwrap_or(0));
    println!(
        "RAM: holds {} KiB, RAD: {} KiB (both grow and shrink with their files).",
        ram.div_ceil(1024),
        rad.div_ceil(1024)
    );
}

/// Year, month, day, hour, minute, second of a time since 1 January 1970.
/// Step 1206: a time in the zone of TZ (UTC when none is set), the same
/// for the Bar, DATE and the dates of DIR.
pub(crate) fn local_time(t: u64) -> u64 {
    match nettools::offset(t) {
        Some((off, _)) => (t as i64 + off).max(0) as u64,
        None => t,
    }
}

pub(crate) fn from_unix(t: u64) -> (u64, u64, u64, u64, u64, u64) {
    let days = (t / 86_400) as i64;
    let rem = t % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    (y as u64, m as u64, d as u64, rem / 3600, rem / 60 % 60, rem % 60)
}

/// Most aliases, and the longest name and text of one.
const ALIASES: usize = 8;
const ALIAS_NAME: usize = 16;
const ALIAS_TEXT: usize = 64;
/// name, text, and the lengths of both.
#[derive(Clone, Copy)]
struct Alias {
    name: [u8; ALIAS_NAME],
    text: [u8; ALIAS_TEXT],
    name_len: u8,
    text_len: u8,
}
static mut ALIAS_TABLE: [Alias; ALIASES] =
    [Alias { name: [0; ALIAS_NAME], text: [0; ALIAS_TEXT], name_len: 0, text_len: 0 }; ALIASES];

/// ALIAS [name text...]: with nothing, lists the aliases; with a name and
/// a text, makes `name` stand for the text (the same name again changes it).
fn alias(arg: &str) {
    // Safe: only the one thread of Neo DOS uses the table.
    let table = unsafe { &mut *core::ptr::addr_of_mut!(ALIAS_TABLE) };
    if arg.is_empty() {
        let mut any = false;
        for a in table.iter().filter(|a| a.name_len > 0) {
            let (n, t) = (&a.name[..a.name_len as usize], &a.text[..a.text_len as usize]);
            println!("{} = {}", core::str::from_utf8(n).unwrap_or("?"), core::str::from_utf8(t).unwrap_or("?"));
            any = true;
        }
        if !any {
            println!("ALIAS <name> <text> makes a short name for a command.");
        }
        return;
    }
    let Some((name, text)) = arg.split_once(' ') else {
        println!("ALIAS <name> <text>");
        return;
    };
    let text = text.trim();
    if name.len() > ALIAS_NAME || text.len() > ALIAS_TEXT || text.is_empty() || name.eq_ignore_ascii_case("alias") {
        println!(
            "ALIAS: the name has up to {} letters, the text up to {}, and ALIAS itself cannot be changed.",
            ALIAS_NAME, ALIAS_TEXT
        );
        return;
    }
    let slot = table
        .iter()
        .position(|a| a.name_len > 0 && a.name[..a.name_len as usize].eq_ignore_ascii_case(name.as_bytes()))
        .or_else(|| table.iter().position(|a| a.name_len == 0));
    let Some(i) = slot else {
        println!("ALIAS: all {} places are taken.", ALIASES);
        return;
    };
    table[i].name[..name.len()].copy_from_slice(name.as_bytes());
    table[i].name_len = name.len() as u8;
    table[i].text[..text.len()].copy_from_slice(text.as_bytes());
    table[i].text_len = text.len() as u8;
}

/// Most variables, and the longest name and value of one.
const VARS: usize = 48;
const VAR_NAME: usize = 16;
const VAR_TEXT: usize = 64;
#[derive(Clone, Copy)]
struct Var {
    name: [u8; VAR_NAME],
    text: [u8; VAR_TEXT],
    name_len: u8,
    text_len: u8,
}
static mut VAR_TABLE: [Var; VARS] = [Var { name: [0; VAR_NAME], text: [0; VAR_TEXT], name_len: 0, text_len: 0 }; VARS];

/// DUALBOOT KEEP checks once a session, when ENVARC: is loaded.
static KEEP_CHECKED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Step 351: drops the variables whose names start with `prefix` (any
/// case); how many went.
pub(crate) fn drop_vars_with_prefix(prefix: &str) -> usize {
    // Safe: only the one thread of Neo DOS uses the table.
    let table = unsafe { &mut *core::ptr::addr_of_mut!(VAR_TABLE) };
    let mut n = 0;
    for v in table.iter_mut().filter(|v| v.name_len > 0) {
        let name = &v.name[..v.name_len as usize];
        if name.len() >= prefix.len() && name[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes()) {
            v.name_len = 0;
            n += 1;
        }
    }
    n
}

/// Whether `cmd` is one of Neo DOS's command names (Serbian or English).
pub(crate) fn known(cmd: &str) -> bool {
    COMMANDS.iter().any(|c| c.eq_ignore_ascii_case(cmd))
}

/// A variable's text, if it is set.
pub fn var_text(name: &str) -> Option<&'static str> {
    var_value(name.as_bytes()).and_then(|t| core::str::from_utf8(t).ok())
}

pub(crate) fn var_value(name: &[u8]) -> Option<&'static [u8]> {
    // Safe: only the one thread of Neo DOS uses the table.
    let table = unsafe { &*core::ptr::addr_of!(VAR_TABLE) };
    table
        .iter()
        .find(|v| v.name_len > 0 && v.name[..v.name_len as usize].eq_ignore_ascii_case(name))
        .map(|v| &v.text[..v.text_len as usize])
}

/// SET [name text...]: with nothing, lists the variables; with a name and
/// text, sets it; with only a name, removes it. `$name` in a command line is
/// replaced by the text.
fn set_var(arg: &str) {
    // Safe: only the one thread of Neo DOS uses the table.
    let table = unsafe { &mut *core::ptr::addr_of_mut!(VAR_TABLE) };
    if arg.is_empty() {
        let mut any = false;
        for v in table.iter().filter(|v| v.name_len > 0) {
            println!(
                "{} = {}",
                core::str::from_utf8(&v.name[..v.name_len as usize]).unwrap_or("?"),
                core::str::from_utf8(&v.text[..v.text_len as usize]).unwrap_or("?")
            );
            any = true;
        }
        if !any {
            println!("SET <name> <text> keeps a text; use it as $name. SET <name> removes it.");
        }
        return;
    }
    let (name, text) = match arg.split_once(' ') {
        Some((n, t)) => (n, t.trim()),
        None => (arg, ""),
    };
    if name.len() > VAR_NAME || text.len() > VAR_TEXT || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        println!("SET: the name has up to {} letters, digits or _, the text up to {}.", VAR_NAME, VAR_TEXT);
        return;
    }
    let found = table
        .iter()
        .position(|v| v.name_len > 0 && v.name[..v.name_len as usize].eq_ignore_ascii_case(name.as_bytes()));
    if text.is_empty() {
        if let Some(i) = found {
            table[i].name_len = 0;
        }
        if name.eq_ignore_ascii_case("look") {
            neo_rt::set_look(0);
            println!("{}", tr("Izgled: Neo Srebro", "Look: Neo Silver"));
        }
        if name.eq_ignore_ascii_case("menubar") {
            neo_rt::set_menubar(true);
        }
        if name.eq_ignore_ascii_case("kbd") {
            set_layout(0);
        }
        if name.eq_ignore_ascii_case("lang") {
            neo_rt::set_language(0);
            println!(
                "{}",
                tr("Jezik: srpski i engleski, jedan pored drugog", "Language: Serbian and English side by side")
            );
        }
        return;
    }
    let Some(i) = found.or_else(|| table.iter().position(|v| v.name_len == 0)) else {
        println!("SET: all {} places are taken.", VARS);
        return;
    };
    table[i].name[..name.len()].copy_from_slice(name.as_bytes());
    table[i].name_len = name.len() as u8;
    table[i].text[..text.len()].copy_from_slice(text.as_bytes());
    table[i].text_len = text.len() as u8;
    // The look of the desk (step 149): SETENV look ice, ice8, roots or silver.
    if name.eq_ignore_ascii_case("look") {
        let look = look_number(text);
        neo_rt::set_look(look);
        println!(
            "{} {} {}",
            tr("Izgled:", "Look:"),
            look_name(look),
            tr("(Win+L ga menja odmah)", "(Win+L switches it at once)")
        );
    }
    // The time zone (TZ, step 250) for the Bar's clock too (S-172 test).
    if name.eq_ignore_ascii_case("tz") {
        let off = nettools::offset(neo_rt::clock()).map_or(0, |(o, _)| o);
        neo_rt::tell_desk(neo_rt::CLOCK_OFFSET, off as u64, 0);
    }
    // Steps 993 and 996: the desk's pages, the Clock and Meter faces.
    if name.eq_ignore_ascii_case("deskpages") || name.eq_ignore_ascii_case("deskpage") {
        puma::tell_pages();
    }
    if name.eq_ignore_ascii_case("clockface")
        || name.eq_ignore_ascii_case("clockhours")
        || name.eq_ignore_ascii_case("metergauge")
    {
        puma::tell_faces();
    }
    // Where screen pictures go (GRAB TO, Win+Shift+P), back at start.
    if name.eq_ignore_ascii_case("grabto") {
        let place = match text.trim().bytes().next().unwrap_or(b'a').to_ascii_lowercase() {
            b't' => 0,
            b'd' => 1,
            b'u' => 2,
            _ => 3,
        };
        let _ = neo_rt::grab(KEYBOARD, 5, place);
    }
    // The look switches of round 9 (steps 317, 318, 322, 377, 378) and the
    // Gramophone's skin (312, 328, 441).
    looks::apply_env(name, text);
    // Steps 1375 to 1377: the menus' settings, for the desk.
    menus::apply_env(name, text);
    // Step 1477: the fastest ways, measured on this PC.
    tune::apply_env(name, text);
    // Step 1379: the awards' switch, for the desk's Prefs.
    trophy::apply_env(name, text);
    // Step 1389: the sound output switch stays where it was left.
    soundcards::apply_env(name, text);
    gamesound::apply_env(name, text);
    hands::apply_env(name, text);
    deskpic::apply_env(name);
    // Steps 1632 and 1633: how Arena 22 is played.
    arena22::apply_env(name, text);
    quillstyle::apply_env(name);
    // Step 1471: the quiet bed of sound, and what keeps it quiet.
    ambient::apply_env(name, text);
    gramwin::apply_env(name, text);
    hifi::apply_env(name, text);
    boxwin::apply_env(name, text);
    fonts::apply_env(name, text);
    // Steps 1468 and 1473: the desk's moments and clicks.
    soundfont::apply_env(name, text);
    // Round 44: the night light, the zoom lens and the CRT come back.
    eyefx::apply_env(name, text);
    // Step 1437: the icon set the desk draws with.
    iconsets::apply_env(name, text);
    // The ICE stipple on the desk (step 267): ICE STIPPLE ON or OFF.
    if name.eq_ignore_ascii_case("icestipple") {
        neo_rt::tell_desk(neo_rt::LOOK_FX, 2, text.trim().eq_ignore_ascii_case("on") as u64);
    }
    // The pointer follows the look (step 370) and your own pointer (371).
    if name.eq_ignore_ascii_case("pointertheme") {
        neo_rt::tell_desk(neo_rt::POINTER_THEME, !text.trim().eq_ignore_ascii_case("off") as u64, 0);
    }
    // The goodbye screens (step 875): GOODBYE ON or OFF.
    if name.eq_ignore_ascii_case("goodbye") {
        neo_rt::tell_desk(neo_rt::GOODBYE, !text.trim().eq_ignore_ascii_case("off") as u64, 0);
    }
    // The lock screen's PIN sum (step 768) goes to the kernel.
    if name.eq_ignore_ascii_case("lockpin") {
        lockscreen::apply(text);
    }
    // Accessibility (steps 150 to 154): sticky keys, pointer, focus ring.
    if name.eq_ignore_ascii_case("access") {
        access::apply(text);
    }
    // DUALBOOT KEEP (step 687): Neo first again after a Windows update.
    if name.eq_ignore_ascii_case("dualboot")
        && text.trim().eq_ignore_ascii_case("keep")
        && !KEEP_CHECKED.swap(true, core::sync::atomic::Ordering::Relaxed)
    {
        install::keep_neo_first(false);
    }
    // The effects (step 426): SETENV effects calm, or custom with extras.
    if name.eq_ignore_ascii_case("effects") {
        let (profile, extras) = effects_parse(text);
        neo_rt::set_effects(profile, extras);
        effects_line(profile, extras);
    }
    // The menu bar at the top (step 614): SETENV menubar off keeps the Bar
    // alone; anything else shows it.
    if name.eq_ignore_ascii_case("menubar") {
        let on = !["off", "no", "0", "isklj", "iskljuceno"].iter().any(|w| text.eq_ignore_ascii_case(w));
        neo_rt::set_menubar(on);
        println!(
            "{}",
            if on {
                tr("Traka menija gore: uključena", "Menu bar at the top: on")
            } else {
                tr(
                    "Traka menija gore: isključena (desni klik na radnu površinu je vraća)",
                    "Menu bar at the top: off (a right click on the desk brings it back)",
                )
            }
        );
    }
    // Ја волим Србију (steps 592 and 593): the feast on the spit and Čika
    // Bre on the Bar.
    if name.eq_ignore_ascii_case("gozba") || name.eq_ignore_ascii_case("feast") {
        let t = text.trim();
        let feast = if ["jagnje", "lamb"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
            1
        } else if ["gibanica", "proja", "posno", "veggie"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
            2
        } else {
            0
        };
        neo_rt::set_srbija_option(0, feast);
        let (sr, en) =
            [("prase", "a piglet"), ("jagnje", "a lamb"), ("gibanica i proja", "gibanica and proja")][feast as usize];
        println!("{}: {}", tr("Gozba", "Feast"), tr(sr, en));
    }
    // Коло (step 595): after how long the desk rests, in minutes, or
    // seconds with s (30s), or off.
    if name.eq_ignore_ascii_case("kolo") {
        let t = text.trim();
        let ms = if ["off", "ne", "no", "0"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
            0
        } else if let Some(sec) = t.strip_suffix('s').and_then(|n| n.parse::<u64>().ok()) {
            sec.max(3) * 1000
        } else {
            t.parse::<u64>().unwrap_or(5).max(1) * 60_000
        };
        neo_rt::set_srbija_option(3, ms);
        if ms == 0 {
            println!("{}", tr("Kolo: isključeno.", "Kolo: off."));
        } else {
            println!("{} {} s.", tr("Kolo kreće posle", "Kolo starts after"), ms / 1000);
        }
    }
    if name.eq_ignore_ascii_case("pozadina") {
        let t = text.trim();
        let which = if ["dvoriste", "dvorište", "rucak", "ručak", "yard"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
            1
        } else if ["vasar", "vašar", "fair"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
            2
        } else {
            0
        };
        neo_rt::set_srbija_option(2, which);
        let (sr, en) = [("Šumadija", "Šumadija"), ("Ručak u dvorištu", "Lunch in the yard"), ("Vašar", "Village fair")]
            [which as usize];
        println!("{}: {}", tr("Pozadina", "Backdrop"), tr(sr, en));
    }
    if name.eq_ignore_ascii_case("cikabre") {
        let off = ["off", "no", "0", "ne"].iter().any(|w| text.trim().eq_ignore_ascii_case(w));
        neo_rt::set_srbija_option(1, u64::from(!off));
        println!(
            "{}",
            if off {
                tr("Čika Bre se odmara.", "Čika Bre takes a rest.")
            } else {
                tr("Čika Bre je na Traci.", "Čika Bre is on the Bar.")
            }
        );
    }
    // The keyboard layout (us, sr or cyr): the Bar and Alt+Shift keep it
    // with SETENV SAVE kbd, and ENVARC:kbd sets it again at start.
    if name.eq_ignore_ascii_case("kbd") {
        set_layout(kbd_number(text));
    }
    // The desk's language (step 372): SETENV lang en, sr, cyr or both.
    if name.eq_ignore_ascii_case("lang") {
        let lang = lang_number(text);
        neo_rt::set_language(lang);
        let (sr, en) = LANG_NAMES_SR_EN[lang as usize];
        println!(
            "{}: {} {}",
            tr("Jezik", "Language"),
            tr(sr, en),
            tr("(dugme jezika gore desno ga menja)", "(the language button at the top right switches it)")
        );
    }
}

/// The desk's languages (step 372), in the order a click on the time goes.
const LANG_NAMES_SR_EN: [(&str, &str); 4] = [
    ("srpski i engleski, jedan pored drugog", "Serbian and English side by side"),
    ("engleski", "English"),
    ("srpski, latinica", "Serbian, Latin script"),
    ("srpski, ćirilica", "Serbian, Cyrillic script"),
];

/// Neo DOS's language (step 373): ENV:lang, the one the desk shows.
/// Serbian for sr and cyr; English for en and for both (a line in the
/// terminal has room for one language).
pub(crate) fn dos_lang() -> u64 {
    // The look Ја волим Србију speaks Cyrillic, whatever lang says (step 590).
    if srbija() {
        return 3;
    }
    var_value(b"lang").and_then(|t| core::str::from_utf8(t).ok()).map_or(0, lang_number)
}

/// The look *Ја волим Србију* is on (ENV:look, step 590).
fn srbija() -> bool {
    var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).is_some_and(|t| look_number(t) == SRBIJA_LOOK)
}

/// The desk's number for *Ја волим Србију* (step 590).
const SRBIJA_LOOK: u64 = 6;

/// The joke dictionary (step 596): its words live in neo-rt, so the desk's
/// Rečnik window (step 597) shows the same ones.
const RECNIK: [(&str, &str, &str); neo_rt::recnik::COUNT] = neo_rt::recnik::WORDS;

/// The words the user added with `RECNIK DODAJ` (step 596): DH0:s/recnik,
/// one `word=meaning` a line, kept over a restart like ENVARC:.
const RECNIK_FILE: &str = "s/recnik";
const RECNIK_FILE_MAX: usize = 4096;
static mut RECNIK_BUF: [u8; RECNIK_FILE_MAX] = [0; RECNIK_FILE_MAX];

/// The user's words file, read (empty when there is none).
fn recnik_user() -> &'static str {
    // Safe: only the one thread of Neo DOS uses the buffer.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(RECNIK_BUF) };
    let mut got = 0;
    if let Ok(f) = neo_rt::open(VOLUMES[DH0].1, RECNIK_FILE) {
        while got < buf.len() {
            match neo_rt::read(f, &mut buf[got..], got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        let _ = neo_rt::close(f);
    }
    core::str::from_utf8(&buf[..got]).unwrap_or("")
}

/// The user's words as (word, meaning).
fn recnik_user_words(text: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    text.lines().filter_map(|l| l.split_once('=')).map(|(w, m)| (w.trim(), m.trim())).filter(|(w, _)| !w.is_empty())
}

/// Word `i` of the whole dictionary (ours first, then the user's), as
/// (word, Serbian meaning, English meaning).
fn recnik_entry(i: usize, user: &'static str) -> Option<(&'static str, &'static str, &'static str)> {
    if i < RECNIK.len() {
        return Some(RECNIK[i]);
    }
    recnik_user_words(user).nth(i - RECNIK.len()).map(|(w, m)| (w, m, m))
}

fn recnik_len(user: &'static str) -> usize {
    RECNIK.len() + recnik_user_words(user).count()
}

/// The word typed is this word: in Latin, without the marks, or in
/// Cyrillic (also in capitals).
fn recnik_matches(w: &str, arg: &str) -> bool {
    w.eq_ignore_ascii_case(arg) || cyr(w).as_str() == arg || plain_eq(w, arg) || {
        let made = cyr(w);
        made.as_str().chars().count() == arg.chars().count()
            && made.as_str().chars().zip(arg.chars()).all(|(a, b)| a == b || lower_cyr(b) == a)
    }
}

fn recnik_show(i: usize, user: &'static str, prefix: Option<(&str, &str)>) {
    let Some((word, sr, en)) = recnik_entry(i, user) else { return };
    if let Some((psr, pen)) = prefix {
        print!("{}: ", tr(psr, pen));
    }
    match dos_lang() {
        3 => println!("{}: {}", cyr(word), cyr(sr)),
        2 => println!("{}: {}", word, sr),
        _ => println!("{}: {}", word, en),
    }
}

/// The word of the day (step 596): the same all day, another tomorrow.
fn recnik_day() {
    let user = recnik_user();
    let day = neo_rt::clock() / 86_400;
    recnik_show((day % recnik_len(user) as u64) as usize, user, Some(("Reč dana", "Word of the day")));
}

/// РЕЧНИК (RECNIK, DICTIONARY) [reč]: a word from the joke dictionary, at
/// random or the one asked for (in Latin or Cyrillic). `RECNIK DANA` gives
/// the word of the day, `RECNIK LISTA` all the words, `RECNIK DODAJ reč =
/// značenje` adds one of your own (step 596).
fn recnik(arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map_or((arg, ""), |(a, b)| (a, b.trim()));
    let is = |w: &[&str]| w.iter().any(|x| first.eq_ignore_ascii_case(x) || recnik_matches(x, first));
    if is(&["dodaj", "add"]) {
        recnik_add(rest);
        return;
    }
    if is(&["dana", "today"]) && rest.is_empty() {
        recnik_day();
        return;
    }
    let user = recnik_user();
    if is(&["lista", "list"]) && rest.is_empty() {
        let n = recnik_len(user);
        for i in 0..n {
            let Some((w, _, _)) = recnik_entry(i, user) else { break };
            let sep = if i + 1 < n { ", " } else { "\n" };
            if dos_lang() == 3 {
                print!("{}{}", cyr(w), sep);
            } else {
                print!("{}{}", w, sep);
            }
        }
        println!(
            "{} {}",
            n,
            tr("reči; RECNIK DODAJ reč = značenje dodaje tvoju.", "words; RECNIK ADD word = meaning adds yours.")
        );
        return;
    }
    let pick = if arg.is_empty() {
        Some((neo_rt::clock() % recnik_len(user) as u64) as usize)
    } else {
        (0..recnik_len(user)).find(|&i| recnik_entry(i, user).is_some_and(|(w, _, _)| recnik_matches(w, arg)))
    };
    let Some(i) = pick else {
        println!(
            "{}",
            tr(
                "Te reči nema u rečniku. RECNIK bez reči daje jednu nasumice, RECNIK DODAJ reč = značenje dodaje tvoju.",
                "That word is not in the dictionary. RECNIK alone gives one at random, RECNIK ADD word = meaning adds yours."
            )
        );
        return;
    };
    recnik_show(i, user, None);
}

/// RECNIK DODAJ reč = značenje: adds the user's own word to DH0:s/recnik.
fn recnik_add(text: &str) {
    let Some((word, meaning)) = text.split_once('=').map(|(w, m)| (w.trim(), m.trim())) else {
        println!("{}", tr("RECNIK DODAJ reč = značenje", "RECNIK ADD word = meaning"));
        return;
    };
    if word.is_empty() || meaning.is_empty() || word.len() > 40 || meaning.len() > 160 || word.contains(' ') {
        println!(
            "{}",
            tr(
                "Reč je jedna, do 40 slova, a značenje do 160 slova.",
                "The word is one word of up to 40 letters, the meaning up to 160."
            )
        );
        return;
    }
    let user = recnik_user();
    if (0..recnik_len(user)).any(|i| recnik_entry(i, user).is_some_and(|(w, _, _)| recnik_matches(w, word))) {
        println!("{}", tr("Ta reč je već u rečniku.", "That word is already in the dictionary."));
        return;
    }
    let disk = VOLUMES[DH0].1;
    if !writable(disk) {
        println!(
            "{}",
            tr("Nema diska za upis, reč nije dodata.", "There is no disk to write to; the word was not added.")
        );
        return;
    }
    // The name, then the old words and the new line, as put() takes them.
    let mut all = [0u8; RECNIK_FILE.len() + RECNIK_FILE_MAX];
    let parts: [&[u8]; 6] = [
        RECNIK_FILE.as_bytes(),
        user.as_bytes(),
        if user.is_empty() || user.ends_with('\n') { b"" } else { b"\n" },
        word.as_bytes(),
        b"=",
        meaning.as_bytes(),
    ];
    let len: usize = parts.iter().map(|p| p.len()).sum::<usize>() + 1;
    if len > all.len() {
        println!("{}", tr("Rečnik je pun.", "The dictionary is full."));
        return;
    }
    let mut n = 0;
    for p in parts {
        all[n..n + p.len()].copy_from_slice(p);
        n += p.len();
    }
    all[n] = b'\n';
    n += 1;
    match neo_rt::put(disk, &all[..n], RECNIK_FILE.len()) {
        Ok(_) => {
            if dos_lang() == 3 {
                println!("{}: {}", tr("Dodato u rečnik", ""), cyr(word));
            } else {
                println!("{}: {}", tr("Dodato u rečnik", "Added to the dictionary"), word);
            }
            if envarc_on_rad() {
                let _ = neo_rt::put(VOLUMES[RAD].1, &all[..n], RECNIK_FILE.len());
            }
            in_memory_note();
        }
        Err(e) => Shell::say_write_error("RECNIK:", e),
    }
}

/// The same word without the marks: `komsibut` finds `komšibut`, as a US
/// keyboard types it (č and ć as c, š as s, ž as z, đ as d).
fn plain_eq(word: &str, typed: &str) -> bool {
    let fold = |c: char| match c {
        'č' | 'ć' | 'Č' | 'Ć' => 'c',
        'š' | 'Š' => 's',
        'ž' | 'Ž' => 'z',
        'đ' | 'Đ' => 'd',
        c => c.to_ascii_lowercase(),
    };
    let a = word.chars().map(fold);
    let b = typed.chars().map(fold);
    a.eq(b)
}

/// A Cyrillic capital as its small letter (А-Я and the Serbian ones).
fn lower_cyr(c: char) -> char {
    let u = c as u32;
    let low = match u {
        0x410..=0x42F => u + 0x20,
        0x400..=0x40F => u + 0x50,
        _ => u,
    };
    char::from_u32(low).unwrap_or(c)
}

/// БРЕ (BRE): one of a few short answers.
fn bre() {
    const LINES: [&str; 4] = ["Ajde, bre!", "E, bre...", "Polako, bre.", "Samo da provri kafa, bre."];
    let line = LINES[(neo_rt::clock() % LINES.len() as u64) as usize];
    if dos_lang() == 3 {
        println!("{}", cyr(line));
    } else {
        println!("{}", line);
    }
}

/// Cyrillic names for the commonest commands (step 594): ДИР is DIR,
/// ПОМОЋ is HELP; the Latin and English names still work.
fn cyr_alias(cmd: &str) -> &str {
    const ALIASES: [(&str, &str); 12] = [
        ("дир", "dir"),
        ("помоћ", "help"),
        // Step 597: the Latin name the greeting gives, with or without ć.
        ("pomoć", "help"),
        ("pomoc", "help"),
        ("тип", "type"),
        ("изглед", "lookmenu"),
        ("крај", "endcli"),
        ("вер", "ver"),
        ("датум", "date"),
        ("речник", "recnik"),
        ("бре", "bre"),
        ("рестарт", "restart"),
    ];
    let lower_eq = |a: &str| {
        a.chars().count() == cmd.chars().count()
            && a.chars().zip(cmd.chars()).all(|(x, y)| x == lower_cyr(y) || y.to_lowercase().next() == Some(x))
    };
    ALIASES.iter().find(|(c, _)| lower_eq(c)).map_or(cmd, |(_, l)| l)
}

/// A pair in Neo DOS's language: Serbian in Latin or Cyrillic, or English.
/// A text longer than a `Txt` holds (240 bytes): printed in the language
/// of Neo DOS, the Cyrillic made piece by piece, then a new line.
fn say_long(sr: &str, en: &str) {
    match dos_lang() {
        2 => println!("{}", sr),
        3 => {
            let mut rest = sr;
            while !rest.is_empty() {
                let mut cut = rest.len().min(100);
                while cut < rest.len() && !rest.is_char_boundary(cut) {
                    cut += 1;
                }
                // At a space, so no word is cut in two.
                if cut < rest.len() {
                    cut = rest[..cut].rfind(' ').map(|k| k + 1).unwrap_or(cut);
                }
                print!("{}", cyr(&rest[..cut]));
                rest = &rest[cut..];
            }
            println!();
        }
        _ => println!("{}", en),
    }
}

pub(crate) fn tr(sr: &str, en: &str) -> Txt {
    match dos_lang() {
        2 => {
            let mut t = Txt::new();
            t.push(sr);
            t
        }
        3 => cyr(sr),
        _ => {
            let mut t = Txt::new();
            t.push(en);
            t
        }
    }
}

/// "<name>: no such file", in Neo DOS's language.
fn no_file(name: &str) {
    scripts::set_rc(20);
    usable::happened("nofile");
    println!("{}: {}", name, tr("nema takvog fajla", "no such file"));
}

/// `lang` as a number: en 1, sr 2, cyr 3, anything else (both) 0.
/// The keyboard layout of a word of `SETENV kbd`: 0 US, 1 Serbian Latin,
/// 2 Serbian Cyrillic (the Bar's US, SR and СР).
fn kbd_number(text: &str) -> u64 {
    let t = text.trim();
    let is = |words: &[&str]| words.iter().any(|w| t.eq_ignore_ascii_case(w));
    if is(&["sr", "srpski", "latin", "latinica", "sr-latn"]) {
        1
    } else if is(&["cyr", "cyrillic", "cirilica", "ćirilica", "ћирилица", "ср", "sr-cyrl"]) {
        2
    } else {
        0
    }
}

/// Sets the keyboard layout and says which one it is now.
fn set_layout(layout: u64) {
    if let Ok(now) = neo_rt::keyboard_layout(KEYBOARD, neo_rt::layout_set(layout)) {
        let name = ["US", "SR", "СР"][now.min(2) as usize];
        println!("{}: {}", tr("Tastatura", "Keyboard"), name);
    }
}

fn lang_number(text: &str) -> u64 {
    let t = text.trim();
    let is = |words: &[&str]| words.iter().any(|w| t.eq_ignore_ascii_case(w));
    if is(&["en", "english", "engleski", "eng"]) {
        1
    } else if is(&["sr", "srpski", "latin", "latinica", "sr-latn", "srl"]) {
        2
    } else if is(&["cyr", "cyrillic", "cirilica", "ćirilica", "ћирилица", "ср", "sr-cyrl", "src"]) {
        3
    } else {
        0
    }
}

/// The looks the chooser offers, in its order (step 148): the number the
/// desk knows each by, its name, and the word `SETENV look` takes.
/// Grey Office and Clear Grey are step 145, a small preview each.
/// The high-contrast look's number (step 150).
const CONTRAST_LOOK: u64 = 7;

const LOOK_CHOICES: [(u64, &str, &str); 33] = [
    neo_look::choice(0),
    neo_look::choice(1),
    neo_look::choice(2),
    neo_look::choice(3),
    neo_look::choice(4),
    neo_look::choice(5),
    neo_look::choice(6),
    neo_look::choice(7),
    neo_look::choice(8),
    neo_look::choice(9),
    neo_look::choice(10),
    neo_look::choice(11),
    neo_look::choice(12),
    neo_look::choice(13),
    neo_look::choice(14),
    neo_look::choice(15),
    neo_look::choice(16),
    neo_look::choice(17),
    neo_look::choice(18),
    neo_look::choice(19),
    neo_look::choice(20),
    neo_look::choice(21),
    neo_look::choice(22),
    neo_look::choice(23),
    neo_look::choice(24),
    neo_look::choice(25),
    neo_look::choice(26),
    neo_look::choice(27),
    neo_look::choice(28),
    neo_look::choice(29),
    neo_look::choice(30),
    neo_look::choice(31),
    neo_look::choice(32),
];

/// The desk's number for a look's word: 1 ICE Look (ICE 4), 3 ICE 8 (the
/// QL's MODE 8 colours, step 149), 2 Roots, 4 Grey Office, 5 Clear Grey
/// (step 145), otherwise 0 Neo Silver.
fn look_number(text: &str) -> u64 {
    // Step 862: the words come from neo-look.library.
    neo_look::number(text)
}

fn look_name(look: u64) -> &'static str {
    LOOK_CHOICES.iter().find(|c| c.0 == look).map_or("Neo Silver", |c| c.1)
}

/// The look chooser (step 148): LOOKMENU (also LOOKS, IZGLED) lists the
/// looks; a number picks one, the desk shows it at once and ENVARC:look
/// keeps it for the next start (the boot screen reads it too). A asks at
/// every start (`ENVARC:lookmenu on`), N never again; Enter alone goes on.
/// At start it comes only when `lookmenu` is on, before the startup
/// sequence, so a normal start does not wait for it. Fully optional, as
/// the owner asked.
/// Inspired by: the session menu of Linux login screens (GDM, LightDM,
/// 2000s) and Early Startup Control (AmigaOS Kickstart 2.0, 1990).
fn look_menu(keys: &mut Keyboard, hist: &mut History, at_start: bool) {
    let now = var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).map_or(0, look_number);
    let every = var_value(b"lookmenu").is_some_and(|t| t.eq_ignore_ascii_case(b"on"));
    println!("{} (Izbor izgleda)", if at_start { "Look for this start" } else { "Look chooser" });
    for (k, (n, name, _)) in LOOK_CHOICES.iter().enumerate() {
        println!("  {}  {}{}", k + 1, name, if *n == now { "   <- now" } else { "" });
    }
    println!("Asked at every start: {}.", if every { "yes" } else { "no" });
    println!(
        "1-{} picks a look (kept in ENVARC:look), A ask at every start, N never ask; Enter goes on.",
        LOOK_CHOICES.len()
    );
    print!("Look> ");
    let mut line = [0u8; LINE_MAX];
    let Some(text) = read_line(keys, &mut line, hist) else { return };
    let text = text.trim();
    let mut word = [0u8; 32];
    let pick = match text.as_bytes() {
        [] => {
            println!("Look: {} stays.", look_name(now));
            return;
        }
        // 1 to 27 (since 23 December 2026 there are more than nine).
        t if t.iter().all(u8::is_ascii_digit)
            && (1..=LOOK_CHOICES.len()).contains(&(text.parse::<usize>().unwrap_or(0))) =>
        {
            LOOK_CHOICES[text.parse::<usize>().unwrap_or(1) - 1].2
        }
        [b'a' | b'A'] => {
            setenv("save lookmenu on");
            println!("The chooser comes at every start now (N, or UNSETENV SAVE lookmenu, turns it off).");
            return;
        }
        [b'n' | b'N'] => {
            setenv("save lookmenu off");
            println!("No chooser at start. LOOKMENU, or the Neo menu's Look at start, brings it back.");
            return;
        }
        _ if look_number(text) != 0 || text.eq_ignore_ascii_case("silver") => {
            LOOK_CHOICES.iter().find(|c| c.0 == look_number(text)).map_or("silver", |c| c.2)
        }
        _ => {
            println!("LOOKMENU: 1 to {}, A, N or Enter. Look: {} stays.", LOOK_CHOICES.len(), look_name(now));
            return;
        }
    };
    let parts = [b"save look ".as_slice(), pick.as_bytes()];
    let mut n = 0;
    for p in parts {
        word[n..n + p.len()].copy_from_slice(p);
        n += p.len();
    }
    setenv(core::str::from_utf8(&word[..n]).unwrap_or("save look silver"));
}

/// Replaces each `$name` in `text` by its variable (nothing if unset) and
/// runs the line; a line that would grow past 250 letters is refused.
fn expand_and_run(shell: &mut Shell, hist: &History, text: &str, depth: u8) -> Option<i64> {
    let mut assigned = [0u8; 256];
    let text = match expand_assigns(text, &mut assigned) {
        Some(n) => core::str::from_utf8(&assigned[..n]).unwrap_or(text),
        None => text,
    };
    // Your own names (ASSIGN WORK: DH0:work/, step 246).
    let mut own = [0u8; 256];
    let is_assign = text.trim_start().get(..7).is_some_and(|w| w.eq_ignore_ascii_case("assign "));
    let own_n = if is_assign { None } else { scripts::expand_line(shell, text, &mut own) };
    let text = match own_n {
        Some(n) => core::str::from_utf8(&own[..n]).unwrap_or(text),
        None => text,
    };
    // FOR fills in its own $name for each word, so its line is left as typed.
    let is_for = text.trim_start().get(..4).is_some_and(|w| w.eq_ignore_ascii_case("for "));
    // BASIC's A$ and LEFT$( are its own (step 261), never Neo DOS $names.
    let is_basic = text.trim_start().get(..6).is_some_and(|w| w.eq_ignore_ascii_case("basic "));
    if !text.contains('$') || is_for || is_basic {
        return alias_and_run(shell, hist, text, depth);
    }
    let mut line = [0u8; 256];
    let mut n = 0;
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            let end = bytes[i + 1..]
                .iter()
                .position(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
                .map_or(bytes.len(), |p| i + 1 + p);
            let value = var_value(&bytes[i + 1..end]).unwrap_or(b"");
            if n + value.len() > line.len() {
                println!("The line is too long after the $ names are filled in.");
                return None;
            }
            line[n..n + value.len()].copy_from_slice(value);
            n += value.len();
            i = end;
        } else {
            if n == line.len() {
                println!("The line is too long after the $ names are filled in.");
                return None;
            }
            line[n] = bytes[i];
            n += 1;
            i += 1;
        }
    }
    match core::str::from_utf8(&line[..n]) {
        Ok(full) => alias_and_run(shell, hist, full, depth),
        Err(_) => None,
    }
}

/// Runs one command line, first replacing an alias at its start by its text.
fn alias_and_run(shell: &mut Shell, hist: &History, text: &str, depth: u8) -> Option<i64> {
    let text = text.trim();
    let (cmd, rest) = match text.split_once(' ') {
        Some((c, r)) => (c, r.trim()),
        None => (text, ""),
    };
    // Safe: only the one thread of Neo DOS uses the table.
    let table = unsafe { &*core::ptr::addr_of!(ALIAS_TABLE) };
    if let Some(a) =
        table.iter().find(|a| a.name_len > 0 && a.name[..a.name_len as usize].eq_ignore_ascii_case(cmd.as_bytes()))
    {
        let mut line = [0u8; ALIAS_TEXT + 1 + LINE_MAX];
        let t = a.text_len as usize;
        line[..t].copy_from_slice(&a.text[..t]);
        let mut n = t;
        if !rest.is_empty() && n + 1 + rest.len() <= line.len() {
            line[n] = b' ';
            line[n + 1..n + 1 + rest.len()].copy_from_slice(rest.as_bytes());
            n += 1 + rest.len();
        }
        if let Ok(full) = core::str::from_utf8(&line[..n]) {
            return run_command(shell, hist, full, depth);
        }
    }
    run_command(shell, hist, text, depth)
}

/// "name value" as one line for SET (names and values are short).
fn format_name_value(name: &str, value: &str) -> NameValue {
    let mut line = NameValue { bytes: [0; VAR_NAME + 1 + VAR_TEXT], len: 0 };
    for part in [name.as_bytes(), b" ", value.as_bytes()] {
        let room = line.bytes.len() - line.len;
        let n = part.len().min(room);
        line.bytes[line.len..line.len + n].copy_from_slice(&part[..n]);
        line.len += n;
    }
    line
}

struct NameValue {
    bytes: [u8; VAR_NAME + 1 + VAR_TEXT],
    len: usize,
}

impl core::ops::Deref for NameValue {
    type Target = str;
    fn deref(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

/// Where line `n` (from 1) starts in `text`; the end of the text for the
/// line after the last. None when there is no such line.
fn line_start(text: &[u8], n: usize) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let mut start = 0;
    for _ in 1..n {
        start += text[start..].iter().position(|&b| b == b'\n')? + 1;
    }
    (start <= text.len()).then_some(start)
}

/// The number of lines (each ends with a newline).
fn line_count(text: &[u8]) -> usize {
    text.iter().filter(|&&b| b == b'\n').count()
}

/// Puts `line` and a newline in `buf` (which holds `len` bytes) at `at`.
fn insert_line(buf: &mut [u8], len: &mut usize, at: usize, line: &[u8]) -> bool {
    let add = line.len() + 1;
    if *len + add > buf.len() {
        return false;
    }
    buf.copy_within(at..*len, at + add);
    buf[at..at + line.len()].copy_from_slice(line);
    buf[at + line.len()] = b'\n';
    *len += add;
    true
}

/// Takes the line starting at `at` out of `buf`.
fn delete_line(buf: &mut [u8], len: &mut usize, at: usize) {
    let end = at + buf[at..*len].iter().position(|&b| b == b'\n').map_or(*len - at, |p| p + 1);
    buf.copy_within(end..*len, at);
    *len -= end - at;
}

/// MORE <file>: a text file a page (20 lines) at a time; any key shows the
/// next page, Q stops.
fn more(shell: &Shell, keys: &mut Keyboard, name: &str) {
    const PAGE_LINES: usize = 20;
    if name.is_empty() {
        println!("MORE <file>");
        return;
    }
    let Some(data) = shell.read_text(name) else { return };
    let total = data.split(|&b| b == b'\n').count();
    for (i, line) in data.split(|&b| b == b'\n').enumerate() {
        show_line(line);
        if (i + 1) % PAGE_LINES == 0 && i + 1 < total {
            print!("-- more ({} of {} lines; Q stops) --", i + 1, total);
            let key = keys.next();
            println!("");
            if matches!(key, None | Some(b'q' | b'Q' | 0x1B | 0x04)) {
                return;
            }
        }
    }
}

/// EDIT <file>: a line editor. Commands: L (list), A text (add at the end),
/// I n text (insert before line n), R n text (replace line n), D n (delete
/// line n), W (save), Q (leave, W first to keep the changes), H (help).
fn edit(shell: &Shell, keys: &mut Keyboard, hist: &mut History, name: &str) {
    if name.is_empty() {
        println!("EDIT <file>");
        return;
    }
    // Safe: the one static buffer of this program.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(COPY_BUF) };
    let mut len = match shell.read_all(name, buf) {
        Some(n) if n < COPY_LEN => n,
        Some(_) => {
            println!("{}: too large to edit (32 KiB at most)", name);
            return;
        }
        None => {
            println!("{}", tr("Nov fajl. H pokazuje komande.", "A new file. H shows the commands."));
            0
        }
    };
    if len > 0 && buf[len - 1] != b'\n' {
        buf[len] = b'\n';
        len += 1;
    }
    let mut changed = false;
    let mut line = [0u8; LINE_MAX];
    loop {
        print!("edit> ");
        let Some(text) = read_line(keys, &mut line, hist) else { return };
        let text = text.trim();
        let (cmd, rest) = text.split_once(' ').map_or((text, ""), |(c, r)| (c, r.trim_start()));
        // For I and R: the line number first, then the text.
        let numbered = || -> Option<(usize, &str)> {
            let (n, t) = rest.split_once(' ').map_or((rest, ""), |(n, t)| (n, t));
            Some((n.parse::<usize>().ok().filter(|&n| n > 0)?, t))
        };
        let total = line_count(&buf[..len]);
        if cmd.eq_ignore_ascii_case("l") {
            for (i, l) in buf[..len].split(|&b| b == b'\n').take(total).enumerate() {
                print!("{:>4}  ", i + 1);
                show_line(l);
            }
            println!("{} {}.", total, plural(total, "line", "lines"));
        } else if cmd.eq_ignore_ascii_case("a") {
            let end = len;
            if insert_line(buf, &mut len, end, rest.as_bytes()) {
                changed = true;
            } else {
                println!("{}", tr("Nema mesta (najviše 32 KiB).", "No room (32 KiB at most)."));
            }
        } else if cmd.eq_ignore_ascii_case("i") || cmd.eq_ignore_ascii_case("r") {
            match numbered() {
                Some((n, t)) if n <= total + usize::from(cmd.eq_ignore_ascii_case("i")) => {
                    let at = line_start(&buf[..len], n).unwrap_or(len);
                    if cmd.eq_ignore_ascii_case("r") {
                        delete_line(buf, &mut len, at);
                    }
                    if insert_line(buf, &mut len, at, t.as_bytes()) {
                        changed = true;
                    } else {
                        println!("{}", tr("Nema mesta (najviše 32 KiB).", "No room (32 KiB at most)."));
                    }
                }
                _ => println!("I or R <line number> <text>, the line must exist"),
            }
        } else if cmd.eq_ignore_ascii_case("d") {
            match rest.parse::<usize>() {
                Ok(n) if n >= 1 && n <= total => {
                    let at = line_start(&buf[..len], n).unwrap_or(len);
                    delete_line(buf, &mut len, at);
                    changed = true;
                }
                _ => println!("D <line number>, the line must exist"),
            }
        } else if cmd.eq_ignore_ascii_case("w") {
            if shell.put(name, &buf[..len]) {
                println!(
                    "{} {} {} {}",
                    tr("Sačuvano", "Saved"),
                    line_count(&buf[..len]),
                    tr("redova u", "lines to"),
                    name
                );
                changed = false;
            }
        } else if cmd.eq_ignore_ascii_case("q") {
            if changed && rest != "!" {
                println!(
                    "{}",
                    tr(
                        "Ima izmena. W ih čuva, Q ! izlazi bez čuvanja.",
                        "There are changes. W saves them, Q ! leaves without saving."
                    )
                );
            } else {
                return;
            }
        } else if cmd.is_empty() {
        } else {
            println!("L list, A text, I n text, R n text, D n, W save, Q leave (Q ! drops changes)");
        }
    }
}

/// Prints the prompt: `VOL:> `, or the text of PROMPT where `%v` is the
/// volume (`BOOT:`) and `%t` the time of day (`14:05`).
fn show_prompt(current: usize) {
    // Safe: only the one thread of Neo DOS uses the text.
    let (text, len) = unsafe { &*core::ptr::addr_of!(PROMPT_TEXT) };
    if *len == 0 {
        // Ја волим Србију: `BOOT: Бре> ` (step 594).
        if srbija() {
            print!("{} Бре> ", Volume(VOLUMES[current].0));
        } else {
            print!("{}> ", Volume(VOLUMES[current].0));
        }
        return;
    }
    let text = &text[..*len];
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'%' && i + 1 < text.len() && (text[i + 1] == b'v' || text[i + 1] == b't') {
            if text[i + 1] == b'v' {
                print!("{}", Volume(VOLUMES[current].0));
            } else {
                let (_, _, _, h, m, _) = from_unix(neo_rt::clock());
                print!("{:02}:{:02}", h, m);
            }
            i += 2;
        } else {
            print!("{}", text[i] as char);
            i += 1;
        }
    }
    print!(" ");
}

/// PROMPT [text]: sets the prompt (`%v` volume, `%t` time); alone it puts the
/// plain prompt back.
fn set_prompt(arg: &str) {
    // Safe: only the one thread of Neo DOS uses the text.
    let (text, len) = unsafe { &mut *core::ptr::addr_of_mut!(PROMPT_TEXT) };
    if arg.len() > PROMPT_LEN || !arg.is_ascii() {
        println!("PROMPT: up to {} plain letters (%v the volume, %t the time).", PROMPT_LEN);
        return;
    }
    text[..arg.len()].copy_from_slice(arg.as_bytes());
    *len = arg.len();
}

/// SAVECFG: writes the aliases, variables and prompt to `dh0:s/user-startup`,
/// which Neo DOS runs at the next start.
fn save_config(shell: &Shell) {
    // Safe: the static buffer and tables of this program, one thread.
    let out = unsafe { &mut *core::ptr::addr_of_mut!(REPL_BUF) };
    let aliases = unsafe { &*core::ptr::addr_of!(ALIAS_TABLE) };
    let vars = unsafe { &*core::ptr::addr_of!(VAR_TABLE) };
    let (prompt, plen) = unsafe { &*core::ptr::addr_of!(PROMPT_TEXT) };
    let mut n = 0;
    let mut push = |parts: &[&[u8]]| {
        for p in parts {
            out[n..n + p.len()].copy_from_slice(p);
            n += p.len();
        }
    };
    push(&[b"; Made by SAVECFG\n"]);
    for a in aliases.iter().filter(|a| a.name_len > 0) {
        push(&[b"alias ", &a.name[..a.name_len as usize], b" ", &a.text[..a.text_len as usize], b"\n"]);
    }
    for v in vars.iter().filter(|v| v.name_len > 0) {
        push(&[b"set ", &v.name[..v.name_len as usize], b" ", &v.text[..v.text_len as usize], b"\n"]);
    }
    if *plen > 0 {
        push(&[b"prompt ", &prompt[..*plen], b"\n"]);
    }
    let name = "dh0:s/user-startup";
    if shell.put(name, &out[..n]) {
        println!("Saved to {}; it runs when Neo DOS starts.", name);
    }
}

/// Takes the next word off the front of `rest`.
fn next_word<'a>(rest: &mut &'a str) -> Option<&'a str> {
    let t = rest.trim_start();
    if t.is_empty() {
        return None;
    }
    let (w, tail) = t.split_once(' ').unwrap_or((t, ""));
    *rest = tail;
    Some(w)
}

/// Runs one command line: fills in `$names`, then aliases.
/// The words after WIZARD (SR VODIC, VODIČ, ВОДИЧ) on a typed line.
fn guide_words(text: &str) -> Option<&str> {
    let (first, rest) = text.split_once(' ').unwrap_or((text, ""));
    ["wizard", "vodic", "vodič", "водич"]
        .iter()
        .any(|w| first.eq_ignore_ascii_case(w) || first == *w)
        .then(|| rest.trim())
}

fn command(shell: &mut Shell, hist: &History, text: &str, depth: u8) -> Option<i64> {
    // The Drawer's window (step 226): its close box is seen here.
    drawer::poll();
    // Typed with the Cyrillic layout on: no command or program is called
    // so, and the same keys in Latin are what was meant.
    let mut latin = [0u8; LINE_MAX];
    let typed = text.trim_start().split(' ').next().unwrap_or("");
    let text = match typed.chars().next().and_then(neo_keys::latin_key) {
        Some(_) if depth == 0 && shell.find_program(typed).is_none() => {
            let mut n = 0;
            for c in text.chars() {
                let c = neo_keys::latin_key(c).unwrap_or(c);
                if n + c.len_utf8() <= latin.len() {
                    n += c.encode_utf8(&mut latin[n..]).len();
                }
            }
            let l = core::str::from_utf8(&latin[..n]).unwrap_or(text);
            println!("= {}", l);
            l
        }
        _ => text,
    };
    // Every command starts with a good return code; IF and RC look at the
    // one before (step 247).
    let first = text.trim_start().split(' ').next().unwrap_or("");
    if !first.eq_ignore_ascii_case("if") && !first.eq_ignore_ascii_case("rc") {
        scripts::set_rc(0);
    }
    // Step 274: `>`, `>>`, `NIL:` and `|` for every command.
    if let Some(r) = redirect::run(shell, hist, text, depth) {
        return r;
    }
    // The last typed command's whole output is kept for CLIP LAST (step
    // 771, *Copy the whole message*); TEE has its own capture, CLIP keeps
    // the one before it.
    let keep =
        depth == 0 && !first.is_empty() && !["tee", "clip", "ostava"].iter().any(|w| first.eq_ignore_ascii_case(w));
    if depth == 0 {
        // Step 240: *Watch me* keeps the typed commands.
        bridges::record(text);
        // Step 1301: a sound profile whose time is over goes back to Normal.
        modes::tick();
        // Step 1302: a calm card when memory runs low.
        steady::memguard_tick();
        // Step 1424: the status strip follows what waits.
        lights::tick(shell);
        // Step 1233: the file of TYPE, SHEET, TALAS OPEN... for CONTINUE.
        let rest = text.trim_start().get(first.len()..).unwrap_or("");
        everyday::touched(shell, first, rest);
    }
    if !keep {
        return expand_and_run(shell, hist, text, depth);
    }
    let buf = clip::last_buffer();
    neo_rt::capture_start(&mut buf[..]);
    let r = expand_and_run(shell, hist, text, depth);
    clip::last_done(neo_rt::capture_end());
    // Step 923: the last failed command, for WHATNOW.
    if !first.eq_ignore_ascii_case("whatnow") && !first.eq_ignore_ascii_case("stasad") {
        bridges::note_result(text, scripts::rc());
        // Step 1201: no dead end; an error names the next step.
        if scripts::rc() >= 10 {
            println!("{}", tr("Šta sad? STASAD kaže sledeći korak.", "What now? WHATNOW says the next step."));
        }
    }
    r
}

/// Runs the commands another command left waiting (ADDRESS, MACRO PLAY,
/// PLUMB, TTP…), one level deeper.
fn run_queued(shell: &mut Shell, hist: &History, depth: u8) {
    let n = bridges::take();
    for k in 0..n {
        let mut line = [0u8; 160];
        let c = bridges::queued(k, &mut line);
        let mut copy = [0u8; 160];
        let len = c.len();
        copy[..len].copy_from_slice(c.as_bytes());
        let c = core::str::from_utf8(&copy[..len]).unwrap_or("");
        println!("> {}", c);
        command(shell, hist, c, depth + 1);
    }
}

/// Prints a line of a text file (its first 200 bytes); unprintable bytes
/// show as dots, letters in UTF-8 (č, Cyrillic) as themselves.
fn show_line(line: &[u8]) {
    let mut end = line.len().min(200);
    while end < line.len() && end > 0 && line[end] & 0xC0 == 0x80 {
        end -= 1;
    }
    print_text(&line[..end], false);
    println!("");
}

/// Prints text: UTF-8 letters as they are (Latin with č, Cyrillic: step
/// 374), control characters and bytes that are not UTF-8 as dots; with
/// `newlines`, a line feed starts a new line.
fn print_text(mut bytes: &[u8], newlines: bool) {
    let show = |text: &str| {
        let mut run = 0;
        for (i, c) in text.char_indices() {
            if (c == '\n' && newlines) || (c >= ' ' && c != '\u{7f}' && !('\u{80}'..'\u{a0}').contains(&c)) {
                continue;
            }
            print!("{}.", &text[run..i]);
            run = i + c.len_utf8();
        }
        print!("{}", &text[run..]);
    };
    while !bytes.is_empty() {
        match core::str::from_utf8(bytes) {
            Ok(text) => {
                show(text);
                break;
            }
            Err(e) => {
                let good = e.valid_up_to();
                show(core::str::from_utf8(&bytes[..good]).unwrap_or(""));
                print!(".");
                bytes = &bytes[good + e.error_len().unwrap_or(bytes.len() - good).max(1)..];
            }
        }
    }
}

/// How many bytes at the end of `bytes` start a UTF-8 letter that is not
/// complete (0 to 3).
fn utf8_cut(bytes: &[u8]) -> usize {
    for back in 1..=3.min(bytes.len()) {
        let b = bytes[bytes.len() - back];
        if b & 0xC0 != 0x80 {
            let need = if b >= 0xF0 {
                4
            } else if b >= 0xE0 {
                3
            } else if b >= 0xC0 {
                2
            } else {
                1
            };
            return if need > back { back } else { 0 };
        }
    }
    0
}

/// Runs one command line. Returns the exit code when the line ends Neo DOS.
/// `depth` is 0 when typed and 1 inside a script (scripts do not nest).
fn run_command(shell: &mut Shell, hist: &History, text: &str, depth: u8) -> Option<i64> {
    let text = text.trim();
    let (cmd, arg) = match text.split_once(' ') {
        Some((c, a)) => (c, a.trim()),
        None => (text, ""),
    };
    let cmd = cyr_alias(cmd);
    // Step 814: a Serbian name in either script is the English command, and
    // its Serbian argument words (SVE, SILOM, U, OD) the English ones.
    let mut sr_args = Txt::new();
    let (cmd, arg) = match srdos::english(cmd) {
        Some(en) => {
            let mut first = true;
            for w in arg.split(' ') {
                // KOPIRAJ a U b: COPY takes "a b", so U is left out.
                if w.eq_ignore_ascii_case("u") && matches!(en, "copy" | "move" | "rename") {
                    continue;
                }
                if !first {
                    sr_args.push(" ");
                }
                first = false;
                sr_args.push(srdos::english_arg(w).unwrap_or(w));
            }
            // A Txt holds 240 bytes: a longer line keeps its own words (U and
            // the Serbian words make it no longer).
            let fits = arg.len() < 200;
            (en, if fits { sr_args.as_str() } else { arg })
        }
        None => (cmd, arg),
    };
    let is = |name: &str| cmd.eq_ignore_ascii_case(name);
    if cmd.is_empty() {
    } else if arg.len() >= 4 && disc::cd0(shell, cmd, arg) {
        // Step 215: DIR, TYPE and COPY inside a mounted image (CD0:).
    } else if is("eject") || is("izbaci") {
        disc::eject();
    } else if arg == "?" && scripts::template(cmd) {
        // `COMMAND ?`: the AmigaDOS template (step 245).
    } else if is("ask") {
        scripts::ask(arg);
    } else if (is("ntp")
        || is("trace")
        || is("traceroute")
        || is("tracert")
        || is("nslookup")
        || is("dns")
        || is("ping"))
        && !offline::allow(arg)
    {
        // Step 577: the Offline day keeps the network quiet.
    } else if is("ntp") {
        nettools::ntp(arg);
    } else if is("route") {
        nettools::route();
    } else if is("trace") || is("traceroute") || is("tracert") {
        nettools::trace(arg);
    } else if is("nslookup") || is("dns") {
        nettools::nslookup(arg);
    } else if is("tz") || is("zona") {
        nettools::tz(arg);
    } else if is("events") || is("dogadjaji") {
        events::command(shell, hist, arg);
    } else if is("zip") {
        zip::zip(shell, arg);
    } else if is("unpack") || is("unzip") || is("raspakuj") {
        zip::zip(shell, join_words("unpack", arg).as_str());
    } else if is("pack") || is("spakuj") {
        zip::zip(shell, join_words("pack", arg).as_str());
    } else if is("image") || is("slikadiska") {
        image::command(shell, arg);
    } else if is("diskhealth") || is("zdravljediska") {
        health::command(arg);
    } else if is("disks") || is("diskovi") {
        disks::command(arg);
    } else if is("filenote") || is("beleska") {
        notes::filenote(shell, arg);
    } else if is("suitcase") || is("kofer") {
        // SUITCASE [UNPACK|PACKER|UNDO] (step 1563).
        suitcase::command(shell, arg);
    } else if is("deskpic") || is("slikastola") {
        // DESKPIC <file>|FILL|WHOLE|OFF (step 1563).
        deskpic::command(shell, arg);
    } else if is("filters") || is("formati") {
        formats::command(shell, arg);
    } else if is("charset") || is("starapisma") {
        // CHARSET [GUESS|FIX|LIST] (step 1578).
        oldtext::command(shell, arg);
    } else if is("charsetconvert") || is("kodnastrana") {
        notes::charsetconvert(shell, arg);
    } else if is("rc") {
        println!("RC {}", scripts::rc());
    } else if is("dir") || is("ls") {
        // Step 772c: DIR <file.zip>/ goes into the archive like a drawer.
        if bridges::image_as_folder(arg, false) {
            run_queued(shell, hist, depth);
        } else if !zip::as_folder(shell, arg, false) && !archives::as_folder(shell, arg, false) {
            shell.dir(arg);
        }
    } else if is("type") || is("cat") {
        if bridges::image_as_folder(arg, true) {
            run_queued(shell, hist, depth);
        } else if !zip::as_folder(shell, arg, true) && !archives::as_folder(shell, arg, true) {
            shell.type_file(arg);
        }
    } else if cmd.starts_with('!') {
        // !n runs line n of HISTORY again, !! the one before this line.
        let wanted = &text[1..];
        // `!!`: the latest line that is not itself a recall.
        let own = hist.session();
        let latest = (2..=own).find(|&back| hist.get(back).first() != Some(&b'!')).map(|back| own + 1 - back);
        let number = if wanted == "!" { latest } else { wanted.parse::<usize>().ok() };
        match number {
            Some(n) if n >= 1 && n < own => {
                let line = hist.get(own - n + 1);
                if line.first() == Some(&b'!') {
                    println!("{}: that line is a recall itself", wanted);
                } else {
                    let mut copy = [0u8; LINE_MAX];
                    copy[..line.len()].copy_from_slice(line);
                    if let Ok(again) = core::str::from_utf8(&copy[..line.len()]) {
                        println!("{}", again);
                        return command(shell, hist, again, depth);
                    }
                }
            }
            _ => println!("!<number> runs a line of HISTORY again, !! the one before"),
        }
    } else if is("savecfg") {
        save_config(shell);
    } else if is("prompt") {
        set_prompt(arg);
    } else if is("tree") {
        shell.tree(arg);
    } else if is("replace") {
        shell.replace(arg);
    } else if is("touch") {
        shell.touch(arg);
    } else if is("write") {
        shell.write(arg);
    } else if is("copy") && arg.trim_start().get(..4).is_some_and(|p| p.eq_ignore_ascii_case("prt:")) {
        // COPY PRT: <scan.jpg> [...] (step 753): a photocopy job.
        printing::copy_job(shell, &arg.trim_start()[4..]);
    } else if is("copy") {
        shell.copy(arg);
    } else if is("delete") || is("del") || is("rm") {
        shell.delete(arg);
        usable::after_delete(shell, arg);
    } else if is("wait") {
        // WAIT <seconds>: pauses (1 to 60), by the clock.
        match arg.parse::<u64>() {
            Ok(n @ 1..=60) => {
                let end = neo_rt::clock() + n;
                while neo_rt::clock() < end {
                    neo_rt::sleep(10);
                }
                println!("Waited {} seconds.", n);
            }
            _ => println!("WAIT <1 to 60> seconds"),
        }
    } else if is("for") {
        // FOR <name> IN <word> ... DO <command>: the command once for each word,
        // with $name set to it (at most 20 words).
        let usage = || println!("FOR <name> IN <word> ... DO <command>");
        let mut r = arg;
        let name = next_word(&mut r);
        let (Some(name), Some(in_word)) = (name, next_word(&mut r)) else {
            usage();
            return None;
        };
        if !in_word.eq_ignore_ascii_case("in") {
            usage();
            return None;
        }
        // Find the word DO: the words before it are the list, the rest the command.
        let mut at = 0;
        let mut do_at = None;
        for w in r.split(' ') {
            if w.eq_ignore_ascii_case("do") {
                do_at = Some(at);
                break;
            }
            at += w.len() + 1;
        }
        let Some(do_at) = do_at else {
            usage();
            return None;
        };
        let (list, body) = (&r[..do_at], r[do_at..].split_once(' ').map_or("", |(_, b)| b.trim()));
        if body.is_empty() {
            usage();
            return None;
        }
        let mut count = 0;
        for word in list.split(' ').filter(|w| !w.is_empty()) {
            count += 1;
            if count > 20 {
                println!("FOR: 20 words at most.");
                break;
            }
            set_var(&format_name_value(name, word));
            if let Some(code) = command(shell, hist, body, depth) {
                return Some(code);
            }
        }
    } else if is("if") {
        // IF [NOT] EXISTS <file> <command>   or   IF [NOT] <a> = <b> <command>
        let mut rest = arg;
        let mut negate = false;
        if let Some((w, r)) = rest.split_once(' ') {
            if w.eq_ignore_ascii_case("not") {
                negate = true;
                rest = r.trim();
            }
        }
        let mut r = rest;
        let first = next_word(&mut r);
        // IF WARN|ERROR|FAIL <command>: the last return code (step 247).
        if let Some(w) = first.filter(|w| ["warn", "error", "fail"].iter().any(|x| w.eq_ignore_ascii_case(x))) {
            let limit = if w.eq_ignore_ascii_case("warn") {
                5
            } else if w.eq_ignore_ascii_case("error") {
                10
            } else {
                20
            };
            if (scripts::rc() >= limit) != negate && !r.trim().is_empty() {
                return command(shell, hist, r, depth);
            }
            return None;
        }
        let verdict = match first {
            Some(w) if w.eq_ignore_ascii_case("exists") => {
                next_word(&mut r).map(|f| shell.open(f).map(|h| close_after(h, ())).is_some())
            }
            Some(a) => match (next_word(&mut r), next_word(&mut r)) {
                (Some("="), Some(b)) => Some(a == b),
                _ => None,
            },
            None => None,
        };
        match verdict {
            Some(v) if !r.trim().is_empty() => {
                if v != negate {
                    return command(shell, hist, r, depth);
                }
            }
            _ => println!("IF [NOT] EXISTS <file> <command>, or IF [NOT] <a> = <b> <command>"),
        }
    } else if is("set") {
        let (first, rest) = arg.split_once(' ').unwrap_or((arg, ""));
        if first.eq_ignore_ascii_case("env") && !rest.trim().is_empty() {
            println!("Did you mean: SETENV {}? (SET ENV sets a variable named ENV.)", rest.trim());
        } else {
            set_var(arg);
        }
    } else if is("setenv") {
        usable::before_setenv(arg);
        setenv(arg);
    } else if is("getenv") {
        getenv(arg);
    } else if is("unsetenv") {
        unsetenv(arg);
    } else if is("env") {
        set_var("");
    } else if is("envarc") {
        // ENVARC VERSIONS / RESTORE (steps 277 and 278).
        if !envver::command(arg) {
            load_envarc(false);
        }
    } else if is("alias") {
        alias(arg);
    } else if is("tac") {
        shell.tac(arg);
    } else if is("number") || is("nl") {
        shell.number(arg);
    } else if is("uniq") {
        shell.uniq(arg);
    } else if is("calc") || is("racunaj") || is("računaj") {
        // Step 1423: decimals, %, ^ and units too.
        sums::calc(arg);
    } else if is("rate") || is("kurs") {
        // RATE <code> <dinars> (step 1423): rates typed by hand.
        sums::rates(arg);
    } else if is("hexdump") || is("hex") {
        shell.hexdump(arg);
    } else if is("sort") {
        shell.sort(arg);
    } else if is("cmp") {
        shell.cmp(arg);
    } else if (is("find") || is("nadji") || is("nađi"))
        && arg.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case("all") || w.eq_ignore_ascii_case("sve"))
    {
        // FIND ALL <word> (step 921, Win+Space): one search across the system.
        let rest = arg.trim_start();
        usable::find_all(shell, rest.split_once(' ').map_or("", |(_, r)| r));
    } else if is("findhit") || is("nadji") || is("nađi") {
        // FINDHIT [LAST|<address>] (step 1176): where a hit was.
        keeper::findhit(shell, arg);
    } else if is("find") {
        shell.find(arg);
    } else if is("wc") {
        shell.wc(arg);
    } else if is("du") {
        shell.du(arg);
    } else if is("newest") {
        shell.newest(arg);
    } else if is("crc") {
        shell.crc(arg);
    } else if is("head") {
        shell.head_tail(arg, false);
    } else if is("tail") {
        shell.head_tail(arg, true);
    } else if is("search") || is("grep") {
        shell.search(arg);
    } else if is("move") || is("mv") {
        shell.move_files(arg);
        usable::after_rename(shell, arg);
    } else if is("rename") || is("ren") {
        shell.rename(arg);
        usable::after_rename(shell, arg);
    } else if is("bin") {
        shell.bin();
    } else if is("restore") {
        // RESTORE <file>.timetrip (step 362); otherwise from the Bin.
        if arg.split_whitespace().next().is_some_and(|f| {
            (f.len() > 9 && f.as_bytes()[f.len() - 9..].eq_ignore_ascii_case(b".timetrip")) || f.ends_with(':')
        }) {
            timetrip::restore(&shell, arg);
        } else {
            shell.restore(arg);
        }
    } else if is("backup") && first_word_is(arg, &["status", "stanje"]) {
        // BACKUP STATUS (step 1214): when the last backup was.
        steady::backup_status(shell);
    } else if is("backup") {
        timetrip::backup(&shell, arg);
    } else if is("emptybin") {
        shell.emptybin();
    } else if is("repeat") {
        // REPEAT <n> <command>: the command n times (1 to 20); not inside
        // a script or another REPEAT.
        let (n, rest) = arg.split_once(' ').unwrap_or((arg, ""));
        match n.parse::<u32>() {
            Ok(n @ 1..=20) if !rest.trim().is_empty() && depth == 0 => {
                for _ in 0..n {
                    if let Some(code) = command(shell, hist, rest, 1) {
                        return Some(code);
                    }
                }
            }
            _ => println!("REPEAT <1 to 20> <command> (typed, not in a script)"),
        }
    } else if morphos::is_link(text) || is("open") && morphos::is_link(arg) {
        // Step 773: neo: links.
        morphos::open_link(shell, hist, if is("open") { arg } else { text }, depth);
    } else if is("hash") {
        // Step 776: the commands from MorphOS.
        morphos::hash(shell, arg);
    } else if is("timeit") {
        morphos::timeit(shell, hist, arg, depth);
    } else if is("newer") {
        morphos::newer(shell, arg);
    } else if is("pathpart") {
        morphos::pathpart(arg);
    } else if is("tee") {
        morphos::tee(shell, hist, arg, depth);
    } else if is("requeststring") {
        morphos::requeststring(arg);
    } else if is("requestchoice") {
        morphos::requestchoice(arg);
    } else if is("waitfor") {
        morphos::waitfor(shell, arg);
    } else if is("battery") || is("baterija") {
        morphos::battery();
    } else if is("netstat") {
        morphos::netstat();
    } else if is("quote") {
        morphos::quote(arg);
    } else if is("freeze") || is("zamrzni") {
        // Step 769: pause a program by its name too.
        morphos::freeze(arg, false);
    } else if is("thaw") || is("odmrzni") {
        morphos::freeze(arg, true);
    } else if is("link") {
        morphos::link(arg);
    } else if is("voyager") || is("putnik") {
        // Step 876: the homage to Voyager (About and the platinum ball).
        voyager::command(arg);
    } else if is("disc") || is("disk") {
        // Steps 869 and 870: disc images (neo-disc.library).
        disc::command(shell, arg);
    } else if is("talas") || is("wave") {
        // Step 867: Wave, Gramophone's Edit mode (neo-wave.library).
        talas::talas(shell, arg);
    } else if is("ritam") || is("ritam8") {
        // Step 871: Ritam 8 (working name).
        talas::ritam(arg);
    } else if is("kiselina") || is("kiselina3") {
        talas::kiselina(arg);
    } else if is("samples") || is("semplovi") {
        // Step 872: the SAMPLES: pack.
        talas::samples(shell, arg);
    } else if is("basic") {
        // Step 865: Neo BASIC from neo-basic.library.
        basic::basic(shell, hist, arg, depth);
    } else if is("film") || is("neofilm") {
        // FILM (steps 1092, 1093): NeoFilm's own window.
        neofilm::film(shell, arg);
    } else if is("room") || is("soba") {
        // ROOM (SR SOBA, step 798): the folder as a 2.5D room.
        room::room(shell, arg);
    } else if is("look") && first_word_is(arg, &["desk", "sto"]) {
        // LOOK DESK ROOM|FLAT (step 798): the Room, or back to the flat desk.
        let rest = arg.trim().split_once(' ').map_or("", |x| x.1).trim();
        if rest.eq_ignore_ascii_case("room") || rest.eq_ignore_ascii_case("soba") {
            room::room(shell, "");
        } else {
            println!("{}", tr("Sto je ravan (SOBA otvara sobu 2.5D).", "The desk is flat (ROOM opens the 2.5D room)."));
        }
    } else if is("look") && first_word_is(arg, &["fonts", "fontovi"]) {
        // LOOK FONTS (step 1684).
        fonts::of_look();
    } else if is("look") && first_word_is(arg, &["inside", "unutra"]) {
        // LOOK INSIDE <file.neoapp> (step 976).
        steady::inside(shell, arg.split_once(' ').map_or("", |(_, r)| r));
    } else if is("look") && first_word_is(arg, &["pick", "biraj"]) {
        // LOOK PICK [1|2|3] (step 1211).
        steady::look_pick(arg.split_once(' ').map_or("", |(_, r)| r));
    } else if is("look") && first_word_is(arg, &["photo", "foto"]) {
        // LOOK PHOTO <file.jpg> (step 1311): a look from a photo.
        jpeg::look_from_photo(shell, arg.split_once(' ').map_or("", |(_, r)| r));
    } else if is("look") && first_word_is(arg, &["try", "probaj", "keep", "zadrzi", "zadrži", "back", "vrati"]) {
        // LOOK TRY|KEEP|BACK (step 1229): a look shown before it is kept.
        everyday::look_try(arg);
    } else if is("look") && first_word_is(arg, &["for", "za"]) {
        // LOOK FOR <program> <look> (step 573).
        looks::look_for(arg.split_once(' ').map_or("", |(_, r)| r));
    } else if is("look") {
        // Steps 862 to 864: neo-look, neo-locale and neo-lux.
        libapis::look(arg);
    } else if is("locale") || is("lokal") {
        libapis::locale(arg);
    } else if is("pin") || is("zakaci") || is("zakači") {
        // PIN <program> <action> (step 1203).
        libapis::pin(arg, true);
    } else if is("unpin") || is("otkaci") || is("otkači") {
        libapis::pin(arg, false);
    } else if is("lux") {
        libapis::lux(shell, hist, arg);
    } else if is("hw") || is("uredjaji") || is("uređaji") {
        // Step 860: the devices from neo-hw.library.
        hw::command(arg);
    } else if guide_words(text).is_some() {
        // From a script or a FOR: no one to ask, defaults (step 852).
        guide::wizard(shell, hist, None, arg);
    } else if is("execute") || is("source") {
        shell.execute(arg, hist, depth);
    } else if is("run") {
        shell.run(arg);
    } else if is("cd") {
        shell.cd(arg);
    } else if is("info") {
        shell.info();
    } else if is("echo") {
        shell.echo(arg);
    } else if is("bootlog") || is("dmesg") || is("boot.log") {
        bootlog(arg);
    } else if is("smp") {
        // SMP alone, as the test list asks (the owner's report, 30.11.2026:
        // "BOOTLOG smp" was typed as a command): the start-up line and CPU.
        bootlog("smp");
        run_command(shell, hist, "cpu", depth + 1);
    } else if is("kit") && arg.trim().eq_ignore_ascii_case("gadgets") {
        kitmore::kit_gadgets();
    } else if is("kit") {
        kit(arg);
    } else if is("theme") || is("tema") {
        kitmore::theme(shell, arg);
    } else if (is("icons") || is("ikone")) && iconsets::command(arg) {
    } else if is("icons") || is("ikone") {
        kitmore::icons_cmd();
    } else if is("thumb") || is("slicica") {
        kitmore::thumb_cmd(shell, arg);
    } else if (is("notify") || is("javi")) && !arg.trim().is_empty() && modes::hold_notify(arg) {
        // Step 1185: Focus keeps it for later.
    } else if (is("notify") || is("javi")) && !arg.trim().is_empty() && puma::quiet() {
        // Step 991: Do not disturb from the Quick panel.
        println!("{}", tr("Ne uznemiravaj: obaveštenje ćuti.", "Do not disturb: the notification keeps quiet."));
    } else if (is("notify") || is("javi")) && !arg.trim().is_empty() && offline::active() {
        println!("{}", tr("Dan bez mreže: obaveštenje ćuti.", "Offline day: the notification keeps quiet."));
    } else if is("notify") || is("javi") {
        kitmore::notify(arg);
    } else if is("mount") || is("montiraj") {
        mount(arg, false);
    } else if is("dismount") || is("umount") || is("unmount") || is("izbaci") {
        mount(arg, true);
    } else if (is("usb") || is("lsusb"))
        && (arg.trim().eq_ignore_ascii_case("speed") || arg.trim().eq_ignore_ascii_case("brzina"))
    {
        // USB SPEED (step 1407): each USB disk timed, UAS or Bulk-Only.
        disks::usb_speed();
    } else if is("usb") || is("lsusb") {
        hardware(neo_rt::HW_USB, "USB");
    } else if is("pci") || is("lspci") {
        hardware(neo_rt::HW_PCI, "PCI");
    } else if is("cpu") && (arg.trim().eq_ignore_ascii_case("fit") || arg.trim().eq_ignore_ascii_case("build")) {
        // CPU FIT (step 337): which Neo build fits.
        modes::cpu_fit();
    } else if is("cpu") || is("cpus") || is("lscpu") {
        let mut buf = [0u8; 8192];
        match neo_rt::hardware(KEYBOARD, neo_rt::HW_CPU, &mut buf) {
            Ok(n) => {
                for l in core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?").lines() {
                    println!("{}", l);
                }
            }
            Err(e) => println!("CPU: cannot ask the kernel ({:?})", e),
        }
    } else if is("profile") || is("cpuid") || is("features") {
        // Step 495: which optimisation profile the processor fits, every
        // FPU/vector and MMU feature, and the fallback for each missing one.
        let mut buf = [0u8; 8192];
        match neo_rt::hardware(KEYBOARD, neo_rt::HW_PROFILE, &mut buf) {
            Ok(n) => {
                for l in core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?").lines() {
                    println!("{}", l);
                }
            }
            Err(e) => println!("PROFILE: cannot ask the kernel ({:?})", e),
        }
    } else if is("history") {
        let own = hist.session();
        for back in (1..=own).rev() {
            println!("{:3}  {}", own - back + 1, core::str::from_utf8(hist.get(back)).unwrap_or("?"));
        }
        if hist.loaded > 0 {
            println!(
                "({} {})",
                hist.loaded,
                tr(
                    "starijih redova iz prošlog rada: strelice i Ctrl+R",
                    "older lines from last time: the arrows and Ctrl+R"
                )
            );
        }
    } else if is("date") || is("time") {
        let now = neo_rt::clock();
        let (y, mo, d, h, mi, s) = from_unix(now);
        println!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", y, mo, d, h, mi, s);
        // The time zone (step 250).
        nettools::local_line(now);
    } else if is("plan9") {
        easter_egg(PLAN9);
    } else if is("onelove") {
        easter_egg(ONELOVE);
    } else if is("roots") {
        easter_egg(ROOTS);
    } else if is("dub") {
        easter_egg(DUB);
    } else if is("skank") {
        easter_egg(SKANK);
    } else if is("irie") {
        easter_egg(IRIE);
    } else if is("ulla") {
        easter_egg(ULLA);
    } else if is("boing") {
        easter_egg(BOING);
    } else if is("knight") {
        println!("Ni! Ni! Ni! Bring us a shrubbery. (Monty Python)");
    } else if is("haiku") {
        let h = HAIKU[(neo_rt::clock() % HAIKU.len() as u64) as usize];
        easter_egg(h);
    } else if is("koan") || is("fortune") {
        koan();
    } else if is("recnik") || is("rečnik") || is("dictionary") {
        recnik(arg);
    } else if is("bre") {
        bre();
    } else if (is("mem") && (arg.trim().eq_ignore_ascii_case("numa") || arg.trim().eq_ignore_ascii_case("nodes")))
        || is("numa")
    {
        // MEM NUMA (step 300): the NUMA nodes.
        print_hw(neo_rt::HW_NUMA);
    } else if is("mem") {
        mem();
    } else if (is("iostat") || is("diskspeed")) && !arg.trim().is_empty() {
        // IOSTAT BATCH (step 299): many reads in one call.
        let a = arg.trim();
        if a.eq_ignore_ascii_case("batch") || a.eq_ignore_ascii_case("ring") {
            io_batch_demo();
        } else {
            println!("IOSTAT [BATCH]  (what every disk did; BATCH reads every BOOT: file in one call)");
        }
    } else if is("iostat") || is("diskspeed") {
        // IOSTAT (step 303): what every disk did, its speed and path.
        print_hw(neo_rt::HW_IOSTAT);
        println!(
            "{}",
            tr(
                "UGODI TEST DISK meri koja veličina zahteva je ovde najbrža.",
                "TUNE TEST DISK measures which request size is fastest here."
            )
        );
    } else if is("hangs") || is("zastoj") || is("zastoji") {
        hangs(arg);
    } else if is("avail") {
        avail(arg);
    } else if is("bench") && first_word_is(arg, &["25d", "room", "soba"]) {
        // BENCH 25D (step 1394, stage 1), also BENCH ROOM (step 1255): the
        // Room drawn in software.
        let rest = arg.trim().split_once(' ').map_or("", |x| x.1);
        room::bench(rest.trim());
    } else if is("bench") {
        bench(arg);
    } else if is("temp") {
        temp(arg);
    } else if is("tour") && arg.trim().len() > 5 && arg.trim()[..5].eq_ignore_ascii_case("from ") {
        kitmore::tour_from(&arg.trim()[5..]);
    } else if is("tour") && first_word_is(arg, &["cards", "kartice"]) {
        // TOUR CARDS (step 1204): five cards, about a minute.
        keeper::tour_cards();
    } else if is("tour") {
        tour(arg);
    } else if is("sound") || is("audio") {
        sound(arg);
    } else if is("goodbye") || is("rastanak") {
        goodbye(arg);
    } else if is("libstat") || is("biblioteke") {
        libstat::libstat(arg);
    } else if is("gfx") || is("grafika") || is("screen") {
        gfx(arg);
    } else if is("secureboot") || is("sb") {
        // SECUREBOOT (step 657): the chain of trust, link by link.
        print_hw(neo_rt::HW_SECUREBOOT);
    } else if is("syscheck") || is("sistem") {
        // SYSCHECK (step 342): the system volume against its SHA-256 list.
        print_hw(neo_rt::HW_SYSCHECK);
    } else if is("fscheck") || is("fsck") {
        fscheck();
    } else if is("net") || is("mreza") || is("mreža") || is("network") {
        net(arg);
    } else if is("ping") {
        net("ping");
    } else if (is("grab") || is("record")) && steady::privacy_blocks(cmd) {
        // PRIVACY ON (step 1314): no screen pictures or recordings.
    } else if is("grab") {
        grab(arg);
    } else if is("record") {
        record(arg);
    } else if is("sensors") || is("senzori") {
        // SENSORS (step 208): the processor's temperature and the last hour.
        print_hw(neo_rt::HW_SENSORS);
        if arg.trim().eq_ignore_ascii_case("show") && !neo_rt::tell_desk(neo_rt::CARETAKER, 2, 0) {
            println!("{}", tr("Nema radnog stola.", "There is no desk."));
        }
    } else if (is("keys") || is("tasteri")) && arg.trim().is_empty() {
        // KEYS (step 1244): the keys of the desk and Neo DOS.
        steady::keys_here();
    } else if is("keys") || is("tasteri") {
        // KEYS FROM <system> (step 368): the key table for a newcomer.
        kitmore::keys_from(arg);
    } else if is("hwcheck") || is("racunar") {
        // HWCHECK (step 229): This computer, every device with its mark.
        install::hwcheck();
    } else if is("drivers") || is("drajveri") {
        // DRIVERS [SAVE] (step 232): what the devices need; nothing downloaded.
        install::drivers(shell, arg);
        // DRIVERS TRY (step 1270) queues the device's test.
        run_queued(shell, hist, depth);
    } else if is("part") || is("particije") {
        // PART (step 230): the disks as bars of partitions and free space.
        install::part(arg);
    } else if is("clip") || is("ostava") {
        // CLIP [LAST|LATIN|CYRILLIC|<text>] (step 771): the clipboard.
        clip::command(shell, arg);
    } else if is("clash") {
        // CLASH (step 308): the Spectrum's loading stripes and colour clash.
        looks::clash();
        access::caption("Zvuk: učitavanje sa kasete", "Sound: a tape loading");
    } else if is("retro") {
        // RETRO 31|95|ME (step 318).
        looks::retro(arg);
    } else if is("turbo") {
        // TURBO 8|16 (step 377).
        looks::turbo(arg);
    } else if is("bright") || is("svetlo") {
        // BRIGHT DARK ON|OFF (step 1358).
        looks::bright(arg);
    } else if is("nightcat") || is("nocnamacka") {
        // NIGHTCAT PURPLE|ORANGE (step 378).
        looks::nightcat(arg);
    } else if is("gem") {
        // GEM DROP ON|OFF (step 322).
        looks::gem(arg);
    } else if is("glass") || is("staklo") {
        // GLASS SOLID ON|OFF (step 317).
        looks::glass(arg);
    } else if is("gramophone") || is("gramofon") || is("soundbox") || is("hifi") {
        // SOUNDBOX [<folder>] (steps 310, 311; Hi Fi Sound Box since the
        // owner's choice of 30 Dec 2026, GRAMOPHONE stays): the Disc window;
        // GRAMOPHONE SKIN <name> (steps 312, 328, 441) stays with the looks.
        gramwin::gramophone(shell, arg);
    } else if is("resident") || is("stanar") {
        // RESIDENT [name|NEXT] (steps 620 to 624).
        looks::resident(arg);
    } else if is("recipe") || is("recept") {
        // RECIPE SAVE|SHOW|APPLY (step 358): all settings in one file.
        moderns::recipe(shell, arg);
    } else if is("shelf") || is("polica") {
        // SHELF (step 192): files parked while you work.
        let copies = moderns::shelf(shell, arg);
        for k in 0..copies {
            let mut line = [0u8; 160];
            let c = moderns::pending(k);
            line[..c.len()].copy_from_slice(c.as_bytes());
            let c = core::str::from_utf8(&line[..c.len()]).unwrap_or("");
            println!("> {}", c);
            command(shell, hist, c, depth + 1);
        }
    } else if is("gpx") {
        // GPX <file> (step 211): a track's distance, climb and time.
        moderns::gpx(shell, arg);
    } else if is("news") || is("vesti") {
        // NEWS [file] (step 284): the titles of a saved feed.
        moderns::news(shell, arg);
    } else if is("speak") || is("govori") {
        // SPEAK <text> (step 275): a small robot voice.
        moderns::speak(arg);
    } else if is("address") || is("adresa") {
        // ADDRESS <port> <command> (step 239): the scripting bridge.
        bridges::address(arg, depth);
        run_queued(shell, hist, depth);
    } else if is("macro") || is("makro") {
        // MACRO RECORD|STOP|PLAY|BASIC|LIST (steps 240 and 983).
        bridges::macros(shell, arg);
        run_queued(shell, hist, depth);
    } else if is("ttp") {
        // TTP <command> (step 345): asks for the parameters.
        bridges::ttp(arg);
        run_queued(shell, hist, depth);
    } else if is("plumb") || is("posalji") {
        // PLUMB <text> | RULES | ADD (steps 165 and 166).
        bridges::plumb(shell, arg);
        run_queued(shell, hist, depth);
    } else if is("favs") || is("fav") || is("omiljeni") {
        // FAVS ADD|REMOVE|LIST|RUN (step 994).
        bridges::favs(arg);
        run_queued(shell, hist, depth);
    } else if is("picto") || is("piktogram") {
        // PICTO LIST|<name> (step 997).
        bridges::picto(arg);
    } else if is("starter") || is("pocetak") {
        // STARTER (step 244): the first-start questions.
        bridges::starter();
        run_queued(shell, hist, depth);
    } else if is("table") || is("tablica") {
        // TABLE <file.csv> [WHERE] [SORT] [COLS] (step 256).
        bridges::table(shell, arg);
    } else if is("outbox") || is("odlazna") {
        // OUTBOX ADD|LIST|UNDO|SEND (step 198).
        bridges::outbox(shell, arg);
    } else if is("template") || is("sablon") {
        // TEMPLATE LIST|USE (step 199).
        bridges::template(shell, arg);
    } else if is("meetpoint") || is("zborno") {
        // MEETPOINT SET|LIST|<name> (step 214).
        bridges::meetpoint(shell, arg);
    } else if is("focus") || is("fokus") {
        // FOCUS (step 1185): notifications wait.
        modes::focus(arg);
    } else if is("gamemode") || is("igra") {
        // GAMEMODE (step 1187).
        modes::gamemode(arg);
    } else if is("soundprofile") || is("zvukprofil") {
        // SOUNDPROFILE (step 1301): Normal, Silent… until a time.
        modes::soundprofile(arg);
    } else if is("session") || is("sesija") {
        // SESSION [BACK|FORGET] (step 1418): back where you were.
        session::command(shell, arg);
        run_queued(shell, hist, depth);
    } else if is("do") || is("uradi") {
        // DO <words> (step 1416): the program for what you want to do.
        fluid::command(arg);
        run_queued(shell, hist, depth);
    } else if is("questions") || is("pitanja") {
        // QUESTIONS (step 1417): confirmations kept or replaced by undo.
        fluid::questions();
    } else if is("instead") || is("umesto") {
        // INSTEAD (step 1195): the Neo program for a Windows one.
        modes::instead(arg);
    } else if is("restorepoint") || is("tackapovratka") {
        // RESTOREPOINT [BACK] (step 1194).
        modes::restorepoint(shell, arg);
    } else if (is("about") || is("oprogramu")) && ui::about(arg) {
        // ABOUT <program> (K37, step 618).
    } else if is("about") || is("oprogramu") {
        println!(
            "{}",
            tr(
                "OPROGRAMU <program>; HELP PROGRAMS pokazuje koji postoje.",
                "ABOUT <program>; HELP PROGRAMS lists them."
            )
        );
    } else if is("openlibrary") || is("otvoribiblioteku") {
        // OPENLIBRARY <name> [<version>] (step 1328).
        libstat::openlibrary(arg);
    } else if is("classes") || is("klase") {
        // CLASSES (step 1327): the public classes of neo-ui.library.
        ui::classes(arg);
    } else if is("ui") {
        // UI NEW|SET|GET|NOTIFY|SHOW (step 1327): Neo BOOPSI from Neo DOS.
        ui::command(arg);
    } else if is("keymap") || is("tastatura") {
        // KEYMAP FROM WINDOWS (step 1354): the keyboards Windows had.
        comeover::keymap(shell, arg);
    } else if is("comeover") || is("prelazak") {
        // COMEOVER WINDOWS (step 1353): Documents, Pictures... from Windows.
        comeover::comeover(shell, arg);
    } else if is("bookmarks") || is("obelezivaci") {
        // BOOKMARKS IMPORT|LIST|FIND|WHERE (steps 1114, 1115).
        modes::bookmarks(shell, arg);
    } else if is("vault") || is("trezor") {
        // VAULT LOCK|OPEN|STATUS (step 257): a folder under ChaCha20.
        modes::vault(shell, arg);
    } else if is("video") && first_word_is(arg, &["titles", "title", "naslovi", "naslov"]) {
        // VIDEO TITLES, VIDEO TITLE <kind> <text> (step 1096).
        simpler::titles(shell, arg.trim().split_once(' ').map_or("", |(_, r)| r));
    } else if is("video") {
        // VIDEO INFO|ENGINE|PRESETS (steps 286, 287, 289).
        modes::video(shell, arg);
    } else if (is("convert") || is("pretvori")) && arg.trim_start().starts_with(|c: char| c.is_ascii_digit()) {
        // CONVERT 5 inches TO cm, CONVERT 10 EUR TO RSD (step 1423).
        if !sums::convert(arg) {
            println!("CONVERT <{}> <unit> TO <unit>", tr("broj", "number").as_str());
        }
    } else if is("convert") || is("pretvori") {
        // CONVERT <file> TO <kind> (step 290).
        modes::convert(shell, arg);
    } else if is("amiga") {
        // AMIGA ROMS (step 220): the Kickstart finder.
        modes::amiga(shell, arg);
    } else if is("pathbar") || is("putanja") {
        // PATHBAR <path> (step 216): the breadcrumb.
        modes::pathbar(shell, arg);
    } else if is("anywhere") || is("svuda") {
        // ANYWHERE PACK|INFO|RUN (step 976): .neoapp packages.
        if let Some(line) = steady::anywhere(shell, arg) {
            println!("> {}", line);
            return command(shell, hist, line.as_str(), depth + 1);
        }
    } else if is("expert") || is("strucno") || is("stručno") {
        // EXPERT ON|OFF (steps 1230, 1217).
        steady::expert(arg);
    } else if is("fixit") || is("popravi") {
        // FIXIT (step 1212): fix my computer.
        steady::fixit(shell);
        run_queued(shell, hist, depth);
    } else if is("memguard") || is("cuvarmemorije") || is("čuvarmemorije") {
        // MEMGUARD (step 1302).
        steady::memguard(arg);
    } else if is("hits") || is("pogoci") {
        // HITS [CLEAR] (step 1177).
        steady::hits(shell, arg);
    } else if is("lawbreaker") || is("prekrsilac") || is("prekršilac") {
        // LAWBREAKER (step 1175): the known hit.
        let line = steady::lawbreaker();
        println!("> {}", line);
        command(shell, hist, line.as_str(), depth + 1);
        run_queued(shell, hist, depth);
    } else if is("privacy") || is("privatnost") {
        // PRIVACY ON|OFF (step 1314).
        steady::privacy(arg);
    } else if is("enforcer") || ((is("cuvar") || is("čuvar")) && !saver_word(arg)) {
        // ENFORCER ON|OFF and its options (step 1173).
        keeper::enforcer(arg);
    } else if is("bedem") || is("mungwall") {
        // BEDEM (step 1174): the kernel heap's walls this start.
        keeper::bedem();
    } else if is("play") || is("pusti") {
        // PLAY <folder> (step 1239): every WAV in it, the place kept.
        keeper::play_folder(shell, arg);
    } else if is("autosave") || is("samocuvaj") || is("samočuvaj") {
        // AUTOSAVE ON|OFF [program], EVERY <s> (step 1304).
        if let Some(line) = keeper::autosave(arg) {
            command(shell, hist, line.as_str(), depth + 1);
        }
    } else if is("progdata") || is("fioke") {
        // PROGDATA [<program> | EXPORT | REMOVE] (step 1303).
        progdata::command(shell, arg);
    } else if is("localecheck") || is("proverijezika") {
        // LOCALECHECK [sr|en] (step 1319).
        keeper::localecheck(shell, arg);
    } else if is("downloads") || is("preuzimanja") {
        // DOWNLOADS [DO] (step 1238).
        keeper::downloads(shell, arg);
    } else if is("layout") || is("raspored") {
        // LAYOUT CLASSIC|WINDOWS (step 1357).
        simpler::layout(arg);
    } else if is("timer") || is("tajmer") {
        // TIMER <minutes>|OFF (step 996): the desk keeps the time.
        simpler::timer(arg);
    } else if is("stopwatch") || is("stoperica") || is("štoperica") {
        // STOPWATCH START|LAP|STOP (step 996).
        simpler::stopwatch(arg);
    } else if is("cal") {
        // CAL [yyyy|yyyy-mm], CAL SLAVA (step 1348): the small month.
        calendar::cal(arg);
    } else if is("simple") || is("jednostavno") {
        // SIMPLE ON|OFF|<program> ON|OFF (step 1118).
        simpler::simple(arg);
    } else if is("easier") || is("readable") || is("lakse") || is("lakše") {
        // EASIER 1..5 (step 1224): text size and contrast in one slider.
        everyday::easier(arg);
    } else if (is("quiet") || is("tisina") || is("tišina")) && first_word_is(arg, &["toggle", "promeni"]) {
        // The Quick panel's Quiet switch (step 1225).
        keeper::quiet_toggle();
    } else if is("quiet") || is("tisina") || is("tišina") {
        // QUIET ON|OFF (step 1225): sounds, motion, notifications.
        everyday::quiet(arg);
    } else if is("lights") || is("svetla") {
        // LIGHTS (step 1424): the status strip's colour and why.
        lights::command(shell, arg);
    } else if is("today") || is("danas") {
        // TODAY (step 1425): the day's tasks, their files and recent work.
        if let Some(lines) = today::command(shell, arg) {
            for line in lines.as_str().lines() {
                println!("> {}", line);
                command(shell, hist, line, depth + 1);
            }
        }
    } else if is("osk") || is("ekrantastatura") {
        // Step 1508.
        access::osk(arg);
    } else if is("hands") || is("ruke") {
        // HANDS (steps 1505 and 1506): keys and the mouse for every hand.
        hands::window();
    } else if is("mouse") || is("mis") || is("miš") {
        hands::mouse(arg);
    } else if is("keyrepeat") || is("ponavljanje") {
        hands::repeat(arg);
    } else if is("tune") || is("ugodi") || is("podesi") {
        // TUNE (steps 1477 to 1481): the fastest ways on this PC.
        tune::command(arg);
    } else if is("colour") || is("color") || is("boja") {
        // COLOUR [#rrggbb|LAST] (step 619, K39): the one colour picker.
        colours::command(arg);
    } else if is("assist") || is("pomozi") {
        // ASSIST [<file>] (step 1428): help with a text, without a model.
        assist::command(shell, arg);
    } else if is("continue") || is("nastavi") {
        // CONTINUE [n] (step 1233): the recent work.
        if let Some(line) = everyday::continue_work(shell, arg) {
            println!("> {}", line);
            return command(shell, hist, line.as_str(), depth + 1);
        }
    } else if is("sendto") || is("posaljiu") || is("pošaljiu") {
        // SENDTO <file> <where> (step 1234): one Send to.
        if let Some(line) = everyday::sendto(shell, arg) {
            println!("> {}", line);
            return command(shell, hist, line.as_str(), depth + 1);
        }
    } else if is("actions") || is("radnje") {
        // ACTIONS <pattern> [n] (step 1235): quick actions on files.
        if everyday::actions(shell, arg) > 0 {
            run_queued(shell, hist, depth);
        }
    } else if is("photos") || is("slike") {
        // PHOTOS IMPORT (step 1240): new photos in one go.
        everyday::photos(shell, arg);
    } else if is("subtitles") || is("titlovi") {
        // SUBTITLES <video> (step 1241).
        everyday::subtitles(shell, arg);
    } else if is("attr") || is("osobine") {
        // ATTR <file> key=value (step 1059).
        everyday::attr(shell, arg);
    } else if is("query") || is("upit") {
        // QUERY key=value (step 1059).
        everyday::query(shell, arg);
    } else if is("openwith") || is("otvorisa") {
        // OPENWITH .ext <command> (step 1061).
        everyday::openwith(arg);
    } else if (is("open") || is("otvori")) && !arg.trim().is_empty() {
        // OPEN <file> (step 1061): its type's program.
        if let Some(line) = everyday::open_file(shell, arg) {
            println!("> {}", line);
            return command(shell, hist, line.as_str(), depth + 1);
        }
    } else if is("onejob") || is("jedanposao") {
        // ONEJOB ON|OFF (step 995).
        modes::onejob(arg);
    } else if is("tracker") || is("treker") {
        // TRACKER (step 254): Gramophone's Production mode as a tracker.
        talas::tracker(shell, arg);
    } else if is("lang") || is("jezik") {
        // LANG KEYWORDS EN|SR|CIR (step 815).
        let (w, rest) = arg.split_once(' ').unwrap_or((arg, ""));
        if w.eq_ignore_ascii_case("keywords") || w.eq_ignore_ascii_case("reci") {
            basic::lang_keywords(rest);
        } else {
            println!("LANG KEYWORDS EN|SR|CIR   (SETENV SAVE lang sr|en|cyr|both)");
        }
    } else if (is("quill") || is("pero")) && first_word_is(arg, &["map", "mapa"]) {
        // QUILL MAP <file> "<place>" (step 213).
        bridges::quill_map(shell, arg.trim_start().split_once(' ').map_or("", |x| x.1));
    } else if is("streets") || is("ulice") {
        // STREETS <text|file> (SR ULICE) (step 212): addresses with map links.
        moderns::address(shell, arg);
    } else if is("modcheck") || is("proverimodul") {
        // MODCHECK <file> (step 270): a module's header and sum.
        moderns::modcheck(shell, arg);
    } else if is("slogan") {
        // SLOGAN [ALL] (step 576): the slogan of the day.
        eggs::slogan(arg);
    } else if is("saver") || is("cuvar") || is("čuvar") {
        // SAVER (step 283): screen savers for every look.
        looks::saver(arg);
    } else if is("glyph") {
        // GLYPH ON|OFF (step 574): the light strip on the Bar.
        looks::glyph(arg);
    } else if is("trust") || is("poverenje") {
        // TRUST ON|OFF (step 359): trust colours on the title bars.
        looks::trust(arg);
    } else if is("concert") || is("koncert") {
        // CONCERT ON|OFF (step 313): the Gramophone's light show.
        looks::concert(arg);
    } else if is("paper") || is("papir") {
        // PAPER [ON|OFF] (step 577b): the Paper look.
        looks::paper(arg);
    } else if is("clicks") || is("klikovi") {
        // CLICKS ON|OFF (step 1473): the clicks you feel.
        soundfont::clicks(arg);
    } else if is("soundfont") || is("zvucnifont") {
        // SOUNDFONT (steps 1466 to 1469): a sound font for every look.
        soundfont::command(shell, arg);
    } else if is("soundset") || is("zvuci") {
        // SOUNDSET [AUTO|OFF|set|PLAY moment] (step 609).
        soundset::command(arg);
    } else if is("anim") || is("animacija") {
        // ANIM [ON|OFF|scene] (steps 600 to 608).
        looks::anim(arg);
    } else if is("era") || is("doba") {
        // ERA [year] (step 440): the time machine of looks.
        looks::era(arg);
    } else if is("ice") {
        // ICE STIPPLE ON|OFF (step 267, Q3).
        looks::ice(arg);
    } else if is("pointer") || is("pokazivac") || is("pokazivač") {
        // POINTER [THEME ON|OFF|SHOW|EDIT|SET|SAVE|RESET] (steps 370, 371).
        pointer::command(arg);
    } else if is("manual") || is("prirucnik") || is("priručnik") {
        // MANUAL <program> (step 735): the program's chapter; Quill first.
        manual_or_learn(shell, arg, false);
    } else if is("lessons") || is("lekcije") {
        // LESSONS (step 1434): the lessons in a window; P starts the program.
        if let Some(line) = tutwin::open() {
            println!("> {}", line);
            return command(shell, hist, line.as_str(), depth + 1);
        }
    } else if is("learn") || is("uci") || is("uči") {
        // LEARN <program> (step 737): a lesson in the real program; with
        // WINDOW (SR PROZOR) a card beside it (step 1434).
        let (prog, rest) = arg.trim().split_once(' ').unwrap_or((arg.trim(), ""));
        if first_word_is(prog, &["card", "kartica"]) {
            lessoncard::command(rest.trim());
        } else if first_word_is(rest, &["window", "prozor"]) {
            if let Some(line) = tutwin::find(prog).and_then(tutwin::with_card) {
                println!("> {}", line);
                return command(shell, hist, line.as_str(), depth + 1);
            }
        } else {
            manual_or_learn(shell, arg, true);
        }
    } else if is("quill") || is("pero") {
        // QUILL (SR PERO, steps 194, 195, 197): modes, Markdown, export.
        quill::command(shell, arg);
    } else if is("calendar") || is("kalendar") || is("cal") {
        calendar::command(arg);
    } else if is("offline") || is("bezmreze") || is("bezmreže") {
        offline::command(arg);
    } else if (is("speed") || is("brzina")) && first_word_is(arg, &["answer", "odziv"]) {
        // SPEED ANSWER (step 1415): the 100 ms rule, measured.
        gestures::answer(arg);
    } else if is("gestures") || is("gestovi") {
        // GESTURES (step 1413): one table of actions for every input.
        gestures::command(arg);
    } else if (is("speed") || is("brzina")) && first_word_is(arg, &["history", "istorija"]) {
        // SPEED HISTORY (step 1205): the starts on this computer.
        usable::speed_history(shell);
    } else if is("speed") || is("brzina") {
        // Step 919: the start against the speed budget.
        usable::speed(shell, arg);
    } else if is("undo") || is("ponisti") || is("poništi") {
        // Step 920: the system undo list (Win+U).
        usable::undo(shell, hist, arg);
    } else if is("redo") || is("ponovi") {
        usable::redo(shell, hist);
    } else if is("whatnow") || is("stasad") || is("štasad") {
        // Step 923: "What now?" after an error.
        usable::whatnow(shell, hist, arg);
    } else if is("quick") || is("brzo") {
        // Step 991: the Quick panel (Win+A).
        puma::quick(arg);
    } else if is("desk") || is("radnapovrsina") || is("sto") {
        // Step 993: three pages of the desk.
        puma::desk(arg);
    } else if is("deskpage") || is("strana") {
        puma::deskpage(arg);
    } else if is("clock") || is("sat") {
        // Step 996: the Clock tile's dial or flip counter.
        puma::clock(arg);
    } else if is("meter") || is("merac") || is("merač") {
        puma::meter(arg);
    } else if is("spell") || is("pravopis") {
        spell::command(shell, arg);
    } else if is("synonym") || is("sinonim") {
        // Step 1664.
        quillphrase::command(shell, arg);
    } else if is("sheet") || is("tablica") {
        sheet::command(shell, arg);
    } else if is("energy") || is("energija") {
        energy::command(arg);
    } else if is("holidays") || is("praznici") {
        let mut a = Txt::new();
        a.push("holidays ");
        a.push(arg);
        calendar::command(a.as_str());
    } else if is("logoff") || is("odjava") || is("odjavi") {
        logoff();
    } else if is("lock") || is("zakljucaj") {
        // LOCK [PIN <pin>|PIN OFF|STATE] (step 768): the lock screen.
        lockscreen::command(arg);
    } else if is("renewal") || is("obnova") {
        // RENEWAL [DO|BACK|DETAILS] (step 279): what an update brings, one button.
        install::renewal(arg);
    } else if is("install") || is("instaliraj") {
        // INSTALL PLAN [BESIDE|WHOLE <disk>] (step 231): a dry run.
        install::install(shell, arg);
    } else if is("dualboot") {
        // DUALBOOT [SCRIPT] (step 673): Windows and Linux beside Neo.
        install::dualboot(shell, arg);
    } else if is("access") || is("pristup") {
        // ACCESS (steps 150 to 154): accessibility in one place.
        access::access(arg);
    } else if is("scale") || is("velicina") {
        // SCALE 100|125|150|175|200 (step 1396): the size of the desk.
        access::scale(arg);
    } else if is("drawer") || is("fioka") {
        // DRAWER <volume:> (step 226): the files as icons, made from the files.
        if let Some(line) = drawer::drawer(shell, arg) {
            // DRAWER <volume:> GO (round 72): the icon opened there.
            println!("> {}", line);
            return command(shell, hist, line.as_str(), depth + 1);
        }
    } else if is("note") || is("zabelezi") {
        // NOTE <text> | LIST | TASK | DONE | DEL | FIND (step 821):
        // DreamCatcher's Inbox, Win+D anywhere.
        dreamnotes::command(arg);
    } else if (is("level") || is("nivo")) && first_word_is(arg, &["user", "korisnik"]) {
        // LEVEL USER BEGINNER|INTERMEDIATE|ADVANCED (step 1070, GEOS G5).
        let rest = arg.trim().split_once(char::is_whitespace).map_or("", |(_, r)| r);
        if let Some(c) = geos::user_level(rest) {
            return command(shell, hist, c, depth + 1);
        }
    } else if is("merge") || is("spoji") {
        // MERGE <template> WITH <table.csv>, MERGE LABELS (step 1068, GEOS G3).
        geos::merge(shell, arg);
    } else if is("accessory") || is("pomocni") || is("pomoćni") {
        // ACCESSORY [<name>] (step 1067, GEOS G2): the desk accessories.
        if let Some(c) = geos::accessory(arg) {
            return command(shell, hist, c, depth + 1);
        }
    } else if (is("clips") || is("isecci") || is("isečci")) && first_word_is(arg, &["album", "albumi"]) {
        // CLIPS ALBUM ... (step 1066, GEOS G1): scrap albums.
        let rest = arg.trim().split_once(char::is_whitespace).map_or("", |(_, r)| r);
        geos::album(shell, rest);
    } else if is("level") || is("nivo") {
        // LEVEL [CHECK | APPLY | SET] (steps 401, 403, 404, 408).
        level::command(arg);
    } else if is("zen") {
        // ZEN [TIP] (step 390): the ten lines of Neo Zen.
        eggs::zen(arg);
    } else if is("clean") || is("cisti") || is("čisti") {
        // CLEAN [DO] (step 255): the Caretaker's Cleaning, list first.
        sysmore::clean(arg);
    } else if let Some(approved) = eggs::egg(cmd, arg) {
        // The eggs of steps 417 and 585; SAMOUPRAVA runs what it approved.
        if let Some(c) = approved {
            return command(shell, hist, c, depth + 1);
        }
    } else if is("rescue") || is("spas") {
        // RESCUE GPT CHECK|SAVE|REPAIR|RESTORE (step 364): the GPT rescue.
        rescue::command(arg);
    } else if is("print") || is("stampaj") {
        // PRINT <file>|TEST TO <file.pcl> (steps 709, 710): PJL and PCL.
        printing::print(shell, arg);
    } else if is("clips") || is("isecci") || is("isečci") {
        // CLIPS [n | PIN | UNPIN | CLEAR] (step 218): the clipboard's history.
        clip::clips(arg);
    } else if is("bluetooth") || is("plavizub") {
        // BLUETOOTH [LIST | SCAN | PAIR | SEND …] (steps 627, 628).
        bluetooth::command(shell, arg);
        run_queued(shell, hist, depth);
    } else if is("wifi") || is("wi-fi") {
        // WIFI [LIST | AIRPLANE ON|OFF] (step 626): the Wi-Fi box in words.
        wifi::command(arg);
    } else if is("chart") || is("grafikon") {
        // CHART <table.csv> PIE TO <file.svg> (step 1689): a table as a picture.
        quillchart::command(shell, arg);
    } else if is("fonts") || is("fontovi") {
        // FONTS <file.ttf> (step 631): a font's names and Serbian letters.
        fonts::command(shell, arg);
    } else if is("scan") || is("skeniraj") {
        // SCAN CAPS|JOB (step 752): eSCL, scanning with no driver.
        printing::scan(shell, arg);
    } else if is("treasury") || is("riznica") {
        // TREASURY [ADD | REMOVE | PACK] (step 879): the Treasury as a shelf.
        treasury::command(shell, arg);
    } else if is("know") || is("znanje") {
        // KNOW <file.zim> [FIND | READ] (step 748): the Knowledge Library.
        know::command(shell, arg);
    } else if (is("camera") || is("kamera")) && steady::privacy_blocks(cmd) {
        // PRIVACY ON (step 1314): no camera.
    } else if is("camera") || is("kamera") {
        // CAMERA [LIST | ALLOW | DENY | OFF] (steps 738, 741): webcams and
        // which programs may use them.
        camera::command(arg);
    } else if is("printstatus") || is("stanjestampaca") {
        // PRINTSTATUS [<file>] (step 711): toner, paper, jams.
        printing::printstatus(shell, arg);
    } else if is("printers") || is("stampaci") {
        // PRINTERS [ID "..."] (step 708): USB printers and the LaserJet table.
        printing::printers(arg);
    } else if is("bugreport") || is("prijavi") {
        // BUGREPORT [what happened] (step 813): a log for a bug report,
        // written, never sent.
        bugreport::command(arg);
    } else if is("commands") {
        // KOMANDE (step 814): the bilingual table.
        srdos::list();
    } else if is("jpeg") {
        // JPEG <file> [TO <file.qoi>] (step 739): a photo read and turned
        // into QOI by neo-jpeg.library.
        jpeg::command(shell, arg);
    } else if is("datatype") || is("vrsta") {
        drawer::datatype(shell, arg);
    } else if is("iconify") || is("ikona") {
        // ICONIFY [BACK] (step 228): the newest program window becomes an
        // icon on the desk; BACK brings every icon back.
        let back = arg.trim().eq_ignore_ascii_case("back") || arg.trim().eq_ignore_ascii_case("nazad");
        if neo_rt::tell_desk(neo_rt::ICONIFY, back as u64, 0) {
            println!(
                "{}",
                if back {
                    tr("Ikone su opet prozori.", "The icons are windows again.")
                } else {
                    tr(
                        "Najnoviji prozor je ikona na radnom stolu; dupli klik ga vraća (ICONIFY BACK sve).",
                        "The newest window is an icon on the desk; a double click brings it back (ICONIFY BACK all).",
                    )
                }
            );
        } else {
            println!("{}", tr("Nema radnog stola.", "There is no desk."));
        }
    } else if is("caretaker") || is("domar") {
        // CARETAKER (step 207): the tasks on the desk; TASKS here.
        let tab = if arg.trim().eq_ignore_ascii_case("temp") { 2 } else { 1 };
        if neo_rt::tell_desk(neo_rt::CARETAKER, tab, 0) {
            println!(
                "{}",
                tr(
                    "Domar je na radnom stolu: zadaci i temperatura. Ovde: TASKS, SENSORS.",
                    "The Caretaker is on the desk: tasks and temperature. Here: TASKS, SENSORS."
                )
            );
        } else {
            hardware(neo_rt::HW_TASKS, "TASKS");
        }
    } else if is("break") {
        task_act("break", arg);
    } else if is("pause") {
        if task_act("pause", arg) {
            morphos::frost(arg.trim().parse().unwrap_or(0), true);
        }
    } else if is("resume") {
        if task_act("resume", arg) {
            morphos::frost(arg.trim().parse().unwrap_or(0), false);
        }
    } else if (is("tasks") || is("procs") || is("ps"))
        && (arg.eq_ignore_ascii_case("groups") || arg.eq_ignore_ascii_case("grupe"))
    {
        // TASKS GROUPS (step 273): System, Yours, Background.
        sysmore::tasks_groups();
    } else if is("tasks") || is("procs") || is("processes") || is("status") || is("ps") {
        hardware(neo_rt::HW_TASKS, "TASKS");
    } else if (is("version") || is("ver")) && libstat::version(arg) {
        // VERSION <library> (step 1328).
    } else if is("whatsnew") || is("novo") {
        // Step 765: what this release brings, and whether it is a Generalka.
        whatsnew::command();
    } else if is("version") || is("ver") {
        ver(arg);
    } else if is("guru") || is("reaper") {
        guru(shell, arg);
    } else if is("help") && first_word_is(arg, &["short", "kratko"]) {
        // HELP SHORT (step 1230): twelve commands to start with.
        steady::help_short();
    } else if is("help") && first_word_is(arg, &["full", "sve"]) {
        help();
    } else if is("help") && !arg.trim().is_empty() {
        // HELP <program> (step 733): the program's short help, as F1.
        if progdocs::help(arg) {
            return None;
        }
        // HELP <topic> (step 366): one topic's four ways in.
        match kitmore::help_topic(arg) {
            Some(c) if !c.is_empty() => return command(shell, hist, c, depth + 1),
            Some(_) => {}
            None => help(),
        }
    } else if is("help") {
        // Step 259 (B18): right after a BASIC error, HELP explains it.
        // With SIMPLE on (step 1118) plain HELP is the short list.
        if !basic::help_after_error() {
            if simpler::simple_on() {
                steady::help_short();
            } else {
                help();
            }
        }
    } else if is("endcli") || is("exit") {
        // Step 770: DH0:s/on-shutdown, if there is one.
        events::fire(shell, hist, "shutdown");
        println!("{}", tr("Doviđenja.", "Bye."));
        return Some(0);
    } else if cmd.ends_with(':') {
        shell.cd(cmd);
    } else if arg.is_empty() && cmd.ends_with('/') && cmd.contains(':') {
        // `TEMP:` or `T:` alone (now `RAM:t/`), as on the Amiga: go there
        // and show what is in it (the owner's report, 3.12.2026).
        let (vol, _) = cmd.split_once(':').unwrap_or((cmd, ""));
        shell.cd(vol);
        shell.dir(cmd);
    } else if is("assign") {
        if !scripts::assign(shell, arg) {
            assign();
            scripts::list();
        }
    } else if is("startup") {
        // STARTUP LIST|OFF|ON <n>|ADD|REMOVE (step 235), else the order.
        if !sysmore::startup_edit(shell, arg) {
            startup(arg);
        }
    } else if is("temphours") {
        temphours(arg);
    } else if is("fx") && first_word_is(arg, &["test"]) {
        // FX TEST (step 1261).
        fx_test();
    } else if is("effects") || is("efekti") {
        effects(arg);
    } else if is("state") || is("stanje") {
        state::command(arg);
    } else if is("windows") || is("prozori") {
        // WINDOWS ALL (step 1421): the same as WINDOW ALL and Win+Tab.
        menus::window(arg);
    } else if is("window") || is("prozor") {
        // WINDOW SNAP <place>, WINDOW LAYOUT <kind> (step 1420).
        menus::window(arg);
    } else if is("menus") || is("meniji") {
        // MENUS LEARN ON|OFF, MENUS RESET (step 1414).
        menus::learn(arg);
    } else if is("menu") || is("meni") {
        // Steps 1375 to 1377: the menus' groups and settings.
        menus::command(arg);
    } else if is("trophy") || is("odlicja") || is("odličja") {
        // Step 1379: Neo awards.
        trophy::command(shell, arg);
    } else if is("arena22") {
        // Step 1378: Arena 22: Day One.
        arena22::command(shell, arg);
    } else if is("night") || is("nocno") {
        // Round 44 (E30): the night light.
        eyefx::night(arg);
    } else if is("zoom") || is("lupa") {
        // Round 44 (E29): the zoom lens beside the pointer.
        eyefx::zoom(arg);
    } else if is("crt") {
        // Round 44 (E33): Neo DOS as a Galaksija screen.
        eyefx::crt(arg);
    } else if is("production") || is("produkcija") {
        // PRODUCTION [<file>|NEW|DEMO|SET|EXPORT|IMPORT] (steps 885, 886, 888).
        production::command(shell, arg);
    } else if is("snaps") || is("snimke") || is("snimci") {
        // SNAPS [PHOTO|FILM|STOPMOTION|LAPSE|NOTEBOOK|TAKE|SCAN|LIST]
        // (steps 740 and 742).
        snaps::command(shell, arg);
    } else if is("catch") || is("catcher") || is("uhvati") {
        // CATCH [LIST|FROM|TEST|TO|QUALITY|GAIN|WAIT] (step 889).
        catcher::command(shell, arg);
    } else if is("radio") {
        // RADIO [LIST|FIND|GENRE|PLAY|ADD] (step 1346).
        radio::command(shell, arg);
    } else if is("ambient") || is("ambijent") {
        // AMBIENT [<bed>|LOOK|OFF|VOLUME|STATE] (step 1471).
        ambient::command(arg);
    } else if is("gamesound") || is("zvukigre") {
        // Step 797: the sound of Neo games, placed where it happens.
        gamesound::command(arg);
    } else if is("prefs") || is("podesavanja") || is("podešavanja") {
        // Step 1217: with EXPERT ON, PREFS shows the advanced rows too.
        if arg.trim().is_empty() && steady::expert_on() {
            prefs::command("advanced");
        } else {
            prefs::command(arg);
        }
    } else if is("tester") {
        tester::command(arg);
    } else if is("restart") || is("reboot") {
        // As the Neo menu's Restart: Neo DOS ends and the PC starts again.
        // A plain RESTART is warm on x86_64 (Neo jumps back into itself, no
        // BIOS, so RAD: stays); RESTART FULL goes through the
        // firmware, as a cold restart (docs/RAD.md, warm restart).
        // RESTART BIOS (or SETUP) opens the firmware's own settings (the
        // owner's S-188 test: "restart to BIOS" must end in the BIOS).
        let setup = ["bios", "setup", "uefi"].iter().any(|w| arg.trim().eq_ignore_ascii_case(w));
        if setup {
            install::ask_bios_setup();
        }
        let full = setup || ["full", "puni", "pun"].iter().any(|w| arg.trim().eq_ignore_ascii_case(w));
        let asked = if full { neo_rt::restart_full(KEYBOARD) } else { neo_rt::restart(KEYBOARD) };
        if asked.is_ok() {
            // The state is saved first (step 697), when Neo DOS ends.
            state::ASKED.store(true, core::sync::atomic::Ordering::Relaxed);
            if full {
                println!(
                    "{}",
                    tr(
                        "Neo DOS se zatvara; računar se pokreće ponovo kroz BIOS (RAD: se može izgubiti).",
                        "Neo DOS ends; the PC starts again through the BIOS (RAD: may be lost)."
                    )
                );
            } else {
                println!(
                    "{}",
                    tr("Neo DOS se zatvara; računar se pokreće ponovo.", "Neo DOS ends; the PC starts again.")
                );
            }
            return Some(0);
        }
        println!(
            "{}",
            tr("Restart ovde nije dozvoljen; koristi Neo meni.", "Restart is not allowed here; use the Neo menu.")
        );
    } else {
        shell.run(cmd);
    }
    None
}

/// The effects, the Custom extras and their costs (steps 425 to 428,
/// docs/EYE-CANDY.md): the word EFFECTS takes, the bit the desk reads, the
/// names, the effect number and the cost on the budget.
const EXTRAS: [(&str, u64, &str, &str, &str, u32); 5] = [
    ("ripple", 1, "talas na klik", "click ripple", "E28", 6),
    ("copper", 2, "copper naslovne trake", "copper title bars", "E34", 4),
    ("boing", 4, "Boing lopta u miru", "Boing idle", "E35", 5),
    ("dijana", 8, "Dijana reaguje", "Dijana reacts", "E36", 2),
    ("kilim", 16, "pirotski ćilim iza dugmadi", "Pirot kilim behind buttons", "E18", 3),
];
const PROFILES: [(&str, &str, &str); 4] = [
    ("off", "Isključeno", "Off"),
    ("calm", "Mirno", "Calm"),
    ("full", "Puno", "Full"),
    ("custom", "Po meri", "Custom"),
];

/// Reads `ENVARC:effects`: a profile word (off, calm, full, custom; or
/// iskljuceno, mirno, puno, pomeri), extras and `reduced`. Returns the
/// profile with *reduced motion* in bit 8, and the extras.
fn effects_parse(text: &str) -> (u64, u64) {
    let (mut profile, mut extras, mut reduced, mut more) = (1u64, 0u64, false, false);
    for w in text.split(' ').filter(|w| !w.is_empty()) {
        let w = w.trim();
        if let Some(k) = PROFILES.iter().position(|p| p.0.eq_ignore_ascii_case(w)) {
            profile = k as u64;
        } else if ["iskljuceno", "isklj", "nista"].iter().any(|x| x.eq_ignore_ascii_case(w)) {
            profile = 0;
        } else if w.eq_ignore_ascii_case("mirno") {
            profile = 1;
        } else if w.eq_ignore_ascii_case("puno") {
            profile = 2;
        } else if w.eq_ignore_ascii_case("pomeri") || w.eq_ignore_ascii_case("po_meri") {
            profile = 3;
        } else if w.eq_ignore_ascii_case("reduced") || w.eq_ignore_ascii_case("smanjeno") {
            reduced = true;
        } else if ["more", "vise", "više"].iter().any(|x| x.eq_ignore_ascii_case(w)) {
            // Step 922: Animations More (today's Calm); Fewer is the default.
            more = true;
        } else if let Some(e) = EXTRAS.iter().find(|e| e.0.eq_ignore_ascii_case(w)) {
            extras |= e.1;
        }
    }
    (profile | (reduced as u64) << 8 | (more as u64) << 9, extras)
}

/// One line: the profile and the extras on.
fn effects_line(profile: u64, extras: u64) {
    let p = PROFILES[(profile & 3) as usize];
    print!("{}: {}", tr("Efekti", "Effects"), tr(p.1, p.2));
    if profile & 3 == 2 {
        print!(
            " {}",
            tr(
                "(procesor crta dublje senke i zatamnjuje prozore iza; ostalo čeka 3D na kartici)",
                "(the processor draws deeper shadows and dims the windows behind; the rest waits for 3D on the card)"
            )
        );
    }
    for e in EXTRAS.iter().filter(|e| extras & e.1 != 0) {
        print!(" + {}", tr(e.2, e.3));
    }
    if extras != 0 && profile & 3 != 3 {
        print!(" {}", tr("(dodaci rade samo u Po meri)", "(extras work in Custom only)"));
    }
    if profile >> 8 & 1 != 0 {
        print!(", {}", tr("smanjeno kretanje", "reduced motion"));
    }
    // Step 922: quiet elegance, fewer animations by default.
    if profile & 3 == 1 {
        print!(
            ", {}",
            if profile >> 9 & 1 != 0 {
                tr("animacije: više", "animations: more")
            } else {
                tr("animacije: manje (do 150 ms)", "animations: fewer (up to 150 ms)")
            }
        );
    }
    println!();
}

/// The graphics card from the PCI bus, and the class it gets once its
/// driver comes (step 427): a guess by vendor and device, measured later.
pub(crate) fn effects_card() -> (u32, &'static str, u64) {
    let mut buf = [0u8; 256];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_VIDEO, &mut buf).unwrap_or(0);
    let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
    let id = text
        .split(' ')
        .find_map(|w| w.strip_prefix("id="))
        .and_then(|v| {
            let (a, b) = v.split_once(':')?;
            Some(u32::from_str_radix(a, 16).ok()? << 16 | u32::from_str_radix(b.trim(), 16).ok()?)
        })
        .unwrap_or(0);
    let (name, class) = match (id >> 16, id & 0xFFFF) {
        (0, _) => ("no graphics card on the PCI bus", 0),
        (0x8086, 0xE20B) => ("Intel Arc B580", 3),
        (0x8086, 0xE20C) => ("Intel Arc B570", 3),
        (0x8086, 0x56A0..=0x56A6) => ("Intel Arc A-series", 3),
        (0x8086, _) => ("Intel graphics", 1),
        (0x10DE, _) => ("NVIDIA GeForce", 2),
        (0x1002, _) => ("AMD Radeon", 2),
        (0x1234, 0x1111) => ("QEMU standard VGA", 0),
        (0x1AF4, _) => ("virtio GPU", 0),
        _ => ("graphics card", 1),
    };
    (id, name, class)
}

/// What Neo RTG aims for on one card (step 634): the newest cards first,
/// Intel Arc B580 in full, then AMD RDNA 3 and 4 and NVIDIA through the
/// open drivers. A table, not a measurement: each line is switched on when
/// that card's driver comes (steps 333 to 336).
struct CardProfile {
    family: &'static str,
    mode: &'static str,
    depth: &'static str,
    hdr: bool,
    class: u8,
    decode: &'static str,
    encode: &'static str,
    rebar: bool,
}

fn card_profile(id: u32) -> Option<CardProfile> {
    let p = |family, mode, depth, hdr, class, decode, encode, rebar| CardProfile {
        family,
        mode,
        depth,
        hdr,
        class,
        decode,
        encode,
        rebar,
    };
    Some(match (id >> 16, id & 0xFFFF) {
        (0x8086, 0xE20B) | (0x8086, 0xE20C) => p(
            "Intel Xe2 (Battlemage)",
            "3840x2160 at 144 Hz (DP 2.1), 1920x1080 up to 360 Hz",
            "10 bits per colour",
            true,
            3,
            "AV1, HEVC 10-bit, VP9, H.264",
            "AV1, HEVC, H.264",
            true,
        ),
        (0x8086, 0x56A0..=0x56A6) => p(
            "Intel Xe-HPG (Alchemist)",
            "3840x2160 at 120 Hz",
            "10 bits per colour",
            true,
            3,
            "AV1, HEVC 10-bit, VP9, H.264",
            "AV1, HEVC, H.264",
            true,
        ),
        (0x1002, 0x7550..=0x755F) | (0x1002, 0x7590..=0x759F) => p(
            "AMD RDNA 4 (Radeon RX 9000)",
            "3840x2160 at 165 Hz",
            "10 bits per colour",
            true,
            3,
            "AV1, HEVC 10-bit, VP9, H.264",
            "AV1, HEVC, H.264",
            true,
        ),
        (0x1002, 0x7440..=0x748F) => p(
            "AMD RDNA 3 (Radeon RX 7000)",
            "3840x2160 at 144 Hz",
            "10 bits per colour",
            true,
            3,
            "AV1, HEVC 10-bit, VP9, H.264",
            "AV1, HEVC, H.264",
            true,
        ),
        (0x10DE, 0x2B80..=0x2DFF) => p(
            "NVIDIA Blackwell (GeForce RTX 50, open kernel modules)",
            "3840x2160 at 165 Hz",
            "10 bits per colour",
            true,
            3,
            "AV1, HEVC 10-bit, VP9, H.264",
            "AV1, HEVC, H.264",
            true,
        ),
        (0x10DE, 0x2680..=0x28FF) => p(
            "NVIDIA Ada (GeForce RTX 40, open kernel modules)",
            "3840x2160 at 144 Hz",
            "10 bits per colour",
            true,
            3,
            "AV1, HEVC 10-bit, VP9, H.264",
            "AV1 (not on every card), HEVC, H.264",
            true,
        ),
        _ => return None,
    })
}

/// GFX CARD (step 634): the card and what Neo RTG aims for on it.
fn gfx_card() {
    let (id, name, _) = effects_card();
    println!("{} {:04x}:{:04x} {}", tr("Kartica:", "Card:"), id >> 16, id & 0xFFFF, name);
    let Some(c) = card_profile(id) else {
        println!(
            "{}",
            tr(
                "Za ovu karticu Neo još nema profil: važi EDID monitora i GFX PROFILE (najnovije kartice: Intel Arc B580, AMD RDNA 3 i 4, NVIDIA RTX 40 i 50).",
                "Neo has no profile for this card yet: the monitor's EDID and GFX PROFILE decide (newest cards: Intel Arc B580, AMD RDNA 3 and 4, NVIDIA RTX 40 and 50)."
            )
        );
        return;
    };
    println!("  {} {}", tr("Porodica:", "Family:"), c.family);
    println!("  {} {}", tr("Najbolji mod:", "Best mode:"), c.mode);
    println!("  {} {}", tr("Dubina boje:", "Colour depth:"), c.depth);
    println!(
        "  HDR: {}",
        if c.hdr {
            tr("da, uz HDR monitor (korak 629)", "yes, with an HDR monitor (step 629)")
        } else {
            tr("ne", "no")
        }
    );
    println!("  {} {}", tr("Klasa efekata:", "Effects class:"), c.class);
    println!("  {} {}", tr("Video dekodiranje:", "Video decode:"), c.decode);
    println!("  {} {}", tr("Video kodiranje:", "Video encode:"), c.encode);
    println!(
        "  Resizable BAR: {}",
        if c.rebar {
            tr("koristi se kad je uključen u BIOS-u", "used when it is on in the BIOS")
        } else {
            tr("ne", "no")
        }
    );
    println!(
        "{}",
        tr(
            "Ovo je cilj za ovu karticu; uključuje se kad stigne njen drajver (koraci 333 do 336). Sada crta procesor.",
            "This is the aim for this card; it is switched on when its driver comes (steps 333 to 336). The processor draws now."
        )
    );
}

/// EFFECTS (steps 425 to 428): the profile, the class, the card and the
/// budget; EFFECTS OFF|CALM|FULL|CUSTOM, ADD|REMOVE <extra>, REDUCED
/// ON|OFF, LIST. Every change is kept in ENVARC:effects.
/// Inspired by: KWin's effects settings (KDE 4.0, 2008), Alt+Shift+F12
/// (KWin), AVAIL (Amiga) for the budget bar.
/// EFFECTS TEST (FX TEST, step 1261): the desk draws itself ten times with
/// each effects profile and says the time per frame; the class-0 desk on
/// the processor, no 3D. Inspired by: Amiga demo-scene raster timing
/// (1980s), the frame time graphs of game benchmarks.
#[inline(never)]
fn fx_test() {
    neo_rt::tell_desk(neo_rt::DESK_MORE, 8, 0);
    println!(
        "{}",
        tr(
            "Sto se crta deset puta sa svakim profilom efekata (Isključeno, Mirno, Puno).",
            "The desk draws itself ten times with each effects profile (Off, Calm, Full)."
        )
    );
    println!(
        "{}",
        tr(
            "Rezultat je obaveštenje na stolu (Neo › Obaveštenja ga čuva): ispod 16 ms po slici je glatko. Kidanje slike meri se kad stigne grafički drajver.",
            "The result is a notification on the desk (Neo › Notifications keeps it): under 16 ms per frame is smooth. Tearing is measured once a graphics driver comes."
        )
    );
}

/// SIMPLE ON|OFF (step 1118) sets the effects profile through here.
pub(crate) fn effects_to(profile: &str) {
    effects(profile);
}

fn effects(arg: &str) {
    let now = var_value(b"effects").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("calm");
    let (mut profile, mut extras) = effects_parse(now);
    let (cmd, rest) = arg.split_once(' ').map_or((arg, ""), |(c, r)| (c, r.trim()));
    let mut changed = true;
    if cmd.eq_ignore_ascii_case("test") || cmd.eq_ignore_ascii_case("proba") {
        fx_test();
        return;
    }
    if cmd.is_empty() {
        changed = false;
        effects_line(profile, extras);
        let (id, card, class) = effects_card();
        if id != 0 {
            println!(
                "{} {:04x}:{:04x} {} ({} {} {})",
                tr("Kartica:", "Card:"),
                id >> 16,
                id & 0xFFFF,
                card,
                tr("klasa", "class"),
                class,
                tr("kad stigne njen drajver", "once its driver comes")
            );
        }
        println!(
            "{}",
            tr(
                "Klasa sada: 0 (crta procesor, nema drajvera kartice): Mirno je vrh.",
                "Class now: 0 (the processor draws, no graphics driver yet): Calm is the top."
            )
        );
        let used: u32 = 20
            + if profile & 3 == 3 { EXTRAS.iter().filter(|e| extras & e.1 != 0).map(|e| e.5).sum::<u32>() } else { 0 };
        let used = if profile & 3 == 0 { 0 } else { used };
        let bar = (used / 5) as usize;
        let mut b = [b'-'; 20];
        for c in b.iter_mut().take(bar.min(20)) {
            *c = b'#';
        }
        println!("{} [{}] {} / 100", tr("Budžet", "Budget"), core::str::from_utf8(&b).unwrap_or(""), used);
        println!(
            "{}",
            tr(
                "EFFECTS OFF|CALM|FULL|CUSTOM, EFFECTS FEWER|MORE (animacije), EFFECTS ADD|REMOVE ripple|copper|boing|dijana|kilim, EFFECTS REDUCED ON|OFF, EFFECTS LIST; Win+E sve isključi i vrati.",
                "EFFECTS OFF|CALM|FULL|CUSTOM, EFFECTS FEWER|MORE (animations), EFFECTS ADD|REMOVE ripple|copper|boing|dijana|kilim, EFFECTS REDUCED ON|OFF, EFFECTS LIST; Win+E all off and back."
            )
        );
    } else if cmd.eq_ignore_ascii_case("list") || cmd.eq_ignore_ascii_case("lista") {
        changed = false;
        let rows: [(&str, &str, &str, &str); 14] = [
            ("E2", "zatvoreni prozor se skupi", "close shrink", "C, 0"),
            ("E3", "klizanje u Traku, ublaženo", "slide into the Bar, eased", "C, 0"),
            ("E10", "snap: prozor do ivice, okvir pokaže gde pada", "snap preview: drag to an edge", "C, 0"),
            ("E27", "protresi miš, prstenovi nađu pokazivač", "shake the mouse, rings find the pointer", "C, 0"),
            ("E28", "talas na klik (ripple)", "click ripple", "+, 0, 6"),
            ("E34", "copper naslovne trake", "copper title bars", "+, 0, 4"),
            ("E35", "Boing lopta posle minuta mira", "Boing idle after a quiet minute", "+, 0, 5"),
            (
                "E36",
                "Dijana reaguje kad zatvoriš poslednji prozor",
                "Dijana reacts to the last window closed",
                "+, 0, 2",
            ),
            (
                "E14",
                "zaobljeni uglovi (Neo Silver, Roots; ICE kvadratni)",
                "rounded corners (Neo Silver, Roots; ICE square)",
                "C, 0",
            ),
            (
                "E18",
                "MUI pozadina iza dugmadi; ćilim u Po meri",
                "MUI background behind buttons; kilim in Custom",
                "C, 0, +3",
            ),
            ("E19", "dugme se vidno utisne", "buttons press in visibly", "C, 0"),
            ("E20", "točkić klizi red po red", "the wheel glides a line at a time", "C, 0"),
            (
                "E23",
                "ekran programa klizi do radne površine i nazad",
                "a program's screen slides to the desk and back",
                "C, 0",
            ),
            (
                "E1+",
                "fade, blur, senke, pregled...: čekaju drajver kartice",
                "fade, blur, shadows, overview...: wait for a graphics driver",
                "1-3",
            ),
        ];
        for (n, sr, en, k) in rows {
            println!("{:<4} {}  [{}]", n, tr(sr, en), k);
        }
        println!(
            "{}",
            tr(
                "C = Mirno, + = samo Po meri, broj = klasa, poslednji broj = cena.",
                "C = Calm, + = Custom only, number = class, last number = cost."
            )
        );
    } else if let Some(k) = PROFILES.iter().position(|p| p.0.eq_ignore_ascii_case(cmd) || p.1.eq_ignore_ascii_case(cmd))
    {
        profile = profile & !0xFF | k as u64;
    } else if ["mirno", "puno", "pomeri", "iskljuceno"].iter().any(|w| w.eq_ignore_ascii_case(cmd)) {
        profile = profile & !0xFF | effects_parse(cmd).0 & 0xFF;
    } else if cmd.eq_ignore_ascii_case("add") || cmd.eq_ignore_ascii_case("dodaj") {
        match EXTRAS.iter().find(|e| e.0.eq_ignore_ascii_case(rest)) {
            Some(e) => {
                extras |= e.1;
                profile = profile & !0xFF | 3;
            }
            None => {
                println!("EFFECTS ADD ripple|copper|boing|dijana|kilim");
                return;
            }
        }
    } else if cmd.eq_ignore_ascii_case("remove") || cmd.eq_ignore_ascii_case("ukloni") {
        match EXTRAS.iter().find(|e| e.0.eq_ignore_ascii_case(rest)) {
            Some(e) => extras &= !e.1,
            None => {
                println!("EFFECTS REMOVE ripple|copper|boing|dijana|kilim");
                return;
            }
        }
    } else if cmd.eq_ignore_ascii_case("reduced") || cmd.eq_ignore_ascii_case("smanjeno") {
        let on = !["off", "no", "ne", "0"].iter().any(|w| w.eq_ignore_ascii_case(rest));
        profile = profile & !(1 << 8) | (on as u64) << 8;
    } else if cmd.eq_ignore_ascii_case("fewer") || cmd.eq_ignore_ascii_case("manje") {
        // Step 922: only motion that says where something went, 150 ms.
        profile &= !(1 << 9);
    } else if ["more", "vise", "više"].iter().any(|w| w.eq_ignore_ascii_case(cmd)) {
        profile |= 1 << 9;
    } else {
        println!("EFFECTS [OFF|CALM|FULL|CUSTOM|FEWER|MORE|LIST|ADD x|REMOVE x|REDUCED ON|OFF]");
        return;
    }
    if !changed {
        return;
    }
    // Kept as words in ENVARC:effects: "custom ripple boing reduced".
    let mut line = [0u8; 80];
    let mut n = 0;
    let mut push = |t: &str| {
        if n > 0 && n < line.len() {
            line[n] = b' ';
            n += 1;
        }
        let k = t.len().min(line.len() - n);
        line[n..n + k].copy_from_slice(&t.as_bytes()[..k]);
        n += k;
    };
    push("save effects");
    push(PROFILES[(profile & 3) as usize].0);
    for e in EXTRAS.iter().filter(|e| extras & e.1 != 0) {
        push(e.0);
    }
    if profile >> 8 & 1 != 0 {
        push("reduced");
    }
    if profile >> 9 & 1 != 0 {
        push("more");
    }
    setenv(core::str::from_utf8(&line[..n]).unwrap_or("effects calm"));
}

neo_rt::version!("neodos 0.7 (30.11.2026)");

/// What ran at start (step 656), for STARTUP: one bit per script.
static START_FLAGS: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);
const START_SYSTEM: u8 = 1;
const START_DH0: u8 = 2;
const START_USER: u8 = 4;
const START_RAD: u8 = 8;
const START_SKIPPED: u8 = 16;

fn set_start(bit: u8) {
    START_FLAGS.fetch_or(bit, core::sync::atomic::Ordering::Relaxed);
    // Step 235: how long the script took, for STARTUP.
    let (now, hz) = ticks();
    let ms = (now.saturating_sub(START_MARK.load(core::sync::atomic::Ordering::Relaxed))) * 1000 / hz.max(1);
    let i = bit.trailing_zeros() as usize;
    if i < 4 {
        START_MS[i].store(ms, core::sync::atomic::Ordering::Relaxed);
    }
}

/// Step 235 (start-line timings): when the script now starting began.
static START_MARK: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static START_MS: [core::sync::atomic::AtomicU64; 4] = [const { core::sync::atomic::AtomicU64::new(0) }; 4];

fn mark_start() {
    START_MARK.store(ticks().0, core::sync::atomic::Ordering::Relaxed);
}

fn start_flags() -> u8 {
    START_FLAGS.load(core::sync::atomic::Ordering::Relaxed)
}

/// The system's S:startup-sequence (BOOT:s/startup-sequence, step 656):
/// it runs first, quietly, as SYS:S/Startup-Sequence did on the Amiga.
fn run_system_startup(shell: &mut Shell, hist: &History) {
    if let Ok(f) = neo_rt::open(VOLUMES[0].1, STARTUP) {
        let _ = neo_rt::close(f);
        mark_start();
        shell.execute("boot:s/startup-sequence", hist, 0);
        set_start(START_SYSTEM);
    }
}

/// STARTUP: the start order and what ran this time (step 656); STARTUP
/// SKIP leaves your own scripts out at the next start, once (for a script
/// that went wrong), STARTUP ON takes that back. Inspired by: the
/// Startup-Sequence and Early Startup Control (AmigaOS, 1985 and 1990).
fn startup(arg: &str) {
    let arg = arg.trim();
    if arg.eq_ignore_ascii_case("skip") {
        setenv("SAVE startup skip");
        println!(
            "{}",
            tr(
                "Pri sledećem startu radi samo sistemska S:startup-sequence; tvoje skripte jednom preskače.",
                "At the next start only the system's S:startup-sequence runs; yours are left out once."
            )
        );
        return;
    }
    if arg.eq_ignore_ascii_case("on") {
        unsetenv("SAVE startup");
        return;
    }
    let f = start_flags();
    println!("{}", tr("Redosled pri startu (kao na Amigi):", "The start order (as on the Amiga):"));
    let rows: [(&str, u8); 4] = [
        ("BOOT:s/startup-sequence", START_SYSTEM),
        ("DH0:s/startup-sequence", START_DH0),
        ("DH0:s/user-startup", START_USER),
        ("RAD:s/startup-sequence", START_RAD),
    ];
    for (i, (name, bit)) in rows.iter().enumerate() {
        let ms = START_MS[i].load(core::sync::atomic::Ordering::Relaxed);
        let state = if f & bit != 0 {
            let mut t = tr("pokrenuta, ", "ran, ");
            let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} ms", ms));
            if ms >= 2000 {
                t.push(tr(" (sporo: pogledaj šta je u njoj)", " (slow: look at what is in it)").as_str());
            }
            t
        } else if i > 0 && f & START_SKIPPED != 0 {
            tr("preskočena (STARTUP SKIP)", "left out (STARTUP SKIP)")
        } else {
            tr("nema je", "not there")
        };
        println!("  {} {:<26}{}", i + 1, name, state);
    }
    println!(
        "{}",
        tr(
            "S: je DH0:s/ pa BOOT:s/. STARTUP SKIP jednom preskače tvoje skripte, STARTUP ON to poništava.",
            "S: is DH0:s/ then BOOT:s/. STARTUP SKIP leaves your scripts out once, STARTUP ON takes it back."
        )
    );
}

#[no_mangle]
fn neo_main() -> i64 {
    // Step 1683: the letters in this program's windows.
    neo_gfx::on_smooth(|word| neo_gfx::smooth::program(0, word));
    neo_rt::keep_version!();
    println!("Neo DOS 0.7. Type HELP for the commands.");
    let mut shell = Shell { current: 0, stopped: [0; 32], stopped_len: 0, reaper_quiet: false };
    let mut line = [0u8; LINE_MAX];
    let mut hist = History { lines: [[0; LINE_MAX]; HISTORY], lens: [0; HISTORY], count: 0, next: 0, loaded: 0 };
    let keys = keys();
    // Like AmigaOS: ENV: starts as a copy of ENVARC:, then the disk may
    // hold a startup sequence.
    let cleaned = sweep_temp(false);
    if cleaned > 0 {
        println!("TEMP: {} old {} cleaned away", cleaned, plural(cleaned, "file", "files"));
    }
    if present(VOLUMES[1].1) {
        let from_disk = rad_from_disk();
        if from_disk > 0 {
            println!(
                "RAD: {} {} came back from DH0:{} (written there at the last shut down)",
                from_disk,
                plural(from_disk, "file", "files"),
                RADKEEP
            );
        }
        let back = envarc_from_rad();
        if back > 0 {
            println!(
                "ENVARC: {} {} came back from RAD: (kept over the restart)",
                back,
                plural(back, "setting", "settings")
            );
        }
        scripts::load();
        let n = load_envarc(true);
        // Your own pointer (step 371), if you made one.
        pointer::load_at_start();
        neo_gfx::on_desk_back(desk_back);
        if n > 0 {
            if dos_lang() >= 2 {
                println!("ENV: {} {}", tr("podešavanja iz ENVARC:", ""), n);
            } else {
                println!("ENV: has {} {} from ENVARC:", n, plural(n, "setting", "settings"));
            }
        }
        // The Grim Reaper's style (step 494) and last time's Guru (step 493).
        if var_value(b"guru").is_some_and(|t| t.eq_ignore_ascii_case(b"quiet") || t.eq_ignore_ascii_case(b"off")) {
            shell.reaper_quiet = true;
        }
        say_last_guru();
        steady::backup_remind();
        // Steps 403 and 408: the boot menu's Minimum profile, and one line
        // when the hardware changed since LEVEL CHECK.
        level::start_check();
        // Owner, 2026-12-27: Neo DOS shows only when you open it (Neo menu
        // › Neo DOS); the boot menu's normal entries ask for it, and
        // `SETENV SAVE dosatstart on` keeps it on the desk instead.
        if level::dos_in_menu() && !var_value(b"dosatstart").is_some_and(|t| t.eq_ignore_ascii_case(b"on")) {
            neo_rt::tell_desk(neo_rt::DESK_MORE, 11, 1);
        }
        // Step 1194: once after an update, how to go back.
        modes::start_note();
        // The look chooser at start (step 148), only when asked for.
        if var_value(b"lookmenu").is_some_and(|t| t.eq_ignore_ascii_case(b"on")) {
            look_menu(&mut *keys, &mut hist, true);
        }
        // The system's S:startup-sequence runs first (step 656).
        run_system_startup(&mut shell, &hist);
        // STARTUP SKIP: your own scripts are left out once (step 656).
        let skip = var_value(b"startup").is_some_and(|t| t.eq_ignore_ascii_case(b"skip"));
        if skip {
            set_start(START_SKIPPED);
            println!(
                "{}",
                tr(
                    "STARTUP SKIP: tvoje skripte su ovaj put preskočene (STARTUP pokazuje redosled).",
                    "STARTUP SKIP: your scripts were left out this once (STARTUP shows the order)."
                )
            );
            unsetenv("SAVE startup");
        }
        if !skip {
            if let Ok(f) = neo_rt::open(VOLUMES[1].1, STARTUP) {
                let _ = neo_rt::close(f);
                println!("Running {}:{}", VOLUMES[1].0, STARTUP);
                mark_start();
                shell.execute("dh0:s/startup-sequence", &hist, 0);
                set_start(START_DH0);
            }
            if let Ok(f) = neo_rt::open(VOLUMES[1].1, USER_STARTUP) {
                let _ = neo_rt::close(f);
                println!("Running {}:{}", VOLUMES[1].0, USER_STARTUP);
                mark_start();
                // Step 235: STARTUP LIST shows how long each line took.
                scripts::time_lines(true);
                shell.execute("dh0:s/user-startup", &hist, 0);
                scripts::time_lines(false);
                sysmore::save_startup_times();
                set_start(START_USER);
            }
        }
    } else {
        run_system_startup(&mut shell, &hist);
    }
    // Boot from RAD: (queue item 5, RAD.md), as an Amiga booted from a
    // recoverable RAD: after a reset: its own startup sequence runs last.
    if start_flags() & START_SKIPPED == 0 {
        if let Ok(f) = neo_rt::open(VOLUMES[RAD].1, STARTUP) {
            let _ = neo_rt::close(f);
            println!("Running {}:{}", VOLUMES[RAD].0, STARTUP);
            mark_start();
            shell.execute("rad:s/startup-sequence", &hist, 0);
            set_start(START_RAD);
        }
    }
    // Sonic Weapon's Studio profile, if it was chosen (step 331).
    if var_value(b"sound").is_some_and(|t| t.eq_ignore_ascii_case(b"studio")) {
        let mut buf = [0u8; 256];
        let _ = neo_rt::hardware(KEYBOARD, neo_rt::HW_SOUND_STUDIO, &mut buf);
    }
    // In Serbian (the look Ја волим Србију, or SETENV SAVE lang sr) the
    // greeting is said again in the user's language once ENV: is known
    // (step 597): the first line comes before ENVARC: is read.
    if dos_lang() >= 2 {
        println!("{}", tr("Neo DOS 0.7. Otkucaj POMOĆ (HELP) za naredbe.", "Neo DOS 0.7. Type HELP for the commands."));
    }
    // Ја волим Србију greets with the word of the day (step 596) and the
    // frula (step 595; SETENV SAVE zvuk off keeps it quiet).
    if srbija() {
        recnik_day();
        if !var_value(b"zvuk").is_some_and(|t| t.eq_ignore_ascii_case(b"off") || t.eq_ignore_ascii_case(b"ne")) {
            let mut buf = [0u8; 128];
            let _ = neo_rt::hardware(KEYBOARD, neo_rt::HW_FRULA, &mut buf);
        }
    }
    // The first start (step 142): no `tour` setting in ENVARC: yet, so
    // Dijana's first-steps tour opens on the desk.
    if var_value(b"tour").is_none() {
        if neo_rt::start_tour() {
            println!(
                "{}",
                tr(
                    "Prvi start: Obilazak je na radnoj površini. TOUR ga opet pokazuje, TOUR OFF ga više ne prikazuje.",
                    "First start: the First steps tour is on the desk. TOUR shows it again, TOUR OFF stops showing it."
                )
            );
        }
    } else {
        // The desk's *Do not show again* box shows what is saved.
        tour_tell_desk();
    }
    // The state of the last restart or snapshot comes back (steps 697, 698).
    if present(VOLUMES[DH0].1) {
        state::restore(&mut shell);
        // Step 1418: documents left open by a crash or a power cut.
        session::at_start(&shell);
        lights::tick(&shell);
    }
    // Step 899: Dijana's welcome on the desk (GOODBYE OFF keeps it away).
    if goodbye_on() {
        neo_rt::tell_desk(neo_rt::GOODBYE, 4, 0);
    }
    // Step 770: DH0:s/on-start, after every start script.
    events::fire(&mut shell, &hist, "start");
    events::announce();
    // Step 919: when the prompt first shows, for SPEED.
    usable::prompt_ready();
    // Step 1477: a changed PC is measured again.
    tune::after_start();
    // Step 1243: the history comes back from the last session.
    hist.load(&shell);
    // Step 1205: this start's times kept for SPEED HISTORY.
    usable::record_start(&shell);
    let mut saved_count = hist.count;
    let mut saved_next = hist.next;
    loop {
        if (hist.count, hist.next) != (saved_count, saved_next) {
            hist.save(&shell);
            (saved_count, saved_next) = (hist.count, hist.next);
        }
        // Event scripts waiting (network up, a stick mounted; step 770).
        events::pending(&mut shell, &hist);
        // The desk's Meter shows how full DH0: is (step 443).
        disk_use();
        // Step 1563: the person's own picture on the desk.
        deskpic::pending(&shell);
        state::CURRENT.store(shell.current, core::sync::atomic::Ordering::Relaxed);
        show_prompt(shell.current);
        let Some(text) = read_line(&mut *keys, &mut line, &mut hist) else {
            state::at_end();
            rad_to_disk();
            return 1;
        };
        // EDIT needs the keyboard, so only the typed line can start it.
        let text = text.trim();
        if text.len() >= 4
            && text.as_bytes()[..4].eq_ignore_ascii_case(b"more")
            && (text.len() == 4 || text.as_bytes()[4] == b' ')
        {
            let mut name = [0u8; LINE_MAX];
            let n = text[4..].trim().len();
            name[..n].copy_from_slice(text[4..].trim().as_bytes());
            more(&shell, &mut *keys, core::str::from_utf8(&name[..n]).unwrap_or(""));
            continue;
        }
        // The look chooser reads a key of its own too (step 148).
        if ["lookmenu", "looks", "izgled"].iter().any(|w| text.eq_ignore_ascii_case(w)) {
            look_menu(&mut *keys, &mut hist, false);
            continue;
        }
        if text.len() >= 4
            && text.as_bytes()[..4].eq_ignore_ascii_case(b"edit")
            && (text.len() == 4 || text.as_bytes()[4] == b' ')
        {
            let mut name = [0u8; LINE_MAX];
            let n = text[4..].trim().len();
            name[..n].copy_from_slice(text[4..].trim().as_bytes());
            let name = core::str::from_utf8(&name[..n]).unwrap_or("");
            edit(&shell, &mut *keys, &mut hist, name);
            continue;
        }
        // A guide asks its questions, so it reads keys of its own (step 852).
        if let Some(rest) = guide_words(text) {
            let mut copy = [0u8; LINE_MAX];
            copy[..rest.len()].copy_from_slice(rest.as_bytes());
            let rest = core::str::from_utf8(&copy[..rest.len()]).unwrap_or("");
            guide::wizard(&mut shell, &hist, Some(&mut *keys), rest);
            continue;
        }
        // A menu's line while Neo DOS is put away: out of sight, the
        // answer in a message window (owner, 2026-12-27).
        let quiet = deskmsg::QUIET.swap(false, core::sync::atomic::Ordering::Relaxed);
        let windows = neo_gfx::windows_opened();
        let code = command(&mut shell, &hist, text, 0);
        if quiet && code.is_none() && neo_gfx::windows_opened() == windows {
            deskmsg::show(text, clip::last_text());
        }
        if let Some(code) = code {
            state::at_end();
            rad_to_disk();
            return code;
        }
    }
}

/// Sends DH0:'s use to the desk's Meter (step 443), when it changed.
fn disk_use() {
    static LAST: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(u64::MAX);
    let disk = VOLUMES[DH0].1;
    let (used, all) = match (present(disk), neo_rt::volume_status(disk)) {
        (true, Ok((_, free))) => {
            let used = neo_rt::volume_used(disk).unwrap_or(0);
            (used >> 20, (used + free) >> 20)
        }
        _ => (0, 0),
    };
    let packed = used << 32 | all;
    if LAST.swap(packed, core::sync::atomic::Ordering::Relaxed) != packed && !neo_rt::show_disk_use(used, all) {
        LAST.store(u64::MAX, core::sync::atomic::Ordering::Relaxed);
    }
}

/// The singular or plural of a word, for counts in messages ("1 file", "2 files").
fn plural(n: usize, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 {
        one
    } else {
        many
    }
}

/// The kept settings live in this folder on the disk (DH0:).
const ENVARC: &str = "envarc/";

/// Whether a path on a volume is one of the kept settings.
fn is_envarc(path: &str) -> bool {
    path.len() >= ENVARC.len() && path[..ENVARC.len()].eq_ignore_ascii_case(ENVARC)
}

/// Takes a final FORCE word off an argument: "x FORCE" is ("x", true).
fn strip_force(arg: &str) -> (&str, bool) {
    match arg.trim().rsplit_once(' ') {
        Some((rest, w)) if w.eq_ignore_ascii_case("force") => (rest.trim(), true),
        _ => (arg.trim(), false),
    }
}

fn envarc_protected() {
    println!(
        "{}",
        tr(
            "ENVARC: čuva tvoja sačuvana podešavanja i zaštićen je.",
            "ENVARC: keeps your saved settings and is protected."
        )
    );
    println!("  UNSETENV SAVE <name> removes one; DELETE <file> FORCE if you really mean it.");
}

/// "envarc/<name>" in `buf`.
fn env_path<'a>(buf: &'a mut [u8; 40], name: &str) -> &'a str {
    let n = ENVARC.len() + name.len();
    buf[..ENVARC.len()].copy_from_slice(ENVARC.as_bytes());
    buf[ENVARC.len()..n].copy_from_slice(name.as_bytes());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// A setting's name: what SET takes (letters, digits, _).
fn env_name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= VAR_NAME && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Takes a first SAVE word off an argument.
fn strip_save(arg: &str) -> (&str, bool) {
    match arg.trim().split_once(' ') {
        Some((w, rest)) if w.eq_ignore_ascii_case("save") => (rest.trim(), true),
        _ if arg.trim().eq_ignore_ascii_case("save") => ("", true),
        _ => (arg.trim(), false),
    }
}

/// SETENV [SAVE] <name> <text>: sets it in ENV:; SAVE keeps it in ENVARC: too.
pub fn setenv(arg: &str) {
    let (arg, save) = strip_save(arg);
    if arg.is_empty() && save {
        save_all_env();
        return;
    }
    let Some((name, text)) = arg.split_once(' ').map(|(n, t)| (n, t.trim())) else {
        println!("SETENV [SAVE] <name> <text>  (UNSETENV removes one)");
        return;
    };
    if !env_name_ok(name) || text.is_empty() || text.len() > VAR_TEXT {
        println!("SETENV: the name has up to {} letters, digits or _, the text up to {}.", VAR_NAME, VAR_TEXT);
        return;
    }
    set_var(arg);
    if var_value(name.as_bytes()).is_none() {
        return;
    }
    if !save {
        if dos_lang() >= 2 {
            // Step 597: said in Serbian too (Cyrillic in the look).
            println!(
                "{} = {} {} (SETENV SAVE {} {} {})",
                name,
                text,
                tr("u ENV: do restarta", ""),
                name,
                text,
                tr("ga čuva", "")
            );
        } else {
            println!("{} = {} in ENV: until restart (SETENV SAVE {} {} keeps it)", name, text, name, text);
        }
        return;
    }
    {
        let disk = VOLUMES[DH0].1;
        if !writable(disk) {
            println!(
                "{}",
                tr(
                    "SETENV: nema diska za upis, pa ostaje samo u ENV:.",
                    "SETENV: there is no disk to write to, so it stays in ENV: only."
                )
            );
            return;
        }
        // Step 277: the text it held becomes a version.
        envver::remember(name, text);
        let mut b = [0u8; 40];
        let path = env_path(&mut b, name);
        // The name and then the text, as put() takes them.
        let mut all = [0u8; 40 + VAR_TEXT];
        all[..path.len()].copy_from_slice(path.as_bytes());
        all[path.len()..path.len() + text.len()].copy_from_slice(text.as_bytes());
        match neo_rt::put(disk, &all[..path.len() + text.len()], path.len()) {
            Ok(_) => {
                // A value with spaces or '=' in quotes, so it does not
                // read as part of the name (S-163: access=pointer=1 captions).
                if text.contains(' ') || text.contains('=') {
                    println!("{} {}=\"{}\" {} ENVARC:", tr("Sačuvano", "Saved"), name, text, tr("u", "to"));
                } else {
                    println!("{} {}={} {} ENVARC:", tr("Sačuvano", "Saved"), name, text, tr("u", "to"));
                }
                // DH0: in memory: a copy in RAD: lasts over a restart.
                if envarc_on_rad() {
                    let _ = neo_rt::put(VOLUMES[RAD].1, &all[..path.len() + text.len()], path.len());
                }
                in_memory_note();
            }
            Err(e) => Shell::say_write_error("ENVARC:", e),
        }
    }
}

/// SETENV SAVE alone: everything in ENV: is kept in ENVARC: (step 136),
/// as *Save* in an Amiga preferences program writes both.
fn save_all_env() {
    // Copied first: setenv() looks the table up again.
    let table = unsafe { *core::ptr::addr_of!(VAR_TABLE) };
    let mut saved = 0;
    for v in table.iter().filter(|v| v.name_len > 0) {
        let mut line = [0u8; 5 + VAR_NAME + 1 + VAR_TEXT];
        let parts: [&[u8]; 4] = [b"save ", &v.name[..v.name_len as usize], b" ", &v.text[..v.text_len as usize]];
        let mut n = 0;
        for p in parts {
            line[n..n + p.len()].copy_from_slice(p);
            n += p.len();
        }
        setenv(core::str::from_utf8(&line[..n]).unwrap_or(""));
        saved += 1;
    }
    if saved == 0 {
        println!("ENV: is empty, so there is nothing to keep. SETENV <name> <text> sets one.");
    } else {
        println!("{} {} of ENV: saved to ENVARC:.", saved, plural(saved, "setting", "settings"));
    }
}

/// ENVARC: is on DH0:, and on a PC with no Neo disk yet DH0: is in memory:
/// a saved setting lasts until restart only (the owner's report,
/// 30.11.2026: GETENV after a restart said "not set"). Said once per run.
fn in_memory_note() {
    static SAID: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
    if neo_rt::volume_in_memory(2) && !SAID.swap(true, core::sync::atomic::Ordering::Relaxed) {
        if envarc_on_rad() {
            println!(
                "  {}",
                tr(
                    "Napomena: DH0: je u memoriji (Neo je pokrenut sa stika, ili još nema Neo diska), pa se ENVARC: čuva i u RAD::",
                    "Note: DH0: is in memory (Neo started from the stick, or no Neo disk yet), so ENVARC: is kept in RAD: too:"
                )
            );
            println!(
                "  {}",
                tr(
                    "traje preko restarta koji Neo pokrene, ne preko gašenja.",
                    "it lasts over a restart Neo starts, not over switching off."
                )
            );
        } else {
            println!(
                "  {}",
                tr(
                    "Napomena: DH0: je u memoriji (Neo je pokrenut sa stika, ili još nema Neo diska), pa ENVARC: traje do restarta.",
                    "Note: DH0: is in memory (Neo started from the stick, or no Neo disk yet), so ENVARC: lasts until restart."
                )
            );
        }
    }
}

/// ENVARC: on RAD: (queue item 5, RAD.md): when DH0: is in memory, each
/// saved setting is kept in RAD:envarc/ too, as RAD: lasts over a restart
/// Neo starts (level 3).
fn envarc_on_rad() -> bool {
    neo_rt::volume_in_memory(VOLUMES[DH0].1) && present(VOLUMES[DH0].1) && present(VOLUMES[RAD].1)
}

/// At start: the settings RAD: kept over the restart go back into
/// DH0:envarc/, before ENVARC: is loaded into ENV:. Returns how many.
fn envarc_from_rad() -> usize {
    if !envarc_on_rad() {
        return 0;
    }
    let (rad, disk) = (VOLUMES[RAD].1, VOLUMES[DH0].1);
    let (mut name, mut index, mut count) = ([0u8; 100], 0, 0);
    while let Ok(n) = neo_rt::list(rad, index, &mut name) {
        index += 1;
        let file = &name[..n.min(name.len())];
        let Ok(path) = core::str::from_utf8(file) else { continue };
        if !is_envarc(path) || !env_name_ok(&path[ENVARC.len()..]) {
            continue;
        }
        let mut all = [0u8; 40 + VAR_TEXT];
        if path.len() > 40 {
            continue;
        }
        all[..path.len()].copy_from_slice(file);
        let mut got = 0;
        if let Ok(f) = neo_rt::open(rad, path) {
            while path.len() + got < all.len() {
                match neo_rt::read(f, &mut all[path.len() + got..], got as u64) {
                    Ok(0) | Err(_) => break,
                    Ok(k) => got += k,
                }
            }
            let _ = neo_rt::close(f);
        }
        if got > 0 && neo_rt::put(disk, &all[..path.len() + got], path.len()).is_ok() {
            count += 1;
        }
    }
    count
}

/// RAD: on a real disk (docs/RAD.md, level 2: the warm restart's fallback):
/// when DH0: is a Neo disk (not in memory), Neo DOS writes every file of
/// RAD: to DH0:radkeep/ when it ends (Shut down, Restart), and puts them
/// back at the next start if RAD: came back empty (a PC whose firmware
/// clears memory, a restart through the BIOS, or a switch off after a
/// proper shut down). Switching off without shutting down loses what
/// changed since the last start. Files larger than the buffer stay out,
/// and the message says so.
const RADKEEP: &str = "radkeep/";
const RADKEEP_LEN: usize = 256 * 1024;
static mut RADKEEP_BUF: [u8; RADKEEP_LEN] = [0; RADKEEP_LEN];

fn rad_on_disk() -> bool {
    present(VOLUMES[DH0].1)
        && present(VOLUMES[RAD].1)
        && !neo_rt::volume_in_memory(VOLUMES[DH0].1)
        && neo_rt::volume_status(VOLUMES[DH0].1).is_ok_and(|(w, _)| w)
}

/// Reads file `path` of `dir` into the buffer after `skip` bytes; the
/// number of bytes read, or None if it is missing or does not fit.
fn read_into(dir: Handle, path: &str, buf: &mut [u8], skip: usize) -> Option<usize> {
    let f = neo_rt::open(dir, path).ok()?;
    let size = neo_rt::file_size(f).unwrap_or(0) as usize;
    if skip + size > buf.len() {
        return close_after(f, None);
    }
    let mut got = 0;
    while got < size {
        match neo_rt::read(f, &mut buf[skip + got..skip + size], got as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => got += k,
        }
    }
    close_after(f, Some(got))
}

/// When Neo DOS ends: RAD: to DH0:radkeep/. Says how many files.
fn rad_to_disk() {
    if !rad_on_disk() {
        return;
    }
    let (rad, disk) = (VOLUMES[RAD].1, VOLUMES[DH0].1);
    // Safe: Neo DOS ends after this; nothing else uses the buffer now.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(RADKEEP_BUF) };
    let (mut name, mut index, mut kept, mut left) = ([0u8; 100], 0, 0, 0);
    while let Ok(n) = neo_rt::list(rad, index, &mut name) {
        index += 1;
        let Ok(path) = core::str::from_utf8(&name[..n.min(name.len())]) else { continue };
        let skip = RADKEEP.len() + path.len();
        if skip > 100 {
            left += 1;
            continue;
        }
        buf[..RADKEEP.len()].copy_from_slice(RADKEEP.as_bytes());
        buf[RADKEEP.len()..skip].copy_from_slice(path.as_bytes());
        match read_into(rad, path, buf, skip) {
            Some(got) if neo_rt::put(disk, &buf[..skip + got], skip).is_ok() => kept += 1,
            _ => left += 1,
        }
    }
    if kept + left > 0 {
        println!(
            "RAD: {} {} written to DH0:{} for the next start{}",
            kept,
            plural(kept, "file", "files"),
            RADKEEP,
            if left > 0 { " (some were too large and stay out)" } else { "" }
        );
    }
}

/// At start: if RAD: came back empty, its files come back from
/// DH0:radkeep/; the copy on the disk is used once and then removed.
/// Returns how many came back.
fn rad_from_disk() -> usize {
    if !rad_on_disk() {
        return 0;
    }
    let (rad, disk) = (VOLUMES[RAD].1, VOLUMES[DH0].1);
    let mut name = [0u8; 100];
    let rad_empty = neo_rt::list(rad, 0, &mut name).is_err();
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(RADKEEP_BUF) };
    let (mut index, mut back) = (0, 0);
    while let Ok(n) = neo_rt::list(disk, index, &mut name) {
        index += 1;
        let Ok(path) = core::str::from_utf8(&name[..n.min(name.len())]) else { continue };
        let Some(rest) = path.strip_prefix(RADKEEP) else { continue };
        if !rad_empty || rest.is_empty() {
            continue;
        }
        buf[..rest.len()].copy_from_slice(rest.as_bytes());
        if let Some(got) = read_into(disk, path, buf, rest.len()) {
            if neo_rt::put(rad, &buf[..rest.len() + got], rest.len()).is_ok() {
                back += 1;
            }
        }
    }
    // The disk copy is used once (RAD: from memory wins when it came back).
    let mut guard = 0;
    'again: while guard < 10_000 {
        guard += 1;
        let mut i = 0;
        while let Ok(n) = neo_rt::list(disk, i, &mut name) {
            i += 1;
            let Ok(path) = core::str::from_utf8(&name[..n.min(name.len())]) else { continue };
            if path.starts_with(RADKEEP) {
                let mut p = [0u8; 100];
                let k = path.len();
                p[..k].copy_from_slice(path.as_bytes());
                let _ = neo_rt::remove(disk, core::str::from_utf8(&p[..k]).unwrap_or(""));
                continue 'again;
            }
        }
        break;
    }
    back
}

/// GETENV <name>: the setting's text.
fn getenv(arg: &str) {
    let name = arg.trim();
    match var_value(name.as_bytes()) {
        Some(t) => println!("{}", core::str::from_utf8(t).unwrap_or("?")),
        None if name.is_empty() => println!("GETENV <name>  (ENV lists them all)"),
        None => println!("{}: not set in ENV:", name),
    }
}

/// UNSETENV [SAVE] <name>: takes it out of ENV:; SAVE out of ENVARC: too.
fn unsetenv(arg: &str) {
    let (name, save) = strip_save(arg);
    if !env_name_ok(name) {
        println!("UNSETENV [SAVE] <name>");
        return;
    }
    set_var(name);
    if save {
        let mut b = [0u8; 40];
        if envarc_on_rad() {
            let _ = neo_rt::remove(VOLUMES[RAD].1, env_path(&mut b, name));
        }
        match neo_rt::remove(VOLUMES[DH0].1, env_path(&mut b, name)) {
            Ok(()) => println!("{} is gone from ENV: and ENVARC:", name),
            Err(Error::NotFound) => println!("{} is gone from ENV: (it was not in ENVARC:)", name),
            Err(e) => Shell::say_write_error("ENVARC:", e),
        }
    }
}

/// TOUR: the first-steps tour on the desk (step 142); TOUR DONE (or OFF)
/// keeps it from coming at the start, TOUR AGAIN (or ON) brings it back
/// at the next start. The desk types TOUR DONE when the tour ends.
/// Inspired by: the Guided Tour disks (Macintosh, 1984).
fn tour(arg: &str) {
    let arg = arg.trim();
    // TOUR WELCOME OFF|ON (the owner's S-178 test, 25 December 2026): the
    // Welcome window with Dijana at every start, or only when asked for.
    if let Some(rest) = arg.split_once(' ').filter(|(w, _)| {
        w.eq_ignore_ascii_case("welcome")
            || w.eq_ignore_ascii_case("dobrodosli")
            || w.eq_ignore_ascii_case("dobrodošli")
    }) {
        let off = rest.1.trim().eq_ignore_ascii_case("off") || rest.1.trim().eq_ignore_ascii_case("ne");
        if off {
            setenv("save welcome off");
        } else {
            unsetenv("save welcome");
        }
        tour_tell_desk();
        println!(
            "{}",
            if off {
                tr(
                    "Prozor Dobrodošli se neće otvarati na startu. TOUR WELCOME ON ga vraća.",
                    "The Welcome window will not open at the start. TOUR WELCOME ON brings it back.",
                )
            } else {
                tr("Prozor Dobrodošli se opet otvara na startu.", "The Welcome window opens at the start again.")
            }
        );
        return;
    }
    if arg.eq_ignore_ascii_case("done") || arg.eq_ignore_ascii_case("off") {
        setenv("save tour done");
        tour_tell_desk();
        println!(
            "{}",
            tr(
                "Obilazak se neće otvarati na startu. TOUR, Pomoć ili Neo meni > Obilazak ga pokazuju.",
                "The tour will not open at the start. TOUR, Help or Neo menu > First steps show it."
            )
        );
    } else if arg.eq_ignore_ascii_case("again") || arg.eq_ignore_ascii_case("on") {
        unsetenv("save tour");
        tour_tell_desk();
        println!("{}", tr("Obilazak se opet otvara na sledećem startu.", "The tour opens again at the next start."));
    } else if arg.is_empty() {
        if neo_rt::start_tour() {
            tour_tell_desk();
            println!("{}", tr("Obilazak je na radnoj površini.", "The First steps tour is on the desk."));
        } else {
            println!(
                "{}",
                tr(
                    "TOUR traži radnu površinu, a ona nije pokrenuta.",
                    "TOUR needs the desk, and the desk is not running."
                )
            );
        }
    } else {
        println!(
            "{}",
            tr(
                "TOUR [OFF|ON]  (Obilazak; OFF = ne prikazuj na startu), TOUR WELCOME OFF|ON (prozor Dobrodošli)",
                "TOUR [OFF|ON]  (the First steps tour; OFF = do not show at the start), TOUR WELCOME OFF|ON (the Welcome window)"
            )
        );
    }
}

/// Tells the desk whether *Do not show again* is saved, so the tour's box
/// shows it; the tour itself is not opened.
fn tour_tell_desk() {
    let hidden = if var_value(b"tour").is_some() { neo_rt::TOUR_HIDDEN } else { 0 };
    let welcome = if var_value(b"welcome").is_some_and(|v| v.eq_ignore_ascii_case(b"off")) {
        neo_rt::TOUR_WELCOME_HIDDEN
    } else {
        0
    };
    let _ = neo_rt::tell_desk(neo_rt::TOUR, 0, neo_rt::TOUR_STATE_ONLY | hidden | welcome);
}

/// `desk_back` ran from a window; the kernel's byte for it is still to come.
pub(crate) static BACK_HEARD: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The prompt is up: `read_line` reads the keys.
pub(crate) static AT_LINE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The desk was started again (round 101): it hears every setting anew, as
/// at the start. Called between keys, and from a window of Neo DOS.
pub(crate) fn desk_back() {
    BACK_HEARD.store(true, core::sync::atomic::Ordering::Relaxed);
    let mut k = 0;
    loop {
        let mut line = [0u8; VAR_NAME + 1 + VAR_TEXT];
        // Safe: only the one thread of Neo DOS uses the table; the borrow
        // ends before `set_var` takes it.
        let n = {
            let table = unsafe { &*core::ptr::addr_of!(VAR_TABLE) };
            let Some(v) = table.get(k) else { break };
            let (a, b) = (v.name_len as usize, v.text_len as usize);
            line[..a].copy_from_slice(&v.name[..a]);
            line[a] = b' ';
            line[a + 1..a + 1 + b].copy_from_slice(&v.text[..b]);
            if a == 0 || b == 0 {
                0
            } else {
                a + 1 + b
            }
        };
        k += 1;
        if n > 0 {
            set_var(core::str::from_utf8(&line[..n]).unwrap_or(""));
        }
    }
    pointer::load_at_start();
    tour_tell_desk();
    if level::dos_in_menu() && !var_value(b"dosatstart").is_some_and(|t| t.eq_ignore_ascii_case(b"on")) {
        neo_rt::tell_desk(neo_rt::DESK_MORE, 11, 1);
    }
    neo_rt::dijana_tip(neo_rt::TIP_DESK_BACK);
}

/// Goes through ENVARC: on the disk; `load` puts each setting into ENV:,
/// otherwise they are listed. Returns how many there are.
fn load_envarc(load: bool) -> usize {
    let disk = VOLUMES[DH0].1;
    if !present(disk) {
        if !load {
            println!("{}", tr("Nema diska, pa nema ni ENVARC:.", "There is no disk, so there is no ENVARC:."));
        }
        return 0;
    }
    let (mut name, mut index, mut count) = ([0u8; 100], 0, 0);
    while let Ok(n) = neo_rt::list(disk, index, &mut name) {
        index += 1;
        let file = &name[..n.min(name.len())];
        let Some(setting) = file.strip_prefix(ENVARC.as_bytes()) else { continue };
        let Ok(setting) = core::str::from_utf8(setting) else { continue };
        let Ok(path) = core::str::from_utf8(file) else { continue };
        if !env_name_ok(setting) {
            continue;
        }
        let mut text = [0u8; VAR_TEXT];
        let mut got = 0;
        if let Ok(f) = neo_rt::open(disk, path) {
            while got < text.len() {
                match neo_rt::read(f, &mut text[got..], got as u64) {
                    Ok(0) | Err(_) => break,
                    Ok(k) => got += k,
                }
            }
            let _ = neo_rt::close(f);
        }
        let t = core::str::from_utf8(&text[..got]).unwrap_or("").trim();
        if t.is_empty() {
            continue;
        }
        count += 1;
        if load {
            let mut line = [0u8; VAR_NAME + 1 + VAR_TEXT];
            line[..setting.len()].copy_from_slice(setting.as_bytes());
            line[setting.len()] = b' ';
            line[setting.len() + 1..setting.len() + 1 + t.len()].copy_from_slice(t.as_bytes());
            set_var(core::str::from_utf8(&line[..setting.len() + 1 + t.len()]).unwrap_or(""));
        } else {
            println!("{} = {}", setting, t);
        }
    }
    if !load && count == 0 {
        println!(
            "{}",
            tr(
                "ENVARC: je prazan. SETENV SAVE <ime> <tekst> čuva podešavanje u njemu.",
                "ENVARC: is empty. SETENV SAVE <name> <text> keeps a setting there."
            )
        );
    }
    count
}

/// Lower-case letters and digits only: "Neo DOS", "neo-dos" and "NEODOS"
/// are the same name to VER.
fn squeeze<'a>(text: &str, out: &'a mut [u8; 40]) -> &'a [u8] {
    let mut n = 0;
    for c in text.bytes().filter(|c| c.is_ascii_alphanumeric()) {
        if n == out.len() {
            break;
        }
        out[n] = c.to_ascii_lowercase();
        n += 1;
    }
    &out[..n]
}

/// The program in BOOT:bin/ whose squeezed name is `key`, if any.
fn program_named(key: &[u8]) -> Option<([u8; 96], usize)> {
    if key.is_empty() || key == b"all" {
        return None;
    }
    let boot = VOLUMES[0].1;
    let (mut name, mut index) = ([0u8; 100], 0);
    while let Ok(n) = neo_rt::list(boot, index, &mut name) {
        index += 1;
        let Some(prog) = name[..n.min(name.len())].strip_prefix(b"bin/") else { continue };
        let mut sq = [0u8; 40];
        if squeeze(core::str::from_utf8(prog).unwrap_or(""), &mut sq) == key && prog.len() <= 96 {
            let mut out = [0u8; 96];
            out[..prog.len()].copy_from_slice(prog);
            return Some((out, prog.len()));
        }
    }
    None
}

/// The `$VER:` string inside a file on a volume, as AmigaOS's VERSION
/// finds it (step 137): the text after "$VER: " up to a 0 or a line end.
/// The `$VER:` line of program `key` on BOOT: (ABOUT, K37).
pub fn version_of(key: &str, out: &mut [u8; 80]) -> Option<usize> {
    let mut squeezed = [0u8; 40];
    let k = squeeze(key, &mut squeezed);
    let prog = program_named(k)?;
    let mut p = [0u8; 100];
    p[..4].copy_from_slice(b"bin/");
    p[4..4 + prog.1].copy_from_slice(&prog.0[..prog.1]);
    find_ver(VOLUMES[0].1, core::str::from_utf8(&p[..4 + prog.1]).ok()?, out)
}

fn find_ver(vol: Handle, path: &str, out: &mut [u8; 80]) -> Option<usize> {
    // Matched as '$' and then "VER: ", so this code holds no "$VER: " of its own.
    const TAIL: &[u8] = b"VER: ";
    const LEN: usize = 1 + TAIL.len();
    let f = neo_rt::open(vol, path).ok()?;
    let size = neo_rt::file_size(f).unwrap_or(0);
    // Pieces overlap by the longest string, so none is cut in two.
    let mut buf = [0u8; 4096 + 80];
    let mut at = 0u64;
    let mut found = None;
    'file: while at < size {
        let mut got = 0;
        while got < buf.len() {
            match neo_rt::read(f, &mut buf[got..], at + got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        if got < LEN {
            break;
        }
        let mut i = 0;
        while i + LEN <= got {
            if buf[i] == b'$' && &buf[i + 1..i + LEN] == TAIL {
                let text = &buf[i + LEN..got];
                // A string cut by the end of this piece is read whole from
                // the next one (they overlap), unless the file ends here.
                let end = text.iter().position(|&c| c == 0 || c == b'\n');
                if end.is_none() && got == buf.len() {
                    i += 1;
                    continue;
                }
                let n = end.unwrap_or(text.len()).min(out.len());
                if n > 0 && text[0].is_ascii_alphanumeric() {
                    out[..n].copy_from_slice(&text[..n]);
                    found = Some(n);
                    break 'file;
                }
            }
            i += 1;
        }
        if got < buf.len() {
            break;
        }
        at += 4096;
    }
    let _ = neo_rt::close(f);
    found
}

/// VER: the release, build and kernel. VER <program>: its `$VER:` string
/// (from BOOT:bin/ or a path). VER ALL: both, for every program on BOOT:.
/// Inspired by VERSION in AmigaOS (Amiga, 1985), which reads `$VER:`.
fn ver(arg: &str) {
    // "VER ALL:" and "VER display:" as well: a trailing colon is not a volume.
    let arg = arg.trim();
    let arg = arg.strip_suffix(':').filter(|a| !a.contains(':') && !a.contains('/')).unwrap_or(arg).trim();
    let mut squeezed = [0u8; 40];
    let key = squeeze(arg, &mut squeezed);
    if key == b"neodos" || key == b"dos" || key == b"shell" {
        println!("Neo DOS 0.7 on Fortress");
        let mut v = [0u8; 80];
        if let Some(k) = find_ver(VOLUMES[0].1, "bin/neodos", &mut v) {
            println!("{}", core::str::from_utf8(&v[..k]).unwrap_or("?"));
        }
        return;
    }
    if let Some(prog) = program_named(key) {
        let mut v = [0u8; 80];
        let mut p = [0u8; 100];
        p[..4].copy_from_slice(b"bin/");
        p[4..4 + prog.1].copy_from_slice(&prog.0[..prog.1]);
        let path = core::str::from_utf8(&p[..4 + prog.1]).unwrap_or("");
        match find_ver(VOLUMES[0].1, path, &mut v) {
            Some(k) => println!("{}", core::str::from_utf8(&v[..k]).unwrap_or("?")),
            None => println!("{}: no version string", &path[4..]),
        }
        return;
    }
    if arg.is_empty() || arg.eq_ignore_ascii_case("all") {
        let mut buf = [0u8; 512];
        match neo_rt::hardware(KEYBOARD, neo_rt::HW_VERSION, &mut buf) {
            Ok(n) => {
                for l in core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?").lines() {
                    println!("{}", l);
                }
            }
            Err(e) => println!("VER: cannot ask the kernel ({:?})", e),
        }
        println!("Neo DOS 0.7 on Fortress");
        // Step 840: the motto.
        println!("{}", tr("Retro, ali spreman za budućnost.", "Retro but future ready."));
        // Step 765: every fourth Renewal release is a Generalka, fixes only
        // (built with NEO_GENERALKA=1).
        if option_env!("NEO_GENERALKA").is_some() {
            println!(
                "{}",
                tr(
                    "Izdanje: Generalka (samo popravke, bez novih funkcija)",
                    "Release: Generalka (fixes only, no new features)"
                )
            );
        } else {
            println!(
                "{}",
                tr(
                    "Izdanje: nove funkcije (svako četvrto je Generalka, samo popravke)",
                    "Release: new features (every fourth one is a Generalka, fixes only)"
                )
            );
        }
        if arg.is_empty() {
            return;
        }
        println!("Programs on BOOT:");
        let boot = VOLUMES[0].1;
        let (mut name, mut index) = ([0u8; 100], 0);
        while let Ok(n) = neo_rt::list(boot, index, &mut name) {
            index += 1;
            let file = &name[..n.min(name.len())];
            let Some(prog) = file.strip_prefix(b"bin/") else { continue };
            let (Ok(path), Ok(prog)) = (core::str::from_utf8(file), core::str::from_utf8(prog)) else { continue };
            let mut v = [0u8; 80];
            match find_ver(boot, path, &mut v) {
                Some(k) => println!("  {}", core::str::from_utf8(&v[..k]).unwrap_or("?")),
                None => println!("  {} (no version string)", prog),
            }
        }
        return;
    }
    // A path with a volume, or a program in BOOT:bin/.
    let mut b = [0u8; 100];
    let (vol, path) = match arg.split_once(':') {
        Some((v, p)) => match VOLUMES.iter().find(|(n, _)| n.eq_ignore_ascii_case(v)) {
            Some((_, h)) => (*h, p),
            None => {
                println!("{}: no such volume", arg);
                return;
            }
        },
        None if arg.contains('/') || arg.len() > 90 => (VOLUMES[0].1, arg),
        None => {
            b[..4].copy_from_slice(b"bin/");
            b[4..4 + arg.len()].copy_from_slice(arg.as_bytes());
            (VOLUMES[0].1, core::str::from_utf8(&b[..4 + arg.len()]).unwrap_or(""))
        }
    };
    let mut v = [0u8; 80];
    match find_ver(vol, path, &mut v) {
        Some(k) => println!("{}", core::str::from_utf8(&v[..k]).unwrap_or("?")),
        None if neo_rt::open(vol, path).map(|f| neo_rt::close(f)).is_ok() => println!("{}: no version string", arg),
        None => println!("{}: no such program or file", arg),
    }
}

/// CUVAR is the screen saver's Serbian name (step 283) and, since round
/// 16, the Enforcer's too: a saver's word, a number or TEST means the saver.
fn saver_word(arg: &str) -> bool {
    let w = arg.split_whitespace().next().unwrap_or("");
    w.parse::<u64>().is_ok()
        || ["stars", "zvezde", "boing", "clock", "sat", "glance", "pogled", "test"]
            .iter()
            .any(|k| w.eq_ignore_ascii_case(k))
}

/// The assigns: a short name that stands for a place, as in AmigaOS
/// (step 655, the owner's wish of 11.12.2026; TEMP: and T: since steps
/// 523 to 525). Longest names first. `S:` is not here: it is two places
/// (see `s_place`). Inspired by: the AmigaOS 1.x to 3.x layout and ASSIGN
/// (Commodore, 1985 to 1992).
const ASSIGNS: [(&[u8], &[u8], &str, &str); 14] = [
    (b"EXPANSION:", b"BOOT:expansion/", "drivers for add-on cards", "drajveri za dodatne kartice"),
    (b"PROGDATA:", b"DH0:progdata/", "each program's own drawer (step 1303)", "fioka svakog programa (korak 1303)"),
    (b"SAMPLES:", b"DH0:samples/", "the CC0 sound pack (step 872)", "CC0 paket zvukova (korak 872)"),
    (b"SOUNDS:", b"DH0:sounds/", "sound fonts of your own (step 1466)", "tvoji zvučni fontovi (korak 1466)"),
    (b"PREFS:", b"BOOT:prefs/", "the settings programs", "programi za podešavanja"),
    (b"FONTS:", b"BOOT:fonts/", "fonts that ship with Neo (step 1398)", "fontovi koji idu uz Neo (korak 1398)"),
    (b"TOOLS:", b"BOOT:tools/", "small tools", "mali alati"),
    (b"TEMP:", b"RAM:t/", "things made for a moment", "stvari za trenutak"),
    (b"PIPE:", b"RAM:t/pipe", "what one command hands the next (|)", "što jedna naredba daje sledećoj (|)"),
    (b"LIBS:", b"BOOT:libs/", "shared libraries", "deljene biblioteke"),
    (b"DEVS:", b"BOOT:devs/", "device drivers, keymaps", "drajveri uređaja, rasporedi tastera"),
    (b"SYS:", b"BOOT:", "the system volume", "sistemski disk"),
    (b"C:", b"BOOT:bin/", "commands and programs", "naredbe i programi"),
    (b"L:", b"BOOT:l/", "handlers (RAM:, TEMP:, FAT, NTFS)", "rukovaoci (RAM:, TEMP:, FAT, NTFS)"),
];
/// `T:` is `TEMP:`, the short way.
const T_PLACE: &[u8] = b"RAM:t/";
/// Where the volume `RAM:` is in VOLUMES.
const RAM: usize = 2;

/// Where `S:` (the scripts) points for one file: S: is two folders, like
/// AmigaOS `ASSIGN S: ... ADD`: your DH0:s/ first, then the system's
/// BOOT:s/. A file only the system has is read from BOOT:s/; anything
/// else (a new file too) goes to DH0:s/ when there is a disk.
fn s_place(file: &[u8]) -> &'static [u8] {
    let name = core::str::from_utf8(file).unwrap_or("");
    let has = |v: usize| {
        let mut path = [0u8; 80];
        let p = b"s/";
        if name.is_empty() || p.len() + name.len() > path.len() {
            return false;
        }
        path[..2].copy_from_slice(p);
        path[2..2 + name.len()].copy_from_slice(name.as_bytes());
        let full = core::str::from_utf8(&path[..2 + name.len()]).unwrap_or("");
        neo_rt::open(VOLUMES[v].1, full).map(|f| close_after(f, ())).is_ok()
    };
    let disk = present(VOLUMES[DH0].1);
    if disk && !(has(0) && !has(DH0)) {
        b"DH0:s/"
    } else {
        b"BOOT:s/"
    }
}

/// Writes `text` with every assign at the start of a word (outside double
/// quotes) turned into its place; returns the new length, or None when
/// there was none (or the line would be too long).
fn expand_assigns(text: &str, out: &mut [u8; 256]) -> Option<usize> {
    let b = text.as_bytes();
    let (mut i, mut n, mut found, mut quoted) = (0, 0, false, false);
    while i < b.len() {
        if b[i] == b'"' {
            quoted = !quoted;
        }
        let word_start = !quoted && (i == 0 || matches!(b[i - 1], b' ' | b'>' | b'='));
        let mut hit: Option<(usize, &[u8])> = None;
        if word_start {
            let rest = &b[i..];
            for (name, place, _, _) in ASSIGNS {
                if rest.len() >= name.len() && rest[..name.len()].eq_ignore_ascii_case(name) {
                    hit = Some((name.len(), place));
                    break;
                }
            }
            if hit.is_none() && rest.len() >= 2 && rest[..2].eq_ignore_ascii_case(b"t:") {
                hit = Some((2, T_PLACE));
            }
            if hit.is_none() && rest.len() >= 2 && rest[..2].eq_ignore_ascii_case(b"s:") {
                let file_end = rest[2..].iter().position(|c| *c == b' ' || *c == b'"').map_or(rest.len(), |p| p + 2);
                hit = Some((2, s_place(&rest[2..file_end])));
            }
        }
        if let Some((skip, place)) = hit {
            if n + place.len() > out.len() {
                return None;
            }
            out[n..n + place.len()].copy_from_slice(place);
            n += place.len();
            i += skip;
            found = true;
        } else {
            if n == out.len() {
                return None;
            }
            out[n] = b[i];
            n += 1;
            i += 1;
        }
    }
    found.then_some(n)
}

/// How old (hours) a file in `TEMP:` may get: `TEMPHOURS` in ENV:, else 24.
fn temp_hours() -> u64 {
    var_value(b"TEMPHOURS").and_then(|v| core::str::from_utf8(v).ok()?.trim().parse().ok()).unwrap_or(24)
}

/// Deletes the files in `RAM:t/` and `DH0:t/`: all of them, or only those
/// older than `temp_hours()`. No copy goes to the Bin. Returns how many.
fn sweep_temp(all: bool) -> usize {
    let now = neo_rt::clock();
    let max_age = temp_hours() * 3600;
    let mut gone = 0;
    for v in [RAM, DH0] {
        let dir = VOLUMES[v].1;
        if !writable(dir) {
            continue;
        }
        // Each delete changes the list, so look again from the start.
        'again: for _ in 0..2000 {
            let mut buf = [0u8; 100];
            let mut index = 0;
            while let Ok(n) = neo_rt::list(dir, index, &mut buf) {
                index += 1;
                let Ok(name) = core::str::from_utf8(&buf[..n.min(buf.len())]) else { continue };
                if !name.starts_with("t/") {
                    continue;
                }
                let old = match neo_rt::file_time(dir, name) {
                    Ok(t) if t > 0 && now > t => now - t > max_age,
                    _ => false,
                };
                if (all || old) && neo_rt::remove(dir, name).is_ok() {
                    gone += 1;
                    continue 'again;
                }
            }
            break;
        }
    }
    gone
}

/// TEMP: what is in TEMP: (and DH0:t/); TEMP CLEAN empties both now.
fn temp(arg: &str) {
    if arg.eq_ignore_ascii_case("clean") {
        let n = sweep_temp(true);
        println!("TEMP: is empty now ({} {} deleted).", n, plural(n, "file", "files"));
        return;
    }
    if !arg.is_empty() {
        println!("TEMP tells what is in TEMP:, TEMP CLEAN empties it now.");
        return;
    }
    let old = sweep_temp(false);
    for v in [RAM, DH0] {
        let dir = VOLUMES[v].1;
        if !present(dir) {
            continue;
        }
        let (mut files, mut bytes, mut index) = (0usize, 0u64, 0);
        let mut buf = [0u8; 100];
        while let Ok(n) = neo_rt::list(dir, index, &mut buf) {
            index += 1;
            let Ok(name) = core::str::from_utf8(&buf[..n.min(buf.len())]) else { continue };
            if name.starts_with("t/") {
                files += 1;
                bytes += neo_rt::open(dir, name).and_then(|f| close_after(f, neo_rt::file_size(f))).unwrap_or(0);
            }
        }
        if v == RAM || files > 0 {
            let place = if v == RAM { "TEMP: (RAM:t/)" } else { "DH0:t/" };
            println!("{}: {} {}, {} KiB", place, files, plural(files, "file", "files"), bytes.div_ceil(1024));
        }
    }
    if let Ok((true, free)) = neo_rt::volume_status(VOLUMES[RAM].1) {
        println!("{} {} {}", tr("RAM: ima slobodno", "RAM: has"), free >> 20, tr("MiB.", "MiB free."));
    }
    println!(
        "Cleaned: at every restart, and files older than {} hours ({} just now). SETENV SAVE TEMPHOURS <n> changes it.",
        temp_hours(),
        old
    );
}

/// The words of GRAB and RECORD: numbers in order, and DH0 for the disk.
/// Where GRAB and RECORD write: 0 TEMP:, 1 DH0:t/, 2 USB0:t/ (step 527).
fn grab_words(arg: &str) -> ([u64; 2], usize, u64) {
    // No place named: GRAB TO's choice, or the first of USB0:, DH0:,
    // TEMP: that can be written (the owner, 18 December 2026).
    let (mut nums, mut count, mut disk) = ([0u64; 2], 0, 3);
    for w in arg.split(' ').filter(|w| !w.is_empty()) {
        if w.trim_end_matches(':').eq_ignore_ascii_case("temp") || w.eq_ignore_ascii_case("t:") {
            disk = 0;
        } else if w.trim_end_matches(':').eq_ignore_ascii_case("dh0") {
            disk = 1;
        } else if w.trim_end_matches(':').eq_ignore_ascii_case("usb0") {
            disk = 2;
        } else if let (Ok(n), true) = (w.parse::<u64>(), count < 2) {
            nums[count] = n;
            count += 1;
        }
    }
    (nums, count, disk)
}

fn grab_error(e: Error, disk: u64) {
    match e {
        Error::NotFound => {
            println!("{}", tr("Nema ekrana koji bi se snimio.", "There is no screen to take a picture of."))
        }
        Error::Denied if disk == 2 => println!("USB0: cannot be written (no stick, or it is write-protected)."),
        Error::Denied if disk == 1 => println!("DH0: cannot be written; leave out DH0 to use TEMP:."),
        Error::Denied => println!(
            "{}",
            tr("Snimanje već traje: RECORD STOP ga završava.", "A recording is running already: RECORD STOP ends it.")
        ),
        Error::BadHandle => println!("Only Neo DOS on the console may take pictures of the screen."),
        _ => println!(
            "{}",
            tr(
                "Nema mesta za sliku: TEMP CLEAN, ili kraći RECORD.",
                "No room for the picture: TEMP CLEAN, or a shorter RECORD."
            )
        ),
    }
}

/// GRAB [BMP] [TEMP|DH0|USB0]: one picture of the screen (step 520);
/// GRAB TO <place> keeps where pictures go (also Win+Shift+P).
fn grab(arg: &str) {
    sweep_temp(false);
    let first = arg.split(' ').next().unwrap_or("");
    if first.eq_ignore_ascii_case("to") || first.eq_ignore_ascii_case("u") {
        let (_, _, disk) = grab_words(&arg[first.len()..]);
        let _ = neo_rt::grab(KEYBOARD, 5, disk);
        let name = ["temp", "dh0", "usb0", "auto"][disk as usize];
        let mut line = [0u8; 40];
        let n = {
            let s = b"save grabto ";
            line[..s.len()].copy_from_slice(s);
            line[s.len()..s.len() + name.len()].copy_from_slice(name.as_bytes());
            s.len() + name.len()
        };
        setenv(core::str::from_utf8(&line[..n]).unwrap_or(""));
        println!(
            "{} {}. {}",
            tr("Slike ekrana idu na", "Screen pictures go to"),
            [
                "TEMP:",
                "DH0:t/",
                "USB0:t/",
                tr("stik, pa disk, pa TEMP:", "the stick, else the disk, else TEMP:").as_str()
            ][disk as usize],
            tr(
                "Win+Shift+P slika, Win+Shift+R snima 60 s (opet: stani).",
                "Win+Shift+P a picture, Win+Shift+R records 60 s (again: stop)."
            )
        );
        return;
    }
    let (_, _, disk) = grab_words(arg);
    let bmp = arg.split(' ').any(|w| w.eq_ignore_ascii_case("bmp"));
    let op = if bmp { 6 } else { neo_rt::GRAB_PICTURE };
    match neo_rt::grab(KEYBOARD, op, disk) {
        Ok(n) => {
            let place = ["TEMP:", "DH0:t/", "USB0:t/"][(n >> 32) as usize % 3];
            println!(
                "{} {}grab-{:03}.{}",
                tr("Ekran je snimljen u", "The screen is in"),
                place,
                n & 0xFFFF_FFFF,
                if bmp { "bmp" } else { "qoi" }
            );
        }
        Err(e) => grab_error(e, disk),
    }
}

/// RECORD <seconds> [fps] [DH0], RECORD STOP, RECORD (steps 521 and 522).
fn record(arg: &str) {
    let status = || neo_rt::grab(KEYBOARD, neo_rt::GRAB_STATUS, 0).unwrap_or(0);
    if arg.eq_ignore_ascii_case("stop") {
        let frames = neo_rt::grab(KEYBOARD, neo_rt::GRAB_STOP, 0).unwrap_or(0);
        let take = status() >> 32 & 0xFF;
        println!("Stopped after {} {} (take {:02}).", frames, plural(frames as usize, "picture", "pictures"), take);
        return;
    }
    let (nums, count, disk) = grab_words(arg);
    if count == 0 {
        let s = status();
        let (frames, take, fps, why) = (s & 0xFFFF_FFFF, s >> 32 & 0xFF, s >> 40 & 0xFF, s >> 48 & 0xFF);
        if s >> 63 == 1 {
            println!("Recording take {:02}: {} pictures so far, {} a second.", take, frames, fps);
        } else if frames > 0 {
            let why = match why {
                1 => " (the volume was full)",
                2 => " (the screen went away)",
                _ => "",
            };
            println!("Take {:02} has {} pictures, t/rec-{:02}-*.qoi{}.", take, frames, take, why);
            // How fast this computer really took them (the owner asked,
            // 3.12.2026): the time from the first picture to the last.
            let ms = neo_rt::grab(KEYBOARD, neo_rt::GRAB_ELAPSED, 0).unwrap_or(0);
            if frames > 1 && ms > 0 {
                let rate10 = (frames - 1) * 10_000 / ms;
                println!(
                    "They took {}.{} s: {}.{} pictures a second (asked for {}).",
                    ms / 1000,
                    ms % 1000 / 100,
                    rate10 / 10,
                    rate10 % 10,
                    fps
                );
            }
        }
        println!("RECORD <seconds> [pictures a second, 1-10, 5] [DH0|USB0] records the screen; RECORD STOP.");
        return;
    }
    sweep_temp(false);
    let seconds = nums[0].clamp(1, 600);
    let fps = if count > 1 { nums[1].clamp(1, 10) } else { 5 };
    let plan = fps | seconds << 8 | disk << 24;
    match neo_rt::grab(KEYBOARD, neo_rt::GRAB_RECORD, plan) {
        Ok(take) => {
            let place = ["TEMP:", "DH0:t/", "USB0:t/", "USB0:t/ | DH0:t/ | TEMP:"][disk as usize];
            println!(
                "Recording {} s, {} pictures a second, into {}rec-{:02}-NNNN.qoi. RECORD STOP ends it sooner.",
                seconds, fps, place, take
            );
        }
        Err(e) => grab_error(e, disk),
    }
}

/// ASSIGN: the names that stand for a place (steps 523 to 525; the
/// owner's report of 3.12.2026 looked for `T:` there), and since step 655
/// the whole AmigaOS-like layout: `C:`, `S:`, `L:`, `LIBS:`, `DEVS:`,
/// `SYS:`, and the folders Prefs, Tools and Expansion. Inspired by: ASSIGN
/// in AmigaDOS (Amiga, 1985) and the Workbench 1.3 to 3.1 disk layout.
fn assign() {
    println!("{}", tr("Diskovi:", "Volumes:"));
    for (name, dir) in VOLUMES {
        if present(dir) {
            println!("  {}", Volume(name));
        }
    }
    println!("{}", tr("Dodele (ASSIGN, kao na Amigi):", "Assigns (as on the Amiga):"));
    // The order an Amiga user knows: SYS:, C:, S:, L:, LIBS:, DEVS:, then the rest.
    let order: [&[u8]; 13] = [
        b"SYS:",
        b"C:",
        b"L:",
        b"LIBS:",
        b"DEVS:",
        b"FONTS:",
        b"PREFS:",
        b"TOOLS:",
        b"EXPANSION:",
        b"TEMP:",
        b"SAMPLES:",
        b"SOUNDS:",
        b"PROGDATA:",
    ];
    for (k, want) in order.iter().enumerate() {
        let Some((name, place, en, srb)) = ASSIGNS.iter().find(|a| a.0 == *want) else { continue };
        println!(
            "  {:<11}{:<17}{}",
            core::str::from_utf8(name).unwrap_or("?"),
            core::str::from_utf8(place).unwrap_or("?"),
            tr(srb, en)
        );
        if k == 1 {
            let both = if present(VOLUMES[DH0].1) { "DH0:s/ + BOOT:s/" } else { "BOOT:s/" };
            println!("  {:<11}{:<17}{}", "S:", both, tr("skripte (Startup-Sequence)", "scripts (Startup-Sequence)"));
        }
    }
    println!(
        "  {:<11}{:<17}{}",
        "T:",
        "RAM:t/",
        tr("isto što i TEMP: (prazno posle restarta)", "the same as TEMP: (empty after every restart)")
    );
    if present(VOLUMES[DH0].1) {
        println!(
            "  {:<11}{:<17}{}",
            "ENVARC:",
            "DH0:envarc/",
            tr("tvoja sačuvana podešavanja", "your kept settings, protected")
        );
    }
    println!(
        "{}",
        tr(
            "TEMP: čisti fajlove starije od TEMPHOURS sati. DIR C: pokazuje programe, TYPE S:startup-sequence skriptu.",
            "TEMP: cleans files older than TEMPHOURS hours. DIR C: shows the programs, TYPE S:startup-sequence the script."
        )
    );
}

/// TEMPHOURS [n]: how old a file in TEMP: may get before it is cleaned
/// away; with a number, keeps it in ENVARC: (as SETENV SAVE TEMPHOURS n).
fn temphours(arg: &str) {
    if arg.is_empty() {
        println!("TEMP: keeps files {} hours. TEMPHOURS <n> changes it (kept in ENVARC:).", temp_hours());
        return;
    }
    match arg.trim().parse::<u64>() {
        Ok(1..=8760) => {
            let mut line = [0u8; 40];
            let text = b"SAVE TEMPHOURS ";
            line[..text.len()].copy_from_slice(text);
            let mut n = text.len();
            for &d in arg.trim().as_bytes() {
                line[n] = d;
                n += 1;
            }
            setenv(core::str::from_utf8(&line[..n]).unwrap_or(""));
        }
        _ => println!("TEMPHOURS takes hours from 1 to 8760 (a year)."),
    }
}

/// A script line without its comment: `;` after a space, outside double
/// quotes, starts a comment to the end of the line (as in AmigaDOS scripts).
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut prev_space = true;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted && prev_space => return &line[..i],
            _ => {}
        }
        prev_space = c == ' ' || c == '\t';
    }
    line
}

/// "<word> <arg>" in a small buffer, for commands that are words of
/// another (UNPACK is ZIP UNPACK).
fn join_words(word: &str, arg: &str) -> Txt {
    let mut t = Txt::new();
    t.push(word);
    t.push(" ");
    t.push(arg);
    t
}

/// The first word of `arg` is one of `words` (any case).
fn first_word_is(arg: &str, words: &[&str]) -> bool {
    let w = arg.split_whitespace().next().unwrap_or("");
    words.iter().any(|x| w.eq_ignore_ascii_case(x))
}

/// MANUAL and LEARN (steps 735 and 737): the programs that have them so far.
fn manual_or_learn(shell: &mut Shell, arg: &str, learn: bool) {
    let (prog, rest) = arg.trim().split_once(' ').unwrap_or((arg.trim(), ""));
    if prog.eq_ignore_ascii_case("quill") || prog.eq_ignore_ascii_case("pero") {
        if learn {
            quillhelp::learn(shell, rest);
        } else {
            quillhelp::manual();
        }
        return;
    }
    if prog.eq_ignore_ascii_case("film") || prog.eq_ignore_ascii_case("neofilm") {
        if learn {
            neofilm::learn();
        } else {
            neofilm::manual();
        }
        return;
    }
    if prog.eq_ignore_ascii_case("gramophone")
        || prog.eq_ignore_ascii_case("gramofon")
        || prog.eq_ignore_ascii_case("soundbox")
    {
        if learn {
            gramwin::learn();
        } else {
            gramwin::manual();
        }
        return;
    }
    if prog.eq_ignore_ascii_case("production") || prog.eq_ignore_ascii_case("produkcija") {
        if learn {
            production::learn();
        } else {
            production::manual();
        }
        return;
    }
    if ["snaps", "snimke", "snimci"].iter().any(|w| prog.eq_ignore_ascii_case(w)) {
        if learn {
            snapwin::learn();
        } else {
            snapwin::manual();
        }
        return;
    }
    if ["catch", "catcher", "uhvati"].iter().any(|w| prog.eq_ignore_ascii_case(w)) {
        if learn {
            catcher::learn();
        } else {
            catcher::manual();
        }
        return;
    }
    if prog.eq_ignore_ascii_case("soundfont") || prog.eq_ignore_ascii_case("zvucnifont") {
        if learn {
            soundedit::learn();
        } else {
            soundedit::manual();
        }
        return;
    }
    if prog.eq_ignore_ascii_case("room") || prog.eq_ignore_ascii_case("soba") {
        if learn {
            room::learn();
        } else {
            room::manual();
        }
        return;
    }
    if prog.is_empty() && learn {
        tutwin::list();
        return;
    }
    if prog.is_empty() {
        println!(
            "{}",
                tr(
                    "PRIRUCNIK <program>: poglavlje. Imaju ga: PERO, SOBA, FILM, SOUNDBOX, PRODUKCIJA, CATCHER, SNAPS, ZVUCNIFONT.",
                    "MANUAL <program>: the chapter. Have one: QUILL, ROOM, FILM, SOUNDBOX, PRODUCTION, CATCHER, SNAPS, SOUNDFONT.",
                )
        );
        return;
    }
    // Every lesson of the window can be read here too.
    if learn && tutwin::say(prog) {
        return;
    }
    println!(
        "{} {} {}",
        tr("Za", "No"),
        prog,
        if learn {
            tr("još nema lekcije (stiže u rundi tog programa).", "lesson yet (it comes in that program's round).")
        } else {
            tr("još nema poglavlja (stiže u rundi tog programa).", "chapter yet (it comes in that program's round).")
        }
    );
}
