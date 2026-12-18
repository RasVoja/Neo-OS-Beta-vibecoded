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
}

const STR_MAX: usize = 80;
const LINES: usize = 200;
/// Numbers all arrays share (step 263).
const POOL: usize = 512;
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
    /// The error in Serbian (the English is `what`).
    pub fn serbian(&self) -> &'static str {
        match self.what {
            "syntax error" => "greška u pisanju",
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
            "no END" => "nema END",
            "END REPeat without REPeat" => "END REPeat bez REPeat",
            "no DIM" => "niz nije napravljen (DIM)",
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
    nums: [i64; 26],
    strs: [Text; 26],
    fors: [(usize, i64, i64, usize, usize); 8],
    nfor: usize,
    subs: [(usize, usize); 16],
    nsub: usize,
    pub steps: u32,
    /// Step 259: ON ERROR GOTO's line index, the last error's number and
    /// line, where it happened (for RESUME), and whether a handler runs.
    on_error: Option<usize>,
    err: (i64, u32),
    err_at: (usize, usize),
    in_handler: bool,
    /// Step 263: numeric arrays (`DIM A(10)`): each letter's start and
    /// size in one pool.
    arr: [(usize, usize); 26],
    pool: [i64; POOL],
    used: usize,
    /// Step 258: procedures (`DEFine PROCedure name` … `END DEFine`):
    /// the name's bytes and the DEF line.
    procs: [(usize, usize, usize); 16],
    nproc: usize,
    /// Step 258: named loops (`REPeat name` … `END REPeat name`, `EXIT
    /// name`): the name and where the loop's body starts.
    reps: [(usize, usize, usize, usize); 8],
    nrep: usize,
}

impl<'p> Basic<'p> {
    /// Loads a program: lines, numbered or not (`10 PRINT 1` or `PRINT 1`).
    pub fn new(program: &'p str) -> Result<Basic<'p>, Error> {
        let mut b = Basic {
            src: program.as_bytes(),
            lines: [(0, 0, 0); LINES],
            count: 0,
            nums: [0; 26],
            strs: [Text::new(); 26],
            fors: [(0, 0, 0, 0, 0); 8],
            nfor: 0,
            subs: [(0, 0); 16],
            nsub: 0,
            steps: 0,
            on_error: None,
            err: (0, 0),
            err_at: (0, 0),
            in_handler: false,
            arr: [(0, 0); 26],
            pool: [0; POOL],
            used: 0,
            procs: [(0, 0, 0); 16],
            nproc: 0,
            reps: [(0, 0, 0, 0); 8],
            nrep: 0,
        };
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
        // Step 258: the procedures, known before the program runs.
        for li in 0..b.count {
            let (_, body, end) = b.lines[li];
            if let Some(q) = b.def_proc(body, end) {
                let (ns, ne) = b.name_at(q, end);
                if ne > ns && b.nproc < b.procs.len() {
                    b.procs[b.nproc] = (ns, ne, li);
                    b.nproc += 1;
                }
            }
        }
        Ok(b)
    }

    /// A QL keyword, as short as its capitals: `REPeat` takes REP, REPE,
    /// …, REPEAT (`min` letters at least).
    fn kw_short(&self, p: usize, end: usize, full: &str, min: usize) -> Option<usize> {
        let p = self.ws(p, end);
        let mut q = p;
        while q < end && self.src[q].is_ascii_alphabetic() {
            q += 1;
        }
        let n = q - p;
        (n >= min && n <= full.len() && self.src[p..q].eq_ignore_ascii_case(&full.as_bytes()[..n])).then_some(q)
    }

    /// `DEFine PROCedure` at `p`: the position after it.
    fn def_proc(&self, p: usize, end: usize) -> Option<usize> {
        let q = self.kw_short(p, end, "DEFINE", 3)?;
        self.kw_short(q, end, "PROCEDURE", 4)
    }

    /// `END <word>` at `p` (`END DEFine`, `END REPeat`).
    fn end_of(&self, p: usize, end: usize, full: &str, min: usize) -> Option<usize> {
        let q = self.kw(p, end, "END")?;
        self.kw_short(q, end, full, min)
    }

    /// A name (letters, digits, `_`) at `p`: its bytes.
    fn name_at(&self, p: usize, end: usize) -> (usize, usize) {
        let p = self.ws(p, end);
        let mut q = p;
        while q < end && (self.src[q].is_ascii_alphanumeric() || self.src[q] == b'_') {
            q += 1;
        }
        (p, q)
    }

    fn same(&self, a: (usize, usize), b: (usize, usize)) -> bool {
        self.src[a.0..a.1].eq_ignore_ascii_case(&self.src[b.0..b.1])
    }

    /// On after line `l` (or past the end).
    fn after_line(&self, l: usize) -> Flow {
        if l + 1 < self.count {
            Flow::Jump(l + 1, self.lines[l + 1].1)
        } else {
            Flow::Jump(self.count, 0)
        }
    }

    /// The first line after `from` that starts with `END <word> [name]`.
    fn find_end(&self, from: usize, full: &str, min: usize, name: Option<(usize, usize)>) -> R<usize> {
        for j in from + 1..self.count {
            let (_, body, end) = self.lines[j];
            if let Some(q) = self.end_of(body, end, full, min) {
                let n = self.name_at(q, end);
                if name.is_none_or(|w| n.1 == n.0 || self.same(w, n)) {
                    return Ok(j);
                }
            }
        }
        Err("no END")
    }

    /// An array element's place in the pool (step 263).
    fn element(&self, i: usize, at: i64) -> R<usize> {
        let (start, len) = self.arr[i];
        if len == 0 {
            return Err("no DIM");
        }
        if at < 0 || at as usize >= len {
            return Err("bad argument");
        }
        Ok(start + at as usize)
    }

    /// `(index)` after an array's name.
    fn index(&self, p: usize, end: usize) -> R<(i64, usize)> {
        let (v, q) = self.expr(p + 1, end)?;
        let q = self.ws(q, end);
        if q >= end || self.src[q] != b')' {
            return Err("syntax error");
        }
        Ok((num(v)?, q + 1))
    }

    /// Runs the program to its end.
    pub fn run(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let mut li = 0;
        let mut pos = if self.count > 0 { self.lines[0].1 } else { 0 };
        while li < self.count {
            self.steps += 1;
            if self.steps > STEPS {
                return Err(Error { what: "too many steps", line: self.lines[li].0 });
            }
            let end = self.lines[li].2;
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
                Ok(Flow::End) => return Ok(()),
                // Step 259: ON ERROR GOTO catches it (not inside its own
                // handler, as in BBC BASIC and QL's WHEN ERRor).
                Err(what) if self.on_error.is_some() && !self.in_handler => {
                    let h = self.on_error.unwrap_or(0);
                    self.err = (err_number(what), self.lines[li].0);
                    self.err_at = (li, pos);
                    self.in_handler = true;
                    li = h;
                    pos = self.lines[h].1;
                }
                Err(what) => return Err(Error { what, line: self.lines[li].0 }),
            }
        }
        Ok(())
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
            return None;
        }
        let after = p + kb.len();
        if after < end && self.src[after].is_ascii_alphabetic() && kb[kb.len() - 1].is_ascii_alphabetic() {
            return None;
        }
        Some(after)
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
        if let Some(p) = self.kw(p, end, "PRINT").or_else(|| (self.src[p] == b'?').then_some(p + 1)) {
            return self.print(host, p, end).map(Flow::Next);
        }
        // Step 258: procedures. Reached in order, a DEFine is skipped.
        if self.def_proc(p, end).is_some() {
            let j = self.find_end(li, "DEFINE", 3, None)?;
            return Ok(self.after_line(j));
        }
        if self.end_of(p, end, "DEFINE", 3).is_some() {
            if self.nsub == 0 {
                return Ok(Flow::Next(end));
            }
            self.nsub -= 1;
            let (l, at) = self.subs[self.nsub];
            return Ok(Flow::Resume(l, at).fix(self));
        }
        // Step 258: named loops, REPeat name … END REPeat name; EXIT name
        // leaves one (an inner one too).
        if let Some(q) = self.kw_short(p, end, "REPEAT", 3) {
            let (ns, ne) = self.name_at(q, end);
            if self.nrep == self.reps.len() {
                return Err("too deep");
            }
            self.reps[self.nrep] = (ns, ne, li, ne);
            self.nrep += 1;
            return Ok(Flow::Next(ne));
        }
        if let Some(q) = self.end_of(p, end, "REPEAT", 3) {
            let n = self.name_at(q, end);
            while self.nrep > 0 {
                let r = self.reps[self.nrep - 1];
                if n.1 == n.0 || self.same(n, (r.0, r.1)) {
                    return Ok(Flow::Resume(r.2, r.3).fix(self));
                }
                self.nrep -= 1;
            }
            return Err("END REPeat without REPeat");
        }
        if let Some(q) = self.kw(p, end, "EXIT") {
            let n = self.name_at(q, end);
            while self.nrep > 0 {
                let r = self.reps[self.nrep - 1];
                self.nrep -= 1;
                if n.1 == n.0 || self.same(n, (r.0, r.1)) {
                    let j = self.find_end(li, "REPEAT", 3, Some((r.0, r.1)))?;
                    return Ok(self.after_line(j));
                }
            }
            return Err("END REPeat without REPeat");
        }
        // Step 263: DIM A(n) (n + 1 numbers, 0 to n), MAT A = x fills,
        // MAT PRINT A prints them.
        if let Some(mut q) = self.kw(p, end, "DIM") {
            loop {
                let ((i, s), r) = self.var(q, end)?;
                let r = self.ws(r, end);
                if s || r >= end || self.src[r] != b'(' {
                    return Err("syntax error");
                }
                let (n, r) = self.index(r, end)?;
                if n < 0 || self.used + n as usize + 1 > POOL {
                    return Err("out of memory");
                }
                self.arr[i] = (self.used, n as usize + 1);
                self.pool[self.used..self.used + n as usize + 1].fill(0);
                self.used += n as usize + 1;
                let r = self.ws(r, end);
                if r < end && self.src[r] == b',' {
                    q = r + 1;
                    continue;
                }
                return Ok(Flow::Next(r));
            }
        }
        if let Some(q) = self.kw(p, end, "MAT") {
            if let Some(q) = self.kw(q, end, "PRINT") {
                let ((i, _), r) = self.var(q, end)?;
                let (start, len) = self.arr[i];
                if len == 0 {
                    return Err("no DIM");
                }
                for k in 0..len {
                    let mut b = [0u8; 24];
                    host.print(dec(self.pool[start + k], &mut b));
                    host.print(if k + 1 == len { "\n" } else { " " });
                }
                return Ok(Flow::Next(r));
            }
            let ((i, _), r) = self.var(q, end)?;
            let r = self.ws(r, end);
            if r >= end || self.src[r] != b'=' {
                return Err("syntax error");
            }
            let (v, r) = self.expr(r + 1, end)?;
            let (start, len) = self.arr[i];
            if len == 0 {
                return Err("no DIM");
            }
            self.pool[start..start + len].fill(num(v)?);
            return Ok(Flow::Next(r));
        }
        if let Some(p) = self.kw(p, end, "IF") {
            let (v, p) = self.expr(p, end)?;
            let p = self.kw(p, end, "THEN").ok_or("syntax error")?;
            if num(v)? == 0 {
                return Ok(Flow::Next(end));
            }
            // THEN 100 is GOTO 100.
            let q = self.ws(p, end);
            if q < end && self.src[q].is_ascii_digit() {
                let (n, _) = self.expr(q, end)?;
                return Ok(Flow::Jump(self.find_line(num(n)?)?, 0).fix(self));
            }
            return self.statement(host, li, p, end);
        }
        if let Some(p) = self.kw(p, end, "GOTO") {
            let (n, _) = self.expr(p, end)?;
            return Ok(Flow::Jump(self.find_line(num(n)?)?, 0).fix(self));
        }
        if let Some(p) = self.kw(p, end, "GOSUB") {
            let (n, p) = self.expr(p, end)?;
            if self.nsub == self.subs.len() {
                return Err("too deep");
            }
            self.subs[self.nsub] = (li, p);
            self.nsub += 1;
            return Ok(Flow::Jump(self.find_line(num(n)?)?, 0).fix(self));
        }
        if let Some(_p) = self.kw(p, end, "RETURN") {
            if self.nsub == 0 {
                return Err("RETURN without GOSUB");
            }
            self.nsub -= 1;
            let (l, at) = self.subs[self.nsub];
            return Ok(Flow::Resume(l, at).fix(self));
        }
        // Step 259: ON ERROR GOTO <line> (0 turns it off), WHEN ERROR
        // GOTO <line> as a second spelling, RESUME [NEXT | <line>].
        if let Some(q) = self.kw(p, end, "ON").or_else(|| self.kw(p, end, "WHEN")) {
            let q = self.kw(q, end, "ERROR").ok_or("syntax error")?;
            let q = self.kw(q, end, "GOTO").ok_or("syntax error")?;
            let (n, q) = self.expr(q, end)?;
            let n = num(n)?;
            self.on_error = if n == 0 { None } else { Some(self.find_line(n)?) };
            return Ok(Flow::Next(q));
        }
        if let Some(q) = self.kw(p, end, "RESUME") {
            if !self.in_handler {
                return Err("RESUME without an error");
            }
            self.in_handler = false;
            let (l, at) = self.err_at;
            if self.kw(q, end, "NEXT").is_some() {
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
            let w = self.ws(q, end);
            if w < end && self.src[w].is_ascii_digit() {
                let (n, _) = self.expr(w, end)?;
                return Ok(Flow::Jump(self.find_line(num(n)?)?, 0).fix(self));
            }
            return Ok(Flow::Jump(l, at));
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
            let (from, p) = self.expr(p + 1, end)?;
            let p = self.kw(p, end, "TO").ok_or("syntax error")?;
            let (to, p) = self.expr(p, end)?;
            let (step, p) = match self.kw(p, end, "STEP") {
                Some(p) => {
                    let (s, p) = self.expr(p, end)?;
                    (num(s)?, p)
                }
                None => (1, p),
            };
            self.nums[var.0] = num(from)?;
            if self.nfor == self.fors.len() {
                return Err("too deep");
            }
            self.fors[self.nfor] = (var.0, num(to)?, step, li, p);
            self.nfor += 1;
            return Ok(Flow::Next(p));
        }
        if let Some(p) = self.kw(p, end, "NEXT") {
            let q = self.ws(p, end);
            let (want, p) = if q < end && self.src[q].is_ascii_alphabetic() {
                let (v, p) = self.var(q, end)?;
                (Some(v.0), p)
            } else {
                (None, p)
            };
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
                    self.nfor -= 1;
                    return Ok(Flow::Next(p));
                }
                self.nfor -= 1;
            }
            return Err("NEXT without FOR");
        }
        if let Some(p) = self.kw(p, end, "DOS") {
            let (v, p) = self.expr(p, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            host.dos(t.as_str());
            return Ok(Flow::Next(p));
        }
        if let Some(p) = self.kw(p, end, "LUX") {
            let (v, p) = self.expr(p, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            host.lux(t.as_str());
            return Ok(Flow::Next(p));
        }
        // Step 258: a procedure called by its name.
        let n = self.name_at(p, end);
        if n.1 > n.0 {
            let after = self.ws(n.1, end);
            if after >= end || self.src[after] == b':' {
                if let Some(k) = (0..self.nproc).find(|&k| self.same(n, (self.procs[k].0, self.procs[k].1))) {
                    if self.nsub == self.subs.len() {
                        return Err("too deep");
                    }
                    self.subs[self.nsub] = (li, after);
                    self.nsub += 1;
                    return Ok(self.after_line(self.procs[k].2));
                }
            }
        }
        let p = self.kw(p, end, "LET").unwrap_or(p);
        let (var, p) = self.var(p, end)?;
        let p = self.ws(p, end);
        // Step 263: A(i) = x.
        if !var.1 && p < end && self.src[p] == b'(' {
            let (at, q) = self.index(p, end)?;
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b'=' {
                return Err("syntax error");
            }
            let (v, q) = self.expr(q + 1, end)?;
            let e = self.element(var.0, at)?;
            self.pool[e] = num(v)?;
            return Ok(Flow::Next(q));
        }
        if p >= end || self.src[p] != b'=' {
            return Err("syntax error");
        }
        let (v, p) = self.expr(p + 1, end)?;
        match (var.1, v) {
            (false, Val::Num(n)) => self.nums[var.0] = n,
            (true, Val::Str(t)) => self.strs[var.0] = t,
            _ => return Err("type mismatch"),
        }
        Ok(Flow::Next(p))
    }

    fn print(&mut self, host: &mut dyn Host, mut p: usize, end: usize) -> R<usize> {
        let mut newline = true;
        loop {
            p = self.ws(p, end);
            if p >= end || self.src[p] == b':' {
                break;
            }
            let (v, q) = self.expr(p, end)?;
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

    /// A variable: (letter 0..25, is text), and the position after it.
    fn var(&self, p: usize, end: usize) -> R<((usize, bool), usize)> {
        let p = self.ws(p, end);
        if p >= end || !self.src[p].is_ascii_alphabetic() {
            return Err("syntax error");
        }
        let i = (self.src[p].to_ascii_uppercase() - b'A') as usize;
        let mut q = p + 1;
        // Longer names use their first letter (A, ALPHA are the same).
        while q < end && self.src[q].is_ascii_alphanumeric() {
            q += 1;
        }
        if q < end && self.src[q] == b'$' {
            return Ok(((i, true), q + 1));
        }
        Ok(((i, false), q))
    }

    fn expr(&self, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.and(p, end)?;
        while let Some(q) = self.kw(p, end, "OR") {
            let (b, q) = self.and(q, end)?;
            a = Val::Num(((num(a)? != 0) || (num(b)? != 0)) as i64 * -1);
            p = q;
        }
        Ok((a, p))
    }

    fn and(&self, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.not(p, end)?;
        while let Some(q) = self.kw(p, end, "AND") {
            let (b, q) = self.not(q, end)?;
            a = Val::Num(((num(a)? != 0) && (num(b)? != 0)) as i64 * -1);
            p = q;
        }
        Ok((a, p))
    }

    fn not(&self, p: usize, end: usize) -> R<(Val, usize)> {
        if let Some(q) = self.kw(p, end, "NOT") {
            let (v, q) = self.not(q, end)?;
            return Ok((Val::Num((num(v)? == 0) as i64 * -1), q));
        }
        self.compare(p, end)
    }

    fn compare(&self, p: usize, end: usize) -> R<(Val, usize)> {
        let (a, p) = self.add(p, end)?;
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
        let (b, r) = self.add(q + len, end)?;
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

    fn add(&self, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.mul(p, end)?;
        loop {
            let q = self.ws(p, end);
            if q >= end || (self.src[q] != b'+' && self.src[q] != b'-') {
                return Ok((a, p));
            }
            let plus = self.src[q] == b'+';
            let (b, r) = self.mul(q + 1, end)?;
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

    fn mul(&self, p: usize, end: usize) -> R<(Val, usize)> {
        let (mut a, mut p) = self.unary(p, end)?;
        loop {
            let q = self.ws(p, end);
            let op = if q < end && (self.src[q] == b'*' || self.src[q] == b'/') {
                Some((self.src[q], q + 1))
            } else {
                self.kw(q, end, "MOD").map(|r| (b'%', r))
            };
            let Some((op, q)) = op else { return Ok((a, p)) };
            let (b, r) = self.unary(q, end)?;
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

    fn unary(&self, p: usize, end: usize) -> R<(Val, usize)> {
        let q = self.ws(p, end);
        if q < end && self.src[q] == b'-' {
            let (v, r) = self.unary(q + 1, end)?;
            return Ok((Val::Num(-num(v)?), r));
        }
        self.primary(q, end)
    }

    fn primary(&self, p: usize, end: usize) -> R<(Val, usize)> {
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
            let (v, q) = self.expr(p + 1, end)?;
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b')' {
                return Err("syntax error");
            }
            return Ok((v, q + 1));
        }
        // Step 259: ERR, ERL and ERR$ (before the variables E...).
        if let Some(q) = self.kw(p, end, "ERR$") {
            let mut t = Text::new();
            t.push(err_text(self.err.0).as_bytes());
            return Ok((Val::Str(t), q));
        }
        if let Some(q) = self.kw(p, end, "ERL") {
            return Ok((Val::Num(self.err.1 as i64), q));
        }
        if let Some(q) = self.kw(p, end, "ERR") {
            return Ok((Val::Num(self.err.0), q));
        }
        // Step 261: text and number functions with one to three arguments.
        const MANY: [&str; 11] =
            ["LEFT$(", "RIGHT$(", "MID$(", "INSTR(", "HEX$(", "BIN$(", "VAL(", "ASC(", "UPPER$(", "LOWER$(", "FILL$("];
        for (f, name) in MANY.iter().enumerate() {
            let Some(mut q) = self.kw(p, end, name) else { continue };
            let mut args = [Val::Num(0), Val::Num(0), Val::Num(0)];
            let mut n = 0;
            loop {
                let (v, r) = self.expr(q, end)?;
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
            return Ok((func(f, &args[..n])?, q));
        }
        for (name, f) in [("LEN(", 0), ("ABS(", 1), ("STR$(", 2), ("CHR$(", 3)] {
            if let Some(q) = self.kw(p, end, name) {
                let (v, q) = self.expr(q, end)?;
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
                return Ok((out, q + 1));
            }
        }
        if c.is_ascii_alphabetic() {
            let ((i, s), q) = self.var(p, end)?;
            if !s && q < end && self.src[q] == b'(' {
                let (at, r) = self.index(q, end)?;
                return Ok((Val::Num(self.pool[self.element(i, at)?]), r));
            }
            return Ok((if s { Val::Str(self.strs[i]) } else { Val::Num(self.nums[i]) }, q));
        }
        Err("syntax error")
    }
}

fn num(v: Val) -> R<i64> {
    match v {
        Val::Num(n) => Ok(n),
        Val::Str(_) => Err("type mismatch"),
    }
}

/// Step 259: the error numbers (as ERR gives them) and their words.
const ERRORS: [(&str, i64); 9] = [
    ("syntax error", 1),
    ("type mismatch", 2),
    ("division by zero", 3),
    ("no such line", 4),
    ("RETURN without GOSUB", 5),
    ("NEXT without FOR", 6),
    ("too deep", 7),
    ("bad argument", 8),
    ("RESUME without an error", 9),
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
/// LOWER$, FILL$ (numbered as in `MANY`). Positions count characters
/// from 1, so `MID$("Đurđevdan", 1, 2)` is "Đu".
fn func(f: usize, a: &[Val]) -> R<Val> {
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

/// A number as text.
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

enum Flow {
    /// Go on after this position.
    Next(usize),
    /// Go to line index and position (0: the line's start).
    Jump(usize, usize),
    /// Back into a line after a statement (GOSUB's return, FOR's body).
    Resume(usize, usize),
    End,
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
    }

    fn run(p: &str) -> String {
        let mut b = Basic::new(p).unwrap();
        let mut o = Out(String::new());
        b.run(&mut o).unwrap();
        o.0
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
    fn procedures_and_loops() {
        let p = "DEFine PROCedure pozdrav\n PRINT \"Zdravo\"\nEND DEFine\nI = 0\nREPeat brojanje\n I = I + 1\n IF I > 3 THEN EXIT brojanje\n pozdrav\nEND REPeat brojanje\nPRINT \"kraj \"; I";
        assert_eq!(run(p), "Zdravo\nZdravo\nZdravo\nkraj 4\n");
        let q = "REP spolja\n REP unutra\n  N = N + 1\n  IF N = 2 THEN EXIT spolja\n END REP unutra\nEND REP spolja\nPRINT N";
        assert_eq!(run(q), "2\n");
    }

    #[test]
    fn arrays() {
        let p = "DIM A(4), B(2)\nFOR I = 0 TO 4 : A(I) = I * I : NEXT\nPRINT A(3) + A(4)\nMAT B = 7\nMAT PRINT B\nMAT PRINT A";
        assert_eq!(run(p), "25\n7 7 7\n0 1 4 9 16\n");
        let mut b = Basic::new("DIM A(2)\nPRINT A(3)").unwrap();
        assert!(b.run(&mut Out(String::new())).is_err());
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
}
