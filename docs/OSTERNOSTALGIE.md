# Osternostalgie: the East European space-age look

*Planned 30 November 2026. Everything on this page is **[lite]**: it runs on ordinary x86_64 and ARM computers, needs no Neo hardware, and the look is **optional**. The default look stays Neo Silver. Priority: **low** (owner's decision, 30 November 2026). Srpski: [OSTERNOSTALGIE.sr.md](OSTERNOSTALGIE.sr.md).*

**Why** (Vojin, 30 November 2026): a theme after the computers of Eastern Europe, above all the Z80 clones of the GDR (East Germany, the state) and the electronics combine **Robotron**, with the look of the space-age posters where a child drew the mascot, **Sputnik**, advanced Z80 computers, **Carl Zeiss** optics and lasers, and the year **1989** as the peak of that era's computers. A comrade robot who answers *"Yes, comrade!"* goes with it.

**Small preview:** [osternostalgie.svg](img/osternostalgie.svg) (English) and [osternostalgie-sr.svg](img/osternostalgie-sr.svg) (Serbian). The demo page and the video come later, at a milestone (render rule).

## 0. The tone: retro look, not a political message

This look is about the **engineering, the optics and the space-age optimism** of that time and place: beige plastic cases, membrane keys, cassette decks, planetarium domes, rockets drawn in crayon. It neither praises nor condemns any state or regime.

| Yes | No |
| --- | --- |
| Rockets, Sputnik, planets, cosmonauts, stars as decoration | State emblems, coats of arms, flags, the hammer and sickle |
| Slogans about space, science, work well done and peace | Party slogans, names of parties, leaders or their portraits |
| Our own drawings in the style of a child's crayon poster | Copies of real posters, stamps, logos or product photos |
| The names Robotron and Carl Zeiss only in the *Inspired by* credits | Those names or logos in the theme, its files or its programs (the Robotron name and Carl Zeiss are used by companies today) |
| Jokes about plans, queues and robots | Jokes about victims, the secret police, walls or borders |

The theme check from the console looks ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), *Respecting console brands*) also runs on this theme: palette, layout and feel only, Neo names, no protected logos, removed on request.

## 1. The name and the slogans

| | English | Srpski |
| --- | --- | --- |
| **Name of the look** | **Osternostalgie** (German *Ostalgie*, "nostalgia for the East") | **Osternostalgie** (nem. *Ostalgie*, „nostalgija za Istokom”) |
| **Main slogan** | **To the stars!** | **Ka zvezdama!** |
| **Splash line** | *Every byte a step to the stars.* | *Svaki bajt korak ka zvezdama.* |

More poster lines for backdrops, the splash screen and promo material (space, science and peace only):

- *Peace, science, space.* · *Mir, nauka, svemir.*
- *Space is for everyone.* · *Svemir je za sve.*
- *Plan fulfilled: 100%.* · *Plan ispunjen: 100%.*
- *Ahead of plan!* · *Plan prebačen!*
- *Today the screen, tomorrow the Moon.* · *Danas ekran, sutra Mesec.*
- *One megabit for the people.* · *Jedan megabit za narod.* (the 1988 chip, see K10)

## 2. What the look gives (K1 to K11)

| # | What |
| --- | --- |
| K1 | **Palette:** poster red, cream paper, cosmic navy, case beige, signal orange and phosphor green for text screens. Two variants: *Paper* (light) and *Night sky* (dark). Contrast checked like every theme. |
| K2 | **Windows as plastic cases:** beige frames with rounded corners, gadgets as small indicator lamps (red close, green zoom, amber depth), buttons as membrane keys with a printed label. |
| K3 | **Crayon backdrops:** our own drawings in the style of a child's poster: a rocket over the factory roofs, Sputnik over a block of flats, a cosmonaut waving, planets in a row. One slogan line per backdrop, from section 1. A later idea: a drawing contest for children (with their parents' written consent, CC BY-SA). |
| K4 | **Neo DOS in KC mode:** white or green text on blue, a menu of commands at start, the `%` prompt as an option, a 40-column mode and the start line *"U880 compatible. Ready."* Only the look: commands stay Neo DOS. |
| K5 | **The five-year plan progress bar:** every progress bar reads *"Plan: 87% fulfilled"*, with a rocket rising beside it. If a job ends faster than its estimate, the bar says *"Ahead of plan!"* (*Plan prebačen!*). The same bar can show the roadmap progress in About. |
| K6 | **Sputnik:** the Clock tile has a small Sputnik on its orbit; the notification sound is *beep beep beep*, three short tones like the Sputnik signal (our own synthesised tone, not the 1957 recording); a Sputnik screensaver over the Earth. |
| K7 | **Optics and lasers:** the *Planetarium* screensaver (a dome of stars projected the way the great optical planetarium projectors did it), the Magnifier skinned as a precision lens with a crosshair and a scale, and a *Laser show* screensaver. Both screensavers are off with *Reduced flashing*. |
| K8 | **Gramophone as a cassette deck:** a tape-deck skin with VU meters and the counter, and one visualisation of its own, *Laser* (lines and figures like a laser show). Uses the theme skins and the one-visualisation-per-theme rule of the Retrofuture plan (K32 in [LOOK-AND-KIT.md](LOOK-AND-KIT.md), when it lands). |
| K9 | **Comrade Robi** (*Drug Robi*): a boxy tin robot, drawn as a child would draw him, Dijana's helper in this look. When you confirm a dialog he says *"Yes, comrade!"* (*"Da, druže!"*); when a job ends early he salutes with a spanner. One switch turns him off, like every egg. |
| K10 | **Peak 1989:** About in this look shows a card *"Peak 1989"* with the era's machines drawn as icons; `MEGABIT` in Neo DOS shows a tribute to the first East German 1-megabit memory chip (1988). |
| K11 | **Dijana the cosmonaut:** Dijana in a round helmet with a plain visor, waving from a rocket window (a costume in her asset set, [MASCOT.md](MASCOT.md)). |

Fonts: free fonts only (OFL), a condensed poster sans for titles and a blocky 8 x 8 font for KC mode (our own, made with `scripts/make-font.py`; licences to be checked).

Sounds: all our own (*beep beep beep*, a relay click, a cassette motor); off by default except the notification tone.

## 3. Easter eggs (in the base system, one switch turns them all off)

| Type | What happens |
| --- | --- |
| `ROBI` in Neo DOS | Comrade Robi walks across the desk and says *"Yes, comrade! Plan fulfilled."* |
| `PLAN` in Neo DOS | Shows the five-year plan: the real roadmap progress of NBPOS as a poster bar (*"Plan: 0.87% fulfilled. Ahead of plan? Not yet."*) |
| `MEGABIT` in Neo DOS | The 1-megabit chip tribute from K10. |
| `SPUTNIK` in Neo DOS | Sputnik flies once over the desk with its *beep beep beep*. |
| Waiting in a long queue | When a copy waits for another copy, the pointer shows a tiny queue of robots. Only in this look. |

Children's accounts get only Robi and Sputnik. Rules for every joke in [EASTER-EGGS.md](EASTER-EGGS.md) apply.

## 4. Not in this look: Yugonostalgia

Yugoslavia was **not** in the Warsaw Pact or the Eastern Bloc: it was a founder of the Non-Aligned Movement, took Western loans and had its own mixed economy with workers' self-management. So the Galaksija (1983), the Yugo, Tito and the self-management slogans do **not** go into Osternostalgie. They get a theme of their own, **[Yugonostalgia](YUGONOSTALGIA.md)** (*Jugonostalgija*), planned as low priority, from Wednesday 2 December 2026 (owner's decision, 30 November 2026), with its own tone rules.

## 5. Inspired by

- **VEB Kombinat Robotron** (Dresden, GDR, 1969 to 1990), the electronics combine that made the KC, Z and A computers.
- **U880**, the Z80 clone (VEB Mikroelektronik Erfurt, GDR, about 1980).
- **KC 85/2, KC 85/3 and KC 85/4** with the CAOS system (VEB Mikroelektronik Mühlhausen, GDR, 1984 to 1988); **KC 87 / Z 9001** and **Z 1013** (Robotron, 1984 and 1985).
- The **U61000** 1-megabit memory chip (GDR, 1988).
- **Sputnik 1** (USSR, 1957) and its radio beep.
- **Carl Zeiss Jena** planetarium projectors (Jena, from 1923) and the optics and lasers of the GDR.
- Space-age posters and children's space drawings of Eastern Europe (1957 to the 1980s).

Dates and makers are from general sources and are marked *to be checked* before the help pages are written.

## 6. Coding steps and estimate

| Step | Work |
| --- | --- |
| 412 | Osternostalgie look: palette with *Paper* and *Night sky*, plastic-case windows, lamp gadgets, membrane-key buttons, the poster font, crayon backdrops with slogan lines (K1 to K3) |
| 413 | Neo DOS KC mode: colours, start menu, `%` prompt option, 40 columns, the 8 x 8 font (K4) |
| 414 | The five-year plan progress bar in Neo Kit, *Ahead of plan!*, Sputnik on the Clock tile, the beep beep beep tone, the Sputnik screensaver (K5, K6) |
| 415 | Planetarium and Laser show screensavers, the Magnifier lens skin (K7) |
| 416 | Gramophone cassette-deck skin and the *Laser* visualisation (K8; needs the theme skins of step 441) |
| 417 | Comrade Robi, Dijana the cosmonaut, *Peak 1989* card, the eggs `ROBI`, `PLAN`, `MEGABIT`, `SPUTNIK` (K9 to K11, section 3) **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 418 | The look in the theme picker, the tone and brand check, help pages SR and EN, the demo tab and the video at the next milestone |

About **3 person-months** (look 0.75, KC mode 0.5, plan bar and Sputnik 0.5, screensavers and lens 0.5, cassette skin 0.25, Robi and eggs 0.25, picker, help and demo 0.25). They need steps 222 to 224 (Neo Kit gadget classes and the theme file). No new programs. Not yet in the 5 350 person-month estimate.

## 7. Demo and video (planned, made at a milestone)

- **Demo:** one more tab in the themes demo ([neo-themes.html](html/en/demo/neo-themes.html)): the Osternostalgie desk with a crayon backdrop, the plan bar running, Neo DOS in KC mode, Robi saying *"Yes, comrade!"* and the Sputnik beep beep beep. English page with English pictures, Serbian page with Serbian pictures.
- **Video** (about 45 s, EN and SR apart): the desk wakes with a relay click, the rocket backdrop, a copy job with *Ahead of plan!*, `MEGABIT`, the Planetarium screensaver, Robi and Dijana the cosmonaut waving, the end card *"To the stars!"*. Made with step 418, at a milestone, not before.
