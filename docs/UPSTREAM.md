# Giving back to free software: the upstream way (steps 787 and 788)

*Serbian version: [UPSTREAM.sr.md](UPSTREAM.sr.md)*

The owner decided (16 December 2026): *"put it in the promo, in the tasks, and upstream as a standard feature of the OS whenever FLOSS software is extended"*. So whenever Neo Boing Platinum OS adds something to a free program it ships, the work follows one fixed order, and the user can see it in the system. Docs only, nothing is coded.

## The rule in three steps

| Order | What Neo does | When | What stays in Neo |
| --- | --- | --- | --- |
| 1 | **Neo add-ons and services first**: plug-ins, extensions, presets, palettes, templates, and Neo services the program already talks to (portals, D-Bus, thumbnailers). The program's own code is not touched | always first, from 1.0 | the add-on, in a Neo package |
| 2 | **A patch upstream after that**: what cannot be done through an add-on goes to the program's own project as a merge request, with a test and a description in English | when an add-on is not enough, from 1.1 | nothing, once upstream accepts it |
| 3 | **A fork only if upstream refuses**: a small public Neo branch with only the refused change, rebased on every upstream release, with the reason written down | only after a clear no | the smallest change, kept public |

Every change has one line in the public **upstream list** (`docs/upstream/LIST.md`, made when step 787 is coded): program, change, kind (add-on, patch, fork), link, status (*in Neo*, *sent*, *accepted*, *refused*), date. A patch that upstream accepts is removed from Neo with the next upstream release.

Licences: add-ons and patches carry the program's own licence (GIMP and Inkscape GPLv3 or later, Kdenlive GPLv2 or later, MLT LGPL) and credit their authors; Neo's own code stays GPLv3.

## General and automatic (the owner, 17 December 2026)

The upstream way is **a general rule for every Neo contribution to any free program**, not a decision per program. It applies by itself: every roadmap step that adds to, fixes or translates a free program gets the three-step order above and a line on the upstream list **without a separate decision**. GIMP, Inkscape, Kdenlive and Audacity are only the first examples. When a step is coded, its upstream line is part of *done*, the same as its SR and EN docs.

## Our programs, not the plain ones

Where Neo has its own modified program, **Neo offers only its own version**. The Treasury, the Installer (*What to install*), the start menu and the promo do not offer the plain upstream program next to it (no plain GIMP beside NeoPhoto, no plain Audacity beside Wave). Every Neo program still says what it is built on (the APP-NAMES rule: splash, About, Help) and thanks its authors. Until a Neo version is coded, the upstream program may run in the Linux box, marked *temporary*. Anyone can still install anything from Flathub in the Linux box themselves; Neo simply does not put it on the shelf.

**What is new, and why it is easier (to stress in docs and promo):**

| Neo program | Built on | What Neo adds | Why it is easier to use |
| --- | --- | --- | --- |
| **NeoPhoto** | GIMP and Inkscape | raster and vector in one program, *Save for Neo*, smart repair (841), theme palettes, correct Serbian Cyrillic italics | one place for photos and drawings, no choosing between two programs |
| **NeoFilm** | Kdenlive and MLT | proxies made in the background, FFV1 master, AV1 on the graphics card, Neo export profiles | 4K editing on an ordinary PC, export in one click |
| **Wave / Talas** | Audacity | a mode of Gramophone, live effect preview, loudness to EBU R128, regions to files, sharing between modes | fix a recording without leaving the music program |
| **Voyager / Putnik** | WebKit | engine per site, Shield on from the start, page in Cyrillic or Latin, Mojeek without AI, Retro view (877) | calm, private browsing with no setup |
| **Gramophone / Gramofon** | HippoPlayer, libopenmpt, Hydrogen, projectM | Library, Disc, Production and Edit in one window, Amiga and chip formats, theme skins | all music work in one place |
| **Quill / Pero** | Neo's own program (own DOCX, ODT, RTF in 1.0); LibreOffice behind it for hard cases | plain text, Markdown and HTML modes, send as mail | write and send without format worries |
| **Album** | gThumb | Neo Kit interface, Smart Drop, camera import (738) | photos sorted with no setup |
| **Cabinet / Ormar** | Haiku Tracker, libarchive | two panels, archives and discs as folders, `UDF:` (869) | one file manager for disks, discs, phones and archives |

**Promo line:** *Not a bundle of other people's programs: Neo programs built on free software, made easier, with what we improve sent back.* SR: *Nije paket tuđih programa: Neo programi na slobodnom softveru, olakšani, a ono što poboljšamo vraćamo.*

## The first three programs

No new program: everything lives inside NeoPhoto, NeoFilm and the Linux box (the rule *more in each program*).

| Program in Neo | Upstream | Neo add-ons and services (step 787, 1.0) | Patches upstream (step 788, 1.1) |
| --- | --- | --- | --- |
| **NeoPhoto** (raster) | GIMP 3 | Python plug-ins: *Save for Neo* (export presets for desk pictures, icons and thumbnails), the Neo colour profile, a palette (`.gpl`) for every Neo theme, Neo brushes and templates (A4 letter, poster, Dijana stickers) | what the test sheet of step 727 finds that only GIMP can fix: theme hooks, portal file dialog details, Serbian text |
| **NeoPhoto** (vector, the Inkscape part) | Inkscape 1.x | extensions (`.inx` with Python): export to the Neo icon set (step 225) in every size, theme palettes, templates, a Dijana symbol library | the same as above for Inkscape |
| **NeoFilm** | Kdenlive over MLT | render profiles for the Neo player and phones, effect and transition presets, title templates, LUTs per theme, a Neo keyboard scheme with the Win key, proxy settings of steps 286 to 291 | fixes found in steps 727 and 732, MLT fixes where they belong |
| **Wave** (Gramophone's Edit mode, added 17 December 2026, step 867) | Audacity 3.x (GitHub, audacity/audacity) | Nyquist plug-ins and macros: loudness presets (EBU R128, RTS, streaming, podcast), mastering chain presets, *Cut a cassette into songs*, Neo theme colours, the Win-key keyboard scheme; the Neo file dialog and menus through the services below | spectral repair, regions export and loudness details that a plug-in cannot do, Amiga 8SVX import and export, Serbian Cyrillic and Latin translation fixes (to the Audacity translators) |

Services that all three use without a patch: the Neo file dialog through the xdg-desktop-portal (step 726), menus in the Neo menu bar through the D-Bus global menu (step 725), the Neo theme for GTK and Qt (step 723), Neo thumbnails (step 226).

After these three the same way applies to **every free program Neo adds or extends** (gThumb for Album, the Open Games Pack, LibreOffice in 1.1, Linux box programs in step 750): it is a standard part of extending FLOSS software in Neo, not a one-off.

## Where you see it in the system

| Where | What |
| --- | --- |
| **Help › Neo add-ons and upstream** (pull-down item in NeoPhoto, NeoFilm and Album) | which Neo add-ons this program has, and what was sent to its authors |
| **Treasury (the open-source program catalogue), the program card** | a tab *Neo and upstream*: add-ons, sent patches, accepted patches, a fork if there is one, with links |
| **Start menu › System › Giving back** | the whole upstream list, sorted by program |
| **Neo DOS** | `UPSTREAM` (the list), `UPSTREAM gimp` (one program), `UPSTREAM STATUS` (sent, accepted, refused) |
| **About** of every program | *Built on GIMP 3 (GPLv3), Neo add-ons: 6, accepted upstream: 2* and thanks to the authors |

## Steps

| Step | What | Version | About |
| --- | --- | --- | --- |
| **787** | **Neo add-ons first and the upstream list**: the add-ons and services above for GIMP, Inkscape and Kdenlive, the public upstream list, the Treasury tab, the Help item, the start-menu entry, `UPSTREAM` in Neo DOS, and the rule written in CONTRIBUTING (add-on, then patch, then fork). Comes after 723 to 727 | 1.0, group 2 | 1.5 pm |
| **788** | **Patches upstream as a standard way**: what add-ons cannot do goes to GIMP (GNOME GitLab), Inkscape (GitLab) and KDE Invent (Kdenlive) as merge requests with tests; Serbian translations to the translation teams; a fork only if refused, kept small and public; accepted patches leave Neo with the next upstream release; the same way for each new upstream release with step 732 and for every FLOSS program added later | 1.1 | 2 pm |

Every new upstream release still gets its check of 20 to 40 hours per program (steps 727 and 732); step 788 only adds the sending back.

## Our FLOSS contributions, in one list (for docs and promo)

The owner asked (17 December 2026) that Neo's contributions to free software stand out in the docs and the promo. Every one of them goes by the same rule (add-on, then patch, then fork only if refused) and appears on the public upstream list once coded.

| Upstream project | What Neo gives back | Steps |
| --- | --- | --- |
| GIMP | patches from the NeoPhoto test sheet, Serbian translations | 787, 788, 727, 732 |
| Inkscape | the same for vectors | 787, 788 |
| Kdenlive and MLT | fixes from NeoFilm, Serbian translations | 787, 788 |
| **Audacity** | fixes from Wave (spectral repair, regions, loudness, 8SVX), Serbian translations | 867, 788 |
| AROS | Serbian catalogs, `serbian.language`, keymaps | 810 |
| GNOME and KDE translation teams | Serbian Cyrillic and Latin | 788, 758 |
| Disc tools (libburnia, udftools, dvdisaster) | fixes found while building the `UDF:` handler and disc checks | 869 |
| NetSurf | fixes found in Voyager's Retro view | 877 |

**Promo line:** *Built on free software, giving back: GIMP, Inkscape, Kdenlive, Audacity, AROS and the Serbian translations.* A counter in Help › *Neo add-ons and upstream* and on the README shows sent and accepted patches when step 787 is coded.

## Serbian angle

The Serbian translations of GIMP, Inkscape and Kdenlive (Cyrillic `sr`, Latin `sr@latin`) that Neo checks for steps 727 and 758 go back to the GNOME and KDE translation teams, so every Linux user in Serbia gets them, not only Neo users. Problems with Serbian Cyrillic letter forms (б, г, д, п, т in italics) are reported to the font and toolkit projects. Promo line: *Neo builds on free software and gives back, in Serbian too.*

## Inspired by

| Source | Platform | Year |
| --- | --- | --- |
| "Upstream first" foundation (stay close to upstream) | Fedora | 2008, to be checked |
| DEP-3 patch tagging (Forwarded, Applied-Upstream) | Debian | 2009 |
| Upstream first for kernel changes | ChromeOS | 2010s, to be checked |
| GIMP plug-ins and Script-Fu | GIMP | 1997 |
| Inkscape extensions | Inkscape | 2000s, to be checked |
| MLT presets and Kdenlive render profiles | KDE, MLT | 2000s, to be checked |
| Ports that send fixes back to their authors | MorphOS, Haiku | 2000s, to be checked |

## Promo

- Slogan: *Built on free software, giving back.* Serbian: *Gradimo na slobodnom softveru i vraćamo.*
- Where: README (section *Built on open source*), the promo brochure, the loud 1.0 launch (FLOSS Reddit, Hacker News, OSNews), the *What 1.1 brings* page. Nothing is posted without the owner's go.
- Video and demo: a short scene *Help › Neo add-ons and upstream* and the Treasury tab, rendered at the next milestone, SR and EN.
