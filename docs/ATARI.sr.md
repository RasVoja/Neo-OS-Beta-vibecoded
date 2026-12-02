# Atari: snaga za narod

[English](ATARI.md) · **Srpski** · Plan, 29. novembar 2026.

Do sada NBPOS od Atarija nije uzeo skoro ništa. To nije pošteno prema firmi koja je pokrenula kućne video igre, a onda 1985. prodavala računar sa procesorom 68000, mišem, GEM radnom površinom i ugrađenim MIDI-jem za deo cene Mac-a ili Amige. Ova strana navodi šta vredi uzeti od Atari ST, STE, TT030 i Falcon030 računara, od TOS-a i GEM-a, od FreeMiNT-a i XaAES-a, i od Calamusa. Sve ovde je **[lite]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban.

Zasluge navodimo što poštenije možemo. Gde detalj još treba proveriti, red to i kaže; ispravke su dobrodošle kao issue. NBPOS pozajmljuje ideje i ponašanje, ne kod i crteže: GEM i MiNT Look su nacrtani iznova, a uz NBPOS ne ide nijedan Atari ROM.

## Kratka istorija

| Godina | Računar ili softver | Zašto je važno |
| --- | --- | --- |
| 1985 | **Atari 520ST** (Atari Corp., Jack Tramiel) sa TOS-om i **GEM-om** (Digital Research) | Procesor 68000, 512 KB, miš i radna površina sa prozorima za oko 800 USD sa crno-belim monitorom (cene treba proveriti). Slogan je bio **„Power Without the Price"** (snaga bez cene). MIDI priključci su bili ugrađeni |
| 1986 | **1040ST** | Među prvim računarima sa 1 MB memorije za manje od 1 000 USD (detalj treba proveriti) |
| 1987 | **Calamus** (DMC GmbH) | Stono izdavaštvo (DTP) na ST-u; sam računar je rasterizovao strane za jeftini Atari SLM804 laserski štampač (detalj treba proveriti) |
| 1989 | **STE**; **Cubase** (Steinberg) na ST-u | DMA zvuk, blitter, veća paleta; ST postaje standard u muzičkim studijima, uz Notator (C-Lab, 1988, kasnije Logic) |
| 1990 | **TT030**; **MiNT** („MiNT is Not TOS", Eric Smith, prvo izdanje maj 1990) | Radna stanica sa 68030; MiNT donosi Unix višezadačnost u TOS |
| 1992 | **Falcon030** | 68030 sa Motorola **DSP56001** za zvuk u realnom vremenu i prilagodljive video modove (Videl) |
| 1993 | **MultiTOS** | Atari usvaja MiNT („MiNT is Now TOS") sa višezadačnim AES-om |
| 1995 → danas | **XaAES** (Craig Graham, 1995; kasnije Johan Klockars, Henk Robbers, Odd Skancke, Frank Naumann, Alan Hourihane, Helmut Karlowski) | AES saglasan sa GEM-om, danas modul FreeMiNT jezgra, sa skinovima |
| 1990-te → danas | **FreeMiNT** (dobrovoljci, GitHub, verzija 1.19 u trenutku pisanja) | MiNT otvorenog koda za ST, TT, Falcon, FireBee, ARAnyM, pa i za Amigu |
| 2001 → danas | **EmuTOS** (GPL) | Slobodan klon TOS-a. Pokreće se na Atari mašinama, u Hatariju i ARAnyM-u, pa čak i kao zamena za Kickstart na Amiga hardveru |
| 1997 → 2018 | **Calamus SL** (invers Software) | Razvijan dve decenije; poslednje verzije SL, SLC i LE 2015, poslednje izdanje april 2017; invers je zatvoren u martu 2018 |

## Šta je radilo dobro

- **Cena.** ST je stavio miš, radnu površinu i oštar crno-beli monitor pred ljude koji nisu mogli da plate Mac. Škole, studenti, male štamparije i muzičari dobili su pravi alat.
- **Ugrađen MIDI.** Dve DIN utičnice na svakom računaru učinile su ST studijskim računarom svog vremena. Ništa da se kupi, ništa da se instalira: uključiš klavijaturu i svira.
- **Jednostavan, predvidiv GEM.** Jedna traka menija na vrhu, meniji koji se **spuštaju čim ih pokazivač dodirne**, prozori sa dugmetom za zatvaranje, dugmetom za punu veličinu, redom sa informacijama ispod naslova i uglom za promenu veličine, dodaci (desk accessories) uvek jedan meni daleko.
- **Sistem u ROM-u.** TOS je bio spreman za par sekundi i loš disk nije mogao da ga pokvari.
- **Folder `AUTO`** je pri pokretanju redom pokretao male programe, bez fajla sa podešavanjima.
- **Vrste programa po nastavku**: `.PRG` (GEM program), `.TOS` (tekst, bez miša), **`.TTP` („TOS Takes Parameters")**, koji je pre pokretanja tražio parametre u malom dijalogu. Alat komandne linije mogao je da se koristi sa radne površine.
- **Install application**: poveži program sa vrstom fajla i sa **funkcijskim tasterom** (potvrđeno u EmuDesk uputstvu EmuTOS-a).
- **Disk `U:` u FreeMiNT-u**: jedan zajednički koren u kome se sistem prikazuje kao folderi: `U:\dev`, `U:\pipe`, `U:\proc`, `U:\kern`, uz fajl-sisteme koji se učitavaju (`ext2.xfs`, `nfs.xfs`) i drajvere uređaja (`.xdd`).
- **Ikonizacija.** Prozori u MultiTOS-u, N.AES-u i XaAES-u dobili su dodatni gadžet koji prozor smanji u mali prozor-ikonu na površini koji i dalje radi.
- **Protokoli razgovora programa.** GEM drag and drop protokol (Atari, 1993, preko MiNT cevi) i **AV protokol** (iz Gemini radne površine, rane 1990-te; autora i godinu treba proveriti) omogućili su radnoj površini i programima da jedni drugima kažu „otvori ovaj fajl", „ovaj fajl se promenio", „evo komadić teksta".
- **Calamus: sve je u okviru.** Tekst, slike, linije i raster površine su okviri koji se povezuju, maskiraju i pomeraju bez ikakvog uništavanja; sopstveni vektorski format fontova sa dobrim kerningom, modularan program, RIP sa više rastera po strani ili po okviru, stohastički raster, separacije boja.
- **DSP u Falconu** je običan kućni računar pretvorio u snimač na hard disk sa efektima u realnom vremenu.

## Šta NBPOS uzima (konkretno)

| # | Mogućnost u NBPOS-u | Šta radi | Inspirisano (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| T1 | **GEM Look i MiNT Look** (već planirano) | Atari izgledi su već u [THEMES.sr.md](THEMES.sr.md): GEM Look (siva ili zelena površina, GEM prozori, Neo GEM font, dodiri TOS-a 2) i MiNT Look (3D objekti, ikone u boji, okviri modernog AES-a), koraci 322 i 323; Štamparski sto (korak 324) daje korisnicima Calamusa njihov radni prostor. Ova strana dodaje samo **red sa informacijama** ispod naslova (T6), koji prikazuju oba izgleda | Atari TOS sa GEM-om (1985), AES 4.1 (Falcon, 1992), XaAES | Vidi [THEMES.sr.md](THEMES.sr.md) |
| T2 | **Meniji koji se otvaraju na dodir** (već planirano) | Deo GEM Look-a (THEMES A3, korak 322), opcija podrazumevano isključena | GEM padajući meniji (Digital Research, 1985) | Vidi [THEMES.sr.md](THEMES.sr.md) |
| T3 | **Gadžet za ikonizaciju** (već planirano) | Deo MiNT Look-a (THEMES F2, korak 323). Ova strana traži još jedno: ikonizovan prozor ostaje **živ** (sat i dalje kuca, preuzimanje i dalje pokazuje traku) | Ikonizacija u AES-u 4.1 i MultiTOS-u (Atari, 1993) | Window Maker mini-prozori |
| T4 | **Pokreni sa parametrima (TTP način)** | Svaki program komandne linije u `C:` može da se pokrene dvoklikom sa površine: mali dijalog traži parametre (sa istorijom i redom pomoći iz šablona programa), a izlaz se otvori u Neo DOS prozoru. Početnici tako koriste `CONVERT`, `MIRROR` ili `PING` bez kucanja | `.TTP` programi na TOS-u (1985) | Amiga *Tool Types* na ikonama i dijalog *Execute Command* (1985), RISC OS `*` komande |
| T5 | **Pokretanje funkcijskim tasterom** | U Ormaru Pro › *Instaliraj program*, svakom programu ili dokumentu dodeli funkcijski taster (F1 do F12 uz držanje Neo tastera, da tasteri i dalje rade u programima) | EmuDesk / TOS površina *Install application* (TOS 2.0, 1990; detalj treba proveriti) | Windows prečice na linkovima (1995) |
| T6 | **Maska fajlova po prozoru** | Ormar Pro › Prikaz › *Prikaži samo…*: maska po prozoru kao `*.PDF` ili `Slika#?`, vidi se u redu sa informacijama, pamti se uz folder | TOS površina *Set file mask* (detalj treba proveriti) | AmigaDOS šabloni `#?` (1985), Directory Opus filteri |
| T7 | **Otvoreni drag and drop i razgovor programa** | Zapisan, javan Neo Kit protokol za prevlačenje u kome primalac navede šta može da primi (tekst, sliku, fajl, link), a pošiljalac ponudi najbolje, uz kratke poruke površine: *otvori ovo*, *ovaj fajl se promenio, učitaj ponovo*, *prikaži ovaj folder*. Programi drugih autora i Linux kutija dobijaju ista pravila preko Exec-N portova za poruke. Dokumentovano za programere na dva jezika | GEM drag and drop protokol (Atari, 1993); AV protokol (Gemini površina, Atari, rane 1990-te; treba proveriti) | XDND (X11, 1998), macOS Pasteboard, Wayland data devices |
| T8 | **Atari kutija u Arkadi** | Jedno vođeno podešavanje u Arkadi: **Hatari** (GPL) sa slobodnim **EmuTOS-om** kao podrazumevanim ROM-om, pa radi odmah, bez ijednog zaštićenog fajla; korisnikov sopstveni TOS ROM je opcija. Modeli ST, STE, TT i Falcon; folder računara kao GEMDOS hard disk (`C:`); gotova postavka **FreeMiNT + XaAES** na **ARAnyM**-u za moderan Atari desktop; Atari 2600, 7800, 8-bitni i Jaguar kroz postojeća RetroArch i MAME jezgra. Čuva se kao jedna Arkadna kutija sa omotom | Hatari (Thomas Huth i drugi, 2001 do danas), EmuTOS (2001 do danas), ARAnyM (2000-te), priloženi Hatari za MiNT (2012) | Amiga čarobnjak (strana MorphOS, M2), STeem |
| T9 | **Režim Strana u Peru (DTP)** | Pero dobija četvrti režim, *Strana*: sve na strani je okvir (tekst, slika, linija, površina boje); tekstualni okviri se povezuju pa tekst teče iz jednog u drugi; matrične strane; vodilje i lenjiri u mm, pt ili ciceru; nedestruktivne maske na slikama; tekst obilazi okvire. Nema novog programa, Pero raste (pravilo iz [MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md)). Scribus (GPL) se procenjuje kao motor za PDF/X izlaz; uređivanje okvira je Neo Kit | Calamus (DMC, Atari ST, 1987; Calamus SL, invers Software, 1997 do 2017) | Adobe PageMaker (1985), QuarkXPress (1987), Scribus (2003), Affinity Publisher |
| T10 | **Štamparska soba** | Pre štampe: pregled separacija boja (C, M, Y, K, spot boje) i rastera, PDF/X-4 izvoz sa ICC profilima, a za jeftine štampače računar sam rasterizuje (Ghostscript i Gutenprint), pa običan laser ili inkjet štampa kao bolji. Zajedničko za Pero, PhotoCraft i Album | Calamus RIP i Atari SLM804 laserski štampač koji je pokretao sam ST (1987; detalj treba proveriti) | CUPS sa Gutenprint-om (2000-te), Ghostscript (1988) |
| T11 | **MIDI od prvog minuta** | Uključi USB MIDI klavijaturu u NBPOS Lite i odmah svira: režim Produkcija u Gramofonu i treker je vide, ugrađeni General MIDI sintisajzer (FluidSynth sa slobodnim sound fontom) odgovara ako nijedan drugi program nije otvoren, MIDI clock sinhronizacija između programa, pločica *MIDI* koja pokazuje šta stiže. Deo već planiranih Exec-N `midi.*` portova ([MUSIC.sr.md](MUSIC.sr.md) M6) | Ugrađeni MIDI priključci Atari ST-a (1985); Cubase (Steinberg, Atari ST, 1989); Notator (C-Lab, Atari ST, 1988) | Windows GS Wavetable sintisajzer (1990-te), macOS Audio MIDI Setup |
| T12 | **`U:` u Neo DOS-u** (pogled za učenje, kasnije) | `CD U:` prikazuje sistem kao foldere: `U:Tasks` (programi koji rade), `U:Devs` (pronađeni uređaji), `U:Pipes`, `U:Kernel` (verzija, jezgra, memorija), samo za čitanje i bezbedno, živa lekcija za školu. Gradi se na radu na Plan 9 prostoru imena ([PLAN9.sr.md](PLAN9.sr.md)); nema svoj korak dok prostor imena ne bude gotov | FreeMiNT disk `U:` (1990-te) | Plan 9 `/proc` (1992), Linux `/proc` i `/sys` |

## Snaga za narod

Atarijevo obećanje iz 1985. bilo je *Power Without the Price*. NBPOS daje isto obećanje današnjim rečima, i ono je već u planu:

- **Nije potreban nov računar.** NBPOS Lite cilja Raspberry Pi 5 i AMD Zen 2 ili Intel 10. generacije, računare koje mnogi već imaju ili mogu da kupe polovne ([TEST-MACHINES.sr.md](TEST-MACHINES.sr.md)).
- **Ništa se ne plaća, ništa nije zaključano.** GPLv3, bez naloga, bez reklama, bez plaćenog nivoa za dobre delove.
- **Pravi alati za pravi rad** odmah u kutiji: pisanje i prelom strana (Pero), slike (PhotoCraft), video (FilmCraft), muzika sa MIDI-jem od prvog minuta (T11), štamparska soba koja jeftin štampač čini dobrim (T10).
- **Za škole i klubove.** Dečja soba, Školska klupa i Zadruga ([KIDS.sr.md](KIDS.sr.md), [TOGETHER.sr.md](TOGETHER.sr.md)).
- **Laki izgledi za male računare.** GEM Look i GEOS Look crtaju bez efekata kompozitora.

Slogan projekta ostaje *„Lakoća izgleda, lakoća osećaja, lakoća rada i prava zabava"*; **„Snaga za narod" (Power for the people)** koristi se kao rečenica za Atari strane i promo klasika, uz zaslugu Atarijevom *Power Without the Price* (Atari Corp., 1985).

## Priloženi fajlovi

Tri fajla su podeljena sa projektom 29. novembra 2026; to su reference, nisu deo NBPOS-a:

- **EmuTOS 1.2.1 za Amigu** (GPL): dokaz da čist, slobodan TOS može da radi na drugom hardveru sa istom površinom. Zbog njega T8 može da radi bez ijednog zaštićenog ROM-a.
- **Hatari 0.50 za TOS i MiNT** (GPL, 2012, dokaz koncepta kome treba 68020 i oko 24 MB): Hatarijev dijalog podešavanja (F12, ovde F10) je uzor za podešavanja Atari kutije u Arkadi.
- **Calamus LE 2015** (invers Software): licenca za jednog korisnika, pa ga NBPOS ne može isporučiti. Ko ga ima, može da ga pokrene u Atari kutiji u Arkadi (T8); njegov model okvira je uzor za T9.

## Demo i video

Planirano: demo strana `docs/html/sr/demo/neo-atari.html` (EN: `docs/html/en/demo/neo-atari.html`) sa TTP dijalogom, živim ikonizovanim prozorom, maskom fajlova i Atari kutijom u Arkadi, pored GEM i MiNT kartica u demou tema, označena „plan, još nije kodirano", i kratak video snimljen sa nje. Oba se prave na sledećoj prekretnici, kako kaže pravilo za renderovanje, ne uz ovu stranu.

## Koraci kodiranja i procena

Deo istog bloka o p.OS-u, Amithlonu i Amiga Anywhere-u je u [MORPHOS.sr.md](MORPHOS.sr.md). Koraci 345 do 350 su Atari deo:

| Korak | Posao |
| --- | --- |
| 345 | GEM pogodnosti u Ormaru Pro i Neo DOS-u: Pokreni sa parametrima, TTP dijalog za svaki `C:` program iz njegovog šablona, sa istorijom i redom pomoći (T4); pokretanje funkcijskim tasterom (T5); maska fajlova po prozoru sa redom informacija ispod naslova (T6); živ ikonizovan prozor (T3) |
| 346 | Otvoreni drag and drop i razgovor programa (T7): protokol u Neo Kit-u i na Exec-N portovima, strana za programere na dva jezika, test program |
| 347 | Atari kutija u Arkadi (T8): Hatari sa EmuTOS-om podrazumevano, modeli ST/STE/TT/Falcon, GEMDOS folder, FreeMiNT + XaAES na ARAnyM-u, Atari konzole kroz RetroArch i MAME |
| 348 | Režim Strana u Peru (T9): okviri, povezan tekst, matrične strane, vodilje, nedestruktivne maske, tekst oko okvira; koristi radni prostor Štamparski sto (korak 324) |
| 349 | Štamparska soba (T10): pregled separacija i rastera, PDF/X-4 sa ICC-om, rasterizovanje za jeftine štampače kroz Ghostscript i Gutenprint, zajedničko za Pero, PhotoCraft i Album |
| 350 | MIDI od prvog minuta (T11): USB MIDI uključivanje u radu, FluidSynth General MIDI kao rezerva, MIDI clock između programa, MIDI pločica |

Oko **17 čovek-meseci**: GEM pogodnosti 2, drag and drop protokol 2, Atari kutija 2,5, režim Strana 5,5, Štamparska soba 2,5, MIDI 2,5. Svaki korak uz test pokretanja ili test snimka ekrana. T1 do T3 računaju se uz izglede (koraci 322 do 324). T12 (`U:`) čeka rad na Plan 9 prostoru imena i još nema svoj korak.

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [THEMES.sr.md](THEMES.sr.md), [GAMES.sr.md](GAMES.sr.md), [MUSIC.sr.md](MUSIC.sr.md), [AMIGA.sr.md](AMIGA.sr.md), [MORPHOS.sr.md](MORPHOS.sr.md).
