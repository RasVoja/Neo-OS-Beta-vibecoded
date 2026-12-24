# Zduhači: Neo-ova sopstvena fantazijska strategija za 1.3

[English](STORMWARDENS.md) · **Srpski** · Plan, 24. decembar 2026 · Samo dokumentacija, ništa nije kodirano

Vlasnik je izabrao (24. decembar 2026, opcija **A**): *sopstvenu Neo igru inspirisanu igrom Master of Magic, za 1.3, sa novim pravilima, Neo izgledom i zvukom*. **Zduhači** (EN *Stormwardens*) je radni naziv. Svaki broj rada je **procena** (1 č-m = 160 sati). Koraci **1353 do 1363** u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md).

## 1. Šta uzimamo, a šta ne

| Uzimamo (opšte ideje žanra, našim rečima) | Ne uzimamo |
| --- | --- |
| Strategiju na poteze u svetu mašte: istraži mapu, osnuj gradove, istražuj magiju, okupi junake i bij bitke na posebnom polju | Nikakav kod, podatke, tabele, tekst, sliku, zvuk, muziku ni ime iz originalne igre |
| Čarobnjaka kao lik igrača, izabranog na početku | Nijedan deo dekompilacije (na primer `ankrh/mom-matching-decomp`): ljudi koji pišu Zduhače taj kod **ne čitaju** (čista soba) |
| Mapu sveta i poseban ekran za taktičku bitku | Škole magije, narode, čini, čudovišta, svetove ni način pobede iz originala |
| | Ime *Master of Magic* u naslovu, menijima ili na kutiji; stoji samo u redu *Inspirisano* i u O programu |

**Neo nikad ne isporučuje originalnu igru ni njene podatke.** Ko poseduje original već može da ga pokrene u Arkadi kroz DOSBox sa svojim fajlovima, kao na strani *Donesi svoje fajlove igre* za OpenXcom ([GAMES.sr.md](GAMES.sr.md)); to nije deo ovih koraka.

## 2. Igra ukratko

Ti si **zduhač**, čuvar od oluje iz srpskog narodnog verovanja: čovek čiji duh za vreme nevremena napušta telo i u oblacima se bori sa tuđim zduhačima, da grad ne padne na njegova polja. Tvoja zemlja je mlada zemlja sela, reka i planina. Tuđi zduhači žele istu zemlju. Čuvaš svoj narod, širiš gradove, učiš stare basme, pozivaš junake i bića iz narodnih priča, a na kraju osvajaš zemlju mirom, saborom ili ukroćivanjem Velike oluje.

| | |
| --- | --- |
| Žanr | Fantazijska strategija na poteze (4X: istraži, širi se, iskoristi, pobedi) |
| Igrači | 1 igrač protiv 1 do 5 računarskih protivnika; *hot seat* za 2 do 4 osobe na jednom računaru; LAN kroz Beehive kasnije (pitanje 4) |
| Dužina | Kratka partija oko 2 sata, duga 15 do 30 sati |
| Profili | Normalni i Pro profil; **dečji profil** ima svoj blagi način (odeljak 6) |
| Pravi se u | Rust na `neo-game.library` (924) i `neo-25dgui.library` (796); scenariji, događaji i modovi u Neo BASIC-u |

## 3. Pravila na visokom nivou

### 3.1 Svet: Java i Nav

| Deo | Šta je |
| --- | --- |
| **Java** (budni svet) | Površina: ravnice, rečne doline, šume, planine, močvare, morska obala. Mapa od šestouglova, nova u svakoj partiji (seme koje možeš da podeliš) ili iz scenarija |
| **Nav** (donji svet) | Pećine, podzemne reke i dvorane predaka ispod iste mape. Ulazi se kroz **propasti** i stare bunare. Manje gradova, jača bića, retka ruda |
| **Kladenci** | Mesta snage na oba nivoa. Kladenac koji držiš daje **snagu** svakog poteza; napušten kladenac budi biće koje ga čuva |
| **Magla rata** | Vidiš samo ono što vide tvoji gradovi, jedinice i oluje |

### 3.2 Vreme je bojno polje (pravilo samo naše)

Svakog poteza preko mape idu **vremenski frontovi**: kiša, sunce, vetar, magla, sneg i **grad**. Zduhači troše snagu da **skrenu** front za jedno ili dva polja, da ga pojačaju ili razbiju.

| Vreme | Na mapi | U bici |
| --- | --- | --- |
| Kiša | Polja daju više hrane sledećeg poteza | Basme vatre su slabije, zemlja je blato |
| Sunce | Normalno | Normalno |
| Vetar | Lađe i leteća bića idu dalje | Strele češće promaše |
| Magla | Vojske ispod nje su skrivene | Kratak pogled, napadi iz zasede |
| Sneg | Kretanje po planinama košta više | Spore jedinice |
| **Grad** | Uništava žetvu grada na jedan potez, osim ako ga zduhač ne odbije | Ranjava svaku jedinicu na otvorenom |

Teranje grada na tuđa polja je prva svađa zduhača, kao u narodnim pričama. Dva zduhača mogu da se **pobiju u oblacima** oko jednog fronta: kratak dvoboj snage odlučuje ko ga vodi.

### 3.3 Tvoj zduhač

Na početku biraš lik, ime i **rod**, pa deliš **jedanaest poena** na **darove** iz pet škola:

| Škola | Oblast | Primeri basmi, naša imena |
| --- | --- | --- |
| **Nebo** | Grom, vetar, vreme | *Odbij grad*, *Munja na brdu*, *Vedro nebo* |
| **Voda** | Reke, vile, lečenje | *Lekoviti izvor*, *Prelaz preko reke*, *Zov vile* |
| **Gora** | Šume, zveri, rast | *Stari hrast*, *Čopor vukova*, *Skrivena staza* |
| **Ognjište** | Dom, kovaštvo, zanat, gradovi | *Jaki bedemi*, *Kovačev blagoslov*, *Dobra žetva* |
| **Nav** | Preci, snovi, donji svet | *Glas predaka*, *Noćna straža*, *Staza snova* |

Više poena u školi znači više i jačih basmi iz nje i jeftinije bacanje. I **osobina** košta poene, na primer *Rođen u oluji* (skretanje košta manje), *Dobar domaćin* (junaci dolaze ranije), *Kovač* (jeftiniji predmeti).

Basme se **uče** (istraživanje, iz snage i iz škola u gradovima) i **bacaju** snagom, na mapi ili u bici. Basma može da traje više poteza; tada košta snagu svakog poteza.

### 3.4 Gradovi i privreda

| Šta | Čemu služi |
| --- | --- |
| Četiri veličine | Zaselak, selo, varoš, grad; prvi grad je **prestonica** |
| Četiri resursa | **Hrana** (rast), **dukati** (zgrade, održavanje, najam), **snaga** (basme, iz kladenaca i svetilišta), **ugled** (junaci i bića dolaze kod tebe) |
| Zgrade | Vodenica, kovačnica, pijaca, škola, bedemi, kula stražara, svetilište predaka, pristanište, štala i druge; svaka zgrada otvara jedinice ili basme |
| Narodi | **Ratari**, **Gorštaci**, **Brodari**, **Šumari**, **Rudari** (u Navu). Svaki narod ima svoje jedinice i jednu zgradu koju samo on gradi |
| Nemir | Previsok porez, glad ili izgubljena bitka unose nemir u grad; **zavetina** (seoska slava) ga smiruje |

### 3.5 Junaci, jedinice i bića

- **Jedinice** dolaze iz zgrada u gradu: kopljanici, strelci, konjanici, lađari, rudari.
- **Junaci** dolaze po ugledu: hrabri likovi iz narodnih priča sa našim imenima i pričama (stari epovi su javno dobro; pišemo svoje verzije). Junak skuplja iskustvo, nosi do tri predmeta i vodi odred.
- **Bića iz srpskog folklora** dolaze basmama ili se sreću u svetu: *vila*, *zmaj* (srpski zmaj, zaštitnik), *ala* (demon oluje, neprijatelj), *aždaja*, *vukodlak*, *karakondžula*, *drekavac*, *bauk*, *psoglavi*. Svako ima svoja pravila koja pišemo mi.
- **Predmeti** se kuju u kovačnici uz *Kovačev blagoslov*: biraš oblik i dve ili tri moći.
- **Basetka Dijana** je izvidnica koja nanjuši kladence i skrivene staze (jedna po partiji, kao pozdrav logou).

Odred na mapi ima najviše **osam** jedinica.

### 3.6 Bitke

- Kad se dva odreda sretnu, otvara se **bojno polje**: malo polje od šestouglova sa terenom i vremenom tog polja mape.
- Redosled po brzini; kreni, udari, gađaj ili baci basmu. Zduhač baca basme izdaleka snagom, i kad nije na polju.
- Dugme **Sama bitka** za nestrpljive, **povlačenje** u svakom trenutku (gubi se kretanje jednog poteza).
- Bedemi, kule i reke su važni; magla skriva drugu stranu; grad i munje dolaze iz vremena na mapi.

### 3.7 Protivnici, diplomatija i pobeda

- Svaki računarski protivnik ima karakter (oprezan, pohlepan, gord, prijateljski) i školu koju voli.
- **Diplomatija:** mir, trgovina, zajednička odbrana od grada, razmena basmi, dar. Pogažena reč se pamti.
- **Sabor**: svakih 25 poteza sastaju se gradovi zemlje. Svaki grad ima glas; zduhač koji dobije dve trećine glasova postaje **Zaštitnik zemlje**.

| Način pobede | Šta treba |
| --- | --- |
| **Mir nad zemljom** | Svaki protivnik pobeđen ili u trajnom savezu sa tobom |
| **Sabor** | Dve trećine glasova Sabora na jednom zasedanju |
| **Ukroćivanje Velike oluje** | Kasno u igri u Navu se budi **Ala** i šalje oluju preko cele mape. Ko je ukroti (duga basma i bitka sa Alom) pobeđuje, kako god da mapa izgleda |

## 4. Srpski ugao

| Gde | Šta |
| --- | --- |
| Ideja | Zduhač i njegova borba protiv grada dolaze iz srpskog i južnoslovenskog narodnog verovanja |
| Bića | *Vile*, *zmaj*, *ala*, *aždaja*, *vukodlak*, *karakondžula*, *drekavac*, *bauk*, *psoglavi*, svako sa kratkim tekstom u Pomoći prema etnološkim radovima, našim rečima |
| Mesta | Mape i scenariji sa imenima iz srpske istorije i prirode (Ras, Golubac, Smederevo, Đerdap, Rtanj, Tara, Stara planina, Kosovo polje); scenario *Deset oluja nad Rtnjem* |
| Slike | Slike događaja u stilu **srpske naivne umetnosti** (Kovačica, Jagodina), crtamo ih mi |
| Muzika | Naša muzika u Gramofonovoj Produkciji (CC0 semplovi koraka 872); zvuk frule, gusala, tamburice i kavala; stare narodne melodije (javno dobro) u novim aranžmanima |
| Jezik | Srpski ćirilica i latinica i engleski od prvog builda; imena basmi u narodnom duhu |

## 5. U Neo sistemu

| Deo | Kako |
| --- | --- |
| Arkada | Ikona u Arkada › Neo igre, Neo meni › Igre › Neo igre, pull-down meni Arkada › Neo igre |
| Neo DOS | `IGRA POKRENI zduhaci` (EN `GAME RUN stormwardens`), `IGRA NOVA zduhaci SEME 1234`, `IGRA REZULTATI zduhaci` |
| Neo BASIC | `GAME "zduhaci", "new"`; skripte scenarija sa `ON TURN`, `ON BATTLE`, `EVENT`, `WEATHER`, `UNIT`, dvojezične reči (815) |
| Snimci | `DOCS:Games/Zduhaci/`, jedan fajl po partiji, čuva ih DeLorean; podešavanja u `ENVARC:games/zduhaci` po profilu |
| Biblioteke | `neo-game.library` (924), `neo-25dgui.library` (796, izometrijska mapa), `neo-3dsound.library` (797, oluja oko tebe), `neo-ahi.library` |
| Tasteri | Strelice ili W A S D pomeraju pogled, Space završava potez, Enter otvara grad, Esc meni; nijedan taster na Z ili Y |
| Lako na vrhu, moć ispod | *Brza partija* u tri klika; napredne opcije (veličina mape, jačina vremena, period Sabora, pravila uključi i isključi) jedan klik dalje |

## 6. Dečji profil i pristupačnost

- **Blagi način:** bez krvi; pobeđena jedinica „beži kući”; Ala je veliki namrgođeni oblak; protivnici su prijateljski i spori; Dijana jednom objasni svaku novu stvar.
- **Učenje:** kratak tutorijal u prvom scenariju; strana svakog bića priča pravu narodnu priču; može u Neo školi kao čas o folkloru.
- **Kontrole za svakoga** (933): svaki taster može da se premesti, palete za daltoniste, veća slova, način bez trepćućeg svetla, sporije animacije.

## 7. Faze i koraci

| Faza | Korak | Šta | DOS / GUI / BASIC | Inspirisano (izvor, platforma, godina) | Oko |
| --- | --- | --- | --- | --- | --- |
| 1 Temelj | 1353 | **Knjiga pravila i podaci**: naša knjiga pravila SR i EN, naš format tabela (`.neotbl`) za jedinice, basme, zgrade, narode i bića, pravilo čiste sobe upisano u CONTRIBUTING za igru, strane *Inspirisano* i zasluge | Pomoć › Zduhači › Pravila; `IGRA PRAVILA zduhaci` | Master of Magic (SimTex i MicroProse, DOS, 1994); Civilization (MicroProse, DOS, 1991) | 1 č-m |
| 2 Mapa sveta | 1354 | **Mapa sveta**: mapa Jave i Nava od šestouglova, generator sa semenom, reke, propasti, kladenci, magla, izometrijski prikaz na `neo-25dgui.library`, pomeranje i zum, mala mapa | Arkada › Neo igre › *Zduhači*; `IGRA NOVA zduhaci SEME n` | Civilization (1991); Heroes of Might and Magic (New World Computing, DOS, 1995); Wesnoth (slobodna, 2005) | 3 č-m |
| 2 Mapa sveta | 1355 | **Gradovi i privreda**: četiri veličine, četiri resursa, zgrade, pet naroda, nemir i zavetine, prozor grada u Neo Kit-u | prozor grada; `TOWN` u skriptama scenarija | Master of Orion (SimTex, DOS, 1993); Settlers (Blue Byte, Amiga, 1993) | 2,5 č-m |
| 2 Mapa sveta | 1356 | **Vremenski frontovi i borba u oblacima**: frontovi koji idu, skretanje, grad na poljima, kratak dvoboj snage | Mapa › Vreme; `WEATHER` u BASIC-u | srpsko narodno verovanje o zduhaču (folklor); Populous (Bullfrog, Amiga, 1989) | 1,5 č-m |
| 3 Zduhači | 1357 | **Tvoj zduhač**: lik, rod, jedanaest poena na pet škola, osobine, istraživanje basmi, bacanje na mapi, basme koje traju više poteza | Nova partija › *Tvoj zduhač*; `IGRA NOVA ... ZDUHAC fajl` | Master of Magic (1994); Populous II (Bullfrog, Amiga, 1991) | 3 č-m |
| 3 Zduhači | 1358 | **Junaci, jedinice, bića i predmeti**: folklorni bestijarij sa našim pravilima i tekstovima, junaci po ugledu, iskustvo, kovačnica za predmete, Dijana izvidnica | prozori jedinice i junaka; `UNIT`, `HERO` | Heroes of Might and Magic (1995); Age of Wonders (Triumph Studios, Windows, 1999) | 2 č-m |
| 4 Bitke | 1359 | **Taktičke bitke**: polje od šestouglova prema polju mape, redosled po brzini, gađanje, basme, bedemi, vreme u bici, sama bitka i povlačenje | ekran bitke; `ON BATTLE` | Master of Magic (1994); Battle Isle (Blue Byte, Amiga, 1991); Wesnoth (2005) | 3,5 č-m |
| 5 Protivnici | 1360 | **Računarski protivnici i Sabor**: karakteri protivnika, diplomatija, pamćenje pogažene reči, Sabor i glasovi, Velika oluja i tri načina pobede; sve na lokalnom računaru, bez mreže i bez AI iz oblaka | prozor Diplomatija; ekran Sabora | Master of Orion (1993); diplomatija u Civilization-u (1991); Freeciv AI (slobodan, 1996) | 3 č-m |
| 6 Izgled i zvuk | 1361 | **Izgled i zvuk u Neo stilu**: polja mape i jedinice koje crtamo mi i CC0 prerađeni kroz 926, slike događaja u stilu naivne umetnosti, muzika i efekti iz Gramofona, oluja u prostornom zvuku (797), paleta svake Neo teme kao opcija | Podešavanja › Izgled; `ASSETS CHECK zduhaci` | srpska naivna umetnost (Kovačica, 1950-te); Protracker (Amiga, 1990) | 3 č-m |
| 7 Neo BASIC | 1362 | **Scenariji, događaji i modovi u Neo BASIC-u**: `ON TURN`, `EVENT`, `WEATHER`, `UNIT`, nove tabele; uređivač mapa i scenarija u Neo BASIC IDE-u (koristi 928); čarobnjak *Napravi svoj scenario* (852); `.neogame` paket za Riznicu (936) | Neo BASIC IDE › *Scenario za Zduhače*; `IGRA UREDI zduhaci` | AMOS (Europress, Amiga, 1990); Warcraft III World Editor (Blizzard, 2002); Wesnoth WML (2005) | 2 č-m |
| 8 Završnica | 1363 | **Završnica**: meniji i ikone, Pomoć SR i EN, tutorijal sa Dijanom, dečji blagi način, kontrole za svakoga, hot seat, testovi igre sa snimljenim potezima (937), prvo x86_64 (ARM se gradi, netestirano), scenario *Deset oluja nad Rtnjem* | Pomoć › Zduhači; `IGRA TEST zduhaci` | hot seat u Heroes of Might and Magic (1995); Doom demo snimci (id Software, 1993) | 2 č-m |
| | | **Zduhači ukupno** | | | **26,5 č-m** |

Redosled rada: 1353, pa 1354 do 1356 (mapa za igranje sa gradovima i vremenom), 1357 i 1358, 1359 (prva cela partija protiv jednog protivnika), 1360, 1361, 1362, 1363. Faze 6 i 7 mogu da idu uporedo sa fazama 4 i 5.

**Inspirisano** (izvor, platforma, godina): Master of Magic (SimTex, izdavač MicroProse, MS-DOS, 1994); Master of Orion (SimTex i MicroProse, MS-DOS, 1993); Civilization (MicroProse, MS-DOS i Amiga, 1991); Heroes of Might and Magic (New World Computing, MS-DOS, 1995); Age of Wonders (Triumph Studios, Windows, 1999); Battle Isle (Blue Byte, Amiga, 1991); Populous (Bullfrog, Amiga, 1989); The Battle for Wesnoth (slobodna, GPL, 2005); Freeciv (slobodan, GPL, 1996); srpsko narodno verovanje o zduhaču i bića srpskog folklora (folklor, javno dobro).

## 8. Otvorena pitanja za vlasnika

| # | Pitanje | Danas |
| --- | --- | --- |
| 1 | **Licenca za `ankrh/mom-matching-decomp`.** Dekompilacija komercijalne igre obično nije slobodna: originalni kod pripada vlasniku igre bez obzira na licencu koju repozitorijum pokazuje. Da li je potpuno držimo podalje (naš predlog), ili neko kasnije treba da je proveri za drugu upotrebu, na primer samo za vlasnikovu kopiju u Arkadi? | **Otvoreno.** Zduhači je ne čitaju i ne koriste ni u jednom slučaju |
| 2 | Ime: **Zduhači / Stormwardens**, ili drugo (na primer *Čuvari oblaka*, *Basme*, EN *Storm Keepers*) | Radni naziv |
| 3 | Da li originalna igra za vlasnike u Arkadi (DOSBox sa tvojim fajlovima, kao kod OpenXcom-a) treba da bude poseban mali korak? Žig *Master of Magic* danas ima drugog vlasnika (treba proveriti) | Nije korak |
| 4 | Igra preko LAN-a i interneta kroz Beehive: u 1.3 ili kasnije? | Samo hot seat u 1363 |
| 5 | Da li je dečji blagi način jedini u dečjem profilu, ili roditelj može da dozvoli normalni? | Samo blagi |
| 6 | Da li junaci nose imena pravih epskih junaka (Marko, Miloš, Strahinja; javno dobro), ili samo izmišljena imena u njihovom duhu? | Izmišljena imena u njihovom duhu |

Vidi i: [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), [GAMES.sr.md](GAMES.sr.md), [GAMES-1.3-PROPOSAL.sr.md](GAMES-1.3-PROPOSAL.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md).
