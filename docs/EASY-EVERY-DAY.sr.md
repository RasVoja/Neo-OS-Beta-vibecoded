# Lako svaki dan: pravilo upotrebljivosti i šta programi koje isporučujemo još otežavaju

[English](EASY-EVERY-DAY.md) · **Srpski** · Plan, 23. decembar 2026. Samo dokumentacija, ništa nije kodirano.

Vlasnik je pitao (23. decembra 2026): *„Kako dodatno unaprediti lakoću korišćenja i izgleda i upotrebljivost OS-a na postojećoj osnovi?”*, a posle osam ideja: *„Uradi ih sve i predloži kao pravilo. A šta sa produktivnošću onoga što dolazi u OS-u?”* Ova strana ima tri dela: pravilo, listu prema kojoj se proverava svaka nova funkcija i pregled programa koje Neo isporučuje za svakodnevne poslove koji i dalje traže jedan klik previše. Sami koraci su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md): **1222 do 1231** (lakoća korišćenja, usvojeno) i **1232 do 1247** (svakodnevna produktivnost, usvojeno).

## 1. Pravilo

**Svaka nova funkcija donosi jedno poboljšanje za krajnjeg korisnika i jedno za prilagođavanje** (vlasnik, 23. decembar 2026). Korak se ne upisuje dok ne kaže, u po jednom redu:

| Red | Na koje pitanje odgovara | Primer (korak 1229) |
| --- | --- | --- |
| **Krajnji korisnik** | Šta postaje lakše čoveku koji nikad ne otvara Prefs? | Vidi izgled na pravom radnom stolu pre nego što ga zadrži |
| **Prilagođavanje** | Šta čovek može da promeni, skriptuje ili isključi? | Dužina odbrojavanja, prikaz jedno pored drugog pod *Stručno*, `LOOK TRY` u Neo DOS-u i Neo BASIC-u |

Stoji pored ranijih pravila istog dana (svaki predlog preporučuje poboljšanja za krajnjeg korisnika i prilagođavanje, PR #301; lako na vrhu, snaga ispod, PR #303) i čini ih konkretnim: svaki novi korak se proverava prema deset tačaka ispod. Kao i ta pravila, ne dodaje sopstvene korake.

## 2. Lista od deset tačaka „Lako svaki dan”

Nova funkcija prolazi kad odgovori na svaku tačku ili kaže zašto tačka za nju ne važi.

| # | Tačka | Korak koji je gradi | Provera |
| --- | --- | --- | --- |
| 1 | **Pametno podrazumevano**: radi bez pitanja; Neo bira prema računaru i kaže šta je izabrao | 1222 | Ništa se ne pita što računar može sam da kaže |
| 2 | **Prekidač Stručno**: napredne opcije sakrivene dok *Stručno* nije uključeno, u svakom programu | 1223, 1230 (uz 1217) | Nijedna stručna opcija napred po podrazumevanom |
| 3 | **Čitljivo**: prati jedan klizač za veličinu teksta i kontrast | 1224 | Radi na 200 % i u visokom kontrastu |
| 4 | **Tiho**: prati jedan prekidač *Mirno* za zvuke, pokret i obaveštenja | 1225 (uz 922) | Nema sopstvenog zvuka ni pokreta kad je Mirno uključeno |
| 5 | **Jedan jezik napretka**: čekanje se pokazuje sistemskom trakom i spiskom poslova | 1226 | Uvek *Otkaži* i *Nastavi u pozadini* |
| 6 | **Jasne reči**: svaka poruka kaže šta se desilo i jedan sledeći korak, srpski i engleski | 1227 (uz 923) | Prolazi proveru *Jasne reči* |
| 7 | **Lako se nalazi**: komande, podešavanja i pomoć su u Win+Space, slovne greške se praštaju | 1228 (uz 921) | Nalazi se po srpskom i po engleskom imenu |
| 8 | **Pregled**: izgled, zvuk ili veća promena se pokazuje pre nego što se zadrži | 1229, 1231 | *Zadrži / Vrati* ili spisak onoga što će se promeniti |
| 9 | **Poništavanje**: ono što menja vraća se sa Win+U | 920 | Vidi se na spisku za poništavanje |
| 10 | **Tri načina**: dostupno iz GUI-ja, Neo DOS-a i Neo BASIC-a, sa grafičkim izlazom | pravilo od 18. decembra 2026 | Stavka menija, komanda i naredba |

Srpski ugao: prekidač se zove *Stručno*, svaka poruka se prvo piše na srpskom (latinica i ćirilica), pretraga razume *gramofon*, *грамофон* i *gramfon* isto, a Win taster se svuda zove Win taster.

## 3. Svakodnevna produktivnost programa koje isporučujemo

Šta čovek radi svaki dan sa onim što Neo isporučuje i gde to i dalje traži jedan klik (ili jedan dijalog, ili jedan program) previše. *Danas* je plan kakav je na main-u i u otvorenim pull request-ovima; koraci koji su već planirani se ne ponavljaju (istorija Isečaka, brzo beleženje Win+D iz 821, uređivanje na mestu u Ormaru 793, brzi panel 991, poništavanje 920, jedna pretraga 921).

| Program | Svakodnevni posao | Danas | Klik previše | Korak | Verzija |
| --- | --- | --- | --- | --- | --- |
| Pero | Napiši belešku ili pismo i nađi ga sutra | Otvori, piši, Snimi kao, izaberi folder, ime | Prvi dijalog Snimi; traženje jučerašnjeg fajla | **1232** piši bez snimanja, otvori gde si stao | 1.0 |
| Svi programi, Neo meni | Vrati se na ono što sam radio | Otvori program, pa Fajl › Otvori, pa folder | Nema skorašnjih fajlova po programu, nema *Nastavi* kroz programe | **1233** *Nastavi*: skorašnji fajlovi u Traci i u Neo meniju | 1.0 |
| Svi programi, Ormar | Pošalji ovo nekome ili negde | Snimi, otvori Pismo, priloži, nađi fajl | Svaki cilj je svoj program | **1234** jedno *Pošalji…* svuda | 1.0 |
| Ormar | Smanji slike za mejl, PDF od skenova, spoji PDF-ove, zip, preimenuj po datumu | Za svaki posao otvori NeoPhoto, Listaj ili Neo DOS | Program za svaki mali posao | **1235** brze radnje nad izborom | 1.0 |
| Slika ekrana (898) | Uslikaj ekran, označi, pošalji | Win+Shift+P snimi fajl; onda otvori NeoPhoto | Nema označavanja i slanja odmah posle slike | **1236** sličica sa *Označi*, *Kopiraj*, *Pošalji…* | 1.0 |
| Isečci, svaki program | Nalepi tekst bez formatiranja | Nalepi, pa čisti | Nema čistog lepljenja svuda | **1237** Ctrl+Shift+V čisto lepljenje, Isečci u svakom programu | 1.0 |
| Putnik | Preuzmi fajl i otvori ga; sačuvaj stranu za kasnije | Fajl padne u Preuzimanja, otvaraš ručno | Preuzimanja ne idu u pravi program | **1238** preuzimanja preko Vodoinstalatera, *Pošalji stranu u Pero ili Listaj* | 1.0 |
| Gramofon | Pusti folder; nastavi audio knjigu ili podkast | Prvo dodaj folder u biblioteku; mesto se gubi | Nema *Pusti* na folderu, mesto se ne pamti | **1239** *Pusti* iz Ormara, nastavak sa mesta | 1.0 |
| Album, NeoPhoto | Skini nove slike sa telefona ili kartice | Otvori Ormar, kopiraj, pravi foldere, preskači duplikate | Nema uvoza samo novih jednim klikom | **1240** *Uvezi nove slike* | 1.0 |
| Bioskop | Nastavi film, sa titlovima; sačuvaj jednu scenu | Ponovo traži mesto; titlove učitaj ručno; NeoFilm za isecanje | Nema nastavka, nema titlova samih od sebe | **1241** nastavak, titlovi sami, *Sačuvaj ovaj deo* | 1.0 |
| Domar | Saznaj zašto je računar spor i popravi | Otvori Domara, sortiraj, nađi program | Merač u Traci ne vodi do uzroka | **1242** klik na Merač: krivac sa *Pauza*, *Završi*, *Pun gas* | 1.0 |
| Neo DOS | Ponovi jučerašnju komandu; ukucaj dugu putanju | Mnogo puta strelica gore; kucanje putanje | Nema pretrage istorije, istorija se gubi na restartu, nema putanje iz Ormara | **1243** Ctrl+R, sačuvana istorija, Tab sa šablonima, fajl prevučen u ljusku | 1.0 |
| Ceo sistem | Zapamti tastere programa | Traži u Pomoći | Nema pregleda tastera | **1244** drži Win taster: tasteri ovog programa | 1.0 |
| Pismo, Rokovnik | Pretvori mejl u sastanak ili zadatak; odgovori kasnije | Kopiraj datum, otvori Rokovnik, ukucaj ponovo | Nema mejl u događaj, nema odlaganja, nema šablona | **1245** mejl u događaj ili zadatak, *Podseti me kasnije*, šabloni, danas na satu | 1.1 |
| Ključar, Putnik, Pismo | Prijavi se; ukucaj jednokratni kod | Otvori Ključar, kopiraj, nalepi; telefon za kod | Nema automatskog popunjavanja, nema kodova u Ključaru | **1246** automatsko popunjavanje i jednokratni kodovi (TOTP) | 1.1 |
| DreamCatcher, Mozak, Rokovnik, Pismo | Vidi današnje zadatke na jednom mestu | Tri programa | Nema prikaza *Danas* | **1247** tabla *Danas* na pločici | 1.1 |

Nije nađeno kao rupa, jer to već pokriva neki korak: istorija Isečaka, brze beleške (Win+D, 821), isecanje, okretanje i skraćivanje u Ormaru (793), Prefs otvorenog programa (992), jedna pretraga (921), poništavanje (920), *Napravi video od ovih* u NeoFilm Simple (1092), *Pun gas* (1210, PR #302), raspored prozora (Stack and Tile, [ADVANCED.sr.md](ADVANCED.sr.md)).

**Veličine (procena):** 1232 do 1244 u 1.0 = **8,25 č-m**; 1245 do 1247 u 1.1 = **3,25 č-m**; ukupno **11,5 č-m**. Vlasnik ih je usvojio 24. decembra 2026 (*„Ugradi i zatvori.”*).

## 4. Šta čovek primeti i šta može da promeni (1232 do 1247)

| Korak | Krajnji korisnik | Prilagođavanje |
| --- | --- | --- |
| 1232 | Piše i zatvori; tekst je sutra tu | Folder, šablon imena, automatsko snimanje isključeno po dokumentu, *Snimi kao* i dalje u meniju |
| 1233 | Jedan klik nazad do poslednjeg rada | Koliko fajlova, koji programi, brisanje spiska, privatni režim ne vodi spisak |
| 1234 | *Pošalji…* daje uobičajeno mesto kao prvo dugme | Redosled ciljeva, sopstveni ciljevi (folder, skripta), PDF ili original |
| 1235 | Mali poslovi bez otvaranja programa | Sopstvene brze radnje kao Neo DOS skripte u `S:actions/`, veličine i podešavanja |
| 1236 | Slika, strelica, pošalji, za pet sekundi | Sličica uključena ili ne, koliko traje, podrazumevani cilj (GRAB TO) |
| 1237 | Nalepljen tekst izgleda kao ostatak | Čisto lepljenje kao podrazumevano po programu |
| 1238 | Preuzet fajl se otvara gde pripada | Pravila po vrsti fajla u Vodoinstalateru, uvek pitaj, folder za preuzimanja po sajtu |
| 1239 | *Pusti* na folderu; knjiga nastavlja gde je stala | Koje vrste pamte mesto, koliko sekundi nazad pri nastavku |
| 1240 | Priključi telefon, pritisni jedno dugme | Šablon foldera (godina/mesec), zadrži ili obriši sa kartice, preskoči video |
| 1241 | Film nastavlja, titlovi na pravom pismu | Pismo titlova (latinica ili ćirilica), veličina, nastavak uključen ili ne |
| 1242 | Spor program je imenovan, sa dugmetom za popravku | Šta Merač pokazuje, radnja na klik, spisak za zanemarivanje |
| 1243 | Jučerašnja komanda je tri tastera daleko | Veličina istorije, privatne komande, način dopunjavanja |
| 1244 | Tasteri su na ekranu kad zatrebaju | Koliko dugo se drži, sopstveni spiskovi tastera, isključeno |
| 1245 | Mejl postaje sastanak jednim klikom | Šabloni, vremena odlaganja, koji kalendar |
| 1246 | Prijava je jedan klik | Koji sajtovi, pitaj pre popunjavanja, kodovi samo na ovom računaru |
| 1247 | Dan na jednoj pločici | Koji izvori, šta se računa kao danas, veličina pločice |

Srpski ugao: datumi u mejlovima se razumeju na srpskom (*u petak u 10*, *23. decembra*), titlovi prate izabrano pismo, imena fajlova zadržavaju *č, ć, š, ž, đ*, a *Pošalji…* se prvo piše na srpskom.

## 5. Spajanje onoga što Neo već ima (koraci 1484 do 1493, 31. decembar 2026)

Vlasnik je pitao (31. decembar 2026) da li postoji još sinergije među funkcijama radi lakše upotrebe i usvojio svih deset odgovora (*„Saglasan, primeni”*). Nalaz: najveći dobitak sada dolazi od **spajanja** funkcija, ne od dodavanja. Koraci su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).

| Korak | Šta spaja | Novo ili spoj | Verzija |
| --- | --- | --- | --- |
| 1484 | Jedna lestvica Mirno: Obično, Mirno, Fokus, Igra (991, 1225, 1185 do 1187, 922) | spoj | 1.0 |
| 1485 | Jedna vremenska linija *Povratak* (920, 1202, Vremeplov, 1194, 880, 1212, 1356) | spoj | 1.0 |
| 1486 | Obaveštenja sa istorijom *Šta sam propustio* i dugmadima | novo | 1.0 |
| 1487 | *Pozovi pomoć*: pomoć porodice sa daljine, prvo samo gledanje (786) | novo | 1.1 |
| 1488 | *Za koga je ovaj računar?* Dete, Odrasli, Stariji, Stručnjak (1222) | novo | 1.0 |
| 1489 | Ime i posao: *Gramofon · muzika*, pretraga po poslu | novo | 1.0 |
| 1490 | Jedna osoba svuda: mali spisak *Ljudi* za *Pošalji…*, Pismo, Razgovor | delimično novo | 1.0 |
| 1491 | Nastavi posle restarta na jednoj kartici (697, 698, 1233) | mali spoj | 1.0 |
| 1492 | Ažuriranje bez razmišljanja: dnevna provera, primena pri gašenju, *Šta je novo* (279, 280, 1194, 765) | mali spoj | 1.0 |
| 1493 | Test lakoće sa pravim ljudima: deset svakodnevnih poslova i budžet klikova u CI-ju | novo | 1.0 |

Tačka 11 liste (od sada): **jedan pojam, jedno mesto**. Nova funkcija koja radi ono što postojeća kontrola već radi (tišina, povratak, pretraga, podešavanja) pridružuje se toj kontroli, umesto da doda drugi prekidač. **1.0 raste za 6,5 č-m, 1.1 za 1,5 č-m.**

## 6. Manje distrakcija, više rada i učenja (koraci 1580 do 1593, 31. decembar 2026)

Drugi prolaz sinergije (vlasnik: *„Upiši u roadmap i features”*). Uzori: obrazovna očekivanja od filma i TV-a pre Holivuda (BBC Reith, 1927: *informiši, obrazuj, zabavi*) i od kućnih računara 70-ih i 80-ih (`READY.`, knjiga sa vežbama, listinzi iz časopisa). Koraci su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).

| Korak | Šta | Nadograđuje | Verzija |
| --- | --- | --- | --- |
| 1580 | Strana ima kraj, ništa ne kreće samo, *Pročitaj kasnije* van mreže | 894, 1512 | 1.0 |
| 1581 | Obaveštenja u paketima, bez crvenih brojača | 1484, 1486 | 1.0 |
| 1582 | *„Šta danas radiš?”*: posao jednim klikom | 1488, 1185, 1233 | 1.0 |
| 1583 | Sat za rad i pauzu | 1484 | 1.0 |
| 1584 | *Moj dan na računaru*, samo lokalno | 1489, 1583 | 1.1 |
| 1585 | *Van mreže* i oznaka *Radi bez interneta* | 1193, 748 | 1.0 |
| 1586 | Ekran `SPREMAN.` | 1488, 1200 | 1.0 |
| 1587 | *Knjiga uz računar* sa vežbama | 734, 747 | 1.0 |
| 1588 | *Neo časopis* svakog meseca | 754, 747 | 1.1 |
| 1589 | *Gledaj i nauči* u Bioskopu | 1241, 749 | 1.1 |
| 1590 | *Zabava sa ukusom*: oznake i blag podsetnik | 1484, 879 | 1.0 |
| 1591 | *Mala kancelarija*: šabloni u Peru | 1232, 766 | 1.0 |
| 1592 | Režim ispita / jedan program | 745, 911 | 1.1 |
| 1593 | Pravilo 12 *„Bez mamaca”* i provera u CI-ju | 1493 | 1.0 |

Tačka 12 liste (od sada): **bez mamaca**. Nijedan program nema beskonačan niz, sadržaj koji kreće sam, crvene brojače ni nagrade za svakodnevni dolazak; zabava je dozvoljena i dobrodošla, ali ima kraj. **1.0 raste za 10,75 č-m, 1.1 za 4,5 č-m.**

## 7. Neo u pozadini (koraci 1714 do 1725, 31. decembar 2026)

Usvojeno kako je predloženo; detalji u [BACKGROUND-ASSIST.sr.md](BACKGROUND-ASSIST.sr.md) i u istoimenom odeljku ROADMAP-1.0.

| Korak | Šta | Spaja | Verzija |
|---|---|---|---|
| 1714 | Prozor Pomoćnici u pozadini | 779, 206-209 | 1.0 |
| 1715 | Jedna pravila za predloge, 3 dnevno | 1215, 1186, 795, 1582 | 1.0 |
| 1716 | Uradi sa ovim nad označenim | adrese u Mapi, 792 | 1.0 / 1.1 |
| 1717 | Galerija gotovih poslova | 795, 983, 984 | 1.0 |
| 1718 | Ovo radiš često | 816 | 1.1 |
| 1719 | Brži put, saveti za tastere | 853, 897, 1244 | 1.0 |
| 1720 | Komande ovog programa | 921, 1702, 725 | 1.0 |
| 1721 | Spremno pre klika | 919 | 1.0 / 1.1 |
| 1722 | Posao dok miruješ | 835, 698 | 1.0 |
| 1723 | Zadatak nosi svoje | 791 | 1.1 |
| 1724 | Fokus filteri po programu | 1185, 1484 | 1.1 |
| 1725 | Pravilo 13 i provera u CI-ju | 919, 1593 | 1.0 |

Tačka 13 liste (od sada): **na spisku**. Sve što radi u pozadini upisuje se u *Pomoćnike u pozadini* (1714) sa imenom, svrhom i cenom, može da se isključi, i svaki njegov predlog kaže *zašto*.
