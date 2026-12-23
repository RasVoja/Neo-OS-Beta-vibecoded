# "Ја волим Србију" (I love Serbia): a Cyrillic look

*Proposal of 3 December 2026, **accepted by the owner the same day** (with the eight dictionary words). Priority LOW. [lite]: needs no Neo hardware. Steps 590 to 597 are item 39 of the roadmap in [PROGRESS.md](PROGRESS.md); the look stays a proposal until step 374 (the Serbian Cyrillic font) is coded. Serbian page: [SRBIJA-THEME.sr.md](SRBIJA-THEME.sr.md).*

A warm, joking folk look in which **everything is in Serbian Cyrillic**: window titles, menus, messages, Neo DOS answers, help and the dictionary definitions. The mood is a Sunday lunch in Šumadija: a peasant in a *gunj* (the woollen *geža* jacket) and a *šajkača* cap, a piglet turning on the spit, and the word **„Бре”** where other systems would say *OK*.

The humour is self-ironic and friendly, about everyday life, computers and ourselves, never against anyone.

## What it needs first

| Needed | Step | State (3 Dec. 2026) |
| --- | --- | --- |
| Serbian Cyrillic keyboard layout and font check | 374 | **done** (3 Dec. 2026): layout in Alt+Shift and on the Bar, Neo DOS shows UTF-8 text; the bitmap font has all 30 letters (upright only); the OFL font with `locl SRB` comes with the theme kit |
| Quick language switch by the clock, Cyrillic as a choice | 372 | queued |
| Bilingual Neo DOS | 373 | queued |
| Theme kit T1 to T12 (every look's parts) | 1051 to 1053 | queued |

The same as text: this look waits for step 374 (the Cyrillic layout and a font with real Serbian letter forms), for steps 372 and 373 (Cyrillic as a language choice and Neo DOS in two languages) and for the theme kit of steps 1051 to 1053. Before those, only the drawings and the dictionary text can be prepared.

**The font has to be Serbian, not only Cyrillic.** Serbian and Macedonian write italic *б, г, д, п, т* differently from Russian, and upright *б* differs too. The chosen OFL font must carry the OpenType `locl` forms for `SRB` and the UI must ask for them, or every italic title in this look will look Russian. Step 374 checks this; this look is the first that depends on it.

## Rules first

- **Optional, never the default.** Neo Silver stays the default look. *Ја волим Србију* is picked in the look chooser like any other, and one click (or Win+L) goes back.
- **All in Cyrillic, in this look only.** Picking the look switches the interface to `sr-Cyrl` and says so in one line, with a button *Back to my language* (in the language the user had before). Leaving the look puts the old language back. Files and documents are never changed.
- **Our own drawings and our own words.** The idea comes from Serbian folk humour sites; we copy **no** text, picture, joke or dictionary entry from Srbovanje, Vukajlija or anywhere else. Every definition in the dictionary is written for Neo.
- **Tone.** No flags, coats of arms, religious or political symbols, no real people, no jokes about other nations, regions or faiths. The joke is always on us and on computers.
- **The piglet is a choice.** With the Mangalica piglet as your resident (step 621), the feast defaults to lamb or gibanica. Settings › Looks › *Feast* offers the piglet on the spit (default), a lamb, or *gibanica and proja* for those who do not eat meat or pork. The progress bar and the backdrop follow the choice.

## The parts (theme kit T1 to T12)

| Kit | In this look |
| --- | --- |
| T1 Windows and menus | Cream linen windows, a red and white woven border (*ćilim* pattern, our own), title bars in walnut brown; all menu words in Cyrillic |
| T2 Program skins | Clock as a *sat na zidu* with a pendulum, Calculator as an abacus-like wooden box, Gramophone as a village radio set |
| T3 Visualisation | A *kolo* of small figures dancing around the waveform |
| T4 Progress and busy | **The spit**: the piglet turns along the bar and gets more golden as the percentage grows; the busy pointer is a small turning spit |
| T5 Pointers | A wooden spoon arrow; the text cursor is a thin cane |
| T6 Sounds | A short *frula* (shepherd's flute) phrase at start, a wooden knock for notifications, a brass *truba* stab for errors (our own recordings) |
| T7 Effects | Windows open like a garden gate; off with *Reduced motion* |
| T8 Backdrops | Three: **Шумадија** (green hills, plum trees, a wooden house), **Ручак у дворишту** (the yard with the spit and a long table, silhouettes), **Вашар** (a village fair at dusk with lights) |
| T9 Screen saver | **Коло**: figures dance in a ring; the ring grows while the computer rests |
| T10 Dijana's costume | Embroidered vest (*jelek*), a red head scarf and *opanci*; she lifts a glass of water for "Живели" when a long job ends |
| T11 Boot line | Picked by the clock: *„Полако, бре.”*, *„Само да проври кафа.”*, *„Стиже, стиже.”* |
| T12 Neo DOS | Prompt `Бре>`, cream text on walnut; Cyrillic commands as aliases (`ДИР`, `ПОМОЋ`), the Latin and English commands still work |

**The guest: Чика Бре.** A drawn peasant in a gunj and šajkača, our own character (no real person, no copied drawing). He stands at the end of the Bar, raises his šajkača when you log in, and turns the spit while you wait. He is a guest beside Dijana, not instead of her logo role ([RESIDENTS.md](RESIDENTS.md)); he can be hidden from the Neo menu.

**Neo menu and pull-down (owner's rule, 3 December 2026).** The look gets its icon in the look chooser and on the Bar's theme button, an item **Ја волим Србију** in the Neo menu › Looks, and a **Речник** item in the Neo menu's pull-down (it opens the dictionary window). Backdrops are switched from Neo menu › **Позадина**, and the choice is kept in `ENVARC:`.

## The easter egg: the joke dictionary (Речник)

A Neo DOS command `РЕЧНИК` (also `RECNIK` and `DICTIONARY`) and a small window from the pull-down menu. It holds **joke neologisms about computers and everyday life**, each with a definition and an example sentence, all written for Neo. Dijana offers a *word of the day* in her bubble (off by default, on in this look).

- `РЕЧНИК` shows a random word; `РЕЧНИК <реч>` looks one up; `РЕЧНИК ДОДАЈ` lets you write your own entry, kept in `ENVARC:recnik` (yours only, never sent anywhere).
- New entries for the base system come through the public repository with a review, under the same tone rules. Nothing is copied from other dictionaries.
- `БРЕ` alone answers with one of a few short lines (*„Ајде, бре!”*, *„Е, бре…”*).

First words (accepted by the owner, 3 December 2026):

| Word | Definition |
| --- | --- |
| **полакоризација** | An optimisation after which nothing is faster, but everyone feels calmer. |
| **шајкачење** | When the computer works slowly, but with dignity. |
| **кафеинсталација** | An installation that lasts exactly one Turkish coffee. |
| **слава-режим** | A sleep mode in which the computer does nothing but welcome guests. |
| **ражњотека** | The folder that holds the photos of every family celebration since 2003. |
| **подбрекивање** | Adding *бре* to the end of a sentence so that the error message sounds convincing. |
| **комшибут** | A start-up so loud that the neighbour knows you are awake. |
| **прасебајт** | Memory taken up by pictures of roast. |

The same as a list: the dictionary has the command `РЕЧНИК` (with `RECNIK` and `DICTIONARY`), a window from the pull-down menu, a word of the day from Dijana, your own entries in `ENVARC:recnik`, and reviewed additions through the repository. The eight drafts above (polakorizacija, šajkačenje, kafeinstalacija, slava-režim, ražnjoteka, podbrekivanje, komšibut, prasebajt) are ours and accepted by the owner.

## Steps 590 to 597 (roadmap item 39)

| Step | What |
| --- | --- |
| 590 | The `sr-Cyrl` catalogue for the whole UI: generated from the Serbian Latin texts by transliteration, with an exception list for foreign words and names; the look switches the language and back |
| 591 | Palette, window frames with the woven border, icons (šajkača, opanak, ćup, spit, wooden spoon), pointers |
| 592 | The three backdrops (Šumadija, Lunch in the yard, Village fair) and the *Feast* choice |
| 593 | Dijana's costume and Čika Bre as a guest on the Bar |
| 594 | The spit progress bar and busy pointer, the boot lines, Neo DOS prompt and Cyrillic aliases |
| 595 | Sounds (frula, knock, truba), the *Kolo* screen saver, the program skins |
| 596 | The dictionary: `РЕЧНИК`, `БРЕ`, the window, word of the day, `ENVARC:recnik` |
| 597 | Look chooser entry, Neo menu and pull-down items, help pages SR and EN, tone check, demo HTML and video plan |

**First part coded (4 December 2026).** `SETENV SAVE look srbija`, LOOKMENU 7 or Win+L after Clear Grey: cream linen windows, walnut title bars, the red and white woven border, the green desk; the desk and Neo DOS in Cyrillic while the look is on (the chosen language comes back when it goes); prompt `BOOT: Бре>`; Cyrillic command names `ДИР`, `ПОМОЋ`, `ТИП`, `ИЗГЛЕД`, `КРАЈ`, `ВЕР`, `ДАТУМ`, `РЕЧНИК`, `БРЕ`, `РЕСТАРТ`; `RECNIK` (`РЕЧНИК`, `DICTIONARY`) with the eight words, found also when typed without č, ć, š, ž; `BRE`. **592 and 593 coded (4 December 2026).** Backdrops *Šumadija*, *Lunch in the yard* and *Village fair* (Neo menu Backdrop, or `SETENV pozadina sumadija / dvoriste / vasar`); *Feast* `SETENV gozba prase / jagnje / gibanica` on the spit in front of the table; Dijana's red headscarf; Čika Bre on the Bar, raising his šajkača when the look comes (`SETENV cikabre ne` lets him rest). **594 coded (4 December 2026):** the Meter's bars as the spit, the look's boot screen (walnut to green, woven rules) with its T11 line and Dijana's words in Cyrillic; the busy pointer comes with the pointers. **596 coded (4 December 2026):** `RECNIK DODAJ reč = značenje` (your words in `DH0:s/recnik`), `RECNIK LISTA`, `RECNIK DANA` and the word of the day when Neo DOS starts in the look. **597 first part (4 December 2026):** Help › Rečnik in the menu bar (Neo DOS in front, `RECNIK DANA`). **595 coded (4 December 2026):** `SOUND FRULA`, `KUCANJE`, `TRUBA` (our own notes), the frula when Neo DOS starts in the look (`SETENV SAVE zvuk off`), and the *Коло* screen saver (`SETENV kolo 5`, `30s`, `off`). Still to come: the spit and the boot lines (594), sounds and Kolo (595), `RECNIK DODAJ` and the word of the day (596), the Neo menu's Речник item (597).

About **4 person-months** in all. HTML demo and video are made at the next milestone, not now (render rule); English videos show English pictures, with the Cyrillic screens subtitled.

## Inspired by

| Idea | Inspired by |
| --- | --- |
| A theme of joking national folk humour | Srbovanje (Serbian humour site and pages, 2010s); idea only |
| A dictionary of joke neologisms with examples | Vukajlija (Serbian slang dictionary site, 2007); Urban Dictionary (web, 1999); idea only, no entries copied |
| A dictionary as a cultural object | Vuk Karadžić's *Srpski rječnik* (Vienna, 1818) |
| One alphabet for the whole interface | Vuk's reform of Serbian Cyrillic (1818) |
| A guest character next to the mascot | Clippy and the Office Assistants (Microsoft Office 97, 1997), as the opposite: Čika Bre never interrupts |
| A folk look for a desktop | Desktop themes of Microsoft Plus! (Windows 95, 1995) |

## Serbian angle

This look *is* the Serbian angle. It also puts a Cyrillic UI one click away, and it tests the Serbian letter forms that every other look will use when the user picks Cyrillic.
