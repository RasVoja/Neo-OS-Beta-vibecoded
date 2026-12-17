# Yugonostalgia: the look of Yugoslav computers and everyday life

*Planned 3 December 2026. Everything on this page is **[lite]**: it runs on ordinary x86_64 and ARM computers, needs no Neo hardware, and the look is **optional**. The default look stays Neo Silver. Priority: **low** (owner's decision, 30 November 2026). Srpski: [YUGONOSTALGIA.sr.md](YUGONOSTALGIA.sr.md).*

**Why** (Vojin, 30 November 2026): the Galaksija, the Yugo, Tito and the self-management slogans did not belong in [Osternostalgie](OSTERNOSTALGIE.md), because Yugoslavia was **not** in the Warsaw Pact or the Eastern Bloc: it was non-aligned, took Western loans and had its own mixed economy with workers' self-management. So it gets a look of its own, with the home computers of the 1980s, the cars, the television and the jokes everyone from the Vardar to Triglav still remembers.

**Small preview:** [yugonostalgia.svg](img/yugonostalgia.svg) (English) and [jugonostalgija.svg](img/jugonostalgija.svg) (Serbian). The demo page and the video come later, at a milestone (render rule).

## 0. The tone: warm memory, not a political message

| Yes | No |
| --- | --- |
| Home computers, cars, radios, TV sets, records, summer on the Adriatic | Flags, coats of arms, the red star, uniforms |
| Self-management and plan jokes, told kindly | Praise or condemnation of the state, the party or any leader |
| Tito only as a historical reference (the Relay of Youth, the Blue Train), never a portrait or a likeness | Portraits, speeches, oaths |
| Equal warmth for every former republic and every language | The wars of the 1990s, ethnic jokes, borders, who was right |
| Brand and maker names only in the *Inspired by* credits | Logos, product photos or brand names in the theme, its files or programs |

The theme check of the console looks ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), *Respecting console brands*) runs on this theme too: palette, layout and feel only, Neo names, removed on request.

## 1. The name and the slogans

| | English | Srpski |
| --- | --- | --- |
| **Name of the look** | **Yugonostalgia** | **Jugonostalgija** |
| **Main slogan** | **Self-managed, and it works!** | **Samoupravno, a radi!** |
| **Splash line** | *Brotherhood and unity of bytes.* | *Bratstvo i jedinstvo bajtova.* |

More lines for backdrops, dialogs and promo material:

- *Workers' council: approved.* · *Radnički savet: usvojeno.* (the OK button's tooltip)
- *When the plan is done, we go to the seaside.* · *Kad se plan ispuni, ide se na more.*
- *Typed in from the magazine, works the first time.* · *Prekucano iz časopisa, radi iz prve.*
- *Non-aligned, and proud of it.* · *Nesvrstan, i ponosan na to.* (the window that snaps to the middle, J9)
- *End of programme. Good night.* · *Kraj programa. Laku noć.* (shutdown)

## 2. What the look gives (J1 to J11)

| # | What |
| --- | --- |
| J1 | **Palette:** small-car orange, mustard, olive, cream, walnut veneer and TV-test-card blue. Two variants: *Summer* (light, sea and sand) and *Living room* (dark, veneer and lamp light). Contrast checked like every theme. |
| J2 | **Windows like 1980s appliances:** veneer frames with cream panels, gadgets as piano-key switches (the radio and TV sets of the time), a dial for the depth gadget. |
| J3 | **Neo DOS in Galaksija mode:** white on black, capitals, the `READY` prompt and a short start text, with the Galaksija CRT look of [EYE-CANDY.md](EYE-CANDY.md) (E33). Only the look: commands stay Neo DOS. Other modes after the home computers of the time (Orao green, Pecom, TIM-011 school screen) as palettes of the same mode. |
| J4 | **Push to start:** the busy pointer is a small hatchback that a tiny figure pushes; after five seconds it starts with a cough of smoke. Off with *Reduced motion*. |
| J5 | **The self-management progress bar:** the bar fills in steps as a workers' council votes (*"Approved: 12, against: 0, abstaining: 1"*); at 100% the OK button reads *"Workers' council: approved"*. |
| J6 | **The relay baton:** when files are copied, a baton passes from window to window; on 25 May a small *Day of Youth* card appears once (one switch turns it off). |
| J7 | **TV test card:** a test-card screensaver of our own design, and at shutdown *"End of programme. Good night."* with the card and a short tone. |
| J8 | **Gramophone with a 1980s record label:** a skin with a label in the style of the big Yugoslav record houses (our own design), the sleeve on the left; one visualisation of its own, *VU needles*. Uses the theme skins of the Retrofuture plan (K32 in [LOOK-AND-KIT.md](LOOK-AND-KIT.md)). |
| J9 | **The non-aligned window:** with this look, Win+C (or Alt with a double click on the title bar) sends a window to the middle of the screen, never to the left or right half, with *"Non-aligned, and proud of it."* A real, useful centre snap with a joke on top. |
| J10 | **Dijana on the Adriatic:** Dijana in a sun hat with a beach ball and an inflatable ring (a costume in her asset set, [MASCOT.md](MASCOT.md)). |
| J11 | **All our languages:** this look puts the language and keyboard choice for every language of the former Yugoslavia up front: Serbian (Latin and Cyrillic), Croatian, Bosnian, Montenegrin, Slovenian, Macedonian (Cyrillic), with Albanian and Hungarian. Keyboard layouts for each. The real work is shared with steps 372 to 374 (languages and Cyrillic) and works in every look. |

Fonts: free fonts only (OFL), a rounded 1980s display face for titles and an 8 x 8 Galaksija-style font of our own for J3 (made with `scripts/make-font.py`, Latin and Cyrillic). Sounds: all our own (the piano-key click, the car cough, the end-of-programme tone); off by default.

## 3. Easter eggs (in the base system, one switch turns them all off)

| Type | What happens |
| --- | --- |
| `GALAKSIJA` in Neo DOS | The screen turns into a Galaksija for ten seconds: `READY`, the CRT look and a line typed in as from a magazine listing. |
| `GURAJ` (push) in Neo DOS | The small car crosses the desk, stalls, is pushed and starts. |
| `STAFETA` in Neo DOS | The relay baton runs once around the open windows. |
| `PLAVIVOZ` in Neo DOS | A blue train crosses the bottom of the desk, the way it crossed the country. |
| `SAMOUPRAVA` in Neo DOS | A workers' council of tiny figures votes on your next command and always approves it. |
| Shutdown after midnight | *"End of programme. Good night."* with the test card. |

Children's accounts get the car, the train and the baton. Rules for every joke in [EASTER-EGGS.md](EASTER-EGGS.md) apply.

## 4. Inspired by

- **Galaksija** (Voja Antonić, Yugoslavia, 1983), the do-it-yourself Z80 computer published in the magazine special *Računari u vašoj kući* (Belgrade, 1983/1984).
- **Lola 8** and **TIM-011** (Mihajlo Pupin Institute, Belgrade, 1980s; TIM-011 for schools, 1987), **Pecom 32/64** (Ei Niš, 1985), **Orao** (PEL Varaždin, 1984), **Iskra Delta Partner** (Ljubljana, 1983).
- The small cars of Zastava Kragujevac (Fića from 1955, Yugo from 1980).
- The **Relay of Youth** and the Day of Youth on 25 May (1945 to 1987); the **Blue Train** (from 1959).
- The **Non-Aligned Movement** (first summit, Belgrade, 1961); workers' **self-management** (from 1950).
- JRT television test cards and *end of programme* (1960s to 1980s); the record labels of Jugoton (Zagreb) and PGP-RTB (Belgrade).
- Radios and TV sets of Iskra and Ei Niš (1970s and 1980s).

Dates and makers are from general sources and are marked *to be checked* before the help pages are written.

## 5. Coding steps and estimate

| Step | Work |
| --- | --- |
| 580 | Yugonostalgia look: palette with *Summer* and *Living room*, veneer windows, piano-key gadgets, the display font, backdrops with slogan lines (J1, J2) |
| 581 | Neo DOS Galaksija mode with the Orao, Pecom and TIM-011 palettes, the 8 x 8 font in Latin and Cyrillic, with the E33 CRT look (J3) |
| 582 | Push-to-start busy pointer, the self-management progress bar, the relay baton when copying (J4 to J6) |
| 583 | TV test card screensaver and the end-of-programme shutdown, the record-label Gramophone skin and *VU needles* (J7, J8; needs the theme skins of step 384) |
| 584 | The non-aligned centre snap in the window manager (J9), Dijana on the Adriatic (J10) |
| 585 | The eggs `GALAKSIJA`, `GURAJ`, `STAFETA`, `PLAVIVOZ`, `SAMOUPRAVA`, the midnight shutdown line **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 586 | The look in the theme picker, the language and keyboard choice up front (J11, with steps 372 to 374), the tone and brand check, help pages SR and EN, the demo tab and the video at the next milestone |

About **3 person-months** (look 0.75, Galaksija mode 0.5, pointer, plan bar and baton 0.5, test card and record skin 0.5, centre snap and Dijana 0.25, eggs 0.25, picker, languages, help and demo 0.25). They need steps 222 to 224 (Neo Kit gadget classes and the theme file); J11 rests on steps 372 to 374. No new programs. Not yet in the 5 350 person-month estimate.

## 6. Demo and video (planned, made at a milestone)

- **Demo:** one more tab in the themes demo ([neo-themes.html](html/en/demo/neo-themes.html)): the veneer desk, Neo DOS in Galaksija mode, the car being pushed, the workers' council bar and the non-aligned window. English page with English pictures, Serbian page with Serbian pictures.
- **Video** (about 45 s, EN and SR apart): a summer backdrop, `GALAKSIJA` typed in, a copy with the relay baton, *"Workers' council: approved"*, the blue train, Dijana on the beach, the test card and *"End of programme. Good night."* Made with step 586, at a milestone, not before.
