# Eye candy: effects by GPU class, with Neo Zen kept

*Added 2 December 2026. Steps 425 to 428 coded on 4 December 2026 (section 11); the rest is plan. Steps 425 to 435 ([lite]). Priority: MID. Years and versions we could not confirm are marked **to be checked**.*

**English** · [Srpski](EYE-CANDY.sr.md)

The owner asked for a measured set of visual effects ("eye candy") for NBPOS, inspired by **KDE Plasma** (the KWin effects), **MUI** (the Magic User Interface of the Amiga and MorphOS) and modern animations, with two goals that pull in different directions:

1. keep **Neo Zen**, *the calm OS* ([NEO-ZEN.md](NEO-ZEN.md)), and
2. use what the graphics card can really do.

The answer on this page: **profiles** (Off, Calm, Full) that every computer understands, **GPU classes** that decide what is possible, and a **Custom** list where the user adds any extra effect their class supports. Everything here is **[lite]**: ordinary x86_64 and ARM computers, no Neo hardware.

## In short

| Question | Answer |
| --- | --- |
| How many profiles? | Three: **Off**, **Calm** (the default everywhere), **Full**, plus **Custom** for extra effects |
| Who decides what is possible? | The **GPU class** (0 to 3), read by Neo RTG at start ([GRAPHICS.md](GRAPHICS.md), step 333) |
| How does Calm use a strong card? | **Quality is free, motion is chosen.** On a strong card Calm gets full-quality glass, soft shadows and high refresh, but no extra motion |
| Can the user add one more effect? | Yes, in **Custom**: any effect marked for their class, with a cost shown on an **effect budget** bar |
| What if the card is busy (a game)? | Full-screen programs bypass the effects; a watchdog steps down and says so in one line |
| Accessibility? | *Reduced motion* overrides every profile; zoom and the pointer finder are always available |
| Where is it set? | Settings › Screen › Effects; Neo DOS `EFFECTS`; `ENVARC:Effects`; **Win+Shift+F12** switches all effects off and on at once |

In words: three profiles, Off, Calm and Full, with Calm as the default on every computer. The graphics card's class (0 to 3) decides what can be switched on. On a strong card Calm looks richer (sharper glass, softer shadows, higher refresh) but does not move more. Any extra effect the card supports can be added one by one in Custom, where a budget bar shows the cost. Games and full-screen programs skip the effects, and if the card is overloaded the system lowers the effects and says so. Reduced motion wins over every profile. Settings › Screen › Effects, the Neo DOS command `EFFECTS`, and Win+Shift+F12 to switch everything off at once.

## 1. Neo Zen rules for effects

Seven rules every effect must follow. They turn line 1 (*Start in seconds*), line 8 (*Details are kindness*) and line 9 (*Quiet by default*) of Neo Zen into numbers.

| # | Rule | In practice |
| --- | --- | --- |
| Z1 | **Never wait for an effect** | Input works from the first frame of every animation. Calm animations last at most **200 ms**, Full at most **350 ms** (overview and desk cube at most 500 ms) |
| Z2 | **Motion only where you acted** | Only the window you touched moves. No looping motion in the background, unless the user picked a moving wallpaper |
| Z3 | **Quality is free, motion is chosen** | Sharper blur, softer shadows and a higher refresh rate never count as "more effects". Extra movement does |
| Z4 | **Reduced motion wins** | With *reduced motion* on, every movement becomes a quick cross-fade (or nothing), in every profile |
| Z5 | **Nothing changes silently** | When the watchdog lowers effects, one line says what and why, with *Undo* |
| Z6 | **Off really means off** | Off bypasses the compositor where it can (direct scan-out): lowest delay and lowest power |
| Z7 | **Every effect has a name, a cost and a credit** | Shown in Custom, in `EFFECTS LIST`, and in the *Inspired by* line of this page |

In words: an effect never makes you wait; only what you touched moves; better picture quality is not counted as more effects; reduced motion overrides everything; any automatic change is announced; Off is a true off; and every effect is named with its cost and its origin.

## 2. GPU classes

Neo RTG reads one capability record of the card at start (G1 in [GRAPHICS.md](GRAPHICS.md)) and runs a one-second drawing test. The class comes from what the card **can do**, not from its name; the names below are only friendly labels. They match the levels Minimum / Optimal / Maximum in [REQUIREMENTS.md](REQUIREMENTS.md) (open plan, PR #125).

| Class | Friendly name | What decides it | Typical cards (examples, *to be checked* per card) | Requirements level |
| --- | --- | --- | --- | --- |
| **0** | No driver | Only the boot framebuffer (UEFI GOP / VBE); the processor draws. **Today's ISO is here.** | any card before its driver exists; very old cards | Minimum |
| **1** | Integrated | OpenGL 3.3 or Vulkan 1.0–1.2, shared memory | Intel HD / UHD 620 / Iris Xe, AMD Vega iGPU, Raspberry Pi 5 (Vulkan 1.2 via Mesa v3dv, *untested*); old dedicated cards with OpenGL 2.1–3.3 only (GeForce 6–9, Radeon X1000–HD 5000) also land here | Minimum / Optimal |
| **2** | Older dedicated | Vulkan 1.1–1.2, own video memory 2–8 GB | GeForce GTX 600–1000, Radeon HD 7000 / RX 400–500; strong modern iGPUs (Radeon 780M, Intel Arc iGPU of Core Ultra) | Optimal |
| **3** | Modern dedicated | Vulkan 1.3 or newer, 8 GB or more | **Intel Arc B580 (the test machine)**, Arc A-series, GeForce RTX 20 and newer, Radeon RX 6000 and newer | Maximum |

In words: class 0 is no graphics driver at all, where the processor draws everything, and that is where today's ISO is. Class 1 is integrated graphics (Intel HD/UHD/Iris Xe, AMD Vega, Raspberry Pi 5, untested) and very old dedicated cards. Class 2 is older dedicated cards (GTX 600 to 1000, RX 400 to 500) and strong new integrated chips. Class 3 is a modern dedicated card with Vulkan 1.3 or newer, such as the Arc B580 in the test machine. The class is measured, not guessed from the name.

**Per screen and per power source.** With two cards, each screen gets the class of the card that drives it. On battery, or with the **Efficient** display profile (G5 in [GRAPHICS.md](GRAPHICS.md)), Full is capped to Calm until power returns.

## 3. Profiles by class

| Profile | Class 0 | Class 1 | Class 2 | Class 3 |
| --- | --- | --- | --- | --- |
| **Off** | Flat, no animation | Same, compositor bypass | Same | Same |
| **Calm** (default) | CPU subset: close shrink, slide into the Bar, snap preview, slide between desks, 1 px flat shadow | + fades, soft shadows, translucent Bar, overview, live previews on the Bar, 60 Hz | + light blur behind menus and the Bar, smooth live resize | + **full-quality** blur and shadows, the screen's full refresh (120 Hz and more), 4K and several screens |
| **Full** | Not offered (Calm is the top) | "Full light": + Magic Lamp, glide, translucency while moving, desk grid; no blur | + full blur, Alt+Tab flip, all window variants | Everything in the Full column of section 4, at full refresh |
| **Custom** extras | Copper title bars, Boing idle, click ripple | + Galaksija CRT, dim inactive | + wobbly windows, desk cube, burn and fall apart, moving wallpaper | All, at 4K and 120 Hz |

In words: Off is the same flat, still desk on every card. Calm is the default: on class 0 it keeps only the few movements the processor draws cheaply (close shrink, slide into the Bar, snap preview, slide between desks); on class 1 it adds fades, soft shadows, a translucent Bar and the overview; on class 2 light blur and smooth resize; on class 3 the same calm motion with top-quality glass and full refresh. Full is not offered on class 0, is a light version on class 1, and complete on classes 2 and 3. Custom lets you add extras such as Galaksija CRT, wobbly windows or the desk cube when your class supports them.

**First start on class 3.** The welcome shows one quiet line, once: *"Your graphics card can do the Full profile. Try it?"* with **Try** and **No thanks**. Calm stays the default; nothing changes unless the user says so.

## 4. The effects

Legend for the profile columns: **C** = in Calm, **F** = in Full, **+** = Custom only (add it yourself), **A** = accessibility, always available. *Min class* = the lowest class where the effect can be switched on. *Cost* at 1920 x 1080, 60 Hz, estimate: **low** under 0.5 ms per frame on class 1, **medium** 0.5–2 ms, **high** over 2 ms (on class 3 most costs are about five times lower).

### 4a. Windows and motion

| # | Effect | What it does | Profile | Min class | Cost | Inspired by |
| --- | --- | --- | --- | --- | --- | --- |
| E1 | **Fade** | Windows and menus fade in and out (120 ms) | C | 1 (0 in Custom) | low | KWin Fade (KDE 4.0, 2008); Mac OS X (2001) |
| E2 | **Close shrink** | A closed window shrinks away (already coded, PR #129) | C | 0 | low | zoom rectangles of the Finder (Macintosh, 1984) |
| E3 | **Slide into the Bar** | Minimise slides into its Bar button and back (already coded, steps 127–130) | C | 0 | low | Windows 95 minimise animation (PC, 1995) |
| E4 | **Magic Lamp** | Minimise pours the window into the Bar like a genie | F | 1 | medium | Genie effect (Mac OS X 10.0, 2001); KWin Magic Lamp (KDE 4.x, *to be checked*) |
| E5 | **Glide, Squash, Scale** | Three styles of opening and closing; Full picks one, Custom chooses | F | 1 | low | KWin Glide, Squash and Scale (KDE 4 / Plasma 5, *years to be checked*) |
| E6 | **Wobbly windows** | A dragged window bends like jelly and settles | + | 2 | medium | Compiz (Linux, 2006); KWin Wobbly Windows (KDE 4.0, 2008) |
| E7 | **Solid drag** | Windows move with their contents at the screen's refresh rate; on slow class 0, an outline while dragging | C | 0 | low | "Show window contents while dragging" (Windows 95 Plus!, 1995); Amiga Workbench outline drag (1985) |
| E8 | **Translucent while moving** | A window you drag becomes half see-through, so you see what is under it | F | 1 | low | KWin Translucency (KDE 4.0, 2008) |
| E9 | **Dim inactive** | Windows you are not working in are slightly dimmed | + | 1 | low | KWin Dim Inactive (KDE 4.x, *to be checked*) |
| E10 | **Snap preview** | Drag to an edge, a soft frame shows where the window will land | C | 0 | low | Aero Snap (Windows 7, 2009); KWin quick tiling (KDE 4.4, 2010, *to be checked*) |
| E11 | **Live resize** | Contents follow the edge while resizing, no rubber frame (outline on class 0–1) | C | 2 | medium | BeOS live window resizing (Be Inc., BeOS R3, 1998, *to be checked*) |
| E12 | **Burn / fall apart** | A closed window burns or breaks into pieces (fun, also an easter egg) | + | 2 | medium | Beryl and Compiz Fusion fire (Linux, 2007); KWin Fall Apart (KDE 4.x) |

### 4b. Light and glass

| # | Effect | What it does | Profile | Min class | Cost | Inspired by |
| --- | --- | --- | --- | --- | --- | --- |
| E13 | **Soft shadows** | Soft shadows under windows and menus (a flat 1 px line on class 0) | C | 1 | low | Aqua (Mac OS X, 2001); AmigaOS 4.1 compositing (2008, *to be checked*) |
| E14 | **Rounded corners** | Follows the look: Neo Silver rounds, ICE Look stays square | C | 0 | low | Aqua (Mac OS X, 2001); Neo Kit K11 ([LOOK-AND-KIT.md](LOOK-AND-KIT.md)) |
| E15 | **Blur behind** | Frosted glass behind menus, the Bar and panels; light on class 2, full on class 3 | C (2+) / F | 1 light, 2 full | medium–high | Aero Glass (Windows Vista, 2007); KWin Blur (KDE SC 4.4, 2010, *to be checked*); Deepin (2015, Frost look) |
| E16 | **Background contrast** | Keeps text readable on glass, also with Cyrillic and thin fonts | with E15 | 1 | low | KWin Background Contrast (Plasma 5, *to be checked*) |
| E17 | **Translucent Bar and menus** | Light see-through without blur | C | 1 | low | AmigaOS 4.1 transparent windows (2008, *to be checked*); Aero (2007) |
| E18 | **MUI backgrounds** | Gradients, patterns or a picture per window or per group of buttons, chosen by the look or by the user | C (follows the look) | 0 | low | MUI (Stefan Stuntz, Amiga, 1993); MUI 4 alpha images and gradients (MorphOS 2.0, 2008, *to be checked*) |
| E19 | **Button press and glow** | Buttons press in visibly; the default button glows softly in Full | C press / F glow | 0 | low | MUI image buttons (Amiga, 1993); the pulsing default button of Aqua (Mac OS X, 2001) |
| E20 | **Smooth scrolling** | Lists and pages glide with the mouse wheel and touchpad, and stop when you stop | C | 0 | low | iPhone OS kinetic scrolling (2007); KDE smooth scrolling (Plasma 5, *to be checked*) |

### 4c. Overview and desks

| # | Effect | What it does | Profile | Min class | Cost | Inspired by |
| --- | --- | --- | --- | --- | --- | --- |
| E21 | **Overview** (Win+Tab) | All windows side by side, type to search; a still grid on class 0 | C | 1 (0 still) | medium | Exposé (Mac OS X 10.3, 2003); KWin Present Windows (KDE 4.0, 2008); Plasma Overview (5.23, 2021) |
| E22 | **Desk grid** | All desks at once, drag windows between them | F | 1 | medium | KWin Desktop Grid (KDE 4.0, 2008) |
| E23 | **Slide between desks** | The desk slides sideways; ties in with the Amiga screen drag (step 128) | C | 0 | low | KWin Slide (KDE 4.x); AmigaOS screens you pull down (Amiga, 1985) |
| E24 | **Desk cube** | Desks on the sides of a cube you turn | + | 2 | high | Compiz cube (Linux, 2006); KWin Desktop Cube (KDE 4.2, 2009; Plasma 6 add-on, *to be checked*) |
| E25 | **Alt+Tab with pictures** | Live thumbnails in Calm; Flip or Cover in Full / Custom | C thumbnails, F flip | 1 thumbs, 2 flip | medium | Flip 3D (Windows Vista, 2007); KWin Cover Switch (KDE 4.x) |
| E26 | **Live previews on the Bar** | Hover a Bar button, see the window | C | 1 | medium | Aero Peek (Windows 7, 2009); Plasma task tooltips |

### 4d. Pointer and accessibility

| # | Effect | What it does | Profile | Min class | Cost | Inspired by |
| --- | --- | --- | --- | --- | --- | --- |
| E27 | **Shake to find** | Shake the mouse, the pointer grows for a moment | C | 0 | low | OS X 10.11 (2015); KWin Shake Cursor (Plasma 6.1, 2024, *to be checked*) |
| E28 | **Click ripple, track mouse** | Rings on each click, a mark on the pointer; for teachers, videos and presentations | + | 0 | low | KWin Mouse Click and Track Mouse (KDE 4.x) |
| E29 | **Zoom** | Magnify the screen around the pointer | A | 0 | low–medium | Zoom in Universal Access (Mac OS X 10.2, 2002, *to be checked*); KWin Zoom (KDE 4.0, 2008) |
| E30 | **Night light** | Warmer colours in the evening, on a schedule; off until the user turns it on | A (opt-in) | 0 | low | f.lux (2009); KDE Night Color (Plasma 5.11, 2017) |

### 4e. Screen, retro and fun

| # | Effect | What it does | Profile | Min class | Cost | Inspired by |
| --- | --- | --- | --- | --- | --- | --- |
| E31 | **Moving wallpaper** | A slowly moving or live picture, paused when a window is full-screen or on battery | + | 2 | medium | DreamScene (Windows Vista Ultimate, 2007); Plasma wallpaper plugins |
| E32 | **High refresh and VRR** | 120 Hz and more, variable refresh where both card and monitor allow (quality, not extra motion) | C on class 3 | 2 | none | Amiga Productivity mode (Commodore, 1990) via G4 in [GRAPHICS.md](GRAPHICS.md) |
| E33 | **Galaksija CRT** | Scan lines, phosphor glow and a slight curve, for a Neo DOS window or the whole screen | + | 1 | medium | **Galaksija** (Voja Antonić, Yugoslavia, 1983); CRT shaders of emulators (2010s, *to be checked*) |
| E34 | **Copper title bars** | Thin colour bands across title bars, like Amiga copper lists | + (or by the look) | 0 | low | the Copper co-processor (Commodore Amiga, 1985) |
| E35 | **Boing idle** | A small checked ball (our own drawing) bounces in a corner with a shadow after a quiet minute; stops on the first touch | + | 0 | low | the Boing Ball demo (Amiga, CES 1984), the name of the system |
| E36 | **Dijana reacts** | Dijana blinks or flicks an ear when you close the last window; never speaks unasked | + | 0 | low | Clippit's opposite: residents with rules ([RESIDENTS.md](RESIDENTS.md)) |

In words, the groups above: **windows and motion** (E1 to E12: fade, close shrink, slide into the Bar, Magic Lamp, glide, wobbly windows, solid drag, translucency while moving, dim inactive, snap preview, live resize, burn), **light and glass** (E13 to E20: shadows, rounded corners, blur, background contrast, translucent Bar, MUI backgrounds, button press, smooth scrolling), **overview and desks** (E21 to E26: overview with Win+Tab, desk grid, slide between desks, cube, Alt+Tab pictures, Bar previews), **pointer and accessibility** (E27 to E30: shake to find, click rings, zoom, night light) and **screen, retro and fun** (E31 to E36: moving wallpaper, high refresh, Galaksija CRT, copper title bars, Boing idle, Dijana reacts). Calm takes the quiet, useful ones; Full adds the showy ones; the playful ones (wobbly, cube, burn, CRT) are Custom only.

## 5. Custom: one more effect, with a budget

Settings › Screen › Effects › **Custom** lists every effect. The ones above the user's class are greyed out with one sentence (*"Desk cube: needs a class 2 card; this one is class 1."*). Each switch shows its cost, and an **effect budget** bar adds them up, in the spirit of `AVAIL` and the Amiga CHIP/FAST memory count (step 386):

```
Effects: Calm + 2 extra          class 2, 1920 x 1080, 60 Hz
Budget  [##########----------]  48 of 100
  + Wobbly windows   medium   12
  + Galaksija CRT    medium   10
```

| Budget | What happens |
| --- | --- |
| Under 80 | Fine |
| 80 to 100 | Yellow bar: *"Close to the limit; games may lose frames."* |
| Over 100 | Not allowed: switch something off first |

In words: Custom shows every effect, greys out the ones your card cannot do and says why, and adds up the cost on a budget bar. Under 80 is fine, 80 to 100 gives a yellow warning, and over 100 is refused until something else is switched off.

## 6. The watchdog, games and power

- **Full-screen programs and games** bypass the compositor (direct scan-out), so effects cost nothing while you play. Inspired by: KWin unredirect full-screen windows (KDE 4.x, *to be checked*), Windows full-screen optimisations (Windows 10, 2017, *to be checked*).
- **Frame watchdog:** if the desk misses its frame time for 2 seconds, the most expensive Custom effect is paused first, then Full falls back to Calm. One line tells the user: *"Effects lighter for now: the graphics card is busy."* with **Undo**. Rule Z5.
- **Battery and Efficient profile:** Full is capped to Calm, moving wallpaper pauses, refresh is capped (G5 in [GRAPHICS.md](GRAPHICS.md)).
- **Hardware changes:** a new card re-runs the class check and says what changed (same rule as level detection, [REQUIREMENTS.md](REQUIREMENTS.md) section 5).

## 7. Where it is set

| Place | What |
| --- | --- |
| Settings › Screen › Effects | Profile (Off / Calm / Full / Custom), the Custom list with the budget bar, *reduced motion*, animation speed (0.5x to 2x) |
| Neo DOS | `EFFECTS` (profile, class, budget), `EFFECTS CALM`, `EFFECTS ADD WOBBLY`, `EFFECTS REMOVE CUBE`, `EFFECTS LIST` |
| `ENVARC:Effects` | Plain text, versions kept like every setting ([ADVANCED.md](ADVANCED.md), X17) |
| Keys | **Win+Shift+F12**: all effects off and back on at once; **Win+Tab**: overview; **Ctrl+Win+Left/Right**: slide between desks |
| Shift at boot | Starts with effects Off for one session (with the level override, [REQUIREMENTS.md](REQUIREMENTS.md)) |

Inspired by (the switch): KWin Alt+Shift+F12 to suspend compositing (KDE 4.0, 2008).

## 8. Serbian and Yugoslav angle

| Idea | What it adds |
| --- | --- |
| **Galaksija CRT (E33)** | The look of the Yugoslav do-it-yourself computer of 1983 (Voja Antonić, published in *Računari u vašoj kući*), our own shader, no original assets. Fits the [Yugonostalgia](YUGONOSTALGIA.md) look (J3, step 581, LOW) |
| **Pirot kilim patterns** in MUI backgrounds (E18) | Geometric motifs of the Pirot kilim (traditional weaving, south-east Serbia) as optional patterns for window and group backgrounds, drawn for Neo |
| **TIM-011 green** | A green monochrome variant of the CRT effect, after the TIM-011 school computer (Mihajlo Pupin Institute, 1987, *details to be checked*) |
| **Cyrillic is tested equally** | Blur, contrast (E16) and every animation are checked with Cyrillic and Latin text side by side: *equality of scripts* |
| **Serbian names in Settings** | Isključeno · Mirno · Puno · Po meri; `EFFECTS` messages bilingual like the rest of Neo DOS |

In words: a Galaksija CRT effect after the Yugoslav home-built computer of 1983, optional Pirot kilim patterns as backgrounds, a green TIM-011 variant, every effect checked with Cyrillic as well as Latin, and Serbian names for the profiles (Isključeno, Mirno, Puno, Po meri).

## 9. Coding steps and estimate

After step 424 (412–418 Osternostalgie, PR #133; 419–424 SysInfo/BENCH, PR #139). Estimates in person-months (č-m), **not yet in the 5 350 total**.

| Step | Work | č-m |
| --- | --- | --- |
| 425 | Effect engine in the compositor: timelines, easing curves, the 200/350 ms limits, *reduced motion*, cost per effect | 1.5 |
| 426 | Profiles Off / Calm / Full / Custom; `ENVARC:Effects`; `EFFECTS` in Neo DOS; Settings › Screen › Effects; Win+Shift+F12 | 0.5 |
| 427 | GPU class 0–3 from the card board (step 333) and level detection (steps 404, 407); per-screen class; battery cap | 0.3 |
| 428 | Class 0 CPU subset (E2, E3, E7, E10, E14, E18–E20, E23, E27), runs on today's framebuffer | 0.4 |
| 429 | Windows group: E1, E4, E5, E6, E8, E9, E11, E12 | 1.0 |
| 430 | Light and glass: E13, E15 (dual Kawase blur), E16, E17; Cyrillic readability check | 1.0 |
| 431 | Overview and desks: E21, E22, E24, E25, E26 | 1.2 |
| 432 | Pointer and accessibility: E28, E29, E30 | 0.3 |
| 433 | Retro and fun: E31, E33 (with TIM-011 variant), E34, E35, E36; Pirot kilim patterns | 0.6 |
| 434 | Watchdog, full-screen bypass, budget bar, the "try Full" line on class 3 | 0.5 |
| 435 | Help pages SR+EN, *If you are coming from KDE / Windows / macOS* entries, HTML demo `neo-effects.html` (SR `neo-efekti.html`) and a video, rendered at the next milestone, not now | 0.4 |
| | **Total** | **≈ 7.7** |

**Demos later (owner, 3 December 2026):** the HTML demos (`neo-effects.html`, SR `neo-efekti.html`) and the video are made later, at a milestone, not with this plan. The steps are in the agreed queue in [PROGRESS.md](PROGRESS.md) as item 9.

**Order:** 425–428 can start before any GPU driver, because the class 0 subset runs on today's framebuffer (the close shrink and slide into the Bar are already there). Steps 429–434 wait for Neo RTG on the GPU (steps 333 and on). The whole group is MID priority: after the ISO fixes, the Cyrillic keyboard, the mouse wheel, window resize and ICE Look.

In words: eleven steps, 425 to 435, about 7.7 person-months. The engine, the profiles, the class detection and the processor-drawn subset (425 to 428) can be built now on today's framebuffer; the GPU effects (429 to 434) wait for Neo RTG; help pages, the demo and the video come last, rendered only at a milestone.

## 10. Which classes first (decided)

**Decided by the owner on 2 December 2026:** **class 3** (the Arc B580 test machine, where the full range can be seen) together with **class 0** (what every ISO runs today) go first, then class 1 (most laptops), then class 2.

## 11. Coded (4 December 2026): steps 425 to 428

| Step | Done now |
| --- | --- |
| 425 | The effect engine in the desk (`user/display/src/fx.rs`): every animation runs on a clock with an ease-out curve, at most 200 ms in Calm and 350 ms in Full, scaled by the speed; Off and *reduced motion* make it instant. The slide into the Bar (E3) and the close shrink (E2) use it |
| 426 | Profiles Off / Calm / Full / Custom. `EFFECTS`, `EFFECTS OFF`, `CALM`, `FULL`, `CUSTOM`, `REDUCED ON/OFF`, `SPEED 0.5` to `2`, `LIST` in Neo DOS (also `EFEKTI`); kept as `ENVARC:effects` (`SETENV SAVE effects calm reduced speed=1.5`). **Win+Shift+F12** switches every effect off and back on; View › *Effects: off / on* in the menu bar does the same, and Dijana says which |
| 427 | The graphics class: **0** on every PC until Neo RTG has a driver for the card; `EFFECTS` names the card from PCI (vendor and id). Full asked on class 0 is kept, and Calm is drawn until a driver comes |
| 428 | Class 0 subset: close shrink (E2), slide into the Bar (E3), solid drag (E7), and two new ones: **snap preview** (E10: drag a title to the left or right edge for that half, to the top for the whole desk; a soft double frame shows where it lands; it snaps even with effects off, without the frame) and **shake to find** (E27: shake the mouse left and right, the pointer grows three times for a second) |

The same as a list: an engine with eased timing and the Zen limits; four profiles with `EFFECTS`, ENVARC:, Win+Shift+F12 and the View menu; class 0 named with the card; snap preview and shake to find on top of the three effects that were there. Still to come in the class 0 subset: rounded corners (E14), MUI backgrounds (E18), button press (E19), smooth scrolling (E20), slide between desks (E23). Steps 429 to 434 wait for the GPU driver (Neo RTG, steps 333 and on); the demo and the video come at a milestone (step 435).

## Related pages

[NEO-ZEN.md](NEO-ZEN.md) · [GRAPHICS.md](GRAPHICS.md) · [LOOK-AND-KIT.md](LOOK-AND-KIT.md) · [THEMES.md](THEMES.md) · [MORPHOS.md](MORPHOS.md) · [AMIGA.md](AMIGA.md) · [FEATURES.md](FEATURES.md)
