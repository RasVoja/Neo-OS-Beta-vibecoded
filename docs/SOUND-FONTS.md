# Sound Fonts: sound packs for every theme, earcons, ambient and spatial sound

**English** · [Srpski](SOUND-FONTS.sr.md) · Adopted on 30 December 2026 (the owner on the card: *"Adopt as proposed"*), steps 1466 to 1475; **priority for the next coding** (the owner: *"Give priority to sound fonts and haptic sound for further coding"*). First parts coded in round 85 (30 December 2026): `SOUNDFONT`, the 40 moments, a font for every look, fonts of your own in `SOUNDS:`, `CLICKS`; see PROGRESS.

*The owner asked (27 December 2026): "For 1.0, Sound Fonts: themes have their own sounds, and these can be changed in the theme editor. Design sound packs for all current themes, and for the future. Can a concept of sounds for programs and games, 'sound fonts', make sense? How can sound be used (as the user's input and the OS's output), as a signal of the user's actions and as a way to use the OS better and make the experience better? Earcons, ambient audio, spatial audio, audio haptics and the like."*

## The short answer

Yes, it makes sense, and Neo already has half of it. A **sound font** works like a type font: a font maps letters to shapes, a sound font maps **named moments** (open, close, error, done, mail, a key, a drag, a drop…) to sounds. A program or a game never names a WAV file; it asks for a moment ("done") and the sound font in use answers in its own voice. Change the font, and the whole system and every program that follows it speak in another voice, the same way a new type font changes every text.

## What Neo already has

| Piece | Where | Today |
| --- | --- | --- |
| Six system moments in a voice per look (start, open, close, error, mail, done) | `SOUNDSET` / `ZVUCI`, step 609 | Coded: Neo Silver, ICE, Roots, Ja volim Srbiju, Retro, Brass Works; made from tones, 24 kHz mono |
| Theme sounds and motion for every theme | [THEME-SOUND-MOTION.md](THEME-SOUND-MOTION.md), steps 600 to 611 | Planned, end of the roadmap |
| Sound profiles (Normal, Quiet, Meeting, Outside, No network) | `ZVUKPROFIL`, step 1301 | Coded |
| Spatial sound and `neo-3dsound.library` | step 797, the 2.5D Room (1249) | First parts coded |
| The sound cards, line out, USB sound | steps 146, 689, 868, 1389 | Coded; HDMI sound off for now (owner, 2026-12-27) |
| Gramophone, Wave (Talas), Ritam 8, Kiselina 3, `SAMPLES:` | steps 310 to 313, 867, 871, 872 | Coded; MP3 since 30 December 2026 |

What is missing is the **font itself**: one file format, one place (`SOUNDS:`), an editor, and the moments as a shared list that programs and games use.

## The steps

### Part A: the sound font (1.0)

| Step | What | GUI / Neo DOS | Inspired by |
| --- | --- | --- | --- |
| 1466 | **The sound font file and `SOUNDS:`**: a `.neosound` folder (or zip) with a `font.txt` that maps moments to sounds (WAV, MP3, or a synth line for Ritam/Kiselina) and says the font's name, author, licence; installed fonts live in the `SOUNDS:` assign (the modular rule: like `FONTS:` and `LIBS:`). The current `SOUNDSET` sets become the first six fonts | Prefs › Sound › *Sound font* (a list with Play); `SOUNDFONT LIST`, `SOUNDFONT USE <name>`, `SOUNDFONT PLAY <moment>` | type fonts (Mac OS, 1984); SoundFont 2 for MIDI (E-mu and Creative, 1996); Windows sound schemes (1992) |
| 1467 | **The moments list (earcons)**: about 40 named moments in groups (system: start, shut down, log in, lock; windows: open, close, minimise, snap; files: copy, move, Bin, empty Bin; messages: info, attention, error, done, mail, chat; input: key, click, drag, drop, scroll end; time: timer, alarm, hour chime), each with a short description for authors. A font may fill only some; the rest fall back to the font *Neo Silver* | Theme editor › *Sounds* tab shows every moment with Play and Change | earcons (Meera Blattner and others, 1989); SonicFinder (William Gaver, Apple, 1989) |
| 1468 | (**coded**, round 87: `user/neo-sound`, `hardware` call 53, Arena 22, Neo BASIC `SOUND MOMENT`; REAL-PC-TEST 4fl) **`neo-sound.library`**: one call `play_moment("done")` for programs, games and Neo BASIC (`SOUND MOMENT "done"`); mixed with the music, never louder than it; follows the sound profile and the *Quiet* switch | — (a library); Neo BASIC `SOUND MOMENT` | AmigaOS `datatypes` and AHI (1992, 1996); the Android SoundPool (2008) |
| 1469 | **Sound packs for all current looks**: every look gets its font, made by us (synths, our recordings, the owner's instrumentals), with a Serbian angle where it fits: Ja volim Srbiju (frula, tamburica, truba at 100 %), Yugonostalgia (Galaksija beeps, the TV test card tone), Roots (marimba, dub echo, the owner's own riddims), ICE (QL beeps), Amiga looks (Paula-style chip tones), Spectrum (the loading tone), Hi-Fi (a deck's soft relays) | Look › *Sound and motion* › *Sound font: follows the look* | the looks' own sources (see [THEMES.md](THEMES.md)) |
| 1470 | (**coded**, round 87: `SOUNDFONT EDIT` with F1, F2 and a lesson, `SET`, `SAVE AS`, `EXPORT`, `IMPORT`; REAL-PC-TEST 4fl) **The theme editor's Sounds tab**: change any moment of a font by picking a file from `SAMPLES:`, `DH0:Music/` or a recording, cut it in Wave (Talas) first, Save as a new font (*Mine*); export and import a font as one file | Theme editor › Sounds; `SOUNDFONT SAVE AS <name>`, `SOUNDFONT EXPORT <name> TO USB0:` | Theme Central (step 439); Winamp skins (1997) |

### Part B: sound as the OS's output and the user's input (1.0 and 1.1)

| Step | What | GUI / Neo DOS | Inspired by |
| --- | --- | --- | --- |
| 1471 | (**coded**, round 88: `AMBIENT`, `hardware` call 54, Prefs, Quick panel; REAL-PC-TEST 4fm) **Ambient sound (optional, off by default)**: a quiet bed of sound for a look or a profile (rain, a café, the sea, a kafana at night for Ja volim Srbiju, a radio between stations for Yugonostalgia), and the *state as sound*: a long copy is a soft rising tone, the disk getting full a lower one; never on in a meeting or in Focus | Quick panel › *Ambient*; `AMBIENT RAIN|SEA|CAFE|OFF` | Calm Technology (Weiser and Brown, Xerox PARC, 1995); the Amiga's disk click as a sign of work (1985) |
| 1472 | **Spatial earcons**: on stereo and headphones a moment comes from the side of its window or object (a notification from the top right, a drop from where you dropped); in the 2.5D Room from its object (797, 1249) | Prefs › Sound › *From the side of the window* | SonicFinder (1989); Windows Sonic and Apple spatial audio (2017, 2020) |
| 1473 | (**coded** except the game pad's rumble, round 87: `CLICKS`; REAL-PC-TEST 4fl) **Audio haptics**: very short, soft clicks that stand in for a touch: the edge of a slider, a snap of a window, the step of a wheel, the long press (1413) and the try before you click (1419); with a rumble on a game pad that has one (USB HID) | Prefs › Sound › *Clicks you feel* | the iPod click wheel (Apple, 2001); haptic detents (game pads, phones) |
| 1474 | (**coded**, round 87: captions, `SOUNDFONT SAY ON`, separate volumes; REAL-PC-TEST 4fl) **Sound for access**: every moment can also show on the screen (the flash of ACCESS SOUNDS, step 150); a talking mode reads the moments ("copied, 3 files") with the small voice of `GOVORI`; separate volume for moments, music and voice | ACCESS SOUND ON SCREEN; Prefs › Access › Sound | the Amiga's `say` (1985); Windows Narrator (2000); WCAG (W3C) |
| 1475 | **Sound as input (1.1)**: a clap or a whistle starts or stops the music in Hi Fi Sound Box, the microphone level as a "say something" meter, voice commands with the offline Neo assistant later (668 to 672, 1.2) | Hi Fi Sound Box › *Clap to pause*; `LISTEN CLAP ON` | the Clapper (1985); Speakers' talk-back on hi-fi remotes |

### Rules

- **Quiet first.** Every font ships with moments at a calm level; moments are off in the *Quiet*, *Meeting* and *Focus* profiles, and nothing beeps until the user picks a font (as `SOUNDSET OFF` today).
- **Everything in a window.** Each step has its Prefs page or Quick panel item and its pull-down menu item; Neo DOS and Neo BASIC have the same words.
- **Our own sounds only.** No sounds taken from other systems; CC0 or our own recordings, with the licence in `font.txt`.
- **Easy on top, power underneath.** End user: pick a font that follows the look. Power user: change single moments, make a font, export it.

## How big

| Part | Steps | Version | Estimate |
| --- | --- | --- | --- |
| A, the sound font, the moments, the library, packs for all looks, the editor | 1466 to 1470 | 1.0 | about 9 pm |
| B, ambient, spatial earcons, audio haptics, sound for access | 1471 to 1474 | 1.0 (end, with 797) | about 4.5 pm |
| B, sound as input | 1475 | 1.1 | about 1.5 pm |

## The owner's answers (30 December 2026)

| # | Question | Answer |
| --- | --- | --- |
| Q1 | Name: *Sound font* (SR *Zvučni font*), or *Sound pack* (SR *Zvučni paket*)? | **Sound font** (SR *Zvučni font*) |
| Q2 | Should every new look get its font from the start (rule like "every look has its icon set")? | **Yes, a rule**: every look has its sound font, *Neo Silver* fills missing moments |
| Q3 | Ambient sound in 1.0 or in 1.1? | **1.0** (end), off by default |
| Q4 | Sound as input (clap, whistle) in 1.1 or 1.2 with the assistant? | **Yes**: 1.1 for clap and level, voice in 1.2 |
| Q5 | What is the Roots font made of? | **Our own and the owner's own sounds**; no label pack and no approval to ask for. The Legalize theme stays as an **18+** corner with a link to the compilation ([RASTA-THEME.md](RASTA-THEME.md)) |
