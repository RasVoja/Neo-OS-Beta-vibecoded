# Rasta / Reggae look and the Root Sounds pack

*Added 30 November 2026. Steps 382 to 384 and part of 385 coded (2 and 3 December 2026, see *What is coded*); 386 to 388 still a plan. Coding steps 382 to 388. [lite]: needs no Neo hardware.*

**Priority (owner, 3 December 2026): reserved steps at the end of the distro roadmap.** All decisions on this page and the own-music proposal are accepted; the steps are coded last, and the owner is reminded when they come up. The base-system parts that then go into the ISO: the Roots look as an optional theme (382), the turntable skin (383), Dijana Roots (384), the eggs `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (385) and the *Dub waves* screen saver with its start sound (386). The Root Sounds pack (387) stays out of the ISO until the label's written permission arrives.

The owner, who also records reggae as **Ras Voja**, asked for a Rastafarian theme and easter eggs, with music he could later use in the OS by agreement with his label, **Root Label / LTDFM Music Global** ([ltdfmmusic.rs](https://www.ltdfmmusic.rs/)). This page describes:

1. the **Roots look** (palette, icons, backdrops, the vinyl turntable in Gramophone, a Dijana variant), which is ours and can ship in the normal system as an **optional** look;
2. the **easter eggs** (Neo DOS commands, a screen saver, a start sound);
3. the separate, optional **Root Sounds** pack with LTDFM music and credits, which ships **only with the label's written permission**, outside the GPL and outside the base ISO.

![Roots look preview: palette, vinyl and roots backdrop](img/rasta-preview.png)

*Preview drawn for Neo (our own shapes, no artwork from the album covers).*

## What is coded (2 and 3 December 2026)

| Step | Coded | Where to see it |
| --- | --- | --- |
| 382 | Palette and stripes (2 Dec.); the three backdrops *Roots*, *Vinyl* and *Sound system*; Roots icons in the Neo menu (crate of records, mixing desk knob, palm, 7-inch single; the woven basket waits for the Bin) | `SETENV look roots` or Win+L; Neo menu › **Pozadina · Backdrop** goes to the next backdrop |
| 383 | The **Gramophone** tile with a turntable: the record turns at 33 or 45 (the red, gold and green rings and the printed lines on the label show it), the tonearm moves across and lifts on pause | on by default with Roots; in any look Neo menu › **Gramofon · Gramophone**; click the record, click 33 or 45 |
| 384 | **Dijana Roots** (pixel overlay on all 12 frames, and `assets/dijana/svg/dijana-roots.svg`): knitted cap, round sunglasses, headphones; she nods on the beat while a record plays; the empty `running-snake-djnick` guest slot beside the turntable | the Bar's head and Dijana on the Bar in Roots |
| 385 (part) | `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (2 Dec.) | Neo DOS |

**After the owner's test (3 December 2026):** the Gramophone sits under the Calculator when the desk has room (top left on a small desk), comes the first time Roots does and then stays in every look until Neo menu › Gramophone puts it away; every tile (Clock, Meter, Calculator, Gramophone) moves by its title strip. A demo for DJ Nick (HTML and a short video, SR and EN) shows the look, facelift, backdrops, progress bar, boot, reset and the Snake's empty place.

The same as a list: step 382 now has its three backdrops and the Roots icons in the Neo menu (Pozadina · Backdrop switches the backdrop); step 383 is the Gramophone tile, whose record turns at 33 or 45 with a tonearm that moves and lifts (on with Roots, or from Neo menu › Gramofon in any look); step 384 is Dijana Roots with cap, sunglasses and headphones, nodding on the beat, and the still empty slot for DJ Nick's Running Snake; the eggs of step 385 came on 2 December.

**Not yet:** sound. Lite has no audio driver yet, so the record turns without music and the skank, dub echo and start sounds are not played; they come with the HD audio driver and with the owner's own instrumentals (see *Own music by Ras Voja*). Also not yet: *Reduced motion* (comes with Settings), the backdrops in 4K and 1366 x 768 as files (the backdrops are drawn for any desk size now), *Dub waves* (386), the Root Sounds pack (387), demo and video (388). The Running Snake slot stays empty until DJ Nick's original file and written OK arrive; even then the Snake comes as its own package with its own licence, never in the public GPL repository ([RESIDENTS.md](RESIDENTS.md)).

![Roots desk: the Roots, Vinyl and Sound system backdrops with the Gramophone (QEMU, 800 x 600)](img/roots-desk.png)

![Dijana Roots, pixel frames](../assets/dijana/pixel/dijana-roots-sheet-x4.png)

## Rules first

- **Optional, never the default.** Neo Silver stays the default look. Roots is picked in Settings → Looks like any other theme, and one click goes back.
- **No political agitation in the base system.** The base system has music, colours, vinyl and friendly words only. Anything about legalisation lives only in the separate Root Sounds pack, and only after the owner decides (see *Waiting for the owner*).
- **Our own drawings only.** The album covers and art book are the reference for colour and mood, not material to copy. No characters that resemble film or cartoon characters, no lion or eagle copied from a cover, no flags taken from a picture.
- **Music is not GPL.** NBPOS code is GPLv3. LTDFM songs keep their own copyright and come under a separate written licence from the label. They are never mixed into the GPL tree or the base ISO.

## R1: Palette and look (step 382)

| Key | Colour | Use |
| --- | --- | --- |
| Roots red | `#C8102E` | Close button, warnings, the active tab line |
| Roots gold | `#F2B705` | Selection, focus ring, highlights |
| Roots green | `#1E8C3A` | Title bar of the active window, OK buttons |
| Vinyl black | `#141414` | Bar, menus, the record |
| Palm wood | `#7A4E2D` | Frames and the Gramophone cabinet |
| Sand | `#F4E9D2` | Window backgrounds, text areas |

- Red, gold and green are used as **three thin stripes** (title bar edge, the Bar's top line), never as large flat flags. Text is always dark on Sand or light on Vinyl black; the theme file passes the same contrast check as every look ([THEMES.md](THEMES.md)).
- **Icons:** rounded, slightly hand-drawn line icons with a wood and vinyl feel (folder = crate of records, trash = woven basket, music = 7-inch single, settings = mixing desk knob).
- **Backdrops "Roots and vinyl":** three of our own: *Roots* (tree roots drawn as sound waves going down into the ground), *Vinyl* (a large record with grooves and a red, gold and green label), *Sound system* (a wall of speaker boxes at dusk, silhouettes only). Each comes in 1920 x 1080 first, then 4K and 1366 x 768.
- **Font:** the normal Neo font; titles may use a rounded display font under the SIL Open Font Licence.
- **Sounds:** a soft *skank* chord (off-beat guitar) for notifications and a short dub echo on the trash. Made by us; no samples from records.

Inspired by: the red, gold and green of the Ethiopian flag as used in Rastafarian culture (Jamaica, from the 1930s), Jamaican sound system culture (1950s on), record shop crates and 7-inch singles.

## R2: Vinyl turntable in Gramophone (step 383)

The Gramophone music widget ([WIDGETS.md](WIDGETS.md), [MUSIC.md](MUSIC.md)) gets a **turntable skin** that is on by default with the Roots look and can be picked in any look:

- the record turns at 33 or 45 (follows the song speed only for the animation), the tonearm moves across while the song plays and lifts on pause;
- the record label shows title, artist and, for a song from the Root Sounds pack, the line **"Root Label · LTDFM Music Global"**;
- *Reduced motion* stops the spin and shows a still record; on battery the spin is slowed.

Inspired by: the turntable in the Winamp skin culture (Windows, 1997 on), the iPod Classic's Cover Flow (Apple, 2007) for the idea that the cover is the control.

## R3: Dijana in Roots (step 384)

- **Dijana Roots** is our own variant of Dijana the basset: round sunglasses, a knitted red, gold and green cap, and a small pair of headphones around her neck. The basset with sunglasses is the character of Ras Voja and Dijana from the owner's own records, so it fits; it is redrawn by us in the same style as [MASCOT.md](MASCOT.md).
- She nods to the beat when Gramophone plays (not with *Reduced motion*).
- **No celebrity names.** The variant is not named after any real artist.
- **Running Snake by DJ Nick (guest resident):** DJ Nick's permission is for his **snake** character (the Running Snake from "Ide zmija", already the second resident candidate in [RESIDENTS.md](RESIDENTS.md)), not for Dijana. In the Roots look the snake can dance beside the turntable while Gramophone plays. It is **not included** until the original file (SVG or large PNG) and DJ Nick's written OK arrive. Slot in the theme: `resident.guest = "running-snake-djnick"` stays empty until then. Dijana Roots is drawn by us.

## R4: Easter eggs (steps 385 and 386)

All follow the *Rules for every joke* in [EASTER-EGGS.md](EASTER-EGGS.md): one switch turns them off, never on battery or with *Reduced motion*.

| Neo DOS command | What it does | Where |
| --- | --- | --- |
| `ONELOVE` | ASCII record that spins three times, then: *"One love. Neo is for everyone."* | base system |
| `ROOTS` | ASCII tree whose roots are the folder tree of the current drawer, then: *"A tree without roots does not stand."* (folk saying) | base system |
| `DUB` | The next three lines of output come with an echo (each repeated fainter, indented) | base system |
| `SKANK` | Dijana dances on the off-beat for five seconds in the corner of the desk | base system |
| `IRIE` | *"Irie! Everything is all right."* and a green tick; any key returns | base system |
| `LEGALIZE` | Shows the cover title of the *Legalizuj 2026* compilation in ASCII and a link to the label; no slogans | **only** in the Root Sounds pack, and only if the owner decides so |

- **Screen saver "Dub waves"** (step 386): red, gold and green sound waves rolling slowly across black, with a vinyl record in the middle that turns once a minute. Our own drawing, light enough for a Raspberry Pi 5.
- **Start sound:** with the Roots look, start is a short skank and bass note made by us (under two seconds). With the Root Sounds pack, the owner may pick a short licensed jingle from an LTDFM song instead.
- Quotes: we use our own lines and folk sayings. Song lyrics are copyright: a line from an LTDFM song appears only with the label's permission, credited to the writer.

Inspired by: `fortune` (Unix, 1979), the dub echo of King Tubby and Lee "Scratch" Perry (Jamaica, 1970s), *After Dark* screen savers (Mac, 1989).

## R5: Root Sounds pack and LTDFM credits (step 387)

**Status: waiting for written permission from LTDFM Music Global. Nothing from the label is in the repository or the ISO.**

- **Separate package** `nbpos-root-sounds`, installed from the Neo program list or Grunch, never in the base ISO. It can be removed at any time, and Settings → Sound has a switch *Use Root Sounds* that stops it without removing it.
- **Licence:** each song comes with a `LICENCE-MUSIC.txt` that names the label, the writers and what is allowed (play inside NBPOS, no redistribution outside the pack). It is **not GPL** and the pack says so on its first screen.
- **Credits:** About NBPOS → *Music* and Settings → Sound list **"Root Label · LTDFM Music Global"** with a link to the label; every song shows title, artist, writer and label in Gramophone and on the turntable label.
- **Logo:** the LTDFM logo is used only as the label's own credit mark, at the size and colours the label approves, never as an OS logo. Dijana stays the OS logo.
- **What may be in it:** a few songs from the label's catalogue chosen by the owner and the label, a start jingle, and the `LEGALIZE` egg if the owner wants it there.

## Own music by Ras Voja (accepted 3 December 2026)

For beats where the owner is the only author and producer: instrumentals in the base ISO under CC BY-SA 4.0 or the owner's own permission (safe for children's accounts); system sounds cut from his sessions (start, skank notification, dub echo for the trash, shut-down); the *Dub waves* screen saver following an instrumental; quiet instrumental music for the Arcade menu and the first-start tutorial; vocal songs only in the Root Sounds pack (guests from Ghana and Serbia sign too); a "Ras Voja Dub Kit" of stems in Decks for remixing; music for NBPOS promo videos at the next render. Needed from the owner when the steps come up: the list of tracks he fully owns, instrumentals or stems (WAV) and the chosen licence. No extra steps until then; this is part of steps 382 to 388.

## Risks

| Risk | What we do |
| --- | --- |
| **Music copyright.** Songs belong to writers, performers and the label; some have several owners (Ghana and Serbia). | Written licence from the label covering all owners before anything ships; separate pack; credits on every song. |
| **Graphics copyright.** The covers and art book may contain AI-generated images, photos, and logos of others. AI images may have unclear rights and are not copied. | We draw our own look. Covers are only a reference for colours. |
| **Characters like film or cartoon characters** (for example a lemur and a coyote on a cover). | Not used anywhere in NBPOS. |
| **Flags.** National flags (Ghana, Serbia, Mexico) carry their own rules and meaning. | Not used as decoration; red, gold, green only as colour stripes. |
| **Legalisation content.** It is a political and legal topic, different in each country; schools and children use NBPOS. | Not in the base distribution. Only in the optional pack, off by default, and only after the owner decides. Children's accounts never see it. |
| **Lyrics** mention cannabis. | No lyrics shown in the base system; children's accounts hide the pack. |
| **Default look.** A strong theme as default could put people off. | Roots is never the default. |

## Decisions (owner, 2 December 2026)

The owner approved all three integrations:

1. **LTDFM music in Root Sounds: yes.** Before the pack ships, the label's written permission is stored as `packages/root-sounds/PERMISSION.md` (who signed, which songs, what is allowed). Until then the pack has no songs.
2. **`LEGALIZE`: yes, only in the Root Sounds pack**, never in the base system, hidden on children's accounts.
3. **Running Snake by DJ Nick: yes** (corrected 2 December 2026: the permission is for the snake, not for Dijana). It goes into the `running-snake-djnick` slot when the original file and DJ Nick's written OK arrive.

Still open: which songs and which jingle go into the first Root Sounds list.

## Coding steps and estimate

| Step | Work |
| --- | --- |
| 382 | Roots look: theme file with the six colours and contrast check, stripe decorations, icon set, three backdrops, sounds |
| 383 | Turntable skin for Gramophone and its widget (spin, tonearm, label text, Reduced motion) |
| 384 | Dijana Roots variant (SVG and pixel), nodding animation, the empty slot for DJ Nick's Running Snake |
| 385 | Neo DOS eggs `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` with tests in the boot script |
| 386 | "Dub waves" screen saver and the Roots start sound |
| 387 | Root Sounds pack format: separate package, licence screen, credits in About and Sound, on and off switch, `LEGALIZE` hook (empty until decided) |
| 388 | Demo page (Roots look tab in the themes demo) and a short video, at the next render milestone |

About **7 person-months** in all. Demo and video are planned, not made yet (render rule: only at milestones).
