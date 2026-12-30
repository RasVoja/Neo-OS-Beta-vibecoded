//! Datatypes, first slice (step 226, docs/LOOK-AND-KIT.md K3): what a file
//! is, from its first bytes (not its name, though the name helps when the
//! bytes say nothing), and the icon it gets: a picture shows itself (its
//! thumbnail, step 302), a text its first lines, a program the Neo DOS
//! icon, and the rest the icon of their kind. The bytes are read and the
//! thumbnail made in the program that asks (Neo DOS, the Drawer), never
//! in the desk or the kernel: a broken file can only stop that program,
//! which is the sandbox of this slice.
//!
//! Inspired by: Amiga datatypes (AmigaOS 3.0, 1992), the BeOS MIME
//! sniffer (1998), file(1) and its magic numbers (Unix, 1973), Enhancer's
//! thumbnail icons (AmigaOS 4, 2010s).

/// A kind of file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// QOI (what `GRAB` saves): its thumbnail is the icon.
    PictureQoi,
    /// PNG, JPEG, GIF, BMP: a picture icon (their decoders come later).
    Picture,
    Text,
    /// A Neo program (ELF).
    Program,
    /// A Neo DOS script (text that starts with `;` or a known command).
    Script,
    Pdf,
    /// ZIP and what is built on it (ODT, DOCX, EPUB).
    Archive,
    DiskImage,
    Sound,
    Font,
    /// The system's SHA-256 list and other lists of sums.
    Sums,
    Unknown,
}

impl Kind {
    /// The kind's name, Serbian and English.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Kind::PictureQoi => ("slika (QOI)", "picture (QOI)"),
            Kind::Picture => ("slika", "picture"),
            Kind::Text => ("tekst", "text"),
            Kind::Program => ("Neo program", "Neo program"),
            Kind::Script => ("skripta", "script"),
            Kind::Pdf => ("PDF dokument", "PDF document"),
            Kind::Archive => ("arhiva (ZIP, ODT, DOCX)", "archive (ZIP, ODT, DOCX)"),
            Kind::DiskImage => ("slika diska", "disk image"),
            Kind::Sound => ("zvuk", "sound"),
            Kind::Font => ("font", "font"),
            Kind::Sums => ("spisak zbirova", "list of sums"),
            Kind::Unknown => ("nepoznato", "unknown"),
        }
    }

    /// The icon of `icons::SET` the kind uses when it has no picture of
    /// its own (step 1436: one per file type).
    pub fn icon(self) -> usize {
        match self {
            Kind::Program => 20,
            Kind::Script => 18,
            Kind::Picture | Kind::PictureQoi => 14,
            Kind::Sound => 15,
            Kind::Pdf => 23,
            Kind::Archive => 17,
            Kind::DiskImage => 33,
            Kind::Font => 21,
            Kind::Sums => 7,
            Kind::Text => 2,
            Kind::Unknown => 25,
        }
    }

    /// A colour that tells the kind apart on its document icon.
    pub fn tint(self) -> u32 {
        match self {
            Kind::PictureQoi | Kind::Picture => 0x2E8B57,
            Kind::Pdf => 0xB03A2E,
            Kind::Archive => 0x8E6C2A,
            Kind::Sound => 0x6A4C9C,
            Kind::Font => 0x2B5F8E,
            Kind::Script => 0x0D6F78,
            _ => 0x707070,
        }
    }
}

fn ends(name: &str, ext: &str) -> bool {
    name.len() > ext.len() && name[name.len() - ext.len()..].eq_ignore_ascii_case(ext)
}

/// What `head` (the first bytes, 512 are enough) of a file named `name` is.
pub fn sniff(name: &str, head: &[u8]) -> Kind {
    let starts = |m: &[u8]| head.len() >= m.len() && &head[..m.len()] == m;
    if starts(b"qoif") {
        return Kind::PictureQoi;
    }
    if starts(b"\x89PNG") || starts(b"\xFF\xD8\xFF") || starts(b"GIF8") || starts(b"BM") {
        return Kind::Picture;
    }
    if starts(b"\x7FELF") {
        return Kind::Program;
    }
    if starts(b"%PDF") {
        return Kind::Pdf;
    }
    if starts(b"PK\x03\x04") {
        return Kind::Archive;
    }
    if starts(b"RIFF") && head.get(8..12) == Some(b"WAVE") || starts(b"fLaC") || starts(b"OggS") || starts(b"ID3") {
        return Kind::Sound;
    }
    if starts(b"\x00\x01\x00\x00") || starts(b"OTTO") || starts(b"wOFF") {
        return Kind::Font;
    }
    if ends(name, ".iso") || ends(name, ".img") || ends(name, ".adf") || ends(name, ".hdf") {
        return Kind::DiskImage;
    }
    let text = !head.is_empty() && head.iter().all(|&b| b >= 0x20 || matches!(b, b'\n' | b'\r' | b'\t'));
    if text {
        if ends(name, ".sha256") || name.eq_ignore_ascii_case("SYSTEM.sha256") {
            return Kind::Sums;
        }
        let first = head.split(|&b| b == b'\n').next().unwrap_or(b"");
        if first.first() == Some(&b';') || name.contains("startup") {
            return Kind::Script;
        }
        return Kind::Text;
    }
    Kind::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(sniff("a", b"qoif...."), Kind::PictureQoi);
        assert_eq!(sniff("a", b"\x7FELF\x02"), Kind::Program);
        assert_eq!(sniff("s/startup-sequence", b"; start\n"), Kind::Script);
        assert_eq!(sniff("README", b"Neo Boing\n"), Kind::Text);
        assert_eq!(sniff("SYSTEM.sha256", b"ab  bin/x\n"), Kind::Sums);
        assert_eq!(sniff("x.iso", b"\x00\x00\x01"), Kind::DiskImage);
        assert_eq!(sniff("x", b"\x00\x00\x01"), Kind::Unknown);
    }
}
