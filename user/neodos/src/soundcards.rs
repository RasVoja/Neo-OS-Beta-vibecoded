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
        println!(
            "  {}",
            tr("Bluetooth zvuk: koraci 627 i 628 (još ne).", "Bluetooth sound: steps 627 and 628 (not yet).")
        );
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
