# Sound and motion for every theme: the last part of the roadmap

**English** · [Srpski](THEME-SOUND-MOTION.sr.md) · Planned 3 December 2026.

*The owner asked (3 December 2026): "Let the theme upgrades with sound and animations (for all of them) go at the very end of the roadmap." So steps **600 to 611** are the **last item of the roadmap** (item 40 in [PROGRESS.md](PROGRESS.md), the last row of [ROADMAP-1.0.md](ROADMAP-1.0.md)). They come after every other planned step, also after steps 590 to 597 of the Cyrillic look. Everything here is **[1.0]**, optional, and no new program: it fills parts T6 (Sounds) and T7 (Effects) of the theme kit ([THEME-KIT.md](THEME-KIT.md)) for every theme.*

## The dependency: sound needs the audio driver

| What | Needs first | Today |
| --- | --- | --- |
| **Animations** (steps 600 to 608) | Neo Kit and the theme file (222 to 224), the theme kit (1051 to 1053), the effect profiles ([EYE-CANDY.md](EYE-CANDY.md)) | Can run on the framebuffer, GPU class 0, without a driver |
| **Sounds** (step 609) | **Step 146: the audio driver** (Intel HDA → ALSA → PipeWire, the first slice of Sonic Weapon) | **NBPOS has no audio driver, and it is not in the plan for now.** Step 609 stays blocked until step 146 is done |
| **Animations that follow the music** (step 610) | Step 146, Sonic Weapon core (331), theme skins and visualisations (384, 441) | Blocked, like step 609 |

Until the audio driver exists, every animation runs in silence or to a steady built-in beat, so nothing waits on sound except steps 609 and 610.

## The rules for every theme

- **Calm by default.** Animations follow the effect profiles *Off / Calm / Full / Custom*. *Calm* shows only the small, slow ones; *Reduced motion* and *Reduced flashing* turn them all off; Win+Shift+F12 stops everything at once.
- **Sounds off or quiet by default**, and always under the system volume. All sounds are our own recordings or the owner's instrumentals; no samples from other systems.
- **Same function in every theme.** An animation never hides the percentage text, a button or a message.
- **Pull-down menu and icon** (the owner's rule): Neo menu › *Look* › *Sound and motion* (SR: *Izgled › Zvuk i pokret*) with a switch per theme, and a small note-and-wave icon in the Look window. Neo DOS: `SETENV themesound on SAVE`, `SETENV thememotion calm SAVE`.

## What each theme gets

| Theme | Animations | Sounds (after step 146) | Inspired by |
| --- | --- | --- | --- |
| **Yugonostalgia** | The **car that is pushed** to start: a small hatchback pushed by a figure, coughs smoke and drives off (busy pointer and boot); the **workers' council votes**: hands go up one by one as the progress bar fills, then *"Approved"*; **Galaksija palettes**: the Neo DOS window and backdrop cycle through Galaksija, Orao, Pecom and TIM-011 colours with a CRT flicker | Piano-key click, the car's cough and start, the council's gavel, the end-of-programme tone | Galaksija (1983), Orao (1984), Pecom (1985), TIM-011 (1987); everyday Yugoslav life of the 1980s |
| **"Ја волим Србију"** (the Cyrillic look) | The **piglet on the spit** turns along the progress bar and **gets more golden and rosy** as the percentage grows (lamb or *gibanica and proja* when chosen); the **Kolo**: a ring of small dancers circles the visualisation and the screen saver, faster at the end | Frula, a knock on the door, a short truba fanfare at 100% | Šumadija village feasts; the kolo (UNESCO list, 2017) |
| **Roots** | The **Gramophone at 33 and 45**: the record speeds up and slows down when the speed is switched, the label wobbles a little, the tonearm swings on and lifts on pause, dust in the light | Needle drop, the hum of the turntable, dub echo on notifications, the owner's instrumentals | Jamaican sound systems (1950s on); Technics SL-1200 (1972) |
| **Brass Works** (steampunk) | Cogs turn in the title bars while a program is busy, steam puffs on open and close, the pressure-gauge needle shakes near 100%, the pocket-watch Clock ticks | Steam hiss, ticking, a small whistle at 100% | Steampunk (K. W. Jeter, 1987); Babbage's Difference Engine (1822) |
| **Retrofuture** (Anarcho and the retrofuture backdrops) | Scanlines that drift, a short red glitch on open (safe for photosensitive users), zine pages that flip on the backdrop, the *Pirate Signal* line | Short radio static, a tape stop, a typewriter for the zine | Cyberpunk zines (1980s); pirate radio (1960s on) |
| **Neo Silver** | The **Platinum Ball**: the Boing ball bounces along the progress bar and on the boot screen; a soft shine runs over the Bar once a minute | The ball's bounce, a soft chime at start | Boing Ball (Amiga, 1984); Mac OS 8 Platinum (1997) |
| **ICE Look** | QL style: the ICE 4 and ICE 8 palettes flash in on start, stipples slide in under windows, the *Microdrive* tape loop turns while busy | The QL beep (our own copy of the tone, not a sample), the Microdrive whirr | Sinclair QL (1984); QL ICE (Eidersoft, 1985) |
| **All other themes** (Workbench, AmigaOS 4, Crystal, First Desk, Spectrum, Osternostalgie, GEM, the Windows and Linux looks, the console looks and the rest) | One small animation set each from their own theme kit row: progress bar, busy pointer, open and close, the visualisation moving to a steady beat | One sound set each (start, notification, error, Bin) | Each theme's own row in [THEME-KIT.md](THEME-KIT.md) |

The same as a list: Yugonostalgia gets the pushed car, the voting workers' council and the Galaksija palettes; the Cyrillic look gets the piglet that turns golden on the spit and the Kolo; Roots gets the Gramophone at 33 and 45; Brass Works gets cogs, steam and the gauge; Retrofuture gets scanlines, glitch and zine pages; Neo Silver gets the bouncing Platinum Ball; the ICE Look gets the QL palettes, stipples and the Microdrive; every other theme gets one small set from its own theme kit row. Sounds for all of them wait for the audio driver (step 146).

**Serbian angle:** two of the seven named themes are ours (Yugonostalgia and the Cyrillic look), and the Kolo also appears as a choice of screen saver in every theme.

## Steps 600 to 611 (the very end of the roadmap)

| Step | Work | About |
| --- | --- | --- |
| 600 | The animation layer of the theme kit: one timeline per theme in the theme file, frames drawn by Neo, the effect profiles and *Reduced motion* respected, GPU class 0 fallback (fewer frames), the menu *Sound and motion* and its icon | 0.5 pm |
| 601 | Yugonostalgia: the pushed car, the workers' council vote, the Galaksija palette cycle | 0.4 pm |
| 602 | The Cyrillic look: the piglet that turns golden on the spit (with the *Feast* choices), the Kolo | 0.4 pm |
| 603 | Roots: the Gramophone at 33 and 45, speed change, tonearm, dust | 0.3 pm |
| 604 | Brass Works: cogs, steam, gauge needle, ticking Clock | 0.3 pm |
| 605 | Retrofuture: scanlines, safe glitch, zine pages, Pirate Signal | 0.3 pm |
| 606 | Neo Silver: the bouncing Platinum Ball, the Bar shine | 0.3 pm |
| 607 | ICE Look: palette flash, stipples, Microdrive loop | 0.3 pm |
| 608 | One animation set for every other theme, from its theme kit row | 2 pm |
| 609 | **Sound sets for every theme** (part T6), the owner's instrumentals where they fit. **Needs step 146, the audio driver** | 1.5 pm |
| 610 | Animations that follow the music: the Kolo, the Gramophone, the cogs and the visualisations move with the real beat. **Needs steps 146, 331, 384 and 441** | 1 pm |
| 611 | Help pages SR and EN, the theme check, the HTML demo tab and the video (at a milestone, render rule) | 0.3 pm |

About **7.6 person-months**, not yet in the 5 350 pm estimate. Next free step number after this page: 612 (590 to 597 are taken by the Cyrillic look).
