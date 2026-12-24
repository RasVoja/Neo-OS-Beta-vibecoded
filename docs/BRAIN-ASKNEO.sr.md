# Mozak i Pitaj Neo zajedno: odgovori iz tvog sopstvenog znanja

[English](BRAIN-ASKNEO.md) · **Srpski** · **Usvojeno 23. decembra 2026** (vlasnik: *„Ugradi i zatvori”*). Samo dokumentacija, ništa nije kodirano. Koraci 1159 do 1172 su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (1171 i 1172 i u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)); otvorena pitanja iz odeljka 8 rešena su kako je predloženo.

Vlasnik je tražio (23. decembar 2026): Mozak da sarađuje sa Pitaj Neo, da zajedno pretražuju baze znanja i daju relevantne odgovore; Mozak prati interesovanja korisnika; kad odgovora nema u offline bazi, nude se online rešenja; kad odgovor nije potpun ili Pitaj Neo ili Mozak imaju ograničenje, to pošteno kažu; a Mozak "uči" u saradnji sa korisnikom i sa Pitaj Neo, ako ga to unapređuje.

Predlog mota: **"Ko pita, ne skita. A kad Neo ne zna, kaže da ne zna."** / *"Who asks, won't get lost. And when Neo doesn't know, it says so."*

## 0. Kratak odgovor

| Pitanje | Odgovor | Kada |
|---|---|---|
| Mogu li Mozak i Pitaj Neo da rade zajedno? | **Da.** Mozak zna *tebe* (interesovanja, nivo, pismo, izvore kojima veruješ); Pitaj Neo zna *da čita i piše*. Biblioteka znanja (748, 749, `KNOW`) drži činjenice | 1.1 pretraga, 1.2 odgovori |
| Prvo offline? | **Da, uvek.** Redosled: tvoje beleške › Neo Pomoć › Biblioteka znanja (ZIM). Internet tek kad dozvoliš, za to pitanje | 1.1 i 1.2 |
| Pošteno o prazninama i ograničenjima? | **Da, po pravilu.** Svaki odgovor nosi oznaku: *Potpun*, *Delimičan*, *Nisam siguran* ili *Nije nađeno*, kaže šta fali i zašto (stari paket, mali model, nema izvora) | 1.2 |
| Uči li Mozak iz ovoga? | **Da, samo sliku o tebi**: koje teme te zanimaju, koji odgovori su pomogli, koliko duge voliš, kojim izvorima veruješ. Nikad ne menja model ni kod (BRAIN odeljak 16) | 1.1 i 1.2 |
| Privatnost? | Pravila iz BRAIN odeljka 17 važe bez izmena, plus četiri nova za odgovore (ovde odeljak 4) | sve |

## 1. Ko šta radi

| Deo | Posao | Treba model | Već planirano u |
|---|---|---|---|
| **Mozak** | Zna tvoja interesovanja, nivo po oblasti, pismo (latinica ili ćirilica), omiljenu dužinu, izvore kojima veruješ i ne veruješ, pitanja bez odgovora | Ne | 816-831, 895-897, 901-918 |
| **Biblioteka znanja** | Offline paketi: Vikipedija SR i EN, Vikirečnik, Neo Pomoć i priručnici kao ZIM; pretraga sa `KNOW` (čitač `neo-zim` je kodiran) | Ne | 748 (1.0), 749 (1.1) |
| **Pitaj Neo** | Čita nađene odlomke i piše odgovor na tvom jeziku, sa linkom iza svake tvrdnje | Da, otvoreni offline model | 668-672 (1.2) |
| **Internet** | Mojeek podrazumevano, DuckDuckGo NoAI ili tvoj SearXNG; sa računara izlaze samo reči pretrage | Ne | 671 (1.2) |

Bez modela (1.1, ili kad je Pitaj Neo isključen) isti put i dalje radi kao **pametna pretraga**: rangirani odlomci iz tvojih beležaka, Pomoći i biblioteke, sa isečcima i linkovima, poređani po onome što Mozak zna o tebi. Sa modelom (1.2) Pitaj Neo od odlomaka pravi odgovor.

## 2. Put do odgovora

1. Pitaš (Pomoć › Pitaj Neo, Win+Space, desni klik › *Pitaj Neo o ovome*, Neo DOS `ASK`).
2. Mozak dodaje kontekst **samo ako si dozvolio** (odeljak 17, pravilo 2): "nivo: početnik u elektronici", "pismo: ćirilica", "voli kratke odgovore". Šalje sažetak, nikad tvoju istoriju.
3. Pretraga, redom: **tvoje beleške i DreamCatcher table › Neo Pomoć i priručnici (733-736) › paketi Biblioteke znanja**. Mozak rangira rezultate po tvojim interesovanjima i izvorima kojima veruješ.
4. Pitaj Neo piše odgovor **samo iz nađenih odlomaka** i svaku tvrdnju vezuje za njen odlomak.
5. Neo proverava koliko odlomci pokrivaju pitanje i postavlja **oznaku poštenja** (odeljak 3).
6. Ako je oznaka *Delimičan*, *Nisam siguran* ili *Nije nađeno*, Neo nudi **Potraži na internetu?** i pokazuje tačne reči koje bi otišle (odeljak 4). Ništa ne izlazi bez klika.
7. Možeš da označiš odgovor *Pomoglo* ili *Nije pomoglo*, da ga sačuvaš u DreamCatcher ili da pitaš *Zašto ovaj odgovor?* Mozak pamti samo ono što dozvoliš.

## 3. Pravila poštenja

| Oznaka | Kada | Šta Neo kaže (primer) |
|---|---|---|
| **Potpun** | Svaki deo pitanja pokriva bar jedan nađeni odlomak | "Odgovor iz Vikipedije (srpska, paket iz novembra 2026) i tvoje beleške *Lemljenje*." |
| **Delimičan** | Neki delovi su pokriveni, neki nisu | "Našao sam ko je napravio Galaksiju i kada, ali ne i koliko ih je prodato. Da potražim na internetu?" |
| **Nisam siguran** | Izvori se ne slažu, ili je odlomak slab ili star | "Dva izvora daju različite godine (1983. i 1984.). Pokazujem obe." |
| **Nije nađeno** | Ništa relevantno offline | "Ovo nisam našao u tvojoj offline biblioteci. Neću da nagađam. Da potražim na internetu, ili da dodam paket *WikiMed*?" |

Pravila koja važe za svaki odgovor:

- **Nema izvora, nema tvrdnje.** Pitaj Neo ne odgovara iz sopstvenog pamćenja modela kao da je to činjenica. Ako ga ipak zamoliš da pokuša, odgovor je označen *Iz modela, neprovereno*.
- **Reci ograničenje.** Odgovor navodi ograničenje koje je bitno: datum paketa ("ova biblioteka je iz novembra 2026; za vesti potraži na internetu"), veličinu modela ("mali model može da propusti detalje"), jezik koji fali.
- **Pokaži izvore.** *Zašto ovaj odgovor?* pokazuje korišćene odlomke, istaknute, sa imenom paketa i datumom.
- **Oznake po merenju, ne po "osećaju" modela.** Oznaka dolazi iz pokrivenosti pitanja odlomcima i slaganja izvora, ne iz toga što model kaže "siguran sam". Podešava se u našem testu na srpskom i engleskom (669).

## 4. Privatnost i pristanak

Svih devet pravila iz BRAIN odeljka 17 važe kako su napisana: samo lokalno, dozvola po programu i po stvari (podrazumevano *Ne dozvoli*), odgovori u sažetku, dnevnik pristupa, poništi i zaboravi, šifrovanje tvojom lozinkom, izvoz samo sa lozinkom, oznaka za svaki program, **nikad marketing**. Pitaj Neo je program kao svaki drugi: pita Mozak za tačno određene stvari i vidi se u Podešavanja › Mozak › Ko je pitao i u `BRAIN LOG`.

Nova pravila za odgovore:

| # | Pravilo | U praksi |
|---|---|---|
| A | **Učenje interesovanja je isključeno dok ga ne uključiš** | Obilazak pri prvom pokretanju pita jednom: *Da Mozak uči šta me zanima?* Ne / Da. Menja se u Podešavanja › Mozak |
| B | **Internet samo po pitanju, sa prikazanim rečima** | Dijalog pokazuje pretraživač i tačne reči pretrage, koje možeš da izmeniš: **Potraži jednom / Ne traži**. Nema opcije "uvek" za pitanja; profil može da dozvoli "uvek za ovu temu" samo izborom odraslog u Dečjoj sobi |
| C | **Mozak nikad ne ide na internet** | Odgovori Mozga (interesovanja, nivo) koriste se samo na računaru, za rangiranje i formulaciju. Nikad se ne dodaju u pretragu na internetu. Pravilo 9 iz odeljka 17 zaustavlja svaki pokušaj i upisuje ga u dnevnik |
| D | **Pitanja bez odgovora su tvoja** | Spisak otvorenih pitanja (1165) je čvor Mozga kao svaki drugi: vidljiv, izmenljiv, *Zaboravi ovo* ga briše |

Dečja soba (895): samo paketi izabrani za decu, pretraga na internetu isključena osim ako je odrasli dozvoli za to pitanje, pošten odgovor *"Ovo ne znam. Pitaj roditelja ili učitelja, ili da potražimo zajedno."*

## 5. Predlozi i koraci (usvojeno)

Provereno prema `main` i svim otvorenim pull requestovima 23. decembra 2026: najviši korak u main-u je 1091; otvoreni pull requestovi drže do 1142 (#289, #290, #294, #295 Blueprints 1131 do 1142), a predlog igara #293 prelazi na 1143 do 1158. Zato ovaj predlog uzima **1159 do 1172**.

| # | Ideja | Šta radi | Verzija | Korak | Procena | Inspirisano | Otvoreno pitanje |
|---|---|---|---|---|---|---|---|
| A1 | **Prvo znanje** | Jedna pretraga kroz beleške, Pomoć i biblioteku, rangirana Mozgom; isečci i linkovi; radi bez modela. Proširuje `KNOW` i jedinstvenu pretragu Win+Space (921) | 1.1 | 1159 | 1 č-m | Spotlight (Apple, Mac OS X 10.4, 2005); Kiwix (2007); Encarta (Microsoft, 1993) | Da li beleške uvek idu pre Vikipedije, ili samo kad se dobro poklapaju? |
| A2 | **Odgovor iz izvora** | Pitaj Neo piše odgovor samo iz nađenih odlomaka, link iza svake tvrdnje | 1.2 | 1160 | 1,5 č-m | Retrieval-augmented generation (Lewis i saradnici, Facebook AI, 2020); Perplexica (otvoreni sistem za odgovore, 2024) | Koliko konteksta mali model može da pročita, meriti na B580 i na procesoru |
| A3 | **Poštene oznake i *Zašto ovaj odgovor?*** | Potpun / Delimičan / Nisam siguran / Nije nađeno, šta fali, ograničenje, istaknuti odlomci | 1.2 | 1161 | 1 č-m | Kalibrisani jezik nesigurnosti (IPCC AR5 uputstvo, 2010); Vikipedijin *potreban izvor* (2000-te) | Koliko strogo za *Potpun*? Predlog: pokriven svaki deo pitanja |
| A4 | **Interesovanja iz Mozga** | Čvorovi interesovanja i nivoa po oblasti (uz pravilo A); Pitaj Neo dobija sažetak za rangiranje i objašnjenje na tvom nivou; *Zato što te zanima…* se vidi i može da se isključi | 1.1 | 1162 | 1 č-m | TheBrain (1998); Khan Academy savladavanje (2010-te) | Učiti samo iz pitanja, ili i iz programa koje koristiš (uz dozvolu po programu)? |
| A5 | **Predlozi paketa** | "Često pitaš o medicini. Da dodam paket *WikiMed* (veličina prikazana)?" Nikad ne preuzima sam; paketi i sa USB stika | 1.1 | 1163 | 0,5 č-m | Kiwix katalog biblioteke (OPDS, 2010-te) | Koji paketi idu na ISO, a koji samo za preuzimanje (veličinu izmeriti) |
| A6 | **Internet samo uz dozvolu** | Dijalog iz pravila B, nad korakom 671; Mojeek podrazumevano; odgovor odvaja izvore sa interneta od offline izvora | 1.2 | 1164 | 1 č-m | Little Snitch (macOS, 2003); SearXNG (2021) | Prikazati dijalog i kad je oznaka *Potpun*? Predlog: ne, samo mali link *Potraži i na internetu* |
| A7 | **Pitanja na koja nisam odgovorio** | Spisak *Delimičnih* i *Nenađenih* pitanja; kad se doda paket ili dozvoliš internet, Neo nudi da pokuša ponovo | 1.2 | 1165 | 0,5 č-m | Vikipedija *Tražene stranice* (2000-te) | Čuvati spisak zauvek ili podrazumevano 90 dana? |
| A8 | **Sačuvaj u DreamCatcher** | Odgovor ili rezultat pretrage postaje čvor sa linkovima na članke (uklapa se sa P13, 913) | 1.1 | 1166 | 0,5 č-m | Memex (Vannevar Bush, 1945); Obsidian graf (2020) | nema |
| A9 | **Mozak uči iz saradnje** | *Pomoglo / Nije pomoglo*, omiljena dužina, izvori kojima veruješ i ne veruješ po temi; sve u *Šta znam o tebi* sa *Zaboravi ovo*. Nikad ne menja model ni kod | 1.2 | 1167 | 1 č-m | Pandora palac gore/dole (2005); Anki (2006) | Dva dugmeta posle svakog odgovora, ili samo na zahtev? |
| A10 | **Dečji i školski režim** | Samo dečji paketi, internet isključen, pošteno "pitaj roditelja ili učitelja", prekidač za kontrolni isključuje Pitaj Neo (670) | 1.2 | 1168 | 0,5 č-m | Kolibri (Learning Equality, 2017); Kiwix za škole (2010-te) | Koji dečji paketi na srpskom postoje; proveriti |
| A11 | **Srpska polica znanja** | Srpska Vikipedija, Vikirečnik, Vikizvornik i Vikiknjige u izabranom pismu, Vukov *Srpski rječnik* (1818, javno dobro), Neo Pomoć na srpskom, kao jedna polica | 1.1 | 1169 | 1 č-m | Vikipedija na srpskom (2003); Vuk Karadžić, *Srpski rječnik* (1818) | Projekat Rastko i druge srpske biblioteke: licencu proveriti pre bilo kakve isporuke |
| A12 | **Pitaj na srpskom, traži na svim jezicima** | Pitanje na srpskom pretražuje i engleske pakete; odgovor stiže na srpskom preko lokalnog prevodioca (Argos Translate ili LibreTranslate), označen *prevedeno* | 1.2 | 1170 | 1 č-m | Argos Translate (2020-te); LibreTranslate (2021) | Pokazati originalni engleski odlomak pored prevoda? Predlog: da, jednim klikom |
| A13 | **Tvoji paketi znanja** | Beleške ili folder pretvaraš u ZIM paket za porodicu ili razred (libzim alati); deli se samo uz pristanak kroz BBBS, chat ili Hive | 1.3 | 1171 | 1,5 č-m | openZIM zim-tools (2010-te); Kiwix Hotspot (2010-te) | Potpisivati pakete da razred zna ko ih je napravio? |
| A14 | **Zajednička polica razreda ili porodice** | Nastavnik ili roditelj deli policu paketa i odgovorenih pitanja; primalac vidi izvor i datum; svako zadržava svoj Mozak | 1.3 | 1172 | 1 č-m | Kiwix-serve (2010-te); "sneakernet" biblioteke | Treba profile (1.1) i Hive; kad je Hive spreman? |

Svaki korak: stavka u Pomoći (Pomoć › Pitaj Neo ili Pomoć › Biblioteka znanja), stavka u Podešavanja › Asistent ili Podešavanja › Mozak, komanda u Neo DOS-u i poziv u Neo BASIC-u (pravilo DOS / GUI / BASIC), srpski latinica i ćirilica i engleski od prvog builda.

Neo DOS (predlog): `ASK "pitanje"` (prvo offline), `ASK "pitanje" WEB` (otvara dijalog za pristanak), `ASK WHY` (izvori poslednjeg odgovora), `ASK GAPS` (otvorena pitanja), `KNOW SHELF` (instalirani paketi i datumi), `BRAIN INTERESTS` (šta Mozak misli da te zanima), `BRAIN INTERESTS OFF`.

## 6. Srpski i jugoslovenski ugao

- Srpski prvi: srpska Vikipedija prva na polici, odgovor u pismu koje koristiš, pitanje na srpskom pretražuje i engleske pakete (A12).
- Srpska polica (A11) sa Vukovim rečnikom iz 1818, javnim dobrom, i srpskim školskim pojmovnikom iz 749.
- Moto iz narodnog govora: *"Ko pita, ne skita."* Pošteno *"Ne znam"* je časan odgovor, ne neuspeh.
- Jugoslovenski primeri u Pomoći: "Ko je napravio Galaksiju?" (Voja Antonić, 1983) kao prvo demo pitanje, *Potpun* offline iz srpske Vikipedije.
- Privatnost prati srpski *Zakon o zaštiti podataka o ličnosti* (2018), kao u BRAIN odeljku 17.

## 7. Veličina i gde ide

| Verzija | Koraci | Oko |
|---|---|---|
| 1.1 | 1159, 1162, 1163, 1166, 1169 | 4 č-m |
| 1.2 | 1160, 1161, 1164, 1165, 1167, 1168, 1170 | 6,5 č-m |
| 1.3 | 1171, 1172 | 2,5 č-m |
| **Ukupno** | 14 koraka | **13 č-m** |

1.2 je blizu svoje granice od 250 č-m ([ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)). Svaki 1.2 korak ovde je mali (najviše 1,5 č-m), što pravilo dozvoljava dok je 1.2 ispod granice. Ako ne stane, u 1.3 prvo prelaze 1165, 1167 i 1170 (2,5 č-m).

## 8. Pitanja rešena pri usvajanju (kako je predloženo)

| # | Pitanje | Predlog |
|---|---|---|
| Q1 | Usvojiti svih 14 koraka, ili samo neke? | Sve, u verzijama iznad |
| Q2 | Ako je 1.2 puna, šta prelazi u 1.3? | 1165, 1167, 1170 |
| Q3 | Učenje interesovanja: isključeno dok se ne uključi (pravilo A)? | Da, isključeno, pita se jednom u obilasku |
| Q4 | Sme li Pitaj Neo da odgovori iz modela bez izvora kad ga zamoliš? | Da, ali uvek označeno *Iz modela, neprovereno* |
| Q5 | Koji paketi su na ISO-u podrazumevano? | Neo Pomoć i priručnici, mala srpska i engleska Vikipedija (bez slika); ostalo preuzimanje ili USB. Veličine izmeriti |
| Q6 | Moto *"Ko pita, ne skita. A kad Neo ne zna, kaže da ne zna."* za promociju? | Da, za Pitaj Neo i Biblioteku znanja |

Vidi i: [BRAIN.sr.md](BRAIN.sr.md) (odeljci 16 do 18), [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (668 do 672, 748, 749, 921), [BROWSER.sr.md](BROWSER.sr.md) (pretraživači), [KIDS.sr.md](KIDS.sr.md).
