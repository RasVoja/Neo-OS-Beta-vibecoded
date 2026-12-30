# Provera mapiranja: ADDITIONS-REVIEW i ostali docs prema roadmapu

*Neo Boing Platinum OS (NBPOS). Samo pregled, 23. decembar 2026: kod, ISO, roadmap i FEATURES nisu menjani. Provereno na `main` grani, 84ba1ed. English: [ADDITIONS-MAPPING.md](ADDITIONS-MAPPING.md).*

Šta je provereno:

- svaka funkcija iz [ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md) (SR i EN kažu isto);
- da li ima broj koraka u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (tu su i odeljci za 1.1 i 1.2) ili [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), ili korak na svojoj stranici plana;
- da li je u [FEATURES.sr.md](FEATURES.sr.md);
- ostatak `docs/`: funkcije opisane u tekstu bez koraka i brojevi koraka koji su upotrebljeni dva puta.

Posebni fajlovi ROADMAP-1.1 i ROADMAP-1.2 ne postoje; 1.1 i 1.2 su u ROADMAP-1.0 (grupa 6 i odeljci po verzijama). Otvoreni PR #275 (901 do 918) i #280 (950 do 959) nisu provereni.

## 1. ADDITIONS-REVIEW: svaka funkcija

| # | Funkcija | Gde je opisana | Korak | U FEATURES |
| --- | --- | --- | --- | --- |
| 1 | Teme uopšte | THEMES, ROADMAP-1.0 grupa 4 | 148, 149, 267, 285, 304 do 309, 316 do 324, 376 do 381, 439 do 441 | da |
| 2 | Efekti, stil Future Shock | EYE-CANDY | 425 do 435 (425 do 428 kodirani) | da (Eye candy, red Future Shock) |
| 3 | Kristal izgled DJ Nicka (treba pismena dozvola) | ROADMAP-1.0 grupa 4 | 572 | da |
| 4 | Izgled po programu u Centrali tema (MUI) | ROADMAP-1.0 grupa 4 | 573 | **ne** |
| 4a | Neo Kit gedžeti (MUI kao ideja alata) | ROADMAP-1.0 grupa 2 | 222 do 228 | da |
| 4b | Prozor opisan kao podatak (THEMES S2) | THEMES, NEO-BASIC | 269 | da |
| 4c | Meter kao manometri (pregled kaže "korak 387") | RETROFUTURE B4 | 382 u RETROFUTURE, ali 382 do 388 su sada Roots, vidi odeljak 3 | da (Brass Works) |
| 5 | KDE: KDE Connect, udaljene fascikle, Qt boje iz teme | ROADMAP-1.0, 1.1 i 1.2 | 730 (veza s telefonom, 1.1), 750 (Qt i GTK u Neo izgledu, 1.2) | da (KDE Connect) |
| 6 | Kalendar sa zumom vremena (Balmuda) | ROADMAP-1.0 grupa 5 | 578 | **ne** |
| 7 | Dan bez mreže i Papir izgled (Mudita) | ROADMAP-1.0 grupa 5 | 577 (nivo Mirno je 404, REQUIREMENTS) | **ne** |
| 8 | Tačkasti izgled i svetlosna traka na Traci (Nothing) | ROADMAP-1.0 grupa 4 | 574 | **ne** |
| 8a | Prava Glyph svetla na kućištu | CONCEPT-COMPUTER, grupa 6 | NEMA (koncept hardver) | ne |
| 9 | Strana Energija u Meteru (Puma Phone) | ROADMAP-1.0 grupa 5 | 579 | **ne** |
| 9a | Solarno punjenje | CONCEPT-COMPUTER, grupa 6 | NEMA (koncept hardver) | da (deo o konceptu) |
| 10 | OpenGL preko Zink-a, put kompatibilnosti | GRAPHICS, REQUIREMENTS | 333 do 336, 407, 661 | da (Neo RTG) |
| 11 | Warp3D i MiniGL u Amiga sloju | ROADMAP-1.0 grupa 5 | 580 (zavisi od AmigaOS skupa funkcija, koji nema broj) | **ne** |
| 12 | Intel Arc | ROADMAP-1.0 grupa 1, 1.1 | 333 do 336, 634, 286 do 291 | da |
| 13 | Hollywood, režim Predstava | NEO-BASIC | 510 do 518 (otpao kao poseban korak) | da |
| 14 | Neo svuda (Neo Everywhere), ARM profil | ROADMAP-1.0 grupa 5 | 581 (netestirano dok ARM tester ne javi) | **ne** (FEATURES ima *Neo Anywhere*, drugu stavku, 345 do 354) |
| 15 | Uskršnje jaje `VOODOO` | ROADMAP-1.0 grupa 4 | 575 | **ne** |
| 16 | Slogan dana | ROADMAP-1.0 grupa 4 | 576 | **ne** |
| 16a | E Ink NeoPocket, malo kućište u stilu Balmude | CONCEPT-COMPUTER | NEMA (koncept hardver) | da (deo o konceptu) |

**Odgovor za pregled:** da, sve što je vlasnik odobrio 3. decembra 2026 je u roadmapu (572 do 581, SR i EN). Nedostaje **FEATURES**: osam od deset odobrenih koraka (573 do 581 bez 572) tamo nije navedeno. Samo koncept hardver nema korak, kako je i dogovoreno.

Dve stare reference u ADDITIONS-REVIEW su zastarele: "Centrala tema 382 do 385" je sada **439** (382 do 388 su Roots), a "Meter manometri 387" je sada zvuci Korenja i kutak 18+ (387). Centrala tema (439) takođe nedostaje u FEATURES.

## 2. Ostali docs: funkcije opisane u tekstu bez koraka

| Funkcija | Gde je opisana | Verzija | Korak |
| --- | --- | --- | --- |
| Više monitora i video zidovi | MULTI-MONITOR, ROADMAP-1.0 grupa 5 | 1.0 | NEMA ("još bez broja", 18 č-m) |
| AmigaOS skup funkcija (AROS sloj, Zune, Wanderer, Directory Opus 5, FS-UAE) | AMIGA, ROADMAP-1.0 grupa 5 | 1.0 | NEMA ("još bez broja", 106 č-m) |
| Klasični Mac izgled i programi | CLASSIC-MAC, SYSTEM7-REFERENCE | 1.0 | NEMA ("još bez broja", 13 č-m) |
| Ikone sa `.info` fajlovima i tool types | ROADMAP-1.0 poslednja grupa | kraj 1.0 | NEMA |
| Animacije diskova i sitne zabavne sitnice | ROADMAP-1.0 poslednja grupa | kraj 1.0 | NEMA |
| Chronos snimci, "nazad na juče" (`CHRONOS:`) | FEATURES, PLAN9 | 1.0 | NEMA |
| Dečja soba kao profil | KIDS | 1.1 (uz profile) | NEMA (samo delovi u 741, 743, 895) |
| Profili korisnika: dečji, običan, pro | ROADMAP-1.0 tabela veličina | 1.1 | NEMA (4 do 6 č-m) |
| Language, Application i Theme SDK | ROADMAP-1.0 tabela veličina, WIZARDS | 1.1 | NEMA (16 do 30 č-m) |
| Pun nativni office nad LibreOfficeKit-om | ROADMAP-1.0 tabela veličina, neo-1.1 spisak | 1.1 | NEMA (oko 92 č-m; DOCX i ODT u Peru su Perova polovina 766, u 1.0) |
| Pro izdanja na ArtCraft-u (FilmCraft i PhotoCraft by ArtCraft) | ROADMAP-1.0, ROADMAP-1.3 | 1.1, Neo GUI u 1.3 | 1027, 1324 do 1326 (imena odlučena 24. decembra 2026) |
| Otvoreni prevodilac desnim klikom | FEATURES 3 | 1.0 | NEMA (samo NPU deo u 642) |
| Pasijans i Minolovac, osnovna igra Kristal | GAMES | 1.0 (Lite) | NEMA |
| Warblade Neo | GAMES | kad bude licence | NEMA |
| Promena jezika uživo, Neo Studio, Neo Oživi, ReactOS kutija, Lite na telefonima, izvoz za Android i iOS, Gecko i Chromium, stavka za Steam | ROADMAP-1.0 grupa 6, ROADMAP-1.3 | 1.2 | NEMA (64 do 131 č-m) |
| Neo Retro i686 | ROADMAP-1.0 grupa 6, INSTALLER | ideja | NEMA |
| BeOS: žive pretrage (H5), vektorske ikone HVIF (H8), Media Kit graf (H9), MIME sa omiljenim programima (H10), pošta kao pretrage (H11) | BEOS-HAIKU | 1.0 | NEMA |
| RISC OS: programi kao fascikle `!App` (R4), RISC OS u Arkadi (R7) | RISC-OS | za procenu | NEMA |
| Amithlon i Umilator | ADVANCED | beleška o dizajnu | NEMA |
| Most ka školskom serveru (Moodle, Nextcloud) | LEARNING | ideja | NEMA |
| Mozak u Neo meniju, ideja za 1.2 | BRAIN | ideja 1.2 | NEMA |
| Uskršnje jaje "milioneri" | ROADMAP-1.0 (napomena uz 867 do 877) | tekst odlučen 24. decembra 2026 | **1020** |

Mapirano, ali vredi znati: VideoCraft (HandBrake), PDF alati u Listaj, Vreme i Kolekcija su u **168 do 189**; Theme kit, zvuk i pokret, Srbija, Jugonostalgija, Neo Zen, vidžeti i snimač ekrana imaju korake na svojim stranicama, ne u tabelama ROADMAP-1.0 (po pravilu iz njegovog reda 42).

## 3. Brojevi koraka upotrebljeni dva puta

| Koraci | Prva upotreba | Druga upotreba |
| --- | --- | --- |
| 382 do 388 (389) | RETROFUTURE: Brass Works, Anarcho, skinovi, Prosledi dalje, Biblioteka, Trezor, Košnica i Stanica, zine režim | RASTA-THEME: Roots (382 do 386 delom kodirani) |
| 420 do 422 | REQUIREMENTS: Neo ASIO, ASIO podešavanja, WineASIO i VST 3 | SYSINFO-BENCH: BENCH (kodirano) |
| 425 do 427 | THEME-KIT: theme kit, skinovi, red pri podizanju | EYE-CANDY: motor efekata, profili, GPU klasa (kodirano) |
| 510 do 514 | CRUNCH: Intelligent crunch | NEO-BASIC: Neo BASIC u Hollywood stilu |
| 168 do 189 i 960 | Školsko zvono u Zajedno i svakodnevnim programima (PROGRESS) | Školsko zvono kao korak igre 960 u 1.3 |

Kodirana strana zadržava svoj broj. Druga strana treba nove brojeve od sledećeg slobodnog (972 posle ROADMAP-1.3, ili posle PR #280). Ovde ništa nije prenumerisano.

## Urađeno 23. decembra 2026

Vlasnik je rekao *„Add steps, update readme and other doc files”*. Svaka funkcija iz odeljka 2 sada ima korak, **1001 do 1039**, a BeOS ideje H5 i H8 do H11 i RISC OS ideje R4 i R7 dobile su **1059 do 1065** (vlasnik: *„Add all”*); samo Amithlon i Umilator (beleška o dizajnu) nemaju korak. Četiri sudara iz odeljka 3 pomerena su na **1040 do 1058**; Školsko zvono je samo 960. 573 do 581 i Centrala tema su u FEATURES. Pune tabele: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), *Verzije 1.0 do 1.3: funkcije koje nisu imale korak*. Sledeći slobodan korak: **1324**.

## 4. Predlog sledećih koraka (odlučuje vlasnik)

| # | Predlog |
| --- | --- |
| 1 | Dodati 573 do 581 i Centralu tema 439 u FEATURES (SR i EN) |
| 2 | Prenumerisati drugu stranu četiri sudara iz odeljka 3 |
| 3 | Dati brojeve stavkama za 1.0 bez koraka (monitori, AmigaOS skup, Klasični Mac, `.info` ikone, sitnice za diskove, Chronos, Otvoreni prevodilac, paket Pasijans) |
| 4 | Odlučiti koje BeOS i RISC OS ideje (H5, H8 do H11, R4, R7) dobijaju korake, a koje otpadaju |
| 5 | Ispraviti dva stara broja u ADDITIONS-REVIEW (382 do 385 → 439, 387 → RETROFUTURE B4) |

## Ponovo provereno 25. decembra 2026

Vlasnik je pitao: *„proveri da li imamo još planiranih funkcija bez koraka.”* Tabela u odeljku 2 i dalje piše NONE u mnogim redovima, ali ti redovi su 23. decembra 2026 dobili korake 1001 do 1065 (vidi „Urađeno 23. decembra 2026”). Posle novog prolaza kroz docs, ovo su bile jedine planirane stvari bez koraka; vlasnik je zatim rekao *„Dodeli korake svim ovim idejama”*, pa su sada 1397 do 1406:

| Šta | Gde | Verzija | Stanje |
| --- | --- | --- | --- |
| Font Neo System | SYSTEM7-REFERENCE.sr.md | 1.0 | **sada korak 1397** (0.1 kodiran) |
| Amithlon i Umilator | ADVANCED.sr.md | 1.2 | **korak 1399** (Amithlon start) |
| Pravi NBPOS u kartici pregledača (x86_64 emulator u WebAssembly-ju) | BASIC-EXPORT-PROPOSAL.sr.md | 1.3 | **korak 1400** |
| Neo BASIC plejer na AROS-u | BASIC-EXPORT-PROPOSAL.sr.md | 1.3 | **korak 1401** |
| Lokalni dodatak za Neo asistenta, istreniran na tvojim dokumentima | BRAIN.sr.md | 1.2 | **korak 1402** |
| Dodatni klasični Mac fontovi u `FONTS:` (Sysfont, OFL; ChiKareGo2, CC BY) | SYSTEM7-REFERENCE.sr.md | 1.0, ako vlasnik želi | **korak 1398**, kodirano |
| Konceptni hardver (Glyph svetla, solarno punjenje, E Ink NeoPocket) | CONCEPT-COMPUTER.sr.md | konceptni hardver | **koraci 1403 do 1405**, odvojeno od OS-a |

Otvorena pitanja bez koraka (odluke, ne funkcije): slogan Sobe 2.5D, moto Pitaj Neo, devet pitanja o rečima iz TRANSLATION-REVIEW.sr.md.
