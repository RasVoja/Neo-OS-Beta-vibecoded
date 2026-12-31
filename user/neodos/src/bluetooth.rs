//! BLUETOOTH / PLAVIZUB (step 627): wireless keyboards, mice and game pads.
//! With nothing after it, a window: what is paired, what is near, pairing
//! with the number to type, forgetting. The same in words: `LIST`, `SCAN`,
//! `PAIR <n>`, `YES`, `NO`, `CONNECT`, `DISCONNECT`, `FORGET <n>`, `ON`,
//! `OFF`, `FIRMWARE`.
//!
//! The work itself is done by the program `bluetooth` (`user/bluetooth`),
//! which has the adapter and nothing else; this file only shows its state
//! and sends it words. Its keys are in `DH0:bluetooth/paired.txt`.
//!
//! End user: open, wait for the name, Enter, type the number. Power user:
//! every step is a command, `BLUETOOTH LIST` gives the address and signal.
//!
//! Inspired by: Bluetooth File Exchange and the Setup Assistant (Mac OS X
//! 10.2, 2002), Blueman (2008), Windows 10's Swift Pair (2018).

use crate::ctxrun::{row, Ctx, Row};
use crate::{tr, Shell, Txt, KEYBOARD};
use core::fmt::Write;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::{println, HW_BLUETOOTH};

const FOLDER: &str = "DH0:devs/firmware/";
/// The most devices shown.
const N: usize = 24;

#[derive(Clone, Copy)]
struct Dev<'a> {
    addr: &'a str,
    le: bool,
    kind: &'a str,
    signal: i32,
    paired: bool,
    on: bool,
    battery: u8,
    name: &'a str,
}

/// The service's state, read once.
struct State<'a> {
    adapter: &'a str,
    rest: &'a str,
    looking: bool,
    devs: [Option<Dev<'a>>; N],
    n: usize,
    /// Address, stage and number.
    pairing: Option<(&'a str, &'a str, &'a str)>,
    said: &'a str,
}

fn read(b: &mut [u8]) -> State<'_> {
    b[0] = b'l';
    let n = neo_rt::hardware(KEYBOARD, HW_BLUETOOTH, b).unwrap_or(0).min(b.len());
    let text = core::str::from_utf8(&b[..n]).unwrap_or("");
    let mut s = State { adapter: "absent", rest: "", looking: false, devs: [None; N], n: 0, pairing: None, said: "" };
    for l in text.lines() {
        let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
        let mut w = rest.splitn(8, ' ');
        let mut next = || w.next().unwrap_or("");
        match word {
            "adapter" => (s.adapter, s.rest) = (next(), next()),
            "look" => s.looking = true,
            "pairing" => s.pairing = Some((next(), next(), next())),
            "said" => s.said = next(),
            "dev" if s.n < N => {
                s.devs[s.n] = Some(Dev {
                    addr: next(),
                    le: next() == "le",
                    kind: next(),
                    signal: next().parse().unwrap_or(0),
                    paired: next() == "paired",
                    on: next() == "on",
                    battery: next().parse().unwrap_or(255),
                    name: next(),
                });
                s.n += 1;
            }
            _ => {}
        }
    }
    s
}

fn ask(words: &str, addr: &str) -> bool {
    let mut b = [0u8; 64];
    let mut t = Txt::new();
    let _ = write!(t, "q{} {}", words, addr);
    let t = t.as_str().trim_end().as_bytes();
    let n = t.len().min(b.len());
    b[..n].copy_from_slice(&t[..n]);
    neo_rt::hardware(KEYBOARD, HW_BLUETOOTH, &mut b).unwrap_or(0) == 1
}

/// Is there an adapter, and is it on? For the Quick panel.
pub fn is_on() -> Option<bool> {
    let mut b = [0u8; 4096];
    match read(&mut b).adapter {
        "absent" => None,
        w => Some(w != "off"),
    }
}

/// The Quick panel's switch and the airplane mode.
pub fn switch(on: bool) {
    ask(if on { "on" } else { "off" }, "");
}

fn kind(d: &Dev) -> Txt {
    match d.kind {
        "keyboard" => tr("tastatura", "keyboard"),
        "mouse" => tr("miš", "mouse"),
        "both" => tr("tastatura i miš", "keyboard and mouse"),
        "pad" => tr("džojped", "game pad"),
        "sound" => tr("zvuk", "sound"),
        "phone" => tr("telefon", "phone"),
        "computer" => tr("računar", "computer"),
        _ => tr("uređaj", "device"),
    }
}

/// Whether Neo has something to do with it yet.
fn driven(d: &Dev) -> bool {
    !matches!(d.kind, "sound" | "phone" | "computer")
}

fn name(d: &Dev) -> Txt {
    if d.name.is_empty() {
        let mut t = tr("bez imena ", "no name ");
        t.push(d.addr);
        return t;
    }
    let mut t = Txt::new();
    t.push(d.name);
    t
}

fn state(d: &Dev) -> Txt {
    let mut t = match (d.paired, d.on) {
        (true, true) => tr("povezan", "connected"),
        (true, false) => tr("uparen, čeka", "paired, waits"),
        _ if !driven(d) => tr("još ne", "not yet"),
        _ => tr("u blizini", "near"),
    };
    if d.on && d.battery <= 100 {
        let _ = write!(t, ", {} %", d.battery);
    }
    t
}

fn adapter(s: &State) -> Txt {
    match s.adapter {
        "absent" => tr("Nema Bluetooth adaptera na USB-u.", "No Bluetooth adapter on USB."),
        "off" => tr("Bluetooth je isključen.", "Bluetooth is off."),
        "ready" if s.looking => tr(
            "Traži… Uključi uređaj i drži njegov taster za uparivanje.",
            "Looking… Switch the device on and hold its pairing button.",
        ),
        "ready" => tr("Bluetooth radi.", "Bluetooth is on."),
        "failed" => {
            tr("Adapter se ne javlja: izvuci ga i vrati.", "The adapter does not answer: take it out and put it back.")
        }
        "loading" => {
            let mut t = tr("Adapter dobija svoj program (firmware): ", "The adapter gets its own program (firmware): ");
            t.push(s.rest);
            t.push(" %");
            t
        }
        "needs" => {
            let mut t =
                tr("Adapteru treba njegov program (firmware): ", "The adapter needs its own program (firmware): ");
            t.push(s.rest);
            t
        }
        "refused" => {
            let mut t = tr("Adapter ne prima fajl ", "The adapter does not take the file ");
            t.push(s.rest);
            t
        }
        _ => tr("Adapter se pokreće…", "The adapter starts…"),
    }
}

fn said(w: &str) -> Txt {
    match w {
        "" => Txt::new(),
        "connected" => tr("Povezano. Ubuduće se javlja samo.", "Connected. From now on it comes back by itself."),
        "not-driven" => tr("Upareno, ali Neo još nema šta sa njim.", "Paired, but Neo has nothing to do with it yet."),
        "no-answer" => tr(
            "Uređaj se ne javlja: da li je u režimu za uparivanje?",
            "The device does not answer: is it in pairing mode?",
        ),
        "refused" => tr("Uređaj je odbio: pogrešan broj?", "The device refused: a wrong number?"),
        "refused-by-you" => tr("Odbijeno, ništa nije upareno.", "Refused, nothing was paired."),
        "pair-again" => tr("Uređaj je zaboravio Neo: upari ga ponovo.", "The device has forgotten Neo: pair it again."),
        "keys" => tr(
            "Ključevi se ne slažu: zaboravi uređaj, pa ga upari opet.",
            "The keys do not match: forget the device, then pair it again.",
        ),
        "dropped" => tr("Veza se prekinula.", "The connection was lost."),
        "busy" => tr("Uparivanje je već u toku.", "A pairing is under way already."),
        "full" => tr("Spisak uparenih je pun: zaboravi jedan.", "The list of paired devices is full: forget one."),
        "weak" => tr(
            "Uređaj nudi preslabu zaštitu, pa ga Neo odbija.",
            "The device offers too weak a protection, so Neo refuses it.",
        ),
        "unplugged" => tr("Uređaj je sam poništio uparivanje.", "The device undid the pairing itself."),
        "silent" => tr("Adapter ćuti.", "The adapter is silent."),
        "not-found" => tr("Nije više u blizini: traži ponovo.", "It is not near any more: search again."),
        w => {
            let mut t = Txt::new();
            t.push(w);
            t
        }
    }
}

/// What the person does now, for a stage of pairing.
fn stage(s: &State) -> Option<Txt> {
    let (addr, stage, number) = s.pairing?;
    let who = s.devs[..s.n].iter().flatten().find(|d| d.addr == addr).map_or(Txt::new(), name);
    let mut t = match stage {
        "type" => tr("Na uređaju otkucaj broj i Enter: ", "Type the number on the device, then Enter: "),
        "same" => {
            tr("Piše li na uređaju isti broj? Y da, N ne: ", "Does the device show the same number? Y yes, N no: ")
        }
        "pairing" => tr("Uparuje se: ", "Pairing: "),
        "reading" => tr("Čita se šta uređaj ume: ", "Reading what the device can do: "),
        _ => tr("Povezuje se: ", "Connecting: "),
    };
    t.push(if number.is_empty() { who.as_str() } else { number });
    Some(t)
}

/// Copies the firmware the adapter asks for from a stick (or `from`).
fn firmware(shell: &Shell, from: &str) -> Txt {
    let mut b = [0u8; 4096];
    let s = read(&mut b);
    if !matches!(s.adapter, "needs" | "refused") {
        return tr("Adapter ne traži nikakav fajl.", "The adapter asks for no file.");
    }
    let mut to = Txt::new();
    let _ = write!(to, "{}{}", FOLDER, s.rest);
    let places = ["USB0:", "USB1:", "USB0:firmware/", "USB1:firmware/", "USB0:Neo/firmware/", "USB1:Neo/firmware/"];
    let mut head = [0u8; 16];
    let found =
        core::iter::once(from).filter(|f| !f.is_empty()).map(|f| (f, "")).chain(places.map(|p| (p, s.rest))).find_map(
            |(folder, file)| {
                let mut t = Txt::new();
                let _ = write!(t, "{}{}", folder, file);
                shell.read_all(t.as_str(), &mut head).filter(|&n| n > 0).map(|_| t)
            },
        );
    let Some(found) = found else {
        let mut t = tr("Nema ga na stiku. Potreban fajl: ", "It is not on a stick. The file it needs: ");
        t.push(s.rest);
        return t;
    };
    if !shell.copy_files(found.as_str(), to.as_str()) {
        return tr("Nije upisano na DH0:.", "It was not written to DH0:.");
    }
    ask("firmware", "");
    tr("Fajl je na DH0:devs/firmware/, adapter ga dobija.", "The file is in DH0:devs/firmware/, the adapter gets it.")
}

fn list(s: &State) {
    println!("{}", adapter(s));
    for (k, d) in s.devs[..s.n].iter().flatten().enumerate() {
        println!(
            "{:>3}  {:<24} {:<18} {:<20} {} {} {} dBm",
            k + 1,
            name(d).as_str(),
            kind(d).as_str(),
            state(d).as_str(),
            d.addr,
            if d.le { "LE " } else { "BR " },
            d.signal
        );
    }
    if let Some(t) = stage(s) {
        println!("{}", t);
    }
    if !s.said.is_empty() {
        println!("{}", said(s.said));
    }
}

/// Follows a pairing or a connection until it ends, line by line.
fn follow(seconds: u32) {
    let mut last = Txt::new();
    for _ in 0..seconds * 5 {
        neo_rt::sleep(20);
        let mut b = [0u8; 4096];
        let s = read(&mut b);
        if let Some(t) = stage(&s) {
            if t.as_str() != last.as_str() {
                println!("{}", t);
                last = t;
            }
            if s.pairing.is_some_and(|p| p.1 == "same") {
                println!("BLUETOOTH YES | BLUETOOTH NO");
                return;
            }
        } else if !s.said.is_empty() {
            println!("{}", said(s.said));
            return;
        }
    }
}

pub fn command(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let (op, what) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    let is = |words: &[&str]| words.iter().any(|w| op.eq_ignore_ascii_case(w));
    if op.is_empty() || is(&["window", "prozor"]) {
        return window(shell);
    }
    let mut b = [0u8; 4096];
    // Just switched on: the adapter needs a second or two.
    for _ in 0..25 {
        if read(&mut b).adapter != "starting" {
            break;
        }
        neo_rt::sleep(20);
    }
    let s = read(&mut b);
    if is(&["list", "spisak"]) || s.adapter == "absent" {
        return list(&s);
    }
    if is(&["firmware"]) {
        return println!("{}", firmware(shell, what));
    }
    if is(&["on", "da", "ukljuci"]) || is(&["off", "ne", "iskljuci"]) {
        let on = is(&["on", "da", "ukljuci"]);
        switch(on);
        println!(
            "{}",
            if on {
                tr("Bluetooth: uključen.", "Bluetooth: on.")
            } else {
                tr("Bluetooth: isključen.", "Bluetooth: off.")
            }
        );
        return;
    }
    if is(&["yes", "isti"]) || is(&["no", "drugi"]) {
        ask(if is(&["yes", "isti"]) { "yes" } else { "no" }, "");
        return follow(30);
    }
    if is(&["scan", "trazi"]) {
        ask("scan", "");
        println!("{}", tr("Traži osam sekundi…", "Looking for eight seconds…"));
        neo_rt::sleep(800);
        let mut b = [0u8; 4096];
        return list(&read(&mut b));
    }
    let word = if is(&["pair", "upari"]) {
        "pair"
    } else if is(&["connect", "povezi"]) {
        "connect"
    } else if is(&["disconnect", "prekini"]) {
        "disconnect"
    } else if is(&["forget", "zaboravi"]) {
        "forget"
    } else {
        println!("BLUETOOTH [LIST | SCAN | PAIR <n> | YES | NO | CONNECT <n> | DISCONNECT <n> | FORGET <n> | ON | OFF | FIRMWARE [<file>]]  (PLAVIZUB)");
        return;
    };
    // The number in the list, the address, or the start of the name.
    let d = match what.parse::<usize>() {
        Ok(n) => s.devs[..s.n].get(n.wrapping_sub(1)).copied().flatten(),
        _ if what.is_empty() => None,
        _ => s.devs[..s.n].iter().flatten().copied().find(|d| {
            d.addr.eq_ignore_ascii_case(what)
                || d.name.as_bytes().get(..what.len()).is_some_and(|n| n.eq_ignore_ascii_case(what.as_bytes()))
        }),
    };
    let Some(d) = d else {
        println!("{}", tr("Koji? Broj iz spiska:", "Which one? The number in the list:"));
        return list(&s);
    };
    ask(word, d.addr);
    match word {
        "pair" | "connect" => follow(60),
        "forget" => println!("{} {}", tr("Zaboravljen:", "Forgotten:"), name(&d)),
        _ => println!("{} {}", tr("Prekinuto:", "Disconnected:"), name(&d)),
    }
}

// -------------------------------------------------------------------- window

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xE4EAF2;
const PANEL: u32 = 0xFBFCFE;
const INK: u32 = 0x1C2430;
const MUTED: u32 = 0x667080;
const ACCENT: u32 = 0x1F5FBF;
const PICK: u32 = 0xCFE0F6;
const LINE: u32 = 0xB8C4D4;
const TY: i32 = 42;
const RH: i32 = 22;
const ROWS: usize = 10;
/// The box with the number.
const PY: i32 = 270;
const BY: i32 = 344;

static MENU: [Row; 8] = [
    row("Upari ili poveži", "Pair or connect", ("Enter", "Enter"), b"\r"),
    row("Prekini vezu", "Disconnect", ("D", "D"), b"d"),
    row("Zaboravi uređaj", "Forget the device", ("F", "F"), b"f").under(),
    row("Traži uređaje", "Look for devices", ("S", "S"), b"s"),
    row("Uključi ili isključi Bluetooth", "Bluetooth on or off", ("O", "O"), b"o").under(),
    row("Fajl za adapter sa stika", "The adapter's file from a stick", ("W", "W"), b"w").under(),
    row("Pomoć", "Help", ("F1", "F1"), b"\x1bOP"),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

const BUTTONS: [((&str, &str), u8, i32); 6] = [
    (("S Traži", "S Search"), b's', 84),
    (("Enter Poveži", "Enter Connect"), b'\r', 120),
    (("D Prekini", "D Disconnect"), b'd', 112),
    (("F Zaboravi", "F Forget"), b'f', 96),
    (("O Uključi", "O On or off"), b'o', 104),
    (("W Fajl", "W File"), b'w', 72),
];

/// Which of the six buttons do something now.
fn possible(s: &State, sel: usize) -> [bool; 6] {
    let d = s.devs.get(sel).copied().flatten();
    let ready = s.adapter == "ready";
    [
        ready,
        ready && s.pairing.is_none() && d.is_some_and(|d| !d.on),
        d.is_some_and(|d| d.on),
        d.is_some_and(|d| d.paired),
        s.adapter != "absent",
        matches!(s.adapter, "needs" | "refused"),
    ]
}

fn cut(s: &str, n: usize) -> &str {
    s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i])
}

/// Four bars, as many filled as the signal is strong.
fn bars(c: &Canvas, x: i32, y: i32, dbm: i32) {
    let full = match dbm {
        0 => 0,
        -55..=20 => 4,
        -67..=-56 => 3,
        -78..=-68 => 2,
        _ => 1,
    };
    for k in 0..4 {
        let h = 4 + k * 3;
        c.rect(x + k * 5, y + 13 - h, 3, h, if k < full { ACCENT } else { LINE });
    }
}

fn draw(c: &Canvas, s: &State, sel: usize, top: usize, told: &Txt) {
    c.rect(0, 0, W, H, BACK);
    c.text(10, 14, cut(adapter(s).as_str(), 77), 1, if s.adapter == "ready" { ACCENT } else { INK });
    c.rect(8, TY - 4, W - 16, ROWS as i32 * RH + 8, PANEL);
    c.frame(8, TY - 4, W - 16, ROWS as i32 * RH + 8, LINE);
    if s.n == 0 {
        let t = match s.adapter {
            "absent" => tr(
                "Ubaci USB Bluetooth adapter. Većina ploča sa Wi-Fi-jem ga već ima.",
                "Put a USB Bluetooth adapter in. Most boards with Wi-Fi have one already.",
            ),
            "needs" | "refused" => tr(
                "Stavi taj fajl na USB stik, pa pritisni W. Gde se nalazi: F1.",
                "Put that file on a USB stick, then press W. Where to find it: F1.",
            ),
            _ => tr("Pritisni S da vidiš šta je u blizini.", "Press S to see what is near."),
        };
        c.text(24, TY + 16, t.as_str(), 1, MUTED);
    }
    for (k, d) in s.devs[..s.n].iter().flatten().enumerate().skip(top).take(ROWS) {
        let y = TY + (k - top) as i32 * RH;
        if k == sel {
            c.rect(10, y, W - 20, RH, PICK);
        }
        let ink = if driven(d) { INK } else { MUTED };
        bars(c, 18, y + 4, d.signal);
        c.text(48, y + 3, cut(name(d).as_str(), 30), 1, ink);
        c.text(306, y + 3, cut(kind(d).as_str(), 18), 1, ink);
        c.text(462, y + 3, cut(state(d).as_str(), 20), 1, if d.on { ACCENT } else { ink });
    }
    c.rect(8, PY, W - 16, 66, PANEL);
    c.frame(8, PY, W - 16, 66, if s.pairing.is_some() { ACCENT } else { LINE });
    if let Some((_, _, number)) = s.pairing {
        let t = stage(s).unwrap_or(Txt::new());
        let words = t.as_str().strip_suffix(number).unwrap_or(t.as_str());
        c.text(20, PY + 8, cut(words, 74), 1, INK);
        c.text(20, PY + 28, number, 2, ACCENT);
    } else {
        let t = if !told.as_str().is_empty() {
            *told
        } else if !s.said.is_empty() {
            said(s.said)
        } else {
            tr(
                "Izaberi uređaj i pritisni Enter. Na tastaturi otkucaj broj koji Neo pokaže.",
                "Choose a device and press Enter. A keyboard: type the number shown on it.",
            )
        };
        c.text(20, PY + 24, cut(t.as_str(), 75), 1, INK);
    }
    let mut x = 8;
    for ((words, _, w), can) in BUTTONS.iter().zip(possible(s, sel)) {
        c.rect(x, BY, *w, 24, PANEL);
        c.frame(x, BY, *w, 24, if can { ACCENT } else { LINE });
        c.text(x + 8, BY + 4, tr(words.0, words.1).as_str(), 1, if can { INK } else { LINE });
        x += w + 7;
    }
    c.text(
        8,
        H - 22,
        tr(
            "Strelice biraju, Enter povezuje, F1 pomoć, Esc zatvara.",
            "Arrows choose, Enter connects, F1 help, Esc closes.",
        )
        .as_str(),
        1,
        MUTED,
    );
}

fn window(shell: &Shell) {
    crate::drawer::close_window();
    let mut b = [0u8; 4096];
    let Ok(win) = Window::open("Bluetooth", W, H) else {
        // Without the desk: the same in words.
        return list(&read(&mut b));
    };
    {
        let s = read(&mut b);
        if matches!(s.adapter, "ready" | "starting") && s.n == 0 {
            ask("scan", "");
        }
    }
    let mut ctx = Ctx::with_help("bluetooth", (W, H));
    let (mut sel, mut top, mut esc, mut redraw) = (0usize, 0usize, 0u8, true);
    let mut told = Txt::new();
    let mut sum = 0u64;
    'run: loop {
        let mut b = [0u8; 4096];
        let s = read(&mut b);
        // Draw again only when something changed.
        let mut now = 0xCBF2_9CE4_8422_2325u64;
        for x in s.devs[..s.n].iter().flatten() {
            for c in x.addr.bytes().chain(x.name.bytes()).chain([
                x.on as u8,
                x.battery,
                (x.signal / 8) as u8,
                x.paired as u8,
            ]) {
                now = (now ^ c as u64).wrapping_mul(0x100_0000_01B3);
            }
        }
        let (a, g, n) = s.pairing.unwrap_or(("", "", ""));
        for c in [s.adapter, s.rest, s.said, a, g, n].iter().flat_map(|t| t.bytes()).chain([s.looking as u8]) {
            now = (now ^ c as u64).wrapping_mul(0x100_0000_01B3);
        }
        if now != sum {
            (sum, redraw) = (now, true);
        }
        sel = sel.min(s.n.saturating_sub(1));
        // Until the next look at the state: a quarter of a second.
        for _ in 0..8 {
            let mut acted = false;
            while let Some(ev) = ctx.next_key(&win) {
                redraw = true;
                let can = possible(&s, sel);
                let on = (can[1] as u32)
                    | (can[2] as u32) << 1
                    | (can[3] as u32) << 2
                    | (can[0] as u32) << 3
                    | (can[4] as u32) << 4
                    | (can[5] as u32) << 5
                    | 0b1100_0000;
                if ctx.table(&ev, (W, H), |_, y| {
                    let r = (y - TY).div_euclid(RH);
                    if (0..ROWS as i32).contains(&r) && top + (r as usize) < s.n {
                        sel = top + r as usize;
                    }
                    (&MENU, on)
                }) {
                    continue;
                }
                let mut key = None;
                match ev {
                    Event::Quit => break 'run,
                    Event::Key(0x1B) if esc == 0 => esc = 1,
                    Event::Key(b'[') if esc == 1 => esc = 2,
                    Event::Key(k) if esc == 2 => {
                        esc = 0;
                        match k {
                            b'A' => sel = sel.saturating_sub(1),
                            b'B' => sel = (sel + 1).min(s.n.saturating_sub(1)),
                            _ => {}
                        }
                    }
                    Event::Key(k) => (esc, key) = (0, Some(k)),
                    Event::Wheel(n) | Event::WheelLines(n) => {
                        sel = if n > 0 { sel.saturating_sub(1) } else { (sel + 1).min(s.n.saturating_sub(1)) }
                    }
                    Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                        let r = (y - TY).div_euclid(RH);
                        if (0..ROWS as i32).contains(&r) && top + (r as usize) < s.n {
                            // A second click on the same line connects.
                            if sel == top + r as usize {
                                key = Some(b'\r');
                            }
                            sel = top + r as usize;
                        } else if (BY..BY + 24).contains(&y) {
                            let mut at = 8;
                            for (_, k, w) in BUTTONS {
                                if (at..at + w).contains(&x) {
                                    key = Some(k);
                                }
                                at += w + 7;
                            }
                        }
                    }
                    _ => {}
                }
                let Some(key) = key.map(|k| k.to_ascii_lowercase()) else { continue };
                told = Txt::new();
                acted = true;
                let can = possible(&s, sel);
                let d = s.devs.get(sel).copied().flatten();
                match (key, d) {
                    (b's', _) if can[0] => {
                        ask(if s.looking { "stop" } else { "scan" }, "");
                    }
                    (b'\r' | b'\n', Some(d)) if can[1] => {
                        ask(if d.paired { "connect" } else { "pair" }, d.addr);
                    }
                    (b'd', Some(d)) if can[2] => {
                        ask("disconnect", d.addr);
                    }
                    (b'f', Some(d)) if can[3] => {
                        ask("forget", d.addr);
                    }
                    (b'o', _) if can[4] => switch(s.adapter == "off"),
                    (b'w', _) if can[5] => told = firmware(shell, ""),
                    (b'y' | b'n', _) if s.pairing.is_some() => {
                        ask(if key == b'y' { "yes" } else { "no" }, "");
                    }
                    _ => {}
                }
            }
            redraw |= ctx.settle();
            if core::mem::take(&mut esc) == 1 {
                break 'run;
            }
            top = top.min(sel).max((sel + 1).saturating_sub(ROWS));
            if core::mem::take(&mut redraw) {
                draw(&win.canvas, &s, sel, top, &told);
                ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: LINE });
                let _ = win.drawn();
            }
            if acted {
                neo_rt::sleep(10);
                break;
            }
            neo_rt::sleep(3);
        }
    }
    let _ = win.close();
}

/// The lesson (LEARN BLUETOOTH), beside the window.
pub(crate) const LESSON: [(&str, &str); 4] = [
    (
        "1. Na mišu ili tastaturi drži taster za uparivanje dok lampica ne počne brzo da treperi.",
        "1. On the mouse or keyboard hold the pairing button until its light blinks fast.",
    ),
    (
        "2. U prozoru Bluetooth pritisni S. Uređaj se pojavi sa imenom i crticama koje kažu koliko je blizu.",
        "2. In the Bluetooth window press S. The device appears with its name and bars that say how near it is.",
    ),
    (
        "3. Izaberi ga i pritisni Enter. Miš je gotov odmah; na tastaturi otkucaj broj sa ekrana, pa Enter na njoj.",
        "3. Choose it and press Enter. A mouse is ready at once; on a keyboard type the number shown, then its Enter.",
    ),
    (
        "4/4: Ugasi uređaj i upali ga: javi se sam, bez broja. F ga zaboravi kad ga daješ nekom drugom.",
        "4/4: Switch the device off and on: it comes back by itself, without a number. F forgets it before you give it away.",
    ),
];
