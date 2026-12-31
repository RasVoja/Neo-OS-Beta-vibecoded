//! Fortress, the Neo Boing Platinum OS microkernel. Bootstrap stage.
//!
//! Neo Boing Platinum OS is built in small steps (see docs/PROGRESS.md). On x86_64 the
//! kernel runs a scheduler and isolated user programs (start_x86_64.rs); the
//! AArch64 port is younger and follows step by step (start_aarch64.rs).

#![no_std]
#![no_main]

extern crate alloc;

#[cfg(target_arch = "x86_64")]
mod acpi;
#[cfg(target_arch = "x86_64")]
mod ahci;
mod arch;
#[cfg(target_arch = "x86_64")]
mod bench;
mod blockdev;
mod bootfs;
mod bootline;
mod clock;
mod console;
#[cfg(target_arch = "x86_64")]
mod cpufeat;
mod diskfs;
mod display;
mod fbcon;
#[cfg(target_arch = "x86_64")]
mod gfx;
mod grab;
#[cfg(target_arch = "x86_64")]
mod hda;
#[cfg(target_arch = "x86_64")]
mod hdmiaudio;
#[cfg(target_arch = "x86_64")]
mod hid;
mod mem;
mod memvol;
mod mounts;
#[cfg(target_arch = "x86_64")]
mod net;
mod ntfs;
#[cfg(target_arch = "x86_64")]
mod nvme;
#[cfg(target_arch = "x86_64")]
mod pci;
mod sync;
mod syscheck;
#[cfg(target_arch = "x86_64")]
mod xe;

mod clip;
mod delta;
#[cfg(target_arch = "x86_64")]
mod efi;
mod elf;
mod energy;
mod exfat;
mod fat;
mod input;
mod install;
mod iostat;
mod ipc;
mod irq;
#[cfg(target_arch = "x86_64")]
mod keys;
mod lock;
#[cfg(target_arch = "x86_64")]
mod music;
mod pointer;
mod process;
mod program_tests;
mod programs;
#[cfg(target_arch = "x86_64")]
mod pvh;
#[cfg(target_arch = "x86_64")]
mod radkeep;
#[cfg(target_arch = "x86_64")]
mod reset;
mod ring_tests;
mod sched;
mod sensors;
mod smp;
#[cfg(target_arch = "x86_64")]
mod soundin;
#[cfg(target_arch = "x86_64")]
mod start_x86_64;
mod syscall;
mod thread_tests;
mod tune;
#[cfg(target_arch = "x86_64")]
mod usb;
#[cfg(target_arch = "x86_64")]
mod usbaudio;
#[cfg(target_arch = "x86_64")]
mod usbblue;
#[cfg(target_arch = "x86_64")]
mod usbstore;
#[cfg(target_arch = "x86_64")]
mod usbvideo;
mod virtio_blk;
#[cfg(target_arch = "aarch64")]
mod virtio_input;
mod watchdog;
#[cfg(target_arch = "x86_64")]
mod xhci;

#[cfg(target_arch = "aarch64")]
mod fdt;
#[cfg(target_arch = "aarch64")]
mod start_aarch64;

use core::panic::PanicInfo;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The system's release, the date and commit it was built from (step 137).
pub const RELEASE: &str = "0.1-dev";
pub const BUILD_DATE: &str = env!("NBPOS_BUILD_DATE");
pub const COMMIT: &str = env!("NBPOS_COMMIT");

/// What VER shows about the system: the release and the kernel.
pub fn version_text() -> alloc::string::String {
    alloc::format!(
        "Neo Boing Platinum OS {} (test build {}, {}, {})\nKernel: Fortress {}\n",
        RELEASE,
        BUILD_DATE,
        COMMIT,
        arch::NAME,
        VERSION
    ) + &machine_text()
}

/// The processor and the memory, in one or two lines (About and VER; the
/// owner's report, 30.11.2026: "a minimal hardware About").
pub fn machine_text() -> alloc::string::String {
    let threads = smp::online();
    let cores = (threads / arch_smt()).max(1);
    let gb10 = (mem::frame::usable_frames() as u64 * 4096 * 10 + (1 << 29)) / (1 << 30);
    let mut s = alloc::string::String::new();
    let brand = cpu_brand();
    if !brand.is_empty() {
        s.push_str(&alloc::format!("Processor: {}\n", brand));
    }
    s.push_str(&alloc::format!(
        "Machine: {} core{}, {} thread{}, {}.{} GB RAM\n",
        cores,
        if cores == 1 { "" } else { "s" },
        threads,
        if threads == 1 { "" } else { "s" },
        gb10 / 10,
        gb10 % 10
    ));
    s
}

/// Threads per core (2 with SMT/Hyper-Threading), from CPUID.
#[cfg(target_arch = "x86_64")]
fn arch_smt() -> usize {
    use core::arch::x86_64::__cpuid;
    let max = __cpuid(0).eax;
    if max >= 0xB {
        let l = core::arch::x86_64::__cpuid_count(0xB, 0);
        // Level type 1 = SMT; EBX = logical processors at that level.
        if (l.ecx >> 8) & 0xFF == 1 && l.ebx & 0xFFFF != 0 {
            return (l.ebx & 0xFFFF) as usize;
        }
    }
    if __cpuid(0x8000_0000).eax >= 0x8000_001E {
        return ((__cpuid(0x8000_001E).ebx >> 8 & 0xFF) + 1) as usize;
    }
    1
}
#[cfg(not(target_arch = "x86_64"))]
fn arch_smt() -> usize {
    1
}

/// The processor's own name (CPUID brand string), trimmed.
#[cfg(target_arch = "x86_64")]
fn cpu_brand() -> alloc::string::String {
    use core::arch::x86_64::__cpuid;
    if __cpuid(0x8000_0000).eax < 0x8000_0004 {
        return alloc::string::String::new();
    }
    let mut bytes = [0u8; 48];
    for (i, leaf) in (0x8000_0002u32..=0x8000_0004).enumerate() {
        let r = __cpuid(leaf);
        for (j, v) in [r.eax, r.ebx, r.ecx, r.edx].iter().enumerate() {
            bytes[i * 16 + j * 4..i * 16 + j * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(48);
    let text = core::str::from_utf8(&bytes[..end]).unwrap_or("");
    // Some brands pad with spaces; squeeze them.
    let mut out = alloc::string::String::new();
    for w in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    out
}
#[cfg(not(target_arch = "x86_64"))]
fn cpu_brand() -> alloc::string::String {
    alloc::string::String::new()
}

extern "C" {
    static __kernel_start: u8;
    static __kernel_end: u8;
}

fn kernel_image() -> (u64, u64) {
    (core::ptr::addr_of!(__kernel_start) as u64, core::ptr::addr_of!(__kernel_end) as u64)
}

/// Frame allocator self-test, the same on every architecture.
fn frame_test() -> bool {
    use mem::{frame, PAGE_SIZE};
    let before = frame::free_frames();
    let (ks, ke) = kernel_image();
    let (Some(a), Some(b), Some(c)) = (frame::alloc(), frame::alloc(), frame::alloc()) else {
        return false;
    };
    let fresh = |x: u64| x % PAGE_SIZE == 0 && x >= 0x10_0000 && !(ks..ke).contains(&x);
    let mut ok = a != b && b != c && a != c && fresh(a) && fresh(b) && fresh(c);
    ok &= frame::free_frames() == before - 3;
    // The frame must be real, writable RAM.
    unsafe {
        let p = b as *mut u64;
        p.write_volatile(0x4E45_4F21);
        ok &= p.read_volatile() == 0x4E45_4F21;
    }
    // A freed frame is the next one handed out (lowest first).
    frame::free(b);
    ok &= frame::alloc() == Some(b);
    for x in [a, b, c] {
        frame::free(x);
    }
    ok && frame::free_frames() == before
}

fn heap_test() -> bool {
    use alloc::{boxed::Box, string::String, vec::Vec};
    use core::alloc::Layout;
    let before = mem::heap::stats();

    // A growing vector: forces reallocation and heap growth.
    let mut v: Vec<u64> = Vec::new();
    for i in 0..100_000u64 {
        v.push(i);
    }
    let mut ok = v.iter().sum::<u64>() == 100_000 * 99_999 / 2;
    drop(v);

    // Many small boxes; free every other one, refill the holes, check contents.
    let mut boxes: Vec<Option<Box<[u8; 100]>>> = (0..1000).map(|i| Some(Box::new([i as u8; 100]))).collect();
    for b in boxes.iter_mut().step_by(2) {
        *b = None;
    }
    for (i, b) in boxes.iter_mut().enumerate().step_by(2) {
        *b = Some(Box::new([(i as u8).wrapping_add(7); 100]));
    }
    for (i, b) in boxes.iter().enumerate() {
        let want = if i % 2 == 0 { (i as u8).wrapping_add(7) } else { i as u8 };
        ok &= b.as_ref().is_some_and(|b| b.iter().all(|&x| x == want));
    }
    drop(boxes);

    // Page-aligned allocation.
    unsafe {
        let layout = Layout::from_size_align(5000, 4096).unwrap();
        let p = alloc::alloc::alloc(layout);
        ok &= !p.is_null() && p as usize % 4096 == 0;
        if !p.is_null() {
            p.write_bytes(0xAB, 5000);
            alloc::alloc::dealloc(p, layout);
        }
    }

    let mut s = String::from("Neo");
    s.push_str(" Boing");
    ok &= s == "Neo Boing";
    drop(s);

    // Everything the test took was given back, and merged again: the free
    // space did not split into more pieces than before.
    let st = mem::heap::stats();
    ok && st.mapped > 0 && st.free - before.free == st.mapped - before.mapped && st.blocks <= before.blocks.max(1)
}

/// Recurses until the stack runs into the guard page.
#[allow(unconditional_recursion)]
#[inline(never)]
fn overflow_stack(depth: u64) -> u64 {
    let mut pad = [depth; 64];
    let pad = core::hint::black_box(&mut pad);
    pad[0] + overflow_stack(depth + 1) + pad[63]
}

/// Takes over the boot image, if the loader gave one, and reports it.
fn init_bootfs(range: Option<(u64, u64)>) {
    let Some((start, end)) = range else {
        kprintln!("No boot image.");
        return;
    };
    match unsafe { bootfs::init(start, end) } {
        Ok(fs) => {
            kprintln!("Boot image at {:#x}: {} files, {} KiB", start, fs.files().count(), fs.size() / 1024);
            // Step 342: the system volume checked against its SHA-256 list.
            if !syscheck::self_test() {
                kprintln!("Self-test: SHA-256 FAILED");
            }
            kprintln!("{}", syscheck::boot_line());
        }
        Err(e) => kprintln!("Boot image at {:#x} refused: {}", start, e),
    }
}

/// Looks for a disk and reports it: a virtio disk, or on a PC an NVMe disk
/// when there is no virtio one. SATA disks (step 684) are found too, read
/// only. With `neo.root=<GUID>` (an installed Neo, steps 677 and 685)
/// DH0: is the Neo partition of the NVMe or a SATA disk.
#[cfg_attr(not(target_arch = "x86_64"), allow(unused_variables))]
fn init_disk(cmdline: &str) {
    #[cfg(target_arch = "x86_64")]
    {
        let n = ahci::init();
        for line in ahci::lines() {
            kprintln!("{}", line);
        }
        let (controllers, drives) = ahci::seen();
        if controllers > 0 && n == 0 {
            kprintln!(
                "SATA: {} AHCI controller{}, no SATA disk{}.",
                controllers,
                if controllers == 1 { "" } else { "s" },
                if drives > 0 { " (a CD or DVD drive is left alone)" } else { "" }
            );
        }
    }
    match virtio_blk::init() {
        Some(Ok(sectors)) => {
            kprintln!("Disk: virtio, {} sectors ({} KiB)", sectors, sectors * virtio_blk::SECTOR as u64 / 1024)
        }
        Some(Err(e)) => kprintln!("Disk found but not usable: {}", e),
        None => {
            #[cfg(target_arch = "x86_64")]
            {
                let nv = nvme::init();
                match nv {
                    Some(Ok(sectors)) => {
                        kprintln!(
                            "Disk: NVMe, {} sectors ({} MiB){}",
                            sectors,
                            sectors * nvme::SECTOR as u64 / (1024 * 1024),
                            if nvme::blank() {
                                ", blank disk, used as DH0:"
                            } else if nvme::writable() {
                                ""
                            } else {
                                ", read only (not a Neo disk)"
                            }
                        );
                        let q = nvme::queues().len();
                        kprintln!(
                            "NVMe: {} I/O queue{} (one for each processor, step 298), up to {} KiB a command.",
                            q,
                            if q == 1 { "" } else { "s" },
                            nvme::max_transfer() / 1024
                        );
                        if nvme::writable() {
                            return;
                        }
                    }
                    Some(Err(e)) => kprintln!("NVMe disk found but not usable: {}", e),
                    None => {}
                }
                match install::find_root(cmdline) {
                    Some(Ok((dev, first, count, number))) => {
                        let name = match dev {
                            blockdev::Dev::Sata(i) => {
                                virtio_blk::set_window_sata(i as usize, first, count);
                                alloc::format!("SATA{}", i)
                            }
                            _ => {
                                virtio_blk::set_window(first, count);
                                alloc::string::String::from("NVMe")
                            }
                        };
                        kprintln!(
                            "DH0: is the Neo partition (partition {} of the {} disk, {} MiB); the rest of the disk stays read only.",
                            number,
                            name,
                            count * nvme::SECTOR as u64 >> 20
                        );
                        return;
                    }
                    Some(Err(e)) => kprintln!("neo.root: {}.", e),
                    None => {}
                }
                if matches!(nv, Some(Ok(_))) || ahci::count() > 0 {
                    virtio_blk::enable_ram_disk();
                    kprintln!(
                        "DH0: is a {} MiB memory disk (the {} left untouched).",
                        virtio_blk::RAM_BYTES >> 20,
                        if matches!(nv, Some(Ok(_))) { "NVMe disk is" } else { "SATA disks are" }
                    );
                    return;
                }
                if nv.is_some() {
                    return;
                }
            }
            kprintln!("No disk.");
        }
    }
}

/// Starts Neo DOS from the boot image with its handles: 0 the boot image,
/// 1 the console, 2 the disk (when there is one). Waits for it to end and
/// leaves QEMU: exit status 33 when it ended normally.
fn run_shell() {
    let Some(file) = bootfs::image().and_then(|fs| fs.find("bin/neodos")) else {
        kprintln!("No bin/neodos in the boot image.");
        arch::exit_qemu(false);
        return;
    };
    use process::{Cap, Volume};
    let mut caps = alloc::vec![Cap::Dir(Volume::Boot), Cap::Console];
    // DH0: is handle 2 (or a placeholder that answers as no volume), RAM:
    // and RAD: are 3 and 4, so Neo DOS finds them at fixed places.
    caps.push(Cap::Dir(if virtio_blk::sectors().is_some() { Volume::Disk } else { Volume::Absent }));
    caps.push(Cap::Dir(Volume::Ram));
    caps.push(Cap::Dir(Volume::Rad));
    // USB0:, USB1:, DH1: and DH2: are 5, 6, 7 and 8 (steps 526 and 344,
    // DH2: the DATA disk): there when a stick or a partition is mounted.
    for k in 0..4 {
        caps.push(Cap::Dir(Volume::Mounted(k)));
    }
    // The display service draws the desk and keeps running beside Neo DOS;
    // the kernel holds its control port and stops it when Neo DOS ends.
    let screen = display::start();
    display::keep(screen.clone());
    // Neo DOS also shows in a window on the desk.
    let terminal = screen.as_ref().and_then(|_| display::start_terminal());
    // On a PC the keyboard service lets Neo DOS read the PS/2 keyboard too,
    // and moves the pointer with the PS/2 mouse.
    #[cfg(target_arch = "x86_64")]
    if let Some(kb) = bootfs::image().and_then(|fs| fs.find("bin/keyboard")) {
        if let Err(e) = process::spawn_elf("keyboard", kb, start_x86_64::ps2_caps(), false) {
            kprintln!("Keyboard service refused: {}", e);
        }
    }
    #[cfg(target_arch = "x86_64")]
    usbblue::desk_starts();
    // The reset keys, in the boot log too (the owner's choice, 2 December
    // 2026: Shift+Alt+Alt said in more than one place).
    kprintln!("Restart keys: Shift+Alt+Alt or Ctrl+Alt+Del (soft), left Shift + right Shift + Esc (hard).");
    // Neo DOS may look ports up by name, so the programs it starts can
    // find the display service and open windows.
    // Said just before Neo DOS starts: once it runs, its banner and prompt
    // go out on another processor, and a kernel line printed after the
    // start can land in the middle of the prompt (the USB typing test then
    // finds the typed text on its own line).
    #[cfg(target_arch = "x86_64")]
    start_x86_64::boot_time("the desk and Neo DOS start");
    match process::spawn_elf("neodos", file, caps, true) {
        Ok(id) => {
            let code = process::wait(id);
            kprintln!(
                "Neo DOS ended (code {}), {} input interrupts.",
                code,
                input::IRQS.load(core::sync::atomic::Ordering::Relaxed)
            );
            let (x, y, _) = pointer::position();
            kprintln!(
                "Pointer: {} moves, at ({}, {}).",
                pointer::MOVES.load(core::sync::atomic::Ordering::Relaxed),
                x,
                y
            );
            let wheel = pointer::WHEEL.load(core::sync::atomic::Ordering::Relaxed);
            if wheel != 0 {
                kprintln!("Wheel: {} steps in all (positive: up).", wheel);
            }
            #[cfg(target_arch = "x86_64")]
            if usb::PLUGGED.load(core::sync::atomic::Ordering::Relaxed) > 0 {
                kprintln!(
                    "USB hot-plug: {} plugged in, {} pulled out.",
                    usb::PLUGGED.load(core::sync::atomic::Ordering::Relaxed),
                    usb::UNPLUGGED.load(core::sync::atomic::Ordering::Relaxed)
                );
            }
            #[cfg(target_arch = "x86_64")]
            if usb::reading() || usb::PLUGGED.load(core::sync::atomic::Ordering::Relaxed) > 0 {
                kprintln!(
                    "USB: {} keys, {} mouse reports, {} interrupts.",
                    usb::KEYS.load(core::sync::atomic::Ordering::Relaxed),
                    usb::MOUSE_REPORTS.load(core::sync::atomic::Ordering::Relaxed),
                    usb::INTERRUPTS.load(core::sync::atomic::Ordering::Relaxed)
                );
            }
            if let Some(service) = display::kept() {
                let s = display::stop(service, true);
                kprintln!(
                    "Display service stopped after {} clock redraws; Dijana gave {} tip{} and said good night.",
                    s.redraws,
                    s.tips,
                    if s.tips == 1 { "" } else { "s" }
                );
            }
            if let Some(id) = terminal {
                kprintln!("Terminal showed {} bytes.", process::wait(id));
            }
            // The Neo menu's Restart (step 138): the PC starts again.
            #[cfg(target_arch = "x86_64")]
            if input::RESTART.load(core::sync::atomic::Ordering::Relaxed) {
                kprintln!("Restarting.");
                arch::reset(false);
            }
            #[cfg(not(target_arch = "x86_64"))]
            if input::RESTART.load(core::sync::atomic::Ordering::Relaxed) {
                kprintln!("Restart is not there yet on ARM: switching off instead.");
            }
            arch::exit_qemu(code == 0);
            // Not in QEMU's test setup: switch a real PC off.
            #[cfg(target_arch = "x86_64")]
            {
                kprintln!("Switching off.");
                acpi::power_off();
            }
        }
        Err(e) => {
            kprintln!("Neo DOS refused: {}", e);
            arch::exit_qemu(false);
        }
    }
}

/// The Guru Meditation number of a kernel stop, set by the CPU exception
/// handlers just before they panic: (what went wrong, where). 0 = a panic
/// in the kernel's own code; the number then carries the source line.
static GURU: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Remembers what stopped the kernel (exception or class `code` at `pc`)
/// for the Guru Meditation line of the panic screen.
pub fn set_guru(code: u64, pc: u64) {
    GURU.store(((code & 0x7fff_ffff) << 32) | (pc & 0xffff_ffff), core::sync::atomic::Ordering::Relaxed);
}

/// The Guru Meditation number of a kernel stop: bit 31 of the first half
/// is set, as on the Amiga's dead-end alerts (the system cannot go on);
/// the rest is the CPU exception (or 0 for a panic in the kernel's own
/// code), the second half the low half of the address or the source line.
fn kernel_guru(line: u32) -> (u32, u32) {
    let g = GURU.load(core::sync::atomic::Ordering::Relaxed);
    if g == 0 {
        (0x8000_0000, line)
    } else {
        (0x8000_0000 | (g >> 32) as u32, g as u32)
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    fbcon::resume();
    kprintln!("FORTRESS PANIC: {}", info.message());
    let line = info.location().map_or(0, |l| l.line());
    if let Some(loc) = info.location() {
        kprintln!("  at {}:{}", loc.file(), loc.line());
    }
    // The Guru Meditation box (docs/AMIGA.md A11): calm, no red, no
    // blinking, after the real reason. ASCII only: the kernel's screen
    // font has no other letters. Inspired by: Guru Meditation (AmigaOS
    // 1.x, 1985) and the Grim Reaper (AmigaOS 4.0, 2006).
    let (a, b) = kernel_guru(line);
    kprintln!("  +------------------------------------------------------------+");
    kprintln!("  |  Software Failure. The system has to stop.                 |");
    kprintln!("  |  Guru Meditation #{:08X}.{:08X}                        |", a, b);
    kprintln!("  |  Write the number down, then switch off or press reset.    |");
    kprintln!("  |  Softverska greska. Sistem mora da stane. Zapisi broj.     |");
    kprintln!("  +------------------------------------------------------------+");
    // A wink at Plan 9 from Outer Space and The Hitchhiker's Guide
    // (docs/EASTER-EGGS.md); the lines above are the ones to read.
    kprintln!("  Don't panic: something went wrong with the universe.");
    arch::exit_qemu(false);
    arch::halt()
}
