# Profiles: system users, browser profiles, working together and school

**English** · [Srpski](PROFILES.sr.md) · 1 January 2027

**State: adopted** (the owner, 1 January 2027: *"Adopt, map and close"*, D1 to D4 as recommended). P1 to P15 are steps **1802 to 1816** in [ROADMAP-1.0.md](ROADMAP-1.0.md). Nothing is coded. Every person-month (pm) figure is an estimate.

The owner asked (1 January 2027): *"Add to the roadmap up to 1.0: the browser allows profiles like Firefox (say for two Gmail and similar accounts) but also per the user's general profile. Profiles, that is users, can work together. Develop it into advanced personal use and a separate one for education. Whole OS user profiles carry a backup of their documents, settings and also the browser profiles. In educational use they can be protected by a password, or the teacher unlocks or locks them. Work it out and make a proposal."*

## 1. What already exists

| Where | What | Version today |
| --- | --- | --- |
| 1021 | User profiles (kid, normal, pro), each with its own `ENV:` and documents | 1.1 |
| 1022 | Kids' room as a profile ([KIDS.md](KIDS.md)) | 1.1 |
| 768 | Password or PIN per profile, hidden notifications on the lock screen | 1.0, partly done |
| 704 | Containers in Voyager (work, bank, games) tied to profiles | 1.1 |
| 743, 745 | Camera and microphone Lock per profile, School desk | 1.1 |
| 895 to 897 | Brain per profile, export and import | 1.1 |
| 361 to 365 | Time Traveller backup ([BACKUP.md](BACKUP.md)) | 1.0 |
| 894, 1114, 1115 | Voyager base, import from Firefox and the Chromium family | 1.0 |

**The gap:** Voyager has no profiles of its own, and system profiles only come in 1.1. Without them there is no per-person backup and no school use. So the proposal **moves the core of step 1021 into 1.0** and builds the rest on it.

## 2. Three levels, one rule

| Level | What it separates | Example |
| --- | --- | --- |
| **System profile** (a person) | documents, settings (`ENVARC:`), look, Brain, Keyring, all Voyager profiles | Vojin, Ana, Pupil 7 |
| **Voyager profile** (an account) | cookies, history, bookmarks, passwords, add-ons | "Personal Gmail", "Work Gmail" |
| **Container** (1.1, step 704) | only cookies, in tabs of the same profile | the bank in one tab |

**Rule:** everything that belongs to a person lives under one root, `HOME:` (on disk `DH0:Users/<name>/`). Backup, moving and locking work on that one root, so they cannot forget a part (such as the Voyager profiles).

## 3. Proposed steps

### A. System profiles in 1.0

| Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | Version | About |
| --- | --- | --- | --- | --- | --- |
| **1021** (moves) | The profile core goes into 1.0: kinds **Personal**, **Pro**, **Kid**, **Pupil**, **Teacher**; each with its own `HOME:`, `ENV:` and documents | — | Amiga MultiUser (1990s), Mac OS 9 Multiple Users (1999) | 1.1 → **1.0** | 5 pm (existing) |
| **1802** | **Log-in screen and fast user switching**: Dijana holds a card with the profile's picture and colour, *Guest* leaves no trace, switching without logging off (Win+Shift+U), the other user's programs sleep | `USER SWITCH Ana`, `WHOAMI` / Neo menu › *Switch user* / `USER$` | Windows XP fast user switching (2001) | 1.0 | 1.5 pm |

### B. Voyager profiles

| Step | What | DOS / GUI / BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **1803** | **Profiles in Voyager** as in Firefox: several accounts of one person (two Gmails, work and personal), each with its own cookies, history, bookmarks, passwords (its own Keyring section) and add-ons; the profile's colour and badge on the window and on its Bar button; *Open link in profile…*; *always open this site in profile X* | `VOYAGER PROFILE NEW "Work"`, `VOYAGER OPEN url PROFILE Work` / Voyager › Profiles / `BROWSE url, "Work"` | Firefox Profile Manager (Mozilla, 2004) and the new profile switcher (2025); Chrome profiles (Google, 2011) | 1.0 | 2 pm |
| **1804** | **Voyager follows the system profile**: each user gets a default Voyager profile by itself; Voyager profiles are folders in `HOME:Voyager/`, so another user cannot see them; private and Guest windows keep nothing | `VOYAGER PROFILES` / — | Chrome Guest mode (Google, 2014) | 1.0 | 0.75 pm |
| **1805** | **Import into a chosen profile**: the import of 1114/1115 asks *into which profile*; each Firefox profile becomes one Voyager profile (also from the Windows partition through 344) | `VOYAGER IMPORT FIREFOX PROFILE Work` / Import › *into profile* | Firefox Import Wizard (Mozilla) | 1.0 | 0.25 pm |

### C. Profiles (users) working together

| Step | What | DOS / GUI / BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **1806** | **Shared and "Send to profile…"**: a *Shared* drawer for all users of this computer; share one folder with one profile (read, or read and write), always with consent and shown in Caretaker; right-click › *Send to profile…* puts a file or bookmark into their *Received*; a shared bookmarks folder between profiles | `SHARE Project WITH Ana RW`, `SEND file TO Ana` / right-click / `SHARE` | Mac OS X Public and Drop Box (Apple, 2001) | 1.0 | 1.5 pm |
| **1807** | **Work together**: a shared project folder for two or more profiles, a lock per file (*Ana is editing*), every change in Time Traveller with who made it, *bring back Ana's version* | `PROJECT NEW House WITH Ana,Marko` / Drawer › *Work together* | Amiga MultiUser groups (1990s), Git (2005) as history | 1.0 | 1 pm |
| **1816** | **Live editing** in Quill and DreamCatcher for two users (same PC or LAN), a cursor in the profile's colour | `QUILL file SHARED` | Etherpad (2008), SubEthaEdit (2003) | 1.1 | 3 pm |

### D. Advanced personal use

| Step | What | DOS / GUI / BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **1808** | **Personal profile for advanced users**: encrypted `HOME:` (key from the password, optionally sealed in the TPM with a PIN), auto-lock, **two faces of one person** (*Work* and *Home*) with their own desk, Voyager profiles and notifications, switched in one click without logging off; *Focus* (1185) can follow the face | `USER FACE Work`, `HOME LOCK` / Bar › face / — | macOS Focus filters (Apple, 2022), Android Work profile (Google, 2014) | 1.0 | 1.5 pm |

### E. Backup of the whole profile

| Step | What | DOS / GUI / BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **1809** | **Time Traveller per profile**: one backup carries **documents, settings (`ENVARC:`), look, Keyring, all Voyager profiles** (bookmarks, history, passwords encrypted, cookies only if ticked) and the Brain (896); a schedule per profile; restore the whole profile or one part with a preview (*only the Voyager profile "Work"*) | `BACKUP PROFILE Vojin TO USB0:`, `RESTORE PROFILE … ONLY VOYAGER` / Time Traveller › *My profile* | Time Machine (Apple, 2007), Firefox Sync (Mozilla, 2007) | 1.0 | 1.5 pm |
| **1810** | **Move a profile**: export one profile into an encrypted `.neoprofile` file on a stick or over the LAN and import it on another Neo PC, asking for the name and whether to merge | `PROFILE EXPORT`, `PROFILE IMPORT` / Prefs › Users | Windows Easy Transfer (Microsoft, 2007) | 1.0 | 0.75 pm |

### F. Education

| Step | What | DOS / GUI / BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **1811** | **Teacher and class**: the *Teacher* profile creates pupil profiles in a group (a list of names or a CSV, Cyrillic too), prints log-in cards, groups by class (*7-2*), deletes them at the end of the year after the portfolio is exported | `CLASS NEW 7-2 FROM list.csv` / Prefs › Users › *Class* | Edubuntu (2005), Apple Classroom (2016) | 1.0 | 1 pm |
| **1812** | **Lock and unlock**: a pupil profile is protected by a password, PIN or picture password (for the little ones); the teacher can **lock** it (whole, or only programs, or *Test mode*: allowed programs and sites), **unlock** it and **reset the password**; the pupil always sees the padlock and the reason (*locked by the teacher until 11:45*) | `CLASS LOCK 7-2 EXAM`, `USER UNLOCK Ana` / Teacher › *Lock* | Safe Exam Browser (ETH Zürich, 2010s), ChromeOS school management (Google, 2012) | 1.0 | 1.5 pm |
| **1813** | **Voyager for school**: a pupil's Voyager profile with safe search (Mojeek and DuckDuckGo with the strict filter), an allowed-sites list set by the teacher, no saved passwords; the teacher sees the history only if that rule is shown on the log-in screen | `VOYAGER SCHOOL ALLOW site` / Teacher › *Voyager* | Kiwix and Kolibri as the offline source (748/749) | 1.0 | 1 pm |
| **1814** | **Hand in and hand back**: the pupil right-clicks *Hand in to teacher*, the file goes to the teacher's *Handed in/7-2/Ana/*, the teacher hands it back with a comment; the teacher sees only what was handed in, never private folders | `HANDIN file`, `HANDBACK` / right-click | Google Classroom hand-in (2014), Moodle assignments (2002) | 1.0 | 0.75 pm |
| **1815** | **Classroom over the LAN**: the teacher sees the room's screens, locks all in one click, sends a file, collects work, shows their own screen to everyone; ties into the School desk of 745 | `CLASS VIEW`, `CLASS SHOW` | Veyon (FLOSS, 2017, formerly iTALC 2004), Epoptes (FLOSS, 2011) | 1.1 | 3 pm |

## 4. Sums (estimate)

| Version | Steps | About |
| --- | --- | --- |
| 1.0 | 1021 moved (5), 1802 to 1814 | **+20 pm** (15 new + 5 moved) |
| 1.1 | 1815, 1816, minus 1021 | **+1 pm** (6 new − 5) |

**Order:** after the current coding order (Quill, Hi Fi). First 1021 and 1804 (the `HOME:` root), then 1803, 1809, 1802, then working together and school.

## 5. For the end user and for customisation (the owner's rule)

| Easy on top | Power underneath |
| --- | --- |
| The profile's picture and colour, Dijana in the profile's colour on the log-in screen | every profile is a folder, every setting a file in `ENVARC:` |
| Voyager asks *which profile* only the first time for a site | the *site → profile* rules as an editable list |
| Time Traveller *My profile* in one button | choice of parts, encryption, schedule, `BACKUP PROFILE` in scripts |
| Teacher: three buttons *Lock · Unlock · Test mode* | groups, CSV, site rules, Neo DOS `CLASS` |

## 6. Serbian angle

- User names with č, ć, š, ž, đ and in Cyrillic, in paths and on the log-in screen (Неша, Đorđe).
- Class lists the Serbian school way (*7-2*, form teacher), imported from a plain Excel/CSV list.
- An optional bookmark set for schools (Moja škola, RTS Planeta; addresses to be checked before they are written in).
- Pupils' data protected under Serbia's Law on Personal Data Protection (2018): all local, no cloud, the pupil sees what the teacher can see.

## 7. Decisions for the owner

| # | Question | Recommendation |
| --- | --- | --- |
| D1 | The profile core (1021) in 1.0? | Yes, without it there is no per-person backup and no school use |
| D2 | Classroom over the LAN (1815) in 1.0 or 1.1? | 1.1; in 1.0 the teacher works on the same computer and through *Hand in* |
| D3 | What does the teacher see? | Only *Handed in* and Voyager history if the rule is shown; never private folders |
| D4 | Voyager cookies in the backup? | Off by default (you sign in again after a restore); encrypted passwords yes |
