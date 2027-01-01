//! neo-look.library (alias theme.library): the looks of Neo through one
//! API (step 862, docs/WIZARDS.md). Each look's number, name, the words
//! that choose it, its colours, its resident, its progress bar and its
//! theme sounds; and which effects each GPU class gets. The desk draws
//! with these colours, Neo DOS chooses looks with these words, and the
//! Theme SDK (1.1) will sit on it.
//!
//! Library-shaped (option C): a static crate now, `LIBS:neo-look.library`
//! after Genode. No state, no memory allocator.
//!
//! Inspired by: MUI Prefs (Stefan Stuntz, Amiga, 1993), Kaleidoscope
//! (Arlo Rose and Greg Landweber, Mac OS, 1997).

#![no_std]

pub mod colours;
pub mod contrast;
pub mod fonts;

pub const NAME: &str = "neo-look.library";
pub const ALIAS: &str = "theme.library";
pub const VERSION: &str = "0.1";

/// The colours every look has (0xRRGGBB).
#[derive(Clone, Copy, Debug)]
pub struct Colours {
    pub wall_top: u32,
    pub wall_bottom: u32,
    pub window: u32,
    pub page: u32,
    pub ink: u32,
    pub muted: u32,
    pub line: u32,
    pub accent: u32,
}

/// One look.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The number the desk knows it by.
    pub number: u64,
    pub name: &'static str,
    /// The word `SETENV look` takes, and others that choose it.
    pub word: &'static str,
    pub aliases: &'static str,
    pub colours: Colours,
    /// Who lives on the Bar in this look.
    pub resident: &'static str,
    /// The progress bar's style: (Serbian, English).
    pub progress: (&'static str, &'static str),
    /// The theme sound set (power on and notification): chip, crystal, wood.
    pub sounds: &'static str,
}

/// Every look, in the chooser's order.
pub const LOOKS: [Look; 33] = [
    Look {
        number: 0,
        name: "Neo Silver",
        word: "silver",
        aliases: "silver,neo,platinum",
        colours: Colours {
            wall_top: 0x5A8086,
            wall_bottom: 0x1C3236,
            window: 0xECECEA,
            page: 0xFFFFFF,
            ink: 0x1B2125,
            muted: 0x56616A,
            line: 0x9AA19C,
            accent: 0x0D6F78,
        },
        resident: "Dijana",
        progress: ("Neo traka (platinasta kugla)", "Neo bar (platinum ball)"),
        sounds: "crystal",
    },
    Look {
        number: 1,
        name: "ICE Look",
        word: "ice",
        aliases: "ice,ql,icelook,ice4,mode4",
        colours: Colours {
            wall_top: 0x000000,
            wall_bottom: 0x000000,
            window: 0x00B000,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x303030,
            line: 0xD00000,
            accent: 0xD00000,
        },
        resident: "Dijana (ICE)",
        progress: ("QL blokovi", "QL blocks"),
        sounds: "chip",
    },
    Look {
        number: 3,
        name: "ICE 8",
        word: "ice8",
        aliases: "ice8,ql8,mode8,ice 8",
        colours: Colours {
            wall_top: 0x0000B0,
            wall_bottom: 0x000040,
            window: 0x00C8C8,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x303030,
            line: 0xC800C8,
            accent: 0xD00000,
        },
        resident: "Dijana (ICE)",
        progress: ("QL blokovi u 8 boja", "QL blocks in 8 colours"),
        sounds: "chip",
    },
    Look {
        number: 2,
        name: "Roots",
        word: "roots",
        aliases: "roots,rasta,reggae",
        colours: Colours {
            wall_top: 0x3A2616,
            wall_bottom: 0x141414,
            window: 0xF4E9D2,
            page: 0xFFFBF2,
            ink: 0x141414,
            muted: 0x5A4632,
            line: 0x7A4E2D,
            accent: 0x1E8C3A,
        },
        resident: "Dijana (Roots)",
        progress: ("Crveno-žuto-zelena traka", "Red, gold and green bar"),
        sounds: "wood",
    },
    Look {
        number: 4,
        name: "Grey Office",
        word: "office",
        aliases: "office,greyoffice,grey,nt,sivakancelarija",
        colours: Colours {
            wall_top: 0x008080,
            wall_bottom: 0x006A6A,
            window: 0xC0C0C0,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x404040,
            line: 0x404040,
            accent: 0x000080,
        },
        resident: "Dijana",
        progress: ("Plavi blokovi", "Blue blocks"),
        sounds: "crystal",
    },
    Look {
        number: 5,
        name: "Clear Grey",
        word: "mate",
        aliases: "mate,cleargrey,clear,cistosivo",
        colours: Colours {
            wall_top: 0x5E7A5A,
            wall_bottom: 0x2E3D2C,
            window: 0xEDECEB,
            page: 0xFFFFFF,
            ink: 0x2E3436,
            muted: 0x555753,
            line: 0x9D9C9B,
            accent: 0x6A8F5C,
        },
        resident: "Dijana",
        progress: ("Zelena traka", "Green bar"),
        sounds: "crystal",
    },
    Look {
        number: 6,
        name: "Ja volim Srbiju (I love Serbia)",
        word: "srbija",
        aliases: "srbija,jvs,javolimsrbiju,serbia,србија",
        colours: Colours {
            wall_top: 0x7FA34A,
            wall_bottom: 0x2F4A1C,
            window: 0xF3EBD8,
            page: 0xFFFDF6,
            ink: 0x2A1A10,
            muted: 0x6A5040,
            line: 0x6B4226,
            accent: 0xB22222,
        },
        resident: "Dijana (opanci)",
        progress: ("Pljuckavica (traka sa ražnjem)", "The spit bar"),
        sounds: "wood",
    },
    Look {
        number: 7,
        name: "High contrast",
        word: "contrast",
        aliases: "contrast,kontrast,highcontrast,hc",
        colours: Colours {
            wall_top: 0x000000,
            wall_bottom: 0x000000,
            window: 0xFFFFFF,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x000000,
            line: 0x000000,
            accent: 0x0000B4,
        },
        resident: "Dijana",
        progress: ("Crno-bela traka", "Black and white bar"),
        sounds: "chip",
    },
    // Steps 304 to 308, 285 and 316 (23 December 2026): nine more looks.
    Look {
        number: 8,
        name: "Ambient",
        word: "ambient",
        aliases: "ambient,morphos,mos",
        colours: Colours {
            wall_top: 0x5A7FB5,
            wall_bottom: 0x1E3459,
            window: 0xE6EAF0,
            page: 0xFFFFFF,
            ink: 0x1A1F2B,
            muted: 0x5A6475,
            line: 0x8C99AD,
            accent: 0x3A6FC4,
        },
        resident: "Dijana",
        progress: ("Plavi prelaz", "Blue gradient"),
        sounds: "crystal",
    },
    Look {
        number: 9,
        name: "AmigaOS 4",
        word: "os4",
        aliases: "os4,amigaos4,reaction,amigaos 4",
        colours: Colours {
            wall_top: 0x2F3D52,
            wall_bottom: 0x0E1520,
            window: 0xD9DCE1,
            page: 0xFFFFFF,
            ink: 0x15191F,
            muted: 0x4E5866,
            line: 0x6C7889,
            accent: 0x2C5D9E,
        },
        resident: "Dijana",
        progress: ("Reaction traka", "Reaction bar"),
        sounds: "crystal",
    },
    Look {
        number: 10,
        name: "Workbench",
        word: "workbench",
        aliases: "workbench,wb,wb31,amiga",
        colours: Colours {
            wall_top: 0xAAAAAA,
            wall_bottom: 0x959595,
            window: 0xAAAAAA,
            page: 0xC4C4C4,
            ink: 0x000000,
            muted: 0x303030,
            line: 0x000000,
            accent: 0x6688BB,
        },
        resident: "Dijana",
        progress: ("Plavo-siva traka", "Blue and grey bar"),
        sounds: "chip",
    },
    Look {
        number: 11,
        name: "AROS",
        word: "aros",
        aliases: "aros,zune,icaros",
        colours: Colours {
            wall_top: 0x4A6A9A,
            wall_bottom: 0x22355A,
            window: 0xD2D2D2,
            page: 0xF2F2F2,
            ink: 0x101010,
            muted: 0x404040,
            line: 0x505050,
            accent: 0x3D6CB0,
        },
        resident: "Dijana",
        progress: ("Zune traka", "Zune bar"),
        sounds: "chip",
    },
    Look {
        number: 12,
        name: "Gold Cabinet",
        word: "gold",
        aliases: "gold,goldcabinet,zlatni,zlatniormaric,neogeo",
        colours: Colours {
            wall_top: 0x2A200C,
            wall_bottom: 0x000000,
            window: 0x1C1C1C,
            page: 0x26221A,
            ink: 0xF2D27A,
            muted: 0xB89F5E,
            line: 0xC9A227,
            accent: 0xFFD34D,
        },
        resident: "Dijana",
        progress: ("Zlatni novčići", "Gold coins"),
        sounds: "chip",
    },
    Look {
        number: 13,
        name: "GEOS",
        word: "geos",
        aliases: "geos,geos64,c64,berkeley",
        colours: Colours {
            wall_top: 0x6C5EB5,
            wall_bottom: 0x352879,
            window: 0xFFFFFF,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x352879,
            line: 0x000000,
            accent: 0x352879,
        },
        resident: "Dijana",
        progress: ("Crno-bela traka", "Black and white bar"),
        sounds: "chip",
    },
    Look {
        number: 14,
        name: "Spectrum",
        word: "spectrum",
        aliases: "spectrum,zx,speccy,zx128,spektrum",
        colours: Colours {
            wall_top: 0xD7D7D7,
            wall_bottom: 0xD7D7D7,
            window: 0xD7D7D7,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x0000D7,
            line: 0x000000,
            accent: 0x0000D7,
        },
        resident: "Dijana",
        progress: ("Pruge učitavanja", "Loading stripes"),
        sounds: "chip",
    },
    Look {
        number: 15,
        name: "SymbOS",
        word: "symbos",
        aliases: "symbos,cpc,amstrad",
        colours: Colours {
            wall_top: 0x000080,
            wall_bottom: 0x000080,
            window: 0xC0C0C0,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x404040,
            line: 0x000000,
            accent: 0xFF8000,
        },
        resident: "Dijana",
        progress: ("Plavi blokovi", "Blue blocks"),
        sounds: "chip",
    },
    Look {
        number: 16,
        name: "Grey Office 2000",
        word: "office2000",
        aliases: "office2000,win2000,w2k,2000",
        colours: Colours {
            wall_top: 0x3A6EA5,
            wall_bottom: 0x3A6EA5,
            window: 0xD4D0C8,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x404040,
            line: 0x404040,
            accent: 0x0A246A,
        },
        resident: "Dijana",
        progress: ("Plavi prelaz", "Blue gradient"),
        sounds: "crystal",
    },
    Look {
        number: 17,
        name: "Glass",
        word: "glass",
        aliases: "glass,aero,vista,win7",
        colours: Colours {
            wall_top: 0x2E6E9E,
            wall_bottom: 0x0B2A4A,
            window: 0xF0F4F8,
            page: 0xFFFFFF,
            ink: 0x101820,
            muted: 0x50607A,
            line: 0x7A9AB8,
            accent: 0x2A7FD0,
        },
        resident: "Dijana",
        progress: ("Zelena traka koja teče", "Flowing green bar"),
        sounds: "crystal",
    },
    Look {
        number: 18,
        name: "Retro Window",
        word: "retro",
        aliases: "retro,retrowindow,win31,win95,winme",
        colours: Colours {
            wall_top: 0x008080,
            wall_bottom: 0x008080,
            window: 0xC0C0C0,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x808080,
            line: 0x000000,
            accent: 0x000080,
        },
        resident: "Dijana",
        progress: ("Plavi blokovi", "Blue blocks"),
        sounds: "chip",
    },
    Look {
        number: 19,
        name: "Soft Dock",
        word: "softdock",
        aliases: "softdock,dock,zorin,ubuntu",
        colours: Colours {
            wall_top: 0x15A6F0,
            wall_bottom: 0x0B3F6B,
            window: 0xF6F6F6,
            page: 0xFFFFFF,
            ink: 0x2E3436,
            muted: 0x6E7579,
            line: 0xC8CDD2,
            accent: 0x15A6F0,
        },
        resident: "Dijana",
        progress: ("Meka traka sa zaobljenim krajevima", "Soft bar with round ends"),
        sounds: "crystal",
    },
    Look {
        number: 20,
        name: "Frost",
        word: "frost",
        aliases: "frost,deepin,dde",
        colours: Colours {
            wall_top: 0x1E2A44,
            wall_bottom: 0x5A3C6E,
            window: 0x26303E,
            page: 0x1A2130,
            ink: 0xE8EEF5,
            muted: 0x9AA8BA,
            line: 0x3A4658,
            accent: 0x2CA7F8,
        },
        resident: "Dijana",
        progress: ("Plava traka koja svetli", "Glowing blue bar"),
        sounds: "crystal",
    },
    Look {
        number: 21,
        name: "GEM Look",
        word: "gem",
        aliases: "gem,tos,atari,atarist",
        colours: Colours {
            wall_top: 0x00A000,
            wall_bottom: 0x00A000,
            window: 0xFFFFFF,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x555555,
            line: 0x000000,
            accent: 0x000000,
        },
        resident: "Dijana",
        progress: ("Crni blokovi na belom", "Black blocks on white"),
        sounds: "chip",
    },
    Look {
        number: 22,
        name: "MiNT Look",
        word: "mint",
        aliases: "mint,freemint,xaaes,naes,falcon",
        colours: Colours {
            wall_top: 0x5A7A8C,
            wall_bottom: 0x2C4656,
            window: 0xC0C0C0,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x606060,
            line: 0x404040,
            accent: 0x0000A0,
        },
        resident: "Dijana",
        progress: ("Plava traka sa 3D ivicom", "Blue bar with a 3D edge"),
        sounds: "chip",
    },
    Look {
        number: 23,
        name: "Press Desk",
        word: "pressdesk",
        aliases: "pressdesk,press,calamus,dtp",
        colours: Colours {
            wall_top: 0x8A8A8A,
            wall_bottom: 0x7A7A7A,
            window: 0xFFFFFF,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x707070,
            line: 0x202020,
            accent: 0x0060A0,
        },
        resident: "Dijana",
        progress: ("Tanka linija sa milimetrima", "Thin line with millimetres"),
        sounds: "wood",
    },
    Look {
        number: 24,
        name: "Lilac Pad",
        word: "lilac",
        aliases: "lilac,lilacpad,snes,superfamicom",
        colours: Colours {
            wall_top: 0xC8B8E8,
            wall_bottom: 0x7A6AA8,
            window: 0xE6E4EA,
            page: 0xFFFFFF,
            ink: 0x2A2440,
            muted: 0x6A6480,
            line: 0xA49CC0,
            accent: 0x6A4FB0,
        },
        resident: "Dijana",
        progress: ("Četiri obojena dugmeta", "Four coloured buttons"),
        sounds: "chip",
    },
    Look {
        number: 25,
        name: "Turbo Black",
        word: "turbo",
        aliases: "turbo,turboblack,sega,megadrive,genesis,sms",
        colours: Colours {
            wall_top: 0x000000,
            wall_bottom: 0x000000,
            window: 0x202020,
            page: 0x101010,
            ink: 0xF0F0F0,
            muted: 0x909090,
            line: 0x606060,
            accent: 0xE00000,
        },
        resident: "Dijana",
        progress: ("Crvena mreža (8-bit), hrom (16-bit)", "Red grid (8-bit), chrome (16-bit)"),
        sounds: "chip",
    },
    Look {
        number: 26,
        name: "Night Cat",
        word: "nightcat",
        aliases: "nightcat,jaguar",
        colours: Colours {
            wall_top: 0x0A0A0A,
            wall_bottom: 0x301010,
            window: 0x2A2A2A,
            page: 0x121212,
            ink: 0xF0E6E0,
            muted: 0xA09088,
            line: 0x5A3A30,
            accent: 0xFF5A1E,
        },
        resident: "Dijana",
        progress: ("Narandžasta traka sa svetlom", "Orange bar with a glow"),
        sounds: "chip",
    },
    // Step 998: one strong colour on white, bold and flat, no glass.
    // Inspired by: the Puma Phone look (Sagem and Puma, 2010); no Puma
    // names, logos or pictograms.
    Look {
        number: 27,
        name: "Starke",
        word: "starke",
        aliases: "starke,strong,jako,jaka",
        colours: Colours {
            wall_top: 0xFFFFFF,
            wall_bottom: 0xEDEDED,
            window: 0xFFFFFF,
            page: 0xFFFFFF,
            ink: 0x111111,
            muted: 0x4A4A4A,
            line: 0x111111,
            accent: 0xD0021B,
        },
        resident: "Dijana",
        progress: ("Puna crvena traka", "A solid red bar"),
        sounds: "chip",
    },
    // Step 1358 (first part): flat light panels, rounded corners, a light
    // glass title, the familiar blue of Windows 10 and 11, drawn for Neo.
    // Inspired by: AnduinOS 2.0 (Anduin Xue, Ubuntu based, 2026), Windows
    // 11 Fluent (Microsoft, 2021); no Microsoft names, logos or icons.
    Look {
        number: 28,
        name: "Bright Pane",
        word: "bright",
        aliases: "bright,brightpane,pane,svetlo,svetlookno,okno",
        colours: Colours {
            wall_top: 0xDCE8F5,
            wall_bottom: 0x9EBEDF,
            window: 0xF3F3F3,
            page: 0xFFFFFF,
            ink: 0x1B1B1B,
            muted: 0x5F5F5F,
            line: 0xD0D0D0,
            accent: 0x0067C0,
        },
        resident: "Dijana",
        progress: ("Tanka plava traka", "A thin blue bar"),
        sounds: "chip",
    },
    // Step 1012 (C1, docs/CLASSIC-MAC.md), first part: First Desk, one bit
    // black on white, a grey stipple desk, striped title bars with the name
    // on a white gap, the close box on the left, square corners and the
    // heavy "Neo System" font. Neo's own drawing and font; no Apple names,
    // fonts, icons or artwork. Inspired by: Lisa Office System (Apple,
    // 1983), System 1 to 7 (Apple, 1984 to 1991).
    Look {
        number: 29,
        name: "First Desk",
        word: "firstdesk",
        aliases: "firstdesk,first,classic,desk1984,prvisto,klasik",
        colours: Colours {
            wall_top: 0xFFFFFF,
            wall_bottom: 0x000000,
            window: 0xFFFFFF,
            page: 0xFFFFFF,
            ink: 0x000000,
            muted: 0x555555,
            line: 0x000000,
            accent: 0x000000,
        },
        resident: "Dijana",
        progress: ("Crno-bela traka sa prugama", "A black and white striped bar"),
        sounds: "chip",
    },
    // Step 1408 (first part): Candy, SR Ratluk: glossy gel title bars and
    // buttons, round title buttons, soft pinstripes on the desk, rounded
    // windows, in rose and pistachio, the colours of the sweet. Drawn by
    // the processor, no 3D driver. Inspired by: the unfinished "Candy"
    // style of Windows XP (Microsoft, 2001); Aqua (Apple, 2000) only as an
    // idea, nothing copied.
    Look {
        number: 30,
        name: "Candy",
        word: "candy",
        aliases: "candy,ratluk,gel,bombona,slatko",
        colours: Colours {
            wall_top: 0xF7DCE5,
            wall_bottom: 0xCFE6C3,
            window: 0xFBF6F7,
            page: 0xFFFFFF,
            ink: 0x3B2630,
            muted: 0x7D6872,
            line: 0xDDB6C4,
            accent: 0xD6336C,
        },
        resident: "Dijana",
        progress: ("Sjajna ružičasta traka", "A glossy rose bar"),
        sounds: "chip",
    },
    // Step 1409 (first part): Night Neon, SR Noćni neon: a dark desk,
    // windows outlined in pink, cyan, purple and orange neon, round neon
    // title buttons, a skyline of neon signs at the bottom of the desk, as
    // the old signs of Terazije and Knez Mihailova at night. Our own
    // drawing. Inspired by: Candy Icons and Sweet-Dark (Linux desktops,
    // 2019).
    Look {
        number: 31,
        name: "Night Neon",
        word: "neon",
        aliases: "neon,nightneon,nocnineon,noćnineon,terazije",
        colours: Colours {
            wall_top: 0x1A0E33,
            wall_bottom: 0x05030C,
            window: 0x15111E,
            page: 0x0D0A15,
            ink: 0xF2E9FF,
            muted: 0x9C8FB5,
            line: 0x3A2E55,
            accent: 0xFF2E88,
        },
        resident: "Dijana",
        progress: ("Svetleća ružičasta traka", "A glowing pink bar"),
        sounds: "chip",
    },
    // Step 1410 (first part): Kids Soft, SR Meko za decu: a sky to meadow
    // desk with soft bubbles, sunny title bars, big round title buttons
    // with plain signs, rounded windows and buttons, no small grey parts.
    // The Kids profile (1.1) will pick it by itself; today it is a look
    // like the others. Inspired by: Android 4.4 KitKat (Google, 2013) and
    // CandyOS (2024).
    Look {
        number: 32,
        name: "Kids Soft",
        word: "kidsoft",
        aliases: "kidsoft,kids,kidssoft,meko,mekozadecu,deca,decje",
        colours: Colours {
            wall_top: 0xBFE6FF,
            wall_bottom: 0xC9F2C7,
            window: 0xFFFFFF,
            page: 0xFFFFFF,
            ink: 0x24324A,
            muted: 0x5E6E86,
            line: 0xA9C7E8,
            accent: 0xFF7A59,
        },
        resident: "Dijana",
        progress: ("Debela narandžasta traka", "A thick orange bar"),
        sounds: "chip",
    },
];

/// The look by number (Neo Silver when unknown).
pub fn by_number(n: u64) -> &'static Look {
    LOOKS.iter().find(|l| l.number == n).unwrap_or(&LOOKS[0])
}

/// The look a word chooses (`SETENV look roots`), if any.
pub fn by_word(word: &str) -> Option<&'static Look> {
    let w = word.trim();
    LOOKS.iter().find(|l| l.aliases.split(',').any(|a| a.eq_ignore_ascii_case(w)))
}

/// The look's number for a word, 0 (Neo Silver) when unknown.
pub fn number(word: &str) -> u64 {
    by_word(word).map_or(0, |l| l.number)
}

/// The number, name and word of every look, as the chooser lists them.
pub const fn choice(i: usize) -> (u64, &'static str, &'static str) {
    (LOOKS[i].number, LOOKS[i].name, LOOKS[i].word)
}

/// The effects a GPU class gets by default (docs/EFFECTS, steps 425 to
/// 435): class 0 (the processor draws) Off, 1 Calm, 2 and 3 Full.
pub fn effects_for_class(class: u64) -> &'static str {
    match class {
        0 => "off",
        1 => "calm",
        _ => "full",
    }
}

/// A colour as #RRGGBB text.
pub fn hex(c: u32, out: &mut [u8; 7]) -> &str {
    const D: &[u8; 16] = b"0123456789ABCDEF";
    out[0] = b'#';
    for k in 0..6 {
        out[1 + k] = D[((c >> (20 - 4 * k)) & 0xF) as usize];
    }
    core::str::from_utf8(out).unwrap_or("#000000")
}

/// The OS and console time machine (step 440): each look with the year of
/// the system it remembers, oldest first. `ERA <year>` and View › *Time
/// machine* pick the look of that year; every function stays, only the
/// look changes. Inspired by: Kaleidoscope schemes (Mac OS, 1990s) and
/// the era picker of retro game collections.
pub const ERAS: [(u16, u64); 25] = [
    (1982, 14),
    (1984, 1),
    (1984, 3),
    (1984, 29),
    (1985, 21),
    (1985, 25),
    (1986, 13),
    (1987, 23),
    (1990, 12),
    (1990, 24),
    (1992, 18),
    (1993, 26),
    (1994, 10),
    (1996, 4),
    (1998, 22),
    (2000, 16),
    (2002, 11),
    (2004, 8),
    (2006, 15),
    (2007, 17),
    (2008, 9),
    (2011, 5),
    (2015, 20),
    (2017, 19),
    (2026, 0),
];

/// The look of a year: the newest era not after it (the oldest before
/// 1982).
pub fn era(year: u16) -> u64 {
    ERAS.iter().rev().find(|e| e.0 <= year).map_or(ERAS[0].1, |e| e.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_finds_its_look() {
        for n in 0..LOOKS.len() as u64 {
            assert_eq!(LOOKS.iter().filter(|l| l.number == n).count(), 1, "look {}", n);
        }
        for l in LOOKS.iter() {
            assert_eq!(number(l.word), l.number, "{}", l.word);
        }
    }

    #[test]
    fn eras_pick_the_year() {
        assert_eq!(era(1970), 14);
        assert_eq!(era(1984), 29);
        assert_eq!(era(1985), 25);
        assert_eq!(era(1991), 24);
        assert_eq!(era(2009), 9);
        assert_eq!(era(2030), 0);
        assert!(ERAS.windows(2).all(|w| w[0].0 <= w[1].0));
    }
}
