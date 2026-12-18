# NBPOS Lite ARM (aarch64) – test na telefonu ili u QEMU-u

Paket: zip koji pravi `scripts/make-arm-package.sh` (ime nosi korak, commit i datum, isti kod kao ISO tog koraka). Telefoni sa korisnikovog spiska: na primer Nothing Phone 2a, Redmi Turbo 5 Max; trebalo bi da radi svaki 64-bitni Android telefon sa 4 GB RAM-a.

**Ovo nije ISO.** ARM verzija se ne pokreće sa USB stika: pokreće se u emulatoru QEMU (Termux na Android telefonu, ili Linux/macOS). Na pravom ARM hardveru (Raspberry Pi 5) nije testirano; ništa se ne upisuje u sistem telefona, bez root-a i bez otključavanja.

| Fajl | Šta je |
|---|---|
| fortress-aarch64.img | kernel (Fortress, AArch64) |
| bootfs-aarch64.tar | BOOT: sistemski volumen |
| disk-aarch64.img | DH0: disk (prvi start ga kopira u disk-work.img) |
| start-neo-arm.sh | start, Neo DOS u terminalu |
| start-neo-arm-screen.sh | start sa ekranom preko VNC-a (127.0.0.1:5901) |
| SHA256SUMS | kontrolni zbirovi |

## Priprema (Termux)
1. Instaliraj Termux sa F-Droid-a (ne iz Play prodavnice, ta verzija je stara).
2. `pkg update && pkg install qemu-system-aarch64-headless unzip`
3. `termux-setup-storage`, pa raspakuj zip iz Download foldera: `cd ~ && unzip /sdcard/Download/<ime>.zip && cd <ime>`
4. Provera: `sha256sum -c SHA256SUMS` (sve OK).

## Zadaci
| Br. | Probaj | Očekuj |
|---|---|---|
| 1 | `sh start-neo-arm.sh` | Posle par sekundi: `Neo Boing Platinum OS Lite: Fortress 0.1.0 (aarch64)`, pa `BOOT:>` |
| 2 | `VER` | `test build <date>, <commit>, aarch64` |
| 3 | `HELP` | spisak komandi |
| 4 | `DIR` i `DIR DH0:` | fajlovi na BOOT: i DH0: |
| 5 | `SETENV SAVE lang sr`, pa `HELP` | pomoć na srpskom |
| 6 | `ENDCLI`, pa ponovo `sh start-neo-arm.sh` i `GETENV lang` | `sr` (podešavanje preživelo restart, disk-work.img) |
| 7 | `sh start-neo-arm-screen.sh`, VNC (AVNC) na 127.0.0.1:5901 | radni sto 800x600 sa Dijanom; kucanje ostaje u terminalu |
| 8 | Brzina: `BENCH` | broj; zapiši model telefona i rezultat |
| 9 | Izlaz | `ENDCLI` ili Ctrl+A pa X |

Win taster: na telefonu i u QEMU-u (virt) nema tastature PC-ja, pa prečice sa Win tasterom (Win+L, Win+E) ovde ne rade; testiraj ih na ISO-u na PC-ju.

Za izveštaj: pošalji **neo-arm-report.txt** iz fascikle paketa (`start-neo-arm.sh` u njega čuva sve što je Neo rekao, sa modelom telefona i verzijom Androida na vrhu), koji zadaci prolaze i snimak ekrana ako nešto padne (broj Guru Meditation).

## Put B: ADB sa PC-ja (planirano za 1.2, još nije kodirano)
Bez root-a, bez otključanog bootloadera, ništa se ne briše i ništa se ne upisuje u sistem telefona. Uključuje se samo *USB debugging*, a to nije otključavanje.

| Br. | Korak | Šta se dešava |
|---|---|---|
| 1 | Telefon: Podešavanja › O telefonu, sedam puta dodirni *Broj verzije* (Build number), pa Opcije za programere › *USB debugging* uključeno | Telefon prihvata PC kad na njegovom ekranu dodirneš *Dozvoli* |
| 2 | PC: raspakuj Platform Tools (adb) sa developer.android.com, `adb devices` | Telefon je na spisku kao `device` |
| 3 | PC: `neo-arm-adb.cmd` (Windows) ili `sh neo-arm-adb.sh` | `adb push` kopira ARM test programe u `/data/local/tmp`, `adb shell` ih pokreće |
| 4 | PC: skripta se završi | `adb pull` vraća `neo-arm-report.txt` (model telefona, verzija Androida, rezultati) u fasciklu paketa na PC-ju |

Test programi su delovi Nea kojima ne treba hardver (parser Neo DOS-a, ENV:, crunch, BENCH), prevedeni kao obični aarch64 programi. Proveravaju Neo-ov kod na pravom ARM procesoru telefona, ali ne i Neo-ov kernel.

## Zašto ne Neo-ov kernel na telefonu
Pokretanje Neo-ovog kernela na pravom hardveru telefona (`fastboot boot`) traži **otključan bootloader**. Otključavanje briše sve podatke na telefonu i zavisi od proizvođača: Nothing Phone 2a to dozvoljava sa `fastboot flashing unlock`, Xiaomi/Redmi (Redmi Turbo 5 Max) traži čekanje na dozvolu u Mi Unlock-u, a neki modeli se uopšte ne mogu otključati. Zato ovaj put ostaje za kasnije, i samo na rezervnom telefonu. Root nikad nije potreban za puteve A i B.
