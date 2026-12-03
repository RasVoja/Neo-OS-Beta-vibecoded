# RAD: in the base version

**English** · [Srpski](RAD.sr.md) · Plan, 27 November 2026

`RAD:` is the fast disk in memory that keeps its contents across a restart (the "Worktable" in Easy mode). The owner decided it belongs in the **base Lite version**, not in concept art. This page splits it into levels that software can deliver on an ordinary x86_64 PC or ARM board.

| Level | What | Needs | State |
| --- | --- | --- | --- |
| 1 | `RAM:` and `RAD:` as memory-backed volumes in Neo DOS and Cabinet; every block has a checksum, a damaged volume is not mounted and a message explains why | the memory-backed block service, the file system service | **done** (30.11.2026: in the kernel's memory, a CRC-32 per file, each up to 64 MiB for now; `AVAIL RAM:`/`RAD:`, `MEM`) |
| 2 | "Save RAD: at shutdown": the contents are written to disk (compressed) and come back at next start | a writable storage driver (NVMe or AHCI), which does not exist yet | blocked |
| 3 | **Survives a restart that Neo starts itself** (restart after an update, "Restart" in the menu): Fortress keeps a reserved region, jumps back to its entry point without the firmware resetting memory, finds the region by a header and checks it | a reserved region from the memory map, a restart path that re-initialises devices (xHCI and others), a test in QEMU | to do |

**What a plain PC cannot promise:** a hardware reset or a power cycle may clear memory, or may not; the firmware decides. So level 3 is promised only for restarts that Neo itself performs. Everything else falls back to level 2, or to an honest message.

## Settings

- Size: a share of memory, adjustable. A suggestion is one eighth of RAM by default (4 GB on a 32 GB PC, 1 GB on an 8 GB Raspberry Pi 5); only the files it holds use memory.
- Dynamic (the owner, 30.11.2026): both `RAM:` and `RAD:` grow and shrink with their files and are taken from free RAM; the limit is a setting in ENV: (`SETENV SAVE rad-max 1/8`). Meter and `MEM` show it as used, as older Windows showed its cache, but it speeds work up. For level 3 only the used part plus a small margin is reserved.
- Roles (the owner, 30.11.2026): `RAM:` is the user's scratch disk (lost at restart); `RAD:` is protected for the system, documents and ENVARC:. A user may copy a file to `RAD:` for a while and take it back.
- Lock labels apply. Without a hardware key store, files labelled Private are not kept in `RAD:` unless it is encrypted with a passphrase.
- Boot from it, as on the Amiga, for quick tests of images.

## Test

A CI boot test that writes to `RAD:`, restarts through Fortress, and reads the content back, in QEMU with BIOS and with UEFI.

## Concept hardware (separate)

> A `RAD:` that survives power loss (a fourth level, with an ultracapacitor or battery and a boot ROM) belongs to the concept computers only (concept hardware, not needed; [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)).
