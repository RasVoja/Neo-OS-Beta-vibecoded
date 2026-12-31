# Neo UX danas: šta sam video i predlozi (nacrt)

[English](UX-REVIEW.md) · **Srpski** · 31. decembar 2026. · **USVOJENO** (vlasnik: „Upiši sve i popravi greške“, 31. decembar 2026): koraci 1700 do 1713 su u ROADMAP-1.0; greške B1 do B8 se popravljaju u kodu.

Vlasnik je tražio *„predloge za poboljšanje izgleda i funkcionalnosti trenutnog Neo UX-a“*. Ova strana pregleda ono što radi **danas** (ne ono što je u planu), navodi greške nađene usput i predlaže korake 1700 do 1713. Svaki korak ima red za krajnjeg korisnika, red za prilagođavanje i srpski ugao (pravila projekta od 23. decembra i 30. novembra 2026).

## 1. Kako je pregled rađen

| Šta | Detalj |
| --- | --- |
| Build | `main` na ca79391 (31. decembar 2026), `cargo build --release` |
| Mašina | QEMU q35, 1 GB, Bochs ekran 800 x 600, start `neo.shell`, prvo pokretanje (obilazak uključen) |
| Put | prvi start → Neo meni na Traci → padajući meniji → Programi › Pisanje → Pero → Podešavanja → Podešavanja › Izgled → Neo DOS (`DIR`, `PREFS`, greške u kucanju) |
| Dokaz | osam slika ekrana u [img/ux-review/](img/ux-review/) |
| Ograničenja | samo 800 x 600 (WRX80 radi na 1920 x 1080, pa je gužva tamo manja); nema testa na pravom PC-ju; meni desnog klika se nije otvorio QEMU mišem, pa ovde nije ocenjen |

## 2. Šta već radi dobro (zadržati)

| Deo | Zašto je dobro |
| --- | --- |
| Prozor Podešavanja, devet pločica | velike, jasne ikone, oba pisma; prekidači, dugmad za 2-3 izbora i klizač tačno po GUI pravilu od 24. decembra ([05](img/ux-review/05-prefs-tiles.png), [06](img/ux-review/06-prefs-look.png)) |
| Meni Prozor | polovine, tri kolone, četiri četvrtine: više nego što većina radnih stolova daje odmah |
| Obilazak | jedna strana po strana, *Pokaži mi*, *Ne prikazuj*, tačke napretka |
| Dijanini saveti | kratki, ljubazni, na oba jezika, prava pomoć posle greške |
| Neo DOS *Da li si mislio* | već predlaže komandu posle greške u kucanju |
| Traka | mirna, čitljiva, program u prvom planu je osvetljen |

## 3. Nađene greške (popravka bez novog koraka, pravilo BUGFIX)

| # | Gde | Šta sam video | Slika |
| --- | --- | --- | --- |
| B1 | Podmeniji padajućih menija | podmeni *Pisanje i brojevi* izlazi preko desne ivice ekrana i odsečen je; širina menija je ograničena (`main.rs` ~5259), ali levi kraj se ne pomera nazad | [03](img/ux-review/03-programs-submenu.png) |
| B2 | Traka menija, ime programa gore desno | piše *Neo DOS* dok je Pero napred, a *Quill* pošto se Pero zatvorio | [04](img/ux-review/04-quill-english.png), [08](img/ux-review/08-neo-dos.png) |
| B3 | Traka | klik na dugme *Neo DOS* ga je osvetlio, ali prozor je ostao iza Podešavanja | (između 06 i 07) |
| B4 | Zatvaranje Podešavanja | crne linije i reč *Advanced* ostaju na stolu dok se tu nešto drugo ne iscrta | [07](img/ux-review/07-redraw-leftovers.png) |
| B5 | Neo DOS | slova otkucana dok `DIR` ispisuje upala su u sred spiska (`bin/display  dr`) | [08](img/ux-review/08-neo-dos.png) |
| B6 | Neo DOS predlozi | `dr` → *Did you mean DO?* (verovatnije je DIR), `cls` → *LS?* | [08](img/ux-review/08-neo-dos.png) |
| B7 | Spisak `PREFS` | podešavanje koje nikad nije menjano pokazuje `-` umesto podrazumevane vrednosti (`prefs.rs`, `show_one`) | u Neo DOS-u |
| B8 | Dijanin balončić | pokriva statusnu liniju Pera i poslednje redove ispisa Neo DOS-a | [04](img/ux-review/04-quill-english.png) |

## 4. Nalazi iza koraka

| # | Šta sam video | Korak |
| --- | --- | --- |
| F1 | Sa jezikom *S·E* svaka reč piše se dvaput (*Obilazak · First steps*); meniji su duplo širi i izlaze sa ekrana | 1700 |
| F2 | Sto je dvojezičan, ali traka alata Pera, spisak `PREFS` i greške Neo DOS-a su samo na engleskom; naslov Pera je *Quill* | 1701 |
| F3 | Dva Neo menija različitog sadržaja: na Traci (Efekti, Izgled, Pozadina, Hi Fi…) i u traci menija (Računar, Diskovi, Mreža…) | 1702 |
| F4 | Programi › Pisanje navodi Pero četiri puta i koristi tehničke reči: *CSV*, *KURS*, *POMOZI, bez modela*, *eSCL*, *PCL XL*, *GAMESOUND*; *Testiranje* stoji u meniju Pomoć svakog korisnika | 1703 |
| F5 | *Izgled: ICE* i *Jezik: EN* ne kažu da li je to sadašnja ili sledeća vrednost; u menijima nema ikona | 1704 |
| F6 | Pero otvoren iz menija kuca se u Neo DOS, pa je Neo DOS blokiran dok Pero radi; Dijana kaže *„Neo DOS radi to za tebe“* | 1705 |
| F7 | Na prvom startu se preklapa pet stvari: Dobrodošli, obilazak, Neo DOS, pločica Sat (napola skrivena) i Kalkulator; novi prozori se otvaraju preko pločica | 1706, dopuna 1200 |
| F8 | Tekst Neo DOS-a dodiruje ivicu prozora, lomi reči u sredini (*E / sc*), veličine samo u bajtovima, dug ispis odlazi gore | 1707 |
| F9 | `CLS` je nepoznat; posle svake greške dva reda *What now? WHATNOW says the next step.* | 1708 |
| F10 | Prozor Podešavanja nema polje za pretragu (samo `PREFS FIND` u Neo DOS-u), nema pločicu *Pristupačnost*, a strana Izgled seče *Napredno* na dnu bez vidljive trake za pomeranje | 1709 |
| F11 | Podešavanje ne može da se vrati na podrazumevano iz svog reda | 1710 |
| F12 | Tri lampice na Traci, *US*, dugme u sredini i Perova dugmad *B*, *As…*, *?* nemaju objašnjenje; sat ne pokazuje datum | 1711 |
| F13 | Dijanin balončić ponekad pokrije ono što korisnik čita (vidi B8) | 1712 |
| F14 | U kodu sam našao Shift+F10 za meni desnog klika, ali ne i F10 ili Alt za kretanje kroz traku menija tastaturom | 1713 |

## 5. Predloženi koraci 1700 do 1713

Svi u 1.0, jer diraju ono što ljudi vide prvog dana. Brojevi 1692 do 1699 ostaju slobodni za niti koje danas rade paralelno.

| Korak | Šta | DOS / GUI / BASIC | Inspirisano (izvor, platforma, godina) | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1700 | **Jedan jezik na ekranu, drugi na zahtev**: podrazumevano se vidi samo jezik izabran na prvom startu (SR latinica, SR ćirilica ili EN); pokazivač na reči 0,8 s ili držanje Alt pokazuje drugi jezik u malom balončiću; *oba odjednom* (S·E) ostaje kao režim *Učim jezik* i za testere | `LANG SR\|SRCYR\|EN\|BOTH`, `LANG HINT ON\|OFF` / dugme jezika, Podešavanja › Jezik / `LANG$` | Balloon Help (Apple, System 7, 1991); Locale prefs (Commodore, AmigaOS 2.1, 1992) | 1.0 | 1 č-m |
| 1701 | **Svaki program i Neo DOS govore izabranim jezikom**: Pero (naslov *Pero*, traka alata, statusna linija), spisak `PREFS`, poruke i greške Neo DOS-a, svaki meni; CI provera izlista svaku oznaku u `neo-ui.library` bez prevoda (uz proveru prostih reči iz 1227) | `LANG` / svaki prozor / — | locale.library katalozi (Commodore, AmigaOS 2.1, 1992); GNU gettext (GNU, Unix, 1995) | 1.0 | 2 č-m |
| 1702 | **Jedan Neo meni**: Neo meni na Traci i padajući Neo meni imaju iste redove; onaj na Traci se otvara sa poljem za pretragu na vrhu (921), pa zakačeni i skorašnji programi sa ikonama (1233), pa sistemski redovi; *Efekti* prelaze u Prikaz i Brzi panel | `MENU` / Neo meni / `MENU$` | Apple meni (Apple, Mac OS, 1984); Start meni (Microsoft, Windows 95, 1995) | 1.0 | 1,5 č-m |
| 1703 | **Programi po imenu i ikoni**: meni Programi ima jedan red po programu sa ikonom i *ime · posao* (1489); varijante (dopis iz šablona, otvori…) idu u meni Datoteka samog programa; tehničke reči (CSV, eSCL, PCL XL, GAMESOUND) samo pod *Stručno*; *Testiranje* samo uz `TESTER ON` | `MENU SET EXPERT`, `TESTER ON\|OFF` / meni Programi / — | fascikla Apple Menu Items (Apple, System 7, 1991); Deskbar (Be Inc., BeOS, 1998) | 1.0 | 1 č-m |
| 1704 | **Redovi menija jasno kažu stanje**: prekidači sa kvačicom, izbori sa tačkom, sadašnja vrednost napisana kao *Izgled: Neo Silver › Promeni…*, nikad gola sledeća vrednost; ikona levo u svakom redu iz seta ikona teme (1436) | — / svaki meni / — | meniji sa kvačicom (Apple, Mac OS, 1984); MagicMenu (Martin Korndörfer, Amiga, 1993) | 1.0 | 0,75 č-m |
| 1705 | **Programi iz menija rade sami**: meni, ikona ili rezultat pretrage pokreću program kao poseban zadatak (kao `RUN`), pa Neo DOS ostaje slobodan; korisniku se ništa ne govori o Neo DOS-u; ime u traci menija prati prozor u prvom planu (B2) | `RUN <program>` / meniji, ikone / `RUN` | AmigaDOS `RUN` (Commodore, AmigaOS 1.0, 1985) | 1.0 | 1,5 č-m |
| 1706 | **Pametno postavljanje prozora**: nov prozor se otvara gde najmanje pokriva (prvo prazan prostor, pa mala kaskada); pločice (Sat, Kalkulator, Merač) imaju svoj sloj i ne pokrivaju se osim kad je prozor raširen; pamti se poslednje mesto i veličina svakog programa | `WINDOW PLACE SMART\|CASCADE\|CENTRE` / Podešavanja › Prozori / `WINDOW` | Smart placement (KDE, KWin, 1999); Snapshot (Commodore, Workbench 1.0, 1985) | 1.0 | 1 č-m |
| 1707 | **Čitljiv Neo DOS**: unutrašnja margina 8 px, redovi se lome između reči, boja za naslove, greške i komande, veličine kao *12,6 KB* (`DIR BYTES` za bajtove), dug ispis staje na punom prozoru uz *-- Još (razmak) --*, tasteri otkucani tokom ispisa čekaju u redu (B5) | `DIR`, `SETENV SAVE more on\|off` / prozor Neo DOS / `PRINT` | `MORE` (Microsoft, MS-DOS 2.0, 1983); KingCON (David Larsson, Amiga, 1994) | 1.0 | 1,5 č-m |
| 1708 | **Neo DOS za došljake**: reči iz MS-DOS-a, cmd-a i Linuksa se razumeju i jednom objasne (`CLS` → *u Neo-u je to CLEAR*; `DEL`, `RM`, `MD`, `TYPE`, `CAT`, `CD..`); predlozi stavljaju česte komande napred (B6); savet *What now?* jednom po sesiji, posle samo na zahtev | `ALIAS`, `WHATNOW ON\|OFF` / Podešavanja › Neo DOS / — | 4DOS aliasi (JP Software, MS-DOS, 1989); command-not-found (Canonical, Ubuntu, 2008) | 1.0 | 0,75 č-m |
| 1709 | **Podešavanja sa poljem za pretragu i Pristupačnošću na vrhu**: polje za pretragu na vrhu prozora (GUI lice komande `PREFS FIND`), deseta pločica *Pristupačnost* u prvom redu (isti panel kao `ACCESS`), red *Nedavno menjano* sa poništavanjem (1202), vidljiva traka za pomeranje kad je strana duža od prozora | `PREFS FIND`, `ACCESS` / Podešavanja / `PREFS$` | pretraga u System Settings (KDE, KDE 4, 2008); fioka Prefs (Commodore, Workbench 2.0, 1990) | 1.0 | 1 č-m |
| 1710 | **Svaki red Podešavanja: prava vrednost, pregled i Podrazumevano**: red pokazuje vrednost u upotrebi i kad nikad nije menjana (B7), malo *↺ Podrazumevano* po redu i po strani, pokazivač na izboru ga prikaže unapred (1229 za svaki red) | `PREFS`, `PREFS RESET <ime>` / Podešavanja / `PREFS RESET` | reset u `about:config` (Mozilla, Firefox, 2004); reset u GNOME Tweaks (GNOME, 2011) | 1.0 | 0,75 č-m |
| 1711 | **Balončići svuda i datum na Traci**: svaki deo Trake i dugme trake alata dobija balončić posle 0,6 s sa imenom, prečicom i stanjem: tri lampice, *US* (tastatura, klik menja), dugmad Pera; sat pokazuje datum kad se pokazivač zadrži, a klik otvara Kalendar; isti mehanizam kao 1452 u `neo-ui.library` | `CLOCK DATE ON\|OFF` / Traka, trake alata / — | Balloon Help (Apple, System 7, 1991); tooltips (Microsoft, Windows 95, 1995) | 1.0 | 1 č-m |
| 1712 | **Dijana zna kad da ćuti i gde da stane**: balončić nikad ne pokriva kursor, statusnu liniju ni poslednje redove prozora u prvom planu (prelazi na slobodnu stranu), nestaje posle 5 s osim kad je pokazivač na njemu, govori o tome šta korisnik može, ne o unutrašnjosti sistema; *Ne ponavljaj* po savetu | `DIJANA QUIET`, `DIJANA TIPS ON\|OFF` / Podešavanja › Pomoć / — | Office Assistant (Microsoft, Office 97, 1997, kao pouka šta ne raditi); Dogz (PF.Magic, Windows, 1995) | 1.0 | 0,5 č-m |
| 1713 | **Tastatura stiže do svakog dela**: F10 ili samo Alt otvara traku menija, strelice idu kroz nju, podvučeno slovo skače na red; Win taster otvara Neo meni sa kursorom u pretrazi; Tab ide kroz redove Podešavanja sa okvirom fokusa (151) | `KEYS` / meniji, Podešavanja / — | pristupni tasteri menija (Microsoft, Windows 3.0, 1990); prečice desnog Amiga tastera (Commodore, 1985) | 1.0 | 1 č-m |
| (1200) | **Dopuna koraka 1200, miran prvi start**: na prvom startu samo Dijanina dobrodošlica i obilazak; Neo DOS i Kalkulator se ne otvaraju (Neo DOS se sam otvara samo za Pro i testerski profil); obilazak je u sredini i ništa ga ne pokriva | `TOUR` / prvi start / — | (kao 1200) | 1.0 | +0,5 č-m |

**Ukupno: 15,75 č-m, sve u 1.0** (14 koraka 15,25 č-m + 0,5 č-m na 1200).

## 6. Krajnji korisnik i prilagođavanje

| Korak | Krajnji korisnik dobija | Prilagođavanje |
| --- | --- | --- |
| 1700 | upola manje reči na ekranu, meniji staju | jezik po korisniku, kašnjenje balončića, S·E režim za učenje |
| 1701 | jedan jezik u svakom prozoru | jezik po programu (Stručno) |
| 1702 | jedan meni za učenje; skorašnje na jedan klik | zakačeni programi, broj skorašnjih redova, pretraga da/ne |
| 1703 | programi se nalaze po imenu, bez žargona | Stručno pokazuje tehničke redove; skrivanje grupe (`MENU HIDE`) |
| 1704 | odmah vidi šta je uključeno i šta će se promeniti | ikone da/ne, zbijeni redovi |
| 1705 | Neo DOS nikad „ne zamrzne“ zbog programa | stari način: `SETENV SAVE menurun dos` |
| 1706 | novi prozori ne skrivaju druge ni pločice | Pametno, Kaskada ili Sredina; pamćenje mesta da/ne |
| 1707 | Neo DOS čitljiv kao strana | margina, boje, *Još* da/ne, bajtovi ili KB |
| 1708 | stare navike rade od prvog dana | sopstveni aliasi (`ALIAS`), saveti isključeni |
| 1709 | podešavanje se nađe kucanjem; Pristupačnost na vidnom mestu | redosled pločica, skrivanje pločica (Stručno) |
| 1710 | nema straha da se podešavanje proba | pregled da/ne |
| 1711 | svako dugme samo sebe objašnjava | kašnjenje, balončići isključeni, format datuma |
| 1712 | Dijana pomaže a ne smeta | saveti isključeni, tihi sati, drugi stanar |
| 1713 | ceo sto bez miša | sopstvene prečice u Podešavanja › Tasteri |
| (1200) | miran prvi minut | profil određuje šta se otvara na startu |

## 7. Srpski ugao

| Korak | Srpski / jugoslovenski ugao |
| --- | --- |
| 1700 | SR latinica, SR ćirilica i engleski ravnopravni; režim S·E pomaže deci iz dijaspore da uče srpski, a gostima da nauče reči |
| 1701 | *Pero*, *Tablica*, *Rokovnik* svuda; CI provera hvata i latiničnu reč zaostalu u ćiriličnom meniju |
| 1703 | reči posla na prostom srpskom (*Pero · pisanje*, *Gramofon · muzika*), bez amerikanizama (jezičko pravilo od 11. decembra) |
| 1707 | veličine sa decimalnim zarezom (*12,6 KB*), datumi *31. 12. 2026.* |
| 1708 | srpska imena komandi (`OČISTI`, `SPISAK`) kao aliasi uz `CLS` i `DIR`, kao što su korisnici Galaksije kucali BASIC reči |
| 1711 | datum kao *sreda, 31. decembar 2026.*, Kalendar sa državnim i pravoslavnim praznicima (po julijanskom kalendaru) |
| 1712 | Dijanine rečenice prirodnim srpskim tonom, ne prevedeni engleski |
| 1713 | podvučena slova po jeziku (SR *D*atoteka, EN *F*ile), tačna i na srpskoj ćiriličnoj tastaturi |

## 8. Pitanja za vlasnika

| # | Pitanje | Preporuka |
| --- | --- | --- |
| D1 | Podrazumevani jezik na ekranu: jedan (izabran na prvom startu) ili oba kao sada? | jedan, sa balončićima (1700); S·E ostaje kao opcija |
| D2 | Prozor Neo DOS na prvom startu za običan profil? | ne, samo za Pro i testere (dopuna 1200) |
| D3 | Neo meni na Traci kao start meni sa pretragom i skorašnjim programima? | da (1702) |
| D4 | Popraviti greške B1 do B8 odmah u malom PR-u sa kodom, pre koraka? | da, po pravilu BUGFIX |
| D5 | Koji koraci idu prvi? | 1705, 1707, 1709 i 1700 prvi (skidaju najveće trenje), ostali redom |

Kad vlasnik odluči, izabrani koraci ulaze u ROADMAP-1.0 (SR+EN), tabelu *Koliko su veliki 1.1 i 1.2* i fajlove planiranih ažuriranja.
