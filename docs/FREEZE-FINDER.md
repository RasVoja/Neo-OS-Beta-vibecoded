# Freeze finder (S-184)

*Serbian: [FREEZE-FINDER.sr.md](FREEZE-FINDER.sr.md)*

The S-184 test on the Threadripper PC: "the system still freezes after a while, how do we find the cause?" A freeze leaves nothing behind: the screen stops, the mouse often too, and the only way out is Reset. So Neo now watches for the two kinds of freeze itself and **names the place in the code** before it is too late.

| What freezes | What you see | Who notices | What it writes down |
| --- | --- | --- | --- |
| The whole PC, the mouse too | A red box at the top of the screen: "FREEZE: a kernel lock is never let go" | The processor that waits for a kernel lock for a few seconds (real waits are microseconds) | Where it waits and where the lock was taken: file and line of the kernel (`Waits at:` and `Taken at:`), uptime, processor |
| The desk stops drawing, the mouse may still move | A red box: "FREEZE: the desk has not drawn for 10 seconds" | The kernel's timer: the desk beats once a second, ten seconds without a beat | Whether the desk was waiting or busy, the three busiest tasks in those seconds with their share of the processor, free memory, uptime |

## The desk comes back by itself (step 1638)

| What happens | What Neo does | What you see |
| --- | --- | --- |
| The desk ends (an error in it) | Its keeper starts it again in less than a second | The screen blinks, the windows are there again, Dijana and Neo DOS say that it happened |
| The desk stands still (a loop, a wait) | After 10 seconds it records what the desk was doing, ends it and starts it again | The red box, then the desk again |
| It ends again and again (four times in a minute) | It gives up, so that the screen does not blink for ever; Neo DOS goes on | The red box says that Shift+Alt+Alt starts Neo again |

What stays: every running program, its window and the text in it, what you were typing in Neo DOS, the look, the language, the icons and the sounds. **What does not:** the place you dragged a window to (it opens as new), the desk's own windows (the Calculator starts from zero, Prefs closes), and up to 10 seconds until the finder is sure. If the kernel itself stops (the first row of the table above), this does not help: Reset remains.

Try it: `HANGS TEST` (the desk ends) and `HANGS TEST STUCK` (it stands still and comes back in about 10 seconds). For power users: `HANGS` shows the reason afterwards, with the file and the line, and `BOOTLOG hangs` keeps it in the log.

## What to do when it freezes

1. **Take a photo of the red box** (a phone is enough) and send it with the test list. The two lines `Waits at:` and `Taken at:` lead straight to the line to fix.
2. If no box comes in 30 seconds, the freeze is of a third kind (a loop with interrupts off outside a lock, or the hardware itself). Say so: that is a clue as well.
3. Press Reset. If Neo goes on (the desk came back), type `HANGS` (Serbian `ZASTOJ`) in Neo DOS: it shows the last record, and `BOOTLOG hangs` shows it in the boot log, with "The desk came back after n s" when it did.

## Commands

| Command | What it does |
| --- | --- |
| `HANGS` (SR `ZASTOJ`) | The freeze finder's last record, or "none since the start" |
| `HANGS TEST`, `HANGS TEST STUCK` (SR `ZASTOJ PROBA`, `ZASTOJ PROBA STOJI`) | The desk ends or stands still on purpose, to see it come back |
| `BOOTLOG hangs` | The same lines in the boot log (the desk case) |

## How it works

- Every kernel lock (`fortress/src/sync.rs`) remembers the file and line where it was last taken (`#[track_caller]`, one store per take). A wait of 2^28 spins means a deadlock: programs run on the first processor and a held lock keeps interrupts off, so the holder can never go on. The report goes straight to the serial port and into the framebuffer, **without the heap and without another lock**, since either may be the stuck one (`fortress/src/watchdog.rs`).
- The desk sends `beat` (hardware call 59) once a second from its main loop; the timer checks once a second. The kernel keeps every task's processor ticks at each beat, so the record says who used the processor while the desk was silent. The watch stops while the desk ends on purpose (shut down, restart).
- A boot test (`scripts/test-boot-x86_64.sh`, 2c, `neo.test=deadlock`) takes a lock twice and checks that both places are named.

Inspired by: the Linux kernel's lockdep (2006) and soft-lockup watchdog (2008), the Amiga's Enforcer reports (1992).

## What comes later

Not in this change (the owner's rule: finish open threads first): a watchman on a second processor that stops a stuck first processor with an NMI and names the exact instruction, and keeping the record on the disk across Reset (the WRX80 clears RAM on reset, so `RAD:` cannot keep it).

See also [RECOVERY.md](RECOVERY.md), [REAL-PC-TEST.md](REAL-PC-TEST.md), [ENFORCER.md](ENFORCER.md).
