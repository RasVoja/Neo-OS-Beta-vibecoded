# ARM / aarch64 — UNTESTED, UNFIXED

[Srpski](README.sr.md)

No ARM test hardware is available to the project (no Raspberry Pi 5 or other
ARM machine). This part of Fortress runs only in QEMU (`virt`, in CI through
`scripts/test-boot-aarch64.sh`); it has **not been tested on real ARM devices**.
Everything done for aarch64 counts as untested on hardware until a tester
reports otherwise.

**Known issue (not fixed):** an intermittent failure at boot was seen: a CPU
exception "unknown instruction (synchronous) from EL1", then data aborts, and the
line "Wrote 23 bytes to s/startup-sequence" never appears. It has not been
reproduced and is not fixed. (The boot test also provokes "unknown instruction"
on purpose, in its crash test; the issue is when it comes where it should not.)

**If you test on a Raspberry Pi 5 or any ARM machine, please report the results
as an Issue** (the *Real PC report* template works, see
[docs/REAL-PC-TEST.md](../../../../docs/REAL-PC-TEST.md)): the board, the
firmware, what you saw on the screen or the serial port, and a photo if it
stops.
