# Pristupačnost: Neo se prilagođava tebi

[English](ACCESSIBILITY.md)

Vlasnik (31. decembar 2026): *„Upiši, istakni posebno u docs i promo, posebno gde smo bolji od konkurencije.“* Ova strana je jedno mesto za pristupačnost Nea: šta radi danas, šta ide prvo i pošteno poređenje sa Windows 11, macOS-om i GNOME radnim okruženjem Ubuntu-a i Fedore. Koraci 150 do 159, 370, 371 i **1500 do 1510** u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).

**Obećanje u jednoj rečenici:** *Krupno slovo, jak kontrast, jedan prekidač.* (EN *Large letters, strong contrast, one switch.*)

## 1. Šta radi danas (kodirano, u ISO-u)

| Šta | Kako | Korak |
| --- | --- | --- |
| **Jak kontrast u svakom Neo programu**: belo na crnom ili crno na belom; najmanje 7 prema 1, što proverava i izgradnja | `ACCESS CONTRAST DARK`, `LIGHT`, Podešavanja › Korisnik i profili | 150, 1500, 1501 |
| **Jedan klizač za veličinu i kontrast** | `LAKSE 1..5`, Win+A › *Krupno, kontrastno* | 1224, 1500 |
| **Crn pokazivač sa jasnom belom ivicom** u svakom izgledu | `ACCESS POINTER BLACK` | 1502 |
| **Lupa**, sočivo ili ceo ekran, 1,5x do 8x | Win i plus, Win i minus, Win i Esc, `LUPA 2 CEO` | 1503 |
| Okvir fokusa i spisak za rad samo tastaturom | `ACCESS FOCUS`, `ACCESS KEYS` | 151 |
| Lepljivi tasteri | `ACCESS STICKY ON` | 152 |
| Pokazivač 1x, 2x, 3x i manje pokreta | `ACCESS POINTER 3`, `ACCESS MOTION` | 153 |
| Jedan panel, čuva se u čitljivom tekstualnom fajlu | Neo › Pristupačnost, `ENVARC:access` | 154 |
| Ceo sto 100 do 300 % | `ACCESS SCALE 200` | 155 |
| Linija čitača (imenuje ono što je pod pokazivačem) | `ACCESS READER ON` | 156 |
| Krupnije slovo u Neo DOS-u | `ACCESS TEXT 3` | 157 |
| **Sve krupno jednim prekidačem, i nazad** (OFF vraća tvoja podešavanja) | `ACCESS LARGE ON` | 158 |
| Zvuci prikazani rečima (titlovi) | `ACCESS CAPTIONS ON` | 159 |
| Pokazivač po izgledu i uređivač pokazivača | `POINTER THEME`, `POINTER EDIT` | 370, 371 |

## 2. Šta je išlo prvo (kodirano 31. decembra 2026, runda 98)

Od toga još ostaje: meni za start i ekrani pri dizanju belo na crnom, programi Linux kutije (kad bude kutije), lupa koja prati tekst kursor. Još nije probano na pravom računaru.

| Korak | Šta | Oko |
| --- | --- | --- |
| 1500 | Krupno slovo i jak kontrast u **svakom** programu, i u programima Linux kutije; provera u CI-ju obara svaki Neo program na 200 % ili ispod kontrasta 7:1 | 1,5 č-m |
| 1501 | *Visok kontrast taman*: **belo slovo na crnom**, žut fokus; novi podrazumevani za `ACCESS CONTRAST ON` | 0,5 č-m |
| 1502 | **Crn pokazivač sa jasnom belom ivicom** u svakom izgledu | 0,25 č-m |
| 1503 | Lupa, Win+plus, prati pokazivač, kursor teksta i fokus | 1 č-m |

Posle toga kodirano (runda 102, prvi delovi, probano samo u QEMU-u): spori, odbojni tasteri i miš sa tastature (1505), podešavanja miša (1506), boje za daltoniste i čitljiviji font (1507), tastatura na ekranu (1508). Zatim u 1.0: čitač ekrana Orca preko AT-SPI2 (1504), test sa stvarnim korisnicima (1510); u 1.1 Brajevi redovi (1509) i pamćenje pristupačnosti na svakom Neo-u na koji pređeš (904).

## 3. Gde je Neo bolji od konkurencije

Samo rečenice iza kojih možemo da stanemo. Redovi označeni *(posle koraka N)* idu u promo tek kad je taj korak kodiran i testiran.

| # | Neo | Windows 11, macOS, GNOME | Za promo |
| --- | --- | --- | --- |
| A1 | **Jedan prekidač čini sve krupnim, i jedan vraća tvoja podešavanja** (`ACCESS LARGE`, 158) | Windows i macOS to dele na više strana (veličina slova, kontrast, pokazivač, uvećanje); GNOME ima prekidač *Veliki tekst* sa jednim fiksnim faktorom (1,25) | da, danas |
| A2 | **Isti kontrast i veličina u tekstualnoj ljusci, meniju za start i ekranima pri pokretanju**, ne samo na stolu (Neo DOS danas; meni za start i ekrani sa ostatkom 1501) | Windows Boot Manager i macOS izbor diska pri startu ne prate temu kontrasta *(proveriti po verziji)* | Neo DOS danas; ostalo *(posle ostatka 1501)* |
| A3 | **Reči u svakom našem programu su najmanje 7:1** u jakom kontrastu: pravilo je u biblioteci kojom crtaju, test prolazi sve njihove boje, a slike četiri programa proverava CI (1500) | nema takvog javnog pravila za programe u kutiji *(proveriti)* | da, posle probe na pravom računaru |
| A4 | **Linux programi prate isti klizač** (GTK i Qt, 1500) | na GNOME-u Qt programi i stariji GTK 2 programi često ne prate temu kontrasta | *(posle 1500)* |
| A5 | **Tri načina za svaku opciju**: grafika, Neo DOS `ACCESS`, Neo BASIC; tvoja podešavanja su kratak tekstualni fajl koji prekopiraš na drugi računar | Windows i macOS: za većinu opcija samo grafika, podešavanja u registru ili property listama | da, danas |
| A6 | **Radi na starijim računarima** (od Athlon 64 X2 i Core 2, [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md)): stariji ljudi često imaju starije računare | Windows 11 traži noviji procesor i TPM 2.0 | da, danas |
| A7 | **Ništa ne ide u oblak i ne treba nalog**: govor (Piper, espeak-ng), titlovi i čitač rade na računaru | Windows traži Microsoft nalog pri instalaciji (Home); titlovi uživo rade na uređaju i na Windows-u i macOS-u, pa to ne tvrdimo kao samo naše | da, danas (bez naloga, lokalni govor) |
| A8 | **Srpski prvo**: srpski glas, srpski latinicom i ćirilicom u svakom meniju, srpske Brajeve tablice (1509) | macOS nema srpski kao jezik sistema; srpski glas za Narrator i VoiceOver *(proveriti)* | srpski meniji danas; glas *(posle 1504)*, Brajev red *(posle 1509)* |
| A9 | **Dijana kaže zašto**: nedostupna opcija kaže šta nedostaje (1452), i čitaču ekrana | posivljena opcija obično ne kaže ništa | *(posle 1452)* |

## 4. Gde su drugi ispred (otvoreno rečeno)

| Šta | Ko ima danas | Neo |
| --- | --- | --- |
| Zreo, pun čitač ekrana | Narrator (Windows), VoiceOver (macOS, od 2005), Orca (GNOME) | samo linija čitača; Orca posle 1504 |
| Brajevi redovi | sva tri | 1.1 (1509) |
| Upravljanje celim računarom glasom | Voice access (Windows 11), Voice Control (macOS) | nije u planu za 1.0 |
| Boje pokazivača i veličine do 15 | Windows 11 (beo, crn, obrnut, bilo koja boja); macOS (boja ivice i ispune) | 1x do 3x, beo ili crn sa jasnom ivicom |
| Godine testova sa stvarnim korisnicima i javni izveštaji o usklađenosti | Microsoft, Apple | još nije testirano (1510) |

Zato poštena tvrdnja nije „najpristupačniji OS“, nego: **jednostavnije za podešavanje, isto svuda, i radi na računaru koji već imaš.**

## 5. Za promociju

Parole (SR i EN uvek zajedno; samo ono što radi danas, ostalo posle svog koraka):

| # | Srpski | English |
| --- | --- | --- |
| P1 | **Krupno slovo, jak kontrast, jedan prekidač.** | **Large letters, strong contrast, one switch.** |
| P2 | **Neo se prilagođava tebi.** | **Neo adapts to you.** |
| P3 | Jedan prekidač da sve bude krupno. Jedan da se vrati kako je bilo. | One switch to make it all large. One switch to bring it back. |
| P4 | Bez naloga, bez oblaka: tvoj računar ti čita. | No account, no cloud: your PC reads to you. |

**Video, 45 s** (renderuje se na sledećem milestone-u, po pravilu za render): 1) sto na 100 %, sitno sivo slovo; 2) `ACCESS LARGE ON`, sve raste, *Visok kontrast taman* belo na crnom, crn pokazivač sa belom ivicom; 3) Neo DOS i meni za start, ista veličina i boje; 4) Win+plus, lupa preko pisma u Quill-u; 5) `ACCESS LARGE OFF`, nazad kako je bilo; završna kartica sa P1, P2 i linkovima kanala. Scene 2 do 4 snimaju se tek kad su 1500 do 1503 kodirani.

**Brošura i README**: okvir *Pristupačnost* sa P1, tabelom iz odeljka 1 i A1, A5, A6, A7. **Pomoć**: Podešavanja › Pristupačnost dobija stranu *Lakše za korišćenje* koja počinje jednim prekidačem.

## 6. Koraci

| Koraci | Šta | Verzija | Oko |
| --- | --- | --- | --- |
| 150 do 159 | ACCESS: kontrast, fokus, lepljivi tasteri, pokazivač, pokreti, veličina, linija čitača, slovo, krupno, titlovi | 1.0 (prvi delovi kodirani) | 8 č-m |
| 370, 371 | pokazivač po izgledu, uređivač pokazivača | 1.0 (kodirano) | 2 č-m |
| 1500 do 1503 | slovo i kontrast svuda, belo na crnom, crn pokazivač, lupa | 1.0, **prioritet** | 3,25 č-m |
| 1504 do 1508, 1510 | čitač ekrana, tasteri, miš, boje, tastatura na ekranu, test sa ljudima | 1.0 | 7 č-m |
| 1509, 904 | Brajev red, pamćenje pristupačnosti | 1.1 | 3 č-m |
| 1224, 1388, 360, 1452, 1474 | klizač čitljivosti, klik zadržavanjem, Switch Access i pokazivač glavom, zašto je nedostupno, zvuk za pristupačnost | 1.0 | vidi ROADMAP-1.0 |

Inspirisano: Universal Access (Apple, Mac OS X 10.2, 2002), Accessibility Options (Microsoft, Windows 95, 1995), Easy Access (Apple, System 6, 1988), Orca i AT-SPI2 (GNOME, 2006 i 2010-te), WCAG 2.2 (W3C, 2023), BRLTTY (Dave Mielke, 1995), Assistive Access (Apple, iOS 17, 2023).
