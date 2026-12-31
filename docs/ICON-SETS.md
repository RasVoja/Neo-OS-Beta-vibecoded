# Neo icons: theme icon sets and a retro-futuristic base set (adopted)

[Srpski](ICON-SETS.sr.md)

The owner asked (26 December 2026): *"Can we make icon sets like MagicWB/NewIcons on the Amiga and icon packs, by theme? And also a nicer, retro-futuristic base set of icons for file types, drives and so on?"*

**Short answer: yes.** The groundwork is there: step 225 made Neo icons as vector shapes with a 16-colour palette (MagicWB's grey, blue and beige plus eight Neo colours), in four sizes, with a glow and a high-contrast set. Today that is only **8 icons** (Disk, Drawer, Document, Neo DOS, Help, Meter, Bin, Prefs). This proposal grows them into a full base set and adds theme icon sets. **Docs only, nothing is coded**; the steps below were adopted on 26 December 2026 and are in ROADMAP-1.0.

![Preview: the 29-icon base set in six theme icon sets](img/icon-sets/icon-sets-en.png)

The preview above is a real drawing: the same 29 shapes, six palettes. Made by `scripts/make-icon-preview.py en <out.html>`.

**Coded so far (30 December 2026):** round 82 grew the base set to 34 icons (48 grid) and gave each file kind its icon in the Drawer; round 83 gave all 33 looks a set (palette plus style), `ICONS SETS`, `ICONS SET <set>|LOOK` and Prefs › Look › Icons. Picture of the 33 sets: [look-sets-33.png](img/icon-sets/look-sets-33.png). Round 84 added the colour editor `ICONS EDIT` and *my set*. Round 86 grew the base set to **60 icons**, gave nine looks icons of their own (Roots' record, Spectrum's cassette, the QL Microdrive, Ja volim Srbiju's woven basket…), and added `ICONS LIST`, `ICONS MIX` (a group from another set), `ICONS TAKE` (one icon from another set, T in the editor), `ICONS SIZE` (16 to 96 px on the desk) and `THEME RESET`. The grid stays 48, not 64: every shape is on it and every size is drawn from it. Still to do: the lamp that shows state (1439), pixel tuning at 16 and 24 px, editing shapes, importing a picture, `.neoicons` packs (1440).

## 1. What we have and what is missing

| What | Today | Missing |
|---|---|---|
| Neo icons (225) | 8 icons, vector on a 48 grid, 16 colours, 16/24/32/48 px, glow, high contrast | drives by kind, drawers by purpose, file types, programs |
| Drawer (226) | thumbnails through datatypes (QOI picture, first lines of text) | an icon per file type when there is no thumbnail |
| Desk icons (1411) | DH0:, RAM: and the Bin | USB, CD, phone, printer as they come and go |
| Night Neon (1409) | look done | "the icon set is still to come" |
| `.info` icons (1015) | planned for the end of 1.0 | pack format, tool types |
| Icon editor (439) | Theme Central, colours | icon and pixel editor |

## 2. The new base set: Neo Retrofuture

One drawing, many themes. Each icon is a short list of shapes (rectangle, disc, path, line, text) on a 64 grid, so every size from 16 to 96 px is drawn from the same source, and a theme only changes the palette and the style.

**The look** (motto *Retro but future ready*):

- chrome and cream bodies with a soft gradient, a thick dark outline (readable at 16 px, like MagicWB);
- teal and amber accents (Neo Silver), a **status lamp** on every drive and device (cyan working, green done, yellow waiting for you, as in 1424);
- space-age details: an orbit round the network, a rocket for a program, fins and rounded corners;
- the Amiga spirit: a folder is a **Drawer** (with a handle), a floppy for DF0:, a terminal for scripts.

**First list (about 60 icons)**, 29 drawn in the preview:

| Group | Icons |
|---|---|
| Drives and devices | DH0: disk, NVMe/SSD, USB stick, CD/DVD/BD, RAM:, network NET:/SMB/SSH:, floppy DF0:, phone (MTP), printer PRT:, camera, ISO disk image, Bin empty and full |
| Drawers | Drawer, open drawer, Documents, Pictures, Music, Video, Downloads, Received, Games, System (SYS:, LIBS:, DEVS:, FONTS:) |
| File types | text, Quill (ODT/DOCX), PDF, spreadsheet, picture, audio, video, archive (zip, 7z, tar), script, Neo BASIC program, program, font, look (theme), icon pack, Markdown, HTML, e-book, unknown file |
| System | Neo DOS, Help, Prefs, Meter, Caretaker, Treasury, Time Traveller, Tester's desk |

The file-type icon comes from datatypes (226): the Drawer shows a thumbnail first if there is one, and the file-type icon if not.

## 3. Theme icon sets (icon packs)

**RULE (the owner, 26 December 2026: *"Remember as a rule that every theme has its own icon set"*): every theme (look) has its own icon set.** It holds for every existing look and for every new one: a look without an icon set is not finished, just as it must have Dijana's outfit, backdrops and a progress bar. So that the rule holds from day one for all forty-odd looks, every look gets a set **derived from its theme file** (224): the look's palette + one of four styles (gradient, flat, pixel, neon); the hand-drawn sets in the table below replace it as they arrive.

Every look has its default set, and the user can mix them ("Icons from another look"). A set is not a new drawing but **palette + style** over the same shapes, so each set is a few kilobytes; for a few icons the pixel sets have hand-tuned 16 and 24 px versions.

| Set | Style | For the look | Inspired by |
|---|---|---|---|
| **Neo Retrofuture** | chrome, cream, teal, amber, lamp | default, Neo Silver | MagicWB (Amiga, 1993); Tango palette (2005); Haiku HVIF icons (2006) |
| **Classic 8 colours** | eight colours, pixels at 32 px | First Desk, Workbench | MagicWB (Martin Huttenloher, Amiga, 1993, to be checked) |
| **Glow** | full colour, yellow glow round the chosen one | Amiga 4, Reaction | GlowIcons (AmigaOS 3.5, 1999); AmigaOS 4 icons (2006) |
| **Night Neon** | dark bodies, pink and cyan neon | 1409 | Candy Icons (Linux, 2019) |
| **Galaksija 83** | green phosphor, pixels at 24 px | Galaksija, Yugonostalgia | the Galaksija screen (Voja Antonić, 1983) |
| **Ја волим Србију** | red, blue, white, cream cloth | 590 to 597 | Pirot kilim and folk embroidery (our drawing) |
| Turkish Delight (later) | pastel, glossy gel | 1408 | Aqua (Mac OS X, 2000) |
| Soft for kids (later) | big, round, clear | 1410, kids' profile | icons for children (general) |

**An icon pack as a file** (like NewIcons and Amiga icon packs): one `.neoicons` file (zip) with the palette, the style, the list of which file type gets which icon, and optionally its own shapes or pixel pictures. Drop it on Prefs › Look › Icons and it shows at once, with no restart (*try before you click*, 1419). The same pack exports as a freedesktop theme for Linux programs (723), and the `.info` files of 1015 can carry an icon from the pack.

**Licences:** the original MagicWB, NewIcons and GlowIcons drawings are not free to ship; **we copy no pixel**, only the idea (few colours, thick outline, glow). Free sets a user can import as a pack (licences to be checked before shipping): Tango (public domain), Haiku icons (MIT), Papirus (GPL-3.0).

### All 33 looks in the code, each with its own set

| # | Look | Icon set |
|---|---|---|
| 0 | Neo Silver | Neo Retrofuture (base) |
| 1 | ICE Look | ice: clear blue glass, thin lines |
| 2 | Roots | red-yellow-green, vinyl and speaker |
| 3 | ICE 8 | ICE in 8 colours, pixels |
| 4 | Grey Office | flat grey, 3D edge like 1995 |
| 5 | Clear Grey | flat, one colour, thin outline |
| 6 | I love Serbia | tricolour, Pirot kilim, embroidery |
| 7 | High contrast | black, white, yellow (already in 225) |
| 8 | Ambient | MorphOS style, soft gradients |
| 9 | AmigaOS 4 | Glow (GlowIcons style) |
| 10 | Workbench | Classic 8 colours (MagicWB style) |
| 11 | AROS | blue-grey, AROS spirit, our drawing |
| 12 | Gold Cabinet | gold and dark wood |
| 13 | GEOS | black and white, 16 px pixels |
| 14 | Spectrum | bright ZX colours, pixels, slanted rainbow |
| 15 | SymbOS | CPC palette, pixels |
| 16 | Grey Office 2000 | grey with a soft gradient |
| 17 | Glass | see-through glass, reflection |
| 18 | Retro Window | 16 colours, 32 px pixels |
| 19 | Soft Dock | big, rounded, shadow |
| 20 | Frost | white-blue, frost on the edges |
| 21 | GEM Look | black, white, green, pixels |
| 22 | MiNT Look | GEM with colour, crisp |
| 23 | Press Desk | paper and lead, black on cream |
| 24 | Lilac Pad | lilac and grey, round buttons |
| 25 | Turbo Black | black with red and chrome |
| 26 | Night Cat | black and red, sharp corners |
| 27 | Starke (one strong colour) | one strong colour on white |
| 28 | Bright Pane | light, flat, thin lines |
| 29 | First Desk | Classic 8 colours, pixels |
| 30 | Candy | pastel rose and pistachio, glossy gel |
| 31 | Night Neon | dark, pink and cyan neon |
| 32 | Kids Soft | big, round, clear colours |

Planned looks get their set with their own step: Obsidian (1427), Code (1430 to 1432), Galaksija 83 and Yugonostalgia (580 to 586), Roots/Korenje (382 to 388), Brass Works and Anarcho, Osternostalgie, Paper and every future look.

### The theme editor: change an icon or any part of a look

The owner (26 December 2026): *"Do it for all themes, and leave a way to change icons or theme elements in the theme editor."* Theme Central (439) becomes a full editor:

| What you change | How |
|---|---|
| One icon | double click an icon in the set: shape (vector) and pixel editor, take the same icon from another set, or import a picture (PNG, SVG, QOI) |
| The whole set | the set's palette, style (gradient, flat, pixel, neon), outline width, glow, size |
| Parts of the look | colours, gadgets (buttons, sliders, frames), fonts, rounding, transparency, backdrops, Dijana's outfit, progress bar, pointer, sounds |
| Saving | *Save as my look* makes a copy (the original is never overwritten), *Back to factory* per part or whole; export as `.neoicons` and a theme file for sharing |

An end user never has to touch it; whoever wants to changes one icon in two clicks. Neo DOS `THEME EDIT`, `ICONS EDIT <icon>`, `THEME RESET <part>`; Neo BASIC the same.

## 4. How it is used

| Where | What |
|---|---|
| Prefs › Look › Icons | drop-down list of sets with a preview, switch *Icons follow the look*, size slider 16 to 96 px; *Advanced*: mix sets by group (drives from one, files from another) |
| View › Icons | quick set choice, More options… |
| Right click on an icon | *Change icon…* (from a set or from a file) |
| Treasury › Icons | community packs |
| Theme Central (439) | the icon and pixel editor opens a set |
| Neo DOS | `ICONS SET retrofuture|classic|glow|neon|galaksija|srbija`, `ICONS LIST`, `ICONS INSTALL <file>`, `ICONS EXPORT`; SR `IKONE POSTAVI …` |
| Neo BASIC | `ICONS SET "galaksija"` |

End user: picks a look and the icons follow. Customisation: mixing sets, your own pack, the editor.

## 5. Adopted steps (from 1436; next free after them 1442)

| Step | What | Version | Estimate |
|---|---|---|---|
| 1436 | **Neo Retrofuture base set**: about 60 icons on a 64 grid (growing 225), status lamp, file type → icon links through datatypes (226), device icons on the desk as they come (1411) | 1.0 | 3 pm |
| 1437 | **Every theme has its own set, for all 33 looks** (owner's rule, *"Do it for all themes"*): a hand-tuned set for every look in the table in section 3 (palette + style + a few icons of its own per look), a set derived from the theme file only as a stand-in for a new look; Night Neon closes 1409; a look picks its set; Prefs › Look › Icons, `ICONS SET`; a CI check that no look is without a set | 1.0 | 5 pm |
| 1438 | **Theme editor: change icons and parts of a look** (the owner, 26 December 2026): Theme Central (439) changes one icon (vector and pixels, take from another set, import a picture), the whole set (palette, style, outline, glow) and parts of the look (colours, gadgets, fonts, rounding, transparency, backdrops, Dijana's outfit, progress bar, pointer, sounds); *Save as my look*, *Back to factory*; pixel tuning at 16 and 24 px | end of 1.0 | 2.5 pm |
| 1439 | **The icon shows state**: read and write lamp (with 1016), full Bin, a stick being ejected, a file being copied; the chosen glow per set | 1.0, with 1016 | 1 pm |
| 1440 | **Icon pack as a file** (`.neoicons`): import, export, freedesktop export for Linux programs (723), a pack icon in `.info` (1015) | 1.1 | 2 pm |
| 1441 | **Treasury › Icons and a guide for icon artists**: community packs, docs/ICON-GUIDE (grid, palette, rules, SR and EN), Turkish Delight and Soft for kids sets | 1.1 | 1.5 pm |

Total: **1.0 = 11.5 pm**, **1.1 = 3.5 pm**. Written into ROADMAP-1.0 (SR+EN), the size table and the planned updates list.

## 6. Serbian angle

- The **Galaksija 83** set (green phosphor, Voja Antonić, 1983) and the **Ја волим Србију** set (tricolour, Pirot kilim, embroidery).
- Icon names in Serbian Latin and Cyrillic from day one (Fioka, Kanta, Pero), the icon label font with Serbian letter forms (б, г, д, п, т).
- The font icon shows *Aa* and *Жж*, so you see at once that a font has Cyrillic.

## 7. Inspired by

| Source | Platform | Year |
|---|---|---|
| MagicWB (Martin Huttenloher, to be checked) | Amiga | 1993 |
| NewIcons (Nicola Salmoria and Eric Sauvageau, to be checked) | Amiga | 1997 |
| GlowIcons | AmigaOS 3.5 | 1999 |
| Workbench 2.0 icons | Amiga | 1990 |
| Haiku HVIF vector icons | Haiku | 2006 |
| Tango icon palette | Linux | 2005 |
| Candy Icons | Linux | 2019 |
| The Galaksija screen (Voja Antonić) | Galaksija | 1983 |

Note: the MagicWB credit in `user/neo-gfx/src/icons.rs` now names Martin Huttenloher, as FEATURES does (fixed in round 82, step 1436).
