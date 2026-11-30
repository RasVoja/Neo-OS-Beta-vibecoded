# DeLorean: lako čuvanje podataka, put kroz vreme

[English](BACKUP.md) · **Srpski** · Plan, 29. novembar 2026. Sve na ovoj strani je **[lite]**: samo softver, na običnim x86_64 i ARM računarima.

![DeLorean, nacrtan srebrni automobil sa vratima nalik krilu galeba, između strelica PROŠLOST i BUDUĆNOST](assets/delorean.sr.svg)

> **Lako čuvanje podataka. Put kroz vreme.**
> *Nazad u prošlost, lako. Nazad u budućnost.*

**DeLorean** je program za rezervne kopije i vraćanje u Neo Boing Platinum OS-u. Zauzima mesto ranijeg imena **Čuvar** ([APP-NAMES.sr.md](APP-NAMES.sr.md)); to je isti program, porastao, a ne drugi ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md)). Ikona mu je nacrtan automobil koji putuje kroz vreme: dok se kopija upisuje vozi **napred**, u budućnost; dok traje vraćanje vozi **nazad**, u prošlost, sa dva užarena traga iza sebe.

Ime je omaž automobilu vremeplovu iz filma *Povratak u budućnost* (*Back to the Future*, 1985) i automobilu DeLorean DMC-12 (1981). Oba imena su zaštićeni znaci svojih vlasnika, pa ime mora da se proveri pre izdanja 1.0; ako ne može da se koristi, program zadržava crtež i zove se **Vremeplov** (*Time Car* na engleskom).

## Zašto može ovako jednostavno

Sam sistem je **potpisan sloj samo za čitanje** ([ADVANCED.sr.md](ADVANCED.sr.md), X17). Obnova ili nova instalacija ga vraćaju u svakom trenutku, pa rezervna kopija nikad ne mora da kopira ceo sistem. Ono što je zaista tvoje je malo:

| Šta | Gde | U DeLorean fajlu |
| --- | --- | --- |
| Podešavanja svakog programa, sa verzijama | `ENV:` i `ENVARC:` | uvek |
| Tvoji dokumenti | `DOCS:` (folderi dokumenata u `HOME:`) | uvek |
| Šta leži na Stolu i kako je raspoređeno | folder Stola i njegov fajl rasporeda | uvek |
| Posao u toku, nesačuvani nacrti | `TEMP:` | samo ako štikliraš (podrazumevano isključeno) |
| Programi iz Riznice i Linux kutije | samo imena i verzije | kao **spisak**: vraćanje ih ponovo instalira |
| Sistem | potpisani sloj | nikad |

Tipičan DeLorean fajl je zato od nekoliko megabajta do nekoliko gigabajta, a ne slika diska.

## DeLorean fajl

- **Jedan fajl**, `Ime-2026-11-29.delorean`: tar arhiva spakovana sa **zstd** (specifikacija 7d), pa se otvara običnim alatima na bilo kom sistemu, i bez NBPOS-a.
- **Prvo manifest**, koji se pročita u trenu bez raspakivanja: datum i vreme, ime računara, verzija NBPOS-a, koliko fajlova i koliko su veliki, spisak programa čija su podešavanja unutra i **mala slika Stola** u trenutku kopiranja.
- **Kontrolni zbirovi** za svaki fajl (BLAKE3) i izborni **PAR2 podaci za oporavak** (specifikacija 7d), pa se i izgreban disk ili umoran USB ključ još mogu pročitati.
- **Deli se na delove** manje od 4 GB kad je odredište **FAT32**; na exFAT, NTFS, ext4 i Neo fajl sistemu ostaje jedan fajl.
- **Izborna lozinka** (age šifrovanje), traži se dva puta, uz upozorenje da zaboravljena lozinka ne može da se povrati. Brava je čuva u Ključaru samo ako tražiš.

## Pravljenje rezervne kopije

1. Otvori **DeLorean** (Neo meni › *DeLorean*, ili desni klik na USB ključ › *Napravi kopiju ovde*).
2. Izaberi odredište: **USB ključ ili disk**, **CD, DVD ili Blu-ray** (narezivanje i deljenje na više diskova radi DeLorean), **mrežni disk** (`SMB:`, `SSH:`, `NAS:` iz [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md)) ili folder.
3. Pritisni **Putuj u budućnost**. Auto vozi udesno dok se fajl upisuje; zatim DeLorean **pročita fajl nazad** i proveri svaki kontrolni zbir pre nego što kaže *Gotovo*.

Dodatne opcije, svaka na jedno štikliranje:

- **Samo ono što se promenilo:** posle prve pune kopije sledeće čuvaju samo fajlove promenjene od tada, pronađene kroz dnevnik promena fajl sistema (ideja Amiginog arhivskog bita). Lanac takvih fajlova vraća na bilo koji od svojih datuma.
- **Po rasporedu:** svaki dan, svake nedelje ili kad se utakne izabrani USB ključ. Dijana podseća **najviše jednom nedeljno**, tiho u Traci, ako dugo nije bilo kopije; nikad ne prekida ([RESIDENTS.sr.md](RESIDENTS.sr.md)).
- **Spisak za preskakanje:** folderi koje nikad ne želiš u fajlu (keš igara, preuzimanja).
- **Neo DOS:** `DELOREAN BACKUP TO USB0:`, `DELOREAN LIST fajl`, `DELOREAN RESTORE fajl`, `DELOREAN VERIFY fajl` ([NEO-DOS.sr.md](NEO-DOS.sr.md)).

## Vraćanje: put u prošlost, sa pregledom

1. **Dvoklik** na `.delorean` fajl, prevuci ga na DeLorean, ili odgovori *Da* kad Instaler posle nove instalacije pita *Imaš li DeLorean fajl?* ([INSTALLER.sr.md](INSTALLER.sr.md)).
2. DeLorean pokaže **datum** krupnim slovima (*Putovanje u: 12. novembar 2026, 18:40*) i **pregled kako bi stanje trebalo da izgleda**: sliku Stola iz kopije pored današnjeg Stola i običan spisak: *vratiće se 42 dokumenta, 7 će zameniti starije verzije, vratiće se podešavanja 12 programa, 3 programa će se ponovo instalirati; ništa drugo se ne dira.*
3. **Prva potvrda:** *Putuj u prošlost*.
4. **Druga potvrda**, koja imenuje datum: *Da, vrati me na 12. novembar 2026*. Ništa se ne menja pre drugog klika.
5. Pre nego što se upiše prvi fajl, DeLorean napravi **povratnu kartu**: malu kopiju onoga što će biti zamenjeno. Ako prošlost ne izgleda kako treba, **Nazad u budućnost** jednim klikom poništava vraćanje.

Možeš da vratiš i **jedan fajl, jedan folder ili podešavanja jednog programa** sa bilo kog datuma: otvori fajl, pregledaj ga kao prozor Ormara, izvuci ono što ti treba.

**Nadogradnja uz DeLorean fajl:** podešavanja nose verzije svojih programa (`ENV:` verzije iz koraka 278), pa na novijem NBPOS-u svaki program sam prevodi svoja stara podešavanja, a ona koja ne može da prevede čuva sa strane i navodi ih, nikad ih tiho ne baca.

## DeLorean Spas: samo za hitne slučajeve

Kad sistem **ne može da se pokrene**, obična kopija ne može da radi. Za taj slučaj postoji poseban, jasno označen alat, **DeLorean Spas** (*DeLorean Rescue*), u meniju za pokretanje (drži Esc, [ADVANCED.sr.md](ADVANCED.sr.md)) i na NBPOS USB ključu:

- čuva **celu particiju kao sliku** (samo zauzete blokove, spakovane sa zstd) i **tabelu particija** (GPT) na drugi disk, i vraća ih nazad;
- može i da iz sistema koji ne kreće izvuče samo foldere `DOCS:`, `ENVARC:` i Sto, u običan DeLorean fajl;
- prikazuje se u **crvenom okviru**, svaki ekran imenuje disk po proizvođaču, veličini i imenu, a upis nazad traži dve potvrde, kao Instaler;
- nije deo svakodnevnog programa, pa niko greškom ne prepiše disk.

## Inspirisano sa

| Izvor | Platforma, godina | Šta DeLorean uzima |
| --- | --- | --- |
| Amiga Backup Version 3 (Aminet `disk/bakup`) | AmigaOS 3.2, m68k, 2020-e (godina za proveru) | Pune i inkrementalne kopije po arhivskom bitu, vraćanje jednog fajla ili foldera u izabranoj verziji, kopija na NAS, pomoćnik za hitne slučajeve *RescueRestorer* |
| BackUp (Onyxsoft) | AmigaOS 2.04 i noviji, 1990-e (godina za proveru) | Kopira samo promenjeno, spiskovi za preskakanje, samostalni izlaz posle posla, rad iz školjke |
| AMI-Back i Diavolo Backup | Amiga, 1990-e (godine za proveru) | Pun, izborni i režim slike, filtriranje po arhivskom bitu, kopije po rasporedu, mrežna odredišta |
| DiskPart | AmigaOS, 2020-e (za proveru) | Posebno čuvanje tabele particija (na Amigi RDB), u DeLorean Spasu |
| Amiga Guardian (Copperbyte) | Amiga, 2020-e (za proveru) | Tačke vraćanja kao nešto što početnik razume |
| Video Backup System (Hugo Lyppens) | Amiga, 1990-e (za proveru) | Ispravljanje grešaka (Reed-Solomon) na nepouzdanim medijima; u DeLoreanu PAR2 na optičkim diskovima |
| X-Copy | Amiga, kraj 1980-ih (za proveru) | Provera posle upisa, uvek |
| Time Machine | macOS 10.5 Leopard, 2007 | Kopija koja se pregleda po datumu i ideja da kopiju treba da bude zabavno gledati |

## Šta samo NBPOS radi

Vraćanje sa **pregledom prošlosti** (slika Stola iz kopije pored današnje i običan spisak onoga što će se promeniti), **dve potvrde, od kojih druga imenuje datum**, i automatska **povratna karta**, u fajlu koji svaki sistem može da otvori. Vidi [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md), stavka 24.

## Koraci kodiranja 361 do 365 (oko 10 čovek-meseci)

| Korak | Šta |
| --- | --- |
| 361 | Format `.delorean`: tar i zstd, manifest sa slikom Stola, BLAKE3 kontrolni zbirovi, PAR2, delovi manji od 4 GB za FAT32, izborna age lozinka; biblioteka i testovi koji fajl otvaraju običnim `tar` i `zstd` na Linuksu |
| 362 | Pravljenje kopije: šta ulazi, *Samo ono što se promenilo* po dnevniku promena, provera posle upisa, odredišta USB, optika (narezivanje i deljenje), `SMB:`/`SSH:`/`NAS:`; raspored; Dijanin nedeljni podsetnik; `DELOREAN` u Neo DOS-u |
| 363 | Vraćanje: otvaranje fajla, datum i pregled (Sto uporedo, spisak promena), dve potvrde, povratna karta, vraćanje jednog fajla i po programu, prevođenje starih podešavanja po `ENV:` verzijama, pitanje u Instaleru |
| 364 | DeLorean Spas: slika particije i kopija GPT-a i njihovo vraćanje iz menija za pokretanje i sa USB ključa, spasavanje `DOCS:`/`ENVARC:`/Stola iz sistema koji ne kreće; crveni okvir i dvostruka potvrda |
| 365 | Nacrtan auto kao ikona, njegova vožnja napred i nazad kao animacija, slogani, strane pomoći SR i EN, HTML demo i video (renderuje se na sledećoj prekretnici) |
