//! The looks of round 8 (23 December 2026): `CLASH` for the Spectrum look
//! (step 308) and `ICE STIPPLE` for the ICE Look (step 267, THEMES.md Q3).
//! The looks themselves (Ambient, AmigaOS 4, Workbench, AROS, Gold
//! Cabinet, GEOS, Spectrum, SymbOS, Grey Office 2000) live in
//! neo-look.library and are chosen as every look: View › Choose a look,
//! Win+L, `SETENV SAVE look spectrum`, `LOOKMENU`.
//!
//! Inspired by: the ZX Spectrum's attribute clash and tape loading border
//! (Sinclair Research, 1982 and 1986), QL colour stipples (Sinclair, 1984).

use crate::{setenv, tr, var_value};
use neo_rt::println;

/// CLASH: three seconds of loading stripes on the border, and a few cells
/// of colour clash on the paper. In other looks it says how to see it.
pub fn clash() {
    let look = var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).map_or(0, crate::look_number);
    neo_rt::tell_desk(neo_rt::LOOK_FX, 1, 0);
    println!("LOAD \"\"");
    if look == neo_look::number("spectrum") {
        println!(
            "{}",
            tr(
                "Program: NEO. Pruge na ivici tri sekunde, i malo sudara boja: dve boje u svakom polju 8 x 8.",
                "Program: NEO. Stripes on the border for three seconds, and some colour clash: two colours to each 8 x 8 cell."
            )
        );
    } else {
        println!(
            "{}",
            tr(
                "CLASH se vidi u izgledu Spectrum: SETENV SAVE look spectrum (ili Win+L).",
                "CLASH shows in the Spectrum look: SETENV SAVE look spectrum (or Win+L)."
            )
        );
    }
}

/// ICE STIPPLE ON|OFF: a fine two-colour pattern on the ICE desk.
pub fn ice(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if !what.eq_ignore_ascii_case("stipple") && !what.eq_ignore_ascii_case("sara") {
        let on = var_value(b"icestipple").is_some_and(|t| t.eq_ignore_ascii_case(b"on"));
        println!(
            "{} {}",
            tr("ICE šara na stolu:", "ICE stipple on the desk:"),
            if on { tr("uključena", "on") } else { tr("isključena", "off") }
        );
        println!("ICE STIPPLE ON|OFF");
        return;
    }
    let on = value.eq_ignore_ascii_case("on") || value.eq_ignore_ascii_case("da");
    setenv(if on { "save icestipple on" } else { "save icestipple off" });
    println!(
        "{}",
        if on {
            tr(
                "ICE šara: dve boje u sitnom šahu, kao na QL-u.",
                "ICE stipple: two colours in a fine check, as on the QL.",
            )
        } else {
            tr("ICE šara isključena: miran crni sto.", "ICE stipple off: a calm black desk.")
        }
    );
}

// ---------------------------------------------------------- round 9

/// The look settings of round 9 kept in ENVARC: and sent to the desk at
/// every start (and whenever SETENV sets them): the name, the desk's
/// LOOK_FX number, and how the text turns into its value.
pub fn apply_env(name: &str, text: &str) {
    let t = text.trim();
    let on = t.eq_ignore_ascii_case("on");
    let (fx, value) = match name {
        n if n.eq_ignore_ascii_case("glasssolid") => (3, on as u64),
        n if n.eq_ignore_ascii_case("retromode") => (
            4,
            match t {
                "31" => 0,
                m if m.eq_ignore_ascii_case("me") => 2,
                _ => 1,
            },
        ),
        n if n.eq_ignore_ascii_case("turbomode") => (5, if t == "16" { 16 } else { 8 }),
        n if n.eq_ignore_ascii_case("nightcat") => (6, t.eq_ignore_ascii_case("purple") as u64),
        n if n.eq_ignore_ascii_case("gemdrop") => (7, on as u64),
        n if n.eq_ignore_ascii_case("gramskin") => (8, skin_number(t).unwrap_or(0)),
        // The Paper look (step 577b): PAPER ON|OFF, and the Offline day
        // puts it on while it lasts unless PAPER is OFF by hand.
        n if n.eq_ignore_ascii_case("paper") => (11, on as u64),
        // Bright Pane's dark panels (step 1358).
        n if n.eq_ignore_ascii_case("brightdark") => (12, on as u64),
        // Round 11 (desk tag 49): savers, light strip, trust, Concert.
        n if n.eq_ignore_ascii_case("saver") => {
            let k = match t {
                w if w.eq_ignore_ascii_case("stars") => 1,
                w if w.eq_ignore_ascii_case("boing") => 2,
                w if w.eq_ignore_ascii_case("clock") => 3,
                // Step 1310: dark, time, date and waiting notes, dim.
                w if w.eq_ignore_ascii_case("glance") || w.eq_ignore_ascii_case("pogled") => 4,
                _ => 0,
            };
            neo_rt::tell_desk(neo_rt::DESK_MORE, 1, k);
            return;
        }
        n if n.eq_ignore_ascii_case("saverwait") => {
            neo_rt::tell_desk(neo_rt::DESK_MORE, 2, t.parse::<u64>().unwrap_or(10) * 60);
            return;
        }
        n if n.eq_ignore_ascii_case("glyph") => {
            neo_rt::tell_desk(neo_rt::DESK_MORE, 4, on as u64);
            return;
        }
        n if n.eq_ignore_ascii_case("trust") => {
            neo_rt::tell_desk(neo_rt::DESK_MORE, 5, on as u64);
            return;
        }
        n if n.eq_ignore_ascii_case("concert") => {
            neo_rt::tell_desk(neo_rt::DESK_MORE, 6, on as u64);
            return;
        }
        n if n.eq_ignore_ascii_case("offline") => {
            let by_hand = now_text(b"paper").trim();
            let paper =
                crate::offline::active() && !by_hand.eq_ignore_ascii_case("off") || by_hand.eq_ignore_ascii_case("on");
            (11, paper as u64)
        }
        n if n.eq_ignore_ascii_case("resident") => {
            neo_rt::tell_desk(neo_rt::RESIDENT, resident_number(t).unwrap_or(0), 0);
            return;
        }
        n if n.eq_ignore_ascii_case("anim") => {
            match t {
                w if w.eq_ignore_ascii_case("off") => neo_rt::tell_desk(neo_rt::ANIM, 0, 0),
                w if w.eq_ignore_ascii_case("on") => neo_rt::tell_desk(neo_rt::ANIM, 1, 0),
                w => neo_rt::tell_desk(neo_rt::ANIM, 2, scene_number(w).unwrap_or(0)),
            };
            return;
        }
        _ => return,
    };
    neo_rt::tell_desk(neo_rt::LOOK_FX, fx, value);
}

/// The Gramophone's skins (steps 312, 328, 441).
const SKINS: [(&str, &str, &str); 7] = [
    ("look", "Prati izgled (Korenje gramofon, ostali Hi-Fi)", "Follows the look (Roots the turntable, the rest Hi-Fi)"),
    ("wood", "Palmino drvo, ploča", "Palm wood, a record"),
    ("platinum", "Platinasti CD plejer", "Platinum CD player"),
    ("cdtv", "Srebrni daljinski (CDTV)", "Silver Remote (CDTV)"),
    ("cd32", "Plavi disk (CD32)", "Blue Disc (CD32)"),
    ("3do", "Zlatne linije (3DO)", "Gold Lines (3DO)"),
    // Owner, 2026-12-27: the Hi-Fi line, the default outside Roots.
    ("hifi", "Hi-Fi linija", "Hi-Fi line"),
];
fn skin_number(word: &str) -> Option<u64> {
    SKINS.iter().position(|s| s.0.eq_ignore_ascii_case(word)).map(|i| i as u64)
}

/// One switch of a look (RETRO, TURBO, NIGHTCAT, GEM DROP, GLASS SOLID):
/// keeps it in ENVARC: under `name`, which also tells the desk.
pub(crate) fn keep(name: &str, value: &str) {
    let mut line = neo_rt::lang::Txt::new();
    line.push("save ");
    line.push(name);
    line.push(" ");
    line.push(value);
    setenv(line.as_str());
}

pub(crate) fn now_text(name: &[u8]) -> &'static str {
    var_value(name).and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("")
}

/// PAPER [ON|OFF] (SR PAPIR, step 577b): the calm Paper look over any
/// look, black on off-white; OFFLINE ON puts it on by itself.
pub fn paper(arg: &str) {
    let a = arg.trim();
    if a.eq_ignore_ascii_case("on") || a.eq_ignore_ascii_case("off") {
        keep("paper", if a.eq_ignore_ascii_case("on") { "on" } else { "off" });
        println!(
            "{} {}",
            tr("Papir:", "Paper:"),
            if a.eq_ignore_ascii_case("on") { tr("uključen", "on") } else { tr("isključen", "off") }
        );
        return;
    }
    let now = now_text(b"paper");
    println!(
        "{} {}",
        tr("Papir (miran izgled dana bez mreže):", "Paper (the calm look of the offline day):"),
        if now.is_empty() { tr("prati OFFLINE", "follows OFFLINE") } else { tr(now, now) }
    );
    println!("PAPER ON|OFF");
}

/// RETRO 31|95|ME (step 318): Retro Window's variant.
pub fn retro(arg: &str) {
    let a = arg.trim();
    let v = match a {
        "31" | "3.1" => "31",
        "95" => "95",
        m if m.eq_ignore_ascii_case("me") => "me",
        _ => {
            println!(
                "{} {}",
                tr("Retro prozor, verzija:", "Retro Window, variant:"),
                if now_text(b"retromode").is_empty() { "95" } else { now_text(b"retromode") }
            );
            println!("RETRO 31|95|ME   (SETENV SAVE look retro)");
            return;
        }
    };
    keep("retromode", v);
    println!(
        "{}",
        match v {
            "31" => tr("Retro prozor 3.1: tamnoplav naslov, ravno.", "Retro Window 3.1: a navy title, flat."),
            "me" => tr("Retro prozor ME: naslov u prelivu.", "Retro Window ME: a title with a gradient."),
            _ => tr("Retro prozor 95: siva 3D dugmad.", "Retro Window 95: grey 3D buttons."),
        }
    );
}

/// TURBO 8|16 (step 377): Turbo Black's two modes.
pub fn turbo(arg: &str) {
    let v = match arg.trim() {
        "8" => "8",
        "16" => "16",
        _ => {
            println!("TURBO 8|16   (SETENV SAVE look turbo)");
            return;
        }
    };
    keep("turbomode", v);
    println!(
        "{}",
        if v == "16" {
            tr("Turbo crno, 16 bita: plavo i hromirani naslovi.", "Turbo Black, 16-bit: blue and chrome titles.")
        } else {
            tr("Turbo crno, 8 bita: crvena mreža.", "Turbo Black, 8-bit: a red grid.")
        }
    );
}

/// BRIGHT DARK ON|OFF (SR `SVETLO TAMNO`, step 1358): Bright Pane with
/// dark panels.
pub fn bright(arg: &str) {
    let mut w = arg.split_whitespace();
    let (a, b) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    let dark = a.eq_ignore_ascii_case("dark") || a.eq_ignore_ascii_case("tamno");
    let on = b.eq_ignore_ascii_case("on") || b.eq_ignore_ascii_case("uklj");
    let off = b.eq_ignore_ascii_case("off") || b.eq_ignore_ascii_case("isklj");
    if !dark || !(on || off) {
        println!("BRIGHT DARK ON|OFF   (SETENV SAVE look bright)");
        return;
    }
    keep("brightdark", if on { "on" } else { "off" });
    println!(
        "{}",
        if on {
            tr("Svetlo okno, tamni paneli.", "Bright Pane, dark panels.")
        } else {
            tr("Svetlo okno, svetli paneli.", "Bright Pane, light panels.")
        }
    );
}

/// NIGHTCAT PURPLE|ORANGE (step 378).
pub fn nightcat(arg: &str) {
    let a = arg.trim();
    let purple = a.eq_ignore_ascii_case("purple") || a.eq_ignore_ascii_case("ljubicasta");
    if !purple && !a.eq_ignore_ascii_case("orange") && !a.eq_ignore_ascii_case("narandzasta") {
        println!("NIGHTCAT PURPLE|ORANGE   (SETENV SAVE look nightcat)");
        return;
    }
    keep("nightcat", if purple { "purple" } else { "orange" });
    println!(
        "{}",
        if purple {
            tr("Noćna mačka, ljubičasta.", "Night Cat, purple.")
        } else {
            tr("Noćna mačka, narandžasta.", "Night Cat, orange.")
        }
    );
}

/// GEM DROP ON|OFF (step 322, A3): menus drop when the pointer touches
/// their title.
pub fn gem(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if !what.eq_ignore_ascii_case("drop") {
        println!("GEM DROP ON|OFF   (SETENV SAVE look gem)");
        return;
    }
    let on = value.eq_ignore_ascii_case("on");
    keep("gemdrop", if on { "on" } else { "off" });
    println!(
        "{}",
        if on {
            tr(
                "Meniji padaju čim pokazivač dodirne naslov, kao GEM.",
                "Menus drop as soon as the pointer touches the title, as GEM.",
            )
        } else {
            tr("Meniji se otvaraju klikom.", "Menus open with a click.")
        }
    );
}

/// GLASS SOLID ON|OFF (step 317): glass without transparency.
pub fn glass(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if !what.eq_ignore_ascii_case("solid") {
        println!("GLASS SOLID ON|OFF   (SETENV SAVE look glass, frost)");
        return;
    }
    let on = value.eq_ignore_ascii_case("on");
    keep("glasssolid", if on { "on" } else { "off" });
    println!(
        "{}",
        if on {
            tr("Staklo bez providnosti: mirna boja.", "Glass without transparency: one steady tint.")
        } else {
            tr("Staklo: sto se vidi kroz naslove.", "Glass: the desk shows through the titles.")
        }
    );
}

/// GRAMOPHONE SKIN <name> (SR GRAMOFON, steps 312, 328, 441).
pub fn gramophone(arg: &str) {
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    let name = w.next().unwrap_or("");
    if (what.eq_ignore_ascii_case("skin") || what.eq_ignore_ascii_case("koza")) && skin_number(name).is_some() {
        let i = skin_number(name).unwrap_or(0) as usize;
        keep("gramskin", SKINS[i].0);
        println!("{} {}", tr("Hi Fi Sound Box:", "Hi Fi Sound Box:"), tr(SKINS[i].1, SKINS[i].2));
        return;
    }
    println!("{}", tr("Kože za Hi Fi Sound Box:", "Hi Fi Sound Box skins:"));
    for (word, sr, en) in SKINS.iter() {
        println!("  {:<10} {}", word, tr(sr, en));
    }
    println!("SOUNDBOX SKIN <name>");
}

/// The skin after the one in use (step 1347), and its names.
pub fn next_skin() -> (&'static str, (&'static str, &'static str)) {
    let now = crate::var_text("gramskin").and_then(|t| skin_number(t.trim())).unwrap_or(0) as usize;
    let (word, sr, en) = SKINS[(now + 1) % SKINS.len()];
    (word, (sr, en))
}

/// ERA [<year>] (SR DOBA, step 440): the look of a year, or the list and
/// the time machine page.
pub fn era(arg: &str) {
    let a = arg.trim();
    let Ok(year) = a.parse::<u16>() else {
        println!("{}", tr("Vremeplov izgleda: godina i izgled.", "Time machine of looks: year and look."));
        for (y, look) in neo_look::ERAS.iter() {
            let l = neo_look::LOOKS.iter().find(|l| l.number == *look);
            println!("  {}  {}", y, l.map_or("?", |l| l.name));
        }
        println!("ERA <{}>", tr("godina", "year"));
        neo_rt::tell_desk(neo_rt::LOOK_FX, 10, 0);
        return;
    };
    let look = neo_look::era(year);
    let Some(l) = neo_look::LOOKS.iter().find(|l| l.number == look) else {
        return;
    };
    println!("{} {}: {}", tr("Godina", "Year"), year, l.name);
    keep("look", l.word);
}

/// THEME CENTRAL [10 colours] (step 439): with no colours it opens Theme
/// Central on the desk; with them (as its Save types) it writes
/// DH0:central.theme, which THEME LOAD puts back.
pub fn theme_central(shell: &crate::Shell, rest: &str) {
    let colours: hexes::Ten = hexes::parse(rest);
    if colours.n == 0 {
        neo_rt::tell_desk(neo_rt::LOOK_FX, 9, 0);
        println!(
            "{}",
            tr(
                "Centrala tema je na stolu: klikni boju, pa Sačuvaj.",
                "Theme Central is on the desk: click a colour, then Save."
            )
        );
        return;
    }
    if colours.n != 10 {
        println!("THEME CENTRAL <10 {}>", tr("boja RRGGBB", "colours RRGGBB"));
        return;
    }
    const KEYS: [&str; 10] =
        ["wall_top", "wall_bottom", "window", "page", "ink", "muted", "line", "accent", "title", "title_ink"];
    let mut buf = [0u8; 512];
    let mut out = Bytes { buf: &mut buf, n: 0 };
    let _ = core::fmt::Write::write_str(&mut out, "{\n  \"name\": \"Theme Central\",\n");
    for (k, key) in KEYS.iter().enumerate() {
        let _ = core::fmt::Write::write_fmt(
            &mut out,
            format_args!("  \"{}\": \"#{:06X}\"{}\n", key, colours.v[k], if k + 1 < KEYS.len() { "," } else { "" }),
        );
    }
    let _ = core::fmt::Write::write_str(&mut out, "}\n");
    let n = out.n;
    if shell.put("DH0:central.theme", &buf[..n]) {
        println!(
            "{} DH0:central.theme. {}",
            tr("Tema upisana u", "Theme written to"),
            tr("THEME LOAD DH0:central.theme je vraća.", "THEME LOAD DH0:central.theme brings it back.")
        );
    }
}

mod hexes {
    pub struct Ten {
        pub v: [u32; 10],
        pub n: usize,
    }
    pub fn parse(s: &str) -> Ten {
        let mut t = Ten { v: [0; 10], n: 0 };
        for w in s.split_whitespace() {
            let w = w.trim_start_matches('#');
            match u32::from_str_radix(w, 16) {
                Ok(v) if w.len() == 6 && t.n < 10 => {
                    t.v[t.n] = v;
                    t.n += 1;
                }
                _ => {
                    t.n = 99;
                    return t;
                }
            }
        }
        t
    }
}

/// Text written into a byte buffer (what does not fit is left out).
struct Bytes<'a> {
    buf: &'a mut [u8],
    n: usize,
}
impl core::fmt::Write for Bytes<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let take = s.len().min(self.buf.len() - self.n);
        self.buf[self.n..self.n + take].copy_from_slice(&s.as_bytes()[..take]);
        self.n += take;
        Ok(())
    }
}

// ---------------------------------------------------------- round 10

/// The residents (steps 620 to 623): the word, SR and EN names.
const RESIDENTS: [(&str, &str, &str, &str); 5] = [
    ("dijana", "dijana", "Dijana", "Dijana"),
    ("piglet", "mangulica", "Mangulica (prase)", "Mangalica piglet"),
    ("cat", "macka", "Mačka", "Cat"),
    ("chimp", "simpanza", "Šimpanza", "Chimpanzee"),
    ("none", "nijedan", "Bez stanara (logo NB)", "None (the NB logo)"),
];
fn resident_number(w: &str) -> Option<u64> {
    RESIDENTS.iter().position(|r| r.0.eq_ignore_ascii_case(w) || r.1.eq_ignore_ascii_case(w)).map(|i| i as u64)
}

/// RESIDENT [<name>|NEXT] (SR STANAR, steps 620 to 624): who lives on the
/// Bar; the logo follows. Kept in ENVARC:resident.
pub fn resident(arg: &str) {
    let a = arg.trim();
    let now = resident_number(now_text(b"resident")).unwrap_or(0);
    let pick = if a.eq_ignore_ascii_case("next") || a.eq_ignore_ascii_case("sledeci") {
        Some((now + 1) % RESIDENTS.len() as u64)
    } else {
        resident_number(a)
    };
    let Some(n) = pick else {
        println!("{}", tr("Stanari na Traci:", "Residents on the Bar:"));
        for (k, (w, sr_w, sr, en)) in RESIDENTS.iter().enumerate() {
            println!("  {} {:<7} {:<10} {}", if k as u64 == now { '*' } else { ' ' }, w, sr_w, tr(sr, en));
        }
        println!("RESIDENT <{}>|NEXT", tr("ime", "name"));
        return;
    };
    let r = RESIDENTS[n as usize];
    keep("resident", r.0);
    println!("{} {}", tr("Stanar:", "Resident:"), tr(r.2, r.3));
}

/// The scenes of the animated corner (steps 600 to 608).
const SCENES: [(&str, &str, &str); 9] = [
    ("look", "Scena izgleda", "The look's own scene"),
    ("yugo", "Jugonostalgija: Fića, zbor, Galaksija", "Yugonostalgia: the car, the council, Galaksija"),
    ("spit", "Prase na ražnju i kolo", "The piglet on the spit and the Kolo"),
    ("roots", "Ploča na 33 i 45, zvučnik", "The record at 33 and 45, the speaker"),
    ("brass", "Zupčanici i para", "Cogs and steam"),
    ("retro", "Skenlinije i strane zina", "Scanlines and zine pages"),
    ("ball", "Platinasta kugla", "The Platinum Ball"),
    ("ql", "QL boje i Microdrive", "QL colours and the Microdrive"),
    ("other", "Scena za ostale izglede", "The scene of the other looks"),
];
fn scene_number(w: &str) -> Option<u64> {
    SCENES.iter().position(|s| s.0.eq_ignore_ascii_case(w)).map(|i| i as u64)
}

/// ANIM [ON|OFF|<scene>] (SR ANIMACIJA, steps 600 to 608): the look's
/// animated corner on the desk. It moves with the effects: ten pictures a
/// second with Full, two with Calm, still with Off or reduced motion.
pub fn anim(arg: &str) {
    let a = arg.trim();
    let ok = a.eq_ignore_ascii_case("on") || a.eq_ignore_ascii_case("off") || scene_number(a).is_some();
    if !ok {
        let now = now_text(b"anim");
        println!("{} {}", tr("Animacija izgleda:", "The look's animation:"), if now.is_empty() { "on" } else { now });
        for (w, sr, en) in SCENES.iter() {
            println!("  {:<6} {}", w, tr(sr, en));
        }
        println!("ANIM ON|OFF|<{}>", tr("scena", "scene"));
        return;
    }
    let mut word = [0u8; 8];
    let n = a.len().min(8);
    word[..n].copy_from_slice(&a.as_bytes()[..n]);
    word[..n].make_ascii_lowercase();
    keep("anim", core::str::from_utf8(&word[..n]).unwrap_or("on"));
    println!(
        "{}",
        match a {
            w if w.eq_ignore_ascii_case("off") => tr("Animacija isključena.", "Animation off."),
            w if w.eq_ignore_ascii_case("on") =>
                tr("Animacija uključena: ugao ispod Merača.", "Animation on: the corner under the Meter."),
            _ => tr("Scena izabrana.", "Scene picked."),
        }
    );
}

// ---------------------------------------------------------- round 11

/// The ENVARC: name of a program's own look (step 573): "look_" and the
/// program's name in small letters, cut to 16 letters.
fn look_var(program: &str, out: &mut [u8; 16]) -> usize {
    out[..5].copy_from_slice(b"look_");
    let mut n = 5;
    let base = program.rsplit(['/', ':']).next().unwrap_or(program);
    for b in base.bytes().filter(|b| b.is_ascii_alphanumeric()) {
        if n == 16 {
            break;
        }
        out[n] = b.to_ascii_lowercase();
        n += 1;
    }
    n
}

/// Before a program runs in front: its own look, when it has one. True
/// when the look changed (so it goes back after).
pub fn program_look(program: &str) -> bool {
    let mut name = [0u8; 16];
    let n = look_var(program, &mut name);
    let Some(word) = var_value(&name[..n]).and_then(|t| core::str::from_utf8(t).ok()) else { return false };
    neo_rt::set_look(crate::look_number(word.trim()));
    true
}

/// After the program: the desk's own look again.
pub fn program_look_back() {
    let word = now_text(b"look");
    neo_rt::set_look(crate::look_number(if word.is_empty() { "silver" } else { word.trim() }));
}

/// LOOK FOR <program> <look>|OFF (step 573): a program gets its own look
/// while it runs in front, like MUI's per-program settings.
pub fn look_for(arg: &str) {
    let mut w = arg.split_whitespace();
    let (Some(program), Some(look)) = (w.next(), w.next()) else {
        println!("LOOK FOR <{}> <{}>|OFF", tr("program", "program"), tr("izgled", "look"));
        return;
    };
    let mut name = [0u8; 16];
    let n = look_var(program, &mut name);
    let var = core::str::from_utf8(&name[..n]).unwrap_or("look_x");
    let mut line = neo_rt::lang::Txt::new();
    if look.eq_ignore_ascii_case("off") {
        line.push("save ");
        line.push(var);
        crate::unsetenv(line.as_str());
        println!("{} {}", program, tr("opet ima izgled stola.", "has the desk's look again."));
        return;
    }
    line.push("save ");
    line.push(var);
    line.push(" ");
    line.push(look);
    setenv(line.as_str());
    println!("{} {} {}", program, tr("radi u izgledu", "runs in the look"), look);
}

/// SAVER [STARS|BOING|CLOCK|OFF|TEST|<minutes>] (SR CUVAR, step 283).
pub fn saver(arg: &str) {
    let a = arg.trim();
    let low = a.to_ascii_lowercase_word();
    let kind = match low.as_ref().map_or("", |t| t.as_str()) {
        "stars" | "zvezde" => Some("stars"),
        "boing" => Some("boing"),
        "clock" | "sat" => Some("clock"),
        "glance" | "pogled" => Some("glance"),
        "off" => Some("off"),
        _ => None,
    };
    if let Some(word) = kind {
        keep("saver", word);
        println!("{} {}", tr("Čuvar ekrana:", "Screen saver:"), word);
        return;
    }
    if a.eq_ignore_ascii_case("test") {
        neo_rt::tell_desk(neo_rt::DESK_MORE, 3, 0);
        println!("{}", tr("Čuvar ekrana je na stolu; pomeri miš.", "The screen saver is on the desk; move the mouse."));
        return;
    }
    if let Ok(min) = a.parse::<u64>() {
        let mut t = neo_rt::lang::Txt::new();
        let mut b = [0u8; 20];
        t.push(crate::number_text(min.clamp(1, 1440), &mut b));
        keep("saverwait", t.as_str());
        println!("{} {} min", tr("Čuvar ekrana posle", "Screen saver after"), min.clamp(1, 1440));
        return;
    }
    let now = now_text(b"saver");
    println!("{} {}", tr("Čuvar ekrana:", "Screen saver:"), if now.is_empty() { "off" } else { now });
    println!("SAVER STARS|BOING|CLOCK|GLANCE|OFF|TEST|<{}>", tr("minuta", "minutes"));
}

/// GLYPH ON|OFF (step 574): the light strip on the Bar.
pub fn glyph(arg: &str) {
    switch("glyph", arg, ("Svetleća traka:", "Light strip:"), "GLYPH ON|OFF");
}

/// TRUST ON|OFF (step 359): trust colours on the title bars.
pub fn trust(arg: &str) {
    switch("trust", arg, ("Boje poverenja:", "Trust colours:"), "TRUST ON|OFF");
}

/// CONCERT ON|OFF (step 313): the light show while music plays.
pub fn concert(arg: &str) {
    switch("concert", arg, ("Koncert:", "Concert:"), "CONCERT ON|OFF");
}

fn switch(var: &str, arg: &str, (sr, en): (&str, &str), usage: &str) {
    let a = arg.trim();
    if a.eq_ignore_ascii_case("on") || a.eq_ignore_ascii_case("off") {
        let on = a.eq_ignore_ascii_case("on");
        keep(var, if on { "on" } else { "off" });
        println!("{} {}", tr(sr, en), if on { "on" } else { "off" });
        return;
    }
    let mut name = [0u8; 16];
    let n = var.len().min(16);
    name[..n].copy_from_slice(&var.as_bytes()[..n]);
    let now = now_text(&name[..n]);
    println!("{} {}", tr(sr, en), if now.is_empty() { "off" } else { now });
    println!("{}", usage);
}

trait LowerWord {
    fn to_ascii_lowercase_word(&self) -> Option<neo_rt::lang::Txt>;
}
impl LowerWord for str {
    fn to_ascii_lowercase_word(&self) -> Option<neo_rt::lang::Txt> {
        let w = self.split_whitespace().next()?;
        let mut t = neo_rt::lang::Txt::new();
        for c in w.chars() {
            let mut b = [0u8; 4];
            t.push(c.to_ascii_lowercase().encode_utf8(&mut b));
        }
        Some(t)
    }
}
