# Bluetooth in NBPOS

**English** · [Srpski](BLUETOOTH.sr.md) · Updated 31 December 2026

Wireless mice, keyboards and game pads without a dongle of their own (step 627, round 105). Headphones, the Bar's icon and file sending are step 628.

## Pairing a device

| Step | What you do | What Neo does |
| --- | --- | --- |
| 1 | Hold the pairing button on the mouse or keyboard until its light blinks fast | |
| 2 | Neo menu › Programs › Network › *Bluetooth*, or Prefs › Devices, or `BLUETOOTH`; press S | shows the names, what each device is and how near it is |
| 3 | Choose it, press Enter | connects; a mouse is ready at once |
| 4 | On a keyboard type the number shown, then its Enter | the keyboard is paired, and nobody can listen in between |
| Later | switch the device on | it comes back by itself, also after a restart |

F forgets a device, D disconnects it, O switches Bluetooth off (that is kept), F1 helps, `LEARN BLUETOOTH` shows the steps beside the window.

## The same in Neo DOS

| Command | What it does |
| --- | --- |
| `BLUETOOTH` | the window (without the desk: the list) |
| `BLUETOOTH LIST` | adapter, devices, addresses, signal in dBm, battery |
| `BLUETOOTH SCAN` | looks for eight seconds, then lists |
| `BLUETOOTH PAIR 2` | pairs number 2 of the list; an address or the start of a name does too |
| `BLUETOOTH YES`, `NO` | the device shows the same number, or another |
| `BLUETOOTH CONNECT`, `DISCONNECT`, `FORGET 2` | the same for a paired one |
| `BLUETOOTH ON`, `OFF` | also `QUICK BLUETOOTH` and *Bluetooth* in the Quick panel; `WIFI AIRPLANE ON` switches it off too |
| `BLUETOOTH FIRMWARE [<file>]` | gives an Intel adapter its file (below) |

The Serbian name is `PLAVIZUB`. Neo BASIC runs the same commands.

## Intel adapters need a file

Intel's adapters (most boards with Intel Wi-Fi) forget their own program whenever they lose power, and every system sends it to them at the start. The file is Intel's and may be passed on unchanged with its licence, but it is not free software and it is large (700 to 800 KB), so it is not inside Neo. The window says its name.

| Adapter | File |
| --- | --- |
| Wi-Fi 6E AX210, AX211 (USB 8087:0032) | `ibt-0041-0041.sfi` |
| Wi-Fi 6 AX200 (USB 8087:0029) | `ibt-20-1-3.sfi` |

1. Take the file from the Linux firmware collection (`linux-firmware`, folder `intel`; on a Linux computer it is in `/lib/firmware/intel/`).
2. Put it on a USB stick, put the stick in Neo and press W in the window (or type `BLUETOOTH FIRMWARE`).
3. Neo keeps it in `DH0:devs/firmware/`, so this is done once.

The adapter itself checks Intel's signature on the file. Neo changes nothing in it.

## How it is made

| Part | What it does |
| --- | --- |
| `fortress/src/usbblue.rs` | the kernel's pipe: commands, events and data between the USB adapter and one program; it understands none of them |
| `user/bluetooth` | the program with the radio. It has the adapter, DH0: and BOOT:, and no screen or network; if it fails, the rest of Neo goes on |
| `user/neo-bluetooth` | the library: HCI, L2CAP, SMP, ATT and GATT, SDP, classic and Low Energy HID, Intel's loader; AES, CMAC and the P-256 curve; no memory of its own, tested on any computer |
| `scripts/bluetooth-sim.py` | a pretend adapter with a mouse and three keyboards for QEMU, built on Google's Bumble |

Security:

- The newest way of pairing is tried first (Secure Connections, P-256). A keyboard is asked for a number; if it cannot take one, the list still says so in `paired.txt` (`plain`).
- A device that was not invited cannot connect. A paired one that offers a weaker key than before is refused.
- The keys are in `DH0:bluetooth/paired.txt`. Every program that may read DH0: can read them, as on any system without a locked key store; a locked place comes with the profiles.
- The random numbers are the processor's own (RDRAND).

## What was tried, and what was not

| Tried in the virtual machine | Not tried yet |
| --- | --- |
| a mouse and a keyboard over Low Energy, with a number; typing, moving, the battery; both go away and come back by themselves; Off is kept | a real adapter and real devices, any of them |
| the older way of pairing and a classic keyboard (the library with Bumble, outside Neo) | those two inside Neo |
| Intel's loader with a pretend adapter, and reading Intel's two real files to the last byte | a real Intel adapter |

Not yet: headphones, files and the Bar's icon (628); game pads are paired and read, but games hear them only with steps 1391 to 1393; volume keys of a keyboard; Bluetooth on the Raspberry Pi 5 (UART); adapters of other makers that need a file (Realtek, MediaTek, Broadcom).

Inspired by: the Bluetooth Setup Assistant (Mac OS X 10.2, Apple, 2002), BlueZ (Linux, 2001), Blueman (Linux, 2008), Swift Pair (Windows 10, Microsoft, 2018).
