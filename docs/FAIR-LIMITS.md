# Fair limits: where Neo cannot win in 1.0, and how free software softens it

**31 December 2026. Nothing here is coded yet.** The proposals FL-1 to FL-16 were adopted the same evening (the owner: *"Ubaciti sve što možemo u OS, pošteno navesti ograničenja"*, put in everything we can, state the limits honestly) as **steps 1768 to 1783**, together with the list of what does not work and reports from the system (steps 1761 to 1767) in [ROADMAP-1.0.md](ROADMAP-1.0.md). The list itself: **[WHAT-DOES-NOT-WORK.md](WHAT-DOES-NOT-WORK.md)**. Serbian: [FAIR-LIMITS.sr.md](FAIR-LIMITS.sr.md).

The owner asked (31 December 2026): *"What more can we do with FLOSS software so this weakness shows as little as possible, if we cannot remove it? Write the fair limits into the README, the docs and the promo."*

Four things Neo Boing Platinum OS cannot match in 1.0:

1. **the number of programs**,
2. **games with anti-cheat protection**,
3. **the newest hardware from the first day**,
4. **a browser equal to Chrome**.

The plan answers them with the Linux box, Flatpak and honest labels, not promises. This page goes one step further: for each limit, which free path (Linux box, Flatpak, Wine and Proton, upstream, Mesa, Vulkan, Firefox and Gecko, WebKit) makes it smaller, what is left over, the Serbian angle, and what we tell the end user.

## Summary

| Limit | Why it cannot be removed in 1.0 | Free path that makes it smaller | What stays true |
| --- | --- | --- | --- |
| Number of programs | A new OS has no native program library; years of work, not months | Linux box with Flatpak (Flathub), Wine for Windows programs, Waydroid Android room (1.1), web programs in Voyager, *Instead of* page (1195) | Many programs run in the box, not natively; some Windows programs never run |
| Anti-cheat games | Kernel-level anti-cheat checks for the Windows kernel; only the game maker can allow another system | Proton through Steam in the Linux box (1.2), Heroic and Lutris, open online games, dual boot (673) | Games whose maker blocks Linux do not run in Neo. Use Windows on the second disk |
| Newest hardware on day one | Drivers come from the chip makers and the Linux kernel, usually weeks or months after release | Linux driver domain with a fresh kernel, Mesa, linux-firmware, fwupd and LVFS, safe fallback screen | A brand-new card or Wi-Fi chip can need an update before it works fully |
| Browser equal to Chrome | Some sites are built and tested only for Chrome; streaming DRM (Widevine) is closed | WebKit (1.0) with a second engine per tab (251), Firefox (Gecko) in the Linux box, ungoogled Chromium as the last resort | Some sites need a second engine; protected streaming needs a closed add-on the user fetches |

## Honest labels, one set for the whole system

Every program, game, device and web site the Treasury, the Arcade, the hardware list or Voyager shows gets one of five labels. Same words, same colours everywhere.

| Label (EN) | Oznaka (SR) | Meaning | Colour |
| --- | --- | --- | --- |
| Native | Izvorno | Written for Neo | none (Neo) |
| Works | Radi | Tested in the Linux box, Wine or Android room, no known problems | green |
| Works with a note | Radi uz napomenu | Works, with a note what is missing (sound, a menu, online play) | yellow |
| Does not work | Ne radi | Tested, does not run; Neo says why and offers *Instead of* or the Windows boot | red |
| Not checked | Neprovereno | Nobody has tested it on Neo yet | grey |

The trust colours in the title bar (step 359) stay as they are; these labels are about *whether it works*, not *where it comes from*.

## 1. Number of programs

**What is true.** Neo 1.0 has its own desk programs (Cabinet, DreamCatcher, Quill, Gramophone and others). Everything else comes from free projects in the Linux box, under Neo names (NeoPhoto, NeoFilm, Album).

| Free path | What it gives | Already in the plan | New proposal |
| --- | --- | --- | --- |
| Flatpak (Flathub) in the Linux box | Thousands of Linux desktop programs, each in its own sandbox | Linux box, 632 (Wayland), 723-727 (Neo look), 878-884 (groups, Treasury) | **FL-1** label every Flathub program in the Treasury with the five labels above, filled from tester reports (691, 810) |
| Wine in the Linux box | Many older and simpler Windows programs | Mentioned in FEATURES (Bridge on ARM) | **FL-2** *Windows program* profile: one Wine prefix per program, Neo window and title bar, honest label, Neo DOS `WINE START` |
| Waydroid + microG | Android programs from F-Droid | Android room 874 (1.1) | none, keep as planned |
| Web programs in Voyager | Office, mail, maps and government sites as windows | Voyager 894 | **FL-3** *Keep as a program*: a site gets its own desk icon and window (PWA), with Voyager's privacy rules |
| *Instead of* page | Free replacement for a known Windows program | 1195, Suitcase 1565 | **FL-4** grow 1195 with the Serbian list below |
| Upstream | Serbian translation and Neo fixes go back to the projects, so the box program gets better for everyone | 787-788, UPSTREAM | none |

**Serbian angle.** The programs and sites people in Serbia actually use, checked and labelled first: eUprava and ePorezi (web), bank e-banking (web), eID and qualified signature (PC/SC, 715-722, 1.2), the Serbian spell checker and hyphenation in Quill and LibreOffice, Cyrillic and Latin in every box program. **FL-5**: a public list *Radi u Srbiji / Works in Serbia* kept by testers, in the Treasury and on the site.

**For the end user.** Look for the program in the Treasury first. If it is grey, press *Try it* (883). If it is red, Neo shows *Instead of* and, for the program you cannot live without, the Windows boot.

**Customisation.** Settings › Programs › *Show only programs that work* (on by default), *Show Not checked*, *Show Windows programs (Wine)*; under Advanced Prefs, the Wine version per program.

## 2. Games with anti-cheat protection

**What is true.** Some online games use anti-cheat that runs in the Windows kernel. It works on Linux only when the game maker turns it on for Proton, and some makers say they never will. No free project can change that; it is a decision of the game maker.

| Free path | What it gives | Already in the plan | New proposal |
| --- | --- | --- | --- |
| Proton through Steam in the Linux box | Most single-player Windows games; online games whose maker allows Proton (Easy Anti-Cheat, BattlEye when enabled) | Steam in the Linux box 1.2, user installs it | **FL-6** the games shelf reads the community anti-cheat lists and shows the label before you buy |
| Heroic, Lutris | GOG and Epic libraries in the Linux box | none | **FL-7** Heroic as a Flatpak on the games shelf (1.2, after Steam) |
| Open online games | Competitive play with server-side cheat protection: Xonotic, SuperTuxKart online, 0 A.D., Luanti, Teeworlds, Hedgewars | Open Games Pack, GAMES | **FL-8** *LAN evening*: one switch starts a local server for an open game |
| Dual boot | The games that never run on Linux | 673, Windows boot menu | **FL-9** when a game is red, the shelf offers *Start Windows for this game* |

**Serbian angle.** *Igraonica* evening: the computer-club tradition of Serbian towns in the 1990s and 2000s, with open games on a local network, Serbian names on the server list and a Serbian chat. School LAN tournaments with SuperTuxKart or 0 A.D. (with Neo School, 743-747).

**For the end user.** If you play a game with kernel-level anti-cheat, keep Windows on a second disk; Neo's boot menu starts it with one key. For everything else, look at the label on the shelf.

**Customisation.** Games shelf › *Show games that need Windows* (off by default), and per game *Start in Windows* as the default.

## 3. The newest hardware from the first day

**What is true.** The newest graphics cards, Wi-Fi and Bluetooth chips get full open drivers some weeks or months after they go on sale. Neo uses the Linux driver domain for most devices, so it gets support when Linux gets it, not earlier.

| Free path | What it gives | Already in the plan | New proposal |
| --- | --- | --- | --- |
| Linux driver domain, fresh kernel | New chip support as soon as it lands in Linux | Driver plan, 633, 634 | **FL-10** two driver channels: *Stable* (default) and *Newest* (newer kernel and Mesa, one switch, back with one switch) |
| Mesa, Vulkan (RADV, ANV, NVK), Zink | Open 3D drivers for AMD, Intel and newer NVIDIA | 334-336, 649, 1256 | none |
| linux-firmware | Firmware files for Wi-Fi, Bluetooth and GPUs | 625, 627 | refresh it with every *Newest* channel update |
| fwupd and LVFS | Firmware updates for many devices from the system | none | **FL-11** firmware updates in Settings › This computer, read-only by default |
| Safe fallback screen | Desk always appears: simple framebuffer, software 3D (llvmpipe) | framebuffer, Neo RTG | **FL-12** when a card has no driver yet, a calm note *Your card works in basic mode; full support comes with an update*, with a link to the hardware list |
| Hardware reports | Community list of tested devices | Tester's desk 691 | **FL-13** *Neo hardware list*: anonymous report with one click (opt-in), searched before buying |

**Serbian angle.** The hardware list sorted by what is sold in Serbian shops and the laptops schools get, and the Serbian keyboard layouts (Latin, Cyrillic, *Srbija* layout) checked on each tested machine.

**For the end user.** Before buying, search the Neo hardware list, or start Neo from a USB stick in the shop's demo machine if they let you. Hardware six to twelve months old is the safest. With something brand new, switch to the *Newest* channel and keep an eye on updates.

**Customisation.** Settings › This computer › *Drivers*: Stable or Newest; Advanced Prefs: pin a kernel version.

## 4. A browser equal to Chrome

**What is true.** Voyager uses WebKit in 1.0. Most sites work, but some are tested only in Chrome, and protected video (Netflix-class streaming) needs Widevine, a closed module that no free browser may ship.

| Free path | What it gives | Already in the plan | New proposal |
| --- | --- | --- | --- |
| WebKit (WPE) | The Voyager engine in 1.0 | 894, 700-703 | none |
| Second engine per tab | When a page fails, open it in another engine | 251 | **FL-14** in 1.0, the second engine is **Firefox (Gecko) as a Flatpak in the Linux box**, until Gecko comes inside Voyager in 1.2 |
| ungoogled Chromium | Last resort for sites that accept only Chrome | Chromium third in 1.2 | as FL-14, from the Linux box, never the default |
| Widevine | Protected streaming | none | **FL-15** Voyager asks once, *This site needs a closed video module from Google. Fetch it?*; never shipped on the ISO, off until the user says yes |
| Upstream | WebKit fixes for sites that break | UPSTREAM | **FL-16** each broken site is reported to WebKit (webcompat) with a test case |

**Serbian angle.** A monthly test of the sites people in Serbia use: eUprava, ePorezi, RTS and RTS Planeta, the main banks, the public transport and rail timetables, and Cyrillic rendering with Serbian hyphenation. Results go to the *Works in Serbia* list (FL-5).

**For the end user.** If a page looks wrong, press *Open in the second engine*. If a site insists on Chrome, Voyager offers Chromium from the box for that one site. Your bookmarks and passwords stay in Voyager.

**Customisation.** Voyager › Settings › *Engine per site*; *Never ask about closed modules*.

## Fair limits text: for README, docs and promo

Rules for every sentence below (the owner's rule: no promises, no superlatives about other products):

- say what Neo does and does not do, with the version;
- never call another product worse, slower or bad; name it only for a fact (*"needs Windows"*);
- no "best", "fastest", "only one" unless there is a source and a date;
- numbers we have not measured stay out of the promo.

**Short text (README, brochure back page, site footer):**

> **Fair limits.** Neo is a young system, and much of 1.0 is still planned; what does not work today is listed first, in [What does not work](WHAT-DOES-NOT-WORK.md). In 1.0 the Linux box is planned to run free Linux programs, but not every Windows program will run. Games whose makers block Linux anti-cheat need Windows, which Neo's boot menu starts with one key. The newest hardware can need an update before it works fully. Voyager is planned on WebKit, with a second engine for the sites that need one. Every program and device is planned to carry a label: Works, Works with a note, Does not work or Not checked.

**One line (posts, video end card):**

> *Neo says what works and what does not. Look for the label.*

**Video line (for a future video, not rendered now):** a 20 s card at the end of the system video with the four limits and the five labels.

## Proposals in one list

| # | Proposal | Version (suggested) | Rough size |
| --- | --- | --- | --- |
| FL-1 | Five labels on every Treasury program from tester reports | 1.0 | 1 pm |
| FL-2 | *Windows program* profile in the Linux box (Wine, one prefix per program) | 1.1 | 2 pm |
| FL-3 | *Keep as a program* (site as a window) in Voyager | 1.0 end | 0.5 pm |
| FL-4 | *Instead of* page grows the Serbian list | 1.0 | 0.25 pm |
| FL-5 | Public *Works in Serbia* list | 1.0 | 0.5 pm + monthly care |
| FL-6 | Anti-cheat label on the games shelf | 1.2 (with Steam) | 0.5 pm |
| FL-7 | Heroic on the games shelf | 1.2 | 0.25 pm |
| FL-8 | *LAN evening* switch for open games | 1.1 | 1 pm |
| FL-9 | *Start Windows for this game* | 1.0 (on 673) | 0.25 pm |
| FL-10 | Stable and Newest driver channels | 1.1 | 2 pm |
| FL-11 | fwupd firmware updates in Settings | 1.1 | 1 pm |
| FL-12 | Calm basic-mode note for unknown cards | 1.0 | 0.25 pm |
| FL-13 | Neo hardware list with opt-in reports | 1.1 | 1.5 pm |
| FL-14 | Firefox and ungoogled Chromium from the box as Voyager's second engine in 1.0 | 1.0 | 1 pm |
| FL-15 | Ask-once Widevine fetch | 1.1 | 0.5 pm |
| FL-16 | Broken sites reported to WebKit | 1.0 | inside 787 |

About **12.5 pm** in all (1.0 about 3.75, 1.1 about 8, 1.2 about 0.75), all estimates. In ROADMAP-1.0 they are steps **1768 (FL-1) to 1783 (FL-16)**, in the same order.

Inspired by: ProtonDB (community, Linux, 2018); WineHQ AppDB (Wine, Linux, 2002); Are We Anti-Cheat Yet (community, Linux, 2021); linux-hardware.org (Linux, 2014); fwupd and LVFS (Richard Hughes, Linux, 2015); webcompat.com (Mozilla, web, 2014); Flathub (Linux, 2017).

## Sources (read on 31 December 2026, to be checked again before any promo use)

- GamingOnLinux, anti-cheat updates and guide: <https://www.gamingonlinux.com/anticheat/updates>, <https://www.gamingonlinux.com/guides/view/anticheat-check-which-competitive-games-actually-work-on-linux-steamos/>
- It's FOSS, *Anti-Cheat: a thorny problem for Linux gamers*: <https://itsfoss.com/anti-cheat-problem-linux-gamers/>
- Flathub, *2026 Year in Review*: <https://flathub.org/en/year-in-review/2026>

See also: [COMPARISON.md](COMPARISON.md#where-nbpos-is-not-proven), [IN-THE-BOX.md](IN-THE-BOX.md), [GAMES.md](GAMES.md), [BROWSER.md](BROWSER.md), [APP-GAPS.md](APP-GAPS.md).
