# Meniji po grupama, Više opcija i Podešavanja sa ikonicama (koraci 1375 do 1377)

[English](MENU-GROUPING.md) · **Srpski** · Potvrdio vlasnik 24. decembra 2026 (*„Da, sa menijem Programi”*), kodirano istog dana.

Pre ovoga: **Neo 62 stavke, Prikaz 75, Pomoć 10**, u jednoj ravnoj listi. Sada: najviše ~10 redova na vrhu, ostalo u podmenijima (›), retke stvari kao *stručne* (vide se tek uz prekidač, pravilo „Lako na vrhu, snaga ispod“, korak 1217). Imena komandi u zagradama (PART, ASSIGN…) podrazumevano skrivena. Kod: `MBAR` i `MGROUPS` u `user/display/src/main.rs`, `MENU` u `user/neodos/src/menus.rs`.

Novi meni **Programi** preuzima programe i uređaje iz Prikaza (Gramofon, Pero, štampači…), jer Prikaz danas meša izgled i programe.

## Neo
| Grupa (SR / EN) | Stavke |
|---|---|
| (vrh) | O sistemu, Neo DOS, Podešavanja |
| Računar / Computer | Neo SysInfo, Domar (+ Čišćenje, Grupe zadataka), Ovaj računar, Uređaji (HW), Drajveri i firmver, Zvučne karte, Biblioteke (LIBS:)*, Profil procesora*, Nivo računara* |
| Diskovi / Disks | Diskovi i stikovi, Particije, Brzina diskova, Zdravlje diska, Slike diskova, Slika diska kao CD0:, ZIP arhive, Spas tabele particija* |
| Mreža / Network | Mreža, Wi-Fi, Sat sa mreže (NTP)*, Dan bez mreže |
| Popravi i proveri / Fix and check | Popravi računar, Provera sistema, Šta sad?, Poništi (Win+U), Zamrzni program*, Lanac poverenja (Secure Boot)* |
| Instalacija i osvežavanje / Install and update | Obnova (šta donosi), Obnova › Osveži, Obnova › Vrati raniju, Osveži instalirani Neo, Osveži Neo sa fleša, Šta da instaliram (grupe), Instaliraj (plan)*, Instalirani Neo (provera)* |
| Pokretanje računara / Starting the PC | Šta se pokreće na startu, Brzina starta, Windows i Linux pored Nea, Izgled menija za start (Neo / klasičan), Restartuj računar (kroz BIOS), Start skripte*, UEFI spisak* |
| Alati / Tools | Vodiči, DreamCatcher › Beleške (Win+D), Neo BASIC, Testerski sto (Kreni, Izvoz na USB), Radnje programa (LUX)*, Napravi link*, Dodele/fascikle (ASSIGN, sada 2 puta → 1)*, Beleške fajlova*, Kodne strane*, Skripte događaja* |
| (dno) | Ponovo pokreni Neo, Odjavi se…, Laku noć, **Više opcija…** |

Podešavanja na vrhu otvara Podešavanja; Napredna podešavanja, Pristupačnost i Obaveštenja idu u isti prozor kao kartice.

## Prikaz
| Grupa | Stavke |
|---|---|
| (vrh) | Izgled (sledeći), Izaberi izgled…, Jezik |
| Izgled / Look | Izgled pri startu, Centrala tema, Vremeplov izgleda, Starke, Svetlo okno, Izgledi i boje (LOOK)*, Tema iz fajla*, Uređivač pokazivača* |
| Radna površina / Desk | Pozadina, Stanar, Strane: 1 / 3 (dugmad), Sat: brojevi / kazaljke (dugmad), Merač: kazaljka (prekidač), Brzi panel (Win+A), Neo Zen, Traka menija (prekidač) |
| Pokret i zvuk / Motion and sound | Efekti, Animacije: manje / više (dugmad), Animacija izgleda, Zvuci izgleda, Čuvar ekrana, Ekrani za rastanak |
| Ekran / Screen | Ekran i kartica, Mod ekrana, Profil grafičke kartice*, Snimak ekrana (sada, video, gde) |
| Jezik i pismo / Language and script | Jezik i datumi (LOCALE), Fontovi, Pravopis |
| Za stare izglede / Retro touches* | Boje poverenja, ICE šara na stolu, Spectrum CLASH |
| (dno) | **Više opcija…** |

## Programi (novi meni)
| Grupa | Stavke |
|---|---|
| Gramofon / Gramophone | Uredi zvuk (Talas), Markeri i regioni*, Ritam 8, Mapa zvuka, Koncert |
| Pisanje i brojevi / Writing and numbers | Pero, Tablica (CSV), Kalendar i praznici, Isečci |
| Slike i znanje / Pictures and knowledge | Fotografije (JPEG), Biblioteka znanja, Riznica › Polica |
| Uređaji / Devices | Štampači (+ Probna strana PCL / PCL XL / IPP*, Stanje), Skener, Kamera i dozvole, Merač › Energija |
| (dno) | Podešavanja ovog programa (Win+,), **Više opcija…** |

## Pomoć (10 stavki, bez podmenija, samo naslovi grupa)
| Grupa | Stavke |
|---|---|
| Pomoć / Help | Ovaj program (F1), Pomoć za ceo sistem (spaja dve današnje), Traži svuda (Win+Space) |
| Učenje / Learning | Prvi koraci, Rečnik, Sličice |
| Kad nešto ne radi / When something goes wrong | Poslednji pad (GURU), Prijavi grešku… |
| O… / About… | O Putniku (Voyager), **Više opcija…** |

`*` = stručna stavka (skrivena dok se ne uključi „Stručne stavke“).

## Prozor „Više opcija…“ i Podešavanja sa ikonicama
„Više opcija…“ na dnu svakog menija otvara **Podešavanja** na pločici **Meniji**. Podešavanja (Neo meni › Podešavanja…, Neo start meni › Podešavanja, `PREFS WINDOW`) imaju devet ikonica: osam čvorišta koraka 789 (Izgled, Zvuk, Mreža, Jezik i tastatura, Ekran i napajanje, Uređaji, Korisnik i profili, Privatnost) i Meniji. *Napredno* je prekidač na dnu svake pločice.

| Kontrola (Opšti GUI princip) | Na pločici Meniji |
|---|---|
| Prekidač (2 stanja) | Stručne stavke, Imena komandi, Prečice |
| Dugmad (2-3 izbora) | Raspored: Grupe / Ravna lista; Podmeni se otvara: Klikom / Preletom |
| Padajuća lista | Grupe menija: Neo / Prikaz / Programi / Pomoć (koji meni se vidi desno) |
| Klizač | Omiljeno na vrhu (0 do 5) |
| Kvačice | Koje grupe se vide u meniju |

Duga lista se sama deli u kolone. Snima se u `ENVARC:` (menuflat, menuexpert, menunames, menukeys, menuhover, menufavs, menuhide); isto iz Neo DOS-a (`MENU`, `MENU SET ...`, `MENU HIDE/SHOW <n>`, `MENU OPTIONS`) i Neo BASIC-a (`DOS "MENU SET FLAT ON"`). Desk poruka `MENU_PREFS` (50). Jezik menija za sada prati radni sto.

## Koraci (sledeći slobodan 1378)
| Korak | Šta | Verzija | č-m |
|---|---|---|---|
| 1375 | Grupe i podmeniji za Neo, Prikaz, Pomoć + meni Programi, stručne stavke (kodirano) | 1.0 | 1,5 |
| 1376 | Prozor „Više opcija…“ po meniju (prekidač, dugmad, lista, klizač), ENVARC:menus | 1.0 | 1,5 |
| 1377 | Prekidači i dugmad u samom meniju, Omiljeno na vrhu | 1.0 | 0,75 |
Inspired by: podmeniji Workbench-a (Amiga, 1985), MagicMenu (Amiga, 1993), macOS Kontrolni centar sa prekidačima (Apple, 2020), KDE „Configure…“ (Linux, 1998).
Srpski aspekt: „Omiljeno na vrhu“ kao „Moj špajz“ za česte stavke (predlog imena).
