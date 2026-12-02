# Widget mode: every program has a small face

**English** · [Srpski](WIDGETS.sr.md) · Plan, 29 November 2026

**Decision of the project owner, 29 November 2026:** not only iconify. Every native Neo program, and every supported program in the Linux box that can, has a **widget form**. Minimise it and it does not go away as an icon: it becomes a small live widget on the desk that you can click and use. The music player is the first and the model example: minimised, it is a small player on the desk, like the music widget on a phone's home screen.

**Scope: [lite].** Widget mode needs only the Neo desk and Neo Kit; it runs on ordinary x86_64 and ARM PCs (a Raspberry Pi 5, a Zen 2 or 10th-generation Intel PC). No Neo hardware.

## How it fits what is already planned

- A **tile** (Pločica, see the specification part 8i and [FEATURES.md](FEATURES.md)) already has three faces: small, large and window. Widget mode turns this around: a **program** gets a small and a large face too, so a program and its tile are one thing, not two. The specification calls a tile made from a program a *replicant*; widget mode makes that the normal way, not a special one.
- **Iconify to the desk** (K6 in [LOOK-AND-KIT.md](LOOK-AND-KIT.md), step 228) stays for programs with no widget face and as a choice: Alt-click the minimise gadget for an icon, a plain click for the widget.
- By the rule *grow a program before adding one* ([MORE-IN-EACH.md](MORE-IN-EACH.md)) there is **no separate widget app**: the music widget is Gramophone, the weather widget is the Weather tile, the timer widget is Clock.
- Widgets sit on the desk or on the **widget layer** (Unique feature 1 in [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)); you drag them where you want, they remember their place per monitor ([MULTI-MONITOR.md](MULTI-MONITOR.md)).

## W1: widget mode for programs

- **Minimise means widget** for a program that has a widget face; the Bar button stays, so the program can still be found there. One setting per program: *Minimise to: widget / icon / the Bar only*.
- **Small and large face:** small is one row (for example a timer, a download speed, a song title); large is a card with the most used controls. Double-click or the widget's corner brings the full window back, where it was.
- **Clickable and live:** buttons, a slider, a text field work in the widget itself; the program keeps running, nothing is restarted.
- **Declared by the program:** a Neo Kit program says in its manifest which controls go on its widget face (a small layout with the same gadget classes, so it follows the theme by itself). The same information sits in the program's icon as **tool types** (`WIDGET=large`, `WIDGETPOS=right`), so you can change it from Cabinet's *Information* without touching the program.
- **Linux box programs:** a program that speaks MPRIS (media players) or shows a tray item gets a generic widget face from Neo; others go to an icon as before.
- **Light on the machine:** a widget redraws at most once a second unless it is playing or being used, and a hidden widget does not redraw at all; tile limits from the specification (8 MB, isolated process) apply to the widget part.
- **Accessibility:** every widget control has a name and role over AT-SPI2, and keyboard focus reaches widgets with Neo+W (already the desk key for widgets, step 130).
- **First programs with a widget face:** Gramophone (W2), Clock and timer, Calendar, Notes, Meter, Weather, Calculator, Letter (unread count), Talk (who is online), qBittorrent in the Linux box (download speed), FilmCraft and *Convert to…* (progress of a render), Cinema (a small player).

### Inspired by

- Inspired by: BeOS Replicants (Be Inc., BeOS R3, 1998; a part of a program dragged out to live on the desk), Android home screen widgets (Google, Android 1.5, 2009), Amiga Workbench tool types (Commodore, 1985; settings kept in a program's icon).

## W2: the music player widget

Gramophone minimised is a small player on the desk, like the music widget of a phone's home screen.

- **Small face:** cover art, title and artist, play/pause, next and previous.
- **Large face:** a bigger cover, a seek bar, volume, shuffle and repeat, the next song, a heart for favourites; dragging the cover left and right goes to the previous and next song.
- **Looks per theme:** the widget follows the active look: Platinum (the default, with a small spinning disc from Disc mode), Workbench, Ambient, GEOS, Spectrum, Gold Cabinet, ICE ([THEMES.md](THEMES.md)); plus player **skins** of its own: *Pocket* (a tall portable player card), *Deck* (a cassette deck), *Classic* (a small bar player with a spectrum analyser).
- **Always the same player:** it is Gramophone, so it plays the library, Disc mode CDs, internet radio and podcasts ([MUSIC.md](MUSIC.md), M7) and modules through HippoPlayer (M1).
- **One player for everything that plays:** a Linux box player (Spotify, Strawberry, a browser tab) that speaks MPRIS shows up in the same widget with its own cover, so there is one music widget, not one per program.
- **Next to the clock:** a one-line version (title and play/pause) can sit on the Bar next to the clock (W3).

### Inspired by

- Inspired by: Winamp (Nullsoft, Windows, 1997; small skinnable player and the windowshade mode), AmigaAMP (Amiga, 1997; to be checked), the Marshall London phone and its music player on the home screen (Marshall, 2016; to be checked), the iPod (Apple, 2001) for the cover and one-touch controls.

## W3: multimedia keys, the software keys and voice

Motto: **Music everywhere, always.**

- **Keyboard keys:** the USB HID **Consumer Page** (usage page 0x0C): Volume Up, Volume Down, Mute, Play/Pause, Next, Previous, Stop, plus Shuffle and Repeat where a keyboard has them, and Eject (Disc mode, M7). Also the same keys from Bluetooth keyboards and headsets (AVRCP), and the media keys of game controllers and remotes shared with Concert mode.
- **They go to the right program:** to the player that played last (Gramophone, Cinema or an MPRIS player in the Linux box), never to the window that happens to be in focus. A small on-screen sign shows the new volume or song for a second, in the theme's look; reduced motion shows it without animation.
- **The software version:** a mini widget with the same buttons (previous, play/pause, next, shuffle, repeat, volume) that can sit next to the clock on the Bar, in the Neo menu, or float on the desk. For keyboards without media keys: Neo+P play/pause, Neo+[ and Neo+] previous and next, Neo+F10 mute, Neo+F11 and Neo+F12 volume down and up (to be checked against the desk's key map; Neo+Tab, H, W, F, M and N are taken).
- **Neo DOS:** `PLAY`, `PAUSE`, `NEXT`, `PREV`, `VOLUME 40`, `VOLUME UP`, `SHUFFLE ON`, `REPEAT ONE`, so scripts and ARexx-style Lux ports can drive music too.
- **Basic voice commands, offline:** *Play*, *Pause*, *Stop*, *Next*, *Previous*, *Volume up*, *Volume down*, *Mute*, *Shuffle*, *Repeat*, in English and Serbian first, then any language with a model. A small local speech engine (Vosk, Apache-2.0, or whisper.cpp, MIT; to be checked) with a short fixed list of words, so it runs on a Raspberry Pi 5. Off by default; on with a push-to-talk key or a wake word you choose; nothing goes to a cloud service. (This is not the Claude integration, which stays distant future, not guaranteed.)

### Inspired by

- Inspired by: the Apple Pro Keyboard (Apple, 2000; volume and eject keys), the Microsoft Natural Keyboard Pro and the USB HID Consumer Page (late 1990s; to be checked), the Amiga keyboard (Commodore, 1985; one key for one job, such as the Help key), the Sinclair and car-radio style of one big knob for volume.

## W4: themes skin the system programs, and every theme brings a visualisation

**Decision of the project owner, 29 November 2026:** a theme does not only change windows and the Bar. A theme file may also carry **skins for the system programs**, the music player first, and **one music visualisation of its own style**, different for every theme.

- **Skins in the theme file [lite]:** a theme may give Gramophone (window and widget), Clock, Calendar, Calculator, Meter and Cinema's small player a skin of their own: colours, a backdrop, button shapes, the font, the disc or cassette drawing. A program with no skin in the theme simply follows the theme's normal look, so a theme never breaks a program. One switch in Settings › Look: *Use the theme's program skins* (on by default) and, per program, *keep my own skin*.
- **One visualisation per theme [lite]:** every theme brings one music visualisation drawn in its style; it shows in Gramophone, in Concert mode and behind the large music widget. projectM stays for everything else. Visualisations are small scripts in the theme (Neo Kit drawing calls, the same as tiles), light enough for a Raspberry Pi 5; reduced motion shows a still frame.
- **Skins and visualisations are made by anyone:** they live in the theme folder, so a theme author or a user can add or change them without touching the program; Renewal brings new ones like any theme.

| Theme | Music player skin | Its visualisation |
| --- | --- | --- |
| Platinum (default) | grey platinum, the spinning disc, Dijana tapping her foot | **Boing**: the platinum ball bouncing to the beat |
| Workbench / AROS | grey and blue bevels, Neo Topaz, a MOD-style pattern view | **Paula scope**: four channel oscilloscopes, as in the trackers |
| Ambient | grey metal with gradients | **Liquid metal**: soft waves of light |
| AmigaOS 4 | translucent window, dock-style buttons | **Glow bars**: a spectrum with reflections |
| Gold Cabinet | black and gold arcade panel | **Neon cabinet**: arcade marquee lights in time |
| GEOS | 1-bit patterns, small window | **Pattern dance**: fill patterns that change with the music |
| Spectrum | black, attribute cells, rainbow stripes | **Border stripes**: the loading border, coloured by the sound |
| ICE (QL) | paper and ink colours | **Ink meters**: two VU meters in QL style |
| SymbOS | small CPC-style player | **Pixel bars**: chunky 16-colour bars |
| Grey Office (Windows NT/2000) | grey media player with bevels | **Classic bars**: a plain spectrum analyser |
| Glass (Vista and 7) | glass player with a blurred edge | **Aurora**: soft colour bands behind the glass |
| Retro Window (3.1, 95, ME) | a small grey player | **Oscilloscope**: one green line |
| Clear Grey (MATE) | Clearlooks controls | **Waveform**: the song's waveform scrolling |
| Soft Dock (Zorin, Ubuntu) | rounded card | **Pulse**: rings that grow with the bass |
| Frost (Deepin) | frosted panel | **Snowfall**: flakes that move with the music |
| GEM Look / MiNT Look (Atari) | GEM window, ST style | **MIDI lights**: a row of note lights, after the ST's MIDI ports |
| Press Desk (Calamus) | page-style layout | **Type**: the song title set in moving letters |

Coding: this is part of step 328 (the music widget's looks per theme) and of each theme's own step; no new step. About 1 person-month more for the visualisations.

Inspired by: Winamp skins and AVS visualisations (Nullsoft, 1997 and 1999), WindowBlinds (Stardock, 1998) for program skins in a theme, the Boing Ball demo (Amiga, 1984), the oscilloscopes of ProTracker (Amiga, 1990).

## Coding steps

| Step | What |
| --- | --- |
| 325 | Widget mode in the desk and Neo Kit: minimise to a widget, small and large face, the widget's layout in the program manifest and tool types, per-program setting, place remembered per monitor |
| 326 | Widget faces for the first programs (Clock, Calendar, Notes, Meter, Weather, Calculator, Letter, Talk, FilmCraft render, Cinema); generic faces for Linux box programs through MPRIS and tray items |
| 327 | The music player widget: Gramophone's small and large face, cover, seek, shuffle, repeat, one widget for every MPRIS player |
| 328 | Music widget looks for every theme and the skins *Pocket*, *Deck*, *Classic*; the one-line player next to the clock |
| 329 | Multimedia keys: HID Consumer Page in the USB keyboard driver, Bluetooth AVRCP, routing to the last player, the on-screen sign, Neo DOS `PLAY`, `NEXT`, `VOLUME` and friends |
| 330 | The software media keys widget and Neo key shortcuts; basic offline voice commands (push-to-talk, English and Serbian) |

**ISO milestone (set by the project owner, 30 November 2026):** steps 325 to 332 together are the next test ISO, right after the current QL fix ISO. It is announced when it is ready to test.

Steps 331 and 332 (the sound system, Sonic Weapon) are in [MUSIC.md](MUSIC.md), M8. About **10 person-months** for steps 325 to 330 (with the theme visualisations, W4).

**Needs first:** the desk's window manager and Neo Kit gadget classes (steps 222 to 232), the audio server (M8, step 331), USB HID (done for keyboards and mice, steps 121 and 122), the Bluetooth stack ([BLUETOOTH.md](BLUETOOTH.md)).

**Demo and video (planned):** an HTML demo *Widget mode* (SR `neo-vidzeti.html`, EN `neo-widgets.html`) with a program minimising into a widget, the music widget in several looks and the media keys; a short video at the next render milestone, not now.

## Concept hardware (separate)

> On the concept computers (Neo 500, 2000, 4000, NeoPocket; concept hardware, not needed) the music widget could also show on a small front display and the volume knob could be a real knob ([CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)). Nothing in widget mode depends on that.
