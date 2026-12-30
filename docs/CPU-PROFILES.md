# CPU profiles: the FPU and the MMU

**English** · [Srpski](CPU-PROFILES.sr.md) · Plan and first step, 3 December 2026 (MID priority)

Neo Boing Platinum OS runs on ordinary x86_64 PCs. It should use what a newer processor can do (the AVX2 vector unit of a Zen 2, the PCID of an Intel 10th generation) and still run on the minimum, an Athlon 64 X2 or Core 2. This page splits that into three **profiles**. Each feature says whether NBPOS uses it, how it is detected with CPUID, and what happens when the processor does not have it. **A missing feature is never a crash: NBPOS falls back to the older way.**

## What is done (step 495)

At every start Fortress reads CPUID and writes three lines to the boot log:

```
CPU profile: Base AMD64 (x86-64-v1) on AuthenticAMD.
CPU FPU: x87 yes, MMX yes, SSE2 yes, SSE3 yes, SSSE3 no, ... AVX2 no, FMA3 no, F16C no, ...
CPU MMU: NX yes, global pages yes, PAT yes, 1 GB pages no, PCID no, ... ; 48-bit virtual, 40-bit physical addresses.
```

`PROFILE` in Neo DOS (also `CPUID` or `FEATURES`) shows these lines, the extras (SSE4a, CMPXCHG16B, LZCNT, MOVBE, XSAVE, 3DNow!, CLFLUSHOPT, FSGSBASE, RDRAND), virtualisation (AMD-V, VT-x, SME, SEV, and whether Neo itself runs in a virtual machine), and for each of the next steps either *ready* or *not here* with its fallback. This step only reads and reports; nothing is switched on, so no processor can fail here. Kernel call 28 with `which = 6` (`HW_PROFILE`) gives the text.

Today Fortress does its floating point in software (the Rust `x86_64-unknown-none` target); the FPU and vector registers are not yet switched on. That is the first thing step 496 changes.

## The three profiles

The profiles follow the x86-64 micro-architecture levels that GCC, LLVM and glibc agreed on in 2020. Each profile needs everything of the one below.

| Profile | Level | Example processors | FPU and vector unit | MMU and protection (when present) |
| --- | --- | --- | --- | --- |
| **Base AMD64** (minimum) | x86-64-v1 | Athlon 64 X2, Core 2, any 64-bit PC | x87, MMX, SSE, SSE2 | NX, global pages, PAT, 2 MB pages |
| **Middle** | x86-64-v2 | Phenom II, Bulldozer, Nehalem to Ivy Bridge | + SSE3, SSSE3, SSE4.1, SSE4.2, POPCNT, CMPXCHG16B | + 1 GB pages (AMD since 2007), PCID (Intel since Westmere) |
| **Zen 2 / Intel 10th gen class** (optimal) | x86-64-v3 | Ryzen 3000, Threadripper 3000 / PRO 3000WX, Core i3/i5/i7/i9 10th gen | + AVX, AVX2, FMA3, F16C, BMI1, BMI2, LZCNT, MOVBE, XSAVE | + SMEP, SMAP (UMIP on Zen 2 and Ice Lake); PCID and INVPCID only on Intel |

The same as plain text:
- Base AMD64 is the minimum: x87, MMX, SSE and SSE2 for numbers; NX, global pages, PAT and 2 MB pages for memory. Everything in NBPOS must work with only this.
- Middle adds SSE3 to SSE4.2, POPCNT and CMPXCHG16B; often 1 GB pages, and PCID on Intel.
- Zen 2 / Intel 10th gen class adds AVX, AVX2, FMA3, F16C, BMI and MOVBE, and SMEP, SMAP and UMIP. PCID is there only on the Intel side: Zen 2 has none.
- AVX-512 (Ice Lake, the mobile 10th generation, and Zen 4) is noted as an extra on top, never needed.

## Each feature: CPUID, use in NBPOS, fallback

| Feature | CPUID bit | Base | Zen 2 | Intel 10th | Use in NBPOS | Fallback |
| --- | --- | --- | --- | --- | --- | --- |
| SSE2 + FXSAVE | 1:EDX 26, 24 | yes | yes | yes | step 496: hardware floating point for every program | none needed (every AMD64 has it) |
| NX (no-execute) | 8000_0001:EDX 20 | almost all | yes | yes | step 497: data and stacks of programs cannot run as code | pages stay executable, as today |
| Global pages (PGE) | 1:EDX 13 | yes | yes | yes | step 498: kernel pages stay in the TLB across a switch | the TLB is flushed for the kernel too |
| PCID | 1:ECX 17 | no | **no** | yes | step 499: each process keeps its own TLB entries | a full TLB flush on each switch |
| INVPCID | 7:EBX 10 | no | **no** | yes | step 499: drop one process's TLB entries | reload CR3 |
| SMEP, SMAP | 7:EBX 7, 20 | no | yes | yes | step 500: the kernel never runs or touches program memory by mistake | page bits alone protect the kernel |
| UMIP | 7:ECX 2 | no | yes | Ice Lake yes, Comet Lake no | step 500: programs cannot read the GDT/IDT addresses | none (only a small hardening) |
| 1 GB pages | 8000_0001:EDX 26 | no (Athlon 64) | yes | yes | step 501: the kernel's map of all memory in 1 GB pieces | 2 MB pages, as today |
| XSAVE + AVX/AVX2 | 1:ECX 26, 28; 7:EBX 5 | no | yes | yes | step 502: save the 256-bit registers per thread; vector library picks AVX2 | SSE2 code paths |
| FMA3 | 1:ECX 12 | no | yes | yes | step 502: one rounding for multiply-add in graphics and sound | a multiply and an add |
| F16C | 1:ECX 29 | no | yes | yes | step 502: half-precision pictures and AI models | conversion in software |
| AVX gather | (AVX2) | no | slow | slowed by Downfall fix | not used: plain loads are as fast | plain loads |
| 3DNow! | 8000_0001:EDX 31 | Athlon 64 only | **no** | no | never used | not needed |

The same as plain text:
- Step 496 turns on SSE2 for everyone (every AMD64 has it), so hardware floating point replaces the software one.
- Step 497 turns on NX when CPUID says so; without it pages stay executable, as today.
- Step 498 keeps kernel pages in the TLB with global pages.
- Step 499 uses PCID and INVPCID on Intel 10th gen; Zen 2 and older keep the full TLB flush.
- Step 500 turns on SMEP, SMAP and UMIP where present.
- Step 501 maps memory with 1 GB pages where present, otherwise 2 MB, as today.
- Step 502 saves AVX registers with XSAVE and lets the vector library pick AVX2 and FMA3; older processors get SSE2 paths.
- Gather and 3DNow! are not used.

## The next steps (496 to 503)

| Step | What | Needs | About |
| --- | --- | --- | --- |
| 495 | CPUID profiles in the boot log, `PROFILE` in Neo DOS | nothing | done |
| 496 | SSE2 on: CR4.OSFXSR and OSXMMEXCPT, FXSAVE/FXRSTOR per thread (lazy, only threads that used it), programs built with SSE2 | the scheduler | 0.3 pm |
| 497 | NX on (EFER.NXE, also on every other processor): program data, stacks, heaps and device pages get the no-execute bit **First part coded (17 December 2026), REAL-PC-TEST 4by.** | CPUID 8000_0001 | 0.2 pm |
| 498 | Global kernel pages (CR4.PGE, G bit on kernel entries) **First part coded (17 December 2026), REAL-PC-TEST 4by.** | CPUID 1 | 0.1 pm |
| 499 | PCID (CR4.PCIDE, an ID per address space, a CR3 switch without a flush), INVPCID where present | Intel; Zen 3 or newer on AMD | 0.4 pm |
| 500 | SMEP, SMAP (STAC/CLAC around every copy from or to a program) and UMIP **First part coded (17 December 2026), REAL-PC-TEST 4by.** | CPUID 7 | 0.4 pm |
| 501 | 1 GB pages for the kernel's identity map **First part coded (17 December 2026), REAL-PC-TEST 4by.** | CPUID 8000_0001 | 0.1 pm |
| 502 | XSAVE/XRSTOR with XCR0 for AVX state; `neo-vec`, a small vector library for blitting, mixing and scaling, with SSE2 and AVX2+FMA3 versions chosen at start | 496 | 0.8 pm |
| 503 | The profile in About and Settings › This computer, and in the level detection of [REQUIREMENTS](REQUIREMENTS.md) (steps 400 to 411); `SETENV SAVE cpu-profile base` forces a lower profile for tests **First part coded (17 December 2026), REAL-PC-TEST 4by.** | 495 | 0.2 pm |

About 2.5 pm for steps 496 to 503. Each step has a CI test in QEMU twice: with the default processor (Base) and with `-cpu max` (all features), so both the feature and its fallback are tested.

## What we can expect: speed and use

These are estimates from known measurements on other systems, not our own measurements. `BENCH` will measure them when the steps are switched on.

| Optimisation | Where it helps | Expected |
| --- | --- | --- |
| SSE2 instead of software floating point (every PC) | graphics, sound, Calculator, picture scaling | 5 to 20 times on the floating point itself, 2 to 4 times on whole functions |
| AVX2 + FMA3 (Zen 2 / Intel 10th) | the same functions, over SSE2 | another 1.3 to 2 times |
| Global pages | process switches, messages between services | 5 to 15% on messages |
| PCID (Intel only) | the same | another 10 to 30% on messages, a few % overall |
| 1 GB pages | the kernel's memory map | 1 to 3% |
| NX, SMEP, SMAP, UMIP | protection from attacks and mistakes | no speed; SMAP costs 0 to 2% |

The same as plain text:
- The biggest gain is hardware floating point (SSE2), which every AMD64 PC has, the minimum too.
- AVX2 and FMA3 give another 1.3 to 2 times only on Zen 2 and Intel 10th gen, with SSE2 as the fallback.
- The MMU steps make the microkernel's messages and switches 5 to 15% faster; PCID helps only on Intel.
- NX, SMEP and SMAP are about safety, not speed.
- On the whole desk in everyday use, expect about 5 to 15%; graphics and sound paths gain far more.

## What was checked

The owner sent four screenshots of another AI's answers as examples. They are not a source of truth; each claim was checked before use.

| Claim | Verdict | Source |
| --- | --- | --- |
| Zen 2 has native 256-bit floating point and two FMA pipes | confirmed | AMD Zen 2 (Hot Chips 2019), Chips and Cheese |
| Zen 2 has AVX2, FMA3, F16C, SMEP, SMAP, 1 GB pages | confirmed | CPUID dump of a Ryzen 5 3600X (raw-cpuid test data) |
| Zen 2 has PCID | **wrong**: no PCID and no INVPCID on Zen 2; AMD added them in Zen 3 | the same CPUID dump |
| Zen 2 made AVX2 gather fast | **doubtful**: gather stays microcoded and slow on Zen 2 | uops.info, Agner Fog's tables |
| Gather on Intel 10th gen | slowed by the Downfall (GDS) microcode fix, Intel 6th to 11th gen | Downfall, CVE-2022-40982 |
| x87, 3DNow! and MMX share registers; FEMMS; AMD dropped 3DNow! | confirmed (Zen has no 3DNow!) | AMD manuals, Wikipedia |
| Athlon 64 X2 has SSE3; base AMD64 needs only SSE2 | confirmed | AMD64 Architecture Programmer's Manual |
| Windows x64 passes floats in XMM; MSVC `long double` is 64-bit | confirmed, but about Windows, not NBPOS | Microsoft x64 calling convention |
| MSVC emits FMA only with extra flags | partly: about Windows only; in Rust a multiply-add must be written as `mul_add` | Rust and MSVC docs |
| NX bit in EFER; CR3 switch, PGE, INVLPG | confirmed | AMD64 manual vol. 2, Intel SDM vol. 3 |
| TLB shootdown with "LOCK + INVLPG" | **inaccurate**: an IPI and INVLPG on each processor; LOCK plays no part | Intel SDM vol. 3 |
| CLFLUSH needed for DMA buffers | **inaccurate on PCs**: DMA is cache-coherent for normal memory; fences matter for write-combining memory | Intel SDM, PCIe |
| Hardware Spectre fixes remove the slowdown | **overstated** | vendor notes |
| Zen 2 L2 TLB has 2048 entries | confirmed | AMD Zen 2 optimisation guide |
| SME/SEV on Zen 2 | SME (Memory Guard) listed for Ryzen PRO and Threadripper PRO; SEV only on EPYC; not yet checked on the owner's PC (`PROFILE` will show it) | AMD product pages |
| QNX Hypervisor uses AMD-V | **not confirmed**: QNX docs say only "x86-64 on x86 hardware" | QNX Hypervisor 8.0 docs |

The same as plain text: confirmed are the Zen 2 vector unit, AVX2, FMA3, F16C, SMEP, SMAP, 1 GB pages, the x87/MMX/3DNow! notes, SSE3 on Athlon 64 X2 and the NX, CR3, PGE and INVLPG notes. Wrong is "Zen 2 has PCID". Doubtful or inaccurate: fast gather on Zen 2, "LOCK + INVLPG", CLFLUSH for DMA, and "no Spectre slowdown". Not confirmed: AMD-V in the QNX Hypervisor. The Windows compiler notes are true but do not matter for NBPOS. Only the parts an ordinary PC can use are kept; the QNX context is left out.

## Serbian angle

`PROFILE` and the boot lines will get Serbian text with the full Serbian language step. The Galaksija (1983) did its floating point in software, in its ROM BASIC, just as Fortress does today; step 496 is the step from Galaksija-style arithmetic to the FPU.

## Inspired by

- x86-64 micro-architecture levels v1 to v4 (GCC, LLVM and glibc, 2020).
- `/proc/cpuinfo` and `lscpu` (Linux, 1990s and 2005); CPU-Z (Windows, 2001).
- SysInfo's CPU and FPU lines (Amiga, 1990s): the Amiga showed 68881/68882 FPU and 68030/68040 MMU separately, as this page does.
- Function multi-versioning (GCC 4.8, 2013) for picking SSE2 or AVX2 at start.
- PCID use for Meltdown fixes (Linux KPTI, 2018).

## Concept hardware (separate)

> The concept computers Neo 500/2000/4000 are ARM with an FPGA (concept hardware, not needed); their FPU and MMU are described in [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md). ARM profiles (Pi 5 and others) come later and stay untested until an ARM tester reports.
