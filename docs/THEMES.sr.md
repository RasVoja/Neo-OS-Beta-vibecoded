# Teme: jedan fajl teme, mnogo izgleda, i novi ICE Look i SymbOS Look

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

## Demo i video

**Demo sada:** [neo-teme.html](html/sr/demo/neo-teme.html) pokazuje oba izgleda jedan pored drugog: ICE sto sa prozorom Neo BASIC-a (prekidač ICE 4, ICE 8 i ICE visoke boje; Uspavaj i Esc rade) i SymbOS sto sa menijem Start, trakom zadataka i pločicom koja sa stolom razgovara porukama. Nacrtan je u pregledaču kao Neo-ov sopstveni crtež, ne QL ili SymbOS crtež. Video se pravi kad se kodira korak 267.

Takođe planirano zajedno sa demoom za Neo BASIC ([NEO-BASIC.sr.md](NEO-BASIC.sr.md)): strana demoa je nacrtana u ICE Look-u i ima prekidač između ICE 4, ICE 8 i ICE visokih boja. Pravi se kad se kodira korak 267.

## Koraci kodiranja i procena

| Korak | Posao |
| --- | --- |
| 267 | ICE Look i SymbOS Look. ICE: četiri ključa boja u fajlu teme, tri palete sa proverom kontrasta, rasteri, četvrtasti prozori i gedžeti i slobodne stavke u QL stilu u neo-gfx i Neo Kit-u, raspored ICE stola, font Neo QL, pokazivač i zvuci, izborni QL tasteri. SymbOS: ispupčeni sivi okviri, klasičan oblik Trake sa Start, kompaktne ikone, dve palete, sitan font. Treba mu koraci 222 do 224 (klase gedžeta u Neo Kit-u i fajl teme) |
| 269 | Pločice kao zasebni zadaci sa porukama (S1), prozori opisani kao podaci (S2), zapisan interfejs za crtanje (S3), budžet memorije stola u Domaru (S4) |

Oko **2,5 čovek-meseca**: ICE Look 0,5 i SymbOS Look 0,5 povrh fajla teme (fontovi su najveći deo), i 1,5 za korak 269.

Vidi i [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md), [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md).
