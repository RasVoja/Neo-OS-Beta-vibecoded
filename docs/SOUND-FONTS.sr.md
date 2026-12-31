# Zvučni fontovi: zvučni paketi za svaku temu, zvučne ikonice, ambijentalni i prostorni zvuk

[English](SOUND-FONTS.md) · **Srpski** · Usvojeno 30. decembra 2026 (vlasnik na kartici: *„Usvoji kako je predloženo"*), koraci 1466 do 1475; **prioritet za dalje kodiranje** (vlasnik: *„Daj prioritet sound fontsu i heptic sound za dalje kodiranje"*). Prvi delovi kodirani u rundi 85 (30. decembar 2026): `ZVUCNIFONT`, 40 trenutaka, font za svaki izgled, tvoji fontovi u `SOUNDS:`, `KLIKOVI`; vidi PROGRESS.

*Vlasnik je pitao (27. decembar 2026): "Za 1.0: Sound Fonts: teme imaju i svoje zvukove, i oni se mogu menjati u theme editoru. Osmisliti zvučne pakete za sve trenutne teme, kao i ubuduće. Da li neki koncept zvukova za aplikacije i igre, 'zvučni fontovi', može imati smisla? Kako iskoristiti zvuk (kao input korisnika i output OS-a), kao signal akcija korisnika i kao način da se bolje iskoriste mogućnosti OS-a i iskustvo bude bolje? Earcons, ambient audio, spatial audio, audio haptics i sl."*

## Kratak odgovor

Da, ima smisla, i Neo već ima pola toga. **Zvučni font** radi kao font slova: font slova vezuje slova za oblike, zvučni font vezuje **imenovane trenutke** (otvori, zatvori, greška, gotovo, pošta, taster, prevlačenje, spuštanje…) za zvukove. Program ili igra nikad ne navode WAV fajl; traže trenutak ("gotovo"), a zvučni font koji je u upotrebi odgovara svojim glasom. Promeniš font, i ceo sistem i svaki program koji ga prati progovore drugim glasom, kao što novi font slova menja svaki tekst.

## Šta Neo već ima

| Deo | Gde | Danas |
| --- | --- | --- |
| Šest sistemskih trenutaka glasom svakog izgleda (start, otvori, zatvori, greška, pošta, gotovo) | `SOUNDSET` / `ZVUCI`, korak 609 | Kodirano: Neo Srebro, ICE, Korenje, Ja volim Srbiju, Retro, Mesingana radionica; pravljeno od tonova, 24 kHz mono |
| Zvuk i pokret za svaku temu | [THEME-SOUND-MOTION.sr.md](THEME-SOUND-MOTION.sr.md), koraci 600 do 611 | U planu, kraj roadmapa |
| Profili zvuka (Obično, Tiho, Sastanak, Napolju, Bez mreže) | `ZVUKPROFIL`, korak 1301 | Kodirano |
| Prostorni zvuk i `neo-3dsound.library` | korak 797, Soba 2.5D (1249) | Prvi delovi kodirani |
| Zvučne karte, line out, USB zvuk | koraci 146, 689, 868, 1389 | Kodirano; HDMI zvuk za sada isključen (vlasnik, 27. 12. 2026) |
| Gramofon, Talas, Ritam 8, Kiselina 3, `SAMPLES:` | koraci 310 do 313, 867, 871, 872 | Kodirano; MP3 od 30. decembra 2026 |

Fali **sam font**: jedan format fajla, jedno mesto (`SOUNDS:`), uređivač i trenuci kao zajednički spisak koji koriste programi i igre.

## Koraci

### Deo A: zvučni font (1.0)

| Korak | Šta | GUI / Neo DOS | Inspirisano |
| --- | --- | --- | --- |
| 1466 | **Fajl zvučnog fonta i `SOUNDS:`**: fascikla (ili zip) `.neosound` sa `font.txt` koji vezuje trenutke za zvukove (WAV, MP3 ili red za sintisajzer Ritam/Kiselina) i kaže ime fonta, autora, licencu; instalirani fontovi žive u `SOUNDS:` (pravilo modularnosti, kao `FONTS:` i `LIBS:`). Današnji setovi `SOUNDSET` postaju prvih šest fontova | Podešavanja › Zvuk › *Zvučni font* (spisak sa Pusti); `SOUNDFONT LIST`, `SOUNDFONT USE <ime>`, `SOUNDFONT PLAY <trenutak>` | fontovi slova (Mac OS, 1984); SoundFont 2 za MIDI (E-mu i Creative, 1996); zvučne šeme Windows-a (1992) |
| 1467 | **Spisak trenutaka (zvučne ikonice, earcons)**: oko 40 imenovanih trenutaka u grupama (sistem: start, gašenje, prijava, zaključavanje; prozori: otvori, zatvori, umanji, prilepi; fajlovi: kopiraj, premesti, Korpa, isprazni Korpu; poruke: info, pažnja, greška, gotovo, pošta, ćaskanje; unos: taster, klik, prevlačenje, spuštanje, kraj skrola; vreme: tajmer, alarm, otkucaj sata), svaki sa kratkim opisom za autore. Font može da popuni samo deo; ostali se uzimaju iz fonta *Neo Srebro* | Uređivač tema › kartica *Zvuci* pokazuje svaki trenutak sa Pusti i Promeni | earcons (Meera Blattner i drugi, 1989); SonicFinder (William Gaver, Apple, 1989) |
| 1468 | (**kodirano**, runda 87: `user/neo-sound`, `hardware` poziv 53, Arena 22, Neo BASIC `ZVUK TRENUTAK`; REAL-PC-TEST 4fl) **`neo-sound.library`**: jedan poziv `play_moment("done")` za programe, igre i Neo BASIC (`SOUND MOMENT "done"`); meša se sa muzikom, nikad glasnije od nje; prati profil zvuka i prekidač *Tišina* | — (biblioteka); Neo BASIC `SOUND MOMENT` | AmigaOS `datatypes` i AHI (1992, 1996); Android SoundPool (2008) |
| 1469 | **Zvučni paketi za sve današnje izglede**: svaki izgled dobija svoj font, koji pravimo mi (sintisajzeri, naši snimci, vlasnikovi instrumentali), sa srpskim uglom gde paše: Ja volim Srbiju (frula, tamburica, truba na 100 %), Jugonostalgija (pištanje Galaksije, ton test slike), Korenje (marimba, dab eho, vlasnikovi sopstveni ritmovi), ICE (QL pištanje), Amiga izgledi (čip tonovi u stilu Paule), Spectrum (ton učitavanja), Hi-Fi (meki releji uređaja) | Izgled › *Zvuk i pokret* › *Zvučni font: prati izgled* | izvori samih izgleda (vidi [THEMES.sr.md](THEMES.sr.md)) |
| 1470 | (**kodirano**, runda 87: `ZVUCNIFONT UREDI` sa F1, F2 i lekcijom, `POSTAVI`, `SACUVAJ KAO`, `IZVEZI`, `UVEZI`; REAL-PC-TEST 4fl) **Kartica Zvuci u uređivaču tema**: menjaš bilo koji trenutak fonta biranjem fajla iz `SAMPLES:`, `DH0:Music/` ili snimka, prvo ga isečeš u Talasu, Sačuvaj kao novi font (*Moj*); izvoz i uvoz fonta kao jednog fajla | Uređivač tema › Zvuci; `SOUNDFONT SAVE AS <ime>`, `SOUNDFONT EXPORT <ime> TO USB0:` | Centrala tema (korak 439); Winamp skinovi (1997) |

### Deo B: zvuk kao izlaz OS-a i unos korisnika (1.0 i 1.1)

| Korak | Šta | GUI / Neo DOS | Inspirisano |
| --- | --- | --- | --- |
| 1471 | (**kodirano**, runda 88: `AMBIJENT`, `hardware` poziv 54, Podešavanja, Brzi panel; REAL-PC-TEST 4fm) **Ambijentalni zvuk (po izboru, podrazumevano isključen)**: tiha podloga za izgled ili profil (kiša, kafić, more, kafana noću za Ja volim Srbiju, radio između stanica za Jugonostalgiju), i *stanje kao zvuk*: dugo kopiranje je mek ton koji raste, disk koji se puni niži; nikad na sastanku ni u Fokusu | Brzi panel › *Ambijent*; `AMBIENT RAIN|SEA|CAFE|OFF` | Calm Technology (Weiser i Brown, Xerox PARC, 1995); klik Amiga diska kao znak rada (1985) |
| 1472 | **Prostorne zvučne ikonice**: na stereo zvučnicima i slušalicama trenutak dolazi sa strane svog prozora ili predmeta (obaveštenje gore desno, spuštanje odande gde si spustio); u Sobi 2.5D od svog predmeta (797, 1249) | Podešavanja › Zvuk › *Sa strane prozora* | SonicFinder (1989); Windows Sonic i Apple prostorni zvuk (2017, 2020) |
| 1473 | (**kodirano** osim vibracije džojpeda, runda 87: `KLIKOVI`; REAL-PC-TEST 4fl) **Zvučna haptika**: vrlo kratki, meki klikovi umesto dodira: kraj klizača, prilepljen prozor, korak točkića, dugo držanje (1413) i proba pre klika (1419); uz vibraciju na džojpedu koji je ima (USB HID) | Podešavanja › Zvuk › *Klikovi koje osetiš* | točkić iPoda (Apple, 2001); haptički zupci (džojpedi, telefoni) |
| 1474 | (**kodirano**, runda 87: reči na stolu, `SOUNDFONT SAY ON`, posebne jačine; REAL-PC-TEST 4fl) **Zvuk za pristupačnost**: svaki trenutak može i da se vidi na ekranu (bljesak iz ACCESS SOUNDS, korak 150); govorni režim čita trenutke ("kopirano, 3 fajla") malim glasom iz `GOVORI`; posebna jačina za trenutke, muziku i glas | ACCESS SOUND ON SCREEN; Podešavanja › Pristupačnost › Zvuk | Amigin `say` (1985); Windows Narrator (2000); WCAG (W3C) |
| 1475 | **Zvuk kao unos (1.1)**: pljesak ili zvižduk pušta ili zaustavlja muziku u Hi Fi Sound Box-u, nivo mikrofona kao merač "reci nešto", glasovne komande uz offline Neo asistenta kasnije (668 do 672, 1.2) | Hi Fi Sound Box › *Pljesak za pauzu*; `LISTEN CLAP ON` | Clapper (1985); daljinski upravljači hi-fi uređaja |

### Pravila

- **Prvo tišina.** Svaki font dolazi sa trenucima na mirnoj jačini; trenuci su isključeni u profilima *Tiho*, *Sastanak* i *Fokus*, i ništa ne pišti dok korisnik ne izabere font (kao `SOUNDSET OFF` danas).
- **Sve u prozoru.** Svaki korak ima svoju stranu u Podešavanjima ili stavku u Brzom panelu i stavku u padajućem meniju; Neo DOS i Neo BASIC imaju iste reči.
- **Samo naši zvuci.** Nijedan zvuk uzet iz drugih sistema; CC0 ili naši snimci, sa licencom u `font.txt`.
- **Lako na vrhu, moć ispod.** Krajnji korisnik: izabere font koji prati izgled. Napredni korisnik: menja pojedinačne trenutke, pravi font, izvozi ga.

## Koliko je veliko

| Deo | Koraci | Verzija | Procena |
| --- | --- | --- | --- |
| A, zvučni font, trenuci, biblioteka, paketi za sve izglede, uređivač | 1466 do 1470 | 1.0 | oko 9 č-m |
| B, ambijent, prostorne zvučne ikonice, zvučna haptika, zvuk za pristupačnost | 1471 do 1474 | 1.0 (kraj, uz 797) | oko 4,5 č-m |
| B, zvuk kao unos | 1475 | 1.1 | oko 1,5 č-m |

## Odgovori vlasnika (30. decembar 2026)

| # | Pitanje | Odgovor |
| --- | --- | --- |
| P1 | Ime: *Zvučni font* (EN *Sound font*) ili *Zvučni paket* (EN *Sound pack*)? | **Zvučni font** (EN *Sound font*) |
| P2 | Da li svaki novi izgled dobija svoj font od starta (pravilo kao "svaki izgled ima svoj set ikona")? | **Da, pravilo**: svaki izgled ima svoj zvučni font, *Neo Srebro* popunjava trenutke koji fale |
| P3 | Ambijentalni zvuk u 1.0 ili u 1.1? | **1.0** (kraj), podrazumevano isključen |
| P4 | Zvuk kao unos (pljesak, zvižduk) u 1.1 ili u 1.2 uz asistenta? | **Da**: 1.1 za pljesak i nivo, glas u 1.2 |
| P5 | Od čega je font Korenja? | **Od naših i vlasnikovih zvukova**; nema paketa izdavača ni odobrenja koje se traži. Tema Legalizuj ostaje kao kutak **18+** sa linkom ka kompilaciji ([RASTA-THEME.sr.md](RASTA-THEME.sr.md)) |
