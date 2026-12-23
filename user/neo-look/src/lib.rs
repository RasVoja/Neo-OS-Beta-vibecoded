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
pub const LOOKS: [Look; 9] = [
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
    // Step 998: one strong colour on white, bold and flat, no glass.
    // Inspired by: the Puma Phone look (Sagem and Puma, 2010); no Puma
    // names, logos or pictograms.
    Look {
        number: 8,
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
