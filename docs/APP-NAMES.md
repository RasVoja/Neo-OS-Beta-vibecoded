# App names and credits: what each program is based on

**English** · [Srpski](APP-NAMES.sr.md) · Rule, 27 November 2026

## The rule

1. **Simple names.** A program carries a short everyday name (Quill, Cabinet, Album), not the upstream name.
2. **Say what it is based on.** Wherever the program introduces itself, it also names its base:
   - **Splash screen:** the Neo name and one small line, for example "based on LibreOffice Writer".
   - **About:** the base program and its version, its licence, a link to the upstream source, and what Neo changed.
   - **Help:** the first page is "What this program is based on", with the same facts and a thanks to the authors.
   - **Documentation and the Treasury entry:** the same line, in the same words.
3. **Third-party programs that are not rebuilt keep their own name** (for example Wesnoth, Hydrogen). They still get the "based on" line, written as "made by".
4. Credits are kept in one file per program (`CREDITS`), and all four places read it, so they cannot disagree.
5. A program under a different licence is a separate program (see [AMIGA.md](AMIGA.md)); its licence text is shown in About.

**Our programs, not the plain ones** (the owner, 17 December 2026): where Neo has its own modified program, the Treasury, the Installer, the start menu and the promo offer only the Neo version, never the plain upstream program beside it; the base is still named and thanked. What each one adds and why it is easier: [UPSTREAM.md](UPSTREAM.md#our-programs-not-the-plain-ones).

## Names

Taken from the specification; the rows from NeoFilm down are the November 2026 additions. NeoFilm and NeoPhoto were called FilmCraft and PhotoCraft until 4 December 2026 ([CREATIVE-APPS.md](CREATIVE-APPS.md), Names).

| Neo name | Does | Based on |
| --- | --- | --- |
| Cabinet | files | Haiku Tracker, libarchive, GVfs |
| Voyager (was Browser; name decided 17 December 2026, inspired by Voyager, Amiga, 1997) | web | WPE WebKit, Epiphany parts |
| Letter | mail: HTML writing, templates, previews, rules (earlier working name Pigeon; inspired by YAM, Amiga 1995, and Iris, MorphOS) | Geary core, lettre, Sequoia-PGP (see [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md)) |
| Quill | writing: plain text, Markdown and HTML modes; export HTML, PDF, EPUB; send as mail | Neo's own program (not the LibreOffice core): own DOCX, ODT and RTF reader and writer in Rust from 1.0 (step 766), pulldown-cmark, WPE WebKit; *Open in LibreOffice* for the hard cases (see [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md)) |
| Abacus | spreadsheets | LibreOffice Calc (Neo GUI over LibreOfficeKit in 1.1; the Neo face of LibreOffice first, step 1090) |
| Canvas, Stage | drawing, slides | LibreOffice Draw, Impress |
| Reader | PDF, EPUB, MOBI, comics; PDF notes, merge and split; bookshelf | Poppler, Foliate, qpdf |
| Album | photo viewer and organiser | gThumb, with a Neo Kit interface |
| Gramophone | music: clean library with genre bins, visualisations and skins | GStreamer, HippoPlayer, projectM; Disc mode (the Neo CD player) with libcdio (see [MUSIC.md](MUSIC.md), M7) |
| Cinema | video | mpv |
| Wave | audio editor | Audacity engine |
| Calendar | notes, calendar | Evolution Data Server, CalDAV |
| Keyring | passwords | KeePassXC format |
| Arcade | games, retro | RetroArch, libretro, MAME, DOSBox, ScummVM, FS-UAE |
| Neo BASIC | first programs | SmallBASIC core, grown with SuperBASIC, Toolkit II, NextBASIC and BASIC 65 ideas ([NEO-BASIC.md](NEO-BASIC.md)) |
| Time Traveller (was Keeper, then DeLorean in the plan) | backup and restore ([BACKUP.md](BACKUP.md)) | tar and zstd, PAR2, Btrfs snapshots; ideas from Amiga Backup 3 and Time Machine |
| NeoFilm | video editing, the default video program: proxies, FFV1 master, AV1 delivery, hardware encoding (see [CREATIVE-APPS.md](CREATIVE-APPS.md)) | Kdenlive and MLT, FFmpeg (later a Neo Kit interface) |
| NeoPhoto | image editing and drawing | GIMP and Inkscape (later a Neo Kit interface) |
| Tracker (now a mode of Gramophone) | module music, inside Gramophone's Production mode, not a separate program since 28 November 2026 ([MORE-IN-EACH.md](MORE-IN-EACH.md)) | libopenmpt, with ideas from Schism Tracker, MilkyTracker and ProTrekkr |
| Drums | drum machine | Hydrogen |
| Torrent | downloads | qBittorrent |
| Kart, Empires, Blocks, Bubbles, Wesnoth | games | SuperTuxKart, 0 A.D., Luanti, Frozen Bubble, Battle for Wesnoth (see [GAMES.md](GAMES.md)) |
| DreamCatcher | mind map, document organiser, workflow companion | Ideas from Minder, VYM and Heimer, FreeMind format, Yjs or Automerge for live editing (see [DREAMCATCHER.md](DREAMCATCHER.md)) |
| Channel | YouTube and PeerTube without adverts or account | FreeTube, later yt-dlp and mpv (see [TOGETHER.md](TOGETHER.md)) |
| Meeting | video calls, classrooms | Jitsi Meet |
| Broadcast | screen recording, streaming | OBS Studio |
| Decks | DJ mixing | Mixxx |
| Quill Together | one document written by several people on the local network | Quill with a CRDT layer; Collabora Online for full office documents |
| Caretaker | system monitor: tasks, processor, memory, temperature (see [TASKS.md](TASKS.md)) | Neo's own, ideas from Haiku's Process Controller and the Windows Task Manager |
| Map | offline maps, routes, every address a place (see [MAP.md](MAP.md)) | Organic Maps engine, OpenStreetMap data, libpostal |
| Installer | puts NBPOS on a disk, with partitions, a plan in words and undo (see [INSTALLER.md](INSTALLER.md)) | Neo's own; GPT and NTFS resizing through the Linux box (ntfsresize) |
| Neo Plumber | sends a file, URL or address to the right program | Plan 9's plumber (see [PLAN9.md](PLAN9.md)) |
| School Bell | school adventure game | Original, a homage to *Skool Daze* (ZX Spectrum) |
| Spectrum box | ZX Spectrum emulator in Arcade | Fuse |
| SchoolDesk | class tasks, due dates, discussion; class view and screen broadcast | Neo's own, ideas from Kolibri and Moodle; Veyon for the class view (see [EVERYDAY-APPS.md](EVERYDAY-APPS.md), [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md)) |
| Talk | chat on the local network with no account, pictures inline, files by drag and drop, optional XMPP or Matrix bridge (look inspired by WookieChat, Amiga) | Avahi (mDNS), LocalSend protocol, Noise; XMPP or Matrix bridge (see [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md)) |
| Weather | forecast widget and program, radar | Open-Meteo, national weather services |
| Collection | catalogue of your music, films, books, games | SQLite, MusicBrainz; Discogs and TMDB optional |
| VideoCraft | video converter, batches and presets; its engine is behind *Convert to…* on every video | HandBrake, FFmpeg |

The Serbian names of the system programs (Ormar, Pero, Abakus and so on) stay as in the specification.
