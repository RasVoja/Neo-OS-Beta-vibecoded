# How we close the gaps of the programs we ship

**English** · [Srpski](APP-GAPS.sr.md) · Added 16 December 2026

The owner asked (16 December 2026) how to improve on the weak points of the programs we ship, with a comparison table of GIMP, Inkscape and Kdenlive against Adobe Photoshop, Illustrator, Premiere Pro and DaVinci Resolve. The owner said **"Da"** on 17 December 2026: the steps in section 5 (**841 to 851**) are in [ROADMAP-1.0.md](ROADMAP-1.0.md). Docs only, nothing is coded yet.

The project rules hold here too: **features go into existing programs** (NeoPhoto, NeoFilm, Album, Quill), no new applications; every idea has *Inspired by*; every AI help is **local, offline and off until you turn it on**, with no company cloud AI; fixes go back to the authors (upstream, steps 787 and 788).

## 1. What we ship and where it stands today

| Neo name | Based on | Newest version (checked 16 Dec 2026) | Already planned here |
| --- | --- | --- | --- |
| **NeoPhoto** (photos) | GIMP | 3.2 (March 2026): non-destructive layers, vector and link layers, RAW through ART | 723 to 727 look in 1.0, 728 native look in 1.1, 732 newest packages |
| **NeoPhoto** (drawing and design) | Inkscape | 1.4.x; 1.5 in alpha (GTK4, tabs, new CapyPDF export) | same |
| **NeoFilm** | Kdenlive | 25.12; 26.04 and a plan for 10/12-bit colour, OpenFX, a dopesheet | 286 to 291 (codecs, hardware encoding, proxies, *Convert to…*) |
| **Album** | gThumb | — | 723 to 727 |

## 2. The gaps in the table and how we close them

Four kinds of answer: **(A)** ship and tune what already exists as free software, inside the same Neo program; **(B)** add a Neo service shared by all programs; **(C)** send a fix to the authors; **(D)** say honestly where we do not reach.

### 2.1 NeoPhoto against Photoshop

| Gap | Answer | Kind | Inspired by |
| --- | --- | --- | --- |
| **AI tools** (Generative Fill, Content-Aware Fill) | First **without AI**: *Smart repair* (Heal Selection from Resynthesizer, G'MIC inpaint) in the Filters menu. Then **local AI** through the Neo Neural API (846 below): object removal (LaMa), background removal, upscaling; the model is on disk, nothing goes to the network. Real *generative* fill only in 1.2, off, after the model's licence is checked | A + B | Resynthesizer (Paul Harrison, 2000); Content-Aware Fill (Adobe, Photoshop CS5, 2010); LaMa (Samsung AI, 2021) |
| **RAW photos** | GIMP 3.2 already opens RAW through darktable, RawTherapee or ART. We ship **darktable** as the *Develop RAW* room of NeoPhoto, picked by itself; Album shows RAW thumbnails (LibRaw) | A | Lightroom (Adobe, 2007); darktable (2009) |
| **Full CMYK print workflow** | GIMP 3.x has a CMYK picker, soft proofing and total ink coverage; a print-shop-ready export is missing. One Neo service, `neo-print.library` (CapyPDF + LittleCMS): **PDF/X-4 and CMYK TIFF** from NeoPhoto, Quill and Album, with the profiles print shops ask for | B + C | PDF/X (ISO 15930, 2001); Scribus print export (2003); CapyPDF (Jussi Pakkanen, 2022) |
| **Speed on large files** | A Neo profile (part of 727) sets the tile cache and threads by RAM and cores (on the WRX80 with 64 GB the cache can be large), swap on NVMe; measured with `BENCH` (662). **(D)** For huge PSD files Photoshop stays faster | A + D | GEGL (GIMP, 2000s); Photoshop scratch disk (1990) |

### 2.2 NeoPhoto (design) against Illustrator

| Gap | Answer | Kind | Inspired by |
| --- | --- | --- | --- |
| **Advanced OpenType typography** | Inkscape has an OpenType features tab and variable fonts; we add a Neo font preview with features (ligatures, small caps, figures) and, above all, **correct Serbian Cyrillic**: the italic forms of б, г, д, п, т (OpenType `locl` for Serbian) appear only when the text language is `sr`. Neo sets it by itself in Inkscape, GIMP, Quill and NeoFilm titles, and sends fixes to the authors | B + C | OpenType `locl` (Microsoft and Adobe, 1996 to 2000); Font Book (Apple, 2003) |
| **Ready print presets (CMYK/PDF)** | The same `neo-print.library`; presets *Print shop (PDF/X-4)*, *Home printer*, *Web*; Inkscape 1.5 is moving to CapyPDF already, so this goes their way | B + C | Adobe PDF presets (Acrobat, 1990s) |
| **Large-canvas speed** | Neo profile: rendering threads, cache, a *Quick view* switch (outlines without filters) on the program's Bar; 1.5 brings GTK4. **(D)** With thousands of objects Illustrator is still faster | A + D | Outline mode (Illustrator, 1987) |
| **Creative Cloud linking** | No cloud: **shared libraries** of colours, symbols, brushes and fonts in `WORK:Libraries/`, the same in NeoPhoto, NeoFilm and Quill; between your own computers through Syncthing (no account) | B | CC Libraries (Adobe, 2014); Syncthing (2013) |

### 2.3 NeoFilm against Premiere Pro and DaVinci Resolve

| Gap | Answer | Kind | Inspired by |
| --- | --- | --- | --- |
| **GPU effects and rendering** | Hardware encode and decode are already planned (287), proxies (288) keep it smooth. GPU effects go on only when the MLT/OpenFX path is stable; until then effects on the processor, on all cores (658). **(D)** Resolve is far ahead on the GPU | A + D | Mercury Playback Engine (Adobe, 2010) |
| **Deep colour grading** | A *Colour* workspace in NeoFilm: vectorscope, waveform and histogram side by side, curves, 3D LUTs, a pack of open LUTs; 10/12-bit colour as soon as it reaches Kdenlive (their 2026 plan) | A + C | DaVinci Resolve colour page (Blackmagic, 2004 as its own system) |
| **Stability** | Here Kdenlive does not run on Windows but in the Linux box, where it is most stable. We add: project autosave, a Time Traveller snapshot of the project before export, the Grim Reaper stops only the failing program, a crash report goes to the authors only if you choose so | A + B | Guru Meditation (Amiga, 1985); Premiere auto-save (Adobe) |
| **Motion graphics** | **Glaxnimate** (KDE, for animated clips, Kdenlive already calls it) ships inside NeoFilm; Serbian title templates in Latin and Cyrillic; Natron for compositing as an optional pro package | A | After Effects (1993); Glaxnimate (2020) |

### 2.4 Gaps not in the table that users feel on day one

| Gap | Answer | Inspired by |
| --- | --- | --- |
| **Adobe habits** | *Shortcuts like Photoshop / Illustrator / Premiere* (one switch), a glossary of menu names, *If you are coming from Adobe* pages in COMING-FROM | Keymaps in Kdenlive and Blender; Help Viewer (Apple) |
| **Files from other programs** | PSD (layers) in NeoPhoto, AI/PDF in Inkscape, edits from Premiere and Resolve through OpenTimelineIO, FCPXML or XML where Kdenlive reads them (**to be checked** which formats work in 25.12) | OpenTimelineIO (Pixar, 2017) |
| **Three windows instead of one program** | Already planned: Neo frame, menus on top, Neo file dialog (723 to 727); here only a shared recent-files list and *Open in…* between them | — |

## 3. Serbian angle

| Idea | Why it is Serbian |
| --- | --- |
| Correct Serbian Cyrillic italic forms everywhere (OpenType `locl`) | Russian italics are the default in most fonts; a Serbian reader sees it at once. First line of the test list for every font and every program |
| Presets for print shops in Serbia | The usual ISO Coated v2 (FOGRA39) profile and PDF/X-4, Cyrillic fonts always embedded; **to be checked** with two print shops |
| Title templates in NeoFilm | *News*, *Wedding*, *Slava*, *School show*, Cyrillic and Latin |
| An open LUT pack *Belgrade '85* | Warm tones of old film, a nod to Yugoslav cinema of the eighties |

## 4. What we honestly do not promise

- That NeoPhoto or NeoFilm will be **the same** as Photoshop, Illustrator, Premiere or Resolve. The goal: everything a home user, a school and a small studio do, with no subscription and no cloud.
- Generative AI in 1.0. It comes in 1.2 at the earliest, off, with an open model whose licence we have checked.
- Dates we do not control: 10-bit colour in Kdenlive and colour-managed PDF in Inkscape depend on those programs' authors; we help, test and send fixes.

## 5. Steps 841 to 851 (in the roadmap since 17 December 2026)

Numbers 832 to 840 are the advanced hardware proposal ([FUTURE-READY.md](FUTURE-READY.md)), so this one starts at **841**. Every item has a place in the program's menu and in the pull-down menu.

| Step | What | Version | Estimate | Inspired by |
| --- | --- | --- | --- | --- |
| 841 | *Smart repair* without AI in NeoPhoto (Resynthesizer, G'MIC), Filters › Smart repair | 1.0, with 727 | 0.6 pm | Resynthesizer (2000); Content-Aware Fill (2010) |
| 842 | *Develop RAW*: darktable as NeoPhoto's RAW room, RAW thumbnails in Album (LibRaw), File › Develop RAW | 1.1 | 1.2 pm | Lightroom (2007); darktable (2009) |
| 843 | `neo-print.library` (CapyPDF + LittleCMS): PDF/X-4 and CMYK TIFF from NeoPhoto, Quill and Album, print shop presets, File › Prepare for print; Neo DOS `PRINTREADY` | 1.1 | 3 pm | PDF/X (2001); Scribus (2003) |
| 844 | Typography: OpenType feature preview, text language `sr` set by itself, correct Serbian italics in every program, fixes to the authors | 1.1 | 1.5 pm | OpenType (1996); Font Book (2003) |
| 845 | Neo speed profiles for GIMP, Inkscape and Kdenlive by RAM, cores and GPU class, measured with `BENCH`; *Quick view* for a large canvas | 1.0, with 727 | 0.8 pm | Photoshop Performance prefs (Adobe) |
| 846 | Local AI in NeoPhoto and NeoFilm: object and background removal, upscaling, subtitles from speech (Whisper, Kdenlive already has it); all off until you turn it on; generative fill in 1.2 | 1.1 (+1.2) | 3 pm | Core ML (2017); LaMa (2021) |
| 847 | *Colour* workspace in NeoFilm: scopes, curves, 3D LUTs, an open LUT pack and *Belgrade '85*; 10-bit when it arrives | 1.1 | 1.5 pm | DaVinci Resolve (2004) |
| 848 | Motion graphics: Glaxnimate in NeoFilm, Serbian title templates; Natron as an optional pro package | 1.1 | 1.5 pm | After Effects (1993) |
| 849 | Shared libraries of colours, symbols, brushes and fonts (`WORK:Libraries/`), Syncthing between your computers | 1.1 | 1.5 pm | CC Libraries (2014) |
| 850 | *Coming from Adobe*: shortcuts, menu glossary, import of PSD, AI/PDF and edits (OpenTimelineIO); pages in COMING-FROM | 1.1 | 1.5 pm | OpenTimelineIO (2017) |
| 851 | A gap table per release: after every new GIMP, Inkscape and Kdenlive (732) this page is refreshed, fixes go to the authors (787, 788) | 1.1, ongoing | 1 pm | — |
| | **Total** | | **about 17 pm** (1.0: 1.4; 1.1: about 15.5; part of 846 in 1.2) | |

## 6. Decisions (taken with the "Da", 17 December 2026, as proposed)

| # | Question | Proposal |
| --- | --- | --- |
| D1 | Steps 841 to 851 into the roadmap? | Yes; 841 and 845 in 1.0 with 727, the rest in 1.1 |
| D2 | darktable as the RAW room (a big program, but the best open one) or the lighter ART/RawTherapee? | darktable, with ART as the fallback |
| D3 | Natron and Blender as optional pro packages in NeoFilm? | Natron yes, Blender later (large) |
| D4 | Serbian print shops: do you have one or two we could send a test PDF/X to? | If yes, give the name; we send only when you say so |

## Sources

[GIMP 3.2 release notes](https://www.gimp.org/release-notes/gimp-3.2.html) · [Inkscape 1.5 release notes (in development)](https://wiki.inkscape.org/wiki/Release_notes/1.5) · [Inkscape colour management planning](https://wiki.inkscape.org/wiki/Color_Management_Planning) · [State of Kdenlive 2026](https://planet.kde.org/kdenlive-2026-04-18-state-of-kdenlive-2026/) · [Kdenlive 25.12](https://kdenlive.org/news/releases/25.12.0)
