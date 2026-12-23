# Intelligent Crunch: system and user compression

**English** · [Srpski](CRUNCH.sr.md) · Plan, 3 December 2026. Everything on this page is **[lite]**. The owner approved steps 508, 509 and 1054 to 1058 on 3 December 2026; no code yet.

Inspired by: V.42bis (ITU-T, modems, 1989); Stacker (Stac Electronics, MS-DOS, 1990) and DoubleSpace (Microsoft, MS-DOS 6.0, 1993); zstd in Btrfs (Linux 4.14, 2017); CompactOS and `compact /exe:lzx` (Windows 10, 2015); the 7-Zip BCJ2 filter (Igor Pavlov, 2001+); JPEG XL lossless JPEG transcoding (2021); Turbo Imploder and PowerPacker (Amiga, late 1980s, decrunch with flashing colours); XPK libraries (Amiga, early 1990s, system-wide modular compressors); Shrinkler (Amiga demoscene, 2014). Existing Neo rule (2026-11-04): **no crunching of individual EXE files** in the system, because it breaks shared memory and signing.

Serbian angle: the Serbian UI calls the mode "Sabij" (EN "Crunch"); Dijana reports "I saved you 3.2 GB this month"; a nod to the Galaksija and its cassette deck, where every byte mattered; easter egg `CRUNCH /GALAKSIJA` shows how many cassettes your disk would need.

## How it works (short)

| Layer | What | Algorithm | Who decides |
|---|---|---|---|
| System (read-only image) | kernel, programs, libraries | EROFS/SquashFS, LZMA2 + x86/ARM BCJ filter, or zstd | OS, always |
| Backups (Time Machine "Vremeplov") | copies, versions | zstd -19 --long + deduplication | OS, always |
| Installs (neopak) | program packages | xz + BCJ, signed after compression | OS, always |
| Program data | ENV:, logs, cache, databases | zstd level 1-3 (LZ4 for hot data) | OS, when it pays off (trial compression) |
| User files | documents, WAV, BMP, CSV... | zstd, chosen level | **user** ("Crunch"), only where it makes sense |
| Going out | USB, network, mail | uncompressed | user may choose "send crunched" |

The OS compresses everything it writes itself (system, backups, installs, program data). Before compressing it takes a 64 KB sample: if the gain is under 5%, the file is marked incompressible and left alone. The user gets "Crunch" for their own files, but only for extensions where it makes sense. Everything that leaves the machine (USB, network) goes out uncompressed unless the user chooses otherwise.

## Architecture: crunch.library (homage to Amiga XPK)

| Part | Amiga model | Neo solution |
|---|---|---|
| Master library | xpkmaster.library | `crunch.library` (Rust service, one API for every program) |
| Four-letter sublibraries | xpkNUKE, xpkSQSH, xpkIMPL... | `ZSTD`, `LZ4F`, `LZMX` (LZMA2+BCJ x86/ARM), `FLAC`, `JXLT` (JPEG XL lossless), `BROT` (Brotli for web), `SHRK` (Shrinkler, transfer only) |
| Choice by file type | (manual) | `ENV:crunch/types`: text and logs → ZSTD, EXE/ELF → LZMX, WAV → FLAC, JPG → JXLT (manual only), hot data → LZ4F, already compressed → none |
| Mode 0-100 | XPK "mode" (speed vs ratio) | same 0-100 number, mapped to the algorithm level |
| Old format detection | XFD (xfdmaster.library) | `uncrunch` reads Imploder, PowerPacker, XPK, Shrinkler, ZIP, GZ, 7Z, ZST (decompress only) |
| Transparent on disk | XFH handler | the Neo FS layer uses the same library (step 508) |
| Settings | XPK prefs | `ENV:crunch` + a Settings panel and File > Crunch |
| Security | (did not exist) | signed sublibraries, memory-safe decoders (Rust), isolated service |

Programs do not need to know compression themselves: they call `crunch.library` and get every method, as on the Amiga, where every XPK-aware program instantly gained each new packer. A new method is just a new signed sublibrary. The same code serves the file system for transparent compression, Vremeplov for backups and the user for manual "Crunch". For old Amiga files `uncrunch` works like XFD, so a disk full of Imploder programs opens directly.

## Extensions

| Crunched (makes sense) | Not crunched (already compressed) |
|---|---|
| TXT, LOG, CSV, JSON, XML, SVG, HTML, MD | JPG, PNG, GIF, WEBP, AVIF, HEIC |
| BMP, uncompressed TIFF, PSD, RAW (some) | MP3, AAC, OGG, OPUS, FLAC |
| WAV, AIFF | MP4, MKV, MOV, WEBM |
| EXE, DLL, ELF, SO (file-system layer only, not UPX) | ZIP, 7Z, RAR, GZ, XZ, ZST |
| ISO, IMG, VHD, databases (SQLite) | DOCX, XLSX, PPTX, ODT, EPUB, JAR, APK (ZIP inside) |

The left column compresses well (text, raw images and sound, executables and disk images). The right column is already compressed, including Office and ODF documents that are ZIP inside; "Crunch" is not offered for them.

## Steps 508, 509 and 1054 to 1058 (approved 3 December 2026)

| Step | What | Estimate |
|---|---|---|
| 508 | `crunch.library` + ZSTD/LZ4F/LZMX sublibraries, mode 0-100, and a Neo FS layer (like XFH): transparent per-block compression, trial compression and an "incompressible" flag | ~2.5 pm |
| 509 | Data classes: system (LZMA2+BCJ or zstd), Vremeplov (zstd --long + dedup), neopak (xz+BCJ), program data (zstd 1-3) | ~1.5 pm |
| 1054 | User "Crunch / Uncrunch": right click, icon on the Bar, pull-down menu item (File > Crunch), Info window shows savings, extension list in ENV: | ~1.5 pm |
| 1055 | Uncompressed going out: copying to USB, network and mail decompresses; option "Send crunched (.zst / .7z)" | ~1 pm |
| 1056 | EXE/ELF policy: BCJ filter in the file-system layer for system and neopak; for moving a single program, manual `SHRK` (Shrinkler) or UPX, off by default, with a warning | ~1 pm |
| 1057 | Neo DOS: `CRUNCH` (METHOD=ZSTD MODE=80), `UNCRUNCH` (XFD-style), `CRUNCH INFO`; Dijana monthly report; docs SR+EN, tests, demo HTML and video plan | ~1 pm |
| 1057a | Retro "Imploder" touch (optional): while Crunch runs, the screen border flashes colours like an Amiga decrunch; off by default | within 1057 |
| 1058 | Smart for already-compressed (optional, user only): JPG through JPEG XL lossless (~20% smaller, bit-exact restore), WAV to FLAC; export restores the original | ~1.5 pm |

About 10 person-months in total (estimate). Every step follows the new-feature rule: icon or Start menu entry plus a pull-down menu item, docs SR+EN, "Inspired by", demo plan.

## Answer: is there anything better than ZIP maximum for EXE files?

Measured in the cloud container on 2026-12-03 on five Linux x86-64 programs (git, python3.12, zstd, xz, bash; 14.7 MB total), single thread. Decompression speeds include process startup, so they are lower than real ones.

| Compressor | Size vs original | vs ZIP max | Decompression | In a file system? |
|---|---|---|---|---|
| ZIP -9 (Deflate) | 41.2% | baseline | ~130 MB/s | no (NTFS LZNT1 is similar) |
| LZ4 -9 | 48.2% | +17% larger | ~880 MB/s | yes (EROFS, ZFS) |
| zstd -19 --long | 34.7% | **-16%** | ~400 MB/s (really 1+ GB/s) | **yes** (Btrfs, ZFS, EROFS, SquashFS) |
| xz -9e (LZMA2) | 32.4% | -21% | ~58 MB/s | yes, read-only only (SquashFS, EROFS) |
| xz + x86 BCJ filter | 30.3% | **-26%** | ~59 MB/s | **yes, read-only** (SquashFS xz+BCJ, EROFS) |
| 7-Zip -mx9 | 32.3% | -22% | ~49 MB/s | no (archive) |
| UPX --best --lzma (python3.12 only) | 25.6% | -27% (vs ZIP of the same file; xz+BCJ on the same file 24.9%) | fast, but on every launch | no, rewrites the EXE itself |
| kkrunchy / Crinkler (demoscene) | best for 4-64 KB | not measured | slow packing | no, Windows only, antivirus false alarms |
| PAQ8 / ZPAQ / cmix | ~-40-50% | not measured | ~1 MB/s or slower | no, too slow |

Yes, there is one. For executables the real gain comes from **LZMA2 with a BCJ filter** (7-Zip, xz `--x86`, `--arm64`): the filter turns relative jump addresses into absolute ones so they repeat, and here it was 26% smaller than ZIP maximum. It works in a file system, but only for a read-only layer (SquashFS, EROFS), which is exactly our system layer. For files that change, the best choice is **zstd** (16% better than ZIP and 3-8 times faster to decompress), since Btrfs and ZFS already use it. **UPX** gives similar savings (on the same file xz+BCJ was even slightly better), but I do not recommend it for the system: the EXE is unpacked into RAM on every launch, shared memory between processes is lost, signing breaks and antivirus tools often flag it. So it stays only as a manual "for transfer" option (step 1056). PAQ/cmix compress the most, but are far too slow for anything except archives.
