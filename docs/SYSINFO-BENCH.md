# Neo SysInfo: BENCH grows up

**English** · [Srpski](SYSINFO-BENCH.sr.md) · Plan, 30 November 2026 · **LOW priority** (after the ISO test and QL/ICE Look)

*Plan page; steps 419 to 421 are coded (4 December 2026), 422 to 424 to come ([lite]).*

Today `BENCH` in Neo DOS runs ten mixed memory tests and gives one "Neo memory score" (PR #138). The owner wants it to become what SysInfo was on the Amiga: numbers you can **compare**, words that make you **smile**, and a **nice window**.

Inspired by: SysInfo by Nic Wilson (Amiga, 1990s; Dhrystones, MIPS, bars against A600/A1200/A3000/A4000), AIBB (Amiga, 1990s), sysbench (Linux, 2004), Geekbench browser (2007).

## What it will do

| Part | What | Why |
| --- | --- | --- |
| Reference machines | Every result is set against a few fixed references: QEMU (the CI machine), Raspberry Pi 5, an AMD Zen 2 PC (the owner's Threadripper 3945WX), an Intel 10th-gen laptop | "2.4x a Pi 5" says more than "4123 MB/s" |
| Descriptive and numeric | Each test: the number, the relative speed (reference = 1.0) and a word ("snail", "brisk", "rocket") ; at the end one **average mark** (geometric mean of the relative speeds) | Readable by a child, exact for a pro |
| Funny descriptions | A line per result band, as SysInfo did, in SR and EN; a Serbian/Yugo touch (e.g. "brže od Fiće nizbrdo", "kao Galaksija na steroidima") | Fun is part of the leitmotiv |
| Nice window | *Neo SysInfo* window: processor, memory, volumes, and horizontal bar charts against the references (this PC highlighted), in the current look (ICE, Workbench, …) | The Amiga SysInfo look the owner remembers |
| Anonymous sharing | `BENCH SAVE` writes a small text file (no names, no serials, no IP): processor model, cores/threads, RAM size, OS build, results. People can send it freely; a public list in the repo can grow from them | Comparable data without privacy cost |
| Standard part | Later: a fixed subset in the manner of sysbench (CPU primes, memory, threads, file I/O) so numbers line up with what Linux users know | Credibility outside our own world |

## Coding steps and estimate

| Step | What | Estimate |
| --- | --- | --- |
| 419 | CPU tests beside memory: an integer loop in the manner of Dhrystone, a float test, a multi-core run on every processor (the SMP jobs) | 0.4 person-months |
| 420 | Reference table in the OS (QEMU, Pi 5, Zen 2, Intel 10th gen), relative speed per test, average mark (geometric mean), result bands with funny SR/EN lines | 0.3 person-months |
| 421 | `BENCH SAVE`: anonymous result file on RAM:/DH0:; format documented; a `bench-results/` folder in the public repo with a how-to | 0.2 person-months |
| 422 | *Neo SysInfo* window: system facts and bar charts against the references, follows the current look | 0.6 person-months |
| 423 | sysbench-style standard part (CPU primes, memory, threads, file I/O on RAM:/RAD:) | 0.5 person-months |
| 424 | Docs SR+EN, Help page, demo HTML page; video only at a milestone | 0.2 person-months |

Total about **2.2 person-months**. Next free step after this: 425.

## Coded (4 December 2026): steps 419, 420 and 421

| Step | Done now |
| --- | --- |
| 419 | `BENCH` runs three processor tests after the ten memory tests: an integer loop in the manner of Dhrystone and a float test on one processor, and the same integer work on every processor at once as kernel jobs (hardware call 13, `cores=N one=X all=Y`). Float is software until the FPU profile (steps 496 to 503), and the line says so |
| 420 | Reference table in Neo DOS: QEMU (measured on the CI machine), Raspberry Pi 5, AMD Zen 2 (TR 3945WX), Intel 10th gen laptop (**estimates** until testers send results). Each line shows the number, the speed against a Pi 5 (1.0x) and a word (snail, tortoise, brisk, quick, rocket); at the end the **Neo mark**, the geometric mean of all 13 tests against each reference, and a verdict line in SR or EN (*Brže od Fiće nizbrdo*, *Kao Galaksija na steroidima*) |
| 421 | `BENCH SAVE` writes `bench-result.txt` to DH0: (RAM: when DH0: is read-only): build, processor model, cores, threads, memory, the 13 results, the mark; no names, serials or addresses. The public repo gets `bench-results/` with a how-to in SR and EN and the first file (QEMU, 4 processors) |

Next: 422 the *Neo SysInfo* window, 423 the sysbench-style part, 424 Help page and demo.

## Coded (4 December 2026): step 422

| Part | Done now |
| --- | --- |
| Window | *Neo SysInfo* opens by itself when `BENCH` ends (Dijana: "BENCH is done: Neo SysInfo."); it is a page of the Welcome window, so it follows the current look (Silver, ICE, Grey Office, Srbija) |
| Facts | The processor model and the machine line (cores, threads, RAM) from the system |
| Bars | *This PC* in the accent colour, then QEMU (CI), Raspberry Pi 5, AMD Zen 2 and Intel 10th gen, all in Pi 5 units (Pi 5 = 1.0x), each with its number |
| Menu | Neo › *Neo SysInfo* in the menu bar at the top shows the last results; before any BENCH it types `BENCH` into Neo DOS, and the window opens when it ends |
| Language | Labels in one language (SR or EN), also in the two-language mode |

Memory and volumes in the window, and a close look per theme, come with 424. Next: 423 the sysbench-style part.
