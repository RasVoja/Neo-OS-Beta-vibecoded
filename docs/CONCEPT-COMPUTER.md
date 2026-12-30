# Two separate things: the system, and the ideal computer concept

**English** · [Srpski](CONCEPT-COMPUTER.sr.md) · Plan, 27 November 2026

## The decision

The owner decided to separate two things that have been mixed together in the documents, demos and videos:

1. **The operating system** (Neo Boing Platinum OS, with version 1.0 as its first release and 1.1, 1.2, 1.3 and later after it). It runs on existing generic x86_64 and ARM hardware, and it is the **dominant** thing in the repository, the demos and the videos.
2. **The ideal computer concept** (Neo 500, 2000, 4000, the NeoPocket handheld, the Neo package, FPGA cores, Sun station and so on). A computer that would ship with the system, shown **fully apart**, labelled concept hardware. A build of the OS tuned for this hardware would only be an optimisation sub-version of the same OS, not a separate edition. In it, **Neo Boing Platinum is only one extra feature**, and not the identity of the whole.

**The name.** The system is **Neo Boing Platinum OS** (decided 18 November 2026) and stands on its own on any PC or ARM board. On the concept computer (concept hardware) the preinstalled Neo Boing Platinum OS is one extra feature of the machine, next to its chips, cartridges and ROM; the machine is never a requirement of the system.

**Plan 9 in both.** The system borrows from Plan 9 from Bell Labs (named after Ed Wood's film *Plan 9 from Outer Space*): "everything is a file", the `p9fs` (9P) network file transport, the Neo Plumber, union mounts and a namespace per program ([PLAN9.md](PLAN9.md)). All of that is the **system** and runs on ordinary PCs. On the concept computer (concept hardware) the same `p9fs` would be how Neo 500, 2000 and 4000 boards, the NeoPocket and the Satellite module see each other's files and lend each other processors, Plan 9's old dream of one system spread over many machines; nothing in the system waits for it.

## The rule for every document, demo and video

| Question | If yes | If no |
| --- | --- | --- |
| Does it run today, or can it run on a generic PC or ARM board? | It belongs to **the system**. Main pages, main demos | Next question |
| Does it need hardware that does not exist (Neo boards, chips, FPGA)? | It belongs to **the concept**. Separate area, label "Concept" | Ask the owner |

Every concept page, demo and video shows a visible banner "Concept: needs hardware that does not exist". The system pages never mention concept hardware as a requirement. The system is shown running in QEMU or on a real PC; the concept is shown as drawings.

## Amithlon and Umilator: why the system does not need the concept computer (added 29 November 2026)

Amithlon (Haage & Partner, 2002) and Umilator (early 2000s, details to be checked) ran an Amiga system on ordinary PCs, with a cut-down Linux only for the hardware and the Amiga system above it as the real operating system. That is the proof that the split on this page works: **Neo Boing Platinum OS is a native OS above a Linux hardware layer (HAL), not a desktop inside Linux**, and so it needs no special hardware. The concept computer would only let the same system drop that borrowed layer for native drivers on known chips; it is a future option, never a requirement. Details: [ADVANCED.md](ADVANCED.md), section *Amithlon and Umilator*.

## Proposed layout of the repository

```
README.md             the system first; one short pointer to the concept
docs/                 the system: status, features, plans, help (this folder)
docs/html/…/demo/     system demos (Cabinet, Neo DOS, Tiles, Crunch, First Desk, languages …)
concept/              the ideal computer: its own README, overview, brochure, technical book
concept/demo/         hardware demos (board, package, Sun station, FPGA)
```

The six PDFs and the HTML pages now in `docs/pdf` and `docs/html` mix both. They are sorted in two steps:

1. **Cut** each into a system part and a concept part (the specification and the technical book have a clear software part and a hardware part).
2. **Move** the hardware parts and hardware demos to `concept/`.

**Done on 27 November 2026 (first step):** the README now puts the system first (user guide, system demos, system documents) and lists the overview, brochure, technical book, identity page and "Neo for everyone" demo in a separate section headed "concept hardware". Every mention of Neo 500/2000/4000 in the plan pages carries the label "(concept hardware)". The documents themselves are not yet cut or moved; that is the next step, done file by file so nothing is lost.

## What the system's main demos are

Already in the repository and about the system: Cabinet, Cabinet Magellan, Neo DOS, Tiles, Crunch, First Desk, languages, school, news, the Neo Assistant (version 1.2), phone link, and the beta manual. These become the first row in the demo list.

## Drivers on the concept computer

The rule from [NETWORK-DATA.md](NETWORK-DATA.md) (only the drivers that are needed, every device mounted on purpose, drivers described in `DEVS:`) is a **system** feature and works on any PC or ARM board. On the concept computer (concept hardware) it would only get easier: the exchangeable Neo card and its Autoconfig would announce each card with its own description, the way Amiga Zorro cards did, so the system would start the right driver with no searching. That is an extra of the concept hardware, never a requirement of the system.

## Videos

The repository keeps 720p copies of the videos in [docs/video/](video/), listed in [VIDEOS.md](VIDEOS.md). They follow the same rule: system videos show the running system; the concept video is separate, with the banner, and the older feature videos carry a *Concept · not built yet* label on every frame.

## Concept videos (received 27 November 2026)

Six owner-made concept videos (about 7 minutes in total): Neo promo, Neo identity, Neo in everyday life, Neo ideas at work, Neo apps at work, and "Neo from click to chip". They show the concept computer (board with ARM, FPGA and VSA-6000, Studio in a box) together with system features (Gramophone, Vault, games, montage). They are **concept** material and are to be sorted file by file with the owner before they are linked from the README.

### What the videos mean for the system (from a first look at frames)

- **Belongs to the system (1.0 and later, shown as demo material):** First Desk and the Neo Silver look, Gramophone, Vault (privacy), the games shelf, montage, three sound themes (Crystal, Wood, Chip), three fonts with Cyrillic and Latin, tiles with live data, the resident Dijana (moods: good morning, error, sleep).
- **Concept computer only (label as concept):** the board with ARM, FPGA and VSA-6000, ROM and NVMe cartridges, solar panel and battery, the Neo 500/2000/4000 models, "Studio in a box".
- Videos that mix both need a cut or an on-screen "concept" label before they are used as the system's main demo. Only frames of two of the six were looked at; the rest is unchecked.
