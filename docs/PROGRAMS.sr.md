# Radni sto i osnovni programi: uputstvo

[English](PROGRAMS.md)

Pisano uputstvo za Neo radni sto i osnovne programe (korak 734). Svaka strana ovde je ista ona koju **F1** pokazuje za prozor u prvom planu i koju Neo DOS `HELP <program>` ispisuje: ovaj fajl se pravi iz istog izvora (`user/neodos/src/progdocs.rs`) skriptom `scripts/make-program-manual.py`, pa se nikad ne razlikuju. Puno uputstvo po programu (vodič i referenca) je korak 735 u 1.1.

| # | Programi | Šta je |
| --- | --- | --- |
| 1 | Neo DOS | Komandna linija Nea: sve što radi radni sto, ovde se kuca rečima, na srpskom ili engleskom. |
| 2 | Radni sto | Prozori, Traka dole, meni gore i Dijana: odatle se sve pokreće. |
| 3 | Kalkulator | Pločica na stolu za brz račun. |
| 4 | Domar | Ko radi i koliko: zadaci, procesor, temperatura; drži ili pusti program. |
| 5 | Fioka | Fajlovi jednog diska kao ikone, napravljene od samih fajlova. |
| 6 | Neo SysInfo i Merač | Brzina ovog računara prema Pi 5, Zen 2 i Intel računarima; Merač pokazuje VRAM, RAM i disk. |
| 7 | Hi Fi Sound Box › Talas | Uređivač zvuka: seci, utišaj, pojačaj, odjek, markeri i regioni. |
| 8 | Testerski sto | Spisak test zadataka ovog ISO-a, sa Prošlo / Palo / Preskočeno i izvozom. |
| 9 | Obnova | Osvežava instalirani Neo sa fleša: pokaže šta je novo, jedno dugme, i povratak na raniju verziju. |
| 10 | Zaključan ekran | Prekriva sto dok nisi tu; PIN otključava, a nijedan program ne vidi šta kucaš. |
| 11 | Pero | Program za pisanje: tekst, Markdown i HTML, izvoz u PDF, EPUB i HTML. |
| 12 | Soba 2.5D | Fascikla kao soba: fajlovi su predmeti na podu (sveska, ram, ploča, rolna filma, kutija). |
| 13 | NeoFilm | Mala montažna soba: klipovi u nizu, rez, naslov i muzika, izvoz za Shotcut. |
| 14 | Hi Fi Sound Box | Muzika u jednom prozoru sa pet soba: slušaj, uredi, pravi, snimaj, zvuci sistema. Pamti gde si stao. |
| 15 | Produkcija | Pravi muziku: 4 do 16 traka sa paternima, pesma do 64 takta i mikser; izvozi WAV, trake i MIDI. |
| 16 | Kofer (SUITCASE) | Navike sa starog računara u Neo-u: miš, tasteri, sat, slika na stolu, prikačeni programi, obeleživači. |
| 17 | Bluetooth (BLUETOOTH) | Bežični miševi, tastature, slušalice i telefoni: uparivanje sa brojem, zvuk, fajlovi u oba smera uz pitanje. |
| 18 | Formati dokumenata (FILTERS) | Šta Pero čita i piše: Word, ODT, RTF i stari dokumenti (QL Quill, WordStar, Amiga); svaki se može isključiti. |
| 19 | Fontovi (FONTS) | Svi fontovi za Pero, svaki napisan sobom: obično, masno, koso i oboje. |
| 20 | Grafikon (CHART) | Od male tabele pravi pitu, trake, stubove ili liniju, za Pero ili kao sliku PNG i SVG. |
| 21 | Stara pisma (CHARSET) | Nalazi tekstove u starim kodnim stranama (YUSCII, DOS, Windows, Mac) i pravi od njih UTF-8. |
| 22 | Snaps | USB kamera: fotografija, kratak film, stop-motion, ubrzani snimak i list sveske ispravljen u JPEG. |
| 23 | Sonic Catcher | Snima zvuk: mikrofon, linijski ulaz ili USB mikrofon, u WAV; merači, talas i spisak snimaka. |
| 24 | Zvučni fontovi | Zvuk za svaki od 40 trenutaka sistema: font po izgledu, ili tvoj iz uređivača. |
| 25 | Uređivač ikona | Menja boje seta ikona i uzima pojedine ikone iz drugih setova; sto i Fioka se menjaju odmah. |
| 26 | Lekcije | Kratke lekcije za programe, sa karticom koja stoji pored programa i proverava korak. |
| 27 | Birač boja | Jedan birač boja za ceo Neo: klizači, pirotski ćilim, boje ikona, skorašnje boje i pipeta. |
| 28 | Tastatura na ekranu | Kucanje samo mišem, prekidačem ili pokazivačem glavom, u bilo koji program: US, srpska latinica i ćirilica, sa predlozima reči. |
| 29 | Tastatura i miš | Tasteri i miš po tvojoj ruci: spori i odbojni tasteri, ponavljanje, miš sa brojčane tastature, brzina, leva ruka, dupli klik, točkić. |
| 30 | Podešeno za ovaj PC | Meri devet poslova na tvom računaru i čuva najbrži način za svaki; ostaje samo ono što je bar 10 % brže. |
| 31 | DreamCatcher beleške | Brza beleška sa bilo kog mesta; beleške su običan tekst na tvom disku. |
| 32 | Danas | Zadaci za danas i fajlovi na kojima si radio, na jednom mestu. |
| 33 | Neo BASIC | Programski jezik ugrađen u Neo: naredbe na srpskom i engleskom, a Neo DOS i programi su mu na dohvat ruke. |
| 34 | Podešavanja | Sva podešavanja na jednom mestu, po grupama; pretraga razume i reči iz Windowsa, Mac-a i Amige. |
| 35 | Tablica | Male tabele sa formulama iz fajlova .csv i .xlsx. |
| 36 | Arena 22 | Borba robota iz kokpita: Beograd na vodi 2126, tri runde, miš i tasteri. |
| 37 | Putnik | Neov pregledač. Danas otvara prozor O Putniku i pamti linkove; veb strane dolaze uz Linux kutiju. |

## 1. Neo DOS

Komandna linija Nea: sve što radi radni sto, ovde se kuca rečima, na srpskom ili engleskom.

- **Zasnovano na:** Neo kod (Rust); ugledano na AmigaDOS 1.3 do 3.1 (Commodore, 1985 do 1994).
- **Tasteri:** Gore i Dole: ranije naredbe; Tab: dopuna; Ctrl+X: briše red; točkić: unazad.
- **Nalazi se sa:** F1, `HELP NEODOS`

Prve tri stvari:

1. DIR pokazuje fajlove, CD DH0: menja mesto.
2. HELP TOPICS: teme pomoći; <NAREDBA> ? daje šablon.
3. Klik na red pa klik na drugi red kopira tekst; Ctrl+V ga kuca (CLIP).

## 2. Radni sto

Prozori, Traka dole, meni gore i Dijana: odatle se sve pokreće.

- **Zasnovano na:** Neo kod; ugledano na Workbench (Amiga, 1985) i klasični Mac (1984).
- **Tasteri:** Win+Tab, Win+H, Win+W, Win+F, Win+M, Win+E; F1: pomoć za prozor ispred.
- **Nalazi se sa:** F1, `HELP DESK`

Prve tri stvari:

1. Win taster sam otvara Neo meni.
2. Win+L menja izgled; Win+Shift+L zaključava ekran.
3. Desni klik na sto ili prozor daje meni.

## 3. Kalkulator

Pločica na stolu za brz račun.

- **Zasnovano na:** Neo kod; ugledano na Calculator (Mac, 1984).
- **Tasteri:** Miš.
- **Nalazi se sa:** F1, `HELP CALCULATOR`

Prve tri stvari:

1. Klik na cifre i znake, = daje rezultat.
2. C briše.
3. Pomeri pločicu prevlačenjem.

## 4. Domar

Ko radi i koliko: zadaci, procesor, temperatura; drži ili pusti program.

- **Zasnovano na:** Neo kod; ugledano na Exec (AmigaOS, 1985) i BeOS Deskbar (1996).
- **Tasteri:** Win+Shift+Esc: kontrolna tabla (kasnije); u Neo DOS-u TASKS, FREEZE.
- **Nalazi se sa:** F1, `HELP CARETAKER`

Prve tri stvari:

1. Neo › Domar otvara prozor.
2. Drži / Idi zaustavlja i pušta program.
3. Zašto? kaže zašto je program spor.

## 5. Fioka

Fajlovi jednog diska kao ikone, napravljene od samih fajlova.

- **Zasnovano na:** Neo kod; ugledano na Workbench fioke (Amiga, 1985).
- **Tasteri:** Strelice biraju; H (F3) skriveni; N (F4) beleške; L veza; desni klik meni; Esc nazad u Neo DOS.
- **Nalazi se sa:** F1, `HELP DRAWER`

Prve tri stvari:

1. DRAWER DH0: GO otvara fioku sa tasterima i mišem.
2. Klik bira ikonu, drugi klik ili Enter je otvara.
3. DATATYPE <fajl> kaže šta je fajl.

## 6. Neo SysInfo i Merač

Brzina ovog računara prema Pi 5, Zen 2 i Intel računarima; Merač pokazuje VRAM, RAM i disk.

- **Zasnovano na:** Neo kod; ugledano na SysInfo (Amiga, Nic Wilson, 1990-e).
- **Tasteri:** Miš.
- **Nalazi se sa:** F1, `HELP SYSINFO`

Prve tri stvari:

1. Neo › Neo SysInfo.
2. BENCH meri, BENCH SAVE čuva rezultat.
3. AVAIL pokazuje memoriju na Amiga način.

## 7. Hi Fi Sound Box › Talas

Uređivač zvuka: seci, utišaj, pojačaj, odjek, markeri i regioni.

- **Zasnovano na:** neo-wave.library; ugledano na Audacity (2000) i Sound Forge (1993).
- **Tasteri:** Naredbe u Neo DOS-u; muziku pušta prozor Hi Fi Sound Box (SOUNDBOX).
- **Nalazi se sa:** F1, `HELP TALAS`

Prve tri stvari:

1. TALAS OPEN <fajl.wav> ili SAMPLES MAKE pa SAMPLES kick.
2. TALAS VIEW, PLAY, CUT, UNDO.
3. TALAS SAVE <fajl.wav>.

## 8. Testerski sto

Spisak test zadataka ovog ISO-a, sa Prošlo / Palo / Preskočeno i izvozom.

- **Zasnovano na:** Neo kod; ugledano na Ubuntu Apport (2007).
- **Tasteri:** Naredbe u Neo DOS-u.
- **Nalazi se sa:** F1, `HELP TESTER`

Prve tri stvari:

1. TESTER TASKS.
2. TESTER PASS <n> ili FAIL <n>.
3. TESTER EXPORT na stik.

## 9. Obnova

Osvežava instalirani Neo sa fleša: pokaže šta je novo, jedno dugme, i povratak na raniju verziju.

- **Zasnovano na:** Neo kod; ugledano na Grunch (MorphOS, oko 2012).
- **Tasteri:** Neo › Obnova.
- **Nalazi se sa:** F1, `HELP RENEWAL`

Prve tri stvari:

1. Stavi neo-update.tar (ili neo-update-delta.tar) na FAT32 stik.
2. OBNOVA pokazuje šta donosi.
3. OBNOVA URADI osvežava; OBNOVA NAZAD vraća.

## 10. Zaključan ekran

Prekriva sto dok nisi tu; PIN otključava, a nijedan program ne vidi šta kucaš.

- **Zasnovano na:** Neo kod; ugledano na MorphOS zaključavanje i Win+L u Windows XP (2001).
- **Tasteri:** Win+Shift+L; Win+L ostaje promena izgleda.
- **Nalazi se sa:** F1, `HELP LOCK`

Prve tri stvari:

1. LOCK PIN <pin> postavlja PIN.
2. Win+Shift+L zaključava.
3. PIN pa Enter otključava.

## 11. Pero

Program za pisanje: tekst, Markdown i HTML, izvoz u PDF, EPUB i HTML.

- **Zasnovano na:** Neo kod (Rust); Markdown po Džonu Gruberu (2004).
- **Tasteri:** Strelice, Home, End; F1 pomoć; PRIRUCNIK PERO, UCI PERO.
- **Nalazi se sa:** F1, `HELP QUILL`

Prve tri stvari:

1. PERO OTVORI <fajl.md> otvara prozor za pisanje.
2. Esc čuva i zatvara; Ctrl+S samo čuva.
3. PERO IZVEZI <fajl> PDF pravi PDF za štampu.

## 12. Soba 2.5D

Fascikla kao soba: fajlovi su predmeti na podu (sveska, ram, ploča, rolna filma, kutija).

- **Zasnovano na:** Neo kod (Rust) na biblioteci neo-25dgui; ugledano na SGI fsn (IRIX, 1992).
- **Tasteri:** Strelice, Enter, Backspace gore, F ravno; PRIRUCNIK SOBA, UCI SOBA, BENCH 25D.
- **Nalazi se sa:** F1, `HELP ROOM`

Prve tri stvari:

1. SOBA otvara Documents kao sobu.
2. Strelice biraju, Enter otvara (tekst u Peru).
3. F ili Esc: nazad na ravan sto.

## 13. NeoFilm

Mala montažna soba: klipovi u nizu, rez, naslov i muzika, izvoz za Shotcut.

- **Zasnovano na:** Neo kod (Rust); projekat je tekst, izvoz MLT XML; ugledano na Premiere Elements (Adobe, 2004) i Shotcut (2011).
- **Tasteri:** Tab, strelice, Enter, S, Del, Razmak, miš; T naslov, G vodič, M tiša muzika; F1 pomoć; FILM ENGINE; PRIRUCNIK FILM, UCI FILM.
- **Nalazi se sa:** F1, `HELP FILM`

Prve tri stvari:

1. FILM otvara prozor; levo su klipovi iz DH0:Videos/ i DH0:Music/.
2. Enter stavlja klip na traku; Tab vodi na traku, S seče.
3. Ctrl+E piše .mlt za Shotcut; Esc čuva i zatvara.

## 14. Hi Fi Sound Box

Muzika u jednom prozoru sa pet soba: slušaj, uredi, pravi, snimaj, zvuci sistema. Pamti gde si stao.

- **Zasnovano na:** Neo kod (Rust), neo-wave.library; ugledano na 3DO CD Player (1993), CDTV (1991) i CD32 (1993).
- **Tasteri:** Alt+1 do 5 sobe, Alt+Q reci mu, Alt+W prostor; strelice, Enter, Razmak, N, P, S, / traži, E uredi, miš; F1, F2 priručnik, V omot ili spektar, Q kvalitet, R radio; SOUNDBOX SKIN; PRIRUCNIK SOUNDBOX, UCI SOUNDBOX.
- **Nalazi se sa:** F1, `HELP SOUNDBOX`

Prve tri stvari:

1. SOUNDBOX (i GRAMOFON) otvara prozor sa muzikom iz DH0:Music/: WAV, FLAC, MP3, OGG i Opus; SOUNDBOX <pesma> odmah pušta.
2. Strelice biraju, Enter pušta, Razmak pauzira, / traži, E otvara pesmu za sečenje.
3. Esc pamti mesto; sledeći put Enter nastavlja.

## 15. Produkcija

Pravi muziku: 4 do 16 traka sa paternima, pesma do 64 takta i mikser; izvozi WAV, trake i MIDI.

- **Zasnovano na:** Neo kod (Rust), neo-studio.library; ugledano na FL Studio (1997), LMMS (2004) i Amiga trekere (1987).
- **Tasteri:** 1 2 3, Razmak, Tab, strelice, Enter, , . + -, N B D X, I T M K L G, V, Q W, U, O S E, miš; F1 pomoć, F2 priručnik; PRODUKCIJA NEW, SET, EXPORT, IMPORT; UCI PRODUKCIJA.
- **Nalazi se sa:** F1, `HELP PRODUCTION`

Prve tri stvari:

1. PRODUKCIJA DEMO otvara gotov čoček u 9/8.
2. Razmak pušta, klik stavlja ili skida notu, Tab menja traku.
3. 1 note, 2 pesma, 3 mikser; S čuva, E izvozi.

## 16. Kofer (SUITCASE)

Navike sa starog računara u Neo-u: miš, tasteri, sat, slika na stolu, prikačeni programi, obeleživači.

- **Zasnovano na:** Neo kod, neo-suitcase.library; ugledano na Windows Easy Transfer (Microsoft, 2007) i Migration Assistant (Apple, 2003).
- **Tasteri:** Strelice, Razmak, Enter, A, U, O, F, S, miš, desni klik; F1 pomoć; SUITCASE UNPACK PRETEND, ALL, ONLY; DESKPIC <fajl>.
- **Nalazi se sa:** F1, `HELP SUITCASE`

Prve tri stvari:

1. S stavlja skript na stik; na starom Windows-u dupli klik na Pack.cmd.
2. F nađe kofer; Razmak bira šta hoćeš.
3. Enter počinje, U vraća kako je bilo.

## 17. Bluetooth (BLUETOOTH)

Bežični miševi, tastature, slušalice i telefoni: uparivanje sa brojem, zvuk, fajlovi u oba smera uz pitanje.

- **Zasnovano na:** Neo kod, neo-bluetooth.library, po javnoj Bluetooth Core specifikaciji (Bluetooth SIG).
- **Tasteri:** Strelice, Enter, S, D, F, O, T, R, U, W, Y, N, desni klik; BLUETOOTH LIST, SCAN, PAIR 1, SEND <fajl>; SOUND OUT BLUETOOTH; UCI TELEFON.
- **Nalazi se sa:** F1, `HELP BLUETOOTH`

Prve tri stvari:

1. Drži taster za uparivanje na uređaju, u prozoru pritisni S.
2. Izaberi uređaj, Enter; na tastaturi otkucaj prikazan broj.
3. Intel adapteru treba fajl: ime piše u prozoru, stavi ga na stik, W.

## 18. Formati dokumenata (FILTERS)

Šta Pero čita i piše: Word, ODT, RTF i stari dokumenti (QL Quill, WordStar, Amiga); svaki se može isključiti.

- **Zasnovano na:** Neo kod, neo-office.library; ugledano na Amiga datatypes (1992) i dodatke AbiWord-a (1998).
- **Tasteri:** Strelice, Enter, A dodaj, Del ukloni svoj, miš, desni klik; FILTERS LIST, ON, OFF, ADD, REMOVE, TEST <fajl>.
- **Nalazi se sa:** F1, `HELP FILTERS`

Prve tri stvari:

1. Dupli klik na .rtf ili stari dokument otvara ga u Peru.
2. Stari dokument nastavlja kao .odt; original se ne menja.
3. FILTERS pokazuje spisak; Enter uključuje i isključuje.

## 19. Fontovi (FONTS)

Svi fontovi za Pero, svaki napisan sobom: obično, masno, koso i oboje.

- **Zasnovano na:** Neo kod, neo-font.library; fontovi su slobodni: Noto, PT, Liberation, DejaVu i drugi (FONTS:LICENCES.txt).
- **Tasteri:** Strelice, + i - veličina, S sistem, N ikone, D dokumenti, O Neo DOS, L sve kao izgled; FONTS SET ICONS "PT Sans" 9, TEXT 1..8, LIST, CHECK, VIEW, INSTALL, STAR, SHAPE. Zvezdica (*): omiljeni.
- **Nalazi se sa:** F1, `HELP FONTS`

Prve tri stvari:

1. Strelice ili klik biraju font; desno je kako izgleda.
2. Dole su Sistem, Natpisi ikona, Dokumenti i Neo DOS: dugme stavlja izabrani font.
3. Dva klika na svoj .ttf u Fioci, pa Instaliraj.

## 20. Grafikon (CHART)

Od male tabele pravi pitu, trake, stubove ili liniju, za Pero ili kao sliku PNG i SVG.

- **Zasnovano na:** Neo kod, neo-chart.library; brojevi ostaju u samoj slici (PNG), pa se grafikon opet otvara.
- **Tasteri:** Strelice, Enter, Tab; Ctrl+V tabela, Ctrl+N nov red, Ctrl+D briše red, Ctrl+G pa P T S L vrsta, Ctrl+S gotovo; CHART troskovi.csv PIE TITLE "Maj" TO maj.svg.
- **Nalazi se sa:** F1, `HELP CHART`

Prve tri stvari:

1. Ukucaj ime, Enter, broj, Enter; slika se menja uz kucanje.
2. Gore izaberi pitu, trake, stubove ili liniju i upiši naslov.
3. Gotovo ga stavlja u dokument ili pita gde da ga sačuva.

## 21. Stara pisma (CHARSET)

Nalazi tekstove u starim kodnim stranama (YUSCII, DOS, Windows, Mac) i pravi od njih UTF-8.

- **Zasnovano na:** Neo kod, neo-locale.library; ugledano na uchardet (freedesktop.org, 2015) i CharsetConvert (MorphOS).
- **Tasteri:** Strelice, Enter, A, K, F, miš, desni klik; F1 pomoć; CHARSET GUESS, FIX … AS, FIX ALL, LIST; CHARSETCONVERT.
- **Nalazi se sa:** F1, `HELP CHARSET`

Prve tri stvari:

1. CHARSET otvara prozor sa spiskom starih tekstova.
2. Čitaj uzorak: ako su č, ć, š i ž dobri, Enter.
3. Stari fajl ostaje pored novog, kao .old.

## 22. Snaps

USB kamera: fotografija, kratak film, stop-motion, ubrzani snimak i list sveske ispravljen u JPEG.

- **Zasnovano na:** Neo kod, neo-snaps.library; ugledano na Photo Booth (Apple, 2005) i Cheese (GNOME, 2007).
- **Tasteri:** 1-5, Razmak, T M O Q, G U P S N R A, E, W F Tab Enter, strelice, V X C, miš; F1 pomoć, F2 priručnik; SNIMKE SLIKAJ, FILM, UBRZANO, LIST, SPISAK; UCI SNAPS.
- **Nalazi se sa:** F1, `HELP SNAPS`

Prve tri stvari:

1. SNIMKE (Win+Shift+C) otvara prozor; dozvoli kameru sa D.
2. 1 do 5 biraju šta radiš, Razmak je okidač.
3. Sve je u DH0:Documents/Snaps/ i ne ide nigde drugde.

## 23. Sonic Catcher

Snima zvuk: mikrofon, linijski ulaz ili USB mikrofon, u WAV; merači, talas i spisak snimaka.

- **Zasnovano na:** Neo kod (Rust); ugledano na AudioMaster (Amiga, 1987), Sound Recorder (Windows, 1990) i kasetofone.
- **Tasteri:** R, Razmak, I, K, + -, W, L, E, B, X, strelice, miš; F1 pomoć, F2 priručnik; UHVATI SPISAK, SA, PROBA, U, KVALITET, POJACANJE, CEKAJ; UCI CATCHER.
- **Nalazi se sa:** F1, `HELP CATCH`

Prve tri stvari:

1. UHVATI otvara prozor; I bira ulaz, + i - pojačanje.
2. R počinje i završava snimak, Razmak ga pušta.
3. L pravi glasniju kopiju, E otvara snimak u Talasu.

## 24. Zvučni fontovi

Zvuk za svaki od 40 trenutaka sistema: font po izgledu, ili tvoj iz uređivača.

- **Zasnovano na:** Neo kod, neo-sound.library; ugledano na earcons (1989) i SonicFinder (Apple Macintosh, 1989).
- **Tasteri:** Strelice, P, N, X, V, W, R, U, S, E, miš; F1 pomoć, F2 priručnik; PRIRUCNIK ZVUCNIFONT, UCI ZVUCNIFONT.
- **Nalazi se sa:** F1, `HELP SOUNDFONT`

Prve tri stvari:

1. SOUNDFONT USE AUTO, ili Podešavanja › Zvuk › Prati izgled.
2. ZVUCNIFONT UREDI otvara prozor sa svim trenucima.
3. S čuva tvoj font u SOUNDS: i pali ga.

## 25. Uređivač ikona

Menja boje seta ikona i uzima pojedine ikone iz drugih setova; sto i Fioka se menjaju odmah.

- **Zasnovano na:** Neo kod; ugledano na IconEdit (AmigaOS 2.0, 1990) i MagicWB (1992).
- **Tasteri:** Levo i desno: ikona; Tab: boja; T: iz drugog seta; O: iz svog; Esc zatvara.
- **Nalazi se sa:** F1, `HELP ICONS`

Prve tri stvari:

1. Klikni boju seta, pa novu boju.
2. C otvara birač boja sa pipetom.
3. S čuva kao tvoj set; F vraća fabričke boje.

## 26. Lekcije

Kratke lekcije za programe, sa karticom koja stoji pored programa i proverava korak.

- **Zasnovano na:** Neo kod; ugledano na AmigaTutor (Commodore, 1985) i HyperCard stekove (Apple, 1987).
- **Tasteri:** Strelice i Enter: izbor; 1 do 9: lekcija; Esc: nazad.
- **Nalazi se sa:** F1, `HELP LESSONS`

Prve tri stvari:

1. Enter otvara lekciju.
2. P je probaš u samom programu.
3. Na kartici: Proveri, pa Dalje.

## 27. Birač boja

Jedan birač boja za ceo Neo: klizači, pirotski ćilim, boje ikona, skorašnje boje i pipeta.

- **Zasnovano na:** Neo kod; ugledano na birač boja iz MUI 4 (MorphOS, 2005) i pipetu Deluxe Paint-a (1985).
- **Tasteri:** Gore i dole: klizač; levo i desno: vrednost; K: upiši kod; U: prethodna; O: suprotna; Esc zatvara.
- **Nalazi se sa:** F1, `HELP COLOUR`

Prve tri stvari:

1. Klikni boju ili pomeri klizač.
2. P, pa klik bilo gde na stolu: uzima tu boju.
3. Enter uzima boju; kod je u ostavi, Ctrl+V ga kuca.

## 28. Tastatura na ekranu

Kucanje samo mišem, prekidačem ili pokazivačem glavom, u bilo koji program: US, srpska latinica i ćirilica, sa predlozima reči.

- **Zasnovano na:** Neo kod; ugledano na GOK (GNOME, 2003) i On-Screen Keyboard (Windows 2000).
- **Tasteri:** OSK ON, OFF, TOP, BOTTOM, DWELL 900; Shift, Ctrl, Alt i Win važe za sledeći taster; taster US/SR/СР menja raspored.
- **Nalazi se sa:** F1, `HELP OSK`

Prve tri stvari:

1. Otvori Brzi panel (Win+A) i klikni Tastatura na ekranu.
2. Klikni nekoliko slova, pa predloženu reč iznad njih.
3. Bez klika: Podešavanja › Pristupačnost › Taster se kuca zadržavanjem.

## 29. Tastatura i miš

Tasteri i miš po tvojoj ruci: spori i odbojni tasteri, ponavljanje, miš sa brojčane tastature, brzina, leva ruka, dupli klik, točkić.

- **Zasnovano na:** Neo kod; ugledano na Easy Access (Mac System 6, 1988), AccessDOS (IBM i Trace Center, 1990-ih) i Input Preferences (Amiga, 1985).
- **Tasteri:** Strelice: izbor i vrednost; ACCESS SLOW 300, ACCESS BOUNCE 200, ACCESS MOUSEKEYS ON, KEYREPEAT 400 30, MOUSE SPEED 5; Esc zatvara.
- **Nalazi se sa:** F1, `HELP HANDS`

Prve tri stvari:

1. Klikni + ili - pored onoga što ti smeta.
2. Probaj odmah dole: kucaj, pa dupli klik.
3. F8 vraća sve kako je bilo na početku.

## 30. Podešeno za ovaj PC

Meri devet poslova na tvom računaru i čuva najbrži način za svaki; ostaje samo ono što je bar 10 % brže.

- **Zasnovano na:** Neo kod; ugledano na SetPatch (AmigaOS, 1980-ih) i ATLAS (Univerzitet Tenesi, 1990-ih).
- **Tasteri:** T, U, V, Esc; UGODI SHOW, UGODI TEST DISK, UGODI PATH.
- **Nalazi se sa:** F1, `HELP TUNE`

Prve tri stvari:

1. Izmeri: traje nekoliko sekundi.
2. Koristi: čuva najbrže načine za ovaj računar.
3. Vrati: svuda običan način.

## 31. DreamCatcher beleške

Brza beleška sa bilo kog mesta; beleške su običan tekst na tvom disku.

- **Zasnovano na:** Neo kod; ugledano na Sidekick (Borland, 1984) i ToDo (AmigaOS, 1990-ih).
- **Tasteri:** Win+D: nova beleška; NOTE DONE <n>: gotova; NOTE FIND <reč>: traži.
- **Nalazi se sa:** F1, `HELP NOTES`

Prve tri stvari:

1. Win+D, otkucaj misao, Enter.
2. ZABELEZI bez reči pokazuje beleške.
3. POMOZI BELESKE DODAJ stavlja one sa datumom u Danas.

## 32. Danas

Zadaci za danas i fajlovi na kojima si radio, na jednom mestu.

- **Zasnovano na:** Neo kod; ugledano na Things (Cultured Code, 2009) i Lotus Agenda (1988).
- **Tasteri:** Pomoć uz tekst (F8 u Peru) šalje rokove ovde.
- **Nalazi se sa:** F1, `HELP TODAY`

Prve tri stvari:

1. DANAS pokazuje listu.
2. DANAS DODAJ predaj izveštaj do petka
3. DANAS GOTOVO 1 skida prvi zadatak.

## 33. Neo BASIC

Programski jezik ugrađen u Neo: naredbe na srpskom i engleskom, a Neo DOS i programi su mu na dohvat ruke.

- **Zasnovano na:** Neo kod; ugledano na AMOS (1990), SuperBASIC (Sinclair QL, 1984) i Galaksija BASIC (1983).
- **Tasteri:** Ctrl+C prekida program; BASIC SHOW <fajl> SR|EN menja jezik reči.
- **Nalazi se sa:** F1, `HELP BASIC`

Prve tri stvari:

1. BASIC PRINT 2+2 radi jedan red.
2. BASIC <fajl.bas> pokreće program.
3. Posle greške otkucaj HELP: objasni je.

## 34. Podešavanja

Sva podešavanja na jednom mestu, po grupama; pretraga razume i reči iz Windowsa, Mac-a i Amige.

- **Zasnovano na:** Neo kod; ugledano na Prefs (AmigaOS 2.0, 1990) i System Preferences (Mac OS X, 2001).
- **Tasteri:** Strelice i Enter: grupa; Esc: nazad. ENVARC RESTORE vraća staru vrednost.
- **Nalazi se sa:** F1, `HELP PREFS`

Prve tri stvari:

1. Win+zarez otvara podešavanja programa ispred.
2. Klikni grupu, pa prekidač: važi odmah.
3. PREFS FIND <reč> nalazi podešavanje.

## 35. Tablica

Male tabele sa formulama iz fajlova .csv i .xlsx.

- **Zasnovano na:** Neo kod; ugledano na VisiCalc (1979) i TurboCalc (Amiga, 1993).
- **Tasteri:** SHEET ? daje šablon; PERO otvara .csv kao tekst.
- **Nalazi se sa:** F1, `HELP SHEET`

Prve tri stvari:

1. SHEET <fajl> pokazuje tabelu.
2. SHEET <fajl> CELL B2 pokazuje ćeliju i njenu formulu.
3. SHEET <fajl> SAVE <novi.xlsx> čuva u drugom obliku.

## 36. Arena 22

Borba robota iz kokpita: Beograd na vodi 2126, tri runde, miš i tasteri.

- **Zasnovano na:** Neo kod na neo-3dgui.library, sopstvena fizika; ugledano na Trex Warrior (Amiga, 1991).
- **Tasteri:** Točkić ili 1 do 5 menja oružje; rakete: drži pa pusti. K upravljanje, F fizika, H savet, M zvuk. Posle runde: strelice ili klik označe, Enter uzima, R izvlači ponovo, T proba novo oružje. Zidovi, kolonada i prozori se ruše; bure gori koliko pokazuje krug. ARENA22 OPTIONS pokazuje kako je podešeno.
- **Nalazi se sa:** F1, `HELP ARENA`

Prve tri stvari:

1. Pokreni: ARENA22, pa Enter.
2. W A S D vozi, miš okreće, levi taster puca.
3. Esc pauzira i vraća pokazivač; Esc još jednom izlazi.

## 37. Putnik

Neov pregledač. Danas otvara prozor O Putniku i pamti linkove; veb strane dolaze uz Linux kutiju.

- **Zasnovano na:** Neo ljuska oko WebKit-a (kasnije); ime po sondama Voyager (NASA, 1977).
- **Tasteri:** Link sa Peru vidiš celim pre otvaranja.
- **Nalazi se sa:** F1, `HELP VOYAGER`

Prve tri stvari:

1. PUTNIK pokazuje platinastu kuglu.
2. BOOKMARKS IMPORT <fajl> uvozi obeleživače.
3. BOOKMARKS FIND <reč> ih pretražuje.

Inspirisano: priručnik za Amiga Workbench (Commodore, 1985), Macintosh owner's guide (Apple, 1984); srpski ugao: *Računari u vašoj kući* (Galaksija, 1984).
