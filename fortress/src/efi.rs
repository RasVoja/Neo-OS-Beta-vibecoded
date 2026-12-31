//! UEFI variables after the boot (steps 676, 682 and 683).
//!
//! The loader (GRUB or the Neo loader) leaves UEFI's boot services but
//! passes the system table (Multiboot2 tag 12). Its runtime services stay
//! callable for the whole run, at their physical addresses, because Neo
//! never asks for a new virtual map (`SetVirtualAddressMap`) and keeps all
//! memory identity mapped. Through them Neo reads and writes the
//! firmware's boot entries: `Boot####`, `BootOrder` and `BootNext`, as
//! `efibootmgr` (Linux, 2001) and `bcdedit /enum firmware` (Windows Vista,
//! 2007) do.
//!
//! Every call runs on a stack of its own (64 KiB; firmware is not careful
//! with stack, and Neo's kernel stacks are 16 KiB), with interrupts off and
//! SSE switched on for the call (firmware is built with it), one at a time.
//!
//! Inspired by: efibootmgr (2001), `bcdedit` (2007), rEFInd (2012), and the
//! UEFI specification's load options and device paths (UEFI 2.x, 2006).

use crate::sync::SpinLock;
use alloc::string::String;
use alloc::vec::Vec;

/// EFI_GLOBAL_VARIABLE: 8BE4DF61-93CA-11D2-AA0D-00E098032B8C.
pub const GLOBAL: [u8; 16] =
    [0x61, 0xDF, 0xE4, 0x8B, 0xCA, 0x93, 0xD2, 0x11, 0xAA, 0x0D, 0x00, 0xE0, 0x98, 0x03, 0x2B, 0x8C];

/// Non-volatile, boot services and runtime access.
const NV_BS_RT: u32 = 0x7;
const SYSTEM_TABLE_SIGNATURE: u64 = 0x5453_5953_2049_4249; // "IBI SYST"
const RUNTIME_SIGNATURE: u64 = 0x5652_4553_544e_5552; // "RUNTSERV"

/// The description Neo's own boot entry carries.
pub const NEO_ENTRY: &str = crate::install::ENTRY_NAME;

static LOCK: SpinLock<()> = SpinLock::new(());

#[repr(C, align(16))]
struct Stack([u8; 64 * 1024]);
static mut STACK: Stack = Stack([0; 64 * 1024]);

/// The runtime services table, if the system was started by UEFI.
fn runtime() -> Option<u64> {
    let st = crate::pvh::efi_system_table();
    if st == 0 {
        return None;
    }
    // Safe: identity mapped, and the signature is checked before use.
    unsafe {
        if (st as *const u64).read_volatile() != SYSTEM_TABLE_SIGNATURE {
            return None;
        }
        let rt = ((st + 88) as *const u64).read_volatile();
        if rt == 0 || (rt as *const u64).read_volatile() != RUNTIME_SIGNATURE {
            return None;
        }
        Some(rt)
    }
}

/// Whether UEFI's runtime services can be used here.
pub fn available() -> bool {
    runtime().is_some()
}

/// Calls a runtime service (Microsoft x64 calling convention) with up to
/// five arguments, on the firmware stack, interrupts off, SSE on.
unsafe fn call(f: u64, a: [u64; 5]) -> u64 {
    let _one = LOCK.lock();
    let top = core::ptr::addr_of_mut!(STACK) as u64 + 64 * 1024;
    let flags: u64;
    core::arch::asm!("pushfq", "pop {}", "cli", out(reg) flags);
    let (cr0, cr4): (u64, u64);
    core::arch::asm!("mov {}, cr0", out(reg) cr0);
    core::arch::asm!("mov {}, cr4", out(reg) cr4);
    // CR0: MP on, EM and TS off; CR4: OSFXSR and OSXMMEXCPT.
    core::arch::asm!("mov cr0, {}", in(reg) (cr0 | 0x2) & !0xC);
    core::arch::asm!("mov cr4, {}", in(reg) cr4 | 0x600);
    let ret: u64;
    core::arch::asm!(
        "mov r12, rsp",
        "mov rsp, {top}",
        "sub rsp, 48",
        "mov [rsp + 32], {a5}",
        "call {f}",
        "mov rsp, r12",
        top = in(reg) top,
        a5 = in(reg) a[4],
        f = in(reg) f,
        inout("rcx") a[0] => _,
        inout("rdx") a[1] => _,
        in("r8") a[2],
        in("r9") a[3],
        lateout("rax") ret,
        out("r12") _,
        clobber_abi("sysv64"),
    );
    core::arch::asm!("mov cr4, {}", in(reg) cr4);
    core::arch::asm!("mov cr0, {}", in(reg) cr0);
    if flags & (1 << 9) != 0 {
        core::arch::asm!("sti");
    }
    ret
}

fn utf16z(name: &str) -> Vec<u16> {
    name.encode_utf16().chain(core::iter::once(0)).collect()
}

/// EFI_NOT_FOUND, with the high bit of an error.
const NOT_FOUND: u64 = (1 << 63) | 14;
const BUFFER_TOO_SMALL: u64 = (1 << 63) | 5;

fn status_text(s: u64) -> &'static str {
    match s & !(1 << 63) {
        2 => "the firmware refused a value (invalid parameter)",
        3 => "the firmware cannot do this (unsupported)",
        7 => "the firmware's storage failed (device error)",
        8 => "the firmware's variables are write-protected",
        9 => "the firmware's variable storage is full",
        14 => "not found",
        15 => "the firmware refused (access denied, Secure Boot?)",
        26 => "the firmware refused (security violation)",
        _ => "the firmware answered with an error",
    }
}

/// Reads a variable: its bytes, or None when it is not there.
pub fn get(name: &str, guid: &[u8; 16]) -> Result<Option<Vec<u8>>, &'static str> {
    let rt = runtime().ok_or("no UEFI here")?;
    let f = unsafe { ((rt + 72) as *const u64).read_volatile() };
    let n = utf16z(name);
    let mut buf = alloc::vec![0u8; 1024];
    loop {
        let mut size = buf.len() as u64;
        let mut attrs = 0u32;
        let s = unsafe {
            call(
                f,
                [
                    n.as_ptr() as u64,
                    guid.as_ptr() as u64,
                    &mut attrs as *mut u32 as u64,
                    &mut size as *mut u64 as u64,
                    buf.as_mut_ptr() as u64,
                ],
            )
        };
        match s {
            0 => {
                buf.truncate(size as usize);
                return Ok(Some(buf));
            }
            NOT_FOUND => return Ok(None),
            BUFFER_TOO_SMALL if size as usize > buf.len() && size < 1 << 20 => buf.resize(size as usize, 0),
            e => return Err(status_text(e)),
        }
    }
}

/// Writes a variable (empty `data` deletes it).
pub fn set(name: &str, guid: &[u8; 16], data: &[u8]) -> Result<(), &'static str> {
    let rt = runtime().ok_or("no UEFI here")?;
    let f = unsafe { ((rt + 88) as *const u64).read_volatile() };
    let n = utf16z(name);
    let attrs = if data.is_empty() { 0 } else { NV_BS_RT };
    let s = unsafe {
        call(f, [n.as_ptr() as u64, guid.as_ptr() as u64, attrs as u64, data.len() as u64, data.as_ptr() as u64])
    };
    match s {
        0 => Ok(()),
        NOT_FOUND if data.is_empty() => Ok(()),
        e => Err(status_text(e)),
    }
}

/// Neo's own variables (step 806): B0C8A6E2-6E65-4F00-8A1B-4E424F534D4E,
/// the Neo partition type's GUID with "MN" (menu) at the end. The Neo
/// loader reads `NeoStartMenu` from it.
pub const NEO_VENDOR: [u8; 16] =
    [0xE2, 0xA6, 0xC8, 0xB0, 0x65, 0x6E, 0x00, 0x4F, 0x8A, 0x1B, 0x4E, 0x42, 0x4F, 0x53, 0x4D, 0x4E];

/// The look of the Neo loader's start menu (step 806): `"neo"` (drawn in
/// Neo's colours with Dijana's logo, the default) or `"classic"` (the text
/// list of step 757). `want` sets it first: "neo", "classic" or "switch".
pub fn start_menu(want: &str) -> Result<&'static str, &'static str> {
    let now = match get("NeoStartMenu", &NEO_VENDOR)? {
        Some(v) if v.starts_with(b"classic") => "classic",
        _ => "neo",
    };
    let next = match want {
        "" => return Ok(now),
        "neo" => "neo",
        "classic" => "classic",
        "switch" if now == "neo" => "classic",
        "switch" => "neo",
        _ => return Err("the look is neo or classic"),
    };
    set("NeoStartMenu", &NEO_VENDOR, next.as_bytes())?;
    Ok(next)
}

/// Secure Boot as the firmware says it (SecureBoot variable), if UEFI.
/// No SecureBoot variable at all: firmware without Secure Boot (off).
pub fn secure_boot() -> Option<bool> {
    get("SecureBoot", &GLOBAL).ok().map(|v| v.is_some_and(|v| v.first() == Some(&1)))
}

fn u16s(b: &[u8]) -> Vec<u16> {
    b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()
}

/// One firmware boot entry.
pub struct Entry {
    pub number: u16,
    pub active: bool,
    pub name: String,
    /// The file it starts (`\EFI\Microsoft\Boot\bootmgfw.efi`), if a file.
    pub file: String,
    /// The GPT partition's unique GUID it points to, if any.
    #[allow(dead_code)]
    pub part: Option<[u8; 16]>,
}

/// Reads `Boot####` into an entry.
fn entry(number: u16) -> Option<Entry> {
    let name = alloc::format!("Boot{:04X}", number);
    let b = get(&name, &GLOBAL).ok().flatten()?;
    if b.len() < 6 {
        return None;
    }
    let attrs = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let path_len = u16::from_le_bytes([b[4], b[5]]) as usize;
    let units = u16s(&b[6..]);
    let end = units.iter().position(|&u| u == 0)?;
    let desc = String::from_utf16_lossy(&units[..end]);
    let dp_start = 6 + 2 * (end + 1);
    let dp = b.get(dp_start..(dp_start + path_len).min(b.len()))?;
    let (mut file, mut part) = (String::new(), None);
    let mut at = 0;
    while at + 4 <= dp.len() {
        let (t, sub) = (dp[at], dp[at + 1]);
        let len = u16::from_le_bytes([dp[at + 2], dp[at + 3]]) as usize;
        if len < 4 || at + len > dp.len() || t == 0x7F {
            break;
        }
        let node = &dp[at..at + len];
        if t == 4 && sub == 1 && len >= 42 && node[41] == 2 {
            let mut g = [0u8; 16];
            g.copy_from_slice(&node[24..40]);
            part = Some(g);
        }
        if t == 4 && sub == 4 {
            let u = u16s(&node[4..]);
            let e = u.iter().position(|&c| c == 0).unwrap_or(u.len());
            file.push_str(&String::from_utf16_lossy(&u[..e]));
        }
        at += len;
    }
    Some(Entry { number, active: attrs & 1 != 0, name: desc, file, part })
}

/// The boot order and the entries in it (then the others), as the firmware has them.
pub fn entries() -> Result<(Vec<u16>, Vec<Entry>), &'static str> {
    let order = get("BootOrder", &GLOBAL)?.map(|b| u16s(&b)).unwrap_or_default();
    let mut out: Vec<Entry> = order.iter().filter_map(|&n| entry(n)).collect();
    // Entries not in the order (a few: Neo looks at 0000 to 001F).
    for n in 0..0x20u16 {
        if !order.contains(&n) {
            if let Some(e) = entry(n) {
                out.push(e);
            }
        }
    }
    Ok((order, out))
}

fn set_order(order: &[u16]) -> Result<(), &'static str> {
    let b: Vec<u8> = order.iter().flat_map(|n| n.to_le_bytes()).collect();
    set("BootOrder", &GLOBAL, &b)
}

/// Where a GPT partition is, for the hard drive device path.
pub struct HdPart {
    pub number: u32,
    pub first_lba: u64,
    pub sectors: u64,
    pub guid: [u8; 16],
}

/// A load option: `desc`, starting `file` (backslashes) on partition `p`.
fn load_option(desc: &str, p: &HdPart, file: &str) -> Vec<u8> {
    let mut path = Vec::new();
    // Hard drive media path: type 4, subtype 1, 42 bytes.
    path.extend_from_slice(&[4, 1, 42, 0]);
    path.extend_from_slice(&p.number.to_le_bytes());
    path.extend_from_slice(&p.first_lba.to_le_bytes());
    path.extend_from_slice(&p.sectors.to_le_bytes());
    path.extend_from_slice(&p.guid);
    path.extend_from_slice(&[2, 2]); // GPT, GUID signature
                                     // File path: type 4, subtype 4.
    let f = utf16z(file);
    path.extend_from_slice(&[4, 4]);
    path.extend_from_slice(&((4 + 2 * f.len()) as u16).to_le_bytes());
    f.iter().for_each(|u| path.extend_from_slice(&u.to_le_bytes()));
    path.extend_from_slice(&[0x7F, 0xFF, 4, 0]);
    let mut b = Vec::new();
    b.extend_from_slice(&1u32.to_le_bytes()); // LOAD_OPTION_ACTIVE
    b.extend_from_slice(&(path.len() as u16).to_le_bytes());
    utf16z(desc).iter().for_each(|u| b.extend_from_slice(&u.to_le_bytes()));
    b.extend_from_slice(&path);
    b
}

/// Adds (or renews) Neo's boot entry. Where the order already starts with
/// the Windows Boot Manager, Neo goes SECOND and that system stays the
/// default; on a disk with nothing else Neo goes first. An entry that is
/// already there keeps its place (the person may have chosen it with
/// DUALBOOT FIRST). Returns its number and its place (1 = first).
pub fn add_neo_entry(p: &HdPart, file: &str) -> Result<(u16, usize), &'static str> {
    let (mut order, list) = entries()?;
    let number = match list.iter().find(|e| e.name == NEO_ENTRY) {
        Some(e) => e.number,
        None => (0..0x1000u16)
            .find(|n| !list.iter().any(|e| e.number == *n) && !order.contains(n))
            .ok_or("no free boot entry number")?,
    };
    set(&alloc::format!("Boot{:04X}", number), &GLOBAL, &load_option(NEO_ENTRY, p, file))?;
    if !order.contains(&number) {
        let windows_first = order.first().and_then(|&n| entry(n)).is_some_and(|e| is_windows(&e));
        let at = if windows_first { 1 } else { 0 };
        order.insert(at, number);
    }
    set_order(&order)?;
    // Read back: the firmware may have kept it, or quietly not.
    let (order, _) = entries()?;
    match order.iter().position(|&n| n == number) {
        Some(at) => Ok((number, at + 1)),
        None => Err("the firmware did not keep Neo in its boot order"),
    }
}

/// Removes Neo's boot entry (INSTALL UNDO). Returns its number, if there was one.
pub fn remove_neo_entry() -> Result<Option<u16>, &'static str> {
    let (mut order, list) = entries()?;
    let Some(e) = list.iter().find(|e| e.name == NEO_ENTRY) else { return Ok(None) };
    set(&alloc::format!("Boot{:04X}", e.number), &GLOBAL, &[])?;
    order.retain(|&n| n != e.number);
    set_order(&order)?;
    Ok(Some(e.number))
}

fn is_windows(e: &Entry) -> bool {
    e.file.to_ascii_lowercase().ends_with("\\microsoft\\boot\\bootmgfw.efi")
}

/// The entry that starts Windows (its boot manager), if the firmware has one.
pub fn windows_entry() -> Option<u16> {
    let (_, list) = entries().ok()?;
    list.iter().find(|e| is_windows(e)).map(|e| e.number)
}

/// Puts Neo's entry or the Windows Boot Manager's first in the boot order
/// (DUALBOOT FIRST, step 683). Returns the entry's number.
pub fn put_first(neo: bool) -> Result<u16, &'static str> {
    let (mut order, list) = entries()?;
    let number = if neo {
        list.iter()
            .find(|e| e.name == NEO_ENTRY)
            .map(|e| e.number)
            .ok_or("Neo has no entry in the firmware's list (INSTALL DO adds it)")?
    } else {
        windows_entry().ok_or("the firmware has no Windows Boot Manager entry")?
    };
    order.retain(|&n| n != number);
    order.insert(0, number);
    set_order(&order)?;
    Ok(number)
}

/// BootNext: the entry the firmware starts once, at the next start.
pub fn set_boot_next(number: u16) -> Result<(), &'static str> {
    set("BootNext", &GLOBAL, &number.to_le_bytes())
}

/// Asks the firmware to open its own setup ("the BIOS") at the next start,
/// once: OsIndications, bit 0 (EFI_OS_INDICATIONS_BOOT_TO_FW_UI, UEFI 2.3.1),
/// as `systemctl reboot --firmware-setup` does. Read back, so a firmware
/// that only says yes is caught.
pub fn ask_setup() -> Result<(), &'static str> {
    let number = |v: Option<Vec<u8>>| {
        let mut b = [0u8; 8];
        for (x, y) in b.iter_mut().zip(v.unwrap_or_default()) {
            *x = y;
        }
        u64::from_le_bytes(b)
    };
    if number(get("OsIndicationsSupported", &GLOBAL)?) & 1 == 0 {
        return Err("this firmware cannot open its setup by itself");
    }
    let now = number(get("OsIndications", &GLOBAL)?);
    set("OsIndications", &GLOBAL, &(now | 1).to_le_bytes())?;
    if number(get("OsIndications", &GLOBAL)?) & 1 == 0 {
        return Err("the firmware did not keep the request");
    }
    crate::kprintln!(
        "UEFI: the firmware was asked to open its setup at the next start (OsIndications = {:#x}).",
        now | 1
    );
    Ok(())
}

/// The UEFI boot list as text, for DUALBOOT LIST (step 682), one record a line:
///   uefi secure=<on|off|?> next=<####|->
///   entry <####> <first|-> <on|off> <name>\t<file>
pub fn list_text() -> String {
    use core::fmt::Write;
    let mut s = String::new();
    if !available() {
        s.push_str("none\n");
        return s;
    }
    let sb = match secure_boot() {
        Some(true) => "on",
        Some(false) => "off",
        None => "?",
    };
    let next =
        get("BootNext", &GLOBAL).ok().flatten().filter(|b| b.len() >= 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let _ = match next {
        Some(n) => writeln!(s, "uefi secure={} next={:04X}", sb, n),
        None => writeln!(s, "uefi secure={} next=-", sb),
    };
    match entries() {
        Ok((order, list)) => {
            for e in &list {
                let place = order.iter().position(|&n| n == e.number).map_or(0, |p| p + 1);
                let _ = writeln!(
                    s,
                    "entry {:04X} {} {} {}\t{}",
                    e.number,
                    place,
                    if e.active { "on" } else { "off" },
                    e.name,
                    e.file
                );
            }
        }
        Err(e) => {
            let _ = writeln!(s, "error {}", e);
        }
    }
    s
}
