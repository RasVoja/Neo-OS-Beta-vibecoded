# Jedan izgled, jedan kit: ideje iz MUI-ja, MagicWB-a i Enhancer-a

[English](LOOK-AND-KIT.md) · **Srpski** · Plan, 28. novembar 2026.

Na Amigi su tri stvari činile da programi različitih autora izgledaju kao jedan sistem: **MUI** (jedan skup kontrola koji koristi svaki program, a korisnik ga podesi jednom), **MagicWB** (jedna mala paleta zbog koje se sve ikone slažu) i, na AmigaOS 4, paket **Enhancer Software** (moderne klase, handleri i alati povrh sistema). NBPOS istu ideju unosi u **Neo Kit**, da svaki Neo program izgleda i ponaša se isto. Sve ovde je **[1.0]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban.

Zasluge navodimo što poštenije možemo; gde detalj originala još treba proveriti, red to i kaže.

| # | Funkcija u NBPOS-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| K1 | **Sistemske klase kontrola u Neo Kit-u** | Jedan skup komponenti koje koristi svaki program: **ListViewer** (lenj, gladak i sa 100 000+ redova, kolone za sortiranje, kucaj da nađeš), **Kartice** u prozoru, **Traka alata** (ikone, tekst ili oboje, po izboru korisnika), **Traka napretka** (sa preostalim vremenom i Pauzom), **Pita grafikon** i stubičasti grafikoni (za diskove, Domara, Kolekciju). Jedna ispravka ili poboljšanje stiže u svaki program odjednom | MUI klase (Stefan Štuntz, Amiga, 1993); liste sa sortiranjem i više kolona iz MUI 5 (MUI 5.0-2016R1, AmigaOS 3 i 4, 2016); klase iz Enhancer Software (AmigaOS 4, 2010-te) | Qt i GTK kontrole, BeOS Interface Kit |
| K2 | **SSH server kao folder** | `sftp://korisnik@server/` u Ormaru Pro (ili `MOUNT SSH:`) prikazuje udaljeni računar kao ikonu diska sa imenom (`SERVER:`); ključevi iz Ključara, bez lozinki u fajlovima; Brava navodi vezu | Enhancer SSH handler za AmigaOS 4 (detalj treba proveriti); Amiga handleri u stilu `ftp-handler` | GVfs (GNOME), KIO (KDE), sshfs (2004), WinSCP |
| K3 | **Sličice kao ikone** | Ikone nastaju iz samog fajla: slika pokazuje sebe, PDF prvu stranu, video jedan kadar, font uzorak, Pero dokument prve redove. Pravi ih Datatypes u peskovniku, čuvaju se u kešu, mogu se isključiti po folderu | Enhancer alati u stilu DT2ICO za AmigaOS 4 (detalj treba proveriti); Amiga tipovi podataka (1992) | macOS Quick Look i pregledi u Finder-u (2007), sličice u Windows Explorer-u |
| K4 | **Jedan server za obaveštenja** | Svaki program, Neo ili iz Linux kutije, šalje obaveštenja jednom sistemskom serveru: jedan izgled, jedna istorija, jedno *Ne uznemiravaj*, jedno pravilo po programu; Dijana nikad ne prekida, a nivo Mirno ih zadržava | Ringhio, server obaveštenja u AmigaOS 4.1 (2008); Enhancer alati za obaveštenja | freedesktop obaveštenja (2004), macOS Notification Center (2012), Growl (2004) |
| K5 | **Neo ikone** | Jedna osnovna paleta od 16 boja koju koristi svaka ikona (pa se slažu), blag sjaj pri prelasku mišem, i veličine 24, 48, 96 i 192 piksela iz jednog vektorskog izvora, oštre u svakoj razmeri, i verzije visokog kontrasta za pristupačnost | MagicWB (Martin Hutenloher, Amiga, 1993); GlowIcons (AmigaOS 3.5, 1999, i AmigaOS 4) | Tango smernice za ikone (2005), macOS mreža za ikone |
| K6 | **Ikonifikuj na sto** | Alt-klik na dugme za spuštanje prozora i prozor postaje ikona na stolu umesto da ode na Traku; dvoklik ga vraća. Dobro za ono što ostavljaš satima | Dugme za ikonifikovanje u AmigaOS 4; MorphOS Ambient | klasični X11 menadžeri prozora (twm, 1987) |
| K7 | **Jedan fajl teme** | Jedan JSON fajl teme određuje boje, fontove, oblik kontrola, razmake i zvuke za svaki Neo program i, koliko dozvole, za programe iz Linux kutije (GTK i Qt teme se prave iz njega); teme se dele kao jedan fajl | MUI podešavanja (Amiga, 1993): korisnik je na jednom mestu podešavao izgled svakog MUI programa; oblici kontrola, prelivi u punoj boji i promena uživo u svakom otvorenom programu iz MUI 4 (MorphOS, MUI 4 alfa 2005) | KDE šeme boja, GTK teme, Windows teme |

## Demo i video

Kartica *Jedan kit* u `docs/html/sr/demo/neo-instaler.html` i druga polovina videa `docs/video/sr/NBPOS-instaler-kit-sr.mp4` (EN: `neo-installer.html`, `NBPOS-installer-kit-en.mp4`).

## Koraci kodiranja i procena

Posle koraka 221 ([MORPHOS.sr.md](MORPHOS.sr.md)):

| Korak | Posao |
| --- | --- |
| 222 | Neo Kit ListViewer i Kartice, sa testom od 100 000 redova |
| 223 | Traka alata, Traka napretka, Pita i stubičasti grafikoni **Prvi deo urađen (11. decembar 2026)**: `neo_gfx::gadgets`, Pomoć › Neo Kit › Gadžeti, `KIT GADGETS`. |
| 224 | Fajl teme: jedan JSON format, primenjen uživo na Neo Kit; GTK i Qt teme napravljene iz njega **Prvi deo urađen (11. decembar 2026)**: `neo_gfx::theme` (13 boja, okvir, reljef), `THEME LOAD` ga stavlja na radni sto uživo; sledi GTK i Qt. |
| 225 | Neo ikone: osnovna paleta od 16 boja, vektorski izvor, četiri veličine, sjaj pri prelasku, komplet visokog kontrasta **Prvi deo urađen (11. decembar 2026)**: `neo_gfx::icons`, osam ikona, Pomoć › Neo Kit › Ikone, `ICONS`. |
| 226 | Sličice kao ikone preko Datatypes, u peskovniku, sa kešom **Prvi deo urađen (11. decembar 2026)**: `neo_gfx::datatypes` (vrsta fajla iz prvih bajtova), Fioka (`DRAWER <disk:>`, prozor samog Neo DOS-a: QOI slika pokazuje svoju sličicu iz keša koraka 302, tekst prve redove, program ikonu Neo DOS-a), `DATATYPE <fajl>`; fajlove čita Neo DOS, nikad radni sto |
| 227 | Server za obaveštenja (i za programe iz Linux kutije preko freedesktop interfejsa) **Prvi deo urađen (11. decembar 2026)**: `NOTIFY`, okvir gore desno 5 s, Neo › Obaveštenja čuva poslednjih osam; sledi freedesktop. |
| 228 | Ikonifikuj na sto; `SSH:` i `sftp://` montirani kao ikona diska **Prvi deo urađen (11. decembar 2026)**: Prozor › Ikona na radnom stolu (i meni desnog klika), `ICONIFY` i `ICONIFY BACK`; ikona je umanjena kopija prozora, dupli klik ga vraća; `SSH:` dolazi sa mrežom |

Oko **11 čovek-meseci**: klase kontrola 4, fajl teme 2, ikone 2 (uglavnom crtanje), sličice 1, server obaveštenja 1, ikonifikovanje i SSH 1.

## Elementi ICE Look-a u tamnoj i kontrastnoj temi (dodato 29. novembra 2026)

**ICE Look** po uzoru na QL ([THEMES.sr.md](THEMES.sr.md)) pokazao se kao vrlo čitljiv, pa četiri njegova pravila ulaze i u **tamnu** i **kontrastnu** temu sistema. ICE Look i SymbOS Look ostaju zasebne teme.

| # | Pravilo | U tamnoj temi | U kontrastnoj temi | Inspirisano (platforma, godina) |
| --- | --- | --- | --- | --- |
| K8 | **Ivice od najmanje 3 piksela** na prozorima, dugmićima i poljima, pa se ivice vide bez traženja | 3 px, tamnosiva | 3 px, bela | QL ICE (Eidersoft, 1985) i QJump Pointer Environment (Sinclair QL, 1986) |
| K9 | **Beli tekst na dubokoj crnoj**, nikad sivo na sivom | tekst #FFFFFF na #0A0A0A za sadržaj; blaža siva samo za sporedne natpise, i dalje iznad 7:1 | uvek #FFFFFF na #000000 | QL režimi ekrana (Sinclair QL, 1984) |
| K10 | **Jedan topao akcenat fokusa**: prozor, polje ili dugme sa fokusom tastature dobija crveni ili narandžasti okvir, ništa drugo ne koristi tu boju | narandžasta #FF8A00 | crvena #FF3B30, 4 px | istaknuta stavka u QL Pointer Environment-u (1986) |
| K11 | **Četvrtasti uglovi** (poluprečnik 0 do 2 px), pa se okviri sastaju i ništa se ne zamućuje na ivici | 2 px | 0 px | QL ICE prozori (1985) |

Sve vrednosti prolaze proveru kontrasta u fajlu teme (K7); čitač ekrana i rad samo tastaturom ([UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md), pristupačnost) se ne menjaju. **Korak 285** (posle vidžeta vesti, korak 284 u [FEATURES.sr.md](FEATURES.sr.md)): četiri pravila u fajlovima tamne i kontrastne teme, test kontrasta, snimci ekrana za obe. Oko **0,5 čovek-meseci**.

## Još šest izgleda u porodici tema (dodato 29. novembra 2026)

Šest novih tema koristi isti fajl teme (K7), iste Neo Kit klase (K1) i iste Neo ikone (K5); svi detalji i zasluge u [THEMES.sr.md](THEMES.sr.md). Svaka je **[1.0]**.

| # | Tema | Šta donosi Neo Kit-u | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| K12 | **Ambient Look** | Sivi metalni okviri, zaobljeni prozori sa gradijentom, Traka kao panel pri dnu | Ambient (MorphOS Team, MorphOS, početak 2000-ih; godinu treba proveriti) |
| K13 | **Workbench Look** (AROS varijanta) | Sivo i plavo, ravne zakošene ivice, četvrtasti uglovi, font Neo Topaz, pozadine sa šarom, izborni meniji na desno dugme | AmigaOS Workbench 3.1 (Commodore, 1994); AROS (otvoren kod, od 1995) |
| K14 | **AmigaOS 4 Look** | 24-bitne ikone, providni prozori, gedžeti u Reaction stilu, dok | AmigaOS 4.1 sa ReAction-om i AmiDock-om (Hyperion, 2008) |
| K15 | **Zlatni ormarić** | Crno i zlatno, ikone savršene do piksela, navigacija fokusa gejmpedom u svakom Neo Kit programu | Neo Geo MVS i AES (SNK, 1990) |
| K16 | **GEOS Look** | Crno-belo ili četiri boje, šare za popunu, mali prozori, najlakši put crtanja („retro lako”) | GEOS (Berkeley Softworks, Commodore 64, 1986) |
| K17 | **Spectrum Look** | 15 boja, atributske ćelije 8 x 8, ram ekrana, BRIGHT za fokus, meni 128, Next režim | ZX Spectrum 128 (Sinclair Research, 1985/1986); ZX Spectrum Next (2017 do 2020) |

Šta Neo Kit dobija za njih: crtanje gradijenata i providnosti u kompozitoru (K12, K14), navigaciju fokusa gejmpedom (K15), lak put bez efekata (K16) i crtač atributskih ćelija (K17). **Koraci 304 do 309**, oko **5 čovek-meseci** ([THEMES.sr.md](THEMES.sr.md)).

## Još devet izgleda: Windows, Linux i Atari TOS (dodato 29. novembra 2026)

Devet novih tema nad istim fajlom teme (K7), Neo Kit klasama (K1) i Neo ikonama (K5); svi detalji i zasluge u [THEMES.sr.md](THEMES.sr.md). Svaka je **[1.0]**. Windows izgledi imaju Neo imena, jer su Windows, Luna i Aero Microsoft-ova imena.

| # | Tema | Šta donosi Neo Kit-u | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| K18 | **Siva kancelarija** | Sive 3D ivice, plave naslovne trake, kompaktni prozori, meni u jednoj koloni sa podmenijima, slova za pristup svuda | Windows NT 4.0 (Microsoft, 1996); Windows 2000 (Microsoft, 2000) |
| K19 | **Staklo** | Izborno mat staklo, zaobljeni uglovi, dubina, dugmad koja zasijaju, živi pregledi prozora na Traci (samo vizuelni elementi, ne Aero sistem) | Windows Vista Aero (Microsoft, 2007); Windows 7 (Microsoft, 2009) |
| K20 | **Retro prozor** (niži prioritet) | 16 VGA boja, ravno sivo, grupe programa u Pločicama, varijanta 95/ME | Windows 3.1 (Microsoft, 1992); Windows 95 (1995); Windows ME (2000) |
| K21 | **Čisto sivo** | Kontrole u stilu Clearlooks-a, dva panela, meniji *Programi*, *Mesta* i *Sistem* | GNOME 2 (2002), Clearlooks (2005), MATE Desktop (od 2011) |
| K22 | **Meki dok** | Zaobljena meka paleta, dok dole ili levo, birač rasporeda Trake | Zorin OS (Zorin Group, od 2009); Ubuntu Dock (Canonical, 2017) |
| K23 | **Inje** | Paneli od zamućenog stakla, pokretač preko celog ekrana, dva režima doka, bočni kontrolni panel, glatke animacije | Deepin Desktop Environment (Deepin, izgled iz 2015; treba proveriti) |
| K24 | **GEM Look** | Sivi ili zeleni sto, crno-beli GEM prozori i dugmad, meniji koji se spuste na dodir, font Neo GEM | Atari TOS 1.x i 2.x sa GEM-om (Atari Corp. i Digital Research, 1985 do 1993) |
| K25 | **MiNT Look** | 3D objekti, ikone u boji, blago zaobljeno, dugme iconify | FreeMiNT, N.AES i XaAES (od 1998; treba proveriti); AES 4.1 (Atari Falcon, 1992 do 1993) |
| K26 | **Štamparski sto** | Bela strana na sivoj podlozi, usidreni precizni paneli alata sa mm, pt i cicerom, lenjiri i vođice | Calamus (Ditek i DMC, Atari ST, 1987) |

Šta Neo Kit dobija za njih: zamućenje iza panela i žive preglede prozora u kompozitoru (K19, K23), Traku koja može da se podeli, pretvori u dok ili pomeri (K21, K22, K23), slova za pristup i redosled Tab u svakom dijalogu (K18), dugme iconify (K25) i precizna polja za brojeve sa štamparskim jedinicama (K26). **Koraci 316 do 324**, oko **6 čovek-meseci** ([THEMES.sr.md](THEMES.sr.md)).

## Tri konzolna izgleda (dodato 29. novembra 2026)

Još tri teme nad istim fajlom teme (K7); detalji i zasluge u [THEMES.sr.md](THEMES.sr.md). Svaka je **[1.0]** i prati *Poštovanje konzolnih brendova* ispod.

| # | Tema | Šta donosi Neo Kit-u | Inspirisano (platforma, godina) |
| --- | --- | --- | --- |
| K27 | **Lila kontroler** | Lila i svetlosiva, okrugla dugmad u četiri boje koja uvek nose tekst, L i R menjaju kartice, izborna pozadina nagnutog poda | Super Famicom i Super Nintendo (Nintendo, 1990. i 1991) |
| K28 | **Turbo crna** | Crno sa oštrim uglovima, dva režima u jednom fajlu: 8 bita (crveni akcenat, mreža) i 16 bita (plavi akcenat, hromirane naslovne trake), mape kontrolera sa tri i šest dugmadi | Sega Master System (Sega, 1985/1986); Mega Drive / Genesis (Sega, 1988/1989) |
| K29 | **Noćna mačka** | Crno i crveno-narandžasto sa ljubičastom varijantom, teške ivice i meko senčenje, maska tastature sa prečicama programa u prvom planu | Atari Jaguar (Atari Corp., 1993) |

Šta Neo Kit dobija za njih: menjanje kartica ramenim tasterima u svakom programu (K27), režime teme unutar jednog fajla teme (K28) i panel maske tastature koji svaki program može da popuni (K29). **Koraci 376 do 378 i 381** ([THEMES.sr.md](THEMES.sr.md)); skinovi Arkadne sale su koraci 379 i 380 ([GAMES.sr.md](GAMES.sr.md)).

## Traka napretka prati temu (dodato 2. decembra 2026)

**Danas, u kodu:** jedina traka napretka u NBPOS je ona u prozoru *Zdravo* (`user/hello-window`): stalna narandžasta traka (`#C86F00`) koja se puni u deset koraka. Ona **još ne prati** temu, a samoprovera pri pokretanju proverava baš tu boju. **Traka napretka** u Neo Kit-u (K1) planirana je za korak 223, a fajl teme (K7) za korak 224; ovaj odeljak kaže kako traka uzima izgled iz teme i kako je sami menjate.

| # | Šta | Kako radi | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- |
| PB1 | **Traku crta tema** | Ključevi u fajlu teme: `progress.track`, `progress.fill`, `progress.border`, `progress.radius`, `progress.height`, `progress.style`. Svaki program koji koristi Neo Kit traku napretka menja se sa izgledom odjednom, a programi iz Linux kutije preko generisanih GTK i Qt boja | MUI podešavanja (Amiga, 1993); GTK i Qt teme |
| PB2 | **Stil za svaki izgled** | Neo Silver: glatko punjenje sa blagim prugama; Siva kancelarija: plavi blokovi; Staklo: zelena traka sa odsjajem koji putuje; Retro prozor: ravni blokovi; Workbench: ravna plava; ICE: tačkasti raster; GEOS: šara za popunu; Spectrum: pruge učitavanja u okviru; Zlatni ormarić: zlatni delovi; Čisto sivo, Meki dok i Inje: zaobljeno glatko punjenje | Mac OS 8 Platinum (Apple, 1997); Windows NT 4.0 i 2000 (Microsoft, 1996. i 2000); Windows Vista i 7 (Microsoft, 2007. i 2009); učitavanje sa kasete na ZX Spectrumu (Sinclair Research, 1982) |
| PB3 | **Vaša traka** | Podešavanja, *Izgled*, *Traka napretka*: „kao tema” (podrazumevano) ili bilo koji stil iz bilo kog izgleda, vaša boja, debljina i šta piše u njoj (procenat, preostalo vreme, oboje, ništa). Čuva se u `ENV:` sa ostalim podešavanjima, pa preživi promenu teme i ažuriranje | Podesivi pokazivači u MUI (Amiga, 1993); šeme boja u KDE Plasma (2014) |
| PB4 | **Kad se vreme ne zna** | Pruga koja putuje („berberski stub”) ili blok koji šeta levo-desno; uz *Manje pokreta* stoji mirno i piše „Radim...” rečima | Berberski stub u Mac OS-u (Apple, 1980-te/1997); Windows marquee traka (Microsoft, 2000-te) |
| PB5 | **Napredak tamo gde gledate** | Dugme programa na Traci se takođe puni, pa se dugo kopiranje vidi iz drugog prozora; Neo DOS crta tekstualnu traku `[#####.....] 50%` u bojama teme; Dijana može da šeta po dugoj traci (isključeno uz *Mir*) | Napredak na traci zadataka u Windows 7 (Microsoft, 2009); Unity launcher (Canonical, 2010) |
| PB6 | **Pristupačnost i zabava** | Visok kontrast uvek pobeđuje temu (puno punjenje, okvir 3 px); čitač ekrana kaže svakih 10 posto; red iz *Brajanovog života* ispod dugih traka ([EASTER-EGGS.sr.md](EASTER-EGGS.sr.md)) radi sa svakim stilom | WCAG 2.0 (2008) |
| PB7 | **Traka prati i stanara** | Tema daje traci boje i oblik; stanar na dužnosti dodaje svoj detalj: uz Dijanu ona šeta po traci i sedne na kraju kad je gotovo, uz gosta stanara punjenje može da se njiše u ritmu Gramofona. Paket stanara može da donese svoj detalj trake (sprajt na punjenju, animaciju za kraj), crtan samo iz sistemskih događaja. Isključeno uz *Mir* i *Manje pokreta* | Stanari ([RESIDENTS.sr.md](RESIDENTS.sr.md)); trake sa temama iznad |

**Koraci kodiranja:** **436** traka napretka sa temama u Neo Kit-u (ključevi teme, stilovi iznad, nepoznato vreme, manje pokreta, čitač ekrana, podešavanje u `ENV:`), posle koraka 223 i 224; **437** napredak na dugmetu na Traci i u Neo DOS-u, a prozor *Zdravo* uzima boju trake iz teme (samoprovera pri pokretanju čita boju iz teme, a ne stalnu vrednost). Oko **1 čovek-mesec**. Demo i video: kartica „traka napretka” u demou tema, pravi se na sledećoj prekretnici (pravilo renderovanja).

## Poštovanje konzolnih brendova (dodato 29. novembra 2026)

Pravilo koje je postavio Vojin, 29. novembra 2026. Važi za svaku temu sistema, svaki skin Arkadne sale, skinove režima Disk u Gramofonu, i za demoe i videe koji ih pokazuju.

1. **Uzimamo samo paletu, raspored i osećaj.** Nikad sam crtež.
2. **Svaki izgled i skin ima Neo ime** (Zlatni ormarić, Lila kontroler, Turbo crna, Noćna mačka, Srebrni daljinski, Plavi disk). Ime konzole ili proizvođača stoji samo u zaslugama „Inspirisano”, kao običan podatak odakle je ideja.
3. **Bez logotipa, natpisa brenda, maskota i likova iz igara; bez originalnih fontova, zvukova pokretanja, džinglova, animacija pokretanja i omota.** Svaka slika, font i zvuk su nacrtani ili snimljeni za Neo.
4. **Bez zaštićenih imena u proizvodu.** Fajlovi tema i skinova, meniji i Podešavanja pokazuju samo Neo ime; zasluga je u panelu sa informacijama.
5. **Ne isporučuju se ROM-ovi, BIOS ni firmver.** Uz Neo dolazi samo ono što vlasnici dozvoljavaju da se slobodno deli (slobodni ROM-ovi na mamedev.org, Spectrum ROM-ovi koje Amstrad dozvoljava).
6. **Živi, zaštitnički brendovi se ne diraju.** PlayStation izgled ni skin se ne prave (Vojin, 29. novembar 2026): brend je živ, a vlasnik ga strogo štiti. Isto važi za konzole koje se danas prodaju, osim ako vlasnik dozvoli.
7. **Ako vlasnik brenda zatraži, izgled se menja ili uklanja**, bez rasprave.
8. **Provera u alatima.** Alati za teme i skinove upozoravaju kad fajl koristi ime sa liste zaštićenih imena, a birač tema pokazuje zaslugu pored svakog izgleda (korak 381).

## Izgledi Retrofuture i skinovi programa (dodato 30. novembra 2026)

| # | Tema | Šta donosi Neo Kit-u | Inspirisano (platforma, godina) |
| --- | --- | --- | --- |
| K30 | **Mesingana radionica** | Okviri-ploče sa zakivcima, dugmad ventil, sočivo i zupčanik, stil manometra za svaku traku napretka i merač | Steampunk (K. W. Jeter, 1987); Bebidževa Mašina razlike (1822) |
| K31 | **Anarho** | Šablon-pismo u naslovima, dijagonalne trake u naslovu, stil signalne linije za napredak, provera *Manje treptanja* za svaki efekat | Crveno-crna anarhosindikalizma (1930-e); pank zinovi (1970-e); sajberpank (1984) |
| K32 | **Skinovi programa i jedna vizuelizacija** (za svaku temu) | Deo `skins/` u fajlu teme za Gramofon, Sat, Kalkulator, Merač, Neo DOS i traku alata Ormara; jedna vizuelizacija po temi. Skin menja samo izgled, nikad komande, tastere ni imena za pristupačnost | Winamp skinovi i AVS (Nullsoft, 1997. i 2000); Sonique (1998); MilkDrop (2001) |

**Koraci 1040 do 1042** ([RETROFUTURE.sr.md](RETROFUTURE.sr.md)). K32 raste u ceo komplet teme T1 do T12 za svaku temu, koraci 1051 do 1053 ([THEME-KIT.sr.md](THEME-KIT.sr.md)).

## Iz MUI 4 i MUI 5 (dodato 10. decembra 2026)

Vlasnik je tražio (10. decembra 2026) da preuzmemo sve što je moguće i smisleno iz **MUI 4** (MorphOS, i AmigaOS 3 i 4) i **MUI 5** (AmigaOS 3 i 4), ne samo iz MUI-a iz 1993. Sve ide u **Neo Kit** i programe koji već postoje; nema novog programa. Svaka stavka ima mesto u meniju, kako pravilo traži.

| # | Funkcija u NBPOS-u | Šta radi | Meni | Inspirisano sa (platforma, godina) |
| --- | --- | --- | --- | --- |
| K33 | **Uređivanje u listi** | F2 ili spori drugi klik menja ćeliju na licu mesta (preimenovanje u Cabinet Pro, polje u DreamCatcher-u); širine kolona se pamte po prozoru; kolone se premeštaju prevlačenjem naslova | Uredi > Preimenuj / Uredi ćeliju (F2) | MUI 5 uređivanje u listama i stalne širine kolona (MUI 5.0-2016R1, AmigaOS 3 i 4, 2016) |
| K34 | **Kartice koje otvaraš, zatvaraš i pomeraš** | Kartice dobijaju dugme + i dugme za zatvaranje, srednji klik zatvara, kartice i dugmad Trake alata se premeštaju prevlačenjem (Cabinet Pro, Quill, prozori Neo DOS-a) | Fajl > Nova kartica (Ctrl+T), Prozor > Zatvori karticu (Ctrl+W) | MUI 4 klasa Title (MorphOS i AmigaOS 4, do 2012); MUI 5 premeštanje grupa (2016) i nove strane u Title (2021) |
| K35 | **Lampica** | Malo svetlo stanja (radi, čeka, greška, ugašeno) za mrežu u Meraču, snimanje u Emisiji, server u Domaru; boje iz teme, uvek uz oblik i reč za daltoniste. Srpski aspekt: izborni stil *Iskra*, okrugle lampice sa jugoslovenskih radio i mernih uređaja | Prikaz > Lampice stanja | MUI 4 klasa Lamp (MorphOS i AmigaOS 4, do 2012) |
| K36 | **Kontrola za link** | Link na koji se klikne u bilo kom Neo Kit prozoru (O programu, Pomoć, Podešavanja), dostupan tastaturom, pokaže adresu pre nego što se otvori u veb programu | (u prozorima koji ga koriste) | MUI klasa Hyperlink (MUI 4.0-2015R2, AmigaOS 3 i 4, 2015) |
| K37 | **Jedan prozor O programu** | Pomoć > O programu u svakom Neo programu je isti Neo Kit prozor: verzija, autori, licenca (GPLv3), prevodioci i lista *Inspirisano sa* tog programa, na SR (latinica i ćirilica) i EN | Pomoć > O programu | MUI 4 klasa About (do 2012); prozor About MUI (Amiga, 1993) |
| K38 | **Rad u pozadini** | Neo Kit pomoćnik vodi dug posao van prozora, pa se prozor nikad ne zamrzne; puni Traku napretka (preostalo vreme, Pauza) i dugme na Traci | Prikaz > Poslovi u pozadini | MUI 4 klasa Process (MorphOS i AmigaOS 4, do 2012) |
| K39 | **Jedan birač boja** | Točak, klizači RGB i HSV, heks kod, pipeta, skorašnje boje i paleta teme, isti u Podešavanjima, Quill-u i Neo delu NeoPhoto-a; gotova paleta *Pirotski ćilim* (srpski aspekt) | Uredi > Izaberi boju | MUI 4 birač boja (MorphOS, MUI 4 alfa 2005) |
| K40 | **Setovi dugmadi i strelice sortiranja u temi** | Fajl teme može da donese svoje slike dugmadi (obično, pritisnuto, podrazumevano, ugašeno) i strelice sortiranja liste; svaki izgled ima gotov set, plus set *Iskra* sa dugmićima kao na jugoslovenskim radio i TV aparatima za izgled Jugonostalgija | Podešavanja > Izgled > Dugmad | MorphOS 3.10 setovi MUI dugmadi (2018); MUI 5 strelice sortiranja iz korisnikovih slika (2021) |
| K41 | **Mek okvir u svakom prozoru** (dodato 11. decembra 2026, korak 696) | `neo-ui.library` daje svakom prozoru, upitniku, meniju i prozoru Neo DOS-a zaobljene uglove, glatke ivice, meku senku i zaobljenu dugmad; poluprečnik i MUI podešavanja okvira i dugmadi dolaze iz fajla teme i važe za sve programe; četvrtasti izgledi (ICE, Workbench, Turbo Black) zadržavaju 0 px; prekidač *Četvrtasto i oštro* | Podešavanja > Izgled > Uglovi i senke | MUI podešavanja okvira i slika (Stefan Stuntz, Amiga, 1993); KDE Plasma 5 Breeze (KDE, 2014); libadwaita (GNOME 42, 2022) |

Takođe uz zaslugu, već u planu: fajl teme se primenjuje uživo na svaki otvoren Neo program (korak 224), kao u MUI 4 (*svi MUI programi odmah reaguju na promenu podešavanja*, MUI 4 alfa, MorphOS, 2005).

Nije preuzeto: MUI 5 klasa Textdata za UTF-8 (Neo Kit je UTF-8 od početka), MUI 4 klasa Rawimage (unutrašnji detalj), MUI 4 pregledač slika (to već rade Album i birač slike u Podešavanjima).

**Koraci kodiranja 617 do 619**, posle koraka 222 do 224 i 436: **617** uređivanje u listi, kartice i Traka alata prevlačenjem, setovi dugmadi i strelice sortiranja (K33, K34, K40); **618** Lampica, kontrola za link i jedan prozor O programu (K35 do K37); **619** rad u pozadini i birač boja (K38, K39). Oko **3,5 čovek-meseci**. **Korak 696** (K41, mek okvir u svakom prozoru, 1,5 č-m) je u grupi 2 [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Demo kartica i video na sledećem milestone-u, po pravilu za renderovanje.

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [AMIGA.sr.md](AMIGA.sr.md), [MORPHOS.sr.md](MORPHOS.sr.md), [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md).

## Meke kontrole (S-184, 31. decembar 2026)

Vlasnikov test S-184: dugmad pored Dijane na Traci (Brzi panel, izgled, jezik, raspored tastature, temperatura) delovala su "veoma grubo za današnji obli, stilizovani UX". Sada, u svakom izgledu koji nije namerno četvrtast: zaobljena dugmad na Traci i bojama sledećeg izgleda kao okruglim tačkama, zaobljena dugmad zadataka, dugmad u obliku pilule, segmentna kontrola za dva ili tri izbora (jedna zaobljena staza, izabrani deo pilula u njoj), okrugli prekidači sa okruglim dugmetom, zaobljene padajuće liste, okrugle tačke u Brzom panelu. ICE, ispupčeni i četvrtasti izgledi (Classic, AROS, GEM i slični) zadržavaju četvrtasta polja, kao na njihovim mašinama. Candy i Night Neon zadržavaju svoja gel i neon dugmad. Jedna pomoćna funkcija (`soft_box` u servisu radnog stola) crta sve. Inspired by: Mac OS X Aqua (2001), KDE Breeze (2014), MUI 5 (MorphOS, 2015).
