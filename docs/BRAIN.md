# The Brain and DreamCatcher as a personal helper

**English** · [Srpski](BRAIN.sr.md) · Adopted 16 December 2026 (owner: *"Excellent, build it into the OS"*). Docs only, nothing is coded. Steps 816 to 831 are in [ROADMAP-1.0.md](ROADMAP-1.0.md). Motto: **"Learns with you, not for you."**

> **Coded on 31 December 2026 (step 1428):** the first help without a model: `ASSIST <file>`, F8 in Quill and `ASSIST NOTES` (key sentences picked from the text, dates and deadlines, related files, the next step). Rules only; nothing leaves the computer.

## 0. Short answer: what is possible

| Question | Answer | When |
|---|---|---|
| (a) A "brain" process that remembers and helps, answers "Neo, do…", by voice and through Dijana | **Yes.** Two layers: *Memory* (no AI model, runs on every PC) and *Speech* (Neo assistant, open offline model, steps 668-672) | Memory 1.1, speech 1.2 |
| (b) DreamCatcher works with other programs and shows the steps down to the click | **Yes.** Through program ports (Lux, step 670), Neo Plumber and the Task object; three modes: *Show me*, *Do it with me*, *Do it after I confirm* | 1.1 |
| (c) Conversation and versioned results, without paid AI and without brain rot | **Yes.** Conversation beside the board; every result is a *Worksheet* (a versioned node) on the board. "You first" help ladder | 1.1, free text 1.2 |
| DreamCatcher as the hub and instead of the Notes widget | **Yes** for Notes (1.0); hub yes, but the desk stays | 1.0 and 1.1 |
| "Brain state" as a portable, protected backup | **Yes.** Encrypted `.neobrain` file, key only with you | 1.1 |
| Two-way sync with Android, iOS, Windows, Linux, macOS | **Yes, through open protocols** (CalDAV/CardDAV, Syncthing, KDE Connect), no cloud of ours | 1.1 |
| NeoGenie: task to Neo BASIC, wish to step/issue/web app | **Yes.** Basic part without a model (map to BASIC exists, step 517), free text with a model | 1.1 and 1.2 |
| IFF objects, 3D view, links like atoms | **Yes, done carefully:** IFF as the container for Neo's own formats plus Amiga file import; an "object" = file + datatype + links in the index, not converting every file | 1.1, 3D part 1.2 |
| newton.library | **Yes.** Small physics (Rapier, Rust, Apache/MIT): force layout for maps, soft icon motion, games | 1.1 |

**Name:** the public name is **Brain** (SR *Mozak*).

## 1. The Brain: what it is and what it is not

The Brain is **not** a chatbot. It is a local service that remembers and connects:

| Layer | What it does | Needs an AI model | Where it lives |
|---|---|---|---|
| **Memory** | Graph of facts and links: projects, people, files, habits (when you work, which programs you use together), your vocabulary and skill level per subject | No | `BRAIN:` (assign to `ENVARC:brain/`), `neo-brain.library` |
| **Rules** | "When you do X, offer Y" (once, quietly); suggestions from habits, never starts anything by itself | No | same; rules are text you can read and edit |
| **Speech** | Understands free text and voice, writes explanations | Yes, only the Neo assistant (668-672), off until you turn it on | `LIBS:models/` |

- **"Neo, do …"**: without a model it uses an intent grammar in Serbian and English ("Neo, send this photo to Marko", "Neo, make an expenses table"). With a model it also understands looser sentences. It always shows the **plan** first ("I will do 3 steps: …") and waits for confirmation.
- **Voice**: offline recognition (whisper.cpp, MIT; Serbian works) and offline voice (Piper, MIT; Serbian voice to be checked). The microphone opens only on a key press, never "always listening".
- **Dijana** is the face: speech bubble, sound, expressions. Always clearly a program, no fake feelings.
- **"What I know about you"**: a Settings page where you see, edit and delete everything the Brain remembers. A **Forget this** button on every node.
- **Neo DOS twin**: `BRAIN SHOW`, `BRAIN FORGET <thing>`, `NEO DO "…"`, `NEO PLAN "…"` (plan only, no execution).

**Rule "smart, not autonomous"**: the Brain suggests and never runs ahead of the user. At most one unobtrusive suggestion per hour per program, never a pop-up, never sends anything off the computer by itself. Every change goes into the Caretaker log and can be undone (as in step 670).

## 2. Working with programs: "show me down to the click"

| Mode | What the user sees | Example |
|---|---|---|
| **Show me** | An arrow and a highlighted menu/button, step by step; you click | "How do I shrink a photo?" › NeoPhoto lights up › Image › Size › type 1920 |
| **Do it with me** | The Brain does one step, you confirm the next | Renaming 200 photos by date in Cabinet |
| **Do it** (after the plan) | Plan, one confirmation, the result comes back as a node on the board | "Add up column B and send the result to Quill" |

How: every program exposes a **port** (Lux, ARexx model). DreamCatcher sends a **Task** (the object from proposal 791) to a program; the program returns a result (file, number, text) that lands as a node with a "made from" link. *Show me* reads program menus from Neo Kit, so it also works for third-party programs built on Neo Kit.

## 3. Conversation and worksheets, without dependence

Two things make an assistant useful: a **conversation** that understands context and an **artifact** (a result that lives on its own, has versions and can be continued). In Neo:

- **Conversation** is a panel on the right of the DreamCatcher board (and Neo DOS `NEO`), not a separate program.
- **Worksheet** = a Neo artifact: document, table, Neo BASIC listing, small web page or plan. Each one is a node on the board, with versions (Time Traveller) and a link to the conversation it came from. It opens in its own program (Quill, Abacus, Neo BASIC, Browser).
- **Everything stays in the OS**: no account, no server. With the model off, the conversation works as smart search plus templates (Help, manuals 733-734, your boards).

### Against brain rot: "Learns with you, not for you"

| Mechanism | How it works |
|---|---|
| **You first** | For learning tasks the Brain first asks "What would you try?" |
| **Help ladder** | Hint › Explanation › Example › Solution; each rung is a new button, it never jumps straight to the answer |
| **Reinforce** | What you learned comes back after 1, 3 and 7 days as a short question (Leitner box), only if you want it |
| **No addiction** | No streaks, no loyalty points, no pull-back notifications; you can set a daily limit |
| **By level** | Child: hint at most (profiles from 1.1). Regular user: up to examples. Professional: everything, including *Do it* |
| **Full help where it belongs** | For tasks above your level that you just want done (e.g. network setup) the Brain helps fully, but shows what it did |

**The model is a good chess program**, not an oracle: it plays at your level, shows after the game where you went wrong and why, offers a better line, but does not play for you. The Brain does the same: it analyses, explains, offers, and you decide.

## 4. DreamCatcher as hub and as Notes

- **Notes**: the waiting Notes widget becomes **DreamCatcher Notes**: a tile on the desk = the *Inbox* board. Quick capture Win+D. A note is a node at once and can become a task, part of a map or a document.
- **Hub**: a **Day** view (today: Calendar, open tasks, notes, tiles) as one of the board's views. The desk and programs stay; whoever wants works through tasks and never sees the OS structure, whoever wants to tinker goes down to Neo DOS and the hardware.
- **NeoUX-GUI-SDK**: Brain, Task and Worksheet are Neo Kit classes (Neo BOOPSI, option C), so every program gets them for free.

## 5. Brain state: portable and protected

| What | Proposal |
|---|---|
| Format | `.neobrain`: an IFF-like container (see section 9) with the graph, rules, boards and worksheets |
| Encryption | XChaCha20-Poly1305, key derived from a passphrase with Argon2id; on disk the key is sealed in the TPM + PIN |
| Recovery | A 24-word phrase only you write down (like a BitLocker key, but yours) |
| Moving | Export to a stick or through Syncthing; import on any Neo asks for the passphrase |
| Profiles | Every profile (child, regular, pro) has its own Brain; they cannot see each other. A child's profile has its own, separate Brain. Sharing only with explicit consent, through BBBS, chat or Hive (step 895, section 16) |
| Backup and transfer | Export and import of one profile's Brain with the progress (it continues where it stopped), encrypted with a password you choose, a 3-places password warning at every backup, optional part of a full backup, protected import, under the same consent rule (step 896, section 16) |
| Theft | A stolen file without the passphrase is useless; no copy on the internet |

## 6. Sync with the phone and other systems

**Settings › Sync with my other devices**, everything off until you choose.

| What | Protocol | Android | iPhone | Windows / Linux / macOS |
|---|---|---|---|---|
| Calendar, contacts, tasks | CalDAV / CardDAV; Neo carries a small local server (Radicale, GPL-3) | DAVx5 (free on F-Droid) | built into iOS (Accounts › CalDAV) | Thunderbird; built into macOS |
| Notes, documents, photos | Syncthing (MPL-2.0), device to device | Syncthing-Fork (F-Droid) | only through third-party apps, to be checked | Syncthing |
| Quick exchange, clipboard, SMS, notifications | KDE Connect (step 730) | full app | KDE Connect on the App Store, fewer features | KDE Connect / GSConnect |
| Cable, no network | MTP/PTP (step 729) | yes | photos | / |

**Both directions**: notes are Markdown, calendar ICS, contacts VCF, documents ODT/DOCX. An **Exit package** bundles everything in open formats, so you can carry on *after* Neo too. No lock-in.

### The owner's real case: Nothing Phone 2a › Redmi Turbo 5 Max

| Phase | What Neo does |
|---|---|
| **Now** (Nothing OS on Android) | On the phone: DAVx5, Syncthing-Fork, KDE Connect (you grant permissions on the phone). Neo becomes the "home" of calendar, contacts and notes; photos go to Neo through Syncthing |
| **Moving** | Wizard *Settings › Phone › Move to a new phone*: a checklist, a check that everything is on Neo, then the same three apps on the new phone and pairing; everything comes back by itself |
| **After** (Xiaomi HyperOS) | Same as now. Note: the Redmi Turbo 5 Max is a China model; the Chinese ROM usually has no Google services, so the open route (CalDAV, Syncthing) is useful exactly because it does not need a Google account. Check which ROM you buy |
| **Honest limit** | Neo cannot move WhatsApp/Viber chats or app data; their own backups do that. SMS moves with an open SMS export/import app (to be checked before the step) |

## 7. Libraries and API (Amiga model, Amiga-style names as aliases)

| Library (Neo name) | Owner's name as alias | What it gives | Logical name |
|---|---|---|---|
| `neo-brain.library` | `brain.library` | remember, ask, suggest, forget, "what I know" | `BRAIN:` |
| `neo-dreamlink.library` | `link2dreamcatch.library` | send node/task to a board, receive the result, open a worksheet | / |
| `neo-phonelink.library` | `link2phone.library` | paired phone, send/receive, calendar, SMS | `PHONE:` handler in `DEVS:` |
| `neo-genie.library` | `genie.library` | description › plan › Neo BASIC / step / issue / web app | / |
| `neo-iff.library` | `iffobject.library` | read and write IFF containers (like `iffparse.library`, AmigaOS 2.0, 1990) | / |
| `neo-links.library` | `mindlinks.library` | graph of links between objects (real and possible links) | / |
| (method in `neo-25dgui.library`, proposal 796) | `iff25-3Dobject.library` | how an object draws itself in 2.5D/3D | / |
| `neo-newton.library` | `newton.library` | 2D physics, 3D later | / |

Each has a Neo DOS and Neo BASIC twin and can be called as a **Task** from any program.

Logical names and commands are bilingual (bilingual commands from steps 807 to 815): `BRAIN:` = `MOZAK:`, `BRAIN SHOW` = `MOZAK SHOW`, `NEO DO` = `NEO URADI`.

## 8. NeoGenie

- **Pupil**: "I want a game where a frog jumps over cars" › Genie builds a map in DreamCatcher › *Make a program from this map* (step 517) gives a Neo BASIC skeleton. In learning mode the parts are **blank with a hint** ("here the frog should fall, try GRAVITY"), not a finished program.
- **Developer / user**: a **Wish** node (feature request) with the fields we already use: what, why, where in the menu and start menu, *Inspired by*, Serbian angle, version (1.0/1.1/1.2). Output by choice: a roadmap step draft, a Neo BASIC prototype, a small web app, or the text of a GitHub report (linked to 787-788 upstream and 811 bug report). **It never sends by itself**; you press Send.

## 9. IFF, objects and 3D

- IFF (Electronic Arts and Commodore, 1985, Jerry Morrison) is a container of "chunks" (FORM, ILBM, 8SVX, ANIM, FTXT). A small correction: ILBM had simple ByteRun1 compression, but it was mostly "raw". The idea lives on: RIFF (WAV, AVI) is an IFF descendant and PNG is a chunked format on the same principle.
- **Proposal**: do not convert every file to IFF (we would lose compatibility with the rest of the world). Instead:
  1. **Neo object** = file (in its own format) + datatype class (what it is) + links and description in the index (Search). Every file becomes an "object" without touching the file.
  2. **IFF as the container for our own formats**: DreamCatcher boards, `.neobrain`, icons, worksheet export.
  3. **Amiga file import** through datatypes: ILBM, 8SVX, ANIM, FTXT (small job, nice retro bonus).
- **3D GUI**: a datatype knows what an object is and how it opens, so it also gets a *draw yourself in 2.5D/3D* method. Links from `neo-links.library` are drawn as in the owner's picture: **solid line** = existing link, **dashed and pulsing** = possible link suggested by the Brain. This is the same as proposal 802 (Atoms), so they merge.

## 10. newton.library

| Use | Default |
|---|---|
| Force layout for maps (springs and repulsion, Fruchterman-Reingold 1991): nodes find their own place | on, calm |
| Soft motion: a window or icon "glides" and stops, an icon bounces lightly when dropped | follows effect profiles; *Off* = no physics |
| Kids' Room, games, Neo BASIC commands `GRAVITY`, `BOUNCE` | on |

Rule: physics **never moves your things by itself**; it acts only while you move something or while a map settles. Engine: Rapier (Rust, Apache-2.0), runs on GPU class 0 too.

## 11. Motto and promo

| Motto | Verdict |
|---|---|
| **OS with a human face / OS sa ljudskim licem** | Good, and already the vision. Note: it echoes "socialism with a human face" (Dubček, 1968); recognisable to Yugoslav and Eastern audiences, use it knowingly in promo |
| **Learns with you, not for you / Uči sa tobom, ne umesto tebe** | Adopted as the Brain's motto; states the difference from typical AI most clearly |
| **Grows with you / Raste sa tobom** | Good; covers adding and **removing** features (Treasury, *Give only this* 780) |
| **Made to measure / Po tvojoj meri** | Better English than "fits your size" |
| **Your Brain, your profile. Shared only when you say so. / Tvoj Mozak, tvoj profil. Deli se samo kad ti kažeš.** | Promo line for steps 895 to 897 (18 December 2026), always with the follow-up *"It learns your settings, never rewrites the program." / "Uči tvoja podešavanja, nikad ne prepravlja program."* For the backup (896): *"Take your Brain along. It continues where it stopped." / "Ponesi svoj Mozak. Nastavlja gde je stao."* |

How human the OS should feel: **it behaves like a good teacher** (patient, explains, remembers what you know) and **does not pretend to be a person** (no fake emotions, no "I missed you"). It learns from the person: level, words, habits, all visible on the "What I know about you" page.

Retro and modern references for promo: Apple Guide coach marks (Mac OS 7.5, 1994) for *Show me*; ARexx (1987) for programs working together; Datatypes (AmigaOS 3.0, 1992) and IFF (1985) for objects; TheBrain (1998) and the Obsidian graph (2020) for the map; Anki/SuperMemo for spaced review; a chess coach for the philosophy.

## 12. Serbian angle

- The Brain speaks Serbian, in Latin and Cyrillic, and remembers which script you use.
- **Tesla mode** in the 3D view: "see the machine before you build it" (Tesla said he built machines in his head); a good introduction to 2.5D objects.
- A calendar with Serbian Orthodox and state holidays as ICS, synced to the phone.
- A Genie example library from the Serbian school curriculum (Neo School).

## 13. Steps (816 to 831, adopted 16 December 2026)

789 to 805 are Task and the 3D views ([TASK-3D.md](TASK-3D.md)), 807 to 815 AROS and developer tools.

| Step | What | Version | Estimate | Inspired by |
|---|---|---|---|---|
| 816 | Brain core: memory graph, rules, "What I know about you", Forget; `neo-brain.library`, `BRAIN:`, Neo DOS `BRAIN` | 1.1 | 3 pm | TheBrain (1998); Plan 9 plumber (1992) |
| 817 | "Neo, do": SR/EN intent grammar without a model, plan before execution, confirmation; DOS `NEO DO`, `NEO PLAN` | 1.1 | 2.5 | ARexx (1987); Quicksilver (Mac, 2003) |
| 818 | "Show me how": highlighted menus and buttons step by step, from Help 733-734 | 1.1 | 2 | Apple Guide (1994) |
| 819 | Conversation beside the board + Worksheets (artifacts as nodes, versions) | 1.1 | 3 | Leo outliner (1996); Jupyter notebooks (2014) |
| 820 | "You first" help ladder, spaced review, limits, per profile | 1.1 | 2 | Leitner box (1972); SuperMemo (1987) |
| 821 | DreamCatcher Notes instead of the Notes widget (tile, Inbox, Win+D) | 1.0 | 1.5 | Stickies (Mac, 1994); Google Keep (2013) |
| 822 | Brain state: encrypted `.neobrain`, TPM + PIN, recovery phrase | 1.1 | 1.5 | age (2019); BitLocker recovery (2007) |
| 823 | Sync: local CalDAV/CardDAV (Radicale), Syncthing, Markdown notes, Exit package | 1.1 | 3 | Radicale (2008); Syncthing (2013) |
| 824 | Phone move wizard + `PHONE:` handler + `neo-phonelink.library` (on 729/730) | 1.1 | 2 | Phone Clone / Mi Mover (2010s); KDE Connect (2013) |
| 825 | NeoGenie: task › Neo BASIC with blanks; Wish › step/issue/web app (no model in 1.1, free text in 1.2) | 1.1 + 1.2 | 3 | Logo (1967); GitHub issue templates (2016) |
| 826 | `neo-iff.library` + ILBM, 8SVX, ANIM, FTXT import/export | 1.1 | 1.5 | IFF (1985); iffparse.library (1990) |
| 827 | Neo objects: index + `neo-links.library`, real and possible links in Cabinet and DreamCatcher | 1.1 | 2.5 | Datatypes (1992); BeOS attributes (1996) |
| 828 | Datatype method for 2.5D/3D drawing (depends on 796/799) | 1.2 | 1.5 | Datatypes; File System Navigator (SGI, 1992) |
| 829 | `neo-newton.library` (Rapier): force layout, soft motion, `GRAVITY` in Neo BASIC | 1.1 | 2 | Box2D (2007); Fruchterman-Reingold (1991) |
| 830 | Motto and promo page "Learns with you" SR+EN (video at a milestone) | 1.1 | 0.5 | / |
| 831 | SDK: docs and examples for all libraries, DOS/BASIC twins | 1.1 | 1.5 | AmigaOS RKM manuals (1985-) |

Total about **33.5 pm**: 1.0 = 1.5; 1.1 = about 29; 1.2 = about 3. The size table in ROADMAP-1.0 is updated.

Added on 18 December 2026 (section 16): steps **895 to 897**, all 1.1, **4.5 pm**. With them the Brain block is about **39 pm**: 1.0 = 1.5; 1.1 = about 34.5; 1.2 = about 3.

## 14. Synergy with the 2.5D and 3D views (steps 789 to 805)

The owner asked (16 December 2026): *"Can some of these concepts be applied to our 2.5D and 3D view too? Synergy?"* Yes, and with no new steps: the Brain and the 3D views share **one graph**, so each gets what the other already builds.

| Brain concept | What it gives the 2.5D Room (798) and 3D Space (800) | Link |
|---|---|---|
| One link graph (`neo-links.library`, 827) | The same graph has three views: map (2D, DreamCatcher), Atoms (2.5D, 802), Space (3D, 800). No second data model for 3D | 827 + 802 + 800 |
| Possible links (the Brain suggests) | A dashed, pulsing link in the Room and Space; drag an object onto it and it turns solid (accepted). Nothing joins by itself | 816 + 802 |
| Physics (`neo-newton.library`, 829) | The "magnetic pull" from the owner's picture: a suggested link gently pulls objects while you move them; force layout also works in 3D (Rapier 3D) | 829 + 796/799 |
| A datatype can draw itself (828) | Every file gets its 2.5D face (sprite atlas) and 3D shape with no per-type code; the Room and Space only ask for it | 828 + 796/799 |
| Focus by importance | What you work on today (the Brain knows from Tasks and Calendar) comes forward and sharp, the rest recedes softly: focus + context from the picture | 816 + 791 + 798 |
| "Neo, do" and the "What do you want to do?" bar | **One bar**: 792 is the bar's look, 817 adds the intent grammar, plan and voice. In the Room the bar also takes "this/here" (794 in 1.2) | 792 + 817 + 794 |
| "Show me how" (818) | In the Room Dijana walks to the object or menu you need; in Space a lit path leads to it | 818 + 798/800 |
| Spatial sound (797) | A quiet Brain hint comes from the direction of the object it is about; calm by default | 797 + 816 |
| Worksheets (819) | They stand on a "shelf" in the Room as versioned objects; double-click opens them | 819 + 798 |
| IFF container (826) | A Room or Space scene saves as `FORM NSCN`, so it travels like any Neo file (and inside `.neobrain`) | 826 + 822 |
| Tesla mode | Before building (Neo BASIC, NeoGenie) you see the thing in 3D: "see the machine before you build it" | 825 + 800 |

The rules stay: the desk is 2D by default, the Room runs on GPU class 0, physics never moves your things by itself, and the Brain never rearranges the Room without asking. Neo DOS: `LINKS SHOW <file>` (an object's links), `ROOM FOCUS <topic>` (bring a topic forward).

## 15. Decisions (adopted 16 December 2026, all as proposed)

| # | Decision | Adopted |
|---|---|---|
| D1 | Name | **Brain / Mozak** in docs and in the product |
| D2 | Layers | Memory without a model in 1.1, speech only with the Neo assistant in 1.2 |
| D3 | DreamCatcher as hub | Yes, a *Day* view, but the desk stays |
| D4 | Notes widget | Becomes DreamCatcher Notes in 1.0 (821) |
| D5 | Sync | Open protocols only, no cloud of ours |
| D6 | Motto | "OS with a human face" + "Learns with you, not for you" + "Grows with you / Made to measure" |
| D7 | IFF | Container for our formats + Amiga file import; we do not convert every file |
| D8 | newton.library | Yes, Rapier, never moves your things by itself |
| D9 | Steps | 816 to 831 written in; 789 to 805 were adopted the same day, overlaps (791, 792, 796, 802) are resolved in section 14 |
| D10 | Profile Brain (18 December 2026) | Every 1.1 profile has its own Brain, a child's profile a separate one; sharing only with explicit consent through BBBS, chat or Hive (895) |
| D11 | Backup and transfer (18 December 2026, extended the same day) | Export and import of a profile's Brain, under the same consent rule; the export carries the progress with the user and continues where it stopped, always needs a password the user chooses, and every backup warns to keep the password in 3 places; the Brain is an optional, protected part of a full backup (basics restore without it), can be exported alone, and is imported only through protected import (896, unique feature 35) |
| D12 | Per-program options (18 December 2026) | A Brain entry in a program opens that program's options: what was learned, with undo. The Brain never changes program code; self-modification is **not** planned (897) |

## 16. Profile Brain, backup and per-program options (steps 895 to 897, 18 December 2026)

The owner confirmed (18 December 2026): every user profile of 1.1 gets its own Brain, the Brain can be backed up and moved, and every program gets its own Brain options. Docs only, nothing is coded.

### The rules

- **One profile, one Brain.** Every profile (Kids' Room, regular, Pro; profiles come in 1.1) has its own `.neobrain` (822) with its own key. A **child's profile has its own, separate Brain**: it never mixes with an adult's Brain and holds only what a child's level needs (hints, level per subject, 820).
- **Sharing only with explicit consent.** Nothing goes from one Brain to another by itself. Sharing goes only through **BBBS, chat or Hive**, after a dialog that shows exactly which entries go, to whom, and whether once or always; the receiver also accepts. In Kids' Room an adult confirms as well, the same way as the camera permissions (743). Every share is in the Caretaker log and can be withdrawn.
- **Backup and transfer under the same rule.** A profile's Brain can be exported and imported, whole or in chosen parts; importing into another profile or on another person's computer asks for consent on both sides.
- **The backup carries the progress, not only the library** (owner, 18 December 2026). Besides what the Brain knows, the export keeps what it achieved with you: what it learned about you, your level per subject, the help-ladder rung, open lessons and where it stopped. After import on a new computer or a reinstalled Neo, it **continues where it stopped**. The backup is also the backup of the Brain's **growth** (owner, 18 December 2026): its level, Apprentice → Journeyman → Master, and everything it learned are saved and restored with the Brain, under the same password; it never starts again as an Apprentice.
- **Password required, 3 places, every time.** Because the progress is personal, an export cannot be made without a password the user chooses (the 822 key does not replace it). At every backup Neo shows the same plain warning: *"Keep this password in 3 places (for example on paper, in a password manager, on a second device). Without it nobody can open this backup, not even Neo."* The warning never turns into *Don't show again*.
- **An optional, protected part of the backup** (owner, 18 December 2026). In a full Time Traveller backup the Brain is a separate, password-protected part you can tick or leave out. The system restores its basics without it; with it, the progress comes back too. A **Brain-only export** is enough to continue on another computer. **Protected import**: asks for the password, checks that the file is whole and unchanged, shows what comes in (profile, date, how much progress) and only then writes, with undo.
- **Per-program options.** Clicking the Brain entry inside a program opens **that program's options**: what the Brain learned there, each item with *Undo* and *Forget*, and a switch *Learn in this program*.
- **The Brain never changes program code.** It learns settings, templates, words and suggestions, all stored in the profile and all undoable. **Self-modification is not planned**: no program rewrites itself, no code is generated into the system.

### Steps

| Step | What | Version | Estimate | Inspired by |
|---|---|---|---|---|
| 895 | **Profile Brain**: one `.neobrain` per profile, a child's profile with its own separate Brain; sharing chosen entries only with explicit consent through BBBS, chat or Hive (sender and receiver confirm, an adult too in Kids' Room), log in Caretaker, withdraw at any time; Settings › Brain › Sharing (pull-down Settings › Brain), Neo DOS `BRAIN SHARE` | 1.1 (with profiles) | 1.5 pm | Multiple Users (Apple, Mac OS 9, 1999); Screen Time (Apple, iOS 12, 2018) |
| 896 | **Brain backup and transfer, with the progress** (unique feature 35): export and import of one profile's Brain, whole or chosen parts, to a stick, through Syncthing or to another Neo. The export carries not only the library (what the Brain knows) but **the progress with this user**: what it learned about you, level per subject (820), the rung of the help ladder, open lessons and where it stopped, so after import it **continues where it stopped**. The backup of the Brain is also the backup of **its growth**: its level (Apprentice → Journeyman → Master) and everything it learned are saved and restored together with the Brain, under the same password. The export is always encrypted and **requires a password the user chooses** (no export without one; the 822 key and recovery phrase do not replace it); at **every** backup, not only the first, a warning asks you to **keep the password in 3 places** (for example on paper, in a password manager, on a second device), because without it nobody can open the backup, not even Neo; in a full Time Traveller backup the Brain is an **optional, protected part**: the system restores its basics without it, and with it the progress comes back too; a **Brain-only export** is enough to continue on another computer; **protected import** asks for the password, checks the file is whole and unchanged, and shows what comes in before writing anything; importing into another profile or on another person's computer asks both sides (the consent rule of 895); Settings › Brain › Back up and move, Neo DOS `BRAIN EXPORT` (asks for the password), `BRAIN IMPORT` (protected, asks for the password) | 1.1 | 1 pm (size unchanged, 18 December 2026: encryption reuses 822 and the progress already lives in `.neobrain`; the password dialog and warning are small, risk up to +0.5 pm) | Time Machine (Apple, Mac OS X 10.5, 2007); right to data portability (GDPR article 20, EU, 2016); the 3-2-1 backup rule (Peter Krogh, The DAM Book, 2000s); password-protected export (Bitwarden, 2020s) |
| 897 | **Brain options in every program**: a *Brain…* item in each program's menu (Neo Kit gives it to third-party programs too) opens that program's options: what was learned (settings, templates, words, shortcuts), each with *Undo* and *Forget*, a switch *Learn in this program*; the Brain never changes code; Neo DOS `BRAIN SHOW <program>`, `BRAIN UNDO <program>` | 1.1 | 3 pm (with *Growing with you*) | Workbench ToolTypes (Commodore, Amiga, 1985); Siri Suggestions per app "Learn from this app" (Apple, iOS 12, 2018, to be checked) |

### Growing with you: Apprentice, Journeyman, Master (step 897 with 853, added 18 December 2026)

The owner asked whether the Brain should change itself while it learns, to follow the user's growth and knowledge. The answer, adopted the same day: **yes for its picture of you, never for its code.** No new step; the work is inside 897 (1 pm more, now 3 pm) and uses the Guide levels of 853.

| What grows | How (no AI model, local rules and counts) |
|---|---|
| Level per program | Shortcuts used, Help opened, Undo; *Apprentice → Journeyman → Master* (SR *Šegrt → Kalfa → Majstor*, the old Serbian craft ranks); the Brain **suggests** moving the Guide level (853) and moves it only after you confirm |
| What you already know | A map of learned topics (Help › Learn, Neo School 747): the Brain stops explaining what you know and suggests the next step |
| Suggestions | Accepted ones weigh more, refused ones less, old habits fade over time |
| Control | The *Brain…* page of every program shows the level with *Undo*, *Forget* and the switch *Learn in this program*; Neo DOS `BRAIN LEVEL <program>` |

Lesson taken: the personalised menus of Office 2000 (Microsoft, 1999) moved items without asking and annoyed people, so the Brain only suggests and never moves anything by itself. For 1.2, step **1037** (numbered 23 December 2026): the Neo Assistant (668 to 672) could get a small local adapter trained on your data, off until you turn it on, with *Export* and *Delete*.

Together **5.5 pm**, all 1.1. Serbian angle: the consent dialog and the per-program page in plain Serbian, Latin and Cyrillic; a family on one computer (parents and children) is the first example in Help.

Phone sources: [Redmi Turbo 5 Max (GSMArena)](https://www.gsmarena.com/redmi_turbo_5_max-14453.php), [Syncthing-Fork (F-Droid)](https://f-droid.org/en/packages/com.github.catfriend1.syncthingfork), [KDE Connect for iPhone (App Store)](https://apps.apple.com/us/app/kde-connect/id1580245991).

## 17. Permissions and privacy (18 December 2026)

The owner confirmed (18 December 2026): the Brain holds personal data, so it gets firm privacy rules. These rules apply to every Brain step already planned (816, 822, 895 to 897) and to every future one. No new step number: the rules are carried by 816 (core), 822 (encryption), 896 (export) and 897 (per-program options). Docs only, nothing is coded.

**The Brain never sends data for marketing, advertising or profiling.** Not to us, not to anyone. There is no telemetry from the Brain, no ad ID, no "anonymous statistics". This rule has no switch.

### The rules

| # | Rule | What it means in practice | Inspired by |
|---|---|---|---|
| 1 | **Local only** | The Brain lives only on your computer (`BRAIN:`). No cloud, no account, no server, no sign-in. Sync with your own devices (section 6) is device to device and off until you turn it on | Syncthing (2013); local-first software (Ink & Switch, 2019) |
| 2 | **Permission per program, per thing** | A program does not get "the Brain". It asks for one specific thing (for example *your level in spreadsheets*, *your working hours*, *your words for translation*). A dialog in plain language: **Allow once / While the program is open / Always / Don't allow**. Default is *Don't allow*. In Kids' Room an adult confirms too (as in 743 and 895) | Runtime permissions (Android 6.0, 2015); one-time permissions (Android 11, 2020) |
| 3 | **Summary answers, not raw data** | A program gets an answer, not the records behind it: "level: beginner", not your history; "usually works 9-17", not every login. A program never reads the Brain's graph directly, only through `neo-brain.library` questions | Approximate location (Apple iOS 14, 2020; Android 12, 2021) |
| 4 | **Access log** | Every question is written down: which program asked, what, when and how often, and whether it was allowed. Settings › Brain › Who asked (pull-down Settings › Brain › Who asked), Neo DOS `BRAIN LOG`, Neo BASIC reads the same log. Unusual asking (many questions, at night, from a program you rarely use) is marked | App Privacy Report (Apple iOS 15.2, 2021); Privacy Dashboard (Android 12, 2021) |
| 5 | **Undo and forget** | Every permission can be withdrawn with one click, and every memory can be forgotten (*Forget this*, section 1). **Forget really deletes** (from the graph, from search indexes and, at the next backup, from backups). Before forgetting, Neo offers to **export** what is being deleted, so nothing is lost by mistake. Neo DOS `BRAIN DENY <program>`, `BRAIN FORGET` | Right to erasure (GDPR article 17, EU, 2016); data portability (GDPR article 20) |
| 6 | **Encryption at rest, with your password** | The Brain on disk is always encrypted (822: XChaCha20-Poly1305, Argon2id). The key cannot be opened **without your password**; the TPM may add a second lock and the recovery phrase is the way back, but neither replaces the password. A stolen disk or file is useless | FileVault (Mac OS X 10.3, 2003); LUKS (Linux, 2004) |
| 7 | **Export only with a password** | No export, backup or share leaves the computer unencrypted. Every export asks for a password you choose (896) and warns to keep it in 3 places | Password-protected export (Bitwarden, 2020s) |
| 8 | **Clear label for every program** | Treasury and each program's *Brain…* page (897) show a short label: what the program may ask the Brain, and what it has asked so far | App Privacy labels (Apple, iOS 14.3, 2020) |
| 9 | **No marketing, ever** | Nothing from the Brain is used for ads, offers or profiles, inside or outside Neo. A program that tries to send Brain answers off the computer is stopped and shown in the log | App Tracking Transparency (Apple iOS 14.5, 2021) |

Serbian angle: the dialogs and labels in plain Serbian, Latin and Cyrillic; the rules follow the Serbian *Zakon o zaštiti podataka o ličnosti* (Personal Data Protection Act, 2018, modelled on GDPR), and Help explains them on the example of a family sharing one computer.

Size: the rules fold into 816, 822, 896 and 897. If coding shows that the permission dialog and the access log need more than those steps allow, the estimate is about **+1 to +1.5 pm** in 1.1, to be decided when coded.

## 18. More uses of the Brain (steps 901 to 918, adopted 18 December 2026)

The owner asked (18 December 2026): *"If you have more uses of the Brain, now is the time."* Proposals P1 to P18 were first given without numbers; the owner answered the same day **"Sve" (all)**, so all are adopted as steps 901 to 918 (the *Steps* table below) and written into [ROADMAP-1.0.md](ROADMAP-1.0.md). Every proposal follows the rules of section 17 (local, permission per thing, log, forget) and the motto *"Learns with you, not for you."*

| # | Idea | What it does | Version (proposal) | Why | Inspired by |
|---|---|---|---|---|---|
| P1 | **Resume my project** | Remembers which files, windows and programs belong to a project and opens them together, where you stopped ("Continue: song *Legalize It*") | 1.1 | Uses the snapshots from 697-699 and the Brain graph; saves time every day | Resume (Apple, Mac OS X 10.7, 2011) |
| P2 | **Music studio memory** | In Gramofon/Talas and the mini DAW (885-888) remembers your templates, favourite samples, effect chains and BPM habits; offers "your usual vocal chain" | 1.1 | The owner produces music; it fits the Produkcija programs without a model | Ableton Live templates (2001) |
| P3 | **Skill map per program** | Shows what you already know in each program and offers the next feature to learn, with *Show me* (818) | 1.1 | Learning instead of dependence; uses the level per subject from 820 | Khan Academy mastery (2010s) |
| P4 | **Accessibility memory** | Remembers the font size, contrast, speech speed and pointer size you need, and applies them in every program and on every Neo you move to | 1.1 | Builds on ACCESS (150-154) and on export (896) | Accessibility Wizard (Windows 98, 1998) |
| P5 | **My words: writing and translation** | Remembers your typos, terms and script (Latin/Cyrillic); Quill and the translator use your choices | 1.1 | Translation and writing get better with your own vocabulary, with no model | OmegaT translation memory (2002); AutoCorrect (Word 6.0, 1993) |
| P6 | **Household papers and bills** | Recognises recurring bills in your scans and notes (Infostan, EPS, phone) and reminds you before the due date; reads the IPS QR code | 1.1 | Real everyday help; all local, no bank access | Bill reminders (Microsoft Money, 1990s); IPS QR code (National Bank of Serbia, 2020s) |
| P7 | **Family calendar with slava and birthdays** | One family calendar across profiles (with consent), Orthodox holidays, slava, name days, school schedule | 1.1 | Serbian angle; uses profiles (895) and CalDAV sync (823) | Cozi family organizer (2005) |
| P8 | **What is normal for my PC** | Learns normal boot time, temperatures and disk speed and tells you when something changes ("the disk got slower since Tuesday") | 1.1 | Fits Caretaker and IOSTAT; no personal data at all | Reliability Monitor (Windows Vista, 2007) |
| P9 | **Privacy guard** | Watches the access log (section 17) and warns when a program asks unusually (many questions, at night, after an update) | 1.1 | Makes the privacy rules active, not only written | Little Snitch (macOS, 2003) |
| P10 | **Neo BASIC coach** | Remembers which commands you know and explains errors at your level; offers the next command | 1.1 | All of Neo BASIC is in 1.0; the coach makes it a learning tool for children and adults | Scratch (MIT, 2007) |
| P11 | **Exam and learning planner** | From the school timetable and the date of a test, plans short reviews (Leitner, 820) day by day | 1.1 | Neo School and the camera/education steps (738-747) | Anki (2006) |
| P12 | **Find it the way I remember it** | Search by context: "the document I wrote last week while the Kopaonik photos were open"; free sentences in 1.2 | 1.1 (graph), 1.2 (free text) | The graph already knows when and with what you worked | Lifestreams (Yale, 1996); Spotlight (Mac OS X 10.4, 2005) |
| P13 | **Knowledge links** | Connects your notes with articles in the Knowledge Library (Kiwix, 748-749) and shows "you wrote about this too" | 1.1 | Offline Wikipedia becomes part of your own map | Memex (Vannevar Bush, 1945) |
| P14 | **Simple mode for older users** | Remembers which steps a person repeats and offers a big, calm "my 5 things" screen; repeats guidance patiently | 1.1 | "OS with a human face" for grandparents too | Assistive Access (Apple, iOS 17, 2023) |
| P15 | **Games at your level** | Neo games and chess remember your level and adjust difficulty, and after a game show where it could be better | 1.2 | The chess coach philosophy from section 3, in play | Dynamic difficulty (Resident Evil 4, 2005) |
| P16 | **Voice notes into nodes** | You speak, whisper.cpp writes it down offline, the Brain places it on the board as a note with links | 1.2 | Needs the speech layer (668-672) | whisper.cpp (2022) |
| P17 | **Faces and places in photos** | Groups photos by place (from EXIF, 1.1) and by face (local model, 1.2), only after explicit permission, never shared | 1.1 places, 1.2 faces | Faces are the most sensitive data: only local, off by default | People album (Apple Photos, 2016) |
| P18 | **Digital legacy** | You choose a trusted person who can open your Brain export if something happens to you (sealed, with a waiting period) | 1.2 | Your memory should not be lost, nor opened without your will | Legacy Contact (Apple iOS 15.2, 2021); Inactive Account Manager (Google, 2013) |

Coding order: 909 (P9) and 901 (P1) first, then 902, 904, 905, 908 (P2, P4, P5, P8); the 1.2 steps wait for the speech layer (668-672).

### Steps

| Step | Proposal | Version | Estimate |
|---|---|---|---|
| 901 | P1 | 1.1 | 1.5 pm |
| 902 | P2 | 1.1 | 1.5 pm |
| 903 | P3 | 1.1 | 1 pm |
| 904 | P4 | 1.1 | 1 pm |
| 905 | P5 | 1.1 | 1.5 pm |
| 906 | P6 | 1.1 | 2 pm |
| 907 | P7 | 1.1 | 1.5 pm |
| 908 | P8 | 1.1 | 1 pm |
| 909 | P9 | 1.1 | 1 pm |
| 910 | P10 | 1.1 | 1.5 pm |
| 911 | P11 | 1.1 | 1 pm |
| 912 | P12 | 1.1 + 1.2 | 2.5 pm |
| 913 | P13 | 1.1 | 1 pm |
| 914 | P14 | 1.1 | 1.5 pm |
| 915 | P15 | 1.2 | 1.5 pm |
| 916 | P16 | 1.2 | 1 pm |
| 917 | P17 | 1.1 + 1.2 | 3 pm |
| 918 | P18 | 1.2 | 1.5 pm |

Together **26.5 pm**: 1.1 = **19.5**, 1.2 = **7**. Every step has a pull-down menu item and a Neo DOS command (the DOS / GUI / BASIC rule) and follows the rules of section 17. Descriptions and "Inspired by" are in the table above and in ROADMAP.

Steps (23 December 2026): the personal adapter for the Neo Assistant (the 1.2 idea in section 16) is step **1037** in 1.2, [ROADMAP-1.0.md](ROADMAP-1.0.md).

## 19. Working with Ask Neo and the Knowledge Library (adopted 23 December 2026)

How the Brain and Ask Neo search the offline Knowledge Library first, offer the web only with permission and say plainly when an answer is partial or unsure: [BRAIN-ASKNEO.md](BRAIN-ASKNEO.md). Steps 1159 to 1172, adopted 23 December 2026, in ROADMAP-1.0.
