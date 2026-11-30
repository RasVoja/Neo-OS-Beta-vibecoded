# Neo Boing Platinum OS: stanje i ciljevi

[English](STATUS.md) · **Srpski** · Ažurirano 29. novembra 2026.

> **Lako za oko, lako za ruku, lako za rad, i prava zabava.** (zvanični lajtmotiv) · *Samo otvori kutiju s alatom i radi.* · *Najbolji fajlovi su tvoji: da ih gledaš, koristiš i praviš.* · *Majstor za sve.*

Ova strana prati šta je urađeno, a šta planirano, oblast po oblast. Takođe određuje **prag za doprinose**: trenutak kada se kod seli iz privatnog radnog repozitorijuma u ovaj, da bi drugi mogli da ga izgrade, pokrenu i dopune. Prag je dostignut 18. novembra 2026. i razvoj se nastavlja ovde.

## Oznake

**ARM / aarch64: NETESTIRANO, NEISPRAVLJENO.** Projekat nema Raspberry Pi 5 niti drugu ARM mašinu, pa aarch64 radi samo u QEMU-u; poznat je povremeni pad pri pokretanju i nije ispravljen. ARM testeri, molim prijavite kao Issue: [fortress/src/arch/aarch64/README.sr.md](../fortress/src/arch/aarch64/README.sr.md).

Svaka stavka ispod i u [FEATURES.sr.md](FEATURES.sr.md) nosi jednu oznaku: **[gotovo]** radi i proverava se u CI-ju · **[u izradi]** gradi se sada · **[lite]** planirano za Neo Boing Platinum OS Lite na običnom x86_64 i ARM-u, može odmah u plan · **[koncept]** traži Neo hardver koji ne postoji (konceptni hardver). Sve što ne traži Neo hardver je [lite]. (U engleskoj verziji: [done], [next], [lite], [concept].)

## Prekretnice

| Prekretnica | Značenje | Stanje |
| --- | --- | --- |
| **M0: seme jezgra** | Malo jezgro koje se podiže, pokreće izolovane programe u Rustu i prolazi automatski test podizanja | [gotovo] |
| **M1: otvoreno za doprinose** | Kod se seli ovde. Dve arhitekture, programi sa diska, tastatura, ekran, osnovna komandna linija i prvi prozor, uz uputstvo za saradnike i početne zadatke | [gotovo], 22 od 22 cilja (18. novembar 2026.) |
| **M2: Neo Boing Platinum OS Lite alfa** | Podiže se sa USB-a na pravom PC-ju (Neo Revive), mreža, prozori Neo Kit-a, menadžer fajlova, prve svakodnevne aplikacije, Linux kutija sa Flatpakom (prve igre, Album, FilmCraft, PhotoCraft, qBittorrent) | [u izradi]: rad na podizanju na pravom PC-ju je počeo |
| **M3: Neo Boing Platinum OS Lite beta** | Ažuriranja (Obnova), privatnost (Brava), rezervne kopije (DeLorean), katalog Riznica, program Pomoć sa F1, srpski i engleski kompletni | [lite] |
| **AmigaOS mogućnosti** | Sloj AROS API-ja, ljuska i C: naredbe, Zune, Wanderer, Directory Opus 5, FS-UAE i Janus-UAE, oko 106 čovek-meseci neto, plus A10 povuci ekran u Neo-ovom kompozitoru; vidi [AMIGA.sr.md](AMIGA.sr.md) | [lite]: FS-UAE i naredbe ljuske uz M2, povuci ekran uz kompozitor, ostalo posle M3 |
| **Klasični Mac izgled i programi** | Klasični prozori i kontrole za temu „Prvi Sto”, klasični Mac emulatori u Arkadi, procena ponovo napisanog System 7 (Kelsidavis/System7, MIT); oko 13 čovek-meseci; vidi [CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md) | [lite]: tema uz M3, ostalo posle M3 |
| **Igre, kreativni i muzički programi u Lite-u** | Gotove igre preko Flatpaka, Arkada (MAME, DOSBox, ScummVM, RetroArch), naše Neo igre; FilmCraft (Kdenlive), PhotoCraft (GIMP i Inkscape), Album (gThumb); HippoPlayer, qBittorrent, Hydrogen, treker; vidi [GAMES.sr.md](GAMES.sr.md), [CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md), [MUSIC.sr.md](MUSIC.sr.md) | [lite]: Flatpak programi uz M2, Neo Kit verzije posle radne površine |
| **DreamCatcher, programi „zajedno”, ideje iz Plana 9** (dodato 28. novembra 2026) | DreamCatcher (mapa uma, dokumenti, tok rada); Kanal (FreeTube, YouTube i PeerTube bez reklama), Sastanak (Jitsi), Emisija (OBS), DJ pult (Mixxx), Pero zajedno; Neo Razvodnik, `p9fs`, unija montiranja, imenski prostor po procesu; Školsko zvono i Spectrum kutija; Školska klupa, Vreme, Kolekcija, PDF alati u Listaj, VideoCraft; vidi [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md), [TOGETHER.sr.md](TOGETHER.sr.md), [PLAN9.sr.md](PLAN9.sr.md), [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md) | [lite]: Flatpak programi uz M2; `p9fs` sa Linux kutijom; Razvodnik i DreamCatcher posle Neo Kit-a; koraci kodiranja 160 do 189; oko 42 čovek-meseca |
| **Piši, pošalji, pričaj** (dodato 28. novembra 2026) | Pero u tri režima (običan tekst, Markdown WYSIWYG, HTML WYSIWYG) sa izvozom u HTML, PDF, EPUB i Pošalji kao mejl; Pismo (pošta, raniji radni naziv Golub; inspirisano sa YAM i Iris); Razgovor (čet bez naloga, inspirisan WookieChat-om); pregled razreda i emitovanje ekrana u Školskoj klupi; vidi [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md) | [lite]: posle Neo Kit-a i sistemskog veb prikaza; koraci kodiranja 194 do 205; oko 24 čovek-meseca |
| **Zadaci, temperatura i Mapa** (dodato 28. novembra 2026) | Program koji radi je svuda *zadatak* (Domar, Neo DOS `TASKS` i `BREAK`); radni prostori u Lisa stilu su sada Projekti; temperatura pored sata na Traci, klik vodi u Domara; Mapa sa OpenStreetMap mapama bez interneta, rutama, tipom podataka adresa i zbornim mestima škole; vidi [TASKS.sr.md](TASKS.sr.md), [MAP.sr.md](MAP.sr.md) | [lite]: koraci 206 do 214; oko 14 čovek-meseci |
| **Iz MorphOS-a** (dodato 28. novembra 2026) | ISO montiran desnim klikom, Arkada čarobnjak za Amigu, meniji na dugmićima prozora, disk kao fajl, traka putanje u Ormaru Pro, emulacija u prozoru, Isečci (istorija ostave); vidi [MORPHOS.sr.md](MORPHOS.sr.md) | [lite]: koraci 215 do 221; oko 9 čovek-meseci |
| **Jedan izgled, jedan kit; Instaler i drajveri** (dodato 28. novembra 2026) | Neo Kit klase kontrola, jedan fajl teme, Neo ikone, sličice, jedan server obaveštenja, ikonifikovanje, `SSH:`; grafički Instaler sa particijama, planom rečima i vraćanjem; pregled hardvera i ponuda drajvera; vidi [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md) | [lite]: koraci 222 do 232; oko 21 čovek-mesec. Instaler još ne postoji |
| **Napredne funkcije** (dodato 28. novembra 2026) | AxRT za AROS programe (2.0), meni pri pokretanju, Neo uređivač pokretanja, Stack & Tile, iscrtavanje fontova, poseban ekran, jedna skripta za svaki program, mrežno štampanje, unija foldera, Neo mrežni disk, Neo Starter Pack; vidi [ADVANCED.sr.md](ADVANCED.sr.md) | [lite]: koraci 233 do 244; oko 22 čovek-meseca. Ništa još nije kodirano |
| **Neo DOS naredbe iz AmigaDOS-a i MorphOS-a** (dodato 28. novembra 2026) | Pun `ASSIGN`, šabloni argumenata, šabloni `#?`, `ASK` i `IF WARN`, `CHARSETCONVERT`, `CHANGETASKPRI`, `MOUNT SSH:`/`SMB:`/`P9:`, `MIRROR`, `AUTOMATE`, `NTP`, `PING`, `ROUTE`, `TRACE`; vidi [NEO-DOS.sr.md](NEO-DOS.sr.md) | [lite]: koraci 245 do 250; oko 5 čovek-meseci. Današnji Neo DOS ima šablone `*` i `?` i `IF` u jednom redu |
| **Više u svakom programu, ne više programa** (pravilo od 28. novembra 2026) | Pregledač sa dva motora, FinalBurn Neo u Arkadi, PhotoCraft režim pikselske umetnosti, Gramofon Produkcija (Treker i bitmejker ulaze u nju), Domar kartica Metlar, DreamCatcher tabele, Brava zaključava folder; vidi [MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md) | [lite]: koraci 251 do 257; oko 16 čovek-meseci. Bez novih programa |
| **Neo BASIC iz SuperBASIC-a, NextBASIC-a i BASIC-a 65; tema ICE Look** (dodato 29. novembra 2026) | Procedure, petlje sa imenom, `SELect ON`, sečenje, `WHEN ERRor`, fajlovi, kanali, zadaci i formatiranje iz Toolkit II, matrice, sprajtovi i `PLAY` preko PhotoCraft-a i Gramofona, podeljeni uređivač sa `RENUM`, taster za zamrzavanje u Neo BASIC-u i Arkadi; tema u QL stilu sa bojama papira i mastila i tema u SymbOS stilu; pločice kao zadaci sa porukama; vidi [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [THEMES.sr.md](THEMES.sr.md) | [lite]: koraci 258 do 269; oko 20 čovek-meseci. Bez novih programa |
| **Ideje iz OS-9** (dodato 29. novembra 2026) | Moduli provereni pre upotrebe (provera drajvera), deljeni moduli sa brojačem veza i `MDIR`, imenovani deljeni podaci između pločica, grupe zadataka Sistem/Tvoji/U pozadini, starenje prioriteta; vidi [ADVANCED.sr.md](ADVANCED.sr.md) | [lite]: koraci 270 do 273; oko 6 čovek-meseci |
| **Handleri, podešavanja, ažuriranja, brzina i zabava** (dodato 29. novembra 2026) | Handleri `NIL:`, `PIPE:`, `TCP:`, `UDP:` i `SPEAK` u Neo DOS-u; podešavanja u `ENV:` po programu sa deset verzija i bekapom; Obnova sa jednim dugmetom i diferencijalnim ažuriranjima (po MorphOS Grunch-u); AutoTune; čuvari ekrana iz Skrivene škrinje; vidžet vesti sa kategorijama, redom bez interneta i filterom po rečima; pravila ICE Look-a u tamnoj i kontrastnoj temi; borbena vožnja Potjera (plan igara); vidi [NEO-DOS.sr.md](NEO-DOS.sr.md), [ADVANCED.sr.md](ADVANCED.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md), [EASTER-EGGS.sr.md](EASTER-EGGS.sr.md), [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), [GAMES.sr.md](GAMES.sr.md) | [lite]: koraci 274 do 285; oko 18 čovek-meseci. Bez novih programa |
| **Još šest izgleda** (dodato 29. novembra 2026) | Teme Ambient (MorphOS), Workbench sa AROS varijantom, AmigaOS 4 (Reaction), Zlatni ormarić (po Neo Geo MVS/AES), GEOS („retro lite”) i Spectrum (ZX Spectrum 128 i Next), svaka jedan fajl teme sa zaslugama „Inspirisano”; vidi [THEMES.sr.md](THEMES.sr.md) | [lite]: koraci 304 do 309; oko 5 čovek-meseci. Bez novih programa |
| **Još devet izgleda: Windows, Linux i Atari TOS** (dodato 29. novembra 2026) | Siva kancelarija (po Windows NT 4.0 i 2000), Staklo (vizuelni elementi Viste i 7), Retro prozor (3.1, 95, ME; niži prioritet), Čisto sivo (MATE), Meki dok (Zorin OS i Ubuntu), Inje (Deepin), GEM Look (Atari TOS), MiNT Look (FreeMiNT, N.AES) i Štamparski sto (Calamus DTP), svaka jedan fajl teme sa zaslugama „Inspirisano”; vidi [THEMES.sr.md](THEMES.sr.md) | [lite]: koraci 316 do 324; oko 6 čovek-meseci. Bez novih programa |
| **Tri konzolna izgleda, skinovi Arkadne sale, konzole u celom sistemu** (dodato 29. novembra 2026) | Lila kontroler (po Super Nintendu), Turbo crna (Sega Master System i Mega Drive / Genesis, dva režima), Noćna mačka (Atari Jaguar, maska tastature); sedam skinova Sale koji se biraju odvojeno od teme (Platina, Zlatni ormarić, Srebrni daljinski za CDTV, Plavi disk za CD32 i tri konzolna izgleda); konzolne igre prepoznate po sadržaju, slobodan motor po konzoli, provera BIOS-a, rasporedi kontrolera; pravilo *Poštovanje konzolnih brendova*, bez PlayStation izgleda; vidi [THEMES.sr.md](THEMES.sr.md), [GAMES.sr.md](GAMES.sr.md), [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) | [lite]: koraci 376 do 381; oko 6 čovek-meseci. Bez novih programa |
| **Neo Zen, Neo Anywhere i pošteno poređenje** (dodato 30. novembra 2026) | Deset redova Neo Zena (po Zenu Amige), parola *Neo Zen: manje čekanja, više stvaranja*, nadimak *mirni OS*, scenario promo videa; značka Anywhere i sesija gosta *Ponesi svoj Neo* sa USB-a; ljubazne, proverene parole o Commodore USA i Commodore OS-u; tabela i grafikon Windows 11 vs Linux vs NBPOS po osam kategorija, označena kao procena; vidi [NEO-ZEN.sr.md](NEO-ZEN.sr.md), [COMPARISON.sr.md](COMPARISON.sr.md) | [lite]: koraci 390 do 396; oko 2,8 čovek-meseci. Bez novih programa |
| **Neo SysInfo: uporediv BENCH** (dodato 30. novembra 2026, NIZAK prioritet) | BENCH prema referentnim mašinama (QEMU, Pi 5, Zen 2, Intel 10. gen), opisni i numerički rezultati sa srednjom ocenom, šaljivi SR/EN redovi, prozor u stilu SysInfa sa grafikonima, anonimni `BENCH SAVE`, kasnije standardni deo na način sysbench-a; inspirisano SysInfom (Amiga, 1990-e); vidi [SYSINFO-BENCH.sr.md](SYSINFO-BENCH.sr.md) | [lite]: koraci 419 do 424; oko 2,2 čovek-meseca. Deset memorijskih testova i score su već urađeni (PR #138) |
| **Disk režim, Neo CD plejer** (dodato 29. novembra 2026) | Režim Disk u Gramofonu sa izgledom plejera na 3DO-u i Amigi CDTV/CD32: disk koji se vrti, omot i imena pesama nađu se sami, Koncertni režim sa daljinskim i džojpedom, tekst pesme po izboru; audio CD, fajlovi, gapless, internet radio, podkasti; samo montiranje, Izbaci, snimanje u biblioteku; vidi [MUSIC.sr.md](MUSIC.sr.md), M7 | [lite]: koraci 310 do 315; oko 6 čovek-meseci. Bez novih programa |
| **Video, delatnost današnjice** (dodato 29. novembra 2026) | FilmCraft kao podrazumevani video program: FFV1 original, ProRes ili DNxHR proksiji napravljeni u pozadini, AV1 objava, H.264/HEVC/AV1/VP9/FFV1 odmah po instalaciji, hardversko kodiranje (Intel Arc AV1, AMD VA-API, NVIDIA NVENC), *Konvertuj u…* desnim klikom sa presetima Veb, Mobilni, Arhiva, YouTube; vidi [CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md) | [lite]: koraci 286 do 291; oko 9 čovek-meseci. Bez novih programa |
| **Arkadna sala, pokretač igara** (dodato 29. novembra 2026) | Velike pločice korica, isečak na fokus, police po žanru i platformi, brza pretraga, režim za kauč i džojped; emulatori građeni uzvodno i održavani svežim kroz Obnovu (po MorphOS Grunch-u); vidi [GAMES.sr.md](GAMES.sr.md) | [lite]: koraci 292 do 297; oko 8 čovek-meseci. Bez novih programa |
| **Grafika, stariji računari i fajl sistemi** (dodato 29. novembra 2026) | Neo RTG (jedan sloj iznad svake kartice, zapis mogućnosti, rezerve 800 x 600, 1024 x 768, 1920 x 1080, profili Efficient/Pro/HDR, lak nativni Xe drajver za prikaz); Neo for Retro PC (rani x86_64, Core 2, stariji ARM, put OpenGL 2.1); nativni Neo fajl sistem (bez swapa, copy-on-write, žurnal, dinamički keš diska, zaštićen sistemski volumen, korisnički volumen na prvom mestu) i hendleri za FAT32, exFAT, ext3/4, NTFS, btrfs, OFS/FFS, SFS, PFS3; vidi [GRAPHICS.sr.md](GRAPHICS.sr.md), [FILESYSTEM.sr.md](FILESYSTEM.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md) | [lite]: koraci 333 do 344; oko 58 čovek-meseci. Danas: samo GOP okvirni bafer, fajl sistem na ustar osnovi |
| **DeLorean, pomoć, pokazivač i dva jezika** (dodato 29. novembra 2026) | DeLorean, rezervne kopije i vraćanje (jedan tar i zstd fajl sa podešavanjima, dokumentima i Stolom, pregled prošlosti, dve potvrde, povratna karta, DeLorean Spas za hitne slučajeve); pomoć i pretraga za ceo OS, tutorijal pri prvom paljenju i strane *Ako prelazite sa…* sa videima; beo pokazivač sa crnom ivicom u 1x, 2x i 3x, po temi; brza promena jezika pored sata, dvojezični Neo DOS, srpska ćirilična tastatura kasnije | [lite], plan: koraci 361 do 374, oko 29 čovek-meseci ([BACKUP.sr.md](BACKUP.sr.md), [HELP.sr.md](HELP.sr.md), [THEMES.sr.md](THEMES.sr.md), [FEATURES.sr.md](FEATURES.sr.md)) |
| **Pristupačnost** (dodato 28. novembra 2026) | Tema visokog kontrasta, rad samo tastaturom, čitač ekrana preko AT-SPI2 (Orca), skalabilan interfejs, manje pokreta; vidi [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md) | [lite]: koraci kodiranja 150 do 159, uz desktop i Neo Kit |

## Ciljevi za M1 po oblastima

### Jezgro (Tvrđava) · 5 od 6

- [x] Podiže se na x86_64 u QEMU-u, sa serijskom konzolom i testom podizanja u CI-ju
- [x] Izuzeci procesora, sopstvene tabele stranica jezgra, zaštitna stranica steka
- [x] Upravljanje celom fizičkom memorijom, hip jezgra
- [x] Tajmer, raspoređivač sa prekidanjem, uspavljivanje i parkiranje niti
- [x] Podiže se na AArch64 (QEMU `virt`) uz isti test podizanja: tabele stranica, tajmer, raspoređivač i portovi za poruke rade i tamo
- [x] Zapisana odluka: kada privremeno jezgro ustupa mesto Genode-u na seL4: prihvaćena 2026-11-15, uz probu na Genode-u pokrenutu odmah. Prvi Neo program već radi neizmenjen kao Genode komponenta na seL4 pod QEMU-om (2026-11-18)

### Programi i poruke (seme Exec-N) · 5 od 5

- [x] Programi u korisničkom režimu, svaki u svom adresnom prostoru, sa sistemskim pozivima; pad zaustavlja samo taj program
- [x] Imenovani portovi za poruke i ovlašćenja (pravo slanja i prijema, dozvola pretrage)
- [x] Rust okruženje za programe, ELF učitavač
- [x] Programi se učitavaju sa slike diska umesto da budu ugrađeni u jezgro (slika za podizanje i virtio disk)
- [x] Prstenovi deljene memorije za velike poruke: prsten bez zaključavanja u deljenom bloku, sa portom kao zvoncem; samoprovera šalje megabajt kroz prsten od 64 KiB na obe arhitekture

### Drajveri i servisi · 4 od 4

- [x] Servis konzole u korisničkom režimu: jedini program koji dira serijski port
- [x] Unos sa tastature: PS/2 drajver u korisničkom režimu na x86_64, virtio-input na AArch64; američki i srpski latinični raspored (menja se sa Alt+Shift ili klikom na Traku, koja pokazuje US ili SR), pa se č, ć, ž, š, đ kucaju u Neo DOS-u i njegovom prozoru
- [x] Jednostavan servis za ekran (pikseli na ekranu; desk popunjava ekran koji da boot loader do 2560 x 1440, na PC-ju se prvo traži 1920 x 1080): servis u korisničkom režimu na x86_64 (VGA) i AArch64 (ramfb), isti program na obe
- [x] Blok uređaji (virtio, a na PC-ju NVMe, samo za čitanje osim ako je Neo disk) i sistem datoteka na disku u koji se može upisivati (datoteke se dodaju u ustar arhivu, pa je `tar` i dalje čita; slika za pokretanje je samo za čitanje)

### Komandna linija i radna površina · 2 od 2

- [x] Neo DOS, osnovni: izlistaj, prikaži, pokreni, upiši, kopiraj, preimenuj i obriši fajlove, skripte i startni niz, sat (`DATE`, `TIME`, datumi fajlova u `DIR`), alati za tekst (`SEARCH`, `FIND`, `HEAD`, `TAIL`, `WC`, `SORT`, `UNIQ`, `TAC`, `NUMBER`, `CMP`, `HEXDUMP`) i `CALC`, `REPEAT`, `WAIT`, `ALIAS`, `DU`, `NEWEST`, `CRC`, `MOVE`, `TREE`, `MORE`, `PROMPT`, `SAVECFG`, džokere, `TOUCH`, `REPLACE`, `SET` i `$ime`, `IF`, `FOR` i uređivač redova `EDIT` (upis na DH0: kad je disk upisiv; Neo DOS 0.6, sa volumenima BOOT: i DH0:, na obe arhitekture; red komande se uređuje strelicama, tasterima Home, End i Delete, a strelice gore i dole vraćaju ranije komande)
- [x] Prvi prozor na ekranu i pločica Sat (plan radne površine D0 do D3): prozor je nacrtan i vuče se mišem, a Sat otkucava, na obe arhitekture

### Spremno za saradnike · 2 od 5

- [x] Test podizanja jednom komandom, koji CI pokreće na svaku izmenu
- [x] Dnevnik napretka korak po korak
- [x] Uputstvo za saradnike: izgradnja, stil koda, kako se dodaje program ili servis (na srpskom i engleskom; seli se ovde zajedno sa kodom)
- [x] Izabrana licenca za kod: GNU GPL verzija 3 ili kasnija, za ovaj i za razvojni repozitorijum
- [x] Najmanje deset početnih zadataka kao issues, svaki sa jasnim testom: dvanaest, issue-i #3 do #14

## Posle M1

- **Put ka hardveru [u izradi]:** UEFI podizanje na pravim PC računarima (referenca: AMD Zen 2 i Intel Core 10. generacije), zatim Raspberry Pi 5 [lite] (i Pi 4). Očekivane performanse na tim mašinama: [FEATURES.sr.md, odeljak 4](FEATURES.sr.md#4-performanse-na-današnjem-hardveru-procena).
  - [x] Slika za podizanje na PC-ju (ISO za CD ili USB fleš): GRUB učitava Tvrđavu preko Multiboot2, na BIOS-u i UEFI-ju; testirano u CI-ju sa SeaBIOS-om i OVMF-om
  - [x] Radna površina na ekranu koji podesi učitavač (UEFI GOP ili VBE), testirano i bez ikakve VGA kartice
  - [x] USB tastatura i miš (xHCI kontroler, postavljanje uređaja, HID boot izveštaji, prekidi preko MSI ili MSI-X)
  - [x] Priprema za pravi PC: svi PCI busovi i visoki BAR-ovi, USB hubovi, ACPI tabele (procesori, rutiranje prekida, gašenje)
  - [x] Spremno za probe: USB uređaji se utiču i izvlače u radu (portovi na računaru i iza razdelnika), poruke pri pokretanju i USB i PCI uređaji na ekranu (`BOOTLOG`, `USB`, `PCI` u Neo DOS-u), vodič za probu i šablon za izveštaj ([REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md))
  - [x] Koraci 121 do 125 (28. novembar 2026): miševi i tableti u sopstvenom report protokolu (report deskriptori: ID izveštaja, 16-bitno pomeranje, točkić, apsolutne pozicije), USB krajnje tačke se resetuju posle zastoja; Ctrl, Alt, Shift i Neo taster stižu prozoru u fokusu uz svaki taster (Ctrl+C, Ctrl+X i ostali), numerička tastatura, Page Up i Down, F1 do F4; dugme za zatvaranje oslobađa memoriju prozora, drugi klik zatvara prozor programa koji ne odgovara; pokrenuta su sva jezgra procesora (ACPI MADT, INIT i SIPI, red poslova po jezgru sa krađom poslova, `CPU` u Neo DOS-u); framebuffer je write-combining (PAT) i kopira se po celim redovima
  - [x] Koraci 131 do 133 (29. novembar 2026), posle prvog izveštaja sa Threadripper-a: „Did you mean“ za pogrešno otkucane komande (BOOT.LOG pokreće BOOTLOG), MEM/AVAIL, TASKS/STATUS, VER; običan WRITE na BOOT: (samo čitanje) ide na DH0:; HELP prelomljen na 80 kolona
  - [x] Koraci 134 do 136 (29. novembar 2026): ENV: i ENVARC: u Neo DOS-u, po Amiginom: SETENV, GETENV, UNSETENV, ENV, ENVARC; ENVARC: na DH0: se učitava u ENV: pri svakom pokretanju i zaštićen je od DELETE, RENAME i MOVE (FORCE za izuzetak); SETENV SAVE čuva ceo ENV:
  - [x] Korak 137 (29. novembar 2026): VER pokazuje izdanje, datum i commit test builda, procesor i jezgro; VER <program> i VER ALL čitaju niz `$VER:` svakog programa, kao u AmigaOS-u
  - [x] Koraci 126 do 130 (29. novembar 2026): sopstveni blok za svaki procesor (njegov broj, TSS i `syscall` stek, preko `swapgs`), osnova za niti na svim procesorima; sopstvena slika za svaki prozor (prevlačenje je samo pomera, program ništa ne crta); prozor može postati sopstveni ekran i povući se nadole za naslovnu traku, kao na Amigi (kutijica ekrana, kutijica dubine, Neo+F, Neo+M, Neo+N); prozori skliznu u Traku kad se umanje i iskliznu nazad; Sto tastaturom (Neo+Tab, Neo+H, Neo+W)
  - [x] Korak 138 (29. novembar 2026): Restart u Neo meniju, Ctrl + oba Neo tastera restartuje kao Ctrl+Amiga+Amiga, prvo ACPI registar za reset
  - [ ] Prvo podizanje na pravim PC računarima
- **Genode na seL4 (odluka 0001) [u izradi]:**
  - [x] Neizmenjen Neo program radi kao Genode komponenta
  - [x] Portovi i poruke između Neo programa (server neo_ports)
  - [ ] Buđenje signalom, deljena memorija, ručke u porukama; zatim Neo DOS
- **Radna površina [u izradi]:** [gotovo] Dijana, logo i prva stanarka, živi na Traci (pozdravlja, njuška, spava, odgovara na klik, daje savet posle greške, kaže laku noć pri gašenju); [gotovo] prvi deo kompozitora (radna površina se crta u memoriji pa kopira na ekran, bez treperenja); [gotovo] pločica Merač (procesor, memorija, niti) ispod Sata i pločica Kalkulator; Neo meni na Traci (O sistemu, Pomoć, Ponovo pokreni, Laku noć); [gotovo] dugme za zatvaranje prozora, umanjivanje i spisak prozora na Traci; [gotovo] slika po prozoru, sopstveni ekrani koji se povlače za naslovnu traku (Amiga A10), klizanje u Traku, Sto tastaturom (Neo+Tab, H, W, F, M, N); sledi Polica i Traka, prevlačenje, Neo meni i paleta komandi, pa izgled Neo Srebro.
- **Fajlovi [lite]:** Ormar Pro (dva panela, pravila Magelan), Zgusni (formati kompresije), Btrfs i EROFS.
- **Svakodnevne aplikacije [lite]:** pregledač, kancelarija, pošta, Album (gThumb), Gramofon sa HippoPlayer-om, qBittorrent, prvo preko zrelih otvorenih projekata u Linux kutiji.
- **Igre [lite]:** SuperTuxKart, 0 A.D., Luanti, Frozen Bubble, Battle for Wesnoth preko Flatpaka; Arkada sa MAME-om, DOSBox-om, ScummVM-om, RetroArch-om; zatim naše Neo igre ([GAMES.sr.md](GAMES.sr.md)).
- **Otvoreni prevod [lite]:** desni klik na dokument, *Prevedi na…*, i dobijate ga na nekom od velikih svetskih jezika; LibreTranslate sa modelima Argos Translate, lokalno i bez mreže kad su jezički paketi preuzeti, bez Google-a i drugih servisa u oblaku ([FEATURES.sr.md](FEATURES.sr.md)).
- **Monitori i video zidovi [lite]:** jedan neprekidan sto preko monitora, prozori koji pamte svoj monitor, Pomeri na › Monitor 2, profili monitora, video zid i prikaz jednog prozora na projektoru; posle kompozitora i prvog drajvera ekrana koji nabraja monitore ([MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md)). Šta samo NBPOS radi je na listi [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md).
- **Pomoć [lite]:** korisnički vodič kao HTML i PDF već postoji u [guide/](../guide/html-sr/index.html) [gotovo]; program Pomoć, F1 i slike pravog ekrana dolaze sa radnom površinom ([HELP.sr.md](HELP.sr.md)).

## Ukupan napredak prema specifikaciji

Specifikacija procenjuje Neo Boing Platinum OS 1.0 na 5 350 čovek-meseci. Do sada urađeno kodiranje iznosi oko 7 210 inženjerskih sati, otprilike 45,1 čovek-meseci ili 0,84% te procene (posle koraka 137, 29. novembar 2026). To je seme jezgra i prva radna površina (sa Dijanom). Deo toga može biti zamenjen prelaskom na Genode na seL4, pa je ovo gornja granica.

## Konceptni hardver (odvojeno)

> Nije etapa sistema i ne koči ga. Neo 500, 2000 i 4000, ručni NeoPocket, Neo 100, Neo čipovi i FPGA jezgra su konceptni hardver, vizija za kasnije; Lite koristi softverske verzije svega što bi oni dodali ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)). Claude integracija je ideja za daleku budućnost, nije garantovano.
