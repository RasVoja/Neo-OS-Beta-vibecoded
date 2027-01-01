//! x86_64 support: PVH entry, COM1 serial, halting, QEMU exit.

use core::arch::{asm, global_asm};

global_asm!(include_str!("boot.S"), options(att_syntax));

mod apic;
mod gdt;
mod idt;
pub mod paging;
pub mod percpu;
pub mod smp;
mod syscall;
pub mod warm;

pub use syscall::enter_user;

pub use idt::BREAKPOINTS;

pub const NAME: &str = "x86_64";

use gdt::KERNEL_CS;

/// Sets up what the CPU needs before anything else can go wrong.
pub fn init_cpu() {
    let tss = gdt::init();
    idt::init();
    percpu::init(0, tss);
    syscall::init();
    pat_init();
}

/// The time stamp counter at the kernel's first line, and its ticks per
/// millisecond (measured against the PIT with the APIC timer): the boot
/// clock of step 444.
static BOOT_TSC: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static TSC_PER_MS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

pub fn rdtsc() -> u64 {
    let (lo, hi): (u32, u32);
    unsafe { asm!("rdtsc", out("eax") lo, out("edx") hi, options(nomem, nostack)) };
    (hi as u64) << 32 | lo as u64
}

/// Called first thing in `kmain`: the kernel's time starts here.
pub fn mark_boot_start() {
    BOOT_TSC.store(rdtsc(), core::sync::atomic::Ordering::Relaxed);
}

fn set_tsc_per_ms(ticks: u64) {
    TSC_PER_MS.store(ticks, core::sync::atomic::Ordering::Relaxed);
}

/// Milliseconds since the kernel's first line (after the timer is
/// measured; None before that).
pub fn boot_ms() -> Option<u64> {
    let per = TSC_PER_MS.load(core::sync::atomic::Ordering::Relaxed);
    (per > 0).then(|| (rdtsc() - BOOT_TSC.load(core::sync::atomic::Ordering::Relaxed)) / per)
}

/// Microseconds since the kernel's first line, for BENCH's multi-core
/// run (step 419); None before the timer is measured.
pub fn boot_us() -> Option<u64> {
    let per = TSC_PER_MS.load(core::sync::atomic::Ordering::Relaxed);
    (per > 0).then(|| (rdtsc() - BOOT_TSC.load(core::sync::atomic::Ordering::Relaxed)) * 1000 / per)
}

/// Milliseconds from power-on (or reset) to the kernel's first line: the
/// firmware and the boot loader. The counter starts at 0 at reset on
/// every x86-64 PC; under a virtual machine it is the machine's run time.
pub fn before_kernel_ms() -> Option<u64> {
    let per = TSC_PER_MS.load(core::sync::atomic::Ordering::Relaxed);
    (per > 0).then(|| BOOT_TSC.load(core::sync::atomic::Ordering::Relaxed) / per)
}

pub fn rdmsr(msr: u32) -> u64 {
    let (lo, hi): (u32, u32);
    unsafe { asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi, options(nomem, nostack)) };
    (hi as u64) << 32 | lo as u64
}

pub fn wrmsr(msr: u32, v: u64) {
    unsafe { asm!("wrmsr", in("ecx") msr, in("eax") v as u32, in("edx") (v >> 32) as u32, options(nostack)) };
}

/// The page attribute table: entry 1 (pages with only PWT set) becomes
/// write-combining instead of write-through, for the framebuffer (step
/// 125). Writes to it are then gathered into bursts across the PCI
/// Express link instead of going one by one, even where the firmware's
/// MTRRs make the framebuffer uncached. Every processor must have the
/// same table, so the others set it too as they start. The rest of the
/// table stays as the CPU starts it (WB, WT, UC-, UC).
pub fn pat_init() {
    const PAT: u32 = 0x277;
    const WC: u64 = 0x01;
    let pat = rdmsr(PAT);
    let want = (pat & !(0xFF << 8)) | WC << 8;
    if pat != want {
        unsafe { asm!("wbinvd", options(nostack)) };
        wrmsr(PAT, want);
        unsafe {
            // Flush the TLB (reload CR3) so no old attribute stays cached.
            asm!("mov {t}, cr3", "mov cr3, {t}", t = out(reg) _, options(nostack));
        }
    }
}

/// The number of the processor running this (0 is the first).
pub fn cpu() -> usize {
    percpu::cpu()
}

/// Gives this processor's syscall and interrupt stack (`CPU` shows it).
pub fn set_kernel_stack(top: u64) {
    syscall::set_kernel_stack(top);
}

/// Makes the next thread's address space and kernel stack current.
/// `root` is its program's top-level page table, or None for the kernel's.
pub fn prepare_thread(root: Option<u64>, kstack_top: u64) {
    paging::activate_root(root.unwrap_or_else(|| paging::kernel_space().root()));
    if kstack_top != 0 {
        syscall::set_kernel_stack(kstack_top);
    }
}

/// Switches to the kernel's own page tables; returns how much is mapped.
/// `protect_off` (neo.noprotect on the command line) leaves NX, global
/// pages, SMEP, UMIP and 1 GiB pages off, for a PC where they trip.
pub fn init_memory(ram_end: u64, kernel_end: u64, protect_off: bool) -> u64 {
    paging::init(ram_end, kernel_end, protect_off)
}

/// Where the kernel heap lives in the address space (PML4 slot 288).
pub const HEAP_BASE: u64 = 0xFFFF_9000_0000_0000;

pub use paging::map_kernel_page;

pub use apic::{msi_message, HZ, USB_VECTOR};

/// Starts the periodic timer; returns the timer's input frequency in Hz.
pub fn init_timer() -> u64 {
    apic::init()
}

/// Lets the serial port interrupt when a byte arrives.
pub fn init_input() {
    apic::route_isa(4);
    apic::route_isa(1);
    apic::route_isa(12);
    unsafe {
        outb(COM1 + 4, 0x0B); // DTR + RTS + OUT2 (connects the IRQ line)
        outb(COM1 + 1, 0x01); // interrupt on received data
    }
}

/// Device interrupts (vector 32 and up), called from the IDT dispatcher.
fn interrupt(vector: usize) {
    match vector {
        apic::TIMER_VECTOR => {
            apic::eoi();
            // Serial lines that did not fit in the port's FIFO (step 444).
            crate::console::pump(false);
            crate::sched::timer_tick();
        }
        apic::SERIAL_VECTOR => {
            crate::input::irq();
            apic::eoi();
        }
        apic::KEYBOARD_VECTOR => {
            crate::irq::fire(1);
            apic::eoi();
        }
        apic::MOUSE_VECTOR => {
            crate::irq::fire(12);
            apic::eoi();
        }
        apic::USB_VECTOR => {
            crate::irq::fire(crate::irq::USB);
            apic::eoi();
        }
        // Another processor has a job for this one: it looks at its
        // queue as soon as the interrupt returns (see smp.rs).
        apic::WAKE_VECTOR => apic::eoi(),
        apic::SPURIOUS_VECTOR => {} // LAPIC spurious: no EOI
        0xF0..=0xFE => {}           // stray legacy PIC interrupt
        v => {
            crate::kprintln!("Unexpected interrupt {}", v);
            apic::eoi();
        }
    }
}

/// Disables interrupts; returns whether they were on.
pub fn irq_save() -> bool {
    let flags: u64;
    unsafe { asm!("pushfq; pop {}; cli", out(reg) flags, options(nomem)) };
    flags & (1 << 9) != 0
}

pub fn irq_restore(were_on: bool) {
    if were_on {
        unsafe { asm!("sti", options(nomem, nostack)) };
    }
}

pub fn enable_interrupts() {
    unsafe { asm!("sti", options(nomem, nostack)) };
}

/// Enables interrupts and sleeps until the next one, atomically.
pub fn wait_for_interrupt() {
    unsafe { asm!("sti; hlt", options(nomem, nostack)) };
}

global_asm!(
    r#"
    .pushsection .text
    .global switch_context
    // switch_context(save_rsp: *mut u64, new_rsp: u64)
switch_context:
    push rbp
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov [rdi], rsp
    mov rsp, rsi
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    pop rbp
    ret

thread_trampoline:
    mov rdi, r12
    call thread_start
    ud2
    .popsection
"#
);

/// One thread's x87, SSE and (since step 502) AVX and AVX-512 registers,
/// as XSAVE writes them; FXSAVE uses the first 512 bytes.
#[repr(C, align(64))]
pub struct FpuState([u8; FPU_AREA]);

/// Room for the largest XSAVE area Neo turns on (AVX-512 needs about 2.7 KiB).
const FPU_AREA: usize = 4096;

/// The register groups XSAVE keeps (XCR0), or 0 when only FXSAVE is used.
static XCR0: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

impl FpuState {
    /// The state after reset, made straight on the heap: x87 control
    /// 0x037F, MXCSR 0x1F80 (all exceptions masked), every register zero;
    /// the XSAVE header is zero, so XRSTOR starts the AVX registers at
    /// zero too. Not built on the stack: 4 KiB built on the stack
    /// and then moved overflowed the small boot stack with some compiler
    /// versions (CI, 25 December 2026, in the scheduler self-test).
    pub fn boxed() -> alloc::boxed::Box<Self> {
        let layout = core::alloc::Layout::new::<FpuState>();
        unsafe {
            let p = alloc::alloc::alloc_zeroed(layout) as *mut FpuState;
            if p.is_null() {
                alloc::alloc::handle_alloc_error(layout);
            }
            let b = p as *mut u8;
            b.cast::<u16>().write(0x037F);
            b.add(24).cast::<u32>().write(0x1F80);
            alloc::boxed::Box::from_raw(p)
        }
    }
}

/// Step 502: if the processor has XSAVE, CR4.OSXSAVE is already on (paging
/// sets it) and this tells it which registers threads own: x87, SSE, AVX,
/// and AVX-512 when all three of its parts are there. Called on every
/// processor; the first call decides.
pub fn xsave_setup() {
    let leaf1 = core::arch::x86_64::__cpuid(1);
    if leaf1.ecx & (1 << 26) == 0 || core::arch::x86_64::__cpuid(0).eax < 0xD {
        return;
    }
    let mut mask = XCR0.load(core::sync::atomic::Ordering::Relaxed);
    if mask == 0 {
        let d = core::arch::x86_64::__cpuid_count(0xD, 0);
        mask = u64::from(d.eax) & 0xE7;
        if mask & 0xE0 != 0xE0 {
            mask &= 0x7; // AVX-512 only whole
        }
        if mask & 0x4 == 0 {
            mask &= 0x3;
        }
    }
    unsafe { xsetbv(mask) };
    // The area for these registers must fit; otherwise keep x87, SSE, AVX.
    let size = core::arch::x86_64::__cpuid_count(0xD, 0).ebx as usize;
    if size > FPU_AREA {
        mask &= 0x7;
        unsafe { xsetbv(mask) };
    }
    XCR0.store(mask, core::sync::atomic::Ordering::Relaxed);
}

unsafe fn xsetbv(mask: u64) {
    asm!("xsetbv", in("ecx") 0u32, in("eax") mask as u32, in("edx") (mask >> 32) as u32, options(nostack, preserves_flags));
}

/// Which register groups threads keep: for PROFILE and About (step 503).
pub fn xsave_line() -> alloc::string::String {
    let m = XCR0.load(core::sync::atomic::Ordering::Relaxed);
    if m == 0 {
        return "Registers kept per program: x87 and SSE (FXSAVE; this processor has no XSAVE).".into();
    }
    alloc::format!(
        "Registers kept per program: x87, SSE{}{} (XSAVE, step 502).",
        if m & 0x4 != 0 { ", AVX" } else { "" },
        if m & 0xE0 == 0xE0 { ", AVX-512" } else { "" }
    )
}

/// Keeps this thread's registers in `save` and loads the next one's.
///
/// # Safety
/// Both must point to live `FpuState`s; CR4.OSFXSR must be on (and
/// OSXSAVE when XCR0 was set).
pub unsafe fn fpu_switch(save: *mut FpuState, load: *const FpuState) {
    let m = XCR0.load(core::sync::atomic::Ordering::Relaxed);
    if m == 0 {
        asm!("fxsave64 [{}]", in(reg) save, options(nostack, preserves_flags));
        asm!("fxrstor64 [{}]", in(reg) load, options(nostack, preserves_flags));
    } else {
        let (lo, hi) = (m as u32, (m >> 32) as u32);
        asm!("xsave64 [{}]", in(reg) save, in("eax") lo, in("edx") hi, options(nostack, preserves_flags));
        asm!("xrstor64 [{}]", in(reg) load, in("eax") lo, in("edx") hi, options(nostack, preserves_flags));
    }
}

extern "C" {
    fn switch_context(save_rsp: *mut u64, new_rsp: u64);
    fn thread_trampoline();
}

/// Saves the current callee-saved state and stack in `*save_rsp`, then
/// continues the thread whose state is at `new_rsp`. Interrupts must be off.
///
/// # Safety
/// `new_rsp` must come from `init_thread_stack` or an earlier switch.
pub unsafe fn switch(save_rsp: *mut u64, new_rsp: u64) {
    switch_context(save_rsp, new_rsp);
}

/// Prepares a fresh stack so that the first switch to it runs
/// `crate::sched::thread_start(arg)`. Returns the initial stack pointer.
pub fn init_thread_stack(stack_top: u64, arg: u64) -> u64 {
    let top = stack_top & !0xF;
    let frame = (top - 8 - 6 * 8) as *mut u64;
    unsafe {
        // r15, r14, r13, r12 (= arg), rbx, rbp, return address
        let regs = [0, 0, 0, arg, 0, 0, thread_trampoline as *const () as u64];
        for (i, r) in regs.iter().enumerate() {
            frame.add(i).write(*r);
        }
    }
    frame as u64
}

/// Raises a breakpoint exception; the handler reports it and returns.
pub fn breakpoint() {
    unsafe { asm!("int3", options(nomem, nostack)) };
}

const COM1: u16 = 0x3F8;

pub unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

pub unsafe fn inb(port: u16) -> u8 {
    let v: u8;
    asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}

pub unsafe fn outw(port: u16, val: u16) {
    asm!("out dx, ax", in("dx") port, in("ax") val, options(nomem, nostack, preserves_flags));
}

pub unsafe fn inw(port: u16) -> u16 {
    let v: u16;
    asm!("in ax, dx", out("ax") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}

pub unsafe fn outl(port: u16, val: u32) {
    asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags));
}

pub unsafe fn inl(port: u16) -> u32 {
    let v: u32;
    asm!("in eax, dx", out("eax") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}

/// Reads a 32-bit register of PCI function (bus, dev, func) through the
/// legacy configuration ports.
pub fn pci_read32(bus: u8, dev: u8, func: u8, offset: u8) -> u32 {
    let addr = 0x8000_0000 | (bus as u32) << 16 | (dev as u32) << 11 | (func as u32) << 8 | (offset & 0xFC) as u32;
    unsafe {
        outl(0xCF8, addr);
        inl(0xCFC)
    }
}

pub fn pci_write32(bus: u8, dev: u8, func: u8, offset: u8, val: u32) {
    let addr = 0x8000_0000 | (bus as u32) << 16 | (dev as u32) << 11 | (func as u32) << 8 | (offset & 0xFC) as u32;
    unsafe {
        outl(0xCF8, addr);
        outl(0xCFC, val);
    }
}

/// Port I/O on behalf of a user-mode driver (checked by the caller).
/// `width` is 1, 2 or 4 bytes.
pub fn io_out(port: u16, val: u32, width: u64) {
    unsafe {
        match width {
            2 => outw(port, val as u16),
            4 => outl(port, val),
            _ => outb(port, val as u8),
        }
    }
}

pub fn io_in(port: u16, width: u64) -> u32 {
    unsafe {
        match width {
            2 => inw(port) as u32,
            4 => inl(port),
            _ => inb(port) as u32,
        }
    }
}

/// The serial port the console uses: base and number of registers.
pub const CONSOLE_IO: (u16, u16) = (COM1, 8);

/// 115200 baud, 8N1, FIFO on.
pub fn init_console() {
    unsafe {
        outb(COM1 + 1, 0x00); // interrupts off
        outb(COM1 + 3, 0x80); // DLAB on
        outb(COM1, 0x01); // divisor 1 = 115200
        outb(COM1 + 1, 0x00);
        outb(COM1 + 3, 0x03); // 8N1, DLAB off
        outb(COM1 + 2, 0xC7); // FIFO
        outb(COM1 + 4, 0x03); // DTR + RTS
                              // A 16550A says so in the top bits of the interrupt register; an
                              // older UART (or none) is fed one byte at a time.
        let fifo = inb(COM1 + 2) & 0xC0 == 0xC0;
        SERIAL_FIFO.store(if fifo { 16 } else { 1 }, core::sync::atomic::Ordering::Relaxed);
    }
}

/// Bytes the serial port's transmit FIFO takes when it is empty.
static SERIAL_FIFO: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(1);

/// How many bytes the serial port takes now without waiting: its whole
/// FIFO when it is empty, otherwise none (step 444: the boot does not
/// wait for a 115200 baud line that nobody may be reading).
pub fn serial_room() -> usize {
    if unsafe { inb(COM1 + 5) } & 0x20 != 0 {
        SERIAL_FIFO.load(core::sync::atomic::Ordering::Relaxed)
    } else {
        0
    }
}

/// One byte to the serial port; the caller made sure there is room.
pub fn serial_put(b: u8) {
    unsafe { outb(COM1, b) };
}

pub fn putc(b: u8) {
    unsafe {
        while inb(COM1 + 5) & 0x20 == 0 {}
        outb(COM1, b);
    }
}

/// The next byte typed on the serial console, if there is one.
pub fn getc() -> Option<u8> {
    unsafe { (inb(COM1 + 5) & 1 != 0).then(|| inb(COM1)) }
}

/// With `-device isa-debug-exit,iobase=0xf4,iosize=0x04` QEMU exits with
/// status (value << 1) | 1, so 0x10 -> 33 means success and 0x11 -> 35 failure.
/// Without that device this does nothing.
/// Waits `us` microseconds, for short device waits. Before the clock is
/// measured by writes to port 0x80 (the POST code port, unused), about a
/// microsecond each on PC hardware.
pub fn delay_us(us: u64) {
    // Measured against the time stamp counter once its speed is known: a
    // port write is a microsecond on an old PC, and far less on many new
    // ones and in an emulator, where the waits came out short.
    let per = TSC_PER_MS.load(core::sync::atomic::Ordering::Relaxed);
    if per == 0 {
        for _ in 0..us {
            unsafe { outb(0x80, 0) };
        }
        return;
    }
    let (from, long) = (rdtsc(), (us as u128 * per as u128).div_ceil(1000) as u64);
    while rdtsc().wrapping_sub(from) < long {
        unsafe { outb(0x80, 0) };
    }
}

pub fn exit_qemu(success: bool) {
    // The serial lines still waiting go out first (step 444).
    crate::console::flush();
    unsafe { outb(0xf4, if success { 0x10 } else { 0x11 }) };
}

/// Restarts the PC. Each way is named on the screen first, so a photo
/// shows how far it got on a PC that does not restart (the owner's
/// Threadripper switched off on Restart, 30.11.2026).
///
/// A soft reset tries, in turn: the chipset's warm reset (port 0xCF9: 0x02
/// then 0x06, the way most PCs and AMD chipsets restart), the FADT's ACPI
/// reset register if it is another port or value, and the keyboard
/// controller's reset line (what Ctrl+Alt+Del did on a PC AT). It never
/// writes 0x0E to 0xCF9: that full reset cuts the power and some boards
/// then stay off. A hard reset (Shift+Shift+Esc) does use it, after the
/// warm reset. If nothing works the CPU is made to fail three times in a
/// row (a triple fault), which resets it.
pub fn reset(hard: bool) -> ! {
    // RAD: survives a restart Neo starts itself (docs/RAD.md, level 3).
    crate::radkeep::keep();
    // A soft reset first jumps back into Neo without the firmware (warm.rs),
    // so memory and RAD: stay even where the BIOS clears memory.
    if !hard {
        let why = warm::jump();
        crate::kprintln!("Restart: no warm jump ({}); through the BIOS instead.", why);
    }
    crate::kprintln!("Restart: chipset warm reset (0xCF9 = 0x06)...");
    crate::console::flush();
    unsafe {
        asm!("cli", options(nomem, nostack));
        let chipset = |v: u8| {
            outb(0xCF9, v & !0x04);
            delay_us(1_000);
            outb(0xCF9, v);
            delay_us(500_000);
        };
        chipset(0x06);
        if let Some((port, value)) = crate::acpi::reset_register().filter(|&r| r != (0xCF9, 0x06)) {
            crate::kprintln!("Restart: ACPI reset register ({:#x} = {:#x})...", port, value);
            outb(port, value);
            delay_us(500_000);
        }
        crate::kprintln!("Restart: keyboard controller...");
        for _ in 0..100_000 {
            if inb(0x64) & 2 == 0 {
                break;
            }
        }
        outb(0x64, 0xFE);
        delay_us(500_000);
        if hard {
            crate::kprintln!("Restart: chipset full reset (0xCF9 = 0x0E)...");
            chipset(0x0E);
        }
        crate::kprintln!("Restart: triple fault.");
        let idt = [0u8; 10];
        asm!("lidt [{}]", "int3", in(reg) idt.as_ptr(), options(noreturn));
    }
}

pub fn halt() -> ! {
    crate::console::flush();
    loop {
        unsafe { asm!("cli; hlt", options(nomem, nostack)) };
    }
}
