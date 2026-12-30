# Rasta / Reggae look and the 18+ Legalize corner

*Added 30 November 2026. Steps 382 to 384 and part of 385 coded (2 and 3 December 2026, see *What is coded*); 386 to 388 still a plan. Coding steps 382 to 388. [1.0]: needs no Neo hardware.*

**Priority (owner, 3 December 2026): reserved steps at the end of the distro roadmap.** All decisions on this page and the own-music proposal are accepted; the steps are coded last, and the owner is reminded when they come up. The base-system parts that then go into the ISO: the Roots look as an optional theme (382), the turntable skin (383), Dijana Roots (384), the eggs `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (385), the *Dub waves* screen saver with its start sound (386) and the Roots sounds with the 18+ `LEGALIZE` corner (387).

The owner, who also records reggae as **Ras Voja**, asked for a Rastafarian theme and easter eggs, with his own music in the OS. **Changed on 30 December 2026** (the owner: *"Keep the Legalize theme as 18 plus, keep the link to the compilation, delete the label altogether as a need to ask for approval"*): no label package and no approval to wait for; the sounds are ours and the owner's own. This page describes:

1. the **Roots look** (palette, icons, backdrops, the vinyl turntable in Gramophone, a Dijana variant), which is ours and can ship in the normal system as an **optional** look;
2. the **easter eggs** (Neo DOS commands, a screen saver, a start sound);
3. the **18+ Legalize corner**: the `LEGALIZE` egg and a link to the *Legalizuj 2026* compilation, only on adult (18+) accounts, off for children's accounts.

![Roots look preview: palette, vinyl and roots backdrop](img/rasta-preview.png)

*Preview drawn for Neo (our own shapes, no artwork from the album covers).*

## What is coded (2 and 3 December 2026)

| Step | Coded | Where to see it |
| --- | --- | --- |
| 382 | Palette and stripes (2 Dec.); the three backdrops *Roots*, *Vinyl* and *Sound system*; Roots icons in the Neo menu (crate of records, mixing desk knob, palm, 7-inch single; the woven basket waits for the Bin) | `SETENV look roots` or Win+L; Neo menu › **Pozadina · Backdrop** goes to the next backdrop |
| 383 | The **Gramophone** tile with a turntable: the record turns at 33 or 45 (the red, gold and green rings and the printed lines on the label show it), the tonearm moves across and lifts on pause | on by default with Roots; in any look Neo menu › **Gramofon · Gramophone**; click the record, click 33 or 45 |
| 384 | **Dijana Roots** (pixel overlay on all 12 frames, and `assets/dijana/svg/dijana-roots.svg`): knitted cap, round sunglasses, headphones; she nods on the beat while a record plays; the empty `roots-guest` slot beside the turntable | the Bar's head and Dijana on the Bar in Roots |
| 385 (part) | `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (2 Dec.) | Neo DOS |

**After the owner's test (3 December 2026):** the Gramophone sits under the Calculator when the desk has room (top left on a small desk), comes the first time Roots does and then stays in every look until Neo menu › Gramophone puts it away; every tile (Clock, Meter, Calculator, Gramophone) moves by its title strip. A Roots demo (HTML and a short video, SR and EN) shows the look, facelift, backdrops, progress bar, boot and reset.

The same as a list: step 382 now has its three backdrops and the Roots icons in the Neo menu (Pozadina · Backdrop switches the backdrop); step 383 is the Gramophone tile, whose record turns at 33 or 45 with a tonearm that moves and lifts (on with Roots, or from Neo menu › Gramofon in any look); step 384 is Dijana Roots with cap, sunglasses and headphones, nodding on the beat, and the still empty guest slot; the eggs of step 385 came on 2 December.

**Not yet:** sound. NBPOS has no audio driver yet, so the record turns without music and the skank, dub echo and start sounds are not played; they come with the HD audio driver and with the owner's own instrumentals (see *Own music by Ras Voja*). Also not yet: *Reduced motion* (comes with Settings), the backdrops in 4K and 1366 x 768 as files (the backdrops are drawn for any desk size now), *Dub waves* (386), the Roots sounds and the 18+ corner (387), demo and video (388). The guest slot stays empty until our own second resident is drawn ([RESIDENTS.md](RESIDENTS.md)).

![Roots desk: the Roots, Vinyl and Sound system backdrops with the Gramophone (QEMU, 800 x 600)](img/roots-desk.png)

![Dijana Roots, pixel frames](../assets/dijana/pixel/dijana-roots-sheet-x4.png)

## Rules first

- **Optional, never the default.** Neo Silver stays the default look. Roots is picked in Settings → Looks like any other theme, and one click goes back.
- **No political agitation in the base system for everyone.** The base system has music, colours, vinyl and friendly words. The Legalize theme is marked **18+**: it shows only on adult accounts, never on children's accounts, and it is off until the user turns it on.
- **Our own drawings only.** The album covers and art book are the reference for colour and mood, not material to copy. No characters that resemble film or cartoon characters, no lion or eagle copied from a cover, no flags taken from a picture.
- **Our own sound.** The Roots sounds are made by us or by the owner, who is their only author (CC BY-SA 4.0 or his own permission); nothing taken from records.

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
- the record label shows title and artist;
- *Reduced motion* stops the spin and shows a still record; on battery the spin is slowed.

Inspired by: the turntable in the Winamp skin culture (Windows, 1997 on), the iPod Classic's Cover Flow (Apple, 2007) for the idea that the cover is the control.

## R3: Dijana in Roots (step 384)

- **Dijana Roots** is our own variant of Dijana the basset: round sunglasses, a knitted red, gold and green cap, and a small pair of headphones around her neck. The basset with sunglasses is the character of Ras Voja and Dijana from the owner's own records, so it fits; it is redrawn by us in the same style as [MASCOT.md](MASCOT.md).
- She nods to the beat when Gramophone plays (not with *Reduced motion*).
- **No celebrity names.** The variant is not named after any real artist.
- **Guest slot:** `resident.guest = "roots-guest"` beside the turntable stays empty until our own second resident is drawn. The Running Snake by DJ Nick was dropped on 5 December 2026 (no rights, see [RESIDENTS.md](RESIDENTS.md)). Dijana Roots is drawn by us.

## R4: Easter eggs (steps 385 and 386)

All follow the *Rules for every joke* in [EASTER-EGGS.md](EASTER-EGGS.md): one switch turns them off, never on battery or with *Reduced motion*.

| Neo DOS command | What it does | Where |
| --- | --- | --- |
| `ONELOVE` | ASCII record that spins three times, then: *"One love. Neo is for everyone."* | base system |
| `ROOTS` | ASCII tree whose roots are the folder tree of the current drawer, then: *"A tree without roots does not stand."* (folk saying) | base system |
| `DUB` | The next three lines of output come with an echo (each repeated fainter, indented) | base system |
| `SKANK` | Dijana dances on the off-beat for five seconds in the corner of the desk | base system |
| `IRIE` | *"Irie! Everything is all right."* and a green tick; any key returns | base system |
| `LEGALIZE` | Shows the cover title of the *Legalizuj 2026* compilation in ASCII and a link to the compilation (https://www.ltdfmmusic.rs/); no slogans | **18+ only**: adult accounts, after the user turns the Legalize corner on; never on children's accounts |

- **Screen saver "Dub waves"** (step 386): red, gold and green sound waves rolling slowly across black, with a vinyl record in the middle that turns once a minute. Our own drawing, light enough for a Raspberry Pi 5.
- **Start sound:** with the Roots look, start is a short skank and bass note made by us or by the owner (under two seconds).
- Quotes: we use our own lines and folk sayings; song lyrics only from songs the owner wrote himself.

Inspired by: `fortune` (Unix, 1979), the dub echo of King Tubby and Lee "Scratch" Perry (Jamaica, 1970s), *After Dark* screen savers (Mac, 1989).

## R5: Roots sounds and the 18+ Legalize corner (step 387)

**Status: plan. No approval is needed: everything here is ours or the owner's.**

- **Roots sound font:** the Roots look's sound font (steps 1466 to 1470) is made of our own sounds and the owner's instrumentals: skank notification, dub echo on the Bin, start and shut-down.
- **18+ marking:** the Legalize corner carries an **18+** mark, asks *"Are you 18 or older?"* the first time, and is hidden on children's accounts and in the Kids profile.
- **Link:** the `LEGALIZE` egg and About › *Music* show a link to the *Legalizuj 2026* compilation (https://www.ltdfmmusic.rs/).
- **Switch:** Prefs › Look › Roots › *Legalize corner (18+)*, off by default; one click turns it off again. In Neo DOS: `LEGALIZE ON` (asks the age question the first time), `LEGALIZE OFF`, `LEGALIZE` alone shows the egg when the corner is on, else says how to turn it on; Serbian `LEGALIZUJ ON|OFF`. On a children's account the command answers only *"Not on this account."* The setting is kept as `ENVARC:legalize`.
- **Logo:** Dijana stays the OS logo; no other logo is used.

## Own music by Ras Voja (accepted 3 December 2026)

For beats where the owner is the only author and producer: instrumentals in the base ISO under CC BY-SA 4.0 or the owner's own permission (safe for children's accounts); system sounds cut from his sessions (start, skank notification, dub echo for the trash, shut-down); the *Dub waves* screen saver following an instrumental; quiet instrumental music for the Arcade menu and the first-start tutorial; a "Ras Voja Dub Kit" of stems in Decks for remixing; music for NBPOS promo videos at the next render. Needed from the owner when the steps come up: the list of tracks he fully owns, instrumentals or stems (WAV) and the chosen licence. No extra steps until then; this is part of steps 382 to 388.

## Risks

| Risk | What we do |
| --- | --- |
| **Music copyright.** | Only our own sounds and the owner's own music, where he is the only author. |
| **Graphics copyright.** The covers and art book may contain AI-generated images, photos, and logos of others. AI images may have unclear rights and are not copied. | We draw our own look. Covers are only a reference for colours. |
| **Characters like film or cartoon characters** (for example a lemur and a coyote on a cover). | Not used anywhere in NBPOS. |
| **Flags.** National flags (Ghana, Serbia, Mexico) carry their own rules and meaning. | Not used as decoration; red, gold, green only as colour stripes. |
| **Legalisation content.** It is a political and legal topic, different in each country; schools and children use NBPOS. | Marked 18+, off by default, adult accounts only; children's accounts never see it. |
| **Lyrics** mention cannabis. | No lyrics shown in the base system; children's accounts hide the pack. |
| **Default look.** A strong theme as default could put people off. | Roots is never the default. |

## Decisions (owner, 2 December 2026)

The owner approved all three integrations:

1. **Roots sounds: our own and the owner's own music only** (changed 30 December 2026; the earlier plan of a label pack with written permission is dropped).
2. **`LEGALIZE`: yes, as an 18+ corner** with a link to the compilation, never on children's accounts.
3. **Running Snake by DJ Nick: dropped** (owner, 5 December 2026: we cannot get the rights). The guest slot is now `roots-guest`, for our own character.

Still open: which of the owner's instrumentals go into the Roots sound font.

## Coding steps and estimate

| Step | Work |
| --- | --- |
| 382 | Roots look: theme file with the six colours and contrast check, stripe decorations, icon set, three backdrops, sounds |
| 383 | Turntable skin for Gramophone and its widget (spin, tonearm, label text, Reduced motion) |
| 384 | Dijana Roots variant (SVG and pixel), nodding animation, the empty guest slot |
| 385 | Neo DOS eggs `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` with tests in the boot script |
| 386 | "Dub waves" screen saver and the Roots start sound |
| 387 | Roots sounds and the 18+ Legalize corner: Roots sound font from our and the owner's own sounds, `LEGALIZE` with the link to the compilation, 18+ mark and question, switch and `LEGALIZE ON|OFF`, hidden on children's accounts |
| 388 | Demo page (Roots look tab in the themes demo) and a short video, at the next render milestone |

About **7 person-months** in all. Demo and video are planned, not made yet (render rule: only at milestones).
