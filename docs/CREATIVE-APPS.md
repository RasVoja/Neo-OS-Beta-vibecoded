# Creative apps: NeoFilm, NeoPhoto and Album

**English** · [Srpski](CREATIVE-APPS.sr.md) · Plan, updated 4 December 2026

> **Gaps against Photoshop, Illustrator, Premiere and Resolve, and how we close them** (16 December 2026, steps 841 to 851, in the roadmap since 17 December 2026): [APP-GAPS.md](APP-GAPS.md).

All three are **[1.0]**: they run on generic x86_64 and ARM hardware and do not wait for Neo hardware. Each one first runs as a mature free program in the **Linux box** (through Flatpak), under its simple Neo name, with the "based on" line on its splash screen, in About and in Help ([APP-NAMES.md](APP-NAMES.md)). A Neo Kit interface comes after the desktop exists. Licences must be re-checked in each project's own repository before any code is merged.

| Shown as | Based on | Licence (to re-check) | What it does |
| --- | --- | --- | --- |
| **NeoFilm** | Kdenlive | GPL-3.0+ (some parts GPL-2.0+) | Video editor with a timeline |
| **NeoPhoto** | GIMP (raster) and Inkscape (vector) | GPL-3.0+ / GPL-2.0+ | Image editor, one entry for photos and drawings |
| **Album** | gThumb | GPL-2.0+ | Image viewer and organiser |

## Names: NeoFilm and NeoPhoto (4 December 2026)

| Old name | New name | Why |
| --- | --- | --- |
| FilmCraft | **NeoFilm** | ArtCraft (storytold/artcraft, MIT or Apache-2.0) released its own video editor called FilmCraft in October 2026 |
| PhotoCraft | **NeoPhoto** | The same ArtCraft family has an image editor called PhotoCraft |

The video and image programs of NBPOS were renamed on 4 December 2026 (Vojin's decision), so they are not confused with ArtCraft's FilmCraft and PhotoCraft, which are different programs from a different project. The names FilmCraft and PhotoCraft are now used in these pages only for the ArtCraft programs. A quick web search found no well-known program called NeoFilm or NeoPhoto; this is not a legal trademark check. The names of the later pro editions planned for Neo 1.1 (once written as "FilmCraft Pro" and "PhotoCraft Pro", based on ArtCraft) were decided on 24 December 2026: they keep their own names, FilmCraft and PhotoCraft, with *by ArtCraft*.

## NeoFilm: video editor (Kdenlive)

- **Plan.** NeoFilm is Kdenlive under the Neo name. It is mature, runs on x86_64 and ARM, and is on Flathub, so it can ship with the first ISO that has the Linux box. This replaces the earlier "Montage (Kdenlive)" slot in the specification; the program is the same, the name shown is NeoFilm.
- **Neo touches.** Opens files from Cabinet and Album, saves renders to the user's Films folder, uses Datatypes for formats when they exist, and shows Neo help pages.
- **Later.** A Neo Kit interface ("NeoGUI") over the same engine (MLT). The Rust video editor of the ArtCraft project (its own name is FilmCraft, see Names below) is watched as a possible later engine; it is still early (versions 0.2 to 0.5 in reports). **Decided 24 December 2026:** the real FilmCraft and PhotoCraft come with the Neo GUI in 1.3, as rooms inside NeoFilm and NeoPhoto (steps 1324 to 1326, [ROADMAP-1.3.md](ROADMAP-1.3.md)).
- **Needs first.** Linux box, audio server, GPU or software rendering through Mesa.

## NeoFilm for today's video work (added 29 November 2026)

Video is one of the everyday trades of our time: school projects, family films, channels, small businesses and studios. So NeoFilm is the **default video program** of NBPOS, and the professional path lives inside it. No new program is added: the pro modes are NeoFilm modes, and quick conversion uses the VideoCraft engine (HandBrake and FFmpeg, [EVERYDAY-APPS.md](EVERYDAY-APPS.md)) from a right-click anywhere. Everything here is **[1.0]**: it needs FFmpeg, MLT and the graphics drivers, never Neo hardware.

### One video, three jobs

| Job | Format NeoFilm picks | Why |
| --- | --- | --- |
| **Keep and edit (master)** | **FFV1** in Matroska (MKV), sound in FLAC | Lossless and open (IETF RFC 9043); film archives use it; every generation is an exact copy |
| **Cut smoothly (proxy)** | **ProRes 422 Proxy or LT**, or **DNxHR LB**; a small H.264 on the weakest machines | Every frame stands alone, so scrubbing and cutting stay smooth even on a Raspberry Pi 5 |
| **Deliver (share and publish)** | **AV1** (with Opus sound) for the web, YouTube and copies to share; H.264 for old devices | AV1 is open and royalty-free and gives a smaller file than H.264 at the same quality |

### Codecs out of the box

- Read and write: **H.264**, **H.265/HEVC**, **AV1**, **VP9**, **FFV1**, DNxHR; **ProRes**: read, and written only as a proxy. All through FFmpeg and MLT (the engine under Kdenlive).
- Properties of a video file in Cabinet show codec, size, frame rate, bit depth and colour space (the video datatype, from `ffprobe`).
- H.264 and H.265 are covered by patents in some countries. Before the first release we check how they ship (FFmpeg in the Linux box, the codecs of the graphics card, or a separate codec pack as some Linux distributions do); this is *to be checked*.

### Proxy editing

- When a clip is 4K or larger, or the machine is slow (Raspberry Pi 5), NeoFilm makes **proxy files in the background** while you already work. You edit the light proxies; the final export always reads the **originals at full resolution**.
- One switch above the preview, **Proxy / Original**, shows which one you see. Proxies live in a cache that Caretaker can clean.
- Kdenlive already has proxy clips; NBPOS makes them automatic and the default.

### Hardware encoding and decoding

| Graphics | How | What it does in hardware |
| --- | --- | --- |
| **Intel Arc B580** (Battlemage, the test machine) | VA-API and oneVPL (Quick Sync), `xe` driver, Battlemage support from Linux 6.12 | **AV1 encode and decode**, HEVC and H.264 encode and decode, VP9 decode |
| **AMD** (Zen 2 APUs, Radeon) | VA-API through Mesa (VCN) | H.264 and HEVC encode and decode; AV1 encode from Radeon RX 7000 (RDNA 3) |
| **NVIDIA** | NVENC and NVDEC | H.264 and HEVC; AV1 encode from GeForce RTX 40; needs the NVIDIA driver, which the user chooses to install |
| **Raspberry Pi 5** | V4L2 | HEVC decode only; encoding runs on the processor, so proxies matter most here |

- NeoFilm picks the engine by itself and shows it in one line (*Exporting on Intel Arc, AV1*). With no hardware encoder it uses the processor (SVT-AV1, x264, x265). Vulkan Video comes later, when the drivers have it.
- Caretaker shows a running export as a task, with the engine and the temperature.

### Convert to… by right-click

- Right-click a video in Cabinet, Album, Letter or Channel's downloads and choose **Convert to…**, then a preset:
  - **Web**: AV1 and Opus in WebM (or H.264 MP4 for the widest reach)
  - **Phone**: 1080p H.264 or HEVC, small
  - **Archive**: FFV1 and FLAC in MKV, lossless
  - **YouTube**: AV1 or H.264 at the bit rate YouTube recommends
  - **For editing**: ProRes or DNxHR proxy
- It runs in the background on the graphics card when it can, shows as a task in Caretaker, and Dijana leaves a quiet note when it is done. **Smart Drop**: drop a video onto Letter and *Small for mail* is offered before you let go.
- Many files at once: select them all, same menu. Neo DOS gets `CONVERT film.mkv TO web`.

### What to expect (estimate, not measured)

| Machine | NeoFilm |
| --- | --- |
| Raspberry Pi 5 (8 GB) | 1080p editing with proxies; export on the processor, slower than real time |
| AMD Zen 2 PC (reference) | 4K with proxies; 1080p AV1 export on the processor about real time |
| Test machine: Threadripper PRO 3945WX, 64 GB, Intel Arc B580 | 4K timeline smooth with proxies; AV1 export on the Arc several times faster than real time |

### Inspired by

Cinelerra (Heroine Virtual, Linux, 2002) and its Cinelerra-GG line (Linux, 2010s); the proxy and optimized-media workflow of DaVinci Resolve (Blackmagic Design, 2010s); MovieShop / VLab Motion (Macro System, Amiga, 1995: non-linear editing, A/B roll transitions, Motion-JPEG, random access to the recorded material); presets from HandBrake (2003).

### Coding steps 286 to 291 (about 9 person-months)

| Step | What |
| --- | --- |
| 286 | FFmpeg and MLT codec set in the Linux box; the video datatype (Properties from `ffprobe`); codec licence check; **first part coded** (round 13, 24 December 2026: `VIDEO INFO`, REAL-PC-TEST 4ch) |
| 287 | Hardware engine detection (VA-API, oneVPL, NVENC, V4L2) and the engine line; processor fallback; **first part coded** (round 13, 24 December 2026: `VIDEO ENGINE`, REAL-PC-TEST 4ch) |
| 288 | Automatic proxies in the background, the *Proxy / Original* switch, export from originals; cache in Caretaker |
| 289 | The three jobs as NeoFilm export presets: Master (FFV1), Proxy (ProRes or DNxHR), Deliver (AV1); **first part coded** (round 13, 24 December 2026: `VIDEO PRESETS`, REAL-PC-TEST 4ch) |
| 290 | *Convert to…* in Cabinet, Album, Letter and Channel, Smart Drop *Small for mail*, `CONVERT` in Neo DOS, background task and Dijana's note; **first part coded** (round 13, 24 December 2026: `CONVERT`, REAL-PC-TEST 4ch) |
| 291 | Help pages, an HTML demo and a short video (SR and EN) |

## NeoPhoto: image editor (GIMP and Inkscape)

- **Plan.** NeoPhoto is a thin Neo wrapper with one entry on the Shelf and one first screen: "Edit a photo" opens GIMP, "Draw or design" opens Inkscape. The user sees one program, NeoPhoto; About and Help name both programs it is based on.
- **Neo touches.** A shared recent-files list, the same Open and Save places, Neo help pages with pictures, and an Easy profile that hides the expert menus where the programs allow it.
- **Later.** A Neo Kit interface; the "Brush" slot in the Workshop pack (Krita) stays as an option for drawing on a tablet.
- **Needs first.** Linux box; both programs are on Flathub.

## Album: image viewer (gThumb)

**Decided 27 November 2026: the image viewer is gThumb, shown as Album.**

- gThumb is free software (GPL-2.0+), so it can ship inside Neo and be changed.
- It gets the library, albums, folders and quick-fix feel in the Neo style: a timeline of photos, albums as Pads, one-click rotate, crop and light fixes. Bigger edits open in NeoPhoto.
- Album is also the default viewer for pictures opened from Cabinet, mail and the web.
- Needs first: the Linux box (or a native GTK port later), and Datatypes for formats.

## Order

1. Linux box with Flatpak.
2. Album (gThumb), the smallest and most used.
3. NeoFilm (Kdenlive) and NeoPhoto (GIMP and Inkscape); then NeoFilm's pro video path (steps 286 to 291).
4. Neo Kit interfaces for all three, after the desktop.
