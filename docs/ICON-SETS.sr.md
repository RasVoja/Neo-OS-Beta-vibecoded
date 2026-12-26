# Neo ikone: setovi po temama i retro-futuristički osnovni set (predlog)

[English](ICON-SETS.md)

Vlasnik je pitao (26. decembar 2026): *„Da li mogu da se urade iconsetovi slično MagicWB/New Icons i sl. kod Amige i ikon pakovima, po temama? A takođe lepši, retro futuristički osnovni set ikona za vrste fajlova, drajvove i sl.?”*

**Kratak odgovor: da.** Osnova već postoji: korak 225 je napravio Neo ikone kao vektorske oblike sa paletom od 16 boja (MagicWB sivo-plava-bež plus osam Neo boja), u četiri veličine, sa sjajem i setom visokog kontrasta. To su danas samo **8 ikona** (Disk, Fioka, Dokument, Neo DOS, Pomoć, Merač, Korpa, Podešavanja). Ovaj predlog ih proširuje na ceo osnovni set i dodaje setove po temama. **Samo dokumentacija, ništa nije kodirano**; koraci ispod su predlog dok ih vlasnik ne usvoji.

![Pregled: osnovni set od 29 ikona u šest setova po temama](img/icon-sets/icon-sets-sr.png)

Pregled iznad je pravi crtež: isti 29 oblika, šest paleta. Pravi ga `scripts/make-icon-preview.py sr <izlaz.html>`.

## 1. Šta već imamo, a šta fali

| Šta | Danas | Fali |
|---|---|---|
| Neo ikone (225) | 8 ikona, vektor na mreži 48, 16 boja, 16/24/32/48 px, sjaj, visok kontrast | diskovi po vrsti, fioke po nameni, vrste fajlova, programi |
| Fioka (226) | sličice kroz datatypes (QOI slika, prvi redovi teksta) | ikona po vrsti fajla kad sličice nema |
| Ikone na stolu (1411) | DH0:, RAM: i Kanta | USB, CD, telefon, štampač kako dolaze |
| Noćni neon (1409) | izgled urađen | „skup ikona tek dolazi” |
| `.info` ikone (1015) | planirano na kraj 1.0 | format paketa, tool types |
| Uređivač ikona (439) | Centrala tema, boje | uređivač ikona i piksela |

## 2. Novi osnovni set: Neo Retrofutura

Jedan crtež, mnogo tema. Svaka ikona je kratak spisak oblika (pravougaonik, krug, put, linija, tekst) na mreži 64, pa se svaka veličina od 16 do 96 px crta iz istog izvora, a tema samo menja paletu i stil.

**Izgled** (moto *Retro, ali spreman za budućnost*):

- hrom i krem tela sa blagim prelivom, debela tamna kontura (čitljiva na 16 px, kao MagicWB);
- tirkiz i ćilibar kao akcenti (Neo Srebro), **lampica stanja** na svakom disku i uređaju (cijan radi, zeleno gotovo, žuto čeka te, kao 1424);
- detalji svemirskog doba: orbita oko mreže, raketa za program, peraja i zaobljeni uglovi;
- Amiga duh: folder je **Fioka** (ladica sa ručkom), disketa za DF0:, terminal za skripte.

**Prvi spisak (oko 60 ikona)**, 29 nacrtanih u pregledu:

| Grupa | Ikone |
|---|---|
| Diskovi i uređaji | DH0: disk, NVMe/SSD, USB stik, CD/DVD/BD, RAM:, mreža NET:/SMB/SSH:, disketa DF0:, telefon (MTP), štampač PRT:, kamera, slika diska ISO, Kanta prazna i puna |
| Fioke | Fioka, otvorena fioka, Dokumenti, Slike, Muzika, Video, Preuzimanja, Primljeno, Igre, Sistem (SYS:, LIBS:, DEVS:, FONTS:) |
| Vrste fajlova | tekst, Pero (ODT/DOCX), PDF, tabela, slika, zvuk, video, arhiva (zip, 7z, tar), skripta, Neo BASIC program, program, font, izgled (tema), paket ikona, Markdown, HTML, e-knjiga, nepoznat fajl |
| Sistem | Neo DOS, Pomoć, Podešavanja, Merač, Domar, Riznica, Vremeplov, Testerski sto |

Ikona po vrsti fajla dolazi iz datatypes (226): Fioka prvo pokaže sličicu ako je ima, a ako je nema, ikonu vrste.

## 3. Setovi po temama (paketi ikona)

**PRAVILO (vlasnik, 26. decembar 2026: *„Memoriši kao pravilo da svaka tema ima svoj iconset”*): svaka tema (izgled) ima svoj set ikona.** Važi za sve postojeće izglede i za svaki novi: izgled bez seta ikona nije završen, isto kao što mora da ima Dijaninu odeću, pozadine i traku napretka. Da pravilo važi od prvog dana za svih četrdesetak izgleda, svaki izgled dobija set **izveden iz svog fajla teme** (224): paleta izgleda + jedan od četiri stila (prelivi, ravno, pikseli, neon); ručno nacrtani setovi iz tabele ispod ga zamenjuju kako stižu.

Svaki izgled ima svoj podrazumevani set, a korisnik može da ih meša („Ikone iz drugog izgleda”). Set nije novi crtež nego **paleta + stil** nad istim oblicima, pa je svaki set nekoliko kilobajta; za mali broj ikona pikselni setovi imaju ručno dorađene verzije na 16 i 24 px.

| Set | Stil | Za izgled | Inspired by |
|---|---|---|---|
| **Neo Retrofutura** | hrom, krem, tirkiz, ćilibar, lampica | podrazumevano, Neo Srebro | MagicWB (Amiga, 1993); Tango paleta (2005); Haiku HVIF ikone (2006) |
| **Klasik 8 boja** | osam boja, pikseli na 32 px | Prvi sto, Workbench | MagicWB (Martin Huttenloher, Amiga, 1993, za proveru) |
| **Sjaj** | pune boje, žuti sjaj oko izabrane | Amiga 4, Reaction | GlowIcons (AmigaOS 3.5, 1999); AmigaOS 4 ikone (2006) |
| **Noćni neon** | tamna tela, ružičast i tirkizan neon | 1409 | Candy Icons (Linux, 2019) |
| **Galaksija 83** | zeleni fosfor, pikseli na 24 px | Galaksija, Jugonostalgija | ekran Galaksije (Voja Antonić, 1983) |
| **Ја волим Србију** | crvena, plava, bela, krem platno | 590 do 597 | pirotski ćilim i narodni vez (naš crtež) |
| Ratluk (kasnije) | pastel, sjajni gel | 1408 | Aqua (Mac OS X, 2000) |
| Mek za decu (kasnije) | krupne, okrugle, jasne | 1410, dečji profil | ikone za decu (opšte) |

**Paket ikona kao fajl** (kao NewIcons i Amiga icon pakovi): jedan `.neoicons` fajl (zip) sa paletom, stilom, spiskom koja vrsta fajla dobija koju ikonu, i po želji sopstvenim oblicima ili pikselnim slikama. Prevuci ga u Podešavanja › Izgled › Ikone i odmah se vidi, bez restarta (*probaj pre klika*, 1419). Isti paket se izvozi kao freedesktop tema za Linux programe (723), a `.info` fajlovi iz 1015 mogu da nose ikonu iz paketa.

**Licence:** MagicWB, NewIcons i GlowIcons originalni crteži nisu slobodni za isporuku; **ne kopiramo nijedan piksel**, samo ideju (malo boja, debela kontura, sjaj). Slobodni setovi koje korisnik može sam da uveze kao paket (za proveru licenci pre isporuke): Tango (javno vlasništvo), Haiku ikone (MIT), Papirus (GPL-3.0).

## 4. Kako se koristi

| Gde | Šta |
|---|---|
| Podešavanja › Izgled › Ikone | padajuća lista setova sa pregledom, prekidač *Ikone prate izgled*, klizač veličine 16 do 96 px; *Napredno*: mešanje setova po grupi (diskovi iz jednog, fajlovi iz drugog) |
| Prikaz › Ikone | brz izbor seta, Više opcija… |
| Desni klik na ikonu | *Promeni ikonu…* (iz seta ili iz fajla) |
| Riznica › Ikone | paketi zajednice |
| Centrala tema (439) | uređivač ikona i piksela otvara set |
| Neo DOS | `ICONS SET retrofutura|klasik|sjaj|neon|galaksija|srbija`, `ICONS LIST`, `ICONS INSTALL <fajl>`, `ICONS EXPORT`; SR `IKONE POSTAVI …` |
| Neo BASIC | `ICONS SET "galaksija"` |

Krajnji korisnik: izabere izgled i ikone same prate. Prilagođavanje: mešanje setova, svoj paket, uređivač.

## 5. Predloženi koraci (od 1436; sledeći slobodan posle njih 1442)

| Korak | Šta | Verzija | Procena |
|---|---|---|---|
| 1436 | **Osnovni set Neo Retrofutura**: oko 60 ikona na mreži 64 (proširenje 225), lampica stanja, veze vrsta fajla → ikona kroz datatypes (226), ikone uređaja na stolu kako dolaze (1411) | 1.0 | 3 č-m |
| 1437 | **Svaka tema ima svoj set** (pravilo vlasnika): set izveden iz fajla teme za svaki izgled (paleta + stil), plus ručni setovi Klasik 8 boja, Sjaj, Noćni neon (zatvara skup ikona iz 1409), Galaksija 83, Ја волим Србију; izgled bira svoj set; Podešavanja › Izgled › Ikone, `ICONS SET`; provera u CI-ju da nijedan izgled nije bez seta | 1.0 | 3 č-m |
| 1438 | **Pikselne dorade** za 16 i 24 px u Klasik i Galaksija setu, i uređivač ikona i piksela u Centrali tema (dovršava 439) | 1.0 kraj | 1,5 č-m |
| 1439 | **Ikona prati stanje**: lampica čitanja i pisanja (sa 1016), puna Kanta, stik koji se izbacuje, fajl koji se kopira; sjaj izabrane po setu | 1.0, uz 1016 | 1 č-m |
| 1440 | **Paket ikona kao fajl** (`.neoicons`): uvoz, izvoz, freedesktop izvoz za Linux programe (723), ikona iz paketa u `.info` (1015) | 1.1 | 2 č-m |
| 1441 | **Riznica › Ikone i vodič za crtače**: paketi zajednice, docs/ICON-GUIDE (mreža, paleta, pravila, SR i EN), Ratluk i Mek za decu setovi | 1.1 | 1,5 č-m |

Ukupno: **1.0 = 8,5 č-m**, **1.1 = 3,5 č-m**. Kad se usvoje, upisuju se u ROADMAP-1.0 (SR+EN), tabelu veličina i spisak planiranih updatea.

## 6. Srpski ugao

- Set **Galaksija 83** (zeleni fosfor, Voja Antonić, 1983) i set **Ја волим Србију** (trobojka, pirotski ćilim, vez).
- Imena ikona na srpskoj latinici i ćirilici od prvog dana (Fioka, Kanta, Pero), font ikona sa srpskim oblicima (б, г, д, п, т).
- Ikona fonta pokazuje *Aa* i *Жж*, da se odmah vidi da font ima ćirilicu.

## 7. Inspired by

| Izvor | Platforma | Godina |
|---|---|---|
| MagicWB (Martin Huttenloher, za proveru) | Amiga | 1993 |
| NewIcons (Nicola Salmoria i Eric Sauvageau, za proveru) | Amiga | 1997 |
| GlowIcons | AmigaOS 3.5 | 1999 |
| Workbench 2.0 ikone | Amiga | 1990 |
| Haiku HVIF vektorske ikone | Haiku | 2006 |
| Tango paleta ikona | Linux | 2005 |
| Candy Icons | Linux | 2019 |
| Galaksija ekran (Voja Antonić) | Galaksija | 1983 |

Napomena: komentar u `user/neo-gfx/src/icons.rs` pripisuje MagicWB paletu Romanu Patzneru, a FEATURES Martinu Huttenloheru; proveriti i ispraviti uz korak 1436.
