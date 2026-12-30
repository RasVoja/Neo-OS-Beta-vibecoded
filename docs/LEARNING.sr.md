# Učenje sa Neom: obrazovne funkcije i kako ih prikazujemo

[English](LEARNING.md) · **Srpski** · Plan, 12. decembar 2026 · **[1.0]**

Vlasnik je tražio (12. decembar 2026) plan za promociju obrazovnih funkcija u README-u, dokumentaciji, planu promocije i videima, i kako se u to uklapaju naš chat, zajednički rad, deljenje fajlova i DreamCatcher. Ova strana skuplja ono što već postoji na drugim stranama; njeni koraci u roadmapu su 754 do 756 (vlasnik, 13. decembar 2026: *„obavezno uneti korake u roadmap”*). Funkcije koje još nisu kodirane uvek se prikazuju kao *Plan, još nije kodirano*.

Poruka: ***„OS sa kojim učiš praveći.”*** (EN: *"The OS you learn with by making things."*)

## Obrazovne funkcije po verzijama

| Verzija | Funkcija | Gde je opisana | Koraci | Stanje |
| --- | --- | --- | --- | --- |
| 1.0 | Pomoć za ceo sistem (*Uradi, Nauči, Pogledaj, Otvori*), obilazak pri prvom paljenju, *Ako dolaziš sa…* | [HELP.sr.md](HELP.sr.md), [COMING-FROM.sr.md](COMING-FROM.sr.md) | 366 do 369 | prvi delovi u ISO-u |
| 1.0 | Kratka pomoć u svakom programu i pisano uputstvo (HTML, PDF) | [HELP.sr.md](HELP.sr.md) | 733, 734 | planirano |
| 1.0 | Neo DOS i radna površina na srpskom (latinica, ćirilica) i engleskom | [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) | 372 do 374 | urađeno |
| 1.0 | Dečja soba, Neo BASIC, Školsko zvono, DreamCatcher u jednostavnom režimu | [KIDS.sr.md](KIDS.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [GAMES.sr.md](GAMES.sr.md), [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md) | razni | planirano, Neo BASIC delom |
| 1.0 | Razgovor, Pero zajedno i Školska klupa na školskoj mreži | [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md), [TOGETHER.sr.md](TOGETHER.sr.md) | 194 do 205 | planirano |
| 1.0 | Kamera za učenje kroz pravljenje (stop-motion, time-lapse, kamera za svesku) | predloženo u PR #228 | 738 do 742 | predloženo |
| 1.1 | Puno uputstvo za svaki program, poglavlja za pro paket | [HELP.sr.md](HELP.sr.md) | 735, 736 | planirano |
| 1.1 | Školska klupa sa sveskom, prvih deset kurseva Neo škole, profili za decu, obične korisnike i profesionalce | predloženo u PR #228 | 743 do 747 | predloženo |
| 1.2 | Interaktivni tutorijali u svakom programu | [HELP.sr.md](HELP.sr.md) | 737 | planirano |
| 1.2 | Rukopis i sto za dodir; Neo asistent na nivou *Objasni*; VR u Neo školi | [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) | 692, 693, 670, 663 do 667 | planirano |

## Kako se uklapaju chat, zajednički rad, deljenje fajlova i DreamCatcher

Oni su **„zajednička” polovina** učenja: pomoć i tutorijali uče jednu osobu, a ovo omogućava razredu ili porodici da uče zajedno. **Nisu centralizovani**: nema Neo servera ni naloga. Rade **prvo lokalno**, na kućnoj ili školskoj mreži, i baš to treba promovisati, jer rad i podaci dece ostaju u učionici.

| Funkcija | Šta radi u učenju | Kako radi |
| --- | --- | --- |
| **Razgovor** | Chat razreda, deljenje i skupljanje fajlova, živ dokument poslat drugu | Bez naloga, računari se sami nalaze na mreži (mDNS), fajlovi idu pravo sa računara na računar (LocalSend protokol), poruke šifrovane (Noise); most ka XMPP-u ili Matrix-u samo kad ga korisnik uključi |
| **DreamCatcher** | Školski projekat kao tabla: ideje, izvori, zadaci *Za uraditi, Radim, Gotovo*; zadatak nastavnika stiže kao kartica | Dva ili više Neo računara uređuju istu tablu u isto vreme na lokalnoj mreži; tabla je običan folder, izvoz u OPML, Markdown, PDF |
| **Pero zajedno** | Zajedničko pisanje sastava ili školskog lista | Isti mehanizam živog fajla kao u Razgovoru |
| **Školska klupa** | Nastavnik vidi razred kao pločice, deli ekran, šalje zadatak | Veyon (otvoreni kod) na školskoj mreži; jasan znak oka kad god se ekran gleda |
| **Profili** (1.1) | Dete, običan, pro, svaki sa svojim podešavanjima i dokumentima | Razmena između profila samo kroz Razgovor, oglasnu tablu ili Hive, uz izričit pristanak |

Šta za školu danas nedostaje: domaći iz kuće bez mosta, i veza sa platformom škole. Most ka postojećem školskom serveru (na primer Moodle ili Nextcloud) je korak **1028** (1.1, vidi [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)).

## Plan promocije obrazovnih funkcija

| Gde | Šta | Kada |
| --- | --- | --- |
| **README** (SR, EN) | Odeljak *Učenje sa Neom* sa porukom, kratkom tabelom i linkom ovde | sada (ova izmena) |
| **Dokumentacija** | Ova strana, linkovi iz [HELP.sr.md](HELP.sr.md), [KIDS.sr.md](KIDS.sr.md) i [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md) | sada |
| **Plan promocije** (dokument plana projekta) | Red za *obrazovanje* u svakoj fazi: devlog objave sa prvim uputstvom i obilaskom (1.0), nastavnici i grupe za informatiku na lansiranju 1.0, škole i paket kurseva u 1.1, tutorijali u 1.2; ništa se ne objavljuje bez vlasnikovog odobrenja | uz sledeće osvežavanje plana |
| **Video** *Uči sa Neom* (SR, EN, oko 0:50) | Vidi scenario ispod | prva verzija januar 2027 (korak 756), pa osvežavanje svakog meseca (korak 754) |
| **HTML demo** `neo-learn.html` / `neo-ucenje.html` | Pomoć sa *Pokaži mi*, strana uputstva, DreamCatcher tabla na dva računara, Razgovor deli zadatak, oznaka *Plan, još nije kodirano* gde treba | uz video |
| **Lako na vrhu, snaga ispod** (pravilo vlasnika, 23. decembar 2026) | Svaka lekcija i svaki video prvo pokazuje jednostavan put i završava se kratkim delom *Ispod haube* (isti zadatak iz Neo DOS-a ili Neo BASIC-a); parola *Lako na vrhu, snaga ispod* ide uz red za obrazovanje u svakoj fazi plana: lako za učenike i roditelje, snaga za nastavnike i grupe za informatiku. Koraci 1211 do 1217 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md#verzije-10-i-11-lako-na-vrhu-snaga-ispod-koraci-1211-do-1217), pomoć u [HELP.sr.md](HELP.sr.md#lako-na-vrhu-snaga-ispod) | od sada, u svakom tutorijalu i videu |

### Scenario videa: *Uči sa Neom* (oko 0:50)

| Vreme | Slika | Reči (SR) |
| --- | --- | --- |
| 0:00 | Dijana otvara prozor Pomoći | *Neo te uči dok radiš.* |
| 0:06 | F1 u programu, strana za brz početak, okvir pulsira oko dugmeta (pravi snimak obilaska gde postoji) | *Svaki program ima svoju kratku pomoć, na srpskom i engleskom.* |
| 0:15 | Pisano uputstvo kao HTML i PDF | *Celo uputstvo, na računaru, bez interneta.* |
| 0:22 | Dva računara, jedna DreamCatcher tabla, dva obojena pokazivača | *Projekat razreda na jednoj tabli, bez naloga, bez oblaka.* |
| 0:30 | Razgovor: nastavnik šalje zadatak, učenik vraća fajl | *Fajlovi ostaju u učionici.* |
| 0:38 | Pločice Školske klupe, deljenje ekrana | *Nastavnik vidi razred i deli ekran.* |
| 0:44 | Dečja soba, Neo BASIC, Školsko zvono | *Od prvog klika do prvog programa.* |
| 0:48 | Dijana, poruka | *OS sa kojim učiš praveći.* |

Svaki slajd funkcije koja još nije kodirana nosi oznaku *Plan, još nije kodirano*.

## Mesec po mesec: faze od sada (korak 755)

Vlasnik je tražio (13. decembar 2026) plan po fazama i po mesecima od sada, sa time kako napredujemo, i da se dokumentacija i videi osvežavaju svakog meseca (korak 754). Meseci ispred su plan, ne obećanje: pri svakom mesečnom osvežavanju popunjava se red *Gde smo*, a kasniji meseci se pomeraju po stvarnom tempu.

| Mesec | Faza (plan promocije) | Obrazovni fokus | Koraci koji trebaju | Šta README, docs i video pokazuju tog meseca |
| --- | --- | --- | --- | --- |
| decembar 2026 | 0, devlog | Sam plan: pomoć, uputstva, zajedničko učenje | 733 do 737, 754 do 756 (upisani) | Ova strana, odeljak u README-u, scenario za *Uči sa Neom* |
| januar 2027 | 0, devlog | Pomoć za ceo sistem i obilazak pri prvom paljenju, završeni | 366 do 369 | Prvi video *Uči sa Neom* (756) sa pravim snimcima Pomoći i obilaska |
| februar 2027 | 0, devlog | Kratka pomoć u prvim programima (F1, Pomoć › Ovaj program) | 733 (prvi programi) | Strane pomoći za Ormar, Neo DOS, Podešavanja; snimci F1 |
| mart 2027 | 1, tiho | Pisano uputstvo, prvo izdanje (HTML, PDF) uz ISO na prekretnici | 734 | Uputstvo u Neo folderu i na veb strani; grupe nastavnika samo uz vlasnikovo odobrenje |
| april 2027 | 1, tiho | Pero i Razgovor na lokalnoj mreži | 194 do 197, 201 do 203 | Razgovor deli zadatak, živ fajl iz Pera |
| maj 2027 | 1, tiho | DreamCatcher tabla na dva računara | koraci DreamCatcher-a u [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md) | Dva pokazivača na jednoj tabli |
| jun 2027 | 1, tiho | Školska klupa: pregled razreda i deljenje ekrana | 205 | Pločice Školske klupe; demo za kraj školske godine |
| jul 2027 | 1, tiho | Dečja soba i Neo BASIC za leto | [KIDS.sr.md](KIDS.sr.md), [NEO-BASIC.sr.md](NEO-BASIC.sr.md) | Letnji kutak programiranja za decu |
| avgust 2027 | 1, tiho | Kamera za učenje kroz pravljenje, ako bude odobrena | 738 do 742 (PR #228) | Stop-motion napravljen na Neu |
| septembar 2027 | 1 → 2 | Povratak u školu: uputstvo za svaki program iz 1.0 | 733, 734 završeni | *Uči sa Neom* sa skoro svim slajdovima pravim |
| oktobar 2027 | 2, lansiranje kad je 1.0 spreman | Lansiranje 1.0, ako su grupe 1 i 2 gotove | grupe 1 i 2 | Video i README za lansiranje; inače mesec ponavlja fokus koji kasni |
| novembar 2027 | 2 → 3 | Početak 1.1: puna uputstva i školska upotreba | 735, 736, 743 do 747 | Šta 1.1 donosi školama |
| posle 1.1 | 3 | Interaktivni tutorijali u programima (1.2) | 737 | Tutorijali na delu |

### Gde smo (popunjava se svakog meseca)

| Mesec | Urađeni koraci (obrazovanje) | Kodiranje ukupno | Čovek-meseci | Napomena |
| --- | --- | --- | --- | --- |
| decembar 2026 | 366 prvi deo, 367, 368, 372 do 374 | vidi [PROGRESS.md](PROGRESS.md) | oko 66 od 5 350 č-m (oko 1,2 %) | plan upisan; brojevi iz poslednjeg izveštaja o kodiranju |
| kraj decembra 2026 | 369 (Pomoć uči gde ne pomaže), 155 do 158 (veći ekran i tekst, red čitača), 194, 195, 197 (Pero sa HTML, EPUB, PDF), 733 F1 i 734 priručnik prvi delovi, 821 Beleške | vidi [PROGRESS.md](PROGRESS.md), runde 3 do 9 | oko 184 od 5 350 č-m (oko 3,4 %) | ispred plana: Pero (planirano za april 2027) ima prvi deo; video *Uči sa Neom* i dalje čeka januar |
| 25. decembar 2026 (prekretnica od 5 %) | 733 F1 i 734 uputstvo u Peru, NeoFilm-u, Gramofonu i prozoru Testera (F1 i F2), uputstva za Pero i NeoFilm, LEARN QUILL, LEARN ROOM, LEARN GRAMOPHONE | vidi [PROGRESS.md](PROGRESS.md), runde 10 do 60 | oko 268 od 5 350 č-m (5,0 %) | ISO S-180; Tester drži svih 952 otvorena test zadatka u jednom prozoru; video *Uči sa Neom* još čeka januar |

## Srpski aspekt

Uzor za uputstvo i video je ton *Računara u vašoj kući* (1984), čiji su tekstovi korak po korak naučili jednu generaciju da kod kuće sklopi Galaksiju (Galaksija samo kao istorija, nikad kao prethodnik Nea). Lekcije prate nastavni plan informatike za osnovnu školu; sve latinicom i ćirilicom. Kanali za nastavnike (grupe i forumi nastavnika informatike u Srbiji) su u planu promocije i koriste se samo uz vlasnikovo odobrenje.

Inspirisano: BBC Computer Literacy Project i BBC Micro u školama (BBC, Velika Britanija, 1981), Apple II u učionicama i MECC (SAD, 1978 i kasnije), Scratch i njegov desktop editor bez interneta (MIT, 2007 i kasnije), Veyon (2017, ranije iTALC 2004).

Koraci (23. decembar 2026): most ka školskom serveru (Moodle, Nextcloud) je korak **1028** u 1.1, [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).
