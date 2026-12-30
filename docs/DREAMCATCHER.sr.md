# DreamCatcher: svaka ideja ima svoje mesto

[English](DREAMCATCHER.md) · **Srpski** · Plan, 28. novembar 2026. · **[1.0]**

DreamCatcher (Hvatač snova) je novi NBPOS program: **mapa uma**, **organizator dokumenata** i **pratilac toka rada** u jednom prozoru. Hvata ideje pre nego što odlete, pokazuje kako su dokumenti, ljudi i zadaci povezani i ide sa vama od prve skice do gotovog rada. Slogan: **„Svaka ideja ima svoje mesto.”**

Ime je radno; provera žiga dolazi pre izdanja (nekoliko proizvoda već koristi ime „Dreamcatcher”).

## Šta radi

- **Čvorovi na tabli.** Svaka ideja je čvor: reč, rečenica, slika, glasovna beleška, fajl iz Ormara, dokument iz Pera, veza, zadatak. Čvorove spajaju linije koje kažu kako su povezani („treba mu”, „deo je”, „protivreči”, „sledeće”).
- **Dokumenti su pravi čvorovi.** Prevucite fajl iz Ormara na tablu i on je povezan, ne kopiran; preimenujete ili premestite fajl, a tabla ga i dalje nalazi (preko Traži, lokalnog indeksa). Dvoklik ga otvara u njegovom programu, preko Neo Razvodnika ([PLAN9.sr.md](PLAN9.sr.md)).
- **Od mape do sadržaja do zadataka.** Ista tabla se vidi kao mapa uma, kao sadržaj (koji Pero otvara kao kostur dokumenta) ili kao spisak zadataka u tri kolone: *Za uraditi*, *U toku*, *Gotovo*. Čvor postaje zadatak jednim tasterom.
- **Pratilac toka rada.** Tabla može imati korake („Istraživanje › Nacrt › Pregled › Slanje”). DreamCatcher pokazuje na kom ste koraku, šta je još otvoreno i nudi Blok (šablon) za sledeći korak. Bez napadnih rokova: Dijana pomene otvoren korak najviše jednom dnevno, i to samo ako ste je zamolili.
- **Brzo hvatanje.** Kombinacija tastera odasvud (Win+D) otvara mali prozor: otkucajte ili izgovorite ideju, ona pada na tablu „Prijemno” i čeka da je rasporedite.
- **Zajedno na lokalnoj mreži.** Dva ili više NBPOS računara u istoj kući ili učionici mogu da otvore jednu tablu i menjaju je u isto vreme, svako sa svojim obojenim pokazivačem, bez naloga i bez servera na internetu (vidi [TOGETHER.sr.md](TOGETHER.sr.md)).
- **Običan format fajla.** Tabla je folder sa jednim tekstualnim fajlom (čvorovi i veze) i njenim slikama, pa je Vremeplov, Hronos i `p9fs` tretiraju kao svaki drugi folder; izvoz u OPML, Markdown, FreeMind `.mm`, PNG, SVG i PDF.

## Radi sa

| Program | Kako |
| --- | --- |
| Pero | Sadržaj se otvara kao novi dokument; naslovi iz dokumenta mogu se vratiti kao čvorovi |
| Ormar Pro | Prevlačenje fajlova; tabla može biti „pametni folder” u Ormaru; Magellan pravila mogu stavljati nove fajlove na tablu |
| Rokovnik | Zadatak sa datumom vidi se u kalendaru |
| Traži | Pretražuje table, čvorove i dokumente na koje pokazuju |
| Neo Škola | Gotove table za školske projekte i za učenje jezika |
| Dečja soba | Jednostavan režim sa velikim čvorovima, slikama i nalepnicama, bez kolona zadataka ([KIDS.sr.md](KIDS.sr.md)) |

## Od mape do programa (dodato 30. novembra 2026)

**Napravi program od ove mape** pretvara tablu u kostur Neo BASIC programa: središnji čvor je program, čvorovi deca postaju procedure sa beleškama kao komentarima, čvorovi označeni sa *Kad*, *Pitaj*, *Prikaži*, *Ponavljaj* ili *Biraj* postaju događaji i komande, slike i zvuci na čvorovima postaju redovi `USE`, a tabla toka rada postaje mala mašina stanja. Radi i obrnuto: Neo BASIC pokazuje svaki program kao mapu, a redovi napisani rukom se nikad ne prepisuju. U Dečjoj sobi mapa od slika postaje blokovi. Pravila i zasluge (FreeMind 2000, ThinkTank 1984, Leo, DRAKON 1986, Statecharts 1987): [NEO-BASIC.sr.md](NEO-BASIC.sr.md), odeljak 11 (M1 do M6); korak kodiranja 517.

Pouke iz Epic-ovog Blueprints-a za put od mape do programa (priključci sa tipom, živi debager, snimač koji piše graf, automatizacija kao tok): predlog [BLUEPRINTS-LESSONS.sr.md](BLUEPRINTS-LESSONS.sr.md), koraci 1131 do 1142.

## Mozak, Beleške i Radni listovi (dodato 16. decembra 2026)

DreamCatcher postaje radni prostor Mozga: Beleške umesto Notes widgeta (korak 821, 1.0), panel Razgovor i Radni listovi (819), Zadatak i „Neo, uradi” (791, 817), „Pokaži mi kako” (818), NeoGenie (825) i veze objekata (827), sve bez AI-ja iz oblaka. Vidi [BRAIN.sr.md](BRAIN.sr.md).

## Kako izgleda: 2D i 2.5D u 1.0, 3D u 1.2 (dodato 26. decembra 2026)

Vlasnik je odlučio (26. decembar 2026): *„Potvrdi a basic sloj dreamcatchera prebaci u 1.0”*, *„Ubaci 2D i 2.5D u 1.0”*, *„Takođe, prilagođavaju se temi OS-a u izgledu”* i *„I DreamCatcher je naš zaseban program, centrala ali i poveznica aplikacija.”* Slike ispod su **koncept, ne snimak ekrana**; ništa od ovoga još nije kodirano.

**DreamCatcher je svoj program** (Alati › DreamCatcher, Win+D za brzo hvatanje): **centrala** gde posao počinje i završava se, i **poveznica programa**. Čvor pokazuje na fajl bilo kog programa (Pero, NeoFilm, Gramofon, NeoPhoto, Neo BASIC, Ormar), otvara ga u tom programu preko Neo Razvodnika, a program može da vrati stvari na tablu. Nijedan program ne treba DreamCatcher da bi radio; DreamCatcher ih samo povezuje.

**I Neo BASIC je svoj program** (Alati › Neo BASIC, `BASIC` u Neo DOS-u; u kodu već `user/neo-basic`, `neo-basic.library`). Otvara obične tekstualne listinge (`.txt`, `.bas`, stavka B55 u [NEO-BASIC.sr.md](NEO-BASIC.sr.md)), a radi i u okviru DreamCatcher-a: tabla se otvara kao listing i listing kao tabla (517, deo DreamCatcher-a iz 1215).

| Prikaz | Šta vidiš | Kako radiš | Verzija | Korak |
| --- | --- | --- | --- | --- |
| **2D: ravna tabla** (podrazumevano) | jedan Neo prozor: kartice *Mapa*, *Pregled*, *Zadaci*, *Tabela*, *Neo BASIC*; čvorovi i imenovane linije na tačkastoj tabli; desno tok rada (*Istraži › Napiši › Proveri › Pošalji*) i živ Neo BASIC listing table; Dijana pomene otvoren korak najviše jednom | prevuci fajlove, čvor postaje zadatak jednim tasterom, dupli klik otvara fajl u njegovom programu | 1.0 | 174 do 189 (deo DreamCatcher-a), 761, 821, 1215 |
| **2.5D: pluta u Sobi** | ista tabla zakačena na plutu na zidu Sobe 2.5D: čvorovi su kartice, veze crveni konci; na stolu fajlovi table kao predmeti (Perova sveska, ploča za pesmu, filmska rolna za video); Soba u temi OS-a (*Soba iz '85* sa Galaksijom i pirotskim ćilimom) | klik na karticu i ona izleti u običan, ravan i oštar 2D prozor; **Tab** vraća na ravnu tablu; Prikaz › *Pluta (Soba)*, `DREAM VIEW ROOM` | 1.0 | 1248 (deo sa plutom), 798, 796 |
| **3D: tabla u prostoru** | kartice kao zid u 3D prostoru ili u VR-u; kartica koju menjaš uvek izleti ravna | za pokazivanje i pregled, ne za kucanje | 1.2 | 800, 663 do 667 |
| **Prikazi Neo BASIC-a** | editor, prikaz *Tok* (pinovi i žice sa tipom) i prikaz *Mapa*, u bojama iste teme | listing ↔ tabla, `DREAM OPEN <tabla> AS BASIC` | 1.0 | 517, 1131, 1132, 1215 |

**Svaki prikaz prati temu OS-a** (korak 1435, i pravilo za sve Neo programe): boja table, oblik čvora, vrsta linije, font, okvir prozora i Dijanina odeća menjaju se sa izgledom; fajl table ostaje isti.

| Tema | Tabla izgleda ovako |
| --- | --- |
| Neo (podrazumevana) | svetlosiva tačkasta tabla, beli zaobljeni čvorovi, centar narandžast |
| ICE Look | crna tabla, crveni okviri, zelene linije, četvrtasti čvorovi, font iste širine (Sinclair QL, 1985) |
| Korenje | pluta i drvo, crvene, žute i zelene linije i čvorovi |
| Neon Noar | noćno plava, cijan okviri, magenta linije |
| *Ја волим Србију* | sve na ćirilici, bela tabla, crvena ivica kao vez i plave linije |
| Prvi sto | 1-bit crno-belo, tačkasta tabla, font Neo System |

![DreamCatcher 2D: ravna tabla](img/dreamcatcher/dc-2d-sr.png)

![DreamCatcher 2.5D: pluta u Sobi](img/dreamcatcher/dc-25d-sr.png)

![Ista tabla u temama OS-a](img/dreamcatcher/dc-teme-sr.png)

Inspirisano: mape uma Minder i VYM (Linux, 2018 i 2004); table Milanote i Miro (2015, 2011); soba Magic Cap-a (General Magic, 1994); Amiga Workbench podešavanje palete (Commodore, 1985). Srpski aspekt: *Soba iz '85* sa Galaksijom (1983) i pirotskim ćilimom, izgled *Ја волим Србију* potpuno na ćirilici, školske table (*Školski projekat*) i tabla *Slava*.

## Zasnovano na

Mašina za mape uma prati programe otvorenog koda: **Minder** (GPL-3.0) i **VYM** (GPL-2.0) za mapu, **Heimer** (GPL-3.0) za jednostavan stil i FreeMind format za razmenu. Uređivanje uživo preko mreže koristi CRDT biblioteku (**Yjs** ili **Automerge**, obe MIT). Neo interfejs je nov, pisan Neo Kit-om. Licence se ponovo proveravaju pre preuzimanja koda ([APP-NAMES.sr.md](APP-NAMES.sr.md)).

## Procena i redosled

Oko 8 čovek-meseci: tabla i čvorovi 3, veze sa Ormarom, Perom i Traži 2, prikaz sadržaja i zadataka 1,5, uređivanje uživo na lokalnoj mreži 1,5. Prvo mu trebaju Neo Kit i desktop, pa dolazi posle Ormara i Pera. Prva verzija može ranije, kao Flatpak program u Linux kutiji (Minder sa Neo temom), da se ideja isproba.
