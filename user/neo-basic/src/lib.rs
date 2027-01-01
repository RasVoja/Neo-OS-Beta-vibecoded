//! neo-basic.library (alias neobasic.library): Neo BASIC inside any
//! program, so every program can have macros (step 865, docs/WIZARDS.md).
//!
//! A small, friendly BASIC: `PRINT`, `LET` (or just `A = 1`), `IF … THEN`,
//! `GOTO`, `GOSUB`/`RETURN`, `FOR … TO … STEP`/`NEXT`, `END`, `REM` and
//! `'`, numbers and text (`A`, `A$`), `+ - * / MOD`, comparisons, `AND`,
//! `OR`, `NOT`, `LEN( )`, `ABS( )`, `STR$( )`, `CHR$( )`; `:` between
//! statements; line numbers when you want them. And two words of Neo:
//! `DOS "command"` runs a Neo DOS command, `LUX "program action words"`
//! calls an action a program declares (neo-lux.library).
//!
//! The program that carries it gives a `Host`: where PRINT writes and who
//! runs DOS and LUX. No memory allocator, no state outside one `Basic`.
//!
//! Library-shaped (option C): a static crate now, `LIBS:neo-basic.library`
//! after Genode.
//!
//! Inspired by: rexxsyslib.library (ARexx, William Hawes, Amiga, 1987),
//! Visual Basic for Applications (Microsoft, 1993), Sinclair SuperBASIC
//! (QL, 1984), BBC BASIC (Acorn, 1981).

#![no_std]

mod files;

pub const NAME: &str = "neo-basic.library";
pub const ALIAS: &str = "neobasic.library";
pub const VERSION: &str = "0.1";

/// What the program carrying Neo BASIC gives it.
pub trait Host {
    fn print(&mut self, text: &str);
    /// `DOS "…"`: runs a Neo DOS command; returns its result code.
    fn dos(&mut self, command: &str) -> i64;
    /// `LUX "…"`: calls a program's action.
    fn lux(&mut self, words: &str) -> i64;
    /// `ADDRESS QUILL "…"` (step 1666): a command for a program's port. 0,
    /// negative when no such port is known, positive when the program does
    /// not take the command.
    fn address(&mut self, _port: &str, _words: &str) -> i64 {
        -1
    }
    /// Step 261: the local wall clock, seconds since 1 January 1970 (the
    /// user's time zone already added), for `DATE`, `DATE$`, `DAY$` and
    /// `TIME$`. 0 when the program carrying Neo BASIC has no clock.
    fn now(&mut self) -> u64 {
        0
    }
    /// Step 1327: an object of neo-ui.library (Neo BOOPSI) for
    /// `NEWOBJECT`, `SETATTR`, `GETATTR` and `NOTIFY`. `op` is one of the
    /// `UI_*` numbers, `n` its numbers and `words` its names (a class, an
    /// attribute, or a text to set); [`UI_NONE`] where the program carrying
    /// Neo BASIC has no window objects.
    fn ui(&mut self, _op: u8, _n: [i64; 4], _words: &str) -> i64 {
        UI_NONE
    }
    /// `SOUND$("rate")` (step 1530): what the sound card plays: `rate`,
    /// `bits`, `quality`, `card`; written into `out`, its length back.
    fn sound(&mut self, _word: &str, _out: &mut [u8]) -> usize {
        0
    }
    /// `SYNONYM$("word")` (step 1664): English words of the same meaning,
    /// commas between, written into `out`; their length.
    fn synonyms(&mut self, _word: &str, _out: &mut [u8]) -> usize {
        0
    }
    /// `FILTERS$()` (step 1667): the endings of the documents Quill reads,
    /// `+` after those it writes too.
    fn formats(&mut self, _out: &mut [u8]) -> usize {
        0
    }
    /// `BEEP ms[, hz]` (step 264): a tone; nothing where there is no sound.
    fn beep(&mut self, _ms: i64, _hz: i64) {}
    /// Step 260: reads `path` (a Neo DOS path) from byte `offset` into
    /// `buf`: bytes read, or a negative `FILE_*` code.
    fn file_read(&mut self, _path: &str, _offset: u64, _buf: &mut [u8]) -> i64 {
        FILE_NOT_FOUND
    }
    /// Step 260: the size of `path` in bytes, or a negative `FILE_*` code.
    fn file_size(&mut self, _path: &str) -> i64 {
        FILE_NOT_FOUND
    }
    /// Step 260: writes `data` as `path`, after what it holds when
    /// `append`, or in place of it. 0, or a negative `FILE_*` code.
    fn file_write(&mut self, _path: &str, _data: &[u8], _append: bool) -> i64 {
        FILE_DENIED
    }
    /// Step 260: deletes `path`. 0, or a negative `FILE_*` code.
    fn file_delete(&mut self, _path: &str) -> i64 {
        FILE_NOT_FOUND
    }
    /// Step 260: one line typed by the user (for `INPUT`), without its
    /// newline: its length, or negative when there is no keyboard.
    fn read_line(&mut self, _buf: &mut [u8]) -> i64 {
        -1
    }
    /// Step 260 (B19, B24): the name of file number `index` on the volume
    /// of `volume` ("RAM:", or "" for the current one), without the
    /// volume, into `buf`: its length, or negative past the last file.
    fn file_list(&mut self, _volume: &str, _index: u64, _buf: &mut [u8]) -> i64 {
        -1
    }
    /// Step 260 (B21): when `path` was written, in seconds since 1970; 0
    /// or negative when that is not known.
    fn file_time(&mut self, _path: &str) -> i64 {
        0
    }
}

/// Step 260: what a `Host` file call answers when it fails.
/// Step 1327, [`Host::ui`]: `NEWOBJECT(class$[, parent])`: n[0] the parent
/// or -1; the new object's number.
pub const UI_NEW: u8 = 0;
/// `SETATTR id, attr$, value`: n[0] id, n[1] value; the value kept.
pub const UI_SET: u8 = 1;
/// `GETATTR(id, attr$)`: n[0] id; the value.
pub const UI_GET: u8 = 2;
/// `NOTIFY src, attr$, [when,] dst, attr$[, value]`: n = src, when (or
/// i64::MIN for any change), dst, value (or i64::MIN for the triggering
/// value); `words` the two attributes, a space between. 0 when done.
pub const UI_NOTIFY: u8 = 3;
/// `SETATTR id, "text", text$`: n[0] id, `words` the text. 0 when done.
pub const UI_TEXT: u8 = 4;
/// What [`Host::ui`] gives where there is no such object or no window.
pub const UI_NONE: i64 = i64::MIN;

pub const FILE_NOT_FOUND: i64 = -1;
pub const FILE_DENIED: i64 = -2;
pub const FILE_FULL: i64 = -3;

/// Channels #1 to #7 (#0 would be the screen, as on the QL).
const CHANNELS: usize = 8;

/// Step 260: an open channel: the file, which way it goes, where it is.
#[derive(Clone, Copy)]
struct Chan {
    path: Text,
    /// 0 closed, 1 reading, 2 writing, 3 a folder's names (step 260).
    mode: u8,
    pos: u64,
    size: u64,
}

const STR_MAX: usize = 80;
const LINES: usize = 200;
/// Step 258 (B12): how many variable names a program may have, and how
/// long a name may be in bytes.
const NAMES: usize = 64;
const NAME_MAX: usize = 24;
/// Step 258 (B9): arrays: how many per program, and room for all their
/// numbers and texts together.
const ARRAYS: usize = 16;
const ANUMS: usize = 2048;
const ATEXTS: usize = 128;
/// Step 258: room for the arguments of every call running at once.
const ARGV: usize = 8 * (CALLS + 1);

/// A byte that may be in a name: letters, digits, `_` and the bytes of
/// letters such as č, ć, đ, š, ž and Cyrillic.
/// Step 258 (B3): which arguments of a call are variables passed by
/// reference.
type Refs = [Option<(usize, bool)>; 8];
type Par = (usize, [(usize, bool); 8], Refs);

fn name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// Step 258: how deep procedures may call procedures.
const CALLS: usize = 8;
/// Step 258: what an END inside a procedure turns into on its way out.
const ENDED: &str = "END";
/// Statements a run may take (so a loop that never ends stops).
pub const STEPS: u32 = 200_000;

#[derive(Clone, Copy)]
struct Text {
    b: [u8; STR_MAX],
    n: usize,
}

impl Text {
    const fn new() -> Text {
        Text { b: [0; STR_MAX], n: 0 }
    }
    fn push(&mut self, s: &[u8]) {
        let k = s.len().min(STR_MAX - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s[..k]);
        self.n += k;
    }
    fn as_str(&self) -> &str {
        let mut n = self.n;
        while n > 0 && core::str::from_utf8(&self.b[..n]).is_err() {
            n -= 1;
        }
        core::str::from_utf8(&self.b[..n]).unwrap_or("")
    }
}

#[derive(Clone, Copy)]
enum Val {
    Num(i64),
    Str(Text),
}

/// Why a program stopped with an error, and in which line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error {
    pub what: &'static str,
    /// The line's number (its own, or its place counted from 1).
    pub line: u32,
}

impl Error {
    /// Step 259 (B18): what went wrong in plain words, and what to try,
    /// for HELP after an error.
    pub fn explain(&self, serbian: bool) -> &'static str {
        let (sr, en) = match self.what {
            "syntax error" => (
                "Neo BASIC ne razume ovaj deo. Proveri zareze, zagrade i navodnike.",
                "Neo BASIC does not understand this part. Check commas, brackets and quotes.",
            ),
            "type mismatch" => (
                "Broj i tekst su pomešani. Tekst ide u promenljive sa $ na kraju (ime$).",
                "A number and a text are mixed up. Texts go in variables ending in $ (name$).",
            ),
            "no such port" => (
                "ADDRESS šalje naredbu programu koji je zna: za sada ADDRESS QUILL \"bold\".",
                "ADDRESS sends a command to a program that takes them: ADDRESS QUILL \"bold\" for now.",
            ),
            "the program refused it" => (
                "Program ne zna tu naredbu, ili ih već previše čeka. Snimi makro u Peru i pogledaj kako se pišu.",
                "The program does not know that command, or too many wait. Record a macro in Quill to see how they look.",
            ),
            "division by zero" => (
                "Deliš nulom. Proveri pre deljenja: IF b <> 0 THEN ...",
                "You divide by zero. Check first: IF b <> 0 THEN ...",
            ),
            "no such line" => (
                "GOTO, GOSUB ili RESTORE traže red ili @oznaku koje nema.",
                "GOTO, GOSUB or RESTORE look for a line or @label that is not there.",
            ),
            "NEXT without FOR" => ("Ovaj NEXT nema svoj FOR iznad.", "This NEXT has no FOR above it."),
            "RETURN without GOSUB" => (
                "RETURN bez GOSUB-a: možda nedostaje END pre potprograma.",
                "RETURN without GOSUB: perhaps an END is missing before the subroutine.",
            ),
            "not found" => ("Nema tog fajla. DIR pokazuje šta postoji.", "No such file. DIR shows what is there."),
            "out of range" => (
                "Indeks je van niza. DIM a(10) daje mesta od 0 do 10.",
                "The index is outside the array. DIM a(10) gives places 0 to 10.",
            ),
            "too many steps" => (
                "Program se vrti predugo; možda petlji fali izlaz.",
                "The program runs too long; perhaps a loop has no way out.",
            ),
            "block without end" => (
                "Blok nema kraj: END IF, WEND, LOOP, END REPEAT, END DEF ili END WHEN.",
                "A block has no end: END IF, WEND, LOOP, END REPEAT, END DEF or END WHEN.",
            ),
            _ => ("Pogledaj označeni deo reda.", "Look at the marked part of the line."),
        };
        if serbian {
            sr
        } else {
            en
        }
    }

    /// The error in Serbian (the English is `what`).
    pub fn serbian(&self) -> &'static str {
        match self.what {
            "syntax error" => "greška u pisanju",
            "no such port" => "nema tog priključka",
            "the program refused it" => "program to nije prihvatio",
            "type mismatch" => "broj i tekst se ne slažu",
            "division by zero" => "deljenje nulom",
            "no such line" => "nema tog reda",
            "RETURN without GOSUB" => "RETURN bez GOSUB",
            "NEXT without FOR" => "NEXT bez FOR",
            "too deep" => "previše ugnežđeno",
            "program too long" => "program je predug",
            "too many steps" => "previše koraka (petlja bez kraja?)",
            "RESUME without an error" => "RESUME bez greške",
            "bad argument" => "loš argument",
            "not found" => "nema tog fajla",
            "already exists" => "fajl već postoji",
            "no DIM" => "niz nije napravljen (DIM)",
            "channel not open" => "kanal nije otvoren",
            "bad channel" => "loš kanal (od #1 do #7)",
            "end of file" => "kraj fajla",
            "not allowed" => "nije dozvoljeno (disk samo za čitanje?)",
            "disk full" => "disk je pun",
            "no keyboard" => "nema tastature za INPUT",
            "block without end" => "blok bez kraja (END IF, WEND, LOOP...)",
            "EXIT outside a loop" => "EXIT van petlje",
            "loop end without start" => "kraj petlje bez početka",
            "name too long" => "predugo ime promenljive",
            "too many names" => "previše promenljivih",
            "out of DATA" => "nema više DATA podataka",
            "out of range" => "indeks van opsega",
            "out of memory" => "nema mesta za niz",
            _ => "greška",
        }
    }
}

type R<T> = Result<T, &'static str>;

/// One Neo BASIC machine: the program's lines and its variables.
pub struct Basic<'p> {
    src: &'p [u8],
    lines: [(u32, usize, usize); LINES],
    count: usize,
    /// Step 258 (B12): variables by their whole name, any length up to
    /// NAME_MAX bytes, Serbian letters too (`brojač`, `površina_kuće`).
    names: [([u8; NAME_MAX], u8, bool); NAMES],
    nnames: usize,
    nums: [i64; NAMES],
    strs: [Text; NAMES],
    /// FOR loops: variable, end, step, line and position of the body, and
    /// (step 258, B6) where the next range of its list starts (0: none).
    fors: [(usize, i64, i64, usize, usize, usize); 8],
    nfor: usize,
    subs: [(usize, usize); 16],
    /// Step 258: open WHILE, REPEAT and DO loops: (kind, name, line index
    /// and position of the loop's first statement).
    loops: [(u8, u32, usize, usize); 8],
    nloop: usize,
    /// Step 258: SELect ON clauses running (how many are open).
    selects: usize,
    /// Step 258: procedure and function calls: how deep, and for each
    /// call the GOSUB, saved-variable, FOR, loop and SELECT depths at its
    /// start.
    depth: usize,
    calls: [(usize, usize, usize, usize, usize); CALLS],
    /// Step 258 (B3): for each running call, its parameters (how many,
    /// which variables) and the caller's variables passed by reference,
    /// for PARTYP, PARUSE, PARNAM$ and PARSTR$.
    pars: [Par; CALLS],
    /// Arguments being passed, and the by-reference values coming back.
    argv: [Val; ARGV],
    nargv: usize,
    back: [Val; 8],
    /// Variables a call's parameters and LOCAL hide, to give back.
    saved: [(usize, bool, Val); 32],
    nsaved: usize,
    nsub: usize,
    pub steps: u32,
    /// Step 259: ON ERROR GOTO's line index, the last error's number and
    /// line, where it happened (for RESUME), and whether a handler runs.
    on_error: Option<(usize, usize)>,
    /// Where the error that stopped the program happened (line index,
    /// statement start), for HELP (step 259, B18).
    fail: Option<(usize, usize)>,
    err: (i64, u32),
    err_at: (usize, usize),
    in_handler: bool,
    /// Step 261: thousands and decimal marks for PRINT_USING and the FDEC$
    /// family. English `1,234.50` until the carrier asks for Serbian.
    marks: Marks,
    /// Step 261: DATE$ and DAY$ in Serbian words.
    serbian: bool,
    /// The clock, read once per expression that asks (Host::now).
    now: u64,
    /// Step 260: channels #1 to #7.
    chans: [Chan; CHANNELS],
    /// Step 258 (B13): where READ takes its next DATA item: line index,
    /// position, and whether that is inside a DATA list. None: from the
    /// program's start.
    data: Option<(usize, usize, bool)>,
    /// Step 260 (B23, B27): the DATA_USE, PROG_USE and DEST_USE folders,
    /// and an NFS_USE name with its place. Kept between programs.
    dirs: [Text; 3],
    alias: (Text, Text),
    /// Step 258 (B9): arrays made with DIM: (variable, text or not, where
    /// its elements start, first and second size; 0 when it has one).
    arrs: [(usize, bool, usize, usize, usize); ARRAYS],
    narrs: usize,
    anums: [i64; ANUMS],
    nanums: usize,
    atexts: [Text; ATEXTS],
    natexts: usize,
}

impl<'p> Basic<'p> {
    /// Loads a program: lines, numbered or not (`10 PRINT 1` or `PRINT 1`).
    /// An empty machine with no program, for a carrier that keeps the
    /// machine in static memory and loads programs with `load` (Neo DOS:
    /// a machine is too big for a program's 64 KiB stack, step 258).
    pub const fn empty() -> Basic<'p> {
        Basic {
            src: &[],
            lines: [(0, 0, 0); LINES],
            count: 0,
            names: [([0; NAME_MAX], 0, false); NAMES],
            nnames: 0,
            nums: [0; NAMES],
            strs: [Text::new(); NAMES],
            fors: [(0, 0, 0, 0, 0, 0); 8],
            nfor: 0,
            subs: [(0, 0); 16],
            loops: [(0, 0, 0, 0); 8],
            nloop: 0,
            selects: 0,
            depth: 0,
            calls: [(0, 0, 0, 0, 0); CALLS],
            pars: [(0, [(0, false); 8], [None; 8]); CALLS],
            argv: [Val::Num(0); ARGV],
            nargv: 0,
            back: [Val::Num(0); 8],
            saved: [(0, false, Val::Num(0)); 32],
            nsaved: 0,
            nsub: 0,
            steps: 0,
            on_error: None,
            fail: None,
            err: (0, 0),
            err_at: (0, 0),
            in_handler: false,
            marks: Marks::ENGLISH,
            serbian: false,
            now: 0,
            chans: [Chan { path: Text::new(), mode: 0, pos: 0, size: 0 }; CHANNELS],
            data: None,
            dirs: [Text::new(); 3],
            alias: (Text::new(), Text::new()),
            arrs: [(0, false, 0, 0, 0); ARRAYS],
            narrs: 0,
            anums: [0; ANUMS],
            nanums: 0,
            atexts: [Text::new(); ATEXTS],
            natexts: 0,
        }
    }

    /// Loads a program: lines, numbered or not (`10 PRINT 1` or `PRINT 1`).
    pub fn new(program: &'p str) -> Result<Basic<'p>, Error> {
        let mut b = Basic::empty();
        b.load(program)?;
        Ok(b)
    }

    /// Puts `program` into this machine, forgetting everything before it
    /// (variables, channels, loops), in place.
    pub fn load(&mut self, program: &'p str) -> Result<(), Error> {
        let b = self;
        b.src = program.as_bytes();
        b.count = 0;
        b.nnames = 0;
        b.nums.fill(0);
        b.strs.iter_mut().for_each(|t| t.n = 0);
        (b.nfor, b.nsub, b.nloop, b.selects, b.depth, b.nsaved, b.steps) = (0, 0, 0, 0, 0, 0, 0);
        (b.on_error, b.data) = (None, None);
        (b.narrs, b.nanums, b.natexts, b.nargv) = (0, 0, 0, 0);
        (b.err, b.err_at, b.in_handler) = ((0, 0), (0, 0), false);
        b.chans.iter_mut().for_each(|c| c.mode = 0);
        let mut at = 0;
        for raw in program.split('\n') {
            let start = at;
            at += raw.len() + 1;
            let line = raw.trim_end_matches('\r');
            let trimmed = line.trim_start();
            if trimmed.is_empty() {
                continue;
            }
            if b.count == LINES {
                return Err(Error { what: "program too long", line: b.count as u32 });
            }
            let lead = line.len() - trimmed.len();
            let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
            let (number, body) = if digits > 0 {
                (trimmed[..digits].parse().unwrap_or(0), start + lead + digits)
            } else {
                (b.count as u32 + 1, start + lead)
            };
            b.lines[b.count] = (number, body, start + line.len());
            b.count += 1;
        }
        Ok(())
    }

    /// Step 261: numbers written the Serbian way (`1.234,50`) or the
    /// English way (`1,234.50`). The carrier sets it from the user's
    /// language, so a program never spells the marks itself.
    pub fn serbian_numbers(&mut self, on: bool) {
        self.marks = if on { Marks::SERBIAN } else { Marks::ENGLISH };
    }

    /// Step 261: Serbian for everything language-dependent: the number
    /// marks and the words of `DATE$` and `DAY$`.
    pub fn serbian(&mut self, on: bool) {
        self.serbian_numbers(on);
        self.serbian = on;
    }

    /// Step 259 (B18): where the last run stopped with an error: the line's
    /// number (0 when it has none), its text (without the number), and which characters of it
    /// the failing statement takes (from, how many), for HELP to mark.
    pub fn failed_at(&self) -> Option<(u32, &'p str, usize, usize)> {
        let (li, pos) = self.fail?;
        if li >= self.count {
            return None;
        }
        let (number, start, end) = self.lines[li];
        // 0 for a line written without a number (its number is its place).
        let mut b = start;
        while b > 0 && (self.src[b - 1] == b' ' || self.src[b - 1] == b'\t') {
            b -= 1;
        }
        let number = if b > 0 && self.src[b - 1].is_ascii_digit() { number } else { 0 };
        let start = self.ws(start, end);
        let src: &'p [u8] = self.src;
        let text = core::str::from_utf8(&src[start..end]).ok()?;
        let p = self.ws(pos.max(start), end);
        let e = self.stmt_end(li, p).max(p);
        let from = core::str::from_utf8(&src[start..p]).map_or(0, |t| t.chars().count());
        let len = core::str::from_utf8(&src[p..e]).map_or(1, |t| t.trim_end().chars().count().max(1));
        Some((number, text, from, len))
    }

    /// Runs the program to its end.
    pub fn run(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let pos = if self.count > 0 { self.lines[0].1 } else { 0 };
        self.fail = None;
        self.exec(host, 0, pos).map(|_| ())
    }

    /// Runs statements from (`li`, `pos`) until the program ends, or, in
    /// a procedure, until it returns (with its value, for a function).
    fn exec(&mut self, host: &mut dyn Host, mut li: usize, mut pos: usize) -> Result<Option<Val>, Error> {
        while li < self.count {
            self.steps += 1;
            if self.steps > STEPS {
                return Err(Error { what: "too many steps", line: self.lines[li].0 });
            }
            let end = self.lines[li].2;
            self.now = host.now();
            match self.statement(host, li, pos, end) {
                Ok(Flow::Next(p)) => {
                    let p = self.ws(p, end);
                    if p < end && self.src[p] == b':' {
                        pos = p + 1;
                    } else {
                        li += 1;
                        if li < self.count {
                            pos = self.lines[li].1;
                        }
                    }
                }
                Ok(Flow::Jump(l, p)) | Ok(Flow::Resume(l, p)) => {
                    li = l;
                    pos = p;
                }
                Ok(Flow::End) if self.depth > 0 => return Err(Error { what: ENDED, line: 0 }),
                Ok(Flow::End) => return Ok(None),
                Ok(Flow::Back(v)) => return Ok(v),
                Err(ENDED) if self.depth == 0 => return Ok(None),
                // Step 259: ON ERROR GOTO catches it (not inside its own
                // handler, as in BBC BASIC and QL's WHEN ERRor; and not
                // inside a procedure, whose caller's line gets the error).
                Err(what) if self.on_error.is_some() && !self.in_handler && self.depth == 0 && what != ENDED => {
                    let (h, hp) = self.on_error.unwrap_or((0, 0));
                    self.err = (err_number(what), self.lines[li].0);
                    self.err_at = (li, pos);
                    self.in_handler = true;
                    self.fail = None;
                    li = h;
                    pos = hp;
                }
                // Step 259 (B14): END WHEN gives the handled error back; it
                // keeps the line where it happened.
                Err(what) if self.in_handler && what == err_text(self.err.0) && what != ENDED => {
                    let (l, at) = self.err_at;
                    self.fail.get_or_insert((l, at));
                    return Err(Error { what, line: self.err.1 });
                }
                Err(what) => {
                    if what != ENDED {
                        self.fail.get_or_insert((li, pos));
                    }
                    return Err(Error { what, line: self.lines[li].0 });
                }
            }
        }
        Ok(None)
    }

    /// Step 258 (B10): SuperBASIC's short keywords: `def proc` for
    /// `DEFine PROCedure`, `rep` for `REPeat`... (the capitals of SHORT).
    fn kw_short(&self, p: usize, end: usize, kb: &[u8]) -> Option<usize> {
        if p >= end || kb.len() < 5 || !self.src[p].eq_ignore_ascii_case(&kb[0]) {
            return None;
        }
        let min = SHORT.iter().find(|(w, _)| w.as_bytes() == kb)?.1;
        let mut q = p;
        while q < end && self.src[q].is_ascii_alphabetic() {
            q += 1;
        }
        let l = q - p;
        let next_is_name = q < end && (name_byte(self.src[q]) || matches!(self.src[q], b'$' | b'%'));
        (l >= min && l < kb.len() && !next_is_name && self.src[p..q].eq_ignore_ascii_case(&kb[..l])).then_some(q)
    }

    fn ws(&self, mut p: usize, end: usize) -> usize {
        while p < end && (self.src[p] == b' ' || self.src[p] == b'\t') {
            p += 1;
        }
        p
    }

    /// Takes keyword `k` at `p` (any case, not followed by a letter).
    fn kw(&self, p: usize, end: usize, k: &str) -> Option<usize> {
        let p = self.ws(p, end);
        let kb = k.as_bytes();
        if p + kb.len() > end || !self.src[p..p + kb.len()].eq_ignore_ascii_case(kb) {
            return self.kw_short(p, end, kb);
        }
        let after = p + kb.len();
        if after < end && self.src[after].is_ascii_alphabetic() && kb[kb.len() - 1].is_ascii_alphabetic() {
            return None;
        }
        Some(after)
    }

    /// Step 258 (B13): where GOTO, GOSUB, THEN, RESUME and ON ERROR GOTO
    /// go: a line number, or `@name`, the line that starts with that label.
    /// (line index, position after the target).
    fn target(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(usize, usize)> {
        let q = self.ws(p, end);
        if q < end && self.src[q] == b'@' {
            let (name, r) = self.word(q + 1, end);
            let at = (0..self.count).find(|&i| {
                let (b, e) = (self.ws(self.lines[i].1, self.lines[i].2), self.lines[i].2);
                b < e && self.src[b] == b'@' && self.word(b + 1, e).0.eq_ignore_ascii_case(name)
            });
            return Ok((at.ok_or("no such line")?, r));
        }
        let (n, r) = self.expr(host, q, end)?;
        Ok((self.find_line(num(n)?)?, r))
    }

    fn find_line(&self, number: i64) -> R<usize> {
        (0..self.count).find(|&i| self.lines[i].0 as i64 == number).ok_or("no such line")
    }

    fn statement(&mut self, host: &mut dyn Host, li: usize, pos: usize, end: usize) -> R<Flow> {
        let p = self.ws(pos, end);
        if p >= end {
            return Ok(Flow::Next(p));
        }
        if self.src[p] == b'\'' || self.kw(p, end, "REM").is_some() {
            return Ok(Flow::Next(end));
        }
        // Step 261: PRINT_USING (Toolkit II) and PRINT USING (Microsoft),
        // before PRINT, which would take `_USING` for an expression.
        if let Some(q) =
            self.kw(p, end, "PRINT_USING").or_else(|| self.kw(p, end, "PRINT").and_then(|q| self.kw(q, end, "USING")))
        {
            return self.print_using(host, q, end).map(Flow::Next);
        }
        if let Some(p) = self.kw(p, end, "PRINT").or_else(|| (self.src[p] == b'?').then_some(p + 1)) {
            // Step 260: PRINT #3, ... writes to a channel.
            let q = self.ws(p, end);
            if q < end && self.src[q] == b'#' {
                return self.print_channel(host, q, end).map(Flow::Next);
            }
            return self.print(host, p, end).map(Flow::Next);
        }
        if let Some(p) = self.kw(p, end, "IF") {
            let (v, p) = self.expr(host, p, end)?;
            let p = self.kw(p, end, "THEN").ok_or("syntax error")?;
            // Step 258: IF ... THEN alone on its line opens a block that
            // ends with END IF, with an ELSE line in it when wanted.
            if self.block_then(p, end) {
                if num(v)? != 0 {
                    return Ok(Flow::Next(end));
                }
                let (l, q, k) = self.scan(li, pos, Scan::IfFalse)?;
                return Ok(self.after(l, q, k));
            }
            if num(v)? == 0 {
                // Step 258: IF c THEN a ELSE b on one line.
                return Ok(match self.else_in(p, end) {
                    Some(e) => Flow::Jump(li, e),
                    None => Flow::Next(end),
                });
            }
            // THEN 100 is GOTO 100 (THEN @start too).
            let q = self.ws(p, end);
            if q < end && (self.src[q].is_ascii_digit() || self.src[q] == b'@') {
                let (l, _) = self.target(host, q, end)?;
                return Ok(Flow::Jump(l, 0).fix(self));
            }
            return self.statement(host, li, p, end);
        }
        // Step 258 (B13): a label, `@start`, does nothing itself; a
        // statement after it on the same line (without `:`) still runs.
        if self.src[p] == b'@' {
            let (_, r) = self.word(p + 1, end);
            let r = self.ws(r, end);
            if r < end && self.src[r] != b':' {
                return self.statement(host, li, r, end);
            }
            return Ok(Flow::Next(r));
        }
        // GOTO and GOSUB take a number or a label; GO TO and GO SUB too.
        let go = |s: &Self, w: &str| s.kw(p, end, "GO").and_then(|q| s.kw(q, end, w));
        if let Some(p) = self.kw(p, end, "GOTO").or_else(|| go(self, "TO")) {
            let (l, _) = self.target(host, p, end)?;
            return Ok(Flow::Jump(l, 0).fix(self));
        }
        if let Some(p) = self.kw(p, end, "GOSUB").or_else(|| go(self, "SUB")) {
            let (l, p) = self.target(host, p, end)?;
            if self.nsub == self.subs.len() {
                return Err("too deep");
            }
            self.subs[self.nsub] = (li, p);
            self.nsub += 1;
            return Ok(Flow::Jump(l, 0).fix(self));
        }
        if let Some(q) = self.kw(p, end, "RETURN") {
            // Step 258: in a procedure (and not in a GOSUB of its own),
            // RETURN leaves it; a function's RETURN gives its value.
            if self.depth > 0 && self.nsub == self.calls[self.depth - 1].0 {
                let w = self.ws(q, end);
                if w >= end || self.src[w] == b':' {
                    return Ok(Flow::Back(None));
                }
                let (v, _) = self.expr(host, w, end)?;
                return Ok(Flow::Back(Some(v)));
            }
            if self.nsub == 0 {
                return Err("RETURN without GOSUB");
            }
            self.nsub -= 1;
            let (l, at) = self.subs[self.nsub];
            return Ok(Flow::Resume(l, at).fix(self));
        }
        // Step 259: ON ERROR GOTO <line> (0 turns it off), WHEN ERROR
        // GOTO <line> as a second spelling, RESUME [NEXT | <line>].
        // Step 259 (B17): TRAP <line | @label> as in Commodore BASIC 7.0;
        // TRAP alone turns it off.
        let trap = self.kw(p, end, "TRAP");
        let on = self.kw(p, end, "ON").or_else(|| self.kw(p, end, "WHEN"));
        if trap.is_some() || on.is_some() {
            let q = match trap {
                Some(q) => q,
                None => {
                    let q = on.unwrap_or(p);
                    let q = self.kw(q, end, "ERROR").or_else(|| self.kw(q, end, "ERR")).ok_or("syntax error")?;
                    let go =
                        self.kw(q, end, "GOTO").or_else(|| self.kw(q, end, "GO").and_then(|r| self.kw(r, end, "TO")));
                    match go {
                        Some(r) => r,
                        // Step 259 (B14): WHEN ERRor ... END WHEN, a block
                        // that runs when an error happens below it.
                        None if self.kw(p, end, "WHEN").is_some() => return self.when_block(li, p),
                        None => return Err("syntax error"),
                    }
                }
            };
            let w = self.ws(q, end);
            if trap.is_some() && (w >= end || self.src[w] == b':') {
                self.on_error = None;
                return Ok(Flow::Next(w));
            }
            if w < end && self.src[w] == b'@' {
                let (l, q) = self.target(host, w, end)?;
                self.on_error = Some((l, self.lines[l].1));
                return Ok(Flow::Next(q));
            }
            let (n, q) = self.expr(host, q, end)?;
            let n = num(n)?;
            self.on_error = if n == 0 {
                None
            } else {
                let l = self.find_line(n)?;
                Some((l, self.lines[l].1))
            };
            return Ok(Flow::Next(q));
        }
        // RESUME [NEXT | line], and (step 259, B15) Toolkit II's RETRY
        // [line] (the statement that failed again) and CONTINUE [line]
        // (on after it).
        let again =
            self.kw(p, end, "RESUME").map(|q| (q, false)).or_else(|| self.kw(p, end, "RETRY").map(|q| (q, false)));
        let after = self.kw(p, end, "CONTINUE").map(|q| (q, true));
        if let Some((q, next)) = again.or(after) {
            if !self.in_handler {
                return Err("RESUME without an error");
            }
            let (q, next) = match self.kw(q, end, "NEXT") {
                Some(r) => (r, true),
                None => (q, next),
            };
            self.in_handler = false;
            let (l, at) = self.err_at;
            let w = self.ws(q, end);
            if w < end && (self.src[w].is_ascii_digit() || self.src[w] == b'@') {
                let (l, _) = self.target(host, w, end)?;
                return Ok(Flow::Jump(l, 0).fix(self));
            }
            if next {
                // On after the statement that failed.
                let e = self.lines[l].2;
                let mut r = at;
                let mut quote = false;
                while r < e && (quote || self.src[r] != b':') {
                    quote ^= self.src[r] == b'"';
                    r += 1;
                }
                return Ok(Flow::Resume(l, r).fix(self));
            }
            return Ok(Flow::Jump(l, at));
        }
        // Step 259 (B15): REPORT prints the last error in words, in the
        // carrier's language, with its line.
        if let Some(q) = self.kw(p, end, "REPORT") {
            if self.err.0 != 0 {
                let what = err_text(self.err.0);
                let words = if self.serbian { Error { what, line: 0 }.serbian() } else { what };
                let mut b = [0u8; 24];
                host.print(words);
                host.print(if self.serbian { ", red " } else { ", line " });
                host.print(dec(self.err.1 as i64, &mut b));
                host.print("\n");
            }
            return Ok(Flow::Next(q));
        }
        if let Some(r) = self.blocks(host, li, p, end) {
            return r;
        }
        // Step 258: END DEFINE (and its other spellings) is not END.
        if self.def_end(self.ws(p, end), end).is_some() {
            return Ok(if self.depth > 0 { Flow::Back(None) } else { Flow::Next(end) });
        }
        if self.kw(p, end, "END").is_some() || self.kw(p, end, "STOP").is_some() {
            return Ok(Flow::End);
        }
        if let Some(p) = self.kw(p, end, "FOR") {
            let (var, p) = self.var(p, end)?;
            if var.1 {
                return Err("type mismatch");
            }
            let p = self.ws(p, end);
            if p >= end || self.src[p] != b'=' {
                return Err("syntax error");
            }
            // Step 258 (B6): FOR i = 1 TO 5, 10, 20 TO 30 STEP 2: a list
            // of ranges and single values, one after the other.
            let (from, to, step, q) = self.for_range(host, p + 1, end)?;
            let rest = if self.ws(q, end) < end && self.src[self.ws(q, end)] == b',' { self.ws(q, end) + 1 } else { 0 };
            let mut body = q;
            while self.ws(body, end) < end && self.src[self.ws(body, end)] == b',' {
                body = self.for_range(host, self.ws(body, end) + 1, end)?.3;
            }
            self.nums[var.0] = from;
            // A FOR met again for the same variable (a loop left with GOTO,
            // or NEXT name of a REPEAT around it) drops the old one.
            if let Some(i) = (0..self.nfor).rev().find(|&i| self.fors[i].0 == var.0) {
                self.nfor = i;
            }
            if self.nfor == self.fors.len() {
                return Err("too deep");
            }
            self.fors[self.nfor] = (var.0, to, step, li, body, rest);
            self.nfor += 1;
            return Ok(Flow::Next(body));
        }
        if let Some(p) = self.kw(p, end, "NEXT") {
            let (want, p) = self.for_var(p, end)?;
            return self.next_for(host, want, p);
        }
        // Steps 1378 and 1379: `TROPHY UNLOCK "id"`, `TROPHY LIST`,
        // `ARENA22`, `ARENA22 BENCH`, and step 797's `GAMESOUND
        // HEADPHONES` / `ZVUKIGRE`: the words go to Neo DOS as typed.
        for word in [
            "TROPHY",
            "ODLICJA",
            "ARENA22",
            "GAMESOUND",
            "ZVUKIGRE",
            "AMBIENT",
            "AMBIJENT",
            "RADIO",
            "PRODUCTION",
            "PRODUKCIJA",
            "CHART",
            "GRAFIKON",
            "CATCH",
            "UHVATI",
            "ACCESS",
            "KEYREPEAT",
            "MOUSE",
            "OSK",
            "QUILLSTATS",
            "QUILLCODES",
            "QUILLKEYS",
            "QUILLFIX",
            "QUILLWRITE",
            "QUILLSHOW",
        ] {
            if let Some(q) = self.kw(p, end, word) {
                let q = self.ws(q, end);
                let mut stop = q;
                let mut quote = false;
                while stop < end && (quote || self.src[stop] != b':') {
                    quote ^= self.src[stop] == b'"';
                    stop += 1;
                }
                let mut line = [0u8; 120];
                let mut n = 0;
                // `QUILLSTATS "my book.odt"` is `QUILL STATS "my book.odt"`
                // (step 1660): Quill's own words, the quotes kept.
                let (own, rest) = word.split_at(if word.starts_with("QUILL") { 5 } else { 0 });
                let keep = !own.is_empty() || matches!(word, "CHART" | "GRAFIKON");
                let gap = if own.is_empty() { "" } else { " " };
                let words = own.bytes().chain(gap.bytes()).chain(rest.bytes()).chain(*b" ");
                for b in words.chain(self.src[q..stop].iter().copied()) {
                    if (b != b'"' || keep) && n < line.len() {
                        line[n] = b;
                        n += 1;
                    }
                }
                host.dos(core::str::from_utf8(&line[..n]).unwrap_or(word).trim_end());
                return Ok(Flow::Next(stop));
            }
        }
        // Step 1468: `SOUND MOMENT "done"` (SR `ZVUK TRENUTAK "done"`):
        // the word may be any string expression.
        // SOUND alone stays free for a variable or a procedure.
        let q = self.kw(p, end, "SOUND").or_else(|| self.kw(p, end, "ZVUK")).map(|q| self.ws(q, end));
        if let Some(q) = q.and_then(|q| self.kw(q, end, "MOMENT").or_else(|| self.kw(q, end, "TRENUTAK"))) {
            let (v, q) = self.expr(host, q, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            let mut line = [0u8; 64];
            let mut n = 0;
            for &b in b"SOUNDFONT MOMENT ".iter().chain(t.as_str().as_bytes()) {
                if n < line.len() {
                    line[n] = b;
                    n += 1;
                }
            }
            host.dos(core::str::from_utf8(&line[..n]).unwrap_or(""));
            return Ok(Flow::Next(q));
        }
        if let Some(p) = self.kw(p, end, "DOS") {
            let (v, p) = self.expr(host, p, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            host.dos(t.as_str());
            return Ok(Flow::Next(p));
        }
        if let Some(q) = self.kw(p, end, "SETATTR") {
            return self.setattr(host, q, end).map(Flow::Next);
        }
        if let Some(q) = self.kw(p, end, "NOTIFY") {
            return self.notify(host, q, end).map(Flow::Next);
        }
        // Step 1666: ARexx's word. Without a name after it, and a text
        // after that, `address` stays free for a variable.
        if let Some(q) = self.kw(p, end, "ADDRESS").map(|q| self.ws(q, end)) {
            let n = self.src[q..end].iter().take_while(|b| b.is_ascii_alphabetic()).count();
            let after = self.ws(q + n, end);
            if n > 0 && after > q + n {
                let (v, p) = self.expr(host, after, end)?;
                let Val::Str(t) = v else { return Err("type mismatch") };
                let port = core::str::from_utf8(&self.src[q..q + n]).unwrap_or("");
                return match host.address(port, t.as_str()) {
                    0 => Ok(Flow::Next(p)),
                    k if k < 0 => Err("no such port"),
                    _ => Err("the program refused it"),
                };
            }
        }
        if let Some(p) = self.kw(p, end, "LUX") {
            let (v, p) = self.expr(host, p, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            host.lux(t.as_str());
            return Ok(Flow::Next(p));
        }
        if let Some(r) = self.file_care(host, p, end) {
            return r.map(Flow::Next);
        }
        if let Some(r) = self.files(host, p, end) {
            return r.map(Flow::Next);
        }
        if let Some(r) = self.procs(host, li, p, end) {
            return r;
        }
        if let Some(r) = self.data_words(host, li, p, end) {
            return r.map(Flow::Next);
        }
        if let Some(q) = self.kw(p, end, "DIM") {
            return self.dim(host, q, end).map(Flow::Next);
        }
        if let Some(q) = self.kw(p, end, "BEEP") {
            return self.beep(host, q, end).map(Flow::Next);
        }
        if let Some(q) = self.kw(p, end, "MAT") {
            return self.mat(host, q, end).map(Flow::Next);
        }
        let p = self.kw(p, end, "LET").unwrap_or(p);
        let (var, p) = self.var(p, end)?;
        let (at, p) = self.element(host, var, p, end)?;
        let p = self.ws(p, end);
        // Step 258 (B9): ime$(2 TO 3) = "xy" puts text in place of a part.
        if at.is_none() && var.1 && p < end && self.src[p] == b'(' {
            return self.slice_set(host, var.0, p + 1, end).map(Flow::Next);
        }
        if p >= end || self.src[p] != b'=' {
            return Err("syntax error");
        }
        let (v, p) = self.expr(host, p + 1, end)?;
        self.put(var, at, v)?;
        Ok(Flow::Next(p))
    }

    fn print(&mut self, host: &mut dyn Host, mut p: usize, end: usize) -> R<usize> {
        let mut newline = true;
        loop {
            p = self.ws(p, end);
            if p >= end || self.src[p] == b':' {
                break;
            }
            let (v, q) = self.expr(host, p, end)?;
            match v {
                Val::Num(n) => {
                    let mut b = [0u8; 24];
                    host.print(dec(n, &mut b));
                }
                Val::Str(t) => host.print(t.as_str()),
            }
            p = self.ws(q, end);
            newline = true;
            if p < end && self.src[p] == b';' {
                p += 1;
                newline = false;
            } else if p < end && self.src[p] == b',' {
                p += 1;
                host.print(" ");
                newline = false;
            } else {
                break;
            }
        }
        if newline {
            host.print("\n");
        }
        Ok(p)
    }

    /// Step 261: `PRINT_USING "template", value, value…`. The template is
    /// written the same in every language; the marks printed follow the
    /// user's language (`serbian_numbers`). `#` is a digit,
    /// `.` between `#`s the decimal mark, `,` between `#`s asks for
    /// thousands marks, `&` takes a whole text, `\` makes the next
    /// character plain. A number too wide for its field fills it with `*`.
    /// More values than fields start the template again; fewer stop the
    /// line at the first field left without one. Ends the line unless
    /// the statement ends with `;`.
    /// Step 260: `PRINT #n, ...`: what PRINT would show, into the file.
    #[inline(never)]
    fn print_channel(&mut self, host: &mut dyn Host, q: usize, end: usize) -> R<usize> {
        let (c, q) = self.channel(host, q, end)?;
        if self.chans[c].mode != 2 {
            return Err("channel not open");
        }
        let q = self.ws(q, end);
        let q = if q < end && (self.src[q] == b',' || self.src[q] == b';') { q + 1 } else { q };
        let path = self.chans[c].path;
        let mut out = FileOut { host, path: path.as_str(), buf: [0; 256], n: 0, written: 0, err: 0 };
        let r = self.print(&mut out, q, end);
        out.flush();
        let (written, err) = (out.written, out.err);
        self.chans[c].size += written;
        if err < 0 {
            return Err(file_err(err));
        }
        r
    }

    #[inline(never)]
    fn print_using(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (t, mut p) = self.expr(host, p, end)?;
        let Val::Str(tpl) = t else { return Err("type mismatch") };
        let mut vals = [Val::Num(0); 8];
        let mut n = 0;
        let mut newline = true;
        loop {
            p = self.ws(p, end);
            if p >= end || (self.src[p] != b',' && self.src[p] != b';') {
                break;
            }
            p += 1;
            let q = self.ws(p, end);
            if q >= end || self.src[q] == b':' {
                newline = false;
                break;
            }
            if n == vals.len() {
                return Err("bad argument");
            }
            let (v, q) = self.expr(host, q, end)?;
            vals[n] = v;
            n += 1;
            p = q;
        }
        using(host, tpl.as_str(), &vals[..n], self.marks)?;
        if newline {
            host.print("\n");
        }
        Ok(p)
    }

    /// A name: letters, digits and `_` (and a `$` at its end), as bytes.
    fn word(&self, p: usize, end: usize) -> (&'p [u8], usize) {
        let p = self.ws(p, end);
        let mut q = p;
        while q < end && (self.src[q].is_ascii_alphanumeric() || self.src[q] == b'_') {
            q += 1;
        }
        if q > p && q < end && self.src[q] == b'$' {
            q += 1;
        }
        let src: &'p [u8] = self.src;
        (&src[p..q], q)
    }

    /// Step 258: the words that start a definition, and whether it is a
    /// function: `DEFINE PROCEDURE`, `DEFINE FUNCTION`, `DEF PROC`, `DEF FN`,
    /// `DEFPROC`, `DEFFN`. The position after them.
    fn def_head(&self, p: usize, end: usize) -> Option<(bool, usize)> {
        if let Some(q) = self.kw(p, end, "DEFINE").or_else(|| self.kw(p, end, "DEF")) {
            if let Some(r) = self.kw(q, end, "PROCEDURE").or_else(|| self.kw(q, end, "PROC")) {
                return Some((false, r));
            }
            if let Some(r) = self.kw(q, end, "FUNCTION").or_else(|| self.kw(q, end, "FN")) {
                return Some((true, r));
            }
            return None;
        }
        if let Some(q) = self.kw(p, end, "DEFPROC") {
            return Some((false, q));
        }
        self.kw(p, end, "DEFFN").map(|q| (true, q))
    }

    /// Step 258: whether the statement at `p` ends a definition: `END
    /// DEFINE`, `END DEF`, `END PROC`, `ENDPROC`, `END FN`.
    fn def_end(&self, p: usize, end: usize) -> Option<usize> {
        if let Some(q) = self.kw(p, end, "END") {
            return ["DEFINE", "DEF", "PROC", "FN"].iter().find_map(|w| self.kw(q, end, w));
        }
        self.kw(p, end, "ENDPROC")
    }

    /// Step 258: where the procedure or function `name` is defined: the
    /// line, and the position after its name.
    fn find_def(&self, name: &[u8], func: bool) -> Option<(usize, usize)> {
        if name.is_empty() || self.count == 0 {
            return None;
        }
        let (mut l, mut p) = (0, self.lines[0].1);
        while l < self.count {
            let end = self.lines[l].2;
            if let Some((f, q)) = self.def_head(p, end) {
                let (n, r) = self.word(q, end);
                if f == func && n.eq_ignore_ascii_case(name) {
                    return Some((l, r));
                }
            }
            (l, p) = self.next_stmt(l, p);
        }
        None
    }

    /// Arguments `a, b$, 3` up to the end of the statement (or to `)` when
    /// `paren`): how many, and the position after them. Step 258 (B3): an
    /// argument that is only a variable's name goes by reference (`refs`
    /// names it, and the call writes the parameter back to it); `(x)` in
    /// brackets goes by value.
    fn args(&mut self, host: &mut dyn Host, p: usize, end: usize, refs: &mut Refs, paren: bool) -> R<(usize, usize)> {
        let mut n = 0;
        let mut q = self.ws(p, end);
        if paren && q < end && self.src[q] == b')' {
            return Ok((0, q + 1));
        }
        if !paren && (q >= end || self.src[q] == b':') {
            return Ok((0, q));
        }
        loop {
            let (v, r) = self.expr(host, q, end)?;
            if n == refs.len() || self.nargv == ARGV {
                return Err("bad argument");
            }
            // Kept in the machine, not on the stack (step 258: deep
            // recursion must fit Neo DOS's 64 KiB).
            self.argv[self.nargv] = v;
            self.nargv += 1;
            refs[n] = self.by_ref(q, r, end);
            n += 1;
            let r = self.ws(r, end);
            if r < end && self.src[r] == b',' {
                q = r + 1;
                continue;
            }
            if paren {
                if r >= end || self.src[r] != b')' {
                    return Err("syntax error");
                }
                return Ok((n, r + 1));
            }
            return Ok((n, r));
        }
    }

    /// Step 258 (B3): whether the argument from `q` to `r` is a bare
    /// variable that already exists (so not a built-in like PI): which.
    fn by_ref(&mut self, q: usize, r: usize, end: usize) -> Option<(usize, bool)> {
        let names = self.nnames;
        let (var, after) = self.var(q, end).ok()?;
        if self.nnames > names {
            // var() just made it: not a variable the program has.
            self.nnames = names;
            return None;
        }
        (self.ws(after, end) == self.ws(r, end)).then_some(var)
    }

    /// Step 258: a function call in an expression: its arguments, then
    /// the call; the function must RETURN a value.
    #[inline(never)]
    fn call_fn(&mut self, host: &mut dyn Host, def: (usize, usize), p: usize, end: usize) -> R<(Val, usize)> {
        let mut refs = [None; 8];
        let base = self.nargv;
        let (n, r) = match self.args(host, p, end, &mut refs, true) {
            Ok(x) => x,
            Err(e) => {
                self.nargv = base;
                return Err(e);
            }
        };
        let v = self.call(host, def, base, n, &refs[..n])?;
        Ok((v.ok_or("bad argument")?, r))
    }

    /// Step 258 (B6): one range of a FOR list: `a TO b [STEP s]`, or `a`
    /// alone (from a to a). (from, to, step, position after it).
    fn for_range(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(i64, i64, i64, usize)> {
        let (from, q) = self.expr(host, p, end)?;
        let from = num(from)?;
        let Some(q) = self.kw(q, end, "TO") else { return Ok((from, from, 1, q)) };
        let (to, q) = self.expr(host, q, end)?;
        match self.kw(q, end, "STEP") {
            Some(r) => {
                let (s, r) = self.expr(host, r, end)?;
                Ok((from, num(to)?, num(s)?, r))
            }
            None => Ok((from, num(to)?, 1, q)),
        }
    }

    /// Step 258 (B9): `a TO b)`, `a TO)`, `TO b)` or `a)` after a text
    /// variable's `(`: the part as character offsets (from, to) counted
    /// from 0, end not included, kept inside the text; and the position
    /// after `)`. Characters count from 1, as in SuperBASIC.
    fn slice(&mut self, host: &mut dyn Host, p: usize, end: usize, len: usize) -> R<((usize, usize), usize)> {
        let (from, q) = match self.kw(p, end, "TO") {
            Some(_) => (1, p),
            None => {
                let (v, q) = self.expr(host, p, end)?;
                (num(v)?, q)
            }
        };
        let (to, q) = match self.kw(q, end, "TO") {
            Some(r) => {
                let w = self.ws(r, end);
                if w < end && self.src[w] == b')' {
                    (len as i64, w)
                } else {
                    let (v, r) = self.expr(host, r, end)?;
                    (num(v)?, r)
                }
            }
            None => (from, q),
        };
        let q = self.ws(q, end);
        if q >= end || self.src[q] != b')' {
            return Err("syntax error");
        }
        let from = from.clamp(1, len as i64 + 1) as usize - 1;
        let to = to.clamp(0, len as i64) as usize;
        Ok(((from, to.max(from)), q + 1))
    }

    /// Step 258 (B9): `ime$(a TO b) = tekst$`: the part is replaced by the
    /// text (which may be longer or shorter, so the whole text grows or
    /// shrinks).
    fn slice_set(&mut self, host: &mut dyn Host, i: usize, p: usize, end: usize) -> R<usize> {
        let old = self.strs[i];
        let ((from, to), q) = self.slice(host, p, end, old.as_str().chars().count())?;
        let q = self.ws(q, end);
        if q >= end || self.src[q] != b'=' {
            return Err("syntax error");
        }
        let (v, q) = self.expr(host, q + 1, end)?;
        let Val::Str(new) = v else { return Err("type mismatch") };
        let st = old.as_str();
        let (a, b) = (char_at(st, from), char_at(st, to));
        let mut t = Text::new();
        t.push(&st.as_bytes()[..a]);
        t.push(new.as_str().as_bytes());
        t.push(&st.as_bytes()[b..]);
        self.strs[i] = t;
        Ok(q)
    }

    /// Step 258: hides variable `var` for the running call (it comes back
    /// when the call returns).
    fn hide(&mut self, var: (usize, bool)) -> R<()> {
        if self.nsaved == self.saved.len() {
            return Err("too deep");
        }
        let old = if var.1 { Val::Str(self.strs[var.0]) } else { Val::Num(self.nums[var.0]) };
        self.saved[self.nsaved] = (var.0, var.1, old);
        self.nsaved += 1;
        Ok(())
    }

    /// Step 258: runs the procedure or function defined at `def` with
    /// `args`. Its parameters are its own variables (SuperBASIC: they hide
    /// the caller's of the same name until it returns).
    fn call(
        &mut self,
        host: &mut dyn Host,
        def: (usize, usize),
        base: usize,
        nargs: usize,
        refs: &[Option<(usize, bool)>],
    ) -> R<Option<Val>> {
        if self.depth == CALLS {
            self.nargv = base;
            return Err("too deep");
        }
        let (l, p) = def;
        let end = self.lines[l].2;
        self.calls[self.depth] = (self.nsub, self.nsaved, self.nfor, self.nloop, self.selects);
        self.depth += 1;
        let mut by = [None; 8];
        by[..refs.len()].copy_from_slice(refs);
        self.pars[self.depth - 1] = (0, [(0, false); 8], by);
        let r = self.call_body(host, l, p, end, base, nargs);
        self.nargv = base;
        let params = self.pars[self.depth - 1].1;
        // Step 258 (B3): the parameters' last values, for the arguments
        // that went by reference (kept in the machine, not on the stack).
        for k in 0..refs.len() {
            let (i, t) = params[k];
            self.back[k] = if t { Val::Str(self.strs[i]) } else { Val::Num(self.nums[i]) };
        }
        // Give back what the parameters and LOCAL hid.
        self.depth -= 1;
        // Loops and SELECTs left open by a RETURN from inside them close.
        let (nsub, nsaved, nfor, nloop, selects) = self.calls[self.depth];
        (self.nfor, self.nloop, self.selects) = (nfor, nloop, selects);
        while self.nsaved > nsaved {
            self.nsaved -= 1;
            match self.saved[self.nsaved] {
                (i, true, Val::Str(t)) => self.strs[i] = t,
                (i, false, Val::Num(x)) => self.nums[i] = x,
                _ => {}
            }
        }
        self.nsub = nsub;
        if r.is_ok() {
            for (k, to) in refs.iter().enumerate() {
                match (to, self.back[k]) {
                    (Some((i, true)), Val::Str(t)) => self.strs[*i] = t,
                    (Some((i, false)), Val::Num(x)) => self.nums[*i] = x,
                    _ => {}
                }
            }
        }
        r
    }

    fn call_body(
        &mut self,
        host: &mut dyn Host,
        l: usize,
        p: usize,
        end: usize,
        base: usize,
        nargs: usize,
    ) -> R<Option<Val>> {
        // The parameters: (a, b$).
        let mut q = self.ws(p, end);
        let mut n = 0;
        if q < end && self.src[q] == b'(' {
            q += 1;
            loop {
                let w = self.ws(q, end);
                if w < end && self.src[w] == b')' {
                    q = w + 1;
                    break;
                }
                let (var, r) = self.var(w, end)?;
                if n >= nargs {
                    return Err("bad argument");
                }
                let arg = self.argv[base + n];
                self.hide(var)?;
                self.pars[self.depth - 1].1[n] = var;
                self.pars[self.depth - 1].0 = n + 1;
                match (var.1, arg) {
                    (false, Val::Num(x)) => self.nums[var.0] = x,
                    (true, Val::Str(t)) => self.strs[var.0] = t,
                    _ => return Err("type mismatch"),
                }
                n += 1;
                let r = self.ws(r, end);
                q = if r < end && self.src[r] == b',' { r + 1 } else { r };
            }
        }
        if n != nargs {
            return Err("bad argument");
        }
        self.nargv = base;
        // The body starts after the header: on its line after `:`, or on
        // the next line.
        let w = self.ws(q, end);
        let (bl, bp) = if w < end && self.src[w] == b':' {
            (l, w + 1)
        } else if l + 1 < self.count {
            (l + 1, self.lines[l + 1].1)
        } else {
            (self.count, 0)
        };
        self.exec(host, bl, bp).map_err(|e| e.what)
    }

    /// Step 258: a definition met while running is skipped; LOCAL; the end
    /// of a definition returns; `name a, b` and `PROC name(a, b)` call a
    /// procedure. None when the statement is none of these.
    #[inline(never)]
    fn procs(&mut self, host: &mut dyn Host, li: usize, p: usize, end: usize) -> Option<R<Flow>> {
        let p = self.ws(p, end);
        if self.def_head(p, end).is_some() {
            // Skip to after its end.
            let (mut l, mut q) = self.next_stmt(li, p);
            while l < self.count {
                let e = self.lines[l].2;
                if self.def_end(self.ws(q, e), e).is_some() {
                    let (l2, q2) = self.next_stmt(l, q);
                    return Some(Ok(Flow::Jump(l2, q2)));
                }
                (l, q) = self.next_stmt(l, q);
            }
            return Some(Err("block without end"));
        }
        if self.def_end(p, end).is_some() {
            return Some(Ok(if self.depth > 0 { Flow::Back(None) } else { Flow::Next(end) }));
        }
        if let Some(mut q) = self.kw(p, end, "LOCAL") {
            if self.depth == 0 {
                return Some(Err("syntax error"));
            }
            loop {
                let (var, r) = match self.var(q, end) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                if let Err(e) = self.hide(var) {
                    return Some(Err(e));
                }
                if var.1 {
                    self.strs[var.0] = Text::new();
                } else {
                    self.nums[var.0] = 0;
                }
                let r = self.ws(r, end);
                if r < end && self.src[r] == b',' {
                    q = r + 1;
                    continue;
                }
                return Some(Ok(Flow::Next(r)));
            }
        }
        let start = self.kw(p, end, "PROC").unwrap_or(p);
        let (name, q) = self.word(start, end);
        let w = self.ws(q, end);
        if name.is_empty() || (w < end && self.src[w] == b'=') {
            return None;
        }
        let def = self.find_def(name, false)?;
        let mut refs = [None; 8];
        let base = self.nargv;
        // `name(a, b)` with the bracket right after the name; `name (b)`
        // passes (b), by value (B3).
        let paren = w == q && w < end && self.src[w] == b'(';
        let r = self
            .args(host, if paren { w + 1 } else { w }, end, &mut refs, paren)
            .inspect_err(|_| self.nargv = base)
            .and_then(|(n, r)| self.call(host, def, base, n, &refs[..n]).map(|_| r));
        Some(r.map(Flow::Next))
    }

    /// Step 258: in `IF c THEN a ELSE b`, where `b` starts (after the
    /// ELSE that is not in quotes), if there is one.
    fn else_in(&self, p: usize, end: usize) -> Option<usize> {
        let mut quote = false;
        let mut i = p;
        while i < end {
            let c = self.src[i];
            if c == b'"' {
                quote = !quote;
            } else if !quote && (i == p || !self.src[i - 1].is_ascii_alphanumeric()) {
                if let Some(q) = self.kw(i, end, "ELSE") {
                    return Some(q);
                }
            }
            i += 1;
        }
        None
    }

    /// Where the statement at `pos` of line `li` ends: at a `:` outside
    /// quotes or the line's end. A one-line IF, REM and `'` run to the end.
    fn stmt_end(&self, li: usize, pos: usize) -> usize {
        let end = self.lines[li].2;
        let p = self.ws(pos, end);
        if p < end && self.src[p] == b'\'' {
            return end;
        }
        if self.kw(p, end, "REM").is_some() || self.kw(p, end, "IF").is_some() {
            return end;
        }
        let mut quote = false;
        let mut i = p;
        while i < end && (quote || self.src[i] != b':') {
            quote ^= self.src[i] == b'"';
            i += 1;
        }
        i
    }

    /// The statement after the one at (`li`, `pos`): its line and position,
    /// or (count, 0) past the program's end.
    fn next_stmt(&self, li: usize, pos: usize) -> (usize, usize) {
        let e = self.stmt_end(li, pos);
        if e < self.lines[li].2 {
            (li, e + 1)
        } else if li + 1 < self.count {
            (li + 1, self.lines[li + 1].1)
        } else {
            (self.count, 0)
        }
    }

    /// Step 259 (B14): `WHEN ERRor` met while running: the lines after it
    /// become the handler, and running goes on after its `END WHEN`.
    fn when_block(&mut self, li: usize, p: usize) -> R<Flow> {
        let start = self.next_stmt(li, p);
        let (mut l, mut q) = start;
        while l < self.count {
            let e = self.lines[l].2;
            if self.kw(q, e, "END").and_then(|r| self.kw(r, e, "WHEN")).is_some() {
                self.on_error = Some(start);
                let (l2, q2) = self.next_stmt(l, q);
                return Ok(Flow::Jump(l2, q2));
            }
            (l, q) = self.next_stmt(l, q);
        }
        Err("block without end")
    }

    /// Step 258 (B13): DATA (skipped when run), READ a, b$ and RESTORE
    /// [line | @label]. None when the statement is none of these.
    #[inline(never)]
    fn data_words(&mut self, host: &mut dyn Host, li: usize, p: usize, end: usize) -> Option<R<usize>> {
        if self.kw(p, end, "DATA").is_some() {
            return Some(Ok(self.stmt_end(li, p)));
        }
        if let Some(q) = self.kw(p, end, "RESTORE") {
            let w = self.ws(q, end);
            if w >= end || self.src[w] == b':' {
                self.data = None;
                return Some(Ok(w));
            }
            return Some(self.target(host, w, end).map(|(l, r)| {
                self.data = Some((l, self.lines[l].1, false));
                r
            }));
        }
        let mut q = self.kw(p, end, "READ")?;
        Some(loop {
            let (var, r) = match self.var(q, end) {
                Ok(v) => v,
                Err(e) => break Err(e),
            };
            let (at, r) = match self.element(host, var, r, end) {
                Ok(v) => v,
                Err(e) => break Err(e),
            };
            let item = match self.next_datum() {
                Ok(t) => t,
                Err(e) => break Err(e),
            };
            let v = if var.1 { Ok(Val::Str(item)) } else { func(6, &[Val::Str(item)], self.marks) };
            if let Err(e) = v.and_then(|v| self.put(var, at, v)) {
                break Err(e);
            }
            let r = self.ws(r, end);
            if r >= end || self.src[r] != b',' {
                break Ok(r);
            }
            q = r + 1;
        })
    }

    /// Step 258 (B9): `DIM a(10), m$(3, 4)`: arrays counted from 0 up to
    /// the size given (SuperBASIC and Microsoft BASIC alike), one or two
    /// sizes. Texts in an array hold up to 80 bytes, like any text.
    #[inline(never)]
    fn dim(&mut self, host: &mut dyn Host, mut p: usize, end: usize) -> R<usize> {
        loop {
            let (var, q) = self.var(p, end)?;
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b'(' {
                return Err("syntax error");
            }
            let mut sizes = [0usize; 2];
            let mut n = 0;
            let mut r = q + 1;
            loop {
                let (v, s) = self.expr(host, r, end)?;
                let v = num(v)?;
                if n == 2 || !(0..ANUMS as i64).contains(&v) {
                    return Err("out of range");
                }
                sizes[n] = v as usize + 1;
                n += 1;
                let s = self.ws(s, end);
                if s < end && self.src[s] == b',' {
                    r = s + 1;
                    continue;
                }
                if s >= end || self.src[s] != b')' {
                    return Err("syntax error");
                }
                r = s + 1;
                break;
            }
            if self.array(var).is_some() {
                return Err("already exists");
            }
            self.make_array(var, sizes[0], if n == 2 { sizes[1] } else { 0 })?;
            let r = self.ws(r, end);
            if r >= end || self.src[r] != b',' {
                return Ok(r);
            }
            p = r + 1;
        }
    }

    /// Step 264: `BEEP ms[, hz]`, 880 Hz when no pitch is given.
    #[inline(never)]
    fn beep(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (ms, q) = self.expr(host, p, end)?;
        let q = self.ws(q, end);
        let (hz, q) = if q < end && self.src[q] == b',' {
            let (h, q) = self.expr(host, q + 1, end)?;
            (num(h)?, q)
        } else {
            (880, q)
        };
        host.beep(num(ms)?.clamp(10, 1000), hz.clamp(40, 8000));
        Ok(q)
    }

    /// Step 263 (first part): `MAT PRINT a` shows a number array (a row
    /// per line when it has two sizes), `MAT a = <number>` fills it.
    #[inline(never)]
    fn mat(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let show = self.kw(p, end, "PRINT");
        let (var, q) = self.var(show.unwrap_or(p), end)?;
        if var.1 {
            return Err("type mismatch");
        }
        let k = self.array(var).ok_or("no DIM")?;
        let (_, _, base, d1, d2) = self.arrs[k];
        let count = d1 * d2.max(1);
        if show.is_some() {
            let row = if d2 > 0 { d2 } else { count };
            for i in 0..count {
                let mut b = [0u8; 24];
                host.print(dec(self.anums[base + i], &mut b));
                host.print(if (i + 1) % row == 0 { "\n" } else { " " });
            }
            return Ok(q);
        }
        let q = self.ws(q, end);
        if q >= end || self.src[q] != b'=' {
            return Err("syntax error");
        }
        let (v, q) = self.expr(host, q + 1, end)?;
        self.anums[base..base + count].fill(num(v)?);
        Ok(q)
    }

    /// A number variable's index, if the program has that name (nothing
    /// is made).
    fn var_index(&self, p: usize, end: usize) -> Option<usize> {
        let mut q = p;
        while q < end && name_byte(self.src[q]) {
            q += 1;
        }
        if q < end && self.src[q] == b'%' {
            q += 1;
        }
        if q == p || (q < end && self.src[q] == b'$') {
            return None;
        }
        let text = core::str::from_utf8(&self.src[p..q]).ok()?;
        let mut folded = [0u8; NAME_MAX];
        let mut k = 0;
        for c in text.chars().flat_map(char::to_lowercase) {
            let mut b = [0u8; 4];
            let l = c.encode_utf8(&mut b).as_bytes();
            if k + l.len() > NAME_MAX {
                return None;
            }
            folded[k..k + l.len()].copy_from_slice(l);
            k += l.len();
        }
        self.names[..self.nnames].iter().position(|(n, len, t)| !*t && n[..*len as usize] == folded[..k])
    }

    fn array(&self, var: (usize, bool)) -> Option<usize> {
        (0..self.narrs).find(|&k| self.arrs[k].0 == var.0 && self.arrs[k].1 == var.1)
    }

    fn make_array(&mut self, var: (usize, bool), d1: usize, d2: usize) -> R<usize> {
        let count = d1 * d2.max(1);
        let (used, room) = if var.1 { (self.natexts, ATEXTS) } else { (self.nanums, ANUMS) };
        if self.narrs == ARRAYS || used + count > room {
            return Err("out of memory");
        }
        self.arrs[self.narrs] = (var.0, var.1, used, d1, d2);
        self.narrs += 1;
        if var.1 {
            self.atexts[used..used + count].iter_mut().for_each(|t| t.n = 0);
            self.natexts += count;
        } else {
            self.anums[used..used + count].fill(0);
            self.nanums += count;
        }
        Ok(self.narrs - 1)
    }

    /// Step 258 (B9): when `(` after a variable at `p` picks an element of
    /// its array: the element's place, and the position after `)`. A
    /// number array used without DIM gets 0 to 10 (as in Microsoft
    /// BASIC); a text without DIM is sliced instead (None).
    #[inline(never)]
    fn element(&mut self, host: &mut dyn Host, var: (usize, bool), p: usize, end: usize) -> R<(Option<usize>, usize)> {
        let w = self.ws(p, end);
        if w >= end || self.src[w] != b'(' {
            return Ok((None, p));
        }
        let k = match self.array(var) {
            Some(k) => k,
            None if var.1 => return Ok((None, p)),
            None => self.make_array(var, 11, 0)?,
        };
        let (_, _, base, d1, d2) = self.arrs[k];
        let (a, r) = self.expr(host, w + 1, end)?;
        let a = num(a)?;
        let r = self.ws(r, end);
        let (b, r) = if r < end && self.src[r] == b',' {
            let (b, r) = self.expr(host, r + 1, end)?;
            (Some(num(b)?), self.ws(r, end))
        } else {
            (None, r)
        };
        if r >= end || self.src[r] != b')' {
            return Err("syntax error");
        }
        let at = match (b, d2) {
            (None, 0) if (0..d1 as i64).contains(&a) => a as usize,
            (Some(b), d2) if d2 > 0 && (0..d1 as i64).contains(&a) && (0..d2 as i64).contains(&b) => {
                a as usize * d2 + b as usize
            }
            _ => return Err("out of range"),
        };
        Ok((Some(base + at), r + 1))
    }

    fn get_at(&self, var: (usize, bool), at: usize) -> Val {
        if var.1 {
            Val::Str(self.atexts[at])
        } else {
            Val::Num(self.anums[at])
        }
    }

    /// Step 258 (B3, Toolkit II): about the running procedure's parameter
    /// `x` (its name, or its place counted from 1): PARTYP 1 text, 3
    /// whole number (0 when there is no such argument); PARUSE 1 when a
    /// variable was passed (by reference), 0 a value; PARNAM$ that
    /// variable's name; PARSTR$ the name, or the value as text.
    #[inline(never)]
    /// Step 1327: values with commas between them, into `out`; with
    /// `paren`, up to and past the `)` that ends them. How many, and where
    /// the reading stopped.
    fn vals(
        &mut self,
        host: &mut dyn Host,
        mut p: usize,
        end: usize,
        out: &mut [Val; 6],
        paren: bool,
    ) -> R<(usize, usize)> {
        let mut n = 0;
        loop {
            if n == out.len() {
                return Err("syntax error");
            }
            let (v, q) = self.expr(host, p, end)?;
            out[n] = v;
            n += 1;
            let q = self.ws(q, end);
            if q < end && self.src[q] == b',' {
                p = q + 1;
                continue;
            }
            if paren {
                if q >= end || self.src[q] != b')' {
                    return Err("syntax error");
                }
                return Ok((n, q + 1));
            }
            return Ok((n, q));
        }
    }

    /// Step 1327: `SETATTR id, attr$, value` (a number, or a text for
    /// "text"), as BOOPSI's SetAttrs.
    fn setattr(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let mut v = [Val::Num(0); 6];
        let (n, q) = self.vals(host, p, end, &mut v, false)?;
        if n != 3 {
            return Err("syntax error");
        }
        let Val::Str(attr) = v[1] else { return Err("type mismatch") };
        let id = num(v[0])?;
        let r = match v[2] {
            Val::Str(t) => host.ui(UI_TEXT, [id, 0, 0, 0], t.as_str()),
            Val::Num(x) => host.ui(UI_SET, [id, x, 0, 0], attr.as_str()),
        };
        if r == UI_NONE {
            return Err("not found");
        }
        Ok(q)
    }

    /// Step 1327: `NOTIFY src, attr$, dst, attr$` passes every change on;
    /// `NOTIFY src, attr$, when, dst, attr$, value` puts `value` when the
    /// source reaches `when` (MUI's MUIM_Notify in one line).
    fn notify(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let mut v = [Val::Num(0); 6];
        let (n, q) = self.vals(host, p, end, &mut v, false)?;
        let (src, a, when, dst, b, value) = match n {
            4 => (v[0], v[1], None, v[2], v[3], None),
            6 => (v[0], v[1], Some(v[2]), v[3], v[4], Some(v[5])),
            _ => return Err("syntax error"),
        };
        let (Val::Str(a), Val::Str(b)) = (a, b) else { return Err("type mismatch") };
        let mut words = Text::new();
        words.push(a.as_str().as_bytes());
        words.push(b" ");
        words.push(b.as_str().as_bytes());
        let when = when.map_or(Ok(i64::MIN), num)?;
        let value = value.map_or(Ok(i64::MIN), num)?;
        let r = host.ui(UI_NOTIFY, [num(src)?, when, num(dst)?, value], words.as_str());
        if r == UI_NONE {
            return Err("not found");
        }
        Ok(q)
    }

    fn par_fn(&mut self, host: &mut dyn Host, p: usize, end: usize) -> Option<R<(Val, usize)>> {
        let (f, q) = ["PARTYP(", "PARUSE(", "PARNAM$(", "PARSTR$("]
            .iter()
            .enumerate()
            .find_map(|(f, w)| self.kw(p, end, w).map(|q| (f, q)))?;
        Some(self.par_info(host, f, q, end))
    }

    fn par_info(&mut self, host: &mut dyn Host, f: usize, q: usize, end: usize) -> R<(Val, usize)> {
        if self.depth == 0 {
            return Err("not allowed");
        }
        let (n, vars, refs) = self.pars[self.depth - 1];
        // A parameter's own name, or a number.
        let (name, r) = self.word(q, end);
        let w = self.ws(r, end);
        let named = if !name.is_empty() && w < end && self.src[w] == b')' {
            let names = self.nnames;
            let found = self.var(q, end).ok().map(|(v, _)| v);
            self.nnames = names;
            found.and_then(|v| vars[..n].iter().position(|&p| p == v)).map(|k| (k, w))
        } else {
            None
        };
        let (k, r) = match named {
            Some(x) => x,
            None => {
                let (v, r) = self.expr(host, q, end)?;
                let r = self.ws(r, end);
                if r >= end || self.src[r] != b')' {
                    return Err("syntax error");
                }
                ((num(v)? - 1).clamp(-1, 8) as usize, r)
            }
        };
        let r = r + 1;
        if k >= n {
            return Ok((if f < 2 { Val::Num(0) } else { Val::Str(Text::new()) }, r));
        }
        let name_of = |s: &Self, v: (usize, bool)| {
            let (b, len, t) = s.names[v.0];
            let mut out = Text::new();
            out.push(&b[..len as usize]);
            if t {
                out.push(b"$");
            }
            out
        };
        let v = match (f, refs[k]) {
            (0, _) => Val::Num(if vars[k].1 { 1 } else { 3 }),
            (1, by) => Val::Num(by.is_some() as i64),
            (2, Some(c)) | (3, Some(c)) => Val::Str(name_of(self, c)),
            (2, None) => Val::Str(Text::new()),
            _ => {
                let (i, t) = vars[k];
                if t {
                    Val::Str(self.strs[i])
                } else {
                    let mut b = [0u8; 24];
                    text_of(dec(self.nums[i], &mut b))
                }
            }
        };
        Ok((v, r))
    }

    /// Puts `v` into the variable, or into its array's element `at`.
    fn put(&mut self, var: (usize, bool), at: Option<usize>, v: Val) -> R<()> {
        match (var.1, at, v) {
            (false, None, Val::Num(n)) => self.nums[var.0] = n,
            (true, None, Val::Str(t)) => self.strs[var.0] = t,
            (false, Some(a), Val::Num(n)) => self.anums[a] = n,
            (true, Some(a), Val::Str(t)) => self.atexts[a] = t,
            _ => return Err("type mismatch"),
        }
        Ok(())
    }

    /// The variable named after NEXT, END FOR or EXIT, if one is.
    fn for_var(&mut self, p: usize, end: usize) -> R<(Option<usize>, usize)> {
        let q = self.ws(p, end);
        if q < end && (self.src[q].is_ascii_alphabetic() || self.src[q] >= 0x80) {
            let (v, p) = self.var(q, end)?;
            return Ok((Some(v.0), p));
        }
        Ok((None, p))
    }

    /// NEXT: the innermost FOR (or the one named) takes its next turn;
    /// when it is over, on after the NEXT (where a SuperBASIC epilogue
    /// may stand before END FOR).
    fn next_for(&mut self, host: &mut dyn Host, want: Option<usize>, p: usize) -> R<Flow> {
        // The innermost FOR (or the one named).
        while self.nfor > 0 {
            let f = self.fors[self.nfor - 1];
            if want.is_none_or(|w| w == f.0) {
                let v = self.nums[f.0] + f.2;
                self.nums[f.0] = v;
                let more = if f.2 >= 0 { v <= f.1 } else { v >= f.1 };
                if more {
                    return Ok(Flow::Resume(f.3, f.4).fix(self));
                }
                if f.5 != 0 {
                    // The next range of the list.
                    let (from, to, step, q) = self.for_range(host, f.5, self.lines[f.3].2)?;
                    let w = self.ws(q, self.lines[f.3].2);
                    let rest = if w < self.lines[f.3].2 && self.src[w] == b',' { w + 1 } else { 0 };
                    self.nums[f.0] = from;
                    self.fors[self.nfor - 1] = (f.0, to, step, f.3, f.4, rest);
                    return Ok(Flow::Resume(f.3, f.4).fix(self));
                }
                self.nfor -= 1;
                return Ok(Flow::Next(p));
            }
            self.nfor -= 1;
        }
        Err("NEXT without FOR")
    }

    /// Step 258 (B4): where the FOR loop of variable `v` that starts at
    /// (`l`, `p`) ends: after its `END FOR v`, or else after `NEXT v`.
    fn for_end(&self, v: usize, l: usize, p: usize) -> R<(usize, usize)> {
        let mut found = None;
        let (mut l, mut p) = (l, p);
        while l < self.count {
            let end = self.lines[l].2;
            let q = self.ws(p, end);
            let names = |s: &Self, r: usize| {
                let w = s.ws(r, end);
                w < end && (s.src[w].is_ascii_alphabetic() || s.src[w] >= 0x80) && s.var_index(w, end) == Some(v)
            };
            if let Some(r) = self.kw(q, end, "END").and_then(|r| self.kw(r, end, "FOR")) {
                if names(self, r) {
                    return Ok(self.next_stmt(l, q));
                }
            }
            if found.is_none() {
                if let Some(r) = self.kw(q, end, "NEXT") {
                    if names(self, r) {
                        found = Some(self.next_stmt(l, q));
                    }
                }
            }
            (l, p) = self.next_stmt(l, q);
        }
        found.ok_or("block without end")
    }

    /// Step 258 (B13): the next DATA item, as text (`"a, b"` in quotes,
    /// or what stands up to the next `,`, without spaces around it).
    fn next_datum(&mut self) -> R<Text> {
        if self.count == 0 {
            return Err("out of DATA");
        }
        let (mut l, mut p, mut inside) = self.data.unwrap_or((0, self.lines[0].1, false));
        while l < self.count {
            let end = self.lines[l].2;
            let q = self.ws(p, end);
            if !inside {
                if q < end && self.src[q] == b'@' {
                    // A label before DATA.
                    p = self.word(q + 1, end).1;
                    if self.ws(p, end) < end && self.src[self.ws(p, end)] != b':' {
                        continue;
                    }
                }
                if let Some(r) = self.kw(q, end, "DATA") {
                    (p, inside) = (r, true);
                } else {
                    (l, p) = self.next_stmt(l, q);
                }
                continue;
            }
            if q >= end || self.src[q] == b':' {
                inside = false;
                (l, p) = self.next_stmt(l, q);
                continue;
            }
            let mut t = Text::new();
            let mut r = q;
            if self.src[q] == b'"' {
                r += 1;
                while r < end && self.src[r] != b'"' {
                    r += 1;
                }
                t.push(&self.src[q + 1..r]);
                r = self.ws((r + 1).min(end), end);
            } else {
                while r < end && self.src[r] != b',' && self.src[r] != b':' {
                    r += 1;
                }
                let text = core::str::from_utf8(&self.src[q..r]).map_err(|_| "syntax error")?;
                t.push(text.trim_end().as_bytes());
            }
            // After a `,` the list goes on; otherwise it ends here.
            let more = r < end && self.src[r] == b',';
            self.data = Some((l, if more { r + 1 } else { r }, more));
            return Ok(t);
        }
        Err("out of DATA")
    }

    /// Step 258: whether what follows THEN (at `t`) opens a block: nothing,
    /// or BEGIN alone (B8: `IF c THEN BEGIN` ... `BEND`).
    fn block_then(&self, t: usize, end: usize) -> bool {
        let t = self.kw(t, end, "BEGIN").unwrap_or(t);
        self.ws(t, end) >= end
    }

    /// Step 258: what kind of block word starts the statement at `p`.
    fn block_word(&self, li: usize, p: usize) -> Word {
        let end = self.lines[li].2;
        let p = self.ws(p, end);
        let k = |w: &str| self.kw(p, end, w);
        if let Some(q) = k("END") {
            if self.kw(q, end, "IF").is_some() {
                return Word::EndIf;
            }
            if self.kw(q, end, "SELECT").is_some() {
                return Word::EndSelect;
            }
            if self.kw(q, end, "REPEAT").is_some() || self.kw(q, end, "WHILE").is_some() {
                return Word::LoopClose;
            }
            return Word::Other;
        }
        if k("ENDIF").is_some() || k("BEND").is_some() {
            return Word::EndIf;
        }
        if k("WEND").is_some() || k("UNTIL").is_some() || k("LOOP").is_some() {
            return Word::LoopClose;
        }
        if k("WHILE").is_some() || k("REPEAT").is_some() || k("DO").is_some() {
            return Word::LoopOpen;
        }
        if k("SELECT").is_some() {
            return Word::Select;
        }
        if k("ELSE").is_some() {
            return Word::Else;
        }
        if let Some(q) = k("IF") {
            // A block IF has nothing after its THEN.
            let mut quote = false;
            let mut i = q;
            let mut last_then = None;
            while i < end {
                quote ^= self.src[i] == b'"';
                if !quote && !self.src[i - 1].is_ascii_alphanumeric() {
                    if let Some(t) = self.kw(i, end, "THEN") {
                        last_then = Some(t);
                    }
                }
                i += 1;
            }
            if last_then.is_some_and(|t| self.block_then(t, end)) {
                return Word::IfOpen;
            }
            return Word::Other;
        }
        if p < end && self.src[p] == b'=' {
            return Word::Clause;
        }
        Word::Other
    }

    /// Step 258: walks on from the statement at (`li`, `pos`) to the word
    /// that ends or splits its block, skipping blocks inside. Gives the
    /// line, position and kind of what it found.
    fn scan(&self, li: usize, pos: usize, what: Scan) -> R<(usize, usize, Word)> {
        let (mut l, mut p) = self.next_stmt(li, pos);
        let mut depth = 0usize;
        while l < self.count {
            let w = self.block_word(l, p);
            let opens = matches!(
                (what, w),
                (Scan::IfFalse | Scan::IfEnd, Word::IfOpen)
                    | (Scan::LoopEnd, Word::LoopOpen)
                    | (Scan::Clause | Scan::SelectEnd, Word::Select)
            );
            let closes = matches!(
                (what, w),
                (Scan::IfFalse | Scan::IfEnd, Word::EndIf)
                    | (Scan::LoopEnd, Word::LoopClose)
                    | (Scan::Clause | Scan::SelectEnd, Word::EndSelect)
            );
            if opens {
                depth += 1;
            } else if closes && depth > 0 {
                depth -= 1;
            } else if depth == 0 {
                let found = closes || matches!((what, w), (Scan::IfFalse, Word::Else) | (Scan::Clause, Word::Clause));
                if found {
                    return Ok((l, p, w));
                }
            }
            (l, p) = self.next_stmt(l, p);
        }
        Err("block without end")
    }

    /// Step 258: carries on after the word found by `scan`: after an ELSE
    /// or a clause's `= …` it runs what follows; after an end word, what
    /// comes after it.
    fn after(&self, l: usize, p: usize, _w: Word) -> Flow {
        let (l, p) = self.next_stmt(l, p);
        Flow::Jump(l, p)
    }

    /// The name after REPEAT, END REPEAT or EXIT, as a small number (0
    /// for none), and the position after it.
    fn loop_name(&self, p: usize, end: usize) -> (u32, usize) {
        let mut q = self.ws(p, end);
        let mut h: u32 = 0;
        let start = q;
        while q < end && (self.src[q].is_ascii_alphanumeric() || self.src[q] == b'_') {
            h = h.wrapping_mul(31).wrapping_add(self.src[q].to_ascii_lowercase() as u32);
            q += 1;
        }
        if q == start {
            (0, p)
        } else {
            (h | 1, q)
        }
    }

    /// Step 258: WHILE/WEND, REPEAT/UNTIL, REPEAT name/END REPEAT name,
    /// DO/LOOP [WHILE|UNTIL], EXIT [name], ELSE and END IF of a block IF,
    /// SELECT ON with `= value` clauses, `= a TO b`, `= REMAINDER` and END
    /// SELECT. None when the statement is none of these.
    fn blocks(&mut self, host: &mut dyn Host, li: usize, p: usize, end: usize) -> Option<R<Flow>> {
        self.block_statement(host, li, p, end).transpose()
    }

    #[inline(never)]
    fn block_statement(&mut self, host: &mut dyn Host, li: usize, p: usize, end: usize) -> R<Option<Flow>> {
        let p = self.ws(p, end);
        // The END forms first: END alone still ends the program.
        if let Some(q) = self.kw(p, end, "END") {
            if let Some(r) = self.kw(q, end, "IF") {
                return Ok(Some(Flow::Next(r)));
            }
            // Step 259 (B14): END WHEN at the end of the handler stops
            // the program with the error (after RETRY or CONTINUE it is
            // not reached); met otherwise it does nothing.
            if let Some(r) = self.kw(q, end, "WHEN") {
                if self.in_handler && self.err.0 != 0 {
                    return Err(err_text(self.err.0));
                }
                return Ok(Some(Flow::Next(r)));
            }
            // Step 258 (B4): END FOR [v] ends a FOR like NEXT; once the
            // loop is over (its epilogue ran), it does nothing.
            if let Some(r) = self.kw(q, end, "FOR") {
                let (want, r) = self.for_var(r, end)?;
                if (0..self.nfor).any(|i| want.is_none_or(|w| w == self.fors[i].0)) {
                    return self.next_for(host, want, r).map(Some);
                }
                return Ok(Some(Flow::Next(r)));
            }
            if let Some(r) = self.kw(q, end, "SELECT") {
                self.selects = self.selects.saturating_sub(1);
                return Ok(Some(Flow::Next(r)));
            }
            if let Some(r) = self.kw(q, end, "REPEAT").or_else(|| self.kw(q, end, "WHILE")) {
                let (_, r) = self.loop_name(r, end);
                return self.loop_back(r).map(Some);
            }
            return Ok(None);
        }
        if let Some(q) = self.kw(p, end, "ENDIF").or_else(|| self.kw(p, end, "BEND")) {
            return Ok(Some(Flow::Next(q)));
        }
        if self.kw(p, end, "ELSE").is_some() {
            // Reached from the true part of a block IF: on after END IF.
            let (l, q, _) = self.scan(li, p, Scan::IfEnd)?;
            return Ok(Some(self.after(l, q, Word::EndIf)));
        }
        if let Some(q) = self.kw(p, end, "WHILE") {
            let (v, q) = self.expr(host, q, end)?;
            return self.loop_head(li, p, num(v)? != 0, 1, 0, q).map(Some);
        }
        if let Some(q) = self.kw(p, end, "REPEAT") {
            let (name, q) = self.loop_name(q, end);
            return self.loop_head(li, p, true, 2, name, q).map(Some);
        }
        if let Some(q) = self.kw(p, end, "DO") {
            let (go, q) = self.loop_test(host, q, end)?;
            return self.loop_head(li, p, go, 3, 0, q).map(Some);
        }
        if let Some(q) = self.kw(p, end, "WEND") {
            return self.loop_back(q).map(Some);
        }
        if let Some(q) = self.kw(p, end, "LOOP") {
            let (go, q) = self.loop_test(host, q, end)?;
            if go {
                return self.loop_back(q).map(Some);
            }
            self.nloop = self.nloop.checked_sub(1).ok_or("loop end without start")?;
            return Ok(Some(Flow::Next(q)));
        }
        if let Some(q) = self.kw(p, end, "UNTIL") {
            let (v, q) = self.expr(host, q, end)?;
            if num(v)? == 0 {
                return self.loop_back(q).map(Some);
            }
            self.nloop = self.nloop.checked_sub(1).ok_or("loop end without start")?;
            return Ok(Some(Flow::Next(q)));
        }
        // Step 258 (B4): NEXT name starts the named REPEAT loop's next
        // turn, from however deep inside it. NEXT of a FOR goes on below.
        if let Some(q) = self.kw(p, end, "NEXT") {
            let (name, _) = self.loop_name(q, end);
            if let Some(i) = (0..self.nloop).rev().find(|&i| name != 0 && self.loops[i].1 == name) {
                let (_, _, hl, hp) = self.loops[i];
                self.nloop = i;
                return Ok(Some(Flow::Jump(hl, hp)));
            }
        }
        if let Some(q) = self.kw(p, end, "EXIT") {
            let (name, _) = self.loop_name(q, end);
            // Step 258 (B4): EXIT v leaves FOR v, past its END FOR (so
            // past the epilogue too).
            if name != 0 && !(0..self.nloop).any(|i| self.loops[i].1 == name) {
                let w = self.ws(q, end);
                if let Some(v) = self.var_index(w, end) {
                    if let Some(j) = (0..self.nfor).rev().find(|&j| self.fors[j].0 == v) {
                        let (_, _, _, fl, fp, _) = self.fors[j];
                        self.nfor = j;
                        let (l, p) = self.for_end(v, fl, fp)?;
                        return Ok(Some(Flow::Jump(l, p)));
                    }
                }
            }
            let i =
                (0..self.nloop).rev().find(|&i| name == 0 || self.loops[i].1 == name).ok_or("EXIT outside a loop")?;
            let (_, _, hl, hp) = self.loops[i];
            self.nloop = i;
            let (l, q, _) = self.scan(hl, hp, Scan::LoopEnd)?;
            return Ok(Some(self.after(l, q, Word::LoopClose)));
        }
        if let Some(q) = self.kw(p, end, "SELECT") {
            let q = self.kw(q, end, "ON").unwrap_or(q);
            let (v, _) = self.expr(host, q, end)?;
            // Try the clauses in turn; the first that matches runs.
            let (mut l, mut c) = (li, p);
            loop {
                let (l2, c2, w) = self.scan(l, c, Scan::Clause)?;
                if w == Word::EndSelect {
                    return Ok(Some(self.after(l2, c2, w)));
                }
                let ce = self.lines[l2].2;
                let after_eq = self.ws(c2, ce) + 1;
                if let Some(body) = self.clause_matches(host, v, after_eq, ce)? {
                    self.selects += 1;
                    return Ok(Some(Flow::Jump(l2, body)));
                }
                (l, c) = (l2, c2);
            }
        }
        if p < end && self.src[p] == b'=' && self.selects > 0 {
            // The next clause: the one that ran is over.
            self.selects -= 1;
            let (l, q, _) = self.scan(li, p, Scan::SelectEnd)?;
            return Ok(Some(self.after(l, q, Word::EndSelect)));
        }
        Ok(None)
    }

    /// `WHILE c` / `UNTIL c` after DO or LOOP: whether to go on (true
    /// when there is neither).
    fn loop_test(&mut self, host: &mut dyn Host, q: usize, end: usize) -> R<(bool, usize)> {
        if let Some(r) = self.kw(q, end, "WHILE") {
            let (v, r) = self.expr(host, r, end)?;
            return Ok((num(v)? != 0, r));
        }
        if let Some(r) = self.kw(q, end, "UNTIL") {
            let (v, r) = self.expr(host, r, end)?;
            return Ok((num(v)? == 0, r));
        }
        Ok((true, q))
    }

    /// A loop's first statement: opens the loop, or skips past its end.
    fn loop_head(&mut self, li: usize, p: usize, go: bool, kind: u8, name: u32, q: usize) -> R<Flow> {
        if !go {
            let (l, e, _) = self.scan(li, p, Scan::LoopEnd)?;
            return Ok(self.after(l, e, Word::LoopClose));
        }
        if self.nloop == self.loops.len() {
            return Err("too deep");
        }
        self.loops[self.nloop] = (kind, name, li, p);
        self.nloop += 1;
        Ok(Flow::Next(q))
    }

    /// A loop's end word when the loop goes on: back to its first
    /// statement, which tests again (WHILE, DO) or just opens it (REPEAT).
    fn loop_back(&mut self, _q: usize) -> R<Flow> {
        self.nloop = self.nloop.checked_sub(1).ok_or("loop end without start")?;
        let (_, _, l, p) = self.loops[self.nloop];
        Ok(Flow::Jump(l, p))
    }

    /// Step 258: whether `= 1, 3 TO 5, "x"` or `= REMAINDER` matches `v`;
    /// where the clause's statements start when it does.
    #[inline(never)]
    fn clause_matches(&mut self, host: &mut dyn Host, v: Val, p: usize, end: usize) -> R<Option<usize>> {
        let body = |s: &Self, q: usize| -> usize {
            let q = s.ws(q, end);
            if q < end && s.src[q] == b':' {
                q + 1
            } else {
                q
            }
        };
        if let Some(q) = self.kw(p, end, "REMAINDER") {
            return Ok(Some(body(self, q)));
        }
        let mut q = p;
        let mut hit = false;
        loop {
            let (a, r) = self.add(host, q, end)?;
            let (b, r) = match self.kw(r, end, "TO") {
                Some(t) => self.add(host, t, end)?,
                None => (a, r),
            };
            let inside = match (v, a, b) {
                (Val::Num(x), Val::Num(lo), Val::Num(hi)) => lo <= x && x <= hi,
                (Val::Str(x), Val::Str(lo), Val::Str(hi)) => lo.as_str() <= x.as_str() && x.as_str() <= hi.as_str(),
                _ => return Err("type mismatch"),
            };
            hit |= inside;
            let r = self.ws(r, end);
            if r < end && self.src[r] == b',' {
                q = r + 1;
                continue;
            }
            return Ok(hit.then(|| body(self, r)));
        }
    }

    /// Step 260: `#n` (the `#` may be left out): the channel's index.
    fn channel(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(usize, usize)> {
        let p = self.ws(p, end);
        let p = if p < end && self.src[p] == b'#' { p + 1 } else { p };
        let (v, q) = self.unary(host, p, end)?;
        let c = num(v)?;
        if !(1..CHANNELS as i64).contains(&c) {
            return Err("bad channel");
        }
        Ok((c as usize, q))
    }

    /// Step 260: the file statements, or None when the statement is none
    /// of them. `OPEN_IN #n, path$` reads, `OPEN_NEW` makes a new file (an
    /// error if it is there), `OPEN_OVER` makes it new or empties it,
    /// `OPEN` writes after what the file holds (making it when needed).
    /// `INPUT #n, A$, B` reads a line into each variable. `CLOSE #n`, or
    /// `CLOSE` alone for every channel. `DELETE path$`.
    #[inline(never)]
    fn files(&mut self, host: &mut dyn Host, p: usize, end: usize) -> Option<R<usize>> {
        const OPENS: [&str; 4] = ["OPEN_IN", "OPEN_NEW", "OPEN_OVER", "OPEN"];
        for (k, name) in OPENS.iter().enumerate() {
            let Some(q) = self.kw(p, end, name) else { continue };
            return Some(self.open(host, k, q, end));
        }
        if let Some(q) = self.kw(p, end, "CLOSE") {
            let w = self.ws(q, end);
            if w >= end || self.src[w] == b':' {
                for c in self.chans.iter_mut() {
                    c.mode = 0;
                }
                return Some(Ok(w));
            }
            return Some(self.channel(host, w, end).map(|(c, q)| {
                self.chans[c].mode = 0;
                q
            }));
        }
        if let Some(q) = self.kw(p, end, "CHANNELS") {
            self.list_channels(host);
            return Some(Ok(q));
        }
        if let Some(q) = self.kw(p, end, "BGET") {
            return Some(self.bget(host, q, end));
        }
        if let Some(q) = self.kw(p, end, "BPUT") {
            return Some(self.bput(host, q, end));
        }
        if let Some(q) = self.kw(p, end, "TRUNCATE") {
            return Some(self.truncate(host, q, end));
        }
        if let Some(q) = self.kw(p, end, "DELETE") {
            return Some((|| {
                let (v, q) = self.expr(host, q, end)?;
                let Val::Str(t) = v else { return Err("type mismatch") };
                let r = host.file_delete(self.full(t).as_str());
                if r < 0 {
                    return Err(file_err(r));
                }
                Ok(q)
            })());
        }
        if let Some(q) = self.kw(p, end, "INPUT") {
            let w = self.ws(q, end);
            if w >= end || self.src[w] != b'#' {
                return Some(self.typed_input(host, w, end));
            }
            return Some(self.input(host, w, end));
        }
        None
    }

    /// Step 260 (B22, Toolkit II): `#n` and, after `\`, where in the file
    /// the next byte is read (or, for TRUNCATE, where the file ends).
    fn channel_at(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(usize, Option<u64>, usize)> {
        let (c, q) = self.channel(host, p, end)?;
        if self.chans[c].mode == 0 {
            return Err("channel not open");
        }
        let w = self.ws(q, end);
        if w < end && self.src[w] == b'\\' {
            let (v, r) = self.expr(host, w + 1, end)?;
            let at = num(v)?;
            if at < 0 {
                return Err("bad argument");
            }
            return Ok((c, Some(at as u64), r));
        }
        Ok((c, None, q))
    }

    /// Step 260 (B22): `BGET #n[\pos], a, b$`: one byte into each
    /// variable (a number gets 0 to 255, a text that one byte).
    #[inline(never)]
    fn bget(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (c, at, mut q) = self.channel_at(host, p, end)?;
        if self.chans[c].mode != 1 {
            return Err("channel not open");
        }
        if let Some(at) = at {
            self.chans[c].pos = at.min(self.chans[c].size);
        }
        loop {
            q = self.ws(q, end);
            if q >= end || self.src[q] != b',' {
                return Ok(q);
            }
            let (var, r) = self.var(q + 1, end)?;
            let (el, r) = self.element(host, var, r, end)?;
            q = r;
            let ch = self.chans[c];
            if ch.pos >= ch.size {
                return Err("end of file");
            }
            let mut b = [0u8; 1];
            let got = host.file_read(ch.path.as_str(), ch.pos, &mut b);
            if got <= 0 {
                return Err(if got < 0 { file_err(got) } else { "end of file" });
            }
            self.chans[c].pos += 1;
            let v = if var.1 {
                let mut t = Text::new();
                t.push(&b);
                Val::Str(t)
            } else {
                Val::Num(b[0] as i64)
            };
            self.put(var, el, v)?;
        }
    }

    /// Step 260 (B22): `BPUT #n, 72, "ej", 10`: a number is one byte (0 to
    /// 255), a text all its bytes; they go to the end of the file.
    #[inline(never)]
    fn bput(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (c, at, mut q) = self.channel_at(host, p, end)?;
        let ch = self.chans[c];
        if ch.mode != 2 {
            return Err("channel not open");
        }
        // Only at the end: the disk writes whole files (see TRUNCATE).
        if at.is_some_and(|a| a != ch.size) {
            return Err("not allowed");
        }
        loop {
            q = self.ws(q, end);
            if q >= end || self.src[q] != b',' {
                return Ok(q);
            }
            let (v, r) = self.expr(host, q + 1, end)?;
            q = r;
            let one;
            let bytes: &[u8] = match &v {
                Val::Num(n) if (0..256).contains(n) => {
                    one = [*n as u8];
                    &one
                }
                Val::Num(_) => return Err("bad argument"),
                Val::Str(t) => t.as_str().as_bytes(),
            };
            let r = host.file_write(ch.path.as_str(), bytes, true);
            if r < 0 {
                return Err(file_err(r));
            }
            self.chans[c].size += bytes.len() as u64;
        }
    }

    /// Step 260 (B22): `TRUNCATE #n[\pos]`: the file ends at `pos` (or at
    /// where the channel is). The disk has no call for it, so the part
    /// kept is copied out and back, 256 bytes at a time.
    #[inline(never)]
    fn truncate(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (c, at, q) = self.channel_at(host, p, end)?;
        let ch = self.chans[c];
        let keep = at.unwrap_or(if ch.mode == 1 { ch.pos } else { ch.size }).min(ch.size);
        if keep < ch.size {
            let mut tmp = ch.path;
            tmp.push(b".trunc");
            let copy = |host: &mut dyn Host, from: &str, to: &str| -> i64 {
                let mut done = 0u64;
                let mut first = true;
                while done < keep || first {
                    let mut b = [0u8; 256];
                    let want = ((keep - done) as usize).min(256);
                    let got = if want == 0 { 0 } else { host.file_read(from, done, &mut b[..want]) };
                    if got < 0 {
                        return got;
                    }
                    let w = host.file_write(to, &b[..got as usize], !first);
                    if w < 0 {
                        return w;
                    }
                    first = false;
                    if got == 0 {
                        break;
                    }
                    done += got as u64;
                }
                0
            };
            let r = copy(host, ch.path.as_str(), tmp.as_str());
            let r = if r < 0 { r } else { copy(host, tmp.as_str(), ch.path.as_str()) };
            host.file_delete(tmp.as_str());
            if r < 0 {
                return Err(file_err(r));
            }
        }
        self.chans[c].size = keep;
        self.chans[c].pos = self.chans[c].pos.min(keep);
        Ok(q)
    }

    #[inline(never)]
    fn open(&mut self, host: &mut dyn Host, kind: usize, p: usize, end: usize) -> R<usize> {
        let (c, q) = self.channel(host, p, end)?;
        let q = self.ws(q, end);
        if q >= end || self.src[q] != b',' {
            return Err("syntax error");
        }
        let (v, q) = self.expr(host, q + 1, end)?;
        let Val::Str(path) = v else { return Err("type mismatch") };
        // Microsoft BASIC's `OPEN #n, f$ FOR INPUT | OUTPUT | APPEND` too
        // (round 6): reads, makes or empties, adds to the end.
        let (kind, q) = match self.kw(q, end, "FOR") {
            Some(r) => match [("INPUT", 0), ("OUTPUT", 2), ("APPEND", 3)]
                .iter()
                .find_map(|&(w, k)| Some((k, self.kw(r, end, w)?)))
            {
                Some(f) => f,
                None => return Err("syntax error"),
            },
            None => (kind, q),
        };
        self.open_at(host, kind, c, path)?;
        Ok(q)
    }

    /// Opens `path` on channel `c` the way `kind` says (0 OPEN_IN, 1
    /// OPEN_NEW, 2 OPEN_OVER, 3 OPEN).
    fn open_at(&mut self, host: &mut dyn Host, kind: usize, c: usize, path: Text) -> R<()> {
        let path = self.full(path);
        let size = host.file_size(path.as_str());
        let size = match kind {
            0 if size < 0 => return Err(file_err(size)),
            0 => size as u64,
            1 if size >= 0 => return Err("already exists"),
            1 | 2 => {
                let r = host.file_write(path.as_str(), b"", false);
                if r < 0 {
                    return Err(file_err(r));
                }
                0
            }
            _ if size < 0 => {
                let r = host.file_write(path.as_str(), b"", false);
                if r < 0 {
                    return Err(file_err(r));
                }
                0
            }
            _ => size as u64,
        };
        self.chans[c] = Chan { path, mode: if kind == 0 { 1 } else { 2 }, pos: 0, size };
        Ok(())
    }

    /// Step 260: `CHANNELS` lists the open channels: number, way, file,
    /// position and length (Serbian when the carrier asks).
    #[inline(never)]
    fn list_channels(&self, host: &mut dyn Host) {
        let mut any = false;
        for (i, c) in self.chans.iter().enumerate() {
            if c.mode == 0 {
                continue;
            }
            any = true;
            let mut b = [0u8; 24];
            host.print("#");
            host.print(dec(i as i64, &mut b));
            let way = match (c.mode, self.serbian) {
                (3, false) => " dir  ",
                (3, true) => " fold ",
                (1, false) => " in   ",
                (1, true) => " čita ",
                (_, false) => " out  ",
                (_, true) => " piše ",
            };
            host.print(way);
            host.print(c.path.as_str());
            host.print(if self.serbian { "  na " } else { "  at " });
            let at = if c.mode == 1 { c.pos } else { c.size };
            host.print(dec(at as i64, &mut b));
            host.print(if self.serbian { " od " } else { " of " });
            host.print(dec(c.size as i64, &mut b));
            host.print("\n");
        }
        if !any {
            host.print(if self.serbian { "Nijedan kanal nije otvoren.\n" } else { "No channel is open.\n" });
        }
    }

    /// Step 260: `INPUT ["question";] A$, B`: asks on the screen and reads
    /// one typed line per variable (numbers through VAL). Each variable
    /// after the first, and the first without a question, asks with `? `.
    #[inline(never)]
    fn typed_input(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let mut q = self.ws(p, end);
        let mut asked = false;
        if q < end && self.src[q] == b'"' {
            let (v, r) = self.primary(host, q, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            host.print(t.as_str());
            let r = self.ws(r, end);
            if r >= end || (self.src[r] != b';' && self.src[r] != b',') {
                return Err("syntax error");
            }
            // `;` adds the question mark (as in Microsoft BASIC), `,` not.
            if self.src[r] == b';' {
                host.print("? ");
            }
            q = r + 1;
            asked = true;
        }
        loop {
            let (var, r) = self.var(q, end)?;
            if !asked {
                host.print("? ");
            }
            asked = false;
            let mut buf = [0u8; STR_MAX];
            let got = host.read_line(&mut buf);
            if got < 0 {
                return Err("no keyboard");
            }
            let mut t = Text::new();
            t.push(&buf[..(got as usize).min(STR_MAX)]);
            if var.1 {
                self.strs[var.0] = t;
            } else {
                self.nums[var.0] = num(func(6, &[Val::Str(t)], self.marks)?)?;
            }
            let r = self.ws(r, end);
            if r >= end || self.src[r] != b',' {
                return Ok(r);
            }
            q = r + 1;
        }
    }

    #[inline(never)]
    fn input(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (c, mut q) = self.channel(host, p, end)?;
        let mode = self.chans[c].mode;
        if mode != 1 && mode != 3 {
            return Err("channel not open");
        }
        loop {
            q = self.ws(q, end);
            if q >= end || (self.src[q] != b',' && self.src[q] != b';') {
                return Ok(q);
            }
            let (var, r) = self.var(q + 1, end)?;
            q = r;
            // Step 260 (B19): a folder's channel gives names.
            if mode == 3 {
                let (at, r) = self.element(host, var, q, end)?;
                q = r;
                self.dir_input(host, c, var, at)?;
                continue;
            }
            let ch = self.chans[c];
            if ch.pos >= ch.size {
                return Err("end of file");
            }
            let mut buf = [0u8; STR_MAX + 2];
            let got = host.file_read(ch.path.as_str(), ch.pos, &mut buf);
            if got <= 0 {
                return Err(if got < 0 { file_err(got) } else { "end of file" });
            }
            let got = got as usize;
            // One line: up to the newline, or as much as a text holds.
            let (line, used) = match buf[..got].iter().position(|&b| b == b'\n') {
                Some(i) => (&buf[..i.min(STR_MAX)], i + 1),
                None => (&buf[..got.min(STR_MAX)], got.min(STR_MAX)),
            };
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let mut t = Text::new();
            t.push(line);
            self.chans[c].pos += used as u64;
            if var.1 {
                self.strs[var.0] = t;
            } else {
                self.nums[var.0] = num(func(6, &[Val::Str(t)], self.marks)?)?;
            }
        }
    }

    /// A variable: (letter 0..25, is text), and the position after it.
    /// Step 258 (B12): the whole name counts (`ALPHA` and `A` are two
    /// variables; capitals do not matter); `$` makes it a text. A name
    /// seen for the first time gets its place.
    fn var(&mut self, p: usize, end: usize) -> R<((usize, bool), usize)> {
        let p = self.ws(p, end);
        if p >= end || !(self.src[p].is_ascii_alphabetic() || self.src[p] >= 0x80) {
            return Err("syntax error");
        }
        let mut q = p + 1;
        while q < end && name_byte(self.src[q]) {
            q += 1;
        }
        let text = q < end && self.src[q] == b'$';
        // Step 258 (B11): `count%` is a whole-number variable of its own
        // name (every number is whole in Neo BASIC for now).
        if !text && q < end && self.src[q] == b'%' {
            q += 1;
        }
        // Kept in small letters, so Brojač, BROJAČ and brojač are one.
        let mut folded = [0u8; NAME_MAX];
        let mut k = 0;
        for c in core::str::from_utf8(&self.src[p..q]).map_err(|_| "syntax error")?.chars() {
            for l in c.to_lowercase() {
                let mut b = [0u8; 4];
                let l = l.encode_utf8(&mut b).as_bytes();
                if k + l.len() > NAME_MAX {
                    return Err("name too long");
                }
                folded[k..k + l.len()].copy_from_slice(l);
                k += l.len();
            }
        }
        let name = &folded[..k];
        let after = if text { q + 1 } else { q };
        let found = self.names[..self.nnames].iter().position(|(n, len, t)| *t == text && &n[..*len as usize] == name);
        if let Some(i) = found {
            return Ok(((i, text), after));
        }
        if self.nnames == NAMES {
            return Err("too many names");
        }
        let i = self.nnames;
        self.names[i].0[..name.len()].copy_from_slice(name);
        (self.names[i].1, self.names[i].2) = (name.len() as u8, text);
        self.nums[i] = 0;
        self.strs[i] = Text::new();
        self.nnames += 1;
        Ok(((i, text), after))
    }

    fn expr(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.and(host, p, end)?;
        while let Some(q) = self.kw(p, end, "OR") {
            let (b, q) = self.and(host, q, end)?;
            a = Val::Num(((num(a)? != 0) || (num(b)? != 0)) as i64 * -1);
            p = q;
        }
        Ok((a, p))
    }

    fn and(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.not(host, p, end)?;
        while let Some(q) = self.kw(p, end, "AND") {
            let (b, q) = self.not(host, q, end)?;
            a = Val::Num(((num(a)? != 0) && (num(b)? != 0)) as i64 * -1);
            p = q;
        }
        Ok((a, p))
    }

    fn not(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        if let Some(q) = self.kw(p, end, "NOT") {
            let (v, q) = self.not(host, q, end)?;
            return Ok((Val::Num((num(v)? == 0) as i64 * -1), q));
        }
        self.compare(host, p, end)
    }

    fn compare(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.add(host, p, end)?;
        // Step 261: SuperBASIC's operator, `"ana" INSTR ime$`: where the
        // left text starts in the right one (0: nowhere), before any
        // comparison. The function form INSTR( ) is in `func`.
        if let Some(q) = self.kw(p, end, "INSTR") {
            let w = self.ws(q, end);
            if w < end && self.src[w] != b'(' {
                let (b, r) = self.add(host, q, end)?;
                a = func(3, &[b, a], self.marks)?;
                p = r;
            }
        }
        let q = self.ws(p, end);
        let two = if q + 1 < end { &self.src[q..q + 2] } else { &[][..] };
        let (op, len) = match (two, self.src.get(q)) {
            (b"<>", _) => (0, 2),
            (b"<=", _) => (1, 2),
            (b">=", _) => (2, 2),
            (_, Some(b'=')) if q < end => (3, 1),
            (_, Some(b'<')) if q < end => (4, 1),
            (_, Some(b'>')) if q < end => (5, 1),
            _ => return Ok((a, p)),
        };
        let (b, r) = self.add(host, q + len, end)?;
        let ord = match (a, b) {
            (Val::Num(x), Val::Num(y)) => x.cmp(&y),
            (Val::Str(x), Val::Str(y)) => x.as_str().cmp(y.as_str()),
            _ => return Err("type mismatch"),
        };
        use core::cmp::Ordering::*;
        let t = match op {
            0 => ord != Equal,
            1 => ord != Greater,
            2 => ord != Less,
            3 => ord == Equal,
            4 => ord == Less,
            _ => ord == Greater,
        };
        Ok((Val::Num(t as i64 * -1), r))
    }

    fn add(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.mul(host, p, end)?;
        loop {
            let q = self.ws(p, end);
            if q >= end || (self.src[q] != b'+' && self.src[q] != b'-') {
                return Ok((a, p));
            }
            let plus = self.src[q] == b'+';
            let (b, r) = self.mul(host, q + 1, end)?;
            a = match (a, b, plus) {
                (Val::Num(x), Val::Num(y), true) => Val::Num(x.wrapping_add(y)),
                (Val::Num(x), Val::Num(y), false) => Val::Num(x.wrapping_sub(y)),
                (Val::Str(mut x), Val::Str(y), true) => {
                    x.push(&y.b[..y.n]);
                    Val::Str(x)
                }
                _ => return Err("type mismatch"),
            };
            p = r;
        }
    }

    fn mul(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.unary(host, p, end)?;
        loop {
            let q = self.ws(p, end);
            let op = if q < end && (self.src[q] == b'*' || self.src[q] == b'/') {
                Some((self.src[q], q + 1))
            } else {
                self.kw(q, end, "MOD").map(|r| (b'%', r))
            };
            let Some((op, q)) = op else { return Ok((a, p)) };
            let (b, r) = self.unary(host, q, end)?;
            let (x, y) = (num(a)?, num(b)?);
            a = Val::Num(match op {
                b'*' => x.wrapping_mul(y),
                _ if y == 0 => return Err("division by zero"),
                b'/' => x / y,
                _ => x % y,
            });
            p = r;
        }
    }

    fn unary(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        let q = self.ws(p, end);
        if q < end && self.src[q] == b'-' {
            let (v, r) = self.unary(host, q + 1, end)?;
            return Ok((Val::Num(-num(v)?), r));
        }
        // Step 258 (B11): `%a+b*2` asks for whole-number sums, which every
        // sum is for now: the `%` is taken and changes nothing.
        if q < end && self.src[q] == b'%' {
            return self.unary(host, q + 1, end);
        }
        self.primary(host, q, end)
    }

    /// The built-in functions, out of `primary` so that its stack frame
    /// stays small for procedures calling procedures (step 258).
    #[inline(never)]
    fn builtin(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<Option<(Val, usize)>> {
        if let Some(r) = self.file_fn(host, p, end) {
            return r.map(Some);
        }
        if let Some(r) = self.par_fn(host, p, end) {
            return r.map(Some);
        }
        if let Some(q) = self.kw(p, end, "NEWOBJECT(") {
            let mut v = [Val::Num(0); 6];
            let (n, q) = self.vals(host, q, end, &mut v, true)?;
            let Val::Str(class) = v[0] else { return Err("type mismatch") };
            let parent = if n > 1 { num(v[1])? } else { -1 };
            let r = host.ui(UI_NEW, [parent, 0, 0, 0], class.as_str());
            return Ok(Some((Val::Num(if r == UI_NONE { -1 } else { r }), q)));
        }
        if let Some(q) = self.kw(p, end, "GETATTR(") {
            let mut v = [Val::Num(0); 6];
            let (n, q) = self.vals(host, q, end, &mut v, true)?;
            let Val::Str(attr) = v[1] else { return Err("type mismatch") };
            if n != 2 {
                return Err("syntax error");
            }
            let r = host.ui(UI_GET, [num(v[0])?, 0, 0, 0], attr.as_str());
            if r == UI_NONE {
                return Err("not found");
            }
            return Ok(Some((Val::Num(r), q)));
        }
        // Step 260: FOP_IN, FOP_NEW, FOP_OVER and FOPEN open like the
        // statements on the first free channel and give its number, or
        // give a negative error number (-10 not found ...) instead of
        // stopping the program. FTEST(path$) is 0 when the file is there.
        const FOPS: [&str; 5] = ["FOP_IN(", "FOP_NEW(", "FOP_OVER(", "FOPEN(", "FTEST("];
        for (kind, name) in FOPS.iter().enumerate() {
            let Some(q) = self.kw(p, end, name) else { continue };
            let (v, q) = self.expr(host, q, end)?;
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b')' {
                return Err("syntax error");
            }
            let Val::Str(path) = v else { return Err("type mismatch") };
            if kind == 4 {
                let r = host.file_size(self.full(path).as_str());
                return Ok(Some((Val::Num(if r < 0 { -err_number(file_err(r)) } else { 0 }), q + 1)));
            }
            let Some(c) = (1..CHANNELS).find(|&c| self.chans[c].mode == 0) else {
                return Ok(Some((Val::Num(-err_number("bad channel")), q + 1)));
            };
            let r = match self.open_at(host, kind, c, path) {
                Ok(()) => c as i64,
                Err(e) => -err_number(e),
            };
            return Ok(Some((Val::Num(r), q + 1)));
        }
        // Step 260: EOF(#n) is true (-1) once everything is read; FLEN(#n)
        // the file's length in bytes, FPOS(#n) where the next read starts
        // (for a file being written: its end).
        for (name, f) in [("EOF(", 0), ("FLEN(", 1), ("FPOS(", 2)] {
            let Some(q) = self.kw(p, end, name) else { continue };
            let (c, q) = self.channel(host, q, end)?;
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b')' {
                return Err("syntax error");
            }
            let ch = self.chans[c];
            if ch.mode == 0 {
                return Err("channel not open");
            }
            let v = match f {
                0 => -((ch.pos >= ch.size) as i64),
                1 => ch.size as i64,
                _ if ch.mode == 1 => ch.pos as i64,
                _ => ch.size as i64,
            };
            return Ok(Some((Val::Num(v), q + 1)));
        }
        // Step 261: DATE$, DAY$, TIME$ (each with an optional time in
        // seconds) and DATE, the clock itself (before the variables D, T).
        for (name, f) in [("DATE$", 0), ("DAY$", 1), ("TIME$", 2)] {
            let Some(mut q) = self.kw(p, end, name) else { continue };
            let mut t = self.now;
            let w = self.ws(q, end);
            if w < end && self.src[w] == b'(' {
                let (v, r) = self.expr(host, w + 1, end)?;
                let r = self.ws(r, end);
                if r >= end || self.src[r] != b')' {
                    return Err("syntax error");
                }
                t = num(v)?.max(0) as u64;
                q = r + 1;
            }
            let (y, mo, d, h, mi, s) = civil(t);
            let mut out = Text::new();
            match f {
                0 => {
                    let mut b = [0u8; 64];
                    let words = neo_locale::date(y, mo, d, self.serbian, &mut b);
                    // Without the day: "18. decembar 2026." / "18 December 2026".
                    out.push(words.split_once(", ").map_or(words, |w| w.1).as_bytes());
                }
                1 => {
                    let mut b = [0u8; 64];
                    let words = neo_locale::date(y, mo, d, self.serbian, &mut b);
                    out.push(words.split(',').next().unwrap_or("").as_bytes());
                }
                _ => {
                    for (i, v) in [h, mi, s].into_iter().enumerate() {
                        if i > 0 {
                            out.push(b":");
                        }
                        out.push(&[b'0' + (v / 10) as u8, b'0' + (v % 10) as u8]);
                    }
                }
            }
            return Ok(Some((Val::Str(out), q)));
        }
        if let Some(q) = self.kw(p, end, "DATE") {
            return Ok(Some((Val::Num(self.now as i64), q)));
        }
        // Step 259: ERR, ERL and ERR$ (before the variables E...).
        if let Some(q) = self.kw(p, end, "ERR$") {
            let mut t = Text::new();
            t.push(err_text(self.err.0).as_bytes());
            return Ok(Some((Val::Str(t), q)));
        }
        // Step 259 (B15, B16): ERNUM and ERLIN (Toolkit II), and ERR_xx,
        // true (-1) when the last error was of that kind.
        if let Some(q) = self.kw(p, end, "ERNUM") {
            return Ok(Some((Val::Num(self.err.0), q)));
        }
        if let Some(q) = self.kw(p, end, "ERLIN") {
            return Ok(Some((Val::Num(self.err.1 as i64), q)));
        }
        if let Some(q) = self.kw(p, end, "ERR_") {
            let (code, q) = self.word(q, end);
            let what = ERR_KINDS.iter().find(|k| k.0.as_bytes().eq_ignore_ascii_case(code)).ok_or("syntax error")?.1;
            let hit = self.err.0 != 0 && err_text(self.err.0) == what;
            return Ok(Some((Val::Num(-(hit as i64)), q)));
        }
        if let Some(q) = self.kw(p, end, "ERL") {
            return Ok(Some((Val::Num(self.err.1 as i64), q)));
        }
        if let Some(q) = self.kw(p, end, "ERR") {
            return Ok(Some((Val::Num(self.err.0), q)));
        }
        // Step 261: text and number functions with one to three arguments.
        const MANY: [&str; 20] = [
            "LEFT$(",
            "RIGHT$(",
            "MID$(",
            "INSTR(",
            "HEX$(",
            "BIN$(",
            "VAL(",
            "ASC(",
            "UPPER$(",
            "LOWER$(",
            "FILL$(",
            "TRIM$(",
            "PAD$(",
            "FDEC$(",
            "IDEC$(",
            "CDEC$(",
            "FEXP$(",
            "HEX(",
            "BIN(",
            "INSTR_CASE(",
        ];
        for (f, name) in MANY.iter().enumerate() {
            let Some(mut q) = self.kw(p, end, name) else { continue };
            let mut args = [Val::Num(0), Val::Num(0), Val::Num(0)];
            let mut n = 0;
            loop {
                let (v, r) = self.expr(host, q, end)?;
                if n == 3 {
                    return Err("syntax error");
                }
                args[n] = v;
                n += 1;
                let r = self.ws(r, end);
                if r < end && self.src[r] == b',' {
                    q = r + 1;
                    continue;
                }
                if r >= end || self.src[r] != b')' {
                    return Err("syntax error");
                }
                q = r + 1;
                break;
            }
            return Ok(Some((func(f, &args[..n], self.marks)?, q)));
        }
        if let Some(q) = self.kw(p, end, "FILTERS$(").or_else(|| self.kw(p, end, "FORMATI$(")) {
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b')' {
                return Err("syntax error");
            }
            let mut b = [0u8; 200];
            let n = host.formats(&mut b).min(b.len());
            let mut t = Text::new();
            t.push(&b[..n]);
            return Ok(Some((Val::Str(t), q + 1)));
        }
        let synonym = self.kw(p, end, "SYNONYM$(").or_else(|| self.kw(p, end, "SINONIM$("));
        if let Some(q) = synonym.or_else(|| self.kw(p, end, "SOUND$(")).or_else(|| self.kw(p, end, "ZVUK$(")) {
            let (v, q) = self.expr(host, q, end)?;
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b')' {
                return Err("syntax error");
            }
            let Val::Str(word) = v else { return Err("type mismatch") };
            let mut b = [0u8; 160];
            let n = match synonym {
                Some(_) => host.synonyms(word.as_str(), &mut b),
                None => host.sound(word.as_str(), &mut b[..24]),
            };
            let n = n.min(b.len());
            let mut t = Text::new();
            t.push(&b[..n]);
            return Ok(Some((Val::Str(t), q + 1)));
        }
        for (name, f) in [("LEN(", 0), ("ABS(", 1), ("STR$(", 2), ("CHR$(", 3)] {
            if let Some(q) = self.kw(p, end, name) {
                let (v, q) = self.expr(host, q, end)?;
                let q = self.ws(q, end);
                if q >= end || self.src[q] != b')' {
                    return Err("syntax error");
                }
                let out = match (f, v) {
                    (0, Val::Str(t)) => Val::Num(t.as_str().chars().count() as i64),
                    (1, Val::Num(n)) => Val::Num(n.abs()),
                    (2, Val::Num(n)) => {
                        let mut b = [0u8; 24];
                        let mut t = Text::new();
                        t.push(dec(n, &mut b).as_bytes());
                        Val::Str(t)
                    }
                    (3, Val::Num(n)) => {
                        let mut t = Text::new();
                        let mut b = [0u8; 4];
                        t.push(char::from_u32(n as u32).unwrap_or('?').encode_utf8(&mut b).as_bytes());
                        Val::Str(t)
                    }
                    _ => return Err("type mismatch"),
                };
                return Ok(Some((out, q + 1)));
            }
        }
        Ok(None)
    }

    fn primary(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<(Val, usize)> {
        let p = self.ws(p, end);
        if p >= end {
            return Err("syntax error");
        }
        let c = self.src[p];
        if c.is_ascii_digit() {
            let mut q = p;
            let mut n: i64 = 0;
            while q < end && self.src[q].is_ascii_digit() {
                n = n.wrapping_mul(10).wrapping_add((self.src[q] - b'0') as i64);
                q += 1;
            }
            return Ok((Val::Num(n), q));
        }
        if c == b'"' {
            let close = self.src[p + 1..end].iter().position(|&b| b == b'"').ok_or("syntax error")?;
            let mut t = Text::new();
            t.push(&self.src[p + 1..p + 1 + close]);
            return Ok((Val::Str(t), p + close + 2));
        }
        if c == b'(' {
            let (v, q) = self.expr(host, p + 1, end)?;
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b')' {
                return Err("syntax error");
            }
            return Ok((v, q + 1));
        }
        // The words: built-in functions, ERR, the clock, the channels.
        if c.is_ascii_alphabetic() {
            if let Some(r) = self.builtin(host, p, end)? {
                return Ok(r);
            }
        }
        if c.is_ascii_alphabetic() {
            // Step 258: a function of the program's own: area(3, 4), or
            // FN area(3, 4) as in BBC BASIC.
            let f = self.kw(p, end, "FN").unwrap_or(p);
            let (name, q) = self.word(f, end);
            let w = self.ws(q, end);
            if w < end && self.src[w] == b'(' {
                if let Some(def) = self.find_def(name, true) {
                    return self.call_fn(host, def, w + 1, end);
                }
            }
            let ((i, s), q) = self.var(p, end)?;
            // Step 258 (B9): an array's element, a(3) or m$(1, 2).
            if let (Some(at), r) = self.element(host, (i, s), q, end)? {
                return Ok((self.get_at((i, s), at), r));
            }
            // Step 258 (B9): ime$(1 TO 3), ime$(5 TO), ime$(TO 2), ime$(4).
            let w = self.ws(q, end);
            if s && w < end && self.src[w] == b'(' {
                let t = self.strs[i];
                let ((from, to), r) = self.slice(host, w + 1, end, t.as_str().chars().count())?;
                let st = t.as_str();
                let (a, b) = (char_at(st, from), char_at(st, to));
                return Ok((text_of(&st[a..b.max(a)]), r));
            }
            return Ok((if s { Val::Str(self.strs[i]) } else { Val::Num(self.nums[i]) }, q));
        }
        Err("syntax error")
    }
}

/// Step 815: the keywords in two languages. Each pair is the English
/// keyword and its Serbian word (Latin, with the letters it is written
/// with); Cyrillic and Latin without the marks are found too.
/// Inspired by: Hedy (Felienne Hermans, 2020), Logo in many languages
/// (1967 onwards), Scratch localised blocks (MIT, 2007).
pub const KEYWORDS: [(&str, &str); 25] = [
    ("PRINT", "ŠTAMPAJ"),
    ("IF", "AKO"),
    ("THEN", "ONDA"),
    ("GOTO", "IDINA"),
    ("GOSUB", "POZOVI"),
    ("RETURN", "VRATI"),
    ("FOR", "ZA"),
    ("TO", "DO"),
    ("STEP", "KORAK"),
    ("NEXT", "SLEDEĆI"),
    ("INPUT", "UNESI"),
    ("LET", "NEKA"),
    ("END", "KRAJ"),
    ("STOP", "STANI"),
    ("REM", "NAPOMENA"),
    ("DIM", "NIZ"),
    ("BEEP", "ZVUK"),
    ("OPEN", "OTVORI"),
    ("CLOSE", "ZATVORI"),
    ("EXIT", "IZAĐI"),
    ("RESUME", "NASTAVI"),
    ("ERROR", "GREŠKA"),
    ("APPEND", "DODAJ"),
    ("OUTPUT", "IZLAZ"),
    ("WHEN", "KADA"),
];

/// A word folded for comparing: lower case, Cyrillic written in Latin,
/// the marks dropped (š to s, ć and č to c, đ to dj). `None` if it does
/// not fit.
fn fold_word(word: &str, out: &mut [u8; 32]) -> Option<usize> {
    let mut n = 0;
    for c in word.chars() {
        let lower = c.to_lowercase().next().unwrap_or(c);
        let latin: &str = match lower {
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "g",
            'д' => "d",
            'ђ' | 'đ' => "dj",
            'е' => "e",
            'ж' | 'ž' => "z",
            'з' => "z",
            'и' => "i",
            'ј' => "j",
            'к' => "k",
            'л' => "l",
            'љ' => "lj",
            'м' => "m",
            'н' => "n",
            'њ' => "nj",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'ћ' | 'ć' | 'ч' | 'č' => "c",
            'у' => "u",
            'ф' => "f",
            'х' => "h",
            'ц' => "c",
            'џ' => "dz",
            'ш' | 'š' => "s",
            _ if lower.is_ascii_alphanumeric() => {
                let mut b = [0u8; 4];
                let t = lower.encode_utf8(&mut b);
                if n + 1 > out.len() {
                    return None;
                }
                out[n] = t.as_bytes()[0];
                n += 1;
                continue;
            }
            _ => return None,
        };
        if n + latin.len() > out.len() {
            return None;
        }
        out[n..n + latin.len()].copy_from_slice(latin.as_bytes());
        n += latin.len();
    }
    Some(n)
}

/// The Serbian word in Cyrillic capitals (from the Latin one).
fn cyrillic(latin: &str, out: &mut [u8; 48]) -> usize {
    let mut n = 0;
    let mut chars = latin.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied();
        let t = match (c, next) {
            ('L', Some('J')) => "Љ",
            ('N', Some('J')) => "Њ",
            ('D', Some('Ž')) => "Џ",
            _ => match c {
                'A' => "А",
                'B' => "Б",
                'V' => "В",
                'G' => "Г",
                'D' => "Д",
                'Đ' => "Ђ",
                'E' => "Е",
                'Ž' => "Ж",
                'Z' => "З",
                'I' => "И",
                'J' => "Ј",
                'K' => "К",
                'L' => "Л",
                'M' => "М",
                'N' => "Н",
                'O' => "О",
                'P' => "П",
                'R' => "Р",
                'S' => "С",
                'T' => "Т",
                'Ć' => "Ћ",
                'U' => "У",
                'F' => "Ф",
                'H' => "Х",
                'C' => "Ц",
                'Č' => "Ч",
                'Š' => "Ш",
                _ => "?",
            },
        };
        if matches!((c, next), ('L', Some('J')) | ('N', Some('J')) | ('D', Some('Ž'))) {
            chars.next();
        }
        if n + t.len() > out.len() {
            break;
        }
        out[n..n + t.len()].copy_from_slice(t.as_bytes());
        n += t.len();
    }
    n
}

/// Whether a program is written with Serbian keywords: one of the longer
/// Serbian words (four letters or more, or AKO) stands outside quotes.
/// Short words such as ZA and DO alone could be an English program's
/// variables, so they do not count.
pub fn is_serbian(src: &str) -> bool {
    let mut quote = false;
    let mut word = 0usize;
    let mut found = false;
    let b = src;
    let mut start = None;
    for (i, c) in b.char_indices().chain(core::iter::once((b.len(), ' '))) {
        if found {
            break;
        }
        let wordy = !quote && c.is_alphanumeric();
        match (start, wordy) {
            (None, true) => start = Some(i),
            (Some(s), false) => {
                let mut f = [0u8; 32];
                if let Some(k) = fold_word(&b[s..i], &mut f) {
                    found = KEYWORDS.iter().any(|(_, sr)| {
                        let mut g = [0u8; 32];
                        fold_word(sr, &mut g).is_some_and(|m| (m >= 4 || *sr == "AKO") && g[..m] == f[..k])
                    });
                }
                start = None;
                word += 1;
            }
            _ => {}
        }
        if c == '"' {
            quote = !quote;
        }
        if c == '\n' {
            quote = false;
        }
    }
    let _ = word;
    found
}

/// Which script the keywords are shown in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Words {
    English,
    Latin,
    Cyrillic,
}

/// Step 815: the program with its keywords in one language. Words in
/// quotes and after `REM` (or its Serbian word) stay as they are. Running
/// uses `Words::English`, so a child can write `ZA I = 1 DO 3` and a
/// friend reads the same file as `FOR I = 1 TO 3`.
pub fn keywords(src: &str, to: Words, out: &mut [u8]) -> Result<usize, &'static str> {
    let mut n = 0;
    let mut put = |t: &[u8]| -> Result<(), &'static str> {
        if n + t.len() > out.len() {
            return Err("program too long");
        }
        out[n..n + t.len()].copy_from_slice(t);
        n += t.len();
        Ok(())
    };
    for line in src.split_inclusive('\n') {
        let mut quote = false;
        let mut rest = false;
        let mut word_start: Option<usize> = None;
        let flush = |w: &str, rest: &mut bool, put: &mut dyn FnMut(&[u8]) -> Result<(), &'static str>| {
            let mut f = [0u8; 32];
            let found = fold_word(w, &mut f).and_then(|k| {
                let f = &f[..k];
                KEYWORDS.iter().find(|(en, sr)| {
                    let mut g = [0u8; 32];
                    en.as_bytes().eq_ignore_ascii_case(f) || fold_word(sr, &mut g).is_some_and(|m| &g[..m] == f)
                })
            });
            match found {
                Some((en, sr)) => {
                    if *en == "REM" {
                        *rest = true;
                    }
                    match to {
                        Words::English => put(en.as_bytes()),
                        Words::Latin => put(sr.as_bytes()),
                        Words::Cyrillic => {
                            let mut c = [0u8; 48];
                            let k = cyrillic(sr, &mut c);
                            put(&c[..k])
                        }
                    }
                }
                None => put(w.as_bytes()),
            }
        };
        for (i, c) in line.char_indices() {
            if rest {
                break;
            }
            let wordy = !quote && c.is_alphanumeric();
            match (word_start, wordy) {
                (None, true) => word_start = Some(i),
                (Some(s), false) => {
                    flush(&line[s..i], &mut rest, &mut put)?;
                    word_start = None;
                }
                _ => {}
            }
            if word_start.is_none() {
                if rest {
                    put(&line.as_bytes()[i..])?;
                    break;
                }
                if c == '"' {
                    quote = !quote;
                }
                if c == '\'' && !quote {
                    put(&line.as_bytes()[i..])?;
                    rest = true;
                    break;
                }
                let mut b = [0u8; 4];
                put(c.encode_utf8(&mut b).as_bytes())?;
            }
        }
        if let Some(s) = word_start {
            if !rest {
                flush(&line[s..], &mut rest, &mut put)?;
            }
        }
    }
    Ok(n)
}

fn num(v: Val) -> R<i64> {
    match v {
        Val::Num(n) => Ok(n),
        Val::Str(_) => Err("type mismatch"),
    }
}

/// Step 259: the error numbers (as ERR gives them) and their words.
const ERRORS: [(&str, i64); 27] = [
    ("syntax error", 1),
    ("type mismatch", 2),
    ("division by zero", 3),
    ("no such line", 4),
    ("RETURN without GOSUB", 5),
    ("NEXT without FOR", 6),
    ("too deep", 7),
    ("bad argument", 8),
    ("RESUME without an error", 9),
    ("not found", 10),
    ("already exists", 11),
    ("channel not open", 12),
    ("bad channel", 13),
    ("end of file", 14),
    ("not allowed", 15),
    ("disk full", 16),
    ("no keyboard", 17),
    ("block without end", 18),
    ("EXIT outside a loop", 19),
    ("loop end without start", 20),
    ("name too long", 21),
    ("too many names", 22),
    ("out of DATA", 23),
    ("out of range", 24),
    ("out of memory", 25),
    ("no such port", 26),
    ("the program refused it", 27),
];

/// Step 260: a Host's FILE_* code as an error.
fn file_err(code: i64) -> &'static str {
    match code {
        FILE_NOT_FOUND => "not found",
        FILE_FULL => "disk full",
        _ => "not allowed",
    }
}

/// Step 260: PRINT #n's output, gathered and written to the file in
/// pieces of up to 256 bytes (the host appends each piece).
struct FileOut<'a> {
    host: &'a mut dyn Host,
    path: &'a str,
    buf: [u8; 256],
    n: usize,
    written: u64,
    err: i64,
}

impl FileOut<'_> {
    fn flush(&mut self) {
        if self.n > 0 && self.err == 0 {
            let r = self.host.file_write(self.path, &self.buf[..self.n], true);
            if r < 0 {
                self.err = r;
            } else {
                self.written += self.n as u64;
            }
        }
        self.n = 0;
    }
}

impl Host for FileOut<'_> {
    fn print(&mut self, text: &str) {
        for &b in text.as_bytes() {
            if self.n == self.buf.len() {
                self.flush();
            }
            self.buf[self.n] = b;
            self.n += 1;
        }
    }
    fn dos(&mut self, command: &str) -> i64 {
        self.host.dos(command)
    }
    fn lux(&mut self, words: &str) -> i64 {
        self.host.lux(words)
    }
    fn address(&mut self, port: &str, words: &str) -> i64 {
        self.host.address(port, words)
    }
    fn now(&mut self) -> u64 {
        self.host.now()
    }
    fn file_read(&mut self, path: &str, offset: u64, buf: &mut [u8]) -> i64 {
        self.host.file_read(path, offset, buf)
    }
    fn file_size(&mut self, path: &str) -> i64 {
        self.host.file_size(path)
    }
    fn file_write(&mut self, path: &str, data: &[u8], append: bool) -> i64 {
        // What PRINT # gathered goes first, so the file keeps its order.
        self.flush();
        self.host.file_write(path, data, append)
    }
    fn file_delete(&mut self, path: &str) -> i64 {
        self.host.file_delete(path)
    }
    fn read_line(&mut self, buf: &mut [u8]) -> i64 {
        self.host.read_line(buf)
    }
}

/// Step 258 (B10): keywords that may be shortened, and how many letters
/// are enough (SuperBASIC shows them as DEFine, PROCedure, FUNCtion,
/// LOCal, REPeat, SELect, RETurn).
const SHORT: [(&str, usize); 7] =
    [("DEFINE", 3), ("PROCEDURE", 4), ("FUNCTION", 4), ("LOCAL", 3), ("REPEAT", 3), ("SELECT", 3), ("RETURN", 3)];

/// Step 258 (B10): the other words Neo BASIC knows, shown in capitals by
/// `show_keywords`.
const WORDS: [&str; 90] = [
    "NEWOBJECT",
    "SETATTR",
    "GETATTR",
    "NOTIFY",
    "PRINT",
    "LET",
    "IF",
    "THEN",
    "ELSE",
    "GOTO",
    "GOSUB",
    "GO",
    "TO",
    "SUB",
    "FOR",
    "STEP",
    "NEXT",
    "END",
    "STOP",
    "REM",
    "AND",
    "OR",
    "NOT",
    "MOD",
    "WHILE",
    "WEND",
    "UNTIL",
    "DO",
    "LOOP",
    "EXIT",
    "ON",
    "REMAINDER",
    "DEF",
    "PROC",
    "FN",
    "ENDPROC",
    "INPUT",
    "DIM",
    "MAT",
    "BEEP",
    "DATA",
    "READ",
    "RESTORE",
    "WHEN",
    "ERROR",
    "TRAP",
    "RESUME",
    "RETRY",
    "CONTINUE",
    "REPORT",
    "OPEN",
    "OPEN_IN",
    "OPEN_NEW",
    "OPEN_OVER",
    "OPEN_DIR",
    "CLOSE",
    "DELETE",
    "COPY",
    "RENAME",
    "BEGIN",
    "BEND",
    "ENDIF",
    "DOS",
    "LUX",
    "TROPHY",
    "ODLICJA",
    "ARENA22",
    "GAMESOUND",
    "AMBIENT",
    "RADIO",
    "PRODUCTION",
    "CHART",
    "GRAFIKON",
    "CATCH",
    "ACCESS",
    "KEYREPEAT",
    "MOUSE",
    "OSK",
    "QUILLSTATS",
    "QUILLCODES",
    "QUILLKEYS",
    "QUILLFIX",
    "QUILLWRITE",
    "QUILLSHOW",
    "ADDRESS",
    "ZVUKIGRE",
    "CHANNELS",
    "BGET",
    "BPUT",
    "TRUNCATE",
];

/// Step 258 (B10): a line of a program as a listing shows it: short and
/// long keywords written out in SuperBASIC's way (`def proc` becomes
/// `DEFine PROCedure`), other keywords in capitals, names, texts and
/// remarks as typed. Into `out`; the part that fits.
pub fn show_keywords<'o>(line: &str, out: &'o mut [u8; 256]) -> &'o str {
    let b = line.as_bytes();
    let mut n = 0;
    let mut put = |s: &[u8], n: &mut usize| {
        let k = s.len().min(out.len() - *n);
        out[*n..*n + k].copy_from_slice(&s[..k]);
        *n += k;
    };
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'"' {
            let close = b[i + 1..].iter().position(|&x| x == b'"').map_or(b.len(), |k| i + 2 + k);
            put(&b[i..close], &mut n);
            i = close;
            continue;
        }
        if c == b'\'' {
            put(&b[i..], &mut n);
            break;
        }
        if !c.is_ascii_alphabetic() || (i > 0 && name_byte(b[i - 1])) {
            put(&b[i..i + 1], &mut n);
            i += 1;
            continue;
        }
        let mut j = i;
        while j < b.len() && (b[j].is_ascii_alphabetic() || b[j] == b'_') {
            j += 1;
        }
        let w = &b[i..j];
        let after_name = j < b.len() && (name_byte(b[j]) || matches!(b[j], b'$' | b'%'));
        let short = SHORT
            .iter()
            .find(|(f, m)| w.len() >= *m && w.len() <= f.len() && f.as_bytes()[..w.len()].eq_ignore_ascii_case(w));
        match short {
            Some((f, m)) if !after_name => {
                let mut word = [0u8; 16];
                for (k, ch) in f.bytes().enumerate() {
                    word[k] = if k < *m { ch } else { ch.to_ascii_lowercase() };
                }
                put(&word[..f.len()], &mut n);
            }
            _ if !after_name && WORDS.iter().any(|k| k.as_bytes().eq_ignore_ascii_case(w)) => {
                let mut word = [0u8; 16];
                for (k, ch) in w.iter().enumerate().take(16) {
                    word[k] = ch.to_ascii_uppercase();
                }
                put(&word[..w.len().min(16)], &mut n);
                if w.eq_ignore_ascii_case(b"REM") {
                    put(&b[j..], &mut n);
                    break;
                }
            }
            _ => put(w, &mut n),
        }
        i = j;
    }
    let mut k = n;
    while k > 0 && core::str::from_utf8(&out[..k]).is_err() {
        k -= 1;
    }
    core::str::from_utf8(&out[..k]).unwrap_or("")
}

/// Step 259 (B16): Toolkit II's ERR_xx names and the Neo BASIC errors
/// they stand for.
const ERR_KINDS: [(&str, &str); 12] = [
    ("NF", "not found"),
    ("EX", "already exists"),
    ("EF", "end of file"),
    ("DF", "disk full"),
    ("NO", "channel not open"),
    ("BP", "bad argument"),
    ("OR", "out of range"),
    ("OM", "out of memory"),
    ("XP", "syntax error"),
    ("OV", "division by zero"),
    ("RO", "not allowed"),
    ("BL", "no such line"),
];

fn err_number(what: &str) -> i64 {
    ERRORS.iter().find(|e| e.0 == what).map_or(99, |e| e.1)
}

fn err_text(n: i64) -> &'static str {
    ERRORS.iter().find(|e| e.1 == n).map_or(if n == 0 { "" } else { "error" }, |e| e.0)
}

fn text_of(s: &str) -> Val {
    let mut t = Text::new();
    t.push(s.as_bytes());
    Val::Str(t)
}

/// The byte where character `i` (from 0) of `s` starts.
fn char_at(s: &str, i: usize) -> usize {
    s.char_indices().nth(i).map_or(s.len(), |(b, _)| b)
}

/// Step 261: LEFT$, RIGHT$, MID$, INSTR, HEX$, BIN$, VAL, ASC, UPPER$,
/// LOWER$, FILL$, TRIM$, PAD$, FDEC$, IDEC$, CDEC$, FEXP$, HEX, BIN,
/// INSTR_CASE (numbered as in `MANY`). Positions count characters from 1,
/// so `MID$("Đurđevdan", 1, 2)` is "Đu".
fn func(f: usize, a: &[Val], marks: Marks) -> R<Val> {
    let s = |i: usize| -> R<&str> {
        match a.get(i) {
            Some(Val::Str(t)) => Ok(t.as_str()),
            _ => Err("type mismatch"),
        }
    };
    let n = |i: usize| -> R<i64> {
        match a.get(i) {
            Some(Val::Num(x)) => Ok(*x),
            _ => Err("type mismatch"),
        }
    };
    let need = |k: core::ops::RangeInclusive<usize>| if k.contains(&a.len()) { Ok(()) } else { Err("bad argument") };
    match f {
        0 | 1 => {
            need(2..=2)?;
            let (t, k) = (s(0)?, n(1)?.max(0) as usize);
            let len = t.chars().count();
            Ok(text_of(if f == 0 { &t[..char_at(t, k)] } else { &t[char_at(t, len.saturating_sub(k))..] }))
        }
        2 => {
            need(2..=3)?;
            let t = s(0)?;
            let from = (n(1)?.max(1) - 1) as usize;
            let len = t.chars().count();
            let k = if a.len() == 3 { n(2)?.max(0) as usize } else { len };
            let start = char_at(t, from);
            let stop = char_at(t, (from + k).min(len));
            Ok(text_of(&t[start..stop.max(start)]))
        }
        3 => {
            need(2..=2)?;
            let (t, find) = (s(0)?, s(1)?);
            Ok(Val::Num(t.find(find).map_or(0, |b| t[..b].chars().count() as i64 + 1)))
        }
        4 | 5 => {
            need(1..=1)?;
            let v = n(0)? as u64;
            let base = if f == 4 { 16 } else { 2 };
            let mut b = [0u8; 64];
            let mut i = 64;
            let mut u = v;
            loop {
                i -= 1;
                b[i] = b"0123456789ABCDEF"[(u % base) as usize];
                u /= base;
                if u == 0 {
                    break;
                }
            }
            Ok(text_of(core::str::from_utf8(&b[i..]).unwrap_or("0")))
        }
        6 => {
            need(1..=1)?;
            let t = s(0)?.trim();
            let (neg, d) = match t.strip_prefix('-') {
                Some(r) => (true, r),
                None => (false, t),
            };
            let mut v: i64 = 0;
            for c in d.bytes().take_while(u8::is_ascii_digit) {
                v = v.wrapping_mul(10).wrapping_add((c - b'0') as i64);
            }
            Ok(Val::Num(if neg { -v } else { v }))
        }
        7 => {
            need(1..=1)?;
            Ok(Val::Num(s(0)?.chars().next().map_or(0, |c| c as i64)))
        }
        8 | 9 => {
            need(1..=1)?;
            let mut out = Text::new();
            for c in s(0)?.chars() {
                // Serbian letters too: č, ć, đ, š, ž and Cyrillic.
                let mut b = [0u8; 4];
                if f == 8 {
                    for u in c.to_uppercase() {
                        out.push(u.encode_utf8(&mut b).as_bytes());
                    }
                } else {
                    for l in c.to_lowercase() {
                        out.push(l.encode_utf8(&mut b).as_bytes());
                    }
                }
            }
            Ok(Val::Str(out))
        }
        11 => {
            need(1..=1)?;
            Ok(text_of(s(0)?.trim_matches(' ')))
        }
        12 => {
            // PAD$(text$, width): spaces after up to width characters;
            // a negative width puts them before (right-aligned). Longer
            // text is cut to the width.
            need(2..=2)?;
            let (t, w) = (s(0)?, n(1)?.clamp(-(STR_MAX as i64), STR_MAX as i64));
            let k = w.unsigned_abs() as usize;
            let len = t.chars().count();
            let mut out = Text::new();
            if w < 0 {
                out.push(&FILL.as_bytes()[..k.saturating_sub(len)]);
            }
            out.push(&t.as_bytes()[..char_at(t, k)]);
            if w > 0 {
                out.push(&FILL.as_bytes()[..k.saturating_sub(len)]);
            }
            Ok(Val::Str(out))
        }
        13..=16 => {
            // FDEC$(value, field, places): the whole number with places
            // decimals of 0. IDEC$: value counted in 1/10^places (cents:
            // IDEC$(12345, 8, 2) is "  123.45"). CDEC$: IDEC$ with
            // thousands marks. FEXP$: exponent form, rounded.
            need(3..=3)?;
            let (v, field, places) = (n(0)?, n(1)?.clamp(0, STR_MAX as i64) as usize, n(2)?.clamp(0, 18) as u32);
            let mut w = Out::new();
            match f {
                13 => fixed(&mut w, v, 0, places, false, marks),
                14 => fixed(&mut w, v, places, places, false, marks),
                15 => fixed(&mut w, v, places, places, true, marks),
                _ => exp(&mut w, v, places, marks),
            }
            let mut out = Text::new();
            out.push(w.right(field).as_bytes());
            Ok(Val::Str(out))
        }
        17 | 18 => {
            // HEX("ff") and BIN("101"): text back to a number; stops at the
            // first character that is not a digit of that base.
            need(1..=1)?;
            let base = if f == 17 { 16 } else { 2 };
            let mut v: i64 = 0;
            for c in s(0)?.trim().chars() {
                let Some(d) = c.to_digit(base) else { break };
                v = v.wrapping_mul(base as i64).wrapping_add(d as i64);
            }
            Ok(Val::Num(v))
        }
        19 => {
            // INSTR_CASE: INSTR that does not mind capitals (Serbian too).
            need(2..=2)?;
            let (t, find) = (fold(s(0)?), fold(s(1)?));
            let (t, find) = (t.as_str(), find.as_str());
            Ok(Val::Num(t.find(find).map_or(0, |b| t[..b].chars().count() as i64 + 1)))
        }
        _ => {
            need(2..=2)?;
            let (t, k) = (s(0)?, n(1)?.clamp(0, STR_MAX as i64));
            let mut out = Text::new();
            for _ in 0..k {
                out.push(t.as_bytes());
            }
            Ok(Val::Str(out))
        }
    }
}

/// Seconds since 1970 to (year, month, day, hour, minute, second), the
/// Gregorian calendar (Howard Hinnant's days-from-civil, inverted).
fn civil(t: u64) -> (u64, u64, u64, u64, u64, u64) {
    let days = (t / 86_400) as i64;
    let rem = t % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    (y as u64, m as u64, d as u64, rem / 3600, rem / 60 % 60, rem % 60)
}

/// Spaces to pad with (as long as a text can be).
const FILL: &str = "                                                                                ";

/// Step 261: which marks group thousands and start the decimals.
#[derive(Clone, Copy)]
struct Marks {
    thousands: u8,
    decimal: u8,
}

impl Marks {
    const ENGLISH: Marks = Marks { thousands: b',', decimal: b'.' };
    const SERBIAN: Marks = Marks { thousands: b'.', decimal: b',' };
}

/// A small line being written: numbers are built here, then placed.
struct Out {
    b: [u8; STR_MAX],
    n: usize,
    /// More was written than fits: the field shows stars.
    over: bool,
}

impl Out {
    fn new() -> Out {
        Out { b: [0; STR_MAX], n: 0, over: false }
    }
    fn put(&mut self, c: u8) {
        if self.n == STR_MAX {
            self.over = true;
            return;
        }
        self.b[self.n] = c;
        self.n += 1;
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    /// Right-aligned in `field` characters (0: as wide as it is); stars
    /// when it does not fit, so a wrong number is never shown cut.
    fn right(&mut self, field: usize) -> &str {
        if field == 0 && !self.over {
            return self.as_str();
        }
        if self.over || self.n > field {
            self.b[..field].fill(b'*');
            self.n = field;
            return self.as_str();
        }
        let pad = field - self.n;
        self.b.copy_within(..self.n, pad);
        self.b[..pad].fill(b' ');
        self.n = field;
        self.as_str()
    }
}

/// Step 261: `v`, counted in 1/10^`scale`, with `places` decimals
/// (`scale` is 0 or `places`), thousands marks when `group`.
fn fixed(w: &mut Out, v: i64, scale: u32, places: u32, group: bool, marks: Marks) {
    let mut u = v.unsigned_abs() as u128 * 10u128.pow(places - scale);
    let mut d = [0u8; 40];
    let mut k = 0;
    loop {
        d[k] = b'0' + (u % 10) as u8;
        u /= 10;
        k += 1;
        if u == 0 && k > places as usize {
            break;
        }
    }
    // d holds the digits backwards: the decimals first, then the whole part.
    if v < 0 {
        w.put(b'-');
    }
    let places = places as usize;
    for i in (0..k).rev() {
        w.put(d[i]);
        if group && i > places && (i - places).is_multiple_of(3) {
            w.put(marks.thousands);
        }
        if i == places && places > 0 {
            w.put(marks.decimal);
        }
    }
}

/// Step 261: `v` as `d.ddE+XX` with `places` decimals, rounded half up.
fn exp(w: &mut Out, v: i64, places: u32, marks: Marks) {
    let mut d = [0u8; 20];
    let mut k = 0;
    let mut u = v.unsigned_abs();
    loop {
        d[k] = (u % 10) as u8;
        u /= 10;
        k += 1;
        if u == 0 {
            break;
        }
    }
    d[..k].reverse();
    let mut e = k as i64 - 1;
    // The digits kept: places + 1 of them, rounded on the next one.
    let keep = places as usize + 1;
    let mut m = [0u8; 20];
    for (i, x) in m.iter_mut().enumerate().take(keep.min(20)) {
        *x = if i < k { d[i] } else { 0 };
    }
    if keep < k && d[keep] >= 5 {
        let mut i = keep;
        loop {
            if i == 0 {
                // 9.99 rounded up is 10.0: one more for the exponent.
                m[0] = 1;
                e += 1;
                break;
            }
            i -= 1;
            if m[i] == 9 {
                m[i] = 0;
            } else {
                m[i] += 1;
                break;
            }
        }
    }
    if v < 0 {
        w.put(b'-');
    }
    for (i, x) in m.iter().enumerate().take(keep.min(20)) {
        w.put(b'0' + x);
        if i == 0 && places > 0 {
            w.put(marks.decimal);
        }
    }
    w.put(b'E');
    w.put(if e < 0 { b'-' } else { b'+' });
    let e = e.unsigned_abs();
    if e < 10 {
        w.put(b'0');
    }
    let mut b = [0u8; 24];
    for c in dec(e as i64, &mut b).bytes() {
        w.put(c);
    }
}

/// Small letters, Serbian Latin and Cyrillic too (for INSTR_CASE).
fn fold(s: &str) -> Text {
    let mut out = Text::new();
    let mut b = [0u8; 4];
    for c in s.chars() {
        for l in c.to_lowercase() {
            out.push(l.encode_utf8(&mut b).as_bytes());
        }
    }
    out
}

/// Step 261: writes PRINT_USING's template with the values in its fields.
fn using(host: &mut dyn Host, tpl: &str, vals: &[Val], marks: Marks) -> R<()> {
    let t = tpl.as_bytes();
    let has_field = t.iter().any(|&c| c == b'#' || c == b'&');
    if !vals.is_empty() && !has_field {
        return Err("bad argument");
    }
    let mut next = 0;
    let mut i = 0;
    let mut plain = 0;
    loop {
        if i >= t.len() {
            host.print(&tpl[plain..]);
            // More values than fields: the template once more.
            if next == 0 || next >= vals.len() {
                return Ok(());
            }
            i = 0;
            plain = 0;
            continue;
        }
        let c = t[i];
        if c == b'\\' && i + 1 < t.len() {
            host.print(&tpl[plain..i]);
            i += 1;
            plain = i;
            // Step past the whole character (it may be č or ж).
            i += tpl[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let field_start = c == b'#' || c == b'&' || (c == b'.' && t.get(i + 1) == Some(&b'#'));
        if !field_start {
            i += 1;
            continue;
        }
        host.print(&tpl[plain..i]);
        let Some(v) = vals.get(next) else {
            // Fewer values than fields: the line ends here.
            return Ok(());
        };
        next += 1;
        if c == b'&' {
            match *v {
                Val::Str(s) => host.print(s.as_str()),
                Val::Num(n) => {
                    let mut b = [0u8; 24];
                    host.print(dec(n, &mut b));
                }
            }
            i += 1;
            plain = i;
            continue;
        }
        // A number field: #, and . or , with a # after them.
        let start = i;
        let (mut places, mut point, mut group) = (0u32, false, false);
        while i < t.len() {
            let c = t[i];
            let joins = t.get(i + 1) == Some(&b'#');
            if c == b'#' {
                if point {
                    places += 1;
                }
            } else if c == b'.' && joins && !point {
                point = true;
            } else if c == b',' && joins && !point {
                group = true;
            } else {
                break;
            }
            i += 1;
        }
        let Val::Num(n) = *v else { return Err("type mismatch") };
        let mut w = Out::new();
        fixed(&mut w, n, 0, places, group, marks);
        host.print(w.right(i - start));
        plain = i;
    }
}

/// A number as text.
/// Step 265: `BASIC RENUM`: the program numbered anew from `start` by
/// `step`, the numbers after GOTO, GOSUB, THEN and RESUME changed with
/// it (a REM or `'` comment is left as it is). The new text goes to `out`.
pub fn renum(src: &str, start: u32, step: u32, out: &mut [u8]) -> Result<usize, &'static str> {
    let mut lines = [(0u32, 0usize, 0usize); LINES];
    let count = split_lines(src, &mut lines).ok_or("program too long")?;
    let s = src.as_bytes();
    let new_of =
        |old: i64| (0..count).find(|&i| lines[i].0 as i64 == old).map(|i| start as u64 + i as u64 * step as u64);
    let mut n = 0;
    let mut put = |s: &[u8]| -> Result<(), &'static str> {
        if n + s.len() > out.len() {
            return Err("program too long");
        }
        out[n..n + s.len()].copy_from_slice(s);
        n += s.len();
        Ok(())
    };
    for (at, &(_, body, end)) in lines[..count].iter().enumerate() {
        let mut d = [0u8; 24];
        put(dec((start as u64 + at as u64 * step as u64) as i64, &mut d).as_bytes())?;
        put(b" ")?;
        let mut p = ws_at(s, body, end);
        let mut quote = false;
        while p < end {
            let c = s[p];
            if c == b'"' {
                quote = !quote;
            }
            if !quote
                && (c == b'\'' || kw_at(s, p, end, "REM").is_some() && (p == body || !s[p - 1].is_ascii_alphanumeric()))
            {
                put(&s[p..end])?;
                break;
            }
            let word = if quote || (p > body && s[p - 1].is_ascii_alphanumeric()) {
                None
            } else {
                ["GOTO", "GOSUB", "THEN", "RESUME"].iter().find_map(|k| kw_at(s, p, end, k))
            };
            if let Some(q) = word {
                put(&s[p..q])?;
                let r = ws_at(s, q, end);
                put(&s[q..r])?;
                let mut e = r;
                while e < end && s[e].is_ascii_digit() {
                    e += 1;
                }
                if e > r {
                    let old: i64 = core::str::from_utf8(&s[r..e]).ok().and_then(|t| t.parse().ok()).unwrap_or(-1);
                    match new_of(old) {
                        Some(v) => put(dec(v as i64, &mut d).as_bytes())?,
                        None => put(&s[r..e])?,
                    }
                }
                p = e;
                continue;
            }
            put(&[c])?;
            p += 1;
        }
        put(b"\n")?;
    }
    Ok(n)
}

/// The program's lines for RENUM: (number, where the statements start,
/// end); a line without a number counts as its place in the program.
fn split_lines(program: &str, lines: &mut [(u32, usize, usize); LINES]) -> Option<usize> {
    let mut count = 0;
    let mut at = 0;
    for raw in program.split('\n') {
        let start = at;
        at += raw.len() + 1;
        let line = raw.trim_end_matches('\r');
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        if count == LINES {
            return None;
        }
        let lead = line.len() - trimmed.len();
        let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
        let (number, body) = if digits > 0 {
            (trimmed[..digits].parse().unwrap_or(0), start + lead + digits)
        } else {
            (count as u32 + 1, start + lead)
        };
        lines[count] = (number, body, start + line.len());
        count += 1;
    }
    Some(count)
}

fn ws_at(src: &[u8], mut p: usize, end: usize) -> usize {
    while p < end && (src[p] == b' ' || src[p] == b'\t') {
        p += 1;
    }
    p
}

fn kw_at(src: &[u8], p: usize, end: usize, k: &str) -> Option<usize> {
    let p = ws_at(src, p, end);
    let kb = k.as_bytes();
    if p + kb.len() > end || !src[p..p + kb.len()].eq_ignore_ascii_case(kb) {
        return None;
    }
    let after = p + kb.len();
    if after < end && src[after].is_ascii_alphabetic() && kb[kb.len() - 1].is_ascii_alphabetic() {
        return None;
    }
    Some(after)
}

fn dec(v: i64, buf: &mut [u8; 24]) -> &str {
    let neg = v < 0;
    let mut u = v.unsigned_abs();
    let mut i = 24;
    loop {
        i -= 1;
        buf[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    if neg {
        i -= 1;
        buf[i] = b'-';
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

/// Step 258: the words that open, split and close blocks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    IfOpen,
    Else,
    EndIf,
    LoopOpen,
    LoopClose,
    Select,
    Clause,
    EndSelect,
    Other,
}

/// Step 258: what `scan` looks for.
#[derive(Clone, Copy)]
enum Scan {
    /// ELSE or END IF of a block IF that was false.
    IfFalse,
    /// END IF (from an ELSE reached by running the true part).
    IfEnd,
    /// The end word of a loop.
    LoopEnd,
    /// The next `= …` clause of a SELECT, or END SELECT.
    Clause,
    /// END SELECT.
    SelectEnd,
}

enum Flow {
    /// Go on after this position.
    Next(usize),
    /// Go to line index and position (0: the line's start).
    Jump(usize, usize),
    /// Back into a line after a statement (GOSUB's return, FOR's body).
    Resume(usize, usize),
    End,
    /// Step 258: a procedure returns (a function with its value).
    Back(Option<Val>),
}

impl Flow {
    /// Jump positions of 0 become the line's start; a Resume goes on
    /// after the statement it names (it may be followed by `:`).
    fn fix(self, b: &Basic) -> Flow {
        match self {
            Flow::Jump(l, 0) => Flow::Jump(l, b.lines[l].1),
            Flow::Resume(l, at) => {
                let end = b.lines[l].2;
                let p = b.ws(at, end);
                if p < end && b.src[p] == b':' {
                    Flow::Jump(l, p + 1)
                } else if l + 1 < b.count {
                    Flow::Jump(l + 1, b.lines[l + 1].1)
                } else {
                    Flow::Jump(b.count, 0)
                }
            }
            f => f,
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::files::wild;
    use super::*;
    use std::string::String;

    struct Out(String);
    impl Host for Out {
        fn print(&mut self, text: &str) {
            self.0.push_str(text);
        }
        fn dos(&mut self, _: &str) -> i64 {
            0
        }
        fn lux(&mut self, _: &str) -> i64 {
            0
        }
        fn now(&mut self) -> u64 {
            // Friday, 18 December 2026, 15:07:42.
            1_797_606_462
        }
    }

    fn run(p: &str) -> String {
        let mut b = Basic::new(p).unwrap();
        let mut o = Out(String::new());
        b.run(&mut o).unwrap();
        o.0
    }

    #[test]
    fn serbian_keywords() {
        let mut out = [0u8; 256];
        let src = "10 ZA I = 1 DO 3: ŠTAMPAJ \"za\"; I: SLEDECI I\n20 ако I = 4 онда крај ' za kraj\n";
        let n = keywords(src, Words::English, &mut out).unwrap();
        let en = String::from(core::str::from_utf8(&out[..n]).unwrap());
        assert_eq!(en, "10 FOR I = 1 TO 3: PRINT \"za\"; I: NEXT I\n20 IF I = 4 THEN END ' za kraj\n");
        assert_eq!(run(&en), "za1\nza2\nza3\n");
        let n = keywords(&en, Words::Cyrillic, &mut out).unwrap();
        assert_eq!(
            core::str::from_utf8(&out[..n]).unwrap(),
            "10 ЗА I = 1 ДО 3: ШТАМПАЈ \"za\"; I: СЛЕДЕЋИ I\n20 АКО I = 4 ОНДА КРАЈ ' za kraj\n"
        );
        let n = keywords("PRINT 1 REM print this", Words::Latin, &mut out).unwrap();
        assert_eq!(core::str::from_utf8(&out[..n]).unwrap(), "ŠTAMPAJ 1 NAPOMENA print this");
        assert!(is_serbian(src) && !is_serbian("FOR DO = 1 TO 3: PRINT \"ŠTAMPAJ\": NEXT"));
    }

    #[test]
    fn text_functions() {
        assert_eq!(run("PRINT LEFT$(\"Đurđevdan\", 2); RIGHT$(\"Šećer\", 3)"), "Đućer\n");
        assert_eq!(run("PRINT MID$(\"Ђурђевдан\", 3, 2); MID$(\"abc\", 2)"), "рђbc\n");
        assert_eq!(run("PRINT INSTR(\"Šećer i so\", \"i\"), INSTR(\"abc\", \"x\")"), "7 0\n");
        assert_eq!(
            run("PRINT HEX$(255); \" \"; BIN$(5); \" \"; VAL(\"-42x\") + 1; \" \"; ASC(\"A\")"),
            "FF 101 -41 65\n"
        );
        assert_eq!(run("PRINT UPPER$(\"čaša đak\"); LOWER$(\"ЉУБАВ\"); FILL$(\"=\", 3)"), "ČAŠA ĐAKљубав===\n");
    }

    #[test]
    fn on_error() {
        let p = "10 ON ERROR GOTO 100\n20 A = 1 / 0 : PRINT \"posle\"\n30 PRINT \"kraj\"\n40 END\n100 PRINT \"greska \"; ERR; \" u redu \"; ERL; \": \"; ERR$\n110 RESUME NEXT\n";
        assert_eq!(run(p), "greska 3 u redu 20: division by zero\nposle\nkraj\n");
        let mut b = Basic::new("10 ON ERROR GOTO 50\n20 ON ERROR GOTO 0\n30 A = 1 / 0\n50 PRINT 1").unwrap();
        assert!(b.run(&mut Out(String::new())).is_err());
        let w = "WHEN ERROR GOTO 4\nPRINT X$ + 1\nEND\nPRINT \"tip \"; ERR\nRESUME 6\nPRINT \"ok\"";
        assert_eq!(run(w), "tip 2\nok\n");
    }

    #[test]
    fn print_using() {
        assert_eq!(run("S = 1234\nPRINT_USING \"Total: ####.## din\", S"), "Total: 1234.00 din\n");
        assert_eq!(run("PRINT USING \"[#,###,###]\", 1234567"), "[1,234,567]\n");
        assert_eq!(run("PRINT_USING \"[###]\", 12345"), "[***]\n");
        assert_eq!(run("PRINT_USING \"& ima ## god.\", \"Ana\", 7"), "Ana ima  7 god.\n");
        // Fewer values: stops at the first empty field. More: again.
        assert_eq!(run("PRINT_USING \"a=## b=##\", 1"), "a= 1 b=\n");
        assert_eq!(run("PRINT_USING \"<##>\", 1, 2;"), "< 1>< 2>");
        assert_eq!(run("PRINT_USING \"\\### kom.\", 5"), "# 5 kom.\n");
        assert_eq!(run("PRINT_USING \"#.\", 3"), "3.\n");
        assert_eq!(
            run("print_using \"#,###.##\", 1234: print cdec$(123456,0,2); fexp$(12345,0,2)"),
            "1,234.00\n1,234.561.23E+04\n"
        );
        // The template is the same in every language; the marks follow it.
        let mut b = Basic::new("PRINT_USING \"Ukupno ###,###.## din\", -12345").unwrap();
        b.serbian_numbers(true);
        let mut o = Out(String::new());
        b.run(&mut o).unwrap();
        assert_eq!(o.0, "Ukupno -12.345,00 din\n");
        let mut b = Basic::new("PRINT_USING \"x\", 1").unwrap();
        assert_eq!(b.run(&mut Out(String::new())).unwrap_err().what, "bad argument");
        let mut b = Basic::new("PRINT_USING \"##\", \"a\"").unwrap();
        assert_eq!(b.run(&mut Out(String::new())).unwrap_err().what, "type mismatch");
    }

    #[test]
    fn number_formats() {
        assert_eq!(
            run("PRINT FDEC$(42, 8, 2); \"|\"; IDEC$(12345, 8, 2); \"|\"; IDEC$(-5, 0, 2)"),
            "   42.00|  123.45|-0.05\n"
        );
        assert_eq!(
            run("PRINT CDEC$(123456789, 0, 2); \"|\"; CDEC$(1000, 0, 0); \"|\"; CDEC$(999, 0, 0)"),
            "1,234,567.89|1,000|999\n"
        );
        assert_eq!(
            run("PRINT FEXP$(12345, 0, 2); \"|\"; FEXP$(99999, 0, 2); \"|\"; FEXP$(0, 0, 1); \"|\"; FEXP$(-7, 0, 0)"),
            "1.23E+04|1.00E+05|0.0E+00|-7E+00\n"
        );
        assert_eq!(run("PRINT FDEC$(123456, 4, 0)"), "****\n");
        let mut b = Basic::new("PRINT CDEC$(123456789, 0, 2); \" \"; FEXP$(15, 0, 1)").unwrap();
        b.serbian_numbers(true);
        let mut o = Out(String::new());
        b.run(&mut o).unwrap();
        assert_eq!(o.0, "1.234.567,89 1,5E+01\n");
    }

    #[test]
    fn trim_pad_hex_bin_case() {
        assert_eq!(run("PRINT \"[\"; TRIM$(\"  čaj  \"); \"][\"; PAD$(\"Đak\", 5); \"][\"; PAD$(\"ž\", -3); \"][\"; PAD$(\"dugačko\", 3); \"]\""), "[čaj][Đak  ][  ž][dug]\n");
        assert_eq!(run("PRINT HEX(\"ff\"), HEX(\"1A\"), BIN(\"101\"), BIN(\"12\")"), "255 26 5 1\n");
        assert_eq!(run("PRINT INSTR_CASE(\"Ana i ŠUMA\", \"šuma\"), INSTR(\"Ana i ŠUMA\", \"šuma\"), INSTR_CASE(\"ЉУБАВ\", \"убав\")"), "7 0 2\n");
    }

    #[test]
    fn dates_and_instr_operator() {
        assert_eq!(
            run("PRINT DATE$; \"|\"; DAY$; \"|\"; TIME$; \"|\"; DATE"),
            "18 December 2026|Friday|15:07:42|1797606462\n"
        );
        assert_eq!(
            run("PRINT DATE$(0); \"|\"; DAY$(951782400); \"|\"; TIME$(59)"),
            "1 January 1970|Tuesday|00:00:59\n"
        );
        let mut b = Basic::new("PRINT DATE$; \" \"; DAY$").unwrap();
        b.serbian(true);
        let mut o = Out(String::new());
        b.run(&mut o).unwrap();
        assert_eq!(o.0, "18. decembar 2026. petak\n");
        assert_eq!(
            run("N$ = \"Marijana\"\nPRINT \"ana\" INSTR N$; \"x\" INSTR N$\nIF \"Mar\" INSTR N$ = 1 THEN PRINT \"da\""),
            "60\nda\n"
        );
        // A variable that only starts with DATE stays a variable.
        assert_eq!(run("DATEX = 5: PRINT DATEX"), "5\n");
    }

    /// A disk in memory for the file tests.
    struct Disk(std::collections::BTreeMap<String, std::vec::Vec<u8>>, String);
    impl Host for Disk {
        fn print(&mut self, text: &str) {
            self.1.push_str(text);
        }
        fn dos(&mut self, _: &str) -> i64 {
            0
        }
        fn lux(&mut self, _: &str) -> i64 {
            0
        }
        fn file_read(&mut self, path: &str, offset: u64, buf: &mut [u8]) -> i64 {
            let Some(f) = self.0.get(path) else { return FILE_NOT_FOUND };
            let from = (offset as usize).min(f.len());
            let k = buf.len().min(f.len() - from);
            buf[..k].copy_from_slice(&f[from..from + k]);
            k as i64
        }
        fn file_size(&mut self, path: &str) -> i64 {
            self.0.get(path).map_or(FILE_NOT_FOUND, |f| f.len() as i64)
        }
        fn file_write(&mut self, path: &str, data: &[u8], append: bool) -> i64 {
            if path.starts_with("BOOT:") {
                return FILE_DENIED;
            }
            let f = self.0.entry(path.into()).or_default();
            if !append {
                f.clear();
            }
            f.extend_from_slice(data);
            0
        }
        fn file_delete(&mut self, path: &str) -> i64 {
            self.0.remove(path).map_or(FILE_NOT_FOUND, |_| 0)
        }
        fn file_list(&mut self, volume: &str, index: u64, buf: &mut [u8]) -> i64 {
            let vol = if volume.is_empty() { "RAM:" } else { volume };
            let Some(name) = self.0.keys().filter(|k| k.starts_with(vol)).nth(index as usize) else { return -1 };
            let n = &name.as_bytes()[vol.len()..];
            buf[..n.len()].copy_from_slice(n);
            n.len() as i64
        }
        fn file_time(&mut self, path: &str) -> i64 {
            if self.0.contains_key(path) {
                1_797_606_462
            } else {
                -1
            }
        }
    }

    /// Round 6's tests (steps 258, 260, 263, 264, 265), on this machine.
    #[test]
    fn procedures_and_loops() {
        let p = "DEFine PROCedure pozdrav\n PRINT \"Zdravo\"\nEND DEFine\nI = 0\nREPeat brojanje\n I = I + 1\n IF I > 3 THEN EXIT brojanje\n pozdrav\nEND REPeat brojanje\nPRINT \"kraj \"; I";
        assert_eq!(run(p), "Zdravo\nZdravo\nZdravo\nkraj 4\n");
        let q = "REP spolja\n REP unutra\n  N = N + 1\n  IF N = 2 THEN EXIT spolja\n END REP unutra\nEND REP spolja\nPRINT N";
        assert_eq!(run(q), "2\n");
    }

    struct Beeps(String, i64);
    impl Host for Beeps {
        fn print(&mut self, text: &str) {
            self.0.push_str(text);
        }
        fn dos(&mut self, _: &str) -> i64 {
            0
        }
        fn lux(&mut self, _: &str) -> i64 {
            0
        }
        fn beep(&mut self, ms: i64, _: i64) {
            self.1 += ms;
        }
    }

    #[test]
    fn channels_and_beep() {
        let p = "OPEN_NEW #3, \"RAM:t.txt\"\nFOR I = 1 TO 3 : PRINT #3; \"red \"; I : NEXT\nCLOSE #3\nOPEN_IN #3, \"RAM:t.txt\"\nREPeat citaj\n IF EOF(#3) THEN EXIT citaj\n INPUT #3, A$\n PRINT A$\nEND REPeat citaj\nCLOSE #3";
        let mut d = Disk(Default::default(), String::new());
        Basic::new(p).unwrap().run(&mut d).unwrap();
        assert_eq!(d.0["RAM:t.txt"], b"red 1\nred 2\nred 3\n");
        assert_eq!(d.1, "red 1\nred 2\nred 3\n");
        assert!(Basic::new("PRINT #2; 1").unwrap().run(&mut d).is_err());
        let q = "OPEN #1, \"RAM:f\" FOR OUTPUT : PRINT #1; \"a\" : CLOSE\nOPEN #1, \"RAM:f\" FOR APPEND : PRINT #1; \"b\" : CLOSE\nOPEN #1, \"RAM:f\" FOR INPUT : INPUT #1, X$ : PRINT X$; EOF(1)";
        Basic::new(q).unwrap().run(&mut d).unwrap();
        assert_eq!(d.0["RAM:f"], b"a\nb\n");
        assert!(d.1.ends_with("a0\n"));
        assert!(Basic::new("OPEN #1, \"RAM:f\" FOR LUNCH").unwrap().run(&mut d).is_err());
        let mut b = Beeps(String::new(), 0);
        Basic::new("BEEP 100, 440 : BEEP 50").unwrap().run(&mut b).unwrap();
        assert_eq!(b.1, 150);
    }

    #[test]
    fn renumber() {
        let p =
            "5 PRINT \"GOTO 5\"\n7 IF A THEN 30\n9 GOSUB 30 : GOTO 7 ' GOTO 9\nPRINT 1\n30 ON ERROR GOTO 0 : RETURN";
        let mut out = [0u8; 300];
        let n = renum(p, 100, 10, &mut out).unwrap();
        assert_eq!(
            core::str::from_utf8(&out[..n]).unwrap(),
            "100 PRINT \"GOTO 5\"\n110 IF A THEN 140\n120 GOSUB 140 : GOTO 110 ' GOTO 9\n130 PRINT 1\n140 ON ERROR GOTO 0 : RETURN\n"
        );
    }

    #[test]
    fn mat_arrays() {
        let p = "DIM A(4), B(2)\nFOR I = 0 TO 4 : A(I) = I * I : NEXT\nPRINT A(3) + A(4)\nMAT B = 7\nMAT PRINT B\nMAT PRINT A";
        assert_eq!(run(p), "25\n7 7 7\n0 1 4 9 16\n");
        assert!(Basic::new("DIM A(2)\nPRINT A(3)").unwrap().run(&mut Out(String::new())).is_err());
        assert_eq!(run("DIM M(1, 2)\nMAT M = 3\nM(1, 2) = 5\nMAT PRINT M"), "3 3 3\n3 3 5\n");
    }

    /// Neo BOOPSI from Neo BASIC (step 1327): the same numbers as neo-ui.
    struct Window(String, neo_ui::Ui<16, 8>);
    impl Host for Window {
        fn print(&mut self, text: &str) {
            self.0.push_str(text)
        }
        fn dos(&mut self, _: &str) -> i64 {
            0
        }
        fn lux(&mut self, _: &str) -> i64 {
            0
        }
        fn ui(&mut self, op: u8, n: [i64; 4], words: &str) -> i64 {
            self.1.call(op, n, words)
        }
    }

    #[test]
    fn neo_boopsi_from_basic() {
        assert_eq!(
            (UI_NEW, UI_SET, UI_GET, UI_NOTIFY, UI_TEXT),
            (neo_ui::CALL_NEW, neo_ui::CALL_SET, neo_ui::CALL_GET, neo_ui::CALL_NOTIFY, neo_ui::CALL_TEXT)
        );
        assert_eq!(UI_NONE, neo_ui::CALL_NONE);
        let p = "g = NEWOBJECT(\"group\")\ns = NEWOBJECT(\"slider\", g)\nt = NEWOBJECT(\"text\", g)\nb = NEWOBJECT(\"button\", g)\nSETATTR s, \"max\", 23\nSETATTR b, \"text\", \"Sada\"\nNOTIFY s, \"value\", t, \"value\"\nNOTIFY b, \"pressed\", 1, s, \"value\", 12\nSETATTR s, \"value\", 99\nPRINT GETATTR(t, \"value\")\nSETATTR b, \"pressed\", 1\nPRINT GETATTR(t, \"value\"); NEWOBJECT(\"nothing\")";
        let mut w = Window(String::new(), neo_ui::Ui::new());
        Basic::new(p).unwrap().run(&mut w).unwrap();
        assert_eq!(w.0, "23\n12-1\n");
        // A program without window objects gets "not found".
        assert!(Basic::new("SETATTR 0, \"value\", 1").unwrap().run(&mut Out(String::new())).is_err());
    }

    /// The disk, and answers typed at the questions.
    struct Asked<'a>(&'a mut Disk, std::vec::Vec<&'static str>);
    impl Host for Asked<'_> {
        fn print(&mut self, text: &str) {
            self.0.print(text)
        }
        fn dos(&mut self, c: &str) -> i64 {
            self.0.print("[dos ");
            self.0.print(c);
            self.0.print("]");
            0
        }
        fn lux(&mut self, _: &str) -> i64 {
            0
        }
        fn file_read(&mut self, path: &str, offset: u64, buf: &mut [u8]) -> i64 {
            self.0.file_read(path, offset, buf)
        }
        fn file_size(&mut self, path: &str) -> i64 {
            self.0.file_size(path)
        }
        fn file_write(&mut self, path: &str, data: &[u8], append: bool) -> i64 {
            self.0.file_write(path, data, append)
        }
        fn file_delete(&mut self, path: &str) -> i64 {
            self.0.file_delete(path)
        }
        fn file_list(&mut self, volume: &str, index: u64, buf: &mut [u8]) -> i64 {
            self.0.file_list(volume, index, buf)
        }
        fn file_time(&mut self, path: &str) -> i64 {
            self.0.file_time(path)
        }
        fn read_line(&mut self, buf: &mut [u8]) -> i64 {
            if self.1.is_empty() {
                return -1;
            }
            let a = self.1.remove(0);
            self.0.print(a);
            self.0.print("\n");
            buf[..a.len()].copy_from_slice(a.as_bytes());
            a.len() as i64
        }
    }

    fn run_on(disk: &mut Disk, p: &str) -> Result<String, Error> {
        disk.1.clear();
        let mut b = Basic::new(p)?;
        b.run(disk)?;
        Ok(disk.1.clone())
    }

    #[test]
    fn trophy_and_arena22_go_to_neo_dos() {
        // Steps 1378 and 1379: the words as typed, the quotes left out.
        let mut d = Disk(Default::default(), String::new());
        let p = "TROPHY UNLOCK \"moja.prva\": arena22 bench\nODLICJA LIST\nGAMESOUND HEADPHONES: ZVUKIGRE GLASNOCA 50\nQUILLSTATS \"a b.md\"\nQUILLCODES 1";
        Basic::new(p).unwrap().run(&mut Asked(&mut d, std::vec::Vec::new())).unwrap();
        assert_eq!(d.1, "[dos TROPHY UNLOCK moja.prva][dos ARENA22 bench][dos ODLICJA LIST][dos GAMESOUND HEADPHONES][dos ZVUKIGRE GLASNOCA 50][dos QUILL STATS \"a b.md\"][dos QUILL CODES 1]");
    }

    #[test]
    fn sound_moment_goes_to_neo_dos() {
        // Step 1468: the moment is any string; SOUND stays a variable.
        let mut d = Disk(Default::default(), String::new());
        let p = "A$ = \"done\"\nSOUND MOMENT A$: ZVUK TRENUTAK \"error\"\nSOUND = 5\nPRINT SOUND";
        Basic::new(p).unwrap().run(&mut Asked(&mut d, std::vec::Vec::new())).unwrap();
        assert_eq!(d.1, "[dos SOUNDFONT MOMENT done][dos SOUNDFONT MOMENT error]5\n");
    }

    #[test]
    fn files_and_channels() {
        let mut d = Disk(Default::default(), String::new());
        let w = "OPEN_NEW #3, \"RAM:spisak\"\nFOR I = 1 TO 3\nPRINT #3, \"red \"; I\nNEXT\nPRINT #3; \"Đurđevdan\"\nPRINT \"duzina \"; FLEN(#3)\nCLOSE #3";
        assert_eq!(run_on(&mut d, w).unwrap(), "duzina 30\n");
        assert_eq!(d.0["RAM:spisak"], b"red 1\nred 2\nred 3\n\xc4\x90ur\xc4\x91evdan\n");
        let r = "OPEN_IN #1, \"RAM:spisak\"\n10 IF EOF(#1) THEN END\nINPUT #1, A$\nPRINT \"[\"; A$; \"]\"\nGOTO 10";
        assert_eq!(run_on(&mut d, r).unwrap(), "[red 1]\n[red 2]\n[red 3]\n[Đurđevdan]\n");
        // Numbers come back as numbers; OPEN adds to the end.
        run_on(&mut d, "OPEN_OVER #2, \"RAM:n\": PRINT #2, 40: CLOSE: OPEN #2, \"RAM:n\": PRINT #2, 2: CLOSE #2")
            .unwrap();
        assert_eq!(run_on(&mut d, "OPEN_IN #1, \"RAM:n\": INPUT #1, A, B: PRINT A + B").unwrap(), "42\n");
        // Errors, and ON ERROR sees them.
        let err = |d: &mut Disk, p: &str| run_on(d, p).unwrap_err().what;
        assert_eq!(err(&mut d, "OPEN_NEW #1, \"RAM:n\""), "already exists");
        assert_eq!(err(&mut d, "OPEN_IN #1, \"RAM:nema\""), "not found");
        assert_eq!(err(&mut d, "OPEN_NEW #1, \"BOOT:x\""), "not allowed");
        assert_eq!(err(&mut d, "PRINT #4, 1"), "channel not open");
        assert_eq!(err(&mut d, "OPEN_IN #9, \"RAM:n\""), "bad channel");
        assert_eq!(err(&mut d, "OPEN_IN #1, \"RAM:n\": INPUT #1, A, B, C"), "end of file");
        let p = "ON ERROR GOTO 9\nOPEN_IN #1, \"RAM:nema\"\nEND\n9 PRINT ERR; \" \"; ERR$";
        assert_eq!(run_on(&mut d, p).unwrap(), "10 not found\n");
        run_on(&mut d, "DELETE \"RAM:n\"").unwrap();
        assert!(!d.0.contains_key("RAM:n"));
        assert_eq!(err(&mut d, "DELETE \"RAM:n\""), "not found");
    }

    #[test]
    fn fop_ftest_fpos_channels() {
        let mut d = Disk(Default::default(), String::new());
        d.0.insert("RAM:a".into(), b"prvi\ndrugi\n".to_vec());
        let p = "C = FOP_IN(\"RAM:a\")\nINPUT #C, A$\nPRINT C; \" \"; A$; \" \"; FPOS(#C); \" \"; FLEN(#C)\nPRINT FOP_IN(\"RAM:nema\"); FTEST(\"RAM:a\"); FTEST(\"RAM:nema\")\nN = FOP_NEW(\"RAM:a\"): PRINT N\nW = FOP_NEW(\"RAM:b\"): PRINT #W, \"x\"\nCHANNELS";
        assert_eq!(
            run_on(&mut d, p).unwrap(),
            "1 prvi 5 11\n-100-10\n-11\n#1 in   RAM:a  at 5 of 11\n#2 out  RAM:b  at 2 of 2\n"
        );
        // All seven taken: the eighth gets -13 (bad channel).
        let p = "FOR I = 1 TO 8: C = FOPEN(\"RAM:c\"): NEXT: PRINT C";
        assert_eq!(run_on(&mut d, p).unwrap(), "-13\n");
        let mut b = Basic::new("CHANNELS").unwrap();
        b.serbian(true);
        d.1.clear();
        b.run(&mut d).unwrap();
        assert_eq!(d.1, "Nijedan kanal nije otvoren.\n");
    }

    /// Types its lines one by one for INPUT.
    struct Keys(&'static [&'static str], usize, String);
    impl Host for Keys {
        fn print(&mut self, text: &str) {
            self.2.push_str(text);
        }
        fn dos(&mut self, _: &str) -> i64 {
            0
        }
        fn lux(&mut self, _: &str) -> i64 {
            0
        }
        fn read_line(&mut self, buf: &mut [u8]) -> i64 {
            let Some(l) = self.0.get(self.1) else { return -1 };
            self.1 += 1;
            buf[..l.len()].copy_from_slice(l.as_bytes());
            l.len() as i64
        }
    }

    #[test]
    fn typed_input() {
        let mut k = Keys(&["Đorđe", "40"], 0, String::new());
        Basic::new("INPUT \"Ime\"; I$, G\nPRINT \"Zdravo \"; I$; \", \"; G + 2").unwrap().run(&mut k).unwrap();
        assert_eq!(k.2, "Ime? ? Zdravo Đorđe, 42\n");
        let mut k = Keys(&["7"], 0, String::new());
        Basic::new("INPUT A: PRINT A * 6").unwrap().run(&mut k).unwrap();
        assert_eq!(k.2, "? 42\n");
        let e = Basic::new("INPUT A: INPUT B").unwrap().run(&mut k).unwrap_err();
        assert_eq!(e.what, "no keyboard");
    }

    #[test]
    fn blocks_and_loops() {
        // Block IF with ELSE, nested, and one-line IF ... ELSE.
        let p = "FOR I = 1 TO 3\nIF I = 2 THEN\nPRINT \"dva\"\nIF 1 THEN\nPRINT \"u\"\nEND IF\nELSE\nPRINT I\nEND IF\nNEXT\nIF 0 THEN PRINT \"da\" ELSE PRINT \"ne\"\nIF 1 THEN PRINT \"da\" ELSE PRINT \"ne\"";
        assert_eq!(run(p), "1\ndva\nu\n3\nne\nda\n");
        let p = "IF 0 THEN\nPRINT 1\nENDIF\nPRINT 2";
        assert_eq!(run(p), "2\n");
        // WHILE/WEND, REPEAT/UNTIL, DO/LOOP, a loop that never runs.
        assert_eq!(run("I = 0\nWHILE I < 3\nI = I + 1: PRINT I;\nWEND\nPRINT"), "123\n");
        assert_eq!(run("I = 5\nREPEAT\nPRINT I;: I = I - 2\nUNTIL I < 0\nPRINT"), "531\n");
        assert_eq!(run("I = 0\nDO\nI = I + 1\nLOOP UNTIL I = 4\nPRINT I"), "4\n");
        assert_eq!(
            run("I = 9\nDO WHILE I < 3\nPRINT \"nikad\"\nLOOP\nWHILE 0: PRINT \"ne\": WEND\nPRINT \"kraj\""),
            "kraj\n"
        );
        // Named loops (SuperBASIC): EXIT leaves the named one.
        let p = "I = 0\nREPEAT spolja\nI = I + 1: J = 0\nREPEAT unutra\nJ = J + 1\nIF J = 2 THEN EXIT unutra\nEND REPEAT unutra\nPRINT I; J;\nIF I = 3 THEN EXIT spolja\nEND REPEAT spolja\nPRINT \" gotovo\"";
        assert_eq!(run(p), "122232 gotovo\n");
        assert_eq!(run("DO\nI = I + 1\nIF I > 4 THEN EXIT\nLOOP\nPRINT I"), "5\n");
        // SELECT ON with values, ranges, text and REMAINDER.
        let p = "FOR N = 1 TO 4\nSELECT ON N\n= 1: PRINT \"jedan\"\n= 2 TO 3\nPRINT \"dva-tri\"\n= REMAINDER: PRINT \"ostalo\"\nEND SELECT\nNEXT";
        assert_eq!(run(p), "jedan\ndva-tri\ndva-tri\nostalo\n");
        let p = "A$ = \"kruška\"\nSELECT ON A$\n= \"jabuka\", \"kruška\": PRINT \"voće\"\n= \"luk\": PRINT \"povrće\"\nEND SELECT\nSELECT ON 9\n= 1: PRINT 1\nEND SELECT\nPRINT \"kraj\"";
        assert_eq!(run(p), "voće\nkraj\n");
        // Errors.
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("IF 0 THEN\nPRINT 1"), "block without end");
        assert_eq!(e("EXIT"), "EXIT outside a loop");
        assert_eq!(e("WEND"), "loop end without start");
        // END alone still ends the program.
        assert_eq!(run("PRINT 1: END: PRINT 2"), "1\n");
    }

    #[test]
    fn procedures_and_functions() {
        // SuperBASIC style: called by name, parameters hide the caller's.
        let p = "X = 7\nkuca 2, \"crvena\"\nPRINT \"X je \"; X\nEND\nDEFINE PROCEDURE kuca(x, b$)\nPRINT \"kuca \"; x; \" \"; b$\nEND DEFINE";
        assert_eq!(run(p), "kuca 2 crvena\nX je 7\n");
        // Functions with RETURN, recursion, FN prefix, use in expressions.
        let p = "PRINT povrsina(3, 4) + 1; \" \"; FN fakt(5)\nDEF FN povrsina(w, h)\nRETURN w * h\nEND DEF\nDEF FN fakt(n)\nIF n <= 1 THEN RETURN 1\nRETURN n * fakt(n - 1)\nEND DEF";
        assert_eq!(run(p), "13 120\n");
        // LOCAL, PROC name(...), DEFPROC/ENDPROC, a definition in the
        // middle is skipped, RETURN early from a procedure.
        let p = "A = 1: B$ = \"spolja\"\nDEFPROC menjaj\nLOCAL a, b$\nA = 99: B$ = \"unutra\": PRINT A; B$\nIF A > 0 THEN RETURN\nPRINT \"nikad\"\nENDPROC\nPROC menjaj\nPROC menjaj()\nPRINT A; B$";
        assert_eq!(run(p), "99unutra\n99unutra\n1spolja\n");
        // A procedure without LOCAL changes the caller's variables.
        assert_eq!(run("DEF PROC dodaj: S = S + 5: END DEF\ndodaj: dodaj\nPRINT S"), "10\n");
        // GOSUB inside a procedure still returns to the procedure.
        let p = "DEF PROC p\nGOSUB 90\nPRINT \"posle\"\nEND DEF\np\nEND\n90 PRINT \"gosub\"\n91 RETURN";
        assert_eq!(run(p), "gosub\nposle\n");
        // END inside a procedure ends the program.
        assert_eq!(run("DEF PROC kraj: PRINT 1: END: END DEF\nkraj\nPRINT 2"), "1\n");
        // RETURN from inside SELECT and loops, on one line, 8 calls deep.
        let p = "print f(8): end: def fn f(n): select on n: = 1: return 1: = remainder: return n*f(n-1): end select: end def";
        assert_eq!(run(p), "40320\n");
        let p = "DEF FN g(n)\nFOR I = 1 TO 9\nWHILE 1\nRETURN n * 2\nWEND\nNEXT\nEND DEF\nFOR K = 1 TO 2: PRINT g(K);: NEXT: PRINT";
        assert_eq!(run(p), "24\n");
        // Errors: wrong argument count, too deep, unknown name.
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("DEF PROC p(a): END DEF\np 1, 2"), "bad argument");
        assert_eq!(e("DEF FN f(n): RETURN f(n + 1): END DEF\nPRINT f(1)"), "too deep");
        assert_eq!(e("nema 1"), "syntax error");
        assert_eq!(e("DEF FN f(n): PRINT n: END DEF\nPRINT f(1)"), "bad argument");
    }

    #[test]
    fn long_names() {
        // Whole names count, Serbian letters too; capitals do not matter.
        let p = "A = 1: ALPHA = 2: brojač = 3: površina_kuće = 4\nPRINT A; ALPHA; Brojač; POVRŠINA_KUĆE\nime$ = \"Ana\": ime = 5: PRINT ime$; ime";
        assert_eq!(run(p), "1234\nAna5\n");
        // Parameters with long names hide only that name.
        let p = "sirina = 9: visina = 1\nPRINT povrsina(3, 4); sirina; visina\nDEF FN povrsina(sirina, visina): RETURN sirina * visina: END DEF";
        assert_eq!(run(p), "1291\n");
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("ovo_je_jedno_vrlo_dugacko_ime = 1"), "name too long");
        let mut many = String::new();
        for i in 0..65 {
            many.push_str(&std::format!("v{} = {}\n", i, i));
        }
        assert_eq!(e(&many), "too many names");
        // A machine loaded again forgets the old program's variables.
        let mut b = Basic::new("X = 5").unwrap();
        b.run(&mut Out(String::new())).unwrap();
        b.load("PRINT X").unwrap();
        let mut o = Out(String::new());
        b.run(&mut o).unwrap();
        assert_eq!(o.0, "0\n");
    }

    #[test]
    fn slicing() {
        let p = "g$ = \"Đurđevdan\"\nPRINT g$(1 TO 3); \"|\"; g$(6 TO); \"|\"; g$(TO 2); \"|\"; g$(4); \"|\"; g$(8 TO 99); \"|\"; g$(5 TO 2); \"|\"";
        assert_eq!(run(p), "Đur|vdan|Đu|đ|an||\n");
        let p = "t$ = \"Beograd\": t$(1 TO 3) = \"Zemun-\": PRINT t$\nt$(TO 6) = \"\": PRINT t$\nt$(7 TO) = \"!\": PRINT t$";
        assert_eq!(run(p), "Zemun-grad\ngrad\ngrad!\n");
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("a$ = \"x\": a$(1 TO 2) = 5"), "type mismatch");
        assert_eq!(e("a$ = \"x\": PRINT a$(1 TO 2"), "syntax error");
    }

    #[test]
    fn for_lists() {
        assert_eq!(run("FOR i = 1 TO 3, 10, 20 TO 30 STEP 5: PRINT i;: NEXT i: PRINT"), "12310202530\n");
        assert_eq!(run("FOR k = 7, 5 TO 1 STEP -2\nPRINT k;\nNEXT\nPRINT \" kraj\""), "7531 kraj\n");
        // A plain FOR still works, nested with a list.
        assert_eq!(run("FOR a = 1 TO 2: FOR b = 5, 6: PRINT a * b;: NEXT b: NEXT a: PRINT"), "561012\n");
    }
    #[test]
    fn percent_names() {
        // count% is its own variable; a leading % is accepted and ignored.
        assert_eq!(run("count% = 3: count = 7: PRINT count%; count; %2 + 3 * 2"), "378\n");
    }

    #[test]
    fn labels() {
        let p = "GOTO @kraj\nPRINT \"preskoceno\"\n@kraj\nGO SUB @pozdrav\nIF 1 THEN @dalje\nPRINT \"ne\"\n@dalje: PRINT \"kraj\"\nEND\n@pozdrav: PRINT \"zdravo\": RETURN";
        assert_eq!(run(p), "zdravo\nkraj\n");
        let p = "ON ERROR GOTO @h\nA = 1 / 0\nPRINT \"posle\"\nEND\n@h PRINT \"greska\": RESUME NEXT";
        assert_eq!(run(p), "greska\nposle\n");
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("GOTO @nema"), "no such line");
    }
    #[test]
    fn by_reference() {
        // A bare variable goes by reference, (x) and expressions by value.
        let p = "a = 1: b = 1: c$ = \"x\"\ndodaj a: dodaj (b): dodaj 5\nime c$\nPRINT a; b; c$\nDEF PROC dodaj(n): n = n + 10: END DEF\nDEF PROC ime(t$): t$ = t$ + \"yz\": END DEF";
        assert_eq!(run(p), "111xyz\n");
        // Functions too, and a parameter of the caller's own name.
        let p = "n = 2\nPRINT dvaput(n); n\nDEF FN dvaput(n): n = n * 2: RETURN n: END DEF";
        assert_eq!(run(p), "44\n");
        // A built-in name is not a variable to write back to.
        assert_eq!(run("p ERL: PRINT ERL\nDEF PROC p(x): x = 7: END DEF"), "0\n");
    }

    #[test]
    fn begin_bend() {
        let p = "x = 5\nIF x > 3 THEN BEGIN\nPRINT \"veliko\"\nPRINT \"da\"\nBEND\nIF x > 9 THEN BEGIN\nPRINT \"ne\"\nBEND\nPRINT \"kraj\"";
        assert_eq!(run(p), "veliko\nda\nkraj\n");
        let p = "IF 0 THEN BEGIN\nPRINT 1\nELSE\nPRINT 2\nBEND";
        assert_eq!(run(p), "2\n");
    }
    #[test]
    fn data_read_restore() {
        let p = "READ a, b$, c\nPRINT a; b$; c\nRESTORE @drugi\nREAD n, x$: PRINT n; x$\nRESTORE: READ a: PRINT a\nEND\nDATA 1, \"Beograd, Srbija\"\n@drugi DATA  -7 , Novi Sad : PRINT \"ne\"";
        assert_eq!(run(p), "1Beograd, Srbija-7\n-7Novi Sad\n1\n");
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("READ a, b\nDATA 1"), "out of DATA");
        // A number is read the way VAL reads it.
        assert_eq!(run("READ a, b\nPRINT a; b\nDATA 12x, x"), "120\n");
    }
    #[test]
    fn next_name() {
        // NEXT spolja starts the outer loop's next turn from inside a FOR.
        let p = "I = 0\nREPEAT spolja\nI = I + 1: IF I > 3 THEN EXIT spolja\nFOR K = 1 TO 5\nIF K = 2 THEN NEXT spolja\nPRINT I; K;\nNEXT K\nEND REPEAT spolja\nPRINT \" kraj\"";
        assert_eq!(run(p), "112131 kraj\n");
        // Many FOR loops left by GOTO do not fill the stack.
        assert_eq!(run("N = 0\n@a FOR I = 1 TO 2\nN = N + 1: IF N < 50 THEN GOTO @a\nPRINT N"), "50\n");
    }
    #[test]
    fn arrays() {
        let p = "DIM a(3), m(2, 3), g$(2)\nFOR i = 0 TO 3: a(i) = i * i: NEXT\nm(1, 2) = 7: m(2, 3) = a(3) + 1\ng$(0) = \"Niš\": g$(2) = \"Čačak\"\nPRINT a(2); a(3); m(1, 2); m(2, 3); m(0, 0); g$(0); g$(1); g$(2)";
        assert_eq!(run(p), "497100NišČačak\n");
        // READ into elements; a number array without DIM has 0 to 10.
        assert_eq!(run("FOR i = 1 TO 3: READ b(i): NEXT\nPRINT b(1) + b(2) + b(3); b(10)\nDATA 5, 6, 7"), "180\n");
        // A text without DIM is still sliced.
        assert_eq!(run("t$ = \"Beograd\": PRINT t$(1 TO 3)"), "Beo\n");
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("DIM a(3): a(4) = 1"), "out of range");
        assert_eq!(e("PRINT x(11)"), "out of range");
        assert_eq!(e("DIM a(3): DIM a(5)"), "already exists");
        assert_eq!(e("DIM a(5000)"), "out of range");
        assert_eq!(e("DIM a(2000), b(100)"), "out of memory");
        assert_eq!(e("DIM m(2, 2): PRINT m(1)"), "out of range");
    }
    #[test]
    fn par_functions() {
        let p = "x = 5: ime$ = \"Ana\"\nopis x, 7 + 1, ime$\nDEF PROC opis(a, b, c$)\nPRINT PARTYP(a); PARTYP(c$); PARTYP(4); PARUSE(a); PARUSE(b)\nPRINT PARNAM$(a); \"|\"; PARNAM$(2); \"|\"; PARSTR$(1); \"|\"; PARSTR$(b); \"|\"; PARNAM$(3)\nEND DEF";
        assert_eq!(run(p), "31010\nx||x|8|ime$\n");
        let e = |p: &str| Basic::new(p).unwrap().run(&mut Out(String::new())).unwrap_err().what;
        assert_eq!(e("PRINT PARUSE(1)"), "not allowed");
    }
    #[test]
    fn for_epilogue() {
        // SuperBASIC: NEXT inside goes on; after the last turn the lines
        // before END FOR run; EXIT skips them.
        let trazi = |x: i64| {
            run(&std::format!("FOR i = 1 TO 4\nIF i = {} THEN PRINT \"nasao \"; i: EXIT i\nNEXT i\nPRINT \"nema\"\nEND FOR i\nPRINT \"kraj\"", x))
        };
        assert_eq!(trazi(3), "nasao 3\nkraj\n");
        assert_eq!(trazi(9), "nema\nkraj\n");
        // END FOR alone is a NEXT.
        assert_eq!(run("FOR k = 1 TO 3: PRINT k;: END FOR k: PRINT"), "123\n");
        // EXIT from a FOR without END FOR goes on after its NEXT.
        assert_eq!(run("FOR k = 1 TO 9\nIF k = 2 THEN EXIT k\nNEXT k\nPRINT k"), "2\n");
    }
    #[test]
    fn bytes_and_truncate() {
        let mut d = Disk(Default::default(), String::new());
        let w = "OPEN_NEW #2, \"RAM:b\": BPUT #2, 78, \"eo\", 10: PRINT FLEN(#2): CLOSE #2";
        assert_eq!(run_on(&mut d, w).unwrap(), "4\n");
        assert_eq!(d.0["RAM:b"], b"Neo\n");
        let r = "OPEN_IN #1, \"RAM:b\": BGET #1, a, b$: BGET #1\\3, c: PRINT a; b$; c; FPOS(#1)";
        assert_eq!(run_on(&mut d, r).unwrap(), "78e104\n");
        // TRUNCATE keeps the first bytes.
        d.0.insert("RAM:t".into(), (0..600u32).map(|i| (i % 251) as u8).collect());
        run_on(&mut d, "OPEN #3, \"RAM:t\": TRUNCATE #3\\300: BPUT #3, 7: CLOSE").unwrap();
        let t = &d.0["RAM:t"];
        assert_eq!((t.len(), t[299], t[300]), (301, 48, 7));
        assert!(!d.0.contains_key("RAM:t.trunc"));
        let err = |d: &mut Disk, p: &str| run_on(d, p).unwrap_err().what;
        assert_eq!(err(&mut d, "OPEN_IN #1, \"RAM:b\": BGET #1\\4, a"), "end of file");
        assert_eq!(err(&mut d, "OPEN #1, \"RAM:b\": BPUT #1, 300"), "bad argument");
        assert_eq!(err(&mut d, "OPEN #1, \"RAM:b\": BPUT #1\\0, 1"), "not allowed");
        assert_eq!(err(&mut d, "BGET #4, a"), "channel not open");
    }
    #[test]
    fn error_handling_259() {
        // WHEN ERRor block: CONTINUE goes on after the statement that failed.
        let p = "WHEN ERROR\nPRINT \"g\"; ERNUM; ERLIN; ERR_OV; ERR_NF\nCONTINUE\nEND WHEN\nPRINT \"a\"\n6 x = 1 / 0: PRINT \"b\"\nPRINT \"kraj\"";
        assert_eq!(run(p), "a\ng36-10\nb\nkraj\n");
        // RETRY runs the failing statement again (after fixing d).
        let p = "d = 0\nWHEN ERROR\nd = 2: RETRY\nEND WHEN\nPRINT 10 / d";
        assert_eq!(run(p), "5\n");
        // Reaching END WHEN stops with the error, at its own line.
        let mut b = Basic::new("WHEN ERROR\nPRINT \"x\"\nEND WHEN\nPRINT 1\nPRINT 1 / 0").unwrap();
        let mut o = Out(String::new());
        let e = b.run(&mut o).unwrap_err();
        assert_eq!((o.0.as_str(), e.what, e.line), ("1\nx\n", "division by zero", 5));
        // TRAP @label, REPORT, CONTINUE with a label; TRAP alone is off.
        let p = "TRAP @h\nOPEN_IN #1, \"nema\"\nEND\n@h REPORT: CONTINUE @k\n@k TRAP: PRINT \"k\"";
        let mut d = Disk(Default::default(), String::new());
        assert_eq!(run_on(&mut d, p).unwrap(), "not found, line 2\nk\n");
        assert_eq!(run("ON ERROR GO TO 4\nPRINT 1 / 0\nEND\nPRINT ERR_OV: RESUME NEXT"), "-1\n");
        // HELP's facts: where it failed, the statement marked.
        let mut b = Basic::new("10 a = 1\n20 PRINT a: PRINT  1 / 0: PRINT 2").unwrap();
        let e = b.run(&mut Out(String::new())).unwrap_err();
        assert_eq!(b.failed_at(), Some((20, "PRINT a: PRINT  1 / 0: PRINT 2", 9, 12)));
        assert!(e.explain(true).starts_with("Deliš nulom"));
    }
    #[test]
    fn file_care_260() {
        let mut d = Disk(Default::default(), String::new());
        // Default folders, the copy family, file facts.
        let p = "DATA_USE \"RAM:docs\": OPEN_NEW #1, \"a.txt\": PRINT #1, \"zdravo\": CLOSE\nCOPY \"a.txt\" TO \"b.txt\": COPY_O \"a.txt\", \"b.txt\": RENAME \"b.txt\" TO \"c.txt\"\nDEST_USE \"RAM:bak\": COPY \"a.txt\"\nDDOWN \"x\": DLIST: DNEXT \"y\": DUP: DUP: DLIST\nDATA_USE \"RAM:docs/\": WDIR \"*.txt\"\nOPEN_DIR #2, \"\": PRINT FNAME$(#2); FTYP(#2); FTYP(\"a.txt\"); FUPDT(\"a.txt\"); FDAT(#2)\n10 IF EOF(#2) THEN CLOSE #2: GOTO 20\nINPUT #2, n$: PRINT \"[\"; n$; \"]\": GOTO 10\n20 WSTAT \"c*\"";
        let out = run_on(&mut d, p).unwrap();
        assert_eq!(
            out,
            "data: RAM:docs/x/\nprog: \ndest: RAM:bak/\ndata: RAM:\nprog: \ndest: RAM:bak/\nRAM:docs/a.txt\nRAM:docs/c.txt\nRAM:docs/255017976064620\n[a.txt]\n[c.txt]\nRAM:docs/c.txt  7 bytes  2026-12-18 15:07\n"
        );
        assert_eq!(d.0["RAM:bak/a.txt"], b"zdravo\n");
        assert!(!d.0.contains_key("RAM:docs/b.txt"));
        let err = |d: &mut Disk, p: &str| run_on(d, p).unwrap_err().what;
        assert_eq!(err(&mut d, "COPY \"RAM:docs/a.txt\" TO \"RAM:docs/c.txt\""), "already exists");
        // PUT and GET.
        let p = "OPEN_OVER #3, \"RAM:v\": PUT #3, -5, \"Đak\", 70000: CLOSE\nOPEN_IN #3, \"RAM:v\": GET #3, a, b$, c: PRINT a; b$; c; FLEN(#3): GET #3\\8, x$: PRINT x$";
        assert_eq!(run_on(&mut d, p).unwrap(), "-5Đak7000022\nĐak\n");
        // Asking for each file: No, Yes; All; and a rename by pattern.
        let p = "WDEL \"RAM:docs/*\"\nWCOPY \"RAM:bak/*\" TO \"RAM:k/\"\nWREN \"RAM:k/*.txt\" TO \"RAM:k/*.bak\"\nNFS_USE \"pi\", \"RAM:share/\": OPEN_NEW #1, \"pi:z\": CLOSE: FSERVE: SPL \"pi:z\"";
        d.1.clear();
        let mut a = Asked(&mut d, std::vec!["n", "y", "a", "d"]);
        Basic::new(p).unwrap().run(&mut a).unwrap();
        assert_eq!(
            d.1,
            "Delete RAM:docs/a.txt? (Yes, No, All, Quit) n\nDelete RAM:docs/c.txt? (Yes, No, All, Quit) y\nCopy RAM:bak/a.txt to RAM:k/a.txt? (Yes, No, All, Quit) a\nRename RAM:k/a.txt to RAM:k/a.bak? (Yes, No, All, Quit) d\nFSERVE: the Neo network disk is not there yet (step 243); no files are shared.\n[dos PRINT RAM:share/z]"
        );
        assert!(d.0.contains_key("RAM:docs/a.txt") && !d.0.contains_key("RAM:docs/c.txt"));
        assert!(d.0.contains_key("RAM:k/a.bak") && !d.0.contains_key("RAM:k/a.txt") && d.0.contains_key("RAM:share/z"));
        assert_eq!(err(&mut d, "WDEL \"RAM:k/*\""), "no keyboard");
        assert!(wild(b"#?.txt", b"A.TXT") && !wild(b"a?c", b"ac") && wild(b"*", b""));
    }
    #[test]
    fn short_keywords() {
        // Typed short, they work as the long words.
        let p = "x = 3: kvadrat x: PRINT dvaput(4)\ndef proc kvadrat(n)\nloc k: k = n * n: PRINT k\nend def\ndef func dvaput(a): ret a * 2: end def\ni = 0: rep petlja: i = i + 1: IF i = 2 THEN EXIT petlja\nEND REPEAT petlja: sel ON i: = 2: PRINT \"dva\": END SELECT";
        assert_eq!(run(p), "9\n8\ndva\n");
        // A name that only starts like a keyword stays a name.
        assert_eq!(run("rep1 = 4: retx = 5: loc$ = \"x\": PRINT rep1; retx; loc$"), "45x\n");
        let mut o = [0u8; 256];
        assert_eq!(
            show_keywords("def proc crtaj(x): loc y: print \"def proc\": ret", &mut o),
            "DEFine PROCedure crtaj(x): LOCal y: PRINT \"def proc\": RETurn"
        );
        assert_eq!(
            show_keywords("10 for i=1 to n: if i then gosub 20 ' def", &mut o),
            "10 FOR i=1 TO n: IF i THEN GOSUB 20 ' def"
        );
        assert_eq!(show_keywords("rem def proc: brojač=1", &mut o), "REM def proc: brojač=1");
    }
}
