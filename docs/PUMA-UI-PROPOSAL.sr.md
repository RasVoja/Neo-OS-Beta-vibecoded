# Jednostavni, brzi programi na Puma Phone način: šta Neo može da uzme

[English](PUMA-UI-PROPOSAL.md) · **Srpski** · Predlog od 23. decembra 2026, **usvojen istog dana** (*„Ugradi u 1.0"*): koraci **991 do 1000** u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Samo dokumentacija, još ništa nije kodirano

Vlasnik je pitao (23. decembar 2026): *„Kod Puma Phonea mi se dopada UI i aplikacije kao i settings dostupni ispod. Da li je moguće težiti ovako jednostavnim a efikasnim aplikacijama i u osnovnom, a posebno u 2.5D i 3D Neou?"*

**Kratak odgovor: da.** Većina ideja sa Puma Phonea se već slaže sa Neo Zen principom, Prefs čvorištima (789), pravilom menija (790) i pravilom *prvo uvećaj program, pa tek onda dodaj novi*. Nedostaju četiri stvari i one su predložene ispod: brzi panel koji se povlači odozgo, stalan ugao za podešavanja u svakom programu, tri početne strane sa stranom Omiljeno u sredini i raspored „jedan posao po ekranu". U 2.5D i 3D jednostavan izgled nije trošak nego ušteda: manje, većih i ravnih objekata je najjeftinije za crtanje u svakoj GPU klasi.

## Ukratko

| Pitanje | Odgovor |
|---|---|
| Može li Neo biti ovako jednostavan? | Da; otprilike pola je već u planu (789, 790, 579, Neo Zen, dečji profil) |
| Šta je novo? | 10 predloženih stavki P1-P10, ukupno oko **10 č-m** (1.0: 1,5 č-m, 1.1: 6,25 č-m, 1.2: 2 č-m) |
| 2.5D i 3D? | Tri početne strane postaju tri zida Sobe (798) i vrteška od tri panela u Prostoru (800); Soba radi i na klasi 0 |
| Šta ne uzimamo? | Brend, video pume, kašnjenje otpornog ekrana, dugmad bez natpisa, galeriju bez sličica |

---

## 1. Šta smo mogli, a šta nismo mogli da proverimo

| Izvor | Šta je | Šta smo dobili | Provereno? |
|---|---|---|---|
| [YouTube sa1m9dDWF2M](https://www.youtube.com/watch?v=sa1m9dDWF2M) | IntoMobile, *„Sagem PUMA Phone and the witty UI"*, prvi utisci sa MWC 2010, 4:44 | Naslov, opis i ceo automatski engleski transkript; jedan kadar na 0:14 (strana Omiljeno sa nekoliko velikih ikona) | **Da** (transkript je mašinski, imena pogrešno čuta: „Seam" = Sagem) |
| [YouTube -WelKulkaEA](https://www.youtube.com/watch?v=-WelKulkaEA) | *„Sagem Puma Phone Commercial"*, 1:44, kanal „The Phone Commercials Classic" | Nema opisa; transkript je samo muzika. Pogledana tri kadra: 0:20 kompas, 0:40 crveni ekran *„Look on the bright side"* sa ikonom sunca i oblaka, 1:02 crveni ekran *„Wait till you see this…"*; statusna linija „P-CELL · vreme · FULL" | **Delimično**: samo 3 kadra, ne cela reklama kadar po kadar |
| [Engadget recenzija, 17. okt 2010](https://www.engadget.com/2010/10/17/puma-phone-review/) | Puna recenzija | Tri strane Sport / Omiljeno / Lifestyle, prevlačenje levo-desno; povlačenje odozgo za statusni jezičak (režim leta, Bluetooth, alarm, muzika, tiho); **podešavanja povlačenjem nagore iz donjeg desnog ugla**; reči za bateriju Full / Happy / Hungry / Feeding; video pume „Dylan" u mirovanju; spisak programa; kritike | **Da** (pročitano) |
| [TechRadar prvi utisci, 2010](https://techradar.com/news/phone-and-communications/mobile-phones/hands-on-sagem-puma-phone-review-682585) | Prvi utisci | Srednja strana = tvoje prečice, leva = sport, desna = multimedija i pregledač; **mali trougao u donjem desnom uglu otvara kontekstni meni**; povlačenje odozgo za kartu, muziku, Bluetooth; „prilično glatko", malo kašnjenje zbog otpornog ekrana | **Da** (pročitano) |
| [GSMArena](https://www.gsmarena.com/sagem_puma_phone-reviews-3140p2.php) | Mišljenja korisnika + specifikacija | 2,8" 240x320, 880 mAh, feature phone; žalbe na zamrzavanje i crno-crvenu pozadinu | **Da**, ali bez detalja o UI-ju |
| Zvanično Sagem uputstvo | — | Nismo ga našli na mreži u obliku koji možemo da otvorimo | **Ne** |
| Tačan broj programa | — | Nigde nije naveden; prebrojano iz Engadgeta: ~6 sport + ~12 lifestyle + Puma World | **Procena** |

Sam telefon: Sagem Wireless sa Pumom, Sagemov zatvoreni sistem na ARM-u, 2,8" QVGA otporni ekran na dodir, solarna ćelija na poleđini, u Evropi od proleća 2010 (video, 3:07-3:51).

---

## 2. Principi korisničkog interfejsa

| # | Princip | Šta Puma Phone radi | Izvor |
|---|---|---|---|
| U1 | **Tri početne strane, Omiljeno u sredini** | Po uključenju si na Omiljenom; levo prevuci za Sport, desno za Lifestyle | Video 0:09-0:45; Engadget; TechRadar |
| U2 | **Malo programa, velike ikone** | Nekoliko velikih ikona po strani; ukupno oko 18-20 programa, svaki za jedan posao | Kadar 0:14; spisak iz Engadgeta (procena) |
| U3 | **Brzi prekidači odozgo** | Statusni jezičak: režim leta, Bluetooth, alarm, muzika, tiho | Engadget; TechRadar |
| U4 | **Podešavanja uvek u istom uglu** | Povlačenje nagore iz donjeg desnog ugla (mali trougao) za podešavanja ili kontekstni meni ekrana na kom si | Engadget; TechRadar |
| U5 | **Jedan posao po ekranu, krupne reči** | Crvene kartice preko celog ekrana sa jednom rečenicom i jednom ikonom | Reklama, kadrovi 0:40, 1:02 |
| U6 | **Analogni instrumenti** | Štoperica, kompas, pedometar sa teškim „analognim" izgledom i velikim dugmadima | Video 0:53-1:26; reklama 0:20 |
| U7 | **Karakter i humor** | Baterija kaže Full / Happy / Hungry / Feeding; „skreč" muzike kao DJ; mačka u mirovanju; „Look on the bright side" | Engadget; video 1:59; reklama 0:40 |
| U8 | **Energija uvek vidljiva** | Program solarni merač, „P-CELL" u statusnoj liniji | Video 0:17-0:35; reklama; Engadget |
| U9 | **Jezik piktograma** | Piktogrami brenda dodaju se porukama da prenesu osećaj | Video 2:41-2:50 |
| U10 | **Hardverski Početak i Nazad** | Taster Početak, taster Kraj je i Nazad | Engadget |
| — | **Pouke (šta nije valjalo)** | Kašnjenje otpornog ekrana, dugmad bez natpisa, galerija bez sličica, muzika staje na poruku, pregledač pada, nema reseta | Engadget; TechRadar; GSMArena |

---

## 3. Šta Neo već ima i šta bi ga dodalo

**Usvojeno 23. decembra 2026:** P3 = 991, P4 = 992, P1 = 993, P2 = 994, P5 = 995, P6 = 996, P7 = 997, P10 = 998 (sve 1.0), P8 = 999 (1.1, uz Sobu 798), P9 = 1000 (1.2, uz Prostor 800); reči raspoloženja idu u 579 (1.0). Verzije u tabeli ispod su prvi predlog; odlukom vlasnika sve što može ide u 1.0. P8 i P9 ne mogu pre režima stola u kom žive.

| # | U Neou danas | Ocena | Šta bi ga dodalo | Verzija, procena |
|---|---|---|---|---|
| U1 | Više radnih stolova sa klizanjem između njih (E23, kodirano na klasi 0); nema podešavanja „početnih strana" | **Delimično** | **P1 Tri strane**: gotov raspored stolova *Rad · Omiljeno · Zabava*, Omiljeno u sredini, Win+Levo/Desno i prevlačenje sa tri prsta (693) prelaze između njih; dečji profil ga koristi podrazumevano | 1.1, 1 č-m |
| U2 | Pravilo *prvo uvećaj program*; dečji profil sa manje programa ([KIDS.sr.md](KIDS.sr.md)); Prefs početak sa 8 pločica (789) | **Uglavnom da** | **P2 Strana Omiljeno**: najviše 8 velikih pločica programa (lica Pločica, [WIDGETS.sr.md](WIDGETS.sr.md)), bez fascikli, uređuje se prevlačenjem | 1.1, 0,5 č-m |
| U3 | Na Traci: jezik, dugme izgleda, sat, temperatura; Kontrolna tabla Win+Shift+Esc (782) je za procese, ne za prekidače | **Ne** | **P3 Brzi panel**: klik na novo malo dugme pored sata na Traci (klik na sat i dalje pokazuje datum), Win+A ili povlačenje sa gornje ivice na dodir otvara jedan panel: Wi-Fi, Bluetooth, zvuk/tiho, Ne uznemiravaj, izgled, jezik, efekti (Win+E), red za energiju (579) | **1.0**, 1 č-m |
| U4 | Pravilo menija: „Podešavanja…" vodi u pravo čvorište (790) | **Pola** (postoji, ali ne uvek na istom mestu) | **P4 Ugao za podešavanja**: svaki Neo Kit prozor ima mali jezičak sa zupčanikom u donjem desnom uglu i Win+, (zarez; isti taster na US i srpskom rasporedu, nije Z/Y); otvara podešavanja tog programa **na licu mesta** (*Još…* iz 789), ne u novom prozoru | **1.0**, 0,5 č-m (uz 790) |
| U5 | Neo Zen princip (jedna stvar odjednom, tiho); Lak režim i Lak raspored u specifikaciji | **Delimično** | **P5 Raspored „Jedan posao"** u Neo Kit-u: jedan krupan naslov, jedno glavno dugme, krupna slova; koriste ga čarobnjaci (852), strana Energija, prvi start (899) i deca | 1.1, 1,5 č-m |
| U6 | Pločice Sat, Merač i Kalkulator; skinovi muzičkog vidžeta (Deck, Pocket) | **Delimično** | **P6 Analogni elementi** u Neo Kit-u: brojčanik, kazaljka, VU metar, preklopni brojač; koriste ih Sat (štoperica, tajmer), Merač, Gramofon, strana Energija | 1.1, 1 č-m |
| U7 | Dijana reaguje, saveti i laku noć; slogan dana (576); humor fajl (694) | **Da** | Nema novog koraka. Dodati u 579: energija i baterija **rečima raspoloženja** (*Pun, Srećan, Gladan, Jede*), sa izborom običnog % | u 579, +0,25 č-m |
| U8 | Strana Energija u Meraču (579, u planu, nadahnuta baš ovim telefonom) | **U planu** | Nema novog koraka. Dodati u 579: jedan red za energiju u Brzom panelu (P3) | u 579 |
| U9 | Emodžiji samo kroz fontove; nema sopstvenih piktograma | **Ne** | **P7 Neo piktogrami**: naš nacrtan set (FONTS:, imena SR i EN) za Pričaj, Pismo, Beleške i Neo BASIC | 1.2, 1,5 č-m |
| U10 | Win taster otvara Neo meni, Esc zatvara, F1 pomoć | **Da** | Nema šta da se doda | — |
| Pouke | Neo Kit već daje natpis svakom elementu (AT-SPI2) | — | Zadržati: svaka ikona ima natpis pri prelazu mišem, sličice u NeoPhoto-u, muzika nikad ne staje bez znaka | — |

Takođe predloženo, da se izgled vidi kao celina:

| P | Šta | Verzija, procena |
|---|---|---|
| **P8 Soba: tri zida** | U 2.5D Sobi (798): levi zid = polica Rad, sto = Omiljeno, desni zid = kutak Zabava; isti tasteri okreću kameru za 90°; Brzi panel = prekidač za svetlo i radio na zidu | 1.1, 1 č-m (uz 798) |
| **P9 Prostor: vrteška** | U 3D Prostoru (800): tri strane kao tri velika panela na vrtešci; prozor u kom radiš ostaje ravan i oštar | 1.2, 0,5 č-m (uz 800) |
| **P10 Izgled „Starke"** | Naš sportski izgled: jedna jaka boja (crvena, plava ili zelena po izboru) na beloj ili crnoj, podebljana slova bez serifa, ravne kartice, bez stakla; **bez Puma imena, logotipa i piktograma** | 1.1, 1 č-m |

**Ukupno:** 1.0 = P3 + P4 = **1,5 č-m**; 1.1 = P1, P2, P5, P6, P8, P10 + dodatak 579 = **6,25 č-m**; 1.2 = P7, P9 = **2 č-m**; oko **10 č-m**. Ako se usvoji, tabela veličina u ROADMAP-1.0 i spisak planiranih updatea dobijaju ove brojeve.

---

## 4. Isti izgled u 2.5D i 3D, i koliko košta

| Element | Ravno 2D | Soba 2.5D (798) | Prostor 3D (800) |
|---|---|---|---|
| Tri strane (P1) | Tri stola, klizanje | Tri zida jedne sobe, okret za 90° | Tri panela na vrtešci |
| Omiljeno (P2) | 8 velikih pločica | 8 predmeta na stolu (ploča, sveska, ram…) | 8 predmeta koji lebde ispred tebe |
| Brzi panel (P3) | Panel odozgo | Prekidač za svetlo + radio na zidu | Mali prsten oko ruke ili pokazivača |
| Ugao za podešavanja (P4) | Jezičak sa zupčanikom, otvara na licu mesta | Predmet se okrene, podešavanja su mu na poleđini | Isto kao Soba |
| Jedan posao (P5) | Velika kartica | Predmet izađe napred, soba se zatamni | Isto, ostalo se zamuti (klasa 2+) |

| GPU klasa | Ravno 2D, Puma jednostavno | Soba 2.5D | Prostor 3D |
|---|---|---|---|
| **0** (bez drajvera, CPU, današnji ISO) | Da, jeftinije od Platinum-a: ravna boja, bez senki | **Da, 60 fps** sa atlasom sprajtova i crtanjem samo promenjenih delova; okret za 90° koristi 4 unapred nacrtana ugla i pretapanje od 0,3 s umesto pravog okreta | Jednostavno samo na jakom CPU-u (Threadripper ~30-60 fps, procena); ne na slabim PC-jevima |
| **1** (integrisana: UHD 630, Vega, Pi 5 netestirano) | Da, sa Mirnim pretapanjima | Da, glatko, pravi okret | Da, jednostavno, 1080p |
| **2** (starije zasebne kartice) | Da, blago zamućenje u Brzom panelu | Da, meke senke | Da, meke senke i zamućenje dubine |
| **3** (klasa Arc B580) | Da, sve | Trivijalno, 4K | 4K 120 Hz, VR kroz OpenXR (663) |

**Zašto je jednostavno jeftino:** Puma stil ima velike ravne površine, jednu boju i malo predmeta. Baš to putanja klase 0 crta najbrže (popunjavanje i kopiranje, bez zamućenja, bez slojeva providnosti). Soba Omiljeno sa 8 predmeta umesto punog stola ikona traži manje sprajtova i manje sortiranja po dubini. Zato je najjednostavniji izgled i onaj koji radi svuda, a bogatije klase dodaju samo svetlo, ne nova pravila.

---

## 5. Srpski ugao

| # | Srpski / jugoslovenski ugao |
|---|---|
| P1 Tri strane | Imena strana *Rad · Omiljeno · Zabava* (ćirilicom *Рад · Омиљено · Забава*); podešavanje „Kao kod kuće" stavlja TV program, vreme za tvoj grad i kurs dinara na Omiljeno |
| P2 Omiljeno | Podrazumevanih 8 za Srbiju: Pismo, Putnik, Gramofon, NeoPhoto, Kalendar, Beleške, Biblioteka znanja, Neo DOS |
| P3 Brzi panel | Prekidač **ćirilica / latinica** jednim dodirom u panelu, pored jezika |
| P4 Ugao za podešavanja | Natpis kaže *Podešavanja ovog programa*; Win+, je na istom tasteru i na srpskom rasporedu |
| P5 Jedan posao | Tekstovi krupnim slovima na jednostavnom srpskom za bake i deke (set „Za baku i deku") |
| P6 Analogni elementi | Lice štoperice po starim jugoslovenskim školskim štopericama i VU metar po kućnim hi-fi dekovima iz osamdesetih (naši crteži) |
| U7 Reči raspoloženja | *Pun, Srećan, Gladan, Jede* na srpskom, i Dijanina rečenica: *„Gladna sam, daj mi struje"* |
| P7 Piktogrami | Crtani u duhu jugoslovenskih saobraćajnih znakova i bukvara, naši crteži, sa znakom „kafa?" i „idemo na pljeskavicu" |
| P8 Soba | Tri zida se uklapaju u temu „Soba iz '85": polica sa Galaksijom, sto sa Dijanom, kutak sa kasetofonom |
| P9 Prostor | Vrteška se okreće kao prsten restorana na Avalskom tornju (polako, mirno) |
| P10 Starke | „Starke" je srpski žargon za patike; setovi boja nazvani po bojama jugoslovenske sportske opreme, bez imena klubova i brendova |

---

## 6. Nadahnuto (Inspired by)

- Puma Phone UI (Sagem Wireless i Puma, Sagemov zatvoreni sistem na ARM-u, 2010): tri strane, statusni jezičak odozgo, ugao za podešavanja, reči raspoloženja, solarni merač.
- Android traka obaveštenja i brza podešavanja (Google, Android 1.0, 2008; brzi prekidači Android 4.2, 2012).
- Windows Phone 7 „Metro" krupna slova i ekrani sa jednim poslom (Microsoft, Windows Phone, 2010).
- AmigaOS Prefs fioka (Commodore, Amiga, 1985) i MUI podešavanja (Stefan Stuntz, Amiga, 1993), već iza 789.
- Magic Cap sobe (General Magic, 1994), već iza Sobe (798).
- Upozorenje iz istorije: Microsoft Bob (Microsoft, Windows 3.1/95, 1995): karakter nikad ne sme da smeta poslu.

## 7. Odluke za vlasnika

| # | Pitanje | Predlog |
|---|---|---|
| D1 | Uzeti P3 Brzi panel i P4 Ugao za podešavanja u 1.0? | Da, oba su mala (1,5 č-m) i pomažu svakom programu |
| D2 | Uzeti P1, P2, P5, P6, P8, P10 u 1.1? | Da |
| D3 | Uzeti P7 piktograme i P9 vrtešku u 1.2? | Da |
| D4 | Taster za Brzi panel: Win+A? (A je isto na US i srpskom rasporedu) | Da, posle provere da je slobodan u main-u |
| D5 | Ime sportskog izgleda: „Starke"? | Da, ili vlasnik bira |

## Povezane strane

[TASK-3D.sr.md](TASK-3D.sr.md) (Prefs čvorišta 789, pravilo menija 790, Soba 798, Prostor 800) · [EYE-CANDY.sr.md](EYE-CANDY.sr.md) (GPU klase) · [WIDGETS.sr.md](WIDGETS.sr.md) (lica Pločica) · [NEO-ZEN.sr.md](NEO-ZEN.sr.md) · [KIDS.sr.md](KIDS.sr.md) · [ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md) (raniji pregled Puma Phonea, strana Energija 579)
