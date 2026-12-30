# Napredne funkcije: dublje ideje, neke za 2.0

[English](ADVANCED.md) · **Srpski** · Plan, 28. novembar 2026.

Ovih jedanaest ideja došlo je iz diskusije i teže su od većine plana: neke zalaze duboko u pokretanje sistema, neke traže mnogo posla oko kompatibilnosti. Sve su **[1.0]** (samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban). X1 je u 1.0 od 10. decembra 2026 (ranije materijal za 2.0; prvo traži Linux kutiju); ostale mogu stići i pre 1.0 ako bude vremena. Gde deo već postoji u planu, red to kaže i računa se samo novi deo.

Zasluge navodimo što poštenije možemo; gde detalj originala još treba proveriti, red to i kaže.

| # | Funkcija u NBPOS-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| X1 | **AxRT: AROS programi kao Neo programi** (1.0) | AROS i AmigaOS programi **prevedeni iz izvornog koda** uz AxRT runtime rade na Neo-u kao obični programi, bez emulatora: otvaraju Neo prozore i vide Neo volumene. To je brži put do sloja AmigaOS API-ja (A1 u [AMIGA.sr.md](AMIGA.sr.md)); stari 68k programi bez izvornog koda i dalje rade u FS-UAE (A8). AxRT je pod AROS Public License, pa ide kao zaseban program | AxRT, AROS runtime za Linux (oko 2019-2020; autora i godinu treba proveriti); AROS koji radi na Linux-u (od 1990-ih) | Wine pokreće Windows programe bez emulatora; Darling za macOS programe |
| X2 | **Meni pri pokretanju držanjem tastera** | Drži **Esc** (ili oba dugmeta miša, kao na Amigi, ili dug pritisak na ekranu osetljivom na dodir) dok se vidi Neo uvodna slika: meni sa uređajem za pokretanje, prethodnim sistemom (A ili B), **Bezbednim pokretanjem** (bez stavki za pokretanje, podrazumevana tema, 1920x1080), **Prikaži svaki red** (opširno pokretanje), **Pokreni kao poslednji put kad je radilo** i Uređivačem pokretanja (X3) | Amiga Early Startup Control, oba dugmeta miša pri uključivanju (Kickstart 2.0, 1990); Mac Startup Manager, drži Option (doba Mac OS X-a) | Windows F8 bezbedni režim (Windows 95, 1995), GRUB meni uz Shift |
| X3 | **Neo uređivač pokretanja** | Pokretanje sistema ostaje jedan čitljiv tekstualni fajl, `S:Startup-Sequence`, plus `S:User-Startup` za korisnikove redove. Uređivač prikazuje svaki red kao stavku: šta montira, koji servis ili program pokreće, **koliko sekundi košta**, prekidač za isključivanje, *Pokreni kasnije* (kad se sto već pojavi) i prevlačenje za redosled. Svaka promena se čuva, pa meni pri pokretanju može da se vrati na poslednje pokretanje koje je radilo | AmigaOS `S:Startup-Sequence` (1985), `User-Startup` i `WBStartup` (AmigaOS 2.0, 1990) | Windows msconfig (1998) i kartica *Pokretanje* u Task Manager-u (2012), `systemd-analyze` (2010), macOS Login Items |
| X4 | **Stack & Tile** | Prevuci jezičak prozora na drugi prozor i postaju jedan prozor sa dve kartice (**Stack**); drži Super i prisloni dva prozora ivicom i pomeraju se i menjaju veličinu kao jedan (**Tile**); grupa se može sačuvati sa Projektom. Ne treba poseban menadžer prozora za slaganje, a za one koji ovo ne koriste ništa se ne menja. Opisano kao H3 u [BEOS-HAIKU.sr.md](BEOS-HAIKU.sr.md); ovaj korak to kodira | Haiku Stack & Tile (Haiku, 2010-te; počelo kao studentski projekat, detalj treba proveriti); BeOS jezičci prozora koji klize (1990-te) | Windows Snap (2009) i Snap Layouts (2021), kartice prozora u macOS-u (2016), kartice u Fluxbox-u |
| X5 | **Sistemsko iscrtavanje fontova** | Jedan servis za fontove za svaki Neo program i za Linux kutiju: glačanje ivica (sivo ili po podpikselima), hinting (bez, blag, pun), blago podebljanje tankih poteza, po ekranu i po razmeri, podešeno jednom u Podešavanja › Fontovi. Srpski kako treba: kad je izabran srpski jezik, kurzivna ćirilična б, г, д, п, т dobijaju srpske oblike (OpenType `locl`) | FreeType (1996) i HarfBuzz (2000-te); Amiga konturni fontovi preko `bullet.library` (AmigaOS 2.04, 1991); MorphOS mašina za fontove (detalj treba proveriti) | Windows ClearType (2000), glačanje fontova u macOS-u |
| X6 | **Poseban ekran za program** | Program može da zatraži **svoj ekran** (svoju rezoluciju, boje i osvežavanje) umesto prozora na zajedničkom stolu: Arkada, NeoFilm pregled preko celog ekrana, igre, prezentacija. Povlačenje ekrana (A10 u [AMIGA.sr.md](AMIGA.sr.md)) ga spušta da se vidi sto iza; Super+M ide na sledeći ekran | Amiga posebni ekrani u Intuition-u (AmigaOS 1.0, 1985), koje je MorphOS zadržao | macOS prostori preko celog ekrana (2011), virtuelne radne površine u X11 menadžerima prozora |
| X7 | **Jedna skripta upravlja svakim programom** | Svaki Neo program već ima **Lux port** ([FEATURES.sr.md](FEATURES.sr.md)). Most omogućava da Neo DOS skripta ili Lua skripta dohvati otvorene programe po imenu: `ADDRESS PERO OPEN "HOME:Izveštaj"`, pa `ADDRESS PISMO SEND TO "Marko"`. **Gledaj me** snima ono što radiš u programu kao skriptu koju možeš da pročitaš i izmeniš. Brava pita prvi put kad skripta jednog programa upravlja drugim | ARexx (Vilijam S. Hejvs, Amiga, 1987; uz AmigaOS 2.0, 1990); Lua skripte na MorphOS-u (detalj treba proveriti); snimanje u AppleScript-u (1993) | macOS Automator *Watch Me Do* (2009), Windows PowerShell COM skripte |
| X8 | **Mrežno štampanje bez drajvera** | Štampači na mreži (IPP Everywhere, AirPrint) sami se pojave kao ikone `PRT:` na stolu; ništa se ne instalira na svakom računaru. Jedan Neo računar može da deli svoj USB štampač sa celom učionicom, a Školska klupa nastavniku pokazuje red štampanja odeljenja | AmigaOS uređaji `PRT:` i `PAR:` (1985); mrežni uređaji za štampač u stilu `NETPAR:` na Amigi i MorphOS-u (detalj treba proveriti); CUPS (1999), IPP Everywhere (2013) | Apple AirPrint (2010), Mopria (2013) |
| X9 | **Unija foldera koja se vidi** | Montiranje unije i pogled po programu već su u planu (Plan 9 koraci 160 do 167, [PLAN9.sr.md](PLAN9.sr.md)). Ovo dodaje vidljivi deo: u Ormaru Pro folder unije ima malu oznaku složenih slojeva, a *Prikaži slojeve* kaže koji fajl dolazi iz sistema, teme, od korisnika ili sa mreže. U Bravi se pogled svakog programa može otvoriti kao folder: ono čega nema u njemu za taj program ne postoji | Plan 9 from Bell Labs union direktorijumi (1992); AmigaOS `ASSIGN ADD` (AmigaOS 2.0, 1990) | UnionFS (2004), Linux overlayfs (2014) |
| X10 | **Neo mrežni disk** | Folder na NAS-u, Raspberry Pi-ju ili drugom NBPOS računaru montira se kao ikona diska sa imenom (`PI:`, `NAS:`) preko `p9fs`, 9P prenosa koji je već u planu ([PLAN9.sr.md](PLAN9.sr.md)); NBPOS računari i Pi ploče na kućnoj mreži nalaze se sami, a gde nema 9P koristi se SMB. Ključevi iz Ključara; Brava navodi vezu | Plan 9 9P protokol (1992); RISC OS ShareFS (Acorn, rane 1990-te; godinu treba proveriti) | SMB i deljeni folderi u Windows-u, NFS (1984), Apple AFP |
| X11 | **Neo Starter Pack** | Posle instalacije, prvo pokretanje postavlja nekoliko običnih pitanja, svako se može preskočiti: ime i nalog, mreža, koliko privatnosti (nivo Brave), koje pakete uzeti iz Riznice (Škola, Kancelarija, Stvaranje, Retro, Programer), tema, i moto ili koan kojim te Dijana pozdravlja. Ništa se nikud ne šalje | Chrysalis, paket softvera MorphOS zajednice (godinu treba proveriti); podešavanje pri prvom pokretanju u Ubuntu-u (GNOME Initial Setup, 2010-te) | macOS Setup Assistant (2001), Windows OOBE |

## Demo i video

`docs/html/sr/demo/neo-napredno.html` (EN: `neo-advanced.html`) i video `docs/video/sr/NBPOS-napredno-sr.mp4` (EN: `NBPOS-advanced-en.mp4`), sa oznakom „plan, još nije kodirano”.

## Koraci kodiranja i procena

Posle koraka 232 ([INSTALLER.sr.md](INSTALLER.sr.md)):

| Korak | Posao |
| --- | --- |
| 233 | AxRT kao zaseban program; tri AROS programa prevedena i pokrenuta u Neo prozorima (1.0, posle Linux kutije) |
| 234 | Meni pri pokretanju: provera držanog tastera na uvodnoj slici, bezbedno pokretanje, opširno pokretanje, prethodni sistem, *poslednji put kad je radilo* |
| 757 | Meni za start Neo loader-a kao GRUB: spisak sa trakom, strelice, Enter, odbrojavanje, podrazumevana stavka, Windows i UEFI podešavanja kao stavke (urađeno 16. decembra 2026, vidi dole) |
| 806 | Meni za start u Neo izgledu: Dijanin logo, Neo boje, stavke na engleskom i srpskom, odbrojavanje kao traka; K prebacuje na klasičan meni (urađeno 16. decembra 2026, vidi dole) |
| 235 | Neo uređivač pokretanja: `S:Startup-Sequence` i `S:User-Startup`, sekunde po redu, uključi i isključi, pokreni kasnije, istorija **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by. Sekunde po redu kodirane (18. decembar 2026).** |
| 236 | Stack & Tile u kompozitoru i Neo Kit-u, grupe sačuvane sa Projektima |
| 237 | Servis za fontove: FreeType i HarfBuzz podešavanja za Neo Kit i Linux kutiju, srpski `locl` oblici |
| 238 | Poseban ekran: zahtev za ekran u Neo Kit-u, koriste ga Arkada i NeoFilm, uz povlačenje ekrana |
| 239 | Most za skripte: `ADDRESS` u Neo DOS-u, Lua veza sa Lux portovima, pitanje Brave |
| 240 | *Gledaj me* snimač za Lux skripte |
| 241 | Mrežno štampanje: pronalaženje IPP Everywhere i AirPrint štampača, ikone `PRT:`, deljenje USB štampača, red štampanja odeljenja |
| 242 | Unija foldera u Ormaru Pro (oznaka slojeva, *Prikaži slojeve*) i pogled po programu u Bravi |
| 243 | Neo mrežni disk: pronalaženje na kućnoj mreži, `p9fs` montiran kao ikona diska, SMB kao rezerva |
| 244 | Neo Starter Pack: pitanja pri prvom pokretanju, paketi iz Riznice, moto ili koan |

Oko **22 čovek-meseca** novog posla: AxRT 6, meni pri pokretanju 1, uređivač pokretanja 1,5, Stack & Tile 2, fontovi 1,5, posebni ekrani 1,5, most za skripte i Gledaj me 3, mrežno štampanje 2, pogled na uniju 1, mrežni disk 1, Starter Pack 1,5. Samo montiranje unije, pogled po programu i `p9fs` ostaju računati u [PLAN9.sr.md](PLAN9.sr.md).

**Jedinstvena funkcija 21** ([UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md)): pokretanje sistema koje možeš da pročitaš, izmeniš i vratiš.

## Meni za start kao GRUB (korak 757, 16. decembar 2026)

Vlasnik, 12. decembar 2026: *"Ukini Windows boot iz Neo menija, samo može da napravi gluposti. Zameni sa Restartuj PC, ne idi u Neo. Uradi meni slično GRUB-u, a ne samo kao tastere (može da ostane i to)."* Urađeno:

| Šta | Pre | Sada |
| --- | --- | --- |
| Meni za start Neo loader-a (instalirani Neo, Secure Boot stik) | redovi 1 do 4, samo tasteri sa brojevima | okvir sa stavkama i **svetla traka** na izabranoj; **strelice gore i dole, Home, End** je pomeraju, **Enter** pokreće, **1 do 6** i dalje odmah pokreću stavku |
| Odbrojavanje i podrazumevana stavka | 10 s, bilo koji taster zaustavlja | isto; red ispod okvira kaže koja stavka kreće i za koliko sekundi, a posle tastera *Count stopped* |
| Stavke | Neo, samo tekst, samoprovera, Windows | Neo, samo tekst, samoprovera, **Neo sa restartom kroz BIOS** (kao 4. stavka GRUB-a), Windows (kad je na disku), **UEFI podešavanja firmvera (BIOS)** (kao GRUB `fwsetup`, kad ih firmver nudi) |
| Traka menija › Neo | *Restartuj u Windows* | **Restartuj računar (kroz BIOS)**: `RESTART FULL`, bez toplog skoka u Neo; računar dolazi do menija za start, gde je Windows jedna stavka. `DUALBOOT WINDOWS` ostaje u Neo DOS-u za one koji ga žele |

Inspired by: GRUB 2 meni (GNU, 2009), rEFInd (Roderick W. Smith, 2012), Amiga Early Startup Control (Kickstart 2.0, 1990). Srpski ugao: red sa uputstvom ispod okvira je na engleskom i srpskom. Kod: `loader/src/main.rs`, `user/display/src/main.rs`; test: `scripts/test-usb-x86_64.sh` (dole, dole, Enter bira samoproveru). Pravi računar: [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md) 4at.

## Meni za start u Neo izgledu (korak 806, 16. decembar 2026)

Vlasnik, 16. decembar 2026: *"Da li ovo može da izgleda malo lepše od GRUB-a, recimo vizuelno lepši meni u Neo stilu?"*

![Meni za start u Neo izgledu](img/start-menu-neo-look.png)

| Šta | Korak 757 (klasičan) | Korak 806 (Neo izgled, podrazumevan) |
| --- | --- | --- |
| Ekran | tekstualni ekran firmvera, crn | crta ga loader: noćnoplavi prelaz (boje logoa) |
| Vrh | jedan žuti red | **Dijanin logo** (varijanta C, kao na ekranu pokretanja), *Neo Boing Platinum OS*, *start menu · meni za start* |
| Stavke | okvir, samo engleski | **zaobljen panel** sa platinastom ivicom; svaka stavka na **engleskom**, a ispod na **srpskom**; **pločica sa brojem** (taster koji je odmah pokreće) |
| Izabrana stavka | obrnute boje | **plava zaobljena traka** sa **crvenom tačkom Dijaninog šala** |
| Podrazumevana | *(default)* | *default · podrazumevano* u boji njenog krzna |
| Odbrojavanje | *... starts in 10 s.* | **traka koja se prazni** sa crvenom tačkom na kraju, *Starts in 7 s · Kreće za 7 s* |
| Tasteri | strelice, Home, End, Enter, 1 do 9 | isto, plus **K** (*klasičan*, ili **C**) za klasičan meni |

- **K ili C** prebacuje između dva izgleda na istoj stavci i pamti izbor u firmveru (UEFI promenljiva `NeoStartMenu`, Neo GUID `B0C8A6E2-6E65-4F00-8A1B-4E424F534D4E`); ništa se ne piše ni na jedan disk.
- Iz Nea: `DUALBOOT MENU` kaže koji je izgled postavljen; `DUALBOOT MENU NEO`, `CLASSIC` ili `SWITCH` ga menjaju (srpske reči: `MENI NEO`, `KLASICNI`, `PREBACI`). Traka menija › Neo › *Izgled menija za start (Neo / klasičan)* pokreće `DUALBOOT MENU SWITCH`.
- Klasičan meni se sam pojavi kad firmver ne da ekran po kome se može crtati (nema GOP frame buffer-a, ili je manji od 640 x 480). Neo izgled crta u modu u kome je firmver (2x na 1920 x 1080 i više), a Fortress posle i dalje postavlja Full HD.
- Testovi su isti: sa `\boot\default.txt` meni je običan tekst i ništa ne čeka.
- Prvo AMD64: loader je UEFI x86_64 program; na ARM-u `DUALBOOT MENU` kaže da UEFI podešavanja pokretanja dolaze kasnije.
- GRUB meni na samom stiku (običan ISO, Secure Boot isključen) ostaje kakav je: čeka samo 1 sekundu.

Inspired by: rEFInd (Roderick W. Smith, UEFI, 2012), Haiku boot menu (2009), Apple Startup Manager (Intel Macs, 2006), GRUB 2 gfxmenu themes (2009), AmigaOS Early Startup Control (Kickstart 2.0, 1990), Plymouth (Linux, 2008). Srpski ugao: svaka stavka ima svoj srpski red, a **K** (*klasičan*) radi pored C. Kod: `loader/src/look.rs` (novo), `loader/src/main.rs`, `fortress/src/efi.rs` (`start_menu`), `fortress/src/syscall.rs` (poziv 37 `menu`), `user/neodos/src/install.rs` (`DUALBOOT MENU`), `user/display/src/main.rs` (stavka menija).

## Iz OS-9 (dodato 29. novembra 2026)

**OS-9** firme Microware (sa Motorolom, za 6809, 1979; OS-9/68000 od 1983) je mali višezadaćni sistem za rad u realnom vremenu sa naredbama nalik Unix-u. Radio je na Tandy Color Computer-u (OS-9 Level II, 1986), u fabrikama i u Philips CD-i plejerima (1991), a živi i dalje u otvorenom NitrOS-9. Njegove najbolje ideje tiču se **modula** i **procesa**, i uklapaju se u NBPOS bez novog programa. Zasluge navodimo što poštenije možemo; gde detalj još treba proveriti, red to i kaže.

| # | Gde u NBPOS-u | Šta dobija | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| X12 | **Moduli provereni pre upotrebe: provera drajvera** | Svaki drajver, biblioteka i deo programa je modul sa zaglavljem (ime, vrsta, verzija, veličina) i kontrolnim zbirom, a u Neo-u i potpisom. Ništa se ne učitava dok provera ne prođe; oštećen ili izmenjen modul se odbija uz poruku rečima. Provera hardvera u Instaleru ([INSTALLER.sr.md](INSTALLER.sr.md)) koristi zaglavlja da kaže koji drajver odgovara kom uređaju pre nego što se išta instalira | OS-9 memorijski moduli sa zaglavljem i CRC-om, koje kernel proverava pre upotrebe (Microware, 1979) | potpisani moduli Linux kernela (2012), potpisivanje drajvera u Windows-u |
| X13 | **Jedna kopija, mnogo korisnika: deljeni moduli** | Modul koji koristi više programa (Datatype, klasa Neo Kit-a, paket proširenja za Neo BASIC) je u memoriji jednom; svaki program se *poveže* sa njim, a oslobađa se kad se poslednji *odveže*. Domar dobija karticu **Moduli**: ime, verzija, koliko programa ga koristi, memorija. Neo DOS dobija `MDIR` | OS-9 deljeni moduli sa brojačem veza, `link`, `unlink`, `mdir` (Microware, 1979) | deljene biblioteke (`.so`, `.dll`); AmigaOS biblioteke sa brojačem otvaranja (1985) |
| X14 | **Imenovani deljeni podaci između pločica i programa** | Pored poruka (SymbOS ideja S1 u [THEMES.sr.md](THEMES.sr.md)), dva zadatka mogu da dele **imenovani modul podataka**: `VREME.PODACI` piše pločica Vreme, a čitaju pločica Sat i Traka, bez kopiranja. Brava odlučuje ko sme da čita ili piše; mala obaveštenja i dalje idu porukama, veliki podaci u imenovanom modulu | OS-9 moduli podataka koji se nalaze po imenu (Microware, 1979, detalje treba proveriti) | POSIX imenovana deljena memorija (`shm_open`, 1993), BeOS oblasti (1995) |
| X15 | **Zadaci u grupama** | Domar i Neo DOS `TASKS` prikazuju zadatke u tri grupe, **Sistem**, **Tvoji** i **U pozadini**, sa vlasnikom, grupom i prioritetom iz opisa svakog zadatka; odmah vidiš šta je tvoje da zaustaviš, a šta pripada sistemu. Neo DOS `PROCS` je drugo ime za `TASKS`, za navike sa OS-9 i Unix-a | OS-9 opisi procesa sa vlasnikom (grupa.korisnik) i prioritetom, i naredba `procs` (Microware, 1979) | Unix grupe procesa i `ps` (1970-te), grupe u Windows Task Manager-u (Windows 10, 2015) |
| X16 | **Pošteni redovi za zadatke koji čekaju** | Zadatak koji dugo čeka na red polako dobija prioritet dok ne dođe na red, pa posao u pozadini nikad ne gladuje; zvuk u Gramofonovoj Produkciji zadržava prioritet realnog vremena koji niko drugi ne sme da uzme | Starenje prioriteta u OS-9 raspoređivaču (Microware, detalje treba proveriti) | pravednost Linux CFS-a (2007); zvučne niti realnog vremena u Haiku-u |

### Koraci kodiranja za ideje iz OS-9

Posle koraka 269 ([THEMES.sr.md](THEMES.sr.md)):

| Korak | Posao |
| --- | --- |
| 270 | Zaglavlje modula, kontrolni zbir i potpis za drajvere, biblioteke i delove programa; poruka o odbijanju; provera hardvera u Instaleru čita zaglavlja (X12) |
| 271 | Deljeni moduli sa brojačem veza, kartica *Moduli* u Domaru, Neo DOS `MDIR` (X13) |
| 272 | Imenovani moduli podataka između zadataka sa pravilima Brave; primer Vreme, Sat i Traka (X14) |
| 273 | Grupe zadataka Sistem, Tvoji, U pozadini u Domaru i `TASKS`/`PROCS`; starenje prioriteta i izuzetak za zvuk (X15, X16) **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** |

Oko **6 čovek-meseci**: provera modula i potpisi 2, deljeni moduli 1,5, imenovani podaci 1, grupe i starenje 1,5.

## Tvoj deo računara: podešavanja u ENV:, čuvana i vraćana (dodato 29. novembra 2026)

Pitanje iza ovog odeljka: *ako je sistem stabilan, zaštićen i programi ne mogu da ga promene, onda je tvoje zapravo samo tvoji dokumenti i tvoja podešavanja; zar ne bi podešavanja trebalo da se čuvaju i bekapuju mnogo bolje?* Da. NBPOS to pretvara u pravilo.

**Tri sloja, a samo dva su tvoja:**

1. **Sistem** (`SYS:`) je jedna potpisana slika samo za čitanje. Obnova je menja celu (A/B), pa ništa što program uradi ne može da je ošteti, i nikad joj ne treba rezervna kopija: sveža kopija je uvek jedno preuzimanje daleko.
2. **Tvoji dokumenti** (`HOME:`) čuvaju Vremeplov i Hronos, kao i danas.
3. **Tvoja podešavanja** su `ENV:`. Svaki program, i sistemska Podešavanja, upisuju podešavanja **samo** tamo, nikad u `SYS:`. Keš i sličice idu u `T:` i nikad se ne bekapuju, jer uvek mogu ponovo da se naprave.

| # | Mogućnost u NBPOS-u | Šta radi | Inspirisano (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| X17 | **ENV: sa verzijama i rezervnom kopijom** | `ENV:` je živa kopija u memoriji, `ENVARC:` sačuvana kopija na disku, po Amiginom: *Koristi* menja samo `ENV:` (nestaje pri ponovnom pokretanju), *Sačuvaj* upisuje oba. Novo u NBPOS-u: svaki program dobija **svoj izolovani folder** (`ENV:Pero/`, `ENV:Pismo/`), a Brava pušta program da vidi samo svoj; svako *Sačuvaj* čuva **verziju**, **poslednjih 10** po programu, pa Podešavanja › *Istorija* pokazuju *Pero, juče 18:40, promenjen font* i vraćaju jednim klikom; Neo DOS `ENV HISTORY Pero` i `ENV RESTORE Pero 3` rade isto. **Obnova nikad ne dira `ENVARC:`**, pa novi sistem kreće sa svim tvojim podešavanjima; podešavanje koje nova verzija više ne razume sklanja se u stranu, ne briše. **Vremeplov prvo bekapuje `ENVARC:`**, malo i često, a izborni **Syncthing** folder ga nosi na tvoje ostale NBPOS računare (po programu, po tvom izboru, šifrovano, bez naloga u oblaku). *Izvezi moja podešavanja* pravi jedan fajl koji možeš poneti na štapiću | AmigaOS `ENV:` i `ENVARC:` sa *Use* i *Save* (AmigaOS 2.0, 1990; `ENV:` već u AmigaOS 1.3, detalj treba proveriti); NixOS generacije u koje možeš da se vratiš pri pokretanju (Eelco Dolstra, Nix 2003, NixOS 2006) | Fedora Silverblue sa OSTree (2018), macOS Time Machine za podešavanja, Windows roaming profili |

Šta se time menja u radu: program koji piše van svog `ENV:` foldera (ili u `SYS:`) Brava odbija uz jasnu poruku, a Riznica takve programe označava. Programi iz Linux kutije dobijaju isto kroz svoj folder `ENV:LinuxBox/<program>/` mapiran na njihov `~/.config`.

**U ISO-u od koraka 134 do 136 (29. novembar 2026):** prvi deo, u Neo DOS-u: `SETENV` (Use) i `SETENV SAVE` (Save), `GETENV`, `UNSETENV`, `ENV`, `ENVARC`; `ENVARC:` je `DH0:envarc/`, učitava se u `ENV:` pri svakom pokretanju i zaštićen je od `DELETE`, `RENAME` i `MOVE` osim ako dodaš `FORCE` ([NEO-DOS.sr.md](NEO-DOS.sr.md)).

## AutoTune: sistem se sam podešava tvom računaru (dodato 29. novembra 2026)

| # | Mogućnost u NBPOS-u | Šta radi | Inspirisano (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| X18 | **AutoTune** | Tri koraka, svaki izborni i svaki povratni. **1. Prava verzija pri instalaciji:** Riznica i Obnova nose Neo programe izgrađene za više nivoa procesora (x86-64-v2, v3 sa AVX2, v4 sa AVX-512; ARMv8.0 i ARMv8.2 za Raspberry Pi 5) i instaliraju onu koju ovaj procesor ima; Neo biblioteke i u radu biraju najbrži put kroz kod (prepoznavanje mogućnosti procesora u toku rada), pa jedna slika radi na starom PC-ju i brza je na referentnom Zen 2. **2. Učenje iz upotrebe:** posle oko **24 sata stvarne upotrebe**, profil onoga što stvarno pokrećeš (broji se samo na ovom računaru, nikad se ne šalje) koristi se da se najkorišćeniji Neo programi ponovo izgrade sa optimizacijom po profilu (PGO), u pozadini, na struji, dok računar miruje; nova verzija se proveri, potpiše ključem ovog računara i čuva pored originala, a Podešavanja › *Ovaj računar* › *AutoTune* pokazuju šta je brže i mogu da vrate. **3. Pomaže grafička karta:** sličice, skaliranje slika, dekodiranje videa i pregledi u Albumu i Listaj idu na GPU računanje (Vulkan compute, VA-API) kad karta to ume, na Arc B580 i na VideoCore-u u Pi 5 | Apple Rosetta 2, prevod unapred, jednom pri instalaciji (macOS 11, 2020); Android ART, prevođenje po profilu iz stvarne upotrebe (Android 7, 2016) | Gentoo gradnja za lokalni procesor (2002), Clear Linux više verzija funkcija (2015), glibc hwcaps (2020) |

Potpisana, ponovljiva verzija iz Riznice uvek ostaje referenca: AutoTune je nikad ne zamenjuje, a *Bezbedan start* u meniju pri pokretanju (X2) koristi samo originalne verzije.

## Amithlon i Umilator: dokaz da je plan zdrav (dodato 29. novembra 2026)

**Amithlon** (Haage & Partner, 2002, autor Bernie Meyer) pokretao je AmigaOS 3.9 na običnim PC računarima: malo, skraćeno Linux jezgro radilo je samo hardver (disk, mrežu, grafiku, zvuk), a Amiga sistem je radio **iznad njega** kao pravi operativni sistem, brži od bilo koje Amige tog vremena. **Umilator** (početak 2000-ih, detalje treba proveriti) radio je nešto slično: Linux osnova koja se odmah pokreće u Amiga sistem, pa korisnik Linux nikad ne vidi. Oba su pokazala da klasičan, mali, prijatan sistem može da živi na PC hardveru tako što **pozajmi Linux drajvere a da ne postane Linux desktop**.

To je tačno NBPOS dizajn: Tvrđava, Neo servisi i Neo Kit su operativni sistem; Linux je samo **sloj za hardver** (domeni drajvera) i Linux kutija za gotove programe. NBPOS je **nativni OS iznad Linux HAL-a, ne desktop unutar Linuxa**. Šta NBPOS dodaje staroj lekciji: Linux deo je izolovan (ne može do tvojih fajlova ni do sistema), a dugoročni plan seli drajvere u nativne komponente Tvrđave jedan po jedan. Amithlon se ugasio zbog licenci za Amiga sistem, ne zbog tehnike; NBPOS je GPLv3 od prvog reda, pa ne može tako da se ugasi. Vidi i [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md).

### Koraci kodiranja za ENV: i AutoTune

Posle koraka 276 ([NEO-DOS.sr.md](NEO-DOS.sr.md)):

| Korak | Posao |
| --- | --- |
| 277 | `ENV:` i `ENVARC:` sa *Koristi* i *Sačuvaj*, jedan izolovani folder po programu pod Bravom, `~/.config` iz Linux kutije mapiran u `ENV:LinuxBox/` |
| 278 | Deset verzija po programu, Podešavanja › *Istorija* i `ENV HISTORY`/`ENV RESTORE`, Vremeplov prvo bekapuje `ENVARC:`, izborni Syncthing po programu, *Izvezi moja podešavanja*; Obnova ne dira `ENVARC:` |

Koraci 279 i 280 su prozor Obnove ([INSTALLER.sr.md](INSTALLER.sr.md)), pa onda:

| Korak | Posao |
| --- | --- |
| 281 | AutoTune 1: verzije za više nivoa procesora u Riznici i Obnovi, instaler bira jednu; prepoznavanje mogućnosti procesora u toku rada u Neo bibliotekama |
| 282 | AutoTune 2 i 3: lokalni profil upotrebe, PGO ponovna gradnja u pozadini sa ključem ovog računara i povratkom; GPU računanje za sličice, skaliranje i video |

Oko **8 čovek-meseci**: `ENV:` sa izolacijom 1,5, verzije, istorija i bekap 2, AutoTune verzije i prepoznavanje 1,5, PGO i GPU računanje 3. Amithlon i Umilator su bili beleška o dizajnu; od 25. decembra 2026 *Amithlon start* je korak **1399** (1.2) u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).


## U/I za moderni hardver (dodato 29. novembra 2026)

Današnji računar nije spor u računanju; spor je u **čekanju**: na disk, na daleku memoriju, na kopije iz jednog bafera u drugi. NVMe disk odgovara za oko 10 mikrosekundi i prima milion zahteva u sekundi, grafička kartica ima gigabajte svoje memorije, Threadripper ima mnogo jezgara i memoriju na više mesta. NBPOS je mikrojezgro, pa je svaki zahtev poruka između servisa; na stari način (jedan zahtev, jedna kopija, jedno čekanje) to bi bacilo veći deo hardvera. Pravilo ovde: **nijedna kopija koja ne treba, nijedno čekanje koje ne treba, nijedna brava između procesora gde je dovoljan prsten**. Sve je **[1.0]**: samo softver, na današnjim x86_64 i ARM računarima.

| # | Mogućnost u NBPOS-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| X19 | **U/I za moderni hardver** | **Procesor:** NVMe drajver daje svakom jezgru **sopstveni red za zahteve i odgovore**, a disk piše pravo u memoriju programa preko **DMA** (jezgro samo proverava IOMMU mapiranje, bez kopije između); programi predaju zahteve kroz **deljene prstenove, na io_uring način**: mnogo zahteva odjednom, odgovori kad su gotovi, bez sistemskog poziva po zahtevu; prstenovi između servisa su **bez brava** (jedan pisac, jedan čitalac, sanduk `neo-ring` koji već postoji u stablu). **Memorija:** keš fajlova koristi **velike stranice** (2 MiB, na x86_64 i ARM-u), pa tabele stranica procesora pokrivaju gigabajte sa malo unosa; memorija se daje **blizu jezgra koje je koristi** (NUMA, iz ACPI SRAT tabele; Threadripper PRO ima više memorijskih kontrolera, Pi 5 jedan); framebuffer je već **write-combining** (korak 125). **Grafička kartica:** sa izvornim Xe drajverom disk može da puni **memoriju Arc B580 direktno kroz njen BAR (Resizable BAR, PCIe peer to peer)**, pa velika slika ili video ide sa NVMe-a na karticu bez prolaska kroz glavnu memoriju; sličice žive u **jednom kešu u deljenoj memoriji** koji čitaju Ormar, Album i Sto, napravljene jednom. **Disk:** **NVMe imenski prostori** mogu da drže sistem, tvoje dokumente i prostor za rad odvojeno na jednom disku; **zstd** kompresija u sloju fajl sistema (brzi nivo, isključena za fajlove koji su već kompresovani); **čitanje unapred po vrsti fajla**: video se čita daleko unapred pravo, baza po stranicama, fajl programa redom kojim je čitan prošli put (*naučeno pri pokretanju*) | Plan 9 (Bell Labs, 1992): sve je poruka na jednom protokolu, malom; BeOS (Be Inc., 1995): mediji kao tokovi sa baferima koji se predaju, ne kopiraju, i niti svuda; io_uring (Jens Axboe, Linux 5.1, 2019): deljeni prstenovi za zahteve i odgovore | SPDK (Intel, 2015) i NVMe sa više redova u Linuxu (blk-mq, 2013); DirectStorage (Microsoft, 2020) i GPUDirect Storage (NVIDIA, 2019); ZFS ARC i Btrfs zstd (2017); Windows SuperFetch (2007) |

Šta to znači za već urađene korake: red poslova po procesoru (korak 124) i blok po procesoru (korak 126) su osnova za NVMe redove po jezgru; write-combining (korak 125) je prvi deo za grafiku. **Deo za grafičku karticu traži izvorni Xe drajver** za Intel Arc (a kasnije AMD), pa do tada slika ide kroz glavnu memoriju i za korisnika se menja samo brzina. Svaki deo ima običan rezervni put: bez IOMMU-a bafer za prebacivanje, bez NUMA tabele jedan čvor, bez Resizable BAR-a kopije; Domar pokazuje koji se put koristi (*Disk: NVMe, 24 reda, DMA direktno*).

### Koraci kodiranja za U/I

Posle koraka 297 ([GAMES.sr.md](GAMES.sr.md)):

| Korak | Posao |
| --- | --- |
| 298 | NVMe drajver u Tvrđavi: red za zahteve i odgovore po jezgru, MSI-X po redu, DMA u memoriju programa kroz IOMMU (VT-d, AMD-Vi, SMMU), baferi za prebacivanje bez njega |
| 299 | Neo U/I prstenovi: deljeni prstenovi za zahteve i odgovore za programe i servise (na io_uring način), mnogo zahteva odjednom, čeka samo kad se traži; na osnovu `neo-ring` |
| 300 | Memorija: velike stranice za keš fajlova, NUMA čvorovi iz ACPI SRAT, memorija blizu jezgra koje traži, Domar to pokazuje |
| 301 | Disk: NVMe imenski prostori kao zasebni volumeni, zstd u sloju fajl sistema, profili čitanja unapred po vrsti fajla i *naučeno pri pokretanju* |
| 302 | Grafika: keš sličica u deljenoj memoriji za Ormar, Album i Sto; sa izvornim Xe drajverom NVMe u memoriju Arc B580 kroz Resizable BAR (peer to peer), sa kopijama kao rezervom |
| 303 | Merenje: `IOSTAT` u Neo DOS-u i strana u Domaru (redovi, dubina, MB/s, koji put), testovi u CI-ju sa QEMU NVMe, pomoć, demo i video |

Oko **14 čovek-meseci**: NVMe redovi i IOMMU 4, U/I prstenovi 2,5, velike stranice i NUMA 2, imenski prostori, zstd i čitanje unapred 2, GPU P2P i keš sličica 2,5 (sam izvorni Xe drajver se računa uz grafiku), merenje i dokumentacija 1.

Vidi i [AMIGA.sr.md](AMIGA.sr.md), [THEMES.sr.md](THEMES.sr.md), [TASKS.sr.md](TASKS.sr.md), [PLAN9.sr.md](PLAN9.sr.md), [BEOS-HAIKU.sr.md](BEOS-HAIKU.sr.md), [MORPHOS.sr.md](MORPHOS.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md), [FEATURES.sr.md](FEATURES.sr.md).
