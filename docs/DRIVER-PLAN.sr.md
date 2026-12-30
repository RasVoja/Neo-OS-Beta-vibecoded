# Drajveri: šta ide prvo, native ili Linux, i rupe u planu (koraci 1260 do 1275)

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
| **Native pun 3D za Arc** | više od 150 do 300 č-m, a Mesa je i dalje potrebna iznad toga | ništa što Mesa već ne daje | **zamenjeno (vlasnik, 24. decembar 2026)**: native GPU drajveri jezgra ispod Mesa, koraci 1267 do 1269, odeljak 6 |

**Prva preporuka** (vlasnik ju je zatim proširio, vidi odeljak 6): native za sve što radnom stolu treba da se pokrene, testira i izgleda glatko (display engine, diskovi, USB, ulaz, ugrađen zvuk, žična mreža); Linux domen drajvera za 3D, Wi-Fi, Bluetooth, zvuk laptopova i retke uređaje. Tako dobijamo malo jezgro u Amiga duhu i spisak uređaja kao kod Linuxa u isto vreme.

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

## 6. Pravilo vlasnika i koraci za native GPU i uređaje (koraci 1267 do 1275)

Vlasnik je odlučio (24. decembar 2026): *„Upiši sve rupe. Drajveri: native za sve što stolu treba da se pokrene i bude gladak, pa i za 3D čim bude moguće. Linux za Wi-Fi, Bluetooth i retke uređaje, idealno naknadno native po sistemu kroz samooptimizaciju. ARC čim bude native moguće, a idealno i nVIDIA i ATI do kraja 1.0.”*

**Pravilo (usvojeno):** native za sve što stolu treba da se pokrene i bude gladak, **i native 3D čim bude moguće**; Linux domen drajvera (1263) za Wi-Fi, Bluetooth i retke uređaje, i kao **most za 3D** dok native GPU drajveri ne postoje; kasnije sistem sam prebacuje uređaje na native drajvere **samooptimizacijom** (1270).

**Šta ovde znači „native 3D”, da cena ostane razumna:** sami pišemo **GPU deo u jezgru** (memorija, redovi komandi, učitavanje firmvera, ekran, napajanje), kao komponente Tvrđave, a kasnije Genode-a, u Rust-u, a **Mesa drajvere u korisničkom prostoru** (ANV za Intel, RADV za AMD, NVK za NVIDIA) zadržavamo nepromenjene iznad toga, kroz isti interfejs koji koriste na Linuxu. Sopstveni Vulkan drajveri koštali bi višestruko više i ne bi dali ništa što Mesa ne daje.

**Iskrena veličina:** ova tri GPU koraka su najveći posao sa drajverima u planu, zajedno oko **180 do 300 č-m** (oko 3 do 5,5 % više na 1.0). Zato su NVIDIA i AMD *„idealno do kraja 1.0”*: ako zakasne, prelaze u 1.1 i ne zadržavaju 1.0, a Linux most u međuvremenu drži 3D na njima.

| Korak | Šta | DOS / GUI / BASIC | Inspired by (izvor, platforma, godina) | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1267 | **Native GPU drajver jezgra za Intel Arc (Xe2, prvo Arc B580)**: video memorija, GuC i HuC firmver, slanje komandi, napajanje; Mesa ANV i Iris iznad; ide posle 1260 (ekran) i menja Linux most za Arc | `GFX 3D`, `GFX DRIVER NATIVE/LINUX` / SysInfo › *Grafika* › *3D* / `GFX3D$` | Picasso96 drajveri kartica (Amiga, 1996); Linux xe drajver kao uzor (Intel, 2023) | 1.0, čim 1260 bude gotov | oko 60 do 100 č-m |
| 1268 | **Native GPU drajver jezgra za savremene NVIDIA kartice (Turing i novije)**: GSP firmver radi najveći deo posla, pa je deo u jezgru manji; ekran, memorija, kanali; Mesa NVK iznad | isto | Nova (Rust NVIDIA drajver, Linux, 2024) i nouveau kao uzor | kraj 1.0, idealno; inače 1.1 | oko 40 do 80 č-m |
| 1269 | **Native GPU drajver jezgra za savremene AMD kartice (RDNA 2 do 4)**: ekran (DCN), memorija, prstenovi, firmver, napajanje; Mesa RADV i radeonsi iznad | isto | Linux amdgpu drajver kao uzor (AMD, 2015) | kraj 1.0, idealno; inače 1.1 | oko 80 do 120 č-m |
| 1270 | **Native kroz samooptimizaciju**: mapa drajvera (1266) beleži koje drajvere iz Linux domena ovaj PC koristi; kad native drajver postoji, Neo ga ponudi uz test i *Vrati nazad*; uz pristanak korisnika, anonimna lista *uređaji još na Linuxu* pomaže da se izabere sledeći native drajver; deo *Podešeno za ovaj PC* | `DRIVERS SUGGEST`, `DRIVERS USE NATIVE <uređaj>`, `DRIVERS REPORT` / Podešavanja › Ovaj računar › *Drajveri* › *Koristi native* / `DRIVERS SUGGEST$()` | opcioni drajveri u Windows Update (Microsoft, 2000-te); fwupd (Richard Hughes, 2015); zamena u DEVS: (Amiga, 1985) | 1.0 (prebacivanje), 1.1 (izveštaj) | 2 č-m |
| 1271 | **Wi-Fi kroz Linux domen, kao svoj korak** (bio je sakriven u 625 drugom delu): Intel AX i BE, Realtek, MediaTek, Qualcomm sa svojim firmverom; WPA3; Podešavanja › Mreža | `WIFI` / Neo › Mreža / `WIFI$` | DDE Linux (Genode, 2009) | 1.0 | 3 č-m |
| 1272 | **Native Wi-Fi, prva porodica** (Intel AX200 do BE200, najčešći), izabrana po listi iz 1270 | isto | iwlwifi kao uzor (Intel, 2008) | 1.1 | oko 15 do 25 č-m |
| 1273 | **Bluetooth: native HCI preko USB-a** (standardni deo 627, bez Linuxa), Linux domen samo za čipove kojima treba podešavanje proizvođača | `BT` / Podešavanja › Bluetooth / `BT$` | BlueZ HCI kao uzor (2001) | 1.0, uz 627 | u 627 (bez novih č-m) |
| 1274 | **Zvuk preko HDMI i DisplayPort-a, native**: audio deo Arc display engine-a i HDA; bira se u Podešavanja › Zvuk › *Kartice* (868) | `SOUND CARDS` / Podešavanja › Zvuk / `SOUNDCARD$` | HDA HDMI kodeci (Intel, 2004) | 1.0, posle 1260 | 1 č-m |
| 1275 | **2,5 GbE native**: Intel I225 i I226, Realtek RTL8125 (česti na pločama od 2019), pored e1000 | `NET` / Neo › Mreža / `NET$` | Roadshow (Amiga, 2005) | 1.0 | 2 č-m |
| | **Koraci 1267 do 1275** | | | | **1.0: oko 185 do 310 č-m** (1267 do 1271, 1274, 1275; 1268 i 1269 prelaze u 1.1 ako zakasne); **1.1: 15 do 25 č-m** (1272) |

| Korak | Krajnji korisnik (na vrhu) | Napredni korisnik (ispod) |
| --- | --- | --- |
| 1267 do 1269 | 3D radi na Arc-u, pa na NVIDIA i AMD, bez Linux dela | `GFX DRIVER NATIVE/LINUX` za poređenje, dnevnik kadrova i potrošnje |
| 1270 | Neo ponudi bolji drajver i može nazad | Mapa, prekidač po uređaju, izveštaj po želji |
| 1271 | Wi-Fi radi na većini PC-jeva | Firmver i drajver po čipu u mapi |
| 1272 | Brži, manji Wi-Fi na Intel karticama | Native ili Linux po kartici |
| 1273 | Bluetooth tastature i džojpedi samo rade | HCI dnevnik, podešavanje po čipu |
| 1274 | Zvuk kroz monitor ili TV | Izbor izlaza po programu |
| 1275 | Brza žična mreža na novim pločama | Brzina veze i offload u `NET` |

**Izmenjeno:** korak 1259 je sada **most**: 3D kroz Mesa u Linux domenu, prvo Arc, dok ga 1267 do 1269 ne zamene kartica po kartica. Red *„Native pun 3D za Arc: nije planirano”* u odeljku 2 zamenjen je ovim odeljkom.
