# Teme: jedan fajl teme, mnogo izgleda: ICE, SymbOS, Ambient, Workbench, AmigaOS 4, Zlatni ormarić, GEOS, Spectrum te Windows, Linux i Atari izgledi i tri konzolna izgleda

[English](THEMES.md) · **Srpski** · Plan, 29. novembar 2026.

Svaki izgled NBPOS-a je **jedan fajl teme** (JSON) koji odjednom postavlja boje, fontove, oblike gedžeta, razmake i zvukove za svaki Neo program, a koliko dozvole i za programe iz Linux kutije ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K7, korak 224). Tema je fajl koji možeš da podeliš. Sve je **[1.0]**: samo softver, na običnim x86_64 i ARM računarima.

## Teme

**Pravilo (vlasnik, 26. decembar 2026): svaka tema ima svoj set ikona.** Izgled bez seta ikona nije završen; dok ručni set ne stigne, set se izvodi iz fajla teme. Vidi [ICON-SETS.sr.md](ICON-SETS.sr.md).

| Tema | Kako izgleda | Inspirisano sa (platforma, godina) | Gde je planirana |
| --- | --- | --- | --- |
| **Neo Srebro** (podrazumevana) | Mirni srebrnosivi prozori, Neo ikone sa jednom osnovnom paletom od 16 boja | Klasični Mac OS Platinum (Mac OS 8, 1997); MagicWB (Amiga, 1993) | [FEATURES.sr.md](FEATURES.sr.md), [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K5 |
| **Prvi Sto** | Naslovne trake sa prugama, kućice za zatvaranje i uvećanje, klasični meniji | Lisa Office System (Apple, 1983), System 7 (Apple, 1991) | [CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md) C1 |
| **Kristal** | Staklasta, svetla, za stil Kristal; domaćin je Dijana. Inspirisano sa: Crystal (AmigaOS 4 skin) © Nikola Tomić (DJ Nick), Deetronic Design Studio, 2012-2013, samo uz njegovu licencu | Neo-ova | [FEATURES.sr.md](FEATURES.sr.md), [RESIDENTS.sr.md](RESIDENTS.sr.md) |
| **Visok kontrast** (svetla i tamna) | Jak kontrast, palete bezbedne za daltoniste, i u Neo DOS-u i na ekranima pri pokretanju | Smernice pristupačnosti (WCAG 2.0, 2008) | [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md) |
| **ICE Look** (novo) | Sto Sinclair QL-a: boje papira i mastila, četvrtasti QL prozori sa okvirom u boji, gedžeti na gornjoj traci za pomeranje, veličinu i uspavljivanje, bitmap font u QL stilu | QL ICE (Eidersoft, Sinclair QL, 1985); QJump Pointer Environment (Tony Tebby, Sinclair QL, od 1986); Window Manager 2 u visokim bojama (Marcel Kilgus, SMSQ/E, 2000-te, treba proveriti) | Ova strana |
| **SymbOS Look** (novo) | Kompaktan 8-bitni pogled na sto Windows-a 95: sivi ispupčeni prozori, plava naslovna traka, dugme Start i traka zadataka, sitne oštre ikone | SymbOS (Jörn „Prodatron” Mika, Amstrad CPC, od 2006; kasnije MSX, Amstrad PCW i Enterprise, godine treba proveriti), koji je i sam uzeo izgled Windows-a 95 (Microsoft, 1995) | Ova strana |
| **Ambient Look** (novo) | MorphOS: sive metalne površine, zaobljeni prozori sa gradijentom, panel pri dnu | Ambient (MorphOS Team, MorphOS, početak 2000-ih; godinu treba proveriti) | Ova strana |
| **Workbench Look** (novo, sa AROS varijantom) | Klasičan Amiga sto: sivo i plavo, ravne zakošene ivice, font nalik Topaz-u, pozadina sa šarom | AmigaOS Workbench 3.1 (Commodore, 1994); AROS (otvoren kod, od 1995) | Ova strana |
| **AmigaOS 4 Look** (novo, Reaction) | Savremeni Workbench: 24-bitne ikone, providni prozori, Reaction gedžeti, dok | AmigaOS 4.1 (Hyperion, 2008) | Ova strana |
| **Zlatni ormarić** (novo) | Crno-zlatni arkadni ormarić, ikone savršene do piksela, krupniji elementi za gejmped | Neo Geo MVS i AES (SNK, 1990) | Ova strana |
| **GEOS Look** (novo, „retro lako”) | Mali prozori, crno-belo ili četiri boje, šare za popunu, najlakši izgled | GEOS (Berkeley Softworks, Commodore 64, 1986) | Ova strana |
| **Spectrum Look** (novo) | Crni ekran, 15 Spectrum boja, atributske ćelije 8 x 8, okvir ekrana kao ram, BRIGHT za naglasak, Next režim | ZX Spectrum 128 (Sinclair Research, 1985/1986); ZX Spectrum Next (2017 do 2020) | Ova strana |
| **Siva kancelarija** (novo, po Windows NT 4.0 i 2000) | Sive 3D zakošene ivice, kompaktan prozor, plava naslovna traka, klasičan meni u jednoj koloni u stilu Start menija; bez sjaja | Windows NT 4.0 (Microsoft, 1996); Windows 2000 (Microsoft, 2000) | Ova strana |
| **Staklo** (novo, po Windows Vista i 7) | Naslovne trake od mat stakla (izborno), zaobljeni uglovi, dubina i meke senke, pregled prozora na Traci | Windows Vista Aero (Microsoft, 2007); Windows 7 (Microsoft, 2009) | Ova strana |
| **Retro prozor** (novo, niži prioritet) | Ravno sivo, 16 VGA boja, grupe programa; varijanta 95/ME | Windows 3.1 (Microsoft, 1992); Windows 95 (Microsoft, 1995); Windows ME (Microsoft, 2000) | Ova strana |
| **Čisto sivo** (novo, po MATE-u) | Kompaktno sivo sa mekim zelenkasto-sivim izborom, panel gore i panel dole | GNOME 2 (2002) sa Clearlooks-om (2005); MATE Desktop (od 2011) | Ova strana |
| **Meki dok** (novo, po Zorin OS-u i Ubuntu-u) | Moderno i blago: zaobljeni uglovi, dok pri dnu, birač rasporeda | Zorin OS (Zorin Group, od 2009); Ubuntu sa GNOME-om i Ubuntu Dock-om (Canonical, 2017) | Ova strana |
| **Inje** (novo, po Deepin-u) | Paneli od zamućenog stakla, pokretač preko celog ekrana, dok sa dva režima, glatke animacije | Deepin Desktop Environment (Deepin, DDE od oko 2011, izgled iz 2015; treba proveriti) | Ova strana |
| **GEM Look** (novo, Atari TOS) | Sivi ili zeleni sto, crno-beli GEM prozori, ravne ivice, meniji koji se spuste kad ih pokazivač dotakne | Atari TOS 1.x i 2.x sa GEM-om (Atari Corp. i Digital Research, 1985 do 1993) | Ova strana |
| **MiNT Look** (novo) | Moderniji TOS: 3D objekti, ikone u boji, blago zaobljeno, iconify | FreeMiNT sa N.AES i XaAES (od 1998; treba proveriti); AES 4.1 (Atari Falcon, 1992 do 1993) | Ova strana |
| **Štamparski sto** (novo, DTP) | Čista bela strana na sivoj podlozi, lenjiri, precizni paneli alata, bez ukrasa | Calamus (Ditek i DMC, Atari ST, 1987) | Ova strana |
| **Lila kontroler** (novo, konzolni izgled) | Meka lila i svetlosiva, okrugla dugmad u četiri boje kontrolera (crvena, žuta, plava, zelena), ramena tastera menjaju kartice | Super Famicom i Super Nintendo (Nintendo, 1990. i 1991) | Ova strana |
| **Turbo crna** (novo, konzolni izgled, dva režima) | Crno sa oštrim uglovima; režim *8 bita* sa crvenim akcentom i finom mrežom, režim *16 bita* sa plavim akcentom i hromiranim naslovnim trakama | Sega Master System (Sega, Mark III 1985, Master System 1986); Sega Mega Drive / Genesis (Sega, 1988. i 1989) | Ova strana |
| **Noćna mačka** (novo, konzolni izgled) | Crno sa crveno-narandžastim akcentima i ljubičastom varijantom, teške ivice, grub rani „64-bitni” osećaj, maska tastature za prečice | Atari Jaguar (Atari Corp., 1993) | Ova strana |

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
| Q12 | **RESET** (rano, korak 149) | Stavka RESET u ICE traci stola: isto pitanje Restart, Ugasi, Otkaži kao u koraku 138, nacrtano kao QL prozor sa informacijom; tasteri Ctrl+Win+Neo, Ctrl+Alt+Del, Ctrl+Win+Esc kao u svakom izgledu; izborni početni ekran *F1 Sto · F2 Neo DOS* posle restarta, podrazumevano isključen. ICE Look dolazi rano kroz izbor izgleda iz koraka 148 ([ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)) | Sinclair QL dugme za reset i pitanje F1/F2 pri paljenju (1984) |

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
| S3 | **Jedan interfejs za crtanje na bilo kom ekranu** | neo-gfx zadržava jedan mali interfejs za crtanje (pravougaonici, linije, tekst, slike) koji ne zavisi od grafičkog hardvera: isti sto na VGA, GOP, ramfb na ARM-u i GPU kompozitoru. NBPOS sto već tako radi na x86_64 i AArch64; sada je pravilo zapisano | SymbOS: isti sto na Amstrad CPC-u, MSX-u, PCW-u i Enterprise-u kroz jedan sloj za ekran (detalje treba proveriti) |
| S4 | **Malo je prednost** | Budžet memorije i brzine za sam sto: osnovni sto sa Dijanom, Trakom i tri pločice mora da se pokrene i ostane gladak na Raspberry Pi 5 sa 2 GB; Domar pokazuje koliko troši sam sto | SymbOS koji pokreće ceo višezadaćni sto u 128 KB (Amstrad CPC 6128, 2006) |

## Još šest izgleda: Ambient, Workbench, AmigaOS 4, Zlatni ormarić, GEOS i Spectrum (dodato 29. novembra 2026)

**Zašto** (Vojin, 29. novembar 2026): još izgleda iz sistema od kojih NBPOS uči, i „neka advanced Spectrum tema a la ZX128 SpectrumNEXT”. Svaki izgled je **jedan fajl teme** nad istim Neo Kit-om ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K7): programi se ne menjaju, menja se samo crtež. Sva grafika, ikone, fontovi i zvuci nacrtani su za Neo u duhu originala; nijedna originalna grafika, ROM font ni logo nije kopiran. Sve je **[1.0]**.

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

### GEOS Look („retro lako”)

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

## Još devet izgleda: Windows, Linux i Atari TOS (dodato 29. novembra 2026)

**Zašto** (Vojin, 29. novembar 2026): „tema za hc Windows korisnike: WinNT/2000, Windows Vista ili neki element sedmice; Win 3.x do ME su manje lepi, ali razmotriti. Mislim da je default look lep za Linux korisnike, ali razmisliti o MATE, Zorin i Deepin temama i GUI elementima.” Uz njih idu Atari TOS i FreeMiNT izgledi i DTP izgled u duhu Calamus-a. Svaki izgled je **jedan fajl teme** nad istim Neo Kit-om ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K7); programi se ne menjaju. Sav crtež, ikone, fontovi i zvuci su nacrtani za Neo u duhu originala; nijedan originalni crtež, font, zvuk ili logo se ne kopira. Sve ovde je **[1.0]**.

**Imena:** Windows izgledi dobijaju Neo imena (*Siva kancelarija*, *Staklo*, *Retro prozor*), jer su Windows, Luna i Aero Microsoft-ova imena i nagoveštavala bi Microsoft softver; isto važi za *Čisto sivo*, *Meki dok*, *Inje* i *Štamparski sto*. Zasluge kažu odakle je svaki. **Ispravka:** Luna je bio izgled Windows XP-a (2001); Windows NT 4.0 i 2000 su koristili klasičan sivi izgled, pa ga *Siva kancelarija* prati, ravno i bez sjaja.

### Siva kancelarija (po Windows NT 4.0 i 2000)

**U ISO-u od koraka 145 (3. decembar 2026), mali pregled:** boje, izdignute 3D ivice i teget naslovna traka (N1, N2); `SETENV look office`, Win+L ili dugme izgleda. Slika: [look-grey-office.png](img/look-grey-office.png).

Za one koji dolaze sa NT-a i 2000-ke i žele trezven, brz, kompaktan sto.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| N1 | **Sive 3D ivice** | Ispupčene i udubljene ivice od dva piksela, srebrnosivo lice, četvrtasti uglovi, bez sjaja i senki | Windows NT 4.0 (Microsoft, 1996) |
| N2 | **Plava naslovna traka** | Tamnoplava traka (NT 4.0) ili prelaz od tamnoplave do svetloplave (2000); neaktivni prozori sivi; dugmad za smanjenje, uvećanje i zatvaranje desno | Windows NT 4.0 (1996) i Windows 2000 (2000), Microsoft |
| N3 | **Kompaktni prozori** | Zbijen razmak, male ikone od 16 piksela u listama, statusna traka na dnu Ormara Pro, prikaz detalja sa kolonama kao podrazumevan | Windows 2000 Explorer (Microsoft, 2000) |
| N4 | **Klasičan meni u jednoj koloni** | Neo meni kao jedna kolona sa uspravnom trakom levo i podmenijima koji se otvaraju u stranu; Win taster ga otvara, strelice pomeraju | Start meni Windows NT 4.0 i 2000 (Microsoft, 1996 i 2000) |
| N5 | **Tastatura svuda** | Podvučena slova za pristup u svakom meniju i dugmetu (Alt ih pokazuje), redosled Tab u svakom Neo Kit dijalogu; Domar se u ovoj temi otvara sa Ctrl+Shift+Esc | Rad tastaturom u Windows NT i 2000, Task Manager (Microsoft, 1996) |

### Staklo (po Windows Vista i 7)

Samo vizuelni elementi, ne ceo Aero sistem: nema posebnog upravljača prozorima, nema Flip 3D.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| V1 | **Mat staklo, izborno** | Naslovne trake i Traka zamute i oboje ono što je iza njih; podrazumevano isključeno na Raspberry Pi 5 i uz *Smanjenu providnost* (tada puna boja) | Windows Vista Aero Glass (Microsoft, 2007) |
| V2 | **Zaobljeni uglovi i dubina** | Zaobljeni gornji uglovi, meka senka oko aktivnog prozora, jača dok se prozor pomera | Windows Vista i 7 (Microsoft, 2007 i 2009) |
| V3 | **Dugmad koja zasijaju** | Smanji, uvećaj i zatvori blago zasijaju pod pokazivačem; zatvori postane crveno | Windows 7 (Microsoft, 2009) |
| V4 | **Pregled na Traci** | Kad pokazivač stoji nad programom na Traci, pokažu se mali živi pregledi njegovih prozora; jedan klik vodi tamo | Sličice na traci zadataka i Aero Peek u Windows 7 (Microsoft, 2009) |

### Retro prozor (po Windows 3.1, 95 i ME; niži prioritet)

Za ljubitelje „retro Windows-a”. Oblik stola iz 95-ice već postoji u SymbOS Look-u, pa ovaj izgled deli njegove okvire i dodaje stranu 3.1.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| H1 | **Šesnaest boja** | 16 VGA boja, ravna siva lica, tanki crni okviri, tirkizni sto | Windows 3.1 (Microsoft, 1992) |
| H2 | **Grupe programa** | Prikaz u Pločicama: grupe programa kao mali prozori sa ikonama, kao Program Manager; Traka može da se sakrije | Program Manager (Windows 3.x, Microsoft, 1990 do 1992) |
| H3 | **Varijanta 95 i ME** | Ista tema sa Start dugmetom i trakom zadataka, deli okvire sa SymbOS Look-om | Windows 95 (Microsoft, 1995), Windows ME (Microsoft, 2000) |

### Čisto sivo (po MATE-u i GNOME 2)

**U ISO-u od koraka 145 (3. decembar 2026), mali pregled:** boje i zeleno-siva oznaka izbora (E1); `SETENV look mate`, Win+L ili dugme izgleda. Slika: [look-clear-grey.png](img/look-clear-grey.png).

Poznato korisnicima Linux desktopa: kompaktno, mirno, sivo sa zelenkasto-sivim dodirom.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| E1 | **Kontrole u stilu Clearlooks-a** | Svetlosiva lica, meki prelazi na dugmadima, zelenkasto-sivi ili plavkasto-sivi izbor, zbijen razmak | Clearlooks (GTK tema, podrazumevana u GNOME 2.12, 2005) |
| E2 | **Dva panela** | Traka može da se podeli: meniji, mesta i sat gore, lista prozora i radni prostori dole | Paneli GNOME 2 (2002) i MATE-a (od 2011) |
| E3 | **Tri menija** | Neo meni podeljen na *Programi*, *Mesta* i *Sistem*, kao na klasičnom Linux stolu | Meniji Applications, Places, System u GNOME 2 (2002); MATE (2011) |
| E4 | **Linux programi se uklapaju** | GTK i Qt teme napravljene iz fajla teme (K7) izgledaju skoro isto, pa se programi iz Linux kutije ovde najbolje uklapaju | MATE Desktop (od 2011) |

### Meki dok (po Zorin OS-u i Ubuntu-u)

Moderno, blago, prijatno: ono što mnogi novi Linux korisnici već znaju.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| U1 | **Meko i zaobljeno** | Zaobljeni uglovi (8 do 12 px), meki pastelni akcenti, svetla i tamna varijanta jednim prekidačem | Zorin OS (Zorin Group, od 2009) |
| U2 | **Dok pri dnu** | Traka kao centriran dok pri dnu, ili levo kao u Ubuntu-u; pokrenuti programi označeni tačkama | Ubuntu Dock (Canonical, 2017); traka Zorin OS-a |
| U3 | **Birač rasporeda** | U Podešavanjima jedan klik bira raspored Trake: klasična traka, dok dole, dok levo ili dva panela (E2); menja se samo oblik | Zorin Appearance rasporedi (Zorin OS, od oko 2017; treba proveriti) |
| U4 | **Prijatan prvi utisak** | Velike jasne ikone, mirna pozadina, širok razmak za dodir | Zorin OS i Ubuntu (od 2009 i 2017) |

### Inje (po Deepin-u)

Animiran, staklen, moderan sto.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| D1 | **Paneli od zamućenog stakla** | Traka, meniji i bočni paneli zamute ono što je iza njih, sa svetlom ili tamnom nijansom | Deepin Desktop Environment (Deepin, izgled iz 2015; treba proveriti) |
| D2 | **Pokretač preko celog ekrana** | Neo meni može da se otvori preko celog ekrana kao mreža programa po grupama, sa pretragom gore | Deepin pokretač (DDE, od 2015) |
| D3 | **Dok sa dva režima** | *Moderno*: centriran dok sa velikim ikonama; *Efikasno*: traka preko cele širine; menja se iz menija Trake | Deepin dok, režimi fashion i efficient (DDE, od 2015; treba proveriti) |
| D4 | **Bočni kontrolni panel** | Brza podešavanja izlaze sa desne ivice; puna Podešavanja su na jedan klik | Deepin Control Center (DDE, od 2015) |
| D5 | **Glatke animacije** | Prozori i paneli se otvaraju i zatvaraju kratkim animacijama; sve isključeno uz *Smanjeno kretanje* i na lakom putu (O5) | Deepin (DDE) |

### GEM Look (po Atari TOS-u)

Sto Atari ST-a: jednostavan, crno-beo, četvrtast.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| A1 | **Sivi ili zeleni sto** | Sivi sto sa šarom (kao u monohromnoj visokoj rezoluciji) ili zeleni sto (kao u boji), na njemu ikone diskova i kante | Atari TOS 1.0 desktop (Atari Corp., 1985) |
| A2 | **Crno-beli GEM prozori** | Crni okviri od 1 piksela, naslovna traka sa šarom, dugme za zatvaranje gore levo, za uvećanje gore desno, za veličinu dole desno, strelice i klizači | GEM AES prozori (Digital Research, 1985) na TOS-u |
| A3 | **Meniji koji se sami spuste** | Meni se otvori kad pokazivač dotakne njegov naslov, bez klika (izborno, podrazumevano isključeno) | GEM padajući meniji (Digital Research, 1985) |
| A4 | **Font Neo GEM** | Sistemski bitmap font 8 x 16 nacrtan za Neo u duhu TOS fonta, sa srpskom latinicom i ćirilicom | Sistemski font Atari TOS-a (1985) |
| A5 | **Dodiri TOS-a 2** | Novije opcije stola: ikone slobodno na stolu, tamnije sivo 3D dugme | TOS 2.06 (Atari Corp., 1991) |

### MiNT Look (po FreeMiNT-u i N.AES-u)

Malo moderniji TOS, za one koji znaju višeprocesni Atari sto.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| F1 | **3D objekti i ikone u boji** | Ispupčena 3D dugmad i ikone u boji, kako ih je doneo AES 4; blago zaobljeni uglovi (2 do 3 px) | AES 4.1 (Atari, TOS 4 na Falcon-u, 1992 do 1993) |
| F2 | **Iconify** | Dodatno dugme na naslovnoj traci smanji prozor u malu ikonu na stolu; klik ga vraća | AES 4.1 iconify (1993); MultiTOS (Atari, 1993) |
| F3 | **Teme prozora modernog AES-a** | Mirni sivi okviri, izbor stila naslovne trake, lista prozora iz trake menija | N.AES (Woller Systeme, sredina 1990-ih; treba proveriti); XaAES (otvoren kod, treba proveriti); FreeMiNT (od MiNT-a Erica Smitha, 1990; FreeMiNT od 1998, treba proveriti) |

### Štamparski sto (po Calamus-u, za DTP)

Za one koji prelamaju strane: čist, minimalistički, precizan radni prostor.

| # | Deo teme | Šta radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| P1 | **Bela strana na sivoj podlozi** | Dokumenti su bele strane na svetlosivoj podlozi; bez pozadinske slike, bez šarenih okvira | Calamus (Ditek i DMC, Atari ST, 1987) |
| P2 | **Precizni paneli alata** | Paneli alata usidreni sa strane, polja za brojeve u mm, pt i ciceru, male tačne ikone | Calamus i Calamus SL (Atari ST, 1987 i 1990-e; treba proveriti) |
| P3 | **Lenjiri i vođice** | Lenjiri, vođice i mreža osnovnih linija u prikazu strane u Peru i u NeoPhoto-u, tankim mirnim linijama | Calamus (1987); Atari ST kao DTP mašina (kraj 1980-ih) |
| P4 | **Boja ostaje verna** | Sama tema je neutralno siva i bela, pa nikad ne boji ono što vidiš na slici ili strani | DTP praksa (od 1980-ih) |

### Ideje za podrazumevani izgled (predlog, nije odlučeno)

Podrazumevano **Neo Srebro** ostaje kakvo jeste; Linux korisnicima se dopada. Iz ovih izgleda, tri elementa bi mogla da se ponude i u Neo Srebru, svaki kao opcija u Podešavanjima: **birač rasporeda** (U3), **dva panela** (E2) i **režimi doka** (D3). Odluka je na Vojinu.

### Šta ovih devet izgleda ne menja

Ista pravila kao za ostale teme: programi rade isto, podešavanja pristupačnosti (veličina, kontrast, smanjeno kretanje i providnost, čitač ekrana) su jača od svake teme, svaka paleta prolazi proveru kontrasta u fajlu teme, a programi iz Linux kutije dobijaju odgovarajuće GTK i Qt boje iz istog fajla.

## Tri konzolna izgleda: Lila kontroler, Turbo crna i Noćna mačka (dodato 29. novembra 2026)

**Zašto** (Vojin, 29. novembar 2026): „Ima li smisla da radimo NeoGeo, Atari Jaguar, SEGA Master System-Genesis, SNES teme. Playstation dirao ne bih jer je živ, kao i veoma zaštitnička kompanija.” Neo Geo već ima svoj izgled, **Zlatni ormarić** (G1 do G5 gore, korak 306). Ovde slede još tri. Svaki je **jedan fajl teme** nad istim Neo Kit-om ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K7); programi se ne menjaju. Sve ovde je **[1.0]**.

Sva tri prate pravilo **Poštovanje konzolnih brendova** ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md)): uzimamo samo paletu, raspored i osećaj, svakom izgledu dajemo Neo ime i ne koristimo logotipe, fontove, zvuke ni zaštićena imena proizvođača konzola. Imena konzola stoje samo u zaslugama „Inspirisano”. **PlayStation izgled se ne pravi** (Vojin, 29. novembar 2026): brend je živ, a vlasnik ga strogo štiti.

Iste konzole dobijaju i **skin za Arkadnu salu**, koji se bira odvojeno od teme sistema, a ceo sistem uči da prepoznaje konzolne igre ([GAMES.sr.md](GAMES.sr.md), *Konzolni skinovi za Arkadnu salu* i *Konzole u celom sistemu*).

**Mali pregled** tri izgleda i skinova Sale: [konzolni-izgledi.svg](img/konzolni-izgledi.svg). Kartice u demou i video dolaze kasnije, na prekretnici.

### Lila kontroler (po Super Nintendu)

Mek, prijateljski sto u bojama 16-bitne Nintendo konzole i njenog kontrolera.

| # | Deo teme | Šta radi | Inspirisano (platforma, godina) |
| --- | --- | --- | --- |
| L1 | **Lila i svetlosiva** | Svetlosivi prozori, meke lila naslovne trake i izbor, tamnosiv tekst; tamna varijanta sa dubokom ljubičastom | Konzola Super Nintendo i njen američki kontroler (Nintendo, 1991); Super Famicom (Nintendo, 1990) |
| L2 | **Četiri okrugla dugmeta u boji** | Dugmad u dijalozima su okrugla: potvrda zelena, otkaži crvena, ostali izbori žuta i plava. Svako uvek ima svoj tekst, pa boja nikad nije jedini znak, a paleta za daltoniste menja nijanse | Četiri dugmeta na kontroleru Super Famicoma i evropskog SNES-a (Nintendo, 1990. i 1992) |
| L3 | **Ramena tastera menjaju kartice** | L i R na gejmpedu (Ctrl+PageUp i Ctrl+PageDown na tastaturi) prelaze između kartica, strana i ekrana u svakom Neo Kit programu | Ramena tastera SNES kontrolera (Nintendo, 1990) |
| L4 | **Nagnut pod kao pozadina** (izborno) | Pozadina može da leži kao pod u perspektivi i da se polako okreće. Isključeno uz *Smanjeno kretanje* i podrazumevano isključeno na Raspberry Pi 5 | Grafika Mode 7 (Super Famicom, 1990) |
| L5 | **Meki 16-bitni zvuci** | Kratki zvuci u stilu 16-bitnog semplera, snimljeni za Neo; utišava ih nivo Mira | Zvuk 16-bitnih konzola (rane 1990-e) |

### Turbo crna (po Sega Master System-u i Mega Drive / Genesis-u; jedna tema, dva režima)

Jedan fajl teme sa dva režima, bira se u Podešavanja › Izgled.

| # | Deo teme | Šta radi | Inspirisano (platforma, godina) |
| --- | --- | --- | --- |
| T1 | **Režim 8 bita** | Crna osnova, crvena akcentna linija ispod naslova, fina mreža na pozadini, mala živa paleta, četvrtaste piksel ikone | Sega Master System (Sega, Mark III 1985, Master System 1986) |
| T2 | **Režim 16 bita** | Crno sa plavim akcentom, prelaz nalik hromu na naslovnim trakama, širok podebljan font naslova nacrtan za Neo | Sega Mega Drive (Sega, 1988) i Genesis (1989) |
| T3 | **Oštri uglovi i brzina** | Nigde zaobljenih uglova; prozori se otvaraju brzim klizanjem (običnim pretapanjem uz *Smanjeno kretanje*) | Meniji Sega 16-bitnih igara (oko 1990) |
| T4 | **Tri i šest dugmadi** | Mapa gejmpeda u temi poznaje kontrolere sa tri i sa šest dugmadi: A za izbor, B za nazad, C za meni (X, Y i Z za kartice i pretragu) | Mega Drive kontroleri (Sega, 1988; kontroler sa šest dugmadi 1993) |

### Noćna mačka (po Atari Jaguar-u)

Taman, težak sto sa grubim šarmom ranog 3D-a.

| # | Deo teme | Šta radi | Inspirisano (platforma, godina) |
| --- | --- | --- | --- |
| J1 | **Crno i crveno-narandžasto** | Duboka crna, crveno-narandžasti akcenti, beli tekst; ljubičasto-narandžasta varijanta | Konzola Atari Jaguar i njeno pakovanje (Atari Corp., 1993; boje za proveru) |
| J2 | **Teške ivice i meko senčenje** | Debele ivice, krupni rubovi, velike meke senke i glatki prelazi boja na velikim površinama, koje crta kompozitor | Jaguar 3D grafika sa Gouraud senčenjem (Atari Corp., 1993) |
| J3 | **Maska tastature** | Mali panel od 12 tastera (0 do 9, * i #) pokazuje prečice programa u prvom planu, kao papirne maske koje su se umetale u tastaturu Jaguar kontrolera. Svaki program može da donese svoju masku; radi sa brojevima na tastaturi i na kontroleru | Jaguar kontroler sa maskama za tastaturu (Atari Corp., 1993) |
| J4 | **Svetlosni šou svira uz muziku** | Kad Gramofon pušta muziku u ovoj temi, njegov režim Koncert podrazumevano koristi stil svetlosnog šoua ([MUSIC.sr.md](MUSIC.sr.md), M7) | Virtual Light Machine (Jeff Minter, Atari Jaguar CD, 1995) |

### Šta ova tri izgleda ne menjaju

Ista pravila kao za ostale teme: programi rade isto, podešavanja pristupačnosti (veličina, kontrast, smanjeno kretanje i providnost, čitač ekrana) su jača od svake teme, svaka paleta prolazi proveru kontrasta u fajlu teme, a programi iz Linux kutije dobijaju odgovarajuće GTK i Qt boje iz istog fajla. Ne koristi se nijedan logotip, font, zvuk pokretanja ni džingl konzole; svaka slika i zvuk su nacrtani ili snimljeni za Neo.

## Retrofutura: Mesingana radionica i Anarho (dodato 30. novembra 2026)

Dva opciona izgleda nad istim fajlom teme (K7), oba **[1.0]** i nikad podrazumevana; detalji, zasluge i granice u [RETROFUTURE.sr.md](RETROFUTURE.sr.md). Mali pregled: [retrofutura-izgledi.svg](img/retrofutura-izgledi.svg).

- **Mesingana radionica** (B1 do B8, steampunk): mesing, bakar, orah i zeleno staklo, dugmad-ventili i zupčanici, traka napretka kao manometar, pokazivač-zupčanik, Merač sa manometrima i Sat kao džepni sat, mesingani Vremeplov, efekti pare i opruge. Inspirisano: steampunk (K. W. Jeter, 1987), ilustracije Žila Verna (od 1860-ih), Bebidževa Mašina razlike (1822).
- **Anarho** (X1 do X8, crveno-crni sajberpank): crna i signalno crvena, šablon-pismo, traka napretka kao signalna linija, kratak „glitch” i linije skeniranja (uz *Manje treptanja*), pozadine-zinovi. Inspirisano: crveno-crna zastava anarhosindikalizma (Španija, 1930-e), pank zinovi (od 1970-ih), sajberpank (*Neuromanser*, William Gibson, 1984).
- Oba stavljaju u prvi plan **Dodaj dalje**, **Biblioteku**, **Trezor**, **Košnicu** i **Stanicu**; one rade i u svakom drugom izgledu.
- **Novo za svaku temu:** fajl teme može da nosi skinove sistemskih programa (prvo Gramofon, zatim Sat, Kalkulator, Merač, Neo DOS, traka alata Ormara) i **jednu svoju vizuelizaciju** za Gramofon ([RETROFUTURE.sr.md](RETROFUTURE.sr.md), odeljak 5; [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), K32). Od 2. decembra 2026 svaka tema ima svoj red: ceo komplet teme i tabela skinova i vizuelizacija za sve teme su u [THEME-KIT.sr.md](THEME-KIT.sr.md) (koraci 1051 do 1053).

## Osternostalgie: istočnoevropski izgled svemirskog doba (dodato 30. novembra 2026)

Jedan neobavezan izgled, **[1.0]**, nikad podrazumevan, nizak prioritet; detalji, pravila tona i zasluge u [OSTERNOSTALGIE.sr.md](OSTERNOSTALGIE.sr.md). Mali pregled: [osternostalgie-sr.svg](img/osternostalgie-sr.svg).

- **Osternostalgie** (K1 do K11): plakatno crvena, krem papir, kosmički teget i bež kućišta; prozori kao plastična kućišta sa gedžetima lampicama i dugmadima kao membranskim tasterima; pozadine bojicama u stilu dečjeg svemirskog plakata sa redovima kao *Ka zvezdama!*; Neo DOS u KC režimu (plavi ekran, odzivnik `%`, 40 kolona); traka napretka *petogodišnjeg plana* (*Plan prebačen!*); Sputnjik na Satu uz bip bip bip; čuvari ekrana Planetarijum i Laserski šou; Gramofon kao kasetofon; **Drug Robi**, limeni robot koji kaže *„Da, druže!”*; Dijana kosmonautkinja; kartica *Vrhunac 1989* u About.
- **Ton:** retro izgled o inženjerstvu, optici i optimizmu svemirskog doba; ne hvali i ne osuđuje nijednu državu. Bez grbova, zastava, srpa i čekića, partijskih parola ili vođa; Robotron i Carl Zeiss samo u zaslugama. Jugoslavija nije bila u Istočnom bloku, pa Galaksija, Jugo i samoupravljanje idu u kasniju sopstvenu temu, *Jugonostalgija*.
- Inspirisano: VEB Kombinat Robotron (DDR, 1969 do 1990), Z80 klon U880 (DDR, oko 1980), KC 85 sa CAOS-om (DDR, 1984 do 1988), megabitni čip U61000 (DDR, 1988), Sputnjik 1 (SSSR, 1957), projektori planetarijuma Carl Zeiss Jena (od 1923), istočnoevropski plakati svemirskog doba (1957 do 1980-ih).

## Jugonostalgija: jugoslovenski računari i svakodnevica (dodato 3. decembra 2026)

Jedan neobavezan izgled, **[1.0]**, nikad podrazumevan, nizak prioritet; detalji, pravila tona i zasluge u [YUGONOSTALGIA.sr.md](YUGONOSTALGIA.sr.md). Mali pregled: [jugonostalgija.svg](img/jugonostalgija.svg). Odvojeno od Osternostalgie, jer je Jugoslavija bila nesvrstana, a ne u Istočnom bloku.

- **Jugonostalgija** (J1 do J11): narandžasta malog auta, senf, maslinasta, krem i furnir oraha; prozori kao radio i TV aparati 1980-ih sa klavirskim prekidačima; Neo DOS u režimu Galaksija (`READY`, uz palete Orao, Pecom i TIM-011); pokazivač zauzetosti *gurni da upali*; samoupravna traka napretka (*Radnički savet: usvojeno*); štafeta pri kopiranju; TV kontrolna slika i *Kraj programa. Laku noć.*; skin Gramofona sa etiketom ploče iz 1980-ih; **nesvrstani prozor** koji se smešta u sredinu; Dijana na Jadranu; svi jezici bivše Jugoslavije napred, latinica i ćirilica.
- **Ton:** topla uspomena, ne politička poruka; bez zastava, grbova i petokrake, bez portreta, bez ratova 1990-ih, ista toplina za svaku republiku; imena brendova samo u zaslugama.
- Inspirisano: Galaksija (Voja Antonić, 1983), Lola 8 i TIM-011 (Institut Mihajlo Pupin, 1980-ih), Pecom (Ei Niš, 1985), Orao (PEL Varaždin, 1984), Iskra Delta Partner (1983), mali auti Zastave (1955 i 1980), Štafeta mladosti (1945 do 1987), Pokret nesvrstanih (Beograd, 1961), TV kontrolne slike JRT.

## Pokazivač (dodato 29. novembra 2026)

Pokazivač je deo svakog fajla teme, pa izgled donosi svoj pokazivač, ali neka pravila važe u svakoj temi:

| | Šta |
| --- | --- |
| **Podrazumevano** | Bela strelica sa **crnom ivicom**, vidljiva na svetloj, tamnoj i šarenoj pozadini podjednako |
| **Varijanta za pristupačnost** | Crna strelica sa **belom ivicom**; i u visokom kontrastu i velikom profilu |
| **Veličina** | **1x, 2x i 3x** u Podešavanja › Pokazivač i sa Win+Shift+P; crta se iz vektora, pa je oštar u svakoj veličini, i na HiDPI ekranima; veliki profil počinje od 2x |
| **Nađi ga** | Izborno *protresi da nađeš*: brzo protresanje na trenutak uveća pokazivač |
| **Po temi** | Workbench i AROS (crveno-bela strelica u Amiga stilu, Neo-ov sopstveni crtež), ICE (QL pokazivač), Spectrum (blok kursor sa BRIGHT), GEOS (1-bitna strelica), Prvi Sto (klasična crna strelica), Zlatni ormarić (zlatna strelica); svaki pokazivač teme zadržava ivicu koja se ističe na pozadini |
| **Zauzet i drugi oblici** | Čekaj, tekst, pomeri, promeni veličinu, veza i zabranjeno u svakoj temi; pokazivač zauzetosti pokazuje Dijaninu lopticu samo u Neo izgledima |
| **Uređivač pokazivača** | Mali uređivač u Podešavanjima: nacrtaj svoj pokazivač u nekoliko boja i sačuvaj ga u svoj fajl teme |

Podešavanja pristupačnosti imaju prednost nad svakom temom: ako je korisnik izabrao veliki ili obrnuti pokazivač, tema ne može da ga smanji ni da mu skine ivicu.

Inspirisano sa: Amigin uređivač pokazivača u Preferences (Workbench 1.0, Commodore, 1985; hardverski sprajt širok 16 piksela u tri boje plus providna; ime „PointerX” iz zahteva je za proveru), veličina kursora u Mac OS X (Universal Access, Mac OS X 10.4, 2005) i protresi da nađeš (OS X 10.11 El Capitan, 2015). Koraci kodiranja 370 i 371, oko 2 čovek-meseca ([FEATURES.sr.md](FEATURES.sr.md)).

## Izgled Korenje, Rasta i Reggae (dodato 30. novembra 2026)

Opcioni izgled sa crvenom, zlatnom i zelenom prugom na vinil crnoj, pesku i palminom drvetu, sa ikonama kao sanduk ploča, tri pozadine *Korenje i vinil*, izgledom gramofona za Gramofon i Dijanom sa naočarima i pletenom kapom. Nikad podrazumevan. Muzika sa vlasnikovog izdavača LTDFM Music Global dolazi samo kao poseban **Root Sounds** paket van GPL-a, uz pismenu dozvolu. Ceo plan, easter egg-ovi i rizici: [RASTA-THEME.sr.md](RASTA-THEME.sr.md). Inspirisano: rastafarijanska crvena, zlatna i zelena (Jamajka, od 1930-ih), jamajčanska sound system kultura (od 1950-ih). Koraci kodiranja 382 do 388, oko 7 čovek-meseci.

Kodirano 3. decembra 2026 (koraci 382 do 384): tri pozadine, Roots ikone u Neo meniju, pločica Gramofon sa gramofonom i Dijana Korenje; vidi *Šta je kodirano* u [RASTA-THEME.sr.md](RASTA-THEME.sr.md).

## Ја волим Србију, ćirilični izgled (dodato 3. decembra 2026)

Šaljiv narodski izgled u kome je sve na srpskoj ćirilici: Čika Bre u gunju i šajkači na Traci, prase koje se okreće na ražnju kao traka napretka (ili jagnje, ili gibanica i proja), Dijana u jeleku i opancima, tri pozadine (Šumadija, Ručak u dvorištu, Vašar) i šaljivi rečnik `РЕЧНИК`. Nikad podrazumevan; jedan klik vraća vaš jezik. Čeka korak 374 (srpski ćirilični font). Ceo plan: [SRBIJA-THEME.sr.md](SRBIJA-THEME.sr.md). Inspired by: Srbovanje i Vukajlija (samo ideje), Vukov *Srpski rječnik* (1818). Koraci kodiranja 590 do 597, oko 4 čovek-meseca.

## Devet novih izgleda i tvoj pokazivač (23. decembar 2026, koraci 304 do 309, 285, 316, 267, 370, 371)

| Izgled | Reč za SETENV | Šta vidiš | Inspirisano |
| --- | --- | --- | --- |
| Ambient | ambient | MorphOS sivo-plavo, meki naslovi | MorphOS Ambient (2004) |
| AmigaOS 4 | os4 | plavi naslovi sa prelivom | AmigaOS 4.1 (2008) |
| Workbench | workbench | sivo-plavo i narandžasto, tkani sto, četvrtasti prozori | AmigaOS 3.1 (1994) |
| AROS | aros | AROS sivo i plavo | AROS Wanderer (2000-te) |
| Zlatni ormar | gold | crno i zlatno | Neo Geo MVS ormari (1990) |
| GEOS | geos | sto sa tačkicama, naslovi sa linijama, crno-belo | GEOS (Berkeley Softworks, 1986) |
| Spectrum | spectrum | cijan okvir, četiri pruge na naslovima, `CLASH` | ZX Spectrum i Spectrum 128 (1982, 1986) |
| SymbOS | symbos | plavi naslovi kao Windows, na CPC-u | SymbOS (Amstrad CPC, 2006) |
| Sivi Office 2000 | office2000 | sivo sa plavim naslovima u prelivu | Windows 2000 (2000) |

- Lako na vrhu: Prikaz › *Izaberi izgled…* pokazuje svih 17 izgleda u dve kolone, svaki sa malom živom slikom; Win+L ide kroz njih.
- Snaga ispod: `SETENV SAVE look <reč>`, `LOOKMENU <n>`, `CLASH`, `ICE STIPPLE ON|OFF`, `POINTER THEME ON|OFF`, `POINTER SHOW|SET|SAVE|RESET`.
- Pokazivač nosi boje svakog izgleda (korak 370), a možeš ga nacrtati sam u Prikaz › *Uređivač pokazivača* (korak 371, Inspirisano: Workbench uređivač pokazivača, Amiga, 1985).

## Još deset izgleda, Centrala tema i vremeplov (24. decembar 2026, runda 9)

| Izgled | Reč | Šta vidiš | Snaga ispod |
| --- | --- | --- | --- |
| Staklo | glass | sto se vidi kroz naslove | `GLASS SOLID ON` |
| Retro prozor | retro | tirkizni sto, sivi 3D prozori | `RETRO 31\|95\|ME` |
| Meki dok | softdock | svetlo, zaobljeno, plavi naglasak | |
| Inje | frost | tamno zamagljeno staklo | `GLASS SOLID ON` |
| GEM | gem | zeleni sto, naslovi sa tačkicama | `GEM DROP ON` (meniji na dodir) |
| MiNT | mint | TOS u boji, 3D | |
| Štamparski sto | pressdesk | siva podloga, lenjiri | |
| Lila pad | lilac | lila nebo, nagnut pod | |
| Turbo crno | turbo | 8-bit crvena mreža ili 16-bit hrom | `TURBO 8\|16` |
| Noćna mačka | nightcat | crno i crveno-narandžasto, teške ivice | `NIGHTCAT PURPLE` |

- Čisto sivo dobilo je Clearlooks naslove (korak 319).
- Prikaz › *Centrala tema* (korak 439): sve boje izgleda koji je uključen; klik na boju menja odmah; *Sačuvaj* piše `DH0:central.theme`.
- Prikaz › *Vremeplov izgleda* (korak 440): 24 sistema od 1982 (Spectrum) do 2026 (Neo Srebro); `DOBA 1985` daje godinu GEM-a.
- Gramofon (koraci 312, 328, 441): `GRAMOFON SKIN look|wood|platinum|cdtv|cd32|3do`; pušta vizualizaciju svog izgleda.
## Animirani ugao, zvučni setovi i izgled Papir (24. decembar 2026, runda 10)

Svaki izgled sada ima mali živi ugao ispod Merača, svoje sistemske zvuke, a Dan bez mreže dobija svoj mirni izgled.

| Korak | Šta | Krajnji korisnik | Napredni korisnik |
| --- | --- | --- | --- |
| 600 | Animirani ugao: scena 128 x 72 koja se kreće po efektima (deset slika u sekundi sa Puno, dve sa Mirno, mirna sa Isključeno) | sam se uključi; Prikaz › *Animacija izgleda* pokazuje scene | `ANIMACIJA ON\|OFF\|<scena>` (EN `ANIM`), `ENVARC:anim` |
| 601 do 608 | Scene: Jugonostalgija (gurani Fića, glasanje zbora, Galaksija), prase na ražnju i kolo, ploča na 33 i 45, zupčanici i para, skenlinije i strane zina, platinasta kugla, QL boje i Microdrive, jedna za ostale izglede | izaberi izgled, scena ga prati | `ANIMACIJA yugo`, `spit`, `roots`, `brass`, `retro`, `ball`, `ql`, `other` |
| 609 | Zvučni setovi: zvonce Neo srebra, bipovi QL-a za ICE, marimba za Roots, frula, čip melodije, rog za Brass Works; šest trenutaka (početak, otvaranje, zatvaranje, greška, pošta, gotovo) | `ZVUCI AUTO`: zvuci prate izgled | `ZVUCI <set>`, `ZVUCI PLAY <trenutak> [<set>]` (EN `SOUNDSET`), `ENVARC:soundset`; podrazumevano tiho |
| 610 | Ugao igra uz muziku: dve slike po taktu, okvir zasvetli na taktu, skaču tri male trake | pusti nešto u Talasu, Ritmu, Kiselini ili Gramofonu | takt stiže oznakom stola 48 (a0 3) |
| 577b | Izgled Papir za Dan bez mreže: beličasti papir, crno mastilo, bez boje, preko izgleda koji je uključen | `BEZMREZE ON` ga uključi | `PAPIR ON\|OFF` (EN `PAPER`), `ENVARC:paper` |

Inspirisano: pozadinama Amiga Workbench-a (1985), zvučnim šemama Windows-a (Windows 3.1, 1992), AHI-jem (Amiga, 1996), telefonom Mudita Pure (2021), e-ink ekranom Kindle-a (2007).

## Demo i video

**Demo sada:** [neo-teme.html](html/sr/demo/neo-teme.html) pokazuje oba izgleda jedan pored drugog: ICE sto sa prozorom Neo BASIC-a (prekidač ICE 4, ICE 8 i ICE visoke boje; Uspavaj i Esc rade) i SymbOS sto sa menijem Start, trakom zadataka i pločicom koja sa stolom razgovara porukama. Nacrtan je u pregledaču kao Neo-ov sopstveni crtež, ne QL ili SymbOS crtež. Video se pravi kad se kodira korak 267.

**Planirano za još šest izgleda:** isti demo dobija šest kartica (Ambient, Workbench sa AROS-om, AmigaOS 4, Zlatni ormarić sa tasterima gejmpeda, GEOS, Spectrum sa menijem 128, BRIGHT i jajetom `CLASH`), a video ih pokazuje jedan za drugim; oba se prave uz korak 309, na prekretnici.

**Planirano za još devet izgleda:** još devet kartica u istom demou (Siva kancelarija, Staklo, Retro prozor, Čisto sivo, Meki dok sa biračem rasporeda, Inje, GEM Look sa menijima na dodir, MiNT Look, Štamparski sto) i video; oba se prave uz korak 324, na prekretnici.

**Planirano za tri konzolna izgleda:** još tri kartice u istom demou (Lila kontroler sa nagnutim podom, Turbo crna sa prekidačem 8 i 16 bita, Noćna mačka sa maskom tastature) i strana Sale sa biračem skinova; jedan video za oba. Pravi se uz korak 381, na prekretnici. Sada samo mali pregled [konzolni-izgledi.svg](img/konzolni-izgledi.svg).

**Planirano za Retrofuturu:** još dve kartice u istom demou (Mesingana radionica sa manometrom i oblačićem pare, Anarho sa „glitch”-om i pozadinom-zinom, obe sa skinom i vizuelizacijom Gramofona) i video; oba se prave sa korakom 1047, na prekretnici.

**Planirano za Osternostalgie:** još jedna kartica u istom demou (sto bojicama, traka plana, Neo DOS u KC režimu, Robi i bip bip bip Sputnjika) i kratak video, EN i SR posebno; pravi se uz korak 418, na prekretnici. Sada samo mali pregled [osternostalgie-sr.svg](img/osternostalgie-sr.svg).

**Planirano za Jugonostalgiju:** još jedna kartica u istom demou (sto od furnira, režim Galaksija, auto koji se gura, traka radničkog saveta, nesvrstani prozor) i kratak video, EN i SR posebno; pravi se uz korak 586, na prekretnici. Sada samo mali pregled [jugonostalgija.svg](img/jugonostalgija.svg).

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
| 316 | Siva kancelarija: sive 3D ivice, naslovne trake NT 4.0 i 2000, zbijen razmak, Neo meni u jednoj koloni sa trakom i podmenijima, slova za pristup i redosled Tab u svakom Neo Kit dijalogu |
| 317 | Staklo: zamućenje i nijansa iza naslovnih traka i Trake u kompozitoru (isključeno uz *Smanjenu providnost* i podrazumevano na Pi 5), zaobljeni uglovi, senke, dugmad koja zasijaju, živi pregledi prozora na Traci |
| 318 | Retro prozor (niži prioritet): 16 VGA boja, prikaz grupa programa u Pločicama, varijanta 95 i ME nad okvirima SymbOS Look-a |
| 319 | Čisto sivo: kontrole u stilu Clearlooks-a, Traka podeljena na dva panela, tri menija, GTK i Qt teme provereni uz MATE programe |
| 320 | Meki dok: zaobljena meka paleta sa svetlom i tamnom, dok dole ili levo, birač rasporeda u Podešavanjima (U3) |
| 321 | Inje: zamućeni paneli, pokretač preko celog ekrana, dva režima doka, bočni kontrolni panel, animacije sa proverom *Smanjeno kretanje* |
| 322 | GEM Look: sivi i zeleni sto, GEM prozori i dugmad, meniji koji se spuste na dodir, font Neo GEM, dodiri TOS-a 2 |
| 323 | MiNT Look: 3D objekti i ikone u boji, dugme iconify, stilovi naslovne trake i lista prozora |
| 324 | Štamparski sto: podloga, usidreni paneli alata sa mm, pt i cicerom, lenjiri i vođice u Peru i NeoPhoto-u; zatim svih devet izgleda u biraču tema, strane pomoći, devet kartica u demou tema i video na sledećoj prekretnici |
| 376 | Lila kontroler: lila paleta sa tamnom varijantom i varijantom za daltoniste, okrugla dugmad u četiri boje sa natpisima, menjanje kartica sa L i R u Neo Kit-u, izborna pozadina nagnutog poda sa proverom *Smanjenog kretanja*, zvuci |
| 377 | Turbo crna: dva režima u jednom fajlu teme (8 i 16 bita), pozadina sa mrežom i hromirane naslovne trake, Neo širok font naslova, mape kontrolera sa tri i šest dugmadi |
| 378 | Noćna mačka: paleta sa ljubičastom varijantom, teške ivice i prelazi u kompozitoru, panel maske tastature (maska svakog programa je mali fajl u njegovom paketu), svetlosni šou kao podrazumevani u režimu Koncert |
| 379 | Skinovi Arkadne sale: fajl skina (odvojen od fajla teme), birač skina u Arkadi, *Prati policu*, sedam skinova: Platina, Zlatni ormarić, Srebrni daljinski (CDTV), Plavi disk (CD32), Lila kontroler, Turbo crna, Noćna mačka ([GAMES.sr.md](GAMES.sr.md)) |
| 380 | Konzole u celom sistemu: konzolne igre se prepoznaju po sadržaju (datatipovi i libretro baza bez interneta), motor po konzoli, profili kontrolera po konzoli, provera BIOS-a i firmvera, *Igraj u Arkadi* iz Ormara, polica *Konzole* |
| 381 | Tri izgleda u biraču tema, provera brendova u alatima za teme i skinove, strane pomoći, kartice u demou i video na sledećoj prekretnici |
| 1040 do 1047 | Mesingana radionica (1040), Anarho (1041), skinovi sistemskih programa i jedna vizuelizacija po temi (1042), zatim Dodaj dalje, Biblioteka, Trezor, Košnica i Stanica, režim zina, šale, birač, pomoć i demo (1043 do 1047); detalji u [RETROFUTURE.sr.md](RETROFUTURE.sr.md) |
| 412 do 418 | Osternostalgie: izgled (412), Neo DOS KC režim (413), traka petogodišnjeg plana i Sputnjik (414), Planetarijum, Laserski šou i sočivo (415), skin kasetofona (416), Drug Robi, Dijana kosmonautkinja i jaja (417), birač, provera tona, pomoć i demo (418); detalji u [OSTERNOSTALGIE.sr.md](OSTERNOSTALGIE.sr.md) |
| 580 do 586 | Jugonostalgija: izgled (580), Neo DOS režim Galaksija (581), pokazivač gurni da upali, samoupravna traka i štafeta (582), kontrolna slika i skin etikete ploče (583), nesvrstano smeštanje u sredinu i Dijana na Jadranu (584), jaja (585), birač, jezici, provera tona, pomoć i demo (586); detalji u [YUGONOSTALGIA.sr.md](YUGONOSTALGIA.sr.md) |

Oko **2,5 čovek-meseca**: ICE Look 0,5 i SymbOS Look 0,5 povrh fajla teme (fontovi su najveći deo), i 1,5 za korak 269.

Još šest izgleda, koraci 304 do 309: oko **5 čovek-meseci** (Ambient i AmigaOS 4 1,5, zbog efekata kompozitora i ikona; Workbench 0,5; Zlatni ormarić 1, najviše navigacija gejmpedom; GEOS 0,5; Spectrum 1; birač, pomoć i demo 0,5). Treba im koraci 222 do 224 (Neo Kit i fajl teme). Bez novih programa.

Još devet izgleda, koraci 316 do 324: oko **6 čovek-meseci** (Siva kancelarija 0,5; Staklo 1, zbog zamućenja i živih pregleda; Retro prozor 0,5; Čisto sivo 0,5; Meki dok 0,75 sa biračem rasporeda; Inje 1, zbog zamućenja i animacija; GEM Look 0,5; MiNT Look 0,5; Štamparski sto sa biračem, pomoći i demoom 0,75). Treba im koraci 222 do 224 (Neo Kit i fajl teme) i efekti kompozitora iz koraka 304. Bez novih programa.

Tri konzolna izgleda, skinovi Sale i podrška za konzole, koraci 376 do 381: oko **6 čovek-meseci** (Lila kontroler 0,5; Turbo crna 0,75, dva režima; Noćna mačka 0,75 sa maskom tastature; skinovi Sale 1,5; konzole u celom sistemu 2; birač, provera brendova, pomoć i demo 0,5). Treba im koraci 222 do 224 (Neo Kit i fajl teme), navigacija gejmpedom iz koraka 306 i Arkadna sala, koraci 292 do 297. Bez novih programa.

Retrofutura, koraci 1040 do 1047: oko **12 čovek-meseci** (dva izgleda 1,75, skinovi i vizuelizacije 1,5, ostalo su deljenje, Biblioteka, Trezor, Košnica i Stanica; vidi [RETROFUTURE.sr.md](RETROFUTURE.sr.md)). Bez novih programa.

Vidi i [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md), [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md).

Osternostalgie, koraci 412 do 418: oko **3 čovek-meseca**, nizak prioritet ([OSTERNOSTALGIE.sr.md](OSTERNOSTALGIE.sr.md), odeljak 6). Treba im koraci 222 do 224. Bez novih programa.

Jugonostalgija, koraci 580 do 586: oko **3 čovek-meseca**, nizak prioritet ([YUGONOSTALGIA.sr.md](YUGONOSTALGIA.sr.md), odeljak 5). Treba im koraci 222 do 224; J11 se oslanja na korake 372 do 374. Bez novih programa.
