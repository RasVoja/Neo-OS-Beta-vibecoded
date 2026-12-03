# Rasta / Reggae izgled i paket Root Sounds

*Dodato 30. novembra 2026. Koraci 382 do 384 i deo 385 kodirani (2. i 3. decembar 2026, vidi *Šta je kodirano*); 386 do 388 još plan. Koraci kodiranja 382 do 388. [lite]: ne treba Neo hardver.*

**Prioritet (vlasnik, 3. decembar 2026): rezervisani koraci na kraju plana distroa.** Sve odluke sa ove strane i predlog za sopstvenu muziku su prihvaćeni; koraci se kodiraju poslednji, a vlasnik se tada podseća. Delovi osnovnog sistema koji tada ulaze u ISO: izgled Korenje kao opciona tema (382), izgled gramofona (383), Dijana Korenje (384), egg-ovi `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (385) i čuvar ekrana *Dub talasi* sa zvukom starta (386). Paket Root Sounds (387) ostaje van ISO-a dok ne stigne pismena dozvola izdavača.

Vlasnik, koji i sam snima rege kao **Ras Voja**, tražio je rastafarijansku temu i easter egg-ove, uz muziku koju bi kasnije mogao da koristi u OS-u u dogovoru sa svojim izdavačem, **Root Label / LTDFM Music Global** ([ltdfmmusic.rs](https://www.ltdfmmusic.rs/)). Ova strana opisuje:

1. **izgled Korenje** (paleta, ikone, pozadine, vinil gramofon u Gramofonu, varijanta Dijane), koji je naš i može da ide u običan sistem kao **opcioni** izgled;
2. **easter egg-ove** (komande u Neo DOS-u, čuvar ekrana, zvuk starta);
3. poseban, opcioni paket **Root Sounds** sa LTDFM muzikom i kreditima, koji se isporučuje **samo uz pismenu dozvolu izdavača**, van GPL-a i van osnovnog ISO-a.

![Pregled izgleda Korenje: paleta, vinil i pozadina korenja](img/rasta-preview.png)

*Pregled nacrtan za Neo (naši oblici, bez crteža sa omota albuma).*

## Šta je kodirano (2. i 3. decembar 2026)

| Korak | Kodirano | Gde se vidi |
| --- | --- | --- |
| 382 | Paleta i pruge (2. dec.); tri pozadine *Korenje*, *Vinil* i *Sound system*; Roots ikone u Neo meniju (sanduk ploča, dugme miksete, palma, singlica od 7 inča; pletena korpa čeka Kantu) | `SETENV look roots` ili Win+L; Neo meni › **Pozadina · Backdrop** prelazi na sledeću pozadinu |
| 383 | Pločica **Gramofon** sa gramofonom: ploča se vrti na 33 ili 45 (crveni, zlatni i zeleni krug i odštampane linije na etiketi to pokazuju), ručica prelazi preko ploče i diže se na pauzi | uključen sam uz Roots; u svakom izgledu Neo meni › **Gramofon · Gramophone**; klik na ploču, klik na 33 ili 45 |
| 384 | **Dijana Korenje** (piksel sloj na svih 12 sličica i `assets/dijana/svg/dijana-roots.svg`): pletena kapa, okrugle naočare, slušalice; klima glavom u ritmu dok ploča svira; prazno mesto za gosta `running-snake-djnick` pored gramofona | glava na Traci i Dijana na Traci u Roots izgledu |
| 385 (deo) | `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` (2. dec.) | Neo DOS |

**Posle vlasnikovog testa (3. decembar 2026):** Gramofon stoji ispod Kalkulatora kad ima mesta (gore levo na malom desktopu), dolazi prvi put sa Roots izgledom i zatim ostaje u svakom izgledu dok ga Neo meni › Gramofon ne skloni; svaka pločica (Sat, Merač, Kalkulator, Gramofon) se pomera za svoju traku sa naslovom. Demo za DJ Nicka (HTML i kratak video, SR i EN) pokazuje izgled, facelift, pozadine, traku napretka, boot, reset i prazno mesto za Zmiju.

Isto kao lista: korak 382 sada ima tri pozadine i Roots ikone u Neo meniju (Pozadina · Backdrop menja pozadinu); korak 383 je pločica Gramofon, čija se ploča vrti na 33 ili 45, sa ručicom koja prelazi i diže se (uključen uz Roots, ili iz Neo meni › Gramofon u svakom izgledu); korak 384 je Dijana Korenje sa kapom, naočarima i slušalicama, koja klima u ritmu, i još prazno mesto za Zmiju u trku DJ Nicka; egg-ovi koraka 385 stigli su 2. decembra.

**Još nije:** zvuk. Lite još nema audio drajver, pa se ploča vrti bez muzike, a skank, dub eho i zvuk starta se ne puštaju; dolaze sa HD audio drajverom i sa vlasnikovim instrumentalima (vidi *Sopstvena muzika Ras Voje*). Takođe još nije: *Manje pokreta* (dolazi sa Podešavanjima), pozadine kao fajlovi u 4K i 1366 x 768 (sada se crtaju za svaku veličinu desktopa), *Dub talasi* (386), paket Root Sounds (387), demo i video (388). Mesto za Zmiju u trku ostaje prazno dok ne stignu originalni fajl i pismeni OK DJ Nicka; i tada Zmija dolazi kao poseban paket sa svojom licencom, nikad u javnom GPL repou ([RESIDENTS.sr.md](RESIDENTS.sr.md)).

![Roots desktop: pozadine Korenje, Vinil i Sound system sa Gramofonom (QEMU, 800 x 600)](img/roots-desk.png)

![Dijana Korenje, piksel sličice](../assets/dijana/pixel/dijana-roots-sheet-x4.png)

## Prvo pravila

- **Opciono, nikad podrazumevano.** Neo Srebro ostaje podrazumevani izgled. Korenje se bira u Podešavanja → Izgledi kao svaka druga tema, i jedan klik vraća nazad.
- **Bez političke agitacije u osnovnom sistemu.** Osnovni sistem ima samo muziku, boje, vinil i prijateljske reči. Sve o legalizaciji živi samo u posebnom paketu Root Sounds, i to tek kad vlasnik odluči (vidi *Čeka vlasnika*).
- **Samo naši crteži.** Omoti albuma i art book su uzor za boje i atmosferu, ne materijal za kopiranje. Nema likova nalik filmskim ili crtanim likovima, nema lava ili orla prepisanog sa omota, nema zastava uzetih sa slike.
- **Muzika nije pod GPL-om.** Kod NBPOS-a je GPLv3. LTDFM pesme zadržavaju svoja autorska prava i dolaze pod posebnom pismenom dozvolom izdavača. Nikad se ne mešaju u GPL stablo ni u osnovni ISO.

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
- etiketa ploče pokazuje naslov, izvođača i, za pesmu iz paketa Root Sounds, red **"Root Label · LTDFM Music Global"**;
- *Smanjeno kretanje* zaustavlja vrtenje i pokazuje mirnu ploču; na bateriji se vrtenje usporava.

Inspirisano: gramofoni u kulturi Winamp skinova (Windows, od 1997), Cover Flow na iPod Classic-u (Apple, 2007) za ideju da je omot ujedno kontrola.

## R3: Dijana u Korenju (korak 384)

- **Dijana Korenje** je naša varijanta Dijane, baseta: okrugle naočare za sunce, pletena crveno-zlatno-zelena kapa i male slušalice oko vrata. Baset sa naočarima je lik Ras Voje i Dijane sa vlasnikovih izdanja, pa se uklapa; mi ga crtamo iznova u istom stilu kao [MASCOT.sr.md](MASCOT.sr.md).
- Klima glavom u ritmu kad Gramofon svira (ne uz *Smanjeno kretanje*).
- **Bez imena slavnih.** Varijanta nije nazvana po nekom stvarnom izvođaču.
- **Zmija u trku, DJ Nick (gost stanar):** dozvola DJ Nick-a je za njegov lik **zmije** (Running Snake iz pesme „Ide zmija", već drugi kandidat za stanara u [RESIDENTS.sr.md](RESIDENTS.sr.md)), a ne za Dijanu. U izgledu Korenje zmija može da pleše pored gramofona dok Gramofon svira. **Nije ugrađena** dok ne stignu originalni fajl (SVG ili veliki PNG) i pismeno OK od DJ Nick-a. Mesto u temi: `resident.guest = "running-snake-djnick"` ostaje prazno do tada. Dijanu Korenje crtamo mi.

## R4: Easter egg-ovi (koraci 385 i 386)

Svi poštuju *Pravila za svaku šalu* iz [EASTER-EGGS.sr.md](EASTER-EGGS.sr.md): jedan prekidač ih gasi, nikad na bateriji ni uz *Smanjeno kretanje*.

| Neo DOS komanda | Šta radi | Gde |
| --- | --- | --- |
| `ONELOVE` | ASCII ploča koja se zavrti tri puta, pa: *"One love. Neo je za svakoga."* | osnovni sistem |
| `ROOTS` | ASCII drvo čiji su koreni stablo fascikli tekuće fioke, pa: *"Drvo bez korena ne stoji."* (narodna izreka) | osnovni sistem |
| `DUB` | Sledeća tri reda izlaza dolaze sa ehom (svaki ponovljen bleđe, uvučen) | osnovni sistem |
| `SKANK` | Dijana pleše na slabom delu takta pet sekundi u uglu stola | osnovni sistem |
| `IRIE` | *"Irie! Sve je u redu."* i zelena kvačica; bilo koji taster vraća | osnovni sistem |
| `LEGALIZE` | Pokazuje naslov kompilacije *Legalizuj 2026* u ASCII i link ka izdavaču; bez parola | **samo** u paketu Root Sounds, i samo ako vlasnik tako odluči |

- **Čuvar ekrana "Dub talasi"** (korak 386): crveni, zlatni i zeleni zvučni talasi koji se lagano kotrljaju preko crne, sa vinil pločom u sredini koja se okrene jednom u minuti. Naš crtež, dovoljno lak za Raspberry Pi 5.
- **Zvuk starta:** uz izgled Korenje start je kratak skank i bas ton koji pravimo sami (kraći od dve sekunde). Uz paket Root Sounds vlasnik može da izabere kratak licencirani džingl iz LTDFM pesme.
- Citati: koristimo svoje rečenice i narodne izreke. Tekstovi pesama su autorsko delo: stih iz LTDFM pesme pojavljuje se samo uz dozvolu izdavača, uz ime autora.

Inspirisano: `fortune` (Unix, 1979), dub eho King Tubby-ja i Lee "Scratch" Perry-ja (Jamajka, 1970-e), čuvari ekrana *After Dark* (Mac, 1989).

## R5: Paket Root Sounds i LTDFM krediti (korak 387)

**Stanje: čeka pismenu dozvolu LTDFM Music Global. Ništa od izdavača nije u repozitorijumu ni u ISO-u.**

- **Poseban paket** `nbpos-root-sounds`, instalira se iz Neo liste programa ili Grunch-a, nikad u osnovnom ISO-u. Može da se ukloni u svakom trenutku, a Podešavanja → Zvuk imaju prekidač *Koristi Root Sounds* koji ga gasi bez uklanjanja.
- **Licenca:** svaka pesma dolazi sa `LICENCE-MUSIC.txt` gde piše izdavač, autori i šta je dozvoljeno (puštanje u NBPOS-u, bez deljenja van paketa). **Nije GPL** i paket to kaže na prvom ekranu.
- **Krediti:** O NBPOS-u → *Muzika* i Podešavanja → Zvuk navode **"Root Label · LTDFM Music Global"** sa linkom ka izdavaču; svaka pesma pokazuje naslov, izvođača, autora i izdavača u Gramofonu i na etiketi ploče.
- **Logo:** LTDFM logo se koristi samo kao oznaka izdavača u kreditima, u veličini i bojama koje izdavač odobri, nikad kao logo OS-a. Dijana ostaje logo OS-a.
- **Šta može da bude u njemu:** nekoliko pesama iz kataloga izdavača koje izaberu vlasnik i izdavač, džingl za start, i egg `LEGALIZE` ako ga vlasnik tu želi.

## Sopstvena muzika Ras Voje (prihvaćeno 3. decembra 2026)

Za bitove kojima je vlasnik jedini autor i producent: instrumentali u osnovnom ISO-u pod CC BY-SA 4.0 ili vlasnikovom dozvolom (sigurni za dečje naloge); sistemski zvuci isečeni iz njegovih sesija (start, skank obaveštenje, dub eho za kantu, gašenje); čuvar ekrana *Dub talasi* koji prati instrumental; tiha instrumentalna muzika za meni Arkade i tutorijal pri prvom paljenju; pesme sa vokalom samo u paketu Root Sounds (potpisuju i gosti iz Gane i Srbije); „Ras Voja Dub Kit" stemova u programu Decks za remiks; muzika za NBPOS promo videe na sledećem renderu. Kad koraci dođu na red, od vlasnika treba: spisak pesama koje su potpuno njegove, instrumentali ili stemovi (WAV) i izabrana licenca. Bez dodatnih koraka do tada; ovo je deo koraka 382 do 388.

## Rizici

| Rizik | Šta radimo |
| --- | --- |
| **Autorska prava na muziku.** Pesme pripadaju autorima, izvođačima i izdavaču; neke imaju više vlasnika (Gana i Srbija). | Pismena dozvola izdavača koja pokriva sve vlasnike pre isporuke; poseban paket; krediti uz svaku pesmu. |
| **Autorska prava na grafiku.** Omoti i art book mogu da sadrže AI generisane slike, fotografije i tuđe logoe. Prava na AI slike mogu biti nejasna i ne kopiramo ih. | Crtamo svoj izgled. Omoti su samo uzor za boje. |
| **Likovi nalik filmskim ili crtanim likovima** (na primer lemur i kojot sa omota). | Ne koriste se nigde u NBPOS-u. |
| **Zastave.** Državne zastave (Gana, Srbija, Meksiko) imaju svoja pravila i značenje. | Ne koriste se kao ukras; crvena, zlatna, zelena samo kao pruge boje. |
| **Sadržaj o legalizaciji.** Političko i pravno pitanje, različito u svakoj zemlji; NBPOS koriste škole i deca. | Nije u osnovnoj distribuciji. Samo u opcionom paketu, isključen podrazumevano, i tek kad vlasnik odluči. Dečji nalozi ga nikad ne vide. |
| **Tekstovi** pominju kanabis. | Nema tekstova u osnovnom sistemu; dečji nalozi kriju paket. |
| **Podrazumevani izgled.** Jaka tema kao podrazumevana može da odbije ljude. | Korenje nikad nije podrazumevano. |

## Odluke (vlasnik, 2. decembar 2026)

Vlasnik je odobrio sve tri integracije:

1. **LTDFM muzika u Root Sounds: da.** Pre isporuke paketa, pismena dozvola izdavača se čuva kao `packages/root-sounds/PERMISSION.md` (ko je potpisao, koje pesme, šta je dozvoljeno). Do tada paket nema pesme.
2. **`LEGALIZE`: da, samo u paketu Root Sounds**, nikad u osnovnom sistemu, skriven na dečjim nalozima.
3. **Zmija u trku, DJ Nick: da** (ispravljeno 2. decembra 2026: dozvola je za zmiju, ne za Dijanu). Ulazi u mesto `running-snake-djnick` kad stignu originalni fajl i pismeno OK od DJ Nick-a.

Još otvoreno: koje pesme i koji džingl idu u prvu listu Root Sounds.

## Koraci kodiranja i procena

| Korak | Posao |
| --- | --- |
| 382 | Izgled Korenje: fajl teme sa šest boja i proverom kontrasta, pruge, set ikona, tri pozadine, zvuci |
| 383 | Izgled gramofona za Gramofon i njegov vidžet (vrtenje, ručica, tekst etikete, Smanjeno kretanje) |
| 384 | Varijanta Dijana Korenje (SVG i piksel), animacija klimanja, prazno mesto za Zmiju u trku DJ Nick-a |
| 385 | Neo DOS egg-ovi `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE` sa testovima u boot skripti |
| 386 | Čuvar ekrana "Dub talasi" i zvuk starta za Korenje |
| 387 | Format paketa Root Sounds: poseban paket, ekran licence, krediti u O NBPOS-u i Zvuku, prekidač, mesto za `LEGALIZE` (prazno dok se ne odluči) |
| 388 | Demo strana (kartica Korenje u demou tema) i kratak video, na sledećoj prekretnici za render |

Ukupno oko **7 čovek-meseci**. Demo i video su planirani, još nisu napravljeni (pravilo rendera: samo na prekretnicama).
