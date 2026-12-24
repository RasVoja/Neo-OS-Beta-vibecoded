# Šta Neo uči od Symbian Belle, Palm OS-a, MeeGo Harmattana i Sailfish OS-a

English: [MOBILE-CLASSICS.md](MOBILE-CLASSICS.md)

Vlasnik je pitao (24. decembra 2026): *„Šta možemo da naučimo i iskoristimo iz poslednjeg Symbian OS Belle, PalmOS-a, Nokia hartman OS-a i SelfishOS-a?”* Ova strana odgovara na to pitanje. Ideje su upisane kao koraci **1301 do 1314** u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Strana pokriva i drugo pitanje iz iste poruke, punu podršku za italijanski na kraju 1.0 (koraci **1315 do 1320**). Samo dokumentacija, ništa nije kodirano.

## 1. Koji su to sistemi (imena proverena)

| Vlasnik je napisao | Pravo ime | Šta je to | Godine |
| --- | --- | --- | --- |
| Symbian OS Belle | **Nokia Belle** (linija Symbian^3, poslednja verzija **Belle Feature Pack 2**, na Nokiji 808 PureView) | Poslednje veliko izdanje Symbiana: panel koji se povlači nadole sa prekidačima i obaveštenjima, šest početnih ekrana sa živim vidžetima promenljive veličine, NFC, Glance ekran | Belle 2011 do 2012, FP2 2012 do 2013 |
| PalmOS | **Palm OS** (od Pilota 1996. do Garneta 5.4, 2004) | Sistem za ručne računare poznat po brzini: odmah upaljen, bez dugmeta Sačuvaj, HotSync, Graffiti, pretraga kroz sve programe, pravila dizajna *Zen of Palm* | 1996 do 2009 |
| Nokia hartman OS | **MeeGo 1.2 Harmattan**, na **Nokiji N9** (2011) i N950 | Telefonski sistem na Linuxu i Qt-u sa interfejsom *Swipe*: bez tastera za početak, prevlačenje od ivice, tri početna prikaza (Događaji, Programi, Otvoreni programi), Aegis zaštita | 2011 do 2012 |
| SelfishOS | **Sailfish OS** (Jolla, Finska) | Sistem pod imenom „SelfishOS” ne postoji (pretraga od 24. decembra 2026. našla je samo nepovezano hobi jezgro HugOS). Vlasnik skoro sigurno misli na Sailfish OS, naslednika Harmattana koji su napravili bivši ljudi iz Nokije. Verzija 5.0 izašla je 2025. sa novim Jolla telefonom koji ima fizički prekidač za privatnost | 2013 do danas |

## 2. Šta Neo od njih već ima

Pre dodavanja proverili smo main i otvorene pull requestove. Ove ideje su **već u planu** i ne dobijaju novi korak:

| Ideja | Odakle | Gde je već u Neu |
| --- | --- | --- |
| Panel nadole sa Wi-Fi-jem, Bluetooth-om, zvukom, Ne uznemiravaj | Belle | Brzi panel, korak 991 |
| Više početnih strana | Belle, N9 | Tri strane stola, korak 993 |
| Graffiti rukopis | Palm OS | Korak 692 (1.2) |
| Slanje na uređaj u blizini (Beam) | Palm OS | SmartDrop i veza sa telefonom |
| Dozvole programa, *daj samo ovo* | Symbian, Aegis | Koraci 359, 780, 1192, 1193 |
| Android programi | Sailfish | Android soba, korak 874 |
| Sailfish telefon kao modem | Sailfish | Korak 974 |
| WireGuard | Sailfish 5 | Korak 706 |
| Spisak „Šta se desilo” | N9 Događaji | Korak 1201 (otvoren PR #301) |
| Režimi Fokus | Nokia profili | Koraci 1185, 1186 (otvoren PR #298) |

## 3. Šta je novo: 14 koraka (1301 do 1314)

Svaki korak ulazi u program koji već postoji (bez nove aplikacije), ima stavku u Neo meniju i u pull-down meniju, daje grafički rezultat i dostupan je iz Neo DOS-a, grafičkog okruženja i Neo BASIC-a. Prvo x86_64, ARM kao stub.

| Korak | Šta | Odakle | Verzija | Oko |
| --- | --- | --- | --- | --- |
| 1301 | Zvučni profili sa vremenskim rokom (Opšti, Bez zvuka, Sastanak, Napolju, Van mreže) | Nokia profili, Belle | 1.0; **prvi deo kodiran** (runda 13, 24. decembar 2026: `ZVUKPROFIL`, REAL-PC-TEST 4ch) |
| 1302 | Čuvar memorije | Symbian OOM monitor | 1.0 | 1 č-m |
| 1303 | Svaki program čuva podatke u svojoj fioci | Symbian data caging, Aegis | 1.1 | 1,5 č-m |
| 1304 | Nastavi gde si stao, Sačuvaj nije potrebno | Palm OS | 1.0 | 1,5 č-m |
| 1305 | Programi odgovaraju na jednu pretragu | Palm OS Find | 1.1 | 1,5 č-m |
| 1306 | Jedno dugme Uskladi, sa provodnikom za svaki program | Palm HotSync | 1.1 | 2,5 č-m |
| 1307 | Broj klikova (pravilo i provera) | Zen of Palm | 1.0 | 0,5 č-m |
| 1308 | Prevlačenje od ivice na ekranu na dodir i tačpedu | N9 Swipe | 1.2 | 1,5 č-m |
| 1309 | Tri prikaza na jedan pokret: Desilo se, Programi, Otvoreno | N9 početni prikazi | 1.1 | 1,5 č-m |
| 1310 | Glance ekran (pogled na sat) | Nokia Glance (Belle, N9) | 1.1 | 0,75 č-m |
| 1311 | Izgled od tvoje fotografije | Sailfish Ambiences | 1.0 | 1 č-m |
| 1312 | Žive korice sa dva dugmeta | Sailfish active covers | 1.1 | 1,5 č-m |
| 1313 | Povuci nadole za meni u režimu dodira | Sailfish pulley meniji | 1.2 | 0,75 č-m |
| 1314 | Prekidač za privatnost: mikrofon, kamera, lokacija, ekran | Jolla telefon (2025), Librem 5 | 1.0 | 1 č-m |
| | **Ukupno** | | 1.0 = 5,75; 1.1 = 9,25; 1.2 = 2,25 | **17,25 č-m** |

Pun tekst svakog koraka, sa *Inspirisano*, je u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), odeljak *Verzije 1.0, 1.1 i 1.2: pouke iz Symbian Belle, Palm OS-a, MeeGo Harmattana i Sailfish OS-a*.

## 4. Za krajnjeg korisnika i za naprednog korisnika

| Korak | Krajnji korisnik (na vrhu) | Napredni korisnik (ispod) |
| --- | --- | --- |
| 1301 | Jedan klik: *Bez zvuka do 14:00* | Svaki profil je fajl u `ENVARC:profiles/`: zvuci, obaveštenja, mreža, efekti; pokretanje po vremenu, Wi-Fi-ju ili kalendaru |
| 1302 | Mirna kartica: *Memorije je malo, zatvoriti Album? Rad je sačuvan* | Nivoi `MEMGUARD`, prioritet po programu, signal kojim programi oslobađaju keš |
| 1303 | *Ukloni program* uklanja sve što je ostavio | Fioke `PROGDATA:`, veličina po programu, izvoz podataka programa |
| 1304 | Zatvori i otvori ponovo, sve je gde je bilo | Razmak automatskog snimanja, verzije u Vremeplovu, isključenje po programu |
| 1305 | Win+Space nalazi belešku, kontakt, mejl | Pružaoci pretrage u `neo-find.library`, pružaoci u Neo BASIC-u, dnevnik pretrage |
| 1306 | Jedno dugme *Uskladi* | Provodnici po programu, pravila za sukobe, Syncthing, CalDAV, CardDAV |
| 1307 | Česti poslovi traju tri klika ili manje | Broj klikova u Testerskom stolu i tabela u CI-ju |
| 1308 | Prevuci od ivice i na stolu si | Svaka ivica se podešava ili isključuje |
| 1309 | Jedan pokret pokazuje šta se desilo, programe i šta je otvoreno | Izbor prikaza i njihov redosled |
| 1310 | Sat i ikone nepročitanog na tamnom ekranu | Šta se prikazuje, osvetljenje, sati kada je isključeno |
| 1311 | Izaberi fotografiju, Neo od nje napravi izgled | Uredi boje, sačuvaj kao fajl izgleda, podeli |
| 1312 | Pusti ili pauziraj muziku iz prikaza otvorenih programa | Korice iz Neo BASIC-a i `neo-ui.library` za sopstvene programe |
| 1313 | Povuci spisak nadole i pojavi se njegov meni | Isključeno za korisnike miša, osetljivost |
| 1314 | Jedan prekidač: bez mikrofona, bez kamere, bez lokacije | Pravila po uređaju, dnevnik ko je tražio, hardverski prekidači |

## 5. Srpski ugao

- Nokia je bila telefon Srbije 2000-ih (3310, 6300, N serija, pa Symbian telefoni kao E71 i N8). Zvučni profili u stilu Belle koriste imena koja su srpski korisnici znali: *Opšti*, *Bez zvuka*, *Sastanak*, *Napolju*, *Van mreže*.
- Graffiti i Palm su u Srbiji bili retki; pouke iz Palma su o brzini i navici *bez dugmeta Sačuvaj*, što pomaže početnicima i deci.
- Sailfish je evropski telefonski sistem na Linuxu, blizak ideji Nea; Jolla je u Finskoj, a Neo strane pomoći za Sailfish idu na srpskoj latinici i ćirilici.
- Izgled od tvoje fotografije: Kalemegdan u zalazak, Đerdap, livada na Zlatiboru, novosadski kej na Dunavu.

## 6. Puna podrška za italijanski na kraju 1.0 (koraci 1315 do 1320)

Vlasnik je tražio (24. decembra 2026): *„Na kraju 1.0 dodaj punu podršku za italijanski, uključujući pomoć, dokumentaciju, uputstva i ostalo.”* Italijanski je **treći jezik** Nea, posle srpskog i engleskog. Radi se **na kraju 1.0**, zajedno sa završnom rundom pomoći po pravilu od 23. decembra 2026, pa se gotovi tekstovi prevode jednom umesto da se juri svaka izmena.

| Korak | Šta | Oko |
| --- | --- | --- |
| 1315 | Italijanski interfejs: radni sto, poruke Neo DOS-a, svi programi 1.0, italijanska tastatura, datumi i brojevi | 2 č-m |
| 1316 | Italijanski u programima Linux kutije, pravopis, rastavljanje reči, prevod i govor bez interneta | 0,5 č-m |
| 1317 | Italijanska pomoć: F1 pomoć, strane Pomoći, čarobnjaci Neo Vodiča, obilazak, tekstovi grešaka | 1,5 č-m |
| 1318 | Italijanska dokumentacija i uputstva: pisano uputstvo, puno uputstvo za 1.0, tutorijali, strana Učenje, README | 2,5 č-m |
| 1319 | Kvalitet italijanskog: rečnik pojmova, izvorni govornik za proveru, CI provera za prevode koji fale | 1 č-m |
| 1320 | Italijanska beleška o izdanju i promocija (tek posle vlasnikovog odobrenja) | 0,25 č-m |
| | **Ukupno, sve u 1.0** | **7,75 č-m** |

Zašto italijanski: Italija ima jednu od najjačih Amiga i retro scena u Evropi, a i sam AmigaOS je imao italijanski katalog (*Cassetto* za fioku, *Cestino* za kantu), pa Neo zadržava te reči. Srpski ugao: jugoslovenski *šoping u Trstu* 1970-ih i 1980-ih, kad su farmerke, kafa i kućni računari dolazili preko italijanske granice; italijanska televizija (RAI) koja se gledala duž jadranske obale.

Pitanja, vlasnik odgovorio 24. decembra 2026 (*„Da, sve”*): usvojena sva tri predloga; P2 je postalo koraci 1321 do 1323.

| # | Pitanje | Predlog |
| --- | --- | --- |
| P1 | Ključne reči Neo DOS-a i Neo BASIC-a i na italijanskom, ili samo poruke? | U 1.0 samo poruke i pomoć; ključne reči ostaju engleske sa srpskim aliasima (815) |
| P2 | Da li i 1.1, 1.2 i 1.3 dobijaju italijanski u završnoj rundi pomoći? | Da, oko 1 do 2 č-m po verziji |
| P3 | Da li test liste (REAL-PC-TEST) dobijaju italijanski? | Ne, ostaju na srpskom i engleskom |

## Izvori

- Nokia Belle Feature Pack 2: [All About Symbian, recenzija](https://allaboutsymbian.com/reviews/item/15957_Belle_Feature_Pack_2.php), [GSMArena, 808 PureView dobija FP2](https://www.gsmarena.com/nokia_808_pureview_gets_belle_fp2_plus_imaging_updates-news-4887.php)
- Palm OS: [Zen of Palm (PalmSource, 2003), archive.org](https://ia804601.us.archive.org/33/items/zen-of-palm/zenofpalm.pdf), [O'Reilly, Designing Applications for Palm Devices](https://oreilly.com/library/view/palm-programming-the/1565925254/ch01s02.html)
- MeeGo Harmattan: [Nokia N9 (Wikipedia)](https://en.wikipedia.org/wiki/Nokia_N9), [GSMArena, recenzija N9](https://m.gsmarena.com/nokia_n9-review-610p3.php), [Aegis beleške, maemo.org](https://wiki.maemo.org/N950/Aegis-notes)
- Sailfish OS: [Phoronix, Sailfish OS 5.0](https://phoronix.com/news/Jolla-Sailfish-OS-5.0), [The Register, Jolla telefon i Sailfish 5](https://www.theregister.com/2025/12/15/jolla_sailfish_5_hands_on/), [GSMArena, Jolla telefon sa prekidačem za privatnost](https://www.gsmarena.com/new_jolla_phone_features_price_sale_date-news-70598.php)
