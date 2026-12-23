# Naše Neo igre koje koriste ceo sistem

[English](GAMES-OS.md) · **Srpski** · Plan, 23. decembar 2026 · samo dokumentacija, ništa nije kodirano

Vlasnik je tražio (23. decembar 2026): *„Dodaj plan za naše native igre, i osmisli kako da naše igre što više koriste mogućnosti OS-a.”* Same igre su već planirane za **1.3** ([ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), koraci 924 do 971). Ova strana dodaje polovinu koja je falila: **Neo igra je građanin sistema, a ne ostrvo preko celog ekrana.** Svaka Neo igra je napravljena na `neo-game.library` (korak 924), pa se sve što piše ovde radi **jednom u biblioteci** i svaka igra to dobija besplatno. Koraci **1114 do 1129**, oko **16 čovek-meseci**, tema 4 verzije 1.3. Nesigurne godine su označene *treba proveriti*.

## Plan za naše native igre na jednom mestu

| Kada | Šta | Koraci | Gde piše |
| --- | --- | --- | --- |
| 1.0 | Open Games Pack u Linux kutiji (Freeciv, OpenTTD, UFO: Alien Invasion, OpenXcom uz tvoje fajlove…); Pasijans i Minolovac | 560 do 565 | [GAMES.sr.md](GAMES.sr.md) |
| 1.1 | Open Games Pack domaći: SDL pozadina na Neo Kitu, Neo RTG, taster za zamrzavanje, sejvovi u `DOCS:Games/` | 566 do 571 | [GAMES.sr.md](GAMES.sr.md) |
| 1.3, tema 1 | Alati za igre (`neo-game.library`, naredbe za igre u Neo BASIC-u, uređivač nivoa, provera licenci) i prva tura: *Dijanin trag*, *Šumski Bane*, *Sputnik 89* | 924 do 940 | [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md) |
| 1.3, tema 2 | Demoi motora koji rastu u igre, i pune igre: Velemajstor, Fliper Kosmos, Školsko zvono, Ponoćni poker, Blok 70, Uskoci, Potjera, Kolo, Preferans i Remi, Kalemegdan, Dijana i izgubljeni gramofon, Trolejbus 28, Orbita, Arena 22 | 941 do 949, 960 do 971 | [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), [GAMES-1.3-PROPOSAL.sr.md](GAMES-1.3-PROPOSAL.sr.md) |
| **1.3, tema 4 (novo)** | **Igre koriste ceo sistem** (ova strana) | **1114 do 1129** | ovde |

Redosled u 1.3: biblioteka i OS veze sa ove strane dolaze **zajedno** sa prvom turom (koraci 1114 do 1121 trebaju već *Dijaninom tragu*), ostalo (1122 do 1129) sa punim igrama.

## Pravila

1. **Jednom u biblioteci, besplatno u svakoj igri.** Igra ne piše svoj meni za pauzu, sistem sejvova, mikser zvuka ni mrežni kod; `neo-game.library` poziva sistem.
2. **DOS, prozor i BASIC.** Svaka veza ispod je dostupna iz Neo DOS-a, iz prozora i iz Neo BASIC-a (pravilo iz [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)).
3. **Korisnik odlučuje.** Mreža, mikrofon i kamera samo kroz Lock sa karticom dozvole; ništa na mreži po podrazumevanju; bez naloga.
4. **Poštene igre.** Bez reklama, bez kutija sa nagradama (loot box), bez plaćenih dodataka u igri, bez „vrati se ili gubiš” navaljivanja, bez praćenja. Ovo je pravilo za svaku igru na Neo polici, i našu i iz Riznice.
5. **SR i EN, ćirilica i latinica** od prve verzije; Win se piše *Win*; nijedan podrazumevani taster na Z ili Y.

## Veze, korak po korak

| Korak | Šta igra dobija od sistema | Neo DOS / BASIC | Inspirisano (platforma, godina) | Oko |
| --- | --- | --- | --- | --- |
| 1114 | **Profil sistema za igru**: kad igra dođe napred, Neo RTG bira najbolje osvežavanje i promenljivo osvežavanje, AutoTune i profil procesora idu na *Brzo*, Sonic Weapon prelazi na profil zvuka za igre, *Ne uznemiravaj* zadržava obaveštenja i Dijana ćuti, Traka se sklanja; sve se vraća kako je bilo kad se igra završi ili izgubi fokus | `GAME PROFILE ON/OFF`, `PROFILE "game"` | Feral GameMode (Linux, 2018), Windows Game Mode (Windows 10, 2017) | 1 č-m |
| 1115 | **Igra na svom ekranu**: svaka Neo igra se otvara na sopstvenom Neo ekranu sa svojom rezolucijom i paletom; povuci ga dole za traku sa naslovom (na Amiga način, korak 128) da vidiš radnu površinu, a igra stoji ili ide dalje, kako igrač želi | `SCREEN GAME` | Amiga ekrani i povlačenje ekrana (AmigaOS 1.0, 1985) | 1 č-m |
| 1116 | **Zamrzni, sačuvaj bilo gde, vrati unazad**: taster za zamrzavanje zaustavlja svaku Neo igru i otvara sistemski meni (sačuvaj, učitaj, podešavanja, izađi); pošto `neo-game.library` drži stanje na jednom mestu, svaka igra može da se sačuva bilo gde i vrati 30 sekundi unazad; sejvovi su obični fajlovi u `DOCS:Games/<igra>/`, pa ih DeLorean i Chronos čuvaju | `GAME SAVE`, `GAME LOAD`, `REWIND` | Action Replay kertridž (Datel, Amiga, 1989, treba proveriti), premotavanje u RetroArch-u (2010-te) | 1,5 č-m |
| 1117 | **Svaka igra ima port**: Lux port na ARexx način, pa skripta može da pita rezultat, pokrene nivo, promeni podešavanje ili puni tabelu turnira; *Pokaži mi* (Watch me) snima makro; modovi su skripte, ne prepravljeni programi. U zajedničkim tabelama rezultata igra vođena skriptom je tako i označena | `ADDRESS SPUTNIK89 "SCORE"`, BASIC `PORT` | ARexx (William Hawes, Amiga 1987; u AmigaOS 2.0, 1990) | 1,5 č-m |
| 1118 | **Sadržaj igre kao datatype-ovi**: nivoi, listovi sprajtova, kompleti pločica i muzički moduli imaju datatype-ove, pa Ormar pokazuje pregled, NeoPhoto uređuje sprajt, Gramofon pušta muziku igre, Pretraga nalazi nivo; **Smart Drop** sliku na uređivač nivoa i ona postaje komplet pločica (prerađen u Neo izgled, korak 926) | `TYPE level.neolvl` | AmigaOS datatypes (AmigaOS 3.0, 1992), Smart Drop (Neo, 2026) | 1,5 č-m |
| 1119 | **Dijana i Mozak kao drugari**: Dijana daje savete u stilu same igre kad je pitaš (dugme za savet), raduje se rekordu, jednom po nivou nanjuši skrivenu sobu; Mozak pamti gde si stao i šta si naučio (Školsko zvono pita matematiku koju si vežbao u Neo školi). *Uči sa tobom, ne umesto tebe*: Mozak nikad ne igra umesto tebe. Sve lokalno | `DIJANA HINT` | Sierra knjige saveta (1980-te) i LucasArts linija za savete (1990-te), Navi u *Ocarina of Time* (Nintendo, 1998) | 1,5 č-m |
| 1120 | **Vidžeti i Traka**: vidžet *Dnevna zagonetka* (novi nivo Dijaninog traga svaki dan, bez mreže), vidžet *Ti si na potezu* za igre na poteze preko LAN-a (Preferans, Kolo), pauzirana igra kao mala pločica na Traci sa slikom mesta gde si stao | `WIDGET ADD "dailypuzzle"` | Dashboard vidžeti (Mac OS X 10.4, 2005), obaveštenja o potezu u igrama dopisivanjem (1980-te) | 1 č-m |
| 1121 | **Muzika na Neo način**: muzika i efekti igre idu kroz Gramofonov mikser i `neo-ahi.library`; medijski tasteri rade u svakoj igri; *tvoja muzika* može da zameni muziku igre, a Kristal, Fliper Kosmos i Sputnik 89 prate njen ritam; LTDFM paket samo uz pisani dogovor | `GAME MUSIC OWN` | sopstvena muzika u igrama (Xbox 360, 2005), Audiosurf (Dylan Fitterer, 2008) | 1 č-m |
| 1122 | **Drugi monitor i kauč**: igra može da stavi mapu, inventar ili radar na drugi monitor (Uskoci, Orbita, Kalemegdan, Trolejbus 28), režim za kauč Arkadne sale na televizor, video zid za klub ili školsko veče | `GAME MONITOR 2 "map"` | Nintendo DS (2004), Wii U GamePad (2012), Supreme Commander na dva ekrana (2007) | 1 č-m |
| 1123 | **Zajedno bez naloga**: LAN igre se nalaze kroz komšiluk (Co-op), glasovno društvo kroz Razgovor (Jitsi), nivoi, snimci partija i modovi se dele kroz Hive ili BBBS samo uz pristanak autora; **Igraj zajedno na daljinu** šalje prozor igre na prijateljev Neo kroz *Prozor u moj Neo*. Dečji profil vidi samo LAN drugare koje je roditelj dozvolio | `GAME HOST`, `GAME JOIN` | igra preko null-modema i IPX LAN-a (Amiga i DOS, *Doom*, 1993), Steam Remote Play Together (Valve, 2019) | 2 č-m |
| 1124 | **Igre u Neo DOS-u i BASIC-u, dublje**: pored `GAME LIST/RUN/SCORES` (korak 925): događaji (`ON GAMEOVER`, `ON RECORD` pokreću skriptu), rezultati u `ENVARC:`, `BLANKER GAME` pušta snimljene partije kao čuvar ekrana | `ON RECORD DO …` | AmigaDOS skripte (1985), attract mode (arkade 1980-ih) | 0,5 č-m |
| 1125 | **Poverenje i dečja soba**: kartica dozvole po igri (mreža, mikrofon, kamera), boje poverenja na polici, ograničenje vremena igre iz dečjeg profila koje prvo sačuva igru pa lepo kaže da je vreme isteklo, pravilo *Poštene igre* provereno kad igra uđe u Riznicu | `GAME LIMIT 45m` | Nintendo Switch Parental Controls (2017), Neo kartica dozvole (2026) | 1 č-m |
| 1126 | **Igra prati sistem**: meniji i dijalozi svake Neo igre uzimaju trenutni izgled (Neo Srebro, ICE, Roots i ostali kroz komplet za teme), veličinu pokazivača, ICE kontrast, titlove za sav govor, Speak čita menije naglas, promena SR/EN/ćirilica uživo radi i u igri | `LOOK ice` radi i u igri | sistemska podešavanja MUI-ja (Amiga, 1993), Xbox podešavanja pristupačnosti (2018) | 1 č-m |
| 1127 | **Vidi kako je napravljeno**: *Kako je ovo napravljeno?* u meniju igre otvara Neo BASIC izvorni kod BASIC igara (Dijanin trag, demoi) u IDE-u, samo za čitanje, uz lekciju u *Učenju sa Neom*; Rust igre pokazuju kratak obilazak svojih delova | `GAME SOURCE` | QBasic Gorillas i Nibbles (MS-DOS 5, 1991), View Source u pregledačima (1990-te) | 1 č-m |
| 1128 | **Medalje, bez mreže**: male lokalne medalje po profilu (završen svet, prolaz bez saveta, pomogao drugu u Školskom zvonu), prikazane na pločici igre u Arkadnoj sali, čuva ih DeLorean; bez mreže, bez poređenja osim ako sam podeliš | `GAME MEDALS` | dostignuća (Xbox 360, 2005), ovde bez mreže | 0,5 č-m |
| 1129 | **Oznaka Neo native i spisak za autore igara**: kratka strana za svakog ko pravi igru za Neo (nas ili druge) sa vezama iznad; provera u CI-ju ih broji, a igra sa osnovnim skupom (1114, 1116, 1117, 1121, 1125, 1126) dobija oznaku *Neo native* na polici | `GAME CHECK` | program logoa *Designed for Windows 95* (Microsoft, 1995), Haiku smernice za domaće programe (2010-te, treba proveriti) | 0,5 č-m |
| | **Tema 4 ukupno** | | | **oko 16 č-m** |

## Koja igra šta najviše koristi

| Igra | Mogućnosti OS-a koje najbolje pokazuje |
| --- | --- |
| Dijanin trag | Vidžet dnevne zagonetke, Dijanini saveti, *Kako je ovo napravljeno?*, Smart Drop svoje fotografije kao pozadine nivoa |
| Šumski Bane | Zamrzavanje i premotavanje, blagi režim sa sistemskim podešavanjima pristupačnosti, svoj ekran sa povlačenjem |
| Sputnik 89 | Tvoja muzika vodi talase neprijatelja, port za turnire, Osternostalgie izgled koji prati sistem |
| Kristal, Fliper Kosmos | Gramofonov mikser, tvoja muzika, medijski tasteri, `BLANKER GAME` |
| Školsko zvono | Mozak pita ono što si vežbao u Neo školi, medalje za pomoć, ograničenja dečje sobe |
| Preferans i Remi, Kolo | LAN kroz komšiluk, vidžet *Ti si na potezu*, glasovno društvo u Razgovoru |
| Uskoci, Orbita, Kalemegdan, Trolejbus 28 | Mapa na drugom monitoru, sejv bilo gde, režim za kauč |
| Arena 22 | Mod fajlovi kao datatype-ovi, LAN dueli, *Igraj zajedno na daljinu* |
| Velemajstor | Port za skripte analize (Stockfish), Dijanin savet za najbolji potez samo kad ga tražiš |

## Demo i video

Demo strana *Neo igre koriste ceo sistem* (SR+EN) i video su planirani za milestone kad *Dijanin trag* proradi sa koracima 1114 do 1121; bez renderovanja sada (pravilo za renderovanje).

Vidi i: [GAMES.sr.md](GAMES.sr.md), [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [KIDS.sr.md](KIDS.sr.md), [BRAIN.sr.md](BRAIN.sr.md), [MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md).
