# Neo Zen and Neo Anywhere

*Added 30 November 2026. Plan page; nothing here is coded yet. Steps 390 to 396 ([1.0]). Facts we could not confirm are marked **to be checked**.*

[Srpski](NEO-ZEN.sr.md)

Amiga users have long talked about a "Zen of Amiga": the calm feeling of a system that is small, quick, open to the user and full of little details that someone clearly cared about. The owner asked for the same spirit as a named NBPOS principle, **Neo Zen**, with a slogan, a promo video plan, and a look at what Amiga users praise today. This page also carries **Neo Anywhere** and a light-hearted, fact-checked word about the days when an old name was promised a lot and delivered little.

Sources read for this page (opened 29 to 30 November 2026): the "Zen of Amiga" pages at [anticusa.wordpress.com/zen-of-amiga](https://anticusa.wordpress.com/zen-of-amiga/) and the [foss.rs "Zen of Amiga" thread](https://foss.rs/index.php?threads/zen-of-amiga.2370/), [Amiga documents](https://sites.google.com/site/amigadocuments/), [amigazen.com](https://www.amigazen.com/), [AmigaNG: Amiga Anywhere](https://amigang.com/amiga-anywhere/) and [software](https://amigang.com/software2/), [Amiga resources 2012](https://anticusa.wordpress.com/amiga-resources-2012/), [Epsilon's World](https://www.epsilonsworld.com/), and OSnews, [Little things that made Amiga great](https://www.osnews.com/story/132660/little-things-that-made-amiga-great/). Several of these pages could not be read in full from the build machine; the summary of each one is **to be checked** against the page itself before it is quoted in marketing.

## 1. What Amiga users love and praise

Gathered from the pages above and from the Amiga User Interface Style Guide (Commodore, 1991). These are the things that come up again and again, not a quote from one person.

| What users praise | Why it matters | Where NBPOS already has it, or will |
| --- | --- | --- |
| **Real multitasking in very little memory** (pre-emptive, in 512 KB, 1985) | the machine never felt "busy"; you kept working while it worked | Fortress kernel with jobs per CPU (steps 121 to 130); target desk in 400 to 600 MB ([FEATURES.md](FEATURES.md) section 4) |
| **Workbench and Shell are equals** | the mouse for most, the keyboard for those who want it, both fully supported | Neo DOS next to the desk, LoadWB/LoadDesk ([NEO-DOS.md](NEO-DOS.md)) |
| **Readable start-up** (`S:Startup-Sequence`, `User-Startup`) | you could see, change and repair how your computer starts | Startup Editor with the cost of every line (unique feature 21) |
| **Assigns and logical names** (`FONTS:`, `LIBS:`, `WORK:`) | a place has a name, not a drive letter | `ENV:`, `GUEST:`, `DEVS:` handlers ([FILESYSTEM.md](FILESYSTEM.md)) |
| **RAM disk that grows and shrinks** | fast scratch space without settings | `RAM:` in Neo DOS |
| **Datatypes** | every program can open every picture, sound and text format once one datatype is installed | the network as a datatype, Smart Drop converts on the fly (unique features 12 and 15) |
| **ARexx ports** | programs talk to each other with small scripts | Neo BASIC and the scripting port plan ([NEO-BASIC.md](NEO-BASIC.md)) |
| **Commodities and hotkeys** (Exchange, FKey) | small helpers you can switch on and off | residents with Dijana ([RESIDENTS.md](RESIDENTS.md)) |
| **Screens you pull down** | two full-screen programs at once, by hand | Amiga screen drag (step 128, unique feature 2) |
| **Small, sharp programs** (DOpus, MUI, YAM, IBrowse, OctaMED, ProTracker, PPaint, DeluxePaint) | one job, done well, often by one person | Cabinet Pro, Quill, Letter, Sonic Weapon, Arcade Hall ([APP-NAMES.md](APP-NAMES.md)) |
| **Version strings** (`VERSION`, `$VER:`) | every file says what it is | `VER` in Neo DOS, every program has `$VER:` (step 137) |
| **A friendly community and the sense of "our" computer** | people help each other, write guides, keep old machines alive | open repo, starter tasks, *If you are coming from…* pages ([HELP.md](HELP.md)) |
| **Running anywhere** (UAE, Amiga Forever, Amiga Anywhere, AmigaNG systems on PPC and x86) | the Amiga lives on in emulators and new systems | Arcade Hall with FS-UAE, Neo Anywhere (section 4) |

What users of today's Amiga-like systems (AmigaOS 4, MorphOS, AROS, as listed on AmigaNG) praise most, from the software and resources pages: **instant start** of the system and of programs, **one consistent toolkit** (MUI or Zune) across programs, **light browsers and mail clients** made for the platform (Odyssey, IBrowse, YAM, SimpleMail), **music trackers and demoscene tools**, and **ports of free games** (exact program lists **to be checked** on each page). The complaints are honest too: few modern browsers, little new hardware, and a small number of developers. NBPOS learns from both: the calm is worth copying, the isolation is not, which is why the Linux box ([FEATURES.md](FEATURES.md)) brings today's browsers and office programs from the first day.

## 2. The Neo Zen principle

Ten short lines. They are meant for the splash screen tips, the About window, the welcome on first start, and for every developer who adds a feature.

1. **Start in seconds.** If the desk takes longer than a cup of coffee to pour, it is a bug.
2. **Small is a feature.** Every megabyte has to earn its place; the base system says how big it is.
3. **The user is in control.** Nothing starts, updates or uploads without asking, and everything can be undone.
4. **You can read your own computer.** Start-up, settings and logs are plain text in plain places.
5. **Mouse and keyboard are equals.** Every action has a menu, a key and a Neo DOS command.
6. **One program per job, more inside it.** Grow modes and tabs, do not add yet another app.
7. **Every file opens everywhere.** Formats are the system's job (datatypes), not each program's.
8. **Details are kindness.** A sound, a tip, a remembered window position; your work kept where you left it, your time saved, your focus brought back to the work: small care, every day.
9. **Quiet by default.** No push, no nagging, no ads; Dijana speaks when asked.
10. **Fun is allowed.** Easter eggs, retro looks and games are part of the system, and can be switched off.

It sits beside the official leitmotiv (*Ease of look, ease of feel, ease of work, and real fun*, [FEATURES.md](FEATURES.md) section 6): the leitmotiv says what you feel, Neo Zen says how we build it.

Inspired by: the "Zen of Amiga" as written down by Amiga users (blog pages above, years **to be checked**), the Amiga User Interface Style Guide (Commodore, 1991), "The Zen of Python" (Tim Peters, PEP 20, 2004), and "The Zen of Palm" (Palm, 2003).

### Slogan and moniker

Main slogan: **Neo Zen: less waiting, more making.**

Others for videos and the brochure:

- *Small system, big calm.*
- *Light in bytes, rich in habits.*
- *The whole OS fits in your head.*
- *Not a reskin. A rethink.* (see section 5)
- *We announce what we ship.* (see section 5)

**Browser (1.2) slogans**, always as a pair and always in both languages: *End of Web Wars* and **Calm browsing, your rules.** (Serbian: *Kraj ratova pregledača* and *Mirno pregledanje, tvoja pravila*). The second slogan carries the Neo Zen idea into the Browser: three engines picked for you (WebKit, Gecko, Chromium), a default search with no AI answers (Mojeek), never Google by default. No superlatives that compare Neo with another browser by name (for example "the best Zen of all browsers", which points at the Zen browser): they cannot be shown before release (the owner, 12 December 2026). The whole Browser for 1.0, 1.1 and 1.2, with the promo video script, is in [BROWSER.md](BROWSER.md).

**Moniker:** "**the calm OS**" (*mirni OS* in Serbian), used as in "Neo Boing Platinum OS, the calm OS". Short, says the Zen idea without the word Amiga, and is not, as far as a web search shows, a product name of anyone else (**to be checked** before printing).

## 3. Neo Zen promo video (script, not rendered)

About 75 seconds, SR and EN versions, 1920×1080, Dijana as the guide. Rendered only at a milestone (video rule); this is the plan.

| Time | Picture | Words (EN) |
| --- | --- | --- |
| 0–6 s | A dark screen, one soft chime, the platinum ball rolls in | "Remember when your computer was ready before you were?" |
| 6–15 s | The real boot of the NBPOS ISO in QEMU, timer in the corner | "Neo Boing Platinum OS starts in seconds." |
| 15–25 s | Neo DOS and the desk side by side; the same copy done with the mouse, then with `COPY` | "Mouse and keyboard are equals." |
| 25–35 s | Startup Editor opens, every line with its cost in milliseconds | "You can read your own computer." |
| 35–45 s | A screen pulled down Amiga style, two programs at once | "Old habits, today's hardware." |
| 45–55 s | Smart Drop: a picture dropped on Quill turns into the right format | "Every file opens everywhere." |
| 55–65 s | The ten Neo Zen lines scroll by in small type, Dijana nods | "Small system, big calm." |
| 65–75 s | Logo, name, *the calm OS*, the repo address, "concept hardware not needed" note | "Neo Zen: less waiting, more making." |

Rules for the video: the OS part shows only what runs today or is clearly labelled *planned*; no Neo 500/2000/4000 hardware in this video; no Boing Ball image (the name is a word nod only, see [MASCOT.md](MASCOT.md)); music from the Neo theme.

## 4. Neo Anywhere

The Amiga Anywhere idea (Amiga Inc. with Tao Group's intent, about 2001; years **to be checked**) was that one small program file runs on many kinds of processor. AmigaNG keeps a page about it ([amigang.com/amiga-anywhere](https://amigang.com/amiga-anywhere/)). NBPOS already plans two parts of this, so this page only ties them together under one name and adds what is missing:

- **Neo Anywhere programs** (WebAssembly with WASI, one file for x86_64 and ARM, translated once at install): described in [MORPHOS.md](MORPHOS.md), steps 353 and 354.
- **Window to my Neo** and **Neo in a tab** (your own desk in a browser, a live demo desk in WebAssembly): described in [MODERN-OS.md](MODERN-OS.md), step 355.

New here (steps 393 and 394):

- **One name, one badge.** A program that can run on both processors and in a browser gets the *Anywhere* badge in Treasury and in its About window, so users know a game or a school exercise will also work on the Raspberry Pi 5 and in the demo page.
- **Carry your Neo.** A USB stick made with the installer keeps your `ENV:` settings, DreamCatcher notes and Anywhere programs; plugged into another NBPOS computer (Intel or ARM), the same desk opens as a guest session and leaves nothing behind. Inspired by: Amiga Anywhere (2001), Puppy Linux save files (2005), Tails persistent storage (2009).
- **Never someone else's cloud.** Anywhere means *on your machines*: no account, no server of ours, it works with the network cable pulled (same rule as MODERN-OS.md).

## 5. With a smile: Commodore USA and Commodore OS

A small, fair note for the brochure and the classics page. We want the jokes to be kind, true and about promises, not about people.

**What we could confirm (web sources, 29 to 30 November 2026):**

- **Commodore USA** was a small company in Florida, founded in 2010 by Barry Altman, that licensed the Commodore name and sold ordinary PCs in retro-styled cases (a Commodore 64-shaped keyboard PC and others). Source: [Wikipedia: Commodore USA](https://en.wikipedia.org/wiki/Commodore_USA), [C64-Wiki](https://c64-wiki.com/wiki/Commodore_USA).
- In **March 2012** it announced the **Amiga Mini**, a small PC with up to a Core i7, 16 GB and a Blu-ray drive, running **Commodore OS Vision**, a **Linux distribution based on Linux Mint** with a retro look, not AmigaOS. Press at the time called it "lackluster" and "Linux-powered". Sources: [The Register, 22 March 2012](https://www.theregister.com/2012/03/22/commodore_usa_outs_amiga_mini_desktop_pc/), [Slashdot](https://hardware.slashdot.org/story/12/03/22/1241200/amiga-returns-with-lackluster-linux-powered-mini-pc), [Wikipedia: Commodore OS](https://wikipedia.com/wiki/Commodore_OS), [Lunduke: Remembering the Linux-based Commodore OS](https://lunduke.substack.com/p/remembering-the-linux-based-commodore).
- Barry Altman died at the end of 2012 and the company stopped soon after (amiga-news.de, January 2013). Whether any Amiga Mini reached buyers in numbers is **to be checked**; the [anticusa blog](https://anticusa.wordpress.com/amiga-mini-is-dead-already-as-well-as-cos-is-non-compatibile-to-many-standard-x64-machines/) wrote that the Amiga Mini was "dead already" and that Commodore OS did not run on many standard x64 machines (the blog's view, not tested by us).

**Tone rule:** no jokes about Barry Altman or anyone personally; he has died, and many people at the time simply loved the old name. The joke is about the gap between the poster and the product, which is a lesson we keep for ourselves too.

**Slogans that pass the rule (EN):**

- *Not a reskin. A rethink.* Every window in NBPOS is drawn by Neo Kit; the Linux box is a guest, not a coat of paint.
- *We announce what we ship.* Every feature in the docs carries [done], [1.0] or "concept"; the ISO is there to try today.
- *The heritage is in the habits, not in the logo.*
- *An Amiga feeling you can actually download.*
- *No sticker-deep nostalgia.*

**Our own lesson** (said openly in the brochure): NBPOS is 0.84% of its estimate, runs in QEMU and on one real Threadripper, and its ARM branch is untested on real boards. Because we joke about over-promising, we must not do it: the comparison page ([COMPARISON.md](COMPARISON.md)) says plainly what is only a plan.

## 6. Roadmap steps

| Step | What | Estimate |
| --- | --- | --- |
| 390 | **Neo Zen in the system:** the ten lines as rotating tips on the splash screen and in Dijana's *Did you know?*, a *Neo Zen* page in Help, the line under About; SR and EN **First part coded (17 December 2026), REAL-PC-TEST 4by.** | 0.3 person-months |
| 391 | **Zen checks for developers:** `scripts/zen-check` reports base image size, start-to-desk time in QEMU and memory at the desk, and fails CI when a change grows them by more than a set limit **First part coded (17 December 2026), REAL-PC-TEST 4by.** | 0.5 person-months |
| 392 | **Neo Zen video and demo page:** the script in section 3 rendered at the next milestone, plus a small HTML page "Neo Zen" with the ten lines and the live boot timer (SR and EN) | 0.4 person-months |
| 393 | **Anywhere badge** in Treasury and About, test that a badged program runs on x86_64, ARM (QEMU) and in the browser | 0.3 person-months |
| 394 | **Carry your Neo:** guest session from a USB stick with `ENV:`, DreamCatcher and Anywhere programs, nothing left on the host | 1 person-month |
| 395 | **Brochure and classics page:** the slogans of section 5, the comparison table, the moniker *the calm OS* | 0.2 person-months |
| 396 | **Comparison chart in promo:** the chart from [COMPARISON.md](COMPARISON.md) (`docs/img/comparison-en.svg`, PNG for print) in the brochure, the classics page and the last slide of the Neo Zen video, always with the line *estimate, not a test*; redrawn when a score changes | 0.1 person-months |

About 2.8 person-months in all, not yet added to the 5,350 person-month estimate. All [1.0]; no new programs.

## 7. Inspired by

- Zen of Amiga, as written by Amiga users (anticusa blog, foss.rs; years to be checked)
- Amiga User Interface Style Guide (Commodore, 1991)
- The Zen of Python (Tim Peters, 2004)
- The Zen of Palm (Palm, 2003)
- Amiga Anywhere (Amiga Inc. and Tao Group, 2001)
- Puppy Linux save files (2005), Tails persistent storage (2009)
