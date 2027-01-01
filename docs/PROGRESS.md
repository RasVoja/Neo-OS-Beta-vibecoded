# Progress log

Neo Boing Platinum OS is coded in small steps. Each step must build and pass its boot
test before the next one starts. This file says where the work stopped, so the
next session can pick it up without asking.

## Done

### Step 1: Fortress boots on x86_64 (2026-11-13)

- `fortress/`: a `no_std` Rust kernel for `x86_64-unknown-none`.
- Boots through the PVH protocol, so `qemu-system-x86_64 -kernel` loads it
  directly with no boot loader. `boot.S` builds identity page tables for the
  first 1 GiB, enters long mode and calls `kmain`.
- Prints a banner, the firmware memory map, usable RAM and the kernel command
  line on COM1.
- `neo.test` on the command line makes it exit QEMU through `isa-debug-exit`
  (status 33 = pass), which the boot test and CI use.
- Run: `./scripts/run-x86_64.sh`. Test: `./scripts/test-boot-x86_64.sh`.

### Step 2: CPU exceptions (2026-11-13)

- `arch/x86_64/idt.rs` and `isr.S`: an IDT with entry stubs for all 32 CPU
  exceptions. Each stub saves every register and calls `exception_dispatch`.
- A breakpoint (`int3`) is reported and execution continues. Any other
  exception prints its name, the error code, all registers (and for a page
  fault the address and the kind of access) and panics.
- The panic handler prints the message and source location and exits QEMU
  with status 35.
- Boot tests: `neo.test` now also checks that a breakpoint is caught;
  `neo.test=pagefault` reads unmapped memory and checks the report.
- Known gap: no TSS or separate double-fault stack yet, so a kernel stack
  overflow still resets the machine instead of being reported. That comes
  with the kernel's own GDT in step 3 or 4.

### Step 3: physical memory (2026-11-13)

- `mem/frame.rs`: a bitmap frame allocator (one bit per 4 KiB frame), filled
  from the firmware memory map. The first 1 MiB, the kernel image and the
  loader's data (start info, memory map, command line) are kept out.
- Hands out the lowest free frame first; freeing a frame twice panics.
- `sync.rs`: a minimal spin lock that keeps the allocator's state behind a
  safe interface.
- Self-test: three frames are distinct, page aligned, outside the kernel and
  writable; a freed frame is handed out again; the free count returns to
  where it started.
- Limit for now: only RAM below 1 GiB is managed, because only that is
  mapped. Checked with `-m 3G`: it boots and reports 1022 MiB managed.

### Step 4: the kernel's own page tables, GDT and TSS (2026-11-13)

- `arch/x86_64/gdt.rs`: the kernel's GDT with a TSS; interrupt stack 1 is a
  separate 16 KiB stack used only by the double-fault handler.
- `arch/x86_64/paging.rs`: 4-level page tables built from allocator frames.
  Physical memory is identity mapped up to 4 GiB or the end of RAM,
  whichever is higher (2 MiB pages; 4 KiB pages around the kernel image).
  `translate()` walks the tables.
- The page below the boot stack is left unmapped, so a stack overflow hits
  the guard page and is reported as a double fault instead of resetting the
  machine or silently overwriting memory.
- Fixed a latent bug: the linker put `.got` after `__kernel_end`, so the frame
  allocator could hand out (and page-table code zero) the kernel's GOT. `.got`
  now lives inside `.data`.
- Boot tests: page-table self-test (guard unmapped, kernel and local APIC
  mapped) and `neo.test=stackoverflow`. Also checked by hand with `-m 6G`.
- Not yet: no NX or read-only kernel text; everything is mapped writable.

### Step 5: all RAM and a kernel heap (2026-11-13)

- The frame bitmap is now sized from the memory map and stored in RAM (16 KiB
  for 512 MiB, 256 KiB for 8 GiB) instead of a fixed 1 GiB array. Frames are
  handed out only below a limit: 1 GiB at boot, raised to everything the
  kernel's page tables map once they are active.
- `mem/heap.rs`: the kernel heap, a first-fit free list sorted by address
  that merges neighbouring blocks on release. It starts empty at
  `0xFFFF_9000_0000_0000` and grows by mapping fresh frames (64 KiB at a time,
  up to 256 MiB). `Box`, `Vec` and `String` now work in the kernel.
- Heap self-test: a 100 000-element `Vec`, 1000 boxes freed and refilled in a
  checkerboard, a page-aligned allocation, a `String`; at the end every byte
  must be free again in a single block.
- Checked by hand: `-m 6G` (6142 MiB free, frames above 4 GiB usable) and a
  debug build (overflow checks and debug assertions on).

### Step 6: timer and preemptive scheduler (2026-11-13)

- `arch/x86_64/apic.rs`: the legacy PICs are remapped to 0xF0-0xFF and
  masked; the local APIC timer is calibrated against PIT channel 2 and runs
  periodically at 100 Hz on vector 32.
- The IDT now has stubs for all 256 vectors; vectors from 32 up go to the
  device interrupt dispatcher (timer, spurious, unexpected).
- `sync.rs`: the spin lock now turns interrupts off while held, so a timer
  interrupt can never switch away from a thread holding the heap or frame
  lock and deadlock the single core.
- `sched.rs`: kernel threads with 16 KiB heap stacks, a round-robin scheduler
  with a 2-tick (20 ms) time slice, `spawn`, `yield_now` and `exit`. The
  `kmain` context becomes thread 0. Ended threads' stacks are freed on the
  next switch. The context switch saves only callee-saved registers; a
  preempted thread's interrupt frame stays on its own stack.
- Self-test: three busy threads that never yield all make progress for
  0.3 s (preemption works), then stop and are cleaned up. Repeated 5 times
  in release and 3 times in a debug build.

### Step 7: sleeping, parking and an idle thread (2026-11-13)

- `sched::sleep(ticks)`: the thread is not scheduled again until the timer
  reaches that tick. The timer wakes sleepers and leaves idle at once.
- `sched::park()` / `unpark(id)`: block until another thread wakes you. An
  unpark that arrives early is remembered, so a wake-up is never lost. This
  is the building block for wait queues and message ports.
- An idle thread halts the CPU (`sti; hlt`) and runs only when nothing else
  is ready, so a waiting system no longer spins.
- Self-test: a 10-tick sleep takes 10 ticks and lets idle run; yielding with
  nothing else ready does not switch; a parked thread is woken once by an
  unpark, and a second unpark sent before it parks again is not lost.

### Step 8: message ports, the seed of Exec-N (2026-11-13)

- `ipc.rs`: a `Port` is a bounded message queue. `send` waits while it is
  full, `recv` waits while it is empty; waiting threads park and the other
  side unparks them. `call` sends a request with a fresh reply port and waits
  for the answer.
- Ports can be published under a name (`publish`, `find`, `withdraw`), so a
  client finds a service by name, Amiga style.
- A `Message` is a tag, three words of payload and an optional reply port.
- Self-test: 1000 messages through a 4-slot port arrive complete and in
  order (both sides block in turn); a small "adder" service publishes its
  port, answers 20 calls, then quits and withdraws its name.
- Kernel threads only for now; real Exec-N passes messages between address
  spaces over shared-memory rings.

### Step 9: programs in user mode and system calls (2026-11-13)

- GDT gains user code and data segments (ring 3) in the order `syscall` and
  `sysret` need; the TSS `rsp0` and the syscall entry stack are set to the
  running thread's kernel stack on every switch.
- `paging.rs`: an address space per program. It shares the kernel mappings
  (supervisor-only, so the program cannot touch them) and has its own user
  part in PML4 slots 1-255; `destroy_user` frees all of it.
- `process.rs`: loads a raw machine-code image read-only at
  `0x80_0000_0000`, a 16 KiB stack below `0x80_1000_0000`, and drops to ring 3.
  The thread switch also switches the address space.
- `syscall.rs`: `exit`, `print`, `find_port`, `send`, `sleep` through the
  `syscall` instruction. Every pointer is checked against the program's own
  mapped memory; caller-saved registers come back zeroed.
- A fault in user mode stops only that program, with a report; the kernel
  carries on.
- `programs/`: four tiny test programs in assembly. The self-test checks
  that `hello` prints, finds a port by name and sends a message; `badptr`
  gets an error instead of reading kernel memory through `print`; `peek`
  (reads kernel memory) and `halt` (privileged instruction) are stopped;
  every thread, page table and frame is given back afterwards.
- Not yet: programs are raw images (no ELF loader), no NX bit, one thread
  per program, ports are found by name with no access rights yet.

### Step 10: capabilities and a first service in user mode (2026-11-13)

- A program's handle table now holds capabilities: a port plus rights
  (send, receive). A program starts with only the handles its creator gives
  it; it gains more by receiving a reply port in a message (send right only)
  or by looking a name up, which needs the `lookup` permission.
- New system calls: `recv` (blocks; fills tag, two words, sender and reply
  handle into the program's buffer, which must be its own writable memory),
  `call` (send and wait for the answer) and `close`. `send` now takes a tag.
  Errors: `ERR_DENIED` for a missing right, `ERR_BAD_HANDLE` for no handle.
- Test programs: `doubler`, a service in user mode that answers requests
  on the port it was given; `client`, which holds only the send right to it.
  The client checks that receiving, looking up names and using a handle it
  does not have are all refused, then calls the service and gets 42. The
  kernel calls the same service too, then tells it to quit.

### Step 11: programs written in Rust, loaded from ELF (2026-11-13)

- `user/`: a separate Cargo workspace for programs. `neo-rt` is their
  runtime: `_start`, safe wrappers for every system call (`Result` with an
  `Error` enum), `print!`/`println!` and a panic handler. Programs are
  compiled position-independent and linked at `0x80_0000_0000` with
  `user.ld` (one page-aligned segment per kind of access).
- `user/hello-rust`: the first Rust program. It prints, computes fib(50),
  checks that receiving, an unknown handle and name lookup are all refused,
  sends its result on the handle it was given and exits with 7.
- `fortress/build.rs` builds the `user/` workspace on every kernel build and
  the kernel embeds the ELF files (`include_bytes!`).
- `elf.rs`: a bounds-checked ELF64 reader. `process::spawn_elf` maps each
  loadable segment with its own rights (read-only code, writable data),
  zero-fills the rest, and refuses segments outside the program's part of
  memory, overlapping or unaligned segments and an entry point outside code.
- Self-test: hello-rust runs and reports; four damaged files (bad magic,
  wrong machine, a segment aimed at the kernel, truncated headers) are
  refused; no frame is leaked.

How to write a program: copy `user/hello-rust`, add it to `user/Cargo.toml`
and to the list in `fortress/build.rs`, then start it with
`process::spawn_elf`.

### Step 12: the console as a service in user mode (2026-11-14)

- A second kind of capability: `Cap::Io { base, len }`, a range of x86 I/O
  ports. System calls 8 `io_out` and 9 `io_in` need such a handle and an
  offset inside its range; a port handle gives `Denied`, a missing one
  `BadHandle`.
- `user/console`: the console service. It is given a receive right on its
  request port (handle 0) and the eight UART registers of COM1 (handle 1),
  and is the only program that touches the serial port. It waits for the
  transmitter to be free (LSR bit 5) and writes each byte (THR), turning
  `\n` into `\r\n`. It checks that offset 8 is refused.
- Protocol (in `neo-rt`): tag `1 | len << 8` carries up to 16 bytes packed
  little-endian in a0/a1; tag 2 stops the service, which exits with the
  number of characters printed. `neo_rt::console_write` and
  `ConsoleClient` (a `fmt::Write`) split text into such messages.
- `user/hello-console`: prints two lines through the service with only a
  send right, and checks it cannot use I/O itself.
- Self-test: both programs run, the text appears, the service stops on
  request, all threads end and no frame is leaked.

The kernel's own `print` call stays for now (early programs and panics);
new programs should print through the console service.

### Step 13: Fortress boots on AArch64 (2026-11-14)

- `arch/aarch64`: entry for the QEMU `virt` machine. Core 0 boots and the
  others wait. If started in EL2 it drops to EL1. It turns on FP/SIMD, zeroes
  `.bss`, and switches the MMU on with a boot identity map of the first
  4 GiB in 1 GiB blocks (the first as device memory, the rest as cached RAM).
  The kernel is linked at 0x4020_0000.
- `vectors.S`: all 16 exception vectors save the registers and call Rust. A
  `brk` is counted and skipped. Anything else is reported (kind, cause, ESR,
  FAR, ELR, SPSR, x0-x30) and stops the kernel.
- `fdt.rs`: a small device tree reader with no heap. It finds RAM, the
  reserved areas and the command line (`/chosen/bootargs`). The tree comes
  in x0, or from the start of RAM where QEMU puts it for ELF kernels.
- The serial console is the PL011 UART. QEMU is left through semihosting,
  with the same exit statuses as on x86_64 (33 pass, 35 fail).
- The frame allocator is shared with x86_64. `main.rs` now holds only what
  both architectures share; the x86_64 boot path moved to
  `start_x86_64.rs`, and the new one is `start_aarch64.rs`.
- `scripts/test-boot-aarch64.sh` boots three times: the normal self-test,
  an undefined instruction that must be reported, and a 2-core, 1 GiB
  machine started in EL2. CI runs it next to the x86_64 test.

Build for AArch64 with `cargo build --release --target aarch64-unknown-none`.

### Step 14: AArch64 gets its own page tables and a heap (2026-11-14)

- `arch/aarch64/paging.rs`: 4 KiB pages, four levels, 48-bit addresses.
  As on x86_64, memory is identity mapped up to 4 GiB or the end of RAM,
  with 2 MiB blocks except around the kernel, where 4 KiB pages leave the
  page under the boot stack unmapped as a guard. RAM regions from the
  device tree are normal cached memory; everything else is device memory
  that can never be executed.
- One top-level table serves both halves (TTBR0 and TTBR1), the way x86_64
  uses one PML4, so the kernel heap at `0xFFFF_9000_0000_0000` works on
  AArch64 without changes.
- Kernel stack overflow: every exception taken in the kernel first checks
  (with `AT S1E1W`) that its register frame fits on the current stack. If
  not, it switches to a small emergency stack, so the overflow is still
  reported instead of looping.
- Data aborts are reported as page faults (address, read or write, missing
  or protected page, kernel or user mode).
- The heap test and the stack overflow helper are shared by both
  architectures now (`main.rs`).
- Boot test: page tables and heap self-tests, plus a page fault and a stack
  overflow boot, as on x86_64.

### Step 15: timer, interrupts and threads on AArch64 (2026-11-14)

- `arch/aarch64/gic.rs`: the GICv2 interrupt controller of QEMU `virt` and
  the EL1 virtual timer (interrupt 27) at 100 Hz. When started in EL2, the
  entry code lets EL1 use the timer and zeroes the virtual offset.
- Every exception now also saves the FP/SIMD registers (q0-q31, FPSR,
  FPCR), because the kernel itself uses them; `switch_context` keeps x19-x30
  and d8-d15, the registers a function call must preserve.
- The scheduler, sleeping, parking and message ports from x86_64 run
  unchanged on AArch64. `sched.rs` only leaves out user programs there.
  The thread, sleep and port self-tests moved to `thread_tests.rs`, shared
  by both architectures.
- New self-test on both: two threads do floating-point work while the timer
  preempts them, and their results must match the same work done without
  interruption. Without the FP save in the exception entry it fails.
- The AArch64 boot test checks the timer, scheduler, sleep, ports and FP
  tests, also on the 2-core machine started in EL2.

### Step 16: programs in user mode on AArch64 (2026-11-14)

- Programs, capabilities, the ELF loader and system calls (`process.rs`,
  `syscall.rs`, `elf.rs`) are now shared by both architectures. Only the
  I/O-port calls 8 and 9 stay x86_64-only.
- AArch64 address spaces: each program has its own top-level table in
  TTBR0 that shares the kernel's entries (EL1 only) and adds slots 1..255,
  the same program addresses as on x86_64. Writable program pages are
  never executable, and the kernel can execute none of them. Switching
  threads loads TTBR0 and drops stale translations.
- Entering EL0 clears every general and FP/SIMD register. `svc #0` with the
  call number in x8 and arguments in x0-x3 reaches the same
  `syscall_dispatch`. Any other exception from EL0 stops only that program.
  The exception frame now keeps the program's stack pointer (SP_EL0).
- `neo-rt` has an AArch64 `_start` and system call stub; `fortress/build.rs`
  builds the user programs for the kernel's own processor.
- `user/crash`: a program that reads kernel memory. On both architectures
  it is stopped, the kernel carries on and no frame leaks.
- `hello-rust` and its checks run unchanged on AArch64. The Rust program
  tests moved to `program_tests.rs`, shared by both.

### Step 17: a boot image with the programs (2026-11-14)

- `bootfs.rs`: a read-only file system in memory, the boot image the
  loader puts next to the kernel (QEMU `-initrd`). The format is a plain
  ustar archive. Every header checksum and size is checked, so a damaged
  image is refused instead of being read past its end.
- x86_64 finds the image as the first PVH module. AArch64 finds it in the
  device tree (`linux,initrd-start` / `-end`). Both keep its memory away
  from the frame allocator.
- AArch64 kernels now start with the 64-byte header of the arm64 Linux
  boot protocol, and `scripts/elf2image.py` turns the ELF file into the raw
  Image. QEMU passes the device tree and the boot image only to such
  images, and U-Boot and the Raspberry Pi firmware use the same protocol.
  The ELF file still boots.
- `scripts/make-bootfs.sh x86_64|aarch64` builds the user programs and
  packs them under `bin/`. The boot tests pass the image. The self-test
  lists it, runs `bin/hello-rust` from it, and checks that two damaged
  copies are refused.
- AArch64 user programs are linked with 4 KiB segment alignment, which
  makes them about 5 times smaller.

### Step 18: programs read files and start programs (2026-11-14)

- Two new kinds of capability: `BootDir` (may list the boot image and open
  its files) and `File` (one read-only file: read it, or start it as a
  program).
- System calls 10-15: `open`, `read`, `list`, `spawn`, `wait`,
  `file_size`. A program's file name in the image becomes its thread name.
  `spawn` passes the new program a copy of one handle as its handle 0.
  `wait` works only on programs the caller started, and returns -255 for
  one the kernel had to stop. Every buffer is checked against the
  program's own memory.
- `neo-rt` wraps all of them.
- `user/runner`, started from the boot image with only a `BootDir` handle:
  it lists the image, reads README in two pieces, starts `bin/crash` and
  waits for it to be stopped, and checks that a missing file, a file used
  as a directory, a directory read as a file, waiting for someone else's
  program and a kernel buffer are all refused. The self-test checks its
  exit code on both architectures.

### Step 19: Neo DOS, the first command line (2026-11-14)

- Keyboard input over the serial console on both architectures
  (`arch::getc`). A new `Console` capability, and system call 16
  `read_input`, which waits until something is typed. There is no serial
  interrupt yet, so it looks every tick.
- `user/neodos`: Neo DOS 0.1, in the spirit of AmigaDOS. It has `DIR`,
  `TYPE`, `RUN` (a program's name alone works too, with or without `bin/`),
  `ECHO`, `VERSION`, `HELP` and `ENDCLI`. It echoes typed text and handles
  backspace. A started program gets the boot image as its handle 0. When
  the system stops a misbehaving program, Neo DOS says so and carries on.
- `neo.shell` on the kernel command line starts Neo DOS from the boot image
  with only the image and the console as handles. QEMU ends with status 33
  when it leaves with `ENDCLI`.
- Both boot tests type a short session (help, dir, type, a crashing
  program, an unknown command, echo, endcli) and check the answers.

Try it: `qemu-system-x86_64 -machine q35 -m 512M -nographic -kernel
target/x86_64-unknown-none/release/fortress -initrd "$(scripts/make-bootfs.sh
x86_64)" -append neo.shell`.

### Step 20: a disk (virtio block device) (2026-11-14)

- `virtio_blk.rs`: a legacy virtio block driver. It handles PCI on x86_64
  (`virtio-blk-pci,disable-modern=on`, registers on I/O ports, found by
  scanning PCI bus 0) and memory-mapped registers on AArch64 (the `virt`
  machine's 32 virtio-mmio slots). Only register access differs between
  the two; the request queue code is shared.
- One queue, one request at a time, waiting by polling. Reads of up to 8
  sectors are checked against the disk's size and the device's status.
  The driver is in the kernel as a bootstrap and will move to a driver
  process in user mode later.
- The frame allocator can now hand out physically contiguous frames,
  which the queue needs.
- PCI configuration access and 16- and 32-bit port I/O on x86_64.
- `diskfs.rs`: the same ustar file system as the boot image, read from the
  disk sector by sector. Listing reads only the headers, and a file's bytes
  are read when it is opened.
- Self-test, with the boot image copied onto the disk: list the disk,
  check that README is the same on disk and in the boot image, refuse a
  missing file and a read past the end, and run `bin/hello-rust` read from
  the disk. No frame may leak.

### Step 21: Neo DOS volumes, BOOT: and DH0: (2026-11-14)

- A directory handle now names its volume: the boot image (`BOOT:`) or the
  disk (`DH0:`). `open`, `read`, `list` and `spawn` work the same on both;
  a file read from the disk is held in memory while a handle refers to it.
- The disk now has its own contents (README "Neo Boing Platinum OS disk DH0:", old name at the time and the
  programs), built by `make-bootfs.sh ARCH disk`.
- Neo DOS 0.2 gets the disk as handle 2 when there is one. New commands:
  `CD vol:` (or just `vol:`), `INFO` (volumes and sizes), and `DIR vol:`.
  The prompt shows the current volume, `BOOT:>` or `DH0:>`.
- The boot tests on both architectures switch to `DH0:`, list it, show its
  README and run a crashing program from the disk; Neo DOS carries on.

### Step 22: typed input by interrupt (2026-11-14)

- The serial port now interrupts when a byte arrives: on x86_64 through
  the I/O APIC (ISA IRQ 4, with OUT2 set on the UART), on AArch64 as
  shared interrupt 33 of the GIC (PL011 receive interrupts).
- `input.rs`, shared by both: the handler moves the bytes into a 256-byte
  buffer and wakes the reading thread. A reader with nothing to read parks,
  so a waiting Neo DOS no longer wakes up every tick. A byte that arrives
  between the check and the park leaves an unpark behind and is not lost.
- On AArch64 the UART's interrupt is cleared before the bytes are read, not
  after: clearing it afterwards lost a byte that came in meanwhile, and
  input stopped after the first key.
- When Neo DOS ends, the kernel reports how many input interrupts it took;
  the boot tests on both architectures require at least one.

### Step 23: a keyboard driver in user mode (2026-11-14)

- Two new kinds of capability. An interrupt handle (`Cap::Irq`) lets a
  driver wait on one interrupt line with the new `irq_wait` call; the
  kernel's handler only counts the interrupt and wakes the driver. A
  typing handle (`Cap::Typing`) lets a driver add bytes to what the
  console reads, with the new `type_byte` call. The kernel can take a line
  back (`irq::revoke`), and the driver's wait then fails so it can end.
- `bin/keyboard` (x86_64): the PS/2 keyboard driver. It gets the
  controller's five ports, IRQ 1 and a typing handle, turns on the
  keyboard interrupt and scan code translation, and turns set 1 scan codes
  into characters (US layout, Shift and Caps Lock).
- The I/O APIC now routes ISA interrupts generally (line n to vector
  32 + n); IRQ 1 goes to the driver.
- With `neo.shell` the kernel starts the keyboard service next to Neo DOS,
  so typing in the QEMU window works as well as typing on the serial line.
- Self-test: the PS/2 controller's command 0xD2 presses keys with no one at
  the keyboard (Shift+H, I, space, 4, 2, Enter); Neo DOS's input must read
  `Hi 42` and a newline, the driver must end with 6 when its line is taken
  back, and no frame may leak.
- A fifth boot test types `echo Typed on PS/2!` and `endcli` with QEMU's
  monitor (`scripts/sendkeys.py`), through the real emulated keyboard.

### Step 24: a keyboard on AArch64 too (virtio-input) (2026-11-14)

- `virtio_input.rs`: the virtio keyboard of the `virt` machine
  (`-device virtio-keyboard-device`), legacy MMIO, by interrupt. The driver
  offers 64 event buffers; the device writes 8-byte input events into them
  and raises its interrupt (shared interrupt 16 + slot, INTID 48 + slot).
  The handler turns key presses into characters for the console input and
  offers the buffers again.
- `keymap.rs`: Linux key codes and PS/2 set 1 scan codes agree for the
  usual keys, so one US table with Shift and Caps Lock serves both.
- Like the disk driver, this one lives in the kernel as a bootstrap; on
  x86_64 the keyboard driver already runs in user mode. It moves out once
  a driver can be given device memory and DMA buffers as capabilities.
- A seventh AArch64 boot types `echo Typed on virtio!` and `endcli` with
  QEMU's monitor, and Neo DOS runs them.

### Step 25: the first window, drawn from user mode (2026-11-14)

- A new capability for device memory (`Cap::Mem`) and the `map_device`
  call (19): a driver maps a device's memory into its own address space,
  in a 1 GiB window above its code. Such pages are marked as device memory
  in the page tables (a free bit on both architectures), so they never go
  back to the frame allocator when the program ends.
- Port I/O calls now take a width (1, 2 or 4 bytes); the whole access must
  be inside the program's range.
- `display.rs` (x86_64) finds the PC's standard VGA card under QEMU (the
  Bochs display, PCI 1234:1111) and its framebuffer.
- `bin/display`: the display service. It gets the card's mode registers,
  its framebuffer and the clock chip's ports; it sets 800 x 600 at 32 bits
  and draws the desk: wallpaper, the Bar, a first window (in Serbian and
  English) and the Clock tile with the time from the clock chip. Text uses
  an 8x16 font made from DejaVu Sans Mono by `scripts/make-font.py`, with
  the Serbian Latin letters.
- `neo.shell` draws the desk before Neo DOS starts.
- Self-test: the service draws, ends with 0, and the kernel finds the right
  colours at five places in the framebuffer; no frame leaks.

### Step 26: the clock ticks (a display service that keeps running) (2026-11-14)

- `recv` (call 5) can now poll: with the flag set it returns at once with
  "not found" when the port is empty. `neo-rt` has `try_recv`.
- `bin/display` is now a service that keeps running. It draws the desk once,
  then reads the clock chip a few times a second and redraws only the Clock
  tile's face, the digits and the time on the Bar when the second changes.
  A message on its control port (tag 2) stops it; it ends with the number
  of redraws.
- `neo.shell` starts the display service beside Neo DOS instead of waiting
  for it, and stops it when Neo DOS ends ("Display service stopped after N
  clock redraws.").
- Self-test: the kernel lets the service run for 2.5 s, checks the pixels
  while it is still running, stops it and expects at least two redraws and
  no frame leaks.

### Step 27: the screen on AArch64 too (ramfb) (2026-11-14)

- `display.rs` is now shared by both architectures. On AArch64 the kernel
  finds QEMU's firmware interface (fw_cfg), looks up `etc/ramfb`, takes
  469 contiguous pages of RAM for an 800 x 600 framebuffer and hands its
  address over with one DMA write. It does this once at boot ("Screen:
  ramfb 800x600 at ...").
- The same `bin/display` program runs on both. Its handles are now: 0 the
  framebuffer, 1 its control port, 2 the clock (CMOS ports on a PC, the
  PL031 chip's page on AArch64), and on a PC 3 the card's mode registers.
- `neo.shell` starts the display service on AArch64 as well; the boot image
  there has 6 files.
- Self-test on AArch64 (with `-device ramfb`): the same five pixels, at
  least two clock redraws, no frame leaks. Without a screen it is skipped.
- Screenshot: `docs/img/first-window-aarch64.png`.

### Step 28: the mouse and the pointer (2026-11-14)

- `pointer.rs`: the kernel keeps the pointer's position (inside the screen)
  and buttons, and tells the display service of each change on its control
  port (tag 3), without waiting: if the service is behind, a move is
  dropped and the next one carries the new position.
- A new pointer capability (`Cap::Pointer`) and call 20 (`pointer_move`).
- Call 17 (`irq_wait`) can wait on two interrupt lines at once
  (`irq_wait_either`). The PC's PS/2 controller driver (bin/keyboard) uses
  it to run the mouse too, on IRQ 12: it turns 3-byte packets into moves.
- AArch64: virtio-input now drives up to four devices; mice (relative) and
  tablets (absolute) move the pointer, keyboards type as before.
- The display service draws an arrow at the pointer, keeping what it covers,
  and lifts it while the clock is redrawn. It now looks for work every
  20 ms.
- Self-test on x86_64: three mouse packets injected through the controller
  (command 0xD3) put the pointer at (440, 330) with the left button down and
  the arrow drawn there. Shell boots on both architectures move the mouse
  through QEMU's monitor and check where the pointer ends up.
- Screenshot: `docs/img/pointer.png`.

### Step 29: windows that move (2026-11-14)

- The display service keeps its desk as a small scene (wallpaper, the
  Clock tile, the first window, the Bar on top) and repaints only a
  rectangle of it, back to front, with clipping: when the window moves,
  the area it left and the area it covers; when the clock ticks, the tile
  and the Bar's time (under the window, if the window is over them).
- Press the left button on the window's title bar and move: the window
  follows the pointer. Its title bar stays on the desk, above the Bar.
- Self-test on x86_64: injected mouse packets grab the title bar and drag
  the window from (90, 100) to (190, 250); the kernel finds the title bar
  at the new place and the wallpaper at the old one.
- Screenshot: `docs/img/window-dragged.png`.

### Step 30: a contributor guide (2026-11-14)

- `CONTRIBUTING.md` (English) and `CONTRIBUTING.sr.md` (Serbian): what is
  needed, building and testing, the code's layout, the rules a change must
  keep, and how to add a program, a service and a system call, with first
  tasks.
- `rustfmt.toml` (lines up to 120 characters): all code formatted with it,
  and CI checks the formatting.
- The system call table at the top of `syscall.rs` now lists calls 17-20
  and the newer arguments.

### Step 31: windows for programs, through shared memory (2026-11-14)

- Shared memory: call 21 (`share`) makes a block of zeroed, contiguous
  pages (`Cap::Shared`), which `map_device` maps as ordinary memory. The
  block is freed when the last handle and the last mapping are gone; a
  mapping keeps it alive even if the handle is closed. `file_size` on such
  a handle gives its size.
- Handles in messages: call 22 (`send_handle`) sends a copy of one of the
  sender's handles with a message; `recv` now fills six words, the sixth
  being the handle that came along (or none).
- The display service publishes its port as "display". A program sends
  `WINDOW_TITLE` (8 bytes of title), then `WINDOW_OPEN` with its pixels'
  shared memory and size, and `WINDOW_DRAWN` after drawing. The service
  checks the size against the block, maps it, frames it with a title bar
  and copies it to the screen inside the clip. Up to three program
  windows, each dragged like the first, topmost first.
- Programs started by Neo DOS may look ports up when Neo DOS may, so
  `hello-window` (new) runs from the command line.
- Self-test on both architectures: hello-window opens its window; the
  kernel finds its pixels and title bar on the screen, then stops the
  service and checks that no frame leaked (the shared block included).
- Screenshot: `docs/img/program-window.png`.

### Step 32: clicks reach windows; a click raises a window (2026-11-14)

- Programs can make message ports (call 23, `new_port`) and send without
  waiting (call 24, `try_send`). A port passed in a message keeps only its
  send right, so the receiver can send to it but not read it.
- A window's program may pass an event port (`WINDOW_EVENTS`) before
  `WINDOW_OPEN`. Clicks inside the window's pixels reach it as
  `EVENT_CLICK` (position inside the window and the buttons just
  pressed); the display service never waits on a slow program. When the
  service stops, every such program gets `EVENT_QUIT`.
- Pressing any button on a window raises it in front of the others; the
  title bar still drags it. `WINDOW_CLOSE` takes a program's window away.
- hello-window answers clicks: left turns its disc amber (or white again),
  right closes the window; it also ends on `EVENT_QUIT` or after 30 s.
- Self-test on x86_64: injected mouse moves and clicks turn the disc and
  then close the window; the program ends with 1 change.
- Screenshot: `docs/img/window-raised.png`.

### Step 33: keys go to the window in focus (2026-11-14)

- A key focus capability (`Cap::KeyFocus`) and call 25 (`focus_keys`):
  the holder says which port keyboard bytes go to. While a window has the
  focus, what the PS/2 or virtio keyboard types reaches its program as
  `EVENT_KEY` (never waiting on it) instead of Neo DOS; the serial console
  always types into Neo DOS.
- The display service holds it (handle 3; the PC's mode registers moved to
  handle 4). A new program window gets the focus; a click gives it to the
  window clicked, or back to the console when the click is on the desk or
  the first window; closing the window or stopping the service gives it
  back too.
- hello-window: A turns the disc amber or white, Q closes the window.
- Self-test on x86_64: after a click, A and Q typed on the PS/2 keyboard
  reach the window and not the console; after the window closes, X reaches
  the console again.

### Step 34: neo-gfx, drawing and text for every program (2026-11-14)

- `user/neo-gfx` (new library): `Canvas` over 32-bit pixels with a clip
  rectangle: rectangles, outlines, discs, rings, lines and text in the Neo
  8x16 font (which moved here from the display service; `make-font.py`
  writes it here now). `Window` opens a window through the display service
  in one call and turns its messages into events (`Click`, `Key`, `Quit`).
- The display service draws the desk with the same canvas.
- hello-window uses it: a greeting at the top, typed keys appear on a line
  (Backspace removes one), Esc or a right click closes the window, a left
  click turns the disc. It ends with ten times the colour changes plus the
  line's length.
- Self-test on x86_64: "hi" typed on the PS/2 keyboard shows in the window,
  Esc closes it, the program ends with 12.
- Screenshot: `docs/img/typing-in-window.png`.

### Step 35: Neo DOS in a window (the terminal) (2026-11-14)

- The kernel can copy what programs print on the console to a port
  (`console::set_tee`), 16 bytes per message, never waiting on it.
- `bin/terminal` (new): opens an 80 x 25 window through the display
  service, draws the console text as it comes (with scrolling, backspace
  and an amber cursor), and passes keys typed in its window on to the
  console (call 18 with a third argument of 1: straight into the console,
  not back to the window in focus).
- `neo.shell` starts the terminal beside the display service, so Neo DOS
  runs in a window on the desk as well as on the serial console. The
  display service now allows windows up to 640 x 400 and moves a large one
  left and up until it fits above the Bar.
- Self-test on both architectures: text printed shows in the window, a key
  typed there reaches the console, nothing leaks.
- Fixed: the x86_64 self-test's final result had stopped including the
  click test (a formatting change had hidden it); it includes every test
  again.
- Screenshot: `docs/img/terminal.png`.

### Step 36: the Serbian Latin keyboard layout (2026-11-14)

- `user/neo-keys` (new): one keyboard translation shared by the kernel's
  virtio keyboard driver and the PS/2 keyboard service, in place of
  `fortress/src/keymap.rs` and the service's own tables. It knows the US
  layout and Serbian Latin (QWERTZ: z and y swap places; č, ć, ž, š, đ sit
  right of L and P, as on a Serbian keyboard). Left Alt+Shift switches
  between them.
- Typed letters travel as UTF-8 all the way: the drivers type each
  character's bytes, the console lets bytes from 0x80 up through, Neo DOS
  reads and echoes whole characters (Backspace removes a whole letter),
  and the terminal keeps a character per cell. The window font already
  had the Serbian letters.
- Programs get a 64 KiB stack (was 16 KiB): the terminal's screen of
  characters no longer fits in 16.
- Tests: the PS/2 self-test now also switches layout and types č and z;
  on both architectures a Neo DOS session typed through QEMU's monitor
  switches layout with Alt+Shift and echoes "čšđ".
- Screenshot: `docs/img/serbian-keys.png`.

### Step 37: arrows, Home, End, Delete and line editing (2026-11-14)

- `neo-keys` turns the arrows, Home, End and Delete into the escape
  sequences a VT100 terminal sends (`ESC [ D` for Left, `ESC [ 3 ~` for
  Delete), so a program reads them the same way from either keyboard
  driver and from the serial line. The PS/2 service understands the 0xE0
  prefix those keys come with.
- Neo DOS edits the line: Left and Right move the cursor, Home and End
  jump to the ends, Backspace and Delete remove the letter before or under
  the cursor, and typing in the middle inserts. Serbian letters count as
  one letter each.
- Tests on both architectures: a serial session uses the escape sequences
  (Home, Left, Backspace, End, Delete), and a session typed through QEMU's
  monitor presses the real keys on PS/2 or virtio.
- Screenshot: `docs/img/line-editing.png`.

### Step 38: command history in Neo DOS (2026-11-15)

- Neo DOS 0.3 keeps the last 16 lines typed (not empty ones, not the same
  line twice in a row). Up and Down step through them; Down past the
  newest brings back the line that was being typed.
- `HISTORY` lists them, numbered; `HELP` mentions the editing keys.
- Tests on both architectures: Up twice runs an earlier line again,
  `HISTORY` shows lines 14 and 15 as expected, and Down restores the
  unfinished line.

### Step 39: the keyboard layout on the Bar (2026-11-15)

- The kernel keeps the layout in use (`input::layout`), so both keyboard
  drivers and the Bar agree. Call 26, `keyboard_layout`, sets, switches
  or reads it; it needs the typing capability (a keyboard driver) or the
  key focus capability (the display service). A change is sent to the
  display service as `LAYOUT_CHANGED` (tag 9).
- The drivers read the layout before each key and report it when
  Alt+Shift switched it.
- The Bar shows a white "US" or a teal "SR" box left of the time; a click
  on it switches the layout and leaves the keyboard focus where it was.
- Self-test on both architectures (it runs where there is a screen): a
  driver's switch shows "SR", a pointer click on the box switches back to
  "US", nothing leaks.
- Screenshot: `docs/img/layout-on-bar.png`.

### Step 40: shared-memory rings for large messages (2026-11-15)

- `user/neo-ring` (new, used by programs and the kernel): a one-way byte
  ring laid over a shared memory block. A 64-byte header holds the bytes
  written and the bytes read, each moved by one side only (Release and
  Acquire ordering, no lock). A port message is the doorbell, so the
  reader sleeps in `recv` while the ring is empty.
- `bin/ring-send` (embedded for the self-test): makes a 64 KiB block,
  passes it to the kernel, and writes one megabyte of a test pattern in
  odd-sized pieces that wrap around the ring's end, waiting a tick when
  the ring is full.
- Self-test on both architectures: the kernel reads the ring from the
  other side and checks every byte, then checks that the block's frames
  come back.
- This closes the last open "programs and messages" target of M1.

### Step 41: decision record on Fortress and Genode (2026-11-15)

- `docs/decisions/0001-fortress-and-genode.md` and its Serbian twin:
  the options, the proposed choice (keep Fortress as the bootstrap, keep
  programs on `neo-rt` only, and switch when three named triggers hold),
  how each `neo-rt` call maps onto Genode, and what that means for the
  hours report. Status: proposed, for the project owner to accept.
- The licence is decided by the project owner: GPL version 3 or later for
  this repository and the public one. CONTRIBUTING says so in both
  languages.

### Step 42: twelve starter tasks (2026-11-15)

- `docs/STARTER-TASKS.md` and its Serbian twin: twelve first tasks (Neo
  DOS, keyboard and text, desk and windows, kernel and tests), each with
  its size and the test that proves it done. They become issues on the
  public repository when the code moves there.
- CONTRIBUTING's "Where to start" points to them.

## Step 43: the first Neo program on Genode/seL4

- neo-rt has a `genode` feature: every system call goes to one C function.
  `genode/repos/neo` implements exit and print with Genode services; the
  unchanged program in `genode/neo-hello` runs on Genode 24.11 + seL4
  under QEMU (`scripts/test-genode-x86_64.sh`, needs a Genode tree).
- Decision 0001 accepted, with the Genode trial started at once.
- The code moved to the public repository; the starter tasks are issues
  #3 to #14. M1 is closed.

## Step 44: a bootable PC image (GRUB, BIOS and UEFI)

- Fortress also carries a Multiboot2 header. The entry code passes the
  loader's magic to `kmain`, which turns the Multiboot2 information
  (command line, first module, memory map) into the PVH start info the
  rest of the kernel already reads (`pvh::BootInfo::from_multiboot2`).
- `scripts/make-usb-image.sh` builds `target/neo-x86_64.iso`, a hybrid
  ISO from grub-mkrescue for CD or USB stick. Its menu starts the desk and
  Neo DOS, or the self-test.
- `scripts/test-usb-x86_64.sh` boots it with SeaBIOS and with OVMF (UEFI);
  the self-test must pass both times. CI runs it in a new `pc-image` job.
- Screenshot: `docs/img/uefi-desk.png`, the desk booted from the ISO under
  UEFI.

## Step 45: the screen on real PCs (UEFI GOP and VBE)

- Fortress's Multiboot2 header asks GRUB for 800 x 600 at 32 bits. GRUB
  sets it through UEFI GOP or VBE and reports the framebuffer (tag 8);
  `pvh::boot_framebuffer` keeps it and the frame allocator never hands
  its memory out (UEFI may place it in ordinary RAM).
- When that framebuffer fits the desk (800 x 600, 32 bits, 0x00RRGGBB, no
  padding), the display service gets it without the Bochs mode registers
  and keeps the mode it finds. Otherwise the Bochs card is used as before.
- `scripts/test-usb-x86_64.sh` now boots three times: BIOS, UEFI, and UEFI
  with no VGA card at all (only ramfb behind GOP), and checks that the
  desk is drawn on the loader's framebuffer each time.
- Screenshot: `docs/img/gop-desk.png`, the desk on a GOP-only screen.

## Step 46: ports and messages on Genode

- The Genode side of neo-rt is now a library, `neo_genode`, that every Neo
  component links. Besides exit and print it maps sleep to the Timer and
  the port calls (find_port, new_port, send, try_send, recv, close) to a
  new server, `neo_ports`, which holds the ports of all Neo components by
  name. Starting handles come from the component's config.
- Two new unchanged neo-rt programs, `neo-echo-server` and
  `neo-echo-client`, exchange 100 messages through two ports on Genode
  and seL4 under QEMU (`run/neo_echo.run`); all 100 answers are right.
- The Genode programs share one Cargo workspace (`genode/Cargo.toml`).

## Step 47: USB, part 1: the xHCI controller

- `fortress/src/xhci.rs` finds an xHCI controller on the PCI bus, resets
  it and gives it the device context table (with scratchpad pages when it
  asks for them), a command ring and an event ring. It starts it, checks
  the rings with a No-Op command, and reports which root ports have a
  device plugged in. It polls; MSI comes later.
- `arch::delay_us` for short device waits.
- A sixth x86_64 boot runs with `qemu-xhci`, a USB keyboard and a USB
  mouse, and checks that both devices are seen.

## Step 48: USB, part 2: setting devices up

- `fortress/src/usb.rs` sets up each device the controller sees: it resets
  the port (USB 2), takes a slot (Enable Slot), gives the device an
  address with a context for its control endpoint (Address Device), and
  reads its device and configuration descriptors through control
  transfers. A HID boot keyboard or mouse is configured and switched to
  the boot protocol; its interrupt endpoint is noted for reading reports.
- The boot log lists each port: vendor and product, speed, slot, and what
  the device is. The USB boot test now plugs in a keyboard, a mouse and a
  tablet (not a boot device) and checks all three.

## Step 49: USB, part 3: typing and pointing

- For every boot keyboard and mouse, `usb.rs` adds the interrupt IN
  endpoint to the device's slot (Configure Endpoint) and keeps eight
  transfers queued on it. A kernel thread, `usb`, polls the event ring a
  hundred times a second, hands each report on and queues its buffer
  again.
- Keyboard reports are compared with the previous one; modifier bits and
  keys that went down or up become key events through neo-keys (both
  layouts, Alt+Shift, arrows), into the same console input as PS/2 and
  virtio. Mouse reports move the pointer.
- A seventh x86_64 boot types a Neo DOS command on the USB keyboard and
  moves the pointer with the USB mouse, with no PS/2 input at all.

With steps 44 to 49, a PC that boots the ISO through UEFI gets the desk on
its screen and works with USB keyboard and mouse: what is left for a first
boot on real hardware is trying it on real machines and fixing what they
show.

## Step 50: every PCI bus, and registers above 4 GiB

- New `pci.rs` walks the PCI tree once at boot: every device and function
  on bus 0, then through each bridge to the buses behind it, as the
  firmware numbered them. The xHCI, virtio disk and Bochs display drivers
  ask it instead of looking at bus 0 only; on a real PC the USB
  controller usually sits behind a PCI Express root port.
- A device's memory BAR is sized and mapped. UEFI firmware puts 64-bit
  BARs high (OVMF at 768 GiB), above the identity map, so those registers
  are mapped uncached into a device window in the kernel half. Before
  this, the USB controller was not usable under UEFI.
- The sixth x86_64 boot puts the USB controller behind a root port (bus
  1); the PC image test has a USB controller in all three boots.

## Step 51: USB hubs

- A hub is set up like any device, then told to the controller as a hub
  (Configure Endpoint with the hub bit, its port count and, at high
  speed, the translator think time). Its ports are powered and, one at a
  time, reset and set up: each device behind it gets the route through
  the hubs in its slot context, and low- and full-speed devices behind a
  high-speed hub name the hub's transaction translator.
- Hubs nest up to the five tiers USB allows. The boot log names a port
  by its path, `5.3` for port 3 of the hub on root port 5. USB 3 hubs
  are listed but not walked yet; keyboards and mice show on their USB 2
  side.
- Full-speed devices may use 8 to 64 bytes per packet on endpoint 0: the
  first 8 bytes of the device descriptor are read and the controller is
  told the real size (Evaluate Context) before anything longer. QEMU does
  not mind; real keyboards do.
- An eighth x86_64 boot puts the USB keyboard and mouse behind a hub and
  types a Neo DOS command through it.

## Step 52: ACPI tables

- New `acpi.rs` finds the root pointer (from PVH, from GRUB's Multiboot2
  tags 14 and 15, or in the BIOS area) and reads the static tables.
- From the MADT: the number of processors, where the I/O APIC is, and
  the interrupt source overrides. ISA interrupts (keyboard, mouse,
  serial) are routed to the GSI the PC says, with its polarity and
  trigger mode, instead of assuming QEMU's wiring.
- From the FADT and the DSDT's `_S5_` object: the power management
  registers and sleep type. When Neo DOS ends on a real PC, Fortress
  switches the machine off (asking the firmware for ACPI mode first if
  needed) instead of halting.
- Boot 1 runs with two processors and checks the count; a ninth boot
  runs without QEMU's test exit device and expects QEMU to be switched
  off. The PC image test checks the tables under BIOS (ACPI 1.0) and UEFI
  (ACPI 2.0, XSDT).

With steps 50 to 52 the parts a real PC most often differs from QEMU in
are covered; next is trying the image on real machines.

## Step 53: Dijana on the desk

- Dijana, the logo and first resident of Neo Boing Platinum OS, is on
  the desk. `scripts/make-dijana.py` turns her sprite sheet
  (`assets/dijana/pixel/`, 12 frames of 64x48: idle, sniff, sleep, with
  the atlas durations) into `neo-gfx/src/dijana.rs`, palette indices with
  0 for transparent; `Canvas::sprite` draws them.
- She lives on the Bar, left of the layout switch, in front of the
  windows like the Bar itself. She greets once at start-up in a speech
  bubble (Serbian and English), breathes and wags, sniffs when the
  pointer comes close, falls asleep after half a minute without the
  pointer moving and wakes when it moves; a click on her answers with a
  hint (HELP in Neo DOS). That is the behaviour of specification chapter
  8c that needs nothing more than the desk.
- Her head is the logo at the left end of the Bar; the first window shows
  her beside the name "Neo Boing Platinum OS". The name also replaces
  the old name "Neo OS" in the GRUB menu, Neo DOS VERSION and the README files of
  the boot image and the disk.
- The display self-test checks her colours in her place, that her frame
  changes, and the greeting bubble, on both architectures.

## Step 54: USB interrupts (MSI and MSI-X)

- `pci.rs` reads a function's capability list and points its interrupts
  at a vector on this CPU as a message: MSI when the function has it,
  else entry 0 of its MSI-X table (in BAR 0 or another BAR). The old
  interrupt pin is switched off.
- The xHCI driver turns on interrupter 0 (at most one interrupt per
  millisecond) and the controller's interrupts, on vector 48. The kernel's
  handler only counts and wakes the USB thread (interrupt line 16 of
  `irq.rs`); the thread handles the events and sleeps again, instead of
  looking a hundred times a second. After each round it clears the
  controller's event interrupt and busy flags, so an event taken early
  cannot leave the interrupter stuck.
- Before trusting them, the USB thread sends a No-Op command and expects
  an interrupt within a tenth of a second. A controller with neither MSI
  nor MSI-X, or whose interrupts do not arrive, is polled as before; the
  boot log says which.
- QEMU's `qemu-xhci` has only MSI-X. The x86_64 boot test types on it,
  then on an NEC controller with only MSI, then on one with no message
  interrupts at all; the USB line at the end counts interrupts.

## Step 55: hot-plug, the boot log on screen, a guide for testers

- USB devices can be plugged in and pulled out while the system runs, on
  the root ports. The controller's port status change events wake the
  USB thread; it waits 100 ms for the contacts to settle and sets up
  what was plugged in (keyboards and mice start reporting at once), or
  stops reading what was pulled out, frees its slots (Disable Slot) and
  gives back every page it had. Changes behind a hub need the hub's own
  interrupt endpoint and come later.
- Setting a device up takes a while, so the USB thread takes the
  controller out of its lock meanwhile and interrupts carry on. Events
  that arrive while a command waits for its own answer are now kept for
  the thread instead of dropped: before, a keyboard report lost that way
  would also have lost its buffer for good. A failed Configure Endpoint
  gives its pages back.
- The USB thread now starts whenever there is a controller, even with
  nothing plugged in at boot.
- The kernel keeps the last 64 KiB of its messages in memory. A new call
  (27, for the holder of the console) reads them, and Neo DOS shows them
  with `BOOTLOG` (pages of 20 lines, or `BOOTLOG USB` for the lines with
  a word): on a real PC the screen is the only place to read them. The
  kernel's banner now says "Neo Boing Platinum OS".
- [REAL-PC-TEST.md](REAL-PC-TEST.md) (SR and EN) walks a tester through
  writing the stick, booting, what to look at and how to report it; a
  "Real PC report" issue template asks for the same.
- New x86_64 boot 10 plugs a USB keyboard in while Neo DOS runs, types
  with it and pulls it out; boot 9 reads the log with BOOTLOG first. The
  AArch64 test finds the banner with BOOTLOG too.

## Step 56: hot-plug behind USB hubs

- A hub tells which of its ports changed on its own interrupt endpoint:
  a bitmap, bit n for port n. The kernel now reads it like a keyboard's
  reports, and keeps each hub's control endpoint and place (route, depth,
  translator) after the boot walk, so it can ask the hub about a port
  later.
- When a hub reports a change, the USB thread reads that port's status,
  clears its change bits, and sets up what was plugged in (after 100 ms
  to settle) or forgets what was pulled out. A device pulled out and
  plugged in again before the thread looked is forgotten and set up anew.
- Devices are now remembered by their path ("5.2.3"), not only their root
  port. Pulling out a hub forgets everything behind it, the farthest
  devices first, stops reading the hub and frees every slot and page.
  A hub plugged into a hub is walked and watched like the others.
- The boot log shows each hub's status endpoint ("reports on endpoint
  0x81, 2 bytes").
- New x86_64 boot 11: a keyboard plugged into a hub port is set up, pulled
  out; then a second hub is plugged into the first, a keyboard into it,
  and the second hub is pulled out with the keyboard (2 devices).

## Step 57: Dijana's tip after an error, and her good night

- Chapter 8c says Dijana speaks up by herself only at first start, after
  an error and when called, and curls up at "Good night". Both are in:
- After an error Neo DOS finds the display service by name and sends it
  a tip request (`DIJANA_TIP`, with the kind): an unknown command, a
  missing file, a program the system stopped, or one that ended with an
  error code. Dijana wakes if she was asleep and says a short tip in
  Serbian and English ("A program crashed; the rest is fine.").
  `neo_rt::dijana_tip` sends one from any program that may look ports up.
- When Neo DOS ends and the system shuts down, the kernel stops the
  display service with "good night": Dijana says "Laku noć! Vidimo se
  sutra." / "Good night! See you tomorrow." and curls up asleep; the
  desk goes 1.5 s later. The kernel's own self-tests stop it at once.
- The service now ends with its redraws and the number of tips; the
  kernel logs both. The display self-test asks for a tip and checks it
  was given; boot 4 (both architectures) checks the two tips after
  `crash` and `nope` and the good night.

![Dijana's tip after a program crashed](img/dijana-tip.png)

![Dijana says good night](img/dijana-good-night.png)

## Step 58: the compositor's first piece, a back buffer

- The display service used to draw straight on the framebuffer: on a
  repaint the wallpaper showed for a moment before the windows were
  drawn over it again (flicker while dragging a window), and the arrow
  read back what it covered from video memory, which is very slow on
  real graphics cards and on AArch64's device mapping.
- Now the desk is drawn in a back buffer: 800 x 600 pixels of ordinary,
  cached memory the service makes for itself (a shared block nobody else
  holds). Only finished areas are copied to the screen, one aligned
  32-bit write per pixel.
- The pointer's arrow lives only on the screen: it is laid on top while
  an area is copied, so the desk under it never has to be saved or put
  back, and nothing is read from video memory any more.
- This is the base the rest of the compositor builds on: windows drawn
  into their own buffers, moved without redrawing, then shadows and the
  Neo Silver look.
- All boot tests check the same pixels as before on both architectures
  and on the PC image (BIOS, UEFI, GOP).

## Step 59: USB and PCI in Neo DOS, for reports from real PCs

- A new call (28, for the holder of the console) gives what the machine
  has right now as text, one device a line: the USB devices that are set
  up (including those plugged in later, behind hubs too, in port order:
  "5.10" after "5.9") or every PCI function with its place,
  vendor:device, class and a short name for the class ("USB 3 (xHCI)",
  "NVMe storage", "HD audio" …).
- Neo DOS shows them with `USB` and `PCI` (also `LSUSB`, `LSPCI`). Unlike
  `BOOTLOG USB`, `USB` shows the present, not what happened at boot.
  On AArch64 it says there is no PCI bus (QEMU's virt machine lists its
  devices in the device tree).
- REAL-PC-TEST (SR and EN) and the "Real PC report" template ask testers
  for photos of both.
- Boot tests: `USB` behind a hub (boot 8), `USB` with nothing plugged in
  and `PCI` (boot 9), `PCI` on AArch64.

## Step 60: the Meter tile (Merač)

- A second tile on the desk, under the Clock: how busy the processor was
  in the last second, how much memory is in use out of the usable RAM,
  and how many threads run. Each reading has a gauge that turns amber
  above 80 %. It is read once a second, with the clock.
- The kernel counts timer ticks that find the idle thread running, and
  the frame allocator counts the usable RAM the firmware reported. A new
  call (29, `stats`, open to every program) hands out ticks, idle ticks,
  the timer rate, usable and free frames and the thread count.
- Bug fixed on the way: the window click test checked that a closed
  window was gone by comparing a pixel with the wallpaper, at a place the
  new tile now covers; it now looks below the tiles.
- The display self-test checks two more pixels (the tile and the end of
  its memory gauge) on both architectures and on the PC image.

![The Meter tile under the Clock](img/meter-tile.png)

## Step 62: the disk can be written

Steps 62 to 64 make the disk (DH0:) writable, so that Neo can keep
files. They are not the Genode steps listed below: Genode's sources are
not reachable from the cloud container, so those cannot be built or
tested here, and are left for a machine that has them.

- The virtio block driver writes sectors. A disk the host offers
  read-only (the RO feature bit) refuses writes before anything is sent.
- `diskfs.rs` writes files into the disk's ustar archive without a new
  format: a file is appended before the end of the archive, a rewritten
  file is appended again and the latest copy wins, a deleted file is an
  empty entry with mode 0 that hides the earlier copies. Nothing is
  rewritten in place, and `tar` still reads the image. The order of
  writing is the data, then the new end of the archive, then the header
  that makes the file exist, so a crash loses at most the file being
  written.
- Names are checked (no empty name, no `..`, no leading or doubled
  slash, at most 100 bytes), `bin/` cannot be replaced or deleted, a
  file is at most 4 MiB, and a full disk says so.
- The disk image for DH0: now has 4 MiB, with room after the archive.
- The disk self-test runs twice: on a read-only disk it checks that
  writes are refused; on a writable copy it writes, rewrites, deletes and
  reads back files (one of 20 000 bytes, across several requests), then
  the host's `tar` lists the image. Both architectures.

## Step 61: the Calculator tile (Kalkulator)

- A third tile, bottom left: whole numbers up to twelve digits, the four
  operations worked left to right (2 + 3 * 4 = 20, as on a pocket
  calculator), C to clear. It is clicked with the mouse where no window
  covers it; it is narrow enough that the Neo DOS window leaves it whole.
- Dividing by zero does not crash anything: the display shows "/ 0 ?"
  and Dijana says "Nulom se ne deli. Pritisni C." / "No dividing by
  zero. Press C." (it counts as one of her tips). A result too large
  shows "Too big·Veliko".
- New x86_64 self-test: the injected PS/2 mouse clicks 7 * 6 =, and the
  display must show the same pixels as typing 42 after C; then 1 / 0 =
  must give exactly one tip.

![The Calculator tile after 1 / 0 =, with Dijana's answer](img/calculator-tile.png)

## Steps 63 and 64: Neo DOS writes, and it stays

- Three new calls (40 to 42) work on a directory handle of the disk:
  `put` (the name and the contents in one buffer, up to 256 KiB), `remove`
  and `volume_status` (writable or not, and the free bytes). On the boot
  image they answer Denied. A full disk or a file that is too large says
  so (`ERR_FULL`). `neo-rt` has `put`, `remove` and `volume_status`.
- Neo DOS has `WRITE <file> <text>`, `COPY <from> <to>` (files up to 32
  KiB, from either volume) and `DELETE <file>`. `INFO` now tells whether a
  volume is read only or read and write, with the free space.
- The boot test writes from Neo DOS, checks that the host's `tar` reads
  the disk and the file, then boots the same disk again and checks that
  the written file is still there and the deleted one is not.

## Step 68: the Neo menu, and shutting down with the mouse

(Steps 65 to 67 are Neo DOS work, done in parallel.)

- A click on Dijana's head and "Neo" at the left end of the Bar opens
  the Neo menu, upwards and over everything: "O sistemu · About" (Dijana
  names the system), "Pomoć · Help" (where help is) and "Laku noć · Shut
  down". A click on an item does it and closes the menu; a click
  anywhere else only closes it and goes no further.
- Shut down needs no keyboard: a new call (43, `shut_down`, for the
  holder of the key focus) puts an end-of-input byte (Ctrl+D) in the
  console input, whoever has the focus. Neo DOS ends on it as on ENDCLI,
  whatever was typed on the line; Dijana says good night and the PC
  switches off. Ctrl+D typed at the prompt does the same.
- The call table in `syscall.rs` now lists calls 40 to 43.
- New x86_64 boot 12: with the mouse only, open the menu, choose About,
  open it again and choose Shut down; Neo DOS must end with code 0.

![The Neo menu on the Bar, after About](img/neo-menu.png)

## Step 69: closing windows, and the window list on the Bar

- The amber dot at the left of every title bar is now the close box. A
  click on it asks the window's program to close (an `EVENT_QUIT`), and
  the program takes its window away as it ends. The Welcome window is
  the desk's own: its close box hides it, and About in the Neo menu
  brings it back, in front.
- The Bar lists the open windows, a button each in the order they
  opened (Welcome is "Dobrodošli"). The front window's button is lit; a
  click on a button brings its window to the front and gives it the
  keys. The Bar is drawn again whenever a window opens, closes or comes
  to the front.
- Fixed while doing it: hello-window and the terminal ended on
  `EVENT_QUIT` without telling the desk, so their windows stayed on the
  screen after the program was gone. They close their window first now
  (neo-gfx `Window::close` takes `&self`).
- The x86_64 click self-test closes hello-window with its close box
  instead of Esc, checks its button on the Bar before and its absence
  after, then closes the Welcome window and brings it back from the Neo
  menu, all with the mouse.

![Three windows listed on the Bar: Dobrodošli, Neo DOS and Zdravo!](img/window-list.png)

## Step 65: scripts for Neo DOS

- `ECHO text > file` writes a file, `ECHO text >> file` adds a line to
  one (up to 8 KiB), so a script can be made a line at a time.
- `EXECUTE file` runs the lines of a script as commands (a line starting
  with `;` is a comment; a script is up to 4 KiB; scripts do not run
  scripts; `ENDCLI` in a script ends the script).
- Like AmigaDOS, Neo DOS runs `s/startup-sequence` on DH0: when it starts,
  if the disk has one. The boot test writes one, runs it by hand, then
  boots the same disk again and checks that it runs by itself.

## Step 70: minimizing windows to the Bar

- The grey dot beside the close box minimizes a window: it leaves the
  desk (what was under it shows again), the keys go back to the console,
  and its button on the Bar turns grey.
- A click on a grey button brings the window back, in front, with the
  keys; a click on the lit button (the front window's) minimizes it, as
  on most desks. About in the Neo menu also brings back a minimized
  Welcome window.
- Minimized windows are neither drawn nor hit by clicks; programs keep
  running and drawing in their memory, and show it when they come back.
- The x86_64 click self-test now also minimizes hello-window with its
  grey dot, checks the desk and the grey button, and brings it back
  from the Bar with the disc still amber.

![Neo DOS minimized: its button on the Bar is grey](img/window-minimized.png)

## Step 66: RENAME and SEARCH in Neo DOS

- `RENAME <from> <to>` (on the disk, one volume): a copy and then a
  delete, so a failed copy leaves the original; it refuses a name that is
  already there, and the boot image stays read only.
- `SEARCH <word> [volume:]` prints the lines of the text files that hold
  the word, in any case, as `file:line: text`, and how many lines in how
  many files. Programs (files with a zero byte) are skipped; the first 32
  KiB of a file are read.
- Tested on both architectures on the same disk as the scripts.

## Step 67: the screen the boot loader gives, 1920 x 1080 first

- The Multiboot2 header now asks for 1920 x 1080 at 32 bits (it was
  800 x 600). The kernel accepts any 32-bit mode of at least 800 x 600
  that the loader sets, with a pitch it reports; the display service
  draws the 800 x 600 desk in the middle (back buffer copied with an
  offset and the real pitch) and keeps the rest black (steps 71 to 73 then
  made the desk fill the screen). New call 44
  (`screen_mode`) tells the service the mode. QEMU's ISO test boots show
  1920 x 1080 on BIOS and on UEFI, and the desk's pixel checks pass at
  the offset. The desk itself does not scale to Full HD yet.
- Names for machines the project has reports from: the AMD Zen 2
  platform (1022:1480, Threadripper 3000 and PRO 3000WX, TRX40, WRX80,
  X570), and Intel Arc B580 and B570 (Battlemage, 8086:E20B and E20C).
  The boot log has a `Platform:` and a `Graphics:` line, and `PCI` in Neo
  DOS shows the names. See [TEST-MACHINES.md](TEST-MACHINES.md).

## Steps 71 to 73: the desk fills the screen

- The desk takes the size of the screen the boot loader gives, from
  800 x 600 up to 2560 x 1440 (the back buffer is a shared piece of memory,
  now up to 16 MiB); a larger screen gets the desk in the middle. In the
  display service the sizes `W` and `H` became `desk_w()` and `desk_h()`,
  read once at start-up, and everything fixed to the right or bottom edge
  (the Bar, the layout switch, Dijana and her bubble, the Neo menu, the
  task buttons, the Clock and Meter tiles, the Calculator) is worked out
  from them. New windows still open in the 800 x 600 corner, so they come
  up in the same place on every screen. The kernel's pointer is held to the
  desk, and the self-tests take their pixels and clicks from the desk's
  size (the ISO test now draws, clicks and types on a 1920 x 1080 desk in
  BIOS and UEFI).

  ![The desk on a 1920 x 1080 screen](img/desk-1920x1080.png)

## Step 72: an NVMe disk

- `nvme.rs` is a bootstrap driver for the disk a modern PC has (PCI class
  01/08/02): one admin queue and one I/O queue, one command at a time,
  completions found by polling, every transfer through one page (at most
  eight sectors, so no PRP lists), namespace 1 with 512-byte sectors. It
  stands behind the same calls as the virtio disk (`virtio_blk::read`,
  `write`, `sectors`, `writable`), so the file system, Neo DOS and the
  self-tests use it without change; on a PC it is used when there is no
  virtio disk.
- It never writes to a disk that is not made for Neo: a PC's NVMe disk
  usually holds someone's own system, so it is read only unless sector 0
  has a ustar header (the boot log says "read only (not a Neo disk)", Neo
  DOS shows "disk, read only", and `WRITE` is refused).
- The boot test runs the whole disk self-test behind QEMU's `-device nvme`
  (written, rewritten and deleted files, the host's `tar` reads the image)
  and checks that an all-zero disk is read but not touched.
- Not done: more than one command at a time, interrupts, 4096-byte sectors,
  several namespaces, and a way to use a disk that is not a Neo disk
  (an installer). Tested only in QEMU, not on a real NVMe drive.

## Step 74: the clock

- `clock.rs` reads the machine's wall clock: the CMOS chip on a PC (BCD or
  binary, 12 or 24 hours, read twice until two reads agree), the PL031 on
  AArch64. Call 45 gives any program the seconds since 1970 (UTC), the boot
  log has a `Clock:` line, and Neo DOS has `DATE` (or `TIME`).
- Files written to the disk now carry the time in their ustar header, so
  the host's `tar -tv` shows when Neo wrote them (it was 1970 before).
- The boot tests compare `DATE`, the `Clock:` line and a written file's
  date with the host's (QEMU's clock is the host's) on both architectures.
- The clock is only as right as the machine's: a PC keeps local time in
  its CMOS chip more often than UTC (Windows does), so on such a PC the
  hours may be off by the time zone. There is no time zone setting yet.

## Step 75: DIR shows dates

- New call 46, `file_time(dir, name)`: when a file on the disk was written
  (seconds since 1970; 0 on the boot volume, which keeps no dates).
- The disk file system reads the time from each ustar header, so `DIR dh0:`
  prints `name  size bytes  YYYY-MM-DD HH:MM` for files Neo wrote (files
  put on the disk by other tools show the time they carry, or none).
- The boot tests check the date of a written file in the listing after a
  reboot, on both architectures.

## Step 76: HEAD and TAIL

- Neo DOS `HEAD <file> [n]` and `TAIL <file> [n]` show the first or last
  n lines (10 by default) of a text file, from either volume (files up to
  32 KiB; non-printable bytes show as dots).
- The boot tests build a four-line file with `ECHO >` and `ECHO >>`,
  then check that HEAD 1 and TAIL 2 show exactly the right lines.

## Step 77: WC

- Neo DOS `WC <file>` prints the lines, words and bytes of a file (the
  first 32 KiB of bigger ones, and it says so).
- The boot tests check a two-line, three-word, 12-byte file on both
  architectures.

## Step 78: FIND

- Neo DOS `FIND <part> [vol:]` lists the files whose names have a part
  in them (any letter case) and says how many of the volume's files
  matched. (`SEARCH` looks inside files; `FIND` looks at names.)
- The boot tests find one of two files on the disk, on both architectures.

## Step 79: CMP

- Neo DOS `CMP <a> <b>` says whether two files are the same, or at which
  byte and line they first differ, or that their sizes differ (the first
  16 KiB of each are compared).
- The boot tests check all three answers on both architectures.

## Step 80: SORT

- Neo DOS `SORT <file>` prints the lines of a text file in order (byte
  order; the first 512 lines of the first 32 KiB, and it says so).
- The boot tests sort three lines on both architectures.

## Step 81: HEXDUMP

- Neo DOS `HEXDUMP <file> [n]` (also `HEX`) shows the first n bytes of any
  file (64 by default, at most 512), sixteen to a row: offset, numbers,
  letters. It works on programs and other files that are not text.
- The boot tests dump a three-byte file on both architectures.

## Step 82: CALC

- Neo DOS `CALC <sum>` works out whole-number sums with `+ - * /`,
  brackets and a minus sign, with the usual precedence (`CALC (2+3)*4`
  prints 20). A mistake or a division by zero prints the usage line.
- The boot tests check precedence, brackets and the error on both
  architectures.

## Step 83: UNIQ

- Neo DOS `UNIQ <file>` prints a text file's lines, leaving out a line
  that repeats the one before it (so `aa aa bb aa` shows `aa bb aa`).
- The boot tests check that on both architectures.

## Step 84: NUMBER

- Neo DOS `NUMBER <file>` (also `NL`) prints a text file's lines with
  their numbers.
- The boot tests check the numbers on both architectures.

## Step 85: REPEAT

- Neo DOS `REPEAT <n> <command>` runs a command n times (1 to 20), for
  example `REPEAT 3 ECHO hello`. It works only when typed, as scripts do
  not nest (a command inside it runs as it does in a script).
- The boot tests run a command three times and check that 0 is refused.

## Step 86: TAC

- Neo DOS `TAC <file>` prints a text file's lines backwards (the first
  512 lines of the first 32 KiB).
- The boot tests check the order on both architectures.

## Step 87: ALIAS

- Neo DOS `ALIAS <name> <text>` makes a short name for a command, for
  example `ALIAS ll DIR DH0:`; words typed after the short name are added
  to the end. `ALIAS` alone lists them. Eight aliases at most; they last
  until Neo DOS ends (no file for them yet).
- The boot tests make one and use it with and without extra words.

## Step 88: WAIT

- Neo DOS `WAIT <seconds>` pauses for 1 to 60 seconds by the clock (step
  74), so a startup script or `REPEAT` can pace itself.
- The boot tests wait two seconds and check that 0 is refused.

## Step 89: Neo DOS 0.4

- Neo DOS is now version 0.4: it has the writable disk, scripts, the
  clock and a set of small text tools (steps 62 to 88). The banner and
  `VERSION` say so, and the boot tests check the banner on both
  architectures.
- `docs/FEATURES.md` and its Serbian twin list all the commands.

## Step 90: the status pages

- `STATUS.md` and `STATUS.sr.md` describe Neo DOS 0.4 with all its
  commands, so the pages match what the boot tests check.
- This is the end of the first coding plan (steps 1 to 90). What it
  gives: Fortress on x86_64 and AArch64, a desk with Dijana, Neo DOS
  with a writable disk, and a USB image that boots on PCs. What still
  has to be proved is real hardware: all of it has run only in QEMU.
  The next list below starts with first boots on real PCs.

## Step 91: DIR with a pattern

- `DIR [vol:] [pattern]` lists only the files that fit the pattern: `*`
  stands for any letters, `?` for one, capital and small letters are the
  same (`DIR dh0: notes/*.txt`). The last line counts the files shown.
- The boot tests list two files with two patterns on both architectures.

## Step 92: TOUCH

- `TOUCH <file>` makes an empty file, or writes an old one again so its
  date becomes now (up to 32 KiB; bigger files are left alone).
- The boot tests make an empty file and touch a file with text in it.

## Step 93: REPLACE

- `REPLACE <file> <old> <new>` changes every `old` in a text file to
  `new` and writes the file again (up to 32 KiB; it says how many times).
- The boot tests change a word twice and check the "nothing to replace"
  answer.

## Step 94: SET and $names

- `SET <name> <text>` keeps a text under a name (eight at most, until
  Neo DOS ends); in any command line `$name` is replaced by that text,
  and an unset name by nothing (`SET KOME svete`, `ECHO Zdravo $kome`).
  `SET <name>` alone removes it and `SET` alone lists them.
- The boot tests set one, use it and an unset one, and list them.

## Step 95: IF

- `IF [NOT] EXISTS <file> <command>` runs the command when the file is
  there (or is not, with NOT); `IF [NOT] <a> = <b> <command>` compares two
  words, which with `$names` (step 94) lets a script decide things.
  Anything else prints the two forms.
- The boot tests try both forms, NOT, a false test and a wrong line.

## Step 96: FOR

- `FOR <name> IN <word> ... DO <command>` runs the command once for each
  word (20 at most), with `$name` (step 94) set to the word, for example
  `FOR f IN a.txt b.txt DO TYPE $f`. A line with no DO or no command
  prints the form.
- The boot tests loop over three words and check a wrong line.

## Step 97: EDIT

- `EDIT <file>`: a line editor inside Neo DOS, on any writable volume,
  for text files up to 32 KiB. At its `edit>` prompt: `L` lists the lines
  with numbers, `A text` adds a line at the end, `I n text` inserts before
  line n, `R n text` replaces line n, `D n` deletes it, `W` saves, `Q`
  leaves (`Q !` leaves without saving; plain `Q` refuses while there are
  unsaved changes). A file that does not exist is made on the first `W`.
  It is typed only: a script cannot start it, as it needs the keyboard.
- The boot tests build a file with A, I, R and D, try to leave with
  unsaved changes, save, leave and read the file back.

## Step 98: COPY with a pattern

- `COPY <pattern> <place>` copies every file that fits a pattern with `*`
  or `?` to a volume or a folder (the place ends with `:` or `/`), for
  example `COPY dh0:notes/*.txt dh0:backup/`, and says how many it copied.
  A place that does not end that way is refused, so a pattern never
  overwrites one file with many.
- The boot tests copy two of three files and check the refusal.

## Step 99: DELETE with a pattern

- `DELETE <pattern>` with `*` or `?` deletes every file that fits (up to
  200 at a time) and says how many; on the boot volume it is refused as
  before.
- The boot tests delete two of three files, check what is left and try the
  read-only volume.

## Step 100: Neo DOS 0.5

- Neo DOS is version 0.5: wildcards in `DIR`, `COPY` and `DELETE`, `TOUCH`,
  `REPLACE`, variables, `IF`, `FOR` and the `EDIT` line editor were added
  since 0.4 (steps 91 to 99). The banner, `VERSION` and the About bubble
  of Dijana say 0.5, and the boot tests check the banner.
- `FEATURES` and `STATUS` (both languages) list the new commands.
- Like the first 90 steps, all of this ran only in QEMU. The next list
  still starts with first boots on real PCs.

## Fix: HELP and usage lines

- While adding commands in steps 87 to 99 several `HELP` lines were put
  into the wrong functions, so for example `TOUCH` with no name also
  printed the `REPLACE`, `DELETE` and `COPY` lines. The stray lines are
  gone and `HELP` now lists every command in four groups.

## Step 101: MORE

- `MORE <file>` shows a text file 20 lines at a time with a
  `-- more (20 of 25 lines; Q stops) --` line; any key shows the next page and
  Q (or Esc) stops. It is typed only, like `EDIT`, as it reads the keys.
- The boot tests make a file of 25 lines, read the first page, press a
  key and read the rest.

## Step 102: TREE

- `TREE [vol:] [pattern]` shows the files grouped by the folder in their
  names (up to 24 folders): the folder, then each file in it with its
  size, and a line counting files and folders. The disk file system has no
  folders of its own, only names like `notes/hello.txt`, so this is the
  view of them as folders. The pattern works as in `DIR`.
- The boot tests group three files in two folders.

## Step 103: MOVE (and a COPY fix)

- `MOVE <pattern> <place>` (also `MV`) copies every matching file to a
  volume or a folder and then takes it from where it was; `MOVE <from>
  <to>` with no pattern is `RENAME`. Both patterned forms now skip a file
  whose copy is already there and say so.
- Fix: `COPY dh0:*.txt dh0:bk/` would have copied its own copies again
  (`bk/a.txt` fits `*.txt` too) until the disk was full. COPY and MOVE
  now look only at the files that were there when they started.
- A patterned COPY or MOVE keeps only the file's own name (the part after
  the last `/`) in the place it goes to.
- The boot tests move files, move into an existing name and copy into a
  folder that its own pattern matches.

## Step 104: PROMPT

- `PROMPT <text>` changes the prompt (up to 40 plain letters): `%v` is the
  volume (`BOOT:`) and `%t` the time of day, so `PROMPT %t %v` shows
  `14:05 BOOT:`. `PROMPT` alone brings the plain `BOOT:>` back. It lasts
  until Neo DOS ends.
- The boot tests set a prompt, use it and reset it.

## Step 105: !n and !!

- `!3` runs line 3 of `HISTORY` again and `!!` the line before the one
  being typed; the line is shown first. A recall of a recall is refused,
  and a number that is not in the history prints the usage.
- The boot tests recall by number and by `!!`, and try a wrong number.

## Step 106: SAVECFG

- `SAVECFG` writes the aliases (step 87), `SET` names (step 94) and the
  prompt (step 104) as commands to `dh0:s/user-startup`. At the next start
  Neo DOS runs that file after `s/startup-sequence` and says
  `Running DH0:s/user-startup`. Delete the file to forget them.
- The boot tests save, read the file with `tar`, boot again and check that
  the alias, the variable and the prompt are back (then delete the file so
  other tests are not changed).
## Step 107: DU

- `DU [vol:]` counts the files and bytes of a volume and names the biggest
  file.

## Step 108: NEWEST

- `NEWEST [vol:]` names the file written last, with its date (from the
  header time of step 71).

## Step 109: CRC

- `CRC <file>` prints the CRC-32 of a file (the first 32 KiB), to compare
  copies. The boot tests check the known value for `123456789`
  (`cbf43926`).

## Step 110: Neo DOS 0.6

- Neo DOS is version 0.6: `MORE`, `TREE`, `MOVE`, `PROMPT`, `!n`, `SAVECFG`
  (steps 101 to 106), `DU`, `NEWEST` and `CRC` (107 to 109) were added since
  0.5. The banner, `VERSION`, Dijana's About bubble and the boot tests say
  0.6, and `FEATURES` and `STATUS` (both languages) list the commands.

## Step 111: every USB controller

- Third real-PC report: the PCI scan (every bus number, PR before) found
  the second xHCI controller (22:00.3) with the Razer keyboard on it, but the
  mouse was on yet another controller, and only one was driven.
  Fortress now starts every xHCI controller and drives them together
  (`xhci::CONTROLLERS`; readers, hubs and owned devices carry their
  controller number; the USB thread polls all of them, and uses interrupts
  only if every controller has MSI).

## Steps 113 to 117: Secure Boot

- 113: why the stick does not start with Secure Boot on (GRUB's shim check
  cannot verify an ELF kernel) and the way through.
- 114: `loader/`, our own UEFI loader (Rust, `x86_64-unknown-uefi`): reads
  `boot/fortress` and `boot/bootfs.tar`, builds the Multiboot2 information
  (command line, module, memory map merged to few entries, GOP framebuffer
  in Full HD, ACPI), leaves UEFI and enters Fortress in 32-bit mode through
  a trampoline. Fortress's table of memory-map entries grew from 128 to 512.
- 115: the loader's menu (1 desk, 2 text only, 3 self-test, 3 seconds) and
  `boot/default.txt` for tests.
- 116: `scripts/make-secureboot-image.sh`: an MBR disk image with an ESP: the
  Microsoft-signed shim, the loader as `grubx64.efi` signed with our own
  key (and an SBAT record, which the shim demands), the public key on the
  stick for the MOK enrolment. (The shim's fallback `fbx64.efi` must not be
  there: it resets the PC.)
- 117: `scripts/test-secureboot-x86_64.sh` (CI job `secure-boot`): OVMF with
  Secure Boot on and Microsoft's keys, our key as a MOK: the self-test passes;
  without the key Fortress does not start. See [SECURE-BOOT.md](SECURE-BOOT.md).

## Fix: the boot log on the screen (black screen on a real PC)

First real-PC report (ISO of step 90, Threadripper PRO 3945WX with an Intel
Arc B580): the GRUB menu shows, then the screen stays black, for the first
entry and the self-test alike. With no serial line the project could not see
where the boot stopped, so:

- `fortress/src/fbcon.rs` draws everything the kernel prints (white 8 x 16
  letters on black) on the boot loader's framebuffer from the moment the
  page tables are up, until the display service takes the screen. The
  framebuffer is mapped with `map_device`, so one that a card has put high
  in the address space (a 64-bit BAR) works too. A panic or a CPU exception
  clears the screen and shows the end of the log again. When the screen is
  full it is cleared and filled again, so the newest lines are the last on
  screen.
- A new GRUB entry, "text only (no desk, shows the boot log)", boots with
  `neo.text`: the log stays on the screen and Fortress halts. If the desk
  is what fails, this entry shows how far the boot gets.
- What a tester should send: a photo of the screen after choosing the "text
  only" entry (the last lines say where it stopped), see
  [REAL-PC-TEST.md](REAL-PC-TEST.md).
- Secure Boot: the ISO's GRUB and Fortress are not signed, so a PC with
  Secure Boot on will refuse them (turn Secure Boot off in the firmware
  meanwhile). Booting under Secure Boot needs a signed shim and GRUB from a
  distribution and Fortress signed with a key the PC trusts; that is a step
  of its own, planned in the next steps below.
## Fix: second real-PC report (after the AMD sysret fix)

- Desk started on the Threadripper PC, but the self-test died with a page
  fault at 0x10400000000: the kernel read the framebuffer (a high BAR) through
  the identity map. `display::view` now maps it in the device window; the
  self-tests read pixels through it.
- Mouse and keyboard did nothing: the PC has several xHCI controllers and
  only the first (one device, 1d6c:a586, no boot keyboard or mouse) was
  started. `xhci::init` now tries each controller and keeps the first with a
  keyboard or mouse (else the first that works); unknown USB devices log
  their interfaces (class.subclass.protocol) so the next report says what
  they are. Hot-plug is still watched on the chosen controller only.
- Window buttons look like AmigaOS and the classic Mac: a square with an X
  (close) at the top right, and left of it a square with a bar at its bottom
  (minimize). The title starts at the left. The boot test clicks the new
  places.

## Feature videos for steps 65 to 92 (2026-11-28)

- Three short videos, Serbian and English, from real QEMU screenshots:
  Neo DOS 0.4, the desk (Neo menu, windows, Full HD) and real PCs (Arc
  B580 and WRX80 names, NVMe, the clock, calls 43 to 46). See
  [VIDEOS.md](VIDEOS.md).
- Fixed while making them: `DIR`, `SEARCH` and the listing after `ALIAS`
  said "1 files" and "1 lines"; they now say "1 file" and "1 line". The
  boot tests expect the new wording on both architectures.

## Next steps (planned, in order)

The order of all planned steps, 138 to 443, with estimates, is in [ROADMAP-1.0.md](ROADMAP-1.0.md) (30 November 2026): after steps 139 to 147 come 148 (look chooser at start, kept in `ENVARC:look`) and 149 (ICE Look early edition with its RESET item), then 438 (Facelifting on the fly) and 442 (`AVAIL` with VRAM, RAM and DISK).

1. Secure Boot: a signed shim and GRUB, Fortress signed with a key the
   tester enrols (MOK), so the stick boots with Secure Boot on.
2. First boots on real PCs from the USB stick (guide:
   [REAL-PC-TEST.md](REAL-PC-TEST.md)), and the fixes their reports
   show.
2. USB 3 hubs (QEMU has none, so they need a real hub to test on).
3. Threads on every processor (a current thread per processor, after
   step 126). Dijana: more of chapter 8c as the desk grows (sniffing
   while Find searches, the Bin on the desk); the desk itself (a picture
   per window, screens, screen drag and the slide into the Bar are done
   in steps 127 to 130): in the Pro mode widgets on a screen behind the
   programs and three fingers down on touch ([AMIGA.md](AMIGA.md) A10),
   then more tiles.
4. On Genode: wake waiters with a signal instead of polling, shared
   memory and handles in messages, then Neo DOS there.
5. Several monitors and video walls (planned 28 November 2026, after
   the compositor and the first display driver that lists monitors):
   one desk across monitors, windows that remember their monitor,
   Move to › Monitor N, monitor profiles, a video wall, one window on a
   projector ([MULTI-MONITOR.md](MULTI-MONITOR.md)). The separate list
   of what only NBPOS does: [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md).
6. Accessibility, coding steps 150 to 159 (planned 28 November 2026,
   with the desktop and Neo Kit): 150-151 high-contrast themes and
   colour-blind-safe palettes, also for Neo DOS and boot screens;
   152-153 keyboard-only use (focus ring, every menu and the Bar by
   keys, sticky and slow keys, mouse keys); 154-156 AT-SPI2 in Neo Kit
   so Orca reads Neo and Linux box programs, spoken Neo DOS output;
   157-158 scaling from 100 to 300 percent, fonts separately, vector
   icons; 159 reduced motion everywhere, visual sound alerts, captions,
   OpenDyslexic. Each step with a boot test or screenshot test like
   the desk steps. See [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md).
7. Plan 9 ideas, steps 160 to 167: 160-162 `p9fs` (9P2000 and
   9P2000.L) with the Linux box, 163-164 per-process namespace view in
   Lock and union mounts for themes, 165-166 Neo Plumber, 167 the
   homage (`PLAN9` in Neo DOS, the screen saver). See
   [PLAN9.md](PLAN9.md).
8. Together and everyday apps, steps 168 to 189: Flatpak packaging of
   Channel (FreeTube), Meeting (Jitsi), Broadcast (OBS), Decks (Mixxx),
   VideoCraft (HandBrake) and Foliate with Lock rules and Kids' room
   limits; then DreamCatcher (board, notes, graph mode, tasks), Quill
   Together, SchoolDesk, Weather, Collection, Reader PDF tools, the
   Gramophone library and visualisations and the Spectrum box (School Bell
   is step 960 in 1.3 since 23 December 2026). See [TOGETHER.md](TOGETHER.md),
   [DREAMCATCHER.md](DREAMCATCHER.md),
   [EVERYDAY-APPS.md](EVERYDAY-APPS.md), [GAMES.md](GAMES.md).
9. Smart Drop, steps 190 to 193: 190 typed drag in Neo Kit with the
   target's preview, 191 the Shelf, 192 the same modifier keys and Bar
   icons as drop targets, 193 conversion on the fly through Datatypes.
   See [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md).
10. Write, send, talk (planned 28 November 2026), steps 194 to 205:
   194-197 Quill in three modes (plain text, Markdown WYSIWYG, HTML
   WYSIWYG with a source view) and export to HTML, PDF and EPUB;
   198-200 Letter, the mail program (IMAP/SMTP, local drafts, HTML
   writing, templates, attachment previews, Send as mail from Quill,
   rules and a Lux port); 201-202 Talk (mDNS, encrypted local chat,
   inline pictures, P2P files over the LocalSend protocol); 203 live
   files between Neo users; 204 optional XMPP and Matrix bridge; 205
   SchoolDesk class view, screen broadcast and local files. Inspired by
   Dreamweaver, MetalWeb, RocketCake, YAM, Iris, WookieChat, LocalSend
   and Veyon. See [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md).
11. Tasks and temperature (planned 28 November 2026), steps 206 to
   209: 206 the word *task* in the Fortress and Neo DOS (`TASKS`,
   `STATUS`, `BREAK n`); 207 Caretaker, the system monitor; 208 a
   sensor service (Linux `hwmon` and thermal zones first, ACPI in the
   Fortress later); 209 the temperature indicator next to the clock on
   the Bar, click to Caretaker. Inspired by AmigaOS Exec, the BeOS
   Deskbar and the RISC OS iconbar. See [TASKS.md](TASKS.md).
12. Map (planned 28 November 2026), steps 210 to 214: 210 the Organic
   Maps engine in the Linux box with offline maps; 211 routes, search,
   GPX and KML; 212 the address datatype in Neo Kit; 213 Send location
   in Talk, Calendar, DreamCatcher, Insert map; 214 school mode with
   assembly and meeting points. See [MAP.md](MAP.md).
13. From MorphOS (planned 28 November 2026), steps 215 to 221: 215
   mount an ISO or disk image by right-click (`MOUNT`, `EJECT`); 216
   breadcrumb bar in Cabinet Pro; 217 gadget menus; 218 Clips, the
   clipboard history on the Bar; 219 emulation in a window; 220 the
   Arcade Amiga wizard; 221 a disk as a file in `DEVS:Disks/`. See
   [MORPHOS.md](MORPHOS.md).
14. One look, one kit (planned 28 November 2026), steps 222 to 228:
   Neo Kit ListViewer and Tabs, ToolBar, ProgressBar and charts, one
   theme file, Neo icons, thumbnails as icons, one notification
   server, iconify to the desk and `SSH:` as a disk. Inspired by MUI,
   MagicWB and Enhancer. See [LOOK-AND-KIT.md](LOOK-AND-KIT.md).
15. Installer and drivers (planned 28 November 2026), steps 229 to
   232: hardware check, partition engine, the Installer with its plan
   and undo record, driver and firmware offers from Treasury and
   fwupd. See [INSTALLER.md](INSTALLER.md).
16. Advanced features (planned 28 November 2026), steps 233 to
   244: AxRT (2.0), boot menu, Neo Startup Editor, Stack & Tile,
   font rendering, a screen of its own, the scripting bridge and
   *Watch me*, network printing, union folders in Cabinet Pro, the
   Neo network disk, Neo Starter Pack. See [ADVANCED.md](ADVANCED.md).
17. Neo DOS commands from AmigaDOS and MorphOS (planned 28 November
   2026), steps 245 to 250: `#?` patterns and templates, full
   `ASSIGN`, `ASK` and `IF WARN`, `CHARSETCONVERT` and
   `CHANGETASKPRI`, `MOUNT SSH:`/`SMB:`/`P9:` and `MIRROR`,
   `AUTOMATE`, `NTP`, `PING`, `ROUTE`, `TRACE`. See [NEO-DOS.md](NEO-DOS.md).
18. More in each program, not more programs (planned 28 November
   2026), steps 251 to 257: two web engines in the Browser, FinalBurn
   Neo in Arcade, NeoPhoto pixel art mode and RAW import, Gramophone
   Production, Caretaker Cleaning tab, DreamCatcher tables, Lock a
   folder. See [MORE-IN-EACH.md](MORE-IN-EACH.md).
19. Neo BASIC from SuperBASIC, Toolkit II, NextBASIC and BASIC 65,
   the ICE Look and SymbOS Look themes (planned 29 November 2026),
   steps 258 to 269: procedures and named loops, `WHEN ERRor`, files and channels,
   formatting, programs as tasks, matrices, sprites and sound through
   NeoPhoto and Gramophone, the editor, the freeze key in Neo BASIC
   and Arcade, the ICE Look and SymbOS Look themes, demo and video,
   tiles as tasks with messages after SymbOS. See
   [NEO-BASIC.md](NEO-BASIC.md) and [THEMES.md](THEMES.md).
20. Ideas from OS-9 (planned 29 November 2026), steps 270 to 273:
   modules checked by header and signature before use (also for the
   driver check), shared modules with link counts and `MDIR`, named
   data modules between tiles, task groups and priority aging. See
   [ADVANCED.md](ADVANCED.md).
21. Handlers, settings, updates, speed and fun (planned 29 November
   2026), steps 274 to 285: 274 `NIL:` and `PIPE:` handlers; 275
   `TCP:` and `UDP:` with Lock; 276 the speech service, `SPEAK`,
   `SPEAK:` and *Read aloud*; 277 per-program `ENV:` and `ENVARC:`;
   278 ten versions, History, Keeper and Syncthing for `ENVARC:`;
   279 the Renewal window with one button and the upstream feed
   (after MorphOS Grunch); 280 differential updates; 281 AutoTune
   builds per processor level and runtime detection; 282 AutoTune
   PGO and GPU compute; 283 screen savers from the Hidden Treasure
   (`BLANKER`); 284 the news widget with categories, offline queue
   and keyword filter (after AmRSS); 285 ICE Look rules in the dark
   and high-contrast themes. See [NEO-DOS.md](NEO-DOS.md),
   [ADVANCED.md](ADVANCED.md), [INSTALLER.md](INSTALLER.md),
   [EASTER-EGGS.md](EASTER-EGGS.md), [LOOK-AND-KIT.md](LOOK-AND-KIT.md).
   The Potjera combat racer is in the games plan ([GAMES.md](GAMES.md)).
22. Video, the trade of our day (planned 29 November 2026), steps 286
   to 291, inside NeoFilm and VideoCraft, no new programs: 286 the
   FFmpeg and MLT codec set and the video datatype; 287 hardware engine
   detection (VA-API, oneVPL for Intel Arc AV1, NVENC, V4L2) with
   processor fallback; 288 automatic proxies and the *Proxy / Original*
   switch; 289 the three jobs as export presets (FFV1 master, ProRes or
   DNxHR proxy, AV1 delivery); 290 *Convert to…* by right-click, Smart
   Drop *Small for mail* and `CONVERT` in Neo DOS; 291 help, demo and
   video. Inspired by: Cinelerra (Linux, 2002), DaVinci Resolve proxies
   (Blackmagic Design, 2010s), MovieShop / VLab Motion (Macro System, Amiga, 1995). See
   [CREATIVE-APPS.md](CREATIVE-APPS.md). The leitmotiv *Ease of look,
   ease of feel, ease of work, and real fun* is official from this day
   (README, STATUS, FEATURES section 6, splash screen plan).
23. Arcade Hall, the game launcher (planned 29 November 2026), steps
   292 to 297, a view inside Arcade, no new programs: 292 the Hall with
   cover tiles, shelves (genre, platform, players, decade), Favourites
   and Played lately; 293 the game scanner, offline, from MAME's list,
   the libretro database and the user's folders; 294 the clip on focus
   (with *Reduced motion*) and attract mode as a screen saver
   (`BLANKER ARCADE`); 295 gamepad, quick search, couch mode and
   `ARCADE` in Neo DOS; 296 emulators from upstream through Renewal
   (Neo patches, tests, signing, ROM set check, rollback); 297 help,
   demo and video. Inspired by: Neo Geo MVS and AES (SNK, 1990), 3DO
   (The 3DO Company, 1993), Amiga CD32 (Commodore, 1993),
   EmulationStation (2012), Attract-Mode (2013), Grunch (MorphOS,
   around 2012). About 8 person-months. See [GAMES.md](GAMES.md).
24. I/O for modern hardware (planned 29 November 2026), steps 298 to
   303: 298 NVMe with a queue per core and DMA through the IOMMU; 299
   shared I/O rings in the io_uring way on `neo-ring`; 300 huge pages and
   NUMA; 301 NVMe namespaces, zstd in the file system, readahead by kind
   of file; 302 shared thumbnail cache and, with the native Xe driver,
   NVMe to Arc B580 memory through Resizable BAR; 303 `IOSTAT`, Caretaker
   page, tests. Inspired by: Plan 9 (Bell Labs, 1992), BeOS (Be Inc.,
   1995), io_uring (Linux, 2019). See [ADVANCED.md](ADVANCED.md), X19.
25. Six more looks (planned 29 November 2026), steps 304 to 309, one
   theme file each, no new programs: 304 Ambient Look and AmigaOS 4 Look
   (gradients, rounded corners, translucency and shadows, panel and dock,
   24-bit icons, Reaction-style gadgets); 305 Workbench Look with an AROS
   variant (4 and 8 colours, bevels, Neo Topaz font, pattern backdrops);
   306 Gold Cabinet (black and gold, gamepad focus navigation shared with
   step 295, pixel icons); 307 GEOS Look (1-bit and 4 colours, patterns,
   pages of files, the light drawing path, Pi 5 2 GB memory test); 308
   Spectrum Look (attribute-cell renderer, 15 colours, border, BRIGHT and
   FLASH, the 128 menu, Neo Spectrum font, Next mode, `CLASH` egg); 309
   theme picker with live previews, help, demo and video. Inspired by:
   Ambient (MorphOS, early 2000s), AmigaOS Workbench 3.1 (Commodore,
   1994), AROS (1995), AmigaOS 4.1 (Hyperion, 2008), Neo Geo MVS and AES
   (SNK, 1990), GEOS (Berkeley Softworks, 1986), ZX Spectrum 128
   (Sinclair Research, 1985/1986), ZX Spectrum Next (2017 to 2020). About
   5 person-months. See [THEMES.md](THEMES.md).
26. Disc mode, the Neo CD player (planned 29 November 2026), steps 310
   to 315, a mode of Gramophone, no new programs: 310 optical drive
   (ATAPI over SATA and USB), auto-mount, the disc icon, `CD0:` and
   Eject; 311 Disc ID, CD-Text, MusicBrainz, Cover Art Archive and
   GnuDB lookup kept offline; 312 the spinning disc, track list, skins
   *Platinum*, *CDTV*, *CD32*, *3DO*, controller and remote keys; 313
   Concert mode with projectM and the light show, optional lyrics; 314
   gapless, ReplayGain, every file format, disc images, CD+G; 315 rip
   to library (paranoia, AccurateRip), internet radio, podcasts.
   Inspired by: 3DO CD Player (1993), Amiga CDTV Player (1991), Amiga
   CD32 (1993), Virtual Light Machine (Atari Jaguar CD, 1995). See
   [MUSIC.md](MUSIC.md), M7.
27. Nine more looks: Windows, Linux and Atari TOS (planned 29 November
   2026), steps 316 to 324, one theme file each, no new programs: 316
   Grey Office (Windows NT 4.0 and 2000: grey bevels, blue title bars,
   one-column menu, access letters); 317 Glass (Vista and 7 visual
   elements: optional blur, rounded corners, live previews on the Bar);
   318 Retro Window (3.1, 95, ME; lower priority); 319 Clear Grey (MATE:
   Clearlooks controls, two panels, three menus); 320 Soft Dock (Zorin
   OS and Ubuntu: dock, layout chooser); 321 Frost (Deepin: blurred
   panels, full-screen launcher, two dock modes); 322 GEM Look (Atari
   TOS and GEM); 323 MiNT Look (FreeMiNT, N.AES, AES 4.1 iconify); 324
   Press Desk (Calamus DTP) with the theme picker, help, demo and video.
   Inspired by: Windows NT 4.0 (Microsoft, 1996), Windows 2000 (2000),
   Windows Vista (2007), Windows 7 (2009), Windows 3.1 (1992), Windows
   95 (1995), GNOME 2 (2002), MATE (2011), Zorin OS (2009), Ubuntu Dock
   (Canonical, 2017), Deepin DDE (2015), Atari TOS with GEM (Atari Corp.
   and Digital Research, 1985), FreeMiNT and N.AES (1998 on), Calamus
   (Atari ST, 1987). About 6 person-months. See [THEMES.md](THEMES.md).
28. Time Traveller (named DeLorean until 29 November 2026), help, the pointer and two languages (planned 29 November
   2026), steps 361 to 374, no new programs (Keeper grows into Time Traveller,
   the Help program grows): 361 the `.timetrip` file (tar and zstd,
   manifest with the Desk picture, BLAKE3, PAR2, FAT32 parts, optional
   password); 362 making a backup (only what changed, verify, USB,
   optical, `SMB:`/`SSH:`/`NAS:`, schedule, `TIMETRAVEL` in Neo DOS); 363
   restore with the date, a preview of the past, two confirmations, a
   return ticket, single files, settings upgraded by their `ENV:`
   versions, the Installer question; 364 Time Traveller Rescue (partition
   image and GPT, only for emergencies); 365 the drawn car, its
   animation, slogans, help, demo and video; 366 help and search for the
   whole OS; 367 the interactive first-start tutorial; 368 *If you are
   coming from…* pages (Windows, macOS, Linux, AmigaOS/MorphOS/AROS,
   QL/Spectrum/Commodore, consoles, rare computers); 369 promo videos
   inside help, help packs through Renewal, review at every release;
   370 the pointer (white with a black edge, inverse for accessibility,
   1x/2x/3x from vectors); 371 pointers per theme, shake to find, the
   pointer editor; 372 quick language switch by the clock, EN or SR
   Latin at first start, Cyrillic as a choice; 373 bilingual Neo DOS;
   374 Serbian Cyrillic keyboard layout and font check (not a blocker
   for 1.0; the live switch of every open window is the 1.5 target).
   Inspired by: Amiga Backup Version 3, AMI-Back, Diavolo Backup and
   BackUp by Onyxsoft (Amiga, 1990s to 2020s), Time Machine (macOS
   10.5, 2007), AmigaGuide (1992), Apple Guide (System 7.5, 1994), the
   Amiga pointer editor (Workbench 1.0, 1985). About 29 person-months.
   See [BACKUP.md](BACKUP.md), [HELP.md](HELP.md),
   [THEMES.md](THEMES.md), [FEATURES.md](FEATURES.md).
29. Console looks, Arcade Hall skins and consoles in the whole system
   (planned 29 November 2026), steps 376 to 381, no new programs: 376
   Lilac Pad (after the Super Nintendo: lilac palette, round four-colour
   buttons, L and R tabs, optional Mode 7 style floor); 377 Turbo Black
   (Sega Master System and Mega Drive / Genesis: one theme, 8-bit and
   16-bit modes, three and six button pads); 378 Night Cat (Atari
   Jaguar: heavy bevels, keypad overlay, light show in Concert mode);
   379 Arcade Hall skins apart from the system theme (Platinum, Gold
   Cabinet, Silver Remote for CDTV, Blue Disc for CD32, Lilac Pad, Turbo
   Black, Night Cat; *Follow the shelf*); 380 consoles in the whole
   system (known by content, *Play in Arcade* from Cabinet, free engine
   per console, BIOS check, pad layouts); 381 theme picker, brand check,
   help, demo tabs and video at a milestone. Rule *Respecting console
   brands* in [LOOK-AND-KIT.md](LOOK-AND-KIT.md); no PlayStation look.
   Inspired by: Super Famicom (Nintendo, 1990), Sega Master System
   (1985/1986), Mega Drive (Sega, 1988), Atari Jaguar (Atari Corp.,
   1993), Neo Geo MVS (SNK, 1990), Amiga CDTV (Commodore, 1991), Amiga
   CD32 (Commodore, 1993), EmulationStation (2012), datatypes (AmigaOS
   3.0, 1992). About 6 person-months. See [THEMES.md](THEMES.md) and
   [GAMES.md](GAMES.md).
30. Ideas from modern rivals (planned 29 November 2026), steps 355 to
   360, new modes, no new programs: 355 Window to my Neo (your desk in
   a browser, pairing code, home network first) and the Neo in a tab
   live demo desk; 356 Home Server mode and Buddy Backup; 357 Guests,
   free systems in a Neo window with `GUEST:` over 9P; 358 Guardian
   (crashed drivers restarted), swap without restart in Renewal, Neo
   Recipe; 359 Trust colours in every title bar and the permission
   card; 360 live captions, Switch Access, head pointer, help, demo
   and video plan. Inspired by: FlowOS (2020s), Friend OS (2014/2017),
   HexOS (Eshtek, 2024), AnyVM (2020s), MINIX 3 (2005), Redox OS
   (2015), Theseus OS (2020), NixOS (2003/2006), Qubes OS (2012),
   Fuchsia (2016 onward), Android Live Caption (2019), Project Gameface
   (2023). About 11.5 person-months. See [MODERN-OS.md](MODERN-OS.md).
31. Widget mode, the music widget, media keys and Sonic Weapon (planned
   29 November 2026), steps 325 to 332, no new programs: 325 widget mode
   in the desk and Neo Kit (minimise to a widget, small and large face,
   manifest and tool types); 326 widget faces for the first programs and
   generic faces for Linux box programs (MPRIS, tray); 327 Gramophone's
   music widget; 328 its looks per theme, skins *Pocket*, *Deck*,
   *Classic*, the one-line player by the clock; 329 multimedia keys (HID
   Consumer Page, Bluetooth AVRCP, routing to the last player, Neo DOS
   `PLAY`, `NEXT`, `VOLUME`); 330 software media keys widget, Win key
   shortcuts, offline voice commands; 331 Sonic Weapon core (HDA, AC'97,
   USB Audio, HDMI → ALSA → PipeWire, Neo audio API, best mode found by
   itself, Everyday and Studio profiles); 332 pro cards, Sound Blaster
   16 and old chips, Bluetooth audio, Settings › Sound, `AUDIO:`.
   Inspired by: BeOS Replicants (1998), Android widgets (2009), Amiga
   Workbench tool types (1985), Winamp (1997), AmigaAMP (1997), Marshall
   London phone (2016), Apple Pro Keyboard (2000), Amiga AHI (1996), ALSA
   (1998), PipeWire (2017). About 16 person-months. See
   [WIDGETS.md](WIDGETS.md) and [MUSIC.md](MUSIC.md), M8.
   **ISO milestone (30 November 2026):** steps 325 to 332 are the next
   test ISO, right after the QL fix ISO.
32. Retrofuture: Brass Works and Anarcho, sharing and the Library
   (planned 30 November 2026), steps 1040 to 1047, no new programs: 1040
   Brass Works (steampunk: brass plates, valve gadgets, pressure-gauge
   progress bar, gear pointer, brass DeLorean, steam effects); 1041
   Anarcho (red and black cyberpunk: stencil titles, glitch with
   *Reduced flashing*, zine backdrops); 1042 skins for system programs
   and one visualisation per theme in Gramophone; 1043 Pass it on
   (LocalSend, three-word codes after Magic Wormhole, Syncthing,
   metadata removal); 1044 the Library in Reader (OPDS catalogues of
   open libraries EN and SR, links only); 1045 Strongroom and the
   privacy panel; 1046 Beehive (Bluetooth, Wi-Fi Direct) and Station
   (local stream); 1047 Zine mode in Quill, slogans *Retrograde to the
   Future* and *Upgraded Nostalgia*, eggs, picker, help, demo and video
   at a milestone. Limits: no Anarchist Cookbook, no Tor or dark web
   feature, both looks optional. Inspired by: steampunk (K. W. Jeter,
   1987), cyberpunk (*Neuromancer*, 1984), LocalSend (2022), Magic
   Wormhole (2016), Syncthing (2013), Briar (2018), PirateBox (2011),
   OPDS (2010), Winamp skins (1997). About 12 person-months. See
   [RETROFUTURE.md](RETROFUTURE.md).
34. The theme kit for every theme (planned 2 December 2026), steps 1051
   to 1053, no new programs: 1051 the kit parts T1 to T12 in the theme
   file (skins, one visualisation, progress, pointers, sounds, effects,
   backdrops, screen saver, Dijana's costume, boot line, Neo DOS
   colours), fallbacks to Neo Silver, mix and match in the picker; 1052
   skins and a visualisation for all 27 themes; 1053 the slogan line on
   the splash and in `BOOTLOG`, at no boot cost (with the boot speed
   work). Also classic anarchist eggs in Neo DOS (`BAKUNIN`, `MAKHNO`,
   `KROPOTKIN`, `PROUDHON`, `MALATESTA`, `GOLDMAN`, `ANARCHY`), made
   with step 389. Inspired by: Winamp skins (1997), Mac OS 8 Appearance
   themes (1997), Workbench Prefs (1985), MilkDrop (2001), Jaguar VLM
   (1994). About 5.5 person-months. See [THEME-KIT.md](THEME-KIT.md).

33. Osternostalgie, the East European space-age look (planned 30 November
   2026, low priority), steps 412 to 418, no new programs: 412 the look
   (poster red, cream, cosmic navy, plastic-case windows, lamp gadgets,
   crayon space-poster backdrops); 413 Neo DOS KC mode; 414 the
   five-year plan progress bar and Sputnik; 415 Planetarium and Laser
   show screensavers and the lens; 416 the cassette-deck Gramophone
   skin; 417 Comrade Robi (*"Yes, comrade!"*), Dijana the cosmonaut,
   *Peak 1989* and the eggs; 418 picker, tone check, help, demo tab and
   video at a milestone. Retro look, not a political message; Yugoslavia
   (Galaksija, Yugo, self-management) is a separate later theme,
   Yugonostalgia, not part of this one. Inspired
   by: VEB Kombinat Robotron (GDR, 1969 to 1990), U880 (GDR, about
   1980), KC 85 and CAOS (GDR, 1984 to 1988), Sputnik 1 (USSR, 1957),
   Carl Zeiss Jena planetarium projectors (from 1923). About 3
   person-months. See [OSTERNOSTALGIE.md](OSTERNOSTALGIE.md).
34. The progress bar follows the theme (planned 2 December 2026), steps
   436 and 437, no new programs: 436 the themed Neo Kit ProgressBar
   (theme keys, a style per look, unknown time, reduced motion, screen
   reader, your own bar in `ENV:`); 437 progress on the Bar button and
   in Neo DOS, the *Hello* window's bar colour from the theme. Today the
   only bar is the fixed amber one in *Hello*. Inspired by: MUI (Amiga,
   1993), Mac OS 8 Platinum (1997), Windows NT 4.0/2000 (1996/2000),
   Windows Vista/7 (2007/2009), Unity launcher (2010). About 1
   person-month. See [LOOK-AND-KIT.md](LOOK-AND-KIT.md), PB1 to PB7.

34. Roots look and the 18+ Legalize corner (planned 30 November 2026), steps 382 to
   388, optional and never the default; **reserved for the end of the
   distro roadmap** (owner, 3 December 2026: coded last, all decisions
   accepted, remind the owner then): 382 Roots look (red, gold, green
   stripes, vinyl black, sand, palm wood, record-crate icons, three
   backdrops, own sounds); 383 turntable skin for Gramophone; 384 Dijana
   Roots variant and the empty guest slot; 385 Neo DOS eggs `ONELOVE`,
   `ROOTS`, `DUB`, `SKANK`, `IRIE`; 386 *Dub waves* screen saver and
   start sound; 387 Roots sounds (ours and the owner's own) and
   the 18+ Legalize corner (`LEGALIZE` with a link to the compilation,
   adult accounts only, off by default; changed 30 December 2026, no
   label pack and no permission to wait for); 388 demo tab and video at a milestone. Inspired
   by: Rastafarian red, gold and green (Jamaica, from the 1930s), sound
   system culture (Jamaica, 1950s on), `fortune` (Unix, 1979), *After
   Dark* (Mac, 1989). About 7 person-months. See
   [RASTA-THEME.md](RASTA-THEME.md).
35. Guru Meditation and the Grim Reaper on the desk (planned 2 December
   2026, HIGH priority, first part done in Neo DOS and the kernel),
   steps 490 to 494, no new programs: 490 the Grim Reaper window: when a
   program on the desk is stopped, its window turns into a calm
   requester in the theme's colours (never red, never blinking, never
   takes the keyboard) with the program, the reason and the Guru
   number, and Continue, Restart, Details and Copy report; 491 Details:
   registers and a stack trace (frame pointers, names from the ELF when
   it has them) and *Save report* as a text file for bug reports; 492
   services and drivers: Guardian (step 358) restarts a crashed service
   and the Bar shows one quiet note instead of a window; 493 the kernel
   Guru screen in the desk's font, with the Serbian line, the number
   kept on RAD: and shown once at the next start ("Last time the
   system stopped: Guru Meditation #8000000E..."), as the Amiga showed
   the Guru after a reset; 494 Settings (Calm, the default; Classic, the
   red frame for fans, off with reduced motion; Quiet, one line), help,
   a demo page and a video at a milestone. Inspired by: Guru Meditation
   (AmigaOS 1.x, Commodore, 1985), Grim Reaper crash requester (AmigaOS
   4.0, Hyperion Entertainment, 2006). About 4 person-months. See
   [AMIGA.md](AMIGA.md) A11.

36. Neo BASIC in the Hollywood style, visual coding and mind map to
   program (planned 30 November 2026), steps 510 to 518, modes of Neo
   BASIC and DreamCatcher, no new programs: 510 objects with numbers or
   names, layers that redraw themselves, transitions, buttons, double
   buffer, SVG, video in layers; 511 events (`ON CLICK`, `EVERY`,
   `WAIT EVENTS`); 512 tables, functions as values, modules; 513 one
   file and many computers (`MAKE APP`, Neo BASIC Player, sandbox);
   514 forms from a file with Neo Kit, format packs; 515 blocks and flow
   views with live values; 516 stage view, event sheet, paths; 517
   DreamCatcher map to program and back; 518 demo, video at the next
   milestone and the shooter acceptance test. Inspired by: Hollywood
   (Airsoft Softwair, Amiga, 2002), Hollywood Designer (Amiga, 2004),
   RapaGUI, Lua (1993), AMOS and AMAL (Amiga, 1990), AmigaVision
   (Amiga, 1990), CanDo (Amiga, 1989), Klik & Play (1994), Scratch
   (2007), Blockly (2012), DRAKON (1986), FreeMind (2000), Statecharts
   (1987). About 16 person-months. See [NEO-BASIC.md](NEO-BASIC.md),
   sections 9 to 11, and [DREAMCATCHER.md](DREAMCATCHER.md).
37. Strategy shelf and games that need your own files (planned 30 November 2026), steps 560 to 565, no new
   programs (Arcade grows): 560 free strategy games through Flatpak
   (Freeciv, OpenTTD with OpenGFX/OpenSFX/OpenMSX, UFO: Alien Invasion,
   FreeOrion, Widelands, Warzone 2100, Hedgewars) with licence check;
   561 OpenXcom as "Defenders" (GPL-3.0 engine only, OXCE later, built
   and kept fresh through Renewal); 562 the *Bring your game files* page
   (find in Steam/GOG folders, folder or CD/ISO, name and checksum list,
   copy into `DOCS:Games/`, re-check after updates; also for OpenApoc,
   Pyskool, ROMs and BIOS files); 563 OpenRA with its own freeware
   content assistant; 564 the strategy shelf in the Arcade Hall with
   help pages and DeLorean saves; 565 (a label soundtrack pack) dropped
   on 30 December 2026. Inspired by: OpenXcom (2010 on), the MAME ROM audit (1997
   on), OpenRA (2010 on), OpenTTD free base sets (year to be checked),
   licensed soundtracks in Wipeout (Psygnosis, 1995). About 5
   person-months. See [GAMES.md](GAMES.md).
38. Version 1.1: games made at home in Neo (planned 3 December 2026),
   steps 566 to 571. In 1.0 the Open Games Pack runs unchanged in the
   Linux box through Flatpak; in 1.1 the games are adapted to run
   natively on Neo, without the Linux box: 566 a Neo back end for SDL2
   and SDL3 on Neo Kit (window, keys, mouse, gamepad, sound), so most
   games build with no change to their code; 567 OpenGL and Vulkan for
   native games through Neo RTG (OpenGL through Zink), software drawing
   as the fallback; 568 the first native 2D ports: Freeciv, OpenTTD,
   Battle for Wesnoth, Widelands, Hedgewars, Frozen Bubble; 569 native
   3D ports: UFO: Alien Invasion, Warzone 2100, SuperTuxKart, 0 A.D.,
   FreeOrion; 570 OpenXcom and OpenRA native with the *Bring your game
   files* page, ARM builds tuned for the Raspberry Pi 5 (untested until
   an ARM tester reports); 571 Neo touches in every game: Neo Kit file
   dialogs, the freeze key, saves in `DOCS:Games/` for DeLorean, Serbian
   translations checked and sent upstream, a help page "How to play",
   the Arcade Hall tile. Small Neo patches go upstream where the
   projects accept them. Inspired by: the SDL ports to AmigaOS 4 and
   MorphOS (2000s), Haiku's native game ports through HaikuPorts (2010s),
   Steam's native Linux ports (Valve, 2013). About 24 person-months.
   See [GAMES.md](GAMES.md) and [ROADMAP-1.0.md](ROADMAP-1.0.md).
39. The Cyrillic look *Ја волим Србију* (I love Serbia) (planned 3 December
   2026, accepted by the owner the same day, LOW), steps 590 to 597, no new
   programs: 590 the `sr-Cyrl` catalogue for the whole UI by
   transliteration with an exception list, the look switches the language
   and back; 591 palette, woven-border frames, folk icons, pointers; 592
   three backdrops (Šumadija, Lunch in the yard, Village fair) and the
   *Feast* choice (piglet, lamb, or gibanica and proja); 593 Dijana in
   jelek, scarf and opanci, and Čika Bre as a guest on the Bar; 594 the
   spit progress bar and busy pointer, boot lines, Neo DOS prompt `Бре>`
   and Cyrillic aliases; 595 frula, knock and truba sounds, the *Kolo*
   screen saver, program skins; 596 the joke dictionary `РЕЧНИК` and `БРЕ`
   (eight original words, accepted); 597 chooser, Neo menu and pull-down
   items, help SR and EN, tone check, demo and video plan. **Stays a
   proposal until step 374** (Serbian Cyrillic layout and a font with the
   Serbian `locl` letter forms) is coded; it also needs 372, 373 and the
   theme kit 1051 to 1053. Inspired by: Srbovanje (2010s) and Vukajlija
   (2007), ideas only, nothing copied; Urban Dictionary (1999); Vuk
   Karadžić's *Srpski rječnik* (1818); Microsoft Plus! themes (1995).
   About 4 person-months. See [SRBIJA-THEME.md](SRBIJA-THEME.md).
   Next free step number: 598.

39. Yugonostalgia, Yugoslav computers and everyday life (planned 3
   December 2026, low priority), steps 580 to 586, no new programs: 580
   the look (orange, mustard, olive, walnut veneer, piano-key gadgets);
   581 Neo DOS Galaksija mode with Orao, Pecom and TIM-011 palettes; 582
   push-to-start pointer, self-management progress bar, relay baton;
   583 TV test card, end of programme, record-label Gramophone skin;
   584 the non-aligned centre snap (Win+C), Dijana on the Adriatic; 585
   eggs GALAKSIJA, GURAJ, STAFETA, PLAVIVOZ, SAMOUPRAVA; 586 picker,
   all languages of the former Yugoslavia up front (with 372 to 374),
   tone check, help, demo tab and video at a milestone. Apart from
   Osternostalgie: Yugoslavia was non-aligned. Inspired by: Galaksija
   (1983), Lola 8 and TIM-011 (Mihajlo Pupin Institute), Pecom (Ei Niš,
   1985), Orao (1984), Iskra Delta Partner (1983), the Relay of Youth,
   the Non-Aligned Movement (1961). About 3 person-months. See
   [YUGONOSTALGIA.md](YUGONOSTALGIA.md).

40. Sound and motion for every theme, **the very end of the roadmap**
   (planned 3 December 2026 on the owner's wish), steps 600 to 611, no
   new programs: 600 the animation layer of the theme kit (effect
   profiles, *Reduced motion*, GPU class 0 fallback, Neo menu › Look ›
   *Sound and motion* with its icon); 601 Yugonostalgia: the pushed car,
   the workers' council vote, Galaksija palettes; 602 the Cyrillic look:
   the piglet that turns golden on the spit, the Kolo; 603 Roots: the
   Gramophone at 33 and 45; 604 Brass Works (steampunk): cogs, steam,
   gauge; 605 Retrofuture: scanlines, safe glitch, zine pages; 606 Neo
   Silver: the bouncing Platinum Ball; 607 ICE Look: palette flash,
   stipples, Microdrive loop; 608 one animation set for every other
   theme; 609 sound sets for every theme; 610 animations that follow the
   music; 611 help, demo tab and video at a milestone. **Dependency:**
   sounds (609, 610) need the audio driver, step 146 (Intel HDA → ALSA
   → PipeWire); NBPOS has none today and it is not planned for now, so
   they stay blocked; the animations do not wait for it. About 7.6
   person-months. See [THEME-SOUND-MOTION.md](THEME-SOUND-MOTION.md)
   (SR: [THEME-SOUND-MOTION.sr.md](THEME-SOUND-MOTION.sr.md)).

## Reset keys and console print lock

- Ctrl+Alt+Del (soft), Ctrl+Win+Esc (soft, Amiga-style; one logo key is enough) and LShift+RShift+Esc (hard, RISC OS style) on USB keyboards; `fortress/src/reset.rs`. Documented in FEATURES.md section 1b (SR+EN).
- Console lines are printed atomically (per-line lock), so USB and boot output no longer interleave.

## Fix: DH0: on a PC whose disk is not a Neo disk

On the real PC the NVMe disk belongs to someone else, so DH0: showed 0 files and every WRITE failed (the disk is, rightly, never written). Now Fortress gives DH0: a 16 MiB memory disk in that case (an empty archive, writable from the first boot, gone at power off); the NVMe disk stays untouched. Test: `scripts/test-boot-x86_64.sh` (foreign NVMe disk).

## Step 112: USB 3 hubs

USB 3 (SuperSpeed) hubs are walked now: the SuperSpeed hub descriptor (0x2A), SET_HUB_DEPTH, ports powered and reset (warm reset when a port stays in training), devices behind them are set up as SuperSpeed. QEMU has no USB 3 hub, so this is only compile- and regression-tested; the real PC is the test (a mouse behind the USB 3 branch).

## Step 118: Dijana's Bin

On a writable disk, DELETE of one file keeps a copy in `trash/` first. BIN lists it, RESTORE <name> brings a file back, EMPTYBIN deletes everything in it for good. (Patterns such as `*.txt` still delete at once; `bin/` is kept as before.) Tested in `scripts/test-boot-x86_64.sh`.

## Step 119: NVMe disks on a real PC

Every NVMe controller is looked at now, not only the first. A Neo disk is used first, then a blank disk (at least 64 MiB with the first MiB all zeros: no partition table, nothing of anyone's) which is used as DH0: and written; any other disk stays read-only and is never written. Without either, DH0: is the 16 MiB memory disk.

## Step 120: Bluetooth, the start

USB Bluetooth adapters are found and named (`USB`, boot log). The plan for HCI, pairing and the panel is in [BLUETOOTH.md](BLUETOOTH.md). Hubs that could not be walked now say so instead of "USB 3 hub".

## Step 121: the mouse in the desk, on any mouse

- Mice and tablets are read in their own report protocol, as Linux reads
  them: `fortress/src/hid.rs` reads the report descriptor (report IDs,
  buttons, 8- or 16-bit X and Y, the wheel, absolute positions for tablets
  and KVM switches). A boot mouse whose descriptor has no X and Y is
  switched to the boot protocol as before. A HID interface without the
  boot subclass is taken when its descriptor shows a pointer.
- A device that stalls a request (SET_PROTOCOL, SET_IDLE) no longer stops
  its setup: endpoint 0 is reset (Reset Endpoint, Set TR Dequeue Pointer)
  and setup goes on. An interrupt endpoint that halts (stall, babble,
  transaction error) is reset and the transfer tried again, so a mouse
  does not go quiet for good. `USB` says how each mouse is read.
- Tests: the parser against a boot mouse, a gaming mouse with report ID
  and 16-bit movement, and a tablet (`Self-test: HID report descriptors`);
  QEMU's usb-mouse and usb-tablet in report protocol.

## Step 122: the keyboard in the desk

- neo-keys knows Ctrl (Ctrl+letter gives the control character, Ctrl+C
  is 3), right Alt (AltGr), the Win key, the number pad (Num Lock on),
  Insert, Page Up, Page Down and F1 to F4 (VT100 sequences). Left and right
  modifiers are tracked apart.
- The modifiers go to the window in focus with every key (EVENT_KEY's
  second word; `neo_rt::type_key`, `neo_gfx::modifiers()`), from the USB,
  PS/2 (the keyboard service) and virtio keyboards alike.
- Neo DOS: Ctrl+A and Ctrl+E (start, end), Ctrl+X (clear the line, as in
  AmigaDOS) and Ctrl+U, Ctrl+C drops the line with `***Break`; Insert,
  Page Up/Down and F1 to F4 no longer type stray characters.

## Step 123: close and minimize

- Call 30 `unmap`: a mapping `map_device` made goes away again; shared
  memory is freed once nobody has it mapped, and the address range is
  used again.
- The display service unmaps a window's pixels when it closes, so a
  closed window's memory goes back to the system (before, every window
  opened kept its memory in the display service until shutdown). The
  click test checks it.
- The first click on X asks the program to close (EVENT_QUIT); a second
  click closes the window anyway, also for a program that hangs or has
  no event port. Minimize (the box with a bar, left of X) and the button
  on the Bar work as before.

## Step 124: every processor

- The ACPI MADT gives each enabled processor's local APIC ID. Fortress
  starts them one after the other with INIT, SIPI, SIPI: a trampoline in
  a free page below 1 MiB goes from real mode straight into long mode
  with a copy of the kernel's top page table, then each processor gets a
  GDT and TSS of its own, the shared IDT, the kernel's page tables, the
  same PAT and its local APIC (`arch/x86_64/smp.rs`).
- `smp.rs`: a job queue per processor; `parallel(n, f)` spreads jobs
  round the processors, wakes them with an interrupt (vector 50), helps,
  and waits; an idle processor steals from the back of another's queue
  and halts when there is nothing. `CPU` in Neo DOS (call 28, 2) lists
  them. `neo.onecpu` on the command line keeps to the first processor.
- Threads and programs still run on the first processor only; the next
  step is a kernel stack, TSS and syscall stack per processor and thread
  migration in the scheduler.
- Tests: 4 processors in QEMU (`SMP: 4 processors listed, 4 running`),
  256 jobs on all four (`Self-test: jobs on every processor`), and `CPU`
  in Neo DOS with 2.

## Step 125: faster drawing on the screen

- The page attribute table's entry 1 is write-combining on every
  processor, and the display service's framebuffer is mapped with it.
  Write-combining wins over the firmware's uncached MTRR, so writes go to
  the card in bursts. On the Intel Arc B580 (and any card the firmware
  set up with GOP) this is the fastest path without a driver of its own.
- The compositor copies whole rows from the back buffer (one copy per
  row, the arrow's 19 rows pixel by pixel), then `sfence`.
- Not done: the card's own 2D engine, page flips without tearing and
  other modes need a native Xe (Battlemage) driver: firmware loading
  (GuC), the GTT, the display engine. That is a large later step, or the
  Linux driver domain on Genode as planned in the spec (12b).

## Step 126: a block of its own for every processor

- `arch/x86_64/percpu.rs`: every processor has a `PerCpu` block with its
  number, its TSS and the kernel stack `syscall` lands on (and a slot for
  the program's stack pointer). Its address sits in the processor's
  `IA32_KERNEL_GS_BASE`; the `syscall` entry swaps it into GS with
  `swapgs` for three instructions and swaps it back, so a program that
  changes its own GS (on AMD a null selector clears the base) cannot
  confuse the kernel.
- `set_kernel_stack` writes this processor's TSS (rsp0) and syscall stack,
  not one shared by the whole machine; every processor also gets the
  `syscall` MSRs as it starts, and its starting stack as its kernel stack.
- `arch::cpu()` says which processor runs the code; every job of the
  self-test checks that it runs where `parallel` says it does.
- `CPU` in Neo DOS ends with "N of N with a block, TSS and syscall stack
  of their own".
- Tests: `Self-test: a block per processor ok (4 blocks, …)` with four
  processors: the TSS and stacks differ, and more than one processor ran
  the jobs.
- Still next: a current thread per processor in the scheduler, its lock
  held across the switch, then threads moved between processors.

## Step 127: a picture of its own for every window

- The display service keeps a picture of every window (frame, title bar
  and contents) in memory of its own. It is made again only when the
  program says it drew something new (`WINDOW_DRAWN`); dragging a window
  only copies its picture (row by row, `Canvas::blit` in neo-gfx), so the
  program draws nothing and its shared memory is not read again.
- A program's window picture is unmapped when the window closes; the
  Welcome window's is kept for the next About.
- The service's exit code also carries the pictures made and the window
  moves, so the test can see that ten moves made no picture.

## Step 128: a screen of its own, pulled down by its title bar (AMIGA A10)

- A third box on every title bar, the screen box, or Win+F, makes a
  window a screen of its own: it fills the desk under a title bar of its
  own, its contents scaled up by a whole number (nearest pixel, sharp) in
  the middle on black (`Canvas::blit_scaled`). A program's 200 x 120
  window becomes 800 x 480 on an 800 x 600 desk.
- Pull the screen's title bar down and the desk shows above it; let go and
  it stays there. The depth box at its right end, or Win+M, sends it
  behind the desk; Win+M or its button on the Bar brings it back; Win+N
  brings the desk to the front. Clicks on the screen reach the program at
  its own coordinates. The screen box on a screen makes it a window again.
- Inspired by: AmigaOS screens, the depth gadget and Amiga+M/N (Amiga,
  1985).

## Step 129: windows slide into the Bar

- A minimized window slides into its button on the Bar in eight frames
  (its picture, made smaller), and slides out of it when it comes back
  (from its button or Win+Tab).
- Inspired by: the minimize animation of Windows 95 (PC, 1995) and the
  Mac OS X Dock (2001).

## Step 130: the desk by keys

- The kernel passes Win+Tab, Win+H, Win+W, Win+F, Win+M and Win+N to the
  display service (`DESK_KEY`), never to the window in focus, from every
  keyboard: Win+Tab the next window (minimized ones too), Win+H minimize,
  Win+W close (the program is asked first), Win+F a screen of its own and
  back, Win+M and Win+N as above.
- Inspired by: Alt+Tab (Windows, 1990), Hide (classic Mac OS, 1988),
  Cmd+W (Mac, 1984), Amiga+M/N (Amiga, 1985).
- Test: `Self-test: window pictures, screens and desk keys ok (dragged in
  10 moves with 11 window pictures made, screen at 4x, pulled down,
  behind and in front, slid into the Bar and out, 7 desk keys, …)`.
- Docs fixed on the way: FEATURES.sr.md still said the file system was
  read-only.

## Steps 131 to 133: the first Threadripper report

The owner booted the ISO of steps 121 to 130 on the Threadripper PRO
3945WX with the Arc B580 (29 November 2026). Mouse, keyboard (also the
Serbian layout), unplugging and plugging USB, USB (11 devices) and PCI
(98 devices), Dijana, the tiles, minimize and close, the Neo menu all
worked. Fixed from the report:

- `WRITE test.txt …` said "read only": Neo DOS starts on `BOOT:`, the
  boot image. A plain file name written while the current volume is
  read only now goes to `DH0:` and says so; a write to `BOOT:` tells how
  to write to the disk.
- `BOOT.LOG` was unknown (the command is `BOOTLOG`); it is an alias now.
- `VER` and `MEM` did not exist: `VER` is `VERSION`; `MEM` is new.
- `HELP` lines were longer than the terminal's 80 columns and broke in
  the middle of words; it wraps on whole words now.

New:

- Step 131: "Did you mean" for unknown commands (the same letters without
  dots and dashes, or one or two letters off). Inspired by: git (2008),
  zsh (1990).
- Step 132: `MEM` / `AVAIL`: RAM available, in use and in all. Inspired
  by: AVAIL in AmigaDOS (Amiga, 1985), MEM in MS-DOS (PC, 1986).
- Step 133: `TASKS` / `STATUS` / `PS`: every thread with its number,
  name, state and whether it runs a program (kernel `sched::listing`,
  `hardware` call kind 3). Inspired by: STATUS in AmigaDOS (Amiga, 1985),
  ps (Unix, 1973).
- Test: a boot in `scripts/test-boot-x86_64.sh` types `write t1.txt hi`,
  `ver`, `mem`, `tasks`, `bootlg`, `boot.log usb`.

## Steps 134 to 136: ENV: and ENVARC:

The owner asked (29 November 2026) that ENVARC: be the protected copy of
ENV:, the Amiga way. In Neo DOS now:

- Step 134: `ENV:` is the settings in memory (the table `SET` and
  `$name` use); `SETENV <name> <text>` changes only it (*Use*),
  `SETENV SAVE <name> <text>` also writes `DH0:envarc/<name>` (*Save*);
  `GETENV`, `UNSETENV [SAVE]`, `ENV` and `ENVARC` show and take away. At
  every start `ENVARC:` is loaded into `ENV:` before the startup
  sequence ("ENV: has N settings from ENVARC:").
- Step 135: `ENVARC:` is protected: `DELETE`, `RENAME` and `MOVE` of a
  file in it are refused with a plain message, a pattern (`DELETE
  DH0:envarc/*`, `MOVE`) passes it by, and only `DELETE <file> FORCE`
  or `UNSETENV SAVE <name>` take a setting away.
- Step 136: `SETENV SAVE` alone keeps everything in `ENV:` in `ENVARC:`.
- Inspired by: `ENV:` and `ENVARC:` with Use and Save in AmigaOS (Amiga,
  1990).
- Test: two boots in `scripts/test-boot-x86_64.sh`: the first saves
  `boja`, is refused when deleting it (alone and by pattern); the second
  finds it loaded from `ENVARC:`, saves all of `ENV:` and takes both away.
- Also planned the same day: I/O for modern hardware (X19 in
  [ADVANCED.md](ADVANCED.md), steps 298 to 303), and MovieShop credited
  to Macro System (Amiga, 1995).

## Step 137: VER tells the build

The owner asked (29 November 2026) that `VER` show the system's version
too, the test build for him, for us and for users, and each part's own
version, as on the Amiga.

- The kernel's build script takes the date and short commit from git
  (the same commit always gives the same kernel); `hardware` call kind 4
  (`HW_VERSION`) returns "Neo Boing Platinum OS 0.1-dev (test build
  DATE, COMMIT, ARCH)" and "Kernel: Fortress 0.0.1"; the boot log has a
  `Release` line.
- `neo_rt::version!("display 0.6 (29.11.2026)")` puts an AmigaOS-style
  `$VER:` string in a program (Neo DOS, display, terminal, keyboard,
  console have one); `VER <program>` finds it in the file, `VER ALL`
  lists every program on `BOOT:`.
- Inspired by: `VERSION` and the `$VER:` string in AmigaOS (Amiga, 1985
  and 1990).
- Test: the real-PC boot in `scripts/test-boot-x86_64.sh` types `ver`,
  `ver display`, `ver all`.

## Fix: the second Threadripper report

The owner tested the ISO of step 137 on the Threadripper (29 November
2026): `CPU` (23 cores plus the boot one), `VER`, `MEM`, `BOOTLOG`,
`WRITE`, `TASKS`, the hidden commands and *Did you mean* worked. Fixed:

- `VER Neo DOS` said "no such program or file": names are matched
  without spaces, dashes and case; `VER ALL:` and `VER Terminal:` ignore
  the trailing colon. Every program has a `$VER:` string now (crash,
  runner, hello-rust, hello-console, hello-window too).
- `SETENV` was silent without `SAVE`; it says where the setting went,
  `SETENV SAVE` says `Saved NAME=text to ENVARC:` and how many were kept;
  `SET ENV …` hints *Did you mean: SETENV …?*.
- `BOOTLOG` showed 20 of 77 lines: alone it shows them all now.
- `TASKS` said "7 tasks" and then "8 TASKS devices" (the header line was
  counted): the kernel line is now `7 tasks: 4 programs, 3 in the
  kernel`, no footer; the Meter says *Zadaci · Tasks*.
- `MEM` shows the total in GB and the percent in use.
- Test: `scripts/test-boot-x86_64.sh` types `ver all:`, `ver neo dos`,
  `ver Terminal:`, `set env a b`, `bootlog`, `bootlog 1`.

## Step 138: Restart, and Ctrl+Amiga+Amiga

The owner asked (29 November 2026) for a Restart button on the desk and
for the Amiga's own reset keys. (Planned as 137 in the thread; 137 was
already `VER`, so the new steps are 138 to 147.)

- The Neo menu on the Bar has *Ponovo pokreni · Restart* above *Laku noć
  · Shut down*: Dijana says "See you in a moment!", Neo DOS ends as with
  `ENDCLI`, and then the PC starts again instead of switching off
  (`shut_down` call 43 with 1, `neo_rt::restart`).
- Ctrl + left Neo + right Neo (the keys with the logo, as Ctrl+Amiga+Amiga
  on the Amiga) restarts at once, on a USB keyboard and now also on a
  virtio keyboard; Ctrl+Alt+Del, Ctrl+Win+Esc and Shift+Shift+Esc stay.
- Every restart first writes the FADT's ACPI reset register (when it is
  an I/O port, as on most PCs and the Threadripper's WRX80 board); the
  boot log says "ACPI reset register: port 0xcf9, value 0x6". Then the
  keyboard controller and the chipset, then a triple fault.
- ARM: the restart switches off for now (PSCI reset comes with the ARM
  tester, see the ARM note).
- Inspired by: Ctrl+Amiga+Amiga (Amiga, 1985), Restart in the Special
  menu (Macintosh, 1984).
- Test: `scripts/test-boot-x86_64.sh` clicks the Neo menu's Restart (QEMU
  stops with 0 on the reset), and sends Ctrl+Win+Neo to a USB keyboard.

## Fixes from the third Threadripper report

The owner tested build 86ec405 on 30 November 2026 (photos in the
project). Fixed:

- Neo menu › Restart switched the PC off. A restart now tries the
  chipset's warm reset first (port 0xCF9: 0x02, then 0x06), then the ACPI
  reset register if it is another port or value, then the keyboard
  controller, then a triple fault; it never writes 0x0E (the full reset
  that cuts the power, after which some boards stay off) unless it is the
  hard reset (Shift+Shift+Esc). Each try is written on the screen first,
  so a photo shows how far it got.
- `AVAIL` printed the same table as `MEM`: it now gives one line, what is
  free (as AmigaDOS's AVAIL is short); `MEM` keeps the table.
- `VER ALL` showed `runne`: a `$VER:` string cut by the end of a piece of
  the file is now read whole from the next piece.
- Names: the threads are *processes* (`PROCS`, also `TASKS`, `STATUS`,
  `PS`, first line "N processes: ..."), the Meter tile says *Procesi ·
  Processes*; *tasks* (Zadaci) stay for the owner's own workflow.
- Neo DOS 0.7.
- A numbered test list for the next build is in
  [REAL-PC-TEST.md](REAL-PC-TEST.md) (4f) and its Serbian copy.

## The close animation

The owner asked (30 November 2026) for a small animation when a window
closes. A closed window's outline now shrinks to its middle in six
frames (about a tenth of a second), two outlines a step apart, in the
accent colour, whether it is closed with its X, by its program or with
Win+W. A close box for widgets comes with the widgets themselves.
Inspired by: the zoom rectangles of the Finder (Macintosh, 1984).

## Fixes from the fourth report (30 November 2026)

- `AVAIL` lists every volume after the RAM line: `DH0:` with its free
  space in MiB and GB, `BOOT:` as read only (as AmigaDOS's INFO lists the
  disks).
- The Meter tile shows RAM in GB from 4 GB up ("0.1 / 63.8 GB").
- The kernel is version 0.1 now ("Kernel: Fortress 0.1.0"), as the
  release (0.1-dev).
- About turns the Welcome window into an About page: the system's name,
  the release, the test build (date, commit, processor) and the kernel,
  as the kernel tells them (the same lines as `VER`; the display service
  may ask for the version only). It is the first, early piece of a
  future **Sysinfo and Benchmark** tool (processor, memory, disks, the
  graphics card, a short speed test), planned next. Help turns the same
  window into a help page (the main Neo DOS commands, the keys,
  Restart, where the guide is) and Dijana gives the next of five tips at
  every Help.
- The ISO carries the user guide as HTML (`guide/index.html`, English and
  Serbian), to open from the stick on any computer; video and built-in
  HTML guides come later.

## Fixes from the fifth report (30 November 2026)

The owner's test of ISO 136a3f5 on the Threadripper: VER ALL, AVAIL per
volume, BOOTLOG usb and the GUI Restart work. Fixed after it:

- About and `VER`: the processor (CPUID brand), cores and threads (CPUID
  leaf 0xB or 0x8000001E for threads per core) and the RAM in GB, a first
  step towards a Sysinfo and Benchmark tool.
- `MEM` leads with GB and the percentage; the table follows as details.
  `AVAIL <volume>` shows only that volume; under 1 GB in MiB only.
- The Meter's "Procesi · Proc." label leaves room for the number.
- Neo menu › Neo DOS (first item) brings Neo DOS back; its X puts it on the
  Bar, since Neo DOS cannot start again yet.
- Help: each line is a command; a click runs it in Neo DOS (the display
  service may type into the console, call 18 with a2 = 1 for key focus),
  and Dijana wakes and sniffs for 3 s.
- The Calculator sits under the Meter on desks 682 pixels high and more.
- USB keypad keys (HID 0x54 to 0x63); Ctrl+Alt+keypad Del resets.
- Kept for the next build: a faster Restart, window resize (step 139).
  Idea for later: a "Zen index" after the benchmark (78 lines of BOOTLOG,
  the owner's joke on 42).
- Test list: [REAL-PC-TEST.md](REAL-PC-TEST.md) (4g) and its Serbian copy.

## Serbian Cyrillic keyboard and the mouse wheel (30 November 2026)

The owner's priorities after the fifth report ("equality of the scripts").

- Serbian Cyrillic layout in neo-keys (љ њ е р т з у и о п ш ђ, а с д ф г
  х ј к л ч ћ ж, ѕ џ ц в б н м); Left Alt + Shift and the Bar's box go US ›
  SR (Latin) › СР (Cyrillic) › US. The font gains all Serbian Cyrillic
  letters. Layout op 4 sets Cyrillic. Full Cyrillic support (menus, a
  Cyrillic UI language) comes later.
- The mouse wheel: the kernel passes wheel steps (USB report protocol,
  virtio REL_WHEEL) to the display service (`POINTER_WHEEL`, 13), which
  hands them to the window under the pointer (`EVENT_WHEEL`, 20). Neo DOS's
  terminal keeps 300 lines and scrolls back three lines a step, with a bar
  on the right; new text or a key brings the live screen back.
- Inspired by: the Serbian Cyrillic layout (Yugoslav standard JUS, 1980s),
  the scroll wheel (Microsoft IntelliMouse, 1996).
- Window resize (step 139) stays on its branch: growing and the double
  click work, the drag back to its own size does not pass the test yet.


## BENCH and RAM:/RAD: level 1 (30 November 2026)

- `BENCH` in Neo DOS: ten mixed memory tests (copies of 4 KiB, 64 KiB, 1 MiB and 16 MiB; copies that are not aligned; small copies of random size 1-256 bytes; fill; read; an overlapping copy backwards), each a quarter of a second, in MB/s, and one "Neo memory score" (average MB/s / 10). Inspired by: SysInfo (Amiga, 1990s), AIDA64 cache and memory benchmark (PC, 2010), mbw (Linux, 2006).
- `RAM:` (your scratch disk) and `RAD:` (kept for the system and documents) as volumes in memory (docs/RAD.md, level 1). They grow and shrink with their files: RAM: up to a quarter of free memory, RAD: up to an eighth of all memory, each at most 64 MiB in this level. Every file has a CRC-32; a damaged file is not handed out. `AVAIL RAM:`, `AVAIL RAD:`, `MEM` show them; `DIR`, `TYPE`, `COPY`, `WRITE`, `DELETE` work on them. Kernel call 42 op 2 tells how much a volume holds. Inspired by: RAM: and RAD: (Amiga, 1985 and 1987).
- AVAIL and MEM say "Memory" for the memory itself, so it is not mixed up with the RAM: volume.
- Next for RAD:: level 3 (keeps its files across a restart Neo starts itself), then ENVARC: on RAD: and booting from RAD:.

## Step 139: resize by the edges, double click to maximize

The owner asked (29 November 2026) that windows change size by their
edges and corners, and that a double click on the title bar maximize.

- A press on a program window's right edge, bottom edge or lower right
  corner (6 pixels) and a drag change its size, down to 120 x 40 inside
  and up to the desk above the Bar. While it changes, the window is drawn
  directly; when the button goes up it gets a new picture (step 127) of
  its new size.
- A double click on the title bar (two presses within half a second)
  makes the window fill the desk above the Bar; a second double click
  puts it back where it was, as large as it was.
- The program keeps drawing at its own size for now: its pixels show from
  the top left, cut when the window is smaller and with white around them
  when it is larger. It is told the new inside (`EVENT_RESIZE`, tag 19,
  width << 16 | height), so a program that can draw at any size can do it
  (Neo Kit's windows will).
- The Welcome window keeps its size.
- Inspired by: the size gadget (Amiga, 1985), the zoom box (Macintosh,
  1987), the double click on the title bar (Windows 95, 1995).
- Test: the kernel's window test (`click_test`) drags hello-window's
  corner larger, maximizes and restores it with double clicks and drags
  it back to its own size.
- Finished 2 December 2026: the size counts the pointer's last place when the
  button goes up (a quick move and release can come in one report), the
  display's control port holds 256 reports so no press or release is lost.

## Shift+Alt+Alt soft reset, no keypad in tests (2 December 2026)

The owner's request: the Amiga soft reset as **Shift + Alt + Alt** (either
Shift, both Alt keys, any order), said clearly in the docs and in the OS;
the hard reset stays left Shift + right Shift + Esc; no tester task needs a
numeric keypad (the owner's keyboard has none).

- `fortress/src/reset.rs`: Shift + left Alt + right Alt is a soft reset,
  completed by whichever of the three keys goes down last. The older
  combinations (Ctrl+Alt+Del, Ctrl+Win+Esc, Ctrl+Win+Win) stay.
- Bug fixed on the way: the reset keys did nothing on a PS/2 keyboard
  (only USB and virtio called `reset::key`). The PS/2 keyboard service now
  passes every key to the kernel (call 18, a2 = 2, `neo_rt::key_event`);
  keyboard 0.4.
- Said in the OS: the Help page ("Restart: Shift+Alt+Alt (Amiga) ·
  Ctrl+Alt+Del"), Dijana's tip, Neo DOS `HELP` (with the note that the
  top-row digits do what a keypad does) and a boot log line "Restart keys".
- Boot test: Shift+Alt+Alt restarts on USB and on PS/2.
- Docs: FEATURES 1b, UNIQUE-FEATURES 10, HELP (coming from the Amiga),
  REAL-PC-TEST 4f/4g without the keypad and the new 4j, SR and EN.
- Inspired by: Ctrl+Amiga+Amiga (Amiga, 1985), Ctrl+Alt+Del (IBM PC, 1981),
  Shift+Shift+Esc hard reset (RISC OS style).

## Guru Meditation and the Grim Reaper (2 December 2026)

- A program the system stops gets a **Guru Meditation** number: the first half is what went wrong (the CPU exception on x86_64, the exception class on AArch64), the second the low half of the address. The kernel log says `Grim Reaper: Guru Meditation #0000000E.0000004D; the system carries on.` and keeps the last report (kernel call 28, `HW_LAST_STOP` = 5).
- Neo DOS shows the **Grim Reaper box** after `... was stopped by the system`: the program, the reason, where, the number, and what to do. `GURU` shows it again with the count since start, `GURU AGAIN` runs the program again, `GURU OFF` and `GURU ON` switch between one line and the box. Calm on purpose: no red, no blinking, nothing to click away.
- A kernel stop ends with a framed *Software Failure* box and a number with bit 31 set (a dead end, as on the Amiga): the CPU exception and address, or the source line for a panic in the kernel's own code; the real reason stays first and *Don't panic* last.
- Tests: the boot tests check the number on both machines, the box, `GURU`, `GURU OFF` and `GURU AGAIN`.
- Next: the Grim Reaper window on the desk, steps 490 to 494 (roadmap item 35). Inspired by: Guru Meditation (AmigaOS 1.x, 1985), Grim Reaper (AmigaOS 4.0, 2006).

## Step 149 (early): the ICE Look, changed on the fly

The owner asked (29 and 30 November 2026) for the ICE Look as the next
test build, and for looks to change while working ("Facelifting on the
fly").

- The display service's colours are a small palette record now, read at
  every drawing (`pal()`): *Neo Silver* (as before) and the *ICE Look*
  with the QL's MODE 4 colours: black paper on the desk, white paper in
  windows, black ink, green strip (title bars, the Bar, lit keys), red
  border, 2 pixels wide, square windows.
- `SETENV look ice` switches the whole desk at once, windows and
  programs keep running; `UNSETENV look` (or `SETENV look silver`) goes
  back; `SETENV SAVE look ice` keeps it for the next start (`ENVARC:` is
  loaded at every start). **Win+L** switches between the two at once,
  and so does the Neo menu item *Izgled: ICE · Look* (it names the look
  it switches to; added 3 December 2026 at the owner's wish).
- Not yet: the look chooser at start (step 148), the QL gadgets Move,
  Resize, Sleep and Esc, ICE 8, the Neo QL font.
- Inspired by: QL ICE (Eidersoft, Sinclair QL, 1985), QJump Pointer
  Environment (Sinclair QL, 1986), SuperBASIC `PAPER`, `INK`, `STRIP`,
  `BORDER` (1984).
- Test: a boot types `setenv look ice` and `unsetenv look`. Preview:
  `nbpos-ice-look-preview.png` in the project files.

## Steps 382 and 385 (first part): the Roots look and its eggs (2 December 2026)

The owner gave the Rasta/Reggae look priority for the next test build (spec: RASTA-THEME.md, PR #126).

- A third look on the same palette record as the ICE Look: sand windows, palm-wood lines, a vinyl-black to wood desk, a gold Bar; red, gold and green only as three thin stripes under each title bar and on top of the Bar, never as a flag. `SETENV look roots` (or `rasta`, `reggae`); **Win+L** goes Neo Silver → ICE → Roots → Neo Silver. Never the default.
- Neo DOS eggs: `ONELOVE` (a record and "One love. Neo is for everyone."), `ROOTS` (a tree whose roots are the volumes, and a folk saying), `DUB` (echo), `SKANK` (the off-beat), `IRIE`. Our own lines and folk sayings only; no lyrics, nothing about legalisation (that is the 18+ corner, step 387).
- Not yet: the turntable skin (383), Dijana Roots (384), the Dub waves screen saver and start sound (386), the backdrops and icons.
- Inspired by: the red, gold and green of Rastafarian culture (Jamaica, from the 1930s), Jamaican sound system culture (1950s on), `fortune` (Unix, 1979), the dub echo of King Tubby and Lee "Scratch" Perry (Jamaica, 1970s).
## Steps 382 to 384: Roots backdrops, the Gramophone and Dijana Roots (3 December 2026)

The rest of the Roots look for the next test build (spec: RASTA-THEME.md); the owner's go: "Preuzeo ISO, nastavi aktivne threadove".

| Step | What | How to try |
| --- | --- | --- |
| 382 | Three backdrops drawn in code for any desk size: *Roots* (a palm against a setting sun, its roots going down as sound waves, three of them red, gold and green), *Vinyl* (a large record and a 7-inch single), *Sound system* (a wall of speaker boxes at dusk, silhouettes); the wallpaper is now one picture made when the look or backdrop changes and then only copied. Roots icons in the Neo menu: a crate of records (Neo DOS), a mixing desk knob (Look), a palm (Backdrop), a 7-inch single (Gramophone) | `SETENV look roots`, then Neo menu › *Pozadina · Backdrop* |
| 383 | The **Gramophone** tile (top left): a palm-wood plinth, a record whose label (sand, three thin rings, two printed lines) turns at 33 or 45, a tonearm that swings onto the grooves and lifts on pause. On with the Roots look; in any look from Neo menu › *Gramofon · Gramophone* (it then stays when the look changes). No sound yet: NBPOS has no audio driver | click the record; click 33 or 45 |
| 384 | **Dijana Roots**: a knitted red, gold and green cap, round sunglasses and headphones, one overlay moved with her head over all 12 frames (scripts/make-dijana-roots.py, assets/dijana/pixel/dijana-roots-sheet*.png, assets/dijana/svg/dijana-roots.svg), also on the Bar's head. She nods one pixel on the beat (75 a minute) while a record plays, not while she sleeps. The guest slot beside the turntable stays empty (named `roots-guest` since 10 December 2026; the Snake was dropped on 5 December) | Win+L to Roots; play the record |

- The Neo menu has eight items now; the kernel's self-test and boot test 12 click lower for About. Boot test: in the Roots look GRAB shows the Gramophone's plinth and no Neo Silver at the top of the desk.
- Not yet: sound (HD audio driver, then the owner's instrumentals), *Reduced motion* (with Settings), *Dub waves* (386), the Roots sounds and the 18+ corner (387), demo and video (388).
- Inspired by: Jamaican sound system culture (1950s on), record shop crates and 7-inch singles, the turntable in Winamp skins (Windows, 1997 on), the setting-sun posters of the 1970s and 1980s.

## Fixes from the Roots test (3 December 2026)

The owner's test of ISO `S-151-R384_de6da39`: backdrops, Gramophone, speeds, Dijana Roots and look cycling all work. Changes asked for:

- **The Gramophone stays in every look**: it comes the first time the Roots look does and from then on only Neo menu › *Gramofon* shows or hides it (before, it left with Roots unless picked in the menu).
- **The Gramophone sits under the Calculator** on a desk with room (1920 x 1080: the right column, under Clock, Meter and Calculator); top left on 800 x 600. The guest's place moves to its left.
- **Tiles move by mouse**: Clock, Meter, Calculator and Gramophone are held by their title strip (where no window covers it) and kept on the desk, above the Bar. Not kept after a restart yet.
- Rules saved for all looks: Dijana wears each look's style; every look gets several backdrops; facelift on the fly goes early into the promo video.
- Other items of the same test (double click to maximize, X closing a program, `TEMPHOURS`, a `RESTART` command, `T:`) belong to the window and recorder work and are not in this change.

## Agreed queue after the ICE Look (2 December 2026)

The owner's order; no new features until these are done.

| Order | What | Steps | State |
| --- | --- | --- | --- |
| 1 | ISO "QL look": ICE Look, window resize, BENCH, RAM:/RAD: level 1 | 139, 149 | **done**, ISO `S-149_db2f1e9` |
| 2 | ISO 146: screen recorder and Guru Meditation | 146; recorder = roadmap 520-525 (coding step 150), look button step 151 (PR #150), Guru Meditation PR #147 | **done**, ISO `S-151` |
| 3 | Roots (Rasta) look for the next ISO: palette, turntable skin, Dijana Roots, Neo DOS eggs, Dub waves | 382-386 ([RASTA-THEME.md](RASTA-THEME.md), PR #126) | 382-384 **done**, 385 eggs done; 386 *Dub waves* and the sounds wait for audio |
| 4 | Look chooser at start, QL gadgets, ICE 8, Neo QL font | 148, rest of 149 | **done** (3 December 2026) except the Neo QL font, which stays in step 267; with step 442 (AVAIL VRAM/RAM/DISK) |
| 5 | RAD: level 3 (survives a restart Neo starts), then ENVARC: on RAD: and boot from RAD: | RAD.md | **done** on x86_64 (3 December 2026): level 3, ENVARC: on RAD:, RAD:s/startup-sequence |
| 6 | Full Cyrillic support (the keyboard is ready, hidden) | 372-374 | **done** (3 December 2026: 374, 372, 373) |
| 6b | The Cyrillic look *Ја волим Србију* (the owner, 3 December 2026: right after Cyrillic) | 590-597 (PR #162) | first part **done** (4 December 2026): 590, 591, parts of 594 and 596; 592 to 596 **done**, 597 first part |
| 7 | Neo SysInfo, a comparable BENCH (LOW) | 419-424 | **done** (4 December 2026) |
| 8 | Test list joined with the task list | at ISO 146 | queued |
| 8b | Win key alone opens the Neo menu (the owner, 3 December 2026, for the next ISO test) | S-152 task 8 | **done** (3 December 2026, with step 372) |
| 9 | Eye candy by GPU class (MID): classes 3 and 0 first, then 1, then 2; 425-428 on the framebuffer, 429-434 after Neo RTG on the GPU. HTML demos and the video come later, at a milestone (step 435) | 425-435 ([EYE-CANDY.md](EYE-CANDY.md), PR #143) | queued |
| 10 | Right-click menu for the whole system (the owner, 3 December 2026: "enter them and code them, without fail") | 613 | first part **done** (3 December 2026): desk, windows, Bar, Menu key, Shift+F10 |
| 11 | Menu bar at the top, Amiga and Mac style | 614 | first part **done** (3 December 2026) |
| last | Animated backdrops for the looks (eye candy) | 612 | at the end of the roadmap, by the owner's rule |

## Fixes from the ICE Look test (3 December 2026)

The owner's report on ISO `S-149_db2f1e9`: the ICE Look, SMP (24 of 24), RAM: and RAD: work; three things about window size did not.

- **The pointer shows a size arrow** (a diagonal double arrow) over a window's right or bottom edge and its corner, and while resizing.
- **Neo DOS follows its window's size:** the terminal (0.5) keeps a block for up to 240 x 66 characters and, when its window is resized or maximized, shows as many columns and rows as fit; lines that no longer fit go up into the history (the wheel brings them back). Programs can do the same with `Window::open_sized` and `drawn_at` in neo-gfx; the display service reads the block's own row length.
- **A double click on the title bar** is measured on the clock (half a second), not in turns of the display's loop, which on a real PC can be much shorter or longer. A double click inside a window goes to its program, as before.

## CPU profiles: the FPU and the MMU, step 495 (3 December 2026)

The owner's ask (MID priority): use the advanced FPU and MMU of Zen 2 and Intel 10th gen in optimisation profiles, with the AMD64 base as the minimum.

- `fortress/src/cpufeat.rs` reads CPUID (leaves 1, 7, 8000_0001, 8000_0008, 8000_001F) and picks a profile: Base AMD64 (x86-64-v1), Middle (x86-64-v2) or Zen 2 / Intel 10th gen class (x86-64-v3). The boot log gets three lines: `CPU profile:`, `CPU FPU:`, `CPU MMU:` (after the heap self-test, as they need the heap).
- Neo DOS `PROFILE` (also `CPUID`, `FEATURES`), kernel call 28 with `which = 6` (`HW_PROFILE`): the lines, extras, virtualisation, and *ready* or *not here* with a fallback for each next step.
- Nothing is switched on in this step; Fortress still does floating point in software. Next: steps 496 to 503 in [CPU-PROFILES.md](CPU-PROFILES.md) (SSE2, NX, global pages, PCID, SMEP/SMAP/UMIP, 1 GB pages, AVX2/FMA3 vector library, profile in About), about 2.5 pm.
- Checked against the owner's screenshots: Zen 2 has no PCID (Zen 3 added it); gather on Zen 2 is slow; the rest is listed on the page.
- Inspired by: x86-64 levels (GCC, LLVM, glibc, 2020), lscpu (Linux, 2005), CPU-Z (Windows, 2001), SysInfo (Amiga, 1990s).

## Steps 520 to 525: screen recorder and TEMP:

In the coding count these are step 150 (GRAB, RECORD, TEMP:); step 151 is the look button on the Bar (below), so the ISO with both is `S-151`.

The owner asked (29 November 2026, HIGH priority on 2 December) for an easy
screen recorder for tests, promo and gamers, and a TEMP: that cleans itself.

- Step 520: kernel `grab.rs`: a QOI encoder (and decoder for the self-test);
  `GRAB [DH0]` takes one picture of the whole screen into `TEMP:grab-NNN.qoi`
  (or `DH0:t/`). System call 47 `grab`, console handle only.
- Step 521: the recorder, a kernel thread: `RECORD <seconds> [fps] [DH0]`
  (1-10 a second, up to 600 s, 1 800 pictures), timed by the timer while the
  desk carries on; `RECORD STOP`, `RECORD` for the status.
- Step 522: `scripts/rec-to-video.sh` turns a take (a folder, or a Neo disk
  image read with tar) into an H.264 MP4 with ffmpeg.
- Steps 523 to 525: `TEMP:` and `T:` are `RAM:t/` on every command line;
  files older than `TEMPHOURS` (24) hours cleaned at start and before TEMP,
  GRAB and RECORD; `TEMP`, `TEMP CLEAN` (also `DH0:t/`), no Bin copy.
- Fix: `println!` with an empty `{}` lost the rest of the line (the kernel
  refuses an empty print and `write_fmt` stopped there); empty pieces are
  skipped now.
- Test: kernel self-test "screen grab (QOI)" (every pixel back, and the real
  screen); a boot types GRAB, a 2 s RECORD (10 pictures), DIR TEMP:, TEMP,
  TEMP CLEAN, GRAB DH0 and the picture is read back from the disk.
- Planned: steps 526 to 531 (USB sticks, FAT32/exFAT, Win+Shift+R on the
  desk, H.264/AV1 on the graphics card, test reports, replay buffer) in
  [SCREEN-RECORDER.md](SCREEN-RECORDER.md). About 220 hours for 520-525.

## Step 151: the look from the Bar

The owner asked (3 December 2026) for a theme icon on the Bar and the theme in the Neo menu, in the same ISO as the recorder.

- A button left of the layout switch shows three colours of the next look; a click switches to it at once and Dijana names it.
- Neo menu › Look and Win+L now go through all three looks (Neo Silver, ICE, Roots); the menu item names the next one. Before, the menu only switched between Silver and ICE.
- Test: a boot clicks the button with the mouse only, then `GRAB DH0`; the picture read back from the disk has the ICE Look's black desk.

## Steps 444 to 446: faster boot and the boot screen (3 December 2026)

The owner's go-ahead (MID priority): make the boot faster, and give the boot screen the colours of the active look and one slogan.

**Step 444, boot speed.** QEMU cannot show most of what costs time on a real PC, so each change was measured where it can be and estimated where it cannot:

| Change | Measured / estimated | Gain |
| --- | --- | --- |
| GRUB waits 1 s instead of 3 (any key stops the count) | measured in QEMU (BIOS ISO, 4 CPUs, USB keyboard and mouse): start to the Neo DOS prompt 4.0 s → 2.0 s | 2.0 s on every PC |
| The serial line no longer holds the boot up: the log in memory is its queue, the port takes what its 16-byte FIFO holds, the rest goes on the next line, the timer, or `flush` before the machine stops, restarts or leaves QEMU | estimate: about 4 KB of boot log at 115200 baud, about 87 µs a byte | about 0.3 to 0.5 s on a PC with a serial port (the WRX80 has one) |
| The boot screen is mapped write-combining (`map_device_wc`, PAT entry 1) instead of uncached; whole rows written 8 bytes at a time; ASCII glyphs found by index | estimate: a 1920 x 1080 screen is 2 million uncached writes, cleared 2 to 3 times during the boot | about 0.3 to 1 s on a real graphics card |
| The other processors start without the 10 ms pause after INIT on Intel family 6+ and AMD family 10h+ (as Linux does); a processor that does not come gets the old, slow way | estimate: 23 processors x 10 ms on the Threadripper | about 0.23 s |
| A boot clock: the time stamp counter, measured against the PIT with the APIC timer; two `Boot time:` lines in `BOOTLOG` (ms in the kernel, seconds since power-on and how long firmware and GRUB took) | measured: in QEMU the kernel takes 62 ms from its first line to being up and 65 ms to the start of the desk and Neo DOS | makes the real PC's boot measurable |

Kernel time in QEMU stayed about the same (85 ms from the kernel's first line to the prompt, before and after): what was slow is slow only on real hardware. The real numbers come with the next ISO test (REAL-PC-TEST, section 4l). Not changed: USB setup (port resets and the 100 ms hub debounce follow the USB specification; moving them out of the boot path is a later step).

**Step 445, the boot screen in the look's colours.** Above the boot log: *Neo Boing Platinum OS* in letters twice the size, a line under it, and the look's colours: Neo Silver (the desk's teal gradient, a silver rule), ICE Look (black paper, the green strip behind the name, a red rule), Roots (wood to vinyl black, gold name, the three thin red, gold and green stripes, never a flag). The look comes from `ENVARC:` on the disk (`SETENV SAVE look roots`), read by the kernel as soon as the disk is found, or from `neo.look=` on the command line; the head is drawn again then if it changed. The log keeps its place under the head, so a photo of a stopped boot still shows the last lines.

**Step 446, the boot line.** One of the leitmotiv, *Retrograde to the Future*, *Upgraded Nostalgia*, *Rewind. Evolve. Fast-Forward.*, *Neo Zen: less waiting, more making*, *Timeless, yet ahead of time*, and in Roots also *One love. Neo is for everyone.*, picked by the clock (as HAIKU and KOAN do), in Serbian when `ENVARC:` has `lang sr` (or `neo.lang=sr`). It is also in `BOOTLOG` (`Boot screen: Roots. One love. ...`). This is the first part of step 427; the setting in Settings and each theme's own line (T11) come with Neo Kit.

- Code: `fortress/src/bootline.rs` (lines, looks), `fortress/src/fbcon.rs` (the head, styles, WC), `console.rs` (serial queue), `arch/x86_64` (boot clock, `serial_room`, `map_device_wc`, fast INIT), `scripts/make-usb-image.sh` (GRUB 1 s).
- ARM: nothing changed there (the boot screen and the serial queue are x86-64 only; the AArch64 console still sends byte by byte). Untested on ARM hardware, as before.
- Preview: `neo-public/boot-screen/nbpos-boot-screen-silver.png`, `-ice.png`, `-roots.png` in the project files.
- Inspired by: the AmigaOS Kickstart and Workbench version lines (1985), the Windows 95 start-up screen (1995), Mac OS 8 "Welcome to Mac OS" (1997), `fortune` (Unix, 1979), Linux's `init_udelay` quirk (2015) and parallel CPU bring-up (2023), systemd-analyze (2010).

## Step 447: Dijana on the boot screen (3 December 2026)

The owner's wish after steps 444 to 446: the mascot's picture and a message from her on the boot screen, different in each look.

- Dijana (the logo, `assets/dijana/pixel`, the same pixel frames as on the desk) at the left of the boot screen's head, twice her size, with one short line from her beside her, in English or Serbian like the line under the name, picked by the clock. It is also in `BOOTLOG` (`Dijana: ...`).
- Her words differ by look: Neo Silver (*Hi! I am setting up your desk, just a moment.*, *Sniffing out your disks, keys and mice...*), ICE Look (*Starting like it is 1984, only faster.*), Roots (*Bass first, then the desk.*, *No rush, the good things come on the off-beat.*). Our own lines only.
- A guest resident is not used yet: our own second one will bring its own picture and words to the boot screen once drawn (the Snake was dropped on 5 December 2026). Dijana Roots in her costume comes with step 384.
- Screens narrower than 800 pixels show the head without her.
- Preview: `neo-public/boot-screen/nbpos-boot-screen-*.png` in the project files.
- Inspired by: the Workbench hand of the Kickstart screen (Amiga, 1985), Clippy turned around (Microsoft Office 97): she speaks once and keeps quiet.

## Steps 504 to 507 planned: First Aid, recovery without a partition backup (3 December 2026)

The owner asked whether the last-resort recovery mode needs a whole-partition backup. It does not: `SYS:` is signed, read-only and kept as A/B copies, so recovery only has to bring the system back, never to store it. Five options were compared (partition image, restore from the ISO, a minimal Neo DOS recovery, snapshots in `ENV:`/`TEMP:`, reinstall from packages); the owner approved the minimal one on 3 December 2026 and extended it the same day: First Aid, the `ENVARC:` snapshot and restore from the ISO install run as one automatic ladder, step by step until the system starts, and each step can also be picked by hand; long or space-hungry options (partition image, local ISO copy) only with an explanation and consent to the space. Details, sizes, times and risks: [RECOVERY.md](RECOVERY.md) ([RECOVERY.sr.md](RECOVERY.sr.md)).

| Step | What |
| --- | --- |
| 504 | First Aid slot: signed, read-only, about 256 MB; made by the Installer; boot menu item; automatic restore ladder (ENVARC: snapshot, safe start, A/B, ISO, network) after 3 failed starts |
| 505 | Neo DOS: `FIRSTAID`/`PRVAPOMOC`, `SYSCHECK`, `SYSSWAP`, `RENEW FROM USB0:/NET:`, `RESCUE DOCS TO`, `ENV RESET`, `FIRSTAID AUTO`/`FIRSTAID STEP n` |
| 506 | First Aid window (green cross, Dijana), start menu icon, pull-down menu item, consent screens for the local ISO copy and the partition image, help SR and EN |
| 507 | Tests in QEMU (broken `SYS:`, broken settings, three failed starts, each ladder step) and a REAL-PC-TEST list |

About 4 person-months. The partition image of Time Traveller Rescue (step 364) stays as an advanced choice, off by default. Next free step number: 508.

## Steps 508, 509 and 1054 to 1058 planned: Intelligent Crunch, crunch.library after Amiga XPK (3 December 2026)

The owner asked for system compression where it pays plus a Crunch for the user, and named Amiga XPK as the ideal OS model. The system compresses what it writes itself (system image, Vremeplov backups, neopak installs, program data); the user crunches own files only by extension where it pays; copies to USB and network leave uncompressed unless the user chooses otherwise. Measured on 3 December 2026 on Linux x86-64 programs: LZMA2 with the x86 BCJ filter is 26% smaller than ZIP maximum, zstd -19 16%. UPX stays out of the system (no shared memory, breaks signing, antivirus alarms). Details: [CRUNCH.md](CRUNCH.md) ([CRUNCH.sr.md](CRUNCH.sr.md)).

| Step | What |
| --- | --- |
| 508 | `crunch.library` + ZSTD/LZ4F/LZMX sublibraries, mode 0-100, Neo FS layer (like XFH): transparent per-block compression, 64 KB trial, "incompressible" flag |
| 509 | Data classes: system (LZMA2+BCJ or zstd), Vremeplov (zstd --long + dedup), neopak (xz+BCJ), program data (zstd 1-3) |
| 1054 | User Crunch / Uncrunch: right click, Bar icon, File > Crunch pull-down item, savings in the Info window, extension list in `ENV:crunch` |
| 1055 | Going out uncompressed (USB, network, mail), option "Send crunched (.zst / .7z)" |
| 1056 | EXE/ELF policy: BCJ in the FS layer; `SHRK` (Shrinkler) or UPX only by hand for moving one program, off by default |
| 1057 | Neo DOS `CRUNCH` (METHOD=ZSTD MODE=80), `UNCRUNCH` (XFD style: Imploder, PowerPacker, XPK, Shrinkler, ZIP, 7Z, ZST), `CRUNCH INFO`, Dijana monthly report; optional Imploder colour flash (off); docs, tests, demo plan |
| 1058 | Optional, user only: JPG through JPEG XL lossless (~20% smaller, bit-exact back), WAV to FLAC |

About 10 person-months. Inspired by: XPK (Amiga, early 1990s), Turbo Imploder and PowerPacker (Amiga, late 1980s), V.42bis (1989), Stacker (MS-DOS, 1990), DoubleSpace (MS-DOS 6.0, 1993), CompactOS (Windows 10, 2015), zstd in Btrfs (Linux, 2017), Shrinkler (Amiga, 2014). Serbian angle: "Sabij" in the Serbian UI, `CRUNCH /GALAKSIJA` easter egg. Next free step number: 515.

## Fixes from the S-151 test (3 December 2026)

The owner's report on the Threadripper: GRAB and RECORD work, files land in
`TEMP:` as `.qoi`; `TEMP:` and `T:` typed alone, `TEMPHOURS` and `RESTART`
were unknown commands.

- `TEMP:` or `T:` alone goes to `RAM:` and lists `RAM:t/` (as typing a
  volume name does); `ASSIGN` lists the volumes and the names `TEMP:`, `T:`,
  `ENVARC:`. Inspired by: ASSIGN in AmigaDOS (Amiga, 1985).
- `TEMPHOURS` shows the hours, `TEMPHOURS <n>` keeps them in `ENVARC:`.
- `RESTART` (or `REBOOT`) in Neo DOS restarts the PC, as the Neo menu does;
  the kernel's call 43 takes the console handle too.
- `RECORD` after a take says how long it took and the real rate (kernel
  `grab::elapsed`, call 47 op 4), so a slow framebuffer shows.
- Test: the TEMP: boot types `t:`, `assign`, `temphours`, `temphours 2`; a
  boot types `restart` and the PC resets.

## Steps 148, 149 (rest) and 442: the look chooser, the QL gadgets and AVAIL the Amiga way (3 December 2026)

The owner's order, item 4, coded as the next milestone (*"code until the next milestone"*, 3 December 2026), with step 442 from group 1.

**Step 148, the look chooser.** Neo DOS `LOOKMENU` (also `LOOKS`, `IZGLED`) lists Neo Silver, ICE Look, ICE 8 and Roots; a number switches the desk at once and keeps the look in `ENVARC:look`, which the boot screen reads too. `A` asks at every start (`ENVARC:lookmenu on`), `N` never; Enter alone goes on. At start the chooser comes only when `lookmenu` is on, before the startup sequence, so a normal start does not wait (fully optional, as the roadmap says). The Neo menu has a new item *Look at start* (owner's rule: every new feature gets a menu item), which brings Neo DOS to the front and runs `LOOKMENU`. Since the looks now change on the fly (step 151), there is no need to restart. Inspired by: the session menu of Linux login screens (GDM, LightDM, 2000s), Early Startup Control (AmigaOS Kickstart 2.0, 1990).

**Step 149, the rest of the early ICE Look.**
- **ICE 8** (Q2): a fourth look with the Sinclair QL's MODE 8 colours: blue desk, cyan strips, magenta borders, yellow Bar, black ink on white paper. `SETENV look ice8` (also `ql8`, `mode8`), the chooser, Win+L, the Bar's look button and the Neo menu (order: Neo Silver, ICE Look, ICE 8, Roots). The boot screen uses the ICE colours for it. Inspired by: Sinclair QL MODE 8 (1984).
- **QL gadgets** (Q5): in both ICE looks the title strip carries flat square gadgets drawn the QL way: **Move** (four arrows, left; dragging the title moves), **Esc** (cross on a solid square), **Sleep** (zZ, to the Bar) and the screen box at the right, and a **Resize** corner mark at the bottom right. Same places and clicks as in every look. Inspired by: the QJump Pointer Environment's Move, Resize, Sleep and Esc (Sinclair QL, 1986).
- **RESET** (Q12): in the ICE looks a small square in the strip colour sits on the Bar left of Dijana; a click opens a QL information window *RESET: Restart, Shut down, Cancel*. Ctrl+Win+Neo stays as in every look. The optional *F1 Desk / F2 Neo DOS* start question is not done (off by default anyway). Inspired by: the reset button on the side of the Sinclair QL (1984).
- Not done: the **Neo QL font** stays in step 267, with the stipples and sounds.

**Step 442, `AVAIL` the Amiga way.** `AVAIL` now starts with one table: **VRAM** (the CHIP of today), **RAM** (the FAST) and **DISK** (`DH0:`), each with available, in use and maximum in MiB, then every volume as before. `AVAIL VRAM` (or `CHIP`, `FAST`, `DISK`) shows one row, `AVAIL FUN` adds a wink line (*Plenty of CHIP and FAST left, the Guru stays asleep.*). The kernel notes the first graphics card at boot (class 0x03) and its largest memory BAR, the part of the VRAM the processor can reach; kernel call 28 with `which = 7` (`HW_VIDEO`). Honest limit: on the Arc B580 without Resizable BAR this is 256 MiB, not the card's 12 GB; the whole card comes with its own driver (Neo RTG, steps 333 to 336). The screen in use is the boot loader's framebuffer. `MEM` keeps its GB and percent. Inspired by: AmigaDOS `AVAIL` (Commodore, 1985).

- Tests (QEMU): `LOOKMENU` picks ICE Look and saves it, `A` turns the chooser on; the next boot shows the ICE boot screen, asks first and takes ICE 8; `SETENV look ice8`; a mouse click on RESET in the ICE Look, then Restart, restarts the PC; `AVAIL`, `AVAIL VRAM`, `AVAIL FUN` (QEMU's VGA shows 16 MiB). The Neo menu test clicks one row higher for About (the new item).
- On the real PC: REAL-PC-TEST section 4o.
- Next in the owner's order: item 5 (RAD: level 3), then Cyrillic 372-373 and *Ја волим Србију* 590-597.


## Step 142: the first-steps tour (3 December 2026)

The owner's list of 29 November 2026 asked for an interactive tutorial at the
first start, from the Help menu too, through the desk, Neo DOS and the looks.
This is the first slice of step 366.

- At the first start (no `tour` setting in `ENVARC:`) Neo DOS asks the desk
  for the tour: the Welcome window comes to the front with page 1 of 5 (the
  desk, the Neo menu, Neo DOS, the looks, Dijana and Help), Serbian above,
  English below, five dots for the page.
- Each page has **Pokaži mi · Show me** (Dijana points at the window, the Neo
  menu opens, Neo DOS types `VER`, the next look comes on, the Help page
  opens), **Preskoči · Skip** and **Dalje · Next** (**Gotovo · Done** on the
  last page). It never clicks for you.
- Skip or Done has Neo DOS type `TOUR DONE` (on a fresh line): `tour=done` is
  kept in `ENVARC:`, so the tour does not open at the next start. On a PC
  where DH0: is in memory it comes again after a restart, as every setting.
- Again any time: **Help** (first line, *TOUR Prvi koraci · First steps*),
  **Neo menu › Prvi koraci · First steps** (a new menu item, the owner's rule
  of 3 December 2026), and `TOUR` in Neo DOS; `TOUR AGAIN` brings it back at
  the next start. Settings comes later (no Settings program yet).
- Kernel: none. Display service: tag 14 `TOUR` (`neo_rt::start_tour`).
- Inspired by: the Guided Tour disks (Macintosh, 1984), AmigaGuide (Amiga,
  1992).
- Test: a boot clicks Next and Skip with the mouse only; Neo DOS then says
  `Saved tour=done to ENVARC:`, `ENVARC` lists it, `TOUR AGAIN` and `TOUR`
  answer. The kernel's window test clicks About in the ten-item menu.
- About 80 hours.

## Step 143: the pointer, white with a black edge (3 December 2026)

The first slice of steps 370 and 371 (pointer per look, sizes, editor).

- The arrow and the size arrow are white with a black edge in every look.
  Before, the inside took the look's page colour (the Roots look's sand), so
  it looked different in each look; on the ICE Look's black desk the white
  inside carries it, on white pages the black edge.
- Inspired by: the Amiga Workbench pointer and its editor (Amiga, 1985).
- Test: the Roots boot moves the mouse one pixel and `GRAB DH0`; the picture
  has a black edge and a white inside where the pointer is.
- Next for the pointer: 2x and 3x sizes for large screens and a pointer per
  look (steps 370 and 371).
- About 20 hours.

## Step 145: Grey Office and Clear Grey, a small preview (3 December 2026)

A slice of steps 316 and 319 (group 4), so the owner can see both looks on
the Threadripper now; their demos and videos come at a milestone.

- **Grey Office** (after Windows NT 4.0 and 2000, docs/THEMES.md N1 and N2):
  a silver-grey face with raised two-pixel 3D edges, square corners, a navy
  title bar with white words, the teal desk, navy selection. No gloss.
- **Clear Grey** (after MATE and GNOME 2 with Clearlooks, E1): light grey
  faces, a green-grey selection, a calm green desk.
- They join the round of looks: Win+L (Win+L), the look button on the Bar and
  Neo menu › Look go Neo Silver › ICE › ICE 8 › Roots › Grey Office › Clear
  Grey; the look chooser (`LOOKMENU`, step 148) offers them as 5 and 6. The
  boot screen shows them in Neo Silver's colours for now.
  `SETENV look office` (or `grey`, `nt`, `sivakancelarija`) and `SETENV look mate`
  (or `clear`, `cistosivo`); `SETENV SAVE` keeps it. The tour's looks page
  names all six.
- The palette record gained the title bar's colour and words and a bevel
  switch (the first pieces of the theme file of step 224); the other looks
  draw as before.
- Serbian angle: the Serbian names *Siva kancelarija* and *Čisto sivo* (as in
  THEMES.sr.md); offices and schools in Serbia ran NT 4.0 and 2000 for years.
- Pictures: [Grey Office](img/look-grey-office.png), [Clear Grey](img/look-clear-grey.png).
- Inspired by: Windows NT 4.0 (Microsoft, 1996), Windows 2000 (Microsoft,
  2000), Clearlooks (GNOME 2.12, 2005), MATE Desktop (from 2011).
- Not yet: the one-column menu with cascades (N4), access letters (N5), the
  two panels and three menus (E2, E3), GTK and Qt themes (E4): steps 316
  and 319.
- Test: the look boot types `SETENV look office` and `SETENV look mate`.
- About 60 hours.

## Step 146: sound, the first slice (3 December 2026)

The first slice of Sonic Weapon: an Intel High Definition Audio controller
(PCI class 04/03), the sound of most PCs, the Threadripper's WRX80 board too.

- Kernel `hda.rs` (x86_64): resets the controller, starts the command and
  response rings (CORB and RIRB, polled), asks every codec for its audio
  function group and widgets, and finds the way out by itself: an output pin
  that is connected (line out first, then speaker, then headphones), and the
  converter (DAC) behind it through mixers and selectors. It powers the path,
  picks its connections, opens its amplifiers at 0 dB, turns the pin's output
  and external amplifier (EAPD) on, and sets 48 kHz, 16 bits, stereo.
- One output stream plays a one-second buffer through two buffer
  descriptors and is stopped after the sound's time.
- Boot log: `Sound: HD Audio controller 8086:2668, codec 1af4:0012.` and
  `Sound out: line out (pin 0x3) <- 0x2 (converter), 48 kHz, 16 bits,
  stereo.` (QEMU's numbers; a PC shows its own).
- Neo DOS: `SOUND` (or `AUDIO`) shows the controller, the codecs and the way
  out; `SOUND TEST` plays Neo's chime, A (440 Hz) then E (660 Hz), 0.3 s
  each, a soft triangle wave that fades in and out. Hardware call kinds 8
  (`HW_SOUND`) and 9 (`HW_CHIME`), console only.
- ARM: no sound yet (the Raspberry Pi 5 has no HD Audio; it comes with the
  ARM tester).
- Not yet: interrupts, more streams at once, volume, recording, a sound
  service in user mode, ALSA in the Linux box, PipeWire, the theme sounds
  (steps 609 and 610 can start now), the Gramophone's sound, USB sound.
- Inspired by: AHI (Amiga, 1996), ALSA (Linux, 1998), the Intel High
  Definition Audio specification (2004).
- Test: a boot with QEMU's `intel-hda` and `hda-output` writes the sound to a
  WAV file; the test finds a tone of about 440 Hz lasting about 0.6 s.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4p.
- Hardware call kinds 8 and 9 (7 is `HW_VIDEO`, step 442).
- About 200 hours.

## RAD: level 3: RAD: survives a restart Neo starts itself (3 December 2026)

Queue item 5 ([RAD.md](RAD.md), *Level 3 as built*).

- Kernel `radkeep.rs` (x86_64): a window of up to 64 MiB at the same address
  on every boot (top of the RAM below 1 GiB, minus 32 MiB for the boot
  loader). At Neo's own restart (`arch::reset`, so the Neo menu, `RESTART`,
  Ctrl+Alt+Del and Shift+Alt+Alt alike) the files of `RAD:` go there with
  their names, times and CRC-32s, then a header (`NEORAD3`, version, files,
  length, CRC-32), then `WBINVD`. Only the frames the files need are taken,
  and only then; between restarts the window is free memory.
- At boot, before the frame allocator hands out anything, a copy is set
  aside (`FrameAllocator::claim`); once the page tables are up it goes back
  into `RAD:` with each file's checksum checked, the mark is wiped and the
  frames are given back (`release`).
- The restart path never waits: `SpinLock::try_lock` (new) for `RAD:` and the
  frame allocator; if busy, it says so and restarts anyway.
- Log lines: `RAD: kept 2 files (9 bytes) for the restart.` and
  `RAD: came back after the restart: 2 files, 9 bytes.`; honest lines for a
  damaged copy, damaged files, a copy under the loader's data, files that did
  not fit.
- Test: a boot without `-no-reboot` writes two files to `RAD:`, restarts,
  finds both, deletes one (it goes to RAD:'s own Bin), restarts again and finds the file and the Bin.
- ENVARC: on RAD: (Neo DOS): when DH0: is in memory (no Neo disk, the ISO's
  case), `SETENV SAVE` and `UNSETENV SAVE` also write and remove
  `RAD:envarc/<name>`; at start they go back into `DH0:envarc/` before ENV:
  is loaded, and the kernel's boot screen reads `envarc/look` from `RAD:`
  when the disk has none. The owner's report of 30.11.2026 (GETENV after a
  restart said "not set") is answered for restarts Neo starts.
- Boot from RAD:: `RAD:s/startup-sequence` runs at start, after DH0:'s.
- Tests: the same restart boot with a disk that is not a Neo disk (DH0: in
  memory): a setting and the Roots look come back, the boot screen is Roots,
  RAD:'s startup sequence runs.
- Not yet: ARM (no restart there yet), Private files, booting a kernel image
  from `RAD:`, a UEFI CI boot.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4q (does the WRX80 keep RAM on
  a warm reset?).
- Inspired by: RAD:, the recoverable RAM disk (Amiga, AmigaOS 1.3, 1988).
- About 90 hours for level 3, 40 for ENVARC: on RAD: and boot from RAD:.

## Step 374: Serbian Cyrillic on the keyboard, in the font and in Neo DOS (3 December 2026)

Queue item 6, first part ([SRBIJA-THEME.md](SRBIJA-THEME.md)).

- The Serbian Cyrillic layout (љ њ е р т з у и о п ш ђ, а с д ф г х ј к л ч ћ
  ж, ѕ џ ц в б н м) is no longer hidden: Alt+Shift goes US > SR > СР > US,
  and a click on the Bar's box does the same (`CYRILLIC_SHOWN`,
  `LAYOUTS_SHOWN = 3`).
- Neo DOS showed every byte above 127 as a dot in `TYPE`, `HEAD`, `TAIL`
  and `SORT`; it now shows UTF-8 letters as they are (Cyrillic and
  č alike) and only control characters and broken bytes as dots. `TYPE`
  reads a letter cut at the end of a block again with the next block.
  `HEXDUMP` keeps its byte column.
- Font check: the Neo bitmap font has all 30 Serbian Cyrillic letters (and
  ѕ), upright; a screenshot of `Ја волим Србију` in the terminal looks right.
  Italic Serbian forms (б, г, д, п, т) need the OFL font with `locl SRB`,
  which comes with the theme kit (1051-1043) and *Ја волим Србију* (590-597).
- Tests: the Bar self-test clicks through Cyrillic and back; a boot types
  `ECHO Здраво, Србијо!`, writes `ram:ћирилица.txt` and reads it with `TYPE`
  and `HEAD`.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4r.
- Next: 372 (language next to the clock, Cyrillic as a choice at first
  start), 373 (Neo DOS in two languages).
- Inspired by: the Serbian Cyrillic layout (Windows, 1990s; Linux xkb rs).
- About 50 hours.

## Step 372: the desk's language, next to the clock (3 December 2026)

Queue item 6, second part.

- Four choices: Serbian and English side by side (as before, the default),
  English, Serbian in Latin, Serbian in Cyrillic. A click on the Bar's time
  goes to the next one, as does the new Neo menu item *Jezik · Language*
  (it names the one it goes to; the menu has 11 items, Language after Look
  at start). Dijana says the new one.
- Every word on the desk is a pair (Serbian, English); the Cyrillic is made
  from the Serbian Latin by transliteration (lj, nj, dž are one letter),
  leaving commands and names in capitals, words with q, w, x or y, numbers,
  keys and files as they are (`user/display/src/lang.rs`). Window titles,
  the Neo menu, the tour, Help, the tiles, the Bar's Welcome button and
  Dijana's bubble follow it; in one language the tour shows only its lines
  and Dijana one line.
- Kept: the desk types `SETENV SAVE lang en|sr|cyr|both` into Neo DOS,
  which keeps it in ENVARC: and sends it to the desk at every start
  (message `LANGUAGE`, tag 15). `SETENV lang ...` switches at once. The
  boot screen takes Serbian lines for `sr` and `cyr`.
- Not yet (373 came next, below): Neo DOS's own messages in Serbian, the boot screen's
  lines in Cyrillic, the Welcome page's body text.
- Test: `SETENV lang sr`, then a click on the time: Cyrillic, saved.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4r, points 5 and 6.
- Inspired by: Locale (AmigaOS 2.1, 1992), the language bar next to the
  clock (Windows 2000), Serbian's two scripts on equal terms.
- About 90 hours.

## The Win key alone opens the Neo menu (3 December 2026, queue item 8b)

- The owner's wish after the S-152 test: the Win key pressed and let go
  with nothing else opens the Neo menu, as the Start menu does on a PC; a
  second tap closes it. Win with another key (Win+L, Win+Tab) works as
  before.
- `neo-keys`: the tap types `NEO_TAP` (0x1E) with Neo held, in every
  keyboard driver (PS/2, USB, virtio); the kernel hands it to the desk as a
  desk key; the display opens or closes the menu.
- Test: the keyboard self-test taps Win after its other keys and finds
  0x1E (no desk there, so it reaches the console).
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4r point 7.
- Inspired by: the Windows key and the Start menu (Windows 95, 1995).
- About 20 hours.

## Fixes from the S-151b test (3 December 2026)

The owner's test of ISO `S-151b_66b7f33` (list 4k): GRAB, smooth desk while
recording, TEMP, TEMP CLEAN and TEMPHOURS work. Fixed in one PR:

| # | Found | Fix |
| --- | --- | --- |
| 5 | `RECORD 10 10` gave 10 pictures in 10 s, not about 100 | Pictures are read from the display service's back buffer in RAM (kernel `display::back`, noted when the service makes it), with the pointer's arrow laid on; reading video memory back took about a second a picture. The take now ends after the seconds asked for and skips pictures a slow PC is late for. |
| 4 | No `They took ...` line after 20 s | It is shown when the take has ended; at one picture a second the 100 pictures of `RECORD 20` were still being taken. With fix 5 the take ends on time and the line shows. |
| 2 | `grab-001.qoi` is 65 KB, list said 100 to 300 KB | 65 KB is right (flat colours pack well in QOI); the docs and list now say 50 to 150 KB. |
| 9 | `TYPE T:nista` said `No such file` | Right answer (no such file); `T:` was already `RAM:t/`. Neo DOS now adds `(TEMP: and T: are both RAM:t/...)` and the list says what to expect. |

Retest: REAL-PC-TEST section 4m. Tested in QEMU: `RECORD 5 10` gave 50
pictures in 4.9 s, `RECORD STOP` stops, the grab came from the back buffer.

### Popravke posle testa S-151b (SR)

Vojinov test ISO-a `S-151b_66b7f33`: 5) `RECORD 10 10` sada daje oko 100
slika jer se slike čitaju iz RAM-a, ne iz video memorije, a snimak traje
koliko je traženo; 4) red `They took ...` se pojavljuje kad snimak završi,
što sada biva na vreme; 2) 65 KB je ispravna veličina, dokumentacija kaže 50
do 150 KB; 9) `T:` je već bio `RAM:t/`, sada Neo DOS to i kaže. Ponovni test:
REAL-PC-TEST odeljak 4m.

## Step 373: Neo DOS in Serbian, Latin or Cyrillic (3 December 2026)

Queue item 6, last part; Cyrillic (372 to 374) is done.

- Neo DOS follows `ENV:lang`, the desk's language: `sr` Serbian in Latin,
  `cyr` Serbian in Cyrillic, `en` and `both` English (one language fits a
  terminal line).
- In Serbian: `HELP` (all 19 parts), *no such file*, *unknown command*
  and *Did you mean*, *Wrote* and *Copied*, `DIR`'s count, `SETENV SAVE`'s
  *Saved*, the language line, `ENV:` at start and `ENDCLI`'s goodbye.
- The transliteration moved into `neo-rt` (`neo_rt::lang`), shared by the
  desk and Neo DOS; keys keep their printed names (Home, Esc, Shift) and
  words with `*`, `|` or `$` stay Latin.
- `HELP` wraps by letters, not bytes, so Cyrillic lines are as wide as
  Latin ones.
- Not yet: the rarer messages, the programs' own words, the boot screen in
  Cyrillic.
- Test: `SETENV lang sr`, `TYPE nema.txt`, `SETENV lang cyr`, `TYPE
  nema.txt`, `HELP`, `ENDCLI`: Serbian, then Cyrillic lines.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4r point 8.
- Inspired by: Locale and its catalogs (AmigaOS 2.1, 1992), `LANG` in Unix
  shells (POSIX, 1988).
- About 70 hours.

## Step 613: the right-click menu, first part (3 December 2026)

Queue item 10 (the owner: "enter them and code them, without fail").

| Right click on | Menu |
| --- | --- |
| the desk, a tile or the Bar | Neo DOS, Look (the next one), Language (the next one), Help, About: the Neo menu's own items |
| a window's title bar, the Welcome window, or a window's button on the Bar | To the front, To the Bar, Close (Close does what the X does: Neo DOS goes to the Bar, a program is asked to close) |
| inside a program's window | the program's, as before (it adds its own entries later) |

- The Menu key and Shift+F10 open the menu where the pointer is; a second
  press closes it. `neo-keys` types `MENU_TAP` (0x1F) with Neo held, the
  kernel hands it to the desk (USB usage 0x65 and PS/2 E0 5D are the Menu
  key).
- The menu stays on the desk and above the Bar; a click outside closes it.
  Words follow the desk's language (SR · EN, EN, SR, СР).
- Not yet: entries from Cabinet (Open, Info, Crunch, Mount, Convert to,
  Translate), from programs, and from steps 215, 290 and 510; they hang on
  this menu when those come.
- Test: a right click on the Bar, then Jezik: English; Shift+F10, then
  Jezik: Serbian (Latin), both kept by Neo DOS.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4s.
- Inspired by: Workbench's right mouse button menus (Amiga, 1985), the
  context menu (Windows 95, 1995), the Services menu (NeXTSTEP, 1989).
- About 120 hours.

## Step 614: the menu bar at the top, first part (3 December 2026)

Queue item 11 (the owner: "Da li cemo imati amiga/mek meni gore?").

| Menu | Items |
| --- | --- |
| Neo | Neo DOS, About, Restart, Shut down |
| Prozor · Window | To the front, To the Bar, Close (the front window) |
| Izgled · View | Look, Look at start, Language, Backdrop, Gramophone, Menu bar off |
| Pomoć · Help | Help, First steps |

- A click on a title pulls its menu down (a second click puts it back); a
  click on an item does it. The Amiga way: hold the right button on the
  bar, move along the titles and down to an item, let go.
- On the right the front window's name, as the Amiga's screen title.
- Windows stay under the bar when dragged; a double click on a title fills
  the desk below it.
- `SETENV SAVE menubar off` (or *Menu bar off* in View, or the desk's
  right-click menu) keeps the Bar alone; `on` brings it back. The desk's
  right-click menu has a sixth item for it.
- Every item is one the Neo menu already has: the pull-down rule of 3
  December 2026 lands here, and new features add their item to these menus.
- Not yet: programs' own menus (File, Edit) sent to the bar, keyboard
  shortcuts shown in the menus, Dijana's corner on the left.
- Test: a click on Izgled, then Jezik: English; `SETENV menubar off`.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4t.
- Inspired by: the Workbench screen title bar menus (Amiga, 1985), the
  Macintosh menu bar (1984), GEM (Atari ST, 1985).
- About 150 hours.

## Steps 590 to 596, first part: the look *Ја волим Србију* (4 December 2026)

Queue item 6b ([SRBIJA-THEME.md](SRBIJA-THEME.md)).

| Step | Done now |
| --- | --- |
| 590 | Look number 6 (`SETENV look srbija`, LOOKMENU 7, Win+L after Clear Grey); the desk draws in Cyrillic while it is on, and the chosen language comes back when it goes; Neo DOS answers in Cyrillic in it |
| 591 | Palette: cream linen windows, walnut title bars with cream words, red accent, green Šumadija desk; the red and white woven border (our own pattern) under title bars and on the Bar |
| 594 (part) | Neo DOS prompt `BOOT: Бре>`; Cyrillic command names `ДИР`, `ПОМОЋ`, `ТИП`, `ИЗГЛЕД`, `КРАЈ`, `ВЕР`, `ДАТУМ`, `РЕЧНИК`, `БРЕ`, `РЕСТАРТ` |
| 596 (part) | `RECNIK` (`РЕЧНИК`, `DICTIONARY`) [word]: the eight accepted words, in Cyrillic, Serbian Latin or with the English meaning; a word typed without č, ć, š, ž is found; `BRE` answers with a short line |

- The transliteration keeps "E," at the start of a sentence Serbian; a single capital alone (a key, `T:`) stays Latin.
- Still to come: backdrops and *Feast* (592), Dijana's costume and Čika Bre (593), the spit and the boot lines (594), sounds and Kolo (595), `RECNIK DODAJ` and the word of the day (596), the Neo menu's Речник item (597).
- Test: `SETENV look srbija`, `RECNIK komsibut`, `BRE`, `ДИР`, `SETENV look silver`.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4u.
- Inspired by: Serbian ćilim weaving and Sunday lunch in Šumadija; Vuk's *Srpski rječnik* (1818); Srbovanje and Vukajlija (idea only, nothing copied).
- About 180 hours.

## Steps 592 and 593: backdrops, the *Feast* and Čika Bre (4 December 2026)

Queue item 6b ([SRBIJA-THEME.md](SRBIJA-THEME.md)), second part.

| Step | Done now |
| --- | --- |
| 592 | Three backdrops of our own for the look: *Šumadija* (hills, plum trees, a house with a red roof), *Ručak u dvorištu* (the long table with its cloth, guests and the *Feast* on the spit before it), *Vašar* (dusk, strings of lights, striped stalls and a wheel). The Neo menu's Backdrop item (and View in the menu bar) goes through them; `SETENV pozadina sumadija / dvoriste / vasar` picks one. *Feast*: `SETENV gozba prase` (piglet), `jagnje` (lamb) or `gibanica` (gibanica and proja, for those who eat no meat or pork) |
| 593 | Dijana wears a red headscarf with white dots while the look is on, and it moves with her. Čika Bre, our own character (šajkača, moustache, brown gunj, red belt, opanci), stands on the Bar left of Dijana and raises his šajkača for three seconds each time the look comes; `SETENV cikabre ne` lets him rest, `da` brings him back |

- `SETENV SAVE` keeps each of them in ENVARC:.
- Test: `SETENV look srbija`, `SETENV gozba jagnje`, `SETENV pozadina vasar`, `SETENV cikabre ne`; the answers come in Cyrillic (Гозба: јагње).
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4v.
- Still to come: the spit progress bar and the boot lines (594), sounds and Kolo (595), `RECNIK DODAJ` and the word of the day (596), the Neo menu's Речник item and help pages (597).
- Inspired by: Sunday lunch and the village fair (vašar) in Šumadija; Paja Jovanović's village scenes (idea only); Clippy-style desk guests (Microsoft Office, 1997) for Čika Bre, made our own.
- About 140 hours.

## Step 594: the spit bar and the boot screen of *Ја волим Србију* (4 December 2026)

Queue item 6b ([SRBIJA-THEME.md](SRBIJA-THEME.md)), third part.

| Part | Done now |
| --- | --- |
| Spit bar (T4) | In the look, the Meter's CPU and RAM bars are a spit: embers burn along the part that is done, and the piglet sits where it ends, more golden as the part grows |
| Boot screen | `SETENV SAVE look srbija` (or `neo.look=srbija`) gives the boot screen its own colours: walnut to Šumadija green, cream name, red and white rules |
| Boot line (T11) | Picked by the clock, in Cyrillic: „Полако, бре.”, „Само да проври кафа.”, „Стиже, стиже.”; Dijana says one of three lines of her own (Чика Бре окреће ражањ...). `BOOTLOG` shows them in Latin letters |

- The serial log and `BOOTLOG` now write Serbian Cyrillic in Latin letters (Vuk's alphabet), so any Cyrillic line stays readable there.
- Test: a boot with `neo.look=srbija` expects `Boot screen: Ja volim Srbiju.` and Dijana's line.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4w.
- Not yet: the busy pointer as a small turning spit (with the pointer work of the theme kit), the spit in programs' own progress bars (Neo Kit ProgressBar, steps 436 and 437).
- Inspired by: Sunday spit roasts in Šumadija; the Windows 95 start-up screen (1995) and AmigaOS version lines (1985) for the boot line.
- About 90 hours.

## Step 596: your own words in the dictionary and the word of the day (4 December 2026)

Queue item 6b ([SRBIJA-THEME.md](SRBIJA-THEME.md)), fourth part.

| Command | What it does |
| --- | --- |
| `RECNIK DODAJ reč = značenje` (`RECNIK ADD`, `РЕЧНИК ДОДАЈ`) | Adds your own word to `DH0:s/recnik` (one `word=meaning` a line, up to 4 KB); a word already there is refused |
| `RECNIK DANA` (`RECNIK TODAY`) | The word of the day: the same all day, another tomorrow, from ours and yours |
| `RECNIK LISTA` (`RECNIK LIST`) | All the words, ours first, then yours, and how many |
| `RECNIK reč` | Finds yours too, in Latin, without the marks or in Cyrillic |

- In the look *Ја волим Србију*, Neo DOS greets with the word of the day at start (`Реч дана: ...`).
- The file is kept over a restart; with DH0: in memory a copy goes to RAD:, like ENVARC:.
- Test: two boots on a fresh disk: `RECNIK DODAJ zmajkafa = ...`, `RECNIK LISTA`, `SETENV SAVE look srbija`; after the restart the word of the day and `RECNIK zmajkafa` in Cyrillic.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4x.
- Still to come: the dictionary window on the desk and the Neo menu's Речник item (597).
- Inspired by: Vuk's *Srpski rječnik* (1818), word-of-the-day calendars, Unix `fortune` (1979).
- About 60 hours.

## Step 597, first part: Rečnik in the menu bar (4 December 2026)

Queue item 6b ([SRBIJA-THEME.md](SRBIJA-THEME.md)), fifth part.

| Part | Done now |
| --- | --- |
| Pull-down item | Help (Pomoć, Помоћ) in the menu bar has a third item, **Rečnik · Dictionary**: it brings Neo DOS to the front and types `RECNIK DANA`; Dijana says the word of the day waits there (the pull-down rule of 3 December 2026) |
| Look chooser | `LOOKMENU` item 7 and Win+L already reach the look (step 590); View › Look goes through it too |
| Help | Neo DOS `HELP` names `RECNIK DODAJ`, `RECNIK LISTA` and `RECNIK DANA` |

- Test: a click on Help, then Rečnik; Neo DOS shows `Word of the day: ...`.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4y.
- Still to come in 597: a dictionary window of its own on the desk, the Neo DOS lines still in English in the look (*Type HELP*, *in ENV: until restart*) said in Serbian, the tone check, the HTML demo and video plan at the next milestone.
- About 30 hours.

## Step 595: the sounds and *Коло* (4 December 2026)

Queue item 6b ([SRBIJA-THEME.md](SRBIJA-THEME.md)), sixth part.

| Part | Done now |
| --- | --- |
| Sounds (T6) | Our own, made from notes in the kernel (no recordings): `SOUND FRULA` a frula phrase D E F# A F# E D (0.95 s), `SOUND KUCANJE` two knocks on wood, `SOUND TRUBA` a brass stab G then D. HD Audio only, like `SOUND TEST`; ARM says sound comes later |
| Frula at start | In the look Neo DOS plays the frula when it starts (after the word of the day); `SETENV SAVE zvuk off` keeps it quiet |
| *Коло* (T9) | The look's screen saver: after 5 minutes without the pointer or typing, dancers in red and white hold hands in a ring under the night sky, their feet on the beat; one more joins every half minute (up to 20) and the ring grows. The pointer or a key brings the desk back. `SETENV kolo 10` (minutes), `30s`, `off` |

- The chime now comes from the same note tables (`hda::Tune`), so new sounds are one table each.
- Test: `SOUND FRULA`, `KUCANJE`, `TRUBA` into a WAV file (the frula starts on D, 1175 Hz); `SETENV kolo 30s` answers in Cyrillic.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4z.
- Not yet: the knock for Dijana's notifications and the truba for errors on the desk (they need sound from the display service, a later step), program skins (T2).
- Inspired by: the kolo dance of Serbia (UNESCO list, 2017), the frula, Guča trumpets; After Dark (Mac, 1989) for a screen saver that is a little show.
- About 110 hours.

## Steps 419 to 421: BENCH against reference machines (4 December 2026)

Queue item 7 ([SYSINFO-BENCH.md](SYSINFO-BENCH.md)).

| Step | Done now |
| --- | --- |
| 419 | Processor tests after the memory tests: integer (Dhrystone-like) and float (software until the FPU profile) on one processor; the integer work on every processor as kernel jobs (`fortress/src/bench.rs`, hardware call 13) |
| 420 | Reference table (QEMU measured; Pi 5, Zen 2, Intel 10th gen estimated), speed against a Pi 5 and a word on each line, the Neo mark (geometric mean in fixed point, no FPU needed) against each reference, a verdict with a Yugo touch |
| 421 | `BENCH SAVE`: anonymous `bench-result.txt` (format 1) on DH0: or RAM:; `bench-results/` in the repo with a how-to SR/EN and the QEMU file |

- `BENCH` alone keeps its old lines (memory MB/s and the memory score) and adds the new ones; `BENCH SAVE` (or `SACUVAJ`) also writes the file.
- Test: the existing BENCH boot checks the new columns, the processor lines and the verdict; a new boot with 2 processors runs `BENCH SAVE` and reads the file back.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4aa. On the owner's Threadripper this is the first measured Zen 2 line.
- Inspired by: SysInfo by Nic Wilson (Amiga, 1990s), AIBB (Amiga), sysbench (Linux, 2004), Geekbench browser (2007).
- About 140 hours.

## Step 422: the Neo SysInfo window (4 December 2026)

Queue item 7 ([SYSINFO-BENCH.md](SYSINFO-BENCH.md)).

| Part | Done now |
| --- | --- |
| Window | A page of the Welcome window (follows the look): processor, machine line, bars for this PC and the four references in Pi 5 units |
| Opens | By itself when `BENCH` ends (display message 23, `SYSINFO`: cores and four marks), or from Neo › Neo SysInfo in the menu bar |
| No results yet | The menu item types `BENCH` into Neo DOS; the window follows when it ends |

- Pull-down rule: the Neo menu got *Neo SysInfo* (after About), and BENCH stays a Neo DOS command.
- Test: a boot clicks Neo › Neo SysInfo with the mouse and checks that BENCH ran to its verdict.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ab.
- Inspired by: SysInfo by Nic Wilson (Amiga, 1990s), its bar chart against the Amiga models.
- About 90 hours.

## Step 423: BENCH STANDARD, the work of sysbench (4 December 2026)

Queue item 7 ([SYSINFO-BENCH.md](SYSINFO-BENCH.md)).

| Test | Done now |
| --- | --- |
| cpu | primes to 10000 per event, on one processor and on all (kernel, hardware call 14, `fortress/src/bench.rs`) |
| memory | 1 KiB block, write and read, MiB/s |
| threads | messages through a port, events a second (Neo's nearest to sysbench threads) |
| fileio | 128 KiB on RAM:, sequential write and read |

- Every line names the Linux command that measures the same, so a PC can be compared under Neo and under Linux.
- Test: the BENCH SAVE boot (2 processors) also runs `BENCH STANDARD` and checks every line.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ac.
- Inspired by: sysbench by Alexey Kopytov (Linux, 2004).
- About 80 hours.

## Step 424: Help line and demo; queue item 7 done (4 December 2026)

| Part | Done now |
| --- | --- |
| Help window | a ninth line, BENCH (Speed, SysInfo), runs BENCH with a click |
| Demo | `docs/html/en/demo/neo-sysinfo.html` and `docs/html/sr/demo/neo-sysinfo.html`, on the demos pages |
| Docs | SYSINFO-BENCH SR/EN step by step, REAL-PC-TEST 4aa to 4ac |

- Queue item 7 (Neo SysInfo, a comparable BENCH, steps 419 to 424) is done. Next in the queue: item 8, the test list merged with the ISO.
- About 40 hours.

## S-153 report on the Threadripper: sound and the tour line (4 December 2026)

The owner's photos of ISO S-153 on the WRX80 (4 December 2026).

| Seen | Fixed now |
| --- | --- |
| `SOUND`: "the HD Audio controller is not usable: no codec answered" | The wait for codecs after the link reset was counted in loop rounds, about 40 microseconds on a fast Zen 2 instead of the 521 the HD Audio spec asks for. Every round now takes at least a microsecond (I/O port 0x80), the first millisecond is waited in full, then up to 50 ms for the codecs; old "codec here" bits are cleared first. When no controller works, `SOUND` names each one (`1022:1487 …; 8086:…`), since the board's Realtek and the Arc B580's HDMI audio are both HD Audio |
| `TOUR DONE` answered in English in the Serbian and Cyrillic languages | The three TOUR lines are in SR, Cyrillic and EN |

- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4p points 7 to 9 again (SOUND, SOUND TEST, BOOTLOG sound).
- About 30 hours.

## Fixes from the S-154 test (4 December 2026)

The owner's Threadripper test of ISO S-154 (photos in the project thread).

| Report | Cause | Fix |
| --- | --- | --- |
| `SOUND`: *no codec answered* | after the controller left reset the kernel counted 2 000 bare spins (a few microseconds on a Zen 2) instead of waiting the 521 µs the codecs need; AMD's controller also needs snooping switched on | waits in real microseconds (port 0x80), then until STATESTS shows a codec (up to 100 ms); AMD/ATI snoop bit (PCI 0x42), Intel TCSEL and no-snoop as Linux; CORB/RIRB lines flushed; a codec that did not answer is tried again with longer waits; the response ring is read entry by entry (unsolicited jack answers skipped) |
| only one jack | the kernel opened one pin | every analog pin with a converter plays at once: rear green line out, speaker, front headphones (up to four ways); `SOUND` lists each with its codec and pin, the codec's name (Realtek ALC1220 ...) and the codec mask; a second controller (the Arc's HDMI) is listed as *not used* |
| `BOOTLOG sound` lowercase | works (the photo shows *1 line with "sound"*); the line it found was the sound error itself | nothing to fix; the log lines are now 256 characters long in BOOTLOG (they were cut at 160) |
| `BOOTLOG rad`: 0 lines | with no copy in memory the kernel wrote nothing | every start now writes a RAD: line; after a restart on a PC that clears its memory: *RAD: nothing came back: a cold start, or this PC clears its memory on a restart (ECC memory and many firmwares do)* |
| RAD: empty after the restart, the tour back each time | the WRX80 with registered ECC memory most likely clears RAM at every reset (ECC init); ENVARC: on an ISO lives in RAD:, so it goes too | explained in the boot log; a real fix is a writable DH0: (USB stick or disk), planned with the installer |
| third GRUB entry, then a frozen mouse | GRUB read keys from the serial port too; a serial port with nothing on it can read noise as keys and pick another entry. The self-test entry then halted on a real PC | GRUB takes keys from the keyboard only; the self-test entry says *for developers; restarts after* and restarts the PC 15 seconds after the self-test |
| Ctrl+Alt+Del did nothing | works in QEMU on a USB keyboard; the owner's keyboard is not known yet | every Ctrl+Alt+key is written to the boot log (`BOOTLOG keys`), so a photo shows what the Del key sends |
| double click on a Bar button hid and showed the window | the first click minimized it, the second brought it back | a double click on a Bar button works as one on the title bar: the window is in front and fills the desk, or goes back to its size |

- Tests: SOUND with QEMU's codec (codec 0), and by hand with two codecs (duplex + output) on an ICH9 controller: both found, both ways opened.
- About 120 hours.

## Step 615: the language button, and the date on the clock (4 December 2026)

The owner (S-154 test): *the language is hidden behind the clock; a click on the clock should give the time or the clock, and the language its own option, in the pull-down menu and elsewhere, with one click.*

| Place | Now |
| --- | --- |
| Bar | a language button left of Dijana: **S·E** (both), **ENG**, **SRP**, **СРП**; one click, the next language |
| Bar's time | a click: Dijana says the day, the date and the time (*Petak, 4. decembar 2026, 17:02 (UTC)*) |
| Neo menu, View pull-down, right-click menu | *Jezik · Language*, as before |

- Inspired by: the language bar of Windows XP (2001), the input menu of Mac OS X (2001).
- Serbian angle: the button says СРП in Cyrillic, both scripts alike.
- Test: the language boot clicks the new button (Serbian Latin to Cyrillic).
- About 40 hours.

## Steps 425 to 428: eye candy, first part (4 December 2026)

Queue item 9 ([EYE-CANDY.md](EYE-CANDY.md)), the part the processor draws on today's framebuffer (class 0).

| Step | Done now |
| --- | --- |
| 425 engine | an ease-out curve for every movement, the 200 ms limit of Calm, *reduced motion* (a move is just done), a cost per effect (`user/display/src/effects.rs`) |
| 426 profiles | Off, Calm (default), Full, Custom; `EFFECTS` in Neo DOS (OFF, CALM, FULL, CUSTOM, ADD, REMOVE, REDUCED, LIST), kept in `ENVARC:effects`; **Win+E** all off and back; Neo menu (first row) and View › Effects |
| 427 class | class 0 now (no graphics driver); `EFFECTS` names the card and the class it gets with its driver (Intel Arc B580: class 3) |
| 428 class 0 subset | close shrink (E2) and slide into the Bar (E3) eased; **snap** (E10): drag a window to the left or right edge for a half, to the top for the whole desk, with a preview frame; **pointer finder** (E27): shake the mouse, rings show where it is; Custom extras: click ripple (E28), copper title bars (E34), Boing idle (E35, our own ball after a quiet minute), Dijana reacts (E36) |

- Full is not offered on class 0: it draws as Calm and says so, by the plan.
- Steps 429 to 434 (fade, blur, shadows with alpha, overview, wobbly windows, watchdog) need Neo RTG on the graphics card (steps 333 and on); 435 (help pages, demo, video) at the next milestone.
- Inspired by: KWin effects (KDE 4.0, 2008), Aero Snap (Windows 7, 2009), the Copper (Amiga, 1985), the Boing Ball (Amiga, 1984).
- About 300 hours.

## Rename: NeoFilm and NeoPhoto (4 December 2026)

| Old | New |
| --- | --- |
| FilmCraft (Kdenlive) | NeoFilm |
| PhotoCraft (GIMP and Inkscape) | NeoPhoto |

- Vojin's decision: the NBPOS video and image programs take Neo names, so they are not confused with ArtCraft's own FilmCraft and PhotoCraft (October 2026).
- Renamed in docs SR and EN, README, the guide, the demo pages and the beta manual. No code named them yet (they are Linux box programs, not on the desk).
- Kept on purpose: "FilmCraft" where it means ArtCraft's Rust editor ([CREATIVE-APPS.md](CREATIVE-APPS.md)); the names of the later 1.1 pro editions are still open.

## Step 428, the rest of class 0 (9 December 2026)

The owner's choice after 425 to 428 (*Ostatak klase 0*): the effects of class 0 that were still missing, all on today's framebuffer, no graphics driver needed.

| Effect | Done now |
| --- | --- |
| E14 rounded corners | windows round their corners in Neo Silver, Roots and *Ја волим Србију*; ICE and Grey Office stay square; Off makes them square too. What is under a corner is kept, so the shadow and the windows behind show through |
| E18 MUI backgrounds | the Calculator's keys stand on a soft gradient (from the tile colour to 13 % darker); flat in ICE, Grey Office and Off. Custom extra **kilim** (`EFFECTS ADD kilim`, cost 3): a pattern in the manner of the Pirot kilim, red stepped diamonds with a dark heart on cream, behind the keys only, our own drawing |
| E19 button press | a Calculator key presses in for about 120 ms (dark above and left, light below and right); not with Off |
| E20 smooth scrolling | the wheel over Neo DOS glides a line a frame (a little more when much is waiting) instead of jumping three lines; Off and *reduced motion* jump as before. New: `EVENT_WHEEL` with `a1 = WHEEL_IN_LINES`, `Event::WheelLines` in neo-gfx |
| E23 slide between desks | a program's screen (step 128, Win+F) slides behind the desk and back, eased (Win+M, the depth box, the Bar button) |

- `EFFECTS LIST` has five new rows; `EFFECTS ADD|REMOVE` knows `kilim`.
- The glow of the default button (E19 in Full) waits for class 1 and up: on class 0 Full draws as Calm.
- Inspired by: Aqua (Mac OS X, 2001), MUI (Stefan Stuntz, Amiga, 1993), iPhone OS kinetic scrolling (2007), KWin Slide (KDE 4.x), AmigaOS screens (Amiga, 1985).
- Serbian angle: the Pirot kilim (south-east Serbia) as a background, as EYE-CANDY.md section 8 planned.
- Tests: screenshots in QEMU (corners, gradient, kilim, a key pressed, the wheel half way, the screen half way down); the boot tests pass.
- About 120 hours.

## Fixes from the Cyrillic test (9 December 2026, step 374)

The owner's test of list 4r on the Threadripper (WRX80).

| Report | Cause | Fix |
| --- | --- | --- |
| After Neo menu › Restart the desk was back on US and Latin | the keyboard layout (Alt+Shift, the Bar's switch) was never saved, only the desk language (the clock) was; on the WRX80 memory is also cleared on a restart, so RAD: (where ENVARC: lives without a Neo disk) is empty after it | the kernel tells the desk when the user switched the layout (LAYOUT_CHANGED a1 = 1); the desk has Neo DOS keep it with `SETENV SAVE kbd us/sr/cyr`; Neo DOS sets it again from ENVARC:kbd at start (call 26 now takes the console handle for that). On a PC that clears its memory a setting still needs a writable disk (USB writes, steps 526 to 531) |
| GRUB started the third entry by itself | GRUB read the empty serial port, whose noise stopped the count and moved the choice (S-154 ISO: `terminal_input console serial`) | already fixed with the S-154 fixes: keys from the keyboard only, `set default=0` checked in the shipped ISO |
| The Gramophone stayed in Latin | its title and state were fixed text | `lang::pick` as the Clock and the Meter: Грамофон, Свира, Стоји |

- Tested in QEMU from the ISO with a non-Neo NVMe disk (as the owner's PC): Alt+Shift twice saved `kbd=cyr`, the restart kept it in RAD:, and after it the Bar showed СР and Neo DOS said *Keyboard: СР*. `scripts/test-boot-x86_64.sh` passed.
- About 20 hours.


## Warm restart (kexec) and RAD: on the disk (10 December 2026, step 616)

The owner's choice after the S-154 test: try kexec first; if it is not reliable on the WRX80, save RAD: to the disk at shut down. Both are built; the real PC decides which one carries RAD: there.

| Part | Done |
| --- | --- |
| Warm restart | a soft restart (Neo menu, `RESTART`, Shift+Alt+Alt, Ctrl+Alt+Del) jumps back into Fortress without the firmware: INIT to the other processors, bus master off on every device but bridges and the graphics card, LAPIC timer masked, interrupts in service ended, I/O APIC masked, `.data` put back from the copy `boot.S` makes at boot, 32-bit protected mode with paging off, `pvh_start32` with a Multiboot2 block Neo wrote for itself (`neo.warm=N` on the command line) |
| Through the BIOS | hard reset, `RESTART FULL`/`RESTART BIOS`, Neo menu and Neo pull-down **Restart (BIOS)** (Ponovo (BIOS)), the self-test's restart, GRUB entry 4 (`neo.restart=bios`) |
| RAD: on DH0: | Neo DOS writes RAD: to `DH0:radkeep/` when it ends and puts it back at start if RAD: is empty, when DH0: is a Neo disk (up to 256 KiB a file) |
| Tests | `scripts/test-boot-x86_64.sh`: a warm restart with `-no-reboot` (QEMU would stop on a firmware reset) with 4 processors, xHCI and HD audio; the RAD: level 3 test now goes through two warm restarts (`neo.warm=2`); `RESTART FULL` stops QEMU; the key and menu reset tests use `neo.restart=bios`. By hand: the ISO on UEFI (OVMF, GOP 1920x1080), the desk back after the jump |

- Inspired by: kexec (Linux 2.6.13, 2005), the Amiga's warm reset with RAD: (AmigaOS 1.3, 1988), Windows 8 fast startup (2012).
- Serbian angle: Dijana says *Vidimo se, idem preko BIOS-a!* on the full restart.
- REAL-PC-TEST 4ai (SR+EN).
- About 100 hours.

## Ten steps and the network (10 December 2026)

The owner's order of 10 December 2026: the rest of 597, then 147, 438, 331, 333, 334, 335, 336, 339, 340, and the LAN and Wi-Fi drivers right after them as step 625 (the rule of 4 December 2026: a must, x86_64 first, then ARM). Three steps a round; each step is a first slice where the roadmap's item is large (Neo RTG is 20 person-months, the native file system 34).

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| 597, the rest | Help › **Rečnik** opens a dictionary window on the desk (the word of the day large, its meaning, the other words); the words moved to `neo_rt::recnik`, shared by Neo DOS and the desk. In Serbian (or the look) Neo DOS greets again in Serbian once ENV: is read, the `SETENV` line (*у ENV: до рестарта*) and the *DH0: in memory* notes are Serbian; `pomoć` and `pomoc` are HELP | the old Help › Rečnik test, a screenshot | 40 h |
| 147 | **Widget face of a program** (first slice of 325): menu bar › Window › *Widget or window* (also the window's right-click menu) shows a window at half size as a tile with its name on a thin strip; the program keeps drawing into it; it moves wherever held; a double click (or the item again) makes it a window. A widget does not take the keys | new boot test *Widget*, screenshots | 50 h |
| 438 | **Facelifting on the fly**: View › *Choose a look...* puts every look with its colours in the Welcome window; a click puts it on at once, every window stays where it is (the desk redraws live, so no log-out is needed), and Neo DOS keeps it (`SETENV SAVE look ...`), so the next start comes up the same | new boot test *Look chooser* | 60 h |
| 331 | **Sonic Weapon core**, first part: the converters are asked what they play (rates and sizes); `SOUND` shows the best mode they share; profiles **Everyday** (48 kHz, 16 bits, the default) and **Studio** (the best mode, up to 96 kHz and 24 bits for now; 192 kHz needs the refilling ring of buffers) with `SOUND STUDIO`, `SOUND EVERYDAY`, kept in `ENVARC:sound`; jack sensing says *plugged in* or not where the pin can tell | new boot test: Studio at 96 kHz, the chime still starts on A in the WAV file | 120 h |
| 333 | **Neo RTG card board**: one record (`record key=value ...`, kernel call 28 `which` 15) from the PCI card, the screen mode now and the monitor's EDID (QEMU's standard VGA shows it in BAR 2; over the cable it needs the native driver); `GFX` in Neo DOS; the GPU class it would have and the one used now | boot test *NET* reads *Monitor: QEMU Monitor* | 120 h |
| 334 | **Modes and fallbacks**: `GFX MODES` lists the monitor's detailed, standard and established modes and the fallbacks 800 x 600, 1024 x 768, 1920 x 1080 (always offered), the one in use marked; the ISO's GRUB asks for 1920 x 1080, then 1024 x 768, 800 x 600, then what the card has (`gfxpayload`) | boot test, the USB image test | 70 h |
| 335 | **Profiles Efficient, Pro, HDR**: `GFX PROFILE` lists refresh, 30-bit colour, HDR, integer scaling and full-range RGB, each *available* or *greyed* with its reason (today: the native driver); Efficient keeps the effects calm; kept in `ENVARC:gfx`; HDR is refused without an HDR monitor and the driver | boot test | 50 h |
| 336, first slice | **The Intel Xe display, read only**: on an Arc card (0x56xx, 0xE2xx) the display engine's registers show which pipes run, their size, the plane's stride and tiling, as the firmware set them up; nothing is written. Vulkan, Zink and the mode setting are the next parts | needs the WRX80 (REAL-PC-TEST 4aj item 7) | 60 h |
| 339 | **Native file system, part 1** on the disk's log: every file written carries a CRC-32 (in the tar header's group field, `neo-crc32:...`, which `tar` ignores); reading checks it; **`FSCHECK`** checks every file and counts the old copies. The disk was already copy-on-write with the intent order data, end, header | the kernel's disk self-test (FSCHECK finds every file whole, CRC of *123456789*) | 80 h |
| 340, first slice | **The name index**: the headers are read once and kept as a B-tree by name (Rust's `BTreeMap`), made again only after a write; before, every open read every header | the self-test counts the reads | 50 h |
| 625, LAN | **Network**: every LAN and Wi-Fi chip on the bus is found and named (Intel, Marvell AQtion, Realtek, MediaTek, Qualcomm, virtio). The **Intel e1000 family** (82540, 82545, 82574, I217, I218, I219) has a bootstrap driver (polling); on it a tiny IPv4 stack: ARP, **DHCP**, ICMP echo. `NET` and `NET PING` in Neo DOS; menu bar › Neo › *Network*. The other chips say which driver comes next | new boot tests: e1000e and e1000 get 10.0.2.15 by DHCP, ARP finds the gateway | 160 h |
| 625, Wi-Fi | found and named, with the firmware each needs (iwlwifi, mt7921e, rtw89, ath); the driver and WPA2/WPA3 come through the Linux driver box in part 2 | — | in the 160 h |

- ARM: every new command answers on ARM too (GFX shows ramfb; SOUND and NET say they come later), as the rule *AMD64 first* says; the AArch64 build passes.
- New pull-down items: Help › Rečnik (now a window), Window › Widget or window, View › Choose a look..., View › Screen and card, Neo › Network. The Neo menu on the Bar is not changed in this round, because the open warm-restart work (step 616) changes it too; its rows follow once that is merged.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4aj.
- Inspired by: BeOS Replicants (1998), Mac OS X Lion Resume (2011), Amiga AHI (1996), PipeWire (2017), CyberGraphX (1995), Picasso96 (1996), EDID (VESA, 1994), Linux KMS (2008), ZFS (2005), Amiga SFS (1998), SANA-II (Amiga, 1992), Roadshow (Amiga, 2005), lwIP (2001).
- Serbian angle: the Rečnik window, Neo DOS speaking Serbian in the look; `NET PING` sends *woof* in its echo, Dijana's.
- Together about **860 hours** (5.4 person-months).
- Next free step number: 626.

## USB sticks, foreign disks, the Neo Kit list and the Meter (11 December 2026)

The owner's order of 10 December 2026 (*"Kreni kodiranje pa mi onda daj novi ISO kada uđu"*): the next ten steps, then a new ISO.

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| 526 | **USB sticks and disks**: USB mass storage (Bulk-Only Transport, SCSI) on the xHCI driver, also behind a hub and plugged in while running; INQUIRY, READ CAPACITY 10/16, write protect from MODE SENSE, READ/WRITE 10/16 up to 64 KiB a command, SYNCHRONIZE CACHE; a stall is cleared and a stuck stick reset (Bulk-Only reset recovery). A stick shows up as `USB0:` (the second as `USB1:`), Amiga style; `DISMOUNT USB0:` before pulling it out | new boot tests: FAT32, exFAT and NTFS images as USB sticks; a stick plugged in and pulled out while running | 150 h |
| 527 | **FAT12/16/32 and exFAT, read and write**: long names (VFAT), folders made on the way, both FATs written; exFAT with its bitmap, up-case table and checksums, a file in one run where it fits. `COPY`, `TYPE`, `DIR`, `DELETE` work on the stick; Windows' own checkers (`fsck.fat`, `fsck.exfat`) find the sticks clean afterwards. `GRAB USB0` and `RECORD ... USB0` save straight to the stick | the boot test checks the files byte for byte, outside Neo | 180 h |
| 341 | **Disk cache**: pieces of 4 KiB in memory (1/64 of free memory, 1 to 64 MiB), read ahead by 64 KiB, writes go through at once (a stick can be pulled after `DISMOUNT`); `MOUNT` shows how often the cache had the piece and the last read speed | the boot test | 50 h |
| 343 | **Foreign handlers**: MBR and GPT partitions are read; each partition is named by its file system (FAT, exFAT, NTFS, ext, btrfs, ISO 9660, APFS, HFS+, swap, Neo) | the boot test | 40 h |
| 344 | **`MOUNT` and NTFS, read only**: `MOUNT` lists every disk, its partitions and the volumes; `MOUNT DH1 DH0 3` takes partition 3; the largest partition of another system's disk (Windows first, NTFS) becomes **`DH1:` read only** at start, so **you can copy a file from your Windows partition** (`COPY DH1:Users/... RAM:`). NTFS: the MFT with fixups, runs, attribute lists, folder indexes, long names. Menu bar › Neo › *Disks and sticks* | the boot test: an NTFS partition on a USB stick and on an NVMe disk | 140 h |
| 625, part 2 | **Intel igb and igc** (I210, I211, 82576, I350, I225, I226: the 1 and 2.5 GbE chips of many boards) with the advanced descriptors, PHY auto-negotiation restarted; DHCP and ping as on e1000. Marvell AQtion and Realtek stay named, their drivers next | new boot test: 82576 (igb) gets 10.0.2.15 and a ping answer | 80 h |
| 336, part 2 | **`GFX EDID`**: on an Intel Arc card the monitor's EDID is read over the cable (GMBUS for HDMI, DisplayPort AUX for DP), read only; `GFX` then names the monitor | needs the WRX80 (REAL-PC-TEST 4ak) | 60 h |
| 298, first slice | **NVMe with a queue per processor** (up to 64): each processor sends its commands into its own queue with its own lock; PRP lists, up to 64 KiB a command (as the drive's MDTS allows) | new boot test with 4 processors: *NVMe: 4 I/O queues*, an NTFS partition read from NVMe | 70 h |
| 222, first slice | **Neo Kit list viewer and tabs** (in `neo-gfx`, for every program): rows come from a source when they are shown, so 100 000 rows draw as fast as ten; a click on a column title sorts, a second click turns it round; the chosen row stays chosen; typing letters finds a row; scroll bar with arrows, page clicks and the wheel. Help › *Neo Kit (list)* shows 100 000 made-up people with two tabs; `KIT` in Neo DOS times it | new boot test `KIT`: sorts checked, found, drawn | 90 h |
| 443 | **Meter**: VRAM (the card's memory as the bus shows it, the screen's share) and DISK (DH0:) rows under CPU and RAM, and a **lightning bolt** beside the title that grows with the load, flickers each second, turns amber over 80 % and stands still with *Reduced motion* | screenshots | 40 h |

- ARM: the stick, FAT, exFAT, NTFS and MOUNT code is shared; on ARM there is no USB storage yet, so `MOUNT` lists no disks. `GFX EDID` says it needs an Intel card. The AArch64 build passes (AMD64 first).
- New pull-down items: Neo › *Disks and sticks* (`MOUNT`), Help › *Neo Kit (list)*.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ak.
- Inspired by: AmigaDOS MOUNT and MountList (1985), CrossDOS (Amiga, 1989), Microsoft FAT and exFAT (1977, 2006), NTFS-3G (2006), Linux ntfs3 (2021), USB Mass Storage Bulk-Only (1999), MUI Listview and Register (Amiga, 1993), BeOS BColumnListView (1998), Mac OS List Manager (1984), Amiga PerfMeter / SysMon gauges, NVMe multi-queue (2011), Linux blk-mq (2013), Intel igb / igc Linux drivers.
- Serbian angle: the Neo Kit's 100 000 people have Serbian names and towns, from Beograd to Zrenjanin, sorted by the Serbian alphabet (D, Đ).
- Together about **900 hours** (5.6 person-months).
- Next free step number: 655 (635 to 654 are the 1.1 hardware support steps).

## Disk speed, NUMA, namespaces, the system check and the Grim Reaper (11 December 2026)

The owner's order of 11 December 2026 (*"pokreni kodiranje narednih 10 koraka"*): the next ten free steps by priority, TOP first (group 1 of the road to 1.0: 299 to 303, 342), then HIGH (the Grim Reaper on the desk, 490 to 494). Three steps a round; each a first slice where the roadmap's item is large.

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| 303 | **`IOSTAT`**: every disk driver counts its requests, bytes and microseconds at the lowest level (virtio, memory disk, NVMe, USB sticks); `IOSTAT` lists reads, writes, MiB and MB/s per kind, the path the data takes, the NVMe queues and the cache. Menu bar › Neo › *Disk speed* | the NVMe boot test reads the rows | 40 h |
| 300, first slice | **NUMA nodes** from the ACPI SRAT (processor and memory affinity, x2APIC too) and the SLIT distances; a boot log line; **`MEM NUMA`** (also `NUMA`). Huge pages for the file cache and memory given near the core that asks are next | QEMU with two nodes of 256 MiB and two processors each | 60 h |
| 301, first slice | **NVMe namespaces**: the active namespace list (Identify CNS 2), each one's size and sector size; namespaces 2 and up with 512-byte sectors are disks of their own, read only: `MOUNT` lists them as `NVME2` ..., `MOUNT USB0 NVME2 0` mounts one; `IOSTAT` names them | a controller with two namespaces, exFAT on the second, a file read from it | 60 h |
| 299, first slice | **I/O in batches** (`io_batch`, kernel call 49): up to 64 requests of 32 bytes (read, size) in one call, each answered in its own entry, one bad entry does not stop the others; `neo_rt::IoEntry`; **`IOSTAT BATCH`** reads every BOOT: file's size and first 512 bytes in two calls | the NVMe boot test | 70 h |
| 342, first slice | **The protected system volume**: the build puts a SHA-256 list of every file on BOOT: (`SYSTEM.sha256`); Fortress has its own SHA-256 (FIPS 180-4, self-tested) and checks BOOT: at start (*System volume: 11 files whole*) and on demand with **`SYSCHECK`**, naming changed, missing and extra files. The signature over the list, A and B copies and snapshots are next. Menu bar › Neo › *Check the system* | boot tests | 60 h |
| 490 | **The Grim Reaper window on the desk**: when a program Neo DOS ran is stopped, Neo DOS tells the desk (`GRIM_REAPER`), and the desk opens a calm requester in the look's colours with the program, the reason, the Guru number and **Continue**, **Restart** (types `GURU AGAIN`), **Details**, **Save report** (types `GURU SAVE`). It never takes the keys | new boot test: the window shown, Details, Save report, Continue | 80 h |
| 491 | **Details**: the kernel keeps the registers of the stopped program and walks its stack by the frame pointers (only memory that is the program's own); `GURU DETAILS` and the window's Details show them; **`GURU SAVE`** writes `RAM:guru-report.txt` (and DH0: on a Neo disk) for bug reports. Names from the ELF next | the boot test reads `rax=` | 60 h |
| 492, first slice | **Services**: the desk looks at the kernel's stop count every two seconds; when a system service (keyboard, console, terminal) stops, Dijana gives one quiet note on the Bar instead of a window. Guardian's restart is step 358 | by hand | 30 h |
| 493 | **The Guru at the next start**: the last stopped program and its number go to `ENVARC:lastguru` and Neo DOS says it once at the next start, then forgets it (as the Amiga showed the Guru after a reset); the kernel's own *Software Failure* box has a Serbian line | new boot test: a crash, a restart, the line once | 40 h |
| 494 | **Styles**: `GURU STYLE CALM` (the default), `CLASSIC` (a frame of stars in Neo DOS, a red frame on the desk while effects may move, never with Off or reduced motion) and `QUIET` (one line), kept in `ENVARC:guru`; GURU OFF and ON stay. Help in SR and EN; Help › *Last crash (GURU)* | the boot test sees the frame of stars | 30 h |

- ARM: IOSTAT, SYSCHECK and the window are shared; `MEM NUMA` says NUMA on ARM comes from the device tree later; the registers come on ARM later (AMD64 first). The AArch64 build passes.
- New menu items: Neo › *Disk speed*, Neo › *Check the system*, Help › *Last crash (GURU)*.
- Fixed on the way: the group 2 table of ROADMAP-1.0 had lost its 222 to 228 row (EN and SR).
- The owner's choice of 11 December 2026: icons with `.info` files go at the end of 1.0 (ROADMAP-1.0, no step number yet).
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4al.
- Inspired by: iostat (System V, 1980s), DiskSpeed (Amiga, 1989), ACPI SRAT and SLIT (ACPI 2.0 and 3.0), NVMe namespaces (2011), io_uring (Linux 5.1, 2019), the Amiga's SendIO (1985), the Kickstart ROM checksum (1985), macOS Signed System Volume (2020), ChromeOS verified boot (2009), Guru Meditation (AmigaOS 1.x, 1985), Grim Reaper (AmigaOS 4.0, 2006), the Mac's bomb box (1984).
- Serbian angle: the Grim Reaper is *Kosač* in Serbian; the kernel's box says *Softverska greska. Sistem mora da stane.*
- Together about **530 hours** (3.3 person-months).
- Next free step number: 655.

## Genode chosen; Neo Kit gadgets, theme file, icons, thumbnails, screen mode, notifications and Help for the whole system (11 December 2026)

The owner's order of 11 December 2026 (*"Izabrao genode. Kodiraj narednih 10 koraka"*): Genode is the kernel direction (decision 0001, amended), then the next ten steps by priority. No WRX80 report for S-158 had come in yet, so no fixes from it in this round.

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| Genode | **The trial on Genode 26.02** (the last release on GitHub; later ones are on Codeberg) with the HID config format, on **seL4 and NOVA**; **Neo DOS mini**, the first real Neo program on Genode, runs command lines with Neo DOS's own `CALC` and `RECNIK` code (moved into `neo-rt`); `read_input` from the config; `scripts/setup-genode.sh`; a CI workflow `genode` (not blocking yet) | `neo_hello` and `neo_dos_mini` on seL4 and NOVA, `neo_echo` on NOVA, all passing here | 90 h |
| 302, first slice | **Thumbnails and their cache**: a QOI picture (what `GRAB` saves) becomes a thumbnail while it is read (a box filter, no full picture in memory), kept in a cache of 32 in shared memory, the least used one given up; **`THUMB [picture]`** | the boot test: 640 x 360 to 96 x 54, then from the cache | 50 h |
| 333 to 336, part 3 | **`GFX MODE`**: on an Intel Arc the transcoder's timing is read and the refresh **measured** from the pipe's frame counter (read only); the plan for **1920 x 1080 at the monitor's fastest refresh**: its own EDID timing, or VESA CVT-RB v2 (133.320 MHz at 60 Hz, 333.216 MHz at 144 Hz). Writing the mode follows once the WRX80 shows these numbers | the boot test checks the CVT-RB v2 plan; REAL-PC-TEST 4am | 60 h |
| 223 | **ToolBar, ProgressBar, PieChart, bar chart** in Neo Kit (`neo_gfx::gadgets`): pressed and disabled buttons, separators; the bar with its percentage, *unknown time* that walks (still with reduced motion); the pie by angle with whole numbers only. Help › Neo Kit › *Gadgets*; **`KIT GADGETS`** | the boot test: every gadget drawn and checked | 70 h |
| 224, first slice | **The theme file** (`neo_gfx::theme`): one small JSON file with 13 colours, border and bevel; keys left out keep Neo Silver's, unknown keys are skipped, a mistake is found with its byte. **`THEME LOAD <file>`** puts it on the desk **live**; `THEME SAVE`, `SHOW`, `TEST`; View › *Theme file* | the boot test: written, read back, a short theme, a bad colour | 60 h |
| 225, first slice | **Neo icons** (`neo_gfx::icons`): the 16-colour core palette (MagicWB's greys and blue, and Neo's), a vector source for each icon, the four sizes with 4 x 4 samples a pixel, a hover glow, a high-contrast set; eight icons. Help › Neo Kit › *Icons*; **`ICONS`** | the boot test: 32 pictures, the high-contrast colours, the glow | 60 h |
| 227, first slice | **The notification server**: `neo_rt::notify` from any program, **`NOTIFY [DONE\|WARN] <text>`**; a box top right under the menu bar for five seconds (a click puts it away), the last eight in Neo › *Notifications* | the boot test sends one; screenshots | 40 h |
| 366, first slice | **Help for the whole system**: ten topics (windows, looks, Neo DOS, disks, network, screen, pictures, notifications, speed, crashes), each with **Do it, Learn it, Watch it, Open it**, the same in Neo DOS (`HELP TOPICS`, **`HELP <topic> [DO\|OPEN\|WATCH]`**) and on the desk (Help › *Help for the system*), from one table in `neo-rt` | the boot test: the list, a topic, its Do it | 50 h |
| 367, first slice | **The first-start tutorial's *If you are coming from…***: the tour's sixth page with Windows, Mac, Amiga and Linux, each with its tips; **`TOUR FROM <system>`** keeps it in `ENVARC:from` | the boot test: TOUR FROM AMIGA | 30 h |

- ARM: the gadgets, the theme file, the icons, thumbnails, notifications and Help are shared code; `GFX MODE` says Neo RTG's modes on ARM come after the PC (AMD64 first). The AArch64 build passes.
- New menu items: Neo › *Notifications*; View › *Screen mode*, *Theme file*; Help › *Help for the system*, *Thumbnails*; Help › *Neo Kit (list, gadgets, icons)*.
- The owner's two next jobs (11 December 2026), written into ROADMAP-1.0 group 1 without numbers: the **AmigaOS-like inner layout** (`C:`, `S:`, `L:`, `LIBS:`, `DEVS:`, `Prefs/`, `Tools/`, `Expansion/`) and the rest of **Secure Boot**.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4am.
- Inspired by: Genode (2008), seL4 (2009), NOVA (2010); MUI Toolbar and Gauge (Amiga, 1993), the Workbench 3.0 gauge (1992), BeOS BStatusBar (1998); MUI preferences and live update (1993, 2005), VS Code colour themes (2015); MagicWB (Amiga, 1993), NewIcons (1997), the Tango palette (2005), Haiku HVIF (2006); the freedesktop thumbnail cache (2002), Amiga datatypes (1992); VESA CVT (2003, RB v2 2013), Linux KMS (2008); Growl (2004), the freedesktop notifications (2004), Ringhio (AmigaOS 4.1, 2008); AmigaGuide (1992), Apple Guide (1995), Mac OS Balloon Help (1991).
- Serbian angle: Neo DOS mini greets on Genode in Serbian (*Zdravo iz Neo DOS-a na Genode-u*) and gives the Rečnik's word of the day; the short theme in the test is *Vojvodina* (wheat gold accent).
- Together about **510 hours** (3.2 person-months).
- Next free step number: 655.

## The AmigaOS-like layout, start scripts, Secure Boot chain, tasks and the Caretaker, sensors, the Drawer, iconify and *Coming from* (11 December 2026)

The owner's order of 11 December 2026 (*"Kreni sa sledecih 10 koraka kodiranja"*): first the two queued jobs (the inner layout and the rest of Secure Boot, now steps 655 to 657), then tasks and sensors (206 to 209), then 226, 228 and 368.

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| 655 | **The AmigaOS-like inner layout** on `BOOT:`: `s/`, `l/`, `libs/`, `devs/`, `prefs/`, `tools/`, `expansion/`, each with a README; the assigns `C:`, `S:`, `L:`, `LIBS:`, `DEVS:`, `PREFS:`, `TOOLS:`, `EXPANSION:`, `SYS:`, `T:` and **`ASSIGN`** to list them; View › *System folders (ASSIGN)* | the boot test: ASSIGN, `DIR C:`, `TYPE S:startup-sequence`, SYSCHECK with 18 files | 60 h |
| 656 | **`S:startup-sequence`** runs at every start (BOOT's first, then the user's on DH0:), **`STARTUP`**, `STARTUP SKIP` (once), `STARTUP ON`; Neo › *Start scripts* | the boot test | 40 h |
| 657 | **The rest of Secure Boot**: the loader checks Fortress and `bootfs.tar` with SHA-256 sums baked in when the signed image is made and refuses a changed file; it reads the firmware's SecureBoot and SetupMode and tells Fortress; **`SECUREBOOT`** shows the whole chain; Neo › *Chain of trust* | `test-secureboot-x86_64.sh`: key enrolled, a changed boot image refused, key not enrolled | 80 h |
| 206 | **`TASKS`** with CPU seconds and share, kind (program, system, kernel) | the boot test | 60 h |
| 207 | **`BREAK`, `PAUSE`, `RESUME`**, `RUN prog &` in the background; system tasks are protected | the boot test: pause, resume, break of hello-window | 90 h |
| 208 | **Sensors**: AMD Zen (SMN Tctl and CCDs) and Intel (package and core MSRs), **`SENSORS`**; `neo.temptest` gives a made-up sensor for QEMU | the boot test: 52.5 °C | 60 h |
| 209 | **The Caretaker (Domar)**: a desk window with tasks (Pause, Resume, Break, *Why?*) and the temperature with an hour's graph; the temperature on the Bar, coloured by heat; Dijana fans herself when it is hot; Neo › *Caretaker*, **`CARETAKER`** / `DOMAR` | the boot test and screenshots | 50 h |
| 226 | **Datatypes and thumbnails as icons**: `neo_gfx::datatypes` knows a file by its first bytes; **`DRAWER <volume:>`** opens a window with the files as icons (QOI pictures as thumbnails from the cache); **`DATATYPE <file>`** | the boot test: DRAWER BOOT:, DATATYPE | 70 h |
| 228 | **Iconify to the desk**: a window becomes a 48-pixel picture of itself on the desk, a double click brings it back; the window's right-click menu and Window menu; **`ICONIFY [BACK]`** | screenshots | 50 h |
| 368 | **Coming from…** pages with key tables for Windows, Mac, Amiga, Linux, QL, consoles and rare systems: **`KEYS FROM <system>`**, `TOUR FROM` for all seven; [COMING-FROM.md](COMING-FROM.md) | the boot test: KEYS FROM AMIGA, TOUR FROM QL | 40 h |

- ARM: the layout, assigns, start scripts, tasks, datatypes and *Coming from* are shared; the sensors and the loader's checks are x86_64 first (AMD64 first). The AArch64 build passes; BOOT: has 16 files there.
- New menu items: View › *System folders (ASSIGN)*; Neo › *Start scripts*, *Chain of trust*, *Caretaker*; Window › *Iconify to the desk*.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4an.
- Inspired by: AmigaOS assigns and startup-sequence (1985), Workbench drawers and iconify (1985), Amiga datatypes (1992), UEFI Secure Boot (2011), shim (2012), Unix job control (BSD, 1979), the Amiga's Ctrl-C break (1985), Windows Task Manager (1996), lm-sensors (1998), k10temp (Linux 2.6.28, 2008), Haiku's ProcessController (2002).
- Serbian angle: the task window is *Domar* (the caretaker of a Serbian apartment block); Dijana fans herself with a lepeza when the processor is hot.
- Together about **600 hours** (3.75 person-months).
- Next free step number: 658.

## Roadmap: high-end tuning for 1.1, VR and the Neo Assistant for 1.2, no company AI in the product (11 December 2026)

The owner's order of 11 December 2026. Docs only, nothing coded; the existing step numbers are unchanged. Details and Inspired by in [ROADMAP-1.0.md](ROADMAP-1.0.md) group 6 and [FEATURES.md](FEATURES.md) section 3d.

| Steps | Version | What | About |
| --- | --- | --- | --- |
| 658 to 662 | 1.1 | Tuned for high-end AMD, Intel and ARM processors and graphics cards: cores and chiplets, wide vectors, high-end ARM, Vulkan 1.4 and video engines, a *Speed* tab in Meter | 12 pm |
| 663 to 667 | 1.2 | VR and mixed reality through OpenXR and Monado (Index, Vive, Bigscreen, Pimax natively; Quest and Pico through WiVRn or ALVR); the desk in the headset; VR views in existing programs | 14 pm |
| 668 to 672 | 1.2 | Neo Assistant in Ask Neo: an open model (Apache 2.0 or MIT, picked by a Serbian and English test) on your own computer, off by default; web search with sources; AI boxes on websites hidden | 11 pm |

- No company's cloud AI is named or built into the product any more: the demo *Claude help* became *Neo Assistant* (`neo-assistant.html`, `neo-asistent.html`), and the spec, technical book, overview, school demo, README, FEATURES, STATUS, WIDGETS, CONCEPT-COMPUTER and HANDOFF now speak of the open local assistant. The developer tooling for scheduled coding (SCHEDULED-CODING, `scripts/nightly-*`) is not part of the product and is unchanged.
- Next free step number: 673.

## This computer, the install plan, dual boot with Windows and Linux, and accessibility (11 December 2026)

The owner's order of 11 December 2026 (*"Nastavi 10 koraka naredne runde"*, and for 1.0 *"maksimalna podrška dual bootu sa Windowsom i Linuxom ... da li je moguće dodati se u njegov boot meni"*). The ten steps the coordinator proposed first (302, 333 to 336, 223 to 227, 366, 367) were already done in S-159, so this round took the next TOP and HIGH steps of group 2: the Installer's first slices, dual boot, and accessibility. A friend's Intel PC (DJ Nick) is the next real test: `HWCHECK` names Intel VMD/RST, the most common reason a new system does not see an Intel laptop's NVMe disk.

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| 229 | **`HWCHECK`**, *This computer*: every PCI device with *[OK]* works, *[??]* needs a driver, firmware or a BIOS switch, *[NE]* not yet; a known-device table (Intel VMD/RST hiding the NVMe disks, Intel Arc, Realtek LAN, Wi-Fi firmware, AHCI); Neo › *This computer* | the boot test: SATA *[??]*, NVMe *[OK]*, the count | 70 h |
| 230 | **The partition engine, first slice**: the kernel's disk map (HW call 34: disks, GPT or MBR, partitions, what the EFI system partition starts, read with the FAT handler); **`PART`** shows each disk as a bar (E, M, W, D, R, L, N, free) with the free space 1 MiB aligned; it never writes; Neo › *Partitions* | a 20 GiB GPT disk like a Windows PC (EFI with bootmgfw.efi and an Ubuntu shim, MSR, NTFS, free space) | 80 h |
| 231 | **`INSTALL PLAN`**: the Installer's plan in numbered sentences (beside Windows in the largest free space, at most 256 GiB; `WHOLE <disk>` only with the disk's name); Neo never shrinks the Windows partition itself and says how to do it in Windows; with Windows on the disk the plan also **adds Neo to the Windows boot menu** (part of the installation, the owner, 11 December 2026); the plan and the **undo record** go to `RAM:`; `INSTALL DO` says the writing part comes next; Neo › *Install (plan)* | the boot test: both plans, the undo record | 80 h |
| 232 | **`DRIVERS`**: for each device that needs something, what, based on, licence, source and size (linux-firmware, r8169, GuC/HuC, amdgpu, GSP, AHCI, VMD); nothing is downloaded; **`DRIVERS SAVE`** writes *Send this list* to `DH0:neo-hardware.txt`; Neo › *Drivers and firmware* | the boot test | 50 h |
| 673 | **Dual boot without F11**: GRUB on the normal ISO lists **Windows (on this PC's disk)**, Ubuntu, Debian and Fedora when their loaders are found, and **UEFI firmware settings**; **`DUALBOOT`** names what the EFI partition starts and the three ways; **`DUALBOOT SCRIPT`** writes `neo-dual-boot.cmd` for Windows (`bcdedit`: the Windows boot menu with Secure Boot off; the firmware list and *Restart into Neo* with Secure Boot on; `remove` undoes it); Neo › *Windows and Linux beside Neo*. **Not yet tested on a real Windows 10 or 11 PC.** The Secure Boot image's chain is unchanged | the boot test: Windows Boot Manager and Ubuntu found, the script written | 90 h |
| 150 | **High contrast**, look number 7 (black ink on white, black desk and title bars, deep blue, borders of 3): Win+L, View › *Choose a look*, `SETENV look contrast`, `ACCESS CONTRAST ON` (OFF brings the look before back) | the boot test | 40 h |
| 151 | **Keyboard only, first slice**: the **focus ring** (three pixels of the accent inside the front window; `ACCESS FOCUS ON`) and **`ACCESS KEYS`**, every keyboard way in one list | screenshots | 30 h |
| 152 | **Sticky keys** in neo-keys for every keyboard (PS/2, USB, virtio): Shift, Ctrl, Alt or Win pressed alone holds for the next key, twice lets go; the Win key alone still opens the Neo menu; `ACCESS STICKY ON` | the boot test: Shift, then x gives X, Shift twice, then y gives y | 50 h |
| 153 | **A bigger pointer** (2 or 3 times, `ACCESS POINTER`) and **reduced motion** from the same panel (`ACCESS MOTION OFF`) | screenshots | 30 h |
| 154 | **One panel, `ACCESS`** (Neo › *Accessibility*): the five settings and their state, kept in `ENVARC:access` and put back at every start | the boot test | 30 h |

- ARM: all the Neo DOS parts are shared; the disk map reads the first disk on ARM too; PCI lists are empty on ARM until the device tree list (AMD64 first). The AArch64 build passes.
- New menu items: Neo › *Partitions*, *This computer*, *Drivers and firmware*, *Install (plan)*, *Windows and Linux beside Neo*, *Accessibility*; the look *High contrast* in View › *Choose a look*.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ao.
- From this round on every ISO comes with the **Secure Boot image signed with the same key** (the owner, 11 December 2026).
- Inspired by: the Haiku Installer (2000s), Boot Camp Assistant (2006), Ubuntu's *Install alongside* (2009) and *Additional Drivers* (2008), GParted (2004), HDToolBox (AmigaOS, 1990), EasyBCD (2006), `bcdedit` (Windows Vista, 2007), rEFInd (2012), fwupd and LVFS (2015), Easy Access (Mac System 6, 1988), Windows 95 Accessibility Options (1995), WCAG 2.0 (2008).
- Serbian angle: the plan and every line are in Serbian too (`SETENV lang sr`); the Windows script's comments stay English so they read the same in any Windows.
- Together about **550 hours** (3.4 person-months).
- Next free step number: 674.

## The Installer writes: Neo on the disk beside Windows, the UEFI entry, starting from the disk, undo (11 December 2026)

The owner's order of 11 December 2026 (*"Hajde da kodiramo još 10 koraka"*, and from the round before: *the writing part of the installation into coding as soon as it is possible*). The ten steps are the Installer's writing part, the installed system's start, and the dual boot tools that need the firmware's own boot list.

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| 674 | **`INSTALL DO <disk>`, the partition**: the plan of step 231 carried out once the disk's name is typed; the kernel checks everything again (both GPT copies and their CRCs, the free space, a free slot, the EFI partition and its room, every file at hand) and only then **opens just these byte ranges of the PC's disk** for writing: the two tables, the new partition and the EFI partition. The new partition has Neo's own type (`B0C8A6E2-6E65-4F00-8A1B-4E424F534C54`, so Windows gives it no letter); the backup table is written first, the primary last; the old tables are kept in `\EFI\neo\gpt-before.bin` | the ISO under UEFI on an NVMe disk like a Windows PC's; `sgdisk -v`: no problems | 90 h |
| 675 | **Neo's boot files in `\EFI\neo\`**: the Neo loader (`grubx64.efi`), Fortress, the boot image, `neo.cfg`, the undo record; with the Secure Boot image also the shim, the MOK manager and the public key. They come from the stick as boot modules (GRUB's `module2`, the Neo loader's own), so they are exactly the files that started; each is read back and compared by SHA-256. `\EFI\Microsoft\` is never touched | the same | 70 h |
| 676 | **The UEFI boot entry from Fortress**: UEFI's runtime services (the system table from Multiboot2 tag 12), called on a stack of their own with interrupts off and SSE on; `Boot####` with the EFI partition's device path and Neo first in `BootOrder` (the shim's path with Secure Boot) | OVMF: *Boot0008 "Neo Boing Platinum OS"* at place 1 | 100 h |
| 677 | **DH0: on the Neo partition**: `neo.root=<GUID>` (from `neo.cfg`) puts DH0: on that partition of the NVMe disk; the rest of that disk stays read only. The partition starts as a Neo disk with its first file, `neo-installed.txt` | the PC starts from the disk alone; a file written to DH0: is there at the next start | 80 h |
| 678 | **The Neo loader starts the installed Neo**: Fortress and the boot image from `\EFI\neo\` beside it, `neo.cfg` on the command line, the Installer's files passed on (so the installed Neo can install again), and **4 Windows** in its menu when `\EFI\Microsoft\Boot\bootmgfw.efi` is on the same partition (started by its full device path, so it finds its BCD) | under OVMF with and without Secure Boot: shim, signed loader, checked Fortress, DH0: on the partition | 70 h |
| 679 | **The Windows boot menu, part of the installation**: `neo-dual-boot.cmd` goes to `\EFI\neo\` with the files (run in Windows: `mountvol S: /S`, then `S:\EFI\neo\neo-dual-boot.cmd`); it now points Windows at the shim when there is one. **Not yet tested on a real Windows 10 or 11 PC** | the script is on the EFI partition | 30 h |
| 680 | **`INSTALL UNDO <disk>`**: `\EFI\neo\` emptied and gone, the Neo partition's first MiB cleared and its entry out of both tables, the UEFI entry gone; refused while Neo runs from that partition | from the ISO: both tables whole with the three partitions of "Windows" | 60 h |
| 681 | **`INSTALL CHECK`** (Neo › *Installed Neo (check)*): both tables, the Neo partition and whether DH0: is on it, every file in `\EFI\neo\` against this system by SHA-256, `neo.cfg`, the UEFI entry and its place | the same | 40 h |
| 682 | **`DUALBOOT LIST`** (Neo › *UEFI boot list*): the firmware's own list in order, Secure Boot as the firmware says, the next start's one-time choice | OVMF's nine entries | 30 h |
| 683 | **`DUALBOOT WINDOWS`** (Neo › *Restart into Windows*): `BootNext` to the Windows Boot Manager and a restart through the firmware; **`DUALBOOT FIRST NEO`** or **`WINDOWS`**: which system the firmware starts by itself (Windows first if BitLocker asks for its key after starting through Neo) | the answer without a Windows entry | 40 h |

- The ISO's GRUB now loads Fortress and the unsigned Neo loader as extra modules (about 11 MiB more memory); the Secure Boot image's loader passes the signed loader, the shim and the key too. The loader built for the ISO carries the same SHA-256 sums (step 657).
- With Secure Boot on, `INSTALL DO` refuses an ISO start (no signed loader): install from the Secure Boot image.
- Beside Windows only (GPT with an EFI partition); a whole disk and an MBR disk come later. AHCI (SATA) disks are not install targets yet: NVMe first.
- ARM: the Neo DOS parts build; the writing part and the UEFI entries are x86_64 first (AMD64 first).
- New menu items: Neo › *Installed Neo (check)*, *UEFI boot list*, *Restart into Windows*.
- Tests: `scripts/test-usb-x86_64.sh` (install from the ISO, start from the disk, undo) and `scripts/test-secureboot-x86_64.sh` (install from the Secure Boot image, start from the disk with Secure Boot on); `scripts/make-test-windows-disk.sh` makes the disk.
- Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ap (with the BitLocker note).
- Inspired by: the Haiku Installer (2000s), Ubuntu's *Install alongside* (2009), GPT fdisk (2009), efibootmgr (2001), `bcdedit` and `{fwbootmgr}` (2007, 2012), rEFInd (2012), Boot Camp's *Restart in Windows* (2006).
- Serbian angle: the Installer's questions and its most important answers are in Serbian too (`SETENV lang sr`); the first file on the Neo partition says where Neo was installed.
- Together about **610 hours** (3.8 person-months).
- Next free step number: 684.

## SATA disks, a whole empty disk, Neo kept first, update in place, setting versions, Time Traveller and sound captions (11 December 2026)

The owner's order of 11 December 2026 (*"Nastavi da kodiraš još 10 narednih koraka"*), and during the round (*"Ubaci mi taj install fix fajl u sve naredne korake, jer treba da probam instalaciju"*): an update in place, so a new ISO does not mean a new installation. Also fixes from the owner's S-162 report.

| Step | Done now | Test (QEMU) | About |
| --- | --- | --- | --- |
| 684 | **SATA disks (AHCI)**: every AHCI controller (BIOS handoff, 64-bit addresses), every port with a disk (CD and DVD drives left alone), IDENTIFY, READ and WRITE DMA EXT; read only: `MOUNT` lists `SATA0`, `SATA1`..., mounts their FAT, exFAT and NTFS partitions, DH1: looks there too; `IOSTAT` counts them; `HWCHECK` says *works* | a 20 GiB disk like a Windows PC's on QEMU's ICH9 AHCI: `PART`, `MOUNT USB0 SATA0 1` | 120 h |
| 685 | **Installing on a SATA disk**: `INSTALL DO SATA0`, the byte-range guard per disk, and `neo.root` finds the Neo partition on the NVMe or a SATA disk, so DH0: lives there | the PC starts from the SATA disk; a file on DH0: stays | 60 h |
| 686 | **`INSTALL DO WHOLE <disk>`**: an **empty** disk (no partitions) gets a new GPT (protective MBR, both copies), an EFI partition of 512 MiB formatted FAT32 by Fortress itself, and the rest for Neo; then the usual install. A disk with any partition is refused: Neo never erases data in this version | blank 20 GiB SATA disk: `sgdisk -v` no problems, starts from it | 90 h |
| 687 | **`DUALBOOT KEEP ON`**: at every start Neo checks that it is first in the firmware's list and goes back to first place when a Windows update moved it (kept in `ENVARC:dualboot`) | the answer with Neo first | 40 h |
| 688 | **`INSTALL UPDATE <disk>`** (update in place): from a newer stick, only the boot files in `\EFI\neo\` that differ are written (each to new clusters before the old ones are freed), read back by SHA-256, `update.txt` says what changed; partitions, DH0: with your files, `neo.cfg` and the undo record stay; the UEFI entry is put back if the firmware lost it, and changed only when the loader changes (Secure Boot image) | an older kernel in `\EFI\neo\`, updated from the ISO, then the PC starts from the disk and the file on DH0: is still there | 80 h |
| 277 | **Ten versions of every saved setting**: `SETENV SAVE` keeps what `ENVARC:<name>` held in `DH0:envver/<name>`, newest first, with the time; `ENVARC VERSIONS <name>` | three saves, two versions listed | 40 h |
| 278 | **`ENVARC RESTORE <name> <n>`**: version n back; what it replaces becomes a version, so a restore can be undone | restore 2, then 3 versions | 30 h |
| 361 | **Time Traveller `BACKUP <volume:>`**: everything of yours on DH0: (settings and their versions, scripts, files; never `TEMP:`, the warm-restart copy, programs or other backups) in one `neo-YYYYMMDD-HHMM.timetrip`, a plain tar with `manifest.txt` (date, sizes, CRC-32) | `BACKUP RAM:` | 90 h |
| 362 | **`RESTORE <file>.timetrip`** (or `RESTORE <volume:>`, the newest there): what is *new*, *changed* or the same, damaged files found by CRC; `RESTORE ... DO <date>`, the date typed as the second yes; first a **return ticket** `DH0:return.timetrip` with today's copies, then the files, then the settings loaded again | restore, then the return ticket listed | 80 h |
| 159 | First slice: **`ACCESS CAPTIONS ON`**: every sound Neo DOS plays (chime, frula, knock, trumpet) is also a note on the desk, in words | the setting kept in `ENVARC:access` | 30 h |

Fixes from the owner's S-162 report (WRX80): the window buttons are now **minimize, maximize, close** from the left, as on most desktops, and **maximize** makes the window fill the desk (before, that box made a black screen of its own; that stays on Win+F); `THEME SHOW` says it shows the Neo Silver template and which look is on; the pulled-down menus, the Neo menu and the right-click menu are as wide as their longest item (in both languages items were cut off); the Neo menu's *Restart* is now **Restart Neo** (*Ponovo pokreni Neo*, still the quick warm restart) and *Restart (BIOS)* is **Restart the computer** (*Restart računara*); Neo › *Update the installed Neo*. About 40 h.

Second S-162 report (Neo installed on the owner's disk): the firmware started Neo by itself with no time to choose, and the start menu was raw text over the board's logo. Now **`INSTALL DO` puts Neo SECOND when the Windows Boot Manager is first**: Windows stays the default, as before Neo; Neo starts from the firmware's boot menu (F11) or becomes the default only with `DUALBOOT FIRST NEO` (on an empty disk, or with no Windows, Neo is first as before). An entry already there keeps its place (`DUALBOOT FIRST WINDOWS` puts Windows back first). The Neo loader clears the screen, draws its menu in a frame and **counts down 10 seconds on screen** (was 3, unseen); any key stops the count, Enter starts the default. **Sound "no codec" on the WRX80**: ASRock's TRX40 and WRX80 Creator boards wire their jacks to a Realtek ALC1220-VB on **USB**, not to HD Audio (Linux has a USB-audio mapping for the ASRock TRX40 Creator), so the HD Audio controller really has no codec; Neo now names a USB Audio device in the boot log and `SOUND` says the sound chip is on USB. The USB sound driver (USB Audio Class 1 and 2, isochronous transfers) is **step 689**, not done. About 50 h.

- Tests: `scripts/test-usb-x86_64.sh` now also updates in place, and installs on a blank SATA disk with `INSTALL DO WHOLE` and starts from it; CI installs `gdisk`.
- Not yet on a real PC: SATA disks, the whole-disk install, the update in place. Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4aq.
- Inspired by: AHCI 1.0 (Intel, 2004), Linux libata (2003), the Amiga `scsi.device` (1990), `mkfs.fat` (1990s), Windows' in-place upgrade (Windows 2000), Haiku's *Update* in its Installer (2010s), VMS file versions (1977), AmigaOS `ENVARC:` (1990), Time Machine (2007), Amiga Backup (AmigaOS 3.2), ShowSounds (Windows 95, 1995).
- Serbian angle: every new answer in Serbian too (`SETENV lang sr`); the captions name the frula and the trumpet of *Ja volim Srbiju*.
- Together about **800 hours** (5.0 person-months).
- Step 689 (taken, not done): USB sound, USB Audio Class 1 and 2.
- **Step 690, `INSTALL UPDATE <disk> FROM <volume:file>`** (the owner, 11 December 2026: *"Meni je dovoljan update fajl, ne mora ISO"*): the installed Neo updates itself from **an update file on a FAT32 or exFAT stick**, no start from the ISO. `scripts/make-update-package.sh` makes `neo-update.tar` (the loader, Fortress, the boot image, with the Secure Boot image also the shim, the MOK manager and the key; `SHA256SUMS`, `VERSION`); Fortress checks every file against its sum and that the loader in it carries the sums of its own Fortress and boot image (a mixed set is refused), then writes as step 688. QEMU: from a FAT32 stick on USB, and a damaged copy refused. About 50 h.
- Next free step number: 691 (taken the same day, see below).

## Tester's desk for 1.0; handwriting, touch, humour and assembly for 1.2 (11 December 2026, docs only)

| Step | What | Version |
| --- | --- | --- |
| 691 | Tester's desk: a temporary window with Report a bug, Test tasks (the current ISO's list) and Open GitHub; `TESTER` | 1.0, next coding round |
| 692 | Handwriting (part 2 can move to a later version) | 1.2 |
| 693 | A desk for touch screens, the mouse always works | 1.2 |
| 694 | The residents' humour file | 1.2 |
| 695 | Assembly where measuring shows it helps; Rust stays the main language | 1.2 |

- Details and Inspired by in [ROADMAP-1.0.md](ROADMAP-1.0.md).
- Next free step number: 696.

## Fixes from the S-163 test and the update from the Neo menu (12 December 2026)

The rest of 4aq passed on the WRX80 (INSTALL UPDATE NVME, Windows first, looks, captions, versions, BACKUP and RESTORE).

| Report | Fix |
| --- | --- |
| *Win+L*, *Win key*, *Win taster* | **Win key everywhere**: left over from the concept hardware, in the OS and in 54 documents |
| `Saved access=pointer=1 captions` read as one joined name | a saved value with spaces or `=` is quoted: `Saved access="pointer=1 captions" to ENVARC:` |
| *Ja volim Srbiju*: the Bar's buttons in Latin | the Bar's names follow the language: **Нео**, **Нео ДОС** |
| ACCESS: DH0: in memory after an update from the stick | expected when Neo started from the stick; the note says so now. From the disk DH0: is the Neo partition |
| *"A da se lepo ubaci u meni ... install update from flash"* | **`INSTALL UPDATE FLASH`** and Neo menu › *Update Neo from a flash stick*: the installed disk and `neo-update.tar` (the Secure Boot one first with Secure Boot on) on any stick, found by themselves |

- About 40 h. Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ar.
- Next free step number: 696 (taken the same day, see below).

## A soft look for the whole system (11 December 2026, docs only)

| Step | What | Version |
| --- | --- | --- |
| 696 | Rounded corners, smooth edges, soft shadows and the MUI frame and button settings for every window and program, through `neo-ui.library`; a *Square and sharp* switch; `LOOK SOFT` | 1.0, group 2 |

- The owner, 11 December 2026: *"the GUI feels a bit rough for today's standards"*. Details and Inspired by in [ROADMAP-1.0.md](ROADMAP-1.0.md) and [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K41.
- Next free step number: 697.

## The state save, Prefs and the tester's desk (12 December 2026, steps 697, 698, 699, 691)

| Step | What is built | Code |
| --- | --- | --- |
| 697 | The three-finger salute (Ctrl+Alt+Del, Shift+Alt+Alt, Ctrl+Win+Win, Ctrl+Win+Esc) is held 2 s; it asks Neo DOS to save the state (`DH0:state/`) and only then the warm OS reset; held again after 10 s without an answer it restarts anyway. Neo menu *Restart* and `RESTART` save too; Shut down is a clean end. The hard reset (Shift+Shift+Esc) stays at once, nothing saved | `fortress/src/reset.rs`, `input::STATE_RESTART`, `user/neodos/src/state.rs` |
| 698 | A snapshot every 5 minutes (a beat from the kernel's timer each minute, `neo.statetick=N` for tests), two slots with CRC-32, back after a power cut; `STATE`, `STATE SAVE`, `STATE FORGET`, `STATE AUTO` | `sched::timer_tick`, `state.rs` |
| 699 | `PREFS`, `PREFS ADVANCED`, `PREFS FIND`; Neo menu row *Prefs* instead of *Restart the computer*; pull-down Neo › Prefs, Advanced Prefs | `user/neodos/src/prefs.rs`, `user/display/src/main.rs` |
| 691 | `TESTER`, `TESTER TASKS`, `PASS`, `FAIL`, `SKIP`, `EXPORT`, `REPORT`; the ISO's list in `BOOT:tools/tester/` | `user/neodos/src/tester.rs`, `system/tools/tester/` |

- Tested in QEMU (boot tests: the salute held and short, the state back after the restart, the clean end, a power cut after the automatic snapshot, PREFS and TESTER). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4as.
- About 470 h (697 200, 698 120, 699 80, 691 70).
- Next free step number: 700.

## The start menu like GRUB, no Windows in the Neo menu (16 December 2026, step 757)

| What | Code |
| --- | --- |
| The Neo loader's start menu: a frame, a light bar, Up, Down, Home, End, Enter, number keys kept, 10 s count, default entry; entries Neo, text only, self-test, restart through the BIOS, Windows, UEFI firmware settings (`OsIndications`, as GRUB's `fwsetup`) | `loader/src/main.rs` |
| Menu bar › Neo: *Restart into Windows* (step 683) replaced by *Restart the PC (through the BIOS)* (`RESTART FULL`); `DUALBOOT WINDOWS` stays in Neo DOS | `user/display/src/main.rs` |

- The owner, 12 December 2026: *"Ukini windows boot iz neo menija ... Uradi meni slicno grub a ne samo kao tastere (moze da ostane i to)"*.
- Tested in QEMU (`scripts/test-usb-x86_64.sh`: Down, Down, Enter starts the self-test from the installed disk). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4at.
- About 70 h.
- Next free step number: 758.

## "Do not show again" in the tour, and the Serbian check (16 December 2026, step 758)

| What | Where |
| --- | --- |
| A box **Ne prikazuj ponovo · Do not show again** on every page of the first-steps tour (Welcome to Neo), off by default; a click types `TOUR OFF` (or `TOUR ON`) into Neo DOS, which keeps it in ENVARC:tour. Neo DOS tells the desk what is saved at the start and after `TOUR OFF`/`ON` (TOUR message, a1 `TOUR_HIDDEN` and `TOUR_STATE_ONLY`), so the box shows the truth | `user/display/src/main.rs` (`TOUR_HIDE`, `tour_check`), `user/neodos/src/main.rs` (`tour`, `tour_tell_desk`), `user/neo-rt/src/lib.rs` |
| *Done* finishes the tour (not shown again, as before); *Skip* and the close box only close it now, so it comes again unless the box is checked | `end_tour(help, finished)` |
| Prefs › Start and restart › *Do not show First steps at the start*: yes or no, `TOUR OFF \| TOUR ON`; `PREFS FIND tour`, `tura`, `tutorijal` or `dobrodosli` finds it | `user/neodos/src/prefs.rs` |
| `TOUR [OFF\|ON]` is the usage line now (DONE and AGAIN still work); its messages and the first-start line speak Serbian too | `user/neodos/src/main.rs` |
| The Serbian check of the desk, the menus and Neo DOS: see [TRANSLATION-REVIEW.md](TRANSLATION-REVIEW.md) | |

- Tested in QEMU: the boot test clicks Next, then the box (30 px above Next), then Skip, and expects `TOUR OFF` saved in ENVARC:.
- About 50 h (box and Prefs 20, Serbian check 30).
- Next free step number: 759.

## The start menu in the Neo look (16 December 2026, step 806)

| What | Code |
| --- | --- |
| The Neo loader's start menu drawn in the frame buffer: night-blue gradient, Dijana's logo (variant C), the name, a rounded panel with platinum edge, entries in English and Serbian, number badges, a blue bar with a red scarf dot, the default marked, the count as an emptying bar; 2x on 1920 x 1080 and up; the classic text menu when there is no usable frame buffer | `loader/src/look.rs` (new) |
| C or K switches looks (same entry, count stopped) and stores `NeoStartMenu` ("neo" or "classic") under Neo's vendor GUID; entries carry a Serbian line | `loader/src/main.rs` |
| `DUALBOOT MENU [NEO\|CLASSIC\|SWITCH]` (`MENI NEO\|KLASICNI\|PREBACI`) through call 37 `menu`; menu bar › Neo › *Start menu look (Neo / classic)*; HELP line | `fortress/src/efi.rs`, `fortress/src/syscall.rs`, `user/neodos/src/install.rs`, `user/display/src/main.rs`, `user/neodos/src/main.rs` |

- The owner, 16 December 2026: *"Da li ovo moze da izgleda malo lepse od GRUB, recimo vizuelno lepsi meni u Neo stilu?"*
- Tested in QEMU with OVMF at 1280 x 800 and 1920 x 1080: the Neo look, Down, C to the classic menu, a restart keeps the classic menu, K brings the Neo look back. Pictures: [img/start-menu-neo-look.png](img/start-menu-neo-look.png), [img/start-menu-classic.png](img/start-menu-classic.png). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4av.
- About 60 h.
- Next free step number: 807.

## Sound cards, goodbye screens and LIBSTAT (17 December 2026, steps 868, 875, 861)

| Step | What | Where |
| --- | --- | --- |
| 868 | **Sound cards view and test**: `SOUND CARDS` lists every card (the board's HD Audio, HDMI and DisplayPort on the graphics card, older AC'97-class chips, USB Audio Class) with its chip, driver, what it plays and its state; Bluetooth and FireWire get a line of their own. `SOUND TEST LEFT` and `SOUND TEST RIGHT` play the chime on one side only (new kernel calls `HW_SOUND_LEFT` 38 and `HW_SOUND_RIGHT` 39). `SOUND WHY` answers *Why no sound?* in words: any card, a way out, the jacks, the "no codec" case of boards with USB sound (step 689), system sounds off. Prefs › Sound › *Sound cards*; menu bar › Neo › *Sound cards* | `user/neodos/src/soundcards.rs`, `fortress/src/hda.rs` |
| 875 | **Goodbye screens**: on shutting down, the desk shows Dijana curled up and *Dijani je žao što odlaziš · Dijana is sad to see you go*, or *Laku noć · Good night* after the RESET question's *Laku noć* button and between 20:00 and 5:00 by the PC's clock; in the look's own colours (Cyrillic in Ja volim Srbiju); two seconds, any key skips it (the kernel sends the keys to the desk while it is up), never on a restart. `GOODBYE ON\|OFF` (ENVARC:goodbye), `GOODBYE TEST [NIGHT]` shows it for two seconds without shutting down. Prefs › Look › *Goodbye screens*; menu bar › View › *Goodbye screens* | `user/display/src/main.rs`, `fortress/src/display.rs` |
| 861 | **`LIBSTAT` and Prefs › Libraries**: the build writes `LIBS:LIBSTAT.list` (every library-shaped crate, its version, the programs that carry it, the size of its code); `LIBSTAT` shows the table with the Amiga alias, *Shared: 0 KB* and how much sharing would save (measured from the build), plus the 1.0 libraries still planned (852, 859, 860); `LIBSTAT <name>` one library and its programs. Menu bar › Neo › *Libraries (LIBS:)* | `user/neodos/src/libstat.rs`, `scripts/make-bootfs.sh` |

- Inspired by: AHI Prefs (Martin Blom, Amiga, 1996), speaker-test (ALSA, Linux, 2000s), the Sound control panel (Windows 95, 1995); "It's now safe to turn off your computer" (Windows 95, 1995) and the Amiga Kickstart hand (1985); Avail and Version (AmigaDOS, 1985) and Scout (Amiga, 1990s).
- Reading chosen for 875: Neo has one *Shut down* action (its Serbian label is *Laku noć*), so *Good night* shows after the RESET button that says *Laku noć* and late in the evening; any other shut down shows *Dijana is sad to see you go*.
- Not yet: 5.1 and 7.1, the microphone meter and the loopback test of 868 need the recording side of the driver (with the mixer service); HDMI sound itself is not played yet.
- Tested in QEMU (boot test: SOUND CARDS, SOUND TEST LEFT with the right side silent in the WAV, SOUND WHY, GOODBYE, LIBSTAT). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4aw.
- About 320 h (868 160, 875 80, 861 80).
- Next free step number: 876 (steps 867 to 875 come from PR #248).

## Neo Guide: engine, three levels, dry run (17 December 2026, steps 852 to 854)

| Step | What | Where |
| --- | --- | --- |
| 852 | **Guide engine** `neo-guide.library` (alias `wizard.library`), a library-shaped crate: a `.guide` text file (GUIDE, TITLE, ASK, PLAN, DO, UNDO; `{var}` answers, `{was:name}` the ENV value before, `[var=value]` conditions), checked answers (a choice by word or number), Back with `<`, stop with `x`. Neo DOS `WIZARD` (SR `VODIC`, `VODIČ`) lists the guides; four built in (language, look, sound, the Installer's first screens) and people's own in `DH0:guides/`. Menu bar › Neo › *Tools › Guides…*; Prefs › System › *Guides* | `user/neo-guide/`, `user/neodos/src/guide.rs` |
| 853 | **Three levels**: *Guide me* (one question at a time), *Ask only what matters* (questions marked `matters`, the rest by default), *Expert* (every question on one page, answered as `name=value` on one line). `WIZARD LEVEL` keeps it in `ENVARC:wizlevel`; `LEVEL=` for one run | same |
| 854 | **Plan in sentences and a dry run**: every guide tells its plan before doing anything; `PRETEND` (also `PROBA`, `TRY`) stops there | same |

- Inspired by: the Amiga Installer (Commodore, AmigaOS 2.1, 1992: Novice, Average, Expert and *Pretend to install*), the Windows 95 wizards (Microsoft, 1995), wizard.library (HAAGE & PARTNER, Amiga, 1996).
- A guide started from a script or a FOR has no one to ask, so every question takes its default. ENV: now holds 24 settings (was 8).
- `LIBSTAT` lists neo-guide.library 0.1.0 with its program.
- Tested in QEMU (boot test: WIZARD, the sound guide with a wrong answer, Back and PRETEND, Ask only what matters, Expert running SETENV SAVE, WIZARD LEVEL). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ax.
- About 330 h (852 170, 853 80, 854 80).

## Guide as a script, neo-dos.library, neo-hw.library (17 December 2026, steps 855, 859, 860)

| Step | What | Where |
| --- | --- | --- |
| 855 | **Show as Neo DOS and answers in advance**: `WIZARD <name> SCRIPT` (and every `PRETEND`) prints the commands the guide runs with the answers in them, ready for `EXECUTE`; `SAVE=<file>` writes the answers (`name=value` lines), `ANSWERS=<file>` runs the same guide with no questions, each answer still checked (a classroom of 30 PCs from one file) | `user/neo-guide/`, `user/neodos/src/guide.rs` |
| 859 | **`neo-dos.library`** (alias `dos.library`), library-shaped crate: `read_args` with AmigaDOS templates (`/A`, `/K`, `/S`, `/N`, `/M`, second names with `=`, quotes), `matches` for `#?`, `?`, `#x`, `(a\|b)`, `~` and `*` (DIR, COPY, DELETE and the rest use it now), `file_part`, `path_part`, `volume`, and numbered errors in SR and EN (`required argument missing`, 116; `keyword needs a value`, 114; ...). `WIZARD ?` and `HW ?` show the template | `user/neo-dos/` |
| 860 | **`neo-hw.library`** (alias `hardware.library`): one snapshot of PCI devices by class, USB devices, the sound card and the network link, and the changes between two snapshots. Neo DOS `HW` (also `HW LIST`) lists them by class, `HW USB` (or GRAFIKA, NET, DISK...) one class, `HW WATCH [seconds]` shows what is plugged in or pulled out, `HW SENSORS` the temperature (778 is part of it now); `HWCHECK` (229) stays as its *what each needs* view. Settings › *Devices*, menu bar › Neo › *Devices (HW)* | `user/neo-hw/`, `user/neodos/src/hw.rs` |

- Inspired by: Installer log (Amiga, 1992), unattend files (Microsoft, 1995+), the SQL Server *Script* button (2005); dos.library, ReadArgs and MatchPattern (AmigaOS 1.0 and 2.0, 1985 and 1990); expansion.library (Amiga, 1985), IOKit (Mac OS X, 2001), udev (Linux, 2003).
- `LIBSTAT` lists neo-guide, neo-dos and neo-hw; no 1.0 library is planned any more.
- Tested in QEMU (boot test: WIZARD ?, a keyword error, SCRIPT and SAVE, ANSWERS with no questions, DIR #?.answers, HW and HW USB, HW WATCH with a USB keyboard plugged in while it watches). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ay.
- About 420 h (855 100, 859 160, 860 160).

## Invisible guide, resume and undo, a guide from what you did (17 December 2026, steps 856 to 858)

| Step | What | Where |
| --- | --- | --- |
| 856 | **Invisible wizard**: before each question the engine asks ENV: (`known=`) and neo-hw.library (`hw=`: the sound card, the network link, a USB keyboard); what is known is not asked but shown as *(already known)*; a guide that knows everything is only a plan to confirm. `ALL` asks everything anyway | `user/neodos/src/guide.rs` |
| 857 | **Resume and undo**: every answer is kept in `DH0:wizard/resume`, so a stopped guide (`x`, or a restart) goes on with `WIZARD RESUME`; before a guide changes anything its UNDO lines are filled with the values of now (`{was:look}`) into `DH0:wizard/undo`, and `WIZARD UNDO` runs them, newest first. `WIZARD` alone says when a guide waits or can be undone | same |
| 858 | **A guide from what I did**: `WIZARD MAKE FROM=<script\|HISTORY> AS=<name>` turns a Neo DOS script or the lines just typed into `DH0:guides/<name>.guide`: `SETENV` lines become questions with their value as the default, the rest run as they were, each with a plan sentence and a way back | same |

- Moved forward from 1.1 into this round (they needed nothing more than 852 to 855): the owner asked for 20 steps that can be coded now.
- Inspired by: Setup Assistant (Apple, Mac OS X, 2001), Time Machine (Apple, 2007), the Installer's undo record (step 232), Automator (Apple, Mac OS X, 2005).
- Not yet: *Save as guide* inside *Watch me* (step 240 is not written yet; MAKE takes a script or HISTORY meanwhile).
- Tested in QEMU (boot test: the known look and sound card, ALL, UNDO, a guide stopped and resumed, MAKE FROM=HISTORY). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4az.
- About 300 h (856 110, 857 100, 858 90).

## neo-look, neo-locale and neo-lux (17 December 2026, steps 862 to 864)

| Step | What | Where |
| --- | --- | --- |
| 862 | **`neo-look.library`** (alias `theme.library`): the eight looks with their number, name, the words that choose them, eight colours, resident, progress bar style, theme sound set and the effects each GPU class gets. The desk's palettes take their colours from it and Neo DOS's look words and chooser come from it, so a look is described once. `LOOK` lists them, `LOOK <word>` shows one. View › *Looks and their colours* | `user/neo-look/`, `user/display/src/main.rs`, `user/neodos/src/libapis.rs` |
| 863 | **`neo-locale.library`** (alias `locale.library`): Serbian plural forms (1 fajl, 2 fajla, 5 fajlova, 21 fajl, 11 fajlova), the seven cases for words on -a and on a consonant (Dijana, Dijane, Dijani...; NeoFilm, NeoFilma, NeoFilmom...), dates with the weekday in Serbian Latin, Cyrillic and English, catalogs (`key = Serbian \| English`). `LOCALE`, `LOCALE PLURAL <n>`, `LOCALE CASES <word>`, `LOCALE CATALOG <key>`. View › *Language and dates* | `user/neo-locale/` |
| 864 | **`neo-lux.library`** (alias `rexxsyslib.library`): programs declare actions (name, parameters as a neo-dos template, Serbian and English sentence, how it is done now). `LUX` lists 14 actions of 7 programs, `LUX <program>` one program's, `LUX <program> <action> [words]` runs it; guides can say `DO LUX …`. Neo menu › *Tools › Program actions* | `user/neo-lux/` |

- Moved forward from 1.1 (the owner asked for 20 steps that can be coded now): these are the API layers; the Theme SDK, Language SDK and the Lux ports (239) still come in 1.1.
- Inspired by: MUI Prefs (Stefan Stuntz, Amiga, 1993), Kaleidoscope (Mac OS, 1997); locale.library (AmigaOS 2.1, 1992), gettext plurals (GNU, 1995), CLDR (Unicode, 2003); ARexx ports (William Hawes, Amiga, 1987), AppleScript dictionaries (1993), App Intents (Apple, 2022).
- `LIBSTAT` shows all ten libraries (neo-look carried by two programs: the desk and Neo DOS).
- Fix on the way: the look chooser's boot test no longer fails when the kernel's boot line lands before the prompt.
- Tested in QEMU (boot test: LOOK, LOOK roots with its colours, LOCALE PLURAL 22 and 11, LOCALE CASES Dijana with Cyrillic, LOCALE CATALOG, LUX sound, LUX desk effects full, a missing parameter). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4ba.
- About 330 h (862 120, 863 120, 864 90).

## Neo BASIC, guide catalogs and what to install (17 December 2026, steps 865, 866 and 878)

| Step | What | Where |
| --- | --- | --- |
| 865 | **`neo-basic.library`** (alias `neobasic.library`): a small Neo BASIC any program can carry for macros. PRINT (and `?`), LET, IF THEN, GOTO, GOSUB/RETURN, FOR/NEXT/STEP, END, REM, `:` between statements, LEN, ABS, STR$, CHR$, MOD, AND, OR, NOT; `DOS "…"` runs a Neo DOS command, `LUX "…"` a program's action. A step limit stops a program that never ends. `BASIC <file>` runs a program, `BASIC <statements>` one line. Neo menu › *Tools › Neo BASIC* | `user/neo-basic/`, `user/neodos/src/basic.rs` |
| 866 | **Catalogs from a guide**: `WIZARD CATALOG <guide>` writes `DH0:catalogs/<guide>.sr-Latn.catalog`, `.sr-Cyrl.catalog` (made from the Latin one) and `.en.catalog` with the title, every question and every plan line as `key = text`; a translator changes the text after `=`. `LOCALE CATALOG <guide>.en title` reads one. The window editor of step 866 waits for the Neo BASIC IDE | `user/neo-guide/`, `user/neodos/src/guide.rs`, `user/neodos/src/libapis.rs` |
| 878 | **What to install**: `INSTALL GROUPS` shows eight groups (Basics, Office, Classroom, Creative, Games, Retro and Arcade, Music, Develop) with planned sizes; `INSTALL GROUPS SMALL`, `ALL` or `office,music`. The choice is kept in ENVARC:installgroups, `INSTALL PLAN` shows it and the install guide asks it. Neo menu › *What to install (groups)* | `user/neodos/src/groups.rs`, `install.rs` |

- Moved forward from 1.1 (865, 866): the owner asked for 20 steps that can be coded now.
- Inspired by: ARexx in every Amiga program (1987), VBA (Microsoft, 1993), SuperBASIC (Sinclair QL, 1984); locale.library catalogs and CatComp (AmigaOS 2.1, 1992), wizard.library (HAAGE & PARTNER, Amiga, 1996); the NixOS installer's package sets (2003/2006), MorphOS Chrysalis.
- Not done: the window editor (866) needs the Neo BASIC IDE; the groups other than Basics have no packages yet (Treasury, 879).
- `LIBSTAT` shows eleven libraries.
- Tested in QEMU (boot test: a FOR loop, functions and DOS inside BASIC, INSTALL GROUPS SMALL and a choice of groups, WIZARD CATALOG sound with LOCALE CATALOG reading English, Cyrillic and Latin). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bb.
- About 300 h (865 150, 866 70, 878 80).

## Wave, Ritam 8, Kiselina 3 and SAMPLES: (17 December 2026, steps 867, 871 and 872)

| Step | What | Where |
| --- | --- | --- |
| 867 | **Wave (Talas), the core of Gramophone's Edit mode**: `neo-wave.library` reads WAV (PCM 8 to 32 bits, mono or stereo, any rate) into 16-bit mono at 24 kHz (20 seconds for now) and writes it back. Neo DOS `TALAS` (`WAVE`): OPEN, NEW, VIEW (the wave in text), PLAY, CUT, KEEP, SILENCE, FADE IN/OUT with LINEAR, LOG or S curve, GAIN, NORMALIZE, REVERSE, ECHO, TRIM silence, UNDO, SAVE; cuts snap to zero crossings (Sound Forge). The kernel got **hardware call 40**: a program hands over one second of samples and the HD Audio card plays it (24 kHz stretched to the mode's rate) | `user/neo-wave/`, `user/neodos/src/talas.rs`, `fortress/src/hda.rs`, `fortress/src/syscall.rs` |
| 871 | **Ritam 8 and Kiselina 3** (working names): `RITAM [TEMPO=] [BARS=] kick=X...x... snare=....X... [PLAY]`, eight voices synthesised from nothing (kick, snare, clap, closed and open hat, tom, rim, cowbell); `KISELINA C2 C2 C3 - ... ACCENT=x... SLIDE=..x.` a saw through a resonant filter with accent and slide. Both write into Wave, so the result is edited and saved like any sound | `user/neo-wave/` |
| 872 | **`SAMPLES:`**: twelve sounds (the eight drums, a bass note, a dub siren, a rap beat at 90 BPM, a one-drop reggae beat at 75 BPM) made by the synths, so they are CC0; `SAMPLES MAKE` writes them with CREDITS.txt to DH0:samples/, `SAMPLES <name>` opens one in Wave. `SAMPLES:` is a new assign | `user/neo-wave/`, `user/neodos/src/main.rs` |

- Moved forward (871, 872 from 1.1): the owner asked for 20 steps that can be coded now. No Roland names and no samples of other machines are in the product.
- Inspired by: Audacity (Dominic Mazzoni and Roger Dannenberg, 2000), Sound Forge (Sonic Foundry, Windows, 1993), Cool Edit (Syntrillium, Windows, 1996), AudioMaster (Aegis, Amiga, 1987); Roland TR-808 (1980) and TB-303 (1981) as sounds to approach, Open303 (Robin Schmidt, 2009); Freesound (2005), Amiga ST-01 sample disks.
- Pull-down View › Gramophone › *Edit sound (Wave)* and *Ritam 8*; Prefs › Sound; `LIBSTAT` shows twelve libraries.
- Not done: the Audacity engine and the Gramophone Edit window (with the Linux box), FLAC, OGG, MP3, AIFF and 8SVX, markers, spectrum, longer files than 20 s, recorded samples; sound on ARM later.
- Tested in QEMU (boot test: RITAM PLAY on QEMU's HD Audio, the kick's frequency checked in the captured WAV; TALAS cut, undo, view, KISELINA, normalise, save, open, SAMPLES MAKE, a pack sound opened). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bc.
- About 400 h (867 220, 871 120, 872 60).

## A phone as the ARM tester and speed profiles for the creative programs (17 December 2026, steps 873 and 845)

| Step | What | Where |
| --- | --- | --- |
| 873 | **A phone as the ARM tester, without flashing**: `scripts/make-arm-package.sh` builds the aarch64 kernel, BOOT: and DH0: into a zip named like the ISO (step, commit, date) with SHA256SUMS and the test page in Serbian and English. On the phone (Termux, `pkg install qemu-system-aarch64-headless`) `start-neo-arm.sh` checks QEMU and the sums, starts Neo DOS on the serial console and keeps everything Neo says in `neo-arm-report.txt` with the phone's model and Android version at the top; `start-neo-arm-screen.sh` shows the desk over VNC. No root, no unlocking, nothing written to the phone's system | `scripts/make-arm-package.sh`, `scripts/phone/` |
| 845 | **Speed profiles for GIMP, Inkscape and Kdenlive**: `BENCH APPS` reads the memory, the cores and the GPU class and gives a profile (Light, Normal, Strong) with the settings: GIMP tile cache, undo memory, threads, OpenCL, *Quick view* for large canvases on a light PC; Inkscape render threads, cache and filter quality; Kdenlive proxy clips and their size, preview size, threads, GPU effects. `BENCH APPS SAVE` keeps it in ENVARC:appspeed | `user/neodos/src/appspeed.rs` |

- Moved forward (873 from 1.2): the owner asked for 20 steps that can be coded now; the ARM package was asked for the same day.
- Inspired by: Limbo PC Emulator (Android, 2012, to be checked), Termux (Fredrik Fornwall, Android, 2015), UTM SE (iOS, 2023); Photoshop's Performance preferences (Adobe), GIMP's tile cache, Kdenlive's proxy clips.
- Not done: the three programs run in the Linux box, so the profile is written into their settings with step 727; Win key shortcuts cannot be tested on a phone (no PC keyboard in QEMU virt).
- Tested in QEMU (boot test: BENCH APPS on QEMU's 512 MiB gives Light with Quick view; BENCH APPS SAVE). The phone itself: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bd.
- About 200 h (873 120, 845 80).

## Wave: markers and regions, live preview, many files at once (17 December 2026, step 867, second part)

| Part | What | Where |
| --- | --- | --- |
| Markers and regions | `TALAS MARK <name> <place>`, `TALAS REGION <name> <from> <to>`, `TALAS MARKS`, `TALAS UNMARK`; kept in the WAV's `cue ` and `LIST`/`adtl` (`labl`, `ltxt`) chunks, read back on OPEN (after the data or before it, from any editor; nameless ones become m1, m2...); they follow CUT, KEEP, TRIM, REVERSE and UNDO; any place may be a marker's name, a region's name alone is its stretch. `TALAS SPLIT <folder/>` saves each region as a file | `user/neo-wave/src/marks.rs`, `user/neodos/src/talas.rs` |
| Live preview | `TALAS TRY <effect> [AT from to \| AT region]`: the effect on a copy of at most 5 seconds, played, the peak after it shown, nothing changed; `TALAS BYPASS` the same part without it; `TALAS APPLY` on the whole sound | `user/neodos/src/talas.rs` |
| Many files | `TALAS BATCH <pattern> <effect>`: every WAV the pattern finds, a progress bar per file, the results in a `talas/` folder beside them; the open sound is set aside for UNDO | `user/neodos/src/talas.rs` |

- Inspired by: the Sound Forge regions list and Batch Converter (Sonic Foundry, Windows, 1990s), WaveLab markers and *Save each region* (Steinberg, Windows, 1995), Sound Forge's effect preview (1993), the RIFF WAVE cue chunk (Microsoft and IBM, 1991).
- Pull-down View › Gramophone › *Markers and regions (Wave)*.
- Not done: true background work while editing goes on (needs the Gramophone window and a second thread), the preview while a knob turns, markers drawn in the wave view.
- Tested in QEMU (boot test: markers and regions, a preview with BYPASS and APPLY, saved and read back with the markers, CUT moving them, SPLIT into two files, BATCH NORMALIZE over the twelve samples). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4be.
- About 160 h (markers 80, preview 40, batch 40).

## Disc images both ways, what a disc holds, the Voyager homage (17 December 2026, first parts of steps 869, 870 and 876)

| Step | What | Where |
| --- | --- | --- |
| 869 | **`neo-disc.library`** (alias `cdrom.library`): an ISO 9660 + Joliet writer (short and real names, path tables, both trees on the same data), image formats (ISO, raw 2352 mode 1 and 2, 2336, Nero NRG, UDF only), SHA-256. Neo DOS `DISC IMAGE <folder/> TO <file.iso> [LABEL=]`, `DISC LIST`, `DISC CHECK <image> [sum]` (any size, or `<image>.sha256` beside it), `DISC CONVERT <bin/cue/img/mdf/nrg> TO <file.iso>`. Neo › *Disc images (DISC)* | `user/neo-disc/`, `user/neodos/src/disc.rs` |
| 870 | `DISC INFO <image>`: format, label, size, Joliet, UDF bridge, and the content: data, DVD-Video (titles from the VMG's title table, the most chapters), Blu-ray with or without AACS, VCD, AVCHD; `DISC PLAY` says honestly what playback waits for. No CSS or AACS is touched | `user/neo-disc/src/image.rs`, `user/neodos/src/disc.rs` |
| 876 | `VOYAGER` (`PUTNIK`): the platinum ball and *About Voyager* (in memory of Oliver Wagner, thanks to David Gerber). Help › *About Voyager (Putnik)* | `user/neodos/src/voyager.rs` |

- Moved forward from 1.1 (869, 870): the parts that need no burner and no player; the owner asked for 20 steps that can be coded now.
- Inspired by: mkisofs and isoinfo (cdrtools, Jörg Schilling, 1990s), Toast (Astarte and Roxio, Mac, 1990s), Daemon Tools (Windows, 2000), lsdvd (Linux, 2003), the CDTV and CD32 (Commodore, 1991 and 1993); Voyager (Oliver Wagner and David Gerber, VaporWare, Amiga, 1995), the Boing Ball (Amiga, 1984).
- Not done: burning (`DISC BURN`, `ERASE`, `UDF:`), images over 4 MiB (Neo's disk writes a file in one piece), playback in Cinema; the ball in the Browser's toolbar (no Browser yet).
- `LIBSTAT` shows thirteen libraries.
- Tested: `cargo test -p neo-disc --target x86_64-unknown-linux-gnu` (5 tests: SHA-256 against the standard vectors, an image read back through the ISO and Joliet trees, raw 2352, CUE, 200 random images), xorriso reads the image; QEMU boot test (DISC IMAGE of SAMPLES:, INFO, LIST, CHECK, VOYAGER). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bf.
- About 330 h (869 200, 870 90, 876 40).

## Commands from MorphOS, freezing a program by name, neo: links (17 December 2026, steps 776, 769 and 773)

| Step | What | Where |
| --- | --- | --- |
| 776 | `HASH`, `TIMEIT`, `NEWER`, `PATHPART`, `TEE`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAITFOR`, `BATTERY`, `NETSTAT`, `QUOTE` (details in [MORPHOS.md](MORPHOS.md)); `neo-rt` got an output capture for `TEE`; Neo DOS has one keyboard for all its readers now, so a command can ask a question without losing typed-ahead keys | `user/neodos/src/morphos.rs`, `user/neo-rt/src/lib.rs`, `user/neodos/src/main.rs` |
| 769 | `FREEZE` / `THAW` by task number or program name, `FREEZE` lists the frozen ones | `user/neodos/src/morphos.rs` |
| 773 | `neo:prefs/`, `neo:dos/`, `neo:folder/`, `neo:help/` links, typed or with `OPEN`; `LINK` makes them | `user/neodos/src/morphos.rs` |

- Inspired by: MorphOS (2008 to 2025), AmigaDOS 3.1 (1994), Unix `tee` and `time` (1970s), Windows `ms-settings:` (2015).
- Not done: `BATTERY` without AML, `NETSTAT` without TCP, the Caretaker's freeze button, *Copy link* to the clipboard.
- Tested in QEMU (boot test: HASH SHA-256 and CRC32, TIMEIT, PATHPART, TEE into RAM:, NEWER, REQUESTSTRING and REQUESTCHOICE answered, WAITFOR, QUOTE, FREEZE, LINK and a `neo:prefs/` link). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bg.
- About 260 h (776 170, 769 30, 773 60).

## Scripts the AmigaDOS way: templates, patterns, your own assigns, IF blocks (17 December 2026, steps 245, 246 and 247)

| Step | What | Where |
| --- | --- | --- |
| 245 | `COMMAND ?` gives the template (44 commands); patterns `[a-z]`, `[~a-z]`, `%`, `'` next to `#?` and `~( )`, with host tests | `user/neo-dos/src/lib.rs`, `user/neodos/src/scripts.rs` |
| 246 | `ASSIGN <name:> <place> [ADD\|PREPEND\|DEFER\|PATH]`, `REMOVE`, `SAVE`, `LOAD` (`ENVARC:assigns`, loaded at start), names used in every command line | `user/neodos/src/scripts.rs`, `user/neodos/src/main.rs` |
| 247 | `ASK`, `IF WARN\|ERROR\|FAIL`, `IF ... ELSE ... ENDIF` blocks, `SKIP [BACK]`/`LAB`, `FAILAT`, `QUIT`, `RC`; failures set the return code | `user/neodos/src/scripts.rs` |

- Inspired by: AmigaDOS 1.3 to 3.1 (Commodore, 1985 to 1994).
- Not done: keyword synonyms from language packs (need the catalogs of step 863 per command).
- Tested in QEMU (boot test: `COPY ?`, a script with ASK, IF WARN / ELSE / ENDIF, SKIP and LAB, IF FAIL; ASSIGN ADD, SAVE, REMOVE; DIR with `[a-c]#?`). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bh. Menu: Neo › *Tools › My assigns (ASSIGN)*.
- About 230 h (245 70, 246 80, 247 80).

## Old code pages to UTF-8, Prefs in other systems' words, file notes (17 December 2026, steps 248, 762 and 764)

| Step | What | Where |
| --- | --- | --- |
| 248 | `CHARSETCONVERT` CP1250, CP1251, ISO-8859-2/5, CP852, CP855, YUSCII to and from UTF-8, `GUESS`, `LIST`; tables in neo-locale.library with host tests | `user/neo-locale/src/charset.rs`, `user/neodos/src/notes.rs` |
| 762 | `PREFS <words>` with 30 words of Windows, Mac, AmigaOS and Serbian Windows | `user/neodos/src/prefs.rs` |
| 764 | `FILENOTE` set, show, remove, `LIST`, `FIND`; `DIR` shows notes (`DH0:filenotes`) | `user/neodos/src/notes.rs`, `user/neodos/src/main.rs` |

- Inspired by: CharsetConvert and Ambient (MorphOS), FILENOTE (AmigaDOS, 1985), iconv, YUSCII, Windows Settings search (2015).
- Not done: `CHANGETASKPRI` (no task priorities in the scheduler), notes as extended attributes (they do not follow COPY/RENAME yet), the Prefs window search field.
- Tested in QEMU (boot test: UTF-8 to CP1250 and back with AUTO, GUESS, FILENOTE and DIR, PREFS wallpaper / control panel sound / ease of access). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bi. Menu: Neo › *Tools › File notes (FILENOTE)*, *Tools › Code pages (CHARSETCONVERT)*.
- About 200 h (248 90, 762 50, 764 60).

## ZIP archives, disk health, Generalka checks (17 December 2026, steps 772, 763 and 765)

| Step | What | Where |
| --- | --- | --- |
| 772 | neo-zip.library: inflate, CRC-32, central directory, stored writer; `ZIP LIST/TYPE`, `UNPACK`, `PACK` | `user/neo-zip/`, `user/neodos/src/zip.rs` |
| 763 | NVMe Get Log Page 2 (SMART / Health), admin queue kept, HW call 41; `DISKHEALTH` with a verdict | `fortress/src/nvme.rs`, `fortress/src/syscall.rs`, `user/neodos/src/health.rs` |
| 765 | Fuzz host tests for neo-disc, neo-zip, neo-wave, neo-locale in CI (`host-tests`); a crash on short ISO records fixed; `VER` release line (`NEO_GENERALKA=1` at build makes it a Generalka) | `user/neo-*/src`, `.github/workflows/boot.yml`, `user/neodos/src/main.rs` |

- Not done: archives as folders, compressed writing, SATA SMART, Caretaker Disks page and the Lamp, `IMAGE WRITE`, Miri and sanitizers.
- Tested in QEMU (boot test: PACK, ZIP LIST, UNPACK with CRC, TYPE; DISKHEALTH on QEMU's NVMe: *Verdict: the disk is healthy*; VER). Host tests: a ZIP made by Python's zipfile (deflate) unpacks byte for byte. Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bj. Menu: Neo › *Tools › ZIP archives (ZIP)*, *Tools › Disk health (DISKHEALTH)*.
- About 330 h (772 150, 763 110, 765 70).

## The clock from the network, time zone, ROUTE and TRACE, event scripts (17 December 2026, steps 250 and 770)

| Step | What | Where |
| --- | --- | --- |
| 250 | Kernel: DNS (A), SNTP, ICMP with a TTL for TRACE, the route, HW call 42; the clock keeps an NTP offset (the chip is not written). Neo DOS: `NTP [server]`, `TZ`, `DATE` local time with EU summer time, `ROUTE`, `TRACE`, `NSLOOKUP <name> [<server>]` | `fortress/src/net.rs`, `fortress/src/clock.rs`, `user/neodos/src/nettools.rs` |
| 770 | `DH0:s/on-start`, `on-network`, `on-stick`, `on-shutdown`; `EVENTS`, `EVENTS TEST`, `EVENTS OFF/ON` | `user/neodos/src/events.rs`, `user/neodos/src/main.rs` |

- Inspired by: SNTP (RFC 4330), AmigaOS SetDST, BSD route/traceroute/nslookup, MorphOS Startup Editor, udev.
- Not done: `AUTOMATE`, NTP at every start by itself, battery-low event, the Startup Editor page.
- Tested in QEMU: ROUTE, TZ and DATE (CET), TRACE to the gateway, events at start and at ENDCLI in the boot test; NTP and NSLOOKUP by hand against a small NTP and DNS server on the host (*The clock was behind by 125 s; corrected.*). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bk. Menu: Neo › *Tools › Clock from the network (NTP)*, *Tools › Event scripts (EVENTS)*.
- About 220 h (250 150, 770 70).

## Round 3 of 17 December 2026: Renewal, lock screen, clipboard, TLSF, F1, JPEG, Notes, printing, bilingual commands, Prefs hubs (20 steps)

| Step | What | Where |
| --- | --- | --- |
| 279 | Renewal: `RENEWAL` (SR `OBNOVA`) shows the installed and running version, the update file on a stick, *What is new* (`NEWS.sr`/`NEWS.en` in the package) and file by file *same* or *changes*; `RENEWAL DO`; Neo › *Renewal* | `fortress/src/install.rs` (`renewal`), `user/neodos/src/install.rs`, `scripts/renewal/` |
| 280 | Differential update `NEODELTA1` (content-defined chunks, gear hash): `scripts/make-delta.py`, `NEO_UPDATE_BASE` in `make-update-package.sh` makes `neo-update-delta.tar`; the kernel builds each file from the installed one and checks SHA-256 before writing; a delta made for another set gives way to the full file | `fortress/src/delta.rs`, `fortress/src/install.rs`, `scripts/make-update-package.sh` |
| 342 | Going back: INSTALL UPDATE keeps the changed files as `prev-*` (+ `prev.txt`); `INSTALL BACK <disk>` / `RENEWAL BACK` swaps them after checking the loader carries their sums; UNDO takes them too | `fortress/src/install.rs` |
| 768 | Lock screen (Win+Shift+L, `LOCK`, PIN as SHA-256, HW call 43) | `fortress/src/lock.rs`, `fortress/src/input.rs`, `user/display`, `user/neodos/src/lockscreen.rs` |
| 771 | Clipboard in the kernel (HW call 44), `CLIP`/`OSTAVA`, terminal select and Ctrl+V | `fortress/src/clip.rs`, `user/neodos/src/clip.rs`, `user/terminal` |
| 777 | TLSF real-time allocator, its pool for the sound clip, boot self-test | `fortress/src/mem/tlsf.rs` |
| 733 | F1 (and Help › *This program (F1)*): the short help of the window in front; `HELP PROGRAMS`, `HELP <program>`; 10 pages SR and EN | `user/neodos/src/progdocs.rs`, `user/display`, `user/neo-keys` |
| 739 | neo-jpeg.library (alias jpeg.datatype): baseline JPEG band by band (4:4:4, 4:2:2, 4:2:0, grey, restart markers, bilinear chroma), a cut or damaged file refused; QOI writer; `JPEG <file> [TO <file.qoi>]`, `JPEG TEST`, THUMB, DATATYPE and Drawer thumbnails for JPEG | `user/neo-jpeg/`, `user/neodos/src/jpeg.rs` |
| 821 | DreamCatcher Notes: `NOTE` (SR `ZABELEZI`) in `DH0:dreamcatcher/inbox.md` (Markdown task list), TASK, DONE, DEL, FIND across scripts and marks; **Win+D** quick capture | `user/neodos/src/dreamnotes.rs`, `fortress/src/input.rs`, `user/display` |
| 708 | USB printer class found (07.01), IEEE 1284 Device ID read (GET_DEVICE_ID), HW call 45; `PRINTERS` (SR `STAMPACI`), the LaserJet model table (PCL, PCL XL, host-based, driverless) | `fortress/src/usb.rs`, `user/neo-print/src/models.rs`, `user/neodos/src/printing.rs` |
| 709 | neo-print.library (alias printer.device): PJL job header (name, copies, duplex, EconoMode, resolution, paper) and PCL 5e raster pages (PackBits); `PRINT <file> TO <file.pcl>` with DUPLEX, SHORT, COPIES, ECONO, 600, LETTER, A5 | `user/neo-print/` |
| 710 | Serbian text printed in Neo's own font (Latin and Cyrillic), the Serbian test page (`PRINT TEST TO`, `EN` for English) | `user/neo-print/src/lib.rs` |
| 363 | `RESTORE <backup> ONLY <file\|prefix*>` and `RESTORE <backup> PROGRAM <name>`: one file or one program's settings and files | `user/neodos/src/timetrip.rs` |
| 814 | Serbian command names in Latin (marks optional) and Cyrillic: `KOPIRAJ`, `SPISAK`, `OBRIŠI`, `PRIKAŽI` and 36 more; argument words `SVE`, `SILOM`, `U`, `OD`; `KOMANDE`; CLIP's Serbian name is now `OSTAVA` | `user/neodos/src/srdos.rs` |
| 813 | `BUGREPORT` (SR `PRIJAVI`), Help › *Report a bug…*: version, date, language, CPU, last stopped program, end of BOOTLOG into `RAM:bug-report.txt` (and DH0:); nothing is sent | `user/neodos/src/bugreport.rs` |
| 811 | The Neo test box: `scripts/testbox/neo-testbox.bat` (Windows, WHPX or TCG), `neo-testbox.sh` (Linux KVM, macOS HVF), README SR and EN, `scripts/make-testbox.sh` | `scripts/testbox/` |
| 789 | Prefs hubs: `PREFS HUBS`, `PREFS <hub>` with the easy choices, `MORE` unfolds the advanced ones in place; new rows Printers, Lock screen and PIN, Secure Boot | `user/neodos/src/prefs.rs` |
| 790 | Deep links `PREFS look/theme` | `user/neodos/src/prefs.rs` |
| 734 | The written manual of the desk and basic programs from the same pages as F1: `scripts/make-program-manual.py` writes `docs/PROGRAMS.md` and `PROGRAMS.sr.md`, the guide build makes HTML and PDF | `scripts/make-program-manual.py`, `docs/PROGRAMS*.md` |
| 696 | First part: the soft shadow under windows (four fading bands; square looks keep the hard one) | `user/display/src/main.rs` |

- Fixed on the way: `RENEWAL` on an installed Neo said *no update file* when the delta on the stick was made for the older set; now a file already at its target counts as *same*.
- Not done: sending a job to a USB printer (bulk OUT), network printers (241), PCL XL and the print panel (711), GDI firmware upload; Notes tile on the desk; Neo BASIC keywords in Serbian (815); per-profile lock password; the rest of 696 (theme radius, inner edge, MUI frames in every window); live preview and Undo bar in the Prefs window; GPT backup and rescue (364).
- Tested in QEMU: boot test (RENEWAL without install, LOCK, CLIP in both scripts, JPEG TEST and QOI, THUMB and DATATYPE for JPEG, PRINTERS, PRINT TEST, KOMANDE and Cyrillic commands, BUGREPORT, NOTE with Cyrillic FIND, PREFS hubs, RESTORE ONLY and PROGRAM, the TLSF and lock self-tests), USB test (RENEWAL and a differential update from the ISO, INSTALL BACK refusing a mixed set, then going back on the installed Neo). Host tests: neo-jpeg against libjpeg fixtures (Pillow) and 2 000 damaged files, neo-print (Device ID, PackBits round trip, the PCL stream read back row by row). The test box script started the S-168 ISO in QEMU on Linux; the Windows .bat is untested. Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bl to 4br.
- About 1 400 h (279 90, 280 120, 342 70, 768 80, 771 60, 777 80, 733 60, 739 140, 821 70, 708 90, 709 110, 710 50, 363 40, 814 70, 813 50, 811 50, 789 70, 790 20, 734 50, 696 30) plus fixes.

## Round 4 of 17 December 2026: GPT rescue, driverless printing, scanning and copies, CPU and GPU profiles, HDR, camera, Knowledge Library, Treasury shelf, fonts, sound map, Wi-Fi (20 steps)

| Step | What | Where |
| --- | --- | --- |
| 772 | Second part: `PACK` compresses with deflate (fixed Huffman codes, LZ77 with a hash chain); ZIP files from Neo now open smaller on Windows | `user/neo-zip/src/deflate.rs` |
| 364 | Partition table rescue: `RESCUE GPT CHECK\|SAVE\|REPAIR\|RESTORE` (SR `SPAS GPT`); CHECK compares both GPT copies and their CRCs, SAVE writes a `.neogpt` file (header, entries, SHA-256), REPAIR writes the good copy over the bad one, RESTORE puts a saved table back after checking the sum, sector size, disk size and disk GUID; REPAIR and RESTORE need YES and the disk name again. Tools › *Partition table rescue*. Inspired by gdisk recovery menu (Rod Smith, Linux, 2009) and TestDisk (Christophe Grenier, 1998) | `fortress/src/install.rs` (`gpt_rescue`), `user/neodos/src/rescue.rs` |
| 630 | PCL XL (PCL 6) output: `PRINT ... XL` writes the page in 64-row bands of 1-bit gray. Inspired by HP PCL XL (HP, 1996) | `user/neo-print/src/pclxl.rs` |
| 711 | Printer status: IPP Get-Printer-Attributes and PJL INFO STATUS read into one status (ready, printing, toner low, out of paper, jam, door open); `PRINTSTATUS`. Inspired by CUPS (Apple, 1999), HP Toolbox | `user/neo-print/src/ipp.rs`, `user/neodos/src/printing.rs` |
| 721 | IPP over USB: `USB` and `PRINTERS` name printers with interface 07.01.04 as driverless | `fortress/src/usb.rs` |
| 751 | PWG raster (8-bit gray, PackBits-like runs) and IPP Print-Job for driverless printers such as the HP LaserJet MFP M139-M142; `PRINT ... IPP`. Inspired by IPP Everywhere (PWG, 2013) | `user/neo-print/src/pwg.rs`, `user/neo-print/src/ipp.rs` |
| 752 | Scanning: eSCL capabilities, status and scan job XML; `SCAN` (SR `SKENIRAJ`) `JOB`, `CAPS`. Inspired by eSCL/AirScan (Apple, 2014), SANE (1996) | `user/neo-print/src/escl.rs`, `user/neodos/src/printing.rs` |
| 753 | Copies from scans: `COPY PRT: <scan.jpg> [<back.jpg>] [IDCARD\|TWOUP] [LIGHTER\|DARKER] [COPIES n] [TO file]`, a page dithered (Bayer 8 x 8) into PCL | `user/neodos/src/printing.rs` |
| 633 | CPU profiles: family, model, stepping and the x86-64 level (v1 to v4); a table from AMD K10 to Zen 5 and Intel Skylake to Panther Lake with tuning hints; `PROFILE` | `fortress/src/cpufeat.rs` |
| 634 | Graphics card profiles: `GFX CARD` names the card's family (Intel Arc Alchemist and Battlemage, AMD RDNA 1-4, NVIDIA Turing to Blackwell), best mode, colour depth, HDR, video codecs, Resizable BAR | `user/neodos/src/main.rs` (`gfx_card`) |
| 629 | HDR from the EDID: the CTA-861.3 HDR static metadata block (PQ, HLG, max luminance) and BT.2020 colorimetry; a line in `GFX`, a boot self-test | `fortress/src/gfx.rs` |
| 738 | Camera permissions: `CAMERA` (SR `KAMERA`) `LIST\|ALLOW\|DENY\|OFF`, list in ENVARC:camera; off for every program by default. Inspired by macOS camera privacy (Apple, 2018) | `user/neodos/src/camera.rs` |
| 741 | USB Video Class webcams named in `USB` and `CAMERA` (picture with the UVC driver later) | `fortress/src/usb.rs` |
| 748 | Knowledge Library first part: `neo-zim.library` (alias `zim.datatype`) reads ZIM files (header, URL and title lists, binary search, uncompressed clusters); `KNOW` (SR `ZNANJE`) `FIND`, `READ`; `BOOT:tools/neo-znanje.zim` built from the program manual by `scripts/make-zim.py`. Inspired by Kiwix (2007) | `user/neo-zim`, `user/neodos/src/know.rs`, `scripts/make-zim.py` |
| 879 | Treasury shelf: `TREASURY` (SR `RIZNICA`) shows the package groups as *Installed* and *Add*, `ADD`, `REMOVE`, `PACK` (tar with SHA256SUMS); ENVARC:shelf. Inspired by the Steam library (Valve, 2003), NixOS (2003) | `user/neodos/src/treasury.rs` |
| 631 | Fonts first part: `neo-font.library` (alias `diskfont.library`) reads TrueType and OpenType (cmap 4 and 12, name table) and checks every Serbian letter, Latin and Cyrillic; `FONTS` (SR `FONTOVI`) | `user/neo-font`, `user/neodos/src/fonts.rs` |
| 887 | Sound map first part: `SOUND MAP` shows the wire from each program (System and Dijana, Gramophone, Wave, Ritam 8, Kiselina 3, Neo BASIC) to a card, moves it, `SAVE\|LOAD <project>`. Inspired by qpwgraph (Linux, 2021), AHI (Amiga, 1996) | `user/neodos/src/soundcards.rs` |
| 626 | Wi-Fi first part: `WIFI` lists wireless cards (PCI class 0280, Intel and others named), airplane mode `WIFI AIRPLANE ON\|OFF` kept in ENVARC:airplane | `user/neodos/src/wifi.rs` |
| 813 | Second part: the Grim Reaper window has a *Report* button that runs `BUGREPORT` with the Guru number | `user/display/src/main.rs` |
| 696 | Third part: a thin light inner edge inside the top and left of rounded windows and a dark one inside the right and bottom | `user/display/src/effects.rs` |

- Fixed on the way: long pull-down menus went past the bottom of the screen; now they are laid out in columns and every item can be clicked.
- Every new command has a menu bar item and a Prefs row (PREFS now 48 rows).
- Not done: sending jobs to a printer (USB bulk or IPP over USB transfer) and the eSCL transfer; zstd and xz in ZIM files (Kiwix files are compressed); the UVC picture; the font rasteriser and shipping DejaVu and Liberation in FONTS:; the Wi-Fi driver itself; the mixer that follows the sound map; the theme radius (696).
- Tested in QEMU: boot test (PRINT XL and IPP, PRINTSTATUS, RESCUE without a disk, PROFILE, GFX CARD, the HDR self-test, KNOW with FIND and READ, CAMERA, TREASURY, SCAN, FONTS, SOUND MAP, WIFI, COPY PRT: IDCARD), USB test (GPT rescue: a broken primary header found and repaired, the table saved to a FAT stick, both copies wiped and restored). Host tests: neo-print (PCL XL, IPP, PWG, eSCL), neo-zim, neo-font (against system fonts). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bs to 4bx.
- About 1 450 h (772 60, 364 120, 630 70, 711 70, 721 20, 751 90, 752 70, 753 60, 633 70, 634 60, 629 60, 738 50, 741 20, 748 130, 879 70, 631 90, 887 70, 626 50, 813 20, 696 30) plus the menu fix 30.

## Round 5 of 17 December 2026: page protection, the PC's level, Neo Zen, start-up editor, cleaning, eggs, Neo BASIC (20 steps)

| Step | What | Where |
| --- | --- | --- |
| 497 | NX (EFER.NXE, copied to every processor): programs' writable pages, stacks, device and shared pages, the kernel's read-only data, data and stacks, and RAM above 4 GiB are never executable (W^X as on ARM) | `fortress/src/arch/x86_64/paging.rs` |
| 498 | Global kernel pages (CR4.PGE, G bit on the kernel's mappings only) | `fortress/src/arch/x86_64/paging.rs` |
| 500 | SMEP and UMIP when the processor has them; SMAP not yet (needs STAC/CLAC around every copy) | `fortress/src/arch/x86_64/paging.rs` |
| 501 | 1 GiB pages for RAM above 4 GiB (below it RAM and device registers share a GiB) | `fortress/src/arch/x86_64/paging.rs` |
| 503 | First part: the *Page protection* line in PROFILE and BOOTLOG; `neo.noprotect` turns all of it off | `fortress/src/cpufeat.rs`, `fortress/src/start_x86_64.rs` |
| 401 | `LEVEL` (SR `NIVO`): Minimum, Optimal or Maximum per part, `LEVEL SET <part> min\|opt\|max\|auto` in ENVARC:level. Inspired by the Windows Experience Index (Vista, 2007) | `user/neodos/src/level.rs` |
| 402 | First part: the level row in Prefs (System) | `user/neodos/src/prefs.rs` |
| 403 | Boot menu entry *Minimum profile (effects off, this once)*: `neo.level=min` | `scripts/make-usb-image.sh`, `fortress/src/cpufeat.rs`, `user/neodos/src/level.rs` |
| 404 | First part: `LEVEL APPLY` sets the effects from the level (Off, Calm, Full) | `user/neodos/src/level.rs` |
| 408 | `LEVEL CHECK` remembers the hardware in ENVARC:hwprint; then one line at start when the processor, cores, memory or graphics card changed | `user/neodos/src/level.rs` |
| 390 | Neo Zen: `ZEN`, `ZEN TIP`, the ten lines as rotating boot screen tips | `user/neodos/src/eggs.rs`, `fortress/src/bootline.rs` |
| 391 | `scripts/zen-check.sh` with `scripts/zen-limits.txt`: kernel and boot image size limits checked in CI, start time and memory reported | `scripts/zen-check.sh` |
| 840 | The motto *Retro but future ready* in About, VER and on the boot screen | `user/display/src/main.rs`, `user/neodos/src/main.rs`, `fortress/src/bootline.rs` |
| 417 | Osternostalgie eggs in Neo DOS: `ROBI`, `PLAN` (the real progress), `MEGABIT`, `SPUTNIK` | `user/neodos/src/eggs.rs` |
| 585 | Yugonostalgia eggs in Neo DOS: `GALAKSIJA`, `GURAJ`, `STAFETA`, `PLAVIVOZ`, `SAMOUPRAVA <command>` | `user/neodos/src/eggs.rs` |
| 273 | `TASKS GROUPS`: System, Yours, Background with processor time | `user/neodos/src/sysmore.rs` |
| 235 | Startup Editor: `STARTUP LIST\|OFF\|ON\|ADD\|REMOVE` on DH0:s/user-startup | `user/neodos/src/sysmore.rs` |
| 255 | `CLEAN` (SR `CISTI`): a list with sizes (TEMP:, DH0:t/, print jobs, screen grabs), `CLEAN DO` removes | `user/neodos/src/sysmore.rs` |
| 259 | Neo BASIC errors: `ON ERROR GOTO` (and `WHEN ERROR GOTO`), `RESUME [NEXT\|line]`, `ERR`, `ERL`, `ERR$` | `user/neo-basic/src/lib.rs` |
| 261 | Neo BASIC text and numbers: `LEFT$`, `RIGHT$`, `MID$`, `INSTR`, `HEX$`, `BIN$`, `VAL`, `ASC`, `UPPER$`, `LOWER$` (Serbian letters too), `FILL$` | `user/neo-basic/src/lib.rs` |

- Fixed on the way: Neo DOS had room for 24 variables only (ENV: and ENVARC: together); now 48. ROADMAP statuses of 868, 875 and 876 said *planned* though coded.
- Not done: SMAP, PCID (499), XSAVE (502); the level page as a window (402), screen size from the level (404); desk animations of the eggs; seconds per start-up line (235); `PRINT_USING` and Neo BASIC's channels (260).
- Tested in QEMU: boot test (page protection self-test, the protection line, LEVEL, LEVEL SET, ZEN TIP, TASKS GROUPS, STARTUP ADD/OFF/LIST, the Minimum profile, CLEAN, GALAKSIJA, PLAN, SAMOUPRAVA, BASIC INSTR and VAL, the motto in VER); with `-cpu max` and 6 GiB: NX, global pages, SMEP, UMIP and four 1 GiB pages. Host tests: neo-basic (text functions with Serbian letters, ON ERROR). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4by.
- About 1 300 h (497 40, 498 20, 500 50, 501 20, 503 20, 401 90, 402 20, 403 50, 404 30, 408 50, 390 40, 391 50, 840 20, 417 60, 585 80, 273 50, 235 70, 255 70, 259 100, 261 90) plus fixes.

## Neo BASIC numbers and text, second part (18 December 2026, step 261)

| Step | What | Where |
| --- | --- | --- |
| 261 | `PRINT_USING "Total: #,###.## din", sum` (also `PRINT USING`): `#` digits, `.` and `,` between `#`s for decimals and thousands, `&` for a whole text, `\` for a plain character; a number too wide fills its field with `*`; more values start the template again, fewer end the line at the first empty field | `user/neo-basic/src/lib.rs` |
| 261 | `FDEC$(v, field, places)`, `IDEC$` (v in 1/10^places, so cents print as `123.45`), `CDEC$` (IDEC$ with thousands marks), `FEXP$` (`1.23E+04`, rounded half up) | `user/neo-basic/src/lib.rs` |
| 261 | `TRIM$`, `PAD$(t$, width)` (negative width aligns right, longer text is cut), `HEX("ff")`, `BIN("101")`, `INSTR_CASE` (capitals ignored, Serbian Latin and Cyrillic too) | `user/neo-basic/src/lib.rs` |
| 261 | `"ana" INSTR ime$` as an operator (SuperBASIC), before comparisons; `DATE` (local seconds since 1970), `DATE$`, `DAY$` in the user's words (`18. decembar 2026.`, `petak`; neo-locale.library) and `TIME$`, each with an optional time; `Host::now` gives the clock (Neo DOS: the wall clock in the TZ zone) | `user/neo-basic/src/lib.rs`, `user/neodos/src/basic.rs` |
| 261 | Marks by language: `Basic::serbian_numbers` gives `1.234,50`; Neo DOS `BASIC` sets it from the shell's language. The template is written the same in every language | `user/neo-basic/src/lib.rs`, `user/neodos/src/basic.rs` |

- Decided (unattended): templates keep the English marks (`#,###.##`) in every language, so one program prints right everywhere; only the output follows the language. Overflow shows `*` in the whole field (Toolkit II style), not Microsoft's `%` prefix.
- Not done: `CLOCK`, `ALARM` (need the desk and timers); `DATE$` and `DAY$` are in Latin letters even when Neo DOS speaks Cyrillic; Neo BASIC still has whole numbers only, so `FDEC$` of a number always shows zero decimals (use `IDEC$` for money in cents).
- Tested: host tests in `user/neo-basic` (`cargo test --target x86_64-unknown-linux-gnu`, 6 tests: PRINT_USING, the FDEC$ family in English and Serbian, TRIM$/PAD$/HEX/BIN/INSTR_CASE, dates and the INSTR operator); `neodos` builds without warnings for x86_64 and AArch64. Boot tests: with the next section.
- About 90 h.

## Neo BASIC files and channels, first part (18 December 2026, step 260)

| Step | What | Where |
| --- | --- | --- |
| 260 | Channels #1 to #7: `OPEN_IN #n, path$` reads, `OPEN_NEW` makes a new file (error if it exists), `OPEN_OVER` makes or empties it, `OPEN` adds to the end; `CLOSE #n` or `CLOSE` for all | `user/neo-basic/src/lib.rs` |
| 260 | `PRINT #n, ...` (everything PRINT can, into the file), `INPUT #n, A$, B` (one line per variable, numbers through VAL), `EOF(#n)`, `FLEN(#n)`, `DELETE path$` | `user/neo-basic/src/lib.rs` |
| 260 | Seven new errors that ON ERROR and ERR see: not found (10), already exists, channel not open, bad channel, end of file, not allowed, disk full (16), in English and Serbian | `user/neo-basic/src/lib.rs` |
| 260 | The carrier gives the files: `Host::file_read`, `file_size`, `file_write`, `file_delete`; Neo DOS answers through its volumes (BOOT:, DH0:, RAM:, USB0: ...) | `user/neodos/src/basic.rs` |

- Fixed on the way: Neo DOS filled in `$name`s on a `BASIC` line too, so `BASIC PRINT A$` and `LEFT$(` lost their `$`; a BASIC line is now left as typed, like FOR's.
- Decided (unattended): the disk call writes whole files, so Neo DOS adds to a file by reading it first; a channel's file can grow to about 8 KiB for now. `PRINT #` gathers up to 256 bytes before each write.
- Not done: typed `INPUT` from the keyboard, `FOP_*`, `FTEST`, file facts, direct access (`BGET`, `GET`, `FPOS`), default folders, wildcard care, the copy family, `CHANNELS`, `FSERVE` (B20 to B27).
- Tested: host tests in `user/neo-basic` (a disk in memory: write, read back line by line until EOF, numbers, OPEN adding, every error, ON ERROR, DELETE); `neodos` builds without warnings for x86_64 and AArch64. Boot tests passed in QEMU without KVM (with steps 261 and 260 together): `test-boot-x86_64.sh` (a new block types PRINT_USING, CDEC$, FEXP$, DAY$, the INSTR operator and a file written to RAM: and read back), `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- `scripts/setup-wsl.sh` now installs `dosfstools` and `gdisk`: `test-usb-x86_64.sh` needs `mkfs.fat` and `sgdisk`.
- About 70 h.

## Neo BASIC files and channels, second part; typed INPUT (18 December 2026, step 260)

| Step | What | Where |
| --- | --- | --- |
| 260 | `FOP_IN`, `FOP_NEW`, `FOP_OVER`, `FOPEN` (adds to the end): open on the first free channel and give its number, or a negative error number (-10 not found, -11 already exists, -13 no free channel...) without stopping the program; `FTEST(path$)` 0 when the file is there | `user/neo-basic/src/lib.rs` |
| 260 | `FPOS(#n)` (where the next read starts; a written file's end) and `CHANNELS` (number, way, file, position, length; Serbian words too) | `user/neo-basic/src/lib.rs` |
| 260 | Typed `INPUT ["question";] A$, B`: one line per variable, `?` as in Microsoft BASIC; `Host::read_line`, which Neo DOS answers from the keyboard as ASK does; error 17 *no keyboard* | `user/neo-basic/src/lib.rs`, `user/neodos/src/basic.rs` |
| 260 | Expressions now reach the `Host` (needed for the FOP functions) | `user/neo-basic/src/lib.rs` |

- Decided (unattended): an `INPUT` with several variables reads one typed line for each (not one line split by commas); the negative numbers the FOP functions give are Neo BASIC's own error numbers, as `ERR` shows them.
- Not done: file facts (`FTYP`, `FDAT`...), direct access (`BGET`, `BPUT`, `GET`, `PUT`, `TRUNCATE`), default folders, wildcard care, the copy family, `FSERVE` (B21 to B27).
- Tested: host tests in `user/neo-basic` (9: FOP functions with a full channel table, FTEST, FPOS, CHANNELS in English and Serbian, typed INPUT and its error); boot test (x86_64): a new block types an answer to INPUT and runs FOP_IN, FTEST and CHANNELS on a RAM: file. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 40 h.

## Seconds per start-up line (18 December 2026, step 235)

| Step | What | Where |
| --- | --- | --- |
| 235 | The start times each line of DH0:s/user-startup (timer ticks, in milliseconds) and keeps the times in DH0:s/user-startup.times; `STARTUP LIST` shows them as `(0.25 s)` after each line | `user/neodos/src/scripts.rs`, `user/neodos/src/sysmore.rs`, `user/neodos/src/main.rs` |

- Decided (unattended): the times live in a file next to user-startup, written at every start that runs it (nothing is written when DH0: is read only); lines that are off or did not run show no time.
- Not done: start later, history (the rest of 235); times for S:Startup-Sequence.
- Tested: boot test (x86_64): a new block adds a line with STARTUP ADD, starts again, and STARTUP LIST shows its seconds. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 20 h.

## Neo BASIC blocks and loops, first part (18 December 2026, step 258)

| Step | What | Where |
| --- | --- | --- |
| 258 | Block `IF c THEN` (nothing after THEN) ... `ELSE` ... `END IF` (or `ENDIF`), nested; `IF c THEN a ELSE b` on one line (B8) | `user/neo-basic/src/lib.rs` |
| 258 | `WHILE`/`WEND`, `REPEAT`/`UNTIL`, `DO [WHILE|UNTIL c]` ... `LOOP [WHILE|UNTIL c]`, `EXIT` (B5) | `user/neo-basic/src/lib.rs` |
| 258 | Named loops as in SuperBASIC: `REPEAT name` ... `END REPEAT name`, `EXIT name` leaves the named loop from deep inside (B4) | `user/neo-basic/src/lib.rs` |
| 258 | `SELECT ON x` with clauses `= 1`, `= 2, 5`, `= 3 TO 9`, `= "text"`, `= REMAINDER`, `END SELECT`; a clause's statements may follow on its line or below it (B7) | `user/neo-basic/src/lib.rs` |
| 258 | Three new errors: block without end (18), EXIT outside a loop (19), loop end without start (20) | `user/neo-basic/src/lib.rs` |

- Decided (unattended): keywords are accepted in full only (`REPEAT`, not `REPeat` shortened to `REP`); shortening is B10, later. `END REPEAT` and `END WHILE` both close a loop; `END` alone still ends the program.
- Not done: procedures and functions (B1 to B3), `NEXT name` for named loops and FOR epilogues, FOR lists (B6), BEGIN/BEND, slicing, `%` integers, long names, labels (B9 to B13). `EXIT` from a WHILE/REPEAT/DO does not close FOR loops opened inside it.
- Tested: host tests in `user/neo-basic` (10: nested block IFs, every loop form, named EXIT, SELECT on numbers, ranges and text, the errors); boot test (x86_64): a new block runs WHILE, SELECT ON and IF ... ELSE typed in Neo DOS. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 80 h.

## Neo BASIC procedures and functions (18 December 2026, step 258 second part)

| Step | What | Where |
| --- | --- | --- |
| 258 | `DEFINE PROCEDURE name(a, b$)` ... `END DEFINE` and `DEFINE FUNCTION`, also `DEF PROC`/`DEF FN` ... `END DEF` and `DEFPROC` ... `ENDPROC`; a procedure is called by its name like a command (`kuca 2, "crvena"`) or with `PROC name(...)`, a function inside expressions (`povrsina(3, 4)`, or `FN povrsina(3, 4)`) (B1) | `user/neo-basic/src/lib.rs` |
| 258 | Parameters are the procedure's own (they hide the caller's variables of the same name until it returns, as in SuperBASIC); `LOCAL a, b$`; `RETURN` leaves early, a function's `RETURN value` gives its value; GOSUB still works inside (B1, B2) | `user/neo-basic/src/lib.rs` |
| 258 | Recursion up to 8 calls deep; a RETURN from inside FOR, WHILE, REPEAT, DO or SELECT closes them; END inside a procedure ends the program; definitions met while running are skipped | `user/neo-basic/src/lib.rs` |
| 258 | Neo DOS keeps the Neo BASIC machine in static memory, not on the 64 KiB program stack, which recursion needs; the built-in functions, PRINT_USING, PRINT # and the file statements run in their own small frames. BASIC inside a BASIC program (`DOS "BASIC ..."`) says Neo BASIC is already running | `user/neodos/src/basic.rs`, `user/neo-basic/src/lib.rs` |

- Found by the boot test: `f(8)` recursion first overflowed Neo DOS's stack (a page fault, Neo DOS stopped); measured frames with objdump: the machine (about 13 KiB) and its copy took 26 KiB of `BASIC`'s frame.
- Decided (unattended): parameters are passed by value only; by reference and the `PAR...` functions (B3) come later. Variables are still one per first letter, so `x` and `xa` are the same (long names are B12).
- Not done: by-reference parameters, `PARTYP` and friends (B3); FOR lists (B6); BEGIN/BEND; slicing; `%`; long names; labels.
- Tested: host tests in `user/neo-basic` (11: procedures by name and PROC, functions with FN, recursion 8 deep, LOCAL, early RETURN, RETURN from SELECT and loops, GOSUB inside, END inside, wrong arguments, too deep); boot test (x86_64): a new block runs `f(8)` recursively (40320) and a procedure with LOCAL. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 90 h.

## Neo BASIC long names (18 December 2026, step 258, B12)

| Step | What | Where |
| --- | --- | --- |
| 258 | Variables by their whole name: `ALPHA` and `A` are two variables (before, only the first letter counted); names up to 24 bytes with letters, digits and `_`, Serbian Latin and Cyrillic letters too (`brojač`, `površina_kuće`); capitals do not matter, Serbian ones included (`BROJAČ` is `brojač`); `ime` and `ime$` are two; up to 64 names a program | `user/neo-basic/src/lib.rs` |
| 258 | Two new errors: name too long (21), too many names (22) | `user/neo-basic/src/lib.rs` |
| 258 | `Basic::empty()` and `Basic::load()`: a carrier keeps one machine and loads programs into it in place; Neo DOS's machine is now a plain static, so no machine is ever built on the stack | `user/neo-basic/src/lib.rs`, `user/neodos/src/basic.rs` |

- Decided (unattended): a program that relied on `ALPHA` being `A` now sees two variables (SuperBASIC and every later BASIC on this page use whole names). The machine as a static costs Neo DOS about 18 KiB of initialised data (the boot image is 1 890 KiB of its 2 560 KiB limit).
- Tested: host tests in `user/neo-basic` (12: whole names, Serbian capitals, `ime` and `ime$`, long-named parameters, both errors, a machine loaded again); boot test (x86_64): a new block types Serbian names in Neo DOS. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 30 h.

## Neo BASIC slicing and FOR lists (18 December 2026, step 258, B9 and B6)

| Step | What | Where |
| --- | --- | --- |
| 258 | Slicing text with `TO` (SuperBASIC, after the ZX81 and Spectrum): `ime$(1 TO 3)`, `ime$(5 TO)`, `ime$(TO 2)`, `ime$(4)`, counted in characters, so Serbian letters are one each; out-of-range parts are cut to the text (B9) | `user/neo-basic/src/lib.rs` |
| 258 | Slicing on the left of `=`: `ime$(1 TO 3) = "Zemun-"` puts the text in place of the part, and the whole grows or shrinks (B9) | `user/neo-basic/src/lib.rs` |
| 258 | `FOR i = 1 TO 5, 10, 20 TO 30 STEP 2`: one loop over several ranges and single values (B6) | `user/neo-basic/src/lib.rs` |

- Decided (unattended): a slice on the left may change the text's length (SuperBASIC keeps the length); arrays do not exist yet, so slicing is for text only.
- Not done: arrays and their slices; `NEXT name` epilogues; by-reference parameters (B3); `%` (B11); labels (B13); short keywords (B10).
- Tested: host tests in `user/neo-basic` (14: slices of Serbian text, out of range, empty, on the left, errors; FOR lists up and down, nested); boot test (x86_64): a new block types slicing and a FOR list in Neo DOS. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 30 h.

## Neo BASIC by-reference parameters, labels, DATA, `%`, BEGIN/BEND and NEXT name (18 December 2026, step 258, B3, B4, B8, B11, B13)

| Step | What | Where |
| --- | --- | --- |
| 258 | Parameters by reference (SuperBASIC): an argument that is only a variable's name gets the parameter's last value back when the call ends; `(x)` in brackets, numbers and expressions go by value. Procedures and functions alike; `name(a)` with the bracket right after the name is the bracketed call, `name (a)` passes `(a)` (B3) | `user/neo-basic/src/lib.rs` |
| 258 | Labels: a line may start with `@name`; `GOTO`, `GO TO`, `GOSUB`, `GO SUB`, `THEN`, `ON ERROR GOTO`, `RESUME` and `RESTORE` take `@name` or a number (B13) | `user/neo-basic/src/lib.rs` |
| 258 | `DATA`, `READ a, b$`, `RESTORE [line or @label]`; quoted items may hold commas; numbers are read as `VAL` reads them; error 23 "out of DATA" (B13) | `user/neo-basic/src/lib.rs` |
| 258 | `count%` is a variable name of its own; a leading `%` before a number is accepted (B11) | `user/neo-basic/src/lib.rs` |
| 258 | `IF c THEN BEGIN` ... `BEND` as a second spelling of a block `IF` ... `END IF`, with `ELSE` inside (B8) | `user/neo-basic/src/lib.rs` |
| 258 | `NEXT name` starts the named `REPEAT` loop's next turn from however deep inside it; a `FOR` met again for the same variable drops the old one, so loops left with `GOTO` do not fill the stack (B4) | `user/neo-basic/src/lib.rs` |

- Decided (unattended): every Neo BASIC number is whole, so `%` only names a variable; a built-in such as `ERL` passed bare is not written back. `PARTYP`, `PARUSE`, `PARNAM$`, `PARSTR$` are not done.
- Not done: arrays (so no `READ` into arrays), FOR epilogues after `NEXT` (B4), short keywords (B10), `PAR...` functions.
- Tested: host tests in `user/neo-basic` (20: NEXT name from inside a FOR, FOR left by GOTO 50 times; by reference with numbers, text, functions and a built-in; labels with GOTO, GO SUB, THEN, ON ERROR and a missing label; DATA with quotes, labels and RESTORE; `%`; BEGIN/BEND with ELSE); boot test (x86_64): a new block types a by-reference call and DATA/READ in Neo DOS. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 30 h.

## Neo BASIC arrays, PAR functions, FOR epilogues, BGET/BPUT/TRUNCATE (18 December 2026, steps 258 and 260, B3, B4, B9, B22)

| Step | What | Where |
| --- | --- | --- |
| 258 | Arrays: `DIM a(10), m(3, 4), g$(5)`, counted from 0 to the size given; one or two sizes; numbers and texts; elements on both sides of `=` and in `READ`; a number array used without `DIM` has 0 to 10 (Microsoft BASIC); errors 24 "out of range" and 25 "out of memory" (room for 2 048 numbers and 128 texts in 16 arrays) (B9) | `user/neo-basic/src/lib.rs` |
| 258 | `PARTYP`, `PARUSE`, `PARNAM$`, `PARSTR$` (Toolkit II) about a procedure's parameter, by its name or place (B3) | `user/neo-basic/src/lib.rs` |
| 258 | `END FOR v` closes a FOR like `NEXT`; lines between the last `NEXT v` and `END FOR v` run only when the loop ends normally (SuperBASIC epilogue); `EXIT v` leaves a FOR past its `END FOR` (B4) | `user/neo-basic/src/lib.rs` |
| 260 | `BGET #n[\pos], a, b$` one byte per variable; `BPUT #n, 72, "ej"` bytes to the file's end; `TRUNCATE #n[\pos]` (B22) | `user/neo-basic/src/lib.rs` |

- Decided (unattended): every size of a text array is a count of texts (Microsoft BASIC); SuperBASIC's last size, the text length, is not used, since every Neo text holds up to 80 bytes. `PARUSE` is 1 for a variable passed by reference and 0 for a value. `BPUT` writes only at the end of a file and `TRUNCATE` copies the kept part out and back, because the disk writes whole files. `GET`/`PUT` (QL internal format), `FTYP`, `FDAT` are not done: Neo files have no type or data space.
- Fixed on the way: the boot test's recursion `f(8)` overflowed Neo DOS's 64 KiB stack again; arguments and by-reference values now live in the machine (`argv`, `back`), not on the stack (`call` frame 1 352 to 584 bytes).
- Not done: whole arrays as parameters, `DIMN`, array slices, short keywords (B10).
- Tested: host tests in `user/neo-basic` (24: arrays of numbers and texts, READ into elements, every error; PAR functions; epilogue found and not found, END FOR, EXIT without END FOR; BGET, BPUT, TRUNCATE over 256 bytes, errors); boot test (x86_64): a new block types an array, END FOR, BPUT and BGET in Neo DOS. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 30 h.

## Neo BASIC errors, the rest of step 259 (18 December 2026, B14 to B18)

| Step | What | Where |
| --- | --- | --- |
| 259 | `WHEN ERRor` ... `END WHEN` (SuperBASIC): the lines inside run when an error happens below; reaching `END WHEN` stops the program with the error at its own line; `WHEN ERROR GOTO` still works (B14) | `user/neo-basic/src/lib.rs` |
| 259 | `ERNUM`, `ERLIN`, `REPORT` (the error in words, Serbian when Neo DOS speaks Serbian), `RETRY [line or @label]` (the failing statement again), `CONTINUE [line or @label]` (on after it) (B15) | `user/neo-basic/src/lib.rs` |
| 259 | `ERR_NF`, `ERR_EX`, `ERR_EF`, `ERR_DF`, `ERR_NO`, `ERR_BP`, `ERR_OR`, `ERR_OM`, `ERR_XP`, `ERR_OV`, `ERR_RO`, `ERR_BL`: -1 when the last error was of that kind (B16) | `user/neo-basic/src/lib.rs` |
| 259 | `TRAP line or @label`, `TRAP` alone off (Commodore BASIC 7.0); `ON ERROR GO TO` with a space (B17) | `user/neo-basic/src/lib.rs` |
| 259 | `HELP` right after a BASIC error in Neo DOS: the line with the failing statement marked `^^^`, what went wrong in plain words with what to try, Dijana's tip; the error line says "HELP tells more". Shown once, then HELP lists commands again (B18) | `user/neo-basic/src/lib.rs`, `user/neodos/src/basic.rs`, `user/neodos/src/main.rs` |

- Decided (unattended): `REPORT` writes to the screen only (no `#channel`); only twelve `ERR_xx` have a Neo error to stand for (no `ERR_NC`, `ERR_IU`, `ERR_BN`...).
- Tested: host tests in `user/neo-basic` (25: WHEN block with CONTINUE, RETRY after a fix, END WHEN stopping at the right line, TRAP and REPORT, ON ERROR GO TO, HELP's marked statement); boot test (x86_64): a new block types an error, HELP and a WHEN ERROR line. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 25 h.

## Neo BASIC file care, the rest of step 260 (18 December 2026, B19 to B27)

| Step | What | Where |
| --- | --- | --- |
| 260 | `OPEN_DIR #n, folder$` and `FOP_DIR(folder$)`: `INPUT #n` gives the names in the folder one by one, `EOF(#n)` after the last (B19, B20) | `user/neo-basic/src/files.rs` |
| 260 | `FNAME$`, `FTYP` (0 a file, 255 a folder), `FUPDT` (when written, from the disk), `FDAT`, `FXTRA`, `FBKDT` (0), of a channel or a name (B21) | `user/neo-basic/src/files.rs` |
| 260 | `PUT #n, 7, "ime"` and `GET #n[\pos], a, b$`: numbers as 8 bytes, texts as a 2-byte length and the bytes (QL style); `FLUSH` (B22) | `user/neo-basic/src/files.rs` |
| 260 | `DATA_USE`, `PROG_USE`, `DEST_USE`, `DLIST`, `DDOWN`, `DUP`, `DNEXT`: default folders; names without a volume go to the DATA_USE folder (B23) | `user/neo-basic/src/files.rs` |
| 260 | `WDIR`, `WSTAT`, `WCOPY`, `WDEL`, `WREN` with `*`, `?` and `#?`; the last three ask for each file "Yes, No, All, Quit" (Serbian "Da, Ne, Sve, Kraj") (B24) | `user/neo-basic/src/files.rs` |
| 260 | `COPY a TO b` (error if b is there), `COPY_O`, `COPY_N`, `COPY_H`, `RENAME`; `COPY a` alone copies into the DEST_USE folder; `SPL`/`SPLF` print with Neo DOS `PRINT` (B25) | `user/neo-basic/src/files.rs` |
| 260 | `NFS_USE "pi", "RAM:share/"`: a short name for a place; `FSERVE` says the Neo network disk is not there yet (step 243) (B27) | `user/neo-basic/src/files.rs` |
| 260 | Neo DOS gives Neo BASIC the volume's file list and file times (`Host::file_list`, `Host::file_time`) | `user/neodos/src/basic.rs` |

- Decided (unattended): Neo files have no QL header, so `COPY_N` and `COPY_H` copy as `COPY`; `GET`/`PUT` use Neo's own byte layout (8-byte whole numbers), not the QL floating point; with no keyboard the asking W... commands stop with "no keyboard" rather than act on every file; a wildcard command takes at most 32 files; the default folders stay between programs, as in Toolkit II; `RENAME` copies and deletes (the disk has no rename call for Neo BASIC); `FSERVE` waits for step 243.
- Tested: host tests in `user/neo-basic` (26: default folders, the copy family, file facts, a folder's channel, GET/PUT, WDEL/WCOPY/WREN with answers, no keyboard, NFS_USE, SPL, patterns); boot test (x86_64): a new block types DATA_USE, COPY, WDIR, OPEN_DIR, FTYP and WDEL with an answer in Neo DOS. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 30 h.

## Neo BASIC short keywords, the last of step 258 (18 December 2026, B10)

| Step | What | Where |
| --- | --- | --- |
| 258 | SuperBASIC's short keywords: `def`/`DEFine`, `proc`/`PROCedure`, `func`/`FUNCtion`, `loc`/`LOCal`, `rep`/`REPeat`, `sel`/`SELect`, `ret`/`RETurn`, any length from the capitals up; a name that only starts like one (`rep1`, `loc$`) stays a name (B10) | `user/neo-basic/src/lib.rs` |
| 258 | `show_keywords` and Neo DOS `BASIC LIST <file>`: the program with keywords written out and the letters you may type in capitals (`def proc` shows as `DEFine PROCedure`), texts and remarks as typed (B10) | `user/neo-basic/src/lib.rs`, `user/neodos/src/basic.rs` |

- Decided (unattended): only seven keywords have short forms (those SuperBASIC shows with lower-case tails); the shortest form is three letters (four for PROCedure and FUNCtion) so that common names stay free. Serbian keywords (`DEFiniši PROCeduru`) wait for the Serbian language pack of Neo BASIC.
- Tested: host tests in `user/neo-basic` (27: a program in short words, names that only start like keywords, three listings); boot test (x86_64): a new block writes a program in short words, lists it and runs a short-word procedure in Neo DOS. Boot tests passed in QEMU without KVM: `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.
- About 10 h.

## Neo BASIC steps 258 to 261: what is left (23 December 2026)

Merged in one branch from the twelve patches of 18 December (`git am`, in order, on `bcddefd`): steps 258 (all of B1 to B13), 259 (all of B14 to B18), 260 (except `FSERVE`) and 261 (except `CLOCK` and `ALARM`), plus step 235 for seconds per start-up line.

- Done and removed from the open roadmap: 258 and 259 in full; 260 files, channels, folders, wildcards, copy family, `GET`/`PUT`; 261 text and number functions, `PRINT_USING`, date words; 235 seconds per line.
- Still open: `FSERVE` (waits for the Neo network disk, step 243); `CLOCK` and `ALARM` (wait for the desk's timers); 262 (programs as tasks), 263 (matrices), 264 (pictures and sound), 265 (editor), 266 (freeze key), 268 (demo), 269 (SymbOS ideas); 235 start later and history.
- Merged with round 6 (PR #278, 23 December 2026): round 6 had its own smaller Neo BASIC for 258, 260 and 235. This branch's interpreter stays; from round 6 it takes `BEEP ms[, hz]` (264), `MAT PRINT` and `MAT a = x` (263, first part; two sizes too), `BASIC RENUM` (265), and round 6's own tests (procedures, named loops, channels, BEEP, RENUM, MAT), now 31 host tests. Round 6's channel calls in `Host` (`open`, `write`, `read_line(ch)`, `close`) are dropped: channels live in the interpreter over `Host::file_*`. Step 235 keeps both: seconds per line (this branch) and time per start script (round 6). The hours of 258, 260 and 235 are counted in both sections; the owner may take round 6's 258 80, 260 70 and 235 20 h off.
- Also fixed: the kernel's "Boot time: the desk and Neo DOS start" line is printed just before Neo DOS starts; printed after, it could land inside the `BOOT:>` prompt on another processor and break the boot test's USB typing check.
- The size estimate for the 258 to 269 group (19 pm) is not yet reduced; it needs a re-estimate by the owner.
- Tested: 31 host tests in `user/neo-basic` pass (`cargo test --target x86_64-unknown-linux-gnu`). Boot tests were run in the patch session (QEMU without KVM): `test-boot-x86_64.sh`, `test-boot-aarch64.sh`, `test-usb-x86_64.sh`. Real PC: not tried.


## Round 6 of 18 December 2026: USB sound, testing with notes, screen pictures by key, Dijana's welcome and log off, calendar, energy, Neo BASIC (20 steps)

| Step | What | Where |
| --- | --- | --- |
| 689 | USB sound: USB Audio Class 1 and 2 descriptors, `SET_INTERFACE`, the sample rate, unmute; an isochronous OUT endpoint on xHCI (Configure Endpoint, Isoch TRBs, a ring of 256 slots); SOUND, SOUND TEST, FRULA, BEEP and Talas fall back to it when there is no HD Audio output. Tested on QEMU's usb-audio (UAC 1); UAC 2 and high speed wait for the WRX80 | `fortress/src/usbaudio.rs`, `fortress/src/usb.rs`, `fortress/src/hda.rs` |
| 691 | Second part: `TESTER GO` (SR `KRENI`) task by task with a comment, `NOTE`, notes in the Markdown and in a TXT for Windows, `EXPORT` to USB0: (DH0: without a stick) | `user/neodos/src/tester.rs` |
| 898 | Win+Shift+P a picture (24-bit BMP), Win+Shift+R a recording; `GRAB TO TEMP\|DH0\|USB0\|AUTO` (ENVARC:grabto), `GRAB BMP`; Dijana tells where | `fortress/src/grab.rs`, `fortress/src/input.rs`, `user/display/src/main.rs` |
| 899 | Dijana's welcome at the desk's start and after the lock, by the hour; the first window's new text | `user/display/src/main.rs`, `user/neodos/src/main.rs` |
| 900 | `LOGOFF` (SR `ODJAVA`), Neo menu › Log off: the log off screen, then the lock | same |
| 274 | `>`, `>>`, `> NIL:`, pipes `a \| b \| c` through `PIPE:` (RAM:t/pipe), `GREP` after a pipe | `user/neodos/src/redirect.rs` |
| 218 | `CLIPS` (SR `ISECCI`): the last twelve clips, `PIN`, `UNPIN`, `CLEAR`, a clip back by number | `fortress/src/clip.rs`, `user/neodos/src/clip.rs` |
| 215 | `DISC MOUNT <image>` as `CD0:` (DIR, TYPE, COPY inside), `EJECT` | `user/neodos/src/disc.rs` |
| 578 | `CALENDAR` (SR `KALENDAR`): day, week, month, year; Serbia's holidays with the Sunday rule and the Orthodox Easter (1900 to 2099), working days | `user/neodos/src/calendar.rs` |
| 579 | `ENERGY` (SR `ENERGIJA`): watts from the package energy counter (AMD RAPL, Intel RAPL by model; kernel call 46), the cost of a month at `ENERGY PRICE` | `fortress/src/energy.rs`, `user/neodos/src/energy.rs` |
| 577 | `OFFLINE` (SR `BEZMREZE`): ON, OFF or hours; NTP, PING, TRACE, NSLOOKUP wait, NOTIFY keeps quiet, no on-network script | `user/neodos/src/offline.rs` |
| 759 | `SPELL` (SR `PRAVOPIS`): common mistakes in Serbian (both scripts) and English, `FIX` keeps the old file | `user/neodos/src/spell.rs` |
| 761 | `SHEET` (SR `TABLICA`): CSV with `;` or `,`, decimal comma, formulas with cells, `SUM`/`ZBIR`, `AVG`, `MIN`, `MAX`, `COUNT`, amounts to the para, `SAVE` | `user/neodos/src/sheet.rs` |
| 258 | Neo BASIC: `DEFine PROCedure`/`END DEFine`, called by name; `REPeat name`/`END REPeat`/`EXIT name`; QL short keywords | `user/neo-basic/src/lib.rs` |
| 263 | Neo BASIC: `DIM`, array elements, `MAT A = x`, `MAT PRINT` | same |
| 260 | Neo BASIC: `OPEN_IN`, `OPEN_NEW`, `OPEN … FOR INPUT\|OUTPUT\|APPEND`, `PRINT #`, `INPUT #`, `EOF`, `CLOSE` | same, `user/neodos/src/basic.rs` |
| 264 | Neo BASIC: `BEEP ms, hz` | same |
| 265 | `BASIC RENUM <file> [start] [step]` | same |
| 503 | The rest: *Neo, Minimum profile* in the installed disk's start menu | `loader/src/main.rs` |
| 235 | The rest: STARTUP shows how long each start script took | `user/neodos/src/main.rs` |

- Fixed on the way: the stack of Neo DOS was too small for RENUM next to a Neo BASIC machine (the line splitter no longer builds one); the tester's task list on the ISO was still the one of S-165 (now the 22 tasks of 4bz).
- Not done: USB sound recording and the volume mixer, UAC 2 tested only by code; the welcome as a real login with profiles (1.1); `SELect ON`, `LOCal`, functions with parameters, `PRINT_USING`; the Meter's energy page and the Eco profile; Hunspell dictionaries; the Sheet view as a window; the Paper look.
- Tested in QEMU: boot test (redirection, pipes, CLIPS, CD0:, USB sound into a WAV file, TESTER GO with notes and TXT, Win+Shift+P to a BMP, GRAB TO and BMP, welcome and LOGOFF, CALENDAR, ENERGY without a counter, OFFLINE, SPELL FIX, SHEET, BASIC arrays, channels and RENUM). Host tests: neo-basic (procedures, loops, arrays, channels, BEEP, RENUM). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4bz.
- About 1 280 h (689 260, 691 50, 898 70, 899 40, 900 30, 274 90, 218 50, 215 60, 578 70, 579 60, 577 40, 759 50, 761 90, 258 80, 263 40, 260 70, 264 20, 265 40, 503 10, 235 20, menus and docs 40).
## Round 8 of 23 December 2026: nine new looks, the look chooser, your own pointer, larger screen and text, the reader line, the Time Traveller's car, Help feedback, Quill export (20 steps)

Each step has an easy entry (end user) and a power layer underneath (power user).

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 304 | Ambient look: MorphOS grey-blue, soft titles | View › Choose a look › Ambient, or Win+L | `SETENV SAVE look ambient`, `LOOKMENU 9` |
| 305 | AmigaOS 4 and AROS looks: blue gradient titles (AmigaOS 4), AROS grey and blue | pick it in the chooser | `SETENV SAVE look os4` / `aros`; `neo-look.library` LOOKS 9 and 11 |
| 306 | Workbench look: grey-blue with orange, woven desk, square windows | pick it in the chooser | `look workbench`; the weave is wall pattern 3 of the palette |
| 307 | Gold Cabinet look: black and gold, arcade cabinet colours | pick it in the chooser | `look gold`; the pointer turns gold (370) |
| 308 | Spectrum look: cyan border, four stripes on titles, `CLASH` with loading stripes and attribute clash | pick Spectrum, type `CLASH` | border width and the 300-tick clash in the palette; desk tag 41 `LOOK_FX` |
| 309 | GEOS look (dotted desk, lined titles) and SymbOS; the chooser in two columns with a live small preview of each look | View › Choose a look shows every look as a picture | `LOOKMENU 1..17`, `SETENV SAVE look geos\|symbos` |
| 285 | AmigaOS 4 colours for the ICE family's gradients (title2 in the palette) | nothing to do: it is the look | `Palette.title2` for any look |
| 316 | Grey Office 2000 look | pick it in the chooser | `look office2000` |
| 267 | ICE stipple desk (Q3), green ICE pointer (Q9) | `ICE STIPPLE ON` | `ENVARC:icestipple`; desk tag 41 a0 2 |
| 370 | The pointer in the look's colours, always with a visible edge | nothing to do: on by default | `POINTER THEME OFF` (`ENVARC:pointertheme`), desk tag 43 |
| 371 | Pointer editor: 12 x 19 grid, previews 1x, 2x, 3x, Save, Arrow | View › Pointer editor, click cells, Save | `POINTER SHOW\|SET <row> <cells>\|SAVE [code]\|RESET`, `DH0:pointer` (base64 rows), desk tag 42 |
| 155 | The whole desk larger, 100 to 300 %, as far as the screen allows (desk stays at least 800 x 600) | Neo › Accessibility, `ACCESS SCALE 150` | `ENVARC:access` scale=; the compositor draws each desk pixel larger (nearest pixel); desk tag 44 a0 1 |
| 156 | The reader line: names what is under the pointer (menu, window, button, Bar item, clock, Dijana) | `ACCESS READER ON` | desk tag 44 a0 2; the words come from the desk's own map, ready for Orca later |
| 157 | Larger text in Neo DOS and the reader line, apart from the scale | `ACCESS TEXT 2` | terminal `ESC # 1\|2\|3`; desk tag 44 a0 3 |
| 158 | The large profile: scale, text and pointer large in one switch | `ACCESS LARGE ON` | OFF restores the settings saved in `ENVARC:accessbefore` |
| 365 | The Time Traveller show: the car drives while BACKUP writes, the brass machine before RESTORE | just run BACKUP | desk tag 45; still (no motion) with reduced motion |
| 369 | Help learns where it falls short: *Did not help* button, `HELP FEEDBACK`, `HELP REVIEW` | click *Did not help* in an open topic | `HELP NOTHELPED <topic>`, `DH0:helpnotes` (nothing is sent), desk tag 46 |
| 194 | Quill: three modes (text, Markdown, HTML), `QUILL NEW`, `QUILL MODE` | View › Quill, `QUILL NEW note.md` | `QUILL MODE <file> TEXT\|MARKDOWN\|HTML` (a new file beside the old one) |
| 195 | Quill Markdown view: headings, lists, bold, links in words | `QUILL VIEW note.md` | the same parser feeds the exports |
| 197 | Quill export: HTML, EPUB 3, PDF (A4, Helvetica, page numbers) | `QUILL EXPORT note.md PDF` | `… EPUB\|HTML TO <out>`; EPUB through `neo-zip.library` |

- Where: `user/neo-look/src/lib.rs` (17 looks), `user/display/src/main.rs` (palettes, wall patterns, the chooser, pointer colours and editor, scale, reader line, Time Traveller strip, *Did not help*), `user/terminal/src/main.rs` (text size), `user/neodos/src/{looks,pointer,access,timetrip,helpfb,quill}.rs`, `user/neo-rt/src/lib.rs` (desk tags 41 to 46).
- Fixed on the way: Quill's Markdown inline parser stepped bytes and broke on Serbian letters (now by characters); a help line mixed Serbian and English.
- Not done: 196 (WebKit view, waits for the browser engine); the Quill window (Neo Kit 617 to 619); Orca and AT-SPI2 speech; 316's access letters and Tab order; Gold Cabinet gamepad moves and coin sounds; the Spectrum font and 128 menu; the GEOS page view; SymbOS's Start button; ICE Q6 to Q8, Q10, Q11; the boot screen for the new looks (it shows Neo Silver); the scale is limited by the screen (1920 x 1080 up to 180 %).
- Tested in QEMU: boot test; screenshots of Spectrum (border, striped titles), Workbench with text size 2, ICE with stipple and the green pointer; serial: QUILL NEW, VIEW, EXPORT PDF, EPUB, HTML, MODE; HELP NOTHELPED, FEEDBACK, REVIEW; POINTER, POINTER SET; ICE STIPPLE ON; ACCESS. Scale above 100 % needs a screen larger than 800 x 600, so it waits for the real PC. Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4cc.
- About 1 300 h (304 50, 305 60, 306 50, 307 40, 308 90, 309 110 with the chooser, 285 20, 316 30, 267 50, 370 50, 371 110, 155 120, 156 90, 157 50, 158 30, 365 70, 369 60, 194 60, 195 50, 197 140, menus and docs 40).

## Round 9 of 24 December 2026: ten new looks, the time machine of looks, Theme Central, Gramophone skins and visualisation (20 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 317 | Glass: title bars of glass, the desk shows through, a light sheen | View › Choose a look › Glass | `GLASS SOLID ON` (reduced transparency), `ENVARC:glasssolid` |
| 318 | Retro Window: teal desk, grey 3D windows, three variants | pick it in the chooser | `RETRO 31\|95\|ME` (`ENVARC:retromode`) |
| 319 | Clear Grey: Clearlooks title bars with the green-grey line | pick Clear Grey | `SETENV SAVE look mate` |
| 320 | Soft Dock: light, rounded, blue accent | pick it in the chooser | `look softdock` |
| 321 | Frost: dark frosted glass over a dusk desk | pick it in the chooser | `look frost`, `GLASS SOLID` |
| 322 | GEM Look: green desk, dotted title bars, square black and white windows; menus that drop on touch | pick GEM | `GEM DROP ON` (`ENVARC:gemdrop`) |
| 323 | MiNT Look: TOS in colour, 3D bevels, a blue gradient title | pick it in the chooser | `look mint` |
| 324 | Press Desk: grey pasteboard, white pages, a millimetre ruler under every title | pick it in the chooser | `look pressdesk` |
| 376 | Lilac Pad: lilac sky and a tilted tiled floor to the horizon | pick it in the chooser | `look lilac`; the floor is wall pattern 4 |
| 377 | Turbo Black: 8-bit (black, red grid) and 16-bit (blue, chrome titles) in one look | pick it, then `TURBO 16` | `TURBO 8\|16` (`ENVARC:turbomode`) |
| 378 | Night Cat: black and red-orange, heavy bevels, purple variant | pick it in the chooser | `NIGHTCAT PURPLE\|ORANGE` (`ENVARC:nightcat`) |
| 381 | The console looks in the chooser (three columns, 27 looks) and the time machine | View › Choose a look | `LOOKMENU 1..27` |
| 312 | Gramophone CD player skins: Platinum, Silver Remote (CDTV), Blue Disc (CD32), Gold Lines (3DO), with a compact disc | `GRAMOPHONE SKIN cdtv` | `ENVARC:gramskin`, desk tag 41 a0 8 |
| 328 | The music tile's own skins (palm wood, follow the look) | `GRAMOPHONE SKIN wood` | the skin list in `GRAMOPHONE` |
| 441 | The Gramophone follows the look and plays its visualisation: QL bars (ICE), copper (Amiga looks), gold sparks (Gold Cabinet), accent bars | nothing to do: it follows the look | `GRAMOPHONE SKIN look` |
| 439 | Theme Central: ten colours of the look on now, a click on a chip changes it live, Save, Back | View › Theme Central | `THEME CENTRAL <10 colours>` writes `DH0:central.theme`, `THEME LOAD` brings it back |
| 440 | Time machine of looks: 24 systems by year, one click | View › Time machine of looks | `ERA <year>` (SR `DOBA`), `neo_look::ERAS` |
| 159 | Captions also for Wave, BASIC BEEP, CLASH and the Time Traveller | `ACCESS CAPTIONS ON` | `access::caption` in each sound |
| 754 | December refresh of the learning docs: LEARNING, the README section | read docs/LEARNING.md | the monthly checklist in LEARNING.md |
| 755 | *Where we are* row for the end of December 2026 | docs/LEARNING.md › Month by month | numbers from this report |

- Where: `user/neo-look/src/lib.rs` (27 looks, `ERAS`, host tests), `user/display/src/main.rs` (palettes, glass, GEM dots, rulers, Lilac floor, Turbo grid, Clearlooks titles, three-column chooser, Theme Central, the time machine, GEM menus on touch), `user/display/src/roots.rs` (skins, the compact disc, the visualisation), `user/neodos/src/looks.rs` (RETRO, TURBO, NIGHTCAT, GEM, GLASS, GRAMOPHONE, ERA, THEME CENTRAL), captions in `talas.rs`, `basic.rs`, `timetrip.rs`.
- Not done: a true blur of the windows behind Glass and Frost (needs the GPU); Soft Dock's dock layouts and Frost's launcher; the Neo GEM font and TOS 2 touches; MiNT's colour icons; Press Desk's guides in Quill and NeoPhoto; Lilac Pad's round buttons and shoulder keys, Turbo Black's pad maps, Night Cat's keypad overlay; Arcade Hall skins (379) and consoles (380); the icon and pixel editors of Theme Central; skins for Disc mode, Meter and Calculator.
- Tested in QEMU: screenshots of Theme Central over Glass, the time machine over GEM (dotted titles, green desk), Lilac Pad's floor with the CDTV Gramophone playing a compact disc; host tests of neo-look (every word finds its look, eras by year).
- About 1 150 h (317 70, 318 60, 319 30, 320 30, 321 40, 322 80, 323 30, 324 50, 376 60, 377 60, 378 40, 381 30, 312 70, 328 30, 441 70, 439 120, 440 70, 159 20, 754 20, 755 10, menus and docs 60).

## Round 10 of 24 December 2026: the animated corner, residents, sound sets, the Paper look (20 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 600 | The animation layer: a 128 x 72 corner under the Meter (or under the Calculator on a large desk), ten pictures a second with Full effects, two with Calm, still with Off or reduced motion | on by itself | `ANIM ON\|OFF` (SR `ANIMACIJA`), `ENVARC:anim` |
| 601 | Yugonostalgia: the pushed car, the council's hands, Galaksija's READY | `ANIM yugo` | scene 1 |
| 602 | The Cyrillic look: the piglet on the spit turns golden, then the Kolo | Ја волим Србију look | scene 2 |
| 603 | Roots: the record at 33 and 45 and the speaker | Roots look | scene 3 |
| 604 | Brass Works: cogs and steam | `ANIM brass` | scene 4 |
| 605 | Retro and zine: scanlines and turning pages | `ANIM retro` | scene 5 |
| 606 | The Platinum Ball for Neo Silver | Neo Silver | scene 6 |
| 607 | ICE: QL colours and the Microdrive tape | ICE looks | scene 7 |
| 608 | One scene for every other look in its colours | any other look | scene 8 |
| 609 | Sound sets for the looks: six sets, six moments, an error in Neo DOS plays its sound | `SOUNDSET AUTO` | `SOUNDSET <set>`, `SOUNDSET PLAY <moment> [<set>]` (SR `ZVUCI`); quiet by default |
| 610 | Animations follow the music: Wave, Ritam and Kiselina send the beat, the Gramophone counts as 120 a minute; the frame lights on the beat and three bars jump | play a clip | desk tag 48, a0 3, a1 the beat and the length |
| 611 | Help: the *looks* topic tells of the corner and the residents; docs THEMES and RESIDENTS | Help › *looks* | `HELP looks` |
| 620 | The resident picker | View › *Resident (next)* | `RESIDENT <name>\|NEXT` (SR `STANAR`), desk tag 47 |
| 621 | The Mangalica piglet, twelve pictures | `RESIDENT piglet` | `user/neo-gfx/src/residents.rs` |
| 622 | The cat | `RESIDENT cat` | made by `scripts/make-residents.py` |
| 623 | The chimpanzee | `RESIDENT chimp` | `assets/residents/residents-sheet.png` |
| 624 | The Bar logo follows the resident (NB monogram for none) | nothing to do | `RESIDENT none` |
| 577b | The Paper look of the Offline day over any look | `OFFLINE ON` | `PAPER ON\|OFF` (SR `PAPIR`), desk tag 41 a0 11 |
| 578b | The calendar's time zoom one level at a time, kept between starts | `CALENDAR IN`, `CALENDAR OUT` | SR `KALENDAR UVECAJ\|UMANJI`, `ENVARC:calzoom` |
| 579b | The processor's draw in watts in the Meter, next to the processes (where the energy counter answers) | look at the Meter | the same sum as `ENERGY`, kernel call 46 |

- Where: `user/display/src/anim.rs` (new), `user/display/src/main.rs` (residents, the Bar head, Paper, watts, menus), `user/neo-gfx/src/residents.rs` (new, generated), `user/neodos/src/soundset.rs` (new), `looks.rs` (RESIDENT, ANIM, PAPER), `talas.rs` (the beat), `calendar.rs` (IN and OUT).
- Not done: animated backdrops (612, last by the owner's rule); sound sets made from recorded samples and for every look on its own (now six sets shared by look families); the residents' walk and their sounds; the watts on ARM; the desk's own calendar window with pinch zoom.
- Tested in QEMU: screenshots of the cat and the chimpanzee on the Bar, the Platinum Ball corner under the Meter, the Paper look over the desk; Ritam sends the beat; the watts stay hidden in QEMU (no energy counter).
- About 1 080 h (600 80, 601 to 608 8 x 45, 609 90, 610 60, 611 20, 620 50, 621 to 623 3 x 60, 624 40, 577b 60, 578b 30, 579b 40, menus and docs 70; about 6.75 person-months).

## Round 11 of 24 December 2026: settings in one file, the Shelf, tracks, news, a robot voice, Quill letters and mail, .xlsx, screen savers, trust colours, Concert (20 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 358 | Neo Recipe: every setting of yours in one text file, applied again on another Neo | `RECIPE SAVE`, then `RECIPE APPLY` on the other PC | `RECIPE SHOW <file>`, `RECIPE APPLY <file> PRETEND` (SR `RECEPT`) |
| 192 | The Shelf: park files while you work, copy them all at once | `SHELF ADD <file>` | `SHELF COPY TO <folder/>`, `REMOVE <n>`, `CLEAR` (SR `POLICA`), `DH0:shelf.list` |
| 211 | GPX tracks: points, distance, climb, time, pace | `GPX <file.gpx>` | track and route points, ISO times |
| 212 | Addresses in a text with an OpenStreetMap link each | `STREETS "<text>"` | `STREETS <file>` (SR `ULICE`; `ADDRESS` is the scripting bridge of step 239); Serbian and English street words |
| 284 | News from a saved RSS or Atom feed | `NEWS <file.xml>` | `NEWS SET <file>` (ENVARC:newsfile; SR `VESTI`) |
| 275 | A small robot voice made vowel by vowel, also as captions | `SPEAK Zdravo` | SR `GOVORI`; kernel call 40 |
| 270 | A module's header (ELF, processor, kind), size and SHA-256, and whether BOOT:'s list knows it | `MODCHECK <file>` | SR `PROVERIMODUL`; BOOT:SYSTEM.sha256 |
| 760 | Quill's *Official letter* template with today's date, Serbian or English | `QUILL LETTER <file.md>` | then `QUILL EXPORT … PDF` |
| 200 | A document as mail: an .eml with a text part and an HTML part | `QUILL MAIL <file> TO <address>` | `SUBJECT <words>` |
| 761b | Sheet reads .xlsx files (the first sheet, formulas kept) | `SHEET <file.xlsx>` | up to 64 KB; neo-zip |
| 761c | Sheet writes .xlsx files | `SHEET <file.csv> SAVE <out.xlsx>` | numbers, words and formulas with values |
| 759b | Spelling with ekavian or ijekavian | `SPELL IJEKAVSKI` | `SPELL EKAVSKI\|OBA` (ENVARC:izgovor), 30 yat pairs |
| 772c | Archives as folders (M21) | `DIR <file.zip>/` | `DIR <file.zip>/docs/`, `TYPE <file.zip>/<member>` |
| 283 | Screen savers for every look: Stars, Boing, Clock | `SAVER BOING`, View › *Screen saver (try)* | `SAVER <minutes>`, `SAVER TEST`, `SAVER OFF` (SR `CUVAR`); desk tag 49 |
| 574 | The Dot look's light strip on the Bar that pulses with notes and music | `GLYPH ON` | desk tag 49 a0 4 and 7 |
| 359 | Trust colours: a stripe on each title bar, blue system, green your programs, orange from outside | `TRUST ON`, View › *Trust colours* | SR `POVERENJE`; desk tag 49 a0 5 |
| 313 | Concert mode: a full-screen light show while music plays, ends on a move | `CONCERT ON`, View › *Gramophone › Concert* | SR `KONCERT`; desk tag 49 a0 6 |
| 573 | A program's own look while it runs in front | `LOOK FOR <program> <look>` | ENVARC:look_<program>, `LOOK FOR <program> OFF` |
| 575 | The VOODOO egg: a spinning wire cube and a nod to the first 3D cards (no 3dfx art) | `VOODOO` | eggs.rs |
| 576 | The slogan of the day in the style of 1980s computer ads | `SLOGAN` | `SLOGAN ALL` |

- Where: `user/neodos/src/moderns.rs` (new: RECIPE, SHELF, GPX, NEWS, SPEAK, STREETS, MODCHECK), `quill.rs` (LETTER, MAIL), `sheet.rs` (.xlsx in and out), `spell.rs` (yat pairs), `zip.rs` (archives as folders), `looks.rs` (SAVER, GLYPH, TRUST, CONCERT, LOOK FOR), `eggs.rs` (VOODOO, SLOGAN, the plan at 3.7 %), `user/display/src/savers.rs` (new: savers, light strip, trust colours, Concert).
- Not done: the Shelf and News on the desk as widgets; real speech (formants per consonant, Serbian rules); the map for GPX and STREETS; module signatures; Concert's projectM and lyrics; trust colours for Linux box windows (no box yet); the light strip's patterns per event.
- Tested in QEMU: RECIPE SAVE and SHOW, SLOGAN, MODCHECK on Neo DOS itself (known to BOOT:'s list), STREETS with two addresses, VOODOO, the Boing saver (screenshot), trust colours on a title bar.
- About 1 130 h (358 60, 192 50, 211 70, 212 50, 284 50, 275 70, 270 50, 760 40, 200 60, 761b 80, 761c 60, 759b 40, 772c 60, 283 90, 574 40, 359 50, 313 60, 573 50, 575 20, 576 20, menus and docs 60; about 7.1 person-months).

## Round 12 of 24 December 2026: Neo BASIC in Serbian, Tab, scripts that drive programs, macros, the Plumber, favourites, pictograms, tables, the outbox (20 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 815 | Neo BASIC keywords in Serbian and English, Latin and Cyrillic: a program written in Serbian runs, and any program is shown in the language picked | `BASIC 10 ZA I = 1 DO 3: STAMPAJ I: SLEDECI I` | `BASIC SHOW <file> EN|SR|CIR`, `LANG KEYWORDS SR` (ENVARC:basickw); neo-basic `keywords()`, 25 pairs |
| 980 | Tab completes a command's name, Serbian and English names alike | type `plu`, press Tab | Tab twice lists what fits |
| 239 | The scripting bridge: drive a program's commands by its port name; a script needs your yes once per port (the Lock prompt in words) | `ADDRESS QUILL NEW <file>` | `ADDRESS ALLOW <port>|ALL`, `ADDRESS FORGET`, 14 ports in two languages (SR `ADRESA`) |
| 240 | *Watch me*: what you type kept as a macro and played back | `MACRO RECORD m1` … `MACRO STOP`, `MACRO PLAY m1` | `MACRO LIST`, DH0:macros/ (SR `MAKRO`) |
| 983 | The macro recorder writes Neo BASIC | `MACRO BASIC m1` | a .bas of `DOS` lines to change by hand |
| 345 | GEM's TTP: a command asks for its parameters and offers the last ones | `TTP dir` | ENVARC:ttp_<command> |
| 165 | Plumber rules: a kind of text and the command for it | `PLUMB RULES` | `PLUMB ADD <url|mail|address|.ext|word> <command with {}>`, DH0:plumbing first, 13 rules of Neo's |
| 166 | Plumbing a text: a link to Voyager, an address to the map, a file to its program | `PLUMB https://neo.rs` | SR `POSALJI`; the kind decides (url, mail, address, file ending, word) |
| 994 | Eight favourite programs as big tiles | `FAVS ADD Gramofon`, `FAVS` | `FAVS RUN <n>`, `FAVS REMOVE`, ENVARC:favs (SR `OMILJENI`) |
| 997 | Neo's own pictograms with Serbian and English names | `PICTO kafa` | `PICTO LIST`, 24 drawn in 8 by 8 dots (SR `PIKTOGRAM`) |
| 244 | The first-start questions: language, look, motto of the day | `STARTER` | answers kept in ENVARC: (SR `POCETAK`) |
| 256 | Tables from a .csv: filtered, sorted, chosen columns | `TABLE <file.csv>` | `WHERE c=v`, `SORT c` (numbers as numbers), `COLS a,b` (SR `TABLICA`) |
| 198 | The outbox: letters wait before they go and can be taken back | `OUTBOX ADD <file.eml> 2` | `OUTBOX`, `OUTBOX UNDO <n>`, `OUTBOX SEND` (SMTP later; SR `ODLAZNA`) |
| 199 | Letter and mail templates with fields | `TEMPLATE USE hvala <file> TO Jovane` | {date} {name} {to} {place}, your own in DH0:templates/ (SR `SABLON`) |
| 214 | Meeting and assembly points with map links | `MEETPOINT SET Izlet "Trg Republike 1, Beograd"` | `MEETPOINT`, `MEETPOINT <name>` (SR `ZBORNO`) |
| 242 | The layers of a union name and which one holds a file | `ASSIGN LAYERS W:` | `ASSIGN LAYERS W: <file>` |
| 923b | *What now?* after the last error, in words | `WHATNOW` | SR `STASAD`; unknown command, missing file, others |
| 351 | Tidy-up after a program: its ENV: temporaries go when it ends | automatic | `ENV:<program>.tmp…` |
| 213 | A map link in a Quill or Letter file | `QUILL MAP <file> "Kalemegdan, Beograd"` | OpenStreetMap search link |
| 215b | Disc images as folders | `DIR <image.iso>/` | `TYPE <image.iso>/<file>`: mounted as CD0: by itself |

- Where: `user/neodos/src/bridges.rs` (new: ADDRESS, MACRO, TTP, PLUMB, FAVS, PICTO, STARTER, TABLE, OUTBOX, TEMPLATE, MEETPOINT, WHATNOW, tidy-up, QUILL MAP, images as folders), `user/neo-basic/src/lib.rs` (keywords in two languages, with a host test), `basic.rs` (BASIC SHOW, LANG KEYWORDS), `main.rs` (Tab completion, the queue of commands, the dispatcher), `scripts.rs` (ASSIGN LAYERS).
- Fixed on the way: round 11's street finder is `STREETS` (SR `ULICE`), so `ADDRESS` is the scripting bridge as step 239 says; the disk self-test counted a page-table frame for heap growth as a leak.
- Not done: ports of running programs over Exec-N and Lua (239 rest), the macro recorder for mouse actions (240 rest), the Plumber in Cabinet Pro and Quill clicks (166 rest), the Favourites page on the desk (994 rest), the pictogram font in FONTS: and the Talk button (997 rest), SMTP sending (198 rest), the What now? window (923 rest).
- Tested in QEMU: PICTO (kafa, kuća), FAVS ADD and the tiles, PLUMB of a link and of an address, MACRO RECORD, STOP and BASIC, BASIC in Serbian keywords (1 to 3) and BASIC SHOW in Cyrillic, Tab on `plu`, WHATNOW after an unknown command, TEMPLATE USE, MEETPOINT, LANG KEYWORDS, ADDRESS typed and refused from a script, ASSIGN LAYERS, TABLE with WHERE and SORT, OUTBOX ADD, list and UNDO, QUILL MAP, DIR and TYPE inside a disc image, STARTER (its answers ran SETENV and PAPER), TTP with the last parameters offered again, FAVS RUN, MACRO PLAY, PLUMB ADD and RULES, Tab listing the names that fit. Not tried yet: OUTBOX SEND and the tidy-up (no program here sets `.tmp` values yet).
- About 950 h (815 60, 980 40, 239 60, 240 50, 983 30, 345 40, 165 40, 166 40, 994 50, 997 50, 244 40, 256 60, 198 40, 199 40, 214 30, 242 40, 923b 40, 351 30, 213 20, 215b 30, menus, help and docs 60, fixes 20; about 5.9 person-months).

## Round 100 of 31 December 2026: Quill as a small Word (1600 to 1611)

![Quill on the page](img/quill/quill-page-en.png)

| Step | End user | Power user |
| --- | --- | --- |
| 1600 | fonts, colours and pictures stay when you save; a plain note stays a plain note, a formatted one goes into an `.odt` beside it, a `.docx` stays a `.docx` | attributes in Markdown (`{.center}`, `[words]{size=16}`), the same text both ways through `neo-office` 0.2; `QUILL SAVE … AS ODT\|DOCX\|MD\|TEMPLATE` |
| 1601 | white paper on a grey desk, header and page number, zoom with Ctrl and the wheel | F5 goes Page, Draft, Marks; `QUILL OPEN … PAGE`, `MENU SET QUILLVIEW` |
| 1602 | twelve fonts and your own from `DH0:Fonts/`, sizes, bold, italics, underline, colour, marker, raised and lowered | outlines drawn in whole numbers, a glyph store of 2 MB; `QUILL FONTS`, `QUILL FONT` |
| 1603 | alignment, spacing, indents, even edges with words divided by Serbian rules, both scripts | `{.justify line=1.5 before=6pt first=1cm}` |
| 1604 | a ruler with indents, margins and tab stops to pull | cm or inches, Prefs |
| 1605 | eight styles, five sets that change the whole document | `QUILL STYLE … H1 size=20`, `SET BOOK`, `DEFAULT` |
| 1606 | tables from a grid, merged cells, columns pulled by the mouse | `QUILL TABLE … 3x4`; merged cells also in DOCX, ODT and HTML |
| 1607 | PNG, JPEG and QOI pictures on the page, pulled by a corner, beside the text, with a caption | `<name>.files/` beside the document while you change it |
| 1608 | paper, margins, header and footer in one form | `QUILL PAGE … A4 LANDSCAPE MARGINS 2.5 HEADER "a \| b \| c"` |
| 1609 | a print preview, a PDF with its own fonts, a LaserJet file | `QUILL PRINT … PAGES 1-3 600 TO x.pcl` |
| 1610 | page, words and zoom at the bottom, a count of everything | `QUILL COUNT` |
| 1611 | seven templates in Serbian and English, and your own | `QUILL TEMPLATES`, `QUILL NEW TEMPLATE cv` |

- **Found and fixed in the desk, since 4 December:** with the Neo menu open, a click above it, or once more on *Neo*, ended the whole desk ("index out of bounds"), which looks like a freeze. A boot block clicks both places now.
- Checked: PDFs opened with their fonts and searchable words, DOCX and ODT opened in LibreOffice and read back, the PCL job decoded to a picture; 35 host tests of `neo-page`, 15 of `neo-office`; four boot blocks.
- Neo Zen: Arena 22, the terminal and one sample are packed on BOOT:, the licence text of the fonts is there once instead of seven times: 4580 of 4608 KiB.
- Not yet: sending the job to the printer by itself, real footnotes in Word files, a picture dragged from Cabinet, real bold and italic faces, documents over 46 KiB of text.
- Rapier physics is planned for later at the owner's word: 1636 (1.1) and 1637 (1.2).
- Not tried on a real PC yet.
- About 2 900 h (18.1 person-months of the 21 planned; the rest is in *Not yet*). Running total about 320.1 person-months, 5.98 % of 5 350.

## Round 125 of 1 January 2027: Hi Fi Sound Box with a modern face (1739 to 1752)

| Step | End user | Power user |
| --- | --- | --- |
| 1739 | One window, five rooms: Listen, Edit, Make, Record, Sounds (Alt+1 to Alt+5); music goes on while you change rooms | `SOUNDBOX ROOM EDIT`, `SOUNDBOX ROOMS OFF` |
| 1740 | Any size up to the whole screen, smooth letters, icons drawn for the look | `SOUNDBOX SIZE 1280 800`, `SOUNDBOX DENSITY COMPACT` |
| 1741 | One bar at the bottom in every room: play, before, next, place, volume | the media keys and the Bar's mini player use the same player |
| 1742 | Songs, albums with covers, artists, genres, folders; search while you type, without care for š, č, ć, đ and the script | `SOUNDBOX FIND "<words>"`, `SOUNDBOX SCAN` |
| 1743 | The wave you can touch: choose, cut, paste, fades as handles, marks, spectrum | `SOUNDBOX EDIT <file>`, `TALAS EDIT` |
| 1744 | Effects by job at the side, heard at once, with and without | chains kept by name |
| 1745 | Workspaces: Simple, Everything, Podcast, Music, Recording, Classic, School radio | `SOUNDBOX WORKSPACE PODCAST` |
| 1746 | Alt+Q says what to do; History goes back to any step | `SOUNDBOX DO "<words>"` |
| 1747 | Start with recipes: clean a voice, cut a cassette into songs, a ringtone, a podcast, a beat | `DH0:Recipes/*.txt`, `SOUNDBOX START ON\|OFF` |
| 1748 | Pull a song onto *Edit* | |
| 1749 | A whole song or two hours, stereo at the file's own rate; undo without an end, the original stays | `.talas`, a plain list of cuts beside the file |
| 1750 | Music under a voice that goes quieter when the voice speaks | `TALAS BED <file>` |
| 1751 | Takes as lanes, hear the input, punch in over a mistake, up to 16 tracks | `tracks 16` in a `.neosong` |
| 1752 | Retro face with one button; the looks with machine letters start with it | `SOUNDBOX FACE MODERN\|RETRO\|LOOK` |

- **Left for later:** a room pulled out with the mouse and a workspace from your own layout (1739, 1745), small waves of recent files (1747), dragging onto *Make* and out to the desk, pinch and two fingers (1748), the side browser of samples in *Make* (1751).
- Neo DOS is now built for size: 105 KB smaller, so the start package fits again (4530 of 4608 KiB).
- Checked: host tests, the boot test, by hand in QEMU with the mouse and the keys; punch in only with a silent input. Not tried on a real PC yet (REAL-PC-TEST 4gy).
- About 3 540 h (22.1 person-months of the 24.5 planned). Running total about 402.3 person-months, 7.52 % of 5 350.

## Round 124 of 1 January 2027: Quill helps you find, try and show; fonts for each look (1679 to 1682, 1684, 1685, 1690)

| Step | End user | Power user |
| --- | --- | --- |
| 1690 | *View › Slides*: every Heading 1 is a slide, the text its points, a picture beside them; arrows go on, N shows the notes, a right click calls Dijana to point | `QUILL SHOW <file> PLAIN 4:3 STILL LIST\|PDF`, `QUILLSHOW`, `---` begins a slide, `Note:` is for the speaker |
| 1679 | *View › Navigation* (Ctrl+O): headings, pages as small pictures, and every place a word was found; pull a heading and its chapter moves | `QUILL NAV HEADINGS\|PAGES\|FOUND\|OFF WIDE 220`, `QUILL NAV <file> MOVE 3 BEFORE 1` |
| 1680 | Quill opens with pictures of the templates and of recent documents; N is a blank page | `QUILL START ON\|OFF`, `DH0:Templates/` stand first |
| 1681 | A font, size, colour or style shows on the marked text before it is chosen; a brush carries a look to other text | `QUILL PREVIEW ON\|OFF`, `QUILL BRUSH <file> 2 5-7` |
| 1682 | Alt+Q, *margins* or *font 14*, Enter | `QUILL DO "<words>" [<file>]`; the rule is in `neo-ui.library` for other programs |
| 1684 | Each look brings its fonts; *Programs › Fonts* has four places to change: the system, the icons' names, documents, Neo DOS; one slider for the size of the text | `FONTS SET ICONS "PT Sans" 9`, `FONTS TEXT 1..8`, `LOOK FONTS`, `font.system`, `font.icons` and `font.dos` in a theme file |
| 1685 | Names under icons are readable on any picture, in up to three lines, and a long one is cut in the middle so its end stays | `ICONS LABEL HALO\|BOX\|PLAIN STRENGTH 1..3 LINES 1..3` |

- *Neo Bench* is new: our 8x16 font with strokes two pixels wide, for the Workbench looks.
- **Chosen here:** documents keep one font in every look, so a letter does not get longer because the desk changed. High contrast stays in pixel letters, because the grey edge of a smooth letter is under 7 to 1.
- **Said plainly:** Neo has no second screen yet, so the speaker's notes stand in a strip on the same one; a pulled chapter shows where it will land, not a moving picture; two columns, form letters, tracked changes and comments are in the list of Alt+Q but grey, they come in 1.1; the Classic Mac look keeps its own heavy pixel font rather than ChiKareGo.
- Checked: host tests, the boot test, by hand in QEMU with the mouse and the keys. Not tried on a real PC yet (REAL-PC-TEST 4gx).
- About 1 080 h (6.75 person-months). Running total about 380.2 person-months, 7.11 % of 5 350.

## Round 123 of 1 January 2027: finer type, friendly fonts, a quick chart (1687, 1688, 1689)

| Step | End user | Power user |
| --- | --- | --- |
| 1687 | Letter pairs stand closer, *fi* is one letter where the font has it, Serbian italic Cyrillic has its own г д п т, and a missing letter or emoji comes from another font, never a box | `FONTS SHAPE "PT Serif" ITALIC "град потпис"`; `neo-font.library` 0.3 |
| 1688 | The list of fonts in groups with favourites on top; *File › Fonts* says what stands in for which font and why; two clicks on a .ttf, then *Install* | `QUILL FONTS <file>`, `QUILL FONTS INSTEAD "Calibri" "Roboto"\|OFF`, `FONTS VIEW\|INSTALL\|STAR`, `DH0:quillfonts.txt` |
| 1689 | Stand in a table, *Insert › Chart*: a pie, bars, columns or a line in the colours of the look; two clicks on it open the numbers again | `CHART costs.csv PIE TITLE "May" TO may.svg`, `CHART PIE "Rent",60,"Food",25`, SR `GRAFIKON`, the same in Neo BASIC; `neo-chart.library` 0.1 |

- A chart is an ordinary PNG in `<name>.files/` that carries its numbers, so Word, LibreOffice and a PDF show it, and Quill can change it.
- The first colour is the look's own. The next five were picked so people who see red and green alike tell them apart; a calculation says so, no person has tried it yet.
- **Fixed on the way:** a line's width left out its last letter, so words at the right edge or in the middle stood a little off.
- **Said plainly:** the smooth letters of menus have no letter pairs yet; a font cannot be dragged onto Quill, because the desk has no dragging between windows yet; the chart in an ODT or DOCX is a picture, without a table of data beside it; a range from Sheet waits for 1670 (paste works).
- New font on BOOT: a small set of Noto Emoji (SIL OFL 1.1), one colour.
- Checked: host tests, the boot test, by hand in QEMU with the mouse and the keys, the SVG in a browser, the PDF's words. Not tried on a real PC yet (REAL-PC-TEST 4gw).
- About 880 h (5.5 person-months). Running total about 373.4 person-months, 6.98 % of 5 350.

## Round 122 of 1 January 2027: Quill's side panel, small bar and paper (1676, 1677, 1678)

| Step | End user | Power user |
| --- | --- | --- |
| 1676 | *View › Panel*: *Text*, *Paragraph*, *Page* and *Styles* beside the page; every click shows at once | `QUILL PANEL ON\|OFF\|LEFT\|RIGHT\|PIN\|SLIDE`, `ENVARC:quillside`, F6 twice, arrows, Tab, F9 then 9 |
| 1677 | Words marked with the mouse get a small bar over them: font, smaller, larger, bold, italics, underlined, colour, marker, link | `QUILL MINIBAR ON\|OFF\|<action,action>`, `ENVARC:quillmini` |
| 1678 | A zoom slider at the bottom right, a soft shadow, pages side by side where there is room, cream and night paper, a dark desk | `QUILL ZOOM 20..400\|WIDTH\|WHOLE\|PAIR`, `QUILL PAPER …`, `ENVARC:quillpaper`, `quillzoom` |

- The panel and the bar end in the same code as the lists and forms, so undo and macros know them.
- Paper and desk colours are for the screen only. Print and PDF stay as they were. The shadow goes when effects are off.
- **Kernel:** `delay_us` is measured with the time stamp counter. A write to port 0x80 is far shorter than a microsecond on a quick PC, so waits for hardware came out short (CI found it: an igb card's link).
- **Said plainly:** the small bar is solid, not see-through, and the slider jumps when the mouse button is let go, because a window does not hear the pointer move yet. The page scrolls as before.
- Checked: host tests, the boot test, by hand in QEMU with the mouse and the keys. Not tried on a real PC yet (REAL-PC-TEST 4gv).
- About 520 h (3.25 person-months). Running total about 367.9 person-months, 6.88 % of 5 350.

## Round 121 of 1 January 2027: tabs in Quill (1675, first part of 1753)

| Step | End user | Power user |
| --- | --- | --- |
| 1675 | One slim row of tabs, *File*, *Home*, *Insert*, *Page*, *Review* and *View*, with clear buttons for that job under it. The arrow at the right folds them away. Right click says what a button is; a second one puts it on your own tab, *Mine*. Prefs brings the old strip back | `QUILL BAR TABS\|STRIP\|OFF`, `WORDS ON\|OFF`, `ADD\|REMOVE <action>`, `ENVARC:quillbar`, `ENVARC:quillmine`, F6 and the arrows |
| 1753, first part | the same tabs and buttons can be used by every program | `neo-ui` `shell`: where tabs and buttons stand; `shellbar`: 45 line pictures, colours from the look |

- Save, undo and redo stay at the right of the tabs. Lists open under their own button.
- In a narrow window the words under the pictures go first, then the buttons that do not fit; they stay in F9.
- The draft and marks views keep their short strip.
- Checked: host tests of the layout, the boot test, by hand in QEMU with the mouse and the keys, both languages, dark contrast, the strip. Not tried on a real PC yet (REAL-PC-TEST 4gu).
- Not yet: a macro on *Mine*; the side panel, start screen and Alt+Q of the shell (1676 to 1682).
- About 320 h (2 person-months). Running total about 364.6 person-months, 6.81 % of 5 350.

## Round 120 of 1 January 2027: real bold and italic faces, smooth letters everywhere (1686, 1683)

| Step | End user | Power user |
| --- | --- | --- |
| 1686 | Bold and italics in Quill and in PDFs are the real letters of the font. A Word file in Arial, Times or Courier keeps its lines. Programs › *Fonts* shows every font, each written in itself | `FONTS`, `FONTS LIST`, `FONTS CHECK`, `FONTS <file>`; your own faces as `Name-Bold.ttf`, `Name-Italic.ttf` in `DH0:Fonts/` |
| 1683 | Menus, titles, buttons, Prefs, the Bar, icon names and right-click menus in smooth letters: Noto Sans, or PT Sans or Inter in Prefs › Look › *Letters*, with the size under it | `FONTS SYSTEM "PT Sans" 11`, `FONTS SYSTEM 9..12`, `FONTS SYSTEM OFF`, `ENVARC:sysfont`, S in the Fonts window |

- 17 families. *Neo Press* Sans, Serif and Mono (Liberation under another name, as its licence asks) have all four faces; Noto has bold and italics, others what `FONTS LIST` shows. Where a face is missing, Quill thickens or leans the plain one and the window says so.
- The letters are drawn once, kept as pictures of greys and laid a quarter of a pixel apart. Stems across are fitted to the rows of the screen. No colour fringes.
- The desk, its menus and right-click menus use each letter's own width. Text in program windows keeps columns of 8 pixels (JetBrains Mono), so nothing moved in them. Neo DOS keeps its pixel font.
- The looks with pixel letters of their own keep them: Workbench, GEOS, Spectrum, SymbOS, Retro Window, GEM, MiNT and First Desk. High contrast writes in them too, because the grey edge of a smooth letter is under 7 to 1 with the page (the boot test for step 1500 found it). The easy reading font goes before the smooth one.
- Checked: host tests, the boot test, by hand in QEMU on several looks and in both languages. PDFs looked at with other programs. The desk came up no slower in QEMU (1.16 s).
- **Said plainly:** at SCALE the finished picture is enlarged, so letters get larger but not sharper. That part of 1683 waits for a desk that draws at its real size (1740, 1753).
- Not tried on a real PC yet (REAL-PC-TEST 4gt).
- About 640 h (4 person-months). Running total about 362.6 person-months, 6.78 % of 5 350.

## Round 119 of 1 January 2027: document formats as add-ons, and old documents (1667, 1668)

| Step | End user | Power user |
| --- | --- | --- |
| 1667 | RTF opens and saves like any document. Prefs › User and profiles › *Document formats* lists what Quill reads and writes, turns each on and off, adds one from a disk | `FILTERS LIST\|ON\|OFF\|ADD\|REMOVE\|TEST` (SR `FORMATI`), `QUILL EXPORT … RTF`, `CONVERT … TO RTF`, `LIBS:filters/`, `DH0:Filters/`, `ENVARC:filtersoff`, Neo BASIC `FILTERS$()` |
| 1668 | QL Quill, WordStar, ProWrite, Amiga text, texts with printer codes and YUSCII open with a double click, go on as `.odt`, the original stays; what was left out is said | the same filters; `FILTERS TEST <file>` shows what reads a file and what comes of it |

- A filter is a small program that gets one piece of memory with the document in it. The kernel starts it without the right to look anything up (`spawn_alone`), so a damaged or wicked document has no disk, no network and no window to reach. One that hangs is ended after 30 s.
- Room on BOOT: everything over 4 KiB is packed there now and seen unpacked under its own name; 4040 of 4608 KiB with the two filters, where 4560 was before.
- Checked: host tests of `neo-office` (RTF there and back, broken files cut and changed at every place, samples of each old format); our RTF opens in LibreOffice and Pandoc, theirs opens here; the boot test; by hand in QEMU.
- **Said plainly:** the samples of the old formats were made by us from descriptions, the QL one partly from memory. No file from a real QL, CP/M machine or Amiga was tried. From Wordworth and Final Writer only the words come.
- Not yet: the old binary Word `.doc`, versions of formats in the list, filters for Sheet.
- Not tried on a real PC yet (REAL-PC-TEST 4gs).
- About 400 h (2.5 person-months). Running total about 358.6 person-months, 6.70 % of 5 350.

## Round 118 of 1 January 2027: macros in Quill (1666)

| Step | End user | Power user |
| --- | --- | --- |
| 1666 | F9 then 8: record what you do, give it a name and a key, play it again. A red *REC* shows that it records | `QUILL MACRO LIST\|SHOW\|PLAY\|RECORD\|KEY\|DELETE\|DO`, programs in `DH0:Macros/`, keys in `DH0:Macros/keys.txt`, Neo BASIC `ADDRESS QUILL "bold"` |

- A macro is a Neo BASIC program with one `ADDRESS QUILL` a step. What was picked in a list is kept by its name (`font Inter`, `style Heading 1`), not by the arrows pressed.
- `ADDRESS` is ARexx's word; Quill is the first port. The commands wait in line and the window does them through the keys and lists a person uses.
- Found and fixed: a style picked on an empty line (Enter, then *Heading 1*, then typing) was lost.
- Found and fixed: the Neo BASIC machine was built with 96 KB of stack, so a program inside Quill's window ended Quill; the compiler makes it now.
- Not recorded: the place clicked with the mouse, synonyms, *Open* and *Save as*.
- Checked: host tests, the boot test, and by hand in QEMU. Not tried on a real PC yet (REAL-PC-TEST 4gr).
- About 160 h (1 person-month). Running total about 356.1 person-months, 6.66 % of 5 350.

## Round 117 of 1 January 2027: Quill's writing mode (1665)

| Step | End user | Power user |
| --- | --- | --- |
| 1665 | F11: the page over the whole screen, the line you write in the middle, the other paragraphs fade, notifications wait. A quiet row: typewriter sound, paper, fading, words of today and a goal. F11 or Esc ends it | `QUILL WRITE MODE <file>\|ON\|OFF\|SOUND\|PAPER\|FADE\|GOAL`, Neo BASIC `QUILLWRITE 1`, Prefs, `ENVARC:quillwrite`, `quillsound`, `quillsheet`, `quillfade`, `quillgoal` |

- Night paper turns light and dark of the page round and keeps the hues; pictures are only a little darker.
- A window can ask the desk for the whole screen and give it back (`WINDOW_FULL`, `Window::full`).
- The typewriter is made from the sound font of the look; it is off until asked for.
- The goal counts words and says nothing else: no streaks, no praise (rule 1593).
- Found and fixed on the way: the disk of the boot test was full (8 MiB), so a disc image no longer fitted on it; it is 16 MiB now.
- Checked: the boot test, and by hand in QEMU. Not tried on a real PC yet (REAL-PC-TEST 4gq).
- About 160 h (1 person-month). Running total about 355.1 person-months, 6.64 % of 5 350.

## Round 116 of 1 January 2027: phrases and English synonyms (1664, the 1.0 part)

| Step | End user | Power user |
| --- | --- | --- |
| 1664 | `;;name` or F9, 5 puts text kept under a name (ready ones: greetings and today's date); marked text becomes a phrase by typing a name. A right click on an English word › *Synonyms…* | `QUILL PHRASE LIST\|ADD\|SHOW\|DELETE`, files in `DH0:Phrases/`, `SYNONYM <word>`, Neo BASIC `SYNONYM$()` |

- The thesaurus is Princeton WordNet (through MyThes), cut to common words by `scripts/make-thesaurus.py`: 9 099 sets, 203 KB of text, 73 KB packed on BOOT:. Its licence is beside it.
- A synonym comes in the form of the word (*demonstrated* → *established*); strong verbs are left out of the past forms.
- Phrases are in `DH0:Phrases/` and not in `ENVARC:`, so that they are easy to see, copy and back up.
- The Serbian thesaurus stays in 1.1.
- Checked: `neo-page` tests, the boot test, and by hand in QEMU. Not tried on a real PC yet (REAL-PC-TEST 4gp).
- About 160 h (1 person-month). Running total about 354.1 person-months, 6.62 % of 5 350.

## Round 115 of 1 January 2027: Quill corrects as you type (1663)

| Step | End user | Power user |
| --- | --- | --- |
| 1663 | While you type: quotes of the language („a“, “a”), dashes, three dots, ©, ®, ™ and the arrow, a capital after a full stop, common slips; a note says what changed and Ctrl+U takes back only that. F9 then I: each rule on or off, pairs of your own | `QUILL FIX ON\|OFF\|LIST\|ADD\|REMOVE\|TRY`, `QUILL FIX DASHES OFF`, `QUOTES SR\|EN`, Neo BASIC `QUILLFIX 0`, Prefs, `DH0:quillfix.txt`, `ENVARC:quillfix`, `quillrules`, `quillquotes` |

- The rules are in `neo_page::quick`, without the window, so other fields can use them. The slips are those of `SPELL`.
- No capital after short forms (npr., dr., e.g.), single letters and numbers; inches (`24"`) stay; code is left alone.
- The screen fonts got “ ‘ ’ ® ™ →.
- *My words* (905) is a 1.1 step; until then the own pairs are Quill's alone.
- Checked: `neo-page` tests, the boot test, and by hand in QEMU. Not tried on a real PC yet (REAL-PC-TEST 4go).
- About 160 h (1 person-month). Running total about 353.1 person-months, 6.60 % of 5 350.

## Round 114 of 1 January 2027: Quill's command line and keys as in other programs (1662)

| Step | End user | Power user |
| --- | --- | --- |
| 1662 | F9 or right click › *All commands…*: 24 commands by one letter, with a row that says what each does and what to type next; *Keys* in it chooses the keys of Neo, Word, WordPerfect 5.1 or QL Quill and gives any action a key of your own; Quill asks once which keys you know, without stopping the writing | `QUILL KEYS NEO\|WORD\|WP\|QL\|LIST\|CLEAR`, `QUILL KEYS SET ctrl+d=footnote`, Neo BASIC `QUILLKEYS "WP"`, Prefs › Language and keyboard › *Quill: keys as in* (id 82), `ENVARC:quillkeys`, `ENVARC:quillprompts`, `DH0:quillkeys.txt` |

- A key of a set types what the button or the menu entry types, so it does exactly the same.
- In the QL set F3 opens the commands, F2 switches the prompts, Ctrl+Left and Ctrl+Right delete a letter, as on the QL.
- F1 stays the desk's help and Shift+F10 its menu in every set. No set has undo on Ctrl+Z or redo on Ctrl+Y, because Z and Y change places between keyboards; in the Word set undo is Alt+Backspace. `QUILL KEYS SET ctrl+z=undo` puts it there.
- The right-click menu still shows Neo's keys in every set; the *Keys* window shows those of the chosen one.
- F9, F10, F11, F12 and Alt+Backspace now reach programs (`neo-keys`).
- The right-click menu was 40 pixels taller than Quill's smallest window, so its last rows could not be reached; symbols, footnotes, contents and find are now in *All commands…*.
- Checked: `neo-keys` and `neo-basic` tests, the boot test's Quill part, and by hand in QEMU. Not tried on a real PC yet (REAL-PC-TEST 4gn).
- About 160 h (1 person-month). Running total about 352.1 person-months, 6.58 % of 5 350.

## Round 113 of 1 January 2027: Quill shows its codes (1661)

| Step | End user | Power user |
| --- | --- | --- |
| 1661 | Alt+F3 or right click › *Show codes*: a strip under the page with a coloured tag for every format among the words; Delete takes the tag and its look away and leaves the words, Enter or a second click opens the list that changes it | `QUILL CODES ON\|OFF`, `QUILL CODES <file>` prints them, Neo BASIC `QUILLCODES 1`, Prefs › Language and keyboard › *Quill: codes under* (id 81), `ENVARC:quillcodes` |

- The tags are the document's extended Markdown; `neo-page.library` has them in `codes`. It also works for HTML (a tag goes, but the lists that change it are only for Markdown, DOCX and ODT).
- A bold, italic or underlined tag has no list: Enter marks its words, and a button of the strip changes them. A table's cell goes only with its table.
- The tags' colours are Quill's own and follow the desk's contrast, not yet each look: a program does not know the look's colours.
- Found and fixed: a short Markdown file in plain English letters with `[words]{…}`, `{.center}` or a link was taken for old 7-bit Cyrillic and opened in Cyrillic letters.
- Checked: 2 new tests of `neo-page` (every code by itself taken away, the words stay), `neo-locale` and `neo-basic` tests, the boot test's Quill part, and by hand in QEMU with keys and mouse. Not tried on a real PC yet (REAL-PC-TEST 4gm).
- About 240 h (1.5 person-months). Running total about 351.1 person-months, 6.56 % of 5 350.

## Round 112 of 31 December 2026: Quill and big documents (1660)

The owner asked for Quill in the tradition of word processors, first in the coding order.

| Step | End user | Power user |
| --- | --- | --- |
| 1660 | a book of 300 pages opens in well under a second, a letter appears at once anywhere in it, undo takes back even a change to the whole book; text up to 4 MB (some 1 300 pages, 46 KiB before), Word and LibreOffice files up to 64 MB; right click › *Properties*; Ctrl+Home and Ctrl+End | `QUILL STATS [<file>]`, Neo BASIC `QUILLSTATS`; the row *Quill opens 300 pages* in `SPEED BUDGET` (limit 1 000 ms) |

- Instead of a piece table: the text stays in one place, but it is cut in parts of 1 KB or more at the edges of paragraphs, and what is known at the start of each part (page, height, list number, words) is kept. A change lays out only its own part; the others are moved. The pages far behind the cursor are laid out while nobody types.
- Undo keeps what changed, not copies of the whole text, and puts the cursor back where it was.
- Before, a file longer than the window's room was cut without a word, and saving would have lost the rest. Now it is not opened, and Quill says why.
- One block of shared memory may have 80 MiB (16 before), for a Word file with many pictures.
- Measured in QEMU: 900 KB of Markdown 170 ms, the same as DOCX 650 ms and as ODT 680 ms; bold on all 316 pages about 2 seconds; the PDF has all 316 pages (400 was the limit, now about 1 900).
- Checked: 38 tests of `neo-page` (3 new: random changes against a whole new layout, changes in a window, undo), the words that go from Neo BASIC, the boot test's Quill parts. Not tried on a real PC yet (REAL-PC-TEST 4gl).
- *Help with this text* (F8) looks at the first 48 KB of a longer text and says so. The unsaved copy of a very long text is kept less often, every 20 seconds for 300 pages.
- About 320 h (2 person-months). Running total about 349.6 person-months, 6.53 % of 5 350.

## Round 111 of 31 December 2026: Arena 22 falls apart (1641, 1642)

The owner after S-188: *more things that can be destroyed*.

| Step | End user | Power user |
| --- | --- | --- |
| 1641 | the arena's walls stand in 24 parts, each whole, cracked, with a hole you see and shoot through, or gone, and then you can drive through; a colonnade by the Sava with six pillars: a pillar creaks and shakes for half a second, falls, and the roof comes down as a heap you can hide behind or drive over; the windows of the Waterfront's towers break one by one; the crew mends it between the rounds | `ARENA22 BREAKS OBJECTS\|SOME\|ALL`, `BREAKS REPAIR ON\|OFF` (`RUSENJE PREDMETI\|DELIMICNO\|SVE\|POPRAVKA DA\|NE`), Prefs › Devices |
| 1642 | the robot slides in a fast turn; four barrels of fuel, a ring on the floor shows how far one reaches, less harm farther off, and they light each other; heavy droids leave a wreck that covers you and can be pushed; what is thrown over the broken river wall falls into the Sava; a droid thrown against a thing is hurt | `ARENA22 PHYSICS WRECKS\|SLIDE ON\|OFF` (`FIZIKA OLUPINE\|KLIZANJE DA\|NE`), Prefs › Devices |

- The town never hurts you: what falls pushes you aside. Only a barrel does, inside its ring's inner part. The wall of Kalemegdan over the river cannot be broken.
- Differences from the plan: the Spider walks on the walls and goes round a gap, it does not climb the pillars; the broken glass falls on the square as pieces and does not stay there; the towers are a picture behind the walls, so their windows break, not the towers.
- Four new sounds (54 now): a pillar cracks, something comes down, a splash, skidding; the first two are also shown on the screen.
- Fixed on the way: the settings of Arena 22 are kept in a variable of 64 letters, and when many were changed the new one was quietly lost; now a long line is kept as one short word.
- Checked: 39 tests of the rules (7 new), the demo's driver on both levels (359 of 360 rounds won), and by hand in QEMU: 150 frames a second there, 166 to 178 before. How it feels on the WRX80, only a person can say (REAL-PC-TEST 4gk).
- About 560 h (3.5 person-months). Running total about 347.6 person-months, 6.50 % of 5 350.

## Round 110 of 31 December 2026: Arena 22, new droids and weapons (1639, 1640)

The owner after S-188: *more opponents and weapons*.

| Step | End user | Power user |
| --- | --- | --- |
| 1639 | four more droids: the *Wasp* (a swarm of five), the *Tortoise* (a shield in front), the *Mole* (out of the floor, cracks show where), the *Spider* (walks the walls, throws mines); a card the first time you see each; each with its shape, colour, sounds and place on the radar | `ARENA22 DROIDS FEW\|USUAL\|MANY\|<name> ON\|OFF` (`DROIDI MALO\|OBICNO\|MNOGO\|<ime> DA\|NE`), Prefs › Devices |
| 1640 | *Scatter* after round 1, *Homing rockets* and the *Beam* after round 2; the wheel or 1 to 5 changes them, five places over the cockpit show what you have; T on the upgrade screen gives five seconds with the new one | `ARENA22 WEAPON CHANGE WHEEL\|NUMBERS\|BOTH`, `ORDER NUMBER\|REACH`, `SWAP ON\|OFF`, `RIGHT <name>` (`ORUZJE MENJANJE\|RED\|ZAMENA\|DESNI`), Prefs › Devices |

- Differences from the plan: the Spider walks on the arena's three high walls, not yet on pillars (they come with 1641); the Loader card loads shells and rockets faster and marks sooner, so no separate cards for them; the order of the wheel is one of two, by number or by reach.
- 50 sounds now (29 before): each new droid and weapon brings its own.
- Fixed on the way: a droid pushed by another could stand a little outside the wall; when a round ended while the player was still firing, the click could land in another window and the keys went with it (the game now lets the mouse go half a second later, and a pointer outside its window waits in its middle); Prefs pages with many rows ran out of the window (Look, Sound, User, Devices) and are now in parts, `< 1 / 3 >`, also with the wheel.
- Checked: 32 tests of the rules, 60 rounds of each kind played by the demo's driver on both levels, and Arena 22 in QEMU at 160 to 180 frames a second there. How hard it feels, and how it looks and sounds on the WRX80, only a person can say (REAL-PC-TEST 4gj).
- About 640 h (4 person-months). Running total about 344.1 person-months, 6.43 % of 5 350.

## Round 109 of 31 December 2026: Arena 22, the upgrade screen and the sounds (1644, 1645)

The owner after S-188: *the upgrade screen should stay longer, not only until a click*, and *better sound*.

| Step | End user | Power user |
| --- | --- | --- |
| 1644 | after a round the screen waits as long as you like; a click or a key marks a card, only *Next round* or Enter takes it; three cards of twelve, each with a picture, a line and the change in numbers; R draws again once a day | `ARENA22 UPGRADE [ONE\|SAME\|ALL]` (`NADOGRADNJA JEDNA\|ISTE\|SVE`), Prefs › Devices; what each robot had the last time is in `ENVARC:arena22build` |
| 1645 | 29 sounds in place of 8: every droid its engine, a warning half a second before it fires, its own shot and fall; glass, stone, sheet metal and lamps break each in their own way; C shows the names and sides on the screen | `GAMESOUND DROIDS\|WEAPONS\|WORLD\|SIGNS 0-100`, `MODERN\|RETRO`, `ONSCREEN ON\|OFF\|AUTO`, `LIST`, `PLAY <name>`; kept in `ENVARC:gamemix`; Prefs › User |

- Differences from the plan: *Faster rocket lock* and *Ammo* need the weapons of step 1640, so today their places hold the *Jammer* and the *Loader*; the try-out of the new weapon comes with 1640 too. The Mole and the other new droids get their sounds with 1639.
- Fixed on the way: the *round won* sound ended with a click; every sound now fades out in 10 ms.
- Checked: 23 tests of the rules and 7 of the sounds; in QEMU the recorded sound of a round has the engines and no jump that would be heard as a click. Not yet heard by a person (REAL-PC-TEST 4gi).
- About 400 h (2.5 person-months). Running total about 340.1 person-months, 6.36 % of 5 350.

## Round 108 of 31 December 2026: the Arc's display engine, first part (1260)

| Part | End user | Power user |
| --- | --- | --- |
| A try of flips | Screen › *Picture without tearing: the try, 5 seconds*: a white bar crosses the desk, first drawn as today, then with two whole pictures in turn; Neo says whether it works | `GFX FLIP`, `GFX FLIP GO`: the refresh, pictures a second, the longest wait, the line buffer's parts |

- New crate `neo-xe` (no heap, the card behind a trait): it reads what the plane shows and refuses anything it does not know, finds room for a second picture in card memory and in the card's page table, writes the entries, flips at the frame's start and puts all of it back. The only register written is the plane's place.
- Four host tests on a pretend card: 100 flips at 144 Hz, one a frame; seven refusals; the room keeps away from what is used; a card that does not answer. In QEMU there is no Arc card, so only the refusal runs there. **Not tried on a real card yet** (REAL-PC-TEST 4gh); the desk uses flips only after that answer.
- Sources: Intel's programmer's manuals, volume 12, and the MIT-licensed register lists of Linux's Intel display driver.
- Left of 1260: the desk itself on flips, the pointer drawn by the card, a faster refresh (the display's clock), a second output.
- About 100 h (0.6 person-months). Running total about 337.6 person-months, 6.31 % of 5 350.

## Round 107 of 31 December 2026: what the owner found in S-188

| What he saw | Why | Now |
| --- | --- | --- |
| A Word document on a stick does not open on a double click | Quill cut a file's name at its first space; when a document could not be read its window closed without a word | names with spaces and up to 200 letters open from the Drawer, `OPEN` and `QUILL OPEN`; when Quill cannot, its window says why and offers another file; an old `.doc` or `.rtf` says to save it as `.docx` |
| Quill takes documents only from Documents | Open listed 16 files of the document's folder | a file requester (`pickfile.rs`): all disks with their names, folders, a name to type, *All files*, a question before a file is replaced; Quill's Open and Save as, `QUILL OPEN` alone, Programs › *Quill: open a document…*, and Bluetooth's *Send* use it |
| *Restart to the BIOS* in the menu did not | the menu's restart went through the BIOS, but never asked it to open its settings | *Open the BIOS settings (restart)* and `RESTART BIOS`: UEFI's OsIndications, read back; where the firmware cannot, Neo says which key to press |

- The Drawer draws `.docx`, `.odt` and `.doc` as pages, and shows the chosen file's whole name at the bottom.
- Tried in QEMU: a FAT32 stick with Serbian names, a long name, a damaged and an old document; OVMF opens its setup after `RESTART BIOS`. Not tried on a real PC (REAL-PC-TEST 4gg).
- Arena 22 wishes from the same test are steps 1639 to 1646 (PR 412, 10 pm of it in 1.0).
- USB: an event from the controller could be read half old and half new when it was written at that very moment, and the transfer was then waited for 20 seconds (*the stick did not answer*); seen once in an automatic test, found in the machine code. The driver now looks at the mark first and reads the rest after it. The link between two laps of a ring also carries the chain bit, as xHCI asks. A block that got no proper answer is asked for once more, and COPY no longer says *bad file name* when it was the disk that failed.
- About 40 hours; **337.0 pm of 5 350, 6.30 %**.

## Round 106 of 31 December 2026: Bluetooth headphones and files from a telephone (628, first part)

The owner: *"All right, go on coding"*.

| Step | End user | Power user |
| --- | --- | --- |
| 628, sound | pair headphones and all of Neo's sound goes to them; their button pauses the music; U in the Bluetooth window goes between them and the card | `SOUND OUT BLUETOOTH\|AUTO` (`ZVUK IZLAZ`); SBC and A2DP in `neo-bluetooth`, a player for them in the kernel's mixer (`usbaudio.rs`) |
| 628, files | a telephone sends a file, the BT button on the Bar turns amber, Y keeps it in `DH0:Documents/Received/`; T sends one | `BLUETOOTH SEND <file> [<n>]`, `SENDTO <file> PHONE`; RFCOMM and OBEX Object Push |

- A question comes before every file, and silence is a no. One file at a time, up to 16 MB.
- Checked: 440 and 1000 Hz tones on pretend headphones (Bumble) come out clean; files of 200 KB and 150 KB go both ways the same to the last byte, also through an adapter with 27-byte packets; the whole of it in QEMU.
- Fixed on the way: a file stopped half way when the adapter's queue was full at the moment Neo had to answer.
- Not tried on a real PC yet: no real adapter, headphones or telephone. Left of 628: the microphone and calls (HFP), AAC and LDAC, volume keys, the Beehive exchange ([BLUETOOTH.md](BLUETOOTH.md)).
- About 280 h (1.75 person-months). Running total about 336.8 person-months, 6.29 % of 5 350.

## Round 105 of 31 December 2026: Bluetooth mice and keyboards (627)

The owner: *"All right, go on coding"*.

| Step | End user | Power user |
| --- | --- | --- |
| 627 | wireless mice and keyboards: search, Enter, type the number shown; afterwards they come back by themselves; Neo menu › Network, Prefs › Devices, the Quick panel | `BLUETOOTH LIST\|SCAN\|PAIR\|FORGET\|ON\|OFF\|FIRMWARE`; `neo-bluetooth.library`, the program `bluetooth`, the kernel's pipe `usbblue.rs`, hardware call 62 |

- The radio's program has only the adapter and the disk. The kernel hands packets over and reads none of them.
- Checked: host tests with the specification's own sample numbers and 300 seeds of noise; the library against Google's Bumble with four pretend devices (Low Energy new and old pairing, classic); in QEMU a mouse and a keyboard pair with a number, type, go away and come back (a new boot block); Intel's two real firmware files read to the last byte.
- Not tried on a real PC yet: no real adapter, no real device. Intel adapters need a file ([BLUETOOTH.md](BLUETOOTH.md)).
- About 400 h (2.5 person-months). Running total about 335.0 person-months, 6.26 % of 5 350.

## Round 104 of 31 December 2026: the suitcase, the camera and old letters (738, 740, 742, 1560, 1563, 1578)

The owner: *"All right, go on coding"*.

| Step | End user | Power user |
| --- | --- | --- |
| 738 (more) | a USB webcam gives a live picture | `fortress/src/usbvideo.rs` (UVC, YUY2 and MJPEG), hardware call 61; it turns off by itself 3 s after nobody asks |
| 740 | *Snaps*: photos and films with a self-timer, a mirror and the *School album* frame; Win+Shift+C; a red dot by the clock while the camera works | `SNAPS PHOTO\|FILM\|TAKE\|LIST`; `neo-snaps.library`; JPEG and AVI in `DH0:Documents/Snaps/` |
| 742 | stop motion with the last picture seen through, time-lapse, a page of a notebook made straight and white | `SNAPS STOPMOTION\|LAPSE\|NOTEBOOK\|SCAN` |
| 1578 | old texts in YUSCII, DOS and Windows letters are found, shown and mended, the old file stays; Quill and ZIP read them by themselves | `CHARSET GUESS\|FIX\|LIST`; 11 sets and twice-read UTF-8 in `neo-locale.library` |
| 1563 | *I'm coming from…*: a table how it was and how it is in Neo, a tick for each line, *Undo*; a picture of one's own on the desk; a clock of 12 or 24 hours | `SUITCASE UNPACK [PRETEND\|ALL\|ONLY …] [FROM …]`, `UNDO`; `DESKPIC`, `CLOCK 12\|24`; `neo-suitcase.library` reads `suitcase.json` or a registry file, piece by piece |
| 1560 | a script on a stick that packs a Windows computer: it only reads; Wi-Fi passwords only after a yes | `NEO-SUITCASE\Pack.cmd`, `pack.ps1` (plain text, GPL), `SUITCASE PACKER` |

- Commands and window letters typed with the Cyrillic layout on work now: the same keys count as Latin ones.
- Programs on BOOT: are packed better (LZMA): about 440 KiB free. A file on DH0: may be 16 MiB now, not 4.
- Checked: host tests of `neo-snaps`, `neo-suitcase` (a registry file made by hivex, 400 damaged ones), `neo-locale`, `neo-keys`; films read by ffmpeg; the packing script in PowerShell 7 on Linux with made-up registry values; three boot blocks; pictures of every window in Serbian and English.
- Not yet: the camera with a real webcam, sound in films, the script on a real Windows (it is not signed, so Windows may warn), the wheel's direction straight from a Windows disk, Wi-Fi networks (they wait for the driver), Mac, Linux and phones (1.1), a Takeout ZIP, mail, old `.doc` files with YU fonts.
- Not tried on a real PC yet. About 800 h (5.0 person-months). Running total about 332.5 person-months, 6.21 % of 5 350.

## Round 103 of 31 December 2026: full sound, FLAC, OGG and Opus (1530, 1531)

The owner: *"All right, go on coding"*.

| Step | End user | Power user |
| --- | --- | --- |
| 1530 | music in stereo as it was recorded, 44.1 to 96 kHz and up to 24 bits, without gaps; the window says what the file is and what the card plays; clicks and chimes play over it | `SOUNDBOX QUALITY FULL\|SAVE\|EXACT`, Q in the window, Prefs › Sound; `SOUND$("rate"\|"bits"\|"quality"\|"card")` in Neo BASIC; hardware call 60, `fortress/src/music.rs`; the rate changer is a 32-point filter in `neo-sound.library` |
| 1531 | FLAC, OGG and Opus just play, forward and back 5 seconds too; a whole disc in one FLAC file shows its tracks; a double click on a song plays it | `SOUNDBOX <song>`, `PLAY <song>`, `OPEN <song>`; `neo-wave.library` `flac`, `vorbis`, `opus`, `ogg`; FLAC and Vorbis are our own code, Opus is the vendored `opuscule` (MPL-2.0) |

- Host tests next to ffmpeg: FLAC bit for bit (16 and 24 bits, mono, 5.1, a damaged file); Vorbis within half of a 16-bit step; Opus within a few 16-bit steps, because this decoder counts in whole numbers. A jump lands on the exact sample in all three.
- In QEMU, on built-in and on USB sound: tones of 440 and 1000 Hz in both sides clean, no gaps inside a track. QEMU's USB card has only 48 kHz, so a USB card that changes its rate is not tried yet.
- Fixed: `PLAY` on a folder with MP3 said that there was no music.
- Not yet: about 0.2 s of silence between two tracks, surround Opus and Vorbis, tags and covers from the file (1533).
- Not tried on a real PC yet. About 560 h (3.5 person-months). Running total about 327.5 person-months, 6.12 % of 5 350.

## Round 102 of 31 December 2026: keys, mouse, colours and letters for everyone (1505 to 1508)

The owner: *"All right, go on coding"* (the table of the next twenty steps).

| Step | End user | Power user |
| --- | --- | --- |
| 1505 | a window *Keyboard and mouse* (Tools menu, Prefs › Devices) with a place to try: a key counts only after you hold it, a double press is left out, the keypad moves the pointer, how fast a held key repeats | `HANDS` (SR `RUKE`), `ACCESS SLOW 300`, `ACCESS BOUNCE 200`, `ACCESS MOUSEKEYS ON`, `KEYREPEAT 400 30`; in the kernel (`fortress/src/keys.rs`), so it holds in every program |
| 1506 | pointer speed, a quick move that goes farther, left hand, double click with a test, lines of the wheel, the wheel turned over, a slower pointer while a key is held | `MOUSE SPEED 5`, `ACCEL`, `LEFT`, `DOUBLE 500`, `WHEEL 3`, `NATURAL`, `SLOW CTRL`, `RESET`; `ENVARC:hands` |
| 1507 | colours that a colour-blind eye can tell apart, in programs only or on the whole screen with pictures and films; shades of grey; a clearer font in every program | `ACCESS COLOURS PROTAN\|DEUTAN\|TRITAN\|GREY [SCREEN\|PROGRAMS]`, `ACCESS FONT READABLE`; library `neo-look`, module `colours`; the font is drawn from Atkinson Hyperlegible Mono (SIL OFL 1.1) |
| 1508 | a keyboard on the screen: a click, or just resting on a key; US, Serbian Latin and Cyrillic; up to three words that finish the one begun; works on the lock screen too | `OSK ON\|OFF\|TOP\|BOTTOM\|DWELL 900` (SR `EKRANTASTATURA`), the Quick panel; module `neo_keys::board`, 3 host tests |

- Nothing typed on the on-screen keyboard is kept; its words are a fixed list of common Serbian and English ones. On the lock screen it suggests nothing.
- The keys of a USB keyboard repeat now when held; before, only a PS/2 keyboard did.
- Fixed: a window that the desk could not open made its program wait for ever; it says so now. The Neo menu's shadow stayed when the menu was opened with the Win key and closed by a click. With many accessibility settings on, `ENVARC:access` was too long and was not saved.
- Every program in the boot image is packed now.
- Not yet: Cyrillic letters in the clearer font (the font has none; the usual ones are used), F keys on the on-screen keyboard, dwelling anywhere but on it (1388), the Linux box (with the box).
- Tried in QEMU only, not on a real PC yet, and not yet with people who need these settings (1510). About 560 h (3.5 person-months). Running total about 324.0 person-months, 6.06 % of 5 350.

## Round 101 of 31 December 2026: anti freeze (step 1638)

The owner: *"Start coding 187, because the anti freeze matters to me"*.

| Step | End user | Power user |
| --- | --- | --- |
| 1638 | when the desk ends or stands still, it comes back by itself; Quill and the other programs keep their windows and texts | `HANGS` says why, with the file and the line; `HANGS TEST [STUCK]` shows it; the keeper gives up after four times in a minute |

- How: a keeper thread in the kernel (`fortress/src/display.rs`) starts the display service again, closes the old port so that nobody waits for it for ever, and tells every window's event port (`EVENT_DESK`); `neo-gfx` opens the window again with the same shared pixels; Neo DOS (byte 0 on its console) sends the look and the settings anew. A program that loops without calling the kernel can now be ended by BREAK too (at the timer).
- Checked in QEMU: the desk ended by a panic and by a loop, with Neo DOS and Quill open; a boot block does both.
- `scripts/monkey.py` clicks and types at random on the desk in QEMU: three runs of 150 seconds with three looks, no crash.
- Fixed: the boot test expected the plan's old share (4.2 %); it reads it from the source now.
- Fixed: `COPY` refused files over 4 MiB, so a long song or a big photo could not go to a USB stick; now up to 16 MiB in one go. Larger ones come with copying in parts.
- Not yet: windows come back in their usual place, not where you dragged them; the desk's own windows start anew. A freeze of the kernel itself still needs Reset.
- Not tried on a real PC yet. About 60 h.

## Round 99 of 31 December 2026: Arena 22 from the cockpit (1630 to 1633)

| Step | End user | Power user |
| --- | --- | --- |
| 1630 | games can show a real 3D scene, without a graphics card | `neo-3dgui.library` (`user/neo-3dgui`): an eye, polygons cut near you and filled by rows, boxes turned and tipped, gems, balls, light from the sun, haze, far things first; whole numbers only, no allocator; 6 host tests; `LIBSTAT NEO-3DGUI` |
| 1631 | Arena 22 is seen from inside the robot: the square by the Sava at sunset, Bumblebees that ram, Hornets with rockets, Ironclads, pads that throw, mend or sting, a gun that gets hot, a radar | the same day, upgrades and ten awards; `ARENA22 SIM` and `BENCH` as before; the same seed plays the same day everywhere |
| 1632 | the mouse turns, two and three keys work at once; Esc or the Win key gives the pointer back and pauses; K in the game: both, mouse only, keys only | a window can hold the mouse and the keys (`Window::hold`, desk tag 57, `EVENT_MOUSE` 24, `EVENT_HELD` 25), only while it is in focus; `ARENA22 CONTROLS BOTH\|MOUSE\|KEYS`, `ARENA22 MOUSE SLOW\|NORMAL\|FAST\|INVERT ON\|OFF`; Prefs › Devices; kept in `ENVARC:arena22` |
| 1633 | barriers slide, lamps tip over, a blast throws droids and you, a landing shakes what stands near; F in the game: full or simple | `ARENA22 PHYSICS SIMPLE\|FULL`; our own solver (`neo_arena22::phys`), 50 steps a second |

- **Not Rapier, said openly:** the plan named Rapier; it needs a floating-point unit and a memory allocator, and Neo's programs run without both. Our own small solver does what the plan asked for: bounce, push, fall, throw, land. A tower of stacked boxes it does not do.
- 19 host tests of the game (driving, the gun, rockets, pads, both physics, eight whole days played by the demo's driver, nothing ever leaves the square), 6 of the library, one boot block that holds W and D, turns with the mouse, fires and changes the controls.
- Fixed: P on the pause left the day; now P pauses and goes on, only Esc leaves.
- Not yet: the game pad (1391, 1393), music, the *Modern* look (1634, 1635).
- Not tried on a real PC yet.
- About 880 h (1630 240, 1631 320, 1632 160, 1633 160; 5.5 person-months). Running total about 302.0 person-months, 5.64 % of 5 350.

## Round 98 of 31 December 2026: large letters and strong contrast everywhere (1500 to 1503)

| Step | End user | Power user |
| --- | --- | --- |
| 1500 | one slider, *Easier to read* 1 to 5 (Prefs › User and profiles), and *Large and clear* on top of the Quick panel (Win+A): text, scale and contrast in every Neo program at once, open windows too | `EASIER 1..5\|TOGGLE` (also `READABLE`); library `neo-look`, module `contrast`: colours are mapped where a program draws, so none had to be changed; the desk tells each window with `EVENT_LOOK`; pictures, colour samples and games keep their colours |
| 1501 | strong contrast is white on black now, yellow titles, cyan for what is chosen; black on white stays | `ACCESS CONTRAST DARK\|LIGHT\|OFF`; ON and `ACCESS LARGE ON` mean dark; LARGE OFF brings the old look back |
| 1502 | a black pointer with a clear white edge, by itself in white on black or chosen for every look | `ACCESS POINTER BLACK\|WHITE\|LOOK`; the edge is one pixel wider, outside the arrow |
| 1503 | a magnifier: Win+plus, Win+minus, Win+Esc; a lens beside the pointer or the whole screen | `ZOOM 1.5..8 [LENS\|FULL] [INVERT]` (SR `LUPA`); the whole screen follows the pointer and a window chosen with the keyboard; it is kept with ZOOM, not with the keys |

- The rule: any word on any page is at least 7 to 1 (WCAG AAA). A host test tries 729 by 729 colours in both directions, and the boot test looks at pictures of the Tester, NeoFilm, Hi Fi Sound Box and Quill.
- Fixed: the lens did not show while the desk was scaled (`SCALE 125` and more); in Prefs the second line of the names touched the frame.
- Not yet: the start menu and boot screens in white on black, the magnifier following the text cursor, Ctrl to show the pointer, programs of the Linux box (there is no box yet).
- Not tried on a real PC yet.
- About 350 h (1500 130, 1501 50, 1502 40, 1503 130; 2.2 person-months). Running total about 296.5 person-months, 5.54 % of 5 350.

## Round 97 of 31 December 2026: tuned for this PC (1477 to 1481)

| Step | End user | Power user |
| --- | --- | --- |
| 1477 | Prefs › Screen and power › *Tuned for this PC*: Measure, Use, Go back; nine bars, grey for the plain way and green for the fastest one here. A changed processor, card or disk is measured again at the start | `TUNE [TEST [DISK]\|USE\|OFF\|SHOW\|WINDOW\|PATH <job> <path>]` (SR `UGODI`, `PODESI`), `ENVARC:tune` with this PC's number |
| 1478 | windows, shadows, night light, the desk at 125 to 175 %, sprites and photo colours are drawn with wider steps of the processor | library `neo-fast`: plain, SSE2 and AVX2 paths that give the same picture to the last bit; `BENCH 25D` shows each path |
| 1479 | archives open and photos show sooner | neo-zip, neo-jpeg, neo-fast and neo-25dgui are built for speed; unzip about 3.4 times, CRC about 16 times and JPEG about 3 to 4 times faster on the build server's Xeon (not the owner's PC) |
| 1480 | files are read in larger pieces, several at once | `TUNE TEST DISK`; pieces of 64 KiB to 1 MiB, 1 to 8 requests, the least that comes within a tenth of the fastest |
| 1481 | the check of the system uses every processor | jobs stay on one island of L3 cache, 2 MiB pages for big shared blocks (only when measured faster); `hardware` call 57 |

- The rule: a faster way is used only when the job gets at least a tenth faster; else the plainer one stays. The ready profile for the Threadripper PRO 3945WX is a starting point by its number, not a measurement.
- **Fixed: two pairs of kernel calls had the same number** (55 and 56) since the radio and Sonic Catcher rounds, so in S-185 the icons of mounted disks, `HANGS` and the watch over a frozen desk did not work. They are 58 and 59 now, and a boot test looks at `HANGS`.
- **Fixed:** the kernel's file had grown past its limit because of debug information for every variable; line tables stay.
- Host tests: neo-fast 5 (every path against the plain one), neo-zip 6 (against the old unpacker), neo-jpeg 11 (the same pixels as before). In QEMU: the window, an NVMe disk, four processors. **Not measured on a real PC yet**: the numbers from QEMU say nothing about the gain.
- Not yet: the network card (the test machine's Marvell chip has no Neo driver), an interrupt for NVMe answers (the processor that asked waits for them), the graphics card (1260, 1267), the same on ARM (plain ways there).
- About 530 h (1477 140, 1478 150, 1479 60, 1480 90, 1481 80, fixes 10; 3.3 person-months). Running total about 294.3 person-months, 5.50 % of 5 350.

## Round 96 of 31 December 2026: the rest of the menus, Neo Kit's lists and colours, F1 everywhere (1412, 617 to 619, 733)

| Step | End user | Power user |
| --- | --- | --- |
| 1412 | a right click opens a menu in Lessons, the icon editor, the sound font editor, the 2.5D Room, the test tasks and Neo Kit windows too; it chooses what is under the pointer first, greyed rows say what cannot be done now | one table per window (`ctxrun::row`, `Ctx::table`); each row is a key of the window |
| 617 | lists with columns: a click on a title sorts, a drag moves the column; a second click or F2 edits in place; tabs with + and x, moved by drag; button sets Follow the look, Flat, Rounded, *Iskra* (Prefs › Look) | `columns`, `edit`, `sortcolumn`; `UI DRAG`, `UI EDIT`, `UI BUTTONS`; `Ui::part`, `Ui::release`, `EVENT_RELEASE` for windows that ask |
| 618 | round lamps, each state with its own mark | `Paint::lamp`, `Paint::button` |
| 619 | `COLOUR` (SR `BOJA`): six sliders, the Pirot kilim, the icons' colours, the last eight, a pipette for any place on the desk; Enter copies the code; the icon editor uses it (C) | `COLOUR #C0302A`, `COLOUR LAST`, `ENVARC:colours`, `WINDOW_PICK`, `EVENT_COLOUR` |
| 733 | F1 works in Icons, Lessons, Colour and the Room while they are open; ten more short help pages | `HELP PROGRAMS` (27), `Ctx::with_help`; PROGRAMS.md from the same source |

- Fixed: *Sound settings* in the menus of Sonic Catcher, Production and the sound font editor opened Network; a right click counted as a left one in five windows; two lines of the icon editor lay over each other; the boot test's assistance block gave back an empty disk.
- Host tests: neo-ui 19 (columns, drags, editing in place, tabs). In QEMU by picture and by boot blocks. **Not tested on a real PC.**
- Not yet: a list that remembers its columns' order, background work of K38 as its own list (the Caretaker shows it), menus in Sheet, Photos and Voyager's windows, which are not coded yet.
- About 240 h (1412 60, 617 to 619 130, 733 50; 1.5 person-months). Running total about 291.0 person-months, 5.44 % of 5 350.

## Round 95 of 31 December 2026: assistance without a model (1428)

| Part | End user | Power user |
| --- | --- | --- |
| The card | F8 or a right click in Quill: beside the text stand the next step, key sentences, dates and related files; a click goes there, puts a date into Today or opens the file | `ASSIST <file> [SUMMARY\|DATES [ADD]\|RELATED\|NEXT]` (SR `POMOZI`), text for `>` and `\|` |
| Key sentences | whole sentences of the text, marked *picked, not rewritten*; Copy puts them on the clipboard | how often a word comes back, without endings, marks and script; what is said once counts less after that (Luhn 1958, SumBasic 2005) |
| Dates | *15.1.2027.*, *15. januara*, *March 5*, *sutra*, *do petka*, *in 3 days*; deadlines in red | Today reads the same dates now; not taken for dates: versions, addresses, prices, hours |
| Notes and the day | a note with a date says so; `ASSIST` alone: what waits | `ASSIST NOTES [ADD]` |

- New crate `neo-assist` (`neo-assist.library`): 10 host tests, among them 11 texts that only look like dates and 4 000 random texts. F8 reaches programs as `ESC O W`. One module (`side.rs`) gives both cards their turn.
- Rules only: nothing is written by a machine, nothing leaves the computer, nothing happens by itself.
- **Not tested on a real PC.** Not yet: a card inside DreamCatcher's own window (it is not coded), sentences from PDF, the Calendar keeps no entries of its own, so dates go to Today.
- About 170 h (1.06 person-months). Running total about 289.5 person-months, 5.41 % of 5 350.

## Round 94 of 31 December 2026: a lesson beside the program (1434, the rest)

| Part | End user | Power user |
| --- | --- | --- |
| The card | P in Help › Learning › *Lessons…* opens the program and a small window beside it: one step, *Check*, *Again*, *Next*, *Open* | `LEARN <program> WINDOW`, `LEARN CARD CHECK\|NEXT\|AGAIN\|CLOSE` |
| The check | a step that makes a file is looked up in the file (Quill, NeoFilm, Sound Box, Production, Sonic Catcher, the sound font); any other step has *Did it* | the card reads files only, never the program's insides |
| The list | nine lessons (new: First steps, Radio), finished ones have a tick | `LEARN` lists them, the ticks are in `ENVARC:lessons` |

- Underneath: a program may have a second small window (`WINDOW_SECOND`, `Window::open_second`), which gets its turn whenever the program asks for events; the prompt no longer sleeps while a card is open.
- Fixed on the way: a bold *m* on Quill's page was a black block; the window's list opened only lessons 1 to 4 by number.
- Every manual (F2) ends with the way to its lesson.
- In QEMU: the card with Quill in both languages, the checks, the tick. **Not tested on a real PC, nor on a wide screen, where the card should stand beside the program instead of over its corner.**
- About 80 h (0.5 person-months). Running total about 288.4 person-months, 5.39 % of 5 350.

## Round 93 of 31 December 2026: Quill as printed (1433)

| Part | End user | Power user |
| --- | --- | --- |
| The page | Markdown and HTML open as on paper: bold, italics, headings in three sizes, lists, to-do boxes, quotes, code, tables, pictures, links; you write and change them right there | `QUILL OPEN <file> WYSIWYG\|MARKS`, `MENU SET QUILLVIEW`, F5 between the page and the marks |
| The style strip | Text, H1 to H3, B, I, S, code, three lists, quote, code block, table, picture, line; what is on is lit | F6 and the arrows without a mouse; the same buttons work in the marks view |
| Underneath | the file stays plain Markdown or HTML; what Quill does not know is a grey box and is not touched | `neo-page.library`: every letter on the page knows its bytes in the file, edits are written as marks or tags; `QUILL PRINTED <file>` says what is on the page; the HTML export is written by the same page |

- Fixed on the way: the Delete key typed `~` in Quill; F1 pressed twice typed `OP`; two spaces at a line's end (a new line in Markdown) and tables were lost in the HTML export.
- New keys everywhere: F5 and F6 reach a program as `ESC O T` and `ESC O U`.
- Host tests: 16, among them 2 400 random keys on five texts (never half a letter, tags always in pairs) and the export read back as the same page. In QEMU: the window in Serbian and English, writing, a table, a photo, a link, marking, the right-click menu.
- **Not tested on a real PC.** Not yet: the PDF still prints tables as plain rows; real fonts, a ruler, resizing pictures and page breaks are steps 1600 to 1611; HTML styles (CSS) are kept but not shown.
- About 260 h (1.63 person-months). Running total about 287.9 person-months, 5.38 % of 5 350.

## Round 92 of 31 December 2026: Sonic Catcher, recording sound (889, first part)

| Part | End user | Power user |
| --- | --- | --- |
| The window | Programs › Hi Fi Sound Box › *Record sound*: meters, the wave, R records, Space plays | input, quality and gain by keys, waiting for the first sound with half a second before it, a louder copy, Wave and the Sound Box one key away |
| Without the window | `CATCH TEST 5` says whether the microphone is good | `CATCH LIST, FROM, TEST, TO <name> <s>, QUALITY, GAIN, WAIT`; Neo BASIC passes `CATCH` |
| The driver | microphones and line inputs of HD Audio and USB | `hardware` call 56 (`HW_SOUND_IN`): the card's own ring of 1.36 s, isochronous IN over USB with selector units, lost frames counted |

- Privacy: only Neo DOS may ask for sound; nothing listens until it does; an unread recording stops in the kernel after three seconds; `PRIVACY ON` refuses it.
- Tested in QEMU with a known tone into HD Audio: 25 s of 48 kHz stereo in two files with no gap and no lost frame, voice in 24 kHz mono, waiting for sound, the window, a take recorded and played.
- **Not tested: USB recording (QEMU's USB sound has no input; only the descriptors were checked), a real PC, by ear.** Not yet: several tracks, punch-in, comping, latency compensation.
- About 110 h (0.69 person-months). Running total about 286.3 person-months, 5.35 % of 5 350.

## Round 91 of 31 December 2026: Production, make your own music (885, 886, 888, first parts)

| Part | End user | Power user |
| --- | --- | --- |
| The notes (885) | Programs › Hi Fi Sound Box › *Make music*: squares for the drums, a piano roll for the rest; it plays while you change it | patterns A to P, copy, length and loudness by keys; 4/4, 2/4, 3/4, 7/8, 9/8, 11/8 with their groups, 8 scales from major to hijaz, swing |
| The song (885) | a pattern in a bar with a click, up to 64 bars; the bar's loudness as a line | automation points, `PRODUCTION SET <file> melody points 0=20 4=100` |
| The mixer (886) | volume, place, echo, tone, mute, solo for each track | the same in the file: `bass volume=70 pan=-20 echo=30 tone=60 mute` |
| In and out (888) | E: WAV, each track on its own and MIDI beside the song; O opens MIDI too | `PRODUCTION NEW, SHOW, SET, EXPORT WAV\|STEMS\|MIDI\|ALL, IMPORT`; the song is text (`.neosong`); Neo BASIC passes `PRODUCTION` |

- New crate `neo-studio` (`neo-studio.library`, 14 host tests): the song, the sound (32 voices, eight sounds, a filter and an echo per track), the text file, MIDI type 1 out, type 0 and 1 in. 3 000 damaged MIDI files do it no harm.
- Nothing is lost: undo of 12 steps, unsaved work waits in `DH0:Music/unsaved.neosong`, an imported tune never takes an existing song's name.
- The window plays in mono (the sound card call takes one channel at a time); the WAV is stereo, 24 kHz, in parts of 40 seconds since a file on DH0: holds 4 MB. In QEMU without acceleration 5.2 s of music were made in 1.0 s.
- F1, F2, right click, a lesson (`LEARN PRODUCTION`, Help › Lessons), docs/manual/PRODUCTION(.sr).md, REAL-PC-TEST 4fp.
- **Not tested: by ear, a real PC, MIDI files from other programs.** Not yet: audio clips, groups and plug-ins, DAWproject, MOD import, recording (889).
- About 200 h (885 120, 886 45, 888 35; 1.25 person-months), counted since the plan's row 6 pulled these steps forward from 1.1. Running total about 285.6 person-months, 5.34 % of 5 350.

## Round 90 of 31 December 2026: internet radio, Serbian stations first (1346)

| Part | End user | Power user |
| --- | --- | --- |
| The radio | R in Hi Fi Sound Box, or Programs › Hi Fi Sound Box › *Radio · Serbian stations*: the list, Enter plays, the song's name in the window and on the Bar | `RADIO`, `RADIO PLAY <words\|number\|http://…>`; Neo BASIC passes `RADIO` too |
| Finding stations | Serbian ones the first time, R again for a new list | `RADIO LIST <country>`, `FIND <word>`, `GENRE <kind>`, `STATIONS`; `ENVARC:radioserver` for another directory |
| Your own stations | they stand first | `RADIO ADD http://… <name>`; plain M3U files `DH0:radio/mine.m3u` and `found.m3u` |

- New crate `neo-net` (7 host tests): one TCP connection's numbers, HTTP answers, playlists, ICY song titles, the directory's CSV. Fortress keeps the connection (`hardware` call 55, one at a time, no server side).
- The directory is radio-browser.info, open and free. Neo sends it the country or the word, nothing about the PC or the user, and only when the radio is opened the first time or a list is asked for.
- Plays MP3 over http. https and AAC stations are refused with a sentence that says why. Nothing is recorded.
- Fixed on the way: another folder chosen about nine times in a row ran Neo DOS out of its stack (the window opened itself from inside itself); it is a loop now. A full receive buffer told the station to stop and never told it to go on, so the sound stood for four seconds at a time.
- Boot test: a station and a directory on the test computer; the list, a station of one's own through a playlist, more than five seconds of sound without a hole in the recorded WAV. By hand in QEMU: USB sound 25 s without a hole, pause, refusals, a station that stops, 16 openings in a row. **Not tested: real stations and the real directory** (this computer's network does not reach them), by ear, a real PC.
- REAL-PC-TEST 4fo. About 130 h (0.81 person-months), counted toward 1.0. Running total about 284.3 person-months, 5.31 % of 5 350.

## Round 89 of 31 December 2026: the mini player on the Bar (1347)

| Part | End user | Power user |
| --- | --- | --- |
| The mini player | while Hi Fi Sound Box is open: previous, pause, next, the sound as bars and the track's name on the Bar; the wheel is the music's volume, a click on the name brings the window or puts it away, a right click changes the skin; on a narrow screen the name is left out and the buttons stay | `SOUNDBOX MINI ON\|OFF\|TOGGLE`, `ENVARC:barmini`; desk messages `LOOK_FX` 22 (state), 23 (name), 24 (on or off) |
| The music's own volume | + and - in the window, kept | `ENVARC:soundboxvolume` |

- Where: `user/display/src/mini.rs` (new), `main.rs`, `roots.rs`; `user/neodos/src/gramwin.rs`, `looks.rs`, `prefs.rs`; REAL-PC-TEST 4fn.
- On by default: it takes no room until the Sound Box is open, and stands for that window's own button on the Bar.
- Fixed on the way: choosing a skin showed the old desk turntable in every look (now only in Roots), and *Playing:* kept the first track's name when the next one started by itself.
- Tested in QEMU (screen pictures at 800 x 600 and 1920 x 1080): the buttons, the window to the Bar and back, the gliding name, the skin and the volume by key. Not tested: the wheel and Prefs by mouse, by ear, a real PC.
- About 90 h (0.56 person-months), counted toward 1.0. Running total about 283.5 person-months, 5.30 % of 5 350.

## Round 88 of 31 December 2026: ambient sound and the state as sound (1471)

| Part | End user | Power user |
| --- | --- | --- |
| A quiet bed of sound | Prefs › Sound › *Ambient sound*: rain, the sea, a café, a kafana at night, a radio, or the one that goes with the look; its own volume; one click in the Quick panel; quiet by itself in Focus, Quiet and a meeting | `AMBIENT RAIN\|SEA\|CAFE\|KAFANA\|RADIO\|LOOK\|OFF\|TOGGLE`, `VOLUME 0-100` (SR `AMBIJENT KISA\|MORE\|KAFE…`, `GLASNOCA`); `ENVARC:ambient`, `ambientvolume`; made as it plays by `neo_sound::bed` (no recordings); `hardware` call 54 |
| The state as sound | a switch: copying many files is a tone that rises to the end, a nearly full disk a low one | `AMBIENT STATE ON\|OFF\|TEST`, `ENVARC:statesound`; nearly full is under 64 MiB free |

- Where: `user/neo-sound/src/bed.rs` (new), `user/neodos/src/ambient.rs` (new), `main.rs`, `prefs.rs`; `user/display/src/main.rs`, `sound.rs`; `fortress/src/hda.rs`, `usbaudio.rs`, `syscall.rs`; REAL-PC-TEST 4fm.
- On USB sound the bed lies under everything; on a sound chip (HD Audio) it plays while nothing else does.
- Fixed on the way: a drop-down list low in Prefs opens upwards, and a page with many settings draws its rows closer.
- Tested in QEMU: recordings of USB sound and HD Audio without a hole, Focus keeps it quiet, the page in Prefs with the mouse (screen pictures). Not heard by a person yet, and not tested: the copy tone and the full-disk tone by ear, a real sound card.
- About 130 h (0.81 person-months), counted toward 1.0. Running total about 282.9 person-months, 5.29 % of 5 350.

## Round 87 of 31 December 2026: your own sounds (1468, 1470, 1473, 1474)

| Part | End user | Power user |
| --- | --- | --- |
| One sound for every program (1468) | windows, menus, notes and the timer are heard in the font you chose; a moment never stops the music and is never louder than it | `neo-sound.library` (new, no allocation, 9 host tests): the 40 moments, the 33 fonts, `play_moment`; `hardware` call 53 mixes a clip of one second at most into what is playing (HD Audio: with the next piece; USB sound: into the queue); Arena 22 uses it for attention, error and done; Neo BASIC `SOUND MOMENT "done"` (SR `ZVUK TRENUTAK`) |
| The editor (1470) | Prefs › Sound › *Edit the sound font*, or Look › Motion and sound: click a moment, click the bars, or take a WAV of yours; S keeps, E makes one ZIP; F1 help, F2 manual, a lesson in Help › Lessons | `SOUNDFONT EDIT`, `SET <moment> <synth 880:90 …\|file.wav>`, `RESET`, `SAVE AS`, `EXPORT`, `IMPORT` (SR `UREDI`, `POSTAVI`, `VRATI`, `SACUVAJ KAO`, `IZVEZI`, `UVEZI`); made fonts never change; `SOUNDFONT USE MINE` |
| Clicks you feel (1473) | a switch in Prefs › Sound: the end of a slider, a snapped window, a wheel step, a long press, a look tried on | `CLICKS ON\|OFF`, desk message `LOOK_FX` 19 |
| Sound for access (1474) | every moment can be written on the desk or spoken; its own volume | `ACCESS CAPTIONS ON`, `SOUNDFONT SAY ON`, `SOUNDFONT VOLUME`, `SPEAK VOLUME`, `GAMESOUND VOLUME` |

- Where: `user/neo-sound` (new), `user/neodos/src/soundfont.rs`, `soundedit.rs` (new), `prefs.rs`, `tutwin.rs`, `progdocs.rs`, `moderns.rs`, `arena22.rs`; `user/display/src/sound.rs` (new); `user/arena22`; `user/neo-basic`; `fortress/src/hda.rs`, `usbaudio.rs`, `syscall.rs`; REAL-PC-TEST 4fl.
- Tested in QEMU: SET, SAVE AS, EXPORT and IMPORT, volumes and spoken moments on a writable disk; a recording of USB sound in which the moment is heard inside a 440 Hz tone; one moment on HD Audio; the editor with F1, F2, a WAV from the list and S (screen pictures), Prefs › Sound, the Lessons window. Not heard by a person yet: how the sounds and the clicks are is for the real PC. Not tested: Arena 22's moments, spoken moments by ear, the Serbian texts on screen.
- Not done: a game pad's rumble (1473, waits for the pad driver), cutting a recording inside the editor (use Wave), ambient sound (1471), sounds from the window's side (1472).
- About 230 h (library and kernel 80, editor 60, desk clicks and Prefs 40, access 15, docs and tests 35; 1.44 person-months), counted toward 1.0. Running total about 282.1 person-months, 5.27 % of 5 350.

## Round 86 of 30 December 2026: 60 icons, a look's own icons, mixing sets, back to factory (1436 to 1438, second parts)

Coded beside round 85 in a thread of its own, on top of rounds 82 to 84 (PR 385).

| Part | End user | Power user |
| --- | --- | --- |
| 60 icons (1436) | 26 more: NVMe/SSD, network drive, the drawers Videos, Downloads, Received, Games and System, Quill document, Markdown, HTML page, e-book, icon pack, Caretaker, Treasury, Time Traveller, Tester's desk, Mail, Voyager, Calendar, Notes, Gramophone, keyboard, mouse, screen, headphones, Library (LIBS:) | `ICONS LIST` (SR `IKONE SPISAK`): the 60 by group with their numbers; `ICONS SETS` lists the sets (LIST no longer does); a shape can cut a hole (`CLEAR`) |
| A look's own icons (1437) | nine icons drawn the look's own way: Roots' record and speaker box, the woven basket and kilim drawer of Ja volim Srbiju, Spectrum's cassette, the QL Microdrive in both ICE looks, Gold Cabinet's cartridge, a smiling Help for Kids Soft | `icons::OWN`, `icons::icon_in(set, k)`; desk, Drawer, Neo Kit and the editor all draw through it; `ICONS` checks them (*9 icons of a look's own*) |
| Mixing sets by group (1437) | drives from one set, files from another | `ICONS MIX [<drives|drawers|files|system> <set>|OFF]` (SR `IKONE MEŠAJ`), ENVARC:iconmix; the desk hears LOOK_FX 16 |
| Desk icon size (1437) | View › Look › *Icons › Bigger on the desk*: 48, 64, 96, 16, 24, 32 px and round | `ICONS SIZE <16..96>|NEXT` (SR `IKONE VELIČINA`), ENVARC:iconsize, LOOK_FX 17; the column widens with the icons |
| An icon from another set (1438) | in the icon editor T takes the shown icon from the next set, O gives it back; the line under it says which set it is drawn in | `ICONS TAKE <icon> <set>|OFF` (SR `IKONE UZMI`), ENVARC:iconpick (about six icons, as a variable holds 64 letters), LOOK_FX 18 |
| Back to factory (1438) | View › Look › *Icons › Back to factory* (expert item) | `THEME RESET [ICONS|LOOK|ALL]` (SR `TEMA VRATI`): icons follow the look, 48 px, no mixing, no icon taken; my set stays kept; `THEME EDIT` opens Theme Central and says how to change icons |

- Where: `user/neo-gfx/src/icons.rs` (26 icons, `CLEAR`, `OWN`, `icon_in`, `GROUPS`, `group_of`, `icon_by_word`), `user/neodos/src/iconsets.rs` (LIST, MIX, TAKE, SIZE, THEME RESET, `for_icon`), `iconedit.rs` (T and O), `drawer.rs`, `kitmore.rs` (THEME EDIT, RESET), `whatsnew.txt`, `user/display/src/main.rs` (`icon_set_for`, the size, LOOK_FX 16 to 18, View menu); REAL-PC-TEST 4fj.
- Tested in QEMU (serial): `ICONS` (*9 icons of a look's own*, *33 look sets, each draws all 60 icons: 3960*), `ICONS LIST`, `ICONS MIX files neon` and the list, `ICONS TAKE 20 geos`, `ICONS TAKE 99 geos` refused, `ICONS SIZE 64` and `NEXT`, `THEME RESET`; the boot test checks it. Not tested: the desk at 96 px and the editor's T and O by mouse (for the real PC, 4fj).
- Decided on the way: the grid stays 48 (every shape already on it; the size slider draws 16 to 96 from it), not the 64 of the proposal; the size is a menu item that steps through six sizes, because the Prefs › Look page has no room for another row.
- Not done: the status lamp that changes (1439), pixel tuning at 16 and 24 px, changing an icon's shapes, importing a picture, parts of the look beyond icons in one editor, device icons that come and go on the desk (USB, CD, phone), the Drawer at other sizes, a slider in Prefs.
- About 80 h (code 55, docs and test 25; 0.50 person-months), counted toward 1.0. Running total about 280.69 person-months, 5.25 % of 5 350.

## Round 85 of 30 December 2026: sound fonts and the clicks you feel (1466 to 1469, 1473, first parts)

Owner's order (30 December): icon sets, then sound fonts and haptics, then update S-182.

| Part | End user | Power user |
| --- | --- | --- |
| The sound font and SOUNDS: (1466) | pick a font, or let it follow the look; every program's moments then sound in that voice | `SOUNDFONT LIST|USE <font>|AUTO|OFF|PLAY <moment> [<font>]|INFO <name>` (SR `ZVUCNIFONT`); fonts of your own in `SOUNDS:` (DH0:sounds/) as `<name>.neosound/font.txt`: `name=`, `author=`, `licence=`, `base=`, `voice=`, one line per moment (`synth hertz:ms …` or a 24 kHz mono 16-bit WAV beside it); missing moments come from the base font; `SOUNDFONT MAKE <name> [FROM <font>]` writes one to start from |
| The 40 moments (1467) | system, windows, files, messages, input, time and devices, each with a line saying when it sounds | `SOUNDFONT MOMENTS`; a moment is a shape (scale steps and lengths) that each font plays in its own root, scale, voice and pace |
| One call for programs (1468) | — | `soundfont::moment("done")` in Neo DOS (errors, awards); `SOUNDFONT MOMENT <m>` from scripts and Neo BASIC (`DOS "SOUNDFONT MOMENT done"`); quiet while SOUNDSET is OFF, so the Quiet, Meeting and Focus profiles silence it |
| A font for every look (1469) | 33 fonts: Neo Silver's chime, ICE's QL beeps, Roots' marimba, the frula on a Balkan scale for Ja volim Srbiju, chip tunes, a low horn, glass bells, the ZX speaker, a Night Neon synth, a xylophone for Kids Soft… | the six SOUNDSET sets keep their six moments exactly as before; the other 34 moments of each are made in the same voice |
| Clicks you feel (1473) | `CLICKS ON` (SR `KLIKOVI`): a very short soft click when a list is at its edge (the Drawer, TESTER WINDOW, LESSONS) | `soundfont::haptic()`, ENVARC:clicks, off by default |

- Where: `user/neodos/src/soundfont.rs` (new), `soundset.rs`, `main.rs` (SOUNDS: assign, commands, help), `drawer.rs`, `testwin.rs`, `tutwin.rs`, `trophy.rs`; REAL-PC-TEST 4fh.
- Tested in QEMU (serial, no speakers): `SOUNDFONT`, `MOMENTS`, `USE neon`, `PLAY done`, `PLAY error frula`, `MAKE moj FROM candy` on a writable disk, `INFO moj` (*moments 40/40*), `USE moj`, `PLAY mail` from the file, `ASSIGN` with SOUNDS:; the boot test checks it. Not heard: no sound in this test, so how the fonts sound is for the real PC (4fh). Not tested: a WAV in a font, the clicks (no speakers here). Not done: the Prefs › Sound page with a list and Play, the theme editor's Sounds tab (1470), window open and close sounds from the desk, spatial earcons (1472), a game pad's rumble.
- About 110 h (code 70, docs and test 40; 0.69 person-months), counted toward 1.0. Running total about 280.19 person-months, 5.24 % of 5 350.

## Round 84 of 30 December 2026: the icon colour editor (1438, first part)

| Part | End user | Power user |
| --- | --- | --- |
| Icon editor (1438) | Prefs › Look › *Icons › Edit colours…*: click a colour of the set, then a new one, and every icon changes at once; S keeps it as *my set*, F brings the factory colours back; the original set is never changed | `ICONS EDIT [<icon number>]` (SR `IKONE UREDI`); my set is ENVARC:iconbase (the set it started from, which gives the style) plus iconmine and iconmine2 (eight colours each, as a variable holds 64 letters) |
| My set (1438) | `ICONS SET MINE` puts your set back after another one | the desk gets the colours as LOOK_FX 14 (place and colour) and the base set as LOOK_FX 15, and redraws after each eight |

- Where: `user/neodos/src/iconedit.rs` (new), `iconsets.rs`, `main.rs`, `whatsnew.txt`, `user/display/src/main.rs`; REAL-PC-TEST 4fg.
- Tested in QEMU: `ICONS EDIT 9` showed the USB stick; a click on blue and on red made it red, S saved the three variables and `iconset mine`; with a red outline the desk icons were framed in red (screen pictures r84-*). Not tested: F, Tab, up and down arrows (simple code). Not done: changing an icon's shapes and pixels, taking an icon from another set, importing a picture, the size slider, parts of the look beyond icons (1438 rest).
- About 55 h (code 35, docs and test 20; 0.34 person-months), counted toward 1.0. Running total about 279.50 person-months, 5.22 % of 5 350.

## Round 83 of 30 December 2026: a set of icons for every look (1437, first part)

Owner's rule (26 December): every theme has its own icon set.

| Part | End user | Power user |
| --- | --- | --- |
| A set per look (1437) | change the look and the icons change with it: 33 sets, from Neo Retrofuture to Kids Soft; GEOS in black and white, Spectrum and SymbOS in their machines' colours, Night Neon dark with bright edges | `icons::LOOK_SETS`: palette plus style (gradient, flat, pixel, neon) over the same 34 shapes; the eight-colour and computer looks take their machines' palettes; `scripts/icon-look-sets.py` makes the palettes, `icon-look-sets-preview.py` the picture |
| Choose a set (1437) | Prefs › Look › *Icons › Follow the look* and *Icons › All sets* | `ICONS SETS` (SR `IKONE SETOVI`), `ICONS SET <set>|LOOK` (SR `IKONE POSTAVI`), kept in ENVARC:iconset; the desk hears it at once (LOOK_FX 13) |
| Check (1437) | — | `ICONS` draws every icon in every set (2 244 pictures): at least a fifth of the square at 48 px, whole pixels in the pixel sets; the boot test checks it, so no look is left without a set |

- Where: `user/neo-gfx/src/icons.rs`, `user/neodos/src/iconsets.rs` (new), `kitmore.rs`, `drawer.rs`, `main.rs`, `whatsnew.txt`, `user/display/src/main.rs`; `docs/img/icon-sets/look-sets-33.png`; REAL-PC-TEST 4ff.
- Tested in QEMU: `ICONS` (*33 look sets, each draws all 34 icons: 2244*, *ICONS: all good.*), `ICONS SETS`, `ICONS SET geos|neon|LOOK`; the desk and the Drawer in Night Neon and GEOS (screen pictures r83-*). Not tested: the Prefs entries by mouse, Win+L through all 33 looks. Not done: a few icons of its own per look, hand-tuned 16 and 24 px pixels, the size slider and mixing sets by group, View › Icons (1437 rest); the editor is 1438.
- About 60 h (code 35, docs and test 25; 0.38 person-months), counted toward 1.0. Running total about 279.16 person-months, 5.22 % of 5 350.

## Round 82 of 30 December 2026: the base set of icons (1436, first part)

Owner's order (30 December): icon sets first, then sound fonts and haptics, then update S-182.

| Part | End user | Power user |
| --- | --- | --- |
| Base set (1436) | 26 new icons beside the first eight: USB stick, CD/DVD, RAM:, network, floppy, printer, picture, sound, video, archive, script, Neo BASIC, program, font, look, PDF, spreadsheet, unknown, open drawer, Documents, Pictures, Music, full Bin, phone, camera, disk image | the same vector shapes on a 48 grid in the 16 colours of step 225, four sizes; `ICONS` checks every one (the cover share steady across sizes, at least a fifth at 48 px) |
| File type → icon (1436, 226) | in the Drawer each kind of file has its own picture: a rocket for programs, notes for sound, a red band for PDF | `datatypes::Kind::icon()` points each kind at its icon; the numbers of the first eight stay, so older programs keep working |
| Desk icons (1436, 1411) | DH0:, RAM: and the Bin on the desk are drawn from the same set; in the high-contrast look only black, white and yellow | `draw_desk_things` renders `icons::SET` 0, 10 and 6 at 48 px with the hover glow |

- Fixed: the MagicWB credit in `icons.rs` now names Martin Huttenloher (as FEATURES does).
- Where: `user/neo-gfx/src/icons.rs`, `datatypes.rs`, `user/display/src/main.rs`; REAL-PC-TEST 4fe.
- Tested in QEMU: `ICONS` listed all 34 and said *ICONS: all good.*; the desk and the Drawer showed the new icons (screen pictures r82-*). Not tested: high contrast on the desk, the Neo Kit tab (same render path). Not done: the other ~26 icons, the 64 grid, the status lamp, `ICONS LIST`, a set per look (1437) and the editor (1438).
- About 50 h (code 30, docs and test 20; 0.31 person-months), counted toward 1.0. Running total about 278.79 person-months, 5.21 % of 5 350 (with the Hi Fi Sound Box work of PR #388 merged from main).

## Round 81 of 30 December 2026: the lessons in a window (1434)

Block 6 of the plan from 5 % to 10 % (Quill and NeoFilm; 1434 the lessons in a window).

| Part | End user | Power user |
| --- | --- | --- |
| Lessons window (1434) | Help › Learning › *Lessons…*: the lessons of Quill, NeoFilm, Gramophone and the Room in one window, step by step; P opens the program to try them | `LESSONS` (SR `LEKCIJE`); the steps are the very same text as `LEARN <program>` (the lesson tables are shared), shown by the manual viewer of step 734 |

- Where: `user/neodos/src/tutwin.rs` (new), `quillhelp.rs`, `neofilm.rs`, `gramwin.rs`, `room.rs`, `main.rs`, `user/display/src/main.rs`; REAL-PC-TEST 4fd.
- Tested in QEMU: `LEKCIJE`, the list, down arrow and Enter showed the NeoFilm lesson, P opened NeoFilm (screen pictures r81-*). Not tested: clicks in the list and the wheel (same code paths as other windows). Not done: the First steps tour in the window, a check mark when a step is done, references in each program's F1 (1434 rest).
- About 70 h (code 40, docs and test 30; 0.44 person-months), counted toward 1.0. Running total about 276.12 person-months, 5.16 % of 5 350.

## Round 80 of 30 December 2026: the disk's health on the status strip (763)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| The Lamp on the Bar (763) | when the disk is old, hot or failing, the thin strip under the menu bar turns amber; a click or `LIGHTS` says what to do (a backup) | the NVMe health verdict is asked at most every ten minutes and joins the strip's reasons; the same rules as `DISKHEALTH` |

- Where: `user/neodos/src/health.rs`, `lights.rs`; REAL-PC-TEST 4fc; boot test with QEMU's NVMe critical warning.
- Tested in QEMU: with `smart_critical_warning=4` DISKHEALTH said *failing* and LIGHTS showed the amber disk line. Not tested on a real disk (4fc). Not done: the Caretaker's Disks page and SATA SMART (763 rest).
- About 30 h (code 12, docs and test 18; 0.19 person-months), counted toward 1.0. Running total about 275.68 person-months, 5.15 % of 5 350.

## Round 79 of 30 December 2026: renaming in the Drawer with F2 (617, K33)

Block 5 of the plan from 5 % to 10 % (window base, 617 to 619 rest).

| Part | End user | Power user |
| --- | --- | --- |
| Edit in place (617, K33) | in the Drawer, F2 (or the right-click menu's *Rename*) lets you type a new name right there; Enter renames, Esc keeps the old one, UNDO brings it back | the same RENAME as Neo DOS (same volume, never over a file that is there); the folder stays, only the name changes; space, `/` and `:` are not taken |

- Where: `user/neodos/src/drawer.rs`; REAL-PC-TEST 4fb.
- Tested in QEMU: F2 on *pismo.txt*, Backspace, `md`, Enter renamed it to *pismomd* and the Drawer showed the new name (screen pictures r79-*). Not tested: Esc, the menu entry, UNDO after it (they use code that was tested). Not done: F2 in Cabinet Pro and DreamCatcher lists, column widths, tabs and ToolBar by drag (617 rest).
- About 40 h (code 20, docs and test 20; 0.25 person-months), counted toward 1.0. Running total about 275.49 person-months, 5.15 % of 5 350.

## Round 78 of 30 December 2026: an image to a USB stick, checked (763)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| Write to USB stick (763) | Disks › *Write image to USB stick…*: a Neo image goes onto a stick without Rufus or another PC; nothing is written until you add YES, because the stick's old contents cannot come back | `IMAGE WRITE <image> TO <USB0|USB1> [YES]` (SR `DA`); a volume on that stick is let go first; an image on the same stick is refused |
| Checks (763) | a damaged download is caught before the stick is touched | the image against `<image>.sha256` when it lies beside it; the kernel reads back every 32 KiB piece and compares (HW call 52, `fortress/src/mounts.rs`) |

- Where: `user/neodos/src/image.rs` (new), `fortress/src/mounts.rs`, `fortress/src/syscall.rs`, `user/neo-rt/src/lib.rs`, `user/display/src/main.rs`; REAL-PC-TEST 4fa; boot test checks the plan, the refusals and that the stick holds the image byte for byte.
- Tested in QEMU with two USB sticks: the plan, YES and DA, the wrong .sha256, the image on the same stick, the image from RAM:; the written stick compared with `cmp`. Not tested on a real stick yet (4fa). Not done: the Caretaker's Disks page, the Lamp on the Bar, SATA SMART (the rest of 763).
- About 60 h (code 35, docs and test 25; 0.38 person-months), counted toward 1.0. Running total about 275.24 person-months, 5.14 % of 5 350.

## Round 77 of 30 December 2026: the TLSF timing test in CI (777)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| Timing test (777) | sound and other real-time work never wait longer for memory, however full it is; the self-test boot proves it on every build | the TLSF pool counts its list steps (inserts, removes, a second bitmap look); the self-test asserts at most 3 per allocation and 3 per free over 512 blocks x 8 rounds, and prints them |
| Why steps, not cycles | the same check passes in an emulator and on a real PC | cycles in QEMU (TCG) say little and change from run to run, so CI checks the count; cycles are still printed for real hardware |

- Where: `fortress/src/mem/tlsf.rs`, `scripts/test-boot-x86_64.sh`; REAL-PC-TEST 4ez.
- Tested in QEMU: the self-test boot printed *3 steps per allocation and 3 per free at most (constant time)*. Not tested on real hardware yet (4ez).
- About 25 h (code 10, docs and test 15; 0.16 person-months), counted toward 1.0. Running total about 274.86 person-months, 5.14 % of 5 350.

## Round 76 of 30 December 2026: what is new, and the Generalka label (765)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| What is new (765) | Help › About… › *What is new in this release*: this release's news in plain words, in Serbian or English | `WHATSNEW` (SR `NOVO`); the lines are `user/neodos/src/whatsnew.txt`, one per line, Serbian and English |
| The Generalka label (765) | the list and `VER` say whether this release brings new features or is a Generalka, only fixes | built with `NEO_GENERALKA=1` |
| Renewal's news (279, 765) | an update from a stick shows the same news | `make-update-package.sh` makes NEWS.sr and NEWS.en from whatsnew.txt, the release's kind first (the old hand-written NEWS files were stale) |

- Where: `user/neodos/src/whatsnew.rs`, `whatsnew.txt`, `main.rs`, `user/display/src/main.rs`, `scripts/make-update-package.sh`; REAL-PC-TEST 4ey; boot test checks `WHATSNEW`.
- Tested in QEMU: Help › About… › *What is new in this release* typed `WHATSNEW` and showed the list in Serbian (screen pictures); the NEWS-making part of the update script was run on its own. Not done: Miri and sanitizers in CI (they need a nightly Rust in CI); a whole update package was not built this round.
- About 35 h (code 20, docs and test 15; 0.22 person-months), counted toward 1.0. Running total about 274.7 person-months, 5.13 % of 5 350.

## Round 75 of 30 December 2026: *Settings of this program* from every program (762)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| In the programs' own menus (762) | the right-click menus of the Gramophone, Quill, NeoFilm and the Drawer end with *Settings of this program* (Win+,) | the entry opens the program's Prefs hub straight in the desk's Prefs window: Sound, Language and keyboard, Screen and power, Look |
| From the desk (762) | Win+, the gear tab and the title's right-click menu work while such a program runs | those programs run inside Neo DOS, so typing `PREFS HERE` waited until they closed; the desk now opens their hub itself, other programs still get `PREFS HERE <name>` |

- Where: `user/neodos/src/ctxrun.rs`, `gramwin.rs`, `quillwin.rs`, `neofilm.rs`, `drawer.rs`, `user/display/src/main.rs`; REAL-PC-TEST 4ex.
- Tested in QEMU: the Gramophone's right-click menu › *Settings of this program* opened Prefs › Sound with the Gramophone still open (screen pictures). Not tested: the same entry in Quill, NeoFilm and the Drawer, Win+, and the gear tab (they share the code that was tested).
- About 40 h (code 25, docs and test 15; 0.25 person-months), counted toward 1.0. Running total about 274.45 person-months, 5.13 % of 5 350.

## Round 74 of 30 December 2026: the event scripts' page and the blank event (770)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| The Startup Editor's page (770) | Prefs › Screen and power: a switch for event scripts, their list, and *Script when the saver starts* | the controls type `EVENTS ON|OFF`, `EVENTS`, `EVENTS EDIT blank`; also in `PREFS screen` |
| Edit a script (770) | the script opens in Quill, with a short example the first time | `EVENTS EDIT <event>` (SR `UREDI`) |
| The blank event (770) | a script of yours runs when the screen saver starts | `DH0:s/on-blank`; Neo DOS tells the desk whether it exists (`MENU_PREFS` key 15), the desk types `EVENTS FIRE blank` only then |

- Where: `user/neodos/src/events.rs`, `prefs.rs`, `main.rs`, `user/display/src/main.rs`, `savers.rs`; REAL-PC-TEST 4ew; boot test fires the blank event.
- Tested in QEMU: `SAVER STARS` and `SAVER TEST` ran DH0:s/on-blank and the saver stayed on; the Prefs page with the three rows; `EVENTS EDIT blank` opened Quill with the example (screen pictures). Not done: the battery-low event (it needs ACPI's battery methods, which Neo does not run yet); the switch's Off was not clicked in QEMU.
- About 50 h (code 30, docs and test 20; 0.31 person-months), counted toward 1.0. Running total about 274.2 person-months, 5.13 % of 5 350.

## Round 73 of 26 December 2026: hidden messages on the lock screen (768), the whole message (771), the lock fixed

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| Hidden notifications (768) | while the desk is locked Dijana's messages wait; the lock screen shows only how many; after unlocking she says the last one | `LOCK_HELD` in the desk counts them; nothing of the text is drawn while locked |
| Copy the whole message, other script (771) | Neo DOS's right-click menu: *Copy the whole message*, *Clipboard to Cyrillic*, *Clipboard to Latin* | the entries type `CLIP LAST`, `CLIP CYRILLIC`, `CLIP LATIN` |
| Fix: the lock screen | `LOCK` and Win+Shift+L show the lock screen again and close no window | the kernel's lock messages used the code 0x1D, which is also Alt+F4 (round 20), so the desk closed the front window; now 0x1A |

- Where: `user/display/src/main.rs`, `user/terminal/src/main.rs`, `fortress/src/lock.rs`; REAL-PC-TEST 4eu.
- Tested in QEMU: `TIMER 0:05`, `LOCK`: the lock screen with *1 waiting (hidden)*, Enter brought the desk back with all windows and the bubble *Time is up!*; the menu's *Copy the whole message* after `VER` and *Clipboard to Cyrillic* (screen pictures). Not tested: Win+Shift+L on a real keyboard, a PIN per profile (profiles are 1.1).
- About 45 h (code 25, fix 10, docs and test 10; 0.28 person-months), counted toward 1.0. Running total about 273.9 person-months, 5.12 % of 5 350.

## Round 72 of 26 December 2026: the Drawer's own loop (764), three fixes

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest), and three bugs found while filming the 5 % video.

| Part | End user | Power user |
| --- | --- | --- |
| The Drawer's loop (764) | Disks › *Drawer DH0: as icons* now stays live: arrows choose, Enter or a second click opens, the wheel scrolls, a right click gives a menu | `DRAWER <volume:> GO` (SR `KRENI`); H or F3 hidden files, N or F4 notes, L copies the link, Esc back to Neo DOS with the Drawer open; the opened icon runs `OPEN <volume:file>`; plain `DRAWER <volume:>` stays as it was for scripts |
| Fix: Room title | the window and Bar button say *Soba* in Serbian | the title follows `lang` when the window opens |
| Fix: Gramophone with an HDA card | the song plays and the time runs | the sound chip answers only after a piece has played, so the Gramophone sent pieces in a loop that never ended; now one piece per turn, then it reads keys and draws |
| Fix: NeoFilm titles at the Quick level | a title added from the bin shows on a T track | the Quick level shows T once a title is on the timeline, and the title over the picture too |

- Where: `user/neodos/src/drawer.rs`, `main.rs`, `room.rs`, `gramwin.rs`, `neofilm.rs`, `user/display/src/main.rs`; REAL-PC-TEST 4et.
- Tested in QEMU: arrows, scrolling a row, the right-click menu and *Open* (Pesma.wav opened in Talas) in the Drawer; *Soba* in the title and on the Bar; the Gramophone with `-device intel-hda -device hda-output` played a 44.1 kHz stereo WAV (the tone is in QEMU's recorded sound) and the clock ran to 0:06; NeoFilm's T track with the VHS title (screen pictures). Not tested: gaps between pieces on a real HDA card, F3 and F4 keys (only H and N were pressed).
- About 60 h (Drawer 40, fixes 12, docs and test 8; 0.38 person-months), counted toward 1.0. Running total about 273.6 person-months, 5.11 % of 5 350.

## Round 71 of 26 December 2026: the Drawer's notes, hidden files and link (764, 773)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| Notes in the Drawer (764) | a file with a note gets a yellow corner and the note's first words under its name | `DRAWER NOTES ON|OFF` (ENVARC:drawernotes, on by default), notes from `FILENOTE` (DH0:filenotes) |
| Hidden files (764) | dot files, `.info`, Quill's `.neo-keep` copies and the notes file stay out of sight; the strip says how many | `DRAWER HIDDEN ON|OFF` (ENVARC:drawerhidden), Disks › *Drawer › Show/Hide hidden files* (expert items) |
| Copy link to a folder (773) | Disks › *Drawer › Copy link* | `DRAWER LINK` puts `neo:folder/<volume:folder>` in the clipboard |

- Where: `user/neodos/src/drawer.rs`, `user/display/src/main.rs`; REAL-PC-TEST 4es.
- Tested in QEMU: DH0: with pismo.txt and its note *Za baku*, .skriven hidden (2 hidden), HIDDEN ON, LINK and CLIP (screen picture).
- Not done yet: F-keys and clicks inside the Drawer (it has no window loop of its own yet), a Prefs switch, editing a note in place.
- About 60 h (code 40, docs and test 20; 0.38 person-months), counted toward 1.0. Running total about 273.2 person-months, 5.11 % of 5 350.

## Round 70 of 26 December 2026: the pause everywhere (769 rest)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| Frost from everywhere (769) | the Caretaker's *Hold* and *Go*, and `FREEZE`/`THAW`/`PAUSE`/`RESUME` in Neo DOS, frost and thaw the program's window just as its Bar button does | Neo DOS tells the desk only when Fortress did it (`SNAP` 30 frost, 31 thaw, with the task); Neo DOS's own windows are never frosted |

- Where: `user/display/src/main.rs`, `user/neodos/src/main.rs`, `morphos.rs`; REAL-PC-TEST 4er.
- Tested in QEMU: `RUN hello-window &`, `FREEZE hello-window` put the snowflake on its Bar button and frosted it, `THAW hello-window` took both away. The Caretaker's buttons were not clicked in QEMU.
- About 25 h (code 15, docs and test 10; 0.16 person-months), counted toward 1.0. Running total about 272.8 person-months, 5.10 % of 5 350.

## Round 69 of 26 December 2026: pause a program, copy a Prefs link (769, 773)

Block 4 of the plan from 5 % to 10 % (MorphOS 1.0 rest).

| Part | End user | Power user |
| --- | --- | --- |
| Pause from the Bar (769) | right click a program's Bar button (or title bar) › *Pause or go on*: the window turns pale as frosted glass with a snowflake, its Bar button shows a small snowflake; the same item lets it go on | the PAUSE and RESUME of steps 206 and 207 (HW call 32) with the window's owner; `FREEZE`/`THAW` in Neo DOS do the same, and a program that draws again loses the frost; Fortress now lets the desk send only PAUSE and RESUME; Neo DOS and the programs it runs inside itself (Quill, Gramophone, NeoFilm) are system tasks and stay running, and Dijana says why |
| Copy link in Prefs (773) | every Prefs page has *Copy link* top right; the button then says *Link copied* | puts `neo:prefs/<word>` in the clipboard through `LINK COPY PREFS <word>`; the link typed or clicked opens the page |

- Where: `user/display/src/main.rs`; REAL-PC-TEST 4eq.
- Tested in QEMU: `RUN hello-window` paused from its Bar button (frost, snowflake, screen picture) and went on again; Prefs › Menus › *Copy link* turned to *Link copied*; `LINK COPY PREFS look` then `CLIP` shows `neo:prefs/look`.
- Fixed: the bilingual right-click menu was too narrow for *Settings of this program* (now twice the one-language width).
- Not done yet: the pause button in the Caretaker, frost when FREEZE comes from Neo DOS (it shows only from the Bar), pausing a program that Neo DOS runs inside itself, *Copy link* on folders in Cabinet.
- About 55 h (pause and frost 30, copy link 10, docs and test 15; 0.34 person-months), counted toward 1.0. Running total about 272.6 person-months, 5.10 % of 5 350.

## Round 68 of 26 December 2026: rounded menus (696 rest, menus)

Block 3 of the plan from 5 % to 10 % (the softer desk).

| Part | End user | Power user |
| --- | --- | --- |
| Rounded menus (696 rest) | the Neo menu, the menu bar's menus and their submenus, the right-click menus and the Quick panel get the same small rounded corners as the windows, in every look that rounds; ICE, Grey Office and the other square looks keep square menus | `MENU SET ROUND ON|OFF` (SR `MENU POSTAVI OBLO`, ENVARC:menuround), Prefs › Look switch; one `Rounded` guard saves the pixels under the four corners before the menu is drawn and puts them back when the drawing ends, then draws the arc's edge |

- Where: `user/display/src/main.rs`, `user/neodos/src/menus.rs`; REAL-PC-TEST 4ep.
- Tested in QEMU: Candy with View › Look › open, both menus rounded (screen picture).
- Not done yet: requesters, Neo DOS's own pop-ups and the Neo Kit windows; a radius per look.
- About 45 h (code 30, docs and test 15; 0.28 person-months), counted toward 1.0. Running total about 272.3 person-months, 5.09 % of 5 350.

## Round 67 of 26 December 2026: the see-through Bar and menu bar (430a first part)

Block 3 of the plan from 5 % to 10 % (the softer desk).

| Part | End user | Power user |
| --- | --- | --- |
| See-through Bar (430a, E17) | the Bar and the menu bar can show the desk behind them, softened, from 0 (solid, the default) to 80 % | `MENU SET TRANSLUCENT 0..80` (ENVARC:bartranslucent), Prefs › Look slider; eight pixels averaged across as a light blur, from the desk's kept picture, so it costs little; the Paper look stays solid |

- Where: `user/display/src/main.rs`, `user/neodos/src/menus.rs`; REAL-PC-TEST 4eo.
- Tested in QEMU: Bright Pane with 60 %, the Bar's pixels take the desk's blue (screen picture).
- Not done yet: the blur behind small menus and pop-ups.
- About 50 h (40 code, 10 docs and test; 0.31 person-months), counted toward 1.0. Running total about 272.0 person-months, 5.08 % of 5 350.

## Round 66 of 26 December 2026: disks and the Bin on the desk (1411 first part)

Block 3 of the plan from 5 % to 10 % (the softer desk).

| Part | End user | Power user |
| --- | --- | --- |
| Disks and the Bin on the desk (1411) | DH0:, RAM: and the Bin (*Kanta*) as icons at the top of the left column; a click marks one, a double click opens the disk's drawer or the Bin's list | `DESK ICONS ON|OFF` (SR `STO IKONE DA|NE`) = `MENU SET DESKICONS`, ENVARC:deskicons, Prefs › Look; iconified windows go under them; the double click types the command in Neo DOS, as a menu item does |

- Where: `user/display/src/main.rs`, `user/neodos/src/menus.rs`, `puma.rs`; REAL-PC-TEST 4en.
- Tested in QEMU: the icons drawn, a double click on the Bin ran `bin` in Neo DOS (screen picture), DESK ICONS OFF took them away.
- Not done yet: USB sticks and discs as they come and go, the column of recent documents, dragging files to the Bin, Dijana in the corner of the desk.
- About 90 h (icons and clicks 60, setting and Prefs 15, docs and test 15; 0.56 person-months), counted toward 1.0. Running total about 271.7 person-months, 5.08 % of 5 350.

## Round 65 of 26 December 2026: the Kids Soft look (1410 first part)

Block 3 of the plan from 5 % to 10 % (the softer desk).

| Part | End user | Power user |
| --- | --- | --- |
| Kids Soft, SR *Meko za decu* (1410) | look 32: a sky to meadow desk with big soft bubbles, sunny title bars, thick rounded window edges, big round title buttons with white signs (minus, square, cross) | `SETENV SAVE look kidsoft` (also `meko`, `deca`), View › Look, Win+L after Night Neon, LOOKMENU |

- Where: `user/neo-look/src/lib.rs`, `user/display/src/main.rs`, `user/neodos/src/main.rs`; REAL-PC-TEST 4em.
- Tested in QEMU: Kids Soft with the Tester window open (screen picture).
- Not done yet: large tiles, the Roboto type, the translucent Bar (430a), and the Kids profile picking it by itself (profiles are 1.1).
- About 60 h (look 50, docs and test 10; 0.38 person-months), counted toward 1.0. Running total about 271.1 person-months, 5.07 % of 5 350.

## Round 64 of 26 December 2026: the Night Neon look (1409 first part)

Block 3 of the plan from 5 % to 10 % (the softer desk).

| Part | End user | Power user |
| --- | --- | --- |
| Night Neon, SR *Noćni neon* (1409) | look 31: a dark violet desk with a neon street of old Belgrade signs along the bottom, every window outlined in its own neon colour (pink, cyan, purple, orange), three round neon title buttons, desk buttons outlined in neon | `SETENV SAVE look neon` (also `nocnineon`, `terazije`), View › Look, Win+L after Candy, LOOKMENU; the colour comes from the window's name, so it stays the same; the street is drawn once and copied |

- Where: `user/neo-look/src/lib.rs`, `user/display/src/main.rs`, `user/neodos/src/main.rs`; REAL-PC-TEST 4el.
- Tested in QEMU: Night Neon with Quill and First steps open (screen picture).
- Not done yet: the neon icon set and `ICONS NEON` on any dark look; the Neo DOS window and Quill's page keep their light colours.
- About 80 h (look 65, docs and test 15; 0.5 person-months), counted toward 1.0. Running total about 270.7 person-months, 5.06 % of 5 350.

## Round 63 of 26 December 2026: the Candy look, Quill's keys in its manual, step 1433 (1408 first part)

Block 3 of the plan from 5 % to 10 % (the softer desk).

| Part | End user | Power user |
| --- | --- | --- |
| Candy, SR *Ratluk* (1408) | look 30: a rose to pistachio desk with soft pinstripes, gel title bars with a shine, round gel title buttons, gel buttons on the desk, rounded windows | `SETENV SAVE look candy` (also `ratluk`, `gel`), View › Look, Win+L after First Desk, LOOKMENU; drawn by the processor, no 3D driver; neo-look.library knows it |
| Quill's keys in `MANUAL QUILL` (733) | the key list in Neo DOS has Ctrl+T, Ctrl+N, Ctrl+P, F7 and the right click, as F1 in the window already had | `quillhelp.rs` |
| Step 1433 written | Quill's own WYSIWYG view (*As printed*), block 6, +3 pm in 1.0 | ROADMAP SR+EN, plan files |

- Where: `user/neo-look/src/lib.rs`, `user/display/src/main.rs`, `user/neodos/src/main.rs`, `quillhelp.rs`; REAL-PC-TEST 4ek.
- Tested in QEMU: Candy on the desk with Quill open (screen picture). The round buttons were not clicked in QEMU yet.
- Not done yet: gel buttons inside programs drawn with Neo Kit (Quill's strip, Calculator), which keep their own colours.
- About 100 h (Candy 85, Quill keys 5, step 1433 and docs 10; 0.63 person-months), counted toward 1.0. Running total about 270.2 person-months, 5.05 % of 5 350.

## Round 62 of 26 December 2026: windows keep their place, Win+Space knows verbs (1418, 1416 more)

| Part | End user | Power user |
| --- | --- | --- |
| Windows keep their place (1418) | a window put somewhere by hand opens there again next time (closed and opened, or the program started again) | by the window's name, 16 places, this session; `WINDOW PLACES ON|OFF|FORGET` (SR `PROZOR MESTA DA|NE|ZABORAVI`), `MENU SET PLACES`, Prefs › Menus; a place that no longer fits the desk is skipped |
| Win+Space knows verbs (1416) | *write a letter*, *play music* typed into Win+Space show the program for it first, then the files and commands | the same table as `DO`; `fluid::suggest` |

- Where: `user/display/src/main.rs`, `user/neodos/src/menus.rs`, `fluid.rs`, `usable.rs`; REAL-PC-TEST 4ej.
- Tested in QEMU: the Tester window dragged to the top left, closed with Esc and opened again where it was left (screen picture).
- Not done yet: places kept across a restart (they live in the desk for this session), window sizes.
- About 100 h (places 70, Win+Space 20, docs 10; 0.63 person-months), counted toward 1.0. Running total about 269.6 person-months, 5.04 % of 5 350.

## Round 61 of 26 December 2026: try before you click, gestures and the 100 ms rule (1419, 1413 and 1415 first parts)

Block 2 of the plan from 5 % to 10 % (menus, gestures and the fluid desk).

| Part | End user | Power user |
| --- | --- | --- |
| Try before you click (1419) | pointing at a look in the View menu or the look chooser shows it on the desk at once; pointing away puts the old one back; a click keeps it | drawn, not saved; `MENU SET PREVIEW ON|OFF` (ENVARC:lookpreview), Prefs › Look; greetings and firsts of a look wait for the click |
| Long press (1413) | holding the left button still on the empty desk for 0.6 s opens its right-click menu, as on a touch screen | `GESTURES HOLD ON|OFF` = `MENU SET HOLD` (ENVARC:longpress), Prefs › Menus; not on windows or tiles |
| `GESTURES` / `GESTOVI` (1413) | one table: tap, double tap, long press, swipe, scroll, pinch, turn on the mouse, the keys and touch, with what works now | touch waits for a touch screen driver; 3D controllers are 1.2 |
| `SPEED ANSWER` / `BRZINA ODZIV` (1415) | how fast the desk answered clicks: average, slowest, how many over 100 ms, as a notification | measured from a press or let go until the desk's picture is on the screen, in 10 ms ticks; `CLEAR` counts again; desk tag 49 op 10 |
| Fix | `MENU HIDE|SHOW` now knows Help › Testing (23 groups) | |

- Where: `user/display/src/main.rs` (preview, long press, answer times), `user/neodos/src/gestures.rs` (new), `menus.rs`, `main.rs`; REAL-PC-TEST 4ei.
- Not done yet: Esc to leave a preview (the desk does not get plain keys), fonts, colours and wallpapers in the preview, `GESTURES LEARN`, touch, the answer time of each Neo window (only the desk's).
- About 150 h (preview 60, long press and the table 50, answer times 30, docs 10; 0.94 person-months), counted toward 1.0. Running total about 269.0 person-months, 5.03 % of 5 350.

## Round 60 of 25 December 2026: test tasks as a list in a window (691, window part)

The owner: *"the tester as a to-do list like Quill's, with comments, in a debug menu: test tasks, the tester's desk and report a bug"*.

| Part | End user | Power user |
| --- | --- | --- |
| `TESTER WINDOW` / `TESTER PROZOR` | every test task as a row with a box (green passed, red failed, grey skipped), P F S or a click, C a comment, the task in full below the list, O open only, E export, R report a bug, F1 help | the same DH0:tester/marks and tester/notes as `TESTER PASS|NOTE|GO`; numbers as in the Word file; `testwin.rs` |
| Help › Testing | Test tasks (list), Tester's desk, Tester's bug report, Export the results to USB; Task by task (Neo DOS) as an expert item | menu group 22; the tester items moved there from Tools (moved, none gone) |
| F1 | the window's own help | `Tester` added to the desk's windows with their own help |

- Where: `user/neodos/src/testwin.rs` (new), `tester.rs` (REPORT as a function, helpers shared), `main.rs`; `user/display/src/main.rs`; docs/manual/TESTER SR+EN; REAL-PC-TEST 4eh.
- Tested in QEMU with keys from the monitor: the window with 952 tasks, P and F marked tasks 1 and 2, C kept a comment on task 3 and Neo DOS behind showed the same (screen picture).
- About 90 h (window 70, menu 10, docs 10; 0.56 person-months), counted toward 1.0. Running total about 268.1 person-months, 5.01 % of 5 350.

## Round 59 of 25 December 2026: the status strip, Today's rules and files (1424, 1426 first parts, 1425 more); 5 % crossed

From the task-oriented designs, with the GUI rule: nothing hidden, every rule visible and switchable, no AI.

| Part | End user | Power user |
| --- | --- | --- |
| `LIGHTS` / `SVETLA` (1424) | a thin line under the menu bar: amber when something waits for you (disk nearly full, memory low, documents left by a crash), cyan while today's tasks are open, green when all are done; a click says why | Neo DOS checks after commands at most every 30 s and tells the desk only a change (desk tag 55 `STATUS_LIGHT`); with Calm effects only amber shows; `LIGHTS OFF` keeps it off (ENVARC:lights) |
| `TODAY RULES` / `DANAS PRAVILA` (1426) | a date in a task (*20.12.*, *tomorrow*, *2026-12-28*) moves it up and says *late*; a recent file sharing a word stands beside the task as *maybe with*; done tasks at the bottom | rules 1 and 2 switch in ENVARC:todayrules; rule 3 hides nothing, so it stays on |
| `TODAY` (1425) | *Changed today* lists the files changed today | the same search as `FIND ALL new:1` |
| Menus | Programs › Writing and numbers › Today, Rates, Status strip | `MAct::Dos` items |

- Where: `user/neodos/src/lights.rs` (new), `today.rs`, `session.rs`, `calendar.rs`, `main.rs`; `user/display/src/main.rs`; `user/neo-rt/src/lib.rs`; the boot test; REAL-PC-TEST 4eg.
- Tested in QEMU: LIGHTS amber on the small test disk, the line's pixels amber under the menu bar (screen picture), a late task sorted first, *maybe with* for a file sharing a word, TODAY RULES 2 OFF, Changed today.
- Still to do: the Today window with two columns and background jobs' progress, the strip speaking for screen readers, an update waiting as a reason, deadlines from the Calendar's own entries.
- About 260 h (1424 110, 1426 80, 1425 changed today 30, menus 20, help and docs 20; 1.63 person-months), counted toward 1.0. Running total about 267.5 person-months, **5.0 %** of 5 350.

## Round 58 of 25 December 2026: sums, units and Today (1423, 1425 first part)

Answers without a program, all offline; currency rates only as you type them (the AI plan: assistance without a model).

| Part | End user | Power user |
| --- | --- | --- |
| `CALC` / `RACUNAJ` | *15 % of 2400*, *10/4*, *2^10*, decimals with a dot or a comma; the answer goes to the clipboard | fixed point with six decimals (`sums.rs`, no floating point in Neo DOS); whole answers stay as before, so old scripts read the same |
| `CONVERT 5 inches TO cm` / `PRETVORI` | length, mass, temperature, volume, speed, data, area and time, in English and Serbian names | units by kind and a base unit; temperature through Celsius; a file as the first word still goes to step 290's CONVERT |
| `RATE EUR 117,2` / `KURS` | 10 EUR in RSD at your own rate; *Neo never fetches one* | `ENVARC:rate_<code>`, dinars for one unit; RSD is 1 |
| `DO` and Win+Space | a sum or a conversion is answered at once | `sums::quick` before the verbs of DO and before FIND ALL; a lone number stays a search |
| `TODAY` / `DANAS` | the date and holiday, today's tasks with pinned ones on top, the recent work; a task carries its files and `TODAY OPEN <n>` opens them | `DH0:system/today.list`, one line a task: `-`, `*` or `x`, the text, then `|` and the files |

- Where: `user/neodos/src/sums.rs` (new), `today.rs` (new), `main.rs`, `fluid.rs`, `usable.rs`, `calendar.rs`, `everyday.rs`; the boot test; REAL-PC-TEST 4ef.
- Tested in QEMU: every row of 4ef from 1 to 4 and 6 to 8 by typing on the serial line (the clipboard paste in Quill and Win+Space by the keyboard not yet).
- Still to do in 1425: the Today window with the files changed today on the right, background jobs' progress, the desk page; in 1423: the Do… box's line showing the answer while you type.
- About 200 h (1423 110, 1425 first part 70, help and docs 20; 1.25 person-months), counted toward 1.0. Running total about 265.9 person-months, 4.97 % of 5 350.

## Round 57 of 25 December 2026: all windows at a glance (1421, first part)

To stand beside Mission Control and Task View; the GUI rule: nothing is hidden, the view only shows what is open.

| Part | End user | Power user |
| --- | --- | --- |
| Win+Tab | every window small in a grid with its name; Win+Tab again and Win+arrows choose, Win+Enter or a click brings one forward, the Win key alone closes | `draw_overview` samples each program's own picture (nearest pixel); `OVERVIEW` holds the lit place in the Bar's order |
| Alt+Tab | stays the quick switch to the next window | neo-keys sends 0x15 (`QUICK_TAB`); Fortress passes it and Win+Enter to the desk |
| `WINDOWS ALL` / `PROZORI SVI` | the same from Neo DOS and the Window menu; `WINDOWS ALL OFF` closes | desk tag 54 `SNAP`, a0 20 and 21 |

- Where: `user/display/src/main.rs`, `user/neo-keys/src/lib.rs`, `fortress/src/input.rs`, `user/neo-rt/src/lib.rs`, `user/neodos/src/menus.rs`, `main.rs`, `access.rs`; docs/COMING-FROM SR+EN; the boot test; REAL-PC-TEST 4ee.
- Tested in QEMU with sendkey: Win+Tab opened the view (three windows), Win+Tab moved the frame, Win+Right moved it again, Win+Enter brought that window forward and closed the view (screenshots).
- Still to do: the desk pages along the top with dragging a window onto one, the three-finger swipe up (1413), a gentle zoom in and out (E21 on Full).
- About 120 h (0.75 person-months), counted toward 1.0. Running total about 264.65 person-months, 4.95 % of 5 350.

## Round 56 of 25 December 2026: Quill with the mouse (buttons, Open, Save as)

The owner: *"When will Quill have a GUI and be usable?"*, then *"Put it after Snap"*. Easy on top, power underneath: every button types its key.

| Part | End user | Power user |
| --- | --- | --- |
| Button strip | Open, Save (lit while there is something to save), As…, B, Link, Symbol, Find, Export, Undo, Redo, ? | `BUTTONS` in `quillwin.rs`; a click feeds the keys through `ctxrun::Ctx::feed`, the same path as the right-click menu |
| Open (F3) | the documents of the file's folder in a box; a click or Enter opens one in the same window, the open one saved first | `bridges::each_file`, .md, .txt, .html, up to 16 |
| Save as (F4) | a name to type (offered with *-copy*); Enter saves there and goes on in the new file | no dot gets `.md`; `/` and `:` are not taken; the session list follows the new file |

- Where: `user/neodos/src/quillwin.rs`, `ctxrun.rs`, `quillhelp.rs`; docs/manual/QUILL SR+EN; REAL-PC-TEST 4ed.
- Tested in QEMU with the mouse: the strip, Save lit after typing, Open listed `druga.md` and `spisak.txt`, a click opened `druga.md` and saved `prva.md` first, F4 and the As… box saved `nova.md` and went on in it (screenshots).
- Still to do: folders in the Open box (going up and into them), a file name in the window title, fonts and sizes, printing (708-711).
- About 90 h (0.56 person-months), counted toward 1.0 (Quill, 194-195). Running total about 263.9 person-months, 4.93 % of 5 350.

## Round 55 of 25 December 2026: Snap, halves, quarters and layouts (1420, first part)

To stand beside Windows 11 and macOS (the owner: *"Put in all the steps"*); the GUI rule: the keys move windows, nothing is hidden.

| Part | End user | Power user |
| --- | --- | --- |
| Win+arrows | Left and Right put the window on a half, Up fills the desk, Down puts it back; on a half, Up and Down give its quarter | neo-keys sends 0x11-0x14 while Win is held; Fortress passes them to the desk (DESK_KEY); the display finds the place from where the window sits now |
| Layouts | Window menu: two side by side, three columns, one large and two small, four quarters | `WINDOW LAYOUT TWO|THREE|BIG|FOUR` (SR `PROZOR RASPORED`), desk tag 54 `SNAP` |
| `WINDOW SNAP` / `PROZOR UZ` | LEFT, RIGHT, FULL, BACK and the four quarters | the same tag, a0 1-8; a program with a fixed picture only moves, one that follows its window fills the place |

- Where: `user/neo-keys/src/lib.rs`, `fortress/src/input.rs`, `user/neo-rt/src/lib.rs`, `user/display/src/main.rs` and `effects.rs`, `user/neodos/src/menus.rs`, `main.rs`; the boot test; REAL-PC-TEST 4ec.
- Tested in QEMU: Win+Left, Up, Right, Down, Up, Up, Down on the Neo DOS window with screen dumps (left half, top left quarter, right half, whole desk, back); `WINDOW SNAP LEFT/BACK`; the layouts with Neo DOS. Not yet seen: a layout with three or four program windows at once (in QEMU every second program window here is part of Neo DOS or closes by itself).
- Still to do: the layout picker on the title bar's middle button, Win+Down to minimize from a free window, Neo BASIC calls, dragging to an edge with a preview for quarters.
- About 110 h (0.7 person-months), counted toward 1.0. Running total about 263.3 person-months, 4.92 % of 5 350.

## Round 54 of 25 December 2026: menus that learn, without hiding (1414, first part)

Block 2 of the plan; the GUI rule: adapt the order and the size, never what is there.

| Part | End user | Power user |
| --- | --- | --- |
| The mark | the items you use most sit on top under *Favourites · sorted for you*, and the whole menu stays below under *Everything, in the usual order* | builds on step 1377's favourites (the group items chosen most since the start) |
| *Usual order* | one click and the menus are as they always were | `MAct::Usual`: favourites to 0 at once, saved through Neo DOS as `menus learn off` (ENVARC:menufavs) |
| `MENUS` / `MENIJI` | `MENUS LEARN ON|OFF`, `MENUS RESET` | RESET is desk key 8 of MENU_PREFS: the counts go to 0 |

- Where: `user/display/src/main.rs`, `user/neodos/src/menus.rs`, `main.rs`; the boot test; REAL-PC-TEST 4eb.
- Tested in QEMU: picked *This computer* with the mouse, the menu showed the mark, the favourite and the usual order below (screenshot); *Usual order* turned the learning off.
- Still to do: the counts kept across restarts (DH0:system/menus.list), a greyed item's reason on hover, the same in the right-click menu (1412).
- About 80 h (0.5 person-months), counted toward 1.0. Running total about 262.6 person-months, 4.91 % of 5 350.

## Round 53 of 25 December 2026: back where you were (1418, first part)

Block 2 of the plan; Neo Zen 8: your work, your time and your focus.

| Part | End user | Power user |
| --- | --- | --- |
| Kept text | a power cut no longer loses what you typed in Quill | every 5 seconds after typing, `<file>.neo-keep` beside the file, never over it; saving removes it |
| The session list | at the next start Neo says what was left open | `DH0:system/session.list`, `QUILL <file> <byte>` a line, up to 8; a normal close takes the line off |
| `SESSION` / `SESIJA` | `SESSION BACK` opens it again where the cursor was, with the kept text | `SESSION FORGET` clears the list |

- Where: `user/neodos/src/session.rs` (new), `quillwin.rs`, `main.rs`; the boot test (the list and SESSION); REAL-PC-TEST 4ea; docs/RECOVERY already promised it.
- Tested in QEMU: typing in Quill's window, QEMU stopped hard, the next start's line, SESSION BACK with the kept text, Esc saved it and the copy went.
- Still to do: NeoFilm, Gramophone and Sheet on the list, window places and sizes, Settings › Start › *Bring back what was open*.
- About 150 h (0.94 person-months), counted toward 1.0. Running total about 262.1 person-months, 4.90 % of 5 350.

## Round 52 of 25 December 2026: Do… and undo instead of questions (1416, 1417 first parts)

Block 2 of the plan: a more fluid desk.

| Part | End user | Power user |
| --- | --- | --- |
| `DO <words>` / `URADI <reči>` (1416) | say what you want, *write a letter*, *play music*, *cut a video*, and the right program opens | 22 verbs in a table (Serbian without accents and English); the first word counts twice, a whole phrase six times; a file named goes along, FIND ALL gets the words after the verb; the command is queued and runs as if typed |
| `QUESTIONS` / `PITANJA` (1417) | which questions Neo still asks and why | 4 kept (partition table, whole disk), 2 replaced by undo |
| PROGDATA REMOVE (1417) | no *Yes? (Y/N)*: the files go to the Bin at once, UNDO brings them back | uses the Bin and the system undo list of step 920 |

- Where: `user/neodos/src/fluid.rs` (new), `progdata.rs`, `main.rs`; the boot test; REAL-PC-TEST 4dz.
- Tested in QEMU: DO with Serbian and English words, QUESTIONS, PROGDATA REMOVE and UNDO.
- Still to do: Win+Space as the Do… box on the desk, verbs that programs declare in neo-lux.library, the desk's own questions.
- About 170 h (1.06 person-months), counted toward 1.0. Running total about 261.2 person-months, 4.88 % of 5 350.

## Round 51 of 25 December 2026: Realtek LAN (1275)

The test machine block, row 5: 2.5 GbE native. Intel I225/I226 (igc) was already driven; now the Realtek chips that sit on most other boards.

| Part | End user | Power user |
| --- | --- | --- |
| RTL8111/8168, RTL8125, Killer E3000 | the LAN port of most boards works without the Linux box | registers in BAR 2 (BAR 1 on older boards), reset, address from the board, C+ descriptor rings (32 receive, 8 send) polled; RTL8125: its own interrupt mask and send bell, the 2.5 Gb/s bit; the receive gate in MISC cleared |
| `NET` | speed 10/100/1000/2500 Mb/s and "not yet tried on a real chip" | the PHY status register |
| `DRIVERS MAP` | Realtek and Marvell AQC113 now say Fortress driver | the RTL810x 100 Mb/s chips stay for later |
| LAN wait | DHCP waits up to 12 s for a link | a busy QEMU brought igb's link up after 6 s |

- Where: `fortress/src/net/rtl.rs` (new), `fortress/src/net.rs`, `user/neodos/src/install.rs`; REAL-PC-TEST 4dy.
- Not tested: no real Realtek chip here, and QEMU has no model of these chips. The RTL8125 PHY firmware patch is not loaded yet (most chips link without it).
- About 90 h (0.56 person-months), counted toward 1.0. Running total about 260.1 person-months, 4.86 % of 5 350.

## Round 50 of 25 December 2026: fast USB disks over UAS (1407, first part)

The test machine block: USB 3 to the end, first part. Every PC gains, not only the WRX80.

| Part | End user | Power user |
| --- | --- | --- |
| UAS (USB Attached SCSI) | SSDs in USB cases and newer sticks are driven the fast way | the four pipes by their pipe usage descriptors; on USB 3 the status and data pipes run on stream 1 (a stream context array per pipe, MaxPStreams 1, LSA), the doorbell names the stream; on USB 2 the device's READ READY and WRITE READY come first; SENSE and RESPONSE IUs read |
| Falls back | a disk whose UAS does not work still works | SET_INTERFACE back to 0 and Configure Endpoint again with the UAS pipes dropped; `neo.uas=off` turns UAS off for every disk |
| `USB SPEED` / `USB BRZINA` | how fast each USB disk reads, and how it is driven | HW 51: up to 16 MiB from the start, 64 KiB a command; `USB` counts disks over UAS and fallbacks |
| Recovery | a UAS disk that stalls is reset, not left hanging | every pipe stopped and reset, its ring moved on (stream 1 on USB 3), halts cleared on the device |

- Where: `fortress/src/usbstore.rs` (`configure`, `start_uas`, `uas_command`, `wait_tds`, `uas_recover`, `speed_text`), `usb.rs` (UAS descriptors, `UasEps`), `xhci.rs` (MaxPSASize), `syscall.rs` (HW 51), `start_x86_64.rs` (`neo.uas=off`), `user/neodos/src/disks.rs`; the boot test (a QEMU usb-uas disk: read, write, checked by Linux, `USB SPEED`); REAL-PC-TEST 4dx.
- Tested in QEMU (usb-uas on qemu-xhci, SuperSpeed with streams): read, write, `USB SPEED` 390 MB/s against 524 MB/s for Bulk-Only (QEMU's UAS model is slower; on real disks UAS is the faster one). Not tested: the USB 2 way (QEMU puts usb-uas on USB 3), real UAS bridges (ASMedia, JMicron, Realtek), the WRX80.
- About 150 h (0.94 person-months), counted toward 1.0. Running total about 259.5 person-months, 4.85 % of 5 350.

## Round 49 of 25 December 2026: the desk at 125 and 150 % (1396, first part)

The test machine block goes on: the WRX80's 1920 x 1080 screen with everything a quarter or a half larger.

| Part | End user | Power user |
| --- | --- | --- |
| `SCALE` / `VELICINA` | one word for the size of the whole desk: 100, 125, 150, 175 or 200 % | the same setting as `ACCESS SCALE`, kept as scale= in ENVARC:access and put back at start |
| Even text at 125, 150, 175 % | no letter has thicker strokes than its neighbour | the compositor mixes the desk pixels each screen pixel covers, by how much (in 256ths), instead of taking the nearest one; 200 and 300 % stay nearest; the arrow is always nearest |
| Settings | Settings › Screen and power › *Size* (a drop-down list), Settings › Screen › *Size (100, 125, 150 %)* | the general GUI rule: a list for more than three choices, the same option in Neo DOS |

- Where: `user/display/src/main.rs` (`cover`, `mix256`, `present_scaled`, the menu and the Size list), `user/neodos/src/access.rs` (`scale`), `main.rs` (the command, help SR+EN); REAL-PC-TEST 4dw; ROADMAP row 7.
- Tested in QEMU from the PC image at 1920 x 1080 (screenshots at 125 and 150 %: even strokes, slightly soft edges). Not yet: fonts drawn at each size (sharp, not mixed), windows that remember a size per scale; the WRX80.
- About 70 h (0.44 person-months), counted toward 1.0. Running total about 258.6 person-months, 4.83 % of 5 350.

## Round 48 of 25 December 2026: the test machine, first part (mouse, 1395, 502, 503)

The first block of the plan from 5 % to 10 % (the owner: *"Go"*): Neo made to run fully on the owner's Threadripper.

| Part | End user | Power user |
| --- | --- | --- |
| The mouse that freezes (fix) | the mouse and keyboard can no longer stop when an interrupt gets lost | the USB thread waits for an interrupt **or** 20 ms (`sched::park_for`, `irq::wait_for`); at start only the first of the WRX80's controllers is checked for interrupts, so another one's lost messages froze its mouse; `USB` shows *Events found without an interrupt* when that happened |
| Every NVMe drive (1395, first part) | `DISKS` lists every M.2 drive and which one Neo uses | all controllers are set up and kept, the reasons for any refused one shown |
| Faster NVMe (1395) | copying and starting read faster | four commands in flight per transfer on each queue (the disk works on the next while the last one's data is copied); `DISKS SPEED` compares: QEMU 466 MB/s one at a time, 1172 MB/s four at once |
| AVX for programs (502, 503) | programs can use the processor's wide registers (AVX2 on the Threadripper) | XSAVE and XRSTOR per thread instead of FXSAVE, XCR0 with x87, SSE, AVX and AVX-512 when whole; `PROFILE` and the boot log name them; `BENCH 25D` checks ymm5 over a task switch; each thread's 4 KiB area is made straight on the heap (Rust 1.101 built it on the boot stack first and overflowed it) |
| The board's LAN (625, Marvell AQC113) | the 10 GbE port of the WRX80 should get an address by DHCP and answer `NET PING` | own driver `fortress/src/net/aq2.rs`: firmware restart through the MIF boot register, the shared in/out windows (MTU, link mode, rates 10 Mb/s to 10 Gb/s, link state, filter layout, firmware version), one receive ring of 32 and one send ring of 8 (polled), unicast and broadcast filters, the action table sending every frame to queue 0; written from the register facts, no driver code copied (the Linux one is GPL-2.0-only) |

- Where: `fortress/src/usb.rs`, `irq.rs`, `sched.rs`, `nvme.rs`, `net.rs`, `net/aq2.rs` (new), `arch/x86_64/mod.rs`, `paging.rs`, `smp.rs`, `syscall.rs` (HW 50), `user/neodos/src/disks.rs` (new), `room.rs`; the boot test (`DISKS SPEED`, the AVX line, a timed wait in the scheduler test); REAL-PC-TEST 4du and 4dv.
- Tested in QEMU: two NVMe drives listed, `DISKS SPEED`, AVX kept with `-cpu max` and "no AVX" with `-cpu qemu64`. Not tested: the WRX80 (its controllers, its drives, its interrupts). The AVX check is weak: with only FXSAVE the upper half would also survive if no other program used AVX. PCID (499) is left for later: it changes how stale page entries are dropped, too risky to do blind. The AQC113 driver has **never run**: QEMU has no such card, so only the e1000 and igb boots show that the network code still works.
- About 225 h (mouse 25, NVMe 70, DISKS 20, XSAVE 40, AQC113 70; 1.41 person-months), counted toward 1.0. Running total about 258.2 person-months, 4.83 % of 5 350.

## Round 47 of 25 December 2026: the right-click menu in every program (1412, one block)

The owner's rule from today: code bigger blocks tied by a theme at once. This round is one block: one menu widget and every program that has a window.

| Part | End user | Power user |
| --- | --- | --- |
| One menu for all (`neo_gfx::ctxmenu`) | a rounded menu with a soft shadow, the key beside each entry, greyed entries that do not fit | `Entry`, `place`, `draw`, `hit`, `step`; Neo DOS windows share `ctxrun::Ctx`, which feeds the entry's keys back as if typed |
| Quill | Fix this word (only on red dots), Cut and Copy (only with a selection), Paste, Select all, Bold, Link, Symbol, Footnote, Contents, Find, Undo, Help | a right click inside a selection keeps it |
| Gramophone, NeoFilm | the menu for the track, clip or timeline place clicked | a right click first chooses the place, as a left click |
| Neo DOS | Copy line, Paste, Last again, Short help, What now? | the terminal says both languages, as the desk's menus |
| Clock and Meter tiles | their own menus (clock face, timer, stopwatch, calendar; Caretaker, gauges, energy) | each entry is a Neo DOS command |
| Menu key, Shift+F10 | open the program's menu where the pointer is | the desk sends the program a right click |

- Where: `user/neo-gfx/src/ctxmenu.rs` (new), `user/neodos/src/ctxrun.rs` (new), `quillwin.rs`, `gramwin.rs`, `neofilm.rs`, `user/terminal/src/main.rs`, `user/display/src/main.rs`; manuals QUILL, GRAMOPHONE, NEOFILM; docs/CLICKS; ROADMAP 1412 and 1413 (gestures); REAL-PC-TEST 4dt.
- Tested in QEMU (screenshots): the Quill menu and *Fix this word*, the Gramophone menu, the Neo DOS menu and *Short help*, the Clock tile menu. Not tested: the Menu key on a real keyboard, NeoFilm's menu by mouse, the WRX80.
- About 180 h (the widget 40, Quill 25, Gramophone 15, NeoFilm 20, Neo DOS 25, tiles 20, Menu key 10, docs 25; 1.13 person-months), counted toward 1.0. Running total about 256.8 person-months, 4.80 % of 5 350.

## Round 46 of 25 December 2026, part two: fixes from the S-178 test, Quill page tools (689, 760)

| Part | End user | Power user |
| --- | --- | --- |
| USB sound on the WRX80 board (689) | the board's own USB sound chip (ASRock 26ce:0a05) plays, also when it has a button interface | a USB Audio 2.0 device that also has a HID interface (not a boot keyboard or mouse) is now taken as sound first; before, the HID part hid the sound part |
| X closes Neo DOS | X on Neo DOS closes the window and takes it off the Bar; Neo menu › Neo DOS opens it again with its contents | the shell keeps running (it cannot restart); the window is only parked |
| The Welcome window's box | *Do not show at the start* in the Welcome window; the First steps tour keeps its own box | `TOUR WELCOME OFF|ON`, ENVARC:welcome |
| Quill page tools (760, first part) | Ctrl+P ten signs („ ” – — … € № ° × ©), Ctrl+T table of contents from the headings, Ctrl+N footnote | the contents and footnotes are plain Markdown (`[^1]`); eight new letters in the system font |

- Where: `fortress/src/usb.rs`, `user/display/src/main.rs`, `user/neodos/src/quillwin.rs`, `user/neo-gfx/src/font.rs`; manual QUILL; REAL-PC-TEST 4ds.
- Tested in QEMU: X and Neo menu › Neo DOS, three rounds of fast menu clicks with no freeze (the freeze on the WRX80 did not come back here), Quill's contents, picker and footnote (screenshots). Not tested: the USB sound chip (QEMU has none), the WRX80.
- About 90 h (USB sound 20, X 10, Quill page tools 45, letters 10, docs 5; 0.56 person-months), counted toward 1.0. Running total about 255.7 person-months, 4.78 %.

## Round 46 of 25 December 2026, part one: from the MorphOS list (772, 773, 759)

| Part | End user | Power user |
| --- | --- | --- |
| TAR and ADF as folders (772) | `DIR <file.tar>/` and `DIR <disk.adf>/` open like drawers; `TYPE` prints a file inside | ustar and old tar; Amiga OFS and FFS read in place, nothing unpacked (up to 2 MB) |
| Copy link (773) | `LINK COPY PREFS <word>`, `LINK COPY FOLDER <path>` put the `neo:` link in the clipboard | the same link `LINK` prints |
| Spelling in Quill (759) | red dots under known mistakes; F7 fixes the word at the cursor | the list of `SPELL LIST`; F7 reaches windows as ESC O V |

- Where: `user/neodos/src/archives.rs` (new), `zip.rs`, `morphos.rs`, `quillwin.rs`, `spell.rs`, `user/neo-keys` (F7); manual QUILL; REAL-PC-TEST 4dr.
- Tested in QEMU: a tar and a made-up FFS floppy on a USB stick (DIR, TYPE), Quill's red dots and F7 (screenshots). Not tested: a real Workbench ADF, OFS floppies, the WRX80.
- About 140 h (TAR 35, ADF 55, Copy link 10, spelling in Quill 30, docs and tests 10; 0.88 person-months), counted toward 1.0. Running total about 255.1 person-months, 4.77 %.

## Round 45 of 25 December 2026: ideas from GEOS, coded early (1066, 1067, 1068, 1070)

| Part | End user | Power user |
| --- | --- | --- |
| Scrap albums (1066, G1) | `CLIPS ALBUM`: named albums of clips, leafed page by page, kept after a restart | one plain file `DH0:system/albums.list`, a page per line |
| Desk accessories (1067, G2) | `ACCESSORY` and Neo menu › Tools › Desk accessories: Calculator, Notes, Clock, Calendar, Clips, Albums, Prefs | one list, the same from every program |
| Mail merge (1068, G3, text part) | `MERGE <letter> WITH <table.csv>`: one letter per row; `MERGE LABELS` address labels | `{Column}` placeholders, Post of Serbia address order, `PRETEND` |
| User levels (1070, G5) | `LEVEL USER BEGINNER/INTERMEDIATE/ADVANCED` and Neo menu › Computer › My level | three settings at once: `userlevel`, `expert`, `filmlevel` |

- Where: `user/neodos/src/geos.rs` (new), `main.rs`, `bridges.rs` (the CSV reader shared), `user/display/src/main.rs` (menu items); REAL-PC-TEST 4dq.
- Tested in QEMU in Neo DOS: albums (add, leaf, pick), accessories, mail merge to letters and labels, the levels. Not tested: on the WRX80; pictures in albums (not yet), the accessories as small windows over a program (they open in Neo DOS for now), mail merge in Quill and Letter windows (only the command so far).
- These are 1.1 steps coded early (the owner put them in the next free round): about 150 h, **not counted** toward 1.0. Running total stays about 254.2 person-months, 4.75 %. Still open from round 45: 1069 font editor, 1078 promotion materials (with the promo work at 5 %), 1074 to 1077 (1.3, they need Quill page mode, Collection forms, the game pad step 1391 and DOSBox in Arcade).

## Round 44 of 25 December 2026: eye candy without the 3D driver, Gramophone's analogue gadgets (429a to 433a, 996)

| Part | End user | Power user |
| --- | --- | --- |
| Shadows with alpha (E13, 430a) | Calm and Full: a soft shadow that darkens what is under it | `effects::soft_shadow`: a thin L of read and darkened pixels, 5 px Calm, 8 px Full |
| Dim inactive (E9, 429a) | Full: the windows behind are a little darker | `shade_area` over every window but the front one |
| Night light (E30, 432) | `NIGHT 1..3` warmer colours | changed only in the copy to the screen (the back buffer stays true); ENVARC:nightlight |
| Zoom (E29, 432) | `ZOOM 2` or `3`, a lens beside the pointer | drawn in the copy to the screen from the back buffer; follows the pointer; ENVARC:zoom |
| Galaksija CRT (E33, 433a) | `CRT ON` on the Neo DOS window | scan lines and green glow on that window only; ENVARC:crt |
| Analogue gadgets (996) | Gramophone: flip cards for the time, a VU meter with a needle | the level is the loudest sample of each quarter second |
| The queue | Puma UI, eye candy, System 7 licence (MIT), round 45 GEOS (1066 to 1070, 1074 to 1078), round 46 MorphOS, AROS API and Scalos in the roadmap | ROADMAP order section, EYE-CANDY 9b, SYSTEM7-REFERENCE, AMIGA |

- Where: `user/display/src/effects.rs`, `user/display/src/main.rs` (compositor copy, window shadow, repaint), `user/neodos/src/eyefx.rs` (new), `gramwin.rs`, `user/neo-rt` (tag 53 EYE_FX); docs ROADMAP, EYE-CANDY, SYSTEM7-REFERENCE, AMIGA, REAL-PC-TEST 4dp.
- Tested in QEMU on the desk: night light 3, the zoom lens following the pointer, CRT lines on the Neo DOS window, Full's shadow and the dimmed window behind, the flip cards and the VU dial in Gramophone. Not tested: on the Arc B580 at 1920x1080 (speed of the per-pixel copy with the night light), the VU needle with real sound.
- Not done yet from round 44's list: the rest of Puma (992 settings in place, 994 Favourites tiles, 995 One job layout class, 997 drawn pictograms) and E1, E5, E8, E16, E17, E21, E22, E25, E26, the budget bar; they come in a later round.
- About 225 h (shadows and dim 45, night light 25, zoom 40, CRT 15, Neo DOS commands 25, flip cards and VU 30, plans and docs 30, tests 15; 1.41 person-months). Running total about 254.2 person-months, 4.75 % of 5 350.

## Round 43 of 25 December 2026: Gramophone in its own window, Disc mode (310, 311)

| Part | End user | Power user |
| --- | --- | --- |
| The window (310) | Programs › Gramophone › *Gramophone · Disc (window)*, or `GRAMOPHONE`: a spinning disc, the tracks, big buttons | `GRAMOPHONE [<folder>]`, any folder of WAV files (`DH0:Music/` by default); up to 40 tracks by name |
| Playing (311) | Enter, Space, N, P, S, left and right 5 s; the mouse on tracks and buttons | neo-wave.library mixes any WAV to 24 kHz; a quarter second at a time, at most 0.6 s ahead of the clock, so a pause is instant |
| The place | Esc keeps it; Enter goes on next time | `ENVARC:gramplace` = `folder\|track\|ms` |
| Skins | `GRAMOPHONE SKIN CD32` and the others colour the window | `ENVARC:gramskin` |
| Help in the same round | F1 help, F2 manual in the window, `LEARN GRAMOPHONE`, `HELP GRAMOPHONE` | docs/manual/GRAMOPHONE(.sr).md; the chapter is shared with `MANUAL GRAMOPHONE` |

- Where: `user/neodos/src/gramwin.rs` (new), `main.rs` (GRAMOPHONE, MANUAL and LEARN), `progdocs.rs` (its own help page), `user/display/src/main.rs` (menu item, F1 and F2 go to the window); docs ROADMAP 310 to 311, REAL-PC-TEST 4do, manual/GRAMOPHONE.
- Fixed while testing: the window's name was cut to eight letters (*Gramopho*), so F1 went to the desk instead of the window; it is now *Gramofon*. Esc on the help closed the whole window; now it closes only the help.
- Tested in QEMU on the desk with `SAMPLES MAKE` sounds: the list of 12 tracks with lengths, Enter playing track 3 with the disc turning and the bar moving, Space pausing, a click on *N next* going on, short tracks moving on to the next by themselves, F1 and F2 over the window, Esc on the help keeping the window, the place kept (*the place is track 3 (kept)*). Not tested: real sound (QEMU here has no sound card; the window said *no sound card: the time runs, no sound*), a stick folder, long files.
- About 190 h (the player and its clock 90, the drawing and skins 30, help, manual and lesson 30, menu and help page 10, docs 20, tests 10; 1.19 person-months). Running total about 252.8 person-months, 4.73 % of 5 350.

## Round 42 of 25 December 2026: the manual inside Quill and NeoFilm (734)

| Part | End user | Power user |
| --- | --- | --- |
| The chapter in the window | F2 in Quill or NeoFilm, or Help › *Manual for this program (F2)*; arrows, Space; Esc or F2 closes only the manual | `manview.rs`: one chapter = sections of SR/EN pairs, wrapped by letters to the window; the same pairs as `MANUAL QUILL` and `MANUAL FILM` |
| The menu item | Help › *Manual for this program (F2)* | the display sends ESC O Q to Quill and NeoFilm; other windows get the short help |
| The printed guide | docs/manual (Quill, NeoFilm) is in the HTML and PDF guide | `scripts/build-docs.sh` takes docs/manual/*.md; `make-program-manual.py` refreshed PROGRAMS.md |

- Where: `user/neodos/src/manview.rs` (new), `neofilm.rs` (CHAPTER, LESSON, F2), `quillhelp.rs` (CHAPTER), `quillwin.rs` (F2), `user/display/src/main.rs` (Help menu), `scripts/build-docs.sh`, docs/PROGRAMS; ROADMAP 733 to 734, REAL-PC-TEST 4dn.
- Tested in QEMU on the desk: F2 in NeoFilm (*1-19 / 50*), Esc closing only the manual, F2 and Space in Quill (*18-36 / 51*), Help › *Manual for this program (F2)* clicked over NeoFilm opening the chapter; `build-docs.sh html en` writing QUILL.html and NEOFILM.html. Not tested: the PDF (no wkhtmltopdf here), Cyrillic in the window (the chapter is in Latin there).
- About 130 h (the viewer 50, Quill and NeoFilm 30, the menu 15, guide build and PROGRAMS 10, docs 15, tests 10; 0.81 person-months). Running total about 251.6 person-months, 4.70 % of 5 350.

## Round 41 of 25 December 2026: NeoFilm's buttons and the processor (1093; 658 and 659 early)

| Part | End user | Power user |
| --- | --- | --- |
| Big buttons (1093) | S cut, Del take out, Space play, T title, G guide, Ctrl+E export under the viewer; in the clips Enter, Tab, T, G | a click on the press sends the button's key into the same key path |
| All cores but one (658, NeoFilm's part, 1.1) | the export never makes the desk stutter | `real_time=-<cores - 1>` in `<name>.render.sh` |
| Vectors (659, NeoFilm's part, 1.1) | `FILM ENGINE` says AVX2 and AVX-512 | read from the CPU profile (HW_PROFILE) |

- Where: `user/neodos/src/neofilm.rs`; docs ROADMAP 1093, 658, 659, REAL-PC-TEST 4dm, manual/NEOFILM.
- Tested in QEMU (4 processors, `-cpu max`): *Processor: 4 cores, the export gets 3 … AVX2 yes, AVX-512 no*, the render line with `real_time=-3`, the buttons drawn, a click on *Space play* starting the playhead. Not tested: on the Threadripper, melt itself.
- About 100 h: 1.0 about 65 h (buttons 40, help, docs and tests 25; 0.4 person-months), plus 658 and 659 NeoFilm parts about 35 h coded early for 1.1 and not counted. Running total about 250.8 person-months, 4.69 % of 5 350.

## Round 40 of 25 December 2026: NeoFilm titles and the mouse (1096)

| Part | End user | Power user |
| --- | --- | --- |
| Yugo VHS | `VIDEO TITLE VHS <text>`: yellow letters and PLAY ▶ like a home video of the 1980s | DejaVu Sans Mono 54, `&H0000E8FF`, bottom left, a second `{\an7}` line |
| Cyrillic | `VIDEO TITLE <kind> CIR <text>`, Tab in the window | `clip::to_cyrillic` (lj, nj, dž one letter); the file name from the Latin text with `cir-` |
| Title maker | T in NeoFilm: kind 1 to 6, the text, Enter puts it on T | `simpler::make_title` shared with VIDEO TITLE; a new title joins the bin at the end, so pieces keep their clips |
| The mouse | a click on a clip or on a track | bin rows by `LH`; a track's place by the ruler's scale (20 s or the cut's length) |

- Where: `user/neodos/src/simpler.rs` (make_title, the sixth kind), `neofilm.rs` (the maker, clicks, `clip_at`), `progdocs.rs`; docs ROADMAP 1096, REAL-PC-TEST 4dl, manual/NEOFILM.
- Tested in QEMU on the desk: VIDEO TITLE VHS CIR (TYPE shows Cyrillic and PLAY ▶), T then 1 and a typed text onto T, T then 6, Tab and a text (written as `vhs-cir-ljubav.ass`), a click on the V track moving the playhead to 7.7 s. Not tested: the titles in mpv or Shotcut (no Linux box here), the click on a clip with many clips.
- About 135 h (VHS and Cyrillic 25, title maker 50, the mouse 30, help, manual and docs 20, tests 10; 0.84 person-months). Running total about 250.4 person-months, 4.68 % of 5 350.

## Round 39 of 25 December 2026: NeoFilm guides you and knows the engine (1094, 1097)

| Part | End user | Power user |
| --- | --- | --- |
| Guided level (1094) | `FILM LEVEL GUIDED` or G in the window: *Cut the boring part*, *Add a title*, *Music under speech*; an orange strip says the next step and moves on by itself | each step is a check on the timeline (V pieces up after S, down after Del, a T piece, an A piece, the playhead moved, Space pressed); ENVARC:filmlevel guided |
| Music under speech | M lowers the music (-12 dB); track A reads A- | the line `duck on` in the `.neofilm`; an MLT `volume` filter, gain 0.25, on the *music* playlist |
| Video engine (1097) | `FILM ENGINE`: who decodes and encodes; the engine in the window's title strip | by the card on the PCI bus: Intel oneVPL/QSV, AMD VA-API, NVIDIA NVDEC/NVENC, else FFmpeg and SVT-AV1; `FILM ENGINE CPU\|AUTO\|GPU` in ENVARC:filmengine; Ctrl+E also writes `<name>.render.sh` (`melt … vcodec=av1_qsv\|av1_vaapi\|av1_nvenc\|libsvtav1 acodec=libopus`) |
| Help | F1, `HELP FILM`, `MANUAL FILM` and `LEARN FILM` (5 steps) say G, M and FILM ENGINE | docs/manual/NEOFILM (SR+EN): guide, music under speech and engine rows |

- Where: `user/neodos/src/neofilm.rs`, `main.rs` (`effects_card` shared), `progdocs.rs`; docs ROADMAP 1094 and 1097, REAL-PC-TEST 4dk, manual/NEOFILM.
- Fixed on the way: the playhead could not pass the end of the video, so a title could not be placed on an empty timeline; it now goes up to the ruler's 20 s.
- Tested in QEMU on the desk: `FILM ENGINE`, `CPU`, `AUTO` (QEMU's card gives the CPU engine), `FILM LEVEL GUIDED` opening the picker, guide 2 *Add a title* run to *The guide is done*, M showing A- and the note, Ctrl+E writing `.render.sh` (libsvtav1), `.mlt` with the volume filter and `duck on` in the project (read back with TYPE). Not tested: the Arc, AMD and NVIDIA lines (no such card in QEMU), guides 1 and 3 with real videos, the render script in melt, the volume filter in Shotcut.
- About 180 h (guides and checks 70, music under speech 20, engine and render line 50, help, manual, lesson and docs 25, tests 15; 1.1 person-months). Running total about 249.5 person-months, 4.66 % of 5 350.

## Round 38 of 25 December 2026: NeoFilm's own window (1092 and 1093, first part; the NeoFilm part of 728)

| Part | End user | Power user |
| --- | --- | --- |
| The window | Programs › NeoFilm or `FILM [<name>]`: clips, viewer, timeline in the dark Editing Room look | 640x400; the bin from DH0:Videos/ (MP4, MOV, MKV, WebM, AVI), DH0:Music/ (WAV) and DH0:Videos/titles/ (.ass); lengths read from the containers |
| Cutting | Enter puts a clip on its track; S cuts, Del takes out, Space plays, Ctrl+U and Ctrl+R | pieces on V and A follow one another, a title has its place on T; whole copies for undo (8) |
| Viewer | the clip and the time under the playhead, the title on the picture | the picture itself comes with the video engine (1097) |
| Keep and export | Ctrl+S, Esc; Ctrl+E for Shotcut | `.neofilm` text project; `.mlt` (MLT XML 7, video and music playlists, a mix, the subtitles filter) and the titles joined in `.ass` at their places |
| Look and level (1093) | `FILM LOOK SIMPLE ON\|OFF`, `FILM LEVEL QUICK\|FULL` | ENVARC:filmlook, ENVARC:filmlevel |
| Help | F1 in the window, `MANUAL FILM`, `LEARN FILM`, `HELP FILM` | docs/manual/NEOFILM (SR+EN); F1 goes to the window (display's SELF_HELP) |

- Where: `user/neodos/src/neofilm.rs` (new), `modes.rs` (`video_length`), `main.rs`, `progdocs.rs`, `user/display/src/main.rs` (menu, F1); docs ROADMAP 1092 and 1093, REAL-PC-TEST 4dj, manual/NEOFILM.
- Tested in QEMU on the desk: a bin of a video, a title and a WAV; Enter three times, Tab, a cut at 5 s, the project kept with 5 pieces, F1 then Esc closing only the help, the title shown on the viewer, Ctrl+E writing `prvi.mlt` and `prvi.ass` (read back with TYPE). Not tested: opening the .mlt in Shotcut or melt (no Linux box here), real videos (QEMU's disk had made-up files; their length falls back to 10 s), the mouse.
- About 280 h (window 120, project and export 60, bin and lengths 30, look and level 15, help, manual, lesson and docs 35, tests 20; 1.75 person-months). Running total about 248.4 person-months, 4.64 % of 5 350.

## Round 37 of 25 December 2026: Arena 22's sound comes first (797)

The owner: "Zvuk u Areni 22 neka dobije prioritet, ako nam je USB zvuk omogućen".

| Part | End user | Power user |
| --- | --- | --- |
| The game first | the game's sound is never cut by a click of the desk | `hda::play_stereo` (kernel call 49) marks the sound as the game's for 1.5 s after each mix; `play` and `play_clip` (tunes, chimes, clips) then answer *a game has the sound now* |
| USB sound | nothing to do | when a desk sound still plays, the game's mix goes to the USB card at once and replaces what waits in its queue (the queue has its own lock); before, the mix was refused as *busy* |
| Where it shows | `GAMESOUND` says *The game comes first* | `GAMESOUND TEST` waits 1.6 s so Neo DOS's next sound is not held back |

- Where: `fortress/src/hda.rs`, `user/neodos/src/gamesound.rs`; docs ROADMAP 797, REAL-PC-TEST 4di.
- Tested: built for x86_64 and aarch64; local boot test with the new GAMESOUND line. The sound itself is not testable here (QEMU has no USB sound card like the WRX80's); 4di is for the owner's PC.
- About 30 h (0.19 person-months). Running total about 246.6 person-months, 4.61 % of 5 350.

## Round 36 of 25 December 2026: the Room's window draws the fast way (1255, second part), ROOM DRAW (1256, first part)

| Part | End user | Power user |
| --- | --- | --- |
| Fast window | the Room answers the arrows at once | the still room and one sprite per kind drawn when the window opens; each frame copied from them, with SSE2 where the processor has it |
| Dirty rectangles | nothing to do | when the choice moves, only the box around the old and the new object goes to the window |
| ROOM DRAW | `ROOM DRAW` says how the Room draws | `ROOM DRAW SOFT\|FAST\|SIMD\|AUTO` (SR `SOBA CRTAJ`), kept in ENVARC:roomdraw; GLES and Vulkan listed for 1259 |
| Check | `BENCH ROOM` is `BENCH 25D` | *Fast picture same as the full one*: three choices, with and without SIMD, compared pixel by pixel with drawing everything; in the boot test |

- Where: `user/neodos/src/room.rs` (`prepare`, `compose`, `spot`, `room_draw`, `fast_matches`), `user/neodos/src/main.rs` (`BENCH ROOM`); docs ROADMAP 1255 and 1256, REAL-PC-TEST 4dh.
- Tested in QEMU: `BENCH ROOM` gives the same speeds as round 35 and *yes* on the check; `ROOM DRAW`, `ROOM DRAW SOFT`, `ROOM DRAW AUTO` saved and read back; the Room's window after Right, Right, Down shows the blue tile moved with nothing left behind (screenshot). Not tested on real hardware.
- Not done: GLES and Vulkan (need the Arc driver, 1259), AVX2 (502), NEON.
- About 130 h (fast window 40, dirty rectangles 20, ROOM DRAW 25, the check 20, BENCH ROOM 5, tests and docs 20; 0.81 person-months). Running total about 246.4 person-months, 4.61 % of 5 350.

## Round 35 of 25 December 2026: the Room's SIMD path, first part (1255), with SSE for programs

Arc 1 in the owner's order starts with the measured software path: the Room must be fast on the processor before the card takes over.

| Part | End user | Power user |
| --- | --- | --- |
| SSE in programs | nothing to do; programs may use SSE2 | Fortress turns on CR4.OSFXSR and OSXMMEXCPT on every processor and keeps each thread's x87 and SSE registers with FXSAVE and FXRSTOR when it switches threads; `BENCH 25D` checks that xmm5 survives other tasks running |
| SIMD sprite copy | the Room's objects are copied, not drawn | `neo_25dgui::blit_keyed`: four pixels at a time with SSE2 (inline assembly, since the programs are built without SSE), the see-through colour kept |
| Impostors | `BENCH 25D` shows plain, fast and SIMD speeds | the still room drawn once and copied a frame at a time, each kind of object drawn once into a 48x44 sprite |
| SIMD level | the line *SIMD on this processor* | CPUID and XGETBV; AVX2 shows as off until XSAVE (502) saves the wider registers |

- Where: `fortress/src/sched.rs` and `arch/x86_64/{mod,paging,smp}.rs` (the registers kept, SSE turned on), `arch/aarch64/mod.rs` (a stub), `user/neo-25dgui/src/lib.rs` (`simd`, `blit_keyed`, a host test), `user/neodos/src/room.rs` (fast bench, the check); docs ROADMAP 1255, REAL-PC-TEST 4dg.
- Measured in QEMU (TCG emulates SSE, so it shows no SIMD gain there): plain about 490 frames a second, impostors about 1 470 (3x), impostors with the SSE2 copy about 1 420. The Threadripper's numbers come with the owner's test.
- Not done: AVX2 (needs XSAVE, 502), alpha and scaling with SIMD, dirty rectangles in the Room's window, NEON on ARM, the Room's window drawn through the fast path.
- About 170 h (registers kept by the kernel 60, SSE2 copy 30, impostor bench 40, SIMD level 15, tests and docs 25; 1.06 person-months). Running total about 245.6 person-months, 4.59 % of 5 350.

## Round 34 of 25 December 2026: Quill exports from the window, shows the headings, marks bold and links (194, 195, 197)

| Part | End user | Power user |
| --- | --- | --- |
| Export (197) | Ctrl+E, then P, E or H: PDF, EPUB or HTML beside the file | saves first, then the same `QUILL EXPORT` as Neo DOS |
| Headings | Ctrl+O: a box of headings, arrows and Enter go there | lines starting with `#`, up to 16, indented by level |
| Bold and link (195) | Ctrl+B, Ctrl+K around the selection | `**…**` and `[…]()` with the cursor where the next thing goes |

- Where: `user/neodos/src/quillwin.rs`, `quillhelp.rs`; docs manual/QUILL, ROADMAP 194 to 197, REAL-PC-TEST 4df.
- Tested in QEMU on the desk: Ctrl+O with two headings, Down and Enter; Shift+Left twice and Ctrl+B; Ctrl+E and P making `RAM:d.pdf` (1 018 bytes) and the note.
- About 80 h (export 20, headings 30, bold and link 15, docs and tests 15; 0.5 person-months). Running total about 244.5 person-months, 4.57 % of 5 350.

## Round 33 of 25 December 2026: Quill replaces, jumps by words, follows the mouse, is in the menu (194, window part)

| Part | End user | Power user |
| --- | --- | --- |
| Replace | in the find line Tab goes to *Replace with*; Enter replaces and finds the next; Ctrl+A replaces all | Latin letters in any case; replace all is one undo step |
| Words | Ctrl+Left, Ctrl+Right | spaces and line ends are the word edges |
| The mouse | a click puts the cursor there, Shift+click marks | wrapped rows mapped back to the byte under the click |
| Menu | Programs › *Quill (write)* | `QUILL OPEN DH0:Documents/Beleska.md` |

- Where: `user/neodos/src/quillwin.rs`, `quillhelp.rs`, `user/display/src/main.rs` (menu); docs manual/QUILL, ROADMAP 194 to 197, REAL-PC-TEST 4de.
- Tested in QEMU on the desk: Ctrl+Right twice and Shift+Right, find ` i ` replaced with ` & ` by Ctrl+A in the whole line. Not tested here: the mouse in the window (the test script cannot click inside a window).
- About 90 h (replace 35, words 10, mouse 25, menu, help and docs 20; 0.56 person-months). Running total about 244.0 person-months, 4.56 % of 5 350.

## Round 32 of 25 December 2026: Quill selects, copies, undoes and finds (194, window part)

| Part | End user | Power user |
| --- | --- | --- |
| Select | Shift+arrows, Ctrl+A; typing replaces what is marked | an anchor and the cursor; with a selection the lines are shown as typed, so the marks keep their place |
| Clipboard | Ctrl+C, Ctrl+X, Ctrl+V; with nothing marked Ctrl+C copies the line | the kernel's clipboard (HW_CLIP), the same one Neo DOS and the terminal use |
| Undo and redo | Ctrl+U, Ctrl+R, six steps | whole copies in a ring of six; a run of typing or deleting is one step. Not Ctrl+Z or Ctrl+Y (the owner's rule: Z and Y change place between keyboards) |
| Find | Ctrl+F, type, Enter for the next, Esc ends; Ctrl+G again | case-insensitive for Latin letters, from the cursor, then from the top |

- Where: `user/neodos/src/quillwin.rs`, `clip.rs` (get and set for Quill), `quillhelp.rs` (reference); docs manual/QUILL, ROADMAP 194 to 197, REAL-PC-TEST 4dd.
- Not done: replace, find in Cyrillic without case, word jumps (Ctrl+arrows), the mouse to place the cursor and select.
- Tested in QEMU on the desk: Shift+Left three times marking *tri*, Ctrl+C, Home, Ctrl+V, *Copied.*, Ctrl+U *Undone.*, Ctrl+F *dv* Enter marking it, Esc ending the find line, Esc saving.
- About 150 h (selection and drawing 40, clipboard 20, undo ring 40, find 30, docs and tests 20; 0.9 person-months). Running total about 243.4 person-months, 4.55 % of 5 350.

## Round 31 of 25 December 2026: the Room (2.5D), first part (798), and BENCH 25D, stage 1 (1394)

The 2.5D library (796) came from the Arena 22 work the same night; this round builds the owner's Room on it and measures the software renderer first, as he asked.

| Part | End user | Power user |
| --- | --- | --- |
| The Room (798) | View › Desk › *Room 2.5D*, `ROOM [<folder>]` (SR `SOBA`), `LOOK DESK ROOM`: files as objects in the Room from '85 (Galaksija, Pirot rug); arrows or a click choose, Enter opens, Backspace up, F back to Flat | neo-25dgui's `Iso`, `Depth` (far first) and `Picks` (click on an object) over the window canvas; a text opens in Quill's flat window and the Room comes back |
| BENCH 25D, stage 1 (1394) | `BENCH 25D`: frames a second and ms a frame | the same Room with 24 objects drawn in memory by the software renderer for a quarter second; `BENCH 25D SAVE` keeps it in ENVARC:bench25d, the next run shows *Before* |
| Help in the same round | `HELP ROOM`, `MANUAL ROOM`, `LEARN ROOM` | the Room's help page, chapter and three lesson steps |

- Where: `user/neodos/src/room.rs` (new), `main.rs` (ROOM, LOOK DESK, BENCH 25D, MANUAL and LEARN ROOM, `place_dir`), `progdocs.rs`, `user/display/src/main.rs` (View › Desk › Room 2.5D); docs ROADMAP 798 and 1394, REAL-PC-TEST 4dc.
- Measured in QEMU (TCG, no KVM): about 480 to 510 frames a second, 2 ms a frame, at 640x400 with 24 objects. The Threadripper's number comes with the owner's test.
- Not done: the Room as the desk itself instead of a window, task desks (1248), positions kept in ENVARC:room/ (1251), the same keys check (1250), sound from the objects' side (797 is there, not wired), stage 2 and 3 of 1394, the SIMD path (1255).
- Tested in QEMU on the desk: the Room with seven kinds of files, arrows and the chosen tile, Enter on a notebook opening Quill and coming back, F closing it, `LOOK DESK ROOM` on DH0:, `BENCH 25D SAVE` and *Before*.
- About 240 h (Room scene and art 90, keys, clicks, folders and Quill 50, BENCH 25D 40, help, manual and lesson 25, tests and docs 35; 1.5 person-months). Running total about 242.5 person-months, 4.53 % of 5 350.

## Round 30 of 25 December 2026: Quill's window, with its help, manual and lesson (194, 195, 733 to 737 Quill parts)

Next in the owner's order is Quill to the max, with help and manual in the same round (the rule at the top of ROADMAP-1.0). The 2.5D Room waits for the Arena 22 work's library (796).

| Part | End user | Power user |
| --- | --- | --- |
| The writing window (194) | `QUILL OPEN <file>` (SR `PERO OTVORI`): type, Enter, arrows, Home, End, Backspace, Serbian letters; Ctrl+S saves, Esc saves and closes | the document in a 46 KiB buffer, UTF-8 cursor on letter starts, long lines wrap, the view follows the cursor, the wheel scrolls |
| Marks only on the cursor's line (195) | headings blue and underlined, items with a bullet, quotes with a bar, bold and links in blue | the same line parser as the exports, drawn on the window canvas |
| F1 in the window (733) | a box with the keys | the desk sends F1 as ESC O P to windows that show their own help (Quill first); others keep the Neo DOS page |
| Help, manual, lesson (733, 734, 735, 737 Quill parts) | `HELP QUILL`, `MANUAL QUILL` (SR `PRIRUCNIK PERO`), `LEARN QUILL` (SR `UCI PERO`) | [manual/QUILL.md](manual/QUILL.md) and [QUILL.sr.md](manual/QUILL.sr.md); the lesson checks the practice file `RAM:vezba.md` |

- Where: `user/neodos/src/quillwin.rs` and `quillhelp.rs` (new), `quill.rs` (OPEN), `progdocs.rs` (the Quill page), `main.rs` (MANUAL, LEARN), `user/display/src/main.rs` (F1 to the window); docs ROADMAP 194 to 197, REAL-PC-TEST 4db.
- Not done: selection, copy and paste inside the window, undo, find and replace, the window staying open while Neo DOS goes on, tables and pictures in the view, the Markdown preview of HTML documents, 196 (WebKit view), 766, 1208, 793, 905.
- Tested in QEMU on the desk: a Markdown file with a heading, a bold item and a link shown without marks; arrows, End, typing and Esc saving (*Saved*, words counted); F1 showing the box; `LEARN QUILL` refusing step 1 before the heading and passing it after; `MANUAL QUILL`, `HELP QUILL`.
- About 210 h (window and editing 80, marks hidden 25, F1 path 20, manual chapter 30, lesson 30, help page 5, tests and docs 20; 1.3 person-months). Running total about 241.0 person-months, 4.50 % of 5 350.

## Round 29 of 25 December 2026: the base for windows, Neo Kit objects in a real window (617 to 619)

The owner's order after HDMI sound puts the base for windows before Quill. While the 2.5D library (796) comes from the Arena 22 work, this round gives Neo BOOPSI its first real window.

| Part | End user | Power user |
| --- | --- | --- |
| A window from objects | `UI WINDOW Probni` shows the objects as a window: click, Tab, arrows, Enter, Esc or OK closes it | a pixel painter for `neo_ui::Paint` over the program's window canvas (Neo 8x16 font, page, ink, line, accent), the same layout as UI SHOW in pixel metrics; clicks go to `Ui::click`, keys to `Ui::key` (arrows from their escape sequences) |
| About as a window (K37) | `ABOUT neodos WINDOW` (SR `OPROGRAMU neodos PROZOR`) | the same About objects, in a window |
| Fix | `UI NEW button U redu` keeps *U redu* as its text | the Serbian *U* (in) counts only when a group's number follows |

- Where: `user/neodos/src/ui.rs`, `drawer.rs` (one window per program), `user/neo-ui/src/lib.rs` (a button's label in the middle); docs ROADMAP 617 to 619, REAL-PC-TEST 4cz.
- Not done: Wayland in the Linux box (632) and the Neo look for Linux programs (723 to 726) need the Linux box, which is not running yet; windows that stay open while Neo DOS goes on (now a window waits like a dialog); tabs and ToolBar by drag, button sets.
- Tested: neo-ui host tests (15), Neo BASIC host tests (33); in QEMU on the desk the window with a check, a slider at 40 % and *U redu*, Tab and Space turning the check over, Tab Tab Enter closing it, `ABOUT neodos WINDOW` and Esc.
- About 120 h (the pixel painter and event loop 70, About window 15, fix 5, tests and docs 30; 0.75 person-months). Running total about 239.7 person-months, 4.48 % of 5 350.

## Round 28 of 25 December 2026: HDMI sound (1274, first part) and the sound output switch (1389, first part)

The owner: *"Ako je moguc lak izbor izmedju ova tri podsevanja, kao switch"* (an easy choice between the three, as a switch), then *"HDMI zvuk dobija apsolutni prioritet"* (HDMI sound gets absolute priority) and *"ostavi mi i zvuk preko Line Out i FRONT na kucistu ako HDMI zvuk zakaze"* (keep line out and the front jack in case HDMI fails).

| Part | End user | Power user |
| --- | --- | --- |
| Which jack each USB setting reaches | `SOUND OUT` says speakers or headphones for each | the audio control descriptors: output terminals (speaker, headphones, line, digital) walked back through feature, selector, mixer and processing units to the streaming interface's terminal |
| Moving without a restart | the sound moves to the chosen jack | Stop Endpoint, the old interface back to its quiet setting, the endpoint dropped, then the setting that reaches the choice started; done by the USB thread, which owns endpoint 0 |
| HDMI from the Arc card (1274) | the monitor's speakers play by default; `neo.hdmi=off` leaves the card alone | before the HD Audio controllers: display power states off, power well 2 on, the audio pin buffer, the codec wake signal, each lit HDMI output's pixel clock (AUD_CFG) and presence (AUD_PIN_ELD_CP_VLD), as Linux's i915 audio component; then Intel's vendor verb shows every pin, digital pins with a monitor sort first, the converter's digital output, two channels and an audio InfoFrame |
| HDMI fails | the USB card plays it | a play error on HD Audio is played again on the USB card; `SOUND OUT LINE|FRONT` always sends sound to USB |
| The switch | Win+A: *Sound: HDMI*, *Sound: speakers*, *Sound: headphones*; kept after a restart | `SOUND OUT HDMI|LINE|FRONT|AUTO` (SR `ZVUK IZLAZ HDMI|ZVUČNICI|SLUŠALICE|SAMO`), HW 48, ENVARC:soundout |

- Where: `fortress/src/hdmiaudio.rs` (new), `hda.rs` (digital pins, InfoFrame, routing), `fortress/src/usbaudio.rs` (outputs, choice, move, self-test), `usb.rs`, `syscall.rs`, `start_x86_64.rs`; `user/neo-rt` (HW_SOUND_OUT); `user/neodos/src/soundcards.rs`, `puma.rs`, `main.rs`; `user/display/src/main.rs` (three Quick panel rows); docs ROADMAP 1389, REAL-PC-TEST 4cy.
- Not done: the ELD (the monitor's sound abilities, needs the display driver), other cards than Arc B-series (DG2/A-series, AMD, NVIDIA), refresh rates other than 60 Hz for the HDMI clock, switching by itself when headphones are plugged in (the bridge's jack sense), three buttons side by side on the Bar's sound icon (the Quick panel rows for now).
- Tested: the kernel self-test with a two-jack board's descriptors (each setting to its own jack, the choice picks it); in QEMU with a USB sound device `SOUND OUT` and every word, HDMI's answer with no Intel card, the choice kept in ENVARC:; the kernel self-test of card ids, HDMI clocks and the InfoFrame. **Not tested:** HDMI on a real Arc card (QEMU emulates none) and the move between two real jacks (QEMU's USB sound has one), so 4cy rows 2 to 5 and 7 are the real check.
- About 360 h (terminals and choice 80, the move 60, Neo DOS and Quick panel 40, Arc display audio 80, HDMI codec path and InfoFrame 50, routing and fallback 20, tests and docs 30; 2.25 person-months). Running total about 238.9 person-months, 4.47 % of 5 350.

## Round 27 of 24 December 2026: one About window (K37) and the sound output switch in the plan (1389)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 618 (more) | K37: one About window for every program | `ABOUT <program>` (SR `OPROGRAMU`): name, version, what it is based on, licence, authors, manual, OK | built from neo-ui.library objects; the program's page in `progdocs.rs` feeds it |
| 1389 (planned) | the sound output switch: HDMI, Speakers (line out), Headphones (front jack) | three buttons on the Bar's sound icon and in the Quick panel | Settings › Sound › Output, `SOUND OUT`; coded with 1274 next |

- Where: `user/neodos/src/ui.rs`, `progdocs.rs`, `main.rs`; docs NEO-BOOPSI, ROADMAP (1389, SR+EN), REAL-PC-TEST 4cv, the planned updates lists.
- Tested: in QEMU `ABOUT neodos`.
- About 80 h (About window 60, step 1389 in the plan and docs 20; 0.5 person-months). Running total about 236.6 person-months, 4.42 % of 5 350.

## Round 26 of 24 December 2026: more from MUI 4 and MUI 5 in Neo BOOPSI (617 to 619)

Coded while CI checked round 25.

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 617 (first part) | K33, K34, K40: rows of lists and tabs | edit, add, remove, move and sort rows in Serbian order with a sort arrow | `Ui::set_row` and the rest; `UI ROW|ADD|REMOVE|MOVE|SORT` |
| 618 (first part) | K35 lamp, K36 link | a lamp has a shape for each state; a link shows its address first | `state`, `label|address`, `Ui::link_address` |
| 619 (first part) | K38 background work, K39 colour picker | `40 %` on the bar; a colour with its hex code, the Pirot kilim palette | `to_hsv`, `from_hsv`, `hex`, `KILIM`; `UI COLOUR`, `UI KILIM` |
| 1328 (more) | `VERSION <library>` | `VERSION intuition.library` | its version, Amiga name, the programs carrying it; VER DOS and VER of a program as before |

- Where: `user/neo-ui/src/lib.rs`, `user/neodos/src/ui.rs`, `libstat.rs`, `main.rs`; docs NEO-BOOPSI, REAL-PC-TEST 4cw.
- Not done: dragging on the desk, column widths, K37 About window, K40 button sets, eyedropper and recent colours.
- Tested: neo-ui host tests (15: rows and Serbian sort in both scripts, colours, lamp, link, process); in QEMU the list, colour picker, process and VERSION.
- About 310 h (rows and sort 100, tabs 40, lamp and link 40, process 20, colours 60, VERSION 20, tests and docs 30; 1.9 person-months). Running total about 236.1 person-months, 4.41 % of 5 350.

## Round 25 of 24 December 2026: Neo BASIC objects, the keyboard in Neo BOOPSI, Alt+Tab

Coded while CI checked round 24 (the owner: *"Ako to ne primejujemo, primeni - verovatno ubrzava"*).

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1327 (second part) | Neo BASIC `NEWOBJECT`, `SETATTR`, `GETATTR`, `NOTIFY` through `Host::ui` and `Ui::call` | — | a program builds a window's objects and their notes; the same objects as `UI` |
| 1327 (third part) | the keyboard's focus | Tab and Shift+Tab between buttons, sliders, checks, lists and tabs; arrows and Space work on the one in focus | `Ui::key`, `UI KEY` (SR `UI TASTER`); disabled objects and texts are passed over |
| 1357 (more) | Alt+Tab | the next window, as Win+Tab | neo-keys types Tab with the Win bit; Alt+Shift still switches the layout |

- Where: `user/neo-ui/src/lib.rs` (Key, focus, call), `user/neo-basic/src/lib.rs` (words, `Host::ui`, `UI_*`), `user/neodos/src/ui.rs` and `basic.rs`, `user/neo-keys/src/lib.rs`; docs NEO-BOOPSI, COMING-FROM, FEATURES, REAL-PC-TEST 4ct.
- Not done: Alt+Tab in the order of last use and a list with pictures (eye candy E25), the desk's own Neo BOOPSI windows.
- Tested: host tests (neo-ui 13, neo-basic with a window, neo-keys Alt+Tab); in QEMU `UI KEY` and a Neo BASIC line drawing a slider. Alt+Tab on the desk is checked by the host test of neo-keys and by the kernel's Win+Tab path, not yet on a real PC.
- About 180 h (BASIC words 60, focus and keys 60, the call 20, Alt+Tab 15, tests and docs 25; 1.1 person-months). Running total about 234.2 person-months, 4.38 % of 5 350.

## Round 24 of 24 December 2026: Neo BOOPSI and OPENLIBRARY (2 steps, first parts)

The owner chose the large Neo Kit steps over small rounds (card, 24 December 2026), since the 2.5D desk stands on them.

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1327 | Neo BOOPSI (first part) | — (programs use it) | new `neo-ui.library` (alias intuition.library): 12 public classes with Amiga aliases (K33 to K40 as `list`, `tabs`, `lamp`, `link`, `about`, `process`, `colorpicker`), typed attributes, notes in one line (a change that changes nothing does not notify again, so two-way ties do not loop), layout in groups by weight from each object's smallest size (letters, not bytes, so Cyrillic counts right), hit and click, drawing through `Paint`; no allocation; `CLASSES` (SR `KLASE`) and `UI NEW|TEXT|SET|GET|NOTIFY|CLICK|SHOW|LIST|CLEAR` in Neo DOS |
| 1328 | Real libraries (first part, without a Fortress loader) | `LIBSTAT` shows the opened libraries | `OPENLIBRARY <name> [<version>]` (SR `OTVORIBIBLIOTEKU`) with Amiga names and a lowest version; the `extern "C"` layer `neo_ui::abi` (`neoui_new`, `neoui_set`, `neoui_get`, `neoui_notify`, `neoui_set_text`, `neoui_version`) that the shared `.library` keeps after Genode |

- Where: `user/neo-ui/` (new), `user/neodos/src/ui.rs` (new), `libstat.rs`, `main.rs`; `scripts/make-bootfs.sh` (LIBSTAT lists neo-ui); `.github/workflows/boot.yml` (host tests); `docs/NEO-BOOPSI(.sr).md` section 6 with the bus timetable as the SDK example.
- Not done: Neo BOOPSI windows drawn by the desk, keyboard focus and Tab, Neo BASIC keywords `NEWOBJECT` and the rest (today through `DOS`), the shared `.library` files (after Genode, as decided on 11 December 2026).
- Tested: 11 host tests in neo-ui (classes, range, notes, two-way, fixed and opposite values, Cyrillic width, weights, click, pool, letters, the C layer); in QEMU the bus timetable with `UI SHOW`, the Cyrillic label, OPENLIBRARY with an alias, a too new version and LIBSTAT.
- About 350 h (1327 260, 1328 60, tests and docs 30; 2.2 person-months). Running total about 233.1 person-months, 4.36 % of 5 350.

## Round 23 of 24 December 2026: the rest of coming over from Windows (3 steps, second parts)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1353 | Program tips from Windows | `COMEOVER WINDOWS` (with `PRETEND` too) lists the programs it finds in Program Files and Program Files (x86), with the Neo program and the command to try | 16 programs in a table in `comeover.rs` (Office, LibreOffice, Firefox, Chrome, Brave, VLC, 7-Zip, WinRAR, Notepad++, Audacity, Winamp, GIMP, Inkscape, Adobe, Steam, OBS); each shown once |
| 1354 | A bilingual first page | `STARTER` (SR `POCETAK`) opens in Serbian Latin, Serbian Cyrillic and English at once | question 1 takes sr, cyr, en or both |
| 1358 | Bright Pane dark | `BRIGHT DARK ON|OFF` (SR `SVETLO TAMNO UKLJ|ISKLJ`) | ENVARC:brightdark, the desk's LOOK_FX 12; dark panels, a dark glass title, a light blue accent |

- Where: `user/neodos/src/comeover.rs`, `bridges.rs`, `looks.rs`, `main.rs`; `user/display/src/main.rs`; `user/neo-rt/src/lib.rs`.
- Not done: the Neo program names in the tips in Serbian; the centred start button of Bright Pane; the switch keys Windows used (Neo keeps Alt+Shift).
- Tested in QEMU: COMEOVER WINDOWS PRETEND with Firefox and 7-Zip folders on a FAT32 stick, STARTER's first lines, BRIGHT DARK ON (picture).
- About 95 h (1353 30, 1354 15, 1358 35, tests and docs 15; 0.6 person-months). Running total about 230.9 person-months, 4.32 % of 5 350.

## Round 22 of 24 December 2026: the keyboards from Windows, a smaller BOOT: (2 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1354 | The keyboards Windows had (first part) | `KEYMAP FROM WINDOWS` (SR `TASTATURA SA WINDOWSA`), also at the end of `WIZARD WINDOWS` | `PRETEND`, `USER <name>`, `FROM <volume>`; the layout numbers of the person's registry file (NTUSER.DAT, *Preload*) found as text, Serbian Latin and Cyrillic, English, Croatian, Slovenian and Macedonian mapped to the Neo layouts; Alt+Shift switches as in Windows |
| 401 to 404 | Neo Zen: BOOT: packed | — (BOOT: on the stick is half the size) | Neo DOS and the desk lie in BOOT: as `bin/<name>.z` (a length, then raw deflate, neo-zip.library's inflate now also in Fortress); they show under their own names, are unpacked once on first use, and SYSCHECK checks the unpacked files; BOOT: 2540 → 1300 KiB, so the Zen limit of 2560 KiB has room for the rounds to come |

- Where: `user/neodos/src/comeover.rs`, `guide.rs`, `main.rs`; `fortress/src/bootfs.rs`, `syscall.rs`, `program_tests.rs`, `fortress/Cargo.toml`; `scripts/make-bootfs.sh`, `scripts/test-boot-x86_64.sh`.
- Not done: the bilingual first page of first start (*Srpski · Српски · English*); the switch keys Windows used (Alt+Shift or Ctrl+Shift, the registry's *Toggle*), Neo keeps Alt+Shift; reading the registry as a tree (here the numbers are looked for as text).
- Tested in QEMU: KEYMAP FROM WINDOWS and PRETEND on a stick with a registry file holding Serbian Latin and Cyrillic; SYSCHECK whole with the packed files, DIR BOOT:bin/ shows the full sizes. Start in QEMU about 0.4 s slower (unpacking 2.3 MB without a real processor's speed; well inside the speed budget). Not tested: a real NTUSER.DAT.
- About 125 h (1354 45, Zen packing 60, tests and docs 20; 0.8 person-months). Running total about 230.3 person-months, 4.30 % of 5 350.

## Round 21 of 24 December 2026: coming over from Windows (3 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1353 | Coming over from Windows (first part) | `COMEOVER WINDOWS` (SR `PRELAZAK WINDOWS`), or the guide `WIZARD WINDOWS` (SR `VODIC PRELAZAK`) | `PRETEND` (SR `PROBA`) the plan only, `USER <name>`, `FROM DH1|USB0|USB1`; Documents, Pictures, Music, Videos and Desktop copied into DH0:work/windows/ (never moved, a file already there is left alone), old .txt and .srt in CP1250, CP1251 or YUSCII turned into UTF-8, Chrome, Edge and Brave bookmarks into BOOKMARKS, a report in comeover.txt; the kernel lists one directory of a mounted volume (HW 47), so the NTFS walk reaches `Users/<name>/Documents/` on a full Windows disk |
| 1094 | Guides for NeoFilm (first one) | `WIZARD TITLE` (SR `VODIC NASLOV`) | five kinds of Serbian title, the text, the plan, then `VIDEO TITLE`; `ANSWERS=` and `SAVE=` as every guide |
| 1358 | Bright Pane look (first part) | Neo menu › Look › *Bright Pane* (SR *Svetlo okno*) | `SETENV SAVE look bright`; flat light panels, rounded corners, a light glass title, the blue accent; look 28 in neo-look.library, after Starke in Win+L |

- Where: `user/neodos/src/comeover.rs` (new), `guide.rs`, `main.rs`; `fortress/src/ntfs.rs` (`list_dir`), `mounts.rs` (`list_under`), `syscall.rs`; `user/neo-rt/src/lib.rs` (`HW_LIST_UNDER`); `user/neo-look/src/lib.rs`, `user/display/src/main.rs`.
- Fixed on the way: `SETENV SAVE look <word>` named every look after Starke as *Neo Silver*, because Neo DOS's list of look names stopped at 28.
- Not done: the keyboards Windows had (1354, needs reading the registry); program tips per installed Windows program (now the INSTEAD line); a window with a progress bar (with the Neo Kit window); the other two NeoFilm guides (cut the boring part, music under speech) wait for NeoFilm itself; a dark Bright Pane and the centred start button.
- Tested in QEMU: COMEOVER WINDOWS on an NTFS disk on SATA (made with mkntfs and ntfs-3g, with a CP1250 file in a sub folder and Chrome bookmarks) and on a FAT32 USB stick: PRETEND, the copy, the CP1250 text read back as UTF-8, the bookmarks, a second run with *already there*; both guides with expert answers and `ANSWERS=`; the Bright Pane look (picture). Not tested: a real Windows 10 or 11 disk, junctions such as *My Music*, a disk with thousands of files.
- About 215 h (1353 120, 1094 25, 1358 45, tests and docs 25; 1.34 person-months). Running total about 229.5 person-months, 4.29 % of 5 350.

## Round 20 of 24 December 2026: the clock, the timer and a familiar layout (3 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1348 | A small month from the clock | a click on the Bar's time | `CAL`, `CAL 2027`, `CAL 2027-05`, week numbers, holidays `*`, `CAL SLAVA <dd.mm> <name>` (ENVARC:slava) |
| 996 | Timer and stopwatch (the Clock part) | `TIMER 5` (SR `TAJMER`), `STOPWATCH` (SR `STOPERICA`) | `TIMER 1:30`, `90s`, `1h`, `OFF`; the desk keeps the time (desk tag 49, op 9), a notification and Dijana when it is up; `STOPWATCH LAP` |
| 1357 | Two layouts | `LAYOUT WINDOWS`, `LAYOUT CLASSIC` (SR `RASPORED`) | ENVARC:layout; the menu bar on or off at once, the Neo button as the start; Alt+F4 closes the window in front in both (neo-keys `CLOSE_TAP`, a host test) |

- Where: `user/neodos/src/calendar.rs`, `simpler.rs`, `main.rs`; `user/display/src/main.rs` (clock click, timer, Alt+F4); `user/neo-keys/src/lib.rs`; `fortress/src/input.rs`.
- Not done: the small month as its own window over the Bar (with the Neo Kit window); name days (907); the analogue dial, gauge and VU meter; a chime when the timer is up; menus inside each window and a centred start button for the Windows layout.
- Tested in QEMU: CAL for a month and a year with the slava, TIMER 0:05 (the notification and Dijana), STOPWATCH, LAYOUT WINDOWS with Alt+F4 closing the welcome window (picture), the clock click. Host test for Alt+F4 in neo-keys.
- About 210 h (1348 55, 996 60, 1357 70, tests and docs 25; 1.3 person-months). Running total about 228.2 person-months, 4.27 % of 5 350.

## Round 19 of 24 December 2026: one switch for simple, titles in Serbian (4 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1118 | One switch for a simple Neo | `SIMPLE ON` (SR `JEDNOSTAVNO`) | Expert off, effects Calm, plain HELP the short list; `SIMPLE OFF` puts back what was there; `SIMPLE <program> ON|OFF`, ENVARC:simple_<program> |
| 1096 | Serbian title pack | `VIDEO TITLES`, `VIDEO TITLE slava <text>` (SR `VIDEO NASLOV`) | Slava, Wedding, Graduation, School show, 1980s news; an `.ass` file in DH0:Videos/titles/ for FFmpeg, mpv and NeoFilm |
| 1270 | Try a driver, go back | `DRIVERS TRY <id> NATIVE|LINUX`, `DRIVERS BACK <id>` | ENVARC:drv_<id> and drvold_<id>, the device's test runs at once (MOUNT, NET, SOUND, USB, GFX), the choice shown in DRIVERS MAP |
| 1265 | SATA: NCQ and disks plugged in later | `MOUNT` says *NCQ, 32 deep*; `MOUNT RESCAN` (SR `MOUNT PONOVO`) | IDENTIFY words 75 and 76 with the controller's SNCQ bit; a pulled-out disk is marked and its reads say so; a new disk on the same port gets its old SATAn name |

- Where: `user/neodos/src/simpler.rs` (new), `install.rs`, `main.rs`; `fortress/src/ahci.rs`, `mounts.rs`.
- Fixed on the way: NET's DHCP waited by counting port writes, which QEMU does far faster than a microsecond, so the five tries ended in about a second and the e1000 test failed now and then (CI and the local boot test); it now waits by the clock. The heap self-test runs a second time before it reports a failure: on the USB boot a small block taken during the test left the free space in one more piece (about one boot in ten). BOOT: had grown to 2660 KiB, over the Zen limit of 2560 (CI on PR #317): the tester's task lists go into BOOT: packed (raw deflate, 75 KB instead of 190) and TESTER unpacks them, and Neo BASIC's machine is made on first use instead of lying in the file as 57 KB of data (it is made on the stack, so a program's stack grows from 64 to 128 KiB); BOOT: is 2510 KiB. Building each program as one code unit was tried first: it saved 100 KB but inlined so much into Neo DOS that its stack ran out on `JPEG … TO`, so it was dropped.
- Not done: the Simple look of `neo-ui.library` that programs draw (with the Neo Kit window); queued SATA reads (NCQ is only reported); the kernel does not switch drivers yet (no Linux domain, 1263); the titles' moving styles.
- Tested in QEMU: SIMPLE ON, HELP, SIMPLE OFF and per program; VIDEO TITLES and two titles, the file read back; DRIVERS TRY, MAP and BACK on the AHCI controller, MOUNT run as the test; MOUNT with a SATA disk (*NCQ, 32 deep*) and MOUNT RESCAN. Not tested: a disk plugged in while Neo runs (QEMU cannot do it on AHCI), the title in a real player.
- About 225 h (1118 50, 1096 45, 1270 45, 1265 60, tests and docs 25; 1.4 person-months). Running total about 226.9 person-months, 4.24 % of 5 350.

## Round 18 of 24 December 2026: fewer steps between you and the work (4 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1232 | Quill writes without saving | `QUILL WRITE <text>` | DH0:Documents/, the name from the first line, `QUILL TITLE`, `QUILL LAST`, ENVARC:quilllast (SR `PERO PISI`) |
| 992 | The gear tab | a click on the small gear at a window's bottom right | `PREFS HERE <program>`, Win+comma |
| 1203 | The front row of a program's actions | `LUX <program>` shows *In front* and *More* | `PIN`, `UNPIN <program> <action>|ALL`, ENVARC:pin<program> (SR `ZAKACI`, `OTKACI`) |
| 1261 | FX TEST | `FX TEST` (or `EFFECTS TEST`) | ten full frames per profile, ms per frame in a notification and in Neo DOS |

- Where: `user/neodos/src/quillnow.rs` (new), `quill.rs`, `libapis.rs`, `main.rs`; `user/display/src/main.rs` (gear tab, FX TEST), `notes.rs`.
- Not done: Quill's own window (with the Neo Kit window), the tearing meter (needs a graphics driver), the front row in program windows (with the Neo Kit window).
- Tested in QEMU: QUILL WRITE, TITLE and LAST with Serbian letters in the name, the gear tab on Neo DOS's window by mouse, PIN and UNPIN, FX TEST (800x600: Off 22, Calm 27, Full 27 ms per frame).
- About 200 h (1232 50, 992 35, 1203 40, 1261 45, tests and docs 30; 1.25 person-months). Running total about 225.5 person-months, 4.22 % of 5 350.

## Round 17 of 24 December 2026: the tester works inside Neo (7 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 689b | USB sound: the webcam's microphone is not the sound card | (by itself) | a microphone-only device is passed by; Address Device waits three seconds behind a hub |
| 898b | A screen picture from the menu | View › Screen picture › *Take a picture now*, *Record video / stop* | call 47 op 7 for the desk; taken after the menu closes |
| 1236 | The picture in the corner | six seconds, *To stick* and *Send to…* | `GRAB TO`, `SENDTO` |
| 691c | The whole Word list on the tester's desk | `TESTER TASKS` by 20 | 1024 tasks, the Word numbers and `[S-174 4cd/1]` tags; `tasks.py` beside the Word generator |
| 790b | Menus in columns fit | (by itself) | both languages cut to the column; the font gains › … – |
| 1303 | Each program's drawer (1.1, coded early) | `PROGDATA` | `PROGDATA:`, `PROGDATA <program>`, `EXPORT`, `REMOVE` (SR `FIOKE`) |
| 1310 | The glance screen (1.1, coded early) | `SAVER GLANCE` | dark, the time, the date and new notifications in dim grey, moved every minute |

- Where: `fortress/src/usb.rs`, `usbaudio.rs`, `xhci.rs` (USB sound), `fortress/src/grab.rs` and `syscall.rs` (the menu's picture), `user/display/src/thumb.rs` (new), `savers.rs`, `notes.rs`, `main.rs`, `user/neo-gfx/src/font.rs` with `scripts/make-font.py`, `user/neodos/src/tester.rs`, `progdata.rs` (new), `looks.rs`, `keeper.rs`, `main.rs`.
- Fixed on the way: since round 16 `CUVAR` went to the Enforcer only, so the Serbian `CUVAR STARS` (the screen saver) no longer worked; a saver's word, a number or TEST now means the saver. The View menu at 800x600 with both languages ran into its neighbour column.
- Not done: *Mark* in the corner (crop, arrow, box, blur, text: with the Neo Kit window); the programs do not use their PROGDATA: drawers yet; the glance screen's icons for mail and chat.
- Tested in QEMU: the View menu (picture and recording by mouse, the picture has no menu in it), the corner and *Send to…*, TESTER with 633 tasks (TASKS by 20, GO, EXPORT 100 KB), PROGDATA with EXPORT and REMOVE, SAVER GLANCE with two notifications, CUVAR both ways, USB sound behind a hub. Not tested: a real stick, the WRX80's sound.
- About 200 h for 1.0 (689b 40, 898b 20, 1236 45, 691c 45, 790b 20, CUVAR 5, tests and docs 25; 1.25 person-months), plus 85 h of 1.1 coded early (1303 50, 1310 35), not counted. Running total about 224.3 person-months, 4.19 % of 5 350.

## Round 16 of 24 December 2026: guards for testers, keepers for every day (20 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1174 | Bedem (Mungwall) for the kernel heap | start menu › *debug*, then `BEDEM` | walls of `$BEDABEDA` in front and behind every block, `$ABADCAFE` new, `$DEADBEEF` freed; `neo.mungwall`; the self-test boot runs with it |
| 1173 | Enforcer mode | `ENFORCER ON` | `TINY`, `SMALL`, `FULL`, `DATESTAMP`, `QUIET`; the hit line in RAM:hits.log and on the screen (SR `CUVAR`) |
| 1176 | FINDHIT | `FINDHIT` after a stop | `FINDHIT <address> [<program>]`: the ELF segment and offset, the function when the program has symbols (SR `NADJI`) |
| 1239 | Play a folder, the place kept | `PLAY <folder>` | `PLAY <folder> FROM <n>`; ENVARC:playplace; stops and keeps the place when there is no sound (SR `PUSTI`) |
| 1304 | Keep my work by itself | `AUTOSAVE` | `AUTOSAVE ON|OFF <program>`, `AUTOSAVE EVERY <seconds>` (Neo DOS through STATE AUTO) |
| 1204 | The five-card first tour, Serbian first | `TOUR CARDS` | `TOUR` on the desk (SR `TOUR KARTICE`) |
| 1319 | Missing strings | `LOCALECHECK` | `LOCALECHECK sr|en`: the tester's tasks and the guide catalogs in both languages |
| 1238 | Downloads go where they belong | `DOWNLOADS` | `DOWNLOADS DO` moves them to Documents, Pictures, Music, Videos, Archives (SR `PREUZIMANJA`) |
| 1212 | Fix my computer in the Neo menu | Neo › *Fix my computer* | runs FIXIT |
| 1314 | Privacy in the Quick panel | Win+A › *Privacy* | `QUICK PRIVACY ON|OFF` |
| 1225 | Quiet in the Quick panel | Win+A › *Quiet* | `QUIET TOGGLE` |
| 1223 | Expert per program | `EXPERT ON quill` | ENVARC:expert<program>, the profile switch stays |
| 1311 | The contrast check in LOOK PHOTO | (by itself) | the accent darkened until 3:1 against the page (WCAG 2) |
| 1338 | Markdown to a web page | `CONVERT <file.md> TO HTML` | headings, lists, quotes, bold, italic, code, links |
| 1226 | The text bar in DOWNLOADS DO | (by itself) | the same bar as ANYWHERE PACK |
| 1214 | A backup reminder at the start | one line when the last backup is a week old | `SETENV SAVE backupremind off` |
| 1302 | The memory guard on the Bar | a calm note on the Bar too | `MEMGUARD <1..50>` |
| 1178 | The hit rules in the report | `TESTER REPORT` | *Zero hits rule* and *Heap walls (Bedem)* lines |
| 1177 | Hits on the disk | `TYPE DH0:system/hits.log` | the last 7000 bytes kept across restarts |
| 1213 | Search by date | `FIND ALL new:7` | with `type:`, `size>`, `in:` (SR `novo:`) |

- Where: `fortress/src/mem/heap.rs` (Bedem), `fortress/src/start_x86_64.rs` (neo.mungwall and its self-test), `scripts/make-usb-image.sh` (the debug entry), `user/neodos/src/keeper.rs` (new), `steady.rs`, `usable.rs`, `modes.rs`, `jpeg.rs`, `tester.rs`, `talas.rs`, `puma.rs`, `user/display/src/main.rs` (Neo menu, Quick panel).
- Fixed on the way: Neo DOS itself stopped on `LAWBREAKER` while this round was being written: PLAY's list of files had made the command function's stack frame larger than the stack allows on a nested command; the list now lives in its own function (`#[inline(never)]`). DOWNLOADS found only `Downloads/` with a capital D. From the owner's WRX80 photos (build 91a569e): USB sound took the webcam 1d6c:a586 (its microphone is USB Audio Class too, with no output) for the board's sound and gave up with *no stereo PCM output setting*; a microphone-only device is now passed by and the search goes on, and Address Device may take three seconds (one device behind a hub gave no answer in one second).
- Not done: Bedem on ARM; double frees and wrong sizes named by Bedem (the walls catch writes past a block only); the Enforcer's QUIET for the Bar and the Caps Lock blink; file and line in FINDHIT (needs symbol files, neo-debug.library); PLAY for MP3, OGG and FLAC and the place inside a file; autosave in Quill, Notes and the rest (they need their windows); the five cards on the desk; LOCALECHECK for Italian and the CI gate; Voyager's downloads (no browser yet); the per-program Expert in menus; the Quick panel's switches showing their state.
- Tested in QEMU: the self-test boot with `neo.mungwall` (all kernel self-tests pass with the walls, the deliberate write caught), BEDEM without it, ENFORCER ON FULL DATESTAMP with LAWBREAKER and HITS, FINDHIT on the hit and on an address, TOUR CARDS, LOCALECHECK sr and en, AUTOSAVE and EVERY 120, EXPERT ON quill, QUIET TOGGLE twice, CONVERT .md TO HTML (a heading, a list, bold, italic, a link), PLAY on SAMPLES: (no sound card in QEMU: it stops and keeps the place), FIND ALL new:1 with in: and type:, DOWNLOADS and DO. Not tested: the Quick panel's two new switches and the Neo menu entry by mouse, the backup reminder, the memory note on the Bar, LOOK PHOTO's contrast on a real photo, PLAY with a sound card.
- About 535 h (1174 90, 1173 40, 1176 60, 1239 35, 1304 25, 1204 20, 1319 25, 1238 30, 1212 5, 1314 10, 1225 10, 1223 15, 1311 15, 1338 35, 1226 5, 1214 15, 1302 10, 1178 10, 1177 15, 1213 15, help, tests and docs 50; about 3.3 person-months). Running total about 223.0 person-months, 4.2 % of 5 350.

## Round 15 of 24 December 2026: steady and simple (20 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 976 | `.neoapp` packages with the source inside | `ANYWHERE PACK <folder> <name>.neoapp`, `LOOK INSIDE <package>` | `ANYWHERE INFO`, `ANYWHERE RUN`; manifest.txt with name, main, made (SR `SVUDA`, `LOOK UNUTRA`) |
| 1201 | No dead end: an error names the next step | (nothing to type) | *What now? WHATNOW says the next step* after every error |
| 1202 | Undo you can see | `RENAME a b` says *UNDO or Win+U brings the old name back* | `UNDO`, `REDO` |
| 1230 | Expert beyond Neo programs: a short help | `HELP SHORT` (twelve commands) | `HELP FULL`, `EXPERT ON` (SR `HELP KRATKO`, `STRUCNO`) |
| 1217 | One switch for expert options | `EXPERT ON` | `PREFS` then shows the advanced rows; ENVARC:expert |
| 1212 | *Fix my computer* | `FIXIT` | SYSCHECK, FSCHECK, the last stop, the restore point; `GURU`, `RESTOREPOINT` (SR `POPRAVI`) |
| 1213 | Search filters | `FIND ALL type:picture` | `size>1mb`, `in:DH0:`, with or without a word (SR `vrsta:`, `velicina>`, `u:`) |
| 1302 | Low memory guard | a calm card under 10 % free | `MEMGUARD <1..50>`, `MEMGUARD OFF`; at most once in ten minutes |
| 1307 | Count the clicks | docs/CLICKS (20 tasks, three clicks each) | the Neo DOS line for each task |
| 1177 | Where hits go | `HITS` | RAM:hits.log, the same hit counts once; `HITS CLEAR` (SR `POGOCI`) |
| 1178 | Hits on the Tester's desk | `TESTER REPORT` | the *Hits this session* line in neo-bug-report.md |
| 1175 | LawBreaker | `LAWBREAKER` | the known hit runs, Fortress stops it, HITS shows it (SR `PREKRSILAC`) |
| 1314 | Privacy switch | `PRIVACY ON` | GRAB, RECORD and CAMERA refused; microphone and location with their drivers (SR `PRIVATNOST`) |
| 1211 | One click to a look | `LOOK PICK` (Neo, Classic, Simple) | `LOOK TRY`, `THEME CENTRAL`, `LOOK PHOTO` underneath (SR `LOOK BIRAJ`) |
| 1214 | Backup status | `BACKUP STATUS` | the newest .timetrip on every volume (SR `BACKUP STANJE`) |
| 1244 | The keys of the desk | `KEYS` | `KEYS FROM <system>` for newcomers (SR `TASTERI`) |
| 1226 | One way to show waiting | a text bar with the file's name | the same bar for other long jobs, next |
| 1338 | *Convert to…* for a file | `CONVERT <file>` lists the targets | `CONVERT <file> TO CYR|LAT|TSV|CSV|TXT`; DOCX, ODT and PDF with Quill |
| 1311 | A look from your own photo | `LOOK PHOTO <picture.jpg>` | ten colours to Theme Central (DH0:central.theme) (SR `LOOK FOTO`) |
| 1200 | First start in under two minutes | `STARTER` says how long it took | the aim is under two minutes |

- Where: `user/neodos/src/steady.rs` (new), hooks in `main.rs` (hits after a stop, the memory guard, the next-step line, PRIVACY, BACKUP STATUS, KEYS, HELP SHORT and FULL, LOOK INSIDE, PICK and PHOTO, PREFS with EXPERT), `usable.rs` (the undo note, FIND ALL filters), `modes.rs` (CONVERT targets), `jpeg.rs` (LOOK PHOTO), `tester.rs` (hits in the report), `bridges.rs` (STARTER's time), `docs/CLICKS(.sr).md`.
- Fixed on the way: `KEYS FROM amiga` showed Serbian words in English (*desni taster: meni*, *QL izgled*) and its header lost its column width.
- Not done: the *Fix my computer* entry in the boot menu and Neo menu; the memory guard's signal to programs and *Close* button on the card; hits on the Bar and a Caps Lock blink; LawBreaker's other three known hits; the privacy switch in the Quick panel and in the drivers; three big previews in Prefs › Look; the hourly backup on by itself; holding the Win key for the keys of the open program; the progress widget in neo-ui.library; *Convert to…* in right-click menus and for DOCX, ODT and PDF; the colour check for contrast in LOOK PHOTO; Dijana's five welcome pages; the CI check for menu depth.
- Tested in QEMU: HELP SHORT, EXPERT ON and PREFS, MEMGUARD, PRIVACY ON with GRAB and OFF, KEYS, BACKUP STATUS with none, LOOK PICK, HITS, LAWBREAKER then HITS, FIXIT, CONVERT for .txt, .csv and .doc, FIND ALL type:text, size>1mb and in:DH0:, RENAME with the undo note and UNDO, ANYWHERE PACK, INFO and RUN without a main, LOOK INSIDE, TESTER REPORT, the next-step line after an error. Not tested: LOOK PHOTO on a real photo, the memory guard's card at low memory, STARTER's time, CAMERA with privacy on, the clicks on the desk.
- About 705 h (976 80, 1201 20, 1202 15, 1230 25, 1217 30, 1212 40, 1213 50, 1302 40, 1307 15, 1177 40, 1178 15, 1175 25, 1314 40, 1211 30, 1214 30, 1244 20, 1226 25, 1338 30, 1311 60, 1200 15, help, tests and docs 60; about 4.4 person-months). Running total about 219.7 person-months, 4.1 % of 5 350.

## Round 14 of 24 December 2026: every day made easier (20 steps, 4 % of 1.0)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1224 | One slider for text size and contrast | `EASIER 1..5` | `ACCESS TEXT`, `SCALE`, `CONTRAST` one by one (SR `LAKSE`) |
| 1225 | One *Quiet* switch: sounds, motion and notifications | `QUIET ON`, `QUIET OFF` puts everything back | `SOUNDSET`, `ACCESS MOTION`, `FOCUS` alone (SR `TISINA`) |
| 1229 | A look tried before it is kept | `LOOK TRY starke`, `LOOK KEEP` or `LOOK BACK` | a restart without KEEP brings the old look back |
| 1233 | *Continue*: the recent work | `CONTINUE`, `CONTINUE 2` | DH0:system/recent.list, the last ten files of TYPE, SHEET, TABLE, TALAS, VIDEO, GPX, BASIC, OPEN (SR `NASTAVI`) |
| 1234 | One *Send to…* for a file | `SENDTO <file>` lists the places | `SHELF`, `USB`, `DH0`, `LETTER`, `MAIL <address>`, `PRINTER` (SR `POSALJIU`) |
| 1235 | Quick actions for the chosen files, by their type | `ACTIONS DH0:*.txt` | `ACTIONS <pattern> <n>` does one for each file, or one ZIP for all (SR `RADNJE`) |
| 1237 | Plain paste | `CLIPS PLAIN` | strips HTML tags and entities, Markdown stars and hashes, curly quotes, hard spaces (SR `ISECCI OBICNO`) |
| 1240 | New photos in one go | `PHOTOS IMPORT` (from USB0:DCIM/) | `PHOTOS IMPORT <folder>`; DH0:Photos/<year-month>/, the ones there skipped (SR `SLIKE UVEZI`) |
| 1241 | Subtitles beside a video | `SUBTITLES <video>` | `SUBTITLES <file.srt>` counts the cues and shows the first lines; language from the name (SR `TITLOVI`) |
| 1059 | Files carry attributes, queries find them | `ATTR <file> author=Vojin` | `QUERY author=voj`, `ATTR <file> DEL <key>`; DH0:system/attrs.list (SR `OSOBINE`, `UPIT`) |
| 1061 | Each file type names its program | `OPEN <file>` | `OPENWITH .csv sheet`, `OPENWITH LIST`, `OPENWITH .csv DEFAULT` (SR `OTVORI`, `OTVORISA`) |
| 1243 | Neo DOS for every day: the history kept across restarts, Ctrl+R | arrows and Ctrl+R after a restart | DH0:system/history.list (16 lines) |
| 1266 | The driver map | `DRIVERS MAP` | Neo's own, the Linux domain (1263) or none yet, per device |
| 1205 | Start speed on your own PC | `SPEED HISTORY` | DH0:system/speed.log, the last 12 starts; a start 20 % slower than the average is named (SR `BRZINA ISTORIJA`) |
| 1227 | Plain words in every message | (nothing to type) | docs/PLAIN-WORDS, `scripts/check-plain-words.sh` in CI |
| 1206 | One time for all: DIR shows file times in the TZ zone | `DIR DH0:` | `TZ <zone>` |
| 1222 | Smart defaults: three questions, the rest chosen and said | `STARTER` | *Chosen for you*: effects by the graphics class, keyboard by language, backup, text size; all in PREFS |
| 1228 | A search that forgives | `FIND ALL bech` → *Did you mean: bench* | one or two letters off, Latin and Cyrillic the same |
| 1231 | Preview before a bigger change | `RECIPE SHOW` | the lines that would change marked * with the value now |
| 1242 | The Caretaker from the Meter | a click on the Meter's dial | one sentence on how busy the processor is |

- Neo keeps its own notes (history, recent work, start times, attributes) in `DH0:system/`, which SEARCH and FIND ALL pass by.
- Where: `user/neodos/src/everyday.rs` (new), `main.rs` (history, Ctrl+R, local time, OPEN), `usable.rs` (SPEED HISTORY, the forgiving search), `clip.rs` (CLIPS PLAIN), `install.rs` (DRIVERS MAP), `moderns.rs` (RECIPE SHOW), `bridges.rs` (STARTER), `user/display/src/main.rs` (1242), `scripts/check-plain-words.sh` and `docs/PLAIN-WORDS(.sr).md` (1227).
- Merged main in first (round 7: the Starke look is now number 27, the Quick panel, FIND ALL, WHATNOW): round 12's WHATNOW advice became the fallback of round 7's WHATNOW catalogue, and round 13's ANYWHERE was dropped for FIND ALL, so its 50 hours left the count (the name ANYWHERE stays free for step 976).
- Not done: the Quick panel button for Quiet; the *Easier to read* slider on the desk (only the command); a preview window for looks (the look itself is the preview); *Continue* on the Bar's right click; Send to as a menu in every program; quick actions for photos (shrink, one PDF) wait for the picture code; photo dates from EXIF; resume position in Cinema; QUERY as a live view in Cabinet; a driver map window; the weekly speed run.
- Tested in QEMU: EASIER 4, QUIET ON and OFF, LOOK TRY, BACK and KEEP, FIND ALL with a typo, DRIVERS MAP, SPEED HISTORY, TYPE then CONTINUE, SENDTO, ACTIONS (to Latin), ATTR and QUERY, OPENWITH and OPEN, SUBTITLES, PHOTOS IMPORT twice, RECIPE SHOW with a changed look, STARTER's chosen defaults, Ctrl+R. Not tested: the history after a real restart, CLIPS PLAIN on a real clip, the Meter click, DIR with a TZ set.
- About 865 h (1224 40, 1225 40, 1229 40, 1233 50, 1234 40, 1235 50, 1237 30, 1240 50, 1241 40, 1059 60, 1061 50, 1243 60, 1266 30, 1205 40, 1227 30, 1206 20, 1222 20, 1228 30, 1231 25, 1242 30, help, tests and docs 60; about 5.4 person-months). Running total about 215.3 person-months, 4.0 % of 5 350.

## Round 13 of 24 December 2026: Focus and Game modes, sound profiles, a locked folder, bookmarks, video facts, a tracker, one search (20 steps)

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1185 | Focus modes: notifications wait, an allow list lets names through, the same note twice in 15 minutes rings | `FOCUS WORK`, `FOCUS OFF` shows what waited | `FOCUS ALLOW <names>`, ENVARC:focus and focusallow (SR `FOKUS`) |
| 1187 | Game mode: effects off, Focus *Game*, everything put back after | `GAMEMODE ON`, `GAMEMODE OFF` | `GAMEMODE AUTO` for Arkada, Games and Steam by themselves (SR `IGRA`) |
| 1301 | Sound profiles with a time limit | `SOUNDPROFILE SILENT UNTIL 14:00` | MEETING, OUTDOOR, OFFLINE, `1H`, `30M`, `TOMORROW`; back to Normal by itself (SR `ZVUKPROFIL`) |
| 1195 | *Instead of this Windows program* | `INSTEAD word` | `INSTEAD` alone lists 22 (SR `UMESTO`) |
| 1193 | What a Treasury group can reach, in plain words, with its trust colour | `TREASURY REACH games` | `TREASURY REACH` lists all eight (SR `RIZNICA DOSEG`) |
| 1194 | A restore point before every update | automatic in `INSTALL UPDATE` | `RESTOREPOINT`, `RESTOREPOINT BACK`; DH0:restore/ (SR `TACKAPOVRATKA`) |
| 1114 | Bookmarks from any browser's HTML export | `BOOKMARKS IMPORT <bookmarks.html>` | `BOOKMARKS FIND <word>`, DH0:bookmarks.list (SR `OBELEZIVACI`) |
| 1115 | Bookmarks straight from the Chromium family's `Bookmarks` file | `BOOKMARKS IMPORT <Bookmarks>` | `BOOKMARKS WHERE` shows the Windows paths for Chrome, Edge, Vivaldi, Brave |
| 337 | Which Neo build fits this processor | `CPU FIT` | from the x86-64 level of `PROFILE` |
| 257 | A folder locked with a passphrase and a recovery key (ChaCha20) | `VAULT LOCK DH0:private/ <passphrase>` | `VAULT OPEN` with the passphrase or the recovery key, `VAULT STATUS` (SR `TREZOR`) |
| 254 | Gramophone's Production mode as a tracker: lead, bass and drums row by row | `TRACKER PLAY` | `TRACKER <file.trk> TEMPO=<n>`, rows `C-4 C-2 ks` (SR `TREKER`) |
| 286 | What is in a video file: length, picture size, codecs (MP4, MOV, MKV, WebM, AVI) | `VIDEO INFO <file>` | reads the boxes and elements itself, no FFmpeg |
| 287 | Which engine would play and make video on this card | `VIDEO ENGINE` | Intel oneVPL and VA-API, AMD VA-API, NVIDIA NVENC, else FFmpeg on the processor |
| 289 | NeoFilm's three export presets | `VIDEO PRESETS` | Master FFV1, Proxy ProRes or DNxHR, Deliver AV1 |
| 290 | *Convert to…*: text to Cyrillic or Latin, tables, Markdown to plain text | `CONVERT <file> TO CYR` | LAT, TSV, CSV, TXT; a notification when done (SR `PRETVORI`) |
| 220 | The Amiga wizard's ROM finder | `AMIGA ROMS` | `AMIGA ROMS <volume:>`; Kickstart versions from the ROM header, encrypted Amiga Forever ROMs named |
| 216 | The breadcrumb with the neighbours of each part | `PATHBAR DH0:s/startup` | folders shown with a slash (SR `PUTANJA`) |
| 995 | *One job*: one large heading for the wizards | `ONEJOB ON` | the WIZARD heading framed and alone (SR `JEDANPOSAO`) |
| 952 | A right click in the desk's top band, not on a window, pulls down the menu above the pointer | right click near the top | the first menu when no title is above |
| 921 | One search: commands, help topics, settings words and file names | `FIND ALL bench` | merged into round 7's FIND ALL (SR `NADJI SVE`); the name ANYWHERE is left for step 976 |

- Where: `user/neodos/src/modes.rs` (new), `user/neo-disc/src/chacha20.rs` (new, with the RFC 8439 test), `user/neo-wave/src/lib.rs` (tracker rows and the lead voice, with a host test), `user/neodos/src/talas.rs` (TRACKER), `user/display/src/main.rs` (952), `install.rs` (restore point), `treasury.rs` (REACH), `guide.rs` (One job heading).
- Owner's notes on the same day: the Neo Kit list said *Inspired by: MUI Listview, BeOS*, which read as MUI from BeOS; it now says *MUI Listview (AmigaOS)*. Showing MUI-style gadgets on a list of made-up people and charts belongs in the SDK and its documents, not in the OS: Help › *Neo Kit* is gone from the menu bar and `KIT` from HELP (it stays a self-test for the boot test). Older test rows about Help › Neo Kit are void.
- Fixed on the way: the Neo Zen check failed in CI (BOOT: 2580 KiB over 2560 KiB); the user programs are now built without symbol tables (`strip = true`), BOOT: is about 2290 KiB with this round.
- Not done: Focus by itself (1186, 1.1), the Quick panel switch for Focus and the game bar; Game mode's CPU Performance, GPU class, paused background jobs and locked Win key wait for the drivers; louder ring for Outdoor waits for a mixer; Firefox `places.sqlite` (needs an SQLite reader); files over 64 KB in a vault, the key in the Keyring; VIDEO for MPEG-TS and the proxies (288); CONVERT of pictures, sound and video; the whole Amiga wizard (Workbench set-up, WHDLoad import); the breadcrumb bar in Cabinet Pro (drop to move); One job in Neo Kit windows; FIND ALL in the Neo menu's field.
- Tested in QEMU: FOCUS WORK with a held and a repeated note, FOCUS ALLOW, FOCUS OFF listing what waited, INSTEAD, TREASURY REACH, CPU FIT, SOUNDPROFILE SILENT UNTIL, GAMEMODE ON and OFF, BOOKMARKS IMPORT of a Chromium file twice and FIND, CONVERT to Cyrillic and to Latin, PATHBAR, ONEJOB, FIND ALL, VIDEO ENGINE and PRESETS, AMIGA ROMS with none, RESTOREPOINT with none, VAULT LOCK, a wrong passphrase and OPEN, TRACKER. Not tested: VIDEO INFO on a real file, AMIGA ROMS with a real ROM, the restore point inside INSTALL UPDATE, GAMEMODE AUTO, the right click in the top band (952), the vault's recovery key.
- About 1 005 h (1185 70, 1187 50, 1301 50, 1195 25, 1193 30, 1194 50, 1114 50, 1115 40, 337 30, 257 110, 254 80, 286 70, 287 30, 289 10, 290 50, 220 40, 216 40, 995 40, 952 30, 921 0 (its ANYWHERE was folded into round 7's FIND ALL when main was merged in), the Neo Kit notes and the Zen fix 20, help and docs 60; about 6.3 person-months).

## Plan for version 1.3 and reserved steps (23 December 2026, steps 924 to 949 and 960 to 971, docs only)

The owner asked: *"Prepare plan for 1.3 (reserve steps)."* The highest step used on main or in an open pull request was 923 (PR #276), so 1.3 starts at 924.

| Steps | What | About |
| --- | --- | --- |
| 924 to 928 | Game tools: `neo-game.library`, game statements in Neo BASIC and `GAME` in Neo DOS, restyle to the Neo look in NeoPhoto, licence check and credits for CC0 and free assets, tile and level editor in the Neo BASIC IDE | 8.5 pm |
| 929 to 931 | First batch: *Dijana's Trail* (puzzle, Neo BASIC), *Forest Bane* (platformer, Rust), *Sputnik 89* (shooter, Rust) | 7.5 pm |
| 932 to 940 | Shelf and high scores, controls for everyone, sound and music, the *Make your own game* wizard, `.neogame` packages, replay tests in CI, ARM and touch, shared parts with the Open Games Pack, planning the second batch | 7.25 pm |
| 941 to 947 | Engine demos A to G (2.5D harbour, Voxel Space mountains, raycaster in Neo BASIC, 3D night road, Block 70 room on ioquake3, pinball table on Box2D, Godot check) that grow into full games | 5.25 pm |
| 948, 949, 960 to 971 | Full games: Grandmaster, Cosmos Pinball, School Bell, Midnight Poker, Block 70, Uskoks, Potjera, Kolo, Preferans and Remi, Kalemegdan, Dijana and the Lost Gramophone, Trolleybus 28, Orbit in full (inspired by Frontier: First Encounters), Arena 22 in full (inspired by Trex Warrior: 22nd Century Gladiator) | 62 pm |

- Plan: [ROADMAP-1.3.md](ROADMAP-1.3.md) and [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md); 1.3 row added to the size table of [ROADMAP-1.0.md](ROADMAP-1.0.md) (SR and EN); a line in [GAMES.md](GAMES.md).
- The owner took the whole games proposal ([GAMES-1.3-PROPOSAL.md](GAMES-1.3-PROPOSAL.md)) into 1.3 the same day. 941 to 949 were used for it; 950 to 959 are the Amiga menus (PR #280), so the rest is 960 to 971. 1.3 in all: about 90.5 pm.
- Rule written down: 1.2 counts as full at about 250 pm; today it is about 175 to 245 pm.
- No game key or shortcut on Z or Y.
- Next free step number: 972.

## Internet from the phone for 1.2 (23 December 2026, docs only, steps 972 to 975)

The owner asked: *"Put support for internet from the phone into 1.2: tethering or by cable, 4G and 5G from the phone"*, with the motto *"Internet from LAN, Wi-Fi or phone. Be everywhere, by any means available."* (maximum native LAN and Wi-Fi, phones of several generations of Android, iOS and Sailfish OS). Nothing coded; details, Inspired by and the Serbian angle in [ROADMAP-1.0.md](ROADMAP-1.0.md), section *Version 1.2: internet from the phone*.

| Step | What | Version | About |
| --- | --- | --- | --- |
| 972 | Android by USB cable: native RNDIS, CDC NCM and CDC ECM driver, Phone (USB) in the Wi-Fi box, metered network, data counter, `NET PHONE` | 1.2 | 0.75 pm |
| 973 | iPhone and iPad by USB cable (Apple USB Ethernet, *Trust this computer*) | 1.2 | 0.5 pm |
| 974 | Sailfish OS phones (RNDIS, hotspot or Bluetooth) | 1.2 | 0.25 pm |
| 975 | Internet over Bluetooth PAN (BNEP, PANU), DUN for old phones | 1.2 | 0.25 pm |

- Not added again: 625, 626, 650, 651 (LAN and Wi-Fi), 627, 628 (Bluetooth), 719 (4G and 5G modems without a phone), 720, 729, 730 (phone files and KDE Connect). The phone's Wi-Fi hotspot needs no step.
- 1.2 grows by 1.75 pm: about 170.25 to 235.25 pm on main, about 180 to 250 pm with the open PRs #275 and #280. Motto added to the network section of the ROADMAP and to NETWORK-DATA (SR and EN).
- Next free step number: 976.

## Ten usability steps and the end of "Lite" (23 December 2026, steps 919 to 923, 991, 992, 993, 996, 998)

The owner asked: *"Code the next ten steps. Remove the Lite label everywhere, this is the one and only OS."* First parts of ten 1.0 steps, tested in QEMU; real PC test list 4cb in [REAL-PC-TEST.md](REAL-PC-TEST.md).

| Step | What is coded | Neo DOS | Keys and menus |
| --- | --- | --- | --- |
| 919 | Speed budget: start times against `scripts/speed-budget.txt` (`BOOT:s/speed-budget`) | `SPEED`, `SPEED BUDGET` | Neo menu › *Speed budget* |
| 920 | Undo journal for rename, move, delete and settings | `UNDO`, `UNDO LIST`, `REDO` | Win+U, Win+R |
| 921 | One search: commands, settings, help, files; Latin, Cyrillic, no diacritics | `FIND ALL <word>` | Win+Space, Help › *Find everywhere* |
| 922 | Fewer animations by default, Calm capped at 7 frames | `EFFECTS FEWER`, `EFFECTS MORE` | View › Effects |
| 923 | *What now?*: one sentence and one action after an error | `WHATNOW`, `WHATNOW DO` | Neo menu › *What now?* |
| 991 | Quick panel next to the Bar's clock; Do not disturb | `QUICK`, `QUICK <item> ON|OFF` | Win+A, View › *Quick panel* |
| 992 | Settings of this program | `PREFS HERE <program>` | Win+, (comma), right-click on a window |
| 993 | Three pages *Work · Favourites · Play* with a strip on the desk | `DESK PAGES 3|1`, `DESKPAGE 1|2|3` | View › Desk pages |
| 996 | Flip clock and Meter dial | `CLOCK ANALOG|DIGITAL`, `METER GAUGES ON|OFF` | View menu |
| 998 | The *Starke* look (white with strong red) | `SETENV look starke` | Win+L, View › Look |

- Also fixed: the Bar's clock follows `TZ` (it showed UTC; the test from the S-172 round). New desk messages 37 to 40 (clock offset, quick panel, pages, clock face).
- *Lite* is gone from the code: GRUB and loader entries, the SBAT line, the Secure Boot certificate name, ISO and image file names (`target/neo-x86_64.iso`, `neo-x86_64-secureboot.img`), the install group *Small*, test scripts and profiles. Docs are cleaned in their own pull request.
- Not yet: gear tab in Neo Kit windows, 994, 995, 997, undo in Cabinet and for closed windows, search inside file contents, the *What now?* window, CI timing of keys and windows.
## Neo games use the whole system (23 December 2026, steps 1143 to 1158, docs only)

The owner asked for a plan for our native games and how they can use the OS as much as possible. The games were already planned for 1.3 (steps 924 to 971); [GAMES-OS.md](GAMES-OS.md) adds theme 4 of [ROADMAP-1.3.md](ROADMAP-1.3.md): sixteen hooks built once in `neo-game.library` (game profile, own screen, freeze and rewind, a Lux port per game, datatypes, Dijana and the Brain, widgets, Gramophone music, second monitor, LAN and remote play without accounts, Trust and kids' limits, system look and language, *How is this made?*, offline medals, *Neo native* badge), the *Fair games* rule, and a table of which game shows which ability. About 16 pm; 1.3 now about 114.75 pm. Numbers up to 1142 and 1159 to 1172 were taken on main and by open pull requests, so this is 1143 to 1158; next free 1173.

## Menus in groups, More options and Prefs with icons (24 December 2026, steps 1375 to 1377)

The owner: *"The options are good, but hard to find and without clear grouping"*, then one central Prefs with icons, like a control panel or Amiga Preferences. He confirmed the grouping ([MENU-GROUPING.md](MENU-GROUPING.md)) and adopted the General GUI principle (ROADMAP-1.0 introduction, CONTRIBUTING rule 11).

| Step | What | Neo DOS | GUI |
| --- | --- | --- | --- |
| 1375 | Neo, View, Programs (new) and Help in groups; groups open to the side (click, hover, right button held); expert items; command names hidden | `MENU`, `MENU HIDE|SHOW <n>` | the menu bar |
| 1376 | More options… in every menu; Prefs with nine icons (the eight hubs of 789 and Menus), switches, buttons, a drop-down list, a slider, *Advanced* | `PREFS WINDOW [<hub>]`, `MENU OPTIONS`, `MENU SET ...` | Neo › Prefs…, start menu › Prefs |
| 1377 | Favourites on top (0 to 5), flat list, command names, shortcuts, hidden groups | `MENU SET FAVS|FLAT|NAMES|KEYS|HOVER` | Prefs › Menus |

- Desk message 50 `MENU_PREFS`; settings in `ENVARC:` (menuflat, menuexpert, menunames, menukeys, menuhover, menufavs, menuhide). Choices in the Prefs window are typed into Neo DOS behind it, so the window stays in front.
- The boot test's clicks on Help › Rečnik, View › Choose a look, Neo › Neo SysInfo and View › Screen picture follow the new places. Checked in QEMU (800x600): the Disks and Look submenus, the Prefs icons, the Menus tile, Expert items and Flat list.
- REAL-PC-TEST 4cu (14 rows). Not yet: the favourites' counts over a restart, the menus' own language, keyboard navigation in submenus.

## Arena 22: Day One and Neo awards (24 December 2026, steps 1378 and 1379)

The owner agreed to code the first game and the awards' core (*"Slažem se"*). Details and what is not yet: [ACHIEVEMENTS.md](ACHIEVEMENTS.md), section 11.

| Step | What | Neo DOS | GUI |
| --- | --- | --- | --- |
| 1378 | Arena 22: Day One at Belgrade Waterfront in 2126: three robots, three rounds of drones, upgrades with Dijana's tip, hints, pause, a destructible arena (24 objects, three looks each, debris), the story card, the day's awards; demo after 6 s; the speed test | `ARENA22`, `ARENA22 BENCH`, `ARENA22 SIM [s]`, `ARENA22 AWARDS` | Programs › Games and awards › Arena 22: Day One (window `C:arena22`) |
| 1379 | `neo-trophy.library`: ten Day One awards, each an icon drawn in its tier's frame, a name and a short line SR and EN; the switch *Off / Quiet / Full*; at most one card an hour in Quiet, none in Focus or *Do not disturb*; the ledger `DH0:trophies/earned.txt`; export and import (*brought* mark); own awards in `DH0:trophies/own.txt` | `TROPHY` / `ODLICJA` `LIST`, `SAY`, `MODE`, `UNLOCK`, `EXPORT`, `IMPORT`, `CHECK`, `OPTIONS` | the award's card (a click and Dijana says the line); Prefs › User and profiles › Awards and My awards; Programs › Games and awards › My awards |

- New crates `neo-trophy` and `neo-arena22` (library-shaped, 14 tests), the program `arena22` in `C:`; desk message 51 `TROPHY`; Neo BASIC passes `TROPHY`, `ODLICJA` and `ARENA22` to Neo DOS; the menu group 22 *Games and awards*; GAMEMODE AUTO knows `arena22`.
- Boot test: four boots (list and switch, SIM and BENCH, own awards from Neo BASIC kept and exported, the game opened, started, paused and left with the keyboard). Checked in QEMU with screen pictures: the title with the three robots and round 1 at the waterfront. BENCH in QEMU: 300 frames in about one second.
- REAL-PC-TEST 4cz (12 rows). Not yet: the 2.5D library (796) underneath, game sound, the game pad, hover (1388), the cabinet (1380).

## Arena 22 with sound and the 2.5D library (25 December 2026, steps 796 and 797, first parts)

The owner asked: *"Add sound in the game and the 2.5D library"*. Details and what is not yet: [ACHIEVEMENTS.md](ACHIEVEMENTS.md), section 11.1.

| Step | What | Neo DOS | GUI |
| --- | --- | --- | --- |
| 796 | `neo-25dgui.library`: the isometric grid and its inverse (the tile under the mouse), depth sort, picks, dirty rectangles, sprites as impostors, Voxel Space hills; Arena 22 draws through it, a click aims and fires | `ARENA22 BENCH` | the hills behind the old town in Arena 22 |
| 797 | `neo-3dsound.library`: place, distance, equal power panning, a head model on headphones, a 16-sound mixer, eight game sounds; kernel `hardware` call 49 plays a stereo mix without waiting (HD Audio and USB sound) | `GAMESOUND` / `ZVUKIGRE` `OFF`, `SPEAKERS`, `HEADPHONES`, `VOLUME`, `TEST`, `OPTIONS` | Prefs › User and profiles › Game sound and Game volume; Programs › Games and awards › Game sound test, headphones, speakers, off; M in the game |

- New crates `neo-25dgui` and `neo-3dsound` (13 tests), Arena 22's tests check the sounds and the click; desk message 52 `GAMESOUND`; Neo BASIC passes `GAMESOUND` and `ZVUKIGRE`.
- Boot test: one boot records the sound into a WAV and checks that `GAMESOUND TEST` goes from the left to the right; BENCH times the mixer (10 mixes of all eight sounds in about 60 ms in QEMU).
- REAL-PC-TEST 4da (12 rows). Not yet: the Room (798), the desk's spatial sound (earcons, Sonar), music, a measured HRTF (839), the game pad (1391, 1393, 1.1).

## Quill opens and saves DOCX and ODT (30 December 2026, step 766, Quill's half, first part)

The owner asked to put Quill's DOCX first (*"If it is not coded, make it the priority"*). Quill is Neo's own program, not LibreOffice (decision of 23 December 2026).

| Step | What | Neo DOS | GUI |
| --- | --- | --- | --- |
| 766 | `neo-office.library`: DOCX (styles.xml for headings, also Serbian style names, numbering.xml for lists, links through the relationships) and ODT (automatic and named styles, nested lists, `text:s`) read into Markdown; Markdown written as DOCX (styles, numbering, A4) and ODT (mimetype first and stored, styles, list styles); pictures, notes, comments counted, the original kept once as `.orig.docx` | `QUILL OPEN <file.docx\|.odt>`, `QUILL VIEW`, `QUILL NEW <file.odt>`, `QUILL EXPORT … DOCX\|ODT [TO]`, `CONVERT <file.docx> TO MD\|TXT\|HTML\|ODT\|CYR\|LAT`, `CONVERT <file.md> TO DOCX\|ODT`, `OPEN <file.docx>` | Quill's window (*Markdown · DOCX*), F3 lists .docx and .odt, F4 saves as .docx or .odt, double click in the Drawer and the Room |

- New crate `user/neo-office` (no allocation, 14 host tests: round trips through both formats, a Word document with Serbian style ids, a cut run, a deletion, a field and a picture, a LibreOffice document with nested spans, lists, a frame and a note). Checked by hand on this machine: files made by Pandoc and by LibreOffice read correctly; files made by Neo open in LibreOffice (converted to text) and in python-docx; Pandoc reads them back with the same headings, lists and table.
- Boot test: two boots (CONVERT md → docx → md, docx → odt → txt; QUILL EXPORT DOCX, QUILL VIEW of a docx, QUILL NEW .odt, OPENWITH LIST); the files written in QEMU open in LibreOffice.
- REAL-PC-TEST 4fi (10 rows; 4fe was taken by round 82). Not yet: RTF (the rest of Quill's half of 766), pictures inside Quill (they wait for Quill's own WYSIWYG view, 1433), footnotes, comments, page layout; files over 2 MB.

