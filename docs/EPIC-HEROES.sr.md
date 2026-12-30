# Epski junaci: Neo-ova sopstvena fantazijska strategija za 1.3

[English](EPIC-HEROES.md) · **Srpski** · Plan, 24. decembar 2026 · Samo dokumentacija, ništa nije kodirano

Vlasnik je izabrao (24. decembar 2026, opcija **A**): *sopstvenu Neo igru inspirisanu igrom Master of Magic, za 1.3, sa novim pravilima, Neo izgledom i zvukom*. Ime je **Epski junaci** (EN *Epic Heroes*), odluka vlasnika od 24. decembra 2026, sa pravim imenima junaka srpskih epskih pesama; istog dana vlasnik je stavio **igru preko LAN-a i interneta** u 1.3, za ovu igru i za sve naše igre (koraci 1370 do 1373). Svaki broj rada je **procena** (1 č-m = 160 sati). Koraci **1359 do 1374** u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md).

## 1. Šta uzimamo, a šta ne

| Uzimamo (opšte ideje žanra, našim rečima) | Ne uzimamo |
| --- | --- |
| Strategiju na poteze u svetu mašte: istraži mapu, osnuj gradove, istražuj magiju, okupi junake i bij bitke na posebnom polju | Nikakav kod, podatke, tabele, tekst, sliku, zvuk, muziku ni ime iz originalne igre |
| Čarobnjaka kao lik igrača, izabranog na početku | Nijedan deo dekompilacije (na primer `ankrh/mom-matching-decomp`): ljudi koji pišu Epske junake taj kod **ne čitaju** (čista soba) |
| Mapu sveta i poseban ekran za taktičku bitku | Škole magije, narode, čini, čudovišta, svetove ni način pobede iz originala |
| | Ime *Master of Magic* u naslovu, menijima ili na kutiji; stoji samo u redu *Inspirisano* i u O programu |

**Neo nikad ne isporučuje originalnu igru ni njene podatke.** Ko poseduje original (na primer kopiju kupljenu na GOG-u ili Steam-u) može da ga pokrene u Arkadi kroz DOSBox sa svojim fajlovima, kao na strani *Donesi svoje fajlove igre* za OpenXcom ([GAMES.sr.md](GAMES.sr.md)); vlasnik je to odobrio 24. decembra 2026, pa je to korak **1374**.

## 2. Igra ukratko

Ti si **zduhač**, čuvar od oluje iz srpskog narodnog verovanja: čovek čiji duh za vreme nevremena napušta telo i u oblacima se bori sa tuđim zduhačima, da grad ne padne na njegova polja. Tvoja zemlja je mlada zemlja sela, reka i planina. Tuđi zduhači žele istu zemlju. Čuvaš svoj narod, širiš gradove, učiš stare basme, pozivaš junake i bića iz narodnih priča, a na kraju osvajaš zemlju mirom, saborom ili ukroćivanjem Velike oluje.

| | |
| --- | --- |
| Žanr | Fantazijska strategija na poteze (4X: istraži, širi se, iskoristi, pobedi) |
| Igrači | 1 igrač protiv 1 do 5 računarskih protivnika; *hot seat* za 2 do 4 osobe na jednom računaru; igra preko **LAN-a i interneta** za 2 do 6 ljudi (1370 do 1372), ljudi i računarski protivnici zajedno |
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
- **Junaci** dolaze po ugledu i po njima se igra zove: junaci **srpskih epskih pesama**, sa pravim imenima. Epske pesme su usmena narodna poezija koju su sakupili Vuk Karadžić (1814 do 1862) i drugi i javno su dobro; tekst, pravila i slika svakog junaka su naši, ispričani sa poštovanjem prema pesmama. Junak skuplja iskustvo, nosi do tri predmeta i vodi odred.

| Junak | Iz epike | U igri (naša pravila) |
| --- | --- | --- |
| **Kraljević Marko** i njegov konj **Šarac** | Najomiljeniji junak epike | Vrlo jak u dvoboju, Šarac ide daleko; ponekad popije pa izgubi potez |
| **Miloš Obilić** | Kosovski ciklus | Najhrabriji u bici protiv jačeg neprijatelja; daje hrabrost celom odredu |
| **Banović Strahinja** | Njegova pesma | Nikad ne ostavlja zarobljenog druga; bonus kad oslobodi junaka ili grad |
| **Starina Novak** i **Deli-Radivoje** | Hajdučke pesme | Zaseda i magla; idu kroz šumu i planinu bez puta |
| **Relja Krilatica** | Pesme Markovog doba | Brz, skoro leti; izvidnik i glasnik |
| **Zmaj Ognjeni Vuk** | Pesme o despotu Vuku | Pola čovek, pola zmaj; jedini junak koji može da se bori sa Alom u oblacima bez zduhača |
| **Jug Bogdan i devet Jugovića** | Kosovski ciklus | Dolaze kao jedan porodični odred; jači zajedno |
| **Kosovka devojka** | Njena pesma | Leči posle bitke i vraća ranjene |
| **Majka Jugovića** | Njena pesma | Podiže ugled svakog grada koji poseti |

  Još junaka dolazi sa scenarijima (Neo BASIC, 1368). U dečjem profilu junaci ostaju, bez krvi i bez smrti: pobeđen junak ide kući da se odmori.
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

### Gosti iz Zaludije: omaži (vlasnik, 30. decembar 2026, korak 1465)

Vlasnik: *„Iste likove kao omaž možemo ubaciti i u naše Heroje.”* Isti likovi kao u igrama Zaludije ([SATIRE-GAME-1.3-PROPOSAL.sr.md](SATIRE-GAME-1.3-PROPOSAL.sr.md)), u srednjovekovnom ruhu, kao slučajni događaji i gosti na mapi.

| Gost | Omaž | U igri |
| --- | --- | --- |
| Putujući trgovac sa kolicima na tri točka | *Mućke* (BBC, 1981) | Prodaje „pravi” mač Kraljevića Marka, pa još jedan; predmet je ponekad koristan, češće nije |
| Kafedžija koji krije svetinju u kobasici i glasnik koji sve kaže dvaput | *'Alo 'Alo!* (BBC, 1982) | Događaj u gradu: sakrivena relikvija, poruka koju moraš da čuješ dvaput |
| Dvorski činovnik *Odeljenja za smešan hod* | *Leteći cirkus Montija Pajtona* (BBC, 1969) | Jedinica prolazi kroz grad samo ako prijavi hod; daje bonus kretanja |
| Vitez koji ne priznaje ranu | *Monty Python and the Holy Grail* (film, 1975) | Čuva most; što je više povređen, to tvrdoglavije kaže da je to ništa (naše reči) |
| Jova Glasina i Vo Belko | Zaludija (naši likovi) | Jova prodaje glasine o susedima, Belko daje savet |

Isto pravilo kao u Zaludiji: samo naše reči i crteži, bez imena likova, rečenica, muzike i slika iz serija i filma, *Monty Python* samo u zaslugama, sve pod prekidačem *Šale*; u dečjem profilu samo blagi događaji.

## 5. U Neo sistemu

| Deo | Kako |
| --- | --- |
| Arkada | Ikona u Arkada › Neo igre, Neo meni › Igre › Neo igre, pull-down meni Arkada › Neo igre |
| Neo DOS | `IGRA POKRENI epskijunaci` (EN `GAME RUN epicheroes`), `IGRA NOVA epskijunaci SEME 1234`, `IGRA REZULTATI epskijunaci` |
| Neo BASIC | `GAME "epskijunaci", "new"`; skripte scenarija sa `ON TURN`, `ON BATTLE`, `EVENT`, `WEATHER`, `UNIT`, dvojezične reči (815) |
| Snimci | `DOCS:Games/EpskiJunaci/`, jedan fajl po partiji, čuva ih DeLorean; podešavanja u `ENVARC:games/epskijunaci` po profilu |
| Biblioteke | `neo-game.library` (924), `neo-25dgui.library` (796, izometrijska mapa), `neo-3dsound.library` (797, oluja oko tebe), `neo-ahi.library` |
| Tasteri | Strelice ili W A S D pomeraju pogled, Space završava potez, Enter otvara grad, Esc meni; nijedan taster na Z ili Y |
| Lako na vrhu, moć ispod | *Brza partija* u tri klika; napredne opcije (veličina mape, jačina vremena, period Sabora, pravila uključi i isključi) jedan klik dalje |

## 6. Dečji profil i pristupačnost

- **Blagi način, jedini način u dečjem profilu** (vlasnik, 24. decembar 2026): bez krvi; pobeđena jedinica „beži kući”; Ala je veliki namrgođeni oblak; protivnici su prijateljski i spori; Dijana jednom objasni svaku novu stvar. Roditelj ne može da prebaci dečji profil u normalni način; starije dete prelazi u normalan profil.
- **Učenje:** kratak tutorijal u prvom scenariju; strana svakog bića priča pravu narodnu priču; može u Neo školi kao čas o folkloru.
- **Kontrole za svakoga** (933): svaki taster može da se premesti, palete za daltoniste, veća slova, način bez trepćućeg svetla, sporije animacije.

## 7. Faze i koraci

| Faza | Korak | Šta | DOS / GUI / BASIC | Inspirisano (izvor, platforma, godina) | Oko |
| --- | --- | --- | --- | --- | --- |
| 1 Temelj | 1359 | **Knjiga pravila i podaci**: naša knjiga pravila SR i EN, naš format tabela (`.neotbl`) za jedinice, basme, zgrade, narode i bića, pravilo čiste sobe upisano u CONTRIBUTING za igru, strane *Inspirisano* i zasluge | Pomoć › Epski junaci › Pravila; `IGRA PRAVILA epskijunaci` | Master of Magic (SimTex i MicroProse, DOS, 1994); Civilization (MicroProse, DOS, 1991) | 1 č-m |
| 2 Mapa sveta | 1360 | **Mapa sveta**: mapa Jave i Nava od šestouglova, generator sa semenom, reke, propasti, kladenci, magla, izometrijski prikaz na `neo-25dgui.library`, pomeranje i zum, mala mapa | Arkada › Neo igre › *Epski junaci*; `IGRA NOVA epskijunaci SEME n` | Civilization (1991); Heroes of Might and Magic (New World Computing, DOS, 1995); Wesnoth (slobodna, 2005) | 3 č-m |
| 2 Mapa sveta | 1361 | **Gradovi i privreda**: četiri veličine, četiri resursa, zgrade, pet naroda, nemir i zavetine, prozor grada u Neo Kit-u | prozor grada; `TOWN` u skriptama scenarija | Master of Orion (SimTex, DOS, 1993); Settlers (Blue Byte, Amiga, 1993) | 2,5 č-m |
| 2 Mapa sveta | 1362 | **Vremenski frontovi i borba u oblacima**: frontovi koji idu, skretanje, grad na poljima, kratak dvoboj snage | Mapa › Vreme; `WEATHER` u BASIC-u | srpsko narodno verovanje o zduhaču (folklor); Populous (Bullfrog, Amiga, 1989) | 1,5 č-m |
| 3 Zduhač i junaci | 1363 | **Tvoj zduhač**: lik, rod, jedanaest poena na pet škola, osobine, istraživanje basmi, bacanje na mapi, basme koje traju više poteza | Nova partija › *Tvoj zduhač*; `IGRA NOVA ... ZDUHAC fajl` | Master of Magic (1994); Populous II (Bullfrog, Amiga, 1991) | 3 č-m |
| 3 Zduhač i junaci | 1364 | **Junaci, jedinice, bića i predmeti**: folklorni bestijarij sa našim pravilima i tekstovima, junaci po ugledu, iskustvo, kovačnica za predmete, Dijana izvidnica | prozori jedinice i junaka; `UNIT`, `HERO` | Heroes of Might and Magic (1995); Age of Wonders (Triumph Studios, Windows, 1999) | 2 č-m |
| 4 Bitke | 1365 | **Taktičke bitke**: polje od šestouglova prema polju mape, redosled po brzini, gađanje, basme, bedemi, vreme u bici, sama bitka i povlačenje | ekran bitke; `ON BATTLE` | Master of Magic (1994); Battle Isle (Blue Byte, Amiga, 1991); Wesnoth (2005) | 3,5 č-m |
| 5 Protivnici | 1366 | **Računarski protivnici i Sabor**: karakteri protivnika, diplomatija, pamćenje pogažene reči, Sabor i glasovi, Velika oluja i tri načina pobede; sve na lokalnom računaru, bez mreže i bez AI iz oblaka | prozor Diplomatija; ekran Sabora | Master of Orion (1993); diplomatija u Civilization-u (1991); Freeciv AI (slobodan, 1996) | 3 č-m |
| 6 Izgled i zvuk | 1367 | **Izgled i zvuk u Neo stilu**: polja mape i jedinice koje crtamo mi i CC0 prerađeni kroz 926, slike događaja u stilu naivne umetnosti, muzika i efekti iz Gramofona, oluja u prostornom zvuku (797), paleta svake Neo teme kao opcija | Podešavanja › Izgled; `ASSETS CHECK epskijunaci` | srpska naivna umetnost (Kovačica, 1950-te); Protracker (Amiga, 1990) | 3 č-m |
| 7 Neo BASIC | 1368 | **Scenariji, događaji i modovi u Neo BASIC-u**: `ON TURN`, `EVENT`, `WEATHER`, `UNIT`, nove tabele; uređivač mapa i scenarija u Neo BASIC IDE-u (koristi 928); čarobnjak *Napravi svoj scenario* (852); `.neogame` paket za Riznicu (936) | Neo BASIC IDE › *Scenario za Epske junake*; `IGRA UREDI epskijunaci` | AMOS (Europress, Amiga, 1990); Warcraft III World Editor (Blizzard, 2002); Wesnoth WML (2005) | 2 č-m |
| 8 Završnica | 1369 | **Završnica**: meniji i ikone, Pomoć SR i EN, tutorijal sa Dijanom, dečji blagi način, kontrole za svakoga, hot seat, testovi igre sa snimljenim potezima (937), prvo x86_64 (ARM se gradi, netestirano), scenario *Deset oluja nad Rtnjem* | Pomoć › Epski junaci; `IGRA TEST epskijunaci` | hot seat u Heroes of Might and Magic (1995); Doom demo snimci (id Software, 1993) | 2 č-m |
| 9 Igra u mreži | 1370 | **`neo-netgame.library` na LAN-u, za svaku Neo igru**: sama nalazi igre u lokalnoj mreži (mDNS), predvorje sa imenima i avatarima u Dijaninom stilu, čet, usklađivanje poteza i stanja (lockstep za igre na poteze i determinističke akcione igre, na snimcima iz 937), povratak posle pada veze, posmatrači; u `LIBS:` kao svaki deljeni deo; kroz Beehive i `TCP:` | Arkada › *Igrajmo zajedno* › *Na LAN-u*; `IGRA DOMACIN ime`, `IGRA PRIDRUZI`; `NETGAME HOST`, `NETGAME JOIN` u Neo BASIC-u | IPX LAN igre na DOS-u (Doom, id Software, 1993); Warcraft II LAN (Blizzard, 1995); Amiga null-modem igre (Lotus 2, Gremlin, 1991) | 2,5 č-m |
| 9 Igra u mreži | 1371 | **Igra preko interneta, bez servera kompanije**: ti si domaćin, ili pokreneš mali **Neo server za igre** iz Riznice na bilo kom PC-ju (`IGRA SERVER`); poziv kratkim kodom ili linkom, UPnP i probijanje NAT-a, relej koji sam pokrećeš kad to ne uspe; svaka veza šifrovana (WireGuard 706 ili Noise); bez Neo naloga, bez oblaka, bez reklama; lista *Igraj samo sa prijateljima*; dečji profil igra preko interneta samo uz „da” roditelja i samo sa listom prijatelja | Arkada › *Igrajmo zajedno* › *Preko interneta*; `IGRA POZOVI`, `IGRA SERVER`; `NETGAME INVITE` | Kali (DOS, 1995); OpenTTD igra u mreži (slobodna, 2005); Wesnoth server (slobodna, 2005); Syncthing uparivanje po ID-u uređaja (2013) | 3 č-m |
| 9 Igra u mreži | 1372 | **Igra u mreži u Epskim junacima**: 2 do 6 ljudi, računarski protivnici popunjavaju slobodna mesta, potezi jedan za drugim ili **istovremeno** uz sat poteza, diplomatija i Sabor među ljudima, bitke koje gledaju obe strane, duga partija snimljena i nastavljena drugo veče, potezi poslati kroz BBBS ili poštu kao fajlovi (*play by mail*) | Nova partija › *Sa ljudima*; `IGRA DOMACIN epskijunaci` | Play-by-mail u Civilization II (MicroProse, 1996); istovremeni potezi u Master of Orion II (MicroProse, 1996) | 1,5 č-m |
| 9 Igra u mreži | 1373 | **Igra u mreži za sve naše igre** (pravilo vlasnika, 24. decembar 2026): svaka igra iz koraka 924 do 971 dobija način koji joj odgovara, na primer dva igrača u Sputniku 89 i Šumskom Banetu, dvoboji u Areni 22 i Bloku 70, Velemajstor, Preferans i Remi za jednim stolom, nadigravanje u Kolu, Potjera kao kviz veče, trgovina u Orbiti, flote u Uskocima; Ponoćni poker samo između odraslih profila; dugme *Igrajmo zajedno* na polici Neo igara (932); svaka nova Neo igra od sada se planira sa svojim načinom igre u mreži | Arkada › *Igrajmo zajedno*; `IGRA SPISAK MREZA` | predvorje u stilu Battle.net-a, ali bez naloga (1996); Steam Remote Play Together (Valve, 2019) | 3,5 č-m |
| 10 Arkada | 1374 | **Donesi svoj original** („da” vlasnika, 24. decembar 2026): Arkada › *Donesi svoje fajlove igre* nalazi fajlove korisnikove kopije igre Master of Magic (GOG, Steam ili stare diskete), proverava ih samo po veličini i kontrolnom zbiru i pokreće u DOSBox-u u Neo okviru sa Neo tasterima, CRT izgled kao opcija, snimci u `DOCS:Games/`, strana pomoći na srpskom i engleskom; Neo ne isporučuje i ne preuzima ništa od igre, a dekompilacija se nikad ne koristi | Arkada › *Donesi svoje fajlove igre* › *Master of Magic*; `ARKADA DODAJ mom fascikla`; `ARCADE "mom", folder$` | uvoz podataka u OpenXcom (slobodan, 2010); GOG DOSBox paketi (2008); DOSBox (slobodan, 2002) | 0,5 č-m |
| 11 Omaži | 1465 | **Gosti iz Zaludije**: trgovac, kafedžija i glasnik, činovnik za smešan hod, tvrdoglavi vitez, Jova Glasina i Vo Belko kao slučajni događaji (vidi odeljak 4) | `EVENT` u Neo BASIC-u; prekidač *Šale* | Mućke (BBC, 1981); 'Alo 'Alo! (BBC, 1982); Monty Python's Flying Circus (BBC, 1969); Monty Python and the Holy Grail (1975) | 0,25 č-m |
| | | **Epski junaci ukupno** (1359 do 1369 i 1372) | | | **28 č-m** |
| | | **Igra u mreži za sve igre** (1370, 1371, 1373) | | | **9 č-m** |
| | | **Tvoj original u Arkadi** (1374) | | | **0,5 č-m** |
| | | **Gosti iz Zaludije** (1465) | | | **0,25 č-m** |
| | | **Tema 7 ukupno** | | | **37,75 č-m** |

Redosled rada: 1359, pa 1360 do 1362 (mapa za igranje sa gradovima i vremenom), 1363 i 1364, 1365 (prva cela partija protiv jednog protivnika), 1366, 1367, 1368, 1369. Faze 6 i 7 mogu da idu uporedo sa fazama 4 i 5. Igra u mreži: prvo 1370 i 1371, jer ih koriste sve igre, pa 1372 i 1373.

**Inspirisano** (izvor, platforma, godina): Master of Magic (SimTex, izdavač MicroProse, MS-DOS, 1994); Master of Orion (SimTex i MicroProse, MS-DOS, 1993); Civilization (MicroProse, MS-DOS i Amiga, 1991); Heroes of Might and Magic (New World Computing, MS-DOS, 1995); Age of Wonders (Triumph Studios, Windows, 1999); Battle Isle (Blue Byte, Amiga, 1991); Populous (Bullfrog, Amiga, 1989); The Battle for Wesnoth (slobodna, GPL, 2005); Kali (DOS, 1995); Freeciv (slobodan, GPL, 1996); srpsko narodno verovanje o zduhaču i bića srpskog folklora (folklor, javno dobro); srpske epske pesme (usmena tradicija, sakupio Vuk Karadžić, 1814 do 1862, javno dobro).

## 8. Pitanja za vlasnika (sva odgovorena 24. decembra 2026)

| # | Pitanje | Danas |
| --- | --- | --- |
| 1 | Licenca za `ankrh/mom-matching-decomp`: potpuno podalje ili provera kasnije? | **Odgovoreno** (vlasnik, 24. decembar 2026): **potpuno podalje**. Dekompilacija komercijalne igre obično nije slobodna, bez obzira na licencu koju repozitorijum pokazuje. Niko u projektu je ne čita, ne linkuje i ne koristi, ni za korak 1374 u Arkadi |
| 2 | Ime | **Odgovoreno** (vlasnik, 24. decembar 2026): **Epski junaci** (EN *Epic Heroes*) |
| 3 | Originalna igra za vlasnike u Arkadi kao poseban mali korak? | **Odgovoreno** (vlasnik, 24. decembar 2026): **da**, korak 1374. Žig *Master of Magic* danas ima drugog vlasnika (treba proveriti); prikazuje se samo kao ime korisnikove sopstvene igre |
| 4 | Igra preko LAN-a i interneta: u 1.3 ili kasnije? | **Odgovoreno** (vlasnik, 24. decembar 2026): **u 1.3**, i za **sve naše igre**: koraci 1370 do 1373 |
| 5 | Dečji blagi način jedini u dečjem profilu? | **Odgovoreno** (vlasnik, 24. decembar 2026): **da**, samo blagi (odeljak 6) |
| 6 | Prava epska imena ili izmišljena? | **Odgovoreno** (vlasnik, 24. decembar 2026): **prava imena** epskih junaka (odeljak 3.5) |

Vidi i: [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), [GAMES.sr.md](GAMES.sr.md), [GAMES-1.3-PROPOSAL.sr.md](GAMES-1.3-PROPOSAL.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md).
