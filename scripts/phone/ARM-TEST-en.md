# NBPOS Lite ARM (aarch64) – test on a phone or in QEMU

Package: the zip made by `scripts/make-arm-package.sh` (its name carries the step, the commit and the date, the same code as the ISO of that step). Phones the owner listed: for example Nothing Phone 2a, Redmi Turbo 5 Max; any 64-bit Android phone with 4 GB RAM should do.

**This is not an ISO.** The ARM version does not start from a USB stick: it runs in the QEMU emulator (Termux on an Android phone, or Linux/macOS). It is not tested on real ARM hardware (Raspberry Pi 5); nothing is written to the phone's system, no root and no unlocking.

| File | What it is |
|---|---|
| fortress-aarch64.img | the kernel (Fortress, AArch64) |
| bootfs-aarch64.tar | the BOOT: system volume |
| disk-aarch64.img | the DH0: disk (the first start copies it to disk-work.img) |
| start-neo-arm.sh | start, Neo DOS in the terminal |
| start-neo-arm-screen.sh | start with a screen over VNC (127.0.0.1:5901) |
| SHA256SUMS | checksums |

## Setup (Termux)
1. Install Termux from F-Droid (not the Play Store one, it is old).
2. `pkg update && pkg install qemu-system-aarch64-headless unzip`
3. `termux-setup-storage`, then unpack the zip from Download: `cd ~ && unzip /sdcard/Download/<name>.zip && cd <name>`
4. Check: `sha256sum -c SHA256SUMS` (all OK).

## Tasks
| No. | Try | Expect |
|---|---|---|
| 1 | `sh start-neo-arm.sh` | After a few seconds: `Neo Boing Platinum OS Lite: Fortress 0.1.0 (aarch64)`, then `BOOT:>` |
| 2 | `VER` | `test build <date>, <commit>, aarch64` |
| 3 | `HELP` | the list of commands |
| 4 | `DIR` and `DIR DH0:` | files on BOOT: and DH0: |
| 5 | `SETENV SAVE lang sr`, then `HELP` | help in Serbian |
| 6 | `ENDCLI`, then `sh start-neo-arm.sh` again and `GETENV lang` | `sr` (the setting survived a restart, disk-work.img) |
| 7 | `sh start-neo-arm-screen.sh`, VNC (AVNC) to 127.0.0.1:5901 | the 800x600 desk with Dijana; typing stays in the terminal |
| 8 | Speed: `BENCH` | a number; note the phone model and the result |
| 9 | Leave | `ENDCLI` or Ctrl+A then X |

Win key: a phone and QEMU (virt) have no PC keyboard, so Win key shortcuts (Win+L, Win+E) do not work here; test them on the ISO on a PC.

For the report: send **neo-arm-report.txt** from the package folder (`start-neo-arm.sh` keeps everything Neo said in it, with the phone model and Android version at the top), which tasks pass, and a screenshot if something crashes (the Guru Meditation number).

## Route B: ADB from the PC (planned for 1.2, not coded yet)
No root, no unlocked boot loader, nothing wiped and nothing written to the phone's system. Only *USB debugging* is turned on, which is not an unlock.

| No. | Step | What happens |
|---|---|---|
| 1 | Phone: Settings › About phone, tap *Build number* seven times, then Developer options › *USB debugging* on | The phone accepts the PC after you tap *Allow* on its screen |
| 2 | PC: unpack Platform Tools (adb) from developer.android.com, `adb devices` | The phone is listed as `device` |
| 3 | PC: `neo-arm-adb.cmd` (Windows) or `sh neo-arm-adb.sh` | `adb push` copies the ARM test programs to `/data/local/tmp`, `adb shell` runs them |
| 4 | PC: the script ends | `adb pull` brings `neo-arm-report.txt` (phone model, Android version, results) into the package folder on the PC |

The test programs are Neo's parts that do not need the hardware (the Neo DOS parser, ENV:, crunch, BENCH), built as ordinary aarch64 programs. They check Neo's code on the phone's real ARM CPU, but not Neo's kernel.

## Why not Neo's own kernel on the phone
Starting Neo's kernel on the phone's real hardware (`fastboot boot`) needs an **unlocked boot loader**. Unlocking wipes all data on the phone and depends on the maker: Nothing Phone 2a allows it with `fastboot flashing unlock`, Xiaomi/Redmi (Redmi Turbo 5 Max) makes you wait for permission in Mi Unlock, and some models cannot be unlocked at all. So this route stays for later, and only on a spare phone. Root is never needed for routes A and B.
