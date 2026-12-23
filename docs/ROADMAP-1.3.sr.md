# Neo Boing Platinum OS 1.3: plan i rezervisani koraci

[English](ROADMAP-1.3.md) · **Srpski** · Plan, 23. decembar 2026

Vlasnik je tražio (23. decembar 2026): *„Pripremi plan za 1.3 (rezerviši korake).”* Ova strana nosi plan za verziju 1.3 i brojeve koraka sačuvane za nju. Svaki broj rada je **procena** (1 č-m = 160 sati). Ništa sa ove strane još nije kodirano.

## Pravila za 1.3

| Pravilo | Šta znači |
| --- | --- |
| Prvo 1.2, pa 1.3 | Nova funkcija ide u 1.2 dok 1.2 ima mesta. 1.3 nosi ono što 1.2 ne može da primi. |
| Kad je 1.2 puna | Kad 1.2 pređe **oko 250 č-m** ukupno (koraci sa brojem i dogovorene stavke bez koraka), koliko su koraci sa brojem u 1.1. Danas je 1.2 oko 175 do 245 č-m (vidi ispod), pa još ima mesta. |
| Igre posle programa | Neo igre su tema verzije 1.3, jer traže da programi iz 1.0 do 1.2 prvo porastu: Neo BASIC, NeoPhoto, Produkcija u Gramofonu, Neo Vodič, Riznica i profili Mozga. |
| Rastu programi, ne nove aplikacije | Alati za igre žive u programima koji postoje: uređivač u Neo BASIC IDE-u, filter za izgled u NeoPhoto-u, polica u Arkadi. |
| DOS, GUI i BASIC | Svaka mogućnost igara dostupna je iz Neo DOS-a, iz prozora i iz Neo BASIC-a. |
| Meniji | Svaka igra dobija ikonu u Arkadi i stavku u Neo meni › Igre › Neo igre i u padajućem meniju Arkada › Neo igre. |
| Tasteri | Win se u tekstu piše *Win*. **Nijedna prečica i nijedan podrazumevani taster u igri na Z ili Y** (menjaju mesta između srpskog i engleskog rasporeda). Podrazumevani tasteri: strelice ili W A S D za kretanje, Space za glavnu radnju, Ctrl za drugu, Esc ili P za pauzu. |
| SR i EN | Svaka igra, meni i strana pomoći na srpskom (ćirilica i latinica) i engleskom od prvog builda. |

## Koliko je 1.2 puna danas

| Deo verzije 1.2 | Oko |
| --- | --- |
| Koraci sa brojem u tabeli veličina u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) | 77,5 č-m |
| Dodato ispod te tabele: 794, 799, 800, 803, 804 (15,5), 838, 839 i 846 (6), 873 (1,5), 892 i 893 (4) | 27 č-m |
| Primene Mozga iz koraka 901 do 918 za 1.2 (otvoren PR #275) | 7 č-m |
| Dogovorene stavke bez koraka (promena jezika uživo, Neo Studio, Neo Oživi, ReactOS kutija, Lite na telefonima, izvoz za Android i iOS, Gecko i Chromium, stavka za Steam) | 64 do 131 č-m |
| **1.2 ukupno** | **oko 175 do 245 č-m**, tik ispod granice od 250 č-m |

Dakle 1.2 je skoro puna. Od sada velika nova funkcija (više od oko 5 č-m) ide u 1.3; male još mogu u 1.2 dok je ispod granice.

## Tema 1: Neo igre (koraci 924 do 940)

Igre na nivou nezavisnih (indie) studija, napravljene u samom Neu, u **Neo BASIC-u** (male igre i primeri za učenje) i u **Rust-u** (veće), sa slikama i zvukom samo iz **CC0 i slobodnih licenci**, prerađenim u Neo izgled. **Open Games Pack** iz 1.0 (koraci 560 do 565) i njegovi nativni portovi u 1.1 (koraci 566 do 571, [GAMES.sr.md](GAMES.sr.md)) su uzor: 1.3 koristi njihov SDL sloj, taster za zamrzavanje, snimanje i strane *Kako se igra* umesto da ih pravi ponovo.

### Prva tura: zagonetka, platformer i pucačina

| Igra (radno ime) | Žanr | Pravi se u | Srpski ugao | Inspired by |
| --- | --- | --- | --- | --- |
| **Dijanin trag** (EN *Dijana's Trail*) | Zagonetka: okreći pločice da trag mirisa dovede baseta Dijanu do kosti; u kasnijim nivoima još pasa, mostovi i jednosmerne pločice | Neo BASIC (i primer za učenje) | Nivoi nose imena beogradskih ulica i parkova; saveti ćirilicom i latinicom | Pipe Mania (The Assembly Line, Amiga, 1989), Lemmings (DMA Design, Amiga, 1991) |
| **Šumski Bane** (EN *Forest Bane*) | 2D platformer, igra koja već postoji u [GAMES.sr.md](GAMES.sr.md) bez koraka; ovde dobija korake | Rust na `neo-game.library` | Svetovi na Fruškoj gori, Tari, u Đerdapskoj klisuri i na Staroj planini, domaće životinje kao prijatelji i protivnici | Giana Sisters (Time Warp, Amiga i C64, 1987), SuperTux (slobodna, Linux, 2003) |
| **Sputnik 89** (radno ime) | Pucačina sa bočnim pomeranjem u Osternostalgie izgledu | Rust na `neo-game.library` | Istočnoevropski svemirski stil, ekran za start kao na Galaksiji, uskršnje jaje SPUTNIK iz koraka 417 raste u igru | Project-X (Team17, Amiga, 1992), Chromium B.S.U. (slobodna, Linux, 2000) |

Warblade Neo ostaje van dok licenca ne postoji ([GAMES.sr.md](GAMES.sr.md)). Kristal i njegov režim Dragulji (korak 801) imaju svoj plan.

### Koraci

| Korak | Šta | Inspired by | Oko |
| --- | --- | --- | --- |
| 924 | **`neo-game.library`**: petlja igre na stalnih 60 Hz, sprajtovi, mape pločica, pomeranje, sudari, čestice, zvuk kroz `neo-ahi.library`, džojped, pauza, snimanje u `DOCS:Games/`; u `LIBS:` kao svaki deljeni deo | AMOS (Europress, Amiga, 1990), Blitz Basic 2 (Acid Software, Amiga, 1993), SDL (1998) | 2,5 č-m |
| 925 | **Naredbe za igre u Neo BASIC-u** (`SPRITE`, `TILES`, `HIT`, `PAD`, `SCORE`, dvojezično kao korak 815) i **Neo DOS** `IGRA LIST`, `IGRA RUN <ime>`, `IGRA SCORES` (EN `GAME`) | AMOS (1990), PICO-8 (Lexaloffle, 2015) | 1,5 č-m |
| 926 | **Prerada u Neo izgled**: NeoPhoto › Filteri › *Neo izgled za igru* i `ASSETS RESTYLE`: Neo paleta, tamna kontura, razmera piksela 1x, 2x, 4x, Dijanine boje, paleta izabranog izgleda kao opcija | Grafx2 (slobodan, 1996), palete Deluxe Painta (Electronic Arts, Amiga, 1985) | 2 č-m |
| 927 | **Provera licenci i zasluge**: `ASSETS IMPORT` i `ASSETS CHECK` primaju samo CC0, CC-BY, CC-BY-SA, OFL i fajlove spojive sa GPL-om, čuvaju adresu izvora, autora i licencu svakog fajla, same pišu stranu *Zasluge* u igri; provera radi u CI-ju. Izvori: Kenney (CC0), OpenGameArt (filteri CC0 i CC-BY), Quaternius (CC0), Freesound (CC0), Liberated Pixel Cup (CC-BY-SA, GPL) | Debian smernice za slobodan softver (1997), REUSE (FSFE, 2017) | 0,5 č-m |
| 928 | **Uređivač pločica i nivoa** u Neo BASIC IDE-u (pored uređivača prozora iz koraka 866): crtaj pločice, postavljaj predmete, probaj nivo jednim tasterom (F5) | Tiled (2008), AMOS TOME (1990) | 2 č-m |
| 929 | **Dijanin trag**, zagonetka (vidi tabelu gore): 60 nivoa, dugme za savet, dečji režim bez sata | Pipe Mania (1989) | 2 č-m |
| 930 | **Šumski Bane**, platformer: četiri sveta, glavni protivnik u svakom, kontrolne tačke, blagi režim | Giana Sisters (1987) | 3 č-m |
| 931 | **Sputnik 89**, pucačina: pet etapa, oružja za skupljanje, režim za dva igrača na jednoj tastaturi, CRT izgled kao opcija | Project-X (1992) | 2,5 č-m |
| 932 | **Polica Neo igre** u Arkadi i **najbolji rezultati** po profilu (`ENVARC:` svakog profila; dečji profil ima svoju listu i nema rezultata preko mreže) | ekrani Hall of Fame (arkadne mašine, 1980-ih) | 0,5 č-m |
| 933 | **Kontrole za svakoga**: svaki taster ili dugme džojpeda može da se premesti (podrazumevano nikad na Z ili Y), spori režim, palete za daltoniste, režim sa jednim dugmetom, režim bez bleskanja | Xbox Adaptive Controller (Microsoft, 2018), režim pomoći u igri Celeste (2018) | 1 č-m |
| 934 | **Zvuk i muzika**: CC0 efekti; muzika napravljena u Produkciji Gramofona sa CC0 semplovima iz koraka 872; vlasnikova LTDFM muzika samo uz pisani dogovor | Protracker (Amiga, 1990), SFXR (2007) | 1 č-m |
| 935 | **Napravi svoju igru**: čarobnjak Neo Vodiča (korak 852) sa tri šablona (zagonetka, platformer, pucačina) koji otvara igru koja radi u Neo BASIC IDE-u, plus serija lekcija u *Učenju sa Neom* ([LEARNING.sr.md](LEARNING.sr.md)) | Game Maker (1999), Scratch (MIT, 2007) | 1,5 č-m |
| 936 | **Pakovanje i deljenje**: igra postaje paket `.neogame` na polici Riznice (korak 879); deli se samo kroz BBBS, čet ili Hive i samo uz jasan pristanak autora | itch.io (2013), Aminet (1992) | 1 č-m |
| 937 | **Testovi igara u CI-ju**: snimljena partija se ponavlja sličicu po sličicu (`IGRA TEST`), rezultat mora da se poklopi; budžet brzine iz koraka 919 pokriva i igre | ponovljive partije (Doom demoi, id Software, 1993) | 0,5 č-m |
| 938 | **ARM i dodir**: kontrole na ekranu za radni sto na dodir iz koraka 693, buildovi za Raspberry Pi 5; netestirano dok ARM tester ne javi | kontrole na dodir na Androidu (2010-e) | 1 č-m |
| 939 | **Zajedničko sa Open Games Pack-om**: jedan SDL sloj (566), taster za zamrzavanje, snimanje u `DOCS:Games/` za DeLorean i strane *Kako se igra* (571) služe i portovima i Neo igrama, pa se ništa ne pravi dvaput | HaikuPorts (2010-e) | 0,5 č-m |
| 940 | **Plan za drugu turu**: izbor sledeća tri žanra (predlog: trka odozgo, ritam igra na taktu Gramofona, igra na tabli ili kartama) i njihovi koraci posle 949 | | 0,25 č-m |
| | **Igre ukupno** | | **oko 23,25 č-m** |

## Sačuvano za ono što 1.2 ne može da primi (koraci 941 do 949)

Ovih devet brojeva je rezervisano i danas su prazni. Kad 1.2 pređe granicu od 250 č-m, sledeće velike stavke prelaze ovde ovim redom i dobijaju ove brojeve, svaka sa svojom procenom:

| Red | Stavka koja je sada u 1.2 bez koraka | Oko |
| --- | --- | --- |
| 1 | Neo Studio, Cut i Broadcast | 20 do 40 č-m |
| 2 | Lite na telefonima (eksperimentalno) | 15 do 30 č-m |
| 3 | Izvoz iz Neo Studija za Android i iOS | 10 do 20 č-m |

Ništa ne prelazi dok vlasnik ne kaže.

## Veličina verzije 1.3

| Deo | Oko |
| --- | --- |
| Igre, koraci 924 do 940 | 23,25 č-m |
| Sačuvani koraci 941 do 949 | 0 danas; 45 do 90 č-m ako sve tri stavke gore pređu iz 1.2 |
| **1.3 ukupno** | **oko 23 č-m danas** (oko 0,4 % od 1.0), do oko 113 č-m (oko 2 %) sa premeštenim stavkama |

**Sledeći slobodan korak posle ove strane: 950.**

**Predlog (23. decembar 2026), još bez brojeva koraka:** još igara (imenovane igre bez verzije, pet novih) i demoi 2.5D i 3D motora koji rastu u pune igre, oko 54 č-m: [GAMES-1.3-PROPOSAL.sr.md](GAMES-1.3-PROPOSAL.sr.md).

Vidi i: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (tabela veličina svih verzija), [GAMES.sr.md](GAMES.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [LEARNING.sr.md](LEARNING.sr.md).
