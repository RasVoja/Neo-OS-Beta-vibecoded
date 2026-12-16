# RAD: in the base version

**English** · [Srpski](RAD.sr.md) · Plan, 27 November 2026

`RAD:` is the fast disk in memory that keeps its contents across a restart (the "Worktable" in Easy mode). The owner decided it belongs in the **base Lite version**, not in concept art. This page splits it into levels that software can deliver on an ordinary x86_64 PC or ARM board.

| Level | What | Needs | State |
| --- | --- | --- | --- |
| 1 | `RAM:` and `RAD:` as memory-backed volumes in Neo DOS and Cabinet; every block has a checksum, a damaged volume is not mounted and a message explains why | the memory-backed block service, the file system service | **done** (30.11.2026: in the kernel's memory, a CRC-32 per file, each up to 64 MiB for now; `AVAIL RAM:`/`RAD:`, `MEM`) |
| 2 | "Save RAD: at shutdown": the contents are written to disk (compressed) and come back at next start | a writable storage driver (NVMe or AHCI), which does not exist yet | blocked |
| 3 | **Survives a restart that Neo starts itself** (restart after an update, "Restart" in the menu): Fortress keeps a reserved region, jumps back to its entry point without the firmware resetting memory, finds the region by a header and checks it | a reserved region from the memory map, a restart path that re-initialises devices (xHCI and others), a test in QEMU | **first slice done** (3.12.2026, x86_64): at Neo's own restart the files go to a window of RAM (top of the RAM below 1 GiB, minus 32 MiB), found again by a header with a CRC-32; the PC's warm reset re-initialises the devices; see *Level 3 as built* |

**What a plain PC cannot promise:** a hardware reset or a power cycle may clear memory, or may not; the firmware decides. So level 3 is promised only for restarts that Neo itself performs. Everything else falls back to level 2, or to an honest message.

## Settings

- Size: a share of memory, adjustable. A suggestion is one eighth of RAM by default (4 GB on a 32 GB PC, 1 GB on an 8 GB Raspberry Pi 5); only the files it holds use memory.
- Dynamic (the owner, 30.11.2026): both `RAM:` and `RAD:` grow and shrink with their files and are taken from free RAM; the limit is a setting in ENV: (`SETENV SAVE rad-max 1/8`). Meter and `MEM` show it as used, as older Windows showed its cache, but it speeds work up. For level 3 only the used part plus a small margin is reserved.
- Roles (the owner, 30.11.2026): `RAM:` is the user's scratch disk (lost at restart); `RAD:` is protected for the system, documents and ENVARC:. A user may copy a file to `RAD:` for a while and take it back.
- Lock labels apply. Without a hardware key store, files labelled Private are not kept in `RAD:` unless it is encrypted with a passphrase.
- Boot from it, as on the Amiga, for quick tests of images.

## Level 3 as built (3 December 2026)

- **Where:** a window of up to 64 MiB at the same address on every boot of the same PC: the top of the RAM below 1 GiB, minus 32 MiB left for what a boot loader puts at the top of RAM. Between restarts it is ordinary free memory; only the part the files need is taken, and only at the restart (the owner's rule: only the used part is reserved).
- **At the restart** (Neo menu *Restart*, Neo DOS `RESTART`, Ctrl+Alt+Del, Shift+Alt+Alt): just before the warm reset Fortress writes each file of `RAD:` there (name, time, bytes and the file's own CRC-32), then a header (`NEORAD3`, version, number of files, length, CRC-32 of the whole), flushes the caches (`WBINVD`) and says `RAD: kept 2 files (9 bytes) for the restart.` It never waits for a lock: if `RAD:` or memory is busy it says so and restarts anyway.
- **At the next boot,** before the frame allocator hands out anything, the window is checked; a copy is set aside, put back into `RAD:` with each file's checksum checked, the mark is wiped (a later power cycle that keeps memory does not bring old files back), and the memory is given back: `RAD: came back after the restart: 2 files, 9 bytes.`
- **Honest messages:** a damaged copy (`...is damaged (checksum), so RAD: starts empty.`), damaged files left out one by one, a copy under the boot loader's data, files that did not fit.
- **Not yet:** ARM (no restart there yet); the jump back to the kernel's entry without the firmware came on 10 December 2026 (see *Warm restart* below); Private files, booting a kernel image from `RAD:` (for quick tests of images).
- **`ENVARC:` on `RAD:`:** on a PC with no Neo disk yet, DH0: is in memory; then every `SETENV SAVE` is kept in `RAD:envarc/` too (and `UNSETENV SAVE` takes it out there too). At start Neo DOS puts them back into `DH0:envarc/` before ENV: is loaded (`ENVARC: 2 settings came back from RAD: (kept over the restart)`), and the boot screen takes its look from them. So the look, the tour and other settings last over a restart (not over switching off) on the ISO.
- **Boot from `RAD:`:** if `RAD:` holds `s/startup-sequence`, Neo DOS runs it at start, after DH0:'s (`Running RAD:s/startup-sequence`), as an Amiga booted from a recoverable RAD:.
- Code: `fortress/src/radkeep.rs`; frame allocator `claim` and `release`; `SpinLock::try_lock`; Neo DOS `envarc_on_rad`, `envarc_from_rad`.

## Warm restart (kexec) and RAD: on the disk (10 December 2026, step 616)

The owner's WRX80 (registered ECC memory) clears memory on every firmware reset, so level 3 brought nothing back there (S-154 test). Two answers, both built:

| Way | What happens | When it keeps RAD: |
| --- | --- | --- |
| **Warm restart** (default on x86_64) | Neo does not ask the BIOS to restart. It writes `RAD:` into its window as before, then stops the other processors (INIT), the devices' DMA (bus master off, not bridges or the graphics card), the timer and every interrupt line, puts its own `.data` back as the boot loader left it (a clean copy made by `boot.S` at boot) and enters its own entry as GRUB does, with a Multiboot2 block it wrote for itself: the same memory map, boot image, screen and ACPI root, and `neo.warm=N` on the command line. The firmware never runs, so it cannot clear memory. Every driver resets its device at boot (xHCI, HD audio, NVMe, virtio) | always, if the jump works on that PC |
| **RAD: on DH0:** (level 2, first slice) | when DH0: is a Neo disk (not in memory), Neo DOS writes every file of `RAD:` to `DH0:radkeep/` when it ends (Shut down, Restart) and puts them back at the next start if `RAD:` came back empty; the copy is then removed | after a proper shut down or restart; **switching the power off without shutting down always loses RAD:** |

- The log says which way was taken: `Restart: warm, without the BIOS (kexec): Neo jumps back into itself...`, then after it `Warm start: Neo jumped back into itself without the BIOS (kexec); memory was kept.` and `Command line: ... neo.warm=1`. When the jump cannot be made safely the line is `Restart: no warm jump (<why>); through the BIOS instead.`
- Through the BIOS always: the hard reset (left Shift + right Shift + Esc), Neo DOS `RESTART FULL` (or `RESTART BIOS`), the Neo menu's new item **Restart (BIOS)** (Neo menu and the Neo pull-down menu, under Restart), the boot self-test's restart, and the new GRUB entry **restart through the BIOS (if the warm restart freezes)**, which adds `neo.restart=bios`.
- Not jumped (falls back to the BIOS, with the reason): not on the first processor, the PCI list busy, the local APIC in x2APIC mode with other processors running.
- Today DH0: is a Neo disk only in a virtual machine (virtio) or on a blank NVMe disk; on the owner's PC the disk way waits for USB writes (steps 526 to 531). Files larger than 256 KiB are not written to the disk yet (the message says so).
- ARM: no restart yet (switches off), so no warm jump either; the menu item and `RESTART FULL` do the same as Restart there.
- Tested in QEMU: BIOS (PVH) and UEFI (the ISO, GRUB, OVMF, GOP 1920x1080), four processors, USB keyboard and tablet, HD audio, two warm restarts in a row; RAD:, the desk and every device came back. A real PC is the owner's test (REAL-PC-TEST 4ai).
- Inspired by: kexec (Linux 2.6.13, 2005); the Amiga's warm reset that kept the recoverable RAD: (AmigaOS 1.3, 1988); Windows 8 "fast startup" (2012) for the disk copy at shut down.
- Code: `fortress/src/arch/x86_64/warm.rs`, `warm_jump` in `boot.S`, `.kexec` in `linker.ld`; `apic::quiet_for_jump`, `apic::init_others`, `pci::stop_dma`; Neo DOS `rad_to_disk`, `rad_from_disk`.

## New direction: the state save on disk is the main way, RAD: is an experiment (12 December 2026)

After the S-164 test the owner decided: *"Three fingers stay, but they are also a soft reset of the OS with a state save. I am pleasantly surprised how fast it is, it feels almost like the RAD: disk."* Both changes are nearly as useful, safer to build, and keep the way of working.

| What | How | Step |
| --- | --- | --- |
| **Restart and the three-finger salute save the state** | Both do the same: first a **request to save the state** (`ENV:` into `ENVARC:`, open programs and documents to `DH0:state/`); only when the save **answers that it succeeded** comes the OS reset (the warm restart, not the whole PC). Everything comes back at the next start. If the save fails, Neo asks instead of restarting. The salute (Ctrl+Alt+Del, Shift+Alt+Alt) is held about 2 seconds, so it never fires by accident | 697 |
| **A snapshot every 5 minutes** | *If the power goes out, you are 5 minutes back where you left off.* Two snapshots in turn, each with a checksum | 698 |
| **RAD: in memory becomes an experiment** | an option in **Advanced Prefs**, not the main mechanism; the warm restart (616) stays as it is | 699 |
| **The hard reset (full PC reset through the BIOS)** | the bail-out for a frozen PC, no save: left Shift + right Shift + Esc, and a hidden option in **Advanced Prefs** (no longer in the Neo menu) | 697, 699 |

Switching the power off without the state save still loses what was not saved since the last snapshot. Full description in [ROADMAP-1.0.md](ROADMAP-1.0.md), group 3.

**Built (12 December 2026):** the salute held 2 s, the save request first and the OS reset after it, the snapshot every 5 minutes with two slots, `STATE`; tested in QEMU, real PC in [REAL-PC-TEST.md](REAL-PC-TEST.md) 4as.

## Test

A CI boot test that writes to `RAD:`, restarts through Fortress, and reads the content back, in QEMU with BIOS and with UEFI. **Done for BIOS (PVH) boots** in `scripts/test-boot-x86_64.sh`: two files to `RAD:`, `RESTART`, both come back; one deleted (into RAD:'s Bin), `RESTART` again, the file and the Bin come back. UEFI follows with the ISO test.

## Concept hardware (separate)

> A `RAD:` that survives power loss (a fourth level, with an ultracapacitor or battery and a boot ROM) belongs to the concept computers only (concept hardware, not needed; [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)).
