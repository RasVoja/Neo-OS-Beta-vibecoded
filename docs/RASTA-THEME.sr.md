# Rasta / Reggae izgled i kutak Legalizuj 18+

*Dodato 30. novembra 2026. Koraci 382 do 384 i deo 385 kodirani (2. i 3. decembar 2026, vidi *Šta je kodirano*); 386 do 388 još plan. Koraci kodiranja 382 do 388. [1.0]: ne treba Neo hardver.*

**Prioritet (vlasnik, 3. decembar 2026): rezervisani koraci na kraju plana distroa.** Sve odluke sa ove strane i predlog za sopstvenu muziku su prihvaćeni; koraci se kodiraju poslednji, a vlasnik se tada podseća. Delovi osnovnog sistema koji tada ulaze u ISO: izgled Korenje kao opciona tema (382), izgled gramofona (383), Dijana Korenje (384), egg-ovi `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (385), čuvar ekrana *Dub talasi* sa zvukom starta (386) i zvuci Korenja sa kutkom `LEGALIZE` 18+ (387).

Vlasnik, koji i sam snima rege kao **Ras Voja**, tražio je rastafarijansku temu i easter egg-ove, sa svojom muzikom u OS-u. **Promenjeno 30. decembra 2026** (vlasnik: *„Ostavi temu legalizuj kao 18 plus, ostavi link ka kompilaciji, obriši uopšte izdavača kao potrebu za traženjem odobrenja"*): nema paketa izdavača ni odobrenja koje se čeka; zvuci su naši i vlasnikovi. Ova strana opisuje:

1. **izgled Korenje** (paleta, ikone, pozadine, vinil gramofon u Gramofonu, varijanta Dijane), koji je naš i može da ide u običan sistem kao **opcioni** izgled;
2. **easter egg-ove** (komande u Neo DOS-u, čuvar ekrana, zvuk starta);
3. **kutak Legalizuj 18+**: egg `LEGALIZE` i link ka kompilaciji *Legalizuj 2026*, samo na nalozima odraslih (18+), isključen za dečje naloge.

![Pregled izgleda Korenje: paleta, vinil i pozadina korenja](img/rasta-preview.png)

*Pregled nacrtan za Neo (naši oblici, bez crteža sa omota albuma).*

## Šta je kodirano (2. i 3. decembar 2026)

| Korak | Kodirano | Gde se vidi |
| --- | --- | --- |
| 382 | Paleta i pruge (2. dec.); tri pozadine *Korenje*, *Vinil* i *Sound system*; Roots ikone u Neo meniju (sanduk ploča, dugme miksete, palma, singlica od 7 inča; pletena korpa čeka Kantu) | `SETENV look roots` ili Win+L; Neo meni › **Pozadina · Backdrop** prelazi na sledeću pozadinu |
| 383 | Pločica **Gramofon** sa gramofonom: ploča se vrti na 33 ili 45 (crveni, zlatni i zeleni krug i odštampane linije na etiketi to pokazuju), ručica prelazi preko ploče i diže se na pauzi | uključen sam uz Roots; u svakom izgledu Neo meni › **Gramofon · Gramophone**; klik na ploču, klik na 33 ili 45 |
| 384 | **Dijana Korenje** (piksel sloj na svih 12 sličica i `assets/dijana/svg/dijana-roots.svg`): pletena kapa, okrugle naočare, slušalice; klima glavom u ritmu dok ploča svira; prazno mesto za gosta `roots-guest` pored gramofona | glava na Traci i Dijana na Traci u Roots izgledu |
| 385 (deo) | `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (2. dec.) | Neo DOS |

**Posle vlasnikovog testa (3. decembar 2026):** Gramofon stoji ispod Kalkulatora kad ima mesta (gore levo na malom desktopu), dolazi prvi put sa Roots izgledom i zatim ostaje u svakom izgledu dok ga Neo meni › Gramofon ne skloni; svaka pločica (Sat, Merač, Kalkulator, Gramofon) se pomera za svoju traku sa naslovom. Roots demo (HTML i kratak video, SR i EN) pokazuje izgled, facelift, pozadine, traku napretka, boot i reset.

Isto kao lista: korak 382 sada ima tri pozadine i Roots ikone u Neo meniju (Pozadina · Backdrop menja pozadinu); korak 383 je pločica Gramofon, čija se ploča vrti na 33 ili 45, sa ručicom koja prelazi i diže se (uključen uz Roots, ili iz Neo meni › Gramofon u svakom izgledu); korak 384 je Dijana Korenje sa kapom, naočarima i slušalicama, koja klima u ritmu, i još prazno mesto za gosta; egg-ovi koraka 385 stigli su 2. decembra.

**Još nije:** zvuk. NBPOS još nema audio drajver, pa se ploča vrti bez muzike, a skank, dub eho i zvuk starta se ne puštaju; dolaze sa HD audio drajverom i sa vlasnikovim instrumentalima (vidi *Sopstvena muzika Ras Voje*). Takođe još nije: *Manje pokreta* (dolazi sa Podešavanjima), pozadine kao fajlovi u 4K i 1366 x 768 (sada se crtaju za svaku veličinu desktopa), *Dub talasi* (386), zvuci Korenja i kutak 18+ (387), demo i video (388). Mesto za gosta ostaje prazno dok ne nacrtamo našeg drugog stanara ([RESIDENTS.sr.md](RESIDENTS.sr.md)).

![Roots desktop: pozadine Korenje, Vinil i Sound system sa Gramofonom (QEMU, 800 x 600)](img/roots-desk.png)

![Dijana Korenje, piksel sličice](../assets/dijana/pixel/dijana-roots-sheet-x4.png)

## Prvo pravila

- **Opciono, nikad podrazumevano.** Neo Srebro ostaje podrazumevani izgled. Korenje se bira u Podešavanja → Izgledi kao svaka druga tema, i jedan klik vraća nazad.
- **Bez političke agitacije u osnovnom sistemu za svakoga.** Osnovni sistem ima muziku, boje, vinil i prijateljske reči. Tema Legalizuj je označena sa **18+**: vidi se samo na nalozima odraslih, nikad na dečjim nalozima, i isključena je dok je korisnik ne uključi.
- **Samo naši crteži.** Omoti albuma i art book su uzor za boje i atmosferu, ne materijal za kopiranje. Nema likova nalik filmskim ili crtanim likovima, nema lava ili orla prepisanog sa omota, nema zastava uzetih sa slike.
- **Naš zvuk.** Zvuke Korenja pravimo mi ili vlasnik, koji im je jedini autor (CC BY-SA 4.0 ili njegova dozvola); ništa uzeto sa ploča.

## R1: Paleta i izgled (korak 382)

| Ključ | Boja | Upotreba |
| --- | --- | --- |
| Crvena korena | `#C8102E` | Dugme za zatvaranje, upozorenja, linija aktivne kartice |
| Zlatna korena | `#F2B705` | Izbor, prsten fokusa, isticanje |
| Zelena korena | `#1E8C3A` | Naslovna traka aktivnog prozora, dugmad U redu |
| Vinil crna | `#141414` | Traka, meniji, ploča |
| Palmino drvo | `#7A4E2D` | Okviri i ormarić Gramofona |
| Pesak | `#F4E9D2` | Pozadine prozora, polja za tekst |

- Crvena, zlatna i zelena se koriste kao **tri tanke pruge** (ivica naslovne trake, gornja linija Trake), nikad kao velike ravne zastave. Tekst je uvek taman na Pesku ili svetao na Vinil crnoj; fajl teme prolazi istu proveru kontrasta kao svaki izgled ([THEMES.sr.md](THEMES.sr.md)).
- **Ikone:** zaobljene, malo kao rukom crtane, sa osećajem drveta i vinila (fascikla = sanduk ploča, kanta = pletena korpa, muzika = singl ploča od 7 inča, podešavanja = dugme mikseta).
- **Pozadine "Korenje i vinil":** tri naše: *Korenje* (koreni drveta nacrtani kao zvučni talasi koji idu u zemlju), *Vinil* (velika ploča sa brazdama i crveno-zlatno-zelenom etiketom), *Sound system* (zid zvučnih kutija u sumrak, samo siluete). Prvo u 1920 x 1080, pa 4K i 1366 x 768.
- **Font:** običan Neo font; naslovi mogu da koriste zaobljen font pod SIL Open Font licencom.
- **Zvuci:** blagi *skank* akord (gitara na slabom delu takta) za obaveštenja i kratak dub eho na kanti. Pravimo ih sami; bez semplova sa ploča.

Inspirisano: crvena, zlatna i zelena iz etiopske zastave kako ih koristi rastafarijanska kultura (Jamajka, od 1930-ih), jamajčanska sound system kultura (od 1950-ih), sanduci u prodavnicama ploča i singlovi od 7 inča.

## R2: Vinil gramofon u Gramofonu (korak 383)

Vidžet za muziku Gramofon ([WIDGETS.sr.md](WIDGETS.sr.md), [MUSIC.sr.md](MUSIC.sr.md)) dobija **izgled gramofona** koji je uključen uz izgled Korenje, a može da se izabere u svakom izgledu:

- ploča se vrti na 33 ili 45 (brzina je samo za animaciju), ručica prelazi preko ploče dok pesma svira i podiže se na pauzi;
- etiketa ploče pokazuje naslov i izvođača;
- *Smanjeno kretanje* zaustavlja vrtenje i pokazuje mirnu ploču; na bateriji se vrtenje usporava.

Inspirisano: gramofoni u kulturi Winamp skinova (Windows, od 1997), Cover Flow na iPod Classic-u (Apple, 2007) za ideju da je omot ujedno kontrola.

## R3: Dijana u Korenju (korak 384)

- **Dijana Korenje** je naša varijanta Dijane, baseta: okrugle naočare za sunce, pletena crveno-zlatno-zelena kapa i male slušalice oko vrata. Baset sa naočarima je lik Ras Voje i Dijane sa vlasnikovih izdanja, pa se uklapa; mi ga crtamo iznova u istom stilu kao [MASCOT.sr.md](MASCOT.sr.md).
- Klima glavom u ritmu kad Gramofon svira (ne uz *Smanjeno kretanje*).
- **Bez imena slavnih.** Varijanta nije nazvana po nekom stvarnom izvođaču.
- **Mesto za gosta:** `resident.guest = "roots-guest"` pored gramofona ostaje prazno dok ne nacrtamo našeg drugog stanara. Zmija u trku DJ Nicka je otpala 5. decembra 2026. (nema prava, vidi [RESIDENTS.sr.md](RESIDENTS.sr.md)). Dijanu Korenje crtamo mi.

## R4: Easter egg-ovi (koraci 385 i 386)

Svi poštuju *Pravila za svaku šalu* iz [EASTER-EGGS.sr.md](EASTER-EGGS.sr.md): jedan prekidač ih gasi, nikad na bateriji ni uz *Smanjeno kretanje*.

| Neo DOS komanda | Šta radi | Gde |
| --- | --- | --- |
| `ONELOVE` | ASCII ploča koja se zavrti tri puta, pa: *"One love. Neo je za svakoga."* | osnovni sistem |
| `ROOTS` | ASCII drvo čiji su koreni stablo fascikli tekuće fioke, pa: *"Drvo bez korena ne stoji."* (narodna izreka) | osnovni sistem |
| `DUB` | Sledeća tri reda izlaza dolaze sa ehom (svaki ponovljen bleđe, uvučen) | osnovni sistem |
| `SKANK` | Dijana pleše na slabom delu takta pet sekundi u uglu stola | osnovni sistem |
| `IRIE` | *"Irie! Sve je u redu."* i zelena kvačica; bilo koji taster vraća | osnovni sistem |
| `LEGALIZE` | Pokazuje naslov kompilacije *Legalizuj 2026* u ASCII i link ka kompilaciji (https://www.ltdfmmusic.rs/); bez parola | **samo 18+**: nalozi odraslih, kad korisnik uključi kutak Legalizuj; nikad na dečjim nalozima |

- **Čuvar ekrana "Dub talasi"** (korak 386): crveni, zlatni i zeleni zvučni talasi koji se lagano kotrljaju preko crne, sa vinil pločom u sredini koja se okrene jednom u minuti. Naš crtež, dovoljno lak za Raspberry Pi 5.
- **Zvuk starta:** uz izgled Korenje start je kratak skank i bas ton koji pravimo mi ili vlasnik (kraći od dve sekunde).
- Citati: koristimo svoje rečenice i narodne izreke; stihovi samo iz pesama koje je vlasnik sam napisao.

Inspirisano: `fortune` (Unix, 1979), dub eho King Tubby-ja i Lee "Scratch" Perry-ja (Jamajka, 1970-e), čuvari ekrana *After Dark* (Mac, 1989).

## R5: Zvuci Korenja i kutak Legalizuj 18+ (korak 387)

**Stanje: plan. Odobrenje nije potrebno: sve ovde je naše ili vlasnikovo.**

- **Zvučni font Korenja:** zvučni font izgleda Korenje (koraci 1465 do 1469) čine naši zvuci i vlasnikovi instrumentali: skank obaveštenje, dub eho na Kanti, start i gašenje.
- **Oznaka 18+:** kutak Legalizuj nosi oznaku **18+**, prvi put pita *„Da li imaš 18 ili više godina?"*, i skriven je na dečjim nalozima i u dečjem profilu.
- **Link:** egg `LEGALIZE` i O sistemu › *Muzika* pokazuju link ka kompilaciji *Legalizuj 2026* (https://www.ltdfmmusic.rs/).
- **Prekidač:** Podešavanja › Izgled › Korenje › *Kutak Legalizuj (18+)*, isključen dok ga ne uključiš; jedan klik ga opet gasi. U Neo DOS-u: `LEGALIZUJ ON` (prvi put postavi pitanje o godinama), `LEGALIZUJ OFF`, samo `LEGALIZUJ` pokazuje egg kad je kutak uključen, a inače kaže kako se uključuje; engleski `LEGALIZE ON|OFF`. Na dečjem nalogu komanda odgovara samo *„Nije za ovaj nalog."* Podešavanje se čuva kao `ENVARC:legalize`.
- **Logo:** Dijana ostaje logo OS-a; drugi logo se ne koristi.

## Sopstvena muzika Ras Voje (prihvaćeno 3. decembra 2026)

Za bitove kojima je vlasnik jedini autor i producent: instrumentali u osnovnom ISO-u pod CC BY-SA 4.0 ili vlasnikovom dozvolom (sigurni za dečje naloge); sistemski zvuci isečeni iz njegovih sesija (start, skank obaveštenje, dub eho za kantu, gašenje); čuvar ekrana *Dub talasi* koji prati instrumental; tiha instrumentalna muzika za meni Arkade i tutorijal pri prvom paljenju; „Ras Voja Dub Kit" stemova u programu Decks za remiks; muzika za NBPOS promo videe na sledećem renderu. Kad koraci dođu na red, od vlasnika treba: spisak pesama koje su potpuno njegove, instrumentali ili stemovi (WAV) i izabrana licenca. Bez dodatnih koraka do tada; ovo je deo koraka 382 do 388.

## Rizici

| Rizik | Šta radimo |
| --- | --- |
| **Autorska prava na muziku.** | Samo naši zvuci i vlasnikova muzika, gde je on jedini autor. |
| **Autorska prava na grafiku.** Omoti i art book mogu da sadrže AI generisane slike, fotografije i tuđe logoe. Prava na AI slike mogu biti nejasna i ne kopiramo ih. | Crtamo svoj izgled. Omoti su samo uzor za boje. |
| **Likovi nalik filmskim ili crtanim likovima** (na primer lemur i kojot sa omota). | Ne koriste se nigde u NBPOS-u. |
| **Zastave.** Državne zastave (Gana, Srbija, Meksiko) imaju svoja pravila i značenje. | Ne koriste se kao ukras; crvena, zlatna, zelena samo kao pruge boje. |
| **Sadržaj o legalizaciji.** Političko i pravno pitanje, različito u svakoj zemlji; NBPOS koriste škole i deca. | Oznaka 18+, isključeno dok se ne uključi, samo nalozi odraslih; dečji nalozi ga nikad ne vide. |
| **Tekstovi** pominju kanabis. | Nema tekstova u osnovnom sistemu; dečji nalozi kriju paket. |
| **Podrazumevani izgled.** Jaka tema kao podrazumevana može da odbije ljude. | Korenje nikad nije podrazumevano. |

## Odluke (vlasnik, 2. decembar 2026)

Vlasnik je odobrio sve tri integracije:

1. **Zvuci Korenja: samo naši i vlasnikova muzika** (promenjeno 30. decembra 2026; raniji plan paketa izdavača sa pismenom dozvolom je otpao).
2. **`LEGALIZE`: da, kao kutak 18+** sa linkom ka kompilaciji, nikad na dečjim nalozima.
3. **Zmija u trku, DJ Nick: otpala** (vlasnik, 5. decembar 2026: ne možemo dobiti prava). Mesto za gosta se sada zove `roots-guest`, za naš sopstveni lik.

Još otvoreno: koji vlasnikovi instrumentali idu u zvučni font Korenja.

## Koraci kodiranja i procena

| Korak | Posao |
| --- | --- |
| 382 | Izgled Korenje: fajl teme sa šest boja i proverom kontrasta, pruge, set ikona, tri pozadine, zvuci |
| 383 | Izgled gramofona za Gramofon i njegov vidžet (vrtenje, ručica, tekst etikete, Smanjeno kretanje) |
| 384 | Varijanta Dijana Korenje (SVG i piksel), animacija klimanja, prazno mesto za gosta |
| 385 | Neo DOS egg-ovi `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` sa testovima u boot skripti |
| 386 | Čuvar ekrana "Dub talasi" i zvuk starta za Korenje |
| 387 | Zvuci Korenja i kutak Legalizuj 18+: zvučni font Korenja od naših i vlasnikovih zvukova, `LEGALIZE` sa linkom ka kompilaciji, oznaka i pitanje 18+, prekidač i `LEGALIZUJ ON|OFF`, skriven na dečjim nalozima |
| 388 | Demo strana (kartica Korenje u demou tema) i kratak video, na sledećoj prekretnici za render |

Ukupno oko **7 čovek-meseci**. Demo i video su planirani, još nisu napravljeni (pravilo rendera: samo na prekretnicama).
