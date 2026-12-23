# The theme kit: skins, visualisations and the whole system in every theme

*Planned 2 December 2026. Everything here is **[lite]**. Srpski: [THEME-KIT.sr.md](THEME-KIT.sr.md).*

**Why** (Vojin, 2 December 2026): "Skins are a great idea. Apply them to all themes, and all the given ideas for adapting the OS to a theme (visualisations and so on)." So the program skins and the one visualisation from [RETROFUTURE.md](RETROFUTURE.md) (section 5, step 1042) become part of **every** theme, together with every other way a theme can dress the system.

## 1. What one theme file can carry (the kit)

A theme is still **one file** over the same Neo Kit ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K7 and K32). Every part below is optional; a missing part falls back to Neo Silver's, so a small theme stays small.

| # | Part | What it changes | Never changes |
| --- | --- | --- | --- |
| T1 | **Windows and gadgets** | Frames, title bars, gadgets, menus (as today) | Keys, menu order, access names |
| T2 | **Program skins** | Gramophone, Clock, Calculator, Meter, Neo DOS window, Cabinet toolbar, Time Traveller, Arcade Hall (as its own skin) | Controls and their places |
| T3 | **One visualisation** | Gramophone's player view and Concert mode, next to the projectM presets | Nothing else |
| T4 | **Progress and busy** | The progress bar style and the busy pointer | The percentage text, always shown |
| T5 | **Pointer set** | The theme's pointers (step 371) | Size 1x/2x/3x, inverse for access |
| T6 | **Sounds** | Start, notification, error, Bin; off or quiet by default where loud | System volume and *Mute* |
| T7 | **Effects** | Window open and close, screen drag, Bar slide | Everything is off with *Reduced motion* and *Reduced flashing* |
| T8 | **Backdrops** | A small set of the theme's own pictures, drawn by Neo | Your own picture always wins |
| T9 | **Screen saver** | One of the Hidden Treasure savers in the theme's colours, or the theme's own | The lock screen |
| T10 | **Dijana's costume** | Her clothes and colours on the Bar and in her bubble | Her words and when she speaks |
| T11 | **Boot line** | The line under the name on the splash and in the text boot log (section 3) | Boot time: it is drawn while services start, never waited for |
| T12 | **Neo DOS colours and font** | Prompt, colours, cursor | Commands and output |

The theme picker shows every part with a tick box, so you can take, for example, only the Gramophone skin of Brass Works over Neo Silver (*mix and match*, as on Workbench Prefs).

Inspired by: Winamp skins (Nullsoft, 1997), Kaleidoscope for classic Mac OS (Greg Landweber, mid-1990s), the Appearance Manager themes of Mac OS 8 (1997), Amiga Workbench Prefs (1985), KDE Global Themes (2015).

## 2. Every theme, its skin and its visualisation

| Theme | Gramophone skin | Its visualisation | Progress bar | Dijana |
| --- | --- | --- | --- | --- |
| **Neo Silver** (default) | The platinum player | **Platinum Ball**: the ball bounces in time | Platinum bar with a shine | As always |
| **First Desk** | A 1984 desk radio, striped title | **Pinstripes**: stripes grow with the volume | Striped bar | With a bow tie |
| **Crystal** | A glass player | **Prism**: light splits into colours on the beat | Glass tube | In a light glass cape |
| **High contrast** | Large, plain, black and white or white and black | **Bars**: thick bars, no motion blur | Thick bar with text | Plain outline |
| **ICE Look** | Four-colour QL panel | **Microdrive**: a tape loop in four colours | Four-colour blocks | In a QL jumper |
| **SymbOS Look** | Compact 8-bit panel | **Raster Lines**: CPC-style colour lines | Block bar | Pixel-sized |
| **Ambient Look** | Brushed grey metal | **Liquid Metal**: soft chrome waves | Metal bar | In a grey hoodie |
| **Workbench Look** | Amiga four-colour panel | **Copper Bars**: colour bars with the music | Blue and orange bar | With a Boing ball |
| **AmigaOS 4 Look** | Reaction panel | **Boing 3D**: a shaded ball on a grid floor | Rounded bar | Modern Amiga style |
| **Gold Cabinet** | Arcade jukebox | **Attract Mode**: coin sparks and score digits | Gold bar with a coin | Arcade jacket |
| **GEOS Look** | 1-bit panel | **Dither**: black and white dither patterns | Patterned bar | 1-bit drawing |
| **Spectrum Look** | Rubber-key panel | **Border Stripes**: loading stripes in time | Rainbow bar | With rainbow stripe |
| **Grey Office** | Grey 3D panel | **Equaliser**: classic green bars | Blocks in a sunken box | In office clothes |
| **Glass** | Translucent round panel | **Aurora**: soft colour waves | Glowing green bar | In a soft glow |
| **Retro Window** | 16-colour panel | **Starfield**: flying stars, faster when loud | Blue blocks | 16 colours |
| **Clear Grey** | Clearlooks panel | **Spectrum Analyser**: plain bars | Blue bar | Calm |
| **Soft Dock** | Rounded soft panel | **Bubbles**: rising soft circles | Rounded bar | With headphones |
| **Frost** | Blurred panel | **Snowfall**: flakes swirl with the bass | Light bar | In a scarf |
| **GEM Look** | GEM dialog panel | **Fuji Lines**: lines spread like rays | Grey bar | In green and grey |
| **MiNT Look** | 3D object panel | **Plasma**: an old-school plasma field | 3D bar | With a cap |
| **Press Desk** | A printer's type case | **Type Rain**: letters fall in time | Ruler with mm | With ink on her nose |
| **Lilac Pad** | Round four-colour buttons | **Mode 7 Floor**: a tilted floor that pulses | Four-colour bar | With a pad |
| **Turbo Black** | Black chrome panel | **Speed Lines**: blue lines rush past | Red or blue bar | In sneakers |
| **Night Cat** | Keypad panel | **Light Show**: Jaguar-style light synthesiser | Red-orange bar | With cat ears |
| **Brass Works** | Brass phonograph with a horn | **Steam Organ**: pipes and pressure gauges | Pressure gauge | Brass goggles |
| **Anarcho** | Black boombox, red VU meters | **Pirate Signal**: red oscilloscope with cuts | Red signal line | Black hoodie, red scarf |
| **Osternostalgie** | Beige plastic tape deck | **Sputnik Orbit**: a satellite beeps around the beat | Plan bar | Cosmonaut |

A new theme gets its row before it is accepted; the theme check in the tools warns when a part is missing and shows what falls back. Inspired by: MilkDrop (Ryan Geiss, 2001), projectM (2003), Atari Jaguar Virtual Light Machine (Jeff Minter, 1994), the Amiga copper (1985), demoscene effects (1980s on).

## 3. Slogans while the system starts (the boot line)

Proposed by the owner (2 December 2026): the slogans are shown while the system boots.

- Under the name *Neo Boing Platinum OS* on the splash, one short line in small type: by default the leitmotiv, then on later starts one of *Retrograde to the Future*, *Upgraded Nostalgia*, *Rewind. Evolve. Fast-Forward.*, the Neo Zen lines ([NEO-ZEN.md](NEO-ZEN.md)) or the theme's own line (T11). In Serbian when the system is in Serbian.
- In the text boot log (`BOOTLOG`) the same line appears once, after the `Release` line.
- **It costs no boot time.** The line is drawn by the splash while the services start; nothing waits for it, and it is skipped on a very slow machine. Settings → Start → *Show a line at start*, on by default; *Same line every time* for those who want calm.
- Goes with the boot speed work (target under 5 seconds on NVMe, [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)).
- Inspired by: the AmigaOS Kickstart and Workbench version lines (1985), Windows 95 start-up screen (1995), Mac OS 8 "Welcome to Mac OS" with extension icons (1997), fortune cookies in UNIX (1979).

## 4. Coding steps and estimate

| Step | Work |
| --- | --- |
| 1051 | The theme kit parts T1 to T12 in the theme file, fallbacks to Neo Silver, the theme check in the tools, *mix and match* in the theme picker |
| 1052 | Skins and the one visualisation for every theme in the table above (built on step 1042's skin format and shared renderers: bars, particles, lines, shader fields) |
| 1053 | The boot line on the splash and in `BOOTLOG`, the list in both languages, the setting; with the boot speed work. **First part done as steps 445 and 446 (3 December 2026):** the line on the boot screen and in `BOOTLOG`, both languages, picked by the clock; the setting in Settings and the theme file's own line (T11) come with Neo Kit |

About **5.5 person-months**: kit format and picker 1, skins and visualisations for 24 more themes 4 (shared renderers keep each one small), boot line 0.5. Needs steps 222 to 224 (Neo Kit and the theme file) and 1042. No new programs.

See also: [THEMES.md](THEMES.md), [RETROFUTURE.md](RETROFUTURE.md), [LOOK-AND-KIT.md](LOOK-AND-KIT.md), [MUSIC.md](MUSIC.md), [EASTER-EGGS.md](EASTER-EGGS.md).
