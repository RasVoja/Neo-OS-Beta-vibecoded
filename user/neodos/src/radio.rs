//! `RADIO` (step 1346): internet radio in Hi Fi Sound Box, Serbian
//! stations first.
//!
//! - `RADIO`: the Sound Box on its radio page: your own stations, then the
//!   ones found last (the first time: Serbian ones).
//! - `RADIO LIST [<country>]`: asks radio-browser.info for a country's
//!   most heard stations (two letters or `srb`; SR `SPISAK`), `RADIO FIND
//!   <words>` (SR `NADJI`) by name, `RADIO GENRE <word>` (SR `ZANR`).
//!   What is found is kept in `DH0:radio/found.m3u`.
//! - `RADIO PLAY <words|number|http://…>` (SR `PUSTI`).
//! - `RADIO ADD <http://…> <name>` (SR `DODAJ`): into
//!   `DH0:radio/mine.m3u`, a plain playlist you may edit.
//!
//! Neo plays MP3 stations over plain `http://` so far; AAC and `https://`
//! ones are not asked for and are refused with a reason. Nothing is
//! recorded: that waits for a way to know which station allows it.
//!
//! The network part is `neo-net.library` and `hardware` call 55.
//! Inspired by: SHOUTcast in Winamp (Nullsoft, Windows, 1998), Ditty's
//! internet radio (Sente, Haiku, 2026), radio-browser.info (2015).

use crate::{tr, Shell, Txt, KEYBOARD};
use core::fmt::Write;
use neo_net::http::{self, Bad, Icy};
use neo_net::stations;
use neo_rt::println;

/// The place the Sound Box shows as its folder.
pub const PLACE: &str = "RADIO:";
const MINE: &str = "DH0:radio/mine.m3u";
const FOUND: &str = "DH0:radio/found.m3u";
/// The free directory of stations; asked only when you ask.
const DIRECTORY: &str = "all.api.radio-browser.info";
/// The longest station address kept.
pub const URL: usize = 160;
pub const NAME: usize = 40;
/// The longest address asked for (a question, or where a station sends).
const REACH: usize = 300;

/// The call's buffer: a byte of state and what came.
static mut IN: [u8; 8193] = [0; 8193];
/// The sound that waits to be decoded: four seconds of 128 kbit/s.
static mut WAITS: [u8; 65536] = [0; 65536];
/// A list on its way in or out.
static mut LIST: [u8; 16384] = [0; 16384];
/// The list being written (never at the same time as `LIST` is read into).
static mut OUT: [u8; 12288] = [0; 12288];

fn call(b: &mut [u8]) -> usize {
    neo_rt::hardware(KEYBOARD, neo_rt::HW_TCP, b).unwrap_or(0).min(b.len())
}

fn close() {
    call(&mut [b'C', 0, 0, 0, 0, 0, 0, 0]);
}

/// "ok", or why not.
fn said(b: &[u8]) -> Result<(), Txt> {
    let t = core::str::from_utf8(b).unwrap_or("");
    if t == "ok" {
        return Ok(());
    }
    let mut why = Txt::new();
    let t = t.strip_prefix("error ").unwrap_or(t);
    why.push(if t.is_empty() { "no answer" } else { t });
    Err(why)
}

/// Reads what came into `IN`; None at the end or without a connection.
fn more() -> Option<&'static mut [u8]> {
    // Safe: one command at a time; the buffer is read before the next call.
    let b = unsafe { &mut *core::ptr::addr_of_mut!(IN) };
    b[0] = b'R';
    let n = call(b);
    if n <= 1 && b[0] != 1 {
        return None;
    }
    Some(&mut b[1..n.max(1)])
}

/// An answer: its headers are read, `rest` of the body is in the caller's
/// buffer.
struct Answer {
    metaint: usize,
    rest: usize,
    name: Txt,
}

/// GETs `address`, going on to where it is sent (and into a playlist), up
/// to five times. The start of the body goes to the front of `body`.
fn get(address: &str, icy: bool, body: &mut [u8]) -> Result<Answer, Txt> {
    let mut at = [0u8; REACH];
    if address.len() > REACH {
        return Err(tr("adresa je predugačka", "the address is too long"));
    }
    let mut n = address.len();
    at[..n].copy_from_slice(&address.as_bytes()[..n]);
    for _ in 0..5 {
        let here = core::str::from_utf8(&at[..n]).unwrap_or("");
        let u = http::url(here).map_err(|e| match e {
            Bad::Secure => tr(
                "ova stanica traži https, a Neo ga još nema",
                "this station needs https, which Neo does not have yet",
            ),
            Bad::NotAnAddress => tr("to nije http:// adresa", "that is not an http:// address"),
        })?;
        let mut b = [0u8; 700];
        let mut open = Txt::new();
        let _ = write!(open, "O{} {}", u.host, u.port);
        let k = open.as_str().len();
        if k + 1 > b.len() || u.host.len() > 200 {
            return Err(tr("adresa je predugačka", "the address is too long"));
        }
        b[..k].copy_from_slice(open.as_str().as_bytes());
        let k = call(&mut b);
        said(&b[..k])?;
        b[0] = b'S';
        let len =
            http::request(&u, icy, &mut b[3..]).ok_or_else(|| tr("adresa je predugačka", "the address is too long"))?;
        b[1..3].copy_from_slice(&(len as u16).to_le_bytes());
        let k = call(&mut b);
        said(&b[..k])?;
        // The headers, ten seconds at most.
        let until = crate::gramwin::now_ms() + 10_000;
        let mut have = 0;
        let head = loop {
            if let Some(h) = http::head(&body[..have]) {
                break h;
            }
            let Some(new) = more().filter(|_| have < 8192 && crate::gramwin::now_ms() < until) else {
                close();
                return Err(tr("stanica ne odgovara kako treba", "the station gives no proper answer"));
            };
            let take = new.len().min(body.len() - have);
            body[have..have + take].copy_from_slice(&new[..take]);
            have += take;
        };
        let kind = |w: &str| head.kind.get(..w.len()).is_some_and(|k| k.eq_ignore_ascii_case(w));
        let list = kind("audio/x-mpegurl") || kind("audio/mpegurl") || kind("audio/x-scpls");
        let next = if (300..400).contains(&head.status) {
            head.location
        } else if head.status != 200 {
            close();
            let mut t = tr("stanica odgovara", "the station answers");
            let _ = write!(t, " {}", head.status);
            return Err(t);
        } else if list {
            // A small playlist: the rest of it is a moment away.
            let from = head.body;
            while let Some(new) = more().filter(|_| crate::gramwin::now_ms() < until && have < 8192) {
                let take = new.len().min(body.len() - have);
                body[have..have + take].copy_from_slice(&new[..take]);
                have += take;
            }
            http::playlist(core::str::from_utf8(&body[from..have]).unwrap_or("")).unwrap_or("")
        } else if icy && !(kind("audio/mpeg") || kind("audio/mp3") || head.kind.is_empty()) {
            close();
            return Err(tr(
                "stanica ne šalje MP3 (AAC dolazi kasnije)",
                "the station does not send MP3 (AAC comes later)",
            ));
        } else {
            let mut name = Txt::new();
            name.push(cut(head.name, NAME));
            let (metaint, from) = (head.metaint, head.body);
            body.copy_within(from..have, 0);
            return Ok(Answer { metaint, rest: have - from, name });
        };
        // `next` lies in `body`; it becomes the address.
        n = next.len();
        if n == 0 || n > REACH {
            close();
            return Err(tr("stanica šalje na nepoznatu adresu", "the station sends to an unknown address"));
        }
        at[..n].copy_from_slice(next.as_bytes());
        close();
    }
    Err(tr("stanica šalje u krug", "the station sends round in circles"))
}

/// The first `n` bytes at most, never half a letter.
fn cut(t: &str, n: usize) -> &str {
    let mut k = t.len().min(n);
    while !t.is_char_boundary(k) {
        k -= 1;
    }
    &t[..k]
}

// ------------------------------------------------------------- the stream

/// A station that plays: what waits is in `WAITS`.
pub struct Tuned {
    icy: Icy,
    have: usize,
    /// The station's own name for itself.
    pub name: Txt,
    /// The song's name.
    pub title: Txt,
    ended: bool,
}

impl Tuned {
    pub fn tune(address: &str) -> Result<Tuned, Txt> {
        // Safe: one command at a time; the buffer is the station's.
        let waits = unsafe { &mut *core::ptr::addr_of_mut!(WAITS) };
        let a = get(address, true, waits)?;
        let mut icy = Icy::new(a.metaint);
        let have = icy.sound(&mut waits[..a.rest]);
        Ok(Tuned { icy, have, name: a.name, title: Txt::new(), ended: false })
    }

    /// Takes what came. True when the song's name changed.
    pub fn fill(&mut self) -> bool {
        let waits = unsafe { &mut *core::ptr::addr_of_mut!(WAITS) };
        // A whole piece must fit, so nothing is lost.
        while !self.ended && waits.len() - self.have >= 8192 {
            let Some(b) = more() else {
                self.ended = true;
                break;
            };
            if b.is_empty() {
                break;
            }
            let n = self.icy.sound(b);
            waits[self.have..self.have + n].copy_from_slice(&b[..n]);
            self.have += n;
        }
        if let Some(t) = self.icy.title() {
            self.title = Txt::new();
            self.title.push(cut(t, 100));
            return true;
        }
        false
    }

    pub fn waiting(&self) -> &'static [u8] {
        unsafe { &(&*core::ptr::addr_of!(WAITS))[..self.have] }
    }

    pub fn used(&mut self, n: usize) {
        let waits = unsafe { &mut *core::ptr::addr_of_mut!(WAITS) };
        let n = n.min(self.have);
        waits.copy_within(n..self.have, 0);
        self.have -= n;
    }

    pub fn ended(&self) -> bool {
        self.ended
    }
}

impl Drop for Tuned {
    fn drop(&mut self) {
        close();
    }
}

// --------------------------------------------------------------- the lists

fn read_list(shell: &Shell, file: &str) -> &'static str {
    let b = unsafe { &mut *core::ptr::addr_of_mut!(LIST) };
    let n = shell.open(file).map_or(0, |f| {
        let n = neo_rt::read(f, b, 0).unwrap_or(0);
        let _ = neo_rt::close(f);
        n
    });
    core::str::from_utf8(&b[..n.min(b.len())]).unwrap_or("")
}

/// Calls `f` with the name and address of each station of a playlist.
fn each(text: &str, mut f: impl FnMut(&str, &str)) {
    let mut name = "";
    for l in text.lines().map(str::trim) {
        if let Some(i) = l.strip_prefix("#EXTINF:") {
            name = i.split_once(',').map_or("", |x| x.1).trim();
        } else if !l.is_empty() && !l.starts_with('#') {
            if l.len() <= URL {
                f(if name.is_empty() { l } else { name }, l);
            }
            name = "";
        }
    }
}

/// Your own stations, then the found ones.
pub fn stations(shell: &Shell, mut f: impl FnMut(&str, &str)) {
    each(read_list(shell, MINE), &mut f);
    each(read_list(shell, FOUND), &mut f);
}

fn put(out: &mut [u8], n: &mut usize, parts: &[&str]) -> bool {
    let len: usize = parts.iter().map(|p| p.len()).sum();
    if *n + len > out.len() {
        return false;
    }
    for p in parts {
        out[*n..*n + p.len()].copy_from_slice(p.as_bytes());
        *n += p.len();
    }
    true
}

/// Asks the directory with `question` and keeps what it found; how many.
fn ask(shell: &Shell, question: &str) -> Result<usize, Txt> {
    let mut address = Txt::new();
    let server = crate::var_text("radioserver").map(str::trim).filter(|s| !s.is_empty()).unwrap_or(DIRECTORY);
    let _ = write!(
        address,
        "http://{}/csv/stations/search?codec=MP3&is_https=false&hidebroken=true&order=clickcount&reverse=true&limit=30&{}",
        server, question
    );
    // Nothing plays while the list is asked for, so the sound's buffer is
    // free for the first piece; `list` puts one line together.
    let (first, list, out) = unsafe {
        (&mut *core::ptr::addr_of_mut!(WAITS), &mut *core::ptr::addr_of_mut!(LIST), &mut *core::ptr::addr_of_mut!(OUT))
    };
    let rest = get(address.as_str(), false, first)?.rest;
    let (mut n, mut have, mut count) = (0, 0, 0);
    put(out, &mut n, &["#EXTM3U\n"]);
    let (mut columns, mut skip) = (None, false);
    let until = crate::gramwin::now_ms() + 20_000;
    let mut next: Option<&[u8]> = Some(&first[..rest]);
    while let Some(mut b) = next {
        while !b.is_empty() {
            let end = b.iter().position(|&c| c == b'\n');
            let piece = &b[..end.unwrap_or(b.len())];
            if have + piece.len() > list.len() {
                // Far longer than any station: left out.
                skip = true;
            } else {
                list[have..have + piece.len()].copy_from_slice(piece);
                have += piece.len();
            }
            let Some(end) = end else { break };
            b = &b[end + 1..];
            let line = core::str::from_utf8(&list[..core::mem::take(&mut have)]).unwrap_or("");
            if core::mem::take(&mut skip) {
                continue;
            }
            let Some(c) = columns.as_ref() else {
                columns = stations::columns(line);
                if columns.is_none() {
                    close();
                    return Err(tr(
                        "spisak stanica nije stigao kako treba",
                        "the station list did not come as expected",
                    ));
                }
                continue;
            };
            let Some(s) = stations::station(c, line) else { continue };
            if http::url(s.url).is_ok() && s.url.len() <= URL {
                let name = cut(s.name, NAME);
                if put(out, &mut n, &["#EXTINF:-1,", name, "\n", s.url, "\n"]) {
                    count += 1;
                }
            }
        }
        next = more().map(|b| &*b).filter(|_| crate::gramwin::now_ms() < until);
    }
    close();
    if count > 0 && !shell.put_quiet(FOUND, &out[..n]) {
        return Err(tr("DH0: se ne može pisati", "DH0: cannot be written"));
    }
    Ok(count)
}

/// Words for an address: letters and digits stay, the rest as `%xx`.
fn quoted(key: &str, words: &str) -> Txt {
    let mut t = Txt::new();
    let _ = write!(t, "{}=", key);
    for b in words.trim().trim_matches('"').bytes().take(24) {
        if b.is_ascii_alphanumeric() {
            let _ = write!(t, "{}", b as char);
        } else {
            let _ = write!(t, "%{:02X}", b);
        }
    }
    t
}

/// The two letters of a country: `srb`, `srbija` and nothing are Serbia.
fn country(word: &str) -> Txt {
    const KNOWN: [(&str, &str); 24] = [
        ("", "RS"),
        ("srb", "RS"),
        ("srbija", "RS"),
        ("serbia", "RS"),
        ("bih", "BA"),
        ("bosna", "BA"),
        ("bosnia", "BA"),
        ("cg", "ME"),
        ("mne", "ME"),
        ("crna gora", "ME"),
        ("montenegro", "ME"),
        ("hrv", "HR"),
        ("hrvatska", "HR"),
        ("croatia", "HR"),
        ("slo", "SI"),
        ("slovenija", "SI"),
        ("slovenia", "SI"),
        ("mkd", "MK"),
        ("makedonija", "MK"),
        ("macedonia", "MK"),
        ("uk", "GB"),
        ("usa", "US"),
        ("grcka", "GR"),
        ("italija", "IT"),
    ];
    let mut t = Txt::new();
    let known = KNOWN.iter().find(|k| k.0.eq_ignore_ascii_case(word)).map(|k| k.1);
    for c in known.unwrap_or(cut(word, 2)).chars() {
        t.push(c.to_ascii_uppercase().encode_utf8(&mut [0; 4]));
    }
    t
}

/// The first time: Serbian stations, before the Sound Box opens.
pub fn first_time(shell: &Shell) {
    let mut n = 0;
    stations(shell, |_, _| n += 1);
    if n == 0 {
        again(shell);
    }
}

/// The list of Serbian stations anew (R in the window).
pub fn again(shell: &Shell) {
    println!("{}", tr("Tražim srpske stanice…", "Looking for Serbian stations…"));
    found(ask(shell, "countrycode=RS"));
}

fn found(r: Result<usize, Txt>) -> bool {
    match r {
        Ok(0) => println!("{}", tr("Nijedna stanica koju Neo ume da pusti.", "No station that Neo can play.")),
        Ok(n) => {
            println!("{} {}", tr("Stanica:", "Stations:"), n);
            return true;
        }
        Err(why) => println!("RADIO: {}.", why.as_str()),
    }
    false
}

fn show(shell: &Shell) {
    let mut k = 0;
    stations(shell, |name, _| {
        k += 1;
        println!("  {:2} {}", k, name);
    });
    println!(
        "{}",
        tr(
            "RADIO PUSTI <broj ili reči>, RADIO otvara prozor.",
            "RADIO PLAY <number or words>, RADIO opens the window."
        )
    );
}

/// The number (from 0) of the station meant by `words`.
fn meant(shell: &Shell, words: &str) -> Option<usize> {
    let number = words.parse::<usize>().ok();
    let low = |t: &str, w: &str| t.as_bytes().windows(w.len().max(1)).any(|x| x.eq_ignore_ascii_case(w.as_bytes()));
    let (mut k, mut at) = (0, None);
    stations(shell, |name, _| {
        k += 1;
        if at.is_none() && (number == Some(k) || number.is_none() && low(name, words)) {
            at = Some(k - 1);
        }
    });
    at
}

pub fn command(shell: &mut Shell, arg: &str) {
    let (first, rest) = arg.trim().split_once(' ').map_or((arg.trim(), ""), |(a, b)| (a, b.trim()));
    let is = |words: &[&str]| words.iter().any(|w| first.eq_ignore_ascii_case(w));
    if first.is_empty() || is(&["open", "otvori"]) {
        return crate::gramwin::gramophone(shell, PLACE);
    }
    let question = if is(&["list", "spisak"]) {
        Some(quoted("countrycode", country(rest).as_str()))
    } else if is(&["find", "nadji", "nađi"]) && !rest.is_empty() {
        Some(quoted("name", rest))
    } else if is(&["genre", "zanr", "žanr"]) && !rest.is_empty() {
        Some(quoted("tag", rest))
    } else {
        None
    };
    if let Some(q) = question {
        if found(ask(shell, q.as_str())) {
            show(shell);
        }
        return;
    }
    if is(&["stations", "stanice"]) {
        return show(shell);
    }
    let words = rest.trim_matches('"');
    if is(&["play", "pusti"]) && !words.is_empty() {
        if http::url(words) != Err(Bad::NotAnAddress) {
            return crate::gramwin::play(shell, PLACE, Some(words), 0);
        }
        first_time(shell);
        return match meant(shell, words) {
            Some(k) => crate::gramwin::play(shell, PLACE, None, k),
            None => println!("{} {}. RADIO FIND {}", tr("Nema stanice:", "No station:"), words, words),
        };
    }
    if is(&["add", "dodaj"]) {
        let (address, name) = rest.split_once(' ').unwrap_or((rest, rest));
        let name = cut(name.trim().trim_matches('"'), NAME);
        if http::url(address).is_err() || address.len() > URL {
            return println!("RADIO ADD http://… <{}>", tr("ime", "name"));
        }
        let old = read_list(shell, MINE);
        let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
        let mut n = 0;
        let fits = put(out, &mut n, &[if old.is_empty() { "#EXTM3U\n" } else { old }])
            && put(out, &mut n, &["#EXTINF:-1,", name, "\n", address, "\n"]);
        if fits && shell.put_quiet(MINE, &out[..n]) {
            println!("{} {} ({})", tr("Dodato:", "Added:"), name, MINE);
        } else {
            println!("{}", tr("DH0: se ne može pisati.", "DH0: cannot be written."));
        }
        return;
    }
    println!("RADIO, RADIO LIST [srb|bih|hr|…], FIND <{0}>, GENRE <{0}>, STATIONS, PLAY <{0}|1..|http://…>, ADD <http://…> <{1}>", tr("reč", "word"), tr("ime", "name"));
    println!(
        "{}",
        tr(
            "MP3 stanice preko http:// (AAC i https dolaze kasnije); spisak daje radio-browser.info, samo kad ga tražiš.",
            "MP3 stations over http:// (AAC and https come later); radio-browser.info gives the list, only when you ask."
        )
    );
}
