# Contributing to Neo Boing Platinum OS

*Srpski: [CONTRIBUTING.sr.md](CONTRIBUTING.sr.md)*

Thank you for wanting to help. This guide covers building the system, testing it, how the code is laid out, and how to add a program or a service. It describes the code as it is today: **Fortress**, a small bootstrap kernel written in Rust. It boots on x86_64 (a PC) and on AArch64 (the QEMU `virt` machine) and runs its programs in user mode. See [docs/PROGRESS.md](docs/PROGRESS.md) for what each step added.

## What you need

- **Rust** through `rustup`. `rust-toolchain.toml` picks the stable channel and both bare-metal targets (`x86_64-unknown-none`, `aarch64-unknown-none`), and `rustup` installs them on the first build.
- **QEMU**: `qemu-system-x86` and `qemu-system-arm` (Debian and Ubuntu package names).
- **Python 3** for the small helper scripts. `scripts/make-font.py` also needs Pillow and the DejaVu Sans Mono font, but only if you change the font.
- A Unix shell. Linux is what CI uses. macOS should work.

## Build and test

```sh
./scripts/test-boot-x86_64.sh    # builds everything, boots 5 times, checks the output
./scripts/test-boot-aarch64.sh   # the same on AArch64, 7 boots
```

Each script builds the kernel and the user programs. It then boots QEMU with different kernel command lines: the self-test, deliberate crashes, and Neo DOS sessions typed through QEMU's monitor. It checks every line it expects and ends with `BOOT TEST PASSED`. CI (`.github/workflows/boot.yml`) runs both scripts on every push and pull request, and also checks formatting.

### AMD64 first, ARM later

The owner's rule since 3 December 2026: x86_64 (AMD64) is made right first, and full ARM testing comes at the end.

| What | Rule |
| --- | --- |
| AArch64 build | Must pass in CI, as before |
| AArch64 boot test | Runs in CI, but a failure does not block a merge (shown as a warning) |
| New features | Coded for x86_64 first; on AArch64 a simple "not here yet" stub behind `cfg` |

The AArch64 code is still built and booted on every push, so drift shows early; it is only not a merge blocker while nobody can test ARM hardware.

To use the system yourself:

```sh
./scripts/run-x86_64.sh neo.shell   # Neo DOS on the serial console; quit QEMU with Ctrl-A, X
```

Run Neo DOS with the boot image and a screen by passing the same QEMU options the test scripts use (`-initrd`, and on AArch64 `-device ramfb`). Add a QEMU window instead of `-display none` to see the desk and use the mouse.

### A bootable PC image

```sh
./scripts/make-usb-image.sh        # target/neo-x86_64.iso, for BIOS and UEFI PCs
./scripts/test-usb-x86_64.sh       # boots that image with BIOS and with UEFI, runs the self-test
```

The image is a hybrid ISO: GRUB loads Fortress with Multiboot2 and the boot image as a module. Boot it in QEMU (`qemu-system-x86_64 -machine q35 -m 512M -cdrom target/neo-x86_64.iso`) or write it to a USB stick. The first menu entry starts the desk and Neo DOS, the second runs the self-test. It needs `grub-pc-bin`, `grub-efi-amd64-bin`, `xorriso`, `mtools` and, for the UEFI test, `ovmf`. On a real PC the desk appears on the screen GRUB sets up (UEFI GOP or VBE); typing and the mouse work with a USB keyboard and mouse plugged straight into the PC (xHCI, boot protocol) or with PS/2 ones.

Kernel command line words:

| Word | What it does |
| --- | --- |
| `neo.test` | Runs every self-test, then leaves QEMU with status 33 if all passed |
| `neo.shell` | Starts the display and keyboard services and Neo DOS |
| `neo.test=pagefault`, `=stackoverflow`, `=undefined` | Crashes on purpose, to check the crash report |

## How the code is laid out

| Path | What is there |
| --- | --- |
| `fortress/src/main.rs` | The shared start: module list, `run_shell`, the panic handler |
| `fortress/src/start_x86_64.rs`, `start_aarch64.rs` | Each architecture's boot path and self-test list |
| `fortress/src/arch/` | CPU, interrupts, timer and page tables per architecture |
| `fortress/src/mem/` | Frame allocator and kernel heap |
| `fortress/src/sched.rs`, `ipc.rs` | Threads, sleeping and parking; message ports |
| `fortress/src/process.rs`, `syscall.rs` | Programs, their capabilities (handles) and the system calls; the call table is at the top of `syscall.rs` |
| `fortress/src/irq.rs`, `input.rs`, `pointer.rs` | Interrupts handed to user-mode drivers, typed input, the mouse pointer |
| `fortress/src/display.rs`, `virtio_*.rs`, `bootfs.rs`, `diskfs.rs` | Devices and file systems |
| `fortress/src/*_tests.rs` | Self-tests shared by both architectures |
| `user/` | User programs (a separate Cargo workspace), with `neo-rt`, the runtime library, `neo-gfx`, drawing, text and windows, `neo-keys`, keyboard layouts, and `neo-ring`, rings in shared memory for large messages (the kernel uses these two too) |
| `scripts/` | Build, boot and test scripts |

The kernel's `build.rs` builds the `user/` workspace and embeds the programs the self-tests need. `scripts/make-bootfs.sh` packs the rest into the boot image (`-initrd`) and the disk.

## The rules a change must keep

1. **Both test scripts pass.** If a change alters what a boot prints, update the expected lines in the same commit.
2. **No warnings.** The builds are warning-free; keep them that way.
3. **Formatted with `cargo fmt`.** `rustfmt.toml` allows lines up to 120 characters. Run `cargo fmt` in the root and in `user/`.
4. **Nothing leaks.** Every self-test that starts a program checks that the frame count and thread count come back to where they were. Do the same in new tests.
5. **Drivers live in user mode when they can.** A driver gets exactly the capabilities it needs (ports, an interrupt line, device memory) and nothing more. Kernel drivers (`virtio_blk`, `virtio_input`) are a bootstrap until DMA buffers can be handed out as capabilities.
6. **Comments say why.** Each file starts with a `//!` paragraph on what it is for. Write in plain English that a newcomer can follow.
7. **One step per pull request,** with a short entry in `docs/PROGRESS.md`: what changed and how it is tested.
8. **Clippy has no errors.** CI runs `cargo clippy` on the kernel (x86_64 and AArch64), `user/` and `loader/`; fix new warnings in the code you touch.
9. **AI coding agents follow [AI_ENGINEERING_RULES.md](AI_ENGINEERING_RULES.md)** (CI green on the final commit, no boot claim without an observed boot, a regression test with every bug fix).
10. **Every new feature brings one end-user improvement and one customisation improvement** (the owner, 23 December 2026). Its step says in one line what gets easier for someone who never opens Prefs and in one line what a person can change, script or switch off, and it passes the ten-point list in [docs/EASY-EVERY-DAY.md](docs/EASY-EVERY-DAY.md).
11. **The General GUI principle** (the owner, 24 December 2026). Every new option gets the control that fits the kind of choice (a switch for on and off, buttons for two or three choices, a drop-down list for more, a slider or a field for a number or a time), goes into the right group of its menu (a rare option is an expert item), gets a place in Prefs with icons and in its menu's *More options…*, and works from Neo DOS and Neo BASIC. See [docs/ROADMAP-1.0.md](docs/ROADMAP-1.0.md) (introduction) and [docs/MENU-GROUPING.md](docs/MENU-GROUPING.md).
12. **Modern face, retro soul** (the owner, 31 December 2026). Every native program has one window with rooms, any size with smooth letters, a start screen with recipes, commands by job, preview before choosing, a visible History, Alt+Q, workspaces (*Simple* by default), drag and touch, the OS look with a *Retro* switch, the same in Neo DOS and Neo BASIC, and is fast and accessible (P1 to P12); it uses the Neo program shell in `neo-ui.library` (step 1753). See [docs/SOUNDBOX-MODERN.md](docs/SOUNDBOX-MODERN.md).

## Adding a user program

1. Copy `user/hello-rust` to `user/<name>` and change the package name in its `Cargo.toml`.
2. Add `<name>` to `members` in `user/Cargo.toml`.
3. Write `neo_main() -> i64`. For a window, use `neo_gfx::Window::open` (see `user/hello-window`). The value it returns is the exit code. `neo-rt` gives you `print`, ports, files, `sleep` and the rest. Handles are numbered from 0 in the order the kernel or the parent passed them.
4. To ship it, add it to the program list in `scripts/make-bootfs.sh`. That list is shared by both architectures, plus a list for x86_64 only. Then update the file counts the test scripts expect (`N files`).
5. Neo DOS can then start it with `RUN <name>`.

## Adding a service

A service is a program the kernel starts with capabilities. `display.rs` is the shortest complete example:

- **Capabilities.** Build its list (`Cap::Mem`, `Cap::io`, `Cap::Irq`, a port with `RIGHT_RECV` for its control port, and so on).
- **Starting it.** Start it with `process::spawn_elf`, and keep the port so the kernel can talk to it or stop it.
- **Self-test.** Write one: start the service, check what it does from outside (pixels, bytes, messages), stop it, and check that nothing leaked. Add it to the self-test list of each architecture it runs on.
- **Expected line.** Add the line the test prints to the test script.

## Adding a system call

1. Pick the next free number. Add it to the `match` in `syscall_dispatch` and to the table at the top of `syscall.rs`.
2. Check the handle's capability kind first. A wrong kind returns `ERR_DENIED`, and a missing handle returns `ERR_BAD_HANDLE`.
3. Add a wrapper to `neo-rt` with a doc comment.
4. Test it through a program, not only from the kernel.

## Where to start

The roadmap is in `docs/PROGRESS.md` under "Next steps". Twelve first tasks, each with its test, are in [docs/STARTER-TASKS.md](docs/STARTER-TASKS.md). A few of them:

- Tab completion of file names in Neo DOS, or a new layout in `user/neo-keys`.
- New Neo DOS commands in `user/neodos`, such as `TIME` or `MEM`.
- More characters in the font (`scripts/make-font.py`), for example Serbian Cyrillic.
- A second test for an error path that is not covered yet.

## Talk to us

Questions before a first change are welcome in the [Telegram group](https://t.me/neoboing) or on [Reddit r/neoboing](https://www.reddit.com/r/neoboing/); bugs and proposals go in GitHub issues. Videos are on [Odysee](https://odysee.com/@RasVoja:f).

## Licence

This repository and the public one are both under the GNU GPL version 3 or later (see `LICENSE`). By contributing you agree that your contribution is published under that licence.
