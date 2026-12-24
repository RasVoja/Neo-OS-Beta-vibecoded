# Drajveri: šta ide prvo, native ili Linux, i rupe u planu (koraci 1260 do 1266)

[English](DRIVER-PLAN.md)

Vlasnik je pitao (24. decembar 2026): *„Da li Neo RTG i ARC drajver mogu da dobiju prioritet ako od njih zavisi testiranje efekata, delova GUI i sl? Upisati svakako nedostajuće korake, gore ima dosta rupa. I proveri u dokumentaciji i koracima imamo li još takvih nedostataka. Proceni koliko dobro je vući Linux drajvere a koliki je dobitak da radimo native i da li je išta native i planirano.”* **Samo dokumentacija, ništa nije kodirano.** Svi brojevi su procene.

## 1. Šta je danas native, a šta čeka Linux

| Oblast | Native u Tvrđavi danas (kod) | Planirano native | Kroz Linux domen drajvera |
| --- | --- | --- | --- |
| Ekran | GOP framebuffer, Neo RTG zapis, EDID, režimi, Xe ekran samo čitanje (`gfx.rs`, `display.rs`) | **Intel Xe display engine**: podešavanje režima, smena slike bez cepanja, kursor, izlazi (GRAPHICS G3, sada korak 1260) | 3D i Vulkan (Mesa sa GPU drajverom jezgra), 1259, 1264 |
| Diskovi | NVMe (`nvme.rs`), AHCI/SATA (`ahci.rs`), FAT, exFAT, NTFS | ostatak 298 do 303, 339 do 344 | nije potrebno |
| USB i ulaz | xHCI, HID tastature i miševi | još klasa | retki uređaji |
| Zvuk | HDA (`hda.rs`), USB Audio Class 1 i 2 (689) | HDMI zvuk | DSP-ovi laptopova (SOF, SoundWire, AMD ACP), korak 638 |
| Mreža | Intel e1000 porodica (`net.rs`), 625 prvi deo | 2,5 GbE gde je čip jednostavan | **Wi-Fi** (iwlwifi i drugi sa firmverom), 10 GbE porodice |
| Bluetooth | adapteri pronađeni i imenovani (120) | | HCI stek i profili 627, 628 |
| Štampači, VR, kamere | IPP, PCL, UVC imena | | HPLIP, Monado, retke veb kamere (712, 663) |

## 2. Linux drajveri ili native: procena

| Put | Cena (procena) | Dobitak | Šta plaćamo |
| --- | --- | --- | --- |
| **Linux domen drajvera** (Genode DDE Linux komponente; za ono što nije portovano, mala Linux virtuelna mašina sa prosleđenim uređajem) | oko 30 do 60 č-m da se domen uvede u Neo (unutar osnovnog sistema od 5 350 č-m), pa oko 1 do 4 č-m po klasi drajvera | hiljade uređaja, Wi-Fi, Bluetooth, zvuk laptopova, **3D i Vulkan kroz Mesa**, ispravke iz upstream-a svakog meseca | više memorije (desetine MB po komponenti drajvera), sporiji start tih uređaja, Linux je GPLv2 pa ostaje odvojena komponenta |
| **Native, samo display engine** (prvo Intel Xe) | oko 8 č-m (procena iz GRAPHICS, sada 1260) | animacija bez cepanja, visoko osvežavanje, hardverski kursor, dva ekrana, osnova za HDR, radni sto bez ijednog Linux dela | jedna porodica kartica u isto vreme |
| **Native, jednostavni uređaji** (NVMe, AHCI, xHCI, HID, HDA, e1000) | uglavnom urađeno | brz start, malo, lako za test, slika i radni sto bez ikakvog Linuxa | svaka nova porodica čipova je naš posao |
| **Native Wi-Fi** (jedna porodica) | oko 15 do 25 č-m | malo i brzo | pravila za firmver, bezbednosne ispravke su naše, malo čipova |
| **Native pun 3D za Arc** | više od 150 do 300 č-m, a Mesa je i dalje potrebna iznad toga | ništa što Mesa već ne daje | **nije planirano, ne preporučujem** |

**Preporuka (pravilo od sada):** native za sve što radnom stolu treba da se pokrene, testira i izgleda glatko (display engine, diskovi, USB, ulaz, ugrađen zvuk, žična mreža); Linux domen drajvera za 3D, Wi-Fi, Bluetooth, zvuk laptopova i retke uređaje. Tako dobijamo malo jezgro u Amiga duhu i spisak uređaja kao kod Linuxa u isto vreme.

**O Genode-u i Intel grafici (proveriti kad prelazak krene):** Genode ima Intel GPU 3D kroz Mesa od 2021 (Gen9 i noviji, Gen12 u 22.11, noviji integrisani čipovi kasnije), pa bi **integrisana Intel grafika ciljeva za 1.0 (UHD 630, 10. generacija)** trebalo da dođe skoro gotova. **Diskretni Arc B580** koristi noviji Xe drajver jezgra i sopstvenu video memoriju; to je nov posao, pa je deo 1259 za Arc niska procena.

## 3. Prioritet: da, prvo Arc ekran

Efekti (425 do 435, 612), mek izgled (696) i Soba (798) već mogu da se crtaju na framebuffer-u, ali bez native display engine-a slika se cepa, ostaje na 60 Hz i ne može drugi ekran. **Korak 1260 ide na vrh grupe 1** i dolazi u sledećoj rundi kodiranja, pre testa efekata na WRX80. Za taj test 3D nije potreban.

## 4. Koraci 1260 do 1266: rupe koje smo našli

| Korak | Šta | DOS / GUI / BASIC | Inspired by (izvor, platforma, godina) | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1260 | **Neo RTG: native Intel Xe display engine (prvo Arc B580)**: režim 1920 x 1080 na najvišem osvežavanju, smena slike na vblank bez cepanja, hardverski kursor, drugi izlaz; deo 336 gde je pisalo *„native mode setting next”*, sada svoj korak i **prioritet u grupi 1** | `GFX MODE SET`, `GFX VSYNC ON/OFF`, `GFX OUTPUTS` / Podešavanja › Ekran / `GFXMODE` | Picasso96 (Amiga, 1996); Linux atomic mode setting (2015) | 1.0, grupa 1 | 8 č-m (izdvojeno iz 20 č-m za 333 do 336, nije novo) |
| 1261 | **Test efekata i GUI-ja odmah, bez 3D**: svaki profil efekata izmeren na framebuffer-u i na 1260, merač cepanja slike, CI snimak ekrana po izgledu, `FX TEST` piše kratak izveštaj za test listu | `FX TEST [profil]` / Podešavanja › Efekti › *Test* / `FXTEST$` | brojači kadrova Amiga demo scene (1987); Mesa piglit testovi (2007) | 1.0, uz 1260 | 1 č-m |
| 1262 | **Prelazak na Genode na seL4 kao korak sa etapama**: G1 svaki servis kroz `neo-rt` pozadinu, G2 ceo radni sto na Genode-u u QEMU, G3 na WRX80, G4 Tvrđava ostaje kao jezgro za učenje i rezerva za Oživi (odluka 0001) | `ABOUT KERNEL` / O sistemu › *Jezgro* / `KERNEL$` | Sculpt OS (Genode Labs, 2018) | 1.0 | u osnovi od 5 350 č-m (bez novih č-m, samo dobija broj i mesto) |
| 1263 | **Linux domen drajvera**: DDE Linux komponente za Wi-Fi (625 drugi deo), Bluetooth (627, 628), zvuk laptopova (638), štampače (712), VR (663) i GPU drajver jezgra (1259, 1264); mala Linux virtuelna mašina sa prosleđenim uređajem za ono što nije portovano; svaki drajver u svojoj kutiji, sam se ponovo pokreće ako padne | `DRIVERS DOMAIN`, `DRIVERS RESTART <ime>` / Podešavanja › Ovaj računar › *Drajveri* / `DRIVERS$` | DDE Linux (Genode, 2009); Qubes OS domeni drajvera (2012) | 1.0 | u osnovi od 5 350 č-m (oko 30 do 60 č-m od toga) |
| 1264 | **Mesa prvo za integrisanu grafiku ciljeva za 1.0**: Intel UHD 630 i drugi Gen9 do Gen12 čipovi kroz Genode GPU putanju, pa AMD Vega APU; uključuje 1256 za njih; diskretni Arc ostaje u 1259 | `GFX 3D` / SysInfo › *Grafika* › *3D* / `GFX3D$` | Mesa (Brian Paul, 1993); Sculpt OS 3D (Genode, 2021) | kraj 1.0 | 3 č-m |
| 1265 | **AHCI i SATA dobijaju broj**: native AHCI drajver koji već postoji (`fortress/src/ahci.rs`, koristi ga `INSTALL` SATA 684 do 687) upisan je u roadmap; port multiplikatori, NCQ i hot plug su ostatak | `DISKS`, `DISKHEALTH` / Neo disk / `DISKS$` | Amiga trackdisk.device (1985); AHCI (Intel, 2004) | 1.0 | delimično urađeno (bez novih č-m), ostatak 1 č-m |
| 1266 | **Mapa drajvera**: Podešavanja › Ovaj računar i `DRIVERS` pokazuju za svaki uređaj *native*, *Linux domen* ili *još nema*, sa korakom koji ga donosi; ista tabela u docs se proverava u CI | `DRIVERS MAP` / Podešavanja › Ovaj računar › *Drajveri* / `DRIVERS MAP$` | Device Manager (Microsoft, Windows 95, 1995); Amiga ShowConfig (1985) | 1.0 | 0,5 č-m |
| | **Koraci 1260 do 1266** | | | | **novo: 5,5 č-m** (1261, 1264, ostatak 1265, 1266); 1260 izdvaja 8 č-m iz 333 do 336; 1262 i 1263 su u osnovi |

| Korak | Krajnji korisnik (na vrhu) | Napredni korisnik (ispod) |
| --- | --- | --- |
| 1260 | Glatka, oštra slika na najboljem osvežavanju ekrana | Režimi, vsync, izlazi iz Neo DOS-a |
| 1261 | Efekti izgledaju kako treba već na prvom ISO-u | `FX TEST` izveštaj, vremena kadrova |
| 1262 | Na ekranu se ništa ne menja | Jezgro i etapa prikazani u O sistemu |
| 1263 | Wi-Fi, Bluetooth i zvuk laptopa samo rade | Svaka kutija drajvera se vidi i ponovo pokreće |
| 1264 | 3D na običnim Intel PC-jevima | Drajver i verzija Vulkana u `GFX 3D` |
| 1265 | SATA diskovi rade | `DISKHEALTH`, NCQ, hot plug |
| 1266 | Vidi šta radi na ovom PC-ju | Cela mapa sa koracima, proverena u CI |

## 5. Druge rupe nađene u docs (bez novog koraka, zabeleženo)

- Korak 625 drugi deo i koraci 627, 628 čitaju se kao da su Wi-Fi i Bluetooth native; idu kroz 1263, osim ako je čip jednostavan.
- Koraci 333 do 336 (Neo RTG, 20 č-m) držali su native display engine bez sopstvenog broja; sada 1260.
- Tabela veličina je prelazak na Genode i domen drajvera brojala samo u osnovi od 5 350 č-m, bez koraka; sada 1262 i 1263 imaju brojeve, zbir se ne menja.
- 3D za diskretni Arc zavisi od Xe drajvera jezgra u domenu drajvera, pa je deo 1259 za Arc (oko 6 č-m) niska procena; ponovo se procenjuje kad 1263 krene.
