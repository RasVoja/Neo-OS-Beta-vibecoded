//! The warm restart: Neo jumps back into its own entry without the
//! firmware (the way Linux's kexec does), so memory is not touched by the
//! BIOS and `RAD:` comes back even on PCs whose firmware clears memory on
//! every reset (ECC boards such as the owner's ASUS WRX80, S-154 test).
//!
//! How: at boot, boot.S keeps a clean copy of the kernel's `.data` (the
//! code and read-only data never change). At a restart Neo writes `RAD:`
//! into its window (radkeep.rs) as before, then writes a Multiboot2
//! information block for itself (the same memory map, boot image, screen,
//! ACPI root and command line, with `neo.warm=N` added), stops the other
//! processors (INIT), the devices' DMA (bus master off) and every
//! interrupt, puts `.data` back and enters `pvh_start32` as GRUB does.
//! Every driver resets its device at boot anyway (xHCI, HD audio, NVMe,
//! virtio), so the devices start as after a firmware reset.
//!
//! What still goes through the firmware: the hard reset (Shift+Shift+Esc),
//! Neo DOS `RESTART FULL`, the Neo menu's "Restart (BIOS)", the
//! boot self-test's restart, a boot with `neo.restart=bios` on the command
//! line (its own GRUB entry), and any case the jump cannot be made safely
//! (it is not the first processor, a list is busy, x2APIC).
//!
//! Inspired by: kexec (Linux 2.6.13, 2005); the Amiga's warm reset that
//! kept the recoverable RAD: (AmigaOS 1.3, 1988).

use super::apic;
use crate::pvh;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

extern "C" {
    static __kexec_info: u8;
    static __kexec_info_end: u8;
    fn warm_jump(info: u64) -> !;
}

/// The boot information this kernel started with (its address).
static BOOT: AtomicUsize = AtomicUsize::new(0);
/// Restart through the firmware only (the next restart, or always).
static FIRMWARE: AtomicBool = AtomicBool::new(false);
/// Warm starts in a row before this boot (from `neo.warm=N`).
static WARM: AtomicUsize = AtomicUsize::new(0);

/// At boot: notes the boot information, and whether this start was a
/// warm one. Returns a line for the log on a warm start.
pub fn remember(info: &pvh::BootInfo) -> Option<&'static str> {
    BOOT.store(info.addr(), Ordering::Relaxed);
    let mut warm = None;
    for w in info.cmdline().split(' ') {
        if w == "neo.restart=bios" {
            FIRMWARE.store(true, Ordering::Relaxed);
        }
        // The state snapshot's beat in seconds (step 698, tests).
        if let Some(n) = w.strip_prefix("neo.statetick=").and_then(|n| n.parse::<u64>().ok()) {
            crate::input::STATE_TICK_SECS.store(n, Ordering::Relaxed);
        }
        if let Some(n) = w.strip_prefix("neo.warm=") {
            warm = n.parse::<usize>().ok();
        }
    }
    let n = warm?;
    WARM.store(n, Ordering::Relaxed);
    Some("Warm start: Neo jumped back into itself without the BIOS (kexec); memory was kept.")
}

/// The next restart goes through the firmware (Neo DOS `RESTART FULL`,
/// the menu's "Restart (BIOS)", the self-test).
pub fn use_firmware() {
    FIRMWARE.store(true, Ordering::Relaxed);
}

/// Writes the Multiboot2 information for the next start into the room the
/// linker left. Returns its address, or why it cannot.
fn write_info(info: &pvh::BootInfo) -> Result<u64, &'static str> {
    let start = core::ptr::addr_of!(__kexec_info) as usize;
    let end = core::ptr::addr_of!(__kexec_info_end) as usize;
    let room = unsafe { core::slice::from_raw_parts_mut(start as *mut u8, end - start) };
    let mut at = 8usize;
    let mut tag = |room: &mut [u8], kind: u32, body: &[&[u8]]| -> Result<(), &'static str> {
        let len: usize = 8 + body.iter().map(|b| b.len()).sum::<usize>();
        if at + len + 16 > room.len() {
            return Err("the boot information does not fit");
        }
        room[at..at + 4].copy_from_slice(&kind.to_le_bytes());
        room[at + 4..at + 8].copy_from_slice(&(len as u32).to_le_bytes());
        let mut p = at + 8;
        for b in body {
            room[p..p + b.len()].copy_from_slice(b);
            p += b.len();
        }
        at = (at + len + 7) & !7;
        Ok(())
    };
    // 1: the command line, with the warm start counted.
    let mut cmd = [0u8; 512];
    let mut n = 0;
    let warm = WARM.load(Ordering::Relaxed) + 1;
    let mut push = |s: &[u8], n: &mut usize| {
        let k = s.len().min(cmd.len() - 1 - *n);
        cmd[*n..*n + k].copy_from_slice(&s[..k]);
        *n += k;
    };
    for w in info.cmdline().split(' ').filter(|w| !w.is_empty() && !w.starts_with("neo.warm=")) {
        push(w.as_bytes(), &mut n);
        push(b" ", &mut n);
    }
    push(b"neo.warm=", &mut n);
    let mut digits = [0u8; 20];
    let mut d = digits.len();
    let mut v = warm;
    loop {
        d -= 1;
        digits[d] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    push(&digits[d..], &mut n);
    tag(room, 1, &[&cmd[..n], &[0]])?;
    // 3: the boot image, where the loader put it (it is never written).
    if let Some((s, e)) = info.module() {
        if e > u32::MAX as u64 {
            return Err("the boot image lies above 4 GiB");
        }
        tag(room, 3, &[&(s as u32).to_le_bytes(), &(e as u32).to_le_bytes(), b"bootfs\0"])?;
    }
    // 6: the memory map, as the loader gave it.
    let map = info.memory_map();
    if map.is_empty() {
        return Err("there is no memory map to hand over");
    }
    let mut head = [0u8; 8];
    head[0..4].copy_from_slice(&24u32.to_le_bytes());
    let bytes = unsafe { core::slice::from_raw_parts(map.as_ptr() as *const u8, core::mem::size_of_val(map)) };
    tag(room, 6, &[&head, bytes])?;
    // 8: the screen.
    if let Some(fb) = pvh::boot_framebuffer() {
        let mut b = [0u8; 30];
        b[0..8].copy_from_slice(&fb.addr.to_le_bytes());
        b[8..12].copy_from_slice(&fb.pitch.to_le_bytes());
        b[12..16].copy_from_slice(&fb.width.to_le_bytes());
        b[16..20].copy_from_slice(&fb.height.to_le_bytes());
        b[20] = fb.bpp;
        b[21] = fb.kind;
        let (r, g, bl) = fb.shifts;
        b[24..30].copy_from_slice(&[r, 8, g, 8, bl, 8]);
        tag(room, 8, &[&b])?;
    }
    // 14 or 15: the ACPI root pointer.
    let rsdp = info.rsdp();
    if rsdp != 0 {
        let raw = unsafe { core::slice::from_raw_parts(rsdp as *const u8, 36) };
        if raw[15] >= 2 {
            tag(room, 15, &[raw])?;
        } else {
            tag(room, 14, &[&raw[..20]])?;
        }
    }
    tag(room, 0, &[])?;
    room[0..4].copy_from_slice(&(at as u32).to_le_bytes());
    room[4..8].copy_from_slice(&0u32.to_le_bytes());
    Ok(start as u64)
}

/// Jumps back into Neo without the firmware. Returns (why not) only when
/// the jump cannot be made; then the caller restarts through the firmware.
/// Interrupts go off here and stay off.
pub fn jump() -> &'static str {
    if FIRMWARE.load(Ordering::Relaxed) {
        return "a restart through the BIOS was asked for";
    }
    let addr = BOOT.load(Ordering::Relaxed);
    let Some(info) = (unsafe { pvh::BootInfo::from_addr(addr) }) else {
        return "the boot information is not known";
    };
    super::irq_save();
    if !apic::is_bsp() {
        return "this is not the first processor";
    }
    let others = crate::smp::online() > 1;
    if others && apic::x2apic() {
        return "the other processors cannot be stopped in x2APIC mode";
    }
    let info_at = match write_info(&info) {
        Ok(a) => a,
        Err(e) => return e,
    };
    // Said before the other processors stop: one of them may hold the
    // screen's lock when it does.
    crate::kprintln!("Restart: warm, without the BIOS (kexec): Neo jumps back into itself...");
    crate::console::flush();
    if others {
        apic::init_others();
        super::delay_us(10_000);
    }
    if crate::pci::stop_dma().is_none() {
        return "the PCI list is busy";
    }
    apic::quiet_for_jump();
    unsafe { warm_jump(info_at) }
}
