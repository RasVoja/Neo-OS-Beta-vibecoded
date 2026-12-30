# Neo Boing Platinum OS: logo for social groups and the OS (2026-12-10)

The starting point is Vojin's proposal (platinum sphere, blue orbit, "NEO BOING / PLATINUM OS"). I kept the style (platinum, blue orbit, black background, pixel boot) and fixed what gets in the way.

## What changed

| Issue in the proposal | Fix |
|---|---|
| The monogram reads as "NS" or "N3" | A clean **N + B** sharing one stem (variant B) |
| A shiny ball + "Boing" recalls the Amiga Boing Ball (a registered mark) | A flat platinum **disc with a blue field**, no bounce shadow |
| The logo competes with Dijana | Dijana goes **inside** the mark (variant A); B is a secondary mark |
| Heavy glow, unreadable at 16–32 px | Flatter colours, thick rim, checked at 256/64/32/16 px |
| The boot image is a grey raster | A 64×64 colour pixel mark and a bar with red "ticks" |

## Three variants

| Variant | What it is | Where |
|---|---|---|
| **A · Dijana seal** | Dijana's head (from assets/dijana, unchanged) in a platinum disc, blue orbit, a red dot in her scarf colour | Social avatar, OS logo, banner, box |
| **B · NB monogram** | N and B sharing a stem, same orbit and dot | Favicon, 16–32 px icon, button, watermark |
| **C · Pixel 64×64** | A reduced to 10 colours, crisp pixels | Boot screen, Neo DOS, GRUB |

Suggestion: **A as the main logo, B only for tiny sizes, C for boot.**

## Serbian/Yugo angle
- A Cyrillic version of the lockup: "НЕО BOING / ПЛАТИНУМ ОС" (BOING stays in Latin).
- The red dot on the orbit is the colour of Dijana's partisan scarf (no star in the mark; the star stays on Dijana).
- The pixel variant nods to Galaksija (1983) and 8-bit boot screens.
- Banner slogan: "The OS with a human face" (SR: "OS sa ljudskim licem · ОС са људским лицем").

## Decisions (Vojin, 2026-12-10)
1. Main mark: **A + B + C** (A logo and avatar, B favicon 16–32 px, C boot).
2. Cyrillic: **BOING stays in Latin** ("НЕО BOING / ПЛАТИНУМ ОС"), because "Боинг" reads as Boeing.
3. The red dot **stays**: it looks like an atom and gives a light wink at the Boing ball (no checkerboard).

## Files

Everything is in [assets/logo/](../assets/logo/): marks A, B and C (SVG), the mark with the name in Latin and Cyrillic, 800 px avatars, 1500 x 500 banners (SR and EN), 1920 x 1080 boot pictures, `pregled.png` and `tools/` (scripts; text is outlined, Inter Display font, OFL).

## Pictures for channels

JPEG pictures for the project's channels (23 December 2026), in [assets/logo/social/](../assets/logo/social/), on one plain background colour (#060b17):

| File | Size | Where |
|---|---|---|
| `NBPOS-logo-1024x1024.jpg` | 1024 x 1024 | Reddit and Telegram avatar (mark A; fits the round crop) |
| `NBPOS-banner-2048x1152.jpg` | 2048 x 1152 | Odysee channel banner (mark A with the Latin name) |

Both are made from the SVGs in this folder; no third-party artwork. Channel links are in the README, section *Community*.

## Quiet boot screen (variant C in the kernel)

From this change the PC boot shows only the logo (variant C, 64 x 64, drawn 3 or 4 times larger), the name, the look's line and a progress bar. The bar moves with every line of the boot log; every eighth segment is in the red of Dijana's scarf.

| Key or entry | What you see |
|---|---|
| Nothing | Logo and bar until the desk appears |
| **Esc** during boot (USB or PS/2 keyboard, or the serial line) | The boot log, with everything printed so far, under the usual head |
| GRUB entry "text only" or "boot self-test", or `neo.log` on the boot line | The log from the start, as before |
| A kernel panic | Always the log |
| `BOOTLOG` in Neo DOS | The whole log at any time after boot |

The logo data is `fortress/src/logo64.rs`, made from `assets/logo/C-piksel-64.svg` by `assets/logo/tools/make_logo_rs.py`.

## Inspired by

| Idea | Source | Platform | Year |
|---|---|---|---|
| Logo and bar, Esc shows the messages | Plymouth | Linux (Fedora, Ubuntu) | 2008 |
| Verbose boot on a key | Mac OS X, Cmd+V | Macintosh | 2001 |
| Pixel boot logo | Galaksija | Yugoslav home computer | 1983 |
