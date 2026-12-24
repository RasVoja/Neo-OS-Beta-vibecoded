# Residents

**English** · [Srpski](RESIDENTS.sr.md) · Plan, 27 November 2026, updated 10 December 2026

Dijana is the first resident and the default logo; the system logo follows the resident you pick (step 624). More residents are **our own characters**, drawn by us, so that the rights stay with the project: the Mangalica piglet, the Cat and the Chimpanzee, picked in the Neo menu.

**Dropped (owner's decision, 5 December 2026):** the Snake from the song "Ide zmija" (DJ Nick) is no longer a resident candidate, because we cannot get the rights we would need. Its concept, demos, videos and the `running-snake-djnick` slot are removed. The Crystal theme stays as a proposed look, credited to its author (see below); Crystal brings no character of its own, and Dijana is its host as in every look.

## What a resident is

A package of animations, sounds and rules made with a tool from the Neo SDK. It only receives events from the system; it sees no files and no network, and shows no adverts. Residents are bought once and without subscription; community residents are free under a free licence; well-known characters need an official licence.

## What any licensed resident needs

| # | Need | Notes |
| --- | --- | --- |
| 1 | **A written licence** | Covers the character only, only for this OS, a test phase first. A lawyer for intellectual property in Serbia before signing |
| 2 | **Who holds the rights** | The character, a song (composition, lyrics) and a recording may belong to different people. Get a short written confirmation of who owns what |
| 3 | **The artwork** | Who draws it, and a written transfer or licence from that artist. Pixel, vector and animation versions, like Dijana's |
| 4 | **Music** | Safest: ship none. A resident dances to whatever plays in Gramophone (beat detection) |
| 5 | **The resident framework** | Event feed, package format (sprite sheet, atlas, rules file), Neo SDK tool, a picker in Settings, a store entry. Not built yet; comes with the desktop |
| 6 | **Test build rules** | Closed testing with named testers, marked TEST, with an end date. A licensed resident's files live in a **separate package with its own licence file**, never in the public GPL repository |
| 7 | **Keep licences apart** | The GPL covers Neo's code. It gives no right to a licensed character, and that licence gives no right over the code |

## Pick your resident (10 December 2026)

The owner chose **all three** proposals, with a choice in the menu. Steps 620 to 624 in [ROADMAP-1.0.md](ROADMAP-1.0.md), not coded yet.

| Resident | Character | Serbian angle | Progress bar (PB7) |
| --- | --- | --- | --- |
| **Dijana** (default) | The basset: sleeps, sniffs, jokes | Red partisan scarf | Walks along the bar, sits at the end |
| **Mangalica piglet** | Curly; sniffs files like truffles, rolls in the Bin, bristles on an error | The old curly breed of Zasavica and Vojvodina | Trots along the bar, curls get curlier as it fills |
| **Cat** | Sleeps on the Bar, chases the pointer, purrs when a job is done | A Serbian yard cat; the user names it | Pounces on the fill at the end |
| **Chimpanzee** | Carries tools and "fixes" things; at home in Neo DOS and the Toolbox | A nod to Belgrade Zoo's famous escaping chimp, without using his name | Pushes the fill like a wheelbarrow |

**Where you choose:** Neo menu › Resident, and the pull-down Settings › Resident (Dijana, Mangalica piglet, Cat, Chimpanzee, none). Kept in `ENV:resident`. **The logo follows the pick** (step 624): the resident's head in the platinum disc on the Bar, in the Neo menu, About and Help, and a 64 x 64 pixel version on the boot screen; the NB monogram stays the same, and *none* shows only the monogram. Each resident also gets the outfit of every look, as Dijana does in Roots. The project's public brand stays Dijana. Children's profiles get the same choice. With the piglet picked, the *Ја волим Србију* feast defaults to lamb or gibanica on the spit, not the piglet.

Inspired by: Clippy (Office 97, 1997), Neko (Mac, 1989), Tamagotchi (1996); BonziBuddy (Windows, 1999) is what we avoid: no ads, no data.

## Residents coded (24 December 2026, round 10, steps 620 to 624)

| Resident | End user | Power user |
| --- | --- | --- |
| Dijana (the default) | View › *Resident (next)*, or the Neo menu | `RESIDENT dijana` (SR `STANAR`) |
| Mangalica piglet | the same menu item, one click a resident | `RESIDENT piglet` |
| Cat | | `RESIDENT cat` |
| Chimpanzee | | `RESIDENT chimp` |
| None (the NB monogram on the Bar) | | `RESIDENT none`, `RESIDENT NEXT` |

- Every resident has twelve pictures (64 x 48) and its own head for the Bar logo (624); they are made by `scripts/make-residents.py` into `user/neo-gfx/src/residents.rs`, and a sheet of all pictures is in `assets/residents/residents-sheet.png`.
- The choice is kept in `ENVARC:resident` and comes back after a start; desk tag 47.
- The Roots and Srbija decorations (the cap, the spit) stay with Dijana only.

## Your own resident: your dog from photos or the webcam (23 December 2026)

The owner asked for more customisation: put your own dog (or cat, or toy) in as the resident, from photos or one webcam shot, with a name of your choice. Steps **1218 to 1221** in [ROADMAP-1.0.md](ROADMAP-1.0.md), version 1.1, about 6.25 pm, not coded yet.

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 1218 | From 1 to 7 photos: offline cut-out, pose set for the seven states, name, sounds | Drops a few photos, gets the dog | Edits the cut-out, poses and rules file in `ENVARC:residents/<name>/` |
| 1219 | From one webcam shot: consent screen, light check, short burst, camera turns off | Points the camera, says yes | Burst size, timer, frames picked by hand |
| 1220 | Name with Serbian forms, voice, how often it talks, editable messages (SR and EN) | Names it, picks how often it talks | Every message line, pitch, own bark, `RESIDENT SAY` |
| 1221 | A resident per profile; share only with the other profile's yes; parent lock in Kids' Room | Each family member has their own | Share, lock, set by command |

**Rules.** The custom resident replaces only the desk helper; **Dijana stays the logo** (the Bar head, About, boot screen, README, promos), and step 624 does not apply to custom residents. Photos and webcam frames never leave the computer, the cut-out runs offline, and the source pictures are deleted when the step is done unless the person ticks *Keep the photos*. A custom resident leaves the computer only when the person exports it. A person found in a webcam frame is cut out after a question; the Brain does not learn from these pictures.

## The guest slot in the Roots look

Step 384 made an empty guest place beside the Gramophone turntable, where a guest resident can dance while a record plays. Since 10 December 2026 it is named `resident.guest = "roots-guest"` and stays empty until our own second resident is drawn.

## Crystal theme credit

Crystal (AmigaOS 4 skin) © Nikola Tomić (DJ Nick, Nykk Deetronic), Deetronic Design Studio, 2012-2013. A Neo Crystal look comes only with his written licence; until then we do not draw or imitate it. His work: [deetronic.rs](https://deetronic.rs/), [about](https://deetronic.rs/about/), [Behance](https://www.behance.net/djnick).

## Order

Resident framework with Dijana first; then the three residents of steps 621 to 623; licensed characters only after that, each with a written licence.
