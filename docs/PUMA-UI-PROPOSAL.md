# Simple, quick apps in the Puma Phone way: what Neo can take

**English** · [Srpski](PUMA-UI-PROPOSAL.sr.md) · Proposal of 23 December 2026, **adopted the same day** (*"Build it into 1.0"*): steps **991 to 1000** in [ROADMAP-1.0.md](ROADMAP-1.0.md). Docs only, nothing coded yet

The owner asked (23 December 2026): *"I like the Puma Phone UI, its apps and the settings reachable from below. Can Neo aim for apps this simple and efficient, in the basic look and especially in 2.5D and 3D Neo?"*

**Short answer: yes.** Most of the Puma Phone ideas already match Neo Zen, the Prefs hubs (789), the menu rule (790) and the rule *grow a program before adding one*. Four things are missing and are proposed below: a quick panel pulled from the top, a fixed settings corner in every program, three home pages with a Favourites page in the middle, and a "one job per screen" layout. In 2.5D and 3D the simple look is not a cost but a saving: fewer, bigger, flat objects are the cheapest thing to draw on every GPU class.

## In short

| Question | Answer |
|---|---|
| Can Neo be this simple? | Yes; about half of it is planned already (789, 790, 579, Neo Zen, Kids profile) |
| What is new? | 10 proposed items P1-P10, about **10 pm** in total (1.0: 1.5 pm, 1.1: 6.25 pm, 1.2: 2 pm) |
| 2.5D and 3D? | The three home pages become three walls of the Room (798) and a three-panel carousel in Space (800); runs on class 0 for the Room |
| What do we not take? | The brand, the cougar video, the slow resistive-screen lag, buttons with no labels, a gallery with no thumbnails |

---

## 1. What we could and could not verify

| Source | What it is | What we got | Verified? |
|---|---|---|---|
| [YouTube sa1m9dDWF2M](https://www.youtube.com/watch?v=sa1m9dDWF2M) | IntoMobile, *"Sagem PUMA Phone and the witty UI"*, MWC 2010 hands-on, 4:44 | Title, description and the full automatic English transcript; one still frame at 0:14 (Favourites page with a few large icons) | **Yes** (transcript is machine-made, names misheard: "Seam" = Sagem) |
| [YouTube -WelKulkaEA](https://www.youtube.com/watch?v=-WelKulkaEA) | *"Sagem Puma Phone Commercial"*, 1:44, channel "The Phone Commercials Classic" | No description; transcript is music only. Three still frames looked at: 0:20 compass app, 0:40 red screen *"Look on the bright side"* with a sun-and-cloud icon, 1:02 red screen *"Wait till you see this…"*; status line "P-CELL · time · FULL" | **Partly**: only 3 frames, not the whole ad frame by frame |
| [Engadget review, 17 Oct 2010](https://www.engadget.com/2010/10/17/puma-phone-review/) | Full review | Three pages Sports / Favourites / Lifestyle, swipe left-right; drag down from the top for a status tab (flight mode, Bluetooth, alarm, music, silent); **settings by dragging up from the bottom-right corner**; battery words Full / Happy / Hungry / Feeding; idle cougar video "Dylan"; app list; criticisms | **Yes** (read) |
| [TechRadar hands-on, 2010](https://techradar.com/news/phone-and-communications/mobile-phones/hands-on-sagem-puma-phone-review-682585) | Hands-on | Centre page = your shortcuts, left = sport, right = multimedia and browser; **a small triangle in the bottom-right corner opens a context menu**; pull down from the top for card space, music, Bluetooth; "fairly smooth", slight lag from the resistive screen | **Yes** (read) |
| [GSMArena](https://www.gsmarena.com/sagem_puma_phone-reviews-3140p2.php) | User opinions + specs | 2.8" 240x320, 880 mAh, feature phone; complaints about hangs and the black/red background | **Yes**, but no UI detail |
| Official Sagem manual | — | Not found online in a form we could open | **No** |
| Exact total app count | — | Not stated anywhere; counted from Engadget: ~6 sport + ~12 lifestyle + the Puma World set | **Estimate** |

The phone itself: Sagem Wireless with Puma, a proprietary Sagem system on ARM, 2.8" QVGA resistive touch screen, solar cell on the back, out in Europe from spring 2010 (video, 3:07-3:51).

---

## 2. The UI principles

| # | Principle | What the Puma Phone does | Source |
|---|---|---|---|
| U1 | **Three home pages, Favourites in the middle** | Power on lands on Favourites; swipe left for Sport, right for Lifestyle | Video 0:09-0:45; Engadget; TechRadar |
| U2 | **Few apps, big icons** | A handful of large icons per page; about 18-20 apps in all, each with one job | Video frame 0:14; Engadget app list (estimate) |
| U3 | **Quick toggles pulled from the top** | A status tab: flight mode, Bluetooth, alarm, music player, silent | Engadget; TechRadar |
| U4 | **Settings always in the same corner** | Drag up from the bottom-right corner (a small triangle) for the settings or context menu of the screen you are on | Engadget; TechRadar |
| U5 | **One job per screen, big bold words** | Red full-screen cards with one sentence and one icon | Commercial frames 0:40, 1:02 |
| U6 | **Analogue instruments** | Stopwatch, compass, pedometer with a heavy "analogue" look and big buttons | Video 0:53-1:26; commercial 0:20 |
| U7 | **Personality and humour** | Battery says Full / Happy / Hungry / Feeding; scratching the music like a DJ; idle cat; "Look on the bright side" | Engadget; video 1:59; commercial 0:40 |
| U8 | **Energy always visible** | Solar meter app, "P-CELL" in the status line | Video 0:17-0:35; commercial; Engadget |
| U9 | **Pictogram language** | Brand pictograms added to messages to carry emotion | Video 2:41-2:50 |
| U10 | **Hardware home and back** | Home key, the End key is also Back | Engadget |
| — | **Lessons (what failed)** | Lag on the resistive screen, unlabelled buttons, gallery with no thumbnails, music stops on a message, browser crashes, no reset | Engadget; TechRadar; GSMArena |

---

## 3. What Neo already has and what would add it

**Adopted 23 December 2026:** P3 = 991, P4 = 992, P1 = 993, P2 = 994, P5 = 995, P6 = 996, P7 = 997, P10 = 998 (all 1.0), P8 = 999 (1.1, with the Room 798), P9 = 1000 (1.2, with Space 800); the mood words go into 579 (1.0). The versions in the table below were the first proposal; by the owner's decision everything that can go into 1.0 does. P8 and P9 cannot come before the desk mode they live in.

| # | In Neo today | Verdict | What would add it | Version, estimate |
|---|---|---|---|---|
| U1 | Several desks with a slide between them (E23, coded on class 0); no "home page" preset | **Partly** | **P1 Three pages**: a desk preset *Work · Favourites · Play*, Favourites in the middle, Win+Left/Right and a three-finger swipe (693) move between them; the Kids profile uses it by default | 1.1, 1 pm |
| U2 | Rule *grow a program before adding one*; Kids profile with fewer programs ([KIDS.md](KIDS.md)); Prefs home with 8 tiles (789) | **Mostly yes** | **P2 Favourites page**: at most 8 large program tiles (Pločice faces, [WIDGETS.md](WIDGETS.md)), no folders, edited by drag | 1.1, 0.5 pm |
| U3 | Bar items: language, look button, clock, temperature; Control board Win+Shift+Esc (782) is for processes, not toggles | **No** | **P3 Quick panel**: a click on a new small button next to the Bar's clock (a click on the clock keeps showing the date), Win+A, or a pull from the top edge on touch opens one panel: Wi-Fi, Bluetooth, sound/mute, Do not disturb, look, language, effects (Win+E), the Energy line (579) | **1.0**, 1 pm |
| U4 | Menu rule: "Settings…" leads to the right hub (790) | **Half** (it exists, but not always in the same place) | **P4 Settings corner**: every Neo Kit window has a small gear tab in its bottom-right corner and Win+, (comma; same key on US and Serbian layouts, not Z/Y); it unfolds that program's settings **in place** (*More…* from 789), not in a new window | **1.0**, 0.5 pm (with 790) |
| U5 | Neo Zen principle (one thing at a time, quiet); Easy mode and Easy layout in the specification | **Partly** | **P5 "One job" layout** in Neo Kit: one big heading, one main button, large type; used by wizards (852), the Energy page, first start (899) and Kids | 1.1, 1.5 pm |
| U6 | Clock, Meter and Calculator tiles; skins for the music widget (Deck, Pocket) | **Partly** | **P6 Analogue gadgets** in Neo Kit: dial, gauge, VU meter, flip counter; used by Clock (stopwatch, timer), Meter, Gramophone, the Energy page | 1.1, 1 pm |
| U7 | Dijana reacts, tips and good night; slogan of the day (576); humour file (694) | **Yes** | No new step. Add to 579: energy and battery in **mood words** (*Pun, Srećan, Gladan, Jede* / *Full, Happy, Hungry, Eating*), switchable to plain % | in 579, +0.25 pm |
| U8 | Energy page in Meter (579, planned, inspired by this very phone) | **Planned** | No new step. Add to 579: one energy line in the Quick panel (P3) | in 579 |
| U9 | Emoji only through fonts; no own pictograms | **No** | **P7 Neo pictograms**: our own drawn set (FONTS:, SR and EN names) for Talk, Letter, Notes and Neo BASIC | 1.2, 1.5 pm |
| U10 | Win key opens the Neo menu, Esc closes, F1 help | **Yes** | Nothing to add | — |
| Lessons | Neo Kit already labels every gadget (AT-SPI2) | — | Keep: every icon has a label on hover, thumbnails in NeoPhoto, music never stops silently | — |

Also proposed, so that the look can be seen as a whole:

| P | What | Version, estimate |
|---|---|---|
| **P8 Room: three walls** | In the 2.5D Room (798): left wall = Work shelf, the desk = Favourites, right wall = Play corner; the same keys turn the camera by 90°; Quick panel = a light switch and a radio on the wall | 1.1, 1 pm (with 798) |
| **P9 Space: carousel** | In Space 3D (800): the three pages as three large panels on a carousel; the window you work in stays flat and sharp | 1.2, 0.5 pm (with 800) |
| **P10 "Starke" look** | Our own sporty look: one strong colour (red, blue or green to choose) on white or black, bold sans type, flat cards, no glass; **no Puma names, logos or pictograms** | 1.1, 1 pm |

**Total:** 1.0 = P3 + P4 = **1.5 pm**; 1.1 = P1, P2, P5, P6, P8, P10 + 579 addition = **6.25 pm**; 1.2 = P7, P9 = **2 pm**; about **10 pm**. If adopted, the size table in ROADMAP-1.0 and the planned-updates list get these numbers.

---

## 4. The same look in 2.5D and 3D, and what it costs

| Element | Flat 2D | Room 2.5D (798) | Space 3D (800) |
|---|---|---|---|
| Three pages (P1) | Three desks, slide | Three walls of one room, 90° turns | Three panels on a carousel |
| Favourites (P2) | 8 large tiles | 8 objects on the desk (record, notebook, frame…) | 8 objects floating in front of you |
| Quick panel (P3) | Panel from the top | Light switch + radio on the wall | A small ring around the hand or pointer |
| Settings corner (P4) | Gear tab, unfolds in place | The object turns round, settings on its back | Same as Room |
| One job (P5) | Big card | The object comes forward, the room dims | Same, the rest blurs (class 2+) |

| GPU class | Flat 2D, Puma-simple | Room 2.5D | Space 3D |
|---|---|---|---|
| **0** (no driver, CPU, today's ISO) | Yes, cheaper than Platinum: flat colour, no shadows | **Yes, 60 fps** with the sprite atlas and dirty rects; the 90° turn uses 4 pre-drawn angles, a 0.3 s cross-fade instead of a real rotation | Simple only on a strong CPU (Threadripper ~30-60 fps, estimate); not on weak PCs |
| **1** (integrated: UHD 630, Vega, Pi 5 untested) | Yes, with Calm fades | Yes, smooth, real turn | Yes, simple, 1080p |
| **2** (older dedicated) | Yes, light blur in the Quick panel | Yes, soft shadows | Yes, soft shadows and depth blur |
| **3** (Arc B580 class) | Yes, everything | Trivial, 4K | 4K 120 Hz, VR through OpenXR (663) |

**Why simple is cheap:** the Puma style has big flat surfaces, one colour and few objects. That is exactly what the class 0 path draws fastest (fills and copies, no blur, no alpha stacks). A Favourites room with 8 objects instead of a full desk of icons needs fewer sprites and fewer depth sorts. So the simplest look is also the one that runs everywhere, and the richer classes only add light, not new rules.

---

## 5. Serbian angle

| # | Serbian / Yugoslav angle |
|---|---|
| P1 Three pages | Page names *Rad · Omiljeno · Zabava* (Cyrillic: *Рад · Омиљено · Забава*); a "Kao kod kuće" preset puts the TV programme, weather for your town and the dinar rate on Favourites |
| P2 Favourites | Default 8 for Serbia: Pismo, Putnik, Gramofon, NeoPhoto, Kalendar, Beleške, Biblioteka znanja, Neo DOS |
| P3 Quick panel | A one-tap **ćirilica / latinica** switch in the panel, next to the language |
| P4 Settings corner | The tooltip says *Podešavanja ovog programa*; Win+, sits on the same key on the Serbian layout |
| P5 One job | Big-type texts written in plain Serbian for grandparents ("Za baku i deku" set) |
| P6 Analogue gadgets | A stopwatch face after the old Yugoslav school stopwatches and a VU meter after the 1980s home hi-fi decks (our own drawings) |
| U7 Mood words | *Pun, Srećan, Gladan, Jede* in Serbian, and a Dijana line: *"Gladna sam, daj mi struje"* |
| P7 Pictograms | Drawn in the spirit of Yugoslav road and school-primer signs, our own drawings, with a "kafa?" and a "idemo na pljeskavicu" sign |
| P8 Room | The three walls fit the "Room from '85" theme: Galaksija shelf, the desk with Dijana, the cassette deck corner |
| P9 Space | The carousel turns like the Avala tower restaurant ring (a slow, calm turn) |
| P10 Starke | "Starke" is the Serbian slang word for sneakers; colour sets named after Yugoslav sports kit colours, with no club or brand names |

---

## 6. Inspired by

- Puma Phone UI (Sagem Wireless and Puma, proprietary Sagem system on ARM, 2010): three pages, status tab from the top, settings corner, mood words, solar meter.
- Android notification shade and quick settings (Google, Android 1.0, 2008; quick toggles Android 4.2, 2012).
- Windows Phone 7 "Metro" big type and one-job screens (Microsoft, Windows Phone, 2010).
- AmigaOS Prefs drawer (Commodore, Amiga, 1985) and MUI settings (Stefan Stuntz, Amiga, 1993), already behind 789.
- Magic Cap rooms (General Magic, 1994), already behind the Room (798).
- A warning from history: Microsoft Bob (Microsoft, Windows 3.1/95, 1995): personality must never stand in the way of work.

## 7. Decisions for the owner

| # | Question | Proposal |
|---|---|---|
| D1 | Take P3 Quick panel and P4 Settings corner into 1.0? | Yes, both small (1.5 pm) and they help every program |
| D2 | Take P1, P2, P5, P6, P8, P10 into 1.1? | Yes |
| D3 | Take P7 pictograms and P9 carousel into 1.2? | Yes |
| D4 | Key for the Quick panel: Win+A? (A is the same on US and Serbian layouts) | Yes, after a check that it is free in main |
| D5 | Name of the sporty look: "Starke"? | Yes, or the owner picks |

## Related pages

[TASK-3D.md](TASK-3D.md) (Prefs hubs 789, menu rule 790, Room 798, Space 800) · [EYE-CANDY.md](EYE-CANDY.md) (GPU classes) · [WIDGETS.md](WIDGETS.md) (Pločice faces) · [NEO-ZEN.md](NEO-ZEN.md) · [KIDS.md](KIDS.md) · [ADDITIONS-REVIEW.md](ADDITIONS-REVIEW.md) (earlier Puma Phone review, Energy page 579)
