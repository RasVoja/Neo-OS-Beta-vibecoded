# What else Neo takes from NixOS: packages by group, a Treasury shelf, generations (steps 878 to 884)

The owner asked (17 December 2026): *"What else can we take from NixOS? For example a clear installer by kinds of packages, by bigger packs (programs, games, classroom...), a selective install with easy adding later, like on Steam, one click."* He adopted all seven proposals on the card the same day (*"Yes, all (N1-N7)"*). Documentation only, nothing is coded. Serbian: [NIXOS.sr.md](NIXOS.sr.md).

## What NixOS is

NixOS is a Linux distribution built on the Nix package manager: the whole system (packages, services, users, settings) is written in configuration files; every package lives apart in `/nix/store` under a name made from its exact dependencies, so an update never overwrites an old version; every rebuild is a new **generation** you can pick from the boot menu; and the same file builds the same system on another PC.

## What Neo already has (not repeated here)

| What | Where |
| --- | --- |
| **Neo Recipe**: your whole Neo as one readable text file, `RECIPE SAVE` / `RECIPE APPLY`, NixOS already credited | step 358, [MODERN-OS.md](MODERN-OS.md) (29 November 2026) |
| Ten versions of every saved setting (the generations idea for settings) | 277, 278 (coded) |
| Renewal: signed A/B system, *Go back* in one click | 279, 280 |
| Boot menu: previous system, *last time it worked*; First Aid ladder | 234, 504 to 507 |
| **Neo Starter Pack**: packs from Treasury at the first start (School, Office, Creative, Retro, Develop) | 244 ([ADVANCED.md](ADVANCED.md), X11) |
| *Give only this*, publishers and versions in Treasury | 780, 785 |
| Arcade keeps the previous emulator for a one-click return | [GAMES.md](GAMES.md) |

## The new steps

| Step | What | Version | About |
| --- | --- | --- | --- |
| 878 | **Installer screen *What to install***: groups Basics, Office, Classroom, Creative, Games, Retro and Arcade, Music, Develop, each with its size and a short sentence; three choices *Small*, *Everything*, *My choice*. The same groups as the Starter Pack (244), so the first start only asks what the installer did not. Neo DOS `INSTALL GROUPS`, `INSTALL DO … GROUPS=office,classroom` | 1.0 | 1 pm |
| 879 | **Treasury as a shelf**: the groups are shelves with covers, every program and pack shows *Installed* or *Add*; *Add* and *Remove* in one click, downloads in the background with the progress bar of the current look; *Remove* leaves nothing behind (the program is one bundle folder); **packs without the internet** from a USB stick or the ISO (`TREASURY ADD FROM USB0:`) | 1.0 | 2 pm |
| 880 | **Generations of programs**: every change in Treasury writes a new numbered generation (list of programs and versions, kept in a content store where equal files are kept once); *Restart › Start the previous generation* and the same item in the boot menu; *Remove old generations* frees the space. The system `SYS:` stays A/B as before. Neo DOS `GEN LIST`, `GEN BACK`, `GEN CLEAN` | 1.1 | 3 pm |
| 881 | **The Recipe as a live file in `ENV:`** (`ENV:Neo.recipe`): edit the text, Neo shows the plan in sentences (what is added, removed, changed), *Apply* makes a new generation. **Classroom recipe**: a teacher prepares one recipe on a USB stick and sets up 30 PCs the same way, with no network | 1.1 | 1.5 pm |
| 882 | **Two versions of one program side by side** (the old and the new GIMP), each with its own menu entry while both are kept; *Back to the previous version* per program in Treasury | 1.1 | 1 pm |
| 883 | **Try it**: run a program from Treasury without installing it; it gets no menu entry and is gone after a restart (lives in `TEMP:`). Neo DOS `TRY gimp` (SR `PROBAJ`) | 1.1 | 1 pm |
| 884 | **System state** in the System map (779): the current generation, what differs from the Recipe (a program added by hand, a setting changed) with *Write into the Recipe* or *Put back* | 1.1 | 0.5 pm |
| | **Steps 878 to 884** | | **10 pm**: 1.0 = 3, 1.1 = 7 |

All steps go into programs Neo already has (Installer, Treasury, Restart, boot menu, Neo DOS, System map). Each one gets a Start menu place and a pull-down item: Treasury › *Shelves*, Neo menu › *Restart* › *Previous generation*, Treasury › *Try it*.

## Neo Zen: what we do not take

| NixOS | Neo |
| --- | --- |
| The Nix language | the Recipe is plain lines in Serbian or English; a child clicks *Add*, a professional opens the text |
| Paths with hashes (`/nix/store/…`) | stay hidden; the user sees names and versions |
| Flakes, channels, overlays | one Treasury, signed, with a plan in sentences |
| Building from source on your PC | Neo build servers build and sign, the PC only downloads |
| An account or a cloud | never; everything works offline, no AI |

## Serbian angle

The **Classroom** group follows the primary school informatics curriculum (grades 5 to 8); a classroom recipe on a USB stick suits schools with slow internet; group and package names in Cyrillic and Latin; the Retro shelf has the Galaksija.

*Inspired by: Nix (Eelco Dolstra, 2003), NixOS (Eelco Dolstra, 2003/2006), Steam library (Valve, 2003), Fedora Silverblue (Fedora, 2018), MorphOS Chrysalis pack, `nix-shell` and `nix run` (Nix, 2000s; for Try it).*
