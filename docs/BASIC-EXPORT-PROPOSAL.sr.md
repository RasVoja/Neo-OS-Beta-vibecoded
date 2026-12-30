# Neo BASIC, vizuelno kodiranje i izvoz: predlog

[English](BASIC-EXPORT-PROPOSAL.md) · **Srpski** · Predlog, 23. decembar 2026 · **[1.0, 1.1, 1.2]** · U roadmapu od 23. decembra 2026 (koraci 976 do 990)

Vlasnik je pitao (23. decembar 2026): *„Uzeli smo neki web app export koncept od Hollywood i Amiga Anywhere. Da li on važi za BASIC ili ceo OS, da li je OS unique feature i kako promovisati? Da li ima nečega što možemo još uzeti od Visual BASIC, CanDo, AMOS, HyperCard za DreamCatcher i naš BASIC? Ideja je da imamo i lak i moćan BASIC, i njegovu vizuelnu reprezentaciju (visual coding) i upotrebu u mind maps i širom OS-a; idealno da BASIC i visual coding mogu da postanu Neo programi ali i da se izvezu za sve druge platforme (maltene platform independent encode).”*

Ova strana odgovara na četiri pitanja i predlaže korake **976 do 990**. Vlasnik je istog dana rekao „da” (*„Write to roadmap, enable any licensing, we cannot restrict to GPL unless user choice is to be FLOSS”*), pa su koraci sada u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Prvo su predloženi kao 972 do 986, a nose brojeve **976 do 990**, jer su 972 do 975 istog dana otišli na internet sa telefona (PR #281). Nadovezuje se na [NEO-BASIC.sr.md](NEO-BASIC.sr.md) (odeljci 9 do 11: H1 do H14, V1 do V6, M1 do M6, koraci 510 do 518), [MORPHOS.sr.md](MORPHOS.sr.md) (P3 Neo Anywhere, koraci 353 i 354), [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md) i [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md) (stavka 33).

Pravila za svaki predloženi korak: sve je dostupno iz **grafike, Neo DOS-a i Neo BASIC-a**; svaka funkcija ima **grafički izlaz** (prozor, ne samo red u DOS-u); nova funkcija dobija **stavku u start meniju ili ikonu i stavku u pull-down meniju**; ideje se dodaju **postojećim programima**, ne novim aplikacijama; deljeni kod ide u **LIBS:**. Prečice koriste **Win** taster.

## Kratki odgovori

| # | Pitanje | Kratak odgovor |
| --- | --- | --- |
| 1 | Samo BASIC ili ceo OS? | Danas je šire od BASIC-a, ali uže od OS-a: `MAKE APP FOR "web"` (H8, korak 513) je Neo BASIC, a **Neo Anywhere** (P3, koraci 353 i 354) već obuhvata pločice, igre iz Dečje sobe, čuvare ekrana i prevedene Neo BASIC programe. Predlog: Neo Anywhere postaje **usluga OS-a** sa jednim formatom paketa koji može da koristi svaki *mali* program. Sam OS (Tvrđava, drajveri, Sto) ostaje nativan i ne izvozi se |
| 2 | Da li je jedinstveno, kako promovisati? | **Sam izvoz nije jedinstven**: Hollywood, AOZ Studio, LiveCode i Decker već izvoze. Jedinstvena je, koliko znamo, **kombinacija unutar OS-a**: jedan program sa pet lica (tekst, blokovi, tok, pozornica, mapa uma), sa srpskim ili engleskim rečima, koji na NBPOS-u radi nativnom brzinom i izlazi kao jedan fajl za veb i druge sisteme, uvek sa izvornim kodom unutra. Promocija: demo od 60 sekundi i parola *„Napravi u Neu, igraj bilo gde”* |
| 3 | Šta još od Visual Basic-a, CanDo-a, AMOS-a, HyperCard-a? | Petnaest ideja (tabela u odeljku 3): panel svojstava i dupli klik do koda (VB), biranje komandi bez kucanja i automatski port za skripte (CanDo), editor mapa od pločica i pregled objekata (AMOS), nivoi upotrebe, kartice i pozadine, poruke koje idu naviše i „Pogledaj unutra” (HyperCard). Za mape uma i OS: **mapa koja se igra** i **blokovi za makroe i pravila u svakom programu** |
| 4 | Neo programi i izvoz svuda? | Da. **Tekst je istina** (običan Neo BASIC, čitljiv svuda), **WebAssembly je prenosiv brz oblik**, a mali **Neo runtime** daje grafiku, zvuk, ulaz i forme. Jedan `.neoapp` fajl radi nativno na NBPOS-u (x86_64 i ARM), u pregledaču, i na Windows-u, macOS-u i Linux-u kroz besplatni Player; telefoni u 1.2 |

## 1. Da li izvoz važi za BASIC ili za ceo OS?

| Šta | Šta docs kažu danas | Predlog | Izvor (platforma, godina) | Srpski aspekt |
| --- | --- | --- | --- | --- |
| Neo BASIC programi | `MAKE APP` za NBPOS, pa `FOR "linux"`, `"windows"`, `"web"`; Neo BASIC Player i `.nbas` apleti (H7, H8, korak 513) | Ostaje, i koristi zajednički format `.neoapp` (korak 976) | Hollywood prevođenje za više sistema i `.hwa` apleti (Airsoft Softwair, Amiga, 2002. nadalje) | Detetova igra sa srpskim rečima otvara se na engleskom kod druga u inostranstvu (korak 815) |
| Vizuelni pogledi (blokovi, tok, pozornica, tabela događaja) | Pogledi na isti tekst (V1 do V6) | Izvoze se sami, jer *jesu* tekst | Scratch projekti kao HTML kroz TurboWarp Packager (2020-e, za proveru) | Natpisi blokova latinicom i ćirilicom |
| DreamCatcher table | Tabla postaje kostur Neo BASIC programa (M1 do M6) | Tabla može i da se **igra** kao priča, kviz ili lekcija i izveze na isti način (korak 985) | HyperCard snopovi (Apple, Mac, 1987) | Školska mapa *Srpskih narodnih bajki* postaje priča na klik |
| Mali Neo programi: pločice, igre iz Dečje sobe, čuvari ekrana, školske vežbe | Neo Anywhere WebAssembly paketi (P3, koraci 353 i 354) | Isti runtime, isti paket, jedan čarobnjak za izvoz (koraci 976, 977) | Tao Group VP i intent (1998); Amiga Anywhere (Amiga Inc., 2001, za proveru) | Vežbe iz Neo škole za odeljenje koje koristi druge računare |
| Makroi i pravila u programima | Makroi kroz `neo-basic.library` (korak 865) | Ostaju u svom programu; mogu da se prikažu kao blokovi (korak 984), ali se ne izvoze odvojeno | VBA (Microsoft, 1993) | |
| Veliki programi (Pero, NeoFilm, Ormar) | Nativni | Ostaju nativni; bez izvoza | | |
| Sam OS | Postoje HTML demoi Stola ([html/](html/)) | Ne izvozi se. Demoi u pregledaču ostaju demoi; pravi NBPOS u kartici pregledača tražio bi x86_64 emulator u WebAssembly-ju i sada je korak **1400** (1.3, od 25. decembra 2026) | | |

**Odgovor:** izvoz nije samo za BASIC. To je **usluga OS-a za male programe** (napravljene u Neo BASIC-u, u vizuelnom pogledu, iz DreamCatcher mape ili kao pločica), sa jednim paketom i jednim čarobnjakom. Veliki programi i OS ostaju nativni.

## 2. Da li je to jedinstvena funkcija i kako je promovisati?

Prvo pošteno poređenje, kako traži [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md):

| Najbliže postojeće | Šta radi | Šta ne radi | Izvor |
| --- | --- | --- | --- |
| **Hollywood** | Jedna skripta za više od deset sistema, apleti za plejer | Zatvoren kod; nema blokove ni mapu uma; nije deo OS-a | hollywood-mal.com (čitano 30. novembra 2026) |
| **AOZ Studio** | BASIC u stilu AMOS-a pretvara u HTML5 i JavaScript | Nema nativni OS oko sebe; nema mapu uma; glavni cilj je veb | François Lionet, 2019. nadalje ([github.com/Francaoz/AOZ-Studio](https://github.com/Francaoz/AOZ-Studio)) |
| **LiveCode** (ranije Revolution) | Snopovi u stilu HyperCard-a za Windows, macOS, Linux, telefone i HTML5 | Otvoreno izdanje je ugašeno (2021, za proveru); nije deo OS-a | LiveCode Ltd., 2001. nadalje |
| **Decker** | Špilovi u stilu HyperCard-a, snimljeni kao jedan HTML fajl koji radi u svakom pregledaču | Nema brz nativni put, nema BASIC, nema blokove | John Earnest, 1.0 2022, MIT licenca ([github.com/JohnEarnest/Decker](https://github.com/JohnEarnest/Decker)) |
| **Scratch / MakeCode** | Blokovi za decu, izvoz na veb | Samo blokovi (ili blokovi i JavaScript); nije deo OS-a | MIT 2007, Microsoft 2016 |
| **Godot, GameMaker** | Izvoz igara za mnogo sistema | Pogoni za igre, ne prvi jezik za svakoga | 2014, 1999 |

**Tvrdnja je dakle kombinacija**; koliko znamo, nijedan sistem ne radi sve ovo:

| # | Deo tvrdnje | Neo korak |
| --- | --- | --- |
| U1 | Prvi jezik **dolazi sa OS-om**, pokreće se u prozoru, na jeziku korisnika (srpske reči latinicom ili ćirilicom, ili engleske) | 258, 815 |
| U2 | **Jedan program, pet lica**: tekst, blokovi, tok, pozornica i mapa uma, uvek isti fajl | 515 do 517 |
| U3 | Isti program radi **nativnom brzinom** na NBPOS-u (preveden jednom pri instalaciji) **i** izlazi kao **jedan fajl** za veb, Windows, macOS i Linux | 353, 513, 976, 977 |
| U4 | **Izvorni kod putuje sa njim**: svako može da pritisne *Pogledaj unutra* i uči iz njega, osim ako autor to isključi | 976 |
| U5 | Ista **kartica dozvola** i peskovnik na NBPOS-u i u Player-u | H9 |
| U6 | Isti blokovi pokreću **makroe i pravila u svakom programu** OS-a | 865, 984 |

Predlog nove stavke za [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md) (broj 36, posle vlasnikovog „da”): **„Napravi u Neu, igraj bilo gde”**: *program napravljen u tekstu, blokovima, toku, na pozornici ili u mapi uma je jedan fajl koji radi nativno na NBPOS-u i u svakom pregledaču ili drugom sistemu, sa izvornim kodom unutra*. Najbliže: Hollywood, AOZ Studio, LiveCode, Decker (svaki radi jedan deo, nijedan unutar OS-a).

**Kako promovisati** (uklapa se u plan promocije; ništa se ne objavljuje bez vlasnikovog zelenog svetla):

| # | Ideja | Šta | Srpski aspekt |
| --- | --- | --- | --- |
| R1 | **Parola** | *„Napravi u Neu, igraj bilo gde.”* / *„Make it in Neo, play it anywhere.”* Kratko za plakate: *„Napiši jednom, podeli kao link.”* Ide uz postojeće *3 načina za svaki posao* i *OS koji raste sa tobom* | Srpski prvi u srpskoj promociji |
| R2 | **Video od 60 sekundi** | Mapa male igre u DreamCatcher-u › blokovi › tekst › Izvezi › igra se otvara u pregledaču na telefonu preko linka | Dečji glas na srpskom, titlovi na engleskom |
| R3 | **Demo u pregledaču na GitHub Pages** | Izvezena igra je sama demo: ljudi je igraju pre nego što instaliraju NBPOS. Link ide u README repoa | Igra u Srbija izgledu |
| R4 | **„Pošalji baki”** | Školska priča: učenik napravi kviz u Neo školi i pošalje jedan fajl ili link porodici koja koristi Windows ili telefon | *„Pošalji baki”* |
| R5 | **Listing u časopisu, kao osamdesetih** | Izvoz kao odštampan listing sa QR kodom koji vraća program (korak 988), omaž listinzima iz *Računara u vašoj kući* i *Sveta kompjutera* | Srpski računarski časopisi osamdesetih; Galaksija BASIC (Voja Antonić, 1983) samo kao istorija, nikad kao „naslednik” |
| R6 | **Amiga i retro forumi** | „Ideje iz Hollywood-a, AMOS-a i HyperCard-a u otvorenom OS-u”: AOZ i Hollywood zajednice će to odmah razumeti | |

## 3. Šta još uzeti od Visual Basic-a, CanDo-a, AMOS-a i HyperCard-a

Ideje koje su već u docs se ne ponavljaju: događaji (H4), dugmad od površina (H5, zasluga HyperCard-u), forme iz fajla (H10), pozornica (V3, zasluga CanDo-u i HyperCard-u), AMAL putanje (V5), objekti kao AMOS banke (H1), makroi kao VBA (865).

| # | Ideja | U Neu | Gde živi (grafika, Neo DOS, Neo BASIC) | Inspirisano (platforma, godina) | Srpski aspekt | Korak |
| --- | --- | --- | --- | --- | --- | --- |
| VB1 | **Panel svojstava** | Klik na bilo koji objekat na pozornici, blok ili čvor mape: panel pokazuje njegova svojstva (ime, tekst, boja, mesto, slika) i menjaš ih tu ili u kodu kao `dugme1.tekst` | Neo BASIC IDE › Prikaz › Svojstva; `PROPS dugme1`; `dugme1.tekst = "Pucaj"` | Prozor svojstava u Visual Basic-u 1.0 (Microsoft, Windows, 1991) | Imena svojstava na srpskom ili engleskom, uz ključne reči (815) | 979 |
| VB2 | **Dupli klik do koda** | Dupli klik na dugme na pozornici otvara njegovu `ON CLICK` proceduru, već napisanu | Pogled pozornice; Uredi › Idi na događaj | Procedure događaja u Visual Basic-u (1991) | | 979 |
| VB3 | **Izmena u pauzi** | Zamrzni program koji radi (Win+Pause, B54), promeni red, nastavi bez ponovnog pokretanja | Neo BASIC prozor; `CONTINUE` | Visual Basic break mode i edit and continue (1990-e, za proveru); HyperCard kutija za poruke (1987) | | 979 |
| VB4 | **Dopunjavanje reči na dva jezika** | Kucaš `ŠTA` i nudi se `ŠTAMPAJ`, `dugme1.` pokazuje njegova svojstva, sa pomoći u jednom redu | Editor; Podešavanja › Neo BASIC › Dopunjavanje | IntelliSense, Visual Basic 5 (Microsoft, 1997) | Nalazi `čaša` i kad otkucaš `casa` | 980 |
| VB5 | **Snimi makro kao Neo BASIC** | Snimač *Gledaj me* (Lux) može da piše i Neo BASIC, koji se onda vidi kao blokovi | Bilo koji program › Alatke › Gledaj me; `RECORD MACRO` | Excel snimač makroa sa VBA (Microsoft, 1993) | | 983 |
| C1 | **Izaberi komandu, bez kucanja** | Panel između blokova i teksta: izabereš komandu sa spiska, popuniš praznine u malom obrascu, pojavi se ispravan red | Neo BASIC › Umetni › Komanda | CanDo editor skripti sa zahtevnicima (Inovatronics, Amiga, 1989) | Spisak komandi na srpskom ili engleskom | 980 |
| C2 | **Svaki program dobija svoj port za skripte** | Neo BASIC program sam dobija Lux port, pa Neo DOS i drugi programi mogu da razgovaraju sa njim (`ADDRESS MOJAIGRA "poeni"`) | Automatski; `PORT "ime"` za drugo ime | CanDo špilovi sa ARexx-om (Amiga, 1989); ARexx (1987) | | 983 |
| C3 | **Kartice i špil** | Stranice pogleda pozornice su *kartice* u *špilu*; svaka kartica ima objekte sa sopstvenim skriptama događaja | Pogled pozornice › Kartice | CanDo kartice i špilovi (1989); HyperCard (1987) | | 982 |
| A1 | **Editor mapa od pločica** | `MAP EDIT` otvara režim mape od pločica u NeoPhoto-u (ne nov program); mapa od pločica je objekat koji se skroluje i sudara | NeoPhoto › Režim › Mapa od pločica; `MAP EDIT 1`, `SHOW MAP 1` | AMOS editor mapa TOME (Amiga, rane 1990-e, za proveru); AMOS editori sprajtova i ikona (1990) | Komplet pločica Kalemegdana i beogradskih ulica za školske igre | 986 |
| A2 | **Pregled objekata i ekrana** | U zamrznutom programu vidiš svaki sprajt, sloj i ekran sa brojem i mestom, a klik na jedan ga otvara u panelu svojstava | Panel zamrzavanja › Objekti; `OBJECTS` | AMOS Professional monitor (Europress, 1992) | | 986 |
| A3 | **Lak režim** | Manji Neo BASIC sa krupnim rečima i učiteljem, za Dečju sobu i prve lekcije | Profil Dete › Neo BASIC se otvara u Lakom režimu | Easy AMOS (Europress, 1992) | Lekcije prvo na srpskom | 981 |
| A4 | **Stari listinzi se vraćaju** | Uvoz AMOS i STOS listinga kao teksta (česte komande prevedene, ostale označene), plus QBasic i BASIC-i 8-bitnih računara za učenje | Neo BASIC › Fajl › Uvezi listing; `IMPORT "igra.asc"` | Objavljen izvorni kod AMOS Professional-a (2020, licenca za proveru); AMOS režim u AOZ Studiju (2019. nadalje) | Listinzi za prekucavanje iz srpskih časopisa osamdesetih | 987 |
| HC1 | **Nivoi upotrebe** | Pet nivoa: *Gledam*, *Pišem*, *Crtam*, *Slažem*, *Programiram*. Nivo skriva ono što ti još ne treba i vezan je za profile (dete, običan, pro) | Neo BASIC › Prikaz › Nivo; `LEVEL 3` | HyperCard nivoi korisnika 1 do 5 (Apple, 1987) | Imena nivoa na srpskom su prirodna i kratka | 981 |
| HC2 | **Poruke koje idu naviše** | Klik ide objektu, pa njegovoj kartici, špilu, programu i na kraju sistemu; jedno `ON CLICK` na kartici obrađuje svu njenu dugmad | Neo BASIC događaji (H4) | HyperCard prosleđivanje poruka (1987) | | 982 |
| HC3 | **Pozadine** | Objekte na *pozadini* deli više kartica (meni, rezultat) | Pogled pozornice › Pozadina | HyperCard pozadine (1987) | | 982 |
| HC4 | **Sinonimi običnim rečima** | `GO NEXT CARD`, `PUT score INTO FIELD 1`, i srpski `IDI NA SLEDEĆU KARTU`, `STAVI poeni U POLJE 1`, pored klasičnih oblika | Jezik, uz 815 | HyperTalk (Dan Winkler, Apple, 1987) | Cele srpske rečenice, latinica i ćirilica | 982 |
| HC5 | **Pogledaj unutra** | Svaki `.neoapp` nosi svoj izvorni kod; *Pogledaj unutra* (Win+I na programu koji radi) ga otvara samo za čitanje. Autor može da isključi, a Player pokazuje da je isključeno | Ormar desni klik › Pogledaj unutra; `LOOK INSIDE "igra.neoapp"` | HyperCard snopovi otvoreni svima (1987); Decker (2022) | | 976 |

**Za mape uma i širom OS-a:**

| # | Ideja | U Neu | Inspirisano (platforma, godina) | Srpski aspekt | Korak |
| --- | --- | --- | --- | --- | --- |
| D1 | **Pusti ovu mapu** | DreamCatcher › *Pusti ovu mapu*: svaki čvor postaje kartica, veze postaju dugmad; tabla se igra kao priča, kviz, lekcija ili kiosk, i izvozi kao svaki `.neoapp` | HyperCard snopovi (1987); AmigaVision (1990) | Mapa iz Neo škole o *Nikoli Tesli* ili *Ivi Andriću* kao kviz | 985 |
| D2 | **Skripte na čvorovima** | Čvor može da nosi malu Neo BASIC skriptu (`WHEN DONE`, `WHEN OPENED`), prikazanu kao blokovi: *kad je ovaj zadatak gotov, stavi belešku u Prijemno*. Mozak može da predloži skriptu, ali je nikad sam ne menja | CanDo skripte objekata (1989); HyperCard (1987) | | 985 |
| D3 | **Blokovi za svaki makro i pravilo** | `neo-blocks.library`: pogled blokova i tabela događaja (V1, V4) za makroe u Peru, pravila u Ormaru i Magelanu, Startup Editor i skripte čvorova u DreamCatcher-u; isti blokovi koje dete zna iz Neo BASIC-a | Scratch (2007); Blockly (Google, 2012); Apple Shortcuts (2018) | Jedan skup reči za blokove na srpskom i engleskom za ceo OS | 984 |

## 4. Neo programi i izvoz za svaku platformu

**Da.** Plan u jednoj tabeli:

| Sloj | Šta | Zašto | Izvor (platforma, godina) |
| --- | --- | --- | --- |
| **Istina: tekst** | Običan Neo BASIC u UTF-8, čuva se na jednom jeziku ključnih reči i prikazuje na bilo kom (815). Blokovi, tok, pozornica i mapa su pogledi na njega | Tekst je najnezavisniji zapis od platforme koji postoji: može da se čita, poredi, štampa i ponovo prekuca i za pedeset godina | BASIC listinzi (1964. nadalje); Leo konture (oko 1996) |
| **Brz prenosiv oblik** | Program preveden u **WebAssembly** sa WASI | Jedan fajl za x86_64, ARM i pregledač; skoro nativna brzina; peskovnik | WebAssembly (W3C, 2017); Tao VP (1998) |
| **Neo runtime** | Mala biblioteka za grafiku, slojeve, zvuk, ulaz, tajmere, fajlove koje Brava dozvoljava, i forme (lak Neo Kit, korak 978) | Isti program svuda vidi isti API | Hollywood Player (2002. nadalje); Java runtime (1995) |
| **Paket** | `.neoapp`: jedan fajl (zip) sa izvornim kodom, `.wasm`-om, slikama, zvucima, fontovima, katalozima (SR latinica, SR ćirilica, EN), ikonom i manifestom (ime, autor, licenca, dozvole, spisak „treba NBPOS”) | Kopira se jednim prevlačenjem; u duhu RISC OS-a | RISC OS `!Run` (1988); Hollywood jedan fajl (2002) |

| Cilj | Kako radi | Verzija |
| --- | --- | --- |
| NBPOS x86_64 i ARM | Preveden jednom u nativni kod pri instalaciji (Wasmtime i Cranelift, korak 353), sve Neo usluge (Datatypes, Lux, `ENV:`, DreamCatcher) | 1.0 |
| Veb | Jedan samostalan HTML fajl (runtime, `.wasm` i podaci unutra), radi bez mreže u svakom savremenom pregledaču | 1.0 |
| Windows, macOS, Linux | Besplatni **Neo Player**, ili jedan fajl u kome su Player i program spojeni | 1.0 (Linux, Windows), macOS za proveru (potpisivanje) |
| Android i iOS | Neo Player za telefone; na iOS-u prvo kao veb aplikacija, jer prodavnice ograničavaju runtime-ove | 1.2 |
| AROS i klasična Amiga | Samo ideja za 1.3: Player na AROS-u ([AROS paket, koraci 807 do 815](ROADMAP-1.0.sr.md)); sada korak **1401** (od 25. decembra 2026) | planirano |

**Šta ne putuje:** ono što traži sam OS (Lux portovi ka drugim Neo programima, Datatypes izvan čestih formata, `ENV:`, žive DreamCatcher table, Neo DOS komande). Manifest to navodi, čarobnjak za izvoz kaže običnim rečima *„Ove 2 stvari rade samo na NBPOS-u: ...”*, a program može da proveri `ON NBPOS` i ponudi jednostavniji put.

**Licenca (vlasnik odlučio 23. decembra 2026):** autor izvezenog programa bira **bilo koju licencu**, zatvorenu ili otvorenu. NBPOS, Player i runtime ostaju GPLv3, a deo runtime-a koji ide u izvezeni fajl nosi **izuzetak za runtime** (kao GCC Runtime Library Exception, 2009), pa GPLv3 nikad nije nametnut programu. Program je FLOSS samo kad njegov autor izabere FLOSS licencu; čarobnjak za izvoz (977) pita, sa GPLv3, MIT i „sva prava zadržana” kao brzim izborima.

## Koraci 976 do 990 (u roadmapu od 23. decembra 2026)

| Korak | Posao | Gde (grafika, Neo DOS, Neo BASIC) | Inspirisano (platforma, godina) | Procena | Verzija |
| --- | --- | --- | --- | --- | --- |
| 976 | **Paket `.neoapp` i Neo Anywhere kao usluga OS-a**: manifest, izvorni kod uvek unutra, *Pogledaj unutra* (HC5); koriste ga Neo BASIC, vizuelni pogledi, pločice, igre iz Dečje sobe | Ormar desni klik › *Napravi Neo Anywhere paket*, Pogledaj unutra; `ANYWHERE PACK`, `ANYWHERE RUN`, `ANYWHERE INFO`, `LOOK INSIDE`; `MAKE APP` piše `.neoapp` | Tao VP (1998); RISC OS `!Run` (1988); HyperCard (1987) | 2 č-m | 1.0 |
| 977 | **Čarobnjak za izvoz „Podeli van Nea”**: veb kao jedan HTML fajl, Player izdanja za Windows i Linux, spisak običnim rečima šta neće raditi van Nea, izuzetak za runtime | Neo BASIC › Fajl › *Podeli van Nea*; start meni › Neo BASIC › Podeli; `MAKE APP FOR "web"` | Hollywood (2002); Decker (2022); AOZ Studio (2019) | 2,5 č-m | 1.0 |
| 978 | **Lak Neo Kit za izvoz**: forme, dugmad i tema nacrtani na platnu, da Neo izgled putuje | Automatski u izvozu; Podešavanja › Izvoz › Izgled | RapaGUI (Hollywood); MUI (Amiga, 1993) | 2 č-m | 1.1 |
| 979 | **Panel svojstava, dupli klik do koda, izmena u pauzi** (VB1 do VB3) | Neo BASIC IDE › Prikaz › Svojstva; `PROPS`, `CONTINUE` | Visual Basic (1991); HyperCard kutija za poruke (1987) | 2 č-m | 1.0 |
| 980 | **Izaberi komandu i dopunjavanje reči na dva jezika** (C1, VB4) | Neo BASIC › Umetni › Komanda; Podešavanja › Neo BASIC › Dopunjavanje | CanDo (1989); IntelliSense (1997) | 1 č-m | 1.0 |
| 981 | **Nivoi upotrebe i Lak režim** (HC1, A3), vezani za profile iz 1.1 | Neo BASIC › Prikaz › Nivo; `LEVEL n` | HyperCard nivoi (1987); Easy AMOS (1992) | 1 č-m | 1.1 |
| 982 | **Kartice, pozadine, poruke naviše, sinonimi običnim rečima** (C3, HC2 do HC4) | Pogled pozornice › Kartice, Pozadina; jezik | HyperCard i HyperTalk (1987); CanDo (1989) | 2 č-m | 1.1 |
| 983 | **Port za skripte za svaki program i snimač makroa koji piše Neo BASIC** (C2, VB5) | Automatski; Alatke › Gledaj me; `PORT`, `RECORD MACRO` | CanDo sa ARexx-om (1989); VBA snimač (1993) | 1 č-m | 1.0 |
| 984 | **`neo-blocks.library`: blokovi i tabela događaja za makroe i pravila u svakom programu** (D3) | Pero, Ormar, Magelan, Startup Editor, DreamCatcher › *Prikaži kao blokove*; `BLOCKS "makro"` | Scratch (2007); Blockly (2012); Apple Shortcuts (2018) | 3 č-m | 1.1 |
| 985 | **Pusti ovu mapu i skripte na čvorovima** u DreamCatcher-u (D1, D2) | DreamCatcher › Mapa › *Pusti ovu mapu*, čvor › Skripta; `PLAY MAP "Ideje/Kviz"` | HyperCard (1987); AmigaVision (1990) | 2 č-m | 1.1 |
| 986 | **Mape od pločica u NeoPhoto-u i pregled objekata** (A1, A2) | NeoPhoto › Režim › Mapa od pločica; panel zamrzavanja › Objekti; `MAP EDIT`, `OBJECTS` | AMOS TOME i AMOS Pro monitor (1990-e) | 1,5 č-m | 1.1 |
| 987 | **Uvoz starih listinga**: AMOS i STOS tekst, QBasic, 8-bitni BASIC-i za učenje (A4) | Neo BASIC › Fajl › Uvezi listing; `IMPORT` | AOZ Studio AMOS režim (2019); AMOS Pro izvorni kod (2020) | 2 č-m | 1.2 |
| 988 | **Odštampan listing sa QR kodom** (R5): čitljiv listing koji kamera telefona ili Nea vraća u program | Neo BASIC › Fajl › Štampaj listing; `LIST TO PRINTER QR` | Listinzi za prekucavanje u časopisima osamdesetih | 0,5 č-m | 1.1 |
| 989 | **Neo Player za Android i iOS** (na iOS-u prvo veb aplikacija) | Podeli van Nea › Telefon | Hollywood Player za Android (2010-e, za proveru) | 3 č-m | 1.2 |
| 990 | **Demo i video** *„Napravi u Neu, igraj bilo gde”* (mapa › blokovi › tekst › izvoz › pregledač), stavka 36 u UNIQUE-FEATURES, demo u pregledaču na GitHub Pages, na sledećem milestone-u | docs, `docs/html/en/demo/neo-anywhere.html`, `docs/html/sr/demo/neo-svuda.html` | | 0,5 č-m | 1.0 |

**Zbirovi (predlog):** 1.0 = 976, 977, 979, 980, 983, 990 = **9 č-m**; 1.1 = 978, 981, 982, 984, 985, 986, 988 = **12 č-m**; 1.2 = 987, 989 = **5 č-m**; ukupno **26 č-m**. Upisano u ROADMAP-1.0 (SR i EN) sa napomenom o veličini i redom inspiracija 23. decembra 2026. Sledeći slobodan korak: **1001** (991 do 1000 su otišli na korake u stilu Puma Phone-a).

## Pitanja za vlasnika

Q2 je odlučeno (bilo koja licenca, izuzetak za runtime). Ostala idu po našem predlogu, osim ako vlasnik kaže drugačije.

| # | Pitanje | Naš predlog |
| --- | --- | --- |
| Q1 | Ime usluge: *Neo Anywhere* / *Neo svuda*? | Da, već postoji kao P3 |
| Q2 | Izuzetak za runtime, da izvezeni programi mogu da imaju bilo koju licencu? | **Odlučeno: da** (vlasnik, 23. decembar 2026) |
| Q3 | Da li je *Pogledaj unutra* podrazumevano uključeno? | Da, autor može da isključi |
| Q4 | Verzije kao gore (9 č-m u 1.0)? | Da; ako je 1.0 prepuna, 979 i 980 mogu u 1.1 |
| Q5 | Parola *„Napravi u Neu, igraj bilo gde”* / *„Make it in Neo, play it anywhere”*? | Da, samo za promociju |

## Izvori

- [NEO-BASIC.sr.md](NEO-BASIC.sr.md) odeljci 9 do 11; [MORPHOS.sr.md](MORPHOS.sr.md) P3; [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md); [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md)
- Hollywood: hollywood-mal.com (čitano 30. novembra 2026)
- AOZ Studio: [github.com/Francaoz/AOZ-Studio](https://github.com/Francaoz/AOZ-Studio)
- Izvorni kod AMOS Professional-a: [amiga-news.de, decembar 2020](https://amiga-news.de/en/news/AN-2020-12-00082-EN.html), [Aminet AMOSProfessional](https://morphos.aminet.net/dev/amos/AMOSProfessional.readme)
- CanDo: [Randocity, „CanDo: an Amiga programming language”](https://randocity.com/2018/03/27/cando-an-amiga-programming-language), [Aminet prikaz CanDo 3.0](https://ftp.fau.de/mirrors/aminet/docs/rview/CanDo3.0.txt)
- Decker: [github.com/JohnEarnest/Decker](https://github.com/JohnEarnest/Decker), [Michael Tsai, Decker 1.0 (2022)](https://mjtsai.com/blog/2022/11/01/decker-1-0)
- Visual Basic, HyperCard, HyperTalk, Scratch, Blockly: opšta istorija; detalji označeni „za proveru” gde nismo mogli da potvrdimo
