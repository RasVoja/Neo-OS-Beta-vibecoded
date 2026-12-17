# Retro but future ready: advanced hardware as part of bigger features

**English** · [Srpski](FUTURE-READY.sr.md) · Added 16 December 2026

> **Retro but future ready.** · *Retro, ali spreman za budućnost.*

The owner adopted this motto on 16 December 2026. It says in four words what the whole system is: the look, the habits and the fun of the classics, built on a base that uses the newest hardware when it is there. It sits next to the leitmotiv (*Ease of look, ease of feel, ease of work, and real fun*) and the Retrofuture sub-line (*Retrograde to the Future*, [RETROFUTURE.md](RETROFUTURE.md)); it does not replace them.

The motto is adopted, and the owner said **"Da"** to the steps in section 6 (**832 to 840**) on 17 December 2026: they are in [ROADMAP-1.0.md](ROADMAP-1.0.md). Docs only, nothing is coded yet. Everything here is **[lite]**, for ordinary x86_64 and ARM computers. The concept computer (Neo 500, 2000, 4000) is separate and not needed (*concept hardware*, [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)).

## 1. Four rules that do not bend

| # | Rule | What it means in practice |
| --- | --- | --- |
| R1 | **Everything works without advanced hardware** | Every job has a plain path on the processor alone. A chip only makes it faster, quieter or longer on battery; the result is the same (checked with test files in CI) |
| R2 | **You see which chip works, and you can switch it off** | One page shows every unit, what job it is doing now and a switch *Off / Auto*; one master switch *Processor only* |
| R3 | **The Neural API is local and offline** | Models live on your disk (`LIBS:models/`), the neural library gets **no network permission** from the Fortress kernel at all, so it cannot send anything even by mistake |
| R4 | **The Brain sends nothing off the device**, and there is **no company cloud AI** in the product | The only assistant is the Neo Assistant (an open model on your own computer, steps 668 to 672, version 1.2) |

## 2. What is already planned, and what is missing

Advanced hardware is already in the roadmap in pieces. The gap is the thing that ties them together: one place that sees every chip, one way for programs to ask for a job, and one rule for when the extra chips may work.

| Already planned | Steps | Missing (this proposal) |
| --- | --- | --- |
| Newest processor profiles, x86-64 levels, P and E cores | 633, 658, 660 | A page in plain words: *what your processor can do and where it is used* (837) |
| Wide vectors (AVX2, AVX-512, Neon, SVE2) in programs | 659 | Crypto, checksum and bit instructions for the system jobs (837) |
| Strong graphics cards, video engines, two cards | 634, 661 | One library that hands a job to the right unit, with fallback (833) |
| NPU, local only and off by default | 642 | A full **Neural API** for every program, not only three jobs (834) |
| Neo Assistant (llama.cpp, open model) | 668 to 672 | Shares the same Neural API and the same switches (834) |
| Measure, do not guess (`BENCH`) | 662 | Each unit gets a measured score shown on the Chips page (832) |
| 2.5D and 3D desk, 3D libraries | 796, 799, 800 (proposal) | When and how 3D turns on by itself on hardware that can (838) |
| The Brain (memory graph, rules) | 816 to 822 (proposal) | Where the Brain's work runs so the desk never feels it (835) |
| Physics (`neo-newton`), 3D sound | 797, 829 (proposal) | Offload to the graphics card and the sound DSP (839) |

## 3. What each kind of chip gives in the bigger features

| Unit | Where it already is | What it does in NBPOS | Fallback |
| --- | --- | --- | --- |
| **Processor vectors and special instructions** | every x86_64 and ARM computer from about 2011 | Strongroom and disk encryption (AES-NI, VAES, ARMv8 Crypto), Time Traveller and Crunch checksums (SHA-NI, CRC32C), photo and sound filters (AVX2, AVX-512, Neon), neural jobs on the processor (AVX-512 VNNI, AMX, Arm i8mm and dot product) | plain code, the same result |
| **Graphics card (GPU)** | integrated in most computers, dedicated in the test PC (Intel Arc B580) | the 3D desk, effects, NeoPhoto filters, physics, neural jobs through Vulkan compute | the processor draws (GPU class 0) |
| **Video engine** | Intel Quick Sync, AMD VCN, NVIDIA NVENC | NeoFilm export, thumbnails in Album and Cabinet, the screen recorder, video calls | software decode and encode |
| **NPU (neural unit)** | Intel AI Boost (Meteor Lake, 2023), AMD XDNA (Ryzen AI, 2023 to 2024), Qualcomm Hexagon (Snapdragon X, 2024) | quiet background jobs: the Brain's index, photo tags, voice typing, OCR, the translator | GPU, then processor |
| **Sound DSP** | new laptops (Intel SOF, SoundWire) | 3D sound, echo cancelling in Talk, Sonic Weapon effects | processor |
| **Security chip (TPM)** | almost every PC from 2016 | keys of Strongroom and of the Brain's state, measured start | password and recovery phrase |
| **Server engines** (Intel QAT, DSA, IAA) | Xeon from the 4th generation (2023), some Atom C | Crunch compression, large copies in Cabinet, backups | processor (honestly: ordinary desktops do not have these) |

## 4. The three big features this serves

### 4.1 3D GUI on hardware that can

The desk stays **2D by default**. The 2.5D Room (796, 798) already runs on GPU class 0 through a sprite atlas. What this proposal adds (838) is the rule for **more** when the hardware allows:

| GPU class | What the Room and the Space desk show | Turned on how |
| --- | --- | --- |
| 0 (no driver) | 2.5D Room from pictures, no real 3D | from the picker |
| 1 (integrated) | 2.5D with soft light and shadows drawn once | from the picker |
| 2 (older dedicated) | real 3D Space desk, simple light, 60 frames a second target | *Try 3D* button: 30 seconds with the measured frames shown, then *Keep* or *Back* |
| 3 (modern, Vulkan 1.3+) | 3D with optional ray-traced shadows and reflections (Vulkan ray tracing on the Arc B580), the same desk in VR (663 to 667) | *Try 3D*, then Prefs › Look › Depth |

The same files, menus, keys and Neo DOS commands in every class. If the frame rate falls (heat, battery, a game starting) the desk steps down one class by itself and says so on the Bar, the same watchdog as the effects (EYE-CANDY.md).

### 4.2 Smart use of the Neural API

One library, `neo-neural.library` (834), for every program. A program asks for a **job**, not for a chip: *read the text in this picture*, *write down what I say*, *find files that talk about this*, *clean this photo*. The library picks NPU, GPU or processor, says which on the Chips page, and works only with models on the disk.

| Program (no new apps) | Neural job | Default |
| --- | --- | --- |
| Cabinet and Find | search by meaning, not only by name (local embeddings) | off, one switch in Find |
| Album | tags for photos (sea, dog, snow); faces **off** and never shared | off |
| NeoPhoto | noise clean-up, sharper upscale, cut-out of the subject | on demand (a menu item) |
| Pero and Quill | voice typing (whisper.cpp), OCR of a scan in Serbian Cyrillic and Latin (Tesseract `srp`, `srp_latn`) | on demand |
| Translator (right click) | LibreTranslate and Argos, models on the disk | on demand |
| Reader (Listaj) | read aloud (Piper, with a Serbian voice where one is good enough, **to be checked**) | on demand |
| The Brain and DreamCatcher | index, links between notes, a short summary of a long note | off until you turn the Brain on |

### 4.3 Dedicated chips for the Brain and for system offload

The Brain (816 to 822) works best when you never feel it. Step 835 puts its heavy jobs (index, embeddings, links) on the **quietest unit**: the NPU where there is one, else the small cores (E cores, Zen 5c, Cortex-A7xx), else the processor at low priority, and only when the computer is idle and on mains power. A game, a video export or battery power pauses it. Its budget is the same as any program's (Sculpt budget, step 781).

System offload (836) gives the boring jobs to the units built for them: encryption, checksums, compression, big copies, video thumbnails. The user sees the result as *quieter fans and a desk that does not stutter*, and, on the Chips page, which unit did it.

## 5. Serbian angle

| Idea | Serbian or Yugoslav side |
| --- | --- |
| Friendly names for the units on the Chips page | The names from the Neo-Amiga chipset concept in both languages: **Neuron** (NPU), **Zrak** (3D and ray tracing), **Orfej** (sound DSP), **Kurir** (copies and compression), **Kopernik** (the job dispatcher, after the Amiga Copper). On ordinary PCs they are only nicknames for real units, never claims about hardware we do not make |
| Serbian first in the neural tests | Every model is tested in Serbian Latin and Cyrillic before English: OCR on public-domain scans from Wikizvornik (Vuk Karadžić, Njegoš), voice typing on Serbian speech, the translator SR↔EN; a model that fails Serbian is not the default |
| A nod in the motto | SR line *Retro, ali spreman za budućnost* on the splash screen of the Srbija and Yugonostalgia looks |
| History | Mihajlo Pupin (the Pupin coil, 1899) in the Chips page help, as the man who made long lines carry the signal: *every unit on its own line* |

## 6. Steps 832 to 840 (in the roadmap since 17 December 2026)

Steps 789 to 805 (open PR #238) and 807 to 831 (open PRs #240 and #241) are taken, so the proposal starts at **832**. Every step has a place in the Neo menu or Settings and an item in the pull-down menus, as the project rules ask.

| Step | What | Version | Estimate | Inspired by (source, platform, year) |
| --- | --- | --- | --- | --- |
| 832 | **Chips page** *Ko radi šta / Who does what*: every unit (cores, vectors, GPU, video engine, NPU, DSP, TPM, server engines) with live load, the job it runs, a measured score (662) and *Off / Auto*; master switch *Processor only*; a small chip light on the Bar while an extra unit works. Settings › This computer › Chips (pull-down Settings › Chips); Neo DOS `CHIPS`, `CHIPS OFF NPU` | 1.1 | 1.5 pm | Amiga custom chips Agnus, Denise and Paula (Commodore, 1985) and the drive light; Windows Task Manager GPU graph (Microsoft, 2017) and NPU graph (2024); Activity Monitor GPU History (Apple, macOS) |
| 833 | **`neo-accel.library` and `ACCEL:`**: one call *do this job* (decode, encode, compress, hash, encrypt, infer, draw), picks the unit by profile (*Quiet*, *Fast*, *Battery*), always falls back to the processor; accelerator drivers in `DEVS:` like any other driver (modularity rule) | 1.1 | 3 pm | AHI (Martin Blom, Amiga, 1996) and Picasso96 (Amiga, 1996), retargetable by design; OpenCL (Khronos, 2009); oneAPI (Intel, 2019) |
| 834 | **Neural API `neo-neural.library`**: back ends ONNX Runtime, OpenVINO and llama.cpp (Vulkan), models as packages in `LIBS:models/` with licence and size shown; no network capability; the jobs in 4.2 in existing programs; the Neo Assistant (668) uses the same library | 1.1 (assistant 1.2) | 4 pm | Core ML (Apple, iOS, 2017); Android NNAPI (Google, 2017); Windows ML (Microsoft, 2018); Argos Translate (2020) |
| 835 | **The Brain on the quiet unit**: Brain and DreamCatcher jobs on NPU, then small cores, idle and mains power only, pause for games and battery; the Chips page says *Brain works on: Neuron* | 1.1 (after 816) | 1.5 pm | the Amiga Copper working beside the 68000 (1985); Photos analysis while charging (Apple, iOS 10, 2016) |
| 836 | **System offload**: Strongroom and disk encryption on AES units, Time Traveller and Crunch checksums on SHA and CRC32C, Crunch on Intel QAT where present, big Cabinet copies on DSA (Xeon only), thumbnails on the video engine, game asset decompression on the GPU | 1.1 | 2.5 pm | the Amiga Blitter (1985); Intel QuickAssist (Intel, **year to be checked**); DirectStorage GPU decompression (Microsoft, 2022) |
| 837 | **What your processor can do, in plain words**: About › This computer › *Abilities* lists each instruction family as a sentence (*Encryption: in hardware, AES-NI*) and where the system uses it; Neo DOS `CPU CAN`; builds on 633 and 659, adds crypto, CRC, GFNI, BMI2, AMX and Arm crypto | 1.1 | 1.5 pm | SetPatch and the 68881 check (Commodore, AmigaOS, 1985 to 1990); CPU-Z (CPUID, 2000) |
| 838 | **3D when the hardware can**: the class table in 4.1, *Try 3D* with measured frames, step-down watchdog, optional ray-traced light on class 3; on top of 796, 799, 800 | 1.2 | 3 pm | File System Navigator (SGI, IRIX, 1992); Project Looking Glass (Sun, 2004); BumpTop (2009); the Compiz cube (Linux, 2006) |
| 839 | **Physics and 3D sound on the chip**: `neo-newton` (829) on GPU compute, `neo-3dsound` (797) on the sound DSP where present, both with the same processor result | 1.2 | 2 pm | PhysX (Ageia, 2006); A3D (Aureal, 1997); EAX (Creative, 1998) |
| 840 | **Motto in the product and in promo**: *Retro but future ready* on the splash screen, in About and the brochure; HTML demo of the Chips page and a short video (render at a milestone) | with 832 | 1 pm | / |
| | **Total** | | **about 20 pm** | |

Of the 20 pm, about 15.5 are 1.1 and 4.5 are 1.2 (838, 839 and their part of 840). Nothing here enters 1.0, so the 1.0 size does not change.

## 7. Decisions (taken with the "Da", 17 December 2026, as proposed)

| # | Question | Proposal |
| --- | --- | --- |
| D1 | Steps 832 to 840 into the roadmap as written? | Yes, 832 to 837 in 1.1, 838 and 839 in 1.2 |
| D2 | Neural features off by default, each with its own switch? | Yes, except on-demand menu items, which run only when you pick them |
| D3 | Friendly chip names (Neuron, Zrak, Orfej, Kurir, Kopernik) on the Chips page? | Yes, with the real name beside each (*Neuron: Intel AI Boost*) |
| D4 | Serbian motto line | *Retro, ali spreman za budućnost* (alternative: *Retro, a spreman za sutra*) |
