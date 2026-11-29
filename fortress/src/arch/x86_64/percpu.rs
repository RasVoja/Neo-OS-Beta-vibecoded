//! A block of its own for every processor (step 126).
//!
//! Each processor gets a `PerCpu` block: the kernel stack of the thread it
//! runs (for `syscall`), a slot for the program's stack pointer while the
//! kernel works, its number and its TSS. The block's address sits in the
//! processor's `IA32_KERNEL_GS_BASE` register. The `syscall` entry swaps
//! it into GS with `swapgs`, uses it for three instructions and swaps it
//! back, so GS is never the kernel's anywhere else and a program that
//! changes its own GS (on AMD a null selector clears the base) cannot
//! confuse the kernel. The kernel finds its own block by reading the
//! register (`here`).
//!
//! Before, there was one syscall stack and one TSS stack for the whole
//! machine, so only one processor could run programs. Now each one has
//! its own, the first piece of letting threads run on every processor.

use super::gdt;
use core::sync::atomic::{AtomicU64, Ordering};

const KERNEL_GS_BASE: u32 = 0xC000_0102;

/// The offsets are used by the `syscall` entry (syscall.rs): 8 is the
/// kernel stack, 16 the program's stack pointer.
#[repr(C, align(64))]
pub struct PerCpu {
    /// The block's own address (offset 0).
    me: AtomicU64,
    /// Top of the running thread's kernel stack (offset 8).
    syscall_stack: AtomicU64,
    /// The program's stack pointer during `syscall` (offset 16).
    user_rsp: AtomicU64,
    /// The processor's number: 0 is the first (offset 24).
    cpu: AtomicU64,
    /// Where its TSS is (offset 32).
    tss: AtomicU64,
    /// Kernel stack switches made on it, for `CPU` and the test.
    switches: AtomicU64,
}

#[allow(clippy::declare_interior_mutable_const)]
const EMPTY: PerCpu = PerCpu {
    me: AtomicU64::new(0),
    syscall_stack: AtomicU64::new(0),
    user_rsp: AtomicU64::new(0),
    cpu: AtomicU64::new(0),
    tss: AtomicU64::new(0),
    switches: AtomicU64::new(0),
};

static BLOCKS: [PerCpu; crate::smp::MAX_CPUS] = [EMPTY; crate::smp::MAX_CPUS];

/// Gives processor `cpu` (the one running this) its block; `tss` is the
/// TSS it loaded.
pub fn init(cpu: usize, tss: u64) {
    let b = &BLOCKS[cpu];
    b.me.store(b as *const PerCpu as u64, Ordering::Relaxed);
    b.cpu.store(cpu as u64, Ordering::Relaxed);
    b.tss.store(tss, Ordering::Relaxed);
    super::wrmsr(KERNEL_GS_BASE, b as *const PerCpu as u64);
}

/// This processor's block (the first one's before `init`).
pub fn here() -> &'static PerCpu {
    let at = super::rdmsr(KERNEL_GS_BASE);
    BLOCKS.iter().find(|b| b.me.load(Ordering::Relaxed) == at).unwrap_or(&BLOCKS[0])
}

/// The number of the processor running this (0 is the first).
pub fn cpu() -> usize {
    here().cpu.load(Ordering::Relaxed) as usize
}

/// Where interrupts and system calls from user mode land on this
/// processor: its TSS's rsp0 and its syscall stack.
pub fn set_kernel_stack(top: u64) {
    let b = here();
    let tss = b.tss.load(Ordering::Relaxed);
    if tss != 0 {
        gdt::set_kernel_stack(tss, top);
    }
    b.syscall_stack.store(top, Ordering::Relaxed);
    b.switches.fetch_add(1, Ordering::Relaxed);
}

/// Processor `cpu`'s syscall stack, TSS and stack switches (for `CPU`).
pub fn about(cpu: usize) -> (u64, u64, u64) {
    let b = &BLOCKS[cpu];
    (b.syscall_stack.load(Ordering::Relaxed), b.tss.load(Ordering::Relaxed), b.switches.load(Ordering::Relaxed))
}
