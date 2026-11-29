# Neo BASIC: najbolje iz SuperBASIC-a i njegovih Toolkit-ova, NextBASIC-a i BASIC-a 65

[English](NEO-BASIC.md) · **Srpski** · Plan, 29. novembar 2026.

Neo BASIC je prvi jezik NBPOS-a: pokreće se u prozoru, dete može da otkuca `PRINT "Zdravo"` i pritisne Enter, a odrastao može u istom prozoru da napiše pravi program. Jezgro mu je SmallBASIC ([APP-NAMES.sr.md](APP-NAMES.sr.md)). Ova strana planira šta uzima iz BASIC-a koje su korisnici decenijama poboljšavali: **SuperBASIC** sa Sinclair QL-a sa **Toolkit II** i Toolkit-ovima zajednice, **SMSQ/E SBASIC**, **NextBASIC** sa ZX Spectrum Next-a i **BASIC 65** sa MEGA65. Sve je **[lite]**: samo softver, na običnim x86_64 i ARM računarima.

**Pravilo** (Vojin, 28. novembar 2026): bez novih programa. Svaka ideja na ovoj strani daje Neo BASIC-u (ili programu sa kojim već razgovara) više posla. Uređivač sprajtova nije nova aplikacija: `SPRITE EDIT` otvara režim pikselske umetnosti u PhotoCraft-u. „Zamrzivač” nije nova aplikacija: to je taster u Neo BASIC-u i u Arkadi.

Zasluge navodimo što poštenije možemo; gde detalj originala još treba proveriti, red to i kaže.

## Odakle su ideje

| Izvor | Platforma, godina | Ko | Napomena |
| --- | --- | --- | --- |
| **SuperBASIC** | Sinclair QL, 1984 | Jan Jones, Sinclair Research | Procedure sa parametrima, petlje sa imenom, `SELect`, sečenje stringova, ključne reči koje smeš da skratiš. Nije Microsoft BASIC |
| **Toolkit II** | Sinclair QL, od 1986. (priručnik do V2.13) | Tony Tebby, QJump | Oko 115 ključnih reči: fajlovi, folderi, poslovi, formatiranje, greške, uređivač. Izvor: priručnik za Toolkit II (sinclairql.net, DJW biblioteka) |
| **SMSQ/E SBASIC** | QL kompatibilni (Atari ST/QL, QXL, QPC, Q40, Q68), od 1990-ih | Tony Tebby, kasnije zajednica (otvoren kod) | Svaki SBASIC program može biti zaseban posao; Toolkit II ugrađen; `WHEN ERRor` radi kako treba (detalje treba proveriti) |
| **Toolkit-ovi zajednice** | Sinclair QL, od 1980-ih do danas | DIY Toolkit (Simon Goodwin, QL World), Turbo Toolkit, TinyToolkit, Minerva, DJToolkit, Math Package | Indeks priručnika *SBASIC/SuperBASIC Reference Manual Online* (superbasic-manual.readthedocs.io). Iz kog Toolkit-a je koja reč treba proveriti za svaku reč |
| **NextBASIC** | ZX Spectrum Next, od 2017. (1. izdanje priručnika 2020) | Garry Lancaster | Proširuje Sinclair BASIC (Nine Tiles, 1982); nije Microsoft BASIC. Provereno u priručniku: meni Edit, prenumerisanje sa referencama, 32/64/85 kolona, podeljeni uređivač, kursor u boji režima. Ostatak spiska ispod treba proveriti u poglavljima od 3. nadalje |
| **BASIC 65** | MEGA65, od 2020. | Tim MEGA65, iz Commodore 65 BASIC-a 10 (1991) | Proširuje Commodore BASIC, koji potiče iz **Microsoft** 6502 BASIC-a (1977). Većina struktura već postoji u Commodore 128 BASIC-u 7.0 (1985). Knjiga MEGA65 nije mogla da se pročita odavde, pa redove za BASIC 65 treba proveriti |

Na pitanje „da li su poboljšavali Microsoft BASIC?”: MEGA65 jeste (Commodore BASIC je Microsoft BASIC koji je Commodore proširio); Spectrum Next i QL nisu, oni su proširili Sinclair-ove sopstvene BASIC-e.

## 1. Struktura (jezik)

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B1 | **`DEFine PROCedure ime(a, b)` ... `END DEFine`** | Procedura sa imenom i parametrima, poziva se imenom kao ugrađena naredba: `nacrtaj_kucu 10, 20`. `DEFine FuNction povrsina(s, v)` vraća vrednost sa `RETurn`. Prihvataju se i kratki oblici `DEF PROC`, `DEFPROC ... ENDPROC` i `PROC ime`, pa rade listinzi sa sva tri računara | SuperBASIC (Sinclair QL, 1984); NextBASIC `DEFPROC`/`ENDPROC` (ZX Spectrum Next, detalje treba proveriti); BBC BASIC `DEF PROC` (Acorn, 1981) | QBasic `SUB` (1991) |
| B2 | **`LOCal`** | Promenljive i nizovi koji žive samo unutar procedure | SuperBASIC `LOCal` (1984); NextBASIC `LOCAL` (treba proveriti) | BBC BASIC `LOCAL` |
| B3 | **Parametri po referenci i po vrednosti** | Parametar koji je promenljiva procedura menja; `(x)` u zagradi predaje samo vrednost. `PARTYP`, `PARUSE`, `PARNAM$`, `PARSTR$` kažu proceduri šta je dobila (broj, string, niz, ime) | SuperBASIC (1984); Toolkit II `PARTYP`, `PARUSE`, `PARNAM$`, `PARSTR$` (QJump, od 1986) | Pascal `var` parametri |
| B4 | **Petlje sa imenom: `REPeat ime` ... `END REPeat ime`, `EXIT ime`, `NEXT ime`** | Petlja ima ime, pa `EXIT spoljna` napušta pravu petlju, a `NEXT spoljna` počinje njen sledeći krug, i duboko iznutra. `FOR` petlja može posle `NEXT` da ima blok koji se izvršava samo kad se petlja završi normalno (SuperBASIC epilog) | SuperBASIC `REPeat`/`EXIT`/`NEXT` i epilozi petlji (1984) | oznake petlji u Adi i Rust-u |
| B5 | **`DO` ... `LOOP WHILE` / `LOOP UNTIL`, `REPEAT` ... `UNTIL`, `WHILE` ... `WEND`, `EXIT`** | Petlje poznate iz drugih BASIC-a, kao sinonimi za B4, pa listing sa Commodore-a ili Spectrum Next-a radi kakav jeste | Commodore BASIC 7.0 `DO`/`LOOP`/`EXIT` (C128, 1985), zadržano u BASIC-u 65 (MEGA65, 2020, treba proveriti); NextBASIC `REPEAT`/`WHILE`/`REPEAT UNTIL` (treba proveriti) | QBasic `DO`/`LOOP` (1991) |
| B6 | **`FOR` sa spiskom i opsezima** | `FOR i = 1 TO 5, 10, 20 TO 30 STEP 2`: jedna petlja preko više opsega i pojedinačnih vrednosti | SuperBASIC `FOR` sa opsezima (1984) | Python `for x in [...]` |
| B7 | **`SELect ON x` ... `= 1 TO 9` ... `= REMAINDER` ... `END SELect`** | Izbor po vrednosti ili opsegu, sa `REMAINDER` za „sve ostalo”; radi i sa stringovima | SuperBASIC `SELect ON` (1984) | QBasic `SELECT CASE` (1991) |
| B8 | **`IF` ... `ELSE` ... `END IF` u više redova; blokovi `BEGIN` ... `BEND`** | Dugi `IF` blokovi; `BEGIN`/`BEND` drži grupu redova zajedno posle jednorednog `IF ... THEN` | SuperBASIC `END IF` (1984); Commodore BASIC 7.0 `BEGIN`/`BEND` (1985), u BASIC-u 65 (treba proveriti) | |
| B9 | **Sečenje sa `TO`** | `ime$(1 TO 3)`, `ime$(5 TO)`, `a(2 TO 4)`: deo stringa ili niza, i sa leve strane `=`. `LEFT$`, `MID$`, `RIGHT$` ostaju za stare listinge | Sečenje stringova i nizova u SuperBASIC-u (1984), po Sinclair ZX81/Spectrum BASIC-u (1981, 1982) | Python isečci |
| B10 | **Ključne reči koje smeš da skratiš, prikazane velikim slovima** | `DEFine PROCedure` može da se otkuca `def proc`; listing uvek pokazuje dugu reč sa kratkim delom velikim slovima, pa dete vidi koja slova su dovoljna. Isto i za srpske ključne reči (`DEFiniši PROCeduru`), iz jezičkog paketa | Prikaz ključnih reči u SuperBASIC-u (1984) | AmigaDOS šabloni; skraćenice u Vim-u |
| B11 | **Celobrojne promenljive i brzi celobrojni računi** | `broj%` je ceo broj; `%` ispred izraza (`%a+b*2`) traži brzu, samo celobrojnu aritmetiku. Celobrojne `FOR` petlje | SuperBASIC `%` celi brojevi (1984); NextBASIC celobrojni izrazi `%` (provereno: 26 celobrojnih promenljivih u Next priručniku); SMSQ/E celobrojni `FOR` (treba proveriti) | |
| B12 | **Duga imena, imena u Unicode-u** | Imena bilo koje dužine, na bilo kom jeziku: `brojač`, `površina_kuće` | SuperBASIC duga imena (1984); SMSQ/E (treba proveriti) | moderni jezici |
| B13 | **Oznake umesto brojeva redova** | Brojevi redova nisu obavezni. `GO TO`, `GO SUB` i `RESTORE` primaju oznaku (`@pocetak`) ili broj, pa stari listinzi i dalje rade | NextBASIC oznake redova (treba proveriti); procedure u SuperBASIC-u zamenile su većinu `GO SUB` (1984) | BBC BASIC V (Acorn Archimedes, 1987) |

## 2. Greške

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B14 | **`WHEN ERRor` ... `END WHEN`** | Blok koji se izvršava kad se greška desi bilo gde ispod njega; može da pročita grešku i onda `RETRY` za ponavljanje reda, `CONTINUE` za nastavak posle njega, ili da stane sa porukom | SuperBASIC `WHEN ERRor` (osmišljen 1984, radi od Minerve i SMSQ/E; detalje treba proveriti) | `try`/`catch` |
| B15 | **`ERNUM`, `ERLIN`, `REPORT`, `RETRY`, `CONTINUE`** | Broj i red greške; `REPORT` je ispisuje rečima na jeziku korisnika; `RETRY` i `CONTINUE` primaju red ili oznaku | Rukovanje greškama u Toolkit II (QJump, od 1986) | |
| B16 | **`ERR_NF`, `ERR_EX`, `ERR_DF` ...** | Da/ne funkcije za svaku vrstu greške („nije nađeno”, „već postoji”, „disk pun”), pa se kod čita kao rečenica: `IF ERR_NF THEN PRINT "Nema tog fajla"` | Toolkit II funkcije `ERR_xx` (QJump, od 1986; `ERR_DF` provereno, ostale treba proveriti) | |
| B17 | **`TRAP @oznaka` / `RESUME`, `ON ERROR GO TO`** | Način Commodore-a i Microsoft-a, za stare listinge: skok na oznaku kod greške, pa `RESUME` ili `RESUME NEXT` | Commodore BASIC 7.0 `TRAP`/`RESUME` (1985), u BASIC-u 65 (treba proveriti); Microsoft BASIC `ON ERROR GOTO` (1980-te); NextBASIC `ON ERROR` (treba proveriti) | |
| B18 | **`HELP` posle greške** | Posle greške `HELP` pokazuje red sa označenim pogrešnim delom, kaže običnim rečima šta nije u redu i nudi Dijanin savet | Commodore BASIC 7.0 `HELP` (1985), u BASIC-u 65 (treba proveriti); NextBASIC crveni znak greške u kursoru (provereno) | poruke kompajlera za Elm i Rust |

## 3. Fajlovi i kanali

Neo BASIC sa fajlovima razgovara kroz numerisane **kanale**, kao SuperBASIC. Putanje su Neo DOS putanje sa logičkim imenima (`POSAO:Pisma/`), pa Neo BASIC i Neo DOS vide iste diskove ([NEO-DOS.sr.md](NEO-DOS.sr.md)).

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B19 | **`OPEN_IN`, `OPEN_NEW`, `OPEN_OVER`, `OPEN_DIR`, `OPEN`, `CLOSE`** | Otvara fajl za čitanje, nov fajl (greška ako postoji), fajl za prepisivanje, folder za listanje, ili za čitanje i pisanje; `CLOSE` bez kanala zatvara sve | SuperBASIC `OPEN` (1984); Toolkit II `OPEN_IN`, `OPEN_NEW`, `OPEN_OVER`, `OPEN_DIR` (QJump, od 1986) | |
| B20 | **`FOPEN`, `FOP_IN`, `FOP_NEW`, `FOP_OVER`, `FOP_DIR`** | Ista otvaranja kao funkcije: vraćaju kanal, ili negativan kod greške umesto da zaustave program. `FTEST` proverava fajl bez otvaranja | Toolkit II (QJump, od 1986) | C `fopen` koji vraća NULL |
| B21 | **`FLEN`, `FTYP`, `FDAT`, `FXTRA`, `FNAME$`, `FUPDT`, `FBKDT`** | Podaci o fajlu: dužina, vrsta, dodatni podaci, ime, poslednja izmena, poslednja rezervna kopija. U Neo-u čitaju i Datatypes (šta fajl jeste) | Podaci o fajlu u Toolkit II (QJump, od 1986); `FBKDT` iz kasnijih Toolkit-ova (treba proveriti) | |
| B22 | **`BGET`, `BPUT`, `GET`, `PUT`, `FPOS`, `TRUNCATE`, `FLUSH`** | Direktan pristup: čitanje ili pisanje bajtova ili vrednosti na nekom mestu, pitanje za mesto, skraćivanje fajla, upis bafera odmah | Direktan pristup u Toolkit II (QJump, od 1986) | |
| B23 | **`DATA_USE`, `PROG_USE`, `DEST_USE`, `DLIST`, `DDOWN`, `DUP`, `DNEXT`** | Podrazumevani folderi za podatke, programe i kopije, i kretanje gore-dole po stablu. U Neo-u su tanko lice Neo DOS naredbi `CD` i `ASSIGN` | Podrazumevani folderi u Toolkit II (QJump, od 1986) | Neo DOS `ASSIGN` ([NEO-DOS.sr.md](NEO-DOS.sr.md), D1) |
| B24 | **`WDIR`, `WSTAT`, `WCOPY`, `WDEL`, `WREN`** | Rad sa fajlovima po šablonu koji pita za svaki fajl: „Kopiram Pismo1.txt? Da, Ne, Sve, Kraj”. Šabloni su Neo DOS `#?` šabloni | Naredbe sa džokerima u Toolkit II (QJump, od 1986) | Neo DOS `#?` ([NEO-DOS.sr.md](NEO-DOS.sr.md), D3) |
| B25 | **`COPY`, `COPY_O`, `COPY_N`, `COPY_H`, `DELETE`, `RENAME`, `SPL`, `SPLF`** | Kopiranje (pita, prepisuje, bez zaglavlja, sa zaglavljem), brisanje, preimenovanje, štampa u pozadini | Toolkit II (QJump, od 1986) | |
| B26 | **`CHANNELS`** | Spisak svih otvorenih kanala: broj, na šta pokazuje, mesto | `CHANNELS` iz jednog QL Toolkit-a (indeks SuperBASIC priručnika; iz kog Toolkit-a treba proveriti) | `lsof` |
| B27 | **`FSERVE`, `NFS_USE`** | Deli fajlove ovog računara sa drugim NBPOS računarom i daje mrežnom disku kratko ime. U Neo-u ovo ide preko Neo mrežnog diska i Brave | Mrežni server fajlova u Toolkit II (QJump, od 1986) | Neo mrežni disk ([ADVANCED.sr.md](ADVANCED.sr.md)) |

## 4. Tekst, brojevi i formatiranje

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B28 | **`PRINT_USING`** | Ispis u zadatom obliku: `PRINT_USING "Ukupno: ####.## din", zbir` | Toolkit II `PRINT_USING` (QJump, od 1986) | Microsoft BASIC `PRINT USING` (1970-te) |
| B29 | **`FDEC$`, `IDEC$`, `CDEC$`, `FEXP$`** | Broj kao tekst sa zadatim brojem decimala, skaliran, sa razdvajačem hiljada (po jeziku korisnika: `1.234,50` na srpskom), ili u eksponencijalnom obliku | Funkcije za format u Toolkit II (QJump, od 1986) | |
| B30 | **`HEX$`, `BIN$`, `HEX`, `BIN`** | Brojevi u heksadecimalni ili binarni tekst i nazad | Toolkit II (QJump, od 1986) | |
| B31 | **`INSTR`** | Traži tekst u tekstu: `IF "ana" INSTR ime$ THEN ...` (SuperBASIC ga piše kao operator), i `INSTR(tekst$, deo$)` kao funkcija za druge listinge. `INSTR_CASE` ne gleda velika i mala slova | SuperBASIC operator `INSTR` (1984); `INSTR_CASE` iz jednog Toolkit-a (treba proveriti) | |
| B32 | **`FILL$`** | `FILL$("-", 40)`: string od jednog dela ponovljenog više puta | SuperBASIC `FILL$` (1984) | |
| B33 | **`UPPER$`, `LOWER$`, `TRIM$`, `PAD$`** | Velika i mala slova (tačno za srpsku latinicu i ćirilicu, i za `Lj` i `Dž`), skidanje razmaka, dopuna do širine. `LOWER$` i `UPPER$` prate imena iz Toolkit-ova (treba proveriti); `PAD$` i `TRIM$` su Neo-ovi | QL Toolkit-ovi `LOWER$`, `UPPER$` (indeks SuperBASIC priručnika, treba proveriti) | |
| B34 | **`DATE$`, `DAY$`, `CLOCK`, `ALARM`** | Datum i dan rečima na jeziku korisnika; `CLOCK` stavlja mali sat u prozor; `ALARM 7,30` zvoni u 7:30 | SuperBASIC `DATE$`, `DAY$` (1984); Toolkit II `CLOCK`, `ALARM` (QJump, od 1986) | |

## 5. Programi kao zadaci

Neo BASIC program koji radi je **zadatak** kao i svaki drugi, vidi se u Domaru i u Neo DOS naredbi `TASKS` ([TASKS.sr.md](TASKS.sr.md)).

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B35 | **Svaki program svoj zadatak** | Dva Neo BASIC programa rade u isto vreme, svaki u svom prozoru i sa svojim interpreterom; ako jedan padne, drugi radi dalje | SMSQ/E SBASIC: svaki SBASIC program zaseban posao (1990-te, detalje treba proveriti) | |
| B36 | **`EX`, `EW`, `ET`** | Pokreni drugi program i nastavi (`EX`), pokreni ga i čekaj (`EW`), ili ga pokreni zaustavljenog za dibager (`ET`); kanali mu mogu biti ulaz i izlaz | Toolkit II `EX`, `EW`, `ET` (QJump, od 1986) | Unix `&`, `wait` |
| B37 | **`JOBS`, `RJOB`, `SPJOB`, `AJOB`; `JOB$`, `PJOB`, `OJOB`, `NXJOB`** | Spisak zadataka, uklanjanje jednog, postavljanje prioriteta, buđenje; i funkcije za ime, prioritet, vlasnika i sledeći u stablu. Ista pravila kao u Domaru: diraš samo svoje zadatke | Upravljanje poslovima u Toolkit II (QJump, od 1986) | Domar, Neo DOS `CHANGETASKPRI` ([NEO-DOS.sr.md](NEO-DOS.sr.md)) |
| B38 | **`EXTRAS`, `TK2_EXT`** | `EXTRAS` nabraja svaku naredbu i funkciju koju Neo BASIC zna, sa paketom proširenja; `TK2_EXT` vraća Toolkit II značenje reči koju je drugi paket promenio | Toolkit II `EXTRAS`, `TK2_EXT` (QJump, od 1986) | |
| B39 | **Paketi proširenja** | Nove naredbe dolaze u paketima iz Riznice (grafički paket, zvučni paket, paket za QL kompatibilnost), potpisane i u sandboksu, nikad kao sirov mašinski kod. Ovde završava QL-ov `LRESPR`, u bezbednom obliku | Toolkit II `LRESPR` i mnogi QL Toolkit-ovi (od 1980-ih) | Python paketi |
| B40 | **`FREE_MEM`; `BUFFER`** | Koliko memorije program još sme da koristi; `BUFFER` je bezbedan blok bajtova za `BGET`/`BPUT`. Nema `PEEK`/`POKE` u sistem: ideje iz Toolkit II `ALCHP`/`RECHP` postaju `BUFFER` | Toolkit II `FREE_MEM`, `ALCHP`, `RECHP` (QJump, od 1986) | |

## 6. Matrice

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B41 | **`MATADD`, `MATSUB`, `MATMULT`, `MATTRN`, `MATINV`, `MATIDN`, `MATSUM`, `MATMAX`, `MATMIN`, `MATMEAN`, `MATSEQ`, `MATRND`** | Račun nad celim nizom: sabiranje, oduzimanje, množenje, transponovanje, inverzija, jedinična matrica, zbir, najveći, najmanji, prosek, niz brojeva, nasumično punjenje. Dobro za školsku matematiku (Neo Škola) i za igre | QL Math Package (imena iz indeksa SuperBASIC priručnika, koji navodi i `MATPROD`, `MATPLOT`, `MATREAD`, `MATINPUT`, `MATEQU`, `MATCOUNT`, `MATDEV`; autora i godinu paketa treba proveriti) | Dartmouth BASIC `MAT` (1964), NumPy |

## 7. Slike i zvuk (prvo za decu)

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B42 | **`SPRITE`, `MOVSPR`, `SPRITE EDIT`** | Pokaži malu sliku koja se sama kreće (`MOVSPR 1, 90#2`: smer 90, brzina 2) i javlja kad dodirne drugu. `SPRITE EDIT 1` otvara **režim pikselske umetnosti u PhotoCraft-u** ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md), E3) na tom sprajtu, bez posebnog uređivača | Commodore BASIC 7.0 `SPRITE`, `MOVSPR`, uređivač sprajtova `SPRDEF` (C128, 1985), u BASIC-u 65 (treba proveriti); NextBASIC `SPRITE` (treba proveriti) | Scratch (2007) |
| B43 | **`LAYER`, `TILE`, `PALETTE`** | Crtanje po slojevima (pozadina, pločice, sprajtovi, tekst), nivo od pločica, menjanje boja palete za kruženje boja | NextBASIC `LAYER`, `TILE`, `PALETTE` (ZX Spectrum Next, treba proveriti) | PICO-8 (2015) |
| B44 | **`PAPER`, `INK`, `STRIP`, `BORDER`, `WINDOW`, `CSIZE`, `CURSEN`, `CURDIS`, `CHAR_USE`, `CHAR_INC`** | QL reči za ekran: papir (pozadina), mastilo (tekst), traka (iza jednog reda), okvir prozora; veličina prozora; veličina slova; kursor uključen i isključen; drugi font i razmak slova. Boje mogu biti osam QL boja ili bilo koja boja. U temi **ICE Look** ([THEMES.sr.md](THEMES.sr.md)) prozor za ispis izgleda kao QL prozor | SuperBASIC `PAPER`, `INK`, `STRIP`, `BORDER`, `WINDOW`, `CSIZE` (1984); Toolkit II `CURSEN`, `CURDIS`, `CHAR_USE`, `CHAR_INC` (QJump, od 1986) | Spectrum `PAPER`, `INK`, `BORDER` (1982) |
| B45 | **`LINE`, `CIRCLE`, `ELLIPSE`, `ARC`, `FILL`, `BOX`, `PAINT`, `SCALE`, `TURN`, `MOVE`, `PENUP`, `PENDOWN`** | Crtanje u sopstvenoj razmeri, i grafika kornjače (`TURN`, `MOVE`) za najmlađe | SuperBASIC grafika i naredbe kornjače (1984); Commodore BASIC 7.0 `BOX`, `PAINT` (1985) | Logo (1967) |
| B46 | **`PLAY`, `SOUND`, `ENVELOPE`, `TEMPO`, `VOL`, `FILTER`** | Sviraj melodiju napisanu notama (`PLAY "O4 C D E F G"`), napravi zvuk, oblikuj ga; koristi sintisajzer iz režima Produkcija u **Gramofonu** ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md), E4), ne sopstveni zvučni motor | Commodore BASIC 7.0 `PLAY`, `ENVELOPE`, `TEMPO`, `VOL`, `FILTER` (1985), u BASIC-u 65 (treba proveriti); SuperBASIC `BEEP` (1984); NextBASIC `PLAY` na AY čipovima (treba proveriti) | |

## 8. Uređivač

| # | U Neo BASIC-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| B47 | **`ED`: uređivač preko celog prozora** | Kretanje kroz program strelicama, izmena bilo kog reda, listing se pomera; red se menja kad ga napustiš | Toolkit II `ED` (QJump, od 1986) | |
| B48 | **Podeljeni uređivač i širina kolona** | Program u donjoj polovini, ispis u gornjoj polovini netaknut; 40, 64 ili 85 kolona jednim tasterom | NextBASIC meni Edit: podela *Screen* i 32/64/85 kolona (ZX Spectrum Next, provereno u priručniku) | |
| B49 | **`RENUM` koji ispravlja svaku referencu** | Prenumeriše u koracima od 10 (ili tvojim) i menja svaki `GO TO`, `GO SUB`, `RESTORE`, `RUN` i `LIST` koji je pokazivao na stare brojeve | Prenumerisanje u NextBASIC-u (provereno u priručniku); Commodore BASIC 7.0 `RENUMBER` (1985); SuperBASIC `RENUM` (1984) | |
| B50 | **`AUTO`, `FIND`, `CHANGE`, `DELETE` redova** | Automatski brojevi redova dok kucaš; nađi reč u programu; promeni je svuda (prvo pokaže svaku); obriši opseg redova | Commodore BASIC 7.0 `AUTO`, `DELETE` (1985); BASIC 65 `FIND`, `CHANGE` (MEGA65, treba proveriti) | |
| B51 | **Kursor koji pokazuje režim** | Boja kursora pokazuje režim (kucanje, ključna reč, komandna linija) i postaje crvena na mestu greške | NextBASIC kursor u boji režima i crveni znak greške (provereno u priručniku) | |
| B52 | **`ALTKEY`; Alt+Enter** | `ALTKEY "p", "PRINT "` stavlja celu reč na Alt+P; Alt+Enter vraća poslednji otkucani red | Toolkit II `ALTKEY` i Alt+Enter (QJump, od 1986) | Neo DOS `!!` |
| B53 | **`DO fajl`, `LOAD`, `LRUN`, `MERGE`, `MRUN`, `SAVE_O`** | Izvrši naredbe iz fajla; učitaj, učitaj i pokreni, spoji u program, spoji i pokreni, sačuvaj preko starog fajla | Toolkit II (QJump, od 1986) | |
| B54 | **Taster za zamrzavanje** | Neo + Pause zaustavlja program koji radi i otvara mali panel: svaka promenljiva sa vrednošću (možeš da je promeniš), red na kom je stao, *Nastavi*, *Korak*, *Sačuvaj snimak*. Snimak se kasnije otvara tačno tamo gde je stao | MEGA65 Freezer (2020, treba proveriti); NMI meni na ZX Spectrum Next-u, zamena za Multiface (provereno u priručniku); Multiface (Romantic Robot, 1986) i Action Replay (Datel, C64, 1986) | dibageri u razvojnim okruženjima |
| B55 | **Otvara stare listinge** | `LOAD` čita listinge kao običan tekst iz SuperBASIC-a, NextBASIC-a, Commodore BASIC-a (`.bas`, `.txt`) i SmallBASIC-a; ono što ne može da izvrši označi u listingu sa razlogom | Neo-ovo; Toolkit II `MERGE` (od 1986) | |
| B56 | **Neo DOS unutar Neo BASIC-a** | Red koji počinje tačkom je Neo DOS naredba: `.DIR POSAO:`, `.COPY a TO b`. Ispis ide u trenutni prozor | NextBASIC naredbe sa tačkom (`.keyhelp` provereno u priručniku, ostale treba proveriti); esxDOS naredbe sa tačkom (2010-te) | |

## Šta dobijaju drugi programi (ne novi programi)

| # | Program | Šta dobija | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| N1 | **Arkada: zamrzni bilo koju igru** | Taster za zamrzavanje (B54) radi i u Arkadi: snimak, zamena slike diska, menjanje podešavanja mašine, varanje menjanjem vrednosti, sličice sačuvanih snimaka | MEGA65 Freezer (2020, treba proveriti); Multiface (1986), Action Replay (1986); NMI meni na ZX Spectrum Next-u (provereno) |
| N2 | **Arkada: ličnosti mašina** | Arkada pamti „ličnost” svake mašine (48K, 128K, +3, Timex; C64, C128; QL sa Toolkit II ili Minervom) i nudi ih u jednom spisku | Ličnosti na ZX Spectrum Next-u, biraju se držanjem Space pri startu (provereno u priručniku) |
| N3 | **Neo Škola: kurs BASIC-a sa Neo BASIC-om** | Lekcije koje otvaraju Neo BASIC u podeljenom uređivaču (B48), sa Dijaninim savetima posle grešaka (B18) | Poglavlja priručnika za ZX Spectrum Next pisana kao vežbe (provereno, 2020); QL *Beginner's Guide* (Sinclair, 1984) |
| N4 | **Pomoć: spisak tastera** | `HELP KEYS` u Neo BASIC-u i na Traci pokazuje svaku prečicu na slici tastature | Pomoć sa tastaturom na ekranu i `.keyhelp` na ZX Spectrum Next-u (provereno u priručniku) |

## Demo i video

Planirano: jedan HTML demo *Neo BASIC* (`docs/html/en/demo/neo-basic.html` i `docs/html/sr/demo/neo-bejzik.html`) sa kratkim programom u podeljenom uređivaču, petljom sa imenom, `WHEN ERRor`, sprajtom i melodijom, nacrtan u temi **ICE Look**, i video od jednog minuta iz njega (SR i EN). Prave se kad se kodira korak 258, da pokažu pravu stvar.

## Koraci kodiranja i procena

Posle koraka 257 ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md)):

| Korak | Posao |
| --- | --- |
| 258 | Jezik: `DEFine PROCedure`/`FuNction`, `LOCal`, parametri po referenci i funkcije `PAR...`, petlje sa imenom sa `EXIT`/`NEXT`, opsezi u `FOR`, `SELect ON`, sečenje sa `TO`, kratke ključne reči velikim slovima, celi brojevi i `%`, oznake; sinonimi iz NextBASIC-a i BASIC-a 65 (B1 do B13) |
| 259 | Greške: `WHEN ERRor`, `ERNUM`/`ERLIN`/`REPORT`/`RETRY`/`CONTINUE`, `ERR_xx`, `TRAP`/`RESUME`/`ON ERROR`, `HELP` sa Dijaninim savetom (B14 do B18) |
| 260 | Fajlovi i kanali: `OPEN_*`, `FOP_*`, podaci o fajlu, direktan pristup, podrazumevani folderi, rad po šablonu, porodica kopiranja, `CHANNELS`, `FSERVE` preko Neo mrežnog diska (B19 do B27) |
| 261 | Tekst i brojevi: `PRINT_USING`, porodica `FDEC$`, `HEX$`/`BIN$`, `INSTR`, `FILL$`, `UPPER$`/`LOWER$`/`TRIM$`/`PAD$` sa srpskim pravilima, datum rečima, `CLOCK`, `ALARM` (B28 do B34) |
| 262 | Programi kao zadaci: sopstveni interpreter za svaki program, `EX`/`EW`/`ET`, naredbe za poslove po pravilima Domara, `EXTRAS`, paketi proširenja iz Riznice, `BUFFER` (B35 do B40) |
| 263 | Matrice (B41) |
| 264 | Slike i zvuk: sprajtovi sa `SPRITE EDIT` u PhotoCraft-u, slojevi i pločice, QL reči za ekran, crtanje i kornjača, `PLAY` preko Gramofona (B42 do B46) |
| 265 | Uređivač: `ED`, podeljeni uređivač i kolone, `RENUM` sa referencama, `AUTO`/`FIND`/`CHANGE`, kursor režima, `ALTKEY`, porodica učitavanja, stari listinzi, naredbe sa tačkom (B47 do B53, B55, B56) |
| 266 | Taster za zamrzavanje u Neo BASIC-u i Arkadi, snimci; ličnosti u Arkadi; kurs u Neo Školi; `HELP KEYS` (B54, N1 do N4) |
| 267 | Teme **ICE Look** i **SymbOS Look** ([THEMES.sr.md](THEMES.sr.md)) |
| 268 | Demo *Neo BASIC* u ICE Look-u i video, SR i EN |
| 269 | Iz SymbOS-a: pločice kao zadaci sa porukama, prozori opisani kao podaci, jedan interfejs za crtanje, budžet memorije stola ([THEMES.sr.md](THEMES.sr.md), S1 do S4) |

Oko **20 čovek-meseci**: jezik 4, greške 1,5, fajlovi 2,5, tekst i brojevi 1, zadaci i paketi 2, matrice 0,5, slike i zvuk 2,5, uređivač 2, taster za zamrzavanje i ostalo 1, ICE Look i SymbOS Look 1 (fajl teme i gedžeti dolaze iz koraka 224), demo i video 0,5, ideje iz SymbOS-a 1,5.

Vidi i [THEMES.sr.md](THEMES.sr.md), [NEO-DOS.sr.md](NEO-DOS.sr.md), [MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md), [TASKS.sr.md](TASKS.sr.md), [KIDS.sr.md](KIDS.sr.md), [APP-NAMES.sr.md](APP-NAMES.sr.md), [GAMES.sr.md](GAMES.sr.md).
