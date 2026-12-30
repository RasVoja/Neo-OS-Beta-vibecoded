# Pregled vlasnikovih dodataka: da li svaki ima smisla za NBPOS, i kada?

*Neo Boing Platinum OS (NBPOS). Samo analiza, 2. decembar 2026: kod i ISO nisu menjani. English: [ADDITIONS-REVIEW.md](ADDITIONS-REVIEW.md).*

Stanje u trenutku pisanja: koraci 1 do 138 gotovi (ISO `S-138`, 30. novembar 2026). Koraci do **418** su već planirani, pa novi predlozi počinju od **419**. Grupe su iste kao u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (1: ono što koči test na vlasnikovom PC-ju, 2: ISO prekretnica, 3: podaci i pomoć, 4: teme i skinovi, 5: napredne ideje, 6: odvojeno).

## Odobreno, 3. decembar 2026: konačni brojevi koraka

Vlasnik je odobrio predlog. Koraci 419 do 430 su u međuvremenu zauzeti drugim planovima (SysInfo, Eye candy), pa odobreni koraci dobijaju nove brojeve, **572 do 581**. Dva predloga su izbačena kao duplikati: efekti Šok budućnosti su već plan Eye candy (koraci 425 do 435, [EYE-CANDY.sr.md](EYE-CANDY.sr.md)), a Šou režim po Hollywoodu je već Neo BASIC u Hollywood stilu (koraci 510 do 518). Tabela ispod još pokazuje brojeve iz prvog predloga; važi ova lista.

| Korak | Bio | Šta | Grupa | Oko |
| --- | --- | --- | --- | --- |
| 572 | 420 | Kristal izgled DJ Nicka, samo uz njegovu pismenu dozvolu i fajlove | 4 | 1 č-m |
| 573 | 421 | Izgled po programu u Centrali tema (MUI stil), `ENVARC:` | 4 | 1 č-m |
| 574 | 423 | Tačkasti izgled i svetleća traka na Traci (Nothing) | 4 | 1,5 č-m |
| 575 | 429 | Jaje `VOODOO` u Neo DOS-u, bez 3dfx crteža | 4 | 0,2 č-m |
| 576 | 430 | Slogan dana | 4 | 0,3 č-m |
| 577 | 422 | Dan bez mreže i Papir izgled (Mudita) | 5 | 1 č-m |
| 578 | 424 | Kalendar sa zumom vremena (Balmuda) | 5 | 1 č-m |
| 579 | 425 | Strana Energija u Meteru (Puma Phone) | 5 | 1 č-m |
| 580 | 426 | Warp3D i MiniGL u Amiga sloju | 5 | 3 č-m |
| 581 | 428 | ARM profil Neo Svuda, netestiran dok se ne javi ARM tester | 5 | 4 č-m |

Ukupno oko **14 čovek-meseci**, još nije u proceni od 5 350 č-m. Sledeći slobodan korak: 582.

**Dopuna, 23. decembar 2026** ([ADDITIONS-MAPPING.sr.md](ADDITIONS-MAPPING.sr.md)): 572 do 581 su sada u [FEATURES.sr.md](FEATURES.sr.md). Dva starija broja ispod su zastarela: Centrala tema je korak **439** (382 do 388 su Roots izgled), a Merač kao manometri je deo Mesingane radionice, sada korak **1040** (387 su zvuci Korenja i kutak 18+). Sledeći slobodan korak danas: **1324**.

## Kratak rezime

- **Već pokriveno, bez novog koraka:** teme uopšte, KDE, Intel Arc, OpenGL kao takav, MUI kao ideja alata. Sve je već u roadmapu; ova strana samo pokazuje korake.
- **Vredi dodati u 1.0 (12 novih koraka, 419 do 430, oko 19 čovek-meseci):** stil efekata Šok budućnosti, Kristal izgled DJ Nicka (treba njegova dozvola), izgled po programu na MUI način, Dan bez mreže (Mudita), Tačkasti izgled sa svetlima stanja (Nothing), kalendar sa zumom vremena (Balmuda), strana Energija (Puma Phone), Warp3D u Amiga sloju, Šou režim za Neo BASIC (Hollywood), ARM profil Neo Svuda, uskršnje jaje `VOODOO` i retro slogan dana.
- **Samo konceptni hardver (grupa 6):** fizička svetla nalik Glyph, solarno punjenje, NeoPocket sa E Ink ekranom i malo kućište nalik Balmudi. Ostaju u [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md).

## Stavka po stavka

| # | Dodatak | Za 1.0? | Šta Neo uzima | Faza | Inspirisano (naziv, platforma, godina) |
| --- | --- | --- | --- | --- | --- |
| 1 | **Teme** | Da, već planirano | Ništa novo: 148 do 149, 267, 285, 304 do 324, 376 do 385, 412 do 418 | Grupa 4 | Vidi [THEMES.sr.md](THEMES.sr.md) |
| 2 | **Efekti** (Šok budućnosti) | Da, kao opcija | **Korak 419**: jedan prekidač *Retro* ↔ *Šok budućnosti*; zum pri otvaranju i zatvaranju, umanjivanje u stilu lampe, pretapanje, žive senke, po želji „gumeni” prozori i klizanje između radnih stolova. *Manje pokreta* uvek pobeđuje; na Raspberry Pi 5 isključeno po podrazumevanju | Grupa 4, posle kompozitora | Compiz Fusion (Linux, 2006 do 2007); Genie umanjivanje (Mac OS X 10.0, Apple, 2001); KWin efekti (KDE 4.0, 2008); kompozicija u AmigaOS 4.1 (Hyperion, 2008) |
| 3 | **DJ Nick, Šok budućnosti / Kristal tema** | Da, samo uz pismenu dozvolu | **Korak 420**: Kristal izgled (stakleni prozori, Kristal zvučna tema koja već postoji, Dijana kao domaćin; Zmija je otpala 5. decembra 2026) za stil Šok budućnosti; dok ne stignu dozvola i originalni fajlovi, prazno mesto | Grupa 4, čeka dozvolu | Crystal tema DJ Nicka (Deetronic Design Studio, AmigaOS 4, 2013) |
| 4 | **Amiga MUI** | Da, ideja alata je planirana | Već postoji: Neo Kit kontrole 222 do 228, prozor kao podaci (THEMES S2), merači u Meteru 387. Novi **korak 421**: izgled svakog programa (kontrole, fontovi, boje, okviri) korisnik podešava u Centrali tema, čuva se u `ENVARC:` | Grupa 4, posle 383 | MUI podešavanja po programu (Stefan Stuntz, Amiga, 1993); Zune (AROS, 2000-te) |
| 5 | **KDE** | Da, već planirano | Ništa novo: KDE Connect (veza sa telefonom), udaljeni folderi u stilu KIO, Qt boje iz fajla teme za programe u Linux kutiji | Grupe 4 i 5 | KDE (1996), KDE Connect (2013) |
| 6 | **Balmuda** | Delimično | **Korak 424**: kalendar sa zumom vremena, jedna vremenska linija od sata do godine, točkićem ili štipanjem, u Kalendaru svakodnevnih programa. Malo zaobljeno kućište je konceptni hardver | Grupa 5 (svakodnevni programi) | BALMUDA Phone i njegov program Scheduler (BALMUDA, Japan, 2021) |
| 7 | **Mudita** | Da | **Korak 422**: *Dan bez mreže*: jedan prekidač ili raspored gasi mrežu, obaveštenja i vesti na zadate sate; alarmi i pozivi od omiljenih ostaju. Uz to miran *Papir* izgled pogodan za E Ink (bez animacija, malo iscrtavanja). Gradi na nivou Mira (404), ne ponavlja ga | Grupa 5 | Mudita Pure (Mudita, Poljska, 2021); offline režim Mudita Kompakt (2024); Light Phone II (2019) |
| 8 | **Nothing** | Da, izgled; svetla su koncept | **Korak 423**: *Tačkasti izgled*: font od tačaka, jednobojni vidžeti, jedan crveni akcenat; tanka svetleća traka na Traci za obaveštenja i napredak (na PC-ju na ekranu, LED tastature po želji preko OpenRGB). Prava Glyph svetla na kućištu idu u grupu 6 | Grupa 4 | Nothing Phone (1), Glyph Interface i tačkasti stil Nothing OS-a (Nothing, London, 2022) |
| 9 | **Puma Phone** | Delimično | **Korak 425**: strana *Energija* u Meteru: potrošnja (RAPL na x86, PMIC na Pi-ju), baterija ili UPS, profil *Eko*. Solarno punjenje je konceptni hardver (NeoPocket) | Grupa 5; hrani i red 14 | Puma Phone sa solarnim panelom (Sagem Wireless i Puma, 2010) |
| 10 | **OpenGL** | Da, već planirano | Ništa novo: Vulkan 1.4 kao osnova, OpenGL preko Zinka, put kompatibilnosti (OpenGL 2.1), korak 407 | Grupe 1 i 5 | Mesa Zink (2018) |
| 11 | **Warp3D** | Da, u Amiga sloju | **Korak 426**: Warp3D i MiniGL pozivi Amiga programa prevode se na OpenGL (pa na Vulkan preko Zinka); deo AmigaOS skupa funkcija (koraci 1003 do 1011 od 23. decembra 2026); odobreni broj je **580** (426 je pripao Eye candy-ju) | Grupa 5, posle AROS sloja | Warp3D (Haage & Partner, AmigaOS, 1998); MiniGL (Hyperion, AmigaOS, rane 2000-te, treba proveriti); Warp3D Nova (AmigaOS 4.1, 2016) |
| 12 | **Intel Arc** | Da, već prvi prioritet | Ništa novo: vlasnikova Arc B580 (xe drajver, Linux 6.12+), rezervna rezolucija 1920 × 1080, AV1 kodiranje u koracima 286 do 291 | Grupa 1 | Intel Arc Alchemist (2022), Battlemage B580 (decembar 2024) |
| 13 | **Hollywood** | Da, kao režim Neo BASIC-a | **Korak 427**: *Šou režim*: jedna skripta pravi prezentaciju, kiosk ili malu igru sa sprajtovima, zvukom i videom, i izvozi program za NBPOS i Linux. Sam Hollywood je komercijalan; njegova Linux verzija može da radi u Linux kutiji | Grupa 5, posle Neo BASIC-a 258 do 269 | Hollywood (Andreas Falkenhahn, Airsoft Softwair, Amiga, 2002); AmigaVision (Commodore, 1990); Scala Multimedia (Amiga, 1990-te) |
| 14 | **ARM za Afriku, Aziju i Latinsku Ameriku** | Da, ali ARM je **netestiran** | **Korak 428**: profil *Neo Svuda* na jeftinim ARM pločama: paket znanja bez mreže (Kiwix: Vikipedija i lekcije), ažuriranja sa USB fleša i male delta izmene na sporoj vezi, štednja podataka, jezički paketi prvo za svahili, hausa, joruba, amharski, hindi, bengalski, indonežanski, vijetnamski, španski, portugalski i kečua, jedan deljeni računar za učionicu, i strana Energija (425) za solarno ili baterijsko napajanje. Otvoreni prevod bez mreže ovde mnogo pomaže | Dokumentacija sada; kod u grupi 5 kad se javi ARM tester | One Laptop per Child XO (OLPC, 2007); Raspberry Pi (2012); Kiwix (2007); Endless OS (Endless, 2016); RACHEL server bez mreže (World Possible, 2010-te, treba proveriti) |
| 15 | **3dfx uskršnje jaje** | Da, malo | **Korak 429**: `VOODOO` u Neo DOS-u: rotirajući, nacrtani *Neo 3D* uvodni ekran u stilu 3D kartice iz 90-ih, rečenica *SLI: dve Dijane crtaju svaku drugu liniju*, i namig ka Glide retro režimu. Bez 3dfx logotipa i zaštićenih crteža | Grupa 4 (jaja) | Uvodni ekran 3dfx Voodoo Graphics (3dfx Interactive, PC, 1996); Voodoo2 SLI (1998) |
| 16 | **Retro slogani** | Da, malo | **Korak 430**: *slogan dana* u O sistemu, pri pokretanju i u jednom čuvaru ekrana, u duhu reklama iz 80-ih, sve Neo-ove sopstvene rečenice (Neo Zen i lajtmotiv ostaju kakvi jesu; Osternostalgie ima svoje rečenice u 412) | Grupa 4 | „Only Amiga makes it possible” (Commodore, 1980-te); „Power Without the Price” (Atari, 1985); reklame za Sinclair QL (1984) |

## Predlog faza

| Kada | Koraci | Zašto |
| --- | --- | --- |
| **Sada** (grupe 1 i 2) | nijedan novi | Prvo ide ISO test na vlasnikovom PC-ju (Arc B580) |
| **Uz teme** (grupa 4) | 419, 420, 421, 423, 429, 430 | Treba im kompozitor i Centrala tema (382 do 385); 420 čeka dozvolu DJ Nicka |
| **Svakodnevni programi i mir** (grupa 5, rano) | 422, 424, 425 | Mali, korisni na svakom PC-ju, bez novog hardvera |
| **Napredno** (grupa 5, kasnije) | 426, 427 | Prvo treba AROS sloj i Neo BASIC |
| **Kad se ARM testira** | 428 | ARM ostaje *netestiran, nepopravljen* dok se ne javi tester sa Pi 5 ili drugim ARM-om |
| **Konceptni hardver** (grupa 6) | nijedan | Glyph svetla, solarni panel, E Ink NeoPocket, malo kućište |

Novi koraci ukupno: oko **19 čovek-meseci** (419: 2, 420: 1, 421: 1, 422: 1, 423: 1,5, 424: 1, 425: 1, 426: 3, 427: 3, 428: 4, 429: 0,2, 430: 0,3). Još nisu dodati u procenu od 5 350 č-m. Kad ih odobriš, svaki ide uobičajenim putem: dokumentacija SR i EN, lista jedinstvenih / inspirisanih funkcija, roadmap, i demo strana i video na sledećoj prekretnici.
