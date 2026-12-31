//! What the Hi Fi Sound Box reads its music from (step 1531): the kind of
//! a file by its name and what is in it, and the decoders of FLAC, Ogg
//! Vorbis and Opus with the file they read.

use neo_rt::Handle;
use neo_wave::flac::Flac;
use neo_wave::input::{Info, Source};
use neo_wave::ogg::{self, Pages};
use neo_wave::opus::Opus;
use neo_wave::vorbis::Vorbis;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Wav,
    Mp3,
    Flac,
    Vorbis,
    Opus,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Wav => "WAV",
            Kind::Mp3 => "MP3",
            Kind::Flac => "FLAC",
            Kind::Vorbis => "OGG",
            Kind::Opus => "OPUS",
        }
    }
}

/// The kind by the file's ending (an .ogg may still turn out to be Opus).
pub fn kind_of(name: &str) -> Option<Kind> {
    if neo_wave::mp3::is_mp3(name) {
        return Some(Kind::Mp3);
    }
    let e = name.rsplit_once('.')?.1;
    let is = |w: &str| e.eq_ignore_ascii_case(w);
    match () {
        _ if is("wav") => Some(Kind::Wav),
        _ if is("flac") => Some(Kind::Flac),
        _ if is("ogg") || is("oga") => Some(Kind::Vorbis),
        _ if is("opus") => Some(Kind::Opus),
        _ => None,
    }
}

/// An open file as the decoders read it.
struct File(Handle);

impl Source for File {
    fn read(&mut self, at: u64, buf: &mut [u8]) -> usize {
        neo_rt::read(self.0, buf, at).unwrap_or(0)
    }
}

/// The window's own decoders: one track plays at a time.
static mut FLAC: Flac = Flac::new();
static mut VORBIS: Vorbis = Vorbis::new();
static mut OPUS: Opus = Opus::new();
static mut PAGES: Pages = Pages::new();

/// What a file is and how long; the tracks of a FLAC file's cue sheet
/// (number and first frame) go to `cue`.
pub fn look(kind: Kind, f: Handle, mut cue: impl FnMut(u8, u64)) -> Option<(Kind, Info)> {
    let len = neo_rt::file_size(f).unwrap_or(0);
    // Safe: one command at a time; a list is made before anything plays.
    unsafe {
        if kind == Kind::Flac {
            let d = &mut *core::ptr::addr_of_mut!(FLAC);
            let i = d.open(&mut File(f), len)?;
            for &(n, at) in d.cues[..d.ncues].iter() {
                cue(n, at);
            }
            return Some((kind, i));
        }
        let (opus, i) = ogg::look(&mut *core::ptr::addr_of_mut!(PAGES), &mut File(f), len)?;
        Some((if opus { Kind::Opus } else { Kind::Vorbis }, i))
    }
}

/// A FLAC, Vorbis or Opus file being played.
pub struct Tape {
    kind: Kind,
    pub info: Info,
    /// Frames until the track's end (a part of the file, or all of it).
    left: u64,
}

impl Tape {
    /// Opens `f` at `from` ms; `most` ms are played (0: to the end).
    pub fn open(kind: Kind, f: Handle, from: u64, most: u64) -> Option<Tape> {
        let len = neo_rt::file_size(f).unwrap_or(0);
        let s = &mut File(f);
        // Safe: as in `look`.
        let info = unsafe {
            match kind {
                Kind::Flac => (*core::ptr::addr_of_mut!(FLAC)).open(s, len)?,
                Kind::Opus => (*core::ptr::addr_of_mut!(OPUS)).open(s, len)?,
                _ => (*core::ptr::addr_of_mut!(VORBIS)).open(s, len)?,
            }
        };
        let frames = |ms: u64| ms * info.rate as u64 / 1000;
        if from > 0 {
            let to = frames(from);
            unsafe {
                match kind {
                    Kind::Flac => (*core::ptr::addr_of_mut!(FLAC)).seek(s, to),
                    Kind::Opus => (*core::ptr::addr_of_mut!(OPUS)).seek(s, to),
                    _ => (*core::ptr::addr_of_mut!(VORBIS)).seek(s, to),
                }
            }
        }
        // To the frame: the next track of a cue sheet starts where this
        // one ends.
        let left = if most > 0 { frames(from + most) - frames(from) } else { u64::MAX };
        Some(Tape { kind, info, left })
    }

    /// The next frames; 0 at the end.
    pub fn frames(&mut self, f: Handle, out: &mut [[i32; 2]]) -> usize {
        let n = (out.len() as u64).min(self.left) as usize;
        let (s, out) = (&mut File(f), &mut out[..n]);
        // Safe: as in `look`.
        let n = unsafe {
            match self.kind {
                Kind::Flac => (*core::ptr::addr_of_mut!(FLAC)).frames(s, out),
                Kind::Opus => (*core::ptr::addr_of_mut!(OPUS)).frames(s, out),
                _ => (*core::ptr::addr_of_mut!(VORBIS)).frames(s, out),
            }
        };
        self.left -= n as u64;
        n
    }
}
