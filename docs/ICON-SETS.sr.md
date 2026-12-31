# Neo ikone: setovi po temama i retro-futuristički osnovni set (usvojeno)

[English](ICON-SETS.md)

Vlasnik je pitao (26. decembar 2026): *„Da li mogu da se urade iconsetovi slično MagicWB/New Icons i sl. kod Amige i ikon pakovima, po temama? A takođe lepši, retro futuristički osnovni set ikona za vrste fajlova, drajvove i sl.?”*

**Kratak odgovor: da.** Osnova već postoji: korak 225 je napravio Neo ikone kao vektorske oblike sa paletom od 16 boja (MagicWB sivo-plava-bež plus osam Neo boja), u četiri veličine, sa sjajem i setom visokog kontrasta. To su danas samo **8 ikona** (Disk, Fioka, Dokument, Neo DOS, Pomoć, Merač, Korpa, Podešavanja). Ovaj predlog ih proširuje na ceo osnovni set i dodaje setove po temama. **Samo dokumentacija, ništa nije kodirano**; koraci ispod su usvojeni 26. decembra 2026 i upisani u ROADMAP-1.0.

![Pregled: osnovni set od 29 ikona u šest setova po temama](img/icon-sets/icon-sets-sr.png)

Pregled iznad je pravi crtež: isti 29 oblika, šest paleta. Pravi ga `scripts/make-icon-preview.py sr <izlaz.html>`.

**Do sada kodirano (30. decembar 2026):** runda 82 je proširila osnovni set na 34 ikone (mreža 48) i dala svakoj vrsti fajla ikonu u Fioci; runda 83 je dala svih 33 izgleda set (paleta i stil), `ICONS SETS`, `ICONS SET <set>|LOOK` i Podešavanja › Izgled › Ikone. Slika 33 seta: [look-sets-33.png](img/icon-sets/look-sets-33.png). Runda 84 je dodala uređivač boja `ICONS EDIT` i *moj set*. Runda 86 je proširila osnovni set na **60 ikona**, dala devet izgleda njihove ikone (ploča u Korenju, kaseta u Spectrum-u, QL Mikrodrajv, pletena korpa u Ja volim Srbiju…) i dodala `ICONS LIST`, `ICONS MIX` (grupa iz drugog seta), `ICONS TAKE` (jedna ikona iz drugog seta, T u uređivaču), `ICONS SIZE` (16 do 96 px na stolu) i `THEME RESET`. Mreža ostaje 48, ne 64: svi oblici su na njoj i sve veličine se crtaju iz nje. Ostaje: lampica koja pokazuje stanje (1439), dorada piksela na 16 i 24 px, izmena oblika, uvoz slike, paketi `.neoicons` (1440).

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

### Svih 33 izgleda u kodu, svaki sa svojim setom

| # | Izgled | Set ikona |
|---|---|---|
| 0 | Neo Srebro | Neo Retrofutura (osnovni) |
| 1 | ICE | led: providno plavo staklo, tanke linije |
| 2 | Roots | crveno-žuto-zeleno, vinil i zvučnik |
| 3 | ICE 8 | ICE u 8 boja, pikseli |
| 4 | Siva kancelarija | ravno sivo, 3D ivica kao 1995 |
| 5 | Čisto sivo | ravno, jedna boja, tanka kontura |
| 6 | Ja volim Srbiju | trobojka, pirotski ćilim, vez |
| 7 | Visok kontrast | crna, bela, žuta (već u 225) |
| 8 | Ambient | MorphOS stil, meki prelivi |
| 9 | AmigaOS 4 | Sjaj (GlowIcons stil) |
| 10 | Workbench | Klasik 8 boja (MagicWB stil) |
| 11 | AROS | plavo-sivo, AROS duh, naš crtež |
| 12 | Zlatni ormarić | zlato i tamno drvo |
| 13 | GEOS | crno-belo, pikseli 16 px |
| 14 | Spectrum | jarke boje ZX, pikseli, kosa duga |
| 15 | SymbOS | CPC paleta, pikseli |
| 16 | Siva kancelarija 2000 | sivo sa blagim prelivom |
| 17 | Staklo | providno staklo, odsjaj |
| 18 | Retro prozor | 16 boja, pikseli 32 px |
| 19 | Meki dok | krupne, zaobljene, senka |
| 20 | Inje | belo-plavo, inje na ivicama |
| 21 | GEM | crno-belo-zeleno, pikseli |
| 22 | MiNT | GEM sa bojama, oštro |
| 23 | Štamparski sto | papir i olovo, crno na krem |
| 24 | Lila pad | lila i siva, okrugli dugmići |
| 25 | Turbo crno | crno sa crvenim i hromom |
| 26 | Noćna mačka | crno i crveno, oštri uglovi |
| 27 | Starke (jaka boja) | jedna jaka boja na belom |
| 28 | Svetlo okno | svetlo, ravno, tanke linije |
| 29 | Prvi sto | Klasik 8 boja, pikseli |
| 30 | Ratluk | pastel ruža i pistać, sjajni gel |
| 31 | Noćni neon | tamno, ružičast i tirkizan neon |
| 32 | Meko za decu | krupne, okrugle, jasne boje |

Planirani izgledi dobijaju svoj set sa svojim korakom: Opsidijan (1427), Kod (1430 do 1432), Galaksija 83 i Jugonostalgija (580 do 586), Korenje (382 do 388), Mesingana radionica i Anarho, Osternostalgie, Papir i svaki budući izgled.

### Uređivač tema: izmeni ikonu ili bilo koji deo izgleda

Vlasnik (26. decembar 2026): *„Uraditi za sve teme, ostaviti mogućnost izmene ikona ili elemenata tema u theme editoru.”* Centrala tema (439) postaje pun uređivač:

| Šta menjaš | Kako |
|---|---|
| Jednu ikonu | dupli klik na ikonu u setu: uređivač oblika (vektor) i piksela, uzmi istu ikonu iz drugog seta, ili uvezi sliku (PNG, SVG, QOI) |
| Ceo set | paleta seta, stil (prelivi, ravno, pikseli, neon), debljina konture, sjaj, veličina |
| Elemente izgleda | boje, gedžeti (dugmad, klizači, okviri), fontovi, zaobljenje, providnost, pozadine, Dijanina odeća, traka napretka, pokazivač, zvukovi |
| Čuvanje | *Sačuvaj kao moj izgled* pravi kopiju (original se nikad ne gazi), *Vrati na fabričko* po delu ili celom; izvoz u `.neoicons` i fajl teme za deljenje |

Krajnji korisnik ništa ne mora da dira; ko hoće, menja jednu ikonu u dva klika. Neo DOS `THEME EDIT`, `ICONS EDIT <ikona>`, `THEME RESET <deo>`; Neo BASIC isto.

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

## 5. Usvojeni koraci (od 1436; sledeći slobodan posle njih 1442)

| Korak | Šta | Verzija | Procena |
|---|---|---|---|
| 1436 | **Osnovni set Neo Retrofutura**: oko 60 ikona na mreži 64 (proširenje 225), lampica stanja, veze vrsta fajla → ikona kroz datatypes (226), ikone uređaja na stolu kako dolaze (1411) | 1.0 | 3 č-m |
| 1437 | **Svaka tema ima svoj set, za svih 33 izgleda** (pravilo vlasnika, *„Uraditi za sve teme”*): ručno dorađen set za svaki izgled iz tabele u odeljku 3 (paleta + stil + po izgledu nekoliko svojih ikona), set izveden iz fajla teme samo kao privremena zamena za novi izgled; Noćni neon zatvara 1409; izgled bira svoj set; Podešavanja › Izgled › Ikone, `ICONS SET`; CI provera da nijedan izgled nije bez seta | 1.0 | 5 č-m |
| 1438 | **Uređivač tema: izmena ikona i elemenata izgleda** (vlasnik, 26. decembar 2026): Centrala tema (439) menja jednu ikonu (vektor i pikseli, uzmi iz drugog seta, uvezi sliku), ceo set (paleta, stil, kontura, sjaj) i elemente izgleda (boje, gedžeti, fontovi, zaobljenje, providnost, pozadine, Dijanina odeća, traka napretka, pokazivač, zvukovi); *Sačuvaj kao moj izgled*, *Vrati na fabričko*; pikselne dorade na 16 i 24 px | 1.0 kraj | 2,5 č-m |
| 1439 | **Ikona prati stanje**: lampica čitanja i pisanja (sa 1016), puna Kanta, stik koji se izbacuje, fajl koji se kopira; sjaj izabrane po setu | 1.0, uz 1016 | 1 č-m |
| 1440 | **Paket ikona kao fajl** (`.neoicons`): uvoz, izvoz, freedesktop izvoz za Linux programe (723), ikona iz paketa u `.info` (1015) | 1.1 | 2 č-m |
| 1441 | **Riznica › Ikone i vodič za crtače**: paketi zajednice, docs/ICON-GUIDE (mreža, paleta, pravila, SR i EN), Ratluk i Mek za decu setovi | 1.1 | 1,5 č-m |

Ukupno: **1.0 = 11,5 č-m**, **1.1 = 3,5 č-m**. Upisani u ROADMAP-1.0 (SR+EN), tabelu veličina i spisak planiranih updatea.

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

Napomena: zasluga za MagicWB u `user/neo-gfx/src/icons.rs` sada navodi Martina Huttenlohera, kao i FEATURES (ispravljeno u rundi 82, korak 1436).
