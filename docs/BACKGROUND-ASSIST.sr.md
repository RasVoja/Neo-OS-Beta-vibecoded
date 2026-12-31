# Neo u pozadini: lakše za početnika, brže za profesionalca

**USVOJENO, 31. decembar 2026** (vlasnik: *"Usvoji sve, kako je predloženo"*; D1 do D4 kako je preporučeno). Koraci 1714 do 1725 su u ROADMAP-1.0, FEATURES i EASY-EVERY-DAY (tačka 13). English: [BACKGROUND-ASSIST.md](BACKGROUND-ASSIST.md).

Pitanje vlasnika: *kako olakšati obavljanje zadataka, učiniti OS intuitivnijim i lakšim i za početnika i za profesionalca, a bržim i efikasnijim, više "u pozadini" da prati želje korisnika?*

Kratak odgovor: Neo već ima skoro sve delove (Mozak, Zadatak u DreamCatcher-u, traku *Uradi…*, Fokus, Lako svaki dan, Prefs). Ono što nedostaje nije još jedan pomoćnik, nego **jedan sloj u pozadini** koji: (1) pokazuje sve što radi bez pitanja, (2) daje predloge po istim pravilima, (3) radi sa onim što je označeno na ekranu, (4) sam pripremi program i posao dok korisnik miruje. Sve lokalno, bez oblaka i bez AI iz oblaka.

Predlog mota: **"Radi tiho, pita pre, kaže zašto."** / *"Works quietly, asks first, says why."*

## 1. Šta Neo već ima (da ne pravimo duplo)

| Oblast | Koraci | Šta radi | Stanje |
|---|---|---|---|
| Mozak | 816-831, 895-897, 901-918, 1215 | lokalna memorija navika, pravila koja korisnik čita i menja, Šegrt › Kalfa › Majstor | planirano 1.1 (821 Beleške u 1.0) |
| DreamCatcher i Zadatak | 791, 1248 | Zadatak otvara svoje prozore, fajlove i kartice; Parkiraj, Završi | planirano 1.0 |
| Traka *Uradi…* | 792, 817, 1416 | glagol + predmet na SR i EN, plan pre izvršenja, Poništi | prvi delovi kodirani (DO, 22 glagola) |
| Automatizacije | 795, 858, 864, 865, 983, 984, 1141 | *Kad … uradi …*, *Gledaj me*, neo-lux (ARexx model), blokovi | prvi delovi 858, 864, 865 kodirani |
| Fokus i tišina | 1185-1187, 1484, 1486 | lestvica Normalno, Mirno, Fokus, Igra; istorija obaveštenja | planirano 1.0/1.1 |
| Lako svaki dan | 1222-1247, 1484-1493, 1580-1593 | pametni podrazumevani izbori, Stručno, Nastavi, *Šta danas radiš?* | planirano 1.0 |
| Neo Zen | NEO-ZEN | mali alati koji se pale i gase, ništa suvišno | princip |
| Prefs | 699, 789, 1709, 1710 | Podešavanja sa pločicama, pretraga, ↺ Podrazumevano | 699 kodiran |
| Sculpt principi | 779-785 | Mapa sistema, *Daj samo ovo*, budžet po programu | planirano 1.0 |

Zaključak: delovi postoje, ali su **rasuti**. Korisnik danas ne može na jednom mestu da vidi šta Neo radi sam, predlozi dolaze iz pet izvora sa pet pravila, a "pozadina" ne ubrzava ništa (nema pripreme programa ni posla u mirovanju).

## 2. Šta rade drugi sistemi (i šta uzimamo bez oblaka)

| Sistem | Šta je dobro | Šta je loše ili ne uzimamo | Šta Neo uzima |
|---|---|---|---|
| **macOS Shortcuts** (Apple, 2018 iOS, 2021 Mac; u macOS 26 automatizacije po vremenu i fajlovima, akcije uz Apple Intelligence) | galerija gotovih prečica, automatizacija po vremenu, folderu, uređaju | delovi traže Private Cloud Compute ili ChatGPT | galerija **gotovih poslova** na srpskom (1717), samo lokalno |
| **macOS Focus** i Focus filteri (iOS 15, 2021; filteri iOS 16, 2022) | Fokus menja i sadržaj programa (samo poslovna pošta) | dosta skrivenih podešavanja | **Fokus filteri po programu** (1724) |
| **Windows Copilot, Recall, Click to Do** (Copilot+ PC, 2024-2025) | *Click to Do*: radnja nad onim što je na ekranu; obrada na uređaju (NPU) | Recall pravi slike ekrana svakih nekoliko sekundi; privatnost; vezano za nalog i oblak | **Uradi sa ovim** nad označenim (1716), bez slika ekrana; Recall ne uzimamo (912 već traži po sećanju iz grafa, ne iz slika) |
| **Windows SuperFetch / SysMain** (Vista, 2007) i održavanje u mirovanju | programi se brže otvaraju; poslovi kad je PC slobodan | ume da troši disk u pogrešnom trenutku | **Spremno pre klika** (1721) i **Posao dok miruješ** (1722) sa budžetom i trenutnom pauzom |
| **ChromeOS** (Welcome Recap, 2024; tihe A/B nadogradnje) | posle prijave "nastavi gde si stao"; nadogradnja bez čekanja | Gemini i nalog | Neo to već ima: 697, 1233, 1194, 1485; ništa novo |
| **Haiku / BeOS** (upiti kao živi folderi, 1996) i **AmigaOS Commodities / Exchange** (2.0, 1990) | jedan prozor sa svim malim pomoćnicima u pozadini, svaki sa *Uključi/Isključi* | Exchange je bio tehnički i bez objašnjenja | **Pomoćnici u pozadini** (1714): Exchange u Neo izgledu, sa *Šta je danas uradio* |
| **Sculpt OS** (Genode, 2018) | ništa ne radi a da nije na spisku | stručan za početnika | registracija svakog pomoćnika + CI provera (1725) |
| **KDE Activities** (Plasma 4.3, 2009; uprošćene u Plasma 6.5, 2025) | radni kontekst sa svojim fajlovima i nedavnim | malo ko je koristio: posebni radni stolovi su bili teški; KDE ih je u 6.5 pojednostavio | **Zadatak nosi svoje** (1723): nedavno, isečci i kartice po Zadatku, **bez** posebnih radnih stolova |
| **VS Code paleta komandi** (2015), **macOS pretraga menija** (10.5, 2007) | profesionalac ne traži po menijima, kuca | nema | **Komande ovog programa** (1720) |
| **Power Automate** (Microsoft, 2016) i predlozi u Shortcuts | "ovo radiš često, da napravim automatizaciju?" | predlozi u oblaku | **Ovo radiš često** (1718), samo brojanje na računaru |

Izvori (pročitano 31. decembra 2026): [Apple, šta je novo u Shortcuts 26](https://support.apple.com/en-gb/125148), [MacStories o macOS 26](https://www.macstories.net/stories/macos-26-tahoe-the-macstories-review/4), [Microsoft, Click to Do](https://support.microsoft.com/en-us/windows/click-to-do-in-recall-do-more-with-what-s-on-your-screen-967304a8-32d1-4812-a904-fad59b5e6abf), [Tom's Hardware o Recall-u](https://www.tomshardware.com/software/windows/microsoft-launches-recall-to-windows-11-general-availability-click-to-do-and-improved-search-also-coming), [KDE, promene Activities u Plasma 6.5](https://planet.kde.org/david-edmundson-2025-09-19-upcoming-changes-to-activities-in-plasma-6-5/), [Chrome Unboxed o Welcome Recap](https://chromeunboxed.com/welcome-recap-in-chromeos-129-is-a-productivity-game-changer/).

## 3. Pravila sloja "u pozadini" (važe za sve korake ispod)

1. **Samo lokalno.** Nijedan pomoćnik ne šalje podatke van računara; nema AI iz oblaka. Mreža samo za ono što korisnik izričito traži (kursna lista, vreme).
2. **Sve je na spisku.** Svaki pomoćnik u pozadini se upisuje u *Pomoćnike u pozadini* (1714) sa imenom, svrhom i cenom (RAM, CPU, disk). Ako nije na spisku, ne radi.
3. **Svaki predlog kaže zašto.** Uz svaki predlog: *Zašto?*, *Ne više ovo*, *Podesi*.
4. **Pita pre, poništava posle.** Ništa što menja fajlove ne radi bez potvrde prvi put; posle toga sve ide u *Povratak* (1485).
5. **Tišina pobeđuje.** U Fokusu i Igri (1484) nema predloga, priprema programa i posao u mirovanju se pauziraju.
6. **Lako na vrhu, snaga ispod.** Početnik vidi jedan prekidač; profesionalac otvara *Stručno* sa svim pravilima, istim kao u Neo DOS-u i Neo BASIC-u.
7. **Nikad marketing.** Nema predloga za kupovinu, nalog ili program koji korisnik nije tražio (pravilo 12 "Bez mamaca").

## 4. Predloženi koraci 1714 do 1725

Brojevi: 1692-1699 ostavljeni slobodni, 1700-1713 drži nacrt UX pregleda (PR #415). Prvi slobodan je 1714.

| Korak | Šta | Gde (GUI / Neo DOS / Neo BASIC) | Inspired by | Verzija | Procena |
|---|---|---|---|---|---|
| **1714** | **Pomoćnici u pozadini**: jedan prozor sa svim što Neo radi sam (pretraga i indeks, Mozak, rezervna kopija, automatizacije, Fokus sam, priprema programa, nadogradnje); za svakog: prekidač, kad je poslednji put radio, koliko troši i red *Šta je danas uradio* | Prefs › pločica *U pozadini*; Neo meni › *U pozadini*; Traka: tačkica kad nešto radi; `HELPERS` / `POMOĆNICI`; BASIC `HELPERS()` | Commodities Exchange (AmigaOS 2.0, 1990); Sculpt OS (Genode, 2018); Activity Monitor (macOS, 2001) | 1.0 | 1,5 č-m |
| **1715** | **Jedna pravila za predloge**: svi predlozi (Mozak 1215, Fokus sam 1186, automatizacije 795, Dijanini saveti, 1582) idu kroz `neo-hint.library`: najviše 3 dnevno (podrazumevano), *Zašto?*, *Ne više ovo*, *Podesi*, dnevnik predloga | jedan oblak u uglu ili Dijanin balon; Prefs › U pozadini › Predlozi; `HINTS LOG`, `HINTS OFF`; BASIC `HINT` | Siri Suggestions na uređaju (iOS 9, 2015); Clippy kao primer šta ne raditi (Office 97) | 1.0 | 1 č-m |
| **1716** | **Uradi sa ovim**: označiš tekst ili desni klik (ili Win+.) i Neo prepozna vrstu: datum › Rokovnik, telefon › Pričaj/Ljudi, adresa › Mapa (već postoji), iznos › preračun u Digitronu, tekući račun i poziv na broj › uplatnica sa **IPS QR** kodom, e-pošta › Pismo, veza › Putnik, putanja › Ormar; plus *Prevedi* (lokalni LibreTranslate), *Čitaj naglas*, *Ćirilica ⇄ latinica* | kontekstni meni u svakom programu (Neo Kit), Win+.; `DO WITH "<tekst>"`; BASIC `DETECT$()` | Apple Data Detectors (Mac OS 8, 1997); Click to Do (Windows 11, 2025); Plan 9 plumber (1992) | 1.0 osnovno (1,25), 1.1 ostale vrste (0,75) | 2 č-m |
| **1717** | **Gotovi poslovi**: galerija od 20 automatizacija na srpskom, jedan klik *Dodaj*, pre toga plan u rečenicama i *Probaj*; primeri: *Kad ubacim fleš, kopiraj nove slike u Album*, *Petkom u 18 h rezervna kopija*, *Svako jutro: vreme, Rokovnik, vesti*, *Podseti me na EPS i Infostan* (sa 906), *Napravi PDF i pošalji knjigovođi* | Prefs › Automatizacije › Gotovi poslovi; Riznica polica *Poslovi*; `AUTOMATE GALLERY`; recepti su Neo BASIC fajlovi | Shortcuts Gallery (Apple, 2018); IFTTT (2010); ARexx skripte (Amiga, 1987) | 1.0 | 1,5 č-m |
| **1718** | **Ovo radiš često**: kad Mozak izbroji isti niz radnji 3 puta u nedelji (npr. izvoz PDF-a pa slanje istoj osobi), ponudi gotov posao ili prečicu, kroz pravila 1715 | jedan predlog; Mozak › Navike; `BRAIN HABITS` | Power Automate predlozi (Microsoft, 2016); Shortcuts predlozi (iOS 12, 2018) | 1.1 (treba Mozak 816) | 1 č-m |
| **1719** | **Brži put**: posle tri izbora iste stavke mišem iz menija, jednom nedeljno tih savet sa tasterom; nedeljni zbir *Ove nedelje 140 klikova manje*; vezano za Šegrt › Kalfa › Majstor | balon pored menija; Prefs › U pozadini › Saveti; `TIPS`, `KEYS` | KeyCue (Mac, 2000-e); Key Promoter (JetBrains IntelliJ IDEA, 2000-e) | 1.0 | 0,75 č-m |
| **1720** | **Komande ovog programa**: u otvorenom programu Win+Space prvo pokazuje njegove stavke menija (sa putanjom *Datoteka › Izvezi › PDF* i tasterom), pa ostalo; radi i za Linux programe preko globalnog menija (725). Spaja se sa 921 i 1702 | Win+Space, Pomoć › Pretraži menije; `MENU FIND <reč>` | pretraga menija (Mac OS X 10.5, 2007); paleta komandi (VS Code, 2015) | 1.0 | 1 č-m |
| **1721** | **Spremno pre klika**: Neo unapred učita (niski prioritet) programe koje korisnik obično prvo otvara posle prijave ili u to doba dana; budžet 10 % RAM-a, nikad u Igri, isključeno na računarima sa manje od 8 GB | Prefs › U pozadini › Spremno pre klika; `PRELOAD LIST`, `PRELOAD OFF` | SuperFetch (Windows Vista, 2007); preload (Linux, 2005) | 1.0 po spisku iz prošle nedelje (0,5), 1.1 uči Mozak (0,5) | 1 č-m |
| **1722** | **Posao dok miruješ**: indeks, sličice, Crunch, provera rezervne kopije, poslovi Mozga i TRIM rade samo kad PC miruje 3 minuta, na struji i nije Fokus/Igra; prvi taster ih pauzira odmah | Prefs › U pozadini › Kad miruješ; `IDLEJOBS`; sa 835 i 698 | Power Nap (OS X 10.8, 2012); održavanje u mirovanju (Windows Vista, 2007) | 1.0 | 1 č-m |
| **1723** | **Zadatak nosi svoje**: Zadatak (791) pamti svoje nedavne fajlove, isečke, kartice u Putniku, nivo Fokusa i redosled u *Uradi…*; promena Zadatka menja i to; **bez** posebnih radnih stolova | Traka i Win+Tab pokazuju Zadatak; `TASK SWITCH <ime>` | KDE Activities (Plasma 4.3, 2009; lekcija iz Plasma 6.5, 2025) | 1.1 | 1,5 č-m |
| **1724** | **Fokus filteri po programu**: u Fokusu *Posao* Pismo pokazuje samo poslovni nalog, Rokovnik samo poslovni kalendar, Putnik grupu kartica *Posao*; program prijavi filter preko neo-lux | Prefs › Fokus › Šta vidim u Fokusu; `FOCUS FILTER` | Focus filters (Apple, iOS 16, 2022) | 1.1 | 1 č-m |
| **1725** | **Pravilo i provera "u pozadini"**: svaki novi pomoćnik mora da se upiše u 1714 (ime, zašto, cena); CI pada ako nije; budžet brzine (919) meri i cenu pomoćnika; pravilo 13 u Lako svaki dan | CONTRIBUTING, scripts; `HELPERS CHECK` | Sculpt OS (2018); budžet brzine 919 | 1.0 | 0,5 č-m |

**Zbir: 13,75 č-m** (1.0 = 9 č-m: 1714, 1715, 1716 deo, 1717, 1719, 1720, 1721 deo, 1722, 1725; 1.1 = 4,75 č-m: 1716 deo, 1718, 1721 deo, 1723, 1724). Ako se usvoji, sledeći slobodan je 1726.

## 5. Šta krajnji korisnik primeti i šta može da podesi

| Korak | Krajnji korisnik (preporučeno podrazumevano) | Prilagođavanje (Stručno) |
|---|---|---|
| 1714 | jedan prozor "šta Neo radi sam", sve razumljivim rečima | gasi pomoćnika, menja mu vreme i budžet |
| 1715 | najviše 3 predloga dnevno, nikad u Fokusu | 0, 1, 3 ili 10 dnevno; po izvoru; dnevnik |
| 1716 | desni klik zna šta je datum, račun ili adresa | koje vrste prepoznaje, redosled radnji, svoje radnje u Neo BASIC-u |
| 1717 | automatizacija bez programiranja, jedan klik | otvori posao kao blokove ili Neo BASIC i menjaj |
| 1718 | Neo primeti ponavljanje i ponudi pomoć | prag (3 ili 5 puta), isključi po programu |
| 1719 | uči tastere usput, bez nametanja | učestalost, isključi, prikaži sve tastere |
| 1720 | ne traži po menijima, kuca | samo ovaj program ili sve; svoje skraćenice |
| 1721 | programi se otvaraju odmah | budžet RAM-a, svoj spisak, isključi |
| 1722 | PC je spreman, a nikad ne koči dok radiš | koliko minuta mirovanja, i na bateriji |
| 1723 | svaki posao ima svoje nedavno i svoje kartice | šta Zadatak pamti, deljeno ili odvojeno |
| 1724 | u Fokusu se vidi samo posao | filter po programu i po Fokusu |
| 1725 | sistem ostaje brz i pošten | izveštaj `HELPERS CHECK` |

## 6. Srpski ugao

| Korak | Srpski aspekt |
|---|---|
| 1714 | imena pomoćnika na srpskom i bez žargona (*Pretraga*, *Rezervna kopija*, *Priprema programa*) |
| 1716 | srpski formati: datum *31. 12. 2026.*, "sutra u 5", "posle Dnevnika"; telefon +381; tekući račun 3-13-2 i poziv na broj; PIB; **IPS QR** kod NBS za uplatnicu; iznos u dinarima i evrima; ćirilica ⇄ latinica jednim klikom |
| 1717 | gotovi poslovi iz srpskog života: EPS, Infostan, slava (sa 907), školski raspored, porez na imovinu, *Pošalji knjigovođi* |
| 1719 | saveti za srpski raspored tastature (Win+U za Poništi, jer Z i Y menjaju mesta) |
| 1720 | pretraga menija razume srpske padeže i oba pisma (*izvoz*, *izvezi*, *извези*) |
| 1724 | Fokus *Škola* za đake: samo Neo škola i Biblioteka znanja |

## 7. Šta namerno ne uzimamo

- Slike ekrana kao memoriju (Windows Recall): previše rizično, a 912 već traži po sećanju iz grafa.
- AI iz oblaka, nalog, Copilot taster.
- Predloge programa i "preporučeno" u Start meniju.
- Posebne radne stolove po aktivnosti (KDE ih je i sam pojednostavio).
- Mikrofon koji stalno sluša.

## 8. Redosled kodiranja (predlog)

1. 1714 i 1725 zajedno (spisak i pravilo), jer svi ostali koraci se upisuju u njih.
2. 1715 (jedna pravila za predloge), pa 1720 i 1719 (brže za profesionalca, malo koda).
3. 1716 osnovno (datum, iznos, račun i IPS QR, veza, e-pošta), pa 1717.
4. 1722 i 1721 (brzina), posle merenja budžetom 919.
5. U 1.1: 1718, 1723, 1724, 1716 ostatak, 1721 učenje.

## 9. Odluke za vlasnika

| # | Pitanje | Preporuka |
|---|---|---|
| D1 | Usvojiti sve korake 1714-1725 ili samo deo za 1.0? | sve, kako je predloženo (1.0 = 9 č-m) |
| D2 | Koliko predloga dnevno podrazumevano? | 3 dnevno (1 za dečji profil) |
| D3 | *Spremno pre klika* uključeno podrazumevano? | da, sa budžetom 10 % RAM-a, isključeno ispod 8 GB |
| D4 | Ime za 1716: *Uradi sa ovim* ili *Šta s ovim?* | *Uradi sa ovim* (EN *Do with this*), isti glagol kao traka *Uradi…* |
