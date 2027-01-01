# Music and everyday apps: HippoPlayer, qBittorrent, Hydrogen, trackers, the Neo CD player, Sonic Weapon

**English** · [Srpski](MUSIC.sr.md) · Plan, 27 November 2026, updated 29 November 2026

Decisions of the project owner, with what each one needs first. Licences are as found on 27 November 2026 and must be read again in the project's own files before any code is merged. NBPOS is GPLv3-or-later; a program under another licence ships as a **separate program** (see the rule in [AMIGA.md](AMIGA.md)).

**Scope: all eight items are [1.0].** None of them needs Neo hardware; they run on generic x86_64 and ARM PCs, first through Flatpak in the Linux box, later natively where it pays off. qBittorrent is also how Gramophone and the tracker fetch large free music collections, such as Creative Commons albums and module archives, with Lock limiting it to the download folder.

| # | Item | Licence (to re-check) | Plan | Needs first |
| --- | --- | --- | --- | --- |
| M1 | **HippoPlayer** as the audio engine of Gramophone | MIT and Apache per the Arch package; plugins such as UADE carry their own licences | Use the player core and its replay plugins for Amiga, C64 and chip formats. Neo's own front end (Gramophone) replaces its Qt window. Fits the "Paula mode" for MOD music in the specification | Audio driver and a software mixer; Linux box until the core is built natively |
| M2 | **qBittorrent** as the torrent app | GPL, version to be checked | Qt program, so it runs in the Linux box. Lock gives it network access and one download folder (the Letterbox), nothing else | Network stack, Linux box, Lock |
| M3 | **Hydrogen** drum machine | GPL-2.0-or-later | Separate program in the Linux box, audio through Neo's audio server | Audio server, Linux box |
| M4 | **Beatmaker with a language model** | to be chosen | A local model (no cloud) writes drum patterns from a text prompt and hands them to Hydrogen as a song file or MIDI. Always a preview first, always undoable. On an ordinary PC it runs on the CPU with a small model | M3, local-model runtime (also needed by Ask Neo) |
| M5 | **Tracker** (OpenMPT with features of Schism Tracker and MilkyTracker) | OpenMPT BSD-3-Clause; Schism and MilkyTracker GPL (to check) | **Decided 27 November 2026: a Neo tracker**, built on libopenmpt, that adds Schism's and MilkyTracker's keyboard workflow and features. OpenMPT itself is Windows-only; running it in the Windows box stays an optional fallback | Audio server, MIDI ports |
| M6 | **Mutual exchange** between tracker, Hydrogen and the beatmaker | n/a | Live MIDI between programs through named Exec-N ports (`midi.*`, plus USB MIDI devices). Stems as WAV files: each program exports to one shared Stems folder, others see new files at once (a Cabinet trigger) and can import them | M3 and M5, message ports (done) |
| M7 | **Disc mode, the Neo CD player** (a mode of Gramophone, not a new program) | libcdio GPL-3.0-or-later, GStreamer LGPL (to check) | Audio CD, files, internet radio and podcasts with the look of the 3DO and CDTV/CD32 players: spinning disc, cover art found by itself, Concert mode, rip to library; see below | Audio server, USB mass storage, Neo Kit |
| M8 | **Sonic Weapon, the sound system**, and the **music widget** with media keys ([WIDGETS.md](WIDGETS.md)) | ALSA LGPL/GPL, PipeWire MIT (to check) | One sound path from a Sound Blaster 16 to pro cards: HDA/AC'97/USB → ALSA → PipeWire, the best mode found by itself; Gramophone minimised is a widget; media keys and voice commands; see below | Linux driver domain, USB, Neo Kit |

**Since 28 November 2026** the beatmaker (M4) and the tracker (M5) are not separate programs: they live in Gramophone's **Production** mode, by the rule *grow a program before adding one* ([MORE-IN-EACH.md](MORE-IN-EACH.md), E4).

## M7: Disc mode, the Neo CD player (added 29 November 2026)

**Decision of the project owner, 29 November 2026:** a CD player with the look of the 3DO and the Amiga CDTV and CD32 players, and the functions those machines never had. By the rule *grow a program before adding one* it is **not a new program**: it is Gramophone's **Disc** mode, beside Library and Production. Put a CD in and Gramophone opens on it. **[1.0]**: it needs an ordinary USB or SATA optical drive, or no drive at all (disc images and files play the same way); nothing needs Neo hardware.

**Why.** The 3DO, CDTV and CD32 players were a pleasure to look at, full-screen and made for the sofa, but they could only play the disc in the drive. The CD players on the Amiga desktop systems went the other way: a small utility window with play, stop and a track number, no cover, often no track names. Disc mode keeps the looks and adds everything a music player can do today.

### Look

- **A spinning disc** in the middle: the cover art printed on it, it speeds up at play, slows down and stops at pause, the light reflection turns with it; it can be dragged to scrub through the track. Reduced motion (accessibility) shows a still disc.
- **Cover art and track names found by themselves:** from the disc's MusicBrainz Disc ID (TOC) with the Cover Art Archive for the picture; GnuDB as a fallback (freedb itself closed in 2020); CD-Text from the disc first when it has one. Found once, kept offline in the library; with no network the disc still plays with *Track 1, 2, 3*.
- **Concert mode:** full screen, made for the TV and the sofa: big cover, title, time, a projectM visualisation behind it or the light-show style of the old consoles; controls by keyboard, remote (the Linux CEC and IR keys) or game controller (A play/pause, shoulders previous/next track, as on the CD32 pad), shared with Arcade's controller setup. A screen saver never starts while Concert mode plays.
- **Lyrics overlay, optional and off by default:** synced lyrics line by line from a local `.lrc` file next to the album or from the open LRCLIB service; shown only, never shipped with NBPOS.
- Four skins to start with: *Platinum* (the default, with Dijana tapping her foot on the Bar), *CDTV* (black and silver), *CD32* (the blue and the pad buttons), *3DO* (deep space and light trails); original drawings in the spirit of those players, not copies.

### What it plays

- **Audio CD** (CD-DA) with CD-Text, **CD+G** karaoke graphics, **Video CD** handed to Cinema; mixed-mode CDs (a game with music tracks) show the music tracks and offer the data part to Arcade.
- **Files:** FLAC, MP3, Ogg Vorbis, Opus, AAC, WAV, AIFF, ALAC, and module music through HippoPlayer (M1); disc images (`.cue`/`.bin`, `.iso`, `.chd`) mounted by right-click, as in [MORPHOS.md](MORPHOS.md), play like a real disc.
- **Gapless playback** (no gap between live album tracks) and **ReplayGain** (all songs equally loud), through GStreamer.
- **Internet radio:** stations from the open radio-browser.info directory, saved as favourites, recorded to a file only where the station allows it.
- **Podcasts:** subscribe by feed address, episodes download in the offline queue shared with the News widget, the player remembers where you stopped. No account, no recommendations, no push.

### Physical CD

- **Auto-mount:** the disc shows on the desk as an icon with the album's name (*Audio CD: album name*) and in Cabinet; Neo DOS sees it as `CD0:`, with tracks as files (`CD0:Track01.wav`).
- **Eject** on screen, on the keyboard's eject key, by dragging the icon to the Bin (as on the classic Mac, where it never deletes anything) and `EJECT` in Neo DOS.
- **Rip to library:** one button, secure reading with libcdio-paranoia, a check against AccurateRip, FLAC (or Opus for the phone) with tags and the cover from MusicBrainz; the result is shown in plain words (*13 tracks, all accurate*).

### Inspired by

- Inspired by: 3DO CD Player (The 3DO Company, 1993; detail to be checked), Amiga CDTV Player (Commodore, 1991), Amiga CD32 audio CD player (Commodore, 1993).
- Inspired by: Virtual Light Machine on the Atari Jaguar CD (Jeff Minter, 1995) for the light show in Concert mode; Exact Audio Copy (Windows, 1998) and AccurateRip (2002) for secure ripping; CD-Text (Sony and Philips, 1996); the Eject by dragging to the Trash (classic Mac OS, 1984).

### Libraries and licences (to re-check)

libcdio and libcdio-paranoia (GPL-3.0-or-later and GPL), GStreamer (LGPL-2.1), projectM (LGPL-2.1), MusicBrainz data (core data CC0) and the Cover Art Archive (each image under its own terms), GnuDB, LRCLIB (lyrics are shown, never stored in the system), radio-browser.info.

### Coding steps 310 to 315 (about 6 person-months)

| Step | What |
| --- | --- |
| 310 | Audio CD: optical drive driver (ATAPI over SATA and USB mass storage), auto-mount, the disc icon, `CD0:`, Eject (screen, key, Bin, `EJECT`) |
| 311 | Disc ID, CD-Text, MusicBrainz, Cover Art Archive and GnuDB lookup, kept offline |
| 312 | Disc mode look: the spinning disc, the track list, the four skins, controller and remote keys |
| 313 | Concert mode: full screen, projectM and the light show, lyrics overlay (optional) |
| 314 | Gapless and ReplayGain, every file format, disc images, CD+G, Video CD to Cinema |
| 315 | Rip to library (paranoia, AccurateRip, FLAC/Opus, tags), internet radio, podcasts |

Needs first: the audio driver and audio server (step 1 of the order below), the USB mass-storage driver, Neo Kit; the network for the lookups (it plays without one).

**Demo and video (planned):** an HTML demo page *Neo CD player* (SR `neo-cd-plejer.html`, EN `neo-cd-player.html`) with the spinning disc, Concert mode and the four skins, and a short video, made at the next render milestone, not now.

## M8: Sonic Weapon, the sound system (added 29 November 2026)

**Decision of the project owner, 29 November 2026.** Motto: **"Low end sound chip required, best sound given always."** Any sound chip works, from a Sound Blaster 16 to a modern pro audio interface, and NBPOS always gives the best sound that chip can make, without the user choosing drivers, sample rates or buffers. **[1.0]**: it runs on ordinary PCs and the Raspberry Pi 5; no Neo hardware.

**How it is built (the chain):** sound chip → driver (Intel HDA, AC'97, USB Audio Class 1, 2 and 3, Sound Blaster 16 and compatibles, HDMI and DisplayPort audio from the graphics card, Bluetooth A2DP and LE Audio, pro cards) → the ALSA layer in the Linux driver domain → **PipeWire** as the one audio server for Neo programs and Linux box programs alike (PulseAudio and JACK programs work through it) → every program. Neo programs see one small audio API on top of this, in the way the Amiga's AHI gave every program one way to every sound card.

- **Finds the card by itself and picks the best mode:** the highest bit depth and sample rate the chip really does (no needless resampling: a 44.1 kHz CD stays 44.1 kHz on a card that can), the right channel layout (stereo, 5.1, 7.1), and the output that is plugged in (jack sensing on HDA: headphones in, speakers off).
- **Two profiles, chosen for you:** *Everyday* (larger buffer, saves power, no crackle on a slow PC) and *Studio* (small buffer, low latency, for Gramophone Production, Hydrogen, the tracker and Decks); Studio turns on by itself when a music program opens an input or MIDI port, and goes back after.
- **Pro cards:** multichannel USB and PCIe audio interfaces (the kind that need ASIO on Windows) work as class-compliant devices through ALSA and PipeWire's pro-audio profile, all inputs and outputs by name, at low latency; a card that needs a firmware or a mixer panel of its own says so in plain words in Settings › Sound.
- **Old and small chips get the best too:** a mixer in floating point, dithering to the chip's real bit depth, software volume when the chip has none, a 2x oversampled resampler only when it is needed; a Sound Blaster 16 in an old PC plays at its best 16-bit 44.1 kHz stereo, a Raspberry Pi 5 through HDMI or a USB DAC.
- **Retro sound modes as engines, not as drivers:** "Paula mode" for MOD music (from the specification) and HippoPlayer's chip engines (M1) run in software on any card.
- **One volume and one panel:** Settings › Sound shows the card, the mode it runs in (*24 bit, 96 kHz, stereo, Everyday*), every program's volume, and a test tone; the media keys and the music widget ([WIDGETS.md](WIDGETS.md), W3) control the same volume.
- **Neo DOS:** `AUDIO` lists the cards and the active mode; `AUDIO TEST`, `VOLUME`; an `AUDIO:` handler for scripts (`COPY song.wav AUDIO:`), in the AHI way.

### Inspired by

- Inspired by: Amiga AHI, the Audio Hardware Interface (Martin Blom, Amiga, 1996), ALSA (Linux, 1998), PipeWire (Wim Taymans, Linux, 2017), JACK (Linux, 2002) for the low-latency studio path, the Sound Blaster 16 (Creative Labs, 1992) as the low end it must serve well.

### Coding steps 331 and 332 (about 7 person-months)

| Step | What |
| --- | --- |
| 331 | Sonic Weapon core: HDA, AC'97, USB Audio Class and HDMI audio through the Linux driver domain and ALSA; PipeWire as the audio server; the Neo audio API; detection of the card and its best mode; Everyday and Studio profiles; jack sensing |
| 332 | Pro cards (multichannel USB/PCIe, pro-audio profile, low latency), Sound Blaster 16 and old chips, Bluetooth A2DP and LE Audio, the floating-point mixer with dithering, Settings › Sound, `AUDIO` and `AUDIO:` in Neo DOS, tests on the Threadripper PC (onboard HDA, Arc B580 HDMI) |

This is step 1 of the order below, the audio driver and audio server everything else needs. The music widget and the media keys (steps 325 to 330) are in [WIDGETS.md](WIDGETS.md).

**Demo and video (planned):** shown in the *Widget mode* demo (Settings › Sound and the mode line), video at the next render milestone.

**Theme skins and visualisations (added 29 November 2026):** every theme may skin Gramophone and bring one visualisation of its own style (Boing for Platinum, Paula scope for Workbench, Border stripes for Spectrum and so on); shown in Gramophone, Concert mode and the music widget. Full list in [WIDGETS.md](WIDGETS.md), W4.

## M9: skins and one visualisation per theme (added 30 November 2026)

Every theme can now skin Gramophone (and the Clock, Calculator, Meter, Neo DOS and Cabinet's toolbar) and bring **one visualisation of its own** for the player view and Concert mode, next to the projectM presets: Steam Organ (Brass Works), Pirate Signal (Anarcho), Platinum Ball (Neo Silver), Copper Bars (Workbench), Border Stripes (Spectrum) and more. Gramophone also gets **Station**, a local stream for the home, school or club network. Step 1042 and 1046; see [RETROFUTURE.md](RETROFUTURE.md), sections 4.5 and 5.

## M10: Wave (Talas), Gramophone's Edit mode (added 17 December 2026, step 867)

The owner asked (17 December 2026) for a central audio editor **based on Audacity**, with *"something smart that Cool Edit, WaveLab and Sound Forge had"*. By the rule *grow a program before adding one* it is **not a new program**: it is Gramophone's **Edit** mode, beside Library, Production and Disc. The Audacity engine does the work (GPL-2.0 or later, to be checked); Neo adds the Neo Kit window, the menus and the ideas below. Step 867: the core in 1.0 (2 pm), the "smart" tools in 1.1 (1.5 pm). Today Wave runs on our own `neo-wave.library`; step **1339** (1.1, 2 pm, adopted 24 December 2026) puts the Audacity engine behind it for multitrack, long files at full rate, more formats, the whole effect library, Nyquist, LV2 and VST3, repair tools, spectral editing and unlimited undo, while `neo-wave` stays the quick native path.

### What we take from the classics

| Idea | What it does in Wave | Inspired by (source, platform, year) | Version |
| --- | --- | --- | --- |
| Live preview of an effect | Hear the effect while you turn its knobs, before *Apply*; bypass button | Sound Forge (Sonic Foundry, Windows, 1993) | 1.0 |
| Work in the background | Long effects and saving run in the background with a progress bar; you keep listening and editing elsewhere | Cool Edit (Syntrillium, Windows, 1996, to be checked) | 1.0 |
| Snap to zero crossing, trim silence | Cuts land on zero crossings (no clicks); *Trim silence* at the start and the end | Sound Forge (1993) | 1.0 |
| Fades with curves | Fade in and out, crossfade, with linear, logarithmic and S curves drawn on the wave | Sound Forge (1993); Cool Edit (1996) | 1.0 |
| Markers and regions | Markers and named regions in a list; *Save each region as a file* (cuts a long recording into tracks) | Sound Forge regions list (1990s); WaveLab (Steinberg, Windows, 1995) | 1.0 |
| Spectral view and spectral repair | Switch the wave to a spectrogram, select a cough, a whistle or a phone ring by time and frequency and remove it | Cool Edit spectral view (Syntrillium, 1996, to be checked); Adobe Audition spectral editing (2000s, to be checked) | 1.1 |
| Noise print | Select a few seconds of pure noise, *Learn noise*, then remove it from the whole file | Cool Edit noise reduction (1996, to be checked) | 1.0 (Audacity already has it) |
| Restoration | Click, pop and crackle removal for records and tapes, hum filter 50 Hz (Europe) and 60 Hz | Sound Forge Noise Reduction plug-in (1990s); WaveLab restoration (to be checked) | 1.1 |
| Smart loudness | Normalise to loudness, not only to peak: EBU R128 and LUFS targets (streaming, radio, podcast presets), true peak limit; a loudness meter | WaveLab (Steinberg, from the 2000s, to be checked); EBU R128 (2010) | 1.1 |
| Mastering chain | A chain of effects saved as a preset (EQ, compressor, limiter, dither) and used on any file | Sound Forge Plug-in Chainer (1990s); WaveLab Master Section | 1.1 |
| Batch processing | Run a chain, a format conversion or loudness on a whole folder; also as Neo DOS `WAVE BATCH <folder> CHAIN=<preset>` | Sound Forge Batch Converter; WaveLab Batch Processor (to be checked) | 1.1 |
| Montage to disc | Order tracks, gaps and crossfades, then burn an audio CD or write a disc image through step 869 | WaveLab Audio Montage (Steinberg, 2000s) | 1.1, after 869 |
| Pencil | Redraw a single click by hand at sample zoom | Cool Edit and Sound Forge (1990s) | 1.0 (Audacity already has it) |
| Macros | Record what you did as a Neo BASIC macro (`neo-basic.library`, step 865, 1.0) | Sound Forge scripting (2000s); Cool Edit scripts (1990s, to be checked) | 1.1 |

### Moving sound between Gramophone's modes (added 17 December 2026, part of step 867)

Until now only Production had an exchange (M6: MIDI ports and a shared Stems folder). With Edit, all four modes share one path, so nothing is copied by hand:

| From › to | How | What happens to the file |
| --- | --- | --- |
| Library › Edit | right click on a song › *Edit in Wave*, or drag it onto the Edit tab | Wave opens the original; *Save* writes a new version next to it (Time Traveller keeps the old one), *Save as* makes a copy |
| Disc › Library or Edit | *Rip to Library* (secure rip, step 869), then *Edit*; or rip straight into Edit | a FLAC in the Library, with the disc's names and cover |
| Edit › Production | *Send to Production*: the selection or the whole file goes in as a sample or a stem | a link in the project, not a copy; `SAMPLES:` and the Stems folder of M6 are the same place |
| Production › Edit | right click on a sample or a bounced stem › *Edit in Wave*; on save, Production reloads it | one file, used by both |
| Edit or Production › Library | *Add to Library* (export with loudness preset, step 867 smart tools) | a new song in the Library with tags |
| Library, Edit or Production › Disc | *Add to disc montage* (WaveLab-style montage, then burn through step 869) | the montage only points to the files until the burn |

Under it: one **shared clip list** (Gramophone › *Clips*, also a panel in every mode) holds the last 50 selections and files; dragging between modes and to other programs (NeoFilm, Quill, Letter) goes through the system Clips (steps 215 to 221) and Smart Drop. Files are never duplicated inside Gramophone: every mode points to the same file on disk, a copy is made only on *Save as* or on export. Neo DOS: `GRAMOPHONE SEND <file> TO EDIT|PRODUCTION|LIBRARY|DISC`.

### Giving back to Audacity

The same upstream rule as for GIMP, Inkscape and Kdenlive (steps 787 and 788, [UPSTREAM.md](UPSTREAM.md)): Neo add-ons for Audacity first (Nyquist plug-ins, macros, presets), what they cannot do goes to Audacity as a patch, a fork only if refused. Wave's About says *Built on Audacity (GPL), Neo add-ons: n, accepted upstream: n*.

### What we skip

| Idea | Why |
| --- | --- |
| Multitrack mixing inside the editor (Cool Edit Pro, 1997) | That is Gramophone's Production mode and Neo Studio in 1.2; Wave stays an editor for one file |
| Video track and DVD authoring (Sound Forge) | Video belongs to NeoFilm; discs to step 869 |
| Closed plug-in formats first | LV2 and CLAP first, LADSPA for old effects; VST3 only after its licence is checked |
| Cloud "AI" restoration | No company cloud in Neo; a local open model could come with the Neo Assistant in 1.2 |

**Menu:** pull-down Gramophone › Mode › Edit; right click on a sound file › *Edit in Wave*; start menu › Music › Wave. **Neo DOS:** `WAVE <file>` (SR `TALAS`), `WAVE BATCH`. **Serbian angle:** loudness presets for RTS and Radio Beograd (the EBU R128 standard Serbian broadcasting follows, to be checked), menus in Latin and Cyrillic, and a *Cut a cassette into songs* guide for family tapes from the Yugoslav years.

**Code (17 December 2026, first part of 867 and the first code of 871 and 872, moved forward):** `user/neo-wave` (`neo-wave.library`) and Neo DOS `TALAS` (`WAVE`): open WAV (8 to 32 bits, mono or stereo, any rate) into 16-bit mono at 24 kHz, 20 seconds for now; VIEW, PLAY (through the kernel's hardware call 40), CUT, KEEP, SILENCE, FADE IN/OUT with linear, log and S curves, GAIN, NORMALIZE, REVERSE, ECHO, TRIM silence, one UNDO, SAVE; cuts snap to zero crossings. `RITAM` (Ritam 8, eight voices made from nothing) and `KISELINA` (Kiselina 3, saw through a resonant filter with accent and slide) write into the same sound; both names are working names. `SAMPLES LIST | MAKE | <name>`: twelve CC0 sounds made by these synths in `SAMPLES:` (DH0:samples/) with CREDITS.txt. Pull-down View › Gramophone › *Edit sound (Wave)* and *Ritam 8*. Not yet: the Audacity engine and the Gramophone window (with the Linux box), FLAC/OGG/MP3/AIFF/8SVX, markers, spectrum, recorded samples (people's voices, Serbian shouts).


**Code (17 December 2026, second part of 867):** markers and regions (`TALAS MARK <name> <place>`, `TALAS REGION <name> <from> <to>`, `TALAS MARKS`, `TALAS UNMARK <name>|ALL`), kept in the WAV's `cue ` and `LIST`/`adtl` chunks so Audacity, Sound Forge, WaveLab and Reaper read them; they follow CUT, KEEP, TRIM and REVERSE, and every place can be a marker's name (`TALAS PLAY verse`, `TALAS CUT drop drop.end`). `TALAS SPLIT <folder/>` saves each region as its own file. **Live preview**: `TALAS TRY <effect> [AT from to | AT region]` plays the effect on a copy of at most five seconds and changes nothing, `TALAS BYPASS` plays the same part without it, `TALAS APPLY` puts it on the whole sound. **Work on many files**: `TALAS BATCH <pattern> <effect>` runs an effect on every WAV the pattern finds, with a progress bar, into a `talas/` folder beside them; the open sound is set aside (TALAS UNDO brings it back). Pull-down View › Gramophone › *Markers and regions (Wave)*. Not yet: true background work while you keep editing (it needs the Gramophone window and a second thread; today BATCH shows its progress and you wait), the preview while a knob turns (the window), markers in the wave view.

## M11: Production as a mini DAW (added 17 December 2026, steps 885 to 888)

Next to FL Studio, Production was strong in retro and smart parts (tracker, Amiga formats, beatmaker with a local model, 808/303) and weak in classic DAW parts. The owner chose *"a mini DAW"*: piano roll, arrangement with automation, a mixer with plug-ins, a sound map and open project exchange, on the LMMS core, in Gramophone, under the upstream rule. Steps and estimates: [ROADMAP-1.0.md](ROADMAP-1.0.md), 885 to 888. The larger pro parts were adopted the same day (*"Yes, write all"*): multitrack recording on Ardour (889), the instrument and effect pack (890), controllers and Ableton Link (891) in 1.1, local stem separation and tempo tools (892), notation and DJ (893) in 1.2.

| | Production after 885 to 888 | FL Studio |
| --- | --- | --- |
| Piano roll, patterns, playlist with automation | yes (885) | yes |
| Mixer with inserts and sends | yes (886) | yes |
| Plug-ins | LV2, CLAP, VST3 (886) | VST, its own |
| Tracker, MOD/XM/IT, Amiga feel | yes | no |
| Drum patterns from a description, local model | yes (M4) | no |
| Audio editor | Wave (867) | Edison |
| Price and openness | free, GPL, no cloud | paid, closed |

**Coded, first part (round 91, 31 December 2026):** Production is Neo's own program with its own sound (`neo-studio.library`), not LMMS; four tracks, patterns, a song of up to 64 bars, automation of loudness, a mixer, WAV, tracks and MIDI out, MIDI in. Plug-ins and audio clips wait for the Linux box. The manual: [manual/PRODUCTION.md](manual/PRODUCTION.md).

**Sonic Catcher, first part (round 92, 31 December 2026):** `CATCH` records from the sound card's microphone and line inputs and from USB microphones, 48 kHz stereo or 24 kHz mono, 16 bits. Neo listens only while the window is open or a command records. The manual: [manual/CATCHER.md](manual/CATCHER.md).

## M12: Hi-Fi line, MP3, visualisers and the folder chooser (added 30 December 2026)

**The new name** (the owner on the card, 30 December 2026: *"Hi Fi Sound Box + Sonic Catcher"*): the music program is now **Hi Fi Sound Box** (`SOUNDBOX`; `GRAMOPHONE` stays as an old name), and its recording part, multitrack recording and the microphone (889, 1475), will be **Sonic Catcher**. Wave (Talas) stays the editing mode. Older parts of this file still say Gramophone.

The owner (27 December 2026): *"Where is the file selector? It plays WAV now; when do MP3 and the visualisers come? Offer an alternative Gramophone skin as a hi-fi line; the turntable stays only for Roots."*

| What | How | Neo DOS |
| --- | --- | --- |
| **Hi-Fi line** | the default skin in every look but Roots: a black and silver deck front, an amber display with the track and the time, two level bars, the visualiser in its own window; the desk tile follows (a small deck with the display) | `GRAMOPHONE SKIN HIFI`, `GRAMOPHONE SKIN LOOK` (Roots: the turntable, the rest Hi-Fi) |
| **MP3** | MPEG-1 and 2 Layer III, CBR and VBR (Xing/Info), ID3 tags skipped, mixed to 24 kHz like WAV; 5 seconds forward and back, the kept place | `neo-wave.library` `mp3` (the decoder: nanomp3-core, a safe Rust port of minimp3, vendored) |
| **Visualisers** | **V** switches: the disc (Hi-Fi: the display), the spectrum (16 bands, 60 Hz to 9.6 kHz, LED colours), the wave (oscilloscope) of what is heard now; kept in `ENVARC:gramvis` | — |
| **Folder chooser** | **O** or the *O folder…* button: *Play this one*, up, the disks, the folders with their number of tracks | `GRAMOPHONE <folder>` as before |

FLAC, OGG and Opus came with step 1531 (round 103). Not yet: the CD drive, playlists across folders. Inspired by: Winamp (1997), AmigaAMP (1999), the ASL requester (1990), 1980s hi-fi stacks (and Gorenje's own hi-fi line).

## M13: your music from everywhere, and the holes in local playback (adopted 31 December 2026, steps 1530 to 1551)

The owner (31 December 2026) asked how Hi Fi Sound Box can work better with the online sources people already use, and to close every hole in local playback. The full table of 22 steps, the estimates and the legal notes are in [ROADMAP-1.0.md](ROADMAP-1.0.md) (*Your music from everywhere*). In short:

| Hole or source | Today on main | Step | Version | About |
| --- | --- | --- | --- | --- |
| Sound quality | **done, first part (round 103)**; before: 16-bit mono, 24 kHz | 1530 full stereo at the file's rate | 1.0 | 1.5 pm |
| FLAC, Ogg, Opus | **done, first part (round 103)** | 1531 | 1.0 | 2 pm |
| AAC, ALAC, AIFF, WavPack, DSD | not yet (AAC patents to check) | 1532 | 1.1 | 1 pm |
| Tags and covers | **read since round 125** (title, artist, album, genre, year, cover); no editor yet | 1533 (with old Serbian encodings fixed), 1535 editor and lookup by sound | 1.0, 1.1 | 3 pm |
| Library | **first part (round 125)**: music of all disks by song, album, artist, genre and folder, with search | 1534 | 1.0 | 2 pm |
| Playlists and queue | none across folders | 1536 | 1.0 | 1 pm |
| Pause and go on after a restart | one place in `ENVARC:gramplace` | 1537 whole queue, place per book and episode | 1.0 | 0.5 pm |
| Import from USB, players, phones | folder on `USB0:` only | 1538 import and *stick for the car*, 1539 sync | 1.0, 1.1 | 2 pm |
| Equaliser, headphones, audiobooks | none | 1540, 1541 | 1.0 | 1.5 pm |
| Own server, NAS, home network | none | 1542 OpenSubsonic and Jellyfin, 1543 SMB/NFS/WebDAV, UPnP, MPD remote | 1.1 | 3.5 pm |
| Radio and podcasts | planned in 315 and 1346 | 1544 radio on the Map, 1545 OPML and Podcast Index, 1546 sync with the phone | 1.0, 1.1 | 2.5 pm |
| Free and legal music | none | 1547 Jamendo, FMA, Internet Archive, Musopen, Bandcamp purchases | 1.1 | 1.5 pm |
| Streaming services | none | 1548 history, 1549 lists from the service's data export, 1550 official programs with Neo's mini player and keys (MPRIS) | 1.1 | 4 pm |
| The phone plays through Neo | none | 1551 AirPlay receiver and Bluetooth speaker | 1.2 | 1.5 pm |

**Not possible, and why:** Spotify, Apple Music, Tidal, Deezer, Amazon and YouTube Music cannot play inside Hi Fi Sound Box. Spotify's Web API in Development Mode serves at most 5 users with Premium (since February 2026) and wider access needs a business with 250 000 monthly users; every service protects full tracks with DRM (Widevine, FairPlay), and breaking it is circumvention (ZASP art. 208, EU 2001/29 art. 6). Unofficial clients (librespot) and YouTube downloaders break the services' terms and are not shipped. Neo works with the user's own data exports, the official programs in the Linux box and open services instead. **Together: 1.0 +12 pm, 1.1 +14 pm, 1.2 +1.5 pm, 27.5 pm in all (estimate).**

## Order

1. Audio driver and audio server: Sonic Weapon, M8, steps 331 and 332 (everything below needs sound).
2. M1 HippoPlayer in Gramophone, the first audible result.
3. Network, Linux box, then M2 qBittorrent.
4. M3 Hydrogen, M5 tracker, M6 exchange, then M4 the beatmaker.
5. M7 Disc mode (steps 310 to 315); its file and radio parts can start right after step 2.

## Sound by level: SB16, AWE32, AWE64 / EAX / 5.1

The sound requirements use the Sound Blaster names as a measure of what you hear: **Minimum** = SB16 level (16-bit stereo, 44.1 kHz, software MIDI), **Optimal** = AWE32 level (EMU8000-style wavetable, 32 voices, SoundFonts, reverb and chorus; the AWE32 had no EAX), **Maximum** = AWE64 / EAX / 5.1 level (64+ voices, EAX-style rooms through OpenAL Soft, 5.1/7.1, low latency). All of it goes through Sonic Weapon on any modern chip; ISA cards are only emulated in the Arcade (DOSBox, 86Box). What each card really had, and **native ASIO** (the ASIO 2 interface built into Sonic Weapon, steps 1048–1050), are in [REQUIREMENTS.md](REQUIREMENTS.md#3-sound-what-the-sound-blaster-names-mean-here).

## Open questions

- Which Neo audio API do the Linux box programs see (PipeWire-compatible, as the specification says)?
- Build HippoPlayer's core natively on Neo, or keep it in the Linux box for good?
- Concert mode on the TV: HDMI-CEC remote keys through the graphics driver or a USB CEC adapter?
- Which model, and how large, for M4 on an ordinary processor (from a Raspberry Pi 5 to a Ryzen 5 3600)?

## Concept hardware (separate)

> A sound chip on the concept computers (Neo 500, 2000, 4000, NeoPocket; concept hardware, not needed) would only make these programs faster ([CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)).

## State, 10 December 2026 (step 331, first part)

`SOUND` shows the best mode the converters share and whether a jack is plugged in; `SOUND STUDIO` plays in the best mode (up to 96 kHz, 24 bits for now), `SOUND EVERYDAY` in 48 kHz, 16 bits; the choice is kept in `ENVARC:sound`.
