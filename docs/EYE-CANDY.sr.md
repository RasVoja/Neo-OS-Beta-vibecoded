# Ukrasi za oko: efekti po klasi grafičke karte, uz Neo Zen

*Dodato 2. decembra 2026. Koraci 425 do 428 kodirani 4. decembra 2026 (odeljak 11); ostalo je plan. Koraci 425 do 435 ([lite]). Prioritet: MID. Godine i verzije koje nismo mogli da potvrdimo označene su sa **treba proveriti**.*

[English](EYE-CANDY.md) · **Srpski**

Vlasnik je tražio odmeren skup vizuelnih efekata („eye candy”) za NBPOS, po uzoru na **KDE Plasma** (KWin efekte), **MUI** (Magic User Interface sa Amige i MorphOS-a) i moderne animacije, sa dva cilja koja vuku na različite strane:

1. sačuvati **Neo Zen**, *mirni OS* ([NEO-ZEN.sr.md](NEO-ZEN.sr.md)), i
2. iskoristiti ono što grafička karta stvarno ume.

Odgovor na ovoj strani: **profili** (Isključeno, Mirno, Puno) koje razume svaki računar, **klase grafičke karte** koje određuju šta je moguće, i lista **Po meri** gde korisnik dodaje još neki efekat koji njegova klasa podržava. Sve ovde je **[lite]**: obični x86_64 i ARM računari, bez Neo hardvera.

## Ukratko

| Pitanje | Odgovor |
| --- | --- |
| Koliko profila? | Tri: **Isključeno**, **Mirno** (podrazumevano svuda), **Puno**, plus **Po meri** za dodatne efekte |
| Ko odlučuje šta je moguće? | **Klasa karte** (0 do 3), koju Neo RTG pročita pri paljenju ([GRAPHICS.sr.md](GRAPHICS.sr.md), korak 333) |
| Kako Mirno koristi jaku kartu? | **Kvalitet je besplatan, pokret se bira.** Na jakoj karti Mirno dobija staklo punog kvaliteta, meke senke i visoko osvežavanje, ali ne i više pokreta |
| Može li korisnik da doda još jedan efekat? | Da, u **Po meri**: svaki efekat označen za njegovu klasu, sa cenom na traci **budžeta efekata** |
| Šta ako je karta zauzeta (igra)? | Programi preko celog ekrana zaobilaze efekte; čuvar spušta nivo i kaže to u jednom redu |
| Pristupačnost? | *Manje pokreta* ima prednost nad svakim profilom; uveličavanje i nalaženje pokazivača su uvek dostupni |
| Gde se podešava? | Podešavanja › Ekran › Efekti; Neo DOS `EFFECTS`; `ENVARC:Effects`; **Win+Shift+F12** gasi i pali sve efekte odjednom |

Rečima: tri profila, Isključeno, Mirno i Puno, a Mirno je podrazumevano na svakom računaru. Klasa grafičke karte (0 do 3) određuje šta sme da se uključi. Na jakoj karti Mirno izgleda bogatije (oštrije staklo, mekše senke, više osvežavanje), ali se ne pomera više. Svaki dodatni efekat koji karta podržava može se dodati pojedinačno u Po meri, gde traka budžeta pokazuje cenu. Igre i programi preko celog ekrana preskaču efekte, a ako je karta preopterećena, sistem smanji efekte i kaže to. Manje pokreta pobeđuje svaki profil. Podešavanja › Ekran › Efekti, Neo DOS komanda `EFFECTS` i Win+Shift+F12 da se sve ugasi odjednom.

## 1. Neo Zen pravila za efekte

Sedam pravila koja svaki efekat mora da poštuje. Ona pretvaraju red 1 (*Start za par sekundi*), red 8 (*Detalji su ljubaznost*) i red 9 (*Tiho po osnovi*) Neo Zena u brojke.

| # | Pravilo | U praksi |
| --- | --- | --- |
| Z1 | **Nikad ne čekaj efekat** | Unos radi od prve sličice svake animacije. Animacije u Mirnom traju najviše **200 ms**, u Punom najviše **350 ms** (pregled i kocka stolova najviše 500 ms) |
| Z2 | **Pokret samo tamo gde si ti nešto uradio** | Pomera se samo prozor koji si dirnuo. Nema pokreta u petlji u pozadini, osim ako korisnik ne izabere pokretnu pozadinu |
| Z3 | **Kvalitet je besplatan, pokret se bira** | Oštrije zamućenje, mekše senke i više osvežavanje nikad se ne računaju kao „više efekata”. Dodatni pokret se računa |
| Z4 | **Manje pokreta pobeđuje** | Uz uključeno *manje pokreta* svaki pokret postaje kratko pretapanje (ili ništa), u svakom profilu |
| Z5 | **Ništa se ne menja potajno** | Kad čuvar smanji efekte, jedan red kaže šta i zašto, uz *Poništi* |
| Z6 | **Isključeno znači stvarno isključeno** | Isključeno zaobilazi kompozitor gde može (direktan prikaz): najmanje kašnjenje i najmanja potrošnja |
| Z7 | **Svaki efekat ima ime, cenu i zasluge** | Prikazano u Po meri, u `EFFECTS LIST` i u redu *Inspirisano* na ovoj strani |

Rečima: efekat te nikad ne tera da čekaš; pomera se samo ono što si dirnuo; bolji kvalitet slike ne računa se kao više efekata; manje pokreta ima prednost nad svim; svaka automatska promena se najavi; Isključeno je pravo isključeno; i svaki efekat ima ime, cenu i poreklo.

## 2. Klase grafičkih karata

Neo RTG pri paljenju pročita jedan zapis mogućnosti karte (G1 u [GRAPHICS.sr.md](GRAPHICS.sr.md)) i pusti test crtanja od jedne sekunde. Klasa dolazi iz onoga što karta **ume**, ne iz njenog imena; imena ispod su samo prijateljske oznake. Odgovaraju nivoima Minimum / Optimalno / Maksimum u [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md) (otvoren plan, PR #125).

| Klasa | Prijateljsko ime | Šta je određuje | Tipične karte (primeri, *treba proveriti* za svaku kartu) | Nivo zahteva |
| --- | --- | --- | --- | --- |
| **0** | Bez drajvera | Samo framebuffer iz pokretača (UEFI GOP / VBE); crta procesor. **Današnji ISO je ovde.** | svaka karta pre nego što dobije drajver; vrlo stare karte | Minimum |
| **1** | Integrisana | OpenGL 3.3 ili Vulkan 1.0–1.2, deljena memorija | Intel HD / UHD 620 / Iris Xe, AMD Vega iGPU, Raspberry Pi 5 (Vulkan 1.2 preko Mesa v3dv, *netestirano*); ovde padaju i stare namenske karte samo sa OpenGL 2.1–3.3 (GeForce 6–9, Radeon X1000–HD 5000) | Minimum / Optimalno |
| **2** | Starija namenska | Vulkan 1.1–1.2, sopstvena video memorija 2–8 GB | GeForce GTX 600–1000, Radeon HD 7000 / RX 400–500; jaki novi integrisani čipovi (Radeon 780M, Intel Arc iGPU u Core Ultra) | Optimalno |
| **3** | Moderna namenska | Vulkan 1.3 ili noviji, 8 GB ili više | **Intel Arc B580 (test mašina)**, Arc A serija, GeForce RTX 20 i novije, Radeon RX 6000 i novije | Maksimum |

Rečima: klasa 0 je bez ikakvog grafičkog drajvera, gde procesor sve crta, i tu je današnji ISO. Klasa 1 je integrisana grafika (Intel HD/UHD/Iris Xe, AMD Vega, Raspberry Pi 5, netestirano) i vrlo stare namenske karte. Klasa 2 su starije namenske karte (GTX 600 do 1000, RX 400 do 500) i jaki novi integrisani čipovi. Klasa 3 je moderna namenska karta sa Vulkanom 1.3 ili novijim, kao Arc B580 u test mašini. Klasa se meri, ne pogađa po imenu.

**Po ekranu i po napajanju.** Sa dve karte, svaki ekran dobija klasu karte koja ga pokreće. Na bateriji, ili uz profil ekrana **Efficient** (G5 u [GRAPHICS.sr.md](GRAPHICS.sr.md)), Puno se spušta na Mirno dok se napajanje ne vrati.

## 3. Profili po klasi

| Profil | Klasa 0 | Klasa 1 | Klasa 2 | Klasa 3 |
| --- | --- | --- | --- | --- |
| **Isključeno** | Ravno, bez animacija | Isto, zaobilazi kompozitor | Isto | Isto |
| **Mirno** (podrazumevano) | Procesorski podskup: skupljanje pri zatvaranju, klizanje u Traku, pregled hvatanja uz ivicu, klizanje između stolova, ravna senka od 1 px | + pretapanja, meke senke, providna Traka, pregled prozora, žive sličice na Traci, 60 Hz | + lako zamućenje iza menija i Trake, glatka promena veličine uživo | + zamućenje i senke **punog kvaliteta**, puno osvežavanje ekrana (120 Hz i više), 4K i više ekrana |
| **Puno** | Ne nudi se (Mirno je vrh) | „Puno lako”: + Čarobna lampa, klizanje, providnost pri pomeranju, mreža stolova; bez zamućenja | + puno zamućenje, Alt+Tab okretanje, sve varijante prozora | Sve iz kolone Puno u odeljku 4, uz puno osvežavanje |
| **Po meri** dodaci | Copper naslovne trake, Boing u mirovanju, krugovi pri kliku | + Galaksija CRT, zatamni neaktivne | + želatinasti prozori, kocka stolova, gorenje i raspadanje, pokretna pozadina | Sve, u 4K i 120 Hz |

Rečima: Isključeno je isti ravan, miran sto na svakoj karti. Mirno je podrazumevano: na klasi 0 zadržava samo nekoliko pokreta koje procesor jeftino crta (skupljanje pri zatvaranju, klizanje u Traku, pregled hvatanja, klizanje između stolova); na klasi 1 dodaje pretapanja, meke senke, providnu Traku i pregled prozora; na klasi 2 lako zamućenje i glatku promenu veličine; na klasi 3 isti mirni pokret, ali staklo vrhunskog kvaliteta i puno osvežavanje. Puno se ne nudi na klasi 0, na klasi 1 je laka verzija, a potpuno je na klasama 2 i 3. Po meri dozvoljava dodatke kao Galaksija CRT, želatinasti prozori ili kocka stolova kad ih klasa podržava.

**Prvo paljenje na klasi 3.** Dobrodošlica jednom pokaže jedan tih red: *„Tvoja grafička karta ume profil Puno. Da probaš?”* sa **Probaj** i **Ne, hvala**. Mirno ostaje podrazumevano; ništa se ne menja dok korisnik ne kaže.

## 4. Efekti

Legenda za kolone profila: **M** = u Mirnom, **P** = u Punom, **+** = samo Po meri (dodaješ sam), **D** = pristupačnost, uvek dostupno. *Min. klasa* = najniža klasa na kojoj efekat sme da se uključi. *Cena* na 1920 x 1080, 60 Hz, procena: **niska** ispod 0,5 ms po sličici na klasi 1, **srednja** 0,5–2 ms, **visoka** preko 2 ms (na klasi 3 većina cena je oko pet puta niža).

### 4a. Prozori i pokret

| # | Efekat | Šta radi | Profil | Min. klasa | Cena | Inspirisano |
| --- | --- | --- | --- | --- | --- | --- |
| E1 | **Pretapanje** | Prozori i meniji se pojavljuju i nestaju pretapanjem (120 ms) | M | 1 (0 u Po meri) | niska | KWin Fade (KDE 4.0, 2008); Mac OS X (2001) |
| E2 | **Skupljanje pri zatvaranju** | Zatvoren prozor se skupi i nestane (već kodirano, PR #129) | M | 0 | niska | pravougaonici zumiranja u Finderu (Macintosh, 1984) |
| E3 | **Klizanje u Traku** | Umanjen prozor klizne u svoje dugme na Traci i nazad (već kodirano, koraci 127–130) | M | 0 | niska | animacija umanjivanja u Windows 95 (PC, 1995) |
| E4 | **Čarobna lampa** | Umanjen prozor se uliva u Traku kao duh iz lampe | P | 1 | srednja | Genie efekat (Mac OS X 10.0, 2001); KWin Magic Lamp (KDE 4.x, *treba proveriti*) |
| E5 | **Klizanje, Gnječenje, Skaliranje** | Tri stila otvaranja i zatvaranja; Puno bira jedan, Po meri bira korisnik | P | 1 | niska | KWin Glide, Squash i Scale (KDE 4 / Plasma 5, *godine treba proveriti*) |
| E6 | **Želatinasti prozori** | Prozor koji vučeš se savija kao žele i smiri se | + | 2 | srednja | Compiz (Linux, 2006); KWin Wobbly Windows (KDE 4.0, 2008) |
| E7 | **Puno vučenje** | Prozori se pomeraju sa sadržajem, brzinom osvežavanja ekrana; na sporoj klasi 0 samo okvir dok vučeš | M | 0 | niska | „Prikaži sadržaj prozora pri vučenju” (Windows 95 Plus!, 1995); vučenje okvira na Amiga Workbenchu (1985) |
| E8 | **Providno pri pomeranju** | Prozor koji vučeš postane poluprovidan, da vidiš šta je ispod | P | 1 | niska | KWin Translucency (KDE 4.0, 2008) |
| E9 | **Zatamni neaktivne** | Prozori u kojima ne radiš malo se zatamne | + | 1 | niska | KWin Dim Inactive (KDE 4.x, *treba proveriti*) |
| E10 | **Pregled hvatanja** | Povučeš do ivice, mek okvir pokaže gde će prozor stati | M | 0 | niska | Aero Snap (Windows 7, 2009); KWin quick tiling (KDE 4.4, 2010, *treba proveriti*) |
| E11 | **Promena veličine uživo** | Sadržaj prati ivicu dok menjaš veličinu, bez gumenog okvira (okvir na klasama 0–1) | M | 2 | srednja | promena veličine uživo u BeOS-u (Be Inc., BeOS R3, 1998, *treba proveriti*) |
| E12 | **Gorenje / raspadanje** | Zatvoren prozor izgori ili se raspadne na komade (zabava, i uskršnje jaje) | + | 2 | srednja | vatra u Beryl i Compiz Fusion (Linux, 2007); KWin Fall Apart (KDE 4.x) |

### 4b. Svetlo i staklo

| # | Efekat | Šta radi | Profil | Min. klasa | Cena | Inspirisano |
| --- | --- | --- | --- | --- | --- | --- |
| E13 | **Meke senke** | Meke senke ispod prozora i menija (ravna linija od 1 px na klasi 0) | M | 1 | niska | Aqua (Mac OS X, 2001); AmigaOS 4.1 kompozitovanje (2008, *treba proveriti*) |
| E14 | **Zaobljeni uglovi** | Prati izgled: Neo Silver zaobljava, ICE Look ostaje kvadratan | M | 0 | niska | Aqua (Mac OS X, 2001); Neo Kit K11 ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md)) |
| E15 | **Zamućenje iza** | Mlečno staklo iza menija, Trake i panela; lako na klasi 2, puno na klasi 3 | M (2+) / P | 1 lako, 2 puno | srednja–visoka | Aero Glass (Windows Vista, 2007); KWin Blur (KDE SC 4.4, 2010, *treba proveriti*); Deepin (2015, izgled Frost) |
| E16 | **Kontrast pozadine** | Drži tekst čitljivim na staklu, i sa ćirilicom i tankim fontovima | uz E15 | 1 | niska | KWin Background Contrast (Plasma 5, *treba proveriti*) |
| E17 | **Providna Traka i meniji** | Laka providnost bez zamućenja | M | 1 | niska | providni prozori u AmigaOS 4.1 (2008, *treba proveriti*); Aero (2007) |
| E18 | **MUI pozadine** | Prelivi, šare ili slika po prozoru ili po grupi dugmadi, po izgledu ili po izboru korisnika | M (prati izgled) | 0 | niska | MUI (Stefan Stuntz, Amiga, 1993); MUI 4 slike sa alfa kanalom i prelivi (MorphOS 2.0, 2008, *treba proveriti*) |
| E19 | **Pritisak i sjaj dugmeta** | Dugmad se vidljivo utisnu; podrazumevano dugme blago sija u Punom | M pritisak / P sjaj | 0 | niska | MUI dugmad sa slikom (Amiga, 1993); pulsirajuće podrazumevano dugme u Aqui (Mac OS X, 2001) |
| E20 | **Glatko listanje** | Liste i strane klize uz točkić i tačped, i stanu kad ti staneš | M | 0 | niska | kinetičko listanje u iPhone OS (2007); glatko listanje u KDE (Plasma 5, *treba proveriti*) |

### 4c. Pregled i stolovi

| # | Efekat | Šta radi | Profil | Min. klasa | Cena | Inspirisano |
| --- | --- | --- | --- | --- | --- | --- |
| E21 | **Pregled** (Win+Tab) | Svi prozori jedan pored drugog, kucaj da tražiš; mirna mreža na klasi 0 | M | 1 (0 mirno) | srednja | Exposé (Mac OS X 10.3, 2003); KWin Present Windows (KDE 4.0, 2008); Plasma Overview (5.23, 2021) |
| E22 | **Mreža stolova** | Svi stolovi odjednom, prevuci prozore između njih | P | 1 | srednja | KWin Desktop Grid (KDE 4.0, 2008) |
| E23 | **Klizanje između stolova** | Sto klizne u stranu; vezano za Amiga povlačenje ekrana (korak 128) | M | 0 | niska | KWin Slide (KDE 4.x); AmigaOS ekrani koje povlačiš (Amiga, 1985) |
| E24 | **Kocka stolova** | Stolovi na stranama kocke koju okrećeš | + | 2 | visoka | Compiz kocka (Linux, 2006); KWin Desktop Cube (KDE 4.2, 2009; dodatak za Plasma 6, *treba proveriti*) |
| E25 | **Alt+Tab sa slikama** | Žive sličice u Mirnom; Flip ili Cover u Punom / Po meri | M sličice, P okretanje | 1 sličice, 2 okretanje | srednja | Flip 3D (Windows Vista, 2007); KWin Cover Switch (KDE 4.x) |
| E26 | **Živi pregled na Traci** | Pređeš preko dugmeta na Traci, vidiš prozor | M | 1 | srednja | Aero Peek (Windows 7, 2009); Plasma opisi zadataka |

### 4d. Pokazivač i pristupačnost

| # | Efekat | Šta radi | Profil | Min. klasa | Cena | Inspirisano |
| --- | --- | --- | --- | --- | --- | --- |
| E27 | **Protresi da nađeš** | Protreseš miša, pokazivač se na trenutak poveća | M | 0 | niska | OS X 10.11 (2015); KWin Shake Cursor (Plasma 6.1, 2024, *treba proveriti*) |
| E28 | **Krugovi pri kliku, praćenje miša** | Krugovi na svaki klik, oznaka na pokazivaču; za nastavnike, videe i prezentacije | + | 0 | niska | KWin Mouse Click i Track Mouse (KDE 4.x) |
| E29 | **Uveličavanje** | Uveličaj ekran oko pokazivača | D | 0 | niska–srednja | Zoom u Universal Access (Mac OS X 10.2, 2002, *treba proveriti*); KWin Zoom (KDE 4.0, 2008) |
| E30 | **Noćno svetlo** | Toplije boje uveče, po rasporedu; isključeno dok ga korisnik ne uključi | D (po izboru) | 0 | niska | f.lux (2009); KDE Night Color (Plasma 5.11, 2017) |

### 4e. Ekran, retro i zabava

| # | Efekat | Šta radi | Profil | Min. klasa | Cena | Inspirisano |
| --- | --- | --- | --- | --- | --- | --- |
| E31 | **Pokretna pozadina** | Slika koja se polako pomera ili živi, pauzira kad je prozor preko celog ekrana ili na bateriji | + | 2 | srednja | DreamScene (Windows Vista Ultimate, 2007); Plasma dodaci za pozadinu |
| E32 | **Visoko osvežavanje i VRR** | 120 Hz i više, promenljivo osvežavanje gde karta i monitor dozvoljavaju (kvalitet, ne dodatni pokret) | M na klasi 3 | 2 | nema | Amiga Productivity režim (Commodore, 1990) preko G4 u [GRAPHICS.sr.md](GRAPHICS.sr.md) |
| E33 | **Galaksija CRT** | Linije skeniranja, sjaj fosfora i blaga zakrivljenost, za Neo DOS prozor ili ceo ekran | + | 1 | srednja | **Galaksija** (Voja Antonić, Jugoslavija, 1983); CRT šejderi emulatora (2010-te, *treba proveriti*) |
| E34 | **Copper naslovne trake** | Tanke trake boja preko naslovnih traka, kao Amiga copper liste | + (ili po izgledu) | 0 | niska | Copper koprocesor (Commodore Amiga, 1985) |
| E35 | **Boing u mirovanju** | Mala kockasta lopta (naš crtež) posle minut mira odskače u uglu sa senkom; staje na prvi dodir | + | 0 | niska | Boing Ball demo (Amiga, CES 1984), ime sistema |
| E36 | **Dijana reaguje** | Dijana trepne ili mrdne uhom kad zatvoriš poslednji prozor; nikad ne priča nepitana | + | 0 | niska | suprotno od Clippyja: stanari sa pravilima ([RESIDENTS.sr.md](RESIDENTS.sr.md)) |

Rečima, grupe iznad: **prozori i pokret** (E1 do E12: pretapanje, skupljanje pri zatvaranju, klizanje u Traku, Čarobna lampa, klizanje, želatinasti prozori, puno vučenje, providnost pri pomeranju, zatamni neaktivne, pregled hvatanja, promena veličine uživo, gorenje), **svetlo i staklo** (E13 do E20: senke, zaobljeni uglovi, zamućenje, kontrast pozadine, providna Traka, MUI pozadine, pritisak dugmeta, glatko listanje), **pregled i stolovi** (E21 do E26: pregled sa Win+Tab, mreža stolova, klizanje između stolova, kocka, Alt+Tab sa slikama, pregled na Traci), **pokazivač i pristupačnost** (E27 do E30: protresi da nađeš, krugovi pri kliku, uveličavanje, noćno svetlo) i **ekran, retro i zabava** (E31 do E36: pokretna pozadina, visoko osvežavanje, Galaksija CRT, copper naslovne trake, Boing u mirovanju, Dijana reaguje). Mirno uzima tihe, korisne efekte; Puno dodaje upečatljive; razigrani (želatinasti, kocka, gorenje, CRT) su samo Po meri.

## 5. Po meri: još jedan efekat, uz budžet

Podešavanja › Ekran › Efekti › **Po meri** prikazuje svaki efekat. Oni iznad korisnikove klase su posivljeni uz jednu rečenicu (*„Kocka stolova: treba karta klase 2; ova je klase 1.”*). Svaki prekidač pokazuje cenu, a traka **budžeta efekata** ih sabira, u duhu `AVAIL` i Amiga brojanja CHIP/FAST memorije (korak 386):

```
Efekti: Mirno + 2 dodatna        klasa 2, 1920 x 1080, 60 Hz
Budžet  [##########----------]  48 od 100
  + Želatinasti prozori  srednja  12
  + Galaksija CRT        srednja  10
```

| Budžet | Šta se dešava |
| --- | --- |
| Ispod 80 | U redu |
| 80 do 100 | Žuta traka: *„Blizu granice; igre mogu da izgube sličice.”* |
| Preko 100 | Nije dozvoljeno: prvo isključi nešto drugo |

Rečima: Po meri pokazuje svaki efekat, posivi one koje tvoja karta ne ume i kaže zašto, i sabira cenu na traci budžeta. Ispod 80 je u redu, od 80 do 100 dobijaš žuto upozorenje, a preko 100 se odbija dok nešto drugo ne isključiš.

## 6. Čuvar, igre i napajanje

- **Programi i igre preko celog ekrana** zaobilaze kompozitor (direktan prikaz), pa efekti ne koštaju ništa dok igraš. Inspirisano: KWin unredirect za prozore preko celog ekrana (KDE 4.x, *treba proveriti*), Windows optimizacije za ceo ekran (Windows 10, 2017, *treba proveriti*).
- **Čuvar sličica:** ako sto 2 sekunde ne stiže svoje vreme po sličici, prvo se pauzira najskuplji efekat iz Po meri, pa se Puno spusti na Mirno. Jedan red kaže korisniku: *„Efekti su za sada lakši: grafička karta je zauzeta.”* uz **Poništi**. Pravilo Z5.
- **Baterija i profil Efficient:** Puno se spušta na Mirno, pokretna pozadina pauzira, osvežavanje se ograniči (G5 u [GRAPHICS.sr.md](GRAPHICS.sr.md)).
- **Promena hardvera:** nova karta ponovo pokreće proveru klase i kaže šta se promenilo (isto pravilo kao provera nivoa, [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md) odeljak 5).

## 7. Gde se podešava

| Mesto | Šta |
| --- | --- |
| Podešavanja › Ekran › Efekti | Profil (Isključeno / Mirno / Puno / Po meri), lista Po meri sa trakom budžeta, *manje pokreta*, brzina animacija (0,5x do 2x) |
| Neo DOS | `EFFECTS` (profil, klasa, budžet), `EFFECTS CALM`, `EFFECTS ADD WOBBLY`, `EFFECTS REMOVE CUBE`, `EFFECTS LIST` |
| `ENVARC:Effects` | Običan tekst, verzije se čuvaju kao za svako podešavanje ([ADVANCED.sr.md](ADVANCED.sr.md), X17) |
| Tasteri | **Win+Shift+F12**: svi efekti isključeni i nazad uključeni odjednom; **Win+Tab**: pregled; **Ctrl+Win+Levo/Desno**: klizanje između stolova |
| Shift pri paljenju | Jedna sesija bez efekata (uz zaobilaženje nivoa, [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md)) |

Inspirisano (prekidač): KWin Alt+Shift+F12 za pauziranje kompozitovanja (KDE 4.0, 2008).

## 8. Srpski i jugoslovenski ugao

| Ideja | Šta dodaje |
| --- | --- |
| **Galaksija CRT (E33)** | Izgled jugoslovenskog računara „uradi sam” iz 1983. (Voja Antonić, objavljen u *Računari u vašoj kući*), naš šejder, bez originalnih materijala. Uklapa se u izgled [Jugonostalgija](YUGONOSTALGIA.sr.md) (J3, korak 581, nizak prioritet) |
| **Šare pirotskog ćilima** u MUI pozadinama (E18) | Geometrijski motivi pirotskog ćilima (tradicionalno tkanje, jugoistok Srbije) kao izborne šare za pozadine prozora i grupa, nacrtane za Neo |
| **TIM-011 zelena** | Zelena jednobojna varijanta CRT efekta, po školskom računaru TIM-011 (Institut Mihajlo Pupin, 1987, *detalje treba proveriti*) |
| **Ćirilica se testira ravnopravno** | Zamućenje, kontrast (E16) i svaka animacija proveravaju se sa ćiriličnim i latiničnim tekstom jedan pored drugog: *jednakost pisama* |
| **Srpska imena u Podešavanjima** | Isključeno · Mirno · Puno · Po meri; poruke komande `EFFECTS` dvojezične, kao ostatak Neo DOS-a |

Rečima: Galaksija CRT efekat po jugoslovenskom kućnom računaru iz 1983, izborne šare pirotskog ćilima kao pozadine, zelena TIM-011 varijanta, svaki efekat proveren i sa ćirilicom i sa latinicom, i srpska imena profila (Isključeno, Mirno, Puno, Po meri).

## 9. Koraci kodiranja i procena

Posle koraka 424 (412–418 Osternostalgie, PR #133; 419–424 SysInfo/BENCH, PR #139). Procene u čovek-mesecima (č-m), **još nisu u ukupnih 5 350**.

| Korak | Posao | č-m |
| --- | --- | --- |
| 425 | Mašina za efekte u kompozitoru: vremenske linije, krive ubrzanja, granice 200/350 ms, *manje pokreta*, cena po efektu | 1,5 |
| 426 | Profili Isključeno / Mirno / Puno / Po meri; `ENVARC:Effects`; `EFFECTS` u Neo DOS-u; Podešavanja › Ekran › Efekti; Win+Shift+F12 | 0,5 |
| 427 | Klasa karte 0–3 iz zapisa karte (korak 333) i provere nivoa (koraci 404, 407); klasa po ekranu; ograničenje na bateriji | 0,3 |
| 428 | Procesorski podskup klase 0 (E2, E3, E7, E10, E14, E18–E20, E23, E27), radi na današnjem framebufferu | 0,4 |
| 429 | Grupa prozori: E1, E4, E5, E6, E8, E9, E11, E12 | 1,0 |
| 430 | Svetlo i staklo: E13, E15 (dual Kawase zamućenje), E16, E17; provera čitljivosti ćirilice | 1,0 |
| 431 | Pregled i stolovi: E21, E22, E24, E25, E26 | 1,2 |
| 432 | Pokazivač i pristupačnost: E28, E29, E30 | 0,3 |
| 433 | Retro i zabava: E31, E33 (sa TIM-011 varijantom), E34, E35, E36; šare pirotskog ćilima | 0,6 |
| 434 | Čuvar, zaobilaženje za ceo ekran, traka budžeta, red „probaj Puno” na klasi 3 | 0,5 |
| 435 | Strane pomoći SR+EN, unosi u *Ako dolaziš sa KDE / Windowsa / macOS-a*, HTML demo `neo-efekti.html` (EN `neo-effects.html`) i video, renderuju se na sledećem milestone-u, ne sada | 0,4 |
| | **Ukupno** | **≈ 7,7** |

**Demoi kasnije (vlasnik, 3. decembar 2026):** HTML demoi (`neo-efekti.html`, EN `neo-effects.html`) i video rade se kasnije, na milestone-u, ne uz ovaj plan. Koraci su u dogovorenom redu u [PROGRESS.md](PROGRESS.md) kao stavka 9.

**Redosled:** 425–428 mogu da počnu pre bilo kog GPU drajvera, jer podskup klase 0 radi na današnjem framebufferu (skupljanje pri zatvaranju i klizanje u Traku već postoje). Koraci 429–434 čekaju Neo RTG na grafičkoj karti (koraci 333 i dalje). Cela grupa je MID prioritet: posle ISO popravki, ćirilične tastature, točkića miša, promene veličine prozora i ICE Look-a.

Rečima: jedanaest koraka, od 425 do 435, oko 7,7 čovek-meseci. Mašina, profili, provera klase i podskup koji crta procesor (425 do 428) mogu da se grade već sada na današnjem framebufferu; GPU efekti (429 do 434) čekaju Neo RTG; strane pomoći, demo i video dolaze poslednji, renderuju se samo na milestone-u.

## 10. Koje klase prve (odlučeno)

**Vlasnik je odlučio 2. decembra 2026:** prve idu **klasa 3** (test mašina sa Arc B580, gde se vidi ceo raspon) i **klasa 0** (ono na čemu danas radi svaki ISO), zatim klasa 1 (većina laptopova), pa klasa 2.

## 11. Kodirano (4. decembar 2026): koraci 425 do 428

| Korak | Urađeno sada |
| --- | --- |
| 425 | Motor efekata na radnoj površini (`user/display/src/fx.rs`): svaka animacija ide po satu sa krivom koja usporava na kraju, najviše 200 ms u Mirnom i 350 ms u Punom, uz izabranu brzinu; Isključeno i *manje pokreta* je čine trenutnom. Klizanje u Traku (E3) i skupljanje pri zatvaranju (E2) ga koriste |
| 426 | Profili Isključeno / Mirno / Puno / Po meri. `EFFECTS`, `EFFECTS OFF`, `CALM`, `FULL`, `CUSTOM`, `REDUCED ON/OFF`, `SPEED 0.5` do `2`, `LIST` u Neo DOS-u (i `EFEKTI`); čuva se kao `ENVARC:effects` (`SETENV SAVE effects calm reduced speed=1.5`). **Win+Shift+F12** isključuje sve efekte i vraća ih; Izgled › *Efekti: isključi / uključi* u traci menija radi isto, a Dijana kaže šta je bilo |
| 427 | Grafička klasa: **0** na svakom računaru dok Neo RTG nema drajver za karticu; `EFFECTS` imenuje karticu iz PCI (proizvođač i id). Puno izabrano na klasi 0 se pamti, a crta se Mirno dok ne dođe drajver |
| 428 | Podskup klase 0: skupljanje pri zatvaranju (E2), klizanje u Traku (E3), pomeranje sa sadržajem (E7), i dva nova: **pregled hvatanja** (E10: prevuci naslov na levu ili desnu ivicu za tu polovinu, na vrh za celu radnu površinu; mek dvostruki okvir pokazuje gde će sleteti; hvata i kad su efekti isključeni, bez okvira) i **protresi da nađeš** (E27: protresi miš levo-desno, pokazivač naraste tri puta na sekundu) |

Isto kao lista: motor sa ublaženim vremenom i Zen granicama; četiri profila sa `EFFECTS`, ENVARC:, Win+Shift+F12 i menijem Izgled; klasa 0 sa imenom kartice; pregled hvatanja i protresanje uz tri efekta koja su već postojala. U podskupu klase 0 još dolaze: zaobljeni uglovi (E14), MUI pozadine (E18), pritisak dugmeta (E19), glatko pomeranje (E20), klizanje između radnih površina (E23). Koraci 429 do 434 čekaju GPU drajver (Neo RTG, koraci 333 i dalje); demo i video dolaze na milestone-u (korak 435).

## Povezane strane

[NEO-ZEN.sr.md](NEO-ZEN.sr.md) · [GRAPHICS.sr.md](GRAPHICS.sr.md) · [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) · [THEMES.sr.md](THEMES.sr.md) · [MORPHOS.sr.md](MORPHOS.sr.md) · [AMIGA.sr.md](AMIGA.sr.md) · [FEATURES.sr.md](FEATURES.sr.md)
