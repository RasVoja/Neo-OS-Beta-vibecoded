# BENCH results

**English** · [Srpski](README.sr.md)

Results that people send from their own PCs, so Neo's reference table
(QEMU, Raspberry Pi 5, AMD Zen 2, Intel 10th gen) can use measured
numbers instead of estimates (docs/SYSINFO-BENCH.md, steps 419 to 421).

## How to make one

1. Start Neo (the USB stick or the ISO) on the PC.
2. In Neo DOS type `BENCH SAVE`. It runs every test (about 5 seconds) and
   writes `bench-result.txt` to DH0: (or RAM: when DH0: cannot be written).
3. `TYPE DH0:bench-result.txt` shows it; copy it off the stick, or take a
   photo of the screen.
4. Add it here with a pull request named after the machine, for example
   `ryzen-5-3600-16gb.txt`, or send it to the project in any way.

## What is in it

Only what compares machines: the OS build, the processor's model name,
cores, threads, memory size, the 13 results and the mark. No names,
serial numbers, network or disk addresses. The format (version 1):

| Line | Meaning |
| --- | --- |
| `os=`, `cpu=`, `machine=`, `processors=` | the build, the processor, cores, threads and memory, processors used |
| `copy4k=` ... `back=` | the ten memory tests, MB/s |
| `int=`, `float=`, `all=` | integer and float on one processor, integer on all, millions of operations a second |
| `mark_pi5_milli=` | the geometric mean against a Raspberry Pi 5, times 1000 |

`qemu-ci-4cpu.txt` is the first one: QEMU with 4 processors, the machine
CI runs on.
