# Profili: korisnici sistema, profili pregledača, saradnja i škola

[English](PROFILES.md) · **Srpski** · 1. januar 2027.

**Stanje: usvojeno** (vlasnik, 1. januar 2027: *„Usvoji tj. mapiraj i zatvori“*, D1 do D4 po preporuci). P1 do P15 su koraci **1802 do 1816** u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Ništa nije kodirano. Svi brojevi čovek-meseci (č-m) su procena.

Vlasnik je tražio (1. januar 2027): *„Dodaj u roadmap do 1.0: browser dopušta profile kao Firefox (recimo za dva Gmail i sl. naloga) ali i po opštem profilu korisnika. Moguća je saradnja profila tj. korisnika. Razviti u naprednu ličnu upotrebu i odvojenu za obrazovanje. Celi korisnički profili OS-a vuku bekap svojih dokumenata, podešavanja ali i profila browsera. Kod edukativne upotrebe mogu da se zaštite lozinkom ili da ih otključava ili zaključava nastavnik. Razradi i daj predlog.“*

## 1. Šta već postoji

| Gde | Šta | Verzija danas |
| --- | --- | --- |
| 1021 | Profili korisnika (dečji, običan, pro), svaki sa svojim `ENV:` i dokumentima | 1.1 |
| 1022 | Dečja soba kao profil ([KIDS.sr.md](KIDS.sr.md)) | 1.1 |
| 768 | Lozinka ili PIN po profilu, skrivena obaveštenja na zaključanom ekranu | 1.0, delom urađeno |
| 704 | Kontejneri u Putniku (posao, banka, igre) vezani za profile | 1.1 |
| 743, 745 | Brava za kameru i mikrofon po profilu, Školska klupa | 1.1 |
| 895 do 897 | Mozak po profilu, izvoz i uvoz | 1.1 |
| 361 do 365 | Vremeplov, bekap ([BACKUP.sr.md](BACKUP.sr.md)) | 1.0 |
| 894, 1114, 1115 | Osnova Putnika, uvoz iz Firefox-a i Chromium porodice | 1.0 |

**Rupa:** Putnik nema svoje profile, a profili sistema su tek u 1.1. Bez njih nema ni bekapa po osobi ni škole. Zato predlog **seli jezgro koraka 1021 u 1.0** i gradi ostalo na njemu.

## 2. Tri nivoa, jedno pravilo

| Nivo | Šta odvaja | Primer |
| --- | --- | --- |
| **Profil sistema** (osoba) | dokumente, podešavanja (`ENVARC:`), izgled, Mozak, Keyring, sve profile Putnika | Vojin, Ana, Učenik 7 |
| **Profil Putnika** (nalog) | kolačiće, istoriju, obeleživače, lozinke, dodatke | „Lični Gmail“, „Posao Gmail“ |
| **Kontejner** (1.1, korak 704) | samo kolačiće u karticama istog profila | banka u jednoj kartici |

**Pravilo:** sve što pripada osobi živi pod jednim korenom `HOME:` (na disku `DH0:Korisnici/<ime>/`). Bekap, prenos i zaključavanje rade nad tim jednim korenom, pa ne mogu da zaborave deo (na primer profile Putnika).

## 3. Predlog koraka

### A. Profili sistema u 1.0

| Korak | Šta | DOS / GUI / BASIC | Inspired by (izvor, platforma, godina) | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **1021** (seli se) | Jezgro profila ide u 1.0: vrste **Lični**, **Pro**, **Dečji**, **Učenik**, **Nastavnik**; svaki sa svojim `HOME:`, `ENV:`, dokumentima | — | Amiga MultiUser (1990-e), Mac OS 9 Multiple Users (1999) | 1.1 → **1.0** | 5 č-m (postojeći) |
| **1802** | **Ekran prijave i brza promena korisnika**: Dijana drži karticu sa slikom i bojom profila, *Gost* bez traga, promena bez odjave (Win+Shift+U), programi drugog korisnika spavaju | `USER SWITCH Ana`, `WHOAMI` / Neo meni › *Promeni korisnika* / `USER$` | Windows XP brza promena korisnika (2001) | 1.0 | 1,5 č-m |

### B. Profili Putnika

| Korak | Šta | DOS / GUI / BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **1803** | **Profili u Putniku** kao u Firefox-u: više naloga iste osobe (dva Gmail-a, posao i lično), svaki sa svojim kolačićima, istorijom, obeleživačima, lozinkama (svoj odeljak Keyring-a) i dodacima; boja i ikonica profila na prozoru i na dugmetu u Traci; *Otvori vezu u profilu…*; *ovaj sajt uvek u profilu X* | `VOYAGER PROFILE NEW "Posao"`, `VOYAGER OPEN url PROFILE Posao` / Putnik › Profili / `BROWSE url, "Posao"` | Firefox Profile Manager (Mozilla, 2004) i novi birač profila (2025); Chrome profili (Google, 2011) | 1.0 | 2 č-m |
| **1804** | **Putnik prati profil sistema**: svaki korisnik dobija svoj podrazumevani profil Putnika sam od sebe; profili Putnika su fascikle u `HOME:Voyager/`, pa ih drugi korisnik ne vidi; privatni prozor i Gost prozor ne čuvaju ništa | `VOYAGER PROFILES` / — | Chrome Guest mode (Google, 2014) | 1.0 | 0,75 č-m |
| **1805** | **Uvoz u izabrani profil**: uvoz iz 1114/1115 pita *u koji profil*, Firefox profil po profil postaje Putnik profil jedan na jedan (i sa Windows particije preko 344) | `VOYAGER IMPORT FIREFOX PROFILE Posao` / Uvoz › *u profil* | Firefox Import Wizard (Mozilla) | 1.0 | 0,25 č-m |

### C. Saradnja profila (korisnika)

| Korak | Šta | DOS / GUI / BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **1806** | **Zajedničko i „Pošalji profilu…“**: fioka *Zajedničko* za sve korisnike na ovom računaru; deljenje jedne fascikle sa jednim profilom (čitanje ili i pisanje), uvek uz pristanak i vidljivo u Domaru; desni klik › *Pošalji profilu…* stavlja fajl ili obeleživač u njegovo *Primljeno*; zajednička fascikla obeleživača između profila | `SHARE Projekat WITH Ana RW`, `SEND fajl TO Ana` / desni klik / `SHARE` | Mac OS X Public i Drop Box (Apple, 2001) | 1.0 | 1,5 č-m |
| **1807** | **Radimo zajedno**: zajednička fascikla projekta za dva ili više profila, brava po fajlu (*Ana uređuje*), svaka promena u Vremeplovu sa imenom ko je menjao, *vrati Aninu verziju* | `PROJECT NEW Kuca WITH Ana,Marko` / Fioka › *Radimo zajedno* | Amiga MultiUser grupe (1990-e), Git (2005) kao istorija | 1.0 | 1 č-m |
| **1816** | **Uređivanje uživo** u Quill-u i DreamCatcher-u za dva korisnika (isti PC ili LAN), kursor sa bojom profila | `QUILL file SHARED` | Etherpad (2008), SubEthaEdit (2003) | 1.1 | 3 č-m |

### D. Napredna lična upotreba

| Korak | Šta | DOS / GUI / BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **1808** | **Lični profil za napredne**: šifrovan `HOME:` (ključ iz lozinke, opciono u TPM-u uz PIN), automatsko zaključavanje, **dva lica iste osobe** (*Posao* i *Kuća*) sa svojim radnim stolom, Putnik profilima i obaveštenjima, promena jednim klikom bez odjave; *Fokus* (1185) može da prati lice | `USER FACE Posao`, `HOME LOCK` / Traka › lice / — | macOS Focus filteri (Apple, 2022), Android Work profile (Google, 2014) | 1.0 | 1,5 č-m |

### E. Bekap celog profila

| Korak | Šta | DOS / GUI / BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **1809** | **Vremeplov po profilu**: jedan bekap nosi **dokumente, podešavanja (`ENVARC:`), izgled, Keyring, sve profile Putnika** (obeleživači, istorija, lozinke šifrovane, kolačići samo ako se štiklira) i Mozak (896); raspored po profilu; vraćanje celog profila ili jednog dela sa pregledom (*samo Putnik profil „Posao“*) | `BACKUP PROFILE Vojin TO USB0:`, `RESTORE PROFILE … ONLY VOYAGER` / Vremeplov › *Moj profil* | Time Machine (Apple, 2007), Firefox Sync (Mozilla, 2007) | 1.0 | 1,5 č-m |
| **1810** | **Preseli profil**: izvoz jednog profila u fajl `.neoprofil` (šifrovan) na stik ili preko LAN-a i uvoz na drugom Neo računaru, sa pitanjem za ime i za spajanje sa postojećim | `PROFILE EXPORT`, `PROFILE IMPORT` / Podešavanja › Korisnici | Windows Easy Transfer (Microsoft, 2007) | 1.0 | 0,75 č-m |

### F. Obrazovanje

| Korak | Šta | DOS / GUI / BASIC | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **1811** | **Nastavnik i odeljenje**: profil *Nastavnik* pravi profile učenika u grupi (spisak imena ili CSV, i sa ćirilicom), štampa kartice za prijavu, grupe po odeljenju (*7-2*), brisanje na kraju godine posle izvoza portfolija | `CLASS NEW 7-2 FROM spisak.csv` / Podešavanja › Korisnici › *Odeljenje* | Edubuntu (2005), Apple Classroom (2016) | 1.0 | 1 č-m |
| **1812** | **Zaključaj i otključaj**: profil učenika štiti lozinka, PIN ili slika-lozinka (za male); nastavnik može da **zaključa** profil (ceo, ili samo programe, ili *Režim provere znanja*: dozvoljeni programi i sajtovi), da ga **otključa** i da **resetuje lozinku**; učenik uvek vidi katanac i razlog (*zaključao nastavnik do 11:45*) | `CLASS LOCK 7-2 EXAM`, `USER UNLOCK Ana` / Nastavnik › *Zaključaj* | Safe Exam Browser (ETH Cirih, 2010-e), ChromeOS upravljanje za škole (Google, 2012) | 1.0 | 1,5 č-m |
| **1813** | **Putnik za školu**: profil Putnika za učenika sa bezbednom pretragom (Mojeek i DuckDuckGo sa strogim filtrom), listom dozvoljenih sajtova koju postavlja nastavnik, bez čuvanja lozinki; istoriju vidi nastavnik samo ako je to pravilo objavljeno na ekranu prijave | `VOYAGER SCHOOL ALLOW sajt` / Nastavnik › *Putnik* | Kiwix i Kolibri kao offline izvor (748/749) | 1.0 | 1 č-m |
| **1814** | **Predaj i vrati**: učenik desnim klikom *Predaj nastavniku*, fajl ide u nastavnikov *Predato/7-2/Ana/*, nastavnik vraća sa komentarom; nastavnik vidi samo predato, nikad privatne fascikle | `HANDIN fajl`, `HANDBACK` / desni klik | Google Classroom predaja (2014), Moodle zadaci (2002) | 1.0 | 0,75 č-m |
| **1815** | **Učionica preko LAN-a**: nastavnik vidi ekrane učionice, zaključa sve jednim klikom, pošalje fajl, prikupi radove, pokaže svoj ekran svima; poveže se sa 745 Školskom klupom | `CLASS VIEW`, `CLASS SHOW` | Veyon (FLOSS, 2017, ranije iTALC 2004), Epoptes (FLOSS, 2011) | 1.1 | 3 č-m |

## 4. Zbir (procena)

| Verzija | Koraci | Oko |
| --- | --- | --- |
| 1.0 | 1021 preseljen (5), 1802 do 1814 | **+20 č-m** (15 novih + 5 preseljeno) |
| 1.1 | 1815, 1816, minus 1021 | **+1 č-m** (6 novih − 5) |

**Redosled:** posle tekućeg reda kodiranja (Quill, Hi Fi). Prvo 1021 i 1804 (koren `HOME:`), pa 1803, 1809, 1802, pa saradnja i škola.

## 5. Za krajnjeg korisnika i prilagođavanje (pravilo vlasnika)

| Lako na vrhu | Snaga ispod |
| --- | --- |
| Slika i boja profila, Dijana u boji profila na ekranu prijave | svaki profil je fascikla, svako podešavanje fajl u `ENVARC:` |
| Putnik pita *u kom profilu* samo prvi put za sajt | pravila *sajt → profil* kao lista za uređivanje |
| Vremeplov *Moj profil* jednim dugmetom | izbor delova, šifra, raspored, `BACKUP PROFILE` u skriptama |
| Nastavnik: tri dugmeta *Zaključaj · Otključaj · Provera znanja* | grupe, CSV, pravila sajtova, Neo DOS `CLASS` |

## 6. Srpski ugao

- Imena korisnika sa č, ć, š, ž, đ i na ćirilici, u putanjama i na ekranu prijave (Неша, Đorđe).
- Spisak odeljenja po srpskoj školi (*7-2*, razredni starešina), uvoz iz običnog Excel/CSV spiska.
- Opcioni set obeleživača za škole (Moja škola, RTS Planeta; adrese proveriti pre upisa).
- Zaštita podataka učenika po Zakonu o zaštiti podataka o ličnosti (2018): sve lokalno, bez oblaka, učenik vidi šta nastavnik može da vidi.

## 7. Odluke za vlasnika

| # | Pitanje | Preporuka |
| --- | --- | --- |
| D1 | Jezgro profila (1021) u 1.0? | Da, bez njega nema ni bekapa po osobi ni škole |
| D2 | Učionica preko LAN-a (1815) u 1.0 ili 1.1? | 1.1, u 1.0 nastavnik radi na istom računaru i preko *Predaj* |
| D3 | Šta nastavnik vidi? | Samo *Predato* i istoriju Putnika ako je pravilo objavljeno; nikad privatne fascikle |
| D4 | Kolačići Putnika u bekapu? | Isključeno po podrazumevanju (posle vraćanja se ponovo prijaviš), lozinke šifrovane da |
