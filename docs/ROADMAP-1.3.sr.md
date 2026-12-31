# Neo Boing Platinum OS 1.3: plan i rezervisani koraci

[English](ROADMAP-1.3.md) · **Srpski** · Plan, 23. decembar 2026

Vlasnik je tražio (23. decembar 2026): *„Pripremi plan za 1.3 (rezerviši korake).”* Ova strana nosi plan za verziju 1.3 i brojeve koraka sačuvane za nju. Svaki broj rada je **procena** (1 č-m = 160 sati). Ništa sa ove strane još nije kodirano.

## Pravila za 1.3

| Pravilo | Šta znači |
| --- | --- |
| Prvo 1.2, pa 1.3 | Nova funkcija ide u 1.2 dok 1.2 ima mesta. 1.3 nosi ono što 1.2 ne može da primi. |
| Kad je 1.2 puna | Kad 1.2 pređe **oko 250 č-m** ukupno (koraci sa brojem i dogovorene stavke bez koraka), koliko su koraci sa brojem u 1.1. Danas je 1.2 oko 216,75 č-m (vidi ispod), pa još ima mesta. |
| Igre posle programa | Neo igre su tema verzije 1.3, jer traže da programi iz 1.0 do 1.2 prvo porastu: Neo BASIC, NeoPhoto, Produkcija u Gramofonu, Neo Vodič, Riznica i profili Mozga. |
| Rastu programi, ne nove aplikacije | Alati za igre žive u programima koji postoje: uređivač u Neo BASIC IDE-u, filter za izgled u NeoPhoto-u, polica u Arkadi. |
| DOS, GUI i BASIC | Svaka mogućnost igara dostupna je iz Neo DOS-a, iz prozora i iz Neo BASIC-a. |
| Meniji | Svaka igra dobija ikonu u Arkadi i stavku u Neo meni › Igre › Neo igre i u padajućem meniju Arkada › Neo igre. |
| Tasteri | Win se u tekstu piše *Win*. **Nijedna prečica i nijedan podrazumevani taster u igri na Z ili Y** (menjaju mesta između srpskog i engleskog rasporeda). Podrazumevani tasteri: strelice ili W A S D za kretanje, Space za glavnu radnju, Ctrl za drugu, Esc ili P za pauzu. |
| Igra u mreži | Svaka Neo igra dobija **igru preko LAN-a i interneta** gde odgovara, bez servera kompanije i bez naloga (vlasnik, 24. decembar 2026; koraci 1370, 1371, 1373) |
| Verno uzoru | Kad igra pod *Inspirisano* navodi uzor, igra se kao taj uzor: isti pogled (prvo lice, izometrija, sa strane), ista vrsta upravljanja (miš ako ga je uzor koristio, i uvek tastatura uz njega), ista građa (runde, dani, prodavnica, mapa) i isti tempo. **Naš** kod, izgled, imena, muzika i tekst; ništa se ne uzima iz originala (vlasnik, 31. decembar 2026, posle Arene 22: *„Kada uzimamo neku igru kao uzor, treba se držati uzora“*). Pre kodiranja igre nit pogleda snimke uzora i zapiše šta se zadržava. Svaka igra je **zaseban naslov za ozbiljan razvoj**: grafika i koncept se detaljno razrađuju, prvo ide prikaz (slika, pa mali demo), a igra se postepeno širi. **Stari** uzor (osamdesete i devedesete) treba **prevazići**; od **modernog** uzora uzimamo najbolji gameplay, uz vrhunsku grafiku i zvuk (vlasnik, 31. decembar 2026). |
| SR i EN | Svaka igra, meni i strana pomoći na srpskom (ćirilica i latinica) i engleskom od prvog builda. |

## Koliko je 1.2 puna danas

| Deo verzije 1.2 | Oko |
| --- | --- |
| Koraci sa brojem u tabeli veličina u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) | 77,5 č-m |
| Dodato ispod te tabele: 794, 799, 800, 803, 804 (15,5), 838, 839 i 846 (6), 873 (1,5), 892 i 893 (4) | 27 č-m |
| Primene Mozga iz koraka 901 do 918 za 1.2 (otvoren PR #275) | 7 č-m |
| Stavke koje nisu imale korak, numerisane 23. decembra 2026: 1029 promena jezika uživo, 1030 Neo Studio, 1031 Neo Oživi, 1032 ReactOS kutija, 1033 NBPOS na telefonima, 1034 izvoz za Android i iOS, 1035 Gecko i Chromium, 1036 stavka za Steam, plus 1037 lični adapter asistenta | 100,75 č-m |
| BeOS i RISC OS ideje za 1.2: 1065 RISC OS u Arkadi | 1,5 č-m |
| Meniji iz Amiga sveta, koraci 950 i 951 (23. decembar 2026, [MENU-AMIGA-RESEARCH.sr.md](MENU-AMIGA-RESEARCH.sr.md)) | 3,25 č-m |
| **1.2 ukupno** | **oko 216,75 č-m**, ispod granice od 250 č-m |

Dakle 1.2 je skoro puna. Od sada velika nova funkcija (više od oko 5 č-m) ide u 1.3; male još mogu u 1.2 dok je ispod granice.

## Tema 1: Neo igre (koraci 924 do 940)

Igre na nivou nezavisnih (indie) studija, napravljene u samom Neu, u **Neo BASIC-u** (male igre i primeri za učenje) i u **Rust-u** (veće), sa slikama i zvukom samo iz **CC0 i slobodnih licenci**, prerađenim u Neo izgled. **Open Games Pack** iz 1.0 (koraci 560 do 565) i njegovi nativni portovi u 1.1 (koraci 566 do 571, [GAMES.sr.md](GAMES.sr.md)) su uzor: 1.3 koristi njihov SDL sloj, taster za zamrzavanje, snimanje i strane *Kako se igra* umesto da ih pravi ponovo.

### Prva tura: zagonetka, platformer i pucačina

| Igra (radno ime) | Žanr | Pravi se u | Srpski ugao | Inspired by |
| --- | --- | --- | --- | --- |
| **Dijanin trag** (EN *Dijana's Trail*) | Zagonetka: okreći pločice da trag mirisa dovede baseta Dijanu do kosti; u kasnijim nivoima još pasa, mostovi i jednosmerne pločice | Neo BASIC (i primer za učenje) | Nivoi nose imena beogradskih ulica i parkova; saveti ćirilicom i latinicom | Pipe Mania (The Assembly Line, Amiga, 1989), Lemmings (DMA Design, Amiga, 1991) |
| **Šumski Bane** (EN *Forest Bane*) | 2D akcioni platformer za istraživanje (metroidvanija), igra koja već postoji u [GAMES.sr.md](GAMES.sr.md) bez koraka; ovde dobija korake | Rust na `neo-game.library` | Svetovi na Fruškoj gori, Tari, u Đerdapskoj klisuri i na Staroj planini, domaće životinje kao prijatelji i protivnici | **uzori: Hollow Knight** (Team Cherry, PC, 2017) **i Hollow Knight: Silksong** (Team Cherry, PC, 2025), vlasnik, 31. decembar 2026; i Giana Sisters (Time Warp, Amiga, 1987) |
| **Sputnik 89** (radno ime) | Pucačina na jednom ekranu u Osternostalgie izgledu: talasi neprijatelja uleću u formacijama, pojačanja i prodavnica između nivoa, kao kod uzora | Rust na `neo-game.library` | Istočnoevropski svemirski stil, ekran za start kao na Galaksiji, uskršnje jaje SPUTNIK iz koraka 417 raste u igru | **uzor: Warblade** (Edgar M. Vigdal, Amiga, 1997; PC 2002), vlasnik, 31. decembar 2026; i Chromium B.S.U. (slobodna, Linux, 2000) |

Sputnik 89 je **naš klon Warblade-a** (vlasnik, 31. decembar 2026): ista vrsta igre, naš kod, izgled, imena, muzika i tekst; licencirani port Warblade Neo (1038) otpada. Kristal i njegov režim Dragulji (korak 801) imaju svoj plan.

### Koraci

| Korak | Šta | Inspired by | Oko |
| --- | --- | --- | --- |
| 924 | **`neo-game.library`**: petlja igre na stalnih 60 Hz, sprajtovi, mape pločica, pomeranje, sudari, čestice, zvuk kroz `neo-ahi.library`, džojped, pauza, snimanje u `DOCS:Games/`; u `LIBS:` kao svaki deljeni deo | AMOS (Europress, Amiga, 1990), Blitz Basic 2 (Acid Software, Amiga, 1993), SDL (1998) | 2,5 č-m |
| 925 | **Naredbe za igre u Neo BASIC-u** (`SPRITE`, `TILES`, `HIT`, `PAD`, `SCORE`, dvojezično kao korak 815) i **Neo DOS** `IGRA LIST`, `IGRA RUN <ime>`, `IGRA SCORES` (EN `GAME`) | AMOS (1990), PICO-8 (Lexaloffle, 2015) | 1,5 č-m |
| 926 | **Prerada u Neo izgled**: NeoPhoto › Filteri › *Neo izgled za igru* i `ASSETS RESTYLE`: Neo paleta, tamna kontura, razmera piksela 1x, 2x, 4x, Dijanine boje, paleta izabranog izgleda kao opcija | Grafx2 (slobodan, 1996), palete Deluxe Painta (Electronic Arts, Amiga, 1985) | 2 č-m |
| 927 | **Provera licenci i zasluge**: `ASSETS IMPORT` i `ASSETS CHECK` primaju samo CC0, CC-BY, CC-BY-SA, OFL i fajlove spojive sa GPL-om, čuvaju adresu izvora, autora i licencu svakog fajla, same pišu stranu *Zasluge* u igri; provera radi u CI-ju. Izvori: Kenney (CC0), OpenGameArt (filteri CC0 i CC-BY), Quaternius (CC0), Freesound (CC0), Liberated Pixel Cup (CC-BY-SA, GPL) | Debian smernice za slobodan softver (1997), REUSE (FSFE, 2017) | 0,5 č-m |
| 928 | **Uređivač pločica i nivoa** u Neo BASIC IDE-u (pored uređivača prozora iz koraka 866): crtaj pločice, postavljaj predmete, probaj nivo jednim tasterom (F5) | Tiled (2008), AMOS TOME (1990) | 2 č-m |
| 929 | **Dijanin trag**, zagonetka (vidi tabelu gore): 60 nivoa, dugme za savet, dečji režim bez sata | Pipe Mania (1989) | 2 č-m |
| 930 | **Šumski Bane**, platformer: četiri povezana sveta za istraživanje (metroidvanija), brza borba, novi pokreti otvaraju nove puteve, glavni protivnik u svakom svetu, klupe kao kontrolne tačke, ručno crtan izgled, blagi režim | Hollow Knight (2017) i Hollow Knight: Silksong (2025), uzori | 3 č-m |
| 931 | **Sputnik 89**, pucačina: pet etapa, oružja za skupljanje, režim za dva igrača na jednoj tastaturi, CRT izgled kao opcija | Warblade (Amiga, 1997), uzor | 2,5 č-m |
| 932 | **Polica Neo igre** u Arkadi i **najbolji rezultati** po profilu (`ENVARC:` svakog profila; dečji profil ima svoju listu i nema rezultata preko mreže) | ekrani Hall of Fame (arkadne mašine, 1980-ih) | 0,5 č-m |
| 933 | **Kontrole za svakoga**: svaki taster ili dugme džojpeda može da se premesti (podrazumevano nikad na Z ili Y), spori režim, palete za daltoniste, režim sa jednim dugmetom, režim bez bleskanja | Xbox Adaptive Controller (Microsoft, 2018), režim pomoći u igri Celeste (2018) | 1 č-m |
| 934 | **Zvuk i muzika**: CC0 efekti; muzika napravljena u Produkciji Gramofona sa CC0 semplovima iz koraka 872; vlasnikova muzika | Protracker (Amiga, 1990), SFXR (2007) | 1 č-m |
| 935 | **Napravi svoju igru**: čarobnjak Neo Vodiča (korak 852) sa tri šablona (zagonetka, platformer, pucačina) koji otvara igru koja radi u Neo BASIC IDE-u, plus serija lekcija u *Učenju sa Neom* ([LEARNING.sr.md](LEARNING.sr.md)) | Game Maker (1999), Scratch (MIT, 2007) | 1,5 č-m |
| 936 | **Pakovanje i deljenje**: igra postaje paket `.neogame` na polici Riznice (korak 879); deli se samo kroz BBBS, čet ili Hive i samo uz jasan pristanak autora | itch.io (2013), Aminet (1992) | 1 č-m |
| 937 | **Testovi igara u CI-ju**: snimljena partija se ponavlja sličicu po sličicu (`IGRA TEST`), rezultat mora da se poklopi; budžet brzine iz koraka 919 pokriva i igre | ponovljive partije (Doom demoi, id Software, 1993) | 0,5 č-m |
| 938 | **ARM i dodir**: kontrole na ekranu za radni sto na dodir iz koraka 693, buildovi za Raspberry Pi 5; netestirano dok ARM tester ne javi | kontrole na dodir na Androidu (2010-e) | 1 č-m |
| 939 | **Zajedničko sa Open Games Pack-om**: jedan SDL sloj (566), taster za zamrzavanje, snimanje u `DOCS:Games/` za DeLorean i strane *Kako se igra* (571) služe i portovima i Neo igrama, pa se ništa ne pravi dvaput | HaikuPorts (2010-e) | 0,5 č-m |
| 940 | **Plan za sledeću turu**: druga tura su sada koraci 948 do 971 (tema 2); ovaj korak vodi spisak onoga što igrači i testeri traže sledeće i daje mu korake posle 971 | | 0,25 č-m |
| | **Igre ukupno** | | **oko 23,25 č-m** |

## Tema 2: demoi motora koji rastu u pune igre, još igara, Orbita i Arena 22 u punoj verziji (koraci 941 do 949 i 960 do 971)

Vlasnik, 23. decembar 2026, na predlog [GAMES-1.3-PROPOSAL.sr.md](GAMES-1.3-PROPOSAL.sr.md): *„Da, sve, sa demoima motora koji rastu u igre u 1.3 (inspirisano FFE-om, 21st century gladiator itd.)”*. Zato je svaka stavka predloga u 1.3, i svaki 2.5D ili 3D demo dolazi prvi i raste u svoju punu igru. Sačuvani koraci 941 do 949 su iskorišćeni za ovo; koraci 950 do 959 pripadaju Amiga menijima (PR #280), pa se ostatak nastavlja od 960.

**Prvo demoi** (svaki nekoliko minuta igre, u Arkada › Neo igre › Demoi, sa svojim izvorom kao primerom za učenje):

| Korak | Demo | Motor | Raste u | Licenca | Oko |
| --- | --- | --- | --- | --- | --- |
| 941 | **A. Luka** (2.5D): izometrijska jadranska luka, brodovi, trgovina klikom, dan i noć | `neo-25dgui.library` (796) | Uskoci (963) | GPL-3.0, CC0 slike | 0,75 č-m |
| 942 | **B. Preko planina** (2.5D): slobodan let iznad visinskih mapa Tare i Durmitora | Voxel Space u `neo-25dgui.library` | sletanje na planete u Orbiti (970) | GPL-3.0; visine iz Copernicus DEM ili SRTM uz navođenje | 0,75 č-m |
| 943 | **C. Hodnik** (2.5D): lavirint sa vratima i sprajtovima, raycaster u oko 500 redova Neo BASIC-a | `neo-game.library` (924) | lak režim Bloka 70 (962), lekcija | GPL-3.0 | 0,5 č-m |
| 944 | **D. Noćni put** (3D): brda noću, farovi, jedan auto u poteri, budžet sličice na ekranu | `neo-3dgui.library` (799) | Potjera (964) | GPL-3.0, CC0 modeli | 1 č-m |
| 945 | **E. Soba u Bloku 70** (3D): jedan nivo beogradske zgrade u bloku | ioquake3 (GPL-2.0) na SDL sloju (566) | Blok 70 (962) | GPL-2.0, slobodne teksture (LibreQuake, licencu proveriti, i CC0) | 1 č-m |
| 946 | **F. Sto za fliper** (2.5D): jedan nagnut sto, prava fizika kugle, platinasta Boing kugla | `neo-game.library` + Box2D (MIT) | Fliper Kosmos (949) | GPL-3.0 + MIT | 0,75 č-m |
| 947 | **G. Provera Godota** (3D): scena demoa D napravljena u Godotu da se uporede brzina i rad; odlučuje Godot ili `neo-3dgui.library` za velike 3D igre | Godot 4 (MIT) u Linux kutiji | odluka za 964, 970, 971 | MIT | 0,5 č-m |

Demoi Orbite i Arene 22 već postoje kao koraci 804 i 803 (1.2, naš motor); 970 i 971 ih razvijaju u pune igre.

**Pune igre:**

| Korak | Igra | Žanr | Iz demoa | Inspired by | Oko |
| --- | --- | --- | --- | --- | --- |
| 948 | **Velemajstor** (EN *Grandmaster*) | Šah, Stockfish (GPL), 3D tabla kad radni sto ima 3D | | Battle Chess (Interplay, Amiga, 1988), Chessmaster (1986) | 2 č-m |
| 949 | **Fliper Kosmos** (EN *Cosmos Pinball*) | Fliper, više stolova | 946 | Pinball Dreams (Digital Illusions, Amiga, 1992) | 3 č-m |
| 960 | **Školsko zvono** (EN *School Bell*) | Školska avantura u stilu ZX Spectruma, pitanja iz Neo škole | | Skool Daze (Microsphere, ZX Spectrum, 1984) | 3 č-m |
| 961 | **Ponoćni poker** (EN *Midnight Poker*) | Karte, 18+, samo odrasli profil | | automati za video poker (1970-e) | 1,5 č-m |
| 962 | **Blok 70** (EN *Block 70*) | Pucačina iz prvog lica u beogradskom bloku, lak raycaster režim za stare PC-jeve | 943, 945 | **uzor: HROT** (Spytihněv, PC, 2023: retro pucačina u Pragu osamdesetih), vlasnik, 31. decembar 2026; i Quake (id Software, 1996) | 6 č-m |
| 963 | **Uskoci** (EN *Uskoks*) | Pomorska avantura, Jadran, 16. vek: prvo trgovina i plovidba | 941 | Pirates! (MicroProse, 1987) | 8 č-m |
| 964 | **Potjera** (EN *Pursuit*) | Trka sa poterom | 944 | **uzori** (vlasnik, 31. decembar 2026): Chase H.Q. (Taito, arkada, 1988), **Chase H.Q. II: Special Criminal Investigation** (Taito, arkada, 1989), rani **Need for Speed** (EA, 3DO i PC, 1994) i **Carmageddon** (Stainless Games, PC, 1997); i Road Blasters (1987) | 14 č-m |
| 965 | **Kolo** | Ritam igra na taktu Gramofona | | Frequency (Harmonix, 2001), StepMania (2001) | 2 č-m |
| 966 | **Preferans i Remi** | Tradicionalne igre kartama, LAN | | KDE igre kartama (Linux, 1990-e) | 1,5 č-m |
| 967 | **Kalemegdan** | Odbrana kulama kroz istoriju tvrđave | | Mindustry (2017), Kingdom Rush (2011) | 2,5 č-m |
| 968 | **Dijana i izgubljeni gramofon** (EN *Dijana and the Lost Gramophone*) | Avantura klikni-i-istraži, Neo BASIC komplet za avanture | | Lucasfilm SCUMM igre (od 1987), ScummVM (2001) | 3 č-m |
| 969 | **Trolejbus 28** (EN *Trolleybus 28*) | 2.5D vozačka zagonetka na beogradskoj liniji | | Mini Metro (2015), OpenTTD (2004) | 2,5 č-m |
| 970 | **Orbita, puna igra** (EN *Orbit*): mnogo zvezdanih sistema od sistema *Milanković*, sletanje na planete bez ekrana za učitavanje (demo 942), Njutnov let i borba, misije, frakcije, trgovina, brod *Galeb*; korisnici dodaju sisteme i brodove | Svemirska trgovina i borba | 804, 942 | Frontier: First Encounters (Frontier Developments, 1995) i njegov motor koji su napravili fanovi, FFE/JJFFE (ne koristi se, traži originalne podatke), Frontier: Elite II (1993), Elite (1984), Oolite (2004) | 8 č-m |
| 971 | **Arena 22, puna igra**: kampanja kroz dane u Beogradu 2126. od domaće arene u Beogradu na vodi (kao u Prvom danu, 1378) do Ušća, Terazija i drugih beogradskih mesta, pa prave arene u gradovima koji ih imaju (Pula, Koloseum u Rimu, Verona, Nim, Viminacijum kod Kostolca), sve crtamo mi; arena i pozadina uništive u borbi (vlasnik, 24. decembar 2026); pravljenje i nadogradnja borbenog robota između dana, priča, LAN saradnja i dueli, mod fajlovi | Borba u areni | 803 | Trex Warrior: 22nd Century Gladiator (Thalion, Amiga i Atari ST, 1991) | 6 č-m |
| | **Tema 2 ukupno** | | | | **67,25 č-m** (demoi 5,25, igre 62) |

Stavke koje prelaze iz 1.2 ako se prepuni (Neo Studio 1030, NBPOS na telefonima 1033, izvoz za Android i iOS 1034) zadržavaju svoje brojeve kad pređu. Warblade Neo (1038) otpada; Sputnik 89 je na njegovom mestu.

## Tema 3: meniji iz Amiga sveta (koraci 953 do 959)

Vlasnik je 23. decembra 2026. prihvatio korake 950 do 959 (*„Da prihvatam ali 952 ide u 1.0”*): 952 je u 1.0, 950 i 951 u 1.2, a ovih sedam u 1.3. Puni redovi, *Inspired by* i srpski aspekt su u [MENU-AMIGA-RESEARCH.sr.md](MENU-AMIGA-RESEARCH.sr.md), odeljak 5.

| Korak | Šta | Oko |
| --- | --- | --- |
| 953 | Meniji sa tastature (Win+desni Alt), taster za običan meni | 0,75 č-m |
| 954 | Bogatije stavke: podmeniji koji se pune pri otvaranju, programi dodaju stavke, ikone, višestruki izbor, grupe, saveti | 1,5 č-m |
| 955 | Meniji sa senkom, 1 do 10 px i 1 do 100 %, po profilu Efekata | 1 č-m |
| 956 | Meniji po meri, izgled: stil po izgledu, razdelnici, kašnjenje, pozadina, animacija, Prefs u dve kolone | 1,5 č-m |
| 957 | Traka i traka menija se sakriju posle vremena bez upotrebe, vraćaju se na miš ili Win | 1,5 č-m |
| 958 | Providne trake umesto sakrivanja | 0,75 č-m |
| 959 | Režim fokusa u programima (Win+Shift+F) | 1 č-m |
| | **Tema 3 ukupno** | **8 č-m** |

## Tema 4: igre koriste ceo sistem (koraci 1143 do 1158)

Vlasnik, 23. decembar 2026: *„Dodaj plan za naše native igre, i osmisli kako da naše igre što više koriste mogućnosti OS-a.”* Svaka Neo igra je građanin sistema: veze se prave jednom u `neo-game.library` i svaka igra ih dobija. Pune vrste, *Inspirisano* i tabela po igrama su u [GAMES-OS.sr.md](GAMES-OS.sr.md).

| Korak | Šta | Oko |
| --- | --- | --- |
| 1143 | Profil sistema za igru (osvežavanje, profil procesora, zvuk za igre, *Ne uznemiravaj*, Traka se sklanja) | 1 č-m |
| 1144 | Igra na svom ekranu, povlači se dole na Amiga način | 1 č-m |
| 1145 | Zamrzni, sačuvaj bilo gde, vrati unazad; sejvovi u `DOCS:Games/` za DeLorean i Chronos | 1,5 č-m |
| 1146 | Svaka igra ima Lux port (na ARexx način), modovi kao skripte, *Pokaži mi* makroi | 1,5 č-m |
| 1147 | Sadržaj igre kao datatype-ovi, Smart Drop u uređivač nivoa | 1,5 č-m |
| 1148 | Dijanini saveti i Mozak kao drugari, nikad ne igraju umesto tebe | 1,5 č-m |
| 1149 | Vidžeti: dnevna zagonetka, *Ti si na potezu*, pauzirana igra na Traci | 1 č-m |
| 1150 | Muzika kroz Gramofon, medijski tasteri, tvoja muzika vodi igru | 1 č-m |
| 1151 | Drugi monitor za mapu i inventar, režim za kauč, video zid | 1 č-m |
| 1152 | Zajedno bez naloga: LAN kroz komšiluk, društvo u Razgovoru, deljenje uz pristanak, *Igraj zajedno na daljinu* | 2 č-m |
| 1153 | Događaji u Neo DOS-u i BASIC-u (`ON RECORD`), `BLANKER GAME` | 0,5 č-m |
| 1154 | Kartica dozvole po igri, ograničenje vremena za decu, pravilo *Poštene igre* | 1 č-m |
| 1155 | Igra prati izgled sistema, pokazivač, kontrast, titlove i jezik | 1 č-m |
| 1156 | *Kako je ovo napravljeno?*: izvorni kod BASIC igara u IDE-u, lekcija | 1 č-m |
| 1157 | Medalje, bez mreže, po profilu (od 24. decembra 2026 to radi korak 1385, [ACHIEVEMENTS.sr.md](ACHIEVEMENTS.sr.md)) | 0,5 č-m |
| 1158 | Oznaka *Neo native* i spisak za autore igara, provera u CI-ju | 0,5 č-m |
| | **Tema 4 ukupno** | **oko 16 č-m** |

Koraci 1143 do 1150 dolaze sa prvom turom (tema 1), ostali sa punim igrama (tema 2).

Korak 1143 (profil igre za Neo igre) koristi sistemski režim igre iz koraka 1187 ([ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)): 1187 prebacuje sistem za svaku igru, Neo, Arkadu ili Linux kutiju; 1143 dodaje ono što samo Neo igre mogu da kažu sistemu.

## Ideje iz WildOS-a i HarmonyOS-a (koraci 1191, 1198, 1199)

Vlasnik je 23. decembra 2026 prihvatio korake 1185 do 1199 (*„Sve, kako je predloženo”*); ova tri su u 1.3. Puni redovi: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), istraživanje i srpski ugao: [WILDOS-HARMONYOS.sr.md](WILDOS-HARMONYOS.sr.md).

| Korak | Šta | Oko |
| --- | --- | --- |
| 1191 | Nastavi na drugom uređaju (Quill, Putnik, Gramofon), samo između tvojih uparenih PC-jeva | 3 č-m |
| 1198 | Programi na pločici bez instalacije, samo lokalno | 2 č-m |
| 1199 | Jedan program preko zida ekrana, telefoni i tableti kao pokazivači | 4 č-m |
| | **Ukupno** | **9 č-m** |

## Tema 5: GEOS ideje za vlasnike Commodore-a (koraci 1074 do 1077)

Usvojeno 23. decembra 2026 (vlasnik: *„Prihvatamo sve”*), samo dokumentacija. Ideje G9 do G12 iz [GEOS-PROPOSAL.sr.md](GEOS-PROPOSAL.sr.md); G1 do G8 i koraci promocije su koraci 1066 do 1073, 1078 i 1079 za 1.1 i 1.2 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Ovde su jer je 1.2 skoro puna.

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko |
| --- | --- | --- | --- |
| 1074 | **Režim Strana** u Peru (G9): glavne strane, okviri teksta povezani kroz kolone i strane, tekst oko slika; šabloni za školske novine, letak i bilten kluba na ćirilici i latinici; Pero › Prikaz › Strana, Neo DOS `QUILL PAGE` | geoPublish (Berkeley Softworks, Commodore 64, 1987); GeoWrite (GeoWorks Ensemble, PC, 1990) | 3 č-m |
| 1075 | **Nacrtaj svoju formu** u Kolekciji (G10): nacrtaš karticu, popunjavaš zapise, tražiš popunjavanjem iste kartice; gotove forme za školsku biblioteku, zimnicu, klub; ređanje po srpskoj azbuci i abecedi; Kolekcija › Novo › Sopstvena forma, Neo DOS `FORM` | geoFile (Berkeley Softworks, Commodore 64, 1987, za proveru) | 1,5 č-m |
| 1076 | **Bilo koji uređaj kao pokazivač** u Prefs (G11): miš, gejmped ili džojstik, grafička tabla, dodir, menja se bez restarta, jedan drajver po uređaju u `DEVS:`; Prefs › Pokazivač, Neo DOS `POINTER <uređaj>` | GEOS ulazni drajveri za miš 1351, džojstik, svetlosnu olovku i KoalaPad (Berkeley Softworks, Commodore 64, 1986) | 1 č-m |
| 1077 | **FreeGEOS u Arkadi** (G12): opcioni paket, PC GEOS kancelarija u DOSBox-u, pokreće se iz Arkada › Klasici kancelarije; Neo srpski prevod ide upstream (787); Neo DOS `ARCADE FREEGEOS` | FreeGEOS (bluewaysw, Apache-2.0, od 2016); Breadbox Ensemble (2001. do 2009); GeoWorks Ensemble (GeoWorks, PC, 1990) | 1 č-m |
| | **Tema 5 ukupno** | | **6,5 č-m** |

## Tema 6: pravi FilmCraft i PhotoCraft sa Neo GUI-jem (koraci 1324 do 1326)

Vlasnik je tražio (24. decembar 2026): *„U 1.3 treba da ponudimo i pravi FilmCraft i PhotoCraft sa Neo GUI-jem.”* Samo dokumentacija, ništa nije kodirano. **FilmCraft** (video) i **PhotoCraft** (slike) su ArtCraft-ovi programi (storytold/artcraft, pisani u Rust-u, MIT ili Apache-2.0; u oktobru 2026. FilmCraft je bio na 0.6, a PhotoCraft na 0.7, oba alfa; proverava se ponovo pre početka rada). Neo programi su 4. decembra 2026. preimenovani u NeoFilm i NeoPhoto da se imena ne sudaraju. **Imena odlučena** (vlasnik, 24. decembar 2026): sobe se prikazuju kao **FilmCraft** i **PhotoCraft** uz *by ArtCraft*, u menijima, O programu i Pomoći.

**Nema novog Neo programa.** FilmCraft ulazi kao **soba u NeoFilm-u**, a PhotoCraft kao **soba u NeoPhoto-u**, isto kao što je Krita soba za slikanje u NeoPhoto-u (1207). Korak **1027** u 1.1 ostaje: on donosi ArtCraft programe u njihovom izgledu; ovi koraci 1.3 im daju **Neo GUI**. NeoFilm Pro (Kdenlive, 1100) takođe ostaje; provera 1101 sada pita i da li FilmCraft može da preuzme nivo Pro.

**Bez AI iz oblaka.** Isporučuje se samo lokalno uređivanje. Generativne funkcije ArtCraft Studija koje traže nalog ili model u oblaku se ne isporučuju i nisu povezane; jedini pomoćnik je offline Neo asistent (668 do 672), gde odgovara.

| Korak | Šta | DOS / GUI / BASIC | Inspirisano (izvor, platforma, godina) | Oko |
| --- | --- | --- | --- | --- |
| 1324 | **FilmCraft sa Neo GUI-jem, soba FilmCraft u NeoFilm-u**: Neo Kit prozor (`neo-ui.library`) nad FilmCraft-ovim Rust motorom, Neo traka menija gore, Jednostavan izgled i nivoi Brzo, Vođeno i Stručno (1093, 1094, 1118), tamna tema *Montažna sala*, srpska ćirilica i latinica, prečice sa Win tasterom (nijedna na Z ili Y), fajlovi kroz datatipove i Ormar, izvoz kroz video motor koraka 1097; projekti idu u Shotcut i Kdenlive i nazad kroz OpenTimelineIO (1099); srpski paket natpisa (1096) radi i ovde | NeoFilm › Soba › *FilmCraft*; `FILM ROOM FILMCRAFT fajl`; `FILM "filmcraft", fajl$` | FilmCraft (ArtCraft, Rust, 2026); Kdenlive (KDE, Linux, 2002); MovieShop (Amiga, 1990-e, za proveru) | 4 č-m |
| 1325 | **PhotoCraft sa Neo GUI-jem, soba PhotoCraft u NeoPhoto-u**: slojevi, maske i podešavanja u Neo Kit panelima, Jednostavan izgled sa glavnim radnjama napred i Stručnim nivoom na jedan klik, Neo prozori za fajlove i pomoć, olovke i table (1001, 635 do 654), srpski meniji, slike pravo iz Albuma | NeoPhoto › Soba › *PhotoCraft*; `NEOPHOTO PHOTOCRAFT fajl`; `PHOTO "photocraft", fajl$` | PhotoCraft (ArtCraft, Rust, 2026); GIMP (GNOME, Linux, 1996); ImageFX (Amiga, 1990-e, za proveru) | 3,5 č-m |
| 1326 | **Gradnja, upstream i provera**: nativna Rust gradnja prvo za x86_64 (ARM se gradi, netestirano), crtanje kroz Neo RTG i Vulkan gde može, inače u Linux kutiji; provera bez oblaka (bez naloga, bez mrežnog poziva bez pitanja); srpski prevod i Neo GUI zakrpe nude se upstream-u (787, 788); najnovije izdanje se uzima svake runde uz 732; stavka u Riznici i *Inspirisano* u O programu | Riznica › *FilmCraft i PhotoCraft*; `INSTALL ARTCRAFT`; `INSTALL "artcraft"` | Upstream kao standardan put (Neo, 787 i 788) | 1,5 č-m |
| | **Tema 6 ukupno** | | | **9 č-m** |

**Za krajnjeg korisnika:** jedan klik, *Soba › FilmCraft* ili *Soba › PhotoCraft*, otvara isti fajl u Jednostavnom izgledu. **Za stručnog korisnika:** nivo Stručno pokazuje ceo skup panela FilmCraft-a ili PhotoCraft-a i njihove prečice. **Prilagođavanje:** svaka soba čuva svoj izgled, raspored panela i set tastera po profilu (`ENVARC:film/filmcraft`, `ENVARC:photo/photocraft`). **Srpski ugao:** srpski prevod ide upstream-u ArtCraft-u, a izgled *Yugo VHS* i srpski natpisi iz 1096 su u sobi FilmCraft od prvog dana.

## Tema 7: Epski junaci, naša fantazijska strategija, i igra u mreži za sve naše igre (koraci 1359 do 1374)

Vlasnik je izabrao (24. decembar 2026, opcija A): *našu igru inspirisanu igrom Master of Magic, za 1.3, sa novim pravilima, Neo izgledom i zvukom*; istog dana: ime **Epski junaci** (EN *Epic Heroes*) sa **pravim imenima junaka srpskih epskih pesama**, i **igra preko LAN-a i interneta u 1.3 za sve naše igre**. Ceo plan, pravila i otvorena pitanja u [EPIC-HEROES.sr.md](EPIC-HEROES.sr.md). Samo dokumentacija, ništa nije kodirano. Ti si zduhač, čuvar od oluje iz srpskog folklora, koji okuplja epske junake; vremenski frontovi idu preko mape, a zduhači ih skreću, pa je grad na tuđim poljima prva svađa. Nikakav kod, podaci, tekst, slika ni zvuk originalne igre i nijedan deo bilo koje dekompilacije: ljudi koji pišu igru je ne čitaju (čista soba). Neo nikad ne isporučuje original ni njegove podatke. Epske pesme su javno dobro; naši tekstovi su naši.

| Korak | Faza | Šta | Oko |
| --- | --- | --- | --- |
| 1359 | 1 Temelj | Naša knjiga pravila SR i EN, naše `.neotbl` tabele, pravilo čiste sobe, *Inspirisano* i zasluge | 1 č-m |
| 1360 | 2 Mapa sveta | Mapa Jave (površina) i Nava (donji svet) od šestouglova, generator sa semenom, kladenci, propasti, magla, izometrijski prikaz na `neo-25dgui.library` (796) | 3 č-m |
| 1361 | 2 Mapa sveta | Gradovi, četiri resursa (hrana, dukati, snaga, ugled), zgrade, pet naroda, nemir i zavetine | 2,5 č-m |
| 1362 | 2 Mapa sveta | Vremenski frontovi, skretanje, grad na poljima, borba u oblacima | 1,5 č-m |
| 1363 | 3 Zduhač i junaci | Tvoj zduhač: rod, jedanaest poena na pet škola (Nebo, Voda, Gora, Ognjište, Nav), osobine, istraživanje i bacanje basmi | 3 č-m |
| 1364 | 3 Zduhač i junaci | **Epski junaci sa pravim imenima** (Kraljević Marko i Šarac, Miloš Obilić, Banović Strahinja, Starina Novak, Relja Krilatica, Zmaj Ognjeni Vuk, Jugovići, Kosovka devojka), jedinice, bestijarij srpskog folklora, predmeti iz kovačnice, Dijana izvidnica | 2 č-m |
| 1365 | 4 Bitke | Taktičke bitke na polju od šestouglova sa terenom i vremenom sa mape, sama bitka, povlačenje | 3,5 č-m |
| 1366 | 5 Protivnici | Računarski protivnici sa karakterom, diplomatija, Sabor, Velika oluja i tri načina pobede; samo lokalno, bez AI iz oblaka | 3 č-m |
| 1367 | 6 Izgled i zvuk | Slike u Neo stilu (naše i CC0 prerađene kroz 926), slike događaja u stilu naivne umetnosti, Gramofonova muzika sa frulom, guslama i tamburicom, oluja u prostornom zvuku (797) | 3 č-m |
| 1368 | 7 Neo BASIC | Scenariji, događaji i modovi u Neo BASIC-u, uređivač mapa i scenarija u IDE-u (928), čarobnjak *Napravi svoj scenario*, `.neogame` za Riznicu | 2 č-m |
| 1369 | 8 Završnica | Meniji, ikone, Pomoć SR i EN, tutorijal sa Dijanom, dečji blagi način, kontrole za svakoga, hot seat, testovi sa snimcima, prvo x86_64 (ARM netestiran) | 2 č-m |
| 1370 | 9 Igra u mreži, sve igre | `neo-netgame.library` na LAN-u za svaku Neo igru: sama nalazi igre, predvorje, čet, lockstep usklađivanje, povratak posle pada veze, posmatrači | 2,5 č-m |
| 1371 | 9 Igra u mreži, sve igre | Igra preko interneta bez servera kompanije: ti si domaćin ili pokreneš Neo server za igre iz Riznice, kodovi za poziv, probijanje NAT-a i sopstveni relej, šifrovane veze, bez naloga i bez oblaka; dečji profil samo uz „da” roditelja i sa prijateljima | 3 č-m |
| 1372 | 9 Igra u mreži | Igra u mreži u Epskim junacima: 2 do 6 ljudi, računarski protivnici popunjavaju mesta, potezi redom ili istovremeno, Sabor među ljudima, play by mail | 1,5 č-m |
| 1373 | 9 Igra u mreži, sve igre | Način koji odgovara svakoj Neo igri iz 924 do 971 (zajednička igra, dvoboji, stolovi za karte, kviz veče), *Igrajmo zajedno* na polici igara; svaka nova Neo igra se planira sa igrom u mreži | 3,5 č-m |
| 1374 | 10 Arkada | Donesi svoj original: korisnikova kopija igre Master of Magic radi u DOSBox-u u Arkadi u Neo okviru; Neo ne isporučuje i ne preuzima ništa od nje; dekompilacija se nikad ne koristi | 0,5 č-m |
| 1465 | 11 Omaži | **Gosti iz Zaludije u Epskim junacima** (vlasnik, 30. decembar 2026): isti likovi-omaži kao u temi 9, u srednjovekovnom ruhu: putujući trgovac sa kolicima na tri točka (*Mućke*), kafedžija koji krije svetinju u kobasici i glasnik koji sve kaže dvaput (*'Alo 'Alo!*), činovnik *Odeljenja za smešan hod* na dvoru i vitez koji ne priznaje ranu (*Leteći cirkus Montija Pajtona* i *Monty Python and the Holy Grail*), plus Jova Glasina i Vo Belko; slučajni događaji na mapi, samo našim rečima i crtežima, pod prekidačem *Šale*, blago u dečjem profilu | 0,25 č-m |
| | | **Epski junaci** 1359 do 1369 i 1372: 28 č-m; **igra u mreži za sve igre** 1370, 1371, 1373: 9 č-m; **tvoj original u Arkadi** 1374: 0,5 č-m | |
| | | **Tema 7 ukupno** | **37,75 č-m** (sa omažima 1465) |

Inspirisano: Master of Magic (SimTex, izdavač MicroProse, MS-DOS, 1994); Master of Orion (SimTex, MS-DOS, 1993); Civilization (MicroProse, 1991); Heroes of Might and Magic (New World Computing, 1995); Populous (Bullfrog, Amiga, 1989); The Battle for Wesnoth (slobodna, 2005); Kali (DOS, 1995); srpsko narodno verovanje o zduhaču (folklor); srpske epske pesme (sakupio Vuk Karadžić, 1814 do 1862). **Odgovoreno** (vlasnik, 24. decembar 2026, *„Sva tri da”*): dekompilacija `ankrh/mom-matching-decomp` ostaje potpuno podalje; original u Arkadi sa korisnikovim fajlovima je korak 1374; dečji profil ima samo blagi način ([EPIC-HEROES.sr.md](EPIC-HEROES.sr.md), odeljak 8).

**Uzori koje gledamo pre kodiranja** (vlasnik, 31. decembar 2026, pravilo *Verno uzoru*): Master of Magic (SimTex, MS-DOS, 1994) i njegov **rimejk** Master of Magic (MuHa Games, izdavač Slitherine, PC, 2022), i srodni **Master of Orion** (SimTex, MS-DOS, 1993; rimejk NGD Studios, PC, 2016) za ritam poteza, ekrane carstva i stablo istraživanja. Epski junaci se igraju kao oni: potezna mapa dva sveta, gradovi, istraživanje čini, junaci i taktičke bitke; naša pravila, izgled, imena i tekst.

## Tema 8: Neo odličja u svakoj igri (koraci 1385 i 1386)

Sistem odličja iz [ACHIEVEMENTS.sr.md](ACHIEVEMENTS.sr.md) (usvojen 24. decembra 2026) počinje u 1.0 sa `neo-trophy.library`, Vitrinom i Arenom 22: Prvi dan (1378 do 1382, 1388). U 1.3:

| Korak | Šta | Oko |
| --- | --- | --- |
| 1385 | Svaka Neo igra iz 924 do 971 i kasnije se povezuje sa `neo-trophy.library` kroz `neo-game.library`, 10 do 25 odličja po igri, svako je ikona sa imenom i kratkom rečenicom; **korak 1157 (medalje, offline) postaje ovaj korak** | 0,5 č-m (0,5 č-m iz 1157 prelaze ovde) |
| 1386 | Pokaži Vitrinu prijatelju preko LAN-a ili interneta (1370, 1371) ili kao sliku, samo ako izabereš; nikad javna lista | 0,5 č-m |

## Tema 9: Zaludija, čudna zemlja: igra odluka i avantura po Domanoviću, Nušiću i Rajsu (koraci 1453 do 1464)

Usvojeno 30. decembra 2026 (vlasnik je izabrao opciju **F, obe igre**). Ceo predlog, svet, poglavlja, krajevi, prava i *Inspired by*: [SATIRE-GAME-1.3-PROPOSAL.sr.md](SATIRE-GAME-1.3-PROPOSAL.sr.md). Obe igre žive u istoj izmišljenoj zemlji **Zaludiji** (EN *Futilia*); sve scene i rečenice su naše, dela se prepričavaju, ne citiraju; omaži *Mućkama*, *Letećem cirkusu Montija Pajtona* i *'Alo 'Alo!* samo našim rečima i pod prekidačem *Šale*.

**Izgled** (vlasnik, 31. decembar 2026): Zaludija treba da izgleda kao **Dark Seed** (Cyberdreams, MS-DOS i Amiga, 1992) i mračne moderne avanture kao Sanitarium (DreamForge, PC, 1998), The Last Door (The Game Kitchen, PC, 2013) i Kentucky Route Zero (Cardboard Computer, PC, 2013 do 2020): mračne, nadrealne, biomehaničke kancelarije i ulice, teške senke i nelagoda kao u snu ispod satire. Naša grafika u tom raspoloženju; ništa od H. R. Gigera ni iz tih igara.

| Korak | Šta | Inspired by | Oko |
| --- | --- | --- | --- |
| 1453 | **Zaludija kao zajednički svet**: mapa, mesta (Donja Čekalica, Glavograd, Žigovo, Mrtvo jezero, Poštenjak, Tamoamo), ustanove, likovi, rečnik zemlje u `РЕЧНИК`-u | Domanović, *Stradija* (1902) | 0,75 č-m |
| 1454 | **Motor priče, kartica i papira** nad `neo-game.library` i kompletom za avanture iz 968: fascikla papira, glagol *Opečati*, ton razgovora (po zakonu, preko veze, za narod), merači, Sveska Doktora iz Lozane; Neo DOS `IGRA RUN ZALUDIJA`, `IGRA RUN CUVAJTE`; Neo BASIC `SCENE`, `TALK`, `FORM`, `CARD`, `METER`, `CHOICE` | Reigns (Nerial, 2016), SCUMM (Lucasfilm, 1987) | 1,75 č-m |
| 1455 | **Avantura *Zaludija: Pisar i pečat***: prolog (dedino pismo, granica Tamoamo, okvir iz *Stradije*) i poglavlja 1 i 2 u Donjoj Čekalici (*Papir bez pečata*, *Sumnjivo lice*); omaži *Mućkama* i *'Alo 'Alo!* | Nušić, *Sumnjivo lice* (1887), The Secret of Monkey Island (1990) | 1,5 č-m |
| 1456 | Avantura, poglavlja 3 i 4 u Glavogradu (*Hodnik bez kraja*, *Ministarstvo strasti*, Marko iz Epskih junaka kao gost); omaž *Letećem cirkusu Montija Pajtona* | Domanović, *Ukidanje strasti* (1898), Day of the Tentacle (1993) | 1,25 č-m |
| 1457 | Avantura, poglavlja 5 i 6 (*Žigovo*, *Mrtvo jezero*, Poštenjak) | Domanović, *Danga* (1899), *Mrtvo more* (1902) | 1,25 č-m |
| 1458 | Avantura, poglavlje 7 (*Vođa i izbori*), četiri kraja (jedan skriven) i pisma Doktora iz Lozane | Domanović, *Vođa* (1901), Discworld (1995) | 0,75 č-m |
| 1459 | **Igra odluka *Čuvajte se sebe***, čin 1 *Stradija*: kartice, ministri utorkom, ukaz o strastima, danga | Domanović, *Stradija* (1902), Reigns (2016) | 1,25 č-m |
| 1460 | Čin 2 *Načelstvo*: sto, pečati, fioka, protekcija, inspektor, Dijana njuši | Nušić, *Protekcija* (1889), Papers, Please (2013) | 1,75 č-m |
| 1461 | Čin 3 *Narodni poslanik*: kampanja, obećanja kao kartice, rođaci posle pobede; LAN, internet (1370, 1371) i jedna tastatura za dva kandidata | Nušić, *Narodni poslanik* (1883), Democracy (Positech, 2005) | 1,75 č-m |
| 1462 | Epilog *Vođa*, Sveska Doktora iz Lozane kroz sva tri čina, krajevi igre odluka | Rajs, *Čujte Srbi!* (1928), Suzerain (2020) | 0,75 č-m |
| 1463 | **Crteži, zvuk i tekst za obe igre**: oko 30 scena avanture i palanka igre odluka (naši crteži, CC0 delovi), kafana iz 966, SR ćirilica i latinica + EN, glas Neo kao opcija, strana *Zasluge* (927) sa delima, filmom *Neka čudna zemlja* (1988) i BBC serijama | Deluxe Paint (1985) | 1,5 č-m |
| 1464 | **Za svakoga**: pomoć Vola Belka u tri stepena, blagi i dečji režim, *Neo škola* lektira (743-747), *Napravi svoju Stradiju* i *Napravi svoje poglavlje* u Neo BASIC IDE-u (928), odličja (1385), test obe igre u CI-ju (`IGRA TEST`) | Celeste režim pomoći (2018) | 0,75 č-m |
| | **Tema 9 ukupno** | | **15 č-m** |

## Veličina verzije 1.3

| Deo | Oko |
| --- | --- |
| Tema 1: alati za igre i prva tura, koraci 924 do 940 | 23,25 č-m |
| Tema 2: demoi i pune igre, koraci 941 do 949 i 960 do 971 (971 +1 č-m za gradske arene, 24. decembar 2026) | 68,25 č-m |
| Tema 3: meniji iz Amiga sveta, koraci 953 do 959 | 8 č-m |
| Provera „zadrži ili zameni” za slobodne programe za foto i video, korak 1091 ([ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), koraci 1080 do 1091; dodato 23. decembra 2026) | 0,25 č-m |
| Akteri sa komponentama za alate za igre, korak 1142 ([ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), pouke iz Blueprints-a; dodato 23. decembra 2026) | 2 č-m |
| Tema 4: igre koriste ceo sistem, koraci 1143 do 1158 | 16 č-m |
| Tema 5: GEOS ideje za vlasnike Commodore-a, koraci 1074 do 1077 | 6,5 č-m |
| Ideje iz WildOS-a i HarmonyOS-a, koraci 1191, 1198, 1199 (dodato 23. decembra 2026) | 9 č-m |
| Mozak i Pitaj Neo zajedno: tvoji paketi znanja i zajednička polica, koraci 1171 i 1172 ([BRAIN-ASKNEO.sr.md](BRAIN-ASKNEO.sr.md), 23. decembar 2026) | 2,5 č-m |
| Vajar: Blender kao opcioni 3D paket, korak 1209 ([ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), koraci 1207 do 1210, nekadašnji Pro paket; dodato 23. decembra 2026) | 2,5 č-m |
| Tema 6: pravi FilmCraft i PhotoCraft sa Neo GUI-jem, koraci 1324 do 1326 (dodato 24. decembra 2026) | 9 č-m |
| Zaključna runda pomoći za 1.3, korak 1333 (to je red pomoći od 3 č-m, sada sa brojem; 24. decembar 2026). Usvojeno 24. decembra 2026: još ideja za menije sa Amige 1341 (1,5 č-m). NBPOS u kartici pregledača 1342 (3 č-m), samo veb demo u promociji 1.3, uz napomenu da je emulacija; Neo na pravom računaru radi znatno brže, [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) koraci 1327 do 1342 | 7,5 č-m |
| Tema 7: Epski junaci, naša fantazijska strategija, 1359 do 1369 i 1372 (28 č-m), i igra u mreži za sve naše igre, 1370, 1371, 1373 (9 č-m), tvoj original u Arkadi, 1374 (0,5 č-m), gosti iz Zaludije, 1465 (0,25 č-m, 30. decembar 2026) (dodato 24. decembra 2026, [EPIC-HEROES.sr.md](EPIC-HEROES.sr.md)) | 37,75 č-m |
| Tema 8: Neo odličja u svakoj igri, 1385, 1386 (1157 prelazi u 1385; neto +0,5 č-m, dodato 24. decembra 2026, [ACHIEVEMENTS.sr.md](ACHIEVEMENTS.sr.md)) | 0,5 č-m |
| Tema 9: Zaludija, igra odluka i avantura po Domanoviću, Nušiću i Rajsu, 1453 do 1464 (dodato 30. decembra 2026, [SATIRE-GAME-1.3-PROPOSAL.sr.md](SATIRE-GAME-1.3-PROPOSAL.sr.md)) | 15 č-m |
| **1.3 ukupno** | **oko 208,5 č-m** (oko 3,7 % od 1.0, sa temom 9, 1453 do 1464, i omažima 1465, sa FilmCraft-om i PhotoCraft-om 1324 do 1326, zaključnom rundom pomoći 1333, 1341, 1342 i temom 7, 1359 do 1374); 236,75 do 281,75 č-m ako tri stavke pređu iz 1.2 |

**Sledeći slobodan korak danas: 1466** (1465 = gosti iz Zaludije u Epskim junacima; tema 9, Zaludija, uzima 1453 do 1464, 30. decembar 2026; 1442 do 1452 drže otvoreni PR-ovi #386 i #387). Ranije: **1389** (1375 do 1377 su grupe menija, a 1378 do 1388 su usvojeni koraci odličja, Arene 22: Prvi dan i prelaza mišem, [ACHIEVEMENTS.sr.md](ACHIEVEMENTS.sr.md); pre toga: **1375**) (tema 7, Epski junaci, igra u mreži i tvoj original u Arkadi, uzima 1359 do 1374, 24. decembar 2026; 1327 do 1343 su na main-u, 1344 do 1352 drže pouke iz Sente-a, PR #316, a 1353 do 1358 ideje iz AnduinOS-a, PR #319). Pre toga: 1327 (tema 6 je uzela 1324 do 1326). Starija napomena: **sledeći slobodan korak posle ove strane: 1200** (950 do 959 su meniji, tema 3 i [MENU-AMIGA-RESEARCH.sr.md](MENU-AMIGA-RESEARCH.sr.md)). Tema 4 uzima 1143 do 1158, jer su 972 do 1142 već zauzeli druge strane i otvoreni pull requestovi 23. decembra 2026, a 1159 do 1172 koraci Mozga i Pitaj Neo ([BRAIN-ASKNEO.sr.md](BRAIN-ASKNEO.sr.md)); 1173 do 1184 drže koraci Enforcer-a, a 1185 do 1199 koraci iz WildOS-a i HarmonyOS-a, pa je sledeći slobodan broj **1200**.

Vidi i: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (tabela veličina svih verzija), [GAMES.sr.md](GAMES.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [LEARNING.sr.md](LEARNING.sr.md).
