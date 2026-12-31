# Accessibility: Neo adapts to you

[Srpski](ACCESSIBILITY.sr.md)

The owner (31 December 2026): *"Write it in, stress it in the docs and the promo, above all where we are better than the competition."* This page is the one place for Neo's accessibility: what works today, what comes first, and an honest comparison with Windows 11, macOS and the GNOME desktop of Ubuntu and Fedora. Steps 150 to 159, 370, 371 and **1500 to 1510** in [ROADMAP-1.0.md](ROADMAP-1.0.md).

**The promise in one line:** *Large letters, strong contrast, one switch.* (SR *Krupno slovo, jak kontrast, jedan prekidač.*)

## 1. What works today (coded, in the ISO)

| What | How | Step |
| --- | --- | --- |
| **Strong contrast in every Neo program**: white on black, or black on white; at least 7 to 1, checked by the build | `ACCESS CONTRAST DARK`, `LIGHT`, Prefs › User and profiles | 150, 1500, 1501 |
| **One slider for size and contrast** | `EASIER 1..5`, Win+A › *Large and clear* | 1224, 1500 |
| **Black pointer with a clear white edge** in every look | `ACCESS POINTER BLACK` | 1502 |
| **Magnifier**, a lens or the whole screen, 1.5x to 8x | Win+plus, Win+minus, Win+Esc, `ZOOM 2 FULL` | 1503 |
| Focus ring and the keyboard-only list | `ACCESS FOCUS`, `ACCESS KEYS` | 151 |
| Sticky keys | `ACCESS STICKY ON` | 152 |
| Pointer 1x, 2x, 3x and reduced motion | `ACCESS POINTER 3`, `ACCESS MOTION` | 153 |
| One panel, kept in a readable text file | Neo › Accessibility, `ENVARC:access` | 154 |
| The whole desk 100 to 300 % | `ACCESS SCALE 200` | 155 |
| Reader line (names what is under the pointer) | `ACCESS READER ON` | 156 |
| Larger text in Neo DOS | `ACCESS TEXT 3` | 157 |
| **Everything large in one switch, and back** (OFF restores your own settings) | `ACCESS LARGE ON` | 158 |
| Sounds shown in words (captions) | `ACCESS CAPTIONS ON` | 159 |
| Pointer per look and a pointer editor | `POINTER THEME`, `POINTER EDIT` | 370, 371 |

## 2. What came first (coded 31 December 2026, round 98)

Still to do from it: the start menu and boot screens in white on black, Linux box programs (with the box), the magnifier following the text cursor. Not tried on a real PC yet.

| Step | What | About |
| --- | --- | --- |
| 1500 | Large text and strong contrast in **every** program, Linux box programs too; a CI check fails any Neo program at 200 % or under 7:1 contrast | 1.5 pm |
| 1501 | *High contrast dark*: **white text on black**, yellow focus; the new default of `ACCESS CONTRAST ON` | 0.5 pm |
| 1502 | **Black pointer with a clear white edge** in every look | 0.25 pm |
| 1503 | Magnifier, Win+plus, follows pointer, text cursor and focus | 1 pm |

Coded after that (round 102, first parts, tried in QEMU only): slow, bounce and mouse keys (1505), mouse settings (1506), colours for colour-blind eyes and a readable font (1507), an on-screen keyboard (1508). Then in 1.0: screen reader Orca over AT-SPI2 (1504), a test with real users (1510); in 1.1 Braille displays (1509) and accessibility memory on every Neo you move to (904).

## 3. Where Neo is better than the competition

Only lines we can stand behind. Lines marked *(after step N)* may be used in promo only once that step is coded and tested.

| # | Neo | Windows 11, macOS, GNOME | Promo use |
| --- | --- | --- | --- |
| A1 | **One switch makes everything large, and one switch brings your own settings back** (`ACCESS LARGE`, 158) | Windows and macOS spread it over several pages (text size, contrast, pointer, zoom); GNOME has a *Large text* switch with one fixed factor (1.25) | yes, today |
| A2 | **The same contrast and size in the text shell, the start menu and the boot screens**, not only on the desk (Neo DOS today; start menu and boot screens with the rest of 1501) | the Windows Boot Manager and the macOS startup picker do not follow the contrast theme *(to be checked per version)* | Neo DOS today; the rest *(after the rest of 1501)* |
| A3 | **Words in every own program are at least 7:1** in strong contrast: the rule is in the library they draw with, a test tries all its colours, and pictures of four programs are checked in CI (1500) | no public rule of this kind for the programs in the box *(to be checked)* | yes, after a test on a real PC |
| A4 | **Linux programs follow the same slider** (GTK and Qt, 1500) | on GNOME, Qt programs and older GTK 2 programs often ignore the contrast theme | *(after 1500)* |
| A5 | **Three ways for every option**: graphics, Neo DOS `ACCESS`, Neo BASIC; your settings are a short text file you can copy to another PC | Windows and macOS: graphics only for most options, settings in the registry or property lists | yes, today |
| A6 | **Runs on older PCs** (from Athlon 64 X2 and Core 2, [REQUIREMENTS.md](REQUIREMENTS.md)): older people often have older computers | Windows 11 needs a newer processor and TPM 2.0 | yes, today |
| A7 | **Nothing goes to the cloud and no account is needed**: speech (Piper, espeak-ng), captions and the reader all run on the PC | Windows asks for a Microsoft account at setup (Home); live captions are on the device on Windows and macOS too, so we do not claim that one as ours alone | yes, today (no account, local speech) |
| A8 | **Serbian first**: a Serbian voice, Serbian in Latin and Cyrillic in every menu, Serbian Braille tables (1509) | macOS has no Serbian system language; a Serbian voice for Narrator and VoiceOver *(to be checked)* | Serbian menus today; voice *(after 1504)*, Braille *(after 1509)* |
| A9 | **Dijana says why**: an unavailable option tells you what is missing (1452), also to the screen reader | a greyed-out option usually says nothing | *(after 1452)* |

## 4. Where the others are ahead (said openly)

| What | Who has it today | Neo |
| --- | --- | --- |
| A mature, full screen reader | Narrator (Windows), VoiceOver (macOS, since 2005), Orca (GNOME) | reader line only; Orca after 1504 |
| Braille displays | all three | 1.1 (1509) |
| Voice control of the whole PC | Voice access (Windows 11), Voice Control (macOS) | not planned for 1.0 |
| Pointer colours and sizes up to 15 | Windows 11 (white, black, inverted, any colour); macOS (outline and fill colour) | 1x to 3x, white or black with a clear edge |
| Years of tests with real users and public conformance reports | Microsoft, Apple | not tested yet (1510) |

So the honest claim is not "the most accessible OS", but: **simpler to set, the same everywhere, and it works on the PC you already have.**

## 5. For promotion

Lines (SR and EN always together; only what works today, the rest after its step):

| # | English | Serbian |
| --- | --- | --- |
| P1 | **Large letters, strong contrast, one switch.** | **Krupno slovo, jak kontrast, jedan prekidač.** |
| P2 | **Neo adapts to you.** | **Neo se prilagođava tebi.** |
| P3 | One switch to make it all large. One switch to bring it back. | Jedan prekidač da sve bude krupno. Jedan da se vrati kako je bilo. |
| P4 | No account, no cloud: your PC reads to you. | Bez naloga, bez oblaka: tvoj računar ti čita. |

**Video, 45 s** (render at the next milestone, by the render rule): 1) a desk at 100 %, small grey text; 2) `ACCESS LARGE ON`, everything grows, *High contrast dark* white on black, the black pointer with a white edge; 3) Neo DOS and the start menu, the same size and colours; 4) Win+plus, the magnifier over a Quill letter; 5) `ACCESS LARGE OFF`, back as it was; end card with P1, P2 and the channel links. Scenes 2 to 4 are filmed only after 1500 to 1503 are coded.

**Brochure and README**: a box *Accessibility* with P1, the table of section 1 and A1, A5, A6, A7. **Help**: Prefs › Access gets a page *Easier to use* that starts with the one switch.

## 6. Steps

| Steps | What | Version | About |
| --- | --- | --- | --- |
| 150 to 159 | ACCESS: contrast, focus, sticky keys, pointer, motion, scale, reader line, text, large, captions | 1.0 (first slices coded) | 8 pm |
| 370, 371 | pointer per look, pointer editor | 1.0 (coded) | 2 pm |
| 1500 to 1503 | text and contrast everywhere, white on black, black pointer, magnifier | 1.0, **priority** | 3.25 pm |
| 1504 to 1508, 1510 | screen reader, keys, mouse, colours, on-screen keyboard, test with people | 1.0 | 7 pm |
| 1509, 904 | Braille, accessibility memory | 1.1 | 3 pm |
| 1224, 1388, 360, 1452, 1474 | readability slider, dwell click, switch access and head pointer, why unavailable, sound for access | 1.0 | see ROADMAP-1.0 |

Inspired by: Universal Access (Apple, Mac OS X 10.2, 2002), Accessibility Options (Microsoft, Windows 95, 1995), Easy Access (Apple, System 6, 1988), Orca and AT-SPI2 (GNOME, 2006 and 2010s), WCAG 2.2 (W3C, 2023), BRLTTY (Dave Mielke, 1995), Assistive Access (Apple, iOS 17, 2023).
