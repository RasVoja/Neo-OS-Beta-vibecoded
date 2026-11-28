# Tasks and temperature: what runs, and how warm it is

**English** · [Srpski](TASKS.sr.md) · Plan, 28 November 2026.

Two small decisions that make the system easier to understand: a running program is called a **task**, and the Bar shows the **temperature** of the processor and the graphics card quietly next to the clock. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

## A running program is a task

In NBPOS a program that is running, or a system service running in the background, is a **task** (SR: *zadatak*). The word *process* stays only in technical text about the kernel and the Linux box, where it means a POSIX process.

- **Caretaker** (SR: *Domar*), the system monitor, lists **tasks**: name, icon, what the task is based on, processor and memory use, network use (from Lock) and the screen it is on. Close, pause and *Why is this running?* work on a task.
- **Neo DOS** gets `TASKS` (a list with numbers) and `BREAK n` (ask task *n* to stop, then stop it), as on the Amiga. `STATUS` stays as another name for `TASKS`, for Amiga habits.
- **Meter** (the tile), **Lock** and **Help** use the same word.
- One running program can have several tasks (the program and its helpers); Caretaker groups them under the program so that nobody sees a list of forty strange names.

**Why "task":** it is the word AmigaOS used from 1985 for everything the Exec kernel ran (`Exec` tasks, the `STATUS` and `BREAK` commands), it is a plain everyday word in both languages, and it is what Windows users already know from the *Task Manager*. Inspired by: AmigaOS Exec (Amiga, 1985), Windows Task Manager (Windows NT 4.0, 1996).

**Two other uses of the word are kept apart:**
- The Lisa-style *task workspaces* in the specification (all documents of one job together) are now called **Projects** (SR: *Projekti*), so that "task" means only a running program in system screens.
- A to-do in DreamCatcher or an assignment in SchoolDesk stays a to-do or an assignment card; the context makes it clear, and system screens never mix the two.

## Temperature on the Bar [lite]

A small indicator next to the clock on the Bar: a thermometer and one number, for example **54°**, the warmer of the processor and the graphics card.

- **Quiet by default:** grey when all is normal, amber when the processor or graphics card is close to its own limit, red when it is at the limit. No sound and no pop-up, unless a part reaches the point where the hardware would slow down or switch off; then one notification says what is hot and which task uses the most power.
- **Hover** shows processor, graphics card and the fastest fan, each with its own limit, in Celsius or Fahrenheit by the system setting.
- **Click** opens Caretaker on its *Temperature* page: a graph of the last hour for every sensor, and the tasks that used the most processor and graphics time in that hour.
- **Dijana** fans herself with her ear when it is warm (only when the Calm level allows animation, never in reduced motion).
- **On or off:** on in the Pro mode, off in the Easy mode, one switch in Settings › Bar. On a laptop it can show the battery's temperature too.

**Where the numbers come from:**
- In the Linux box (first): the Linux `hwmon` and thermal-zone drivers. On the reference test PC (AMD Ryzen Threadripper PRO 3945WX, Zen 2) the processor is read through `k10temp` (Tctl and every CCD); the Intel Arc B580 through the `xe` driver's `hwmon` sensors on newer kernels; NVIDIA and AMD cards through their drivers; a Raspberry Pi 5 through its `cpu-thermal` zone; Intel processors through `coretemp`.
- In the Fortress (later): ACPI thermal zones and the processor's own registers, read by a small sensor service, only when the hardware has them.
- A computer without sensors (some virtual machines) simply shows no indicator.

**Inspired by:** BeOS Deskbar (BeOS, 1998), where small "replicants" next to the clock showed system state and opened their program on a click; RISC OS iconbar (RISC OS, 1987), where every status icon at the bottom of the screen is also its program's door. Closest existing things: the GNOME and KDE sensor applets, and third-party tools on Windows and macOS (HWiNFO, iStat Menus). NBPOS builds it in, keeps it quiet, and ties it to the tasks that cause the heat.

## Demo and video

One demo for tasks, temperature and Map: `docs/html/en/demo/neo-tasks-map.html` (SR: `docs/html/sr/demo/neo-zadaci-mapa.html`), and a 0:40 video recorded from it, `docs/video/en/NBPOS-tasks-map-en.mp4` (SR: `docs/video/sr/NBPOS-zadaci-mapa-sr.mp4`), marked "plan, not yet coded".

## Coding steps and estimate

After step 205 ([WRITE-SEND-TALK.md](WRITE-SEND-TALK.md)):

| Step | Work |
| --- | --- |
| 206 | The word *task* in the Fortress and Neo DOS: `TASKS` (and `STATUS`), `BREAK n`; programs listed with their number, name and state |
| 207 | Caretaker: tasks grouped by program, processor and memory per task, close, pause, *Why is this running?* |
| 208 | Sensor service: `hwmon` and thermal zones in the Linux box, then ACPI thermal zones in the Fortress; one list of sensors with their limits |
| 209 | The Bar indicator: number, colours, hover, click to Caretaker's *Temperature* page with the hour graph; Dijana fans herself; the Easy/Pro switch |

About **4 person-months**: tasks in Neo DOS and the Fortress 0.5, Caretaker 2, sensor service 1, Bar indicator 0.5. Each step with a boot test or a screenshot test, like the desk steps. Rename of the Lisa-style workspaces to Projects is in the documentation now.

See also [FEATURES.md](FEATURES.md), [BEOS-HAIKU.md](BEOS-HAIKU.md), [RISC-OS.md](RISC-OS.md), [APP-NAMES.md](APP-NAMES.md).
