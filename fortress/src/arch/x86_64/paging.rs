//! The kernel's own page tables (4-level, x86_64).
//!
//! For now physical memory is identity mapped, from 0 up to at least 4 GiB
//! (so device registers below 4 GiB are reachable) or the end of RAM if that
//! is higher. 2 MiB pages are used everywhere except around the kernel image,
//! which gets 4 KiB pages so that single pages can be left out: the page
//! under the boot stack stays unmapped as a guard.

use crate::mem::{frame, PAGE_SIZE};
use core::arch::asm;

const PRESENT: u64 = 1 << 0;
const WRITABLE: u64 = 1 << 1;
const USER: u64 = 1 << 2;
const HUGE: u64 = 1 << 7;
/// Bit 9 is free for the system: marks device memory, which is not RAM
/// and must never go back to the frame allocator.
const DEVICE: u64 = 1 << 9;
/// PWT: with PCD clear it selects PAT entry 1 (write-combining, see `pat_init`).
const WRITE_THROUGH: u64 = 1 << 3;
const ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;
/// G: a kernel page stays in the TLB over a CR3 switch (step 498).
const GLOBAL_BIT: u64 = 1 << 8;
const NX_BIT: u64 = 1 << 63;
const SIZE_2M: u64 = 2 * 1024 * 1024;

extern "C" {
    static boot_stack_guard: u8;
    static __rodata_start: u8;
}

// Steps 497, 498, 500 and 501: the processor's page protections, turned on
// when it has them. `NX` and `GLOBAL` are the bits put into entries.
static mut NX: u64 = 0;
static mut GLOBAL: u64 = 0;
static mut HUGE_1G: bool = false;
static mut PROTECTION: u32 = 0;
const P_NX: u32 = 1;
const P_GLOBAL: u32 = 2;
const P_SMEP: u32 = 4;
const P_UMIP: u32 = 8;
const P_1G: u32 = 16;
static mut GIB_PAGES: u32 = 0;

/// Turns on NX (EFER.NXE) before the first entry with the bit is written,
/// and notes which other protections the processor has.
fn protect_start(cmdline_off: bool) {
    if cmdline_off {
        return;
    }
    let ext = core::arch::x86_64::__cpuid(0x8000_0000);
    let (nx, gb) = if ext.eax >= 0x8000_0001 {
        let e = core::arch::x86_64::__cpuid(0x8000_0001);
        (e.edx & (1 << 20) != 0, e.edx & (1 << 26) != 0)
    } else {
        (false, false)
    };
    let pge = core::arch::x86_64::__cpuid(1).edx & (1 << 13) != 0;
    unsafe {
        if nx {
            super::wrmsr(0xC000_0080, super::rdmsr(0xC000_0080) | 1 << 11);
            NX = NX_BIT;
            PROTECTION |= P_NX;
        }
        if pge {
            GLOBAL = GLOBAL_BIT;
        }
        HUGE_1G = gb;
    }
}

/// After the kernel's tables are active: CR4.PGE, SMEP and UMIP. The
/// other processors copy CR4 and EFER from this one (smp.rs).
fn protect_finish() {
    let mut cr4: u64;
    unsafe { asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack, preserves_flags)) };
    let max = core::arch::x86_64::__cpuid(0).eax;
    let l7 = if max >= 7 {
        core::arch::x86_64::__cpuid_count(7, 0)
    } else {
        core::arch::x86_64::CpuidResult { eax: 0, ebx: 0, ecx: 0, edx: 0 }
    };
    unsafe {
        if GLOBAL != 0 {
            cr4 |= 1 << 7;
            PROTECTION |= P_GLOBAL;
        }
        if l7.ebx & (1 << 7) != 0 {
            cr4 |= 1 << 20; // SMEP: the kernel never runs a program's code
            PROTECTION |= P_SMEP;
        }
        if l7.ecx & (1 << 2) != 0 {
            cr4 |= 1 << 11; // UMIP: SGDT, SIDT, SLDT, SMSW, STR only in the kernel
            PROTECTION |= P_UMIP;
        }
        if GIB_PAGES > 0 {
            PROTECTION |= P_1G;
        }
        // Step 1255: programs may use SSE2 (the scheduler keeps each
        // thread's registers): CR4.OSFXSR and OSXMMEXCPT; CR0.MP on, EM
        // and TS off.
        cr4 |= 0x600;
        // Step 502: XSAVE for AVX (and AVX-512) in programs; XCR0 is set
        // right after CR4 (xsave_setup).
        if core::arch::x86_64::__cpuid(1).ecx & (1 << 26) != 0 {
            cr4 |= 1 << 18;
        }
        let cr0: u64;
        asm!("mov {}, cr0", out(reg) cr0, options(nomem, nostack, preserves_flags));
        asm!("mov cr0, {}", in(reg) (cr0 | 0x2) & !0xC, options(nostack, preserves_flags));
        asm!("mov cr4, {}", in(reg) cr4, options(nostack, preserves_flags));
    }
    super::xsave_setup();
}

/// One line for BOOTLOG and PROFILE: which page protections are on.
pub fn protection_line() -> alloc::string::String {
    let p = unsafe { PROTECTION };
    let on = |b: u32| if p & b != 0 { "on" } else { "off (not in this processor)" };
    alloc::format!(
        "Page protection: NX {}, global kernel pages {}, SMEP {}, UMIP {}, SMAP not yet; 1 GiB pages: {} (steps 497 to 501).",
        on(P_NX),
        on(P_GLOBAL),
        on(P_SMEP),
        on(P_UMIP),
        if p & P_1G != 0 { alloc::format!("{} in use", unsafe { GIB_PAGES }) } else { "not used".into() }
    )
}

/// The self-test of steps 497 to 501: the bits in the entries match what
/// is on (data and stack pages NX, the kernel's code not, globals only in
/// the kernel's part).
pub fn protection_test() -> bool {
    let space = kernel_space();
    let code = protection_test as *const () as u64;
    let data = core::ptr::addr_of!(NX) as u64;
    let (Some(ec), Some(ed)) = (space.entry(code), space.entry(data)) else { return false };
    let nx = unsafe { NX };
    let g = unsafe { GLOBAL };
    let mut user = AddressSpace::new_user();
    let Some(f) = frame::alloc() else { return false };
    user.map_user_4k(USER_START, f, true);
    user.map_user_4k(USER_START + PAGE_SIZE, f, false);
    let ud = user.entry(USER_START).unwrap_or(0);
    let uc = user.entry(USER_START + PAGE_SIZE).unwrap_or(0);
    let ok = ec & NX_BIT == 0
        && ed & NX_BIT == nx
        && ec & GLOBAL_BIT == g
        && ud & NX_BIT == nx
        && uc & NX_BIT == 0
        && ud & GLOBAL_BIT == 0;
    // The frame is the space's own; destroy_user frees it (once).
    user.unmap_both_for_test(USER_START + PAGE_SIZE);
    user.destroy_user();
    ok
}

pub fn guard_page() -> u64 {
    core::ptr::addr_of!(boot_stack_guard) as u64
}

/// Physical memory is identity mapped, so a table's address is its pointer.
fn table(phys: u64) -> &'static mut [u64; 512] {
    unsafe { &mut *(phys as *mut [u64; 512]) }
}

fn new_table() -> u64 {
    let f = frame::alloc().expect("out of memory for page tables");
    table(f).fill(0);
    f
}

/// Returns the next-level table under `entry`, creating it if missing.
fn next(entry: &mut u64) -> &'static mut [u64; 512] {
    next_with(entry, 0)
}

/// Like `next`, also setting `extra` flags (USER) on the entry.
fn next_with(entry: &mut u64, extra: u64) -> &'static mut [u64; 512] {
    if *entry & PRESENT == 0 {
        *entry = new_table() | PRESENT | WRITABLE;
    }
    *entry |= extra;
    assert!(*entry & HUGE == 0, "huge page where a table was expected");
    table(*entry & ADDR_MASK)
}

fn idx(virt: u64, level: u32) -> usize {
    ((virt >> (12 + 9 * level)) & 0x1FF) as usize
}

/// A large page: 2 MiB.
pub const LARGE: u64 = 2 << 20;

pub struct AddressSpace {
    pml4: u64,
}

impl AddressSpace {
    pub fn new() -> Self {
        AddressSpace { pml4: new_table() }
    }

    pub fn map_4k(&mut self, virt: u64, phys: u64, flags: u64) {
        let pdpt = next(&mut table(self.pml4)[idx(virt, 3)]);
        let pd = next(&mut pdpt[idx(virt, 2)]);
        let pt = next(&mut pd[idx(virt, 1)]);
        pt[idx(virt, 0)] = phys | flags | PRESENT;
    }

    /// Maps a page that user mode (ring 3) may use.
    pub fn map_user_4k(&mut self, virt: u64, phys: u64, writable: bool) {
        assert!(is_user(virt), "{:#x} is not a user address", virt);
        let pdpt = next_with(&mut table(self.pml4)[idx(virt, 3)], USER);
        let pd = next_with(&mut pdpt[idx(virt, 2)], USER);
        let pt = next_with(&mut pd[idx(virt, 1)], USER);
        // W^X: a writable page is never executable (step 497).
        let w = if writable { WRITABLE | unsafe { NX } } else { 0 };
        pt[idx(virt, 0)] = phys | w | USER | PRESENT;
    }

    /// Maps a page of device memory (a framebuffer, say) for the program:
    /// writable, never executable and never freed with the space.
    pub fn map_user_device_4k(&mut self, virt: u64, phys: u64) {
        assert!(is_user(virt), "{:#x} is not a user address", virt);
        let pdpt = next_with(&mut table(self.pml4)[idx(virt, 3)], USER);
        let pd = next_with(&mut pdpt[idx(virt, 2)], USER);
        let pt = next_with(&mut pd[idx(virt, 1)], USER);
        pt[idx(virt, 0)] = phys | DEVICE | WRITABLE | USER | PRESENT | unsafe { NX };
    }

    /// Maps a page of a framebuffer for the program, write-combining: PWT
    /// alone selects PAT entry 1, which `pat_init` makes WC (step 125).
    pub fn map_user_framebuffer_4k(&mut self, virt: u64, phys: u64) {
        self.map_user_device_4k(virt, phys);
        let pt = next_with(
            &mut next_with(&mut next_with(&mut table(self.pml4)[idx(virt, 3)], USER)[idx(virt, 2)], USER)[idx(virt, 1)],
            USER,
        );
        pt[idx(virt, 0)] |= WRITE_THROUGH;
    }

    /// Maps shared memory for user mode, writable; like device memory it is
    /// not freed with the space (its owner, `process::Shared`, frees it).
    pub fn map_user_shared_4k(&mut self, virt: u64, phys: u64) {
        self.map_user_device_4k(virt, phys);
    }

    /// Shared memory with one 2 MiB page (step 1481): fewer entries for the
    /// processor to look up. Both addresses are 2 MiB aligned, and
    /// `large_fits` said yes.
    pub fn map_user_shared_2m(&mut self, virt: u64, phys: u64) {
        assert!(is_user(virt) && (virt | phys) % LARGE == 0, "{:#x} is not a large user address", virt);
        let pdpt = next_with(&mut table(self.pml4)[idx(virt, 3)], USER);
        let pd = next_with(&mut pdpt[idx(virt, 2)], USER);
        pd[idx(virt, 1)] = phys | DEVICE | WRITABLE | USER | PRESENT | HUGE | unsafe { NX };
    }

    /// True if nothing, not even a table of small pages, is at `virt`'s
    /// 2 MiB.
    pub fn large_fits(&self, virt: u64) -> bool {
        let mut t = table(self.pml4);
        for level in (2..=3).rev() {
            let e = t[idx(virt, level)];
            if e & PRESENT == 0 {
                return true;
            }
            t = table(e & ADDR_MASK);
        }
        t[idx(virt, 1)] & PRESENT == 0
    }

    /// True if `[virt, virt + len)` is mapped for user mode in this space
    /// (and writable by the program, when `write` is set).
    pub fn user_range_ok(&self, virt: u64, len: u64, write: bool) -> bool {
        let Some(end) = virt.checked_add(len) else { return false };
        if !is_user(virt) || (len > 0 && !is_user(end - 1)) {
            return false;
        }
        let mut p = virt & !(PAGE_SIZE - 1);
        while p < end {
            match self.user_entry(p) {
                Some(e) if !write || e & WRITABLE != 0 => {}
                _ => return false,
            }
            p += PAGE_SIZE;
        }
        true
    }

    /// Takes a page of device or shared memory out of the program's space
    /// (the memory itself belongs to someone else and is not freed here).
    /// Returns whether it was mapped.
    pub fn unmap_user_4k(&mut self, virt: u64) -> bool {
        if self.user_entry(virt).is_none_or(|e| e & DEVICE == 0) {
            return false;
        }
        let mut t = table(self.pml4);
        for level in (1..=3).rev() {
            let e = t[idx(virt, level)];
            if e & HUGE != 0 {
                // A large page goes whole, with its first small one.
                if virt % LARGE == 0 {
                    t[idx(virt, level)] = 0;
                    unsafe { asm!("invlpg [{}]", in(reg) virt, options(nostack, preserves_flags)) };
                }
                return true;
            }
            t = table(e & ADDR_MASK);
        }
        t[idx(virt, 0)] = 0;
        unsafe { asm!("invlpg [{}]", in(reg) virt, options(nostack, preserves_flags)) };
        true
    }

    fn user_entry(&self, virt: u64) -> Option<u64> {
        let mut t = table(self.pml4);
        for level in (1..=3).rev() {
            let e = t[idx(virt, level)];
            if e & PRESENT == 0 || e & USER == 0 {
                return None;
            }
            if e & HUGE != 0 {
                return Some(e); // 2 MiB of shared memory (step 1481)
            }
            t = table(e & ADDR_MASK);
        }
        let e = t[idx(virt, 0)];
        (e & PRESENT != 0 && e & USER != 0).then_some(e)
    }

    /// The last-level entry for `virt` (a 4 KiB, 2 MiB or 1 GiB page).
    pub fn entry(&self, virt: u64) -> Option<u64> {
        let mut t = table(self.pml4);
        for level in (1..=3).rev() {
            let e = t[idx(virt, level)];
            if e & PRESENT == 0 {
                return None;
            }
            if e & HUGE != 0 {
                return Some(e);
            }
            t = table(e & ADDR_MASK);
        }
        let e = t[idx(virt, 0)];
        (e & PRESENT != 0).then_some(e)
    }

    /// For the self-test: drops a second mapping of a frame so the frame
    /// is freed once.
    fn unmap_both_for_test(&mut self, virt: u64) {
        let mut t = table(self.pml4);
        for level in (1..=3).rev() {
            t = table(t[idx(virt, level)] & ADDR_MASK);
        }
        t[idx(virt, 0)] = 0;
    }

    /// A new address space for a program: shares every kernel mapping
    /// (supervisor-only, so the program cannot touch them) and has an
    /// empty user part.
    pub fn new_user() -> Self {
        let space = AddressSpace::new();
        let kernel = table(kernel_space().pml4);
        let mine = table(space.pml4);
        for i in 0..512 {
            if !(USER_PML4_FIRST..=USER_PML4_LAST).contains(&i) {
                mine[i] = kernel[i];
            }
        }
        space
    }

    /// Frees every frame of the user part and the top-level table.
    /// The space must not be active.
    pub fn destroy_user(self) {
        fn free_level(t: u64, level: u32) {
            for &e in table(t).iter() {
                if e & PRESENT == 0 {
                    continue;
                }
                if level > 1 && e & HUGE != 0 {
                    continue; // shared memory: its owner frees it
                }
                if level > 1 {
                    free_level(e & ADDR_MASK, level - 1);
                } else if e & DEVICE == 0 {
                    frame::free(e & ADDR_MASK);
                }
            }
            frame::free(t);
        }
        let top = table(self.pml4);
        for i in USER_PML4_FIRST..=USER_PML4_LAST {
            if top[i] & PRESENT != 0 {
                free_level(top[i] & ADDR_MASK, 3);
            }
        }
        frame::free(self.pml4);
    }

    pub fn root(&self) -> u64 {
        self.pml4
    }

    pub fn map_2m(&mut self, virt: u64, phys: u64, flags: u64) {
        let pdpt = next(&mut table(self.pml4)[idx(virt, 3)]);
        let pd = next(&mut pdpt[idx(virt, 2)]);
        pd[idx(virt, 1)] = phys | flags | PRESENT | HUGE;
    }

    /// Walks the tables; returns the physical address `virt` maps to.
    pub fn translate(&self, virt: u64) -> Option<u64> {
        let mut t = table(self.pml4);
        for level in (1..=3).rev() {
            let e = t[idx(virt, level)];
            if e & PRESENT == 0 {
                return None;
            }
            if e & HUGE != 0 {
                let size = 1u64 << (12 + 9 * level);
                return Some((e & ADDR_MASK & !(size - 1)) + (virt & (size - 1)));
            }
            t = table(e & ADDR_MASK);
        }
        let e = t[idx(virt, 0)];
        (e & PRESENT != 0).then(|| (e & ADDR_MASK) + (virt & (PAGE_SIZE - 1)))
    }

    pub fn activate(&self) {
        unsafe { asm!("mov cr3, {}", in(reg) self.pml4, options(nostack, preserves_flags)) };
    }
}

/// Programs live in PML4 slots 1..=255 (512 GiB up to the end of the lower
/// half). Slot 0 is the kernel's identity map; the upper half is kernel only.
const USER_PML4_FIRST: usize = 1;
const USER_PML4_LAST: usize = 255;
pub const USER_START: u64 = (USER_PML4_FIRST as u64) << 39;
pub const USER_END: u64 = ((USER_PML4_LAST as u64) + 1) << 39;

pub fn is_user(virt: u64) -> bool {
    (USER_START..USER_END).contains(&virt)
}

/// Makes `root` the active top-level table, if it is not already.
pub fn activate_root(root: u64) {
    let cur: u64;
    unsafe { asm!("mov {}, cr3", out(reg) cur, options(nomem, nostack, preserves_flags)) };
    if cur & ADDR_MASK != root {
        unsafe { asm!("mov cr3, {}", in(reg) root, options(nostack, preserves_flags)) };
    }
}

static mut KERNEL_SPACE: Option<AddressSpace> = None;

pub fn kernel_space() -> &'static AddressSpace {
    unsafe { (*core::ptr::addr_of!(KERNEL_SPACE)).as_ref().expect("paging not set up") }
}

/// Maps one 4 KiB page into the kernel's address space (writable).
/// The page must not be mapped yet, so no TLB flush is needed.
pub fn map_kernel_page(virt: u64, phys: u64) {
    let space = unsafe { (*core::ptr::addr_of_mut!(KERNEL_SPACE)).as_mut().expect("paging not set up") };
    assert!(space.translate(virt).is_none(), "page {:#x} already mapped", virt);
    space.map_4k(virt, phys, WRITABLE | unsafe { NX | GLOBAL });
}

/// Write-through and cache-disable: device registers must not be cached.
const UNCACHED: u64 = 1 << 3 | 1 << 4;

/// Device registers outside the identity map are mapped here, in the
/// kernel half: PML4 slot 256, 512 GiB of addresses handed out in order.
const DEVICE_WINDOW: u64 = 0xFFFF_8000_0000_0000;
const DEVICE_WINDOW_SIZE: u64 = 1 << 39;
static mut DEVICE_NEXT: u64 = DEVICE_WINDOW;
static mut IDENTITY_END: u64 = 0;

/// Makes device memory `addr..addr + size` reachable by the kernel and
/// returns the address to use. Below the end of the identity map that is
/// `addr` itself; registers above it (a 64-bit BAR that UEFI firmware put
/// high) get uncached pages in the device window.
pub fn map_device(addr: u64, size: u64) -> Result<u64, &'static str> {
    let end = addr.checked_add(size).ok_or("device range wraps")?;
    if end <= unsafe { IDENTITY_END } {
        return Ok(addr);
    }
    let space = unsafe { (*core::ptr::addr_of_mut!(KERNEL_SPACE)).as_mut().ok_or("paging not set up")? };
    let first = addr & !(PAGE_SIZE - 1);
    let len = (end - first).next_multiple_of(PAGE_SIZE);
    let virt = unsafe { DEVICE_NEXT };
    if virt + len > DEVICE_WINDOW + DEVICE_WINDOW_SIZE {
        return Err("device window full");
    }
    unsafe { DEVICE_NEXT = virt + len };
    for off in (0..len).step_by(PAGE_SIZE as usize) {
        space.map_4k(virt + off, first + off, WRITABLE | UNCACHED | DEVICE | unsafe { NX | GLOBAL });
    }
    Ok(virt + (addr - first))
}

/// Maps a framebuffer for the kernel, write-combining (PWT alone selects
/// PAT entry 1, which `pat_init` makes WC), always in the device window:
/// the identity map would take the firmware's MTRR type, uncached on most
/// PCs. Writes are gathered into bursts instead of one trip per pixel
/// (step 444: the boot log on the screen of a real PC).
pub fn map_device_wc(addr: u64, size: u64) -> Result<u64, &'static str> {
    let end = addr.checked_add(size).ok_or("device range wraps")?;
    let space = unsafe { (*core::ptr::addr_of_mut!(KERNEL_SPACE)).as_mut().ok_or("paging not set up")? };
    let first = addr & !(PAGE_SIZE - 1);
    let len = (end - first).next_multiple_of(PAGE_SIZE);
    let virt = unsafe { DEVICE_NEXT };
    if virt + len > DEVICE_WINDOW + DEVICE_WINDOW_SIZE {
        return Err("device window full");
    }
    unsafe { DEVICE_NEXT = virt + len };
    for off in (0..len).step_by(PAGE_SIZE as usize) {
        space.map_4k(virt + off, first + off, WRITABLE | WRITE_THROUGH | DEVICE | unsafe { NX | GLOBAL });
    }
    Ok(virt + (addr - first))
}

/// Builds and switches to the kernel's page tables. Returns the mapped size.
pub fn init(ram_end: u64, kernel_end: u64, protect_off: bool) -> u64 {
    protect_start(protect_off);
    let limit = ram_end.max(4 << 30).next_multiple_of(SIZE_2M);
    let small_end = kernel_end.next_multiple_of(SIZE_2M);
    let guard = guard_page();
    let rodata = core::ptr::addr_of!(__rodata_start) as u64;
    let (nx, g) = unsafe { (NX, GLOBAL) };
    let mut space = AddressSpace::new();

    let mut a = 0;
    while a < limit {
        if a < small_end {
            for p in (a..a + SIZE_2M).step_by(PAGE_SIZE as usize) {
                if p != guard {
                    // Below the kernel (the processors' start code) and the
                    // kernel's code stay executable; its read-only data,
                    // data, stacks and the frames after it do not (497).
                    let x = if p >= rodata { nx } else { 0 };
                    space.map_4k(p, p, WRITABLE | g | x);
                }
            }
        } else if unsafe { HUGE_1G } && a >= 4 << 30 && a % (1 << 30) == 0 && a + (1 << 30) <= ram_end {
            // Step 501: a whole GiB of RAM in one entry, only above 4 GiB:
            // below it RAM and device registers share a GiB, and one page
            // over two memory types would make it all uncached.
            let pdpt = next(&mut table(space.pml4)[idx(a, 3)]);
            pdpt[idx(a, 2)] = a | WRITABLE | g | nx | PRESENT | HUGE;
            unsafe { GIB_PAGES += 1 };
            a += 1 << 30;
            continue;
        } else {
            let x = if a >= 4 << 30 { nx } else { 0 };
            space.map_2m(a, a, WRITABLE | g | x);
        }
        a += SIZE_2M;
    }
    // The device window's top table exists from the start, so every
    // program's address space shares it and sees later mappings.
    next(&mut table(space.pml4)[idx(DEVICE_WINDOW, 3)]);
    space.activate();
    unsafe {
        *core::ptr::addr_of_mut!(KERNEL_SPACE) = Some(space);
        IDENTITY_END = limit;
    }
    protect_finish();
    limit
}
