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
pub const LOOKS: [Look; 18] = [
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
    // Step 998: one strong colour on white, bold and flat, no glass.
    // Inspired by: the Puma Phone look (Sagem and Puma, 2010); no Puma
    // names, logos or pictograms.
    Look {
        number: 17,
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
