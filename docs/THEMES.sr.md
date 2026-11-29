# Teme: jedan fajl teme, mnogo izgleda: ICE, SymbOS, Ambient, Workbench, AmigaOS 4, Zlatni ormarić, GEOS i Spectrum

[English](THEMES.md) · **Srpski** · Plan, 29. novembar 2026.

Svaki izgled NBPOS-a je **jedan fajl teme** (JSON) koji odjednom postavlja boje, fontove, oblike gedžeta, razmake i zvukove za svaki Neo program, a koliko dozvole i za programe iz Linux kutije ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K7, korak 224). Tema je fajl koji možeš da podeliš. Sve je **[lite]**: samo softver, na običnim x86_64 i ARM računarima.

## Teme

| Tema | Kako izgleda | Inspirisano sa (platforma, godina) | Gde je planirana |
| --- | --- | --- | --- |
| **Neo Srebro** (podrazumevana) | Mirni srebrnosivi prozori, Neo ikone sa jednom osnovnom paletom od 16 boja | Klasični Mac OS Platinum (Mac OS 8, 1997); MagicWB (Amiga, 1993) | [FEATURES.sr.md](FEATURES.sr.md), [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K5 |
| **Prvi Sto** | Naslovne trake sa prugama, kućice za zatvaranje i uvećanje, klasični meniji | Lisa Office System (Apple, 1983), System 7 (Apple, 1991) | [CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md) C1 |
| **Kristal** | Staklasta, svetla, za stil Kristal; njen stanar je Zmija | Neo-ova | [FEATURES.sr.md](FEATURES.sr.md), [RESIDENTS.sr.md](RESIDENTS.sr.md) |
| **Visok kontrast** (svetla i tamna) | Jak kontrast, palete bezbedne za daltoniste, i u Neo DOS-u i na ekranima pri pokretanju | Smernice pristupačnosti (WCAG 2.0, 2008) | [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md) |
| **ICE Look** (novo) | Sto Sinclair QL-a: boje papira i mastila, četvrtasti QL prozori sa okvirom u boji, gedžeti na gornjoj traci za pomeranje, veličinu i uspavljivanje, bitmap font u QL stilu | QL ICE (Eidersoft, Sinclair QL, 1985); QJump Pointer Environment (Tony Tebby, Sinclair QL, od 1986); Window Manager 2 u visokim bojama (Marcel Kilgus, SMSQ/E, 2000-te, treba proveriti) | Ova strana |
| **SymbOS Look** (novo) | Kompaktan 8-bitni pogled na sto Windows-a 95: sivi ispupčeni prozori, plava naslovna traka, dugme Start i traka zadataka, sitne oštre ikone | SymbOS (Jörn „Prodatron” Mika, Amstrad CPC, od 2006; kasnije MSX, Amstrad PCW i Enterprise, godine treba proveriti), koji je i sam uzeo izgled Windows-a 95 (Microsoft, 1995) | Ova strana |
| **Ambient Look** (novo) | MorphOS: sive metalne površine, zaobljeni prozori sa gradijentom, panel pri dnu | Ambient (MorphOS Team, MorphOS, početak 2000-ih; godinu treba proveriti) | Ova strana |
| **Workbench Look** (novo, sa AROS varijantom) | Klasičan Amiga sto: sivo i plavo, ravne zakošene ivice, font nalik Topaz-u, pozadina sa šarom | AmigaOS Workbench 3.1 (Commodore, 1994); AROS (otvoren kod, od 1995) | Ova strana |
| **AmigaOS 4 Look** (novo, Reaction) | Savremeni Workbench: 24-bitne ikone, providni prozori, Reaction gedžeti, dok | AmigaOS 4.1 (Hyperion, 2008) | Ova strana |
| **Zlatni ormarić** (novo) | Crno-zlatni arkadni ormarić, ikone savršene do piksela, krupniji elementi za gejmped | Neo Geo MVS i AES (SNK, 1990) | Ova strana |
| **GEOS Look** (novo, „retro lite”) | Mali prozori, crno-belo ili četiri boje, šare za popunu, najlakši izgled | GEOS (Berkeley Softworks, Commodore 64, 1986) | Ova strana |
| **Spectrum Look** (novo) | Crni ekran, 15 Spectrum boja, atributske ćelije 8 x 8, okvir ekrana kao ram, BRIGHT za naglasak, Next režim | ZX Spectrum 128 (Sinclair Research, 1985/1986); ZX Spectrum Next (2017 do 2020) | Ova strana |

Zvučne teme (Neo osnovna, Kristal, Drvo, Čip) su odvojene i mogu da se kombinuju sa bilo kojim izgledom ([FEATURES.sr.md](FEATURES.sr.md)).

## ICE Look

**Zašto** (Vojin, 29. novembar 2026): „Meni se dopada i ICE Look”. QL-ovi grafički dodaci bili su među prvim stolovima sa ikonama na kućnom računaru, a njihov jednostavan model boja odgovara mirnom stilu NBPOS-a.

**Šta kažu izvori.** **ICE** (Icon Controlled Environment) firme **Eidersoft**, 1985, zamenio je QL naredbe za održavanje ekranom sa ikonama: sto sa kalkulatorom, kalendarom i satom, ikone fajlova po vrsti, i pokazivač koji se pomera tasterima, džojstikom ili mišem, sa Space ili dugmetom za pucanje kao „klikom” (Centre for Computing History; *Computer Trader*, septembar 1986). **Pointer Environment** firme QJump (QPTR, Window Manager, Hotkey System II; Tony Tebby, od 1986) dao je QL-u prave prozore sa „slobodnim stavkama” (dugmad koja zasvetle pod pokazivačem), prozorima sa informacijama i podprozorima programa. **Window Manager 2** (Marcel Kilgus) dodao je palete u visokim bojama na SMSQ/E (godinu treba proveriti). Kasniji QL stolovi pratili su raspored ICE-a, na primer QDesk (Erwin Dondorp). Tačne boje i okvire prozora ICE-a nismo mogli da proverimo iz izvora koje smo pročitali; tema ispod je Neo-ov sopstveni crtež u tom duhu, ne kopija QL crteža.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| Q1 | **Papir, mastilo, traka, okvir** | Svaki prozor ima četiri boje: *papir* (pozadina), *mastilo* (tekst i linije), *traka* (iza označenog reda ili izbora) i *okvir* sa debljinom okvira. Fajl teme dobija ova četiri ključa za svaku vrstu prozora, a Neo BASIC-ove reči `PAPER`, `INK`, `STRIP`, `BORDER` koriste ista imena ([NEO-BASIC.sr.md](NEO-BASIC.sr.md), B44) | SuperBASIC `PAPER`, `INK`, `STRIP`, `BORDER` (Sinclair QL, 1984) |
| Q2 | **Tri palete** | *ICE 4*: crna, crvena, zelena, bela, kao u QL MODE 4 (512 x 256). *ICE 8*: crna, plava, crvena, ljubičasta, zelena, cijan, žuta, bela, kao u QL MODE 8 (256 x 256). *ICE visoke boje*: iste boje kao mekši savremeni tonovi za dug rad. Sve tri prolaze proveru kontrasta; ICE 4 nudi temu visokog kontrasta ako bi tekst bio preslab | Ekranski režimi Sinclair QL-a (1984); palete Window Manager-a 2 (SMSQ/E, treba proveriti) |
| Q3 | **Rasteri** | Nedostupni gedžeti i pozadina stola mogu da koriste sitnu dvobojnu šaru umesto sive, kao što su QL boje mogle da mešaju dve boje u rasteru. Podrazumevano isključeno za one kojima šare zamaraju (smanjeno kretanje i mirna podešavanja) | Rasteri boja na QL-u (Sinclair QL, 1984) |
| Q4 | **Četvrtasti prozori sa okvirom u boji** | Bez zaobljenih uglova, bez senki; okvir od 2 piksela u boji okvira prozora (4 piksela na 1920 x 1080 i više), naslov na boji papira i traka sa informacijama na vrhu | Prozori u QJump Pointer Environment-u (od 1986) |
| Q5 | **Gedžeti na gornjoj traci** | Mali četvrtasti gedžeti na gornjoj traci: **Pomeri** (četiri strelice), **Veličina** (ugao), **Uspavaj** (zZ: prozor postaje ikona na stolu, Neo-ovo *iconify*, [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K6) i **Esc** (zatvori). Isti Neo Kit gedžeti, samo nacrtani u QL stilu | Standardne stavke Pointer Environment-a Move, Resize, Sleep, Esc (QJump, detalje treba proveriti) |
| Q6 | **Slobodne stavke** | Dugmad su ravni pravougaonici koji zasvetle u boji trake kad je pokazivač iznad njih; tri stanja: *dostupno*, *izabrano*, *nedostupno* (sa rasterom). Tastatura: podvučeno slovo bira stavku, kao na QL-u | Slobodne stavke Pointer Environment-a i njihova stanja (QJump, od 1986, detalje treba proveriti) |
| Q7 | **ICE sto** | Izborni raspored stola: velike ikone za alate na stolu (Kalkulator, Kalendar, Sat, Ormar, Školjka, Neo BASIC) u urednoj mreži, fioka duž dna, ikone fajlova po vrsti. To je raspored postojećeg stola, ne nov program | QL ICE sto (Eidersoft, 1985); QDesk, po rasporedu ICE-a (Erwin Dondorp, treba proveriti) |
| Q8 | **Font Neo QL** | Bitmap font nacrtan za Neo u duhu QL ekranskog fonta (ujednačen, uzak oblik na maloj ćeliji), sa srpskom latinicom i ćirilicom i znakovima za crtanje okvira; oštar na 1x, 2x i 3x, pa ostaje čist na 1920 x 1080. Koristi se za naslove i Neo DOS; tekst ostaje u čitljivom fontu osim ako korisnik ne izabere drugačije | ROM font Sinclair QL-a (1984) |
| Q9 | **Pokazivač** | Obična strelica, krst za Pomeri i ugao za Veličinu, i mali znak „čekaj”, sve u bojama mastila i papira | Oblici pokazivača u Pointer Environment-u (QJump, detalje treba proveriti) |
| Q10 | **Zvuci** | Kratak, dubok pisak za greške i tih klik za gedžete, napravljeni softverskim mikserom; mogu da se kombinuju sa bilo kojom zvučnom temom | SuperBASIC `BEEP` (1984) |
| Q11 | **Tasteri kao na QL-u** (izborno) | Ctrl+C prebacuje tastaturu na sledeći prozor, kao na QL-u; Alt+Enter vraća poslednji red u Neo DOS-u i Neo BASIC-u | QL Ctrl+C između poslova (QDOS, 1984); Toolkit II Alt+Enter (QJump, od 1986) |

**Šta ICE Look ne menja.** Programi rade isto; menja se samo crtež. Podešavanja pristupačnosti (razmera, kontrast, smanjeno kretanje, čitač ekrana) imaju prednost nad temom. Programi iz Linux kutije dobijaju odgovarajuće GTK i Qt boje iz istog fajla, bez QL okvira.

**Za Neo BASIC.** Kad je ICE Look uključen, prozor za ispis Neo BASIC-a otvara se kao QL prozor (papir, mastilo i okvir), a `MODE 4` / `MODE 8` u programu prebacuje samo taj prozor na paletu ICE 4 ili ICE 8, ne ceo sto.

## SymbOS Look

**Zašto** (Vojin, 29. novembar 2026): pokaži SymbOS pored ICE Look-a. **SymbOS** koji je napisao Jörn Mika (Prodatron) je višezadaćni sistem sa radnom površinom za 8-bitne Z80 računare, prvo za Amstrad CPC (2006). Doneo je sto u stilu Windows-a 95 (meni Start, traka zadataka, prozori jedan preko drugog, ikone na stolu) na mašine sa 64 do 576 KB memorije i četiri do šesnaest boja. NBPOS od njega ne uči samo izgled nego i to koliko je mali i uredan njegov sloj radne površine.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| Y1 | **Sivi ispupčeni prozori** | Svetlosivi prozori sa svetlom ivicom od jednog piksela gore i levo i tamnom dole i desno, pa okviri i dugmad izgledaju ispupčeno; pritisnuto dugme izgleda udubljeno | SymbOS prozori (2006), po Windows-u 95 (1995) |
| Y2 | **Plava naslovna traka** | Tamnoplava naslovna traka sa belim tekstom za prozor u kom radiš, siva za ostale; kućice za smanjenje, uvećanje i zatvaranje desno | SymbOS (2006); Windows 95 (1995) |
| Y3 | **Dugme Start i traka zadataka** | Traka može da dobije klasičan oblik: dugme Start sa Dijanom levo, po jedno dugme za svaki otvoren prozor, sat i fioka desno. Dugme Start otvara Neo meni; ništa novo, samo je Traka ovako nacrtana | SymbOS traka zadataka i meni Start (2006); Windows 95 (1995) |
| Y4 | **Kompaktne, oštre ikone** | Male ikone (24 piksela na 1x) nacrtane po pikselskoj mreži sa malo boja, natpisi ispod njih; ceo sto staje na mali ekran | SymbOS ikone na stolu, 4 do 16 boja (2006) |
| Y5 | **Palete od četiri i šesnaest boja** | *SymbOS 4*: crna, bela, siva i plava za okvir, kao na CPC ekranu od 4 boje; *SymbOS 16* sa više boja za ikone; crtež prozora ostaje čitljiv u obe | SymbOS na Amstrad CPC režimu 1 (4 boje) i MSX2 (16 boja) (detalje treba proveriti) |
| Y6 | **Običan sitan font** | Mali, ujednačen bitmap font bez serifa za naslove i menije, sa srpskom latinicom i ćirilicom | Sistemski font SymbOS-a (2006) |

## Ideje iz SymbOS-a osim izgleda

Ovo ulazi u programe i delove koje NBPOS već ima; bez novog programa.

| # | Gde | Šta dobija | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| S1 | **Pločice (vidžeti) kao zasebni zadaci** | Svaka pločica na stolu (Sat, Merač, Kalkulator, Vreme) je mali zaseban zadatak, u svom sandboksu, koji sa stolom razgovara samo porukama („nacrtaj ovo”, „korisnik je kliknuo ovde”). Pločica koja se zaglavi ili padne pokreće se ponovo sama; sto je nikad ne čeka. Domar prikazuje pločice kao zadatke | SymbOS: programi i upravnik radne površine su odvojeni procesi koji razgovaraju porukama (Prodatron, 2006, detalje treba proveriti); i Exec poruke u AmigaOS-u (1985) |
| S2 | **Prozor opisan kao podaci** | Neo Kit program može stolu da preda opis svog prozora (kontrole, njihova mesta, tekstove) umesto da crta svaki piksel; sto ga crta u trenutnoj temi i vraća događaje kao poruke. Mali programi, prozori Neo BASIC-a i pločice ostaju sićušni, a svaka tema (ICE Look, SymbOS Look, Prvi Sto) važi za njih besplatno | SymbOS zapisi prozora i kontrola koje crta upravnik radne površine (2006, detalje treba proveriti); MUI (Amiga, 1993) |
| S3 | **Jedan interfejs za crtanje na bilo kom ekranu** | neo-gfx zadržava jedan mali interfejs za crtanje (pravougaonici, linije, tekst, slike) koji ne zavisi od grafičkog hardvera: isti sto na VGA, GOP, ramfb na ARM-u i GPU kompozitoru. Lite sto već tako radi na x86_64 i AArch64; sada je pravilo zapisano | SymbOS: isti sto na Amstrad CPC-u, MSX-u, PCW-u i Enterprise-u kroz jedan sloj za ekran (detalje treba proveriti) |
| S4 | **Malo je prednost** | Budžet memorije i brzine za sam sto: osnovni sto sa Dijanom, Trakom i tri pločice mora da se pokrene i ostane gladak na Raspberry Pi 5 sa 2 GB; Domar pokazuje koliko troši sam sto | SymbOS koji pokreće ceo višezadaćni sto u 128 KB (Amstrad CPC 6128, 2006) |

## Još šest izgleda: Ambient, Workbench, AmigaOS 4, Zlatni ormarić, GEOS i Spectrum (dodato 29. novembra 2026)

**Zašto** (Vojin, 29. novembar 2026): još izgleda iz sistema od kojih NBPOS uči, i „neka advanced Spectrum tema a la ZX128 SpectrumNEXT”. Svaki izgled je **jedan fajl teme** nad istim Neo Kit-om ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K7): programi se ne menjaju, menja se samo crtež. Sva grafika, ikone, fontovi i zvuci nacrtani su za Neo u duhu originala; nijedna originalna grafika, ROM font ni logo nije kopiran. Sve je **[lite]**.

Arkadni izgled se zove **Zlatni ormarić**, a ne „Neo Geo Look”: ime pripada SNK-u, a pored sistemskog „Neo” bi zbunjivalo. Zasluga ispod kaže odakle dolazi.

### Ambient Look

Sto MorphOS-a: sive metalne površine, zaobljeni prozori sa gradijentom, panel pri dnu.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| L1 | **Sive metalne površine** | Brušeni srebrnosivi okviri, blag uspravni gradijent u naslovnim trakama, aktivni prozor malo svetliji od ostalih | Ambient, radna površina MorphOS-a (MorphOS Team, početak 2000-ih; godinu treba proveriti) |
| L2 | **Zaobljeni prozori sa gradijentom** | Zaobljeni gornji uglovi (6 px), naslovna traka sa gradijentom, meka senka iz kompozitora; uz *Smanjeno kretanje* ili *Visok kontrast* senka i gradijent nestaju | Ukrasi prozora u MorphOS-u (MorphOS 2 i 3, od 2009; treba proveriti) |
| L3 | **Panel pri dnu** | Traka nacrtana kao panel u stilu Ambient-a: velike ikone programa, otvoreni prozori označeni ispod njih, sat i fioka na kraju. Ista Traka, samo drugi oblik | Ambient paneli (MorphOS, treba proveriti) |
| L4 | **Meke ikone na mirnoj pozadini** | Velike senčene ikone sa natpisima na blagom gradijentu stola; redovi u Ormaru Pro sa svetlim prugama | Ambient ikone i pozadina (MorphOS) |

### Workbench Look (sa AROS varijantom)

Klasičan Amiga sto: sivo i plavo, ravne zakošene ivice, font nalik Topaz-u, pozadina sa šarom.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| W1 | **Četiri boje, siva i plava** | Siva, crna, bela i plava za svaki okvir, uz izbor od 8 boja za ikone; plava pozadina može da postane tirkizna. Tačne originalne vrednosti treba proveriti; Neo-ove vrednosti prolaze proveru kontrasta | AmigaOS Workbench 2.0 (Commodore, 1990) i 3.1 (Commodore, 1994) |
| W2 | **Ravne zakošene ivice** | Tanke ispupčene ivice (svetle gore i levo, tamne dole i desno), četvrtasti uglovi, gedžet za zatvaranje levo, gedžeti za uvećanje i dubinu desno na naslovnoj traci | Prozori Workbench-a 2.0 i 3.x (Commodore, 1990 do 1994) |
| W3 | **Naslovna traka ekrana** | Jedna traka preko vrha sa imenom ekrana i slobodnom memorijom; izborno *Amiga meniji*: meniji se vide samo dok je desno dugme miša pritisnuto | Naslov ekrana Workbench-a i meniji na desno dugme (AmigaOS, od 1985) |
| W4 | **Font Neo Topaz** | Bitmap font od 8 piksela nacrtan za Neo u duhu Topaz-a, sa srpskom latinicom i ćirilicom; oštar na 2x i 3x na 1920 x 1080. Za naslove i Neo DOS | Topaz, ROM font Amige (Commodore, 1985) |
| W5 | **Pozadina sa šarom** | Mala ponovljena šara na stolu i u prozorima fioka, bira se u Podešavanjima kao u WBPattern podešavanjima; podrazumevano isključeno zbog mirnog stola | WBPattern podešavanja (AmigaOS 2.0, 1990) |
| W6 | **AROS varijanta** | Ista tema sa AROS-ovim bojama i pozadinom i gedžetima u stilu Zune-a, za one koji znaju otvoreni Amiga sto | AROS Research Operating System, Wanderer i Zune (otvoren kod, projekat od 1995) |

### AmigaOS 4 Look (Reaction)

Savremeni Amiga sto: ikone u punim bojama, providni prozori, Reaction gedžeti.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| R1 | **Ikone u punim bojama** | 24-bitne ikone sa alfa kanalom, blag sjaj kad su izabrane, četiri Neo veličine ikona ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K5) | Ikone AmigaOS 4 (Hyperion, od 2006; treba proveriti); GlowIcons (AmigaOS 3.5, 1999) |
| R2 | **Providni prozori** | Okviri prozora i meniji malo providni, sa senkama iz kompozitora; neaktivni prozori malo izblede. Isključeno uz *Smanjenu providnost* | Kompozicija u AmigaOS 4.1 (Hyperion, 2008) |
| R3 | **Reaction gedžeti** | Zaobljena dugmad sa gradijentom, kartice, liste sa naizmeničnim redovima; Neo Kit klase (K1) nacrtane ovako | ReAction (iz ClassAct-a, Amiga, 1990-e; deo AmigaOS 3.5, 1999, i AmigaOS 4) |
| R4 | **Dok** | Traka kao dok sa poddokovima (ikona doka otvara svoj mali dok) | AmiDock (AmigaOS 3.5, 1999, i AmigaOS 4) |

### Zlatni ormarić (arkadni izgled)

Sto arkadnog ormarića u crnoj i zlatnoj, dovoljno krupan za gejmped.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| G1 | **Crno i zlatno** | Duboka crna osnova, zlatni okviri i naslovi, beli tekst, crvena samo za upozorenja | Neo Geo MVS ormarić i AES konzola (SNK, 1990) |
| G2 | **Krupni elementi za gejmped** | Dugmad i razmaci 1,5 puta veći, zlatni prsten fokusa koji se pomera D-padom, A bira, B vraća, Start otvara Neo meni. Svaki Neo program može da se koristi gejmpedom u ovoj temi; ista navigacija kao u kauč režimu Arkadne dvorane (korak 295, [GAMES.sr.md](GAMES.sr.md)) | Izbor igre na Neo Geo MVS-u (SNK, 1990); Steam Big Picture (Valve, 2012) |
| G3 | **Ikone savršene do piksela** | Ikone nacrtane na mreži od 16 i 32 piksela i uvećane samo celim brojem (2x, 3x) sa oštrim pikselima, pa ostaju čiste na 1920 x 1080 | 16-bitna arkadna sprajt grafika (1990-e) |
| G4 | **Debeo font za naslove i liste za izbor igre** | Krupan debeo piksel font za naslove; liste sa pločicama omota, kao na ekranu za izbor igre | Izbor igre na Neo Geo MVS-u (SNK, 1990) |
| G5 | **Zvuk novčića** | Kratak zvuk ubačenog novčića kad se program pokrene i klik izbora, Neo-ovi; zadržava ih nivo Mirno | Arkadni ormarići (1980-e i 1990-e) |

### GEOS Look („retro lite”)

Najlakši izgled: mali prozori, crno-belo ili četiri boje, šare.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| O1 | **Crno-belo, ili četiri boje** | Jednobitna crno-bela osnova; izbor od 4 boje (crna, bela, svetlosiva, plava) | GEOS (Berkeley Softworks, Commodore 64, 1986) |
| O2 | **Mali prozori, tanki okviri** | Okviri od 1 piksela, naslovna traka sa prugama, sažeti meniji na vrhu sa sistemskim menijem levo | GEOS deskTop i programi (1986) |
| O3 | **Šare za popunu** | Pozadine i nedostupne stavke koriste šare iz male palete šara umesto sive | Paleta šara u geoPaint-u (Berkeley Softworks, 1986) |
| O4 | **Stranice fajlova** | Prikaz u Ormaru Pro: stranica ikona fajlova sa presavijenim uglom za sledeću stranicu, ikone diskova desno | Stranice fajlova u GEOS deskTop-u (1986) |
| O5 | **Lako namerno** | Bez senki, bez providnosti, bez animacija, najmanje precrtavanja: tema koja se predlaže na Raspberry Pi 5 sa 2 GB, u virtuelnoj mašini ili na starom PC-ju; drži budžet memorije stola (S4) sa rezervom | GEOS koji ceo sto vrti u 64 KB (Commodore 64, 1986) |
| O6 | **Sitan oštar font** | Mali bitmap sistemski font nacrtan za Neo u duhu GEOS-a, sa srpskom latinicom i ćirilicom | Sistemski font GEOS-a (1986) |

I GEOS za Apple II (1988) i za PC (GeoWorks Ensemble, 1990) pokazali su istu ideju: ceo sto na vrlo malom računaru.

### Spectrum Look (ZX Spectrum 128 i Spectrum Next)

Napredan Spectrum sto: crni ekran, 15 Spectrum boja, atributske ćelije 8 x 8, okvir ekrana kao ram, BRIGHT za ono što je važno.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| Z1 | **Petnaest boja** | Crna, plava, crvena, ljubičasta, zelena, cijan, žuta i bela, svaka obična i BRIGHT (crna je ista u oba: 15 boja), na crnom stolu | Paleta ZX Spectrum-a (Sinclair Research, 1982) |
| Z2 | **Atributske ćelije** | Sto se crta na mreži ćelija 8 x 8 (uvećano 2x do 4x na 1920 x 1080); svaka ćelija ima boju INK i PAPER, a prozori, ikone i tekst se poravnavaju sa mrežom: čist, kockast izgled. Neo BASIC-ove reči `INK`, `PAPER`, `BRIGHT`, `FLASH` i `BORDER` koriste ista imena ([NEO-BASIC.sr.md](NEO-BASIC.sr.md)) | Atributi Spectrum-a, 32 x 24 ćelije (1982) |
| Z3 | **Okvir ekrana kao ram** | Ram u boji oko celog ekrana, u boji koju izabereš ili koja prati aktivni prozor; izborno pruge učitavanja u ramu dok se veliki program pokreće (isključeno uz *Smanjeno kretanje*) | Spectrum `BORDER` i pruge pri učitavanju sa kasete (1982) |
| Z4 | **BRIGHT za naglasak** | Prozor u fokusu, podrazumevano dugme i izabrane stavke koriste BRIGHT verziju svoje boje; ništa drugo se ne ističe | Spectrum atribut BRIGHT (1982) |
| Z5 | **FLASH, štedljivo** | Samo važno obaveštenje sme polako da zameni mastilo i papir; nikad uz *Smanjeno kretanje* | Spectrum atribut FLASH (1982) |
| Z6 | **Meni 128** | Neo meni nacrtan kao početni meni Spectrum-a 128: crna naslovna traka sa četiri dugine pruge (crvena, žuta, zelena, cijan) na desnom kraju, bela lista i cijan traka za izabrani red | Početni meni ZX Spectrum-a 128 (Sinclair Research, 1985 u Španiji, 1986 u Britaniji); +2 (Amstrad, 1986) |
| Z7 | **Next režim** | Napredna varijanta: slike i ikone u paleti od 256 ili 512 boja dok okviri ostaju u atributskom stilu, pokazivač kao sprajt, tekstualni režim od 80 kolona za Neo DOS i Neo BASIC | ZX Spectrum Next (SpecNext, Kickstarter 2017, isporuka 2020): Layer 2, sprajtovi, tilemap, NextZXOS pregledač; Timex TS2068 visoka rezolucija (1983) |
| Z8 | **Font Neo Spectrum** | Bitmap font 8 x 8 nacrtan za Neo u duhu ROM fonta Spectrum-a, sa srpskom latinicom i ćirilicom | Skup znakova u ROM-u ZX Spectrum-a (1982) |
| Z9 | **Sudar atributa** (uskršnje jaje) | Skriveno u Skrivenoj škrinji ([EASTER-EGGS.sr.md](EASTER-EGGS.sr.md)): `CLASH` u Neo DOS-u čini da pokazivač i prozori koji se pomeraju preuzmu boje ćelija preko kojih prelaze, kao u starim Spectrum igrama; bilo koji taster ga gasi, nikad nije uključeno samo od sebe | Attribute clash na ZX Spectrum-u (od 1982) |

### Šta ovih šest izgleda ne menja

Ista pravila kao za ICE Look: programi rade isto, podešavanja pristupačnosti (razmera, kontrast, smanjeno kretanje i providnost, čitač ekrana) imaju prednost nad svakom temom, svaka paleta prolazi proveru kontrasta u fajlu teme, a programi iz Linux kutije dobijaju odgovarajuće GTK i Qt boje iz istog fajla. Svih šest može da se kombinuje sa bilo kojom zvučnom temom.

## Pokazivač (dodato 29. novembra 2026)

Pokazivač je deo svakog fajla teme, pa izgled donosi svoj pokazivač, ali neka pravila važe u svakoj temi:

| | Šta |
| --- | --- |
| **Podrazumevano** | Bela strelica sa **crnom ivicom**, vidljiva na svetloj, tamnoj i šarenoj pozadini podjednako |
| **Varijanta za pristupačnost** | Crna strelica sa **belom ivicom**; i u visokom kontrastu i velikom profilu |
| **Veličina** | **1x, 2x i 3x** u Podešavanja › Pokazivač i sa Neo+Shift+P; crta se iz vektora, pa je oštar u svakoj veličini, i na HiDPI ekranima; veliki profil počinje od 2x |
| **Nađi ga** | Izborno *protresi da nađeš*: brzo protresanje na trenutak uveća pokazivač |
| **Po temi** | Workbench i AROS (crveno-bela strelica u Amiga stilu, Neo-ov sopstveni crtež), ICE (QL pokazivač), Spectrum (blok kursor sa BRIGHT), GEOS (1-bitna strelica), Prvi Sto (klasična crna strelica), Zlatni ormarić (zlatna strelica); svaki pokazivač teme zadržava ivicu koja se ističe na pozadini |
| **Zauzet i drugi oblici** | Čekaj, tekst, pomeri, promeni veličinu, veza i zabranjeno u svakoj temi; pokazivač zauzetosti pokazuje Dijaninu lopticu samo u Neo izgledima |
| **Uređivač pokazivača** | Mali uređivač u Podešavanjima: nacrtaj svoj pokazivač u nekoliko boja i sačuvaj ga u svoj fajl teme |

Podešavanja pristupačnosti imaju prednost nad svakom temom: ako je korisnik izabrao veliki ili obrnuti pokazivač, tema ne može da ga smanji ni da mu skine ivicu.

Inspirisano sa: Amigin uređivač pokazivača u Preferences (Workbench 1.0, Commodore, 1985; hardverski sprajt širok 16 piksela u tri boje plus providna; ime „PointerX” iz zahteva je za proveru), veličina kursora u Mac OS X (Universal Access, Mac OS X 10.4, 2005) i protresi da nađeš (OS X 10.11 El Capitan, 2015). Koraci kodiranja 370 i 371, oko 2 čovek-meseca ([FEATURES.sr.md](FEATURES.sr.md)).

## Demo i video

**Demo sada:** [neo-teme.html](html/sr/demo/neo-teme.html) pokazuje oba izgleda jedan pored drugog: ICE sto sa prozorom Neo BASIC-a (prekidač ICE 4, ICE 8 i ICE visoke boje; Uspavaj i Esc rade) i SymbOS sto sa menijem Start, trakom zadataka i pločicom koja sa stolom razgovara porukama. Nacrtan je u pregledaču kao Neo-ov sopstveni crtež, ne QL ili SymbOS crtež. Video se pravi kad se kodira korak 267.

**Planirano za još šest izgleda:** isti demo dobija šest kartica (Ambient, Workbench sa AROS-om, AmigaOS 4, Zlatni ormarić sa tasterima gejmpeda, GEOS, Spectrum sa menijem 128, BRIGHT i jajetom `CLASH`), a video ih pokazuje jedan za drugim; oba se prave uz korak 309, na prekretnici.

Takođe planirano zajedno sa demoom za Neo BASIC ([NEO-BASIC.sr.md](NEO-BASIC.sr.md)): strana demoa je nacrtana u ICE Look-u i ima prekidač između ICE 4, ICE 8 i ICE visokih boja. Pravi se kad se kodira korak 267.

## Koraci kodiranja i procena

| Korak | Posao |
| --- | --- |
| 267 | ICE Look i SymbOS Look. ICE: četiri ključa boja u fajlu teme, tri palete sa proverom kontrasta, rasteri, četvrtasti prozori i gedžeti i slobodne stavke u QL stilu u neo-gfx i Neo Kit-u, raspored ICE stola, font Neo QL, pokazivač i zvuci, izborni QL tasteri. SymbOS: ispupčeni sivi okviri, klasičan oblik Trake sa Start, kompaktne ikone, dve palete, sitan font. Treba mu koraci 222 do 224 (klase gedžeta u Neo Kit-u i fajl teme) |
| 269 | Pločice kao zasebni zadaci sa porukama (S1), prozori opisani kao podaci (S2), zapisan interfejs za crtanje (S3), budžet memorije stola u Domaru (S4) |
| 304 | Ambient Look i AmigaOS 4 Look: gradijenti, zaobljeni uglovi, providnost i senke u kompozitoru (sa proverama *Smanjeno kretanje* i *Smanjena providnost*), oblici Trake kao panel i dok, skup 24-bitnih ikona, Neo Kit gedžeti u Reaction stilu |
| 305 | Workbench Look sa AROS varijantom: palete od 4 i 8 boja, zakošene ivice i gedžeti, naslovna traka ekrana i izborni meniji na desno dugme, font Neo Topaz, pozadine sa šarom |
| 306 | Zlatni ormarić: crno-zlatna paleta, navigacija fokusa gejmpedom za svaki Neo Kit program (zajedno sa kauč režimom Arkadne dvorane, korak 295), piksel ikone uvećane celim brojem, font za naslove, zvuk novčića |
| 307 | GEOS Look: jednobitna paleta i paleta od 4 boje, šare za popunu, prikaz po stranicama u Ormaru Pro, sitan font, lak put crtanja (bez efekata kompozitora) sa testom memorije na Raspberry Pi 5 sa 2 GB |
| 308 | Spectrum Look: crtač atributskih ćelija u neo-gfx (mastilo, papir, BRIGHT, FLASH po ćeliji 8 x 8), paleta od 15 boja, ram i pruge učitavanja, meni 128, font Neo Spectrum, Next režim, uskršnje jaje `CLASH` |
| 309 | Birač tema u Podešavanjima sa živim pregledom svakog izgleda, strane pomoći, demo (šest izgleda dodato u demo tema) i video na sledećoj prekretnici |

Oko **2,5 čovek-meseca**: ICE Look 0,5 i SymbOS Look 0,5 povrh fajla teme (fontovi su najveći deo), i 1,5 za korak 269.

Još šest izgleda, koraci 304 do 309: oko **5 čovek-meseci** (Ambient i AmigaOS 4 1,5, zbog efekata kompozitora i ikona; Workbench 0,5; Zlatni ormarić 1, najviše navigacija gejmpedom; GEOS 0,5; Spectrum 1; birač, pomoć i demo 0,5). Treba im koraci 222 do 224 (Neo Kit i fajl teme). Bez novih programa.

Vidi i [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md), [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md).
