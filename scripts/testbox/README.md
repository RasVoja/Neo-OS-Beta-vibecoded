# Neo test box (step 811)

Neo Boing Platinum OS in a window on Windows, Linux or macOS, for testers,
in two minutes. Nothing is sent anywhere; your own disks are never touched
(Neo gets a 2 GB disk file of its own, `neo-testbox-disk.img`, as DH0:).

| System | Install QEMU | Start Neo |
|---|---|---|
| Windows 10 and 11 | the installer from qemu.weilnetz.de (to `C:\Program Files\qemu`) | double-click `neo-testbox.bat` |
| Linux | `sudo apt install qemu-system-x86 ovmf` (Fedora: `qemu-system-x86 edk2-ovmf`) | `sh neo-testbox.sh` |
| macOS | `brew install qemu` | `sh neo-testbox.sh` |

Put the Neo ISO (`NBPOS-...iso`) next to the scripts; `scripts/make-testbox.sh`
makes the whole box as one zip. The window gets 4 GB of memory, 4 cores,
an NVMe disk, USB keyboard and tablet, HD Audio sound and a network card,
so most of the test list (docs/REAL-PC-TEST) can be tried. Speed: KVM on
Linux, HVF on Intel Macs, WHPX on Windows when Windows Hypervisor Platform
is on; on Apple silicon Macs x86 is emulated (slow, but it works).

What a test box cannot show: your own graphics card, Wi-Fi, Bluetooth, the
real sound chip and Secure Boot with your own keys. Those stay on a real PC.

Inspired by: the UAE and WinUAE ready configs (Amiga, 1995 and 1997),
VirtualBox appliances (2007), the QEMU Advent Calendar images (2014).
