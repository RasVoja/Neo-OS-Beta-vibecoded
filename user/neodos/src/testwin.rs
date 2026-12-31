//! The tester's list as a window (step 691, round 60; the owner: *"like a
//! to-do list in Quill, with comments, in a debug menu: test tasks, the
//! tester's desk and report a bug"*). `TESTER WINDOW` (SR `TESTER
//! PROZOR`) or Help › Testing › Test tasks.
//!
//! End user: every task is a row with a box; click the box (or P, F, S)
//! for passed, failed or skipped, C writes a comment, the task's whole
//! text and its comment stand below the list; Export puts the results on
//! the stick, Report a bug writes one file for the developers.
//! Power user: the same marks and notes as `TESTER PASS|FAIL|SKIP` and
//! `TESTER NOTE` (DH0:tester/marks and tester/notes), so the window, `TESTER
//! GO` and the Word file always agree; numbers are the Word file's.
//!
//! Inspired by: Microsoft To Do (2017), Things (Cultured Code, 2009), the
//! Amiga's MultiView over a list (Commodore, 1992), Feedback Hub (Windows,
//! 2015).

use crate::ctxrun::{row, Ctx, Row};
use crate::tester::{self, MOST};
use crate::tr;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const CW: i32 = 8;
const LH: i32 = 16;
/// The button strip.
const TB: i32 = 24;
/// The list: rows from here.
const Y0: i32 = TB + 4;
const ROWS: usize = 13;
/// The task's text and its comment, under the list.
const DY: i32 = Y0 + ROWS as i32 * LH + 6;
const COLS: usize = ((W - 16) / CW) as usize;

const PAGE: u32 = 0xFBFAF6;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x7A7A7A;
const ACCENT: u32 = 0x2F6FD0;
const BAR: u32 = 0xE4E2DC;
const SELECT: u32 = 0xBFD4F2;
const PASS: u32 = 0x3A9A4A;
const FAIL: u32 = 0xC83A3A;
const SKIP: u32 = 0x9A9A9A;

/// The strip: the word on it (SR, EN) and the key it types.
const BUTTONS: [(&str, &str, &[u8]); 8] = [
    ("Prošao", "Passed", b"p"),
    ("Pao", "Failed", b"f"),
    ("Preskoči", "Skip", b"s"),
    ("Komentar", "Comment", b"c"),
    ("Otvoreni", "Open only", b"o"),
    ("Izvezi", "Export", b"e"),
    ("Prijavi grešku", "Report a bug", b"r"),
    ("?", "?", b"\x1bOP"),
];

const MENU: [Row; 9] = [
    row("Prošao", "Passed", ("P", "P"), b"p"),
    row("Pao", "Failed", ("F", "F"), b"f"),
    row("Preskoči", "Skip", ("S", "S"), b"s"),
    row("Ponovo otvoren", "Open again", ("Razmak", "Space"), b" ").under(),
    row("Komentar…", "Comment…", ("C", "C"), b"c").under(),
    row("Samo otvoreni zadaci", "Only open tasks", ("O", "O"), b"o"),
    row("Izvezi rezultate", "Export the results", ("E", "E"), b"e"),
    row("Prijavi grešku…", "Report a bug…", ("R", "R"), b"r").under(),
    row("Pomoć", "Help", ("F1", "F1"), b"\x1bOP"),
];

fn button_at(k: usize) -> (i32, i32) {
    let mut x = 6;
    for (i, b) in BUTTONS.iter().enumerate() {
        let w = tr(b.0, b.1).as_str().chars().count() as i32 * CW + 12;
        if i == k {
            return (x, w);
        }
        // Gaps after the marks and after Comment group them.
        x += w + if matches!(i, 2 | 4 | 6) { 12 } else { 4 };
    }
    (x, 0)
}

fn button_hit(x: i32) -> Option<usize> {
    (0..BUTTONS.len()).find(|&k| {
        let (bx, bw) = button_at(k);
        x >= bx && x < bx + bw
    })
}

/// One task of the list: its number and where its text is.
#[derive(Clone, Copy)]
struct Task {
    n: u16,
    at: u32,
    len: u32,
}

static mut LIST: [Task; MOST] = [Task { n: 0, at: 0, len: 0 }; MOST];

fn list() -> &'static mut [Task; MOST] {
    // Safe: only the one thread of Neo DOS uses it, one window at a time.
    unsafe { &mut *core::ptr::addr_of_mut!(LIST) }
}

/// What the line at the bottom is typing into.
#[derive(Clone, Copy, PartialEq)]
enum Typing {
    No,
    Comment,
    Report,
}

struct State {
    count: usize,
    /// The rows shown (open only or all): indexes into the list.
    shown: [u16; MOST],
    shown_n: usize,
    sel: usize,
    top: usize,
    open_only: bool,
    typing: Typing,
    field: [u8; 120],
    field_n: usize,
    help: bool,
    note: &'static str,
}

impl State {
    fn refilter(&mut self, marks: &[u8; MOST]) {
        let keep = self.shown.get(self.sel).copied();
        self.shown_n = 0;
        for (i, t) in list()[..self.count].iter().enumerate() {
            let m = marks.get(t.n as usize - 1).copied().unwrap_or(b' ');
            if !self.open_only || m == b' ' || Some(i as u16) == keep {
                self.shown[self.shown_n] = i as u16;
                self.shown_n += 1;
            }
        }
        self.sel = self.sel.min(self.shown_n.saturating_sub(1));
        self.scroll();
    }

    fn scroll(&mut self) {
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + ROWS {
            self.top = self.sel + 1 - ROWS;
        }
    }

    fn task(&self) -> Option<Task> {
        (self.shown_n > 0).then(|| list()[self.shown[self.sel] as usize])
    }
}

fn text_of(text: &str, t: Task) -> &str {
    text.get(t.at as usize..(t.at + t.len) as usize).unwrap_or("")
}

/// "[S-180 4du/1] Try | Expect": the tag, the try and the expect.
fn parts(line: &str) -> (&str, &str, &str) {
    let (tag, rest) = match line.strip_prefix('[').and_then(|r| r.split_once(']')) {
        Some((t, r)) => (t, r.trim()),
        None => ("", line),
    };
    let (try_, expect) = rest.split_once('|').map_or((rest, ""), |(a, b)| (a.trim(), b.trim()));
    (tag, try_, expect)
}

/// The first `cols` letters of `s` (whole UTF-8 letters).
fn cut(s: &str, cols: usize) -> &str {
    match s.char_indices().nth(cols) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

/// Draws `s` wrapped to `cols` letters from row `y`, at most `most` rows;
/// returns the rows used.
fn wrapped(c: &Canvas, x: i32, y: i32, s: &str, cols: usize, most: usize, ink: u32) -> usize {
    let mut rows = 0;
    let mut rest = s.trim();
    while !rest.is_empty() && rows < most {
        let line = if rest.chars().count() <= cols {
            rest
        } else {
            let head = cut(rest, cols);
            match head.rfind(' ') {
                Some(sp) if sp > cols / 3 => &rest[..sp],
                _ => head,
            }
        };
        c.text(x, y + rows as i32 * LH, line, 1, ink);
        rest = rest[line.len()..].trim_start();
        rows += 1;
    }
    rows
}

fn mark_colour(m: u8) -> Option<u32> {
    match m {
        b'P' => Some(PASS),
        b'F' => Some(FAIL),
        b'S' => Some(SKIP),
        _ => None,
    }
}

fn draw(c: &Canvas, st: &State, text: &str, marks: &[u8; MOST], notes: &str) {
    c.rect(0, 0, W, H, PAGE);
    // The strip.
    c.rect(0, 0, W, TB, BAR);
    c.rect(0, TB - 1, W, 1, 0xC8C4BA);
    for (k, b) in BUTTONS.iter().enumerate() {
        let (x, w) = button_at(k);
        let lit = k == 4 && st.open_only;
        c.rect(x, 3, w, TB - 7, if lit { ACCENT } else { 0xF4F2EC });
        c.frame(x, 3, w, TB - 7, 0xB8B4AA);
        if let Some(col) = [PASS, FAIL, SKIP].get(k) {
            c.rect(x + 1, TB - 6, w - 2, 2, *col);
        }
        c.text(x + 6, 4, tr(b.0, b.1).as_str(), 1, if lit { 0xFFFFFF } else { INK });
    }
    // The rows: a box, the number, the tag and the try.
    for r in 0..ROWS {
        let k = st.top + r;
        if k >= st.shown_n {
            break;
        }
        let t = list()[st.shown[k] as usize];
        let y = Y0 + r as i32 * LH;
        if k == st.sel {
            c.rect(2, y - 1, W - 4, LH, SELECT);
        }
        let m = marks.get(t.n as usize - 1).copied().unwrap_or(b' ');
        c.frame(8, y + 2, 11, 11, 0x6A6A6A);
        if let Some(col) = mark_colour(m) {
            c.rect(10, y + 4, 7, 7, col);
        }
        let (tag, try_, _) = parts(text_of(text, t));
        let has_note = !tester::note_of(notes, t.n as usize).is_empty();
        let mut head = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut head, format_args!("{:>3} {}", t.n, tag));
        c.text(26, y, head.as_str(), 1, MUTED);
        let x = 26 + (head.as_str().chars().count() as i32 + 1) * CW;
        let room = ((W - 12 - x) / CW) as usize - if has_note { 2 } else { 0 };
        c.text(x, y, cut(try_, room), 1, if m == b' ' { INK } else { MUTED });
        if has_note {
            // A small note mark: this task has a comment.
            c.text(W - 22, y, "*", 1, ACCENT);
        }
    }
    // The task in full, and its comment.
    c.rect(0, DY - 4, W, 1, 0xC8C4BA);
    let mut y = DY;
    if let Some(t) = st.task() {
        let (tag, try_, expect) = parts(text_of(text, t));
        let m = marks.get(t.n as usize - 1).copied().unwrap_or(b' ');
        let mut head = neo_rt::lang::Txt::new();
        let word = match m {
            b'P' => tr("prošao", "passed"),
            b'F' => tr("pao", "failed"),
            b'S' => tr("preskočen", "skipped"),
            _ => tr("otvoren", "open"),
        };
        let _ = core::fmt::Write::write_fmt(
            &mut head,
            format_args!("{} {} ({}), {}", tr("Zadatak", "Task").as_str(), t.n, tag, word.as_str()),
        );
        c.text(8, y, head.as_str(), 1, mark_colour(m).unwrap_or(ACCENT));
        y += LH;
        let mut probaj = neo_rt::lang::Txt::new();
        probaj.push(tr("Probaj: ", "Try: ").as_str());
        probaj.push(cut(try_, 200));
        y += wrapped(c, 8, y, probaj.as_str(), COLS, 2, INK) as i32 * LH;
        let mut ocekuj = neo_rt::lang::Txt::new();
        ocekuj.push(tr("Očekuj: ", "Expect: ").as_str());
        ocekuj.push(cut(expect, 200));
        y += wrapped(c, 8, y, ocekuj.as_str(), COLS, 2, INK) as i32 * LH;
        let note = tester::note_of(notes, t.n as usize);
        if st.typing != Typing::Comment && !note.is_empty() {
            let mut k = neo_rt::lang::Txt::new();
            k.push(tr("Komentar: ", "Comment: ").as_str());
            k.push(cut(note, 200));
            wrapped(c, 8, y, k.as_str(), COLS, 1, ACCENT);
        }
    }
    // The bottom line: typing, a note, or the counts.
    let by = H - LH - 4;
    c.rect(0, by - 3, W, LH + 7, BAR);
    match st.typing {
        Typing::No => {
            let done =
                list()[..st.count].iter().filter(|t| marks.get(t.n as usize - 1).is_some_and(|&m| m != b' ')).count();
            let mut line = neo_rt::lang::Txt::new();
            if st.note.is_empty() {
                let _ = core::fmt::Write::write_fmt(
                    &mut line,
                    format_args!(
                        "{} {}, {} {}.  {}",
                        tr("Zadataka:", "Tasks:").as_str(),
                        st.count,
                        tr("označeno", "marked").as_str(),
                        done,
                        tr("P F S, C komentar, Esc zatvara, F1 pomoć", "P F S, C comment, Esc closes, F1 help")
                            .as_str()
                    ),
                );
            } else {
                line.push(st.note);
            }
            c.text(8, by, line.as_str(), 1, INK);
        }
        Typing::Comment | Typing::Report => {
            let label = if st.typing == Typing::Comment {
                tr("Komentar: ", "Comment: ")
            } else {
                tr("Šta se desilo: ", "What happened: ")
            };
            let typed = core::str::from_utf8(&st.field[..st.field_n]).unwrap_or("");
            c.text(8, by, label.as_str(), 1, ACCENT);
            let x = 8 + label.as_str().chars().count() as i32 * CW;
            let room = ((W - x - 16) / CW) as usize;
            let n = typed.chars().count();
            let shown =
                if n > room { typed.char_indices().nth(n - room).map_or(typed, |(i, _)| &typed[i..]) } else { typed };
            c.text(x, by, shown, 1, INK);
            c.rect(x + shown.chars().count() as i32 * CW, by, 2, LH - 2, ACCENT);
        }
    }
    if st.help {
        draw_help(c);
    }
}

fn draw_help(c: &Canvas) {
    let lines: [(&str, &str); 12] = [
        ("Zadaci za test: pomoć (F1)", "Test tasks: help (F1)"),
        ("Strelice gore i dole, točkić: zadaci.", "Up and down arrows, the wheel: the tasks."),
        (
            "P prošao, F pao, S preskočen; klik na kućicu menja.",
            "P passed, F failed, S skipped; a click on the box changes it.",
        ),
        ("Posle oznake ide sledeći zadatak.", "After a mark the next task comes."),
        ("C ili Enter: komentar; Enter čuva, Esc odustaje.", "C or Enter: a comment; Enter keeps it, Esc gives up."),
        ("Space briše oznaku (opet otvoren).", "Space clears the mark (open again)."),
        ("O: samo otvoreni zadaci, ili svi.", "O: open tasks only, or all of them."),
        ("E: izvoz na stik (TXT i MD), bez Worda.", "E: export to the stick (TXT and MD), no Word needed."),
        ("R: prijava greške sa oznakama i dnevnikom.", "R: a bug report with the marks and the log."),
        ("Brojevi su isti kao u Word fajlu i TESTER KRENI.", "The numbers are the Word file's and TESTER GO's."),
        ("Ispod: TESTER PASS|FAIL|SKIP <n> u Neo DOS-u.", "Underneath: TESTER PASS|FAIL|SKIP <n> in Neo DOS."),
        ("Bilo koji taster zatvara ovo.", "Any key closes this."),
    ];
    let (x, y, w, h) = (30, 36, W - 60, 24 + lines.len() as i32 * LH);
    c.rect(x + 4, y + 4, w, h, 0xC8C6C0);
    c.rect(x, y, w, h, 0xFFFFFF);
    c.frame(x, y, w, h, ACCENT);
    for (k, (sr, en)) in lines.iter().enumerate() {
        c.text(x + 12, y + 12 + k as i32 * LH, tr(sr, en).as_str(), 1, if k == 0 { ACCENT } else { INK });
    }
}

/// TESTER WINDOW: the list in a window until Esc.
pub fn open() {
    crate::drawer::close_window();
    let text = tester::tasks();
    // Index the task lines: "<n> | [tag] try | expect".
    let mut count = 0;
    let mut at = 0usize;
    for line in text.split_inclusive('\n') {
        let l = line.trim_end();
        if let Some((n, rest)) = l.split_once('|') {
            if let Ok(n) = n.trim().parse::<u16>() {
                if count < MOST && n >= 1 && (n as usize) <= MOST {
                    let off = at + (l.len() - rest.len()) + (rest.len() - rest.trim_start().len());
                    list()[count] = Task { n, at: off as u32, len: rest.trim().len() as u32 };
                    count += 1;
                }
            }
        }
        at += line.len();
    }
    if count == 0 {
        println!("{}", tr("Na ovom ISO-u nema liste zadataka.", "This ISO has no task list."));
        return;
    }
    let Ok(win) = Window::open("Tester", W, H) else {
        println!("{}", tr("TESTER PROZOR treba radni sto.", "TESTER WINDOW needs the desk."));
        return;
    };
    println!(
        "{} {} {}",
        tr("Zadaci za test u prozoru:", "Test tasks in a window:"),
        count,
        tr("(P, F, S, C komentar, Esc zatvara).", "(P, F, S, C comment, Esc closes).")
    );
    let mut marks = tester::marks();
    let mut st = State {
        count,
        shown: [0; MOST],
        shown_n: 0,
        sel: 0,
        top: 0,
        open_only: false,
        typing: Typing::No,
        field: [0; 120],
        field_n: 0,
        help: false,
        note: "",
    };
    st.refilter(&marks);
    // Start at the first open task.
    if let Some(k) = (0..st.shown_n).find(|&k| marks[list()[st.shown[k] as usize].n as usize - 1] == b' ') {
        st.sel = k;
        st.scroll();
    }
    let mut ctx = Ctx::new();
    let mut esc = 0u8;
    let mut redraw = true;
    'run: loop {
        while let Some(e) = ctx.next(&win) {
            redraw = true;
            if matches!(e, Event::Look) {
                continue;
            }
            if st.help {
                // Any key or click closes the help.
                if !matches!(e, Event::Wheel(_) | Event::WheelLines(_)) {
                    st.help = false;
                    esc = 0;
                    continue;
                }
            }
            if st.typing != Typing::No {
                match e {
                    Event::Quit => break 'run,
                    Event::Key(0x1B) => {
                        st.typing = Typing::No;
                        st.field_n = 0;
                    }
                    Event::Key(b'\r' | b'\n') => {
                        let typed = core::str::from_utf8(&st.field[..st.field_n]).unwrap_or("").trim();
                        let mut keep = [0u8; 120];
                        let k = typed.len();
                        keep[..k].copy_from_slice(typed.as_bytes());
                        let typed = core::str::from_utf8(&keep[..k]).unwrap_or("");
                        if st.typing == Typing::Comment {
                            if let Some(t) = st.task() {
                                tester::set_note(t.n as usize, typed);
                                st.note = if typed.is_empty() {
                                    tr_static("Komentar obrisan.", "Comment removed.")
                                } else {
                                    tr_static("Komentar sačuvan.", "Comment kept.")
                                };
                            }
                        } else {
                            tester::report(typed);
                            st.note = tr_static(
                                "Prijava greške je upisana (vidi Neo DOS iza prozora).",
                                "The bug report is written (see Neo DOS behind the window).",
                            );
                        }
                        st.typing = Typing::No;
                        st.field_n = 0;
                    }
                    Event::Key(8 | 0x7F) => {
                        while st.field_n > 0 {
                            st.field_n -= 1;
                            if st.field[st.field_n] & 0xC0 != 0x80 {
                                break;
                            }
                        }
                    }
                    Event::Key(b) if b >= 0x20 && b != b'|' => {
                        if st.field_n < st.field.len() {
                            st.field[st.field_n] = b;
                            st.field_n += 1;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            let took = ctx.table(&e, (W, H), |_, y| {
                let k = st.top + ((y - Y0).max(0) / LH) as usize;
                if y >= Y0 && y < Y0 + ROWS as i32 * LH && k < st.shown_n {
                    st.sel = k;
                }
                // No task to mark when the list is empty.
                let open = st.task().is_some_and(|t| marks[t.n as usize - 1] == b' ');
                (
                    &MENU,
                    if st.shown_n == 0 {
                        !0b11111
                    } else if open {
                        !(1 << 3)
                    } else {
                        !0
                    },
                )
            });
            if took {
                continue;
            }
            let mut key: Option<u8> = None;
            match e {
                Event::Quit => break 'run,
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(b'O') if esc == 1 => esc = 3,
                Event::Key(b'P') if esc == 3 => {
                    // F1, or Help › This program on the menu bar.
                    st.help = true;
                    esc = 0;
                }
                Event::Key(k @ (b'A' | b'B')) if esc == 2 => {
                    if k == b'A' {
                        if st.sel == 0 {
                            crate::soundfont::haptic();
                        }
                        st.sel = st.sel.saturating_sub(1);
                    } else if st.sel + 1 < st.shown_n {
                        st.sel += 1;
                    } else {
                        // Step 1473: the end of the list, a click you feel.
                        crate::soundfont::haptic();
                    }
                    st.scroll();
                    esc = 0;
                }
                Event::Key(k @ (b'5' | b'6')) if esc == 2 => {
                    // Page up and down: the rest of the sequence is a ~.
                    st.sel = if k == b'5' {
                        st.sel.saturating_sub(ROWS)
                    } else {
                        (st.sel + ROWS).min(st.shown_n.saturating_sub(1))
                    };
                    st.scroll();
                    esc = 4;
                }
                Event::Key(b'~') if esc == 4 => esc = 0,
                Event::Key(b) => {
                    esc = 0;
                    key = Some(b);
                }
                Event::Click { x, y, .. } if y < TB => {
                    if let Some(k) = button_hit(x) {
                        ctx.feed(BUTTONS[k].2);
                    }
                }
                Event::Click { x, y, .. } if y >= Y0 && y < Y0 + ROWS as i32 * LH => {
                    let k = st.top + ((y - Y0) / LH) as usize;
                    if k < st.shown_n {
                        st.sel = k;
                        if x < 24 {
                            // The box: open, passed, failed, skipped, open.
                            let n = list()[st.shown[k] as usize].n as usize;
                            let next = match marks[n - 1] {
                                b' ' => b'P',
                                b'P' => b'F',
                                b'F' => b'S',
                                _ => b' ',
                            };
                            tester::set_mark(n, next);
                            marks = tester::marks();
                        }
                    }
                }
                Event::Wheel(s) | Event::WheelLines(s) => {
                    st.top = if s > 0 {
                        st.top.saturating_sub(s as usize)
                    } else {
                        (st.top + (-s) as usize).min(st.shown_n.saturating_sub(ROWS))
                    };
                    st.sel = st.sel.clamp(st.top, (st.top + ROWS - 1).min(st.shown_n.saturating_sub(1)));
                }
                _ => {}
            }
            let Some(b) = key else { continue };
            st.note = "";
            let lower = if b.is_ascii_uppercase() { b | 0x20 } else { b };
            match lower {
                m @ (b'p' | b'f' | b's' | b'n') => {
                    if let Some(t) = st.task() {
                        let mark = match m {
                            b'p' => b'P',
                            b's' => b'S',
                            _ => b'F',
                        };
                        tester::set_mark(t.n as usize, mark);
                        marks = tester::marks();
                        if st.sel + 1 < st.shown_n {
                            st.sel += 1;
                        }
                        if st.open_only {
                            st.refilter(&marks);
                        }
                        st.scroll();
                    }
                }
                b' ' => {
                    if let Some(t) = st.task() {
                        tester::set_mark(t.n as usize, b' ');
                        marks = tester::marks();
                    }
                }
                b'c' | b'\r' | b'\n' => {
                    if let Some(t) = st.task() {
                        // The comment there so far, to change it.
                        let old = tester::note_of(tester::notes(), t.n as usize);
                        let k = old.len().min(st.field.len());
                        st.field[..k].copy_from_slice(&old.as_bytes()[..k]);
                        st.field_n = k;
                        st.typing = Typing::Comment;
                    }
                }
                b'o' => {
                    st.open_only = !st.open_only;
                    st.refilter(&marks);
                }
                b'e' => {
                    tester::export();
                    st.note = tr_static(
                        "Rezultati su upisani na stik ili DH0: (tester-results.txt i .md).",
                        "The results are written to the stick or DH0: (tester-results.txt and .md).",
                    );
                }
                b'r' => {
                    st.field_n = 0;
                    st.typing = Typing::Report;
                }
                b'?' => st.help = true,
                _ => {}
            }
        }
        redraw |= ctx.settle();
        if esc == 1 {
            break;
        }
        if redraw {
            draw(&win.canvas, &st, text, &marks, tester::notes());
            ctx.paint(
                &win,
                &neo_gfx::ctxmenu::Colors { page: PAGE, ink: INK, muted: MUTED, accent: ACCENT, line: BAR },
            );
            let _ = win.drawn();
            redraw = false;
        }
        neo_rt::sleep(1);
    }
    let _ = win.close();
    println!("{}", tr("Zadaci za test su zatvoreni; oznake su sačuvane.", "Test tasks closed; the marks are kept."));
}

fn tr_static(sr: &'static str, en: &'static str) -> &'static str {
    if crate::dos_lang() >= 2 {
        sr
    } else {
        en
    }
}
