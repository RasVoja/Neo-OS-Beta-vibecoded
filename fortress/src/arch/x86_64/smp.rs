//! Starting the other processors (application processors, APs).
//!
//! The ACPI tables (MADT) list every processor's local APIC ID. Each one
//! other than the boot processor is started with the INIT, SIPI, SIPI
//! sequence: it wakes in 16-bit real mode at the start of a page below
//! 1 MiB, where a small trampoline (copied there) loads a GDT, turns on
//! PAE, long mode and paging with a copy of the kernel's top page table
//! (also below 4 GiB, as CR3 is loaded in 32-bit code), and jumps to Rust:
//! `ap_main` gives it a GDT and TSS of its own, the shared IDT, the
//! kernel's real page tables and its local APIC, then hands it to
//! `crate::smp::worker`, which runs jobs from its queue.
//!
//! The processors are started one after the other: the trampoline's stack
//! and number fields are filled in for the next one only once the one
//! before is running.

use super::{apic, gdt, idt, paging};
use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicBool, Ordering};

global_asm!(
    r#"
    .pushsection .text
    .global ap_tramp_start
    .global ap_tramp_end
    .global ap_tramp_long
    .global ap_gdt
    .global ap_gdtr
    .global ap_farptr
    .global ap_cr3
    .global ap_efer
    .global ap_stack
    .global ap_entry
    .global ap_cpu
    .code16
ap_tramp_start:
    cli
    cld
    movw %cs, %ax
    movw %ax, %ds
    lgdtl (ap_gdtr - ap_tramp_start)
    movl $0x20, %eax                  /* PAE */
    movl %eax, %cr4
    movl (ap_cr3 - ap_tramp_start), %eax
    movl %eax, %cr3
    movl $0xC0000080, %ecx            /* EFER: long mode (and NX if the boot CPU has it) */
    movl (ap_efer - ap_tramp_start), %eax
    xorl %edx, %edx
    wrmsr
    movl $0x80000011, %eax            /* paging, ET, protection: straight into long mode */
    movl %eax, %cr0
    ljmpl *(ap_farptr - ap_tramp_start)
    .code64
ap_tramp_long:
    movw $0x10, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %ss
    xorw %ax, %ax
    movw %ax, %fs
    movw %ax, %gs
    movq ap_stack(%rip), %rsp
    movq ap_cpu(%rip), %rdi
    movq ap_entry(%rip), %rax
    xorq %rbp, %rbp
    callq *%rax
1:  cli
    hlt
    jmp 1b
    .balign 8
ap_gdt:
    .quad 0
    .quad 0x00AF9A000000FFFF          /* 0x08 code, 64-bit */
    .quad 0x00CF92000000FFFF          /* 0x10 data */
ap_gdtr:
    .word 23
    .long 0                           /* filled in: where ap_gdt is */
    .balign 4
ap_farptr:
    .long 0                           /* filled in: where ap_tramp_long is */
    .word 0x08
    .balign 4
ap_cr3:
    .long 0
ap_efer:
    .long 0
    .balign 8
ap_stack:
    .quad 0
ap_entry:
    .quad 0
ap_cpu:
    .quad 0
ap_tramp_end:
    .popsection
"#,
    options(att_syntax)
);

extern "C" {
    static ap_tramp_start: u8;
    static ap_tramp_end: u8;
    static ap_tramp_long: u8;
    static ap_gdt: u8;
    static ap_gdtr: u8;
    static ap_farptr: u8;
    static ap_cr3: u8;
    static ap_efer: u8;
    static ap_stack: u8;
    static ap_entry: u8;
    static ap_cpu: u8;
}

/// Where the trampoline goes: a page below 1 MiB for its code and a page
/// below 4 GiB for the top page table, chosen at boot (0: none).
static mut LOW: (u64, u64) = (0, 0);

/// Set by `ap_main` once the processor runs Rust code.
static ARRIVED: AtomicBool = AtomicBool::new(false);

/// The boot processor's CR4 (SSE, page global and so on), for the others.
static mut CR4: u64 = 0;

/// Tells where the trampoline may go: `code` must be a free page below
/// 1 MiB, `table` a free page below 4 GiB (both identity mapped RAM).
pub fn set_low_pages(code: u64, table: u64) {
    unsafe { LOW = (code, table) };
}

fn offset(sym: *const u8) -> u64 {
    sym as u64 - core::ptr::addr_of!(ap_tramp_start) as u64
}

/// Why the other processors cannot be started on this machine, if they
/// cannot.
pub fn unavailable() -> Option<&'static str> {
    if apic::x2apic() {
        return Some("the local APIC is in x2APIC mode (not supported yet)");
    }
    if unsafe { LOW.0 } == 0 {
        return Some("no free page below 1 MiB for the start code");
    }
    None
}

/// How many low bits of the APIC ID tell apart the threads of one L3
/// cache (step 1481): CPUID 4 on Intel, 0x8000001D on AMD, subleaf by
/// subleaf until the level 3 cache. 32 (one island) when neither says.
pub fn l3_bits() -> usize {
    use core::arch::x86_64::{__cpuid, __cpuid_count};
    let ext = __cpuid(0x8000_0000).eax;
    // AMD: TopologyExtensions, ECX bit 22 of 0x80000001.
    let amd = ext >= 0x8000_001D && __cpuid(0x8000_0001).ecx & (1 << 22) != 0;
    let leaf = if amd { 0x8000_001D } else { 4 };
    if !amd && __cpuid(0).eax < 4 {
        return 32;
    }
    for sub in 0..8 {
        let r = __cpuid_count(leaf, sub).eax;
        if r & 0x1F == 0 {
            break;
        }
        if r >> 5 & 7 == 3 {
            let threads = (r >> 14 & 0xFFF) + 1;
            return threads.next_power_of_two().trailing_zeros() as usize;
        }
    }
    32
}

/// This processor's local APIC ID.
pub fn apic_id() -> u32 {
    apic::id()
}

/// Starts the processor with local APIC ID `apic_id` as CPU number `cpu`
/// on `stack_top` (16-byte aligned); it runs `entry(cpu)` and never
/// returns. True once it runs Rust code (within about 100 ms).
pub fn start(apic_id: u32, cpu: usize, stack_top: u64, entry: extern "C" fn(u64) -> !) -> bool {
    let (code, table) = unsafe { LOW };
    if code == 0 {
        return false;
    }
    unsafe {
        let start = core::ptr::addr_of!(ap_tramp_start);
        let len = core::ptr::addr_of!(ap_tramp_end) as u64 - start as u64;
        core::ptr::copy_nonoverlapping(start, code as *mut u8, len as usize);
        // The top page table: a copy of the kernel's, below 4 GiB.
        let root = paging::kernel_space().root();
        core::ptr::copy_nonoverlapping(root as *const u8, table as *mut u8, 4096);
        let put32 = |sym: *const u8, v: u32| ((code + offset(sym)) as *mut u32).write_unaligned(v);
        let put64 = |sym: *const u8, v: u64| ((code + offset(sym)) as *mut u64).write_unaligned(v);
        // GDTR: limit (2 bytes), then the base.
        let gdt = code + offset(core::ptr::addr_of!(ap_gdt));
        ((code + offset(core::ptr::addr_of!(ap_gdtr)) + 2) as *mut u32).write_unaligned(gdt as u32);
        put32(core::ptr::addr_of!(ap_farptr), (code + offset(core::ptr::addr_of!(ap_tramp_long))) as u32);
        put32(core::ptr::addr_of!(ap_cr3), table as u32);
        let efer = super::rdmsr(0xC000_0080);
        put32(core::ptr::addr_of!(ap_efer), (1 << 8 | efer & (1 << 11)) as u32);
        put64(core::ptr::addr_of!(ap_stack), stack_top);
        put64(core::ptr::addr_of!(ap_entry), entry as *const () as u64);
        put64(core::ptr::addr_of!(ap_cpu), cpu as u64);
        let cr4: u64;
        asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack, preserves_flags));
        CR4 = cr4;
    }
    let page = (code >> 12) as u32 & 0xFF;
    // Step 444: processors of the last twenty years (Intel family 6 and
    // later, AMD family 10h and later) need no 10 ms after INIT, so each
    // gets a first try with a short pause (as Linux does); 23 processors
    // at 10 ms each were a quarter of a second of the Threadripper's
    // boot. A processor that does not come gets the full, slow way.
    if modern_cpu() && init_sipi(apic_id, page, 10, 100) {
        return true;
    }
    init_sipi(apic_id, page, 10_000, 1000)
}

/// INIT, `init_us` microseconds, then SIPI twice with the start page;
/// true once the processor runs Rust code (waits up to `polls` x 100 us).
fn init_sipi(apic_id: u32, page: u32, init_us: u64, polls: u32) -> bool {
    ARRIVED.store(false, Ordering::SeqCst);
    apic::send_ipi(apic_id, 0x0000_4500);
    super::delay_us(init_us);
    for _ in 0..2 {
        apic::send_ipi(apic_id, 0x0000_4600 | page);
        super::delay_us(200);
        if ARRIVED.load(Ordering::SeqCst) {
            break;
        }
    }
    for _ in 0..polls {
        if ARRIVED.load(Ordering::SeqCst) {
            return true;
        }
        super::delay_us(100);
    }
    false
}

/// Intel family 6 or later, or AMD (and Hygon) family 10h or later.
fn modern_cpu() -> bool {
    let vendor = core::arch::x86_64::__cpuid(0);
    let leaf1 = core::arch::x86_64::__cpuid(1);
    let family = (leaf1.eax >> 8) & 0xF;
    let family = if family == 0xF { family + ((leaf1.eax >> 20) & 0xFF) } else { family };
    match (vendor.ebx, vendor.edx, vendor.ecx) {
        // "GenuineIntel"
        (0x756E_6547, 0x4965_6E69, 0x6C65_746E) => family >= 6,
        // "AuthenticAMD", "HygonGenuine"
        (0x6874_7541, 0x6974_6E65, 0x444D_4163) | (0x6F67_7948, 0x6E65_476E, 0x656E_6975) => family >= 0x10,
        _ => false,
    }
}

/// Called by the processor that just started, from `entry`: makes it a
/// full member (GDT, TSS, IDT, the kernel's page tables, its APIC).
pub fn ap_init(cpu: usize) {
    let tss = gdt::init_ap();
    super::percpu::init(cpu, tss);
    super::syscall::init();
    idt::load();
    paging::activate_root(paging::kernel_space().root());
    unsafe {
        let cr4 = CR4;
        asm!("mov cr4, {}", in(reg) cr4, options(nostack, preserves_flags));
        // SSE for programs, as on the boot processor (step 1255).
        let cr0: u64;
        asm!("mov {}, cr0", out(reg) cr0, options(nomem, nostack, preserves_flags));
        asm!("mov cr0, {}", in(reg) (cr0 | 0x2) & !0xC, options(nostack, preserves_flags));
    }
    // The same registers kept per thread as on the boot processor (step 502).
    super::xsave_setup();
    super::pat_init();
    apic::init_ap();
    ARRIVED.store(true, Ordering::SeqCst);
}

/// Wakes the processor with local APIC ID `apic_id` (it is halted, or
/// will look at its queue anyway).
pub fn wake(apic_id: u32) {
    apic::send_ipi(apic_id, apic::WAKE_VECTOR as u32);
}
