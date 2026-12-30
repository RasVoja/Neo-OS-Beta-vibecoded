# Šta Neo može da nauči od GEOS-a: predlog

[English](GEOS-PROPOSAL.md) · **Srpski** · Predlog, 23. decembar 2026 · **Usvojeno istog dana**

Vlasnik je pitao (23. decembar 2026): *„Šta možemo da naučimo od GEOS-a i GEOS Office-a za C64 i 16/32-bitne računare? I dodamo u Inspired by za Commodore vlasnike? Istraži i apdejtovani GEOS za savremene C64 Ultimate, MEGA65 i slične računare.”*

> **Usvojeno** (vlasnik, 23. decembar 2026: *„Prihvatamo sve, i upisati inspired by commodore features i plan za promo kod njih”*): svih dvanaest ideja, sa koracima **1066 do 1077** (odeljak 5), spisak *Inspired by* za vlasnike Commodore-a (odeljak 4, i u [COMING-FROM.sr.md](COMING-FROM.sr.md)) i plan promocije (odeljak 7, koraci 1078 i 1079). Koraci 1066 do 1073, 1078, 1079 su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), 1074 do 1077 u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md). Brojeve 1001 do 1012 koje je ova strana prvo predložila istog dana je zauzeo drugi predlog, pa GEOS koraci počinju od 1066. Brojevi od 1080 naviše otišli su drugim stranama istog dana.

Tekst ispod je predlog, sa konačnim brojevima koraka. Svaki obim posla je **procena** (1 č-m = 160 sati). „GEOS Office” nije ime jednog proizvoda: ovde znači GEOS kancelarijske programe na C64 i C128 (geoWrite, geoPaint, geoCalc, geoFile, geoPublish i ostali) i PC kancelarijski paket koji je izrastao iz GEOS-a (GeoWorks Ensemble, NewDeal Office, Breadbox Ensemble).

Ista pravila kao za svaki predlog: nove funkcije idu u programe koji već postoje, ne u nove programe; svaka dobija ikonu ili mesto u Neo meniju i stavku u padajućem meniju; sve je dostupno iz GUI-ja, Neo DOS-a i Neo BASIC-a; SR i EN zajedno; *Win* u tekstu; nijedna prečica na Z ili Y.

## 1. Šta je GEOS bio, i šta je danas

| Linija | Ko, kada | Šta je važno za Neo |
| --- | --- | --- |
| **GEOS 64** 1.0 do 2.0 | Berkeley Softworks, Commodore 64, 1986 (2.0 1988) | Ceo radni sto sa prozorima, menijima, ikonama i proporcionalnim fontovima u 64 KB; geoWrite i geoPaint u kutiji; Photo Scrap i Text Scrap nose slike i tekst između programa; dodaci stola (desk accessories) otvaraju se preko bilo kog programa; drajveri za miš 1351, džojstik, svetlosnu olovku i KoalaPad; REU memorija kao brz RAM disk. Commodore ga je godinama isporučivao uz C64C |
| **GEOS 128, Apple II, Plus/4** | Berkeley Softworks, 1987. i 1988. | Isti sto u 80 kolona (640 x 200 na C128) i na drugim 8-bitnim mašinama |
| **Dodatni programi** | Berkeley Softworks, 1986. do 1988. | geoCalc (tabele), geoFile (baza sa nacrtanom formom), geoPublish (prelom strane), geoMerge (spajanje pošte), geoSpell, geoDex (adrese), geoLabel, geoFont (editor bitmap fontova), geoChart, geoProgrammer, geoBASIC |
| **PC/GEOS: GeoWorks Ensemble** | GeoWorks, PC, novembar 1990. | Objektno orijentisan sistem u C-u sa objektima (GOC), skalabilni fontovi i cela kancelarija (GeoWrite, GeoDraw, GeoManager, GeoPlanner, GeoDex, GeoComm) na 8088 sa 640 KB |
| **PEN/GEOS na ručnim uređajima** | Tandy Zoomer (1993), HP OmniGo 100 (1995), Nokia 9000 Communicator (1996), Brother GeoBook (1997) | Jedan sistem od stola do džepa |
| **NewDeal Office, Breadbox Ensemble** | NewDeal (kasne 1990-e), Breadbox 4.0 (2001) do 4.1.3 (2009) | PC linija je nastavila za škole i stare PC-jeve |
| **FreeGEOS** | bluewaysw/pcgeos, Apache-2.0, otvoren od 2016, i dalje aktivan 2026. | Izvorni kod Breadbox Ensemble 4.13 (neki moduli izvađeni zbog licenci), gradi se SDK-om na Windows-u i Linux-u, radi u DOSBox-u ili forku pcgeos-basebox |
| **Rekonstruisan izvorni kod GEOS 2.0** | Maciej Witkowiak, pa Michael Steil za cc65 (2015. i 2016), mist64/geos | Čitljiv izvorni kod C64 i C128 KERNAL-a i drajvera; gradi i varijante gateWay 2.51 i Wheels. Rekonstrukcija je javno dobro, originalni GEOS zadržava svoju licencu |
| **MegaPatch 3 i GDOS64** | Markus Kanet: MegaPatch 3.3 (2018, sada kraj podrške), **GDOS64** 0.99 do 1.03 (februar do maj 2026) | GEOS 64 za brz hardver: RAM diskovi do 16 MB, CMD i SD2IEC drajvovi, Ultimate disk slike, menadžer zadataka do 8 zadataka, točkić miša, glatko povlačenje prozora, mreža na GeoDesk stolu |
| **GEOS na MEGA65** | MEGA65 C64 jezgro sa REU od 512 KB (uputstvo osveženo 23. novembra 2026); **geos65**, nativni MEGA65 GEOS „6.0” u ranoj beti (Falk Rehwagen, na rekonstruisanom kodu) | Cilj: GEOS u visokim rezolucijama i na svakom MEGA65 drajvu (SD, disketa, serijski); puna boja je dodatni cilj |
| **C64 Ultimate** | Commodore (nova firma), 2025, FPGA na osnovu Ultimate 64 (Gideon Zweijtzer) | 16 MB RAM-a koji može da radi kao REU, HDMI, Wi-Fi, Ethernet, USB; GEOS u paketu kroz **planirano** ažuriranje firmvera (proveriti kad izađe) |
| **GeoUltra** 0.1 pregled | Xander Mol, Ultimate 64, planiran GPLv3, 2026. | Sistem kompatibilan sa GEOS-om napisan od nule: pali se sa kertridža u REU, menadžer fajlova u dva panela za USB i SD, pretvara GEOS fajlove u `.cvt` pri kopiranju napolje i nazad pri kopiranju unutra, ljuska sa cevima. Još se ne može preuzeti |
| **TeensyROM 0.9.1** | 10. decembar 2026. | GEOS 64 i GEOS 128 sa D81 slike bez disk jedinice, USB miš i emulacija GeoRAM-a |

Rečima: GEOS je ponovo živ jer novi Commodore hardver (C64 Ultimate, Ultimate 64, MEGA65, TeensyROM) daje ono što mu je uvek falilo: puno RAM-a, brzo skladište i pravi miš. PC linija živi kao FreeGEOS pod Apache-2.0, koji Neo sme da isporuči.

## 2. Šta Neo već ima od GEOS-a (ne računa se ponovo)

| Iz GEOS-a | U Neu | Korak |
| --- | --- | --- |
| GEOS izgled (1 bit ili 4 boje, šare, strane fajlova, mali font) | GEOS izgled u fajlu teme ([THEMES.sr.md](THEMES.sr.md), O1 do O6) | 307 |
| Ceo sto na vrlo malo memorije | GEOS izgled „namerno lagan” (O5) i budžet memorije stola | 307 |
| geoSpell | Pravopis u svakom polju za tekst, srpski u oba pisma | 759 |
| RAM disk u REU | `RAD:` i `TEMP:` | urađeno |
| Više zadataka (MegaPatch menadžer zadataka) | Neo je višezadaćni od početka; Domar | urađeno |
| Klipbord | Isečci (istorija klipborda) | 218 |
| Jedna kancelarija: pisanje, tabele, crtanje | Pero, Abakus, Platno | plan |
| GEOS na telefonu (Nokia 9000) | NBPOS na telefonima | 1.2 |

## 3. Predlog: dvanaest ideja

| # | Ideja | Izvor | Šta radi u Neu | Platforma | Neo verzija |
| --- | --- | --- | --- | --- | --- |
| G1 | **Albumi isečaka** u Isečcima | Dodaci stola Photo Manager i Text Manager | Imenovani albumi slika i teksta koji preživljavaju restart; listaš ih stranu po stranu i ubaciš bilo koju stranu u bilo koji program | C64, 1986. | 1.1 |
| G2 | **Dodaci stola u svakom programu** | GEOS dodaci stola (Calculator, Note Pad, Alarm Clock, Preference Manager) | Krajnji levi meni svakog programa (GEOS meni) otvara Kalkulator, Beleške, Sat i alarm, Isečke i Prefs kao male prozore preko programa, bez izlaska iz njega | C64, 1986; Macintosh, 1984. | 1.1 |
| G3 | **Spajanje pošte** u Peru i Pismu | geoMerge, geoLabel, geoDex | Pismo, nalepnice ili koverte popunjeni iz Abakus tabele, Kolekcije ili adresara; štampaj ili pošalji svako kao mejl | C64, 1987. do 1988. (za proveru) | 1.1 |
| G4 | **Editor bitmap fontova** u Theme SDK-u | geoFont | Crtanje piksel fontova za teme (GEOS, ICE, Spectrum izgled), proba na uzorku teksta, snimanje u `FONTS:` | C64, 1987. (za proveru) | 1.1 |
| G5 | **Nivoi korisnika** u svakom programu | Nivoi korisnika u GeoWorks Ensemble 2.0 | Opcije › Nivo: Početni, Srednji, Napredni; meniji pokazuju manje ili više stavki; vezano za profile dete, obično i pro | PC, 1993. (za proveru) | 1.1 |
| G6 | **Commodore 64 kutija** u Arkadi, sa GEOS čarobnjakom | GEOS na C64 i C64 Ultimate | VICE u Arkadi kao Spectrum kutija; čarobnjak stavlja miš 1351 na pravi miš, REU od 16 MB i tvoje sopstvene GEOS disk slike | C64, 1986; C64 Ultimate, 2025. | 1.2 |
| G7 | **Most do pravog Commodore-a** u Ormaru | GeoUltra, GDOS64, mrežni alati Ultimate-a i MEGA65 | D64, D71 i D81 slike otvaraju se kao fascikle; GEOS fajlovi čuvaju svoje podatke kroz `.cvt` pretvaranje; slanje fajlova na C64 Ultimate, Ultimate 64 ili MEGA65 u lokalnoj mreži | C64 Ultimate, Ultimate 64, MEGA65, 2025. i 2026. | 1.2 |
| G8 | **Otvaranje GEOS dokumenata** | Formati geoWrite, geoPaint, Photo Scrap (iz rekonstruisanog koda i njegove dokumentacije) | Pero otvara geoWrite tekst, Album i NeoPhoto otvaraju geoPaint slike i isečke; *Pretvori u…* ODT, Markdown, PNG | C64 i C128, 1986. do 1988. | 1.2 |
| G9 | **Režim Strana** u Peru | geoPublish; GeoWrite u Ensemble-u | Glavne strane, okviri teksta povezani kroz kolone i strane, tekst teče oko slika; šabloni za školske novine, letak i bilten kluba | C64, 1987; PC, 1990. | 1.3 |
| G10 | **Nacrtaj svoju formu** u Kolekciji | geoFile | Nacrtaš karticu (polja, natpisi, okviri), pa popunjavaš zapise; tražiš tako što popuniš istu karticu | C64, 1987. (za proveru) | 1.3 |
| G11 | **Bilo koji uređaj kao pokazivač** u Prefs | GEOS ulazni drajveri (miš 1351, džojstik, svetlosna olovka, KoalaPad) | Prefs › Pokazivač: miš, gejmped ili džojstik, grafička tabla, dodir; menja se bez restarta, jedan drajver po uređaju u `DEVS:` | C64, 1986. | 1.3 |
| G12 | **FreeGEOS u Arkadi** | FreeGEOS (izvorni kod Breadbox Ensemble 4.13), Apache-2.0 | Opcioni paket: PC GEOS kancelarija u DOSBox-u, spremna za pokretanje iz Arkade, sa Neo srpskim prevodom poslatim upstream | PC, 1990. do 2026. | 1.3 |

### Inspired by i srpski ugao, ideju po ideju

| # | Neo program, meni, Neo DOS | Inspired by (izvor, platforma, godina) | Srpski ugao | Oko |
| --- | --- | --- | --- | --- |
| G1 | Isečci › Albumi; `CLIPS ALBUM` | Photo Manager, Text Manager (Berkeley Softworks, Commodore 64, 1986) | Album „Moji isečci” spreman sa ćiriličnim i latiničnim uzorkom teksta, da korisnik vidi da se oba pisma kopiraju čisto | 0,5 č-m |
| G2 | Krajnji levi meni svakog programa › Dodaci stola; `ACCESSORY <ime>` | GEOS dodaci stola (Berkeley Softworks, Commodore 64, 1986); Macintosh desk accessories (Apple, 1984) | Kalkulator sa srpskim formatom brojeva (decimalni zarez, 1.234,56), Sat sa srpskim praznicima u oba kalendara (gregorijanski i julijanski datumi pravoslavnih praznika) | 1 č-m |
| G3 | Pero › Alati › Spajanje pošte, Pismo › Novo › Serija; `MERGE` | geoMerge i geoLabel (Berkeley Softworks, Commodore 64, 1987. do 1988, za proveru); geoDex (1987) | Srpski redosled adrese i poštanski brojevi Pošte Srbije, koverte C5 i DL, vokativ u pozdravu (*Poštovani Marko*, *Poštovana Jelena*) | 1,5 č-m |
| G4 | Theme SDK › Fontovi › Bitmap editor; `FONTEDIT` | geoFont (Berkeley Softworks, Commodore 64, 1987, za proveru) | Crtanje srpskih kurzivnih oblika б, г, д, п, т (razlikuju se od ruskog kurziva); Neo bitmap font je danas samo uspravan (korak 374) | 1 č-m |
| G5 | Opcije › Nivo u svakom programu, Prefs › Profili; `LEVEL` | Nivoi korisnika u GeoWorks Ensemble 2.0 (GeoWorks, PC, 1993, proveriti u priručniku) | Početni nivo za školarce podrazumevano na srpskoj ćirilici, kao prvom pismu koje se uči u srpskim školama | 1,5 č-m |
| G6 | Arkada › Commodore 64 kutija, čarobnjak GEOS; `C64BOX` | GEOS 64 (Berkeley Softworks, Commodore 64, 1986); C64 Ultimate (Commodore, 2025); VICE (VICE tim, GPL-2.0, od 1993) | C64 je bio jedan od najraširenijih kućnih računara u Jugoslaviji 1980-ih; kutija i čarobnjak govore srpski, a napomena „Galaksija u susedstvu” vodi do Galaksija kutije ako je Arkada dobije | 1,5 č-m |
| G7 | Ormar › Disk slike, Ormar › Pošalji na › Commodore; `SEND C64:` | GeoUltra (Xander Mol, Ultimate 64, 2026); GDOS64 (Markus Kanet, Commodore 64, 2026); mrežni alati MEGA65 (MEGA65 tim, 2020-e, za proveru) | Strane Pomoći na srpskom za lokalne Commodore klubove i vlasnike; imena fajlova sa č, ć, š, ž, đ pretvaraju se u imena bezbedna za PETSCII po jednom jasnom pravilu (č → c i tako dalje), prikazanom pre slanja | 2 č-m |
| G8 | Pero i Album › Otvori, *Pretvori u…*; `CONVERT <fajl> TO odt` | geoWrite i geoPaint (Berkeley Softworks, Commodore 64, 1986); mist64/geos (Michael Steil, 2016) | Stara klupska pisma, školski radovi i crteži iz doba časopisa jugoslovenskih C64 vlasnika vraćaju se kao ODT i PNG; tekst pisan lokalnim YU skupovima znakova mapira se u Unicode gde je skup poznat (za proveru po skupu) | 1,5 č-m |
| G9 | Pero › Prikaz › Strana; `QUILL PAGE` | geoPublish (Berkeley Softworks, Commodore 64, 1987); GeoWrite (GeoWorks Ensemble, PC, 1990) | Šablon školskih novina na ćirilici i latinici, u duhu zidnih i razrednih novina srpskih škola; bilten kluba u duhu strana *Sveta kompjutera* (od 1984), naš crtež, bez kopirane grafike | 3 č-m |
| G10 | Kolekcija › Novo › Sopstvena forma; `FORM` | geoFile (Berkeley Softworks, Commodore 64, 1987, za proveru) | Gotove forme: kartica školske biblioteke, spisak zimnice, spisak članova kluba; imena polja na srpskom, ređanje po srpskoj azbuci (а б в г д ђ…) i abecedi (dž, lj, nj kao slova) | 1,5 č-m |
| G11 | Prefs › Pokazivač; `POINTER <uređaj>` | GEOS ulazni drajveri (Berkeley Softworks, Commodore 64, 1986) | Učionice sa jeftinim gejmpedima umesto miševa; tekstovi Prefs-a u oba pisma | 1 č-m |
| G12 | Arkada › Klasici kancelarije › FreeGEOS; `ARCADE FREEGEOS` | FreeGEOS (bluewaysw, Apache-2.0, od 2016); Breadbox Ensemble (Breadbox, PC, 2001. do 2009); GeoWorks Ensemble (GeoWorks, PC, 1990) | Neo srpski prevod FreeGEOS-a ide upstream po pravilu o upstream-u (korak 787) | 1 č-m |

Ukupno oko **17 č-m**: 1.1 = 5,5 č-m (G1 do G5), 1.2 = 5 č-m (G6 do G8), 1.3 = 6,5 č-m (G9 do G12). 1.2 je skoro puna (oko 250 č-m), pa tamo idu samo tri ideje za vlasnike Commodore-a; režim Strana, sopstvene forme, uređaji za pokazivač i FreeGEOS idu u 1.3. Ništa ne ide u 1.0: GEOS izgled (307) i pravopis (759) su već tamo.

## 4. Inspired by: za vlasnike Commodore-a

Spisak koji se dodaje na *Inspired by* strane i u Commodore deo [COMING-FROM.sr.md](COMING-FROM.sr.md) kad vlasnik izabere ideje.

- **GEOS 64**: Berkeley Softworks, Commodore 64, 1986. (2.0 1988). Ideje G1, G2, G6, G11 i GEOS izgled (307).
- **GEOS 128**: Berkeley Softworks, Commodore 128, 1987. Sto u 80 kolona.
- **geoWrite i geoPaint**: Berkeley Softworks, Commodore 64, 1986. Ideja G8.
- **geoPublish**: Berkeley Softworks, Commodore 64, 1987. Ideja G9.
- **geoFile**: Berkeley Softworks, Commodore 64, 1987. (za proveru). Ideja G10.
- **geoMerge, geoLabel, geoDex**: Berkeley Softworks, Commodore 64, 1987. do 1988. (za proveru). Ideja G3.
- **geoFont**: Berkeley Softworks, Commodore 64, 1987. (za proveru). Ideja G4.
- **geoSpell**: Berkeley Softworks, Commodore 64. Već u Neu kao korak 759.
- **GeoWorks Ensemble**: GeoWorks, PC, 1990; nivoi korisnika u 2.0, 1993. (za proveru). Ideje G5, G9, G12.
- **FreeGEOS**: bluewaysw, Apache-2.0, od 2016. Ideja G12.
- **Rekonstruisan kod GEOS 2.0**: Maciej Witkowiak i Michael Steil, Commodore 64 i 128, 2015. i 2016. Ideja G8.
- **MegaPatch 3 i GDOS64**: Markus Kanet, Commodore 64, 2018. i 2026. Ideja G7.
- **geos65**: Falk Rehwagen, MEGA65, beta. Ideja G7.
- **GeoUltra**: Xander Mol, Ultimate 64, 2026. (pregled). Ideja G7.
- **C64 Ultimate**: Commodore, 2025. Ideje G6 i G7.
- **TeensyROM 0.9.1**: TeensyROM, Commodore 64 i 128, decembar 2026. GEOS bez disk jedinice i sa USB mišem, uzor za čarobnjak iz G6.

## 5. Brojevi koraka (usvojeno)

| Korak | Ideja | Verzija |
| --- | --- | --- |
| 1066 | G1 Albumi isečaka u Isečcima | 1.1 (prvi deo kodiran, runda 45) |
| 1067 | G2 Dodaci stola u svakom programu | 1.1 (prvi deo kodiran, runda 45) |
| 1068 | G3 Spajanje pošte u Peru i Pismu | 1.1 (naredba kodirana, runda 45) |
| 1069 | G4 Editor bitmap fontova u Theme SDK-u | 1.1 |
| 1070 | G5 Nivoi korisnika u svakom programu | 1.1 (prvi deo kodiran, runda 45) |
| 1071 | G6 Commodore 64 kutija sa GEOS čarobnjakom | 1.2 |
| 1072 | G7 Most do pravog Commodore-a u Ormaru | 1.2 |
| 1073 | G8 Otvaranje GEOS dokumenata | 1.2 |
| 1074 | G9 Režim Strana u Peru | 1.3 |
| 1075 | G10 Nacrtaj svoju formu u Kolekciji | 1.3 |
| 1076 | G11 Bilo koji uređaj kao pokazivač | 1.3 |
| 1077 | G12 FreeGEOS u Arkadi | 1.3 |
| 1078 | Promocija za vlasnike Commodore-a: materijal (odeljak 7) | 1.1 |
| 1079 | Promocija za vlasnike Commodore-a: objava (odeljak 7) | 1.2 |

Veličine: 1.1 = 6 č-m, 1.2 = 5,25 č-m, 1.3 = 6,5 č-m, ukupno oko **17,75 č-m**.

## 6. Otvorena pitanja

| # | Pitanje | Predlog |
| --- | --- | --- |
| P1 | Sam GEOS nije slobodan softver. Sme li Neo da ga isporuči? | Ne. Isporučuju se samo VICE (GPL) i FreeGEOS (Apache-2.0); korisnik donosi svoje GEOS 64 diskove, kao kod TeensyROM-a i GeoUltra-e |
| P2 | Da li je firmver C64 Ultimate-a dovoljno otvoren za G7? | Koristiti samo dokumentovane mrežne funkcije svakog firmvera, proveriti ih kad G7 krene, i držati MEGA65 i Ultimate 64 kao prve ciljeve ako C64 Ultimate ostane zatvoren |
| P3 | Godine označene *za proveru* | Proveriti u originalnim priručnicima pre nego što išta ode u promociju |

## 7. Plan promocije za vlasnike Commodore-a (koraci 1078 i 1079)

Deo Neo plana promocije od 10. decembra 2026: ništa se ne objavljuje ni na jednom kanalu bez vlasnikovog odobrenja za taj kanal, i svaka tvrdnja kaže šta je u ISO-u danas, a šta stiže.

| Faza | Kada | Šta | Gde |
| --- | --- | --- | --- |
| 0. Tiho | sada, do 1.1 | Samo GEOS izgled (307) i postojeći retro izgledi na snimcima; nema Commodore tvrdnji pre nego što nešto izađe | devlog kanali koji su već u planu (GitHub, Telegram, Odysee) |
| 1. Materijal (1078) | uz izdanje 1.1 | Strana *Neo za vlasnike Commodore-a* (SR i EN), PDF od 2 strane, video od oko jednog minuta, napravljeni kao *Šta NBPOS duguje klasicima*: svaka funkcija označena *u ISO-u danas* ili *stiže u 1.2*; samo pravi snimci, ilustracije označene kao ilustracije | repozitorijum `docs/html`, Neo folder, fajlovi projekta |
| 2. Objava (1079) | uz izdanje 1.2, kad 1071 do 1073 rade na pravom PC-ju | Jedna objava po zajednici, na njenom jeziku, sa videom i kratkim spiskom *šta radi danas* | Commodore i GEOS forumi (na primer Lemon64, Forum64, GEOS tabla na 8bitboyz, za proveru), MEGA65 i Ultimate 64 zajednice, Commodore subrediti, srpske retro grupe i *Svet kompjutera* |
| 3. Zahvalnost | posle faze 2 | Prvo pitati vlasnika, pa zahvaliti i dati linkove ljudima čiji je rad inspirisao korake (GDOS64, GeoUltra, geos65, FreeGEOS) i ponuditi Neo srpske prevode upstream gde ih žele | njihovi kanali, samo uz vlasnikovo odobrenje |

**Poruka.** SR: *„Neo za vlasnike Commodore-a: GEOS navike na savremenom PC-ju i most do tvog C64 Ultimate-a i MEGA65.”* EN: *"Neo for Commodore owners: GEOS habits on a modern PC, and a bridge to your C64 Ultimate and MEGA65."* Uz nju, tri promo parole uobičajenim redom.

**Pravila za ovu publiku.**

| Pravilo | Zašto |
| --- | --- |
| *Commodore*, *C64 Ultimate*, *MEGA65*, *Ultimate 64* i *GEOS* su imena njihovih vlasnika; bez njihovih logotipa, uz kratku napomenu o žigovima na svakoj strani i u videu | nisu naši |
| Nikad ne reći da Neo isporučuje GEOS; reći *donesi svoje GEOS diskove* | pravi GEOS nije slobodan softver |
| Nijedna tvrdnja o firmveru C64 Ultimate-a pre nego što se 1072 testira na njemu | njegove mrežne funkcije su još za proveru |
| Šale samo o obećanjima naspram proizvoda, nikad o osobi (pravilo tona za Commodore USA) | Neo Zen pravilo tona |
| Odmah reći da je Neo kod pisan uz pomoć AI-ja | pravilo iskrenosti iz plana promocije |
| Srpski ugao: C64 u Jugoslaviji 1980-ih, ćirilica i latinica u svakom kompletu snimaka, Galaksija samo kao istorija pored C64, nikad kao naslednik | pravilo o Galaksiji iz plana promocije |

## Izvori

- [GEOS (8-bit operating system), Wikipedia](https://en.wikipedia.org/wiki/GEOS_(8-bit_operating_system))
- [GEOS (16-bit operating system), Wikipedia](https://en.wikipedia.org/wiki/GEOS_(16-bit_operating_system))
- [mist64/geos, rekonstruisan kod GEOS 2.0](https://github.com/mist64/geos)
- [bluewaysw/pcgeos, FreeGEOS](https://github.com/bluewaysw/pcgeos)
- [dfernande132/geos65, GEOS za MEGA65](https://github.com/dfernande132/geos65)
- [GEOS na MEGA65 C64 jezgru](https://kugelblitz360.github.io/C64MEGA65DOCS/geos-on-the-mega65-c64-core.html)
- [Kanet updates GEOS MegaPatch, AtariAge](https://forums.atariage.com/topic/284853-kanet-updates-geos-megapatch-geodos-64-geoconvert/)
- [GDOS64 v.99 teaser, 8bitboyz](https://8bitboyz.com/messageboards/geos/gdos64-v-99-teaser-first-boot-on-my-ultimate-64-cmd-hdd-setup/)
- [GeoUltra 0.1 pregled, The Oasis BBS](https://theoasisbbs.com/geoultra-0-1-previews-a-geos-compatible-system-for-the-ultimate-64/)
- [TeensyROM 0.9.1 dodaje GEOS, The Oasis BBS](https://theoasisbbs.com/teensyrom-0-9-1-adds-geos-and-expands-c128-support/)
- [Commodore 64 Ultimate prikaz, Hackster.io](https://www.hackster.io/news/keeping-up-with-the-commodore-a-hands-on-review-of-the-commodore-64-ultimate-235da0c5e23a)
