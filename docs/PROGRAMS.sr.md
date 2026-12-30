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
| 7 | Gramofon › Talas | Uređivač zvuka: seci, utišaj, pojačaj, odjek, markeri i regioni. |
| 8 | Testerski sto | Spisak test zadataka ovog ISO-a, sa Prošlo / Palo / Preskočeno i izvozom. |
| 9 | Obnova | Osvežava instalirani Neo sa fleša: pokaže šta je novo, jedno dugme, i povratak na raniju verziju. |
| 10 | Zaključan ekran | Prekriva sto dok nisi tu; PIN otključava, a nijedan program ne vidi šta kucaš. |
| 11 | Pero | Program za pisanje: tekst, Markdown i HTML, izvoz u PDF, EPUB i HTML. |
| 12 | Soba 2.5D | Fascikla kao soba: fajlovi su predmeti na podu (sveska, ram, ploča, rolna filma, kutija). |
| 13 | NeoFilm | Mala montažna soba: klipovi u nizu, rez, naslov i muzika, izvoz za Shotcut. |
| 14 | Gramofon · Disk | CD plejer na stolu: disk koji se vrti, spisak pesama, velika dugmad; pamti gde si stao. |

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
- **Tasteri:** Miš; X zatvara.
- **Nalazi se sa:** F1, `HELP DRAWER`

Prve tri stvari:

1. DRAWER DH0: otvara fioku.
2. Dupli klik otvara fajl.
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

## 7. Gramofon › Talas

Uređivač zvuka: seci, utišaj, pojačaj, odjek, markeri i regioni.

- **Zasnovano na:** neo-wave.library; ugledano na Audacity (2000) i Sound Forge (1993).
- **Tasteri:** Naredbe u Neo DOS-u; muziku pušta prozor Gramofona (GRAMOFON).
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

## 14. Gramofon · Disk

CD plejer na stolu: disk koji se vrti, spisak pesama, velika dugmad; pamti gde si stao.

- **Zasnovano na:** Neo kod (Rust), neo-wave.library; ugledano na 3DO CD Player (1993), CDTV (1991) i CD32 (1993).
- **Tasteri:** Gore, dole, Enter, Razmak, N, P, S, levo, desno (5 s), miš; F1 pomoć, F2 priručnik; GRAMOFON SKIN; PRIRUCNIK GRAMOFON, UCI GRAMOFON.
- **Nalazi se sa:** F1, `HELP GRAMOPHONE`

Prve tri stvari:

1. GRAMOFON otvara prozor sa WAV fajlovima iz DH0:Music/.
2. Strelice biraju, Enter pušta, Razmak pauzira.
3. Esc pamti mesto; sledeći put Enter nastavlja.

Inspirisano: priručnik za Amiga Workbench (Commodore, 1985), Macintosh owner's guide (Apple, 1984); srpski ugao: *Računari u vašoj kući* (Galaksija, 1984).
