//! Neo loader: starts Fortress from UEFI without GRUB.
//!
//! GRUB cannot start Fortress when Secure Boot is on (its shim check only
//! understands signed PE files, and Fortress is an ELF). This program is a
//! signed PE: the shim starts it, it reads `\boot\fortress` and
//! `\boot\bootfs.tar` from the stick, builds the Multiboot2 information
//! Fortress already understands (command line, boot image, memory map,
//! framebuffer, ACPI table), leaves UEFI and jumps to Fortress's 32-bit
//! entry, as GRUB would.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use core::arch::global_asm;
use uefi::boot::{self, AllocateType, MemoryType};
use uefi::fs::FileSystem;
use uefi::mem::memory_map::MemoryMap;
use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::console::text::{Color, Key, ScanCode};
use uefi::table::cfg::{ACPI2_GUID, ACPI_GUID};
use uefi::{cstr16, println};

mod look;

/// The SBAT record: the shim refuses a second stage that has none.
const SBAT_TEXT: &str = "sbat,1,SBAT Version,sbat,1,https://github.com/rhboot/shim/blob/main/SBAT.md\nneo-loader,1,Neo Boing Platinum OS,neo-loader,0.0.1,https://github.com/RasVoja/Neo-OS-Beta-vibecoded\n";

const fn sbat() -> [u8; SBAT_TEXT.len() + 1] {
    let mut out = [0u8; SBAT_TEXT.len() + 1];
    let b = SBAT_TEXT.as_bytes();
    let mut i = 0;
    while i < b.len() {
        out[i] = b[i];
        i += 1;
    }
    out
}

#[link_section = ".sbat"]
#[used]
static SBAT: [u8; SBAT_TEXT.len() + 1] = sbat();

/// The sums the build baked in (step 657).
mod sums {
    include!(concat!(env!("OUT_DIR"), "/sums.rs"));
}

/// SHA-256, the same code as Fortress's SYSCHECK (step 342).
mod sha {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    fn block(h: &mut [u32; 8], b: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = *h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }

    /// The SHA-256 sum of `data` (FIPS 180-4).
    pub fn sha256(data: &[u8]) -> [u8; 32] {
        let mut h: [u32; 8] =
            [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
        let mut chunks = data.chunks_exact(64);
        for c in &mut chunks {
            block(&mut h, c);
        }
        let rest = chunks.remainder();
        let mut tail = [0u8; 128];
        tail[..rest.len()].copy_from_slice(rest);
        tail[rest.len()] = 0x80;
        let n = if rest.len() < 56 { 64 } else { 128 };
        tail[n - 8..n].copy_from_slice(&((data.len() as u64) * 8).to_be_bytes());
        for c in tail[..n].chunks_exact(64) {
            block(&mut h, c);
        }
        let mut out = [0u8; 32];
        for (i, v) in h.iter().enumerate() {
            out[4 * i..4 * i + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }
}

/// What the loader found about Secure Boot and the files, for Fortress's
/// command line (`neo.sb=on|off|setup`, `neo.signed=ok|none`).
struct Chain {
    secure_boot: &'static str,
    checked: bool,
}

/// The firmware's SecureBoot and SetupMode variables (UEFI 2.3.1, 2011).
fn secure_boot_state() -> &'static str {
    use uefi::runtime::{self, VariableVendor};
    let mut b = [0u8; 4];
    let on = runtime::get_variable(cstr16!("SecureBoot"), &VariableVendor::GLOBAL_VARIABLE, &mut b)
        .is_ok_and(|(d, _)| d.first() == Some(&1));
    let mut b = [0u8; 4];
    let setup = runtime::get_variable(cstr16!("SetupMode"), &VariableVendor::GLOBAL_VARIABLE, &mut b)
        .is_ok_and(|(d, _)| d.first() == Some(&1));
    if on {
        "on"
    } else if setup {
        "setup"
    } else {
        "off"
    }
}

/// Checks a file against the sum baked into the signed loader. None: no
/// sum was baked in (a build without the Secure Boot script).
fn check(name: &str, data: &[u8], want: Option<[u8; 32]>) -> Result<bool, &'static str> {
    let Some(want) = want else { return Ok(false) };
    if sha::sha256(data) == want {
        println!("Neo loader: {} matches its SHA-256 in the signed loader.", name);
        Ok(true)
    } else {
        println!("Neo loader: {} does NOT match its SHA-256 in the signed loader.", name);
        Err("a file on the stick was changed after it was signed; Fortress is not started (write the stick again)")
    }
}

const PAGE: usize = 4096;
/// Fortress boots with the first GiB identity mapped, so everything it is
/// given has to be in it.
const LOW: u64 = 0x3FFF_FFFF;

// 32-bit code, copied below 4 GiB and entered in compatibility mode: paging
// and long mode off, then Fortress's entry with %eax = the Multiboot2 magic,
// %ebx = the information (set by the caller), %edi = the entry.
global_asm!(
    ".section .text",
    ".code32",
    ".global neo_tramp_start",
    ".global neo_tramp_end",
    "neo_tramp_start:",
    "mov $0x10, %ax",
    "mov %ax, %ds",
    "mov %ax, %es",
    "mov %ax, %fs",
    "mov %ax, %gs",
    "mov %ax, %ss",
    "mov %cr0, %eax",
    "and $0x7FFFFFFF, %eax",
    "mov %eax, %cr0",
    "mov $0xC0000080, %ecx",
    "rdmsr",
    "and $0xFFFFFEFF, %eax",
    "wrmsr",
    "mov %cr4, %eax",
    "and $0xFFFFFFDF, %eax",
    "mov %eax, %cr4",
    "mov $0x36d76289, %eax",
    "jmp *%edi",
    "neo_tramp_end:",
    ".code64",
    options(att_syntax)
);

extern "C" {
    static neo_tramp_start: u8;
    static neo_tramp_end: u8;
}

fn pages(bytes: usize) -> usize {
    bytes.div_ceil(PAGE)
}

/// Memory for `bytes`, below 1 GiB, zeroed.
fn low_alloc(bytes: usize) -> Result<*mut u8, Status> {
    let p = boot::allocate_pages(AllocateType::MaxAddress(LOW), MemoryType::LOADER_DATA, pages(bytes))
        .map_err(|e| e.status())?;
    unsafe { core::ptr::write_bytes(p.as_ptr(), 0, pages(bytes) * PAGE) };
    Ok(p.as_ptr())
}

struct Segment {
    paddr: u64,
    offset: usize,
    filesz: usize,
    memsz: usize,
}

/// The loadable segments and the entry point of a 64-bit x86 ELF.
fn parse_elf(file: &[u8]) -> Option<(u64, Vec<Segment>)> {
    let rd16 = |o: usize| Some(u16::from_le_bytes(file.get(o..o + 2)?.try_into().ok()?) as usize);
    let rd32 = |o: usize| Some(u32::from_le_bytes(file.get(o..o + 4)?.try_into().ok()?));
    let rd64 = |o: usize| Some(u64::from_le_bytes(file.get(o..o + 8)?.try_into().ok()?));
    if file.get(0..4)? != b"\x7fELF" || file[4] != 2 {
        return None;
    }
    let entry = rd64(24)?;
    let phoff = rd64(32)? as usize;
    let phentsize = rd16(54)?;
    let phnum = rd16(56)?;
    let mut out = Vec::new();
    for i in 0..phnum {
        let p = phoff + i * phentsize;
        if rd32(p)? == 1 {
            out.push(Segment {
                paddr: rd64(p + 24)?,
                offset: rd64(p + 8)? as usize,
                filesz: rd64(p + 32)? as usize,
                memsz: rd64(p + 40)? as usize,
            });
        }
    }
    Some((entry, out))
}

/// Puts the segments where they want to be. Returns the entry point.
fn load_kernel(file: &[u8]) -> Result<u64, &'static str> {
    let (entry, segments) = parse_elf(file).ok_or("boot/fortress is not a 64-bit ELF")?;
    let start = segments.iter().map(|s| s.paddr).min().ok_or("no segments")? & !(PAGE as u64 - 1);
    let end = segments.iter().map(|s| s.paddr + s.memsz as u64).max().unwrap_or(0);
    let count = pages((end - start) as usize);
    let at = boot::allocate_pages(AllocateType::Address(start), MemoryType::LOADER_DATA, count)
        .map_err(|_| "the memory Fortress wants (1 MiB) is not free")?;
    unsafe { core::ptr::write_bytes(at.as_ptr(), 0, count * PAGE) };
    for s in &segments {
        let from = file.get(s.offset..s.offset + s.filesz).ok_or("a segment is cut off")?;
        unsafe { core::ptr::copy_nonoverlapping(from.as_ptr(), s.paddr as *mut u8, from.len()) };
    }
    Ok(entry)
}

/// The screen: Full HD if the card has it, else what it is in.
struct Screen {
    addr: u64,
    pitch: u32,
    width: u32,
    height: u32,
    shifts: (u8, u8, u8),
}

fn find_screen() -> Option<Screen> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>().ok()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle).ok()?;
    let want =
        gop.modes().find(|m| m.info().resolution() == (1920, 1080) && m.info().pixel_format() != PixelFormat::BltOnly);
    if let Some(mode) = want {
        let _ = gop.set_mode(&mode);
    }
    let info = gop.current_mode_info();
    let (width, height) = info.resolution();
    let shifts = match info.pixel_format() {
        PixelFormat::Bgr => (16, 8, 0),
        PixelFormat::Rgb => (0, 8, 16),
        _ => return None,
    };
    let mut fb = gop.frame_buffer();
    Some(Screen {
        addr: fb.as_mut_ptr() as u64,
        pitch: (info.stride() * 4) as u32,
        width: width as u32,
        height: height as u32,
        shifts,
    })
}

fn rsdp() -> Option<([u8; 36], usize)> {
    uefi::system::with_config_table(|t| {
        let find = |g| t.iter().find(|e| e.guid == g).map(|e| e.address as *const u8);
        let (p, len) = match (find(ACPI2_GUID), find(ACPI_GUID)) {
            (Some(p), _) => (p, 36),
            (None, Some(p)) => (p, 20),
            _ => return None,
        };
        let mut copy = [0u8; 36];
        unsafe { core::ptr::copy_nonoverlapping(p, copy.as_mut_ptr(), len) };
        Some((copy, len))
    })
}

struct Writer {
    base: *mut u8,
    at: usize,
    cap: usize,
}

impl Writer {
    fn u8(&mut self, v: u8) {
        if self.at < self.cap {
            unsafe { self.base.add(self.at).write(v) };
        }
        self.at += 1;
    }
    fn u16(&mut self, v: u16) {
        v.to_le_bytes().iter().for_each(|&b| self.u8(b));
    }
    fn u32(&mut self, v: u32) {
        v.to_le_bytes().iter().for_each(|&b| self.u8(b));
    }
    fn u64(&mut self, v: u64) {
        v.to_le_bytes().iter().for_each(|&b| self.u8(b));
    }
    fn bytes(&mut self, b: &[u8]) {
        b.iter().for_each(|&x| self.u8(x));
    }
    fn align(&mut self) {
        while self.at % 8 != 0 {
            self.u8(0);
        }
    }
    /// A tag's header; `size` is patched by `end_tag`.
    fn tag(&mut self, kind: u32) -> usize {
        self.align();
        let at = self.at;
        self.u32(kind);
        self.u32(0);
        at
    }
    fn end_tag(&mut self, at: usize) {
        let size = (self.at - at) as u32;
        if at + 8 <= self.cap {
            unsafe { (self.base.add(at + 4) as *mut u32).write_unaligned(size) };
        }
    }
}

/// Memory type for Multiboot2 (1 usable, 2 reserved, 3 ACPI, 4 NVS).
fn mb2_kind(t: MemoryType) -> u32 {
    match t {
        MemoryType::CONVENTIONAL
        | MemoryType::BOOT_SERVICES_CODE
        | MemoryType::BOOT_SERVICES_DATA
        | MemoryType::LOADER_CODE
        | MemoryType::LOADER_DATA => 1,
        MemoryType::ACPI_RECLAIM => 3,
        MemoryType::ACPI_NON_VOLATILE => 4,
        _ => 2,
    }
}

/// Seconds the start menu waits (S-162: 3 was too short to notice).
pub const MENU_SECONDS: u32 = 10;

/// What a start menu entry does.
#[derive(Clone, Copy, PartialEq)]
enum Choice {
    /// Starts Fortress; the words begin its command line.
    Neo(&'static str),
    /// The Windows Boot Manager on the loader's own EFI partition.
    Windows,
    /// The firmware's own setup (BIOS), as GRUB's `fwsetup`.
    Firmware,
}

/// One row of the start menu: what it says and what it does.
#[derive(Clone, Copy)]
pub struct Entry {
    /// What the entry says in English, and in Serbian (the Neo look shows both).
    pub label: &'static str,
    pub sr: &'static str,
    choice: Choice,
}

/// The Neo entries, always there (the words are what `\boot\default.txt`
/// may name).
const NEO_ENTRIES: [Entry; 5] = [
    Entry { label: "Neo Boing Platinum OS", sr: "Neo Boing Platinum OS (radni sto)", choice: Choice::Neo("neo.shell") },
    Entry {
        label: "Neo, text only (shows the boot log)",
        sr: "Neo, samo tekst (prikazuje dnevnik pokretanja)",
        choice: Choice::Neo("neo.text"),
    },
    Entry {
        label: "Neo boot self-test (for developers)",
        sr: "Neo samoprovera pri startu (za programere)",
        choice: Choice::Neo("neo.test"),
    },
    Entry {
        label: "Neo, restart through the BIOS (if the warm restart freezes)",
        sr: "Neo, restart kroz BIOS (ako se topli restart zamrzne)",
        choice: Choice::Neo("neo.shell neo.restart=bios"),
    },
    // Step 503 (the rest): the Minimum profile, as on the ISO's GRUB menu,
    // now on an installed disk too: no effects, the safe level (LEVEL).
    Entry {
        label: "Neo, Minimum profile (when a start goes wrong)",
        sr: "Neo, profil Minimum (kad start ne uspe)",
        choice: Choice::Neo("neo.shell neo.level=min"),
    },
];

/// At most this many rows: the Neo entries, Windows and the firmware.
const MAX_ENTRIES: usize = NEO_ENTRIES.len() + 2;

/// The menu's rows, in order: the Neo entries, then Windows when the
/// Installer put Neo beside it, then the firmware's setup when the
/// firmware can be asked to open it at the next start.
fn entries(windows: bool, firmware: bool) -> ([Entry; MAX_ENTRIES], usize) {
    let mut out = [NEO_ENTRIES[0]; MAX_ENTRIES];
    let mut n = 0;
    for e in NEO_ENTRIES {
        out[n] = e;
        n += 1;
    }
    if windows {
        out[n] = Entry {
            label: "Windows (on this PC's disk)",
            sr: "Windows (na disku ovog ra\u{10d}unara)",
            choice: Choice::Windows,
        };
        n += 1;
    }
    if firmware {
        out[n] = Entry {
            label: "UEFI firmware settings (BIOS)",
            sr: "UEFI pode\u{161}avanja firmvera (BIOS)",
            choice: Choice::Firmware,
        };
        n += 1;
    }
    (out, n)
}

/// The width of the menu's frame, in characters, inside the borders.
const MENU_W: usize = 66;
/// The screen row of the frame's top border and of the first entry.
const MENU_TOP: usize = 3;

/// Writes text at a place on the text screen, in a colour.
fn put(col: usize, row: usize, fg: Color, bg: Color, text: &str) {
    uefi::system::with_stdout(|o| {
        let _ = o.set_color(fg, bg);
        let _ = o.set_cursor_position(col, row);
        let _ = o.output_string(&cstr16_buf(text));
    });
}

/// A text as UEFI's UCS-2 string; characters it cannot hold become '?'.
fn cstr16_buf(text: &str) -> uefi::CString16 {
    let mut s = uefi::CString16::new();
    for c in text.chars() {
        let c = uefi::Char16::try_from(c).unwrap_or(uefi::Char16::try_from('?').unwrap());
        s.push(c);
    }
    s
}

/// One entry row: the selected one in reverse colours, as in GRUB; the
/// number before it is the key that starts it at once.
fn draw_entry(i: usize, e: &Entry, selected: bool, default: bool) {
    let mut row = alloc::string::String::new();
    let _ = core::fmt::Write::write_fmt(
        &mut row,
        format_args!(
            " {} {}  {}{}",
            if selected { '\u{25BA}' } else { ' ' },
            i + 1,
            e.label,
            if default { "  (default)" } else { "" }
        ),
    );
    while row.chars().count() < MENU_W {
        row.push(' ');
    }
    let (fg, bg) = if selected { (Color::Black, Color::LightGray) } else { (Color::LightGray, Color::Black) };
    put(1, MENU_TOP + 1 + i, Color::LightGray, Color::Black, "\u{2502}");
    put(2, MENU_TOP + 1 + i, fg, bg, &row);
    put(2 + MENU_W, MENU_TOP + 1 + i, Color::LightGray, Color::Black, "\u{2502}");
}

/// The line under the frame: the count, or what to do once it stopped.
fn draw_status(n: usize, text: &str) {
    let mut line = alloc::string::String::from(text);
    while line.chars().count() < MENU_W + 2 {
        line.push(' ');
    }
    put(1, MENU_TOP + n + 6, Color::White, Color::Black, &line);
}

/// Neo's own UEFI variables (B0C8A6E2-6E65-4F00-8A1B-4E424F534D4E, the
/// Neo partition type's GUID with "MN", menu, at the end).
const NEO_VENDOR: uefi::runtime::VariableVendor =
    uefi::runtime::VariableVendor(uefi::guid!("b0c8a6e2-6e65-4f00-8a1b-4e424f534d4e"));

/// Whether the start menu is drawn in the Neo look (step 806) or as the
/// classic text list (step 757). Kept in the UEFI variable `NeoStartMenu`
/// ("neo" or "classic"), which the menu's C key and Neo DOS's
/// `DUALBOOT MENU` change; the Neo look when it is not set.
fn neo_look_wanted() -> bool {
    let mut b = [0u8; 16];
    !uefi::runtime::get_variable(cstr16!("NeoStartMenu"), &NEO_VENDOR, &mut b)
        .is_ok_and(|(d, _)| d.starts_with(b"classic"))
}

/// Remembers the look for the next start; nothing else is written.
fn save_look(neo: bool) {
    use uefi::runtime::VariableAttributes;
    let attrs =
        VariableAttributes::NON_VOLATILE | VariableAttributes::BOOTSERVICE_ACCESS | VariableAttributes::RUNTIME_ACCESS;
    let value: &[u8] = if neo { b"neo" } else { b"classic" };
    let _ = uefi::runtime::set_variable(cstr16!("NeoStartMenu"), &NEO_VENDOR, attrs, value);
}

/// The start menu (steps 757 and 806): a list like GRUB's. Up and Down (or
/// Home and End) move the bar, Enter starts the entry under it, a number
/// starts its entry at once (the keys of the old menu, kept), and the
/// default starts by itself after MENU_SECONDS unless a key stops the
/// count. Drawn in the Neo look when the screen allows it; C (or K) switches
/// between the Neo look and the classic text list, and is remembered.
fn menu(default: &'static str, quick: bool, windows: bool, firmware: bool) -> Choice {
    let (list, n) = entries(windows, firmware);
    let list = &list[..n];
    let first = list.iter().position(|e| e.choice == Choice::Neo(default)).unwrap_or(0);
    if quick {
        // `\boot\default.txt` (the tests): the list as plain lines, no wait.
        println!("Neo loader: start menu");
        for (i, e) in list.iter().enumerate() {
            println!("  {}  {}", i + 1, e.label);
        }
        return list[first].choice;
    }
    let mut neo = neo_look_wanted() && look::available();
    let (mut sel, mut stopped) = (first, false);
    let chosen = loop {
        let shown = if neo { look::menu(list, first, sel, stopped) } else { None };
        let outcome = match shown {
            Some(o) => o,
            None => {
                neo = false;
                classic(list, first, sel, stopped)
            }
        };
        match outcome {
            look::Outcome::Chosen(c) => break c,
            look::Outcome::Switch(s) => {
                neo = !neo && look::available();
                save_look(neo);
                (sel, stopped) = (s, true);
            }
        }
    };
    uefi::system::with_stdout(|o| {
        let _ = o.set_color(Color::LightGray, Color::Black);
        let _ = o.clear();
    });
    println!("Neo loader: start menu entry {}, {}.", chosen + 1, list[chosen].label);
    list[chosen].choice
}

/// The classic start menu (step 757): the firmware's text screen, a frame
/// and a light bar, as in GRUB.
fn classic(list: &[Entry], first: usize, sel: usize, stopped: bool) -> look::Outcome {
    let n = list.len();
    // A clean screen: on some boards (ASRock, S-162) the firmware's logo
    // stays and the menu was raw text over it.
    uefi::system::with_stdout(|o| {
        let _ = o.set_color(Color::LightGray, Color::Black);
        let _ = o.clear();
        let _ = o.enable_cursor(false);
    });
    put(2, 1, Color::Yellow, Color::Black, "Neo Boing Platinum OS  \u{00B7}  start menu (izbor pri startu)");
    let mut border = alloc::string::String::from("\u{250C}");
    (0..MENU_W).for_each(|_| border.push('\u{2500}'));
    border.push('\u{2510}');
    put(1, MENU_TOP, Color::LightGray, Color::Black, &border);
    let mut bottom = alloc::string::String::from("\u{2514}");
    (0..MENU_W).for_each(|_| bottom.push('\u{2500}'));
    bottom.push('\u{2518}');
    put(1, MENU_TOP + n + 1, Color::LightGray, Color::Black, &bottom);
    let mut sel = sel;
    for (i, e) in list.iter().enumerate() {
        draw_entry(i, e, i == sel, i == first);
    }
    let mut keys = alloc::string::String::new();
    let _ = core::fmt::Write::write_fmt(
        &mut keys,
        format_args!(" \u{2191} \u{2193} choose, Enter starts, 1 to {} start at once, C: Neo look.", n),
    );
    put(1, MENU_TOP + n + 3, Color::LightGray, Color::Black, &keys);
    keys.clear();
    let _ = core::fmt::Write::write_fmt(
        &mut keys,
        format_args!(" \u{2191} \u{2193} biraj, Enter pokre\u{0107}e, 1 do {} odmah, K: Neo izgled.", n),
    );
    put(1, MENU_TOP + n + 4, Color::DarkGray, Color::Black, &keys);
    // MENU_SECONDS, counted on screen; any key stops the count, as in GRUB.
    let mut left = MENU_SECONDS * 20;
    let mut stopped = stopped;
    if stopped {
        draw_status(n, " Count stopped: choose with \u{2191} \u{2193} and press Enter.");
    }
    loop {
        if !stopped && left % 20 == 0 {
            let mut line = alloc::string::String::new();
            let _ = core::fmt::Write::write_fmt(
                &mut line,
                format_args!(" \"{}\" starts in {:2} s.", list[first].label, left / 20),
            );
            draw_status(n, &line);
        }
        if !stopped && left == 0 {
            return look::Outcome::Chosen(first);
        }
        let key = uefi::system::with_stdin(|i| i.read_key());
        let mut moved = None;
        match key {
            Ok(Some(Key::Printable(c))) => match char::from(c) {
                '\r' | '\n' => return look::Outcome::Chosen(sel),
                d @ '1'..='9' if (d as usize - '1' as usize) < n => {
                    return look::Outcome::Chosen(d as usize - '1' as usize)
                }
                'c' | 'C' | 'k' | 'K' => return look::Outcome::Switch(sel),
                _ => {}
            },
            Ok(Some(Key::Special(ScanCode::UP))) => moved = Some(if sel == 0 { n - 1 } else { sel - 1 }),
            Ok(Some(Key::Special(ScanCode::DOWN))) => moved = Some((sel + 1) % n),
            Ok(Some(Key::Special(ScanCode::HOME | ScanCode::PAGE_UP))) => moved = Some(0),
            Ok(Some(Key::Special(ScanCode::END | ScanCode::PAGE_DOWN))) => moved = Some(n - 1),
            _ => {}
        }
        if matches!(key, Ok(Some(_))) && !stopped {
            stopped = true;
            draw_status(n, " Count stopped: choose with \u{2191} \u{2193} and press Enter.");
        }
        if let Some(m) = moved {
            draw_entry(sel, &list[sel], false, sel == first);
            sel = m;
            draw_entry(sel, &list[sel], true, sel == first);
        }
        boot::stall(50_000);
        if !stopped {
            left -= 1;
        }
    }
}

/// Whether the firmware can be asked to open its setup at the next start
/// (UEFI's OsIndications, bit 0: boot to the firmware's user interface).
fn firmware_setup_supported() -> bool {
    use uefi::runtime::{self, VariableVendor};
    let mut b = [0u8; 8];
    runtime::get_variable(cstr16!("OsIndicationsSupported"), &VariableVendor::GLOBAL_VARIABLE, &mut b)
        .is_ok_and(|(d, _)| d.first().is_some_and(|f| f & 1 == 1))
}

/// Asks the firmware to open its setup at the next start, and restarts,
/// as GRUB's `fwsetup` does. Nothing else is changed.
fn start_firmware_setup() -> Result<(), &'static str> {
    use uefi::runtime::{self, ResetType, VariableAttributes, VariableVendor};
    let mut b = [0u8; 8];
    let now = runtime::get_variable(cstr16!("OsIndications"), &VariableVendor::GLOBAL_VARIABLE, &mut b)
        .map(|(d, _)| {
            let mut v = [0u8; 8];
            let k = d.len().min(8);
            v[..k].copy_from_slice(&d[..k]);
            u64::from_le_bytes(v)
        })
        .unwrap_or(0);
    let attrs =
        VariableAttributes::NON_VOLATILE | VariableAttributes::BOOTSERVICE_ACCESS | VariableAttributes::RUNTIME_ACCESS;
    runtime::set_variable(cstr16!("OsIndications"), &VariableVendor::GLOBAL_VARIABLE, attrs, &(now | 1).to_le_bytes())
        .map_err(|_| "the firmware would not take the request to open its setup")?;
    println!("Neo loader: restarting into the firmware's setup.");
    runtime::reset(ResetType::COLD, Status::SUCCESS, None)
}

/// The files the Installer copies to `\EFI\neo\` (steps 675 and 678),
/// passed on to Fortress as Multiboot2 modules after the boot image:
/// (module name, path when installed, path on the Secure Boot stick).
const INSTALL_FILES: [(&str, &uefi::CStr16, &uefi::CStr16); 4] = [
    ("install:grubx64.efi", cstr16!(r"\EFI\neo\grubx64.efi"), cstr16!(r"\EFI\BOOT\grubx64.efi")),
    ("install:shimx64.efi", cstr16!(r"\EFI\neo\shimx64.efi"), cstr16!(r"\EFI\BOOT\BOOTX64.EFI")),
    ("install:mmx64.efi", cstr16!(r"\EFI\neo\mmx64.efi"), cstr16!(r"\EFI\BOOT\mmx64.efi")),
    ("install:neo-secure-boot.der", cstr16!(r"\EFI\neo\neo-secure-boot.der"), cstr16!(r"\neo-secure-boot.der")),
];

/// Whether the start menu offers Windows (off since 2026-12-27, see main).
const OFFER_WINDOWS: bool = false;

/// The Windows Boot Manager, on the EFI partition the loader is on.
const WINDOWS: &uefi::CStr16 = cstr16!(r"\EFI\Microsoft\Boot\bootmgfw.efi");

/// Starts the Windows Boot Manager from the loader's own partition (its
/// full device path, so it finds its BCD store). With Secure Boot on the
/// firmware checks Microsoft's signature, as it always does.
fn start_windows() -> Result<(), &'static str> {
    use uefi::boot::{LoadImageSource, OpenProtocolAttributes, OpenProtocolParams};
    use uefi::proto::device_path::DevicePath;
    use uefi::proto::loaded_image::LoadedImage;
    use uefi::proto::BootPolicy;
    let me = boot::image_handle();
    let device = boot::open_protocol_exclusive::<LoadedImage>(me)
        .ok()
        .and_then(|l| l.device())
        .ok_or("cannot find the loader's own partition")?;
    let dp = unsafe {
        boot::open_protocol::<DevicePath>(
            OpenProtocolParams { handle: device, agent: me, controller: None },
            OpenProtocolAttributes::GetProtocol,
        )
    }
    .map_err(|_| "the partition has no device path")?;
    // The partition's nodes, then the file, then the end.
    let mut bytes: Vec<u8> = Vec::new();
    let mut p = dp.as_ffi_ptr() as *const u8;
    loop {
        let (kind, sub) = unsafe { (*p, *p.add(1)) };
        let len = unsafe { u16::from_le_bytes([*p.add(2), *p.add(3)]) } as usize;
        if kind == 0x7F && sub == 0xFF || len < 4 || bytes.len() > 4096 {
            break;
        }
        bytes.extend_from_slice(unsafe { core::slice::from_raw_parts(p, len) });
        p = unsafe { p.add(len) };
    }
    let file: Vec<u16> = WINDOWS.as_slice_with_nul().iter().map(|c| u16::from(*c)).collect();
    bytes.extend_from_slice(&[4, 4]);
    bytes.extend_from_slice(&((4 + 2 * file.len()) as u16).to_le_bytes());
    file.iter().for_each(|u| bytes.extend_from_slice(&u.to_le_bytes()));
    bytes.extend_from_slice(&[0x7F, 0xFF, 4, 0]);
    let full: &DevicePath = bytes.as_slice().try_into().map_err(|_| "bad device path")?;
    println!("Neo loader: starting Windows.");
    let image = boot::load_image(
        me,
        LoadImageSource::FromDevicePath { device_path: full, boot_policy: BootPolicy::ExactMatch },
    )
    .map_err(|_| "the firmware would not load the Windows Boot Manager")?;
    boot::start_image(image).map_err(|_| "the Windows Boot Manager stopped")?;
    Ok(())
}

fn run() -> Result<(), &'static str> {
    let mut fs = FileSystem::new(boot::get_image_file_system(boot::image_handle()).map_err(|_| "no file system")?);
    // Installed on a disk (step 678): Fortress and the boot image live in
    // \EFI\neo\ beside the loader, and neo.cfg names the Neo partition.
    // On the stick they are in \boot\.
    let installed = fs.try_exists(cstr16!(r"\EFI\neo\fortress")).unwrap_or(false);
    let (kpath, bpath) = if installed {
        (cstr16!(r"\EFI\neo\fortress"), cstr16!(r"\EFI\neo\bootfs.tar"))
    } else {
        (cstr16!(r"\boot\fortress"), cstr16!(r"\boot\bootfs.tar"))
    };
    let kernel = fs.read(kpath).map_err(|_| "cannot read fortress")?;
    let bootfs = fs.read(bpath).map_err(|_| "cannot read bootfs.tar")?;
    let cfg = if installed { fs.read(cstr16!(r"\EFI\neo\neo.cfg")).ok() } else { None };
    if installed {
        println!("Neo loader: starting the installed Neo (\\EFI\\neo\\).");
    }
    // An optional `\boot\default.txt` names the entry started when no key is pressed (the tests use it).
    let default = fs.read(cstr16!(r"\boot\default.txt")).ok().and_then(|b| {
        let line = core::str::from_utf8(&b).ok()?.lines().next()?.trim();
        ["neo.shell", "neo.text", "neo.test"].into_iter().find(|&e| e == line)
    });
    // Step 657: the chain of trust goes on past the loader. The shim checked
    // the loader's signature; the loader checks Fortress and the boot image
    // against the sums inside it; Fortress checks every file of BOOT:
    // against SYSTEM.sha256, which is inside the checked boot image.
    let sb = secure_boot_state();
    println!("Neo loader: Secure Boot is {}.", sb);
    let checked = check("boot/fortress", &kernel, sums::FORTRESS)? & check("boot/bootfs.tar", &bootfs, sums::BOOTFS)?;
    let chain = Chain { secure_boot: sb, checked };
    // Installed beside Windows (step 678) the menu could offer the Windows
    // Boot Manager on the same EFI partition. Off (owner, 2026-12-27):
    // Windows started from Neo's menu asks for the BitLocker key, because
    // the start chain differs from the firmware's own. Windows starts from
    // the firmware (F11, or the firmware settings row in this menu, or
    // DUALBOOT WINDOWS in Neo, which asks the firmware itself).
    let windows = OFFER_WINDOWS && installed && fs.try_exists(WINDOWS).unwrap_or(false);
    let entry_name = match menu(default.unwrap_or("neo.shell"), default.is_some(), windows, firmware_setup_supported())
    {
        Choice::Neo(words) => words,
        Choice::Windows => return start_windows(),
        Choice::Firmware => return start_firmware_setup(),
    };
    let mut line = alloc::string::String::from(entry_name);
    // Owner, 2026-12-27: on the desk Neo DOS waits in the Neo menu until
    // it is opened (not for the tests' `\boot\default.txt` starts).
    if default.is_none() && entry_name.starts_with("neo.shell") {
        line.push_str(" neo.dos=menu");
    }
    line.push_str(" neo.sb=");
    line.push_str(chain.secure_boot);
    line.push_str(if chain.checked { " neo.signed=ok" } else { " neo.signed=none" });
    // neo.cfg: words for Fortress (neo.root=<GUID>), letters, digits, '.', '=' and '-' only.
    if let Some(words) = cfg.as_deref().and_then(|b| core::str::from_utf8(b).ok()) {
        for w in words.split_whitespace() {
            if w.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'=' | b'-' | b'_')) {
                line.push(' ');
                line.push_str(w);
            }
        }
    }
    let cmdline = line.as_str();
    let screen = find_screen();
    let acpi = rsdp();
    // The Installer's files (step 675): Fortress itself, then the loader,
    // the shim, its MOK manager and the public key when they are there.
    let mut extras: Vec<(&str, *mut u8, usize)> = Vec::new();
    let mut keep = |name: &'static str, data: &[u8]| -> Result<(), &'static str> {
        let p = low_alloc(data.len()).map_err(|_| "no memory")?;
        unsafe { core::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len()) };
        extras.push((name, p, data.len()));
        Ok(())
    };
    keep("install:fortress", &kernel)?;
    for (name, there, stick) in INSTALL_FILES {
        if let Ok(data) = fs.read(if installed { there } else { stick }) {
            keep(name, &data)?;
        }
    }
    let entry = load_kernel(&kernel)?;
    drop(kernel);

    let module = low_alloc(bootfs.len()).map_err(|_| "no memory")?;
    unsafe { core::ptr::copy_nonoverlapping(bootfs.as_ptr(), module, bootfs.len()) };
    let module_len = bootfs.len();
    drop(bootfs);
    let trampoline = low_alloc(PAGE).map_err(|_| "no memory")?;
    let info_cap = 64 * 1024;
    let info = low_alloc(info_cap).map_err(|_| "no memory")?;
    let (start, end) = (core::ptr::addr_of!(neo_tramp_start) as usize, core::ptr::addr_of!(neo_tramp_end) as usize);
    let tramp_len = end - start;
    unsafe { core::ptr::copy_nonoverlapping(start as *const u8, trampoline, tramp_len) };
    // The 32-bit GDT after the code: null, code (0x08), data (0x10); then its pointer.
    let gdt = (trampoline as usize + 256) as *mut u64;
    unsafe {
        gdt.write(0);
        gdt.add(1).write(0x00CF_9A00_0000_FFFF);
        gdt.add(2).write(0x00CF_9200_0000_FFFF);
        let ptr = (trampoline as usize + 288) as *mut u8;
        (ptr as *mut u16).write_unaligned(23);
        (ptr.add(2) as *mut u32).write_unaligned(gdt as u32);
    }
    println!("Neo loader: starting Fortress ({})", cmdline);

    // The Multiboot2 information, except the memory map, which needs the
    // final map after leaving UEFI. Its place is reserved in the buffer.
    let mut w = Writer { base: info, at: 8, cap: info_cap };
    let t = w.tag(1);
    w.bytes(cmdline.as_bytes());
    w.u8(0);
    w.end_tag(t);
    let t = w.tag(3);
    w.u32(module as u32);
    w.u32(module as u32 + module_len as u32);
    w.bytes(b"bootfs\0");
    w.end_tag(t);
    for (name, p, len) in &extras {
        let t = w.tag(3);
        w.u32(*p as u32);
        w.u32(*p as u32 + *len as u32);
        w.bytes(name.as_bytes());
        w.u8(0);
        w.end_tag(t);
    }
    // The UEFI system table (tag 12): Fortress reads and writes the
    // firmware's boot entries through its runtime services (step 676).
    if let Some(st) = uefi::table::system_table_raw() {
        let t = w.tag(12);
        w.u64(st.as_ptr() as u64);
        w.end_tag(t);
    }
    if let Some(s) = &screen {
        let t = w.tag(8);
        w.u64(s.addr);
        w.u32(s.pitch);
        w.u32(s.width);
        w.u32(s.height);
        w.u8(32);
        w.u8(1);
        w.u16(0);
        w.u8(s.shifts.0);
        w.u8(8);
        w.u8(s.shifts.1);
        w.u8(8);
        w.u8(s.shifts.2);
        w.u8(8);
        w.end_tag(t);
    }
    if let Some((table, len)) = &acpi {
        let t = w.tag(if *len == 36 { 15 } else { 14 });
        w.bytes(&table[..*len]);
        w.end_tag(t);
    }
    w.align();

    // Leave UEFI; from here nothing may allocate or print.
    let map = unsafe { boot::exit_boot_services(None) };
    let t = w.tag(6);
    w.u32(24);
    w.u32(0);
    let mut last: Option<(u64, u64, u32)> = None;
    let flush = |w: &mut Writer, e: (u64, u64, u32)| {
        w.u64(e.0);
        w.u64(e.1);
        w.u32(e.2);
        w.u32(0);
    };
    for d in map.entries() {
        let (addr, len, kind) = (d.phys_start, d.page_count * PAGE as u64, mb2_kind(d.ty));
        if len == 0 {
            continue;
        }
        match last {
            Some((a, l, k)) if k == kind && a + l == addr => last = Some((a, l + len, k)),
            Some(e) => {
                flush(&mut w, e);
                last = Some((addr, len, kind));
            }
            None => last = Some((addr, len, kind)),
        }
    }
    if let Some(e) = last {
        flush(&mut w, e);
    }
    w.end_tag(t);
    w.align();
    w.u32(0); // end tag
    w.u32(8);
    if w.at > info_cap {
        return Err("the boot information is too big");
    }
    unsafe { (info as *mut u32).write(w.at as u32) };

    unsafe {
        core::arch::asm!(
            "cli",
            "mov ebx, {info:e}",
            "lgdt [{gdt}]",
            "push 0x08",
            "push {code}",
            "retfq",
            gdt = in(reg) trampoline as usize + 288,
            code = in(reg) trampoline,
            info = in(reg) info as u32,
            in("edi") entry as u32,
            options(noreturn)
        );
    }
}

#[entry]
fn main() -> Status {
    let _ = uefi::helpers::init();
    if let Err(e) = run() {
        println!("Neo loader: {}", e);
        boot::stall(10_000_000);
        return Status::LOAD_ERROR;
    }
    Status::SUCCESS
}
