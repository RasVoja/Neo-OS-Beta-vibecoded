# The Browser: an overview for 1.0, 1.1 and 1.2

The Browser is the program people open most, so it gets one page that shows all of it at once: what comes in 1.0, what 1.1 adds and what 1.2 adds. The owner asked for this overview in the README, the promo material, the docs and a video (12 December 2026). This page **adds no roadmap steps**: it gathers the steps that already exist. **The first browser is in 1.0** (the owner, 17 December 2026: *"Without a browser an OS makes no sense today"*): step 894 in [ROADMAP-1.0.md](ROADMAP-1.0.md) is the browser itself; more serious updates and retro modes (Retro view 877, 704 to 707) stay in 1.1 and 1.2. Details of each option, with *Inspired by*, the menu item and the Serbian angle, are in [BROWSER-OPTIONS.md](BROWSER-OPTIONS.md) (steps 700 to 707).

**Name (decided 17 December 2026):** **Voyager** in English, **Putnik** in Serbian (section 6). Below, *the Browser* means Voyager.

**Slogans:** *End of Web Wars* · **Calm browsing, your rules.** (Serbian: *Kraj ratova pregledača* · *Mirno pregledanje, tvoja pravila*). No superlatives that compare Neo with another browser by name.

## 1. The rule in one table

| Principle | What it means |
|---|---|
| One Browser | No second browser app: engines, privacy and panels grow inside the one Browser ([MORE-IN-EACH.md](MORE-IN-EACH.md)) |
| Engine for the page, not the page for the engine | The Browser picks the engine per tab and per site; you only see the page |
| Privacy on from day one | No account, no company cloud, protection switched on when you first open it |
| Search without AI | Mojeek by default, DuckDuckGo NoAI as the quick choice, your own SearXNG as a further choice; never Google by default |
| No company AI | No Opera Aria or Brave Leo; the only assistant is Ask Neo (1.2, offline, open model) |
| x86_64 first | Every option first on x86_64, ARM stub until an ARM tester reports |

## 2. By version

| Version | Engines and search | Privacy and safety | Comfort | Steps | pm (estimate) |
|---|---|---|---|---|---|
| **1.0** | **Voyager base (894, the first browser of 1.0):** WebKit web view in a Neo window, address bar with search, tabs, history, bookmarks, downloads, padlock; a second engine (Servo or Gecko) per tab when a page fails; shared bookmarks, Keyring, Lock rules | Shield per site, cookie banners rejected by themselves, clean links, HTTPS only, Forget this site | Vertical tabs, tab stacks, split view, workspaces = Neo Projects, Speed Dial, Win+K quick commands, mouse gestures, themes follow the Neo look, sleeping tabs and limits, Reader with Read aloud, page in Cyrillic or Latin | 894, 251, 700-703, 876 | 5 for 894, ~7 for 700-703 (251 is inside 251-257) |
| **1.1** | same | Fingerprint protection, private window through Tor, containers tied to user profiles, sync only between your own Neo PCs, WireGuard VPN in network settings (off by default), defence at the door: pop-ups, fake notifications, phishing lists, download Quarantine with ClamAV, sandbox per tab | Command chains, side panel with Neo programs, Peek at a link, video pop-out, whole-page capture into Clips | 704-707 | ~9.4 |
| **1.2** | **Three engines in this order:** WebKit first (fastest), Gecko second, Chromium third as the last fallback, first only where it proves to show pages best | *Hide AI boxes on pages* (chat bubbles and AI answers that sites push in) | Ask Neo can search through the Browser's own search engine and answer with links to the sources, only when you allow it | 671; three engines have no step number yet | 2 for 671 |

## 3. Not taken

| What | Why |
|---|---|
| Company AI in the browser (Opera Aria, Brave Leo) | no AI from a company cloud in Neo |
| Brave Rewards, BAT, crypto wallet | ads and crypto are not Neo |
| Free company "VPN", Opera Turbo | traffic goes through company servers; Tor and your own WireGuard instead |
| Google, or a search with AI answers, as the default | Neo is DeGoogled; Mojeek stays |
| Mail, calendar and RSS inside the Browser | Letter, Calendar and the News tile already do that |

## 4. Serbian angle

- Page in **Cyrillic or Latin** in one click (a Neo idea).
- Speed Dial starter set with eUprava, RTS and Mojeek, names in Cyrillic or Latin.
- Read aloud with the Piper Serbian voice.
- Recognises Serbian scam pages (fake prizes, "parcel waiting") in 1.1.
- WireGuard so the diaspora can reach their own Neo in Serbia.

## 5. Promo, video and demo (plan, not rendered)

Videos and HTML demos are rendered only at a milestone (render rule), so this is the plan for the next one.

| Material | What | Where |
|---|---|---|
| README | short Browser section with the slogans and this table | [README.md](../README.md) |
| Promo | slogan pair in the Neo Zen slogan list | [NEO-ZEN.md](NEO-ZEN.md) section 2 |
| Video *The Browser: calm browsing, your rules* (60 to 90 s, SR and EN, English video with English pictures) | script below | rendered at the next milestone |
| HTML demo *neo-browser* | one page: Shield count, engine switch on a page that fails, Cyrillic/Latin switch, Speed Dial | rendered at the next milestone |

**Video script (EN; the Serbian video uses the same shots with Serbian text):**

| Time | Picture | Text on screen |
|---|---|---|
| 0:00 | Neo desktop, Dijana opens the Browser from the Neo menu | *One Browser.* |
| 0:08 | A page that does not show well; the Browser switches the engine in the tab | *The engine for the page, not the page for the engine.* |
| 0:20 | Shield button counts blocked trackers; a cookie banner disappears by itself | *Privacy on from day one.* |
| 0:32 | Search menu: Mojeek, DuckDuckGo NoAI, SearXNG | *Search without AI answers. Never Google by default.* |
| 0:42 | Vertical tabs, split view, Speed Dial with eUprava and RTS | *Your tabs, your way.* |
| 0:54 | Page flips from Cyrillic to Latin in one click | *Ćirilica ili latinica, one click.* |
| 1:02 | Timeline 1.0 → 1.1 → 1.2 (Tor window, WireGuard, three engines) | *1.0 today's plan, 1.1 and 1.2 next.* |
| 1:12 | Neo logo with Dijana | ***End of Web Wars. Calm browsing, your rules.*** |

Inspired by: Odyssey Web Browser (MorphOS, 2008), Microsoft Edge IE mode (2021), Brave (2019), Vivaldi (2016), Opera (1995), Zen Browser (2024), Mojeek (2004), DuckDuckGo NoAI (2025), /e/OS (2020).

## 6. Decision: the Browser's name (17 December 2026)

The owner decided (17 December 2026): the Browser is called **Voyager** in English and **Putnik** in Serbian (*traveller*). One program, two names, like the other Neo programs (Gramophone / Gramofon, Cabinet / Ormar). In the start menu, the pull-down menus, Help and Neo DOS (`VOYAGER`, SR `PUTNIK`) the name follows the system language.

| Where | English | Serbian |
| --- | --- | --- |
| Program name, start menu, title bar | Voyager | Putnik |
| Neo DOS command | `VOYAGER` | `PUTNIK` |
| Docs and promo | Voyager (the Neo browser) | Putnik (Neo pregledač) |

**Inspired by:** Voyager (Oliver Wagner, VaporWare, Amiga, 1997, to be checked). A name check (trademarks, other projects named Voyager) is still to be done before the public release; the decision stands until that check says otherwise.

### Homage to Voyager

Voyager was a web browser for the Amiga, started in 1995 by **Oliver Wagner** (VaporWare) and developed with **David Gerber** (zapek). Voyager 3 was announced in 1999 (stable 3.3.125 in April 2000) and ran on AmigaOS, MorphOS (where it was bundled) and CaOS. It showed HTML 3.2 and part of HTML 4, with frames, JavaScript, SSL and Flash, and reviewers praised its fast tables and JavaScript. Oliver Wagner died in 2016; on 18 October 2017 David Gerber released the source under the GPL. The historical source is at [github.com/zapek/Voyager](https://github.com/zapek/Voyager), and development continues at [github.com/amigazen/Voyager](https://github.com/amigazen/Voyager), which has released a new version (its version and licence details to be checked). Neo uses these repositories **only as a reference for ideas**; no code is copied.

| From Voyager | In Neo's Voyager / Putnik | Step |
| --- | --- | --- |
| The animated logo in the toolbar that moves while a page loads (V³ under MUI; exact look to be checked) | A small **spinning platinum ball** in the corner of the toolbar while a page loads, still when it is done; in Calm effects it only changes colour | 876 |
| The name and the people | Help › About Voyager: *"Named after Voyager for the Amiga (VaporWare, 1995). In memory of Oliver Wagner, with thanks to David Gerber."* | 876 |
| Fast on small machines, fast tables | **Retro view** for weak PCs and old pages (below) | 877 |
| ARexx port for scripting the browser | The Voyager actions as Lux ports (`neo-lux.library`, step 864) | 864 |
| Per-site settings, image cache, download list | already in steps 700 to 707 | 700 to 707 |

### The Voyager look and the credits in About

**Reference: Voyager • Next Generation 2.10 (10 February 1997), the owner's screenshot of 17 December 2026.** The window, top to bottom:

| Part | Voyager 2.10 | In Neo's Voyager / Putnik |
| --- | --- | --- |
| Button bar | Large grey MUI buttons with an icon and a label: Back, Forward (blue triangles), Home, Reload, Images, Find, Print, Stop | *Classic Voyager* toolbar layout (Prefs › Voyager › Toolbar), with our own icons in the active Neo look; the default layout stays as in 700 to 703 |
| Logo, top right | A triangular "V" with a ball, animated while a page loads | Step 876: our own triangle "V" with the **spinning platinum ball**, drawn by Neo, not the original graphic |
| Location row | *Location:* field, a search button and *Add* (bookmark) | the same row; *Add* puts the page in Speed Dial (702) |
| Fastlinks row | A row of small user buttons with a label and an address (Vapor, AT, Amiga Web, Amigaworld, Alta Vista, Archie, Yahoo, News) | **Fastlinks** as an optional row under the address bar, filled from Speed Dial; Serbian starter set (eUprava, RTS, Mojeek…) |
| Page | Grey MUI background, Topaz-style bitmap fonts | the Retro view of step 877 uses the same feel |
| Status bar | *Document done.* on the left, the page title and a progress box on the right | the same split; the progress box follows the theme's progress bar |

**Voyager 3.x:** no public 3.x screenshot could be checked on 17 December 2026 (Wikipedia, amiga-news.de and the archived Voyager manual describe features and preferences, not the look). Voyager 3 was announced in May 1999, the stable 3.3.125 came on 16 April 2000, and the 3.3 alpha of August 2000 brought a new layout engine. The manual of that time lists Fastlink buttons with a label and an address, button commands (ARexx) and MUI colour and font settings, so the layout above is assumed to carry into 3.x. **To be checked** against the release at amigazen/Voyager or the owner's own copy, and only as a reference for the description; no graphics are copied.

**Credits shown in Help › About Voyager (Neo):**

> Named after **Voyager** for the Amiga, by **Oliver Wagner** (VaporWare, from 1995), later developed with **David Gerber** (zapek), source under the GPL since 2017. In memory of Oliver Wagner.
> Voyager stood on **MUI** by **Stefan Stuntz**; **Bookmarks.mcc, Listtree.mcc and Busy.mcc** by **Klaus "kmel" Melchior**; **Textview.mcc** by **E. P. Pritchard**; button images and the original animation by **Robert "Devo" Bradman**. Neo's Voyager is a new program and uses none of their code or graphics; this is our thanks.

These names agree with what the docs already said (Oliver Wagner, VaporWare, 1995; David Gerber for the later versions and the 2017 GPL release; MUI by Stefan Stuntz in [ROADMAP-1.0.md](ROADMAP-1.0.md) and the Neo Kit pages). The 2.10 screen also thanks a list of testers by nickname; Neo does not repeat that list.

### Retro view: the web of 1997 to 2003

An optional mode per tab (View › *Retro view*, Neo DOS `VOYAGER RETRO <address>`): the page is drawn as a browser of that time drew it, HTML 3.2 and 4 with CSS 1 and 2, no JavaScript by default, frames and tables as then, Topaz and Workbench fonts, optionally 256 colours with dithering and an 800 × 600 window. For: old and archived pages (a *Wayback Machine* button opens the page as it was in a chosen year), home pages from Amiga and Yugoslav internet times, retro computer fans, and very weak PCs where the full engine is too heavy. Engine: the **NetSurf** core (HTML 4, CSS 2.1, its own small libraries; GPL-2.0 and MIT, to be checked), which also runs on the Amiga today, as a third, small engine beside WebKit and the second engine; no new program.

**Inspired by:** Voyager (Oliver Wagner and David Gerber, VaporWare, Amiga, 1995 to 2002, GPL 2017); AWeb (Yvon Rozijn, Amiga, 1996, open source later, to be checked); NetSurf (RISC OS, 2002, later many platforms); the Wayback Machine (Internet Archive, 2001).

### Code (17 December 2026, first part of step 876)

Neo DOS `VOYAGER` (SR `PUTNIK`) and Help › *About Voyager (Putnik)*: the platinum ball (a checked sphere, lit from the upper left, sixteen turns; `VOYAGER BALL` shows four) and *About Voyager* with the name's origin, *In memory of Oliver Wagner. With thanks to David Gerber.* and the two source links, used only for ideas. The ball in the toolbar while a page loads comes with the Browser itself (steps 251 to 257, 700 to 707). `user/neodos/src/voyager.rs`.

## 7. Import from other browsers (steps 1114 to 1117, 23 December 2026)

| From | What comes in | Step | Version |
| --- | --- | --- | --- |
| Any browser (export file) | bookmarks from HTML, passwords from CSV into Keyring | 1114 | 1.0 |
| Firefox | bookmarks, history; passwords with the primary password | 1115 | 1.0 |
| Chrome, Vivaldi, Edge, Brave | bookmarks, history, Speed Dial; passwords through CSV (Windows locks them) | 1115 | 1.0 |
| Safari | bookmarks, history, Reading List; passwords through CSV | 1116 | 1.1 |
| IBrowse, Amiga Voyager, AWeb, MorphOS Wayfarer, Odyssey, OWB | bookmarks (hotlist), history where kept | 1117 | 1.1 |

Where: Voyager › File › *Import…*; Neo DOS `BROWSER IMPORT` (SR `PUTNIK UVEZI`); the same in Neo BASIC. Everything stays on the computer; the import shows what comes in before it starts. Old encodings (Latin-2, Windows-1250 and 1251, ISO 8859-1) become UTF-8, so Serbian Cyrillic and Latin names stay right.

Inspired by: Netscape bookmark file (Netscape, 1995), Firefox Import Data (Mozilla, 2004), Windows Easy Transfer (Microsoft, 2007), Apple Migration Assistant (2003), IBrowse (Amiga, 1997).
