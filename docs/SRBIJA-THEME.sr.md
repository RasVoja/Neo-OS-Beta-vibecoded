# „Ја волим Србију”: ćirilični izgled

*Predlog od 3. decembra 2026, **vlasnik ga je prihvatio istog dana** (sa osam reči iz rečnika). Prioritet LOW. [lite]: ne treba Neo hardver. Koraci 590 do 597 su stavka 39 roadmapa u [PROGRESS.md](PROGRESS.md); izgled ostaje predlog dok se ne kodira korak 374 (srpski ćirilični font). Engleska stranica: [SRBIJA-THEME.md](SRBIJA-THEME.md).*

Topao, šaljiv narodski izgled u kome je **sve na srpskoj ćirilici**: naslovi prozora, meniji, poruke, odgovori Neo DOS-a, pomoć i definicije u rečniku. Atmosfera je nedeljni ručak u Šumadiji: seljak u gunju (geži) i šajkači, prase koje se okreće na ražnju i reč **„Бре”** tamo gde drugi sistemi kažu *OK*.

Humor je samoironičan i prijateljski, o svakodnevici, računarima i nama samima, nikad protiv nekoga.

## Šta mu treba pre toga

| Potrebno | Korak | Stanje (3. dec. 2026) |
| --- | --- | --- |
| Srpski ćirilični raspored tastature i provera fonta | 374 | **urađeno** (3. dec. 2026): raspored u Alt+Shift i na Traci, Neo DOS prikazuje UTF-8 tekst; bitmap font ima svih 30 slova (samo uspravno); OFL font sa `locl SRB` dolazi uz komplet teme |
| Brza promena jezika kod sata, ćirilica kao izbor | 372 | na čekanju |
| Dvojezični Neo DOS | 373 | na čekanju |
| Komplet teme T1 do T12 (delovi svakog izgleda) | 1051 do 1053 | na čekanju |

Isto kao tekst: ovaj izgled čeka korak 374 (ćirilični raspored i font sa pravim srpskim oblicima slova), korake 372 i 373 (ćirilica kao izbor jezika i Neo DOS na dva jezika) i komplet teme iz koraka 1051 do 1053. Pre toga mogu da se pripreme samo crteži i tekst rečnika.

**Font mora da bude srpski, ne samo ćirilični.** Srpski i makedonski pišu kurzivna *б, г, д, п, т* drugačije od ruskog, a i uspravno *б* se razlikuje. Izabrani OFL font mora da ima OpenType `locl` oblike za `SRB` i interfejs mora da ih traži, inače će svaki kurzivni naslov u ovom izgledu izgledati ruski. Korak 374 to proverava; ovaj izgled je prvi koji od toga zavisi.

## Prvo pravila

- **Po izboru, nikad podrazumevano.** Neo Silver ostaje podrazumevani izgled. *Ја волим Србију* se bira u biraču izgleda kao svaki drugi, a jedan klik (ili Win+L) vraća nazad.
- **Sve na ćirilici, samo u ovom izgledu.** Izbor izgleda prebacuje interfejs na `sr-Cyrl` i to kaže u jednom redu, sa dugmetom *Nazad na moj jezik* (na jeziku koji je korisnik imao). Izlazak iz izgleda vraća stari jezik. Fajlovi i dokumenti se nikad ne menjaju.
- **Naši crteži i naše reči.** Ideja dolazi sa srpskih sajtova narodnog humora; **ne** kopiramo nijedan tekst, sliku, vic ni odrednicu sa Srbovanja, Vukajlije ili bilo odakle. Svaka definicija u rečniku je napisana za Neo.
- **Ton.** Bez zastava, grbova, verskih i političkih simbola, bez stvarnih ljudi, bez šala na račun drugih naroda, krajeva ili vera. Šala je uvek na naš račun i na račun računara.
- **Prase je izbor.** Kad je stanar Prasence mangulica (korak 621), gozba podrazumevano stavlja jagnje ili gibanicu. Podešavanja › Izgledi › *Gozba* nudi prase na ražnju (podrazumevano), jagnje, ili *gibanicu i proju* za one koji ne jedu meso ili svinjetinu. Traka napretka i pozadina prate izbor.

## Delovi (komplet teme T1 do T12)

| Komplet | U ovom izgledu |
| --- | --- |
| T1 Prozori i meniji | Prozori od krem platna, crveno-beli tkani rub (naš *ćilim* motiv), naslovne trake boje oraha; sve reči u menijima na ćirilici |
| T2 Skinovi programa | Sat kao *sat na zidu* sa klatnom, Kalkulator kao drvena kutija nalik računaljci, Gramofon kao seoski radio |
| T3 Vizualizacija | *Kolo* malih figura koje igraju oko talasa zvuka |
| T4 Napredak i zauzeto | **Ražanj**: prase se okreće duž trake i postaje sve rumenije kako procenat raste; pokazivač zauzetosti je mali ražanj koji se vrti |
| T5 Pokazivači | Strelica od drvene kašike; kursor za tekst je tanak štap |
| T6 Zvuci | Kratka fraza *frule* na startu, kucanje u drvo za obaveštenja, udarac *trube* za greške (naši snimci) |
| T7 Efekti | Prozori se otvaraju kao kapija dvorišta; isključeno uz *Manje pokreta* |
| T8 Pozadine | Tri: **Шумадија** (zelena brda, šljive, drvena kuća), **Ручак у дворишту** (dvorište sa ražnjem i dugim stolom, siluete), **Вашар** (seoski vašar u sumrak sa svetlima) |
| T9 Čuvar ekrana | **Коло**: figure igraju u krugu; krug raste dok računar odmara |
| T10 Dijanina nošnja | Vezeni jelek, crvena marama i opanci; podiže čašu vode za „Живели” kad se dugačak posao završi |
| T11 Red na startu | Bira se po satu: *„Полако, бре.”*, *„Само да проври кафа.”*, *„Стиже, стиже.”* |
| T12 Neo DOS | Prompt `Бре>`, krem tekst na orahu; ćirilične komande kao alijasi (`ДИР`, `ПОМОЋ`), latinične i engleske komande i dalje rade |

**Gost: Чика Бре.** Nacrtan seljak u gunju i šajkači, naš sopstveni lik (nije stvarna osoba ni kopiran crtež). Stoji na kraju Trake, podigne šajkaču kad se prijavite i okreće ražanj dok čekate. On je gost pored Dijane, ne umesto njene uloge logoa ([RESIDENTS.sr.md](RESIDENTS.sr.md)); može da se sakrije iz Neo menija.

**Neo meni i pull-down (pravilo vlasnika, 3. decembar 2026).** Izgled dobija ikonu u biraču izgleda i na dugmetu teme na Traci, stavku **Ја волим Србију** u Neo meni › Izgledi i stavku **Речник** u pull-down meniju Neo menija (otvara prozor rečnika). Pozadine se menjaju iz Neo meni › **Позадина**, a izbor se pamti u `ENVARC:`.

## Easter egg: šaljivi rečnik (Речник)

Neo DOS komanda `РЕЧНИК` (i `RECNIK` i `DICTIONARY`) i mali prozor iz pull-down menija. Sadrži **šaljive neologizme o računarima i svakodnevici**, svaki sa definicijom i primerom rečenice, sve napisano za Neo. Dijana nudi *reč dana* u svom oblačiću (podrazumevano isključeno, uključeno u ovom izgledu).

- `РЕЧНИК` pokazuje slučajnu reč; `РЕЧНИК <реч>` traži jednu; `РЕЧНИК ДОДАЈ` pušta vas da napišete svoju odrednicu, čuva se u `ENVARC:recnik` (samo vaša, nikad se nigde ne šalje).
- Nove odrednice za osnovni sistem stižu preko javnog repozitorijuma uz pregled, po istim pravilima tona. Ništa se ne kopira iz drugih rečnika.
- `БРЕ` sam odgovara jednim od nekoliko kratkih redova (*„Ајде, бре!”*, *„Е, бре…”*).

Prve reči (vlasnik prihvatio, 3. decembar 2026):

| Reč | Definicija |
| --- | --- |
| **полакоризација** | Оптимизација после које ништа није брже, али су сви мирнији. |
| **шајкачење** | Кад рачунар ради споро, али достојанствено. |
| **кафеинсталација** | Инсталација која траје тачно једну турску кафу. |
| **слава-режим** | Режим спавања у ком рачунар не ради ништа осим што дочекује госте. |
| **ражњотека** | Фасцикла са сликама са свих породичних слава од 2003. |
| **подбрекивање** | Додавање „бре” на крај реченице да би порука о грешци звучала убедљиво. |
| **комшибут** | Покретање толико гласно да комшија зна да сте будни. |
| **прасебајт** | Меморија коју заузимају слике печења. |

Isto kao lista: rečnik ima komandu `РЕЧНИК` (sa `RECNIK` i `DICTIONARY`), prozor iz pull-down menija, reč dana od Dijane, vaše odrednice u `ENVARC:recnik` i pregledane dodatke preko repozitorijuma. Osam nacrta iznad (polakorizacija, šajkačenje, kafeinstalacija, slava-režim, ražnjoteka, podbrekivanje, komšibut, prasebajt) su naši i vlasnik ih je prihvatio.

## Koraci 590 do 597 (stavka 39 roadmapa)

| Korak | Šta |
| --- | --- |
| 590 | Katalog `sr-Cyrl` za ceo interfejs: pravi se iz srpskih latiničnih tekstova preslovljavanjem, sa listom izuzetaka za strane reči i imena; izgled menja jezik i vraća ga |
| 591 | Paleta, okviri prozora sa tkanim rubom, ikone (šajkača, opanak, ćup, ražanj, drvena kašika), pokazivači |
| 592 | Tri pozadine (Šumadija, Ručak u dvorištu, Vašar) i izbor *Gozba* |
| 593 | Dijanina nošnja i Čika Bre kao gost na Traci |
| 594 | Traka napretka sa ražnjem i pokazivač zauzetosti, redovi na startu, Neo DOS prompt i ćirilični alijasi |
| 595 | Zvuci (frula, kucanje, truba), čuvar ekrana *Kolo*, skinovi programa |
| 596 | Rečnik: `РЕЧНИК`, `БРЕ`, prozor, reč dana, `ENVARC:recnik` |
| 597 | Stavka u biraču izgleda, stavke u Neo meniju i pull-down meniju, stranice pomoći SR i EN, provera tona, plan HTML demoa i videa |

**Prvi deo kodiran (4. decembar 2026).** `SETENV SAVE look srbija`, LOOKMENU 7 ili Win+L posle Čisto sivo: prozori od krem platna, naslovne trake boje oraha, crveno-beli tkani rub, zelena radna površina; radna površina i Neo DOS na ćirilici dok je izgled uključen (izabrani jezik se vraća kad izgled ode); odziv `BOOT: Бре>`; ćirilične naredbe `ДИР`, `ПОМОЋ`, `ТИП`, `ИЗГЛЕД`, `КРАЈ`, `ВЕР`, `ДАТУМ`, `РЕЧНИК`, `БРЕ`, `РЕСТАРТ`; `RECNIK` (`РЕЧНИК`, `DICTIONARY`) sa osam reči, koje nalazi i kad se otkucaju bez č, ć, š, ž; `BRE`. **592 i 593 kodirani (4. decembar 2026).** Pozadine *Šumadija*, *Ručak u dvorištu* i *Vašar* (Neo meni Pozadina, ili `SETENV pozadina sumadija / dvoriste / vasar`); *Gozba* `SETENV gozba prase / jagnje / gibanica` na ražnju ispred stola; Dijanina crvena marama; Čika Bre na Traci, skida šajkaču kad izgled dođe (`SETENV cikabre ne` ga pušta da se odmori). **594 kodiran (4. decembar 2026):** trake Merača kao ražanj, ekran pri pokretanju ovog izgleda (orah do zelene, tkane linije) sa redom T11 i Dijaninim rečima na ćirilici; pokazivač zauzetosti dolazi sa pokazivačima. **596 kodiran (4. decembar 2026):** `RECNIK DODAJ reč = značenje` (tvoje reči u `DH0:s/recnik`), `RECNIK LISTA`, `RECNIK DANA` i reč dana kad se Neo DOS pokrene u ovom izgledu. **597 prvi deo (4. decembar 2026):** Pomoć › Rečnik u traci menija (Neo DOS napred, `RECNIK DANA`). **595 kodiran (4. decembar 2026):** `SOUND FRULA`, `KUCANJE`, `TRUBA` (naše note), frula kad se Neo DOS pokrene u ovom izgledu (`SETENV SAVE zvuk off`) i čuvar ekrana *Коло* (`SETENV kolo 5`, `30s`, `off`). Dolazi kasnije: ražanj i redovi na startu (594), zvuci i Kolo (595), `RECNIK DODAJ` i reč dana (596), stavka Rečnik u Neo meniju (597).

Ukupno oko **4 čovek-meseca**. HTML demo i video se prave na sledećem milestone-u, ne sada (pravilo renderovanja); engleski videi pokazuju engleske slike, a ćirilični ekrani dobijaju titl.

## Inspired by

| Ideja | Inspired by |
| --- | --- |
| Tema šaljivog narodnog humora | Srbovanje (srpski sajt i stranice humora, 2010-e); samo ideja |
| Rečnik šaljivih neologizama sa primerima | Vukajlija (srpski sajt rečnika slenga, 2007); Urban Dictionary (veb, 1999); samo ideja, nijedna odrednica nije kopirana |
| Rečnik kao deo kulture | Vukov *Srpski rječnik* (Beč, 1818) |
| Jedno pismo za ceo interfejs | Vukova reforma srpske ćirilice (1818) |
| Lik gost pored maskote | Clippy i Office pomoćnici (Microsoft Office 97, 1997), kao suprotnost: Čika Bre nikad ne prekida |
| Narodni izgled za desktop | Teme za desktop iz Microsoft Plus! (Windows 95, 1995) |

## Srpski ugao

Ovaj izgled *jeste* srpski ugao. Uz to, ćirilični interfejs je jedan klik daleko, a izgled testira srpske oblike slova koje će svaki drugi izgled koristiti kad korisnik izabere ćirilicu.
