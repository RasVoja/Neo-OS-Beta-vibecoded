# Neo test kutija (korak 811)

Neo Boing Platinum OS u prozoru na Windowsu, Linuxu ili macOS-u, za
testere, za dva minuta. Ništa se ne šalje nikuda; tvoji diskovi se ne diraju
(Neo dobija svoj fajl-disk od 2 GB, `neo-testbox-disk.img`, kao DH0:).

| Sistem | Instaliraj QEMU | Pokreni Neo |
|---|---|---|
| Windows 10 i 11 | instaler sa qemu.weilnetz.de (u `C:\Program Files\qemu`) | dupli klik na `neo-testbox.bat` |
| Linux | `sudo apt install qemu-system-x86 ovmf` (Fedora: `qemu-system-x86 edk2-ovmf`) | `sh neo-testbox.sh` |
| macOS | `brew install qemu` | `sh neo-testbox.sh` |

Stavi Neo ISO (`NBPOS-...iso`) pored skripti; `scripts/make-testbox.sh`
pravi celu kutiju kao jedan zip. Prozor dobija 4 GB memorije, 4 jezgra,
NVMe disk, USB tastaturu i tablet, HD Audio zvuk i mrežnu karticu, pa se
veći deo test liste (docs/REAL-PC-TEST) može probati. Brzina: KVM na
Linuxu, HVF na Intel Mac-u, WHPX na Windowsu kad je uključen Windows
Hypervisor Platform; na Mac-u sa Apple čipom x86 se emulira (sporo, ali
radi).

Šta test kutija ne može da pokaže: tvoju grafičku karticu, Wi-Fi,
Bluetooth, pravi zvučni čip i Secure Boot sa tvojim ključevima. To ostaje
za pravi PC.

Inspirisano: gotova podešavanja UAE i WinUAE (Amiga, 1995. i 1997),
VirtualBox appliance-i (2007), slike QEMU Advent Calendar (2014).
