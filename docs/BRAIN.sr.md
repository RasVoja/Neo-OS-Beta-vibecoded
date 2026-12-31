# Mozak i DreamCatcher kao lični pomoćnik

[English](BRAIN.md) · **Srpski** · Usvojeno 16. decembra 2026 (vlasnik: *„Odlično, ugradi u OS”*). Samo dokumentacija, ništa nije kodirano. Koraci 816 do 831 su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Moto: **„Uči sa tobom, ne umesto tebe.”**

> **Kodirano 31. decembra 2026 (korak 1428):** prva pomoć bez modela: `POMOZI <fajl>`, F8 u Peru i `POMOZI BELESKE` (ključne rečenice izabrane iz teksta, datumi i rokovi, srodni fajlovi, sledeći korak). Samo pravila; ništa ne napušta računar.

## 0. Kratak odgovor: šta je moguće

| Pitanje | Odgovor | Kada |
|---|---|---|
| (a) Proces „mozak” koji pamti i pomaže, radi na „Neo, uradi”, glasom i preko Dijane | **Da.** Dva sloja: *Pamćenje* (bez AI modela, radi na svakom PC-ju) i *Govor* (Neo asistent, otvoreni offline model, koraci 668-672) | Pamćenje 1.1, govor 1.2 |
| (b) DreamCatcher sarađuje sa programima i pokazuje korake do klika | **Da.** Kroz portove programa (Lux, korak 670), Neo Razvodnik i objekat Zadatak; tri režima: *Pokaži mi*, *Radi sa mnom*, *Uradi posle potvrde* | 1.1 |
| (c) Razgovor i rezultati sa verzijama, bez plaćenog AI-ja i bez brainrota | **Da.** Razgovor pored table, a svaki rezultat je *Radni list* (čvor sa verzijama) na tabli. Lestvica pomoći „Prvo ti” | 1.1, slobodan tekst 1.2 |
| DreamCatcher kao hub i umesto Notes widgeta | **Da** za Beleške (1.0), hub da, ali radni sto ostaje | 1.0 i 1.1 |
| „Stanje mozga” kao prenosiv i zaštićen backup | **Da.** Šifrovan fajl `.neomozak`, ključ samo kod tebe | 1.1 |
| Sinhronizacija sa Android, iOS, Windows, Linux, macOS u oba smera | **Da, preko otvorenih protokola** (CalDAV/CardDAV, Syncthing, KDE Connect), bez našeg oblaka | 1.1 |
| NeoGenie: zadatak u Neo BASIC, želja u korak/issue/web app | **Da.** Osnovno bez modela (mapa u BASIC već postoji, korak 517), slobodan tekst sa modelom | 1.1 i 1.2 |
| IFF objekti, 3D prikaz, veze kao atomi | **Da, ali pametno:** IFF kao kontejner za Neo-ove sopstvene formate i uvoz Amiga fajlova; „objekat” = fajl + datatype + veze u indeksu, ne pretvaranje svih fajlova | 1.1, 3D deo 1.2 |
| newton.library | **Da.** Mala fizika (Rapier, Rust, Apache/MIT): raspored mape silama, mek pokret ikona, igre | 1.1 |

**Ime:** javno ime je **Mozak** (EN *Brain*).

## 1. Mozak: šta je, a šta nije

Mozak **nije** čet-bot. To je lokalni servis koji pamti i povezuje:

| Sloj | Šta radi | Treba li AI model | Gde živi |
|---|---|---|---|
| **Pamćenje** | Graf činjenica i veza: projekti, ljudi, fajlovi, navike (kad radiš, koje programe koristiš zajedno), tvoj rečnik i nivo znanja po oblasti | Ne | `MOZAK:` (assign na `ENVARC:mozak/`), `neo-brain.library` |
| **Pravila** | „Kad uradiš X, ponudi Y” (jednom, tiho); predlozi iz navika, nikad sam ne pokreće | Ne | isto, pravila kao tekst koji možeš da čitaš i menjaš |
| **Govor** | Razume slobodan tekst i glas, piše objašnjenja | Da, samo Neo asistent (668-672), isključen dok ga ne uključiš | `LIBS:models/` |

- **„Neo, uradi …”**: bez modela radi preko gramatike namera na srpskom i engleskom („Neo, pošalji ovu fotku Marku”, „Neo, napravi tabelu troškova”). Sa modelom razume i slobodnije rečenice. Uvek prvo pokaže **plan** („Uradiću 3 koraka: …”), pa čeka potvrdu.
- **Glas**: offline prepoznavanje (whisper.cpp, MIT; srpski radi) i offline glas (Piper, MIT; srpski glas proveriti). Mikrofon se pali samo tasterom, nikad „uvek sluša”.
- **Dijana** je lice: oblačić, zvuk, mimika. Uvek jasno da je program, bez lažnih osećanja.
- **„Šta znam o tebi”**: stranica u Podešavanjima gde vidiš, menjaš i brišeš sve što Mozak pamti. Dugme **Zaboravi ovo** na svakom čvoru.
- **Neo DOS dublet**: `MOZAK SHOW`, `MOZAK FORGET <stvar>`, `NEO URADI "…"`, `NEO PLAN "…"` (samo plan, bez izvršenja).

**Pravilo „pametan, ne autonoman”**: Mozak predlaže, ne trči ispred korisnika. Najviše jedan nenametljiv predlog na sat po programu, nikad iskačući prozor, nikad sam ne šalje ništa van računara. Svaka izmena ide u Domarov dnevnik i može da se vrati (kao u koraku 670).

## 2. Saradnja sa programima: „pokaži mi do klika”

| Režim | Šta korisnik vidi | Primer |
|---|---|---|
| **Pokaži mi** | Strelica i obeleženi meni/dugme, korak po korak; ti klikćeš | „Kako da smanjim fotku?” › svetli NeoPhoto › Slika › Veličina › upiši 1920 |
| **Radi sa mnom** | Mozak radi jedan korak, ti potvrdiš sledeći | Preimenovanje 200 fotografija po datumu u Ormaru |
| **Uradi** (posle plana) | Plan, jedna potvrda, rezultat se vraća kao čvor na tablu | „Saberi kolonu B i pošalji rezultat u Pero” |

Kako tehnički: svaki program izlaže **port** (Lux, ARexx model). DreamCatcher šalje **Zadatak** (objekat iz predloga 791) programu, program vraća rezultat (fajl, broj, tekst) koji pada kao čvor sa vezom „nastalo iz”. Režim *Pokaži mi* čita menije programa iz Neo Kit-a, pa radi i za programe trećih strana koji koriste Neo Kit.

## 3. Razgovor i radni listovi, bez zavisnosti

Asistent je koristan zbog dve stvari: **razgovor** koji razume kontekst i **artifakt** (rezultat koji živi odvojeno, ima verzije i može da se nastavi). U Neo-u:

- **Razgovor** je panel sa desne strane DreamCatcher table (i Neo DOS `NEO`), ne poseban program.
- **Radni list** = Neo artifakt: dokument, tabela, Neo BASIC listing, mala web stranica ili plan. Svaki je čvor na tabli, sa verzijama (Vremeplov) i vezom ka razgovoru iz kog je nastao. Otvara se u svom programu (Pero, Abakus, Neo BASIC, Pregledač).
- **Sve ostaje u OS-u**: nema naloga, nema servera. Kad je model isključen, razgovor radi kao pametna pretraga i šabloni (Pomoć, uputstva 733-734, tvoje table).

### Protiv brainrota: „Uči sa tobom, ne umesto tebe”

| Mehanizam | Kako radi |
|---|---|
| **Prvo ti** | Kod zadataka za učenje Mozak prvo pita „Šta bi ti probao?” |
| **Lestvica pomoći** | Nagoveštaj › Objašnjenje › Primer › Rešenje; svaka stepenica je novo dugme, ne skače odmah na rešenje |
| **Učvrsti** | Ono što si naučio vraća se posle 1, 3, 7 dana kao kratko pitanje (Leitnerova kutija), samo ako to želiš |
| **Bez zavisnosti** | Nema nizova dana, bodova za lojalnost, obaveštenja koja vuku nazad; možeš da zadaš dnevni limit |
| **Po nivou** | Dete: najviše nagoveštaj (profil iz 1.1). Običan korisnik: do primera. Profesionalac: sve, uključujući *Uradi* |
| **Puna pomoć tamo gde treba** | Za zadatke iznad tvog nivoa koje samo želiš završene (npr. podešavanje mreže), Mozak radi maksimalno, ali pokaže šta je uradio |

**Uzor je dobar šahovski program**, ne prorok: igra na tvom nivou, posle partije pokaže gde si pogrešio i zašto, ponudi bolju varijantu, ali ne igra umesto tebe. Mozak isto: analizira, objasni, ponudi, a ti odlučuješ.

## 4. DreamCatcher kao hub i kao Beleške

- **Beleške**: Notes widget (koji je čekao) postaje **DreamCatcher Beleške**: pločica na stolu = tabla *Prijemno*. Brzo hvatanje Win+D. Beleška je odmah čvor, može da postane zadatak, deo mape ili dokument.
- **Hub**: prikaz **Dan** (danas: Rokovnik, otvoreni zadaci, beleške, pločice) kao jedan od prikaza table. Radni sto i programi ostaju; ko hoće, radi kroz zadatke i ne vidi strukturu OS-a, ko hoće da čačka, ide do Neo DOS-a i hardvera.
- **NeoUX-GUI-SDK**: Mozak, Zadatak i Radni list su klase u Neo Kit-u (Neo BOOPSI, opcija C), pa ih svaki program dobija besplatno.

## 5. Stanje mozga: prenosiv i zaštićen

| Šta | Predlog |
|---|---|
| Format | `.neomozak`: IFF-sličan kontejner (vidi odeljak 9) sa grafom, pravilima, tablama i radnim listovima |
| Šifrovanje | XChaCha20-Poly1305, ključ iz lozinke preko Argon2id; na disku ključ zapečaćen u TPM-u + PIN |
| Oporavak | Fraza od 24 reči koju samo ti zapišeš (kao BitLocker ključ, samo tvoja) |
| Prenos | Izvoz na stik ili kroz Syncthing; uvoz na bilo kom Neo-u traži lozinku |
| Profili | Svaki profil (dete, običan, pro) ima svoj Mozak; ne vide jedan drugog. Dečji profil ima svoj, poseban Mozak. Deljenje samo uz izričit pristanak, kroz BBBS, chat ili Hive (korak 895, odeljak 16) |
| Rezervna kopija i prenos | Izvoz i uvoz Mozga jednog profila sa napretkom (nastavlja gde je stao), šifrovano lozinkom koju biraš, upozorenje da se lozinka čuva na 3 mesta pri svakom bekapu, opcioni deo punog bekapa, zaštićeni uvoz, po istom pravilu pristanka (korak 896, odeljak 16) |
| Krađa | Ukraden fajl bez lozinke je beskoristan; nema kopije na internetu |

## 6. Sinhronizacija sa telefonom i drugim OS-ovima

**Podešavanja › Sinhronizuj sa mojim drugim uređajima**, sve isključeno dok ne izabereš.

| Šta | Protokol | Android | iPhone | Windows / Linux / macOS |
|---|---|---|---|---|
| Kalendar, kontakti, zadaci | CalDAV / CardDAV; Neo nosi mali lokalni server (Radicale, GPL-3) | DAVx5 (besplatan na F-Droid-u) | ugrađeno u iOS (Nalozi › CalDAV) | Thunderbird; macOS ugrađeno |
| Beleške, dokumenti, fotografije | Syncthing (MPL-2.0), direktno uređaj-uređaj | Syncthing-Fork (F-Droid) | samo preko aplikacija trećih strana, proveriti | Syncthing |
| Brza razmena, klipbord, SMS, obaveštenja | KDE Connect (korak 730) | puna aplikacija | KDE Connect u App Store-u, manje mogućnosti | KDE Connect / GSConnect |
| Kabl, bez mreže | MTP/PTP (korak 729) | da | fotografije | / |

**Oba smera**: beleške su Markdown, kalendar ICS, kontakti VCF, dokumenti ODT/DOCX. **Izlazni paket** spakuje sve u otvorene formate, pa možeš da nastaviš i *posle* Neo-a. Nema zaključavanja.

### Vlasnikov stvarni primer: Nothing Phone 2a › Redmi Turbo 5 Max

| Faza | Šta Neo radi za tebe |
|---|---|
| **Sada** (Nothing OS na Androidu) | Na telefon: DAVx5, Syncthing-Fork, KDE Connect (daješ dozvole na telefonu). Neo postaje „kuća” kalendara, kontakata i beleški; fotografije idu na Neo preko Syncthing-a |
| **Selidba** | Čarobnjak *Podešavanja › Telefon › Selidba telefona*: spisak koraka, provera da je sve na Neo-u, pa na novom telefonu iste tri aplikacije i uparivanje; sve se vraća samo |
| **Posle** (Xiaomi HyperOS) | Isto kao sada. Napomena: Redmi Turbo 5 Max je kineski model; kineski ROM obično nema Google servise, pa je baš otvoren put (CalDAV, Syncthing) koristan jer ne zavisi od Google naloga. Proveri koju verziju ROM-a kupuješ |
| **Iskrena granica** | Neo ne može da prenese WhatsApp/Viber prepiske ni podatke aplikacija; za to služe njihove sopstvene rezervne kopije. SMS se prenosi otvorenom aplikacijom za izvoz/uvoz SMS-a (proveriti pre koraka) |

## 7. Biblioteke i API (po Amiga modelu, Amiga imena kao aliasi)

| Biblioteka (Neo ime) | Tvoje ime kao alias | Šta daje | Logičko ime |
|---|---|---|---|
| `neo-brain.library` | `brain.library` | pamti, pitaj, predloži, zaboravi, „šta znam” | `MOZAK:` |
| `neo-dreamlink.library` | `link2dreamcatch.library` | pošalji čvor/zadatak na tablu, primi rezultat, otvori radni list | / |
| `neo-phonelink.library` | `link2phone.library` | uparen telefon, pošalji/primi, kalendar, SMS | `PHONE:` handler u `DEVS:` |
| `neo-genie.library` | `genie.library` | opis › plan › Neo BASIC / korak / issue / web app | / |
| `neo-iff.library` | `iffobject.library` | čitanje i pisanje IFF kontejnera (kao `iffparse.library`, AmigaOS 2.0, 1990) | / |
| `neo-links.library` | `mindlinks.library` | graf veza među objektima (pune i moguće veze) | / |
| (metoda u `neo-25dgui.library`, predlog 796) | `iff25-3Dobject.library` | kako se objekat crta u 2.5D/3D | / |
| `neo-newton.library` | `newton.library` | 2D fizika, kasnije 3D | / |

Svaka ima Neo DOS i Neo BASIC dublet i može se pozvati kao **zadatak** (Task) iz bilo kog programa.

Logička imena i komande su dvojezični (dvojezične komande iz koraka 807 do 815): `MOZAK:` = `BRAIN:`, `MOZAK SHOW` = `BRAIN SHOW`, `NEO URADI` = `NEO DO`.

## 8. NeoGenie

- **Učenik**: „Hoću igru gde žaba skače preko auta” › Genie napravi mapu u DreamCatcher-u › *Napravi program od ove mape* (korak 517) daje Neo BASIC kostur. U režimu učenja delovi su **prazni sa nagoveštajem** („ovde žaba treba da padne, probaj GRAVITY”), ne gotov program.
- **Developer / korisnik**: čvor **Želja** (feature request) sa poljima koja već koristimo: šta, zašto, gde u meniju i start meniju, *Inspired by*, srpski ugao, verzija (1.0/1.1/1.2). Izlaz po izboru: nacrt koraka za roadmap, Neo BASIC prototip, mala web aplikacija, ili tekst GitHub prijave (veza sa 787-788 upstream i 811 prijava greške). **Nikad ne šalje sam**; ti pritisneš Pošalji.

## 9. IFF, objekti i 3D

- IFF (Electronic Arts i Commodore, 1985, Jerry Morrison) je kontejner od „komada” (FORM, ILBM, 8SVX, ANIM, FTXT). Mala ispravka: ILBM je imao jednostavnu kompresiju ByteRun1, ali uglavnom jeste bio „sirov”. Ideja je živa i danas: RIFF (WAV, AVI) je IFF potomak, a PNG je komadni format po istom principu.
- **Predlog**: ne pretvarati sve fajlove u IFF (izgubili bismo saradnju sa ostatkom sveta). Umesto toga:
  1. **Neo objekat** = fajl (u svom formatu) + datatype klasa (šta je) + veze i opis u indeksu (Traži). Svaki fajl je tako „objekat” bez diranja samog fajla.
  2. **IFF kao kontejner za naše sopstvene formate**: DreamCatcher table, `.neomozak`, ikone, izvoz radnih listova.
  3. **Uvoz Amiga fajlova** kroz datatypes: ILBM, 8SVX, ANIM, FTXT (mali posao, lep retro dodatak).
- **3D GUI**: datatype zna šta je objekat i kako se otvara, pa dobija i metodu *nacrtaj se u 2.5D/3D*. Veze iz `neo-links.library` crtaju se kao na tvojoj slici: **puna linija** = postojeća veza, **isprekidana i pulsirajuća** = moguća veza koju predlaže Mozak. Ovo je isto što i predlog 802 (Atomi), pa se spajaju.

## 10. newton.library

| Upotreba | Podrazumevano |
|---|---|
| Raspored mape silama (opruge i odbijanje, Fruchterman-Reingold 1991): čvorovi sami nađu mesto | uključeno, mirno |
| Mek pokret: prozor ili ikona „klizne” i stane, ikona se blago odbije pri spuštanju | prati profile efekata; *Isključeno* = bez fizike |
| Dečja soba, igre, Neo BASIC naredbe `GRAVITY`, `BOUNCE` | uključeno |

Pravilo: fizika **nikad sama ne pomera tvoje stvari**; radi samo dok ti nešto pomeraš ili dok se mapa slaže. Motor: Rapier (Rust, Apache-2.0), radi i na GPU klasi 0.

## 11. Moto i promo

| Moto | Ocena |
|---|---|
| **OS sa ljudskim licem / OS with a human face** | Dobar i već je vizija. Napomena: podseća na „socijalizam sa ljudskim licem” (Dubček, 1968); za Jugo i istočnu publiku prepoznatljivo, u promo ga koristiti svesno |
| **Uči sa tobom, ne umesto tebe / Learns with you, not for you** | Usvojen kao moto Mozga; najjasnije kaže razliku od klasičnog AI-ja |
| **Raste sa tobom / Grows with you** | Dobar; prati dodavanje i **uklanjanje** funkcija (Riznica, *Daj samo ovo* 780) |
| **Po tvojoj meri / Made to measure** | Bolje od „fits your size” na engleskom |
| **Tvoj Mozak, tvoj profil. Deli se samo kad ti kažeš. / Your Brain, your profile. Shared only when you say so.** | Promo rečenica za korake 895 do 897 (18. decembar 2026), uvek sa nastavkom *„Uči tvoja podešavanja, nikad ne prepravlja program.” / „It learns your settings, never rewrites the program.”* Za bekap (896): *„Ponesi svoj Mozak. Nastavlja gde je stao.” / „Take your Brain along. It continues where it stopped.”* |

Koliko OS liči na čoveka: **ponaša se kao dobar učitelj** (strpljiv, objasni, pamti šta znaš), a **ne glumi čoveka** (bez lažnih emocija, bez „nedostajao si mi”). Uči od čoveka: tvoj nivo, reči, navike, ali sve vidljivo na stranici „Šta znam o tebi”.

Retro i savremeni uzori za promo: Apple Guide „coach marks” (Mac OS 7.5, 1994) za *Pokaži mi*; ARexx (1987) za saradnju programa; Datatypes (AmigaOS 3.0, 1992) i IFF (1985) za objekte; TheBrain (1998) i Obsidian graf (2020) za mapu; Anki/SuperMemo za ponavljanje; šahovski trener za filozofiju.

## 12. Srpski ugao

- Mozak govori srpski, latinicom i ćirilicom, i pamti koje pismo koristiš.
- **Teslin režim** u 3D prikazu: „vidi mašinu pre nego što je napraviš” (Tesla je tvrdio da mašine gradi u glavi); dobar uvod za 2.5D objekte.
- Kalendar sa pravoslavnim i državnim praznicima Srbije kao ICS, sinhronizuje se na telefon.
- Učenička Genie biblioteka primera iz srpskog školskog programa (Neo Škola).

## 13. Koraci (816 do 831, usvojeno 16. decembra 2026)

789 do 805 su Zadatak i 3D prikaz ([TASK-3D.sr.md](TASK-3D.sr.md)), 807 do 815 AROS i alati za developere.

| Korak | Šta | Verzija | Procena | Inspired by |
|---|---|---|---|---|
| 816 | Mozak jezgro: graf pamćenja, pravila, „Šta znam o tebi”, Zaboravi; `neo-brain.library`, `MOZAK:`, Neo DOS `MOZAK` | 1.1 | 3 č-m | TheBrain (1998); Plan 9 plumber (1992) |
| 817 | „Neo, uradi”: gramatika namera SR/EN bez modela, plan pre izvršenja, potvrda; DOS `NEO URADI`, `NEO PLAN` | 1.1 | 2,5 | ARexx (1987); Quicksilver (Mac, 2003) |
| 818 | „Pokaži mi kako”: obeleženi meniji i dugmad korak po korak, iz Pomoći 733-734 | 1.1 | 2 | Apple Guide (1994) |
| 819 | Razgovor pored table + Radni listovi (artifakti kao čvorovi, verzije) | 1.1 | 3 | Leo outliner (1996); Jupyter notebooks (2014) |
| 820 | Lestvica pomoći „Prvo ti”, ponavljanje, limit, po profilu | 1.1 | 2 | Leitnerova kutija (1972); SuperMemo (1987) |
| 821 | DreamCatcher Beleške umesto Notes widgeta (pločica, Prijemno, Win+D) | 1.0 | 1,5 | Stickies (Mac, 1994); Google Keep (2013) |
| 822 | Stanje mozga: šifrovan `.neomozak`, TPM + PIN, fraza za oporavak | 1.1 | 1,5 | age (2019); BitLocker oporavak (2007) |
| 823 | Sinhronizacija: lokalni CalDAV/CardDAV (Radicale), Syncthing, Markdown beleške, Izlazni paket | 1.1 | 3 | Radicale (2008); Syncthing (2013) |
| 824 | Selidba telefona + `PHONE:` handler + `neo-phonelink.library` (na 729/730) | 1.1 | 2 | Phone Clone / Mi Mover (2010-e); KDE Connect (2013) |
| 825 | NeoGenie: zadatak › Neo BASIC sa prazninama; Želja › korak/issue/web app (bez modela 1.1, slobodan tekst 1.2) | 1.1 + 1.2 | 3 | Logo (1967); GitHub issue šabloni (2016) |
| 826 | `neo-iff.library` + uvoz/izvoz ILBM, 8SVX, ANIM, FTXT | 1.1 | 1,5 | IFF (1985); iffparse.library (1990) |
| 827 | Neo objekti: indeks + `neo-links.library`, pune i moguće veze u Ormaru i DreamCatcher-u | 1.1 | 2,5 | Datatypes (1992); BeOS atributi (1996) |
| 828 | Datatype metoda za 2.5D/3D prikaz (zavisi od 796/799) | 1.2 | 1,5 | Datatypes; File System Navigator (SGI, 1992) |
| 829 | `neo-newton.library` (Rapier): raspored silama, mek pokret, `GRAVITY` u Neo BASIC-u | 1.1 | 2 | Box2D (2007); Fruchterman-Reingold (1991) |
| 830 | Moto i promo stranica „Uči sa tobom” SR+EN (video na milestone) | 1.1 | 0,5 | / |
| 831 | SDK: dokumentacija i primeri za sve biblioteke, DOS/BASIC dubleti | 1.1 | 1,5 | AmigaOS RKM priručnici (1985-) |

Ukupno oko **33,5 č-m**: 1.0 = 1,5; 1.1 = oko 29; 1.2 = oko 3. Tabela veličina u ROADMAP-1.0 je dopunjena.

Dodato 18. decembra 2026 (odeljak 16): koraci **895 do 897**, svi 1.1, **4,5 č-m**. Sa njima blok Mozga ima oko **39 č-m**: 1.0 = 1,5; 1.1 = oko 34,5; 1.2 = oko 3.

## 14. Sinergija sa 2.5D i 3D prikazom (koraci 789 do 805)

Vlasnik je pitao (16. decembar 2026): *„Da li neki od koncepata mogu da se primene i na naš 2.5D i 3D prikaz? Sinergija?”* Da, i to bez novih koraka: Mozak i 3D prikaz dele **jedan graf**, pa svaki od njih dobija ono što drugi već pravi.

| Koncept iz Mozga | Šta daje 2.5D Sobi (798) i 3D Prostoru (800) | Veza |
|---|---|---|
| Jedan graf veza (`neo-links.library`, 827) | Isti graf ima tri prikaza: mapa (2D, DreamCatcher), Atomi (2.5D, 802), Prostor (3D, 800). Nema drugog modela podataka za 3D | 827 + 802 + 800 |
| Moguće veze (Mozak predlaže) | Isprekidana, pulsirajuća veza u Sobi i Prostoru; prevučeš objekat do nje i ona postaje puna (prihvaćeno). Ništa se ne spaja samo | 816 + 802 |
| Fizika (`neo-newton.library`, 829) | „Magnetno privlačenje” sa slike: predložena veza blago privuče objekte dok ih pomeraš; raspored silama radi i u 3D (Rapier 3D) | 829 + 796/799 |
| Datatype ume da se nacrta (828) | Svaki fajl dobija svoj 2.5D lik (sprite atlas) i 3D oblik bez posebnog koda po tipu fajla; Soba i Prostor ga samo traže | 828 + 796/799 |
| Fokus po važnosti | Ono na čemu danas radiš (Mozak zna iz Zadataka i Rokovnika) dolazi napred i oštro, ostalo se blago povlači u dubinu: fokus + kontekst sa slike | 816 + 791 + 798 |
| „Neo, uradi” i traka „Šta želiš da uradiš?” | **Jedna traka**: 792 je izgled trake, 817 dodaje gramatiku namera, plan i glas. U Sobi traka pita i „ovo/ovde” (794 u 1.2) | 792 + 817 + 794 |
| „Pokaži mi kako” (818) | U Sobi Dijana prošeta do objekta ili menija koji treba; u Prostoru svetla putanja vodi do njega | 818 + 798/800 |
| Prostorni zvuk (797) | Tih nagoveštaj Mozga dolazi iz pravca objekta na koji se odnosi; podrazumevano mirno | 797 + 816 |
| Radni listovi (819) | Stoje na „polici” u Sobi kao predmeti sa verzijama; otvaraš ih dvoklikom | 819 + 798 |
| IFF kontejner (826) | Scena Sobe i Prostora čuva se kao `FORM NSCN`, pa se prenosi kao i svaki Neo fajl (i unutar `.neomozak`) | 826 + 822 |
| Teslin režim | Pre izgradnje (Neo BASIC, NeoGenie) predmet se vidi u 3D: „vidi mašinu pre nego što je napraviš” | 825 + 800 |

Pravila ostaju: sto podrazumevano ostaje 2D, Soba radi i na GPU klasi 0, fizika nikad sama ne pomera tvoje stvari, a Mozak ne preuređuje Sobu bez pitanja. Neo DOS: `LINKS SHOW <fajl>` (veze objekta), `ROOM FOCUS <tema>` (dovedi temu napred).

## 15. Odluke (usvojeno 16. decembra 2026, sve kako je predloženo)

| # | Odluka | Usvojeno |
|---|---|---|
| D1 | Ime | **Mozak / Brain** u dokumentaciji i u proizvodu |
| D2 | Slojevi | Pamćenje bez modela u 1.1, govor tek sa Neo asistentom u 1.2 |
| D3 | DreamCatcher kao hub | Da, prikaz *Dan*, ali radni sto ostaje |
| D4 | Notes widget | Postaje DreamCatcher Beleške u 1.0 (821) |
| D5 | Sinhronizacija | Samo otvoreni protokoli, bez našeg oblaka |
| D6 | Moto | „OS sa ljudskim licem” + „Uči sa tobom, ne umesto tebe” + „Raste sa tobom / Po tvojoj meri” |
| D7 | IFF | Kontejner za naše formate + uvoz Amiga fajlova; ne pretvaramo sve fajlove |
| D8 | newton.library | Da, Rapier, nikad sama ne pomera tvoje stvari |
| D9 | Koraci | 816 do 831 upisani; 789 do 805 su usvojeni istog dana, preklapanja (791, 792, 796, 802) su rešena u odeljku 14 |
| D10 | Mozak po profilu (18. decembar 2026) | Svaki profil u 1.1 ima svoj Mozak, dečji profil poseban; deljenje samo uz izričit pristanak kroz BBBS, chat ili Hive (895) |
| D11 | Rezervna kopija i prenos (18. decembar 2026, prošireno istog dana) | Izvoz i uvoz Mozga profila, po istom pravilu pristanka; izvoz nosi napredak sa korisnikom i nastavlja gde je stao, uvek traži lozinku koju bira korisnik, i svaki bekap upozorava da se lozinka čuva na 3 mesta; Mozak je opcioni, zaštićeni deo punog bekapa (osnovno se vraća i bez njega), izvozi se i sam, a uvozi samo kroz zaštićeni uvoz (896, jedinstvena funkcija 35) |
| D12 | Opcije po programu (18. decembar 2026) | Stavka Mozga u programu otvara opcije tog programa: šta je naučeno, uz poništavanje. Mozak nikad ne menja kod programa; samomodifikacija **nije** u planu (897) |

## 16. Mozak po profilu, rezervna kopija i opcije po programu (koraci 895 do 897, 18. decembar 2026)

Vlasnik je potvrdio (18. decembar 2026): svaki korisnički profil u 1.1 dobija svoj Mozak, Mozak može da se sačuva i prenese, a svaki program dobija svoje opcije Mozga. Samo dokumentacija, ništa nije kodirano.

### Pravila

- **Jedan profil, jedan Mozak.** Svaki profil (Dečja soba, običan, Pro; profili stižu u 1.1) ima svoj `.neobrain` (822) sa svojim ključem. **Dečji profil ima svoj, poseban Mozak**: nikad se ne meša sa Mozgom odraslog i čuva samo ono što treba dečjem nivou (nagoveštaji, nivo po predmetu, 820).
- **Deljenje samo uz izričit pristanak.** Ništa ne prelazi iz jednog Mozga u drugi samo od sebe. Deli se samo kroz **BBBS, chat ili Hive**, posle prozora koji tačno pokazuje koje stavke idu, kome, i da li jednom ili uvek; i primalac prihvata. U Dečjoj sobi potvrđuje i odrasli, isto kao kod dozvola za kameru (743). Svako deljenje je u dnevniku Domara i može da se povuče.
- **Rezervna kopija i prenos po istom pravilu.** Mozak profila može da se izveze i uveze, ceo ili izabrani delovi; uvoz u drugi profil ili na tuđi računar traži pristanak obe strane.
- **Bekap nosi napredak, ne samo biblioteku** (vlasnik, 18. decembar 2026). Pored onoga što Mozak zna, izvoz čuva šta je postigao sa tobom: šta je naučio o tebi, tvoj nivo po predmetu, stepenik na lestvici pomoći, otvorene lekcije i dokle je stigao. Posle uvoza na novom računaru ili ponovo instaliranom Neu **nastavlja gde je stao**. Bekap je ujedno i bekap **rasta** Mozga (vlasnik, 18. decembar 2026): nivo, Šegrt → Kalfa → Majstor, i sve što je naučio čuvaju se i vraćaju sa Mozgom, pod istom lozinkom; nikad ne kreće ispočetka kao Šegrt.
- **Lozinka obavezna, 3 mesta, svaki put.** Pošto je napredak lični, izvoz ne može bez lozinke koju bira korisnik (ključ iz 822 je ne zamenjuje). Pri svakom bekapu Neo pokaže isto jednostavno upozorenje: *„Čuvaj ovu lozinku na 3 mesta (na primer na papiru, u menadžeru lozinki, na drugom uređaju). Bez nje niko ne može da otvori ovu kopiju, ni Neo.”* Upozorenje nikad ne dobija *Ne prikazuj ponovo*.
- **Opcioni, zaštićeni deo bekapa** (vlasnik, 18. decembar 2026). U punom bekapu Vremeplova Mozak je poseban deo zaštićen lozinkom, koji štikliraš ili izostaviš. Sistem se osnovno vraća i bez njega; sa njim se vraća i napredak. **Izvoz samo Mozga** je dovoljan da nastaviš na drugom računaru. **Zaštićeni uvoz**: traži lozinku, proverava da je fajl ceo i nepromenjen, pokaže šta ulazi (profil, datum, koliko napretka) i tek onda upisuje, uz poništavanje.
- **Opcije po programu.** Klik na stavku Mozga u programu otvara **opcije tog programa**: šta je Mozak tu naučio, svaka stavka sa *Poništi* i *Zaboravi*, i prekidač *Uči u ovom programu*.
- **Mozak nikad ne menja kod programa.** Uči podešavanja, šablone, reči i predloge, sve čuvano u profilu i sve može da se poništi. **Samomodifikacija nije u planu**: nijedan program ne prepravlja sam sebe, nikakav kod se ne generiše u sistem.

### Koraci

| Korak | Šta | Verzija | Procena | Inspirisano |
|---|---|---|---|---|
| 895 | **Mozak po profilu**: jedan `.neobrain` po profilu, dečji profil sa svojim posebnim Mozgom; deljenje izabranih stavki samo uz izričit pristanak kroz BBBS, chat ili Hive (potvrđuju pošiljalac i primalac, u Dečjoj sobi i odrasli), dnevnik u Domaru, povlačenje bilo kad; Podešavanja › Mozak › Deljenje (padajući meni Podešavanja › Mozak), Neo DOS `BRAIN SHARE` | 1.1 (sa profilima) | 1,5 č-m | Multiple Users (Apple, Mac OS 9, 1999); Screen Time (Apple, iOS 12, 2018) |
| 896 | **Rezervna kopija i prenos Mozga, sa napretkom** (jedinstvena funkcija 35): izvoz i uvoz Mozga jednog profila, ceo ili izabrani delovi, na fleš, kroz Syncthing ili na drugi Neo. Izvoz nosi ne samo biblioteku (šta Mozak zna) nego i **napredak sa ovim korisnikom**: šta je naučio o tebi, nivo po predmetu (820), stepenik na lestvici pomoći, otvorene lekcije i dokle je stigao, pa posle uvoza **nastavlja gde je stao**. Bekap Mozga je ujedno i bekap **njegovog rasta**: nivo (Šegrt → Kalfa → Majstor) i sve što je naučio čuvaju se i vraćaju zajedno sa Mozgom, pod istom lozinkom. Izvoz je uvek šifrovan i **obavezno traži lozinku koju bira korisnik** (bez lozinke nema izvoza; ključ i fraza za oporavak iz 822 je ne zamenjuju); pri **svakom** bekapu, ne samo prvom, upozorenje traži da **lozinku čuvaš na 3 mesta** (na primer na papiru, u menadžeru lozinki, na drugom uređaju), jer bez nje niko ne može da otvori kopiju, ni Neo; u punom bekapu Vremeplova Mozak je **opcioni, zaštićeni deo**: sistem se osnovno vraća i bez njega, a sa njim se vraća i napredak; **izvoz samo Mozga** je dovoljan da nastaviš na drugom računaru; **zaštićeni uvoz** traži lozinku, proverava da je fajl ceo i nepromenjen, i pokaže šta ulazi pre nego što bilo šta upiše; uvoz u drugi profil ili na tuđi računar pita obe strane (pravilo pristanka iz 895); Podešavanja › Mozak › Sačuvaj i prenesi, Neo DOS `BRAIN EXPORT` (traži lozinku), `BRAIN IMPORT` (zaštićeno, traži lozinku) | 1.1 | 1 č-m (veličina ista, 18. decembar 2026: šifrovanje koristi 822, a napredak već stoji u `.neobrain`; prozor za lozinku i upozorenje su mali, rizik do +0,5 č-m) | Time Machine (Apple, Mac OS X 10.5, 2007); pravo na prenosivost podataka (GDPR član 20, EU, 2016); pravilo 3-2-1 za rezervne kopije (Peter Krogh, The DAM Book, 2000-te); izvoz zaštićen lozinkom (Bitwarden, 2020-te) |
| 897 | **Opcije Mozga u svakom programu**: stavka *Mozak…* u meniju svakog programa (Neo Kit je daje i programima drugih autora) otvara opcije tog programa: šta je naučeno (podešavanja, šabloni, reči, prečice), svako sa *Poništi* i *Zaboravi*, prekidač *Uči u ovom programu*; Mozak nikad ne menja kod; Neo DOS `BRAIN SHOW <program>`, `BRAIN UNDO <program>` | 1.1 | 3 č-m (sa *Raste sa tobom*) | Workbench ToolTypes (Commodore, Amiga, 1985); Siri predlozi po aplikaciji „Learn from this app” (Apple, iOS 12, 2018, treba proveriti) |

### Raste sa tobom: Šegrt, Kalfa, Majstor (korak 897 sa 853, dodato 18. decembra 2026)

Vlasnik je pitao da li Mozak treba da se sam menja dok uči, da prati rast i znanje korisnika. Odgovor, usvojen istog dana: **da za njegovu sliku o tebi, nikad za njegov kod.** Nema novog koraka; posao je unutar 897 (1 č-m više, sada 3 č-m) i koristi nivoe Vodiča iz 853.

| Šta raste | Kako (bez AI modela, lokalna pravila i brojanje) |
|---|---|
| Nivo po programu | Korišćene prečice, otvorena Pomoć, Poništi; *Šegrt → Kalfa → Majstor* (stari srpski zanatski redosled, EN *Apprentice → Journeyman → Master*); Mozak **predlaže** pomeranje nivoa Vodiča (853) i pomera ga tek kad potvrdiš |
| Šta već znaš | Mapa naučenih tema (Pomoć › Uči, Neo Škola 747): Mozak prestaje da objašnjava ono što znaš i predlaže sledeći korak |
| Predlozi | Prihvaćeni dobijaju veću težinu, odbijeni manju, stare navike vremenom blede |
| Kontrola | Strana *Mozak…* u svakom programu pokazuje nivo sa *Poništi*, *Zaboravi* i prekidačem *Uči u ovom programu*; Neo DOS `BRAIN LEVEL <program>` |

Pouka: lični meniji u Office 2000 (Microsoft, 1999) pomerali su stavke bez pitanja i smetali ljudima, zato Mozak samo predlaže i ništa ne pomera sam. Za 1.2, korak **1037** (dobio broj 23. decembra 2026): Neo asistent (668 do 672) mogao bi da dobije mali lokalni dodatak modelu naučen na tvojim podacima, isključen dok ga ne uključiš, uz *Izvezi* i *Obriši*.

Ukupno **5,5 č-m**, sve 1.1. Srpski ugao: prozor za pristanak i strana po programu na jednostavnom srpskom, latinica i ćirilica; porodica na jednom računaru (roditelji i deca) je prvi primer u Pomoći.

Izvori za telefon: [Redmi Turbo 5 Max (GSMArena)](https://www.gsmarena.com/redmi_turbo_5_max-14453.php), [Syncthing-Fork (F-Droid)](https://f-droid.org/en/packages/com.github.catfriend1.syncthingfork), [KDE Connect za iPhone (App Store)](https://apps.apple.com/us/app/kde-connect/id1580245991).

## 17. Dozvole i privatnost (18. decembar 2026)

Vlasnik je potvrdio (18. decembar 2026): Mozak čuva lične podatke, pa dobija čvrsta pravila privatnosti. Pravila važe za svaki već planirani korak Mozga (816, 822, 895 do 897) i za svaki budući. Nema novog broja koraka: pravila nose 816 (jezgro), 822 (šifrovanje), 896 (izvoz) i 897 (opcije po programu). Samo dokumentacija, ništa nije kodirano.

**Mozak nikad ne šalje podatke za marketing, reklame ili profilisanje.** Ni nama, ni bilo kome. Nema telemetrije iz Mozga, nema ID-a za reklame, nema „anonimne statistike”. Ovo pravilo nema prekidač.

### Pravila

| # | Pravilo | Šta znači u praksi | Inspirisano |
|---|---|---|---|
| 1 | **Samo lokalno** | Mozak živi samo na tvom računaru (`BRAIN:`). Nema oblaka, naloga, servera ni prijave. Usklađivanje sa tvojim uređajima (odeljak 6) ide od uređaja do uređaja i isključeno je dok ga ne uključiš | Syncthing (2013); local-first software (Ink & Switch, 2019) |
| 2 | **Dozvola po programu, za svaku stvar** | Program ne dobija „Mozak”. Traži jednu određenu stvar (na primer *tvoj nivo u tabelama*, *tvoje radno vreme*, *tvoje reči za prevod*). Prozor na jednostavnom jeziku: **Dozvoli jednom / Dok je program otvoren / Uvek / Ne dozvoli**. Podrazumevano je *Ne dozvoli*. U Dečjoj sobi potvrđuje i odrasli (kao u 743 i 895) | Dozvole tokom rada (Android 6.0, 2015); jednokratne dozvole (Android 11, 2020) |
| 3 | **Sažeti odgovori, ne sirovi podaci** | Program dobija odgovor, ne zapise iza njega: „nivo: početnik”, ne tvoju istoriju; „obično radi 9-17”, ne svako prijavljivanje. Program nikad ne čita graf Mozga direktno, samo kroz pitanja `neo-brain.library` | Približna lokacija (Apple iOS 14, 2020; Android 12, 2021) |
| 4 | **Dnevnik pristupa** | Svako pitanje se zapisuje: koji program je pitao, šta, kada i koliko često, i da li je dozvoljeno. Podešavanja › Mozak › Ko je pitao (padajući meni Podešavanja › Mozak › Ko je pitao), Neo DOS `BRAIN LOG`, Neo BASIC čita isti dnevnik. Neobično pitanje (mnogo pitanja, noću, od programa koji retko koristiš) se označava | App Privacy Report (Apple iOS 15.2, 2021); Privacy Dashboard (Android 12, 2021) |
| 5 | **Poništi i zaboravi** | Svaka dozvola se povlači jednim klikom, a svako sećanje može da se zaboravi (*Zaboravi ovo*, odeljak 1). **Zaboravi zaista briše** (iz grafa, iz indeksa pretrage i, pri sledećoj rezervnoj kopiji, iz kopija). Pre brisanja Neo nudi da **izveze** ono što se briše, da se ništa ne izgubi greškom. Neo DOS `BRAIN DENY <program>`, `BRAIN FORGET` | Pravo na brisanje (GDPR član 17, EU, 2016); prenosivost podataka (GDPR član 20) |
| 6 | **Šifrovano na disku, tvojom lozinkom** | Mozak je na disku uvek šifrovan (822: XChaCha20-Poly1305, Argon2id). Ključ ne može da se otvori **bez tvoje lozinke**; TPM može da doda drugu bravu, a fraza za oporavak je put nazad, ali nijedno ne zamenjuje lozinku. Ukraden disk ili fajl je beskoristan | FileVault (Mac OS X 10.3, 2003); LUKS (Linux, 2004) |
| 7 | **Izvoz samo uz lozinku** | Nijedan izvoz, rezervna kopija ili deljenje ne napušta računar nešifrovano. Svaki izvoz traži lozinku koju biraš (896) i upozorava da je čuvaš na 3 mesta | Izvoz zaštićen lozinkom (Bitwarden, 2020-ih) |
| 8 | **Jasna oznaka za svaki program** | Riznica i strana *Mozak…* svakog programa (897) pokazuju kratku oznaku: šta program sme da pita Mozak i šta je do sada pitao | App Privacy oznake (Apple, iOS 14.3, 2020) |
| 9 | **Nikad marketing** | Ništa iz Mozga se ne koristi za reklame, ponude ili profile, ni u Neu ni van njega. Program koji pokuša da pošalje odgovore Mozga van računara se zaustavlja i prikazuje u dnevniku | App Tracking Transparency (Apple iOS 14.5, 2021) |

Srpski ugao: prozori i oznake na jednostavnom srpskom, latinica i ćirilica; pravila prate srpski *Zakon o zaštiti podataka o ličnosti* (2018, po uzoru na GDPR), a Pomoć ih objašnjava na primeru porodice koja deli jedan računar.

Veličina: pravila ulaze u 816, 822, 896 i 897. Ako se pri kodiranju pokaže da prozor za dozvole i dnevnik pristupa traže više nego što ti koraci daju, procena je oko **+1 do +1,5 č-m** u 1.1, odlučuje se pri kodiranju.

## 18. Još primena Mozga (koraci 901 do 918, usvojeno 18. decembra 2026)

Vlasnik je pitao (18. decembar 2026): *„Ako imaš još primena mozga, sada je vreme.”* Predlozi P1 do P18 su prvo dati bez brojeva; vlasnik je istog dana odgovorio **„Sve”**, pa su svi usvojeni kao koraci 901 do 918 (tabela *Koraci* ispod) i upisani u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Svaki predlog prati pravila iz odeljka 17 (lokalno, dozvola za svaku stvar, dnevnik, zaboravi) i moto *„Uči sa tobom, ne umesto tebe.”*

| # | Ideja | Šta radi | Verzija (predlog) | Zašto | Inspirisano |
|---|---|---|---|---|---|
| P1 | **Nastavi moj projekat** | Pamti koji fajlovi, prozori i programi pripadaju projektu i otvara ih zajedno, tamo gde si stao („Nastavi: pesma *Legalize It*”) | 1.1 | Koristi snimke stanja iz 697-699 i graf Mozga; štedi vreme svaki dan | Resume (Apple, Mac OS X 10.7, 2011) |
| P2 | **Pamćenje muzičkog studija** | U Gramofonu/Talasu i mini DAW-u (885-888) pamti tvoje šablone, omiljene semplove, lance efekata i BPM navike; nudi „tvoj uobičajeni lanac za vokal” | 1.1 | Vlasnik pravi muziku; uklapa se u programe Produkcije bez modela | Ableton Live šabloni (2001) |
| P3 | **Mapa veština po programu** | Pokazuje šta već znaš u svakom programu i nudi sledeću funkciju za učenje, uz *Pokaži mi* (818) | 1.1 | Učenje umesto zavisnosti; koristi nivo po predmetu iz 820 | Khan Academy mastery (2010-ih) |
| P4 | **Pamćenje pristupačnosti** | Pamti veličinu slova, kontrast, brzinu govora i veličinu pokazivača koji ti trebaju i primenjuje ih u svakom programu i na svakom Neu na koji pređeš | 1.1 | Nadovezuje se na ACCESS (150-154) i izvoz (896) | Accessibility Wizard (Windows 98, 1998) |
| P5 | **Moje reči: pisanje i prevod** | Pamti tvoje tipfelere, termine i pismo (latinica/ćirilica); Quill i prevodilac koriste tvoje izbore | 1.1 | Prevod i pisanje su bolji sa tvojim rečnikom, bez modela | OmegaT prevodilačka memorija (2002); AutoCorrect (Word 6.0, 1993) |
| P6 | **Kućni papiri i računi** | Prepoznaje račune koji se ponavljaju u skenovima i beleškama (Infostan, EPS, telefon) i podseća pre roka; čita IPS QR kod | 1.1 | Prava svakodnevna pomoć; sve lokalno, bez pristupa banci | Podsetnici za račune (Microsoft Money, 1990-ih); IPS QR kod (Narodna banka Srbije, 2020-ih) |
| P7 | **Porodični kalendar sa slavom i rođendanima** | Jedan porodični kalendar kroz profile (uz pristanak), pravoslavni praznici, slava, imendani, školski raspored | 1.1 | Srpski ugao; koristi profile (895) i CalDAV usklađivanje (823) | Cozi porodični organizator (2005) |
| P8 | **Šta je normalno za moj PC** | Uči uobičajeno vreme pokretanja, temperature i brzinu diska i javlja kad se nešto promeni („disk je sporiji od utorka”) | 1.1 | Uklapa se u Domara i IOSTAT; uopšte nema ličnih podataka | Reliability Monitor (Windows Vista, 2007) |
| P9 | **Čuvar privatnosti** | Prati dnevnik pristupa (odeljak 17) i upozorava kad program pita neobično (mnogo pitanja, noću, posle ažuriranja) | 1.1 | Pravila privatnosti postaju aktivna, ne samo napisana | Little Snitch (macOS, 2003) |
| P10 | **Neo BASIC trener** | Pamti koje komande znaš i objašnjava greške na tvom nivou; nudi sledeću komandu | 1.1 | Ceo Neo BASIC je u 1.0; trener ga pretvara u alat za učenje dece i odraslih | Scratch (MIT, 2007) |
| P11 | **Planer za ispite i učenje** | Iz školskog rasporeda i datuma kontrolnog planira kratka ponavljanja (Leitner, 820) dan po dan | 1.1 | Neo škola i koraci za kameru/obrazovanje (738-747) | Anki (2006) |
| P12 | **Nađi kako pamtim** | Pretraga po kontekstu: „dokument koji sam pisao prošle nedelje dok su bile otvorene slike sa Kopaonika”; slobodne rečenice u 1.2 | 1.1 (graf), 1.2 (slobodan tekst) | Graf već zna kada i sa čim si radio | Lifestreams (Yale, 1996); Spotlight (Mac OS X 10.4, 2005) |
| P13 | **Veze znanja** | Povezuje tvoje beleške sa člancima u Biblioteci znanja (Kiwix, 748-749) i pokazuje „i ti si pisao o ovome” | 1.1 | Oflajn Vikipedija postaje deo tvoje mape | Memex (Vannevar Bush, 1945) |
| P14 | **Jednostavan režim za starije** | Pamti koje korake osoba ponavlja i nudi veliki, miran ekran „mojih 5 stvari”; strpljivo ponavlja uputstva | 1.1 | „OS sa ljudskim licem” i za bake i deke | Assistive Access (Apple, iOS 17, 2023) |
| P15 | **Igre na tvom nivou** | Neo igre i šah pamte tvoj nivo i prilagođavaju težinu, a posle partije pokazuju šta je moglo bolje | 1.2 | Filozofija šahovskog trenera iz odeljka 3, u igri | Dinamička težina (Resident Evil 4, 2005) |
| P16 | **Glasovne beleške u čvorove** | Govoriš, whisper.cpp zapisuje oflajn, Mozak to stavlja na tablu kao belešku sa vezama | 1.2 | Traži sloj govora (668-672) | whisper.cpp (2022) |
| P17 | **Lica i mesta na slikama** | Grupiše slike po mestu (iz EXIF-a, 1.1) i po licu (lokalni model, 1.2), samo posle izričite dozvole, nikad se ne deli | 1.1 mesta, 1.2 lica | Lica su najosetljiviji podaci: samo lokalno, podrazumevano isključeno | People album (Apple Photos, 2016) |
| P18 | **Digitalno nasleđe** | Biraš osobu od poverenja koja može da otvori izvoz tvog Mozga ako ti se nešto desi (zapečaćeno, uz period čekanja) | 1.2 | Tvoje pamćenje ne treba da se izgubi, ni da se otvori bez tvoje volje | Legacy Contact (Apple iOS 15.2, 2021); Inactive Account Manager (Google, 2013) |

Redosled kodiranja: prvo 909 (P9) i 901 (P1), pa 902, 904, 905, 908 (P2, P4, P5, P8); koraci za 1.2 čekaju sloj govora (668-672).

### Koraci

| Korak | Predlog | Verzija | Procena |
|---|---|---|---|
| 901 | P1 | 1.1 | 1,5 č-m |
| 902 | P2 | 1.1 | 1,5 č-m |
| 903 | P3 | 1.1 | 1 č-m |
| 904 | P4 | 1.1 | 1 č-m |
| 905 | P5 | 1.1 | 1,5 č-m |
| 906 | P6 | 1.1 | 2 č-m |
| 907 | P7 | 1.1 | 1,5 č-m |
| 908 | P8 | 1.1 | 1 č-m |
| 909 | P9 | 1.1 | 1 č-m |
| 910 | P10 | 1.1 | 1,5 č-m |
| 911 | P11 | 1.1 | 1 č-m |
| 912 | P12 | 1.1 + 1.2 | 2,5 č-m |
| 913 | P13 | 1.1 | 1 č-m |
| 914 | P14 | 1.1 | 1,5 č-m |
| 915 | P15 | 1.2 | 1,5 č-m |
| 916 | P16 | 1.2 | 1 č-m |
| 917 | P17 | 1.1 + 1.2 | 3 č-m |
| 918 | P18 | 1.2 | 1,5 č-m |

Ukupno **26,5 č-m**: 1.1 = **19,5**, 1.2 = **7**. Svaki korak ima stavku u padajućem meniju i Neo DOS komandu (pravilo DOS / GUI / BASIC) i prati pravila iz odeljka 17. Opisi i „Inspirisano” su u tabeli iznad i u ROADMAP-u.

Koraci (23. decembar 2026): lični adapter za Neo asistenta (ideja za 1.2 u odeljku 16) je korak **1037** u 1.2, [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).

## 19. Rad sa Pitaj Neo i Bibliotekom znanja (usvojeno 23. decembra 2026)

Kako Mozak i Pitaj Neo prvo pretražuju offline Biblioteku znanja, internet nude samo uz dozvolu i pošteno kažu kad je odgovor delimičan ili nesiguran: [BRAIN-ASKNEO.sr.md](BRAIN-ASKNEO.sr.md). Koraci 1159 do 1172, usvojeni 23. decembra 2026, u ROADMAP-1.0.
