# Funkcije, UX i sinergija: jedna slika 1.0, 1.1 i 1.2, i šta dalje (nacrt)

[English](SYNTHESIS.md) · **Srpski** · 31. decembar 2026.

**Stanje: nacrt za vlasnika.** Ništa sa ove strane još nije u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Brojevi koraka 1726 do 1738 su rezervisani samo za ovaj predlog i upisuju se u plan ako ih vlasnik usvoji (odluke u odeljku 9). Svaki broj čovek-meseci (č-m, 1 č-m = 160 sati) i svako poređenje sa drugim sistemima je **procena**, ne merenje.

Vlasnik je tražio (31. decembar 2026): *„Uradi sintetičku analizu features, UX i sinergije programa i trenutno i kasnije (full 1.0, 1.1, 1.2 …) i osmisli dalja poboljšanja i konkurentnost OS-a u responsivnosti, lakoći korišćenja, GUI-ju i za početnika i profesionalca i mogućnostima i lakoći učenja programa.“*

Pročitano za ovu stranu: [FEATURES.sr.md](FEATURES.sr.md), [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), [COMPARISON.sr.md](COMPARISON.sr.md), [EASY-EVERY-DAY.sr.md](EASY-EVERY-DAY.sr.md), [HELP.sr.md](HELP.sr.md), [LEARNING.sr.md](LEARNING.sr.md), [BRAIN.sr.md](BRAIN.sr.md) i dva otvorena nacrta istog dana: UX pregled (PR #415, koraci 1700 do 1713) i *Neo u pozadini* (PR #417, koraci 1714 do 1725).

## 1. Kratak odgovor

| # | Nalaz | Šta to znači za čoveka | Predlog |
| --- | --- | --- | --- |
| 1 | **Plan je bogat, ulaza ima mnogo.** Jedan posao može da se počne iz Neo menija, pretrage Win+Space (921), trake *Šta želiš da uradiš?* (792), *Šta danas radiš?* (1582), *Gotovih poslova* (1717), pretrage menija (1720) i pretrage Prefs-a (1709) | Početnik ne zna na koja vrata da uđe; profesionalac uči sedam mesta | **Jedno polje iza Win tastera** (1731): kucaš i nađeš, glagol i uradiš, prazno pokazuje današnje poslove i skorašnji rad |
| 2 | **„Koliko vidim“ ima šest prekidača**: Jednostavan izgled (1118), *Prikaži stručne opcije* (1217), *Stručno* u svakom programu (1223), tri nivoa vodiča (853), Šegrt/Kalfa/Majstor (897), *Za koga je ovaj računar?* (1488) | Ista ideja pod šest imena; podešavanja mogu da se pobiju | **Jedna lestvica nivoa** (1730): *Jednostavno, Obično, Stručno*, po profilu, uz izuzetak po programu |
| 3 | **Učenje je rasuto na tri verzije**: pomoć i obilazak u 1.0 (366 do 369, 733, 734), *Pokaži mi*, lestvica pomoći i mapa veština u 1.1 uz Mozak (818, 820, 903), lekcije u programima u 1.2 (737) | Na izlasku 1.0 najjače obećanje (*lako se uči*) ima samo pola alata | **Jezgro *Pokaži mi* i laka mapa veština u 1.0** (1734), plus *Prvih 10 minuta* u svakom osnovnom programu (1735) |
| 4 | **Brzina je cilj, još nije ugovor.** Pravilo 100 ms (1415) meri klikove; FEATURES odeljak 4 ima ciljeve; ništa ne čuva otvaranje menija, start programa, otvaranje fajla i buđenje, i ništa ne daje prednost prednjem prozoru | „Brzo“ može polako da se izgubi, PR po PR | **Budžet kašnjenja sa CI kapijom** (1726), **prvo unos i prednji prozor** (1727), **prvo odgovor, pa posao** (1728), **Zašto je sporo?** (1729) |
| 5 | **Konkurentnost visi na dva pitanja koja ljudi prvo postave:** *hoće li moji fajlovi raditi?* i *da li je stvarno brže?* | Bez dokaza Neo deluje kao hobi sistem pored Windows-a, macOS-a i Linux-a | **Znak poverenja za fajl** (1738) i **Neo obećanja**, šest brojeva po ISO-u merenih pored Windows-a i Linux-a na istom računaru (1737) |

Ranije spojeno, kao primer puta: **lestvica tišine** (1484) spojila je pet prekidača za tišinu u jedan, a **Povratak** (1485) sve načine poništavanja u jednu vremensku liniju. Ova strana radi isto za ulaze, nivoe i učenje.

## 2. Šta svaka verzija daje čoveku (sažetak plana)

| Verzija | Veličina (procena) | Početnik dobija | Profesionalac dobija | Učenje | Brzina i osećaj |
| --- | --- | --- | --- | --- | --- |
| **1.0** | oko 5 560 č-m, 92 do 95 % svega | miran sto sa Dijanom, Jednostavan izgled, Brzi panel i Omiljeno po uzoru na Puma telefon (991 do 1000), *Za koga je ovaj računar?*, Pero, Tablica, Rokovnik, Gramofon, NeoFilm Jednostavno, Putnik, Ormar, Kofer sa Windows-a i Mac-a (1560 do 1578), Povratak, lestvica tišine | ceo Neo DOS (~370 komandi) i Neo BASIC, *Prikaži stručne opcije*, `ENVARC:` kao tekst, tri načina za sve, Linux kutija (GIMP, Inkscape, Kdenlive u Neo izgledu), Podešeno za ovaj PC (1477), više monitora | F1/F2 pomoć, obilazak na prvom startu sa *Pokaži mi* (367), *Ako dolaziš sa…* (368), štampano uputstvo (734), mesečno *Učenje sa Neom* | pravilo 100 ms (1415), Tamo gde si stao (1418), efekti po klasi grafike, tražilac zastoja |
| **1.1** | oko 190 do 320 č-m (3,5 do 6 % od 1.0) | profili (dete, običan, stručnjak), Mozak kao lični pomoćnik, Zadatak u DreamCatcher-u, škola, tabla Danas (1247) | nativni pro izgledi (728), Pro izdanja na ArtCraft-u, SDK-ovi (jezik, program, tema), kancelarija sa punim DOCX/ODT, više hardvera 2000 do 2027 | *Pokaži mi kako* (818), lestvica pomoći *Ti prvi* (820), mapa veština (903), puna uputstva po programu (735, 736) | podešavanje za jake mašine (658 do 662), priprema programa i sitni poslovi rastu sa Mozgom |
| **1.2** | oko 150 do 250 č-m (2,5 do 4 % od 1.0) | promena jezika uživo, Pitaj Neo (offline), Neo Oživi za stare PC-jeve, rukopis i dodir | VR/MR (663 do 667), Neo Studio, Cut i strim, svaki Linux program u punom Neo izgledu (750), WebKit/Gecko/Chromium | lekcije u pravom prozoru (737) | 3D sto, prostorni zvuk |
| **1.3** | oko 115 do 180 č-m | sopstvene Neo igre | alati za igre, demoi motora | igre koje uče sistem (GAMES-OS) | |

**Kako čitati tabelu:** 1.0 nosi skoro sve što trebaju početniku i profesionalcu, osim alata za učenje koji Neo čine *lakim za učenje*: oni većinom stižu u 1.1 sa Mozgom. Odeljak 5.3 predlaže da im jezgro dođe ranije.

## 3. Mapa sinergije

### 3.1 Zajednički slojevi koji već spajaju programe (zadržati i proširiti)

| Sloj | Šta daje svakom programu | Programi koji ga koriste (plan) | Napomena |
| --- | --- | --- | --- |
| `neo-ui.library` (Neo Kit) | prozori, meniji u grupama, Jednostavan izgled, balončići, *Zašto ovo nije dostupno?* (1452), meni desnog klika (1412) | svi nativni programi, igre | prirodno mesto za spisak radnji (1732) i lestvicu nivoa (1730) |
| Datatipovi i Smart Drop | otvori, pregledaj i pretvori svaki fajl prevlačenjem | Ormar, Pero, NeoPhoto, NeoFilm, Gramofon, Album, pošta | osnova znaka poverenja za fajl (1738) |
| `ENV:`/`ENVARC:` sa verzijama | svako podešavanje kao tekst, deset verzija unazad | svi programi, Prefs, Neo DOS, Neo BASIC | sloj snage u *lako na vrhu, snaga ispod* |
| Tri načina (sto, Neo DOS, Neo BASIC) | svaka radnja na tri načina | svi | treba jedan spisak radnji da se tri načina nikad ne raziđu (1732) |
| Mozak i `neo-hint.library` | lokalna memorija, najviše 3 predloga dnevno (1715) | DreamCatcher, Pero, Putnik, Pomoć | jedan budžet za svaki glas koji se obraća korisniku (odeljak 3.2) |
| `neo-guide.library` (Neo Vodič) | čarobnjaci sa tri nivoa | Wi-Fi, Instaler, Prefs, Kofer | nosi *Prvih 10 minuta* (1735) |
| Pošalji u…, Uradi sa ovim (1234, 1716) | fajl ili deo teksta ide u pravi program | svi | |
| Zadatak (791, 1.1) i Tamo gde si stao (1418) | otvoren posao se vraća u celini | svi | |

### 3.2 Pojmovi koji postoje na više mesta (spojiti ih)

| Pojam | Gde živi danas (koraci) | Rizik | Predlog |
| --- | --- | --- | --- |
| **Koliko interfejsa vidim** | 1118 Jednostavan izgled, 1217 stručne opcije, 1223 *Stručno*, 853 nivoi vodiča, 897 Šegrt/Kalfa/Majstor, 1488 za koga je PC, 991 do 1000 Puma | prekidači se pobijaju; pomoć mora da objasni šest imena | **1730 Jedna lestvica nivoa**: *Jednostavno, Obično, Stručno*; šest prekidača postaju pogledi na jednu vrednost; Dete je zaključava |
| **Gde počinjem posao** | Neo meni, 921, 792, 1582, 1586, 1702, 1717, 1720, 1709 | početnik se gubi, profesionalac uči mnogo tastera | **1731 Jedno polje iza Win tastera** |
| **Ko mi se obraća** | Dijanini saveti (1712), `neo-hint` (1715), saveti *Brži put* (1719), Mozak (od 816), pomoćnik u DreamCatcher-u, Pitaj Neo (1.2), obaveštenja (1581) | previše glasova; pravilo 3 dnevno može da se zaobiđe | **Jedan glas, jedan budžet**: Dijana je lice, Mozak memorija, `neo-hint` pravila; sve što predlaže ide kroz 1715 i troši jedan dnevni budžet (upisuje se u 1730, bez svog koraka) |
| **Kako učim program** | 366 do 369, 733 do 737, 818, 820, 903, 1587, 1719, LEARNING, Odličja | delovi u tri verzije, nema jedne strane *Pomoć › Ovaj program* | **1734 + 1735**: jedna strana za učenje po programu, *Pokaži mi* i mapa veština u 1.0 |
| **Koji tasteri** | 1713 tastatura svuda, 368 `KEYS FROM`, 1719, 1413 pokreti, sopstvene prečice | tasteri u nekoliko tabela | **1732 spisak radnji**: jedan spisak radnji sa imenom; meniji, tasteri, pokreti, Neo DOS i Neo BASIC čitaju iz njega |

## 4. Konkurentnost (pošteno, procena)

Ocene: ●●●●● najbolji u grupi. *Neo 1.0* je cilj, kurzivom. Konkurenti su ocenjeni onako kako ih običan korisnik vidi krajem 2026, bez našeg merenja (proveriti na stranama proizvođača).

| Oblast | Windows 11 | macOS | ChromeOS | Linux (GNOME/KDE) | Haiku | *Neo 1.0 cilj* | Kako Neo pobeđuje, ili šta ga koči |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Responsivnost (osećaj) | ●●●○○ | ●●●●○ | ●●●●○ | ●●●●○ | ●●●●● | *●●●●●* | mali nativni programi, prvo prednji prozor (1727), budžet u CI (1726) |
| Lakoća za početnika | ●●●○○ | ●●●●○ | ●●●●● | ●●●○○ | ●●●○○ | *●●●●●* | Jednostavan izgled, jedno polje (1731), obične reči, bez reklama i mamaca (pravilo 12) |
| GUI za profesionalca | ●●●●○ | ●●●●○ | ●●○○○ | ●●●●● | ●●●○○ | *●●●●○* | tri načina, `ENVARC:` kao tekst, spisak radnji (1732); pro programi dolaze iz Linux kutije |
| Lakoća učenja programa | ●●○○○ | ●●●○○ | ●●●●○ | ●●○○○ | ●●○○○ | *●●●●●* | *Pokaži mi* u pravom prozoru, prvih 10 minuta, pomoć pisana na srpskom, ne prevedena |
| Programi i fajlovi | ●●●●● | ●●●●○ | ●●●○○ | ●●●●○ | ●●○○○ | *●●●○○* | najslabija tačka: pošten znak (1738), Linux kutija, Pero sa DOCX/ODT |
| Privatnost i rad bez mreže | ●●○○○ | ●●●○○ | ●○○○○ | ●●●●● | ●●●●● | *●●●●●* | bez AI iz oblaka, lokalni Mozak, ništa u pozadini bez „da“ |
| Srpski (oba pisma) | ●●●○○ | ●●●○○ | ●●●○○ | ●●●○○ | ●●○○○ | *●●●●●* | ćirilica i latinica ravnopravne, srpski formati svuda (IPS QR, 3-13-2, datumi) |

**Gde Neo ne može da pobedi u 1.0:** broj programa, igre sa anti-cheat zaštitom, najnoviji hardver od prvog dana, pregledač ravan Chrome-u. Plan odgovara Linux kutijom, Flatpak-om i poštenim oznakama, ne obećanjima.

**Gde Neo može jasno da pobedi:** osećaj (brzina koja se primeti), mir (bez reklama i zanovetanja), učenje u pravom prozoru, tri načina za svaki posao, srpski koji nije dodat naknadno. Ovih pet ide u promociju zajedno sa brojevima (1737).

## 5. Predloženi koraci 1726 do 1738

Svaki korak ima put kroz Neo DOS / GUI / Neo BASIC (pravilo tri načina) i prati opšti GUI princip i *lako na vrhu, snaga ispod*.

### 5.1 Responsivnost

| Korak | Šta | Neo DOS / GUI / Neo BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1726 | **Budžet kašnjenja sa CI kapijom** (proširuje 1415): pokazivač i kucanje na ekranu u jednom kadru; svaki klik odgovara za 100 ms; meni se otvara za 50 ms; nativni program za 0,3 s toplo i 1 s hladno na referentnom PC-ju (Pi 5: 1 s i 2 s); prva strana dokumenta za 0,5 s; buđenje iz spavanja za 2 s. Meri se u QEMU na svakom PR-u (relativno, usporenje preko 10 % obara proveru) i na WRX80 za svaki ISO (apsolutno, tabela u test listi) | `SPEED REPORT`, `SPEED BUDGET` / Merač › Brzina / `SPEED` | RAIL model (tim Google Chrome-a, 2015); granice odziva Jakoba Nielsena (1993); osećaj BeOS-a (Be Inc., 1995) | 1.0 | 1 č-m |
| 1727 | **Prvo unos i prednji prozor**: četiri klase prioriteta u rasporedu Tvrđave i u kompozitoru: unos i pokazivač, prednji prozor, zvuk u režimu Studio, sve ostalo; pomoćnici u pozadini (1721, 1722), indeksiranje i nadogradnje se sklanjaju za 5 ms od bilo kog tastera ili klika | `PRIORITY SHOW`, `PRIORITY FRONT ON\|OFF` / Prefs › Brzina (Stručno) / `PRIORITY` | niti prozora u BeOS-u (Be Inc., 1995); foreground boost u Windows-u (Microsoft, NT 3.1, 1993); input.device prioritet 20 u AmigaOS-u (Commodore, 1985) | 1.0 | 1,5 č-m |
| 1728 | **Prvo odgovor, pa posao**: prozor se pojavi odmah sa okvirom i poslednjom slikom sadržaja, pa se popuni; veliki dokumenti prvo učitaju vidljivu stranu (uz 1660); svaki posao duži od 2 s pokazuje jedan napredak (1226) sa *Otkaži*; ništa ne čeka iza modalnog prozora koji može biti traka u prozoru | — / svaki prozor / `PROGRESS` | slike pri pokretanju u Mac OS X-u (Apple, 2001); progresivni JPEG (JPEG grupa, 1992) | 1.0 | 1 č-m |
| 1729 | **Zašto je sporo?**: dugme u Meraču i u tražiocu zastoja (HANGS) koje u jednoj rečenici kaže šta drži računar (*Putnik ima 34 kartice*, *disk je pun 97 %*, *Linux kutija se nadograđuje*) i nudi jednu popravku sa Povratkom | `WHYSLOW` (SR `ZAŠTOSPORO`) / Merač, Domar / `WHYSLOW$` | kartica energije u Activity Monitor-u (Apple, 2013); Windows Reliability Monitor (Microsoft, 2008) | 1.0 | 0,75 č-m |

### 5.2 Lakoća korišćenja i GUI za početnika i profesionalca

| Korak | Šta | Neo DOS / GUI / Neo BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1730 | **Jedna lestvica nivoa: Jednostavno, Obično, Stručno**: jedna vrednost po profilu, bira se na prvom startu (*Za koga je ovaj računar?*), menja u Brzom panelu i u meniju Prikaz svakog programa; Jednostavan izgled (1118), stručne opcije (1217), *Stručno* (1223), nivoi vodiča (853) i nivoi Mozga (897) čitaju ovu vrednost umesto svoje; program može biti nivo više ili niže od sistema; Dete zaključava nivo; jedan budžet predloga za svaki glas (odeljak 3.2) | `LEVEL SIMPLE\|NORMAL\|EXPERT [program]` (SR `NIVO`) / Brzi panel, Prikaz › Nivo / `LEVEL` | *Personalized menus* u Microsoft Office-u (Office 2000, kao pouka: jedan prekidač, ne skriveni redovi); nivoi korisnika u Nautilus-u (Eazel, 2001); MUI nivoi po programu (Stefan Stuntz, Amiga, 1993) | 1.0 | 1 č-m |
| 1731 | **Jedno polje iza Win tastera**: Win taster otvara jedno polje; kucanje nalazi programe, fajlove, Podešavanja, pomoć i redove menija (921, 1709, 1720); glagol sa predmetom pokreće posao sa planom (792, *napiši pismo banci*); prazno polje pokazuje *Šta danas radiš?* (1582) sa skorašnjim radom (1233) i gotovim poslovima (1717); Neo meni (1702) je isto polje sa svojim redovima ispod | `FIND`, `DO` / Win taster, Neo meni / `FIND$`, `DO` | Spotlight (Apple, 2005); Quicksilver (Blacktree, Mac, 2003); KRunner (KDE, 2008) | 1.0 | 1 č-m |
| 1732 | **Svaka radnja ima ime**: jedan spisak radnji u `neo-ui.library` (na sloju unosa iz 1413): svaki red menija, dugme i pokret je radnja sa imenom, tasterom, Neo DOS komandom i Neo BASIC rečju; meniji, trake alata, prečice, *Pokaži mi*, saveti za tastere (1719), pretraga komandi (1720), makroi (865) i štampana kartica tastera (1736) čitaju iz njega; CI provera obara radnju bez tastera, bez reda pomoći ili bez prevoda | `ACTIONS [program]`, `ACTION RUN <ime>` / Prefs › Tasteri / `ACTION` | ARexx portovi (William Hawes, Amiga, 1987); imenovane komande u Emacs-u (Richard Stallman, 1976); macOS Services (Apple, NeXTSTEP, 1989) | 1.0 | 1,5 č-m |
| 1733 | **Raspored koji nosiš sa sobom**: trake alata i tasteri svakog programa menjaju se prevlačenjem (iz spiska radnji), čuvaju kao `ENVARC:` tekst, izvoze i uvoze kao paket; gotovi paketi *Kao Word*, *Kao Photoshop*, *Kao Premiere*, *Kao Amiga*, *Kao Mac* za one koji dolaze sa drugih sistema (uz `KEYS FROM`, 368) | `KEYS PACK LOAD\|SAVE <ime>` / Prefs › Tasteri, desni klik na traku alata / `KEYS PACK` | gotove mape tastera u Blender-u (Blender Foundation, 2.80, 2019); radni prostori u Photoshop-u (Adobe, CS3, 2007) | 1.0 | 1 č-m |

### 5.3 Učenje programa

| Korak | Šta | Neo DOS / GUI / Neo BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1734 | **Jezgro *Pokaži mi* i laka mapa veština u 1.0** (deo 818 i 903 koji ne traži Mozak ide ranije): Pomoć › Ovaj program pokazuje pet najčešćih poslova sa *Pokaži mi* (okvir pulsira oko pravog dugmeta, korisnik sam klikne) i kratak spisak *već koristiš / probaj sledeće*, brojan lokalno iz spiska radnji, bez Mozga; 1.1 dodaje lični put Mozga (818 *Uradi sa mnom*, 820, puna 903) | `SHOWME <radnja>`, `SKILLS [program]` / Pomoć › Ovaj program / `SHOWME` | pretraga u meniju Help koja pokazuje stavku (Apple, Mac OS X 10.5, 2007); mastery u Khan Academy (2014) | 1.0 (pomereno iz 1.1) | 2 č-m pomereno, 0 novo |
| 1735 | **Prvih 10 minuta u svakom osnovnom programu**: prvo otvaranje Pera, Tablice, Rokovnika, Gramofona, NeoFilm-a, NeoPhoto-a, Putnika i Ormara pokazuje jednu karticu sa tri prava posla (*napiši i pošalji pismo*, *saberi kolonu*, *iseci klip*), svaki na kopiji za vežbu koju Povratak briše; kartica se završava sa *Ispod haube* (sloj snage); jedan format u `neo-guide.library`; CI obara osnovni program bez nje | `LEARN <program> FIRST` / prvo otvaranje, Pomoć › Ovaj program / `LEARN` | prva lekcija u Duolingu pre prijave (2012); Amiga *Insight* lekcije (Commodore, 1985); GEOS lekcija na disketi (Berkeley Softworks, 1986) | 1.0 | 1,5 č-m |
| 1736 | **Kartica tastera za štampu, po programu**: jedna strana iz spiska radnji, na srpskoj latinici, ćirilici i engleskom, za US i srpski raspored tastature, sa Neo DOS i Neo BASIC rečju pored svakog tastera; PDF iz Pomoći, i u štampanom uputstvu (734) | `KEYS CARD <program>` / Pomoć › Kartica tastera / — | šablon funkcijskih tastera za WordPerfect (WordPerfect Corp., 1980-te); nalepnice za tastaturu za DPaint na Amigi (Electronic Arts, 1985) | 1.0 | 0,5 č-m |

### 5.4 Konkurentnost i mogućnosti

| Korak | Šta | Neo DOS / GUI / Neo BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1737 | **Neo obećanja, merena svakim ISO-om**: šest brojeva na jednoj strani: od starta do stola, otvaranje menija, start programa, memorija u mirovanju, bajtovi poslati u pozadini bez „da“ (cilj 0), klikovi za deset svakodnevnih poslova (uz 1493); mereno na WRX80 pored Windows-a 11 i Linux stola na istom računaru; [COMPARISON.sr.md](COMPARISON.sr.md) se osvežava na svakom milestone-u; broj koji se pogorša se piše, ne krije | `PROMISES` (SR `OBEĆANJA`) / O Neo-u › Obećanja / — | Phoronix test suite (Michael Larabel, 2008); strane o vremenu starta Haiku-a (Haiku projekat) | 1.0 | 0,75 č-m |
| 1738 | **Znak poverenja za fajl**: kad se otvori DOCX, XLSX, PPTX, ODT, PSD, KRA, PDF obrazac ili video projekat, mali znak kaže *Otvara se potpuno*, *Otvara se, uz izmene* (šta: fontovi, makroi, slojevi) ili *Samo pregled*, i nudi najbolji program (nativni ili iz Linux kutije) i proveru fontova za srpsku ćirilicu; isti znak u Smart Drop-u i Koferu | `FILECHECK <fajl>` / znak na naslovnoj traci, desni klik › *Koliko se dobro otvara?* / `FILECHECK$` | upozorenje o kompatibilnosti pri snimanju u LibreOffice-u (The Document Foundation, 2011); izveštaj o uvozu u Pages-u (Apple, 2005) | 1.0 | 1 č-m |

**Zbirovi (procena):** novi rad **12,75 č-m**, sve u 1.0 (1726 1, 1727 1,5, 1728 1, 1729 0,75, 1730 1, 1731 1, 1732 1,5, 1733 1, 1735 1,5, 1736 0,5, 1737 0,75, 1738 1); korak 1734 **pomera 2 č-m** iz 1.1 u 1.0. 1.0 raste za oko 14,75 č-m (oko 0,27 %), 1.1 se smanjuje za 2 č-m, 1.2 se ne menja. 1730 i 1731 većinom spajaju postojeće korake, pa je deo cene već uračunat u 1118, 1217, 1223, 921 i 1702; gornji brojevi su samo rad na spajanju.

## 6. Krajnji korisnik i prilagođavanje

| Korak | Krajnji korisnik | Prilagođavanje |
| --- | --- | --- |
| 1726 | sistem ostaje brz kao prvog dana | sopstveni budžet po programu (Stručno), izveštaj uključen ili ne |
| 1727 | kucanje i pokazivač nikad ne zastanu, ni dok se nadograđuje | prednost prednjem prozoru uključena ili ne, po programu |
| 1728 | klik uvek odmah nešto pokaže | slike pri otvaranju uključene ili ne (privatnost), izgled napretka iz teme |
| 1729 | zna zašto je računar spor, u jednoj rečenici | koji se uzroci proveravaju, automatska popravka isključena |
| 1730 | jedan prekidač za „više ili manje na ekranu“ | nivo po programu, zaključavanje za decu, budžet predloga |
| 1731 | jedan taster za sve | šta pokazuje prazno polje, gde se traži, sopstveni glagoli |
| 1732 | svako dugme se objašnjava i ima taster | sopstvena imena i tasteri za svaku radnju, makroi od radnji |
| 1733 | tasteri starog sistema rade od prvog dana | sopstveni paketi, paket na stiku za drugara |
| 1734 | uči program radeći, u pravom prozoru | brzina *Pokaži mi*, spisak veština uključen ili ne |
| 1735 | tri prava rezultata u prvih deset minuta | kartica isključena, sopstveni poslovi na kartici (učitelj, roditelj) |
| 1736 | kartica tastera na papiru pored tastature | koje radnje idu na karticu, veličina A4 ili A5 |
| 1737 | vidi dokaz, ne parole | koji se brojevi pokazuju, sopstvena merenja |
| 1738 | pre rada zna da li će fajl preživeti | znak isključen, omiljeni program po vrsti fajla |

## 7. Srpski ugao

| Korak | Srpski ugao |
| --- | --- |
| 1726 | budžeti i za Pi 5 i za starije PC-jeve česte u srpskim školama i kancelarijama (Intel 6. do 10. generacije sa 8 GB) |
| 1729 | odgovori na običnom srpskom (*Putnik ima 34 kartice otvorene*), nikad prevedeni žargon |
| 1730 | nivoi *Jednostavno, Obično, Stručno*; profil Dete za škole gde više đaka deli jedan računar |
| 1731 | polje razume srpske padeže i oba pisma (*pismo banci*, *писмо банци*) i glagole kao *napiši, izračunaj, pošalji* |
| 1733 | paket *Kao u školi* sa tasterima koji se uče na časovima informatike (navike iz Windows-a i Word-a) |
| 1735 | prvi poslovi iz srpskog života: zahtev opštini, kućni budžet u dinarima, raspored časova, pozivnica za slavu |
| 1736 | kartica tastera za srpsku latinicu i ćirilicu, gde Z i Y menjaju mesta, pa je svaki taster nacrtan tamo gde stvarno jeste |
| 1737 | obećanja merena i na tipičnom računaru iz srpske škole, objavljena prvo na srpskom |
| 1738 | provera da DOCX iz državne službe zadrži ćirilične fontove i polja obrasca; PDF-ovi sa eUprave |

## 8. Predloženi redosled

| Redom | Koraci | Zašto |
| --- | --- | --- |
| 1 | 1726, 1727 | budžet i prioriteti čuvaju svaku sledeću rundu |
| 2 | 1732 | spisak radnji je osnova za 1731, 1733, 1734, 1736 i savete za tastere iz 1719 |
| 3 | 1730, 1731 | dva spajanja, pre nego što stignu novi prekidači i ulazi |
| 4 | 1728, 1729 | osećaj i poverenje |
| 5 | 1734, 1735, 1736 | učenje, uz prve završene osnovne programe (prvo Pero) |
| 6 | 1738, 1733, 1737 | konkurentnost, spremno pre promocije (prvi video januar 2027) |

Ovaj redosled ide posle prioriteta Pera (1660 do 1668) i tekuće tabele kodiranja, i ne pomera ništa već dogovoreno.

## 9. Odluke za vlasnika

| # | Pitanje | Opcije | Preporuka |
| --- | --- | --- | --- |
| D1 | Usvojiti dva spajanja (lestvica nivoa 1730, jedno polje 1731)? | da / samo lestvica nivoa / ne | **da**: manje prekidača pre nego što stigne više programa |
| D2 | Pomeriti jezgro *Pokaži mi* i laku mapu veština iz 1.1 u 1.0 (1734)? | da / ostaviti u 1.1 | **da**: *lako se uči* je najjače obećanje na izlasku |
| D3 | Budžet kašnjenja (1726): da li sporiji PR obara CI ili samo upozorava? | obara preko 10 % / samo upozorenje | **obara**, uz stručni izuzetak za PR koji kaže zašto |
| D4 | Objaviti Neo obećanja pored Windows-a 11 i Linux-a (1737)? | da, i loše brojeve / samo Neo brojeve | **da, pošteno**: jedan objavljen lošiji broj gradi više poverenja nego deset skrivenih |
