//! Sound cards view and test (step 868): `SOUND CARDS` lists every sound
//! card the PC has, `SOUND TEST LEFT` and `SOUND TEST RIGHT` play the
//! chime on one side only, `SOUND WHY` answers "Why no sound?" in words.
//! Settings › Sound › *Cards* (PREFS) and the pull-down Neo › *Sound
//! cards* lead here.
//!
//! The list is made from what the kernel already knows: the PCI list
//! (HD Audio controllers, the graphics card's HDMI and DisplayPort sound,
//! older sound chips, FireWire), the USB list (USB Audio Class devices,
//! Bluetooth adapters) and the HD Audio driver's own words (which
//! controller plays, its codecs, its mode). Nothing is guessed: a card
//! Neo cannot play on yet says which step brings it.
//!
//! First part: stereo only (left and right). 5.1 and 7.1, the
//! microphone meter and the loopback test need the recording side of the
//! driver and come with the mixer service (Sonic Weapon, docs/MUSIC.md).
//!
//! Inspired by: AHI Prefs (Martin Blom, Amiga, 1996), speaker-test (ALSA,
//! Linux, 2000s), the Sound control panel (Microsoft, Windows 95, 1995).

use crate::{tr, var_value, KEYBOARD};
use neo_rt::println;

const BUF: usize = 8192;
static mut PCI: [u8; BUF] = [0; BUF];
static mut USB: [u8; BUF] = [0; BUF];
static mut SND: [u8; BUF] = [0; BUF];

/// The kernel's text for `which`, in `buf`.
fn ask(which: u64, buf: &'static mut [u8; BUF]) -> &'static str {
    let n = neo_rt::hardware(KEYBOARD, which, buf).unwrap_or(0).min(BUF);
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

struct Facts {
    pci: &'static str,
    usb: &'static str,
    snd: &'static str,
}

fn facts() -> Facts {
    // Safe: only the one thread of Neo DOS uses the buffers.
    unsafe {
        Facts {
            pci: ask(neo_rt::HW_PCI, &mut *core::ptr::addr_of_mut!(PCI)),
            usb: ask(neo_rt::HW_USB, &mut *core::ptr::addr_of_mut!(USB)),
            snd: ask(neo_rt::HW_SOUND, &mut *core::ptr::addr_of_mut!(SND)),
        }
    }
}

/// What a sound card is.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The board's HD Audio (analog jacks).
    Board,
    /// HD Audio on the graphics card: HDMI and DisplayPort.
    Hdmi,
    /// An older sound chip (PCI class 04/01, AC'97 and the like).
    Older,
    /// USB Audio Class.
    Usb,
}

impl Kind {
    fn name(self) -> crate::Txt {
        match self {
            Kind::Board => tr("Ugrađena (HD Audio, utičnice na ploči)", "Built-in (HD Audio, the board's jacks)"),
            Kind::Hdmi => tr("HDMI i DisplayPort (na grafičkoj karti)", "HDMI and DisplayPort (on the graphics card)"),
            Kind::Older => tr("Starija zvučna karta (AC'97 i slične)", "Older sound chip (AC'97 and the like)"),
            Kind::Usb => tr("USB zvuk (USB Audio Class)", "USB sound (USB Audio Class)"),
        }
    }
}

/// One PCI line: "bb:dd.f  vvvv:dddd  cccccc  name".
fn pci_fields(line: &str) -> Option<(&str, &str, &str)> {
    let mut w = line.split_whitespace();
    Some((w.next()?, w.next()?, w.next()?))
}

/// The HD Audio driver's word on controller `id`: in use, idle (with
/// its codec count) or not usable (why).
fn hda_state(snd: &str, id: &str) -> (u8, &'static str) {
    for l in snd.lines() {
        if l.starts_with("Sound: HD Audio controller ") && l.contains(id) {
            return (1, "");
        }
        if l.starts_with("Sound: also controller ") && l.contains(id) {
            return (2, "");
        }
        if l.starts_with("Sound: controller ") && l.contains(id) && l.contains("not usable: ") {
            let why = l.split_once("not usable: ").map_or("", |(_, w)| w.trim_end_matches('.'));
            // The kernel's reasons are fixed words; keep the most common.
            let why = if why.contains("codec") { "no codec" } else { "error" };
            return (3, why);
        }
    }
    (0, "")
}

/// Mode words of the card in use: "48 kHz, 16 bits".
fn mode(snd: &str) -> &str {
    snd.lines()
        .find(|l| l.starts_with("Sound out: "))
        .and_then(|l| l.split_once("(converter), "))
        .map_or("", |(_, rest)| rest.split(", stereo").next().unwrap_or(""))
}

/// The codecs of the card in use, as the driver names them.
fn codecs(snd: &str) -> &str {
    snd.lines()
        .find(|l| l.starts_with("Sound: HD Audio controller "))
        .and_then(|l| l.split_once(", codec "))
        .map_or("", |(_, rest)| rest.split(" (codec mask").next().unwrap_or(""))
}

/// `SOUND CARDS`: every sound card, numbered.
pub fn cards() {
    let f = facts();
    println!("{}", tr("Zvučne karte (Podešavanja › Zvuk › Karte):", "Sound cards (Settings › Sound › Cards):"));
    let mut n = 0;
    for l in f.pci.lines() {
        let Some((addr, id, class)) = pci_fields(l) else { continue };
        let kind = if class.starts_with("0403") {
            // The graphics card's sound sits beside its VGA function.
            let slot = addr.split('.').next().unwrap_or(addr);
            let beside_gpu = f
                .pci
                .lines()
                .filter_map(pci_fields)
                .any(|(a, _, c)| a.split('.').next() == Some(slot) && c.starts_with("03"));
            if beside_gpu {
                Kind::Hdmi
            } else {
                Kind::Board
            }
        } else if class.starts_with("0401") {
            Kind::Older
        } else {
            continue;
        };
        n += 1;
        println!("  {}. {}  [{} {}]", n, kind.name(), id, addr);
        let (state, why) = if kind == Kind::Older { (0, "") } else { hda_state(f.snd, id) };
        match state {
            1 => {
                println!("     {}{}", tr("Čip: ", "Chip: "), codecs(f.snd));
                println!("     {}", tr("Drajver: Neo HD Audio (korak 146)", "Driver: Neo HD Audio (step 146)"));
                println!(
                    "     {}{}{}",
                    tr("Svira: ", "Plays: "),
                    mode(f.snd),
                    tr(
                        ", 2 kanala (stereo); kašnjenje: meri se uz mikser (kasnije)",
                        ", 2 channels (stereo); latency: measured with the mixer (later)"
                    )
                );
                println!("     {}", tr("Stanje: U UPOTREBI (SOUND TEST)", "State: IN USE (SOUND TEST)"));
            }
            2 => {
                println!("     {}", tr("Drajver: Neo HD Audio (korak 146)", "Driver: Neo HD Audio (step 146)"));
                println!(
                    "     {}",
                    tr(
                        "Stanje: nađena, ne koristi se (druga karta ima analogni izlaz)",
                        "State: found, not used (another card has the analog way out)"
                    )
                );
            }
            3 if why == "no codec" => println!(
                "     {}",
                tr(
                    "Stanje: nijedan kodek ne odgovara (\"no codec\"; vidi SOUND WHY)",
                    "State: no codec answers (\"no codec\"; see SOUND WHY)"
                )
            ),
            3 => println!(
                "     {}",
                tr("Stanje: ne može da se koristi (SOUND kaže zašto)", "State: not usable (SOUND says why)")
            ),
            _ => println!("     {}", tr("Drajver: još nema", "Driver: none yet")),
        }
    }
    for l in f.usb.lines() {
        if !l.contains("USB Audio Class") {
            continue;
        }
        n += 1;
        let id = l.split(": ").nth(1).and_then(|r| r.split(',').next()).unwrap_or("?");
        let port = l.split(':').next().unwrap_or("USB");
        println!("  {}. {}  [{} {}]", n, Kind::Usb.name(), id, port);
        println!(
            "     {}",
            tr("Drajver: Neo USB zvuk dolazi u koraku 689", "Driver: Neo's USB sound comes with step 689")
        );
        println!("     {}", tr("Stanje: nađena, još ne svira", "State: found, does not play yet"));
    }
    if n == 0 {
        println!("  {}", tr("Nijedna zvučna karta nije nađena.", "No sound card was found."));
    }
    if f.usb.contains("Bluetooth adapter") {
        println!("  {}", tr("Bluetooth slušalice: korak 628 (još ne).", "Bluetooth headphones: step 628 (not yet)."));
    }
    if f.pci.lines().filter_map(pci_fields).any(|(_, _, c)| c.starts_with("0c00")) {
        println!(
            "  {}",
            tr("FireWire: Neo ne svira preko FireWire-a.", "FireWire: Neo does not play sound over FireWire.")
        );
    }
    println!(
        "{}",
        tr(
            "Proba: SOUND TEST, SOUND TEST LEFT, SOUND TEST RIGHT. Nema zvuka? SOUND WHY.",
            "Test: SOUND TEST, SOUND TEST LEFT, SOUND TEST RIGHT. No sound? SOUND WHY."
        )
    );
    println!(
        "{}",
        tr(
            "5.1 i 7.1, merač mikrofona i petlja dolaze uz mikser (kasnije).",
            "5.1 and 7.1, the microphone meter and the loopback test come with the mixer (later)."
        )
    );
}

/// `SOUND TEST LEFT` or `RIGHT`: the chime on one side.
pub fn test_side(left: bool) {
    crate::access::caption(
        if left { "Zvuk: zvonce levo" } else { "Zvuk: zvonce desno" },
        if left { "Sound: the chime on the left" } else { "Sound: the chime on the right" },
    );
    let mut buf = [0u8; 512];
    let which = if left { neo_rt::HW_SOUND_LEFT } else { neo_rt::HW_SOUND_RIGHT };
    match neo_rt::hardware(KEYBOARD, which, &mut buf) {
        Ok(n) => {
            for l in core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("?").lines() {
                println!("{}", l);
            }
            println!(
                "{}",
                if left {
                    tr(
                        "Čuje se samo iz levog zvučnika? Ako ne, zameni kablove.",
                        "Only from the left speaker? If not, swap the cables.",
                    )
                } else {
                    tr(
                        "Čuje se samo iz desnog zvučnika? Ako ne, zameni kablove.",
                        "Only from the right speaker? If not, swap the cables.",
                    )
                }
            );
        }
        Err(e) => println!("SOUND: cannot ask the kernel ({:?})", e),
    }
}

/// `SOUND WHY`: "Why no sound?", the checks in words, in order.
pub fn why() {
    let f = facts();
    println!("{}", tr("Zašto nema zvuka? Provere redom:", "Why no sound? The checks in order:"));
    let hda = f.pci.lines().filter_map(pci_fields).filter(|(_, _, c)| c.starts_with("0403")).count();
    let usb = f.usb.lines().any(|l| l.contains("USB Audio Class"));
    let playing = f.snd.lines().any(|l| l.starts_with("Sound out: "));
    // 1. Any card at all?
    if hda == 0 && !usb {
        println!(
            "  1. {}",
            tr(
                "Nijedna zvučna karta nije nađena: ni HD Audio ni USB.",
                "No sound card found: neither HD Audio nor USB."
            )
        );
        println!(
            "     {}",
            tr("Proveri da zvuk nije isključen u BIOS-u.", "Check that sound is not switched off in the BIOS.")
        );
        return;
    }
    println!(
        "  1. {}{}{}",
        tr("Karte: HD Audio ", "Cards: HD Audio "),
        hda,
        if usb { tr(", USB zvuk 1+", ", USB sound 1+") } else { tr("", "") }
    );
    // 2. Does one play?
    if playing {
        println!("  2. {}", tr("Neo ima izlaz ka zvučnicima: U REDU.", "Neo has a way out to the speakers: OK."));
        if f.snd.contains("nothing plugged in") {
            println!(
                "  3. {}",
                tr(
                    "U neku utičnicu ništa nije uključeno: zvučnici idu u zadnju zelenu.",
                    "Nothing is plugged into a jack: speakers go into the rear green one."
                )
            );
        } else {
            println!(
                "  3. {}",
                tr("Utičnice: u redu (ili ploča to ne javlja).", "Jacks: OK (or the board does not tell).")
            );
        }
    } else if f.snd.contains("no codec") || f.snd.contains("is on USB") {
        println!(
            "  2. {}",
            tr(
                "HD Audio kontroler nema kodek iza sebe (\"no codec\").",
                "The HD Audio controller has no codec behind it (\"no codec\")."
            )
        );
        if usb {
            println!(
                "  3. {}",
                tr(
                    "Zvuk ove ploče je na USB-u (npr. ASRock WRX80 Creator). Neo USB zvuk je korak 689.",
                    "This board's sound is on USB (for example ASRock WRX80 Creator). Neo's USB sound is step 689."
                )
            );
        }
    } else if usb {
        println!(
            "  2. {}",
            tr(
                "Samo USB zvuk: Neo USB zvuk je korak 689 (još ne).",
                "USB sound only: Neo's USB sound is step 689 (not yet)."
            )
        );
    } else {
        println!(
            "  2. {}",
            tr(
                "Samo HDMI ili DisplayPort zvuk (zvučnici monitora): Neo ga još ne pušta.",
                "HDMI or DisplayPort sound only (the monitor's speakers): Neo does not play it yet."
            )
        );
    }
    // 4. System sounds switched off?
    if var_value(b"zvuk").is_some_and(|v| v.eq_ignore_ascii_case(b"off")) {
        println!(
            "  4. {}",
            tr("Zvuci sistema su isključeni: SETENV SAVE zvuk on.", "System sounds are off: SETENV SAVE zvuk on.")
        );
    } else {
        println!("  4. {}", tr("Zvuci sistema: uključeni.", "System sounds: on."));
    }
    println!(
        "{}",
        if playing {
            tr(
                "Zaključak: trebalo bi da radi. Probaj SOUND TEST i dugme za jačinu.",
                "So: it should work. Try SOUND TEST and the volume knob.",
            )
        } else {
            tr("Zaključak: Neo još ne može da svira na ovoj karti.", "So: Neo cannot play on this card yet.")
        }
    );
}

/// The programs that make sound, for the sound map (step 887).
const SOUNDERS: [(&str, &str, &str); 6] = [
    ("system", "Sistem i Dijana", "System and Dijana"),
    ("gramofon", "Hi Fi Sound Box", "Hi Fi Sound Box"),
    ("talas", "Talas", "Wave"),
    ("ritam", "Ritam 8", "Ritam 8"),
    ("kiselina", "Kiselina 3", "Kiselina 3"),
    ("basic", "Neo BASIC", "Neo BASIC"),
];

/// The sound cards as SOUND CARDS numbers them, then USB sound: names.
fn card_names(f: &Facts, out: &mut [neo_rt::lang::Txt; 8]) -> usize {
    let mut n = 0;
    for l in f.pci.lines() {
        let Some((addr, id, class)) = pci_fields(l) else { continue };
        if !(class.starts_with("0403") || class.starts_with("0401")) || n >= out.len() {
            continue;
        }
        out[n] = neo_rt::lang::Txt::new();
        let _ = core::fmt::write(&mut out[n], format_args!("HD Audio {} [{}]", id, addr));
        n += 1;
    }
    for l in f.usb.lines().filter(|l| l.contains("USB sound")) {
        if n >= out.len() {
            break;
        }
        out[n] = neo_rt::lang::Txt::new();
        let port = l.split(':').next().unwrap_or("USB");
        let _ = core::fmt::write(&mut out[n], format_args!("{} (USB Audio)", port));
        n += 1;
    }
    n
}

fn map_text() -> &'static str {
    crate::var_text("soundmap").unwrap_or("").trim_matches('"')
}

/// The card program `p` is wired to (1 = the first card).
fn wired(map: &str, p: &str) -> usize {
    map.split(',')
        .find_map(|w| w.split_once('=').filter(|(a, _)| *a == p).and_then(|(_, c)| c.parse().ok()))
        .unwrap_or(1)
}

/// SOUND MAP (step 887, first part): the wires from the programs that make
/// sound to the cards, as text; `SOUND MAP <program> <card>` moves one,
/// `SOUND MAP SAVE|LOAD <project>` keeps a layout per project, all in
/// ENVARC:. The mixer that follows the wires comes with neo-ahi.library.
/// Inspired by: qpwgraph (Linux, 2021), Patchage and JACK (2000s), AHI's
/// music unit per program (Amiga, 1996).
pub fn map(arg: &str) {
    let f = facts();
    let mut names: [neo_rt::lang::Txt; 8] = core::array::from_fn(|_| neo_rt::lang::Txt::new());
    let cards = card_names(&f, &mut names);
    let mut w = arg.split_whitespace();
    let op = w.next().unwrap_or("");
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    let mut line = neo_rt::lang::Txt::new();
    if is("save", "sacuvaj") || is("load", "ucitaj") {
        let Some(project) = w.next().filter(|p| p.len() <= 16 && p.bytes().all(|b| b.is_ascii_alphanumeric())) else {
            println!("SOUND MAP SAVE|LOAD <{}>", tr("projekat (slova i brojevi)", "project (letters and digits)"));
            return;
        };
        let mut key = neo_rt::lang::Txt::new();
        key.push("smap");
        key.push(project);
        if is("save", "sacuvaj") {
            let m = map_text();
            line.push("save ");
            line.push(key.as_str());
            line.push(" ");
            line.push(if m.is_empty() { "-" } else { m });
            crate::setenv(line.as_str());
            println!("{} {}", tr("Raspored žica sačuvan za projekat", "The wiring is kept for project"), project);
        } else {
            let Some(m) = crate::var_text(key.as_str()) else {
                println!("{} {}", tr("Nema sačuvanog rasporeda za", "No wiring kept for"), project);
                return;
            };
            line.push("save soundmap ");
            line.push(m.trim_matches('"'));
            crate::setenv(line.as_str());
            println!("{} {}", tr("Raspored žica učitan iz projekta", "The wiring is loaded from project"), project);
        }
        return;
    }
    if !op.is_empty() && !is("list", "spisak") {
        // SOUND MAP <program> <card>
        let Some(k) = SOUNDERS.iter().position(|s| s.0.eq_ignore_ascii_case(op)) else {
            println!("SOUND MAP [<program> <card> | SAVE <project> | LOAD <project>]");
            return;
        };
        let card = w.next().and_then(|c| c.parse::<usize>().ok()).unwrap_or(0);
        if card == 0 || card > cards.max(1) {
            println!("{} 1-{}", tr("Karta:", "Card:"), cards.max(1));
            return;
        }
        let m = map_text();
        line.push("save soundmap ");
        let mut any = false;
        for (i, s) in SOUNDERS.iter().enumerate() {
            let c = if i == k { card } else { wired(m, s.0) };
            if c != 1 {
                if any {
                    line.push(",");
                }
                let _ = core::fmt::write(&mut line, format_args!("{}={}", s.0, c));
                any = true;
            }
        }
        if !any {
            line.push("-");
        }
        crate::setenv(line.as_str());
    }
    println!("{}", tr("Mapa zvuka (Podešavanja › Zvuk › Mapa):", "Sound map (Settings › Sound › Map):"));
    let m = map_text();
    for s in SOUNDERS {
        let c = wired(m, s.0);
        let name = if c <= cards { names[c - 1].as_str() } else { "-" };
        println!("  {:<12} ───> {} {}", tr(s.1, s.2).as_str(), c, name);
    }
    if cards == 0 {
        println!("  {}", tr("Nema zvučne karte: žice čekaju kartu.", "No sound card: the wires wait for one."));
    }
    println!(
        "{}",
        tr(
            "SOUND MAP <program> <karta> pomera žicu; SAVE|LOAD <projekat>. Mikser koji prati žice dolazi sa neo-ahi.library.",
            "SOUND MAP <program> <card> moves a wire; SAVE|LOAD <project>. The mixer that follows the wires comes with neo-ahi.library."
        )
    );
}

/// Asks the kernel to play on `word` ("auto", "line", "front", "hdmi",
/// or "" to ask only): its answer (HW 48).
fn sound_out_hw<'b>(word: &str, buf: &'b mut [u8; 1024]) -> &'b str {
    let k = word.len().min(16);
    buf[..k].copy_from_slice(&word.as_bytes()[..k]);
    buf[k] = 0;
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_SOUND_OUT, &mut buf[..]).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// Whether the sound goes to Bluetooth headphones now (step 628).
pub fn on_headphones() -> bool {
    let mut buf = [0u8; 1024];
    sound_out_hw("", &mut buf).lines().any(|l| l == "chosen bluetooth")
}

/// The Bluetooth window's switch: from the headphones to the card, or to
/// them (step 628).
pub fn other_way() -> crate::Txt {
    let mut buf = [0u8; 1024];
    let to = if on_headphones() { "auto" } else { "bluetooth" };
    let text = sound_out_hw(to, &mut buf);
    if text.lines().any(|l| l == "chosen bluetooth") {
        tr("Zvuk ide na Bluetooth slušalice.", "The sound goes to the Bluetooth headphones.")
    } else {
        tr("Zvuk ide na karticu računara.", "The sound goes to the PC's own card.")
    }
}

/// The word for each of the switch's places, the owner's three (step 1389).
fn out_word(arg: &str) -> Option<&'static str> {
    let a = arg.trim();
    let any = |w: &[&str]| w.iter().any(|x| a.eq_ignore_ascii_case(x));
    if any(&["hdmi", "monitor", "dp", "displayport"]) {
        Some("hdmi")
    } else if any(&["line", "speakers", "back", "zvucnici", "zvučnici", "zvucnik", "pozadi", "linija"]) {
        Some("line")
    } else if any(&["front", "headphones", "phones", "slusalice", "slušalice", "napred", "prednji"]) {
        Some("front")
    } else if any(&["bluetooth", "bt", "wireless", "bezicne", "bežične"]) {
        Some("bluetooth")
    } else if any(&["auto", "samo", "sam"]) {
        Some("auto")
    } else {
        None
    }
}

/// The ENVARC:soundout value at start (step 1389): the switch stays where
/// it was left.
pub fn apply_env(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("soundout") {
        if let Some(w) = out_word(text) {
            let mut buf = [0u8; 1024];
            // As kept: headphones that are here already keep the sound.
            let mut t = [b'='; 16];
            t[1..=w.len()].copy_from_slice(w.as_bytes());
            let _ = sound_out_hw(core::str::from_utf8(&t[..=w.len()]).unwrap_or(""), &mut buf);
        }
    }
}

/// SOUND OUT [HDMI|LINE|FRONT|AUTO] (SR `ZVUK IZLAZ HDMI|ZVUČNICI|
/// SLUŠALICE|SAMO`, step 1389): one switch with three places, the
/// monitor over HDMI, the speakers on the line out at the back, the
/// headphones in the front jack. Without a word it shows where the sound
/// goes and what this card can reach.
/// Inspired by: the sound output menu of macOS (Option-click on the
/// volume, 2007), Windows' playback devices (Vista, 2007).
pub fn output(arg: &str) {
    let a = arg.trim();
    let word = if a.is_empty() { Some("") } else { out_word(a) };
    let Some(word) = word else {
        println!(
            "SOUND OUT HDMI|LINE|FRONT|BLUETOOTH|AUTO   ({})",
            tr("ZVUK IZLAZ HDMI|ZVUČNICI|SLUŠALICE|BLUETOOTH|SAMO", "ZVUK IZLAZ in Serbian")
        );
        return;
    };
    let mut buf = [0u8; 1024];
    let text = sound_out_hw(word, &mut buf);
    // Owner, 2026-12-27: HDMI sound is off until the graphics driver is
    // done (the test PC froze after it); line out is the default.
    if text.starts_with("error hdmi") {
        println!(
            "{}",
            tr(
                "HDMI zvuk je za sada isključen, dok grafički drajver ne bude gotov; zvuk ide na zvučnike (line out).",
                "HDMI sound is off for now, until the graphics driver is done; the sound goes to the speakers (line out)."
            )
        );
        return;
    }
    // Step 628: headphones take the sound when they come and give it back
    // when they go, so they are never the kept choice.
    if text.starts_with("error no bluetooth") {
        println!(
            "{}",
            tr(
                "Nijedne Bluetooth slušalice nisu povezane; BLUETOOTH ih traži i povezuje, i zvuk onda sam pređe na njih.",
                "No Bluetooth headphones are connected; BLUETOOTH looks for them and connects them, and then the sound moves to them by itself."
            )
        );
        return;
    }
    if !word.is_empty() && word != "bluetooth" {
        crate::looks::keep("soundout", word);
    }
    let name = |w: &str| match w {
        "hdmi" => tr("HDMI (monitor)", "HDMI (the monitor)"),
        "line" => tr("Zvučnici (line out, pozadi)", "Speakers (line out, at the back)"),
        "front" => tr("Slušalice (prednji jack)", "Headphones (the front jack)"),
        "bluetooth" => tr("Bluetooth slušalice", "Bluetooth headphones"),
        _ => tr("Sam bira (automatski)", "Chooses by itself (automatic)"),
    };
    let chosen = text.lines().find_map(|l| l.strip_prefix("chosen ")).unwrap_or("auto");
    println!("{} {}", tr("Izlaz zvuka:", "Sound output:"), name(chosen).as_str());
    if chosen == "bluetooth" {
        println!(
            "{}",
            tr(
                "Kad se slušalice ugase, zvuk se sam vraća na kartu; ZVUK IZLAZ SAMO ga vraća odmah.",
                "When the headphones are switched off the sound goes back to the card by itself; SOUND OUT AUTO does it now."
            )
        );
        return;
    }
    if text.lines().any(|l| l == "bluetooth ready") {
        println!(
            "{}",
            tr(
                "Bluetooth slušalice su povezane: ZVUK IZLAZ BLUETOOTH.",
                "Bluetooth headphones are connected: SOUND OUT BLUETOOTH."
            )
        );
    }
    let mut any = false;
    for l in text.lines().filter_map(|l| l.strip_prefix("setting ")) {
        any = true;
        let playing = l.ends_with("playing");
        let mut reach = neo_rt::lang::Txt::new();
        for (w, sr, en) in [
            ("line", "zvučnici", "speakers"),
            ("front", "slušalice", "headphones"),
            ("digital", "digitalni", "digital"),
        ] {
            if l.split_whitespace().any(|x| x == w) {
                if !reach.as_str().is_empty() {
                    reach.push(", ");
                }
                reach.push(tr(sr, en).as_str());
            }
        }
        println!(
            "  {} {}: {}{}",
            tr("USB podešavanje", "USB setting"),
            l.split_whitespace().next().unwrap_or("?"),
            if reach.as_str().is_empty() { tr("ne kaže kuda", "does not say where") } else { reach },
            if playing { tr(" (svira)", " (playing)") } else { tr("", "") }
        );
    }
    let reaches =
        |w: &str| text.lines().filter_map(|l| l.strip_prefix("setting ")).any(|l| l.split_whitespace().any(|x| x == w));
    if any && matches!(chosen, "line" | "front") && !reaches(chosen) && (reaches("line") || reaches("front")) {
        println!(
            "{}",
            tr(
                "Ova karta nema taj izlaz zasebno; svira na onom koji ima.",
                "This card has no such output of its own; it plays on the one it has."
            )
        );
    }
    if text.lines().any(|l| l == "moving") {
        println!("{}", tr("Zvuk prelazi na izabrani izlaz.", "The sound moves to the chosen output."));
    }
    let hdmi = text.lines().any(|l| l == "hdmi ready");
    if hdmi && matches!(chosen, "hdmi" | "auto") {
        println!(
            "{}",
            tr(
                "Zvuk ide na monitor preko HDMI-ja (grafička karta); ZVUK IZLAZ ZVUČNICI ili SLUŠALICE ga vraća na USB kartu.",
                "The sound goes to the monitor over HDMI (the graphics card); SOUND OUT LINE or FRONT moves it to the USB card."
            )
        );
    } else if chosen == "hdmi" {
        println!(
            "{}",
            tr(
                "HDMI zvuk sa grafičke karte nije nađen (SOUND kaže zašto); zvuk ostaje na zvučnicima ili slušalicama.",
                "No HDMI sound found on the graphics card (SOUND says why); the sound stays on the speakers or headphones."
            )
        );
    }
    if text.lines().any(|l| l == "no usb card") {
        println!(
            "{}",
            tr(
                "Nema USB zvučne karte; izbor je zapamćen i važi kad se karta pojavi.",
                "No USB sound card; the choice is kept and holds when a card appears."
            )
        );
    } else if any && !text.lines().any(|l| l.contains("line") || l.contains("front")) {
        println!(
            "{}",
            tr(
                "Ova karta ne kaže koji izlaz je koji; svira na jedinom koji ima.",
                "This card does not say which output is which; it plays on the one it has."
            )
        );
    }
}
