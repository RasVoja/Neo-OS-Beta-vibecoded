# What Neo can learn from LumaOS and LiberNT

Research of 30 December 2026. Both repositories (latest commit the same day) and their documentation were read. Proposals L1-L10 were adopted on 30 December 2026 (*"Yes, agreed, write it in and close"*) as steps 1442 to 1451 in [ROADMAP-1.0.md](ROADMAP-1.0.md).

Sources:
- LumaOS: https://github.com/SimplyLuma/luma (README, LICENSE.md, docs/decisions ADR-052 to 065, docs/borrow, docs/hop, docs/translation.md, docs/design/context-menu-contract.md)
- LiberNT: https://github.com/LiberNT/LiberNT (README, AGENTS.md, CREDITS.md, docs/, subsystems/)

## 1. In short

| | LumaOS | LiberNT |
|---|---|---|
| What it is | Fedora + GNOME (Mutter/Shell with ~400 patches), its own apps, desktop + phone | A ReactOS fork, a free NT system aiming at Windows 11 compatibility |
| Architectures | x86_64 (beta installer), ARM64 and phones in progress | amd64, arm64, riscv64, i386 (+ PowerPC) |
| State | Beta, build 20261008.8 | Pre-release, "only in a VM or on spare hardware" |
| Code licence | Apache-2.0 (its own code) | GPL-3.0 overall, inherited files mostly GPL-2.0-or-later |
| Docs/media licence | CC-BY-4.0 docs, CC-BY-SA-4.0 media | Logo and branding: all rights reserved; a modified build needs another name |
| Compatible with Neo (GPLv3) | Yes, Apache-2.0 code may go into GPLv3 (one way), with NOTICE | Yes, GPL-2.0-or-later and GPL-3.0 are compatible; the name/logo are not |

## 2. LumaOS: what is useful

| # | Idea in Luma | Source | How it looks in Neo |
|---|---|---|---|
| a | A window hidden from capture (a password, recorder controls, a teleprompter stay on screen, not in the recording) | ADR-053 | With GRAB/RECORD and Win+Shift+P/R: "Don't record this window" (1442) |
| b | A Mod is a sealed bundle: everything it changes is declared, removal is exact, nothing left scattered | ADR-064 | Treasury, generations (NixOS steps), LIBS:/DEVS: modularity (1445) |
| c | One menu for the whole system (right-click, window menu, dock, text) from one contract | design/context-menu-contract.md | neo-ui.library + the general GUI principle (1443) |
| d | "Continue": windows, order and unsaved text follow you to your other device | ADR-055 | Extends steps 697-699 (state saving), LAN only (1449) |
| e | A shared clipboard between your own devices, one copy, expires after 2 min, secrets never sent | ADR-062 | LAN only, no cloud account (1446) |
| f | Keyboard and mouse across computers (Glide), on libei / reis (Rust, MIT) | ADR-063 | A Rust library fits Neo services (1450) |
| g | Borrow a window: a program runs on one computer, its window on another | docs/borrow | With VNC/RDP (786) and Window to my Neo (355) |
| h | Battery saving: background programs get less when they are covered | src/luma-energy | With the per-program budget (Sculpt) (1447) |
| i | Programs survive a change of desktop | src/luma-hold | Look changes without closing programs |
| j | Decisions (ADR) with "user problem" and "revisit trigger" | docs/decisions | A format for Neo decisions |

Not for Neo:
- The Ari assistant offers ChatGPT and OpenRouter: against the "no cloud AI" rule. Only the local model (Qwen) matches the Neo assistant (668-672).
- Connect Sync goes through a Luma account and relay servers (Hub): Neo never asks for an online account.
- The Fedora/GNOME base and Qualcomm kernel branches for phones: a different architecture from Neo.
- Android through Waydroid: Neo already plans that (Android room).

## 3. LiberNT instead of ReactOS in the box (step 1032, now 1451)

| Question | Finding |
|---|---|
| What it adds over ReactOS | 64-bit first, UEFI (runs well in QEMU/KVM with OVMF), new NTFS, new memory and cache manager, USB xHCI, WDDM graphics + Mesa, DXGI/D3D9-12/Vulkan, WoW64 (32-bit programs on 64-bit), FEX for x86 programs on ARM, a Linux subsystem (lxcore, like WSL1) |
| How much Windows compatibility | Uncertain and limited: the project publishes no list of programs that work; the user side (DLLs) is still mostly shared with ReactOS and Wine (media/doc/WINESYNC.txt). Pre-release, "VM only" warning |
| Maturity | ~2.8k stars, a small team (4-6 maintainers), ReactOS history (~109,000 commits) |
| Licence | GPL-3.0 / GPL-2.0-or-later: fine as a guest and the code may be studied; the LiberNT name and logo may not be changed or put on a modified build |
| Interesting for Neo ARM | Raspberry Pi 5 drivers: RP1 Ethernet, CYW43455 Wi-Fi, VideoCore (GPL, Neo may learn from them while respecting the licence) |
| Recommendation | LiberNT as a second guest in the NT box: "ReactOS (classic, 32-bit)" and "LiberNT (64-bit, experimental)". For real Windows programs the main path stays Wine/Proton in the Linux box, as it is far more compatible than both |

### Two Windows guests and Wine: pros and cons

| | ReactOS box | LiberNT box | Wine in the Linux box |
|---|---|---|---|
| What it is | A free NT clone, aiming at Windows XP/2003 (today also parts of Vista/7) | A ReactOS fork aiming at NT10/Windows 11 | A layer that translates Windows calls to Linux, with no Windows kernel |
| Pros | Mature and more stable than LiberNT, 32-bit, good for old programs and games from 1995-2005, small (runs in 256 MB RAM), a long community history (since 1998) | 64-bit first, UEFI (easy in QEMU/KVM with OVMF), WoW64 for 32-bit programs, D3D9-12 and Vulkan, new NTFS and USB xHCI, ARM64 with FEX for x86 programs, closer to today's drivers | By far the widest compatibility with programs and games (Proton for Steam), runs in a window on the Neo desk, no whole second OS, quick start |
| Cons | Weak for new programs (64-bit, newer .NET, DirectX 10+), an old driver model, less stable on real hardware | Pre-release ("VM only"), no published list of programs that work, a small team, user-side DLLs still mostly the same as ReactOS | Not real Windows: no Windows drivers or kernel services, some protected programs (anti-cheat, DRM) do not run |
| When Neo picks it | An old 32-bit program that does not run in Wine | A program that needs a 64-bit NT environment or an NT driver, and for trying Windows 11 compatibility | Always first, for every `.exe` |
| Licence | GPL-2.0-or-later (mostly) | GPL-3.0, inherited GPL-2.0-or-later; name and logo protected | LGPL-2.1-or-later |

The *Run Windows program* button (1451) tries in order: Wine → ReactOS (old 32-bit) → LiberNT (64-bit), and remembers what worked for that program.

Good practices from LiberNT: every program has `/selftest` (exit code = number of failures), strict clean-room rules, an honest AI rule (a PR says what AI wrote and how it was tested).

## 4. Serbian angle

- LiberNT inherits few Serbian translations from ReactOS (about 9 .rc files with LANG_SERBIAN, only 2 sr-SP). Through the upstream rule (787-788) Neo can send Serbian (Cyrillic and Latin) to LiberNT and ReactOS, and use it itself in the NT box (1448).
- Luma translates with gettext, today only pl and pt_BR: a Serbian translation for Luma is the same work and good promotion.
- Menu name: "NT box" / "NT kutija", with the Serbian description "Prozori od juče i od sutra" (Windows from yesterday and tomorrow).

## 5. Adopted steps (1442 to 1451)

| Step | What | Version | About |
|---|---|---|---|
| 1442 (L1) | "Don't record this window" in GRAB/RECORD + in the window menu | 1.0 | 1.5 pm |
| 1443 (L3) | One menu contract in neo-ui.library (all menus the same) | 1.0 | 2 pm |
| 1444 (L8) | `/SELFTEST` for Neo programs, results in the Tester's desk (691) | 1.0 | 1.5 pm |
| 1445 (L2) | Sealed packages in the Treasury: effect manifest, exact removal, "what this package changes" | 1.1 | 4 pm |
| 1446 (L5) | Shared clipboard between your own Neo devices, expires after 2 min, secrets never | 1.1 | 2.5 pm |
| 1447 (L7) | Background saving for laptops (with the per-program budget) | 1.1 | 2 pm |
| 1448 (L10) | Serbian translation upstream: LiberNT/ReactOS and Luma | 1.1 | 3 pm |
| 1449 (L4) | Continue on your other Neo (LAN, no account) | 1.2 | 5 pm |
| 1450 (L6) | One mouse and keyboard for several computers (reis, Rust) | 1.2 | 4 pm |
| 1451 (L9) | NT box: ReactOS + LiberNT as two guests, menu choice, Wine recommended for programs | 1.2 (extends 1032) | +1.5 pm on 1032 |

End user and customisation (standing rule): 1442 and 1446 get a switch in Prefs; 1445 shows in plain words what a package changes; 1451 offers one button, "Run Windows program", that picks Wine or the NT box by itself.
