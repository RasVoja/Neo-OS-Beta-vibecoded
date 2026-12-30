# Pomoć i uputstvo: u sistemu, kao HTML i kao PDF

[English](HELP.md) · **Srpski** · Plan, 27. novembar 2026.

Vlasnik je tražio da uputstvo i pomoć budu što dostupniji: **u samom sistemu** kao grafičke poruke i slike interfejsa, i **van njega** kao HTML i PDF.

## Pročitaj vodič odmah

| | Srpski | English |
| --- | --- | --- |
| **Korisnički vodič, početna strana** | [guide/html-sr/index.html](../guide/html-sr/index.html) | [guide/html-en/index.html](../guide/html-en/index.html) |
| Ceo vodič kao jedan PDF | [NBPOS-vodic-sr.pdf](../guide/NBPOS-vodic-sr.pdf) | [NBPOS-guide-en.pdf](../guide/NBPOS-guide-en.pdf) |
| Beta priručnik radne površine | [neo-prirucnik-beta.html](html/sr/neo-prirucnik-beta.html) | [neo-manual-beta.html](html/en/neo-manual-beta.html) |
| Lista mogućnosti | [FEATURES.sr.html](../guide/html-sr/FEATURES.sr.html) | [FEATURES.html](../guide/html-en/FEATURES.html) |
| Igre | [GAMES.sr.html](../guide/html-sr/GAMES.sr.html) | [GAMES.html](../guide/html-en/GAMES.html) |
| Kreativni programi (NeoFilm, NeoPhoto, Album) | [CREATIVE-APPS.sr.html](../guide/html-sr/CREATIVE-APPS.sr.html) | [CREATIVE-APPS.html](../guide/html-en/CREATIVE-APPS.html) |
| Muzika | [MUSIC.sr.html](../guide/html-sr/MUSIC.sr.html) | [MUSIC.html](../guide/html-en/MUSIC.html) |
| Za decu | [KIDS.sr.html](../guide/html-sr/KIDS.sr.html) | [KIDS.html](../guide/html-en/KIDS.html) |
| Pokretačka slika i prvo paljenje | [BUILD-ISO.sr.html](../guide/html-sr/BUILD-ISO.sr.html) | [BUILD-ISO.html](../guide/html-en/BUILD-ISO.html) |
| Demoi sistema u pregledaču | [neo-demoi.html](html/sr/demo/neo-demoi.html) | [neo-demos.html](html/en/demo/neo-demos.html) |

HTML strane se otvaraju iz preuzete kopije repozitorijuma, iz foldera ili sa USB ključa, bez servera i bez mreže. Na GitHub-u prvo preuzmi repozitorijum kao ZIP, jer GitHub prikazuje HTML kao izvorni kod.

## Jedan izvor, tri oblika

Svaka strana pomoći piše se jednom, u Markdown-u, na engleskom i srpskom (`help/en/…`, `help/sr/…`), sa slikama pored. Korak u gradnji pravi sva tri oblika iz tog jednog izvora, pa se ne mogu razilaziti.

| Oblik | Za | Kako |
| --- | --- | --- |
| **U sistemu** | Svi, bez interneta, u trenutku kad zatreba | Program Pomoć i pomoć po kontekstu (ispod) |
| **HTML** | Čitanje u bilo kom pregledaču, na veb stranici, na drugom računaru | `scripts/build-docs.sh html`: jedna strana po temi, sadržaj i polje za pretragu, ne treba server, otvara se iz foldera ili sa USB ključa |
| **PDF** | Štampanje, slanje, čitanje na papiru | `scripts/build-docs.sh pdf`: ceo vodič kao jedna knjiga, sa sadržajem i slikama |

## U sistemu

1. **Taster pomoći.** Jedan taster (F1 i dugme u traci menija) otvara pomoć za ono što je na ekranu: prozor, dijalog, grešku.
2. **Grafičke poruke.** Umesto zida teksta, pomoć pokazuje **sliku pravog interfejsa** sa numerisanom strelicom ili okvirom na delu koji se objašnjava, i dva-tri kratka reda. Slike se snimaju iz pravog sistema probom (ispod), pa ne zastarevaju.
3. **„Pokaži mi”.** Gde je zadatak od nekoliko koraka, Pomoć može da pokaže na pravu kontrolu (okvir pulsira oko nje), korak po korak. Nikad ne klikće umesto korisnika.
4. **Dijana** čita nivo „Nagoveštaj” (kao u [KIDS.sr.md](KIDS.sr.md)) i upućuje na pravu stranu pomoći; ne ponavlja je.
5. **Poruke o grešci** nose NEO kod i vezu do strane pomoći za taj kod. U Lako režimu kod stoji iza „detalji za odrasle”.
6. **Obilazak pri prvom paljenju:** pet kratkih ekrana sa slikama, može da se preskoči, a ponovo je dostupan iz Pomoći.
7. **Jezik.** Pomoć prati jezik sistema i menja se sa njim dok sistem radi ([FEATURES.sr.md](FEATURES.sr.md)). Ako strana nema prevod, prikazuje engleski i to kaže.
8. **Uvek bez interneta.** Pomoć je deo slike sistema. Bez naloga, bez mreže.
9. **Pristupačnost.** Svaka slika ima tekstualni opis; strane rade sa čitačem ekrana i velikim profilom; ništa važno nije samo u slici.

## Tri sloja dubine

- **Brzi početak** (jedan ekran po programu): šta je, tri stvari koje ćete prvo raditi.
- **Korisničko uputstvo** (nekoliko strana po programu): zadaci, sa slikama.
- **Priručnik** (tehnički): prečice, formati, Neo DOS komande. Ovo je deo za iskusne.

## Lako na vrhu, snaga ispod

Pravilo vlasnika od 23. decembra 2026 (*„Ease of use, power is beneath”*, koraci 1211 do 1217 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md#verzije-10-i-11-lako-na-vrhu-snaga-ispod-koraci-1211-do-1217)) oblikuje svaku stranu pomoći i svaki tutorijal:

| Gde | Na vrhu (krajnji korisnik) | Ispod (napredni korisnik) |
| --- | --- | --- |
| Strana pomoći programa | *Lakši put*: jedan jednostavan ulaz, u tri koraka sa slikama | Okvir *Dublje* na kraju: prozor *Stručno…*, Neo DOS komanda, Neo BASIC naredba, fajl u `ENVARC:` |
| Brzi početak i korisničko uputstvo | Samo jednostavan put | Jedan red *Više u Priručniku* sa linkom |
| Priručnik | | Svaka opcija, filter, komanda i fajl, sa primerima |
| Tutorijali (prvi start, 758, 737) | Svaka lekcija prvo uradi zadatak na jednostavan način | Poslednja kartica svake lekcije, *Ispod haube*, pokazuje isti zadatak iz Neo DOS-a ili Neo BASIC-a; može da se preskoči |
| Prefs | Tri do pet izbora po strani | *Prikaži stručne opcije* dodaje stručne redove na mestu (korak 1217), *Prikaži kao tekst* otvara fajl |

Reči u pomoći: *Više…* i *Stručno…* (EN *More…* i *Expert…*), nikad „napredni režim” ili „pro režim”. Strana pomoći koja pokaže stručnu opciju pre jednostavnog puta je greška, isto kao program koji to uradi.

## Svaki program ima istu prvu stranu pomoći

„Na čemu je ovaj program zasnovan”, sa istim podacima kao „O programu” ([APP-NAMES.sr.md](APP-NAMES.sr.md)), pa „Kako početi”. Igre počinju sa „Kako se igra” ([GAMES.sr.md](GAMES.sr.md)).

## Pomoć i pretraga za ceo sistem (dodato 29. novembra 2026)

Vlasnikov cilj: pomoć i pretraga koje su **interaktivnije, privlačnije i intuitivnije**, lake za početnike, i rade na nivou **celog OS-a**, ne samo unutar dokumentacije.

- **Jedno polje za pretragu svega.** Win+Razmak (paleta komandi) i polje za pretragu programa Pomoć traže u jednom lokalnom indeksu (Nađi): strane pomoći, **stavke menija otvorenog programa**, **strane Podešavanja**, programe, Neo DOS komande, tvoje fajlove i strane „Ako prelazite sa…”. Rezultati su grupisani po vrsti: *Uradi* (podešavanje ili komanda menija, otvara se na licu mesta), *Nauči* (strana pomoći), *Pogledaj* (kratak video), *Otvori* (fajl ili program).
- **Pitaj svojim rečima, i rečima svog starog sistema.** Kad ukucaš *Control Panel*, *Start meni*, *Finder*, *Workbench*, *Prefs* ili *LOAD ""*, nađe se Neo stvar koja radi isti posao, uz red koji to kaže (*U NBPOS-u je to Podešavanja*). Radi bez mreže; razume greške u kucanju i reči latinicom, ćirilicom ili na engleskom.
- **„Pokaži mi” iz svakog rezultata.** Na rezultat koji je mesto na ekranu može da se pokaže: okvir pulsira oko pravog dugmeta, korak po korak, a korisnik sam klikne. Nikad ne klikće umesto korisnika.
- **Probaj bez straha.** Koraci tutorijala koji nešto menjaju rade u malom folderu za vežbu, pa početnik dok uči ne može da pokvari prave dokumente.
- Inspirisano sa: AmigaGuide hipertekst pomoć (Commodore, AmigaOS, 1992; godina prvog izdanja za proveru), Apple Guide sa oznakama koje zaokruže pravo dugme (System 7.5, 1994), Apple Help Viewer (Mac OS 8.5, 1998), pretraga u meniju Help koja nalazi stavke menija (Mac OS X 10.5 Leopard, 2007), BeOS User's Guide u pregledaču (Be Inc., kraj 1990-ih; za proveru).

## Tutorijal pri prvom paljenju

- Pokreće se sam pri **prvom paljenju**, posle pitanja Neo Starter Packa ([ADVANCED.sr.md](ADVANCED.sr.md), X11). Svaki ekran može da se preskoči, a ceo obilazak da se prekine i nastavi.
- Uvek ponovo dostupan iz **Pomoć › Prvi koraci** i iz **Podešavanja › Pomoć i tutorijal**.
- Kratke, interaktivne lekcije sa slikama pravog interfejsa: pomeri i zatvori prozor, Traka i Neo meni, nađi fajl, sačuvaj dokument, promeni jezik, napravi prvu Vremeplov kopiju ([BACKUP.sr.md](BACKUP.sr.md)), upoznaj Dijanu.
- Posle prve lekcije postavi jedno pitanje, *Sa čega prelaziš?*, i doda odgovarajuću stranu odozdo u obilazak.

**U ISO-u danas (korak 142, 3. decembar 2026):** prvi deo. Pri prvom paljenju prozor Dobrodošli pokazuje obilazak od pet strana (radni sto, Neo meni, Neo DOS, izgledi, Dijana i pomoć) sa *Pokaži mi*, *Preskoči* i *Dalje*; Preskoči ili Gotovo čuva `tour=done` u `ENVARC:`. Ponovo iz Pomoći (prvi red), Neo meni › Prvi koraci i `TOUR` u Neo DOS-u; `TOUR AGAIN` ga vraća pri sledećem paljenju. Folder za vežbu, lekcije sa fajlovima i pitanje *Sa čega prelaziš?* dolaze sa korakom 367.

## Ako prelazite sa…

Strane koje olakšavaju prelaz: pokazuju **šta je isto, šta je drugačije i gde su stvari sada**, sa tabelom tastera i kratkim videom za svaku. Pisane su na srpskom i engleskom i deo su pomoći u sistemu, HTML vodiča i PDF-a.

| Prelazite sa | Šta strana pokazuje |
| --- | --- |
| **Windows** | Start meni → Neo meni i Win+Razmak; traka zadataka → Traka; Explorer → Ormar; Control Panel → Podešavanja; Ctrl+Alt+Del → Domar; slova diskova → imenovani diskovi (`DH0:`, `USB0:`); File History → Vremeplov |
| **macOS i klasični Mac OS** | Traka menija gore ostaje; Finder → Ormar; Spotlight → Win+Razmak; Time Machine → Vremeplov; tema Prvi Sto za ljubitelje System 7 ([CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md)) |
| **Linux** | Linux kutija za tvoje programe (Flatpak); školjka → Neo DOS ili Linux školjka; gde je otišao `~/.config` (`ENV:`); paketi → Riznica |
| **AmigaOS, MorphOS, AROS** | Workbench → Sto; CLI i Shell → Neo DOS sa istim komandama; Ctrl+Amiga+Amiga → **Shift+Alt+Alt** (meki reset), tvrdi reset levi Shift + desni Shift + Esc; assign-ovi, `ENV:`/`ENVARC:`, ekrani i povlačenje ekrana; izgledi Workbench i Ambient ([AMIGA.sr.md](AMIGA.sr.md), [MORPHOS.sr.md](MORPHOS.sr.md), [THEMES.sr.md](THEMES.sr.md)) |
| **Sinclair QL, ZX Spectrum, Commodore 64 i 128** | Neo BASIC iz SuperBASIC-a i NextBASIC-a, navike `LOAD`/`SAVE`, izgledi ICE, Spectrum i GEOS, emulatori u Arkadi ([NEO-BASIC.sr.md](NEO-BASIC.sr.md), [THEMES.sr.md](THEMES.sr.md)) |
| **Konzole** (Neo Geo, CD32, 3DO i druge) | Arkadna sala sa džojpedom na prvom mestu, režim za fotelju, CD plejer u Gramofonu ([GAMES.sr.md](GAMES.sr.md), [MUSIC.sr.md](MUSIC.sr.md)) |
| **Retki 8- do 32-bitni računari** (Atari ST i 8-bitni Atari, Acorn i RISC OS, MSX, Amstrad CPC, BeOS i drugi) | Po jedna strana za svaku porodicu, pisana kako zajednica traži: koji izgled, koji emulator, koje navike se prenose ([RISC-OS.sr.md](RISC-OS.sr.md), [BEOS-HAIKU.sr.md](BEOS-HAIKU.sr.md)) |

**Videi dolaze iz promo sekcije.** Svaka strana pokazuje odgovarajući kratak video iz [VIDEOS.sr.md](VIDEOS.sr.md) (na primer *Šta sistem duguje klasicima*, *Iz MorphOS-a*, *Neo DOS 0.4*); novi videi o mogućnostima se povezuju kako nastaju. U sistemu se puštaju bez mreže, iz paketa pomoći.

## Pomoć koja raste sa sistemom

- Pomoć, tutorijal i strane *Ako prelazite sa…* su **deo OS-a**, a ne posebno preuzimanje: dolaze u slici sistema i ažuriraju se sa svakim ažuriranjem preko Obnove kao **paket pomoći**, pa nikad ne opisuju stariji sistem.
- **Redovno se pregledaju**: na svakom izdanju, i kad god neka mogućnost promeni način rada, odgovarajuća strana pomoći, njene slike i, na prekretnicama, njen video se ažuriraju na oba jezika.
- Korisnik sa svake strane pomoći može da kaže *Ova strana nije pomogla*; beleška ostaje na računaru dok korisnik ne odluči da je pošalje.

## Koraci kodiranja 366 do 369 (oko 12 čovek-meseci)

| Korak | Šta |
| --- | --- |
| 366 | Pretraga pomoći na nivou sistema: jedan indeks Nađi za strane pomoći, stavke menija, strane Podešavanja, programe, Neo DOS komande i fajlove; rezultati po vrsti (*Uradi*, *Nauči*, *Pogledaj*, *Otvori*); reči iz drugih sistema vode do Neo imena |
| 367 | Interaktivni tutorijal pri prvom paljenju sa „Pokaži mi”, folderom za vežbu, prekidom i nastavkom; iz Pomoći i Podešavanja |
| 368 | Strane *Ako prelazite sa…* za Windows, macOS, Linux, AmigaOS/MorphOS/AROS, QL/Spectrum/Commodore, konzole i retke računare, SR i EN, sa tabelama tastera |
| 369 | Videi iz promo sekcije u pomoći (bez mreže), paketi pomoći kroz Obnovu, spisak za pregled na svakom izdanju, *Ova strana nije pomogla* |

## Uputstva po verzijama (koraci 733 do 737, dodato 12. decembra 2026)

Vlasnik je rekao da (12. decembar 2026) za uputstva za svaki program, u tri faze. Koriste tri sloja odozgo i jedan izvor; koraci 366 do 369 ostaju kakvi jesu.

| Verzija | Korak | Šta korisnik dobija | Gde | Oko |
| --- | --- | --- | --- | --- |
| 1.0 | 733 | Kratka strana pomoći u svakom programu koji ide u izdanje, SR i EN: šta je, na čemu je zasnovan, prve tri stvari, tasteri | F1, pull-down Pomoć › Ovaj program, Neo DOS `HELP <program>` | 2 č-m |
| 1.0 | 734 | Pisano uputstvo za radnu površinu i osnovne programe, HTML i PDF, SR i EN, umesto beta priručnika | Pomoć › Uputstvo, Neo DOS `MANUAL`, `guide/`, Neo folder | 2 č-m |
| 1.1 | 735 | Puno uputstvo za svaki program: Uputstvo i Priručnik za svaki program | Pomoć › Uputstvo za ovaj program, `MANUAL <program>` | 6 č-m |
| 1.1 | 736 | Poglavlja za pro paket (korak 728) i osvežavanje uz svako najnovije upstream izdanje (korak 732), sa stranom *Šta je novo* | isto | 1,5 č-m, pa oko 0,2 č-m po izdanju |
| 1.2 | 737 | Interaktivni tutorijali u programima: lekcije u pravom prozoru sa "Pokaži mi", kopija za vežbu, pauza i nastavak, nivoi za decu, svakodnevne korisnike i profesionalce, format lekcije za zajednicu i škole | Pomoć › Tutorijali, Neo DOS `LEARN <program>` | 4 č-m |
| | | **Ukupno** | | **15,5 č-m** |

Inspirisano: WinHelp (Windows 3.0, 1990), AmigaGuide po programu (AmigaOS 3.0, 1992), Apple Guide coach marks (System 7.5, 1994), Apple Help Viewer (Mac OS 8.5, 1998), ugrađeni Inkscape tutorijali (2000-te, za proveru). Srpski aspekt: latinica i ćirilica iz jednog izvora, prvo naše reči, paket lekcija za informatiku u osnovnoj školi, i ton korak po korak iz *Računari u vašoj kući* (1984). Detalji i stanje su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).

Kako se promovišu pomoć, uputstva i zajedničko učenje: [LEARNING.sr.md](LEARNING.sr.md).

## Slike iz pravog sistema

Proba paljenja pokreće sistem u QEMU-u, otvara svaki program u glavnim stanjima i snima sliku ekrana sa imenom sa spiska (`help/shots.list`). Program Pomoć prikazuje te fajlove, a HTML i PDF gradnja uključuju iste fajlove. Kad se interfejs promeni, slike se promene sa sledećom gradnjom. Danas repozitorijum već ima ovakve snimke ekrana u `docs/img/`.

Strelicu, okvir ili broj dodaje povrh slike mala skripta iz tekstualnog fajla (`help/annotations/…`) sa koordinatama, pa originalni snimak ekrana nikad ne uređuje ručno.

## Početak već danas

Repozitorijum već ima beta priručnik (HTML) i demoe u `docs/html/`, i šest PDF dokumenata. Prvi korak je da se oni prebace u gradnju iz jednog izvora, pa da se doda program Pomoć u sistemu kad radna površina postoji.

## Pomoć uči gde ne pomaže (23. decembar 2026, korak 369)

| Ko | Šta |
| --- | --- |
| Obični korisnik | Svaka otvorena tema ima dugme *Nije pomoglo · Did not help*; Dijana se zahvaljuje |
| Napredni korisnik | `HELP NOTHELPED <tema>`, `HELP FEEDBACK` (koje strane nisu pomogle i koliko puta), `HELP REVIEW` (spisak kroz koji prolazi svako izdanje) |

Beleške ostaju u `DH0:helpnotes` na ovom računaru; ništa se ne šalje. Inspirisano: "Was this page helpful?" na sajtovima dokumentacije (Microsoft Docs 2016, MDN 2017).

## Alat za gradnju

`scripts/build-docs.sh` koristi `pandoc` za HTML i `wkhtmltopdf` za PDF, oba slobodan softver. To je prva verzija i probana je samo na dokumentima iz ovog foldera. `scripts/build-guide.py` gradi objavljeni vodič u `guide/` (HTML za oba jezika sa sadržajem i po jedan PDF za svaki jezik); treba mu samo pandoc, a za PDF wkhtmltopdf ili Chrome bez prozora. Pokreni ga posle svake izmene strane u `docs/`.

## Redosled

1. Gradnja HTML-a i PDF-a iz jednog izvora (urađeno kao prva verzija).
2. Proba sa snimcima ekrana i skripta za oznake.
3. Program Pomoć, F1, kodovi grešaka sa vezama (posle radne površine i Neo Kita).
4. „Pokaži mi” i obilazak pri prvom paljenju.
5. Pretraga pomoći na nivou sistema, interaktivni tutorijal i strane *Ako prelazite sa…* (koraci 366 do 369).
